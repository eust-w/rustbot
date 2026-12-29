//! The lunar calendar and the solar terms.
//!
//! The calendar is a table of the months of 1900–2100. The terms come from the sun's longitude by a
//! low-precision formula, good to about 0.01°, or a quarter of an hour.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use chrono::{Datelike, NaiveDate};

use crate::runtime::Fail;
use crate::text::data_lines;

const MONTHS: [&str; 12] = ["正", "二", "三", "四", "五", "六", "七", "八", "九", "十", "冬", "腊"];
/// From the spring equinox on, 15° apart.
pub const TERMS: [&str; 24] = [
    "春分", "清明", "谷雨", "立夏", "小满", "芒种", "夏至", "小暑", "大暑", "立秋", "处暑", "白露", "秋分", "寒露", "霜降",
    "立冬", "小雪", "大雪", "冬至", "小寒", "大寒", "立春", "雨水", "惊蛰",
];

struct Month {
    number: u32,
    leap: bool,
    days: i64,
}

pub struct Year {
    /// The Spring Festival.
    pub start: NaiveDate,
    months: Vec<Month>,
}

pub static YEARS: LazyLock<BTreeMap<i32, Year>> = LazyLock::new(|| {
    let read = |line: &str| {
        let mut parts = line.split_whitespace();
        let year = parts.next()?.parse().ok()?;
        let start: u32 = parts.next()?.parse().ok()?;
        let leap: usize = parts.next()?.parse().ok()?;
        let mut number = 0;
        let months = parts.next()?.bytes().enumerate().map(|(i, bit)| {
            let leap = leap != 0 && i == leap;
            number += u32::from(!leap);
            Month { number, leap, days: 29 + i64::from(bit == b'1') }
        });
        let months = months.collect();
        Some((year, Year { start: NaiveDate::from_ymd_opt(year, start / 100, start % 100)?, months }))
    };
    data_lines(include_str!("../data/lunar.txt")).map(|l| read(l).unwrap_or_else(|| panic!("lunar.txt: {l}"))).collect()
});

pub struct LunarDay {
    pub year: i32,
    month: u32,
    leap: bool,
    day: i64,
}

/// The lunar date of a day, within the table.
pub fn from_solar(day: NaiveDate) -> Option<LunarDay> {
    [day.year(), day.year() - 1].into_iter().find_map(|year| {
        let table = YEARS.get(&year).filter(|y| day >= y.start)?;
        let mut left = (day - table.start).num_days();
        for m in &table.months {
            if left < m.days {
                return Some(LunarDay { year, month: m.number, leap: m.leap, day: left + 1 });
            }
            left -= m.days;
        }
        None
    })
}

/// The day a lunar date (not in a leap month) falls on. Day 0 of month 12 is New Year's Eve.
pub fn to_solar(year: i32, month: u32, day: i64) -> Option<NaiveDate> {
    let table = YEARS.get(&year)?;
    let after = |days: i64| table.start.checked_add_signed(chrono::TimeDelta::days(days));
    if (month, day) == (12, 0) {
        return after(table.months.iter().map(|m| m.days).sum::<i64>() - 1);
    }
    let at = table.months.iter().position(|m| m.number == month && !m.leap)?;
    let passed: i64 = table.months[..at].iter().map(|m| m.days).sum();
    (1..=table.months[at].days).contains(&day).then(|| after(passed + day - 1))?
}

fn nth(text: &str, i: usize) -> char {
    text.chars().nth(i).unwrap_or_default()
}

fn day_name(day: i64) -> String {
    match day {
        ..=10 => format!("初{}", nth("一二三四五六七八九十", day as usize - 1)),
        20 => "二十".into(),
        30 => "三十".into(),
        _ => format!("{}{}", nth("十廿", day as usize / 10 - 1), nth("一二三四五六七八九", day as usize % 10 - 1)),
    }
}

/// The lunar date in words, such as 冬月二十.
pub fn name(day: NaiveDate) -> Option<String> {
    let d = from_solar(day)?;
    Some(format!("{}{}月{}", if d.leap { "闰" } else { "" }, MONTHS[d.month as usize - 1], day_name(d.day)))
}

pub fn ganzhi(year: i32) -> String {
    let at = |text, n| nth(text, (year - 4).rem_euclid(n) as usize);
    format!("{}{}", at("甲乙丙丁戊己庚辛壬癸", 10), at("子丑寅卯辰巳午未申酉戌亥", 12))
}

pub fn animal(year: i32) -> char {
    nth("鼠牛虎兔龙蛇马羊猴鸡狗猪", (year - 4).rem_euclid(12) as usize)
}

