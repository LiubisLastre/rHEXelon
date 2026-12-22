//! Funciones trascendentes sobre Extended, apoyadas en las instrucciones x87.
//!
//! Se fija explícitamente precisión extendida (64 bits) y redondeo al par
//! durante cada operación, porque la palabra de control por defecto de Windows
//! puede dejar x87 en precisión doble.

#![allow(clippy::borrow_as_ptr)]

use crate::extended::Extended;
use core::arch::asm;
use std::sync::LazyLock;

static PI: LazyLock<Extended> =
    LazyLock::new(|| decimal("3.1415926535897932384626433832795028841971693993751"));
static LOG2E: LazyLock<Extended> =
    LazyLock::new(|| decimal("1.442695040888963407359924681001892137426645954153"));
static ONE_HUNDRED_MILLION: LazyLock<Extended> = LazyLock::new(|| Extended::from_i64(100_000_000));
static ONE_EIGHTY: LazyLock<Extended> = LazyLock::new(|| Extended::from_i64(180));
static TWO_HUNDRED: LazyLock<Extended> = LazyLock::new(|| Extended::from_i64(200));

/// Constante π redondeada a Extended.
pub(crate) fn pi() -> Extended {
    *PI
}

fn decimal(text: &str) -> Extended {
    Extended::from_decimal(text).expect("constante decimal interna válida")
}

fn x87_begin() -> (u16, u16) {
    Extended::x87_controls(false)
}

fn x87_restore(saved: u16) {
    unsafe {
        asm!("fldcw word ptr [{ptr}]", ptr = in(reg) &saved, options(nostack, preserves_flags));
    }
}

/// `ln(x)` para `x > 0`, calculado con `FYL2X` y el logaritmo natural de 2.
pub(crate) fn ln(value: Extended) -> Extended {
    let mut out = 0u128;
    let (saved, extended) = x87_begin();
    unsafe {
        asm!("fldcw word ptr [{ptr}]", ptr = in(reg) &extended, options(nostack, preserves_flags));
        asm!(
            "fldln2",
            "fld tbyte ptr [{a}]",
            "fyl2x",
            "fstp tbyte ptr [{out}]",
            a = in(reg) &value,
            out = in(reg) &mut out,
            options(nostack, preserves_flags)
        );
        x87_restore(saved);
    }
    Extended::from_bits(out)
}

/// `log2(x)` para `x > 0`.
pub(crate) fn log2(value: Extended) -> Extended {
    let mut out = 0u128;
    let one = Extended::ONE;
    let (saved, extended) = x87_begin();
    unsafe {
        asm!("fldcw word ptr [{ptr}]", ptr = in(reg) &extended, options(nostack, preserves_flags));
        asm!(
            "fld tbyte ptr [{one}]",
            "fld tbyte ptr [{a}]",
            "fyl2x",
            "fstp tbyte ptr [{out}]",
            one = in(reg) &one,
            a = in(reg) &value,
            out = in(reg) &mut out,
            options(nostack, preserves_flags)
        );
        x87_restore(saved);
    }
    Extended::from_bits(out)
}

/// `log10(x)` para `x > 0`.
pub(crate) fn log10(value: Extended) -> Extended {
    let mut out = 0u128;
    let (saved, extended) = x87_begin();
    unsafe {
        asm!("fldcw word ptr [{ptr}]", ptr = in(reg) &extended, options(nostack, preserves_flags));
        asm!(
            "fldlg2",
            "fld tbyte ptr [{a}]",
            "fyl2x",
            "fstp tbyte ptr [{out}]",
            a = in(reg) &value,
            out = in(reg) &mut out,
            options(nostack, preserves_flags)
        );
        x87_restore(saved);
    }
    Extended::from_bits(out)
}

