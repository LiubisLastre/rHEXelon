//! Entero sin signo de precisión arbitraria, mínimo y propio del núcleo.
//!
//! Se usa solo para convertir decimal a Extended y de Extended a texto con
//! redondeo exacto. Las operaciones aritméticas del evaluador viven en x87.

#![allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]

use core::cmp::Ordering;

/// Entero no negativo en base 2³², con los limbos menos significativos primero.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Big {
    limbs: Vec<u32>,
}

impl Big {
    pub(crate) const fn zero() -> Self {
        Self { limbs: Vec::new() }
    }

    pub(crate) fn from_u64(value: u64) -> Self {
        let mut limbs = Vec::with_capacity(2);
        let low = value as u32;
        let high = (value >> 32) as u32;
        if low != 0 || high != 0 {
            limbs.push(low);
            if high != 0 {
                limbs.push(high);
            }
        }
        Self { limbs }
    }

    pub(crate) fn from_decimal_digits(digits: &str) -> Self {
        debug_assert!(digits.bytes().all(|byte| byte.is_ascii_digit()));
        let mut result = Self::zero();
        for chunk in digits.as_bytes().chunks(9) {
            let mut value = 0u32;
            let mut scale = 1u32;
            for &digit in chunk {
                value = value * 10 + u32::from(digit - b'0');
                scale *= 10;
            }
            result.mul_small(scale);
            result.add_small(value);
        }
        result
    }

    pub(crate) fn is_zero(&self) -> bool {
        self.limbs.is_empty()
    }

    pub(crate) fn is_odd(&self) -> bool {
        self.limbs.first().is_some_and(|limb| limb & 1 == 1)
    }

    fn normalize(&mut self) {
        while self.limbs.last() == Some(&0) {
            self.limbs.pop();
        }
    }

    fn add_limb_at(&mut self, index: usize, value: u32) {
        if value == 0 {
            return;
        }
        if self.limbs.len() <= index {
            self.limbs.resize(index + 1, 0);
        }
        let mut carry = u64::from(value);
        let mut at = index;
        while carry != 0 {
            if self.limbs.len() <= at {
                self.limbs.push(0);
            }
            let sum = u64::from(self.limbs[at]) + carry;
            self.limbs[at] = sum as u32;
            carry = sum >> 32;
            at += 1;
        }
    }

    pub(crate) fn add_small(&mut self, value: u32) {
        self.add_limb_at(0, value);
    }

    pub(crate) fn mul_small(&mut self, factor: u32) {
        if factor == 0 || self.is_zero() {
            self.limbs.clear();
            return;
        }
        let mut carry = 0u64;
        for limb in &mut self.limbs {
            let product = u64::from(*limb) * u64::from(factor) + carry;
            *limb = product as u32;
            carry = product >> 32;
        }
        if carry != 0 {
            self.limbs.push(carry as u32);
        }
    }

    pub(crate) fn add(&self, other: &Self) -> Self {
        let length = self.limbs.len().max(other.limbs.len());
        let mut limbs = Vec::with_capacity(length + 1);
        let mut carry = 0u64;
        for index in 0..length {
            let a = self.limbs.get(index).copied().unwrap_or(0);
            let b = other.limbs.get(index).copied().unwrap_or(0);
            let sum = u64::from(a) + u64::from(b) + carry;
            limbs.push(sum as u32);
            carry = sum >> 32;
        }
        if carry != 0 {
            limbs.push(carry as u32);
        }
        Self { limbs }
    }

    pub(crate) fn mul(&self, other: &Self) -> Self {
        if self.is_zero() || other.is_zero() {
            return Self::zero();
        }
        let mut limbs = vec![0u32; self.limbs.len() + other.limbs.len()];
        for (i, &a) in self.limbs.iter().enumerate() {
            let mut carry = 0u64;
            for (j, &b) in other.limbs.iter().enumerate() {
                let index = i + j;
                let product = u64::from(limbs[index]) + u64::from(a) * u64::from(b) + carry;
                limbs[index] = product as u32;
                carry = product >> 32;
            }
            let mut index = i + other.limbs.len();
            while carry != 0 {
                let sum = u64::from(limbs[index]) + carry;
                limbs[index] = sum as u32;
                carry = sum >> 32;
                index += 1;
                if index == limbs.len() && carry != 0 {
                    limbs.push(0);
                }
            }
        }
        let mut result = Self { limbs };
        result.normalize();
        result
    }

    pub(crate) fn pow_small(base: u32, mut exponent: u32) -> Self {
        let mut result = Self::from_u64(1);
        let mut power = Self::from_u64(u64::from(base));
        while exponent != 0 {
            if exponent & 1 == 1 {
                result = result.mul(&power);
            }
            exponent >>= 1;
            if exponent != 0 {
                power = power.mul(&power);
            }
        }
        result
    }

    pub(crate) fn pow10(exponent: u32) -> Self {
        Self::pow_small(5, exponent).shl_bits(exponent as usize)
    }

