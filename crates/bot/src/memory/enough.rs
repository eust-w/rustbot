//! Generated from `bot/memory/enough.py` by tools/py2rs.py.
//!
//! Whether the answer already on the table is the amount the person asked about.
//!
//! "is that enough", "how much more do i need", "is 300 too much" - the figure in the answer and the
//! figure the person said have to be put side by side before anything can be said about them, and the
//! units have to match (a week of something is not a month of it). No other reader in the store needs
//! any of it: `enough_reply` is the whole surface, and it returns None for every other line.
//!
//! Moved out of `memory_store` whole, constants and all, because that file is over the 1 MB the Hub
//! will accept in a pull request: see `bot/memory/times.py` for the first move of this kind.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 315;
const K: u32 = 57110;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 25153;
    pub const G_units: u32 = 25154;
    pub const G__spoken_as_numbers: u32 = 25155;
    pub const G_NUMBER_WORDS: u32 = 25156;
    pub const G__AMOUNTS: u32 = 25157;
    pub const G__AMOUNT_WORDS: u32 = 25158;
    pub const G__COUNT_WORD: u32 = 25159;
    pub const G__CONVERT: u32 = 25160;
    pub const G__UNIT_SAID: u32 = 25161;
    pub const G__WEEKLY: u32 = 25162;
    pub const G_ENOUGH_ASK: u32 = 25163;
    pub const G_HOW_MORE: u32 = 25164;
    pub const G__A_DOCTOR: u32 = 25165;
    pub const G__A_LIMIT: u32 = 25166;
    pub const G__A_TEMPERATURE: u32 = 25167;
    pub const G__a_value: u32 = 25168;
    pub const G__amount_family: u32 = 25169;
    pub const G__HOURS_AND_MINUTES: u32 = 25170;
    pub const G__A_PERIOD: u32 = 25171;
    pub const G__period_after: u32 = 25172;
    pub const G__a_period_near: u32 = 25173;
    pub const G__the_period_of_the_answer: u32 = 25174;
    pub const G__the_periods_the_answer_says: u32 = 25175;
    pub const G__periods_disagree: u32 = 25176;
    pub const G__TOO_FAR_ABOVE: u32 = 25177;
    pub const G__TOO_FAR_BELOW: u32 = 25178;
    pub const G__too_far_to_compare: u32 = 25179;
    pub const G__amounts: u32 = 25180;
    pub const G__target: u32 = 25181;
    pub const G__AIM_CUE: u32 = 25182;
    pub const G__the_aim_that_is_their_number: u32 = 25183;
    pub const G__with_its_period: u32 = 25184;
    pub const G__the_periods_of: u32 = 25185;
    pub const G__aims_named: u32 = 25186;
    pub const G__PERIOD_WORDS: u32 = 25187;
    pub const G__A_WORD_AFTER: u32 = 25188;
    pub const G__counts_things: u32 = 25189;
    pub const G__figures_in: u32 = 25190;
    pub const G__a_rate: u32 = 25191;
    pub const G__another_kind_follows: u32 = 25192;
    pub const G__near_bare_range: u32 = 25193;
    pub const G__with_its_unit: u32 = 25194;
    pub const G__the_number: u32 = 25195;
    pub const G_enough_reply: u32 = 25196;
    pub const G__enough_bare: u32 = 25197;
    pub const G__range_near: u32 = 25198;
    pub const G__bare_figures: u32 = 25199;
    pub const G__candidate_answers: u32 = 25200;
    pub const G__enough_against: u32 = 25201;
}


