//! The questions and answers written in `data/talk_*.txt` and `data/know_*.txt`: small talk, feelings,
//! safety and everyday knowledge.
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
//! + 多久 | 半小时。       a follow-up: 多久 / 为什么 / 还有 / 怎么 / 注意 / 多少
//! ```

use std::collections::HashSet;
use std::sync::LazyLock;

use crate::re::Re;
use crate::runtime::{pick, Replies, Reply, Turn};
use crate::text::{data_lines, normalize};

const FILES: [&str; 5] = [
    include_str!("../../data/know_home.txt"),
    include_str!("../../data/know_life.txt"),
    include_str!("../../data/know_more.txt"),
    include_str!("../../data/know_world.txt"),
    include_str!("../../data/talk_main.txt"),
];

/// The follow-up questions an entry can answer.
static FOLLOW: LazyLock<[(&str, Re); 6]> = LazyLock::new(|| {
    [
        ("多久", "(?:(?:大概|大约|一般|那)?(?:要|需要|得)?(?:多久|多长时间|几天|几分钟|几个小时)(?:能好|才行|呢)?)"),
        ("为什么", "(?:这?是?(?:为什么|为啥|为何|什么原因|什么原理|咋回事|怎么回事)(?:呢|会这样|这样)?)"),
        (
            "还有",
            "(?:(?:那)?(?:还有(?:呢|吗|别的吗|其他的?吗|什么|别的办法吗|其他办法吗|没有别的办法)?|有别的办法吗|换一个|再来一个|再说一个|继续|然后呢|接着呢))",
        ),
        ("怎么", "(?:(?:那)?(?:具体)?(?:要|该|应该)?(?:怎么做|怎么办|怎么弄|咋办|咋做|如何做)(?:呢)?)"),
        ("注意", "(?:(?:那)?(?:要|需要|有什么|有啥)?(?:注意什么|注意啥|注意事项|要注意的吗|需要注意的吗)(?:吗|呢)?)"),
        ("多少", "(?:(?:那)?(?:要|需要|放|加|吃|喝)?(?:多少|几个|多少量)(?:呢|合适)?)"),
    ]
    .map(|(key, pattern)| (key, Re::new(pattern)))
});

struct Rule {
    groups: Vec<Re>,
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
    fn score(&self, turn: &Turn, whole: &str) -> Option<i64> {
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
        Some(10 * matched.min(12) + 5 * self.groups.len() as i64)
    }
}

struct Entry {
    title: &'static str,
    /// The title as [`normalize`] leaves it.
    plain: String,
    pairs: HashSet<[char; 2]>,
    module: &'static str,
    base: i64,
    rules: Vec<Rule>,
    replies: Vec<&'static str>,
    more: Vec<(&'static str, &'static str)>,
}

impl Entry {
    fn score(&self, turn: &Turn) -> Option<i64> {
        let whole = if self.module == "safety" { &turn.full } else { &turn.t };
        let title = (turn.core == self.plain).then_some(self.base); // the title alone, such as 「五行」
        let rules = self.rules.iter().filter_map(|r| Some(self.base + r.score(turn, whole)?));
        rules.chain(title).max()
    }
}

static ENTRIES: LazyLock<Vec<Entry>> = LazyLock::new(|| {
    let mut entries: Vec<Entry> = Vec::new();
    for file in FILES {
        let (mut module, mut base) = ("talk", 100);
        for line in data_lines(file) {
            if let Some(head) = line.strip_prefix('[') {
                let (name, score) = head.trim_end_matches(']').split_once(' ').expect("[module score]");
                (module, base) = (name, score.trim().parse().expect("a score"));
                continue;
            }
            let (kind, body) = line.split_once(' ').unwrap_or((line, ""));
            if kind == "T" {
                let (plain, rules) = (normalize(body), Vec::new());
                let pairs = pairs(&plain);
                entries.push(Entry { title: body, plain, pairs, module, base, rules, replies: Vec::new(), more: Vec::new() });
                continue;
            }
            let entry = entries.last_mut().expect("a T line first");
            match kind {
                "?" => entry.rules.push(Rule::new(body)),
                "=" => entry.replies.push(body),
                "+" => {
                    let (key, answer) = body.split_once(" | ").expect("+ question | answer");
                    assert!(FOLLOW.iter().any(|f| f.0 == key), "unknown follow-up: {line}");
                    entry.more.push((key, answer));
                }
                _ => panic!("not a line of an entry: {line}"),
            }
        }
    }
    entries
});

