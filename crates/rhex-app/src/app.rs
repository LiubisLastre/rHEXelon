//! Estado de la aplicación y transiciones, independiente del dibujo.

#![allow(clippy::too_many_lines)]

use crate::catalog::{prompter_entries, CatalogEntry};
use crate::editor_layout::{
    caret_visual_row, content_visual_rows, fit_font_size, EDITOR_FONT_SIZE, EDITOR_LINE_HEIGHT,
    MAX_EDITOR_LINES,
};
use crate::i18n::{error_with_context, localize_runtime, tf, tr, Language};
use crate::keyboard::{default_keyboards, KeySlot, KeyboardConfig, KeyboardSet};
use crate::menu::{MenuAction, MenuKind};
use crate::storage::{
    self, LocalSettings, PersistedCalculator, PersistedColumn, PersistedSession, RememberOptions,
    StorageError, UserData, UserFunction, UserVariable,
};
use crate::theme::Appearance;
use iced::keyboard::key::Named;
use iced::keyboard::{Key, Modifiers};
use iced::widget::text_editor::{self, Action, Binding, Edit, Motion};
use iced::window;
use iced::Task;
use rhex_core::{
    builtin_constants, builtin_functions, categories, compute_column, format_number_with_separator,
    format_value, normalize_column_row, AngleUnit, ColumnComputation, ColumnOperator,
    ConversionLines, DigitFormat, ErrorKind, EvalError, EvalSettings, Extended, OutputBase,
    Presentation, Session,
};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Ancho lógico fijo de la ventana principal.
pub(crate) const WINDOW_WIDTH: f32 = 455.0;
/// Alto de la barra de título propia.
pub(crate) const TITLE_BAR_HEIGHT: f32 = 30.0;
/// Alto de la barra de menús y del cuerpo con una sola línea visible en el
/// editor. La barra de menús mide 24 px y el cuerpo 394 px (D‑069).
pub(crate) const BASE_BODY_HEIGHT: f32 = 418.0;
/// Líneas visibles mínimas del editor.
pub(crate) const MIN_EDITOR_LINES: usize = 1;
/// Ancho total de la ventana independiente del conversor de unidades, con su
/// barra de título propia (sin decoración nativa).
pub(crate) const UNITS_WINDOW_WIDTH: f32 = 520.0;
/// Alto total de la ventana del conversor, incluida la barra propia.
pub(crate) const UNITS_WINDOW_HEIGHT: f32 = 480.0;
/// Ancho total de la ventana independiente de la columna de números.
pub(crate) const COLUMN_WINDOW_WIDTH: f32 = 430.0;
/// Alto total de la ventana de la columna, incluida la barra propia.
pub(crate) const COLUMN_WINDOW_HEIGHT: f32 = 450.0;
/// Ancho total de la ventana independiente del historial.
pub(crate) const HISTORY_WINDOW_WIDTH: f32 = 390.0;
/// Alto total de la ventana del historial, incluida la barra propia.
pub(crate) const HISTORY_WINDOW_HEIGHT: f32 = 340.0;
/// Ancho total de la ventana independiente de configuración.
pub(crate) const SETTINGS_WINDOW_WIDTH: f32 = 520.0;
/// Alto total de la ventana de configuración, incluida la barra propia.
pub(crate) const SETTINGS_WINDOW_HEIGHT: f32 = 480.0;
/// Ancho total de la ventana independiente del gestor de funciones.
pub(crate) const MANAGER_WINDOW_WIDTH: f32 = 500.0;
/// Alto total de la ventana del gestor de funciones, incluida la barra propia.
pub(crate) const FUNCTIONS_WINDOW_HEIGHT: f32 = 480.0;
/// Alto total de la ventana del gestor de variables, incluida la barra propia.
pub(crate) const VARIABLES_WINDOW_HEIGHT: f32 = 460.0;
/// Identificador de la lista desplazable que envuelve al editor de expresión.
pub(crate) const EDITOR_SCROLL_ID: &str = "rhex-expression-editor";
/// Separación máxima, en píxeles lógicos, para considerar que dos pulsaciones
/// cortas en la barra están en el mismo punto.
const EDITOR_BAR_CLICK_TOLERANCE: f32 = 4.0;
/// Tiempo máximo entre dos pulsaciones cortas para tratarlas como doble clic.
const EDITOR_BAR_DOUBLE_CLICK: Duration = Duration::from_millis(450);
/// Aviso de la columna cuando ya contiene el máximo de filas admitido.
pub(crate) const COLUMN_ROW_LIMIT_NOTICE: &str =
    "La columna ya tiene el máximo de 10000 filas. Elimina alguna para añadir más.";

fn extra_editor_lines(lines: usize) -> u16 {
    u16::try_from(lines.clamp(MIN_EDITOR_LINES, MAX_EDITOR_LINES) - MIN_EDITOR_LINES).unwrap_or(0)
}

/// Convierte un número de filas del editor a píxeles sin castings de precisión.
fn line_pixels(lines: usize) -> f32 {
    f32::from(u16::try_from(lines).unwrap_or(u16::MAX)) * EDITOR_LINE_HEIGHT
}

/// Igual que [`line_pixels`] para un desplazamiento con signo en filas.
fn signed_line_pixels(lines: i32) -> f32 {
    let clamped = i16::try_from(lines).unwrap_or(if lines.is_negative() {
        i16::MIN
    } else {
        i16::MAX
    });
    f32::from(clamped) * EDITOR_LINE_HEIGHT
}

/// Alto del editor para un número de líneas visibles.
pub(crate) fn editor_height_for_lines(lines: usize) -> f32 {
    29.0 + f32::from(extra_editor_lines(lines)) * EDITOR_LINE_HEIGHT
}

/// Tamaño lógico exterior de la ventana principal; sin decoración nativa
/// coincide con el área cliente.
pub(crate) fn window_size_for_lines(lines: usize) -> iced::Size {
    iced::Size::new(
        WINDOW_WIDTH,
        TITLE_BAR_HEIGHT
            + BASE_BODY_HEIGHT
            + f32::from(extra_editor_lines(lines)) * EDITOR_LINE_HEIGHT,
    )
}

/// Arrastre activo de la barra horizontal que ajusta el alto del editor.
///
/// `last_y` es la última coordenada vertical de pantalla muestreada (en
/// píxeles lógicos). `residual` acumula el desplazamiento que todavía no
/// completa una línea de 27 px; así cada línea se gana o se pierde al superar
/// media línea de recorrido y el arrastre no queda «pegado» en los extremos.
#[derive(Debug, Clone, Copy, PartialEq)]
struct EditorResizeDrag {
    last_y: Option<f32>,
    start_y: Option<f32>,
    residual: f32,
}

/// Altura del editor según cómo se haya elegido.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EditorHeightMode {
    /// La ventana sigue las filas que ocupa el texto (entre 1 y 7).
    Auto,
    /// Plegada a una sola fila con el doble clic en la barra; el texto se
    /// desplaza aunque ocupe más filas.
    SingleRow,
    /// Altura fijada arrastrando la barra. La siguiente edición del texto
    /// vuelve al modo automático.
    Manual,
}

/// Última pulsación corta en la barra de altura, para reconocer un doble clic.
#[derive(Debug, Clone, Copy)]
struct EditorBarPress {
    at: Instant,
    y: Option<f32>,
    dragged: bool,
}

/// Mensajes que modifican el estado de la ventana principal.
#[derive(Debug, Clone)]
pub enum Message {
    /// Acción del editor de la expresión.
    Editor(Action),
    /// Pulsación de teclado recibida por la ventana, esté donde esté el foco.
    KeyPressed {
        /// Tecla pulsada.
        key: Key,
        /// Modificadores activos.
        modifiers: Modifiers,
    },
    /// Pulsación de teclado procedente de una ventana concreta.
    WindowKeyPressed {
        /// Ventana que recibió la pulsación.
        window: window::Id,
        /// Tecla pulsada.
        key: Key,
        /// Modificadores activos.
        modifiers: Modifiers,
    },
    /// Soltó la tecla Escape en una ventana del daemon.
    ///
    /// No ejecuta la salida: rearma Escape para que una pulsación nueva pueda
    /// cerrar otra capa o ventana. Así la repetición automática de una misma
    /// pulsación (o un segundo aviso de tecla mantenida mientras el foco pasa
    /// a la ventana principal) no encadena dos salidas.
    EscapeReleased,
    /// Inserta un texto al pulsar una tecla de la botonera.
    Insert(&'static str),
    /// Borra la expresión de la calculadora activa.
    Clear,
    /// Deshace la última edición de texto.
    Undo,
    /// Rehace la última edición deshecha.
    Redo,
    /// Selecciona una de las tres calculadoras.
    SelectCalculator(usize),
    /// Selecciona uno de los cinco conjuntos de teclado.
    SelectKeyboardSet(usize),
    /// Pulsa una de las 24 posiciones configurables de la botonera.
    KeypadSlot(usize),
    /// Pasa a la siguiente calculadora (Ctrl+Tab).
    CycleCalculator,
    /// Pasa a la calculadora anterior (Shift+Ctrl+Tab).
    CycleCalculatorBack,
    /// Activa un modo angular.
    SetAngle(AngleUnit),
    /// Activa una base de salida.
    SetBase(OutputBase),
    /// Suma el resultado actual a la memoria.
    MemoryPlus,
    /// Resta el resultado actual de la memoria.
    MemoryMinus,
    /// Inserta el valor de memoria en la posición del cursor.
    MemoryRecall,
    /// Pone la memoria a cero.
    MemoryClear,
    /// Inserta el resultado numérico actual en la expresión.
    CarryResult,
    /// Abre o cierra la ventana de historial.
    OpenHistory,
    /// Añade la expresión actual al historial.
    AddHistory,
    /// Cierra la ventana de historial sin confirmar nada.
    CloseHistory,
    /// Primer/segundo clic sobre una entrada del historial.
    HistoryClick(usize),
    /// Elimina una entrada del historial.
    HistoryDelete(usize),
    /// Abre el prompter con Espacio o con el botón correspondiente.
    OpenPrompter,
    /// Mueve la selección del prompter.
    PrompterMove(i32),
    /// Confirma la entrada seleccionada del prompter.
    PrompterConfirm,
    /// Cierra el prompter restaurando lo tecleado.
    PrompterCancel,
    /// Añade texto al filtro de la lista del prompter.
    PrompterInput(String),
    /// Borra el último carácter del filtro del prompter.
    PrompterBackspace,
    /// Clic en una fila del prompter; el segundo clic seguido confirma.
    PrompterClick(usize),
    /// Acepta el modal activo.
    ModalAccept,
    /// Cancela el modal activo.
    ModalCancel,
    /// Abre el gestor de funciones y constantes.
    OpenFunctionsManager,
    /// Abre el gestor de variables de usuario.
    OpenVariablesManager,
    /// Cierra el gestor de usuario.
    ManagerClose,
    /// Cambia la pestaña del gestor de funciones.
    ManagerTab(FunctionTab),
    /// Cambia el filtro de texto del gestor de funciones.
    ManagerFilter(String),
    /// Selecciona una entrada del gestor de funciones o constantes.
    ManagerSelect(ManagerTarget),
    /// Inicia el alta de una función o variable.
    ManagerNew,
    /// Edita la función o variable de usuario seleccionada.
    ManagerEdit,
    /// Elimina la función o variable de usuario seleccionada.
    ManagerDelete,
    /// Inserta el nombre seleccionado en la calculadora activa.
    ManagerInsert,
    /// Activa o desactiva «Limpiar expresión» para Insertar.
    ManagerToggleClear,
    /// Cambia un campo del formulario de función.
    FunctionFormField(FunctionField, String),
    /// Guarda el formulario de función.
    FunctionFormSave,
    /// Cancela el formulario de función.
    FunctionFormCancel,
    /// Cambia un campo del formulario de variable.
    VariableFormField(VariableField, String),
    /// Guarda el formulario de variable.
    VariableFormSave,
    /// Cancela el formulario de variable.
    VariableFormCancel,
    /// Abre el conversor de unidades.
    OpenUnitsConverter,
    /// Cierra el conversor de unidades.
    UnitsClose,
    /// Cambia la categoría del conversor.
    UnitsCategory(usize),
    /// Cambia la magnitud del conversor.
    UnitsAmount(String),
    /// Selecciona la unidad izquierda (roja).
    UnitsSelectLeft(usize),
    /// Selecciona la unidad derecha (verde).
    UnitsSelectRight(usize),
    /// Abre o cierra el menú Herramientas.
    ToggleToolsMenu,
    /// Abre o cierra el menú Opciones.
    ToggleOptionsMenu,
    /// Abre la pantalla de ajustes locales.
    OpenSettings,
    /// Cierra la pantalla de ajustes sin aplicar cambios pendientes.
    SettingsCancel,
    /// Aplica las casillas pendientes y mantiene abierta la pantalla.
    SettingsSave,
    /// Aplica las casillas pendientes, guarda y cierra la pantalla.
    SettingsOk,
    /// Cambia una casilla pendiente de «recordar».
    SettingsToggleRemember(RememberToggle),
    /// Cambia de pestaña en la pantalla de ajustes.
    SettingsTab(SettingsTab),
    /// Elige el idioma en el borrador de ajustes.
    SettingsSelectLanguage(Language),
    /// Selecciona el conjunto de teclado que se está configurando.
    KeyboardConfigureSet(usize),
    /// Selecciona un elemento del inventario para asignarlo.
    KeyboardSelectInventory(KeySlot),
    /// Pulsa una de las 24 posiciones de la vista previa.
    KeyboardClickSlot(usize),
    /// Empieza a arrastrar un elemento del inventario hacia una tecla.
    KeyboardDragStart(KeySlot),
    /// Suelta un elemento arrastrado sobre una posición de la vista previa.
    KeyboardDropSlot(usize),
    /// Cancela el arrastre sin cambiar la asignación.
    KeyboardDragCancel,
    /// El puntero se mueve sobre la pestaña Teclado: posición local del panel
    /// usada para pintar la tecla flotante que acompaña al arrastre.
    KeyboardDragMove(iced::Point),
    /// Vacía la posición seleccionada.
    KeyboardClearSlot,
    /// Restablece los cinco conjuntos por omisión.
    KeyboardResetAll,
    /// Elige el separador de agrupación en el borrador de ajustes.
    SettingsSelectGroupSeparator(char),
    /// Cambia la casilla pendiente «Iniciar con Windows».
    SettingsToggleAutoStart,
    /// Muestra u oculta las pistas propias al pasar el ratón.
    SettingsToggleShowHints,
    /// Activa o desactiva el ajuste a los bordes del monitor actual.
    SettingsToggleSnapToBorders,
    /// Muestra u oculta el icono de la aplicación en la bandeja.
    SettingsToggleTrayActive,
    /// Alterna minimizar a la bandeja en vez de a la barra de tareas.
    SettingsToggleMinimizeToTray,
    /// Cambia la casilla pendiente «Usar modo oscuro».
    SettingsToggleDarkMode,
    /// Primer evento de ventana: aplica nivel e icono cuando ya hay HWND.
    WindowReady,
    /// Una ventana del daemon se cerró (incluido el cierre nativo de una herramienta).
    WindowClosed(window::Id),
    /// Identificador nativo de la ventana, necesario para muestrear el cursor.
    WindowHandleReady(u64),
    /// Abre la columna de números.
    OpenColumnOfNumbers,
    /// Cierra la columna de números.
    ColumnClose,
    /// Selecciona una fila de la columna.
    ColumnSelect(usize),
    /// Inicia la edición de la fila seleccionada.
    ColumnStartEdit,
    /// Cambia el texto de la fila en edición.
    ColumnEditText(String),
    /// Confirma la fila en edición.
    ColumnCommit,
    /// Inserta una fila vacía debajo de la seleccionada.
    ColumnInsertBelow,
    /// Elimina la fila seleccionada.
    ColumnDeleteSelected,
    /// Vacía todas las filas de la columna.
    ColumnClear,
    /// Abre o cierra las opciones de la columna.
    ColumnToggleSettings,
    /// Cambia el operador por omisión de la columna.
    ColumnSetOperator(ColumnOperator),
    /// Cambia el ángulo de la columna.
    ColumnSetAngle(AngleUnit),
    /// Recorre los sistemas numéricos de salida (Ctrl+Q).
    CycleNumeralSystem,
    /// Recorre los modos angulares (Ctrl+W).
    CycleAngle,
    /// Corrige la grafía de funciones y constantes conocidas (Ctrl+I).
    ImproveExpression,
    /// Recorre Automático → 0 → 1 → … → 6 → Automático decimales (F9).
    CycleDigitFormat,
    /// Abre o cierra el menú de formato decimal.
    ToggleDigitsMenu,
    /// Fija directamente el formato decimal de la calculadora activa.
    SetDigitFormat(DigitFormat),
    /// Activa o desactiva el agrupador de miles (Ctrl+~).
    ToggleDigitGrouping,
    /// Activa o desactiva la ventana siempre encima (Ctrl+T).
    ToggleAlwaysOnTop,
    /// Inicia el arrastre de la ventana desde la barra de título propia.
    BeginWindowDrag,
    /// Inicia el arrastre de una ventana secundaria desde su barra de título.
    BeginSecondaryWindowDrag(window::Id),
    /// Minimiza la ventana secundaria indicada.
    MinimizeSecondaryWindow(window::Id),
    /// Pide el cierre normal de la ventana; la bandeja puede interceptarlo.
    CloseWindow,
    /// Empieza el arrastre de la barra horizontal que ajusta el alto del editor.
    BeginEditorResize,
    /// El puntero se movió durante el arrastre: se lee su posición actual de
    /// pantalla y se aplica al alto del editor.
    EditorResizePointerMoved,
    /// Muestra del cursor que se aplica al arrastre activo: coordenada
    /// vertical lógica y si el botón principal sigue pulsado. `None` (o un
    /// botón ya soltado) cancela el arrastre. Sirve para inyectar lecturas
    /// desde una sonda o desde las pruebas de estado.
    EditorResizeSample(Option<rhex_platform::PointerSample>),
    /// Suelta el botón o se pierde el foco: termina el arrastre.
    EndEditorResize,
    /// El puntero entra (`true`) o sale (`false`) de la barra del editor.
    EditorBarHover(bool),
    /// Desplazamiento vertical de la lista que envuelve al editor de expresión.
    EditorScrolled(f32),
    /// Activa o desactiva el escalado automático del texto para que quepa en
    /// las siete filas visibles.
    ToggleEditorFitText,
    /// Minimiza la ventana principal (Esc).
    MinimizeWindow,
    /// Abre o cierra la ayuda propia de atajos (F1).
    ToggleHelp,
    /// Abre o cierra el menú Archivo.
    ToggleFileMenu,
    /// Abre o cierra el menú Edición.
    ToggleEditMenu,
    /// Cierra la ventana y sale de la aplicación.
    ExitApplication,
    /// Abre o cierra el menú Ayuda.
    ToggleHelpMenu,
    /// Abre el diálogo Acerca de rHEXelon.
    OpenAbout,
    /// Cierra el diálogo Acerca de rHEXelon.
    CloseAbout,
    /// Mueve la selección de teclado dentro del menú abierto.
    MenuMove(i32),
    /// Lleva el resaltado a una acción concreta al pasar el puntero por ella.
    MenuHover(usize),
    /// Cambia al menú superior anterior o siguiente.
    MenuSwitch(i32),
    /// Abre un menú concreto con su primera acción resaltada (Alt+letra).
    /// Si ese menú ya estaba abierto, lo cierra.
    MenuShortcut(MenuKind),
    /// Ejecuta el elemento de menú seleccionado con el teclado.
    MenuConfirm,
    /// Cierra el menú abierto sin ejecutar ningún elemento.
    MenuCancel,
    /// Abre la ayuda contextual de un tema sin cerrar la herramienta de fondo.
    OpenHelp(HelpTopic),
    /// Cierra la ayuda contextual.
    CloseHelp,
}

/// Gestor de usuario abierto.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ManagerKind {
    /// Funciones y constantes.
    Functions,
    /// Variables de usuario.
    Variables,
}

/// Pestaña visible del gestor de funciones.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FunctionTab {
    /// Integradas y de usuario.
    #[default]
    All,
    /// Solo integradas.
    BuiltIn,
    /// Solo de usuario.
    User,
}

/// Entrada seleccionable del gestor de funciones y constantes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ManagerTarget {
    /// Función integrada por nombre canónico.
    BuiltinFunction(String),
    /// Constante integrada por nombre canónico.
    BuiltinConstant(String),
    /// Función de usuario por nombre en minúsculas.
    UserFunction(String),
    /// Variable de usuario por nombre en minúsculas.
    UserVariable(String),
}

/// Campo editable del formulario de función.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FunctionField {
    /// Nombre de la función (solo editable al crear).
    Name,
    /// Variables formales separadas por coma o punto y coma.
    Parameters,
    /// Fórmula.
    Formula,
    /// Autor.
    Author,
    /// Descripción.
    Description,
}

/// Campo editable del formulario de variable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VariableField {
    /// Nombre.
    Name,
    /// Valor numérico.
    Value,
}

/// Formulario de alta o edición de función.
pub(crate) struct FunctionForm {
    pub(crate) editing: Option<usize>,
    pub(crate) name: String,
    pub(crate) parameters: String,
    pub(crate) formula: String,
    pub(crate) author: String,
    pub(crate) description: String,
    pub(crate) error: Option<String>,
}

/// Formulario de alta o edición de variable.
pub(crate) struct VariableForm {
    pub(crate) editing: Option<usize>,
    pub(crate) name: String,
    pub(crate) value: String,
    pub(crate) error: Option<String>,
}

/// Estado del gestor de usuario.
pub(crate) struct ManagerState {
    pub(crate) kind: ManagerKind,
    pub(crate) selected: Option<ManagerTarget>,
    pub(crate) filter: String,
    pub(crate) tab: FunctionTab,
    pub(crate) clear_expression: bool,
    pub(crate) function_form: Option<FunctionForm>,
    pub(crate) variable_form: Option<VariableForm>,
}

