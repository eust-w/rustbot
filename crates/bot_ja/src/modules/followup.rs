//! 「じゃあ日本は？」: the last question again, about something else.

use crate::runtime::{ask_again, Replies, Turn};

pub fn respond(turn: &mut Turn) -> Replies {
    let Some(m) =
        re!("(?:じゃあ?|では|それじゃあ?|それなら|なら)?(.{1,12}?)(?:は|なら|だと|だったら|の場合は?)(?:どう(?:ですか|なの)?)?")
            .full(&turn.t)
    else {
        return Ok(vec![]);
    };
    if re!("^(?:あなた|君|きみ|私|僕|俺|それ|これ|あれ|他|ほか|次|今日|元気)$").is_match(m.str(1)) {
        return Ok(vec![]);
    }
    ask_again(turn, m.str(1))
}
