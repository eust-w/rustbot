//! Units of length, weight, volume, area, speed, time and temperature. The names are the pack's; the
//! symbols are the same everywhere, unless the pack has its own.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

use rules::number::{decimal, int, ratio, Number};
use rules::re::Re;
use rules::runtime::{Replies, Reply, Turn};

use crate::pack::{read, Pack};
use crate::text::Script;

#[derive(PartialEq, Clone, Copy)]
enum Kind {
    Length,
    Weight,
    Volume,
    Area,
    Speed,
    Time,
    Heat,
}
use Kind::*;

struct Unit {
    kind: Kind,
    key: &'static str,
    symbol: &'static str,
    /// How much of the kind's first unit it is, as a fraction.
    size: (&'static str, &'static str),
    /// What it is shown in when the user does not say.
    into: &'static str,
}

const fn unit(
    kind: Kind,
    key: &'static str,
    symbol: &'static str,
    size: (&'static str, &'static str),
    into: &'static str,
) -> Unit {
    Unit { kind, key, symbol, size, into }
}

const UNITS: [Unit; 43] = [
    unit(Length, "mm", "mm", ("0.001", "1"), "cm"),
    unit(Length, "cm", "cm", ("0.01", "1"), "in"),
    unit(Length, "m", "m", ("1", "1"), "ft"),
    unit(Length, "km", "km", ("1000", "1"), "mi"),
    unit(Length, "in", "in", ("0.0254", "1"), "cm"),
    unit(Length, "ft", "ft", ("0.3048", "1"), "m"),
    unit(Length, "yd", "yd", ("0.9144", "1"), "m"),
    unit(Length, "mi", "mi", ("1609.344", "1"), "km"),
    unit(Length, "nmi", "nmi", ("1852", "1"), "km"),
    unit(Length, "verst", "verst", ("1066.8", "1"), "km"),
    unit(Weight, "mg", "mg", ("0.001", "1"), "g"),
    unit(Weight, "g", "g", ("1", "1"), "oz"),
    unit(Weight, "kg", "kg", ("1000", "1"), "lb"),
    unit(Weight, "t", "t", ("1000000", "1"), "kg"),
    unit(Weight, "oz", "oz", ("28.349523125", "1"), "g"),
    unit(Weight, "lb", "lb", ("453.59237", "1"), "kg"),
    unit(Weight, "geun", "geun", ("600", "1"), "g"),
    unit(Weight, "don", "don", ("3.75", "1"), "g"),
    unit(Weight, "pood", "pood", ("16380.4964", "1"), "kg"),
    unit(Volume, "ml", "ml", ("0.001", "1"), "l"),
    unit(Volume, "cl", "cl", ("0.01", "1"), "ml"),
    unit(Volume, "l", "l", ("1", "1"), "ml"),
    unit(Volume, "gal", "gal", ("3.785411784", "1"), "l"),
    unit(Volume, "tbsp", "tbsp", ("0.015", "1"), "ml"),
    unit(Volume, "tsp", "tsp", ("0.005", "1"), "ml"),
    unit(Area, "cm2", "cm²", ("0.0001", "1"), "m2"),
    unit(Area, "m2", "m²", ("1", "1"), "ha"),
    unit(Area, "ha", "ha", ("10000", "1"), "m2"),
    unit(Area, "km2", "km²", ("1000000", "1"), "ha"),
    unit(Area, "acre", "acre", ("4046.8564224", "1"), "m2"),
    unit(Area, "pyeong", "pyeong", ("400", "121"), "m2"),
    unit(Area, "feddan", "feddan", ("4200.83", "1"), "m2"),
    unit(Speed, "kmh", "km/h", ("1000", "3600"), "mph"),
    unit(Speed, "ms", "m/s", ("1", "1"), "kmh"),
    unit(Speed, "mph", "mph", ("1609.344", "3600"), "kmh"),
    unit(Time, "s", "s", ("1", "1"), "min"),
    unit(Time, "min", "min", ("60", "1"), "h"),
    unit(Time, "h", "h", ("3600", "1"), "min"),
    unit(Time, "day", "d", ("86400", "1"), "h"),
    unit(Time, "week", "w", ("604800", "1"), "day"),
    unit(Heat, "c", "°C", ("1", "1"), "f"),
    unit(Heat, "f", "°F", ("1", "1"), "c"),
    unit(Heat, "k", "K", ("1", "1"), "c"),
];