/// Casilla de «recordar» que se puede alternar en la pantalla de ajustes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RememberToggle {
    /// Modo angular de cada calculadora.
    Angle,
    /// Sistema numérico de salida.
    NumeralSystem,
    /// Expresión escrita.
    Expression,
    /// Valor de la memoria.
    Memory,
}

/// Estado editable de la pantalla de ajustes.
#[allow(clippy::struct_excessive_bools)]
pub(crate) struct SettingsState {
    pub(crate) draft: RememberOptions,
    pub(crate) language: Language,
    pub(crate) appearance: Appearance,
    pub(crate) saved: bool,
    pub(crate) tab: SettingsTab,
    pub(crate) keyboards: [KeyboardSet; 5],
    pub(crate) keyboard_set: usize,
    pub(crate) selected_item: Option<KeySlot>,
    pub(crate) dragging_item: Option<KeySlot>,
    pub(crate) dragging_from_slot: Option<usize>,
    /// Última posición local conocida del puntero sobre la pestaña Teclado.
    pub(crate) drag_pointer: Option<iced::Point>,
    pub(crate) selected_slot: Option<usize>,
    pub(crate) group_separator: char,
    pub(crate) auto_start: bool,
    pub(crate) registry_error: Option<String>,
    pub(crate) show_hints: bool,
    pub(crate) snap_to_borders: bool,
    pub(crate) tray_active: bool,
    pub(crate) minimize_to_tray: bool,
}

/// Pestaña activa de la pantalla de ajustes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsTab {
    /// Opciones generales de «recordar».
    General,
    /// Configuración de los cinco teclados.
    Keyboard,
    /// Selección del idioma de la interfaz.
    Language,
}

/// Tema de la ayuda propia.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HelpTopic {
    /// Lista de atajos de la ventana principal.
    Shortcuts,
    /// Ayuda del conversor de unidades.
    Units,
    /// Ayuda de la columna de números.
    Column,
    /// Ayuda de la pantalla de ajustes.
    Settings,
    /// Ayuda del gestor de funciones y constantes.
    Functions,
    /// Ayuda del gestor de variables de usuario.
    Variables,
}

impl HelpTopic {
    /// Indica si el tema se muestra dentro de una ventana secundaria propia.
    ///
    /// Los atajos siguen siendo la ayuda superpuesta de la ventana principal.
    pub(crate) const fn belongs_to_secondary_window(self) -> bool {
        !matches!(self, Self::Shortcuts)
    }
}

/// Fila de la columna que está en edición.
pub(crate) struct ColumnEdit {
    pub(crate) index: usize,
    pub(crate) text: String,
}

/// Estado de la ventana de columna de números.
pub(crate) struct ColumnState {
    pub(crate) rows: Vec<String>,
    pub(crate) editing: Option<ColumnEdit>,
    pub(crate) selected: Option<usize>,
    pub(crate) operator: ColumnOperator,
    pub(crate) angle: AngleUnit,
    pub(crate) settings_open: bool,
    /// Clave española del aviso vigente; la vista la traduce al idioma activo.
    pub(crate) notice: Option<&'static str>,
}

impl Default for ColumnState {
    fn default() -> Self {
        Self {
            rows: Vec::new(),
            editing: Some(ColumnEdit {
                index: 0,
                text: String::new(),
            }),
            selected: None,
            operator: ColumnOperator::Add,
            angle: AngleUnit::Degrees,
            settings_open: false,
            notice: None,
        }
    }
}

/// Estado del conversor de unidades abierto.
pub(crate) struct UnitsState {
    pub(crate) category: usize,
    pub(crate) left: usize,
    pub(crate) right: usize,
    pub(crate) amount: String,
}

impl Default for UnitsState {
    fn default() -> Self {
        Self {
            category: 0,
            left: 0,
            right: 0,
            amount: "1".to_owned(),
        }
    }
}

/// Error de evaluación ya redactado para la interfaz.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct UiError {
    pub(crate) message: String,
}

impl UiError {
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }

    fn from_eval(language: Language, error: &rhex_core::EvalError) -> Self {
        let key = match error.kind() {
            ErrorKind::EmptyExpression => "Falta una fórmula.",
            ErrorKind::IncompleteExpression => "Expresión incompleta.",
            ErrorKind::Syntax => "Revisa la sintaxis de la expresión.",
            ErrorKind::NumberOutOfRange => "Número fuera de rango.",
            ErrorKind::UnknownName => "Nombre desconocido.",
            ErrorKind::UndefinedVariable => "Variable no definida.",
            ErrorKind::WrongArity => "Número de argumentos incorrecto.",
            ErrorKind::DivisionByZero => "División por cero.",
            ErrorKind::Domain => "Argumento fuera del dominio.",
            ErrorKind::InvalidPower => "Potencia no válida.",
            ErrorKind::ArithmeticOverflow => "Resultado fuera de rango.",
            ErrorKind::FloatingPointOverflow => "Desbordamiento de punto flotante.",
            ErrorKind::NotBoolean => "Se esperaba exactamente 0 o 1.",
            ErrorKind::NotInteger => "Se requiere un número entero.",
            ErrorKind::InvalidShift => "Desplazamiento no válido.",
            ErrorKind::BitResultOutOfRange => "Resultado de bits fuera de rango.",
            ErrorKind::InvalidCombinatorics => "Argumentos de combinatoria no válidos.",
            ErrorKind::InvalidBaseLiteral => "Literal de base no válido.",
            ErrorKind::UnconvertibleToBase => "El resultado no se puede mostrar en esa base.",
            ErrorKind::RecursionLimit => "La expresión es demasiado compleja.",
            _ => "No se pudo evaluar la expresión.",
        };
        Self::new(tr(language, key))
    }
}

/// Estado de una calculadora.
pub(crate) struct CalculatorState {
    pub(crate) content: text_editor::Content,
    pub(crate) expression: String,
    pub(crate) last_value: Option<Extended>,
    pub(crate) result_text: Option<String>,
    pub(crate) error: Option<UiError>,
    pub(crate) angle: AngleUnit,
    pub(crate) base: OutputBase,
    pub(crate) digits: DigitFormat,
    pub(crate) group_digits: bool,
    pub(crate) undo: Vec<EditorSnapshot>,
    pub(crate) redo: Vec<EditorSnapshot>,
}

/// Estado restaurable del editor para deshacer y rehacer.
///
/// La expresión lógica omite los saltos de línea finales que añade Intro; el
/// número de líneas del editor sí los conserva.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct EditorSnapshot {
    pub(crate) expression: String,
    pub(crate) lines: usize,
}

impl EditorSnapshot {
    fn plain(expression: &str) -> Self {
        Self {
            expression: expression.to_owned(),
            lines: expression.split('\n').count(),
        }
    }
}

impl CalculatorState {
    fn new(language: Language) -> Self {
        Self {
            content: text_editor::Content::new(),
            expression: String::new(),
            last_value: None,
            result_text: None,
            error: Some(UiError::new(tr(language, "Falta una fórmula."))),
            angle: AngleUnit::Degrees,
            base: OutputBase::Decimal,
            digits: DigitFormat::Auto,
            group_digits: true,
            undo: Vec::new(),
            redo: Vec::new(),
        }
    }

    fn editor_snapshot(&self) -> EditorSnapshot {
        EditorSnapshot {
            expression: self.expression.clone(),
            lines: self.content.line_count(),
        }
    }
}

/// Una entrada del historial de expresiones.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryEntry {
    /// Expresión guardada, tal como estaba en el editor.
    pub expression: String,
    /// Resultado mostrado, incluido su prefijo de base si lo tiene.
    pub result: String,
}

/// Modal activo de la ventana principal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Modal {
    /// Aviso informativo con un único botón de aceptación.
    Message {
        /// Título del aviso.
        title: String,
        /// Cuerpo del aviso.
        body: String,
    },
    /// Confirmación antes de sustituir la expresión desde el historial.
    ConfirmHistory(usize),
}

/// Estado del prompter abierto.
pub(crate) struct PrompterState {
    pub(crate) original: String,
    pub(crate) cursor: usize,
    pub(crate) token_start: usize,
    pub(crate) token_end: usize,
    pub(crate) preview_active: bool,
    pub(crate) selected: usize,
    pub(crate) window_start: usize,
    pub(crate) armed_click: Option<usize>,
    pub(crate) filter: String,
    pub(crate) all_entries: Vec<CatalogEntry>,
    pub(crate) initial_selected: usize,
    pub(crate) initial_preview_active: bool,
    pub(crate) entries: Vec<CatalogEntry>,
}

impl PrompterState {
    const VISIBLE_ROWS: usize = 12;

    fn keep_selection_visible(&mut self) {
        if self.selected < self.window_start {
            self.window_start = self.selected;
        } else if self.selected >= self.window_start + Self::VISIBLE_ROWS {
            self.window_start = self.selected + 1 - Self::VISIBLE_ROWS;
        }
    }
}

/// Estado completo de la ventana principal.
#[allow(clippy::struct_excessive_bools)]
pub struct App {
    pub(crate) language: Language,
    pub(crate) appearance: Appearance,
    /// Ventana principal; la asigna `run_with_app` al abrir el daemon.
    pub(crate) main_window: Option<window::Id>,
    /// Ventana independiente del conversor de unidades, si está abierta.
    pub(crate) units_window: Option<window::Id>,
    /// Ventana independiente de la columna de números, si está abierta.
    pub(crate) column_window: Option<window::Id>,
    /// Ventana independiente del historial, si está abierta.
    pub(crate) history_window: Option<window::Id>,
    /// Ventana independiente de configuración, si está abierta.
    pub(crate) settings_window: Option<window::Id>,
    /// Ventana independiente del gestor de funciones o variables.
    pub(crate) manager_window: Option<window::Id>,
    pub(crate) calculators: [CalculatorState; 3],
    pub(crate) active: usize,
    pub(crate) memory: Extended,
    pub(crate) history: Vec<HistoryEntry>,
    pub(crate) modal: Option<Modal>,
    pub(crate) prompter: Option<PrompterState>,
    pub(crate) history_open: bool,
    pub(crate) history_armed: Option<usize>,
    pub(crate) remember: RememberOptions,
    pub(crate) storage_path: Option<PathBuf>,
    pub(crate) keyboard_set: usize,
    pub(crate) keyboards: [KeyboardSet; 5],
    pub(crate) keyboards_path: Option<PathBuf>,
    pub(crate) user_data: UserData,
    pub(crate) user_data_path: Option<PathBuf>,
    pub(crate) manager: Option<ManagerState>,
    pub(crate) units: Option<UnitsState>,
    pub(crate) tools_menu_open: bool,
    pub(crate) options_menu_open: bool,
    pub(crate) file_menu_open: bool,
    pub(crate) edit_menu_open: bool,
    pub(crate) settings: Option<SettingsState>,
    pub(crate) settings_path: Option<PathBuf>,
    pub(crate) column: Option<ColumnState>,
    pub(crate) column_saved: PersistedColumn,
    pub(crate) column_path: Option<PathBuf>,
    pub(crate) always_on_top: bool,
    pub(crate) editor_lines: usize,
    editor_mode: EditorHeightMode,
    /// Si está activo, el texto se reduce cuando no cabe en siete filas.
    pub(crate) editor_fit_text: bool,
    /// Filas visuales del texto activo con el tamaño de letra normal.
    pub(crate) editor_normal_rows: usize,
    /// Filas visuales del texto activo con el tamaño de letra actual.
    pub(crate) editor_rows: usize,
    /// Tamaño de letra actual del editor de expresión.
    pub(crate) editor_font_size: f32,
    /// Desplazamiento vertical aplicado a la lista del editor.
    pub(crate) editor_scroll_y: f32,
    editor_resize: Option<EditorResizeDrag>,
    editor_bar_last_press: Option<EditorBarPress>,
    editor_bar_hovered: bool,
    pub(crate) help_topic: Option<HelpTopic>,
    pub(crate) help_menu_open: bool,
    pub(crate) about_open: bool,
    pub(crate) digits_menu_open: bool,
    pub(crate) menu_keyboard_item: Option<usize>,
    /// La pulsación de Escape en curso ya cerró una capa o ventana; sus
    /// repeticiones se ignoran hasta que llegue `Message::EscapeReleased`.
    escape_press_used: bool,
    pub(crate) group_separator: char,
    pub(crate) auto_start: bool,
    pub(crate) auto_start_registry: bool,
    pub(crate) show_hints: bool,
    pub(crate) snap_to_borders: bool,
    pub(crate) tray_active: bool,
    pub(crate) minimize_to_tray: bool,
    pub(crate) window_ready: bool,
    /// HWND de la ventana principal; 0 mientras no se ha recibido.
    window_handle: isize,
    reported_persistence_error: Option<String>,
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}

impl App {
    /// Crea la ventana principal con las tres calculadoras vacías.
    #[must_use]
    pub fn new() -> Self {
        Self {
            language: Language::Spanish,
            appearance: Appearance::Light,
            main_window: None,
            units_window: None,
            column_window: None,
            history_window: None,
            settings_window: None,
            manager_window: None,
            calculators: [
                CalculatorState::new(Language::Spanish),
                CalculatorState::new(Language::Spanish),
                CalculatorState::new(Language::Spanish),
            ],
            active: 0,
            memory: Extended::ZERO,
            history: Vec::new(),
            modal: None,
            prompter: None,
            history_open: false,
            history_armed: None,
            remember: RememberOptions::default(),
            storage_path: None,
            keyboard_set: 0,
            keyboards: default_keyboards(),
            keyboards_path: None,
            user_data: UserData::default(),
            user_data_path: None,
            manager: None,
            units: None,
            tools_menu_open: false,
            options_menu_open: false,
            file_menu_open: false,
            edit_menu_open: false,
            settings: None,
            settings_path: None,
            column: None,
            column_saved: PersistedColumn::default(),
            column_path: None,
            always_on_top: false,
            editor_lines: MIN_EDITOR_LINES,
            editor_mode: EditorHeightMode::Auto,
            editor_fit_text: false,
            editor_normal_rows: MIN_EDITOR_LINES,
            editor_rows: MIN_EDITOR_LINES,
            editor_font_size: EDITOR_FONT_SIZE,
            editor_scroll_y: 0.0,
            editor_resize: None,
            editor_bar_last_press: None,
            editor_bar_hovered: false,
            help_topic: None,
            help_menu_open: false,
            about_open: false,
            digits_menu_open: false,
            menu_keyboard_item: None,
            escape_press_used: false,
            group_separator: '`',
            auto_start: false,
            auto_start_registry: false,
            show_hints: true,
            snap_to_borders: true,
            tray_active: true,
            minimize_to_tray: true,
            window_ready: false,
            window_handle: 0,
            reported_persistence_error: None,
        }
    }

    /// Asigna la ventana principal que abrirá el daemon de iced.
    pub(crate) fn attach_main_window(&mut self, window: window::Id) {
        self.main_window = Some(window);
    }

    /// Identificador de la ventana principal, si el daemon ya la abrió.
    #[must_use]
    pub const fn main_window_id(&self) -> Option<window::Id> {
        self.main_window
    }

    /// Identificador de la ventana del conversor de unidades, si está abierta.
    #[must_use]
    pub const fn units_window_id(&self) -> Option<window::Id> {
        self.units_window
    }

    /// Identificador de la ventana de la columna de números, si está abierta.
    #[must_use]
    pub const fn column_window_id(&self) -> Option<window::Id> {
        self.column_window
    }

    /// Identificador de la ventana del historial, si está abierta.
    #[must_use]
    pub const fn history_window_id(&self) -> Option<window::Id> {
        self.history_window
    }

    /// Identificador de la ventana de configuración, si está abierta.
    #[must_use]
    pub const fn settings_window_id(&self) -> Option<window::Id> {
        self.settings_window
    }

    /// Identificador de la ventana de gestión de funciones o variables.
    #[must_use]
    pub const fn manager_window_id(&self) -> Option<window::Id> {
        self.manager_window
    }

    /// Título nativo que corresponde a una ventana del daemon.
    #[must_use]
    pub fn window_title(&self, window: window::Id) -> String {
        if self.units_window == Some(window) {
            tr(self.language, "Conversor de unidades").to_owned()
        } else if self.column_window == Some(window) {
            tr(self.language, "Columna de números").to_owned()
        } else if self.history_window == Some(window) {
            tr(self.language, "Historial de expresiones").to_owned()
        } else if self.settings_window == Some(window) {
            tr(self.language, "Configuración").to_owned()
        } else if self.manager_window == Some(window) {
            match self.manager.as_ref().map(|manager| manager.kind) {
                Some(ManagerKind::Variables) => {
                    tr(self.language, "Variables de usuario").to_owned()
                }
                _ => tr(self.language, "Funciones y constantes").to_owned(),
            }
        } else {
            "rHEXelon".to_owned()
        }
    }

    /// Índice 0–4 del conjunto de teclado activo.
    #[must_use]
    pub const fn keyboard_set(&self) -> usize {
        self.keyboard_set
    }

    /// Los cinco conjuntos de teclado activos, con personalizaciones aplicadas.
    #[must_use]
    pub const fn keyboards(&self) -> &[KeyboardSet; 5] {
        &self.keyboards
    }

    /// Activa o desactiva el guardado de teclados en la ruta indicada.
    pub fn set_keyboards_path(&mut self, path: Option<PathBuf>) {
        self.keyboards_path = path;
    }

    /// Sustituye los cinco conjuntos activos.
    pub fn restore_keyboards(&mut self, keyboards: [KeyboardSet; 5]) {
        self.keyboards = keyboards;
    }

    /// Restaura los conjuntos y el conjunto activo de la botonera principal.
    pub fn restore_keyboard_config(&mut self, config: KeyboardConfig) {
        self.keyboards = config.sets;
        self.keyboard_set = config.active.min(4);
    }

    /// Guarda los teclados actuales si hay una ruta configurada.
    ///
    /// # Errors
    ///
    /// Devuelve el error de escritura del archivo de teclados.
    pub fn persist_keyboards(&self) -> Result<(), String> {
        if let Some(path) = &self.keyboards_path {
            crate::keyboard::save_keyboards_with_active(path, &self.keyboards, self.keyboard_set)?;
        }
        Ok(())
    }

    /// Pestaña activa de ajustes, si están abiertos.
    #[must_use]
    pub fn settings_tab(&self) -> Option<SettingsTab> {
        self.settings.as_ref().map(|state| state.tab)
    }

    /// Borrador de teclados de la pantalla de ajustes.
    #[must_use]
    pub fn settings_keyboards(&self) -> Option<&[KeyboardSet; 5]> {
        self.settings.as_ref().map(|state| &state.keyboards)
    }

    /// Conjunto que se está configurando en el borrador.
    #[must_use]
    pub fn settings_keyboard_set(&self) -> Option<usize> {
        self.settings.as_ref().map(|state| state.keyboard_set)
    }

    /// Tecla que se está arrastrando en la pestaña Teclado, si la hay.
    #[must_use]
    pub fn settings_keyboard_dragging(&self) -> Option<KeySlot> {
        self.settings.as_ref().and_then(|state| state.dragging_item)
    }

    /// Última posición local del puntero sobre el panel de la pestaña Teclado.
    ///
    /// Se actualiza con cada movimiento del ratón y es la que coloca la tecla
    /// flotante que se ve durante un arrastre.
    #[must_use]
    pub fn settings_keyboard_drag_pointer(&self) -> Option<iced::Point> {
        self.settings.as_ref().and_then(|state| state.drag_pointer)
    }

    /// Idioma que muestra la interfaz.
    #[must_use]
    pub const fn language(&self) -> Language {
        self.language
    }

    /// Apariencia aplicada a todas las ventanas.
    #[must_use]
    pub const fn appearance(&self) -> Appearance {
        self.appearance
    }

    /// Indica si está activa la apariencia oscura.
    #[must_use]
    pub const fn is_dark_mode(&self) -> bool {
        self.appearance.is_dark()
    }

    /// Aplica una apariencia sin modificar datos ni borradores de ajustes.
    pub fn set_appearance(&mut self, appearance: Appearance) {
        self.appearance = appearance;
    }

    /// Apariencia seleccionada en el borrador de ajustes, si están abiertos.
    #[must_use]
    pub fn settings_appearance_draft(&self) -> Option<Appearance> {
        self.settings.as_ref().map(|state| state.appearance)
    }

    /// Idioma seleccionado en el borrador de ajustes, si están abiertos.
    #[must_use]
    pub fn settings_language_draft(&self) -> Option<Language> {
        self.settings.as_ref().map(|state| state.language)
    }

    /// Aplica el idioma, recalcula los textos dependientes del motor y limpia
    /// el aviso de guardado anterior. El idioma no modifica datos del usuario.
    pub fn set_language(&mut self, language: Language) {
        if self.language == language {
            return;
        }
        self.language = language;
        self.reported_persistence_error = None;
        self.recalc_all();
    }

    /// Indica si el conversor de unidades está abierto.
    #[must_use]
    pub const fn units_open(&self) -> bool {
        self.units.is_some()
    }

    /// Indica si el menú Herramientas está desplegado.
    #[must_use]
    pub const fn tools_menu_open(&self) -> bool {
        self.tools_menu_open
    }

    /// Estado visible del conversor: (categoría, izquierda, derecha, magnitud).
    #[must_use]
    pub fn units_state(&self) -> Option<(usize, usize, usize, &str)> {
        self.units.as_ref().map(|state| {
            (
                state.category,
                state.left,
                state.right,
                state.amount.as_str(),
            )
        })
    }

    /// Las dos líneas actuales del conversor, si está abierto.
    #[must_use]
    pub fn units_lines(&self) -> Option<ConversionLines> {
        let state = self.units.as_ref()?;
        let category = categories().get(state.category)?;
        Some(rhex_core::format_conversion_lines_with(
            state.category,
            state.left,
            state.right,
            &state.amount,
            |label| crate::i18n::unit_label(self.language, category.name, label).to_owned(),
        ))
    }

    /// Casillas de «recordar» activas.
    #[must_use]
    pub const fn remember(&self) -> RememberOptions {
        self.remember
    }

    /// Cambia las casillas de «recordar». Se aplican al restaurar y al guardar.
    pub fn set_remember(&mut self, remember: RememberOptions) {
        self.remember = remember;
    }