    pub(crate) fn shl_bits(&self, bits: usize) -> Self {
        if self.is_zero() || bits == 0 {
            return self.clone();
        }
        let word_shift = bits / 32;
        let bit_shift = bits % 32;
        let mut result = Self {
            limbs: vec![0u32; self.limbs.len() + word_shift + 1],
        };
        for (index, &limb) in self.limbs.iter().enumerate() {
            let target = index + word_shift;
            if bit_shift == 0 {
                result.limbs[target] = limb;
            } else {
                result.limbs[target] |= limb << bit_shift;
                result.limbs[target + 1] |= limb >> (32 - bit_shift);
            }
        }
        result.normalize();
        result
    }

    fn shr1_in_place(&mut self) {
        let mut carry = 0u32;
        for limb in self.limbs.iter_mut().rev() {
            let next_carry = (*limb & 1) << 31;
            *limb = (*limb >> 1) | carry;
            carry = next_carry;
        }
        self.normalize();
    }

    pub(crate) fn bit_len(&self) -> usize {
        self.limbs.last().map_or(0, |limb| {
            (self.limbs.len() - 1) * 32 + (32 - limb.leading_zeros() as usize)
        })
    }

    pub(crate) fn sub_assign(&mut self, other: &Self) {
        debug_assert!(*self >= *other);
        let mut borrow = 0i64;
        for index in 0..self.limbs.len() {
            let a = i64::from(self.limbs[index]);
            let b = i64::from(other.limbs.get(index).copied().unwrap_or(0));
            let mut difference = a - b - borrow;
            if difference < 0 {
                difference += 1i64 << 32;
                borrow = 1;
            } else {
                borrow = 0;
            }
            self.limbs[index] = difference as u32;
        }
        debug_assert_eq!(borrow, 0);
        self.normalize();
    }

    /// Cociente y resto cuando se sabe que el cociente cabe en `u64`.
    pub(crate) fn div_rem_u64(&self, divisor: &Self) -> Option<(u64, Self)> {
        debug_assert!(!divisor.is_zero());
        if self < divisor {
            return Some((0, self.clone()));
        }
        let shift = self.bit_len() - divisor.bit_len();
        if shift > 64 {
            return None;
        }
        if shift == 64 && self >= &divisor.shl_bits(64) {
            return None;
        }
        let mut remainder = self.clone();
        let mut aligned = divisor.shl_bits(shift);
        let mut quotient = 0u64;
        for bit in (0..=shift).rev() {
            if remainder >= aligned {
                remainder.sub_assign(&aligned);
                if bit == 64 {
                    return None;
                }
                quotient |= 1u64 << bit;
            }
            aligned.shr1_in_place();
        }
        Some((quotient, remainder))
    }

    /// Cociente y resto de precisión arbitraria (división binaria larga).
    pub(crate) fn div_rem(&self, divisor: &Self) -> (Self, Self) {
        debug_assert!(!divisor.is_zero());
        if self < divisor {
            return (Self::zero(), self.clone());
        }
        let shift = self.bit_len() - divisor.bit_len();
        let mut remainder = self.clone();
        let mut aligned = divisor.shl_bits(shift);
        let mut quotient = Self {
            limbs: vec![0u32; shift / 32 + 1],
        };
        for bit in (0..=shift).rev() {
            if remainder >= aligned {
                remainder.sub_assign(&aligned);
                quotient.limbs[bit / 32] |= 1u32 << (bit % 32);
            }
            aligned.shr1_in_place();
        }
        quotient.normalize();
        (quotient, remainder)
    }

    pub(crate) fn to_decimal_string(&self) -> String {
        const BASE: u64 = 1_000_000_000;
        if self.is_zero() {
            return "0".to_owned();
        }
        let mut work = self.clone();
        let mut chunks = Vec::new();
        while !work.is_zero() {
            let mut remainder = 0u64;
            for limb in work.limbs.iter_mut().rev() {
                let current = (remainder << 32) | u64::from(*limb);
                *limb = (current / BASE) as u32;
                remainder = current % BASE;
            }
            work.normalize();
            chunks.push(remainder as u32);
        }
        let mut output = String::new();
        if let Some(last) = chunks.pop() {
            output.push_str(&last.to_string());
        }
        while let Some(chunk) = chunks.pop() {
            use core::fmt::Write as _;
            let _ = write!(output, "{chunk:09}");
        }
        output
    }
}

impl Ord for Big {
    fn cmp(&self, other: &Self) -> Ordering {
        self.limbs
            .len()
            .cmp(&other.limbs.len())
            .then_with(|| self.limbs.iter().rev().cmp(other.limbs.iter().rev()))
    }
}

impl PartialOrd for Big {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[cfg(test)]
mod tests {
    use super::Big;

    #[test]
    fn decimal_and_binary_round_trip() {
        let number = Big::from_decimal_digits("1234567890123456789012345678901234567890");
        assert_eq!(
            number.to_decimal_string(),
            "1234567890123456789012345678901234567890"
        );
    }

    #[test]
    fn products_and_division() {
        let a = Big::from_decimal_digits("340282366920938463463374607431768211455");
        let b = Big::from_u64(1_000_000_007);
        let (quotient, remainder) = a.mul(&b).div_rem(&a);
        assert_eq!(quotient, b);
        assert!(remainder.is_zero());
        let (small, rest) = a.mul(&b).div_rem_u64(&a).unwrap();
        assert_eq!(small, 1_000_000_007);
        assert!(rest.is_zero());
    }
}
