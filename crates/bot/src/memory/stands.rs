//! Generated from `bot/memory/stands.py` by tools/py2rs.py.
//!
//! A yes/no about a figure the bot itself gave: "so is eight weeks still right".
//!
//! The bot had said "Three runs a week gets most people to 5k in about eight weeks", and then the
//! person asked whether the eight weeks stood. Nothing in the line names a thing of its own - the
//! thing it is about is the figure in the bot's own answer - so the knowledge base read the words it
//! could see and answered from a different entry altogether:
//!
//!     i want to run 5k
//!       Three runs a week gets most people to 5k in about eight weeks ...
//!     how long will it take
//!       Eight weeks.
//!     im 52 and a bit overweight
//!       Got it. Is there anything you'd like a hand with?
//!     so is eight weeks still right
//!       Ask in writing and name what you want: a refund, a repair, or money for the trouble. (a
//!       consumer-complaint entry, reached by the words "eight weeks")
//!
//! The figure is the answer's, and the question is whether it still stands, so the answer is the
//! figure with the reason the chat already gave for it: "Still right: Three runs a week gets most
//! people to 5k in about eight weeks." That is also how a friend answers it - they do not go and
//! look something up, they say where the number came from.
//!
//! Narrow on purpose:
//!
//! * the line has to ask (a question mark, or "is/are/does/will" at the front, or "still"/"right");
//! * the line has to carry a figure - a number and, where it has one, the unit the answer gave it;
//! * every other word in the line has to be one that names nothing ("so is eight weeks still
//!   right"), because "is eight weeks right for a puppy" is a question about a puppy;
//! * the figure has to be in an earlier answer of this chat, and that answer has to say what the
//!   figure rests on, or there is nothing to hand back;
//! * a line that takes issue with the answer ("that cant be right") is `bot/memory/doubt.py`'s, and
//!   a line that is `not` something is a different question, so both are left alone here.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 377;
const K: u32 = 62000;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 28920;
    pub const G_pick: u32 = 28921;
    pub const G_UNITS: u32 = 28922;
    pub const G_NUMBERS: u32 = 28923;
    pub const G_FIGURE: u32 = 28924;
    pub const G_NOTHING_NAMED: u32 = 28925;
    pub const G_QUESTION_OPENING: u32 = 28926;
    pub const G_ASKING: u32 = 28927;
    pub const G_MOST_WORDS: u32 = 28928;
    pub const G_LOOK_BACK: u32 = 28929;
    pub const G_SHORTEST_REASON: u32 = 28930;
    pub const G_MOST_REASON_WORDS: u32 = 28931;
    pub const G_SENTENCE: u32 = 28932;
    pub const G_STANDS: u32 = 28933;
    pub const G_CONFIRMS: u32 = 28934;
    pub const G__number: u32 = 28935;
    pub const G__figures: u32 = 28936;
    pub const G__names_the_figure: u32 = 28937;
    pub const G__the_line_asks_about_a_figure_and_elsewhere_nothing: u32 = 28938;
    pub const G__the_chat_gave_it: u32 = 28939;
    pub const G__the_reason_behind: u32 = 28940;
    pub const G_the_figure_asked_about: u32 = 28941;
    pub const G_CHANGE_ASK: u32 = 28942;
    pub const G_ATTRIBUTES: u32 = 28943;
    pub const G_ATTRIBUTE_WORDS: u32 = 28944;
    pub const G_A_SETTING: u32 = 28945;
    pub const G_FIGURED: u32 = 28946;
    pub const G_UNIT_FAMILY: u32 = 28947;
    pub const G_CHANGE_REPLIES: u32 = 28948;
    pub const G_CHANGE_REPLIES_MOVED: u32 = 28949;
    pub const G__in_minutes: u32 = 28950;
    pub const G__the_best: u32 = 28951;
    pub const G__figures_in_answer: u32 = 28952;
    pub const G__the_same_figure: u32 = 28953;
    pub const G_NOT_THE_SUBJECT: u32 = 28954;
    pub const G__subjects: u32 = 28955;
    pub const G__about_the_same_thing: u32 = 28956;
    pub const G_A_METHOD_CHANGE: u32 = 28957;
    pub const G__a_figure_for: u32 = 28958;
    pub const G_A_CHANGE: u32 = 28959;
    pub const G__a_change_was_made: u32 = 28960;
    pub const G_QUANTITY: u32 = 28961;
    pub const G_WHOSE: u32 = 28962;
    pub const G_A_SIZE_CHANGE: u32 = 28963;
    pub const G__a_change_of_size: u32 = 28964;
    pub const G_the_change_asked_about: u32 = 28965;
    pub const G_change_reply: u32 = 28966;
    pub const G_reply_for: u32 = 28967;
}


