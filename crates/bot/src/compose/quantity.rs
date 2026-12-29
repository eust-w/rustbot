//! Generated from `bot/compose/quantity.py` by tools/py2rs.py.
//!
//! The reply to a line that is nothing but a number.
//!
//! People plan out loud in numbers. "20 mins", "45 a month", "its about 5 miles", "40 minutes each
//! way", "20 pounds a week". The number is the constraint the whole plan turns on, and it is usually
//! the answer to the question the bot asked one turn earlier: "what can you spend?", "how long have
//! you got?", "how far is it?".
//!
//! What the bot says to such a line today is nothing. It is not a question, so no module answers it;
//! it carries no feeling, so no pool fits; the memory store can file it ("Got it - you have 40
//! pounds left for food this week") or it lands in one of the stock lines, and both are the failure
//! STYLE.md names. Measured on main, one process a line:
//!
//!     its 45 a month              -> I'm listening - say more if it helps.
//!     20 mins                     -> Got it. Is there anything you'd like a hand with?
//!     its about 5 miles           -> I'm listening - say more if it helps.
//!     forty minutes each way      -> Thanks for telling me - I'm here if you want to dig in.
//!     we have 40 pounds left ...  -> Got it - you have 40 pounds left for food this week.
//!
//! A number on its own is half of a sum, and the sum is the reply. Three sums, all of them
//! arithmetic the bot can do without knowing anything:
//!
//! - a rate across time: "45 a month" is 540 a year, "20 a week" is 87 a month. The yearly figure is
//!   what a person actually weighs a thing against, and nobody does that sum in their head.
//! - a habit across time: "40 minutes each way" is 1 hour 20 a day and 6 hours 40 a week. The cost of
//!   a commute is invisible until it is added up.
//! - a distance as a time: 5 miles is about 100 minutes walking and 12 in the car, and which of those
//!   matters depends on whether they have the car.
//!
//! Where the number has no second number to work with ("20 mins" of what?), the reply is the same
//! arithmetic one step cheaper: the shortest version rather than the best one, one thing done
//! properly and not two done badly. That is what a friend says when they hear "I have twenty
//! minutes".
//!
//! The read is deliberately narrow. The number has to be the whole line, wrapped in the lead-ins
//! people wrap numbers in ("its", "about", "only", "just", "i have", "and") and followed only by the
//! words that say what the number is about ("a month", "each way", "on the bus", "left", "now"). A
//! line with a subject of its own - "i have 2000 saved and no idea what to do with it" - is not a
//! bare number and keeps the reply it has today. A number that is not time, distance or money is
//! left alone: "95 kilos" is a body, and the health answers are not this file's to guess at.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 79;
const K: u32 = 6859;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 8330;
    pub const G_last_bot: u32 = 8331;
    pub const G_pick: u32 = 8332;
    pub const G_CURRENCY: u32 = 8333;
    pub const G_LEAD: u32 = 8334;
    pub const G_UNITS: u32 = 8335;
    pub const G_NUMBERS: u32 = 8336;
    pub const G_TENS: u32 = 8337;
    pub const G_PERIODS: u32 = 8338;
    pub const G_POINTING_BACK: u32 = 8339;
    pub const G_A_PRONOUN: u32 = 8340;
    pub const G_HEDGES: u32 = 8341;
    pub const G_TRIP: u32 = 8342;
    pub const G_PER_DAY: u32 = 8343;
    pub const G_TAIL: u32 = 8344;
    pub const G_DOUBT_ON_THE_FIGURE: u32 = 8345;
    pub const G_SAVINGS_AFTER_A_RATE: u32 = 8346;
    pub const G_SAVINGS: u32 = 8347;
    pub const G_MONEY_MONTH: u32 = 8348;
    pub const G_MONEY_WEEK: u32 = 8349;
    pub const G_MONEY_YEAR: u32 = 8350;
    pub const G_MONEY_DAY: u32 = 8351;
    pub const G_INCOME_MONTH: u32 = 8352;
    pub const G_INCOME_WEEK: u32 = 8353;
    pub const G_INCOME_YEAR: u32 = 8354;
    pub const G_INCOME_PLAIN: u32 = 8355;
    pub const G_INCOME: u32 = 8356;
    pub const G_MONEY_PLAIN: u32 = 8357;
    pub const G_TIME_BUDGET: u32 = 8358;
    pub const G_TIME_TRIP: u32 = 8359;
    pub const G_TIME_A_DAY: u32 = 8360;
    pub const G_TIME_LONG: u32 = 8361;
    pub const G_TIME_WEEK: u32 = 8362;
    pub const G_AREA: u32 = 8363;
    pub const G_DISTANCE_NEAR: u32 = 8364;
    pub const G_DISTANCE_MID: u32 = 8365;
    pub const G_DISTANCE_FAR: u32 = 8366;
    pub const G_DISTANCE_DAY_OUT: u32 = 8367;
    pub const G_DISTANCE_FAR_TRIP: u32 = 8368;
    pub const G_SPAN_DAYS: u32 = 8369;
    pub const G_SPAN_WEEKS: u32 = 8370;
    pub const G_SPAN_MONTHS: u32 = 8371;
    pub const G_WEIGHT_LOSS: u32 = 8372;
    pub const G_WEIGHT_PLAIN: u32 = 8373;
    pub const G_WEIGHT_OF_A_THING: u32 = 8374;
    pub const G_WEIGHT_THEIR_OWN: u32 = 8375;
    pub const G_WEIGHT_ON_THE_TABLE: u32 = 8376;
    pub const G_WEIGHT_GOING_ON: u32 = 8377;
    pub const G__number_at: u32 = 8378;
    pub const G__amount: u32 = 8379;
    pub const G__fmt: u32 = 8380;
    pub const G__minutes: u32 = 8381;
    pub const G_SUBJECT: u32 = 8382;
    pub const G_MONEY_NOUN: u32 = 8383;
    pub const G_SUM_IN_A_WORD: u32 = 8384;
    pub const G__the_sum_inside_the_word: u32 = 8385;
    pub const G_ON_THE_TABLE_DISTANCE: u32 = 8386;
    pub const G_ON_THE_TABLE_MONEY: u32 = 8387;
    pub const G__the_money_words: u32 = 8388;
    pub const G__about_a_distance: u32 = 8389;
    pub const G_A_BUDGET_THEY_SET: u32 = 8390;
    pub const G__read: u32 = 8391;
    pub const G__q: u32 = 8392;
    pub const G_SPAN_FRAME: u32 = 8393;
    pub const G_A_QUESTION_ABOUT_A_LENGTH: u32 = 8394;
    pub const G_A_BUDGET_QUESTION: u32 = 8395;
    pub const G_A_BOUND: u32 = 8396;
    pub const G_BOUNDED_BY: u32 = 8397;
    pub const G_THEY_HAVE_THE_TIME: u32 = 8398;
    pub const G_A_REMAINDER: u32 = 8399;
    pub const G_THEY_HAVE_IT: u32 = 8400;
    pub const G_A_LIMIT_ON_A_LENGTH: u32 = 8401;
    pub const G_A_WHAT_IS_LEFT: u32 = 8402;
    pub const G__a_length_they_have_bounded: u32 = 8403;
    pub const G__a_bound_not_a_budget: u32 = 8404;
    pub const G__the_turn_above: u32 = 8405;
    pub const G_A_CHANGE_SAID: u32 = 8406;
    pub const G_A_CHANGE_IS_THIS_SMALL: u32 = 8407;
    pub const G_I_WEIGH: u32 = 8408;
    pub const G__the_change_is_the_line: u32 = 8409;
    pub const G__a_weight_they_mean_themselves: u32 = 8410;
    pub const G_SOMETHING_WEIGHED: u32 = 8411;
    pub const G__a_thing_was_named: u32 = 8412;
    pub const G__a_span_they_are_in: u32 = 8413;
    pub const G_A_COUNT_ASKED_FOR: u32 = 8414;
    pub const G_A_WAY_OF_PAYING: u32 = 8415;
    pub const G__a_count_the_question_asked_for: u32 = 8416;
    pub const G__a_fact_about_a_length: u32 = 8417;
    pub const G_reply_for: u32 = 8418;
    pub const G_THEIR_THING: u32 = 8419;
    pub const G_NOT_A_THING: u32 = 8420;
    pub const G_the_thing_they_pay_for: u32 = 8421;
    pub const G_the_rate_they_asked_about: u32 = 8422;
    pub const G__without_a_pointing_tail: u32 = 8423;
    pub const G__without_a_hedge: u32 = 8424;
    pub const G_THE_HOUSEHOLD: u32 = 8425;
    pub const G__without_the_household: u32 = 8426;
    pub const G_TAKE: u32 = 8427;
    pub const G__a_take_without_home: u32 = 8428;
    pub const G__without_a_remark: u32 = 8429;
    pub const G__in_a_conversation: u32 = 8430;
    pub const G_A_STRETCH_THAT_IS_NOT_SHORT: u32 = 8431;
    pub const G__not_short: u32 = 8432;
    pub const G__without_a_question: u32 = 8433;
    pub const G__say: u32 = 8434;
    pub const G_A_RANGE_WITH_A_UNIT: u32 = 8435;
    pub const G_UNIT_SAID: u32 = 8436;
    pub const G_UNIT_IS: u32 = 8437;
    pub const G_A_SINGLE_RULE: u32 = 8438;
    pub const G_A_FIGURE_ALONE: u32 = 8439;
    pub const G_ABOUT_A_FIGURE: u32 = 8440;
    pub const G_AN_AGE: u32 = 8441;
    pub const G_NOT_A_UNIT_ITSELF: u32 = 8442;
    pub const G_FIGURE_BELOW: u32 = 8443;
    pub const G_FIGURE_INSIDE: u32 = 8444;
    pub const G_FIGURE_ABOVE: u32 = 8445;
    pub const G_STEPS: u32 = 8446;
    pub const G_A_STEP_EITHER_WAY: u32 = 8447;
    pub const G_PERIOD_NAMED: u32 = 8448;
    pub const G_TEN_TIMES: u32 = 8449;
    pub const G__the_unit_of_one: u32 = 8450;
    pub const G__the_answer_range: u32 = 8451;
    pub const G__the_rule_said: u32 = 8452;
    pub const G__the_family: u32 = 8453;
    pub const G_the_figure_against_the_answer: u32 = 8454;
}


/// (value, how many words it took) for the number starting at `words[at]`, or (None, 0).
///
/// People write a number in more than one word ("twenty five minutes", "three hundred a
/// year"), so a tens word followed by a units word is added up and a number followed by
/// "hundred" is multiplied, the way it is said.
pub fn _number_at(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_at = a[1].clone();
    let mut v_first = V::Undef;
    let mut v_nxt = V::Undef;
    v_first = self::_amount(&[rt::index(&v_words, &v_at)?])?;
    if rt::is_none(&v_first) {
        return Ok(rt::k(K + 0).clone());
    }
    if rt::lt(&rt::add(&v_at, &V::Int(1))?, &V::int(rt::len(&v_words)?))? {
        v_nxt = rt::method(&rt::lower(&rt::index(&v_words, &rt::add(&v_at, &V::Int(1))?)?)?, "replace", &[rt::k(K + 1 /* - */).clone(), rt::k(K + 2 /*  */).clone()], &[])?;
        if (rt::eq_str(&v_nxt, "hundred") && rt::lt(&v_first, &V::Int(100))?) {
            return Ok(V::tuple(vec![rt::mul(&v_first, &V::Int(100))?, V::Int(2)]));
        }
        if (rt::contains(&rt::g(n::G_TENS), &rt::lower(&rt::index(&v_words, &v_at)?)?)? && rt::contains(rt::k(K + 4), &v_nxt)?) {
            return Ok(V::tuple(vec![rt::add(&v_first, &rt::index(&rt::g(n::G_NUMBERS), &v_nxt)?)?, V::Int(2)]));
        }
    }
    return Ok(V::tuple(vec![v_first.clone(), V::Int(1)]));
}
static SIG__number_at: rt::Sig = rt::Sig { name: "_number_at", params: &["words", "at"], positional: 2, vararg: false, kwarg: false };

