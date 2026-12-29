//! Generated from `bot/memory/returns.py` by tools/py2rs.py.
//!
//! A line that takes the chat back to something said earlier, and asks about it.
//!
//!     im going to lisbon in may
//!     my son starts school in september
//!     back to lisbon, what should i see
//!
//! The last line names the thing it returns to and then asks about it. Read whole, it reached the
//! back-pain entry: "back" is the return in "back to", not the body part, and the thing the person
//! named - Lisbon - never got to the question. So `find()` answered "A back like that: give it two
//! to six weeks". The same shape is a hedge when the thing does have an entry but the question no
//! longer names it: "so about the washing machine, what should i get" reached nothing at all.
//!
//! What this reads is the two parts separately: the opener is the return, the thing after it is what
//! the question is about, and the ask is the rest. The ask is then put back together with the thing
//! in it - after the first question word when the ask has one ("what should i get" / "washing
//! machine" -> "what washing machine should i get", which is how English asks it), and at the end
//! otherwise ("what should i see" + "lisbon") - and only a version that reaches a real entry, that
//! names the thing, and that is not the entry the whole line already reached, is handed on.
//!
//! Nothing is invented: the ask is the person's words and the reply comes from the entry. A line
//! with no ask ("back to lisbon" alone), a thing the chat never mentioned, or no entry for it all
//! leave the turn exactly as it was.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 371;
const K: u32 = 61571;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 28588;
    pub const G_topics: u32 = 28589;
    pub const G_OPENERS: u32 = 28590;
    pub const G_STORE_FRAME: u32 = 28591;
    pub const G_POINTER: u32 = 28592;
    pub const G_ASK_OPENS: u32 = 28593;
    pub const G_NOTHING_NAMED: u32 = 28594;
    pub const G__the_chat_has: u32 = 28595;
    pub const G__the_parts: u32 = 28596;
    pub const G__the_lines: u32 = 28597;
    pub const G__the_domain_of_the_chat: u32 = 28598;
    pub const G_a_return_to_the_topic: u32 = 28599;
    pub const G_the_thing_named: u32 = 28600;
    pub const G_QUANTITY_ASK: u32 = 28601;
    pub const G_A_NUMBER: u32 = 28602;
    pub const G__the_sentence_with_the_amount: u32 = 28603;
    pub const G_as_the_same_answer: u32 = 28604;
    pub const G_a_bare_return: u32 = 28605;
}


