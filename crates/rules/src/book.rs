//! Books of questions and answers, written as text files: small talk, feelings, safety and everyday
//! knowledge.
//!
//! The format, in which a `T` line opens an entry:
//!
//! ```text
//! [safety 900]          the module and base score of the entries below
//! T 水壶除水垢           the title, also used to match loosely
//! ? 水壶|热水壶 & 水垢    when it applies: every group between & must match, and what follows ! must not;
//!                       each is a regular expression, and ^…$ matches the whole line
//!                       (what follows !- is only cut out first: 「想死你了」 is not a wish to die, but a
//!                       real cry for help in the same line still counts)
//! = 回答                 a reply; of several, one is picked at random
//! + 多久 | 半小时。       a follow-up, by one of the names in [`Words::follow`]
//! ```

use std::collections::HashSet;

use crate::re::Re;
use crate::runtime::{pick, Replies, Reply, Turn};
use crate::text::data_lines;

/// What a language says and asks around its book.
pub struct Words {
    pub files: &'static [&'static str],
    pub normalize: fn(&str) -> String,
    /// The follow-up questions an entry can answer.
    pub follow: Vec<(&'static str, Re)>,
    /// The follow-up that asks for one more reply.
    pub another: &'static str,
    /// Words found in any question, which say nothing about what it is on.
    pub common: Re,
    /// The user's name, as put before a reply.
    pub address: fn(&str) -> String,
    /// Whether the language puts spaces between its words. A word of it is several letters long, so a
    /// letter says less about how closely a rule fits, and titles are compared by word.
    pub spaced: bool,
    /// Said when an entry has no answer to a follow-up, from its title.
    pub unsure: fn(&str) -> String,
    /// Said when a line is only like an entry, from its title and reply.
    pub perhaps: fn(&str, &str) -> String,
}

pub struct Book {
    words: Words,
    pub entries: Vec<Entry>,
}

pub struct Rule {
    pub groups: Vec<Re>,
    banned: Option<Re>,
    ignored: Option<Re>,
}

impl Rule {
    fn new(line: &str) -> Rule {
        let (line, ignored) = line.split_once(" !- ").unwrap_or((line, ""));
        let (wanted, banned) = line.split_once(" ! ").unwrap_or((line, ""));
        let optional = |p: &str| (!p.is_empty()).then(|| Re::new(p.trim()));
        Rule {
            groups: wanted.split(" & ").map(|g| Re::new(g.trim())).collect(),
            banned: optional(banned),
            ignored: optional(ignored),
        }
    }

    /// How closely the rule fits: the more characters it matches, the more specific it is.
    fn score(&self, turn: &Turn, whole: &str, spaced: bool) -> Option<i64> {
        if self.banned.as_ref().is_some_and(|b| turn.has(b)) {
            return None;
        }
        let cut = |text: &str| self.ignored.as_ref().map(|r| r.remove(text));
        let (core, all) = (cut(&turn.core), cut(whole));
        let (core, all) = (core.as_deref().unwrap_or(&turn.core), all.as_deref().unwrap_or(whole));
        let matched = self.groups.iter().map(|g| {
            let m = g.search(core).or_else(|| g.search(all))?;
            Some((m.end - m.start).max(1) as i64)
        });
        let matched = matched.sum::<Option<i64>>()?;
        let fit = if spaced { 4 * matched.min(30) } else { 10 * matched.min(12) };
        Some(fit + 5 * self.groups.len() as i64)
    }
}

pub struct Entry {
    pub title: &'static str,
    /// The title as [`Words::normalize`] leaves it.
    plain: String,
    pairs: HashSet<String>,
    pub module: &'static str,
    base: i64,
    pub rules: Vec<Rule>,
    pub replies: Vec<&'static str>,
    pub more: Vec<(&'static str, &'static str)>,
}

impl Entry {
    fn score(&self, turn: &Turn, spaced: bool) -> Option<i64> {
        let whole = if self.module == "safety" { &turn.full } else { &turn.t };
        let title = (turn.core == self.plain).then_some(self.base); // the title alone, such as 「五行」
        let rules = self.rules.iter().filter_map(|r| Some(self.base + r.score(turn, whole, spaced)?));
        rules.chain(title).max()
    }
}

