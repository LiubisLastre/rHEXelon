//! Persistencia local propia de la sesión de la ventana principal.
//!
//! El formato es de texto, versionado y ajeno al de `HEXelon`. Nunca se escribe
//! en `%APPDATA%\HEXelon`: el camino por defecto es
//! `%APPDATA%\rhex-app\sesion.txt`.

#![allow(
    clippy::format_push_string,
    clippy::struct_excessive_bools,
    clippy::too_many_lines
)]

use crate::i18n::Language;
use crate::theme::Appearance;
use rhex_core::{AngleUnit, ColumnOperator, DigitFormat, Extended, OutputBase, Session};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const MAGIC: &str = "rhex-sesion=1";
const USER_MAGIC: &str = "rhex-usuarios=1";
const SETTINGS_MAGIC: &str = "rhex-ajustes=1";
const COLUMN_MAGIC: &str = "rhex-columna=1";
pub(crate) const MAX_HISTORY: usize = 10_000;
pub(crate) const MAX_USER_ITEMS: usize = 1_000;
/// Máximo de filas que se aceptan en la columna persistida.
pub const MAX_COLUMN_ROWS: usize = 10_000;

/// Casillas de «recordar» que gobiernan la restauración de la sesión.
///
/// Por omisión están desmarcadas, como en la configuración observada del
/// original. La pantalla de ajustes permite activarlas y guardarlas aparte.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RememberOptions {
    /// Recordar el modo angular de cada calculadora.
    pub angle: bool,
    /// Recordar la base de salida de cada calculadora.
    pub numeral_system: bool,
    /// Recordar la expresión de cada calculadora.
    pub expression: bool,
    /// Recordar el valor de la memoria.
    pub memory: bool,
}

/// Separadores de agrupación observados en el combo original, en su orden.
pub const GROUP_SEPARATORS: [char; 10] = ['`', ' ', '\'', ',', '.', '‘', '’', '°', '´', '·'];

/// Ajustes locales propios que se conservan entre ejecuciones.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalSettings {
    /// Idioma de la interfaz; ausente en archivos anteriores = español.
    pub language: Language,
    /// Apariencia de todas las ventanas; ausente en archivos anteriores = clara.
    pub appearance: Appearance,
    /// Casillas de «recordar» del grupo «Al cerrar el programa».
    pub remember: RememberOptions,
    /// Ventana siempre encima; opcional al leer archivos anteriores.
    pub always_on_top: bool,
    /// Separador de agrupación elegido; los archivos anteriores usan backtick.
    pub group_separator: char,
    /// Preferencia de inicio con Windows; el registro solo se toca desde `run`.
    pub auto_start: bool,
    /// Muestra pistas propias al pasar el ratón.
    pub show_hints: bool,
    /// Ajusta la ventana al borde más cercano del monitor al soltar el ratón.
    pub snap_to_borders: bool,
    /// Muestra el icono de la aplicación en la bandeja del sistema.
    pub tray_active: bool,
    /// Minimiza a la bandeja en lugar de a la barra de tareas.
    pub minimize_to_tray: bool,
}

impl Default for LocalSettings {
    fn default() -> Self {
        Self {
            language: Language::Spanish,
            appearance: Appearance::Light,
            remember: RememberOptions::default(),
            always_on_top: false,
            group_separator: '`',
            auto_start: false,
            show_hints: true,
            snap_to_borders: true,
            tray_active: true,
            minimize_to_tray: true,
        }
    }
}

impl LocalSettings {
    /// Serializa los ajustes al formato propio `rhex-ajustes=1`.
    #[must_use]
    pub fn encode(&self) -> String {
        let mut output = String::new();
        output.push_str(SETTINGS_MAGIC);
        output.push('\n');
        output.push_str(&format!("language={}\n", self.language.code()));
        output.push_str(&format!("appearance={}\n", self.appearance.code()));
        output.push_str(&format!("remember_angle={}\n", bit(self.remember.angle)));
        output.push_str(&format!(
            "remember_numeral={}\n",
            bit(self.remember.numeral_system)
        ));
        output.push_str(&format!(
            "remember_expression={}\n",
            bit(self.remember.expression)
        ));
        output.push_str(&format!("remember_memory={}\n", bit(self.remember.memory)));
        output.push_str(&format!("always_on_top={}\n", bit(self.always_on_top)));
        output.push_str(&format!(
            "group_separator={}\n",
            u32::from(self.group_separator)
        ));
        output.push_str(&format!("auto_start={}\n", bit(self.auto_start)));
        output.push_str(&format!("show_hints={}\n", bit(self.show_hints)));
        output.push_str(&format!("snap_to_borders={}\n", bit(self.snap_to_borders)));
        output.push_str(&format!("tray_active={}\n", bit(self.tray_active)));
        output.push_str(&format!(
            "minimize_to_tray={}\n",
            bit(self.minimize_to_tray)
        ));
        output
    }

