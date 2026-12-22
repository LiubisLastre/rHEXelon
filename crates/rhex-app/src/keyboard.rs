//! Los cinco conjuntos de teclado de la botonera izquierda.
//!
//! Los conjuntos 1–3 se obtuvieron del oráculo aislado colocando cada
//! `ButtonDef` como `ButtonDef1` en su perfil desechable y leyendo la botonera
//! resultante. Los conjuntos 4 y 5 tienen las 24 posiciones `?0` y el original
//! los muestra vacíos; la tecla C queda fija fuera de esas 24 posiciones.

#![allow(missing_docs)]

use crate::app::Message;
use std::fmt::Write as _;

/// Acción configurable de una de las 24 posiciones de la botonera izquierda.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeySlot {
    Add,
    Subtract,
    Multiply,
    Divide,
    LeftParen,
    RightParen,
    Power,
    Sqrt,
    Pi,
    Euler,
    Factorial,
    Percent,
    Sin,
    Cos,
    Tan,
    ASin,
    ACos,
    ATan,
    SinH,
    CosH,
    TanH,
    Ln,
    Log2,
    Log10,
    LogN,
    Exp,
    Int,
    Abs,
    Sign,
    AverageA,
    Bin,
    Oct,
    Hex,
    Div,
    Mod,
    BitAnd,
    BitOr,
    BitNot,
    BitXor,
    BitLeft,
    BitRight,
    Equal,
    NotEqual,
    Less,
    Greater,
    LessEqual,
    GreaterEqual,
    And,
    Or,
    Not,
    Combinations,
    CombinationsA,
    Permutations,
    PermutationsA,
    Variations,
    VariationsA,
}

