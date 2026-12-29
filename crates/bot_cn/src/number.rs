//! Numbers as people write them in Chinese.

use num_traits::{One, Zero};
pub use rules::number::{decimal, int, ratio, round, Number};

use crate::re::Re;

/// A number in digits or in Chinese, as a piece of a pattern.
pub const NUM: &str = r"(?:\d[\d.]*[十百千万亿]*|[零〇一二两三四五六七八九十百千万亿]+(?:点[零〇一二三四五六七八九]+[万亿]?)?)";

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

/// A number to show, with 「约」 when it is rounded.
pub fn show(n: &Number) -> String {
    rules::number::show(n, "约 ")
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
}
