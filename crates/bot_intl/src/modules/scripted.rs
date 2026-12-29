//! The questions and answers of a language's `talk.txt`, `safety.txt` and `know.txt`. The format is
//! described in [`rules::book`], and the patterns are folded as those of the pack are.

use rules::book::{Book, Words};
use rules::re::Re;
use rules::runtime::{Replies, Turn};

use crate::pack::Pack;
use crate::text::{sentence, Script};

const FOLLOW: [(&str, &str); 5] = [
    ("why", "follow.why"),
    ("how", "follow.how"),
    ("time", "follow.time"),
    ("care", "follow.care"),
    ("another", "follow.another"),
];

pub fn book(
    pack: &'static Pack,
    files: &[&'static str; 3],
    normalize: fn(&str) -> String,
    address: fn(&str) -> String,
    unsure: fn(&str) -> String,
    perhaps: fn(&str, &str) -> String,
) -> Book {
    let either = |key: &str| {
        let all: Vec<String> = pack.patterns(key).iter().map(|p| pack.fold(p.source)).collect();
        Re::new(&all.join("|"))
    };
    Book::new(Words {
        files: files.iter().map(|f| folded(pack, f)).collect::<Vec<_>>().leak(),
        normalize,
        follow: FOLLOW.map(|(name, key)| (name, either(key))).into(),
        another: "another",
        common: either("common"),
        address,
        spaced: pack.script != Script::Hangul,
        unsure,
        perhaps,
    })
}

/// The book's replies. One that would begin with the user's name begins with a capital without it.
pub fn respond(book: &Book, turn: &mut Turn) -> Replies {
    let mut replies = book.respond(turn)?;
    replies.iter_mut().for_each(|r| r.text = sentence(&r.text));
    Ok(replies)
}

/// The file with its rules folded. There is one for each language, which lasts as long as the program.
fn folded(pack: &Pack, file: &str) -> &'static str {
    let fold = |line: &str| match line.strip_prefix("? ") {
        Some(rule) => format!("? {}", pack.fold(rule)),
        None => line.to_string(),
    };
    file.lines().map(fold).collect::<Vec<_>>().join("\n").leak()
}

#[cfg(test)]
pub fn check(book: &Book, turn: fn(&str, &mut rules::runtime::Memory) -> rules::runtime::Answer) {
    let mut titles = std::collections::HashSet::new();
    for e in &book.entries {
        assert!(!e.rules.is_empty() && !e.replies.is_empty() && titles.insert(e.title), "{}", e.title);
        assert!(e.rules.iter().flat_map(|r| &r.groups).all(|g| !g.is_match("")), "{} matches nothing", e.title);
    }
    let lost = book.entries.iter().filter(|e| {
        let mut memory = rules::runtime::Memory::default();
        turn(e.title, &mut memory);
        ["knowledge", "safety"].contains(&e.module) && memory.topic.as_deref() != Some(e.title)
    });
    assert_eq!(lost.map(|e| e.title).collect::<Vec<_>>(), Vec::<&str>::new(), "titles that do not find their entry");
}
