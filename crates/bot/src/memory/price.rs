//! Generated from `bot/memory/price.py` by tools/py2rs.py.
//!
//! A price the person gives, read against the range the bot itself named a turn ago.
//!
//! "the cheapest quote i got for a new boiler is 2400" / "is that a lot" was answered "Alright then
//! - good luck with it", and "is that about right" after a boiler service was answered with the
//! service card again: the range was on the screen, and nothing in the bot read the two figures
//! together. The knowledge base can price a job it is asked about ("is 400 too much for a roof
//! repair"), but a follow-up names neither the job nor the question - only "that" - so the subject
//! and the range both have to come from the answer already given.
//!
//! What comes back is only ever what the answer said: where the person's figure stands against the
//! range in it. Nothing here knows what a boiler costs, so a line whose last answer named no money
//! range is left to the modules that do (this reader returns None).
//!
//! The ask is a judgement of a figure - "is that a lot", "does that sound right", "is that
//! expensive" - and not a question about a thing: "how much does a boiler cost" and "when is it
//! worth it" are answered by the entries, and "is 400 too much for a roof repair" names its subject
//! and stays with the price entry that owns it.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 357;
const K: u32 = 60368;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 27659;
    pub const G_pick: u32 = 27660;
    pub const G_A_PRICE_ASK: u32 = 27661;
    pub const G__PRICE_SYMBOL: u32 = 27662;
    pub const G__PRICE_WORD: u32 = 27663;
    pub const G__AFTER_A_RATE: u32 = 27664;
    pub const G__A_MONEY_CEILING: u32 = 27665;
    pub const G__PRICE_RANGE: u32 = 27666;
    pub const G__money: u32 = 27667;
    pub const G__a_value: u32 = 27668;
    pub const G__the_money_said_back: u32 = 27669;
    pub const G__the_price_said: u32 = 27670;
    pub const G_A_PRICE_SYMBOL_ONLY: u32 = 27671;
    pub const G__the_figure_in_the_range_s_style: u32 = 27672;
    pub const G__number_tokens: u32 = 27673;
    pub const G__prices_in: u32 = 27674;
    pub const G__a_price_at_a_rate: u32 = 27675;
    pub const G__price_ranges_in: u32 = 27676;
    pub const G__the_price_they_gave: u32 = 27677;
    pub const G__a_bare_price_in_the_thread: u32 = 27678;
    pub const G__answers_in: u32 = 27679;
    pub const G__the_range_that_is_about_it: u32 = 27680;
    pub const G_A_PRICE_INSIDE: u32 = 27681;
    pub const G_A_PRICE_OVER: u32 = 27682;
    pub const G_A_PRICE_UNDER: u32 = 27683;
    pub const G_A_PRICE_BETWEEN: u32 = 27684;
    pub const G__the_between_verdict: u32 = 27685;
    pub const G__the_verdict: u32 = 27686;
    pub const G_A_PRICE_ASK_WITH_THE_THING: u32 = 27687;
    pub const G__A_PRICE_FOR_THE_THING: u32 = 27688;
    pub const G__ASK_WORDS: u32 = 27689;
    pub const G__the_thing_priced: u32 = 27690;
    pub const G__the_price_they_mean: u32 = 27691;
    pub const G__the_period_they_said: u32 = 27692;
    pub const G__A_MONEY_AFTER_THE_ASK: u32 = 27693;
    pub const G__A_PHRASE_AFTER_THE_ASK: u32 = 27694;
    pub const G__a_price_ask: u32 = 27695;
    pub const G__a_rate_is_all_the_answer_names: u32 = 27696;
    pub const G__a_second_quote_is_the_test: u32 = 27697;
    pub const G_judged: u32 = 27698;
    pub const G_judged_with_the_card: u32 = 27699;
    pub const G__A_RATE_IN_THE_SENTENCE: u32 = 27700;
    pub const G__the_ranges_that_are_not_rates: u32 = 27701;
    pub const G__the_verdict_against_a_card: u32 = 27702;
}


/// The figure as it is said on the screen: 2400 in a range is 2,400.
pub fn _money(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    if rt::ge(&v_value, &V::Int(1000))? {
        return Ok(if rt::truthy(&rt::method(&rt::b(B::float, &[v_value.clone()], &[])?, "is_integer", &[], &[])?) { rt::method(rt::k(K + 0 /* {:,} */), "format", &[rt::b(B::int, &[v_value.clone()], &[])?], &[])? } else { rt::method(rt::k(K + 1 /* {:,.2f} */), "format", &[v_value.clone()], &[])? });
    }
    return Ok(if rt::truthy(&rt::method(&rt::b(B::float, &[v_value.clone()], &[])?, "is_integer", &[], &[])?) { rt::rem(rt::k(K + 2 /* %d */), &v_value)? } else { rt::rem(rt::k(K + 3 /* %.2f */), &v_value)? });
}
static SIG__money: rt::Sig = rt::Sig { name: "_money", params: &["value"], positional: 1, vararg: false, kwarg: false };

/// A figure as it was written: "2,400" and "2400" are the same number.
pub fn _a_value(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_token = a[0].clone();
    let r1: Result<(), rt::Exc> = 't1: {
        return Ok(rt::tr!('t1, rt::b(B::float, &[rt::tr!('t1, rt::method(&rt::str(&v_token), "replace", &[rt::k(K + 4 /* , */).clone(), rt::k(K + 5 /*  */).clone()], &[]))], &[])));
        Ok(())
    };
    if let Err(e1) = r1 {
        if e1.is(&[rt::Kind::TypeError, rt::Kind::ValueError]) {
            return Ok(V::Float(0.0));
        } else
        {
        return Err(e1);
        }
    }
    unreachable!();
}
static SIG__a_value: rt::Sig = rt::Sig { name: "_a_value", params: &["token"], positional: 1, vararg: false, kwarg: false };

/// A figure keeps the symbol the line wrote; with none written it is the pound it was asked in.
pub fn _the_money_said_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_mark = V::Undef;
    v_said = rt::strip(&rt::str(&{ let o2 = v_said.clone(); if rt::truthy(&o2) { o2 } else { rt::k(K + 5 /*  */).clone() } }))?;
    if rt::truthy(&rt::b(B::re_match, &[rt::k(K + 6 /* [£$€] */).clone(), v_said.clone()], &[])?) {
        return Ok(v_said.clone());
    }
    'l4: for x3 in rt::iter(rt::k(K + 7))? {
        v_mark = x3;
        if rt::contains(&rt::str(&{ let o5 = v_text.clone(); if rt::truthy(&o5) { o5 } else { rt::k(K + 5 /*  */).clone() } }), &v_mark)? {
            return Ok(rt::add(&v_mark, &v_said)?);
        }
    }
    return Ok(rt::add(rt::k(K + 8 /* £ */), &v_said)?);
}
static SIG__the_money_said_back: rt::Sig = rt::Sig { name: "_the_money_said_back", params: &["said", "text"], positional: 2, vararg: false, kwarg: false };

/// "2400" said back the way it is written: "£2,400".
///
/// The currency is part of the figure when it is said back: a verdict that opens "400 sits inside
/// the usual range of £150 to £400" reads as a count beside a price, and every pool below opens
/// on the figure.
pub fn _the_price_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    return Ok(rt::add(rt::k(K + 8 /* £ */), &self::_money(&[v_value.clone()])?)?);
}
static SIG__the_price_said: rt::Sig = rt::Sig { name: "_the_price_said", params: &["value"], positional: 1, vararg: false, kwarg: false };