    /// Activa o desactiva el guardado de ajustes en la ruta indicada.
    pub fn set_settings_path(&mut self, path: Option<PathBuf>) {
        self.settings_path = path;
    }

    /// Guarda los ajustes actuales si hay una ruta configurada.
    ///
    /// # Errors
    ///
    /// Devuelve el error de escritura del archivo de ajustes.
    pub fn persist_settings(&self) -> Result<(), StorageError> {
        if let Some(path) = &self.settings_path {
            storage::save_settings(
                path,
                &LocalSettings {
                    language: self.language,
                    appearance: self.appearance,
                    remember: self.remember,
                    always_on_top: self.always_on_top,
                    group_separator: self.group_separator,
                    auto_start: self.auto_start,
                    show_hints: self.show_hints,
                    snap_to_borders: self.snap_to_borders,
                    tray_active: self.tray_active,
                    minimize_to_tray: self.minimize_to_tray,
                },
            )?;
        }
        Ok(())
    }

    /// Indica si la pantalla de ajustes está abierta.
    #[must_use]
    pub const fn settings_open(&self) -> bool {
        self.settings.is_some()
    }

    /// Casillas pendientes que muestra la pantalla de ajustes.
    #[must_use]
    pub fn settings_draft(&self) -> Option<RememberOptions> {
        self.settings.as_ref().map(|state| state.draft)
    }

    /// Indica si el menú Opciones está desplegado.
    #[must_use]
    pub const fn options_menu_open(&self) -> bool {
        self.options_menu_open
    }

    /// Indica si el menú Archivo está desplegado.
    #[must_use]
    pub const fn file_menu_open(&self) -> bool {
        self.file_menu_open
    }

    /// Indica si el menú Edición está desplegado.
    #[must_use]
    pub const fn edit_menu_open(&self) -> bool {
        self.edit_menu_open
    }

    /// Indica si la columna de números está abierta.
    #[must_use]
    pub const fn column_open(&self) -> bool {
        self.column.is_some()
    }

    /// Filas confirmadas de la columna, si está abierta.
    #[must_use]
    pub fn column_rows(&self) -> Option<&[String]> {
        self.column.as_ref().map(|state| state.rows.as_slice())
    }

    /// Texto de la fila actualmente en edición.
    #[must_use]
    pub fn column_editing_text(&self) -> Option<&str> {
        self.column
            .as_ref()
            .and_then(|state| state.editing.as_ref())
            .map(|edit| edit.text.as_str())
    }

    /// Aviso visible de la columna de números, si lo hay.
    #[must_use]
    pub fn column_notice(&self) -> Option<&str> {
        self.column
            .as_ref()
            .and_then(|state| state.notice)
            .map(|key| tr(self.language, key))
    }

    /// Fila seleccionada en la columna.
    #[must_use]
    pub fn column_selected(&self) -> Option<usize> {
        self.column.as_ref().and_then(|state| state.selected)
    }

    /// Operador por omisión activo en la columna.
    #[must_use]
    pub fn column_operator(&self) -> Option<ColumnOperator> {
        self.column.as_ref().map(|state| state.operator)
    }

    /// Ángulo activo en la columna.
    #[must_use]
    pub fn column_angle(&self) -> Option<AngleUnit> {
        self.column.as_ref().map(|state| state.angle)
    }

    /// Cálculo actual de la columna, si está abierta.
    #[must_use]
    pub fn column_computation(&self) -> Option<ColumnComputation> {
        let state = self.column.as_ref()?;
        Some(self.compute_column_state(state))
    }

    fn compute_column_state(&self, state: &ColumnState) -> ColumnComputation {
        let settings = EvalSettings {
            angle: state.angle,
            presentation: Presentation {
                base: OutputBase::Decimal,
                digits: DigitFormat::Auto,
            },
        };
        self.build_session(settings).map_or_else(
            |_| ColumnComputation {
                rows: Vec::new(),
                total: "error".to_owned(),
                failed: true,
            },
            |session| compute_column(&state.rows, state.operator, &session),
        )
    }

    /// Activa o desactiva el guardado de la columna en la ruta indicada.
    pub fn set_column_path(&mut self, path: Option<PathBuf>) {
        self.column_path = path;
    }

    /// Restaura la columna persistida que se abrirá en la próxima apertura.
    pub fn restore_column(&mut self, column: PersistedColumn) {
        self.column_saved = column;
    }

    /// Guarda la columna actual, o la última cerrada, si hay ruta configurada.
    ///
    /// # Errors
    ///
    /// Devuelve el error de escritura o de tamaño del archivo de columna.
    pub fn persist_column(&self) -> Result<(), StorageError> {
        let Some(path) = &self.column_path else {
            return Ok(());
        };
        let snapshot = self.column.as_ref().map_or_else(
            || self.column_saved.clone(),
            |state| PersistedColumn {
                rows: state.rows.clone(),
                operator: state.operator,
                angle: state.angle,
            },
        );
        storage::save_column(path, &snapshot)
    }

    fn remember_column(&mut self) {
        if let Some(state) = self.column.as_ref() {
            self.column_saved = PersistedColumn {
                rows: state.rows.clone(),
                operator: state.operator,
                angle: state.angle,
            };
        }
    }

    /// Activa o desactiva el guardado automático en la ruta indicada.
    ///
    /// `App::new` no escribe archivos; `run` configura la ruta propia de la
    /// aplicación. Las pruebas pueden usar una ruta temporal explícita.
    pub fn set_storage_path(&mut self, path: Option<PathBuf>) {
        self.storage_path = path;
    }

    /// Ruta de guardado configurada, si la hay.
    #[must_use]
    pub fn storage_path(&self) -> Option<&std::path::Path> {
        self.storage_path.as_deref()
    }

    /// Variables y funciones de usuario cargadas en memoria.
    #[must_use]
    pub const fn user_data(&self) -> &UserData {
        &self.user_data
    }

    /// Activa o desactiva el guardado de usuarios en la ruta indicada.
    pub fn set_user_data_path(&mut self, path: Option<PathBuf>) {
        self.user_data_path = path;
    }

    /// Restaura variables y funciones de usuario y reevalúa las calculadoras.
    pub fn restore_user_data(&mut self, data: UserData) {
        self.user_data = data;
        for index in 0..self.calculators.len() {
            self.recalc_index(index);
        }
    }

    /// Guarda los usuarios actuales si hay una ruta configurada.
    ///
    /// # Errors
    ///
    /// Devuelve el error de validación o escritura del archivo de usuarios.
    pub fn persist_user_data(&self) -> Result<(), StorageError> {
        if let Some(path) = &self.user_data_path {
            storage::save_user_data(path, &self.user_data)?;
        }
        Ok(())
    }

    /// Construye una instantánea persistible de toda la sesión.
    #[must_use]
    pub fn snapshot(&self) -> PersistedSession {
        PersistedSession {
            active: self.active,
            memory_bits: self.memory.to_bits(),
            history: self
                .history
                .iter()
                .map(|entry| (entry.expression.clone(), entry.result.clone()))
                .collect(),
            calculators: std::array::from_fn(|index| PersistedCalculator {
                expression: self.calculators[index].expression.clone(),
                angle: self.calculators[index].angle,
                base: self.calculators[index].base,
                digits: self.calculators[index].digits,
                group_digits: self.calculators[index].group_digits,
            }),
            remember: self.remember,
        }
    }

    /// Restaura una instantánea respetando las casillas de «recordar».
    pub fn restore_persisted(&mut self, state: &PersistedSession) {
        self.active = state.active.min(2);
        self.memory = if self.remember.memory {
            Extended::from_bits(state.memory_bits)
        } else {
            Extended::ZERO
        };
        self.history = state
            .history
            .iter()
            .map(|(expression, result)| HistoryEntry {
                expression: expression.clone(),
                result: result.clone(),
            })
            .collect();
        for index in 0..3 {
            let saved = &state.calculators[index];
            self.calculators[index].angle = if self.remember.angle {
                saved.angle
            } else {
                AngleUnit::Degrees
            };
            self.calculators[index].base = if self.remember.numeral_system {
                saved.base
            } else {
                OutputBase::Decimal
            };
            self.calculators[index].digits = saved.digits;
            self.calculators[index].group_digits = saved.group_digits;
            let expression = if self.remember.expression {
                saved.expression.as_str()
            } else {
                ""
            };
            self.set_content(index, expression);
            self.calculators[index].undo.clear();
            self.calculators[index].redo.clear();
            self.recalc_index(index);
        }
        // El alto y la escala del editor no se persisten: se parte del modo
        // automático y se recalcula lo que ocupa la expresión activa.
        self.editor_mode = EditorHeightMode::Auto;
        self.editor_fit_text = false;
        self.editor_scroll_y = 0.0;
        self.sync_editor_layout(false);
        self.modal = None;
        self.prompter = None;
        self.history_open = false;
        self.history_armed = None;
        self.history_window = None;
        self.settings = None;
        self.settings_window = None;
        self.manager = None;
        self.manager_window = None;
        self.options_menu_open = false;
        self.tools_menu_open = false;
        self.units = None;
        self.units_window = None;
        self.column = None;
        self.column_window = None;
    }

    /// Guarda la instantánea actual si hay una ruta configurada.
    ///
    /// # Errors
    ///
    /// Devuelve el error de escritura del archivo de sesión.
    pub fn persist(&self) -> Result<(), StorageError> {
        if let Some(path) = &self.storage_path {
            storage::save_to(path, &self.snapshot())?;
        }
        Ok(())
    }

    /// Indica si una capa superior debe bloquear la entrada de la calculadora.
    ///
    /// Las herramientas, el historial, la configuración y los gestores ya no
    /// son capas: viven en ventanas propias y no bloquean la calculadora. Solo
    /// los menús, el prompter, la ayuda de atajos, Acerca de y los avisos
    /// apilados sobre la vista principal detienen su entrada.
    #[must_use]
    pub(crate) fn blocks_main_input(&self) -> bool {
        self.modal.is_some()
            || self.prompter.is_some()
            || self.tools_menu_open
            || self.options_menu_open
            || self.file_menu_open
            || self.edit_menu_open
            || self
                .help_topic
                .is_some_and(|topic| !topic.belongs_to_secondary_window())
            || self.help_menu_open
            || self.about_open
            || self.digits_menu_open
    }

    /// Muestra al arrancar los errores de carga de los archivos propios.
    pub(crate) fn report_load_errors(&mut self, errors: &[String]) {
        if errors.is_empty() {
            return;
        }
        let body = errors.join("\n");
        self.reported_persistence_error = Some(format!("carga:{body}"));
        self.modal = Some(Modal::Message {
            title: tr(self.language, "No se pudieron cargar algunos datos").to_owned(),
            body,
        });
    }

    /// Calculadora activa (0, 1 o 2).
    #[must_use]
    pub const fn active(&self) -> usize {
        self.active
    }

    /// Expresión de la calculadora activa.
    #[must_use]
    pub fn expression(&self) -> &str {
        &self.calculators[self.active].expression
    }

    /// Resultado mostrado de la calculadora activa, si lo hay.
    #[must_use]
    pub fn result_text(&self) -> Option<&str> {
        self.calculators[self.active].result_text.as_deref()
    }

    /// Error en línea de la calculadora activa, si lo hay.
    #[must_use]
    pub fn error_text(&self) -> Option<&str> {
        self.calculators[self.active]
            .error
            .as_ref()
            .map(|error| error.message.as_str())
    }

    /// Modo angular de la calculadora activa.
    #[must_use]
    pub const fn angle(&self) -> AngleUnit {
        self.calculators[self.active].angle
    }

    /// Base de salida de la calculadora activa.
    #[must_use]
    pub const fn base(&self) -> OutputBase {
        self.calculators[self.active].base
    }

    /// Formato de decimales de la calculadora activa.
    #[must_use]
    pub const fn digits(&self) -> DigitFormat {
        self.calculators[self.active].digits
    }

    /// Indica si el agrupador de miles está activo en la calculadora activa.
    #[must_use]
    pub const fn group_digits(&self) -> bool {
        self.calculators[self.active].group_digits
    }

    /// Separador de agrupación elegido para los resultados.
    #[must_use]
    pub const fn group_separator(&self) -> char {
        self.group_separator
    }

    /// Fija el separador de agrupación al restaurar ajustes.
    pub fn set_group_separator(&mut self, separator: char) {
        if storage::GROUP_SEPARATORS.contains(&separator) {
            self.group_separator = separator;
        }
    }

    /// Preferencia «Iniciar con Windows».
    #[must_use]
    pub const fn auto_start(&self) -> bool {
        self.auto_start
    }

    /// Fija la preferencia restaurada de los ajustes.
    pub fn set_auto_start(&mut self, value: bool) {
        self.auto_start = value;
    }

    /// Indica si se muestran las pistas propias al pasar el ratón.
    #[must_use]
    pub const fn show_hints(&self) -> bool {
        self.show_hints
    }

    /// Pistas que deben dibujarse ahora mismo. Con un menú desplegable
    /// abierto se ocultan las de los controles de debajo para que ningún
    /// globo ajeno tape las acciones del menú.
    pub(crate) fn show_hints_in_widgets(&self) -> bool {
        self.show_hints && self.active_menu_kind().is_none()
    }

    /// Fija la preferencia restaurada de las pistas.
    pub fn set_show_hints(&mut self, value: bool) {
        self.show_hints = value;
    }

    /// Indica si la ventana se ajusta a los bordes del monitor actual.
    #[must_use]
    pub const fn snap_to_borders(&self) -> bool {
        self.snap_to_borders
    }

    /// Fija la preferencia restaurada de ajuste a bordes.
    pub fn set_snap_to_borders(&mut self, value: bool) {
        self.snap_to_borders = value;
    }

    /// Indica si el icono de bandeja está activo.
    #[must_use]
    pub const fn tray_active(&self) -> bool {
        self.tray_active
    }

    /// Fija la preferencia restaurada del icono de bandeja.
    pub fn set_tray_active(&mut self, value: bool) {
        self.tray_active = value;
    }

    /// Indica si minimizar oculta la ventana en la bandeja.
    #[must_use]
    pub const fn minimize_to_tray(&self) -> bool {
        self.minimize_to_tray
    }

    /// Fija la preferencia restaurada de minimizado a bandeja.
    pub fn set_minimize_to_tray(&mut self, value: bool) {
        self.minimize_to_tray = value;
    }

    /// Activa el efecto real en el registro (solo la usa `run`).
    pub fn enable_auto_start_registry(&mut self) {
        self.auto_start_registry = true;
        if self.auto_start {
            let _ = sync_auto_start(true, self.language);
        }
    }

    /// Indica si la ventana está marcada como siempre encima.
    #[must_use]
    pub const fn always_on_top(&self) -> bool {
        self.always_on_top
    }

    /// Fija el estado de «Siempre encima» al restaurar ajustes.
    pub fn set_always_on_top(&mut self, value: bool) {
        self.always_on_top = value;
    }

    /// Número de líneas visibles del editor de la calculadora activa.
    #[must_use]
    pub const fn editor_lines(&self) -> usize {
        self.editor_lines
    }

    /// Tamaño de letra actual del editor de expresión, en píxeles lógicos.
    #[must_use]
    pub const fn editor_font_size(&self) -> f32 {
        self.editor_font_size
    }

    /// Indica si está activo el escalado automático del texto a siete filas.
    #[must_use]
    pub const fn editor_fit_text_enabled(&self) -> bool {
        self.editor_fit_text
    }

    /// Filas visuales que ocupa la operación activa con la letra normal.
    #[must_use]
    pub const fn editor_normal_rows(&self) -> usize {
        self.editor_normal_rows
    }

    /// Filas visuales que ocupa la operación activa con la letra actual.
    #[must_use]
    pub const fn editor_rows(&self) -> usize {
        self.editor_rows
    }

    /// Desplazamiento vertical actual de la lista que envuelve al editor.
    #[must_use]
    pub const fn editor_scroll_offset(&self) -> f32 {
        self.editor_scroll_y
    }

    /// Indica si la operación supera las siete filas de letra normal y, por
    /// tanto, corresponde ofrecer la alternativa de escalar el texto.
    #[must_use]
    pub const fn editor_fit_option_visible(&self) -> bool {
        self.editor_normal_rows > MAX_EDITOR_LINES || self.editor_fit_text
    }

    /// Indica si el texto actual necesita más filas de las visibles y se
    /// desplaza dentro del editor.
    #[must_use]
    pub const fn editor_needs_scroll(&self) -> bool {
        self.editor_rows > self.editor_lines
    }

    /// Indica si la barra horizontal está arrastrando en este momento.
    #[must_use]
    pub const fn is_resizing_editor(&self) -> bool {
        self.editor_resize.is_some()
    }

    /// Indica si el puntero está sobre la barra horizontal que ajusta la altura.
    #[must_use]
    pub const fn editor_bar_hovered(&self) -> bool {
        self.editor_bar_hovered
    }

    /// Empieza una pulsación en la barra horizontal. La primera de dos
    /// pulsaciones cortas y cercanas inicia un arrastre; la segunda se
    /// interpreta como doble clic y alterna entre una fila y las necesarias.
    fn begin_editor_resize(&mut self) {
        self.editor_bar_hovered = true;
        let sample = rhex_platform::pointer_sample(self.window_handle);
        let now = Instant::now();
        let y = sample.map(|sample| sample.y);
        if let Some(previous) = self.editor_bar_last_press {
            let within_time = now.duration_since(previous.at) <= EDITOR_BAR_DOUBLE_CLICK;
            let nearby = match (previous.y, y) {
                (Some(a), Some(b)) => (a - b).abs() <= EDITOR_BAR_CLICK_TOLERANCE,
                _ => true,
            };
            if within_time && nearby && !previous.dragged {
                self.editor_bar_last_press = None;
                self.editor_resize = None;
                self.toggle_editor_height();
                return;
            }
        }
        self.editor_bar_last_press = Some(EditorBarPress {
            at: now,
            y,
            dragged: false,
        });
        self.editor_resize = Some(EditorResizeDrag {
            last_y: None,
            start_y: None,
            residual: 0.0,
        });
        if sample.is_some() {
            self.apply_editor_resize_sample(sample);
        }
    }

    /// Termina el arrastre. El resaltado de la barra sigue siendo el que
    /// publica `mouse_area` al entrar o salir el puntero.
    fn end_editor_resize(&mut self) {
        self.editor_resize = None;
    }

    /// Aplica una muestra del cursor al arrastre activo.
    ///
    /// La primera muestra fija la referencia. A partir de ahí el recorrido
    /// vertical se acumula en el mismo sentido que el crecimiento: mover el
    /// puntero hacia abajo agranda la ventana (el borde inferior, con la
    /// barra, sigue al cursor) y moverlo hacia arriba la encoge. Cada 27 px de
    /// recorrido neto (redondeando a la línea más cercana) añaden o quitan una
    /// línea visible. En los extremos de 1 y 7 líneas el exceso se descarta
    /// para que invertir la marcha responda tras media línea. Si el botón
    /// principal ya no está pulsado, o no se pudo leer el cursor, el arrastre
    /// termina.
    fn apply_editor_resize_sample(&mut self, sample: Option<rhex_platform::PointerSample>) {
        let Some(mut drag) = self.editor_resize else {
            return;
        };
        let Some(sample) = sample else {
            self.end_editor_resize();
            return;
        };
        if !sample.primary_pressed {
            self.end_editor_resize();
            return;
        }
        if drag.start_y.is_none() {
            drag.start_y = Some(sample.y);
        }
        if let Some(start_y) = drag.start_y {
            if (sample.y - start_y).abs() > EDITOR_BAR_CLICK_TOLERANCE {
                if let Some(press) = self.editor_bar_last_press.as_mut() {
                    press.dragged = true;
                }
            }
        }
        let Some(last_y) = drag.last_y else {
            drag.last_y = Some(sample.y);
            self.editor_resize = Some(drag);
            return;
        };
        drag.last_y = Some(sample.y);
        drag.residual += sample.y - last_y;
        let half_line = EDITOR_LINE_HEIGHT / 2.0;
        let mut lines = self.editor_lines;
        // Se compara con media línea de recorrido: al superarla se gana (o se
        // pierde) una línea y se descuenta su altura del acumulado. El bucle
        // atiende saltos grandes del puntero sin convertir píxeles a enteros.
        while drag.residual > half_line {
            if lines >= MAX_EDITOR_LINES {
                // En el tope no se guarda recorrido de más: al invertir el
                // sentido el arrastre responde tras media línea.
                drag.residual = 0.0;
                break;
            }
            lines += 1;
            drag.residual -= EDITOR_LINE_HEIGHT;
        }
        while drag.residual < -half_line {
            if lines <= MIN_EDITOR_LINES {
                drag.residual = 0.0;
                break;
            }
            lines -= 1;
            drag.residual += EDITOR_LINE_HEIGHT;
        }
        if lines != self.editor_lines {
            self.editor_lines = lines;
            self.editor_mode = EditorHeightMode::Manual;
        }
        self.editor_resize = Some(drag);
    }

    /// Alterna con el doble clic de la barra entre una sola fila y las filas
    /// que necesite el contenido (como mucho siete).
    fn toggle_editor_height(&mut self) {
        if self.editor_mode == EditorHeightMode::SingleRow || self.editor_lines <= MIN_EDITOR_LINES
        {
            self.editor_mode = EditorHeightMode::Auto;
            self.editor_lines = self.editor_rows.clamp(MIN_EDITOR_LINES, MAX_EDITOR_LINES);
        } else {
            self.editor_mode = EditorHeightMode::SingleRow;
            self.editor_lines = MIN_EDITOR_LINES;
        }
    }

