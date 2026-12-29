//! Generated from `bot/memory/spoken.py` by tools/py2rs.py.
//!
//! A figure said out loud, written as the same figure in digits.
//!
//! People say the figure in words as often as in digits, and the amount reader in `memory_store`
//! knew only a digit or a word up to twelve: "half an hour" was not a figure at all, so "is that
//! enough" had nothing to measure against the answer. This module has no imports but `re`, and
//! `memory_store` reads every line through it before it looks for an amount.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 376;
const K: u32 = 61977;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 28901;
    pub const G__SPOKEN_UNIT: u32 = 28902;
    pub const G__A_SPOKEN_FRACTION: u32 = 28903;
    pub const G__SPOKEN_FRACTION_VALUE: u32 = 28904;
    pub const G__A_SPOKEN_HALF_HOUR: u32 = 28905;
    pub const G__SPOKEN_NUMBER: u32 = 28906;
    pub const G__A_RATE_UNIT: u32 = 28907;
    pub const G__A_COUNT_AND_A_HALF: u32 = 28908;
    pub const G__SPOKEN_TENS: u32 = 28909;
    pub const G__A_WORDED_FIGURE: u32 = 28910;
    pub const G__A_TENS_AND_UNITS: u32 = 28911;
    pub const G__ONE_TO_NINE: u32 = 28912;
    pub const G__MINUTES_CEILING: u32 = 28913;
    pub const G__UNIT_WORDS: u32 = 28914;
    pub const G__the_number: u32 = 28915;
    pub const G__is_hours: u32 = 28916;
    pub const G__in_digits: u32 = 28917;
    pub const G__spoken_as_numbers: u32 = 28918;
    pub const G_spoken_as_numbers: u32 = 28919;
}


/// A figure as digits, whole numbers without a trailing '.0'.
pub fn _the_number(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_whole = V::Undef;
    v_whole = if rt::truthy(&rt::method(&rt::b(B::float, &[v_value.clone()], &[])?, "is_integer", &[], &[])?) { rt::b(B::int, &[v_value.clone()], &[])? } else { v_value.clone() };
    return Ok(rt::str(&v_whole));
}
static SIG__the_number: rt::Sig = rt::Sig { name: "_the_number", params: &["value"], positional: 1, vararg: false, kwarg: false };

pub fn _is_hours(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_unit = a[0].clone();
    return Ok(V::Bool(rt::contains(rt::k(K + 0), &rt::method(&rt::lower(&rt::strip(&v_unit)?)?, "rstrip", &[rt::k(K + 1 /* s */).clone()], &[])?)?));
}
static SIG__is_hours: rt::Sig = rt::Sig { name: "_is_hours", params: &["unit"], positional: 1, vararg: false, kwarg: false };

/// One spoken figure as the same figure in digits: '30 minutes'.
pub fn _in_digits(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_amount = a[0].clone();
    let mut v_unit = a[1].clone();
    let mut v_minutes = V::Undef;
    let mut v_word = V::Undef;
    let mut v_plural = V::Undef;
    if (rt::truthy(&self::_is_hours(&[v_unit.clone()])?) && !rt::truthy(&rt::method(&rt::b(B::float, &[v_amount.clone()], &[])?, "is_integer", &[], &[])?)) {
        v_minutes = rt::mul(&v_amount, &V::Int(60))?;
        if rt::le(&v_minutes, &rt::g(n::G__MINUTES_CEILING))? {
            v_word = if rt::truthy(&rt::method(&rt::b(B::float, &[v_minutes.clone()], &[])?, "is_integer", &[], &[])?) { rt::b(B::int, &[v_minutes.clone()], &[])? } else { v_minutes.clone() };
            return Ok(rt::rem(rt::k(K + 2 /* %s minutes */), &self::_the_number(&[v_word.clone()])?)?);
        }
        return Ok(rt::rem(rt::k(K + 3 /* %s hours */), &self::_the_number(&[rt::b(B::round, &[v_amount.clone(), V::Int(2)], &[])?])?)?);
    }
    v_word = if rt::truthy(&rt::method(&rt::b(B::float, &[v_amount.clone()], &[])?, "is_integer", &[], &[])?) { rt::b(B::int, &[v_amount.clone()], &[])? } else { v_amount.clone() };
    v_plural = if (!rt::eq(&rt::b(B::float, &[v_amount.clone()], &[])?, &V::Float(1.0)) && !rt::truthy(&rt::method(&v_unit, "endswith", &[rt::k(K + 1 /* s */).clone()], &[])?)) { rt::k(K + 1 /* s */).clone() } else { rt::k(K + 4 /*  */).clone() };
    return Ok(rt::rem(rt::k(K + 5 /* %s %s%s */), &V::tuple(vec![self::_the_number(&[v_word.clone()])?, v_unit.clone(), v_plural.clone()]))?);
}
static SIG__in_digits: rt::Sig = rt::Sig { name: "_in_digits", params: &["amount", "unit"], positional: 2, vararg: false, kwarg: false };

