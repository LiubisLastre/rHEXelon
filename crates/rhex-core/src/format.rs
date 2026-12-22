//! Presentación de resultados: decimal fijo/automático y bases de salida.
//!
//! El redondeo decimal se hace desde el valor binario exacto con aritmética
//! grande, sin convertir antes el resultado a `f64`.

#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::if_not_else
)]

use crate::bigint::Big;
use crate::error::{ErrorKind, EvalError};
use crate::extended::Extended;
use core::cmp::Ordering;

/// Unidad angular activa.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AngleUnit {
    /// Grados sexagesimales (modo inicial observado).
    #[default]
    Degrees,
    /// Radianes.
    Radians,
    /// Grados centesimales.
    Gradians,
}

/// Base de salida del resultado. La entrada siempre es decimal o usa `Bin`,
/// `Oct` y `Hex`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum OutputBase {
    /// Decimal.
    #[default]
    Decimal,
    /// Binario, con relleno a múltiplos de 4 bits.
    Binary,
    /// Octal, sin relleno.
    Octal,
    /// Hexadecimal, con relleno a un número par de dígitos.
    Hexadecimal,
}

/// Política de cifras decimales.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum DigitFormat {
    /// Hasta 15 cifras significativas, sin ceros finales.
    #[default]
    Auto,
    /// Número fijo de cifras decimales; el menú original ofrece 0–6.
    Fixed(u8),
}

/// Opciones de presentación de un resultado.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Presentation {
    /// Base solicitada para el resultado.
    pub base: OutputBase,
    /// Formato automático o fijo.
    pub digits: DigitFormat,
}

/// Da formato a un resultado según la presentación pedida.
///
/// Devuelve `UnconvertibleToBase` si se pidió binario, octal o hexadecimal y
/// el valor no es un entero exacto con magnitud menor que 10¹⁵, límite
/// observado en el oráculo para las tres bases.
///
/// # Errors
///
/// Devuelve `UnconvertibleToBase` en ese caso o `ArithmeticOverflow` si el
/// valor no es finito.
pub fn format_value(value: Extended, presentation: Presentation) -> Result<String, EvalError> {
    format_number(value, presentation, true)
}

/// Da formato a un número permitiendo desactivar el agrupador decimal.
///
/// El agrupador solo afecta a `OutputBase::Decimal`; las bases binaria,
/// octal y hexadecimal conservan sus propias reglas históricas.
///
/// # Errors
///
/// Devuelve los mismos errores que [`format_value`].
pub fn format_number(
    value: Extended,
    presentation: Presentation,
    group_digits: bool,
) -> Result<String, EvalError> {
    format_number_with_separator(value, presentation, group_digits, '`')
}

/// Da formato a un número usando el carácter de agrupación indicado.
///
/// El separador se usa en el resultado decimal agrupado y también en los
/// grupos de binario, octal y hexadecimal, conforme a la ayuda del original.
///
/// # Errors
///
/// Devuelve los mismos errores que [`format_value`].
pub fn format_number_with_separator(
    value: Extended,
    presentation: Presentation,
    group_digits: bool,
    separator: char,
) -> Result<String, EvalError> {
    match presentation.base {
        OutputBase::Decimal => {
            format_decimal_with_values(value, presentation.digits, group_digits, 15, separator)
        }
        OutputBase::Binary => format_radix(value, 2, separator),
        OutputBase::Octal => format_radix(value, 8, separator),
        OutputBase::Hexadecimal => format_radix(value, 16, separator),
    }
}

/// Formato automático decimal sin agrupadores de miles.
///
/// Es el formato observado en las líneas del conversor de unidades.
///
/// # Errors
///
/// Devuelve `ArithmeticOverflow` si el valor no es finito.
pub fn format_plain_decimal(value: Extended) -> Result<String, EvalError> {
    format_decimal(value, DigitFormat::Auto, false)
}

