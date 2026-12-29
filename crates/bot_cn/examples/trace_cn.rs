//! Every turn in full, for `tools/parity_cn.py`: reads one message per line (a blank line starts a new
//! conversation) and prints the reply, the module, every candidate and the memory. `NOW` sets the clock.
use std::fmt::Write as _;
use std::io::{BufRead, Write as _};

use bot_cn::runtime::{Game, Memory};

fn list(items: &[String]) -> String {
    items.join(",")
}

fn show(memory: &Memory) -> String {
    let mut out = String::new();
    let mut put = |key: &str, value: Option<String>| {
        if let Some(value) = value.filter(|v| !v.is_empty()) {
            write!(out, "{key}={value};").expect("a String");
        }
    };
    let u = &memory.user;
    for (key, value) in [("name", &u.name), ("surname", &u.surname), ("city", &u.city), ("home", &u.home)] {
        put(key, value.clone());
    }
    for (key, value) in [("job", &u.job), ("birthday", &u.birthday), ("pet", &u.pet)] {
        put(key, value.clone());
    }
    put("age", u.age.map(|a| a.to_string()));
    put("others", Some(list(&u.others.iter().map(|(a, b)| format!("{a}:{b}")).collect::<Vec<_>>())));
    for (key, value) in [("likes", &u.likes), ("dislikes", &u.dislikes), ("allergies", &u.allergies), ("notes", &u.notes)] {
        put(key, Some(list(value)));
    }
    put("topic", memory.topic.clone());
    put("poem", memory.poem.clone());
    put("last_number", memory.last_number.clone());
    put("riddles_seen", Some(list(&memory.riddles_seen.iter().map(usize::to_string).collect::<Vec<_>>())));
    put("slot", memory.slot.as_ref().map(|s| format!("{}:{}:{}", s.kind, s.old, s.question)));
    put(
        "game",
        memory.game.as_ref().map(|g| match g {
            Game::Riddle { index } => format!("谜语:{index}"),
            Game::Guess { number, tries } => format!("猜数字:{number}:{tries}"),
            Game::Chain { last, used } => format!("接龙:{last}:{}", list(used)),
        }),
    );
    out
}

fn main() {
    let now = std::env::var("NOW").ok().map(|t| t.parse().expect("NOW as 2026-12-28T09:05:00"));
    let mut memory = Memory::default();
    pyrt::builtins::seed(1);
    let mut out = std::io::stdout().lock();
    for line in std::io::stdin().lock().lines().map_while(Result::ok) {
        if line.is_empty() {
            memory = Memory::default();
            pyrt::builtins::seed(1);
            continue;
        }
        let answer = match now {
            Some(now) => bot_cn::turn_at(&line, &mut memory, now),
            None => bot_cn::turn(&line, &mut memory),
        };
        let candidates: Vec<String> =
            answer.candidates.iter().map(|c| format!("{} {} {}", c.score, c.module.unwrap_or("None"), c.text)).collect();
        let fields = [answer.reply, answer.module.unwrap_or("None").into(), candidates.join(" | "), show(&memory)];
        let fields = fields.map(|f| f.replace(['\n', '\t', '\r', '\u{85}', '\u{2028}', '\u{2029}'], " "));
        writeln!(out, "{}", fields.join("\t")).expect("stdout");
    }
}