/// The number a word stands for, from a digit or a word, or 0 when it is neither.
pub fn _a_value(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    v_word = rt::lower(&rt::strip(&{ let o1 = v_word.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } })?)?;
    if rt::truthy(&rt::b(B::re_fullmatch, &[rt::k(K + 1 /* \\d+(?:,\\d{3})*(?:\\.\\d+)? */).clone(), v_word.clone()], &[])?) {
        return Ok(rt::b(B::float, &[rt::method(&v_word, "replace", &[rt::k(K + 2 /* , */).clone(), rt::k(K + 0 /*  */).clone()], &[])?], &[])?);
    }
    return Ok(rt::b(B::float, &[rt::method(&rt::g(n::G__AMOUNT_WORDS), "get", &[v_word.clone(), V::Int(0)], &[])?], &[])?);
}
static SIG__a_value: rt::Sig = rt::Sig { name: "_a_value", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The family a unit word belongs to, or "" when it is not one we can compare.
pub fn _amount_family(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_unit = a[0].clone();
    let mut v_family = V::Undef;
    let mut v_pattern = V::Undef;
    'l3: for x2 in rt::iter(&rt::g(n::G__AMOUNTS))? {
        let w4 = x2;
        let u4 = rt::unpack(&w4, 2)?;
        v_family = u4[0].clone();
        v_pattern = u4[1].clone();
        if rt::truthy(&rt::b(B::re_fullmatch, &[v_pattern.clone(), rt::strip(&v_unit)?, V::Int(2)], &[])?) {
            return Ok(v_family.clone());
        }
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__amount_family: rt::Sig = rt::Sig { name: "_amount_family", params: &["unit"], positional: 1, vararg: false, kwarg: false };

/// The period said right after the figure ending at `at`, as 'a day' or 'a week'.
pub fn _period_after(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_at = a[1].clone();
    let mut v_match = V::Undef;
    v_match = rt::method(&rt::g(n::G__A_PERIOD), "match", &[{ let o5 = v_text.clone(); if rt::truthy(&o5) { o5 } else { rt::k(K + 0 /*  */).clone() } }, v_at.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    return Ok(if rt::eq_str(&rt::lower(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?, "week") { rt::g(n::G__WEEKLY) } else { rt::k(K + 4 /* a day */).clone() });
}
static SIG__period_after: rt::Sig = rt::Sig { name: "_period_after", params: &["text", "at"], positional: 2, vararg: false, kwarg: false };

/// The period said after `phrase` in `text`, as 'a day' or 'a week'.
pub fn _a_period_near(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_phrase = a[1].clone();
    let mut v_at = V::Undef;
    v_at = rt::method(&rt::lower(&{ let o6 = v_text.clone(); if rt::truthy(&o6) { o6 } else { rt::k(K + 0 /*  */).clone() } })?, "find", &[rt::lower(&{ let o7 = v_phrase.clone(); if rt::truthy(&o7) { o7 } else { rt::k(K + 0 /*  */).clone() } })?], &[])?;
    if (rt::lt(&v_at, &V::Int(0))? || !rt::truthy(&v_phrase)) {
        return Ok(V::None);
    }
    return Ok(self::_period_after(&[v_text.clone(), rt::add(&v_at, &V::int(rt::len(&v_phrase)?))?])?);
}
static SIG__a_period_near: rt::Sig = rt::Sig { name: "_a_period_near", params: &["text", "phrase"], positional: 2, vararg: false, kwarg: false };

/// The period an answer is written on, when it says one: 'a day' or 'a week'.
pub fn _the_period_of_the_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_match = V::Undef;
    'l10: for x8 in rt::iter(&rt::b(B::re_finditer, &[rt::k(K + 5 /* (?:a|per|each|every)\\s+(day|week|night)\\b */).clone(), { let o9 = v_answer.clone(); if rt::truthy(&o9) { o9 } else { rt::k(K + 0 /*  */).clone() } }, V::Int(2)], &[])?)? {
        v_match = x8;
        return Ok(if rt::eq_str(&rt::lower(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?, "week") { rt::g(n::G__WEEKLY) } else { rt::k(K + 4 /* a day */).clone() });
    }
    return Ok(V::None);
}
static SIG__the_period_of_the_answer: rt::Sig = rt::Sig { name: "_the_period_of_the_answer", params: &["answer"], positional: 1, vararg: false, kwarg: false };

/// Every period an answer is written on: {'a day', 'a week'} for a guideline that says both.
///
/// A month is kept as a month: "give it six weeks before you judge it" and "in a month" are not
/// the person's day, and reading one as a day let a weekly answer slide past the period check -
/// "20 mins a day" against "Three half-hour sessions a week is enough ... a walk for ten minutes
/// to warm up" was answered "20 mins is past the ten minutes that answer named".
pub fn _the_periods_the_answer_says(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_match = V::Undef;
    let mut v_word = V::Undef;
    v_out = rt::b(B::set, &[], &[])?;
    'l13: for x11 in rt::iter(&rt::b(B::re_finditer, &[rt::k(K + 6 /* (?:a|an|per|each|every)\\s+(day|week|night|month|year)\\b */).clone(), { let o12 = v_answer.clone(); if rt::truthy(&o12) { o12 } else { rt::k(K + 0 /*  */).clone() } }, V::Int(2)], &[])?)? {
        v_match = x11;
        v_word = rt::lower(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?;
        let _ = rt::method(&v_out, "add", &[rt::method(&{ let mut d14 = rt::Dict::default();
rt::dict_put(&mut d14, rt::k(K + 3 /* week */).clone(), rt::g(n::G__WEEKLY))?;
rt::dict_put(&mut d14, rt::k(K + 7 /* day */).clone(), rt::k(K + 4 /* a day */).clone())?;
rt::dict_put(&mut d14, rt::k(K + 8 /* night */).clone(), rt::k(K + 4 /* a day */).clone())?;
V::dict(d14) }, "get", &[v_word.clone(), rt::add(rt::k(K + 9 /* a  */), &v_word)?], &[])?], &[])?;
    }
    return Ok(v_out.clone());
}
static SIG__the_periods_the_answer_says: rt::Sig = rt::Sig { name: "_the_periods_the_answer_says", params: &["answer"], positional: 1, vararg: false, kwarg: false };

/// True when the two figures are said on periods that cannot be read against each other.
///
/// A weekly figure and a daily one are not the same amount, and a weekly total against a figure
/// with no period at all ("50 hours a week" against "seven to nine hours") is a rate nobody
/// stated. A figure said per night is a figure said per day for every count in this module.
pub fn _periods_disagree(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_mine = a[0].clone();
    let mut v_theirs = a[1].clone();
    let mut v_also = a[2].clone();
    if rt::is_none(&v_mine) {
        return Ok(V::Bool(false));
    }
    if rt::contains(&v_also, &v_mine)? {
        return Ok(V::Bool(false));
    }
    if rt::is_none(&v_theirs) {
        return Ok(V::Bool(rt::eq(&v_mine, &rt::g(n::G__WEEKLY))));
    }
    return Ok(V::Bool(!rt::eq(&v_mine, &v_theirs)));
}
static SIG__periods_disagree: rt::Sig = rt::Sig { name: "_periods_disagree", params: &["mine", "theirs", "also"], positional: 3, vararg: false, kwarg: false };

/// True when the answer's figure and theirs are the same unit but not the same quantity.
pub fn _too_far_to_compare(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_low = a[1].clone();
    let mut v_high = a[2].clone();
    if !(rt::truthy(&v_value) && rt::truthy(&v_low) && rt::truthy(&v_high)) {
        return Ok(V::Bool(false));
    }
    if (rt::gt(&v_value, &v_high)? && rt::gt(&v_value, &rt::mul(&rt::g(n::G__TOO_FAR_ABOVE), &v_high)?)?) {
        return Ok(V::Bool(true));
    }
    if (rt::lt(&v_value, &v_low)? && rt::gt(&v_low, &rt::mul(&rt::g(n::G__TOO_FAR_BELOW), &v_value)?)?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG__too_far_to_compare: rt::Sig = rt::Sig { name: "_too_far_to_compare", params: &["value", "low", "high"], positional: 3, vararg: false, kwarg: false };

/// Every figure with a unit in the line: (value, family, as it was said).
pub fn _amounts(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_spans = V::Undef;
    let mut v_match = V::Undef;
    let mut v_hours = V::Undef;
    let mut v_minutes = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_value = V::Undef;
    v_text = crate::memory::spoken::_spoken_as_numbers(&[v_text.clone()])?;
    v_found = V::list(vec![]);
    v_spans = V::list(vec![]);
    'l16: for x15 in rt::iter(&rt::method(&rt::g(n::G__HOURS_AND_MINUTES), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x15;
        let p17_0 = self::_a_value(&[rt::method(&v_match, "group", &[V::Int(1)], &[])?])?;
        let p17_1 = self::_a_value(&[rt::method(&v_match, "group", &[V::Int(2)], &[])?])?;
        v_hours = p17_0;
        v_minutes = p17_1;
        if !(rt::truthy(&v_hours) || rt::truthy(&v_minutes)) {
            continue 'l16;
        }
        let _ = rt::method(&v_found, "append", &[V::tuple(vec![rt::add(&rt::mul(&v_hours, &V::Int(60))?, &v_minutes)?, rt::k(K + 10 /* minutes */).clone(), rt::method(&rt::method(&v_match, "group", &[V::Int(0)], &[])?, "strip", &[rt::k(K + 11 /*  .,!? */).clone()], &[])?])], &[])?;
        let _ = rt::method(&v_spans, "append", &[V::tuple(vec![rt::method(&v_match, "start", &[], &[])?, rt::method(&v_match, "end", &[], &[])?])], &[])?;
    }
    v_pattern = rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 12 /* ( */), &rt::g(n::G__COUNT_WORD))?, rt::k(K + 13 /* )\\s*(?:x\\s*)? */))?, rt::k(K + 12 /* ( */))?, &rt::join(rt::k(K + 14 /* | */), { let mut l18: Vec<V> = Vec::new();
    for x19 in rt::iter(&rt::g(n::G__AMOUNTS))? {
    let u20 = rt::unpack(&x19, 2)?;
    let v__ = u20[0].clone();
    let v_p = u20[1].clone();
    l18.push(v_p.clone());
    }
l18 })?)?, rt::k(K + 15 /* ) */))?;
    'l22: for x21 in rt::iter(&rt::b(B::re_finditer, &[v_pattern.clone(), v_text.clone(), V::Int(2)], &[])?)? {
        v_match = x21;
        v_value = self::_a_value(&[rt::method(&v_match, "group", &[V::Int(1)], &[])?])?;
        if !rt::truthy(&v_value) {
            continue 'l22;
        }
        if { let mut r23 = false;
        'g23: for x24 in rt::iter(&v_spans)? {
        let u25 = rt::unpack(&x24, 2)?;
        let v_start = u25[0].clone();
        let v_end = u25[1].clone();
        if (rt::le(&v_start, &rt::method(&v_match, "start", &[], &[])?)? && rt::le(&rt::method(&v_match, "end", &[], &[])?, &v_end)?) { r23 = true; break 'g23; }
        }
r23 } {
            continue 'l22;
        }
        let _ = rt::method(&v_found, "append", &[V::tuple(vec![v_value.clone(), self::_amount_family(&[rt::method(&v_match, "group", &[V::Int(2)], &[])?])?, rt::method(&rt::method(&v_match, "group", &[V::Int(0)], &[])?, "strip", &[rt::k(K + 11 /*  .,!? */).clone()], &[])?])], &[])?;
    }
    let _ = rt::method(&v_found, "sort", &[], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["item"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    Ok(if rt::contains(rt::k(K + 16), &rt::index(&v_item, &V::Int(1))?)? { V::Int(0) } else { V::Int(1) })
}) })])?;
    return Ok(v_found.clone());
}
static SIG__amounts: rt::Sig = rt::Sig { name: "_amounts", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The figure the last answer named in the same family: (low, high, as it was said).
///
/// A guideline often opens by saying the person's own figure back - "Five hours is on the short
/// side: most adults need seven to nine" - and that opening is not the figure to aim at, it is
/// the answer measuring them against it. When the first figure in the answer is the number they
/// gave, the range the answer names is the target, unit or no unit.
///
/// `period` is the period the person's own figure is said on ("a week" for "two and a half hours
/// a week"). An answer often says the same aim twice in two periods - "Aim for about 150 minutes
/// a week, which is around 20 minutes a day" - and read as one family that is two figures, which
/// is no figure to aim at, so the ones said on the person's own period are the ones to read.
pub fn _target(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_family = a[1].clone();
    let mut v_mine = a[2].clone();
    let mut v_bare_ok = a[3].clone();
    let mut v_period = a[4].clone();
    let mut v_units = V::Undef;
    let mut v_ranges = V::Undef;
    let mut v_singles = V::Undef;
    let mut v_long_spans = V::Undef;
    let mut v_match = V::Undef;
    let mut v_low = V::Undef;
    let mut v_high = V::Undef;
    let mut v_spans = V::Undef;
    let mut v_low_family = V::Undef;
    let mut v_high_family = V::Undef;
    let mut v_low_in = V::Undef;
    let mut v_high_in = V::Undef;
    let mut v_said = V::Undef;
    let mut v_value = V::Undef;
    let mut v_hours = V::Undef;
    let mut v_minutes = V::Undef;
    let mut v_total = V::Undef;
    let mut v_is_their_number = V::Undef;
    let mut v_useful = V::Undef;
    let mut v_figures = V::Undef;
    let mut v_ranges_on = V::Undef;
    let mut v_useful_on = V::Undef;
    let mut v_said_on = V::Undef;
    let mut v_best = V::Undef;
    let mut v_bare = V::Undef;
    v_answer = crate::memory::spoken::_spoken_as_numbers(&[v_answer.clone()])?;
    v_units = rt::join(rt::k(K + 14 /* | */), { let mut l26: Vec<V> = Vec::new();
    for x27 in rt::iter(&rt::g(n::G__AMOUNTS))? {
    let u28 = rt::unpack(&x27, 2)?;
    let v__ = u28[0].clone();
    let v_p = u28[1].clone();
    l26.push(v_p.clone());
    }
l26 })?;
    let p29_0 = V::list(vec![]);
    let p29_1 = V::list(vec![]);
    v_ranges = p29_0;
    v_singles = p29_1;
    v_long_spans = V::list({ let mut l30: Vec<V> = Vec::new();
    for x31 in rt::iter(&rt::method(&rt::g(n::G__HOURS_AND_MINUTES), "finditer", &[v_answer.clone()], &[])?)? {
    let v_match = x31;
    l30.push(rt::method(&v_match, "span", &[], &[])?);
    }
l30 });
    'l33: for x32 in rt::iter(&rt::b(B::re_finditer, &[rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 12 /* ( */), &rt::g(n::G__COUNT_WORD))?, rt::k(K + 17 /* )\\s*(?:to|-|\\u2013|and)\\s*( */))?, &rt::g(n::G__COUNT_WORD))?, rt::k(K + 18 /* )\\s*(?:-\\s*)?( */))?, &v_units)?, rt::k(K + 15 /* ) */))?, v_answer.clone(), V::Int(2)], &[])?)? {
        v_match = x32;
        if !rt::eq(&self::_amount_family(&[rt::method(&v_match, "group", &[V::Int(3)], &[])?])?, &v_family) {
            continue 'l33;
        }
        let p34_0 = self::_a_value(&[rt::method(&v_match, "group", &[V::Int(1)], &[])?])?;
        let p34_1 = self::_a_value(&[rt::method(&v_match, "group", &[V::Int(2)], &[])?])?;
        v_low = p34_0;
        v_high = p34_1;
        if (rt::truthy(&v_low) && rt::truthy(&v_high) && !rt::truthy(&self::_a_rate(&[v_answer.clone(), rt::method(&v_match, "end", &[], &[])?])?)) {
            let _ = rt::method(&v_ranges, "append", &[V::tuple(vec![rt::method(&v_match, "start", &[], &[])?, V::tuple(vec![v_low.clone(), v_high.clone(), rt::method(&rt::method(&v_match, "group", &[V::Int(0)], &[])?, "strip", &[rt::k(K + 11 /*  .,!? */).clone()], &[])?])])], &[])?;
        }
    }
    v_spans = V::list({ let mut l35: Vec<V> = Vec::new();
    for x36 in { let mut l37: Vec<V> = Vec::new();
    for x38 in rt::iter(&rt::b(B::re_finditer, &[rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 12 /* ( */), &rt::g(n::G__COUNT_WORD))?, rt::k(K + 17 /* )\\s*(?:to|-|\\u2013|and)\\s*( */))?, &rt::g(n::G__COUNT_WORD))?, rt::k(K + 18 /* )\\s*(?:-\\s*)?( */))?, &v_units)?, rt::k(K + 15 /* ) */))?, v_answer.clone(), V::Int(2)], &[])?)? {
    let v_m = x38;
    l37.push(V::tuple(vec![v_m.clone(), V::None]));
    }
l37 }.into_iter() {
    let u39 = rt::unpack(&x36, 2)?;
    let v_match = u39[0].clone();
    let v__ = u39[1].clone();
    l35.push(V::tuple(vec![rt::method(&v_match, "start", &[], &[])?, rt::method(&v_match, "end", &[], &[])?]));
    }
