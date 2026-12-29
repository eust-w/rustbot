//! Generated from `bot/modules/a_debt_said_flat.py` by tools/py2rs.py.
//!
//! A debt said flat: the rate on it, or the balance, answered with what it means.
//!
//! Somebody who tells the bot about a card, a loan or a debt is handing over the number that decides
//! everything about their money, and the number is often the whole line:
//!
//!     ive got a credit card at 24 percent
//!     ive got 5 grand on the card
//!     weve got 2000 on the visa at 20 percent
//!
//! None of those is a question, so no card in the knowledge base is reached - the debt card wants the
//! question ("should i pay off my card or save") - and what answered them was the day pool ("Sounds
//! alright. Anything good in it?", "How was it, overall?") or the store's receipt ("Noted: you've got
//! a loan at 30 percent."). Neither is an answer: a comment on somebody's day says nothing about the
//! debt, and the receipt is the coldest line in the file.
//!
//! What the bot does know here it can say. A rate tells you whether the balance should be cleared
//! before anything is saved - that is the reading the debt card makes, made on the number the person
//! actually gave. A balance tells you the same about the order, and asks the one thing still missing
//! (the rate, or whether there is more than one). Below the point where "it costs more than saving
//! pays" is true, the claim is not made at all: a cheap rate gets said to be cheap, and the question
//! that catches people out - when it runs out - is asked instead.
//!
//! The module answers only the turn that says the debt. A question about it ("should i pay it off",
//! "what is the minimum") is a card's, and the store's follow-up turns are the store's; this returns
//! None for both.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 409;
const K: u32 = 65991;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 32201;
    pub const G_pick: u32 = 32202;
    pub const G_PRIORITY: u32 = 32203;
    pub const G__A_RATE: u32 = 32204;
    pub const G__A_BORROWING: u32 = 32205;
    pub const G__A_JOINED: u32 = 32206;
    pub const G__A_BALANCE: u32 = 32207;
    pub const G__A_DEBT_DONE: u32 = 32208;
    pub const G__A_NOT_THIS_DEBT: u32 = 32209;
    pub const G__A_PAYMENT: u32 = 32210;
    pub const G__A_DEBT_NAMED: u32 = 32211;
    pub const G__A_GREETING_CARD: u32 = 32212;
    pub const G__A_HAVE: u32 = 32213;
    pub const G__A_THINKING: u32 = 32214;
    pub const G__A_ASK: u32 = 32215;
    pub const G_A_DEBT_RATE: u32 = 32216;
    pub const G_A_DEBT_BALANCE: u32 = 32217;
    pub const G_A_DEBT_CHEAP: u32 = 32218;
    pub const G_A_DEBT_STORE: u32 = 32219;
    pub const G_A_DEBT_BNPL: u32 = 32220;
    pub const G_A_DEBT_NO_FIGURE: u32 = 32221;
    pub const G_A_BORROWING_WORDS: u32 = 32222;
    pub const G_observe: u32 = 32223;
    pub const G_respond: u32 = 32224;
}


