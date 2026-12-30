//! The entry that is most like the line, when no rule fits: by the pairs of characters they share, where a
//! rare pair counts for more. It is offered as a guess.

use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

use bot_cn::text::normalize;
use rules::runtime::{Replies, Reply, Turn};
use rules::text::data_lines;

use crate::book;

/// How much of the line has to be found in an entry.
const ENOUGH: f64 = 0.62;

struct Entry {
    title: &'static str,
    reply: &'static str,
    /// The pairs of its title and rules, and those only in its replies.
    named: HashSet<String>,
    told: HashSet<String>,
}

struct Index {
    entries: Vec<Entry>,
    /// In how many entries a pair is.
    known: HashMap<String, usize>,
}

fn pairs(text: &str) -> HashSet<String> {
    let common = re!("为什么|怎么办?|怎样|如何|什么|多久|多少|是不是|可不可以|可以|能不能|应该|一下|有没有|需要|我家|[的了吗呢是在有我你会能要和把被想个就都很]");
    let text: Vec<char> = common.replace(&normalize(text), |_| " ".into()).chars().collect();
    let chinese = |c: &char| ('\u{4e00}'..='\u{9fff}').contains(c) || c.is_ascii_alphanumeric();
    text.windows(2).filter(|w| w.iter().all(chinese)).map(|w| w.iter().collect()).collect()
}

static INDEX: LazyLock<Index> = LazyLock::new(|| {
    let mut entries: Vec<Entry> = Vec::new();
    let mut knowledge = false;
    for line in bot_cn::scripted::FILES.iter().chain(&book::FILES).flat_map(|f| data_lines(f)) {
        if line.starts_with('[') {
            knowledge = line.starts_with("[knowledge");
            continue;
        }
        let Some((kind, body)) = line.split_once(' ').filter(|_| knowledge) else { continue };
        if kind == "T" {
            entries.push(Entry { title: body, reply: "", named: pairs(body), told: HashSet::new() });
            continue;
        }
        let entry = entries.last_mut().expect("a T line first");
        match kind {
            "?" => entry.named.extend(pairs(body.split(" !").next().unwrap_or(body))),
            "=" => {
                entry.told.extend(pairs(body));
                if entry.reply.is_empty() {
                    entry.reply = body;
                }
            }
            _ => {}
        }
    }
    let mut known = HashMap::new();
    for pair in entries.iter().flat_map(|e| e.named.union(&e.told)) {
        *known.entry(pair.clone()).or_default() += 1;
    }
    Index { entries, known }
});

pub fn respond(turn: &mut Turn) -> Replies {
    let asked = pairs(&turn.core);
    if turn.again || !turn.question || asked.len() < 2 {
        return Ok(vec![]);
    }
    let count = INDEX.entries.len() as f64;
    let weight = |pair: &String| (count / (INDEX.known.get(pair).copied().unwrap_or(0) as f64 + 0.5)).ln();
    let all: f64 = asked.iter().map(weight).sum();
    let likeness = |e: &Entry| {
        let of = |pair: &String| {
            if e.named.contains(pair) {
                1.0
            } else if e.told.contains(pair) {
                0.5
            } else {
                0.0
            }
        };
        // Something of what the entry is about has to be there, not only words of its reply.
        let named = asked.iter().any(|p| e.named.contains(p));
        if named {
            asked.iter().map(|p| of(p) * weight(p)).sum::<f64>() / all
        } else {
            0.0
        }
    };
    let best = INDEX.entries.iter().map(|e| (likeness(e), e)).max_by(|a, b| a.0.total_cmp(&b.0));
    let best = best.filter(|b| b.0 >= ENOUGH);
    Ok(best
        .map(|(_, e)| Reply::new(58, format!("你想问的大概是「{}」：{}", e.title, e.reply)).topic(e.title))
        .into_iter()
        .collect())
}
