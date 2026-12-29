//! Generated from `bot/memory/resize.py` by tools/py2rs.py.
//!
//! A follow-up that only changes a figure: the same question, with the new figure in it.
//!
//! "how long do i cook a 2kg chicken for" ... "what about a 3kg one" is one question asked twice.
//! The ask is the same and only the weight has changed, but read on its own the second line names
//! nothing ("a 3kg one"), so no entry fits it and the bot shrugs at a question it has just answered
//! in full for the smaller bird. Said again with the figure the earlier line had and the new one in
//! its place, it reaches the same entry, and the knowledge base works the new weight out from its
//! own rule ("20 minutes per 500g plus 20").
//!
//! A headcount works the same way: "how much rice for 4 people" then "actually only 3 people" is
//! that question for three, and the portion answer gives 225 g rather than the 300 g for four it
//! had just given. The count is a figure of the same kind as the weight, and the one people correct
//! most often.
//!
//! Only a line that names a figure of its own is rewritten, only when the earlier line named a
//! figure of the same kind, and only when nothing else the line says is a subject of its own. The
//! rewritten line still has to reach an entry, which is the caller's check: this module offers a
//! reading, it does not answer.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 369;
const K: u32 = 61517;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 28534;
    pub const G_QUANTITY: u32 = 28535;
    pub const G_COUNT: u32 = 28536;
    pub const G_HEADCOUNT: u32 = 28537;
    pub const G_ONLY_A_COUNT: u32 = 28538;
    pub const G__A_PORTION_ASK: u32 = 28539;
    pub const G_RATE: u32 = 28540;
    pub const G_RATE_UNIT: u32 = 28541;
    pub const G_ONLY_A_RATE: u32 = 28542;
    pub const G_A_REPLACEMENT: u32 = 28543;
    pub const G_SOMEONE_OUT: u32 = 28544;
    pub const G_SOME_OF_THEM: u32 = 28545;
    pub const G_STILL_AT_THE_TABLE: u32 = 28546;
    pub const G__GROUP: u32 = 28547;
    pub const G__TWO_COUNTS: u32 = 28548;
    pub const G__WORD_VALUE: u32 = 28549;
    pub const G_FAMILY: u32 = 28550;
    pub const G_quantity: u32 = 28551;
    pub const G__earlier_lines: u32 = 28552;
    pub const G_rate: u32 = 28553;
    pub const G_AIMS_AT_A_FIGURE: u32 = 28554;
    pub const G_A_CORRECTION: u32 = 28555;
    pub const G__a_bare_rate: u32 = 28556;
    pub const G__with_a_new_rate: u32 = 28557;
    pub const G__value: u32 = 28558;
    pub const G_headcount: u32 = 28559;
    pub const G__a_question: u32 = 28560;
    pub const G__the_ones_left: u32 = 28561;
    pub const G__with_a_new_table: u32 = 28562;
    pub const G__with_a_new_weight: u32 = 28563;
    pub const G_rewritten: u32 = 28564;
}


