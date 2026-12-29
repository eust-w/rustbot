//! The time, dates, holidays and leap years.

use chrono::{Datelike, Days, NaiveDate, Timelike};
use num_traits::ToPrimitive;
use rules::runtime::{Replies, Reply, Turn};

use crate::pack::{read, Holiday, Pack};
use crate::text::sentence;

fn ymd(year: i32, month: u32, day: u32) -> Option<NaiveDate> {
    NaiveDate::from_ymd_opt(year, month, day)
}

fn shift(day: NaiveDate, days: i64) -> Option<NaiveDate> {
    let far = Days::new(days.unsigned_abs());
    let day = if days < 0 { day.checked_sub_days(far) } else { day.checked_add_days(far) };
    day.filter(|d| (1..=9999).contains(&d.year()))
}

/// Easter by the Gregorian calendar (Meeus, chapter 8).
fn easter(year: i32) -> Option<NaiveDate> {
    let (a, b, c) = (year % 19, year / 100, year % 100);
    let h = (19 * a + b - b / 4 - (b - (b + 8) / 25 + 1) / 3 + 15) % 30;
    let l = (32 + 2 * (b % 4) + 2 * (c / 4) - h - c % 4) % 7;
    let n = h + l - 7 * ((a + 11 * h + 22 * l) / 451) + 114;
    ymd(year, (n / 31) as u32, (n % 31 + 1) as u32)
}

/// Easter by the Julian calendar, as a Gregorian date. The two are 13 days apart from 1900 to 2099.
fn orthodox_easter(year: i32) -> Option<NaiveDate> {
    let d = (19 * (year % 19) + 15) % 30;
    let n = d + (2 * (year % 4) + 4 * (year % 7) - d + 34) % 7 + 114;
    shift(ymd(year, (n / 31) as u32, (n % 31 + 1) as u32)?, 13).filter(|_| (1900..2100).contains(&year))
}

/// The day of a holiday in a year. Its rule is one of
///
/// - `12-25`, a date
/// - `easter 39` or `orthodox 0`, so many days after Easter
/// - `nth 5 7 2`, in May the second Sunday, or with -1 the last
/// - `days 2027-02-07 …` or, for months that begin when the moon is seen, `moon 2027-02-08 …`
fn day_of(rule: &str, year: i32) -> Option<NaiveDate> {
    let (kind, rest) = rule.split_once(' ').unwrap_or(("", rule));
    let numbers =
        |text: &str, by: char| text.split(by).map(|n| n.parse::<i64>().unwrap_or_else(|_| panic!("{rule}"))).collect::<Vec<_>>();
    match kind {
        "" => {
            let n = numbers(rest, '-');
            ymd(year, n[0] as u32, n[1] as u32)
        }
        "easter" => shift(easter(year)?, numbers(rest, ' ')[0]),
        "orthodox" => shift(orthodox_easter(year)?, numbers(rest, ' ')[0]),
        "nth" => {
            let n = numbers(rest, ' ');
            let all: Vec<_> = (1..=31)
                .filter_map(|d| ymd(year, n[0] as u32, d))
                .filter(|d| i64::from(d.weekday().number_from_monday()) == n[1])
                .collect();
            if n[2] < 0 {
                all.last().copied()
            } else {
                all.get(n[2] as usize - 1).copied()
            }
        }
        "days" | "moon" => {
            let days = rest.split(' ').map(|d| d.parse::<NaiveDate>().unwrap_or_else(|_| panic!("{rule}")));
            days.into_iter().find(|d| d.year() == year)
        }
        _ => panic!("not a rule: {rule}"),
    }
}

