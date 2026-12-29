//! Generated from `bot/memory/amounts.py` by tools/py2rs.py.
//!
//! A count the person reports, read against the count the last answer named.
//!
//! Advice names a figure to aim at ("six to eight glasses a day", "about 7,000 to 8,000 steps a day"),
//! and the next thing people do is say how they are doing against it: "i have about 4 glasses".
//! Nothing read the two together. The count in the answer is said with how often it is done, which
//! files it as a rate rather than an amount, so the person's own count of the same thing was answered
//! with a receipt, a search hedge or a greeting.
//!
//! The reading here is deliberately narrow:
//!
//! * the line is a count the person says they do, not a question about an amount (the ask patterns
//!   own those) and not a count of something else ("i have 3 children");
//! * the length they give is their own, not spent on something ("2 hours of meetings");
//! * the answer names one figure of that same thing, a range counting as one ("aim for 30 minutes a
//!   day, and 60 if you can manage it" is a list of choices, not one figure to aim at);
//! * and the figure is not the person's own number said back ("four glasses is on the short side").
//!
//! Then the person is told where they stand, and the turn after can ask for the gap: "how much more do
//! i need" names nothing of its own, and the counts read one turn earlier answer it.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 292;
const K: u32 = 55834;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 24192;
    pub const G__COUNT: u32 = 24193;
    pub const G__THINGS: u32 = 24194;
    pub const G_A_THEIR_OWN: u32 = 24195;
    pub const G_A_AN_ASK: u32 = 24196;
    pub const G_A_A_LENGTH_OF: u32 = 24197;
    pub const G__COUNT_WORDS: u32 = 24198;
    pub const G__a_value: u32 = 24199;
    pub const G__a_number: u32 = 24200;
    pub const G__counts: u32 = 24201;
    pub const G__the_period_at: u32 = 24202;
    pub const G_a_count_they_report: u32 = 24203;
    pub const G__the_figure_named: u32 = 24204;
    pub const G__the_periods_disagree: u32 = 24205;
    pub const G_against_the_last_answer: u32 = 24206;
    pub const G__the_figure_said: u32 = 24207;
    pub const G__a_mid_sentence: u32 = 24208;
    pub const G_A_CEILING: u32 = 24209;
    pub const G__the_aim_said: u32 = 24210;
    pub const G_the_comparison: u32 = 24211;
}