/// The figure in a line and what it is a figure of: "a 3kg one" -> (3.0, "kg", span).
pub fn quantity(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    let mut v_value = V::Undef;
    let mut v_unit = V::Undef;
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    v_found = rt::method(&rt::g(n::G_QUANTITY), "search", &[v_said.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    let r2: Result<(), rt::Exc> = 't2: {
        v_value = rt::tr!('t2, rt::b(B::float, &[rt::tr!('t2, rt::method(&v_found, "group", &[V::Int(1)], &[]))], &[]));
        Ok(())
    };
    if let Err(e2) = r2 {
        if e2.is(&[rt::Kind::ValueError]) {
            return Ok(V::None);
        } else
        {
        return Err(e2);
        }
    }
    v_unit = rt::method(&v_found, "group", &[V::Int(2)], &[])?;
    return Ok(V::tuple(vec![v_value.clone(), v_unit.clone(), rt::method(&v_found, "span", &[], &[])?, rt::method(&rt::g(n::G_FAMILY), "get", &[v_unit.clone(), rt::k(K + 1 /*  */).clone()], &[])?]));
}
static SIG_quantity: rt::Sig = rt::Sig { name: "quantity", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The person's own lines before this one, newest first.
pub fn _earlier_lines(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_n = a[1].clone();
    let mut v_lines = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let _ = rt::import_from(crate::memory::ID, "recent")?;
    v_lines = V::list(vec![]);
    'l4: for x3 in rt::iter(&crate::memory::recent(&[v_memory.clone(), rt::add(&v_n, &V::Int(1))?])?)? {
        v_turn = x3;
        v_said = { let o5 = if rt::isa(&v_turn, &[B::dict]) { rt::get(&v_turn, rt::k(K + 2 /* user */))? } else { rt::k(K + 1 /*  */).clone() }; if rt::truthy(&o5) { o5 } else { rt::k(K + 1 /*  */).clone() } };
        v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&v_said))?], &[])?;
        if rt::truthy(&v_said) {
            let _ = rt::method(&v_lines, "append", &[v_said.clone()], &[])?;
        }
    }
    return Ok(rt::slice(&v_lines, &V::None, &v_n, &V::None)?);
}
static SIG__earlier_lines: rt::Sig = rt::Sig { name: "_earlier_lines", params: &["memory", "n"], positional: 2, vararg: false, kwarg: false };

