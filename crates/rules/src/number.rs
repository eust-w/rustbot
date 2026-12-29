//! Exact numbers. All arithmetic is on fractions, so 0.1 + 0.2 is 0.3.

use std::sync::LazyLock;

use num_bigint::BigInt;
use num_integer::Integer;
use num_traits::{One, Signed, ToPrimitive, Zero};
use pyrt::text::decimal_value;

pub type Number = num_rational::BigRational;

pub fn int(n: i64) -> Number {
    Number::from(BigInt::from(n))
}

pub fn ratio(top: i64, below: i64) -> Number {
    Number::new(top.into(), below.into())
}

/// Digits with an optional point, such as `3.14`. The digits may be of any script.
pub fn decimal(text: &str) -> Option<Number> {
    let (whole, part) = text.split_once('.').unwrap_or((text, ""));
    let mut top = BigInt::zero();
    for c in whole.chars().chain(part.chars()) {
        top = top * 10 + decimal_value(c)?;
    }
    Some(Number::new(top, BigInt::from(10).pow(part.chars().count() as u32)))
}

/// The nearest `f64`, ties to even; infinite when it is out of range.
pub fn float(n: &Number) -> f64 {
    let (top, below) = (n.numer().abs(), n.denom());
    if top.is_zero() {
        return 0.0;
    }
    // A quotient of at least 64 bits, its last bit set if anything was left over.
    let shift = 65 + below.bits() as i64 - top.bits() as i64;
    let (a, b) = if shift >= 0 { (top << shift, below.clone()) } else { (top, below << -shift) };
    let (quotient, rest) = a.div_rem(&b);
    let bits = quotient.to_u128().unwrap_or(0) | u128::from(!rest.is_zero());
    let value = bits as f64 * 2f64.powi(-shift as i32);
    if n.is_negative() {
        -value
    } else {
        value
    }
}

/// Rounded to so many decimals, ties to even.
pub fn round(n: &Number, places: u32) -> Number {
    let scale = Number::from(BigInt::from(10).pow(places));
    let scaled = n * &scale;
    let floor = scaled.floor();
    let up = match (&scaled - &floor).cmp(&ratio(1, 2)) {
        std::cmp::Ordering::Less => false,
        std::cmp::Ordering::Equal => floor.to_integer().is_odd(),
        std::cmp::Ordering::Greater => true,
    };
    (if up { floor + Number::one() } else { floor }) / scale
}

/// A number to show: integers as they are, short decimals in full, the rest to 4 places after
/// the word for "about".
pub fn show(n: &Number, about: &str) -> String {
    static BILLION: LazyLock<Number> = LazyLock::new(|| int(1_000_000_000));
    let trim = |s: String| s.trim_end_matches('0').trim_end_matches('.').to_string();
    if n.is_integer() {
        return n.to_integer().to_string();
    }
    let value = float(n);
    if round(n, 6) == *n {
        return if n.abs() < *BILLION { trim(format!("{value:.6}")) } else { pyrt::value::float_repr(value) };
    }
    if value.abs() < 0.001 {
        return format!("{about}{}", pyrt::ext::format_spec(&pyrt::value::Value::Float(value), ".3g").unwrap_or_default());
    }
    format!("{about}{}", trim(format!("{value:.4}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn floats_are_rounded_once() {
        for (n, value) in
            [(ratio(1, 3), 1.0 / 3.0), (ratio(-1, 10), -0.1), (ratio(i64::MAX, 7), i64::MAX as f64 / 7.0), (int(5), 5.0)]
        {
            assert_eq!(float(&n), value);
        }
    }

    #[test]
    fn shown_numbers_are_short_and_say_when_they_are_rounded() {
        for (n, shown) in [
            (int(8), "8"),
            (ratio(3, 10), "0.3"),
            (ratio(10, 3), "about 3.3333"),
            (ratio(1, 30000), "about 3.33e-05"),
            (ratio(-1, 4), "-0.25"),
        ] {
            assert_eq!(show(&n, "about "), shown);
        }
    }
}