/// True when the chat has said one of these words, so the return points at something real.
pub fn _the_chat_has(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    if rt::isa(&v_memory, &[B::dict]) {
        'l3: for x1 in rt::iter(&{ let o2 = rt::get(&v_memory, rt::k(K + 1 /* turns */))?; if rt::truthy(&o2) { o2 } else { rt::k(K + 0).clone() } })? {
            v_turn = x1;
            if !rt::isa(&v_turn, &[B::dict]) {
                continue 'l3;
            }
            v_said = rt::bit_or(&rt::b(B::set, &[crate::memory::topics::words(&[{ let o4 = rt::get(&v_turn, rt::k(K + 3 /* user */))?; if rt::truthy(&o4) { o4 } else { rt::k(K + 2 /*  */).clone() } }])?], &[])?, &rt::b(B::set, &[crate::memory::topics::words(&[{ let o5 = rt::get(&v_turn, rt::k(K + 4 /* bot */))?; if rt::truthy(&o5) { o5 } else { rt::k(K + 2 /*  */).clone() } }])?], &[])?)?;
            if rt::truthy(&rt::method(&v_said, "intersection", &[v_words.clone()], &[])?) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__the_chat_has: rt::Sig = rt::Sig { name: "_the_chat_has", params: &["words", "memory"], positional: 2, vararg: false, kwarg: false };

/// The thing the line goes back to, and the ask after it, or None.
///
/// Both orders people use are here: the comma ("back to lisbon, what should i see") and the ask
/// straight after the thing ("back to lisbon what should i see"), where the split is at the
/// first question word.
pub fn _the_parts(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_ask = V::Undef;
    let mut v_found = V::Undef;
    let mut v_named = V::Undef;
    v_match = rt::method(&rt::g(n::G_OPENERS), "match", &[rt::method(&rt::g(n::G_STORE_FRAME), "sub", &[rt::k(K + 2 /*  */).clone(), rt::str(&{ let o6 = v_text.clone(); if rt::truthy(&o6) { o6 } else { rt::k(K + 2 /*  */).clone() } })], &[])?], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_rest = rt::strip(&rt::method(&v_match, "group", &[rt::k(K + 5 /* rest */).clone()], &[])?)?;
    if !rt::truthy(&v_rest) {
        return Ok(V::None);
    }
    let p7_0 = V::None;
    let p7_1 = rt::k(K + 2 /*  */).clone();
    v_thing = p7_0;
    v_ask = p7_1;
    if rt::contains(&v_rest, rt::k(K + 6 /* , */))? {
        let w8 = rt::method(&v_rest, "split", &[rt::k(K + 6 /* , */).clone(), V::Int(1)], &[])?;
        let u8 = rt::unpack(&w8, 2)?;
        v_thing = u8[0].clone();
        v_ask = u8[1].clone();
    } else {
        v_found = rt::b(B::re_search, &[rt::k(K + 7).clone(), v_rest.clone(), V::Int(2)], &[])?;
        if rt::truthy(&v_found) {
            let p9_0 = rt::slice(&v_rest, &V::None, &rt::method(&v_found, "start", &[], &[])?, &V::None)?;
            let p9_1 = rt::slice(&v_rest, &rt::method(&v_found, "start", &[], &[])?, &V::None, &V::None)?;
            v_thing = p9_0;
            v_ask = p9_1;
        }
    }
    if rt::is_none(&v_thing) {
        return Ok(V::None);
    }
    v_thing = rt::method(&v_thing, "strip", &[rt::k(K + 8 /*  ,.:;?! */).clone()], &[])?;
    v_ask = rt::method(&v_ask, "strip", &[rt::k(K + 8 /*  ,.:;?! */).clone()], &[])?;
    if (!rt::truthy(&v_thing) || !rt::truthy(&v_ask)) {
        return Ok(V::None);
    }
    if (rt::eq_str(&rt::strip(&rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 10 /* opener */).clone()], &[])?)?)?, "about") && !rt::contains(&v_rest, rt::k(K + 6 /* , */))?) {
        return Ok(V::None);
    }
    v_named = V::list({ let mut l10: Vec<V> = Vec::new();
    for x11 in rt::iter(&crate::memory::topics::words(&[v_thing.clone()])?)? {
    let v_word = x11;
    if !!rt::contains(&rt::g(n::G_POINTER), &v_word)? { continue; }
    l10.push(v_word.clone());
    }
l10 });
    if (!rt::truthy(&v_named) || rt::le(&rt::b(B::set, &[v_named.clone()], &[])?, &rt::g(n::G_NOTHING_NAMED))?) {
        return Ok(V::None);
    }
    return Ok(V::tuple(vec![v_named.clone(), v_ask.clone()]));
}
static SIG__the_parts: rt::Sig = rt::Sig { name: "_the_parts", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The ask with the thing written into it, in the orders worth trying.
///
/// Only the orders English uses. "what" and "which" take the thing straight after them ("what
/// washing machine should i get"), "how much" and "how many" the same ("how much paint will the
/// front room need"), and any other ask takes the thing at its end ("where should i eat" +
/// "lisbon"). A length ask is not written at all: "how long will it take" + "weight" is no
/// question anyone asks, and the entry it would reach answers how to lose weight rather than how
/// long it takes.
pub fn _the_lines(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_named = a[0].clone();
    let mut v_ask = a[1].clone();
    let mut v_thing = V::Undef;
    let mut v_measure = V::Undef;
    let mut v_first = V::Undef;
    let mut v_space = V::Undef;
    let mut v_after = V::Undef;
    v_thing = rt::method(rt::k(K + 11 /*   */), "join", &[v_named.clone()], &[])?;
    v_measure = rt::b(B::re_match, &[rt::k(K + 12 /* ^(how\\s+(?:much|many))\\s+(.+)$ */).clone(), v_ask.clone(), V::Int(2)], &[])?;
    if rt::truthy(&v_measure) {
        return Ok(V::list(vec![rt::strip(&rt::add(&rt::add(&rt::add(&rt::add(&rt::method(&v_measure, "group", &[V::Int(1)], &[])?, rt::k(K + 11 /*   */))?, &v_thing)?, rt::k(K + 11 /*   */))?, &rt::method(&v_measure, "group", &[V::Int(2)], &[])?)?)?]));
    }
    let w12 = rt::method(&v_ask, "partition", &[rt::k(K + 11 /*   */).clone()], &[])?;
    let u12 = rt::unpack(&w12, 3)?;
    v_first = u12[0].clone();
    v_space = u12[1].clone();
    v_after = u12[2].clone();
    if rt::contains(rt::k(K + 13), &rt::lower(&v_first)?)? {
        return Ok(V::list(vec![rt::strip(&rt::add(&rt::add(&rt::add(&rt::add(&v_first, rt::k(K + 11 /*   */))?, &v_thing)?, rt::k(K + 11 /*   */))?, &v_after)?)?, rt::strip(&rt::add(&rt::add(&v_ask, rt::k(K + 11 /*   */))?, &v_thing)?)?]));
    }
    if rt::truthy(&rt::b(B::re_match, &[rt::k(K + 14 /* ^how\\b */).clone(), v_ask.clone(), V::Int(2)], &[])?) {
        return Ok(V::list(vec![]));
    }
    return Ok(V::list(vec![rt::strip(&rt::add(&rt::add(&v_ask, rt::k(K + 11 /*   */))?, &v_thing)?)?]));
}
static SIG__the_lines: rt::Sig = rt::Sig { name: "_the_lines", params: &["named", "ask"], positional: 2, vararg: false, kwarg: false };

/// The domain of the entry the chat's own line about this thing reached, or "".
///
/// A thing is not always a thing. "back to the house, what should we offer" was written into
/// "what should we offer house", and the entry that names a house is the one on house music: the
/// person buying a house was handed a Daft Punk album. What the chat already knows about the
/// thing is the line that named it, and the entry that line reached is filed under a domain -
/// the house was `money`, the music is `entertainment`. A return stays in the domain of the line
/// that named the thing; where that line reached nothing there is nothing to check against and
/// the line is left to stand on its own words.
pub fn _the_domain_of_the_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_named = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    let mut v_item = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    v_said = rt::b(B::set, &[v_named.clone()], &[])?;
    'l15: for x13 in rt::iter(&rt::b(B::reversed, &[rt::b(B::list, &[{ let o14 = rt::get(&v_memory, rt::k(K + 1 /* turns */))?; if rt::truthy(&o14) { o14 } else { rt::k(K + 0).clone() } }], &[])?], &[])?)? {
        v_turn = x13;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l15;
        }
        v_line = { let o16 = rt::get(&v_turn, rt::k(K + 3 /* user */))?; if rt::truthy(&o16) { o16 } else { rt::k(K + 2 /*  */).clone() } };
        if !rt::truthy(&rt::method(&v_said, "intersection", &[crate::memory::topics::words(&[v_line.clone()])?], &[])?) {
            continue 'l15;
        }
        let r17: Result<(), rt::Exc> = 't17: {
            v_item = rt::tr!('t17, crate::memory::topics::_entry(&[v_line.clone()]));
            Ok(())
        };
        if let Err(e17) = r17 {
            {
                return Ok(rt::k(K + 2 /*  */).clone());
            }
        }
        return Ok(if !rt::is_none(&v_item) { rt::str(&{ let o18 = rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 15 /* domain */).clone(), rt::k(K + 2 /*  */).clone()], &[])?; if rt::truthy(&o18) { o18 } else { rt::k(K + 2 /*  */).clone() } }) } else { rt::k(K + 2 /*  */).clone() });
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG__the_domain_of_the_chat: rt::Sig = rt::Sig { name: "_the_domain_of_the_chat", params: &["named", "memory"], positional: 2, vararg: false, kwarg: false };

