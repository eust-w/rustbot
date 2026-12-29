//! Dates, weekdays, the lunar calendar, festivals, solar terms, zodiac animals and star signs.

use std::sync::LazyLock;

use chrono::{Datelike, NaiveDate, TimeDelta, Timelike};
use num_bigint::BigInt;
use num_traits::ToPrimitive;

use crate::lunar;
use crate::number::{to_number, NUM};
use crate::re::any_of;
use crate::runtime::{Fail, Replies, Reply, Turn};

const FIXED: [(&str, u32, u32); 17] = [
    ("元旦", 1, 1),
    ("情人节", 2, 14),
    ("妇女节", 3, 8),
    ("植树节", 3, 12),
    ("愚人节", 4, 1),
    ("劳动节", 5, 1),
    ("青年节", 5, 4),
    ("儿童节", 6, 1),
    ("建党节", 7, 1),
    ("建军节", 8, 1),
    ("教师节", 9, 10),
    ("国庆节", 10, 1),
    ("万圣节", 10, 31),
    ("双十一", 11, 11),
    ("平安夜", 12, 24),
    ("圣诞节", 12, 25),
    ("跨年夜", 12, 31),
];
/// By lunar month and day; day 0 of month 12 is New Year's Eve.
const LUNAR: [(&str, u32, i64); 9] = [
    ("春节", 1, 1),
    ("元宵节", 1, 15),
    ("端午节", 5, 5),
    ("七夕", 7, 7),
    ("中元节", 7, 15),
    ("中秋节", 8, 15),
    ("重阳节", 9, 9),
    ("腊八节", 12, 8),
    ("除夕", 12, 0),
];
/// By month, weekday from Monday = 0, and which one of the month.
const FLOATING: [(&str, u32, i64, i64); 3] = [("母亲节", 5, 6, 2), ("父亲节", 6, 6, 3), ("感恩节", 11, 3, 4)];
const ALIASES: [(&str, &str); 20] = [
    ("过年", "春节"),
    ("大年初一", "春节"),
    ("新年", "春节"),
    ("年三十", "除夕"),
    ("大年三十", "除夕"),
    ("元宵", "元宵节"),
    ("端午", "端午节"),
    ("七夕节", "七夕"),
    ("中秋", "中秋节"),
    ("重阳", "重阳节"),
    ("腊八", "腊八节"),
    ("圣诞", "圣诞节"),
    ("五一", "劳动节"),
    ("六一", "儿童节"),
    ("十一国庆", "国庆节"),
    ("国庆", "国庆节"),
    ("十一", "国庆节"),
    ("双11", "双十一"),
    ("三八节", "妇女节"),
    ("清明节", "清明"),
];
/// The day each sign starts on.
const SIGNS: [(u32, u32, &str); 12] = [
    (1, 20, "水瓶座"),
    (2, 19, "双鱼座"),
    (3, 21, "白羊座"),
    (4, 20, "金牛座"),
    (5, 21, "双子座"),
    (6, 22, "巨蟹座"),
    (7, 23, "狮子座"),
    (8, 23, "处女座"),
    (9, 23, "天秤座"),
    (10, 24, "天蝎座"),
    (11, 23, "射手座"),
    (12, 22, "摩羯座"),
];
/// Days from today, with the longer words first, as 前天 is in 大前天.
const NEAR: [(&str, i64); 12] = [
    ("大前天", -3),
    ("大后天", 3),
    ("前天", -2),
    ("昨天", -1),
    ("昨日", -1),
    ("今天", 0),
    ("今日", 0),
    ("今儿", 0),
    ("明天", 1),
    ("明日", 1),
    ("明儿", 1),
    ("后天", 2),
];

static NAMES: LazyLock<String> = LazyLock::new(|| {
    let festivals = FIXED.iter().map(|f| f.0).chain(LUNAR.iter().map(|f| f.0)).chain(FLOATING.iter().map(|f| f.0));
    any_of(festivals.chain(ALIASES.iter().map(|a| a.0)).chain(lunar::TERMS))
});

/// A date between the years 1 and 9999.
fn date(year: i32, month: u32, day: u32) -> Option<NaiveDate> {
    NaiveDate::from_ymd_opt(year, month, day).filter(|d| (1..=9999).contains(&d.year()))
}

fn days_after(day: NaiveDate, n: i64) -> Option<NaiveDate> {
    day.checked_add_signed(TimeDelta::try_days(n)?).filter(|d| (1..=9999).contains(&d.year()))
}

