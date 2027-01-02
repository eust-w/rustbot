//! What people ask in many words: `data/asked.txt` gives, for one thing, a dozen or two ways of asking and
//! one reply. A line is compared with all the ways of asking for each thing by the characters and pairs of
//! characters they share, where a rare one counts for more. The closest is answered if it is close, and
//! clearly closer than the next: a line that is as much like two things is about neither for sure.

use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};
use std::sync::LazyLock;

use rules::runtime::{Replies, Reply, Turn};
use rules::text::data_lines;

use crate::book;

/// By character or pair: what it weighs, and the entries it is in, with its share of each.
type Found = HashMap<(char, char), (f32, Vec<(u32, f32)>), BuildHasherDefault<Quick>>;

/// A hash for two characters. The usual one takes most of the time to read the file.
#[derive(Default)]
struct Quick(u64);

impl Hasher for Quick {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        bytes.iter().for_each(|b| self.write_u32(u32::from(*b)));
    }

    fn write_u32(&mut self, n: u32) {
        self.0 = (self.0.rotate_left(5) ^ u64::from(n)).wrapping_mul(0x517c_c1b7_2722_0a95);
    }
}

struct Entry {
    title: &'static str,
    reply: &'static str,
}

struct Index {
    entries: Vec<Entry>,
    /// How many are of this file.
    asked: usize,
    /// The entries of the books come after those of this file, by title.
    books: HashMap<&'static str, usize>,
    found: Found,
}

/// The entry closest to a line.
pub struct Closest {
    /// How close it is, from 0 to 1, and how much closer than the next.
    pub like: f32,
    pub ahead: f32,
    pub title: &'static str,
    pub reply: &'static str,
}

/// Words found in any question, which say nothing about what it is on. A longer one comes before its start.
const COMMON: [&str; 41] = [
    "怎么办",
    "怎么",
    "怎样",
    "如何",
    "咋办",
    "咋整",
    "咋",
    "什么",
    "为什么",
    "为啥",
    "啥",
    "是不是",
    "能不能",
    "可不可以",
    "有没有",
    "可以",
    "应该",
    "一下",
    "请问",
    "到底",
    "的",
    "了",
    "吗",
    "呢",
    "啊",
    "呀",
    "吧",
    "嘛",
    "么",
    "是",
    "有",
    "我",
    "你",
    "个",
    "就",
    "都",
    "很",
    "还",
    "也",
    "怎",
    "哦",
];

/// The characters and pairs of a line, each once. A character alone is a pair with nothing.
fn parts(text: &str) -> Vec<(char, char)> {
    let (mut all, mut before, mut rest) = (Vec::new(), None, text);
    while let Some(c) = rest.chars().next() {
        let common = if c.is_ascii() { None } else { COMMON.iter().find(|w| rest.starts_with(**w)) };
        rest = &rest[common.map_or(c.len_utf8(), |w| w.len())..];
        let said = common.is_none() && (('\u{4e00}'..='\u{9fff}').contains(&c) || c.is_ascii_alphanumeric());
        if !said {
            before = None;
            continue;
        }
        let c = c.to_ascii_lowercase();
        all.push((c, '\0'));
        all.extend(before.map(|b| (b, c)));
        before = Some(c);
    }
    all.sort_unstable();
    all.dedup();
    all
}

/// What a part says of what a line is about: the fewer entries have it, the more.
fn weight(known: usize, all: usize) -> f32 {
    ((all as f32 + 1.0) / (known as f32 + 0.5)).ln()
}

/// The lines of the books, as those of this file: what a rule looks for is a way of asking.
/// Only an entry that tells how things are has its reply taken up: small talk is for the rules.
fn books() -> impl Iterator<Item = (&'static str, &'static str, String)> {
    let mut knowledge = false;
    let lines = bot_cn::scripted::FILES.iter().chain(&book::FILES).flat_map(|f| data_lines(f));
    lines.filter_map(move |line| {
        let (kind, body) = line.split_once(' ')?;
        if line.starts_with('[') {
            knowledge = kind == "[knowledge";
        }
        let text = match kind {
            // The signs of a regular expression part its words.
            "?" => body.split(" ! ").next()?.into(),
            "T" | "=" => body.into(),
            _ => return None,
        };
        let kind = match kind {
            "?" => "~",
            "=" if !knowledge => "~",
            _ => kind,
        };
        Some((kind, body, text))
    })
}