/// The person's figure written the way the range beside it is written.
pub fn _the_figure_in_the_range_s_style(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_mine = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_range_said = a[2].clone();
    let mut v_figure = V::Undef;
    let mut v_mark = V::Undef;
    v_figure = { let o6 = v_said.clone(); if rt::truthy(&o6) { o6 } else { self::_money(&[v_mine.clone()])? } };
    v_figure = rt::b(B::re_sub, &[rt::k(K + 9 /* \\d[\\d,]*(?:\\.\\d+)? */).clone(), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["one"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_one = a[0].clone();
    Ok(self::_money(&[self::_a_value(&[rt::method(&v_one, "group", &[V::Int(0)], &[])?])?])?)
}) }, v_figure.clone()], &[])?;
    v_mark = rt::method(&rt::g(n::G_A_PRICE_SYMBOL_ONLY), "search", &[rt::str(&{ let o7 = v_range_said.clone(); if rt::truthy(&o7) { o7 } else { rt::k(K + 5 /*  */).clone() } })], &[])?;
    if (rt::truthy(&v_mark) && !rt::truthy(&rt::method(&rt::g(n::G_A_PRICE_SYMBOL_ONLY), "search", &[v_figure.clone()], &[])?)) {
        return Ok(rt::add(&rt::method(&v_mark, "group", &[V::Int(0)], &[])?, &v_figure)?);
    }
    return Ok(v_figure.clone());
}
static SIG__the_figure_in_the_range_s_style: rt::Sig = rt::Sig { name: "_the_figure_in_the_range_s_style", params: &["mine", "said", "range_said"], positional: 3, vararg: false, kwarg: false };

pub fn _number_tokens(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::list({ let mut l8: Vec<V> = Vec::new();
    for x9 in rt::iter(&rt::b(B::re_finditer, &[rt::k(K + 9 /* \\d[\\d,]*(?:\\.\\d+)? */).clone(), rt::str(&{ let o10 = v_text.clone(); if rt::truthy(&o10) { o10 } else { rt::k(K + 5 /*  */).clone() } })], &[])?)? {
    let v_match = x9;
    l8.push(V::tuple(vec![rt::method(&v_match, "group", &[V::Int(0)], &[])?, rt::method(&v_match, "start", &[], &[])?]));
    }
l8 }));
}
static SIG__number_tokens: rt::Sig = rt::Sig { name: "_number_tokens", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// [(value, spoken)] for the figures in the line that are marked as money.
pub fn _prices_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    let mut v_token = V::Undef;
    let mut v_start = V::Undef;
    let mut v_value = V::Undef;
    let mut v_before = V::Undef;
    let mut v_after = V::Undef;
    let mut v_marked = V::Undef;
    let mut v_thousands = V::Undef;
    let mut v_spoken = V::Undef;
    v_said = rt::str(&{ let o11 = v_text.clone(); if rt::truthy(&o11) { o11 } else { rt::k(K + 5 /*  */).clone() } });
    v_found = V::list(vec![]);
    'l13: for x12 in rt::iter(&self::_number_tokens(&[v_said.clone()])?)? {
        let w14 = x12;
        let u14 = rt::unpack(&w14, 2)?;
        v_token = u14[0].clone();
        v_start = u14[1].clone();
        v_value = self::_a_value(&[v_token.clone()])?;
        if !rt::truthy(&v_value) {
            continue 'l13;
        }
        v_before = rt::slice(&v_said, &rt::b(B::max, &[V::Int(0), rt::sub(&v_start, &V::Int(24))?], &[])?, &v_start, &V::None)?;
        v_after = rt::slice(&v_said, &rt::add(&v_start, &V::int(rt::len(&v_token)?))?, &rt::add(&rt::add(&v_start, &V::int(rt::len(&v_token)?))?, &V::Int(20))?, &V::None)?;
        v_marked = V::Bool((rt::truthy(&rt::method(&rt::g(n::G__PRICE_SYMBOL), "search", &[rt::add(&rt::add(&v_before, &v_token)?, &rt::slice(&v_after, &V::None, &V::Int(1), &V::None)?)?], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__PRICE_WORD), "search", &[v_before.clone()], &[])?) || rt::truthy(&rt::b(B::re_match, &[rt::k(K + 10 /* \\s?(?:quid|pounds|euros?|dollars?|grand|k)\\b */).clone(), v_after.clone(), V::Int(2)], &[])?)));
        if !rt::truthy(&v_marked) {
            continue 'l13;
        }
        if rt::truthy(&rt::method(&rt::g(n::G__AFTER_A_RATE), "match", &[v_after.clone()], &[])?) {
            continue 'l13;
        }
        v_thousands = rt::b(B::re_match, &[rt::k(K + 11 /* \\s?(k|grand|thousand)\\b */).clone(), v_after.clone(), V::Int(2)], &[])?;
        v_spoken = rt::method(&v_token, "strip", &[rt::k(K + 12 /*  , */).clone()], &[])?;
        if rt::truthy(&v_thousands) {
            v_value = rt::mul(&v_value, &V::Int(1000))?;
            v_spoken = rt::method(&rt::slice(&v_said, &v_start, &rt::add(&rt::add(&v_start, &V::int(rt::len(&v_token)?))?, &V::int(rt::len(&rt::method(&v_thousands, "group", &[V::Int(0)], &[])?)?))?, &V::None)?, "strip", &[rt::k(K + 12 /*  , */).clone()], &[])?;
        }
        let _ = rt::method(&v_found, "append", &[V::tuple(vec![v_value.clone(), v_spoken.clone()])], &[])?;
    }
    return Ok(v_found.clone());
}
static SIG__prices_in: rt::Sig = rt::Sig { name: "_prices_in", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether the only figures in the line come with a period on them ("£200 to £300 a day").
pub fn _a_price_at_a_rate(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_figures = V::Undef;
    let mut v_match = V::Undef;
    v_said = rt::str(&{ let o15 = v_text.clone(); if rt::truthy(&o15) { o15 } else { rt::k(K + 5 /*  */).clone() } });
    v_figures = V::list({ let mut l16: Vec<V> = Vec::new();
    for x17 in rt::iter(&rt::b(B::re_finditer, &[rt::k(K + 13 /* (?:£|\\$|€)?\\s?\\d[\\d,]*(?:\\.\\d+)?(?:\\s?(?:k|pounds|quid))? */).clone(), v_said.clone()], &[])?)? {
    let v_match = x17;
    l16.push(v_match.clone());
    }
l16 });
    if !rt::truthy(&v_figures) {
        return Ok(V::Bool(false));
    }
    'l19: for x18 in rt::iter(&v_figures)? {
        v_match = x18;
        if !rt::truthy(&rt::method(&rt::g(n::G__AFTER_A_RATE), "match", &[rt::slice(&v_said, &rt::method(&v_match, "end", &[], &[])?, &rt::add(&rt::method(&v_match, "end", &[], &[])?, &V::Int(20))?, &V::None)?], &[])?) {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool(true));
}
static SIG__a_price_at_a_rate: rt::Sig = rt::Sig { name: "_a_price_at_a_rate", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// [(start, end, low, high, spoken)] for each money range in the answer.
///
/// A range in money is two figures with money on them or a money word beside them, so "10 to 15
/// years", "two or three quotes" and "70 to 80 per cent" are not ranges here.
///
/// A range with a period on it ("£200 to £300 a day", "£140 to £150 a month") is only read when
/// the person said their figure in the same period: a roofer's day rate says nothing about a whole
/// job at £400, and a monthly bill says everything about a bill the person calls monthly.
pub fn _price_ranges_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_period = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    let mut v_match = V::Undef;
    let mut v_low_token = V::Undef;
    let mut v_high_token = V::Undef;
    let mut v_low = V::Undef;
    let mut v_high = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_head = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_marked = V::Undef;
    let mut v_rate = V::Undef;
    let mut v_spoken = V::Undef;
    v_said = rt::str(&{ let o20 = v_text.clone(); if rt::truthy(&o20) { o20 } else { rt::k(K + 5 /*  */).clone() } });
    v_found = V::list(vec![]);
    'l22: for x21 in rt::iter(&rt::method(&rt::g(n::G__PRICE_RANGE), "finditer", &[v_said.clone()], &[])?)? {
        v_match = x21;
        let p23_0 = rt::method(&v_match, "group", &[rt::k(K + 14 /* low_n */).clone()], &[])?;
        let p23_1 = rt::method(&v_match, "group", &[rt::k(K + 15 /* high_n */).clone()], &[])?;
        v_low_token = p23_0;
        v_high_token = p23_1;
        let r24: Result<(), rt::Exc> = 't24: {
            v_low = rt::tr!('t24, self::_a_value(&[v_low_token.clone()]));
            v_high = rt::tr!('t24, self::_a_value(&[v_high_token.clone()]));
            Ok(())
        };
        if let Err(e24) = r24 {
            if e24.is(&[rt::Kind::TypeError, rt::Kind::ValueError]) {
                continue 'l22;
            } else
            {
            return Err(e24);
            }
        }
        if (!rt::truthy(&v_low) || !rt::truthy(&v_high) || rt::le(&v_high, &v_low)?) {
            continue 'l22;
        }
        v_tail = rt::slice(&v_said, &rt::method(&v_match, "end", &[], &[])?, &rt::add(&rt::method(&v_match, "end", &[], &[])?, &V::Int(20))?, &V::None)?;
        v_head = rt::slice(&v_said, &rt::b(B::max, &[V::Int(0), rt::sub(&rt::method(&v_match, "start", &[], &[])?, &V::Int(24))?], &[])?, &rt::method(&v_match, "start", &[], &[])?, &V::None)?;
        v_unit = { let o25 = rt::method(&v_match, "group", &[rt::k(K + 16 /* unit */).clone()], &[])?; if rt::truthy(&o25) { o25 } else { rt::k(K + 5 /*  */).clone() } };
        v_marked = V::Bool(((rt::truthy(&rt::method(&v_match, "group", &[rt::k(K + 17 /* low */).clone()], &[])?) || rt::truthy(&rt::method(&v_match, "group", &[rt::k(K + 18 /* high */).clone()], &[])?)) || (rt::truthy(&v_unit) && !rt::contains(rt::k(K + 19), &rt::lower(&v_unit)?)?) || rt::truthy(&rt::method(&rt::g(n::G__PRICE_SYMBOL), "search", &[rt::slice(&v_text, &rt::b(B::max, &[V::Int(0), rt::sub(&rt::method(&v_match, "start", &[], &[])?, &V::Int(3))?], &[])?, &rt::add(&rt::method(&v_match, "end", &[], &[])?, &V::Int(3))?, &V::None)?], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__PRICE_WORD), "search", &[v_head.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__PRICE_WORD), "search", &[v_tail.clone()], &[])?)));
        if !rt::truthy(&v_marked) {
            continue 'l22;
        }
        v_rate = rt::method(&rt::g(n::G__AFTER_A_RATE), "match", &[v_tail.clone()], &[])?;
        if (rt::truthy(&v_rate) && !rt::eq(&{ let o26 = v_period.clone(); if rt::truthy(&o26) { o26 } else { rt::k(K + 5 /*  */).clone() } }, &rt::lower(&rt::method(&v_rate, "group", &[V::Int(1)], &[])?)?)) {
            continue 'l22;
        }
        if rt::eq_str(&rt::lower(&v_unit)?, "k") {
            let p27_0 = rt::mul(&v_low, &V::Int(1000))?;
            let p27_1 = rt::mul(&v_high, &V::Int(1000))?;
            v_low = p27_0;
            v_high = p27_1;
        }
        v_spoken = rt::strip(&rt::slice(&v_said, &rt::method(&v_match, "start", &[], &[])?, &rt::method(&v_match, "end", &[], &[])?, &V::None)?)?;
        v_spoken = rt::method(&rt::b(B::re_sub, &[rt::k(K + 21 /* \\s+ */).clone(), rt::k(K + 22 /*   */).clone(), v_spoken.clone()], &[])?, "strip", &[rt::k(K + 23 /*  ,.;: */).clone()], &[])?;
        if rt::truthy(&rt::method(&rt::g(n::G__A_MONEY_CEILING), "search", &[v_head.clone()], &[])?) {
            continue 'l22;
        }
        let _ = rt::method(&v_found, "append", &[V::tuple(vec![rt::method(&v_match, "start", &[], &[])?, rt::method(&v_match, "end", &[], &[])?, v_low.clone(), v_high.clone(), v_spoken.clone()])], &[])?;
    }
    return Ok(v_found.clone());
}
static SIG__price_ranges_in: rt::Sig = rt::Sig { name: "_price_ranges_in", params: &["text", "period"], positional: 2, vararg: false, kwarg: false };