fn size(unit: &Unit) -> Number {
    let part = |t: &str| decimal(t).unwrap_or_else(|| panic!("a size: {}", unit.key));
    part(unit.size.0) / part(unit.size.1)
}

/// The kelvins of a temperature, and back.
fn kelvins(key: &str, n: &Number) -> Number {
    match key {
        "c" => n + ratio(27315, 100),
        "f" => (n - int(32)) * ratio(5, 9) + ratio(27315, 100),
        _ => n.clone(),
    }
}

fn degrees(key: &str, kelvins: &Number) -> Number {
    match key {
        "c" => kelvins - ratio(27315, 100),
        "f" => (kelvins - ratio(27315, 100)) * ratio(9, 5) + int(32),
        _ => kelvins.clone(),
    }
}

/// A language's units: one pattern that finds any of them, with its number, and one for each.
struct Names {
    any: Re,
    each: Vec<(Re, usize)>,
}

/// By script and the place of the pack, which there is one of for each language.
static NAMES: LazyLock<Mutex<HashMap<usize, &'static Names>>> = LazyLock::new(Mutex::default);

fn names(pack: &'static Pack) -> &'static Names {
    let mut all = NAMES.lock().unwrap_or_else(|e| e.into_inner());
    all.entry(std::ptr::from_ref(pack) as usize).or_insert_with(|| {
        let mut forms: Vec<(String, usize)> = Vec::new();
        for (i, unit) in UNITS.iter().enumerate() {
            for name in pack.units.iter().filter(|n| n.key == unit.key) {
                forms.push((name.pattern.clone(), i));
                // كم is also "how many".
                for shown in name.shown.iter().flat_map(|s| s.split(" ~ ")) {
                    let form = pack.fold(shown).replace('²', "2").replace('.', r"\.?");
                    let short = shown.trim_end_matches('.').chars().count() < 2 || shown == "كم";
                    forms.push((if short { format!("(?<=[0-9]) ?{form}") } else { form }, i));
                }
            }
            let symbol = unit.symbol.to_lowercase().replace('²', "2");
            // A letter alone is a unit only after a number or the sign for degrees.
            let short = symbol.trim_start_matches('°').len() < 2 || ["in", "day", "acre"].contains(&symbol.as_str());
            let symbol = if unit.kind == Heat { format!("(?:° ?|º ?|(?<=[0-9]) ?){}", unit.key) } else { symbol };
            forms.push((if short && unit.kind != Heat { format!("(?<=[0-9]) ?{symbol}") } else { symbol }, i));
        }
        for name in &pack.units {
            assert!(UNITS.iter().any(|u| u.key == name.key), "unknown unit {}", name.key);
        }
        let after = if pack.script == Script::Hangul { "(?![a-z0-9])" } else { r"(?!\w)" };
        let all: Vec<&str> = forms.iter().map(|f| f.0.as_str()).collect();
        // Longer matches first: km/h before km, square metre before metre.
        let any = Re::new(&format!(r"(?<![^\W\d])(?:(?<![\w.])(-?\d+(?:\.\d+)?)\s*)?((?:{})(?!/){after})", {
            let mut sorted = all.clone();
            sorted.sort_by_key(|p| std::cmp::Reverse(p.chars().count()));
            sorted.join("|")
        }));
        // On its own a unit no longer has the number before it.
        let alone = |p: &str| p.replace("(?<=[0-9]) ?", " ?");
        let each = forms.iter().map(|(p, i)| (Re::new(&alone(p)), *i)).collect();
        Box::leak(Box::new(Names { any, each }))
    })
}

struct Found {
    number: Option<Number>,
    text: String,
    unit: &'static Unit,
}

fn found(pack: &'static Pack, line: &str) -> Vec<Found> {
    let names = names(pack);
    let read = |m: rules::re::Caps| {
        let text = m.str(2).trim().to_string();
        let unit = names.each.iter().find(|(re, _)| re.full(&text).is_some())?.1;
        let number = m.get(1).map(|n| if let Some(n) = n.strip_prefix('-') { -read(n) } else { read(n) });
        Some(Found { number, text, unit: &UNITS[unit] })
    };
    names.any.find_all(line).into_iter().filter_map(read).collect()
}

/// The unit as it is shown after a number. A word has a form for one, before ` ~ `, and one for more.
fn symbol(pack: &Pack, unit: &Unit, number: &str) -> &'static str {
    let own = pack.units.iter().find(|n| n.key == unit.key).and_then(|n| n.shown);
    match own.map(|o| o.split_once(" ~ ").unwrap_or((o, o))) {
        Some((one, more)) => {
            if number == "1" {
                one
            } else {
                more
            }
        }
        None => unit.symbol,
    }
}