/// The money a line puts by each period: "50 a month" -> (50.0, "month", span, "rate").
pub fn rate(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    let mut v_value = V::Undef;
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o6 = v_text.clone(); if rt::truthy(&o6) { o6 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    v_found = rt::method(&rt::g(n::G_RATE), "search", &[v_said.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    let r7: Result<(), rt::Exc> = 't7: {
        v_value = rt::tr!('t7, rt::b(B::float, &[rt::tr!('t7, rt::method(&rt::tr!('t7, rt::method(&v_found, "group", &[V::Int(1)], &[])), "replace", &[rt::k(K + 3 /* , */).clone(), rt::k(K + 1 /*  */).clone()], &[]))], &[]));
        Ok(())
    };
    if let Err(e7) = r7 {
        if e7.is(&[rt::Kind::ValueError]) {
            return Ok(V::None);
        } else
        {
        return Err(e7);
        }
    }
    return Ok(V::tuple(vec![v_value.clone(), rt::method(&v_found, "group", &[V::Int(3)], &[])?, rt::method(&v_found, "span", &[], &[])?, rt::k(K + 4 /* rate */).clone()]));
}
static SIG_rate: rt::Sig = rt::Sig { name: "rate", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The figure in a line that says nothing but a new figure: "what if i do 100" -> 100.0.
///
/// Allowed only when every other word is a frame word ("what if", "make it", "say"), so a figure
/// with a subject of its own ("100 calories a day", "20 press ups") is left alone. What the
/// figure is a figure of comes from the earlier line, which is where a correction points.
pub fn _a_bare_rate(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    let mut v_others = V::Undef;
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o8 = v_text.clone(); if rt::truthy(&o8) { o8 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_said) || rt::gt(&V::int(rt::len(&rt::split(&v_said)?)?), &V::Int(8))?) {
        return Ok(V::None);
    }
    v_found = rt::b(B::re_search, &[rt::k(K + 5 /* (?<![\\w.])£?(\\d[\\d,]*(?:\\.\\d+)?)\\s*(?:pounds?|quid)? */).clone(), v_said.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    v_others = V::list({ let mut l9: Vec<V> = Vec::new();
    for x10 in rt::iter(&rt::split(&v_said)?)? {
    let v_w = x10;
    l9.push(rt::method(&v_w, "strip", &[rt::k(K + 6 /* .,!?;:\"' */).clone()], &[])?);
    }
l9 });
    v_others = V::list({ let mut l11: Vec<V> = Vec::new();
    for x12 in rt::iter(&v_others)? {
    let v_w = x12;
    if !(rt::truthy(&v_w) && !rt::contains(&rt::g(n::G_ONLY_A_RATE), &v_w)?) { continue; }
    l11.push(v_w.clone());
    }
l11 });
    if !rt::eq(&v_others, &V::list(vec![rt::strip(&rt::method(&v_found, "group", &[V::Int(0)], &[])?)?])) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_AIMS_AT_A_FIGURE), "search", &[v_said.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_A_CORRECTION), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    let r13: Result<(), rt::Exc> = 't13: {
        return Ok(rt::tr!('t13, rt::b(B::float, &[rt::tr!('t13, rt::method(&rt::tr!('t13, rt::method(&v_found, "group", &[V::Int(1)], &[])), "replace", &[rt::k(K + 3 /* , */).clone(), rt::k(K + 1 /*  */).clone()], &[]))], &[])));
        Ok(())
    };
    if let Err(e13) = r13 {
        if e13.is(&[rt::Kind::ValueError]) {
            return Ok(V::None);
        } else
        {
        return Err(e13);
        }
    }
    unreachable!();
}
static SIG__a_bare_rate: rt::Sig = rt::Sig { name: "_a_bare_rate", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The earlier line's rate swapped for this one, or None.
///
/// "i can put away 50 a month" then "what if i do 100" is that line with a new rate in it: the
/// goal is the same one, and the money entry works out how long it takes at 100. The period is
/// the new line's own when it names one ("what about 200 a week") and the earlier line's when it
/// does not, because that is where a bare figure gets its meaning. A line with no rate in the
/// chat before it is not a corrected rate.
pub fn _with_a_new_rate(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_value = a[1].clone();
    let mut v_unit = a[2].clone();
    let mut v_memory = a[3].clone();
    let mut v_earlier = V::Undef;
    let mut v_there = V::Undef;
    let mut v_period = V::Undef;
    let mut v_start = V::Undef;
    let mut v_end = V::Undef;
    let mut v_low = V::Undef;
    let mut v_candidate = V::Undef;
    'l15: for x14 in rt::iter(&self::_earlier_lines(&[v_memory.clone(), V::Int(4)])?)? {
        v_earlier = x14;
        v_there = self::rate(&[v_earlier.clone()])?;
        if (rt::is_none(&v_there) || (rt::is_none(&v_unit) && rt::eq(&rt::index(&v_there, &V::Int(0))?, &v_value))) {
            continue 'l15;
        }
        v_period = { let o16 = v_unit.clone(); if rt::truthy(&o16) { o16 } else { rt::index(&v_there, &V::Int(1))? } };
        let w17 = rt::index(&v_there, &V::Int(2))?;
        let u17 = rt::unpack(&w17, 2)?;
        v_start = u17[0].clone();
        v_end = u17[1].clone();
        v_low = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&v_earlier)?)?], &[])?;
        v_candidate = rt::strip(&rt::add(&rt::add(&rt::add(&rt::slice(&v_low, &V::None, &v_start, &V::None)?, &rt::rem(rt::k(K + 7 /* %g  */), &v_value)?)?, &rt::index(&rt::g(n::G_RATE_UNIT), &v_period)?)?, &rt::slice(&v_low, &v_end, &V::None, &V::None)?)?)?;
        if !rt::eq(&v_candidate, &rt::lower(&v_said)?) {
            return Ok(v_candidate.clone());
        }
    }
    return Ok(V::None);
}
static SIG__with_a_new_rate: rt::Sig = rt::Sig { name: "_with_a_new_rate", params: &["said", "value", "unit", "memory"], positional: 4, vararg: false, kwarg: false };

/// The number a word or a figure stands for: "three" and "3" are both 3.
pub fn _value(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_raw = a[0].clone();
    v_raw = rt::lower(&rt::strip(&rt::str(&{ let o18 = v_raw.clone(); if rt::truthy(&o18) { o18 } else { rt::k(K + 1 /*  */).clone() } }))?)?;
    if rt::truthy(&rt::method(&v_raw, "isdigit", &[], &[])?) {
        return Ok(rt::b(B::int, &[v_raw.clone()], &[])?);
    }
    return Ok(rt::get(&rt::g(n::G__WORD_VALUE), &v_raw)?);
}
static SIG__value: rt::Sig = rt::Sig { name: "_value", params: &["raw"], positional: 1, vararg: false, kwarg: false };

/// The number of people a line gives and where it stands: "only 3 people" -> (3, 5, 6).
///
/// A figure counts as a headcount when the line says what it counts ("3 people", "two of us",
/// "4 guests"), or when the line is nothing but a new figure for the table already on the table
/// ("make it for 3", "3 instead", "we're 6 now"): the earlier line is where the number of
/// people comes from, and a person correcting it says the new number on its own. A bare figure
/// in a line with any other subject is left alone, because nothing says what it counts.
pub fn headcount(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_groups = V::Undef;
    let mut v_total = V::Undef;
    let mut v_more = V::Undef;
    let mut v_found = V::Undef;
    let mut v_value = V::Undef;
    let mut v_number = V::Undef;
    let mut v_others = V::Undef;
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o19 = v_text.clone(); if rt::truthy(&o19) { o19 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    v_groups = rt::b(B::list, &[rt::method(&rt::g(n::G__TWO_COUNTS), "finditer", &[v_said.clone()], &[])?], &[])?;
    if rt::gt(&V::int(rt::len(&v_groups)?), &V::Int(1))? {
        v_total = { let o20 = self::_value(&[rt::method(&rt::index(&v_groups, &V::Int(0))?, "group", &[V::Int(1)], &[])?])?; if rt::truthy(&o20) { o20 } else { V::Int(0) } };
        'l22: for x21 in rt::iter(&rt::slice(&v_groups, &V::Int(1), &V::None, &V::None)?)? {
            v_more = x21;
            let z23 = { let o24 = self::_value(&[rt::method(&v_more, "group", &[V::Int(1)], &[])?])?; if rt::truthy(&o24) { o24 } else { V::Int(0) } };
            rt::iadd(&mut v_total, &z23)?;
        }
        if rt::truthy(&v_total) {
            return Ok(V::tuple(vec![v_total.clone(), rt::method(&rt::index(&v_groups, &V::Int(0))?, "start", &[V::Int(1)], &[])?, rt::method(&rt::index(&v_groups, &V::Int(-1))?, "end", &[V::Int(1)], &[])?]));
        }
    }
    v_found = rt::method(&rt::g(n::G_HEADCOUNT), "search", &[v_said.clone()], &[])?;
    if rt::truthy(&v_found) {
        v_value = self::_value(&[rt::method(&v_found, "group", &[V::Int(1)], &[])?])?;
        return Ok(if rt::truthy(&v_value) { V::tuple(vec![v_value.clone(), rt::method(&v_found, "start", &[V::Int(1)], &[])?, rt::method(&v_found, "end", &[V::Int(1)], &[])?]) } else { V::None });
    }
    if rt::gt(&V::int(rt::len(&rt::split(&v_said)?)?), &V::Int(6))? {
        return Ok(V::None);
    }
    v_number = rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 8 /* (?<![\\w.])( */), &rt::g(n::G_COUNT))?, rt::k(K + 9 /* )\\b */))?, v_said.clone()], &[])?;
    if !rt::truthy(&v_number) {
        return Ok(V::None);
    }
    v_others = V::list({ let mut l25: Vec<V> = Vec::new();
    for x26 in rt::iter(&rt::split(&v_said)?)? {
    let v_w = x26;
    l25.push(rt::method(&v_w, "strip", &[rt::k(K + 6 /* .,!?;:\"' */).clone()], &[])?);
    }
l25 });
    v_others = V::list({ let mut l27: Vec<V> = Vec::new();
    for x28 in rt::iter(&v_others)? {
    let v_w = x28;
    if !(rt::truthy(&v_w) && !rt::contains(&rt::g(n::G_ONLY_A_COUNT), &v_w)?) { continue; }
    l27.push(v_w.clone());
    }
l27 });
    if !rt::eq(&V::int(rt::len(&v_others)?), &V::Int(1)) {
        return Ok(V::None);
    }
    v_value = self::_value(&[rt::method(&v_number, "group", &[V::Int(1)], &[])?])?;
    return Ok(if rt::truthy(&v_value) { V::tuple(vec![v_value.clone(), rt::method(&v_number, "start", &[V::Int(1)], &[])?, rt::method(&v_number, "end", &[V::Int(1)], &[])?]) } else { V::None });
}
static SIG_headcount: rt::Sig = rt::Sig { name: "headcount", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether the earlier line asked something, so the rewrite is an answer rather than a fact.
pub fn _a_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_earlier = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o29 = v_earlier.clone(); if rt::truthy(&o29) { o29 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    return Ok(V::Bool((rt::truthy(&rt::b(B::re_search, &[rt::k(K + 10 /* \\b(?:how|what|which)\\b */).clone(), v_said.clone()], &[])?) || rt::truthy(&rt::method(&v_said, "endswith", &[rt::k(K + 11 /* ? */).clone()], &[])?))));
}
static SIG__a_question: rt::Sig = rt::Sig { name: "_a_question", params: &["earlier"], positional: 1, vararg: false, kwarg: false };

/// The table with the people who are out taken off it, or None when there is no table.
///
/// "one of them isnt coming" after a question for eight is that question for seven: the figure
/// in the line is how many are out, not the new total. Nothing is returned when no earlier line
/// names a table, and nothing when the sum leaves nobody, because a portion for one person is
/// worse than leaving the earlier answer alone.
pub fn _the_ones_left(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_earlier = V::Undef;
    let mut v_there = V::Undef;
    let mut v_left = V::Undef;
    'l31: for x30 in rt::iter(&self::_earlier_lines(&[v_memory.clone(), V::Int(4)])?)? {
        v_earlier = x30;
        v_there = self::headcount(&[v_earlier.clone()])?;
        if rt::is_none(&v_there) {
            continue 'l31;
        }
        v_left = rt::sub(&rt::index(&v_there, &V::Int(0))?, &v_value)?;
        return Ok(if rt::ge(&v_left, &V::Int(1))? { v_left.clone() } else { V::None });
    }
    return Ok(V::None);
}
static SIG__the_ones_left: rt::Sig = rt::Sig { name: "_the_ones_left", params: &["value", "memory"], positional: 2, vararg: false, kwarg: false };