/// (value, spoken) for the price the person gave, from this line or one of the last three.
pub fn _the_price_they_gave(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_lines = V::Undef;
    let mut v_line = V::Undef;
    let mut v_marked = V::Undef;
    let mut v_bare = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 24 /* turns */))? } else { V::None };
    v_lines = rt::add(&V::list(vec![v_text.clone()]), &V::list({ let mut l28: Vec<V> = Vec::new();
    for x29 in rt::iter(&rt::slice(&rt::b(B::list, &[rt::b(B::reversed, &[{ let o30 = v_turns.clone(); if rt::truthy(&o30) { o30 } else { V::list(vec![]) } }], &[])?], &[])?, &V::None, &V::Int(3), &V::None)?)? {
    let v_turn = x29;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l28.push(rt::str(&{ let o31 = rt::get(&v_turn, rt::k(K + 25 /* user */))?; if rt::truthy(&o31) { o31 } else { rt::k(K + 5 /*  */).clone() } }));
    }
l28 }))?;
    'l33: for x32 in rt::iter(&v_lines)? {
        v_line = x32;
        v_marked = self::_prices_in(&[v_line.clone()])?;
        if rt::truthy(&v_marked) {
            return Ok(rt::index(&v_marked, &V::Int(-1))?);
        }
        v_bare = V::list({ let mut l34: Vec<V> = Vec::new();
        for x35 in { let mut l36: Vec<V> = Vec::new();
        for x37 in rt::iter(&self::_number_tokens(&[v_line.clone()])?)? {
        let u38 = rt::unpack(&x37, 2)?;
        let v_token = u38[0].clone();
        let v__ = u38[1].clone();
        l36.push(V::tuple(vec![self::_a_value(&[v_token.clone()])?, rt::method(&v_token, "strip", &[rt::k(K + 12 /*  , */).clone()], &[])?]));
        }
l36 }.into_iter() {
        let u39 = rt::unpack(&x35, 2)?;
        let v_value = u39[0].clone();
        let v_token = u39[1].clone();
        if !rt::ge(&v_value, &V::Int(40))? { continue; }
        l34.push(V::tuple(vec![v_value.clone(), v_token.clone()]));
        }
l34 });
        if !rt::truthy(&v_bare) {
            continue 'l33;
        }
        if rt::truthy(&rt::method(&rt::g(n::G__PRICE_WORD), "search", &[v_line.clone()], &[])?) {
            return Ok(rt::index(&v_bare, &V::Int(-1))?);
        }
        return Ok(rt::k(K + 26).clone());
    }
    return Ok(rt::k(K + 26).clone());
}
static SIG__the_price_they_gave: rt::Sig = rt::Sig { name: "_the_price_they_gave", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The price they gave with no unit on it: "my boiler service was 250".
///
/// A bare figure is only read when no line in the thread marked one as money, and the answer
/// still has to name a money range near it, so a count or a size is not turned into a price.
pub fn _a_bare_price_in_the_thread(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_lines = V::Undef;
    let mut v_line = V::Undef;
    let mut v_bare = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 24 /* turns */))? } else { V::None };
    v_lines = rt::add(&V::list(vec![v_text.clone()]), &V::list({ let mut l40: Vec<V> = Vec::new();
    for x41 in rt::iter(&rt::slice(&rt::b(B::list, &[rt::b(B::reversed, &[{ let o42 = v_turns.clone(); if rt::truthy(&o42) { o42 } else { V::list(vec![]) } }], &[])?], &[])?, &V::None, &V::Int(3), &V::None)?)? {
    let v_turn = x41;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l40.push(rt::str(&{ let o43 = rt::get(&v_turn, rt::k(K + 25 /* user */))?; if rt::truthy(&o43) { o43 } else { rt::k(K + 5 /*  */).clone() } }));
    }
l40 }))?;
    'l45: for x44 in rt::iter(&v_lines)? {
        v_line = x44;
        if rt::truthy(&self::_prices_in(&[v_line.clone()])?) {
            continue 'l45;
        }
        v_bare = V::list({ let mut l46: Vec<V> = Vec::new();
        for x47 in { let mut l48: Vec<V> = Vec::new();
        for x49 in rt::iter(&self::_number_tokens(&[v_line.clone()])?)? {
        let u50 = rt::unpack(&x49, 2)?;
        let v_token = u50[0].clone();
        let v__ = u50[1].clone();
        l48.push(self::_a_value(&[v_token.clone()])?);
        }
l48 }.into_iter() {
        let v_value = x47;
        if !rt::ge(&v_value, &V::Int(40))? { continue; }
        l46.push(v_value.clone());
        }
l46 });
        if rt::truthy(&v_bare) {
            return Ok(V::tuple(vec![rt::index(&v_bare, &V::Int(0))?, self::_the_price_said(&[rt::index(&v_bare, &V::Int(0))?])?]));
        }
    }
    return Ok(rt::k(K + 26).clone());
}
static SIG__a_bare_price_in_the_thread: rt::Sig = rt::Sig { name: "_a_bare_price_in_the_thread", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The answers the bot gave, newest first.
pub fn _answers_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_turns = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    v_found = V::list(vec![]);
    'l53: for x51 in rt::iter(&rt::b(B::reversed, &[rt::b(B::list, &[{ let o52 = v_turns.clone(); if rt::truthy(&o52) { o52 } else { V::list(vec![]) } }], &[])?], &[])?)? {
        v_turn = x51;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l53;
        }
        v_said = { let o54 = rt::get(&v_turn, rt::k(K + 28 /* bot */))?; if rt::truthy(&o54) { o54 } else { rt::get(&v_turn, rt::k(K + 27 /* reply */))? } };
        if (rt::isa(&v_said, &[B::str]) && rt::truthy(&rt::strip(&v_said)?)) {
            let _ = rt::method(&v_found, "append", &[v_said.clone()], &[])?;
        }
    }
    return Ok(v_found.clone());
}
static SIG__answers_in: rt::Sig = rt::Sig { name: "_answers_in", params: &["turns"], positional: 1, vararg: false, kwarg: false };

