//! しりとり, riddles, janken, guessing numbers, dice, coins, fortunes, and choosing for the user.

use std::collections::HashMap;
use std::sync::LazyLock;

use crate::number::{small, NUM};
use crate::random;
use crate::runtime::{Game, Replies, Reply, Turn};
use crate::text::{bare, data_lines, hiragana, normalize};

struct Riddle {
    question: &'static str,
    /// What counts as right, the answer itself first.
    answers: Vec<&'static str>,
    why: &'static str,
}

static RIDDLES: LazyLock<Vec<Riddle>> = LazyLock::new(|| {
    let read = |line: &'static str| {
        let [question, answers, why] = line.split('|').collect::<Vec<_>>()[..] else { panic!("riddles.txt: {line}") };
        Riddle { question, answers: answers.split('/').collect(), why }
    };
    data_lines(include_str!("../../data/riddles.txt")).map(read).collect()
});

/// The words for しりとり: as shown, and in hiragana.
static WORDS: LazyLock<Vec<(&str, String)>> = LazyLock::new(|| {
    let words = data_lines(include_str!("../../data/shiritori.txt")).flat_map(str::split_whitespace);
    words.map(|w| w.split_once('=').map_or((w, hiragana(w)), |(shown, kana)| (shown, kana.into()))).collect()
});

static READINGS: LazyLock<HashMap<String, &str>> =
    LazyLock::new(|| WORDS.iter().map(|(shown, kana)| (normalize(shown), kana.as_str())).collect());

/// The kana a word is judged by at an end: small ones as large, a long mark as what it lengthens, and
/// without the marks of が and ぱ.
fn end(word: &str) -> Option<char> {
    let last = word.trim_end_matches('ー').chars().last()?;
    Some(
        "ぁぃぅぇぉゃゅょっゎ"
            .chars()
            .position(|c| c == last)
            .and_then(|i| "あいうえおやゆよつわ".chars().nth(i))
            .unwrap_or(last),
    )
}

fn plain(c: char) -> char {
    let (marked, plain) =
        ("がぎぐげござじずぜぞだぢづでどばびぶべぼぱぴぷぺぽ", "かきくけこさしすせそたちつてとはひふへほはひふへほ");
    marked.chars().position(|m| m == c).and_then(|i| plain.chars().nth(i)).unwrap_or(c)
}

fn follows(before: &str, word: &str) -> bool {
    end(before).zip(word.chars().next()).is_some_and(|(a, b)| a == b || plain(a) == b)
}

fn chain(turn: &Turn, last: &str, used: &[String]) -> Option<Reply> {
    let reply = |text: String| Some(Reply::new(700, text));
    let going = Game::Chain { last: last.into(), used: used.to_vec() };
    if turn.has(re!("やめ|終わり|おわり|降参|まいった|参った|もういい|ストップ|ギブ")) {
        return reply(format!("お疲れさまでした。{}語続きました。また遊びましょう。", used.len()));
    }
    let said = re!("(?:です|だよ|で|は)$|^(?:じゃあ?|では|えっと|うーんと?)").remove(&turn.t);
    let word = match READINGS.get(&turn.t).or_else(|| READINGS.get(&said)) {
        Some(kana) => kana.to_string(),
        None => hiragana(if re!("^[ぁ-んァ-ヶー]+$").is_match(&turn.t) { &turn.t } else { &said }),
    };
    let asks = re!("[?]|何|なに|どう|ですか|ますか").is_match(&turn.n);
    let next = end(last)?;
    if !re!("^[ぁ-んー]{1,12}$").is_match(&word) {
        // A question or a sentence ends the game; a word in kanji may only need its reading.
        return if asks || turn.t.chars().count() > 6 {
            None
        } else {
            Some(
                Reply::new(700, format!("読み方が分からないので、ひらがなで書いてもらえますか？「{next}」からです。"))
                    .game(going),
            )
        };
    }
    if !follows(last, &word) {
        return if asks || word.chars().count() > 7 {
            None
        } else {
            Some(Reply::new(700, format!("「{next}」から始まる言葉をお願いします。")).game(going))
        };
    }
    if word.ends_with('ん') {
        return reply(format!("「{word}」は「ん」で終わったので、私の勝ちです。もう一回なら「しりとり」と言ってください。"));
    }
    if used.contains(&word) {
        return reply(format!("「{word}」はもう出ました。私の勝ちです。もう一回なら「しりとり」と言ってください。"));
    }
    if word.chars().count() < 2 {
        return Some(Reply::new(700, format!("2文字以上の言葉でお願いします。「{next}」からです。")).game(going));
    }
    let mut used = [used, std::slice::from_ref(&word)].concat();
    let options: Vec<&(&str, String)> = WORDS.iter().filter(|(_, kana)| follows(&word, kana) && !used.contains(kana)).collect();
    if options.is_empty() {
        return reply(format!("「{}」から始まる言葉が思いつきません。参りました、あなたの勝ちです！", end(&word)?));
    }
    let (shown, kana) = random::choice(&options);
    used.push(kana.clone());
    let read = if shown == kana || hiragana(shown) == *kana { String::new() } else { format!("（{kana}）") };
    Some(Reply::new(700, format!("{shown}{read}。次は「{}」です。", end(kana)?)).game(Game::Chain { last: kana.clone(), used }))
}