l35 });
    'l41: for x40 in rt::iter(&rt::b(B::re_finditer, &[rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 12 /* ( */), &rt::g(n::G__COUNT_WORD))?, rt::k(K + 19 /* )\\s*( */))?, &v_units)?, rt::k(K + 17 /* )\\s*(?:to|-|\\u2013|and)\\s*( */))?, &rt::g(n::G__COUNT_WORD))?, rt::k(K + 19 /* )\\s*( */))?, &v_units)?, rt::k(K + 15 /* ) */))?, v_answer.clone(), V::Int(2)], &[])?)? {
        v_match = x40;
        let p42_0 = self::_amount_family(&[rt::method(&v_match, "group", &[V::Int(2)], &[])?])?;
        let p42_1 = self::_amount_family(&[rt::method(&v_match, "group", &[V::Int(4)], &[])?])?;
        v_low_family = p42_0;
        v_high_family = p42_1;
        if rt::eq(&v_low_family, &v_high_family) {
            continue 'l41;
        }
        let p43_0 = self::_a_value(&[rt::method(&v_match, "group", &[V::Int(1)], &[])?])?;
        let p43_1 = self::_a_value(&[rt::method(&v_match, "group", &[V::Int(3)], &[])?])?;
        v_low = p43_0;
        v_high = p43_1;
        if !(rt::truthy(&v_low) && rt::truthy(&v_high)) {
            continue 'l41;
        }
        if !rt::contains(&V::tuple(vec![v_low_family.clone(), v_high_family.clone()]), &v_family)? {
            continue 'l41;
        }
        v_low_in = rt::mul(&v_low, &rt::method(&rt::g(n::G__CONVERT), "get", &[V::tuple(vec![v_family.clone(), v_low_family.clone()]), if rt::eq(&v_low_family, &v_family) { V::Float(1.0) } else { V::Int(0) }], &[])?)?;
        v_high_in = rt::mul(&v_high, &rt::method(&rt::g(n::G__CONVERT), "get", &[V::tuple(vec![v_family.clone(), v_high_family.clone()]), if rt::eq(&v_high_family, &v_family) { V::Float(1.0) } else { V::Int(0) }], &[])?)?;
        if !(rt::truthy(&v_low_in) && rt::truthy(&v_high_in)) {
            continue 'l41;
        }
        v_said = rt::rem(rt::k(K + 20 /* %s to %s %s */), &V::tuple(vec![self::_the_number(&[if rt::truthy(&rt::method(&rt::b(B::float, &[v_low_in.clone()], &[])?, "is_integer", &[], &[])?) { rt::b(B::int, &[v_low_in.clone()], &[])? } else { v_low_in.clone() }])?, self::_the_number(&[if rt::truthy(&rt::method(&rt::b(B::float, &[v_high_in.clone()], &[])?, "is_integer", &[], &[])?) { rt::b(B::int, &[v_high_in.clone()], &[])? } else { v_high_in.clone() }])?, rt::index(&rt::method(&rt::g(n::G__UNIT_SAID), "get", &[v_family.clone(), V::tuple(vec![v_family.clone(), v_family.clone()])], &[])?, &V::Int(1))?]))?;
        let _ = rt::method(&v_ranges, "append", &[V::tuple(vec![rt::method(&v_match, "start", &[], &[])?, V::tuple(vec![v_low_in.clone(), v_high_in.clone(), v_said.clone()])])], &[])?;
        let _ = rt::method(&v_spans, "append", &[V::tuple(vec![rt::method(&v_match, "start", &[], &[])?, rt::method(&v_match, "end", &[], &[])?])], &[])?;
    }
    'l45: for x44 in rt::iter(&rt::b(B::re_finditer, &[rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 12 /* ( */), &rt::g(n::G__COUNT_WORD))?, rt::k(K + 18 /* )\\s*(?:-\\s*)?( */))?, &v_units)?, rt::k(K + 15 /* ) */))?, v_answer.clone(), V::Int(2)], &[])?)? {
        v_match = x44;
        if !rt::eq(&self::_amount_family(&[rt::method(&v_match, "group", &[V::Int(2)], &[])?])?, &v_family) {
            continue 'l45;
        }
        if rt::contains(&rt::method(&v_match, "group", &[V::Int(0)], &[])?, rt::k(K + 21 /* - */))? {
            continue 'l45;
        }
        if { let mut r46 = false;
        'g46: for x47 in rt::iter(&rt::add(&v_spans, &v_long_spans)?)? {
        let u48 = rt::unpack(&x47, 2)?;
        let v_start = u48[0].clone();
        let v_end = u48[1].clone();
        if (rt::le(&v_start, &rt::method(&v_match, "start", &[], &[])?)? && rt::le(&rt::method(&v_match, "end", &[], &[])?, &v_end)?) { r46 = true; break 'g46; }
        }
r46 } {
            continue 'l45;
        }
        v_value = self::_a_value(&[rt::method(&v_match, "group", &[V::Int(1)], &[])?])?;
        if (rt::truthy(&v_value) && !rt::truthy(&self::_a_rate(&[v_answer.clone(), rt::method(&v_match, "end", &[], &[])?])?)) {
            let _ = rt::method(&v_singles, "append", &[V::tuple(vec![rt::method(&v_match, "start", &[], &[])?, V::tuple(vec![v_value.clone(), v_value.clone(), rt::method(&rt::method(&v_match, "group", &[V::Int(0)], &[])?, "strip", &[rt::k(K + 11 /*  .,!? */).clone()], &[])?])])], &[])?;
        }
    }
    'l50: for x49 in rt::iter(&rt::method(&rt::g(n::G__HOURS_AND_MINUTES), "finditer", &[v_answer.clone()], &[])?)? {
        v_match = x49;
        let p51_0 = self::_a_value(&[rt::method(&v_match, "group", &[V::Int(1)], &[])?])?;
        let p51_1 = self::_a_value(&[rt::method(&v_match, "group", &[V::Int(2)], &[])?])?;
        v_hours = p51_0;
        v_minutes = p51_1;
        if (rt::truthy(&v_hours) || rt::truthy(&v_minutes)) {
            v_total = rt::add(&rt::mul(&v_hours, &V::Int(60))?, &v_minutes)?;
            let _ = rt::method(&v_singles, "append", &[V::tuple(vec![rt::method(&v_match, "start", &[], &[])?, V::tuple(vec![v_total.clone(), v_total.clone(), rt::method(&rt::method(&v_match, "group", &[V::Int(0)], &[])?, "strip", &[rt::k(K + 11 /*  .,!? */).clone()], &[])?])])], &[])?;
        }
    }
    let _ = rt::method(&v_ranges, "sort", &[], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["item"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    Ok(rt::index(&v_item, &V::Int(0))?)
}) })])?;
    let _ = rt::method(&v_singles, "sort", &[], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["item"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    Ok(rt::index(&v_item, &V::Int(0))?)
}) })])?;
    v_is_their_number = { static SIG: rt::Sig = rt::Sig { name: "is_their_number", params: &["figure"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_mine = v_mine.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_figure = a[0].clone();
    return Ok(V::Bool((!rt::is_none(&v_mine) && { let c53_0 = rt::index(&v_figure, &V::Int(0))?; let c53_1 = rt::index(&v_figure, &V::Int(1))?; rt::eq(&c53_0, &c53_1) && { let c53_2 = v_mine.clone(); rt::eq(&c53_1, &c53_2) } })));
}) };
    v_useful = V::list({ let mut l54: Vec<V> = Vec::new();
    for x55 in rt::iter(&v_singles)? {
    let u56 = rt::unpack(&x55, 2)?;
    let v_at = u56[0].clone();
    let v_figure = u56[1].clone();
    if !!(rt::truthy(&v_ranges) && rt::truthy(&rt::call(&v_is_their_number.clone(), &[v_figure.clone()], &[])?)) { continue; }
    l54.push(V::tuple(vec![v_at.clone(), v_figure.clone()]));
    }
l54 });
    v_figures = rt::add(&V::list({ let mut l57: Vec<V> = Vec::new();
    for x58 in rt::iter(&v_ranges)? {
    let u59 = rt::unpack(&x58, 2)?;
    let v__ = u59[0].clone();
    let v_figure = u59[1].clone();
    l57.push(v_figure.clone());
    }
l57 }), &V::list({ let mut l60: Vec<V> = Vec::new();
    for x61 in rt::iter(&v_useful)? {
    let u62 = rt::unpack(&x61, 2)?;
    let v__ = u62[0].clone();
    let v_figure = u62[1].clone();
    l60.push(v_figure.clone());
    }
l60 }))?;
    if (rt::truthy(&v_period) && rt::gt(&V::int(rt::len(&V::set({ let mut t63 = rt::Set::default();
    for x64 in rt::iter(&v_figures)? {
    let v_figure = x64;
    let y63 = rt::slice(&v_figure, &V::None, &V::Int(2), &V::None)?;
    rt::set_put(&mut t63, y63)?;
    }
t63 }))?), &V::Int(1))?) {
        v_ranges_on = self::_the_periods_of(&[v_answer.clone(), v_ranges.clone()])?;
        v_useful_on = self::_the_periods_of(&[v_answer.clone(), v_useful.clone()])?;
        v_said_on = rt::add(&v_ranges_on, &v_useful_on)?;
        if ({ let mut r65 = false;
        'g65: for x66 in rt::iter(&v_said_on)? {
        let v_each = x66;
        if rt::eq(&v_each, &v_period) { r65 = true; break 'g65; }
        }
r65 } && { let mut r67 = false;
        'g67: for x68 in rt::iter(&v_said_on)? {
        let v_each = x68;
        if (rt::truthy(&v_each) && !rt::eq(&v_each, &v_period)) { r67 = true; break 'g67; }
        }
r67 }) {
            v_ranges = V::list({ let mut l69: Vec<V> = Vec::new();
            for x70 in rt::iter(&rt::b(B::zip, &[v_ranges.clone(), v_ranges_on.clone()], &[])?)? {
            let u71 = rt::unpack(&x70, 2)?;
            let v_pair = u71[0].clone();
            let v_each = u71[1].clone();
            if !rt::eq(&v_each, &v_period) { continue; }
            l69.push(v_pair.clone());
            }
l69 });
            v_useful = V::list({ let mut l72: Vec<V> = Vec::new();
            for x73 in rt::iter(&rt::b(B::zip, &[v_useful.clone(), v_useful_on.clone()], &[])?)? {
            let u74 = rt::unpack(&x73, 2)?;
            let v_pair = u74[0].clone();
            let v_each = u74[1].clone();
            if !rt::eq(&v_each, &v_period) { continue; }
            l72.push(v_pair.clone());
            }
l72 });
            v_figures = rt::add(&V::list({ let mut l75: Vec<V> = Vec::new();
            for x76 in rt::iter(&v_ranges)? {
            let u77 = rt::unpack(&x76, 2)?;
            let v__ = u77[0].clone();
            let v_figure = u77[1].clone();
            l75.push(v_figure.clone());
            }
l75 }), &V::list({ let mut l78: Vec<V> = Vec::new();
            for x79 in rt::iter(&v_useful)? {
            let u80 = rt::unpack(&x79, 2)?;
            let v__ = u80[0].clone();
            let v_figure = u80[1].clone();
            l78.push(v_figure.clone());
            }
l78 }))?;
        }
    }
    if rt::gt(&V::int(rt::len(&V::set({ let mut t81 = rt::Set::default();
    for x82 in rt::iter(&v_figures)? {
    let v_figure = x82;
    let y81 = rt::slice(&v_figure, &V::None, &V::Int(2), &V::None)?;
    rt::set_put(&mut t81, y81)?;
    }
t81 }))?), &V::Int(1))? {
        if rt::eq(&V::int(rt::len(&V::set({ let mut t83 = rt::Set::default();
        for x84 in rt::iter(&v_ranges)? {
        let v_figure = x84;
        let y83 = rt::slice(&v_figure, &V::None, &V::Int(2), &V::None)?;
        rt::set_put(&mut t83, y83)?;
        }
t83 }))?), &V::Int(1)) {
            v_best = rt::index(&rt::index(&v_ranges, &V::Int(0))?, &V::Int(1))?;
            if !rt::truthy(&rt::call(&v_is_their_number.clone(), &[v_best.clone()], &[])?) {
                return Ok(self::_with_its_period(&[v_answer.clone(), v_best.clone(), v_period.clone()])?);
            }
        }
        return Ok(V::None);
    }
    v_best = if rt::truthy(&v_ranges) { rt::index(&rt::index(&v_ranges, &V::Int(0))?, &V::Int(1))? } else { if rt::truthy(&v_useful) { rt::index(&rt::index(&v_useful, &V::Int(0))?, &V::Int(1))? } else { V::None } };
    if (!rt::is_none(&v_best) && !rt::truthy(&rt::call(&v_is_their_number.clone(), &[v_best.clone()], &[])?)) {
        return Ok(self::_with_its_period(&[v_answer.clone(), v_best.clone(), v_period.clone()])?);
    }
    v_bare = if rt::truthy(&v_bare_ok) { self::_near_bare_range(&[v_answer.clone(), v_mine.clone(), v_family.clone()])? } else { V::None };
    if !rt::is_none(&v_bare) {
        return Ok(v_bare.clone());
    }
    return Ok(if !rt::is_none(&v_best) { self::_with_its_period(&[v_answer.clone(), v_best.clone(), v_period.clone()])? } else { V::None });
}
static SIG__target: rt::Sig = rt::Sig { name: "_target", params: &["answer", "family", "mine", "bare_ok", "period"], positional: 5, vararg: false, kwarg: false };

