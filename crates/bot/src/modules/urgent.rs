//! Generated from `bot/modules/urgent.py` by tools/py2rs.py.
//!
//! Someone they look after in trouble wins the turn over a pleasantry, and only that.
//!
//! `bot/compose/urgent.py` holds the rules and the wording; this module is the proposal, so the
//! arbiter has something better than the fallback's nod to choose.
//!
//! It answers in two places, and no others:
//!
//! - the lines nothing claims, where the fallback would have nodded (a body in trouble is not small
//!   talk, so it sits above the greeting);
//! - **in place of the health topic entries**, because a swallowed thing is a poison line and the
//!   entries get it wrong: `my daughter ate a washing tablet` is screen-time advice on the entries and
//!   a 999 call here. `ANSWERS_INSTEAD` scopes that to one topic, and the reading is strict - a
//!   relative and an ingest verb with a chemical, medicine or small object - so nothing else moves.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 505;
const K: u32 = 73363;

/// Where this module keeps its names.
pub mod n {
    pub const G_urgent: u32 = 39075;
    pub const G_PRIORITY: u32 = 39076;
    pub const G_ANSWERS: u32 = 39077;
    pub const G_ANSWERS_INSTEAD: u32 = 39078;
    pub const G_respond: u32 = 39079;
}


pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    return Ok(crate::compose::urgent::reply_for(&[v_text.clone(), v_memory.clone()])?);
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_urgent, rt::import_from(crate::compose::ID, "urgent")?);
    rt::gset(n::G_PRIORITY, V::Int(-900));
    rt::gset(n::G_ANSWERS, rt::k(K + 0).clone());
    rt::gset(n::G_ANSWERS_INSTEAD, rt::k(K + 1).clone());
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
