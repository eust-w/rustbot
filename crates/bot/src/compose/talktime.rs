//! Generated from `bot/compose/talktime.py` by tools/py2rs.py.
//!
//! A talk asked for at a time: "can we talk tonight", "can we chat later", "can you keep me company".
//!
//! Nothing here keeps a diary and there is no clock on this end, and that is the honest half of the
//! answer. What went wrong on main is the other half: these lines reached the search hedge ("I don't
//! know enough to answer that honestly. A search should sort you out quickly"), which hands a person
//! who wants a conversation a page about nothing. A friend offered a time does not say "look it up" -
//! they say when they are reachable, and ask what it is about.
//!
//! The reading is narrow on purpose:
//!
//!   - the ask is a talk word (talk, chat, speak, catch up, a word, a chat, a talk) with a *time* on
//!     the end and nothing else. The time is what makes it a plan, so `THE_TIME` is a closed list of
//!     days, parts of a day and points in one, and the anchor needs it to be all that is left. Without
//!     it "can we talk" keeps its chat line ("Yep, right here - go on.") and "can we talk properly"
//!     keeps the same one;
//!   - a thing named after the talk is the thing's own reading, not this one: "can we talk about my
//!     boiler" and "can we talk tomorrow about the rent" are the boiler and the rent;
//!   - "can you keep me company" is the same ask with no time on it, and nothing else reads it, so it
//!     does not have to carry one;
//!   - harm is never a plan: "can we talk tomorrow, i keep thinking about ending it" belongs to the
//!     safety cards and the care pools, which are asked first anyway - the fence here means this
//!     reading can never be the one that answers it.
//!
//! It is asked early in `_reply_for` (`bot/compose/fallback_chain.py`), before the hedge and before the
//! pools that answer a thing, and it stands down for any line that names what the talk is about.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 98;
const K: u32 = 8178;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 9369;
    pub const G_fallback: u32 = 9370;
    pub const G__DAY: u32 = 9371;
    pub const G__PART: u32 = 9372;
    pub const G__A_MARKER: u32 = 9373;
    pub const G_THE_TIME: u32 = 9374;
    pub const G_A_COURTESY: u32 = 9375;
    pub const G_A_COMPANY_ASK: u32 = 9376;
    pub const G_A_TALK_AT_A_TIME_ASK: u32 = 9377;
    pub const G_A_TALK_AT_A_TIME_HARM: u32 = 9378;
    pub const G_A_TALK_AT_A_TIME: u32 = 9379;
    pub const G_answer_for: u32 = 9380;
}


/// The honest line for a talk asked for at a time, or None when the line is something else.
pub fn answer_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_clean = V::Undef;
    v_said = if rt::isa(&v_memory, &[B::dict]) { v_memory.clone() } else { V::dict(rt::Dict::default()) };
    v_clean = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o2 = v_text.clone(); if rt::truthy(&o2) { o2 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_clean) {
        return Ok(V::None);
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G_A_TALK_AT_A_TIME_ASK), "match", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_COMPANY_ASK), "match", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_TALK_AT_A_TIME_HARM), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    return Ok(crate::compose::fallback_chain::_choose(&[rt::g(n::G_A_TALK_AT_A_TIME), v_said.clone(), v_clean.clone(), V::None])?);
}
static SIG_answer_for: rt::Sig = rt::Sig { name: "answer_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_fallback, rt::import_from(crate::compose::ID, "fallback")?);
    rt::gset(n::G__DAY, rt::k(K + 2).clone());
    rt::gset(n::G__PART, rt::k(K + 3).clone());
    rt::gset(n::G__A_MARKER, rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 4 /* (?:(?:this |next |on |by )(?: */), &rt::g_checked(n::G__DAY, "_DAY")?)?, rt::k(K + 5 /* )|(?: */))?, &rt::g_checked(n::G__DAY, "_DAY")?)?, rt::k(K + 6 /* )(?:\\s+(?: */))?, &rt::g_checked(n::G__PART, "_PART")?)?, rt::k(K + 7 /* ))?|(?:this |in the |in |during the |tomorrow )(?: */))?, &rt::g_checked(n::G__PART, "_PART")?)?, rt::k(K + 5 /* )|(?: */))?, &rt::g_checked(n::G__PART, "_PART")?)?, rt::k(K + 8))?);
    rt::gset(n::G_THE_TIME, rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 9 /* (?: */), &rt::g_checked(n::G__A_MARKER, "_A_MARKER")?)?, rt::k(K + 10 /* (?:\\s+ */))?, &rt::g_checked(n::G__A_MARKER, "_A_MARKER")?)?, rt::k(K + 11 /* ){0,2}) */))?);
    rt::gset(n::G_A_COURTESY, rt::k(K + 12 /* (?:\\s+(?:please|thanks|thank you|ta))? */).clone());
    rt::gset(n::G_A_COMPANY_ASK, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 13), &rt::g_checked(n::G_A_COURTESY, "A_COURTESY")?)?, rt::k(K + 14 /* |\\s+(?: */))?, &rt::g_checked(n::G_THE_TIME, "THE_TIME")?)?, rt::k(K + 15 /* ) */))?, &rt::g_checked(n::G_A_COURTESY, "A_COURTESY")?)?, rt::k(K + 16 /* )?\\s*[?.!]*$ */))?, &V::Int(0))?);
    rt::gset(n::G_A_TALK_AT_A_TIME_ASK, rt::pattern(&rt::add(&rt::add(&rt::add(rt::k(K + 17), &rt::g_checked(n::G_THE_TIME, "THE_TIME")?)?, &rt::g_checked(n::G_A_COURTESY, "A_COURTESY")?)?, rt::k(K + 18 /* \\s*[?.!]*$ */))?, &V::Int(0))?);
    rt::gset(n::G_A_TALK_AT_A_TIME_HARM, rt::pattern(rt::k(K + 19), &V::Int(0))?);
    rt::gset(n::G_A_TALK_AT_A_TIME, rt::k(K + 20).clone());
    rt::gset(n::G_answer_for, rt::def(&SIG_answer_for, vec![V::Undef, V::None], self::answer_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