    /// Interpreta el formato de ajustes propio.
    ///
    /// # Errors
    ///
    /// Devuelve `StorageError` si la cabecera o alguna casilla es inválida,
    /// falta o está repetida.
    pub fn decode(text: &str) -> Result<Self, StorageError> {
        let mut lines = text.lines();
        let Some(first) = lines.next() else {
            return Err(StorageError::format("archivo de ajustes vacío"));
        };
        if first.trim_end_matches('\r') != SETTINGS_MAGIC {
            return Err(StorageError::format("cabecera de ajustes desconocida"));
        }
        let mut values: [Option<bool>; 4] = [None; 4];
        let mut language: Option<Language> = None;
        let mut appearance: Option<Appearance> = None;
        let mut always_on_top: Option<bool> = None;
        let mut group_separator: Option<char> = None;
        let mut auto_start: Option<bool> = None;
        let mut show_hints: Option<bool> = None;
        let mut snap_to_borders: Option<bool> = None;
        let mut tray_active: Option<bool> = None;
        let mut minimize_to_tray: Option<bool> = None;
        for raw_line in lines {
            let line = raw_line.trim_end_matches('\r');
            if line.is_empty() {
                continue;
            }
            let Some((key, value)) = line.split_once('=') else {
                return Err(StorageError::format("línea de ajustes sin '='"));
            };
            if key == "language" {
                if language.is_some() {
                    return Err(StorageError::format("idioma de ajuste repetido"));
                }
                language = Some(
                    Language::from_code(value)
                        .ok_or_else(|| StorageError::format("idioma guardado inválido"))?,
                );
                continue;
            }
            if key == "appearance" {
                if appearance.is_some() {
                    return Err(StorageError::format("casilla de ajuste repetida"));
                }
                appearance = Some(
                    Appearance::from_code(value)
                        .ok_or_else(|| StorageError::format("apariencia guardada inválida"))?,
                );
                continue;
            }
            if key == "always_on_top" {
                if always_on_top.is_some() {
                    return Err(StorageError::format("casilla de ajuste repetida"));
                }
                always_on_top = Some(parse_bit(value)?);
                continue;
            }
            if key == "group_separator" {
                if group_separator.is_some() {
                    return Err(StorageError::format("casilla de ajuste repetida"));
                }
                let codepoint = value
                    .parse::<u32>()
                    .map_err(|_| StorageError::format("separador de agrupación inválido"))?;
                let chosen = char::from_u32(codepoint)
                    .filter(|chosen| GROUP_SEPARATORS.contains(chosen))
                    .ok_or_else(|| StorageError::format("separador de agrupación no observado"))?;
                group_separator = Some(chosen);
                continue;
            }
            if key == "auto_start" {
                if auto_start.is_some() {
                    return Err(StorageError::format("casilla de ajuste repetida"));
                }
                auto_start = Some(parse_bit(value)?);
                continue;
            }
            if key == "show_hints" {
                if show_hints.is_some() {
                    return Err(StorageError::format("casilla de ajuste repetida"));
                }
                show_hints = Some(parse_bit(value)?);
                continue;
            }
            if key == "snap_to_borders" {
                if snap_to_borders.is_some() {
                    return Err(StorageError::format("casilla de ajuste repetida"));
                }
                snap_to_borders = Some(parse_bit(value)?);
                continue;
            }
            if key == "tray_active" {
                if tray_active.is_some() {
                    return Err(StorageError::format("casilla de ajuste repetida"));
                }
                tray_active = Some(parse_bit(value)?);
                continue;
            }
            if key == "minimize_to_tray" {
                if minimize_to_tray.is_some() {
                    return Err(StorageError::format("casilla de ajuste repetida"));
                }
                minimize_to_tray = Some(parse_bit(value)?);
                continue;
            }
            let slot = match key {
                "remember_angle" => 0,
                "remember_numeral" => 1,
                "remember_expression" => 2,
                "remember_memory" => 3,
                _ => return Err(StorageError::format("clave de ajuste desconocida")),
            };
            if values[slot].is_some() {
                return Err(StorageError::format("casilla de ajuste repetida"));
            }
            values[slot] = Some(parse_bit(value)?);
        }
        let [angle, numeral_system, expression, memory] = values;
        Ok(Self {
            language: language.unwrap_or_default(),
            appearance: appearance.unwrap_or_default(),
            remember: RememberOptions {
                angle: angle.ok_or_else(|| StorageError::format("falta remember_angle"))?,
                numeral_system: numeral_system
                    .ok_or_else(|| StorageError::format("falta remember_numeral"))?,
                expression: expression
                    .ok_or_else(|| StorageError::format("falta remember_expression"))?,
                memory: memory.ok_or_else(|| StorageError::format("falta remember_memory"))?,
            },
            always_on_top: always_on_top.unwrap_or(false),
            group_separator: group_separator.unwrap_or('`'),
            auto_start: auto_start.unwrap_or(false),
            show_hints: show_hints.unwrap_or(true),
            snap_to_borders: snap_to_borders.unwrap_or(true),
            tray_active: tray_active.unwrap_or(true),
            minimize_to_tray: minimize_to_tray.unwrap_or(true),
        })
    }
}

const fn column_operator_code(operator: ColumnOperator) -> &'static str {
    match operator {
        ColumnOperator::Add => "add",
        ColumnOperator::Subtract => "subtract",
        ColumnOperator::Multiply => "multiply",
        ColumnOperator::Divide => "divide",
    }
}

fn parse_column_operator(value: &str) -> Result<ColumnOperator, StorageError> {
    match value {
        "add" => Ok(ColumnOperator::Add),
        "subtract" => Ok(ColumnOperator::Subtract),
        "multiply" => Ok(ColumnOperator::Multiply),
        "divide" => Ok(ColumnOperator::Divide),
        _ => Err(StorageError::format(
            "operador de columna guardado inválido",
        )),
    }
}

/// Estado de la columna de números que se conserva entre ejecuciones.
///
/// El formato propio `rhex-columna=1` guarda las filas ya confirmadas, el
/// operador por omisión y el ángulo. La edición a medio confirmar y la
/// selección no se persisten. El original tiene indicios de un `numbers.dat`,
/// pero su contenido no se observó; este almacén es una decisión propia
/// (D‑048) y no pretende copiar aquel formato.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PersistedColumn {
    /// Filas confirmadas, en orden.
    pub rows: Vec<String>,
    /// Operador aplicado a las filas sin operador inicial.
    pub operator: ColumnOperator,
    /// Modo angular de la columna.
    pub angle: AngleUnit,
}

impl Default for PersistedColumn {
    fn default() -> Self {
        Self {
            rows: Vec::new(),
            operator: ColumnOperator::Add,
            angle: AngleUnit::Degrees,
        }
    }
}

impl PersistedColumn {
    /// Serializa la columna al formato propio `rhex-columna=1`.
    #[must_use]
    pub fn encode(&self) -> String {
        let mut output = String::from(COLUMN_MAGIC);
        output.push('\n');
        output.push_str(&format!("rows.count={}\n", self.rows.len()));
        for (index, row) in self.rows.iter().enumerate() {
            output.push_str(&format!("row.{index}={}\n", hex_encode(row.as_bytes())));
        }
        output.push_str(&format!(
            "operator={}\n",
            column_operator_code(self.operator)
        ));
        output.push_str(&format!("angle={}\n", angle_code(self.angle)));
        output
    }