    /// Recalcula las filas visuales y el tamaño de letra de la calculadora
    /// activa. Si el texto cambió (y no está plegado a una fila con doble
    /// clic), la altura vuelve al modo automático: crece o decrece para
    /// mostrar la operación hasta el tope de siete filas.
    fn sync_editor_layout(&mut self, expression_changed: bool) {
        let (normal_rows, font_size, rows) = {
            let content = &self.calculators[self.active].content;
            let normal_rows = content_visual_rows(content, EDITOR_FONT_SIZE).max(1);
            if self.editor_fit_text && normal_rows > MAX_EDITOR_LINES {
                let fitted = fit_font_size(content, MAX_EDITOR_LINES);
                let rows = content_visual_rows(content, fitted).max(1);
                (normal_rows, fitted, rows)
            } else {
                (normal_rows, EDITOR_FONT_SIZE, normal_rows)
            }
        };
        self.editor_normal_rows = normal_rows;
        self.editor_font_size = font_size;
        self.editor_rows = rows;
        if expression_changed && self.editor_mode != EditorHeightMode::SingleRow {
            self.editor_mode = EditorHeightMode::Auto;
        }
        if self.editor_mode == EditorHeightMode::Auto {
            self.editor_lines = rows.clamp(MIN_EDITOR_LINES, MAX_EDITOR_LINES);
        }
    }

    /// Ajusta el desplazamiento de la lista del editor para que la fila del
    /// cursor quede visible, sin salir del rango de contenido.
    fn ensure_editor_caret_visible(&mut self) {
        let viewport_height = editor_height_for_lines(self.editor_lines);
        let content_height = line_pixels(self.editor_rows);
        let max_scroll = (content_height - viewport_height).max(0.0);
        let (line, index) = self.calculators[self.active].content.cursor_position();
        let row = caret_visual_row(
            &self.calculators[self.active].content,
            line,
            index,
            self.editor_font_size,
        );
        let top = line_pixels(row);
        let bottom = top + EDITOR_LINE_HEIGHT;
        let mut y = self.editor_scroll_y;
        if top < y {
            y = top;
        } else if bottom > y + viewport_height {
            y = bottom - viewport_height;
        }
        self.editor_scroll_y = y.clamp(0.0, max_scroll);
    }

    /// Tarea que lleva a la lista del editor el desplazamiento que guarda el
    /// estado. La lista es la única dueña de la barra de desplazamiento.
    fn editor_scroll_task(&self) -> Task<Message> {
        iced::widget::scrollable::scroll_to(
            iced::widget::scrollable::Id::new(EDITOR_SCROLL_ID),
            iced::widget::scrollable::AbsoluteOffset {
                x: 0.0,
                y: self.editor_scroll_y,
            },
        )
    }

    /// Indica si la ayuda de atajos está abierta.
    #[must_use]
    pub const fn help_open(&self) -> bool {
        self.help_topic.is_some()
    }

    /// Tema de ayuda abierto, si lo hay.
    #[must_use]
    pub const fn help_topic(&self) -> Option<HelpTopic> {
        self.help_topic
    }

    /// Indica si el menú Ayuda está desplegado.
    #[must_use]
    pub const fn help_menu_open(&self) -> bool {
        self.help_menu_open
    }

    /// Indica si el diálogo «Acerca de rHEXelon» está abierto.
    #[must_use]
    pub const fn about_open(&self) -> bool {
        self.about_open
    }

    /// Indica si el menú de formato decimal está abierto.
    #[must_use]
    pub const fn digits_menu_open(&self) -> bool {
        self.digits_menu_open
    }

    /// Memoria formateada en decimal automático.
    #[must_use]
    pub fn memory_text(&self) -> String {
        format_value(
            self.memory,
            Presentation {
                base: OutputBase::Decimal,
                digits: DigitFormat::Auto,
            },
        )
        .unwrap_or_else(|_| "0".to_owned())
    }

    /// Historial de expresiones, de más reciente a más antigua.
    #[must_use]
    pub fn history(&self) -> &[HistoryEntry] {
        &self.history
    }

    /// Modal activo, si lo hay.
    #[must_use]
    pub fn modal(&self) -> Option<&Modal> {
        self.modal.as_ref()
    }

    /// Indica si el prompter está abierto.
    #[must_use]
    pub const fn prompter_open(&self) -> bool {
        self.prompter.is_some()
    }

    /// Indica si la ventana de historial está abierta.
    #[must_use]
    pub const fn history_open(&self) -> bool {
        self.history_open
    }

    pub(crate) fn prompter_help(&self) -> Option<&str> {
        let prompter = self.prompter.as_ref()?;
        prompter
            .entries
            .get(prompter.selected)
            .map(|entry| entry.help.as_str())
    }

    fn shortcut_message(&self, key: &Key, modifiers: Modifiers) -> Option<Message> {
        if self.prompter.is_some() {
            return match key {
                Key::Named(Named::ArrowDown) => Some(Message::PrompterMove(1)),
                Key::Named(Named::ArrowUp) => Some(Message::PrompterMove(-1)),
                Key::Named(Named::Enter) => Some(Message::PrompterConfirm),
                Key::Named(Named::Escape) => Some(Message::PrompterCancel),
                Key::Named(Named::Backspace) => Some(Message::PrompterBackspace),
                Key::Character(text)
                    if !modifiers.command()
                        && !modifiers.alt()
                        && text.chars().all(|character| {
                            character.is_ascii_alphanumeric() || character == '_'
                        }) =>
                {
                    Some(Message::PrompterInput(text.to_string()))
                }
                _ => None,
            };
        }
        // La ayuda de atajos promete que F1 la abre o la cierra; también
        // cuando está abierta y hay un menú desplegado encima.
        if matches!(key, Key::Named(Named::F1))
            && self
                .help_topic
                .is_some_and(|topic| !topic.belongs_to_secondary_window())
        {
            return Some(Message::ToggleHelp);
        }
        if self.active_menu_kind().is_some() {
            if let Some(toggle) = menu_toggle_shortcut(key, modifiers) {
                return Some(toggle);
            }
            let navigation = match key {
                Key::Named(Named::ArrowDown) => Some(Message::MenuMove(1)),
                Key::Named(Named::ArrowUp) => Some(Message::MenuMove(-1)),
                Key::Named(Named::Enter) => Some(Message::MenuConfirm),
                Key::Named(Named::Escape) => Some(Message::MenuCancel),
                _ => None,
            };
            if navigation.is_some() {
                return navigation;
            }
            if self.active_menu_kind().is_some_and(MenuKind::is_top_level) {
                return match key {
                    Key::Named(Named::ArrowLeft) => Some(Message::MenuSwitch(-1)),
                    Key::Named(Named::ArrowRight) => Some(Message::MenuSwitch(1)),
                    _ => None,
                };
            }
            return None;
        }
        // Escape sale de la capa superior de la ventana principal (el prompter
        // y los menús ya lo consumieron arriba). Sin capa, minimiza como siempre.
        if matches!(key, Key::Named(Named::Escape)) {
            if let Some(escape) = self.main_escape_layer_message() {
                return Some(escape);
            }
        }
        if self.blocks_main_input() {
            return None;
        }
        global_shortcut(key, modifiers)
    }

    /// Mensaje con el que Escape cierra la capa superior de la ventana
    /// principal: prompter, menú abierto, aviso/confirmación, Acerca de o la
    /// ayuda de atajos. Devuelve `None` si no hay capa y Escape debe seguir
    /// hasta `global_shortcut` (minimizar).
    fn main_escape_layer_message(&self) -> Option<Message> {
        if self.prompter.is_some() {
            return Some(Message::PrompterCancel);
        }
        if self.active_menu_kind().is_some() {
            return Some(Message::MenuCancel);
        }
        if self.modal.is_some() {
            return Some(Message::ModalCancel);
        }
        if self.about_open {
            return Some(Message::CloseAbout);
        }
        if self
            .help_topic
            .is_some_and(|topic| !topic.belongs_to_secondary_window())
        {
            return Some(Message::CloseHelp);
        }
        None
    }

    /// Mensaje de salida con Escape para una ventana secundaria.
    ///
    /// Actúa como el «Cancelar» o la X de la capa superior de esa ventana:
    /// cierra primero la ayuda contextual, la confirmación del historial o el
    /// formulario del gestor; si no hay ninguna, cierra la propia ventana con
    /// la misma limpieza que su botón Cerrar. La ventana principal no usa esta
    /// función: su Escape pasa por [`Self::shortcut_message`].
    fn escape_message(&self, window: window::Id) -> Option<Message> {
        if self.units_window == Some(window) {
            return Some(if self.help_topic == Some(HelpTopic::Units) {
                Message::CloseHelp
            } else {
                Message::UnitsClose
            });
        }
        if self.column_window == Some(window) {
            return Some(if self.help_topic == Some(HelpTopic::Column) {
                Message::CloseHelp
            } else {
                Message::ColumnClose
            });
        }
        if self.history_window == Some(window) {
            return Some(if matches!(self.modal, Some(Modal::ConfirmHistory(_))) {
                Message::ModalCancel
            } else {
                Message::CloseHistory
            });
        }
        if self.settings_window == Some(window) {
            return Some(if self.help_topic == Some(HelpTopic::Settings) {
                Message::CloseHelp
            } else {
                Message::SettingsCancel
            });
        }
        if self.manager_window == Some(window) {
            if matches!(
                self.help_topic,
                Some(HelpTopic::Functions | HelpTopic::Variables)
            ) {
                return Some(Message::CloseHelp);
            }
            let manager = self.manager.as_ref()?;
            return Some(if manager.function_form.is_some() {
                Message::FunctionFormCancel
            } else if manager.variable_form.is_some() {
                Message::VariableFormCancel
            } else {
                Message::ManagerClose
            });
        }
        None
    }

    pub(crate) fn active_menu_kind(&self) -> Option<MenuKind> {
        if self.digits_menu_open {
            Some(MenuKind::Digits)
        } else if self.file_menu_open {
            Some(MenuKind::File)
        } else if self.edit_menu_open {
            Some(MenuKind::Edit)
        } else if self.tools_menu_open {
            Some(MenuKind::Tools)
        } else if self.options_menu_open {
            Some(MenuKind::Options)
        } else if self.help_menu_open {
            Some(MenuKind::Help)
        } else {
            None
        }
    }

    /// Indica si un menú concreto está abierto; lo usa la barra superior para
    /// dibujar su pestaña como activa.
    pub(crate) fn menu_is_open(&self, menu: MenuKind) -> bool {
        self.active_menu_kind() == Some(menu)
    }

    /// Deja abierto solo el menú indicado (o ninguno) y limpia el resaltado.
    fn set_open_menu(&mut self, menu: Option<MenuKind>) {
        self.tools_menu_open = menu == Some(MenuKind::Tools);
        self.options_menu_open = menu == Some(MenuKind::Options);
        self.file_menu_open = menu == Some(MenuKind::File);
        self.edit_menu_open = menu == Some(MenuKind::Edit);
        self.help_menu_open = menu == Some(MenuKind::Help);
        self.digits_menu_open = menu == Some(MenuKind::Digits);
        self.menu_keyboard_item = None;
    }

    /// Abre o cierra un menú de la barra superior. Con `select_first`, la
    /// primera acción queda resaltada para operar el menú solo con teclado.
    fn toggle_top_menu(&mut self, menu: MenuKind, select_first: bool) {
        if !menu.is_top_level() {
            return;
        }
        if self.active_menu_kind() == Some(menu) {
            self.close_active_menu();
            return;
        }
        self.set_open_menu(Some(menu));
        if select_first {
            self.menu_keyboard_item = Some(0);
        }
    }

    /// Abre o cierra el selector de decimales de la cinta.
    fn toggle_digits_menu(&mut self) {
        if self.digits_menu_open {
            self.set_open_menu(None);
        } else {
            self.set_open_menu(Some(MenuKind::Digits));
        }
    }

    fn digit_menu_message(index: usize) -> Option<Message> {
        [
            Message::SetDigitFormat(DigitFormat::Auto),
            Message::SetDigitFormat(DigitFormat::Fixed(0)),
            Message::SetDigitFormat(DigitFormat::Fixed(1)),
            Message::SetDigitFormat(DigitFormat::Fixed(2)),
            Message::SetDigitFormat(DigitFormat::Fixed(3)),
            Message::SetDigitFormat(DigitFormat::Fixed(4)),
            Message::SetDigitFormat(DigitFormat::Fixed(5)),
            Message::SetDigitFormat(DigitFormat::Fixed(6)),
        ]
        .get(index)
        .cloned()
    }

    fn close_active_menu(&mut self) {
        self.set_open_menu(None);
    }

