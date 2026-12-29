//! Dates, eras, holidays and the time. Holidays follow the law as it has stood since 2022.

use chrono::{Datelike, NaiveDate, TimeDelta, Timelike, Weekday};

use crate::number::{small, NUM};
use crate::re::{any_of, Caps};
use crate::runtime::{Replies, Reply, Turn};

const WEEK: [&str; 7] = ["月曜日", "火曜日", "水曜日", "木曜日", "金曜日", "土曜日", "日曜日"];
const ANIMALS: [&str; 12] = [
    "子（ねずみ）",
    "丑（うし）",
    "寅（とら）",
    "卯（うさぎ）",
    "辰（たつ）",
    "巳（へび）",
    "午（うま）",
    "未（ひつじ）",
    "申（さる）",
    "酉（とり）",
    "戌（いぬ）",
    "亥（いのしし）",
];
/// Each with its first day.
const ERAS: [(&str, i32, u32, u32); 5] =
    [("令和", 2019, 5, 1), ("平成", 1989, 1, 8), ("昭和", 1926, 12, 25), ("大正", 1912, 7, 30), ("明治", 1868, 1, 25)];
const ERA: &str = "令和|平成|昭和|大正|明治";
/// The sign that begins in each month, and its first day.
const SIGNS: [(u32, &str); 12] = [
    (20, "みずがめ座"),
    (19, "うお座"),
    (21, "おひつじ座"),
    (20, "おうし座"),
    (21, "ふたご座"),
    (22, "かに座"),
    (23, "しし座"),
    (23, "おとめ座"),
    (23, "てんびん座"),
    (24, "さそり座"),
    (23, "いて座"),
    (22, "やぎ座"),
];

fn ymd(year: i32, month: u32, day: u32) -> Option<NaiveDate> {
    NaiveDate::from_ymd_opt(year, month, day)
}

fn weekday(day: NaiveDate) -> &'static str {
    WEEK[day.weekday().num_days_from_monday() as usize]
}

fn shift(day: NaiveDate, days: i64) -> Option<NaiveDate> {
    day.checked_add_signed(TimeDelta::try_days(days)?).filter(|d| (1..=9999).contains(&d.year()))
}

fn nth(year: i32, month: u32, day: Weekday, n: u8) -> Option<NaiveDate> {
    NaiveDate::from_weekday_of_month_opt(year, month, day, n)
}

/// The day the sun reaches a longitude, in Japan.
fn sun(year: i32, degrees: i32) -> Option<NaiveDate> {
    rules::sun::date_at(year, degrees, 9)
}

/// The holidays of a year in order. None for years the rules here do not cover.
fn holidays(year: i32) -> Option<Vec<(NaiveDate, &'static str)>> {
    if !(2022..=2099).contains(&year) {
        return None;
    }
    let mut days = vec![
        (ymd(year, 1, 1)?, "元日"),
        (nth(year, 1, Weekday::Mon, 2)?, "成人の日"),
        (ymd(year, 2, 11)?, "建国記念の日"),
        (ymd(year, 2, 23)?, "天皇誕生日"),
        (sun(year, 0)?, "春分の日"),
        (ymd(year, 4, 29)?, "昭和の日"),
        (ymd(year, 5, 3)?, "憲法記念日"),
        (ymd(year, 5, 4)?, "みどりの日"),
        (ymd(year, 5, 5)?, "こどもの日"),
        (nth(year, 7, Weekday::Mon, 3)?, "海の日"),
        (ymd(year, 8, 11)?, "山の日"),
        (nth(year, 9, Weekday::Mon, 3)?, "敬老の日"),
        (sun(year, 180)?, "秋分の日"),
        (nth(year, 10, Weekday::Mon, 2)?, "スポーツの日"),
        (ymd(year, 11, 3)?, "文化の日"),
        (ymd(year, 11, 23)?, "勤労感謝の日"),
    ];
    let named: Vec<NaiveDate> = days.iter().map(|d| d.0).collect();
    for day in &named {
        if day.weekday() == Weekday::Sun {
            // The next day that is not a holiday itself.
            let free = day.iter_days().find(|d| !named.contains(d))?;
            days.push((free, "振替休日"));
        }
        let between = day.succ_opt()?;
        let taken = days.iter().any(|d| d.0 == between) || between.weekday() == Weekday::Sun;
        if !taken && named.contains(&between.succ_opt()?) {
            days.push((between, "国民の休日"));
        }
    }
    days.sort();
    Some(days)
}

