//! Generated from `bot/modules/attribute_said_again.py` by tools/py2rs.py.
//!
//! A fact about themselves they gave, asked for again by name, and answered from their own line.
//!
//!     im looking for a new winter coat
//!     im a size 12
//!     my budget is about 100 pounds
//!     ...
//!     what size am i again    -> "I don't know enough to answer that honestly. A search ..."
//!     and whats my budget     -> "Your budget is 100 pounds."
//!
//! The store has the size the whole time - on the same chat `do you know my size` answers
//! "You said you're a size 12." - so this is one ask shape reaching nobody, not a fact that was
//! never kept. The ask is about the person, and the attribute words ("size", "weight", "colour")
//! are not words in the line that gives them ("im a size 12", "90 kilos"), so no entry about the
//! world can look it up and no reader of what was said was asked.
//!
//! The reading here is narrow on purpose, and every part of it is needed:
//!
//! * the ask has to be about them - `what <attribute> am i`, `whats my <attribute>` - so
//!   "what size are the boxes" and "what time am i leaving" are untouched;
//! * the attribute has to be one of the short list below, so a line about anything else passes;
//! * **and the attribute has to be in one of their own lines.** That is what makes it a recall
//!   rather than a question about the world: `what size am i` with nothing said before it is
//!   still the size-conversion card, and `what size am i again` after "my knee hurts" finds
//!   nothing and the turn stays where it was.
//!
//! The wording is the store's own restating (`memory_store._told_phrase`), so the fact comes back
//! in the shape a friend would say it - "You told me you're a size 12." - and never as a quotation
//! of the line.
//!
//! The same shape of ask, with the slot named instead of the fact, is answered here too:
//!
//!     we are going to edinburgh for a long weekend in october
//!     we want to be near the royal mile
//!     ...
//!     did i say when we were going        -> "I don't know enough to answer that honestly."
//!     did i say where we wanted to stay   -> "That's beyond what I know well, sorry."
//!
//! The month is in their first line and the area in their second, and the store answers
//! "what did i say about october" from the same lines. What is missing is the ask that names the
//! slot: `did i say when ...`, `when did i say ...`, and the same with "where". The slot word says
//! what kind of value is wanted, and the rest of the ask names the thing it belongs to - so the
//! line has to hold both a time (for when) or a place (for where) **and** share a word with the
//! subject of the ask. Nothing else is read: "did i say when the boiler was serviced" with no time
//! said anywhere passes, and so does every line that is not one of these asks.
//!
//! The same shape again, with a size instead of a time or a place:
//!
//!     we're redecorating the kitchen next month
//!     its small, about 3 by 2 metres
//!     ...
//!     and how big is the kitchen     -> "Clear the surfaces, then work clockwise ..." (a cleaning card)
//!
//! The size is in their second line, said about the kitchen it does not name, and the ask for it
//! reached a card about cleaning. A measure is read here only with a unit (metres, cm, feet, litres)
//! so a count ("two cats") and a price ("20 pounds") are not sizes, and the line has to be about the
//! thing the ask names - or be a line about it alone ("its small, about 3 by 2 metres") directly
//! after the line that does name it.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 433;
const K: u32 = 67095;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 33475;
    pub const G_repeat: u32 = 33476;
    pub const G_PRIORITY: u32 = 33477;
    pub const G_THEIRS: u32 = 33478;
    pub const G_QUESTION_WORDS: u32 = 33479;
    pub const G_ASK: u32 = 33480;
    pub const G_OF_MINE: u32 = 33481;
    pub const G_FILLER: u32 = 33482;
    pub const G_A_FIGURE: u32 = 33483;
    pub const G_NOT_A_COST: u32 = 33484;
    pub const G_PAY_ASK: u32 = 33485;
    pub const G_COST_ASK: u32 = 33486;
    pub const G_WHATS_MY: u32 = 33487;
    pub const G__their_attribute: u32 = 33488;
    pub const G__stem: u32 = 33489;
    pub const G__names: u32 = 33490;
    pub const G__the_phrase_of_theirs: u32 = 33491;
    pub const G__a_cost_line: u32 = 33492;
    pub const G__the_newest_cost: u32 = 33493;
    pub const G__the_cost_just_before: u32 = 33494;
    pub const G__phrase: u32 = 33495;
    pub const G_CONTRACTIONS: u32 = 33496;
    pub const G__the_value: u32 = 33497;
    pub const G_WHEN_ASK: u32 = 33498;
    pub const G_WHERE_ASK: u32 = 33499;
    pub const G_MONTHS: u32 = 33500;
    pub const G_WEEKDAYS: u32 = 33501;
    pub const G_TIME_WORDS: u32 = 33502;
    pub const G_TIME_SPAN: u32 = 33503;
    pub const G_PLACE: u32 = 33504;
    pub const G_SIZE_ASK: u32 = 33505;
    pub const G_SIZE_ADVICE: u32 = 33506;
    pub const G_A_SIZE: u32 = 33507;
    pub const G_SALARY_WORDS: u32 = 33508;
    pub const G_MONEY_WORDS: u32 = 33509;
    pub const G_MONEY_QUALIFIER: u32 = 33510;
    pub const G_MONEY_ASK: u32 = 33511;
    pub const G_A_PER_YEAR: u32 = 33512;
    pub const G_A_MONEY: u32 = 33513;
    pub const G_SLOT_STOP: u32 = 33514;
    pub const G_AGE_ASK: u32 = 33515;
    pub const G_OFTEN_ASK: u32 = 33516;
    pub const G_AN_AGE_CLAUSE: u32 = 33517;
    pub const G_SOMEBODY: u32 = 33518;
    pub const G_A_COUNT_OF_PEOPLE: u32 = 33519;
    pub const G_A_HABIT_SAID: u32 = 33520;
    pub const G__the_slot_ask: u32 = 33521;
    pub const G__the_subject: u32 = 33522;
    pub const G__a_time: u32 = 33523;
    pub const G__a_place: u32 = 33524;
    pub const G__a_size: u32 = 33525;
    pub const G_PRONOUN_LINE: u32 = 33526;
    pub const G__the_size_recall: u32 = 33527;
    pub const G__the_money_recall: u32 = 33528;
    pub const G_SAID_ASK: u32 = 33529;
    pub const G_SIZE_VALUE: u32 = 33530;
    pub const G_LENGTH_VALUE: u32 = 33531;
    pub const G_WEIGHT_VALUE: u32 = 33532;
    pub const G_AGE_VALUE: u32 = 33533;
    pub const G_COLOUR_VALUE: u32 = 33534;
    pub const G_VALUE_KINDS: u32 = 33535;
    pub const G_HOW_KINDS: u32 = 33536;
    pub const G__the_value_kind: u32 = 33537;
    pub const G_THEIR_QUESTION: u32 = 33538;
    pub const G__the_line_that_says_it: u32 = 33539;
    pub const G__the_values_the_kind_takes: u32 = 33540;
    pub const G__the_value_said: u32 = 33541;
    pub const G__the_slot_recall: u32 = 33542;
    pub const G_OFF_WITH_ASK: u32 = 33543;
    pub const G_OFF_WITH_SAID: u32 = 33544;
    pub const G__the_age_they_gave: u32 = 33545;
    pub const G__the_off_with_they_gave: u32 = 33546;
    pub const G__the_habit_they_gave: u32 = 33547;
    pub const G__the_slot_reply: u32 = 33548;
    pub const G__the_last_reply: u32 = 33549;
    pub const G__spoken: u32 = 33550;
    pub const G_PAY_ASK_WORDS: u32 = 33551;
    pub const G__the_ask_names_something_new: u32 = 33552;
    pub const G__the_recall: u32 = 33553;
    pub const G_takes_as_it_comes: u32 = 33554;
    pub const G_TAKES_AS_IT_COMES: u32 = 33555;
    pub const G_respond: u32 = 33556;
}


/// The attribute they are asking after, or "" when the line is not that ask.
pub fn _their_attribute(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_low = a[0].clone();
    let mut v_pattern = V::Undef;
    let mut v_match = V::Undef;
    'l2: for x1 in rt::iter(&V::tuple(vec![rt::g(n::G_ASK), rt::g(n::G_OF_MINE)]))? {
        v_pattern = x1;
        v_match = rt::method(&v_pattern, "search", &[v_low.clone()], &[])?;
        if rt::truthy(&v_match) {
            return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 1 /* attr */).clone()], &[])?)?)?], &[])?);
        }
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG__their_attribute: rt::Sig = rt::Sig { name: "_their_attribute", params: &["low"], positional: 1, vararg: false, kwarg: false };