/// The portion question on the table, asked for a new number of people, or None.
///
/// "how much rice for 4 people" then "actually only 3 people" is that question for three, and
/// the portion tables work out the new total from their own per-person figure. The earlier line
/// has to be a question and has to name the table, so a count in a statement is not read as one
/// ("we are 4 people" then "make it 6" is not a portion ask).
pub fn _with_a_new_table(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_value = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_earlier = V::Undef;
    let mut v_there = V::Undef;
    let mut v_low = V::Undef;
    let mut v_candidate = V::Undef;
    let mut v_earlier_ask = V::Undef;
    'l33: for x32 in rt::iter(&self::_earlier_lines(&[v_memory.clone(), V::Int(4)])?)? {
        v_earlier = x32;
        if !rt::truthy(&self::_a_question(&[v_earlier.clone()])?) {
            continue 'l33;
        }
        v_there = self::headcount(&[v_earlier.clone()])?;
        if (rt::is_none(&v_there) || rt::eq(&rt::index(&v_there, &V::Int(0))?, &v_value)) {
            continue 'l33;
        }
        v_low = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&v_earlier)?)?], &[])?;
        v_candidate = rt::strip(&rt::add(&rt::add(&rt::slice(&v_low, &V::None, &rt::index(&v_there, &V::Int(1))?, &V::None)?, &rt::str(&v_value))?, &rt::slice(&v_low, &rt::index(&v_there, &V::Int(2))?, &V::None, &V::None)?)?)?;
        if !rt::eq(&v_candidate, &rt::lower(&v_said)?) {
            return Ok(v_candidate.clone());
        }
    }
    v_earlier_ask = 'n34: {     for x35 in rt::iter(&self::_earlier_lines(&[v_memory.clone(), V::Int(4)])?)? {
    let v_line = x35;
    if !(rt::truthy(&self::_a_question(&[v_line.clone()])?) && rt::truthy(&rt::method(&rt::g(n::G__A_PORTION_ASK), "search", &[rt::lower(&v_line)?], &[])?) && rt::is_none(&self::headcount(&[v_line.clone()])?)) { continue; }
    break 'n34 v_line.clone();
    }
