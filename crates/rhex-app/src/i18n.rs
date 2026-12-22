//! Catálogo propio de textos de la interfaz.
//!
//! Los textos españoles son las claves estables del catálogo y, a la vez, el
//! idioma de respaldo. Cada idioma adicional se limita a una tabla de
//! traducciones y a su entrada en [`Language`]: el estado, la persistencia y la
//! vista no necesitan cambios. Los textos son propios; no se leen los archivos
//! `.lng` de la aplicación original.

#![allow(clippy::match_same_arms, clippy::too_many_lines)]

use std::fmt::Display;

/// Idiomas disponibles en la interfaz.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Language {
    /// Español, idioma inicial y de respaldo.
    #[default]
    Spanish,
    /// Inglés.
    English,
}

impl Language {
    /// Idiomas publicados en esta versión, en el orden del selector.
    pub const ALL: [Self; 2] = [Self::Spanish, Self::English];

    /// Código estable que se guarda en `ajustes.txt`.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Spanish => "es",
            Self::English => "en",
        }
    }

    /// Interpreta el código estable del archivo de ajustes.
    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        match code.trim() {
            "es" => Some(Self::Spanish),
            "en" => Some(Self::English),
            _ => None,
        }
    }

    /// Nombre del idioma en su propia lengua, para el selector.
    #[must_use]
    pub const fn native_name(self) -> &'static str {
        match self {
            Self::Spanish => "Español",
            Self::English => "English",
        }
    }
}

/// Texto estático en el idioma indicado.
///
/// La clave es el texto español. Si un idioma futuro todavía no tiene una
/// entrada, se muestra el texto inglés o, en su defecto, el español, sin
/// romper la interfaz.
#[must_use]
pub fn tr(lang: Language, key: &str) -> &str {
    match lang {
        Language::Spanish => key,
        Language::English => english(key).unwrap_or(key),
    }
}

/// Sustituye en orden las marcas `{}` de una plantilla traducida.
#[must_use]
pub fn tf(lang: Language, key: &'static str, args: &[&str]) -> String {
    let mut output = tr(lang, key).to_owned();
    for arg in args {
        if let Some(position) = output.find("{}") {
            output.replace_range(position..position + 2, arg);
        }
    }
    output
}

/// Formatea un error evaluado sin trasladar texto ya redactado en otro idioma.
#[must_use]
pub fn error_with_context(lang: Language, key: &'static str, detail: &dyn Display) -> String {
    tf(lang, key, &[&detail.to_string()])
}

/// Traduce los detalles de error de los almacenes y de los teclados.
///
/// Los mensajes con datos variables (rutas, números de línea, nombres) se
/// reconocen por prefijos estables. Lo que no tenga traducción se conserva
/// íntegro para no ocultar información útil.
#[must_use]
pub fn localize_runtime(language: Language, detail: &str) -> String {
    if language == Language::Spanish {
        return detail.to_owned();
    }
    if let Some(translated) = english(detail) {
        return translated.to_owned();
    }
    if let Some(rest) = detail.strip_prefix("línea ") {
        return format!("line {}", rest.replace(" sin '='", " without '='"));
    }
    if let Some(rest) = detail
        .strip_prefix("falta la fila ")
        .and_then(|rest| rest.strip_suffix(" de columna"))
    {
        return format!("missing column row {rest}");
    }
    for (source, target) in [
        ("variable no válida ", "invalid variable "),
        ("función no válida ", "invalid function "),
        ("nombre de usuario duplicado: ", "duplicate user name: "),
        ("no se pudo leer ", "could not read "),
        ("no se pudo crear ", "could not create "),
        ("no se pudo escribir ", "could not write "),
        ("no se pudo reemplazar ", "could not replace "),
        (
            "no se pudo apartar el archivo ilegible ",
            "could not move the unreadable file aside ",
        ),
    ] {
        if let Some(rest) = detail.strip_prefix(source) {
            return format!("{target}{rest}");
        }
    }
    detail.to_owned()
}