/// Midsummer's days of the Ox, when eel is eaten: in the 18 days or so before the first day of autumn.
fn ox_days(year: i32) -> Option<Vec<NaiveDate>> {
    let (start, end) = (sun(year, 117)?, sun(year, 135)?);
    Some(start.iter_days().take_while(|d| *d < end).filter(|d| (d.num_days_from_ce() + 1721425) % 12 == 0).collect())
}

/// Days with a name that are not holidays, or that are called by another name.
fn festival(year: i32, name: &str) -> Option<NaiveDate> {
    match name {
        "お正月" | "正月" | "元旦" | "新年" => ymd(year, 1, 1),
        "節分" => sun(year, 315)?.pred_opt(),
        "立春" => sun(year, 315),
        "立夏" => sun(year, 45),
        "立秋" => sun(year, 135),
        "立冬" => sun(year, 225),
        "夏至" => sun(year, 90),
        "冬至" => sun(year, 270),
        "春分" => sun(year, 0),
        "秋分" => sun(year, 180),
        "バレンタインデー" | "バレンタイン" => ymd(year, 2, 14),
        "ひな祭り" | "雛祭り" => ymd(year, 3, 3),
        "ホワイトデー" => ymd(year, 3, 14),
        "エイプリルフール" => ymd(year, 4, 1),
        "子供の日" | "子どもの日" | "端午の節句" => ymd(year, 5, 5),
        "母の日" => nth(year, 5, Weekday::Sun, 2),
        "父の日" => nth(year, 6, Weekday::Sun, 3),
        "七夕" => ymd(year, 7, 7),
        "土用の丑の日" | "土用の丑" => ox_days(year)?.first().copied(),
        "お盆" => ymd(year, 8, 13),
        "終戦記念日" => ymd(year, 8, 15),
        "ハロウィン" | "ハロウィーン" => ymd(year, 10, 31),
        "七五三" => ymd(year, 11, 15),
        "クリスマスイブ" | "クリスマスイヴ" => ymd(year, 12, 24),
        "クリスマス" => ymd(year, 12, 25),
        "大晦日" | "大みそか" => ymd(year, 12, 31),
        _ => holidays(year)?.into_iter().find(|h| h.1 == name).map(|h| h.0),
    }
}

const FESTIVALS: [&str; 52] = [
    "お正月",
    "正月",
    "元旦",
    "新年",
    "節分",
    "立春",
    "立夏",
    "立秋",
    "立冬",
    "夏至",
    "冬至",
    "春分",
    "秋分",
    "バレンタインデー",
    "バレンタイン",
    "ひな祭り",
    "雛祭り",
    "ホワイトデー",
    "エイプリルフール",
    "子供の日",
    "子どもの日",
    "端午の節句",
    "母の日",
    "父の日",
    "七夕",
    "土用の丑の日",
    "土用の丑",
    "お盆",
    "終戦記念日",
    "ハロウィン",
    "ハロウィーン",
    "七五三",
    "クリスマスイブ",
    "クリスマスイヴ",
    "クリスマス",
    "大晦日",
    "大みそか",
    "元日",
    "成人の日",
    "建国記念の日",
    "天皇誕生日",
    "春分の日",
    "昭和の日",
    "憲法記念日",
    "みどりの日",
    "こどもの日",
    "海の日",
    "山の日",
    "敬老の日",
    "秋分の日",
    "スポーツの日",
    "文化の日",
];
const LABOUR: &str = "勤労感謝の日";

