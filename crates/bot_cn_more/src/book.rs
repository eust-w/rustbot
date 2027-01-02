//! The questions and answers written in `data/*.txt`, in the format of [`rules::book`].

use std::sync::LazyLock;

use bot_cn::scripted::words;
use rules::book::Book;
use rules::runtime::{Replies, Turn};

pub const FILES: [&str; 8] = [
    include_str!("../data/home.txt"),
    include_str!("../data/food.txt"),
    include_str!("../data/health.txt"),
    include_str!("../data/work.txt"),
    include_str!("../data/world.txt"),
    include_str!("../data/talk.txt"),
    include_str!("../data/more.txt"),
    include_str!("../data/daily.txt"),
];

static BOOK: LazyLock<Book> = LazyLock::new(|| Book::new(words(&FILES)));
static DANGER: LazyLock<Book> = LazyLock::new(|| Book::new(words(&[include_str!("../data/safety.txt")])));

pub fn respond(turn: &mut Turn) -> Replies {
    BOOK.respond(turn)
}

/// Cries for help, which come before everything.
pub fn danger(turn: &mut Turn) -> Replies {
    DANGER.respond(turn)
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use rules::text::data_lines;

    use super::*;

    #[test]
    fn every_entry_has_rules_and_replies_and_a_title_of_its_own() {
        // Those of bot_cn count too: a follow-up finds its entry by the title.
        let theirs = bot_cn::scripted::FILES.iter().flat_map(|f| data_lines(f)).filter_map(|l| l.strip_prefix("T "));
        let mut titles: HashSet<&str> = theirs.collect();
        for e in BOOK.entries.iter().chain(&DANGER.entries) {
            assert!(!e.rules.is_empty() && !e.replies.is_empty() && titles.insert(e.title), "{}", e.title);
            assert!(e.rules.iter().flat_map(|r| &r.groups).all(|g| !g.is_match("")), "{}", e.title);
        }
    }

    #[test]
    fn only_checked_phone_numbers_are_given() {
        let known = ["12305", "12329", "12333", "12345", "12355", "12356", "12110", "12123", "12338", "95598", "96110"];
        for reply in BOOK.entries.iter().chain(&DANGER.entries).flat_map(|e| e.replies.iter().chain(e.more.iter().map(|m| &m.1)))
        {
            for m in re!(r"(?<![\d.])(?:12[13]\d\d|9[56]\d{3})(?!\d)").find_all(reply) {
                assert!(known.contains(&m.text()), "{reply}");
            }
        }
    }
}