fn weekday(day: NaiveDate) -> i64 {
    day.weekday().num_days_from_monday().into()
}

/// The whole part of a number written in the text.
fn whole(text: &str) -> Result<BigInt, Fail> {
    to_number(text).map(|n| n.to_integer()).ok_or(Fail)
}

fn small(text: &str) -> Result<i32, Fail> {
    whole(text)?.to_i32().ok_or(Fail)
}

fn say(day: NaiveDate) -> String {
    let name = "一二三四五六日".chars().nth(weekday(day) as usize).unwrap_or_default();
    format!("{}年{}月{}日，星期{name}", day.year(), day.month(), day.day())
}

fn away(days: i64) -> String {
    match days {
        0 => "就是今天".into(),
        1.. => format!("还有 {days} 天"),
        _ => format!("已经过去 {} 天了", -days),
    }
}

/// The day of a festival or solar term in a year of the common calendar.
fn festival(name: &str, year: i32) -> Result<Option<NaiveDate>, Fail> {
    let name = ALIASES.iter().find(|a| a.0 == name).map_or(name, |a| a.1);
    if let Some((_, month, day)) = FIXED.iter().find(|f| f.0 == name) {
        return date(year, *month, *day).map(Some).ok_or(Fail);
    }
    if let Some((_, month, day, nth)) = FLOATING.iter().find(|f| f.0 == name) {
        let first = date(year, *month, 1).ok_or(Fail)?;
        return Ok(days_after(first, (day - weekday(first)).rem_euclid(7) + 7 * (nth - 1)));
    }
    if let Some((_, month, day)) = LUNAR.iter().find(|f| f.0 == name) {
        let mut days = [year - 1, year].into_iter().filter_map(|y| lunar::to_solar(y, *month, *day));
        return Ok(days.find(|d| d.year() == year));
    }
    lunar::term_date(year, name).map(Some)
}

fn names_of(day: NaiveDate) -> Result<Vec<&'static str>, Fail> {
    let mut found = Vec::new();
    let festivals = FIXED.iter().map(|f| f.0).chain(LUNAR.iter().map(|f| f.0)).chain(FLOATING.iter().map(|f| f.0));
    for name in festivals {
        if festival(name, day.year())? == Some(day) {
            found.push(name);
        }
    }
    found.extend(lunar::term_on(day)?);
    Ok(found)
}

fn sign(day: NaiveDate) -> &'static str {
    SIGNS.iter().rfind(|s| (day.month(), day.day()) >= (s.0, s.1)).map_or("摩羯座", |s| s.2)
}

struct Day {
    date: NaiveDate,
    /// Whether the text says which year.
    exact: bool,
}

fn read_day(text: &str, today: NaiveDate) -> Result<Option<Day>, Fail> {
    let dated = re!(r"(\d{4})[-/.](\d{1,2})[-/.](\d{1,2})")
        .search(text)
        .or_else(|| re!(r"(?:(\d{4}|[零〇一二三四五六七八九]{4})年)?(%s)月(%s)[日号]?", NUM, NUM).search(text));
    if let Some(m) = dated {
        let year = m.get(1).map(small).transpose()?.filter(|y| *y != 0);
        let (month, day) = (small(m.str(2))?, small(m.str(3))?);
        let found = date(year.unwrap_or(today.year()), month as u32, day as u32);
        return Ok(found.map(|date| Day { date, exact: year.is_some() }));
    }
    let after = |days: i64| days_after(today, days).map(|date| Day { date, exact: true });
    if let Some((_, days)) = NEAR.iter().find(|n| text.contains(n.0)) {
        return after(*days).ok_or(Fail).map(Some);
    }
    if let Some(m) = re!("(%s)(天|周|个?星期|个?礼拜)(以?后|之后|以?前|之前)", NUM).search(text) {
        let days: BigInt = whole(m.str(1))? * if m.str(2) == "天" { 1 } else { 7 };
        let days = if m.str(3).contains('后') { days } else { -days };
        return Ok(days.to_i64().and_then(after));
    }
    if let Some(m) = re!("(上+|下+|这|本)?个?(?:周|星期|礼拜)([一二三四五六日天])").search(text) {
        let which = m.str(1);
        let weeks = match which.chars().next() {
            Some('上') => -(which.chars().count() as i64),
            Some('下') => which.chars().count() as i64,
            _ => 0,
        };
        let day = "一二三四五六日天".chars().position(|c| m.str(2).starts_with(c)).unwrap_or(0).min(6) as i64;
        return after(day - weekday(today) + 7 * weeks).ok_or(Fail).map(Some);
    }
    Ok(None)
}

