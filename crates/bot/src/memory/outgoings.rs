//! Generated from `bot/memory/outgoings.py` by tools/py2rs.py.
//!
//! What comes in and what goes out: "im on 1800 a month and rent is 700".
//!
//! A person setting out their month says the two figures together, because together they are the one
//! thing worth knowing: what is left. Nothing in the bot read the pair. Each figure found a card of
//! its own, or a receipt:
//!
//! ```
//! im on 1800 a month and rent is 700        -> "Tell the landlord in writing before the next rent
//!                                               day, and ask the council about a Discretionary
//!                                               Housing Payment..."   (the arrears card)
//! i earn 1800 and my rent is 700            -> "Thanks for telling me - I'm here if you want to dig
//!                                               into any of that."
//! i take home 1800 and rent is 700          -> "Coming into the UK you can bring 4 litres of
//!                                               spirits..."   (the duty-free entry, off "take home")
//! we bring in 2400 and the mortgage is 900  -> "Got it. Is there anything you'd like a hand with?"
//! rent is 700                               -> the arrears card again, to somebody who is not behind
//! ```
//!
//! The arrears card is right for "i cant pay my rent" and wrong for "rent is 700". The duty-free card
//! is right for nothing here at all: the words "take home" found it. The two figures are the line, so
//! the two figures are what the reply is about.
//!
//! Three shapes, each answered with arithmetic on the person's own numbers:
//!
//! * what comes in and what goes out in one line - "im on 1800 a month and rent is 700" - and what is
//!   left after the rent is the answer;
//! * the cost on its own after the income was said a turn or two before ("i earn about 1800 a month" /
//!   "and rent is 900"), which is the same sum with the income read off the chat;
//! * the income on its own when the chat is already about putting money by ("how much should i save
//!   each month" / "i earn about 1800 a month"), which is the share of *their* figure rather than the
//!   share of the example figure the money entry uses.
//!
//! Nothing is invented: every figure in the reply is one the person gave, or a share the money entry
//! already uses ("put away 10 to 20 percent of your take-home", "a tenth to a fifth"). What is not a
//! budget line is left alone - arrears, an eviction notice, a rent that is going up, a tax code, and
//! every ask ("should i overpay", "how do i budget") belong to the readings that answer them.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 346;
const K: u32 = 59996;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 27369;
    pub const G_SUM: u32 = 27370;
    pub const G_BARE_NUMBER: u32 = 27371;
    pub const G_INCOME: u32 = 27372;
    pub const G_FIXED_COST: u32 = 27373;
    pub const G_AFTER_THE_FIGURE: u32 = 27374;
    pub const G_NOT_A_COST_NAME: u32 = 27375;
    pub const G_MONTH: u32 = 27376;
    pub const G_WEEK: u32 = 27377;
    pub const G_YEAR: u32 = 27378;
    pub const G_NOT_A_BUDGET_LINE: u32 = 27379;
    pub const G_AN_ASK: u32 = 27380;
    pub const G_A_MEASURE: u32 = 27381;
    pub const G_A_CODE: u32 = 27382;
    pub const G_A_HAND_HELD: u32 = 27383;
    pub const G__THE_COST: u32 = 27384;
    pub const G_LOW_SHARE: u32 = 27385;
    pub const G_HIGH_SHARE: u32 = 27386;
    pub const G_LEFT: u32 = 27387;
    pub const G_A_YEAR_AND_A_MONTH: u32 = 27388;
    pub const G_FIRST_MOVE: u32 = 27389;
    pub const G_A_FIRST_ASK: u32 = 27390;
    pub const G_A_LEFT_ASK: u32 = 27391;
    pub const G_LEFT_AGAIN: u32 = 27392;
    pub const G_A_STEP_ASK_POINTS_BACK: u32 = 27393;
    pub const G_A_SHARE: u32 = 27394;
    pub const G__choice: u32 = 27395;
    pub const G__the_names: u32 = 27396;
    pub const G__sums: u32 = 27397;
    pub const G__period: u32 = 27398;
    pub const G__units_in: u32 = 27399;
    pub const G__pounds: u32 = 27400;
    pub const G__with_unit: u32 = 27401;
    pub const G__in_phrase: u32 = 27402;
    pub const G__near: u32 = 27403;
    pub const G__the_nearest: u32 = 27404;
    pub const G__the_incomes_in_the_line: u32 = 27405;
    pub const G_the_income_in_the_line: u32 = 27406;
    pub const G__the_cost_the_figure_is_for: u32 = 27407;
    pub const G__the_unit_beside: u32 = 27408;
    pub const G_the_costs_with_units_in_the_line: u32 = 27409;
    pub const G_the_outgoings_in_the_line: u32 = 27410;
    pub const G__there_is_memory: u32 = 27411;
    pub const G__the_income_before: u32 = 27412;
    pub const G__the_costs_before: u32 = 27413;
    pub const G__remember: u32 = 27414;
    pub const G__the_pot_in_the_line: u32 = 27415;
    pub const G__the_left_again: u32 = 27416;
    pub const G__the_ask_points_back: u32 = 27417;
    pub const G__the_month_was_just_set_out: u32 = 27418;
    pub const G__the_unit_in_the_chat: u32 = 27419;
    pub const G__the_chat_is_about_saving: u32 = 27420;
    pub const G_reply_for: u32 = 27421;
}


/// A shape for this line, never the one just used.
///
/// `hash()` of a string is salted per run, so the index comes from the letters; and the ending the
/// bot used on the turn before is skipped, because two arithmetic replies in a row that close with
/// the same sentence read as one sentence said twice ("the childcare is 400 a month on top").
pub fn _choice(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_shape = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_was = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_start = V::Undef;
    let mut v_step = V::Undef;
    let mut v_candidate = V::Undef;
    let mut v_opener = V::Undef;
    v_was = rt::k(K + 0 /*  */).clone();
    if rt::isa(&v_memory, &[B::dict]) {
        v_turns = { let o1 = rt::get(&v_memory, rt::k(K + 2 /* turns */))?; if rt::truthy(&o1) { o1 } else { rt::k(K + 1).clone() } };
        if (rt::truthy(&v_turns) && rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict])) {
            v_was = rt::str(&{ let o2 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 3 /* bot */))?; if rt::truthy(&o2) { o2 } else { rt::k(K + 0 /*  */).clone() } });
        }
    }
    v_start = rt::rem(&rt::b(B::sum, &[rt::b(B::map, &[V::Builtin(B::ord), rt::str(&{ let o3 = v_line.clone(); if rt::truthy(&o3) { o3 } else { rt::k(K + 0 /*  */).clone() } })], &[])?], &[])?, &V::int(rt::len(&v_shape)?))?;
    'l5: for x4 in rt::iter(&rt::b(B::range, &[V::int(rt::len(&v_shape)?)], &[])?)? {
        v_step = x4;
        v_candidate = rt::index(&v_shape, &rt::rem(&rt::add(&v_start, &v_step)?, &V::int(rt::len(&v_shape)?))?)?;
        v_opener = rt::strip(&rt::index(&rt::method(&v_candidate, "split", &[rt::k(K + 4 /* { */).clone()], &[])?, &V::Int(0))?)?;
        if (!rt::truthy(&v_opener) || !rt::contains(&v_was, &rt::slice(&v_opener, &V::None, &V::Int(28), &V::None)?)?) {
            return Ok(v_candidate.clone());
        }
    }
    return Ok(rt::index(&v_shape, &v_start)?);
}
static SIG__choice: rt::Sig = rt::Sig { name: "_choice", params: &["shape", "line", "memory"], positional: 3, vararg: false, kwarg: false };

