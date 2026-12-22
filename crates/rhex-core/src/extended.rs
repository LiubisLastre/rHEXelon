//! Punto flotante extendido de 80 bits (x87): 64 bits de mantisa y 15 de exponente.
//!
//! La representación en memoria coincide con el formato x87 de 80 bits:
//! 64 bits de significando con bit entero explícito, 15 bits de exponente con
//! sesgo 16383 y un bit de signo. Solo se construyen valores finitos; NaN e
//! infinito se usan internamente para detectar desbordamientos y dominios.

#![allow(
    clippy::borrow_as_ptr,
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    clippy::cast_sign_loss,
    clippy::should_implement_trait,
    clippy::too_many_lines
)]

use crate::bigint::Big;
use crate::error::{ErrorKind, EvalError};
use core::arch::asm;
use core::cmp::Ordering;

const SIGN_BIT: u128 = 1 << 79;
const MANTISSA_MASK: u128 = u64::MAX as u128;
const EXPLICIT_INTEGER: u64 = 1 << 63;
const EXP_BIAS: i32 = 16_383;
const MIN_NORMAL_EXP: i32 = -16_382;
const MAX_NORMAL_EXP: i32 = 16_383;

/// Número Extended de 80 bits.
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Extended {
    bits: u128,
}

impl core::fmt::Debug for Extended {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if self.is_nan() {
            f.write_str("Extended(NaN)")
        } else if self.is_infinite() {
            if self.is_sign_negative() {
                f.write_str("Extended(-inf)")
            } else {
                f.write_str("Extended(+inf)")
            }
        } else {
            write!(f, "Extended({:#034x})", self.bits)
        }
    }
}

impl Default for Extended {
    fn default() -> Self {
        Self::ZERO
    }
}

impl PartialOrd for Extended {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        if self.is_nan() || other.is_nan() {
            None
        } else {
            Some(self.total_cmp(*other))
        }
    }
}

impl Extended {
    /// Cero positivo.
    pub const ZERO: Self = Self { bits: 0 };
    /// Uno exacto.
    pub const ONE: Self = Self {
        bits: (0x3fff_u128 << 64) | 0x8000_0000_0000_0000_u128,
    };
    /// Máximo finito: `(2 − 2⁻⁶³) × 2¹⁶³⁸³`.
    pub const MAX: Self = Self {
        bits: (0x7ffe_u128 << 64) | 0xffff_ffff_ffff_ffff_u128,
    };
    /// Mínimo positivo normal: `2⁻¹⁶³⁸²`.
    pub const MIN_POSITIVE_NORMAL: Self = Self {
        bits: (1_u128 << 64) | 0x8000_0000_0000_0000_u128,
    };

    /// Reconstruye un valor a partir de la codificación x87 de 80 bits.
    ///
    /// Los 80 bits útiles siguen el formato x87: significando en los bits
    /// 0–63, exponente con sesgo 16383 en los bits 64–78 y signo en el bit 79.
    /// El llamador debe pasar una codificación válida; la persistencia propia
    /// comprueba antes que el valor sea finito.
    #[must_use]
    pub const fn from_bits(bits: u128) -> Self {
        Self {
            bits: bits & ((1_u128 << 80) - 1),
        }
    }

    /// Codificación x87 de 80 bits del valor (bits 0–79).
    #[must_use]
    pub const fn to_bits(self) -> u128 {
        self.bits
    }

    const fn from_parts(sign: bool, biased_exp: u16, mantissa: u64) -> Self {
        let sign_part = if sign { SIGN_BIT } else { 0 };
        Self::from_bits(
            sign_part | ((biased_exp as u128) << 64) | (mantissa as u128 & MANTISSA_MASK),
        )
    }

    fn biased_exponent(self) -> u16 {
        ((self.bits >> 64) & 0x7fff) as u16
    }

    fn mantissa(self) -> u64 {
        self.bits as u64
    }

    /// Signo almacenado, incluido el de un cero negativo.
    #[must_use]
    pub const fn is_sign_negative(self) -> bool {
        self.bits & SIGN_BIT != 0
    }

    /// Indica si es ±0.
    #[must_use]
    pub fn is_zero(self) -> bool {
        self.mantissa() == 0 && self.biased_exponent() == 0
    }