/// The figure the answer aims at when it is the number they gave: (low, high, said) or None.
///
/// A guideline is often written as the figure they already do - "Aim for about 150 minutes a
/// week" to somebody who has just said "i do two and a half hours a week" - and `_target` passes
/// over it, because a short answer that repeats their number is a receipt. Read as an aim, the
/// same figure is the answer: their 150 minutes a week is the 150 minutes a week it named.
pub fn _the_aim_that_is_their_number(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_family = a[1].clone();
    let mut v_mine = a[2].clone();
    let mut v_units = V::Undef;
    let mut v_match = V::Undef;
    let mut v_before = V::Undef;
    let mut v_said = V::Undef;
    let mut v_period = V::Undef;
    if !rt::truthy(&v_mine) {
        return Ok(V::None);
    }
    v_units = rt::join(rt::k(K + 14 /* | */), { let mut l85: Vec<V> = Vec::new();
    for x86 in rt::iter(&rt::g(n::G__AMOUNTS))? {
    let u87 = rt::unpack(&x86, 2)?;
    let v__ = u87[0].clone();
    let v_p = u87[1].clone();
    l85.push(v_p.clone());
    }
l85 })?;
    'l90: for x88 in rt::iter(&rt::b(B::re_finditer, &[rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 12 /* ( */), &rt::g(n::G__COUNT_WORD))?, rt::k(K + 18 /* )\\s*(?:-\\s*)?( */))?, &v_units)?, rt::k(K + 15 /* ) */))?, { let o89 = v_answer.clone(); if rt::truthy(&o89) { o89 } else { rt::k(K + 0 /*  */).clone() } }, V::Int(2)], &[])?)? {
        v_match = x88;
        if !rt::eq(&self::_amount_family(&[rt::method(&v_match, "group", &[V::Int(2)], &[])?])?, &v_family) {
            continue 'l90;
        }
        if !rt::eq(&self::_a_value(&[rt::method(&v_match, "group", &[V::Int(1)], &[])?])?, &v_mine) {
            continue 'l90;
        }
        v_before = rt::slice(&{ let o91 = v_answer.clone(); if rt::truthy(&o91) { o91 } else { rt::k(K + 0 /*  */).clone() } }, &rt::b(B::max, &[V::Int(0), rt::sub(&rt::method(&v_match, "start", &[], &[])?, &V::Int(40))?], &[])?, &rt::method(&v_match, "start", &[], &[])?, &V::None)?;
        if !rt::truthy(&rt::method(&rt::g(n::G__AIM_CUE), "search", &[v_before.clone()], &[])?) {
            continue 'l90;
        }
        v_said = rt::method(&rt::method(&v_match, "group", &[V::Int(0)], &[])?, "strip", &[rt::k(K + 11 /*  .,!? */).clone()], &[])?;
        v_period = self::_period_after(&[{ let o92 = v_answer.clone(); if rt::truthy(&o92) { o92 } else { rt::k(K + 0 /*  */).clone() } }, rt::method(&v_match, "end", &[], &[])?])?;
        if rt::truthy(&v_period) {
            let z93 = rt::add(rt::k(K + 22 /*   */), &if rt::eq(&v_period, &rt::g(n::G__WEEKLY)) { rt::k(K + 23 /* a week */).clone() } else { rt::k(K + 4 /* a day */).clone() })?;
            rt::iadd(&mut v_said, &z93)?;
        }
        return Ok(V::tuple(vec![v_mine.clone(), v_mine.clone(), v_said.clone()]));
    }
    return Ok(V::None);
}
static SIG__the_aim_that_is_their_number: rt::Sig = rt::Sig { name: "_the_aim_that_is_their_number", params: &["answer", "family", "mine"], positional: 3, vararg: false, kwarg: false };

/// The figure with the period it is said on, when the answer says it on the person's own.
///
/// "150 minutes" is read off "Aim for about 150 minutes a week", and said back without the "a
/// week" it leaves out what the figure is per: "2.5 hours is at the 150 minutes that answer
/// named" against "at the 150 minutes a week that answer named".
pub fn _with_its_period(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_figure = a[1].clone();
    let mut v_period = a[2].clone();
    let mut v_at = V::Undef;
    let mut v_match = V::Undef;
    let mut v_said = V::Undef;
    if !(rt::truthy(&v_period) && rt::truthy(&v_figure)) {
        return Ok(v_figure.clone());
    }
    v_at = rt::method(&{ let o94 = v_answer.clone(); if rt::truthy(&o94) { o94 } else { rt::k(K + 0 /*  */).clone() } }, "find", &[rt::index(&v_figure, &V::Int(2))?], &[])?;
    if rt::lt(&v_at, &V::Int(0))? {
        return Ok(v_figure.clone());
    }
    v_match = rt::method(&rt::g(n::G__A_PERIOD), "match", &[v_answer.clone(), rt::add(&v_at, &V::int(rt::len(&rt::index(&v_figure, &V::Int(2))?)?))?], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(v_figure.clone());
    }
    v_said = if rt::eq_str(&rt::lower(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?, "week") { rt::g(n::G__WEEKLY) } else { rt::k(K + 4 /* a day */).clone() };
    if !rt::eq(&v_said, &v_period) {
        return Ok(v_figure.clone());
    }
    return Ok(V::tuple(vec![rt::index(&v_figure, &V::Int(0))?, rt::index(&v_figure, &V::Int(1))?, rt::add(&rt::add(&rt::index(&v_figure, &V::Int(2))?, rt::k(K + 22 /*   */))?, &rt::method(&rt::method(&v_match, "group", &[V::Int(0)], &[])?, "strip", &[rt::k(K + 11 /*  .,!? */).clone()], &[])?)?]));
}
static SIG__with_its_period: rt::Sig = rt::Sig { name: "_with_its_period", params: &["answer", "figure", "period"], positional: 3, vararg: false, kwarg: false };

/// The period each figure in `figures` (start, (low, high, said)) is said on, or None.
///
/// The period is written right after the figure - "150 minutes **a week**" - and a figure with
/// none is a figure on no stated period, which is not the same as one said on another.
pub fn _the_periods_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_figures = a[1].clone();
    let mut v_out = V::Undef;
    let mut v_at = V::Undef;
    let mut v_figure = V::Undef;
    let mut v_match = V::Undef;
    v_out = V::list(vec![]);
    'l96: for x95 in rt::iter(&v_figures)? {
        let w97 = x95;
        let u97 = rt::unpack(&w97, 2)?;
        v_at = u97[0].clone();
        v_figure = u97[1].clone();
        v_match = rt::method(&rt::g(n::G__A_PERIOD), "search", &[{ let o98 = v_answer.clone(); if rt::truthy(&o98) { o98 } else { rt::k(K + 0 /*  */).clone() } }, v_at.clone()], &[])?;
        if (!rt::truthy(&v_match) || rt::gt(&rt::method(&v_match, "start", &[], &[])?, &rt::add(&rt::add(&v_at, &V::int(rt::len(&rt::index(&v_figure, &V::Int(2))?)?))?, &V::Int(12))?)?) {
            let _ = rt::method(&v_out, "append", &[V::None], &[])?;
            continue 'l96;
        }
        let _ = rt::method(&v_out, "append", &[if rt::eq_str(&rt::lower(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?, "week") { rt::g(n::G__WEEKLY) } else { rt::k(K + 4 /* a day */).clone() }], &[])?;
    }
    return Ok(v_out.clone());
}
static SIG__the_periods_of: rt::Sig = rt::Sig { name: "_the_periods_of", params: &["answer", "figures"], positional: 2, vararg: false, kwarg: false };

/// The distinct figures of this kind the answer names, a range counting as one figure.
///
/// "Lower eggs into already boiling water: 6 minutes for a runny yolk, 7 for jammy, 9 to 10 for
/// hard boiled" names three timings, and reading one of them as the figure to aim at answered
/// "is 6 minutes enough" with "short of the 9 to 10 minutes". A guideline names one figure or one
/// range - "seven to nine hours", "2,000 to 2,500 calories" - and not a list of choices.
pub fn _aims_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_mine = a[1].clone();
    let mut v_family = a[2].clone();
    let mut v_units = V::Undef;
    let mut v_found = V::Undef;
    let mut v_spans = V::Undef;
    let mut v_match = V::Undef;
    let mut v_low = V::Undef;
    let mut v_high = V::Undef;
    let mut v_said = V::Undef;
    let mut v_value = V::Undef;
    v_units = rt::join(rt::k(K + 14 /* | */), { let mut l99: Vec<V> = Vec::new();
    for x100 in rt::iter(&rt::g(n::G__AMOUNTS))? {
    let u101 = rt::unpack(&x100, 2)?;
    let v__f = u101[0].clone();
    let v_p = u101[1].clone();
    l99.push(v_p.clone());
    }
l99 })?;
    let p102_0 = rt::b(B::set, &[], &[])?;
    let p102_1 = V::list(vec![]);
    v_found = p102_0;
    v_spans = p102_1;
    'l104: for x103 in rt::iter(&rt::b(B::re_finditer, &[rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 12 /* ( */), &rt::g(n::G__COUNT_WORD))?, rt::k(K + 24 /* )\\s*(?:to|and|or|\\u2013|-)\\s*( */))?, &rt::g(n::G__COUNT_WORD))?, rt::k(K + 18 /* )\\s*(?:-\\s*)?( */))?, &v_units)?, rt::k(K + 25 /* )? */))?, v_answer.clone(), V::Int(2)], &[])?)? {
        v_match = x103;
        let p105_0 = self::_a_value(&[rt::method(&v_match, "group", &[V::Int(1)], &[])?])?;
        let p105_1 = self::_a_value(&[rt::method(&v_match, "group", &[V::Int(2)], &[])?])?;
        v_low = p105_0;
        v_high = p105_1;
        if !(rt::truthy(&v_low) && rt::truthy(&v_high) && rt::lt(&v_low, &v_high)?) {
            continue 'l104;
        }
        let _ = rt::method(&v_spans, "append", &[rt::method(&v_match, "span", &[], &[])?], &[])?;
        v_said = rt::method(&v_match, "group", &[V::Int(3)], &[])?;
        if (rt::truthy(&v_said) && !rt::eq(&self::_amount_family(&[v_said.clone()])?, &v_family)) {
            continue 'l104;
        }
        let _ = rt::method(&v_found, "add", &[V::tuple(vec![v_low.clone(), v_high.clone()])], &[])?;
    }
    'l107: for x106 in rt::iter(&rt::b(B::re_finditer, &[rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 12 /* ( */), &rt::g(n::G__COUNT_WORD))?, rt::k(K + 18 /* )\\s*(?:-\\s*)?( */))?, &v_units)?, rt::k(K + 15 /* ) */))?, v_answer.clone(), V::Int(2)], &[])?)? {
        v_match = x106;
        if { let mut r108 = false;
        'g108: for x109 in rt::iter(&v_spans)? {
        let u110 = rt::unpack(&x109, 2)?;
        let v_start = u110[0].clone();
        let v_end = u110[1].clone();
        if (rt::le(&v_start, &rt::method(&v_match, "start", &[], &[])?)? && rt::le(&rt::method(&v_match, "end", &[], &[])?, &v_end)?) { r108 = true; break 'g108; }
        }
r108 } {
            continue 'l107;
        }
        let _ = rt::method(&v_spans, "append", &[rt::method(&v_match, "span", &[], &[])?], &[])?;
        if !rt::eq(&self::_amount_family(&[rt::method(&v_match, "group", &[V::Int(2)], &[])?])?, &v_family) {
            continue 'l107;
        }
        v_value = self::_a_value(&[rt::method(&v_match, "group", &[V::Int(1)], &[])?])?;
        if rt::truthy(&v_value) {
            let _ = rt::method(&v_found, "add", &[V::tuple(vec![v_value.clone(), v_value.clone()])], &[])?;
        }
    }
    'l112: for x111 in rt::iter(&rt::b(B::re_finditer, &[rt::add(&rt::add(rt::k(K + 12 /* ( */), &rt::g(n::G__COUNT_WORD))?, rt::k(K + 15 /* ) */))?, v_answer.clone(), V::Int(2)], &[])?)? {
        v_match = x111;
        if { let mut r113 = false;
        'g113: for x114 in rt::iter(&v_spans)? {
        let u115 = rt::unpack(&x114, 2)?;
        let v_start = u115[0].clone();
        let v_end = u115[1].clone();
        if (rt::le(&v_start, &rt::method(&v_match, "start", &[], &[])?)? && rt::le(&rt::method(&v_match, "end", &[], &[])?, &v_end)?) { r113 = true; break 'g113; }
        }
r113 } {
            continue 'l112;
        }
        v_value = self::_a_value(&[rt::method(&v_match, "group", &[V::Int(1)], &[])?])?;
        if (!rt::truthy(&v_value) || !(rt::truthy(&v_mine) && { let c116_0 = rt::div(&v_mine, &V::Int(3))?; let c116_1 = v_value.clone(); rt::le(&c116_0, &c116_1)? && { let c116_2 = rt::mul(&v_mine, &V::Int(3))?; rt::le(&c116_1, &c116_2)? } })) {
            continue 'l112;
        }
        if rt::truthy(&self::_counts_things(&[v_answer.clone(), rt::method(&v_match, "end", &[], &[])?])?) {
            continue 'l112;
        }
        let _ = rt::method(&v_found, "add", &[V::tuple(vec![v_value.clone(), v_value.clone()])], &[])?;
    }
    return Ok(v_found.clone());
}
static SIG__aims_named: rt::Sig = rt::Sig { name: "_aims_named", params: &["answer", "mine", "family"], positional: 3, vararg: false, kwarg: false };

