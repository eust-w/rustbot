//! Numbers as people write them in Japanese: 三千五百, 3万5千, 二〇二六, 3.5億.

use num_traits::{One, Zero};
pub use rules::number::{decimal, int, ratio, round, Number};

use crate::re::Re;

/// A number, as a piece of a pattern.
pub const NUM: &str = r"(?:\d+(?:\.\d+)?(?:[十百千万億兆]+(?:\d+(?:\.\d+)?)?)*|[〇零一二三四五六七八九十百千万億兆]+(?:点[〇零一二三四五六七八九]+)?)";

fn digit(c: char) -> Option<i64> {
    match c {
        '零' => Some(0),
        c => "〇一二三四五六七八九".chars().position(|d| d == c).map(|i| i as i64),
    }
}

fn unit(c: char) -> Option<i64> {
    Some(match c {
        '十' => 10,
        '百' => 100,
        '千' => 1000,
        '万' => 10_000,
        '億' => 100_000_000,
        '兆' => 1_000_000_000_000,
        _ => return None,
    })
}

/// None for anything that is not a number from end to end.
pub fn to_number(text: &str) -> Option<Number> {
    re!("%s", NUM).full(text)?;
    if let Some((whole, part)) = text.split_once('点') {
        let digits: String = part.chars().filter_map(digit).map(|d| d.to_string()).collect();
        return Some(to_number(whole)? + decimal(&format!("0.{digits}"))?);
    }
    // 三億五千万: the 五千 waits in `section` for its 万.
    let (mut total, mut section, mut number) = (Number::zero(), Number::zero(), None::<Number>);
    for m in re!(r"\d+(?:\.\d+)?|\D").find_all(text) {
        let c = m.text().chars().next()?;
        if let Some(size) = unit(c) {
            if size < 10_000 {
                section += number.take().unwrap_or_else(Number::one) * int(size);
            } else {
                let count = section + number.take().unwrap_or_else(Number::zero);
                total += if count.is_zero() { Number::one() } else { count } * int(size);
                section = Number::zero();
            }
        } else if let Some(d) = digit(c) {
            number = Some(number.map_or(int(d), |n| n * int(10) + int(d)));
        } else {
            number = Some(decimal(m.text())?);
        }
    }
    Some(total + section + number.unwrap_or_else(Number::zero))
}

/// A number that fits a date or a count.
pub fn small(text: &str) -> Option<i64> {
    to_number(text).filter(Number::is_integer)?.to_integer().try_into().ok()
}

/// A number to show, with 約 when it is rounded.
pub fn show(n: &Number) -> String {
    rules::number::show(n, "約")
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
        for (word, value) in [
            ("三千五百", 3500),
            ("百五", 105),
            ("3万5千", 35_000),
            ("3.5万", 35_000),
            ("二〇二六", 2026),
            ("一億二千万", 120_000_000),
            ("1億2000万", 120_000_000),
            ("一万三十", 10_030),
            ("十二", 12),
            ("万", 10_000),
        ] {
            assert_eq!(to_number(word), Some(int(value)), "{word}");
        }
        assert_eq!(to_number("一点五"), Some(ratio(3, 2)));
        assert_eq!(to_number("りんご"), None);
    }
}