    /// Aplica un mensaje. Las acciones de interfaz no lanzan tareas externas.
    pub fn update(&mut self, message: Message) -> Task<Message> {
        let previous_editor_lines = self.editor_lines;
        let previous_active = self.active;
        let previous_expression = self.calculators[self.active].expression.clone();
        let previous_content_lines = self.calculators[self.active].content.line_count();
        let previous_fit_text = self.editor_fit_text;
        let previous_scroll_y = self.editor_scroll_y;
        let editor_action_message = matches!(&message, Message::Editor(_));
        let editor_wheel_message = matches!(&message, Message::Editor(Action::Scroll { .. }));
        let editor_scrolled_message = matches!(&message, Message::EditorScrolled(_));
        let mut window_task = Task::none();
        let mut editor_task = Task::none();
        let sync_platform_after = matches!(&message, Message::SettingsSave | Message::SettingsOk);
        let system_event = matches!(
            &message,
            Message::WindowReady
                | Message::WindowHandleReady(_)
                | Message::WindowClosed(_)
                | Message::KeyPressed { .. }
                | Message::WindowKeyPressed { .. }
                | Message::EscapeReleased
        );
        let should_persist = !editor_wheel_message
            && !editor_scrolled_message
            && !matches!(
                &message,
                Message::WindowReady
                    | Message::WindowHandleReady(_)
                    | Message::KeyPressed { .. }
                    | Message::WindowKeyPressed { .. }
                    | Message::EscapeReleased
                    | Message::BeginWindowDrag
                    | Message::BeginSecondaryWindowDrag(_)
                    | Message::MinimizeSecondaryWindow(_)
                    | Message::CloseWindow
                    | Message::BeginEditorResize
                    | Message::EditorResizePointerMoved
                    | Message::EditorResizeSample(_)
                    | Message::EndEditorResize
                    | Message::EditorBarHover(_)
                    | Message::EditorScrolled(_)
                    | Message::ToggleEditorFitText
                    | Message::MinimizeWindow
                    | Message::KeyboardDragMove(_)
            );
        if !matches!(
            &message,
            Message::KeyboardDragStart(_)
                | Message::KeyboardDropSlot(_)
                | Message::KeyboardDragMove(_)
                // Avisos de ciclo de vida de la ventana (creada, enfocada,
                // movida...): no son acciones del usuario y no deben
                // interrumpir un arrastre en curso.
                | Message::WindowReady
                | Message::WindowHandleReady(_)
        ) {
            if let Some(state) = self.settings.as_mut() {
                state.dragging_item = None;
                state.dragging_from_slot = None;
            }
        }
        let keeps_menu = matches!(
            &message,
            Message::ToggleToolsMenu
                | Message::ToggleOptionsMenu
                | Message::ToggleFileMenu
                | Message::ToggleEditMenu
                | Message::ToggleHelpMenu
                | Message::MenuMove(_)
                | Message::MenuHover(_)
                | Message::MenuSwitch(_)
                | Message::MenuShortcut(_)
                | Message::MenuConfirm
                | Message::MenuCancel
                // La barra de altura está debajo de la capa del menú: el
                // puntero puede seguir generando su aviso de entrada/salida.
                | Message::EditorBarHover(_)
        );
        if !system_event && !keeps_menu {
            self.tools_menu_open = false;
            self.options_menu_open = false;
            self.file_menu_open = false;
            self.edit_menu_open = false;
            self.help_menu_open = false;
            self.menu_keyboard_item = None;
        }
        if !system_event
            && !matches!(
                &message,
                Message::ToggleDigitsMenu
                    | Message::MenuMove(_)
                    | Message::MenuHover(_)
                    | Message::MenuSwitch(_)
                    | Message::MenuConfirm
                    | Message::MenuCancel
                    | Message::EditorBarHover(_)
            )
        {
            if self.digits_menu_open {
                self.menu_keyboard_item = None;
            }
            self.digits_menu_open = false;
        }
        match message {
            Message::Editor(action) => editor_task = self.on_editor_action(action),
            Message::KeyPressed { key, modifiers } => {
                if let Some(resolved) = self.shortcut_message(&key, modifiers) {
                    return self.update(resolved);
                }
                return Task::none();
            }
            Message::WindowKeyPressed {
                window,
                key,
                modifiers,
            } => {
                if matches!(key, Key::Named(Named::Escape)) {
                    // Una sola pulsación de Escape ejecuta como mucho una
                    // salida. Mientras la tecla siga mantenida, Windows repite
                    // el keydown; si la primera repetición cerró una ventana
                    // secundaria, el foco ya está en la principal y esa
                    // repetición la minimizaría. Se ignora hasta la suelta.
                    if self.escape_press_used {
                        return Task::none();
                    }
                    if let Some(escape) = self.escape_message(window) {
                        self.escape_press_used = true;
                        return self.update(escape);
                    }
                    let is_main = self.main_window.is_none() || self.main_window == Some(window);
                    if is_main && self.main_escape_layer_message().is_some() {
                        self.escape_press_used = true;
                    }
                }
                if self.units_window == Some(window) {
                    return if matches!(key, Key::Named(Named::F8)) {
                        self.update(Message::UnitsClose)
                    } else {
                        Task::none()
                    };
                }
                if self.column_window == Some(window) {
                    let help_open = self.help_topic == Some(HelpTopic::Column);
                    return if matches!(key, Key::Named(Named::F2)) && !help_open {
                        self.update(Message::ColumnStartEdit)
                    } else {
                        Task::none()
                    };
                }
                if self.history_window == Some(window)
                    || self.settings_window == Some(window)
                    || self.manager_window == Some(window)
                {
                    return Task::none();
                }
                if self.main_window.is_none() || self.main_window == Some(window) {
                    return self.update(Message::KeyPressed { key, modifiers });
                }
                return Task::none();
            }
            Message::EscapeReleased => self.escape_press_used = false,
            Message::Insert(text) => self.insert_text(text),
            Message::Clear => self.clear_current(),
            Message::Undo => self.undo(),
            Message::Redo => self.redo(),
            Message::SelectCalculator(index) => self.select_calculator(index),
            Message::SelectKeyboardSet(index) => {
                if index < 5 {
                    self.keyboard_set = index;
                }
            }
            Message::KeypadSlot(index) => self.press_keypad_slot(index),
            Message::CycleCalculator => {
                let next = (self.active + 1) % self.calculators.len();
                self.select_calculator(next);
            }
            Message::CycleCalculatorBack => {
                let next = (self.active + self.calculators.len() - 1) % self.calculators.len();
                self.select_calculator(next);
            }
            Message::SetAngle(angle) => self.set_angle(angle),
            Message::SetBase(base) => self.set_base(base),
            Message::CycleNumeralSystem => {
                let current = self.calculators[self.active].base;
                let next = match current {
                    OutputBase::Decimal => OutputBase::Hexadecimal,
                    OutputBase::Hexadecimal => OutputBase::Binary,
                    OutputBase::Binary => OutputBase::Octal,
                    OutputBase::Octal => OutputBase::Decimal,
                };
                self.set_base(next);
            }
            Message::CycleAngle => {
                let current = self.calculators[self.active].angle;
                let next = match current {
                    AngleUnit::Degrees => AngleUnit::Radians,
                    AngleUnit::Radians => AngleUnit::Gradians,
                    AngleUnit::Gradians => AngleUnit::Degrees,
                };
                self.set_angle(next);
            }
            Message::ImproveExpression => self.improve_expression(),
            Message::CycleDigitFormat => {
                let current = self.calculators[self.active].digits;
                self.calculators[self.active].digits = match current {
                    DigitFormat::Auto => DigitFormat::Fixed(0),
                    DigitFormat::Fixed(digits) if digits < 6 => DigitFormat::Fixed(digits + 1),
                    DigitFormat::Fixed(_) => DigitFormat::Auto,
                };
                self.recalc_index(self.active);
            }
            Message::ToggleDigitsMenu => {
                self.toggle_digits_menu();
            }
            Message::SetDigitFormat(digits) => {
                self.calculators[self.active].digits = digits;
                self.recalc_index(self.active);
            }
            Message::ToggleDigitGrouping => {
                let calculator = &mut self.calculators[self.active];
                calculator.group_digits = !calculator.group_digits;
                let index = self.active;
                self.recalc_index(index);
            }
            Message::ToggleAlwaysOnTop => {
                self.always_on_top = !self.always_on_top;
                let level = if self.always_on_top {
                    iced::window::Level::AlwaysOnTop
                } else {
                    iced::window::Level::Normal
                };
                let mut level_tasks = Vec::new();
                for id in [
                    self.main_window,
                    self.units_window,
                    self.column_window,
                    self.history_window,
                    self.settings_window,
                    self.manager_window,
                ]
                .into_iter()
                .flatten()
                {
                    level_tasks.push(iced::window::change_level(id, level));
                }
                window_task = Task::batch(level_tasks);
            }
            Message::BeginWindowDrag => {
                window_task = window_drag_task(self.main_window);
            }
            Message::BeginSecondaryWindowDrag(window) => {
                window_task = iced::window::drag(window);
            }
            Message::MinimizeSecondaryWindow(window) => {
                window_task = iced::window::minimize(window, true);
            }
            Message::CloseWindow => {
                window_task = close_window_task(self.main_window);
            }
            Message::BeginEditorResize => {
                if self.editor_resize.is_none() {
                    self.begin_editor_resize();
                }
            }
            Message::EditorResizePointerMoved => {
                if self.editor_resize.is_some() {
                    // La posición de pantalla se lee en el momento de atender
                    // el movimiento, no la del evento (que puede ser anterior).
                    let sample = rhex_platform::pointer_sample(self.window_handle);
                    self.apply_editor_resize_sample(sample);
                }
            }
            Message::EditorResizeSample(sample) => self.apply_editor_resize_sample(sample),
            Message::EndEditorResize => self.end_editor_resize(),
            Message::EditorBarHover(hovered) => {
                // Solo refleja lo que publica `mouse_area`; mientras se
                // arrastra, el estilo activo se decide en la vista con
                // `is_resizing_editor()` aunque el puntero salga de la barra.
                self.editor_bar_hovered = hovered;
                if !hovered && self.editor_resize.is_none() {
                    // Salir de la barra entre dos pulsaciones cancela el
                    // posible doble clic pendiente.
                    self.editor_bar_last_press = None;
                }
            }
            Message::EditorScrolled(y) => {
                self.editor_scroll_y = y.max(0.0);
            }
            Message::ToggleEditorFitText => {
                if self.editor_fit_option_visible() {
                    self.editor_fit_text = !self.editor_fit_text;
                }
            }
            Message::MinimizeWindow => {
                window_task = self
                    .main_window
                    .map_or_else(Task::none, |id| iced::window::minimize(id, true));
            }
            Message::ToggleHelp => self.toggle_help(),
            Message::OpenHelp(topic) => self.open_help(topic),
            Message::CloseHelp => self.help_topic = None,
            Message::MemoryPlus => self.memory_plus(),
            Message::MemoryMinus => self.memory_minus(),
            Message::MemoryRecall => self.memory_recall(),
            Message::MemoryClear => self.memory = Extended::ZERO,
            Message::CarryResult => self.carry_result(),
            Message::OpenHistory => window_task = self.open_history(),
            Message::AddHistory => self.add_history(),
            Message::CloseHistory => window_task = self.close_history_window(),
            Message::HistoryClick(index) => self.history_click(index),
            Message::HistoryDelete(index) => self.history_delete(index),
            Message::OpenPrompter => self.open_prompter(),
            Message::PrompterMove(delta) => self.move_prompter(delta),
            Message::PrompterConfirm => self.confirm_prompter(),
            Message::PrompterCancel => self.cancel_prompter(),
            Message::PrompterInput(text) => self.filter_prompter(Some(&text)),
            Message::PrompterBackspace => self.filter_prompter(None),
            Message::PrompterClick(index) => self.click_prompter(index),
            Message::ModalAccept => {
                let history_confirmation = matches!(self.modal, Some(Modal::ConfirmHistory(_)));
                self.modal_accept();
                if history_confirmation {
                    window_task = self.close_history_window();
                }
            }
            Message::ModalCancel => self.modal = None,
            Message::OpenFunctionsManager => {
                window_task = self.open_manager(ManagerKind::Functions);
            }
            Message::OpenVariablesManager => {
                window_task = self.open_manager(ManagerKind::Variables);
            }
            Message::ManagerClose => window_task = self.close_manager_window(),
            Message::ManagerTab(tab) => {
                if let Some(manager) = self.manager.as_mut() {
                    manager.tab = tab;
                    manager.selected = None;
                }
            }
            Message::ManagerFilter(filter) => {
                if let Some(manager) = self.manager.as_mut() {
                    manager.filter = filter;
                    manager.selected = None;
                }
            }
            Message::ManagerSelect(target) => {
                if let Some(manager) = self.manager.as_mut() {
                    manager.selected = Some(target);
                }
            }
            Message::ManagerNew => self.manager_new(),
            Message::ManagerEdit => self.manager_edit(),
            Message::ManagerDelete => self.manager_delete(),
            Message::ManagerInsert => {
                self.manager_insert();
                if self.manager.is_none() {
                    window_task = self.close_manager_window();
                }
            }
            Message::ManagerToggleClear => {
                if let Some(manager) = self.manager.as_mut() {
                    manager.clear_expression = !manager.clear_expression;
                }
            }
            Message::FunctionFormField(field, value) => {
                if let Some(form) = self
                    .manager
                    .as_mut()
                    .and_then(|manager| manager.function_form.as_mut())
                {
                    match field {
                        FunctionField::Name => {
                            if form.editing.is_none() {
                                form.name = value;
                            }
                        }
                        FunctionField::Parameters => form.parameters = value,
                        FunctionField::Formula => form.formula = value,
                        FunctionField::Author => form.author = value,
                        FunctionField::Description => form.description = value,
                    }
                }
            }
            Message::FunctionFormSave => self.save_function_form(),
            Message::FunctionFormCancel => {
                if let Some(manager) = self.manager.as_mut() {
                    manager.function_form = None;
                }
            }
            Message::VariableFormField(field, value) => {
                if let Some(form) = self
                    .manager
                    .as_mut()
                    .and_then(|manager| manager.variable_form.as_mut())
                {
                    match field {
                        VariableField::Name => form.name = value,
                        VariableField::Value => form.value = value,
                    }
                }
            }
            Message::VariableFormSave => self.save_variable_form(),
            Message::VariableFormCancel => {
                if let Some(manager) = self.manager.as_mut() {
                    manager.variable_form = None;
                }
            }
            Message::OpenUnitsConverter => window_task = self.open_units_window(),
            Message::UnitsClose => window_task = self.close_units_window(),
            Message::UnitsCategory(index) => {
                if index < categories().len() {
                    if let Some(state) = self.units.as_mut() {
                        state.category = index;
                        state.left = 0;
                        state.right = 0;
                    }
                }
            }
            Message::UnitsAmount(amount) => {
                if let Some(state) = self.units.as_mut() {
                    state.amount = amount;
                }
            }
            Message::UnitsSelectLeft(index) => {
                if let Some(state) = self.units.as_mut() {
                    if index < categories()[state.category].units().len() {
                        state.left = index;
                    }
                }
            }
            Message::UnitsSelectRight(index) => {
                if let Some(state) = self.units.as_mut() {
                    if index < categories()[state.category].units().len() {
                        state.right = index;
                    }
                }
            }
            Message::ToggleToolsMenu => {
                self.toggle_top_menu(MenuKind::Tools, false);
            }
            Message::ToggleOptionsMenu => {
                self.toggle_top_menu(MenuKind::Options, false);
            }
            Message::ToggleFileMenu => {
                self.toggle_top_menu(MenuKind::File, false);
            }
            Message::ToggleEditMenu => {
                self.toggle_top_menu(MenuKind::Edit, false);
            }
            Message::ToggleHelpMenu => {
                self.toggle_top_menu(MenuKind::Help, false);
            }
            Message::MenuShortcut(menu) => self.toggle_top_menu(menu, true),
            Message::OpenAbout => self.open_about(),
            Message::CloseAbout => self.about_open = false,
            Message::MenuHover(index) => {
                if let Some(menu) = self.active_menu_kind() {
                    if index < menu.len() {
                        self.menu_keyboard_item = Some(index);
                    }
                }
            }
            Message::MenuSwitch(delta) => {
                if let Some(menu) = self.active_menu_kind().filter(|menu| menu.is_top_level()) {
                    if let Some(next) = menu.cycle(delta) {
                        self.set_open_menu(Some(next));
                        self.menu_keyboard_item = Some(0);
                    }
                }
            }
            Message::MenuMove(delta) => {
                if let Some(menu) = self.active_menu_kind() {
                    let len = menu.len();
                    let step = usize::try_from(delta.unsigned_abs()).unwrap_or(usize::MAX);
                    let next = match self.menu_keyboard_item {
                        Some(current) if delta >= 0 => (current + step) % len,
                        Some(current) => (current + len - step % len) % len,
                        None if delta > 0 => 0,
                        None => len - 1,
                    };
                    self.menu_keyboard_item = Some(next);
                }
            }
            Message::MenuConfirm => {
                if let (Some(menu), Some(index)) =
                    (self.active_menu_kind(), self.menu_keyboard_item)
                {
                    let message = if menu == MenuKind::Digits {
                        Self::digit_menu_message(index)
                    } else {
                        menu.action_at(index).map(MenuAction::message)
                    };
                    if let Some(message) = message {
                        return self.update(message);
                    }
                }
            }
            Message::MenuCancel => self.close_active_menu(),
            Message::ExitApplication => {
                rhex_platform::request_tray_exit();
                window_task = iced::exit();
            }
            Message::OpenSettings => window_task = self.open_settings(),
            Message::SettingsCancel => window_task = self.close_settings_window(),
            Message::SettingsSave => {
                self.apply_settings_draft(false);
            }
            Message::SettingsOk => {
                self.apply_settings_draft(true);
                if self.settings.is_none() {
                    window_task = self.close_settings_window();
                }
            }
            Message::SettingsToggleRemember(toggle) => {
                if let Some(state) = self.settings.as_mut() {
                    match toggle {
                        RememberToggle::Angle => state.draft.angle = !state.draft.angle,
                        RememberToggle::NumeralSystem => {
                            state.draft.numeral_system = !state.draft.numeral_system;
                        }
                        RememberToggle::Expression => {
                            state.draft.expression = !state.draft.expression;
                        }
                        RememberToggle::Memory => state.draft.memory = !state.draft.memory,
                    }
                    state.saved = false;
                }
            }
            Message::SettingsTab(tab) => {
                if let Some(state) = self.settings.as_mut() {
                    state.tab = tab;
                    state.selected_item = None;
                    state.selected_slot = None;
                }
            }
            Message::SettingsSelectLanguage(language) => {
                if let Some(state) = self.settings.as_mut() {
                    state.language = language;
                    state.registry_error = None;
                    state.saved = false;
                }
            }
            Message::KeyboardConfigureSet(index) => {
                if let Some(state) = self.settings.as_mut() {
                    if index < 5 {
                        state.keyboard_set = index;
                        state.selected_slot = None;
                    }
                }
            }
            Message::KeyboardSelectInventory(slot) => {
                if let Some(state) = self.settings.as_mut() {
                    state.selected_item = Some(slot);
                }
            }
            Message::KeyboardDragStart(slot) => {
                if let Some(state) = self.settings.as_mut() {
                    state.selected_item = Some(slot);
                    state.dragging_item = Some(slot);
                    state.dragging_from_slot = None;
                }
            }
            Message::KeyboardDropSlot(index) => {
                if let Some(state) = self.settings.as_mut() {
                    let source = state.dragging_from_slot.take();
                    let dragged = state.dragging_item.take();
                    if index < 24 {
                        if let Some(item) = dragged {
                            if let Some(source) = source.filter(|source| *source < 24) {
                                if source != index {
                                    let target =
                                        state.keyboards[state.keyboard_set].slots[index].take();
                                    state.keyboards[state.keyboard_set].slots[index] = Some(item);
                                    state.keyboards[state.keyboard_set].slots[source] = target;
                                    state.selected_item = None;
                                    state.selected_slot = Some(index);
                                    state.saved = false;
                                }
                            } else {
                                state.keyboards[state.keyboard_set].slots[index] = Some(item);
                                state.selected_item = None;
                                state.selected_slot = Some(index);
                                state.saved = false;
                            }
                        }
                    }
                }
            }
            Message::KeyboardDragCancel => {
                // Soltar fuera de una posición, salir del panel o cancelar
                // oculta también la tecla flotante: su última posición ya no
                // representa al puntero.
                if let Some(state) = self.settings.as_mut() {
                    state.drag_pointer = None;
                }
            }
            Message::KeyboardDragMove(pointer) => {
                if let Some(state) = self.settings.as_mut() {
                    state.drag_pointer = Some(pointer);
                }
            }
            Message::KeyboardClickSlot(index) => {
                if let Some(state) = self.settings.as_mut() {
                    if index < 24 {
                        if let Some(item) = state.selected_item.take() {
                            state.keyboards[state.keyboard_set].slots[index] = Some(item);
                            state.saved = false;
                        } else if let Some(item) = state.keyboards[state.keyboard_set].slots[index]
                        {
                            state.dragging_item = Some(item);
                            state.dragging_from_slot = Some(index);
                        }
                        state.selected_slot = Some(index);
                    }
                }
            }
            Message::KeyboardClearSlot => {
                if let Some(state) = self.settings.as_mut() {
                    if let Some(index) = state.selected_slot.take() {
                        if index < 24 {
                            state.keyboards[state.keyboard_set].slots[index] = None;
                            state.saved = false;
                        }
                    }
                }
            }
            Message::KeyboardResetAll => {
                if let Some(state) = self.settings.as_mut() {
                    state.keyboards = default_keyboards();
                    state.keyboard_set = 0;
                    state.selected_item = None;
                    state.selected_slot = None;
                    state.saved = false;
                }
            }
            Message::SettingsSelectGroupSeparator(separator) => {
                if let Some(state) = self.settings.as_mut() {
                    if storage::GROUP_SEPARATORS.contains(&separator) {
                        state.group_separator = separator;
                        state.saved = false;
                    }
                }
            }
            Message::SettingsToggleAutoStart => {
                if let Some(state) = self.settings.as_mut() {
                    state.auto_start = !state.auto_start;
                    state.registry_error = None;
                    state.saved = false;
                }
            }
            Message::SettingsToggleShowHints => {
                if let Some(state) = self.settings.as_mut() {
                    state.show_hints = !state.show_hints;
                    state.saved = false;
                }
            }
            Message::SettingsToggleSnapToBorders => {
                if let Some(state) = self.settings.as_mut() {
                    state.snap_to_borders = !state.snap_to_borders;
                    state.saved = false;
                }
            }
            Message::SettingsToggleTrayActive => {
                if let Some(state) = self.settings.as_mut() {
                    state.tray_active = !state.tray_active;
                    state.saved = false;
                }
            }
            Message::SettingsToggleMinimizeToTray => {
                if let Some(state) = self.settings.as_mut() {
                    state.minimize_to_tray = !state.minimize_to_tray;
                    state.saved = false;
                }
            }
            Message::SettingsToggleDarkMode => {
                if let Some(state) = self.settings.as_mut() {
                    state.appearance = match state.appearance {
                        Appearance::Light => Appearance::Dark,
                        Appearance::Dark => Appearance::Light,
                    };
                    state.saved = false;
                }
            }
            Message::WindowReady => {
                if !self.window_ready {
                    self.window_ready = true;
                    if let Some(main_window) = self.main_window {
                        let level_task = if self.always_on_top {
                            iced::window::change_level(
                                main_window,
                                iced::window::Level::AlwaysOnTop,
                            )
                        } else {
                            Task::none()
                        };
                        window_task = Task::batch(vec![
                            window_task,
                            level_task,
                            app_icon_task(main_window),
                            tray_sync_task(
                                main_window,
                                self.tray_active,
                                self.minimize_to_tray,
                                self.language,
                            ),
                            snap_sync_task(main_window, self.snap_to_borders),
                            instance_listener_task(main_window),
                            center_window_task(main_window),
                            window_handle_task(main_window),
                        ]);
                    }
                }
            }
            Message::WindowClosed(window) => {
                if self.main_window == Some(window) {
                    self.main_window = None;
                    window_task = iced::exit();
                } else if self.units_window == Some(window) {
                    self.units_window = None;
                    self.units = None;
                    if self.help_topic == Some(HelpTopic::Units) {
                        self.help_topic = None;
                    }
                } else if self.column_window == Some(window) {
                    self.column_window = None;
                    self.remember_column();
                    self.column = None;
                    if self.help_topic == Some(HelpTopic::Column) {
                        self.help_topic = None;
                    }
                } else if self.history_window == Some(window) {
                    self.history_window = None;
                    self.history_open = false;
                    self.history_armed = None;
                    if matches!(self.modal, Some(Modal::ConfirmHistory(_))) {
                        self.modal = None;
                    }
                } else if self.settings_window == Some(window) {
                    self.settings_window = None;
                    self.settings = None;
                    if self.help_topic == Some(HelpTopic::Settings) {
                        self.help_topic = None;
                    }
                } else if self.manager_window == Some(window) {
                    self.manager_window = None;
                    self.manager = None;
                    if matches!(
                        self.help_topic,
                        Some(HelpTopic::Functions | HelpTopic::Variables)
                    ) {
                        self.help_topic = None;
                    }
                }
            }
            Message::WindowHandleReady(raw_id) => {
                self.window_handle = isize::try_from(raw_id).unwrap_or(0);
            }
            Message::OpenColumnOfNumbers => window_task = self.open_column(),
            Message::ColumnClose => window_task = self.close_column(),
            Message::ColumnSelect(index) => {
                if let Some(state) = self.column.as_mut() {
                    if index < state.rows.len() {
                        state.selected = Some(index);
                        state.editing = None;
                    }
                }
            }
            Message::ColumnStartEdit => {
                if let Some(state) = self.column.as_mut() {
                    if let Some(index) = state.selected {
                        if let Some(text) = state.rows.get(index).cloned() {
                            state.editing = Some(ColumnEdit { index, text });
                            state.settings_open = false;
                        }
                    }
                }
            }
            Message::ColumnEditText(text) => {
                if let Some(edit) = self
                    .column
                    .as_mut()
                    .and_then(|state| state.editing.as_mut())
                {
                    edit.text = text;
                }
            }
            Message::ColumnCommit => self.commit_column_edit(),
            Message::ColumnInsertBelow => {
                if let Some(state) = self.column.as_mut() {
                    if state.rows.len() >= storage::MAX_COLUMN_ROWS {
                        state.notice = Some(COLUMN_ROW_LIMIT_NOTICE);
                    } else {
                        let index = state
                            .selected
                            .filter(|index| *index < state.rows.len())
                            .map_or(state.rows.len(), |index| index + 1);
                        state.rows.insert(index, String::new());
                        state.selected = Some(index);
                        state.editing = Some(ColumnEdit {
                            index,
                            text: String::new(),
                        });
                        state.settings_open = false;
                        state.notice = None;
                    }
                }
            }
            Message::ColumnDeleteSelected => {
                if let Some(state) = self.column.as_mut() {
                    if let Some(index) = state.selected.filter(|index| *index < state.rows.len()) {
                        state.rows.remove(index);
                        state.selected = if state.rows.is_empty() {
                            None
                        } else {
                            Some(index.min(state.rows.len() - 1))
                        };
                        state.editing = Some(ColumnEdit {
                            index: state.rows.len(),
                            text: String::new(),
                        });
                        state.notice = None;
                    }
                }
            }
            Message::ColumnClear => {
                if let Some(state) = self.column.as_mut() {
                    state.rows.clear();
                    state.selected = None;
                    state.editing = Some(ColumnEdit {
                        index: 0,
                        text: String::new(),
                    });
                    state.notice = None;
                }
            }
            Message::ColumnToggleSettings => {
                if let Some(state) = self.column.as_mut() {
                    state.settings_open = !state.settings_open;
                }
            }
            Message::ColumnSetOperator(operator) => {
                if let Some(state) = self.column.as_mut() {
                    state.operator = operator;
                }
            }
            Message::ColumnSetAngle(angle) => {
                if let Some(state) = self.column.as_mut() {
                    state.angle = angle;
                }
            }
        }
        let active_changed = self.active != previous_active;
        let content_changed = !active_changed
            && (self.calculators[self.active].expression != previous_expression
                || self.calculators[self.active].content.line_count() != previous_content_lines);
        let fit_changed = self.editor_fit_text != previous_fit_text;
        if content_changed || active_changed || fit_changed {
            self.sync_editor_layout(content_changed);
            if active_changed {
                self.editor_scroll_y = 0.0;
            }
        }
        let lines_changed = self.editor_lines != previous_editor_lines;
        let should_follow_caret = !editor_wheel_message
            && (editor_action_message
                || content_changed
                || active_changed
                || fit_changed
                || lines_changed);
        if should_follow_caret {
            self.ensure_editor_caret_visible();
        }
        let scroll_changed = (self.editor_scroll_y - previous_scroll_y).abs() > 0.001;
        if !editor_wheel_message
            && !editor_scrolled_message
            && (should_follow_caret || scroll_changed)
        {
            editor_task = Task::batch(vec![editor_task, self.editor_scroll_task()]);
        }
        if should_persist {
            self.persist_all_and_report();
        }
        if sync_platform_after {
            if let Some(main_window) = self.main_window {
                window_task = Task::batch(vec![
                    window_task,
                    tray_sync_task(
                        main_window,
                        self.tray_active,
                        self.minimize_to_tray,
                        self.language,
                    ),
                    snap_sync_task(main_window, self.snap_to_borders),
                ]);
            }
        }
        if lines_changed {
            window_task = Task::batch(vec![
                window_task,
                resize_window_task(self.main_window, self.editor_lines),
            ]);
        }
        Task::batch(vec![window_task, editor_task])
    }

    /// Guarda todos los datos y convierte cualquier fallo en un aviso visible.
    ///
    /// Se evita reabrir el mismo aviso tras cada pulsación: si el usuario lo
    /// acepta mientras el fallo continúa, no reaparece hasta que el error
    /// cambie, se resuelva o vuelva a producirse tras un guardado correcto.
    fn persist_all_and_report(&mut self) {
        let mut errors = Vec::new();
        if let Err(error) = self.persist() {
            errors.push(error_with_context(
                self.language,
                "Sesión: {}",
                &error.localized(self.language),
            ));
        }
        if let Err(error) = self.persist_user_data() {
            errors.push(error_with_context(
                self.language,
                "Funciones y variables: {}",
                &error.localized(self.language),
            ));
        }
        if let Err(error) = self.persist_settings() {
            errors.push(error_with_context(
                self.language,
                "Ajustes: {}",
                &error.localized(self.language),
            ));
        }
        if let Err(error) = self.persist_keyboards() {
            errors.push(error_with_context(
                self.language,
                "Teclados: {}",
                &localize_runtime(self.language, &error),
            ));
        }
        if let Err(error) = self.persist_column() {
            errors.push(error_with_context(
                self.language,
                "Columna: {}",
                &error.localized(self.language),
            ));
        }
        if errors.is_empty() {
            self.reported_persistence_error = None;
            return;
        }
        let key = format!("guardado:{}", errors.join("\n"));
        if self.reported_persistence_error.as_deref() == Some(key.as_str()) {
            return;
        }
        self.reported_persistence_error = Some(key);
        self.modal = Some(Modal::Message {
            title: tr(self.language, "No se pudieron guardar los datos").to_owned(),
            body: tf(
                self.language,
                "No se pudieron guardar todos los cambios:\n{}",
                &[&errors.join("\n")],
            ),
        });
    }

