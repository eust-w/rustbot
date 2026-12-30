//! Other ways to say a thing: the line is put as the rules know it, by `data/rewrites.txt`, and asked again.

use std::sync::LazyLock;

use rules::re::Re;
use rules::runtime::{Replies, Turn};
use rules::text::data_lines;

use crate::{ENGINE, UNSURE};

static REWRITES: LazyLock<Vec<(Re, &'static str)>> = LazyLock::new(|| {
    data_lines(include_str!("../data/rewrites.txt"))
        .map(|line| {
            let (pattern, plain) = line.split_once("=>").expect("pattern => replacement");
            (Re::new(pattern.trim()), plain.trim())
        })
        .collect()
});

fn rewrite(text: &str) -> String {
    REWRITES.iter().fold(text.to_string(), |text, (pattern, plain)| {
        pattern.replace(&text, |m| if plain.contains("$1") { plain.replace("$1", m.str(1)) } else { plain.to_string() })
    })
}

/// The parts of a line between commas and spaces: 「居里夫人是哪国人啊 法国吗」 asks one thing and guesses.
fn clauses(turn: &Turn) -> Vec<String> {
    let parts = re!("[,。?!、;:~…\\s]+|\\.{2,}").split(&turn.raw);
    let long = |p: &&String| p.chars().count() >= 4;
    if parts.iter().filter(|p| !p.is_empty()).count() < 2 {
        vec![]
    } else {
        parts.iter().filter(long).cloned().collect()
    }
}

pub fn respond(turn: &mut Turn) -> Replies {
    if turn.again {
        return Ok(vec![]);
    }
    let mut ways = Vec::new();
    let mut add = |text: &str| {
        let core = bot_cn::text::core(&bot_cn::text::normalize(text));
        for way in [rewrite(&core), core] {
            if way != turn.core && way.chars().count() > 1 && !ways.contains(&way) {
                ways.push(way);
            }
        }
    };
    add(&turn.raw);
    clauses(turn).iter().for_each(|c| add(c));
    let mut found = Vec::new();
    for way in ways {
        found.extend(turn.ask(&bot_cn::ENGINE, &way));
        found.extend(turn.ask(&ENGINE, &way));
    }
    let best = found.into_iter().filter(|r| r.score > UNSURE && r.module != Some("fallback")).max_by_key(|r| r.score);
    // What the line says as it stands comes first.
    Ok(best
        .map(|mut r| {
            r.score = (r.score - 100).max(UNSURE + 1);
            r
        })
        .into_iter()
        .collect())
}