/// The number a word gives, or None: "45", "£250", "twenty", "forty", "twentyfive".
pub fn _amount(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_plain = V::Undef;
    let mut v_mark = V::Undef;
    let mut v_ten = V::Undef;
    let mut v_base = V::Undef;
    v_plain = rt::method(&v_word, "replace", &[rt::k(K + 5 /* , */).clone(), rt::k(K + 2 /*  */).clone()], &[])?;
    'l2: for x1 in rt::iter(&rt::g(n::G_CURRENCY))? {
        v_mark = x1;
        v_plain = rt::method(&v_plain, "replace", &[v_mark.clone(), rt::k(K + 2 /*  */).clone()], &[])?;
    }
    v_plain = rt::method(&v_plain, "replace", &[rt::k(K + 1 /* - */).clone(), rt::k(K + 2 /*  */).clone()], &[])?;
    if rt::truthy(&rt::b(B::re_fullmatch, &[rt::k(K + 6 /* \\d+(?:\\.\\d+)? */).clone(), v_plain.clone()], &[])?) {
        return Ok(rt::b(B::float, &[v_plain.clone()], &[])?);
    }
    if rt::contains(&rt::g(n::G_NUMBERS), &v_plain)? {
        return Ok(rt::b(B::float, &[rt::index(&rt::g(n::G_NUMBERS), &v_plain)?], &[])?);
    }
    'l4: for x3 in rt::iter(&rt::method(&rt::g(n::G_TENS), "items", &[], &[])?)? {
        let w5 = x3;
        let u5 = rt::unpack(&w5, 2)?;
        v_ten = u5[0].clone();
        v_base = u5[1].clone();
        if (rt::truthy(&rt::method(&v_plain, "startswith", &[v_ten.clone()], &[])?) && rt::contains(&rt::g(n::G_NUMBERS), &rt::slice(&v_plain, &V::int(rt::len(&v_ten)?), &V::None, &V::None)?)?) {
            return Ok(rt::b(B::float, &[rt::add(&v_base, &rt::index(&rt::g(n::G_NUMBERS), &rt::slice(&v_plain, &V::int(rt::len(&v_ten)?), &V::None, &V::None)?)?)?], &[])?);
        }
    }
    return Ok(V::None);
}
static SIG__amount: rt::Sig = rt::Sig { name: "_amount", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// A number as a person writes it: whole numbers whole, halves with one decimal place.
pub fn _fmt(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    if rt::truthy(&rt::method(&rt::b(B::float, &[v_value.clone()], &[])?, "is_integer", &[], &[])?) {
        return Ok(rt::method(rt::k(K + 7 /* {:,} */), "format", &[rt::b(B::int, &[rt::b(B::round, &[v_value.clone()], &[])?], &[])?], &[])?);
    }
    return Ok(rt::method(&rt::method(&rt::method(rt::k(K + 8 /* {:.1f} */), "format", &[v_value.clone()], &[])?, "rstrip", &[rt::k(K + 9 /* 0 */).clone()], &[])?, "rstrip", &[rt::k(K + 10 /* . */).clone()], &[])?);
}
static SIG__fmt: rt::Sig = rt::Sig { name: "_fmt", params: &["value"], positional: 1, vararg: false, kwarg: false };

/// A length in minutes said the way people say it: "1 hour 20", "6 hours 40".
pub fn _minutes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_total = a[0].clone();
    let mut v_hours = V::Undef;
    let mut v_minutes = V::Undef;
    v_total = rt::mul(&rt::b(B::int, &[rt::b(B::round, &[rt::div(&v_total, &V::Float(5.0))?], &[])?], &[])?, &V::Int(5))?;
    if rt::lt(&v_total, &V::Int(60))? {
        return Ok(rt::rem(rt::k(K + 11 /* %d minutes */), &v_total)?);
    }
    let w6 = rt::b(B::divmod, &[v_total.clone(), V::Int(60)], &[])?;
    let u6 = rt::unpack(&w6, 2)?;
    v_hours = u6[0].clone();
    v_minutes = u6[1].clone();
    if !rt::truthy(&v_minutes) {
        return Ok(rt::rem(rt::k(K + 12 /* %d hour%s */), &V::tuple(vec![v_hours.clone(), if rt::eq(&v_hours, &V::Int(1)) { rt::k(K + 2 /*  */).clone() } else { rt::k(K + 13 /* s */).clone() }]))?);
    }
    return Ok(rt::rem(rt::k(K + 14 /* %d hour%s %d */), &V::tuple(vec![v_hours.clone(), if rt::eq(&v_hours, &V::Int(1)) { rt::k(K + 2 /*  */).clone() } else { rt::k(K + 13 /* s */).clone() }, v_minutes.clone()]))?);
}
static SIG__minutes: rt::Sig = rt::Sig { name: "_minutes", params: &["total"], positional: 1, vararg: false, kwarg: false };