/// The ask with the thing the line goes back to written into it, or "".
///
/// One line only: the first version that reaches an entry which the whole line does not, and
/// which the thing brought with it. Everything else leaves the turn exactly as it was.
pub fn a_return_to_the_topic(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_parts = V::Undef;
    let mut v_named = V::Undef;
    let mut v_ask = V::Undef;
    let mut v_whole = V::Undef;
    let mut v_without = V::Undef;
    let mut v_domain = V::Undef;
    let mut v_line = V::Undef;
    let mut v_item = V::Undef;
    v_parts = self::_the_parts(&[v_text.clone()])?;
    if !rt::truthy(&v_parts) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    let w19 = v_parts.clone();
    let u19 = rt::unpack(&w19, 2)?;
    v_named = u19[0].clone();
    v_ask = u19[1].clone();
    if !rt::truthy(&self::_the_chat_has(&[rt::b(B::set, &[v_named.clone()], &[])?, v_memory.clone()])?) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    let r20: Result<(), rt::Exc> = 't20: {
        v_whole = rt::tr!('t20, crate::memory::topics::_entry(&[v_text.clone()]));
        v_without = rt::tr!('t20, crate::memory::topics::_entry(&[v_ask.clone()]));
        Ok(())
    };
    if let Err(e20) = r20 {
        {
            return Ok(rt::k(K + 2 /*  */).clone());
        }
    }
    v_domain = self::_the_domain_of_the_chat(&[v_named.clone(), v_memory.clone()])?;
    'l22: for x21 in rt::iter(&self::_the_lines(&[v_named.clone(), v_ask.clone()])?)? {
        v_line = x21;
        let r23: Result<(), rt::Exc> = 't23: {
            v_item = rt::tr!('t23, crate::memory::topics::_entry(&[v_line.clone()]));
            Ok(())
        };
        if let Err(e23) = r23 {
            {
                continue 'l22;
            }
        }
        if rt::is_none(&v_item) {
            continue 'l22;
        }
        if (!rt::is_none(&v_whole) && rt::is(&v_item, &v_whole)) {
            continue 'l22;
        }
        if (!rt::truthy(&crate::memory::topics::_names_it(&[v_line.clone(), v_item.clone()])?) && !rt::is_none(&v_without) && rt::is(&v_without, &v_item)) {
            continue 'l22;
        }
        if (rt::truthy(&v_domain) && !rt::eq(&rt::str(&{ let o24 = rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 15 /* domain */).clone(), rt::k(K + 2 /*  */).clone()], &[])?; if rt::truthy(&o24) { o24 } else { rt::k(K + 2 /*  */).clone() } }), &v_domain)) {
            continue 'l22;
        }
        return Ok(v_line.clone());
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG_a_return_to_the_topic: rt::Sig = rt::Sig { name: "a_return_to_the_topic", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The thing the line goes back to, as the person typed it, or "".
pub fn the_thing_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_rest = V::Undef;
    v_match = rt::method(&rt::g(n::G_OPENERS), "match", &[rt::str(&{ let o25 = v_text.clone(); if rt::truthy(&o25) { o25 } else { rt::k(K + 2 /*  */).clone() } })], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    v_rest = rt::strip(&rt::method(&v_match, "group", &[rt::k(K + 5 /* rest */).clone()], &[])?)?;
    if !rt::contains(&v_rest, rt::k(K + 6 /* , */))? {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    return Ok(rt::method(&rt::index(&rt::method(&v_rest, "split", &[rt::k(K + 6 /* , */).clone(), V::Int(1)], &[])?, &V::Int(0))?, "strip", &[rt::k(K + 8 /*  ,.:;?! */).clone()], &[])?);
}
static SIG_the_thing_named: rt::Sig = rt::Sig { name: "the_thing_named", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The sentence of `answer` that gives the amount, or "" when none of them does.
pub fn _the_sentence_with_the_amount(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_sentence = V::Undef;
    'l28: for x26 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 16 /* (?<=[.!?])\\s+ */).clone(), rt::str(&{ let o27 = v_answer.clone(); if rt::truthy(&o27) { o27 } else { rt::k(K + 2 /*  */).clone() } })], &[])?)? {
        v_sentence = x26;
        if (rt::truthy(&rt::strip(&v_sentence)?) && rt::truthy(&rt::method(&rt::g(n::G_A_NUMBER), "search", &[v_sentence.clone()], &[])?)) {
            return Ok(rt::strip(&v_sentence)?);
        }
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG__the_sentence_with_the_amount: rt::Sig = rt::Sig { name: "_the_sentence_with_the_amount", params: &["answer"], positional: 1, vararg: false, kwarg: false };

/// The answer framed as the same one, for a return that lands on what is already on screen.
///
/// A return can reach the very answer the person already has, and handing it back word for word
/// is not a second answer (STYLE.md). The lead-in says the answer has not changed and keeps the
/// thing named, and `bot/memory/again.py` already carries both wordings - the one that says the
/// answer covers the thing, and the one that says the entry has nothing separate for it.
pub fn as_the_same_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_short = a[2].clone();
    let mut v_thing = V::Undef;
    let mut v_ask = V::Undef;
    let mut v_named = V::Undef;
    let _ = rt::import_from(crate::memory::ID, "again")?;
    v_thing = { let o29 = self::the_thing_named(&[v_text.clone()])?; if rt::truthy(&o29) { o29 } else { rt::k(K + 17 /* that */).clone() } };
    v_ask = rt::index(&{ let o30 = self::_the_parts(&[v_text.clone()])?; if rt::truthy(&o30) { o30 } else { rt::k(K + 18).clone() } }, &V::Int(1))?;
    if (rt::truthy(&v_ask) && rt::truthy(&rt::method(&rt::g(n::G_QUANTITY_ASK), "match", &[v_ask.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_NUMBER), "search", &[rt::str(&{ let o31 = v_short.clone(); if rt::truthy(&o31) { o31 } else { rt::k(K + 2 /*  */).clone() } })], &[])?)) {
        v_short = { let o32 = self::_the_sentence_with_the_amount(&[v_reply.clone()])?; if rt::truthy(&o32) { o32 } else { v_short.clone() } };
    }
    v_short = crate::memory::again::_short(&[{ let o35 = v_short.clone(); if rt::truthy(&o35) { o35 } else { { let o34 = crate::memory::again::unframed(&[v_reply.clone()])?; if rt::truthy(&o34) { o34 } else { rt::str(&{ let o33 = v_reply.clone(); if rt::truthy(&o33) { o33 } else { rt::k(K + 2 /*  */).clone() } }) } } } }, V::None])?;
    v_named = crate::memory::again::the_name_the_answer_says(&[v_short.clone(), v_thing.clone(), v_reply.clone()])?;
    if (!rt::truthy(&v_named) || rt::contains(&rt::lower(&v_short)?, &rt::lower(&v_named)?)?) {
        return Ok(rt::method(&rt::index(&rt::g(crate::memory::again::n::G_AGAIN), &V::Int(0))?, "format", &[], &[("reply", v_short.clone())])?);
    }
    return Ok(rt::method(&rt::index(&rt::g(crate::memory::again::n::G_DETAIL_AGAIN), &V::Int(1))?, "format", &[], &[("detail", v_named.clone()), ("reply", v_short.clone())])?);
}
static SIG_as_the_same_answer: rt::Sig = rt::Sig { name: "as_the_same_answer", params: &["reply", "text", "short"], positional: 3, vararg: false, kwarg: false };

/// True when the line only takes the chat back to a thing and asks nothing about it.
///
/// "back to lisbon" on its own names the thing and stops. There is no ask for the thing to be
/// written into, so nothing of the answer is being asked about either: read for a detail, the
/// line found the word "back" and said "Nothing separate for back - it is the same advice: In
/// Lisbon: ..." to a person who had only said which thing they meant, and "about the boiler"
/// was read for the word "about". A return with no ask names no part of an answer.
pub fn a_bare_return(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_match = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_named = V::Undef;
    v_match = rt::method(&rt::g(n::G_OPENERS), "match", &[rt::method(&rt::g(n::G_STORE_FRAME), "sub", &[rt::k(K + 2 /*  */).clone(), rt::str(&{ let o36 = v_text.clone(); if rt::truthy(&o36) { o36 } else { rt::k(K + 2 /*  */).clone() } })], &[])?], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::Bool(false));
    }
    v_rest = rt::strip(&rt::method(&v_match, "group", &[rt::k(K + 5 /* rest */).clone()], &[])?)?;
    if (!rt::truthy(&v_rest) || rt::contains(&v_rest, rt::k(K + 6 /* , */))?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 19).clone(), v_rest.clone(), V::Int(2)], &[])?) {
        return Ok(V::Bool(false));
    }
    v_named = V::list({ let mut l37: Vec<V> = Vec::new();
    for x38 in rt::iter(&crate::memory::topics::words(&[v_rest.clone()])?)? {
    let v_word = x38;
    if !!rt::contains(&rt::g(n::G_POINTER), &v_word)? { continue; }
    l37.push(v_word.clone());
    }
l37 });
    if (!rt::truthy(&v_named) || rt::le(&rt::b(B::set, &[v_named.clone()], &[])?, &rt::g(n::G_NOTHING_NAMED))?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::is_none(&v_memory) || rt::truthy(&self::_the_chat_has(&[rt::b(B::set, &[v_named.clone()], &[])?, v_memory.clone()])?))));
}
static SIG_a_bare_return: rt::Sig = rt::Sig { name: "a_bare_return", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_topics, rt::import_from(crate::memory::ID, "topics")?);
    rt::gset(n::G_OPENERS, rt::pattern(rt::k(K + 20), &V::Int(2))?);
    rt::gset(n::G_STORE_FRAME, rt::pattern(rt::k(K + 21), &V::Int(2))?);
    rt::gset(n::G_POINTER, rt::b(B::frozenset, &[rt::split(rt::k(K + 22))?], &[])?);
    rt::gset(n::G_ASK_OPENS, rt::pattern(rt::k(K + 23), &V::Int(2))?);
    rt::gset(n::G_NOTHING_NAMED, rt::b(B::frozenset, &[rt::split(rt::k(K + 24))?], &[])?);
    rt::gset(n::G__the_chat_has, rt::def(&SIG__the_chat_has, vec![], self::_the_chat_has));
    rt::gset(n::G__the_parts, rt::def(&SIG__the_parts, vec![], self::_the_parts));
    rt::gset(n::G__the_lines, rt::def(&SIG__the_lines, vec![], self::_the_lines));
    rt::gset(n::G__the_domain_of_the_chat, rt::def(&SIG__the_domain_of_the_chat, vec![], self::_the_domain_of_the_chat));
    rt::gset(n::G_a_return_to_the_topic, rt::def(&SIG_a_return_to_the_topic, vec![], self::a_return_to_the_topic));
    rt::gset(n::G_the_thing_named, rt::def(&SIG_the_thing_named, vec![], self::the_thing_named));
    rt::gset(n::G_QUANTITY_ASK, rt::pattern(rt::k(K + 25), &V::Int(2))?);
    rt::gset(n::G_A_NUMBER, rt::pattern(rt::k(K + 26), &V::Int(2))?);
    rt::gset(n::G__the_sentence_with_the_amount, rt::def(&SIG__the_sentence_with_the_amount, vec![], self::_the_sentence_with_the_amount));
    rt::gset(n::G_as_the_same_answer, rt::def(&SIG_as_the_same_answer, vec![V::Undef, V::Undef, V::None], self::as_the_same_answer));
    rt::gset(n::G_a_bare_return, rt::def(&SIG_a_bare_return, vec![V::Undef, V::None], self::a_bare_return));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