/// The word with a plural or a participle taken off, so "colour" and "colouring" match.
pub fn _stem(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_suffix = V::Undef;
    v_word = rt::method(&rt::lower(&rt::str(&{ let o3 = v_word.clone(); if rt::truthy(&o3) { o3 } else { rt::k(K + 2 /*  */).clone() } }))?, "strip", &[rt::k(K + 3 /* ' */).clone()], &[])?;
    'l5: for x4 in rt::iter(rt::k(K + 4))? {
        v_suffix = x4;
        if (rt::gt(&V::int(rt::len(&v_word)?), &rt::add(&V::int(rt::len(&v_suffix)?), &V::Int(3))?)? && rt::truthy(&rt::method(&v_word, "endswith", &[v_suffix.clone()], &[])?)) {
            return Ok(rt::slice(&v_word, &V::None, &rt::neg(&V::int(rt::len(&v_suffix)?))?, &V::None)?);
        }
    }
    return Ok(v_word.clone());
}
static SIG__stem: rt::Sig = rt::Sig { name: "_stem", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// True when every word of the attribute is one of these tokens, in any of its forms.
pub fn _names(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_tokens = a[0].clone();
    let mut v_attribute = a[1].clone();
    let mut v_stems = V::Undef;
    v_stems = V::set({ let mut t6 = rt::Set::default();
    for x7 in rt::iter(&v_tokens)? {
    let v_token = x7;
    let y6 = self::_stem(&[v_token.clone()])?;
    rt::set_put(&mut t6, y6)?;
    }
t6 });
    return Ok(V::Bool({ let mut r8 = true;
    'g8: for x9 in rt::iter(&rt::split(&v_attribute)?)? {
    let v_word = x9;
    if !rt::contains(&v_stems, &self::_stem(&[v_word.clone()])?)? { r8 = false; break 'g8; }
    }
r8 }));
}
static SIG__names: rt::Sig = rt::Sig { name: "_names", params: &["tokens", "attribute"], positional: 2, vararg: false, kwarg: false };

/// The newest thing they said about this attribute, said back, or "".
///
/// Their own asks are skipped: "what size am i" a turn earlier has the word in it and states
/// nothing, and reading it back would answer the question with the question. The first line
/// that states a fact with the attribute in it is the one answered from.
///
/// `needs_a_figure` is for the ask that wants a number: the line only answers it when it holds
/// one, so a line about the thing and nothing else passes.
pub fn _the_phrase_of_theirs(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_attribute = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_needs_a_figure = a[2].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    let mut v_phrase = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&{ let o11 = v_memory.clone(); if rt::truthy(&o11) { o11 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* turns */))? } else { V::None };
    if !rt::truthy(&v_turns) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    'l13: for x12 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_turn = x12;
        v_line = { let o14 = rt::get(&{ let o16 = v_turn.clone(); if rt::truthy(&o16) { o16 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* user */))?; if rt::truthy(&o14) { o14 } else { rt::k(K + 2 /*  */).clone() } };
        if !rt::truthy(&v_line) {
            continue 'l13;
        }
        if !rt::truthy(&self::_names(&[rt::b(B::re_findall, &[rt::k(K + 7 /* [a-z']+ */).clone(), rt::lower(&v_line)?], &[])?, v_attribute.clone()])?) {
            continue 'l13;
        }
        if (rt::truthy(&v_needs_a_figure) && !(rt::truthy(&rt::method(&rt::g(n::G_A_FIGURE), "search", &[v_line.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_NOT_A_COST), "search", &[v_line.clone()], &[])?))) {
            continue 'l13;
        }
        v_phrase = self::_phrase(&[v_line.clone()])?;
        if (!rt::truthy(&v_phrase) || !rt::truthy(&self::_names(&[rt::b(B::re_findall, &[rt::k(K + 7 /* [a-z']+ */).clone(), rt::lower(&v_phrase)?], &[])?, v_attribute.clone()])?)) {
            continue 'l13;
        }
        return Ok(v_phrase.clone());
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG__the_phrase_of_theirs: rt::Sig = rt::Sig { name: "_the_phrase_of_theirs", params: &["attribute", "memory", "needs_a_figure"], positional: 3, vararg: false, kwarg: false };

/// True when this line of theirs names a figure for something they pay.
pub fn _a_cost_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    v_line = rt::str(&{ let o17 = v_line.clone(); if rt::truthy(&o17) { o17 } else { rt::k(K + 2 /*  */).clone() } });
    return Ok(V::Bool((rt::truthy(&v_line) && rt::truthy(&rt::method(&rt::g(n::G_A_FIGURE), "search", &[v_line.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_NOT_A_COST), "search", &[v_line.clone()], &[])?))));
}
static SIG__a_cost_line: rt::Sig = rt::Sig { name: "_a_cost_line", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The newest thing they said with a figure in it, said back, or "".
pub fn _the_newest_cost(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&{ let o19 = v_memory.clone(); if rt::truthy(&o19) { o19 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* turns */))? } else { V::None };
    if !rt::truthy(&v_turns) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    'l21: for x20 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_turn = x20;
        v_line = { let o22 = rt::get(&{ let o24 = v_turn.clone(); if rt::truthy(&o24) { o24 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* user */))?; if rt::truthy(&o22) { o22 } else { rt::k(K + 2 /*  */).clone() } };
        if rt::truthy(&self::_a_cost_line(&[v_line.clone()])?) {
            return Ok(self::_phrase(&[v_line.clone()])?);
        }
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG__the_newest_cost: rt::Sig = rt::Sig { name: "_the_newest_cost", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The figure said on the line before this one, said back, or "".
///
/// For "how much is it", which names nothing of its own: only the line immediately before it can
/// be the it, and with no figure there the ask is a price question about the world.
pub fn _the_cost_just_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_line = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&{ let o26 = v_memory.clone(); if rt::truthy(&o26) { o26 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* turns */))? } else { V::None };
    if !rt::truthy(&v_turns) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    v_line = { let o27 = rt::get(&{ let o29 = rt::index(&v_turns, &V::Int(-1))?; if rt::truthy(&o29) { o29 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* user */))?; if rt::truthy(&o27) { o27 } else { rt::k(K + 2 /*  */).clone() } };
    return Ok(if rt::truthy(&self::_a_cost_line(&[v_line.clone()])?) { self::_phrase(&[v_line.clone()])? } else { rt::k(K + 2 /*  */).clone() });
}
static SIG__the_cost_just_before: rt::Sig = rt::Sig { name: "_the_cost_just_before", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The line as a fact about them, in the store's own words.
pub fn _phrase(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let _ = rt::import_from(crate::modules::ID, "memory_store")?;
    let r30: Result<(), rt::Exc> = 't30: {
        return Ok(rt::tr!('t30, crate::memory::store_replies::_told_phrase(&[v_line.clone()])));
        Ok(())
    };
    if let Err(e30) = r30 {
        {
            return Ok(rt::k(K + 2 /*  */).clone());
        }
    }
    unreachable!();
}
static SIG__phrase: rt::Sig = rt::Sig { name: "_phrase", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The fact without the frame: "your budget is about 100 pounds" -> "about 100 pounds".
pub fn _the_value(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    let mut v_pattern = V::Undef;
    let mut v_match = V::Undef;
    'l32: for x31 in rt::iter(rt::k(K + 8))? {
        v_pattern = x31;
        v_match = rt::b(B::re_match, &[v_pattern.clone(), v_phrase.clone()], &[])?;
        if rt::truthy(&v_match) {
            return Ok(rt::method(&rt::strip(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?, "rstrip", &[rt::k(K + 9 /* . */).clone()], &[])?);
        }
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG__the_value: rt::Sig = rt::Sig { name: "_the_value", params: &["phrase"], positional: 1, vararg: false, kwarg: false };

/// ("when", "where" or "size", the subject words of the ask) or ("", set()) for a line
/// that asks after no slot at all.
pub fn _the_slot_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_low = a[0].clone();
    let mut v_slot = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_match = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_what = V::Undef;
    'l34: for x33 in rt::iter(&V::tuple(vec![V::tuple(vec![rt::k(K + 10 /* when */).clone(), rt::g(n::G_WHEN_ASK)]), V::tuple(vec![rt::k(K + 11 /* where */).clone(), rt::g(n::G_WHERE_ASK)])]))? {
        let w35 = x33;
        let u35 = rt::unpack(&w35, 2)?;
        v_slot = u35[0].clone();
        v_pattern = u35[1].clone();
        v_match = rt::method(&v_pattern, "search", &[v_low.clone()], &[])?;
        if rt::truthy(&v_match) {
            v_rest = 'n36: {             for x37 in rt::iter(&rt::method(&v_match, "groups", &[], &[])?)? {
            let v_group = x37;
            if !rt::truthy(&v_group) { continue; }
            break 'n36 v_group.clone();
            }
rt::k(K + 2 /*  */).clone() };
            return Ok(V::tuple(vec![v_slot.clone(), self::_the_subject(&[v_rest.clone()])?]));
        }
    }
    'l39: for x38 in rt::iter(&V::tuple(vec![V::tuple(vec![rt::k(K + 12 /* age */).clone(), rt::g(n::G_AGE_ASK)]), V::tuple(vec![rt::k(K + 13 /* often */).clone(), rt::g(n::G_OFTEN_ASK)]), V::tuple(vec![rt::k(K + 14 /* off_with */).clone(), rt::g(n::G_OFF_WITH_ASK)])]))? {
        let w40 = x38;
        let u40 = rt::unpack(&w40, 2)?;
        v_slot = u40[0].clone();
        v_pattern = u40[1].clone();
        if rt::truthy(&rt::method(&v_pattern, "search", &[v_low.clone()], &[])?) {
            return Ok(V::tuple(vec![v_slot.clone(), rt::b(B::set, &[], &[])?]));
        }
    }
    if rt::truthy(&self::_their_attribute(&[v_low.clone()])?) {
        return Ok(V::tuple(vec![rt::k(K + 2 /*  */).clone(), rt::b(B::set, &[], &[])?]));
    }
    v_match = rt::method(&rt::g(n::G_SIZE_ASK), "search", &[v_low.clone()], &[])?;
    if (rt::truthy(&v_match) && !rt::truthy(&rt::method(&rt::g(n::G_SIZE_ADVICE), "search", &[v_low.clone()], &[])?)) {
        return Ok(V::tuple(vec![rt::k(K + 15 /* size */).clone(), self::_the_subject(&[rt::method(&v_match, "group", &[rt::k(K + 16 /* rest */).clone()], &[])?])?]));
    }
    v_match = rt::method(&rt::g(n::G_MONEY_ASK), "search", &[v_low.clone()], &[])?;
    if rt::truthy(&v_match) {
        v_what = rt::lower(&'n41: {         for x42 in rt::iter(&rt::method(&v_match, "groups", &[], &[])?)? {
        let v_group = x42;
        if !rt::truthy(&v_group) { continue; }
        break 'n41 v_group.clone();
        }
rt::k(K + 2 /*  */).clone() })?;
        return Ok(V::tuple(vec![rt::add(rt::k(K + 17 /* money: */), &v_what)?, rt::b(B::set, &[], &[])?]));
    }
    return Ok(V::tuple(vec![rt::k(K + 2 /*  */).clone(), rt::b(B::set, &[], &[])?]));
}
static SIG__the_slot_ask: rt::Sig = rt::Sig { name: "_the_slot_ask", params: &["low"], positional: 1, vararg: false, kwarg: false };

/// The words the ask names the thing by: "when we were going" -> {"go"}.
pub fn _the_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_rest = a[0].clone();
    return Ok(V::set({ let mut t43 = rt::Set::default();
    for x44 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 7 /* [a-z']+ */).clone(), rt::lower(&v_rest)?], &[])?)? {
    let v_word = x44;
    if !!rt::contains(&rt::g(n::G_SLOT_STOP), &v_word)? { continue; }
    let y43 = self::_stem(&[v_word.clone()])?;
    rt::set_put(&mut t43, y43)?;
    }
