//! Generated from `bot/modules/detail_question.py` by tools/py2rs.py.
//!
//! A detail the person adds, answered by the question it implies.
//!
//! The floor answers a line with no question in it by saying it back: "theres eight of us at home"
//! over a party food answer got "Got it - there's eight of you at home", which is nothing added.
//! The knowledge base does answer the question such a detail implies ("how much food for eight
//! people", "what should i know before a trip to rome in september"), so the reply a person gets is
//! that answer (bot/compose/their_detail.py).
//!
//! It sits above greeting (-1000) and below nudge (-950), urgent and every card, so only the floor's
//! own turn is at stake: a module that knows the subject answers first, and a line this cannot read
//! returns None and leaves the turn exactly as it was.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 442;
const K: u32 = 69318;

/// Where this module keeps its names.
pub mod n {
    pub const G_their_detail: u32 = 34942;
    pub const G_PRIORITY: u32 = 34943;
    pub const G_respond: u32 = 34944;
}


/// The answer to the question the detail implies, or None for the floor to answer as before.
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    return Ok(crate::compose::their_detail::reply_for(&[v_text.clone(), v_memory.clone()])?);
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_their_detail, rt::import_from(crate::compose::ID, "their_detail")?);
    rt::gset(n::G_PRIORITY, V::Int(-997));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
