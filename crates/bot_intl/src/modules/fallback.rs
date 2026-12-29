//! What is said when no rule knows better: honest about not knowing, and never a made-up answer.

use rules::runtime::{Replies, Reply, Turn};

use crate::pack::Pack;
use crate::text::Script;

pub fn respond(pack: &Pack, turn: &mut Turn) -> Replies {
    let own = match pack.script {
        Script::Hangul => re!("[가-힣ㄱ-ㅎㅏ-ㅣ]"),
        Script::Cyrillic => re!("[а-я]"),
        Script::Arabic => re!("[ء-ي]"),
        Script::Latin | Script::German => re!("[a-z]"),
    };
    let key = if turn.t.is_empty() {
        "say.empty"
    } else if turn.t.chars().all(|c| c.is_ascii_digit() || c == ' ') {
        "say.number"
    } else if !own.is_match(&turn.t) {
        "say.foreign"
    } else if turn.question {
        "say.question"
    } else {
        "say.line"
    };
    Reply::new(1, pack.tell(turn, key, &[])).only()
}