    fn recalc_index(&mut self, index: usize) {
        self.calculators[index].last_value = None;
        self.calculators[index].result_text = None;
        self.calculators[index].error = None;
        let expression = self.calculators[index].expression.trim().to_owned();
        if expression.is_empty() {
            self.calculators[index].error =
                Some(UiError::new(tr(self.language, "Falta una fórmula.")));
            return;
        }
        let settings = EvalSettings {
            angle: self.calculators[index].angle,
            presentation: Presentation {
                base: self.calculators[index].base,
                digits: self.calculators[index].digits,
            },
        };
        let outcome = self
            .build_session(settings)
            .and_then(|session| session.evaluate(&expression));
        match outcome {
            Ok(value) => match format_number_with_separator(
                value,
                settings.presentation,
                self.calculators[index].group_digits,
                self.group_separator,
            ) {
                Ok(text) => {
                    self.calculators[index].last_value = Some(value);
                    self.calculators[index].result_text = Some(text);
                }
                Err(error) => {
                    self.calculators[index].error = Some(UiError::from_eval(self.language, &error));
                }
            },
            Err(error) if error.kind() == ErrorKind::FloatingPointOverflow => {
                self.modal = Some(Modal::Message {
                    title: tr(self.language, "Desbordamiento").to_owned(),
                    body: tr(self.language, "Desbordamiento de punto flotante.").to_owned(),
                });
            }
            Err(error) => {
                self.calculators[index].error = Some(UiError::from_eval(self.language, &error));
            }
        }
    }

    fn build_session(&self, settings: EvalSettings) -> Result<Session, EvalError> {
        let mut session = Session::new();
        session.set_settings(settings);
        for variable in &self.user_data.variables {
            session.define_variable(&variable.name, variable.value)?;
        }
        for function in &self.user_data.functions {
            let parameters: Vec<&str> = function.parameters.iter().map(String::as_str).collect();
            session.define_function(&function.name, &parameters, &function.formula)?;
        }
        Ok(session)
    }

    fn recalc_all(&mut self) {
        for index in 0..self.calculators.len() {
            self.recalc_index(index);
        }
    }

    fn replace_expression(&mut self, index: usize, text: &str, record_undo: bool) {
        self.replace_expression_at(index, text, text.len(), record_undo);
    }

    fn replace_expression_at(
        &mut self,
        index: usize,
        text: &str,
        cursor: usize,
        record_undo: bool,
    ) {
        if self.calculators[index].expression == text {
            return;
        }
        if record_undo {
            let previous = self.calculators[index].editor_snapshot();
            self.calculators[index].undo.push(previous);
            self.calculators[index].redo.clear();
        }
        self.set_content_at(index, text, cursor);
        self.recalc_index(index);
    }

    fn set_content(&mut self, index: usize, text: &str) {
        self.set_content_at(index, text, text.len());
    }

    fn set_content_at(&mut self, index: usize, text: &str, cursor: usize) {
        text.clone_into(&mut self.calculators[index].expression);
        let mut content = text_editor::Content::with_text(text);
        let mut target = cursor.min(text.len());
        while target > 0 && !text.is_char_boundary(target) {
            target -= 1;
        }
        let steps = text[..target].chars().count();
        content.perform(Action::Move(Motion::DocumentStart));
        for _ in 0..steps {
            content.perform(Action::Move(Motion::Right));
        }
        self.calculators[index].content = content;
    }

    /// Restaura una instantánea del editor, incluidos los saltos de línea
    /// finales que no forman parte de la expresión lógica.
    fn restore_editor_snapshot(&mut self, index: usize, snapshot: &EditorSnapshot) {
        let mut content = text_editor::Content::with_text(&snapshot.expression);
        let base_lines = content.line_count();
        content.perform(Action::Move(Motion::DocumentEnd));
        for _ in base_lines..snapshot.lines {
            content.perform(Action::Edit(Edit::Enter));
        }
        self.calculators[index]
            .expression
            .clone_from(&snapshot.expression);
        self.calculators[index].content = content;
        self.recalc_index(index);
    }

    fn on_editor_action(&mut self, action: Action) -> Task<Message> {
        if let Action::Scroll { lines } = action {
            let viewport_height = editor_height_for_lines(self.editor_lines);
            let content_height = line_pixels(self.editor_rows);
            let max_scroll = (content_height - viewport_height).max(0.0);
            self.editor_scroll_y =
                (self.editor_scroll_y + signed_line_pixels(lines)).clamp(0.0, max_scroll);
            return self.editor_scroll_task();
        }
        if self.prompter.is_some() {
            self.cancel_prompter();
        }
        let index = self.active;
        let before = self.calculators[index].editor_snapshot();
        self.calculators[index].content.perform(action);
        let after = editor_text(&self.calculators[index].content);
        let after_lines = self.calculators[index].content.line_count();
        if before.expression != after || before.lines != after_lines {
            self.calculators[index].undo.push(before);
            self.calculators[index].redo.clear();
            self.calculators[index].expression = after;
            self.recalc_index(index);
        }
        Task::none()
    }

    fn insert_text(&mut self, text: &str) {
        if self.prompter.is_some() {
            self.cancel_prompter();
        }
        let index = self.active;
        let before = self.calculators[index].editor_snapshot();
        self.calculators[index]
            .content
            .perform(Action::Edit(Edit::Paste(Arc::new(text.to_owned()))));
        let after = editor_text(&self.calculators[index].content);
        let after_lines = self.calculators[index].content.line_count();
        if before.expression != after || before.lines != after_lines {
            self.calculators[index].undo.push(before);
            self.calculators[index].redo.clear();
            self.calculators[index].expression = after;
            self.recalc_index(index);
        }
    }

    fn clear_current(&mut self) {
        if self.prompter.is_some() {
            self.cancel_prompter();
        }
        let index = self.active;
        if self.calculators[index].expression.is_empty() {
            return;
        }
        let before = self.calculators[index].editor_snapshot();
        if self.calculators[index].content.selection().is_some() {
            // La ayuda original describe C como «borrar toda la expresión o
            // su parte seleccionada».
            self.calculators[index]
                .content
                .perform(Action::Edit(Edit::Delete));
        } else {
            self.set_content(index, "");
        }
        let after = editor_text(&self.calculators[index].content);
        if after == before.expression
            && self.calculators[index].content.line_count() == before.lines
        {
            return;
        }
        self.calculators[index].undo.push(before);
        self.calculators[index].redo.clear();
        self.calculators[index].expression = after;
        self.recalc_index(index);
    }

    fn undo(&mut self) {
        if self.prompter.is_some() {
            self.cancel_prompter();
        }
        let index = self.active;
        let Some(previous) = self.calculators[index].undo.pop() else {
            return;
        };
        let current = self.calculators[index].editor_snapshot();
        self.calculators[index].redo.push(current);
        self.restore_editor_snapshot(index, &previous);
    }

    fn redo(&mut self) {
        if self.prompter.is_some() {
            self.cancel_prompter();
        }
        let index = self.active;
        let Some(next) = self.calculators[index].redo.pop() else {
            return;
        };
        let current = self.calculators[index].editor_snapshot();
        self.calculators[index].undo.push(current);
        self.restore_editor_snapshot(index, &next);
    }

    fn select_calculator(&mut self, index: usize) {
        if index >= self.calculators.len() {
            return;
        }
        if self.prompter.is_some() {
            self.cancel_prompter();
        }
        self.history_open = false;
        self.history_armed = None;
        self.modal = None;
        self.active = index;
    }

    fn press_keypad_slot(&mut self, index: usize) {
        let Some(Some(key)) = self.keyboards[self.keyboard_set].slots.get(index).copied() else {
            return;
        };
        self.insert_text(key.insertion());
    }

    fn set_angle(&mut self, angle: AngleUnit) {
        self.calculators[self.active].angle = angle;
        self.recalc_index(self.active);
    }

    fn set_base(&mut self, base: OutputBase) {
        self.calculators[self.active].base = base;
        self.recalc_index(self.active);
    }

    fn improve_expression(&mut self) {
        let index = self.active;
        let original = self.calculators[index].expression.clone();
        let bytes = original.as_bytes();
        let mut improved = String::with_capacity(original.len());
        let mut cursor = 0usize;
        while cursor < bytes.len() {
            let byte = bytes[cursor];
            if byte.is_ascii_alphabetic() || byte == b'_' {
                let start = cursor;
                cursor += 1;
                while cursor < bytes.len()
                    && (bytes[cursor].is_ascii_alphanumeric() || bytes[cursor] == b'_')
                {
                    cursor += 1;
                }
                let token = &original[start..cursor];
                let canonical = builtin_functions()
                    .iter()
                    .find(|function| function.name.eq_ignore_ascii_case(token))
                    .map(|function| function.name)
                    .or_else(|| {
                        builtin_constants()
                            .iter()
                            .copied()
                            .find(|name| name.eq_ignore_ascii_case(token))
                    })
                    .or_else(|| {
                        self.user_data
                            .functions
                            .iter()
                            .find(|function| function.name.eq_ignore_ascii_case(token))
                            .map(|function| function.name.as_str())
                    })
                    .or_else(|| {
                        self.user_data
                            .variables
                            .iter()
                            .find(|variable| variable.name.eq_ignore_ascii_case(token))
                            .map(|variable| variable.name.as_str())
                    });
                improved.push_str(canonical.unwrap_or(token));
            } else {
                let character = original[cursor..]
                    .chars()
                    .next()
                    .expect("posición de byte válida en la expresión");
                improved.push(character);
                cursor += character.len_utf8();
            }
        }
        if improved != original {
            self.replace_expression(index, &improved, true);
        }
    }

    fn memory_plus(&mut self) {
        self.memory_combine(true);
    }

    fn memory_minus(&mut self) {
        self.memory_combine(false);
    }

    fn memory_combine(&mut self, add: bool) {
        let calculator = &self.calculators[self.active];
        if calculator.error.is_some() {
            return;
        }
        let Some(value) = calculator.last_value else {
            return;
        };
        let result = if add {
            self.memory.add(value)
        } else {
            self.memory.sub(value)
        };
        if !result.is_finite() {
            self.modal = Some(Modal::Message {
                title: tr(self.language, "Desbordamiento").to_owned(),
                body: tr(self.language, "Desbordamiento de punto flotante.").to_owned(),
            });
            return;
        }
        self.memory = result;
    }

    fn memory_recall(&mut self) {
        let text = self.memory_text();
        self.insert_text(&text);
    }

    fn carry_result(&mut self) {
        let Some(value) = self.calculators[self.active].last_value else {
            return;
        };
        let Ok(text) = format_value(
            value,
            Presentation {
                base: OutputBase::Decimal,
                digits: DigitFormat::Auto,
            },
        ) else {
            return;
        };
        // La ayuda original define Ctrl+Enter como «set result as math
        // expression»: el resultado sustituye a la expresión completa, no se
        // concatena en la posición del cursor. El botón y la entrada de menú
        // comparten esta acción en el original.
        self.replace_expression(self.active, &text, true);
    }

    fn open_history(&mut self) -> Task<Message> {
        if self.modal.is_some() {
            return Task::none();
        }
        if self.history_window.is_some() {
            return self.close_history_window();
        }
        if self.prompter.is_some() {
            self.cancel_prompter();
        }
        self.history_open = true;
        self.history_armed = None;
        let level = if self.always_on_top {
            iced::window::Level::AlwaysOnTop
        } else {
            iced::window::Level::Normal
        };
        let (window, open_task) = iced::window::open(history_window_settings(level));
        self.history_window = Some(window);
        open_task.then(|_| Task::none())
    }

    fn close_history_window(&mut self) -> Task<Message> {
        let window = self.history_window.take();
        self.history_open = false;
        self.history_armed = None;
        if matches!(self.modal, Some(Modal::ConfirmHistory(_))) {
            self.modal = None;
        }
        window.map_or_else(Task::none, iced::window::close)
    }

    fn add_history(&mut self) {
        let calculator = &self.calculators[self.active];
        let (Some(result), None) = (&calculator.result_text, &calculator.error) else {
            self.modal = Some(Modal::Message {
                title: tr(self.language, "Historial").to_owned(),
                body: tr(
                    self.language,
                    "Solo se guardan expresiones con un resultado válido.",
                )
                .to_owned(),
            });
            return;
        };
        if calculator.expression.trim().is_empty() {
            return;
        }
        self.history.insert(
            0,
            HistoryEntry {
                expression: calculator.expression.clone(),
                result: result.clone(),
            },
        );
        self.history.truncate(storage::MAX_HISTORY);
        self.history_armed = None;
        self.modal = Some(Modal::Message {
            title: tr(self.language, "Historial").to_owned(),
            body: tr(self.language, "La expresión se ha añadido al historial.").to_owned(),
        });
    }

    fn history_click(&mut self, index: usize) {
        if index >= self.history.len() {
            return;
        }
        if self.history_armed == Some(index) {
            self.history_armed = None;
            self.modal = Some(Modal::ConfirmHistory(index));
        } else {
            self.history_armed = Some(index);
        }
    }

    fn history_delete(&mut self, index: usize) {
        if index < self.history.len() {
            self.history.remove(index);
        }
        self.history_armed = None;
    }

    fn modal_accept(&mut self) {
        if let Some(Modal::ConfirmHistory(index)) = self.modal.take() {
            if let Some(entry) = self.history.get(index).cloned() {
                self.history_open = false;
                self.history_armed = None;
                self.replace_expression(self.active, &entry.expression, true);
            }
        }
    }

    fn open_prompter(&mut self) {
        if self.prompter.is_some() || self.modal.is_some() {
            return;
        }
        let index = self.active;
        let original = self.calculators[index].expression.clone();
        let (line, column) = self.calculators[index].content.cursor_position();
        let cursor = cursor_byte_offset(&original, line, column);
        let (token_start, token_end) = prompter_token_bounds(&original, cursor);
        let partial = &original[token_start..token_end];
        let all_entries = prompter_entries(&self.user_data);
        let matched = if partial.is_empty() {
            None
        } else {
            let lower = partial.to_ascii_lowercase();
            all_entries
                .iter()
                .position(|entry| entry.name.to_ascii_lowercase().starts_with(&lower))
        };
        let selected = matched.unwrap_or(0);
        let preview_active = matched.is_some();
        let entries = all_entries.clone();
        if preview_active && !entries.is_empty() {
            let mut preview = original.clone();
            preview.replace_range(token_start..token_end, &entries[selected].name);
            let preview_cursor = token_start + entries[selected].name.len();
            self.replace_expression_at(index, &preview, preview_cursor, false);
        }
        let window_start = selected.saturating_sub(PrompterState::VISIBLE_ROWS / 2);
        self.prompter = Some(PrompterState {
            original,
            cursor,
            token_start,
            token_end,
            preview_active,
            selected,
            window_start,
            armed_click: None,
            filter: String::new(),
            all_entries,
            initial_selected: selected,
            initial_preview_active: preview_active,
            entries,
        });
    }

    fn move_prompter(&mut self, delta: i32) {
        let Some(prompter) = self.prompter.as_mut() else {
            return;
        };
        if prompter.entries.is_empty() {
            return;
        }
        let length = i32::try_from(prompter.entries.len()).expect("catálogo corto");
        prompter.selected = (i32::try_from(prompter.selected).expect("índice corto") + delta)
            .rem_euclid(length) as usize;
        prompter.armed_click = None;
        prompter.keep_selection_visible();
        let preview = prompter.preview_active.then(|| {
            let mut text = prompter.original.clone();
            let name = &prompter.entries[prompter.selected].name;
            text.replace_range(prompter.token_start..prompter.token_end, name);
            (text, prompter.token_start + name.len())
        });
        if let Some((preview, cursor)) = preview {
            self.replace_expression_at(self.active, &preview, cursor, false);
        }
    }

    fn click_prompter(&mut self, index: usize) {
        let Some(prompter) = self.prompter.as_mut() else {
            return;
        };
        if index >= prompter.entries.len() {
            return;
        }
        prompter.selected = index;
        prompter.keep_selection_visible();
        let confirm = prompter.armed_click == Some(index);
        prompter.armed_click = if confirm { None } else { Some(index) };
        let preview = prompter.preview_active.then(|| {
            let mut text = prompter.original.clone();
            let name = &prompter.entries[prompter.selected].name;
            text.replace_range(prompter.token_start..prompter.token_end, name);
            (text, prompter.token_start + name.len())
        });
        if confirm {
            self.confirm_prompter();
        } else if let Some((preview, cursor)) = preview {
            self.replace_expression_at(self.active, &preview, cursor, false);
        }
    }

    fn filter_prompter(&mut self, addition: Option<&str>) {
        let index = self.active;
        let outcome = {
            let Some(prompter) = self.prompter.as_mut() else {
                return;
            };
            match addition {
                Some(text) => prompter.filter.push_str(text),
                None => {
                    prompter.filter.pop();
                }
            }
            let filter_lower = prompter.filter.to_ascii_lowercase();
            if filter_lower.is_empty() {
                prompter.entries.clone_from(&prompter.all_entries);
                prompter.selected = prompter
                    .initial_selected
                    .min(prompter.entries.len().saturating_sub(1));
                prompter.preview_active = prompter.initial_preview_active;
            } else {
                prompter.entries = prompter
                    .all_entries
                    .iter()
                    .filter(|entry| entry.name.to_ascii_lowercase().starts_with(&filter_lower))
                    .cloned()
                    .collect();
                prompter.selected = 0;
                prompter.preview_active = !prompter.entries.is_empty();
            }
            prompter.window_start = 0;
            prompter.armed_click = None;
            if prompter.preview_active {
                prompter.entries.get(prompter.selected).map(|entry| {
                    let mut text = prompter.original.clone();
                    text.replace_range(prompter.token_start..prompter.token_end, &entry.name);
                    (text, prompter.token_start + entry.name.len())
                })
            } else {
                None
            }
        };
        if let Some((preview, cursor)) = outcome {
            self.replace_expression_at(index, &preview, cursor, false);
        } else if let Some(prompter) = self.prompter.as_ref() {
            let original = prompter.original.clone();
            let cursor = prompter.cursor;
            self.replace_expression_at(index, &original, cursor, false);
        }
    }

    fn confirm_prompter(&mut self) {
        let Some(prompter) = self.prompter.take() else {
            return;
        };
        let index = self.active;
        if prompter.entries.is_empty() {
            self.replace_expression_at(index, &prompter.original, prompter.cursor, false);
            return;
        }
        let chosen = prompter.entries[prompter.selected].name.clone();
        let mut text = prompter.original.clone();
        text.replace_range(prompter.token_start..prompter.token_end, &chosen);
        let cursor = prompter.token_start + chosen.len();
        let current = self.calculators[index].expression.clone();
        self.replace_expression_at(index, &text, cursor, false);
        if text != prompter.original || current != prompter.original {
            self.calculators[index]
                .undo
                .push(EditorSnapshot::plain(&prompter.original));
            self.calculators[index].redo.clear();
        }
    }

    fn cancel_prompter(&mut self) {
        let Some(prompter) = self.prompter.take() else {
            return;
        };
        self.replace_expression_at(self.active, &prompter.original, prompter.cursor, false);
    }

    fn open_manager(&mut self, kind: ManagerKind) -> Task<Message> {
        if let Some(window) = self.manager_window {
            if self
                .manager
                .as_ref()
                .is_some_and(|manager| manager.kind == kind)
            {
                return focus_window_task(window);
            }
            let close_old = iced::window::close(window);
            self.manager_window = None;
            self.manager = None;
            if matches!(
                self.help_topic,
                Some(HelpTopic::Functions | HelpTopic::Variables)
            ) {
                self.help_topic = None;
            }
            let open_new = self.spawn_manager_window(kind);
            return Task::batch(vec![close_old, open_new]);
        }
        self.spawn_manager_window(kind)
    }

    fn spawn_manager_window(&mut self, kind: ManagerKind) -> Task<Message> {
        self.manager = Some(ManagerState {
            kind,
            selected: None,
            filter: String::new(),
            tab: FunctionTab::All,
            clear_expression: false,
            function_form: None,
            variable_form: None,
        });
        let level = if self.always_on_top {
            iced::window::Level::AlwaysOnTop
        } else {
            iced::window::Level::Normal
        };
        let settings = match kind {
            ManagerKind::Functions => functions_window_settings(level),
            ManagerKind::Variables => variables_window_settings(level),
        };
        let (window, open_task) = iced::window::open(settings);
        self.manager_window = Some(window);
        open_task.then(|_| Task::none())
    }

    fn close_manager_window(&mut self) -> Task<Message> {
        let window = self.manager_window.take();
        self.manager = None;
        if matches!(
            self.help_topic,
            Some(HelpTopic::Functions | HelpTopic::Variables)
        ) {
            self.help_topic = None;
        }
        window.map_or_else(Task::none, iced::window::close)
    }

    fn open_settings(&mut self) -> Task<Message> {
        if let Some(window) = self.settings_window {
            return focus_window_task(window);
        }
        self.settings = Some(SettingsState {
            draft: self.remember,
            language: self.language,
            appearance: self.appearance,
            saved: false,
            tab: SettingsTab::General,
            keyboards: self.keyboards,
            keyboard_set: self.keyboard_set,
            selected_item: None,
            dragging_item: None,
            dragging_from_slot: None,
            drag_pointer: None,
            selected_slot: None,
            group_separator: self.group_separator,
            auto_start: self.auto_start,
            registry_error: None,
            show_hints: self.show_hints,
            snap_to_borders: self.snap_to_borders,
            tray_active: self.tray_active,
            minimize_to_tray: self.minimize_to_tray,
        });
        let level = if self.always_on_top {
            iced::window::Level::AlwaysOnTop
        } else {
            iced::window::Level::Normal
        };
        let (window, open_task) = iced::window::open(settings_window_settings(level));
        self.settings_window = Some(window);
        open_task.then(|_| Task::none())
    }

    fn close_settings_window(&mut self) -> Task<Message> {
        let window = self.settings_window.take();
        self.settings = None;
        if self.help_topic == Some(HelpTopic::Settings) {
            self.help_topic = None;
        }
        window.map_or_else(Task::none, iced::window::close)
    }

    fn apply_settings_draft(&mut self, close: bool) {
        let Some(state) = self.settings.as_ref() else {
            return;
        };
        let desired_auto_start = state.auto_start;
        let desired_language = state.language;
        let registry_error = if self.auto_start_registry
            && auto_start_sync_needed(self.auto_start, desired_auto_start)
        {
            sync_auto_start(desired_auto_start, desired_language).err()
        } else {
            None
        };
        let failed = registry_error.is_some();
        if let Some(state) = self.settings.as_mut() {
            self.language = desired_language;
            self.appearance = state.appearance;
            self.remember = state.draft;
            self.keyboards = state.keyboards;
            self.group_separator = state.group_separator;
            self.auto_start = desired_auto_start;
            self.show_hints = state.show_hints;
            self.snap_to_borders = state.snap_to_borders;
            self.tray_active = state.tray_active;
            self.minimize_to_tray = state.minimize_to_tray;
            state.registry_error = registry_error;
            state.saved = !failed;
        }
        self.reported_persistence_error = None;
        for index in 0..self.calculators.len() {
            self.recalc_index(index);
        }
        let _ = self.persist_settings();
        let _ = self.persist_keyboards();
        if close && !failed {
            self.settings = None;
        }
    }