    /// Interpreta el formato propio de la columna.
    ///
    /// # Errors
    ///
    /// Devuelve un error si la cabecera, el recuento, una fila, el operador o
    /// el ángulo son inválidos o faltan.
    pub fn decode(text: &str) -> Result<Self, StorageError> {
        let mut lines = text.lines();
        let Some(first) = lines.next() else {
            return Err(StorageError::format("archivo de columna vacío"));
        };
        if first.trim_end_matches('\r') != COLUMN_MAGIC {
            return Err(StorageError::format("cabecera de columna desconocida"));
        }
        let mut count: Option<usize> = None;
        let mut rows: Vec<Option<String>> = Vec::new();
        let mut operator: Option<ColumnOperator> = None;
        let mut angle: Option<AngleUnit> = None;
        for raw_line in lines {
            let line = raw_line.trim_end_matches('\r');
            if line.is_empty() {
                continue;
            }
            let Some((key, value)) = line.split_once('=') else {
                return Err(StorageError::format("línea de columna sin '='"));
            };
            if key == "rows.count" {
                if count.is_some() {
                    return Err(StorageError::format("recuento de columna repetido"));
                }
                let parsed = value
                    .parse::<usize>()
                    .map_err(|_| StorageError::format("recuento de columna inválido"))?;
                if parsed > MAX_COLUMN_ROWS {
                    return Err(StorageError::format("columna guardada demasiado grande"));
                }
                count = Some(parsed);
                rows = vec![None; parsed];
            } else if let Some(index_text) = key.strip_prefix("row.") {
                if count.is_none() {
                    return Err(StorageError::format("fila de columna antes del recuento"));
                }
                let index = index_text
                    .parse::<usize>()
                    .map_err(|_| StorageError::format("índice de fila inválido"))?;
                let Some(slot) = rows.get_mut(index) else {
                    return Err(StorageError::format("fila de columna fuera del recuento"));
                };
                if slot.is_some() {
                    return Err(StorageError::format("fila de columna repetida"));
                }
                *slot = Some(decode_text(value)?);
            } else if key == "operator" {
                if operator.is_some() {
                    return Err(StorageError::format("operador de columna repetido"));
                }
                operator = Some(parse_column_operator(value)?);
            } else if key == "angle" {
                if angle.is_some() {
                    return Err(StorageError::format("ángulo de columna repetido"));
                }
                angle = Some(parse_angle(value)?);
            }
            // Claves desconocidas: se ignoran para poder ampliar el formato.
        }
        if count.is_none() {
            return Err(StorageError::format("falta rows.count"));
        }
        let rows = rows
            .into_iter()
            .enumerate()
            .map(|(index, row)| {
                row.ok_or_else(|| StorageError::format(format!("falta la fila {index} de columna")))
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self {
            rows,
            operator: operator
                .ok_or_else(|| StorageError::format("falta el operador de columna"))?,
            angle: angle.ok_or_else(|| StorageError::format("falta el ángulo de columna"))?,
        })
    }
}

/// Estado persistible de una calculadora.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PersistedCalculator {
    /// Expresión de texto.
    pub expression: String,
    /// Modo angular.
    pub angle: AngleUnit,
    /// Base de salida.
    pub base: OutputBase,
    /// Formato de decimales fijos o automático.
    pub digits: DigitFormat,
    /// Agrupador de miles activo en decimal.
    pub group_digits: bool,
}

impl Default for PersistedCalculator {
    fn default() -> Self {
        Self {
            expression: String::new(),
            angle: AngleUnit::Degrees,
            base: OutputBase::Decimal,
            digits: DigitFormat::Auto,
            group_digits: true,
        }
    }
}

/// Instantánea completa y versionada de lo que se guarda entre ejecuciones.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PersistedSession {
    /// Calculadora activa: 0, 1 o 2.
    pub active: usize,
    /// Memoria como bits x87 exactos.
    pub memory_bits: u128,
    /// Historial de más reciente a más antigua: `(expresión, resultado)`.
    pub history: Vec<(String, String)>,
    /// Las tres calculadoras.
    pub calculators: [PersistedCalculator; 3],
    /// Casillas de «recordar».
    pub remember: RememberOptions,
}

/// Error de lectura, escritura o formato de la sesión.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StorageError {
    detail: String,
}

impl StorageError {
    fn format(detail: impl Into<String>) -> Self {
        Self {
            detail: detail.into(),
        }
    }

    fn io(action: &str, path: &Path, error: &std::io::Error) -> Self {
        Self::format(format!("{action} {}: {error}", path.display()))
    }

    /// Detalle en el idioma activo de la interfaz.
    #[must_use]
    pub fn localized(&self, language: Language) -> String {
        crate::i18n::localize_runtime(language, &self.detail)
    }
}

impl fmt::Display for StorageError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.detail)
    }
}

impl std::error::Error for StorageError {}

impl PersistedSession {
    /// Serializa la instantánea al formato de texto propio.
    #[must_use]
    pub fn encode(&self) -> String {
        let mut output = String::new();
        output.push_str(MAGIC);
        output.push('\n');
        output.push_str(&format!("remember_angle={}\n", bit(self.remember.angle)));
        output.push_str(&format!(
            "remember_numeral={}\n",
            bit(self.remember.numeral_system)
        ));
        output.push_str(&format!(
            "remember_expression={}\n",
            bit(self.remember.expression)
        ));
        output.push_str(&format!("remember_memory={}\n", bit(self.remember.memory)));
        output.push_str(&format!("active={}\n", self.active));
        output.push_str(&format!("memory={:032x}\n", self.memory_bits));
        for (index, calculator) in self.calculators.iter().enumerate() {
            output.push_str(&format!(
                "calc.{index}.angle={}\n",
                angle_code(calculator.angle)
            ));
            output.push_str(&format!(
                "calc.{index}.base={}\n",
                base_code(calculator.base)
            ));
            output.push_str(&format!(
                "calc.{index}.digits={}\n",
                digits_code(calculator.digits)
            ));
            output.push_str(&format!(
                "calc.{index}.group={}\n",
                bit(calculator.group_digits)
            ));
            output.push_str(&format!(
                "calc.{index}.expression={}\n",
                hex_encode(calculator.expression.as_bytes())
            ));
        }
        output.push_str(&format!("history.count={}\n", self.history.len()));
        for (index, (expression, result)) in self.history.iter().enumerate() {
            output.push_str(&format!(
                "history.{index}.expression={}\n",
                hex_encode(expression.as_bytes())
            ));
            output.push_str(&format!(
                "history.{index}.result={}\n",
                hex_encode(result.as_bytes())
            ));
        }
        output
    }