/// A riddle that has not been asked yet, until all have been.
fn riddle(seen: &[usize]) -> Reply {
    let left: Vec<usize> = (0..RIDDLES.len()).filter(|i| !seen.contains(i)).collect();
    let (left, mut seen) = if left.is_empty() { ((0..RIDDLES.len()).collect(), vec![]) } else { (left, seen.to_vec()) };
    let index = *random::choice(&left);
    seen.push(index);
    let reply = format!("{}（分からなければ「答え」と言ってください）", RIDDLES[index].question);
    Reply::new(640, reply).game(Game::Riddle { index }).riddles_seen(seen)
}

fn answer_riddle(turn: &Turn, index: usize) -> Option<Reply> {
    let Riddle { answers, why, .. } = &RIDDLES[index];
    let text = hiragana(&turn.t);
    // A word of one kana, such as か, is in too many others.
    let said = re!("(?:です|だ|かな|でしょう|ですか)$").remove(&text);
    let right = |a: &&str| if a.chars().count() == 1 { said == hiragana(a) } else { text.contains(&hiragana(a)) };
    if answers.iter().any(right) {
        return Some(Reply::new(700, format!("正解、{}です！{why}もう一問なら「もう一問」と言ってください。", answers[0])));
    }
    if turn.has(re!("答え|こたえ|分から|わから|降参|ギブ|教えて|まいった")) {
        return Some(Reply::new(700, format!("答えは{}です。{why}", answers[0])));
    }
    let game = Game::Riddle { index };
    if turn.has(re!("ヒント")) {
        return Some(Reply::new(700, format!("答えは{}文字です。", answers[0].chars().count())).game(game));
    }
    if turn.t.chars().count() <= 8 && !turn.has(re!("やめ|もういい|次|別|こんにちは|ありがとう")) {
        return Some(Reply::new(700, "残念、違います。もう一度どうぞ。「ヒント」か「答え」でもいいですよ。").game(game));
    }
    None
}

fn answer_guess(turn: &Turn, number: usize, tries: usize) -> Option<Reply> {
    if turn.has(re!("やめ|答え|降参|ギブ|終わり|もういい")) {
        return Some(Reply::new(700, format!("答えは{number}でした。また遊びましょう。")));
    }
    let guess = small(re!("%s", NUM).search(&turn.t).filter(|_| turn.t.chars().count() <= 8)?.text())?;
    let tries = tries + 1;
    Some(match guess.cmp(&(number as i64)) {
        std::cmp::Ordering::Equal => Reply::new(700, format!("当たり、{number}です！{tries}回で当たりました。")),
        side => {
            let hint = if side.is_gt() { "もっと小さい" } else { "もっと大きい" };
            Reply::new(700, format!("{hint}数です。")).game(Game::Guess { number, tries })
        }
    })
}

const HANDS: [&str; 3] = ["グー", "チョキ", "パー"];

