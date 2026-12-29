//! Dice, coins, random numbers, choosing for the user, guessing numbers, and riddles.

use std::sync::LazyLock;

use crate::number::{int, to_number, NUM};
use crate::random;
use crate::runtime::{Fail, Game, Replies, Reply, Turn};
use crate::text::data_lines;

struct Riddle {
    question: &'static str,
    /// What counts as right, the answer itself first.
    answers: Vec<&'static str>,
    why: &'static str,
}

static RIDDLES: LazyLock<Vec<Riddle>> = LazyLock::new(|| {
    let read = |line: &'static str| {
        let parts: Vec<&str> = line.split('|').collect();
        let [question, answers, why] = parts[..] else { panic!("riddles.txt: {line}") };
        Riddle { question, answers: answers.split('/').collect(), why }
    };
    data_lines(include_str!("../../data/riddles.txt")).map(read).collect()
});

/// A riddle that has not been asked yet, until all have been.
fn riddle(seen: &[usize]) -> Reply {
    let left: Vec<usize> = (0..RIDDLES.len()).filter(|i| !seen.contains(i)).collect();
    let (left, mut seen) = if left.is_empty() { ((0..RIDDLES.len()).collect(), vec![]) } else { (left, seen.to_vec()) };
    let index = *random::choice(&left);
    seen.push(index);
    let reply = format!("{}（猜不出来就说「答案」）", RIDDLES[index].question);
    Reply::new(640, reply).game(Game::Riddle { index }).riddles_seen(seen)
}

fn answer_riddle(turn: &Turn, index: usize) -> Option<Reply> {
    let Riddle { answers, why, .. } = &RIDDLES[index];
    let text = &turn.t;
    let game = Game::Riddle { index };
    if answers.iter().any(|a| text.contains(a)) {
        return Some(Reply::new(700, format!("答对了，就是{}！{why}再来一个就说「再来一个」。", answers[0])));
    }
    if turn.has(re!("答案|不知道|猜不出|猜不到|放弃|揭晓|不会|是什么$|告诉我")) {
        return Some(Reply::new(700, format!("答案是{}。{why}", answers[0])));
    }
    if text.contains("提示") {
        return Some(Reply::new(700, format!("答案有 {} 个字。", answers[0].chars().count())).game(game));
    }
    if text.chars().count() <= 6 && !turn.has(re!("不玩|算了|换|你好|再来")) {
        let guess = re!("^(?:是不是|是)|吗$|吧$").remove(text);
        return Some(Reply::new(700, format!("不是{guess}，再猜猜？说「提示」或「答案」都行。")).game(game));
    }
    None
}

fn answer_guess(turn: &Turn, number: usize, tries: usize) -> Option<Reply> {
    if turn.has(re!("不玩|算了|放弃|答案|结束")) {
        return Some(Reply::new(700, format!("答案是 {number}，下次再来。")));
    }
    let guess = re!("%s", NUM).search(&turn.t).filter(|_| turn.t.chars().count() <= 8);
    let (guess, target, tries) = (to_number(guess?.text())?, int(number as i64), tries + 1);
    if guess == target {
        return Some(Reply::new(700, format!("猜中了，就是 {number}！你用了 {tries} 次。")));
    }
    let side = if guess > target { "大" } else { "小" };
    Some(Reply::new(700, format!("{side}了，再猜。")).game(Game::Guess { number, tries }))
}

pub fn respond(turn: &mut Turn) -> Replies {
    let playing = match &turn.memory.game {
        Some(Game::Riddle { index }) => answer_riddle(turn, *index),
        Some(Game::Guess { number, tries }) => answer_guess(turn, *number, *tries),
        _ => None,
    };
    if let Some(reply) = playing {
        return reply.only();
    }
    if turn.t.contains("猜数字") {
        let game = Game::Guess { number: 1 + random::below(100), tries: 0 };
        return Reply::new(640, "我想好了一个 1 到 100 的整数，你猜是几？").game(game).only();
    }
    let answered = turn.memory.turns.last().is_some_and(|t| t.module == Some("games") && t.bot.contains('答'));
    let again = answered && turn.whole(re!("再来一个|再来|换一个|下一个|继续"));
    if again || turn.has(re!("(?:猜|出|来|说|讲)(?:一|几|个|道|条|点)*(?:谜语|字谜|灯谜|脑筋急转弯)|猜谜|^谜语$|^脑筋急转弯$"))
    {
        return riddle(&turn.memory.riddles_seen).only();
    }
    if turn.has(re!("(?:掷|扔|投|摇|丢)(?:一|个|次|下)*(?:骰子|色子)")) {
        return Reply::new(640, format!("掷出了 {} 点。", 1 + random::below(6))).only();
    }
    if turn.has(re!("(?:抛|扔|投|丢|掷)(?:一|个|枚|次|下)*硬币")) {
        return Reply::new(640, *random::choice(&["正面。", "反面。"])).only();
    }
    let range = re!("(%s)(?:到|-|~|至)(%s).*(?:随机|随便)|(?:随机|随便).*?(%s)(?:到|-|~|至)(%s)", NUM, NUM, NUM, NUM);
    if let Some(m) = range.search(&turn.n).filter(|_| turn.has(re!("数|选|抽|挑"))) {
        let whole = |s: &str| to_number(s).map(|n| n.to_integer()).ok_or(Fail);
        let (a, b) = (whole(m.either(1, 3))?, whole(m.either(2, 4))?);
        return Reply::new(640, format!("{}。", random::between((&a).min(&b), (&a).max(&b)))).only();
    }
    if turn.has(re!("随机数|随机(?:给|来|说|生成)(?:我)?(?:一)?个数")) {
        return Reply::new(640, format!("{}（1 到 100 之间随机）。", 1 + random::below(100))).only();
    }
    let choose = re!("(?:帮我|替我|你)(?:随机|随便)?(?:选|挑|决定)(?:一个|一下|个)?[:,]?(.+)");
    if let Some(m) = choose.search(&turn.n) {
        let parts = re!("还是|或者|或|、|,|和").split(m.str(1));
        let trimmed = parts.iter().map(|p| p.trim_matches(['。', '!', '?', ' ', '吧', '呢']));
        let options: Vec<&str> = trimmed.filter(|p| !p.is_empty()).collect();
        if options.len() >= 2 {
            let chosen = random::choice(&options);
            return Reply::new(640, format!("那就{chosen}。如果你听到这个结果有点失望，说明你心里其实更想要另一个。")).only();
        }
    }
    Ok(vec![])
}
