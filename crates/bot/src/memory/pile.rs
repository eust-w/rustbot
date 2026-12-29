//! Generated from `bot/memory/pile.py` by tools/py2rs.py.
//!
//! How much of a thing the person has, said as the whole line.
//!
//! A pile is not a day. "ive got too many" after the password answer, "weve got plenty", "i have
//! got loads" and "ive got about thirty" are all a person telling the bot the size of what they are
//! holding, and nothing in any of them has happened. The account-of-the-day pool read the "ive" and
//! the "got" as a past doing and answered every one of them with a warm question about a day that
//! never took place:
//!
//!     ive got too many          -> "Good to hear. What was the best bit?"
//!     weve got plenty           -> "Nice one. How did the rest of it go?"
//!     ive got none left         -> "How was it, overall?"
//!
//! What a friend does with a pile is cut it down to a shortlist, because nobody gets through a pile
//! in one go. That is the one thing that is true of a pile of passwords, a pile of emails, a pile of
//! photos and a pile of jobs in the loft, so it is what this module says - and then the person has
//! named the thing, or said which of it matters, and the modules below have something to answer.
//!
//! The reading is deliberately narrow, and it returns None for everything else:
//!
//! * the line is the person and their having, then an amount and no doing: "i got too many" is a
//!   receipt of something that happened ("i got lots of presents") and is left alone, so only
//!   "i've got", "i have" and their chat-speak spellings fire;
//! * the amount is a surplus or a size, not a shortage of a thing the answer needs: "i ran out of
//!   oven cleaner" and "i dont have a plunger" are `bot/memory/limit.py`'s, and they are answered
//!   from the answer's own steps;
//! * a day marker or "done" makes it a day again ("i got a lot done today"), and it is passed on;
//! * the thing, when it is named, has to be a thing that comes in a pile. "too much time on my
//!   hands" and "too much on" are the shape without the pile, and both have an answer of their own.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 351;
const K: u32 = 60133;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 27493;
    pub const G_pick: u32 = 27494;
    pub const G__A_HAVE: u32 = 27495;
    pub const G__A_FILLER: u32 = 27496;
    pub const G__A_NUMBER: u32 = 27497;
    pub const G_AN_AMOUNT_THEY_HAVE: u32 = 27498;
    pub const G_A_BACK_REFERENCE: u32 = 27499;
    pub const G_NOT_A_PILE: u32 = 27500;
    pub const G_A_DAY: u32 = 27501;
    pub const G_SHORT: u32 = 27502;
    pub const G_A_PILE_TOO_BIG: u32 = 27503;
    pub const G__the_thing: u32 = 27504;
    pub const G_reads_the_pile: u32 = 27505;
    pub const G_reply_for: u32 = 27506;
}


pub fn _the_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_found = a[0].clone();
    return Ok(rt::lower(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&{ let o1 = rt::method(&v_found, "group", &[rt::k(K + 2 /* thing */).clone()], &[])?; if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } })?], &[])?)?);
}
static SIG__the_thing: rt::Sig = rt::Sig { name: "_the_thing", params: &["found"], positional: 1, vararg: false, kwarg: false };

/// The reading, for a caller that wants to know without a reply: True for a pile line.
pub fn reads_the_pile(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_found = V::Undef;
    let mut v_thing = V::Undef;
    v_line = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o2 = v_text.clone(); if rt::truthy(&o2) { o2 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    if (!rt::truthy(&v_line) || rt::contains(&v_line, rt::k(K + 3 /* ? */))? || rt::gt(&V::int(rt::len(&rt::split(&v_line)?)?), &rt::g(n::G_SHORT))?) {
        return Ok(V::Bool(false));
    }
    v_found = rt::method(&rt::g(n::G_AN_AMOUNT_THEY_HAVE), "match", &[v_line.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_DAY), "search", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_thing = self::_the_thing(&[v_found.clone()])?;
    if !rt::contains(&rt::g(n::G_A_BACK_REFERENCE), &v_thing)? {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&v_thing) && rt::truthy(&rt::method(&rt::g(n::G_NOT_A_PILE), "search", &[v_thing.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG_reads_the_pile: rt::Sig = rt::Sig { name: "reads_the_pile", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// A reply to a pile, or None for every other line.
///
/// `memory` is the conversation's, and it is passed to `pick` so a pile said twice running is not
/// answered with the same sentence twice.
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    if !rt::truthy(&self::reads_the_pile(&[v_text.clone(), v_memory.clone()])?) {
        return Ok(V::None);
    }
    return Ok(crate::compose::pick(&[rt::g(n::G_A_PILE_TOO_BIG), if rt::isa(&v_memory, &[B::dict]) { v_memory.clone() } else { V::dict(rt::Dict::default()) }, v_text.clone()])?);
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G__A_HAVE, rt::k(K + 4 /* (?:i|we)(?:'ve|ve|\\s+have) */).clone());
    rt::gset(n::G__A_FILLER, rt::k(K + 5).clone());
    rt::gset(n::G__A_NUMBER, rt::k(K + 6).clone());
    rt::gset(n::G_AN_AMOUNT_THEY_HAVE, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 7), &rt::g_checked(n::G__A_FILLER, "_A_FILLER")?)?, rt::k(K + 8))?, &rt::g_checked(n::G__A_NUMBER, "_A_NUMBER")?)?, rt::k(K + 9))?, &V::Int(2))?);
    rt::gset(n::G_A_BACK_REFERENCE, rt::b(B::frozenset, &[rt::k(K + 10).clone()], &[])?);
    rt::gset(n::G_NOT_A_PILE, rt::pattern(rt::k(K + 11), &V::Int(2))?);
    rt::gset(n::G_A_DAY, rt::pattern(rt::k(K + 12), &V::Int(2))?);
    rt::gset(n::G_SHORT, V::Int(8));
    rt::gset(n::G_A_PILE_TOO_BIG, rt::k(K + 13).clone());
    rt::gset(n::G__the_thing, rt::def(&SIG__the_thing, vec![], self::_the_thing));
    rt::gset(n::G_reads_the_pile, rt::def(&SIG_reads_the_pile, vec![V::Undef, V::None], self::reads_the_pile));
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![V::Undef, V::None], self::reply_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