/// The number a count says: "4", "7,000", "six". None when it is not a count.
pub fn _a_value(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    v_word = rt::method(&rt::lower(&rt::strip(&{ let o1 = v_word.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } })?)?, "replace", &[rt::k(K + 1 /* , */).clone(), rt::k(K + 0 /*  */).clone()], &[])?;
    let r2: Result<(), rt::Exc> = 't2: {
        return Ok(rt::tr!('t2, rt::b(B::float, &[v_word.clone()], &[])));
        Ok(())
    };
    if let Err(e2) = r2 {
        if e2.is(&[rt::Kind::ValueError]) {
        } else
        {
        return Err(e2);
        }
    }
    return Ok(if rt::contains(&rt::method(&rt::g(n::G__COUNT_WORDS), "values", &[], &[])?, &v_word)? { rt::b(B::float, &[rt::add(&rt::method(&rt::b(B::list, &[rt::method(&rt::g(n::G__COUNT_WORDS), "values", &[], &[])?], &[])?, "index", &[v_word.clone()], &[])?, &V::Int(1))?], &[])? } else { V::None });
}
static SIG__a_value: rt::Sig = rt::Sig { name: "_a_value", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// A count as the reply says it: "two", "1,000".
pub fn _a_number(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    if (rt::eq(&v_value, &rt::b(B::int, &[v_value.clone()], &[])?) && rt::contains(&rt::g(n::G__COUNT_WORDS), &rt::b(B::int, &[v_value.clone()], &[])?)?) {
        return Ok(rt::index(&rt::g(n::G__COUNT_WORDS), &rt::b(B::int, &[v_value.clone()], &[])?)?);
    }
    return Ok(if rt::eq(&v_value, &rt::b(B::int, &[v_value.clone()], &[])?) { rt::method(rt::k(K + 2 /* {:,} */), "format", &[rt::b(B::int, &[v_value.clone()], &[])?], &[])? } else { rt::str(&v_value) });
}
static SIG__a_number: rt::Sig = rt::Sig { name: "_a_number", params: &["value"], positional: 1, vararg: false, kwarg: false };

/// Every figure said with a unit of the table, in the order it was said.
pub fn _counts(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_match = V::Undef;
    let mut v_value = V::Undef;
    v_found = V::list(vec![]);
    'l4: for x3 in rt::iter(&rt::g(n::G__THINGS))? {
        let w5 = x3;
        let u5 = rt::unpack(&w5, 2)?;
        v_thing = u5[0].clone();
        v_pattern = u5[1].clone();
        'l8: for x6 in rt::iter(&rt::b(B::re_finditer, &[rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 3 /* ( */), &rt::g(n::G__COUNT))?, rt::k(K + 4 /* )\\s*(?:-\\s*)?(?: */))?, &v_pattern)?, rt::k(K + 5 /* )\\b */))?, { let o7 = v_text.clone(); if rt::truthy(&o7) { o7 } else { rt::k(K + 0 /*  */).clone() } }, V::Int(2)], &[])?)? {
            v_match = x6;
            v_value = self::_a_value(&[rt::method(&v_match, "group", &[V::Int(1)], &[])?])?;
            if rt::is_none(&v_value) {
                continue 'l8;
            }
            let _ = rt::method(&v_found, "append", &[{ let mut d9 = rt::Dict::default();
rt::dict_put(&mut d9, rt::k(K + 6 /* at */).clone(), rt::method(&v_match, "start", &[], &[])?)?;
rt::dict_put(&mut d9, rt::k(K + 7 /* value */).clone(), v_value.clone())?;
rt::dict_put(&mut d9, rt::k(K + 8 /* thing */).clone(), v_thing.clone())?;
rt::dict_put(&mut d9, rt::k(K + 9 /* said */).clone(), rt::method(&rt::method(&v_match, "group", &[V::Int(0)], &[])?, "strip", &[rt::k(K + 10 /*  .,!? */).clone()], &[])?)?;
rt::dict_put(&mut d9, rt::k(K + 11 /* period */).clone(), self::_the_period_at(&[v_text.clone(), rt::method(&v_match, "end", &[], &[])?])?)?;
V::dict(d9) }], &[])?;
        }
    }
    let _ = rt::method(&v_found, "sort", &[], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["item"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    Ok(rt::index(&v_item, rt::k(K + 6 /* at */))?)
}) })])?;
    return Ok(v_found.clone());
}
static SIG__counts: rt::Sig = rt::Sig { name: "_counts", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The period said right after the figure ending at `at`, as "a day" or "a week".
pub fn _the_period_at(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_at = a[1].clone();
    let mut v_match = V::Undef;
    v_match = rt::b(B::re_match, &[rt::k(K + 12 /* \\s*(?:a|an|per|each|every|most)\\s+(day|week|night|month)\\b */).clone(), rt::slice(&{ let o10 = v_text.clone(); if rt::truthy(&o10) { o10 } else { rt::k(K + 0 /*  */).clone() } }, &v_at, &V::None, &V::None)?, V::Int(2)], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    return Ok(if rt::contains(rt::k(K + 13), &rt::lower(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?)? { rt::k(K + 14 /* a week */).clone() } else { rt::k(K + 15 /* a day */).clone() });
}
static SIG__the_period_at: rt::Sig = rt::Sig { name: "_the_period_at", params: &["text", "at"], positional: 2, vararg: false, kwarg: false };

/// {"value", "thing", "said", "period"} for a count the person reports, or None.
pub fn a_count_they_report(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    if (!rt::isa(&v_text, &[B::str]) || !rt::truthy(&rt::strip(&v_text)?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_AN_ASK), "search", &[v_text.clone()], &[])?) || !rt::truthy(&rt::method(&rt::g(n::G_A_THEIR_OWN), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_A_LENGTH_OF), "search", &[v_text.clone()], &[])?) {
        return Ok(V::None);
    }
    v_found = self::_counts(&[v_text.clone()])?;
    if !rt::eq(&V::int(rt::len(&v_found)?), &V::Int(1)) {
        return Ok(V::None);
    }
    return Ok(rt::index(&v_found, &V::Int(0))?);
}
static SIG_a_count_they_report: rt::Sig = rt::Sig { name: "a_count_they_report", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The one figure of `thing` the answer names, as {"low", "high", "said", "period"}.
pub fn _the_figure_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_thing = a[1].clone();
    let mut v_mine = a[2].clone();
    let mut v_pattern = V::Undef;
    let mut v_ranges = V::Undef;
    let mut v_spans = V::Undef;
    let mut v_singles = V::Undef;
    let mut v_figures = V::Undef;
    let mut v_match = V::Undef;
    let mut v_low = V::Undef;
    let mut v_high = V::Undef;
    let mut v_value = V::Undef;
    let mut v_named = V::Undef;
    v_pattern = rt::get(&rt::b(B::dict, &[rt::g(n::G__THINGS)], &[])?, &v_thing)?;
    if (!rt::truthy(&v_pattern) || !rt::truthy(&v_answer)) {
        return Ok(V::None);
    }
    v_ranges = rt::b(B::list, &[rt::b(B::re_finditer, &[rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 3 /* ( */), &rt::g(n::G__COUNT))?, rt::k(K + 16 /* )\\s*(?:to|-|\\u2013|and|or)\\s*( */))?, &rt::g(n::G__COUNT))?, rt::k(K + 4 /* )\\s*(?:-\\s*)?(?: */))?, &v_pattern)?, rt::k(K + 5 /* )\\b */))?, v_answer.clone(), V::Int(2)], &[])?], &[])?;
    v_spans = V::list({ let mut l11: Vec<V> = Vec::new();
    for x12 in rt::iter(&v_ranges)? {
    let v_match = x12;
    l11.push(rt::method(&v_match, "span", &[], &[])?);
    }
l11 });
    v_singles = V::list({ let mut l13: Vec<V> = Vec::new();
    for x14 in rt::iter(&rt::b(B::re_finditer, &[rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 3 /* ( */), &rt::g(n::G__COUNT))?, rt::k(K + 4 /* )\\s*(?:-\\s*)?(?: */))?, &v_pattern)?, rt::k(K + 5 /* )\\b */))?, v_answer.clone(), V::Int(2)], &[])?)? {
    let v_match = x14;
    if !!{ let mut r15 = false;
    'g15: for x16 in rt::iter(&v_spans)? {
    let u17 = rt::unpack(&x16, 2)?;
    let v_start = u17[0].clone();
    let v_end = u17[1].clone();
    if (rt::le(&v_start, &rt::method(&v_match, "start", &[], &[])?)? && rt::le(&rt::method(&v_match, "end", &[], &[])?, &v_end)?) { r15 = true; break 'g15; }
    }
r15 } { continue; }
    l13.push(v_match.clone());
    }