fn english(key: &str) -> Option<&'static str> {
    Some(match key {
        // Ventana principal, barra de título y cinta.
        "Siempre encima" => "Always on top",
        "Mantener la ventana por encima de las demás (Ctrl+T)" => {
            "Keep the window above all others (Ctrl+T)"
        }
        "Minimizar la ventana (Esc)" => "Minimize the window (Esc)",
        "Cerrar la ventana (se oculta en la bandeja si está activa)" => {
            "Close the window (hides to the tray when enabled)"
        }
        "Cambiar a la calculadora {}" => "Switch to calculator {}",
        "Archivo" => "File",
        "Edición" => "Edit",
        "Herramientas" => "Tools",
        "Opciones" => "Options",
        "Ayuda" => "Help",
        "Mostrar el resultado en binario" => "Show the result in binary",
        "Mostrar el resultado en octal" => "Show the result in octal",
        "Mostrar el resultado en decimal" => "Show the result in decimal",
        "Mostrar el resultado en hexadecimal" => "Show the result in hexadecimal",
        "Escribe una expresión; Espacio abre funciones y constantes" => {
            "Type an expression; Space opens functions and constants"
        }
        "Escalando texto" => "Fitting text",
        "Escalar texto a 7 líneas" => "Fit text to 7 lines",
        "Desactivar el escalado automático: vuelve la letra normal y reaparece la barra de desplazamiento si hace falta" => {
            "Turn off automatic fitting: restore the normal font and show the scroll bar again if needed"
        }
        "Reduce automáticamente el tamaño del texto para que la operación quepa en 7 líneas" => {
            "Automatically reduce the text size so the expression fits in 7 lines"
        }
        "Abrir el historial de cálculos" => "Open calculation history",
        "Añadir el resultado actual al historial" => "Add the current result to history",
        "Mejorar la grafía de funciones y constantes (Ctrl+I)" => {
            "Fix the spelling of functions and constants (Ctrl+I)"
        }
        "Usar grados sexagesimales" => "Use degrees",
        "Usar radianes" => "Use radians",
        "Usar grados centesimales" => "Use gradians",
        "Elegir los decimales del resultado (F9 los recorre)" => {
            "Choose the result's decimal places (F9 cycles them)"
        }
        "Activar o desactivar el agrupador de miles (Ctrl+~)" => {
            "Turn thousands grouping on or off (Ctrl+~)"
        }
        "Automático" => "Automatic",
        "Vuelve al formato automático" => "Return to automatic formatting",
        "Fija {} decimales en la calculadora activa" => {
            "Set {} decimal places for the active calculator"
        }
        "Deshacer el último cambio de la expresión" => "Undo the last change to the expression",
        "Rehacer el último cambio deshecho" => "Redo the last undone change",
        "Seleccionar conjunto de teclado {}" => "Select keyboard set {}",
        "Llevar res." => "Carry res.",
        "Tecla configurable: {}" => "Configurable key: {}",
        "Borrar la expresión y el resultado" => "Clear the expression and result",
        "Insertar una cifra" => "Insert a digit",
        "Insertar el separador decimal" => "Insert the decimal separator",
        "Insertar el separador de argumentos" => "Insert the argument separator",
        "Insertar 000" => "Insert 000",
        "Llevar el resultado a la expresión" => "Carry the result into the expression",
        "Funciones" => "Functions",
        "Abrir el gestor de funciones y constantes" => {
            "Open the functions and constants manager"
        }
        "Abrir el gestor de variables de usuario" => "Open the user variables manager",
        "Sumar el resultado a la memoria" => "Add the result to memory",
        "Restar el resultado de la memoria" => "Subtract the result from memory",
        "Insertar el valor de memoria en la expresión" => {
            "Insert the memory value into the expression"
        }
        "Borrar la memoria" => "Clear memory",
        "1 línea" => "1 line",
        "{} líneas" => "{} lines",
        "{} · suelta para fijar la altura" => "{} · release to set the height",
        "Arrastra para cambiar la altura · {} · doble clic para mostrar todo (máx. 7 líneas)" => {
            "Drag to change the height · {} · double-click to show all (max. 7 lines)"
        }
        "Arrastra para cambiar la altura · {} · doble clic para dejar una sola fila" => {
            "Drag to change the height · {} · double-click to collapse to one row"
        }

        // Prompter, historial y modales.
        "Funciones y constantes" => "Functions and constants",
        "constante" => "constant",
        "función" => "function",
        "variable" => "variable",
        "Sin coincidencias" => "No matches",
        "Historial de expresiones" => "Expression history",
        "Cierra el historial sin cambiar la expresión" => {
            "Close history without changing the expression"
        }
        "Aún no hay expresiones guardadas." => "No expressions have been saved yet.",
        "Elimina esta entrada del historial" => "Remove this history entry",
        "Un clic selecciona; doble clic pide confirmación para recuperar la expresión" => {
            "Click to select; double-click to confirm restoring the expression"
        }
        "Aceptar" => "OK",
        "Confirmar recuperación" => "Confirm restore",
        "Esta expresión sustituirá la expresión actual de la calculadora." => {
            "This expression will replace the active calculator's expression."
        }
        "Cancelar" => "Cancel",
        "Cierra el diálogo sin cambiar la expresión" => {
            "Close the dialog without changing the expression"
        }
        "Acepta y cierra el diálogo" => "Accept and close the dialog",

        // Gestor de funciones.
        "Abre la ayuda de este gestor sin cerrarlo" => {
            "Open this manager's help without closing it"
        }
        "Cierra el gestor sin insertar nada" => "Close the manager without inserting anything",
        "usuario" => "user",
        "Filtro…" => "Filter…",
        "Limpiar filtro" => "Clear filter",
        "Borra el filtro de búsqueda" => "Clear the search filter",
        "Muestra todas las entradas" => "Show all entries",
        "Muestra solo las funciones y constantes integradas" => {
            "Show only built-in functions and constants"
        }
        "Muestra solo las funciones de usuario" => "Show only user functions",
        "Todas" => "All",
        "Integradas" => "Built-in",
        "Usuario" => "User",
        "No hay entradas que coincidan." => "No entries match.",
        "Detalles" => "Details",
        "Selecciona una función o constante de la lista." => {
            "Select a function or constant from the list."
        }
        "Nueva" => "New",
        "Crea una nueva función de usuario" => "Create a new user function",
        "Editar" => "Edit",
        "Edita la función de usuario seleccionada" => "Edit the selected user function",
        "Eliminar" => "Delete",
        "Elimina la función de usuario seleccionada" => "Delete the selected user function",
        "Insertar" => "Insert",
        "Inserta el nombre seleccionado en la expresión" => {
            "Insert the selected name into the expression"
        }
        "Cerrar" => "Close",
        "Limpiar expresión: [x]" => "Clear expression: [x]",
        "Limpiar expresión: [ ]" => "Clear expression: [ ]",
        "Limpiar expresión" => "Clear expression",
        "Borra la expresión activa antes de insertar el nombre seleccionado" => {
            "Clear the active expression before inserting the selected name"
        }
        "Importar/Exportar online: fuera de alcance" => "Online import/export: out of scope",
        "Función integrada" => "Built-in function",
        "Constante integrada" => "Built-in constant",
        "Entrada integrada" => "Built-in entry",
        "{}: {}" => "{}: {}",
        "Entrada integrada." => "Built-in entry.",
        "La función ya no existe." => "The function no longer exists.",
        "Fórmula: {} · Autor: {} · {}" => "Formula: {} · Author: {} · {}",
        "Variable de usuario" => "User variable",
        "Editar función" => "Edit function",
        "Nueva función" => "New function",
        "Nombre de la función" => "Function name",
        "Fórmula" => "Formula",
        "Variables de la función" => "Function variables",
        "Autor" => "Author",
        "Descripción" => "Description",
        "Guardar" => "Save",
        "Valida y guarda la función de usuario" => "Validate and save the user function",
        "Cierra el formulario sin guardar cambios" => "Close the form without saving changes",
        "Valida y guarda la variable de usuario" => "Validate and save the user variable",
        "Crea una nueva variable de usuario" => "Create a new user variable",
        "Edita la variable de usuario seleccionada" => "Edit the selected user variable",
        "Elimina la variable de usuario seleccionada" => "Delete the selected user variable",
        "Variables de usuario" => "User variables",
        "No hay variables de usuario." => "There are no user variables.",
        "Nombre" => "Name",
        "Valor" => "Value",

        // Menús.
        "Menú Archivo (Alt+F)" => "File menu (Alt+F)",
        "Menú Edición (Alt+E)" => "Edit menu (Alt+E)",
        "Menú Herramientas (Alt+T)" => "Tools menu (Alt+T)",
        "Menú Opciones (Alt+O)" => "Options menu (Alt+O)",
        "Menú Ayuda (Alt+H)" => "Help menu (Alt+H)",
        "Deshacer" => "Undo",
        "Prompter" => "Prompter",
        "Llevar resultado" => "Carry result",
        "Añadir al historial" => "Add to history",
        "Tomar del historial" => "Take from history",
        "Mejorar expresión" => "Improve expression",
        "Borrar expresión" => "Clear expression",
        "Variables" => "Variables",
        "Conversor de divisas" => "Currency converter",
        "No disponible" => "Unavailable",
        "No disponible: el conversor de divisas necesita conexión y queda fuera de esta versión" => {
            "Unavailable: the currency converter needs a connection and is not part of this version"
        }
        "Índice de atajos" => "Shortcut reference",
        "Decimales" => "Decimal places",
        "{} decimal" => "{} decimal",
        "{} decimales" => "{} decimals",
        "Conversor de unidades (F8)" => "Unit converter (F8)",
        "Abre el conversor de unidades" => "Open the unit converter",
        "Conversor de divisas (fuera de alcance)" => "Currency converter (out of scope)",
        "El conversor de divisas en línea queda fuera del alcance" => {
            "The online currency converter is out of scope"
        }
        "Columna de números" => "Column of numbers",
        "Abre la columna de números" => "Open the column of numbers",
        "Cerrar menú" => "Close menu",
        "Cierra el menú sin ejecutar otra acción" => "Close the menu without running another action",
        "F8 abre y cierra esta ventana" => "F8 opens and closes this window",
        "Abre la ayuda del conversor de unidades" => "Open the unit converter help",
        "Cierra el conversor y vuelve a la calculadora" => {
            "Close the converter and return to the calculator"
        }
        "Conversor de unidades" => "Unit converter",
        "Categoría" => "Category",
        "Cantidad" => "Amount",
        "Origen" => "From",
        "Destino" => "To",
        "Cierra el conversor" => "Close the converter",
        "Siempre encima  [x]" => "Always on top  [x]",
        "Siempre encima  [ ]" => "Always on top  [ ]",
        "Configuración…" => "Settings…",
        "Abre la configuración de la aplicación" => "Open the application settings",
        "Mantiene la ventana por encima de las demás" => "Keep the window above all others",
        "Salir" => "Exit",
        "Cierra la aplicación aunque el icono de bandeja esté activo" => {
            "Exit the application even if the tray icon is active"
        }
        "Índice de atajos (F1)" => "Shortcut reference (F1)",
        "Muestra la ayuda propia de atajos" => "Show the built-in shortcut help",
        "Acerca de rHEXelon" => "About rHEXelon",
        "Mostrar" => "Show",
        "Muestra la información de esta reimplementación" => {
            "Show information about this reimplementation"
        }
        "Muestra el resultado en binario" => "Show the result in binary",
        "Muestra el resultado en octal" => "Show the result in octal",
        "Muestra el resultado en decimal" => "Show the result in decimal",
        "Muestra el resultado en hexadecimal" => "Show the result in hexadecimal",
        "Evalúa la trigonometría en grados" => "Evaluate trigonometry in degrees",
        "Evalúa la trigonometría en radianes" => "Evaluate trigonometry in radians",
        "Evalúa la trigonometría en gradianes" => "Evaluate trigonometry in gradians",
        "Deshacer (Ctrl+Z)" => "Undo (Ctrl+Z)",
        "Deshace el último cambio de la expresión" => "Undo the last change to the expression",
        "Rehacer (Ctrl+Y)" => "Redo (Ctrl+Y)",
        "Rehace el último cambio deshecho" => "Redo the last undone change",
        "Funciones (F2)" => "Functions (F2)",
        "Abre la gestión de funciones y constantes" => "Open the functions and constants manager",
        "Variables (F3)" => "Variables (F3)",
        "Abre la gestión de variables de usuario" => "Open the user variables manager",
        "Prompter (Espacio)" => "Prompter (Space)",
        "Abre el prompter de funciones y símbolos" => "Open the functions and symbols prompter",
        "Llevar resultado (Ctrl+Enter)" => "Carry result (Ctrl+Enter)",
        "Inserta el resultado actual en la expresión" => "Insert the current result into the expression",
        "Añadir al historial (Ctrl+Insert)" => "Add to history (Ctrl+Insert)",
        "Añade la expresión actual al historial" => "Add the current expression to history",
        "Tomar del historial (Ctrl+H)" => "Take from history (Ctrl+H)",
        "Abre el historial para recuperar una expresión" => {
            "Open history to recover an expression"
        }
        "Mejorar expresión (Ctrl+I)" => "Improve expression (Ctrl+I)",
        "Corrige la grafía de los nombres conocidos" => "Fix the spelling of known names",
        "Borrar expresión (Ctrl+Del)" => "Clear expression (Ctrl+Del)",
        "Borra la expresión de la calculadora activa" => {
            "Clear the active calculator's expression"
        }
        "Sistema numérico" => "Numeral system",
        "Medida angular" => "Angle unit",

        // Configuración.
        "General" => "General",
        "Opciones generales y preferencias de la aplicación" => {
            "General options and application preferences"
        }
        "Idioma" => "Language",
        "Elige el idioma de la interfaz" => "Choose the interface language",
        "Publicación" => "Publishing",
        "La publicación en línea de funciones queda fuera del alcance" => {
            "Publishing functions online is out of scope"
        }
        "Teclado" => "Keyboard",
        "Configura los cinco conjuntos de la botonera" => "Configure the five keypad sets",
        "Conexión" => "Connection",
        "La conexión y el proxy en línea quedan fuera del alcance" => {
            "Online connections and proxies are out of scope"
        }
        "Abre la ayuda de la configuración" => "Open the settings help",
        "Aplica los cambios, guarda y cierra la configuración" => {
            "Apply the changes, save, and close settings"
        }
        "Aplica y guarda los cambios sin cerrar" => "Apply and save changes without closing",
        "Descarta los cambios pendientes y cierra" => "Discard pending changes and close",
        "Descarta los cambios pendientes y cierra la configuración" => {
            "Discard pending changes and close settings"
        }
        "Elementos disponibles" => "Available items",
        "Conjunto:" => "Set:",
        "Suelta sobre una posición para asignar {}." => "Drop onto a slot to assign {}.",
        "Pulsa una posición para asignar {}." => "Click a slot to assign {}.",
        "Suelta sobre otra posición para intercambiar la tecla." => {
            "Drop onto another slot to swap the key."
        }
        "Usar {} como idioma de la interfaz" => "Use {} as the interface language",
        "Arrastra un elemento a una posición, intercambia teclas arrastrando o elige y pulsa." => {
            "Drag an item to a slot, drag a key to swap, or select and click."
        }
        "Vaciar posición" => "Clear slot",
        "Restablecer todos" => "Reset all",
        "Cambios guardados." => "Changes saved.",
        "Hay cambios pendientes." => "There are unsaved changes.",
        "Configuración" => "Program settings",
        "Idioma de la interfaz" => "Interface language",
        "Elige el idioma de la interfaz. El cambio se aplica al pulsar Guardar o Aceptar." => {
            "Choose the interface language. The change is applied when you press Save or OK."
        }
        "Idiomas disponibles en esta versión:" => "Languages available in this release:",
        "El texto está integrado en la aplicación y no necesita archivos externos." => {
            "The text is built into the application and needs no external files."
        }
        "Los archivos de datos no cambian al cambiar de idioma." => {
            "Data files do not change when you switch languages."
        }
        "Configuración guardada." => "Settings saved.",
        "espacio" => "space",
        "Ejemplo:" => "Example:",
        "esp" => "sp",
        "Recordar ángulo" => "Remember angle",
        "Recordar sistema numérico" => "Remember numeral system",
        "Recordar fórmula" => "Remember expression",
        "Recordar valor de memoria" => "Remember memory value",
        "Usar modo oscuro" => "Use dark mode",
        "Modo oscuro: marca «Usar modo oscuro» y pulsa Guardar o Aceptar para aplicar la apariencia a todas las ventanas; Cancelar conserva la anterior." => {
            "Dark mode: check “Use dark mode” and press Save or OK to apply the appearance to all windows; Cancel keeps the previous one."
        }
        "Iniciar con Windows" => "Start with Windows",
        "Mostrar pistas al pasar el ratón" => "Show hints on hover",
        "Ajustar la ventana a los bordes" => "Snap window to screen edges",
        "Icono del programa en la bandeja" => "Show the program icon in the tray",
        "Minimizar a la bandeja" => "Minimize to the tray",
        "Separador de miles en el resultado — actual: {}" => {
            "Thousands separator in the result — current: {}"
        }
        "Grados" => "Degrees",
        "Radianes" => "Radians",
        "Gradianes" => "Gradians",
        "Minimizar esta ventana" => "Minimize this window",
        "Cerrar esta ventana" => "Close this window",

        // Columna de números.
        "+ Fila" => "+ Row",
        "- Fila" => "- Row",
        "Inserta una fila vacía debajo de la seleccionada" => {
            "Insert an empty row below the selected row"
        }
        "Elimina la fila seleccionada" => "Delete the selected row",
        "Edita la fila seleccionada (F2)" => "Edit the selected row (F2)",
        "Limpiar" => "Clear",
        "Vacía todas las filas y deja el resultado en cero" => {
            "Clear all rows and reset the result to zero"
        }
        "Muestra u oculta el operador y el ángulo por omisión" => {
            "Show or hide the default operator and angle"
        }
        "Usa + en las filas sin operador inicial" => "Use + in rows without a leading operator",
        "Usa − en las filas sin operador inicial" => "Use − in rows without a leading operator",
        "Usa * en las filas sin operador inicial" => "Use * in rows without a leading operator",
        "Usa / en las filas sin operador inicial" => "Use / in rows without a leading operator",
        "Interpreta la trigonometría en grados" => "Interpret trigonometry in degrees",
        "Interpreta la trigonometría en radianes" => "Interpret trigonometry in radians",
        "Interpreta la trigonometría en gradianes" => "Interpret trigonometry in gradians",
        "Operador por omisión:" => "Default operator:",
        "Ángulo:" => "Angle:",
        "Resultado:" => "Result:",
        "Expresión" => "Expression",
        "Ángulo: {} · Operador por omisión: {}" => "Angle: {} · Default operator: {}",
        "Cierra la columna de números" => "Close the column of numbers",
        "Abre la ayuda de la columna de números" => "Open the column of numbers help",
        "La columna ya tiene el máximo de 10000 filas. Elimina alguna para añadir más." => {
            "The column already has the maximum of 10000 rows. Delete one to add more."
        }

        // Ayuda de atajos.
        "Abrir o cerrar esta ayuda" => "Open or close this help",
        "Funciones y constantes / variables" => "Functions and constants / variables",
        "Decimales: automático → 0 → … → 6" => "Decimal places: automatic → 0 → … → 6",
        "Seleccionar conjunto de teclado" => "Select keyboard set",
        "Calculadora siguiente / anterior" => "Next / previous calculator",
        "Siguiente sistema numérico" => "Next numeral system",
        "Siguiente modo angular" => "Next angle mode",
        "Deshacer / rehacer" => "Undo / redo",
        "Rehacer" => "Redo",
        "Historial / añadir al historial" => "History / add to history",
        "Borrar / llevar el resultado" => "Clear / carry the result",
        "Mejorar la grafía de nombres" => "Fix the spelling of names",
        "Agrupador de miles activar/desactivar" => "Thousands grouping on/off",
        "Siempre encima activar/desactivar" => "Always on top on/off",
        "Minimizar la principal; en las demás ventanas, cerrar la capa superior o la ventana" => {
            "Minimize the main window; in other windows, close the top layer or the window"
        }
        "Espacio" => "Space",
        "Abrir el prompter en la expresión" => "Open the prompter in the expression",
        "Sumar / restar a la memoria" => "Add to / subtract from memory",
        "Borrar / insertar memoria" => "Clear / insert memory",
        "Editar la fila seleccionada" => "Edit the selected row",
        "Prompter abierto" => "Prompter open",
        "Escribe para filtrar; flechas, Enter y Escape" => "Type to filter; arrows, Enter, and Escape",
        "Ayuda de rHEXelon" => "rHEXelon Help",
        "Atajos de la ventana principal y de sus herramientas" => {
            "Shortcuts for the main window and its tools"
        }
        "Los atajos se atienden en toda la ventana mientras no haya una capa abierta; el prompter consume el texto y las teclas de navegación mientras está abierto. Con el prompter, un menú, la ayuda, Acerca de o un aviso abiertos, Escape los cierra sin minimizar." => {
            "Shortcuts work throughout the window while no overlay is open; the prompter captures typing and navigation keys while it is open. When the prompter, a menu, the help, About, or a notice is open, Escape closes it without minimizing."
        }

        // Ayuda del conversor de unidades.
        "Ayuda · Conversor de unidades" => "Help · Unit converter",
        "Cómo usar el conversor de unidades" => "How to use the unit converter",
        "F8 abre o cierra la ventana; Escape cierra la ayuda si está abierta o, si no, la ventana; × o Cerrar vuelven a la calculadora." => {
            "F8 opens or closes the window; Escape closes the help if it is open or, otherwise, the window; × or Close returns to the calculator."
        }
        "1. Elige una categoría en la lista izquierda. Al cambiarla, ambas unidades vuelven a la primera de esa categoría." => {
            "1. Choose a category in the left list. Changing it resets both units to the first unit in that category."
        }
        "2. Escribe la magnitud en el campo superior. Se aceptan signo, punto decimal y notación científica." => {
            "2. Type the amount in the top field. A sign, decimal point, and scientific notation are accepted."
        }
        "3. Selecciona la unidad roja (izquierda) y la verde (derecha). La línea superior convierte izquierda → derecha; la inferior hace el recorrido inverso." => {
            "3. Select the red unit (left) and the green unit (right). The top line converts left → right; the bottom line converts the other way."
        }
        "4. Las dos líneas se recalculan al instante; 1,5, el texto inválido o vacío muestran ... sin modal." => {
            "4. Both lines update immediately; 1.5 with a comma, invalid text, or an empty amount shows ... without a dialog."
        }
        "5. El catálogo tiene 14 categorías y 169 unidades; la temperatura usa relaciones afines, no ratios." => {
            "5. The catalog has 14 categories and 169 units; temperature uses affine conversions, not ratios."
        }
        "Límite conocido: la ventana no guarda la categoría ni las unidades elegidas al cerrarse." => {
            "Known limitation: the window does not save the selected category or units when it closes."
        }

        // Ayuda de la columna.
        "Ayuda · Columna de números" => "Help · Column of numbers",
        "Filas, operador por omisión y ángulo" => "Rows, default operator, and angle",
        "F2 edita la fila seleccionada mientras la columna está abierta. Escape cierra la ayuda si está abierta o, si no, la ventana." => {
            "F2 edits the selected row while the column is open. Escape closes the help if it is open or, otherwise, the window."
        }
        "Escribe una fila en el campo activo y pulsa Enter. Si no escribes operador inicial se usa el operador por omisión." => {
            "Type a row in the active field and press Enter. If there is no leading operator, the default operator is used."
        }
        "Selecciona una fila con un clic. Pulsa F2 o Editar para modificarla; Enter guarda y recalcula en cascada." => {
            "Select a row with a click. Press F2 or Edit to change it; Enter saves and recalculates in a cascade."
        }
        "La columna derecha muestra el valor de cada fila; Resultado aplica los operadores al acumulador." => {
            "The right column shows each row's value; Result applies the operators to the accumulator."
        }
        "+ Fila inserta debajo de la seleccionada (o al final); - Fila elimina la seleccionada; Limpiar vacía todo sin confirmación." => {
            "+ Row inserts below the selected row (or at the end); - Row deletes the selected row; Clear empties everything without confirmation."
        }
        "Opciones permite cambiar el operador por omisión y el ángulo (Grados/Radians/Gradianes)." => {
            "Options changes the default operator and angle (Degrees/Radians/Gradians)."
        }
        "Una fila que empieza por ; queda deshabilitada en gris. Un error deja Resultado en error, sin modal." => {
            "A row beginning with ; is disabled in gray. An error leaves Result as error, without a dialog."
        }
        "Las filas confirmadas, el operador por omisión y el ángulo se guardan en %APPDATA%\\rhex-app\\columna.txt y se restauran al volver a abrir la columna. La fila a medio editar y la selección no se persisten (decisión propia D-048)." => {
            "Confirmed rows, the default operator, and the angle are saved in %APPDATA%\\rhex-app\\columna.txt and restored when the column is reopened. The row being edited and the selection are not persisted (project decision D-048)."
        }

        // Ayuda de configuración.
        "Ayuda · Configuración" => "Help · Program settings",
        "Ajustes locales de rHEXelon" => "Local rHEXelon settings",
        "Los textos de esta ayuda son propios. El idioma se cambia en Configuración → Idioma. Escape cierra esta ayuda o, sin ella, la ventana descartando el borrador." => {
            "This help text is our own. Change the language in Settings → Language. Escape closes this help or, without it, the window, discarding the draft."
        }
        "General: las cuatro casillas de recordar deciden qué se restaura al reabrir. Guardar aplica sin cerrar; Aceptar aplica y cierra; Cancelar descarta el borrador." => {
            "General: the four Remember checkboxes decide what is restored on reopening. Save applies without closing; OK applies and closes; Cancel discards the draft."
        }
        "Teclado: elige un elemento del inventario y pulsa una posición, o arrástralo hasta ella. Arrastra una tecla asignada a otra posición para intercambiarlas. Vaciar posición limpia la seleccionada; Restablecer todos vuelve a los cinco conjuntos observados." => {
            "Keyboard: select an item from the list and click a slot, or drag it there. Drag an assigned key to another slot to swap them. Clear slot clears the selected slot; Reset all restores the five observed sets."
        }
        "Siempre encima se activa o desactiva desde Opciones o con Ctrl+T y se guarda en los ajustes." => {
            "Always on top is toggled from Options or with Ctrl+T and saved in the settings."
        }
        "Los archivos propios están en %APPDATA%\\rhex-app: sesión, usuarios, ajustes, teclados y columna. Nunca se usa %APPDATA%\\HEXelon." => {
            "The application's own files live in %APPDATA%\\rhex-app: session, users, settings, keyboards, and column. %APPDATA%\\HEXelon is never used."
        }
        "Ajustar a bordes, inicio con Windows, pistas, bandeja y separador de miles se aplican al guardar los ajustes." => {
            "Snap to edges, Start with Windows, hints, tray, and thousands separator are applied when settings are saved."
        }
        "Idioma: elige Español o English y pulsa Guardar o Aceptar; el cambio se aplica al instante y queda guardado en ajustes.txt." => {
            "Language: choose Español or English and press Save or OK; the change is applied immediately and saved in ajustes.txt."
        }
        "Los nombres e identificadores matemáticos (Sin, Root, Pi…) no se traducen, para que las expresiones funcionen igual en todos los idiomas." => {
            "Mathematical names and identifiers (Sin, Root, Pi…) are not translated, so expressions work the same in every language."
        }

        // Ayuda de funciones y variables.
        "Ayuda · Funciones y constantes" => "Help · Functions and constants",
        "Gestión local de funciones de usuario" => "Local user function management",
        "Los botones Importar/Exportar del original eran flujos online y quedan fuera de alcance." => {
            "The original Import/Export buttons were online flows and remain out of scope."
        }
        "Filtra por nombre con el campo superior o cambia entre Todas, Integradas y Usuario." => {
            "Filter by name with the top field or switch between All, Built-in, and User."
        }
        "Nueva crea una función de usuario con nombre, variables formales, fórmula, autor y descripción. Editar cambia todo menos el nombre; Eliminar borra sin confirmación." => {
            "New creates a user function with a name, formal parameters, formula, author, and description. Edit changes everything except the name; Delete removes it without confirmation."
        }
        "Insertar escribe el nombre seleccionado en la expresión sin añadir paréntesis; Limpiar expresión borra primero la calculadora activa." => {
            "Insert writes the selected name into the expression without parentheses; Clear expression clears the active calculator first."
        }
        "Las funciones se guardan en %APPDATA%\\rhex-app\\usuarios.txt con un formato propio; las tres calculadoras se reevalúan al cambiar una definición." => {
            "Functions are saved in %APPDATA%\\rhex-app\\usuarios.txt in our own format; all three calculators are re-evaluated when a definition changes."
        }
        "Los nombres no distinguen mayúsculas y no pueden chocar con funciones, constantes u otras definiciones de usuario. El máximo es de 1000 funciones y 1000 variables." => {
            "Names are case-insensitive and cannot collide with built-in functions, constants, or other user definitions. The limit is 1000 functions and 1000 variables."
        }
        "El botón × o Cerrar vuelve a la calculadora sin insertar nada. Escape cierra primero la ayuda; después cancela el formulario abierto o, si no hay formulario, cierra la ventana." => {
            "The × or Close button returns to the calculator without inserting anything. Escape closes the help first; after that it cancels the open form or, if there is no form, closes the window."
        }
        "Ayuda · Variables de usuario" => "Help · User variables",
        "Alta, edición y uso de variables locales" => "Creating, editing, and using local variables",
        "El valor debe ser un número decimal finito; se guarda el texto introducido para reeditarlo." => {
            "The value must be a finite decimal number; the entered text is saved so it can be edited again."
        }
        "F3 abre este gestor. Nueva habilita los campos Nombre y Valor; Guardar valida y añade la fila." => {
            "F3 opens this manager. New enables the Name and Value fields; Save validates and adds the row."
        }
        "Selecciona una variable y pulsa Editar para cambiar su nombre o valor. Guardar renombra la entrada; el nombre es único sin distinguir mayúsculas." => {
            "Select a variable and press Edit to change its name or value. Save renames the entry; the name is unique and case-insensitive."
        }
        "Insertar escribe el nombre en la expresión de la calculadora activa y reevalúa. Eliminar borra sin confirmación." => {
            "Insert writes the name into the active calculator's expression and re-evaluates. Delete removes it without confirmation."
        }
        "El máximo es de 1000 variables y 1000 funciones. Los valores se guardan como Extended de 80 bits en el formato propio de usuarios." => {
            "The limit is 1000 variables and 1000 functions. Values are stored as 80-bit Extended numbers in the application's own user format."
        }
        "Los nombres pueden aparecer también en el prompter con su valor. El botón × o Cerrar vuelve sin insertar nada. Escape cierra primero la ayuda; después cancela el formulario abierto o, si no hay formulario, cierra la ventana." => {
            "Names also appear in the prompter with their value. The × or Close button returns without inserting anything. Escape closes the help first; after that it cancels the open form or, if there is no form, closes the window."
        }
        "Cierra esta ayuda y vuelve a la ventana anterior" => "Close this help and return to the previous window",

        // Acerca de.
        "Cierra la información Acerca de" => "Close the About information",
        "rHEXelon {}" => "rHEXelon {}",
        "Reescritura independiente en Rust inspirada en HEXelon MAX." => {
            "Independent Rust rewrite inspired by HEXelon MAX."
        }
        "Sin relación directa, afiliación ni respaldo de HEXelon MAX ni de su autor." => {
            "Not directly related to, affiliated with, or endorsed by HEXelon MAX or its author."
        }
        "Inspirada en HEXelon MAX 6.07, obra de Jerzy Znamirowski." => {
            "Inspired by HEXelon MAX 6.07, by Jerzy Znamirowski."
        }
        "© 2026 Liubis Lastre · Licencia MIT · Recursos gráficos propios." => {
            "© 2026 Liubis Lastre · MIT License · Own graphic assets."
        }
        "Datos locales en %APPDATA%\\rhex-app: sesión, usuarios, ajustes, teclados y columna." => {
            "Local data in %APPDATA%\\rhex-app: session, users, settings, keyboards, and column."
        }
        "Esta versión funciona sin red y no incluye servicios online." => {
            "This release works offline and includes no online services."
        }

        // Errores de evaluación y avisos de la aplicación.
        "Falta una fórmula." => "Missing expression.",
        "Expresión incompleta." => "Incomplete expression.",
        "Revisa la sintaxis de la expresión." => "Check the expression syntax.",
        "Número fuera de rango." => "Number out of range.",
        "Nombre desconocido." => "Unknown name.",
        "Variable no definida." => "Undefined variable.",
        "Número de argumentos incorrecto." => "Wrong number of arguments.",
        "División por cero." => "Division by zero.",
        "Argumento fuera del dominio." => "Argument out of domain.",
        "Potencia no válida." => "Invalid power.",
        "Resultado fuera de rango." => "Result out of range.",
        "Desbordamiento de punto flotante." => "Floating-point overflow.",
        "Se esperaba exactamente 0 o 1." => "Expected exactly 0 or 1.",
        "Se requiere un número entero." => "An integer is required.",
        "Desplazamiento no válido." => "Invalid shift.",
        "Resultado de bits fuera de rango." => "Bit result out of range.",
        "Argumentos de combinatoria no válidos." => "Invalid combinatorics arguments.",
        "Literal de base no válido." => "Invalid base literal.",
        "El resultado no se puede mostrar en esa base." => {
            "The result cannot be displayed in that base."
        }
        "La expresión es demasiado compleja." => "The expression is too complex.",
        "No se pudo evaluar la expresión." => "The expression could not be evaluated.",
        "No se pudieron cargar algunos datos" => "Some data could not be loaded",
        "No se pudieron guardar los datos" => "Could not save data",
        "No se pudieron guardar todos los cambios:\n{}" => "Some changes could not be saved:\n{}",
        "Desbordamiento" => "Overflow",
        "Historial" => "History",
        "Solo se guardan expresiones con un resultado válido." => {
            "Only expressions with a valid result can be saved."
        }
        "La expresión se ha añadido al historial." => "The expression was added to history.",
        "El nombre de la función es obligatorio." => "The function name is required.",
        "La fórmula es obligatoria." => "The formula is required.",
        "La descripción admite como máximo 255 caracteres." => {
            "The description can be at most 255 characters long."
        }
        "Se alcanzó el máximo de {} funciones de usuario." => {
            "The limit of {} user functions has been reached."
        }
        "Ya existe una función de usuario con ese nombre." => {
            "A user function with that name already exists."
        }
        "La función seleccionada ya no existe." => "The selected function no longer exists.",
        "Revisa el nombre, las variables formales y la fórmula." => {
            "Check the name, formal parameters, and formula."
        }
        "El nombre de la variable es obligatorio." => "The variable name is required.",
        "El valor es obligatorio." => "The value is required.",
        "El valor debe ser un número decimal válido." => "The value must be a valid decimal number.",
        "Ya existe una variable de usuario con ese nombre." => {
            "A user variable with that name already exists."
        }
        "Se alcanzó el máximo de {} variables de usuario." => {
            "The limit of {} user variables has been reached."
        }
        "La variable seleccionada ya no existe." => "The selected variable no longer exists.",
        "Revisa el nombre y el valor de la variable." => "Check the variable's name and value.",

        // Errores de datos y registro. Los detalles del sistema se conservan.
        "Sesión: {}" => "Session: {}",
        "Funciones y variables: {}" => "Functions and variables: {}",
        "Ajustes: {}" => "Settings: {}",
        "Teclados: {}" => "Keyboards: {}",
        "Columna: {}" => "Column: {}",
        "Funciones y variables" => "Functions and variables",
        "Ajustes" => "Settings",
        "Teclados" => "Keyboards",
        "Sesión" => "Session",
        "Columna" => "Column",
        "No se pudo abrir el registro de inicio: {}" => {
            "Could not open the startup registry key: {}"
        }
        "No se pudo obtener la ruta de rHEXelon: {}" => "Could not get the rHEXelon path: {}",
        "No se pudo activar el inicio con Windows: {}" => {
            "Could not enable Start with Windows: {}"
        }
        "No se pudo consultar el inicio con Windows: {}" => {
            "Could not query Start with Windows: {}"
        }
        "No se pudo desactivar el inicio con Windows: {}" => {
            "Could not disable Start with Windows: {}"
        }
        "Se apartó el archivo ilegible en {} para no sobrescribirlo." => {
            "The unreadable file was moved to {} so it would not be overwritten."
        }
        "Además, no se pudo apartar el archivo ilegible: {}" => {
            "In addition, the unreadable file could not be moved aside: {}"
        }

        // Validación de los formatos propios (ajustes, sesión, usuarios,
        // columna y teclados).
        "archivo de ajustes vacío" => "empty settings file",
        "cabecera de ajustes desconocida" => "unknown settings header",
        "línea de ajustes sin '='" => "settings line without '='",
        "idioma de ajuste repetido" => "duplicate language setting",
        "idioma guardado inválido" => "invalid saved language",
        "apariencia guardada inválida" => "invalid saved appearance",
        "casilla de ajuste repetida" => "duplicate settings checkbox",
        "separador de agrupación inválido" => "invalid grouping separator",
        "separador de agrupación no observado" => "grouping separator was not observed",
        "clave de ajuste desconocida" => "unknown settings key",
        "falta remember_angle" => "missing remember_angle",
        "falta remember_numeral" => "missing remember_numeral",
        "falta remember_expression" => "missing remember_expression",
        "falta remember_memory" => "missing remember_memory",
        "archivo de columna vacío" => "empty column file",
        "cabecera de columna desconocida" => "unknown column header",
        "línea de columna sin '='" => "column line without '='",
        "recuento de columna repetido" => "duplicate column count",
        "recuento de columna inválido" => "invalid column count",
        "columna guardada demasiado grande" => "saved column is too large",
        "fila de columna antes del recuento" => "column row before the count",
        "índice de fila inválido" => "invalid row index",
        "fila de columna fuera del recuento" => "column row outside the count",
        "fila de columna repetida" => "duplicate column row",
        "operador de columna repetido" => "duplicate column operator",
        "ángulo de columna repetido" => "duplicate column angle",
        "falta rows.count" => "missing rows.count",
        "falta el operador de columna" => "missing column operator",
        "falta el ángulo de columna" => "missing column angle",
        "sesión vacía" => "empty session",
        "cabecera de sesión desconocida" => "unknown session header",
        "calculadora activa inválida" => "invalid active calculator",
        "memoria hexadecimal inválida" => "invalid hexadecimal memory",
        "la memoria guardada no es finita" => "saved memory is not finite",
        "recuento de historial inválido" => "invalid history count",
        "historial guardado demasiado grande" => "saved history is too large",
        "calculadora guardada inválida" => "invalid saved calculator",
        "falta una expresión guardada" => "missing saved expression",
        "falta un resultado guardado" => "missing saved result",
        "demasiadas variables guardadas" => "too many saved variables",
        "demasiadas funciones guardadas" => "too many saved functions",
        "variable no válida {}: {error}" => "invalid variable {}: {error}",
        "función no válida {}: {error}" => "invalid function {}: {error}",
        "archivo de usuarios vacío" => "empty users file",
        "cabecera de usuarios desconocida" => "unknown users header",
        "variable fuera de recuento" => "variable outside the declared count",
        "valor de variable hexadecimal inválido" => "invalid hexadecimal variable value",
        "función fuera de recuento" => "function outside the declared count",
        "falta variables.count" => "missing variables.count",
        "falta functions.count" => "missing functions.count",
        "recuento de usuarios incoherente" => "inconsistent users count",
        "falta nombre de variable" => "missing variable name",
        "falta valor de variable" => "missing variable value",
        "bits de variable inválidos" => "invalid variable bits",
        "falta texto de variable" => "missing variable text",
        "falta nombre de función" => "missing function name",
        "faltan parámetros" => "missing parameters",
        "falta fórmula de función" => "missing function formula",
        "falta autor de función" => "missing function author",
        "falta descripción de función" => "missing function description",
        "recuento de usuarios inválido" => "invalid users count",
        "demasiados usuarios guardados" => "too many saved users",
        "nombre de usuario duplicado: {}" => "duplicate user name: {}",
        "columna demasiado grande" => "column is too large",
        "valor booleano inválido" => "invalid boolean value",
        "modo angular guardado inválido" => "invalid saved angle mode",
        "base guardada inválida" => "invalid saved base",
        "formato de decimales inválido" => "invalid decimal format",
        "cantidad de decimales guardada inválida" => "invalid saved decimal count",
        "texto hexadecimal de longitud impar" => "hexadecimal text has odd length",
        "texto guardado no es UTF-8" => "saved text is not UTF-8",
        "dígito hexadecimal inválido" => "invalid hexadecimal digit",
        "detalle" => "detail",
        "no se pudo leer" => "could not read",
        "no se pudo apartar el archivo ilegible" => "could not move the unreadable file aside",
        "no se pudo crear" => "could not create",
        "no se pudo escribir" => "could not write",
        "no se pudo reemplazar" => "could not replace",
        "archivo de teclados vacío" => "empty keyboards file",
        "cabecera de teclados desconocida" => "unknown keyboards header",
        "línea de teclados sin '='" => "keyboards line without '='",
        "conjunto activo repetido" => "duplicate active set",
        "conjunto activo inválido" => "invalid active set",
        "conjunto activo fuera de rango" => "active set out of range",
        "clave de teclado desconocida" => "unknown keyboard key",
        "clave de tecla inválida" => "invalid key name",
        "clave de posición inválida" => "invalid slot name",
        "campo de teclado desconocido" => "unknown keyboard field",
        "número de conjunto inválido" => "invalid set number",
        "número de posición inválido" => "invalid slot number",
        "conjunto o posición fuera de rango" => "set or slot out of range",
        "posición de teclado repetida" => "duplicate keyboard slot",
        "código de tecla desconocido" => "unknown key code",
        "faltan posiciones en el archivo de teclados" => {
            "missing slots in the keyboards file"
        }
        "falta el conjunto activo" => "missing active set",
        _ => return None,
    })
}

