//! Units, among them the old Japanese ones that are still in use: 坪, 畳, 合, 升, 尺.

use std::sync::LazyLock;

use crate::number::{decimal, int, round, show, to_number, Number, NUM};
use crate::re::{any_of, Re};
use crate::runtime::{Replies, Reply, Turn};
use crate::text::{data_lines, normalize};

struct Unit {
    kind: &'static str,
    /// As it is shown.
    name: &'static str,
    /// Every way of writing it, as `normalize` leaves them.
    forms: Vec<String>,
    /// How much of the kind's first unit it is.
    size: Number,
    /// What it is shown in when the user does not say.
    into: Option<&'static str>,
}

static UNITS: LazyLock<Vec<Unit>> = LazyLock::new(|| {
    let mut kind = "";
    let read = |line: &'static str| {
        if let Some(head) = line.strip_prefix('[') {
            kind = head.trim_end_matches(']');
            return None;
        }
        let mut parts = line.split('|').map(str::trim);
        let (names, size) = (parts.next()?, parts.next()?);
        let (top, below) = size.split_once('/').unwrap_or((size, "1"));
        let size = decimal(top).zip(decimal(below)).map(|(a, b)| a / b).unwrap_or_else(|| panic!("units.txt: {line}"));
        let name = names.split(' ').next()?;
        Some(Unit { kind, name, forms: names.split(' ').map(normalize).collect(), size, into: parts.next() })
    };
    data_lines(include_str!("../../data/units.txt")).filter_map(read).collect()
});

static NAMES: LazyLock<String> = LazyLock::new(|| any_of(UNITS.iter().flat_map(|u| u.forms.iter().map(String::as_str))));

fn find(name: &str) -> Option<&'static Unit> {
    UNITS.iter().find(|u| u.forms.iter().any(|f| f == name))
}

/// Grams in a tablespoon of 15 ml. A teaspoon is a third and a cup of 200 ml about 13 times as much.
const SPOONS: [(&str, &str, i64); 12] = [
    ("砂糖|上白糖", "砂糖（上白糖）", 9),
    ("グラニュー糖", "グラニュー糖", 12),
    ("塩|食塩", "塩", 18),
    ("醤油|しょうゆ|しょう油", "しょうゆ", 18),
    ("味噌|みそ", "みそ", 18),
    ("みりん", "みりん", 18),
    ("片栗粉", "片栗粉", 9),
    ("酒|料理酒", "酒", 15),
    ("酢", "酢", 15),
    ("油|サラダ油|オリーブオイル|ごま油", "油", 12),
    ("バター", "バター", 12),
    ("水", "水", 15),
];

/// 「砂糖大さじ2は何グラム」
fn spoons(text: &str) -> Option<Reply> {
    let words = SPOONS.iter().map(|s| s.0).collect::<Vec<_>>().join("|");
    let pattern = Re::with("(%s)(?:の)?(大さじ|小さじ)(%s)杯?|(?:大さじ|小さじ)(%s)杯?の(%s)", &[&words, NUM, NUM, &words]);
    let m = pattern.search(text).filter(|_| re!("グラム|何g|重さ").is_match(text))?;
    let (what, count) = (m.either(1, 5), to_number(m.either(3, 4))?);
    let (_, name, grams) = SPOONS.iter().find(|s| s.0.split('|').any(|w| w == what))?;
    let (spoon, part) = if m.text().contains("大さじ") { ("大さじ", 1) } else { ("小さじ", 3) };
    let weight = show(&round(&(&count * int(*grams) / int(part)), 1));
    Some(Reply::new(640, format!("{name}{spoon}{}は、約{weight}gです。", show(&count))))
}

fn temperature(text: &str) -> Option<Reply> {
    let m = re!(r"(摂氏|華氏)?(-|マイナス)?(%s)(?:度|°c|°f)?(c|f)?.*?(摂氏|華氏)", NUM).search(text)?;
    let value = to_number(m.str(3))?;
    let value = if m.get(2).is_some() { -value } else { value };
    let to_celsius = m.str(5) == "摂氏" && m.str(1) != "摂氏" || m.str(1) == "華氏";
    if !re!("度|°|氏%s", NUM).is_match(text) || m.str(1) == m.str(5) {
        return None;
    }
    let result = if to_celsius { (&value - int(32)) * int(5) / int(9) } else { &value * int(9) / int(5) + int(32) };
    let (from, to) = if to_celsius { ("華氏", "摂氏") } else { ("摂氏", "華氏") };
    Some(Reply::new(640, format!("{from}{}度は、{to}{}度です。", show(&value), show(&round(&result, 1)))))
}