    fn open_units_window(&mut self) -> Task<Message> {
        if let Some(window) = self.units_window {
            return focus_window_task(window);
        }
        self.units = Some(UnitsState::default());
        let level = if self.always_on_top {
            iced::window::Level::AlwaysOnTop
        } else {
            iced::window::Level::Normal
        };
        let (window, open_task) = iced::window::open(units_window_settings(level));
        self.units_window = Some(window);
        open_task.then(|_| Task::none())
    }

    fn close_units_window(&mut self) -> Task<Message> {
        let window = self.units_window.take();
        self.units = None;
        if self.help_topic == Some(HelpTopic::Units) {
            self.help_topic = None;
        }
        window.map_or_else(Task::none, iced::window::close)
    }

    fn open_column(&mut self) -> Task<Message> {
        if let Some(window) = self.column_window {
            return focus_window_task(window);
        }
        let editing = Some(ColumnEdit {
            index: self.column_saved.rows.len(),
            text: String::new(),
        });
        self.column = Some(ColumnState {
            rows: self.column_saved.rows.clone(),
            editing,
            selected: None,
            operator: self.column_saved.operator,
            angle: self.column_saved.angle,
            settings_open: false,
            notice: None,
        });
        let level = if self.always_on_top {
            iced::window::Level::AlwaysOnTop
        } else {
            iced::window::Level::Normal
        };
        let (window, open_task) = iced::window::open(column_window_settings(level));
        self.column_window = Some(window);
        open_task.then(|_| Task::none())
    }

    fn close_column(&mut self) -> Task<Message> {
        let window = self.column_window.take();
        if self.column.is_some() {
            self.remember_column();
            self.column = None;
        }
        if self.help_topic == Some(HelpTopic::Column) {
            self.help_topic = None;
        }
        window.map_or_else(Task::none, iced::window::close)
    }

    fn toggle_help(&mut self) {
        if self
            .help_topic
            .is_some_and(|topic| !topic.belongs_to_secondary_window())
        {
            self.help_topic = None;
            return;
        }
        if self.prompter.is_some() {
            self.cancel_prompter();
        }
        self.modal = None;
        self.tools_menu_open = false;
        self.options_menu_open = false;
        self.about_open = false;
        self.help_topic = Some(HelpTopic::Shortcuts);
    }

    fn open_about(&mut self) {
        if self.prompter.is_some() {
            self.cancel_prompter();
        }
        self.modal = None;
        self.tools_menu_open = false;
        self.options_menu_open = false;
        if self
            .help_topic
            .is_some_and(|topic| !topic.belongs_to_secondary_window())
        {
            self.help_topic = None;
        }
        self.about_open = true;
    }

    fn open_help(&mut self, topic: HelpTopic) {
        self.about_open = false;
        self.help_topic = Some(topic);
    }

    fn commit_column_edit(&mut self) {
        let Some(state) = self.column.as_mut() else {
            return;
        };
        let Some(edit) = state.editing.as_ref() else {
            return;
        };
        let normalized = normalize_column_row(&edit.text, state.operator);
        if edit.index < state.rows.len() {
            let committed_index = edit.index;
            state.rows[committed_index] = normalized;
            state.selected = Some(committed_index);
        } else if normalized.is_empty() {
            state.selected = None;
        } else if state.rows.len() >= storage::MAX_COLUMN_ROWS {
            // En el máximo se conserva el texto en edición para que el aviso
            // no haga perder lo escrito; el borrado de filas sigue disponible.
            state.notice = Some(COLUMN_ROW_LIMIT_NOTICE);
            return;
        } else {
            state.rows.push(normalized);
            state.selected = Some(state.rows.len() - 1);
        }
        state.editing = Some(ColumnEdit {
            index: state.rows.len(),
            text: String::new(),
        });
        state.notice = None;
    }

    fn manager_new(&mut self) {
        let Some(manager) = self.manager.as_mut() else {
            return;
        };
        match manager.kind {
            ManagerKind::Functions => {
                manager.function_form = Some(FunctionForm {
                    editing: None,
                    name: String::new(),
                    parameters: "x".to_owned(),
                    formula: String::new(),
                    author: "unknown".to_owned(),
                    description: String::new(),
                    error: None,
                });
            }
            ManagerKind::Variables => {
                manager.variable_form = Some(VariableForm {
                    editing: None,
                    name: String::new(),
                    value: String::new(),
                    error: None,
                });
            }
        }
    }

    fn manager_edit(&mut self) {
        let (kind, selected) = match self.manager.as_ref() {
            Some(manager) => (manager.kind, manager.selected.clone()),
            None => return,
        };
        match (kind, selected) {
            (ManagerKind::Functions, Some(ManagerTarget::UserFunction(lower))) => {
                let Some(index) = self
                    .user_data
                    .functions
                    .iter()
                    .position(|function| function.name.eq_ignore_ascii_case(&lower))
                else {
                    return;
                };
                let function = &self.user_data.functions[index];
                if let Some(manager) = self.manager.as_mut() {
                    manager.function_form = Some(FunctionForm {
                        editing: Some(index),
                        name: function.name.clone(),
                        parameters: function.parameters.join(", "),
                        formula: function.formula.clone(),
                        author: function.author.clone(),
                        description: function.description.clone(),
                        error: None,
                    });
                }
            }
            (ManagerKind::Variables, Some(ManagerTarget::UserVariable(lower))) => {
                let Some(index) = self
                    .user_data
                    .variables
                    .iter()
                    .position(|variable| variable.name.eq_ignore_ascii_case(&lower))
                else {
                    return;
                };
                let variable = &self.user_data.variables[index];
                if let Some(manager) = self.manager.as_mut() {
                    manager.variable_form = Some(VariableForm {
                        editing: Some(index),
                        name: variable.name.clone(),
                        value: variable.value_text.clone(),
                        error: None,
                    });
                }
            }
            _ => {}
        }
    }

    fn manager_delete(&mut self) {
        let Some(manager) = self.manager.as_mut() else {
            return;
        };
        match (manager.kind, manager.selected.clone()) {
            (ManagerKind::Functions, Some(ManagerTarget::UserFunction(lower))) => {
                if let Some(index) = self
                    .user_data
                    .functions
                    .iter()
                    .position(|function| function.name.eq_ignore_ascii_case(&lower))
                {
                    self.user_data.functions.remove(index);
                    self.recalc_all();
                }
            }
            (ManagerKind::Variables, Some(ManagerTarget::UserVariable(lower))) => {
                if let Some(index) = self
                    .user_data
                    .variables
                    .iter()
                    .position(|variable| variable.name.eq_ignore_ascii_case(&lower))
                {
                    self.user_data.variables.remove(index);
                    self.recalc_all();
                }
            }
            _ => {}
        }
        if let Some(manager) = self.manager.as_mut() {
            manager.selected = None;
        }
    }

    fn manager_insert(&mut self) {
        let Some(manager) = self.manager.as_ref() else {
            return;
        };
        let Some(target) = manager.selected.clone() else {
            return;
        };
        let clear = manager.clear_expression;
        let name = match target {
            ManagerTarget::BuiltinFunction(name) | ManagerTarget::BuiltinConstant(name) => {
                Some(name)
            }
            ManagerTarget::UserFunction(lower) => self
                .user_data
                .functions
                .iter()
                .find(|function| function.name.eq_ignore_ascii_case(&lower))
                .map(|function| function.name.clone()),
            ManagerTarget::UserVariable(lower) => self
                .user_data
                .variables
                .iter()
                .find(|variable| variable.name.eq_ignore_ascii_case(&lower))
                .map(|variable| variable.name.clone()),
        };
        let Some(name) = name else {
            return;
        };
        self.manager = None;
        if clear {
            self.clear_current();
        }
        self.insert_text(&name);
    }

    fn save_function_form(&mut self) {
        let Some(mut form) = self
            .manager
            .as_mut()
            .and_then(|manager| manager.function_form.take())
        else {
            return;
        };
        let name = form.name.trim().to_owned();
        let parameters: Vec<String> = form
            .parameters
            .split(|character: char| {
                character == ',' || character == ';' || character.is_whitespace()
            })
            .filter(|parameter| !parameter.is_empty())
            .map(str::to_owned)
            .collect();
        let formula = form.formula.trim().to_owned();
        let author = if form.author.trim().is_empty() {
            "unknown".to_owned()
        } else {
            form.author.trim().to_owned()
        };
        let description = form.description.trim().to_owned();
        let mut error = None;
        if name.is_empty() {
            error = Some(tr(self.language, "El nombre de la función es obligatorio.").to_owned());
        } else if formula.is_empty() {
            error = Some(tr(self.language, "La fórmula es obligatoria.").to_owned());
        } else if description.chars().count() > 255 {
            error = Some(
                tr(
                    self.language,
                    "La descripción admite como máximo 255 caracteres.",
                )
                .to_owned(),
            );
        } else if form.editing.is_none()
            && self.user_data.functions.len() >= storage::MAX_USER_ITEMS
        {
            error = Some(tf(
                self.language,
                "Se alcanzó el máximo de {} funciones de usuario.",
                &[&storage::MAX_USER_ITEMS.to_string()],
            ));
        } else if self
            .user_data
            .functions
            .iter()
            .enumerate()
            .any(|(index, function)| {
                Some(index) != form.editing && function.name.eq_ignore_ascii_case(&name)
            })
        {
            error = Some(
                tr(
                    self.language,
                    "Ya existe una función de usuario con ese nombre.",
                )
                .to_owned(),
            );
        }
        if error.is_none() {
            let candidate_function = UserFunction {
                name: name.clone(),
                parameters: parameters.clone(),
                formula: formula.clone(),
                author: author.clone(),
                description: description.clone(),
            };
            let mut candidate = self.user_data.clone();
            if let Some(index) = form.editing {
                if let Some(slot) = candidate.functions.get_mut(index) {
                    slot.name.clone_from(&name);
                    slot.parameters.clone_from(&parameters);
                    slot.formula.clone_from(&formula);
                    slot.author.clone_from(&author);
                    slot.description.clone_from(&description);
                } else {
                    error =
                        Some(tr(self.language, "La función seleccionada ya no existe.").to_owned());
                }
            } else {
                candidate.functions.push(candidate_function);
            }
            if error.is_none() {
                match candidate.validate() {
                    Ok(()) => {
                        self.user_data = candidate;
                        self.recalc_all();
                        if let Some(manager) = self.manager.as_mut() {
                            manager.function_form = None;
                            manager.selected =
                                Some(ManagerTarget::UserFunction(name.to_ascii_lowercase()));
                        }
                        return;
                    }
                    Err(_) => {
                        error = Some(
                            tr(
                                self.language,
                                "Revisa el nombre, las variables formales y la fórmula.",
                            )
                            .to_owned(),
                        );
                    }
                }
            }
        }
        form.error = error;
        if let Some(manager) = self.manager.as_mut() {
            manager.function_form = Some(form);
        }
    }

    fn save_variable_form(&mut self) {
        let Some(mut form) = self
            .manager
            .as_mut()
            .and_then(|manager| manager.variable_form.take())
        else {
            return;
        };
        let name = form.name.trim().to_owned();
        let value_text = form.value.trim().to_owned();
        let mut error = None;
        let value = if name.is_empty() {
            error = Some(tr(self.language, "El nombre de la variable es obligatorio.").to_owned());
            None
        } else if value_text.is_empty() {
            error = Some(tr(self.language, "El valor es obligatorio.").to_owned());
            None
        } else {
            match Extended::from_decimal(&value_text.replace(',', ".")) {
                Ok(value) if value.is_finite() => Some(value),
                _ => {
                    error = Some(
                        tr(self.language, "El valor debe ser un número decimal válido.").to_owned(),
                    );
                    None
                }
            }
        };
        if error.is_none()
            && self
                .user_data
                .variables
                .iter()
                .enumerate()
                .any(|(index, variable)| {
                    Some(index) != form.editing && variable.name.eq_ignore_ascii_case(&name)
                })
        {
            error = Some(
                tr(
                    self.language,
                    "Ya existe una variable de usuario con ese nombre.",
                )
                .to_owned(),
            );
        }
        if error.is_none()
            && form.editing.is_none()
            && self.user_data.variables.len() >= storage::MAX_USER_ITEMS
        {
            error = Some(tf(
                self.language,
                "Se alcanzó el máximo de {} variables de usuario.",
                &[&storage::MAX_USER_ITEMS.to_string()],
            ));
        }
        if let (None, Some(value)) = (&error, value) {
            let candidate_variable = UserVariable {
                name: name.clone(),
                value,
                value_text: value_text.clone(),
            };
            let mut candidate = self.user_data.clone();
            if let Some(index) = form.editing {
                if let Some(slot) = candidate.variables.get_mut(index) {
                    slot.name.clone_from(&name);
                    slot.value = value;
                    slot.value_text.clone_from(&value_text);
                } else {
                    error = Some(
                        tr(self.language, "La variable seleccionada ya no existe.").to_owned(),
                    );
                }
            } else {
                candidate.variables.push(candidate_variable);
            }
            if error.is_none() {
                match candidate.validate() {
                    Ok(()) => {
                        self.user_data = candidate;
                        self.recalc_all();
                        if let Some(manager) = self.manager.as_mut() {
                            manager.variable_form = None;
                            manager.selected =
                                Some(ManagerTarget::UserVariable(name.to_ascii_lowercase()));
                        }
                        return;
                    }
                    Err(_) => {
                        error = Some(
                            tr(self.language, "Revisa el nombre y el valor de la variable.")
                                .to_owned(),
                        );
                    }
                }
            }
        }
        form.error = error;
        if let Some(manager) = self.manager.as_mut() {
            manager.variable_form = Some(form);
        }
    }
}

/// El editor de iced representa el final de línea como un `\n` final.
/// La expresión lógica no lo incluye.
fn editor_text(content: &text_editor::Content) -> String {
    let mut text = content.text();
    while matches!(text.chars().last(), Some('\n' | '\r')) {
        text.pop();
    }
    text
}

/// Convierte la posición (línea, columna) del editor de iced en un byte de la
/// expresión lógica, que no incluye el salto de línea final que añade iced.
fn cursor_byte_offset(text: &str, line: usize, column: usize) -> usize {
    let mut offset = 0usize;
    for (index, current) in text.split('\n').enumerate() {
        if index == line {
            let mut position = (offset + column).min(offset + current.len());
            while position > offset && !text.is_char_boundary(position) {
                position -= 1;
            }
            return position;
        }
        offset += current.len() + 1;
    }
    text.len()
}

/// Devuelve el tramo del identificador que rodea al cursor.
fn prompter_token_bounds(text: &str, cursor: usize) -> (usize, usize) {
    let bytes = text.as_bytes();
    let mut cursor = cursor.min(bytes.len());
    while cursor > 0 && !text.is_char_boundary(cursor) {
        cursor -= 1;
    }
    let mut start = cursor;
    while start > 0 && (bytes[start - 1].is_ascii_alphanumeric() || bytes[start - 1] == b'_') {
        start -= 1;
    }
    let mut end = cursor;
    while end < bytes.len() && (bytes[end].is_ascii_alphanumeric() || bytes[end] == b'_') {
        end += 1;
    }
    (start, end)
}

/// Atajos globales de la ventana principal.
///
/// Se atienden aunque el foco no esté en el editor. `App::shortcut_message`
/// decide antes si hay una capa que deba bloquearlos, si el prompter consume
/// las flechas/Enter/Escape o si F2 pertenece a la columna de números.
fn menu_toggle_shortcut<S: AsRef<str>>(key: &Key<S>, modifiers: Modifiers) -> Option<Message> {
    if !modifiers.alt() || modifiers.command() {
        return None;
    }
    let Key::Character(character) = key else {
        return None;
    };
    let letter = character.as_ref();
    if letter.eq_ignore_ascii_case("f") {
        Some(Message::MenuShortcut(MenuKind::File))
    } else if letter.eq_ignore_ascii_case("e") {
        Some(Message::MenuShortcut(MenuKind::Edit))
    } else if letter.eq_ignore_ascii_case("t") {
        Some(Message::MenuShortcut(MenuKind::Tools))
    } else if letter.eq_ignore_ascii_case("o") {
        Some(Message::MenuShortcut(MenuKind::Options))
    } else if letter.eq_ignore_ascii_case("h") {
        Some(Message::MenuShortcut(MenuKind::Help))
    } else {
        None
    }
}

fn global_shortcut<S: AsRef<str>>(key: &Key<S>, modifiers: Modifiers) -> Option<Message> {
    if let Some(toggle) = menu_toggle_shortcut(key, modifiers) {
        return Some(toggle);
    }
    if modifiers.command() {
        if modifiers.shift() {
            let message = match key {
                Key::Character(character) if matches!(character.as_ref(), "+" | "=") => {
                    Some(Message::MemoryPlus)
                }
                Key::Character(character) if matches!(character.as_ref(), "-" | "_") => {
                    Some(Message::MemoryMinus)
                }
                Key::Character(character) if character.as_ref().eq_ignore_ascii_case("c") => {
                    Some(Message::MemoryClear)
                }
                Key::Character(character) if character.as_ref().eq_ignore_ascii_case("r") => {
                    Some(Message::MemoryRecall)
                }
                Key::Character(character) if character.as_ref().eq_ignore_ascii_case("z") => {
                    Some(Message::Redo)
                }
                Key::Named(Named::Tab) => Some(Message::CycleCalculatorBack),
                _ => None,
            };
            if message.is_some() {
                return message;
            }
        }
        let message = match key {
            Key::Character(character) if character.as_ref() == "z" => Some(Message::Undo),
            Key::Character(character) if character.as_ref() == "y" => Some(Message::Redo),
            Key::Character(character) if character.as_ref() == "h" => Some(Message::OpenHistory),
            Key::Character(character) if character.as_ref() == "q" => {
                Some(Message::CycleNumeralSystem)
            }
            Key::Character(character) if character.as_ref() == "w" => Some(Message::CycleAngle),
            Key::Character(character) if character.as_ref() == "i" => {
                Some(Message::ImproveExpression)
            }
            Key::Character(character) if character.as_ref() == "0" => Some(Message::Insert("000")),
            Key::Character(character) if character.as_ref() == "t" => {
                Some(Message::ToggleAlwaysOnTop)
            }
            Key::Character(character) if matches!(character.as_ref(), "~" | "`") => {
                Some(Message::ToggleDigitGrouping)
            }
            Key::Named(Named::Insert) => Some(Message::AddHistory),
            Key::Named(Named::Tab) => Some(Message::CycleCalculator),
            Key::Named(Named::Delete) => Some(Message::Clear),
            Key::Named(Named::Enter) => Some(Message::CarryResult),
            Key::Character(digit) if matches!(digit.as_ref(), "1" | "2" | "3" | "4" | "5") => Some(
                Message::SelectKeyboardSet(usize::from(digit.as_ref().as_bytes()[0] - b'1')),
            ),
            _ => None,
        };
        if message.is_some() {
            return message;
        }
    }
    match key {
        Key::Named(Named::F1) => Some(Message::ToggleHelp),
        Key::Named(Named::F2) => Some(Message::OpenFunctionsManager),
        Key::Named(Named::F3) => Some(Message::OpenVariablesManager),
        Key::Named(Named::F8) => Some(Message::OpenUnitsConverter),
        Key::Named(Named::F9) => Some(Message::CycleDigitFormat),
        Key::Named(Named::Escape) => Some(Message::MinimizeWindow),
        _ => None,
    }
}

/// Enlaces de teclado del editor: los atajos se dejan sin enlazar aquí porque
/// los atiende la suscripción global una sola vez. Espacio sigue abriendo el
/// prompter solo cuando el editor tiene el foco. El resto conserva el
/// comportamiento estándar de edición, selección y portapapeles de iced.
pub fn editor_key_binding(
    prompter_open: bool,
    input_blocked: bool,
) -> impl Fn(text_editor::KeyPress) -> Option<Binding<Message>> + 'static {
    move |press| {
        if press.status != text_editor::Status::Focused {
            return Binding::from_key_press(press);
        }
        if prompter_open {
            return None;
        }
        if input_blocked {
            return None;
        }
        if global_shortcut(&press.key.as_ref(), press.modifiers).is_some() {
            // La suscripción global publica el mensaje una sola vez. Devolver
            // None aquí también evita que el editor aplique el atajo estándar
            // de iced (por ejemplo, Ctrl+Z) además del nuestro.
            return None;
        }
        if matches!(press.key.as_ref(), Key::Named(Named::Space))
            || press.text.as_deref() == Some(" ")
        {
            return Some(Binding::Custom(Message::OpenPrompter));
        }
        Binding::from_key_press(press)
    }
}

const AUTO_START_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const AUTO_START_VALUE: &str = "rHEXelon";

fn startup_command(executable: &Path) -> String {
    format!("\"{}\"", executable.display())
}

/// Configuración de la ventana nativa e independiente del conversor.
pub(crate) fn units_window_settings(level: window::Level) -> window::Settings {
    fixed_secondary_window_settings(UNITS_WINDOW_WIDTH, UNITS_WINDOW_HEIGHT, level)
}

/// Configuración de la ventana nativa e independiente de la columna.
pub(crate) fn column_window_settings(level: window::Level) -> window::Settings {
    fixed_secondary_window_settings(COLUMN_WINDOW_WIDTH, COLUMN_WINDOW_HEIGHT, level)
}

fn history_window_settings(level: window::Level) -> window::Settings {
    fixed_secondary_window_settings(HISTORY_WINDOW_WIDTH, HISTORY_WINDOW_HEIGHT, level)
}

