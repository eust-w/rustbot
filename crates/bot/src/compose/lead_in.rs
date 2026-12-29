//! Generated from `bot/compose/lead_in.py` by tools/py2rs.py.
//!
//! A lead-in in front of the ask is not part of the ask.
//!
//! People chain a question onto what was just said, and the word they chain it with is not part of
//! it: "and", "also", "ok so", "but", "then". Main answers some of those and loses others, because
//! the reading of a line as a question is anchored at its first word:
//!
//!     is b&q open on sunday
//!       -> "The opening hours are the first thing a venue changes and the last thing it tells
//!           anyone ... Their own page or map listing has the current ones."
//!     and is b&q open on sunday
//!       -> "Ask away, I'm listening. What's going on?"
//!
//! The same ask, two letters in front of it, and the person gets the floor - a line that would fit
//! any message, which is the one thing this lane exists to keep off their screen. It reads as noise
//! rather than as a shrug, which is why nothing caught it: the line is not a hedge, so every pool
//! that stands down for a hedge kept it.
//!
//! What this module does, and only this: a line whose first words are a lead-in and whose *rest* is
//! a question, where what the bot would say to the whole line is only the floor or a hedge, is
//! answered as the question it is - by the same composer, asked about the rest of the line. The
//! composer is not reimplemented here; `fallback.reply_for` is the one that answers, so the pool the
//! person gets is the pool they would have got without the two letters in front.
//!
//! It stands down on everything else:
//!
//! - a line that is not a question after the lead-in ("and my mum is in hospital", "and it was
//!   lovely") keeps whatever answered it - stripping the lead-in from a report would make the bot
//!   answer a question nobody asked;
//! - a line the bot can already answer keeps its answer: the floor-and-hedge test is what decides,
//!   so "and can you smell gas" still gets the gas card, and a card is never replaced;
//! - a line whose stripped ask gets only the floor too ("and what about it") gains nothing, so
//!   nothing is said;
//! - a first turn pointing back at nothing ("and what about that") is left to the modules that read
//!   a conversation that has not started.
//!
//! The composer is asked twice - once about the whole line, once about the rest - so the rule is
//! general rather than a list of lead-ins bolted onto one reader: any reader that is anchored at the
//! first word is covered, and a reader that already tolerates a lead-in gives the same answer both
//! times and this module stands down.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 48;
const K: u32 = 5158;

/// Where this module keeps its names.
pub mod n {
    pub const G_copy: u32 = 6855;
    pub const G_re: u32 = 6856;
    pub const G_fallback: u32 = 6857;
    pub const G_ack: u32 = 6858;
    pub const G_LEAD_IN: u32 = 6859;
    pub const G_A_QUESTION: u32 = 6860;
    pub const G_FEWEST_WORDS: u32 = 6861;
    pub const G_THE_FLOOR_OR_A_NOD: u32 = 6862;
    pub const G__only_the_floor_or_a_nod: u32 = 6863;
    pub const G__the_rest_after_the_lead_in: u32 = 6864;
    pub const G__a_copy: u32 = 6865;
    pub const G__read_as_its_own_line: u32 = 6866;
    pub const G_NAMED_HELP_NOW: u32 = 6867;
    pub const G_NO_NEWS: u32 = 6868;
    pub const G__an_echo_of_the_ask: u32 = 6869;
    pub const G__a_reply_of_its_own: u32 = 6870;
    pub const G_the_answer_the_lead_in_hid: u32 = 6871;
}