t43 }));
}
static SIG__the_subject: rt::Sig = rt::Sig { name: "_the_subject", params: &["rest"], positional: 1, vararg: false, kwarg: false };

/// The time said in this line, as they said it, or "".
///
/// The month or the day comes first: "a long weekend in october" is about october, and the
/// "weekend" in it says less. A span ("next week", "at 7") is read before a loose word
/// ("weekend", "morning"), because a span is what the person meant when they gave both.
pub fn _a_time(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_named = V::Undef;
    let mut v_span = V::Undef;
    let mut v_word = V::Undef;
    v_low = rt::lower(&v_line)?;
    v_named = V::list({ let mut l45: Vec<V> = Vec::new();
    for x46 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 18 /* [a-z'\\u2019]+ */).clone(), v_low.clone()], &[])?)? {
    let v_word = x46;
    if !rt::contains(&rt::add(&rt::g(n::G_MONTHS), &rt::g(n::G_WEEKDAYS))?, &v_word)? { continue; }
    l45.push(v_word.clone());
    }
l45 });
    if rt::truthy(&v_named) {
        return Ok(rt::method(&rt::index(&v_named, &V::Int(0))?, "capitalize", &[], &[])?);
    }
    v_span = rt::method(&rt::g(n::G_TIME_SPAN), "search", &[v_low.clone()], &[])?;
    if rt::truthy(&v_span) {
        return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::method(&v_span, "group", &[V::Int(0)], &[])?)?], &[])?);
    }
    'l48: for x47 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 18 /* [a-z'\\u2019]+ */).clone(), v_low.clone()], &[])?)? {
        v_word = x47;
        if rt::contains(&rt::g(n::G_TIME_WORDS), &v_word)? {
            return Ok(v_word.clone());
        }
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG__a_time: rt::Sig = rt::Sig { name: "_a_time", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The place said in this line with its preposition - "near the royal mile" - or "".
pub fn _a_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_place = V::Undef;
    v_match = rt::method(&rt::g(n::G_PLACE), "search", &[v_line.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    v_place = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::method(&v_match, "group", &[rt::k(K + 19 /* place */).clone()], &[])?)?], &[])?;
    if (!rt::truthy(&v_place) || rt::le(&V::set({ let mut t49 = rt::Set::default();
    for x50 in rt::iter(&rt::split(&v_place)?)? {
    let v_word = x50;
    let y49 = self::_stem(&[v_word.clone()])?;
    rt::set_put(&mut t49, y49)?;
    }
t49 }), &rt::g(n::G_SLOT_STOP))?) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::method(&v_match, "group", &[V::Int(0)], &[])?)?], &[])?);
}
static SIG__a_place: rt::Sig = rt::Sig { name: "_a_place", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The size said in this line, as they said it, or "".
///
/// The noun the ask names is carried with the measure when the line puts it there: "a chocolate
/// sponge in a 20cm tin" is "20cm tin", which is what a person would say back.
pub fn _a_size(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_subject = a[1].clone();
    let mut v_match = V::Undef;
    let mut v_measure = V::Undef;
    let mut v_after = V::Undef;
    'l52: for x51 in rt::iter(&rt::method(&rt::g(n::G_A_SIZE), "finditer", &[v_line.clone()], &[])?)? {
        v_match = x51;
        v_measure = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::method(&v_match, "group", &[rt::k(K + 20 /* measure */).clone()], &[])?)?], &[])?;
        v_after = rt::lower(&rt::strip(&{ let o53 = rt::method(&v_match, "group", &[rt::k(K + 21 /* after */).clone()], &[])?; if rt::truthy(&o53) { o53 } else { rt::k(K + 2 /*  */).clone() } })?)?;
        if (rt::truthy(&v_after) && rt::truthy(&v_subject) && rt::contains(&v_subject, &self::_stem(&[v_after.clone()])?)?) {
            return Ok(rt::add(&rt::add(&v_measure, rt::k(K + 0 /*   */))?, &v_after)?);
        }
        return Ok(v_measure.clone());
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG__a_size: rt::Sig = rt::Sig { name: "_a_size", params: &["line", "subject"], positional: 2, vararg: false, kwarg: false };

/// The size of the thing the ask names, from their own lines, or "".
pub fn _the_size_recall(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_subject = a[0].clone();
    let mut v_lines = a[1].clone();
    let mut v_index = V::Undef;
    let mut v_line = V::Undef;
    let mut v_value = V::Undef;
    let mut v_said = V::Undef;
    let mut v_older = V::Undef;
    'l55: for x54 in rt::iter(&rt::b(B::range, &[rt::sub(&V::int(rt::len(&v_lines)?), &V::Int(1))?, V::Int(-1), V::Int(-1)], &[])?)? {
        v_index = x54;
        v_line = rt::index(&v_lines, &v_index)?;
        v_value = self::_a_size(&[v_line.clone(), v_subject.clone()])?;
        if !rt::truthy(&v_value) {
            continue 'l55;
        }
        v_said = V::set({ let mut t56 = rt::Set::default();
        for x57 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 7 /* [a-z']+ */).clone(), rt::lower(&v_line)?], &[])?)? {
        let v_word = x57;
        let y56 = self::_stem(&[v_word.clone()])?;
        rt::set_put(&mut t56, y56)?;
        }
t56 });
        if rt::truthy(&v_subject) {
            if rt::meets(&v_said, &v_subject)? {
                return Ok(v_value.clone());
            }
            v_older = if rt::truthy(&v_index) { rt::index(&v_lines, &rt::sub(&v_index, &V::Int(1))?)? } else { rt::k(K + 2 /*  */).clone() };
            if (rt::truthy(&rt::method(&rt::g(n::G_PRONOUN_LINE), "match", &[v_line.clone()], &[])?) && rt::meets(&v_subject, &V::set({ let mut t58 = rt::Set::default();
            for x59 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 7 /* [a-z']+ */).clone(), rt::lower(&v_older)?], &[])?)? {
            let v_word = x59;
            let y58 = self::_stem(&[v_word.clone()])?;
            rt::set_put(&mut t58, y58)?;
            }
t58 }))?) {
                return Ok(v_value.clone());
            }
            continue 'l55;
        }
        if rt::le(&rt::sub(&V::int(rt::len(&v_lines)?), &v_index)?, &V::Int(2))? {
            return Ok(v_value.clone());
        }
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG__the_size_recall: rt::Sig = rt::Sig { name: "_the_size_recall", params: &["subject", "lines"], positional: 2, vararg: false, kwarg: false };

/// The figure they gave for this money word, as they said it, or "".
pub fn _the_money_recall(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_what = a[0].clone();
    let mut v_lines = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_low = V::Undef;
    let mut v_said = V::Undef;
    let mut v_match = V::Undef;
    'l61: for x60 in rt::iter(&rt::b(B::reversed, &[v_lines.clone()], &[])?)? {
        v_line = x60;
        v_low = rt::lower(&v_line)?;
        v_said = V::set({ let mut t62 = rt::Set::default();
        for x63 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 7 /* [a-z']+ */).clone(), v_low.clone()], &[])?)? {
        let v_word = x63;
        let y62 = self::_stem(&[v_word.clone()])?;
        rt::set_put(&mut t62, y62)?;
        }
