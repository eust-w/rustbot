//! Numbers as people write them. All arithmetic is on fractions, so 0.1 + 0.2 is 0.3.

use std::sync::LazyLock;

use num_bigint::BigInt;
use num_integer::Integer;
use num_traits::{One, Signed, ToPrimitive, Zero};
use pyrt::text::decimal_value;

use crate::re::Re;

pub type Number = num_rational::BigRational;

/// A number in digits or in Chinese, as a piece of a pattern.
pub const NUM: &str = r"(?:\d[\d.]*[十百千万亿]*|[零〇一二两三四五六七八九十百千万亿]+(?:点[零〇一二三四五六七八九]+[万亿]?)?)";

pub fn int(n: i64) -> Number {
    Number::from(BigInt::from(n))
}

pub fn ratio(top: i64, below: i64) -> Number {
    Number::new(top.into(), below.into())
}

fn digit(c: char) -> Option<i64> {
    match c {
        '〇' => Some(0),
        '两' | '俩' => Some(2),
        c => "零一二三四五六七八九".chars().position(|d| d == c).map(|i| i as i64),
    }
}

fn unit(c: char) -> Option<i64> {
    Some(match c {
        '十' => 10,
        '百' => 100,
        '千' => 1000,
        '万' => 10_000,
        '亿' => 100_000_000,
        _ => return None,
    })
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

/// 「三千五」「两万五千」「3.5万」「二零二六」 as a number; None for anything else.
pub fn to_number(text: &str) -> Option<Number> {
    let text = text.trim();
    if text == "半" {
        return Some(ratio(1, 2));
    }
    re!("%s", NUM).full(text)?;
    if let Some(m) = re!("([零〇一二两三四五六七八九十百千万亿]+)点([零〇一二三四五六七八九]+)([万亿]?)").full(text)
    {
        let digits: String = m.str(2).chars().filter_map(digit).map(|d| d.to_string()).collect();
        let part = decimal(&format!("0.{digits}"))?;
        let times = m.str(3).chars().next().and_then(unit).unwrap_or(1);
        return Some((to_number(m.str(1))? + part) * int(times));
    }
    let zero = Number::zero;
    let (mut total, mut section) = (zero(), zero());
    let mut number: Option<Number> = None;
    // The last unit read; 0 once a 零 or a figure in digits follows it.
    let mut last = 0;
    for m in re!(r"\d+(?:\.\d+)?|[^\d.]").find_all(text) {
        let token = m.text();
        let c = token.chars().next()?;
        if let Some(size) = unit(c) {
            last = size;
            if size >= 10_000 {
                // 「三亿五千万」: the 万 is for the 五千 only. 「三万亿」: the 亿 is for all before it.
                let high = if size == 10_000 && total >= int(100_000_000) { total.clone() } else { zero() };
                let low = &total - &high + &section + number.take().unwrap_or_else(zero);
                total = high + if low.is_zero() { Number::one() } else { low } * int(size);
                section = zero();
            } else {
                section += number.take().unwrap_or_else(Number::one) * int(size);
            }
        } else if let Some(d) = digit(c) {
            if d == 0 {
                last = 0; // 一百零五: the 五 is not fifty, as it is in 一百五
            }
            number = Some(number.map_or(int(d), |n| n * int(10) + int(d)));
        } else {
            number = Some(decimal(token)?);
            last = 0;
        }
    }
    let number = number.unwrap_or_else(zero);
    let shortened = last >= 100 && number > zero() && number < int(10); // 一百五 = 150，两万五 = 25000
    let number = if shortened { (number * ratio(last, 10)).floor() } else { number };
    Some(total + section + number)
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

/// A number to show: integers as they are, short decimals in full, the rest to 4 places with 「约」.
pub fn show(n: &Number) -> String {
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
        return format!("约 {}", pyrt::ext::format_spec(&pyrt::value::Value::Float(value), ".3g").unwrap_or_default());
    }
    format!("约 {}", trim(format!("{value:.4}")))
}

/// Every number in the text replaced by what `with` makes of it.
pub fn replace_numbers(text: &str, with: impl Fn(&Number) -> String) -> String {
    let all: &Re = re!("%s", NUM);
    all.replace(text, |m| to_number(m.text()).map_or_else(|| m.text().to_string(), |n| with(&n)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_are_read_as_people_write_them() {
        let cases = [
            ("三千五", 3500),
            ("一百零五", 105),
            ("一百五", 150),
            ("两万五千", 25000),
            ("两万五", 25000),
            ("十二", 12),
            ("二零二六", 2026),
            ("3.5万", 35000),
            ("一亿", 100_000_000),
            ("三点五万", 35000),
            ("一万零三十", 10030),
            ("二十", 20),
            ("0", 0),
            ("三亿五千万", 350_000_000),
        ];
        for (word, value) in cases {
            assert_eq!(to_number(word), Some(int(value)), "{word}");
        }
        assert_eq!(to_number("一点五"), Some(ratio(3, 2)));
        assert_eq!(to_number("苹果"), None);
    }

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
            (ratio(10, 3), "约 3.3333"),
            (ratio(1, 30000), "约 3.33e-05"),
            (ratio(-1, 4), "-0.25"),
        ] {
            assert_eq!(show(&n), shown);
        }
    }
}
