//! Riddles, guessing a number, coins, dice and choices.

use num_traits::ToPrimitive;
use rules::random::{below, choice};
use rules::runtime::{Game, Replies, Reply, Turn};

use crate::pack::{read, Pack};

fn riddle(pack: &Pack, turn: &Turn) -> Reply {
    let seen = &turn.memory.riddles_seen;
    let mut left: Vec<usize> = (0..pack.riddles.len()).filter(|i| !seen.contains(i)).collect();
    let mut seen = seen.clone();
    if left.is_empty() {
        seen.clear();
        left = (0..pack.riddles.len()).collect();
    }
    let index = *choice(&left);
    seen.push(index);
    let text = pack.tell(turn, "riddle.start", &[("question", pack.riddles[index].question)]);
    Reply::new(640, text).riddles_seen(seen).game(Game::Riddle { index })
}

/// The next move of the game that is on, if the line is one.
fn play(pack: &Pack, turn: &Turn) -> Option<Reply> {
    let quit = pack.has("quit.ask", &turn.t);
    match turn.memory.game.clone()? {
        Game::Riddle { index } => {
            let riddle = &pack.riddles[index];
            let with = [("answer", riddle.answer), ("why", riddle.why)];
            if riddle.right.is_match(&turn.t) {
                return Some(Reply::new(700, pack.tell(turn, "riddle.right", &with)));
            }
            if quit {
                return Some(Reply::new(700, pack.tell(turn, "riddle.quit", &with)));
            }
            // A short line is taken as a guess, unless something else knows what to do with it.
            let guess = turn.t.split(' ').count() <= 4 && !turn.t.is_empty();
            guess.then(|| Reply::new(90, pack.tell(turn, "riddle.wrong", &[])).game(Game::Riddle { index }))
        }
        Game::Guess { number, tries } => {
            if quit {
                return Some(Reply::new(700, pack.tell(turn, "guess.quit", &[("n", &number.to_string())])));
            }
            let line = pack.figures(&turn.n);
            let said = re!(r"^[^\d]{0,24}(\d{1,9})[^\d]{0,12}$").search(&line)?.str(1).parse::<usize>().ok()?;
            let game = Game::Guess { number, tries: tries + 1 };
            Some(match said.cmp(&number) {
                _ if !(1..=100).contains(&said) => Reply::new(700, pack.tell(turn, "guess.range", &[])).game(game),
                std::cmp::Ordering::Less => Reply::new(700, pack.tell(turn, "guess.low", &[("n", &said.to_string())])).game(game),
                std::cmp::Ordering::Greater => {
                    Reply::new(700, pack.tell(turn, "guess.high", &[("n", &said.to_string())])).game(game)
                }
                std::cmp::Ordering::Equal => {
                    let with = [("n", &*number.to_string()), ("tries", &(tries + 1).to_string())];
                    Reply::new(700, pack.tell(turn, "guess.won", &with))
                }
            })
        }
        Game::Chain { .. } => None,
    }
}

pub fn respond(pack: &Pack, turn: &mut Turn) -> Replies {
    if let Some(reply) = play(pack, turn) {
        return reply.only();
    }
    let ask = |key: &str| pack.has(key, &turn.t);
    if ask("riddle.ask") {
        return riddle(pack, turn).only();
    }
    if ask("guess.ask") {
        let game = Game::Guess { number: below(100) + 1, tries: 0 };
        return Reply::new(640, pack.tell(turn, "guess.start", &[])).game(game).only();
    }
    if ask("coin.ask") {
        return Reply::new(640, pack.say(if below(2) == 0 { "coin.heads" } else { "coin.tails" })).only();
    }
    if ask("dice.ask") {
        return Reply::new(640, pack.tell(turn, "dice.is", &[("n", &(below(6) + 1).to_string())])).only();
    }
    if let Some(m) = pack.find("random.ask", &pack.figures(&turn.n)) {
        let end = |group| read(m.str(group)).to_integer().to_i64().filter(|n| *n < 1_000_000_000_000);
        let (Some(a), Some(b)) = (end(1), end(2)) else { return Ok(vec![]) };
        let n = a.min(b) + below((a - b).unsigned_abs() as usize + 1) as i64;
        return Reply::new(640, pack.tell(turn, "random.is", &[("n", &n.to_string())])).only();
    }
    if let Some(m) = pack.find("choose.ask", &turn.n) {
        let sides = [m.str(1), m.str(2)].map(|s| pack.original(turn, s));
        if sides.iter().all(|s| !s.is_empty() && s.split(' ').count() <= 5) {
            return Reply::new(450, pack.tell(turn, "choose.is", &[("x", choice(&sides))])).only();
        }
    }
    Ok(vec![])
}