/// ("a tenner", "... 10 ...") when the line names its sum with a word, else ("", text).
pub fn _the_sum_inside_the_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_said = V::Undef;
    v_found = rt::method(&rt::g(n::G_SUM_IN_A_WORD), "search", &[v_text.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::tuple(vec![rt::k(K + 2 /*  */).clone(), v_text.clone()]));
    }
    v_said = rt::rem(rt::k(K + 15 /* a %s */), &rt::lower(&rt::method(&v_found, "group", &[V::Int(1)], &[])?)?)?;
    return Ok(V::tuple(vec![v_said.clone(), rt::add(&rt::add(&rt::slice(&v_text, &V::None, &rt::method(&v_found, "start", &[], &[])?, &V::None)?, &rt::rem(rt::k(K + 16 /* %d */), &rt::index(&rt::g(n::G_MONEY_NOUN), &rt::lower(&rt::method(&v_found, "group", &[V::Int(1)], &[])?)?)?)?)?, &rt::slice(&v_text, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?)?]));
}
static SIG__the_sum_inside_the_word: rt::Sig = rt::Sig { name: "_the_sum_inside_the_word", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn _the_money_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_ON_THE_TABLE_MONEY), "search", &[rt::lower(&rt::str(&{ let o7 = v_text.clone(); if rt::truthy(&o7) { o7 } else { rt::k(K + 2 /*  */).clone() } }))?], &[])?)));
}
static SIG__the_money_words: rt::Sig = rt::Sig { name: "_the_money_words", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the thing just said, or the last turn or two, is a distance and not a sum.
pub fn _about_a_distance(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_elsewhere = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    v_said = rt::method(rt::k(K + 17 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o8 = v_clean.clone(); if rt::truthy(&o8) { o8 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?;
    v_elsewhere = V::list(vec![v_said.clone()]);
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 18 /* turns */))? } else { V::None };
    'l12: for x9 in rt::iter(&if rt::isa(&v_turns, &[B::list]) { rt::slice(&V::list({ let mut l10: Vec<V> = Vec::new();
    for x11 in rt::iter(&v_turns)? {
    let v_t = x11;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l10.push(v_t.clone());
    }
l10 }), &V::Int(-2), &V::None, &V::None)? } else { V::list(vec![]) })? {
        v_turn = x9;
        let z13 = V::list({ let mut l14: Vec<V> = Vec::new();
        for x15 in rt::iter(rt::k(K + 19))? {
        let v_key = x15;
        l14.push(rt::str(&{ let o16 = rt::get(&v_turn, &v_key)?; if rt::truthy(&o16) { o16 } else { rt::k(K + 2 /*  */).clone() } }));
        }
l14 });
        rt::iadd(&mut v_elsewhere, &z13)?;
    }
    if { let mut r17 = false;
    'g17: for x18 in rt::iter(&v_elsewhere)? {
    let v_text = x18;
    if rt::truthy(&self::_the_money_words(&[v_text.clone()])?) { r17 = true; break 'g17; }
    }
r17 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r19 = false;
    'g19: for x20 in rt::iter(&v_elsewhere)? {
    let v_text = x20;
    if rt::truthy(&rt::method(&rt::g(n::G_ON_THE_TABLE_DISTANCE), "search", &[rt::lower(&v_text)?], &[])?) { r19 = true; break 'g19; }
    }
r19 }));
}
static SIG__about_a_distance: rt::Sig = rt::Sig { name: "_about_a_distance", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// (value, family, unit, period, phrase, tail) for a bare number line, or six Nones.
///
/// `phrase` is the number as the person said it ("45", "£250", "half an hour") so the reply can
/// quote it back, and `tail` is what the words after it said the number is about.
pub fn _read(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_named = V::Undef;
    let mut v_a_budget = V::Undef;
    let mut v_sum_word = V::Undef;
    let mut v_words = V::Undef;
    let mut v_at = V::Undef;
    let mut v_head = V::Undef;
    let mut v_amount = V::Undef;
    let mut v_took = V::Undef;
    let mut v_body = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_half_more = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_period = V::Undef;
    let mut v_said = V::Undef;
    let mut v_name = V::Undef;
    let mut v_word = V::Undef;
    let mut v_plain = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_family = V::Undef;
    let mut v_factor = V::Undef;
    let mut v_body_tail = V::Undef;
    v_text = rt::method(&rt::strip(&v_clean)?, "strip", &[rt::k(K + 20 /* .!, */).clone()], &[])?;
    v_text = rt::b(B::re_sub, &[rt::k(K + 21).clone(), rt::k(K + 22 /*  \\1 */).clone(), v_text.clone()], &[("flags", V::Int(2))])?;
    v_named = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_SUBJECT), "search", &[v_text.clone()], &[])?));
    v_a_budget = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_BUDGET_THEY_SET), "search", &[v_text.clone()], &[])?));
    v_text = rt::method(&rt::g(n::G_SUBJECT), "sub", &[rt::k(K + 2 /*  */).clone(), v_text.clone()], &[("count", V::Int(1))])?;
    let w21 = self::_the_sum_inside_the_word(&[v_text.clone()])?;
    let u21 = rt::unpack(&w21, 2)?;
    v_sum_word = u21[0].clone();
    v_text = u21[1].clone();
    v_words = rt::split(&v_text)?;
    v_at = V::Int(0);
    'l22: loop {
        if !(rt::lt(&v_at, &V::int(rt::len(&v_words)?))? && rt::is_none(&self::_amount(&[rt::index(&v_words, &v_at)?])?)) { break 'l22; }
        if !rt::contains(&rt::g(n::G_LEAD), &rt::lower(&rt::index(&v_words, &v_at)?)?)? {
            return Ok(rt::mul(rt::k(K + 23), &V::Int(6))?);
        }
        let z23 = V::Int(1);
        rt::iadd(&mut v_at, &z23)?;
    }
    if rt::ge(&v_at, &V::int(rt::len(&v_words)?))? {
        return Ok(rt::mul(rt::k(K + 23), &V::Int(6))?);
    }
    v_head = rt::index(&v_words, &v_at)?;
    let w24 = self::_number_at(&[v_words.clone(), v_at.clone()])?;
    let u24 = rt::unpack(&w24, 2)?;
    v_amount = u24[0].clone();
    v_took = u24[1].clone();
    v_body = rt::slice(&v_words, &rt::add(&v_at, &v_took)?, &V::None, &V::None)?;
    if (rt::eq_str(&rt::lower(&v_head)?, "half") && rt::truthy(&rt::slice(&v_body, &V::None, &V::Int(1), &V::None)?) && rt::contains(rt::k(K + 25), &rt::lower(&rt::index(&v_body, &V::Int(0))?)?)?) {
        v_body = rt::slice(&v_body, &V::Int(1), &V::None, &V::None)?;
    }
    v_unit = if (rt::truthy(&v_body) && rt::contains(&rt::g(n::G_UNITS), &rt::lower(&rt::index(&v_body, &V::Int(0))?)?)?) { rt::lower(&rt::index(&v_body, &V::Int(0))?)? } else { rt::k(K + 2 /*  */).clone() };
    if rt::truthy(&v_unit) {
        v_body = rt::slice(&v_body, &V::Int(1), &V::None, &V::None)?;
    }
    v_half_more = V::Bool(rt::eq(&V::list({ let mut l25: Vec<V> = Vec::new();
    for x26 in rt::iter(&rt::slice(&v_body, &V::None, &V::Int(3), &V::None)?)? {
    let v_word = x26;
    l25.push(rt::lower(&v_word)?);
    }
l25 }), &V::list(vec![rt::k(K + 26 /* and */).clone(), rt::k(K + 27 /* a */).clone(), rt::k(K + 24 /* half */).clone()])));
    if rt::truthy(&v_half_more) {
        let mut y27 = v_amount.clone();
        let z27 = V::Float(1.5);
        y27 = rt::mul(&y27, &z27)?;
        v_amount = y27;
        v_body = rt::slice(&v_body, &V::Int(3), &V::None, &V::None)?;
    }
    v_body = self::_without_a_remark(&[v_body.clone()])?;
    v_body = self::_without_the_household(&[v_body.clone()])?;
    v_tail = rt::lower(&rt::method(rt::k(K + 17 /*   */), "join", &[v_body.clone()], &[])?)?;
    v_period = V::None;
    'l29: for x28 in rt::iter(&rt::g(n::G_PERIODS))? {
        let w30 = x28;
        let u30 = rt::unpack(&w30, 2)?;
        v_said = u30[0].clone();
        v_name = u30[1].clone();
        if (rt::eq(&v_tail, &v_said) || rt::truthy(&rt::method(&v_tail, "startswith", &[v_said.clone()], &[])?)) {
            v_period = v_name.clone();
            v_body = rt::slice(&v_body, &V::int(rt::len(&rt::split(&v_said)?)?), &V::None, &V::None)?;
            break 'l29;
        }
    }
    if (rt::truthy(&v_period) && rt::truthy(&rt::method(&rt::g(n::G_DOUBT_ON_THE_FIGURE), "match", &[rt::method(&rt::method(rt::k(K + 17 /*   */), "join", &[v_body.clone()], &[])?, "strip", &[rt::k(K + 28 /*  .,!? */).clone()], &[])?], &[])?)) {
        v_body = V::list(vec![]);
    }
    'l32: for x31 in rt::iter(&v_body)? {
        v_word = x31;
        v_plain = rt::method(&rt::lower(&v_word)?, "strip", &[rt::k(K + 29 /* .,!?: */).clone()], &[])?;
        if (rt::contains(&rt::g(n::G_TAIL), &v_plain)? || rt::contains(&rt::g(n::G_UNITS), &v_plain)? || !rt::is_none(&self::_amount(&[v_word.clone()])?)) {
            continue 'l32;
        }
        if rt::truthy(&self::_a_length_they_have_bounded(&[v_clean.clone(), v_unit.clone(), v_body.clone(), v_period.clone()])?) {
            break 'l32;
        }
        return Ok(rt::mul(rt::k(K + 23), &V::Int(6))?);
    }
    v_phrase = if (rt::truthy(&rt::method(&rt::slice(&v_head, &V::None, &V::Int(1), &V::None)?, "isdigit", &[], &[])?) || rt::contains(&rt::g(n::G_CURRENCY), &rt::slice(&v_head, &V::None, &V::Int(1), &V::None)?)?) { v_head.clone() } else { self::_fmt(&[v_amount.clone()])? };
    if rt::contains(rt::k(K + 30), &v_unit)? {
        v_phrase = rt::rem(rt::k(K + 31 /* %s %s */), &V::tuple(vec![v_phrase.clone(), v_unit.clone()]))?;
    }
    if (rt::eq_str(&rt::lower(&v_head)?, "half") && rt::truthy(&v_unit)) {
        v_phrase = rt::rem(rt::k(K + 31 /* %s %s */), &V::tuple(vec![if rt::contains(rt::k(K + 32 /* aeiouh */), &rt::slice(&v_unit, &V::None, &V::Int(1), &V::None)?)? { rt::k(K + 33 /* half an */).clone() } else { rt::k(K + 34 /* half a */).clone() }, v_unit.clone()]))?;
    }
    if (rt::contains(rt::k(K + 25), &rt::lower(&v_head)?)? && rt::truthy(&v_unit)) {
        v_phrase = rt::rem(rt::k(K + 31 /* %s %s */), &V::tuple(vec![if rt::contains(rt::k(K + 32 /* aeiouh */), &rt::slice(&v_unit, &V::None, &V::Int(1), &V::None)?)? { rt::k(K + 35 /* an */).clone() } else { rt::k(K + 27 /* a */).clone() }, v_unit.clone()]))?;
    }
    if rt::truthy(&v_half_more) {
        v_phrase = rt::rem(rt::k(K + 36 /* %s and a half */), &v_phrase)?;
    }
    if rt::truthy(&v_unit) {
        let w33 = rt::index(&rt::g(n::G_UNITS), &v_unit)?;
        let u33 = rt::unpack(&w33, 2)?;
        v_family = u33[0].clone();
        v_factor = u33[1].clone();
        v_body_tail = rt::lower(&rt::method(rt::k(K + 17 /*   */), "join", &[v_body.clone()], &[])?)?;
        if (rt::eq_str(&v_unit, "k") && !rt::truthy(&v_period) && rt::truthy(&self::_about_a_distance(&[v_clean.clone(), v_memory.clone()])?)) {
            return Ok(V::tuple(vec![rt::mul(&v_amount, &rt::index(&rt::index(&rt::g(n::G_UNITS), rt::k(K + 38 /* km */))?, &V::Int(1))?)?, rt::k(K + 39 /* distance */).clone(), rt::k(K + 38 /* km */).clone(), V::None, if rt::truthy(&rt::method(&v_phrase, "endswith", &[rt::k(K + 40 /*  k */).clone()], &[])?) { rt::strip(&rt::slice(&v_phrase, &V::None, &V::Int(-2), &V::None)?)? } else { v_phrase.clone() }, v_body_tail.clone()]));
        }
        if (rt::eq_str(&v_family, "money") && rt::contains(rt::k(K + 42), &v_unit)? && rt::truthy(&rt::method(&rt::g(n::G_TRIP), "search", &[rt::add(&rt::add(&v_body_tail, rt::k(K + 17 /*   */))?, &v_tail)?], &[])?)) {
            return Ok(rt::mul(rt::k(K + 23), &V::Int(6))?);
        }
        if (rt::eq_str(&v_family, "money") && rt::truthy(&v_a_budget)) {
            return Ok(rt::mul(rt::k(K + 23), &V::Int(6))?);
        }
        if (rt::eq_str(&v_family, "span") && rt::truthy(&v_named)) {
            return Ok(rt::mul(rt::k(K + 23), &V::Int(6))?);
        }
        if (rt::eq_str(&v_family, "weight") && rt::truthy(&v_named)) {
            return Ok(rt::mul(rt::k(K + 23), &V::Int(6))?);
        }
        return Ok(V::tuple(vec![rt::mul(&v_amount, &v_factor)?, v_family.clone(), v_unit.clone(), v_period.clone(), v_phrase.clone(), v_body_tail.clone()]));
    }
    if (rt::truthy(&self::_a_take_without_home(&[rt::slice(&v_words, &V::None, &v_at, &V::None)?])?) && !rt::truthy(&v_sum_word)) {
        return Ok(rt::mul(rt::k(K + 23), &V::Int(6))?);
    }
    if (rt::truthy(&v_a_budget) && !rt::truthy(&v_sum_word)) {
        return Ok(rt::mul(rt::k(K + 23), &V::Int(6))?);
    }
    if rt::truthy(&v_period) {
        if (!rt::truthy(&v_sum_word) && rt::truthy(&self::_a_count_the_question_asked_for(&[v_clean.clone(), v_memory.clone()])?)) {
            return Ok(rt::mul(rt::k(K + 23), &V::Int(6))?);
        }
        v_phrase = { let o34 = v_sum_word.clone(); if rt::truthy(&o34) { o34 } else { v_phrase.clone() } };
        return Ok(V::tuple(vec![v_amount.clone(), rt::k(K + 41 /* money */).clone(), rt::k(K + 41 /* money */).clone(), v_period.clone(), v_phrase.clone(), rt::lower(&rt::method(rt::k(K + 17 /*   */), "join", &[v_body.clone()], &[])?)?]));
    }
    if rt::truthy(&v_sum_word) {
        return Ok(V::tuple(vec![v_amount.clone(), rt::k(K + 41 /* money */).clone(), rt::k(K + 41 /* money */).clone(), V::None, v_sum_word.clone(), rt::lower(&rt::method(rt::k(K + 17 /*   */), "join", &[v_body.clone()], &[])?)?]));
    }
    if rt::contains(&rt::g(n::G_CURRENCY), &rt::slice(&v_head, &V::None, &V::Int(1), &V::None)?)? {
        return Ok(V::tuple(vec![v_amount.clone(), rt::k(K + 41 /* money */).clone(), rt::k(K + 41 /* money */).clone(), V::None, v_phrase.clone(), rt::k(K + 2 /*  */).clone()]));
    }
    return Ok(rt::mul(rt::k(K + 23), &V::Int(6))?);
}
static SIG__read: rt::Sig = rt::Sig { name: "_read", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// The number with its unit, unless the unit is the period the sentence already carries.
pub fn _q(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    let mut v_unit = a[1].clone();
    if (rt::contains(rt::k(K + 45), &v_unit)? || rt::contains(&v_phrase, &v_unit)?) {
        return Ok(v_phrase.clone());
    }
    return Ok(rt::rem(rt::k(K + 31 /* %s %s */), &V::tuple(vec![v_phrase.clone(), v_unit.clone()]))?);
}
static SIG__q: rt::Sig = rt::Sig { name: "_q", params: &["phrase", "unit"], positional: 2, vararg: false, kwarg: false };

/// Whether a length the person has is being bounded or explained, not made into a subject.
///
/// Read only for a unit of time, only when the line says the time is theirs ("i have", "ive
/// got", "got"), and only when the words after the unit open on what the stretch is bounded by
/// ("before i have to leave", "to get to the station", "free", "between meetings"). A number
/// that is not in that frame is the length of something ("a 20 minute walk", "the 20 minute
/// drive"), and the words after it say what it is the length of, so nothing is loosened there.
pub fn _a_length_they_have_bounded(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_unit = a[1].clone();
    let mut v_body = a[2].clone();
    let mut v_period = a[3].clone();
    let mut v_family = V::Undef;
    let mut v_said = V::Undef;
    v_family = rt::index(&rt::method(&rt::g(n::G_UNITS), "get", &[v_unit.clone(), rt::k(K + 46).clone()], &[])?, &V::Int(0))?;
    if (!rt::eq_str(&v_family, "time") || rt::truthy(&v_period)) {
        return Ok(V::Bool(false));
    }
    v_said = rt::method(rt::k(K + 17 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o35 = v_clean.clone(); if rt::truthy(&o35) { o35 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&rt::method(&rt::g(n::G_THEY_HAVE_THE_TIME), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&v_body) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::contains(&rt::g(n::G_BOUNDED_BY), &rt::method(&rt::lower(&rt::index(&v_body, &V::Int(0))?)?, "strip", &[rt::k(K + 29 /* .,!?: */).clone()], &[])?)?));
}
static SIG__a_length_they_have_bounded: rt::Sig = rt::Sig { name: "_a_length_they_have_bounded", params: &["clean", "unit", "body", "period"], positional: 4, vararg: false, kwarg: false };

/// Whether the length is a limit the person put on it rather than time they have to spend.
pub fn _a_bound_not_a_budget(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(rt::k(K + 17 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o36 = v_clean.clone(); if rt::truthy(&o36) { o36 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?;
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_A_BOUND), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_THEY_HAVE_IT), "search", &[v_said.clone()], &[])?))));
}
static SIG__a_bound_not_a_budget: rt::Sig = rt::Sig { name: "_a_bound_not_a_budget", params: &["clean"], positional: 1, vararg: false, kwarg: false };

