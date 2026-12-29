//! Generated from `bot/compose/facts.py` by tools/py2rs.py.
//!
//! A card is not the date the person has already given.
//!
//! "when do we fly" and "when is my dentist appointment" ask for a fact the person has told the bot,
//! and the memory store hands the fact straight back - "In July.", "You're at the dentist on
//! tuesday." Both were answered by a knowledge card that read the subject and none of the date: the
//! airport check-in card for the flight, and "ring practices near you and ask whether they take new
//! NHS patients" to somebody who already has an appointment.
//!
//! So the reading is two questions, kept apart here and put together by the arbiter: does the line ask
//! *when* about the thing, and does a reply carry the date? A card that answers a different question
//! than the one asked then stands down, and nothing else about it changes.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 23;
const K: u32 = 904;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 745;
    pub const G_narrow: u32 = 746;
    pub const G_WHEN_ASK: u32 = 747;
    pub const G_HOW_TO_MOMENT: u32 = 748;
    pub const G_A_MONTH: u32 = 749;
    pub const G_A_CLOCK: u32 = 750;
    pub const G_MOST_WORDS: u32 = 751;
    pub const G_asks_for_a_when: u32 = 752;
    pub const G_holds_a_date: u32 = 753;
    pub const G_DATE_TOKEN: u32 = 754;
    pub const G__date_words: u32 = 755;
    pub const G_the_same_date: u32 = 756;
    pub const G_the_fact_asked_for: u32 = 757;
}


/// Whether the line asks when something is, rather than how to do it.
pub fn asks_for_a_when(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    if rt::truthy(&rt::method(&rt::g(n::G_HOW_TO_MOMENT), "search", &[{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } }], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_WHEN_ASK), "search", &[{ let o2 = v_text.clone(); if rt::truthy(&o2) { o2 } else { rt::k(K + 0 /*  */).clone() } }], &[])?)));
}
static SIG_asks_for_a_when: rt::Sig = rt::Sig { name: "asks_for_a_when", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether a reply carries a date, a weekday or a clock time.
///
/// `narrow.has_a_date` already knows what a written date looks like, and it counts a bare number
/// only when it is not money, so "over £150,000" is not read as a date here either.
pub fn holds_a_date(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    v_said = { let o3 = v_text.clone(); if rt::truthy(&o3) { o3 } else { rt::k(K + 0 /*  */).clone() } };
    return Ok(V::Bool((rt::truthy(&crate::memory::narrow::has_a_date(&[v_said.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G_A_CLOCK), "search", &[v_said.clone()], &[])?))));
}
static SIG_holds_a_date: rt::Sig = rt::Sig { name: "holds_a_date", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn _date_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::set({ let mut t4 = rt::Set::default();
    for x5 in rt::iter(&rt::method(&rt::g(n::G_DATE_TOKEN), "findall", &[{ let o6 = v_text.clone(); if rt::truthy(&o6) { o6 } else { rt::k(K + 0 /*  */).clone() } }], &[])?)? {
    let v_word = x5;
    let y4 = rt::method(&rt::lower(&v_word)?, "rstrip", &[rt::k(K + 1 /* . */).clone()], &[])?;
    rt::set_put(&mut t4, y4)?;
    }
t4 }));
}
static SIG__date_words: rt::Sig = rt::Sig { name: "_date_words", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether two replies name the same date, so a card that carries it needs no help.
pub fn the_same_date(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_one = a[0].clone();
    let mut v_two = a[1].clone();
    let mut v_first = V::Undef;
    v_first = self::_date_words(&[v_one.clone()])?;
    return Ok(V::Bool((rt::truthy(&v_first) && rt::meets(&v_first, &self::_date_words(&[v_two.clone()])?)?)));
}
static SIG_the_same_date: rt::Sig = rt::Sig { name: "the_same_date", params: &["one", "two"], positional: 2, vararg: false, kwarg: false };

/// Whether this reply is the date the line asked for.
pub fn the_fact_asked_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_reply = a[1].clone();
    if !rt::truthy(&self::asks_for_a_when(&[v_text.clone()])?) {
        return Ok(V::Bool(false));
    }
    if rt::gt(&V::int(rt::len(&rt::split(&{ let o7 = v_reply.clone(); if rt::truthy(&o7) { o7 } else { rt::k(K + 0 /*  */).clone() } })?)?), &rt::g(n::G_MOST_WORDS))? {
        return Ok(V::Bool(false));
    }
    return Ok(self::holds_a_date(&[v_reply.clone()])?);
}
static SIG_the_fact_asked_for: rt::Sig = rt::Sig { name: "the_fact_asked_for", params: &["text", "reply"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_narrow, rt::import_from(crate::memory::ID, "narrow")?);
    rt::gset(n::G_WHEN_ASK, rt::pattern(rt::k(K + 2), &V::Int(2))?);
    rt::gset(n::G_HOW_TO_MOMENT, rt::pattern(rt::k(K + 3), &V::Int(2))?);
    rt::gset(n::G_A_MONTH, rt::pattern(rt::k(K + 4), &V::Int(2))?);
    rt::gset(n::G_A_CLOCK, rt::pattern(rt::k(K + 5), &V::Int(2))?);
    rt::gset(n::G_MOST_WORDS, V::Int(45));
    rt::gset(n::G_asks_for_a_when, rt::def(&SIG_asks_for_a_when, vec![], self::asks_for_a_when));
    rt::gset(n::G_holds_a_date, rt::def(&SIG_holds_a_date, vec![], self::holds_a_date));
    rt::gset(n::G_DATE_TOKEN, rt::pattern(rt::k(K + 6), &V::Int(2))?);
    rt::gset(n::G__date_words, rt::def(&SIG__date_words, vec![], self::_date_words));
    rt::gset(n::G_the_same_date, rt::def(&SIG_the_same_date, vec![], self::the_same_date));
    rt::gset(n::G_the_fact_asked_for, rt::def(&SIG_the_fact_asked_for, vec![], self::the_fact_asked_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