    /// Indica si es un infinito x87.
    #[must_use]
    pub fn is_infinite(self) -> bool {
        self.biased_exponent() == 0x7fff && self.mantissa() == EXPLICIT_INTEGER
    }

    /// Indica si es un NaN x87.
    #[must_use]
    pub fn is_nan(self) -> bool {
        self.biased_exponent() == 0x7fff && self.mantissa() != EXPLICIT_INTEGER
    }

    /// Indica si es finito (normal, subnormal o cero).
    #[must_use]
    pub fn is_finite(self) -> bool {
        self.biased_exponent() != 0x7fff
    }

    /// Indica si es un número subnormal no nulo.
    #[must_use]
    pub fn is_subnormal(self) -> bool {
        self.biased_exponent() == 0 && self.mantissa() != 0
    }

    /// Indica si es un número normal.
    #[must_use]
    pub fn is_normal(self) -> bool {
        let biased = self.biased_exponent();
        biased != 0 && biased != 0x7fff && self.mantissa() & EXPLICIT_INTEGER != 0
    }

    /// Valor absoluto (limpia el bit de signo).
    #[must_use]
    pub const fn abs(self) -> Self {
        Self::from_bits(self.bits & !SIGN_BIT)
    }

    /// Cambia el signo (también sobre cero).
    #[must_use]
    pub const fn neg(self) -> Self {
        Self::from_bits(self.bits ^ SIGN_BIT)
    }

    /// Resta de signo sin tocar la magnitud.
    #[must_use]
    pub const fn copysign(self, sign_source: Self) -> Self {
        Self::from_bits((self.bits & !SIGN_BIT) | (sign_source.bits & SIGN_BIT))
    }

    /// Devuelve `(signo, exponente sin sesgo, mantisa)`.
    ///
    /// Para cero y subnormales devuelve el exponente mínimo normal `−16382`;
    /// el valor es en todos los casos `(−1)^signo × mantisa × 2^(exponente−63)`.
    #[must_use]
    pub fn parts(self) -> (bool, i32, u64) {
        let biased = self.biased_exponent();
        let exponent = if biased == 0 {
            MIN_NORMAL_EXP
        } else {
            i32::from(biased) - EXP_BIAS
        };
        (self.is_sign_negative(), exponent, self.mantissa())
    }

    /// Convierte a `f64` solo para pruebas o diagnóstico, nunca para evaluar.
    #[must_use]
    pub fn to_f64(self) -> f64 {
        let mut out = 0u64;
        let bits = self.bits;
        unsafe {
            asm!(
                "fld tbyte ptr [{input}]",
                "fstp qword ptr [{output}]",
                input = in(reg) &bits,
                output = in(reg) &mut out,
                options(nostack, preserves_flags)
            );
        }
        f64::from_bits(out)
    }

    /// Construye un Extended desde un `i64` exacto.
    #[must_use]
    pub fn from_i64(value: i64) -> Self {
        if value == 0 {
            return Self::ZERO;
        }
        let sign = value < 0;
        let magnitude = value.unsigned_abs();
        let leading = magnitude.leading_zeros();
        let mantissa = magnitude << leading;
        let exponent = 63 - leading;
        Self::from_parts(sign, (exponent + EXP_BIAS as u32) as u16, mantissa)
    }

    /// Construye un Extended desde un `u64` exacto.
    #[must_use]
    pub fn from_u64(value: u64) -> Self {
        if value == 0 {
            return Self::ZERO;
        }
        let leading = value.leading_zeros();
        let mantissa = value << leading;
        let exponent = 63 - leading;
        Self::from_parts(false, (exponent + EXP_BIAS as u32) as u16, mantissa)
    }

    pub(crate) fn x87_controls(truncate: bool) -> (u16, u16) {
        let mut current = 0u16;
        unsafe {
            asm!(
                "fnstcw word ptr [{ptr}]",
                ptr = in(reg) &mut current,
                options(nostack, preserves_flags)
            );
        }
        let mode = if truncate { 0x0f00 } else { 0x0300 };
        (current, (current & !0x0f00) | mode)
    }

