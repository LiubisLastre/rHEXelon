//! Conversor de unidades: catálogo, factores y magnitudes afines.
//!
//! Los datos proceden de las mediciones propias en `docs/oraculo/`; no se
//! sustituyen por definiciones modernas.

use crate::extended::Extended;
use crate::format::format_plain_decimal;
use crate::units_data::DATA;

/// Una unidad del catálogo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnitInfo {
    /// Etiqueta visible, tal como se observó en el original.
    pub label: &'static str,
    pub(crate) factor: &'static str,
    pub(crate) offset: &'static str,
}

/// Una categoría del conversor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CategoryInfo {
    /// Identificador visible en inglés observado en el oráculo.
    pub name: &'static str,
    pub(crate) units: &'static [UnitInfo],
}

impl CategoryInfo {
    /// Unidades en el orden fijo de la lista real.
    #[must_use]
    pub const fn units(&self) -> &'static [UnitInfo] {
        self.units
    }
}

/// Las 14 categorías en orden alfabético y sus 169 unidades reales.
#[must_use]
pub const fn categories() -> &'static [CategoryInfo] {
    DATA
}

fn unit(category: usize, index: usize) -> Option<&'static UnitInfo> {
    categories().get(category)?.units().get(index)
}

fn as_extended(text: &str) -> Option<Extended> {
    let value = Extended::from_decimal(text).ok()?;
    value.is_finite().then_some(value)
}

fn to_reference(unit: UnitInfo, amount: Extended) -> Option<Extended> {
    let factor = as_extended(unit.factor)?;
    let offset = as_extended(unit.offset)?;
    let value = amount.mul(factor).add(offset);
    value.is_finite().then_some(value)
}

fn from_reference(unit: UnitInfo, base: Extended) -> Option<Extended> {
    let factor = as_extended(unit.factor)?;
    let offset = as_extended(unit.offset)?;
    let value = base.sub(offset).div(factor);
    value.is_finite().then_some(value)
}

/// Convierte una magnitud entre dos unidades de la misma categoría.
///
/// `category`, `from` y `to` son índices del catálogo devuelto por
/// [`categories`]. Devuelve `None` si un índice no existe o el resultado se
/// sale de Extended.
#[must_use]
pub fn convert(category: usize, from: usize, to: usize, amount: Extended) -> Option<Extended> {
    let from_unit = *unit(category, from)?;
    let to_unit = *unit(category, to)?;
    let base = to_reference(from_unit, amount)?;
    from_reference(to_unit, base)
}

/// Interpreta la magnitud del conversor.
///
/// Acepta signo negativo, punto decimal y notación científica, como el
/// original. Rechaza la coma decimal y cualquier texto no numérico.
#[must_use]
pub fn parse_amount(text: &str) -> Option<Extended> {
    if text.contains(',') {
        return None;
    }
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return None;
    }
    let value = Extended::from_decimal(trimmed).ok()?;
    value.is_finite().then_some(value)
}

/// Las dos igualdades que muestra el conversor para una magnitud.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConversionLines {
    /// Línea superior: unidad izquierda (roja) → unidad derecha (verde).
    pub top: String,
    /// Línea inferior: unidad derecha (verde) → unidad izquierda (roja).
    pub bottom: String,
}

/// Calcula las dos líneas visibles del conversor.
///
/// Si la magnitud no es válida o la conversión desborda, ambas líneas son
/// `...`, como se observó para `1,5` y `abc`. La magnitud se presenta con el
/// formato automático decimal sin agrupadores; el texto original del campo no
/// se modifica.
#[must_use]
pub fn format_conversion_lines(
    category: usize,
    left: usize,
    right: usize,
    amount_text: &str,
) -> ConversionLines {
    format_conversion_lines_with(category, left, right, amount_text, str::to_owned)
}

