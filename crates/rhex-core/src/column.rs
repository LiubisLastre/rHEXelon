//! Columna de números: filas, operadores, acumulador y formato mostrado.

use crate::engine::Session;
use crate::extended::Extended;
use crate::format::{format_plain_decimal, format_significant_plain};

/// Operador inicial o por omisión de una fila de la columna.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ColumnOperator {
    /// Suma (`+`).
    #[default]
    Add,
    /// Resta (`-`).
    Subtract,
    /// Multiplicación (`*`).
    Multiply,
    /// División (`/`).
    Divide,
}

impl ColumnOperator {
    /// Símbolo visible del operador.
    #[must_use]
    pub const fn symbol(self) -> &'static str {
        match self {
            Self::Add => "+",
            Self::Subtract => "-",
            Self::Multiply => "*",
            Self::Divide => "/",
        }
    }

    fn apply(self, accumulator: Extended, operand: Extended) -> Option<Extended> {
        let value = match self {
            Self::Add => accumulator.add(operand),
            Self::Subtract => accumulator.sub(operand),
            Self::Multiply => accumulator.mul(operand),
            Self::Divide => {
                if operand.is_zero() {
                    return None;
                }
                accumulator.div(operand)
            }
        };
        value.is_finite().then_some(value)
    }
}

/// Clase visual y de cálculo de una fila.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColumnRowKind {
    /// Fila evaluada correctamente.
    Value,
    /// Fila deshabilitada con `;` inicial.
    Disabled,
    /// Fila vacía.
    Empty,
    /// Fila con error de cálculo.
    Error,
}

/// Fila ya procesada para la ventana.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColumnRow {
    /// Texto normalizado de la celda izquierda.
    pub text: String,
    /// Clase de la fila.
    pub kind: ColumnRowKind,
    /// Texto de la celda derecha, incluido `=`.
    pub shown: Option<String>,
}

/// Resultado completo de procesar las filas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColumnComputation {
    /// Filas procesadas en el mismo orden.
    pub rows: Vec<ColumnRow>,
    /// Resultado inferior; `error` si alguna fila falló.
    pub total: String,
    /// Indica si el resultado inferior es `error`.
    pub failed: bool,
}

fn split_operator(text: &str) -> Option<(ColumnOperator, &str)> {
    let mut characters = text.chars();
    let operator = match characters.next()? {
        '+' => ColumnOperator::Add,
        '-' => ColumnOperator::Subtract,
        '*' => ColumnOperator::Multiply,
        '/' => ColumnOperator::Divide,
        _ => return None,
    };
    Some((operator, characters.as_str().trim_start()))
}

/// Normaliza el texto de una fila al confirmarla.
///
/// Si no empieza por un operador, antepone el operador por omisión. Las filas
/// deshabilitadas (`;`) y vacías se conservan tal cual, sin espacios extremos.
#[must_use]
pub fn normalize_column_row(text: &str, default_operator: ColumnOperator) -> String {
    let trimmed = text.trim();
    if trimmed.is_empty() || trimmed.starts_with(';') || split_operator(trimmed).is_some() {
        trimmed.to_owned()
    } else {
        format!("{}{trimmed}", default_operator.symbol())
    }
}

/// Evalúa las filas de la columna con la sesión y el ángulo ya configurados.
///
/// El acumulador parte de cero. Cada fila habilitada evalúa su expresión y su
/// valor se presenta en la columna derecha con 8 cifras significativas; ese
/// valor redondeado es el que se aplica al acumulador, como muestran los casos
/// observados. Una fila con `;` inicial o vacía no contribuye. Cualquier error
/// deja el resultado inferior en `error`, sin modal.
#[must_use]
pub fn compute_column(
    rows: &[String],
    default_operator: ColumnOperator,
    session: &Session,
) -> ColumnComputation {
    let mut accumulator = Extended::ZERO;
    let mut failed = false;
    let mut processed = Vec::with_capacity(rows.len());
    for raw in rows {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            processed.push(ColumnRow {
                text: String::new(),
                kind: ColumnRowKind::Empty,
                shown: None,
            });
            continue;
        }
        if trimmed.starts_with(';') {
            processed.push(ColumnRow {
                text: trimmed.to_owned(),
                kind: ColumnRowKind::Disabled,
                shown: None,
            });
            continue;
        }
        let (operator, operand) = split_operator(trimmed).unwrap_or((default_operator, trimmed));
        let normalized = if split_operator(trimmed).is_some() {
            trimmed.to_owned()
        } else {
            format!("{}{trimmed}", default_operator.symbol())
        };
        let evaluated = if operand.is_empty() {
            None
        } else {
            session
                .evaluate(operand)
                .ok()
                .filter(|value| value.is_finite())
        };
        let Some(value) = evaluated else {
            failed = true;
            processed.push(ColumnRow {
                text: normalized,
                kind: ColumnRowKind::Error,
                shown: None,
            });
            continue;
        };
        let Ok(display) = format_significant_plain(value, 8) else {
            failed = true;
            processed.push(ColumnRow {
                text: normalized,
                kind: ColumnRowKind::Error,
                shown: None,
            });
            continue;
        };
        let Ok(rounded) = Extended::from_decimal(&display) else {
            failed = true;
            processed.push(ColumnRow {
                text: normalized,
                kind: ColumnRowKind::Error,
                shown: None,
            });
            continue;
        };
        if !failed {
            match operator.apply(accumulator, rounded) {
                Some(value) => accumulator = value,
                None => failed = true,
            }
        }
        processed.push(ColumnRow {
            text: normalized,
            kind: ColumnRowKind::Value,
            shown: Some(format!("={display}")),
        });
    }
    let total = if failed {
        "error".to_owned()
    } else {
        format_plain_decimal(accumulator).unwrap_or_else(|_| "error".to_owned())
    };
    ColumnComputation {
        rows: processed,
        total,
        failed,
    }
}