fn shift(word: &str) -> i32 {
    match word.chars().next() {
        Some('明') => 1,
        Some('去') => -1,
        Some('后') => 2,
        _ => 0,
    }
}

/// How many days a month has.
fn month_size(year: i32, month: u32) -> Result<i64, Fail> {
    let first = date(year, month, 1).ok_or(Fail)?;
    let next = if month == 12 { date(year + 1, 1, 1) } else { date(year, month + 1, 1) };
    Ok((next.ok_or(Fail)? - first).num_days())
}

/// The zodiac animal, star sign and length of a year or month.
fn years_and_months(turn: &Turn, today: NaiveDate) -> Result<Option<Reply>, Fail> {
    let text = &turn.t;
    let given = re!(
        r"(\d{4}|[零〇一二三四五六七八九]{4})年?(?:出生|生)?(?:的人?)?(?:是|属)?(?:什么|啥|哪个)?(?:属相|生肖|属什么|属啥|年$)"
    )
    .search(text);
    let near = re!("(今年|明年|去年|后年)(?:是|属)?(?:什么|啥|哪个)(?:属相|生肖|年)|(今年|明年|去年|后年)(?:生肖|属什么)");
    if given.is_some() || turn.has(near) {
        let year = match &given {
            Some(m) => small(m.str(1))?,
            None => {
                // By the lunar year: until the Spring Festival it is still last year's animal.
                let this = lunar::from_solar(today).map_or(today.year(), |d| d.year);
                this + shift(re!("[今明去后](?=年)").search(text).ok_or(Fail)?.text())
            }
        };
        let note = lunar::YEARS.get(&year).map(|y| y.start);
        let note =
            note.map_or("以春节为界。".into(), |d| format!("从{}年{}月{}日春节算起。", d.year(), d.month(), d.day()));
        let reply = Reply::new(560, format!("{year}年是{}年，属{}，{note}", lunar::ganzhi(year), lunar::animal(year)));
        return Ok(Some(match &given {
            Some(m) => reply.slot("year", m.str(1), &turn.n),
            None => reply.set_slot(None),
        }));
    }
    if text.contains("星座") {
        if let Some(Day { date, .. }) = read_day(&turn.n, today)? {
            return Ok(Some(Reply::new(560, format!("{}月{}日是{}。", date.month(), date.day(), sign(date)))));
        }
    }
    if text.contains("闰年") && turn.has(re!(r"\d{4}|今年|明年")) {
        let year = match re!(r"\d{4}").search(text) {
            Some(m) => small(m.text())?,
            None => today.year() + i32::from(text.contains("明年")),
        };
        let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
        let (is, days) = if leap { ("是", 29) } else { ("不是", 28) };
        return Ok(Some(Reply::new(560, format!("{year}年{is}闰年，2月有{days}天。"))));
    }
    if let Some(m) = re!(r"(?:(\d{4})年)?(%s)月(?:份)?(?:有|一共)?(?:多少|几)天", NUM).search(text) {
        let year = m.get(1).map_or(Ok(today.year()), small)?;
        if let Some(month) = whole(m.str(2))?.to_u32().filter(|m| (1..=12).contains(m)) {
            return Ok(Some(Reply::new(560, format!("{year}年{month}月有 {} 天。", month_size(year, month)?))));
        }
    }
    if let Some(m) = re!("(这|本|上|下)个?月(?:一共|总共)?有?(?:多少|几)天").search(text) {
        let step = match m.str(1) {
            "上" => -1,
            "下" => 1,
            _ => 0,
        };
        let index = today.year() * 12 + today.month0() as i32 + step;
        let (year, month) = (index.div_euclid(12), index.rem_euclid(12) as u32 + 1);
        return Ok(Some(Reply::new(560, format!("{year}年{month}月有 {} 天。", month_size(year, month)?))));
    }
    Ok(None)
}