pub fn _number(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    v_word = rt::lower(&rt::method(&rt::str(&{ let o1 = v_word.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } }), "strip", &[rt::k(K + 1 /* ., */).clone()], &[])?)?;
    if !rt::truthy(&v_word) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::method(&rt::method(&v_word, "replace", &[rt::k(K + 2 /* , */).clone(), rt::k(K + 0 /*  */).clone()], &[])?, "replace", &[rt::k(K + 3 /* . */).clone(), rt::k(K + 0 /*  */).clone()], &[])?, "isdigit", &[], &[])?) {
        return Ok(rt::b(B::float, &[rt::method(&v_word, "replace", &[rt::k(K + 2 /* , */).clone(), rt::k(K + 0 /*  */).clone()], &[])?], &[])?);
    }
    return Ok(if rt::contains(&rt::g(n::G_NUMBERS), &v_word)? { rt::b(B::float, &[rt::index(&rt::g(n::G_NUMBERS), &v_word)?], &[])? } else { V::None });
}
static SIG__number: rt::Sig = rt::Sig { name: "_number", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// [(value, unit or "", where it starts, where it ends)] for the figures in a line.
pub fn _figures(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_match = V::Undef;
    let mut v_value = V::Undef;
    let mut v_unit = V::Undef;
    v_found = V::list(vec![]);
    'l4: for x2 in rt::iter(&rt::method(&rt::g(n::G_FIGURE), "finditer", &[rt::str(&{ let o3 = v_text.clone(); if rt::truthy(&o3) { o3 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)? {
        v_match = x2;
        v_value = self::_number(&[rt::method(&v_match, "group", &[V::Int(1)], &[])?])?;
        if rt::is_none(&v_value) {
            continue 'l4;
        }
        v_unit = rt::method(&rt::lower(&{ let o5 = rt::method(&v_match, "group", &[V::Int(2)], &[])?; if rt::truthy(&o5) { o5 } else { rt::k(K + 0 /*  */).clone() } })?, "rstrip", &[rt::k(K + 4 /* s */).clone()], &[])?;
        let _ = rt::method(&v_found, "append", &[V::tuple(vec![v_value.clone(), v_unit.clone(), rt::method(&v_match, "start", &[], &[])?, rt::method(&v_match, "end", &[], &[])?])], &[])?;
    }
    return Ok(v_found.clone());
}
static SIG__figures: rt::Sig = rt::Sig { name: "_figures", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when this text gives the same figure, with the same unit where the line names one.
///
/// A line that says "nine hours" is not answered by an answer's bare "9" ("9 to 10 for hard
/// boiled"): the unit is what a figure means, and matching the number alone would confirm a
/// length the chat never gave.
pub fn _names_the_figure(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_value = a[1].clone();
    let mut v_unit = a[2].clone();
    let mut v_other = V::Undef;
    let mut v_other_unit = V::Undef;
    let mut v__ = V::Undef;
    'l7: for x6 in rt::iter(&self::_figures(&[v_text.clone()])?)? {
        let w8 = x6;
        let u8 = rt::unpack(&w8, 4)?;
        v_other = u8[0].clone();
        v_other_unit = u8[1].clone();
        v__ = u8[2].clone();
        v__ = u8[3].clone();
        if !rt::eq(&v_other, &v_value) {
            continue 'l7;
        }
        if (rt::truthy(&v_unit) && !rt::eq(&v_unit, &v_other_unit)) {
            continue 'l7;
        }
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG__names_the_figure: rt::Sig = rt::Sig { name: "_names_the_figure", params: &["text", "value", "unit"], positional: 3, vararg: false, kwarg: false };

/// The (value, unit) the line asks about, or None when it names something of its own.
pub fn _the_line_asks_about_a_figure_and_elsewhere_nothing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_figures = V::Undef;
    let mut v_value = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_start = V::Undef;
    let mut v_end = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_word = V::Undef;
    v_line = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::str(&{ let o9 = v_text.clone(); if rt::truthy(&o9) { o9 } else { rt::k(K + 0 /*  */).clone() } }))?, "replace", &[rt::k(K + 6 /* ’ */).clone(), rt::k(K + 7 /* ' */).clone()], &[])?)?], &[])?;
    if (!rt::truthy(&v_line) || rt::gt(&V::int(rt::len(&rt::split(&v_line)?)?), &rt::g(n::G_MOST_WORDS))?) {
        return Ok(V::None);
    }
    if (!(rt::truthy(&rt::method(&rt::g(n::G_QUESTION_OPENING), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_ASKING), "search", &[v_line.clone()], &[])?)) || !rt::truthy(&rt::method(&rt::g(n::G_ASKING), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_figures = self::_figures(&[v_line.clone()])?;
    if !rt::eq(&V::int(rt::len(&v_figures)?), &V::Int(1)) {
        return Ok(V::None);
    }
    let w10 = rt::index(&v_figures, &V::Int(0))?;
    let u10 = rt::unpack(&w10, 4)?;
    v_value = u10[0].clone();
    v_unit = u10[1].clone();
    v_start = u10[2].clone();
    v_end = u10[3].clone();
    v_rest = rt::split(&rt::add(&rt::add(&rt::slice(&v_line, &V::None, &v_start, &V::None)?, rt::k(K + 5 /*   */))?, &rt::slice(&v_line, &v_end, &V::None, &V::None)?)?)?;
    'l12: for x11 in rt::iter(&v_rest)? {
        v_word = x11;
        v_word = rt::method(&v_word, "strip", &[rt::k(K + 8 /* .,!?;: */).clone()], &[])?;
        if (rt::contains(&rt::g(n::G_NOTHING_NAMED), &v_word)? || rt::contains(&rt::g(n::G_UNITS), &rt::method(&v_word, "rstrip", &[rt::k(K + 4 /* s */).clone()], &[])?)? || rt::contains(rt::k(K + 9), &v_word)?) {
            continue 'l12;
        }
        if rt::contains(&rt::g(n::G_NOTHING_NAMED), &rt::method(&v_word, "rstrip", &[rt::k(K + 10 /* 's */).clone()], &[])?)? {
            continue 'l12;
        }
        return Ok(V::None);
    }
    return Ok(V::tuple(vec![v_value.clone(), v_unit.clone(), rt::strip(&rt::slice(&v_line, &v_start, &v_end, &V::None)?)?]));
}
static SIG__the_line_asks_about_a_figure_and_elsewhere_nothing: rt::Sig = rt::Sig { name: "_the_line_asks_about_a_figure_and_elsewhere_nothing", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when one of the bot's own recent answers gives this figure with this unit.
pub fn _the_chat_gave_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_value = a[1].clone();
    let mut v_unit = a[2].clone();
    let mut v_turns = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_turns = rt::get(&v_memory, rt::k(K + 11 /* turns */))?;
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r13 = false;
    'g13: for x14 in rt::iter(&rt::slice(&v_turns, &rt::neg(&rt::g(n::G_LOOK_BACK))?, &V::None, &V::None)?)? {
    let v_turn = x14;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    if rt::truthy(&self::_names_the_figure(&[rt::str(&{ let o15 = rt::get(&v_turn, rt::k(K + 12 /* bot */))?; if rt::truthy(&o15) { o15 } else { rt::k(K + 0 /*  */).clone() } }), v_value.clone(), v_unit.clone()])?) { r13 = true; break 'g13; }
    }
r13 }));
}
static SIG__the_chat_gave_it: rt::Sig = rt::Sig { name: "_the_chat_gave_it", params: &["memory", "value", "unit"], positional: 3, vararg: false, kwarg: false };