/// The pairs of neighbouring characters. Words found in any question, such as 怎么, go first, so that
/// 「火锅油怎么洗」 is not like 「怎么洗手」.
fn pairs(text: &str) -> HashSet<[char; 2]> {
    let text: Vec<char> =
        re!("为什么|怎么办?|什么|多久|多少|是不是|可以|[的了吗呢是在有]").replace(text, |_| " ".into()).chars().collect();
    text.windows(2).filter(|w| !w.contains(&' ')).map(|w| [w[0], w[1]]).collect()
}

/// The knowledge entry whose title is most like the line, by how much of the title is in it.
fn nearest(text: &str) -> Option<(f64, &'static Entry)> {
    let pairs = pairs(text);
    let mut best: Option<(f64, &Entry)> = None;
    for entry in ENTRIES.iter().filter(|e| e.module == "knowledge") {
        let shared = pairs.intersection(&entry.pairs).count();
        let likeness = shared as f64 / entry.pairs.len().max(1) as f64;
        if shared >= 2 && best.is_none_or(|b| likeness > b.0) {
            best = Some((likeness, entry));
        }
    }
    best
}

fn fill(turn: &Turn, text: &str) -> String {
    text.replace("{name}", &turn.memory.user.name.as_ref().map_or(String::new(), |n| format!("{n}，")))
}

pub fn respond(turn: &mut Turn) -> Replies {
    let mut found = Vec::new();
    for entry in ENTRIES.iter() {
        if let Some(score) = entry.score(turn).filter(|s| *s != 0) {
            let text = fill(turn, pick(&entry.replies, turn.memory));
            found.push(Reply::new(score, text).topic(entry.title).module(entry.module));
        }
    }
    let topic = turn.memory.topic.as_deref().and_then(|t| ENTRIES.iter().rfind(|e| e.title == t));
    if let Some(topic) = topic {
        for (key, pattern) in FOLLOW.iter() {
            if !turn.whole(pattern) {
                continue;
            }
            let reply = if let Some((_, answer)) = topic.more.iter().rfind(|m| m.0 == *key) {
                Reply::new(420, *answer)
            } else if *key == "还有" && topic.replies.len() > 1 {
                Reply::new(410, fill(turn, pick(&topic.replies, turn.memory)))
            } else if topic.module == "knowledge" {
                Reply::new(300, format!("关于「{}」，我知道的就是刚才那些，这一点我没有把握，不想瞎说。", topic.title))
            } else {
                continue;
            };
            found.push(reply.topic(topic.title).module(topic.module));
        }
    }
    if found.is_empty() {
        if let Some((_, entry)) = nearest(&turn.t).filter(|b| b.0 >= 0.6) {
            let text = format!("你想问的大概是「{}」：{}", entry.title, entry.replies[0]);
            found.push(Reply::new(60, text).topic(entry.title).module(entry.module));
        }
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{turn, Memory};

    #[test]
    fn every_entry_has_rules_and_replies_and_its_own_title() {
        let mut titles = HashSet::new();
        for e in ENTRIES.iter() {
            assert!(!e.rules.is_empty() && !e.replies.is_empty() && titles.insert(e.title), "{}", e.title);
        }
    }

    #[test]
    fn no_group_matches_nothing() {
        for e in ENTRIES.iter() {
            assert!(e.rules.iter().flat_map(|r| &r.groups).all(|g| !g.is_match("")), "{}", e.title);
        }
    }

    #[test]
    fn almost_every_knowledge_title_finds_its_own_entry() {
        let missed = ENTRIES.iter().filter(|e| {
            let mut memory = Memory::default();
            turn(e.title, &mut memory);
            e.module == "knowledge" && memory.topic.as_deref() != Some(e.title)
        });
        assert!(missed.count() <= ENTRIES.len() / 25);
    }

    #[test]
    fn only_checked_phone_numbers_are_given() {
        let known = ["12315", "12320", "12333", "12338", "12345", "12355", "12356", "12367", "12378", "12393", "95598", "96110"];
        for e in ENTRIES.iter() {
            for reply in e.replies.iter().chain(e.more.iter().map(|m| &m.1)) {
                for m in re!(r"(?<![\d.])(?:123\d\d|9[56]\d{3})(?!\d)").find_all(reply) {
                    assert!(known.contains(&m.text()), "{}: {}", e.title, m.text());
                }
            }
        }
    }
}