fn festivals(turn: &Turn, today: NaiveDate) -> Result<Option<Reply>, Fail> {
    let Some(m) = re!(r"(?:(\d{4})年|(今年|明年|去年|后年))?的?(%s)", NAMES).search(&turn.t) else {
        return Ok(None);
    };
    let asks_when = turn.has(re!("几天|多久|多少天|几号|哪天|哪一天|什么时候|啥时候|几月|星期几|周几|礼拜几|日期"));
    if !asks_when || turn.has(re!("放|休|假")) {
        return Ok(None);
    }
    let name = m.str(3);
    let year = match (m.get(1), m.get(2)) {
        (Some(year), _) => Some(small(year)?),
        (_, Some(word)) => Some(today.year() + shift(word)),
        _ => None,
    };
    let day = if let Some(year) = year {
        let day = if (1901..=2099).contains(&year) { festival(name, year)? } else { None };
        let Some(day) = day else {
            return Ok(Some(Reply::new(560, format!("{year}年超出我的历法表了，我只查得到 1901 到 2099 年。"))));
        };
        day
    } else {
        match festival(name, today.year())?.filter(|d| *d >= today) {
            Some(day) => day,
            None => festival(name, today.year() + 1)?.ok_or(Fail)?,
        }
    };
    let reply = format!("{name}是{}，{}。", say(day), away((day - today).num_days()));
    Ok(Some(Reply::new(565, reply).slot("festival", name, &turn.n)))
}

pub fn respond(turn: &mut Turn) -> Replies {
    let today = turn.now.date();
    let text = &turn.t;
    let clock = re!("(?:现在|北京时间|当前)?(?:是)?(?:几点|几点钟|什么时间|时间)(?:了|啦)?|现在(?:的)?时间(?:是多少)?");
    if turn.whole(clock) {
        let time = format!("现在是 {:02}:{:02}（按这台电脑的时钟）。", turn.now.hour(), turn.now.minute());
        return Reply::new(560, time).only();
    }
    if let Some(reply) = years_and_months(turn, today)? {
        return reply.only();
    }
    if let Some(reply) = festivals(turn, today)? {
        return reply.only();
    }
    let found = read_day(&turn.n, today)?;
    if turn.has(re!("农历|阴历|老黄历")) && (found.is_some() || turn.has(re!("今|现在|什么|多少|几"))) {
        let day = found.map_or(today, |d| d.date);
        let reply = match (lunar::from_solar(day), lunar::name(day)) {
            (Some(d), Some(name)) => {
                format!("{}年{}月{}日是农历{}年{name}。", day.year(), day.month(), day.day(), lunar::ganzhi(d.year))
            }
            _ => "这一天超出我的农历表了，我只有 1900 到 2100 年。".into(),
        };
        return Reply::new(560, reply).only();
    }
    if let Some(Day { date: mut day, exact }) = found {
        if turn.has(re!("(?:距离?|离|到).*(?:多少天|几天|多久)|(?:还有|还剩|过去了?|过了)(?:多少天|几天|多久)|倒计时"))
        {
            if !exact && day < today {
                let last = if day.month() == 2 { day.day().min(28) } else { day.day() };
                day = date(day.year() + 1, day.month(), last).ok_or(Fail)?;
            }
            return Reply::new(560, format!("{}，{}。", say(day), away((day - today).num_days()))).only();
        }
        if turn.has(re!("星期几|周几|礼拜几|几号|多少号|几月几|什么日子|哪天|哪一天|日期|什么节|过节"))
        {
            let names = names_of(day)?;
            let tail = match names[..] {
                [] if text.contains('节') => "，不是什么节日".into(),
                [] => String::new(),
                _ => format!("，{}", names.join("、")),
            };
            let word = NEAR.iter().find(|n| text.contains(n.0)).map_or("那天", |n| n.0);
            let lunar = lunar::name(day).unwrap_or("超出表的范围".into());
            return Reply::new(560, format!("{word}是{}，农历{lunar}{tail}。", say(day))).only();
        }
    }
    let date_asked = re!("(?:现在|今天)?(?:是)?(?:星期几|周几|几号|几月几号|几月几日|什么日子|日期|礼拜几)(?:了)?|\
         今年(?:是)?(?:哪一年|几几年|哪年|多少年)|现在(?:是)?(?:哪一年|几几年|哪年)");
    if turn.whole(date_asked) {
        let lunar = lunar::name(today).unwrap_or("超出表的范围".into());
        return Reply::new(560, format!("今天是{}，农历{lunar}。", say(today))).only();
    }
    Ok(vec![])
}