/// (low, high, spoken) for the range in the newest answer that is about this price, or None.
///
/// The answer can name several: a roofer's card names a patch, a flat roof and a whole roof,
/// and 400 is the patch. The nearest range wins as long as it is within three times the price -
/// a £6,000 re-roof is not read against a £150-£400 patch - and no verdict is given when two
/// ranges are within twice as near as each other, because then the answer did not say which job
/// the person is being quoted for.
///
/// A figure under every range the answer names, or over every one, is the exception: whichever
/// range is picked the verdict is the same, so the answer has said enough and the band nearest
/// the figure is the one to name. A 900 quote for a bathroom, against a card of £3,000 to £7,000
/// fitted and £8,000 to £12,000 with the plumbing changed, is worth asking about, and no card
/// that prices one job in two sizes should leave that unsaid.
pub fn _the_range_that_is_about_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answers = a[0].clone();
    let mut v_price = a[1].clone();
    let mut v_period = a[2].clone();
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    let mut v_bands = V::Undef;
    let mut v_scored = V::Undef;
    let mut v_low = V::Undef;
    let mut v_high = V::Undef;
    let mut v_spoken = V::Undef;
    let mut v_distance = V::Undef;
    let mut v_best = V::Undef;
    let mut v_near = V::Undef;
    let mut v_second = V::Undef;
    'l56: for x55 in rt::iter(&rt::slice(&v_answers, &V::None, &V::Int(2), &V::None)?)? {
        v_said = x55;
        v_found = self::_the_ranges_that_are_not_rates(&[v_said.clone(), self::_price_ranges_in(&[v_said.clone(), v_period.clone()])?])?;
        if !rt::truthy(&v_found) {
            continue 'l56;
        }
        v_bands = V::list({ let mut l57: Vec<V> = Vec::new();
        for x58 in rt::iter(&v_found)? {
        let v_item = x58;
        l57.push(V::tuple(vec![rt::index(&v_item, &V::Int(2))?, rt::index(&v_item, &V::Int(3))?, rt::index(&v_item, &V::Int(4))?]));
        }
l57 });
        if { let mut r59 = true;
        'g59: for x60 in rt::iter(&v_bands)? {
        let u61 = rt::unpack(&x60, 3)?;
        let v_low = u61[0].clone();
        let v__ = u61[1].clone();
        let v__ = u61[2].clone();
        if !rt::lt(&v_price, &v_low)? { r59 = false; break 'g59; }
        }
r59 } {
            return Ok(rt::b(B::min, &[v_bands.clone()], &[])?);
        }
        if { let mut r62 = true;
        'g62: for x63 in rt::iter(&v_bands)? {
        let u64 = rt::unpack(&x63, 3)?;
        let v__ = u64[0].clone();
        let v_high = u64[1].clone();
        let v__ = u64[2].clone();
        if !rt::gt(&v_price, &v_high)? { r62 = false; break 'g62; }
        }
r62 } {
            return Ok(rt::b(B::max, &[v_bands.clone()], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["band"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
            let _depth = rt::enter()?;
            let mut v_band = a[0].clone();
            Ok(rt::index(&v_band, &V::Int(1))?)
}) })])?);
        }
        v_scored = V::list(vec![]);
        'l66: for x65 in rt::iter(&v_bands)? {
            let w67 = x65;
            let u67 = rt::unpack(&w67, 3)?;
            v_low = u67[0].clone();
            v_high = u67[1].clone();
            v_spoken = u67[2].clone();
            if { let c68_0 = v_low.clone(); let c68_1 = v_price.clone(); rt::le(&c68_0, &c68_1)? && { let c68_2 = v_high.clone(); rt::le(&c68_1, &c68_2)? } } {
                v_distance = V::Float(0.0);
            } else {
                if rt::gt(&v_price, &v_high)? {
                    v_distance = rt::sub(&v_price, &v_high)?;
                } else {
                    v_distance = rt::sub(&v_low, &v_price)?;
                }
            }
            let _ = rt::method(&v_scored, "append", &[V::tuple(vec![v_distance.clone(), v_low.clone(), v_high.clone(), v_spoken.clone()])], &[])?;
        }
        let _ = rt::method(&v_scored, "sort", &[], &[])?;
        v_best = rt::index(&v_scored, &V::Int(0))?;
        if (rt::gt(&v_price, &rt::index(&v_best, &V::Int(2))?)? && rt::gt(&v_price, &rt::mul(&rt::index(&v_best, &V::Int(2))?, &V::Int(3))?)?) {
            continue 'l56;
        }
        if (rt::lt(&v_price, &rt::index(&v_best, &V::Int(1))?)? && rt::lt(&rt::mul(&v_price, &V::Int(3))?, &rt::index(&v_best, &V::Int(1))?)?) {
            continue 'l56;
        }
        if rt::gt(&V::int(rt::len(&v_scored)?), &V::Int(1))? {
            let p69_0 = rt::index(&rt::index(&v_scored, &V::Int(0))?, &V::Int(0))?;
            let p69_1 = rt::index(&rt::index(&v_scored, &V::Int(1))?, &V::Int(0))?;
            v_near = p69_0;
            v_second = p69_1;
            if (rt::truthy(&v_near) && rt::lt(&v_second, &rt::mul(&v_near, &V::Int(2))?)?) {
                continue 'l56;
            }
        }
        return Ok(V::tuple(vec![rt::index(&v_best, &V::Int(1))?, rt::index(&v_best, &V::Int(2))?, rt::index(&v_best, &V::Int(3))?]));
    }
    return Ok(V::None);
}
static SIG__the_range_that_is_about_it: rt::Sig = rt::Sig { name: "_the_range_that_is_about_it", params: &["answers", "price", "period"], positional: 3, vararg: false, kwarg: false };

