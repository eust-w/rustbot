//! Generated from `bot/compose/check_with_you.py` by tools/py2rs.py.
//!
//! A check-with-you question - "u ok with that", "is that ok with you" - gets an answer.
//!
//! One shape, and today it lands in seven different places, none of them an answer:
//!
//!     u ok with that           -> "Thanks for telling me - I'm here if you want to dig into any of that."
//!     are you ok with that     -> "I'm a chatbot, not a person: a program built to help ..."
//!     are you fine with that   -> "That's beyond what I know well, sorry. Searching for it ..."
//!     u happy with that        -> "Lovely to hear. Enjoy it!"
//!     you good with that plan  -> "Got it. Is there anything you'd like a hand with?"
//!     is that ok with you      -> "I don't know enough to answer that honestly. A search should ..."
//!     does that work for you   -> "That's beyond what I know well, sorry. Searching for it ..."
//!
//! Three of those are the search hedge, two are receipts (the person's own words handed back), one
//! reads "are you ok" as a question about what the bot is, and "u happy with that" was taken as a
//! report of good news. The line is not any of those things: the person is checking a plan against
//! the bot, and the only honest answer is agreement plus whose call it is. The bot has no stake; the
//! person does, so the line says it is fine by the bot and leaves it with them.
//!
//! The shapes are tight on purpose - the bot as the subject with a stance word and a connector, or
//! an object stance with the bot as the one it has to suit - because the same words in other orders
//! belong to other readers: "is that ok to drive on" is a question about a thing (the cards have the
//! driving rules), "are you safe to talk to" is the privacy card, and "u alright to drive" is the
//! person checking themselves, which has no business being answered by a bot.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 15;
const K: u32 = 521;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 467;
    pub const G__STANCE: u32 = 468;
    pub const G__OBJECT: u32 = 469;
    pub const G__A_CHECK_ASKED: u32 = 470;
    pub const G__A_THING_FOR_YOU: u32 = 471;
    pub const G__A_VERB_FOR_YOU: u32 = 472;
    pub const G__A_VERB_YOU: u32 = 473;
    pub const G__BARE_STANCE: u32 = 474;
    pub const G__BARE_FOR_YOU: u32 = 475;
    pub const G_A_CHECK: u32 = 476;
    pub const G_AGREED: u32 = 477;
    pub const G__NOT_A_CHECK: u32 = 478;
    pub const G_reads_as_a_check: u32 = 479;
    pub const G_answer_for: u32 = 480;
}


/// True when the line is a check of a plan against the bot.
pub fn reads_as_a_check(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_shape = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::b(B::re_sub, &[rt::k(K + 1 /* [^a-z0-9'? ] */).clone(), rt::k(K + 0 /*   */).clone(), rt::lower(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 2 /*  */).clone() } })?], &[])?)?, rt::k(K + 0 /*   */))?;
    if rt::truthy(&rt::method(&rt::g(n::G__NOT_A_CHECK), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    'l3: for x2 in rt::iter(&rt::g(n::G_A_CHECK))? {
        v_shape = x2;
        if (rt::truthy(&rt::method(&v_shape, "search", &[v_said.clone()], &[])?) || (rt::is(&v_shape, &rt::g(n::G__BARE_FOR_YOU)) && rt::truthy(&rt::method(&v_shape, "search", &[rt::strip(&v_said)?], &[])?))) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG_reads_as_a_check: rt::Sig = rt::Sig { name: "reads_as_a_check", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The agreement line, or None when this is not a check-with-you question.
pub fn answer_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_choose = a[2].clone();
    if !rt::truthy(&self::reads_as_a_check(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    if rt::is_none(&v_choose) {
        v_choose = V::Builtin(B::random_choice);
    }
    return Ok(rt::call(&v_choose.clone(), &[rt::g(n::G_AGREED)], &[])?);
}
static SIG_answer_for: rt::Sig = rt::Sig { name: "answer_for", params: &["text", "memory", "choose"], positional: 3, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G__STANCE, rt::k(K + 3).clone());
    rt::gset(n::G__OBJECT, rt::k(K + 4).clone());
    rt::gset(n::G__A_CHECK_ASKED, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 5), &rt::g_checked(n::G__STANCE, "_STANCE")?)?, rt::k(K + 6 /* \\s+(?:with|wiv|wid|about|by)\\s+ */))?, &rt::g_checked(n::G__OBJECT, "_OBJECT")?)?, rt::k(K + 7 /* \\b */))?, &V::Int(0))?);
    rt::gset(n::G__A_THING_FOR_YOU, rt::pattern(rt::k(K + 8), &V::Int(0))?);
    rt::gset(n::G__A_VERB_FOR_YOU, rt::pattern(rt::k(K + 9), &V::Int(0))?);
    rt::gset(n::G__A_VERB_YOU, rt::pattern(rt::k(K + 10), &V::Int(0))?);
    rt::gset(n::G__BARE_STANCE, rt::k(K + 11 /* (?:ok|okay|alright|all\\s+right|fine|happy|cool|easy|content) */).clone());
    rt::gset(n::G__BARE_FOR_YOU, rt::pattern(&rt::add(&rt::add(rt::k(K + 12 /* ^\\s*(?:so\\s+)?(?: */), &rt::g_checked(n::G__BARE_STANCE, "_BARE_STANCE")?)?, rt::k(K + 13))?, &V::Int(0))?);
    rt::gset(n::G_A_CHECK, V::tuple(vec![rt::g_checked(n::G__A_CHECK_ASKED, "_A_CHECK_ASKED")?, rt::g_checked(n::G__A_THING_FOR_YOU, "_A_THING_FOR_YOU")?, rt::g_checked(n::G__A_VERB_FOR_YOU, "_A_VERB_FOR_YOU")?, rt::g_checked(n::G__A_VERB_YOU, "_A_VERB_YOU")?, rt::g_checked(n::G__BARE_FOR_YOU, "_BARE_FOR_YOU")?]));
    rt::gset(n::G_AGREED, rt::k(K + 14).clone());
    rt::gset(n::G__NOT_A_CHECK, rt::pattern(rt::k(K + 15), &V::Int(0))?);
    rt::gset(n::G_reads_as_a_check, rt::def(&SIG_reads_as_a_check, vec![], self::reads_as_a_check));
    rt::gset(n::G_answer_for, rt::def(&SIG_answer_for, vec![V::Undef, V::None, V::None], self::answer_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
