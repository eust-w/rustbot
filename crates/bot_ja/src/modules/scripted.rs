//! The questions and answers written in `data/talk.txt`, `data/safety.txt` and `data/know.txt`. The
//! format is described in [`rules::book`].

use std::sync::LazyLock;

use rules::book::{Book, Words};

use crate::re::Re;
use crate::runtime::{Replies, Turn};
use crate::text::normalize;

const FILES: [&str; 3] =
    [include_str!("../../data/know.txt"), include_str!("../../data/safety.txt"), include_str!("../../data/talk.txt")];

static BOOK: LazyLock<Book> = LazyLock::new(|| {
    let follow = [
        ("どのくらい", "(?:時間は|期間は)?(?:どのくらい|どれくらい|どれぐらい|何分|何時間|何日)(?:かかる|かかりますか|もつ|持つ|ですか|の)*"),
        ("なぜ", "(?:それは|それって)?(?:なぜ|なんで|どうして)(?:ですか|なの|なんですか|そうなるの)?"),
        ("ほか", "(?:ほか|他|別)(?:には?|の(?:方法|やり方|は)?)(?:ある|ない|ありますか|ないですか|何)*|もっと|もう一つ|もうひとつ|それから|続けて|続き"),
        ("どうやって", "(?:具体的に(?:は)?)?(?:どうやって|どうすれば(?:いい|いいの)?|どうしたら(?:いい|いいの)?|やり方は?|方法は?)(?:やる|するの|ですか)*"),
        ("注意", "(?:何か)?(?:注意(?:点|すること)?|気をつけること|コツ)(?:は|って|ある|ありますか|ですか)*"),
    ]
    .map(|(key, pattern)| (key, Re::new(pattern)));
    Book::new(Words {
        files: &FILES,
        normalize,
        follow: follow.into(),
        another: "ほか",
        common: Re::new("され|しまった|した|どうして|どうやって|どう(?:すれば|したら)|なぜ|なんで|何|いい|ですか|ます|とは|って|する|ある|こと|から|[のはがをにでともか]"),
        address: |name| format!("{name}さん、"),
        spaced: false,
        unsure: |title| format!("「{title}」について知っているのは、さっきお話ししたことだけです。その点は自信がないので、いい加減なことは言わないでおきます。"),
        perhaps: |title, reply| format!("「{title}」のことでしょうか。{reply}"),
    })
});

pub fn respond(turn: &mut Turn) -> Replies {
    BOOK.respond(turn)
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use crate::{turn, Memory};

    #[test]
    fn every_entry_has_rules_and_replies_and_its_own_title() {
        let mut titles = HashSet::new();
        for e in &BOOK.entries {
            assert!(!e.rules.is_empty() && !e.replies.is_empty() && titles.insert(e.title), "{}", e.title);
        }
    }

    #[test]
    fn no_group_matches_nothing() {
        for e in &BOOK.entries {
            assert!(e.rules.iter().flat_map(|r| &r.groups).all(|g| !g.is_match("")), "{}", e.title);
        }
    }

    #[test]
    fn every_title_finds_its_own_entry() {
        let missed = BOOK.entries.iter().filter(|e| {
            let mut memory = Memory::default();
            turn(e.title, &mut memory);
            e.module == "knowledge" && memory.topic.as_deref() != Some(e.title)
        });
        assert_eq!(missed.map(|e| e.title).collect::<Vec<_>>(), Vec::<&str>::new());
    }

    /// The numbers were checked against the pages of the ministries and centres that run them.
    #[test]
    fn only_checked_phone_numbers_are_given() {
        let known = [
            "110",
            "118",
            "119",
            "171",
            "188",
            "189",
            "#7119",
            "#8000",
            "#8008",
            "#8891",
            "#9110",
            "0120-0-78310",
            "0120-061-338",
            "0120-279-226",
            "0120-279-338",
            "0120-783-556",
            "0570-064-556",
            "072-727-2499",
            "029-852-9999",
        ];
        for e in &BOOK.entries {
            for reply in e.replies.iter().chain(e.more.iter().map(|m| &m.1)) {
                for m in re!(r"#\d+|0\d+(?:-\d+)+|(?<![\d.,])1[1-9]\d(?=番|へ|に電話)").find_all(reply) {
                    assert!(known.contains(&m.text()), "{}: {}", e.title, m.text());
                }
            }
        }
    }
}
