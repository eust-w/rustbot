//! The questions and answers written in `data/talk_*.txt` and `data/know_*.txt`. The format is described
//! in [`rules::book`].

use std::sync::LazyLock;

use rules::book::{Book, Words};

use crate::re::Re;
use crate::runtime::{Replies, Turn};
use crate::text::normalize;

pub const FILES: [&str; 5] = [
    include_str!("../../data/know_home.txt"),
    include_str!("../../data/know_life.txt"),
    include_str!("../../data/know_more.txt"),
    include_str!("../../data/know_world.txt"),
    include_str!("../../data/talk_main.txt"),
];

static BOOK: LazyLock<Book> = LazyLock::new(|| Book::new(words(&FILES)));

/// How Chinese asks around a book made of these files.
pub fn words(files: &'static [&'static str]) -> Words {
    let follow = [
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
    .map(|(key, pattern)| (key, Re::new(pattern)));
    Words {
        files,
        normalize,
        follow: follow.into(),
        another: "还有",
        common: Re::new("为什么|怎么办?|什么|多久|多少|是不是|可以|[的了吗呢是在有]"),
        address: |name| format!("{name}，"),
        spaced: false,
        unsure: |title| format!("关于「{title}」，我知道的就是刚才那些，这一点我没有把握，不想瞎说。"),
        perhaps: |title, reply| format!("你想问的大概是「{title}」：{reply}"),
    }
}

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
        for e in BOOK.entries.iter() {
            assert!(!e.rules.is_empty() && !e.replies.is_empty() && titles.insert(e.title), "{}", e.title);
        }
    }

    #[test]
    fn no_group_matches_nothing() {
        for e in BOOK.entries.iter() {
            assert!(e.rules.iter().flat_map(|r| &r.groups).all(|g| !g.is_match("")), "{}", e.title);
        }
    }

    #[test]
    fn almost_every_knowledge_title_finds_its_own_entry() {
        let missed = BOOK.entries.iter().filter(|e| {
            let mut memory = Memory::default();
            turn(e.title, &mut memory);
            e.module == "knowledge" && memory.topic.as_deref() != Some(e.title)
        });
        assert!(missed.count() <= BOOK.entries.len() / 25);
    }

    #[test]
    fn only_checked_phone_numbers_are_given() {
        let known = ["12315", "12320", "12333", "12338", "12345", "12355", "12356", "12367", "12378", "12393", "95598", "96110"];
        for e in BOOK.entries.iter() {
            for reply in e.replies.iter().chain(e.more.iter().map(|m| &m.1)) {
                for m in re!(r"(?<![\d.])(?:123\d\d|9[56]\d{3})(?!\d)").find_all(reply) {
                    assert!(known.contains(&m.text()), "{}: {}", e.title, m.text());
                }
            }
        }
    }
}