    /// Interpreta el formato de texto propio.
    ///
    /// # Errors
    ///
    /// Devuelve `StorageError` si falta la cabecera de versión, un valor es
    /// inválido o el historial declara más entradas de las admitidas.
    pub fn decode(text: &str) -> Result<Self, StorageError> {
        let mut lines = text.lines();
        let Some(first) = lines.next() else {
            return Err(StorageError::format("sesión vacía"));
        };
        if first.trim_end_matches('\r') != MAGIC {
            return Err(StorageError::format("cabecera de sesión desconocida"));
        }
        let mut state = Self::default();
        let mut history_count: Option<usize> = None;
        let mut history_expressions: Vec<Option<String>> = Vec::new();
        let mut history_results: Vec<Option<String>> = Vec::new();
        for (line_number, raw_line) in lines.enumerate() {
            let line = raw_line.trim_end_matches('\r');
            if line.is_empty() {
                continue;
            }
            let Some((key, value)) = line.split_once('=') else {
                return Err(StorageError::format(format!(
                    "línea {} sin '='",
                    line_number + 2
                )));
            };
            match key {
                "remember_angle" => state.remember.angle = parse_bit(value)?,
                "remember_numeral" => state.remember.numeral_system = parse_bit(value)?,
                "remember_expression" => state.remember.expression = parse_bit(value)?,
                "remember_memory" => state.remember.memory = parse_bit(value)?,
                "active" => {
                    state.active = value
                        .parse::<usize>()
                        .ok()
                        .filter(|index| *index < 3)
                        .ok_or_else(|| StorageError::format("calculadora activa inválida"))?;
                }
                "memory" => {
                    let bits = u128::from_str_radix(value, 16)
                        .map_err(|_| StorageError::format("memoria hexadecimal inválida"))?;
                    if !Extended::from_bits(bits).is_finite() {
                        return Err(StorageError::format("la memoria guardada no es finita"));
                    }
                    state.memory_bits = bits;
                }
                "history.count" => {
                    let count = value
                        .parse::<usize>()
                        .map_err(|_| StorageError::format("recuento de historial inválido"))?;
                    if count > MAX_HISTORY {
                        return Err(StorageError::format("historial guardado demasiado grande"));
                    }
                    history_count = Some(count);
                    history_expressions = vec![None; count];
                    history_results = vec![None; count];
                }
                _ => {
                    if let Some((index, field)) = parse_calculator_key(key) {
                        if index >= 3 {
                            return Err(StorageError::format("calculadora guardada inválida"));
                        }
                        match field {
                            "angle" => {
                                state.calculators[index].angle = parse_angle(value)?;
                            }
                            "base" => {
                                state.calculators[index].base = parse_base(value)?;
                            }
                            "digits" => {
                                state.calculators[index].digits = parse_digits(value)?;
                            }
                            "group" => {
                                state.calculators[index].group_digits = parse_bit(value)?;
                            }
                            "expression" => {
                                state.calculators[index].expression = decode_text(value)?;
                            }
                            _ => {}
                        }
                    } else if let Some((index, field)) = parse_history_key(key) {
                        let Some(count) = history_count else {
                            return Err(StorageError::format(
                                "entrada de historial antes de history.count",
                            ));
                        };
                        if index >= count {
                            return Err(StorageError::format(
                                "entrada de historial fuera del recuento",
                            ));
                        }
                        let decoded = decode_text(value)?;
                        match field {
                            "expression" => history_expressions[index] = Some(decoded),
                            "result" => history_results[index] = Some(decoded),
                            _ => {}
                        }
                    }
                    // Las claves desconocidas se ignoran para permitir ampliar
                    // el formato sin romper sesiones anteriores.
                }
            }
        }
        state.history = history_expressions
            .into_iter()
            .zip(history_results)
            .map(|(expression, result)| {
                Ok((
                    expression
                        .ok_or_else(|| StorageError::format("falta una expresión guardada"))?,
                    result.ok_or_else(|| StorageError::format("falta un resultado guardado"))?,
                ))
            })
            .collect::<Result<Vec<_>, StorageError>>()?;
        Ok(state)
    }
}

/// Variable de usuario persistible.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserVariable {
    /// Nombre visible; la evaluación no distingue mayúsculas.
    pub name: String,
    /// Valor exacto en Extended.
    pub value: Extended,
    /// Texto introducido en el campo Valor, para reeditarlo.
    pub value_text: String,
}

/// Función de usuario persistible y editable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserFunction {
    /// Nombre visible; la evaluación no distingue mayúsculas.
    pub name: String,
    /// Nombres formales en orden.
    pub parameters: Vec<String>,
    /// Fórmula en la sintaxis de `rhex-core`.
    pub formula: String,
    /// Autor mostrado; por omisión `unknown`, como en el original.
    pub author: String,
    /// Descripción libre.
    pub description: String,
}

/// Colección local de variables y funciones de usuario.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct UserData {
    /// Variables de usuario.
    pub variables: Vec<UserVariable>,
    /// Funciones de usuario.
    pub functions: Vec<UserFunction>,
}

impl UserData {
    /// Valida nombres únicos, colisiones con integrados y fórmulas compilables.
    ///
    /// # Errors
    ///
    /// Devuelve `StorageError` si algún elemento no es válido para
    /// `rhex-core::Session`.
    pub fn validate(&self) -> Result<(), StorageError> {
        if self.variables.len() > MAX_USER_ITEMS {
            return Err(StorageError::format("demasiadas variables guardadas"));
        }
        if self.functions.len() > MAX_USER_ITEMS {
            return Err(StorageError::format("demasiadas funciones guardadas"));
        }
        let mut names = std::collections::BTreeSet::new();
        let mut session = Session::new();
        for variable in &self.variables {
            let lower = variable.name.to_ascii_lowercase();
            if !names.insert(lower) {
                return Err(StorageError::format(format!(
                    "nombre de usuario duplicado: {}",
                    variable.name
                )));
            }
            session
                .define_variable(&variable.name, variable.value)
                .map_err(|error| {
                    StorageError::format(format!("variable no válida {}: {error}", variable.name))
                })?;
        }
        for function in &self.functions {
            let lower = function.name.to_ascii_lowercase();
            if !names.insert(lower) {
                return Err(StorageError::format(format!(
                    "nombre de usuario duplicado: {}",
                    function.name
                )));
            }
            let parameters: Vec<&str> = function.parameters.iter().map(String::as_str).collect();
            session
                .define_function(&function.name, &parameters, &function.formula)
                .map_err(|error| {
                    StorageError::format(format!("función no válida {}: {error}", function.name))
                })?;
        }
        Ok(())
    }

    /// Serializa variables y funciones al formato propio `rhex-usuarios=1`.
    #[must_use]
    pub fn encode(&self) -> String {
        let mut output = String::new();
        output.push_str(USER_MAGIC);
        output.push('\n');
        output.push_str(&format!("variables.count={}\n", self.variables.len()));
        for (index, variable) in self.variables.iter().enumerate() {
            output.push_str(&format!(
                "variable.{index}.name={}\n",
                hex_encode(variable.name.as_bytes())
            ));
            output.push_str(&format!(
                "variable.{index}.value={:032x}\n",
                variable.value.to_bits()
            ));
            output.push_str(&format!(
                "variable.{index}.text={}\n",
                hex_encode(variable.value_text.as_bytes())
            ));
        }
        output.push_str(&format!("functions.count={}\n", self.functions.len()));
        for (index, function) in self.functions.iter().enumerate() {
            output.push_str(&format!(
                "function.{index}.name={}\n",
                hex_encode(function.name.as_bytes())
            ));
            output.push_str(&format!(
                "function.{index}.parameters={}\n",
                hex_encode(function.parameters.join(",").as_bytes())
            ));
            output.push_str(&format!(
                "function.{index}.formula={}\n",
                hex_encode(function.formula.as_bytes())
            ));
            output.push_str(&format!(
                "function.{index}.author={}\n",
                hex_encode(function.author.as_bytes())
            ));
            output.push_str(&format!(
                "function.{index}.description={}\n",
                hex_encode(function.description.as_bytes())
            ));
        }
        output
    }

