//! Generated from `bot/modules/the_month_they_have.py` by tools/py2rs.py.
//!
//! The month a person sets out: what comes in, what goes out, and what is left of it.
//!
//! "im on 1800 a month and rent is 700" is arithmetic, and in the deck on main it reached a card
//! about the rent being raised or an eviction notice, because `rent` is a word the housing entry
//! owns; "i take home 1800 and rent is 700" reached the duty-free allowance, off `take home`; and
//! "we bring in 2400 a month and the mortgage is 900" reached "Got it. Is there anything you'd like
//! a hand with?". What comes in and what goes out, said together, is a sum, and the reply is the
//! sum on the person's own figures.
//!
//! The reading lives in `bot/memory/outgoings.py` and says "" for everything it does not read whole
//! - arrears, a rent going up, a tax code, an ask, two units in one line - so this module answers
//! only the lines it read, and passes on every other line.
//!
//! Priorities: above the answer modules (0) because a card about the rent answers a different
//! question from the sum of a month, and below the safety band (9000) and the reading of the line
//! (10000), which must lead on a line of their own.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 493;
const K: u32 = 73120;

/// Where this module keeps its names.
pub mod n {
    pub const G_outgoings: u32 = 38882;
    pub const G_PRIORITY: u32 = 38883;
    pub const G_TAKES_AS_IT_COMES: u32 = 38884;
    pub const G_respond: u32 = 38885;
}


/// This line is the one to answer as it comes: a month said out loud, and the sum of it.
pub fn TAKES_AS_IT_COMES(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&crate::memory::outgoings::reply_for(&[v_text.clone(), v_memory.clone()])?)));
}
static SIG_TAKES_AS_IT_COMES: rt::Sig = rt::Sig { name: "TAKES_AS_IT_COMES", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    return Ok({ let o1 = crate::memory::outgoings::reply_for(&[v_text.clone(), v_memory.clone()])?; if rt::truthy(&o1) { o1 } else { V::None } });
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_outgoings, rt::import_from(crate::memory::ID, "outgoings")?);
    rt::gset(n::G_PRIORITY, V::Int(8000));
    rt::gset(n::G_TAKES_AS_IT_COMES, rt::def(&SIG_TAKES_AS_IT_COMES, vec![], self::TAKES_AS_IT_COMES));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
