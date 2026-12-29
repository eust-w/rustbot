//! Generated from `bot/modules/a_first_time.py` by tools/py2rs.py.
//!
//! A first time is a task, not a first taste.
//!
//! "how do i give a talk at work" then "ive never done one before" got "I'm listening - say more if it
//! helps", which is no help at all to somebody standing in front of the thing. This answers it with
//! the one thing that is true of every first (bot/compose/a_first_time.py), and sits above greeting
//! (-1000) and below nudge (-950), urgent and every card, so only the floor's turn is at stake.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 413;
const K: u32 = 66064;

/// Where this module keeps its names.
pub mod n {
    pub const G_a_first_time: u32 = 32268;
    pub const G_PRIORITY: u32 = 32269;
    pub const G_respond: u32 = 32270;
}


/// What helps a first time, or None for the floor to answer as before.
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    return Ok(crate::compose::a_first_time::reply_for(&[v_text.clone(), v_memory.clone()])?);
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_a_first_time, rt::import_from(crate::compose::ID, "a_first_time")?);
    rt::gset(n::G_PRIORITY, V::Int(-996));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
