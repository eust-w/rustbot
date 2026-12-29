//! Sums in figures and words, percentages, halves, primes and factors.

use num_traits::ToPrimitive;
use rules::number::{decimal, int, Number};
use rules::runtime::{Replies, Reply, Turn};
use rules::sums::{calculate, factors, CalcError, Refused};

use crate::pack::{read, Pack};
use crate::text::sentence;

/// The formula in the line, if there is nothing else in it.
fn formula(pack: &Pack, line: &str) -> Option<String> {
    let mut text = pack.replace("maths.ask", line, " ");
    for (key, sign) in [
        ("maths.squared", "**2"),
        ("maths.cubed", "**3"),
        ("maths.power", "**"),
        ("maths.root", "sqrt "),
        ("maths.times", "*"),
        ("maths.over", "/"),
        ("maths.plus", "+"),
        ("maths.minus", "-"),
    ] {
        text = pack.replace(key, &text, sign);
    }
    let text = re!(r"(?<=[\d)])\s*[x×·⋅х]\s*(?=[\d(√])").replace(&text, |_| "*".into());
    let text = text.replace('^', "**").replace(['÷', '∶'], "/").replace(['−', '–', '—'], "-").replace('√', "sqrt ");
    let text = re!(r"(?<=\d) : (?=\d)").replace(&text, |_| "/".into());
    // The root is of the number right after it.
    let text = re!(r"sqrt\s*(\d+(?:\.\d+)?)").replace(&text, |m| format!("sqrt({})", m.str(1)));
    let text = re!(r"[=?!.¿¡:,\s]+$|^[=?!.¿¡:,\s]+").remove(&text);
    let sum: String = text.split_whitespace().collect();
    // Two numbers with nothing between them are not one number, and neither is a date a sum.
    let apart = re!(r"\d\s+[\d.]").is_match(&text);
    let date = re!(r"^\d{1,4}([-/.])\d{1,2}\1\d{1,4}$|^24/7$").is_match(&sum);
    let whole = re!(r"[-+*/().\d]*(?:sqrt[-+*/().\d]*)*").full(&sum).is_some();
    (whole && !apart && !date && re!(r"\d").is_match(&sum) && re!(r"sqrt|[-+*/]").is_match(&sum)).then_some(sum)
}

/// A formula as it is written by hand.
fn shown(pack: &Pack, formula: &str) -> String {
    let text =
        re!(r"(\d+)\.(\d+)").replace(formula, |m| pack.number(&decimal(m.text()).unwrap_or_else(|| int(0))).replace("≈ ", ""));
    let text = re!(r"sqrt\(([\d.,]+)\)").replace(&text, |m| format!("√{}", m.str(1)));
    let text = text.replace("**", "^").replace("sqrt", "√");
    re!(r"(?<=[\d)])([-+*/])").replace(&text, |m| match m.str(1) {
        "*" => " × ".into(),
        "/" => " ÷ ".into(),
        sign => format!(" {sign} "),
    })
}

fn equals(pack: &Pack, left: &str, value: &Number) -> String {
    let value = pack.number(value);
    if value.starts_with('≈') {
        format!("{left} {value}")
    } else {
        format!("{left} = {value}")
    }
}

fn refusal(why: Refused) -> &'static str {
    match why {
        Refused::DividedByZero | Refused::ZeroToNegative => "maths.zero",
        Refused::PowerOfNegative | Refused::RootOfNegative => "maths.negative_root",
        Refused::TooBig => "maths.big",
    }
}

/// The number kept for "and times 3?".
fn keep(value: &Number) -> String {
    if value.is_integer() {
        value.to_string()
    } else {
        format!("({value})")
    }
}

pub fn respond(pack: &Pack, turn: &mut Turn) -> Replies {
    let line = pack.figures(&turn.n);
    if !line.contains(|c: char| c.is_ascii_digit()) {
        return Ok(vec![]);
    }
    // Korean says a power as "2's 10-square".
    let line = re!(r"(\d+)의 ?(\d+) ?제곱").replace(&line, |m| format!("{}**{}", m.str(1), m.str(2)));
    if let Some((p, m)) = pack.patterns("maths.percent").iter().find_map(|p| Some((p, p.re.search(&line)?))) {
        // Korean has them the other way round: 200의 15%.
        let part_first = p.source.find('%') < p.source.rfind("{n}");
        let (part, of) = if part_first { (m.str(1), m.str(2)) } else { (m.str(2), m.str(1)) };
        let (part, of) = (read(part), read(of));
        let value = &part * &of / int(100);
        let left = format!("{}% × {}", pack.number(&part), pack.number(&of));
        return Reply::new(630, equals(pack, &left, &value)).last_number(keep(&value)).only();
    }
    for (key, by, sign) in [("maths.half", 2, "÷"), ("maths.double", 2, "×"), ("maths.triple", 3, "×")] {
        if let Some(m) = pack.find(key, &line) {
            let n = read(m.str(1));
            let value = if sign == "÷" { &n / int(by) } else { &n * int(by) };
            let left = format!("{} {sign} {by}", pack.number(&n));
            return Reply::new(620, equals(pack, &left, &value)).last_number(keep(&value)).only();
        }
    }
    for key in ["maths.prime", "maths.factors"] {
        let Some(n) = pack.find(key, &line).and_then(|m| read(m.str(1)).to_integer().to_u64()) else { continue };
        let name = n.to_string();
        let reply = match factors(n.min(1_000_000_000_000)) {
            _ if n > 1_000_000_000_000 => pack.tell(turn, "maths.big", &[]),
            _ if n < 2 => pack.tell(turn, "maths.one", &[("n", &name)]),
            f if f.len() == 1 => pack.tell(turn, "maths.is_prime", &[("n", &name)]),
            f => {
                let key = if key == "maths.prime" { "maths.not_prime" } else { "maths.factors_are" };
                pack.tell(turn, key, &[("n", &name), ("factors", &f.join(" × "))])
            }
        };
        return Reply::new(620, sentence(&reply)).last_number(name).only();
    }
    let Some(mut sum) = formula(pack, &pack.replace("maths.then", &line, " ")).or_else(|| formula(pack, &line)) else {
        return Ok(vec![]);
    };
    // "And times 3?" goes on from the last result.
    if re!(r"^(?:[*/]+|[-+])[\d.(]+[^-+*/]*$").is_match(&sum) {
        match &turn.memory.last_number {
            Some(last) => sum.insert_str(0, last),
            None => return Ok(vec![]),
        }
    }
    match calculate(&sum) {
        Ok(value) => Reply::new(620, equals(pack, &shown(pack, &sum), &value)).last_number(keep(&value)).only(),
        Err(CalcError::Bad(why)) => Reply::new(620, pack.tell(turn, refusal(why), &[])).only(),
        Err(CalcError::NotASum) => Ok(vec![]),
    }
}