/// Formato automático decimal sin agrupadores con un número fijo de cifras
/// significativas.
///
/// La columna de números usa 8 cifras para la columna derecha de cada fila.
///
/// # Errors
///
/// Devuelve `ArithmeticOverflow` si el valor no es finito.
pub fn format_significant_plain(value: Extended, significant: u32) -> Result<String, EvalError> {
    format_decimal_with(value, DigitFormat::Auto, false, significant.max(1))
}

fn format_decimal(
    value: Extended,
    digits: DigitFormat,
    group_digits: bool,
) -> Result<String, EvalError> {
    format_decimal_with_values(value, digits, group_digits, 15, '`')
}

fn format_decimal_with(
    value: Extended,
    digits: DigitFormat,
    group_digits: bool,
    auto_significant: u32,
) -> Result<String, EvalError> {
    format_decimal_with_values(value, digits, group_digits, auto_significant, '`')
}

fn format_decimal_with_values(
    value: Extended,
    digits: DigitFormat,
    group_digits: bool,
    auto_significant: u32,
    separator: char,
) -> Result<String, EvalError> {
    if !value.is_finite() {
        return Err(EvalError::inline(ErrorKind::ArithmeticOverflow));
    }
    // El oráculo mostró 0 para literales por debajo del mínimo normal.
    // GAP-F1/GAP-N1: el tratamiento exacto de subnormales queda por contrastar.
    if value.is_zero() || value.is_subnormal() {
        return Ok("0".to_owned());
    }
    let (negative, exponent, mantissa) = value.parts();
    let binary_shift = exponent - 63;
    let (numerator, denominator) = if binary_shift >= 0 {
        (
            Big::from_u64(mantissa).shl_bits(binary_shift as usize),
            Big::from_u64(1),
        )
    } else {
        (
            Big::from_u64(mantissa),
            Big::from_u64(1).shl_bits((-binary_shift) as usize),
        )
    };
    let decimal_exponent = floor_log10_ratio(&numerator, &denominator);

    let (body, is_scientific) = match digits {
        DigitFormat::Auto => {
            if !(-4..=14).contains(&decimal_exponent) {
                (
                    format_scientific(
                        &numerator,
                        &denominator,
                        decimal_exponent,
                        auto_significant as usize,
                        true,
                    ),
                    true,
                )
            } else {
                let decimal_places = u32::try_from(
                    i32::try_from(auto_significant).expect("cifras razonables")
                        - 1
                        - decimal_exponent,
                )
                .map_err(|_| EvalError::inline(ErrorKind::ArithmeticOverflow))?;
                let rounded = round_scaled_decimal(&numerator, &denominator, decimal_places);
                (
                    format_decimal_digits(&rounded, decimal_places, true, group_digits, separator),
                    false,
                )
            }
        }
        DigitFormat::Fixed(fixed) => {
            if !(-4..=14).contains(&decimal_exponent) {
                (
                    format_scientific(
                        &numerator,
                        &denominator,
                        decimal_exponent,
                        usize::from(fixed) + 1,
                        false,
                    ),
                    true,
                )
            } else {
                let rounded = round_scaled_decimal(&numerator, &denominator, u32::from(fixed));
                (
                    format_decimal_digits(
                        &rounded,
                        u32::from(fixed),
                        false,
                        group_digits,
                        separator,
                    ),
                    false,
                )
            }
        }
    };
    let _ = is_scientific;
    let mut output = String::new();
    if negative {
        output.push('-');
    }
    output.push_str(&body);
    Ok(output)
}

fn round_scaled_decimal(numerator: &Big, denominator: &Big, places: u32) -> Big {
    let scaled_numerator = if places == 0 {
        numerator.clone()
    } else {
        numerator.mul(&Big::pow10(places))
    };
    round_quotient_big(&scaled_numerator, denominator)
}

fn round_quotient_big(numerator: &Big, denominator: &Big) -> Big {
    let (quotient, remainder) = numerator.div_rem(denominator);
    let twice = remainder.add(&remainder);
    let round_up = match twice.cmp(denominator) {
        Ordering::Greater => true,
        Ordering::Equal => quotient.is_odd(),
        Ordering::Less => false,
    };
    if round_up {
        let mut rounded = quotient;
        rounded.add_small(1);
        rounded
    } else {
        quotient
    }
}