    /// Interpreta el formato de usuario propio y lo valida con el núcleo.
    ///
    /// # Errors
    ///
    /// Devuelve `StorageError` si la cabecera, los recuentos, un campo, la
    /// validación con el núcleo o la memoria de un valor son inválidos.
    pub fn decode(text: &str) -> Result<Self, StorageError> {
        let mut lines = text.lines();
        let Some(first) = lines.next() else {
            return Err(StorageError::format("archivo de usuarios vacío"));
        };
        if first.trim_end_matches('\r') != USER_MAGIC {
            return Err(StorageError::format("cabecera de usuarios desconocida"));
        }
        let mut variables_count: Option<usize> = None;
        let mut functions_count: Option<usize> = None;
        let mut variable_fields: Vec<[Option<String>; 3]> = Vec::new();
        let mut function_fields: Vec<[Option<String>; 5]> = Vec::new();
        for (line_number, raw_line) in lines.enumerate() {
            let line = raw_line.trim_end_matches('\r');
            if line.is_empty() {
                continue;
            }
            let Some((key, value)) = line.split_once('=') else {
                return Err(StorageError::format(format!(
                    "línea {} sin '='",
                    line_number + 2
                )));
            };
            match key {
                "variables.count" => {
                    let count = parse_user_count(value)?;
                    variables_count = Some(count);
                    variable_fields = vec![[None, None, None]; count];
                }
                "functions.count" => {
                    let count = parse_user_count(value)?;
                    functions_count = Some(count);
                    function_fields = vec![[None, None, None, None, None]; count];
                }
                _ => {
                    if let Some((index, field)) = parse_indexed_key(key, "variable") {
                        let Some(slot) = variable_fields.get_mut(index) else {
                            return Err(StorageError::format("variable fuera de recuento"));
                        };
                        match field {
                            "name" => slot[0] = Some(decode_text(value)?),
                            "value" => {
                                let bits = u128::from_str_radix(value, 16).map_err(|_| {
                                    StorageError::format("valor de variable hexadecimal inválido")
                                })?;
                                let extended = Extended::from_bits(bits);
                                if !extended.is_finite() {
                                    return Err(StorageError::format(
                                        "valor de variable no finito",
                                    ));
                                }
                                slot[1] = Some(extended.to_bits().to_string());
                            }
                            "text" => slot[2] = Some(decode_text(value)?),
                            _ => {}
                        }
                    } else if let Some((index, field)) = parse_indexed_key(key, "function") {
                        let Some(slot) = function_fields.get_mut(index) else {
                            return Err(StorageError::format("función fuera de recuento"));
                        };
                        let target = match field {
                            "name" => Some(0),
                            "parameters" => Some(1),
                            "formula" => Some(2),
                            "author" => Some(3),
                            "description" => Some(4),
                            _ => None,
                        };
                        if let Some(target) = target {
                            slot[target] = Some(decode_text(value)?);
                        }
                    }
                }
            }
        }
        let variables_count =
            variables_count.ok_or_else(|| StorageError::format("falta variables.count"))?;
        let functions_count =
            functions_count.ok_or_else(|| StorageError::format("falta functions.count"))?;
        if variable_fields.len() != variables_count || function_fields.len() != functions_count {
            return Err(StorageError::format("recuento de usuarios incoherente"));
        }
        let mut data = Self {
            variables: Vec::with_capacity(variables_count),
            functions: Vec::with_capacity(functions_count),
        };
        for slot in variable_fields {
            let [name, value, text] = slot;
            let name = name.ok_or_else(|| StorageError::format("falta nombre de variable"))?;
            let value = value
                .ok_or_else(|| StorageError::format("falta valor de variable"))?
                .parse::<u128>()
                .map_err(|_| StorageError::format("bits de variable inválidos"))?;
            let value_text = text.ok_or_else(|| StorageError::format("falta texto de variable"))?;
            data.variables.push(UserVariable {
                name,
                value: Extended::from_bits(value),
                value_text,
            });
        }
        for slot in function_fields {
            let [name, parameters, formula, author, description] = slot;
            data.functions.push(UserFunction {
                name: name.ok_or_else(|| StorageError::format("falta nombre de función"))?,
                parameters: parameters
                    .ok_or_else(|| StorageError::format("faltan parámetros"))?
                    .split(',')
                    .filter(|parameter| !parameter.is_empty())
                    .map(str::to_owned)
                    .collect(),
                formula: formula.ok_or_else(|| StorageError::format("falta fórmula de función"))?,
                author: author.ok_or_else(|| StorageError::format("falta autor de función"))?,
                description: description
                    .ok_or_else(|| StorageError::format("falta descripción de función"))?,
            });
        }
        data.validate()?;
        Ok(data)
    }
}

fn parse_user_count(value: &str) -> Result<usize, StorageError> {
    let count = value
        .parse::<usize>()
        .map_err(|_| StorageError::format("recuento de usuarios inválido"))?;
    if count > MAX_USER_ITEMS {
        return Err(StorageError::format("demasiados usuarios guardados"));
    }
    Ok(count)
}

fn parse_indexed_key<'a>(key: &'a str, prefix: &str) -> Option<(usize, &'a str)> {
    let rest = key.strip_prefix(prefix)?.strip_prefix('.')?;
    let (index, field) = rest.split_once('.')?;
    Some((index.parse::<usize>().ok()?, field))
}

/// Carga una sesión de un archivo; `None` si todavía no existe.
///
/// # Errors
///
/// Devuelve el error de lectura o de formato del archivo.
pub fn load_from(path: &Path) -> Result<Option<PersistedSession>, StorageError> {
    match fs::read_to_string(path) {
        Ok(text) => PersistedSession::decode(&text).map(Some),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(StorageError::io("no se pudo leer", path, &error)),
    }
}

/// Aparta un archivo propio que no se pudo leer antes de que un guardado nuevo
/// pueda reemplazarlo.
///
/// Devuelve la ruta de la copia creada, o `None` si el archivo ya no existe.
/// Nunca sobrescribe una copia anterior: si `<nombre>.bak` existe usa
/// `<nombre>.bak1`, `<nombre>.bak2`, etc.
///
/// # Errors
///
/// Devuelve un error si no se puede mover el archivo o no quedan nombres de
/// copia disponibles.
pub fn backup_unreadable(path: &Path) -> Result<Option<PathBuf>, StorageError> {
    if !path.exists() {
        return Ok(None);
    }
    let mut backup = path.with_extension("bak");
    let mut suffix = 1u32;
    while backup.exists() {
        if suffix > 9_999 {
            return Err(StorageError::format(
                "demasiadas copias de seguridad del archivo ilegible",
            ));
        }
        backup = path.with_extension(format!("bak{suffix}"));
        suffix += 1;
    }
    fs::rename(path, &backup).map_err(|error| {
        StorageError::io("no se pudo apartar el archivo ilegible", path, &error)
    })?;
    Ok(Some(backup))
}