/// True when the reply is nothing but the floor, a nod or a receipt.
pub fn _only_the_floor_or_a_nod(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::strip(&rt::str(&{ let o1 = v_said.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if !rt::truthy(&v_text) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::call(&rt::g(crate::compose::fallback::n::G_is_a_hedge), &[v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    let r2: Result<(), rt::Exc> = 't2: {
        if rt::truthy(&rt::tr!('t2, crate::memory::ack::reads_as_a_receipt(&[v_text.clone()]))) {
            return Ok(V::Bool(true));
        }
        Ok(())
    };
    if let Err(e2) = r2 {
        {
        }
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_THE_FLOOR_OR_A_NOD), "match", &[v_text.clone()], &[])?)));
}
static SIG__only_the_floor_or_a_nod: rt::Sig = rt::Sig { name: "_only_the_floor_or_a_nod", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The question the line asks once the lead-in is off it, or "" when there is no lead-in.
pub fn _the_rest_after_the_lead_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_rest = V::Undef;
    v_match = rt::method(&rt::g(n::G_LEAD_IN), "match", &[v_line.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_rest = rt::strip(&rt::slice(&v_line, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?)?;
    if (!rt::truthy(&v_rest) || !rt::truthy(&rt::method(&rt::g(n::G_A_QUESTION), "match", &[v_rest.clone()], &[])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::lt(&V::int(rt::len(&rt::split(&v_rest)?)?), &rt::g(n::G_FEWEST_WORDS))? {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(v_rest.clone());
}
static SIG__the_rest_after_the_lead_in: rt::Sig = rt::Sig { name: "_the_rest_after_the_lead_in", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// A copy of memory to ask a question of, the way the runtime makes one for a module.
pub fn _a_copy(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let r3: Result<(), rt::Exc> = 't3: {
        return Ok({ let mut d4 = rt::Dict::default();
        for x5 in rt::tr!('t3, rt::iter(&rt::tr!('t3, rt::method(&v_memory, "items", &[], &[])))) {
        let u6 = rt::tr!('t3, rt::unpack(&x5, 2));
        let v_key = u6[0].clone();
        let v_value = u6[1].clone();
        let (a4, b4) = (v_key.clone(), if rt::eq_str(&v_key, "turns") { v_value.clone() } else { rt::tr!('t3, rt::b(B::copy_deepcopy, &[v_value.clone()], &[])) });
        rt::tr!('t3, rt::dict_put(&mut d4, a4, b4));
        }
V::dict(d4) });
        Ok(())
    };
    if let Err(e3) = r3 {
        {
            return Ok(v_memory.clone());
        }
    }
    unreachable!();
}
static SIG__a_copy: rt::Sig = rt::Sig { name: "_a_copy", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The conversation's memory, with the understanding reread for the shorter line.
///
/// Everything in the composer reads `memory["understood"]`, and by the time a module is asked
/// that is the reading of the *whole* line - `and is b&q open on sunday` is a statement because
/// it opens with `and`. Asking the composer about `is b&q open on sunday` with that reading in
/// place gives the same floor line again, which is how the first cut of this module answered
/// nothing at all. The reading is redone here for the words that are left, and only that: the
/// understanding writes `understood` and nothing else, so no fact is filed twice.
pub fn _read_as_its_own_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_rest = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_mine = V::Undef;
    v_mine = self::_a_copy(&[v_memory.clone()])?;
    let r7: Result<(), rt::Exc> = 't7: {
        let _ = rt::tr!('t7, rt::import_from(crate::modules::ID, "understand"));
        let _ = rt::tr!('t7, crate::modules::understand::observe(&[v_rest.clone(), v_mine.clone()]));
        Ok(())
    };
    if let Err(e7) = r7 {
        {
            return Ok(v_mine.clone());
        }
    }
    return Ok(v_mine.clone());
}
static SIG__read_as_its_own_line: rt::Sig = rt::Sig { name: "_read_as_its_own_line", params: &["rest", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the reply says nothing the ask did not already say.
///
/// "Is b&q open on sunday — noted." and "Is b&q open on sunday. Not long now, then." are the
/// person's own words in a frame. They are not the floor, so the floor test let them through, and
/// in a conversation that is the shape the composer answers a chained ask with: the module stood
/// down and the person kept the receipt. A card says something the ask did not ("the opening
/// hours are the first thing a venue changes"), and that stays the answer.
pub fn _an_echo_of_the_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_asked = V::Undef;
    v_words = rt::b(B::re_findall, &[rt::k(K + 2 /* [a-z0-9&']+ */).clone(), rt::lower(&rt::str(&{ let o8 = v_said.clone(); if rt::truthy(&o8) { o8 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    v_asked = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 2 /* [a-z0-9&']+ */).clone(), rt::lower(&rt::str(&{ let o9 = v_line.clone(); if rt::truthy(&o9) { o9 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?], &[])?;
    return Ok(V::Bool(!rt::truthy(&V::list({ let mut l10: Vec<V> = Vec::new();
    for x11 in rt::iter(&v_words)? {
    let v_word = x11;
    if !(!rt::contains(&rt::g(n::G_NO_NEWS), &v_word)? && !rt::contains(&v_asked, &v_word)?) { continue; }
    l10.push(v_word.clone());
    }
l10 }))));
}
static SIG__an_echo_of_the_ask: rt::Sig = rt::Sig { name: "_an_echo_of_the_ask", params: &["said", "line"], positional: 2, vararg: false, kwarg: false };

/// True when the reply says something of its own rather than handing the turn back.
pub fn _a_reply_of_its_own(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    return Ok(V::Bool((rt::truthy(&v_said) && !rt::truthy(&self::_only_the_floor_or_a_nod(&[v_said.clone()])?))));
}
static SIG__a_reply_of_its_own: rt::Sig = rt::Sig { name: "_a_reply_of_its_own", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The reply the ask would have had without the lead-in, or None.
///
/// `memory` is the module's own copy, so the second question is asked of the same conversation.
/// The first question gets a copy of its own: a call that reads memory must not leave a trace
/// that changes what the second call sees.
pub fn the_answer_the_lead_in_hid(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_whole = V::Undef;
    let mut v_without = V::Undef;
    let mut v_alone = V::Undef;
    let mut v_fresh = V::Undef;
    v_line = rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::strip(&rt::str(&{ let o12 = v_text.clone(); if rt::truthy(&o12) { o12 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    v_rest = self::_the_rest_after_the_lead_in(&[v_line.clone()])?;
    if !rt::truthy(&v_rest) {
        return Ok(V::None);
    }
    v_whole = crate::compose::fallback_chain::reply_for(&[v_line.clone(), self::_a_copy(&[v_memory.clone()])?, V::Bool(true)])?;
    if (!rt::truthy(&self::_only_the_floor_or_a_nod(&[v_whole.clone()])?) && !rt::truthy(&self::_an_echo_of_the_ask(&[v_whole.clone(), v_line.clone()])?)) {
        return Ok(V::None);
    }
    v_without = crate::compose::fallback_chain::reply_for(&[v_rest.clone(), self::_read_as_its_own_line(&[v_rest.clone(), v_memory.clone()])?, V::Bool(true)])?;
    if (!rt::truthy(&self::_a_reply_of_its_own(&[v_without.clone()])?) || rt::eq(&v_without, &v_whole)) {
        v_alone = { let mut d13 = rt::Dict::default();
        for x14 in rt::iter(&rt::method(&v_memory, "items", &[], &[])?)? {
        let u15 = rt::unpack(&x14, 2)?;
        let v_key = u15[0].clone();
        let v_value = u15[1].clone();
        if !!rt::eq_str(&v_key, "turns") { continue; }
        let (a13, b13) = (v_key.clone(), v_value.clone());
        rt::dict_put(&mut d13, a13, b13)?;
        }
V::dict(d13) };
        v_fresh = crate::compose::fallback_chain::reply_for(&[v_rest.clone(), self::_read_as_its_own_line(&[v_rest.clone(), v_alone.clone()])?, V::Bool(true)])?;
        if (rt::truthy(&v_fresh) && rt::truthy(&self::_a_reply_of_its_own(&[v_fresh.clone()])?) && !rt::eq(&v_fresh, &v_whole)) {
            v_without = v_fresh.clone();
        }
    }
    if !rt::truthy(&v_without) {
        return Ok(V::None);
    }
    if rt::eq(&v_without, &v_whole) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_NAMED_HELP_NOW), "search", &[rt::str(&{ let o16 = v_whole.clone(); if rt::truthy(&o16) { o16 } else { rt::k(K + 0 /*  */).clone() } })], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NAMED_HELP_NOW), "search", &[rt::str(&{ let o17 = v_without.clone(); if rt::truthy(&o17) { o17 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::_a_reply_of_its_own(&[v_without.clone()])?) {
        return Ok(V::None);
    }
    return Ok(v_without.clone());
}
static SIG_the_answer_the_lead_in_hid: rt::Sig = rt::Sig { name: "the_answer_the_lead_in_hid", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_fallback, rt::import_from(crate::compose::ID, "fallback")?);
    rt::gset(n::G_ack, rt::import_from(crate::memory::ID, "ack")?);
    rt::gset(n::G_LEAD_IN, rt::pattern(rt::k(K + 4), &V::Int(2))?);
    rt::gset(n::G_A_QUESTION, rt::pattern(rt::k(K + 5), &V::Int(2))?);
    rt::gset(n::G_FEWEST_WORDS, V::Int(3));
    rt::gset(n::G_THE_FLOOR_OR_A_NOD, rt::pattern(rt::k(K + 6), &V::Int(2))?);
    rt::gset(n::G__only_the_floor_or_a_nod, rt::def(&SIG__only_the_floor_or_a_nod, vec![], self::_only_the_floor_or_a_nod));
    rt::gset(n::G__the_rest_after_the_lead_in, rt::def(&SIG__the_rest_after_the_lead_in, vec![], self::_the_rest_after_the_lead_in));
    rt::gset(n::G__a_copy, rt::def(&SIG__a_copy, vec![], self::_a_copy));
    rt::gset(n::G__read_as_its_own_line, rt::def(&SIG__read_as_its_own_line, vec![], self::_read_as_its_own_line));
    rt::gset(n::G_NAMED_HELP_NOW, rt::pattern(rt::k(K + 7), &V::Int(2))?);
    rt::gset(n::G_NO_NEWS, rt::b(B::frozenset, &[rt::split(rt::k(K + 8))?], &[])?);
    rt::gset(n::G__an_echo_of_the_ask, rt::def(&SIG__an_echo_of_the_ask, vec![], self::_an_echo_of_the_ask));
    rt::gset(n::G__a_reply_of_its_own, rt::def(&SIG__a_reply_of_its_own, vec![], self::_a_reply_of_its_own));
    rt::gset(n::G_the_answer_the_lead_in_hid, rt::def(&SIG_the_answer_the_lead_in_hid, vec![], self::the_answer_the_lead_in_hid));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