/// The line with every figure said out loud written in digits, or the line unchanged.
pub fn _spoken_as_numbers(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_half_hours = V::Undef;
    let mut v_fractions = V::Undef;
    let mut v_tens_and_units = V::Undef;
    let mut v_count_and_a_half = V::Undef;
    let mut v_worded = V::Undef;
    if (!rt::isa(&v_text, &[B::str]) || !rt::truthy(&v_text)) {
        return Ok({ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 4 /*  */).clone() } });
    }
    v_half_hours = { static SIG: rt::Sig = rt::Sig { name: "half_hours", params: &["match"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_match = a[0].clone();
    let mut v_word = V::Undef;
    let mut v_count = V::Undef;
    let mut v_part = V::Undef;
    v_word = rt::lower(&rt::strip(&{ let o2 = rt::method(&v_match, "group", &[V::Int(1)], &[])?; if rt::truthy(&o2) { o2 } else { rt::k(K + 4 /*  */).clone() } })?)?;
    v_count = { let o3 = rt::b(B::float, &[rt::method(&rt::g(n::G__UNIT_WORDS), "get", &[v_word.clone(), V::Int(0)], &[])?], &[])?; if rt::truthy(&o3) { o3 } else { V::Float(1.0) } };
    v_part = if rt::eq_str(&rt::lower(&rt::method(&v_match, "group", &[V::Int(3)], &[])?)?, "half") { V::Float(0.5) } else { V::Float(0.25) };
    return Ok(self::_in_digits(&[rt::add(&v_count, &v_part)?, rt::lower(&rt::method(&v_match, "group", &[V::Int(2)], &[])?)?])?);
}) };
    v_fractions = { static SIG: rt::Sig = rt::Sig { name: "fractions", params: &["match"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_match = a[0].clone();
    let mut v_word = V::Undef;
    let mut v_amount = V::Undef;
    v_word = rt::lower(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?;
    v_amount = rt::get(&rt::g(n::G__SPOKEN_FRACTION_VALUE), &v_word)?;
    if rt::is_none(&v_amount) {
        return Ok(rt::method(&v_match, "group", &[V::Int(0)], &[])?);
    }
    return Ok(self::_in_digits(&[v_amount.clone(), rt::lower(&rt::method(&v_match, "group", &[V::Int(2)], &[])?)?])?);
}) };
    v_tens_and_units = { static SIG: rt::Sig = rt::Sig { name: "tens_and_units", params: &["match"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_match = a[0].clone();
    let mut v_tens = V::Undef;
    v_tens = rt::method(&rt::g(n::G__SPOKEN_NUMBER), "get", &[rt::lower(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?, V::Int(0)], &[])?;
    return Ok(rt::str(&rt::add(&v_tens, &rt::method(&rt::g(n::G__ONE_TO_NINE), "get", &[rt::lower(&rt::method(&v_match, "group", &[V::Int(2)], &[])?)?, V::Int(0)], &[])?)?));
}) };
    v_count_and_a_half = { static SIG: rt::Sig = rt::Sig { name: "count_and_a_half", params: &["match"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_match = a[0].clone();
    let mut v_word = V::Undef;
    let mut v_count = V::Undef;
    let mut v_part = V::Undef;
    v_word = rt::lower(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?;
    v_count = rt::b(B::float, &[rt::method(&rt::g(n::G__UNIT_WORDS), "get", &[v_word.clone(), V::Int(0)], &[])?], &[])?;
    if !rt::truthy(&v_count) {
        return Ok(rt::method(&v_match, "group", &[V::Int(0)], &[])?);
    }
    v_part = if rt::eq_str(&rt::lower(&rt::method(&v_match, "group", &[V::Int(2)], &[])?)?, "half") { V::Float(0.5) } else { V::Float(0.25) };
    return Ok(self::_in_digits(&[rt::add(&v_count, &v_part)?, rt::lower(&rt::method(&v_match, "group", &[V::Int(3)], &[])?)?])?);
}) };
    v_worded = { static SIG: rt::Sig = rt::Sig { name: "worded", params: &["match"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_match = a[0].clone();
    let mut v_word = V::Undef;
    let mut v_amount = V::Undef;
    v_word = rt::lower(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?;
    if rt::contains(rt::k(K + 7), &v_word)? {
        if rt::truthy(&rt::method(&rt::g(n::G__A_RATE_UNIT), "match", &[rt::method(&v_match, "group", &[V::Int(2)], &[])?], &[])?) {
            return Ok(rt::method(&v_match, "group", &[V::Int(0)], &[])?);
        }
        v_amount = V::Float(1.0);
    } else {
        v_amount = rt::b(B::float, &[{ let o4 = rt::method(&rt::g(n::G__SPOKEN_NUMBER), "get", &[v_word.clone(), V::Int(0)], &[])?; if rt::truthy(&o4) { o4 } else { V::Int(0) } }], &[])?;
    }
    if !rt::truthy(&v_amount) {
        return Ok(rt::method(&v_match, "group", &[V::Int(0)], &[])?);
    }
    return Ok(self::_in_digits(&[v_amount.clone(), rt::lower(&rt::method(&v_match, "group", &[V::Int(2)], &[])?)?])?);
}) };
    v_text = rt::method(&rt::g(n::G__A_COUNT_AND_A_HALF), "sub", &[v_count_and_a_half.clone(), v_text.clone()], &[])?;
    v_text = rt::method(&rt::g(n::G__A_SPOKEN_HALF_HOUR), "sub", &[v_half_hours.clone(), v_text.clone()], &[])?;
    v_text = rt::method(&rt::g(n::G__A_SPOKEN_FRACTION), "sub", &[v_fractions.clone(), v_text.clone()], &[])?;
    v_text = rt::method(&rt::g(n::G__A_TENS_AND_UNITS), "sub", &[v_tens_and_units.clone(), v_text.clone()], &[])?;
    v_text = rt::method(&rt::g(n::G__A_WORDED_FIGURE), "sub", &[v_worded.clone(), v_text.clone()], &[])?;
    return Ok(v_text.clone());
}
static SIG__spoken_as_numbers: rt::Sig = rt::Sig { name: "_spoken_as_numbers", params: &["text"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G__SPOKEN_UNIT, rt::k(K + 8).clone());
    rt::gset(n::G__A_SPOKEN_FRACTION, rt::pattern(&rt::add(&rt::add(rt::k(K + 9), &rt::g_checked(n::G__SPOKEN_UNIT, "_SPOKEN_UNIT")?)?, rt::k(K + 10 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G__SPOKEN_FRACTION_VALUE, rt::k(K + 11).clone());
    rt::gset(n::G__A_SPOKEN_HALF_HOUR, rt::pattern(&rt::add(&rt::add(rt::k(K + 12), &rt::g_checked(n::G__SPOKEN_UNIT, "_SPOKEN_UNIT")?)?, rt::k(K + 13 /* )\\s+and\\s+(?:a\\s+)?(half|quarter)\\b */))?, &V::Int(2))?);
    rt::gset(n::G__SPOKEN_NUMBER, rt::k(K + 14).clone());
    rt::gset(n::G__A_RATE_UNIT, rt::pattern(rt::k(K + 15 /* ^(?:days?|weeks?|nights?)$ */), &V::Int(2))?);
    rt::gset(n::G__A_COUNT_AND_A_HALF, rt::pattern(&rt::add(&rt::add(rt::k(K + 16), &rt::g_checked(n::G__SPOKEN_UNIT, "_SPOKEN_UNIT")?)?, rt::k(K + 10 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G__SPOKEN_TENS, rt::k(K + 17 /* (?:twenty|thirty|forty|fifty|sixty|seventy|eighty|ninety) */).clone());
    rt::gset(n::G__A_WORDED_FIGURE, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 18 /* \\b( */), &rt::g_checked(n::G__SPOKEN_TENS, "_SPOKEN_TENS")?)?, rt::k(K + 19))?, &rt::g_checked(n::G__SPOKEN_UNIT, "_SPOKEN_UNIT")?)?, rt::k(K + 10 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G__A_TENS_AND_UNITS, rt::pattern(&rt::add(&rt::add(rt::k(K + 18 /* \\b( */), &rt::g_checked(n::G__SPOKEN_TENS, "_SPOKEN_TENS")?)?, rt::k(K + 20 /* )[-\\s](one|two|three|four|five|six|seven|eight|nine)\\b */))?, &V::Int(2))?);
    rt::gset(n::G__ONE_TO_NINE, rt::k(K + 21).clone());
    rt::gset(n::G__MINUTES_CEILING, V::Int(180));
    rt::gset(n::G__UNIT_WORDS, rt::k(K + 22).clone());
    rt::gset(n::G__the_number, rt::def(&SIG__the_number, vec![], self::_the_number));
    rt::gset(n::G__is_hours, rt::def(&SIG__is_hours, vec![], self::_is_hours));
    rt::gset(n::G__in_digits, rt::def(&SIG__in_digits, vec![], self::_in_digits));
    rt::gset(n::G__spoken_as_numbers, rt::def(&SIG__spoken_as_numbers, vec![], self::_spoken_as_numbers));
    rt::gset(n::G_spoken_as_numbers, rt::g(n::G__spoken_as_numbers));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