/// The verdict for a figure that falls between two bands the card prices, or None.
pub fn _the_between_verdict(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_mine = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_below = a[2].clone();
    let mut v_above = a[3].clone();
    let mut v_memory = a[4].clone();
    let mut v_price = V::Undef;
    let mut v_line = V::Undef;
    v_price = self::_the_figure_in_the_range_s_style(&[v_mine.clone(), v_said.clone(), v_below.clone()])?;
    v_line = crate::compose::pick(&[rt::b(B::list, &[rt::g(n::G_A_PRICE_BETWEEN)], &[])?, v_memory.clone(), rt::add(rt::k(K + 29 /* between */), &rt::str(&v_mine))?])?;
    if !rt::truthy(&v_line) {
        return Ok(V::None);
    }
    let r70: Result<(), rt::Exc> = 't70: {
        return Ok(rt::tr!('t70, rt::method(&v_line, "format", &[], &[("price", v_price.clone()), ("below", v_below.clone()), ("above", v_above.clone()), ("Price", rt::tr!('t70, rt::add(&rt::tr!('t70, rt::method(&rt::tr!('t70, rt::slice(&v_price, &V::None, &V::Int(1), &V::None)), "upper", &[], &[])), &rt::tr!('t70, rt::slice(&v_price, &V::Int(1), &V::None, &V::None)))))])));
        Ok(())
    };
    if let Err(e70) = r70 {
        if e70.is(&[rt::Kind::KeyError, rt::Kind::IndexError, rt::Kind::ValueError]) {
            return Ok(V::None);
        } else
        {
        return Err(e70);
        }
    }
    unreachable!();
}
static SIG__the_between_verdict: rt::Sig = rt::Sig { name: "_the_between_verdict", params: &["mine", "said", "below", "above", "memory"], positional: 5, vararg: false, kwarg: false };

/// The judgement said in the answer's own words: inside, above or below its range.
///
/// `own` is the card this turn earns, which the person does not see when the verdict takes its
/// place: the words that point back at an answer on the screen are left out, so nothing says
/// "the answer there" about a card that was never shown.
pub fn _the_verdict(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_mine = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_low = a[2].clone();
    let mut v_high = a[3].clone();
    let mut v_spoken = a[4].clone();
    let mut v_memory = a[5].clone();
    let mut v_own = a[6].clone();
    let mut v_price = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_told = V::Undef;
    let mut v_lines = V::Undef;
    let mut v_stood = V::Undef;
    let mut v_line = V::Undef;
    v_price = self::_the_figure_in_the_range_s_style(&[v_mine.clone(), v_said.clone(), v_spoken.clone()])?;
    if { let c71_0 = v_low.clone(); let c71_1 = v_mine.clone(); rt::le(&c71_0, &c71_1)? && { let c71_2 = v_high.clone(); rt::le(&c71_1, &c71_2)? } } {
        let p72_0 = rt::g(n::G_A_PRICE_INSIDE);
        let p72_1 = rt::k(K + 30 /* inside */).clone();
        v_pool = p72_0;
        v_told = p72_1;
    } else {
        if rt::gt(&v_mine, &v_high)? {
            let p73_0 = rt::g(n::G_A_PRICE_OVER);
            let p73_1 = rt::k(K + 31 /* over */).clone();
            v_pool = p73_0;
            v_told = p73_1;
        } else {
            let p74_0 = rt::g(n::G_A_PRICE_UNDER);
            let p74_1 = rt::k(K + 32 /* under */).clone();
            v_pool = p74_0;
            v_told = p74_1;
        }
    }
    v_lines = rt::b(B::list, &[v_pool.clone()], &[])?;
    if rt::truthy(&v_own) {
        v_stood = V::list({ let mut l75: Vec<V> = Vec::new();
        for x76 in rt::iter(&v_lines)? {
        let v_line = x76;
        if !!rt::contains(&v_line, rt::k(K + 33 /* the answer */))? { continue; }
        l75.push(v_line.clone());
        }
l75 });
        v_lines = { let o77 = v_stood.clone(); if rt::truthy(&o77) { o77 } else { v_lines.clone() } };
    }
    v_line = crate::compose::pick(&[v_lines.clone(), v_memory.clone(), rt::add(&v_told, &rt::str(&v_mine))?])?;
    if !rt::truthy(&v_line) {
        return Ok(V::None);
    }
    let r78: Result<(), rt::Exc> = 't78: {
        return Ok(rt::tr!('t78, rt::method(&v_line, "format", &[], &[("aim", v_spoken.clone()), ("price", v_price.clone()), ("Price", rt::tr!('t78, rt::add(&rt::tr!('t78, rt::method(&rt::tr!('t78, rt::slice(&v_price, &V::None, &V::Int(1), &V::None)), "upper", &[], &[])), &rt::tr!('t78, rt::slice(&v_price, &V::Int(1), &V::None, &V::None)))))])));
        Ok(())
    };
    if let Err(e78) = r78 {
        if e78.is(&[rt::Kind::KeyError, rt::Kind::IndexError, rt::Kind::ValueError]) {
            return Ok(V::None);
        } else
        {
        return Err(e78);
        }
    }
    unreachable!();
}
static SIG__the_verdict: rt::Sig = rt::Sig { name: "_the_verdict", params: &["mine", "said", "low", "high", "spoken", "memory", "own"], positional: 7, vararg: false, kwarg: false };

/// The thing the line prices ("a haircut"), or "" when the line names no thing at all.
pub fn _the_thing_priced(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_left = V::Undef;
    let mut v_words = V::Undef;
    v_left = rt::method(&rt::g(n::G__PRICE_SYMBOL), "sub", &[rt::k(K + 22 /*   */).clone(), rt::str(&{ let o79 = v_text.clone(); if rt::truthy(&o79) { o79 } else { rt::k(K + 5 /*  */).clone() } })], &[])?;
    v_left = rt::lower(&rt::b(B::re_sub, &[rt::k(K + 34 /* \\d[\\d,.]* */).clone(), rt::k(K + 22 /*   */).clone(), v_left.clone()], &[])?)?;
    v_words = V::list({ let mut l80: Vec<V> = Vec::new();
    for x81 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 35 /* [a-z']+ */).clone(), v_left.clone()], &[])?)? {
    let v_word = x81;
    if !!rt::contains(&rt::g(n::G__ASK_WORDS), &v_word)? { continue; }
    l80.push(v_word.clone());
    }
l80 });
    return Ok(rt::method(rt::k(K + 22 /*   */), "join", &[v_words.clone()], &[])?);
}
static SIG__the_thing_priced: rt::Sig = rt::Sig { name: "_the_thing_priced", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// (value, spoken) for the figure the line is asking a judgement on, or (None, "").
pub fn _the_price_they_mean(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_mine = V::Undef;
    let mut v_said = V::Undef;
    let w82 = self::_the_price_they_gave(&[v_text.clone(), v_memory.clone()])?;
    let u82 = rt::unpack(&w82, 2)?;
    v_mine = u82[0].clone();
    v_said = u82[1].clone();
    if !rt::truthy(&v_mine) {
        let w83 = self::_a_bare_price_in_the_thread(&[v_text.clone(), v_memory.clone()])?;
        let u83 = rt::unpack(&w83, 2)?;
        v_mine = u83[0].clone();
        v_said = u83[1].clone();
    }
    return Ok(V::tuple(vec![v_mine.clone(), v_said.clone()]));
}
static SIG__the_price_they_mean: rt::Sig = rt::Sig { name: "_the_price_they_mean", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The period the person put their own figure in - "a month", "a week" - or None.
///
/// A bill of "200 this month" is compared with a range the answer gave "a month"; a quote for a
/// whole job is not compared with a roofer's day rate.
pub fn _the_period_they_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_lines = V::Undef;
    let mut v_line = V::Undef;
    let mut v_found = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 24 /* turns */))? } else { V::None };
    v_lines = rt::add(&V::list(vec![v_text.clone()]), &V::list({ let mut l84: Vec<V> = Vec::new();
    for x85 in rt::iter(&rt::slice(&rt::b(B::list, &[rt::b(B::reversed, &[{ let o86 = v_turns.clone(); if rt::truthy(&o86) { o86 } else { V::list(vec![]) } }], &[])?], &[])?, &V::None, &V::Int(3), &V::None)?)? {
    let v_turn = x85;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l84.push(rt::str(&{ let o87 = rt::get(&v_turn, rt::k(K + 25 /* user */))?; if rt::truthy(&o87) { o87 } else { rt::k(K + 5 /*  */).clone() } }));
    }
l84 }))?;
    'l89: for x88 in rt::iter(&v_lines)? {
        v_line = x88;
        v_found = rt::b(B::re_search, &[rt::k(K + 36).clone(), v_line.clone(), V::Int(2)], &[])?;
        if rt::truthy(&v_found) {
            return Ok(rt::lower(&rt::method(&v_found, "group", &[V::Int(1)], &[])?)?);
        }
    }
    return Ok(V::None);
}
static SIG__the_period_they_said: rt::Sig = rt::Sig { name: "_the_period_they_said", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The ask when it is about a figure, or None when the words after it name another quantity.
pub fn _a_price_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_words = V::Undef;
    let mut v_first = V::Undef;
    v_found = rt::method(&rt::g(n::G_A_PRICE_ASK), "search", &[v_text.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    v_tail = rt::b(B::re_sub, &[rt::k(K + 37 /* ^\\s*of\\b */).clone(), rt::k(K + 5 /*  */).clone(), rt::slice(&v_text, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?], &[("flags", V::Int(2))])?;
    v_words = rt::b(B::re_findall, &[rt::k(K + 35 /* [a-z']+ */).clone(), rt::lower(&v_tail)?], &[])?;
    if !rt::truthy(&v_words) {
        return Ok(v_found.clone());
    }
    v_first = rt::index(&v_words, &V::Int(0))?;
    if (rt::truthy(&rt::method(&rt::lower(&rt::method(&v_found, "group", &[V::Int(0)], &[])?)?, "endswith", &[rt::k(K + 38 /* a lot */).clone()], &[])?) && rt::eq_str(&v_first, "of")) {
        return Ok(if (rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))? && rt::contains(&rt::g(n::G__A_MONEY_AFTER_THE_ASK), &rt::index(&v_words, &V::Int(1))?)?) { v_found.clone() } else { V::None });
    }
    if (rt::contains(&rt::g(n::G__A_MONEY_AFTER_THE_ASK), &v_first)? || rt::contains(&rt::g(n::G__A_PHRASE_AFTER_THE_ASK), &v_first)?) {
        return Ok(v_found.clone());
    }
    return Ok(V::None);
}
static SIG__a_price_ask: rt::Sig = rt::Sig { name: "_a_price_ask", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether the newest answer prices only a day or an hour of the work, and never the job.
pub fn _a_rate_is_all_the_answer_names(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answers = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    'l91: for x90 in rt::iter(&rt::slice(&v_answers, &V::None, &V::Int(1), &V::None)?)? {
        v_said = x90;
        v_found = self::_price_ranges_in(&[v_said.clone(), V::None])?;
        if (rt::truthy(&v_found) && !rt::truthy(&self::_the_ranges_that_are_not_rates(&[v_said.clone(), v_found.clone()])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_rate_is_all_the_answer_names: rt::Sig = rt::Sig { name: "_a_rate_is_all_the_answer_names", params: &["answers"], positional: 1, vararg: false, kwarg: false };

/// What settles a figure for a whole job: the same job priced a second time.
pub fn _a_second_quote_is_the_test(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let _ = rt::import_from(crate::compose::prices::ID, "A_JOB_JUDGED")?;
    return Ok(crate::compose::pick(&[rt::b(B::list, &[rt::g(crate::compose::prices::n::G_A_JOB_JUDGED)], &[])?, v_memory.clone(), rt::k(K + 40 /* jobjudged */).clone()])?);
}
static SIG__a_second_quote_is_the_test: rt::Sig = rt::Sig { name: "_a_second_quote_is_the_test", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// A line asking whether a figure they gave is high or low, from the answer already given.
pub fn judged(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_answers = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_said = V::Undef;
    let mut v_period = V::Undef;
    let mut v_aim = V::Undef;
    let mut v_low = V::Undef;
    let mut v_high = V::Undef;
    let mut v_spoken = V::Undef;
    if (!rt::isa(&v_text, &[B::str]) || !rt::isa(&v_memory, &[B::dict])) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::_a_price_ask(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    v_turns = rt::get(&v_memory, rt::k(K + 24 /* turns */))?;
    v_answers = self::_answers_in(&[v_turns.clone()])?;
    if !rt::truthy(&v_answers) {
        return Ok(V::None);
    }
    let w92 = self::_the_price_they_mean(&[v_text.clone(), v_memory.clone()])?;
    let u92 = rt::unpack(&w92, 2)?;
    v_mine = u92[0].clone();
    v_said = u92[1].clone();
    if !rt::truthy(&v_mine) {
        return Ok(V::None);
    }
    v_said = self::_the_money_said_back(&[v_said.clone(), v_text.clone()])?;
    v_period = self::_the_period_they_said(&[v_text.clone(), v_memory.clone()])?;
    v_aim = self::_the_range_that_is_about_it(&[v_answers.clone(), v_mine.clone(), v_period.clone()])?;
    if rt::is_none(&v_aim) {
        if (!rt::truthy(&v_period) && rt::truthy(&self::_a_rate_is_all_the_answer_names(&[v_answers.clone()])?)) {
            return Ok(self::_a_second_quote_is_the_test(&[v_memory.clone()])?);
        }
        return Ok(V::None);
    }
    let w93 = v_aim.clone();
    let u93 = rt::unpack(&w93, 3)?;
    v_low = u93[0].clone();
    v_high = u93[1].clone();
    v_spoken = u93[2].clone();
    return Ok(self::_the_verdict(&[v_mine.clone(), v_said.clone(), v_low.clone(), v_high.clone(), v_spoken.clone(), v_memory.clone(), V::Bool(false)])?);
}
static SIG_judged: rt::Sig = rt::Sig { name: "judged", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// A price the line gives for a thing, judged against the range the answer for it names.
///
/// "is 6000 too much for a new boiler" is answered with the card for a new boiler, which says
/// what one usually costs - and the person's own figure is never put beside it. Unlike the ask a
/// turn later, this one names the thing it prices, so the card this line earns is the right card
/// and its range is the range to read.
///
/// Two conditions keep it honest. The line has to name a thing ("is that a lot" prices nothing
/// the card can be trusted for, and the answer a turn ago is where that ask belongs), and the
/// card has to say one thing about the figure: inside one of its ranges, or above all of them,
/// or below all of them. A card that prices several jobs - a cut, a colour, a blow dry - has the
/// figure over one and under another, and then it has not said which job is being priced, so
/// nothing is claimed here.
pub fn judged_with_the_card(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_answer = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_asked = V::Undef;
    let mut v_tokens = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_marked = V::Undef;
    let mut v_said = V::Undef;
    let mut v_verdict = V::Undef;
    let mut v_opening = V::Undef;
    if (!rt::isa(&v_text, &[B::str]) || !rt::isa(&v_answer, &[B::str])) {
        return Ok(V::None);
    }
    v_asked = rt::method(&rt::g(n::G_A_PRICE_ASK_WITH_THE_THING), "search", &[v_text.clone()], &[])?;
    if !rt::truthy(&v_asked) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::_the_thing_priced(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    v_tokens = self::_number_tokens(&[rt::method(&v_asked, "group", &[rt::k(K + 41 /* figure */).clone()], &[])?])?;
    if rt::truthy(&v_tokens) {
        let r94: Result<(), rt::Exc> = 't94: {
            v_mine = rt::tr!('t94, self::_a_value(&[rt::tr!('t94, rt::index(&rt::tr!('t94, rt::index(&v_tokens, &V::Int(-1))), &V::Int(0)))]));
            Ok(())
        };
        if let Err(e94) = r94 {
            if e94.is(&[rt::Kind::TypeError, rt::Kind::ValueError]) {
                return Ok(V::None);
            } else
            {
            return Err(e94);
            }
        }
        if (rt::truthy(&v_mine) && rt::truthy(&rt::method(&rt::g(n::G__AFTER_A_RATE), "match", &[{ let o95 = rt::slice(&v_text, &rt::index(&rt::index(&v_tokens, &V::Int(-1))?, &V::Int(1))?, &rt::add(&rt::index(&rt::index(&v_tokens, &V::Int(-1))?, &V::Int(1))?, &V::Int(12))?, &V::None)?; if rt::truthy(&o95) { o95 } else { rt::k(K + 5 /*  */).clone() } }], &[])?)) {
            return Ok(V::None);
        }
    } else {
        v_marked = self::_prices_in(&[v_text.clone()])?;
        v_mine = if rt::truthy(&v_marked) { rt::index(&rt::index(&v_marked, &V::Int(-1))?, &V::Int(0))? } else { V::None };
        if !rt::truthy(&v_mine) {
            return Ok(V::None);
        }
        if !rt::truthy(&rt::method(&rt::g(n::G__A_PRICE_FOR_THE_THING), "search", &[v_text.clone()], &[])?) {
            return Ok(V::None);
        }
    }
    if !rt::truthy(&v_mine) {
        return Ok(V::None);
    }
    v_said = self::_the_price_said(&[v_mine.clone()])?;
    v_verdict = self::_the_verdict_against_a_card(&[v_mine.clone(), v_said.clone(), v_answer.clone(), v_memory.clone(), V::Bool(true)])?;
    if rt::truthy(&v_verdict) {
        return Ok(v_verdict.clone());
    }
    v_opening = rt::index(&rt::b(B::re_split, &[rt::k(K + 42 /* (?<=[.!?])\\s */).clone(), rt::strip(&v_answer)?], &[("maxsplit", V::Int(1))])?, &V::Int(0))?;
    if !rt::eq(&v_opening, &v_answer) {
        v_verdict = self::_the_verdict_against_a_card(&[v_mine.clone(), v_said.clone(), v_opening.clone(), v_memory.clone(), V::Bool(false)])?;
        if rt::truthy(&v_verdict) {
            return Ok(v_verdict.clone());
        }
    }
    return Ok(self::_the_verdict_against_a_card(&[v_mine.clone(), v_said.clone(), v_answer.clone(), v_memory.clone(), V::Bool(false)])?);
}
static SIG_judged_with_the_card: rt::Sig = rt::Sig { name: "judged_with_the_card", params: &["text", "answer", "memory"], positional: 3, vararg: false, kwarg: false };

/// The card's ranges that price the thing, leaving out a rate for a day or an hour of it.
pub fn _the_ranges_that_are_not_rates(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_ranges = a[1].clone();
    let mut v_kept = V::Undef;
    let mut v_item = V::Undef;
    let mut v_start = V::Undef;
    let mut v_end = V::Undef;
    let mut v_left = V::Undef;
    let mut v_after = V::Undef;
    let mut v_right = V::Undef;
    let mut v_sentence = V::Undef;
    v_kept = V::list(vec![]);
    'l97: for x96 in rt::iter(&v_ranges)? {
        v_item = x96;
        let p98_0 = rt::index(&v_item, &V::Int(0))?;
        let p98_1 = rt::index(&v_item, &V::Int(1))?;
        v_start = p98_0;
        v_end = p98_1;
        v_left = rt::b(B::max, &[rt::method(&v_answer, "rfind", &[rt::k(K + 43 /* . */).clone(), V::Int(0), v_start.clone()], &[])?, rt::method(&v_answer, "rfind", &[rt::k(K + 44 /* \n */).clone(), V::Int(0), v_start.clone()], &[])?], &[])?;
        v_after = V::list({ let mut l99: Vec<V> = Vec::new();
        for x100 in rt::iter(&V::tuple(vec![rt::method(&v_answer, "find", &[rt::k(K + 43 /* . */).clone(), v_end.clone()], &[])?, rt::method(&v_answer, "find", &[rt::k(K + 44 /* \n */).clone(), v_end.clone()], &[])?]))? {
        let v_at = x100;
        if !!rt::eq(&v_at, &V::Int(-1)) { continue; }
        l99.push(v_at.clone());
        }
l99 });
        v_right = if rt::truthy(&v_after) { rt::b(B::min, &[v_after.clone()], &[])? } else { V::int(rt::len(&v_answer)?) };
        v_sentence = rt::slice(&v_answer, &rt::add(&v_left, &V::Int(1))?, &v_right, &V::None)?;
        if (rt::truthy(&rt::method(&rt::g(n::G__A_RATE_IN_THE_SENTENCE), "search", &[v_sentence.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__AFTER_A_RATE), "match", &[rt::slice(&v_answer, &v_end, &rt::add(&v_end, &V::Int(20))?, &V::None)?], &[])?)) {
            continue 'l97;
        }
        let _ = rt::method(&v_kept, "append", &[v_item.clone()], &[])?;
    }
    return Ok(v_kept.clone());
}
static SIG__the_ranges_that_are_not_rates: rt::Sig = rt::Sig { name: "_the_ranges_that_are_not_rates", params: &["answer", "ranges"], positional: 2, vararg: false, kwarg: false };

/// The verdict when the card's ranges say one thing about the figure, else None.
///
/// `definite_only` asks for the claim the card makes outright - inside one of its bands, or above
/// them all, or below them all - and leaves the gap between two bands to the opening sentence,
/// which is the part that prices the thing the card is about rather than what something smaller
/// costs. Without it, a boiler at 1,200 came back between the price of a boiler service and the
/// price of a boiler.
pub fn _the_verdict_against_a_card(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_mine = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_answer = a[2].clone();
    let mut v_memory = a[3].clone();
    let mut v_definite_only = a[4].clone();
    let mut v_ranges = V::Undef;
    let mut v_holds = V::Undef;
    let mut v__ = V::Undef;
    let mut v_low = V::Undef;
    let mut v_high = V::Undef;
    let mut v_spoken = V::Undef;
    let mut v_under = V::Undef;
    let mut v_over = V::Undef;
    let mut v_near = V::Undef;
    let mut v_far = V::Undef;
    v_ranges = self::_the_ranges_that_are_not_rates(&[v_answer.clone(), self::_price_ranges_in(&[v_answer.clone(), V::None])?])?;
    if !rt::truthy(&v_ranges) {
        return Ok(V::None);
    }
    v_holds = V::list({ let mut l101: Vec<V> = Vec::new();
    for x102 in rt::iter(&v_ranges)? {
    let v_item = x102;
    if !{ let c103_0 = rt::index(&v_item, &V::Int(2))?; let c103_1 = v_mine.clone(); rt::le(&c103_0, &c103_1)? && { let c103_2 = rt::index(&v_item, &V::Int(3))?; rt::le(&c103_1, &c103_2)? } } { continue; }
    l101.push(v_item.clone());
    }
l101 });
    if rt::truthy(&v_holds) {
        let w104 = rt::index(&v_holds, &V::Int(0))?;
        let u104 = rt::unpack(&w104, 5)?;
        v__ = u104[0].clone();
        v__ = u104[1].clone();
        v_low = u104[2].clone();
        v_high = u104[3].clone();
        v_spoken = u104[4].clone();
        return Ok(self::_the_verdict(&[v_mine.clone(), v_said.clone(), v_low.clone(), v_high.clone(), v_spoken.clone(), v_memory.clone(), V::Bool(true)])?);
    }
    if { let mut r105 = true;
    'g105: for x106 in rt::iter(&v_ranges)? {
    let v_item = x106;
    if !rt::gt(&rt::index(&v_item, &V::Int(2))?, &v_mine)? { r105 = false; break 'g105; }
    }
r105 } {
        let w107 = rt::b(B::min, &[v_ranges.clone()], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["item"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
        let _depth = rt::enter()?;
        let mut v_item = a[0].clone();
        Ok(rt::index(&v_item, &V::Int(2))?)
}) })])?;
        let u107 = rt::unpack(&w107, 5)?;
        v__ = u107[0].clone();
        v__ = u107[1].clone();
        v_low = u107[2].clone();
        v_high = u107[3].clone();
        v_spoken = u107[4].clone();
        return Ok(self::_the_verdict(&[v_mine.clone(), v_said.clone(), v_low.clone(), v_high.clone(), v_spoken.clone(), v_memory.clone(), V::Bool(true)])?);
    }
    if { let mut r108 = true;
    'g108: for x109 in rt::iter(&v_ranges)? {
    let v_item = x109;
    if !rt::lt(&rt::index(&v_item, &V::Int(3))?, &v_mine)? { r108 = false; break 'g108; }
    }
r108 } {
        let w110 = rt::b(B::max, &[v_ranges.clone()], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["item"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
        let _depth = rt::enter()?;
        let mut v_item = a[0].clone();
        Ok(rt::index(&v_item, &V::Int(3))?)
}) })])?;
        let u110 = rt::unpack(&w110, 5)?;
        v__ = u110[0].clone();
        v__ = u110[1].clone();
        v_low = u110[2].clone();
        v_high = u110[3].clone();
        v_spoken = u110[4].clone();
        return Ok(self::_the_verdict(&[v_mine.clone(), v_said.clone(), v_low.clone(), v_high.clone(), v_spoken.clone(), v_memory.clone(), V::Bool(true)])?);
    }
    if rt::truthy(&v_definite_only) {
        return Ok(V::None);
    }
    v_under = V::list({ let mut l111: Vec<V> = Vec::new();
    for x112 in rt::iter(&v_ranges)? {
    let v_item = x112;
    if !rt::lt(&rt::index(&v_item, &V::Int(3))?, &v_mine)? { continue; }
    l111.push(v_item.clone());
    }
l111 });
    v_over = V::list({ let mut l113: Vec<V> = Vec::new();
    for x114 in rt::iter(&v_ranges)? {
    let v_item = x114;
    if !rt::gt(&rt::index(&v_item, &V::Int(2))?, &v_mine)? { continue; }
    l113.push(v_item.clone());
    }
l113 });
    if (rt::truthy(&v_under) && rt::truthy(&v_over)) {
        v_near = rt::b(B::max, &[v_under.clone()], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["item"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
        let _depth = rt::enter()?;
        let mut v_item = a[0].clone();
        Ok(rt::index(&v_item, &V::Int(3))?)
}) })])?;
        v_far = rt::b(B::min, &[v_over.clone()], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["item"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
        let _depth = rt::enter()?;
        let mut v_item = a[0].clone();
        Ok(rt::index(&v_item, &V::Int(2))?)
}) })])?;
        if rt::le(&rt::sub(&rt::index(&v_far, &V::Int(2))?, &rt::index(&v_near, &V::Int(3))?)?, &rt::sub(&rt::index(&v_near, &V::Int(3))?, &rt::index(&v_near, &V::Int(2))?)?)? {
            return Ok(self::_the_between_verdict(&[v_mine.clone(), v_said.clone(), rt::index(&v_near, &V::Int(4))?, rt::index(&v_far, &V::Int(4))?, v_memory.clone()])?);
        }
        return Ok(self::_the_verdict(&[v_mine.clone(), v_said.clone(), rt::index(&v_near, &V::Int(2))?, rt::index(&v_near, &V::Int(3))?, rt::index(&v_near, &V::Int(4))?, v_memory.clone(), V::Bool(true)])?);
    }
    return Ok(V::None);
}
static SIG__the_verdict_against_a_card: rt::Sig = rt::Sig { name: "_the_verdict_against_a_card", params: &["mine", "said", "answer", "memory", "definite_only"], positional: 5, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_A_PRICE_ASK, rt::pattern(rt::k(K + 45), &V::Int(2))?);
    rt::gset(n::G__PRICE_SYMBOL, rt::pattern(rt::k(K + 46 /* £|\\$|€ */), &V::Int(0))?);
    rt::gset(n::G__PRICE_WORD, rt::pattern(rt::k(K + 47), &V::Int(2))?);
    rt::gset(n::G__AFTER_A_RATE, rt::pattern(rt::k(K + 48), &V::Int(2))?);
    rt::gset(n::G__A_MONEY_CEILING, rt::pattern(rt::k(K + 49), &V::Int(2))?);
    rt::gset(n::G__PRICE_RANGE, rt::pattern(rt::k(K + 50), &V::Int(2))?);
    rt::gset(n::G__money, rt::def(&SIG__money, vec![], self::_money));
    rt::gset(n::G__a_value, rt::def(&SIG__a_value, vec![], self::_a_value));
    rt::gset(n::G__the_money_said_back, rt::def(&SIG__the_money_said_back, vec![], self::_the_money_said_back));
    rt::gset(n::G__the_price_said, rt::def(&SIG__the_price_said, vec![], self::_the_price_said));
    rt::gset(n::G_A_PRICE_SYMBOL_ONLY, rt::pattern(rt::k(K + 6 /* [£$€] */), &V::Int(0))?);
    rt::gset(n::G__the_figure_in_the_range_s_style, rt::def(&SIG__the_figure_in_the_range_s_style, vec![], self::_the_figure_in_the_range_s_style));
    rt::gset(n::G__number_tokens, rt::def(&SIG__number_tokens, vec![], self::_number_tokens));
    rt::gset(n::G__prices_in, rt::def(&SIG__prices_in, vec![], self::_prices_in));
    rt::gset(n::G__a_price_at_a_rate, rt::def(&SIG__a_price_at_a_rate, vec![], self::_a_price_at_a_rate));
    rt::gset(n::G__price_ranges_in, rt::def(&SIG__price_ranges_in, vec![V::Undef, V::None], self::_price_ranges_in));
    rt::gset(n::G__the_price_they_gave, rt::def(&SIG__the_price_they_gave, vec![], self::_the_price_they_gave));
    rt::gset(n::G__a_bare_price_in_the_thread, rt::def(&SIG__a_bare_price_in_the_thread, vec![], self::_a_bare_price_in_the_thread));
    rt::gset(n::G__answers_in, rt::def(&SIG__answers_in, vec![], self::_answers_in));
    rt::gset(n::G__the_range_that_is_about_it, rt::def(&SIG__the_range_that_is_about_it, vec![V::Undef, V::Undef, V::None], self::_the_range_that_is_about_it));
    rt::gset(n::G_A_PRICE_INSIDE, rt::k(K + 51).clone());
    rt::gset(n::G_A_PRICE_OVER, rt::k(K + 52).clone());
    rt::gset(n::G_A_PRICE_UNDER, rt::k(K + 53).clone());
    rt::gset(n::G_A_PRICE_BETWEEN, rt::k(K + 54).clone());
    rt::gset(n::G__the_between_verdict, rt::def(&SIG__the_between_verdict, vec![], self::_the_between_verdict));
    rt::gset(n::G__the_verdict, rt::def(&SIG__the_verdict, vec![V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, V::Bool(false)], self::_the_verdict));
    rt::gset(n::G_A_PRICE_ASK_WITH_THE_THING, rt::pattern(rt::k(K + 55), &V::Int(2))?);
    rt::gset(n::G__A_PRICE_FOR_THE_THING, rt::pattern(rt::k(K + 56), &V::Int(2))?);
    rt::gset(n::G__ASK_WORDS, rt::const_set(rt::k(K + 57), true));
    rt::gset(n::G__the_thing_priced, rt::def(&SIG__the_thing_priced, vec![], self::_the_thing_priced));
    rt::gset(n::G__the_price_they_mean, rt::def(&SIG__the_price_they_mean, vec![], self::_the_price_they_mean));
    rt::gset(n::G__the_period_they_said, rt::def(&SIG__the_period_they_said, vec![], self::_the_period_they_said));
    rt::gset(n::G__A_MONEY_AFTER_THE_ASK, rt::const_set(rt::k(K + 58), true));
    rt::gset(n::G__A_PHRASE_AFTER_THE_ASK, rt::const_set(rt::k(K + 59), true));
    rt::gset(n::G__a_price_ask, rt::def(&SIG__a_price_ask, vec![], self::_a_price_ask));
    rt::gset(n::G__a_rate_is_all_the_answer_names, rt::def(&SIG__a_rate_is_all_the_answer_names, vec![], self::_a_rate_is_all_the_answer_names));
    rt::gset(n::G__a_second_quote_is_the_test, rt::def(&SIG__a_second_quote_is_the_test, vec![], self::_a_second_quote_is_the_test));
    rt::gset(n::G_judged, rt::def(&SIG_judged, vec![], self::judged));
    rt::gset(n::G_judged_with_the_card, rt::def(&SIG_judged_with_the_card, vec![], self::judged_with_the_card));
    rt::gset(n::G__A_RATE_IN_THE_SENTENCE, rt::pattern(rt::k(K + 60), &V::Int(2))?);
    rt::gset(n::G__the_ranges_that_are_not_rates, rt::def(&SIG__the_ranges_that_are_not_rates, vec![], self::_the_ranges_that_are_not_rates));
    rt::gset(n::G__the_verdict_against_a_card, rt::def(&SIG__the_verdict_against_a_card, vec![V::Undef, V::Undef, V::Undef, V::Undef, V::Bool(false)], self::_the_verdict_against_a_card));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