pub fn _the_turn_above(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    v_turns = V::list({ let mut l37: Vec<V> = Vec::new();
    for x38 in rt::iter(&{ let o39 = rt::get(&v_memory, rt::k(K + 18 /* turns */))?; if rt::truthy(&o39) { o39 } else { V::list(vec![]) } })? {
    let v_turn = x38;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l37.push(v_turn.clone());
    }
l37 });
    return Ok(if rt::truthy(&v_turns) { rt::index(&v_turns, &V::Int(-1))? } else { V::dict(rt::Dict::default()) });
}
static SIG__the_turn_above: rt::Sig = rt::Sig { name: "_the_turn_above", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Whether this line itself says the figure is weight coming off or going on.
pub fn _the_change_is_the_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_CHANGE_SAID), "search", &[rt::method(rt::k(K + 17 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o41 = v_clean.clone(); if rt::truthy(&o41) { o41 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?], &[])?)));
}
static SIG__the_change_is_the_line: rt::Sig = rt::Sig { name: "_the_change_is_the_line", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// Whether this line, or a turn or two back, says the figure is about a body.
pub fn _a_weight_they_mean_themselves(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_clean = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_key = V::Undef;
    let mut v_said = V::Undef;
    if rt::truthy(&rt::method(&rt::g(n::G_I_WEIGH), "search", &[rt::method(rt::k(K + 17 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o42 = v_clean.clone(); if rt::truthy(&o42) { o42 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?], &[])?) {
        return Ok(V::Bool(true));
    }
    v_turns = rt::slice(&V::list({ let mut l43: Vec<V> = Vec::new();
    for x44 in rt::iter(&{ let o45 = rt::get(&v_memory, rt::k(K + 18 /* turns */))?; if rt::truthy(&o45) { o45 } else { V::list(vec![]) } })? {
    let v_turn = x44;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l43.push(v_turn.clone());
    }
l43 }), &V::Int(-2), &V::None, &V::None)?;
    'l47: for x46 in rt::iter(&v_turns)? {
        v_turn = x46;
        'l49: for x48 in rt::iter(rt::k(K + 19))? {
            v_key = x48;
            v_said = rt::method(rt::k(K + 17 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o50 = rt::get(&v_turn, &v_key)?; if rt::truthy(&o50) { o50 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?;
            if (rt::truthy(&rt::method(&rt::g(n::G_WEIGHT_ON_THE_TABLE), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_WEIGHT_GOING_ON), "search", &[v_said.clone()], &[])?)) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_weight_they_mean_themselves: rt::Sig = rt::Sig { name: "_a_weight_they_mean_themselves", params: &["memory", "clean"], positional: 2, vararg: false, kwarg: false };

/// Whether this line or the turn above named a thing this figure could be the weight of.
///
/// "its about 3 kilos" after "i bought a whole salmon by mistake" is the salmon's weight, and
/// asking "is that you, or something you are carrying" is the bot not reading its own
/// conversation. The names come from the understanding engine's own list, so this is the same
/// set of things the rest of the bot recognises.
pub fn _a_thing_was_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_clean = a[1].clone();
    let mut v_above = V::Undef;
    let mut v_words = V::Undef;
    if rt::truthy(&rt::method(&rt::g(n::G_SOMETHING_WEIGHED), "search", &[rt::method(rt::k(K + 17 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o51 = v_clean.clone(); if rt::truthy(&o51) { o51 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?], &[])?) {
        return Ok(V::Bool(true));
    }
    v_above = rt::get(&self::_the_turn_above(&[v_memory.clone()])?, rt::k(K + 48 /* user */))?;
    if !rt::truthy(&v_above) {
        return Ok(V::Bool(false));
    }
    let r52: Result<(), rt::Exc> = 't52: {
        let _ = rt::tr!('t52, rt::import_from(crate::understanding::topics::ID, "THINGS"));
        Ok(())
    };
    if let Err(e52) = r52 {
        {
            return Ok(V::Bool(false));
        }
    }
    v_words = rt::b(B::re_findall, &[rt::k(K + 49 /* [a-z]+ */).clone(), rt::lower(&rt::str(&v_above))?], &[])?;
    return Ok(V::Bool({ let mut r53 = false;
    'g53: for x54 in rt::iter(&v_words)? {
    let v_word = x54;
    if rt::contains(&rt::g(crate::understanding::topics::n::G_THINGS), &v_word)? { r53 = true; break 'g53; }
    }
r53 }));
}
static SIG__a_thing_was_named: rt::Sig = rt::Sig { name: "_a_thing_was_named", params: &["memory", "clean"], positional: 2, vararg: false, kwarg: false };

/// Whether the line, or the turn above it, says this stretch has already been lived.
pub fn _a_span_they_are_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_above = V::Undef;
    v_said = V::list(vec![v_clean.clone()]);
    v_above = rt::get(&self::_the_turn_above(&[v_memory.clone()])?, rt::k(K + 48 /* user */))?;
    if rt::truthy(&v_above) {
        let _ = rt::method(&v_said, "append", &[v_above.clone()], &[])?;
    }
    return Ok(V::Bool({ let mut r55 = false;
    'g55: for x56 in rt::iter(&v_said)? {
    let v_one = x56;
    if rt::truthy(&rt::method(&rt::g(n::G_SPAN_FRAME), "search", &[rt::method(rt::k(K + 17 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o57 = v_one.clone(); if rt::truthy(&o57) { o57 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?], &[])?) { r55 = true; break 'g55; }
    }
r55 }));
}
static SIG__a_span_they_are_in: rt::Sig = rt::Sig { name: "_a_span_they_are_in", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether the turn above asked "how many <thing>" and nothing on the table is money.
///
/// A rate with no currency word in it ("2000 a day") is read as money, and that is right for
/// "45 a month" out of nowhere. It is wrong when the bot has just asked how many of something:
/// the person is answering that question, so the number counts the thing asked about.
pub fn _a_count_the_question_asked_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_above = V::Undef;
    let mut v_said = V::Undef;
    v_turns = V::list({ let mut l58: Vec<V> = Vec::new();
    for x59 in rt::iter(&{ let o60 = rt::get(&v_memory, rt::k(K + 18 /* turns */))?; if rt::truthy(&o60) { o60 } else { V::list(vec![]) } })? {
    let v_turn = x59;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l58.push(v_turn.clone());
    }
l58 });
    v_above = if rt::truthy(&v_turns) { rt::index(&v_turns, &V::Int(-1))? } else { V::dict(rt::Dict::default()) };
    v_said = V::list(vec![rt::method(rt::k(K + 17 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o62 = rt::get(&v_above, rt::k(K + 48 /* user */))?; if rt::truthy(&o62) { o62 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?, rt::method(rt::k(K + 17 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o63 = rt::get(&v_above, rt::k(K + 50 /* bot */))?; if rt::truthy(&o63) { o63 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?, rt::method(rt::k(K + 17 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o64 = v_clean.clone(); if rt::truthy(&o64) { o64 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?]);
    if !{ let mut r65 = false;
    'g65: for x66 in rt::iter(&rt::slice(&v_said, &V::None, &V::Int(2), &V::None)?)? {
    let v_one = x66;
    if rt::truthy(&rt::method(&rt::g(n::G_A_COUNT_ASKED_FOR), "search", &[v_one.clone()], &[])?) { r65 = true; break 'g65; }
    }
r65 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!{ let mut r67 = false;
    'g67: for x68 in rt::iter(&v_said)? {
    let v_one = x68;
    if rt::truthy(&rt::method(&rt::g(n::G_A_WAY_OF_PAYING), "search", &[v_one.clone()], &[])?) { r67 = true; break 'g67; }
    }
r67 }));
}
static SIG__a_count_the_question_asked_for: rt::Sig = rt::Sig { name: "_a_count_the_question_asked_for", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether the turn above asked how long something lasts, is, or takes.
pub fn _a_fact_about_a_length(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_above = V::Undef;
    v_above = rt::method(rt::k(K + 17 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o69 = rt::get(&self::_the_turn_above(&[v_memory.clone()])?, rt::k(K + 48 /* user */))?; if rt::truthy(&o69) { o69 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?;
    return Ok(V::Bool((rt::truthy(&v_above) && rt::truthy(&rt::method(&rt::g(n::G_A_QUESTION_ABOUT_A_LENGTH), "search", &[v_above.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_BUDGET_QUESTION), "search", &[v_above.clone()], &[])?))));
}
static SIG__a_fact_about_a_length: rt::Sig = rt::Sig { name: "_a_fact_about_a_length", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// A reply to a line that is nothing but a number, or None to leave it to the caller.
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_value = V::Undef;
    let mut v_family = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_period = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_left = V::Undef;
    let mut v_limit = V::Undef;
    let mut v_reply = V::Undef;
    let w70 = self::_read(&[v_clean.clone(), v_memory.clone()])?;
    let u70 = rt::unpack(&w70, 6)?;
    v_value = u70[0].clone();
    v_family = u70[1].clone();
    v_unit = u70[2].clone();
    v_period = u70[3].clone();
    v_phrase = u70[4].clone();
    v_tail = u70[5].clone();
    if rt::is_none(&v_family) {
        return Ok(V::None);
    }
    if (rt::eq_str(&v_family, "span") && rt::truthy(&self::_the_turn_above(&[v_memory.clone()])?) && !rt::truthy(&self::_a_span_they_are_in(&[v_clean.clone(), v_memory.clone()])?)) {
        return Ok(V::None);
    }
    if (rt::eq_str(&v_family, "time") && !rt::truthy(&v_period) && rt::le(&v_value, &V::Int(180))? && rt::truthy(&self::_a_fact_about_a_length(&[v_memory.clone()])?)) {
        return Ok(V::None);
    }
    if (rt::contains(rt::k(K + 51), &v_family)? && !rt::truthy(&v_period) && rt::truthy(&rt::method(&rt::g(n::G_A_REMAINDER), "search", &[rt::method(rt::k(K + 17 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o71 = v_clean.clone(); if rt::truthy(&o71) { o71 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?], &[])?)) {
        v_left = rt::method(&crate::compose::pick(&[rt::g(n::G_A_WHAT_IS_LEFT), v_memory.clone(), v_clean.clone()])?, "format", &[], &[("q", self::_q(&[v_phrase.clone(), v_unit.clone()])?)])?;
        return Ok(rt::add(&rt::method(&rt::slice(&v_left, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_left, &V::Int(1), &V::None, &V::None)?)?);
    }
    if (rt::eq_str(&v_family, "time") && !rt::truthy(&v_period) && rt::truthy(&self::_a_bound_not_a_budget(&[v_clean.clone()])?)) {
        v_limit = rt::method(&crate::compose::pick(&[rt::g(n::G_A_LIMIT_ON_A_LENGTH), v_memory.clone(), v_clean.clone()])?, "format", &[], &[("q", self::_q(&[v_phrase.clone(), v_unit.clone()])?)])?;
        return Ok(rt::add(&rt::method(&rt::slice(&v_limit, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_limit, &V::Int(1), &V::None, &V::None)?)?);
    }
    v_reply = self::_say(&[v_family.clone(), self::_q(&[v_phrase.clone(), v_unit.clone()])?, v_value.clone(), v_period.clone(), v_tail.clone(), v_memory.clone(), v_clean.clone(), v_unit.clone()])?;
    return Ok(if rt::truthy(&v_reply) { rt::add(&rt::method(&rt::slice(&v_reply, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_reply, &V::Int(1), &V::None, &V::None)?)? } else { V::None });
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// What the rate in the line is for, or None when the line only gives the number.
///
/// "my mortgage is 900 a month, is that normal" names the thing, so the question can be answered
/// the way a person answers it - by comparing that thing with the same thing elsewhere, which is
/// what the price pool does. "its 45 a month, is that a lot" names nothing: there is no "it" in
/// the line to compare with anything, and the only answer about what they said is the sum it
/// comes to over a year. Same reading, one word apart, so the caller asks this before choosing.
pub fn the_thing_they_pay_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_word = V::Undef;
    v_said = rt::method(rt::k(K + 17 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o72 = v_clean.clone(); if rt::truthy(&o72) { o72 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?;
    'l74: for x73 in rt::iter(&rt::method(&rt::g(n::G_THEIR_THING), "findall", &[v_said.clone()], &[])?)? {
        v_word = x73;
        if !rt::contains(&rt::g(n::G_NOT_A_THING), &v_word)? {
            return Ok(v_word.clone());
        }
    }
    return Ok(V::None);
}
static SIG_the_thing_they_pay_for: rt::Sig = rt::Sig { name: "the_thing_they_pay_for", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The arithmetic on a rate the line itself carries and judges, or None.
///
/// "its 45 a month, is that a lot" is a question about that rate. The comparison advice the price
/// pool gives - two or three places, the same thing - is for a price with no figure in the line,
/// because there is nothing to work out; here there is, and the sum it comes to over a year is
/// the one answer that is about what the person said. A line that does name the thing ("my
/// mortgage is 900 a month") is the other way round - see `the_thing_they_pay_for`.
pub fn the_rate_they_asked_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_value = V::Undef;
    let mut v_family = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_period = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_said = V::Undef;
    let mut v_year = V::Undef;
    let mut v_said_period = V::Undef;
    let mut v_reply = V::Undef;
    let w75 = self::_read(&[v_clean.clone(), v_memory.clone()])?;
    let u75 = rt::unpack(&w75, 6)?;
    v_value = u75[0].clone();
    v_family = u75[1].clone();
    v_unit = u75[2].clone();
    v_period = u75[3].clone();
    v_phrase = u75[4].clone();
    v_tail = u75[5].clone();
    if (!rt::eq_str(&v_family, "money") || !rt::truthy(&v_period)) {
        return Ok(V::None);
    }
    let _ = rt::import_from(crate::compose::prices::ID, "PRICE_JUDGEMENT")?;
    v_said = rt::method(rt::k(K + 17 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o76 = v_clean.clone(); if rt::truthy(&o76) { o76 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&rt::method(&rt::g(crate::compose::prices::n::G_PRICE_JUDGEMENT), "search", &[v_said.clone()], &[])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_SAVINGS_AFTER_A_RATE), "search", &[v_said.clone()], &[])?) && rt::contains(rt::k(K + 52), &v_period)?) {
        v_year = rt::mul(&v_value, &rt::index(&{ let mut d77 = rt::Dict::default();
rt::dict_put(&mut d77, rt::k(K + 53 /* month */).clone(), V::Int(12))?;
rt::dict_put(&mut d77, rt::k(K + 54 /* week */).clone(), V::Int(52))?;
rt::dict_put(&mut d77, rt::k(K + 55 /* year */).clone(), V::Int(1))?;
V::dict(d77) }, &v_period)?)?;
        v_said_period = rt::index(&{ let mut d78 = rt::Dict::default();
rt::dict_put(&mut d78, rt::k(K + 53 /* month */).clone(), rt::k(K + 56 /* a month */).clone())?;
rt::dict_put(&mut d78, rt::k(K + 54 /* week */).clone(), rt::k(K + 57 /* a week */).clone())?;
rt::dict_put(&mut d78, rt::k(K + 55 /* year */).clone(), rt::k(K + 58 /* a year */).clone())?;
V::dict(d78) }, &v_period)?;
        v_reply = rt::method(&crate::compose::pick(&[rt::g(n::G_SAVINGS), v_memory.clone(), v_clean.clone()])?, "format", &[], &[("q", self::_q(&[v_phrase.clone(), v_unit.clone()])?), ("period", v_said_period.clone()), ("year", self::_fmt(&[v_year.clone()])?)])?;
        return Ok(rt::add(&rt::method(&rt::slice(&v_reply, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_reply, &V::Int(1), &V::None, &V::None)?)?);
    }
    v_reply = self::_say(&[v_family.clone(), self::_q(&[v_phrase.clone(), v_unit.clone()])?, v_value.clone(), v_period.clone(), v_tail.clone(), v_memory.clone(), v_clean.clone(), v_unit.clone()])?;
    return Ok(if rt::truthy(&v_reply) { rt::add(&rt::method(&rt::slice(&v_reply, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_reply, &V::Int(1), &V::None, &V::None)?)? } else { V::None });
}
static SIG_the_rate_they_asked_about: rt::Sig = rt::Sig { name: "the_rate_they_asked_about", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// The words with a trailing preposition and pronoun taken off ("a day for it").
///
/// The pronoun says the subject is the one already on the table, so it adds nothing the number
/// does not already have. It is not a new subject like the noun in "20 minutes for the roast".
pub fn _without_a_pointing_tail(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_tail = V::Undef;
    if rt::ge(&V::int(rt::len(&v_words)?), &V::Int(2))? {
        v_tail = V::list({ let mut l79: Vec<V> = Vec::new();
        for x80 in rt::iter(&rt::slice(&v_words, &V::Int(-2), &V::None, &V::None)?)? {
        let v_word = x80;
        l79.push(rt::method(&rt::lower(&v_word)?, "strip", &[rt::k(K + 59 /* .,!?:; */).clone()], &[])?);
        }
l79 });
        if (rt::contains(&rt::g(n::G_POINTING_BACK), &rt::index(&v_tail, &V::Int(0))?)? && rt::contains(&rt::g(n::G_A_PRONOUN), &rt::index(&v_tail, &V::Int(1))?)?) {
            return Ok(rt::slice(&v_words, &V::None, &V::Int(-2), &V::None)?);
        }
    }
    return Ok(v_words.clone());
}
static SIG__without_a_pointing_tail: rt::Sig = rt::Sig { name: "_without_a_pointing_tail", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// The words with the speaker's own doubt taken off the end ("... a day, i think").
///
/// "i think", "i reckon", "i guess" after a number say how sure the person is of it, not what it
/// is about, and the number is still the whole of the line. Only the speaker's doubt: "at least"
/// and "at most" change what the figure means and are left where they are.
pub fn _without_a_hedge(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_tail = V::Undef;
    if rt::ge(&V::int(rt::len(&v_words)?), &V::Int(2))? {
        v_tail = V::list({ let mut l81: Vec<V> = Vec::new();
        for x82 in rt::iter(&rt::slice(&v_words, &V::Int(-2), &V::None, &V::None)?)? {
        let v_word = x82;
        l81.push(rt::method(&rt::lower(&v_word)?, "strip", &[rt::k(K + 59 /* .,!?:; */).clone()], &[])?);
        }
l81 });
        if (rt::contains(rt::k(K + 60), &rt::index(&v_tail, &V::Int(0))?)? && rt::contains(&rt::g(n::G_HEDGES), &rt::index(&v_tail, &V::Int(1))?)?) {
            return Ok(rt::slice(&v_words, &V::None, &V::Int(-2), &V::None)?);
        }
    }
    return Ok(v_words.clone());
}
static SIG__without_a_hedge: rt::Sig = rt::Sig { name: "_without_a_hedge", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// The words with the household taken off, if that is what they are.
///
/// The phrase sits in front of the period ("3000 between us a month") or behind it ("3000 a
/// month between us"), and either way it is the people, not the thing the number is about.
pub fn _without_the_household(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_plain = V::Undef;
    let mut v_phrase = V::Undef;
    v_plain = V::list({ let mut l83: Vec<V> = Vec::new();
    for x84 in rt::iter(&v_words)? {
    let v_word = x84;
    l83.push(rt::method(&rt::lower(&v_word)?, "strip", &[rt::k(K + 59 /* .,!?:; */).clone()], &[])?);
    }
l83 });
    'l86: for x85 in rt::iter(&rt::g(n::G_THE_HOUSEHOLD))? {
        v_phrase = x85;
        if rt::eq(&rt::b(B::tuple, &[rt::slice(&v_plain, &V::None, &V::int(rt::len(&v_phrase)?), &V::None)?], &[])?, &v_phrase) {
            return Ok(rt::slice(&v_words, &V::int(rt::len(&v_phrase)?), &V::None, &V::None)?);
        }
        if (rt::gt(&V::int(rt::len(&v_plain)?), &V::int(rt::len(&v_phrase)?))? && rt::eq(&rt::b(B::tuple, &[rt::slice(&v_plain, &rt::neg(&V::int(rt::len(&v_phrase)?))?, &V::None, &V::None)?], &[])?, &v_phrase)) {
            return Ok(rt::slice(&v_words, &V::None, &rt::neg(&V::int(rt::len(&v_phrase)?))?, &V::None)?);
        }
    }
    return Ok(v_words.clone());
}
static SIG__without_the_household: rt::Sig = rt::Sig { name: "_without_the_household", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// Whether the line led with "take" and never said "home": a count, not a wage.
pub fn _a_take_without_home(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_lead = a[0].clone();
    let mut v_said = V::Undef;
    v_said = V::list({ let mut l87: Vec<V> = Vec::new();
    for x88 in rt::iter(&v_lead)? {
    let v_word = x88;
    l87.push(rt::method(&rt::lower(&v_word)?, "strip", &[rt::k(K + 59 /* .,!?:; */).clone()], &[])?);
    }
l87 });
    return Ok(V::Bool(({ let mut r89 = false;
    'g89: for x90 in rt::iter(&v_said)? {
    let v_word = x90;
    if rt::contains(&rt::g(n::G_TAKE), &v_word)? { r89 = true; break 'g89; }
    }
r89 } && !rt::contains(&v_said, rt::k(K + 61 /* home */))?)));
}
static SIG__a_take_without_home: rt::Sig = rt::Sig { name: "_a_take_without_home", params: &["lead"], positional: 1, vararg: false, kwarg: false };

/// A number with the person's own tail on it: "a day for it, i think".
pub fn _without_a_remark(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v__ = V::Undef;
    let mut v_trimmed = V::Undef;
    'l92: for x91 in rt::iter(&rt::b(B::range, &[V::Int(3)], &[])?)? {
        v__ = x91;
        v_trimmed = self::_without_a_pointing_tail(&[self::_without_a_hedge(&[v_words.clone()])?])?;
        if rt::eq(&v_trimmed, &v_words) {
            break 'l92;
        }
        v_words = v_trimmed.clone();
    }
    return Ok(v_words.clone());
}
static SIG__without_a_remark: rt::Sig = rt::Sig { name: "_without_a_remark", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// Whether the bot has already been told what the number is about.
pub fn _in_a_conversation(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    return Ok(V::Bool({ let mut r93 = false;
    'g93: for x94 in rt::iter(&{ let o95 = rt::get(&v_memory, rt::k(K + 18 /* turns */))?; if rt::truthy(&o95) { o95 } else { V::list(vec![]) } })? {
    let v_turn = x94;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    if rt::truthy(&rt::get(&v_turn, rt::k(K + 48 /* user */))?) { r93 = true; break 'g93; }
    }
r93 }));
}
static SIG__in_a_conversation: rt::Sig = rt::Sig { name: "_in_a_conversation", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The pool with the lines that tell the person the time is short taken out, if it is not.
pub fn _not_short(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_pool = a[0].clone();
    let mut v_value = a[1].clone();
    let mut v_kept = V::Undef;
    if rt::lt(&v_value, &rt::g(n::G_A_STRETCH_THAT_IS_NOT_SHORT))? {
        return Ok(v_pool.clone());
    }
    v_kept = V::tuple({ let mut l96: Vec<V> = Vec::new();
    for x97 in rt::iter(&v_pool)? {
    let v_line = x97;
    if !(!rt::contains(&v_line, rt::k(K + 62 /* is tight */))? && !rt::contains(&v_line, rt::k(K + 63 /* faster than it looks */))?) { continue; }
    l96.push(v_line.clone());
    }
l96 });
    return Ok({ let o98 = v_kept.clone(); if rt::truthy(&o98) { o98 } else { v_pool.clone() } });
}
static SIG__not_short: rt::Sig = rt::Sig { name: "_not_short", params: &["pool", "value"], positional: 2, vararg: false, kwarg: false };

/// "5 minutes" after "how long shall i boil an egg" is not an opening: asking what it is for
/// again, one turn after being told, is the bot not listening. Lines that ask are for a number
/// that arrives out of nowhere.
pub fn _without_a_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_pool = a[0].clone();
    return Ok({ let o99 = V::tuple({ let mut l100: Vec<V> = Vec::new();
    for x101 in rt::iter(&v_pool)? {
    let v_line = x101;
    if !!rt::contains(&v_line, rt::k(K + 64 /* ? */))? { continue; }
    l100.push(v_line.clone());
    }
l100 }); if rt::truthy(&o99) { o99 } else { v_pool.clone() } });
}
static SIG__without_a_question: rt::Sig = rt::Sig { name: "_without_a_question", params: &["pool"], positional: 1, vararg: false, kwarg: false };

/// The reply for one family of number, or None.
pub fn _say(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_family = a[0].clone();
    let mut v_q = a[1].clone();
    let mut v_value = a[2].clone();
    let mut v_period = a[3].clone();
    let mut v_tail = a[4].clone();
    let mut v_memory = a[5].clone();
    let mut v_clean = a[6].clone();
    let mut v_unit = a[7].clone();
    let mut v_weeks = V::Undef;
    let mut v_per_day = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_walk = V::Undef;
    let mut v_bike = V::Undef;
    let mut v_drive = V::Undef;
    let mut v_other = V::Undef;
    let mut v_second = V::Undef;
    let mut v_kilos = V::Undef;
    let mut v_pounds = V::Undef;
    let mut v_said_kilos = V::Undef;
    let mut v_slow = V::Undef;
    let mut v_fast = V::Undef;
    let mut v_body = V::Undef;
    if rt::is_none(&v_family) {
        return Ok(V::None);
    }
    if rt::eq_str(&v_family, "money") {
        if rt::truthy(&rt::method(&rt::g(n::G_INCOME), "search", &[rt::lower(&rt::str(&{ let o102 = v_clean.clone(); if rt::truthy(&o102) { o102 } else { rt::k(K + 2 /*  */).clone() } }))?], &[])?) {
            if rt::eq_str(&v_period, "month") {
                return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_INCOME_MONTH), v_memory.clone(), v_clean.clone()])?, "format", &[], &[("q", v_q.clone()), ("year", self::_fmt(&[rt::mul(&v_value, &V::Int(12))?])?)])?);
            }
            if rt::contains(rt::k(K + 65), &v_period)? {
                v_weeks = if rt::eq_str(&v_period, "week") { v_value.clone() } else { rt::div(&v_value, &V::Float(2.0))? };
                return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_INCOME_WEEK), v_memory.clone(), v_clean.clone()])?, "format", &[], &[("q", v_q.clone()), ("month", self::_fmt(&[rt::b(B::round, &[rt::div(&rt::mul(&v_weeks, &V::Int(52))?, &V::Float(12.0))?], &[])?])?), ("year", self::_fmt(&[rt::mul(&v_weeks, &V::Int(52))?])?)])?);
            }
            if rt::eq_str(&v_period, "year") {
                return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_INCOME_YEAR), v_memory.clone(), v_clean.clone()])?, "format", &[], &[("q", v_q.clone()), ("month", self::_fmt(&[rt::b(B::round, &[rt::div(&v_value, &V::Float(12.0))?], &[])?])?), ("week", self::_fmt(&[rt::b(B::round, &[rt::div(&v_value, &V::Float(52.0))?], &[])?])?)])?);
            }
            return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_INCOME_PLAIN), v_memory.clone(), v_clean.clone()])?, "format", &[], &[("q", v_q.clone())])?);
        }
        if rt::eq_str(&v_period, "month") {
            return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_MONEY_MONTH), v_memory.clone(), v_clean.clone()])?, "format", &[], &[("q", v_q.clone()), ("year", self::_fmt(&[rt::mul(&v_value, &V::Int(12))?])?)])?);
        }
        if rt::eq_str(&v_period, "week") {
            return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_MONEY_WEEK), v_memory.clone(), v_clean.clone()])?, "format", &[], &[("q", v_q.clone()), ("month", self::_fmt(&[rt::b(B::round, &[rt::div(&rt::mul(&v_value, &V::Int(52))?, &V::Float(12.0))?], &[])?])?), ("year", self::_fmt(&[rt::mul(&v_value, &V::Int(52))?])?)])?);
        }
        if rt::eq_str(&v_period, "year") {
            return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_MONEY_YEAR), v_memory.clone(), v_clean.clone()])?, "format", &[], &[("q", v_q.clone()), ("month", self::_fmt(&[rt::b(B::round, &[rt::div(&v_value, &V::Float(12.0))?], &[])?])?), ("week", self::_fmt(&[rt::b(B::round, &[rt::div(&v_value, &V::Float(52.0))?], &[])?])?)])?);
        }
        if rt::contains(rt::k(K + 66), &v_period)? {
            v_per_day = if rt::eq_str(&v_period, "fortnight") { rt::div(&v_value, &V::Float(14.0))? } else { v_value.clone() };
            return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_MONEY_DAY), v_memory.clone(), v_clean.clone()])?, "format", &[], &[("q", v_q.clone()), ("month", self::_fmt(&[rt::b(B::round, &[rt::mul(&v_per_day, &V::Int(30))?], &[])?])?), ("year", self::_fmt(&[rt::b(B::round, &[rt::mul(&v_per_day, &V::Int(365))?], &[])?])?)])?);
        }
        return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_MONEY_PLAIN), v_memory.clone(), v_clean.clone()])?, "format", &[], &[("q", v_q.clone())])?);
    }
    if rt::eq_str(&v_family, "time") {
        if (rt::eq_str(&v_period, "day") && !rt::truthy(&rt::method(&rt::g(n::G_TRIP), "search", &[rt::str(&{ let o103 = v_tail.clone(); if rt::truthy(&o103) { o103 } else { rt::k(K + 2 /*  */).clone() } })], &[])?)) {
            return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_TIME_A_DAY), v_memory.clone(), v_clean.clone()])?, "format", &[], &[("q", v_q.clone()), ("week", self::_minutes(&[rt::mul(&v_value, &V::Int(7))?])?), ("month", self::_minutes(&[rt::mul(&v_value, &V::Int(30))?])?)])?);
        }
        if rt::truthy(&rt::method(&rt::g(n::G_TRIP), "search", &[v_tail.clone()], &[])?) {
            return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_TIME_TRIP), v_memory.clone(), v_clean.clone()])?, "format", &[], &[("q", v_q.clone()), ("day", self::_minutes(&[rt::mul(&v_value, &V::Int(2))?])?), ("week", self::_minutes(&[rt::mul(&v_value, &V::Int(10))?])?)])?);
        }
        if rt::eq_str(&v_period, "week") {
            return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_TIME_WEEK), v_memory.clone(), v_clean.clone()])?, "format", &[], &[("q", v_q.clone()), ("day", self::_minutes(&[rt::div(&v_value, &V::Float(7.0))?])?)])?);
        }
        if rt::gt(&v_value, &V::Int(180))? {
            return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_TIME_LONG), v_memory.clone(), v_clean.clone()])?, "format", &[], &[("q", v_q.clone())])?);
        }
        v_pool = if !rt::truthy(&self::_in_a_conversation(&[v_memory.clone()])?) { rt::g(n::G_TIME_BUDGET) } else { self::_without_a_question(&[rt::g(n::G_TIME_BUDGET)])? };
        return Ok(rt::method(&crate::compose::pick(&[self::_not_short(&[v_pool.clone(), v_value.clone()])?, v_memory.clone(), v_clean.clone()])?, "format", &[], &[("q", v_q.clone())])?);
    }
    if rt::eq_str(&v_family, "distance") {
        if rt::le(&v_value, &V::Int(0))? {
            return Ok(V::None);
        }
        v_walk = rt::b(B::int, &[rt::b(B::round, &[rt::mul(&v_value, &V::Int(20))?], &[])?], &[])?;
        v_bike = rt::b(B::int, &[rt::b(B::round, &[rt::mul(&v_value, &V::Int(5))?], &[])?], &[])?;
        v_drive = rt::b(B::int, &[rt::b(B::round, &[if rt::gt(&v_value, &V::Int(10))? { rt::mul(&v_value, &V::Float(1.33))? } else { rt::mul(&v_value, &V::Float(2.4))? }], &[])?], &[])?;
        if rt::le(&v_value, &V::Int(3))? {
            return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_DISTANCE_NEAR), v_memory.clone(), v_clean.clone()])?, "format", &[], &[("q", v_q.clone()), ("walk", v_walk.clone()), ("bike", v_bike.clone())])?);
        }
        if rt::le(&v_value, &V::Int(10))? {
            return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_DISTANCE_MID), v_memory.clone(), v_clean.clone()])?, "format", &[], &[("q", v_q.clone()), ("bike", v_bike.clone()), ("drive", self::_minutes(&[v_drive.clone()])?)])?);
        }
        if rt::truthy(&rt::method(&rt::g(n::G_TRIP), "search", &[rt::str(&{ let o104 = v_tail.clone(); if rt::truthy(&o104) { o104 } else { rt::k(K + 2 /*  */).clone() } })], &[])?) {
            v_pool = rt::g(n::G_DISTANCE_FAR_TRIP);
        } else {
            if rt::gt(&v_value, &V::Int(60))? {
                v_pool = rt::g(n::G_DISTANCE_DAY_OUT);
            } else {
                v_pool = rt::g(n::G_DISTANCE_FAR);
            }
        }
        return Ok(rt::method(&crate::compose::pick(&[v_pool.clone(), v_memory.clone(), v_clean.clone()])?, "format", &[], &[("q", v_q.clone()), ("drive", self::_minutes(&[v_drive.clone()])?)])?);
    }
    if rt::eq_str(&v_family, "size") {
        v_other = rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 70 /* \\bby\\s+(\\d+(?:\\.\\d+)?| */), &rt::method(rt::k(K + 71 /* | */), "join", &[rt::b(B::sorted, &[rt::g(n::G_NUMBERS)], &[])?], &[])?)?, rt::k(K + 72 /* )\\b */))?, v_tail.clone()], &[])?;
        if rt::is_none(&v_other) {
            return Ok(V::None);
        }
        v_second = self::_amount(&[rt::method(&v_other, "group", &[V::Int(1)], &[])?])?;
        if (!rt::truthy(&v_second) || rt::le(&v_second, &V::Int(0))?) {
            return Ok(V::None);
        }
        return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_AREA), v_memory.clone(), v_clean.clone()])?, "format", &[], &[("q", v_q.clone()), ("b", self::_fmt(&[v_second.clone()])?), ("area", self::_fmt(&[rt::mul(&v_value, &v_second)?])?)])?);
    }
    if rt::eq_str(&v_family, "span") {
        if rt::le(&v_value, &V::Int(3))? {
            return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_SPAN_DAYS), v_memory.clone(), v_clean.clone()])?, "format", &[], &[("q", v_q.clone())])?);
        }
        if rt::le(&v_value, &V::Int(21))? {
            return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_SPAN_WEEKS), v_memory.clone(), v_clean.clone()])?, "format", &[], &[("q", v_q.clone())])?);
        }
        if rt::le(&v_value, &V::Int(400))? {
            return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_SPAN_MONTHS), v_memory.clone(), v_clean.clone()])?, "format", &[], &[("q", v_q.clone())])?);
        }
    }
    if rt::eq_str(&v_family, "weight") {
        if rt::le(&v_value, &V::Float(0.2))? {
            return Ok(V::None);
        }
        v_kilos = rt::rem(rt::k(K + 73 /* %s kilo%s */), &V::tuple(vec![self::_fmt(&[rt::b(B::round, &[v_value.clone(), V::Int(1)], &[])?])?, if rt::eq(&rt::b(B::round, &[v_value.clone(), V::Int(1)], &[])?, &V::Int(1)) { rt::k(K + 2 /*  */).clone() } else { rt::k(K + 13 /* s */).clone() }]))?;
        v_pounds = rt::div(&v_value, &V::Float(0.4536))?;
        v_said_kilos = V::Bool(rt::contains(rt::k(K + 74), &{ let o105 = v_unit.clone(); if rt::truthy(&o105) { o105 } else { rt::k(K + 2 /*  */).clone() } })?);
        v_other = if rt::truthy(&v_said_kilos) { rt::rem(rt::k(K + 75 /* %s pound%s */), &V::tuple(vec![self::_fmt(&[rt::b(B::round, &[v_pounds.clone(), V::Int(1)], &[])?])?, if rt::eq(&rt::b(B::round, &[v_pounds.clone(), V::Int(1)], &[])?, &V::Int(1)) { rt::k(K + 2 /*  */).clone() } else { rt::k(K + 13 /* s */).clone() }]))? } else { v_kilos.clone() };
        v_slow = rt::b(B::max, &[V::Int(1), rt::b(B::int, &[rt::b(B::round, &[rt::div(&v_pounds, &V::Float(2.0))?], &[])?], &[])?], &[])?;
        v_fast = rt::b(B::max, &[V::Int(1), rt::b(B::int, &[rt::b(B::round, &[v_pounds.clone()], &[])?], &[])?], &[])?;
        v_body = self::_a_weight_they_mean_themselves(&[v_memory.clone(), v_clean.clone()])?;
        if (rt::truthy(&v_body) && rt::gt(&v_fast, &V::Int(2))? && (rt::le(&v_value, &rt::g(n::G_A_CHANGE_IS_THIS_SMALL))? || rt::truthy(&self::_the_change_is_the_line(&[v_clean.clone()])?))) {
            v_pool = rt::g(n::G_WEIGHT_LOSS);
        } else {
            if rt::truthy(&rt::method(&rt::g(n::G_I_WEIGH), "search", &[rt::method(rt::k(K + 17 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o106 = v_clean.clone(); if rt::truthy(&o106) { o106 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?], &[])?) {
                v_pool = rt::g(n::G_WEIGHT_THEIR_OWN);
            } else {
                if rt::truthy(&self::_a_thing_was_named(&[v_memory.clone(), v_clean.clone()])?) {
                    v_pool = rt::g(n::G_WEIGHT_OF_A_THING);
                } else {
                    v_pool = rt::g(n::G_WEIGHT_PLAIN);
                }
            }
        }
        return Ok(rt::method(&crate::compose::pick(&[v_pool.clone(), v_memory.clone(), v_clean.clone()])?, "format", &[], &[("q", v_q.clone()), ("other", v_other.clone()), ("slow", v_slow.clone()), ("fast", v_fast.clone())])?);
    }
    return Ok(V::None);
}
static SIG__say: rt::Sig = rt::Sig { name: "_say", params: &["family", "q", "value", "period", "tail", "memory", "clean", "unit"], positional: 8, vararg: false, kwarg: false };

/// The unit as it is written after a figure of one: "1 glass", not "1 glasses".
pub fn _the_unit_of_one(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_unit = a[0].clone();
    let mut v_word = V::Undef;
    v_word = rt::str(&{ let o107 = v_unit.clone(); if rt::truthy(&o107) { o107 } else { rt::k(K + 2 /*  */).clone() } });
    if rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 76 /* sses */).clone()], &[])?) {
        return Ok(rt::slice(&v_word, &V::None, &V::Int(-2), &V::None)?);
    }
    if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 77 /* ies */).clone()], &[])?) && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(4))?) {
        return Ok(rt::add(&rt::slice(&v_word, &V::None, &V::Int(-3), &V::None)?, rt::k(K + 78 /* y */))?);
    }
    if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 13 /* s */).clone()], &[])?) && !rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 79 /* ss */).clone()], &[])?) && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))?) {
        return Ok(rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?);
    }
    return Ok(v_word.clone());
}
static SIG__the_unit_of_one: rt::Sig = rt::Sig { name: "_the_unit_of_one", params: &["unit"], positional: 1, vararg: false, kwarg: false };