fn festivals() -> String {
    any_of(FESTIVALS.into_iter().chain([LABOUR]))
}

/// The era year of a day, such as 令和8年.
fn era(day: NaiveDate) -> Option<(&'static str, i32)> {
    ERAS.iter().find(|e| ymd(e.1, e.2, e.3).is_some_and(|start| day >= start)).map(|e| (e.0, day.year() - e.1 + 1))
}

fn era_year(name: &str, year: i32) -> String {
    if year == 1 {
        format!("{name}元年")
    } else {
        format!("{name}{year}年")
    }
}

/// The eras of a year: two in the year one gave way to the next.
fn eras(year: i32) -> Option<String> {
    let (first, last) = (era(ymd(year, 1, 1)?), era(ymd(year, 12, 31)?)?);
    let last_name = era_year(last.0, last.1);
    match first {
        Some(first) if first.0 != last.0 => {
            let start = ERAS.iter().find(|e| e.0 == last.0)?;
            Some(format!("{}（{}月{}日からは{last_name}）", era_year(first.0, first.1), start.2, start.3))
        }
        _ => Some(last_name),
    }
}

/// The year of an era in the common calendar, when the era lasted that long.
fn from_era(name: &str, year: &str) -> Option<i32> {
    let at = ERAS.iter().position(|e| e.0 == name)?;
    let n = if year == "元" { 1 } else { i32::try_from(small(year)?).ok()? };
    let last = at.checked_sub(1).map_or(9999, |next| ERAS[next].1);
    Some(ERAS[at].1 + n - 1).filter(|y| n >= 1 && *y <= last)
}

fn animal(year: i32) -> &'static str {
    ANIMALS[(year - 4).rem_euclid(12) as usize]
}

/// A year in words: 今年, 2027年, 令和9年.
fn year_of(text: &str, now: i32) -> Option<i32> {
    let near = [("再来年", 2), ("来年", 1), ("今年", 0), ("一昨年", -2), ("おととし", -2), ("去年", -1), ("昨年", -1)];
    if let Some((_, by)) = near.iter().find(|n| text.contains(n.0)) {
        return Some(now + by);
    }
    if let Some(m) = re!("(%s)(元|%s)年", ERA, NUM).search(text) {
        return from_era(m.str(1), m.str(2));
    }
    let year = i32::try_from(small(re!(r"(%s)年(?!後|前|間)", NUM).search(text)?.str(1))?).ok()?;
    (1..=9999).contains(&year).then_some(year)
}

fn near(word: &str) -> Option<i64> {
    Some(match word {
        "今日" | "きょう" | "本日" => 0,
        "明日" | "あした" | "あす" => 1,
        "明後日" | "あさって" => 2,
        "しあさって" => 3,
        "昨日" | "きのう" => -1,
        "一昨日" | "おととい" => -2,
        _ => return None,
    })
}

const NEAR: &str = "しあさって|明後日|あさって|一昨日|おととい|今日|きょう|本日|明日|あした|あす|昨日|きのう";

/// A day in words, as a pattern of 5 groups.
fn day_pattern() -> String {
    format!(
        "(?:(?:({ERA}|今年の?|来年の?|再来年の?|去年の?)?(元|{NUM})?年?の?)?({NUM})(?:月|/)({NUM})日?|({NEAR}|(?:(?:今年|来年|再来年|去年|{NUM}年)の?)?(?:{})))",
        festivals()
    )
}