fn settings_window_settings(level: window::Level) -> window::Settings {
    fixed_secondary_window_settings(SETTINGS_WINDOW_WIDTH, SETTINGS_WINDOW_HEIGHT, level)
}

fn functions_window_settings(level: window::Level) -> window::Settings {
    fixed_secondary_window_settings(MANAGER_WINDOW_WIDTH, FUNCTIONS_WINDOW_HEIGHT, level)
}

fn variables_window_settings(level: window::Level) -> window::Settings {
    fixed_secondary_window_settings(MANAGER_WINDOW_WIDTH, VARIABLES_WINDOW_HEIGHT, level)
}

fn fixed_secondary_window_settings(
    width: f32,
    height: f32,
    level: window::Level,
) -> window::Settings {
    window::Settings {
        size: iced::Size::new(width, height),
        position: window::Position::Centered,
        resizable: false,
        // Las ventanas secundarias usan la misma barra de título propia que la
        // calculadora: mismo azul, misma marca y mismos botones.
        decorations: false,
        level,
        icon: crate::window_icon(),
        ..window::Settings::default()
    }
}

/// Restaura, si estaba minimizada, y trae al frente una ventana ya abierta.
fn focus_window_task(window: window::Id) -> Task<Message> {
    Task::batch(vec![
        iced::window::minimize(window, false),
        iced::window::gain_focus(window),
    ])
}

/// Arrastra la ventana principal desde su barra de título propia.
fn window_drag_task(window: Option<window::Id>) -> Task<Message> {
    window.map_or_else(Task::none, iced::window::drag)
}

/// Obtiene una sola vez el HWND nativo de la ventana principal y lo entrega
/// como `Message::WindowHandleReady`. Con él, `pointer_sample` puede leer el
/// cursor de forma síncrona al atender cada movimiento durante el arrastre.
fn window_handle_task(window: window::Id) -> Task<Message> {
    iced::window::get_raw_id::<Message>(window)
        .then(|raw_id| Task::done(Message::WindowHandleReady(raw_id)))
}

/// Pide el cierre normal mediante `WM_CLOSE`; solo usa el cierre directo de
/// iced como respaldo si no se pudo publicar el mensaje nativo.
fn close_window_task(window: Option<window::Id>) -> Task<Message> {
    window.map_or_else(Task::none, |id| {
        iced::window::get_raw_id::<Message>(id).then(move |raw_id| {
            let hwnd = isize::try_from(raw_id).unwrap_or(0);
            if rhex_platform::request_window_close(hwnd) {
                Task::none()
            } else {
                iced::window::close(id)
            }
        })
    })
}

/// Recoloca la ventana si hace falta para que el nuevo alto quepa en el área
/// de trabajo **conservando el borde superior**: al crecer, la ventana se
/// extiende hacia abajo y el pie con la barra baja con ella; solo si el nuevo
/// alto no cabe donde está se desplaza hacia arriba lo necesario. Justo
/// después la redimensiona al alto de las líneas visibles.
fn resize_window_task(window: Option<window::Id>, lines: usize) -> Task<Message> {
    let size = window_size_for_lines(lines);
    window.map_or_else(Task::none, |id| {
        iced::window::get_raw_id::<Message>(id).then(move |raw_id| {
            let hwnd = isize::try_from(raw_id).unwrap_or(0);
            let move_task: Task<Message> =
                rhex_platform::position_for_resize(hwnd, size.width, size.height)
                    .map_or_else(Task::none, |(x, y)| {
                        iced::window::move_to(id, iced::Point::new(x, y))
                    });
            // Ambas son acciones de efecto sin salida; se despachan en el
            // mismo lote y iced las aplica antes del siguiente redibujado.
            Task::batch(vec![move_task, iced::window::resize(id, size)])
        })
    })
}

/// Tarea que aplica el icono de bandeja y el minimizado a la ventana principal.
pub(crate) fn tray_sync_task(
    window: window::Id,
    active: bool,
    minimize_to_tray: bool,
    language: Language,
) -> Task<Message> {
    iced::window::get_raw_id::<Message>(window).then(move |raw_id| {
        let hwnd = isize::try_from(raw_id).unwrap_or(0);
        let _ = rhex_platform::sync_tray_icon(
            hwnd,
            active,
            minimize_to_tray,
            tr(language, "Mostrar"),
            tr(language, "Salir"),
        );
        Task::none()
    })
}

/// Tarea que aplica el icono propio como icono grande y pequeño de la ventana.
pub(crate) fn app_icon_task(window: window::Id) -> Task<Message> {
    iced::window::get_raw_id::<Message>(window).then(|raw_id| {
        let hwnd = isize::try_from(raw_id).unwrap_or(0);
        let _ = rhex_platform::apply_app_icon(hwnd);
        Task::none()
    })
}

/// Tarea que instala o actualiza el ajuste nativo de la ventana a los bordes.
pub(crate) fn snap_sync_task(window: window::Id, enabled: bool) -> Task<Message> {
    iced::window::get_raw_id::<Message>(window).then(move |raw_id| {
        let hwnd = isize::try_from(raw_id).unwrap_or(0);
        let _ = rhex_platform::sync_window_snap(hwnd, enabled, 12.0);
        Task::none()
    })
}

/// Tarea que instala el oyente del mensaje de activación de otra instancia.
fn instance_listener_task(window: window::Id) -> Task<Message> {
    iced::window::get_raw_id::<Message>(window).then(move |raw_id| {
        let hwnd = isize::try_from(raw_id).unwrap_or(0);
        let _ = rhex_platform::install_single_instance_listener(hwnd);
        Task::none()
    })
}

/// Tarea que corrige el centrado inicial usando el tamaño exterior real.
fn center_window_task(window: window::Id) -> Task<Message> {
    iced::window::get_raw_id::<Message>(window).then(move |raw_id| {
        let hwnd = isize::try_from(raw_id).unwrap_or(0);
        rhex_platform::center_window_on_screen(hwnd).map_or_else(Task::none, |(x, y)| {
            iced::window::move_to(window, iced::Point::new(x, y))
        })
    })
}

fn sync_auto_start(enabled: bool, language: Language) -> Result<(), String> {
    let hkcu = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER);
    if enabled {
        let (key, _) = hkcu.create_subkey(AUTO_START_KEY).map_err(|error| {
            error_with_context(
                language,
                "No se pudo abrir el registro de inicio: {}",
                &error,
            )
        })?;
        let executable = std::env::current_exe().map_err(|error| {
            error_with_context(
                language,
                "No se pudo obtener la ruta de rHEXelon: {}",
                &error,
            )
        })?;
        key.set_value(AUTO_START_VALUE, &startup_command(&executable))
            .map_err(|error| {
                error_with_context(
                    language,
                    "No se pudo activar el inicio con Windows: {}",
                    &error,
                )
            })?;
        return Ok(());
    }

    // Desactivar no debe escribir si no hay nada que borrar: abrir el Registro
    // con permisos de escritura puede fallar en un proceso confinado.
    let key = match hkcu.open_subkey(AUTO_START_KEY) {
        Ok(key) => key,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => {
            return Err(error_with_context(
                language,
                "No se pudo abrir el registro de inicio: {}",
                &error,
            ));
        }
    };
    match key.get_raw_value(AUTO_START_VALUE) {
        Ok(_) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => {
            return Err(error_with_context(
                language,
                "No se pudo consultar el inicio con Windows: {}",
                &error,
            ));
        }
    }
    let (key, _) = hkcu.create_subkey(AUTO_START_KEY).map_err(|error| {
        error_with_context(
            language,
            "No se pudo abrir el registro de inicio: {}",
            &error,
        )
    })?;
    match key.delete_value(AUTO_START_VALUE) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => {
            return Err(error_with_context(
                language,
                "No se pudo desactivar el inicio con Windows: {}",
                &error,
            ));
        }
    }
    Ok(())
}

fn auto_start_sync_needed(current: bool, desired: bool) -> bool {
    current || desired
}

#[cfg(test)]
mod shortcut_tests {
    use super::{editor_key_binding, global_shortcut, App, HelpTopic, Message};
    use iced::keyboard::{Key, Modifiers};
    use iced::widget::text_editor::{KeyPress, Status};
    use std::path::Path;

    fn binding(key: &Key, modifiers: Modifiers) -> Option<Message> {
        global_shortcut(key, modifiers)
    }

    #[test]
    fn comando_de_inicio_entrecomilla_la_ruta() {
        assert_eq!(
            super::startup_command(Path::new(r"C:\Program Files\rHEXelon\rHEXelon.exe")),
            "\"C:\\Program Files\\rHEXelon\\rHEXelon.exe\""
        );
    }

    fn character(text: &str) -> Key {
        Key::Character(text.into())
    }

    fn named(named: iced::keyboard::key::Named) -> Key {
        Key::Named(named)
    }

    macro_rules! assert_shortcut {
        ($key:expr, $modifiers:expr, $pattern:pat) => {
            match binding(&$key, $modifiers) {
                Some($pattern) => {}
                _ => panic!("atajo incorrecto para {:?} {:?}", $key, $modifiers),
            }
        };
    }

    #[test]
    fn atajos_de_base_angulo_mejora_y_ceros() {
        let ctrl = Modifiers::CTRL;
        assert_shortcut!(character("q"), ctrl, Message::CycleNumeralSystem);
        assert_shortcut!(character("w"), ctrl, Message::CycleAngle);
        assert_shortcut!(character("i"), ctrl, Message::ImproveExpression);
        assert_shortcut!(character("0"), ctrl, Message::Insert("000"));
        assert_shortcut!(
            named(iced::keyboard::key::Named::Enter),
            ctrl,
            Message::CarryResult
        );
        assert_shortcut!(character("t"), ctrl, Message::ToggleAlwaysOnTop);
        assert_shortcut!(character("~"), ctrl, Message::ToggleDigitGrouping);
        assert_shortcut!(character("`"), ctrl, Message::ToggleDigitGrouping);
        assert_shortcut!(
            named(iced::keyboard::key::Named::F1),
            Modifiers::empty(),
            Message::ToggleHelp
        );
        assert_shortcut!(
            named(iced::keyboard::key::Named::F9),
            Modifiers::empty(),
            Message::CycleDigitFormat
        );
        assert_shortcut!(
            named(iced::keyboard::key::Named::Escape),
            Modifiers::empty(),
            Message::MinimizeWindow
        );
    }

    #[test]
    fn atajos_de_memoria_y_redo_con_shift_ctrl() {
        let both = Modifiers::CTRL | Modifiers::SHIFT;
        assert_shortcut!(character("+"), both, Message::MemoryPlus);
        assert_shortcut!(character("="), both, Message::MemoryPlus);
        assert_shortcut!(character("-"), both, Message::MemoryMinus);
        assert_shortcut!(character("c"), both, Message::MemoryClear);
        assert_shortcut!(character("r"), both, Message::MemoryRecall);
        assert_shortcut!(character("z"), both, Message::Redo);
        assert_shortcut!(
            named(iced::keyboard::key::Named::Tab),
            both,
            Message::CycleCalculatorBack
        );
        assert_shortcut!(character("z"), Modifiers::CTRL, Message::Undo);
        assert_shortcut!(
            named(iced::keyboard::key::Named::Tab),
            Modifiers::CTRL,
            Message::CycleCalculator
        );
    }

    #[test]
    fn una_capa_abierta_bloquea_atajos_y_escritura_del_editor() {
        let blocked = editor_key_binding(false, true);
        for key in [
            character("1"),
            character("z"),
            character("q"),
            named(iced::keyboard::key::Named::F1),
            named(iced::keyboard::key::Named::Enter),
            named(iced::keyboard::key::Named::Space),
        ] {
            let result = blocked(KeyPress {
                key: key.clone(),
                modifiers: Modifiers::CTRL,
                text: None,
                status: Status::Focused,
            });
            assert!(result.is_none(), "la tecla {key:?} no debe editar el fondo");
        }

        let prompter = editor_key_binding(true, true);
        let enter = prompter(KeyPress {
            key: named(iced::keyboard::key::Named::Enter),
            modifiers: Modifiers::empty(),
            text: None,
            status: Status::Focused,
        });
        assert!(
            enter.is_none(),
            "el editor no debe duplicar la tecla del prompter"
        );

        let mut app = App::new();
        let _ = app.update(Message::OpenPrompter);
        assert!(matches!(
            app.shortcut_message(
                &named(iced::keyboard::key::Named::Enter),
                Modifiers::empty()
            ),
            Some(Message::PrompterConfirm)
        ));
    }

    #[test]
    fn el_editor_no_duplica_los_atajos_globales() {
        let binding = editor_key_binding(false, false);
        for key in [
            character("z"),
            character("q"),
            named(iced::keyboard::key::Named::F1),
            named(iced::keyboard::key::Named::F9),
        ] {
            assert!(binding(KeyPress {
                key,
                modifiers: Modifiers::CTRL,
                text: None,
                status: Status::Focused,
            })
            .is_none());
        }
    }

    #[test]
    fn el_prompter_consume_flechas_enter_y_escape_globales() {
        let mut app = App::new();
        let _ = app.update(Message::OpenPrompter);
        let before = app.prompter.as_ref().expect("prompter abierto").selected;
        let _ = app.update(Message::KeyPressed {
            key: named(iced::keyboard::key::Named::ArrowDown),
            modifiers: Modifiers::empty(),
        });
        assert_ne!(
            app.prompter
                .as_ref()
                .expect("prompter sigue abierto")
                .selected,
            before
        );
        let _ = app.update(Message::KeyPressed {
            key: named(iced::keyboard::key::Named::Escape),
            modifiers: Modifiers::empty(),
        });
        assert!(app.prompter.is_none());
    }

    #[test]
    fn escape_cierra_las_capas_de_la_principal_y_sin_ellas_minimiza() {
        let escape = named(iced::keyboard::key::Named::Escape);
        let mut app = App::new();
        assert!(matches!(
            app.shortcut_message(&escape, Modifiers::empty()),
            Some(Message::MinimizeWindow)
        ));

        let _ = app.update(Message::OpenAbout);
        assert!(matches!(
            app.shortcut_message(&escape, Modifiers::empty()),
            Some(Message::CloseAbout)
        ));
        let _ = app.update(Message::KeyPressed {
            key: escape.clone(),
            modifiers: Modifiers::empty(),
        });
        assert!(!app.about_open());

        let _ = app.update(Message::ToggleHelp);
        assert!(matches!(
            app.shortcut_message(&escape, Modifiers::empty()),
            Some(Message::CloseHelp)
        ));
        let _ = app.update(Message::KeyPressed {
            key: escape.clone(),
            modifiers: Modifiers::empty(),
        });
        assert!(!app.help_open());

        let _ = app.update(Message::AddHistory);
        assert!(app.modal().is_some());
        assert!(matches!(
            app.shortcut_message(&escape, Modifiers::empty()),
            Some(Message::ModalCancel)
        ));
        let _ = app.update(Message::KeyPressed {
            key: escape.clone(),
            modifiers: Modifiers::empty(),
        });
        assert!(app.modal().is_none());

        // Sin capa, Escape conserva el comportamiento observado: minimizar.
        assert!(matches!(
            app.shortcut_message(&escape, Modifiers::empty()),
            Some(Message::MinimizeWindow)
        ));
    }

    #[test]
    fn una_repeticion_de_escape_tras_cerrar_otra_ventana_no_minimiza_la_principal() {
        let escape = named(iced::keyboard::key::Named::Escape);
        let mut app = App::new();
        let main = iced::window::Id::unique();
        app.attach_main_window(main);
        let _ = app.update(Message::OpenUnitsConverter);
        let units = app.units_window_id().expect("ventana de unidades");

        let _ = app.update(Message::WindowKeyPressed {
            window: units,
            key: escape.clone(),
            modifiers: Modifiers::empty(),
        });
        assert!(!app.units_open(), "el keydown cierra la ventana activa");

        // Windows repite el keydown mientras Escape sigue mantenida y el foco
        // ya está en la principal: no debe minimizarla ni cerrar otra capa.
        let _ = app.update(Message::OpenAbout);
        assert!(app.about_open());
        let _ = app.update(Message::WindowKeyPressed {
            window: main,
            key: escape.clone(),
            modifiers: Modifiers::empty(),
        });
        assert!(
            app.about_open(),
            "la repetición de la misma pulsación se ignora hasta la suelta"
        );

        // La suelta rearma: una pulsación nueva sí cierra la capa de la principal.
        let _ = app.update(Message::EscapeReleased);
        let _ = app.update(Message::WindowKeyPressed {
            window: main,
            key: escape.clone(),
            modifiers: Modifiers::empty(),
        });
        assert!(!app.about_open());
        let _ = app.update(Message::EscapeReleased);

        // Sin capa, una pulsación nueva sigue llegando a minimizar: el atajo
        // de la principal no queda consumido por la pulsación anterior.
        let _ = app.update(Message::WindowKeyPressed {
            window: main,
            key: escape.clone(),
            modifiers: Modifiers::empty(),
        });
        assert!(matches!(
            app.shortcut_message(&escape, Modifiers::empty()),
            Some(Message::MinimizeWindow)
        ));
    }

    #[test]
    fn las_capas_abiertas_se_detectan_como_bloqueo_de_entrada() {
        let mut app = App::new();
        assert!(!app.blocks_main_input());

        let _ = app.update(Message::OpenSettings);
        assert!(!app.blocks_main_input());
        assert!(app.settings_window_id().is_some());
        let _ = app.update(Message::SettingsCancel);
        assert!(app.settings_window_id().is_none());

        let _ = app.update(Message::OpenHistory);
        assert!(!app.blocks_main_input());
        assert!(app.history_window_id().is_some());
        let _ = app.update(Message::CloseHistory);
        assert!(app.history_window_id().is_none());

        let _ = app.update(Message::OpenUnitsConverter);
        assert!(!app.blocks_main_input());
        let _ = app.update(Message::UnitsClose);

        let _ = app.update(Message::OpenFunctionsManager);
        assert!(!app.blocks_main_input());
        assert!(app.manager_window_id().is_some());
        let _ = app.update(Message::ManagerClose);
        assert!(app.manager_window_id().is_none());

        let _ = app.update(Message::OpenAbout);
        assert!(app.blocks_main_input());
        let _ = app.update(Message::CloseAbout);

        let _ = app.update(Message::ToggleToolsMenu);
        assert!(app.blocks_main_input());
        let _ = app.update(Message::ToggleToolsMenu);

        let _ = app.update(Message::ToggleFileMenu);
        assert!(app.blocks_main_input());
        let _ = app.update(Message::ToggleFileMenu);

        let _ = app.update(Message::ToggleDigitsMenu);
        assert!(app.blocks_main_input());
        let _ = app.update(Message::ToggleDigitsMenu);
        assert!(!app.blocks_main_input());

        let _ = app.update(Message::Insert("2+Si"));
        let _ = app.update(Message::OpenPrompter);
        assert!(app.prompter_open());
        assert!(app.blocks_main_input());
        let _ = app.update(Message::PrompterCancel);
        assert!(!app.blocks_main_input());

        let _ = app.update(Message::AddHistory);
        assert!(app.modal().is_some());
        assert!(app.blocks_main_input());
        let _ = app.update(Message::ModalAccept);
        assert!(!app.blocks_main_input());
    }

    #[test]
    fn las_herramientas_viven_en_ventanas_independientes() {
        let mut app = App::new();
        let _ = app.update(Message::OpenColumnOfNumbers);
        assert!(app.column_open());
        assert!(!app.blocks_main_input());
        let column_window = app.column_window_id().expect("ventana de columna");
        assert!(app.window_title(column_window).contains("Columna"));

        let _ = app.update(Message::OpenHelp(HelpTopic::Column));
        assert!(app.column_open());
        assert!(!app.blocks_main_input());

        let _ = app.update(Message::CloseHelp);
        assert!(app.column_open());
        let _ = app.update(Message::ColumnClose);
        assert!(!app.blocks_main_input());
        assert!(!app.column_open());
        assert!(app.column_window_id().is_none());
    }
}

#[cfg(test)]
mod window_layout_tests {
    use super::{
        column_window_settings, editor_height_for_lines, functions_window_settings,
        history_window_settings, settings_window_settings, units_window_settings,
        variables_window_settings, window_size_for_lines, MAX_EDITOR_LINES, MIN_EDITOR_LINES,
    };

    #[test]
    fn cada_linea_adicional_suma_veintisiete_pixeles_al_editor_y_a_la_ventana() {
        let one = window_size_for_lines(MIN_EDITOR_LINES);
        let two = window_size_for_lines(2);
        let seven = window_size_for_lines(MAX_EDITOR_LINES);
        assert_eq!(one.width, 455.0);
        assert_eq!(one.height, 448.0);
        assert_eq!(editor_height_for_lines(1), 29.0);
        assert_eq!(editor_height_for_lines(2), 56.0);
        assert_eq!(editor_height_for_lines(7), 191.0);
        assert_eq!(two.height - one.height, 27.0);
        assert_eq!(seven.height - one.height, 162.0);
        assert_eq!(seven.height, 610.0);
    }

    #[test]
    fn los_limites_de_lineas_se_aplican_al_tamano_de_ventana() {
        assert_eq!(window_size_for_lines(0), window_size_for_lines(1));
        assert_eq!(window_size_for_lines(8), window_size_for_lines(7));
        assert_eq!(window_size_for_lines(usize::MAX), window_size_for_lines(7));
    }

    #[test]
    fn las_ventanas_secundarias_usan_barra_propia_y_tamano_comodo_fijo() {
        let level = iced::window::Level::Normal;
        let settings = [
            units_window_settings(level),
            column_window_settings(level),
            history_window_settings(level),
            settings_window_settings(level),
            functions_window_settings(level),
            variables_window_settings(level),
        ];
        for window in &settings {
            assert!(
                !window.decorations,
                "la barra de título propia sustituye al marco nativo"
            );
            assert!(
                !window.resizable,
                "las ventanas secundarias conservan su tamaño fijo"
            );
            assert!(window.size.width >= 390.0);
            assert!(window.size.height >= 340.0);
        }
        assert_eq!(
            (
                settings[0].size.width,
                settings[0].size.height,
                settings[3].size.width,
                settings[3].size.height
            ),
            (520.0, 480.0, 520.0, 480.0)
        );
    }
}
