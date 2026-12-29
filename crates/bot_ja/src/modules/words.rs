//! Everyday words between Japanese and English.

use std::collections::HashMap;
use std::sync::LazyLock;

use crate::runtime::{Replies, Reply, Turn};
use crate::text::{data_lines, hiragana, normalize};

struct Words {
    /// By every way of writing the Japanese, in hiragana where it is kana.
    english: HashMap<String, &'static str>,
    japanese: HashMap<String, &'static str>,
}

static WORDS: LazyLock<Words> = LazyLock::new(|| {
    let (mut english, mut japanese) = (HashMap::new(), HashMap::new());
    for pair in data_lines(include_str!("../../data/words.txt")).flat_map(|l| l.split('、')) {
        let (ja, en) = pair.trim().split_once('=').unwrap_or_else(|| panic!("words.txt: {pair}"));
        for form in ja.split('/') {
            english.entry(hiragana(&normalize(form))).or_insert(en);
        }
        let first = ja.split('/').next().unwrap_or(ja);
        japanese.entry(en.to_lowercase()).or_insert(first);
    }
    Words { english, japanese }
});

pub fn respond(turn: &mut Turn) -> Replies {
    // `n` keeps the spaces between English words.
    let text = turn.n.trim_end_matches(['?', '。', '!']);
    let to_english = re!("(?:英語で)?「?(.{1,12}?)」?(?:って|は|を|という言葉は)?(?:、)?英語(?:で|に)(?:は|言うと|いうと|訳して|翻訳して|したら|すると)?(?:何|なん|なに|どう)?.{0,12}")
        .full(text)
        .or_else(|| re!("英語で「?(.{1,12}?)」?(?:は|って)(?:何|なん|どう)?.{0,10}").full(text));
    if let Some(m) = to_english {
        let word = m.str(1);
        return match WORDS.english.get(&hiragana(word)) {
            Some(en) => Reply::new(580, format!("「{word}」は英語で {en} です。")).slot("english", word, &turn.n).only(),
            None => {
                Reply::new(150, format!("「{word}」の英語は、私の単語帳にはありません。")).slot("english", word, &turn.n).only()
            }
        };
    }
    let to_japanese = re!("「?([a-z][a-z' -]*?)」?(?:って|は|を|の|という単語の)?(?:日本語(?:で|に)?(?:は|訳して|すると)?|意味|どういう意味|何|なに|なんて意味|訳して).{0,12}")
        .full(text);
    if let Some(m) = to_japanese {
        let word = m.str(1);
        return match WORDS.japanese.get(word) {
            Some(ja) => Reply::new(580, format!("{word} は「{ja}」という意味です。")).slot("japanese", word, &turn.n).only(),
            None => Reply::new(150, format!("{word} は、私の単語帳にはありません。")).slot("japanese", word, &turn.n).only(),
        };
    }
    Ok(vec![])
}
