//! Conversions between units, the traditional 斤, 两, 亩, 里 and 尺 among them.

use std::collections::HashMap;
use std::sync::LazyLock;

use crate::number::{decimal, int, ratio, round, show, to_number, Number, NUM};
use crate::re::any_of;
use crate::runtime::{Fail, Replies, Reply, Turn};

/// Each unit's names and its size, as a fraction or in decimals.
const KINDS: [(&str, &[(&str, &str)]); 6] = [
    (
        "长度",
        &[
            ("千米|公里|km", "1000"),
            ("米|m", "1"),
            ("分米|dm", "1/10"),
            ("厘米|公分|cm", "1/100"),
            ("毫米|mm", "1/1000"),
            ("微米|um", "1/1000000"),
            ("纳米|nm", "1/1000000000"),
            ("华里|里", "500"),
            ("丈", "10/3"),
            ("尺", "1/3"),
            ("寸", "1/30"),
            ("英里", "1609.344"),
            ("英尺", "0.3048"),
            ("英寸", "0.0254"),
            ("码", "0.9144"),
            ("海里", "1852"),
            ("光年", "9460730472580800"),
        ],
    ),
    (
        "重量",
        &[
            ("吨|t", "1000000"),
            ("千克|公斤|kg", "1000"),
            ("斤|市斤", "500"),
            ("两", "50"),
            ("钱", "5"),
            ("克|g", "1"),
            ("毫克|mg", "1/1000"),
            ("担", "50000"),
            ("磅", "453.59237"),
            ("盎司", "28.349523125"),
            ("克拉", "1/5"),
        ],
    ),
    (
        "面积",
        &[
            ("平方千米|平方公里", "1000000"),
            ("公顷", "10000"),
            ("亩", "2000/3"),
            ("平方米|平米|平方", "1"),
            ("平方分米", "1/100"),
            ("平方厘米", "1/10000"),
            ("英亩", "4046.8564224"),
            ("平方英尺", "0.09290304"),
            ("坪", "400/121"),
        ],
    ),
    ("体积", &[("立方米|方", "1000"), ("升|l", "1"), ("毫升|ml", "1/1000"), ("立方分米", "1"), ("立方厘米", "1/1000")]),
    (
        "时间",
        &[
            ("世纪", "3155760000"),
            ("天|日", "86400"),
            ("星期|周|礼拜", "604800"),
            ("小时|钟头", "3600"),
            ("分钟|分", "60"),
            ("秒钟|秒", "1"),
            ("毫秒", "1/1000"),
            ("刻钟", "900"),
        ],
    ),
    ("数据", &[("tb", "1099511627776"), ("gb|g", "1073741824"), ("mb|兆", "1048576"), ("kb", "1024"), ("字节|b", "1")]),
];

/// What each name can mean: 「g」 is a gram and a gigabyte.
static UNITS: LazyLock<HashMap<&str, Vec<(&str, Number)>>> = LazyLock::new(|| {
    let mut units: HashMap<&str, Vec<(&str, Number)>> = HashMap::new();
    for (kind, table) in KINDS {
        for (names, size) in table {
            let (top, below) = size.split_once('/').unwrap_or((size, "1"));
            let size = decimal(top).expect("a size") / decimal(below).expect("a size");
            for name in names.split('|') {
                units.entry(name).or_default().push((kind, size.clone()));
            }
        }
    }
    units
});

static ANY: LazyLock<String> = LazyLock::new(|| any_of(UNITS.keys().copied()));

fn size<'a>(unit: &str, kind: &str) -> Option<&'a Number> {
    UNITS.get(unit)?.iter().find(|u| u.0 == kind).map(|u| &u.1)
}