/// The day the 5 groups of [`day_pattern`] speak of, and whether the year was given.
fn day_of(m: &Caps, from: usize, today: NaiveDate) -> Option<(NaiveDate, bool)> {
    if let Some(word) = m.get(from + 4) {
        if let Some(by) = near(word) {
            return Some((shift(today, by)?, true));
        }
        let name = re!("^(?:今年|来年|再来年|去年|%s年)の?", NUM).remove(word);
        let given = year_of(word, today.year()).filter(|_| name != word);
        return Some((festival(given.unwrap_or(today.year()), &name)?, given.is_some()));
    }
    let (month, day) = (small(m.str(from + 2))?.try_into().ok()?, small(m.str(from + 3))?.try_into().ok()?);
    let (era, number) = (m.str(from).trim_end_matches('の'), m.str(from + 1));
    let year = match (era, number) {
        ("", "") => None,
        ("", n) => Some(i32::try_from(small(n)?).ok()?),
        (word, "") => Some(year_of(word, today.year())?),
        (era, n) => Some(from_era(era, n)?),
    };
    Some((ymd(year.unwrap_or(today.year()), month, day)?, year.is_some()))
}

fn long(day: NaiveDate) -> String {
    format!("{}年{}月{}日（{}）", day.year(), day.month(), day.day(), weekday(day))
}

fn clock(now: chrono::NaiveDateTime) -> String {
    let half = if now.hour() < 12 { "午前" } else { "午後" };
    format!("{half}{}時{}分", now.hour() % 12, now.minute())
}

fn sign(month: u32, day: u32) -> &'static str {
    let at = month as usize - 1;
    if day >= SIGNS[at].0 {
        SIGNS[at].1
    } else {
        SIGNS[(at + 11) % 12].1
    }
}