/// The costs as one phrase: "rent", "rent and the childcare", "rent, the nursery and the loan".
pub fn _the_names(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_costs = a[0].clone();
    let mut v_names = V::Undef;
    let mut v_name = V::Undef;
    let mut v__value = V::Undef;
    v_names = V::list(vec![]);
    'l7: for x6 in rt::iter(&v_costs)? {
        let w8 = x6;
        let u8 = rt::unpack(&w8, 2)?;
        v_name = u8[0].clone();
        v__value = u8[1].clone();
        v_name = rt::method(&rt::g(n::G__THE_COST), "get", &[v_name.clone(), v_name.clone()], &[])?;
        if !rt::contains(&v_names, &v_name)? {
            let _ = rt::method(&v_names, "append", &[v_name.clone()], &[])?;
        }
    }
    if rt::eq(&V::int(rt::len(&v_names)?), &V::Int(1)) {
        return Ok(rt::index(&v_names, &V::Int(0))?);
    }
    if rt::eq(&V::int(rt::len(&v_names)?), &V::Int(2)) {
        return Ok(rt::rem(rt::k(K + 5 /* %s and the %s */), &V::tuple(vec![rt::index(&v_names, &V::Int(0))?, rt::index(&v_names, &V::Int(1))?]))?);
    }
    return Ok(rt::rem(rt::k(K + 5 /* %s and the %s */), &V::tuple(vec![rt::method(rt::k(K + 6 /* ,  */), "join", &[rt::slice(&v_names, &V::None, &V::Int(-1), &V::None)?], &[])?, rt::index(&v_names, &V::Int(-1))?]))?);
}
static SIG__the_names: rt::Sig = rt::Sig { name: "_the_names", params: &["costs"], positional: 1, vararg: false, kwarg: false };

/// (value, start, end) for every figure in the line that can be money.
///
/// Both passes run, not one after the other only if the first found nothing: "i earn 1800 a month
/// and my rent is 700 pounds" pairs "700 pounds" with its money word, and stopping there lost the
/// 1800 and the whole line with it.
pub fn _sums(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_taken = V::Undef;
    let mut v_match = V::Undef;
    let mut v_value = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_number = V::Undef;
    v_found = V::list(vec![]);
    v_taken = V::list(vec![]);
    'l10: for x9 in rt::iter(&rt::method(&rt::g(n::G_SUM), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x9;
        v_value = { let o11 = rt::method(&v_match, "group", &[rt::k(K + 8 /* marked */).clone()], &[])?; if rt::truthy(&o11) { o11 } else { rt::method(&v_match, "group", &[rt::k(K + 7 /* bare */).clone()], &[])? } };
        v_unit = rt::lower(&{ let o13 = rt::method(&v_match, "group", &[rt::k(K + 10 /* marked_unit */).clone()], &[])?; if rt::truthy(&o13) { o13 } else { { let o12 = rt::method(&v_match, "group", &[rt::k(K + 9 /* bare_unit */).clone()], &[])?; if rt::truthy(&o12) { o12 } else { rt::k(K + 0 /*  */).clone() } } } })?;
        let r14: Result<(), rt::Exc> = 't14: {
            v_number = rt::tr!('t14, rt::b(B::float, &[rt::tr!('t14, rt::method(&v_value, "replace", &[rt::k(K + 11 /* , */).clone(), rt::k(K + 0 /*  */).clone()], &[]))], &[]));
            Ok(())
        };
        if let Err(e14) = r14 {
            if e14.is(&[rt::Kind::TypeError, rt::Kind::ValueError]) {
                continue 'l10;
            } else
            {
            return Err(e14);
            }
        }
        if rt::contains(rt::k(K + 12), &v_unit)? {
            let mut y15 = v_number.clone();
            let z15 = V::Int(1000);
            y15 = rt::mul(&y15, &z15)?;
            v_number = y15;
        }
        if (rt::truthy(&rt::method(&rt::slice(&v_text, &rt::method(&v_match, "end", &[], &[])?, &rt::add(&rt::method(&v_match, "end", &[], &[])?, &V::Int(1))?, &V::None)?, "isalpha", &[], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_MEASURE), "match", &[rt::slice(&v_text, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?], &[])?)) {
            continue 'l10;
        }
        if rt::ge(&v_number, &V::Int(20))? {
            let _ = rt::method(&v_found, "append", &[V::tuple(vec![v_number.clone(), rt::method(&v_match, "start", &[], &[])?, rt::method(&v_match, "end", &[], &[])?])], &[])?;
            let _ = rt::method(&v_taken, "append", &[V::tuple(vec![rt::method(&v_match, "start", &[], &[])?, rt::method(&v_match, "end", &[], &[])?])], &[])?;
        }
    }
    'l17: for x16 in rt::iter(&rt::method(&rt::g(n::G_BARE_NUMBER), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x16;
        if { let mut r18 = false;
        'g18: for x19 in rt::iter(&v_taken)? {
        let u20 = rt::unpack(&x19, 2)?;
        let v_start = u20[0].clone();
        let v_end = u20[1].clone();
        if { let c21_0 = v_start.clone(); let c21_1 = rt::method(&v_match, "start", &[], &[])?; rt::le(&c21_0, &c21_1)? && { let c21_2 = v_end.clone(); rt::lt(&c21_1, &c21_2)? } } { r18 = true; break 'g18; }
        }
r18 } {
            continue 'l17;
        }
        if (rt::truthy(&rt::method(&rt::slice(&v_text, &rt::method(&v_match, "end", &[], &[])?, &rt::add(&rt::method(&v_match, "end", &[], &[])?, &V::Int(1))?, &V::None)?, "isalpha", &[], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_MEASURE), "match", &[rt::slice(&v_text, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?], &[])?)) {
            continue 'l17;
        }
        let r22: Result<(), rt::Exc> = 't22: {
            v_number = rt::tr!('t22, rt::b(B::float, &[rt::tr!('t22, rt::method(&rt::tr!('t22, rt::method(&v_match, "group", &[V::Int(0)], &[])), "replace", &[rt::k(K + 11 /* , */).clone(), rt::k(K + 0 /*  */).clone()], &[]))], &[]));
            Ok(())
        };
        if let Err(e22) = r22 {
            if e22.is(&[rt::Kind::ValueError]) {
                continue 'l17;
            } else
            {
            return Err(e22);
            }
        }
        if rt::ge(&v_number, &V::Int(20))? {
            let _ = rt::method(&v_found, "append", &[V::tuple(vec![v_number.clone(), rt::method(&v_match, "start", &[], &[])?, rt::method(&v_match, "end", &[], &[])?])], &[])?;
        }
    }
    let _ = rt::method(&v_found, "sort", &[], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["item"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    Ok(rt::index(&v_item, &V::Int(1))?)
}) })])?;
    return Ok(v_found.clone());
}
static SIG__sums: rt::Sig = rt::Sig { name: "_sums", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The unit a figure is said in: "a month" unless the line says a week or a year.
pub fn _period(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    if rt::truthy(&rt::method(&rt::g(n::G_WEEK), "search", &[v_text.clone()], &[])?) {
        return Ok(rt::k(K + 13 /* a week */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_YEAR), "search", &[v_text.clone()], &[])?) {
        return Ok(rt::k(K + 14 /* a year */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_MONTH), "search", &[v_text.clone()], &[])?) {
        return Ok(rt::k(K + 15 /* a month */).clone());
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__period: rt::Sig = rt::Sig { name: "_period", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The units a line names, as a set: {"a month"}, or {"a month", "a week"} when it mixes two.
pub fn _units_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_unit = V::Undef;
    v_found = rt::b(B::set, &[], &[])?;
    'l24: for x23 in rt::iter(&V::tuple(vec![V::tuple(vec![rt::g(n::G_MONTH), rt::k(K + 15 /* a month */).clone()]), V::tuple(vec![rt::g(n::G_WEEK), rt::k(K + 13 /* a week */).clone()]), V::tuple(vec![rt::g(n::G_YEAR), rt::k(K + 14 /* a year */).clone()])]))? {
        let w25 = x23;
        let u25 = rt::unpack(&w25, 2)?;
        v_pattern = u25[0].clone();
        v_unit = u25[1].clone();
        if rt::truthy(&rt::method(&v_pattern, "search", &[v_text.clone()], &[])?) {
            let _ = rt::method(&v_found, "add", &[v_unit.clone()], &[])?;
        }
    }
    return Ok(v_found.clone());
}
static SIG__units_in: rt::Sig = rt::Sig { name: "_units_in", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// £1,100 / £180.50 - the mark on, and the figure the way people write it.
pub fn _pounds(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    if rt::lt(&rt::b(B::abs, &[rt::sub(&v_value, &rt::b(B::round, &[v_value.clone()], &[])?)?], &[])?, &V::Float(0.005))? {
        return Ok(rt::rem(rt::k(K + 16 /* £%s */), &rt::b(B::format, &[rt::b(B::int, &[rt::b(B::round, &[v_value.clone()], &[])?], &[])?, rt::k(K + 11 /* , */).clone()], &[])?)?);
    }
    return Ok(rt::rem(rt::k(K + 16 /* £%s */), &rt::b(B::format, &[rt::b(B::round, &[v_value.clone(), V::Int(2)], &[])?, rt::k(K + 17 /* ,.2f */).clone()], &[])?)?);
}
static SIG__pounds: rt::Sig = rt::Sig { name: "_pounds", params: &["value"], positional: 1, vararg: false, kwarg: false };

/// "£1,100 a month", or "£1,100" when the line never said which month it is.
pub fn _with_unit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_unit = a[1].clone();
    let mut v_figure = V::Undef;
    v_figure = self::_pounds(&[v_value.clone()])?;
    return Ok(if rt::truthy(&v_unit) { rt::rem(rt::k(K + 18 /* %s %s */), &V::tuple(vec![v_figure.clone(), v_unit.clone()]))? } else { v_figure.clone() });
}
static SIG__with_unit: rt::Sig = rt::Sig { name: "_with_unit", params: &["value", "unit"], positional: 2, vararg: false, kwarg: false };

/// Whether `pattern` runs around the figure, over it: "put 200 aside" has the 200 inside it.
pub fn _in_phrase(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_start = a[1].clone();
    let mut v_end = a[2].clone();
    let mut v_pattern = a[3].clone();
    let mut v_span = a[4].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&v_pattern, "search", &[rt::slice(&v_text, &rt::b(B::max, &[V::Int(0), rt::sub(&v_start, &v_span)?], &[])?, &rt::add(&v_end, &v_span)?, &V::None)?], &[])?)));
}
static SIG__in_phrase: rt::Sig = rt::Sig { name: "_in_phrase", params: &["text", "start", "end", "pattern", "span"], positional: 5, vararg: false, kwarg: false };