/// The holiday in the line, and its next day, or that in the year the line is about.
fn holiday<'a>(pack: &'a Pack, text: &str, today: NaiveDate) -> Option<(&'a Holiday, NaiveDate, String)> {
    let (h, said) = pack.holidays.iter().find_map(|h| Some((h, h.re.search(text)?.text().to_string())))?;
    let year = re!(r"(?<!\d)(?:1\d|20)\d\d(?!\d)").search(text).and_then(|m| m.text().parse().ok());
    let day = match year {
        Some(year) => day_of(h.rule, year),
        None => (today.year()..today.year() + 2).filter_map(|y| day_of(h.rule, y)).find(|d| *d >= today),
    };
    Some((h, day?, said))
}

fn month(pack: &Pack, text: &str) -> Option<u32> {
    pack.months.iter().position(|m| m.full(text).is_some()).map(|i| i as u32 + 1)
}

/// The date written in the line, and whether it has a year. Without one it is the next such day.
fn date(pack: &Pack, line: &str, today: NaiveDate) -> Option<(NaiveDate, bool)> {
    let (mut day, mut of, mut year) = (None, None, None);
    if let Some(m) = re!(r"(?<!\d)(\d{4})[-/.](\d{1,2})[-/.](\d{1,2})(?!\d)").search(line) {
        (year, of, day) = (m.str(1).parse().ok(), m.str(2).parse().ok(), m.str(3).parse().ok());
    } else if let Some(m) = re!(r"(?<!\d)(\d{1,2})[-/.](\d{1,2})[-/.](\d{4})(?!\d)").search(line) {
        (day, of, year) = (m.str(1).parse().ok(), m.str(2).parse().ok(), m.str(3).parse().ok());
    } else {
        let (p, m) = pack.patterns("date.read").iter().find_map(|p| Some((p, p.re.search(line)?)))?;
        let mut places: Vec<(usize, char)> =
            ['d', 'm', 'y'].iter().filter_map(|c| Some((p.source.find(&format!("{{{c}}}"))?, *c))).collect();
        places.sort_unstable();
        for (group, (_, place)) in places.iter().enumerate() {
            let text = m.str(group + 1);
            match place {
                'd' => day = text.parse().ok(),
                'm' => of = month(pack, text),
                _ => year = text.parse().ok(),
            }
        }
    }
    match year {
        Some(year) => Some((ymd(year, of?, day?).filter(|d| d.year() > 0)?, true)),
        None => (today.year()..today.year() + 8).filter_map(|y| ymd(y, of?, day?)).find(|d| *d >= today).map(|d| (d, false)),
    }
}

/// A date in full.
fn full(pack: &Pack, day: NaiveDate) -> String {
    let number = if day.day() == 1 { pack.say("date.first").into() } else { day.day().to_string() };
    pack.say("date.format")
        .replace("{weekday}", pack.list("weekdays")[day.weekday().num_days_from_monday() as usize])
        .replace("{month}", pack.list("months")[day.month0() as usize])
        .replace("{d}", &number)
        .replace("{y}", &day.year().to_string())
}

