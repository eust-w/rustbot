//! Everyday words between Chinese and English, from a table. Whole sentences are beyond it.

use std::collections::HashMap;
use std::sync::LazyLock;

use crate::runtime::{Replies, Reply, Turn};
use crate::text::data_lines;

struct Words {
    english: HashMap<&'static str, Vec<String>>,
    chinese: HashMap<String, Vec<&'static str>>,
}

static WORDS: LazyLock<Words> = LazyLock::new(|| {
    let mut words = Words { english: HashMap::new(), chinese: HashMap::new() };
    for pair in data_lines(include_str!("../../data/words.txt")).flat_map(str::split_whitespace) {
        let (chinese, english) = pair.split_once('=').unwrap_or((pair, ""));
        let options: Vec<String> = english.replace("%20", " ").split('/').map(String::from).collect();
        for option in &options {
            let option = option.to_lowercase();
            let key = option.strip_prefix("the ").unwrap_or(&option);
            let known = words.chinese.entry(key.to_string()).or_default();
            if !known.contains(&chinese) {
                known.push(chinese);
            }
        }
        words.english.insert(chinese, options);
    }
    words
});

const SAY: &str = "(?:怎么说|怎么讲|怎么写|是什么|叫什么|是啥|咋说|怎么拼|单词是什么|怎么翻译)";

pub fn respond(turn: &mut Turn) -> Replies {
    let text = re!("[\"'「」『』“”‘’《》](?!re|s )").remove(&turn.n);
    let text = text.trim_end_matches(['?', '。', '!']);
    let into_english = re!("^(?:请问)?(.{1,12}?)的?(?:用|的)?(?:英文|英语)(?:单词)?%s?$", SAY)
        .search(text)
        .or_else(|| re!("^(?:英文|英语)(?:里|中)?的?(.{1,12}?)%s$", SAY).search(text))
        .or_else(|| re!("^(?:把|帮我把|请把)?(.{1,12}?)翻译[成为]?(?:英文|英语)$").search(text))
        .or_else(|| re!("^how (?:do you|to|do i) say (.+?) in english$").search(text));
    let asks = || re!("%s$|的(?:英文|英语)|翻译|^how", SAY).is_match(text);
    if let Some(m) = into_english.filter(|m| re!(r"[\u4e00-\u9fff]").is_match(m.str(1)) && asks()) {
        let word = re!("^(?:翻译|请问|那)|用$").remove(m.str(1));
        let Some(options) = WORDS.english.get(word.as_str()) else {
            let n = WORDS.english.len();
            return Reply::new(455, format!("「{word}」不在我的小词典里（只有 {n} 个常用词），整句我也翻不了，建议查词典。"))
                .only();
        };
        let also = if options.len() > 1 { format!("，也可以说 {}", options[1..].join("、")) } else { String::new() };
        return Reply::new(490, format!("「{word}」的英文是 {}{also}。", options[0])).slot("word", &word, &turn.n).only();
    }
    let into_chinese = re!("^([a-z][a-z' -]*?)(?:这个单词|这个词)?(?:的)?(?:用)?(?:的)?(?:中文)?(?:是)?\
         (?:什么意思|啥意思|怎么说|怎么翻译|是什么|的意思|翻译成中文)")
    .search(text)
    .or_else(|| re!("(?:翻译|解释)(?:一下)?:? ?([a-z][a-z' -]*)$").search(text));
    let Some(m) = into_chinese else { return Ok(vec![]) };
    let word = m.str(1).trim();
    let word = word.strip_prefix("the ").unwrap_or(word);
    let singular = re!("(?:e?s)$").remove(word);
    match WORDS.chinese.get(word).or_else(|| WORDS.chinese.get(&singular)) {
        Some(options) => Reply::new(490, format!("{word} 的中文是「{}」。", options.join("」或「"))).only(),
        None => Reply::new(90, format!("{word} 不在我的小词典里，我不想乱翻，建议查词典。")).only(),
    }
}