fn format_decimal_digits(
    rounded: &Big,
    decimal_places: u32,
    trim: bool,
    group_digits: bool,
    separator: char,
) -> String {
    let mut digits = rounded.to_decimal_string();
    let minimum_length = decimal_places as usize + 1;
    if digits.len() < minimum_length {
        digits.insert_str(0, &"0".repeat(minimum_length - digits.len()));
    }
    let split = digits.len() - decimal_places as usize;
    let integer = if group_digits {
        group_integer(&digits[..split], separator)
    } else {
        digits[..split].to_owned()
    };
    let mut fraction = digits[split..].to_owned();
    if trim {
        while fraction.ends_with('0') {
            fraction.pop();
        }
    }
    if fraction.is_empty() {
        integer
    } else {
        format!("{integer}.{fraction}")
    }
}

fn format_scientific(
    numerator: &Big,
    denominator: &Big,
    mut decimal_exponent: i32,
    significant_digits: usize,
    trim: bool,
) -> String {
    let shift = decimal_exponent - i32::try_from(significant_digits).expect("cabecera corta") + 1;
    let (scaled_numerator, scaled_denominator) = if shift >= 0 {
        (
            numerator.clone(),
            denominator.mul(&Big::pow10(shift as u32)),
        )
    } else {
        (
            numerator.mul(&Big::pow10((-shift) as u32)),
            denominator.clone(),
        )
    };
    let mut rounded = round_quotient_big(&scaled_numerator, &scaled_denominator);
    let mut digits = rounded.to_decimal_string();
    let limit = Big::pow10(significant_digits as u32);
    if rounded >= limit {
        let (next, _) = rounded.div_rem(&Big::from_u64(10));
        rounded = next;
        digits = rounded.to_decimal_string();
        decimal_exponent += 1;
    }
    if digits.len() < significant_digits {
        digits.insert_str(0, &"0".repeat(significant_digits - digits.len()));
    }
    let mut rest = digits[1..].to_owned();
    if trim {
        while rest.ends_with('0') {
            rest.pop();
        }
    }
    if rest.is_empty() {
        format!("{}E{}", &digits[..1], decimal_exponent)
    } else {
        format!("{}.{}E{}", &digits[..1], rest, decimal_exponent)
    }
}

fn floor_log10_ratio(numerator: &Big, denominator: &Big) -> i32 {
    let approximate = ((numerator.bit_len() as f64 - denominator.bit_len() as f64 - 1.0)
        * core::f64::consts::LOG10_2)
        .floor() as i32;
    let mut candidate = approximate;
    while compare_ratio_pow10(numerator, denominator, candidate) == Ordering::Less {
        candidate -= 1;
    }
    while compare_ratio_pow10(numerator, denominator, candidate + 1) != Ordering::Less {
        candidate += 1;
    }
    candidate
}

fn compare_ratio_pow10(numerator: &Big, denominator: &Big, power: i32) -> Ordering {
    if power >= 0 {
        numerator.cmp(&denominator.mul(&Big::pow10(power as u32)))
    } else {
        numerator.mul(&Big::pow10((-power) as u32)).cmp(denominator)
    }
}

fn group_integer(integer: &str, separator: char) -> String {
    let mut reversed_groups = Vec::new();
    let bytes = integer.as_bytes();
    let mut end = bytes.len();
    while end > 3 {
        reversed_groups.push(&integer[end - 3..end]);
        end -= 3;
    }
    reversed_groups.push(&integer[..end]);
    reversed_groups.reverse();
    let separator = separator.to_string();
    reversed_groups.join(&separator)
}