impl KeySlot {
    /// Texto visible en la tecla; los nombres largos usan el mismo recorte que
    /// se observó en la captura del original.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Add => "+",
            Self::Subtract => "−",
            Self::Multiply => "*",
            Self::Divide => "/",
            Self::LeftParen => "(",
            Self::RightParen => ")",
            Self::Power => "N^x",
            Self::Sqrt => "√x",
            Self::Pi => "Pi",
            Self::Euler => "Euler",
            Self::Factorial => "!",
            Self::Percent => "%",
            Self::Sin => "Sin",
            Self::Cos => "Cos",
            Self::Tan => "Tan",
            Self::ASin => "ASin",
            Self::ACos => "ACos",
            Self::ATan => "ATan",
            Self::SinH => "SinH",
            Self::CosH => "CosH",
            Self::TanH => "TanH",
            Self::Ln => "Ln",
            Self::Log2 => "Log2",
            Self::Log10 => "Log10",
            Self::LogN => "LogN",
            Self::Exp => "Exp",
            Self::Int => "Int",
            Self::Abs => "Abs",
            Self::Sign => "Sign",
            Self::AverageA => "AverageA",
            Self::Bin => "Bin",
            Self::Oct => "Oct",
            Self::Hex => "Hex",
            Self::Div => "Div",
            Self::Mod => "Mod",
            Self::BitAnd => "BitAnd",
            Self::BitOr => "BitOr",
            Self::BitNot => "BitNot",
            Self::BitXor => "BitXor",
            Self::BitLeft => "BitLeft",
            Self::BitRight => "BitRight",
            Self::Equal => "==",
            Self::NotEqual => "<>",
            Self::Less => "<",
            Self::Greater => ">",
            Self::LessEqual => "<=",
            Self::GreaterEqual => ">=",
            Self::And => "And",
            Self::Or => "Or",
            Self::Not => "Not",
            Self::Combinations | Self::CombinationsA => "Combi...",
            Self::Permutations | Self::PermutationsA => "Permut...",
            Self::Variations => "Variations",
            Self::VariationsA => "Variati...",
        }
    }

    /// Texto que inserta la tecla en la expresión.
    #[must_use]
    pub const fn insertion(self) -> &'static str {
        match self {
            Self::Add => "+",
            Self::Subtract => "-",
            Self::Multiply => "*",
            Self::Divide => "/",
            Self::LeftParen => "(",
            Self::RightParen => ")",
            Self::Power => "^",
            Self::Sqrt => "Root(",
            Self::Pi => "Pi",
            Self::Euler => "Euler",
            Self::Factorial => "!",
            Self::Percent => "%",
            Self::Sin => "Sin(",
            Self::Cos => "Cos(",
            Self::Tan => "Tan(",
            Self::ASin => "ASin(",
            Self::ACos => "ACos(",
            Self::ATan => "ATan(",
            Self::SinH => "SinH(",
            Self::CosH => "CosH(",
            Self::TanH => "TanH(",
            Self::Ln => "Ln(",
            Self::Log2 => "Log2(",
            Self::Log10 => "Log10(",
            Self::LogN => "LogN(",
            Self::Exp => "Exp(",
            Self::Int => "Int(",
            Self::Abs => "Abs(",
            Self::Sign => "Sign(",
            Self::AverageA => "AverageA(",
            Self::Bin => "Bin(",
            Self::Oct => "Oct(",
            Self::Hex => "Hex(",
            Self::Div => "Div(",
            Self::Mod => "Mod(",
            Self::BitAnd => "BitAnd(",
            Self::BitOr => "BitOr(",
            Self::BitNot => "BitNot(",
            Self::BitXor => "BitXor(",
            Self::BitLeft => "BitLeft(",
            Self::BitRight => "BitRight(",
            Self::Equal => "==",
            Self::NotEqual => "<>",
            Self::Less => "<",
            Self::Greater => ">",
            Self::LessEqual => "<=",
            Self::GreaterEqual => ">=",
            Self::And => "And(",
            Self::Or => "Or(",
            Self::Not => "Not(",
            Self::Combinations => "Combinations(",
            Self::CombinationsA => "CombinationsA(",
            Self::Permutations => "Permutations(",
            Self::PermutationsA => "PermutationsA(",
            Self::Variations => "Variations(",
            Self::VariationsA => "VariationsA(",
        }
    }

    /// Nombre completo para el inventario de configuración.
    #[must_use]
    pub const fn inventory_label(self) -> &'static str {
        match self {
            Self::Combinations => "Combinations",
            Self::CombinationsA => "CombinationsA",
            Self::Permutations => "Permutations",
            Self::PermutationsA => "PermutationsA",
            Self::Variations => "Variations",
            Self::VariationsA => "VariationsA",
            other => other.label(),
        }
    }

    /// Código estable del formato propio `rhex-teclados=1`.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Add => "Add",
            Self::Subtract => "Subtract",
            Self::Multiply => "Multiply",
            Self::Divide => "Divide",
            Self::LeftParen => "LeftParen",
            Self::RightParen => "RightParen",
            Self::Power => "Power",
            Self::Sqrt => "Sqrt",
            Self::Pi => "Pi",
            Self::Euler => "Euler",
            Self::Factorial => "Factorial",
            Self::Percent => "Percent",
            Self::Sin => "Sin",
            Self::Cos => "Cos",
            Self::Tan => "Tan",
            Self::ASin => "ASin",
            Self::ACos => "ACos",
            Self::ATan => "ATan",
            Self::SinH => "SinH",
            Self::CosH => "CosH",
            Self::TanH => "TanH",
            Self::Ln => "Ln",
            Self::Log2 => "Log2",
            Self::Log10 => "Log10",
            Self::LogN => "LogN",
            Self::Exp => "Exp",
            Self::Int => "Int",
            Self::Abs => "Abs",
            Self::Sign => "Sign",
            Self::AverageA => "AverageA",
            Self::Bin => "Bin",
            Self::Oct => "Oct",
            Self::Hex => "Hex",
            Self::Div => "Div",
            Self::Mod => "Mod",
            Self::BitAnd => "BitAnd",
            Self::BitOr => "BitOr",
            Self::BitNot => "BitNot",
            Self::BitXor => "BitXor",
            Self::BitLeft => "BitLeft",
            Self::BitRight => "BitRight",
            Self::Equal => "Equal",
            Self::NotEqual => "NotEqual",
            Self::Less => "Less",
            Self::Greater => "Greater",
            Self::LessEqual => "LessEqual",
            Self::GreaterEqual => "GreaterEqual",
            Self::And => "And",
            Self::Or => "Or",
            Self::Not => "Not",
            Self::Combinations => "Combinations",
            Self::CombinationsA => "CombinationsA",
            Self::Permutations => "Permutations",
            Self::PermutationsA => "PermutationsA",
            Self::Variations => "Variations",
            Self::VariationsA => "VariationsA",
        }
    }
}