pub fn respond(pack: &'static Pack, turn: &mut Turn) -> Replies {
    let mut line = pack.figures(&turn.n);
    if pack.script == Script::Hangul {
        // The scale comes before the number: 섭씨 30도, 시속 100km.
        line = re!(r"(섭씨|화씨|시속) ?(-?\d+(?:\.\d+)?) ?(도|km|킬로미터|마일)").replace(&line, |m| match m.str(1) {
            "시속" => format!("{} 시속 {}", m.str(2), if m.str(3) == "마일" { "마일" } else { "킬로미터" }),
            scale => format!("{} {scale}", m.str(2)),
        });
    }
    let units = found(pack, &line);
    let Some(first) = units.first() else {
        return Ok(vec![]);
    };
    let (amount, from, to, target) = if let Some(q) = units.iter().find(|u| u.number.is_some()) {
        let other = units.iter().find(|u| u.number.is_none() && u.unit.kind == q.unit.kind && u.unit.key != q.unit.key);
        let alone = re!(r"[\d\s.?!=-]*").full(&line.replacen(&q.text, "", 1)).is_some();
        let asks = pack.has("unit.ask", &turn.t) || pack.has("unit.howmany", &turn.t);
        // A time may be part of another question: how many metres in 3 seconds.
        let unlike = |u: &Found| u.number.is_none() && u.unit.kind != q.unit.kind && u.unit.kind != Time && q.unit.kind != Time;
        if other.is_none() && asks && units.iter().any(unlike) {
            return Reply::new(600, pack.tell(turn, "unit.unlike", &[])).only();
        }
        match other {
            Some(other) => (q.number.clone(), q.unit, other.unit, Some(&other.text)),
            None if alone || pack.has("unit.ask", &turn.t) => {
                let into = UNITS.iter().find(|u| u.key == q.unit.into).expect("a unit to show it in");
                (q.number.clone(), q.unit, into, None)
            }
            None => return Ok(vec![]),
        }
    } else if units.len() >= 2 && units[1].unit.kind == first.unit.kind && pack.has("unit.howmany", &turn.t) {
        // "How many minutes are there in an hour?"
        (Some(int(1)), units[1].unit, first.unit, None)
    } else {
        return Ok(vec![]);
    };
    let amount = amount.unwrap_or_else(|| int(1));
    let value = if from.kind == Heat { degrees(to.key, &kelvins(from.key, &amount)) } else { &amount * size(from) / size(to) };
    let shown = pack.number(&value);
    let sign = if shown.starts_with('≈') { "" } else { "= " };
    let amount = pack.number(&amount);
    let text = format!("{amount} {} {sign}{shown} {}", symbol(pack, from, &amount), symbol(pack, to, &shown));
    let reply = Reply::new(625, text);
    match target {
        Some(target) => reply.slot("unit", target, &turn.n.clone()).only(),
        None => reply.only(),
    }
}