/// True when the number ending at `at` counts things rather than measuring an amount.
///
/// A count of things is an example in a list ("three twenty-minute sessions") and not an aim,
/// unless it is said as a rate: "Three half-hour sessions a week is enough to feel different in a
/// month" is the answer's aim, and read past it the store answered "20 mins is past the ten
/// minutes that answer named" from the warm-up in the sentence after it.
pub fn _counts_things(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_at = a[1].clone();
    let mut v_match = V::Undef;
    let mut v_words = V::Undef;
    let mut v_at_word = V::Undef;
    let mut v_word = V::Undef;
    v_match = rt::method(&rt::g(n::G__A_WORD_AFTER), "match", &[{ let o117 = v_answer.clone(); if rt::truthy(&o117) { o117 } else { rt::k(K + 0 /*  */).clone() } }, v_at.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::Bool(false));
    }
    v_words = rt::split(&rt::method(&v_match, "group", &[V::Int(0)], &[])?)?;
    'l119: for x118 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w120 = x118;
        let u120 = rt::unpack(&w120, 2)?;
        v_at_word = u120[0].clone();
        v_word = u120[1].clone();
        if (!rt::is_none(&self::_amount_family(&[v_word.clone()])?) || rt::contains(&rt::g(n::G__PERIOD_WORDS), &v_word)?) {
            return Ok(V::Bool(false));
        }
        if (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(3))? && rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 26 /* s */).clone()], &[])?)) {
            return Ok(V::Bool(!{ let mut r121 = false;
            'g121: for x122 in rt::iter(&rt::add(&rt::slice(&v_words, &rt::add(&v_at_word, &V::Int(1))?, &V::None, &V::None)?, &V::list(vec![rt::k(K + 0 /*  */).clone()]))?)? {
            let v_other = x122;
            if (rt::contains(&rt::g(n::G__PERIOD_WORDS), &v_other)? || rt::eq_str(&self::_amount_family(&[v_other.clone()])?, "a week")) { r121 = true; break 'g121; }
            }
r121 }));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__counts_things: rt::Sig = rt::Sig { name: "_counts_things", params: &["answer", "at"], positional: 2, vararg: false, kwarg: false };

/// Every number in the answer, with or without a unit: "20 minutes", "seven to nine".
///
/// Used to tell an answer that is only saying the person's own figure back from one that names
/// another figure for them to reach.
pub fn _figures_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_match = V::Undef;
    let mut v_low = V::Undef;
    let mut v_high = V::Undef;
    v_found = V::list({ let mut l123: Vec<V> = Vec::new();
    for x124 in rt::iter(&self::_amounts(&[v_answer.clone()])?)? {
    let u125 = rt::unpack(&x124, 3)?;
    let v_value = u125[0].clone();
    let v__family = u125[1].clone();
    let v__said = u125[2].clone();
    l123.push(v_value.clone());
    }
l123 });
    'l127: for x126 in rt::iter(&rt::b(B::re_finditer, &[rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 12 /* ( */), &rt::g(n::G__COUNT_WORD))?, rt::k(K + 24 /* )\\s*(?:to|and|or|\\u2013|-)\\s*( */))?, &rt::g(n::G__COUNT_WORD))?, rt::k(K + 27 /* )\\b */))?, v_answer.clone(), V::Int(2)], &[])?)? {
        v_match = x126;
        let p128_0 = self::_a_value(&[rt::method(&v_match, "group", &[V::Int(1)], &[])?])?;
        let p128_1 = self::_a_value(&[rt::method(&v_match, "group", &[V::Int(2)], &[])?])?;
        v_low = p128_0;
        v_high = p128_1;
        if (rt::truthy(&v_low) && rt::truthy(&v_high) && rt::lt(&v_low, &v_high)?) {
            let z129 = V::list(vec![v_low.clone(), v_high.clone()]);
            rt::iadd(&mut v_found, &z129)?;
        }
    }
    return Ok(v_found.clone());
}
static SIG__figures_in: rt::Sig = rt::Sig { name: "_figures_in", params: &["answer"], positional: 1, vararg: false, kwarg: false };

/// The figure is a rate rather than an amount: "0.75g per kilo of body weight", "2% of it".
///
/// "how much protein should i eat" answered "0.75g per kilo ... roughly 50g for a 65kg adult",
/// and 60g of protein was called "past the 0.75g that answer named". A rate is not a figure to be
/// over or under; the worked example beside it is, and this reading does not pick it out.
pub fn _a_rate(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_end = a[1].clone();
    return Ok(V::Bool(rt::truthy(&rt::b(B::re_match, &[rt::k(K + 28).clone(), rt::slice(&v_answer, &v_end, &rt::add(&v_end, &V::Int(24))?, &V::None)?, V::Int(2)], &[])?)));
}
static SIG__a_rate: rt::Sig = rt::Sig { name: "_a_rate", params: &["answer", "end"], positional: 2, vararg: false, kwarg: false };

/// A unit of another kind sits right after the figure, so the figure is not this kind's.
///
/// "three or four runs a week" is a count of runs; read as kilometres it turned "i run 10k every
/// day" into "more than the three or four km that answer named".
pub fn _another_kind_follows(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_end = a[1].clone();
    let mut v_family = a[2].clone();
    let mut v_following = V::Undef;
    v_following = rt::b(B::re_match, &[rt::add(&rt::add(rt::k(K + 29 /* \\s*( */), &rt::join(rt::k(K + 14 /* | */), { let mut l130: Vec<V> = Vec::new();
    for x131 in rt::iter(&rt::g(n::G__AMOUNTS))? {
    let u132 = rt::unpack(&x131, 2)?;
    let v__f = u132[0].clone();
    let v_p = u132[1].clone();
    l130.push(v_p.clone());
    }
l130 })?)?, rt::k(K + 27 /* )\\b */))?, rt::slice(&v_answer, &v_end, &V::None, &V::None)?, V::Int(2)], &[])?;
    return Ok(V::Bool((rt::truthy(&v_following) && !rt::eq(&self::_amount_family(&[rt::method(&v_following, "group", &[V::Int(1)], &[])?])?, &v_family))));
}
static SIG__another_kind_follows: rt::Sig = rt::Sig { name: "_another_kind_follows", params: &["answer", "end", "family"], positional: 3, vararg: false, kwarg: false };

/// A range of numbers said without a unit, near enough their own figure to be about it.
///
/// "most adults need seven to nine" is the range a line about five hours is measured against.
/// "7,000 to 8,000 steps" in an answer about walking is a range in another unit entirely, and a
/// range that far from their own number is not the figure they are being compared with.
pub fn _near_bare_range(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_mine = a[1].clone();
    let mut v_family = a[2].clone();
    let mut v_match = V::Undef;
    let mut v_low = V::Undef;
    let mut v_high = V::Undef;
    'l134: for x133 in rt::iter(&rt::b(B::re_finditer, &[rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 12 /* ( */), &rt::g(n::G__COUNT_WORD))?, rt::k(K + 24 /* )\\s*(?:to|and|or|\\u2013|-)\\s*( */))?, &rt::g(n::G__COUNT_WORD))?, rt::k(K + 27 /* )\\b */))?, v_answer.clone(), V::Int(2)], &[])?)? {
        v_match = x133;
        let p135_0 = self::_a_value(&[rt::method(&v_match, "group", &[V::Int(1)], &[])?])?;
        let p135_1 = self::_a_value(&[rt::method(&v_match, "group", &[V::Int(2)], &[])?])?;
        v_low = p135_0;
        v_high = p135_1;
        if !(rt::truthy(&v_low) && rt::truthy(&v_high) && rt::lt(&v_low, &v_high)?) {
            continue 'l134;
        }
        if (!rt::is_none(&v_mine) && !(rt::le(&v_low, &rt::mul(&v_mine, &V::Int(3))?)? && rt::le(&v_mine, &rt::mul(&v_high, &V::Int(3))?)?)) {
            continue 'l134;
        }
        if (rt::truthy(&v_family) && rt::truthy(&self::_another_kind_follows(&[v_answer.clone(), rt::method(&v_match, "end", &[], &[])?, v_family.clone()])?)) {
            continue 'l134;
        }
        if rt::truthy(&self::_a_rate(&[v_answer.clone(), rt::method(&v_match, "end", &[], &[])?])?) {
            continue 'l134;
        }
        return Ok(V::tuple(vec![v_low.clone(), v_high.clone(), rt::method(&rt::method(&v_match, "group", &[V::Int(0)], &[])?, "strip", &[rt::k(K + 11 /*  .,!? */).clone()], &[])?]));
    }
    return Ok(V::None);
}
static SIG__near_bare_range: rt::Sig = rt::Sig { name: "_near_bare_range", params: &["answer", "mine", "family"], positional: 3, vararg: false, kwarg: false };

/// The aim with its unit said, when the answer named the range without one.
///
/// "most adults need seven to nine" is a range about hours, and answering "you are short of the
/// seven to nine that answer named" leaves out the thing that is counted. A range that is
/// followed by a unit of another kind is that other kind's range: "three or four runs a week" is
/// a count of runs, and saying it in kilometres turned a 10k a day into "more than the three or
/// four km that answer named".
pub fn _with_its_unit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_aim = a[0].clone();
    let mut v_family = a[1].clone();
    let mut v_high = a[2].clone();
    let mut v_answer = a[3].clone();
    let mut v_pattern = V::Undef;
    let mut v_at = V::Undef;
    let mut v_units = V::Undef;
    v_pattern = rt::get(&rt::b(B::dict, &[rt::g(n::G__AMOUNTS)], &[])?, &v_family)?;
    if (!rt::truthy(&v_pattern) || rt::truthy(&rt::b(B::re_search, &[v_pattern.clone(), v_aim.clone(), V::Int(2)], &[])?)) {
        return Ok(v_aim.clone());
    }
    if (rt::contains(rt::k(K + 30), &v_family)? && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 31 /* \\b(?:minutes?|mins?|hours?|hrs?)\\b */).clone(), v_aim.clone(), V::Int(2)], &[])?)) {
        return Ok(v_aim.clone());
    }
    v_at = rt::method(&v_answer, "find", &[v_aim.clone()], &[])?;
    if (rt::ge(&v_at, &V::Int(0))? && rt::truthy(&self::_another_kind_follows(&[v_answer.clone(), rt::add(&v_at, &V::int(rt::len(&v_aim)?))?, v_family.clone()])?)) {
        return Ok(v_aim.clone());
    }
    v_units = rt::get(&rt::g(n::G__UNIT_SAID), &v_family)?;
    if !rt::truthy(&v_units) {
        return Ok(v_aim.clone());
    }
    return Ok(rt::add(&rt::add(&v_aim, rt::k(K + 22 /*   */))?, &if rt::eq(&v_high, &V::Int(1)) { rt::index(&v_units, &V::Int(0))? } else { rt::index(&v_units, &V::Int(1))? })?);
}
static SIG__with_its_unit: rt::Sig = rt::Sig { name: "_with_its_unit", params: &["aim", "family", "high", "answer"], positional: 4, vararg: false, kwarg: false };