/// (low, high, unit, said) for the rule with a unit in the answer, or None.
///
/// A range is the usual shape ("six to eight glasses a day"); a single aiming figure is the other
/// ("aim for about 150 minutes a week"), and both are a rule the person's own figure sits against.
pub fn _the_answer_range(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_above = a[0].clone();
    let mut v_rules = V::Undef;
    let mut v_found = V::Undef;
    let mut v_low = V::Undef;
    let mut v_high = V::Undef;
    let mut v_value = V::Undef;
    let mut v__ = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_period = V::Undef;
    v_rules = V::list(vec![]);
    'l109: for x108 in rt::iter(&rt::method(&rt::g(n::G_A_RANGE_WITH_A_UNIT), "finditer", &[v_above.clone()], &[])?)? {
        v_found = x108;
        v_low = self::_amount(&[rt::lower(&rt::method(&v_found, "group", &[rt::k(K + 80 /* lo */).clone()], &[])?)?])?;
        v_high = self::_amount(&[rt::lower(&rt::method(&v_found, "group", &[rt::k(K + 81 /* hi */).clone()], &[])?)?])?;
        if (!rt::truthy(&v_low) || !rt::truthy(&v_high) || rt::le(&v_low, &V::Int(0))? || rt::le(&v_high, &V::Int(0))?) {
            continue 'l109;
        }
        if rt::lt(&v_high, &v_low)? {
            let p110_0 = v_high.clone();
            let p110_1 = v_low.clone();
            v_low = p110_0;
            v_high = p110_1;
        }
        let _ = rt::method(&v_rules, "append", &[V::tuple(vec![rt::method(&v_found, "start", &[], &[])?, v_low.clone(), v_high.clone(), rt::lower(&rt::method(&v_found, "group", &[rt::k(K + 82 /* unit */).clone()], &[])?)?, rt::method(&v_found, "group", &[rt::k(K + 83 /* period */).clone()], &[])?])], &[])?;
    }
    'l112: for x111 in rt::iter(&rt::method(&rt::g(n::G_A_SINGLE_RULE), "finditer", &[v_above.clone()], &[])?)? {
        v_found = x111;
        v_value = self::_amount(&[rt::lower(&rt::method(&v_found, "group", &[rt::k(K + 84 /* num */).clone()], &[])?)?])?;
        if (!rt::truthy(&v_value) || rt::le(&v_value, &V::Int(0))?) {
            continue 'l112;
        }
        let _ = rt::method(&v_rules, "append", &[V::tuple(vec![rt::method(&v_found, "start", &[], &[])?, v_value.clone(), v_value.clone(), rt::lower(&rt::method(&v_found, "group", &[rt::k(K + 82 /* unit */).clone()], &[])?)?, rt::method(&v_found, "group", &[rt::k(K + 83 /* period */).clone()], &[])?])], &[])?;
    }
    if !rt::truthy(&v_rules) {
        return Ok(V::None);
    }
    let w113 = rt::b(B::min, &[v_rules.clone()], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["rule"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_rule = a[0].clone();
    Ok(rt::index(&v_rule, &V::Int(0))?)
}) })])?;
    let u113 = rt::unpack(&w113, 5)?;
    v__ = u113[0].clone();
    v_low = u113[1].clone();
    v_high = u113[2].clone();
    v_unit = u113[3].clone();
    v_period = u113[4].clone();
    return Ok(V::tuple(vec![v_low.clone(), v_high.clone(), v_unit.clone(), self::_the_rule_said(&[v_low.clone(), if rt::eq(&v_low, &v_high) { V::None } else { v_high.clone() }, v_unit.clone(), v_period.clone()])?]));
}
static SIG__the_answer_range: rt::Sig = rt::Sig { name: "_the_answer_range", params: &["above"], positional: 1, vararg: false, kwarg: false };