/// Guarda la sesión mediante un archivo temporal y un reemplazo atómico.
///
/// # Errors
///
/// Devuelve el error de creación de carpeta, escritura o reemplazo.
pub fn save_to(path: &Path, session: &PersistedSession) -> Result<(), StorageError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| StorageError::io("no se pudo crear", parent, &error))?;
    }
    let temporary = path.with_extension("tmp");
    fs::write(&temporary, session.encode())
        .map_err(|error| StorageError::io("no se pudo escribir", &temporary, &error))?;
    fs::rename(&temporary, path).map_err(|error| {
        let _ = fs::remove_file(&temporary);
        StorageError::io("no se pudo reemplazar", path, &error)
    })
}

/// Carga los usuarios de un archivo propio; `None` si todavía no existe.
///
/// # Errors
///
/// Devuelve el error de lectura, formato o validación del archivo.
pub fn load_user_data(path: &Path) -> Result<Option<UserData>, StorageError> {
    match fs::read_to_string(path) {
        Ok(text) => UserData::decode(&text).map(Some),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(StorageError::io("no se pudo leer", path, &error)),
    }
}

/// Guarda los usuarios de forma atómica mediante archivo temporal.
///
/// # Errors
///
/// Devuelve el error de creación de carpeta, escritura o reemplazo.
pub fn save_user_data(path: &Path, data: &UserData) -> Result<(), StorageError> {
    data.validate()?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| StorageError::io("no se pudo crear", parent, &error))?;
    }
    let temporary = path.with_extension("tmp");
    fs::write(&temporary, data.encode())
        .map_err(|error| StorageError::io("no se pudo escribir", &temporary, &error))?;
    fs::rename(&temporary, path).map_err(|error| {
        let _ = fs::remove_file(&temporary);
        StorageError::io("no se pudo reemplazar", path, &error)
    })
}

const DATA_DIRECTORY: &str = "rhex-app";
const PORTABLE_DATA_DIRECTORY: &str = "rhex-app-data";

/// Carpeta preferida de datos: `%APPDATA%\rhex-app`.
#[must_use]
pub fn preferred_data_directory() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|app_data| PathBuf::from(app_data).join(DATA_DIRECTORY))
}

fn local_data_directory() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|local| PathBuf::from(local).join(DATA_DIRECTORY))
}

fn portable_data_directory() -> Option<PathBuf> {
    std::env::current_exe()
        .ok()?
        .parent()
        .map(|parent| parent.join(PORTABLE_DATA_DIRECTORY))
}

fn directory_is_writable(directory: &Path) -> bool {
    if fs::create_dir_all(directory).is_err() {
        return false;
    }
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_nanos());
    let probe = directory.join(format!(
        ".rhex-escritura-{}-{stamp}.tmp",
        std::process::id()
    ));
    let created = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&probe)
        .is_ok();
    if created {
        let _ = fs::remove_file(&probe);
    }
    created
}

fn first_writable_directory(candidates: impl IntoIterator<Item = PathBuf>) -> Option<PathBuf> {
    candidates
        .into_iter()
        .find(|candidate| directory_is_writable(candidate))
}

/// Elige la carpeta donde se guardarán los datos propios.
///
/// Intenta `%APPDATA%\rhex-app`, después `%LOCALAPPDATA%\rhex-app` y, por
/// último, `rhex-app-data` junto al ejecutable. El respaldo permite ejecutar
/// la aplicación desde entornos confinados que solo permiten escribir dentro
/// del proyecto. Si ninguna es escribible devuelve la carpeta preferida para
/// que los errores de guardado sigan siendo visibles.
#[must_use]
pub fn resolve_data_directory() -> Option<PathBuf> {
    let preferred = preferred_data_directory();
    let mut candidates = Vec::new();
    if let Some(directory) = preferred.clone() {
        candidates.push(directory);
    }
    if let Some(directory) = local_data_directory() {
        candidates.push(directory);
    }
    if let Some(directory) = portable_data_directory() {
        candidates.push(directory);
    }
    first_writable_directory(candidates).or(preferred)
}

/// Ruta de usuarios dentro de una carpeta de datos ya resuelta.
#[must_use]
pub fn user_path_in(directory: &Path) -> PathBuf {
    directory.join("usuarios.txt")
}

/// Ruta de ajustes dentro de una carpeta de datos ya resuelta.
#[must_use]
pub fn settings_path_in(directory: &Path) -> PathBuf {
    directory.join("ajustes.txt")
}

/// Ruta de sesión dentro de una carpeta de datos ya resuelta.
#[must_use]
pub fn session_path_in(directory: &Path) -> PathBuf {
    directory.join("sesion.txt")
}

/// Ruta de los usuarios propia: `%APPDATA%\rhex-app\usuarios.txt`.
#[must_use]
pub fn user_default_path() -> Option<PathBuf> {
    preferred_data_directory().map(|directory| user_path_in(&directory))
}

/// Carga los ajustes propios; `None` si todavía no existen.
///
/// # Errors
///
/// Devuelve el error de lectura, formato o casillas inválidas.
pub fn load_settings(path: &Path) -> Result<Option<LocalSettings>, StorageError> {
    match fs::read_to_string(path) {
        Ok(text) => LocalSettings::decode(&text).map(Some),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(StorageError::io("no se pudo leer", path, &error)),
    }
}

/// Guarda los ajustes mediante archivo temporal y reemplazo.
///
/// # Errors
///
/// Devuelve el error de creación de carpeta, escritura o reemplazo.
pub fn save_settings(path: &Path, settings: &LocalSettings) -> Result<(), StorageError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| StorageError::io("no se pudo crear", parent, &error))?;
    }
    let temporary = path.with_extension("tmp");
    fs::write(&temporary, settings.encode())
        .map_err(|error| StorageError::io("no se pudo escribir", &temporary, &error))?;
    fs::rename(&temporary, path).map_err(|error| {
        let _ = fs::remove_file(&temporary);
        StorageError::io("no se pudo reemplazar", path, &error)
    })
}

/// Carga la columna de números de un archivo propio; `None` si no existe.
///
/// # Errors
///
/// Devuelve el error de lectura, formato o tamaño del archivo de columna.
pub fn load_column(path: &Path) -> Result<Option<PersistedColumn>, StorageError> {
    match fs::read_to_string(path) {
        Ok(text) => PersistedColumn::decode(&text).map(Some),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(StorageError::io("no se pudo leer", path, &error)),
    }
}