pub fn _the_number(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_whole = V::Undef;
    v_whole = if rt::truthy(&rt::method(&rt::b(B::float, &[v_value.clone()], &[])?, "is_integer", &[], &[])?) { rt::b(B::int, &[v_value.clone()], &[])? } else { v_value.clone() };
    return Ok(rt::str(&v_whole));
}
static SIG__the_number: rt::Sig = rt::Sig { name: "_the_number", params: &["value"], positional: 1, vararg: false, kwarg: false };

/// Where the amount they gave stands against the figure the last answer named, or None.
pub fn enough_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_more = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_too_much = V::Undef;
    let mut v_purse_reply = V::Undef;
    let mut v_said = V::Undef;
    let mut v_given = V::Undef;
    let mut v_line_text = V::Undef;
    let mut v_found = V::Undef;
    let mut v_mine_values = V::Undef;
    let mut v_reply = V::Undef;
    if !rt::isa(&v_text, &[B::str]) {
        return Ok(V::None);
    }
    v_more = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_HOW_MORE), "search", &[v_text.clone()], &[])?));
    if (!rt::truthy(&v_more) && !rt::truthy(&rt::method(&rt::g(n::G_ENOUGH_ASK), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 32 /* turns */))? } else { V::None };
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(V::None);
    }
    v_last = if rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict]) { rt::index(&v_turns, &V::Int(-1))? } else { V::dict(rt::Dict::default()) };
    if !(rt::truthy(&rt::get(&v_last, rt::k(K + 33 /* bot */))?) || false) {
        return Ok(V::None);
    }
    v_too_much = V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 34 /* \\btoo (?:much|often|many)\\b */).clone(), v_text.clone(), V::Int(2)], &[])?));
    let _ = rt::import_from(crate::memory::ID, "purse")?;
    v_purse_reply = crate::memory::purse::against_the_bands(&[v_text.clone(), v_turns.clone()])?;
    if rt::truthy(&v_purse_reply) {
        return Ok(v_purse_reply.clone());
    }
    v_said = rt::k(K + 0 /*  */).clone();
    v_given = V::list(vec![]);
    'l141: for x137 in rt::iter(&rt::add(&V::list(vec![v_text.clone()]), &V::list({ let mut l138: Vec<V> = Vec::new();
    for x139 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
    let v_t = x139;
    l138.push(rt::str(&{ let o140 = rt::get(&v_t, rt::k(K + 35 /* user */))?; if rt::truthy(&o140) { o140 } else { rt::k(K + 0 /*  */).clone() } }));
    }
l138 }))?)? {
        v_line_text = x137;
        v_found = V::list({ let mut l142: Vec<V> = Vec::new();
        for x143 in rt::iter(&self::_amounts(&[v_line_text.clone()])?)? {
        let v_item = x143;
        if !rt::truthy(&rt::index(&v_item, &V::Int(1))?) { continue; }
        l142.push(v_item.clone());
        }
l142 });
        if rt::truthy(&v_found) {
            v_given = v_found.clone();
            v_said = crate::memory::spoken::_spoken_as_numbers(&[v_line_text.clone()])?;
            break 'l141;
        }
    }
    if !rt::truthy(&v_given) {
        return Ok(self::_enough_bare(&[v_turns.clone(), v_text.clone(), v_more.clone(), v_too_much.clone()])?);
    }
    v_mine_values = V::set({ let mut t144 = rt::Set::default();
    for x145 in rt::iter(&v_given)? {
    let u146 = rt::unpack(&x145, 3)?;
    let v_value = u146[0].clone();
    let v__family = u146[1].clone();
    let v__said = u146[2].clone();
    let y144 = v_value.clone();
    rt::set_put(&mut t144, y144)?;
    }
t144 });
    v_reply = self::_enough_against(&[self::_candidate_answers(&[v_turns.clone(), v_mine_values.clone()])?, v_given.clone(), v_mine_values.clone(), v_said.clone(), v_more.clone(), v_too_much.clone(), V::Bool(false)])?;
    return Ok(v_reply.clone());
}
static SIG_enough_reply: rt::Sig = rt::Sig { name: "enough_reply", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The reading for a figure the person gave without a unit, or None.
///
/// Their line says the number and the answer says the kind of amount: "i eat 1200" against
/// "roughly 2,000 to 2,500 calories a day". Nothing is read from an answer whose range is not
/// near enough their number to be about it, and a small bare number is left alone.
pub fn _enough_bare(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_turns = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_more = a[2].clone();
    let mut v_too_much = a[3].clone();
    let mut v_mine = V::Undef;
    let mut v_line_text = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_answer = V::Undef;
    let mut v_found = V::Undef;
    let mut v_low = V::Undef;
    let mut v_high = V::Undef;
    let mut v_aim = V::Undef;
    let mut v_spoken = V::Undef;
    let mut v_gap = V::Undef;
    v_mine = V::Int(0);
    'l151: for x147 in rt::iter(&rt::add(&V::list(vec![v_text.clone()]), &V::list({ let mut l148: Vec<V> = Vec::new();
    for x149 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
    let v_t = x149;
    l148.push(rt::str(&{ let o150 = rt::get(&v_t, rt::k(K + 35 /* user */))?; if rt::truthy(&o150) { o150 } else { rt::k(K + 0 /*  */).clone() } }));
    }
l148 }))?)? {
        v_line_text = x147;
        v_bare = V::list({ let mut l152: Vec<V> = Vec::new();
        for x153 in rt::iter(&self::_bare_figures(&[v_line_text.clone()])?)? {
        let v_value = x153;
        if !rt::ge(&v_value, &V::Int(100))? { continue; }
        l152.push(v_value.clone());
        }
l152 });
        if rt::truthy(&v_bare) {
            v_mine = rt::index(&v_bare, &V::Int(0))?;
            break 'l151;
        }
    }
    if !rt::truthy(&v_mine) {
        return Ok(V::None);
    }
    'l155: for x154 in rt::iter(&self::_candidate_answers(&[v_turns.clone(), rt::set(vec![v_mine.clone()])?])?)? {
        v_answer = x154;
        v_found = self::_range_near(&[v_answer.clone(), v_mine.clone()])?;
        if !rt::truthy(&v_found) {
            continue 'l155;
        }
        let p156_0 = rt::index(&v_found, &V::Int(0))?;
        let p156_1 = rt::index(&v_found, &V::Int(1))?;
        v_low = p156_0;
        v_high = p156_1;
        v_aim = rt::add(&rt::lower(&rt::index(&rt::index(&v_found, &V::Int(2))?, &V::Int(0))?)?, &rt::slice(&rt::index(&v_found, &V::Int(2))?, &V::Int(1), &V::None, &V::None)?)?;
        v_spoken = self::_the_number(&[v_mine.clone()])?;
        if rt::eq_str(&v_spoken, "1") {
            v_spoken = rt::k(K + 37 /* one */).clone();
        }
        if rt::truthy(&v_more) {
            v_gap = rt::sub(&v_low, &v_mine)?;
            if rt::le(&v_gap, &V::Int(0))? {
                return Ok(rt::rem(rt::k(K + 38 /* None - %s is already at the %s that answer named. */), &V::tuple(vec![v_spoken.clone(), v_aim.clone()]))?);
            }
            return Ok(rt::rem(rt::k(K + 39 /* %s more would put you at the %s that answer named. */), &V::tuple(vec![self::_the_number(&[rt::b(B::round, &[v_gap.clone(), V::Int(1)], &[])?])?, v_aim.clone()]))?);
        }
        if rt::lt(&v_mine, &v_low)? {
            return Ok(rt::rem(rt::k(K + 40 /* %s is short of the %s that answer named. */), &V::tuple(vec![v_spoken.clone(), v_aim.clone()]))?);
        }
        if rt::gt(&v_mine, &v_high)? {
            return Ok(rt::rem(rt::k(K + 41), &V::tuple(vec![v_spoken.clone(), v_aim.clone()]))?);
        }
        return Ok(rt::rem(rt::k(K + 42 /* No - %s is inside the %s that answer named, so you are fine. */), &V::tuple(vec![v_spoken.clone(), v_aim.clone()]))?);
    }
    Ok(V::None)
}
static SIG__enough_bare: rt::Sig = rt::Sig { name: "_enough_bare", params: &["turns", "text", "more", "too_much"], positional: 4, vararg: false, kwarg: false };

/// The range in the answer near enough their number to be about it, its unit included.
///
/// "7,000 to 8,000 steps" is not the figure a line about 1,200 calories is measured against, so
/// a range three times away from their number either side is passed over. A range said with its
/// unit ("2,000 to 2,500 calories") is read before one said without ("seven to nine").
pub fn _range_near(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_mine = a[1].clone();
    let mut v_units = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_match = V::Undef;
    let mut v_low = V::Undef;
    let mut v_high = V::Undef;
    v_units = rt::join(rt::k(K + 14 /* | */), { let mut l157: Vec<V> = Vec::new();
    for x158 in rt::iter(&rt::g(n::G__AMOUNTS))? {
    let u159 = rt::unpack(&x158, 2)?;
    let v__family = u159[0].clone();
    let v_pattern = u159[1].clone();
    l157.push(v_pattern.clone());
    }
l157 })?;
    'l161: for x160 in rt::iter(&V::tuple(vec![rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 12 /* ( */), &rt::g(n::G__COUNT_WORD))?, rt::k(K + 24 /* )\\s*(?:to|and|or|\\u2013|-)\\s*( */))?, &rt::g(n::G__COUNT_WORD))?, rt::k(K + 43 /* )\\s*(?: */))?, &v_units)?, rt::k(K + 27 /* )\\b */))?, rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 12 /* ( */), &rt::g(n::G__COUNT_WORD))?, rt::k(K + 24 /* )\\s*(?:to|and|or|\\u2013|-)\\s*( */))?, &rt::g(n::G__COUNT_WORD))?, rt::k(K + 27 /* )\\b */))?]))? {
        v_pattern = x160;
        'l163: for x162 in rt::iter(&rt::b(B::re_finditer, &[v_pattern.clone(), v_answer.clone(), V::Int(2)], &[])?)? {
            v_match = x162;
            let p164_0 = self::_a_value(&[rt::method(&v_match, "group", &[V::Int(1)], &[])?])?;
            let p164_1 = self::_a_value(&[rt::method(&v_match, "group", &[V::Int(2)], &[])?])?;
            v_low = p164_0;
            v_high = p164_1;
            if !(rt::truthy(&v_low) && rt::truthy(&v_high) && rt::lt(&v_low, &v_high)?) {
                continue 'l163;
            }
            if !(rt::le(&v_low, &rt::mul(&v_mine, &V::Int(3))?)? && rt::le(&v_mine, &rt::mul(&v_high, &V::Int(3))?)?) {
                continue 'l163;
            }
            return Ok(V::tuple(vec![v_low.clone(), v_high.clone(), rt::method(&rt::method(&v_match, "group", &[V::Int(0)], &[])?, "strip", &[rt::k(K + 11 /*  .,!? */).clone()], &[])?]));
        }
    }
    return Ok(V::None);
}
static SIG__range_near: rt::Sig = rt::Sig { name: "_range_near", params: &["answer", "mine"], positional: 2, vararg: false, kwarg: false };