l13 });
    v_figures = V::list(vec![]);
    'l19: for x18 in rt::iter(&v_ranges)? {
        v_match = x18;
        let p20_0 = self::_a_value(&[rt::method(&v_match, "group", &[V::Int(1)], &[])?])?;
        let p20_1 = self::_a_value(&[rt::method(&v_match, "group", &[V::Int(2)], &[])?])?;
        v_low = p20_0;
        v_high = p20_1;
        if (rt::is_none(&v_low) || rt::is_none(&v_high) || rt::ge(&v_low, &v_high)?) {
            continue 'l19;
        }
        let _ = rt::method(&v_figures, "append", &[{ let mut d21 = rt::Dict::default();
rt::dict_put(&mut d21, rt::k(K + 17 /* low */).clone(), v_low.clone())?;
rt::dict_put(&mut d21, rt::k(K + 18 /* high */).clone(), v_high.clone())?;
rt::dict_put(&mut d21, rt::k(K + 9 /* said */).clone(), rt::method(&rt::method(&v_match, "group", &[V::Int(0)], &[])?, "strip", &[rt::k(K + 10 /*  .,!? */).clone()], &[])?)?;
rt::dict_put(&mut d21, rt::k(K + 11 /* period */).clone(), self::_the_period_at(&[v_answer.clone(), rt::method(&v_match, "end", &[], &[])?])?)?;
V::dict(d21) }], &[])?;
    }
    'l23: for x22 in rt::iter(&v_singles)? {
        v_match = x22;
        v_value = self::_a_value(&[rt::method(&v_match, "group", &[V::Int(1)], &[])?])?;
        if rt::is_none(&v_value) {
            continue 'l23;
        }
        let _ = rt::method(&v_figures, "append", &[{ let mut d24 = rt::Dict::default();
rt::dict_put(&mut d24, rt::k(K + 17 /* low */).clone(), v_value.clone())?;
rt::dict_put(&mut d24, rt::k(K + 18 /* high */).clone(), v_value.clone())?;
rt::dict_put(&mut d24, rt::k(K + 9 /* said */).clone(), rt::method(&rt::method(&v_match, "group", &[V::Int(0)], &[])?, "strip", &[rt::k(K + 10 /*  .,!? */).clone()], &[])?)?;
rt::dict_put(&mut d24, rt::k(K + 11 /* period */).clone(), self::_the_period_at(&[v_answer.clone(), rt::method(&v_match, "end", &[], &[])?])?)?;
V::dict(d24) }], &[])?;
    }
    v_named = V::int(rt::len(&v_figures)?);
    v_figures = V::list({ let mut l25: Vec<V> = Vec::new();
    for x26 in rt::iter(&v_figures)? {
    let v_figure = x26;
    if !!{ let c27_0 = rt::index(&v_figure, rt::k(K + 17 /* low */))?; let c27_1 = rt::index(&v_figure, rt::k(K + 18 /* high */))?; rt::eq(&c27_0, &c27_1) && { let c27_2 = v_mine.clone(); rt::eq(&c27_1, &c27_2) } } { continue; }
    l25.push(v_figure.clone());
    }
l25 });
    if (rt::gt(&v_named, &V::Int(1))? && rt::truthy(&v_figures)) {
        return Ok(V::None);
    }
    if !rt::eq(&V::int(rt::len(&v_figures)?), &V::Int(1)) {
        return Ok(V::None);
    }
    return Ok(rt::index(&v_figures, &V::Int(0))?);
}
static SIG__the_figure_named: rt::Sig = rt::Sig { name: "_the_figure_named", params: &["answer", "thing", "mine"], positional: 3, vararg: false, kwarg: false };

