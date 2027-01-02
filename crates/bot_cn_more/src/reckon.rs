//! What can be worked out from the numbers in a line: loans, BMI, other bases, circles, ages and days between
//! two dates. Plain sums and units are left to `bot_cn`.

use bot_cn::number::to_number;
use chrono::{Datelike, NaiveDate};
use rules::number::float;
use rules::re;
use rules::runtime::{Replies, Reply, Turn};

const NUMBER: &str = "[0-9][0-9.]*(?:万|千|亿)?|[零一二两三四五六七八九十百千万半]+";

fn value(text: &str) -> Option<f64> {
    to_number(text).map(|n| float(&n)).filter(|n| n.is_finite())
}

/// A number with at most two decimals, and none that say nothing.
fn show(n: f64) -> String {
    let text = format!("{n:.2}");
    text.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// What a loan costs each month, in the two ways that it is paid back.
fn loan(line: &str) -> Option<String> {
    if !re!("贷|按揭|等额").is_match(line) || !re!("月供|每月|每个月|一个月|利息").is_match(line) {
        return None;
    }
    let rate = re!(r"(?:利率|利息|年化|年息)[^0-9]{0,4}([0-9][0-9.]*)|([0-9][0-9.]*) ?%").search(line)?;
    let rate = value(rate.either(1, 2)).filter(|r| (0.1..=36.0).contains(r))?;
    // A rate for each month or day is another sum.
    if re!("月利率|月息|日息|日利率").is_match(line) {
        return None;
    }
    // 「20万年利率」 has a number before 「年」 that is no time.
    let months = re!("(%s) ?(年|个月|期)", NUMBER).find_all(line).into_iter().find_map(|m| {
        let n = value(m.str(1))?;
        Some(if m.str(2) == "年" { n * 12.0 } else { n }).filter(|m| (1.0..=480.0).contains(m))
    })?;
    let months = months.round();
    let sum = re!(r"([0-9][0-9.]*(?:万|千|亿)|[一二两三四五六七八九十百千]+万|[0-9]{4,}) ?(?:元|块)?").search(line)?;
    let sum = value(sum.str(1)).filter(|s| *s >= 100.0)?;
    let monthly = rate / 1200.0;
    let growth = (1.0 + monthly).powf(months);
    let same = sum * monthly * growth / (growth - 1.0);
    let (first, last) = (sum / months + sum * monthly, sum / months * (1.0 + monthly));
    Some(format!(
        "贷 {} 元，年利率 {}%，{} 个月还清：等额本息每月还 {:.2} 元，利息一共 {:.2} 元；等额本金第一个月还 {:.2} 元，以后逐月减少，最后一个月 {:.2} 元，利息一共 {:.2} 元。银行还可能收别的费用，以合同为准。",
        show(sum),
        show(rate),
        months,
        same,
        same * months - sum,
        first,
        last,
        sum * monthly * (months + 1.0) / 2.0
    ))
}

fn bmi(line: &str) -> Option<String> {
    if !re!("(?i)bmi|胖|瘦|体重指数|标准").is_match(line) {
        return None;
    }
    let tall = re!(r"身高 ?([0-9.]+) ?(米|m|厘米|cm)?|([0-9.]+) ?(?:厘米|cm|公分)|([12]\.[0-9]+) ?米").search(line)?;
    let tall = (1..=4).filter_map(|i| tall.get(i)).find_map(value)?;
    let tall = if tall > 3.0 { tall / 100.0 } else { tall };
    let heavy = re!(r"体重 ?([0-9.]+) ?(公斤|千克|kg|斤)?|([0-9.]+) ?(公斤|千克|kg|斤)").search(line)?;
    let unit = heavy.get(2).or(heavy.get(4)).unwrap_or("公斤");
    let heavy = value(heavy.either(1, 3))? / if unit == "斤" { 2.0 } else { 1.0 };
    if !(1.2..=2.3).contains(&tall) || !(25.0..=250.0).contains(&heavy) {
        return None;
    }
    let bmi = heavy / tall / tall;
    let class = match bmi {
        b if b < 18.5 => "偏瘦",
        b if b < 24.0 => "正常",
        b if b < 28.0 => "超重",
        _ => "肥胖",
    };
    let (low, high) = (18.5 * tall * tall, 23.9 * tall * tall);
    Some(format!("BMI 是 {bmi:.1}，按中国成人标准算{class}。这个身高的正常体重在 {low:.0} 到 {high:.0} 公斤之间。孩子、孕妇和肌肉多的人不能这样看。"))
}

/// A whole number in another base.
fn base(line: &str) -> Option<String> {
    let named = |name: &str| match name {
        "二" | "2" => Some(2),
        "八" | "8" => Some(8),
        "十" | "10" => Some(10),
        "十六" | "16" => Some(16),
        _ => None,
    };
    let bases = re!("(十六|二|八|十|16|10|2|8)进制").find_all(line);
    let digits = re!("(?i)(?<![0-9a-z])(?:0x|0b|0o)?([0-9a-f]+)(?![0-9a-z]|进制)")
        .search(line)
        .filter(|m| re!("[0-9]|^[a-f]{2,}$").is_match(&m.str(1).to_lowercase()))?;
    let (from, to) = match &bases[..] {
        // 「1010二进制是多少」 says what it is in, 「255转成二进制」 what it is to be.
        [one]
            if re!("(?:转|换|变|化)[成为到]?|的?(?:二|八|十六)进制(?:是|怎么写|表示)?").is_match(line)
                && one.start > digits.start + digits.text().chars().count() =>
        {
            (10, named(one.str(1))?)
        }
        [one] => (named(one.str(1))?, 10),
        [from, to] => (named(from.str(1))?, named(to.str(1))?),
        _ => return None,
    };
    if from == to {
        return None;
    }
    let n = u64::from_str_radix(digits.str(1), from).ok()?;
    let text = match to {
        2 => format!("{n:b}"),
        8 => format!("{n:o}"),
        16 => format!("{n:X}"),
        _ => n.to_string(),
    };
    Some(format!("{from} 进制的 {} 是 {to} 进制的 {text}。", digits.str(1).to_uppercase()))
}

fn shape(line: &str) -> Option<String> {
    use std::f64::consts::PI;
    if !re!("面积|周长|体积|多大").is_match(line) {
        return None;
    }
    let m = re!("(半径|直径) ?(?:是|为)? ?(%s)", NUMBER).search(line)?;
    let radius = value(m.str(2))? / if m.str(1) == "直径" { 2.0 } else { 1.0 };
    let unit = re!("厘米|毫米|分米|米|cm").search(line).map_or(String::new(), |u| u.text().replace("cm", "厘米"));
    Some(if line.contains('球') {
        let volume = 4.0 / 3.0 * PI * radius.powi(3);
        format!(
            "球的体积是 4/3πr³，约 {}{}；表面积是 4πr²，约 {}{}。",
            show(volume),
            cubic(&unit, "立方"),
            show(4.0 * PI * radius * radius),
            cubic(&unit, "平方")
        )
    } else {
        format!(
            "圆的面积是 πr²，约 {}{}；周长是 2πr，约 {}{unit}。",
            show(PI * radius * radius),
            cubic(&unit, "平方"),
            show(2.0 * PI * radius)
        )
    })
}

fn cubic(unit: &str, kind: &str) -> String {
    if unit.is_empty() {
        String::new()
    } else {
        format!("{kind}{unit}")
    }
}

fn date(text: &str, year: i32) -> Option<NaiveDate> {
    let m = re!("^(?:([0-9]{4})年)?([0-9]{1,2})月([0-9]{1,2})[日号]?$").search(text)?;
    let year = m.get(1).map_or(Some(year), |y| y.parse().ok())?;
    NaiveDate::from_ymd_opt(year, m.str(2).parse().ok()?, m.str(3).parse().ok()?)
}

fn days(line: &str, today: NaiveDate) -> Option<String> {
    const DATE: &str = "(?:[0-9]{4}年)?[0-9]{1,2}月[0-9]{1,2}[日号]?";
    let m = re!("(%s) ?(?:到|至|和|与|距离|离) ?(%s).*(?:多少天|几天|多久|相差|差)", DATE, DATE).search(line)?;
    let from = date(m.str(1), today.year())?;
    let mut to = date(m.str(2), from.year())?;
    // 「12月1日到1月5日」 goes on into the next year.
    if to < from && !m.str(2).contains('年') {
        to = date(m.str(2), from.year() + 1)?;
    }
    let days = (to - from).num_days();
    Some(format!(
        "从 {} 到 {} 相差 {days} 天，头尾两天都算是 {} 天。",
        from.format("%Y-%m-%d"),
        to.format("%Y-%m-%d"),
        days.abs() + 1
    ))
}

fn age(line: &str, today: NaiveDate) -> Option<String> {
    let m = re!("^(?:我|他|她|孩子)?(?:是)?([12][0-9]{3})年(?:出生|生|的)(?:的)?(?:人|孩子)?,?(?:到)?(?:今年|现在)?(?:是)?(?:多大|几岁|多少岁)").search(line)?;
    let year: i32 = m.str(1).parse().ok()?;
    let years = today.year() - year;
    (0..=130).contains(&years).then(|| match years {
        0 => "今年出生的，还没满一岁。".into(),
        _ => format!("今年 {} 年：过了生日是 {years} 周岁，没过是 {} 周岁，虚岁 {}。", today.year(), years - 1, years + 1),
    })
}

fn others(line: &str) -> Option<String> {
    if let Some(m) =
        re!("(?:摄氏度?|华氏度?) ?(零下|负|-)?([0-9.]+) ?度?.*(华氏|摄氏)|([0-9.]+) ?度?(?:摄氏|华氏).*(华氏|摄氏)").search(line)
    {
        let n = value(m.either(2, 4))? * if m.get(1).is_some() { -1.0 } else { 1.0 };
        return Some(if m.either(3, 5) == "华氏" {
            format!("{}℃ = {}℉。", show(n), show(n * 1.8 + 32.0))
        } else {
            format!("{}℉ = {}℃。", show(n), show((n - 32.0) / 1.8))
        });
    }
    if let Some(m) = re!(
        "(%s) ?个?人.{0,3}(?:分|平分|平摊|AA|aa) ?(%s) ?(元|块钱|块|个|斤|只|本).*(?:每人|一人|每个人|一个人|人均)",
        NUMBER,
        NUMBER
    )
    .search(line)
    {
        let (people, all) = (value(m.str(1)).filter(|n| *n >= 1.0 && n.fract() == 0.0)?, value(m.str(2))?);
        let unit = m.str(3).replace("块钱", "元").replace('块', "元");
        let each = all / people;
        let whole = (each * 100.0).round() / 100.0;
        let about = if (whole - each).abs() > 1e-9 { "约 " } else { "" };
        return Some(format!("每人 {about}{} {unit}。", show(each)));
    }
    if let Some(m) = re!("(%s)?(?:打|迈) ?(?:是|等于|有|相当于) ?(?:多少|几) ?(个|公里|千米)", NUMBER).search(line)
    {
        let n = m.get(1).map_or(Some(1.0), value)?;
        return Some(if m.str(2) == "个" {
            format!("一打是 12 个，{} 打是 {} 个。", show(n), show(n * 12.0))
        } else {
            format!(
                "「迈」本来是英里每小时，{} 迈约 {} 公里每小时。国内平时说的「{} 迈」，多半就是指时速 {} 公里。",
                show(n),
                show(n * 1.609344),
                show(n),
                show(n)
            )
        });
    }
    None
}

pub fn respond(turn: &mut Turn) -> Replies {
    let (line, today) = (turn.n.as_str(), turn.now.date());
    let found = loan(line)
        .or_else(|| bmi(line))
        .or_else(|| base(line))
        .or_else(|| shape(line))
        .or_else(|| days(line, today))
        .or_else(|| age(line, today))
        .or_else(|| others(line));
    found.map_or(Ok(vec![]), |text| Reply::new(crate::WORKED_OUT, text).only())
}