/// `exp(x)` con reducción `x = (n + f)·ln 2`, `F2XM1` y `FSCALE`.
pub(crate) fn exp(value: Extended) -> Extended {
    if value.is_zero() {
        return Extended::ONE;
    }
    if value < Extended::from_i64(-12_000) {
        return Extended::ZERO;
    }
    let y = value.mul(*LOG2E);
    if !y.is_finite() {
        return if y.is_sign_negative() {
            Extended::ZERO
        } else {
            Extended::from_bits(0x7fff_8000_0000_0000_0000)
        };
    }
    let integer_part = y.nearest_integer();
    let fraction = y.sub(integer_part);
    let mut fraction_power = 0u128;
    let (saved, extended) = x87_begin();
    unsafe {
        asm!("fldcw word ptr [{ptr}]", ptr = in(reg) &extended, options(nostack, preserves_flags));
        asm!(
            "fld tbyte ptr [{a}]",
            "f2xm1",
            "fld1",
            "faddp st(1), st",
            "fstp tbyte ptr [{out}]",
            a = in(reg) &fraction,
            out = in(reg) &mut fraction_power,
            options(nostack, preserves_flags)
        );
        x87_restore(saved);
    }
    let fraction_power = Extended::from_bits(fraction_power);
    let mut out = 0u128;
    let (saved, extended) = x87_begin();
    unsafe {
        asm!("fldcw word ptr [{ptr}]", ptr = in(reg) &extended, options(nostack, preserves_flags));
        asm!(
            "fld tbyte ptr [{n}]",
            "fld tbyte ptr [{a}]",
            "fscale",
            "fstp tbyte ptr [{out}]",
            "fstp st(0)",
            a = in(reg) &fraction_power,
            n = in(reg) &integer_part,
            out = in(reg) &mut out,
            options(nostack, preserves_flags)
        );
        x87_restore(saved);
    }
    Extended::from_bits(out)
}

fn radians(value: Extended, unit: crate::format::AngleUnit) -> Extended {
    match unit {
        crate::format::AngleUnit::Radians => value,
        crate::format::AngleUnit::Degrees => value.mul(*PI).div(*ONE_EIGHTY),
        crate::format::AngleUnit::Gradians => value.mul(*PI).div(*TWO_HUNDRED),
    }
}

fn quantize_eight_decimals(value: Extended) -> Extended {
    value
        .mul(*ONE_HUNDRED_MILLION)
        .nearest_integer()
        .div(*ONE_HUNDRED_MILLION)
}

/// `sin(angle)` con el redondeo interno a 8 decimales observado.
pub(crate) fn sin(value: Extended, unit: crate::format::AngleUnit) -> Extended {
    let argument = radians(value, unit);
    let mut out = 0u128;
    let (saved, extended) = x87_begin();
    unsafe {
        asm!("fldcw word ptr [{ptr}]", ptr = in(reg) &extended, options(nostack, preserves_flags));
        asm!(
            "fld tbyte ptr [{a}]",
            "fsin",
            "fstp tbyte ptr [{out}]",
            a = in(reg) &argument,
            out = in(reg) &mut out,
            options(nostack, preserves_flags)
        );
        x87_restore(saved);
    }
    quantize_eight_decimals(Extended::from_bits(out))
}

/// `cos(angle)` con el redondeo interno a 8 decimales observado.
pub(crate) fn cos(value: Extended, unit: crate::format::AngleUnit) -> Extended {
    let argument = radians(value, unit);
    let mut out = 0u128;
    let (saved, extended) = x87_begin();
    unsafe {
        asm!("fldcw word ptr [{ptr}]", ptr = in(reg) &extended, options(nostack, preserves_flags));
        asm!(
            "fld tbyte ptr [{a}]",
            "fcos",
            "fstp tbyte ptr [{out}]",
            a = in(reg) &argument,
            out = in(reg) &mut out,
            options(nostack, preserves_flags)
        );
        x87_restore(saved);
    }
    quantize_eight_decimals(Extended::from_bits(out))
}

/// `tan(angle)`; devuelve NaN cuando el coseno cuantizado a 8 decimales es 0.
pub(crate) fn tan(value: Extended, unit: crate::format::AngleUnit) -> Extended {
    if cos(value, unit).is_zero() {
        return Extended::from_bits(0x7fff_c000_0000_0000_0000);
    }
    let argument = radians(value, unit);
    let mut out = 0u128;
    let (saved, extended) = x87_begin();
    unsafe {
        asm!("fldcw word ptr [{ptr}]", ptr = in(reg) &extended, options(nostack, preserves_flags));
        asm!(
            "fld tbyte ptr [{a}]",
            "fptan",
            "fstp st(0)",
            "fstp tbyte ptr [{out}]",
            a = in(reg) &argument,
            out = in(reg) &mut out,
            options(nostack, preserves_flags)
        );
        x87_restore(saved);
    }
    quantize_eight_decimals(Extended::from_bits(out))
}