/// Whether `pattern` sits within those characters of the figure, either side of it.
pub fn _near(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_start = a[1].clone();
    let mut v_end = a[2].clone();
    let mut v_pattern = a[3].clone();
    let mut v_before = a[4].clone();
    let mut v_after = a[5].clone();
    return Ok(V::Bool((rt::truthy(&rt::method(&v_pattern, "search", &[rt::slice(&v_text, &rt::b(B::max, &[V::Int(0), rt::sub(&v_start, &v_before)?], &[])?, &v_start, &V::None)?], &[])?) || rt::truthy(&rt::method(&v_pattern, "search", &[rt::slice(&v_text, &v_end, &rt::add(&v_end, &v_after)?, &V::None)?], &[])?))));
}
static SIG__near: rt::Sig = rt::Sig { name: "_near", params: &["text", "start", "end", "pattern", "before", "after"], positional: 6, vararg: false, kwarg: false };

/// The sum a word is talking about: the first one after it, else the last one before it.
///
/// "i take home 1800 and rent is 700" has two figures, and the one the income words are about is
/// the one they are next to - 1800. A window on both sides and no order to it took the rent, and
/// then the sum came out as the same figure twice: £1,300 left after the rent, out of £850.
pub fn _the_nearest(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_cue = a[1].clone();
    let mut v_sums = a[2].clone();
    let mut v_after = a[3].clone();
    let mut v_before = a[4].clone();
    let mut v_best = V::Undef;
    let mut v_value = V::Undef;
    let mut v_start = V::Undef;
    let mut v_end = V::Undef;
    let mut v_gap = V::Undef;
    let mut v_distance = V::Undef;
    v_best = V::None;
    'l27: for x26 in rt::iter(&v_sums)? {
        let w28 = x26;
        let u28 = rt::unpack(&w28, 3)?;
        v_value = u28[0].clone();
        v_start = u28[1].clone();
        v_end = u28[2].clone();
        v_gap = rt::sub(&v_start, &rt::method(&v_cue, "end", &[], &[])?)?;
        if { let c29_0 = V::Int(0); let c29_1 = v_gap.clone(); rt::le(&c29_0, &c29_1)? && { let c29_2 = v_after.clone(); rt::le(&c29_1, &c29_2)? } } {
            v_distance = v_gap.clone();
        } else {
            v_gap = rt::sub(&rt::method(&v_cue, "start", &[], &[])?, &v_end)?;
            if !{ let c30_0 = V::Int(0); let c30_1 = v_gap.clone(); rt::le(&c30_0, &c30_1)? && { let c30_2 = v_before.clone(); rt::le(&c30_1, &c30_2)? } } {
                continue 'l27;
            }
            v_distance = v_gap.clone();
        }
        if (rt::is_none(&v_best) || rt::lt(&v_distance, &rt::index(&v_best, &V::Int(0))?)?) {
            v_best = V::tuple(vec![v_distance.clone(), v_value.clone(), v_start.clone(), v_end.clone()]);
        }
    }
    return Ok(v_best.clone());
}
static SIG__the_nearest: rt::Sig = rt::Sig { name: "_the_nearest", params: &["line", "cue", "sums", "after", "before"], positional: 5, vararg: false, kwarg: false };