pub fn respond(pack: &Pack, turn: &mut Turn) -> Replies {
    let (t, line) = (turn.t.clone(), pack.figures(&turn.n));
    let today = turn.now.date();
    let ask = |key: &str| pack.has(key, &t);
    let tell = |key: &str, with: &[(&str, &str)]| sentence(&pack.tell(turn, key, with));
    if ask("time.ask") {
        let (h, m) = (turn.now.hour().to_string(), format!("{:02}", turn.now.minute()));
        return Reply::new(610, tell("time.is", &[("h", &h), ("m", &m)])).only();
    }
    // A year alone or "in 10 days" is in figures, which the words alone have too.
    if let Some(year) = pack.find("leap.ask", &line).and_then(|m| read(m.str(1)).to_integer().to_i32()) {
        let key = if NaiveDate::from_ymd_opt(year, 2, 29).is_some() { "leap.yes" } else { "leap.no" };
        return Reply::new(620, tell(key, &[("y", &year.to_string())])).only();
    }
    for (key, way) in [("ahead.ask", 1), ("ago.ask", -1)] {
        if let Some(n) = pack.find(key, &line).and_then(|m| read(m.str(1)).to_integer().to_i64()).filter(|n| *n < 4_000_000) {
            let Some(day) = shift(today, way * n) else { return Ok(vec![]) };
            return Reply::new(620, format!("{}.", sentence(&full(pack, day)))).only();
        }
    }
    let given = date(pack, &line, today);
    let feast = holiday(pack, &t, today).filter(|_| !given.is_some_and(|(_, year)| year));
    if ask("until.ask") {
        let target = feast.as_ref().map(|(h, d, _)| (*d, h.name.to_string(), h.rule.starts_with("moon")));
        let target = target.or_else(|| given.map(|(d, _)| (d, String::new(), false)));
        if let Some((day, name, moon)) = target {
            let key = match (day - today).num_days() {
                0 => "until.today",
                1 => "until.tomorrow",
                n if n < 0 => return Reply::new(620, format!("{}.", sentence(&full(pack, day)))).only(),
                _ => "until.is",
            };
            let (n, date) = ((day - today).num_days().to_string(), full(pack, day));
            let what = if name.is_empty() { date.clone() } else { format!("{name} ({date})") };
            let mut text = tell(key, &[("n", &n), ("what", &what)]);
            if moon {
                text = format!("{text} {}", pack.say("about.moon"));
            }
            let reply = Reply::new(630, text);
            return match feast {
                Some((_, _, said)) => reply.slot("holiday", &said, &t).only(),
                None => reply.only(),
            };
        }
    }
    if ask("monthdays.ask") {
        if let Some(i) = pack.months_in.iter().position(|m| m.is_match(&t)) {
            if i == 1 {
                return Reply::new(620, tell("monthdays.february", &[])).only();
            }
            let days = if [3, 5, 8, 10].contains(&i) { "30" } else { "31" };
            return Reply::new(620, tell("monthdays.is", &[("month", pack.list("months")[i]), ("n", days)])).only();
        }
    }
    if let Some((h, day, said)) = feast.filter(|_| ask("when.ask") || ask("date.ask")) {
        let mut text = format!("{}{}{}.", h.name, pack.colon(), full(pack, day));
        if h.rule.starts_with("moon") {
            text = format!("{text} {}", pack.say("about.moon"));
        }
        return Reply::new(620, sentence(&text)).slot("holiday", &said, &t).only();
    }
    if ask("year.ask") {
        return Reply::new(615, tell("year.is", &[("y", &today.year().to_string())])).only();
    }
    if ask("date.ask") {
        if let Some((day, _)) = given {
            return Reply::new(620, format!("{}.", sentence(&full(pack, day)))).only();
        }
        let word = pack.days.iter().find_map(|(re, offset)| Some((re.search(&t)?.text().to_string(), *offset)));
        let now = || Reply::new(610, tell("date.is", &[("date", &full(pack, today))]));
        return match word {
            Some((word, 0)) => now().slot("day", &word, &t).only(),
            Some((word, offset)) => {
                let Some(day) = shift(today, offset) else { return Ok(vec![]) };
                let text = format!("{}{}{}.", pack.original(turn, &word), pack.colon(), full(pack, day));
                Reply::new(620, sentence(&text)).slot("day", &word, &t).only()
            }
            None => now().only(),
        };
    }
    Ok(vec![])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moving_feasts_fall_on_their_days() {
        for (rule, year, day) in [
            ("easter 0", 2024, "2024-03-31"),
            ("easter 0", 2027, "2027-03-28"),
            ("easter 0", 2038, "2038-04-25"),
            ("orthodox 0", 2024, "2024-05-05"),
            ("orthodox 0", 2026, "2026-04-12"),
            ("orthodox 0", 2027, "2027-05-02"),
            ("nth 5 7 2", 2027, "2027-05-09"),
            ("nth 11 7 -1", 2026, "2026-11-29"),
            ("12-25", 2026, "2026-12-25"),
        ] {
            assert_eq!(day_of(rule, year).map(|d| d.to_string()).as_deref(), Some(day), "{rule}");
        }
    }
}