pub(crate) fn from_radians(value: Extended, unit: crate::format::AngleUnit) -> Extended {
    match unit {
        crate::format::AngleUnit::Radians => value,
        crate::format::AngleUnit::Degrees => value.mul(*ONE_EIGHTY).div(*PI),
        crate::format::AngleUnit::Gradians => value.mul(*TWO_HUNDRED).div(*PI),
    }
}

fn arctangent_pair(y: Extended, x: Extended) -> Extended {
    let mut out = 0u128;
    let (saved, extended) = x87_begin();
    unsafe {
        asm!("fldcw word ptr [{ptr}]", ptr = in(reg) &extended, options(nostack, preserves_flags));
        asm!(
            "fld tbyte ptr [{y}]",
            "fld tbyte ptr [{x}]",
            "fpatan",
            "fstp tbyte ptr [{out}]",
            x = in(reg) &x,
            y = in(reg) &y,
            out = in(reg) &mut out,
            options(nostack, preserves_flags)
        );
        x87_restore(saved);
    }
    Extended::from_bits(out)
}

/// `atan2(y; x)` en radianes.
pub(crate) fn atan2(y: Extended, x: Extended) -> Extended {
    arctangent_pair(y, x)
}

pub(crate) fn asin(value: Extended, unit: crate::format::AngleUnit) -> Extended {
    let one = Extended::ONE;
    let root = one.sub(value.mul(value)).sqrt();
    from_radians(arctangent_pair(value, root), unit)
}

pub(crate) fn acos(value: Extended, unit: crate::format::AngleUnit) -> Extended {
    let one = Extended::ONE;
    let root = one.sub(value.mul(value)).sqrt();
    from_radians(arctangent_pair(root, value), unit)
}

pub(crate) fn atan(value: Extended, unit: crate::format::AngleUnit) -> Extended {
    from_radians(arctangent_pair(value, Extended::ONE), unit)
}

pub(crate) fn sinh(value: Extended) -> Extended {
    let positive = exp(value);
    let negative = Extended::ONE.div(positive);
    positive.sub(negative).div(Extended::from_i64(2))
}

pub(crate) fn cosh(value: Extended) -> Extended {
    let positive = exp(value);
    let negative = Extended::ONE.div(positive);
    positive.add(negative).div(Extended::from_i64(2))
}

pub(crate) fn tanh(value: Extended) -> Extended {
    let positive = exp(value);
    let negative = Extended::ONE.div(positive);
    positive.sub(negative).div(positive.add(negative))
}

/// `x^y` para `x > 0` o para exponente entero con base negativa.
pub(crate) fn power(base: Extended, exponent: Extended) -> Extended {
    if exponent.is_zero() {
        return Extended::ONE;
    }
    if exponent.is_integer() {
        return power_integer(base, exponent);
    }
    exp(exponent.mul(ln(base)))
}

fn power_integer(base: Extended, exponent: Extended) -> Extended {
    let Some(exponent_i64) = exponent.to_i64_exact() else {
        return non_integer_range_power(base, exponent);
    };
    let negative_exponent = exponent_i64 < 0;
    let mut remaining = exponent_i64.unsigned_abs();
    let mut factor = base;
    let mut result = Extended::ONE;
    while remaining != 0 {
        if remaining & 1 == 1 {
            result = result.mul(factor);
        }
        remaining >>= 1;
        if remaining != 0 {
            factor = factor.mul(factor);
        }
    }
    if negative_exponent {
        Extended::ONE.div(result)
    } else {
        result
    }
}

fn non_integer_range_power(base: Extended, exponent: Extended) -> Extended {
    let one = Extended::ONE;
    let minus_one = one.neg();
    if base == one {
        return one;
    }
    if base == minus_one {
        return one;
    }
    if exponent.is_sign_negative() {
        if base.abs() > one {
            Extended::ZERO
        } else {
            Extended::from_bits(0x7fff_8000_0000_0000_0000)
        }
    } else if base.abs() > one {
        Extended::from_bits(0x7fff_8000_0000_0000_0000)
    } else {
        Extended::ZERO
    }
}