/// True when the two figures are said on periods that cannot be read against each other.
pub fn _the_periods_disagree(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_mine = a[0].clone();
    let mut v_theirs = a[1].clone();
    if (rt::is_none(&v_mine) || rt::is_none(&v_theirs)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::eq(&v_mine, &v_theirs)));
}
static SIG__the_periods_disagree: rt::Sig = rt::Sig { name: "_the_periods_disagree", params: &["mine", "theirs"], positional: 2, vararg: false, kwarg: false };

/// The count they reported against the figure the last answer named, or None.
pub fn against_the_last_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_answer = a[1].clone();
    let mut v_figure = V::Undef;
    if !rt::isa(&v_said, &[B::dict]) {
        return Ok(V::None);
    }
    v_figure = self::_the_figure_named(&[v_answer.clone(), rt::get(&v_said, rt::k(K + 8 /* thing */))?, rt::get(&v_said, rt::k(K + 7 /* value */))?])?;
    if rt::is_none(&v_figure) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_the_periods_disagree(&[rt::get(&v_said, rt::k(K + 11 /* period */))?, rt::get(&v_figure, rt::k(K + 11 /* period */))?])?) {
        return Ok(V::None);
    }
    if rt::le(&rt::index(&v_figure, rt::k(K + 17 /* low */))?, &V::Int(0))? {
        return Ok(V::None);
    }
    return Ok({ let mut d28 = rt::Dict::default();
rt::dict_put(&mut d28, rt::k(K + 8 /* thing */).clone(), rt::index(&v_said, rt::k(K + 8 /* thing */))?)?;
rt::dict_put(&mut d28, rt::k(K + 19 /* mine */).clone(), rt::index(&v_said, rt::k(K + 7 /* value */))?)?;
rt::dict_put(&mut d28, rt::k(K + 20 /* mine_said */).clone(), rt::index(&v_said, rt::k(K + 9 /* said */))?)?;
rt::dict_put(&mut d28, rt::k(K + 17 /* low */).clone(), rt::index(&v_figure, rt::k(K + 17 /* low */))?)?;
rt::dict_put(&mut d28, rt::k(K + 18 /* high */).clone(), rt::index(&v_figure, rt::k(K + 18 /* high */))?)?;
rt::dict_put(&mut d28, rt::k(K + 21 /* figure */).clone(), rt::index(&v_figure, rt::k(K + 9 /* said */))?)?;
rt::dict_put(&mut d28, rt::k(K + 22 /* figure_period */).clone(), rt::get(&v_figure, rt::k(K + 11 /* period */))?)?;
rt::dict_put(&mut d28, rt::k(K + 23 /* a_ceiling */).clone(), V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_CEILING), "search", &[{ let o29 = v_answer.clone(); if rt::truthy(&o29) { o29 } else { rt::k(K + 0 /*  */).clone() } }], &[])?)))?;
V::dict(d28) });
}
static SIG_against_the_last_answer: rt::Sig = rt::Sig { name: "against_the_last_answer", params: &["said", "answer"], positional: 2, vararg: false, kwarg: false };

