//! Generated from `bot/memory/purse.py` by tools/py2rs.py.
//!
//! Whether their money is enough: a price read against the price band the answer named.
//!
//! "is that enough" is about an amount the person gave, and the answer that priced the thing has the
//! figure in it. Money is the amount people ask it about most, and the one the answer writes as a
//! band of prices rather than a number to reach:
//!
//!     what coat should i get for winter
//!     -> Pick the coat by the weather you are actually out in: ... £80 to £150 buys a padded coat
//!        that lasts a decade, £150 to £250 a waterproof shell that does not leak at the shoulders.
//!     i have 80 pounds, is that enough
//!     -> £80 is inside the £80 to £150 that answer named, and that buys a padded coat that lasts a
//!        decade.
//!
//!     i have 200 pounds to spend on a bike
//!     -> £400 to £700 buys a dependable new commuter, and £150 to £300 buys a sound second-hand one.
//!     is that enough
//!     -> £200 is inside the £150 to £300 that answer named, and that buys a sound second-hand one.
//!
//! On main those two chats got "I'm not sure about that one, sorry - I'd rather not guess." and
//! "Alright then - good luck with it.", because the amounts the store reads in
//! `bot/modules/memory_store.py` (`_AMOUNTS`) are all a unit that follows the count, and a price is
//! written with the mark in front ("£200") or the word behind ("200 pounds"), so it was in no family
//! at all and the two numbers were never read together. `bot/modules/memory_store.py` is the module
//! that answers "is that enough", and it calls `against_the_bands` from there.
//!
//! Fences, each a test in `tests/test_a_purse_against_the_price_band.py`:
//!
//! * a band has to hold their money, or be the cheapest one above it - the one they cannot reach;
//!   money over every band is left to the answer that named them, which usually says what more money
//!   buys ("£900" after a Rome answer whose best line is the daily cost);
//! * a band stated as a rate is the cost of a day, not the price of the thing ("£55 to £95 a day per
//!   person"), so it is passed over;
//! * the figure can be in the ask ("is 40 pounds enough") or in their own line just before it, and
//!   the band can be in the answer one turn back, because a line that only says how much they have is
//!   answered by the store asking what it has to stretch to;
//! * a price named alone, with no band, is not stood against ("You have 500 pounds for a laptop -
//!   good, and everything I suggest will be within it");
//! * only pounds and quid are read, so the reply never puts a pound sign on somebody's euros.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 358;
const K: u32 = 60429;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 27703;
    pub const G__A_MONEY: u32 = 27704;
    pub const G__A_MONEY_BAND: u32 = 27705;
    pub const G__A_CLAUSE_END: u32 = 27706;
    pub const G__A_VERB_FIRST: u32 = 27707;
    pub const G__A_RATE_BAND: u32 = 27708;
    pub const G__a_number: u32 = 27709;
    pub const G__money_in: u32 = 27710;
    pub const G__the_money: u32 = 27711;
    pub const G__the_words_after: u32 = 27712;
    pub const G__money_bands: u32 = 27713;
    pub const G_against_the_bands: u32 = 27714;
}