/// Nothing to keep: the turn is read off the line itself, every time.
pub fn observe(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    return Ok(V::None);
}
static SIG_observe: rt::Sig = rt::Sig { name: "observe", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The rate or the balance said back with what it means, or None.
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_rate = V::Undef;
    let mut v_percent = V::Undef;
    let mut v_value = V::Undef;
    let mut v_kind = V::Undef;
    if !rt::isa(&v_text, &[B::str]) {
        return Ok(V::None);
    }
    v_clean = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&v_text)?)?], &[])?;
    if (!rt::truthy(&v_clean) || rt::contains(&v_clean, rt::k(K + 1 /* ? */))?) {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::method(&rt::g(n::G__A_BORROWING), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_DEBT_DONE), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__A_ASK), "match", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__A_RATE), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_JOINED), "match", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_NOT_THIS_DEBT), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_GREETING_CARD), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    v_rate = rt::method(&rt::g(n::G__A_RATE), "search", &[v_clean.clone()], &[])?;
    if rt::truthy(&v_rate) {
        v_percent = rt::method(&v_rate, "group", &[V::Int(1)], &[])?;
        let r1: Result<(), rt::Exc> = 't1: {
            v_value = rt::tr!('t1, rt::b(B::float, &[v_percent.clone()], &[]));
            Ok(())
        };
        if let Err(e1) = r1 {
            if e1.is(&[rt::Kind::ValueError]) {
                return Ok(V::None);
            } else
            {
            return Err(e1);
            }
        }
        if rt::ge(&v_value, &V::Float(8.0))? {
            return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_A_DEBT_RATE), v_memory.clone(), v_clean.clone()])?, "format", &[], &[("rate", v_percent.clone())])?);
        }
        return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_A_DEBT_CHEAP), v_memory.clone(), v_clean.clone()])?, "format", &[], &[("rate", v_percent.clone())])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_BALANCE), "search", &[v_clean.clone()], &[])?) {
        if rt::truthy(&rt::method(&rt::g(n::G__A_PAYMENT), "search", &[v_clean.clone()], &[])?) {
            return Ok(V::None);
        }
        return Ok(crate::compose::pick(&[rt::g(n::G_A_DEBT_BALANCE), v_memory.clone(), v_clean.clone()])?);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__A_DEBT_NAMED), "search", &[v_clean.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__A_HAVE), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__A_THINKING), "search", &[v_clean.clone()], &[])?)) {
        v_kind = rt::method(&rt::g(n::G_A_BORROWING_WORDS), "search", &[v_clean.clone()], &[])?;
        if (rt::truthy(&v_kind) && rt::truthy(&rt::method(&rt::method(&v_kind, "group", &[V::Int(0)], &[])?, "startswith", &[rt::k(K + 2).clone()], &[])?)) {
            return Ok(crate::compose::pick(&[rt::g(n::G_A_DEBT_BNPL), v_memory.clone(), v_clean.clone()])?);
        }
        if rt::truthy(&v_kind) {
            return Ok(crate::compose::pick(&[rt::g(n::G_A_DEBT_STORE), v_memory.clone(), v_clean.clone()])?);
        }
        return Ok(crate::compose::pick(&[rt::g(n::G_A_DEBT_NO_FIGURE), v_memory.clone(), v_clean.clone()])?);
    }
    return Ok(V::None);
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_PRIORITY, V::Int(-500));
    rt::gset(n::G__A_RATE, rt::pattern(rt::k(K + 3 /* \\b(\\d{1,2}(?:\\.\\d{1,2})?)\\s*(?:%|per\\s?cent|percent) */), &V::Int(0))?);
    rt::gset(n::G__A_BORROWING, rt::pattern(rt::k(K + 4), &V::Int(0))?);
    rt::gset(n::G__A_JOINED, rt::pattern(rt::k(K + 5), &V::Int(0))?);
    rt::gset(n::G__A_BALANCE, rt::pattern(rt::k(K + 6), &V::Int(0))?);
    rt::gset(n::G__A_DEBT_DONE, rt::pattern(rt::k(K + 7), &V::Int(0))?);
    rt::gset(n::G__A_NOT_THIS_DEBT, rt::pattern(rt::k(K + 8), &V::Int(0))?);
    rt::gset(n::G__A_PAYMENT, rt::pattern(rt::k(K + 9), &V::Int(0))?);
    rt::gset(n::G__A_DEBT_NAMED, rt::pattern(rt::k(K + 10), &V::Int(0))?);
    rt::gset(n::G__A_GREETING_CARD, rt::pattern(rt::k(K + 11), &V::Int(0))?);
    rt::gset(n::G__A_HAVE, rt::pattern(rt::k(K + 12 /* \\b(?:got|have|has|owe|owes|ive|weve|theyve|there'?s)\\b */), &V::Int(0))?);
    rt::gset(n::G__A_THINKING, rt::pattern(rt::k(K + 13), &V::Int(0))?);
    rt::gset(n::G__A_ASK, rt::pattern(rt::k(K + 14), &V::Int(0))?);
    rt::gset(n::G_A_DEBT_RATE, rt::k(K + 15).clone());
    rt::gset(n::G_A_DEBT_BALANCE, rt::k(K + 16).clone());
    rt::gset(n::G_A_DEBT_CHEAP, rt::k(K + 17).clone());
    rt::gset(n::G_A_DEBT_STORE, rt::k(K + 18).clone());
    rt::gset(n::G_A_DEBT_BNPL, rt::k(K + 19).clone());
    rt::gset(n::G_A_DEBT_NO_FIGURE, rt::k(K + 20).clone());
    rt::gset(n::G_A_BORROWING_WORDS, rt::pattern(rt::k(K + 21), &V::Int(0))?);
    rt::gset(n::G_observe, rt::def(&SIG_observe, vec![], self::observe));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