/// The bot's own sentence that gives this figure and says what it rests on, or "".
pub fn _the_reason_behind(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_value = a[1].clone();
    let mut v_unit = a[2].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_words = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_turns = rt::get(&v_memory, rt::k(K + 11 /* turns */))?;
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    'l17: for x16 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_turns, &rt::neg(&rt::g(n::G_LOOK_BACK))?, &V::None, &V::None)?], &[])?)? {
        v_turn = x16;
        v_said = if rt::isa(&v_turn, &[B::dict]) { rt::str(&{ let o18 = rt::get(&v_turn, rt::k(K + 12 /* bot */))?; if rt::truthy(&o18) { o18 } else { rt::k(K + 0 /*  */).clone() } }) } else { rt::k(K + 0 /*  */).clone() };
        if (!rt::truthy(&v_said) || !rt::truthy(&self::_names_the_figure(&[v_said.clone(), v_value.clone(), v_unit.clone()])?)) {
            continue 'l17;
        }
        'l20: for x19 in rt::iter(&rt::method(&rt::g(n::G_SENTENCE), "split", &[v_said.clone()], &[])?)? {
            v_sentence = x19;
            v_sentence = rt::strip(&v_sentence)?;
            v_words = rt::split(&v_sentence)?;
            if !{ let c21_0 = rt::g(n::G_SHORTEST_REASON); let c21_1 = V::int(rt::len(&v_words)?); rt::le(&c21_0, &c21_1)? && { let c21_2 = rt::g(n::G_MOST_REASON_WORDS); rt::le(&c21_1, &c21_2)? } } {
                continue 'l20;
            }
            if rt::truthy(&self::_names_the_figure(&[v_sentence.clone(), v_value.clone(), v_unit.clone()])?) {
                return Ok(v_sentence.clone());
            }
        }
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__the_reason_behind: rt::Sig = rt::Sig { name: "_the_reason_behind", params: &["memory", "value", "unit"], positional: 3, vararg: false, kwarg: false };

/// (value, unit, phrase, reason) when the line asks whether a figure of the chat stands.
///
/// `reason` is "" when the chat gave the figure and never said what it rests on: the answer is
/// then the figure itself, said back as the thing that has not changed.
pub fn the_figure_asked_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_asked = V::Undef;
    let mut v_value = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_phrase = V::Undef;
    v_asked = self::_the_line_asks_about_a_figure_and_elsewhere_nothing(&[v_text.clone()])?;
    if !rt::truthy(&v_asked) {
        return Ok(V::None);
    }
    let w22 = v_asked.clone();
    let u22 = rt::unpack(&w22, 3)?;
    v_value = u22[0].clone();
    v_unit = u22[1].clone();
    v_phrase = u22[2].clone();
    if !rt::truthy(&self::_the_chat_gave_it(&[v_memory.clone(), v_value.clone(), v_unit.clone()])?) {
        return Ok(V::None);
    }
    return Ok(V::tuple(vec![v_value.clone(), v_unit.clone(), v_phrase.clone(), self::_the_reason_behind(&[v_memory.clone(), v_value.clone(), v_unit.clone()])?]));
}
static SIG_the_figure_asked_about: rt::Sig = rt::Sig { name: "the_figure_asked_about", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// A time figure as a number of minutes, so "1 hour 40 minutes" beats "20 minutes".
pub fn _in_minutes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_number = a[0].clone();
    let mut v_unit = a[1].clone();
    let mut v_value = V::Undef;
    v_value = self::_number(&[v_number.clone()])?;
    if rt::is_none(&v_value) {
        return Ok(V::Float(0.0));
    }
    v_unit = rt::method(&rt::lower(&v_unit)?, "rstrip", &[rt::k(K + 4 /* s */).clone()], &[])?;
    if rt::contains(rt::k(K + 13), &v_unit)? {
        return Ok(rt::mul(&v_value, &V::Int(60))?);
    }
    if rt::eq_str(&v_unit, "day") {
        return Ok(rt::mul(&v_value, &V::Int(1440))?);
    }
    if rt::eq_str(&v_unit, "week") {
        return Ok(rt::mul(&v_value, &V::Int(10080))?);
    }
    if rt::eq_str(&v_unit, "month") {
        return Ok(rt::mul(&v_value, &V::Int(43200))?);
    }
    return Ok(v_value.clone());
}
static SIG__in_minutes: rt::Sig = rt::Sig { name: "_in_minutes", params: &["number", "unit"], positional: 2, vararg: false, kwarg: false };