t62 });
        if rt::contains(&rt::g(n::G_SALARY_WORDS), &v_what)? {
            v_match = rt::method(&rt::g(n::G_A_PER_YEAR), "search", &[v_line.clone()], &[])?;
            if rt::truthy(&v_match) {
                return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::method(&v_match, "group", &[V::Int(0)], &[])?)?], &[])?);
            }
            continue 'l61;
        }
        if !rt::contains(&v_said, &self::_stem(&[v_what.clone()])?)? {
            continue 'l61;
        }
        v_match = rt::method(&rt::g(n::G_A_MONEY), "search", &[v_line.clone()], &[])?;
        if rt::truthy(&v_match) {
            return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::method(&v_match, "group", &[V::Int(0)], &[])?)?], &[])?);
        }
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG__the_money_recall: rt::Sig = rt::Sig { name: "_the_money_recall", params: &["what", "lines"], positional: 2, vararg: false, kwarg: false };

/// The pattern a line has to hold to answer this ask, or None.
pub fn _the_value_kind(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_attribute = a[0].clone();
    let mut v_how = a[1].clone();
    v_attribute = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o64 = v_attribute.clone(); if rt::truthy(&o64) { o64 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?;
    if rt::truthy(&v_attribute) {
        if rt::contains(&rt::g(n::G_VALUE_KINDS), &v_attribute)? {
            return Ok(rt::index(&rt::g(n::G_VALUE_KINDS), &v_attribute)?);
        }
        if rt::contains(rt::k(K + 22), &v_attribute)? {
            return Ok(rt::g(n::G__a_time));
        }
        if (rt::contains(&rt::g(n::G_MONEY_WORDS), &v_attribute)? || rt::contains(rt::k(K + 23), &v_attribute)?) {
            return Ok({ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["line"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
            let _depth = rt::enter()?;
            let mut v_line = a[0].clone();
            Ok(rt::method(&rt::g(n::G_A_MONEY), "search", &[v_line.clone()], &[])?)
}) });
        }
        return Ok(V::None);
    }
    return Ok(rt::get(&rt::g(n::G_HOW_KINDS), &rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o65 = v_how.clone(); if rt::truthy(&o65) { o65 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?)?);
}
static SIG__the_value_kind: rt::Sig = rt::Sig { name: "_the_value_kind", params: &["attribute", "how"], positional: 2, vararg: false, kwarg: false };

/// Their own line that holds the value asked for, or "".
///
/// Read newest first, and only the lines of theirs that are not themselves asks: reading back
/// "what size did i say" a turn later would answer the ask with an ask.
pub fn _the_line_that_says_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_low = V::Undef;
    let mut v_match = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    v_low = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o66 = v_text.clone(); if rt::truthy(&o66) { o66 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?;
    v_match = rt::method(&rt::g(n::G_SAID_ASK), "match", &[v_low.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    v_kind = self::_the_value_kind(&[rt::method(&v_match, "group", &[rt::k(K + 1 /* attr */).clone()], &[])?, rt::method(&v_match, "group", &[rt::k(K + 24 /* how */).clone()], &[])?])?;
    if rt::is_none(&v_kind) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&{ let o68 = v_memory.clone(); if rt::truthy(&o68) { o68 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* turns */))? } else { V::None };
    if !rt::truthy(&v_turns) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    'l70: for x69 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_turn = x69;
        v_line = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o71 = rt::get(&{ let o73 = v_turn.clone(); if rt::truthy(&o73) { o73 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* user */))?; if rt::truthy(&o71) { o71 } else { rt::k(K + 2 /*  */).clone() } }))?], &[])?;
        if (!rt::truthy(&v_line) || !rt::truthy(&if rt::truthy(&rt::b(B::callable, &[v_kind.clone()], &[])?) { rt::call(&v_kind.clone(), &[v_line.clone()], &[])? } else { rt::method(&v_kind, "search", &[v_line.clone()], &[])? })) {
            continue 'l70;
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_THEIR_QUESTION), "match", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_SAID_ASK), "match", &[rt::lower(&v_line)?], &[])?)) {
            continue 'l70;
        }
        if rt::truthy(&self::_their_attribute(&[rt::lower(&v_line)?])?) {
            continue 'l70;
        }
        return Ok(v_line.clone());
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG__the_line_that_says_it: rt::Sig = rt::Sig { name: "_the_line_that_says_it", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Every value of the kind the ask names that their line holds, as they said it.
///
/// One value is the answer on its own - "i ordered a coat in a medium" answers "what size did i
/// say" with "medium", which is what the store's own reader says - and more than one leaves the
/// ask ambiguous ("long and curly, past my shoulders"), so the line itself is the safest answer.
pub fn _the_values_the_kind_takes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_low = V::Undef;
    let mut v_match = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_value = V::Undef;
    let mut v_found = V::Undef;
    let mut v_seen = V::Undef;
    let mut v_hit = V::Undef;
    let mut v_key = V::Undef;
    v_low = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o74 = v_text.clone(); if rt::truthy(&o74) { o74 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?;
    v_match = rt::method(&rt::g(n::G_SAID_ASK), "match", &[v_low.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::list(vec![]));
    }
    v_kind = self::_the_value_kind(&[rt::method(&v_match, "group", &[rt::k(K + 1 /* attr */).clone()], &[])?, rt::method(&v_match, "group", &[rt::k(K + 24 /* how */).clone()], &[])?])?;
    if rt::is_none(&v_kind) {
        return Ok(V::list(vec![]));
    }
    if rt::truthy(&rt::b(B::callable, &[v_kind.clone()], &[])?) {
        v_value = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o75 = rt::call(&v_kind.clone(), &[v_line.clone()], &[])?; if rt::truthy(&o75) { o75 } else { rt::k(K + 2 /*  */).clone() } }))?], &[])?;
        return Ok(if rt::truthy(&v_value) { V::list(vec![v_value.clone()]) } else { V::list(vec![]) });
    }
    let p76_0 = V::list(vec![]);
    let p76_1 = rt::b(B::set, &[], &[])?;
    v_found = p76_0;
    v_seen = p76_1;
    'l79: for x77 in rt::iter(&rt::method(&v_kind, "finditer", &[{ let o78 = v_line.clone(); if rt::truthy(&o78) { o78 } else { rt::k(K + 2 /*  */).clone() } }], &[])?)? {
        v_hit = x77;
        v_value = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::method(&v_hit, "group", &[V::Int(0)], &[])?)?], &[])?;
        v_key = self::_stem(&[v_value.clone()])?;
        if (rt::truthy(&v_value) && !rt::contains(&v_seen, &v_key)?) {
            let _ = rt::method(&v_seen, "add", &[v_key.clone()], &[])?;
            let _ = rt::method(&v_found, "append", &[v_value.clone()], &[])?;
        }
    }
    return Ok(v_found.clone());
}
static SIG__the_values_the_kind_takes: rt::Sig = rt::Sig { name: "_the_values_the_kind_takes", params: &["text", "line"], positional: 2, vararg: false, kwarg: false };