/// [(value, start, end)] for every figure the line calls money coming in.
pub fn _the_incomes_in_the_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_sums = a[1].clone();
    let mut v_found = V::Undef;
    let mut v_seen = V::Undef;
    let mut v_cue = V::Undef;
    let mut v_nearest = V::Undef;
    let mut v__distance = V::Undef;
    let mut v_value = V::Undef;
    let mut v_start = V::Undef;
    let mut v_end = V::Undef;
    if (!rt::truthy(&v_line) || !rt::truthy(&rt::method(&rt::g(n::G_INCOME), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_CODE), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::list(vec![]));
    }
    if rt::is_none(&v_sums) {
        v_sums = self::_sums(&[v_line.clone()])?;
    }
    v_found = V::list(vec![]);
    v_seen = V::list(vec![]);
    'l32: for x31 in rt::iter(&rt::method(&rt::g(n::G_INCOME), "finditer", &[v_line.clone()], &[])?)? {
        v_cue = x31;
        v_nearest = self::_the_nearest(&[v_line.clone(), v_cue.clone(), v_sums.clone(), V::Int(20), V::Int(8)])?;
        if !rt::truthy(&v_nearest) {
            continue 'l32;
        }
        let w33 = v_nearest.clone();
        let u33 = rt::unpack(&w33, 4)?;
        v__distance = u33[0].clone();
        v_value = u33[1].clone();
        v_start = u33[2].clone();
        v_end = u33[3].clone();
        if rt::contains(&v_seen, &v_start)? {
            continue 'l32;
        }
        let _ = rt::method(&v_seen, "append", &[v_start.clone()], &[])?;
        let _ = rt::method(&v_found, "append", &[V::tuple(vec![v_value.clone(), v_start.clone(), v_end.clone()])], &[])?;
    }
    return Ok(v_found.clone());
}
static SIG__the_incomes_in_the_line: rt::Sig = rt::Sig { name: "_the_incomes_in_the_line", params: &["line", "sums"], positional: 2, vararg: false, kwarg: false };

