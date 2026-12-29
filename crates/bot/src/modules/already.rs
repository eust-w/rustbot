//! Generated from `bot/modules/already.py` by tools/py2rs.py.
//!
//! A report that the step was already taken is answered with the next turn of the thread.
//!
//! "someone used my card online" / "i already called the bank" got "Got it. Is there anything
//! you'd like a hand with?", and a bare "i already called the plumber" got "I'm listening - say
//! more if it helps." Neither answers the person: they told the bot something they had done, and
//! what they want is what comes next. The reading is `bot/memory/already.py`, which says which step
//! it was so the question that follows it fits - "what did they say?" after a call, "is it any
//! better since?" after a repair.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 429;
const K: u32 = 66277;

/// Where this module keeps its names.
pub mod n {
    pub const G_already: u32 = 32431;
    pub const G_PRIORITY: u32 = 32432;
    pub const G_respond: u32 = 32433;
    pub const G_TAKES_AS_IT_COMES: u32 = 32434;
}


pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    return Ok(crate::memory::already::reply_for(&[v_text.clone(), v_memory.clone()])?);
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_already, rt::import_from(crate::memory::ID, "already")?);
    rt::gset(n::G_PRIORITY, V::Int(400));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    rt::gset(n::G_TAKES_AS_IT_COMES, rt::g(crate::memory::already::n::G_takes_as_it_comes));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