/// The figure to hand back: the whole time rather than a rate, and the first temperature.
pub fn _the_best(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_candidates = a[0].clone();
    let mut v_family = a[1].clone();
    let mut v_best = V::Undef;
    if !rt::truthy(&v_candidates) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::eq_str(&v_family, "temperature") {
        return Ok(rt::index(&rt::index(&v_candidates, &V::Int(0))?, &V::Int(2))?);
    }
    v_best = rt::b(B::max, &[v_candidates.clone()], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["found"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_found = a[0].clone();
    Ok(self::_in_minutes(&[rt::index(&rt::split(&rt::index(&v_found, &V::Int(0))?)?, &V::Int(0))?, rt::index(&v_found, &V::Int(1))?])?)
}) })])?;
    return Ok(rt::index(&v_best, &V::Int(2))?);
}
static SIG__the_best: rt::Sig = rt::Sig { name: "_the_best", params: &["candidates", "family"], positional: 2, vararg: false, kwarg: false };

/// The figures one answer gives for this attribute, as [(value, unit, as said)].
pub fn _figures_in_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_family = a[1].clone();
    let mut v_candidates = V::Undef;
    let mut v_match = V::Undef;
    let mut v_whole = V::Undef;
    let mut v_minutes = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_figure = V::Undef;
    v_candidates = V::list(vec![]);
    'l25: for x23 in rt::iter(&rt::method(&rt::g(n::G_FIGURED), "finditer", &[rt::str(&{ let o24 = v_said.clone(); if rt::truthy(&o24) { o24 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)? {
        v_match = x23;
        if rt::truthy(&rt::method(&v_match, "group", &[V::Int(1)], &[])?) {
            v_whole = { let mut s26 = String::new(); rt::push_str(&mut s26, &rt::method(&v_match, "group", &[V::Int(1)], &[])?); s26.push_str(" "); rt::push_str(&mut s26, &rt::lower(&rt::method(&v_match, "group", &[V::Int(2)], &[])?)?); s26.push_str(" "); rt::push_str(&mut s26, &rt::method(&v_match, "group", &[V::Int(3)], &[])?); s26.push_str(" "); rt::push_str(&mut s26, &rt::lower(&{ let o27 = rt::method(&v_match, "group", &[V::Int(4)], &[])?; if rt::truthy(&o27) { o27 } else { rt::k(K + 18 /* minutes */).clone() } })?); V::from(s26) };
            v_minutes = rt::add(&self::_in_minutes(&[rt::method(&v_match, "group", &[V::Int(1)], &[])?, rt::k(K + 19 /* hour */).clone()])?, &self::_in_minutes(&[rt::method(&v_match, "group", &[V::Int(3)], &[])?, rt::k(K + 20 /* minute */).clone()])?)?;
            if !rt::eq_str(&v_family, "time") {
                continue 'l25;
            }
            let _ = rt::method(&v_candidates, "append", &[V::tuple(vec![rt::str(&v_minutes), rt::k(K + 20 /* minute */).clone(), v_whole.clone()])], &[])?;
            continue 'l25;
        }
        v_unit = rt::method(&rt::lower(&rt::method(&v_match, "group", &[V::Int(6)], &[])?)?, "rstrip", &[rt::k(K + 4 /* s */).clone()], &[])?;
        if !rt::eq(&rt::get(&rt::g(n::G_UNIT_FAMILY), &v_unit)?, &v_family) {
            continue 'l25;
        }
        v_figure = { let mut s28 = String::new(); rt::push_str(&mut s28, &rt::method(&v_match, "group", &[V::Int(5)], &[])?); s28.push_str(" "); rt::push_str(&mut s28, &rt::lower(&rt::method(&v_match, "group", &[V::Int(6)], &[])?)?); V::from(s28) };
        if rt::contains(rt::k(K + 22), &v_unit)? {
            v_figure = { let mut s29 = String::new(); rt::push_str(&mut s29, &rt::method(&v_match, "group", &[V::Int(5)], &[])?); s29.push_str("C"); V::from(s29) };
        }
        let _ = rt::method(&v_candidates, "append", &[V::tuple(vec![rt::method(&v_match, "group", &[V::Int(5)], &[])?, rt::lower(&rt::method(&v_match, "group", &[V::Int(6)], &[])?)?, v_figure.clone()])], &[])?;
    }
    return Ok(v_candidates.clone());
}
static SIG__figures_in_answer: rt::Sig = rt::Sig { name: "_figures_in_answer", params: &["said", "family"], positional: 2, vararg: false, kwarg: false };