/// Todas las acciones asignables, en el orden del inventario de configuración.
pub const ALL_KEY_SLOTS: &[KeySlot] = &[
    KeySlot::Add,
    KeySlot::Subtract,
    KeySlot::Multiply,
    KeySlot::Divide,
    KeySlot::LeftParen,
    KeySlot::RightParen,
    KeySlot::Power,
    KeySlot::Sqrt,
    KeySlot::Pi,
    KeySlot::Euler,
    KeySlot::Factorial,
    KeySlot::Percent,
    KeySlot::Sin,
    KeySlot::Cos,
    KeySlot::Tan,
    KeySlot::ASin,
    KeySlot::ACos,
    KeySlot::ATan,
    KeySlot::SinH,
    KeySlot::CosH,
    KeySlot::TanH,
    KeySlot::Ln,
    KeySlot::Log2,
    KeySlot::Log10,
    KeySlot::LogN,
    KeySlot::Exp,
    KeySlot::Int,
    KeySlot::Abs,
    KeySlot::Sign,
    KeySlot::AverageA,
    KeySlot::Bin,
    KeySlot::Oct,
    KeySlot::Hex,
    KeySlot::Div,
    KeySlot::Mod,
    KeySlot::BitAnd,
    KeySlot::BitOr,
    KeySlot::BitNot,
    KeySlot::BitXor,
    KeySlot::BitLeft,
    KeySlot::BitRight,
    KeySlot::Equal,
    KeySlot::NotEqual,
    KeySlot::Less,
    KeySlot::Greater,
    KeySlot::LessEqual,
    KeySlot::GreaterEqual,
    KeySlot::And,
    KeySlot::Or,
    KeySlot::Not,
    KeySlot::Combinations,
    KeySlot::CombinationsA,
    KeySlot::Permutations,
    KeySlot::PermutationsA,
    KeySlot::Variations,
    KeySlot::VariationsA,
];

/// Busca una acción por su código estable.
#[must_use]
pub fn key_slot_from_code(code: &str) -> Option<KeySlot> {
    ALL_KEY_SLOTS
        .iter()
        .copied()
        .find(|slot| slot.code() == code)
}

/// Uno de los cinco conjuntos de teclado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyboardSet {
    /// Número visible 1–5.
    pub number: u8,
    /// 24 posiciones en orden de filas, omitiendo la tecla C fija.
    pub slots: [Option<KeySlot>; 24],
}

/// Configuración completa: los cinco conjuntos y el conjunto activo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyboardConfig {
    /// Conjuntos personalizados o por omisión.
    pub sets: [KeyboardSet; 5],
    /// Índice 0–4 del conjunto activo en la botonera principal.
    pub active: usize,
}

impl Default for KeyboardConfig {
    fn default() -> Self {
        Self {
            sets: default_keyboards(),
            active: 0,
        }
    }
}