#[cfg(test)]
mod tests {
    use super::{
        compute_column, normalize_column_row, ColumnComputation, ColumnOperator, ColumnRowKind,
    };
    use crate::engine::Session;
    use crate::format::AngleUnit;
    use crate::{EvalSettings, Presentation};

    fn session(angle: AngleUnit) -> Session {
        let mut session = Session::new();
        session.set_settings(EvalSettings {
            angle,
            presentation: Presentation::default(),
        });
        session
    }

    fn rows(items: &[&str]) -> Vec<String> {
        items.iter().map(|item| (*item).to_owned()).collect()
    }

    fn total(items: &[&str], operator: ColumnOperator, angle: AngleUnit) -> ColumnComputation {
        compute_column(&rows(items), operator, &session(angle))
    }

    #[test]
    fn caso_obligatorio_suma_division_y_trigonometrica() {
        let result = total(
            &["+5", "/2", "+sin(45)*100"],
            ColumnOperator::Add,
            AngleUnit::Degrees,
        );
        assert_eq!(result.total, "73.210678");
        assert!(!result.failed);
        let shown: Vec<_> = result
            .rows
            .iter()
            .map(|row| row.shown.as_deref().unwrap())
            .collect();
        assert_eq!(shown, vec!["=5", "=2", "=70.710678"]);
    }

    #[test]
    fn operador_por_omision_y_normalizacion() {
        let result = total(&["+10", "5"], ColumnOperator::Multiply, AngleUnit::Degrees);
        assert_eq!(result.total, "50");
        assert_eq!(result.rows[1].text, "*5");
        assert_eq!(result.rows[1].shown.as_deref(), Some("=5"));
        assert_eq!(normalize_column_row("5", ColumnOperator::Add), "+5");
        assert_eq!(normalize_column_row("/2", ColumnOperator::Multiply), "/2");
        assert_eq!(normalize_column_row(";+100", ColumnOperator::Add), ";+100");
    }

    #[test]
    fn fila_deshabilitada_y_angulo_reevalua() {
        let items = ["+10", "*5", ";+100", "+sin(90)"];
        let radians = total(&items, ColumnOperator::Add, AngleUnit::Radians);
        assert_eq!(radians.total, "50.89399666");
        assert_eq!(radians.rows[2].kind, ColumnRowKind::Disabled);
        assert_eq!(radians.rows[2].shown, None);
        assert_eq!(radians.rows[3].shown.as_deref(), Some("=0.89399666"));
        let degrees = total(&items, ColumnOperator::Add, AngleUnit::Degrees);
        assert_eq!(degrees.total, "51");
        assert_eq!(degrees.rows[3].shown.as_deref(), Some("=1"));
    }

    #[test]
    fn error_division_y_filas_vacias() {
        let result = total(
            &["+10", "", "+1/0", "+5"],
            ColumnOperator::Add,
            AngleUnit::Degrees,
        );
        assert!(result.failed);
        assert_eq!(result.total, "error");
        assert_eq!(result.rows[1].kind, ColumnRowKind::Empty);
        assert_eq!(result.rows[2].kind, ColumnRowKind::Error);
        assert_eq!(result.rows[2].shown, None);
        assert_eq!(result.rows[3].shown.as_deref(), Some("=5"));
        assert_eq!(
            total(&["+1/0", "+5"], ColumnOperator::Add, AngleUnit::Degrees).total,
            "error"
        );
    }
}
