//! Proverbs, idioms and four-character words, with what they mean.

use std::sync::LazyLock;

use crate::random;
use crate::runtime::{Replies, Reply, Turn};
use crate::text::{bare, data_lines, normalize};

struct Saying {
    words: &'static str,
    plain: String,
    reading: &'static str,
    meaning: &'static str,
}

static SAYINGS: LazyLock<Vec<Saying>> = LazyLock::new(|| {
    let read = |line: &'static str| {
        let mut parts = line.split('|').map(str::trim);
        let words = parts.next()?;
        Some(Saying { words, plain: bare(&normalize(words)), reading: parts.next()?, meaning: parts.next()? })
    };
    data_lines(include_str!("../../data/proverbs.txt")).map(|l| read(l).unwrap_or_else(|| panic!("proverbs.txt: {l}"))).collect()
});

/// 「四字熟語」 are the ones of four characters without kana.
fn is_four(s: &Saying) -> bool {
    re!(r"[\u4e00-\u9fff]{4}").full(s.words).is_some()
}

fn tell(s: &Saying) -> String {
    format!("「{}」（{}）は、{}", s.words, s.reading, s.meaning)
}

pub fn respond(turn: &mut Turn) -> Replies {
    let text = &turn.t;
    let found = SAYINGS.iter().filter(|s| text.contains(&s.plain) || text.contains(s.reading));
    if let Some(s) = found.max_by_key(|s| s.plain.chars().count()) {
        let alone = turn.core == s.plain || turn.core == s.reading;
        if alone || re!("意味|とは|って|どういう|何|なに|教えて|読み").is_match(text) {
            return Reply::new(560, tell(s)).topic(s.words).slot("saying", &s.plain, text).only();
        }
        return Ok(vec![]);
    }
    let four = re!("四字熟語").is_match(text);
    if (four || re!("ことわざ|諺|慣用句").is_match(text))
        && re!("教えて|一つ|ひとつ|何か|なにか|言って|出して|知って|おすすめ").is_match(text)
    {
        let mine: Vec<&Saying> = SAYINGS.iter().filter(|s| is_four(s) == four).collect();
        let chosen = *random::choice(&mine);
        return Reply::new(540, tell(chosen)).only();
    }
    if let Some(m) = re!("(.{2,12}?)(?:という|って)?(?:ことわざ|諺|四字熟語|慣用句)の意味").search(text) {
        return Reply::new(300, format!("「{}」は、すみません、私の辞書にありません。", m.str(1))).only();
    }
    Ok(vec![])
}