/// To a length that says something: four decimals, or more for what would be nothing.
fn rounded(n: &Number) -> String {
    if *n >= int(1) {
        show(&round(n, 2))
    } else {
        show(n).trim_start_matches('約').to_string()
    }
}

pub fn respond(turn: &mut Turn) -> Replies {
    let text = re!("^(?:体重|身長|重さ|長さ|広さ|高さ|じゃあ?|では|約)(?:は|が|の)?").remove(&turn.n.replace(' ', ""));
    let text = re!("東京ドーム(%s)個分?", NUM).replace(&text, |m| format!("{}東京ドーム", m.str(1)));
    if let Some(m) = re!("(?:お?米|白米)(?:の)?(%s)合.*(?:グラム|何g|何キロ|重さ).*", NUM).full(&text) {
        let grams = to_number(m.str(1)).unwrap_or_else(|| int(0)) * int(150);
        return Reply::new(640, format!("米{}合は、約{}gです（炊く前の米で、1合は約150g）。", m.str(1), show(&grams))).only();
    }
    if let Some(reply) = spoons(&text).or_else(|| temperature(&text)) {
        return reply.only();
    }
    let asked = Re::with(
        "(?:(大さじ|小さじ|カップ)(%s)杯?|(%s)(%s))(?:は|って|を|=|の広さは|の長さは|の量は|の重さは|だと|なら|で|、)*(?:(?:何|なん)(%s)|(小さじ|大さじ|%s)(?:に|で|(?<=じ)何杯|だと|換算|は|なら)|(どのくらい|どれくらい|どれぐらい|どんくらい|[?]$))(.*)",
        &[NUM, NUM, &NAMES, &NAMES, &NAMES],
    );
    let Some(m) = asked.full(&text).or_else(|| {
        // 「何」 taken as part of what comes before the unit, as in 「1里は何キロ」.
        Re::with("(?:(大さじ|小さじ|カップ)(%s)杯?|(%s)(%s))(?:は|って|を)*?(?:何|なん)(%s)()()(.*)", &[NUM, NUM, &NAMES, &NAMES])
            .full(&text)
    }) else {
        return Ok(vec![]);
    };
    // キロ is of length and of weight: the unit asked for says which.
    let asked_for = m.either(5, 6);
    let alike = |u: &&Unit| u.forms.iter().any(|f| f == m.either(1, 4));
    let same_kind = |u: &&Unit| UNITS.iter().any(|v| v.kind == u.kind && v.forms.iter().any(|f| f == asked_for));
    let from = UNITS.iter().filter(alike).find(same_kind).or_else(|| find(m.either(1, 4)));
    let count = to_number(m.either(2, 3));
    let (Some(count), Some(from)) = (count, from) else {
        return Ok(vec![]);
    };
    let to = asked_for;
    let to = if to.is_empty() { from.into.map(normalize) } else { Some(to.to_string()) };
    let Some(to) = to.as_deref() else {
        return Ok(vec![]);
    };
    let Some(into) = UNITS.iter().find(|u| u.kind == from.kind && u.forms.iter().any(|f| f == to)) else {
        return match find(to) {
            Some(other) => {
                Reply::new(560, format!("{}と{}は種類の違う単位なので、換算できません。", from.name, other.name)).only()
            }
            None => Ok(vec![]),
        };
    };
    let result = &count * &from.size / &into.size;
    let shown = rounded(&result);
    let about = if show(&result) == shown { "" } else { "約" };
    let say = |u: &Unit, n: &str| match u.name {
        "大さじ" | "小さじ" | "カップ" => format!("{}{n}", u.name),
        "東京ドーム" => format!("東京ドーム{n}個分"),
        name => format!("{n}{name}"),
    };
    let reply = format!("{}は{about}{}です。", say(from, &show(&count)), say(into, &shown));
    let old = m.either(3, 2);
    Reply::new(640, reply).slot("unit", old, &turn.n).only()
}