/// Whether a line is about the day, and what it would be.
fn on_dates(turn: &Turn, t: &str, today: NaiveDate) -> Option<Reply> {
    let reply = |text: String| Some(Reply::new(620, text));
    let day = day_pattern();
    // 「3月1日から5月5日まで何日」
    let between = crate::re::Re::with("%sから%sまで(?:は|って)?(?:あと)?(?:何日|どのくらい|どれくらい).*", &[&day, &day]);
    if let Some(m) = between.full(t) {
        let ((a, _), (b, given)) = (day_of(&m, 1, today)?, day_of(&m, 6, today)?);
        let b = if b < a && !given { ymd(b.year() + 1, b.month(), b.day())? } else { b };
        return reply(format!("{}から{}までは{}日です。", long(a), long(b), (b - a).num_days().abs()));
    }
    // 「クリスマスまであと何日」
    let until = crate::re::Re::with(
        "(?:今日から)?%sまで(?:は|って|に)?(?:あと|残り)?(?:何日|なんにち|どのくらい|どれくらい|何週間).*",
        &[&day],
    );
    if let Some(m) = until.full(t) {
        let (mut to, given) = day_of(&m, 1, today)?;
        if to < today && !given {
            // Its date may move from year to year.
            to = match m.get(5) {
                Some(name) => festival(today.year() + 1, name)?,
                None => ymd(today.year() + 1, to.month(), to.day())?,
            };
        }
        let left = (to - today).num_days();
        let text = match left {
            0 => "今日がその日です。".to_string(),
            1.. => format!("あと{left}日です。{}です。", long(to)),
            _ => format!("{}は、もう{}日前に過ぎました。", long(to), -left),
        };
        return Some(Reply::new(620, text).slot("until", m.either(5, 0).trim_end_matches("まで"), t));
    }
    // 「100日後は何月何日」「3週間前」
    if let Some(m) = re!(
        "(?:今日から|今から)?(%s)(日|週間|か月|ヶ月|カ月|ヵ月|年)(後|前)(?:は|って|の日付は?)?(?:何日|何月何日|何曜日|いつ).*",
        NUM
    )
    .full(t)
    {
        let n = small(m.str(1))?;
        let n = if m.str(3) == "前" { n.checked_neg()? } else { n };
        let to = match m.str(2) {
            "日" => shift(today, n)?,
            "週間" => shift(today, n.checked_mul(7)?)?,
            unit => {
                let months = u32::try_from(n.unsigned_abs().checked_mul(if unit == "年" { 12 } else { 1 })?).ok()?;
                let months = chrono::Months::new(months);
                let to = if n < 0 { today.checked_sub_months(months) } else { today.checked_add_months(months) };
                to.filter(|d| (1..=9999).contains(&d.year()))?
            }
        };
        return reply(format!("{}です。", long(to)));
    }
    let one = crate::re::Re::with("%s(?:は|って|の)?(.*)", &[&day]);
    let m = one.full(t)?;
    let rest = m.str(6);
    let old = m.get(5).filter(|w| near(w).is_none());
    if re!("^(?:星座|何座|なに座|生まれ(?:は|の人は|の星座は|って)?(?:何座|星座))").is_match(rest) {
        let (month, day) = (small(m.str(3))?.try_into().ok()?, small(m.str(4))?.try_into().ok()?);
        ymd(2024, month, day)?; // a leap year, as people are born on 29 February too
        return reply(format!("{month}月{day}日生まれは{}です。日付は年によって1日ほどずれることがあります。", sign(month, day)));
    }
    let Some((date, given)) = day_of(&m, 1, today) else {
        let asks = re!("^(?:何曜|いつ|何日|祝日)").is_match(rest);
        return if !asks {
            None
        } else if old.is_some() {
            reply("祝日の日付は、2022年から2099年までならお答えできます。".into())
        } else {
            reply("その日付は暦にないようです。もう一度確かめてください。".into())
        };
    };
    if re!("^(?:何曜|なんようび|曜日)").is_match(rest) {
        return reply(format!("{}です。", long(date)));
    }
    if re!("^(?:祝日|休日|休み|何の日|なんの日)").is_match(rest) {
        let name = holidays(date.year())?.into_iter().find(|h| h.0 == date);
        return reply(match name {
            Some((_, name)) => format!("はい、{}月{}日は祝日で、{name}です。", date.month(), date.day()),
            None if date.weekday().num_days_from_monday() >= 5 => format!("祝日ではありませんが、{}です。", weekday(date)),
            None => format!("{}は祝日ではありません。", long(date)),
        });
    }
    if old.is_some() && re!("^(?:いつ|何日|何月何日)").is_match(rest) {
        let name = re!("^(?:今年|来年|再来年|去年|%s年)の?", NUM).remove(m.str(5));
        // One that is over for this year is asked about for the next.
        let over = !given
            && ox_days(date.year()).filter(|_| name.starts_with("土用")).and_then(|d| d.last().copied()).unwrap_or(date) < today;
        let date = if over { festival(date.year() + 1, &name)? } else { date };
        if name.starts_with("土用の丑") {
            let days: Vec<String> = ox_days(date.year())?.iter().map(|d| format!("{}月{}日", d.month(), d.day())).collect();
            return reply(format!("{}年の夏の土用の丑の日は、{}です。", date.year(), days.join("と")));
        }
        let more = if name == "お盆" {
            "から16日までの地域が多く、東京などでは7月に行います"
        } else {
            "です"
        };
        let official = name.ends_with("分の日") && date.year() > today.year() + 1;
        let official = if official { "正式には前の年の2月に官報で発表されます。" } else { "" };
        let year = date.year().to_string();
        let asked = if m.str(5).contains(&year) { t.to_string() } else { format!("{year}年の{name}はいつ") };
        return Some(
            Reply::new(
                620,
                format!("{}年の{name}は{}月{}日（{}）{more}。{official}", year, date.month(), date.day(), weekday(date)),
            )
            .slot("festival", &year, &asked),
        );
    }
    if m.get(5).is_some_and(|w| near(w).is_some())
        && (re!("^(?:何日|何月何日|日付|何月|なんにち)").is_match(rest) || rest.is_empty() && turn.question)
    {
        return reply(format!("{}は{}です。", m.str(5), long(date)));
    }
    None
}