/// Every number in the line that is not part of an amount with a unit.
pub fn _bare_figures(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_with_unit = V::Undef;
    let mut v_out = V::Undef;
    let mut v_match = V::Undef;
    let mut v_value = V::Undef;
    v_with_unit = V::list({ let mut l165: Vec<V> = Vec::new();
    for x166 in rt::iter(&rt::b(B::re_finditer, &[rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 12 /* ( */), &rt::g(n::G__COUNT_WORD))?, rt::k(K + 44 /* )\\s*(?:-\\s*)?(?: */))?, &rt::join(rt::k(K + 14 /* | */), { let mut l167: Vec<V> = Vec::new();
    for x168 in rt::iter(&rt::g(n::G__AMOUNTS))? {
    let u169 = rt::unpack(&x168, 2)?;
    let v__family = u169[0].clone();
    let v_pattern = u169[1].clone();
    l167.push(v_pattern.clone());
    }
l167 })?)?, rt::k(K + 15 /* ) */))?, { let o170 = v_text.clone(); if rt::truthy(&o170) { o170 } else { rt::k(K + 0 /*  */).clone() } }, V::Int(2)], &[])?)? {
    let v_match = x166;
    l165.push(V::tuple(vec![rt::method(&v_match, "start", &[], &[])?, rt::method(&v_match, "end", &[], &[])?]));
    }
l165 });
    v_out = V::list(vec![]);
    'l173: for x171 in rt::iter(&rt::b(B::re_finditer, &[rt::add(&rt::add(rt::k(K + 12 /* ( */), &rt::g(n::G__COUNT_WORD))?, rt::k(K + 15 /* ) */))?, { let o172 = v_text.clone(); if rt::truthy(&o172) { o172 } else { rt::k(K + 0 /*  */).clone() } }, V::Int(2)], &[])?)? {
        v_match = x171;
        if { let mut r174 = false;
        'g174: for x175 in rt::iter(&v_with_unit)? {
        let u176 = rt::unpack(&x175, 2)?;
        let v_start = u176[0].clone();
        let v_end = u176[1].clone();
        if (rt::le(&v_start, &rt::method(&v_match, "start", &[], &[])?)? && rt::le(&rt::method(&v_match, "end", &[], &[])?, &v_end)?) { r174 = true; break 'g174; }
        }
r174 } {
            continue 'l173;
        }
        v_value = self::_a_value(&[rt::method(&v_match, "group", &[V::Int(1)], &[])?])?;
        if rt::truthy(&v_value) {
            let _ = rt::method(&v_out, "append", &[v_value.clone()], &[])?;
        }
    }
    return Ok(v_out.clone());
}
static SIG__bare_figures: rt::Sig = rt::Sig { name: "_bare_figures", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The bot answers to read a figure out of, newest first, up to three turns back.
///
/// The last answer is often the store saying their figure back ("Got it - you have 9 grams a
/// day") and the answer that named the range is the one before it, so an answer whose only
/// figures are the person's own is a receipt and is stepped over. Reading no further than three
/// turns keeps the figure and the range about the same thing.
pub fn _candidate_answers(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_turns = a[0].clone();
    let mut v_mine_values = a[1].clone();
    let mut v_out = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_answer = V::Undef;
    v_out = V::list(vec![]);
    'l178: for x177 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_turns, &V::Int(-3), &V::None, &V::None)?], &[])?)? {
        v_turn = x177;
        v_answer = if rt::isa(&v_turn, &[B::dict]) { rt::str(&{ let o179 = rt::get(&v_turn, rt::k(K + 33 /* bot */))?; if rt::truthy(&o179) { o179 } else { rt::k(K + 0 /*  */).clone() } }) } else { rt::k(K + 0 /*  */).clone() };
        if !rt::truthy(&v_answer) {
            continue 'l178;
        }
        if (rt::truthy(&v_mine_values) && !rt::truthy(&V::list({ let mut l180: Vec<V> = Vec::new();
        for x181 in rt::iter(&self::_figures_in(&[v_answer.clone()])?)? {
        let v_figure = x181;
        if !!rt::contains(&v_mine_values, &v_figure)? { continue; }
        l180.push(v_figure.clone());
        }
l180 }))) {
            continue 'l178;
        }
        let _ = rt::method(&v_out, "append", &[v_answer.clone()], &[])?;
    }
    return Ok(v_out.clone());
}
static SIG__candidate_answers: rt::Sig = rt::Sig { name: "_candidate_answers", params: &["turns", "mine_values"], positional: 2, vararg: false, kwarg: false };