    /// Suma redondeada al más cercano par con precisión extendida.
    #[must_use]
    pub fn add(self, rhs: Self) -> Self {
        let mut out = 0u128;
        let (saved, extended) = Self::x87_controls(false);
        unsafe {
            asm!("fldcw word ptr [{ptr}]", ptr = in(reg) &extended, options(nostack, preserves_flags));
            asm!(
                "fld tbyte ptr [{a}]",
                "fld tbyte ptr [{b}]",
                "faddp st(1), st",
                "fstp tbyte ptr [{out}]",
                a = in(reg) &self.bits,
                b = in(reg) &rhs.bits,
                out = in(reg) &mut out,
                options(nostack, preserves_flags)
            );
            asm!("fldcw word ptr [{ptr}]", ptr = in(reg) &saved, options(nostack, preserves_flags));
        }
        Self::from_bits(out)
    }

    /// Resta redondeada al más cercano par con precisión extendida.
    #[must_use]
    pub fn sub(self, rhs: Self) -> Self {
        let mut out = 0u128;
        let (saved, extended) = Self::x87_controls(false);
        unsafe {
            asm!("fldcw word ptr [{ptr}]", ptr = in(reg) &extended, options(nostack, preserves_flags));
            asm!(
                "fld tbyte ptr [{a}]",
                "fld tbyte ptr [{b}]",
                "fsubp st(1), st",
                "fstp tbyte ptr [{out}]",
                a = in(reg) &self.bits,
                b = in(reg) &rhs.bits,
                out = in(reg) &mut out,
                options(nostack, preserves_flags)
            );
            asm!("fldcw word ptr [{ptr}]", ptr = in(reg) &saved, options(nostack, preserves_flags));
        }
        Self::from_bits(out)
    }

    /// Multiplicación redondeada al más cercano par con precisión extendida.
    #[must_use]
    pub fn mul(self, rhs: Self) -> Self {
        let mut out = 0u128;
        let (saved, extended) = Self::x87_controls(false);
        unsafe {
            asm!("fldcw word ptr [{ptr}]", ptr = in(reg) &extended, options(nostack, preserves_flags));
            asm!(
                "fld tbyte ptr [{a}]",
                "fld tbyte ptr [{b}]",
                "fmulp st(1), st",
                "fstp tbyte ptr [{out}]",
                a = in(reg) &self.bits,
                b = in(reg) &rhs.bits,
                out = in(reg) &mut out,
                options(nostack, preserves_flags)
            );
            asm!("fldcw word ptr [{ptr}]", ptr = in(reg) &saved, options(nostack, preserves_flags));
        }
        Self::from_bits(out)
    }

    /// División redondeada al más cercano par con precisión extendida.
    #[must_use]
    pub fn div(self, rhs: Self) -> Self {
        let mut out = 0u128;
        let (saved, extended) = Self::x87_controls(false);
        unsafe {
            asm!("fldcw word ptr [{ptr}]", ptr = in(reg) &extended, options(nostack, preserves_flags));
            asm!(
                "fld tbyte ptr [{a}]",
                "fld tbyte ptr [{b}]",
                "fdivp st(1), st",
                "fstp tbyte ptr [{out}]",
                a = in(reg) &self.bits,
                b = in(reg) &rhs.bits,
                out = in(reg) &mut out,
                options(nostack, preserves_flags)
            );
            asm!("fldcw word ptr [{ptr}]", ptr = in(reg) &saved, options(nostack, preserves_flags));
        }
        Self::from_bits(out)
    }

    /// Raíz cuadrada x87 correctamente redondeada con precisión extendida.
    #[must_use]
    pub fn sqrt(self) -> Self {
        let mut out = 0u128;
        let (saved, extended) = Self::x87_controls(false);
        unsafe {
            asm!("fldcw word ptr [{ptr}]", ptr = in(reg) &extended, options(nostack, preserves_flags));
            asm!(
                "fld tbyte ptr [{a}]",
                "fsqrt",
                "fstp tbyte ptr [{out}]",
                a = in(reg) &self.bits,
                out = in(reg) &mut out,
                options(nostack, preserves_flags)
            );
            asm!("fldcw word ptr [{ptr}]", ptr = in(reg) &saved, options(nostack, preserves_flags));
        }
        Self::from_bits(out)
    }