V::None };
    if rt::truthy(&v_earlier_ask) {
        return Ok(rt::rem(rt::k(K + 12 /* %s for %d people */), &V::tuple(vec![rt::method(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&v_earlier_ask)?)?], &[])?, "rstrip", &[rt::k(K + 13 /* ?.  */).clone()], &[])?, v_value.clone()]))?);
    }
    return Ok(V::None);
}
static SIG__with_a_new_table: rt::Sig = rt::Sig { name: "_with_a_new_table", params: &["said", "value", "memory"], positional: 3, vararg: false, kwarg: false };

/// The earlier question with its figure swapped for this one, or None.
///
/// The figure carries its unit when the line gives one ("what about a 3kg one") and takes the
/// earlier line's unit when it does not ("make it 3" after "how long do i cook a 2kg chicken
/// for"): the earlier question is where the number gets its meaning. A figure of another kind
/// (litres after a weight) is not the same question, and the same figure again is no change.
pub fn _with_a_new_weight(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_value = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_now = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_family = V::Undef;
    let mut v__span = V::Undef;
    let mut v_earlier = V::Undef;
    let mut v_there = V::Undef;
    let mut v_start = V::Undef;
    let mut v_end = V::Undef;
    let mut v_low = V::Undef;
    let mut v_candidate = V::Undef;
    v_now = self::quantity(&[v_said.clone()])?;
    v_unit = V::None;
    v_family = V::None;
    if !rt::is_none(&v_now) {
        let w36 = v_now.clone();
        let u36 = rt::unpack(&w36, 4)?;
        v_value = u36[0].clone();
        v_unit = u36[1].clone();
        v__span = u36[2].clone();
        v_family = u36[3].clone();
    }
    'l38: for x37 in rt::iter(&self::_earlier_lines(&[v_memory.clone(), V::Int(4)])?)? {
        v_earlier = x37;
        v_there = self::quantity(&[v_earlier.clone()])?;
        if (rt::is_none(&v_there) || rt::eq(&rt::index(&v_there, &V::Int(0))?, &v_value)) {
            continue 'l38;
        }
        if rt::is_none(&v_unit) {
            if !rt::truthy(&self::_a_question(&[v_earlier.clone()])?) {
                continue 'l38;
            }
            let p39_0 = rt::index(&v_there, &V::Int(1))?;
            let p39_1 = rt::index(&v_there, &V::Int(3))?;
            v_unit = p39_0;
            v_family = p39_1;
        } else {
            if !rt::eq(&rt::index(&v_there, &V::Int(3))?, &v_family) {
                continue 'l38;
            }
        }
        let w40 = rt::index(&v_there, &V::Int(2))?;
        let u40 = rt::unpack(&w40, 2)?;
        v_start = u40[0].clone();
        v_end = u40[1].clone();
        v_low = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&v_earlier)?)?], &[])?;
        v_candidate = rt::strip(&rt::add(&rt::add(&rt::add(&rt::slice(&v_low, &V::None, &v_start, &V::None)?, &rt::rem(rt::k(K + 14 /* %g */), &v_value)?)?, &v_unit)?, &rt::slice(&v_low, &v_end, &V::None, &V::None)?)?)?;
        if !rt::eq(&v_candidate, &rt::lower(&v_said)?) {
            return Ok(v_candidate.clone());
        }
    }
    return Ok(V::None);
}
static SIG__with_a_new_weight: rt::Sig = rt::Sig { name: "_with_a_new_weight", params: &["said", "value", "memory"], positional: 3, vararg: false, kwarg: false };