/// What a text is compared by: its words, or without spaces its pairs of neighbouring characters. Words
/// found in any question, such as 怎么, go first, so that 「火锅油怎么洗」 is not like 「怎么洗手」.
fn pairs(words: &Words, text: &str) -> HashSet<String> {
    let text = words.common.replace(text, |_| " ".into());
    if words.spaced {
        return text.split_whitespace().map(String::from).collect();
    }
    let text: Vec<char> = text.chars().collect();
    text.windows(2).filter(|w| !w.contains(&' ')).map(|w| w.iter().collect()).collect()
}

impl Book {
    /// Read the files. They come with the program, so a mistake in them is a bug.
    pub fn new(words: Words) -> Book {
        let mut entries: Vec<Entry> = Vec::new();
        for file in words.files {
            let (mut module, mut base) = ("talk", 100);
            for line in data_lines(file) {
                if let Some(head) = line.strip_prefix('[') {
                    let (name, score) = head.trim_end_matches(']').split_once(' ').expect("[module score]");
                    (module, base) = (name, score.trim().parse().expect("a score"));
                    continue;
                }
                let (kind, body) = line.split_once(' ').unwrap_or((line, ""));
                if kind == "T" {
                    let (plain, rules) = ((words.normalize)(body), Vec::new());
                    let pairs = pairs(&words, &plain);
                    entries.push(Entry { title: body, plain, pairs, module, base, rules, replies: Vec::new(), more: Vec::new() });
                    continue;
                }
                let entry = entries.last_mut().expect("a T line first");
                match kind {
                    "?" => entry.rules.push(Rule::new(body)),
                    "=" => entry.replies.push(body),
                    "+" => {
                        let (key, answer) = body.split_once(" | ").expect("+ question | answer");
                        assert!(words.follow.iter().any(|f| f.0 == key), "unknown follow-up: {line}");
                        entry.more.push((key, answer));
                    }
                    _ => panic!("not a line of an entry: {line}"),
                }
            }
        }
        Book { words, entries }
    }

    /// The knowledge entry whose title is most like the line, by how much of the title is in it.
    fn nearest(&self, text: &str) -> Option<(f64, &Entry)> {
        let pairs = pairs(&self.words, text);
        let mut best: Option<(f64, &Entry)> = None;
        for entry in self.entries.iter().filter(|e| e.module == "knowledge") {
            let shared = pairs.intersection(&entry.pairs).count();
            let likeness = shared as f64 / entry.pairs.len().max(1) as f64;
            if shared >= 2 && best.is_none_or(|b| likeness > b.0) {
                best = Some((likeness, entry));
            }
        }
        best
    }

    fn fill(&self, turn: &Turn, text: &str) -> String {
        text.replace("{name}", &turn.memory.user.name.as_ref().map_or(String::new(), |n| (self.words.address)(n)))
    }

    pub fn respond(&self, turn: &mut Turn) -> Replies {
        let mut found = Vec::new();
        for entry in self.entries.iter() {
            if let Some(score) = entry.score(turn, self.words.spaced).filter(|s| *s != 0) {
                let text = self.fill(turn, pick(&entry.replies, turn.memory));
                found.push(Reply::new(score, text).topic(entry.title).module(entry.module));
            }
        }
        let topic = turn.memory.topic.as_deref().and_then(|t| self.entries.iter().rfind(|e| e.title == t));
        if let Some(topic) = topic {
            for (key, pattern) in self.words.follow.iter() {
                if !turn.whole(pattern) {
                    continue;
                }
                let reply = if let Some((_, answer)) = topic.more.iter().rfind(|m| m.0 == *key) {
                    Reply::new(420, *answer)
                } else if *key == self.words.another && topic.replies.len() > 1 {
                    Reply::new(410, self.fill(turn, pick(&topic.replies, turn.memory)))
                } else if topic.module == "knowledge" {
                    Reply::new(300, (self.words.unsure)(topic.title))
                } else {
                    continue;
                };
                found.push(reply.topic(topic.title).module(topic.module));
            }
        }
        if found.is_empty() {
            if let Some((_, entry)) = self.nearest(&turn.t).filter(|b| b.0 >= 0.6) {
                let text = (self.words.perhaps)(entry.title, entry.replies[0]);
                found.push(Reply::new(60, text).topic(entry.title).module(entry.module));
            }
        }
        Ok(found)
    }
}