const SET_1: [Option<KeySlot>; 24] = [
    Some(KeySlot::Add),
    Some(KeySlot::Subtract),
    Some(KeySlot::Multiply),
    Some(KeySlot::Divide),
    Some(KeySlot::Sin),
    Some(KeySlot::Cos),
    Some(KeySlot::Tan),
    Some(KeySlot::LeftParen),
    Some(KeySlot::RightParen),
    Some(KeySlot::ASin),
    Some(KeySlot::ACos),
    Some(KeySlot::ATan),
    Some(KeySlot::Power),
    Some(KeySlot::Sqrt),
    Some(KeySlot::Pi),
    Some(KeySlot::Exp),
    Some(KeySlot::LogN),
    Some(KeySlot::Factorial),
    Some(KeySlot::Percent),
    Some(KeySlot::Bin),
    Some(KeySlot::Oct),
    Some(KeySlot::Hex),
    Some(KeySlot::Div),
    Some(KeySlot::Mod),
];

const SET_2: [Option<KeySlot>; 24] = [
    Some(KeySlot::BitAnd),
    Some(KeySlot::BitOr),
    Some(KeySlot::BitNot),
    Some(KeySlot::BitXor),
    Some(KeySlot::Sin),
    Some(KeySlot::Cos),
    Some(KeySlot::Tan),
    Some(KeySlot::BitLeft),
    Some(KeySlot::BitRight),
    Some(KeySlot::ASin),
    Some(KeySlot::ACos),
    Some(KeySlot::ATan),
    Some(KeySlot::Equal),
    Some(KeySlot::NotEqual),
    Some(KeySlot::SinH),
    Some(KeySlot::CosH),
    Some(KeySlot::TanH),
    Some(KeySlot::Less),
    Some(KeySlot::Greater),
    Some(KeySlot::And),
    Some(KeySlot::Or),
    Some(KeySlot::Not),
    Some(KeySlot::LessEqual),
    Some(KeySlot::GreaterEqual),
];

const SET_3: [Option<KeySlot>; 24] = [
    Some(KeySlot::Ln),
    Some(KeySlot::Log2),
    Some(KeySlot::Log10),
    Some(KeySlot::LogN),
    Some(KeySlot::Int),
    Some(KeySlot::Abs),
    Some(KeySlot::Mod),
    Some(KeySlot::Div),
    Some(KeySlot::Exp),
    Some(KeySlot::Sign),
    Some(KeySlot::AverageA),
    Some(KeySlot::Power),
    Some(KeySlot::Sqrt),
    Some(KeySlot::Bin),
    Some(KeySlot::Combinations),
    Some(KeySlot::Permutations),
    Some(KeySlot::Variations),
    Some(KeySlot::Pi),
    Some(KeySlot::Oct),
    Some(KeySlot::CombinationsA),
    Some(KeySlot::PermutationsA),
    Some(KeySlot::VariationsA),
    Some(KeySlot::Euler),
    Some(KeySlot::Hex),
];

const EMPTY: [Option<KeySlot>; 24] = [None; 24];

const SETS: [KeyboardSet; 5] = [
    KeyboardSet {
        number: 1,
        slots: SET_1,
    },
    KeyboardSet {
        number: 2,
        slots: SET_2,
    },
    KeyboardSet {
        number: 3,
        slots: SET_3,
    },
    KeyboardSet {
        number: 4,
        slots: EMPTY,
    },
    KeyboardSet {
        number: 5,
        slots: EMPTY,
    },
];

/// Devuelve el conjunto indicado por índice 0–4; fuera de rango, el conjunto 1.
#[must_use]
pub fn keyboard_set(index: usize) -> KeyboardSet {
    SETS.get(index).copied().unwrap_or(SETS[0])
}

/// Los cinco conjuntos por omisión (sin personalización).
#[must_use]
pub fn default_keyboards() -> [KeyboardSet; 5] {
    SETS
}

const KEYBOARDS_MAGIC: &str = "rhex-teclados=2";
const KEYBOARDS_MAGIC_V1: &str = "rhex-teclados=1";