/// The number a figure stands for, or 0 when it is not one.
pub fn _a_number(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    v_word = rt::lower(&rt::strip(&{ let o1 = v_word.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } })?)?;
    if rt::truthy(&rt::b(B::re_fullmatch, &[rt::k(K + 1 /* \\d+(?:,\\d{3})*(?:\\.\\d+)? */).clone(), v_word.clone()], &[])?) {
        return Ok(rt::b(B::float, &[rt::method(&v_word, "replace", &[rt::k(K + 2 /* , */).clone(), rt::k(K + 0 /*  */).clone()], &[])?], &[])?);
    }
    return Ok(V::Float(0.0));
}
static SIG__a_number: rt::Sig = rt::Sig { name: "_a_number", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// Every price in the line, in the order it was said.
pub fn _money_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_match = V::Undef;
    let mut v_value = V::Undef;
    v_found = V::list(vec![]);
    'l4: for x2 in rt::iter(&rt::method(&rt::g(n::G__A_MONEY), "finditer", &[{ let o3 = v_text.clone(); if rt::truthy(&o3) { o3 } else { rt::k(K + 0 /*  */).clone() } }], &[])?)? {
        v_match = x2;
        v_value = self::_a_number(&[{ let o5 = rt::method(&v_match, "group", &[rt::k(K + 4 /* mark */).clone()], &[])?; if rt::truthy(&o5) { o5 } else { rt::method(&v_match, "group", &[rt::k(K + 3 /* word */).clone()], &[])? } }])?;
        if rt::truthy(&v_value) {
            let _ = rt::method(&v_found, "append", &[v_value.clone()], &[])?;
        }
    }
    return Ok(v_found.clone());
}
static SIG__money_in: rt::Sig = rt::Sig { name: "_money_in", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// A price written the way money is written: "£1,500", "£2.50" - never "£1500.0".
pub fn _the_money(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    if rt::truthy(&rt::method(&rt::b(B::float, &[v_value.clone()], &[])?, "is_integer", &[], &[])?) {
        return Ok(rt::method(rt::k(K + 5 /* £{:,} */), "format", &[rt::b(B::int, &[v_value.clone()], &[])?], &[])?);
    }
    return Ok(rt::rem(rt::k(K + 6 /* £%.2f */), &v_value)?);
}
static SIG__the_money: rt::Sig = rt::Sig { name: "_the_money", params: &["value"], positional: 1, vararg: false, kwarg: false };

/// The clause the answer puts after a price band, or "" when it puts none worth repeating.
pub fn _the_words_after(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_at = a[1].clone();
    let mut v_rest = V::Undef;
    let mut v_cut = V::Undef;
    let mut v_words = V::Undef;
    v_rest = rt::slice(&{ let o6 = v_answer.clone(); if rt::truthy(&o6) { o6 } else { rt::k(K + 0 /*  */).clone() } }, &v_at, &V::None, &V::None)?;
    v_cut = rt::method(&rt::g(n::G__A_CLAUSE_END), "search", &[v_rest.clone()], &[])?;
    v_words = rt::method(&if rt::truthy(&v_cut) { rt::slice(&v_rest, &V::None, &rt::method(&v_cut, "start", &[], &[])?, &V::None)? } else { v_rest.clone() }, "strip", &[rt::k(K + 7 /*  ,;:- */).clone()], &[])?;
    if (!rt::truthy(&v_words) || rt::gt(&V::int(rt::len(&rt::split(&v_words)?)?), &V::Int(12))?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if (rt::contains(&v_words, rt::k(K + 8 /* £ */))? || { let mut r7 = false;
    'g7: for x8 in rt::iter(&rt::split(&v_words)?)? {
    let v_one = x8;
    if rt::truthy(&rt::b(B::re_fullmatch, &[rt::k(K + 9 /* \\d[\\d,]*\\.?\\d* */).clone(), v_one.clone()], &[])?) { r7 = true; break 'g7; }
    }
r7 }) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(v_words.clone());
}
static SIG__the_words_after: rt::Sig = rt::Sig { name: "_the_words_after", params: &["answer", "at"], positional: 2, vararg: false, kwarg: false };

/// Every price band the answer names: (low, high, the clause it is written with).
pub fn _money_bands(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_bands = V::Undef;
    let mut v_match = V::Undef;
    let mut v_first = V::Undef;
    let mut v_second = V::Undef;
    let mut v_low = V::Undef;
    let mut v_high = V::Undef;
    v_bands = V::list(vec![]);
    'l11: for x9 in rt::iter(&rt::method(&rt::g(n::G__A_MONEY_BAND), "finditer", &[{ let o10 = v_answer.clone(); if rt::truthy(&o10) { o10 } else { rt::k(K + 0 /*  */).clone() } }], &[])?)? {
        v_match = x9;
        v_first = { let o12 = rt::method(&v_match, "group", &[rt::k(K + 11 /* a1 */).clone()], &[])?; if rt::truthy(&o12) { o12 } else { rt::method(&v_match, "group", &[rt::k(K + 10 /* b1 */).clone()], &[])? } };
        v_second = { let o13 = rt::method(&v_match, "group", &[rt::k(K + 13 /* a2 */).clone()], &[])?; if rt::truthy(&o13) { o13 } else { rt::method(&v_match, "group", &[rt::k(K + 12 /* b2 */).clone()], &[])? } };
        let p14_0 = self::_a_number(&[v_first.clone()])?;
        let p14_1 = self::_a_number(&[v_second.clone()])?;
        v_low = p14_0;
        v_high = p14_1;
        if (!(rt::truthy(&v_low) && rt::truthy(&v_high)) || rt::ge(&v_low, &v_high)?) {
            continue 'l11;
        }
        if rt::truthy(&rt::method(&rt::g(n::G__A_RATE_BAND), "match", &[rt::slice(&{ let o15 = v_answer.clone(); if rt::truthy(&o15) { o15 } else { rt::k(K + 0 /*  */).clone() } }, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?], &[])?) {
            continue 'l11;
        }
        let _ = rt::method(&v_bands, "append", &[V::tuple(vec![v_low.clone(), v_high.clone(), self::_the_words_after(&[v_answer.clone(), rt::method(&v_match, "end", &[], &[])?])?])], &[])?;
    }
    return Ok(v_bands.clone());
}
static SIG__money_bands: rt::Sig = rt::Sig { name: "_money_bands", params: &["answer"], positional: 1, vararg: false, kwarg: false };

/// Where their money stands against the price bands of the last answer, or None.
///
/// The figure is read from the ask first ("is 40 pounds enough"), and from their own lines just
/// before it when the ask only says "is that enough". A band that holds their money is the
/// answer, said with the clause the answer wrote for that band, so the reply carries what the
/// price buys rather than the price twice.
pub fn against_the_bands(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_turns = a[1].clone();
    let mut v_theirs = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_answer = V::Undef;
    let mut v_bands = V::Undef;
    let mut v_spoken = V::Undef;
    let mut v_inside = V::Undef;
    let mut v_low = V::Undef;
    let mut v_high = V::Undef;
    let mut v_after = V::Undef;
    let mut v_said = V::Undef;
    let mut v_above = V::Undef;
    v_theirs = self::_money_in(&[v_text.clone()])?;
    if !rt::truthy(&v_theirs) {
        'l18: for x16 in rt::iter(&rt::b(B::reversed, &[rt::slice(&rt::b(B::list, &[{ let o17 = v_turns.clone(); if rt::truthy(&o17) { o17 } else { V::list(vec![]) } }], &[])?, &V::Int(-3), &V::None, &V::None)?], &[])?)? {
            v_turn = x16;
            if !rt::isa(&v_turn, &[B::dict]) {
                continue 'l18;
            }
            v_theirs = self::_money_in(&[rt::str(&{ let o19 = rt::get(&v_turn, rt::k(K + 14 /* user */))?; if rt::truthy(&o19) { o19 } else { rt::k(K + 0 /*  */).clone() } })])?;
            if rt::truthy(&v_theirs) {
                break 'l18;
            }
        }
    }
    if !rt::truthy(&v_theirs) {
        return Ok(V::None);
    }
    v_mine = rt::index(&v_theirs, &V::Int(-1))?;
    let mut else22 = true;
    'l22: for x20 in rt::iter(&rt::b(B::reversed, &[rt::slice(&rt::b(B::list, &[{ let o21 = v_turns.clone(); if rt::truthy(&o21) { o21 } else { V::list(vec![]) } }], &[])?, &V::Int(-2), &V::None, &V::None)?], &[])?)? {
        v_turn = x20;
        v_answer = if rt::isa(&v_turn, &[B::dict]) { rt::str(&{ let o23 = rt::get(&v_turn, rt::k(K + 15 /* bot */))?; if rt::truthy(&o23) { o23 } else { rt::k(K + 0 /*  */).clone() } }) } else { rt::k(K + 0 /*  */).clone() };
        v_bands = self::_money_bands(&[v_answer.clone()])?;
        if rt::truthy(&v_bands) {
            else22 = false;
            break 'l22;
        }
    }
    if else22 {
        return Ok(V::None);
    }
    v_spoken = self::_the_money(&[v_mine.clone()])?;
    v_inside = V::list({ let mut l24: Vec<V> = Vec::new();
    for x25 in rt::iter(&rt::bound(&v_bands, "bands")?)? {
    let v_band = x25;
    if !{ let c26_0 = rt::index(&v_band, &V::Int(0))?; let c26_1 = v_mine.clone(); rt::le(&c26_0, &c26_1)? && { let c26_2 = rt::index(&v_band, &V::Int(1))?; rt::le(&c26_1, &c26_2)? } } { continue; }
    l24.push(v_band.clone());
    }
l24 });
    if rt::truthy(&v_inside) {
        let w27 = rt::index(&v_inside, &V::Int(0))?;
        let u27 = rt::unpack(&w27, 3)?;
        v_low = u27[0].clone();
        v_high = u27[1].clone();
        v_after = u27[2].clone();
        v_said = rt::rem(rt::k(K + 16 /* %s to %s */), &V::tuple(vec![self::_the_money(&[v_low.clone()])?, self::_the_money(&[v_high.clone()])?]))?;
        if !rt::truthy(&v_after) {
            return Ok(rt::rem(rt::k(K + 17 /* %s is inside the %s that answer named. */), &V::tuple(vec![v_spoken.clone(), v_said.clone()]))?);
        }
        if rt::truthy(&rt::method(&rt::g(n::G__A_VERB_FIRST), "match", &[v_after.clone()], &[])?) {
            return Ok(rt::rem(rt::k(K + 18 /* %s is inside the %s that answer named, and that %s. */), &V::tuple(vec![v_spoken.clone(), v_said.clone(), v_after.clone()]))?);
        }
        return Ok(rt::rem(rt::k(K + 19 /* %s is inside the %s that answer named: %s. */), &V::tuple(vec![v_spoken.clone(), v_said.clone(), v_after.clone()]))?);
    }
    v_above = rt::b(B::sorted, &[rt::generator({ let mut l28: Vec<V> = Vec::new();
    for x29 in rt::iter(&rt::bound(&v_bands, "bands")?)? {
    let v_band = x29;
    if !rt::gt(&rt::index(&v_band, &V::Int(0))?, &v_mine)? { continue; }
    l28.push(v_band.clone());
    }
l28 })], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["band"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_band = a[0].clone();
    Ok(rt::index(&v_band, &V::Int(0))?)
}) })])?;
    if !rt::truthy(&v_above) {
        return Ok(V::None);
    }
    return Ok(rt::rem(rt::k(K + 20 /* %s is under the %s that answer named. */), &V::tuple(vec![v_spoken.clone(), rt::rem(rt::k(K + 16 /* %s to %s */), &V::tuple(vec![self::_the_money(&[rt::index(&rt::index(&v_above, &V::Int(0))?, &V::Int(0))?])?, self::_the_money(&[rt::index(&rt::index(&v_above, &V::Int(0))?, &V::Int(1))?])?]))?]))?);
}
static SIG_against_the_bands: rt::Sig = rt::Sig { name: "against_the_bands", params: &["text", "turns"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G__A_MONEY, rt::pattern(rt::k(K + 21), &V::Int(2))?);
    rt::gset(n::G__A_MONEY_BAND, rt::pattern(rt::k(K + 22), &V::Int(2))?);
    rt::gset(n::G__A_CLAUSE_END, rt::pattern(rt::k(K + 23 /* [.!?;]|\\s+-\\s+|\\u2014|,\\s+(?:and|or|but|so)\\s+|,\\s+ */), &V::Int(0))?);
    rt::gset(n::G__A_VERB_FIRST, rt::pattern(rt::k(K + 24), &V::Int(2))?);
    rt::gset(n::G__A_RATE_BAND, rt::pattern(rt::k(K + 25), &V::Int(2))?);
    rt::gset(n::G__a_number, rt::def(&SIG__a_number, vec![], self::_a_number));
    rt::gset(n::G__money_in, rt::def(&SIG__money_in, vec![], self::_money_in));
    rt::gset(n::G__the_money, rt::def(&SIG__the_money, vec![], self::_the_money));
    rt::gset(n::G__the_words_after, rt::def(&SIG__the_words_after, vec![], self::_the_words_after));
    rt::gset(n::G__money_bands, rt::def(&SIG__money_bands, vec![], self::_money_bands));
    rt::gset(n::G_against_the_bands, rt::def(&SIG_against_the_bands, vec![], self::against_the_bands));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