fn on_years(t: &str, today: NaiveDate) -> Option<Reply> {
    let reply = |text: String| Some(Reply::new(620, text));
    // 「平成2年は西暦何年」
    if let Some(m) = re!("(%s)(元|%s)年(?:は|って|を|生まれ)*(?:西暦|何年|今|何歳).*", ERA, NUM).full(t) {
        let Some(year) = from_era(m.str(1), m.str(2)) else {
            return reply(format!("{}{}年はありません。", m.str(1), m.str(2)));
        };
        if t.contains("何歳") {
            return age(year, today);
        }
        return Some(Reply::new(620, format!("{}{}年は西暦{year}年です。", m.str(1), m.str(2))).slot("era", m.str(2), t));
    }
    if re!("(?:何歳|いくつ)").is_match(t) && re!("年(?:の)?生まれ").is_match(t) {
        return age(year_of(t, today.year())?, today);
    }
    if re!("干支|えと|何年(?:ですか|かな|なの)?$").is_match(t) && !re!("後|前|から|まで").is_match(t) {
        let year = year_of(t, today.year());
        if re!("干支|えと").is_match(t) {
            let year = year.unwrap_or(today.year());
            return Some(Reply::new(620, format!("{year}年の干支は{}です。", animal(year))).slot(
                "animal",
                &year.to_string(),
                &format!("{year}年の干支"),
            ));
        }
        if let Some(year) = year {
            return match eras(year) {
                Some(era) if year >= 1868 => Some(Reply::new(620, format!("西暦{year}年は{era}です。")).slot(
                    "era",
                    &year.to_string(),
                    &format!("{year}年は和暦で何年"),
                )),
                _ => reply("明治より前の年号は、私は扱っていません。".into()),
            };
        }
    }
    if re!("和暦|元号|年号|令和|平成|昭和").is_match(t) && re!("何|いつ|教えて|直").is_match(t) {
        let year = year_of(t, today.year()).unwrap_or(today.year());
        if year < 1868 {
            return reply("明治より前の年号は、私は扱っていません。".into());
        }
        if let Some(m) = re!("(%s)は?いつから", ERA).search(t) {
            let e = ERAS.iter().find(|e| e.0 == m.str(1))?;
            return reply(if e.0 == "明治" {
                "明治への改元は1868年10月23日で、その年の1月25日にさかのぼって明治元年とされました。".into()
            } else {
                format!("{}は{}年{}月{}日からです。", e.0, e.1, e.2, e.3)
            });
        }
        return Some(Reply::new(620, format!("{year}年は{}です。", eras(year)?)).slot(
            "era",
            &year.to_string(),
            &format!("{year}年は和暦で何年"),
        ));
    }
    if re!("うるう年|閏年").is_match(t) {
        let Some(year) = year_of(t, today.year()) else {
            let next = (today.year()..).find(|y| ymd(*y, 2, 29).is_some_and(|d| d >= today))?;
            return re!("次|いつ|今度").is_match(t).then(|| Reply::new(620, format!("次のうるう年は{next}年です。")));
        };
        let leap = ymd(year, 2, 29).is_some();
        return reply(format!("{year}年はうるう年{}。", if leap { "で、2月は29日まであります" } else { "ではありません" }));
    }
    if let Some(m) = re!("(?:(.*年)の?)?(%s)月は?(?:何日まで|何日ある|何日間).*", NUM).full(t) {
        let (year, month) = (year_of(m.str(1), today.year()).unwrap_or(today.year()), small(m.str(2))?.try_into().ok()?);
        let first = ymd(year, month, 1)?;
        let days = (first.checked_add_months(chrono::Months::new(1))? - first).num_days();
        return reply(format!("{year}年{month}月は{days}日まであります。"));
    }
    None
}

fn age(year: i32, today: NaiveDate) -> Option<Reply> {
    let age = today.year() - year;
    let text = match age {
        ..0 => format!("{year}年はこれからの年です。"),
        0 => "今年生まれなので、0歳です。".into(),
        _ => format!("{year}年生まれの人は、今年の誕生日が来ていれば{age}歳、まだなら{}歳です。", age - 1),
    };
    Some(Reply::new(630, text).slot("age", &year.to_string(), &format!("{year}年生まれは何歳")))
}