/// The sun's apparent longitude in degrees, `days` after noon UTC on 2000-01-01 (Meeus, chapter 25).
fn sun_longitude(days: f64) -> f64 {
    let t = (days + 69.0 / 86400.0) / 36525.0;
    let mean = 280.46646 + 36000.76983 * t + 0.0003032 * t * t;
    let m = (357.52911 + 35999.05029 * t - 0.0001537 * t * t).to_radians();
    let centre = (1.914602 - 0.004817 * t - 0.000014 * t * t) * m.sin()
        + (0.019993 - 0.000101 * t) * (2.0 * m).sin()
        + 0.000289 * (3.0 * m).sin();
    let omega = (125.04 - 1934.136 * t).to_radians();
    (mean + centre - 0.00569 - 0.00478 * omega.sin()).rem_euclid(360.0)
}

/// Terms that fall within minutes of midnight, where the formula is a day out.
const NEAR_MIDNIGHT: [(i32, &str, u32, u32); 11] = [
    (1950, "谷雨", 4, 20),
    (1978, "小雪", 11, 23),
    (2008, "小满", 5, 21),
    (2014, "惊蛰", 3, 6),
    (2016, "小暑", 7, 7),
    (2045, "小暑", 7, 7),
    (2047, "惊蛰", 3, 6),
    (2051, "春分", 3, 20),
    (2082, "大寒", 1, 20),
    (2084, "芒种", 6, 5),
    (2097, "立夏", 5, 5),
];

/// The date of a term in Beijing. Fails at either end of the calendar, years 1 and 9999.
pub fn term_date(year: i32, term: &str) -> Result<NaiveDate, Fail> {
    if let Some((_, _, m, d)) = NEAR_MIDNIGHT.iter().find(|t| (t.0, t.1) == (year, term)) {
        return NaiveDate::from_ymd_opt(year, *m, *d).ok_or(Fail);
    }
    let epoch = NaiveDate::from_ymd_opt(2000, 1, 1).ok_or(Fail)?;
    let index = TERMS.iter().position(|t| *t == term).ok_or(Fail)?;
    let target = index as f64 * 15.0;
    let equinox = NaiveDate::from_ymd_opt(year, 3, 20).ok_or(Fail)?;
    let mut middle = (equinox - epoch).num_days() as f64 - 0.5 + target / 360.0 * 365.2422;
    if index >= 19 {
        middle -= 365.2422; // 小寒 to 惊蛰 are at the start of the year
    }
    let date = |days: f64| {
        let day = epoch.checked_add_signed(chrono::TimeDelta::days((days + 0.5).floor() as i64));
        day.filter(|d| (1..=9999).contains(&d.year())).ok_or(Fail)
    };
    let (mut low, mut high) = (middle - 6.0, middle + 6.0);
    // The search has to stay inside the calendar.
    for edge in [low, high, middle + if index >= 19 { 365.2422 } else { 0.0 }] {
        date(edge)?;
    }
    for _ in 0..40 {
        let middle = low + (high - low) / 2.0;
        if (sun_longitude(middle) - target + 180.0).rem_euclid(360.0) - 180.0 < 0.0 {
            low = middle;
        } else {
            high = middle;
        }
    }
    date(high + 8.0 / 24.0)
}

pub fn term_on(day: NaiveDate) -> Result<Option<&'static str>, Fail> {
    for term in TERMS {
        if term_date(day.year(), term)? == day {
            return Ok(Some(term));
        }
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).expect("a date")
    }

    #[test]
    fn known_spring_festivals() {
        for (y, m, d) in [(2020, 1, 25), (2023, 1, 22), (2025, 1, 29), (2026, 2, 17), (2030, 2, 3), (2033, 1, 31)] {
            assert_eq!(name(date(y, m, d)).as_deref(), Some("正月初一"));
        }
    }

    #[test]
    fn lunar_dates_round_trip() {
        let days = std::iter::successors(Some(date(1950, 1, 1)), |d| d.checked_add_signed(chrono::TimeDelta::days(17)));
        for day in days.take_while(|d| *d < date(2100, 1, 1)) {
            let found = from_solar(day).expect("in the table");
            if !found.leap {
                assert_eq!(to_solar(found.year, found.month, found.day), Some(day));
            }
        }
    }

    #[test]
    fn solar_terms() {
        for (y, term, m, d) in [(2024, "清明", 4, 4), (2025, "冬至", 12, 21), (2026, "立春", 2, 4), (2016, "小暑", 7, 7)]
        {
            assert_eq!(term_date(y, term).ok(), Some(date(y, m, d)));
        }
    }
}
