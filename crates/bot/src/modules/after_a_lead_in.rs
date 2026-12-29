//! Generated from `bot/modules/after_a_lead_in.py` by tools/py2rs.py.
//!
//! The ask behind a lead-in: "and is b&q open on sunday" is the same question as without it.
//!
//! People chain a question onto the turn before it, and the word they chain with is not part of the
//! ask. Some of the readers in the composer are anchored at the first word of the line, so the same
//! ask with `and` in front of it stops reading as a question at all:
//!
//!     is b&q open on sunday
//!       -> "The opening hours are the first thing a venue changes and the last thing it tells
//!           anyone ... Their own page or map listing has the current ones."
//!     and is b&q open on sunday
//!       -> "Ask away, I'm listening. What's going on?"
//!
//! Not a hedge, which is why nothing caught it: every pool that stands down for a hedge kept it.
//! This module takes that turn - a lead-in, a question after it, and a whole-line reply that is only
//! the floor or a nod - and answers it with what the composer says about the ask itself. Priority is
//! just above the small talk (300), which is the pool the floor line comes from, and below the
//! modules that answer for themselves (350 and up), so nothing that knows the subject loses a turn.
//!
//! It is additive: the rule lives in `bot/compose/lead_in.py` and the composer is asked twice rather
//! than patched, so no frozen file is touched.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 428;
const K: u32 = 66277;

/// Where this module keeps its names.
pub mod n {
    pub const G_lead_in: u32 = 32428;
    pub const G_PRIORITY: u32 = 32429;
    pub const G_respond: u32 = 32430;
}


pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    return Ok(crate::compose::lead_in::the_answer_the_lead_in_hid(&[v_text.clone(), v_memory.clone()])?);
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_lead_in, rt::import_from(crate::compose::ID, "lead_in")?);
    rt::gset(n::G_PRIORITY, V::Int(320));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