fn on_holidays(t: &str, today: NaiveDate) -> Option<Reply> {
    if !re!("祝日|休日|連休").is_match(t) {
        return None;
    }
    let reply = |text: String| Some(Reply::new(615, text));
    if re!("次|今度|つぎ").is_match(t) {
        let coming = [today.year(), today.year() + 1].into_iter().filter_map(holidays).flatten().find(|h| h.0 > today)?;
        return reply(format!("次の祝日は{}の{}です。あと{}日です。", long(coming.0), coming.1, (coming.0 - today).num_days()));
    }
    let year = year_of(t, today.year()).unwrap_or(today.year());
    let Some(all) = holidays(year) else {
        return reply("祝日は、2022年から2099年までならお答えできます。".into());
    };
    let list = |days: Vec<(NaiveDate, &str)>| {
        days.iter().map(|(d, name)| format!("{}月{}日 {name}", d.month(), d.day())).collect::<Vec<_>>().join("、")
    };
    if let Some(m) = re!("(%s|今|来)月", NUM).search(t) {
        let (year, month) = match m.str(1) {
            "今" => (today.year(), today.month()),
            "来" => (today.year() + i32::from(today.month() == 12), today.month() % 12 + 1),
            n => (year, small(n)?.try_into().ok()?),
        };
        let days: Vec<_> = holidays(year)?.into_iter().filter(|h| h.0.month() == month).collect();
        return reply(if days.is_empty() {
            format!("{year}年{month}月に祝日はありません。")
        } else {
            format!("{year}年{month}月の祝日は、{}です。", list(days))
        });
    }
    if re!("いくつ|何日|何回").is_match(t) {
        return reply(format!("{year}年の祝日は、振替休日なども入れて{}日です。", all.len()));
    }
    re!("教えて|一覧|いつ|は$|リスト|全部|何")
        .is_match(t)
        .then(|| Reply::new(615, format!("{year}年の祝日は、{}です。", list(all))))
}