/// The rule as the reply says it back: "6 to 8 glasses a day", "150 minutes a week".
pub fn _the_rule_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_low = a[0].clone();
    let mut v_high = a[1].clone();
    let mut v_unit = a[2].clone();
    let mut v_period = a[3].clone();
    let mut v_figure = V::Undef;
    let mut v_said = V::Undef;
    let mut v_when = V::Undef;
    v_figure = if !rt::is_none(&v_high) { rt::rem(rt::k(K + 85 /* %s to %s */), &V::tuple(vec![self::_fmt(&[v_low.clone()])?, self::_fmt(&[v_high.clone()])?]))? } else { self::_fmt(&[v_low.clone()])? };
    v_said = rt::rem(rt::k(K + 31 /* %s %s */), &V::tuple(vec![v_figure.clone(), rt::method(&rt::g(n::G_UNIT_SAID), "get", &[rt::lower(&rt::str(&v_unit))?, rt::lower(&rt::str(&v_unit))?], &[])?]))?;
    v_when = rt::get(&rt::g(n::G_PERIOD_NAMED), &rt::lower(&rt::str(&{ let o114 = v_period.clone(); if rt::truthy(&o114) { o114 } else { rt::k(K + 2 /*  */).clone() } }))?)?;
    return Ok(rt::add(&v_said, &if rt::truthy(&v_when) { rt::add(rt::k(K + 17 /*   */), &v_when)? } else { rt::k(K + 2 /*  */).clone() })?);
}
static SIG__the_rule_said: rt::Sig = rt::Sig { name: "_the_rule_said", params: &["low", "high", "unit", "period"], positional: 4, vararg: false, kwarg: false };