    /// Resto binario exacto (`FPREM`): el signo sigue al dividendo.
    #[must_use]
    pub fn remainder(self, rhs: Self) -> Self {
        let mut out = 0u128;
        let (saved, extended) = Self::x87_controls(false);
        unsafe {
            asm!("fldcw word ptr [{ptr}]", ptr = in(reg) &extended, options(nostack, preserves_flags));
            asm!(
                "fld tbyte ptr [{b}]",
                "fld tbyte ptr [{a}]",
                "2:",
                "fprem",
                "fnstsw ax",
                "test ah, 4",
                "jnz 2b",
                "fstp tbyte ptr [{out}]",
                "fstp st(0)",
                a = in(reg) &self.bits,
                b = in(reg) &rhs.bits,
                out = in(reg) &mut out,
                out("ax") _,
                options(nostack)
            );
            asm!("fldcw word ptr [{ptr}]", ptr = in(reg) &saved, options(nostack, preserves_flags));
        }
        Self::from_bits(out)
    }

    /// Redondea a entero según el modo actual de redondeo de x87.
    fn round_integer(self, truncate: bool) -> Self {
        let mut out = 0u128;
        let (saved, mode) = Self::x87_controls(truncate);
        unsafe {
            asm!("fldcw word ptr [{ptr}]", ptr = in(reg) &mode, options(nostack, preserves_flags));
            asm!(
                "fld tbyte ptr [{a}]",
                "frndint",
                "fstp tbyte ptr [{out}]",
                a = in(reg) &self.bits,
                out = in(reg) &mut out,
                options(nostack, preserves_flags)
            );
            asm!("fldcw word ptr [{ptr}]", ptr = in(reg) &saved, options(nostack, preserves_flags));
        }
        Self::from_bits(out)
    }

    pub(crate) fn trunc_integer(self) -> Self {
        self.round_integer(true)
    }

    pub(crate) fn nearest_integer(self) -> Self {
        self.round_integer(false)
    }

    /// Orden total para valores no NaN (los infinitos se ordenan normalmente).
    pub(crate) fn total_cmp(self, other: Self) -> Ordering {
        debug_assert!(!self.is_nan() && !other.is_nan());
        if self.is_zero() && other.is_zero() {
            return Ordering::Equal;
        }
        let sign_a = self.is_sign_negative();
        let sign_b = other.is_sign_negative();
        if sign_a != sign_b {
            return if sign_a {
                Ordering::Less
            } else {
                Ordering::Greater
            };
        }
        let magnitude_a = self.bits & !SIGN_BIT;
        let magnitude_b = other.bits & !SIGN_BIT;
        let ordering = magnitude_a.cmp(&magnitude_b);
        if sign_a {
            ordering.reverse()
        } else {
            ordering
        }
    }

    /// Indica si el valor finito es un entero exacto.
    #[must_use]
    pub fn is_integer(self) -> bool {
        self.is_finite() && (self.is_zero() || self.trunc_integer() == self)
    }

    /// Convierte un entero exacto al rango de `i64`, si cabe.
    #[must_use]
    pub fn to_i64_exact(self) -> Option<i64> {
        if !self.is_finite() {
            return None;
        }
        if self.is_zero() {
            return Some(0);
        }
        if self != self.trunc_integer() {
            return None;
        }
        let (negative, exponent, mantissa) = self.parts();
        if exponent < 0 {
            return None;
        }
        let magnitude = if exponent >= 63 {
            let shift = u32::try_from(exponent - 63).ok()?;
            if shift >= 65 {
                return None;
            }
            u128::from(mantissa) << shift
        } else {
            u128::from(mantissa) >> (63 - exponent)
        };
        if negative {
            match magnitude.cmp(&(1u128 << 63)) {
                Ordering::Equal => Some(i64::MIN),
                Ordering::Less => Some(-(magnitude as i64)),
                Ordering::Greater => None,
            }
        } else if magnitude <= i64::MAX as u128 {
            Some(magnitude as i64)
        } else {
            None
        }
    }

    /// Convierte un `Extended` exacto al rango de `u64`, si cabe.
    #[must_use]
    pub fn to_u64_exact(self) -> Option<u64> {
        if self.is_sign_negative() {
            return self.is_zero().then_some(0);
        }
        if !self.is_finite() {
            return None;
        }
        if self.is_zero() {
            return Some(0);
        }
        if self != self.trunc_integer() {
            return None;
        }
        let (_, exponent, mantissa) = self.parts();
        if exponent < 0 {
            return None;
        }
        let magnitude = if exponent >= 63 {
            let shift = u32::try_from(exponent - 63).ok()?;
            if shift >= 65 {
                return None;
            }
            u128::from(mantissa) << shift
        } else {
            u128::from(mantissa) >> (63 - exponent)
        };
        u64::try_from(magnitude).ok()
    }