/// The reply for an attribute asked for again with nothing named beside it, or None.
///
/// The store answers the asks it files a fact for - "how old did i say he was" is "Your son is
/// 14." - and a quotation of the line is a worse answer than that, so this reader only speaks
/// when the store has nothing to say, and it says the value in the store's own voice whenever
/// one value is what the ask was for.
pub fn _the_value_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_values = V::Undef;
    let mut v_said = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_last = V::Undef;
    v_line = self::_the_line_that_says_it(&[v_text.clone(), v_memory.clone()])?;
    if !rt::truthy(&v_line) {
        return Ok(V::None);
    }
    let _ = rt::import_from(crate::modules::memory_store::ID, "respond")?;
    if rt::truthy(&crate::modules::memory_store::respond(&[v_text.clone(), v_memory.clone()])?) {
        return Ok(V::None);
    }
    v_values = self::_the_values_the_kind_takes(&[v_text.clone(), v_line.clone()])?;
    v_said = if rt::eq(&V::int(rt::len(&v_values)?), &V::Int(1)) { rt::index(&v_values, &V::Int(0))? } else { v_line.clone() };
    v_reply = if !rt::eq(&V::int(rt::len(&v_values)?), &V::Int(1)) { rt::add(&rt::add(rt::k(K + 25 /* You said: \" */), &v_said)?, rt::k(K + 26 /* \" */))? } else { rt::add(&rt::add(rt::k(K + 27 /* You said  */), &v_said)?, rt::k(K + 9 /* . */))? };
    v_last = self::_the_last_reply(&[v_memory.clone()])?;
    if rt::contains(&rt::lower(&v_last)?, &rt::method(&rt::lower(&v_reply)?, "rstrip", &[rt::k(K + 9 /* . */).clone()], &[])?)? {
        return Ok(rt::add(rt::k(K + 28 /* Still the same:  */), &v_said)?);
    }
    return Ok(v_reply.clone());
}
static SIG__the_value_said: rt::Sig = rt::Sig { name: "_the_value_said", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The reply for a line that asks after a slot of what they said, or None.
pub fn _the_slot_recall(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_low = V::Undef;
    let mut v_slot = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_value = V::Undef;
    let mut v_lines = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    let mut v_said = V::Undef;
    v_low = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o80 = v_text.clone(); if rt::truthy(&o80) { o80 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_low) {
        return Ok(V::None);
    }
    let w81 = self::_the_slot_ask(&[v_low.clone()])?;
    let u81 = rt::unpack(&w81, 2)?;
    v_slot = u81[0].clone();
    v_subject = u81[1].clone();
    if !rt::truthy(&v_slot) {
        return Ok(V::None);
    }
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&{ let o83 = v_memory.clone(); if rt::truthy(&o83) { o83 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* turns */))? } else { V::None };
    if !rt::truthy(&v_turns) {
        return Ok(V::None);
    }
    if rt::contains(rt::k(K + 29), &v_slot)? {
        v_value = rt::k(K + 2 /*  */).clone();
        if rt::eq_str(&v_slot, "age") {
            v_value = self::_the_age_they_gave(&[v_turns.clone(), v_low.clone()])?;
        } else {
            if rt::eq_str(&v_slot, "often") {
                v_value = self::_the_habit_they_gave(&[v_turns.clone()])?;
            } else {
                v_value = self::_the_off_with_they_gave(&[v_turns.clone()])?;
            }
        }
        return Ok(if rt::truthy(&v_value) { self::_the_slot_reply(&[v_value.clone(), v_memory.clone()])? } else { V::None });
    }
    if rt::truthy(&rt::method(&v_slot, "startswith", &[rt::k(K + 17 /* money: */).clone()], &[])?) {
        v_lines = V::list({ let mut l84: Vec<V> = Vec::new();
        for x85 in rt::iter(&v_turns)? {
        let v_turn = x85;
        l84.push(rt::str(&{ let o86 = rt::get(&{ let o88 = v_turn.clone(); if rt::truthy(&o88) { o88 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* user */))?; if rt::truthy(&o86) { o86 } else { rt::k(K + 2 /*  */).clone() } }));
        }
l84 });
        v_value = self::_the_money_recall(&[rt::index(&rt::method(&v_slot, "split", &[rt::k(K + 30 /* : */).clone(), V::Int(1)], &[])?, &V::Int(1))?, v_lines.clone()])?;
        return Ok(if rt::truthy(&v_value) { self::_the_slot_reply(&[v_value.clone(), v_memory.clone()])? } else { V::None });
    }
    if rt::eq_str(&v_slot, "size") {
        v_lines = V::list({ let mut l89: Vec<V> = Vec::new();
        for x90 in rt::iter(&v_turns)? {
        let v_turn = x90;
        l89.push(rt::str(&{ let o91 = rt::get(&{ let o93 = v_turn.clone(); if rt::truthy(&o93) { o93 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* user */))?; if rt::truthy(&o91) { o91 } else { rt::k(K + 2 /*  */).clone() } }));
        }
l89 });
        v_value = self::_the_size_recall(&[v_subject.clone(), v_lines.clone()])?;
        return Ok(if rt::truthy(&v_value) { self::_the_slot_reply(&[v_value.clone(), v_memory.clone()])? } else { V::None });
    }
    'l95: for x94 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_turn = x94;
        v_line = { let o96 = rt::get(&{ let o98 = v_turn.clone(); if rt::truthy(&o98) { o98 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* user */))?; if rt::truthy(&o96) { o96 } else { rt::k(K + 2 /*  */).clone() } };
        if !rt::truthy(&v_line) {
            continue 'l95;
        }
        v_value = if rt::eq_str(&v_slot, "when") { self::_a_time(&[v_line.clone()])? } else { self::_a_place(&[v_line.clone()])? };
        if !rt::truthy(&v_value) {
            continue 'l95;
        }
        v_said = V::set({ let mut t99 = rt::Set::default();
        for x100 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 7 /* [a-z']+ */).clone(), rt::lower(&v_line)?], &[])?)? {
        let v_word = x100;
        let y99 = self::_stem(&[v_word.clone()])?;
        rt::set_put(&mut t99, y99)?;
        }
t99 });
        if (rt::truthy(&v_subject) && !rt::meets(&v_said, &v_subject)?) {
            continue 'l95;
        }
        return Ok(self::_the_slot_reply(&[v_value.clone(), v_memory.clone()])?);
    }
    return Ok(V::None);
}
static SIG__the_slot_recall: rt::Sig = rt::Sig { name: "_the_slot_recall", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The age said as a number of its own, with the owner from the ask, or "".
///
/// The newest line that gives one is the one answered from, and a line that counts people
/// ("theres 6 of us") is not an age: the number has to stand as a clause of its own.
pub fn _the_age_they_gave(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_turns = a[0].clone();
    let mut v_low = a[1].clone();
    let mut v_whose = V::Undef;
    let mut v_named = V::Undef;
    let mut v_said_of = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    let mut v_found = V::Undef;
    let mut v_number = V::Undef;
    let mut v_named_person = V::Undef;
    v_whose = rt::k(K + 31 /* their */).clone();
    v_named = rt::b(B::re_search, &[rt::k(K + 32 /* \\b(his|her|their|my|our|its)\\b[^.?!]{0,12}?\\b(?:age|old)\\b */).clone(), v_low.clone(), V::Int(2)], &[])?;
    if rt::truthy(&v_named) {
        v_whose = rt::lower(&rt::method(&v_named, "group", &[V::Int(1)], &[])?)?;
    } else {
        v_said_of = rt::b(B::re_search, &[rt::k(K + 33 /* \\b(he|she|they)\\b */).clone(), v_low.clone(), V::Int(2)], &[])?;
        if rt::truthy(&v_said_of) {
            v_whose = rt::index(&{ let mut d101 = rt::Dict::default();
rt::dict_put(&mut d101, rt::k(K + 34 /* he */).clone(), rt::k(K + 35 /* his */).clone())?;
rt::dict_put(&mut d101, rt::k(K + 36 /* she */).clone(), rt::k(K + 37 /* her */).clone())?;
rt::dict_put(&mut d101, rt::k(K + 38 /* they */).clone(), rt::k(K + 31 /* their */).clone())?;
V::dict(d101) }, &rt::lower(&rt::method(&v_said_of, "group", &[V::Int(1)], &[])?)?)?;
        }
    }
    if rt::eq_str(&v_whose, "my") {
        v_whose = rt::k(K + 40 /* your */).clone();
    }
    'l103: for x102 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_turn = x102;
        v_line = rt::str(&{ let o104 = rt::get(&{ let o106 = v_turn.clone(); if rt::truthy(&o106) { o106 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* user */))?; if rt::truthy(&o104) { o104 } else { rt::k(K + 2 /*  */).clone() } });
        if (!rt::truthy(&v_line) || rt::truthy(&rt::method(&rt::g(n::G_A_COUNT_OF_PEOPLE), "search", &[v_line.clone()], &[])?) || !rt::truthy(&rt::method(&rt::g(n::G_SOMEBODY), "search", &[v_line.clone()], &[])?)) {
            continue 'l103;
        }
        v_found = rt::method(&rt::g(n::G_AN_AGE_CLAUSE), "search", &[v_line.clone()], &[])?;
        if !rt::truthy(&v_found) {
            continue 'l103;
        }
        v_number = rt::method(&v_found, "group", &[rt::k(K + 41 /* n */).clone()], &[])?;
        if !{ let c107_0 = V::Int(0); let c107_1 = rt::b(B::int, &[v_number.clone()], &[])?; rt::lt(&c107_0, &c107_1)? && { let c107_2 = V::Int(121); rt::lt(&c107_1, &c107_2)? } } {
            continue 'l103;
        }
        v_named_person = rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 42 /* \\b(?:my|our)\\s+(?P<who>[a-z]+)\\s+(?P<was>is|was)\\s+ */), &rt::b(B::re_escape, &[v_number.clone()], &[])?)?, rt::k(K + 43 /* \\b */))?, v_line.clone(), V::Int(2)], &[])?;
        if rt::truthy(&v_named_person) {
            return Ok(rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 44 /* your  */), &rt::lower(&rt::method(&v_named_person, "group", &[rt::k(K + 45 /* who */).clone()], &[])?)?)?, rt::k(K + 0 /*   */))?, &rt::lower(&rt::method(&v_named_person, "group", &[rt::k(K + 46 /* was */).clone()], &[])?)?)?, rt::k(K + 0 /*   */))?, &v_number)?);
        }
        if (rt::contains(rt::k(K + 47), &v_whose)? && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 48 /* \\b(?:i|im|i'm|am)\\b */).clone(), v_line.clone(), V::Int(2)], &[])?)) {
            return Ok(rt::add(rt::k(K + 49 /* your age was  */), &v_number)?);
        }
        if rt::eq_str(&v_whose, "your") {
            return Ok(rt::add(rt::k(K + 49 /* your age was  */), &v_number)?);
        }
        return Ok(rt::add(&rt::add(&v_whose, rt::k(K + 50 /*  age was  */))?, &v_number)?);
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG__the_age_they_gave: rt::Sig = rt::Sig { name: "_the_age_they_gave", params: &["turns", "low"], positional: 2, vararg: false, kwarg: false };