pub fn _the_figure_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_against = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_period = V::Undef;
    v_said = rt::add(rt::k(K + 24 /* the  */), &self::_a_mid_sentence(&[rt::index(&v_against, rt::k(K + 21 /* figure */))?])?)?;
    v_period = rt::get(&v_against, rt::k(K + 22 /* figure_period */))?;
    if (rt::truthy(&v_period) && !rt::contains(&v_said, &v_period)?) {
        let z30 = rt::add(rt::k(K + 25 /*   */), &v_period)?;
        rt::iadd(&mut v_said, &z30)?;
    }
    return Ok(v_said.clone());
}
static SIG__the_figure_said: rt::Sig = rt::Sig { name: "_the_figure_said", params: &["against"], positional: 1, vararg: false, kwarg: false };

/// The answer's own figure, written mid-sentence: "six to eight glasses a day".
pub fn _a_mid_sentence(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_figure = a[0].clone();
    let mut v_word = V::Undef;
    v_word = rt::index(&rt::method(&{ let o31 = v_figure.clone(); if rt::truthy(&o31) { o31 } else { rt::k(K + 0 /*  */).clone() } }, "split", &[rt::k(K + 25 /*   */).clone()], &[])?, &V::Int(0))?;
    if (rt::truthy(&rt::method(&rt::slice(&v_word, &V::None, &V::Int(1), &V::None)?, "isupper", &[], &[])?) && rt::contains(&rt::method(&rt::g(n::G__COUNT_WORDS), "values", &[], &[])?, &rt::lower(&v_word)?)?) {
        return Ok(rt::add(&rt::lower(&rt::index(&v_figure, &V::Int(0))?)?, &rt::slice(&v_figure, &V::Int(1), &V::None, &V::None)?)?);
    }
    return Ok(v_figure.clone());
}
static SIG__a_mid_sentence: rt::Sig = rt::Sig { name: "_a_mid_sentence", params: &["figure"], positional: 1, vararg: false, kwarg: false };

/// The answer's figure, written mid-sentence and said the way the answer said it.
///
/// Two things about this line are read by the turn after it. `_enough_reply` in the store answers
/// "how much more do i need" and "is that enough" from the figures in the reply above, and it reads
/// a range as the figure to aim at only when the range is followed by its unit: "the six to eight
/// glasses", not "the six to eight". It also skips a range said with a rate straight after it
/// ("six to eight glasses **a day**"), because a figure said with how often it is done is a rate
/// rather than an amount. So the unit stays and the period goes, and the follow-up keeps the
/// answer it has on main:
///
///     i have about 4 glasses / how much more do i need
///       -> Another two glasses would put you at the six to eight glasses ...
///
/// `the_comparison` is read by a person, so the line goes on to say where that figure comes from
/// rather than talking about the bot's own earlier answer.
pub fn _the_aim_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_against = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_aim = V::Undef;
    let mut v_period = V::Undef;
    v_said = self::_a_mid_sentence(&[rt::index(&v_against, rt::k(K + 21 /* figure */))?])?;
    v_aim = rt::add(rt::k(K + 24 /* the  */), &v_said)?;
    v_period = rt::get(&v_against, rt::k(K + 22 /* figure_period */))?;
    if (rt::truthy(&v_period) && rt::truthy(&rt::method(&v_aim, "endswith", &[rt::add(rt::k(K + 25 /*   */), &v_period)?], &[])?)) {
        v_aim = rt::slice(&v_aim, &V::None, &rt::sub(&rt::neg(&V::int(rt::len(&v_period)?))?, &V::Int(1))?, &V::None)?;
    }
    return Ok(v_aim.clone());
}
static SIG__the_aim_said: rt::Sig = rt::Sig { name: "_the_aim_said", params: &["against"], positional: 1, vararg: false, kwarg: false };