pub fn _the_family(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_unit = a[0].clone();
    let mut v_pattern = V::Undef;
    let mut v_family = V::Undef;
    'l116: for x115 in rt::iter(&rt::g(n::G_UNIT_IS))? {
        let w117 = x115;
        let u117 = rt::unpack(&w117, 2)?;
        v_pattern = u117[0].clone();
        v_family = u117[1].clone();
        if rt::truthy(&rt::method(&v_pattern, "search", &[v_unit.clone()], &[])?) {
            return Ok(v_family.clone());
        }
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG__the_family: rt::Sig = rt::Sig { name: "_the_family", params: &["unit"], positional: 1, vararg: false, kwarg: false };

/// The figure the person gives, read in the unit of the rule the answer just named, or None.
///
/// Only a line that is a figure and little else is read, and only when the bot's last answer
/// named a rule with a unit. A money amount, a measurement or an age is left to the entries that
/// read those, and so is a line whose own unit is not the answer's.
pub fn the_figure_against_the_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_alone = V::Undef;
    let mut v_figure = V::Undef;
    let mut v_reading = V::Undef;
    let mut v_above = V::Undef;
    let mut v_named = V::Undef;
    let mut v_low = V::Undef;
    let mut v_high = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_said = V::Undef;
    let mut v_family = V::Undef;
    let mut v_said_unit = V::Undef;
    let mut v_their_unit = V::Undef;
    let mut v_figure_said = V::Undef;
    let mut v_step = V::Undef;
    let mut v_reply = V::Undef;
    v_line = rt::method(rt::k(K + 17 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o118 = v_clean.clone(); if rt::truthy(&o118) { o118 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_line) || rt::truthy(&rt::method(&rt::g(n::G_NOT_A_UNIT_ITSELF), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_AN_AGE), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_ABOUT_A_FIGURE), "search", &[v_line.clone()], &[])?) {
        return Ok(V::None);
    }
    v_alone = rt::method(&rt::g(n::G_A_FIGURE_ALONE), "match", &[v_line.clone()], &[])?;
    if rt::is_none(&v_alone) {
        return Ok(V::None);
    }
    v_figure = self::_amount(&[rt::method(&v_alone, "group", &[rt::k(K + 84 /* num */).clone()], &[])?])?;
    if (!rt::truthy(&v_figure) || rt::le(&v_figure, &V::Int(0))? || rt::gt(&v_figure, &V::Int(500))?) {
        return Ok(V::None);
    }
    v_reading = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 86 /* understood */))? } else { V::None };
    if (rt::isa(&v_reading, &[B::dict]) && rt::contains(&{ let o119 = rt::get(&v_reading, rt::k(K + 88 /* asks */))?; if rt::truthy(&o119) { o119 } else { rt::k(K + 87).clone() } }, rt::k(K + 89 /* maths */))?) {
        return Ok(V::None);
    }
    v_above = rt::method(rt::k(K + 17 /*   */), "join", &[rt::split(&rt::str(&{ let o120 = crate::memory::last_bot(&[v_memory.clone()])?; if rt::truthy(&o120) { o120 } else { rt::k(K + 2 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&v_above) {
        return Ok(V::None);
    }
    v_named = self::_the_answer_range(&[v_above.clone()])?;
    if !rt::truthy(&v_named) {
        return Ok(V::None);
    }
    let w121 = v_named.clone();
    let u121 = rt::unpack(&w121, 4)?;
    v_low = u121[0].clone();
    v_high = u121[1].clone();
    v_unit = u121[2].clone();
    v_said = u121[3].clone();
    v_family = self::_the_family(&[v_unit.clone()])?;
    v_said_unit = rt::method(&rt::g(n::G_UNIT_SAID), "get", &[v_unit.clone(), v_unit.clone()], &[])?;
    v_their_unit = rt::lower(&{ let o122 = rt::method(&v_alone, "group", &[rt::k(K + 90 /* what */).clone()], &[])?; if rt::truthy(&o122) { o122 } else { rt::k(K + 2 /*  */).clone() } })?;
    if (rt::truthy(&v_their_unit) && (!rt::eq(&self::_the_family(&[v_their_unit.clone()])?, &v_family) || !rt::truthy(&v_family))) {
        return Ok(V::None);
    }
    if (rt::lt(&rt::mul(&v_figure, &rt::g(n::G_TEN_TIMES))?, &v_low)? || rt::gt(&v_figure, &rt::mul(&v_high, &rt::g(n::G_TEN_TIMES))?)?) {
        return Ok(V::None);
    }
    v_figure_said = self::_fmt(&[v_figure.clone()])?;
    v_said_unit = if rt::eq(&v_figure, &V::Int(1)) { self::_the_unit_of_one(&[v_said_unit.clone()])? } else { v_said_unit.clone() };
    if rt::lt(&v_figure, &v_low)? {
        v_step = rt::index(&rt::method(&rt::g(n::G_STEPS), "get", &[v_family.clone(), rt::g(n::G_A_STEP_EITHER_WAY)], &[])?, rt::k(K + 91 /* below */))?;
        v_reply = rt::method(&crate::compose::pick(&[rt::g(n::G_FIGURE_BELOW), v_memory.clone(), v_clean.clone()])?, "format", &[], &[("figure", v_figure_said.clone()), ("unit", v_said_unit.clone()), ("range", v_said.clone()), ("step", v_step.clone())])?;
    } else {
        if rt::gt(&v_figure, &v_high)? {
            v_step = rt::index(&rt::method(&rt::g(n::G_STEPS), "get", &[v_family.clone(), rt::g(n::G_A_STEP_EITHER_WAY)], &[])?, rt::k(K + 92 /* above */))?;
            v_reply = rt::method(&crate::compose::pick(&[rt::g(n::G_FIGURE_ABOVE), v_memory.clone(), v_clean.clone()])?, "format", &[], &[("figure", v_figure_said.clone()), ("unit", v_said_unit.clone()), ("range", v_said.clone()), ("step", v_step.clone())])?;
        } else {
            v_reply = rt::method(&crate::compose::pick(&[rt::g(n::G_FIGURE_INSIDE), v_memory.clone(), v_clean.clone()])?, "format", &[], &[("figure", v_figure_said.clone()), ("unit", v_said_unit.clone()), ("range", v_said.clone())])?;
        }
    }
    return Ok(rt::add(&rt::method(&rt::slice(&v_reply, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_reply, &V::Int(1), &V::None, &V::None)?)?);
}
static SIG_the_figure_against_the_answer: rt::Sig = rt::Sig { name: "the_figure_against_the_answer", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_last_bot, rt::import_from(crate::memory::ID, "last_bot")?);
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_CURRENCY, rt::k(K + 93).clone());
    rt::gset(n::G_LEAD, rt::b(B::frozenset, &[rt::k(K + 94).clone()], &[])?);
    rt::gset(n::G_UNITS, rt::k(K + 95).clone());
    rt::gset(n::G_NUMBERS, rt::k(K + 96).clone());
    rt::gset(n::G_TENS, rt::k(K + 97).clone());
    rt::gset(n::G_PERIODS, rt::k(K + 98).clone());
    rt::gset(n::G_POINTING_BACK, rt::b(B::frozenset, &[rt::k(K + 99).clone()], &[])?);
    rt::gset(n::G_A_PRONOUN, rt::b(B::frozenset, &[rt::k(K + 100).clone()], &[])?);
    rt::gset(n::G_HEDGES, rt::b(B::frozenset, &[rt::k(K + 101).clone()], &[])?);
    rt::gset(n::G_TRIP, rt::pattern(rt::k(K + 102), &V::Int(0))?);
    rt::gset(n::G_PER_DAY, rt::pattern(rt::k(K + 103 /* \\b(a\\s+day|per\\s+day|each\\s+day|every\\s+day|a\\s+weekday)\\b */), &V::Int(0))?);
    rt::gset(n::G_TAIL, rt::b(B::frozenset, &[rt::k(K + 104).clone()], &[])?);
    rt::gset(n::G_DOUBT_ON_THE_FIGURE, rt::pattern(rt::k(K + 105), &V::Int(2))?);
    rt::gset(n::G_SAVINGS_AFTER_A_RATE, rt::pattern(rt::k(K + 106), &V::Int(0))?);
    rt::gset(n::G_SAVINGS, rt::k(K + 107).clone());
    rt::gset(n::G_MONEY_MONTH, rt::k(K + 108).clone());
    rt::gset(n::G_MONEY_WEEK, rt::k(K + 109).clone());
    rt::gset(n::G_MONEY_YEAR, rt::k(K + 110).clone());
    rt::gset(n::G_MONEY_DAY, rt::k(K + 111).clone());
    rt::gset(n::G_INCOME_MONTH, rt::k(K + 112).clone());
    rt::gset(n::G_INCOME_WEEK, rt::k(K + 113).clone());
    rt::gset(n::G_INCOME_YEAR, rt::k(K + 114).clone());
    rt::gset(n::G_INCOME_PLAIN, rt::k(K + 115).clone());
    rt::gset(n::G_INCOME, rt::pattern(rt::k(K + 116), &V::Int(0))?);
    rt::gset(n::G_MONEY_PLAIN, rt::k(K + 117).clone());
    rt::gset(n::G_TIME_BUDGET, rt::k(K + 118).clone());
    rt::gset(n::G_TIME_TRIP, rt::k(K + 119).clone());
    rt::gset(n::G_TIME_A_DAY, rt::k(K + 120).clone());
    rt::gset(n::G_TIME_LONG, rt::k(K + 121).clone());
    rt::gset(n::G_TIME_WEEK, rt::k(K + 122).clone());
    rt::gset(n::G_AREA, rt::k(K + 123).clone());
    rt::gset(n::G_DISTANCE_NEAR, rt::k(K + 124).clone());
    rt::gset(n::G_DISTANCE_MID, rt::k(K + 125).clone());
    rt::gset(n::G_DISTANCE_FAR, rt::k(K + 126).clone());
    rt::gset(n::G_DISTANCE_DAY_OUT, rt::k(K + 127).clone());
    rt::gset(n::G_DISTANCE_FAR_TRIP, rt::k(K + 128).clone());
    rt::gset(n::G_SPAN_DAYS, rt::k(K + 129).clone());
    rt::gset(n::G_SPAN_WEEKS, rt::k(K + 130).clone());
    rt::gset(n::G_SPAN_MONTHS, rt::k(K + 131).clone());
    rt::gset(n::G_WEIGHT_LOSS, rt::k(K + 132).clone());
    rt::gset(n::G_WEIGHT_PLAIN, rt::k(K + 133).clone());
    rt::gset(n::G_WEIGHT_OF_A_THING, rt::k(K + 134).clone());
    rt::gset(n::G_WEIGHT_THEIR_OWN, rt::k(K + 135).clone());
    rt::gset(n::G_WEIGHT_ON_THE_TABLE, rt::pattern(rt::k(K + 136), &V::Int(0))?);
    rt::gset(n::G_WEIGHT_GOING_ON, rt::pattern(rt::k(K + 137), &V::Int(0))?);
    rt::gset(n::G__number_at, rt::def(&SIG__number_at, vec![], self::_number_at));
    rt::gset(n::G__amount, rt::def(&SIG__amount, vec![], self::_amount));
    rt::gset(n::G__fmt, rt::def(&SIG__fmt, vec![], self::_fmt));
    rt::gset(n::G__minutes, rt::def(&SIG__minutes, vec![], self::_minutes));
    rt::gset(n::G_SUBJECT, rt::pattern(rt::k(K + 138), &V::Int(2))?);
    rt::gset(n::G_MONEY_NOUN, rt::k(K + 139).clone());
    rt::gset(n::G_SUM_IN_A_WORD, rt::pattern(rt::k(K + 140 /* \\b(?:a|an)\\s+(tenner|fiver)\\b */), &V::Int(2))?);
    rt::gset(n::G__the_sum_inside_the_word, rt::def(&SIG__the_sum_inside_the_word, vec![], self::_the_sum_inside_the_word));
    rt::gset(n::G_ON_THE_TABLE_DISTANCE, rt::pattern(rt::k(K + 141), &V::Int(0))?);
    rt::gset(n::G_ON_THE_TABLE_MONEY, rt::pattern(rt::k(K + 142), &V::Int(0))?);
    rt::gset(n::G__the_money_words, rt::def(&SIG__the_money_words, vec![], self::_the_money_words));
    rt::gset(n::G__about_a_distance, rt::def(&SIG__about_a_distance, vec![], self::_about_a_distance));
    rt::gset(n::G_A_BUDGET_THEY_SET, rt::pattern(rt::k(K + 143 /* \\b(?:my|our)\\s+(?:budget|limit|cap|ceiling|spending money)\\b */), &V::Int(0))?);
    rt::gset(n::G__read, rt::def(&SIG__read, vec![V::Undef, V::None], self::_read));
    rt::gset(n::G__q, rt::def(&SIG__q, vec![], self::_q));
    rt::gset(n::G_SPAN_FRAME, rt::pattern(rt::k(K + 144), &V::Int(2))?);
    rt::gset(n::G_A_QUESTION_ABOUT_A_LENGTH, rt::pattern(rt::k(K + 145), &V::Int(2))?);
    rt::gset(n::G_A_BUDGET_QUESTION, rt::pattern(rt::k(K + 146), &V::Int(2))?);
    rt::gset(n::G_A_BOUND, rt::pattern(rt::k(K + 147 /* \\b(?:only|just|barely|no more than|at most|less than)\\b */), &V::Int(2))?);
    rt::gset(n::G_BOUNDED_BY, rt::b(B::frozenset, &[rt::k(K + 148).clone()], &[])?);
    rt::gset(n::G_THEY_HAVE_THE_TIME, rt::pattern(rt::k(K + 149), &V::Int(2))?);
    rt::gset(n::G_A_REMAINDER, rt::pattern(rt::k(K + 150 /* \\b(?:left|to go|remaining|to run)\\b */), &V::Int(2))?);
    rt::gset(n::G_THEY_HAVE_IT, rt::pattern(rt::k(K + 151 /* \\b(?:have|has|had|got|left|spare|need|needs|gives? me)\\b */), &V::Int(2))?);
    rt::gset(n::G_A_LIMIT_ON_A_LENGTH, rt::k(K + 152).clone());
    rt::gset(n::G_A_WHAT_IS_LEFT, rt::k(K + 153).clone());
    rt::gset(n::G__a_length_they_have_bounded, rt::def(&SIG__a_length_they_have_bounded, vec![], self::_a_length_they_have_bounded));
    rt::gset(n::G__a_bound_not_a_budget, rt::def(&SIG__a_bound_not_a_budget, vec![], self::_a_bound_not_a_budget));
    rt::gset(n::G__the_turn_above, rt::def(&SIG__the_turn_above, vec![], self::_the_turn_above));
    rt::gset(n::G_A_CHANGE_SAID, rt::pattern(rt::k(K + 154), &V::Int(0))?);
    rt::gset(n::G_A_CHANGE_IS_THIS_SMALL, V::Float(20.0));
    rt::gset(n::G_I_WEIGH, rt::pattern(rt::k(K + 155 /* \\bi (?:weigh|weighed|weighs)\\b|\\bive (?:weighed|put)\\b */), &V::Int(0))?);
    rt::gset(n::G__the_change_is_the_line, rt::def(&SIG__the_change_is_the_line, vec![], self::_the_change_is_the_line));
    rt::gset(n::G__a_weight_they_mean_themselves, rt::def(&SIG__a_weight_they_mean_themselves, vec![V::Undef, rt::k(K + 2 /*  */).clone()], self::_a_weight_they_mean_themselves));
    rt::gset(n::G_SOMETHING_WEIGHED, rt::pattern(rt::k(K + 156), &V::Int(0))?);
    rt::gset(n::G__a_thing_was_named, rt::def(&SIG__a_thing_was_named, vec![V::Undef, rt::k(K + 2 /*  */).clone()], self::_a_thing_was_named));
    rt::gset(n::G__a_span_they_are_in, rt::def(&SIG__a_span_they_are_in, vec![], self::_a_span_they_are_in));
    rt::gset(n::G_A_COUNT_ASKED_FOR, rt::pattern(rt::k(K + 157 /* \\bhow many\\s+([a-z]+) */), &V::Int(0))?);
    rt::gset(n::G_A_WAY_OF_PAYING, rt::pattern(rt::k(K + 158), &V::Int(0))?);
    rt::gset(n::G__a_count_the_question_asked_for, rt::def(&SIG__a_count_the_question_asked_for, vec![], self::_a_count_the_question_asked_for));
    rt::gset(n::G__a_fact_about_a_length, rt::def(&SIG__a_fact_about_a_length, vec![], self::_a_fact_about_a_length));
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![], self::reply_for));
    rt::gset(n::G_THEIR_THING, rt::pattern(rt::k(K + 159 /* \\b(?:my|our|the|his|her|their)\\s+([a-z][a-z'-]{2,}) */), &V::Int(0))?);
    rt::gset(n::G_NOT_A_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 160))?], &[])?);
    rt::gset(n::G_the_thing_they_pay_for, rt::def(&SIG_the_thing_they_pay_for, vec![], self::the_thing_they_pay_for));
    rt::gset(n::G_the_rate_they_asked_about, rt::def(&SIG_the_rate_they_asked_about, vec![V::Undef, V::None], self::the_rate_they_asked_about));
    rt::gset(n::G__without_a_pointing_tail, rt::def(&SIG__without_a_pointing_tail, vec![], self::_without_a_pointing_tail));
    rt::gset(n::G__without_a_hedge, rt::def(&SIG__without_a_hedge, vec![], self::_without_a_hedge));
    rt::gset(n::G_THE_HOUSEHOLD, rt::k(K + 161).clone());
    rt::gset(n::G__without_the_household, rt::def(&SIG__without_the_household, vec![], self::_without_the_household));
    rt::gset(n::G_TAKE, rt::k(K + 162).clone());
    rt::gset(n::G__a_take_without_home, rt::def(&SIG__a_take_without_home, vec![], self::_a_take_without_home));
    rt::gset(n::G__without_a_remark, rt::def(&SIG__without_a_remark, vec![], self::_without_a_remark));
    rt::gset(n::G__in_a_conversation, rt::def(&SIG__in_a_conversation, vec![], self::_in_a_conversation));
    rt::gset(n::G_A_STRETCH_THAT_IS_NOT_SHORT, V::Int(120));
    rt::gset(n::G__not_short, rt::def(&SIG__not_short, vec![], self::_not_short));
    rt::gset(n::G__without_a_question, rt::def(&SIG__without_a_question, vec![], self::_without_a_question));
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G__say, rt::def(&SIG__say, vec![V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, V::None], self::_say));
    rt::gset(n::G_A_RANGE_WITH_A_UNIT, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 163 /* \\b(?P<lo>\\d{1,4}(?:\\.\\d+)?| */), &rt::method(rt::k(K + 71 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_NUMBERS, "NUMBERS")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?)?, rt::k(K + 164 /* )\\s*(?:to|and|-|\\u2013|or)\\s*(?P<hi>\\d{1,4}(?:\\.\\d+)?| */))?, &rt::method(rt::k(K + 71 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_NUMBERS, "NUMBERS")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?)?, rt::k(K + 165))?, &V::Int(2))?);
    rt::gset(n::G_UNIT_SAID, rt::k(K + 166).clone());
    rt::gset(n::G_UNIT_IS, V::tuple(vec![V::tuple(vec![rt::pattern(rt::k(K + 167 /* glass|litre|liter */), &V::Int(2))?, rt::k(K + 168 /* water */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 169 /* hour */), &V::Int(2))?, rt::k(K + 170 /* sleep */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 171 /* minute|step|session|workout */), &V::Int(2))?, rt::k(K + 172 /* move */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 173 /* portion|serving */), &V::Int(2))?, rt::k(K + 174 /* portion */).clone()])]));
    rt::gset(n::G_A_SINGLE_RULE, rt::pattern(rt::k(K + 175), &V::Int(2))?);
    rt::gset(n::G_A_FIGURE_ALONE, rt::pattern(&rt::add(&rt::add(rt::k(K + 176 /* ^(?:[a-z']+\\s+){0,5}?(?P<num>\\d{1,3}(?:\\.\\d+)?| */), &rt::method(rt::k(K + 71 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_NUMBERS, "NUMBERS")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?)?, rt::k(K + 177 /* )\\s*(?P<what>[a-z']*)\\s*\\.?$ */))?, &V::Int(2))?);
    rt::gset(n::G_ABOUT_A_FIGURE, rt::pattern(rt::k(K + 178), &V::Int(2))?);
    rt::gset(n::G_AN_AGE, rt::pattern(rt::k(K + 179 /* \\b(?:i'?m|im|i am)\\b|\\byears? old\\b|\\bage\\b */), &V::Int(2))?);
    rt::gset(n::G_NOT_A_UNIT_ITSELF, rt::pattern(rt::k(K + 180 /* [£$€]|\\b(?:k|kg|g|mg|ml|cm|mm|miles?|km|inches|feet|foot)\\b */), &V::Int(2))?);
    rt::gset(n::G_FIGURE_BELOW, rt::k(K + 181).clone());
    rt::gset(n::G_FIGURE_INSIDE, rt::k(K + 182).clone());
    rt::gset(n::G_FIGURE_ABOVE, rt::k(K + 183).clone());
    rt::gset(n::G_STEPS, rt::k(K + 184).clone());
    rt::gset(n::G_A_STEP_EITHER_WAY, rt::k(K + 185).clone());
    rt::gset(n::G_PERIOD_NAMED, rt::k(K + 186).clone());
    rt::gset(n::G_TEN_TIMES, V::Int(10));
    rt::gset(n::G__the_unit_of_one, rt::def(&SIG__the_unit_of_one, vec![], self::_the_unit_of_one));
    rt::gset(n::G__the_answer_range, rt::def(&SIG__the_answer_range, vec![], self::_the_answer_range));
    rt::gset(n::G__the_rule_said, rt::def(&SIG__the_rule_said, vec![], self::_the_rule_said));
    rt::gset(n::G__the_family, rt::def(&SIG__the_family, vec![], self::_the_family));
    rt::gset(n::G_the_figure_against_the_answer, rt::def(&SIG_the_figure_against_the_answer, vec![], self::the_figure_against_the_answer));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    init_1()?;
    Ok(())
}
