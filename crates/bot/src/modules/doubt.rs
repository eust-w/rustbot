//! Generated from `bot/modules/doubt.py` by tools/py2rs.py.
//!
//! A line that takes issue with the bot's own answer is answered about that answer.
//!
//! "that makes no sense", "that cant be right", "youre confusing me" name nothing of their own: the
//! thing they are about is the paragraph the bot has just printed. On main every one of them was read
//! as a shrug or as bad news about the person ("Fair enough.", "Thanks for telling me - I'm here if
//! you want to dig into any of that"), which is the bot saying it heard nothing at the one moment the
//! person is telling it the answer failed.
//!
//! The reading and the wording live in `bot/memory/doubt.py`, next to the store it reads; this module
//! is here so the claim has a band of its own. It sits above the small talk (`chat.py`, 300), which is
//! what answered these lines with a stock nod, and below the safety band: a line in a crisis is never
//! this module's, however it is phrased. Nothing is claimed from any other module's real answer -
//! `respond` returns None on every line that is not a doubt about the bot's own last sentence.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 444;
const K: u32 = 69336;

/// Where this module keeps its names.
pub mod n {
    pub const G_doubt: u32 = 34962;
    pub const G_PRIORITY: u32 = 34963;
    pub const G_SUBJECT_UNCLEAR: u32 = 34964;
    pub const G__the_question: u32 = 34965;
    pub const G_respond: u32 = 34966;
}


/// One of the lines above, chosen by the line so the same chat does not repeat one.
pub fn _the_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_word = a[1].clone();
    let mut v_at = V::Undef;
    v_at = rt::rem(&rt::b(B::sum, &[rt::generator({ let mut l1: Vec<V> = Vec::new();
    for x2 in rt::iter(&{ let o3 = v_text.clone(); if rt::truthy(&o3) { o3 } else { rt::k(K + 0 /*  */).clone() } })? {
    let v_letter = x2;
    l1.push(rt::b(B::ord, &[v_letter.clone()], &[])?);
    }
l1 })], &[])?, &V::int(rt::len(&rt::g(n::G_SUBJECT_UNCLEAR))?))?;
    return Ok(rt::method(&rt::index(&rt::g(n::G_SUBJECT_UNCLEAR), &v_at)?, "format", &[], &[("word", v_word.clone())])?);
}
static SIG__the_question: rt::Sig = rt::Sig { name: "_the_question", params: &["text", "word"], positional: 2, vararg: false, kwarg: false };

/// The reply to a doubt about the bot's own last answer, or None for every other line.
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_understood = V::Undef;
    v_understood = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 1 /* understood */))? } else { V::None };
    if (rt::isa(&v_understood, &[B::dict]) && rt::truthy(&rt::get(&v_understood, rt::k(K + 2 /* subject_unclear */))?)) {
        return Ok(self::_the_question(&[v_text.clone(), rt::index(&v_understood, rt::k(K + 2 /* subject_unclear */))?])?);
    }
    return Ok(crate::memory::doubt::reply_for(&[v_text.clone(), v_memory.clone()])?);
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_doubt, rt::import_from(crate::memory::ID, "doubt")?);
    rt::gset(n::G_PRIORITY, V::Int(400));
    rt::gset(n::G_SUBJECT_UNCLEAR, rt::k(K + 3).clone());
    rt::gset(n::G__the_question, rt::def(&SIG__the_question, vec![], self::_the_question));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