fn temperature(text: &str) -> Option<Reply> {
    let heat = re!(
        r"(-?%s)(?:度)?(华氏度|华氏|摄氏度|摄氏|°?f|°?c|度)(?:等于|是|换算成|转换成|转成|转|相当于|=)*(?:多少|几)?(华氏度|华氏|摄氏度|摄氏|°?f|°?c)",
        NUM
    );
    let swapped = || re!("(华氏|摄氏)(-?%s)度?", NUM).replace(text, |m| format!("{}{}", m.str(2), m.str(1)));
    let m = heat.search(text).or_else(|| heat.search(&swapped()))?;
    let value = to_number(m.str(1).trim_start_matches('-'))?;
    let value = if m.str(1).starts_with('-') { -value } else { value };
    let is_f = |name: &str| name.contains(['华', 'f']);
    let into_f = is_f(m.str(3));
    let from_f = if m.str(2) == "度" { !into_f } else { is_f(m.str(2)) };
    if from_f == into_f {
        return None;
    }
    let result = if into_f { &value * ratio(9, 5) + int(32) } else { (&value - int(32)) * ratio(5, 9) };
    let (from, into) = if into_f { ("℃", "℉") } else { ("℉", "℃") };
    Some(Reply::new(640, format!("{}{from} = {}{into}。", show(&value), show(&round(&result, 1)))))
}

/// 「两斤三两是多少克」
fn pair(text: &str) -> Option<Reply> {
    let m = re!("(%s)个?(%s)(%s)个?(%s)(?:等于|相当于|换算成|换成|合|是|有|=)*(?:多少|几)个?(%s)", NUM, ANY, NUM, ANY, ANY)
        .search(text)?;
    let (first, big, second, small, wanted) = (to_number(m.str(1))?, m.str(2), to_number(m.str(3))?, m.str(4), m.str(5));
    let (big_size, small_size, wanted_size) =
        UNITS[big].iter().find_map(|(kind, big)| Some((big, size(small, kind)?, size(wanted, kind)?)))?;
    let total = (&first * big_size + &second * small_size) / wanted_size;
    Some(Reply::new(645, format!("{}{big}{}{small} = {} {wanted}。", show(&first), show(&second), show(&total))))
}

pub fn respond(turn: &mut Turn) -> Replies {
    let text = turn.n.replace(' ', "");
    if let Some(reply) = temperature(&text).or_else(|| pair(&text)) {
        return reply.only();
    }
    // 「一米八」 and 「1米75」 are 1.8 m and 1.75 m.
    let height = re!(r"([一二两三四五六七八九\d]+)米([一二三四五六七八九]{1,2}|\d{1,2})(?![\d十百]|%s)", ANY);
    let mut readable = true;
    let text = height.replace(&text, |m| {
        let shown = |s: &str| to_number(s).map(|n| show(&n));
        let part: Option<String> = m.str(2).chars().map(|c| shown(c.encode_utf8(&mut [0; 4]))).collect();
        match (shown(m.str(1)), part) {
            (Some(whole), Some(part)) => format!("{whole}.{part}米"),
            _ => {
                readable = false;
                String::new()
            }
        }
    });
    if !readable {
        return Err(Fail);
    }
    let ask = re!("(半|%s)个?(半)?(%s)地?(?:等于|相当于|换算成|换成|转换成|转成|合|是|有|=)*(?:多少|几)个?(%s)", NUM, ANY, ANY);
    let into = re!("(半|%s)个?()(%s)(?:换算成|换成|转换成|转成|转|化成)(%s)", NUM, ANY, ANY);
    let Some(m) = ask.search(&text).or_else(|| into.search(&text)) else {
        return Ok(vec![]);
    };
    let Some(amount) = to_number(m.str(1)) else {
        return Ok(vec![]);
    };
    let amount = if m.str(2).is_empty() { amount } else { amount + ratio(1, 2) };
    let (from, wanted) = (m.str(3), m.str(4));
    if from == wanted {
        return Ok(vec![]);
    }
    if let Some((kind, from_size, wanted_size)) = UNITS[from].iter().find_map(|(kind, s)| Some((kind, s, size(wanted, kind)?))) {
        let note = if *kind == "数据" { "（按 1 GB = 1024 MB 算）" } else { "" };
        let result = &amount * from_size / wanted_size;
        return Reply::new(640, format!("{}{from} = {} {wanted}{note}。", show(&amount), show(&result))).only();
    }
    if ["天", "日", "分", "两", "里", "方"].contains(&wanted) {
        return Ok(vec![]);
    }
    Reply::new(605, format!("{from}和{wanted}不是同一类单位，换算不了。")).only()
}
