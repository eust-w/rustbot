//! Generated from `bot/modules/since_it_began.py` by tools/py2rs.py.
//!
//! A length asked for is the length the chat already told: "how long have i been at it".
//!
//! The day a thing began is in the store - "i started running in march", "i moved to leeds two years
//! ago", "i started a new job last month" - and the ask that wants the length back names nothing of
//! its own, so every reader of the words alone answered off the words:
//!
//!     i started running in march                / how long have i been at it  -> "20 minutes."
//!     i started learning spanish in january     / how long have i been doing it
//!       -> "About 600 hours of real study to hold a proper conversation in Spanish - around 2 years"
//!     i moved to leeds two years ago            / how long have i lived here
//!       -> "I don't know enough to answer that honestly."
//!
//! The reading and the wording live in `bot/memory/when.py` (`how_long_answer`): today minus the day
//! the line names, said the way a person says a length, with the day beside it. This module is the
//! turn it is asked on.
//!
//! Priorities: the general helpful band, above `answers` (0), so the length the store holds is not
//! answered by the entry whose words reach it, and below the loss, grief and safety bands, which must
//! lead on a hard line.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 487;
const K: u32 = 73106;

/// Where this module keeps its names.
pub mod n {
    pub const G_when: u32 = 38843;
    pub const G_PRIORITY: u32 = 38844;
    pub const G_TAKES_AS_IT_COMES: u32 = 38845;
    pub const G_respond: u32 = 38846;
}


/// This line is the one to answer as it comes: it asks for a length the chat already gave.
pub fn TAKES_AS_IT_COMES(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&crate::memory::when::how_long_answer(&[v_text.clone(), v_memory.clone()])?)));
}
static SIG_TAKES_AS_IT_COMES: rt::Sig = rt::Sig { name: "TAKES_AS_IT_COMES", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_answer = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    v_answer = crate::memory::when::how_long_answer(&[v_text.clone(), v_memory.clone()])?;
    return Ok({ let o1 = v_answer.clone(); if rt::truthy(&o1) { o1 } else { V::None } });
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_when, rt::import_from(crate::memory::ID, "when")?);
    rt::gset(n::G_PRIORITY, V::Int(7500));
    rt::gset(n::G_TAKES_AS_IT_COMES, rt::def(&SIG_TAKES_AS_IT_COMES, vec![], self::TAKES_AS_IT_COMES));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