/// The line read with the earlier line's figure swapped for this one, or None.
///
/// "what about a 3kg one" after "how long do i cook a 2kg chicken for" is read as "how long do
/// i cook a 3kg chicken for". A line whose figure is the same as the earlier one is no change,
/// and a figure of another kind (litres after a weight) is not the same question.
pub fn rewritten(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_now = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_resized = V::Undef;
    let mut v_table = V::Undef;
    let mut v_value = V::Undef;
    let mut v_left = V::Undef;
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o41 = v_text.clone(); if rt::truthy(&o41) { o41 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    if (!rt::truthy(&v_said) || rt::gt(&V::int(rt::len(&rt::split(&v_said)?)?), &V::Int(10))?) {
        return Ok(V::None);
    }
    v_now = self::rate(&[v_said.clone()])?;
    if !rt::is_none(&v_now) {
        return Ok(self::_with_a_new_rate(&[v_said.clone(), rt::index(&v_now, &V::Int(0))?, rt::index(&v_now, &V::Int(1))?, v_memory.clone()])?);
    }
    v_bare = self::_a_bare_rate(&[v_said.clone()])?;
    if !rt::is_none(&v_bare) {
        v_resized = self::_with_a_new_rate(&[v_said.clone(), v_bare.clone(), V::None, v_memory.clone()])?;
        if rt::truthy(&v_resized) {
            return Ok(v_resized.clone());
        }
    }
    if !rt::is_none(&self::quantity(&[v_said.clone()])?) {
        return Ok(self::_with_a_new_weight(&[v_said.clone(), V::None, v_memory.clone()])?);
    }
    v_table = self::headcount(&[v_said.clone()])?;
    if !rt::is_none(&v_table) {
        v_value = rt::index(&v_table, &V::Int(0))?;
        if rt::truthy(&rt::method(&rt::g(n::G_SOMEONE_OUT), "search", &[v_said.clone()], &[])?) {
            v_left = self::_the_ones_left(&[v_value.clone(), v_memory.clone()])?;
            return Ok(if rt::truthy(&v_left) { self::_with_a_new_table(&[v_said.clone(), v_left.clone(), v_memory.clone()])? } else { V::None });
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_SOME_OF_THEM), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_STILL_AT_THE_TABLE), "search", &[v_said.clone()], &[])?)) {
            return Ok(V::None);
        }
        if rt::truthy(&rt::method(&rt::g(n::G_HEADCOUNT), "search", &[rt::lower(&v_said)?], &[])?) {
            return Ok(self::_with_a_new_table(&[v_said.clone(), v_value.clone(), v_memory.clone()])?);
        }
        if !rt::truthy(&rt::method(&rt::g(n::G_A_REPLACEMENT), "search", &[v_said.clone()], &[])?) {
            return Ok(V::None);
        }
        return Ok({ let o43 = self::_with_a_new_table(&[v_said.clone(), v_value.clone(), v_memory.clone()])?; if rt::truthy(&o43) { o43 } else { { let o42 = self::_with_a_new_weight(&[v_said.clone(), v_value.clone(), v_memory.clone()])?; if rt::truthy(&o42) { o42 } else { self::_with_a_new_rate(&[v_said.clone(), v_value.clone(), V::None, v_memory.clone()])? } } } });
    }
    return Ok(V::None);
}
static SIG_rewritten: rt::Sig = rt::Sig { name: "rewritten", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_QUANTITY, rt::pattern(rt::k(K + 15), &V::Int(2))?);
    rt::gset(n::G_COUNT, rt::k(K + 16).clone());
    rt::gset(n::G_HEADCOUNT, rt::pattern(&rt::add(&rt::add(rt::k(K + 8 /* (?<![\\w.])( */), &rt::g_checked(n::G_COUNT, "COUNT")?)?, rt::k(K + 17))?, &V::Int(2))?);
    rt::gset(n::G_ONLY_A_COUNT, rt::b(B::frozenset, &[rt::split(rt::k(K + 18))?], &[])?);
    rt::gset(n::G__A_PORTION_ASK, rt::pattern(rt::k(K + 19 /* \\bhow (?:much|many)\\b */), &V::Int(2))?);
    rt::gset(n::G_RATE, rt::pattern(rt::k(K + 20), &V::Int(2))?);
    rt::gset(n::G_RATE_UNIT, rt::k(K + 21).clone());
    rt::gset(n::G_ONLY_A_RATE, rt::b(B::frozenset, &[rt::split(rt::k(K + 22))?], &[])?);
    rt::gset(n::G_A_REPLACEMENT, rt::pattern(rt::k(K + 23), &V::Int(2))?);
    rt::gset(n::G_SOMEONE_OUT, rt::pattern(rt::k(K + 24), &V::Int(2))?);
    rt::gset(n::G_SOME_OF_THEM, rt::pattern(rt::k(K + 25), &V::Int(2))?);
    rt::gset(n::G_STILL_AT_THE_TABLE, rt::pattern(rt::k(K + 26), &V::Int(2))?);
    rt::gset(n::G__GROUP, rt::k(K + 27).clone());
    rt::gset(n::G__TWO_COUNTS, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 8 /* (?<![\\w.])( */), &rt::g_checked(n::G_COUNT, "COUNT")?)?, rt::k(K + 28 /* )\\s+ */))?, &rt::g_checked(n::G__GROUP, "_GROUP")?)?, rt::k(K + 1 /*  */))?, &V::Int(2))?);
    rt::gset(n::G__WORD_VALUE, rt::k(K + 29).clone());
    rt::gset(n::G_FAMILY, rt::k(K + 30).clone());
    rt::gset(n::G_quantity, rt::def(&SIG_quantity, vec![], self::quantity));
    rt::gset(n::G__earlier_lines, rt::def(&SIG__earlier_lines, vec![V::Undef, V::Int(4)], self::_earlier_lines));
    rt::gset(n::G_rate, rt::def(&SIG_rate, vec![], self::rate));
    rt::gset(n::G_AIMS_AT_A_FIGURE, rt::pattern(rt::k(K + 31 /* \\b(?:want|wants|need|needs|save|saving|target|aim|aiming)\\b */), &V::Int(2))?);
    rt::gset(n::G_A_CORRECTION, rt::pattern(rt::k(K + 32 /* \\b(?:actually|instead|rather|only|just)\\b */), &V::Int(2))?);
    rt::gset(n::G__a_bare_rate, rt::def(&SIG__a_bare_rate, vec![], self::_a_bare_rate));
    rt::gset(n::G__with_a_new_rate, rt::def(&SIG__with_a_new_rate, vec![], self::_with_a_new_rate));
    rt::gset(n::G__value, rt::def(&SIG__value, vec![], self::_value));
    rt::gset(n::G_headcount, rt::def(&SIG_headcount, vec![], self::headcount));
    rt::gset(n::G__a_question, rt::def(&SIG__a_question, vec![], self::_a_question));
    rt::gset(n::G__the_ones_left, rt::def(&SIG__the_ones_left, vec![], self::_the_ones_left));
    rt::gset(n::G__with_a_new_table, rt::def(&SIG__with_a_new_table, vec![], self::_with_a_new_table));
    rt::gset(n::G__with_a_new_weight, rt::def(&SIG__with_a_new_weight, vec![], self::_with_a_new_weight));
    rt::gset(n::G_rewritten, rt::def(&SIG_rewritten, vec![], self::rewritten));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