    /// Construye un Extended desde el texto decimal ya normalizado del lexer.
    ///
    /// Convierte el decimal exacto al Extended más cercano, con empate al par,
    /// usando aritmética entera grande. No pasa por `f64`.
    /// Convierte un literal decimal (punto o coma, exponente opcional) al
    /// Extended más cercano con empate al par, sin pasar por `f64`.
    ///
    /// # Errors
    ///
    /// Devuelve `Syntax` si el texto no es un literal decimal bien formado, y
    /// `NumberOutOfRange` si excede el máximo finito de Extended o su
    /// exponente no se puede representar.
    pub fn from_decimal(input: &str) -> Result<Self, EvalError> {
        fn overflow() -> EvalError {
            EvalError::inline(ErrorKind::NumberOutOfRange)
        }
        fn syntax(detail: &'static str) -> EvalError {
            EvalError::inline(ErrorKind::Syntax).with_detail(detail)
        }
        let (negative, unsigned) = match input.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, input),
        };
        if unsigned.is_empty() {
            return Err(syntax("falta el número"));
        }
        let (unsigned, exponent_text) = match unsigned.find(['e', 'E']) {
            Some(index) => (&unsigned[..index], Some(&unsigned[index + 1..])),
            None => (unsigned, None),
        };
        if unsigned.contains(['e', 'E']) {
            return Err(syntax("más de un exponente"));
        }
        let exponent: i64 = match exponent_text {
            Some(text) => {
                let digits = text.strip_prefix(['+', '-']).unwrap_or(text);
                if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
                    return Err(syntax("exponente no válido"));
                }
                text.parse().map_err(|_| overflow())?
            }
            None => 0,
        };
        let (integer, fraction) = match unsigned.split_once(['.', ',']) {
            Some((integer, fraction)) => (integer, fraction),
            None => (unsigned, ""),
        };
        if fraction.contains(['.', ','])
            || !integer.bytes().all(|byte| byte.is_ascii_digit())
            || !fraction.bytes().all(|byte| byte.is_ascii_digit())
            || (integer.is_empty() && fraction.is_empty())
            || unsigned.ends_with(['.', ','])
        {
            return Err(syntax("mantisa no válida"));
        }
        let fraction_len = i64::try_from(fraction.len()).map_err(|_| overflow())?;
        let mut digits = String::with_capacity(integer.len() + fraction.len());
        digits.push_str(integer);
        digits.push_str(fraction);
        let coefficient = Big::from_decimal_digits(&digits);
        if coefficient.is_zero() {
            return Ok(Self::from_parts(negative, 0, 0));
        }
        let decimal_exponent = exponent.checked_sub(fraction_len).ok_or_else(overflow)?;
        if decimal_exponent > 6_000 {
            return Err(overflow());
        }
        if decimal_exponent < -6_500 {
            return Ok(Self::from_parts(negative, 0, 0));
        }

        let (numerator, denominator, shift2) = if decimal_exponent >= 0 {
            let power = u32::try_from(decimal_exponent).map_err(|_| overflow())?;
            (
                coefficient.mul(&Big::pow_small(5, power)),
                Big::from_u64(1),
                i32::try_from(decimal_exponent).map_err(|_| overflow())?,
            )
        } else {
            let power = u32::try_from(-decimal_exponent).map_err(|_| overflow())?;
            (
                coefficient,
                Big::pow_small(5, power),
                i32::try_from(decimal_exponent).map_err(|_| overflow())?,
            )
        };

        let ratio_exponent = floor_log2_ratio(&numerator, &denominator);
        let binary_exponent = ratio_exponent.checked_add(shift2).ok_or_else(overflow)?;
        if binary_exponent > MAX_NORMAL_EXP {
            return Err(overflow());
        }

        if binary_exponent >= MIN_NORMAL_EXP {
            let scale = i64::from(shift2) - i64::from(binary_exponent) + 63;
            let (scaled_num, scaled_den) = scale_ratio(&numerator, &denominator, scale);
            let (mut quotient, remainder) =
                scaled_num.div_rem_u64(&scaled_den).ok_or_else(overflow)?;
            let mut exponent = binary_exponent;
            if should_round_up(quotient, &remainder, &scaled_den) {
                let (next, overflowed) = quotient.overflowing_add(1);
                if overflowed {
                    quotient = EXPLICIT_INTEGER;
                    exponent += 1;
                } else {
                    quotient = next;
                }
            }
            if exponent > MAX_NORMAL_EXP {
                return Err(overflow());
            }
            let biased = u16::try_from(exponent + EXP_BIAS).map_err(|_| overflow())?;
            Ok(Self::from_parts(negative, biased, quotient))
        } else {
            let scale = i64::from(shift2) + 16_445;
            let (scaled_num, scaled_den) = scale_ratio(&numerator, &denominator, scale);
            let (mut quotient, remainder) =
                scaled_num.div_rem_u64(&scaled_den).ok_or_else(overflow)?;
            if should_round_up(quotient, &remainder, &scaled_den) {
                quotient = quotient.checked_add(1).ok_or_else(overflow)?;
            }
            if quotient == 0 {
                Ok(Self::from_parts(negative, 0, 0))
            } else if quotient >= EXPLICIT_INTEGER {
                Ok(Self::from_parts(negative, 1, EXPLICIT_INTEGER))
            } else {
                Ok(Self::from_parts(negative, 0, quotient))
            }
        }
    }
}

