//! The sun's place in the sky, by a low-precision formula good to about 0.01°, or a quarter of an hour.

use chrono::{Datelike, NaiveDate};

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

/// The day of the year on which the sun reaches a longitude, `offset` hours east of Greenwich. None at
/// either end of the calendar, years 1 and 9999.
pub fn date_at(year: i32, degrees: i32, offset: i32) -> Option<NaiveDate> {
    let epoch = NaiveDate::from_ymd_opt(2000, 1, 1)?;
    let target = f64::from(degrees);
    let equinox = NaiveDate::from_ymd_opt(year, 3, 20)?;
    let mut middle = (equinox - epoch).num_days() as f64 - 0.5 + target / 360.0 * 365.2422;
    if degrees >= 285 {
        middle -= 365.2422; // 小寒 to 惊蛰 are at the start of the year
    }
    let date = |days: f64| {
        let day = epoch.checked_add_signed(chrono::TimeDelta::days((days + 0.5).floor() as i64));
        day.filter(|d| (1..=9999).contains(&d.year()))
    };
    let (mut low, mut high) = (middle - 6.0, middle + 6.0);
    // The search has to stay inside the calendar.
    for edge in [low, high, middle + if degrees >= 285 { 365.2422 } else { 0.0 }] {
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
    date(high + f64::from(offset) / 24.0)
}
