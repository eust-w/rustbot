//! 「那日本呢？」 after a question that was answered here.

use rules::runtime::{ask_again, Replies, Turn};

pub fn respond(turn: &mut Turn) -> Replies {
    match re!("(?:那么?|换成|如果是|要是)?(.{1,12}?)呢|那(.{2,12})").full(&turn.t) {
        Some(m) if !["你", "我", "然后", "还有", "他", "她", "接着"].contains(&m.either(1, 2)) => {
            ask_again(turn, m.either(1, 2))
        }
        _ => Ok(vec![]),
    }
}