/// What they said they were off sick with, or "".
pub fn _the_off_with_they_gave(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_turns = a[0].clone();
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    let mut v_found = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_article = V::Undef;
    'l109: for x108 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_turn = x108;
        v_line = rt::str(&{ let o110 = rt::get(&{ let o112 = v_turn.clone(); if rt::truthy(&o112) { o112 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* user */))?; if rt::truthy(&o110) { o110 } else { rt::k(K + 2 /*  */).clone() } });
        if !rt::truthy(&v_line) {
            continue 'l109;
        }
        v_found = rt::method(&rt::g(n::G_OFF_WITH_SAID), "search", &[v_line.clone()], &[])?;
        if rt::truthy(&v_found) {
            v_thing = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::method(&v_found, "group", &[rt::k(K + 51 /* what */).clone()], &[])?)?)?], &[])?;
            v_article = if rt::eq_str(&rt::lower(&rt::strip(&{ let o113 = rt::method(&v_found, "group", &[rt::k(K + 53 /* thing */).clone()], &[])?; if rt::truthy(&o113) { o113 } else { rt::k(K + 2 /*  */).clone() } })?)?, "an") { rt::k(K + 54 /* an  */).clone() } else { rt::k(K + 55 /* a  */).clone() };
            return Ok(rt::add(&rt::add(rt::k(K + 56 /* you were off with  */), &v_article)?, &v_thing)?);
        }
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG__the_off_with_they_gave: rt::Sig = rt::Sig { name: "_the_off_with_they_gave", params: &["turns"], positional: 1, vararg: false, kwarg: false };

/// How often they said they do it, as they said it, or "".
pub fn _the_habit_they_gave(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_turns = a[0].clone();
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    let mut v_found = V::Undef;
    'l115: for x114 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_turn = x114;
        v_line = rt::str(&{ let o116 = rt::get(&{ let o118 = v_turn.clone(); if rt::truthy(&o118) { o118 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* user */))?; if rt::truthy(&o116) { o116 } else { rt::k(K + 2 /*  */).clone() } });
        if !rt::truthy(&v_line) {
            continue 'l115;
        }
        v_found = rt::method(&rt::g(n::G_A_HABIT_SAID), "search", &[v_line.clone()], &[])?;
        if rt::truthy(&v_found) {
            return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::method(&v_found, "group", &[V::Int(0)], &[])?)?)?], &[])?);
        }
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG__the_habit_they_gave: rt::Sig = rt::Sig { name: "_the_habit_they_gave", params: &["turns"], positional: 1, vararg: false, kwarg: false };

/// The slot value as a friend says it, never as the same sentence twice.
pub fn _the_slot_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_reply = V::Undef;
    v_reply = rt::add(&rt::add(rt::k(K + 27 /* You said  */), &v_value)?, rt::k(K + 9 /* . */))?;
    if rt::contains(&rt::lower(&self::_the_last_reply(&[v_memory.clone()])?)?, &rt::lower(&v_reply)?)? {
        return Ok(rt::add(&rt::add(rt::k(K + 57 /* Still  */), &v_value)?, rt::k(K + 9 /* . */))?);
    }
    return Ok(v_reply.clone());
}
static SIG__the_slot_reply: rt::Sig = rt::Sig { name: "_the_slot_reply", params: &["value", "memory"], positional: 2, vararg: false, kwarg: false };

pub fn _the_last_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&{ let o120 = v_memory.clone(); if rt::truthy(&o120) { o120 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* turns */))? } else { V::None };
    if !rt::truthy(&v_turns) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    return Ok(rt::str(&{ let o121 = rt::get(&{ let o123 = rt::index(&v_turns, &V::Int(-1))?; if rt::truthy(&o123) { o123 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 58 /* bot */))?; if rt::truthy(&o121) { o121 } else { rt::k(K + 2 /*  */).clone() } }));
}
static SIG__the_last_reply: rt::Sig = rt::Sig { name: "_the_last_reply", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The phrase the way a person says it: the store writes contractions out.
pub fn _spoken(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    let mut v_full = V::Undef;
    let mut v_short = V::Undef;
    v_phrase = rt::b(B::re_sub, &[rt::k(K + 59 /* ^its\\b */).clone(), rt::k(K + 60 /* it's */).clone(), rt::str(&{ let o124 = v_phrase.clone(); if rt::truthy(&o124) { o124 } else { rt::k(K + 2 /*  */).clone() } })], &[])?;
    'l126: for x125 in rt::iter(&rt::g(n::G_CONTRACTIONS))? {
        let w127 = x125;
        let u127 = rt::unpack(&w127, 2)?;
        v_full = u127[0].clone();
        v_short = u127[1].clone();
        v_phrase = rt::b(B::re_sub, &[rt::add(&rt::add(rt::k(K + 43 /* \\b */), &v_full)?, rt::k(K + 43 /* \\b */))?, v_short.clone(), v_phrase.clone()], &[])?;
    }
    return Ok(v_phrase.clone());
}
static SIG__spoken: rt::Sig = rt::Sig { name: "_spoken", params: &["phrase"], positional: 1, vararg: false, kwarg: false };

/// True when the ask names a thing not one of their own lines ever mentioned.
///
/// "how much do i pay for rent" names the rent, and nothing in the chat is about rent, so the
/// wage they gave is a figure for something else. "how much is my phone bill" names the phone
/// bill, which the chat does hold, and that figure is the answer they want.
pub fn _the_ask_names_something_new(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_low = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_said = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    let mut v_asked = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&{ let o129 = v_memory.clone(); if rt::truthy(&o129) { o129 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* turns */))? } else { V::None };
    v_said = rt::b(B::set, &[], &[])?;
    'l132: for x130 in rt::iter(&{ let o131 = v_turns.clone(); if rt::truthy(&o131) { o131 } else { rt::k(K + 61).clone() } })? {
        v_turn = x130;
        v_line = rt::lower(&rt::str(&{ let o133 = rt::get(&{ let o135 = v_turn.clone(); if rt::truthy(&o135) { o135 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* user */))?; if rt::truthy(&o133) { o133 } else { rt::k(K + 2 /*  */).clone() } }))?;
        let z136 = V::set({ let mut t137 = rt::Set::default();
        for x138 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 7 /* [a-z']+ */).clone(), v_line.clone()], &[])?)? {
        let v_word = x138;
        let y137 = self::_stem(&[v_word.clone()])?;
        rt::set_put(&mut t137, y137)?;
        }
t137 });
        rt::ior(&mut v_said, &z136)?;
    }
    v_asked = V::set({ let mut t139 = rt::Set::default();
    for x140 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 7 /* [a-z']+ */).clone(), v_low.clone()], &[])?)? {
    let v_word = x140;
    let y139 = self::_stem(&[v_word.clone()])?;
    rt::set_put(&mut t139, y139)?;
    }
t139 });
    let z141 = V::set({ let mut t142 = rt::Set::default();
    for x143 in rt::iter(&rt::g(n::G_PAY_ASK_WORDS))? {
    let v_word = x143;
    let y142 = self::_stem(&[v_word.clone()])?;
    rt::set_put(&mut t142, y142)?;
    }
t142 });
    rt::isub(&mut v_asked, &z141)?;
    return Ok(V::Bool(rt::truthy(&rt::sub(&v_asked, &v_said)?)));
}
static SIG__the_ask_names_something_new: rt::Sig = rt::Sig { name: "_the_ask_names_something_new", params: &["low", "memory"], positional: 2, vararg: false, kwarg: false };