/// True when two figures are the same one: "12 to 15 minutes" and "12-15 minutes".
pub fn _the_same_figure(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_one = a[0].clone();
    let mut v_other = a[1].clone();
    return Ok(V::Bool(rt::eq(&rt::b(B::re_sub, &[rt::k(K + 23 /* \\D */).clone(), rt::k(K + 0 /*  */).clone(), rt::str(&{ let o31 = v_one.clone(); if rt::truthy(&o31) { o31 } else { rt::k(K + 0 /*  */).clone() } })], &[])?, &rt::b(B::re_sub, &[rt::k(K + 23 /* \\D */).clone(), rt::k(K + 0 /*  */).clone(), rt::str(&{ let o30 = v_other.clone(); if rt::truthy(&o30) { o30 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)));
}
static SIG__the_same_figure: rt::Sig = rt::Sig { name: "_the_same_figure", params: &["one", "other"], positional: 2, vararg: false, kwarg: false };

pub fn _subjects(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    return Ok(V::set({ let mut t32 = rt::Set::default();
    for x33 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 24 /* [a-z]{4,} */).clone(), rt::lower(&rt::str(&{ let o34 = v_said.clone(); if rt::truthy(&o34) { o34 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?)? {
    let v_word = x33;
    if !!rt::contains(&rt::g(n::G_NOT_THE_SUBJECT), &v_word)? { continue; }
    let y32 = v_word.clone();
    rt::set_put(&mut t32, y32)?;
    }
t32 }));
}
static SIG__subjects: rt::Sig = rt::Sig { name: "_subjects", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// True when two answers are about the same thing, so a figure in the second is this dish's.
pub fn _about_the_same_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_one = a[0].clone();
    let mut v_other = a[1].clone();
    return Ok(V::Bool(rt::meets(&self::_subjects(&[v_one.clone()])?, &self::_subjects(&[v_other.clone()])?)?));
}
static SIG__about_the_same_thing: rt::Sig = rt::Sig { name: "_about_the_same_thing", params: &["one", "other"], positional: 2, vararg: false, kwarg: false };

/// (figure, moved) - the figure to hand back, and whether the swap moved it.
///
/// The swap is the last thing the person said, so the newest answer is the answer to it, and the
/// one before is the answer that set the plan going. Where they give the same figure, or the
/// answer to the swap gives none, the plan's figure holds. Where they give different figures about
/// the same thing - "im making rice" then "im using brown rice instead", 10 to 12 minutes against
/// 25 to 30 - the swap did move it, and handing back the new figure while saying "same as before"
/// would have a person cook raw rice. Where the second answer is a card about something else ("im
/// roasting a chicken" / "theres no foil" answered with a dhal) its figure is not this dish's, and
/// the reader says nothing rather than guess.
pub fn _a_figure_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_family = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_answers = V::Undef;
    let mut v_plan = V::Undef;
    let mut v_swapped = V::Undef;
    let mut v_said = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(rt::k(K + 25).clone());
    }
    v_turns = rt::get(&v_memory, rt::k(K + 11 /* turns */))?;
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(rt::k(K + 25).clone());
    }
    v_answers = V::list({ let mut l35: Vec<V> = Vec::new();
    for x36 in rt::iter(&rt::slice(&v_turns, &V::Int(-2), &V::None, &V::None)?)? {
    let v_turn = x36;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l35.push(rt::str(&{ let o37 = rt::get(&v_turn, rt::k(K + 12 /* bot */))?; if rt::truthy(&o37) { o37 } else { rt::k(K + 0 /*  */).clone() } }));
    }
l35 });
    if !rt::truthy(&v_answers) {
        return Ok(rt::k(K + 25).clone());
    }
    v_plan = self::_the_best(&[self::_figures_in_answer(&[rt::index(&v_answers, &V::Int(0))?, v_family.clone()])?, v_family.clone()])?;
    v_swapped = if rt::gt(&V::int(rt::len(&v_answers)?), &V::Int(1))? { self::_the_best(&[self::_figures_in_answer(&[rt::index(&v_answers, &V::Int(1))?, v_family.clone()])?, v_family.clone()])? } else { rt::k(K + 0 /*  */).clone() };
    if !rt::truthy(&v_swapped) {
        return Ok(V::tuple(vec![v_plan.clone(), V::Bool(false)]));
    }
    if !rt::truthy(&v_plan) {
        return Ok(V::tuple(vec![v_swapped.clone(), V::Bool(true)]));
    }
    if rt::truthy(&self::_the_same_figure(&[v_swapped.clone(), v_plan.clone()])?) {
        return Ok(V::tuple(vec![v_plan.clone(), V::Bool(false)]));
    }
    if rt::truthy(&self::_about_the_same_thing(&[rt::index(&v_answers, &V::Int(0))?, rt::index(&v_answers, &V::Int(1))?])?) {
        return Ok(V::tuple(vec![v_swapped.clone(), V::Bool(true)]));
    }
    v_said = if rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict]) { rt::str(&{ let o38 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 26 /* user */))?; if rt::truthy(&o38) { o38 } else { rt::k(K + 0 /*  */).clone() } }) } else { rt::k(K + 0 /*  */).clone() };
    if rt::truthy(&rt::method(&rt::g(n::G_A_METHOD_CHANGE), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::k(K + 25).clone());
    }
    return Ok(V::tuple(vec![v_plan.clone(), V::Bool(false)]));
}
static SIG__a_figure_for: rt::Sig = rt::Sig { name: "_a_figure_for", params: &["memory", "family"], positional: 2, vararg: false, kwarg: false };