fn format_radix(value: Extended, radix: u32, separator: char) -> Result<String, EvalError> {
    if !value.is_finite() || value.trunc_integer() != value {
        return Err(EvalError::inline(ErrorKind::UnconvertibleToBase));
    }
    let magnitude = value
        .abs()
        .to_i64_exact()
        .ok_or_else(|| EvalError::inline(ErrorKind::UnconvertibleToBase))?;
    // Límite observado: 999999999999999 convierte; 1E15 no.
    if magnitude >= 1_000_000_000_000_000 {
        return Err(EvalError::inline(ErrorKind::UnconvertibleToBase));
    }
    let magnitude = magnitude as u64;
    let raw = match radix {
        2 => format!("{magnitude:b}"),
        8 => format!("{magnitude:o}"),
        16 => format!("{magnitude:X}"),
        _ => unreachable!("base de salida no admitida"),
    };
    let (prefix, group, pad_multiple, padded) = match radix {
        2 => ("bin: ", 4, 4, true),
        8 => ("oct: ", 0, 1, false),
        16 => ("hex: ", 2, 2, true),
        _ => unreachable!("base de salida no admitida"),
    };
    let mut digits = raw;
    if padded {
        let padding = (pad_multiple - digits.len() % pad_multiple) % pad_multiple;
        if padding != 0 {
            digits.insert_str(0, &"0".repeat(padding));
        }
    }
    let grouped = if group == 0 {
        digits
    } else {
        digits
            .as_bytes()
            .chunks(group)
            .map(|chunk| core::str::from_utf8(chunk).expect("dígitos ASCII"))
            .collect::<Vec<_>>()
            .join(&separator.to_string())
    };
    let sign = if value.is_sign_negative() && magnitude != 0 {
        "-"
    } else {
        ""
    };
    Ok(format!("{prefix}{sign}{grouped}"))
}

#[cfg(test)]
mod tests {
    use super::{
        format_number_with_separator, format_value, DigitFormat, OutputBase, Presentation,
    };
    use crate::extended::Extended;

    fn decimal(expression: &str) -> Extended {
        Extended::from_decimal(expression).unwrap()
    }

    #[test]
    fn auto_format_boundaries() {
        let presentation = Presentation::default();
        assert_eq!(
            format_value(decimal("123456.7890123456"), presentation).unwrap(),
            "123`456.789012346"
        );
        assert_eq!(
            format_value(decimal("0.000123456789"), presentation).unwrap(),
            "0.000123456789"
        );
        assert_eq!(
            format_value(decimal("0.00001"), presentation).unwrap(),
            "1E-5"
        );
        assert_eq!(format_value(decimal("1e15"), presentation).unwrap(), "1E15");
    }

    #[test]
    fn fixed_and_base_outputs() {
        let fixed = Presentation {
            base: OutputBase::Decimal,
            digits: DigitFormat::Fixed(6),
        };
        assert_eq!(
            format_value(decimal("123456789"), fixed).unwrap(),
            "123`456`789.000000"
        );
        let hex = Presentation {
            base: OutputBase::Hexadecimal,
            digits: DigitFormat::Auto,
        };
        assert_eq!(
            format_value(decimal("74565"), hex).unwrap(),
            "hex: 01`23`45"
        );
        assert!(format_value(decimal("1.5"), hex).is_err());
    }

    #[test]
    fn fixed_zero_to_six() {
        let value = decimal("3.141592653589793238");
        let expected = ["3", "3.1", "3.14", "3.142", "3.1416", "3.14159", "3.141593"];
        for (digits, expected) in expected.into_iter().enumerate() {
            let presentation = Presentation {
                base: OutputBase::Decimal,
                digits: DigitFormat::Fixed(u8::try_from(digits).unwrap()),
            };
            assert_eq!(format_value(value, presentation).unwrap(), expected);
        }
    }

    #[test]
    fn custom_group_separator_decimal_and_radix() {
        let decimal_text = format_number_with_separator(
            decimal("1234567.891"),
            Presentation::default(),
            true,
            '·',
        )
        .unwrap();
        assert_eq!(decimal_text, "1·234·567.891");
        let hex = format_number_with_separator(
            decimal("74565"),
            Presentation {
                base: OutputBase::Hexadecimal,
                digits: DigitFormat::Auto,
            },
            false,
            ' ',
        )
        .unwrap();
        assert_eq!(hex, "hex: 01 23 45");
        let plain =
            format_number_with_separator(decimal("1234567"), Presentation::default(), false, ',')
                .unwrap();
        assert_eq!(plain, "1234567");
    }
}