/// The reply for a line that asks for a fact of theirs by name, or None.
pub fn _the_recall(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_low = V::Undef;
    let mut v_said_value = V::Undef;
    let mut v_slot = V::Undef;
    let mut v_attribute = V::Undef;
    let mut v_wants_a_figure = V::Undef;
    let mut v_named = V::Undef;
    let mut v_candidate = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_said = V::Undef;
    let mut v_value = V::Undef;
    let mut v_last = V::Undef;
    v_low = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o144 = v_text.clone(); if rt::truthy(&o144) { o144 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_low) {
        return Ok(V::None);
    }
    v_said_value = self::_the_value_said(&[v_low.clone(), v_memory.clone()])?;
    if !rt::is_none(&v_said_value) {
        return Ok(v_said_value.clone());
    }
    v_slot = self::_the_slot_recall(&[v_low.clone(), v_memory.clone()])?;
    if !rt::is_none(&v_slot) {
        return Ok(v_slot.clone());
    }
    v_attribute = self::_their_attribute(&[v_low.clone()])?;
    v_wants_a_figure = V::Bool(false);
    if !rt::truthy(&v_attribute) {
        if rt::truthy(&rt::method(&rt::g(n::G_PAY_ASK), "search", &[v_low.clone()], &[])?) {
            v_wants_a_figure = V::Bool(true);
        } else {
            if rt::truthy(&rt::method(&rt::g(n::G_COST_ASK), "match", &[v_low.clone()], &[])?) {
                v_wants_a_figure = V::Bool(true);
            } else {
                v_named = rt::method(&rt::g(n::G_WHATS_MY), "search", &[v_low.clone()], &[])?;
                v_candidate = if rt::truthy(&v_named) { rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::method(&v_named, "group", &[rt::k(K + 1 /* attr */).clone()], &[])?)?], &[])? } else { rt::k(K + 2 /*  */).clone() };
                if (!rt::truthy(&v_candidate) || rt::gt(&V::int(rt::len(&rt::split(&v_candidate)?)?), &V::Int(3))? || rt::contains(&rt::g(n::G_QUESTION_WORDS), &rt::index(&rt::split(&v_candidate)?, &V::Int(0))?)?) {
                    return Ok(V::None);
                }
                v_attribute = v_candidate.clone();
                v_wants_a_figure = V::Bool(true);
            }
        }
    }
    if rt::truthy(&v_attribute) {
        v_phrase = self::_the_phrase_of_theirs(&[v_attribute.clone(), v_memory.clone(), v_wants_a_figure.clone()])?;
    } else {
        if rt::truthy(&rt::method(&rt::g(n::G_COST_ASK), "match", &[v_low.clone()], &[])?) {
            v_phrase = self::_the_cost_just_before(&[v_memory.clone()])?;
        } else {
            v_phrase = self::_the_newest_cost(&[v_memory.clone()])?;
        }
    }
    if !rt::truthy(&v_phrase) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_PAY_ASK), "search", &[v_low.clone()], &[])?) && rt::truthy(&self::_the_ask_names_something_new(&[v_low.clone(), v_memory.clone()])?) && !rt::truthy(&crate::memory::repeat::the_figure_they_gave(&[v_text.clone(), v_memory.clone()])?)) {
        return Ok(V::None);
    }
    v_said = self::_spoken(&[v_phrase.clone()])?;
    v_value = self::_the_value(&[v_said.clone()])?;
    v_last = self::_the_last_reply(&[v_memory.clone()])?;
    if (rt::truthy(&v_value) && rt::contains(&rt::lower(&v_last)?, &rt::lower(&v_value)?)? && rt::contains(&rt::lower(&v_last)?, rt::k(K + 62 /* you told me */))?) {
        return Ok(rt::add(&rt::add(rt::k(K + 57 /* Still  */), &v_value)?, rt::k(K + 9 /* . */))?);
    }
    return Ok(rt::add(&rt::add(rt::k(K + 63 /* You told me  */), &v_said)?, rt::k(K + 9 /* . */))?);
}
static SIG__the_recall: rt::Sig = rt::Sig { name: "_the_recall", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True on exactly the lines `respond` answers, and nowhere else.
///
/// The clothes-size card declares the topic a coat chat is read as, and a card that declares
/// the line takes it off a module underneath it whatever the bands say (`arbiter._as_it_comes`).
/// On these lines the ask is about the person, so nothing about the world can answer it: the
/// module says so itself rather than raising `PRIORITY` over every other line it reads.
///
/// The three shapes read off a line that gave the value in other words - an age, a habit, an
/// illness - are the exception, and they are not declared. The store keeps those facts itself
/// and answers those asks at 7000 in its own words ("how old did i say he was" -> "Your son is
/// 14."), which is the answer a person already gets; declaring would take that turn off it and
/// say "You said his age was 14." only because this module read the same number twice. So the
/// new shapes answer only where nothing above them does, which is every line they were written
/// for: the ask the store, the cards and the store's own recall all passed on.
pub fn takes_as_it_comes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_low = V::Undef;
    let mut v_slot = V::Undef;
    let mut v__ = V::Undef;
    v_low = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o145 = v_text.clone(); if rt::truthy(&o145) { o145 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?;
    let w146 = self::_the_slot_ask(&[v_low.clone()])?;
    let u146 = rt::unpack(&w146, 2)?;
    v_slot = u146[0].clone();
    v__ = u146[1].clone();
    if rt::contains(rt::k(K + 29), &v_slot)? {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::is_none(&self::_the_recall(&[v_text.clone(), v_memory.clone()])?)));
}
static SIG_takes_as_it_comes: rt::Sig = rt::Sig { name: "takes_as_it_comes", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    return Ok(self::_the_recall(&[v_text.clone(), v_memory.clone()])?);
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_repeat, rt::import_from(crate::memory::ID, "repeat")?);
    rt::gset(n::G_PRIORITY, V::Int(6900));
    rt::gset(n::G_THEIRS, rt::k(K + 64).clone());
    rt::gset(n::G_QUESTION_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 65))?], &[])?);
    rt::gset(n::G_ASK, rt::pattern(&rt::add(&rt::add(rt::k(K + 66 /* \\bwhat(?:\\s+is|\\s*'s|s)?\\s+(?P<attr> */), &rt::method(rt::k(K + 67 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_THEIRS, "THEIRS")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?)?, rt::k(K + 68 /* )\\s+(?:am\\s+i)\\b */))?, &V::Int(2))?);
    rt::gset(n::G_OF_MINE, rt::pattern(&rt::add(&rt::add(rt::k(K + 69 /* \\bwhat(?:\\s+is|\\s*'s|s)?\\s+my\\s+(?P<attr> */), &rt::method(rt::k(K + 67 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_THEIRS, "THEIRS")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?)?, rt::k(K + 70 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 71))?], &[])?);
    rt::gset(n::G_A_FIGURE, rt::pattern(rt::k(K + 72), &V::Int(2))?);
    rt::gset(n::G_NOT_A_COST, rt::pattern(rt::k(K + 73), &V::Int(2))?);
    rt::gset(n::G_PAY_ASK, rt::pattern(rt::k(K + 74), &V::Int(2))?);
    rt::gset(n::G_COST_ASK, rt::pattern(rt::k(K + 75), &V::Int(2))?);
    rt::gset(n::G_WHATS_MY, rt::pattern(rt::k(K + 76), &V::Int(2))?);
    rt::gset(n::G__their_attribute, rt::def(&SIG__their_attribute, vec![], self::_their_attribute));
    rt::gset(n::G__stem, rt::def(&SIG__stem, vec![], self::_stem));
    rt::gset(n::G__names, rt::def(&SIG__names, vec![], self::_names));
    rt::gset(n::G__the_phrase_of_theirs, rt::def(&SIG__the_phrase_of_theirs, vec![V::Undef, V::Undef, V::Bool(false)], self::_the_phrase_of_theirs));
    rt::gset(n::G__a_cost_line, rt::def(&SIG__a_cost_line, vec![], self::_a_cost_line));
    rt::gset(n::G__the_newest_cost, rt::def(&SIG__the_newest_cost, vec![], self::_the_newest_cost));
    rt::gset(n::G__the_cost_just_before, rt::def(&SIG__the_cost_just_before, vec![], self::_the_cost_just_before));
    rt::gset(n::G__phrase, rt::def(&SIG__phrase, vec![], self::_phrase));
    rt::gset(n::G_CONTRACTIONS, rt::k(K + 77).clone());
    rt::gset(n::G__the_value, rt::def(&SIG__the_value, vec![], self::_the_value));
    rt::gset(n::G_WHEN_ASK, rt::pattern(rt::k(K + 78), &V::Int(2))?);
    rt::gset(n::G_WHERE_ASK, rt::pattern(rt::k(K + 79), &V::Int(2))?);
    rt::gset(n::G_MONTHS, rt::split(rt::k(K + 80))?);
    rt::gset(n::G_WEEKDAYS, rt::split(rt::k(K + 81 /* monday tuesday wednesday thursday friday saturday sunday */))?);
    rt::gset(n::G_TIME_WORDS, rt::b(B::frozenset, &[rt::add(&rt::add(&rt::g_checked(n::G_MONTHS, "MONTHS")?, &rt::g_checked(n::G_WEEKDAYS, "WEEKDAYS")?)?, &rt::split(rt::k(K + 82))?)?], &[])?);
    rt::gset(n::G_TIME_SPAN, rt::pattern(rt::k(K + 83), &V::Int(2))?);
    rt::gset(n::G_PLACE, rt::pattern(rt::k(K + 84), &V::Int(2))?);
    rt::gset(n::G_SIZE_ASK, rt::pattern(rt::k(K + 85), &V::Int(2))?);
    rt::gset(n::G_SIZE_ADVICE, rt::pattern(rt::k(K + 86), &V::Int(2))?);
    rt::gset(n::G_A_SIZE, rt::pattern(rt::k(K + 87), &V::Int(2))?);
    rt::gset(n::G_SALARY_WORDS, rt::k(K + 88).clone());
    rt::gset(n::G_MONEY_WORDS, rt::add(&rt::g_checked(n::G_SALARY_WORDS, "SALARY_WORDS")?, rt::k(K + 89))?);
    rt::gset(n::G_MONEY_QUALIFIER, rt::k(K + 90).clone());
    rt::gset(n::G_MONEY_ASK, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 91 /* \\bwhat(?:'s| is| was|s)?\\s+(?:my|our|their|his|her)\\s+(?:(?: */), &rt::method(rt::k(K + 67 /* | */), "join", &[rt::g_checked(n::G_MONEY_QUALIFIER, "MONEY_QUALIFIER")?], &[])?)?, rt::k(K + 92 /* )\\s+)?(?P<what> */))?, &rt::method(rt::k(K + 67 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_MONEY_WORDS, "MONEY_WORDS")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?)?, rt::k(K + 93))?, &rt::method(rt::k(K + 67 /* | */), "join", &[rt::g_checked(n::G_MONEY_QUALIFIER, "MONEY_QUALIFIER")?], &[])?)?, rt::k(K + 94 /* )\\s+)?(?P<what2> */))?, &rt::method(rt::k(K + 67 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_MONEY_WORDS, "MONEY_WORDS")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?)?, rt::k(K + 70 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G_A_PER_YEAR, rt::pattern(rt::k(K + 95), &V::Int(2))?);
    rt::gset(n::G_A_MONEY, rt::pattern(rt::k(K + 96), &V::Int(2))?);
    rt::gset(n::G_SLOT_STOP, rt::b(B::frozenset, &[rt::split(rt::k(K + 97))?], &[])?);
    rt::gset(n::G_AGE_ASK, rt::pattern(rt::k(K + 98), &V::Int(2))?);
    rt::gset(n::G_OFTEN_ASK, rt::pattern(rt::k(K + 99), &V::Int(2))?);
    rt::gset(n::G_AN_AGE_CLAUSE, rt::pattern(rt::k(K + 100), &V::Int(2))?);
    rt::gset(n::G_SOMEBODY, rt::pattern(rt::k(K + 101), &V::Int(2))?);
    rt::gset(n::G_A_COUNT_OF_PEOPLE, rt::pattern(rt::k(K + 102 /* \\b\\d+\\s+(?:of\\s+us|people|adults)\\b */), &V::Int(2))?);
    rt::gset(n::G_A_HABIT_SAID, rt::pattern(rt::k(K + 103), &V::Int(2))?);
    rt::gset(n::G__the_slot_ask, rt::def(&SIG__the_slot_ask, vec![], self::_the_slot_ask));
    rt::gset(n::G__the_subject, rt::def(&SIG__the_subject, vec![], self::_the_subject));
    rt::gset(n::G__a_time, rt::def(&SIG__a_time, vec![], self::_a_time));
    rt::gset(n::G__a_place, rt::def(&SIG__a_place, vec![], self::_a_place));
    rt::gset(n::G__a_size, rt::def(&SIG__a_size, vec![], self::_a_size));
    rt::gset(n::G_PRONOUN_LINE, rt::pattern(rt::k(K + 104), &V::Int(2))?);
    rt::gset(n::G__the_size_recall, rt::def(&SIG__the_size_recall, vec![], self::_the_size_recall));
    rt::gset(n::G__the_money_recall, rt::def(&SIG__the_money_recall, vec![], self::_the_money_recall));
    rt::gset(n::G_SAID_ASK, rt::pattern(rt::k(K + 105), &V::Int(2))?);
    rt::gset(n::G_SIZE_VALUE, rt::pattern(rt::k(K + 106), &V::Int(2))?);
    rt::gset(n::G_LENGTH_VALUE, rt::pattern(rt::k(K + 107), &V::Int(2))?);
    rt::gset(n::G_WEIGHT_VALUE, rt::pattern(rt::k(K + 108), &V::Int(2))?);
    rt::gset(n::G_AGE_VALUE, rt::pattern(rt::k(K + 109 /* \\b(?:\\d{1,2}\\s*(?:years?\\s*old|yr|yrs)?|aged\\s+\\d{1,2})\\b */), &V::Int(2))?);
    rt::gset(n::G_COLOUR_VALUE, rt::pattern(rt::k(K + 110), &V::Int(2))?);
    rt::gset(n::G_VALUE_KINDS, { let mut d147 = rt::Dict::default();
rt::dict_put(&mut d147, rt::k(K + 15 /* size */).clone(), rt::g_checked(n::G_SIZE_VALUE, "SIZE_VALUE")?)?;
rt::dict_put(&mut d147, rt::k(K + 111 /* shoe size */).clone(), rt::g_checked(n::G_SIZE_VALUE, "SIZE_VALUE")?)?;
rt::dict_put(&mut d147, rt::k(K + 112 /* ring size */).clone(), rt::g_checked(n::G_SIZE_VALUE, "SIZE_VALUE")?)?;
rt::dict_put(&mut d147, rt::k(K + 113 /* colour */).clone(), rt::g_checked(n::G_COLOUR_VALUE, "COLOUR_VALUE")?)?;
rt::dict_put(&mut d147, rt::k(K + 114 /* color */).clone(), rt::g_checked(n::G_COLOUR_VALUE, "COLOUR_VALUE")?)?;
rt::dict_put(&mut d147, rt::k(K + 115 /* weight */).clone(), rt::g_checked(n::G_WEIGHT_VALUE, "WEIGHT_VALUE")?)?;
rt::dict_put(&mut d147, rt::k(K + 12 /* age */).clone(), rt::g_checked(n::G_AGE_VALUE, "AGE_VALUE")?)?;
rt::dict_put(&mut d147, rt::k(K + 116 /* length */).clone(), rt::g_checked(n::G_LENGTH_VALUE, "LENGTH_VALUE")?)?;
rt::dict_put(&mut d147, rt::k(K + 117 /* hair */).clone(), rt::g_checked(n::G_LENGTH_VALUE, "LENGTH_VALUE")?)?;
V::dict(d147) });
    rt::gset(n::G_HOW_KINDS, { let mut d148 = rt::Dict::default();
rt::dict_put(&mut d148, rt::k(K + 118 /* short */).clone(), rt::g_checked(n::G_LENGTH_VALUE, "LENGTH_VALUE")?)?;
rt::dict_put(&mut d148, rt::k(K + 119 /* long */).clone(), rt::g_checked(n::G_LENGTH_VALUE, "LENGTH_VALUE")?)?;
rt::dict_put(&mut d148, rt::k(K + 120 /* tall */).clone(), rt::g_checked(n::G_LENGTH_VALUE, "LENGTH_VALUE")?)?;
rt::dict_put(&mut d148, rt::k(K + 121 /* big */).clone(), rt::g_checked(n::G_SIZE_VALUE, "SIZE_VALUE")?)?;
rt::dict_put(&mut d148, rt::k(K + 122 /* large */).clone(), rt::g_checked(n::G_SIZE_VALUE, "SIZE_VALUE")?)?;
rt::dict_put(&mut d148, rt::k(K + 123 /* small */).clone(), rt::g_checked(n::G_SIZE_VALUE, "SIZE_VALUE")?)?;
rt::dict_put(&mut d148, rt::k(K + 124 /* heavy */).clone(), rt::g_checked(n::G_WEIGHT_VALUE, "WEIGHT_VALUE")?)?;
rt::dict_put(&mut d148, rt::k(K + 125 /* old */).clone(), rt::g_checked(n::G_AGE_VALUE, "AGE_VALUE")?)?;
V::dict(d148) });
    rt::gset(n::G__the_value_kind, rt::def(&SIG__the_value_kind, vec![], self::_the_value_kind));
    rt::gset(n::G_THEIR_QUESTION, rt::pattern(rt::k(K + 126), &V::Int(2))?);
    rt::gset(n::G__the_line_that_says_it, rt::def(&SIG__the_line_that_says_it, vec![], self::_the_line_that_says_it));
    rt::gset(n::G__the_values_the_kind_takes, rt::def(&SIG__the_values_the_kind_takes, vec![], self::_the_values_the_kind_takes));
    rt::gset(n::G__the_value_said, rt::def(&SIG__the_value_said, vec![], self::_the_value_said));
    rt::gset(n::G__the_slot_recall, rt::def(&SIG__the_slot_recall, vec![], self::_the_slot_recall));
    rt::gset(n::G_OFF_WITH_ASK, rt::pattern(rt::k(K + 127), &V::Int(2))?);
    rt::gset(n::G_OFF_WITH_SAID, rt::pattern(rt::k(K + 128), &V::Int(2))?);
    rt::gset(n::G__the_age_they_gave, rt::def(&SIG__the_age_they_gave, vec![], self::_the_age_they_gave));
    rt::gset(n::G__the_off_with_they_gave, rt::def(&SIG__the_off_with_they_gave, vec![], self::_the_off_with_they_gave));
    rt::gset(n::G__the_habit_they_gave, rt::def(&SIG__the_habit_they_gave, vec![], self::_the_habit_they_gave));
    rt::gset(n::G__the_slot_reply, rt::def(&SIG__the_slot_reply, vec![], self::_the_slot_reply));
    rt::gset(n::G__the_last_reply, rt::def(&SIG__the_last_reply, vec![], self::_the_last_reply));
    rt::gset(n::G__spoken, rt::def(&SIG__spoken, vec![], self::_spoken));
    rt::gset(n::G_PAY_ASK_WORDS, rt::b(B::frozenset, &[rt::k(K + 129).clone()], &[])?);
    rt::gset(n::G__the_ask_names_something_new, rt::def(&SIG__the_ask_names_something_new, vec![], self::_the_ask_names_something_new));
    rt::gset(n::G__the_recall, rt::def(&SIG__the_recall, vec![], self::_the_recall));
    rt::gset(n::G_takes_as_it_comes, rt::def(&SIG_takes_as_it_comes, vec![], self::takes_as_it_comes));
    rt::gset(n::G_TAKES_AS_IT_COMES, rt::g(n::G_takes_as_it_comes));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