pub fn respond(turn: &mut Turn) -> Replies {
    let t = turn.n.replace(' ', "");
    let t = re!("^(?:じゃあ?|では|ねえ|すみません)、?|[?。!]+$").remove(&t);
    let today = turn.now.date();
    // 「あと何日で正月」 is 「正月まであと何日」, and 「私の誕生日」 is a date once it has been told.
    let t = re!("^あと何日で(.+?)(?:です|ですか|になる|なの|だ|か)*$").replace(&t, |m| format!("{}まであと何日", m.str(1)));
    let t = match &turn.memory.user.birthday {
        Some(day) => re!("^(?:私|僕|俺|わたし|ぼく)の誕生日(?=まで|は何曜)").replace(&t, |_| day.clone()),
        None => t,
    };
    if let Some(m) = re!("(%s)(時間|分)(後|前)(?:は|って)?何時.*", NUM).full(&t) {
        let minutes = small(m.str(1)).and_then(|n| n.checked_mul(if m.str(2) == "分" { 1 } else { 60 }));
        let minutes = minutes.map(|n| if m.str(3) == "前" { -n } else { n });
        let to = minutes.and_then(TimeDelta::try_minutes).and_then(|d| turn.now.checked_add_signed(d));
        return Ok(to.map(|to| Reply::new(620, format!("{}の{}です。", long(to.date()), clock(to)))).into_iter().collect());
    }
    if let Some(m) = re!("(今週|来週|再来週|先週)の?([月火水木金土日])曜日?(?:は|って)?(?:何日|何月何日|いつ).*").full(&t)
    {
        let weeks = ["先週", "今週", "来週", "再来週"].iter().position(|w| *w == m.str(1)).unwrap_or(1) as i64 - 1;
        let day = WEEK.iter().position(|w| w.starts_with(m.str(2))).unwrap_or(0) as i64;
        let monday = shift(today, -i64::from(today.weekday().num_days_from_monday()));
        let to = monday.and_then(|d| shift(d, 7 * weeks + day));
        return Ok(to
            .map(|to| Reply::new(620, format!("{}です（週は月曜日から数えています）。", long(to))))
            .into_iter()
            .collect());
    }
    if re!("(?:今|いま|ただいま)(?:は|って)?何時.*|(?:今の)?時刻(?:は|を教えて)?|何時(?:ですか|だ|かな)?|今の時間(?:は.*|を教えて.*)?").full(&t).is_some() {
        return Reply::new(620, format!("{}です。", clock(turn.now))).only();
    }
    if re!("(?:今日は?|今は?)?(?:何日|何月何日|何曜日?|日付)(?:ですか|だっけ|かな|は|を教えて.*)?").full(&t).is_some()
    {
        return Reply::new(620, format!("今日は{}です。", long(today))).only();
    }
    if re!("(?:今は?|今月は?)何月.*").full(&t).is_some() {
        return Reply::new(620, format!("{}月です。", today.month())).only();
    }
    if re!("(?:今年|今)は?(?:西暦)?(?:で)?(?:何年|令和何年).*").full(&t).is_some() {
        let era = era(today).map_or(String::new(), |e| era_year(e.0, e.1));
        return Reply::new(630, format!("今年は{}年、{era}です。", today.year())).only();
    }
    let found = on_dates(turn, &t, today).or_else(|| on_years(&t, today)).or_else(|| on_holidays(&t, today));
    Ok(found.into_iter().collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        ymd(y, m, d).expect("a date")
    }

    /// The equinoxes by the formula Japanese almanacs give for 1980 to 2099.
    #[test]
    fn equinoxes_agree_with_the_usual_formula() {
        for year in 2022..=2099 {
            let past = f64::from(year - 1980);
            let day = |base: f64| (base + 0.242194 * past - f64::from((year - 1980) / 4)) as u32;
            assert_eq!(sun(year, 0), ymd(year, 3, day(20.8431)), "{year}");
            assert_eq!(sun(year, 180), ymd(year, 9, day(23.2488)), "{year}");
        }
    }

    #[test]
    fn substitute_and_sandwiched_holidays() {
        let named =
            |year, name| holidays(year).expect("covered").into_iter().filter(|h| h.1 == name).map(|h| h.0).collect::<Vec<_>>();
        assert_eq!(named(2026, "振替休日"), [date(2026, 5, 6)]);
        assert_eq!(named(2026, "国民の休日"), [date(2026, 9, 22)]);
        assert_eq!(named(2025, "振替休日"), [date(2025, 2, 24), date(2025, 5, 6), date(2025, 11, 24)]);
        assert_eq!(
            named(2024, "振替休日"),
            [date(2024, 2, 12), date(2024, 5, 6), date(2024, 8, 12), date(2024, 9, 23), date(2024, 11, 4)]
        );
        assert_eq!(named(2027, "振替休日"), [date(2027, 3, 22)]);
    }

    #[test]
    fn days_of_the_ox() {
        assert_eq!(ox_days(2024), Some(vec![date(2024, 7, 24), date(2024, 8, 5)]));
        assert_eq!(ox_days(2025), Some(vec![date(2025, 7, 19), date(2025, 7, 31)]));
        assert_eq!(ox_days(2026), Some(vec![date(2026, 7, 26)]));
    }

    #[test]
    fn setsubun_moves() {
        assert_eq!([2024, 2025, 2026].map(|y| festival(y, "節分")), [ymd(2024, 2, 3), ymd(2025, 2, 2), ymd(2026, 2, 3)]);
    }

    #[test]
    fn eras_begin_and_end() {
        assert_eq!(eras(2019).as_deref(), Some("平成31年（5月1日からは令和元年）"));
        assert_eq!(eras(2026).as_deref(), Some("令和8年"));
        assert_eq!(from_era("昭和", "64"), Some(1989));
        assert_eq!(from_era("昭和", "65"), None);
        assert_eq!(from_era("平成", "元"), Some(1989));
    }
}