fn floor_log2_ratio(numerator: &Big, denominator: &Big) -> i32 {
    let difference = numerator.bit_len() as i64 - denominator.bit_len() as i64;
    let difference_i32 = i32::try_from(difference).expect("diferencia de bits fuera de rango");
    if difference >= 0 {
        let shift = usize::try_from(difference).expect("turno no negativo");
        if numerator >= &denominator.shl_bits(shift) {
            difference_i32
        } else {
            difference_i32 - 1
        }
    } else {
        let shift = usize::try_from(-difference).expect("turno no negativo");
        if &numerator.shl_bits(shift) >= denominator {
            difference_i32
        } else {
            difference_i32 - 1
        }
    }
}

fn scale_ratio(numerator: &Big, denominator: &Big, scale: i64) -> (Big, Big) {
    if scale >= 0 {
        (
            numerator.shl_bits(usize::try_from(scale).expect("escala positiva")),
            denominator.clone(),
        )
    } else {
        (
            numerator.clone(),
            denominator.shl_bits(usize::try_from(-scale).expect("escala negativa")),
        )
    }
}

fn should_round_up(quotient: u64, remainder: &Big, denominator: &Big) -> bool {
    let twice = remainder.add(remainder);
    match twice.cmp(denominator) {
        Ordering::Greater => true,
        Ordering::Equal => quotient & 1 == 1,
        Ordering::Less => false,
    }
}

#[cfg(test)]
mod tests {
    use super::Extended;

    #[test]
    fn decimal_is_rounded_without_passing_through_f64() {
        let sqrt_two = Extended::from_decimal("1.41421356237309504880168872420969807857").unwrap();
        let residual = sqrt_two.mul(sqrt_two).sub(Extended::from_i64(2));
        assert_eq!(
            crate::format::format_value(residual, crate::format::Presentation::default()).unwrap(),
            "-1.0842021724855E-19"
        );
    }

    #[test]
    fn x87_uses_full_extended_precision() {
        let root = Extended::from_i64(2).sqrt();
        let residual = root.mul(root).sub(Extended::from_i64(2));
        assert_eq!(root.parts().2, 0xb504_f333_f9de_6484);
        assert_eq!(residual.bits, 0xbfc0_8000_0000_0000_0000);
    }

    #[test]
    fn integer_extraction_is_checked() {
        assert_eq!(
            Extended::from_decimal("42").unwrap().to_i64_exact(),
            Some(42)
        );
        assert_eq!(Extended::from_decimal("42.5").unwrap().to_i64_exact(), None);
        assert_eq!(
            Extended::from_decimal("-9223372036854775808")
                .unwrap()
                .to_i64_exact(),
            Some(i64::MIN)
        );
        assert_eq!(
            Extended::from_decimal("9223372036854775808")
                .unwrap()
                .to_i64_exact(),
            None
        );
    }
}