/// Where the count they reported stands against the figure the answer named.
pub fn the_comparison(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_against = a[0].clone();
    let mut v_mine = V::Undef;
    let mut v_low = V::Undef;
    let mut v_high = V::Undef;
    let mut v_aim = V::Undef;
    let mut v_said = V::Undef;
    let p32_0 = rt::index(&v_against, rt::k(K + 19 /* mine */))?;
    let p32_1 = rt::index(&v_against, rt::k(K + 17 /* low */))?;
    let p32_2 = rt::index(&v_against, rt::k(K + 18 /* high */))?;
    v_mine = p32_0;
    v_low = p32_1;
    v_high = p32_2;
    let p33_0 = self::_the_aim_said(&[v_against.clone()])?;
    let p33_1 = rt::index(&v_against, rt::k(K + 20 /* mine_said */))?;
    v_aim = p33_0;
    v_said = p33_1;
    if rt::truthy(&rt::get(&v_against, rt::k(K + 23 /* a_ceiling */))?) {
        if rt::gt(&v_mine, &v_high)? {
            return Ok(rt::method(rt::k(K + 26 /* That is over {}, which is worth trimming back. */), "format", &[v_aim.clone()], &[])?);
        }
        if rt::lt(&v_mine, &v_low)? {
            return Ok(rt::method(rt::k(K + 27 /* That is under {}, which is where you want to be. */), "format", &[v_aim.clone()], &[])?);
        }
        return Ok(rt::method(rt::k(K + 28), "format", &[v_aim.clone()], &[])?);
    }
    if rt::lt(&v_mine, &v_low)? {
        return Ok(rt::method(rt::k(K + 29 /* That is a fair way under {} most people need. */), "format", &[v_aim.clone()], &[])?);
    }
    if rt::gt(&v_mine, &v_high)? {
        return Ok(rt::method(rt::k(K + 30), "format", &[v_aim.clone()], &[])?);
    }
    return Ok(rt::method(rt::k(K + 31 /* That is inside {} most people need. */), "format", &[v_aim.clone()], &[])?);
}
static SIG_the_comparison: rt::Sig = rt::Sig { name: "the_comparison", params: &["against"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G__COUNT, rt::k(K + 32).clone());
    rt::gset(n::G__THINGS, rt::k(K + 33).clone());
    rt::gset(n::G_A_THEIR_OWN, rt::pattern(rt::k(K + 34), &V::Int(2))?);
    rt::gset(n::G_A_AN_ASK, rt::pattern(rt::k(K + 35), &V::Int(2))?);
    rt::gset(n::G_A_A_LENGTH_OF, rt::pattern(&rt::add(&rt::add(rt::k(K + 36 /* \\b */), &rt::g_checked(n::G__COUNT, "_COUNT")?)?, rt::k(K + 37 /* \\s*(?:hours?|hrs?|minutes?|mins?)\\s+of\\s+\\w */))?, &V::Int(2))?);
    rt::gset(n::G__COUNT_WORDS, rt::k(K + 38).clone());
    rt::gset(n::G__a_value, rt::def(&SIG__a_value, vec![], self::_a_value));
    rt::gset(n::G__a_number, rt::def(&SIG__a_number, vec![], self::_a_number));
    rt::gset(n::G__counts, rt::def(&SIG__counts, vec![], self::_counts));
    rt::gset(n::G__the_period_at, rt::def(&SIG__the_period_at, vec![], self::_the_period_at));
    rt::gset(n::G_a_count_they_report, rt::def(&SIG_a_count_they_report, vec![], self::a_count_they_report));
    rt::gset(n::G__the_figure_named, rt::def(&SIG__the_figure_named, vec![], self::_the_figure_named));
    rt::gset(n::G__the_periods_disagree, rt::def(&SIG__the_periods_disagree, vec![], self::_the_periods_disagree));
    rt::gset(n::G_against_the_last_answer, rt::def(&SIG_against_the_last_answer, vec![], self::against_the_last_answer));
    rt::gset(n::G__the_figure_said, rt::def(&SIG__the_figure_said, vec![], self::_the_figure_said));
    rt::gset(n::G__a_mid_sentence, rt::def(&SIG__a_mid_sentence, vec![], self::_a_mid_sentence));
    rt::gset(n::G_A_CEILING, rt::pattern(rt::k(K + 39), &V::Int(2))?);
    rt::gset(n::G__the_aim_said, rt::def(&SIG__the_aim_said, vec![], self::_the_aim_said));
    rt::gset(n::G_the_comparison, rt::def(&SIG_the_comparison, vec![], self::the_comparison));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