/// Serializa los cinco conjuntos personalizados al formato propio.
///
/// Escribe el formato vigente `rhex-teclados=2` con el conjunto activo en 1.
#[must_use]
pub fn encode_keyboards(sets: &[KeyboardSet; 5]) -> String {
    encode_keyboards_with_active(sets, 0)
}

/// Serializa los conjuntos y el conjunto activo al formato propio vigente.
#[must_use]
pub fn encode_keyboards_with_active(sets: &[KeyboardSet; 5], active: usize) -> String {
    let mut output = String::from(KEYBOARDS_MAGIC);
    output.push('\n');
    let _ = writeln!(output, "active={}", active.min(4));
    for set in sets {
        for (index, slot) in set.slots.iter().enumerate() {
            let _ = writeln!(
                output,
                "set.{}.slot.{index}={}",
                set.number,
                slot.map_or("-", KeySlot::code)
            );
        }
    }
    output
}

/// Interpreta el formato propio de teclados; exige las 120 posiciones.
///
/// # Errors
///
/// Devuelve un mensaje en español si la cabecera, una clave, un código o la
/// cobertura de las posiciones son inválidos.
pub fn decode_keyboards(text: &str) -> Result<[KeyboardSet; 5], String> {
    decode_keyboards_with_active(text).map(|config| config.sets)
}

/// Interpreta los conjuntos y el conjunto activo.
///
/// Acepta el formato vigente `rhex-teclados=2` y, para no perder archivos
/// existentes, el formato anterior `rhex-teclados=1` con activo = 0.
///
/// # Errors
///
/// Devuelve un mensaje en español si la cabecera, el activo, una clave, un
/// código o la cobertura de las posiciones son inválidos.
pub fn decode_keyboards_with_active(text: &str) -> Result<KeyboardConfig, String> {
    let mut lines = text.lines();
    let Some(first) = lines.next() else {
        return Err("archivo de teclados vacío".to_owned());
    };
    let header = first.trim_end_matches('\r');
    let has_active = match header {
        KEYBOARDS_MAGIC => true,
        KEYBOARDS_MAGIC_V1 => false,
        _ => {
            return Err("cabecera de teclados desconocida".to_owned());
        }
    };
    let mut config = KeyboardConfig::default();
    let mut seen = [[false; 24]; 5];
    let mut active: Option<usize> = None;
    for raw_line in lines {
        let line = raw_line.trim_end_matches('\r');
        if line.is_empty() {
            continue;
        }
        let (key, value) = line
            .split_once('=')
            .ok_or_else(|| "línea de teclados sin '='".to_owned())?;
        if has_active && key == "active" {
            if active.is_some() {
                return Err("conjunto activo repetido".to_owned());
            }
            let index = value
                .parse::<usize>()
                .map_err(|_| "conjunto activo inválido".to_owned())?;
            if index >= 5 {
                return Err("conjunto activo fuera de rango".to_owned());
            }
            active = Some(index);
            continue;
        }
        let rest = key
            .strip_prefix("set.")
            .ok_or_else(|| "clave de teclado desconocida".to_owned())?;
        let (set_text, rest) = rest
            .split_once('.')
            .ok_or_else(|| "clave de tecla inválida".to_owned())?;
        let (field, slot_text) = rest
            .split_once('.')
            .ok_or_else(|| "clave de posición inválida".to_owned())?;
        if field != "slot" {
            return Err("campo de teclado desconocido".to_owned());
        }
        let set_number = set_text
            .parse::<usize>()
            .map_err(|_| "número de conjunto inválido".to_owned())?;
        let slot_number = slot_text
            .parse::<usize>()
            .map_err(|_| "número de posición inválido".to_owned())?;
        if !(1..=5).contains(&set_number) || slot_number >= 24 {
            return Err("conjunto o posición fuera de rango".to_owned());
        }
        if seen[set_number - 1][slot_number] {
            return Err("posición de teclado repetida".to_owned());
        }
        let slot = if value == "-" {
            None
        } else {
            Some(
                key_slot_from_code(value)
                    .ok_or_else(|| "código de tecla desconocido".to_owned())?,
            )
        };
        config.sets[set_number - 1].slots[slot_number] = slot;
        seen[set_number - 1][slot_number] = true;
    }
    if seen.iter().flatten().any(|present| !present) {
        return Err("faltan posiciones en el archivo de teclados".to_owned());
    }
    if has_active {
        config.active = active.ok_or_else(|| "falta el conjunto activo".to_owned())?;
    }
    Ok(config)
}