static INDEX: LazyLock<Index> = LazyLock::new(|| {
    let mut entries: Vec<Entry> = Vec::new();
    let mut books_at = HashMap::new();
    let mut found = Found::default();
    let mut add = |entry: usize, kind: &str, body: &str| {
        let counts = match kind {
            "T" => 2.0,
            "=" => 0.3,
            _ => 1.0,
        };
        for part in parts(body) {
            let places = &mut found.entry(part).or_default().1;
            match places.last_mut().filter(|p| p.0 == entry as u32) {
                Some(place) => place.1 += counts,
                None => places.push((entry as u32, counts)),
            }
        }
    };
    for line in data_lines(include_str!("../data/asked.txt")) {
        let (kind, body) = line.split_once(' ').expect("a kind and a text");
        match kind {
            "T" => entries.push(Entry { title: body, reply: "" }),
            "=" => entries.last_mut().expect("a T line first").reply = body,
            _ => {}
        }
        add(entries.len() - 1, kind, body);
    }
    let asked = entries.len();
    for (kind, body, text) in books() {
        if kind == "T" {
            books_at.insert(body, entries.len());
            entries.push(Entry { title: body, reply: "" });
        } else if kind == "=" && entries.last().is_some_and(|e| e.reply.is_empty()) {
            entries.last_mut().expect("a T line first").reply = body;
        }
        add(entries.len() - 1, kind, &text);
    }
    let mut long = vec![0.0f32; entries.len()];
    for (weighs, places) in found.values_mut() {
        *weighs = weight(places.len(), entries.len());
        for (i, share) in places {
            *share = share.ln_1p() * *weighs;
            long[*i as usize] += *share * *share;
        }
    }
    for (i, share) in found.values_mut().flat_map(|f| &mut f.1) {
        *share /= long[*i as usize].sqrt();
    }
    Index { entries, asked, books: books_at, found }
});

/// How close a line is to every entry, from 0 to 1.
fn likeness(text: &str) -> Vec<f32> {
    let index = &*INDEX;
    let (mut like, mut long) = (vec![0.0f32; index.entries.len()], 0.0f32);
    for part in parts(text) {
        let Some((weighs, places)) = index.found.get(&part) else {
            long += weight(0, index.entries.len()).powi(2);
            continue;
        };
        long += weighs * weighs;
        for (i, share) in places {
            like[*i as usize] += weighs * share;
        }
    }
    let long = long.sqrt().max(f32::MIN_POSITIVE);
    like.iter_mut().for_each(|l| *l /= long);
    like
}

/// The entry closest to a line, put as [`Turn::core`].
pub fn closest(text: &str) -> Option<Closest> {
    of(&likeness(text))
}

/// Whether two things are so much alike that either answers a question about the other: 「冰箱除味」 and
/// 「冰箱异味怎么去除」. Being close to both is no doubt about what is asked.
fn kin(a: &str, b: &str) -> bool {
    let (a, b) = (parts(a), parts(b));
    let both = a.iter().filter(|p| b.contains(p)).count();
    // A name is most of a short title, and there are many things to ask about one person.
    both >= 5 && 200 * both >= KIN * (a.len() + b.len())
}

/// The closest of this file or of the books. The two tell of some of the same things, so an entry has to be
/// ahead only of the others of its own.
fn of(like: &[f32]) -> Option<Closest> {
    let index = &*INDEX;
    let first = |places: std::ops::Range<usize>| {
        let mut near = places.map(|i| (like[i], &index.entries[i])).filter(|n| n.0 > 0.0).collect::<Vec<_>>();
        // Only the first few can matter, and sorting them all would take longer than all the rest.
        let few = 6.min(near.len());
        if few < near.len() {
            near.select_nth_unstable_by(few, |a, b| b.0.total_cmp(&a.0));
        }
        near.truncate(few);
        near.sort_by(|a, b| b.0.total_cmp(&a.0));
        let best = (near.first().map_or(0.0, |n| n.0), near.first().map(|n| n.1));
        let next = near.iter().skip(1).find(|n| !kin(near[0].1.title, n.1.title)).map_or(0.0, |n| n.0);
        best.1.map(|e| Closest { like: best.0, ahead: best.0 - next, title: e.title, reply: e.reply })
    };
    let (asked, book) = (first(0..index.asked), first(index.asked..index.entries.len()));
    let book = book.filter(|b| !b.reply.is_empty());
    match (asked, book) {
        (Some(a), Some(b)) => Some(if b.like > a.like { b } else { a }),
        (a, b) => a.or(b),
    }
}