/// Calcula las dos líneas visibles usando etiquetas localizadas para las
/// unidades.
///
/// La conversión y el formato numérico siguen siendo los mismos que en
/// [`format_conversion_lines`]; solo cambia el texto con el que se nombran las
/// unidades. Si la magnitud no es válida, ambas líneas son `...`.
#[must_use]
pub fn format_conversion_lines_with<F>(
    category: usize,
    left: usize,
    right: usize,
    amount_text: &str,
    mut label: F,
) -> ConversionLines
where
    F: FnMut(&'static str) -> String,
{
    let invalid = ConversionLines {
        top: "...".to_owned(),
        bottom: "...".to_owned(),
    };
    let Some(amount) = parse_amount(amount_text) else {
        return invalid;
    };
    let Some(left_unit) = unit(category, left).copied() else {
        return invalid;
    };
    let Some(right_unit) = unit(category, right).copied() else {
        return invalid;
    };
    let Ok(amount_display) = format_plain_decimal(amount) else {
        return invalid;
    };
    let Some(left_to_right) = convert(category, left, right, amount) else {
        return invalid;
    };
    let Some(right_to_left) = convert(category, right, left, amount) else {
        return invalid;
    };
    let (Ok(right_value), Ok(left_value)) = (
        format_plain_decimal(left_to_right),
        format_plain_decimal(right_to_left),
    ) else {
        return invalid;
    };
    let left_label = label(left_unit.label);
    let right_label = label(right_unit.label);
    ConversionLines {
        top: format!("{amount_display} {left_label} = {right_value} {right_label}"),
        bottom: format!("{amount_display} {right_label} = {left_value} {left_label}"),
    }
}

#[cfg(test)]
mod tests {
    use super::{
        categories, convert, format_conversion_lines, format_conversion_lines_with, parse_amount,
    };
    use crate::Extended;

    #[test]
    fn catalogo_tiene_catorce_categorias_y_ciento_sesenta_y_nueve_unidades() {
        let all = categories();
        assert_eq!(all.len(), 14);
        assert_eq!(
            all.iter()
                .map(|category| category.units().len())
                .sum::<usize>(),
            169
        );
        assert_eq!(all[0].name, "angle");
        assert_eq!(all[13].name, "volume");
        assert!(all.iter().all(|category| !category
            .units()
            .iter()
            .any(|unit| unit.label == "dyne per centimetre^2")));
    }

    #[test]
    fn magnitud_y_error_del_conversor() {
        assert!(parse_amount("1e3").is_some());
        assert!(parse_amount("-0.5").is_some());
        assert!(parse_amount("1,5").is_none());
        assert!(parse_amount("abc").is_none());
        assert!(parse_amount("").is_none());
        let lines = format_conversion_lines(4, 0, 0, "1,5");
        assert_eq!(lines.top, "...");
        assert_eq!(lines.bottom, "...");
    }

    #[test]
    fn las_lineas_admiten_etiquetas_localizadas_sin_tocar_la_conversion() {
        let length = categories()
            .iter()
            .position(|category| category.name == "length")
            .expect("categoría de longitud");
        let metre = categories()[length]
            .units()
            .iter()
            .position(|unit| unit.label == "metre [m]")
            .expect("unidad metro");
        let lines =
            format_conversion_lines_with(length, metre, metre, "1", |label| format!("[{label}]"));
        assert_eq!(lines.top, "1 [metre [m]] = 1 [metre [m]]");
        assert_eq!(lines.bottom, "1 [metre [m]] = 1 [metre [m]]");
        let invalid = format_conversion_lines_with(length, metre, metre, "1,5", str::to_owned);
        assert_eq!(invalid.top, "...");
        assert_eq!(invalid.bottom, "...");
    }

    #[test]
    fn indices_invalidos_y_magnitudes_desbordadas_no_producen_panico() {
        for (category, left, right, amount) in [
            (99, 0, 0, "1"),
            (0, 99, 0, "1"),
            (0, 0, 99, "1"),
            (0, 0, 0, "1e4933"),
            (0, 0, 0, "-1e4933"),
            (0, 0, 0, "1e9999"),
        ] {
            let lines = format_conversion_lines(category, left, right, amount);
            assert_eq!(lines.top, "...");
            assert_eq!(lines.bottom, "...");
        }
        let one = parse_amount("1").expect("uno es válido");
        assert!(convert(99, 0, 0, one).is_none());
        assert!(convert(0, 99, 0, one).is_none());
        assert!(convert(0, 0, 99, one).is_none());
        assert!(parse_amount("1e4933").is_none());
        assert!(parse_amount("-1e4933").is_none());
    }

    #[test]
    fn temperatura_es_afin_y_no_ratio() {
        let length = categories()
            .iter()
            .position(|category| category.name == "temperature")
            .unwrap();
        let c = categories()[length]
            .units()
            .iter()
            .position(|unit| unit.label.starts_with("Celsjusz"))
            .unwrap();
        let f = categories()[length]
            .units()
            .iter()
            .position(|unit| unit.label.starts_with("Fahrenheit"))
            .unwrap();
        let hundred = parse_amount("100").unwrap();
        let k = categories()[length]
            .units()
            .iter()
            .position(|unit| unit.label.starts_with("Kelvin"))
            .unwrap();
        let frozen_c = convert(length, c, k, hundred).unwrap();
        assert_eq!(crate::format_plain_decimal(frozen_c).unwrap(), "373.15");
        let f100 = convert(length, c, f, hundred).unwrap();
        assert_eq!(crate::format_plain_decimal(f100).unwrap(), "212");
        let from_f = convert(length, f, c, hundred).unwrap();
        assert_eq!(
            crate::format_plain_decimal(from_f).unwrap(),
            "37.7777777777778"
        );
        let zero_c_to_f = convert(length, c, f, Extended::ZERO).unwrap();
        assert_eq!(crate::format_plain_decimal(zero_c_to_f).unwrap(), "32");
    }
}