/// The reply for the best of `answers`, or None when none of them names a figure to aim at.
pub fn _enough_against(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answers = a[0].clone();
    let mut v_given = a[1].clone();
    let mut v_mine_values = a[2].clone();
    let mut v_said = a[3].clone();
    let mut v_more = a[4].clone();
    let mut v_too_much = a[5].clone();
    let mut v_quoted_ok = a[6].clone();
    let mut v_quoted = V::Undef;
    let mut v_answer = V::Undef;
    let mut v_value = V::Undef;
    let mut v_family = V::Undef;
    let mut v_spoken = V::Undef;
    let mut v_period = V::Undef;
    let mut v_read_family = V::Undef;
    let mut v_read_value = V::Undef;
    let mut v_target = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_theirs = V::Undef;
    let mut v_factor = V::Undef;
    let mut v_other = V::Undef;
    let mut v_low = V::Undef;
    let mut v_high = V::Undef;
    let mut v_aim = V::Undef;
    let mut v_gap = V::Undef;
    let mut v_units = V::Undef;
    let mut v_said_unit = V::Undef;
    let mut v_amount = V::Undef;
    let mut v_at = V::Undef;
    v_quoted = V::None;
    'l183: for x182 in rt::iter(&v_answers)? {
        v_answer = x182;
        'l185: for x184 in rt::iter(&v_given)? {
            let w186 = x184;
            let u186 = rt::unpack(&w186, 3)?;
            v_value = u186[0].clone();
            v_family = u186[1].clone();
            v_spoken = u186[2].clone();
            if !rt::truthy(&v_family) {
                continue 'l185;
            }
            if rt::truthy(&self::_periods_disagree(&[self::_a_period_near(&[v_said.clone(), v_spoken.clone()])?, self::_the_period_of_the_answer(&[v_answer.clone()])?, self::_the_periods_the_answer_says(&[v_answer.clone()])?])?) {
                continue 'l185;
            }
            if (rt::contains(rt::k(K + 30), &v_family)? && rt::truthy(&rt::method(&rt::g(n::G__A_TEMPERATURE), "search", &[v_answer.clone()], &[])?)) {
                continue 'l185;
            }
            if rt::truthy(&rt::method(&rt::g(n::G__A_DOCTOR), "search", &[v_answer.clone()], &[])?) {
                continue 'l185;
            }
            v_period = self::_a_period_near(&[v_said.clone(), v_spoken.clone()])?;
            let p187_0 = v_family.clone();
            let p187_1 = v_value.clone();
            v_read_family = p187_0;
            v_read_value = p187_1;
            v_target = self::_target(&[v_answer.clone(), v_family.clone(), v_value.clone(), V::Bool(true), v_period.clone()])?;
            if !rt::truthy(&v_target) {
                v_target = self::_the_aim_that_is_their_number(&[v_answer.clone(), v_family.clone(), v_value.clone()])?;
            }
            if !rt::truthy(&v_target) {
                'l189: for x188 in rt::iter(&rt::method(&rt::g(n::G__CONVERT), "items", &[], &[])?)? {
                    let w190 = x188;
                    let u190 = rt::unpack(&w190, 2)?;
                    let w191 = u190[0].clone();
                    let u191 = rt::unpack(&w191, 2)?;
                    v_mine = u191[0].clone();
                    v_theirs = u191[1].clone();
                    v_factor = u190[1].clone();
                    if !rt::eq(&v_mine, &v_family) {
                        continue 'l189;
                    }
                    v_other = self::_target(&[v_answer.clone(), v_theirs.clone(), V::None, V::Bool(false), v_period.clone()])?;
                    if !rt::truthy(&v_other) {
                        v_other = self::_the_aim_that_is_their_number(&[v_answer.clone(), v_theirs.clone(), rt::b(B::round, &[rt::div(&v_value, &v_factor)?, V::Int(4)], &[])?])?;
                    }
                    if rt::truthy(&v_other) {
                        v_target = V::tuple(vec![rt::mul(&rt::index(&v_other, &V::Int(0))?, &v_factor)?, rt::mul(&rt::index(&v_other, &V::Int(1))?, &v_factor)?, rt::index(&v_other, &V::Int(2))?]);
                        let p192_0 = v_theirs.clone();
                        let p192_1 = rt::b(B::round, &[rt::div(&v_value, &v_factor)?, V::Int(4)], &[])?;
                        v_read_family = p192_0;
                        v_read_value = p192_1;
                        break 'l189;
                    }
                }
            }
            if !rt::truthy(&v_target) {
                continue 'l185;
            }
            if (!rt::truthy(&v_quoted_ok) && rt::truthy(&v_spoken) && rt::contains(&rt::lower(&{ let o193 = rt::index(&v_target, &V::Int(2))?; if rt::truthy(&o193) { o193 } else { rt::k(K + 0 /*  */).clone() } })?, &rt::lower(&v_spoken)?)? && rt::lt(&rt::b(B::abs, &[rt::sub(&rt::index(&v_target, &V::Int(0))?, &v_value)?], &[])?, &V::Float(1e-09))? && rt::lt(&rt::b(B::abs, &[rt::sub(&rt::index(&v_target, &V::Int(1))?, &v_value)?], &[])?, &V::Float(1e-09))? && !rt::truthy(&rt::method(&rt::g(n::G__AIM_CUE), "search", &[v_answer.clone()], &[])?)) {
                if rt::is_none(&v_quoted) {
                    v_quoted = V::tuple(vec![v_answer.clone(), V::list(vec![V::tuple(vec![v_value.clone(), v_family.clone(), v_spoken.clone()])])]);
                }
                continue 'l185;
            }
            if rt::gt(&V::int(rt::len(&self::_aims_named(&[v_answer.clone(), v_read_value.clone(), v_read_family.clone()])?)?), &V::Int(2))? {
                continue 'l185;
            }
            if (rt::le(&V::int(rt::len(&rt::split(&v_answer)?)?), &V::Int(12))? && (rt::contains(&rt::lower(&v_said)?, &rt::lower(&rt::index(&v_target, &V::Int(2))?)?)? || rt::contains(&rt::lower(&v_answer)?, &rt::lower(&v_spoken)?)?)) {
                continue 'l185;
            }
            if (rt::truthy(&v_mine_values) && !rt::truthy(&V::list({ let mut l194: Vec<V> = Vec::new();
            for x195 in rt::iter(&self::_figures_in(&[v_answer.clone()])?)? {
            let v_figure = x195;
            if !!rt::contains(&v_mine_values, &v_figure)? { continue; }
            l194.push(v_figure.clone());
            }
l194 }))) {
                continue 'l185;
            }
            let p196_0 = rt::index(&v_target, &V::Int(0))?;
            let p196_1 = rt::index(&v_target, &V::Int(1))?;
            v_low = p196_0;
            v_high = p196_1;
            if rt::truthy(&self::_too_far_to_compare(&[v_value.clone(), v_low.clone(), v_high.clone()])?) {
                continue 'l185;
            }
            v_aim = rt::add(&rt::lower(&rt::index(&rt::index(&v_target, &V::Int(2))?, &V::Int(0))?)?, &rt::slice(&rt::index(&v_target, &V::Int(2))?, &V::Int(1), &V::None, &V::None)?)?;
            v_aim = self::_with_its_unit(&[v_aim.clone(), v_family.clone(), v_high.clone(), v_answer.clone()])?;
            if rt::truthy(&v_more) {
                v_gap = rt::sub(&v_low, &v_value)?;
                if rt::le(&v_gap, &V::Int(0))? {
                    return Ok(rt::rem(rt::k(K + 45 /* None - %s is already %s the %s that answer named. */), &V::tuple(vec![v_spoken.clone(), if rt::le(&v_value, &v_high)? { rt::k(K + 46 /* at */).clone() } else { rt::k(K + 47 /* past */).clone() }, v_aim.clone()]))?);
                }
                v_units = rt::get(&rt::g(n::G__UNIT_SAID), &v_family)?;
                if !rt::truthy(&v_units) {
                    continue 'l185;
                }
                v_said_unit = if rt::eq(&v_gap, &V::Int(1)) { rt::index(&v_units, &V::Int(0))? } else { rt::index(&v_units, &V::Int(1))? };
                v_amount = self::_the_number(&[rt::b(B::round, &[v_gap.clone(), V::Int(1)], &[])?])?;
                if rt::eq_str(&v_amount, "1") {
                    v_amount = rt::k(K + 37 /* one */).clone();
                } else {
                    if rt::contains(rt::k(K + 48), &v_amount)? {
                        v_amount = rt::method(&rt::g(n::G_NUMBER_WORDS), "get", &[rt::b(B::int, &[v_amount.clone()], &[])?, v_amount.clone()], &[])?;
                    }
                }
                if rt::contains(rt::k(K + 16), &v_family)? {
                    return Ok(rt::rem(rt::k(K + 49 /* %s more %s would put you at the %s that answer named. */), &V::tuple(vec![rt::add(&rt::method(&rt::index(&v_amount, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_amount, &V::Int(1), &V::None, &V::None)?)?, v_said_unit.clone(), v_aim.clone()]))?);
                }
                return Ok(rt::rem(rt::k(K + 50 /* Another %s %s would put you at the %s that answer named. */), &V::tuple(vec![v_amount.clone(), v_said_unit.clone(), v_aim.clone()]))?);
            }
            if rt::truthy(&v_too_much) {
                if rt::gt(&v_value, &v_high)? {
                    if rt::truthy(&rt::method(&rt::g(n::G__A_LIMIT), "search", &[v_answer.clone()], &[])?) {
                        return Ok(rt::rem(rt::k(K + 51), &v_aim)?);
                    }
                    return Ok(rt::rem(rt::k(K + 52 /* That is more than the %s that answer named. */), &v_aim)?);
                }
                if { let c197_0 = v_low.clone(); let c197_1 = v_value.clone(); rt::le(&c197_0, &c197_1)? && { let c197_2 = v_high.clone(); rt::le(&c197_1, &c197_2)? } } {
                    return Ok(rt::rem(rt::k(K + 42 /* No - %s is inside the %s that answer named, so you are fine. */), &V::tuple(vec![rt::add(&rt::method(&rt::index(&v_spoken, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_spoken, &V::Int(1), &V::None, &V::None)?)?, v_aim.clone()]))?);
                }
                continue 'l185;
            }
            if rt::gt(&v_value, &v_high)? {
                return Ok(rt::rem(rt::k(K + 41), &V::tuple(vec![rt::add(&rt::method(&rt::index(&v_spoken, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_spoken, &V::Int(1), &V::None, &V::None)?)?, v_aim.clone()]))?);
            }
            if rt::ge(&v_value, &v_high)? {
                v_at = if rt::gt(&v_high, &v_low)? { rt::k(K + 53 /* at the top of */).clone() } else { rt::k(K + 46 /* at */).clone() };
                return Ok(rt::rem(rt::k(K + 54 /* %s is %s the %s that answer named, so you are there already. */), &V::tuple(vec![rt::add(&rt::method(&rt::index(&v_spoken, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_spoken, &V::Int(1), &V::None, &V::None)?)?, v_at.clone(), v_aim.clone()]))?);
            }
            if { let c198_0 = v_low.clone(); let c198_1 = v_value.clone(); rt::le(&c198_0, &c198_1)? && { let c198_2 = v_high.clone(); rt::lt(&c198_1, &c198_2)? } } {
                return Ok(rt::rem(rt::k(K + 55 /* %s is inside the %s that answer named, so you are fine. */), &V::tuple(vec![rt::add(&rt::method(&rt::index(&v_spoken, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_spoken, &V::Int(1), &V::None, &V::None)?)?, v_aim.clone()]))?);
            }
            if rt::contains(rt::k(K + 16), &v_family)? {
                return Ok(rt::rem(rt::k(K + 56), &V::tuple(vec![rt::add(&rt::method(&rt::index(&v_spoken, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_spoken, &V::Int(1), &V::None, &V::None)?)?, v_aim.clone()]))?);
            }
            return Ok(rt::rem(rt::k(K + 40 /* %s is short of the %s that answer named. */), &V::tuple(vec![rt::add(&rt::method(&rt::index(&v_spoken, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_spoken, &V::Int(1), &V::None, &V::None)?)?, v_aim.clone()]))?);
        }
    }
    if rt::truthy(&v_quoted) {
        return Ok(self::_enough_against(&[V::list(vec![rt::index(&v_quoted, &V::Int(0))?]), rt::index(&v_quoted, &V::Int(1))?, v_mine_values.clone(), v_said.clone(), v_more.clone(), v_too_much.clone(), V::Bool(true)])?);
    }
    return Ok(V::None);
}
static SIG__enough_against: rt::Sig = rt::Sig { name: "_enough_against", params: &["answers", "given", "mine_values", "said", "more", "too_much", "quoted_ok"], positional: 7, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_units, rt::import_from(crate::knowledge::ID, "units")?);
    rt::gset(n::G__spoken_as_numbers, rt::import_from(crate::memory::spoken::ID, "_spoken_as_numbers")?);
    rt::gset(n::G_NUMBER_WORDS, rt::import_from(crate::memory::store_lines::ID, "NUMBER_WORDS")?);
    rt::gset(n::G__AMOUNTS, rt::import_from(crate::memory::store_lines::ID, "_AMOUNTS")?);
    rt::gset(n::G__AMOUNT_WORDS, rt::import_from(crate::memory::store_lines::ID, "_AMOUNT_WORDS")?);
    rt::gset(n::G__COUNT_WORD, rt::import_from(crate::memory::store_lines::ID, "_COUNT_WORD")?);
    rt::gset(n::G__CONVERT, rt::import_from(crate::memory::store_lines::ID, "_CONVERT")?);
    rt::gset(n::G__UNIT_SAID, rt::import_from(crate::memory::store_lines::ID, "_UNIT_SAID")?);
    rt::gset(n::G__WEEKLY, rt::import_from(crate::memory::store_lines::ID, "_WEEKLY")?);
    rt::gset(n::G_ENOUGH_ASK, rt::pattern(rt::k(K + 57), &V::Int(2))?);
    rt::gset(n::G_HOW_MORE, rt::pattern(rt::k(K + 58), &V::Int(2))?);
    rt::gset(n::G__A_DOCTOR, rt::pattern(rt::k(K + 59), &V::Int(2))?);
    rt::gset(n::G__A_LIMIT, rt::pattern(rt::k(K + 60), &V::Int(2))?);
    rt::gset(n::G__A_TEMPERATURE, rt::pattern(rt::k(K + 61), &V::Int(2))?);
    rt::gset(n::G__a_value, rt::def(&SIG__a_value, vec![], self::_a_value));
    rt::gset(n::G__amount_family, rt::def(&SIG__amount_family, vec![], self::_amount_family));
    rt::gset(n::G__HOURS_AND_MINUTES, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 12 /* ( */), &rt::g_checked(n::G__COUNT_WORD, "_COUNT_WORD")?)?, rt::k(K + 62 /* )\\s*(?:hours?|hrs?)\\s+( */))?, &rt::g_checked(n::G__COUNT_WORD, "_COUNT_WORD")?)?, rt::k(K + 63 /* )\\s*(?:minutes?|mins?)\\b */))?, &V::Int(2))?);
    rt::gset(n::G__A_PERIOD, rt::pattern(rt::k(K + 64 /* \\s*(?:a|an|per|each|every|most)\\s+(day|week|night|month)\\b */), &V::Int(2))?);
    rt::gset(n::G__period_after, rt::def(&SIG__period_after, vec![], self::_period_after));
    rt::gset(n::G__a_period_near, rt::def(&SIG__a_period_near, vec![], self::_a_period_near));
    rt::gset(n::G__the_period_of_the_answer, rt::def(&SIG__the_period_of_the_answer, vec![], self::_the_period_of_the_answer));
    rt::gset(n::G__the_periods_the_answer_says, rt::def(&SIG__the_periods_the_answer_says, vec![], self::_the_periods_the_answer_says));
    rt::gset(n::G__periods_disagree, rt::def(&SIG__periods_disagree, vec![V::Undef, V::Undef, rt::k(K + 65).clone()], self::_periods_disagree));
    rt::gset(n::G__TOO_FAR_ABOVE, V::Float(3.5));
    rt::gset(n::G__TOO_FAR_BELOW, V::Float(20.0));
    rt::gset(n::G__too_far_to_compare, rt::def(&SIG__too_far_to_compare, vec![], self::_too_far_to_compare));
    rt::gset(n::G__amounts, rt::def(&SIG__amounts, vec![], self::_amounts));
    rt::gset(n::G__target, rt::def(&SIG__target, vec![V::Undef, V::Undef, V::None, V::Bool(false), V::None], self::_target));
    rt::gset(n::G__AIM_CUE, rt::pattern(rt::k(K + 66), &V::Int(2))?);
    rt::gset(n::G__the_aim_that_is_their_number, rt::def(&SIG__the_aim_that_is_their_number, vec![], self::_the_aim_that_is_their_number));
    rt::gset(n::G__with_its_period, rt::def(&SIG__with_its_period, vec![], self::_with_its_period));
    rt::gset(n::G__the_periods_of, rt::def(&SIG__the_periods_of, vec![], self::_the_periods_of));
    rt::gset(n::G__aims_named, rt::def(&SIG__aims_named, vec![], self::_aims_named));
    rt::gset(n::G__PERIOD_WORDS, rt::const_set(rt::k(K + 67), true));
    rt::gset(n::G__A_WORD_AFTER, rt::pattern(rt::k(K + 68 /* (?:\\s+[a-z]+(?:-[a-z]+)?){1,4} */), &V::Int(0))?);
    rt::gset(n::G__counts_things, rt::def(&SIG__counts_things, vec![], self::_counts_things));
    rt::gset(n::G__figures_in, rt::def(&SIG__figures_in, vec![], self::_figures_in));
    rt::gset(n::G__a_rate, rt::def(&SIG__a_rate, vec![], self::_a_rate));
    rt::gset(n::G__another_kind_follows, rt::def(&SIG__another_kind_follows, vec![], self::_another_kind_follows));
    rt::gset(n::G__near_bare_range, rt::def(&SIG__near_bare_range, vec![V::Undef, V::Undef, V::None], self::_near_bare_range));
    rt::gset(n::G__with_its_unit, rt::def(&SIG__with_its_unit, vec![V::Undef, V::Undef, V::Undef, rt::k(K + 0 /*  */).clone()], self::_with_its_unit));
    rt::gset(n::G__the_number, rt::def(&SIG__the_number, vec![], self::_the_number));
    rt::gset(n::G_enough_reply, rt::def(&SIG_enough_reply, vec![], self::enough_reply));
    rt::gset(n::G__enough_bare, rt::def(&SIG__enough_bare, vec![], self::_enough_bare));
    rt::gset(n::G__range_near, rt::def(&SIG__range_near, vec![], self::_range_near));
    rt::gset(n::G__bare_figures, rt::def(&SIG__bare_figures, vec![], self::_bare_figures));
    rt::gset(n::G__candidate_answers, rt::def(&SIG__candidate_answers, vec![], self::_candidate_answers));
    rt::gset(n::G__enough_against, rt::def(&SIG__enough_against, vec![V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, V::Bool(false)], self::_enough_against));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
