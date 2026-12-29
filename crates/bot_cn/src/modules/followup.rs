//! 「那日本呢？」: the last question again, about something else.

use crate::runtime::{ask_again, Replies, Turn};

pub fn respond(turn: &mut Turn) -> Replies {
    let Some(m) = re!("(?:那么?|换成|如果是|要是)?(.{1,12}?)呢").full(&turn.t) else {
        return Ok(vec![]);
    };
    if ["你", "我", "然后", "还有", "他", "她", "接着"].contains(&m.str(1)) {
        return Ok(vec![]);
    }
    ask_again(turn, m.str(1))
}
