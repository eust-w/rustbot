//! Idioms: what they mean, and the game of chaining them.

use std::sync::LazyLock;

use crate::random;
use crate::runtime::{Game, Replies, Reply, Turn};
use crate::text::data_lines;

/// Each idiom with its meaning, which is empty for those known only for the game.
static IDIOMS: LazyLock<Vec<(&str, &str)>> = LazyLock::new(|| {
    let mut idioms: Vec<(&str, &str)> = Vec::new();
    for line in data_lines(include_str!("../../data/idioms.txt")) {
        let (word, meaning) = line.split_once('|').unwrap_or((line, ""));
        match idioms.iter_mut().find(|i| i.0 == word) {
            Some(known) => known.1 = meaning,
            None => idioms.push((word, meaning)),
        }
    }
    idioms
});

fn first(word: &str) -> Option<char> {
    word.chars().next()
}

fn last(word: &str) -> char {
    word.chars().next_back().unwrap_or_default()
}

/// The idioms that can follow a word.
fn after(word: &str) -> impl Iterator<Item = &'static str> {
    let end = Some(last(word));
    IDIOMS.iter().map(|i| i.0).filter(move |w| first(w) == end)
}

fn next(word: &str, used: &[String]) -> Option<&'static str> {
    let is_free = |w: &&str| !used.iter().any(|u| u == w);
    let options: Vec<&str> = after(word).filter(is_free).collect();
    // One the user can answer keeps the game going.
    let easy: Vec<&str> = options.iter().copied().filter(|w| after(w).any(|x| is_free(&x) && x != *w)).collect();
    let from = if easy.is_empty() { &options } else { &easy };
    (!from.is_empty()).then(|| *random::choice(from))
}

fn play(turn: &Turn, last_word: &str, used: &[String]) -> Option<Reply> {
    let same = || Game::Chain { last: last_word.into(), used: used.to_vec() };
    let text = &turn.core;
    if turn.has(re!("不玩|不接|结束|退出|认输|停|算了|不会")) {
        return Some(Reply::new(700, format!("好，这局到这里，我们一共接了 {} 个。", used.len())));
    }
    if turn.t.contains("提示") {
        let hint = next(last_word, used).map_or("这个字我也接不上，算平局。".into(), |w| format!("可以接：{w}。"));
        return Some(Reply::new(700, hint).game(same()));
    }
    if turn.question || re!(r"[\u4e00-\u9fff]{4}").full(text).is_none() {
        return None;
    }
    if used.contains(text) {
        return Some(Reply::new(700, format!("「{text}」已经用过了，换一个。")).game(same()));
    }
    if first(text) != Some(last(last_word)) {
        let reply = format!("要用「{}」字开头，再想想？说「提示」我可以帮一把。", last(last_word));
        return Some(Reply::new(700, reply).game(same()));
    }
    let mut used = used.to_vec();
    used.push(text.clone());
    let doubt = if IDIOMS.iter().any(|i| i.0 == text) { "" } else { "（这个不在我的词表里，先算你对）" };
    let Some(word) = next(text, &used) else {
        return Some(Reply::new(700, format!("「{text}」{doubt}我接不上了，你赢了！一共接了 {} 个。", used.len())));
    };
    used.push(word.into());
    let reply = format!("{doubt}{word}。轮到你接「{}」。", last(word));
    Some(Reply::new(700, reply).game(Game::Chain { last: word.into(), used }))
}

pub fn respond(turn: &mut Turn) -> Replies {
    if let Some(Game::Chain { last, used }) = &turn.memory.game {
        if let Some(reply) = play(turn, last, used) {
            return reply.only();
        }
    }
    if turn.has(re!("成语接龙|玩接龙|来接龙")) {
        let openers: Vec<&str> = IDIOMS.iter().map(|i| i.0).filter(|w| after(w).count() > 1).collect();
        let word = *random::choice(&openers);
        let reply = format!("好，我先来：{word}。请接「{}」字开头的成语（同字就行，说「不玩了」结束）。", last(word));
        return Reply::new(650, reply).game(Game::Chain { last: word.into(), used: vec![word.into()] }).only();
    }
    // The longest one in the line, and of those the first in the table.
    let mut best: Option<&(&str, &str)> = None;
    for idiom in IDIOMS.iter().filter(|i| turn.t.contains(i.0)) {
        if best.is_none_or(|b| idiom.0.chars().count() > b.0.chars().count()) {
            best = Some(idiom);
        }
    }
    if let Some((word, meaning)) = best {
        let asks = turn.has(re!("意思|解释|什么是|含义|怎么用|典故|出自|故事|造句"));
        if !meaning.is_empty() && (asks || turn.core == *word) {
            return Reply::new(475, format!("{word}：{meaning}")).only();
        }
        if turn.has(re!("意思|解释|含义")) {
            return Reply::new(455, format!("「{word}」我只会拿来接龙，释义不在我的表里，不敢乱说。")).only();
        }
    }
    if turn.has(re!("(?:说|来|讲|教我?)(?:一|几)?个成语")) {
        let explained: Vec<&(&str, &str)> = IDIOMS.iter().filter(|i| !i.1.is_empty()).collect();
        let (word, meaning) = random::choice(&explained);
        return Reply::new(470, format!("{word}：{meaning}")).only();
    }
    Ok(vec![])
}