/// Guarda la columna mediante archivo temporal y reemplazo.
///
/// # Errors
///
/// Devuelve el error de creación de carpeta, escritura o reemplazo.
pub fn save_column(path: &Path, column: &PersistedColumn) -> Result<(), StorageError> {
    if column.rows.len() > MAX_COLUMN_ROWS {
        return Err(StorageError::format("columna demasiado grande"));
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| StorageError::io("no se pudo crear", parent, &error))?;
    }
    let temporary = path.with_extension("tmp");
    fs::write(&temporary, column.encode())
        .map_err(|error| StorageError::io("no se pudo escribir", &temporary, &error))?;
    fs::rename(&temporary, path).map_err(|error| {
        let _ = fs::remove_file(&temporary);
        StorageError::io("no se pudo reemplazar", path, &error)
    })
}

/// Ruta de la columna de números dentro de una carpeta de datos ya resuelta.
#[must_use]
pub fn column_path_in(directory: &Path) -> PathBuf {
    directory.join("columna.txt")
}

/// Ruta de los ajustes propios: `%APPDATA%\rhex-app\ajustes.txt`.
#[must_use]
pub fn settings_default_path() -> Option<PathBuf> {
    preferred_data_directory().map(|directory| settings_path_in(&directory))
}

/// Ruta de la sesión propia: `%APPDATA%\rhex-app\sesion.txt`.
#[must_use]
pub fn default_path() -> Option<PathBuf> {
    preferred_data_directory().map(|directory| session_path_in(&directory))
}

fn bit(value: bool) -> u8 {
    u8::from(value)
}

fn parse_bit(value: &str) -> Result<bool, StorageError> {
    match value {
        "0" => Ok(false),
        "1" => Ok(true),
        _ => Err(StorageError::format("valor booleano inválido")),
    }
}

const fn angle_code(angle: AngleUnit) -> &'static str {
    match angle {
        AngleUnit::Degrees => "deg",
        AngleUnit::Radians => "rad",
        AngleUnit::Gradians => "grad",
    }
}

fn parse_angle(value: &str) -> Result<AngleUnit, StorageError> {
    match value {
        "deg" => Ok(AngleUnit::Degrees),
        "rad" => Ok(AngleUnit::Radians),
        "grad" => Ok(AngleUnit::Gradians),
        _ => Err(StorageError::format("modo angular guardado inválido")),
    }
}

const fn base_code(base: OutputBase) -> &'static str {
    match base {
        OutputBase::Decimal => "dec",
        OutputBase::Binary => "bin",
        OutputBase::Octal => "oct",
        OutputBase::Hexadecimal => "hex",
    }
}

fn parse_base(value: &str) -> Result<OutputBase, StorageError> {
    match value {
        "dec" => Ok(OutputBase::Decimal),
        "bin" => Ok(OutputBase::Binary),
        "oct" => Ok(OutputBase::Octal),
        "hex" => Ok(OutputBase::Hexadecimal),
        _ => Err(StorageError::format("base guardada inválida")),
    }
}

fn digits_code(digits: DigitFormat) -> i16 {
    match digits {
        DigitFormat::Auto => -1,
        DigitFormat::Fixed(count) => i16::from(count),
    }
}

fn parse_digits(value: &str) -> Result<DigitFormat, StorageError> {
    let count = value
        .parse::<i16>()
        .map_err(|_| StorageError::format("formato de decimales inválido"))?;
    match count {
        -1 => Ok(DigitFormat::Auto),
        0..=6 => u8::try_from(count)
            .map(DigitFormat::Fixed)
            .map_err(|_| StorageError::format("cantidad de decimales guardada inválida")),
        _ => Err(StorageError::format(
            "cantidad de decimales guardada inválida",
        )),
    }
}

fn parse_calculator_key(key: &str) -> Option<(usize, &str)> {
    let rest = key.strip_prefix("calc.")?;
    let (index, field) = rest.split_once('.')?;
    let index = index.parse::<usize>().ok()?;
    Some((index, field))
}

fn parse_history_key(key: &str) -> Option<(usize, &str)> {
    let rest = key.strip_prefix("history.")?;
    let (index, field) = rest.split_once('.')?;
    let index = index.parse::<usize>().ok()?;
    Some((index, field))
}

fn hex_encode(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        output.push(char::from(DIGITS[usize::from(byte >> 4)]));
        output.push(char::from(DIGITS[usize::from(byte & 0x0f)]));
    }
    output
}

fn decode_text(value: &str) -> Result<String, StorageError> {
    if value.len() % 2 != 0 {
        return Err(StorageError::format("texto hexadecimal de longitud impar"));
    }
    let bytes = value
        .as_bytes()
        .chunks_exact(2)
        .map(|pair| {
            let high = hex_digit(pair[0])?;
            let low = hex_digit(pair[1])?;
            Ok(high * 16 + low)
        })
        .collect::<Result<Vec<u8>, StorageError>>()?;
    String::from_utf8(bytes).map_err(|_| StorageError::format("texto guardado no es UTF-8"))
}

fn hex_digit(byte: u8) -> Result<u8, StorageError> {
    match byte {
        b'0'..=b'9' => Ok(byte - b'0'),
        b'a'..=b'f' => Ok(byte - b'a' + 10),
        b'A'..=b'F' => Ok(byte - b'A' + 10),
        _ => Err(StorageError::format("dígito hexadecimal inválido")),
    }
}

#[cfg(test)]
mod tests {
    use super::{
        angle_code, base_code, decode_text, default_path, first_writable_directory, hex_encode,
        Appearance, Language, LocalSettings, PersistedCalculator, PersistedSession,
        RememberOptions, StorageError, UserData, UserFunction, UserVariable,
    };
    use rhex_core::{AngleUnit, DigitFormat, Extended, OutputBase};

    #[test]
    fn round_trip_del_formato() {
        let mut session = PersistedSession {
            active: 2,
            memory_bits: 0x4000_adf8_5458_a2bb_4a9b,
            ..PersistedSession::default()
        };
        session.calculators[1] = PersistedCalculator {
            expression: "Root(2)^2-2".to_owned(),
            angle: AngleUnit::Radians,
            base: OutputBase::Hexadecimal,
            digits: DigitFormat::Auto,
            group_digits: true,
        };
        session.history.push(("2+3*4".to_owned(), "14".to_owned()));
        let encoded = session.encode();
        assert!(encoded.starts_with("rhex-sesion=1\n"));
        assert_eq!(PersistedSession::decode(&encoded).unwrap(), session);
    }