/// Carga los teclados propios; `None` si el archivo no existe.
///
/// # Errors
///
/// Devuelve el error de lectura o de formato.
pub fn load_keyboards(path: &std::path::Path) -> Result<Option<[KeyboardSet; 5]>, String> {
    load_keyboards_with_active(path).map(|config| config.map(|config| config.sets))
}

/// Carga los conjuntos y el conjunto activo; `None` si el archivo no existe.
///
/// # Errors
///
/// Devuelve el error de lectura o de formato.
pub fn load_keyboards_with_active(
    path: &std::path::Path,
) -> Result<Option<KeyboardConfig>, String> {
    match std::fs::read_to_string(path) {
        Ok(text) => decode_keyboards_with_active(&text).map(Some),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!("no se pudo leer {}: {error}", path.display())),
    }
}

/// Guarda los teclados de forma atómica.
///
/// # Errors
///
/// Devuelve el error de creación de carpeta, escritura o reemplazo.
pub fn save_keyboards(path: &std::path::Path, sets: &[KeyboardSet; 5]) -> Result<(), String> {
    save_keyboards_with_active(path, sets, 0)
}

/// Guarda los conjuntos y el conjunto activo de forma atómica.
///
/// # Errors
///
/// Devuelve el error de creación de carpeta, escritura o reemplazo.
pub fn save_keyboards_with_active(
    path: &std::path::Path,
    sets: &[KeyboardSet; 5],
    active: usize,
) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("no se pudo crear {}: {error}", parent.display()))?;
    }
    let temporary = path.with_extension("tmp");
    std::fs::write(&temporary, encode_keyboards_with_active(sets, active))
        .map_err(|error| format!("no se pudo escribir {}: {error}", temporary.display()))?;
    std::fs::rename(&temporary, path).map_err(|error| {
        let _ = std::fs::remove_file(&temporary);
        format!("no se pudo reemplazar {}: {error}", path.display())
    })
}

/// Ruta de los teclados dentro de una carpeta de datos ya resuelta.
#[must_use]
pub fn keyboards_path_in(directory: &std::path::Path) -> std::path::PathBuf {
    directory.join("teclados.txt")
}

/// Ruta propia preferida de los teclados: `%APPDATA%\rhex-app\teclados.txt`.
#[must_use]
pub fn keyboards_default_path() -> Option<std::path::PathBuf> {
    crate::storage::preferred_data_directory().map(|directory| keyboards_path_in(&directory))
}

/// Convierte el mensaje de una tecla configurable. `None` representa un hueco
/// vacío de los conjuntos 4 y 5 y no produce acción.
#[must_use]
pub const fn key_message(key: KeySlot) -> Message {
    Message::Insert(key.insertion())
}

#[cfg(test)]
mod tests {
    use super::{
        decode_keyboards, decode_keyboards_with_active, default_keyboards, encode_keyboards,
        encode_keyboards_with_active, key_slot_from_code, keyboard_set, KeySlot, KeyboardConfig,
        ALL_KEY_SLOTS,
    };

