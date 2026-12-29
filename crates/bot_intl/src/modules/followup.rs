//! "And Japan?": the last question again, about something else.

use rules::runtime::{ask_again, Replies, Turn};

use crate::pack::Pack;

pub fn respond(pack: &Pack, turn: &mut Turn) -> Replies {
    let text = turn.t.clone();
    let Some(m) = pack.patterns("followup").iter().find_map(|p| p.re.full(&text)) else {
        return Ok(vec![]);
    };
    if m.str(1).split(' ').count() > 4 {
        return Ok(vec![]);
    }
    let new = pack.original(turn, m.str(1));
    ask_again(turn, &new)
}
