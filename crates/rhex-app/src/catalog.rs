//! Catálogo de entradas del prompter, construido a partir de `rhex-core`.

use crate::storage::UserData;
use rhex_core::{
    builtin_constant_value, builtin_constants, builtin_functions, format_value, DigitFormat,
    OutputBase, Presentation,
};

/// Tipo de entrada que muestra el prompter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CatalogKind {
    /// Función integrada.
    Function,
    /// Constante integrada.
    Constant,
    /// Función definida por el usuario.
    UserFunction,
    /// Variable definida por el usuario.
    UserVariable,
}

/// Entrada visible y preseleccionable del prompter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogEntry {
    /// Tipo de entrada.
    pub kind: CatalogKind,
    /// Nombre canónico que se inserta al confirmar.
    pub name: String,
    /// Texto de la fila (nombre o `Nombre = valor`).
    pub display: String,
    /// Texto breve de ayuda mostrado en la línea `info`.
    pub help: String,
}

/// Devuelve las 49 entradas ordenadas alfabéticamente por nombre.
#[must_use]
pub fn all_entries() -> Vec<CatalogEntry> {
    let mut entries = Vec::with_capacity(49);
    for function in builtin_functions() {
        entries.push(CatalogEntry {
            kind: CatalogKind::Function,
            name: function.name.to_owned(),
            display: function.name.to_owned(),
            help: format!("{}{}", function.name, signature(function.name)),
        });
    }
    for name in builtin_constants() {
        let value = builtin_constant_value(name).expect("constante integrada con valor");
        let value_text = format_value(
            value,
            Presentation {
                base: OutputBase::Decimal,
                digits: DigitFormat::Auto,
            },
        )
        .expect("constante finita formateable");
        entries.push(CatalogEntry {
            kind: CatalogKind::Constant,
            name: (*name).to_owned(),
            display: format!("{name} = {value_text}"),
            help: format!("{name} = {value_text}"),
        });
    }
    entries.sort_by(|left, right| {
        left.name
            .to_ascii_lowercase()
            .cmp(&right.name.to_ascii_lowercase())
    });
    entries
}

/// Catálogo del prompter con las definiciones integradas y las del usuario.
///
/// Las entradas de usuario se ordenan junto a las integradas por nombre sin
/// distinguir mayúsculas. El comportamiento exacto del prompter original con
/// usuarios no está verificado (GAP‑P1): esta ampliación sigue el mismo flujo
/// de vista previa, selección e inserción sin paréntesis.
#[must_use]
pub fn prompter_entries(user_data: &UserData) -> Vec<CatalogEntry> {
    let mut entries = all_entries();
    for function in &user_data.functions {
        entries.push(CatalogEntry {
            kind: CatalogKind::UserFunction,
            name: function.name.clone(),
            display: function.name.clone(),
            help: format!("{}({})", function.name, function.parameters.join("; ")),
        });
    }
    for variable in &user_data.variables {
        entries.push(CatalogEntry {
            kind: CatalogKind::UserVariable,
            name: variable.name.clone(),
            display: format!("{} = {}", variable.name, variable.value_text),
            help: format!("{} = {}", variable.name, variable.value_text),
        });
    }
    entries.sort_by(|left, right| {
        left.name
            .to_ascii_lowercase()
            .cmp(&right.name.to_ascii_lowercase())
    });
    entries
}

fn signature(name: &str) -> &'static str {
    match name {
        "Abs" | "Sign" | "Int" | "Exp" | "Ln" | "Log10" | "Log2" | "ASin" | "ACos" | "ATan"
        | "SinH" | "CosH" | "TanH" | "Not" | "BitNot" => "(Value)",
        "LogN" => "(Number; Base)",
        "Sin" | "Cos" | "Tan" => "(Angle)",
        "Root" => "(Number[; Index])",
        "Mod" | "Div" => "(Dividend; Divisor)",
        "AverageA" | "And" | "Or" => "(Value1; Value2[; …])",
        "If" => "(Condition; TrueValue; FalseValue)",
        "Combinations" | "CombinationsA" | "Variations" | "VariationsA" => "(N; K)",
        "Permutations" => "(N)",
        "PermutationsA" => "(N[; Repetition…])",
        "LinesAngle" => "(Ax; Ay; Bx; By; Cx; Cy; Dx; Dy)",
        "Bin" | "Oct" | "Hex" => "(Digits)",
        "BitAnd" | "BitOr" | "BitXor" | "BitLeft" | "BitRight" => "(Value; Value)",
        _ => "()",
    }
}

#[cfg(test)]
mod tests {
    use super::{all_entries, prompter_entries, CatalogKind};
    use crate::storage::{UserData, UserFunction, UserVariable};
    use rhex_core::Extended;

    #[test]
    fn prompter_has_all_entries_sorted_and_unique() {
        let entries = all_entries();
        assert_eq!(entries.len(), 49);
        assert_eq!(
            entries
                .iter()
                .filter(|entry| entry.kind == CatalogKind::Function)
                .count(),
            41
        );
        assert_eq!(
            entries
                .iter()
                .filter(|entry| entry.kind == CatalogKind::Constant)
                .count(),
            8
        );
        for pair in entries.windows(2) {
            assert!(pair[0].name.to_ascii_lowercase() < pair[1].name.to_ascii_lowercase());
        }
        let sign = entries
            .iter()
            .find(|entry| entry.name == "Sign")
            .expect("Sign en el catálogo");
        assert_eq!(sign.help, "Sign(Value)");
    }

    #[test]
    fn prompter_incluye_funciones_y_variables_de_usuario_ordenadas() {
        let data = UserData {
            functions: vec![UserFunction {
                name: "ZzTest123".to_owned(),
                parameters: vec!["x".to_owned()],
                formula: "x+1".to_owned(),
                author: "unknown".to_owned(),
                description: String::new(),
            }],
            variables: vec![UserVariable {
                name: "zz_var_prueba".to_owned(),
                value: Extended::from_decimal("2.5").unwrap(),
                value_text: "2.5".to_owned(),
            }],
        };
        let entries = prompter_entries(&data);
        assert_eq!(entries.len(), 51);
        assert!(entries.iter().any(|entry| {
            entry.kind == CatalogKind::UserFunction
                && entry.name == "ZzTest123"
                && entry.help == "ZzTest123(x)"
        }));
        assert!(entries.iter().any(|entry| {
            entry.kind == CatalogKind::UserVariable
                && entry.name == "zz_var_prueba"
                && entry.display == "zz_var_prueba = 2.5"
        }));
        for pair in entries.windows(2) {
            assert!(pair[0].name.to_ascii_lowercase() <= pair[1].name.to_ascii_lowercase());
        }
    }
}