/// Nombre visible de una categoría del conversor de unidades.
#[must_use]
pub fn category_name(lang: Language, name: &'static str) -> &'static str {
    match lang {
        Language::Spanish => spanish_category(name).unwrap_or(name),
        Language::English => name,
    }
}

/// Etiqueta visible de una unidad; las no traducidas conservan la etiqueta
/// canónica en inglés. La categoría desambigua nombres repetidos (`minute` y
/// `second` son unidades de ángulo y también de tiempo).
#[must_use]
pub fn unit_label(lang: Language, category: &'static str, label: &'static str) -> &'static str {
    match lang {
        Language::Spanish => match (category, label) {
            ("angle", "minute") => "minuto de arco",
            ("angle", "second") => "segundo de arco",
            _ => crate::i18n_units::spanish(label).unwrap_or(label),
        },
        Language::English => label,
    }
}

fn spanish_category(name: &str) -> Option<&'static str> {
    Some(match name {
        "angle" => "ángulo",
        "area" => "área",
        "energy" => "energía",
        "information" => "información",
        "length" => "longitud",
        "mass" => "masa",
        "power" => "potencia",
        "prefix" => "prefijo",
        "pressure" => "presión",
        "quantity" => "cantidad",
        "speed" => "velocidad",
        "temperature" => "temperatura",
        "time" => "tiempo",
        "volume" => "volumen",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::{category_name, english, localize_runtime, tf, tr, Language};

    /// Devuelve las claves de las llamadas `tr(lang, "…")` y `tf(lang, "…")`
    /// de los archivos indicados. Las claves son literales Rust normales.
    fn keys_in(source: &str) -> Vec<String> {
        let bytes = source.as_bytes();
        let mut keys = Vec::new();
        let mut index = 0;
        while index + 3 <= bytes.len() {
            let candidate = &bytes[index..index + 3];
            let boundary = index == 0
                || !(bytes[index - 1].is_ascii_alphanumeric() || bytes[index - 1] == b'_');
            if boundary && (candidate == b"tr(" || candidate == b"tf(") {
                let mut cursor = index + 3;
                // Primer argumento: hasta la primera coma (idioma o expresión).
                let Some(relative_comma) = bytes[cursor..].iter().position(|byte| *byte == b',')
                else {
                    index += 1;
                    continue;
                };
                cursor += relative_comma + 1;
                let leading = bytes[cursor..]
                    .iter()
                    .take_while(|byte| byte.is_ascii_whitespace())
                    .count();
                cursor += leading;
                let literal = &source[cursor..];
                if let Some(after_quote) = literal.strip_prefix('"') {
                    let mut escaped = false;
                    for (offset, character) in after_quote.char_indices() {
                        if character == '\\' && !escaped {
                            escaped = true;
                            continue;
                        }
                        if character == '"' && !escaped {
                            // El escáner necesita el literal fuente: se vuelve a
                            // leer para conservar los escapes y deshacerlos.
                            let token = &literal[1..=offset];
                            let mut decoded = String::new();
                            let mut chars = token.chars();
                            while let Some(ch) = chars.next() {
                                if ch == '\\' {
                                    if let Some(next) = chars.next() {
                                        match next {
                                            'n' => decoded.push('\n'),
                                            '\\' => decoded.push('\\'),
                                            '"' => decoded.push('"'),
                                            other => decoded.push(other),
                                        }
                                    }
                                } else {
                                    decoded.push(ch);
                                }
                            }
                            keys.push(decoded);
                            break;
                        }
                        escaped = false;
                    }
                }
            }
            index += 1;
        }
        keys
    }

    #[test]
    fn cada_clave_usada_en_la_aplicacion_tiene_traduccion_inglesa() {
        let sources = [
            ("app.rs", include_str!("app.rs")),
            ("view.rs", include_str!("view.rs")),
            ("lib.rs", include_str!("lib.rs")),
        ];
        let mut missing = Vec::new();
        let mut total = 0;
        for (name, source) in sources {
            for key in keys_in(source) {
                total += 1;
                if english(&key).is_none() {
                    missing.push(format!("{name}: {key}"));
                }
            }
        }
        assert!(
            total > 200,
            "el escáner debe encontrar las claves de la interfaz: {total}"
        );
        assert!(missing.is_empty(), "claves sin inglés: {missing:#?}");
    }

    #[test]
    fn los_codigos_y_los_nombres_nativos_no_dependen_del_idioma_activo() {
        for language in Language::ALL {
            assert_eq!(Language::from_code(language.code()), Some(language));
            assert_ne!(language.native_name(), "");
        }
        assert_eq!(Language::from_code("fr"), None);
        assert_eq!(Language::from_code(""), None);
        assert_eq!(Language::default(), Language::Spanish);
        assert_eq!(tr(Language::Spanish, "Archivo"), "Archivo");
        assert_eq!(tr(Language::English, "Archivo"), "File");
    }

    #[test]
    fn las_plantillas_conservan_el_numero_de_marcas() {
        let key = "Separador de miles en el resultado — actual: {}";
        assert_eq!(
            tf(Language::Spanish, key, &["«.»"]),
            "Separador de miles en el resultado — actual: «.»"
        );
        assert_eq!(
            tf(Language::English, key, &["«.»"]),
            "Thousands separator in the result — current: «.»"
        );
        assert!(tr(Language::English, "Sesión: {}").contains("{}"));
        assert_eq!(
            tr(Language::English, "Fórmula: {} · Autor: {} · {}")
                .matches("{}")
                .count(),
            3
        );
    }

    #[test]
    fn las_categorias_se_traducen_sin_cambiar_su_identificador() {
        assert_eq!(category_name(Language::English, "angle"), "angle");
        assert_eq!(category_name(Language::Spanish, "angle"), "ángulo");
        assert_eq!(
            category_name(Language::Spanish, "temperature"),
            "temperatura"
        );
        assert_eq!(category_name(Language::Spanish, "unknown"), "unknown");
    }

    #[test]
    fn los_detalles_con_datos_variables_se_traducen_por_prefijos() {
        assert_eq!(
            localize_runtime(
                Language::English,
                "no se pudo leer C:\\datos\\sesion.txt: acceso"
            ),
            "could not read C:\\datos\\sesion.txt: acceso"
        );
        assert_eq!(
            localize_runtime(Language::English, "línea 7 sin '='"),
            "line 7 without '='"
        );
        assert_eq!(
            localize_runtime(Language::English, "falta la fila 2 de columna"),
            "missing column row 2"
        );
        assert_eq!(
            localize_runtime(Language::English, "texto desconocido"),
            "texto desconocido"
        );
        assert_eq!(
            localize_runtime(Language::Spanish, "unknown settings header"),
            "unknown settings header"
        );
    }
}