/// True when one of the last few lines of theirs swaps something for something else.
pub fn _a_change_was_made(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_said = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_said = V::list({ let mut l39: Vec<V> = Vec::new();
    for x40 in rt::iter(&{ let o41 = rt::get(&v_memory, rt::k(K + 11 /* turns */))?; if rt::truthy(&o41) { o41 } else { V::list(vec![]) } })? {
    let v_turn = x40;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l39.push(rt::str(&{ let o42 = rt::get(&v_turn, rt::k(K + 26 /* user */))?; if rt::truthy(&o42) { o42 } else { rt::k(K + 0 /*  */).clone() } }));
    }
l39 });
    return Ok(V::Bool({ let mut r43 = false;
    'g43: for x44 in rt::iter(&rt::slice(&v_said, &V::Int(-3), &V::None, &V::None)?)? {
    let v_line = x44;
    if rt::truthy(&rt::method(&rt::g(n::G_A_CHANGE), "search", &[v_line.clone()], &[])?) { r43 = true; break 'g43; }
    }
r43 }));
}
static SIG__a_change_was_made: rt::Sig = rt::Sig { name: "_a_change_was_made", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the change the person just made was a size or a quantity.
pub fn _a_change_of_size(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_said = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_said = V::list({ let mut l45: Vec<V> = Vec::new();
    for x46 in rt::iter(&{ let o47 = rt::get(&v_memory, rt::k(K + 11 /* turns */))?; if rt::truthy(&o47) { o47 } else { V::list(vec![]) } })? {
    let v_turn = x46;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l45.push(rt::str(&{ let o48 = rt::get(&v_turn, rt::k(K + 26 /* user */))?; if rt::truthy(&o48) { o48 } else { rt::k(K + 0 /*  */).clone() } }));
    }
l45 });
    return Ok(V::Bool({ let mut r49 = false;
    'g49: for x50 in rt::iter(&rt::slice(&v_said, &V::Int(-3), &V::None, &V::None)?)? {
    let v_line = x50;
    if rt::truthy(&rt::method(&rt::g(n::G_A_SIZE_CHANGE), "search", &[v_line.clone()], &[])?) { r49 = true; break 'g49; }
    }
r49 }));
}
static SIG__a_change_of_size: rt::Sig = rt::Sig { name: "_a_change_of_size", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// (attribute, figure, moved) when the line asks whether a change moves a figure, else None.
///
/// Narrow on purpose: the line has to ask with does/will/would, has to name the attribute with
/// "the"/"my" in front of it, has to be about nothing else, and the chat has to hold a figure for
/// that attribute in one of its own answers. A line about a machine's clock is a setting.
pub fn the_change_asked_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_named = V::Undef;
    let mut v_word = V::Undef;
    let mut v_attribute = V::Undef;
    let mut v_family = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_word_ = V::Undef;
    let mut v_figure = V::Undef;
    let mut v_moved = V::Undef;
    v_line = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::str(&{ let o51 = v_text.clone(); if rt::truthy(&o51) { o51 } else { rt::k(K + 0 /*  */).clone() } }))?, "replace", &[rt::k(K + 6 /* ’ */).clone(), rt::k(K + 7 /* ' */).clone()], &[])?)?], &[])?;
    if (!rt::truthy(&v_line) || rt::gt(&V::int(rt::len(&rt::split(&v_line)?)?), &rt::add(&rt::g(n::G_MOST_WORDS), &V::Int(3))?)?) {
        return Ok(V::None);
    }
    if (!rt::truthy(&rt::method(&rt::g(n::G_CHANGE_ASK), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_SETTING), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&self::_a_change_of_size(&[v_memory.clone()])?) || !rt::truthy(&self::_a_change_was_made(&[v_memory.clone()])?)) {
        return Ok(V::None);
    }
    v_named = rt::method(&rt::g(n::G_ATTRIBUTE_WORDS), "search", &[v_line.clone()], &[])?;
    if !rt::truthy(&v_named) {
        return Ok(V::None);
    }
    v_word = rt::lower(&rt::method(&v_named, "group", &[V::Int(1)], &[])?)?;
    if rt::contains(rt::k(K + 27), &v_word)? {
        let p52_0 = rt::k(K + 21 /* time */).clone();
        let p52_1 = rt::k(K + 21 /* time */).clone();
        v_attribute = p52_0;
        v_family = p52_1;
    } else {
        if rt::contains(rt::k(K + 28), &v_word)? {
            let p53_0 = rt::k(K + 17 /* temperature */).clone();
            let p53_1 = rt::k(K + 17 /* temperature */).clone();
            v_attribute = p53_0;
            v_family = p53_1;
        } else {
            return Ok(V::None);
        }
    }
    v_rest = rt::add(&rt::add(&rt::slice(&v_line, &V::None, &rt::method(&v_named, "start", &[V::Int(1)], &[])?, &V::None)?, rt::k(K + 5 /*   */))?, &rt::slice(&v_line, &rt::method(&v_named, "end", &[V::Int(1)], &[])?, &V::None, &V::None)?)?;
    'l55: for x54 in rt::iter(&rt::split(&v_rest)?)? {
        v_word_ = x54;
        v_word_ = rt::method(&v_word_, "strip", &[rt::k(K + 8 /* .,!?;: */).clone()], &[])?;
        if (!rt::truthy(&v_word_) || rt::contains(&rt::g(n::G_NOTHING_NAMED), &v_word_)? || rt::contains(rt::k(K + 29), &v_word_)?) {
            continue 'l55;
        }
        if rt::contains(rt::k(K + 30), &v_word_)? {
            continue 'l55;
        }
        return Ok(V::None);
    }
    let w56 = self::_a_figure_for(&[v_memory.clone(), v_family.clone()])?;
    let u56 = rt::unpack(&w56, 2)?;
    v_figure = u56[0].clone();
    v_moved = u56[1].clone();
    if !rt::truthy(&v_figure) {
        return Ok(V::None);
    }
    return Ok(V::tuple(vec![v_attribute.clone(), v_figure.clone(), v_moved.clone()]));
}
static SIG_the_change_asked_about: rt::Sig = rt::Sig { name: "the_change_asked_about", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The reply to "does that change the time?" - the chat's own figure, handed back.
pub fn change_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_found = V::Undef;
    let mut v_attribute = V::Undef;
    let mut v_figure = V::Undef;
    let mut v_moved = V::Undef;
    let mut v_line = V::Undef;
    let mut v_pools = V::Undef;
    let mut v_pool = V::Undef;
    v_found = self::the_change_asked_about(&[v_text.clone(), v_memory.clone()])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    let w57 = v_found.clone();
    let u57 = rt::unpack(&w57, 3)?;
    v_attribute = u57[0].clone();
    v_figure = u57[1].clone();
    v_moved = u57[2].clone();
    v_line = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o58 = v_text.clone(); if rt::truthy(&o58) { o58 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    v_pools = if rt::truthy(&v_moved) { rt::g(n::G_CHANGE_REPLIES_MOVED) } else { rt::g(n::G_CHANGE_REPLIES) };
    v_pool = { let o59 = rt::get(&v_pools, &v_attribute)?; if rt::truthy(&o59) { o59 } else { rt::index(&v_pools, rt::k(K + 21 /* time */))? } };
    return Ok(rt::method(&crate::compose::pick(&[v_pool.clone(), v_memory.clone(), v_line.clone()])?, "format", &[], &[("figure", v_figure.clone())])?);
}
static SIG_change_reply: rt::Sig = rt::Sig { name: "change_reply", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The reply to a yes/no about a figure the bot gave, or None for every other line.
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_found = V::Undef;
    let mut v__ = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_reason = V::Undef;
    let mut v_line = V::Undef;
    v_found = self::the_figure_asked_about(&[v_text.clone(), v_memory.clone()])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    let w60 = v_found.clone();
    let u60 = rt::unpack(&w60, 4)?;
    v__ = u60[0].clone();
    v__ = u60[1].clone();
    v_phrase = u60[2].clone();
    v_reason = u60[3].clone();
    v_line = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o61 = v_text.clone(); if rt::truthy(&o61) { o61 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_reason) {
        return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_CONFIRMS), v_memory.clone(), v_line.clone()])?, "format", &[], &[("figure", v_phrase.clone())])?);
    }
    return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_STANDS), v_memory.clone(), v_line.clone()])?, "format", &[], &[("reason", v_reason.clone())])?);
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_UNITS, rt::b(B::frozenset, &[rt::split(rt::k(K + 31))?], &[])?);
    rt::gset(n::G_NUMBERS, { let mut d62 = rt::Dict::default();
    for x63 in rt::iter(&rt::b(B::enumerate, &[rt::split(rt::k(K + 32))?], &[])?)? {
    let u64 = rt::unpack(&x63, 2)?;
    let v_value = u64[0].clone();
    let v_word = u64[1].clone();
    let (a62, b62) = (v_word.clone(), v_value.clone());
    rt::dict_put(&mut d62, a62, b62)?;
    }
V::dict(d62) });
    let w65 = V::Int(2);
    rt::set_index(&rt::g_checked(n::G_NUMBERS, "NUMBERS")?, rt::k(K + 33 /* couple */), w65)?;
    let w66 = V::Int(3);
    rt::set_index(&rt::g_checked(n::G_NUMBERS, "NUMBERS")?, rt::k(K + 34 /* few */), w66)?;
    let w67 = V::Int(1);
    rt::set_index(&rt::g_checked(n::G_NUMBERS, "NUMBERS")?, rt::k(K + 35 /* once */), w67)?;
    let w68 = V::Int(2);
    rt::set_index(&rt::g_checked(n::G_NUMBERS, "NUMBERS")?, rt::k(K + 36 /* twice */), w68)?;
    let w69 = V::Int(3);
    rt::set_index(&rt::g_checked(n::G_NUMBERS, "NUMBERS")?, rt::k(K + 37 /* thrice */), w69)?;
    rt::gset(n::G_FIGURE, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 38 /* \\b(\\d[\\d,]*(?:\\.\\d+)?| */), &rt::method(rt::k(K + 39 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_NUMBERS, "NUMBERS")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?)?, rt::k(K + 40 /* )(?:\\s+( */))?, &rt::method(rt::k(K + 39 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_UNITS, "UNITS")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?)?, rt::k(K + 41 /* )s?\\b)? */))?, &V::Int(2))?);
    rt::gset(n::G_NOTHING_NAMED, rt::b(B::frozenset, &[rt::split(rt::k(K + 42))?], &[])?);
    rt::gset(n::G_QUESTION_OPENING, rt::pattern(rt::k(K + 43), &V::Int(2))?);
    rt::gset(n::G_ASKING, rt::pattern(rt::k(K + 44 /* \\b(?:still|right|correct|true|ok|okay|the same|sure)\\b|\\? */), &V::Int(2))?);
    rt::gset(n::G_MOST_WORDS, V::Int(9));
    rt::gset(n::G_LOOK_BACK, V::Int(5));
    rt::gset(n::G_SHORTEST_REASON, V::Int(6));
    rt::gset(n::G_MOST_REASON_WORDS, V::Int(45));
    rt::gset(n::G_SENTENCE, rt::pattern(rt::k(K + 45 /* (?<=[.!?])\\s+ */), &V::Int(0))?);
    rt::gset(n::G_STANDS, rt::k(K + 46).clone());
    rt::gset(n::G_CONFIRMS, rt::k(K + 47).clone());
    rt::gset(n::G__number, rt::def(&SIG__number, vec![], self::_number));
    rt::gset(n::G__figures, rt::def(&SIG__figures, vec![], self::_figures));
    rt::gset(n::G__names_the_figure, rt::def(&SIG__names_the_figure, vec![], self::_names_the_figure));
    rt::gset(n::G__the_line_asks_about_a_figure_and_elsewhere_nothing, rt::def(&SIG__the_line_asks_about_a_figure_and_elsewhere_nothing, vec![], self::_the_line_asks_about_a_figure_and_elsewhere_nothing));
    rt::gset(n::G__the_chat_gave_it, rt::def(&SIG__the_chat_gave_it, vec![], self::_the_chat_gave_it));
    rt::gset(n::G__the_reason_behind, rt::def(&SIG__the_reason_behind, vec![], self::_the_reason_behind));
    rt::gset(n::G_the_figure_asked_about, rt::def(&SIG_the_figure_asked_about, vec![], self::the_figure_asked_about));
    rt::gset(n::G_CHANGE_ASK, rt::pattern(rt::k(K + 48), &V::Int(2))?);
    rt::gset(n::G_ATTRIBUTES, rt::k(K + 49).clone());
    rt::gset(n::G_ATTRIBUTE_WORDS, rt::pattern(&rt::add(&rt::add(rt::k(K + 50 /* \\b(?:the|my|our|its)\\s+( */), &rt::method(rt::k(K + 39 /* | */), "join", &[rt::g_checked(n::G_ATTRIBUTES, "ATTRIBUTES")?], &[])?)?, rt::k(K + 51 /* |cooking time|oven time|time)\\b */))?, &V::Int(2))?);
    rt::gset(n::G_A_SETTING, rt::pattern(rt::k(K + 52), &V::Int(2))?);
    rt::gset(n::G_FIGURED, rt::pattern(rt::k(K + 53), &V::Int(2))?);
    rt::gset(n::G_UNIT_FAMILY, rt::k(K + 54).clone());
    rt::gset(n::G_CHANGE_REPLIES, rt::k(K + 55).clone());
    rt::gset(n::G_CHANGE_REPLIES_MOVED, rt::k(K + 56).clone());
    rt::gset(n::G__in_minutes, rt::def(&SIG__in_minutes, vec![], self::_in_minutes));
    rt::gset(n::G__the_best, rt::def(&SIG__the_best, vec![], self::_the_best));
    rt::gset(n::G__figures_in_answer, rt::def(&SIG__figures_in_answer, vec![], self::_figures_in_answer));
    rt::gset(n::G__the_same_figure, rt::def(&SIG__the_same_figure, vec![], self::_the_same_figure));
    rt::gset(n::G_NOT_THE_SUBJECT, rt::b(B::frozenset, &[rt::split(rt::k(K + 57))?], &[])?);
    rt::gset(n::G__subjects, rt::def(&SIG__subjects, vec![], self::_subjects));
    rt::gset(n::G__about_the_same_thing, rt::def(&SIG__about_the_same_thing, vec![], self::_about_the_same_thing));
    rt::gset(n::G_A_METHOD_CHANGE, rt::pattern(rt::k(K + 58), &V::Int(2))?);
    rt::gset(n::G__a_figure_for, rt::def(&SIG__a_figure_for, vec![], self::_a_figure_for));
    rt::gset(n::G_A_CHANGE, rt::pattern(rt::k(K + 59), &V::Int(2))?);
    rt::gset(n::G__a_change_was_made, rt::def(&SIG__a_change_was_made, vec![], self::_a_change_was_made));
    rt::gset(n::G_QUANTITY, rt::k(K + 60).clone());
    rt::gset(n::G_WHOSE, rt::k(K + 61).clone());
    rt::gset(n::G_A_SIZE_CHANGE, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 62), &rt::g_checked(n::G_WHOSE, "WHOSE")?)?, rt::k(K + 63 /* \\b|\\bfor\\s+ */))?, &rt::g_checked(n::G_QUANTITY, "QUANTITY")?)?, rt::k(K + 64 /* \\b|\\bfor\\s+(?:\\w+\\s+)? */))?, &rt::g_checked(n::G_WHOSE, "WHOSE")?)?, rt::k(K + 65 /* \\b|\\b(?:feed|feeding|cooking for)\\s+(?: */))?, &rt::g_checked(n::G_QUANTITY, "QUANTITY")?)?, rt::k(K + 39 /* | */))?, &rt::g_checked(n::G_WHOSE, "WHOSE")?)?, rt::k(K + 66 /* )\\b|\\b */))?, &rt::g_checked(n::G_QUANTITY, "QUANTITY")?)?, rt::k(K + 67 /* \\s* */))?, &rt::g_checked(n::G_WHOSE, "WHOSE")?)?, rt::k(K + 68))?, &V::Int(2))?);
    rt::gset(n::G__a_change_of_size, rt::def(&SIG__a_change_of_size, vec![], self::_a_change_of_size));
    rt::gset(n::G_the_change_asked_about, rt::def(&SIG_the_change_asked_about, vec![], self::the_change_asked_about));
    rt::gset(n::G_change_reply, rt::def(&SIG_change_reply, vec![], self::change_reply));
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![], self::reply_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