    #[test]
    fn conjuntos_observados_en_el_oraculo() {
        let set2 = keyboard_set(1);
        assert_eq!(set2.number, 2);
        assert_eq!(set2.slots[0], Some(KeySlot::BitAnd));
        assert_eq!(set2.slots[3], Some(KeySlot::BitXor));
        assert_eq!(set2.slots[4], Some(KeySlot::Sin));
        assert_eq!(set2.slots[7], Some(KeySlot::BitLeft));
        assert_eq!(set2.slots[12], Some(KeySlot::Equal));
        assert_eq!(set2.slots[19], Some(KeySlot::And));
        assert_eq!(set2.slots[23], Some(KeySlot::GreaterEqual));

        let set3 = keyboard_set(2);
        assert_eq!(set3.slots[0], Some(KeySlot::Ln));
        assert_eq!(set3.slots[5], Some(KeySlot::Abs));
        assert_eq!(set3.slots[10], Some(KeySlot::AverageA));
        assert_eq!(set3.slots[14], Some(KeySlot::Combinations));
        assert_eq!(set3.slots[19], Some(KeySlot::CombinationsA));
        assert_eq!(set3.slots[22], Some(KeySlot::Euler));
        assert_eq!(set3.slots[23], Some(KeySlot::Hex));
    }

    #[test]
    fn huecos_vacios_y_acciones_de_texto() {
        assert!(keyboard_set(3).slots.iter().all(Option::is_none));
        assert!(keyboard_set(4).slots.iter().all(Option::is_none));
        assert_eq!(keyboard_set(99).number, 1);
        assert_eq!(KeySlot::BitAnd.insertion(), "BitAnd(");
        assert_eq!(KeySlot::Power.insertion(), "^");
        assert_eq!(KeySlot::NotEqual.label(), "<>");
        assert_eq!(KeySlot::CombinationsA.label(), "Combi...");
    }

    #[test]
    fn inventario_codigos_y_personalizacion_ida_y_vuelta() {
        assert_eq!(ALL_KEY_SLOTS.len(), 56);
        for slot in ALL_KEY_SLOTS {
            assert_eq!(key_slot_from_code(slot.code()), Some(*slot));
        }
        assert!(ALL_KEY_SLOTS
            .iter()
            .all(|slot| slot.inventory_label().len() >= slot.label().trim_end_matches('.').len()));

        let mut sets = default_keyboards();
        sets[0].slots[15] = Some(KeySlot::Abs);
        sets[0].slots[16] = Some(KeySlot::ACos);
        sets[3].slots[0] = Some(KeySlot::Euler);
        sets[4].slots[23] = Some(KeySlot::Power);
        let encoded = encode_keyboards(&sets);
        assert!(encoded.starts_with("rhex-teclados=2\nactive=0\n"));
        assert_eq!(decode_keyboards(&encoded).unwrap(), sets);
        let active = decode_keyboards_with_active(&encode_keyboards_with_active(&sets, 3)).unwrap();
        assert_eq!(active, KeyboardConfig { sets, active: 3 });
        assert_eq!(
            decode_keyboards(&encode_keyboards(&default_keyboards())).unwrap(),
            default_keyboards()
        );
        let legacy = encode_keyboards(&default_keyboards())
            .replace("rhex-teclados=2\nactive=0\n", "rhex-teclados=1\n");
        assert_eq!(decode_keyboards_with_active(&legacy).unwrap().active, 0);
        assert!(decode_keyboards_with_active(&encoded.replace("active=0\n", "")).is_err());
        assert!(decode_keyboards_with_active(&encoded.replace("active=0", "active=5")).is_err());
        assert!(decode_keyboards("rhex-teclados=2\nset.1.slot.0=Add\n").is_err());
        assert!(
            decode_keyboards(&encoded.replace("set.1.slot.0=Add", "set.1.slot.0=Nope")).is_err()
        );
        assert!(
            decode_keyboards(&encoded.replace("set.1.slot.0=Add", "set.1.slot.0=Subtract")).is_ok()
        );
    }
}