pub fn respond(turn: &mut Turn) -> Replies {
    let playing = match &turn.memory.game {
        Some(Game::Riddle { index }) => answer_riddle(turn, *index),
        Some(Game::Guess { number, tries }) => answer_guess(turn, *number, *tries),
        Some(Game::Chain { last, used }) => chain(turn, last, used),
        None => None,
    };
    if let Some(reply) = playing {
        return reply.only();
    }
    if turn.has(re!("しりとり")) && !turn.has(re!("とは|ルール")) {
        let game = Game::Chain { last: "しりとり".into(), used: vec!["しりとり".into()] };
        return Reply::new(640, "いいですね。では「しりとり」の「り」からどうぞ。やめるときは「やめる」と言ってください。")
            .game(game)
            .only();
    }
    if turn.has(re!("数当て|数字当て|数あて")) {
        let game = Game::Guess { number: 1 + random::below(100), tries: 0 };
        return Reply::new(640, "1から100までの数を一つ思い浮かべました。いくつでしょう？").game(game).only();
    }
    let answered = turn.memory.turns.last().is_some_and(|t| t.module == Some("games") && re!("正解|答えは").is_match(&t.bot));
    if answered && turn.has(re!("もう一問|もう1問|もういちもん|次|もう一回|もう一つ")) || turn.has(re!("なぞなぞ|謎々|クイズ"))
    {
        return riddle(&turn.memory.riddles_seen).only();
    }
    let hand = HANDS.iter().position(|h| turn.t.contains(h) || turn.t.contains(&hiragana(h)));
    if turn.has(re!("じゃんけん|ジャンケン"))
        || hand.is_some() && turn.t.chars().count() <= 5 && turn.memory.turns.last().is_some_and(|t| t.bot.contains("グー"))
    {
        let Some(hand) = hand else {
            return Reply::new(640, "じゃんけんですね。グー、チョキ、パーのどれを出しますか？").only();
        };
        let mine = random::below(3);
        let result = ["あいこです。もう一回、グー、チョキ、パー？", "私の負けです。", "私の勝ちです。"][(mine + 3 - hand) % 3];
        return Reply::new(640, format!("ぽん、{}！{result}", HANDS[mine])).only();
    }
    if turn.has(re!("(?:サイコロ|さいころ|ダイス)")) {
        return Reply::new(640, format!("{}が出ました。", 1 + random::below(6))).only();
    }
    if turn.has(re!("コイントス|(?:コイン|硬貨).*(?:投げ|裏|表)")) {
        return Reply::new(640, *random::choice(&["表です。", "裏です。"])).only();
    }
    if turn.has(re!("おみくじ|運勢|占って|占い")) {
        let luck = ["大吉", "中吉", "小吉", "吉", "末吉"];
        return Reply::new(
            640,
            format!("{}です。くじは乱数で引いているだけなので、気楽に受け取ってくださいね。", random::choice(&luck)),
        )
        .only();
    }
    if let Some(m) = re!("(%s)(?:から|~|-)(%s)(?:まで)?の?.*(?:乱数|ランダム|数字|数)", NUM, NUM)
        .search(&turn.n)
        .filter(|_| turn.has(re!("ランダム|乱数|適当|選んで|出して")))
    {
        if let (Some(a), Some(b)) = (small(m.str(1)), small(m.str(2))) {
            return Reply::new(640, format!("{}です。", random::between(&a.min(b).into(), &a.max(b).into()))).only();
        }
    }
    let choose = re!("^(.{1,20}?)(?:と|か|それとも)、?(.{1,20}?)(?:と|か)?(?:では?|なら|、)*(?:どっち|どちら)(?:が|に|を)?(?:いい|良い|よい|おすすめ|する|しよう|食べ|選)");
    if let Some(m) = choose.search(&turn.n).filter(|m| !re!("%s$", NUM).is_match(m.str(1))) {
        let options = [m.str(1), m.str(2)].map(|o| bare(&re!("か、?それとも$|、それとも$|、$|^それとも").remove(o)));
        return Reply::new(
            630,
            format!(
                "では、{}にしましょう。くじ引きで決めたので、がっかりしたなら本当はもう一方がいいのかもしれません。",
                random::choice(&options)
            ),
        )
        .only();
    }
    Ok(vec![])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_word_can_be_played() {
        for (shown, kana) in WORDS.iter() {
            assert!(re!("^[ぁ-んー]{2,}$").is_match(kana) && !kana.ends_with('ん'), "{shown}={kana}");
        }
    }

    #[test]
    fn ends_are_judged_as_people_do() {
        assert!(follows("でんしゃ", "やま") && follows("こーひー", "ひこうき") && follows("かばん", "んじゃめな"));
        assert!(follows("りんご", "ごりら") && follows("りんご", "こま") && !follows("いぬ", "ねこ"));
    }
}