    #[test]
    fn rechaza_cabecera_y_valores_invalidos() {
        assert!(PersistedSession::decode("").is_err());
        assert!(PersistedSession::decode("otra=1\n").is_err());
        assert!(PersistedSession::decode("rhex-sesion=1\nactive=3\n").is_err());
        assert!(PersistedSession::decode("rhex-sesion=1\nmemory=7fff8000000000000000\n").is_err());
        assert!(PersistedSession::decode("rhex-sesion=1\nhistory.count=1\n").is_err());
    }

    #[test]
    fn hex_y_tablas() {
        assert_eq!(hex_encode("á\n".as_bytes()), "c3a10a");
        assert_eq!(decode_text("c3a10a").unwrap(), "á\n");
        assert!(decode_text("0").is_err());
        assert!(decode_text("zz").is_err());
        for angle in [AngleUnit::Degrees, AngleUnit::Radians, AngleUnit::Gradians] {
            assert_eq!(super::parse_angle(angle_code(angle)).unwrap(), angle);
        }
        for base in [
            OutputBase::Decimal,
            OutputBase::Binary,
            OutputBase::Octal,
            OutputBase::Hexadecimal,
        ] {
            assert_eq!(super::parse_base(base_code(base)).unwrap(), base);
        }
    }

    #[test]
    fn ruta_propia_fuera_de_hexelon() {
        if let Some(path) = default_path() {
            let text = path.to_string_lossy().to_ascii_lowercase();
            assert!(text.contains("rhex-app"));
            assert!(!text.contains("hexelon"));
        }
        let _ = StorageError::format("detalle");
        let _ = RememberOptions::default();
    }

    #[test]
    fn el_respaldo_de_carpeta_salta_un_destino_no_escribible() {
        let base = std::env::temp_dir().join(format!("rhex-datos-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        let obstructed = base.join("ocupada-por-un-archivo");
        std::fs::write(&obstructed, "no es una carpeta").unwrap();
        let usable = base.join("utilizable");

        let selected = first_writable_directory(vec![obstructed.clone(), usable.clone()]);
        assert_eq!(selected, Some(usable.clone()));
        assert!(usable.is_dir());
        assert!(
            std::fs::read_dir(&usable).unwrap().next().is_none(),
            "la prueba de escritura no deja archivos temporales"
        );
        assert_eq!(first_writable_directory(vec![obstructed]), None);

        std::fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn usuarios_ida_y_vuelta_y_validacion() {
        let data = UserData {
            variables: vec![UserVariable {
                name: "zz_var_prueba".to_owned(),
                value: Extended::from_decimal("2.5").unwrap(),
                value_text: "2.5".to_owned(),
            }],
            functions: vec![UserFunction {
                name: "ZzTest123".to_owned(),
                parameters: vec!["x".to_owned()],
                formula: "x+1".to_owned(),
                author: "unknown".to_owned(),
                description: "Prueba".to_owned(),
            }],
        };
        data.validate().unwrap();
        let encoded = data.encode();
        assert!(encoded.starts_with("rhex-usuarios=1\n"));
        assert_eq!(UserData::decode(&encoded).unwrap(), data);

        let mut duplicate = data.clone();
        duplicate.functions.push(data.functions[0].clone());
        assert!(duplicate.validate().is_err());
        assert!(UserData::decode(
            "rhex-usuarios=1\nvariables.count=0\nfunctions.count=0\nfunction.0.name=ff\n",
        )
        .is_err());

        let mut invalid = data;
        invalid.functions[0].formula = "x+".to_owned();
        assert!(invalid.validate().is_err());
        let mut collision = invalid.clone();
        collision.functions[0].formula = "x".to_owned();
        collision.functions[0].name = "Sin".to_owned();
        assert!(collision.validate().is_err());
        collision.functions[0].name = "Abs".to_owned();
        assert!(collision.validate().is_err());
        let variable_collision = UserData {
            functions: Vec::new(),
            variables: vec![UserVariable {
                name: "Pi".to_owned(),
                value: Extended::ONE,
                value_text: "1".to_owned(),
            }],
        };
        assert!(variable_collision.validate().is_err());
    }

    #[test]
    fn ajustes_por_omision_y_ida_y_vuelta() {
        let defaults = RememberOptions::default();
        assert!(!defaults.angle);
        assert!(!defaults.numeral_system);
        assert!(!defaults.expression);
        assert!(!defaults.memory);
        let settings = LocalSettings {
            language: Language::Spanish,
            appearance: Appearance::Dark,
            remember: RememberOptions {
                angle: true,
                numeral_system: false,
                expression: true,
                memory: false,
            },
            always_on_top: true,
            group_separator: '·',
            auto_start: true,
            show_hints: false,
            snap_to_borders: false,
            tray_active: false,
            minimize_to_tray: false,
        };
        let encoded = settings.encode();
        assert!(encoded.starts_with("rhex-ajustes=1\n"));
        assert!(encoded.contains("appearance=dark\n"));
        assert!(encoded.contains("always_on_top=1\n"));
        assert!(encoded.contains("group_separator=183\n"));
        assert!(encoded.contains("auto_start=1\n"));
        assert!(encoded.contains("show_hints=0\n"));
        assert!(encoded.contains("snap_to_borders=0\n"));
        assert!(encoded.contains("tray_active=0\n"));
        assert!(encoded.contains("minimize_to_tray=0\n"));
        assert_eq!(LocalSettings::decode(&encoded).unwrap(), settings);
        let previous = LocalSettings::decode(
            "rhex-ajustes=1\nremember_angle=0\nremember_numeral=0\nremember_expression=0\nremember_memory=0\n",
        )
        .unwrap();
        assert!(!previous.always_on_top);
        assert_eq!(previous.appearance, Appearance::Light);
        assert_eq!(previous.group_separator, '`');
        assert!(!previous.auto_start);
        assert!(previous.show_hints);
        assert!(previous.snap_to_borders);
        assert!(previous.tray_active);
        assert!(previous.minimize_to_tray);
        assert!(LocalSettings::decode(
            "rhex-ajustes=1\nremember_angle=0\nremember_numeral=0\nremember_expression=0\nremember_memory=0\ngroup_separator=65\n",
        )
        .is_err());
        assert!(LocalSettings::decode(
            "rhex-ajustes=1\nremember_angle=0\nremember_numeral=0\nremember_expression=0\nremember_memory=0\nappearance=sepia\n",
        )
        .is_err());
        assert!(LocalSettings::decode("rhex-ajustes=1\nremember_angle=1\n").is_err());
        assert!(LocalSettings::decode(
            "rhex-ajustes=1\nremember_angle=0\nremember_numeral=0\nremember_expression=0\nremember_memory=2\n",
        )
        .is_err());
        assert!(LocalSettings::decode(
            "rhex-ajustes=1\nremember_angle=0\nremember_angle=1\nremember_numeral=0\nremember_expression=0\nremember_memory=0\n",
        )
        .is_err());
    }
}