/// The share of two titles, in hundredths, that makes them kin: twice what they have in common of all they have.
const KIN: usize = 50;
/// How close, and how far ahead, an entry has to be to be answered. These numbers are the best found on
/// questions that the entries were not written from.
const LIKE: f32 = 0.22;
const AHEAD: f32 = 0.08;
/// How far ahead to be answered in place of a rule that found its words in the line.
const INSTEAD: f32 = 0.05;
/// A long line that is less like an entry than this only happens to have its words.
const UNLIKE: f32 = 0.15;
/// How close when the line has only a word or two to go by: 「苹果是什么」 may be about anything on apples.
const FEW: f32 = 0.4;

/// Whether to keep a reply. The rules of the books look for a word or two, and in a long line those are
/// often said of something else: 「一个人名都记不住」 is not about being lonely.
pub fn believer(core: &str) -> impl Fn(&Reply) -> bool {
    let long = core.chars().count() >= 7;
    let like = if long { likeness(core) } else { vec![] };
    let best = if long { of(&like).filter(|c| c.like >= LIKE && c.ahead >= INSTEAD) } else { None };
    move |reply| {
        let by_words = matches!(reply.module, Some("knowledge" | "comfort" | "chat" | "similar"));
        let entry = reply.about().and_then(|title| INDEX.books.get(title));
        match entry {
            Some(entry) if long && by_words => {
                let better = best.as_ref().is_some_and(|b| b.like > like[*entry]);
                !better && (reply.module == Some("chat") || like[*entry] >= UNLIKE)
            }
            _ => true,
        }
    }
}

pub fn respond(turn: &mut Turn) -> Replies {
    if turn.again {
        return Ok(vec![]);
    }
    let few = parts(&turn.core).iter().filter(|p| p.1 == '\0').count() < 4;
    let enough = |c: &Closest| c.like >= if few { FEW } else { LIKE } && c.ahead >= INSTEAD;
    let Some(c) = closest(&turn.core).filter(enough) else { return Ok(vec![]) };
    // Not far ahead: a guess, and put as one.
    if c.ahead >= AHEAD {
        Reply::new(100 + (c.ahead * 400.0) as i64, c.reply).topic(c.title).only()
    } else {
        Reply::new(95, format!("你想问的大概是「{}」：{}", c.title, c.reply)).topic(c.title).only()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_entry_has_a_reply_and_ways_of_asking_and_a_title_of_its_own() {
        let mut titles = std::collections::HashSet::new();
        let mut ways = 0;
        for line in data_lines(include_str!("../data/asked.txt")) {
            let (kind, body) = line.split_once(' ').expect("a kind and a text");
            match kind {
                "T" => assert!(titles.insert(body), "{body} twice"),
                "~" => ways += 1,
                "=" => {
                    assert!(ways >= 5 && body.chars().count() >= 20, "{body}");
                    assert!(!body.contains("http") && !body.contains("**") && !body.contains("PyBot"), "{body}");
                    ways = 0;
                }
                _ => panic!("{line}"),
            }
        }
        assert_eq!(ways, 0);
        assert!(INDEX.entries[..INDEX.asked].iter().all(|e| !e.reply.is_empty()));
    }

    #[test]
    fn a_way_of_asking_finds_its_entry() {
        let (mut title, mut found, mut all) = ("", 0, 0);
        for line in data_lines(include_str!("../data/asked.txt")) {
            let (kind, body) = line.split_once(' ').expect("a kind and a text");
            if kind == "T" {
                title = body;
            } else if kind == "~" {
                all += 1;
                found += usize::from(closest(body).is_some_and(|c| c.title == title));
            }
        }
        assert!(found * 100 > all * 85, "{found} of {all}");
    }
}