/// (value, period) for "im on 1800 a month" and "i take home 1800", or None.
///
/// Every wage the line names is money coming in. "i make 1200 and my partner makes 800 and the
/// rent is 900" is a household of £2,000; reading only the first wage left £800 of it off the
/// month and said "£300 left after the rent".
pub fn the_income_in_the_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_incomes = V::Undef;
    v_line = rt::str(&{ let o34 = v_text.clone(); if rt::truthy(&o34) { o34 } else { rt::k(K + 0 /*  */).clone() } });
    if !rt::truthy(&v_line) {
        return Ok(V::None);
    }
    v_incomes = self::_the_incomes_in_the_line(&[v_line.clone(), V::None])?;
    if !rt::truthy(&v_incomes) {
        return Ok(V::None);
    }
    return Ok(V::tuple(vec![rt::b(B::sum, &[rt::generator({ let mut l35: Vec<V> = Vec::new();
    for x36 in rt::iter(&v_incomes)? {
    let u37 = rt::unpack(&x36, 3)?;
    let v_value = u37[0].clone();
    let v__start = u37[1].clone();
    let v__end = u37[2].clone();
    l35.push(v_value.clone());
    }
l35 })], &[])?, self::_period(&[v_line.clone()])?]));
}
static SIG_the_income_in_the_line: rt::Sig = rt::Sig { name: "the_income_in_the_line", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The cost a figure belongs to, or "" when nothing beside it says money is going out.
///
/// Either order: "rent is 700" and "the childcare is 400" name the cost before the figure, while
/// "400 goes on childcare" and "600 on food" name it after. The nearest cost word wins, so a line
/// with two of them - "rent is 700 and food is 300" - puts each figure with its own word.
pub fn _the_cost_the_figure_is_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_start = a[1].clone();
    let mut v_end = a[2].clone();
    let mut v_before = V::Undef;
    let mut v_after = V::Undef;
    let mut v_best = V::Undef;
    let mut v_match = V::Undef;
    let mut v_distance = V::Undef;
    let mut v_on_shape = V::Undef;
    v_before = rt::slice(&v_line, &rt::b(B::max, &[V::Int(0), rt::sub(&v_start, &V::Int(26))?], &[])?, &v_start, &V::None)?;
    v_after = rt::slice(&v_line, &v_end, &rt::add(&v_end, &V::Int(26))?, &V::None)?;
    v_best = V::None;
    'l39: for x38 in rt::iter(&rt::method(&rt::g(n::G_FIXED_COST), "finditer", &[v_before.clone()], &[])?)? {
        v_match = x38;
        v_distance = rt::sub(&V::int(rt::len(&v_before)?), &rt::method(&v_match, "end", &[], &[])?)?;
        if (rt::is_none(&v_best) || rt::lt(&v_distance, &rt::index(&v_best, &V::Int(0))?)?) {
            v_best = V::tuple(vec![v_distance.clone(), rt::lower(&rt::method(&v_match, "group", &[V::Int(0)], &[])?)?]);
        }
    }
    'l41: for x40 in rt::iter(&rt::method(&rt::g(n::G_FIXED_COST), "finditer", &[v_after.clone()], &[])?)? {
        v_match = x40;
        v_distance = rt::method(&v_match, "start", &[], &[])?;
        if (rt::is_none(&v_best) || rt::lt(&v_distance, &rt::index(&v_best, &V::Int(0))?)?) {
            v_best = V::tuple(vec![v_distance.clone(), rt::lower(&rt::method(&v_match, "group", &[V::Int(0)], &[])?)?]);
        }
    }
    if rt::truthy(&v_best) {
        return Ok(rt::index(&v_best, &V::Int(1))?);
    }
    v_on_shape = rt::method(&rt::g(n::G_AFTER_THE_FIGURE), "match", &[v_after.clone()], &[])?;
    if (rt::truthy(&v_on_shape) && !rt::truthy(&rt::method(&rt::g(n::G_NOT_A_COST_NAME), "match", &[rt::method(&v_on_shape, "group", &[rt::k(K + 19 /* noun */).clone()], &[])?], &[])?)) {
        return Ok(rt::lower(&rt::method(&v_on_shape, "group", &[rt::k(K + 19 /* noun */).clone()], &[])?)?);
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__the_cost_the_figure_is_for: rt::Sig = rt::Sig { name: "_the_cost_the_figure_is_for", params: &["line", "start", "end"], positional: 3, vararg: false, kwarg: false };

/// The period said right after a figure: "900 a month" is a month, "900" says nothing.
pub fn _the_unit_beside(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_end = a[1].clone();
    let mut v_tail = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_match = V::Undef;
    v_tail = rt::slice(&v_line, &v_end, &rt::add(&v_end, &V::Int(16))?, &V::None)?;
    'l43: for x42 in rt::iter(&V::tuple(vec![V::tuple(vec![rt::g(n::G_MONTH), rt::k(K + 15 /* a month */).clone()]), V::tuple(vec![rt::g(n::G_WEEK), rt::k(K + 13 /* a week */).clone()]), V::tuple(vec![rt::g(n::G_YEAR), rt::k(K + 14 /* a year */).clone()])]))? {
        let w44 = x42;
        let u44 = rt::unpack(&w44, 2)?;
        v_pattern = u44[0].clone();
        v_unit = u44[1].clone();
        v_match = rt::method(&v_pattern, "search", &[v_tail.clone()], &[])?;
        if (rt::truthy(&v_match) && !rt::truthy(&rt::method(&rt::slice(&v_tail, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?, "strip", &[rt::k(K + 20 /*  ,- */).clone()], &[])?)) {
            return Ok(v_unit.clone());
        }
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__the_unit_beside: rt::Sig = rt::Sig { name: "_the_unit_beside", params: &["line", "end"], positional: 2, vararg: false, kwarg: false };

/// [(name, value, unit)] for the costs the line names, each with the period it was said in.
///
/// "and rent is 900" is one. "rent is due on the 2nd" names none, and "rent is 750 and i put 200
/// aside" is one cost and one pot, so the pot is not read as a cost.
///
/// Every figure that is not the income comes off, not just the last one: "i earn 2000 and rent is
/// 700 and food is 300" left £1,300 when only the rent was counted, and the food was gone from the
/// sentence, which is the one thing a money answer cannot do. A figure nothing in the line
/// explains - neither the income nor a cost - takes the whole reading with it: half a sum is worse
/// than none.
pub fn the_costs_with_units_in_the_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_sums = V::Undef;
    let mut v_incomes = V::Undef;
    let mut v_found = V::Undef;
    let mut v_value = V::Undef;
    let mut v_start = V::Undef;
    let mut v_end = V::Undef;
    let mut v_name = V::Undef;
    v_line = rt::str(&{ let o45 = v_text.clone(); if rt::truthy(&o45) { o45 } else { rt::k(K + 0 /*  */).clone() } });
    if !rt::truthy(&v_line) {
        return Ok(V::list(vec![]));
    }
    v_sums = self::_sums(&[v_line.clone()])?;
    v_incomes = V::set({ let mut t46 = rt::Set::default();
    for x47 in rt::iter(&self::_the_incomes_in_the_line(&[v_line.clone(), v_sums.clone()])?)? {
    let u48 = rt::unpack(&x47, 3)?;
    let v__value = u48[0].clone();
    let v_start = u48[1].clone();
    let v__end = u48[2].clone();
    let y46 = v_start.clone();
    rt::set_put(&mut t46, y46)?;
    }
t46 });
    v_found = V::list(vec![]);
    'l50: for x49 in rt::iter(&v_sums)? {
        let w51 = x49;
        let u51 = rt::unpack(&w51, 3)?;
        v_value = u51[0].clone();
        v_start = u51[1].clone();
        v_end = u51[2].clone();
        if rt::contains(&v_incomes, &v_start)? {
            continue 'l50;
        }
        if rt::truthy(&self::_in_phrase(&[v_line.clone(), v_start.clone(), v_end.clone(), rt::g(n::G_A_HAND_HELD), V::Int(18)])?) {
            continue 'l50;
        }
        v_name = self::_the_cost_the_figure_is_for(&[v_line.clone(), v_start.clone(), v_end.clone()])?;
        if !rt::truthy(&v_name) {
            return Ok(V::list(vec![]));
        }
        let _ = rt::method(&v_found, "append", &[V::tuple(vec![v_name.clone(), v_value.clone(), self::_the_unit_beside(&[v_line.clone(), v_end.clone()])?])], &[])?;
    }
    return Ok(v_found.clone());
}
static SIG_the_costs_with_units_in_the_line: rt::Sig = rt::Sig { name: "the_costs_with_units_in_the_line", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// [(name, value)] for the costs the line names with a figure beside them, all of them.
pub fn the_outgoings_in_the_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::list({ let mut l52: Vec<V> = Vec::new();
    for x53 in rt::iter(&self::the_costs_with_units_in_the_line(&[v_text.clone()])?)? {
    let u54 = rt::unpack(&x53, 3)?;
    let v_name = u54[0].clone();
    let v_value = u54[1].clone();
    let v__unit = u54[2].clone();
    l52.push(V::tuple(vec![v_name.clone(), v_value.clone()]));
    }
l52 }));
}
static SIG_the_outgoings_in_the_line: rt::Sig = rt::Sig { name: "the_outgoings_in_the_line", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether the chat has said anything before this line.
///
/// The runtime writes memory["turns"] after the turn, so during a first line there is nothing
/// behind it: a reply built on the chat needs the chat, and on the first line only the line itself
/// can answer.
pub fn _there_is_memory(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turn = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    'l57: for x55 in rt::iter(&{ let o56 = rt::get(&v_memory, rt::k(K + 2 /* turns */))?; if rt::truthy(&o56) { o56 } else { V::list(vec![]) } })? {
        v_turn = x55;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l57;
        }
        if (rt::truthy(&rt::strip(&rt::str(&{ let o58 = rt::get(&v_turn, rt::k(K + 21 /* user */))?; if rt::truthy(&o58) { o58 } else { rt::k(K + 0 /*  */).clone() } }))?) || rt::truthy(&rt::strip(&rt::str(&{ let o59 = rt::get(&v_turn, rt::k(K + 3 /* bot */))?; if rt::truthy(&o59) { o59 } else { rt::k(K + 0 /*  */).clone() } }))?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__there_is_memory: rt::Sig = rt::Sig { name: "_there_is_memory", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// (value, period) from the two lines before, when this one says only what goes out.
///
/// "i earn about 1800 a month" / "and rent is 900": the second line is the first with the income
/// off the screen, and it was answered "Got it - rent is 900." Only the two lines before, so an
/// income said ten turns ago in another subject is not brought back as this month's.
pub fn _the_income_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_seen = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    let mut v_income = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    v_seen = V::Int(0);
    'l62: for x60 in rt::iter(&rt::b(B::reversed, &[rt::b(B::list, &[{ let o61 = rt::get(&v_memory, rt::k(K + 2 /* turns */))?; if rt::truthy(&o61) { o61 } else { V::list(vec![]) } }], &[])?], &[])?)? {
        v_turn = x60;
        v_line = if rt::isa(&v_turn, &[B::dict]) { rt::get(&v_turn, rt::k(K + 21 /* user */))? } else { V::None };
        if (!rt::isa(&v_line, &[B::str]) || !rt::truthy(&rt::strip(&v_line)?)) {
            continue 'l62;
        }
        let z63 = V::Int(1);
        rt::iadd(&mut v_seen, &z63)?;
        if rt::gt(&v_seen, &V::Int(2))? {
            return Ok(V::None);
        }
        v_income = self::the_income_in_the_line(&[v_line.clone()])?;
        if rt::truthy(&v_income) {
            return Ok(v_income.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_income_before: rt::Sig = rt::Sig { name: "_the_income_before", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// [(name, value)] for the costs the two lines before named with a figure.
///
/// "we bring in 2400 a month and the mortgage is 900" / "the nursery is 600 on top": the second
/// line is not a fresh month with only a nursery in it. Read on its own the sum came out as £1,800
/// left, which is £600 more than the person has - the first line's mortgage had gone off the
/// screen. What is already off the month stays off it, and the names of both are said.
pub fn _the_costs_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_seen = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::list(vec![]));
    }
    v_found = V::list(vec![]);
    v_seen = V::Int(0);
    'l66: for x64 in rt::iter(&rt::b(B::reversed, &[rt::b(B::list, &[{ let o65 = rt::get(&v_memory, rt::k(K + 2 /* turns */))?; if rt::truthy(&o65) { o65 } else { V::list(vec![]) } }], &[])?], &[])?)? {
        v_turn = x64;
        v_line = if rt::isa(&v_turn, &[B::dict]) { rt::get(&v_turn, rt::k(K + 21 /* user */))? } else { V::None };
        if (!rt::isa(&v_line, &[B::str]) || !rt::truthy(&rt::strip(&v_line)?)) {
            continue 'l66;
        }
        let z67 = V::Int(1);
        rt::iadd(&mut v_seen, &z67)?;
        if rt::gt(&v_seen, &V::Int(2))? {
            break 'l66;
        }
        v_found = rt::add(&self::the_outgoings_in_the_line(&[v_line.clone()])?, &v_found)?;
    }
    return Ok(v_found.clone());
}
static SIG__the_costs_before: rt::Sig = rt::Sig { name: "_the_costs_before", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Leave a note that this turn was the month set out, for the line that asks what comes next.
pub fn _remember(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_left = a[1].clone();
    let mut v_unit = a[2].clone();
    if rt::isa(&v_memory, &[B::dict]) {
        let w69 = { let mut d68 = rt::Dict::default();
rt::dict_put(&mut d68, rt::k(K + 22 /* left */).clone(), v_left.clone())?;
rt::dict_put(&mut d68, rt::k(K + 23 /* unit */).clone(), v_unit.clone())?;
V::dict(d68) };
        rt::set_index(&v_memory, rt::k(K + 24 /* the_month_set_out */), w69)?;
    }
    Ok(V::None)
}
static SIG__remember: rt::Sig = rt::Sig { name: "_remember", params: &["memory", "left", "unit"], positional: 3, vararg: false, kwarg: false };

/// The figure the line puts by, or 0: "rent is 750 and i put 200 aside".
pub fn _the_pot_in_the_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_value = V::Undef;
    let mut v_start = V::Undef;
    let mut v_end = V::Undef;
    v_line = rt::str(&{ let o70 = v_text.clone(); if rt::truthy(&o70) { o70 } else { rt::k(K + 0 /*  */).clone() } });
    'l72: for x71 in rt::iter(&self::_sums(&[v_line.clone()])?)? {
        let w73 = x71;
        let u73 = rt::unpack(&w73, 3)?;
        v_value = u73[0].clone();
        v_start = u73[1].clone();
        v_end = u73[2].clone();
        if rt::truthy(&self::_in_phrase(&[v_line.clone(), v_start.clone(), v_end.clone(), rt::g(n::G_A_HAND_HELD), V::Int(18)])?) {
            return Ok(v_value.clone());
        }
    }
    return Ok(V::Int(0));
}
static SIG__the_pot_in_the_line: rt::Sig = rt::Sig { name: "_the_pot_in_the_line", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The figure the month left, said again to the line that asks what is left of it.
pub fn _the_left_again(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_month = V::Undef;
    let mut v_left = V::Undef;
    let mut v_unit = V::Undef;
    v_month = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 24 /* the_month_set_out */))? } else { V::None };
    if !rt::isa(&v_month, &[B::dict]) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_left = rt::get(&v_month, rt::k(K + 22 /* left */))?;
    v_unit = { let o74 = rt::get(&v_month, rt::k(K + 23 /* unit */))?; if rt::truthy(&o74) { o74 } else { rt::k(K + 15 /* a month */).clone() } };
    if (!rt::truthy(&v_left) || rt::le(&v_left, &V::Int(0))?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(rt::method(&self::_choice(&[rt::g(n::G_LEFT_AGAIN), v_line.clone(), v_memory.clone()])?, "format", &[], &[("left", rt::method(rt::k(K + 25 /* £{:,} */), "format", &[rt::b(B::int, &[rt::b(B::round, &[rt::b(B::float, &[v_left.clone()], &[])?], &[])?], &[])?], &[])?), ("unit", v_unit.clone())])?);
}
static SIG__the_left_again: rt::Sig = rt::Sig { name: "_the_left_again", params: &["line", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether "where do i start" is about the month or about something else entirely.
pub fn _the_ask_points_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    if rt::truthy(&rt::method(&rt::g(n::G_A_STEP_ASK_POINTS_BACK), "search", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::le(&V::int(rt::len(&rt::b(B::re_findall, &[rt::k(K + 26 /* [A-Za-z']+ */).clone(), v_line.clone()], &[])?)?), &V::Int(4))?));
}
static SIG__the_ask_points_back: rt::Sig = rt::Sig { name: "_the_ask_points_back", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// Whether the turn before this one was the sum, so "what should i do first" has a subject.
pub fn _the_month_was_just_set_out(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_said = V::Undef;
    if (!rt::isa(&v_memory, &[B::dict]) || !rt::truthy(&rt::get(&v_memory, rt::k(K + 24 /* the_month_set_out */))?)) {
        return Ok(V::Bool(false));
    }
    v_turns = { let o75 = rt::get(&v_memory, rt::k(K + 2 /* turns */))?; if rt::truthy(&o75) { o75 } else { rt::k(K + 1).clone() } };
    if (!rt::truthy(&v_turns) || !rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict])) {
        return Ok(V::Bool(false));
    }
    v_said = rt::str(&{ let o76 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 3 /* bot */))?; if rt::truthy(&o76) { o76 } else { rt::k(K + 0 /*  */).clone() } });
    return Ok(V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 27 /* \\bleaves \\u00a3|\\bleft after the\\b */).clone(), v_said.clone()], &[])?)));
}
static SIG__the_month_was_just_set_out: rt::Sig = rt::Sig { name: "_the_month_was_just_set_out", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The unit the chat is speaking in: "how much should i save a month" sets the month.
pub fn _the_unit_in_the_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    let mut v_unit = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    'l79: for x77 in rt::iter(&rt::b(B::reversed, &[rt::slice(&rt::b(B::list, &[{ let o78 = rt::get(&v_memory, rt::k(K + 2 /* turns */))?; if rt::truthy(&o78) { o78 } else { V::list(vec![]) } }], &[])?, &V::Int(-2), &V::None, &V::None)?], &[])?)? {
        v_turn = x77;
        v_line = if rt::isa(&v_turn, &[B::dict]) { rt::get(&v_turn, rt::k(K + 21 /* user */))? } else { rt::k(K + 0 /*  */).clone() };
        if rt::isa(&v_line, &[B::str]) {
            v_unit = self::_period(&[v_line.clone()])?;
            if rt::truthy(&v_unit) {
                return Ok(v_unit.clone());
            }
        }
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__the_unit_in_the_chat: rt::Sig = rt::Sig { name: "_the_unit_in_the_chat", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Whether the last two turns were about putting money by.
pub fn _the_chat_is_about_saving(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_turn = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_said = V::list(vec![]);
    'l82: for x80 in rt::iter(&rt::slice(&rt::b(B::list, &[{ let o81 = rt::get(&v_memory, rt::k(K + 2 /* turns */))?; if rt::truthy(&o81) { o81 } else { V::list(vec![]) } }], &[])?, &V::Int(-2), &V::None, &V::None)?)? {
        v_turn = x80;
        if rt::isa(&v_turn, &[B::dict]) {
            let _ = rt::method(&v_said, "append", &[rt::str(&{ let o83 = rt::get(&v_turn, rt::k(K + 21 /* user */))?; if rt::truthy(&o83) { o83 } else { rt::k(K + 0 /*  */).clone() } })], &[])?;
            let _ = rt::method(&v_said, "append", &[rt::str(&{ let o84 = rt::get(&v_turn, rt::k(K + 3 /* bot */))?; if rt::truthy(&o84) { o84 } else { rt::k(K + 0 /*  */).clone() } })], &[])?;
        }
    }
    return Ok(V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 28).clone(), rt::method(rt::k(K + 29 /*   */), "join", &[v_said.clone()], &[])?, V::Int(2)], &[])?)));
}
static SIG__the_chat_is_about_saving: rt::Sig = rt::Sig { name: "_the_chat_is_about_saving", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The reply a line about the month gets, or "" when it is not one.
///
/// A reply only where the arithmetic is the answer: what is left, or the share of a take-home in a
/// chat that is already about saving. Everything else - arrears, an ask, a rent that is going up, a
/// tax code - keeps the reply it already had.
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_income = V::Undef;
    let mut v_with_units = V::Undef;
    let mut v_costs = V::Undef;
    let mut v_own_month = V::Undef;
    let mut v_earlier = V::Undef;
    let mut v_value = V::Undef;
    let mut v_before = V::Undef;
    let mut v_cost = V::Undef;
    let mut v_named = V::Undef;
    let mut v_cost_unit = V::Undef;
    let mut v_a_month = V::Undef;
    let mut v_left = V::Undef;
    let mut v_spent_all = V::Undef;
    let mut v_pot = V::Undef;
    let mut v_reply = V::Undef;
    v_line = rt::strip(&rt::str(&{ let o85 = v_text.clone(); if rt::truthy(&o85) { o85 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if (!rt::truthy(&v_line) || rt::gt(&V::int(rt::len(&v_line)?), &V::Int(220))?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_LEFT_ASK), "search", &[v_line.clone()], &[])?) && rt::truthy(&self::_the_month_was_just_set_out(&[v_memory.clone()])?)) {
        return Ok(self::_the_left_again(&[v_line.clone(), v_memory.clone()])?);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_FIRST_ASK), "search", &[v_line.clone()], &[])?) && rt::truthy(&self::_the_month_was_just_set_out(&[v_memory.clone()])?) && rt::truthy(&self::_the_ask_points_back(&[v_line.clone()])?)) {
        return Ok(self::_choice(&[rt::g(n::G_FIRST_MOVE), v_line.clone(), v_memory.clone()])?);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_NOT_A_BUDGET_LINE), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_AN_ASK), "search", &[v_line.clone()], &[])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::gt(&V::int(rt::len(&self::_units_in(&[v_line.clone()])?)?), &V::Int(1))? {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_unit = self::_period(&[v_line.clone()])?;
    v_income = self::the_income_in_the_line(&[v_line.clone()])?;
    v_with_units = self::the_costs_with_units_in_the_line(&[v_line.clone()])?;
    v_costs = V::list({ let mut l86: Vec<V> = Vec::new();
    for x87 in rt::iter(&v_with_units)? {
    let u88 = rt::unpack(&x87, 3)?;
    let v_name = u88[0].clone();
    let v_value = u88[1].clone();
    let v__said = u88[2].clone();
    l86.push(V::tuple(vec![v_name.clone(), v_value.clone()]));
    }
l86 });
    if (!rt::truthy(&self::_there_is_memory(&[v_memory.clone()])?) && !(rt::truthy(&v_income) && rt::truthy(&v_costs))) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if (rt::truthy(&v_income) && !rt::truthy(&v_unit)) {
        v_income = V::tuple(vec![rt::index(&v_income, &V::Int(0))?, self::_the_unit_in_the_chat(&[v_memory.clone()])?]);
    }
    v_own_month = V::Bool(rt::truthy(&v_income));
    if !rt::truthy(&v_income) {
        v_earlier = self::_the_income_before(&[v_memory.clone()])?;
        if (!rt::truthy(&v_earlier) || !rt::truthy(&v_costs)) {
            return Ok(rt::k(K + 0 /*  */).clone());
        }
        v_income = V::tuple(vec![rt::index(&v_earlier, &V::Int(0))?, { let o90 = rt::index(&v_earlier, &V::Int(1))?; if rt::truthy(&o90) { o90 } else { { let o89 = v_unit.clone(); if rt::truthy(&o89) { o89 } else { self::_the_unit_in_the_chat(&[v_memory.clone()])? } } } }]);
    }
    let w91 = v_income.clone();
    let u91 = rt::unpack(&w91, 2)?;
    v_value = u91[0].clone();
    v_unit = u91[1].clone();
    if rt::truthy(&v_costs) {
        v_before = V::list(vec![]);
        if !rt::truthy(&v_own_month) {
            v_before = V::list({ let mut l92: Vec<V> = Vec::new();
            for x93 in rt::iter(&self::_the_costs_before(&[v_memory.clone()])?)? {
            let v_cost = x93;
            if !!rt::contains(&V::list({ let mut l94: Vec<V> = Vec::new();
            for x95 in rt::iter(&v_costs)? {
            let u96 = rt::unpack(&x95, 2)?;
            let v_name = u96[0].clone();
            let v__value = u96[1].clone();
            l94.push(v_name.clone());
            }
l94 }), &rt::index(&v_cost, &V::Int(0))?)? { continue; }
            l92.push(v_cost.clone());
            }
l92 });
        }
        v_costs = rt::add(&v_before, &v_costs)?;
        v_cost = rt::index(&rt::index(&v_costs, &V::Int(-1))?, &V::Int(1))?;
        v_named = self::_the_names(&[v_costs.clone()])?;
        v_cost_unit = if rt::truthy(&v_with_units) { rt::index(&rt::index(&v_with_units, &V::Int(-1))?, &V::Int(2))? } else { rt::k(K + 0 /*  */).clone() };
        if (rt::eq(&V::int(rt::len(&v_costs)?), &V::Int(1)) && rt::truthy(&v_cost_unit) && !rt::eq(&v_cost_unit, &v_unit)) {
            return Ok(rt::k(K + 0 /*  */).clone());
        }
        if (rt::eq_str(&v_unit, "a year") && !rt::eq_str(&v_cost_unit, "a year")) {
            v_a_month = rt::b(B::round, &[rt::div(&v_value, &V::Float(12.0))?], &[])?;
            v_left = rt::sub(&v_a_month, &rt::b(B::sum, &[rt::generator({ let mut l97: Vec<V> = Vec::new();
            for x98 in rt::iter(&v_costs)? {
            let u99 = rt::unpack(&x98, 2)?;
            let v__name = u99[0].clone();
            let v_cost = u99[1].clone();
            l97.push(v_cost.clone());
            }
l97 })], &[])?)?;
            if (rt::le(&v_left, &V::Int(0))? || rt::lt(&v_left, &rt::mul(&v_a_month, &V::Float(0.05))?)?) {
                return Ok(rt::k(K + 0 /*  */).clone());
            }
            let _ = self::_remember(&[v_memory.clone(), v_left.clone(), rt::k(K + 15 /* a month */).clone()])?;
            return Ok(rt::method(&self::_choice(&[rt::g(n::G_A_YEAR_AND_A_MONTH), v_line.clone(), v_memory.clone()])?, "format", &[], &[("in_amount", self::_pounds(&[v_value.clone()])?), ("a_month", self::_pounds(&[v_a_month.clone()])?), ("named", v_named.clone()), ("left", self::_with_unit(&[v_left.clone(), rt::k(K + 15 /* a month */).clone()])?)])?);
        }
        v_left = rt::sub(&v_value, &rt::b(B::sum, &[rt::generator({ let mut l100: Vec<V> = Vec::new();
        for x101 in rt::iter(&v_costs)? {
        let u102 = rt::unpack(&x101, 2)?;
        let v__name = u102[0].clone();
        let v_cost = u102[1].clone();
        l100.push(v_cost.clone());
        }
l100 })], &[])?)?;
        if (rt::le(&v_left, &V::Int(0))? || rt::lt(&v_left, &rt::mul(&v_value, &V::Float(0.05))?)?) {
            return Ok(rt::k(K + 0 /*  */).clone());
        }
        v_spent_all = rt::b(B::sum, &[rt::generator({ let mut l103: Vec<V> = Vec::new();
        for x104 in rt::iter(&v_costs)? {
        let u105 = rt::unpack(&x104, 2)?;
        let v__name = u105[0].clone();
        let v_amount = u105[1].clone();
        l103.push(v_amount.clone());
        }
l103 })], &[])?;
        v_pot = self::_the_pot_in_the_line(&[v_line.clone()])?;
        v_reply = rt::method(&self::_choice(&[rt::g(n::G_LEFT), v_line.clone(), v_memory.clone()])?, "format", &[], &[("left", self::_with_unit(&[v_left.clone(), v_unit.clone()])?), ("named", v_named.clone()), ("in_amount", self::_pounds(&[v_value.clone()])?), ("out_amount", self::_pounds(&[v_spent_all.clone()])?)])?;
        if rt::truthy(&v_pot) {
            let z106 = rt::rem(rt::k(K + 30 /*  The %s you put by comes out of that. */), &self::_pounds(&[v_pot.clone()])?)?;
            rt::iadd(&mut v_reply, &z106)?;
        }
        let _ = self::_remember(&[v_memory.clone(), v_left.clone(), v_unit.clone()])?;
        return Ok(v_reply.clone());
    }
    if !rt::truthy(&self::_the_chat_is_about_saving(&[v_memory.clone()])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if !rt::truthy(&v_unit) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(rt::method(&self::_choice(&[rt::g(n::G_A_SHARE), v_line.clone(), v_memory.clone()])?, "format", &[], &[("in_amount", self::_pounds(&[v_value.clone()])?), ("low", self::_pounds(&[rt::mul(&v_value, &rt::g(n::G_LOW_SHARE))?])?), ("high", self::_pounds(&[rt::mul(&v_value, &rt::g(n::G_HIGH_SHARE))?])?), ("period", v_unit.clone())])?);
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_SUM, rt::pattern(rt::k(K + 31), &V::Int(2))?);
    rt::gset(n::G_BARE_NUMBER, rt::pattern(rt::k(K + 32 /* \\d[\\d,]*(?:\\.\\d+)? */), &V::Int(0))?);
    rt::gset(n::G_INCOME, rt::pattern(rt::k(K + 33), &V::Int(2))?);
    rt::gset(n::G_FIXED_COST, rt::pattern(rt::k(K + 34), &V::Int(2))?);
    rt::gset(n::G_AFTER_THE_FIGURE, rt::pattern(rt::k(K + 35), &V::Int(2))?);
    rt::gset(n::G_NOT_A_COST_NAME, rt::pattern(rt::k(K + 36), &V::Int(2))?);
    rt::gset(n::G_MONTH, rt::pattern(rt::k(K + 37), &V::Int(2))?);
    rt::gset(n::G_WEEK, rt::pattern(rt::k(K + 38 /* \\b(?:a|per|each|every)\\s+week\\b|\\bweekly\\b */), &V::Int(2))?);
    rt::gset(n::G_YEAR, rt::pattern(rt::k(K + 39), &V::Int(2))?);
    rt::gset(n::G_NOT_A_BUDGET_LINE, rt::pattern(rt::k(K + 40), &V::Int(2))?);
    rt::gset(n::G_AN_ASK, rt::pattern(rt::k(K + 41), &V::Int(2))?);
    rt::gset(n::G_A_MEASURE, rt::pattern(rt::k(K + 42), &V::Int(2))?);
    rt::gset(n::G_A_CODE, rt::pattern(rt::k(K + 43 /* \\b\\d{3,}[A-Za-z]{1,2}\\b */), &V::Int(0))?);
    rt::gset(n::G_A_HAND_HELD, rt::pattern(rt::k(K + 44), &V::Int(2))?);
    rt::gset(n::G__THE_COST, rt::k(K + 45).clone());
    rt::gset(n::G_LOW_SHARE, V::Float(0.1));
    rt::gset(n::G_HIGH_SHARE, V::Float(0.2));
    rt::gset(n::G_LEFT, rt::k(K + 46).clone());
    rt::gset(n::G_A_YEAR_AND_A_MONTH, rt::k(K + 47).clone());
    rt::gset(n::G_FIRST_MOVE, rt::k(K + 48).clone());
    rt::gset(n::G_A_FIRST_ASK, rt::pattern(rt::k(K + 49), &V::Int(2))?);
    rt::gset(n::G_A_LEFT_ASK, rt::pattern(rt::k(K + 50), &V::Int(2))?);
    rt::gset(n::G_LEFT_AGAIN, rt::k(K + 51).clone());
    rt::gset(n::G_A_STEP_ASK_POINTS_BACK, rt::pattern(rt::k(K + 52), &V::Int(2))?);
    rt::gset(n::G_A_SHARE, rt::k(K + 53).clone());
    rt::gset(n::G__choice, rt::def(&SIG__choice, vec![V::Undef, V::Undef, V::None], self::_choice));
    rt::gset(n::G__the_names, rt::def(&SIG__the_names, vec![], self::_the_names));
    rt::gset(n::G__sums, rt::def(&SIG__sums, vec![], self::_sums));
    rt::gset(n::G__period, rt::def(&SIG__period, vec![], self::_period));
    rt::gset(n::G__units_in, rt::def(&SIG__units_in, vec![], self::_units_in));
    rt::gset(n::G__pounds, rt::def(&SIG__pounds, vec![], self::_pounds));
    rt::gset(n::G__with_unit, rt::def(&SIG__with_unit, vec![], self::_with_unit));
    rt::gset(n::G__in_phrase, rt::def(&SIG__in_phrase, vec![V::Undef, V::Undef, V::Undef, V::Undef, V::Int(18)], self::_in_phrase));
    rt::gset(n::G__near, rt::def(&SIG__near, vec![V::Undef, V::Undef, V::Undef, V::Undef, V::Int(30), V::Int(30)], self::_near));
    rt::gset(n::G__the_nearest, rt::def(&SIG__the_nearest, vec![V::Undef, V::Undef, V::Undef, V::Int(20), V::Int(6)], self::_the_nearest));
    rt::gset(n::G__the_incomes_in_the_line, rt::def(&SIG__the_incomes_in_the_line, vec![V::Undef, V::None], self::_the_incomes_in_the_line));
    rt::gset(n::G_the_income_in_the_line, rt::def(&SIG_the_income_in_the_line, vec![], self::the_income_in_the_line));
    rt::gset(n::G__the_cost_the_figure_is_for, rt::def(&SIG__the_cost_the_figure_is_for, vec![], self::_the_cost_the_figure_is_for));
    rt::gset(n::G__the_unit_beside, rt::def(&SIG__the_unit_beside, vec![], self::_the_unit_beside));
    rt::gset(n::G_the_costs_with_units_in_the_line, rt::def(&SIG_the_costs_with_units_in_the_line, vec![], self::the_costs_with_units_in_the_line));
    rt::gset(n::G_the_outgoings_in_the_line, rt::def(&SIG_the_outgoings_in_the_line, vec![], self::the_outgoings_in_the_line));
    rt::gset(n::G__there_is_memory, rt::def(&SIG__there_is_memory, vec![], self::_there_is_memory));
    rt::gset(n::G__the_income_before, rt::def(&SIG__the_income_before, vec![], self::_the_income_before));
    rt::gset(n::G__the_costs_before, rt::def(&SIG__the_costs_before, vec![], self::_the_costs_before));
    rt::gset(n::G__remember, rt::def(&SIG__remember, vec![], self::_remember));
    rt::gset(n::G__the_pot_in_the_line, rt::def(&SIG__the_pot_in_the_line, vec![], self::_the_pot_in_the_line));
    rt::gset(n::G__the_left_again, rt::def(&SIG__the_left_again, vec![], self::_the_left_again));
    rt::gset(n::G__the_ask_points_back, rt::def(&SIG__the_ask_points_back, vec![], self::_the_ask_points_back));
    rt::gset(n::G__the_month_was_just_set_out, rt::def(&SIG__the_month_was_just_set_out, vec![], self::_the_month_was_just_set_out));
    rt::gset(n::G__the_unit_in_the_chat, rt::def(&SIG__the_unit_in_the_chat, vec![], self::_the_unit_in_the_chat));
    rt::gset(n::G__the_chat_is_about_saving, rt::def(&SIG__the_chat_is_about_saving, vec![], self::_the_chat_is_about_saving));
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![V::Undef, V::None], self::reply_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
