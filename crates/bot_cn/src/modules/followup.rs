//! 「那日本呢？」: the last question again, about something else.

use crate::runtime::{propose, Replies, Reply, Turn};

pub fn respond(turn: &mut Turn) -> Replies {
    let Some(slot) = turn.memory.slot.clone().filter(|_| !turn.again) else {
        return Ok(vec![]);
    };
    let Some(m) = re!("(?:那么?|换成|如果是|要是)?(.{1,12}?)呢").full(&turn.t) else {
        return Ok(vec![]);
    };
    let new = m.str(1);
    if ["你", "我", "然后", "还有", "他", "她", "接着"].contains(&new) {
        return Ok(vec![]);
    }
    let is_year = slot.old.chars().all(|c| pyrt::text::decimal_value(c).is_some());
    let new = if is_year { new.strip_suffix('年').unwrap_or(new) } else { new };
    let asked = slot.question.replacen(&slot.old, new, 1);
    if asked == slot.question {
        return Ok(vec![]);
    }
    // The question is asked as if there had been none before it.
    turn.memory.slot = None;
    let found = propose(&mut Turn::new(&asked, turn.memory, turn.now, true));
    turn.memory.slot = Some(slot);
    let best = found.into_iter().find(|r| r.score >= 450 && r.sets_slot().is_some());
    Ok(best.map(|r| Reply::new(430, r.text.as_str()).set_slot(r.sets_slot().cloned().flatten())).into_iter().collect())
}
