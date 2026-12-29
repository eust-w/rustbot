//! Generated from `bot/compose/reading.py` by tools/py2rs.py.
//!
//! A number offered into a thread the bot has just answered.
//!
//! People answer the bot's advice with the reading they are looking at: "i think my boiler pressure
//! is low" gets "top the pressure up to between 1 and 1.5 bar", and the next line is "the gauge says
//! 0.5". Main said that line back ("Got it - the gauge says 0.5"), which repeats it and tells no one
//! anything: the person is holding a number and wants to know whether it is the number.
//!
//! The answer they are asking about is usually in the bot's own last line, because knowledge entries
//! state the range somewhere in it ("between 1 and 1.5 bar", "between 0 and 5C", "16-18C"). So this
//! reads the number, reads the range out of the answer just given, and says which way it is off,
//! with the step the answer already gave. It answers only a line that is nothing but a reading and
//! that follows a knowledge answer which really states a range - everything else goes to the modules
//! that know better.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 81;
const K: u32 = 7080;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 8476;
    pub const G__topics: u32 = 8477;
    pub const G__verdict: u32 = 8478;
    pub const G_NUMBER: u32 = 8479;
    pub const G_UNIT: u32 = 8480;
    pub const G_RANGE: u32 = 8481;
    pub const G_MEASURED: u32 = 8482;
    pub const G_CARRIED: u32 = 8483;
    pub const G_QUESTION: u32 = 8484;
    pub const G__number: u32 = 8485;
    pub const G__range: u32 = 8486;
    pub const G__say: u32 = 8487;
    pub const G__unit: u32 = 8488;
    pub const G_NUMBER_WORDS: u32 = 8489;
    pub const G_WORD_NUMBERS: u32 = 8490;
    pub const G_WORD_RANGE: u32 = 8491;
    pub const G__word_number: u32 = 8492;
    pub const G_PLURALS: u32 = 8493;
    pub const G__plural: u32 = 8494;
    pub const G_STOP_AFTER: u32 = 8495;
    pub const G__usual_unit: u32 = 8496;
    pub const G__add_measured: u32 = 8497;
    pub const G__same_measure: u32 = 8498;
    pub const G__where: u32 = 8499;
    pub const G__step: u32 = 8500;
    pub const G_SHORT: u32 = 8501;
    pub const G__said: u32 = 8502;
    pub const G_AN_AGE: u32 = 8503;
    pub const G_LEADING: u32 = 8504;
    pub const G_ASKS: u32 = 8505;
    pub const G_SUBJECTS: u32 = 8506;
    pub const G_MONEY_DOUBTS: u32 = 8507;
    pub const G_QUANTITY_WORDS: u32 = 8508;
    pub const G_TIME_DOUBT: u32 = 8509;
    pub const G_DOUBT_WORDS: u32 = 8510;
    pub const G_BARE_DOUBTS: u32 = 8511;
    pub const G_WORD_ALIAS: u32 = 8512;
    pub const G_TAILS: u32 = 8513;
    pub const G_TAG_ASK: u32 = 8514;
    pub const G_FOR_THE_THING: u32 = 8515;
    pub const G_FOR_THE_ARTICLE: u32 = 8516;
    pub const G_POINTING_AT_SOMETHING: u32 = 8517;
    pub const G_POINTING_ONE: u32 = 8518;
    pub const G_FIGURE: u32 = 8519;
    pub const G_DOUBT_UNITS: u32 = 8520;
    pub const G_PLACES_A_FIGURE: u32 = 8521;
    pub const G_A_GAUGE_UNIT: u32 = 8522;
    pub const G_PER_UNIT: u32 = 8523;
    pub const G_DOUBT_UNIT: u32 = 8524;
    pub const G_UNIT_ALIAS: u32 = 8525;
    pub const G_MONEY_WORDS: u32 = 8526;
    pub const G_MONEY_RANGE: u32 = 8527;
    pub const G_YEAR: u32 = 8528;
    pub const G_NEXT_YEAR: u32 = 8529;
    pub const G__the_figure_in_the_doubt: u32 = 8530;
    pub const G__doubt: u32 = 8531;
    pub const G__doubt_ranges: u32 = 8532;
    pub const G_AN_AGE_AFTER: u32 = 8533;
    pub const G__an_age: u32 = 8534;
    pub const G__money: u32 = 8535;
    pub const G_TOO_MUCH_WORDS: u32 = 8536;
    pub const G_ABOUT_RIGHT: u32 = 8537;
    pub const G_NOT_TOO_LITTLE: u32 = 8538;
    pub const G_NOT_TOO_MUCH: u32 = 8539;
    pub const G_ON_THE_HIGH_SIDE: u32 = 8540;
    pub const G_NOT_TOO_LONG: u32 = 8541;
    pub const G_NOT_TOO_LONG_INSIDE: u32 = 8542;
    pub const G_NOT_TOO_SHORT: u32 = 8543;
    pub const G_ON_THE_LONG_SIDE: u32 = 8544;
    pub const G_ON_THE_SHORT_SIDE: u32 = 8545;
    pub const G_ABOVE_THE_USUAL: u32 = 8546;
    pub const G_ENOUGH: u32 = 8547;
    pub const G_ON_THE_LOW_SIDE: u32 = 8548;
    pub const G_THE_LOW_SIDE_FOUND: u32 = 8549;
    pub const G_UNDER_THE_USUAL: u32 = 8550;
    pub const G_MORE_THAN_ENOUGH: u32 = 8551;
    pub const G__SAME_JOB: u32 = 8552;
    pub const G__A_RATE: u32 = 8553;
    pub const G__SAYS_NOTHING_ABOUT_THE_TIER: u32 = 8554;
    pub const G__they_named_the_tier: u32 = 8555;
    pub const G__the_range_for: u32 = 8556;
    pub const G__the_person_words: u32 = 8557;
    pub const G__the_span: u32 = 8558;
    pub const G_TOO_LITTLE_WORDS: u32 = 8559;
    pub const G__the_side_asked: u32 = 8560;
    pub const G__the_side_decides: u32 = 8561;
    pub const G__judged: u32 = 8562;
    pub const G__BUYS: u32 = 8563;
    pub const G__ASIDE_ENDS: u32 = 8564;
    pub const G__the_band_aside: u32 = 8565;
    pub const G__with_the_aside: u32 = 8566;
    pub const G_LOOK_BACK: u32 = 8567;
    pub const G_SAME_LEAGUE: u32 = 8568;
    pub const G_DAYS_IN: u32 = 8569;
    pub const G__in_the_unit: u32 = 8570;
    pub const G__a_stretch_of_time: u32 = 8571;
    pub const G_THE_USUAL_NO: u32 = 8572;
    pub const G__the_usual_is_the_answer: u32 = 8573;
    pub const G_A_WORD_FIGURE: u32 = 8574;
    pub const G_WORD_FIGURE_COUNTS: u32 = 8575;
    pub const G__a_word_figure: u32 = 8576;
    pub const G__the_last_figure_in: u32 = 8577;
    pub const G__in_the_same_league: u32 = 8578;
    pub const G__answer_before: u32 = 8579;
    pub const G__figure_since: u32 = 8580;
    pub const G_A_CLOCK_TIME_BEFORE: u32 = 8581;
    pub const G_A_CLOCK_TIME_AFTER: u32 = 8582;
    pub const G__a_clock_time: u32 = 8583;
    pub const G__the_figure_in: u32 = 8584;
    pub const G_ASKS_FOR_A_PRICE: u32 = 8585;
    pub const G_ASKS_FOR_A_FIGURE: u32 = 8586;
    pub const G_NO_PRICE_SAID: u32 = 8587;
    pub const G_A_LONE_PRICE: u32 = 8588;
    pub const G_THE_PRICE_IT_GAVE: u32 = 8589;
    pub const G__a_lone_price: u32 = 8590;
    pub const G_A_RANGE_THAT_IS_NOT_A_PRICE: u32 = 8591;
    pub const G_UNIT_WORDS: u32 = 8592;
    pub const G_THE_RANGE_ITSELF: u32 = 8593;
    pub const G_BELOW_THE_RANGE: u32 = 8594;
    pub const G_ABOVE_THE_RANGE: u32 = 8595;
    pub const G_SAID_LOW: u32 = 8596;
    pub const G_SAID_HIGH: u32 = 8597;
    pub const G_asks_for_the_figure: u32 = 8598;
    pub const G__doubt_and_answer: u32 = 8599;
    pub const G__the_answer_is_about: u32 = 8600;
    pub const G__only_says_that: u32 = 8601;
    pub const G__the_usuals: u32 = 8602;
    pub const G__the_opening_sentence: u32 = 8603;
    pub const G_RIGHT_FOR_THE_THING: u32 = 8604;
    pub const G_HIGH_FOR_THE_THING: u32 = 8605;
    pub const G_LOW_FOR_THE_THING: u32 = 8606;
    pub const G_ENOUGH_FOR_THE_THING: u32 = 8607;
    pub const G_SHORT_FOR_THE_THING: u32 = 8608;
    pub const G_THE_LOW_SIDE_FOUND_FOR_THE_THING: u32 = 8609;
    pub const G__judged_on_its_subject: u32 = 8610;
    pub const G__POINTS_AT_IT: u32 = 8611;
    pub const G__the_thing_the_chat_is_on: u32 = 8612;
    pub const G__the_doubt_with_its_thing: u32 = 8613;
    pub const G__its_own_subject_judges_it: u32 = 8614;
    pub const G__a_card_answers: u32 = 8615;
    pub const G_judges_a_figure: u32 = 8616;
    pub const G_judges_the_figure_on_the_table: u32 = 8617;
    pub const G_A_RATE_OF_THEIRS: u32 = 8618;
    pub const G__a_rate_of_theirs: u32 = 8619;
    pub const G__the_verdict_for_the_table: u32 = 8620;
    pub const G__the_price_verdict: u32 = 8621;
    pub const G__the_store_found_it_outside: u32 = 8622;
    pub const G_reply_to_a_doubt: u32 = 8623;
    pub const G__the_answer_about_this_figure: u32 = 8624;
    pub const G_THEIR_FIGURE: u32 = 8625;
    pub const G_THEIR_NUMBER: u32 = 8626;
    pub const G_A_BILL: u32 = 8627;
    pub const G_A_PERIOD: u32 = 8628;
    pub const G_A_MONEY_PHRASE: u32 = 8629;
    pub const G_A_STRETCH: u32 = 8630;
    pub const G_A_DISTANCE: u32 = 8631;
    pub const G__figure_words: u32 = 8632;
    pub const G_A_PRICE_NEXT_TO: u32 = 8633;
    pub const G_A_JOURNEY_IS_TIME: u32 = 8634;
    pub const G_A_STRETCH_OF_TIME: u32 = 8635;
    pub const G_THE_REST_IS_UNSURE: u32 = 8636;
    pub const G_A_PRICE_VERB: u32 = 8637;
    pub const G__their_figure: u32 = 8638;
    pub const G_A_MONEY_WORD: u32 = 8639;
    pub const G_BARE_CEILING: u32 = 8640;
    pub const G_A_CEILING: u32 = 8641;
    pub const G_ALREADY_JUDGED: u32 = 8642;
    pub const G__already_judged: u32 = 8643;
    pub const G__a_bare_doubt: u32 = 8644;
    pub const G_reply_to_a_bare_doubt: u32 = 8645;
    pub const G_reply_for: u32 = 8646;
    pub const G_INSIDE: u32 = 8647;
    pub const G_pick_inside: u32 = 8648;
    pub const G__figure_of_the_answer: u32 = 8649;
}


/// (value, unit) for a line that is nothing but a reading, or None.
pub fn _number(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    let mut v_unit = V::Undef;
    if rt::truthy(&rt::method(&rt::g(n::G_QUESTION), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    v_found = rt::method(&rt::g(n::G_NUMBER), "findall", &[v_clean.clone()], &[])?;
    if !rt::eq(&V::int(rt::len(&v_found)?), &V::Int(1)) {
        return Ok(V::None);
    }
    v_words = rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), v_clean.clone()], &[])?;
    if !rt::truthy(&v_words) {
        return Ok(V::None);
    }
    'l2: for x1 in rt::iter(&v_words)? {
        v_word = x1;
        if !rt::contains(&rt::g(n::G_CARRIED), &v_word)? {
            return Ok(V::None);
        }
    }
    v_unit = rt::method(&rt::g(n::G_UNIT), "search", &[v_clean.clone()], &[])?;
    return Ok(V::tuple(vec![rt::b(B::float, &[rt::index(&v_found, &V::Int(0))?], &[])?, if rt::truthy(&v_unit) { rt::method(&v_unit, "group", &[V::Int(1)], &[])? } else { rt::k(K + 1 /*  */).clone() }]));
}
static SIG__number: rt::Sig = rt::Sig { name: "_number", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// (low, high, unit) for the first measured range in the answer, or None.
pub fn _range(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_low = V::Undef;
    let mut v_high = V::Undef;
    let mut v_unit = V::Undef;
    'l5: for x3 in rt::iter(&rt::method(&rt::g(n::G_RANGE), "finditer", &[rt::str(&{ let o4 = v_said.clone(); if rt::truthy(&o4) { o4 } else { rt::k(K + 1 /*  */).clone() } })], &[])?)? {
        v_found = x3;
        let p6_0 = rt::method(&v_found, "group", &[V::Int(1)], &[])?;
        let p6_1 = rt::method(&v_found, "group", &[V::Int(2)], &[])?;
        let p6_2 = rt::lower(&{ let o7 = rt::method(&v_found, "group", &[V::Int(3)], &[])?; if rt::truthy(&o7) { o7 } else { rt::k(K + 1 /*  */).clone() } })?;
        v_low = p6_0;
        v_high = p6_1;
        v_unit = p6_2;
        if rt::contains(&rt::g(n::G_MEASURED), &v_unit)? {
            let p8_0 = rt::b(B::float, &[v_low.clone()], &[])?;
            let p8_1 = rt::b(B::float, &[v_high.clone()], &[])?;
            v_low = p8_0;
            v_high = p8_1;
            if rt::eq(&v_low, &v_high) {
                continue 'l5;
            }
            return Ok(if rt::lt(&v_low, &v_high)? { V::tuple(vec![v_low.clone(), v_high.clone(), v_unit.clone()]) } else { V::tuple(vec![v_high.clone(), v_low.clone(), v_unit.clone()]) });
        }
    }
    return Ok(V::None);
}
static SIG__range: rt::Sig = rt::Sig { name: "_range", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// A number as a person writes it: 0.5 stays 0.5, 1.0 is 1.
pub fn _say(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    return Ok(rt::rem(rt::k(K + 2 /* %g */), &v_value)?);
}
static SIG__say: rt::Sig = rt::Sig { name: "_say", params: &["value"], positional: 1, vararg: false, kwarg: false };

/// The unit as it is written: "1 to 1.5 bar", "0 to 5C".
pub fn _unit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_unit = a[0].clone();
    if !rt::truthy(&v_unit) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if rt::contains(rt::k(K + 3), &v_unit)? {
        return Ok(rt::k(K + 4 /* C */).clone());
    }
    if rt::eq_str(&v_unit, "f") {
        return Ok(rt::k(K + 6 /* F */).clone());
    }
    if rt::contains(rt::k(K + 7), &v_unit)? {
        return Ok(rt::k(K + 8 /*  degrees */).clone());
    }
    return Ok(rt::add(rt::k(K + 9 /*   */), &v_unit)?);
}
static SIG__unit: rt::Sig = rt::Sig { name: "_unit", params: &["unit"], positional: 1, vararg: false, kwarg: false };

/// A count the answer wrote in words, or None.
pub fn _word_number(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o9 = v_word.clone(); if rt::truthy(&o9) { o9 } else { rt::k(K + 1 /*  */).clone() } }))?;
    return Ok(if rt::contains(&rt::g(n::G_NUMBER_WORDS), &v_text)? { rt::b(B::float, &[rt::index(&rt::g(n::G_NUMBER_WORDS), &v_text)?], &[])? } else { V::None });
}
static SIG__word_number: rt::Sig = rt::Sig { name: "_word_number", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The unit as a range of that many of it is written.
pub fn _plural(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_unit = a[0].clone();
    let mut v_high = a[1].clone();
    if (rt::is_none(&v_high) || rt::le(&v_high, &V::Int(1))?) {
        return Ok(v_unit.clone());
    }
    return Ok(rt::method(&rt::g(n::G_PLURALS), "get", &[v_unit.clone(), v_unit.clone()], &[])?);
}
static SIG__plural: rt::Sig = rt::Sig { name: "_plural", params: &["unit", "high"], positional: 2, vararg: false, kwarg: false };

/// The one measurement the answer keeps using, for a range it wrote without one.
///
/// Only a unit the answer has already used counts (`before` is where the range sits). A unit that
/// first appears after the range may belong to another figure: "two to five, an hour of good
/// programmes a day" is a range of ages, and borrowing the "an hour" that follows it made it "2
/// to 5 hours" of screen time.
pub fn _usual_unit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_before = a[1].clone();
    let mut v_counts = V::Undef;
    let mut v_found = V::Undef;
    let mut v_unit = V::Undef;
    v_counts = V::dict(rt::Dict::default());
    'l13: for x11 in rt::iter(&rt::b(B::re_finditer, &[rt::add(rt::k(K + 10 /* \\b */), &rt::getattr(&rt::g(n::G_DOUBT_UNIT), "pattern")?)?, rt::lower(&rt::str(&{ let o12 = v_text.clone(); if rt::truthy(&o12) { o12 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)? {
        v_found = x11;
        if (!rt::is_none(&v_before) && rt::gt(&rt::method(&v_found, "start", &[], &[])?, &v_before)?) {
            continue 'l13;
        }
        v_unit = rt::method(&rt::g(n::G_UNIT_ALIAS), "get", &[rt::method(&v_found, "group", &[V::Int(1)], &[])?, rt::method(&v_found, "group", &[V::Int(1)], &[])?], &[])?;
        if (rt::truthy(&v_unit) && !rt::contains(&rt::g(n::G_MONEY_WORDS), &v_unit)?) {
            let w14 = rt::add(&rt::method(&v_counts, "get", &[v_unit.clone(), V::Int(0)], &[])?, &V::Int(1))?;
            rt::set_index(&v_counts, &v_unit, w14)?;
        }
    }
    if !rt::truthy(&v_counts) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    return Ok(rt::b(B::max, &[v_counts.clone()], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["unit"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_counts = v_counts.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_unit = a[0].clone();
    Ok(rt::index(&v_counts, &v_unit)?)
}) })])?);
}
static SIG__usual_unit: rt::Sig = rt::Sig { name: "_usual_unit", params: &["text", "before"], positional: 2, vararg: false, kwarg: false };

/// Add one measured span, taking the answer's own unit when the range did not name one.
pub fn _add_measured(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_spans = a[0].clone();
    let mut v_low = a[1].clone();
    let mut v_high = a[2].clone();
    let mut v_unit = a[3].clone();
    let mut v_usual = a[4].clone();
    let mut v_at = a[5].clone();
    let mut v_matched = a[6].clone();
    let mut v_span = V::Undef;
    if (rt::is_none(&v_low) || rt::is_none(&v_high)) {
        return Ok(V::None);
    }
    if !rt::contains(&rt::g(n::G_DOUBT_UNITS), &v_unit)? {
        v_unit = if rt::contains(&rt::g(n::G_DOUBT_UNITS), &v_usual)? { v_usual.clone() } else { rt::k(K + 1 /*  */).clone() };
    }
    if !rt::truthy(&v_unit) {
        return Ok(V::None);
    }
    if rt::eq(&v_low, &v_high) {
        return Ok(V::None);
    }
    let p15_0 = rt::b(B::min, &[v_low.clone(), v_high.clone()], &[])?;
    let p15_1 = rt::b(B::max, &[v_low.clone(), v_high.clone()], &[])?;
    v_low = p15_0;
    v_high = p15_1;
    v_span = { let mut d16 = rt::Dict::default();
rt::dict_put(&mut d16, rt::k(K + 11 /* low */).clone(), v_low.clone())?;
rt::dict_put(&mut d16, rt::k(K + 12 /* high */).clone(), v_high.clone())?;
rt::dict_put(&mut d16, rt::k(K + 13 /* mark */).clone(), rt::k(K + 1 /*  */).clone())?;
rt::dict_put(&mut d16, rt::k(K + 14 /* money */).clone(), V::Bool(false))?;
rt::dict_put(&mut d16, rt::k(K + 15 /* unit */).clone(), v_unit.clone())?;
rt::dict_put(&mut d16, rt::k(K + 16 /* text */).clone(), rt::rem(rt::k(K + 17 /* %s to %s%s */), &V::tuple(vec![self::_say(&[v_low.clone()])?, self::_say(&[v_high.clone()])?, self::_unit(&[self::_plural(&[v_unit.clone(), v_high.clone()])?])?]))?)?;
V::dict(d16) };
    if !rt::is_none(&v_at) {
        let w17 = v_at.clone();
        rt::set_index(&v_span, rt::k(K + 18 /* at */), w17)?;
        let w18 = if rt::truthy(&v_matched) { rt::add(&v_at, &V::int(rt::len(&v_matched)?))? } else { v_at.clone() };
        rt::set_index(&v_span, rt::k(K + 19 /* end */), w18)?;
    }
    let _ = rt::method(&v_spans, "append", &[v_span.clone()], &[])?;
    Ok(V::None)
}
static SIG__add_measured: rt::Sig = rt::Sig { name: "_add_measured", params: &["spans", "low", "high", "unit", "usual", "at", "matched"], positional: 7, vararg: false, kwarg: false };

/// True when two unit words measure the same thing (a bar is a bar, a degree is a degree).
pub fn _same_measure(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_left = a[0].clone();
    let mut v_right = a[1].clone();
    let mut v_warm = V::Undef;
    let mut v_cold = V::Undef;
    let mut v_span = V::Undef;
    let mut v_group = V::Undef;
    v_warm = rt::b(B::frozenset, &[rt::k(K + 20).clone()], &[])?;
    v_cold = rt::b(B::frozenset, &[rt::k(K + 21).clone()], &[])?;
    v_span = rt::b(B::frozenset, &[rt::k(K + 7).clone()], &[])?;
    'l20: for x19 in rt::iter(&V::tuple(vec![v_warm.clone(), v_cold.clone(), v_span.clone()]))? {
        v_group = x19;
        if (rt::contains(&v_group, &v_left)? && rt::contains(&v_group, &v_right)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(rt::eq(&rt::slice(&v_left, &V::None, &V::Int(3), &V::None)?, &rt::slice(&v_right, &V::None, &V::Int(3), &V::None)?)));
}
static SIG__same_measure: rt::Sig = rt::Sig { name: "_same_measure", params: &["left", "right"], positional: 2, vararg: false, kwarg: false };

/// Which side of the range the reading is on.
pub fn _where(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_low = a[1].clone();
    let mut v_high = a[2].clone();
    let mut v_unit = a[3].clone();
    if rt::lt(&v_value, &v_low)? {
        return Ok(rt::k(K + 22 /* below */).clone());
    }
    if rt::gt(&v_value, &v_high)? {
        return Ok(rt::k(K + 23 /* above */).clone());
    }
    return Ok(rt::k(K + 24 /* inside */).clone());
}
static SIG__where: rt::Sig = rt::Sig { name: "_where", params: &["value", "low", "high", "unit"], positional: 4, vararg: false, kwarg: false };

/// The first thing the answer told them to do, in the answer's own words.
pub fn _step(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let r21: Result<(), rt::Exc> = 't21: {
        return Ok(rt::tr!('t21, crate::compose::verdict::_step(&[v_said.clone()])));
        Ok(())
    };
    if let Err(e21) = r21 {
        {
            return Ok(V::None);
        }
    }
    unreachable!();
}
static SIG__step: rt::Sig = rt::Sig { name: "_step", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The answer this reading is about: the entry answer the line points at, or the last one.
pub fn _said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_clean = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_said = V::Undef;
    let mut v_record = V::Undef;
    let mut v_kept = V::Undef;
    v_text = crate::memory::topics::entry_answer(&[v_memory.clone(), v_clean.clone()])?;
    if rt::truthy(&v_text) {
        return Ok(rt::str(&v_text));
    }
    v_turns = rt::get(&v_memory, rt::k(K + 25 /* turns */))?;
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_last = if rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict]) { rt::index(&v_turns, &V::Int(-1))? } else { V::dict(rt::Dict::default()) };
    if !rt::eq_str(&rt::get(&v_last, rt::k(K + 27 /* module */))?, "answers") {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if rt::gt(&V::int(rt::len(&rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), v_clean.clone()], &[])?)?), &rt::g(n::G_SHORT))? {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_said = rt::str(&{ let o23 = rt::get(&v_last, rt::k(K + 28 /* bot */))?; if rt::truthy(&o23) { o23 } else { rt::k(K + 1 /*  */).clone() } });
    v_record = { let o25 = rt::get(&v_memory, rt::k(K + 29 /* entry_answer */))?; if rt::truthy(&o25) { o25 } else { V::dict(rt::Dict::default()) } };
    v_kept = rt::str(&{ let o26 = rt::get(&{ let o28 = v_record.clone(); if rt::truthy(&o28) { o28 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 16 /* text */))?; if rt::truthy(&o26) { o26 } else { rt::k(K + 1 /*  */).clone() } });
    if (rt::truthy(&v_kept) && !rt::contains(&rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::lower(&v_said)?)?], &[])?, &rt::method(rt::k(K + 9 /*   */), "join", &[rt::slice(&rt::split(&rt::lower(&v_kept)?)?, &V::None, &V::Int(6), &V::None)?], &[])?)?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    return Ok(v_said.clone());
}
static SIG__said: rt::Sig = rt::Sig { name: "_said", params: &["memory", "clean"], positional: 2, vararg: false, kwarg: false };

/// (value, money, unit, rest) for a figure and its unit at the front of a doubt, if any.
///
/// "12 a lot", "£2,400 too much", "1.5 bar about right", "8000 steps enough".
pub fn _the_figure_in_the_doubt(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_rest = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_value = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_rate = V::Undef;
    let mut v_measured = V::Undef;
    let mut v_money = V::Undef;
    v_found = rt::method(&rt::g(n::G_FIGURE), "match", &[v_rest.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::tuple(vec![V::None, V::Bool(false), rt::k(K + 1 /*  */).clone(), v_rest.clone(), V::Bool(false)]));
    }
    v_value = rt::b(B::float, &[rt::method(&rt::method(&v_found, "group", &[rt::k(K + 30 /* number */).clone()], &[])?, "replace", &[rt::k(K + 31 /* , */).clone(), rt::k(K + 1 /*  */).clone()], &[])?], &[])?;
    v_rest = rt::strip(&rt::slice(&v_rest, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?)?;
    v_unit = rt::k(K + 1 /*  */).clone();
    v_rate = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_PER_UNIT), "match", &[v_rest.clone()], &[])?));
    if rt::truthy(&v_rate) {
        v_rest = rt::strip(&rt::slice(&v_rest, &rt::method(&rt::method(&rt::g(n::G_PER_UNIT), "match", &[v_rest.clone()], &[])?, "end", &[], &[])?, &V::None, &V::None)?)?;
    }
    v_measured = rt::method(&rt::g(n::G_DOUBT_UNIT), "match", &[v_rest.clone()], &[])?;
    if rt::truthy(&v_measured) {
        v_unit = rt::lower(&rt::method(&v_measured, "group", &[V::Int(1)], &[])?)?;
        v_unit = rt::method(&rt::g(n::G_UNIT_ALIAS), "get", &[v_unit.clone(), v_unit.clone()], &[])?;
        v_rest = rt::strip(&rt::slice(&v_rest, &rt::method(&v_measured, "end", &[], &[])?, &V::None, &V::None)?)?;
    }
    v_money = V::Bool(rt::truthy(&rt::method(&v_found, "group", &[rt::k(K + 13 /* mark */).clone()], &[])?));
    if rt::contains(&rt::g(n::G_MONEY_WORDS), &v_unit)? {
        let p29_0 = V::Bool(true);
        let p29_1 = rt::k(K + 1 /*  */).clone();
        let p29_2 = V::Bool(false);
        v_money = p29_0;
        v_unit = p29_1;
        v_rate = p29_2;
    }
    return Ok(V::tuple(vec![v_value.clone(), v_money.clone(), v_unit.clone(), v_rest.clone(), v_rate.clone()]));
}
static SIG__the_figure_in_the_doubt: rt::Sig = rt::Sig { name: "_the_figure_in_the_doubt", params: &["rest"], positional: 1, vararg: false, kwarg: false };

/// The doubt in a line that only asks whether a figure is a lot or enough, else None.
///
/// {"word": "a lot", "value": 2400.0 or None, "money": bool, "unit": "bar" or ""}
pub fn _doubt(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_impression = V::Undef;
    let mut v_turned = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_opinion = V::Undef;
    let mut v_word = V::Undef;
    let mut v_value = V::Undef;
    let mut v_money = V::Undef;
    let mut v_verb = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_stated = V::Undef;
    let mut v_rate = V::Undef;
    let mut v_changed = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_for_thing = V::Undef;
    let mut v_short_thing = V::Undef;
    v_line = rt::method(&rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o30 = v_text.clone(); if rt::truthy(&o30) { o30 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?, "strip", &[rt::k(K + 32 /*  ?!.,; */).clone()], &[])?;
    v_line = rt::b(B::re_sub, &[rt::k(K + 33).clone(), rt::k(K + 1 /*  */).clone(), v_line.clone()], &[])?;
    v_line = rt::b(B::re_sub, &[rt::k(K + 34 /* ^(?:(?:and|so|but|ok|okay|alright|well|hmm|umm|er)[ ,]+)+ */).clone(), rt::k(K + 1 /*  */).clone(), v_line.clone()], &[])?;
    v_line = rt::method(&rt::method(&rt::g(n::G_TAG_ASK), "sub", &[rt::k(K + 1 /*  */).clone(), v_line.clone()], &[])?, "strip", &[rt::k(K + 32 /*  ?!.,; */).clone()], &[])?;
    v_impression = rt::b(B::re_match, &[rt::k(K + 35).clone(), v_line.clone()], &[])?;
    if rt::truthy(&v_impression) {
        v_line = rt::rem(rt::k(K + 36 /* is %s %s */), &V::tuple(vec![rt::method(&rt::method(&v_impression, "group", &[rt::k(K + 37 /* figure */).clone()], &[])?, "replace", &[rt::k(K + 9 /*   */).clone(), rt::k(K + 1 /*  */).clone()], &[])?, rt::strip(&rt::method(&v_impression, "group", &[rt::k(K + 38 /* rest */).clone()], &[])?)?]))?;
    }
    v_turned = rt::b(B::re_match, &[rt::k(K + 39).clone(), v_line.clone()], &[])?;
    if rt::truthy(&v_turned) {
        v_thing = rt::strip(&{ let o31 = rt::method(&v_turned, "group", &[rt::k(K + 40 /* thing */).clone()], &[])?; if rt::truthy(&o31) { o31 } else { rt::k(K + 1 /*  */).clone() } })?;
        v_line = rt::rem(rt::k(K + 41 /* is %s %s%s */), &V::tuple(vec![rt::method(&rt::method(&v_turned, "group", &[rt::k(K + 37 /* figure */).clone()], &[])?, "replace", &[rt::k(K + 9 /*   */).clone(), rt::k(K + 1 /*  */).clone()], &[])?, rt::method(&v_turned, "group", &[rt::k(K + 42 /* word */).clone()], &[])?, if rt::truthy(&v_thing) { rt::add(rt::k(K + 43 /*  for  */), &v_thing)? } else { rt::k(K + 1 /*  */).clone() }]))?;
    }
    v_opinion = rt::b(B::re_search, &[rt::k(K + 44).clone(), v_line.clone()], &[])?;
    if rt::truthy(&v_opinion) {
        v_word = rt::method(&rt::g(n::G_WORD_ALIAS), "get", &[rt::method(&v_opinion, "group", &[rt::k(K + 42 /* word */).clone()], &[])?, rt::method(&v_opinion, "group", &[rt::k(K + 42 /* word */).clone()], &[])?], &[])?;
        v_value = rt::b(B::float, &[rt::strip(&rt::method(&rt::method(&rt::method(&rt::method(&rt::method(&v_opinion, "group", &[rt::k(K + 37 /* figure */).clone()], &[])?, "replace", &[rt::k(K + 31 /* , */).clone(), rt::k(K + 1 /*  */).clone()], &[])?, "replace", &[rt::k(K + 45 /* £ */).clone(), rt::k(K + 1 /*  */).clone()], &[])?, "replace", &[rt::k(K + 46 /* $ */).clone(), rt::k(K + 1 /*  */).clone()], &[])?, "replace", &[rt::k(K + 47 /* € */).clone(), rt::k(K + 1 /*  */).clone()], &[])?)?], &[])?;
        v_money = V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 48 /* [£$€] */).clone(), rt::method(&v_opinion, "group", &[rt::k(K + 37 /* figure */).clone()], &[])?], &[])?));
        if (rt::contains(&rt::g(n::G_DOUBT_WORDS), &v_word)? && !(!rt::is_none(&v_value) && { let c32_0 = rt::g(n::G_YEAR); let c32_1 = v_value.clone(); rt::le(&c32_0, &c32_1)? && { let c32_2 = rt::g(n::G_NEXT_YEAR); rt::le(&c32_1, &c32_2)? } } && rt::truthy(&rt::rem(&v_value, &V::Int(100))?) && !rt::truthy(&v_money))) {
            return Ok({ let mut d33 = rt::Dict::default();
rt::dict_put(&mut d33, rt::k(K + 42 /* word */).clone(), v_word.clone())?;
rt::dict_put(&mut d33, rt::k(K + 49 /* value */).clone(), v_value.clone())?;
rt::dict_put(&mut d33, rt::k(K + 14 /* money */).clone(), v_money.clone())?;
rt::dict_put(&mut d33, rt::k(K + 15 /* unit */).clone(), rt::k(K + 1 /*  */).clone())?;
rt::dict_put(&mut d33, rt::k(K + 50 /* subject */).clone(), rt::k(K + 1 /*  */).clone())?;
rt::dict_put(&mut d33, rt::k(K + 51 /* rate */).clone(), V::Bool(false))?;
V::dict(d33) });
        }
    }
    v_verb = rt::b(B::re_match, &[rt::k(K + 52).clone(), v_line.clone()], &[])?;
    if !rt::truthy(&v_verb) {
        v_bare = rt::method(&rt::g(n::G_WORD_ALIAS), "get", &[v_line.clone(), v_line.clone()], &[])?;
        if rt::contains(&rt::g(n::G_BARE_DOUBTS), &v_bare)? {
            return Ok({ let mut d34 = rt::Dict::default();
rt::dict_put(&mut d34, rt::k(K + 42 /* word */).clone(), v_bare.clone())?;
rt::dict_put(&mut d34, rt::k(K + 49 /* value */).clone(), V::None)?;
rt::dict_put(&mut d34, rt::k(K + 14 /* money */).clone(), V::Bool(false))?;
rt::dict_put(&mut d34, rt::k(K + 15 /* unit */).clone(), rt::k(K + 1 /*  */).clone())?;
rt::dict_put(&mut d34, rt::k(K + 50 /* subject */).clone(), rt::k(K + 1 /*  */).clone())?;
rt::dict_put(&mut d34, rt::k(K + 51 /* rate */).clone(), V::Bool(false))?;
V::dict(d34) });
        }
        return Ok(V::None);
    }
    v_rest = rt::strip(&rt::slice(&v_line, &rt::method(&v_verb, "end", &[], &[])?, &V::None, &V::None)?)?;
    let p35_0 = V::None;
    let p35_1 = V::Bool(false);
    let p35_2 = rt::k(K + 1 /*  */).clone();
    v_value = p35_0;
    v_money = p35_1;
    v_unit = p35_2;
    v_stated = V::Bool(rt::contains(rt::k(K + 53), &rt::method(&v_verb, "group", &[V::Int(0)], &[])?)?);
    if (rt::truthy(&v_stated) || rt::truthy(&rt::b(B::re_match, &[rt::k(K + 54 /* (?:that|this|it|there|they|those)\\b */).clone(), v_rest.clone()], &[])?)) {
        v_rest = rt::strip(&rt::b(B::re_sub, &[rt::k(K + 55 /* ^(?:that|this|it|there|they|those)\\b */).clone(), rt::k(K + 1 /*  */).clone(), v_rest.clone()], &[])?)?;
        let w36 = if rt::truthy(&v_stated) { self::_the_figure_in_the_doubt(&[v_rest.clone()])? } else { V::tuple(vec![V::None, V::Bool(false), rt::k(K + 1 /*  */).clone(), v_rest.clone(), V::Bool(false)]) };
        let u36 = rt::unpack(&w36, 5)?;
        v_value = u36[0].clone();
        v_money = u36[1].clone();
        v_unit = u36[2].clone();
        v_rest = u36[3].clone();
        v_rate = u36[4].clone();
    } else {
        let w37 = self::_the_figure_in_the_doubt(&[v_rest.clone()])?;
        let u37 = rt::unpack(&w37, 5)?;
        v_value = u37[0].clone();
        v_money = u37[1].clone();
        v_unit = u37[2].clone();
        v_rest = u37[3].clone();
        v_rate = u37[4].clone();
    }
    v_rest = rt::strip(&rt::b(B::re_sub, &[rt::k(K + 56 /* ^(?:be|being|really|actually|roughly)\\s+ */).clone(), rt::k(K + 1 /*  */).clone(), v_rest.clone()], &[])?)?;
    v_changed = V::Bool(true);
    'l38: loop {
        if !(rt::truthy(&v_changed) && rt::truthy(&v_rest)) { break 'l38; }
        v_changed = V::Bool(false);
        'l40: for x39 in rt::iter(&rt::g(n::G_TAILS))? {
            v_tail = x39;
            if rt::truthy(&rt::method(&v_rest, "endswith", &[rt::add(rt::k(K + 9 /*   */), &v_tail)?], &[])?) {
                v_rest = rt::strip(&rt::slice(&v_rest, &V::None, &rt::neg(&V::int(rt::len(&v_tail)?))?, &V::None)?)?;
                v_changed = V::Bool(true);
            }
        }
    }
    v_subject = rt::k(K + 1 /*  */).clone();
    v_for_thing = rt::method(&rt::g(n::G_FOR_THE_THING), "search", &[v_rest.clone()], &[])?;
    if (rt::truthy(&v_for_thing) && !rt::is_none(&v_value)) {
        v_thing = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::lower(&rt::strip(&rt::method(&v_for_thing, "group", &[rt::k(K + 40 /* thing */).clone()], &[])?)?)?)?], &[])?;
        v_short_thing = rt::method(&rt::g(n::G_FOR_THE_ARTICLE), "sub", &[rt::k(K + 1 /*  */).clone(), v_thing.clone()], &[])?;
        if (!rt::contains(&rt::g(n::G_POINTING_AT_SOMETHING), &v_short_thing)? && !rt::truthy(&rt::method(&rt::g(n::G_POINTING_ONE), "search", &[v_short_thing.clone()], &[])?)) {
            v_subject = v_thing.clone();
        }
        v_rest = rt::strip(&rt::slice(&v_rest, &V::None, &rt::method(&v_for_thing, "start", &[], &[])?, &V::None)?)?;
    }
    v_rest = rt::method(&rt::g(n::G_WORD_ALIAS), "get", &[v_rest.clone(), v_rest.clone()], &[])?;
    if !rt::contains(&rt::g(n::G_DOUBT_WORDS), &v_rest)? {
        return Ok(V::None);
    }
    if (!rt::is_none(&v_value) && { let c41_0 = rt::g(n::G_YEAR); let c41_1 = v_value.clone(); rt::le(&c41_0, &c41_1)? && { let c41_2 = rt::g(n::G_NEXT_YEAR); rt::le(&c41_1, &c41_2)? } } && rt::truthy(&rt::rem(&v_value, &V::Int(100))?) && !rt::truthy(&v_money) && !rt::truthy(&v_unit)) {
        return Ok(V::None);
    }
    return Ok({ let mut d42 = rt::Dict::default();
rt::dict_put(&mut d42, rt::k(K + 42 /* word */).clone(), v_rest.clone())?;
rt::dict_put(&mut d42, rt::k(K + 49 /* value */).clone(), v_value.clone())?;
rt::dict_put(&mut d42, rt::k(K + 14 /* money */).clone(), v_money.clone())?;
rt::dict_put(&mut d42, rt::k(K + 15 /* unit */).clone(), v_unit.clone())?;
rt::dict_put(&mut d42, rt::k(K + 50 /* subject */).clone(), v_subject.clone())?;
rt::dict_put(&mut d42, rt::k(K + 51 /* rate */).clone(), v_rate.clone())?;
V::dict(d42) });
}
static SIG__doubt: rt::Sig = rt::Sig { name: "_doubt", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// (money, measured) spans the answer states, each a dict of its two ends and its own words.
///
/// An answer often holds more than one ("raw chicken keeps 1 to 2 days, cooked chicken 3 days",
/// "£1,800 to £3,000, and £3,000 to £4,500 with the pipework"), so every range is kept and the
/// one the figure falls in is the one it is judged against.
pub fn _doubt_ranges(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_money = V::Undef;
    let mut v_measured = V::Undef;
    let mut v_found = V::Undef;
    let mut v_low = V::Undef;
    let mut v_high = V::Undef;
    let mut v_mark = V::Undef;
    let mut v_unit = V::Undef;
    v_text = rt::str(&{ let o43 = v_said.clone(); if rt::truthy(&o43) { o43 } else { rt::k(K + 1 /*  */).clone() } });
    let p44_0 = V::list(vec![]);
    let p44_1 = V::list(vec![]);
    v_money = p44_0;
    v_measured = p44_1;
    'l46: for x45 in rt::iter(&rt::method(&rt::g(n::G_MONEY_RANGE), "finditer", &[v_text.clone()], &[])?)? {
        v_found = x45;
        if !(rt::truthy(&rt::method(&v_found, "group", &[rt::k(K + 13 /* mark */).clone()], &[])?) || rt::truthy(&rt::method(&v_found, "group", &[rt::k(K + 57 /* mark2 */).clone()], &[])?) || rt::truthy(&rt::method(&v_found, "group", &[rt::k(K + 42 /* word */).clone()], &[])?)) {
            continue 'l46;
        }
        v_low = rt::b(B::float, &[rt::method(&rt::method(&v_found, "group", &[rt::k(K + 11 /* low */).clone()], &[])?, "replace", &[rt::k(K + 31 /* , */).clone(), rt::k(K + 1 /*  */).clone()], &[])?], &[])?;
        v_high = rt::b(B::float, &[rt::method(&rt::method(&v_found, "group", &[rt::k(K + 12 /* high */).clone()], &[])?, "replace", &[rt::k(K + 31 /* , */).clone(), rt::k(K + 1 /*  */).clone()], &[])?], &[])?;
        if rt::eq(&v_low, &v_high) {
            continue 'l46;
        }
        let p47_0 = rt::b(B::min, &[v_low.clone(), v_high.clone()], &[])?;
        let p47_1 = rt::b(B::max, &[v_low.clone(), v_high.clone()], &[])?;
        v_low = p47_0;
        v_high = p47_1;
        v_mark = { let o49 = rt::method(&v_found, "group", &[rt::k(K + 13 /* mark */).clone()], &[])?; if rt::truthy(&o49) { o49 } else { { let o48 = rt::method(&v_found, "group", &[rt::k(K + 57 /* mark2 */).clone()], &[])?; if rt::truthy(&o48) { o48 } else { rt::k(K + 45 /* £ */).clone() } } } };
        let _ = rt::method(&v_money, "append", &[{ let mut d50 = rt::Dict::default();
rt::dict_put(&mut d50, rt::k(K + 11 /* low */).clone(), v_low.clone())?;
rt::dict_put(&mut d50, rt::k(K + 12 /* high */).clone(), v_high.clone())?;
rt::dict_put(&mut d50, rt::k(K + 13 /* mark */).clone(), v_mark.clone())?;
rt::dict_put(&mut d50, rt::k(K + 14 /* money */).clone(), V::Bool(true))?;
rt::dict_put(&mut d50, rt::k(K + 15 /* unit */).clone(), rt::k(K + 1 /*  */).clone())?;
rt::dict_put(&mut d50, rt::k(K + 18 /* at */).clone(), rt::method(&v_found, "start", &[], &[])?)?;
rt::dict_put(&mut d50, rt::k(K + 16 /* text */).clone(), rt::rem(rt::k(K + 58 /* %s to %s */), &V::tuple(vec![self::_money(&[v_low.clone(), v_mark.clone()])?, self::_money(&[v_high.clone(), v_mark.clone()])?]))?)?;
V::dict(d50) }], &[])?;
    }
    'l52: for x51 in rt::iter(&rt::method(&rt::g(n::G_RANGE), "finditer", &[v_text.clone()], &[])?)? {
        v_found = x51;
        v_unit = rt::lower(&{ let o53 = rt::method(&v_found, "group", &[V::Int(3)], &[])?; if rt::truthy(&o53) { o53 } else { rt::k(K + 1 /*  */).clone() } })?;
        if !rt::contains(&rt::g(n::G_DOUBT_UNITS), &v_unit)? {
            continue 'l52;
        }
        v_low = rt::b(B::float, &[rt::method(&rt::method(&v_found, "group", &[V::Int(1)], &[])?, "replace", &[rt::k(K + 31 /* , */).clone(), rt::k(K + 1 /*  */).clone()], &[])?], &[])?;
        v_high = rt::b(B::float, &[rt::method(&rt::method(&v_found, "group", &[V::Int(2)], &[])?, "replace", &[rt::k(K + 31 /* , */).clone(), rt::k(K + 1 /*  */).clone()], &[])?], &[])?;
        if rt::eq(&v_low, &v_high) {
            continue 'l52;
        }
        let p54_0 = rt::b(B::min, &[v_low.clone(), v_high.clone()], &[])?;
        let p54_1 = rt::b(B::max, &[v_low.clone(), v_high.clone()], &[])?;
        v_low = p54_0;
        v_high = p54_1;
        let _ = rt::method(&v_measured, "append", &[{ let mut d55 = rt::Dict::default();
rt::dict_put(&mut d55, rt::k(K + 11 /* low */).clone(), v_low.clone())?;
rt::dict_put(&mut d55, rt::k(K + 12 /* high */).clone(), v_high.clone())?;
rt::dict_put(&mut d55, rt::k(K + 13 /* mark */).clone(), rt::k(K + 1 /*  */).clone())?;
rt::dict_put(&mut d55, rt::k(K + 14 /* money */).clone(), V::Bool(false))?;
rt::dict_put(&mut d55, rt::k(K + 15 /* unit */).clone(), v_unit.clone())?;
rt::dict_put(&mut d55, rt::k(K + 18 /* at */).clone(), rt::method(&v_found, "start", &[], &[])?)?;
rt::dict_put(&mut d55, rt::k(K + 19 /* end */).clone(), rt::method(&v_found, "end", &[], &[])?)?;
rt::dict_put(&mut d55, rt::k(K + 16 /* text */).clone(), rt::rem(rt::k(K + 17 /* %s to %s%s */), &V::tuple(vec![self::_say(&[v_low.clone()])?, self::_say(&[v_high.clone()])?, self::_unit(&[v_unit.clone()])?]))?)?;
V::dict(d55) }], &[])?;
    }
    'l57: for x56 in rt::iter(&rt::method(&rt::g(n::G_WORD_RANGE), "finditer", &[v_text.clone()], &[])?)? {
        v_found = x56;
        let _ = self::_add_measured(&[v_measured.clone(), self::_word_number(&[rt::method(&v_found, "group", &[V::Int(1)], &[])?])?, self::_word_number(&[rt::method(&v_found, "group", &[V::Int(2)], &[])?])?, rt::lower(&{ let o58 = rt::method(&v_found, "group", &[V::Int(3)], &[])?; if rt::truthy(&o58) { o58 } else { rt::k(K + 1 /*  */).clone() } })?, self::_usual_unit(&[v_text.clone(), rt::method(&v_found, "start", &[], &[])?])?, rt::method(&v_found, "start", &[], &[])?, rt::method(&v_found, "group", &[V::Int(0)], &[])?])?;
    }
    v_measured = V::list({ let mut l59: Vec<V> = Vec::new();
    for x60 in rt::iter(&v_measured)? {
    let v_span = x60;
    if !!rt::truthy(&self::_an_age(&[v_text.clone(), v_span.clone()])?) { continue; }
    l59.push(v_span.clone());
    }
l59 });
    let _ = rt::method(&v_measured, "sort", &[], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["span"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_span = a[0].clone();
    Ok(rt::method(&v_span, "get", &[rt::k(K + 18 /* at */).clone(), V::Int(0)], &[])?)
}) })])?;
    return Ok(V::tuple(vec![v_money.clone(), v_measured.clone()]));
}
static SIG__doubt_ranges: rt::Sig = rt::Sig { name: "_doubt_ranges", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// True when the range is somebody's age ("one to three year old"), not a stretch of time.
pub fn _an_age(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_span = a[1].clone();
    let mut v_end = V::Undef;
    v_end = rt::get(&v_span, rt::k(K + 19 /* end */))?;
    if !rt::isa(&v_end, &[B::int]) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_AN_AGE_AFTER), "match", &[rt::slice(&v_text, &v_end, &rt::add(&v_end, &V::Int(24))?, &V::None)?], &[])?)));
}
static SIG__an_age: rt::Sig = rt::Sig { name: "_an_age", params: &["text", "span"], positional: 2, vararg: false, kwarg: false };

/// A price as a person writes it: 2400 is £2,400.
pub fn _money(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_mark = a[1].clone();
    let mut v_body = V::Undef;
    v_body = if rt::truthy(&rt::method(&rt::b(B::float, &[v_value.clone()], &[])?, "is_integer", &[], &[])?) { rt::method(rt::k(K + 59 /* {:,} */), "format", &[rt::b(B::int, &[v_value.clone()], &[])?], &[])? } else { rt::method(rt::k(K + 60 /* {:,.2f} */), "format", &[v_value.clone()], &[])? };
    return Ok(rt::rem(rt::k(K + 61 /* %s%s */), &V::tuple(vec![v_mark.clone(), v_body.clone()]))?);
}
static SIG__money: rt::Sig = rt::Sig { name: "_money", params: &["value", "mark"], positional: 2, vararg: false, kwarg: false };

/// Whether the person's own words name what a later range is for ("in London", "a whole roof").
pub fn _they_named_the_tier(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_qualifier = a[0].clone();
    let mut v_mine = a[1].clone();
    let mut v_spoken = V::Undef;
    let mut v_word = V::Undef;
    if !rt::truthy(&v_mine) {
        return Ok(V::Bool(false));
    }
    v_spoken = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), rt::lower(&rt::str(&v_mine))?], &[])?], &[])?;
    'l63: for x61 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o62 = v_qualifier.clone(); if rt::truthy(&o62) { o62 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)? {
        v_word = x61;
        if (rt::lt(&V::int(rt::len(&v_word)?), &V::Int(3))? || rt::truthy(&rt::method(&v_word, "isdigit", &[], &[])?) || rt::contains(&rt::g(n::G__SAYS_NOTHING_ABOUT_THE_TIER), &v_word)?) {
            continue 'l63;
        }
        if (rt::contains(&v_spoken, &v_word)? || rt::contains(&v_spoken, &rt::method(&v_word, "rstrip", &[rt::k(K + 62 /* s */).clone()], &[])?)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__they_named_the_tier: rt::Sig = rt::Sig { name: "_they_named_the_tier", params: &["qualifier", "mine"], positional: 2, vararg: false, kwarg: false };

/// The range the figure is about among several, or None to keep the answer's leading one.
///
/// An answer often names several prices: some are tiers of the same job ("£1,800 to £3,000, and
/// £3,000 to £4,500 if the pipework has to change") and some are different jobs ("a patch is £150
/// to £400, a flat roof on a garage £1,500 to £3,000, a whole roof £5,000 to £15,000"). A quote
/// that falls in a later *tier* is above the usual, which is the question asked. A quote that
/// falls in a range for another job is about that job: "i got quoted 400 to fix the roof" is the
/// patch, and read against the roofer's £200 to £300 a day it came back "Yes, a bit much".
///
/// A later range that is *dearer* than the one the answer leads with is a special case of the same
/// thing - "£4 to £5.50 in most pubs and £6 to £7.50 in London" - and the answer leads with what
/// most people pay, so it wins the figure only when the person's own words put them in it
/// ("we're in london this weekend, is 7 a lot") or when the leading range is a rate. A £6 pint
/// read against the London price came back "No - £6 to £7.50 is the usual, so you are inside it"
/// for somebody who had said nothing about London.
pub fn _the_range_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_spans = a[1].clone();
    let mut v_said = a[2].clone();
    let mut v_mine = a[3].clone();
    let mut v_text = V::Undef;
    let mut v_apart = V::Undef;
    let mut v_place = V::Undef;
    let mut v_span = V::Undef;
    let mut v_before = V::Undef;
    let mut v_end = V::Undef;
    let mut v_after = V::Undef;
    let mut v_qualifier = V::Undef;
    if (rt::is_none(&v_value) || rt::lt(&V::int(rt::len(&v_spans)?), &V::Int(2))?) {
        return Ok(V::None);
    }
    if { let c64_0 = rt::index(&rt::index(&v_spans, &V::Int(0))?, rt::k(K + 11 /* low */))?; let c64_1 = v_value.clone(); rt::le(&c64_0, &c64_1)? && { let c64_2 = rt::index(&rt::index(&v_spans, &V::Int(0))?, rt::k(K + 12 /* high */))?; rt::le(&c64_1, &c64_2)? } } {
        return Ok(V::None);
    }
    v_text = rt::str(&v_said);
    v_apart = V::list(vec![]);
    'l66: for x65 in rt::iter(&rt::b(B::enumerate, &[rt::slice(&v_spans, &V::Int(1), &V::None, &V::None)?, V::Int(1)], &[])?)? {
        let w67 = x65;
        let u67 = rt::unpack(&w67, 2)?;
        v_place = u67[0].clone();
        v_span = u67[1].clone();
        v_before = rt::slice(&v_text, &rt::add(&rt::index(&rt::index(&v_spans, &rt::sub(&v_place, &V::Int(1))?)?, rt::k(K + 18 /* at */))?, &V::int(rt::len(&rt::index(&rt::index(&v_spans, &rt::sub(&v_place, &V::Int(1))?)?, rt::k(K + 16 /* text */))?)?))?, &rt::index(&v_span, rt::k(K + 18 /* at */))?, &V::None)?;
        v_end = rt::add(&rt::index(&v_span, rt::k(K + 18 /* at */))?, &V::int(rt::len(&rt::index(&v_span, rt::k(K + 16 /* text */))?)?))?;
        v_after = rt::slice(&v_text, &v_end, &if rt::lt(&rt::add(&v_place, &V::Int(1))?, &V::int(rt::len(&v_spans)?))? { rt::index(&rt::index(&v_spans, &rt::add(&v_place, &V::Int(1))?)?, rt::k(K + 18 /* at */))? } else { V::int(rt::len(&v_text)?) }, &V::None)?;
        v_after = rt::index(&rt::b(B::re_split, &[rt::k(K + 63 /* [.;:!?]| - |\\band\\b */).clone(), v_after.clone(), V::Int(1)], &[])?, &V::Int(0))?;
        if !(rt::truthy(&rt::method(&rt::g(n::G__SAME_JOB), "search", &[v_before.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__SAME_JOB), "search", &[v_after.clone()], &[])?)) {
            let _ = rt::method(&v_apart, "append", &[V::tuple(vec![v_span.clone(), rt::add(&rt::add(&v_before, rt::k(K + 9 /*   */))?, &v_after)?])], &[])?;
        }
    }
    'l69: for x68 in rt::iter(&v_apart)? {
        let w70 = x68;
        let u70 = rt::unpack(&w70, 2)?;
        v_span = u70[0].clone();
        v_qualifier = u70[1].clone();
        if !{ let c71_0 = rt::index(&v_span, rt::k(K + 11 /* low */))?; let c71_1 = v_value.clone(); rt::le(&c71_0, &c71_1)? && { let c71_2 = rt::index(&v_span, rt::k(K + 12 /* high */))?; rt::le(&c71_1, &c71_2)? } } {
            continue 'l69;
        }
        if (rt::gt(&rt::index(&v_span, rt::k(K + 12 /* high */))?, &rt::index(&rt::index(&v_spans, &V::Int(0))?, rt::k(K + 12 /* high */))?)? && !rt::truthy(&self::_they_named_the_tier(&[v_qualifier.clone(), v_mine.clone()])?) && !rt::truthy(&rt::method(&rt::g(n::G__A_RATE), "match", &[rt::slice(&v_text, &rt::add(&rt::index(&rt::index(&v_spans, &V::Int(0))?, rt::k(K + 18 /* at */))?, &V::int(rt::len(&rt::index(&rt::index(&v_spans, &V::Int(0))?, rt::k(K + 16 /* text */))?)?))?, &V::None, &V::None)?], &[])?)) {
            continue 'l69;
        }
        return Ok(V::list(vec![v_span.clone()]));
    }
    return Ok(V::None);
}
static SIG__the_range_for: rt::Sig = rt::Sig { name: "_the_range_for", params: &["value", "spans", "said", "mine"], positional: 4, vararg: false, kwarg: false };

/// The line and the last few things the person said, as one string.
///
/// A later range in an answer can be a special case of the same thing ("£6 to £7.50 in London"),
/// and only the person's own words say whether it is their case.
pub fn _the_person_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    v_words = V::list(vec![rt::str(&{ let o72 = v_line.clone(); if rt::truthy(&o72) { o72 } else { rt::k(K + 1 /*  */).clone() } })]);
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 25 /* turns */))? } else { V::None };
    'l75: for x73 in rt::iter(&rt::slice(&rt::b(B::list, &[{ let o74 = v_turns.clone(); if rt::truthy(&o74) { o74 } else { V::list(vec![]) } }], &[])?, &V::Int(-3), &V::None, &V::None)?)? {
        v_turn = x73;
        if rt::isa(&v_turn, &[B::dict]) {
            let _ = rt::method(&v_words, "append", &[rt::str(&{ let o76 = rt::get(&v_turn, rt::k(K + 64 /* user */))?; if rt::truthy(&o76) { o76 } else { rt::k(K + 1 /*  */).clone() } })], &[])?;
        }
    }
    return Ok(rt::lower(&rt::method(rt::k(K + 9 /*   */), "join", &[v_words.clone()], &[])?)?);
}
static SIG__the_person_words: rt::Sig = rt::Sig { name: "_the_person_words", params: &["memory", "line"], positional: 2, vararg: false, kwarg: false };

/// The span the figure is judged against, or None when the answer states none it can be.
pub fn _the_span(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_doubt = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_mine = a[2].clone();
    let mut v_money = V::Undef;
    let mut v_measured = V::Undef;
    let mut v_spans = V::Undef;
    let mut v_priced = V::Undef;
    let mut v_both = V::Undef;
    let mut v_inside = V::Undef;
    let mut v_value = V::Undef;
    let w77 = self::_doubt_ranges(&[v_said.clone()])?;
    let u77 = rt::unpack(&w77, 2)?;
    v_money = u77[0].clone();
    v_measured = u77[1].clone();
    if rt::truthy(&rt::index(&v_doubt, rt::k(K + 14 /* money */))?) {
        v_spans = { let o78 = self::_the_range_for(&[rt::index(&v_doubt, rt::k(K + 49 /* value */))?, v_money.clone(), v_said.clone(), v_mine.clone()])?; if rt::truthy(&o78) { o78 } else { v_money.clone() } };
    } else {
        if rt::truthy(&rt::index(&v_doubt, rt::k(K + 15 /* unit */))?) {
            v_spans = V::list({ let mut l79: Vec<V> = Vec::new();
            for x80 in rt::iter(&v_measured)? {
            let v_span = x80;
            if !rt::truthy(&self::_same_measure(&[rt::index(&v_doubt, rt::k(K + 15 /* unit */))?, rt::index(&v_span, rt::k(K + 15 /* unit */))?])?) { continue; }
            l79.push(v_span.clone());
            }
l79 });
            if rt::truthy(&rt::get(&v_doubt, rt::k(K + 51 /* rate */))?) {
                v_priced = V::list({ let mut l81: Vec<V> = Vec::new();
                for x82 in rt::iter(&v_money)? {
                let v_span = x82;
                if !rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(&rt::add(&rt::b(B::re_escape, &[rt::index(&v_span, rt::k(K + 16 /* text */))?], &[])?, rt::k(K + 65 /* \\s*(?:an?|per|each)?\\s* */))?, &rt::b(B::re_escape, &[rt::index(&v_doubt, rt::k(K + 15 /* unit */))?], &[])?)?, rt::k(K + 66 /* s?\\b */))?, v_said.clone(), V::Int(2)], &[])?) { continue; }
                l81.push(v_span.clone());
                }
l81 });
                if rt::truthy(&v_priced) {
                    v_spans = v_priced.clone();
                }
            }
        } else {
            v_measured = V::list({ let mut l83: Vec<V> = Vec::new();
            for x84 in rt::iter(&v_measured)? {
            let v_span = x84;
            if !!rt::contains(&rt::g(n::G_A_GAUGE_UNIT), &rt::index(&v_span, rt::k(K + 15 /* unit */))?)? { continue; }
            l83.push(v_span.clone());
            }
l83 });
            v_both = rt::b(B::sorted, &[rt::add(&v_money, &v_measured)?], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["span"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
            let _depth = rt::enter()?;
            let mut v_span = a[0].clone();
            Ok(rt::index(&v_span, rt::k(K + 18 /* at */))?)
}) })])?;
            v_inside = V::list({ let mut l85: Vec<V> = Vec::new();
            for x86 in rt::iter(&v_both)? {
            let v_span = x86;
            if !(!rt::is_none(&rt::index(&v_doubt, rt::k(K + 49 /* value */))?) && { let c87_0 = rt::index(&v_span, rt::k(K + 11 /* low */))?; let c87_1 = rt::index(&v_doubt, rt::k(K + 49 /* value */))?; rt::le(&c87_0, &c87_1)? && { let c87_2 = rt::index(&v_span, rt::k(K + 12 /* high */))?; rt::le(&c87_1, &c87_2)? } }) { continue; }
            l85.push(v_span.clone());
            }
l85 });
            if (rt::truthy(&v_inside) && rt::truthy(&v_money) && rt::truthy(&v_measured)) {
                v_spans = V::list(vec![rt::index(&v_inside, &V::Int(0))?]);
            } else {
                v_spans = { let o89 = self::_the_range_for(&[rt::index(&v_doubt, rt::k(K + 49 /* value */))?, v_both.clone(), v_said.clone(), v_mine.clone()])?; if rt::truthy(&o89) { o89 } else { { let o88 = v_money.clone(); if rt::truthy(&o88) { o88 } else { v_measured.clone() } } } };
            }
            if (!rt::truthy(&v_money) && !rt::is_none(&rt::index(&v_doubt, rt::k(K + 49 /* value */))?) && rt::truthy(&v_spans) && (rt::gt(&rt::index(&v_doubt, rt::k(K + 49 /* value */))?, &rt::mul(&rt::index(&rt::index(&v_spans, &V::Int(0))?, rt::k(K + 12 /* high */))?, &V::Int(10))?)? || rt::lt(&rt::mul(&rt::index(&v_doubt, rt::k(K + 49 /* value */))?, &V::Int(10))?, &rt::index(&rt::index(&v_spans, &V::Int(0))?, rt::k(K + 11 /* low */))?)?)) {
                return Ok(V::None);
            }
        }
    }
    if !rt::truthy(&v_spans) {
        return Ok(V::None);
    }
    if (rt::gt(&V::int(rt::len(&V::set({ let mut t90 = rt::Set::default();
    for x91 in rt::iter(&v_spans)? {
    let v_span = x91;
    let y90 = V::tuple(vec![rt::index(&v_span, rt::k(K + 11 /* low */))?, rt::index(&v_span, rt::k(K + 12 /* high */))?]);
    rt::set_put(&mut t90, y90)?;
    }
t90 }))?), &V::Int(1))? && !rt::is_none(&rt::index(&v_doubt, rt::k(K + 49 /* value */))?) && rt::lt(&rt::mul(&rt::index(&v_doubt, rt::k(K + 49 /* value */))?, &V::Int(2))?, &rt::index(&rt::index(&v_spans, &V::Int(0))?, rt::k(K + 11 /* low */))?)? && !{ let mut r92 = false;
    'g92: for x93 in rt::iter(&v_spans)? {
    let v_span = x93;
    if { let c94_0 = rt::index(&v_span, rt::k(K + 11 /* low */))?; let c94_1 = rt::index(&v_doubt, rt::k(K + 49 /* value */))?; rt::le(&c94_0, &c94_1)? && { let c94_2 = rt::index(&v_span, rt::k(K + 12 /* high */))?; rt::le(&c94_1, &c94_2)? } } { r92 = true; break 'g92; }
    }
r92 }) {
        return Ok(V::None);
    }
    if (!rt::is_none(&rt::index(&v_doubt, rt::k(K + 49 /* value */))?) && rt::gt(&V::int(rt::len(&v_spans)?), &V::Int(1))?) {
        v_value = rt::index(&v_doubt, rt::k(K + 49 /* value */))?;
        if (rt::gt(&v_value, &rt::b(B::max, &[rt::generator({ let mut l95: Vec<V> = Vec::new();
        for x96 in rt::iter(&v_spans)? {
        let v_span = x96;
        l95.push(rt::index(&v_span, rt::k(K + 12 /* high */))?);
        }
l95 })], &[])?)? || rt::lt(&v_value, &rt::b(B::min, &[rt::generator({ let mut l97: Vec<V> = Vec::new();
        for x98 in rt::iter(&v_spans)? {
        let v_span = x98;
        l97.push(rt::index(&v_span, rt::k(K + 11 /* low */))?);
        }
l97 })], &[])?)?) {
            return Ok(rt::b(B::min, &[v_spans.clone()], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["span"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_value = v_value.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
            let _depth = rt::enter()?;
            let mut v_span = a[0].clone();
            Ok(rt::b(B::max, &[rt::sub(&rt::index(&v_span, rt::k(K + 11 /* low */))?, &v_value)?, rt::sub(&v_value, &rt::index(&v_span, rt::k(K + 12 /* high */))?)?, V::Float(0.0)], &[])?)
}) })])?);
        }
    }
    return Ok(rt::index(&v_spans, &V::Int(0))?);
}
static SIG__the_span: rt::Sig = rt::Sig { name: "_the_span", params: &["doubt", "said", "mine"], positional: 3, vararg: false, kwarg: false };

/// Which side of the range the doubt's own word asks about, or None when it names neither.
pub fn _the_side_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    v_word = rt::lower(&rt::strip(&rt::str(&{ let o99 = v_word.clone(); if rt::truthy(&o99) { o99 } else { rt::k(K + 1 /*  */).clone() } }))?)?;
    if rt::contains(&rt::g(n::G_TOO_MUCH_WORDS), &v_word)? {
        return Ok(rt::k(K + 12 /* high */).clone());
    }
    if rt::contains(&rt::g(n::G_TOO_LITTLE_WORDS), &v_word)? {
        return Ok(rt::k(K + 11 /* low */).clone());
    }
    return Ok(V::None);
}
static SIG__the_side_asked: rt::Sig = rt::Sig { name: "_the_side_asked", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The frames the doubt's own word asks for, on the side the figure is on.
///
/// A doubt has two parts - the side its own word asks about, and the side the figure is on - and
/// a verdict has to answer both. "is that too high" at a figure under the range is a No that
/// points the other way (`found_side`), "is that too low" at the same figure is a Yes
/// (`low_side`), and a doubt that names no side ("about right", "a fair price", "the going
/// rate") is answered by the range: the frames the range gave it, which are `found_side` when the
/// figure is under it and `options` otherwise.
pub fn _the_side_decides(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_options = a[0].clone();
    let mut v_doubt = a[1].clone();
    let mut v_value = a[2].clone();
    let mut v_low = a[3].clone();
    let mut v_high = a[4].clone();
    let mut v_low_side = a[5].clone();
    let mut v_found_side = a[6].clone();
    let mut v_asked = V::Undef;
    if (rt::eq_str(&rt::index(&v_doubt, rt::k(K + 42 /* word */))?, "enough") || rt::contains(&rt::g(n::G_TIME_DOUBT), &rt::index(&v_doubt, rt::k(K + 42 /* word */))?)?) {
        return Ok(v_options.clone());
    }
    v_asked = self::_the_side_asked(&[rt::index(&v_doubt, rt::k(K + 42 /* word */))?])?;
    if { let c100_0 = v_low.clone(); let c100_1 = v_value.clone(); rt::le(&c100_0, &c100_1)? && { let c100_2 = v_high.clone(); rt::le(&c100_1, &c100_2)? } } {
        return Ok(if rt::eq_str(&v_asked, "low") { rt::g(n::G_NOT_TOO_LITTLE) } else { v_options.clone() });
    }
    if rt::lt(&v_value, &v_low)? {
        return Ok(if rt::eq_str(&v_asked, "low") { v_low_side.clone() } else { v_found_side.clone() });
    }
    return Ok(v_options.clone());
}
static SIG__the_side_decides: rt::Sig = rt::Sig { name: "_the_side_decides", params: &["options", "doubt", "value", "low", "high", "low_side", "found_side"], positional: 7, vararg: false, kwarg: false };

/// The verdict on the figure in the answer's own range, or None when nothing can be judged.
pub fn _judged(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_doubt = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_mine = a[2].clone();
    let mut v_value = V::Undef;
    let mut v_span = V::Undef;
    let mut v_low = V::Undef;
    let mut v_high = V::Undef;
    let mut v_span_text = V::Undef;
    let mut v_long = V::Undef;
    let mut v_options = V::Undef;
    let mut v_line = V::Undef;
    let mut v_aside = V::Undef;
    v_value = rt::index(&v_doubt, rt::k(K + 49 /* value */))?;
    if rt::is_none(&v_value) {
        return Ok(V::None);
    }
    v_span = self::_the_span(&[v_doubt.clone(), v_said.clone(), v_mine.clone()])?;
    if rt::is_none(&v_span) {
        return Ok(V::None);
    }
    let p101_0 = rt::index(&v_span, rt::k(K + 11 /* low */))?;
    let p101_1 = rt::index(&v_span, rt::k(K + 12 /* high */))?;
    let p101_2 = rt::index(&v_span, rt::k(K + 16 /* text */))?;
    v_low = p101_0;
    v_high = p101_1;
    v_span_text = p101_2;
    if rt::contains(&rt::g(n::G_TIME_DOUBT), &rt::index(&v_doubt, rt::k(K + 42 /* word */))?)? {
        v_long = V::Bool(rt::eq_str(&rt::index(&v_doubt, rt::k(K + 42 /* word */))?, "too long"));
        if { let c102_0 = v_low.clone(); let c102_1 = v_value.clone(); rt::le(&c102_0, &c102_1)? && { let c102_2 = v_high.clone(); rt::le(&c102_1, &c102_2)? } } {
            v_options = if rt::truthy(&v_long) { rt::g(n::G_NOT_TOO_LONG_INSIDE) } else { rt::g(n::G_NOT_TOO_SHORT) };
        } else {
            if rt::gt(&v_value, &v_high)? {
                v_options = if rt::truthy(&v_long) { rt::g(n::G_ON_THE_LONG_SIDE) } else { rt::g(n::G_NOT_TOO_SHORT) };
            } else {
                v_options = if rt::truthy(&v_long) { rt::g(n::G_NOT_TOO_LONG) } else { rt::g(n::G_ON_THE_SHORT_SIDE) };
            }
        }
    } else {
        if { let c103_0 = v_low.clone(); let c103_1 = v_value.clone(); rt::le(&c103_0, &c103_1)? && { let c103_2 = v_high.clone(); rt::le(&c103_1, &c103_2)? } } {
            if rt::eq_str(&rt::index(&v_doubt, rt::k(K + 42 /* word */))?, "enough") {
                v_options = rt::g(n::G_ENOUGH);
            } else {
                if rt::contains(&rt::g(n::G_TOO_MUCH_WORDS), &rt::index(&v_doubt, rt::k(K + 42 /* word */))?)? {
                    v_options = rt::g(n::G_NOT_TOO_MUCH);
                } else {
                    v_options = rt::g(n::G_ABOUT_RIGHT);
                }
            }
        } else {
            if rt::gt(&v_value, &v_high)? {
                if rt::eq_str(&rt::index(&v_doubt, rt::k(K + 42 /* word */))?, "enough") {
                    v_options = rt::g(n::G_MORE_THAN_ENOUGH);
                } else {
                    if rt::contains(&rt::g(n::G_TOO_MUCH_WORDS), &rt::index(&v_doubt, rt::k(K + 42 /* word */))?)? {
                        v_options = rt::g(n::G_ON_THE_HIGH_SIDE);
                    } else {
                        v_options = rt::g(n::G_ABOVE_THE_USUAL);
                    }
                }
            } else {
                v_options = if rt::eq_str(&rt::index(&v_doubt, rt::k(K + 42 /* word */))?, "enough") { rt::g(n::G_UNDER_THE_USUAL) } else { rt::g(n::G_ON_THE_LOW_SIDE) };
            }
        }
    }
    v_options = self::_the_side_decides(&[v_options.clone(), v_doubt.clone(), v_value.clone(), v_low.clone(), v_high.clone(), rt::g(n::G_ON_THE_LOW_SIDE), rt::g(n::G_THE_LOW_SIDE_FOUND)])?;
    v_line = crate::compose::pick(&[rt::b(B::list, &[v_options.clone()], &[])?, { let mut d104 = rt::Dict::default();
rt::dict_put(&mut d104, rt::k(K + 25 /* turns */).clone(), V::list(vec![{ let mut d105 = rt::Dict::default();
rt::dict_put(&mut d105, rt::k(K + 28 /* bot */).clone(), v_span_text.clone())?;
V::dict(d105) }]))?;
V::dict(d104) }, v_span_text.clone()])?;
    v_line = rt::method(&v_line, "format", &[], &[("span", v_span_text.clone()), ("value", self::_money(&[v_value.clone(), { let o106 = rt::index(&v_span, rt::k(K + 13 /* mark */))?; if rt::truthy(&o106) { o106 } else { rt::k(K + 45 /* £ */).clone() } }])?)])?;
    v_aside = self::_the_band_aside(&[v_said.clone(), v_span_text.clone()])?;
    if rt::truthy(&v_aside) {
        v_line = self::_with_the_aside(&[v_line.clone(), v_span_text.clone(), v_aside.clone()])?;
    }
    return Ok(v_line.clone());
}
static SIG__judged: rt::Sig = rt::Sig { name: "_judged", params: &["doubt", "said", "mine"], positional: 3, vararg: false, kwarg: false };

/// What the answer says the range buys, or "" - the clause after the range, when it has one.
pub fn _the_band_aside(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_span_text = a[1].clone();
    let mut v_found = V::Undef;
    let mut v_after = V::Undef;
    let mut v_end = V::Undef;
    let mut v_clause = V::Undef;
    v_said = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::str(&{ let o107 = v_said.clone(); if rt::truthy(&o107) { o107 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    if (!rt::truthy(&v_said) || !rt::truthy(&v_span_text)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_found = rt::method(&v_said, "find", &[v_span_text.clone()], &[])?;
    if rt::lt(&v_found, &V::Int(0))? {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_after = rt::slice(&v_said, &rt::add(&v_found, &V::int(rt::len(&v_span_text)?))?, &V::None, &V::None)?;
    v_end = rt::method(&rt::g(n::G__ASIDE_ENDS), "search", &[v_after.clone()], &[])?;
    v_clause = rt::strip(&if rt::truthy(&v_end) { rt::slice(&v_after, &V::None, &rt::method(&v_end, "start", &[], &[])?, &V::None)? } else { v_after.clone() })?;
    if (!rt::truthy(&v_clause) || rt::gt(&V::int(rt::len(&v_clause)?), &V::Int(70))?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if !rt::truthy(&rt::method(&rt::g(n::G__BUYS), "match", &[v_clause.clone()], &[])?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    return Ok(rt::method(&v_clause, "rstrip", &[rt::k(K + 69 /*  .,;: */).clone()], &[])?);
}
static SIG__the_band_aside: rt::Sig = rt::Sig { name: "_the_band_aside", params: &["said", "span_text"], positional: 2, vararg: false, kwarg: false };

/// The verdict with the answer's own clause on the end, when the verdict ends on the range.
pub fn _with_the_aside(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_span_text = a[1].clone();
    let mut v_aside = a[2].clone();
    let mut v_body = V::Undef;
    v_body = rt::method(&v_line, "rstrip", &[], &[])?;
    if !rt::truthy(&rt::method(&v_body, "endswith", &[rt::add(&v_span_text, rt::k(K + 70 /* . */))?], &[])?) {
        return Ok(v_line.clone());
    }
    return Ok(rt::add(&rt::add(&rt::add(&rt::slice(&v_body, &V::None, &V::Int(-1), &V::None)?, rt::k(K + 71 /* , which  */))?, &v_aside)?, rt::k(K + 70 /* . */))?);
}
static SIG__with_the_aside: rt::Sig = rt::Sig { name: "_with_the_aside", params: &["line", "span_text", "aside"], positional: 3, vararg: false, kwarg: false };

/// `value` counted in `wanted`, when both units count time, or None.
pub fn _in_the_unit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_unit = a[1].clone();
    let mut v_wanted = a[2].clone();
    let mut v_mine = V::Undef;
    let mut v_theirs = V::Undef;
    v_mine = rt::get(&rt::g(n::G_DAYS_IN), &rt::method(&rt::lower(&rt::str(&{ let o108 = v_unit.clone(); if rt::truthy(&o108) { o108 } else { rt::k(K + 1 /*  */).clone() } }))?, "rstrip", &[rt::k(K + 62 /* s */).clone()], &[])?)?;
    v_theirs = rt::get(&rt::g(n::G_DAYS_IN), &rt::method(&rt::lower(&rt::str(&{ let o109 = v_wanted.clone(); if rt::truthy(&o109) { o109 } else { rt::k(K + 1 /*  */).clone() } }))?, "rstrip", &[rt::k(K + 62 /* s */).clone()], &[])?)?;
    if (rt::is_none(&v_mine) || !rt::truthy(&v_theirs)) {
        return Ok(V::None);
    }
    return Ok(rt::div(&rt::mul(&v_value, &v_mine)?, &v_theirs)?);
}
static SIG__in_the_unit: rt::Sig = rt::Sig { name: "_in_the_unit", params: &["value", "unit", "wanted"], positional: 3, vararg: false, kwarg: false };

/// True when a span's unit counts time: days, weeks and months can be too long, bars cannot.
pub fn _a_stretch_of_time(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_unit = a[0].clone();
    return Ok(V::Bool(rt::contains(&rt::g(n::G_DAYS_IN), &rt::method(&rt::lower(&rt::str(&{ let o110 = v_unit.clone(); if rt::truthy(&o110) { o110 } else { rt::k(K + 1 /*  */).clone() } }))?, "rstrip", &[rt::k(K + 62 /* s */).clone()], &[])?)?));
}
static SIG__a_stretch_of_time: rt::Sig = rt::Sig { name: "_a_stretch_of_time", params: &["unit"], positional: 1, vararg: false, kwarg: false };

/// The verdict on the answer's own usual stretch of time, for "is that too long" with no figure.
///
/// "how long does back pain last" answers two to six weeks, and "is that too long" is a question
/// about that stretch, not a request to have it said again: the answer came back as "Same as
/// before:" with the whole paragraph under it, which repeats it and answers nothing. So the range
/// the bot itself just gave is the yardstick, and its own end is the figure held up: "No - 2 to 6
/// weeks is the usual for it."
///
/// Only a time doubt comes here. "is that enough" and "is that a lot" ask for the figure instead,
/// because the memory store reads their own count against the answer already, and a person who gave
/// none is better asked for it than told that a range nobody named a figure for is fine.
pub fn _the_usual_is_the_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_doubt = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_span = V::Undef;
    if !rt::contains(&rt::g(n::G_TIME_DOUBT), &rt::get(&v_doubt, rt::k(K + 42 /* word */))?)? {
        return Ok(V::None);
    }
    v_span = self::_the_span(&[v_doubt.clone(), v_said.clone(), rt::default(n::G__the_span, 2)])?;
    if (rt::is_none(&v_span) || rt::truthy(&rt::get(&v_span, rt::k(K + 14 /* money */))?) || !rt::truthy(&self::_a_stretch_of_time(&[rt::get(&v_span, rt::k(K + 15 /* unit */))?])?)) {
        return Ok(V::None);
    }
    return Ok(crate::compose::pick(&[V::list({ let mut l111: Vec<V> = Vec::new();
    for x112 in rt::iter(&rt::g(n::G_THE_USUAL_NO))? {
    let v_line = x112;
    l111.push(rt::method(&v_line, "format", &[], &[("span", rt::index(&v_span, rt::k(K + 16 /* text */))?)])?);
    }
l111 }), { let mut d113 = rt::Dict::default();
rt::dict_put(&mut d113, rt::k(K + 25 /* turns */).clone(), V::list(vec![{ let mut d114 = rt::Dict::default();
rt::dict_put(&mut d114, rt::k(K + 28 /* bot */).clone(), v_said.clone())?;
V::dict(d114) }]))?;
V::dict(d113) }, rt::index(&v_span, rt::k(K + 16 /* text */))?])?);
}
static SIG__the_usual_is_the_answer: rt::Sig = rt::Sig { name: "_the_usual_is_the_answer", params: &["doubt", "said"], positional: 2, vararg: false, kwarg: false };

/// {value, money, unit} for a figure the person wrote in words, or None.
///
/// The last one in the line, because a line that counts twice is talking about the later count: "a
/// week of nights then five days off" holds five days up, not the week before it.
pub fn _a_word_figure(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_word = V::Undef;
    let mut v_value = V::Undef;
    let mut v_unit = V::Undef;
    v_found = V::None;
    'l117: for x115 in rt::iter(&rt::method(&rt::g(n::G_A_WORD_FIGURE), "finditer", &[{ let o116 = v_said.clone(); if rt::truthy(&o116) { o116 } else { rt::k(K + 1 /*  */).clone() } }], &[])?)? {
        v_found = x115;
    }
    if rt::is_none(&v_found) {
        return Ok(V::None);
    }
    v_word = rt::lower(&rt::method(&v_found, "group", &[V::Int(1)], &[])?)?;
    v_value = self::_word_number(&[v_word.clone()])?;
    if rt::is_none(&v_value) {
        v_value = rt::get(&rt::g(n::G_WORD_FIGURE_COUNTS), &v_word)?;
    }
    if rt::is_none(&v_value) {
        return Ok(V::None);
    }
    v_unit = rt::method(&rt::g(n::G_UNIT_ALIAS), "get", &[rt::lower(&rt::method(&v_found, "group", &[V::Int(2)], &[])?)?, rt::lower(&rt::method(&v_found, "group", &[V::Int(2)], &[])?)?], &[])?;
    return Ok({ let mut d118 = rt::Dict::default();
rt::dict_put(&mut d118, rt::k(K + 49 /* value */).clone(), v_value.clone())?;
rt::dict_put(&mut d118, rt::k(K + 14 /* money */).clone(), V::Bool(false))?;
rt::dict_put(&mut d118, rt::k(K + 15 /* unit */).clone(), v_unit.clone())?;
V::dict(d118) });
}
static SIG__a_word_figure: rt::Sig = rt::Sig { name: "_a_word_figure", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The last figure in one of their lines, in digits or in words, or None.
pub fn _the_last_figure_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_figure = V::Undef;
    v_said = rt::str(&{ let o119 = v_said.clone(); if rt::truthy(&o119) { o119 } else { rt::k(K + 1 /*  */).clone() } });
    v_found = rt::b(B::list, &[rt::method(&rt::g(n::G_FIGURE), "finditer", &[v_said.clone()], &[])?], &[])?;
    if rt::truthy(&v_found) {
        v_figure = self::_the_figure_in(&[v_said.clone(), rt::index(&v_found, &V::Int(-1))?])?;
        if rt::truthy(&v_figure) {
            return Ok(v_figure.clone());
        }
    }
    return Ok(self::_a_word_figure(&[v_said.clone()])?);
}
static SIG__the_last_figure_in: rt::Sig = rt::Sig { name: "_the_last_figure_in", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// Whether a range in this answer could be about a figure this size.
pub fn _in_the_same_league(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_money = V::Undef;
    let mut v_measured = V::Undef;
    let mut v_spans = V::Undef;
    if rt::is_none(&v_value) {
        return Ok(V::Bool(true));
    }
    let w120 = self::_doubt_ranges(&[v_said.clone()])?;
    let u120 = rt::unpack(&w120, 2)?;
    v_money = u120[0].clone();
    v_measured = u120[1].clone();
    v_spans = { let o121 = v_money.clone(); if rt::truthy(&o121) { o121 } else { v_measured.clone() } };
    if !rt::truthy(&v_spans) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r122 = false;
    'g122: for x123 in rt::iter(&v_spans)? {
    let v_span = x123;
    if (rt::le(&rt::index(&v_span, rt::k(K + 11 /* low */))?, &rt::mul(&v_value, &rt::g(n::G_SAME_LEAGUE))?)? && rt::le(&v_value, &rt::mul(&rt::index(&v_span, rt::k(K + 12 /* high */))?, &rt::g(n::G_SAME_LEAGUE))?)?) { r122 = true; break 'g122; }
    }
r122 }));
}
static SIG__in_the_same_league: rt::Sig = rt::Sig { name: "_in_the_same_league", params: &["value", "said"], positional: 2, vararg: false, kwarg: false };

/// (the knowledge answer, its index) the doubt is about, or ("", -1) when there is none.
///
/// `value` is the figure in hand. The nearest answer with a range in it is the one the doubt is
/// about, unless its ranges are in another league from the figure: then the answer the figure is
/// about is further back, and the nearest answer that could hold it is the one read. An answer
/// whose ranges are all in another league is still better than nothing, so it is the fallback.
pub fn _answer_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_value = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_elsewhere = V::Undef;
    let mut v_back = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    v_turns = rt::get(&v_memory, rt::k(K + 25 /* turns */))?;
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(rt::k(K + 72).clone());
    }
    v_elsewhere = rt::k(K + 72).clone();
    'l125: for x124 in rt::iter(&rt::b(B::range, &[V::Int(1), rt::add(&rt::b(B::min, &[rt::g(n::G_LOOK_BACK), V::int(rt::len(&v_turns)?)], &[])?, &V::Int(1))?], &[])?)? {
        v_back = x124;
        v_turn = if rt::isa(&rt::index(&v_turns, &rt::neg(&v_back)?)?, &[B::dict]) { rt::index(&v_turns, &rt::neg(&v_back)?)? } else { V::dict(rt::Dict::default()) };
        if !rt::eq_str(&rt::get(&v_turn, rt::k(K + 27 /* module */))?, "answers") {
            continue 'l125;
        }
        v_said = rt::str(&{ let o127 = rt::get(&v_turn, rt::k(K + 28 /* bot */))?; if rt::truthy(&o127) { o127 } else { rt::k(K + 1 /*  */).clone() } });
        if ((rt::truthy(&v_said) && { let mut r128 = false;
        'g128: for x129 in rt::iter(&rt::method(&rt::g(n::G_RANGE), "finditer", &[v_said.clone()], &[])?)? {
        let v_found = x129;
        if (rt::truthy(&rt::method(&v_found, "group", &[V::Int(3)], &[])?) || false) { r128 = true; break 'g128; }
        }
r128 }) || rt::truthy(&rt::method(&rt::g(n::G_MONEY_RANGE), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_WORD_RANGE), "search", &[v_said.clone()], &[])?)) {
            if (rt::is_none(&v_value) || rt::truthy(&self::_in_the_same_league(&[v_value.clone(), v_said.clone()])?)) {
                return Ok(V::tuple(vec![v_said.clone(), rt::sub(&V::int(rt::len(&v_turns)?), &v_back)?]));
            }
            if rt::lt(&rt::index(&v_elsewhere, &V::Int(1))?, &V::Int(0))? {
                v_elsewhere = V::tuple(vec![v_said.clone(), rt::sub(&V::int(rt::len(&v_turns)?), &v_back)?]);
            }
        }
    }
    if (rt::ge(&rt::index(&v_elsewhere, &V::Int(1))?, &V::Int(0))? || !rt::is_none(&v_value)) {
        return Ok(v_elsewhere.clone());
    }
    'l131: for x130 in rt::iter(&rt::b(B::range, &[V::Int(1), rt::add(&rt::b(B::min, &[rt::g(n::G_LOOK_BACK), V::int(rt::len(&v_turns)?)], &[])?, &V::Int(1))?], &[])?)? {
        v_back = x130;
        v_turn = if rt::isa(&rt::index(&v_turns, &rt::neg(&v_back)?)?, &[B::dict]) { rt::index(&v_turns, &rt::neg(&v_back)?)? } else { V::dict(rt::Dict::default()) };
        if !rt::eq_str(&rt::get(&v_turn, rt::k(K + 27 /* module */))?, "answers") {
            continue 'l131;
        }
        v_said = rt::str(&{ let o133 = rt::get(&v_turn, rt::k(K + 28 /* bot */))?; if rt::truthy(&o133) { o133 } else { rt::k(K + 1 /*  */).clone() } });
        if rt::truthy(&self::_a_lone_price(&[v_said.clone()])?) {
            return Ok(V::tuple(vec![v_said.clone(), rt::sub(&V::int(rt::len(&v_turns)?), &v_back)?]));
        }
    }
    return Ok(v_elsewhere.clone());
}
static SIG__answer_before: rt::Sig = rt::Sig { name: "_answer_before", params: &["memory", "value"], positional: 2, vararg: false, kwarg: false };

/// The last figure the person gave around the answer, or None.
///
/// "Around" because the figure usually comes in the same turn as the answer: the person says
/// what they are being charged ("my boiler service is 90 pounds"), the bot answers with the usual
/// range, and the next line is "is that a lot". The answer's own turn holds their words, so it is
/// read too - and only then the turns after it, which is where a quote given as its own line
/// lands ("they want 250" / "is that too much").
pub fn _figure_since(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_after = a[1].clone();
    let mut v_narrow = a[2].clone();
    let mut v_turns = V::Undef;
    let mut v_said_before = V::Undef;
    let mut v_figure = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    v_turns = { let o134 = rt::get(&v_memory, rt::k(K + 25 /* turns */))?; if rt::truthy(&o134) { o134 } else { V::list(vec![]) } };
    v_said_before = rt::k(K + 1 /*  */).clone();
    if (!rt::truthy(&v_narrow) && { let c135_0 = V::Int(0); let c135_1 = v_after.clone(); rt::le(&c135_0, &c135_1)? && { let c135_2 = V::int(rt::len(&v_turns)?); rt::lt(&c135_1, &c135_2)? } } && rt::isa(&rt::index(&v_turns, &v_after)?, &[B::dict])) {
        v_said_before = rt::str(&{ let o136 = rt::get(&rt::index(&v_turns, &v_after)?, rt::k(K + 64 /* user */))?; if rt::truthy(&o136) { o136 } else { rt::k(K + 1 /*  */).clone() } });
    }
    if rt::truthy(&v_said_before) {
        v_figure = self::_the_last_figure_in(&[v_said_before.clone()])?;
        if rt::truthy(&v_figure) {
            return Ok(v_figure.clone());
        }
    }
    'l138: for x137 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_turns, &rt::add(&v_after, &V::Int(1))?, &V::None, &V::None)?], &[])?)? {
        v_turn = x137;
        v_said = if rt::isa(&v_turn, &[B::dict]) { rt::get(&v_turn, rt::k(K + 64 /* user */))? } else { rt::k(K + 1 /*  */).clone() };
        v_figure = self::_the_last_figure_in(&[v_said.clone()])?;
        if rt::truthy(&v_figure) {
            return Ok(v_figure.clone());
        }
    }
    if (!rt::truthy(&v_narrow) && rt::ge(&v_after, &V::Int(1))? && rt::isa(&rt::index(&v_turns, &rt::sub(&v_after, &V::Int(1))?)?, &[B::dict])) {
        v_figure = self::_the_last_figure_in(&[rt::str(&{ let o139 = rt::get(&rt::index(&v_turns, &rt::sub(&v_after, &V::Int(1))?)?, rt::k(K + 64 /* user */))?; if rt::truthy(&o139) { o139 } else { rt::k(K + 1 /*  */).clone() } })])?;
        if rt::truthy(&v_figure) {
            return Ok(v_figure.clone());
        }
    }
    return Ok(V::None);
}
static SIG__figure_since: rt::Sig = rt::Sig { name: "_figure_since", params: &["memory", "after", "narrow"], positional: 3, vararg: false, kwarg: false };

/// Whether this number of the line names an hour of the day rather than a count of anything.
///
/// "at 250" is a sum said without its pound sign, so only a number that could be an hour of the
/// day is fenced by the word before it; "5am" and "5 o'clock" say what they are.
pub fn _a_clock_time(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_found = a[1].clone();
    let mut v_value = a[2].clone();
    if rt::truthy(&rt::method(&rt::g(n::G_A_CLOCK_TIME_AFTER), "match", &[rt::slice(&v_said, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(({ let c140_0 = V::Int(0); let c140_1 = v_value.clone(); rt::lt(&c140_0, &c140_1)? && { let c140_2 = V::Int(24); rt::le(&c140_1, &c140_2)? } } && rt::truthy(&rt::method(&rt::g(n::G_A_CLOCK_TIME_BEFORE), "search", &[rt::slice(&v_said, &V::None, &rt::method(&v_found, "start", &[], &[])?, &V::None)?], &[])?))));
}
static SIG__a_clock_time: rt::Sig = rt::Sig { name: "_a_clock_time", params: &["said", "found", "value"], positional: 3, vararg: false, kwarg: false };

/// {value, money, unit} for one number in the person's line, or None when it is not a figure.
///
/// A year ("1998") and an age ("im 52") are numbers a line uses without asking anything to be
/// judged, so they are not figures here. Nor is an hour of the day: "at 5" and "5.30" say when
/// something happens, and a unit after the number ("5 hours", "5 weeks") is what makes it a count.
pub fn _the_figure_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_found = a[1].clone();
    let mut v_value = V::Undef;
    let mut v_money = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_measured = V::Undef;
    v_value = rt::b(B::float, &[rt::method(&rt::method(&v_found, "group", &[rt::k(K + 30 /* number */).clone()], &[])?, "replace", &[rt::k(K + 31 /* , */).clone(), rt::k(K + 1 /*  */).clone()], &[])?], &[])?;
    v_money = V::Bool(rt::truthy(&rt::method(&v_found, "group", &[rt::k(K + 13 /* mark */).clone()], &[])?));
    v_unit = rt::k(K + 1 /*  */).clone();
    v_measured = rt::method(&rt::g(n::G_UNIT), "match", &[rt::strip(&rt::slice(&v_said, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?)?], &[])?;
    if rt::truthy(&v_measured) {
        v_unit = rt::lower(&rt::method(&v_measured, "group", &[V::Int(1)], &[])?)?;
    }
    if ({ let c141_0 = rt::g(n::G_YEAR); let c141_1 = v_value.clone(); rt::le(&c141_0, &c141_1)? && { let c141_2 = rt::g(n::G_NEXT_YEAR); rt::le(&c141_1, &c141_2)? } } && rt::truthy(&rt::rem(&v_value, &V::Int(100))?) && !rt::truthy(&v_money) && !rt::truthy(&v_unit)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_AN_AGE), "match", &[rt::lower(&rt::strip(&v_said)?)?], &[])?) {
        return Ok(V::None);
    }
    if (!rt::truthy(&v_unit) && !rt::truthy(&v_money) && rt::truthy(&self::_a_clock_time(&[v_said.clone(), v_found.clone(), v_value.clone()])?)) {
        return Ok(V::None);
    }
    return Ok({ let mut d142 = rt::Dict::default();
rt::dict_put(&mut d142, rt::k(K + 49 /* value */).clone(), v_value.clone())?;
rt::dict_put(&mut d142, rt::k(K + 14 /* money */).clone(), v_money.clone())?;
rt::dict_put(&mut d142, rt::k(K + 15 /* unit */).clone(), v_unit.clone())?;
V::dict(d142) });
}
static SIG__the_figure_in: rt::Sig = rt::Sig { name: "_the_figure_in", params: &["said", "found"], positional: 2, vararg: false, kwarg: false };

/// The text of a single price in the answer, when the answer gave one and no range.
pub fn _a_lone_price(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_money = V::Undef;
    let mut v_measured = V::Undef;
    let mut v_found = V::Undef;
    let mut v_amount = V::Undef;
    let mut v_value = V::Undef;
    let mut v_word = V::Undef;
    v_text = rt::str(&{ let o143 = v_said.clone(); if rt::truthy(&o143) { o143 } else { rt::k(K + 1 /*  */).clone() } });
    let w144 = self::_doubt_ranges(&[v_text.clone()])?;
    let u144 = rt::unpack(&w144, 2)?;
    v_money = u144[0].clone();
    v_measured = u144[1].clone();
    if rt::truthy(&v_money) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    'l146: for x145 in rt::iter(&rt::method(&rt::g(n::G_A_LONE_PRICE), "finditer", &[v_text.clone()], &[])?)? {
        v_found = x145;
        v_amount = { let o148 = rt::method(&v_found, "group", &[rt::k(K + 74 /* amount */).clone()], &[])?; if rt::truthy(&o148) { o148 } else { { let o147 = rt::method(&v_found, "group", &[rt::k(K + 73 /* amount2 */).clone()], &[])?; if rt::truthy(&o147) { o147 } else { rt::k(K + 1 /*  */).clone() } } } };
        if !rt::truthy(&v_amount) {
            continue 'l146;
        }
        let r149: Result<(), rt::Exc> = 't149: {
            v_value = rt::tr!('t149, rt::b(B::float, &[rt::tr!('t149, rt::method(&v_amount, "replace", &[rt::k(K + 31 /* , */).clone(), rt::k(K + 1 /*  */).clone()], &[]))], &[]));
            Ok(())
        };
        if let Err(e149) = r149 {
            if e149.is(&[rt::Kind::ValueError]) {
                continue 'l146;
            } else
            {
            return Err(e149);
            }
        }
        if rt::le(&v_value, &V::Int(0))? {
            continue 'l146;
        }
        v_word = rt::lower(&{ let o150 = rt::method(&v_found, "group", &[rt::k(K + 42 /* word */).clone()], &[])?; if rt::truthy(&o150) { o150 } else { rt::k(K + 1 /*  */).clone() } })?;
        if (!(rt::truthy(&rt::method(&v_found, "group", &[rt::k(K + 13 /* mark */).clone()], &[])?) || rt::truthy(&v_word)) && { let c151_0 = rt::g(n::G_YEAR); let c151_1 = v_value.clone(); rt::le(&c151_0, &c151_1)? && { let c151_2 = rt::g(n::G_NEXT_YEAR); rt::le(&c151_1, &c151_2)? } }) {
            continue 'l146;
        }
        return Ok(rt::strip(&rt::method(&v_found, "group", &[V::Int(0)], &[])?)?);
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__a_lone_price: rt::Sig = rt::Sig { name: "_a_lone_price", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The reply that asks for the figure a doubt is about, or None when it is not that doubt.
pub fn asks_for_the_figure(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_doubt = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_money = V::Undef;
    let mut v_measured = V::Undef;
    let mut v_spans = V::Undef;
    let mut v_spoken = V::Undef;
    let mut v_span = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_single = V::Undef;
    let mut v_options = V::Undef;
    if !rt::contains(&rt::g(n::G_QUANTITY_WORDS), &rt::index(&v_doubt, rt::k(K + 42 /* word */))?)? {
        return Ok(V::None);
    }
    let w152 = self::_doubt_ranges(&[v_said.clone()])?;
    let u152 = rt::unpack(&w152, 2)?;
    v_money = u152[0].clone();
    v_measured = u152[1].clone();
    if rt::contains(&rt::g(n::G_MONEY_DOUBTS), &rt::index(&v_doubt, rt::k(K + 42 /* word */))?)? {
        v_spans = v_money.clone();
        if !rt::truthy(&v_spans) {
            v_spoken = V::list({ let mut l153: Vec<V> = Vec::new();
            for x154 in rt::iter(&v_measured)? {
            let v_span = x154;
            if !rt::truthy(&rt::get(&rt::g(n::G_UNIT_WORDS), &rt::get(&v_span, rt::k(K + 15 /* unit */))?)?) { continue; }
            l153.push(v_span.clone());
            }
l153 });
            if rt::truthy(&v_spoken) {
                v_span = rt::index(&v_spoken, &V::Int(0))?;
                v_unit = rt::index(&rt::g(n::G_UNIT_WORDS), &rt::index(&v_span, rt::k(K + 15 /* unit */))?)?;
                return Ok(crate::compose::pick(&[V::list({ let mut l155: Vec<V> = Vec::new();
                for x156 in rt::iter(&rt::g(n::G_A_RANGE_THAT_IS_NOT_A_PRICE))? {
                let v_line = x156;
                l155.push(rt::method(&v_line, "format", &[], &[("span", rt::index(&v_span, rt::k(K + 16 /* text */))?), ("unit", v_unit.clone())])?);
                }
l155 }), { let mut d157 = rt::Dict::default();
rt::dict_put(&mut d157, rt::k(K + 25 /* turns */).clone(), V::list(vec![{ let mut d158 = rt::Dict::default();
rt::dict_put(&mut d158, rt::k(K + 28 /* bot */).clone(), v_said.clone())?;
V::dict(d158) }]))?;
V::dict(d157) }, v_said.clone()])?);
            }
            v_single = self::_a_lone_price(&[v_said.clone()])?;
            if rt::truthy(&v_single) {
                return Ok(crate::compose::pick(&[V::list({ let mut l159: Vec<V> = Vec::new();
                for x160 in rt::iter(&rt::g(n::G_THE_PRICE_IT_GAVE))? {
                let v_line = x160;
                l159.push(rt::method(&v_line, "format", &[], &[("span", v_single.clone())])?);
                }
l159 }), { let mut d161 = rt::Dict::default();
rt::dict_put(&mut d161, rt::k(K + 25 /* turns */).clone(), V::list(vec![{ let mut d162 = rt::Dict::default();
rt::dict_put(&mut d162, rt::k(K + 28 /* bot */).clone(), v_said.clone())?;
V::dict(d162) }]))?;
V::dict(d161) }, v_said.clone()])?);
            }
            if (rt::truthy(&v_measured) && (rt::contains(&rt::g(n::G_SAID_LOW), &rt::index(&v_doubt, rt::k(K + 42 /* word */))?)? || rt::contains(&rt::g(n::G_SAID_HIGH), &rt::index(&v_doubt, rt::k(K + 42 /* word */))?)?)) {
                v_span = rt::index(&rt::index(&v_measured, &V::Int(0))?, rt::k(K + 16 /* text */))?;
                v_options = if rt::contains(&rt::g(n::G_SAID_LOW), &rt::index(&v_doubt, rt::k(K + 42 /* word */))?)? { rt::g(n::G_BELOW_THE_RANGE) } else { rt::g(n::G_ABOVE_THE_RANGE) };
                return Ok(crate::compose::pick(&[V::list({ let mut l163: Vec<V> = Vec::new();
                for x164 in rt::iter(&v_options)? {
                let v_line = x164;
                l163.push(rt::method(&v_line, "format", &[], &[("span", v_span.clone())])?);
                }
l163 }), { let mut d165 = rt::Dict::default();
rt::dict_put(&mut d165, rt::k(K + 25 /* turns */).clone(), V::list(vec![{ let mut d166 = rt::Dict::default();
rt::dict_put(&mut d166, rt::k(K + 28 /* bot */).clone(), v_said.clone())?;
V::dict(d166) }]))?;
V::dict(d165) }, v_said.clone()])?);
            }
            if rt::truthy(&v_measured) {
                return Ok(V::None);
            }
            return Ok(crate::compose::pick(&[rt::b(B::list, &[rt::g(n::G_NO_PRICE_SAID)], &[])?, { let mut d167 = rt::Dict::default();
rt::dict_put(&mut d167, rt::k(K + 25 /* turns */).clone(), V::list(vec![{ let mut d168 = rt::Dict::default();
rt::dict_put(&mut d168, rt::k(K + 28 /* bot */).clone(), v_said.clone())?;
V::dict(d168) }]))?;
V::dict(d167) }, v_said.clone()])?);
        }
    } else {
        v_spans = { let o169 = v_money.clone(); if rt::truthy(&o169) { o169 } else { v_measured.clone() } };
    }
    if !rt::truthy(&v_spans) {
        return Ok(V::None);
    }
    v_span = rt::index(&v_spans, &V::Int(0))?;
    if rt::truthy(&rt::index(&v_span, rt::k(K + 14 /* money */))?) {
        v_options = rt::g(n::G_ASKS_FOR_A_PRICE);
    } else {
        if rt::contains(&rt::g(n::G_SAID_LOW), &rt::index(&v_doubt, rt::k(K + 42 /* word */))?)? {
            v_options = rt::g(n::G_BELOW_THE_RANGE);
        } else {
            if rt::contains(&rt::g(n::G_SAID_HIGH), &rt::index(&v_doubt, rt::k(K + 42 /* word */))?)? {
                v_options = rt::g(n::G_ABOVE_THE_RANGE);
            } else {
                v_options = rt::g(n::G_THE_RANGE_ITSELF);
            }
        }
    }
    return Ok(crate::compose::pick(&[V::list({ let mut l170: Vec<V> = Vec::new();
    for x171 in rt::iter(&v_options)? {
    let v_line = x171;
    l170.push(rt::method(&v_line, "format", &[], &[("span", rt::index(&v_span, rt::k(K + 16 /* text */))?)])?);
    }
l170 }), { let mut d172 = rt::Dict::default();
rt::dict_put(&mut d172, rt::k(K + 25 /* turns */).clone(), V::list(vec![{ let mut d173 = rt::Dict::default();
rt::dict_put(&mut d173, rt::k(K + 28 /* bot */).clone(), v_said.clone())?;
V::dict(d173) }]))?;
V::dict(d172) }, v_said.clone()])?);
}
static SIG_asks_for_the_figure: rt::Sig = rt::Sig { name: "asks_for_the_figure", params: &["doubt", "said"], positional: 2, vararg: false, kwarg: false };

/// (the doubt, the answer it is about, that answer's turn) or None.
pub fn _doubt_and_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_doubt = V::Undef;
    let mut v_said = V::Undef;
    let mut v_at = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    v_doubt = self::_doubt(&[v_clean.clone()])?;
    if !rt::truthy(&v_doubt) {
        return Ok(V::None);
    }
    let w174 = self::_answer_before(&[v_memory.clone(), V::None])?;
    let u174 = rt::unpack(&w174, 2)?;
    v_said = u174[0].clone();
    v_at = u174[1].clone();
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::get(&v_doubt, rt::k(K + 50 /* subject */))?) && !rt::truthy(&self::_the_answer_is_about(&[v_said.clone(), rt::index(&v_doubt, rt::k(K + 50 /* subject */))?])?)) {
        return Ok(V::None);
    }
    return Ok(V::tuple(vec![v_doubt.clone(), v_said.clone(), v_at.clone()]));
}
static SIG__doubt_and_answer: rt::Sig = rt::Sig { name: "_doubt_and_answer", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether the answer's opening is about the thing the figure in the line is for.
///
/// Only the opening sentence, which is where a price answer names what it is pricing, and only a
/// word they share: "a haircut" is the "cut" of "A cut is usually £15 to £35 in a salon".
pub fn _the_answer_is_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_subject = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    let mut v_there = V::Undef;
    v_words = V::list({ let mut l175: Vec<V> = Vec::new();
    for x176 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), rt::lower(&self::_the_opening_sentence(&[v_said.clone()])?)?], &[])?)? {
    let v_word = x176;
    if !rt::ge(&V::int(rt::len(&v_word)?), &V::Int(3))? { continue; }
    l175.push(v_word.clone());
    }
l175 });
    'l179: for x177 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o178 = v_subject.clone(); if rt::truthy(&o178) { o178 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)? {
        v_word = x177;
        if rt::lt(&V::int(rt::len(&v_word)?), &V::Int(3))? {
            continue 'l179;
        }
        'l181: for x180 in rt::iter(&v_words)? {
            v_there = x180;
            if (rt::contains(&v_there, &v_word)? || rt::contains(&v_word, &v_there)?) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__the_answer_is_about: rt::Sig = rt::Sig { name: "_the_answer_is_about", params: &["said", "subject"], positional: 2, vararg: false, kwarg: false };

/// True for a doubt word that says "that" and no more ("normal", "ok", "reasonable", "fine").
///
/// These are about the thing being usual or the advice standing, and the memory store reads the
/// figure that came with them. "is that normal" after "its gone up to 90 a month" is about the
/// bill, not about placing 90 in a range, so the figure read for it stays with main's narrow one:
/// the turns after the answer, which is where a quote given as its own line lands ("what does a
/// plumber charge" / "I was quoted 300" / "is that normal", still judged). A word that names the
/// doubt itself ("is that a lot", "is that enough") reads the answer's own turn and one turn back
/// as well, because that is where the price they are being charged usually sits and nothing else
/// reads it.
pub fn _only_says_that(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_doubt = a[0].clone();
    return Ok(V::Bool(!rt::contains(&rt::g(n::G_QUANTITY_WORDS), &rt::get(&v_doubt, rt::k(K + 42 /* word */))?)?));
}
static SIG__only_says_that: rt::Sig = rt::Sig { name: "_only_says_that", params: &["doubt"], positional: 1, vararg: false, kwarg: false };

/// The price ranges the knowledge base gives for this thing, or () when it gives none.
///
/// The facts are already written down for "how much does a haircut cost", and the person asking
/// "is £40 a lot for a haircut" wants the same range with their own figure placed in it. So the
/// subject they named is put to the knowledge base as the price question it is, and the ranges in
/// that answer are the yardstick. Nothing is guessed: a subject the base has no price for comes
/// back empty, and the line is left to the modules that know better.
pub fn _the_usuals(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_subject = a[0].clone();
    let mut v_short = V::Undef;
    let mut v_question = V::Undef;
    let mut v_found = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_money = V::Undef;
    let mut v__ = V::Undef;
    v_short = rt::method(&rt::g(n::G_FOR_THE_ARTICLE), "sub", &[rt::k(K + 1 /*  */).clone(), rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::str(&{ let o182 = v_subject.clone(); if rt::truthy(&o182) { o182 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?], &[])?;
    if (!rt::truthy(&v_short) || rt::gt(&V::int(rt::len(&rt::split(&v_short)?)?), &V::Int(4))?) {
        return Ok(rt::k(K + 75).clone());
    }
    let r183: Result<(), rt::Exc> = 't183: {
        let _ = rt::tr!('t183, rt::import_from(crate::knowledge::ID, "lookup"));
        Ok(())
    };
    if let Err(e183) = r183 {
        {
            return Ok(rt::k(K + 75).clone());
        }
    }
    'l185: for x184 in rt::iter(&V::tuple(vec![rt::rem(rt::k(K + 76 /* how much does a %s cost */), &v_short)?, rt::rem(rt::k(K + 77 /* how much does %s cost */), &v_short)?, rt::rem(rt::k(K + 78 /* how much is a %s */), &v_short)?]))? {
        v_question = x184;
        let r186: Result<(), rt::Exc> = 't186: {
            v_found = rt::tr!('t186, crate::knowledge::lookup::find(&[{ let mut d187 = rt::Dict::default();
rt::tr!('t186, rt::dict_put(&mut d187, rt::k(K + 79 /* clean */).clone(), v_question.clone()));
rt::tr!('t186, rt::dict_put(&mut d187, rt::k(K + 80 /* words */).clone(), rt::tr!('t186, rt::split(&v_question))));
V::dict(d187) }, V::None, V::None, V::Bool(false)]));
            Ok(())
        };
        if let Err(e186) = r186 {
            {
                continue 'l185;
            }
        }
        if rt::is_none(&v_found) {
            continue 'l185;
        }
        v_reply = rt::b(B::getattr_, &[v_found.clone(), rt::k(K + 81 /* reply */).clone(), V::None], &[])?;
        if rt::truthy(&rt::b(B::callable, &[v_reply.clone()], &[])?) {
            let r188: Result<(), rt::Exc> = 't188: {
                v_reply = rt::tr!('t188, rt::call(&v_reply.clone(), &[V::dict(rt::Dict::default()), { let mut d190 = rt::Dict::default();
rt::tr!('t188, rt::dict_put(&mut d190, rt::k(K + 79 /* clean */).clone(), v_question.clone()));
rt::tr!('t188, rt::dict_put(&mut d190, rt::k(K + 80 /* words */).clone(), rt::tr!('t188, rt::split(&v_question))));
V::dict(d190) }], &[]));
                Ok(())
            };
            if let Err(e188) = r188 {
                {
                    continue 'l185;
                }
            }
        }
        let w191 = self::_doubt_ranges(&[self::_the_opening_sentence(&[v_reply.clone()])?])?;
        let u191 = rt::unpack(&w191, 2)?;
        v_money = u191[0].clone();
        v__ = u191[1].clone();
        if rt::truthy(&v_money) {
            return Ok(rt::b(B::tuple, &[v_money.clone()], &[])?);
        }
    }
    return Ok(rt::k(K + 75).clone());
}
static SIG__the_usuals: rt::Sig = rt::Sig { name: "_the_usuals", params: &["subject"], positional: 1, vararg: false, kwarg: false };

/// The first sentence of an answer, which is where a price answer states its price.
///
/// The range a verdict is put against has to be the price of the thing asked about, and an answer
/// holds other ranges further down that are about something else: the car insurance card has no
/// price in its first sentence and "a new driver pays £1,500 to £2,500 in the first year" in its
/// third, so reading the whole card made "is 350 a lot for car insurance" a quote for a new driver.
pub fn _the_opening_sentence(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_mark = V::Undef;
    let mut v_cut = V::Undef;
    v_text = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::str(&{ let o192 = v_reply.clone(); if rt::truthy(&o192) { o192 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    'l194: for x193 in rt::iter(rt::k(K + 82))? {
        v_mark = x193;
        v_cut = rt::method(&v_text, "find", &[v_mark.clone()], &[])?;
        if rt::gt(&v_cut, &V::Int(0))? {
            v_text = rt::slice(&v_text, &V::None, &v_cut, &V::None)?;
        }
    }
    return Ok(v_text.clone());
}
static SIG__the_opening_sentence: rt::Sig = rt::Sig { name: "_the_opening_sentence", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// The verdict on a figure the person brought with them, or None when nothing can judge it.
pub fn _judged_on_its_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_doubt = a[0].clone();
    let mut v_spans = V::Undef;
    let mut v_span = V::Undef;
    let mut v_value = V::Undef;
    let mut v_low = V::Undef;
    let mut v_high = V::Undef;
    let mut v_enough = V::Undef;
    let mut v_options = V::Undef;
    if (!rt::truthy(&v_doubt) || rt::is_none(&rt::get(&v_doubt, rt::k(K + 49 /* value */))?)) {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::get(&v_doubt, rt::k(K + 50 /* subject */))?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::get(&v_doubt, rt::k(K + 15 /* unit */))?) {
        return Ok(V::None);
    }
    v_spans = self::_the_usuals(&[rt::index(&v_doubt, rt::k(K + 50 /* subject */))?])?;
    if !rt::truthy(&v_spans) {
        return Ok(V::None);
    }
    v_span = rt::index(&v_spans, &V::Int(0))?;
    let p195_0 = rt::index(&v_doubt, rt::k(K + 49 /* value */))?;
    let p195_1 = rt::index(&v_span, rt::k(K + 11 /* low */))?;
    let p195_2 = rt::index(&v_span, rt::k(K + 12 /* high */))?;
    v_value = p195_0;
    v_low = p195_1;
    v_high = p195_2;
    v_enough = V::Bool(rt::eq_str(&rt::index(&v_doubt, rt::k(K + 42 /* word */))?, "enough"));
    if { let c196_0 = v_low.clone(); let c196_1 = v_value.clone(); rt::le(&c196_0, &c196_1)? && { let c196_2 = v_high.clone(); rt::le(&c196_1, &c196_2)? } } {
        v_options = if rt::truthy(&v_enough) { rt::g(n::G_ENOUGH_FOR_THE_THING) } else { rt::g(n::G_RIGHT_FOR_THE_THING) };
    } else {
        if rt::gt(&v_value, &v_high)? {
            v_options = if rt::truthy(&v_enough) { rt::g(n::G_ENOUGH_FOR_THE_THING) } else { rt::g(n::G_HIGH_FOR_THE_THING) };
        } else {
            v_options = if rt::truthy(&v_enough) { rt::g(n::G_SHORT_FOR_THE_THING) } else { rt::g(n::G_LOW_FOR_THE_THING) };
        }
    }
    v_options = self::_the_side_decides(&[v_options.clone(), v_doubt.clone(), v_value.clone(), v_low.clone(), v_high.clone(), rt::g(n::G_LOW_FOR_THE_THING), rt::g(n::G_THE_LOW_SIDE_FOUND_FOR_THE_THING)])?;
    return Ok(crate::compose::pick(&[V::list({ let mut l197: Vec<V> = Vec::new();
    for x198 in rt::iter(&v_options)? {
    let v_line = x198;
    l197.push(rt::method(&v_line, "format", &[], &[("thing", rt::index(&v_doubt, rt::k(K + 50 /* subject */))?), ("span", rt::index(&v_span, rt::k(K + 16 /* text */))?)])?);
    }
l197 }), { let mut d199 = rt::Dict::default();
rt::dict_put(&mut d199, rt::k(K + 25 /* turns */).clone(), V::list(vec![{ let mut d200 = rt::Dict::default();
rt::dict_put(&mut d200, rt::k(K + 28 /* bot */).clone(), rt::index(&v_span, rt::k(K + 16 /* text */))?)?;
V::dict(d200) }]))?;
V::dict(d199) }, rt::index(&v_span, rt::k(K + 16 /* text */))?])?);
}
static SIG__judged_on_its_subject: rt::Sig = rt::Sig { name: "_judged_on_its_subject", params: &["doubt"], positional: 1, vararg: false, kwarg: false };

/// The thing the conversation is on, as "a chicken", or "" when nothing says.
pub fn _the_thing_the_chat_is_on(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = V::Undef;
    let mut v_ref = V::Undef;
    let mut v_key = V::Undef;
    let mut v_thing = V::Undef;
    v_understood = if rt::isa(&v_memory, &[B::dict]) { rt::get(&{ let o202 = v_memory.clone(); if rt::truthy(&o202) { o202 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 83 /* understood */))? } else { V::None };
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_ref = rt::get(&v_understood, rt::k(K + 84 /* ref */))?;
    if rt::isa(&v_ref, &[B::dict]) {
        'l204: for x203 in rt::iter(rt::k(K + 85))? {
            v_key = x203;
            v_thing = rt::strip(&rt::str(&{ let o205 = rt::get(&v_ref, &v_key)?; if rt::truthy(&o205) { o205 } else { rt::k(K + 1 /*  */).clone() } }))?;
            if (rt::truthy(&v_thing) && !rt::contains(&rt::g(n::G__POINTS_AT_IT), &rt::lower(&v_thing)?)?) {
                return Ok(if rt::truthy(&rt::method(&rt::g(n::G_FOR_THE_ARTICLE), "match", &[v_thing.clone()], &[])?) { v_thing.clone() } else { rt::add(rt::k(K + 86 /* a  */), &v_thing)? });
            }
        }
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__the_thing_the_chat_is_on: rt::Sig = rt::Sig { name: "_the_thing_the_chat_is_on", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The doubt about the figure, about the thing the chat is on when the line names none.
///
/// "im cooking a chicken" then "is 4 pounds a lot for one" names no thing of its own, and the
/// thing on the table is the chicken: the price row for a chicken is what the figure is judged
/// against, and without it the reply is a paragraph about shopping around.
pub fn _the_doubt_with_its_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_doubt = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_thing = V::Undef;
    v_doubt = self::_doubt(&[v_clean.clone()])?;
    if (!rt::truthy(&v_doubt) || rt::is_none(&rt::get(&v_doubt, rt::k(K + 49 /* value */))?) || !rt::truthy(&rt::get(&v_doubt, rt::k(K + 14 /* money */))?)) {
        return Ok(v_doubt.clone());
    }
    v_subject = rt::strip(&rt::str(&{ let o206 = rt::get(&v_doubt, rt::k(K + 50 /* subject */))?; if rt::truthy(&o206) { o206 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if (rt::truthy(&v_subject) && !rt::contains(&rt::g(n::G__POINTS_AT_IT), &rt::lower(&v_subject)?)?) {
        return Ok(v_doubt.clone());
    }
    v_thing = self::_the_thing_the_chat_is_on(&[v_memory.clone()])?;
    if rt::truthy(&v_thing) {
        v_doubt = rt::b(B::dict, &[v_doubt.clone()], &[("subject", v_thing.clone())])?;
    }
    return Ok(v_doubt.clone());
}
static SIG__the_doubt_with_its_thing: rt::Sig = rt::Sig { name: "_the_doubt_with_its_thing", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the line names both a figure and the thing it is for, and the base has a range.
///
/// Only when the answer before it holds no range of its own: a doubt straight after an answer
/// with a range in it is judged on that answer first ("how much does a haircut cost" / "is 40 a
/// lot for a haircut" is the answer's £15 to £35, not a second lookup), and this is what answers
/// the line when there is nothing above it to judge against. Only when the knowledge base does not
/// answer the line on its own words: "is 400 enough for a bike" reaches the bike price row, and
/// its answer is better than a comparison.
pub fn _its_own_subject_judges_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_doubt = V::Undef;
    let mut v_said = V::Undef;
    let mut v__ = V::Undef;
    v_doubt = self::_the_doubt_with_its_thing(&[v_clean.clone(), v_memory.clone()])?;
    if (!rt::truthy(&v_doubt) || !rt::truthy(&rt::get(&v_doubt, rt::k(K + 50 /* subject */))?) || rt::is_none(&rt::get(&v_doubt, rt::k(K + 49 /* value */))?)) {
        return Ok(V::Bool(false));
    }
    let w208 = self::_answer_before(&[if rt::isa(&v_memory, &[B::dict]) { v_memory.clone() } else { V::dict(rt::Dict::default()) }, V::None])?;
    let u208 = rt::unpack(&w208, 2)?;
    v_said = u208[0].clone();
    v__ = u208[1].clone();
    if (rt::truthy(&v_said) && rt::truthy(&self::_the_answer_is_about(&[v_said.clone(), rt::index(&v_doubt, rt::k(K + 50 /* subject */))?])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_a_card_answers(&[rt::str(&{ let o209 = v_clean.clone(); if rt::truthy(&o209) { o209 } else { rt::k(K + 1 /*  */).clone() } })])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::is_none(&self::_judged_on_its_subject(&[v_doubt.clone()])?)));
}
static SIG__its_own_subject_judges_it: rt::Sig = rt::Sig { name: "_its_own_subject_judges_it", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether the knowledge base answers this line on its own words.
pub fn _a_card_answers(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let r210: Result<(), rt::Exc> = 't210: {
        let _ = rt::tr!('t210, rt::import_from(crate::knowledge::ID, "lookup"));
        Ok(())
    };
    if let Err(e210) = r210 {
        {
            return Ok(V::Bool(false));
        }
    }
    let r211: Result<(), rt::Exc> = 't211: {
        return Ok(V::Bool(!rt::is_none(&rt::tr!('t211, crate::knowledge::lookup::find(&[{ let mut d212 = rt::Dict::default();
rt::tr!('t211, rt::dict_put(&mut d212, rt::k(K + 79 /* clean */).clone(), v_text.clone()));
rt::tr!('t211, rt::dict_put(&mut d212, rt::k(K + 80 /* words */).clone(), rt::tr!('t211, rt::split(&v_text))));
V::dict(d212) }, V::None, V::None, V::Bool(false)])))));
        Ok(())
    };
    if let Err(e211) = r211 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__a_card_answers: rt::Sig = rt::Sig { name: "_a_card_answers", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line is a doubt this module answers, with an answer it can be judged by.
///
/// This is the claim `bot/modules/chat.py` makes as it comes: the doubt about the answer on the
/// table, or a figure the person brought with its own thing ("is 800 enough for a long weekend in
/// Lisbon"), which `_its_own_subject_judges_it` answers from that thing's own price row. A figure
/// the memory store judges in its own words is claimed too: that sentence is the reply, and the
/// claim is what keeps the turn from falling through to a module that says the paragraph again.
pub fn judges_a_figure(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    return Ok({ let o213 = self::judges_the_figure_on_the_table(&[v_clean.clone(), v_memory.clone()])?; if rt::truthy(&o213) { o213 } else { self::_its_own_subject_judges_it(&[v_clean.clone(), v_memory.clone()])? } });
}
static SIG_judges_a_figure: rt::Sig = rt::Sig { name: "judges_a_figure", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the line is a doubt about the figure the answer on the table already named.
///
/// The narrower claim, and the one `bot/modules/answers.py` stands down for: it is a line whose
/// answer is the comparison with the range the bot has just given ("my boiler service is 90
/// pounds" / "is that a lot"), and that module's card would say the whole price range over again
/// instead of answering. A line that names its own thing is not this: "is 800 enough for a long
/// weekend in Lisbon" has a trip row of its own, and the row is better than a verdict here.
///
/// It is narrow on purpose. A
/// doubt that only says "that" ("is that enough") may be about a figure the person gave in their
/// own words, and the memory store reads a figure that came with a unit against the answer's
/// range already (`bot/modules/memory_store.py:_enough_reply`), so a measured figure stays with
/// it. What is left is the price the person gave ("my boiler service is 90 pounds", "is that a
/// lot"), which nothing else reads - the store's own words for it are "enough", "too much" and
/// "about right", and a price held up and called "a lot" fell between the two of them and came
/// back as "What were you quoted?", a question about a figure they had just given - and the
/// figure named in the doubt itself ("is 3500 too much") or typed between the answer and the
/// doubt ("how much does a boiler cost", "2400", "is that a lot").
pub fn judges_the_figure_on_the_table(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    return Ok(V::Bool(!rt::is_none(&self::_the_verdict_for_the_table(&[v_clean.clone(), v_memory.clone()])?)));
}
static SIG_judges_the_figure_on_the_table: rt::Sig = rt::Sig { name: "judges_the_figure_on_the_table", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether the person's own figure was given as a frequency ("3 times a week").
pub fn _a_rate_of_theirs(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 25 /* turns */))? } else { V::None };
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(V::Bool(false));
    }
    'l215: for x214 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_turns, &rt::neg(&rt::g(n::G_LOOK_BACK))?, &V::None, &V::None)?], &[])?)? {
        v_turn = x214;
        v_said = if rt::isa(&v_turn, &[B::dict]) { rt::get(&v_turn, rt::k(K + 64 /* user */))? } else { rt::k(K + 1 /*  */).clone() };
        if rt::truthy(&rt::method(&rt::g(n::G_A_RATE_OF_THEIRS), "search", &[rt::str(&{ let o216 = v_said.clone(); if rt::truthy(&o216) { o216 } else { rt::k(K + 1 /*  */).clone() } })], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_rate_of_theirs: rt::Sig = rt::Sig { name: "_a_rate_of_theirs", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The verdict on the figure the answer on the table named, or None.
///
/// Never the question back, which is a reply but not a verdict: the claim above is this verdict,
/// and a line with no figure in it and no answer to say which is not claimed.
pub fn _the_verdict_for_the_table(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_read = V::Undef;
    let mut v_doubt = V::Undef;
    let mut v_said = V::Undef;
    let mut v_at = V::Undef;
    let mut v_held = V::Undef;
    let mut v_figured = V::Undef;
    let mut v_before = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_span = V::Undef;
    let mut v_converted = V::Undef;
    let mut v_moved = V::Undef;
    let mut v_mine = V::Undef;
    v_read = self::_doubt_and_answer(&[v_clean.clone(), v_memory.clone()])?;
    if !rt::truthy(&v_read) {
        return Ok(V::None);
    }
    let w217 = v_read.clone();
    let u217 = rt::unpack(&w217, 3)?;
    v_doubt = u217[0].clone();
    v_said = u217[1].clone();
    v_at = u217[2].clone();
    if (rt::is_none(&rt::index(&v_doubt, rt::k(K + 49 /* value */))?) && rt::contains(&rt::g(n::G_PLACES_A_FIGURE), &rt::get(&v_doubt, rt::k(K + 42 /* word */))?)?) {
        v_held = self::_figure_since(&[v_memory.clone(), v_at.clone(), self::_only_says_that(&[v_doubt.clone()])?])?;
        if (rt::truthy(&v_held) && rt::truthy(&rt::index(&v_held, rt::k(K + 15 /* unit */))?)) {
            v_figured = self::_figure_of_the_answer(&[v_memory.clone(), v_at.clone()])?;
            if rt::truthy(&v_figured) {
                v_doubt = rt::b(B::dict, &[v_doubt.clone()], &{ let mut w218: Vec<(&'static str, V)> = Vec::new(); w218.extend(rt::keywords(&v_figured)?); w218 })?;
            }
        }
    }
    if rt::is_none(&rt::index(&v_doubt, rt::k(K + 49 /* value */))?) {
        v_before = self::_figure_since(&[v_memory.clone(), v_at.clone(), self::_only_says_that(&[v_doubt.clone()])?])?;
        if !rt::truthy(&v_before) {
            if rt::contains(&rt::g(n::G_MONEY_DOUBTS), &rt::index(&v_doubt, rt::k(K + 42 /* word */))?)? {
                v_asked = self::asks_for_the_figure(&[v_doubt.clone(), v_said.clone()])?;
                if rt::truthy(&v_asked) {
                    return Ok(v_asked.clone());
                }
            }
            return Ok(self::_the_usual_is_the_answer(&[v_doubt.clone(), v_said.clone()])?);
        }
        if (rt::truthy(&rt::index(&v_before, rt::k(K + 15 /* unit */))?) && rt::contains(&rt::g(n::G_TIME_DOUBT), &rt::index(&v_doubt, rt::k(K + 42 /* word */))?)?) {
            v_span = self::_the_span(&[v_doubt.clone(), v_said.clone(), rt::default(n::G__the_span, 2)])?;
            v_converted = self::_in_the_unit(&[rt::index(&v_before, rt::k(K + 49 /* value */))?, rt::index(&v_before, rt::k(K + 15 /* unit */))?, if rt::truthy(&v_span) { rt::get(&v_span, rt::k(K + 15 /* unit */))? } else { rt::k(K + 1 /*  */).clone() }])?;
            if !rt::is_none(&v_converted) {
                return Ok(self::_judged(&[rt::b(B::dict, &[v_doubt.clone()], &[("value", v_converted.clone()), ("money", V::Bool(false)), ("unit", rt::get(&v_span, rt::k(K + 15 /* unit */))?), ("rate", V::Bool(false))])?, v_said.clone(), rt::default(n::G__judged, 2)])?);
            }
        }
        if rt::truthy(&rt::index(&v_before, rt::k(K + 15 /* unit */))?) {
            return Ok(V::None);
        }
        v_doubt = rt::b(B::dict, &[v_doubt.clone()], &{ let mut w219: Vec<(&'static str, V)> = Vec::new(); w219.extend(rt::keywords(&v_before)?); w219 })?;
    }
    v_moved = self::_the_answer_about_this_figure(&[v_doubt.clone(), v_memory.clone(), v_at.clone()])?;
    if rt::is_none(&v_moved) {
        return Ok(V::None);
    }
    let w220 = v_moved.clone();
    let u220 = rt::unpack(&w220, 2)?;
    v_said = u220[0].clone();
    v_at = u220[1].clone();
    if (!rt::truthy(&rt::get(&v_doubt, rt::k(K + 15 /* unit */))?) && rt::truthy(&self::_a_rate_of_theirs(&[v_memory.clone()])?)) {
        v_span = self::_the_span(&[v_doubt.clone(), v_said.clone(), rt::default(n::G__the_span, 2)])?;
        if (!rt::is_none(&v_span) && rt::truthy(&self::_a_stretch_of_time(&[rt::get(&v_span, rt::k(K + 15 /* unit */))?])?)) {
            return Ok(V::None);
        }
    }
    v_mine = self::_judged(&[v_doubt.clone(), v_said.clone(), self::_the_person_words(&[v_memory.clone(), v_clean.clone()])?])?;
    if rt::is_none(&v_mine) {
        return Ok(V::None);
    }
    return Ok({ let o221 = self::_the_price_verdict(&[v_clean.clone(), v_memory.clone()])?; if rt::truthy(&o221) { o221 } else { v_mine.clone() } });
}
static SIG__the_verdict_for_the_table: rt::Sig = rt::Sig { name: "_the_verdict_for_the_table", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// The memory store's judgement of the figure on the table, when it is the better reply.
///
/// `bot/memory/price.py` has read a price held up against the answer before it since before this
/// module existed, and where the figure is outside the range its pools say so and say what to do
/// about it ("250 is over the £60 to £120 the usual price comes to, so it is worth a second
/// quote"), in the answer's own words. That is the reply, and the reading stands down for it.
///
/// Only when the figure is *outside* the range: inside it the store's line is "That is about
/// right", which does not answer "is that a lot", and the yes or no the person asked for is the
/// whole of what is left to say ("No, that is fine: the usual is £60 to £120"). Imported here
/// because the store is the memory's and this module is the composer's.
pub fn _the_price_verdict(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let r222: Result<(), rt::Exc> = 't222: {
        let _ = rt::tr!('t222, rt::import_from(crate::memory::ID, "price"));
        Ok(())
    };
    if let Err(e222) = r222 {
        {
            return Ok(V::None);
        }
    }
    let r223: Result<(), rt::Exc> = 't223: {
        v_said = { let o224 = rt::tr!('t223, crate::memory::price::judged(&[v_clean.clone(), v_memory.clone()])); if rt::truthy(&o224) { o224 } else { V::None } };
        Ok(())
    };
    if let Err(e223) = r223 {
        {
            return Ok(V::None);
        }
    }
    if (!rt::truthy(&v_said) || !rt::truthy(&self::_the_store_found_it_outside(&[v_clean.clone(), v_memory.clone(), V::Module(crate::memory::price::ID)])?)) {
        return Ok(V::None);
    }
    return Ok(v_said.clone());
}
static SIG__the_price_verdict: rt::Sig = rt::Sig { name: "_the_price_verdict", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether the figure the store judged is outside the range it judged it against.
///
/// The store's own reading is asked, so the two never disagree about which range is meant: it is
/// the same answer and the same figure. When anything about it cannot be read, the answer is yes,
/// because the store's sentence is the one main gives and the reading has nothing better to add.
pub fn _the_store_found_it_outside(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_a_price = a[2].clone();
    let mut v_mine = V::Undef;
    let mut v__said = V::Undef;
    let mut v_answers = V::Undef;
    let mut v_aim = V::Undef;
    let r225: Result<(), rt::Exc> = 't225: {
        let w226 = rt::tr!('t225, rt::method(&v_a_price, "_the_price_they_mean", &[v_clean.clone(), v_memory.clone()], &[]));
        let u226 = rt::tr!('t225, rt::unpack(&w226, 2));
        v_mine = u226[0].clone();
        v__said = u226[1].clone();
        if !rt::truthy(&v_mine) {
            return Ok(V::Bool(true));
        }
        v_answers = rt::tr!('t225, rt::method(&v_a_price, "_answers_in", &[rt::tr!('t225, rt::get(&v_memory, rt::k(K + 25 /* turns */)))], &[]));
        v_aim = rt::tr!('t225, rt::method(&v_a_price, "_the_range_that_is_about_it", &[v_answers.clone(), v_mine.clone(), rt::tr!('t225, rt::method(&v_a_price, "_the_period_they_said", &[v_clean.clone(), v_memory.clone()], &[]))], &[]));
        if rt::is_none(&v_aim) {
            return Ok(V::Bool(true));
        }
        return Ok(V::Bool(!{ let c227_0 = rt::tr!('t225, rt::index(&v_aim, &V::Int(0))); let c227_1 = v_mine.clone(); rt::tr!('t225, rt::le(&c227_0, &c227_1)) && { let c227_2 = rt::tr!('t225, rt::index(&v_aim, &V::Int(1))); rt::tr!('t225, rt::le(&c227_1, &c227_2)) } }));
        Ok(())
    };
    if let Err(e225) = r225 {
        {
            return Ok(V::Bool(true));
        }
    }
    unreachable!();
}
static SIG__the_store_found_it_outside: rt::Sig = rt::Sig { name: "_the_store_found_it_outside", params: &["clean", "memory", "a_price"], positional: 3, vararg: false, kwarg: false };

/// The reply to a line that only asks whether a figure is a lot, enough or about right.
pub fn reply_to_a_doubt(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_verdict = V::Undef;
    let mut v_read = V::Undef;
    let mut v_doubt = V::Undef;
    let mut v_said = V::Undef;
    let mut v_at = V::Undef;
    let mut v_before = V::Undef;
    v_verdict = self::_the_verdict_for_the_table(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_verdict) {
        return Ok(v_verdict.clone());
    }
    v_read = self::_doubt_and_answer(&[v_clean.clone(), v_memory.clone()])?;
    if !rt::truthy(&v_read) {
        if !rt::truthy(&self::_its_own_subject_judges_it(&[v_clean.clone(), v_memory.clone()])?) {
            return Ok(V::None);
        }
        return Ok(self::_judged_on_its_subject(&[self::_the_doubt_with_its_thing(&[v_clean.clone(), v_memory.clone()])?])?);
    }
    let w228 = v_read.clone();
    let u228 = rt::unpack(&w228, 3)?;
    v_doubt = u228[0].clone();
    v_said = u228[1].clone();
    v_at = u228[2].clone();
    if !rt::is_none(&rt::index(&v_doubt, rt::k(K + 49 /* value */))?) {
        return Ok(V::None);
    }
    v_before = self::_figure_since(&[v_memory.clone(), v_at.clone(), self::_only_says_that(&[v_doubt.clone()])?])?;
    if (!rt::truthy(&v_before) || rt::truthy(&rt::index(&v_before, rt::k(K + 15 /* unit */))?)) {
        return Ok(if !rt::truthy(&v_before) { self::asks_for_the_figure(&[v_doubt.clone(), v_said.clone()])? } else { V::None });
    }
    return Ok(V::None);
}
static SIG_reply_to_a_doubt: rt::Sig = rt::Sig { name: "reply_to_a_doubt", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// (the answer, its index) the figure is about, or None when no answer can hold it.
///
/// The answer found first is the newest with a range in it, which is usually the right one. A
/// figure in another league from its ranges means the turn in between changed subject, so the
/// answer the figure is about is the one back that could hold it, and the figure has to be found
/// again around that answer.
pub fn _the_answer_about_this_figure(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_doubt = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_at = a[2].clone();
    let mut v_value = V::Undef;
    let mut v_said = V::Undef;
    let mut v_found_at = V::Undef;
    let mut v_again = V::Undef;
    v_value = rt::get(&v_doubt, rt::k(K + 49 /* value */))?;
    if rt::is_none(&v_value) {
        return Ok(V::None);
    }
    let w229 = self::_answer_before(&[v_memory.clone(), v_value.clone()])?;
    let u229 = rt::unpack(&w229, 2)?;
    v_said = u229[0].clone();
    v_found_at = u229[1].clone();
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    if rt::eq(&v_found_at, &v_at) {
        return Ok(V::tuple(vec![v_said.clone(), v_at.clone()]));
    }
    v_again = self::_figure_since(&[v_memory.clone(), v_found_at.clone(), self::_only_says_that(&[v_doubt.clone()])?])?;
    if rt::truthy(&v_again) {
        let _ = rt::method(&v_doubt, "update", &[v_again.clone()], &[])?;
    }
    return Ok(V::tuple(vec![v_said.clone(), v_found_at.clone()]));
}
static SIG__the_answer_about_this_figure: rt::Sig = rt::Sig { name: "_the_answer_about_this_figure", params: &["doubt", "memory", "at"], positional: 3, vararg: false, kwarg: false };

/// The figure as it is said back: 45 with "month" is "45 a month", 6 with "miles" is "6 miles".
pub fn _figure_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_number = a[0].clone();
    let mut v_unit = a[1].clone();
    let mut v_mark = a[2].clone();
    let mut v_text = V::Undef;
    v_text = rt::rem(rt::k(K + 61 /* %s%s */), &V::tuple(vec![v_mark.clone(), v_number.clone()]))?;
    if !rt::truthy(&v_unit) {
        return Ok(v_text.clone());
    }
    if (rt::contains(&rt::g(n::G_A_PERIOD), &v_unit)? && rt::contains(rt::k(K + 87), &v_unit)?) {
        return Ok(rt::rem(rt::k(K + 88 /* %s a %s */), &V::tuple(vec![v_text.clone(), v_unit.clone()]))?);
    }
    return Ok(rt::add(&v_text, &self::_unit(&[v_unit.clone()])?)?);
}
static SIG__figure_words: rt::Sig = rt::Sig { name: "_figure_words", params: &["number", "unit", "mark"], positional: 3, vararg: false, kwarg: false };

/// The last figure the person gave in their own words, as (number, unit, text, money), or None.
///
/// The figure a doubt is about is usually the one they said just before it ("its 45 a month" /
/// "is that a lot"), and it is theirs: nothing is read out of the bot's own lines here, because
/// the bot's lines are the yardstick and there is no yardstick in this case.
pub fn _their_figure(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_back = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_seen = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    let mut v_words = V::Undef;
    let mut v_value = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_money = V::Undef;
    let mut v_text = V::Undef;
    v_turns = rt::get(&v_memory, rt::k(K + 25 /* turns */))?;
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(V::None);
    }
    v_seen = V::Int(0);
    'l231: for x230 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_turn = x230;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l231;
        }
        v_said = rt::str(&{ let o232 = rt::get(&v_turn, rt::k(K + 64 /* user */))?; if rt::truthy(&o232) { o232 } else { rt::k(K + 1 /*  */).clone() } });
        if !rt::truthy(&v_said) {
            continue 'l231;
        }
        let z233 = V::Int(1);
        rt::iadd(&mut v_seen, &z233)?;
        if rt::gt(&v_seen, &v_back)? {
            break 'l231;
        }
        v_found = V::None;
        'l235: for x234 in rt::iter(&rt::method(&rt::g(n::G_THEIR_FIGURE), "finditer", &[v_said.clone()], &[])?)? {
            v_found = x234;
        }
        if !rt::truthy(&v_found) {
            v_words = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), rt::lower(&v_said)?], &[])?], &[])?;
            if (!rt::meets(&v_words, &rt::g(n::G_A_BILL))? && !rt::truthy(&rt::method(&rt::g(n::G_A_MONEY_PHRASE), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 89 /* [\\u00a3$\\u20ac] */).clone(), v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_PRICE_VERB), "search", &[rt::lower(&v_said)?], &[])?)) {
                continue 'l231;
            }
            'l237: for x236 in rt::iter(&rt::method(&rt::g(n::G_THEIR_NUMBER), "finditer", &[v_said.clone()], &[])?)? {
                v_found = x236;
            }
            if !rt::truthy(&v_found) {
                continue 'l231;
            }
        }
        v_value = rt::b(B::float, &[rt::method(&rt::method(&v_found, "group", &[rt::k(K + 30 /* number */).clone()], &[])?, "replace", &[rt::k(K + 31 /* , */).clone(), rt::k(K + 1 /*  */).clone()], &[])?], &[])?;
        v_unit = rt::lower(&{ let o238 = rt::get(&rt::method(&v_found, "groupdict", &[], &[])?, rt::k(K + 15 /* unit */))?; if rt::truthy(&o238) { o238 } else { rt::k(K + 1 /*  */).clone() } })?;
        if ({ let c239_0 = rt::g(n::G_YEAR); let c239_1 = v_value.clone(); rt::le(&c239_0, &c239_1)? && { let c239_2 = rt::g(n::G_NEXT_YEAR); rt::le(&c239_1, &c239_2)? } } && !rt::truthy(&rt::method(&v_found, "group", &[rt::k(K + 13 /* mark */).clone()], &[])?) && !rt::contains(rt::k(K + 90), &v_unit)?) {
            continue 'l231;
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_AN_AGE), "match", &[rt::lower(&rt::strip(&v_said)?)?], &[])?) || rt::truthy(&rt::b(B::re_search, &[rt::k(K + 91 /* \\b(?:years?|yrs?|months?)\\s+old\\b */).clone(), rt::lower(&v_said)?], &[])?)) {
            continue 'l231;
        }
        v_words = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), rt::lower(&v_said)?], &[])?], &[])?;
        v_money = { let o243 = V::Bool(rt::truthy(&rt::method(&v_found, "group", &[rt::k(K + 13 /* mark */).clone()], &[])?)); if rt::truthy(&o243) { o243 } else { { let o242 = V::Bool(rt::contains(&rt::g(n::G_MONEY_WORDS), &v_unit)?); if rt::truthy(&o242) { o242 } else { { let o241 = V::Bool(rt::meets(&v_words, &rt::g(n::G_A_BILL))?); if rt::truthy(&o241) { o241 } else { { let o240 = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_MONEY_PHRASE), "search", &[v_said.clone()], &[])?)); if rt::truthy(&o240) { o240 } else { V::Bool((!rt::truthy(&v_unit) && rt::truthy(&rt::method(&rt::g(n::G_A_PRICE_VERB), "search", &[rt::lower(&v_said)?], &[])?))) } } } } } } } };
        v_text = self::_figure_words(&[rt::method(&v_found, "group", &[rt::k(K + 30 /* number */).clone()], &[])?, v_unit.clone(), { let o244 = rt::method(&v_found, "group", &[rt::k(K + 13 /* mark */).clone()], &[])?; if rt::truthy(&o244) { o244 } else { rt::k(K + 1 /*  */).clone() } }])?;
        return Ok(V::tuple(vec![v_value.clone(), v_unit.clone(), v_text.clone(), v_money.clone()]));
    }
    return Ok(V::None);
}
static SIG__their_figure: rt::Sig = rt::Sig { name: "_their_figure", params: &["memory", "back"], positional: 2, vararg: false, kwarg: false };

/// Whether the bot's own last line already put the figure against a threshold.
pub fn _already_judged(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 25 /* turns */))? } else { V::None };
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(V::Bool(false));
    }
    'l246: for x245 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_turn = x245;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l246;
        }
        v_said = rt::str(&{ let o247 = rt::get(&v_turn, rt::k(K + 28 /* bot */))?; if rt::truthy(&o247) { o247 } else { rt::k(K + 1 /*  */).clone() } });
        if !rt::truthy(&v_said) {
            continue 'l246;
        }
        return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_ALREADY_JUDGED), "search", &[v_said.clone()], &[])?)));
    }
    return Ok(V::Bool(false));
}
static SIG__already_judged: rt::Sig = rt::Sig { name: "_already_judged", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// (value, unit, text, money) for a bare doubt with the person's own figure and no range.
///
/// Bare is the whole of it: the doubt says "that", and the figure is the one the person said the
/// turn before ("its 45 a month" / "is that a lot"). A doubt that names its own figure ("is 120
/// pounds too much to spend") is not this reader's line - the composer's price check reads it, and
/// it says more than this can.
pub fn _a_bare_doubt(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_doubt = V::Undef;
    let mut v_said_line = V::Undef;
    let mut v_match = V::Undef;
    let mut v_said = V::Undef;
    let mut v__at = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    v_doubt = self::_doubt(&[v_clean.clone()])?;
    if rt::is_none(&v_doubt) {
        v_said_line = rt::method(&rt::lower(&rt::strip(&rt::str(&{ let o248 = v_clean.clone(); if rt::truthy(&o248) { o248 } else { rt::k(K + 1 /*  */).clone() } }))?)?, "rstrip", &[rt::k(K + 92 /* ?!.  */).clone()], &[])?;
        v_match = rt::method(&rt::g(n::G_BARE_CEILING), "match", &[v_said_line.clone()], &[])?;
        if !rt::truthy(&v_match) {
            return Ok(V::None);
        }
        v_doubt = { let mut d249 = rt::Dict::default();
rt::dict_put(&mut d249, rt::k(K + 42 /* word */).clone(), rt::method(&v_match, "group", &[rt::k(K + 42 /* word */).clone()], &[])?)?;
rt::dict_put(&mut d249, rt::k(K + 49 /* value */).clone(), V::None)?;
rt::dict_put(&mut d249, rt::k(K + 15 /* unit */).clone(), rt::k(K + 1 /*  */).clone())?;
rt::dict_put(&mut d249, rt::k(K + 14 /* money */).clone(), V::Bool(false))?;
V::dict(d249) };
    }
    if !rt::contains(&rt::g(n::G_A_CEILING), &rt::index(&v_doubt, rt::k(K + 42 /* word */))?)? {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_MONEY_WORD), "search", &[rt::str(&{ let o250 = v_clean.clone(); if rt::truthy(&o250) { o250 } else { rt::k(K + 1 /*  */).clone() } })], &[])?) {
        return Ok(V::None);
    }
    let w251 = self::_answer_before(&[v_memory.clone(), V::None])?;
    let u251 = rt::unpack(&w251, 2)?;
    v_said = u251[0].clone();
    v__at = u251[1].clone();
    if rt::truthy(&v_said) {
        return Ok(V::None);
    }
    if !rt::is_none(&rt::index(&v_doubt, rt::k(K + 49 /* value */))?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_already_judged(&[v_memory.clone()])?) {
        return Ok(V::None);
    }
    return Ok(self::_their_figure(&[v_memory.clone(), V::Int(1)])?);
}
static SIG__a_bare_doubt: rt::Sig = rt::Sig { name: "_a_bare_doubt", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// The honest reply to a doubt with nothing behind it to judge the figure against.
pub fn reply_to_a_bare_doubt(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_read = V::Undef;
    let mut v__value = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_text = V::Undef;
    let mut v_money = V::Undef;
    let mut v_options = V::Undef;
    v_read = self::_a_bare_doubt(&[v_clean.clone(), v_memory.clone()])?;
    if !rt::truthy(&v_read) {
        return Ok(V::None);
    }
    let w252 = v_read.clone();
    let u252 = rt::unpack(&w252, 4)?;
    v__value = u252[0].clone();
    v_unit = u252[1].clone();
    v_text = u252[2].clone();
    v_money = u252[3].clone();
    if rt::truthy(&v_money) {
        v_options = rt::g(n::G_A_PRICE_NEXT_TO);
    } else {
        if rt::contains(&rt::g(n::G_A_DISTANCE), &v_unit)? {
            v_options = rt::g(n::G_A_JOURNEY_IS_TIME);
        } else {
            if rt::contains(&rt::g(n::G_A_STRETCH), &v_unit)? {
                v_options = rt::g(n::G_A_STRETCH_OF_TIME);
            } else {
                v_options = rt::g(n::G_THE_REST_IS_UNSURE);
            }
        }
    }
    return Ok(crate::compose::pick(&[V::list({ let mut l253: Vec<V> = Vec::new();
    for x254 in rt::iter(&v_options)? {
    let v_line = x254;
    l253.push(rt::method(&v_line, "format", &[], &[("said", v_text.clone())])?);
    }
l253 }), { let mut d255 = rt::Dict::default();
rt::dict_put(&mut d255, rt::k(K + 25 /* turns */).clone(), V::list(vec![{ let mut d256 = rt::Dict::default();
rt::dict_put(&mut d256, rt::k(K + 93 /* t */).clone(), v_text.clone())?;
V::dict(d256) }]))?;
V::dict(d255) }, v_text.clone()])?);
}
static SIG_reply_to_a_bare_doubt: rt::Sig = rt::Sig { name: "reply_to_a_bare_doubt", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// The reading in the line, checked against the range in the answer just given.
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_judged = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_read = V::Undef;
    let mut v_value = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_said = V::Undef;
    let mut v_span = V::Undef;
    let mut v_low = V::Undef;
    let mut v_high = V::Undef;
    let mut v_says_unit = V::Undef;
    let mut v_span_text = V::Undef;
    let mut v_where = V::Undef;
    let mut v_step = V::Undef;
    let mut v_line = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_AN_AGE), "match", &[rt::strip(&rt::str(&{ let o257 = v_clean.clone(); if rt::truthy(&o257) { o257 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?) {
        return Ok(V::None);
    }
    v_judged = self::reply_to_a_doubt(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_judged) {
        return Ok(v_judged.clone());
    }
    v_bare = self::reply_to_a_bare_doubt(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_bare) {
        return Ok(v_bare.clone());
    }
    v_read = self::_number(&[v_clean.clone()])?;
    if rt::is_none(&v_read) {
        return Ok(V::None);
    }
    let w258 = v_read.clone();
    let u258 = rt::unpack(&w258, 2)?;
    v_value = u258[0].clone();
    v_unit = u258[1].clone();
    v_said = self::_said(&[v_memory.clone(), v_clean.clone()])?;
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    v_span = self::_range(&[v_said.clone()])?;
    if rt::is_none(&v_span) {
        return Ok(V::None);
    }
    let w259 = v_span.clone();
    let u259 = rt::unpack(&w259, 3)?;
    v_low = u259[0].clone();
    v_high = u259[1].clone();
    v_says_unit = u259[2].clone();
    if (rt::truthy(&v_unit) && rt::truthy(&v_says_unit) && !rt::truthy(&self::_same_measure(&[v_unit.clone(), v_says_unit.clone()])?)) {
        return Ok(V::None);
    }
    v_span_text = rt::rem(rt::k(K + 17 /* %s to %s%s */), &V::tuple(vec![self::_say(&[v_low.clone()])?, self::_say(&[v_high.clone()])?, self::_unit(&[v_says_unit.clone()])?]))?;
    v_where = self::_where(&[v_value.clone(), v_low.clone(), v_high.clone(), v_says_unit.clone()])?;
    if rt::eq_str(&v_where, "inside") {
        return Ok(self::pick_inside(&[v_value.clone(), v_span_text.clone(), v_said.clone()])?);
    }
    v_step = self::_step(&[v_said.clone()])?;
    if rt::eq_str(&v_where, "below") {
        v_line = rt::rem(rt::k(K + 94 /* %s is under the %s it should be */), &V::tuple(vec![self::_say(&[v_value.clone()])?, v_span_text.clone()]))?;
        if rt::truthy(&v_step) {
            return Ok(rt::rem(rt::k(K + 95 /* %s: %s. */), &V::tuple(vec![v_line.clone(), rt::method(&v_step, "rstrip", &[rt::k(K + 70 /* . */).clone()], &[])?]))?);
        }
        return Ok(rt::add(&v_line, rt::k(K + 96 /*  - that is the thing to put right. */))?);
    }
    return Ok(rt::rem(rt::k(K + 97), &V::tuple(vec![self::_say(&[v_value.clone()])?, v_span_text.clone()]))?);
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

pub fn pick_inside(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_span_text = a[1].clone();
    let mut v_said = a[2].clone();
    let mut v_options = V::Undef;
    v_options = V::list({ let mut l260: Vec<V> = Vec::new();
    for x261 in rt::iter(&rt::g(n::G_INSIDE))? {
    let v_line = x261;
    l260.push(rt::method(&v_line, "format", &[], &[("value", self::_say(&[v_value.clone()])?), ("span", v_span_text.clone())])?);
    }
l260 });
    return Ok(crate::compose::pick(&[v_options.clone(), { let mut d262 = rt::Dict::default();
rt::dict_put(&mut d262, rt::k(K + 25 /* turns */).clone(), V::list(vec![{ let mut d263 = rt::Dict::default();
rt::dict_put(&mut d263, rt::k(K + 28 /* bot */).clone(), v_said.clone())?;
V::dict(d263) }]))?;
V::dict(d262) }, v_said.clone()])?);
}
static SIG_pick_inside: rt::Sig = rt::Sig { name: "pick_inside", params: &["value", "span_text", "said"], positional: 3, vararg: false, kwarg: false };

/// The figure in the line the answer was given to, when the answer can hold it.
///
/// "my boiler pressure is 1 bar" is answered with the card that says what the pressure should be
/// (1 to 1.5 bar), and the next line is "is that too low". The figure the doubt is about came in
/// the line the answer answers, before the doubt, so a read that only looks forward asks the
/// person for a figure they have just typed out.
///
/// Only a figure the answer can be held against is read there: a price where the answer states a
/// price range, a reading where it states a range in the same unit. A bare number is not put
/// against a measured range at all - "my heating bill was 200 a month" under the boiler card put
/// 200 against "55 to 60C" and came back "yes, a bit much" - so a bare number is only read where
/// the answer's own range is a price, which is the only kind of figure it can be there.
pub fn _figure_of_the_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_at = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    let mut v_figure = V::Undef;
    let mut v_money = V::Undef;
    let mut v_measured = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 25 /* turns */))? } else { V::None };
    if (!rt::isa(&v_turns, &[B::list]) || !{ let c264_0 = V::Int(0); let c264_1 = v_at.clone(); rt::le(&c264_0, &c264_1)? && { let c264_2 = V::int(rt::len(&v_turns)?); rt::lt(&c264_1, &c264_2)? } }) {
        return Ok(V::None);
    }
    v_turn = rt::index(&v_turns, &v_at)?;
    if !rt::isa(&v_turn, &[B::dict]) {
        return Ok(V::None);
    }
    v_said = rt::str(&{ let o265 = rt::get(&v_turn, rt::k(K + 64 /* user */))?; if rt::truthy(&o265) { o265 } else { rt::k(K + 1 /*  */).clone() } });
    v_found = rt::b(B::list, &[rt::method(&rt::g(n::G_FIGURE), "finditer", &[v_said.clone()], &[])?], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    v_figure = self::_the_figure_in(&[v_said.clone(), rt::index(&v_found, &V::Int(-1))?])?;
    if !rt::truthy(&v_figure) {
        return Ok(V::None);
    }
    let w266 = self::_doubt_ranges(&[rt::get(&v_turn, rt::k(K + 28 /* bot */))?])?;
    let u266 = rt::unpack(&w266, 2)?;
    v_money = u266[0].clone();
    v_measured = u266[1].clone();
    if rt::truthy(&rt::index(&v_figure, rt::k(K + 15 /* unit */))?) {
        if !{ let mut r267 = false;
        'g267: for x268 in rt::iter(&v_measured)? {
        let v_span = x268;
        if rt::eq(&rt::index(&v_span, rt::k(K + 15 /* unit */))?, &rt::index(&v_figure, rt::k(K + 15 /* unit */))?) { r267 = true; break 'g267; }
        }
r267 } {
            return Ok(V::None);
        }
    } else {
        if rt::truthy(&rt::index(&v_figure, rt::k(K + 14 /* money */))?) {
            if !rt::truthy(&v_money) {
                return Ok(V::None);
            }
        } else {
            if (rt::truthy(&v_measured) || !rt::truthy(&v_money)) {
                return Ok(V::None);
            }
        }
    }
    return Ok(v_figure.clone());
}
static SIG__figure_of_the_answer: rt::Sig = rt::Sig { name: "_figure_of_the_answer", params: &["memory", "at"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G__topics, rt::import_from(crate::memory::ID, "topics")?);
    rt::gset(n::G__verdict, rt::import_from(crate::compose::ID, "verdict")?);
    rt::gset(n::G_NUMBER, rt::pattern(rt::k(K + 98 /* (?<![\\w.,])(-?\\d+(?:\\.\\d+)?)(?!\\d|[.,]\\d) */), &V::Int(0))?);
    rt::gset(n::G_UNIT, rt::pattern(rt::k(K + 99), &V::Int(0))?);
    rt::gset(n::G_RANGE, rt::pattern(rt::k(K + 100), &V::Int(2))?);
    rt::gset(n::G_MEASURED, rt::b(B::frozenset, &[rt::k(K + 101).clone()], &[])?);
    rt::gset(n::G_CARRIED, rt::b(B::frozenset, &[rt::k(K + 102).clone()], &[])?);
    rt::gset(n::G_QUESTION, rt::pattern(rt::k(K + 103), &V::Int(0))?);
    rt::gset(n::G__number, rt::def(&SIG__number, vec![], self::_number));
    rt::gset(n::G__range, rt::def(&SIG__range, vec![], self::_range));
    rt::gset(n::G__say, rt::def(&SIG__say, vec![], self::_say));
    rt::gset(n::G__unit, rt::def(&SIG__unit, vec![], self::_unit));
    rt::gset(n::G_NUMBER_WORDS, rt::k(K + 104).clone());
    rt::gset(n::G_WORD_NUMBERS, rt::method(rt::k(K + 105 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_NUMBER_WORDS, "NUMBER_WORDS")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?);
    rt::gset(n::G_WORD_RANGE, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 106 /* (?:between\\s+)?\\b( */), &rt::g_checked(n::G_WORD_NUMBERS, "WORD_NUMBERS")?)?, rt::k(K + 107 /* )\\b\\s*(?:and|to|\\u2013|-)\\s*( */))?, &rt::g_checked(n::G_WORD_NUMBERS, "WORD_NUMBERS")?)?, rt::k(K + 108 /* )\\b\\s*([a-z%]{1,10})?\\b */))?, &V::Int(2))?);
    rt::gset(n::G__word_number, rt::def(&SIG__word_number, vec![], self::_word_number));
    rt::gset(n::G_PLURALS, rt::k(K + 109).clone());
    rt::gset(n::G__plural, rt::def(&SIG__plural, vec![], self::_plural));
    rt::gset(n::G_STOP_AFTER, rt::b(B::frozenset, &[rt::k(K + 110).clone()], &[])?);
    rt::gset(n::G__usual_unit, rt::def(&SIG__usual_unit, vec![V::Undef, V::None], self::_usual_unit));
    rt::gset(n::G__add_measured, rt::def(&SIG__add_measured, vec![V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, V::None, rt::k(K + 1 /*  */).clone()], self::_add_measured));
    rt::gset(n::G__same_measure, rt::def(&SIG__same_measure, vec![], self::_same_measure));
    rt::gset(n::G__where, rt::def(&SIG__where, vec![], self::_where));
    rt::gset(n::G__step, rt::def(&SIG__step, vec![], self::_step));
    rt::gset(n::G_SHORT, V::Int(6));
    rt::gset(n::G__said, rt::def(&SIG__said, vec![], self::_said));
    rt::gset(n::G_AN_AGE, rt::pattern(rt::k(K + 111), &V::Int(2))?);
    rt::gset(n::G_LEADING, rt::k(K + 112).clone());
    rt::gset(n::G_ASKS, rt::b(B::frozenset, &[rt::k(K + 113).clone()], &[])?);
    rt::gset(n::G_SUBJECTS, rt::k(K + 114).clone());
    rt::gset(n::G_MONEY_DOUBTS, rt::b(B::frozenset, &[rt::k(K + 115).clone()], &[])?);
    rt::gset(n::G_QUANTITY_WORDS, rt::b(B::frozenset, &[rt::k(K + 116).clone()], &[])?);
    rt::gset(n::G_TIME_DOUBT, rt::b(B::frozenset, &[rt::k(K + 117).clone()], &[])?);
    rt::gset(n::G_DOUBT_WORDS, rt::bit_or(&rt::g_checked(n::G_QUANTITY_WORDS, "QUANTITY_WORDS")?, &rt::b(B::frozenset, &[rt::k(K + 118).clone()], &[])?)?);
    rt::gset(n::G_BARE_DOUBTS, rt::sub(&rt::g_checked(n::G_QUANTITY_WORDS, "QUANTITY_WORDS")?, &rt::const_set(rt::k(K + 119), false))?);
    rt::gset(n::G_WORD_ALIAS, rt::k(K + 120).clone());
    rt::gset(n::G_TAILS, rt::k(K + 121).clone());
    rt::gset(n::G_TAG_ASK, rt::pattern(rt::k(K + 122), &V::Int(0))?);
    rt::gset(n::G_FOR_THE_THING, rt::pattern(rt::k(K + 123), &V::Int(2))?);
    rt::gset(n::G_FOR_THE_ARTICLE, rt::pattern(rt::k(K + 124 /* ^(?:a|an|the|my|our)  */), &V::Int(2))?);
    rt::gset(n::G_POINTING_AT_SOMETHING, rt::b(B::frozenset, &[rt::k(K + 125).clone()], &[])?);
    rt::gset(n::G_POINTING_ONE, rt::pattern(rt::k(K + 126 /* \\b(?:one|ones)$ */), &V::Int(0))?);
    rt::gset(n::G_FIGURE, rt::pattern(rt::k(K + 127 /* (?:(?P<mark>[£$€])\\s?)?(?P<number>\\d[\\d,]*(?:\\.\\d+)?) */), &V::Int(0))?);
    rt::gset(n::G_DOUBT_UNITS, rt::b(B::frozenset, &[rt::k(K + 128).clone()], &[])?);
    rt::gset(n::G_PLACES_A_FIGURE, rt::sub(&rt::g_checked(n::G_QUANTITY_WORDS, "QUANTITY_WORDS")?, &rt::const_set(rt::k(K + 129), false))?);
    rt::gset(n::G_A_GAUGE_UNIT, rt::b(B::frozenset, &[rt::k(K + 130).clone()], &[])?);
    rt::gset(n::G_PER_UNIT, rt::pattern(rt::k(K + 131), &V::Int(0))?);
    rt::gset(n::G_DOUBT_UNIT, rt::pattern(rt::k(K + 132), &V::Int(0))?);
    rt::gset(n::G_UNIT_ALIAS, rt::k(K + 133).clone());
    rt::gset(n::G_MONEY_WORDS, rt::b(B::frozenset, &[rt::k(K + 134).clone()], &[])?);
    rt::gset(n::G_MONEY_RANGE, rt::pattern(&rt::add(&rt::add(rt::k(K + 135), &rt::method(rt::k(K + 105 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_MONEY_WORDS, "MONEY_WORDS")?], &[])?], &[])?)?, rt::k(K + 136 /* )?\\b */))?, &V::Int(0))?);
    rt::gset(n::G_YEAR, V::Int(1900));
    rt::gset(n::G_NEXT_YEAR, V::Int(2100));
    rt::gset(n::G__the_figure_in_the_doubt, rt::def(&SIG__the_figure_in_the_doubt, vec![], self::_the_figure_in_the_doubt));
    rt::gset(n::G__doubt, rt::def(&SIG__doubt, vec![], self::_doubt));
    rt::gset(n::G__doubt_ranges, rt::def(&SIG__doubt_ranges, vec![], self::_doubt_ranges));
    rt::gset(n::G_AN_AGE_AFTER, rt::pattern(rt::k(K + 137 /* ^[\\s,|\\-]{0,3}(?:years?|months?|weeks?|days?)?\\s*olds?\\b */), &V::Int(2))?);
    rt::gset(n::G__an_age, rt::def(&SIG__an_age, vec![], self::_an_age));
    rt::gset(n::G__money, rt::def(&SIG__money, vec![V::Undef, rt::k(K + 45 /* £ */).clone()], self::_money));
    rt::gset(n::G_TOO_MUCH_WORDS, rt::b(B::frozenset, &[rt::k(K + 138).clone()], &[])?);
    rt::gset(n::G_ABOUT_RIGHT, rt::k(K + 139).clone());
    rt::gset(n::G_NOT_TOO_LITTLE, rt::k(K + 140).clone());
    rt::gset(n::G_NOT_TOO_MUCH, rt::k(K + 141).clone());
    rt::gset(n::G_ON_THE_HIGH_SIDE, rt::k(K + 142).clone());
    rt::gset(n::G_NOT_TOO_LONG, rt::k(K + 143).clone());
    rt::gset(n::G_NOT_TOO_LONG_INSIDE, rt::k(K + 144).clone());
    rt::gset(n::G_NOT_TOO_SHORT, rt::k(K + 145).clone());
    rt::gset(n::G_ON_THE_LONG_SIDE, rt::k(K + 146).clone());
    rt::gset(n::G_ON_THE_SHORT_SIDE, rt::k(K + 147).clone());
    rt::gset(n::G_ABOVE_THE_USUAL, rt::k(K + 148).clone());
    rt::gset(n::G_ENOUGH, rt::k(K + 149).clone());
    rt::gset(n::G_ON_THE_LOW_SIDE, rt::k(K + 150).clone());
    rt::gset(n::G_THE_LOW_SIDE_FOUND, rt::k(K + 151).clone());
    rt::gset(n::G_UNDER_THE_USUAL, rt::k(K + 152).clone());
    rt::gset(n::G_MORE_THAN_ENOUGH, rt::k(K + 153).clone());
    rt::gset(n::G__SAME_JOB, rt::pattern(rt::k(K + 154 /* \\b(?:if|when|with|unless|once|where|should)\\b */), &V::Int(2))?);
    rt::gset(n::G__A_RATE, rt::pattern(rt::k(K + 155), &V::Int(2))?);
    rt::gset(n::G__SAYS_NOTHING_ABOUT_THE_TIER, rt::b(B::frozenset, &[rt::split(rt::k(K + 156))?], &[])?);
    rt::gset(n::G__they_named_the_tier, rt::def(&SIG__they_named_the_tier, vec![], self::_they_named_the_tier));
    rt::gset(n::G__the_range_for, rt::def(&SIG__the_range_for, vec![V::Undef, V::Undef, V::Undef, rt::k(K + 1 /*  */).clone()], self::_the_range_for));
    rt::gset(n::G__the_person_words, rt::def(&SIG__the_person_words, vec![V::Undef, rt::k(K + 1 /*  */).clone()], self::_the_person_words));
    rt::gset(n::G__the_span, rt::def(&SIG__the_span, vec![V::Undef, V::Undef, rt::k(K + 1 /*  */).clone()], self::_the_span));
    rt::gset(n::G_TOO_LITTLE_WORDS, rt::b(B::frozenset, &[rt::k(K + 157).clone()], &[])?);
    rt::gset(n::G__the_side_asked, rt::def(&SIG__the_side_asked, vec![], self::_the_side_asked));
    rt::gset(n::G__the_side_decides, rt::def(&SIG__the_side_decides, vec![], self::_the_side_decides));
    rt::gset(n::G__judged, rt::def(&SIG__judged, vec![V::Undef, V::Undef, rt::k(K + 1 /*  */).clone()], self::_judged));
    rt::gset(n::G__BUYS, rt::pattern(rt::k(K + 158), &V::Int(2))?);
    rt::gset(n::G__ASIDE_ENDS, rt::pattern(rt::k(K + 159 /* [,.;:()]|\\s+\\band\\s+(?:£|\\d)|\\s+\\u2014\\s+|\\s+-\\s+|\\s+but\\s+ */), &V::Int(2))?);
    rt::gset(n::G__the_band_aside, rt::def(&SIG__the_band_aside, vec![], self::_the_band_aside));
    rt::gset(n::G__with_the_aside, rt::def(&SIG__with_the_aside, vec![], self::_with_the_aside));
    rt::gset(n::G_LOOK_BACK, V::Int(3));
    rt::gset(n::G_SAME_LEAGUE, V::Float(100.0));
    rt::gset(n::G_DAYS_IN, { let mut d269 = rt::Dict::default();
rt::dict_put(&mut d269, rt::k(K + 160 /* minute */).clone(), rt::div(&V::Int(1), &V::Float(1440.0))?)?;
rt::dict_put(&mut d269, rt::k(K + 161 /* min */).clone(), rt::div(&V::Int(1), &V::Float(1440.0))?)?;
rt::dict_put(&mut d269, rt::k(K + 162 /* hour */).clone(), rt::div(&V::Int(1), &V::Float(24.0))?)?;
rt::dict_put(&mut d269, rt::k(K + 163 /* hr */).clone(), rt::div(&V::Int(1), &V::Float(24.0))?)?;
rt::dict_put(&mut d269, rt::k(K + 164 /* day */).clone(), V::Float(1.0))?;
rt::dict_put(&mut d269, rt::k(K + 165 /* week */).clone(), V::Float(7.0))?;
rt::dict_put(&mut d269, rt::k(K + 166 /* month */).clone(), V::Float(30.0))?;
rt::dict_put(&mut d269, rt::k(K + 167 /* year */).clone(), V::Float(365.0))?;
V::dict(d269) });
    rt::gset(n::G__in_the_unit, rt::def(&SIG__in_the_unit, vec![], self::_in_the_unit));
    rt::gset(n::G__a_stretch_of_time, rt::def(&SIG__a_stretch_of_time, vec![], self::_a_stretch_of_time));
    rt::gset(n::G_THE_USUAL_NO, rt::k(K + 168).clone());
    rt::gset(n::G__the_usual_is_the_answer, rt::def(&SIG__the_usual_is_the_answer, vec![], self::_the_usual_is_the_answer));
    rt::gset(n::G_A_WORD_FIGURE, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 169 /* \\b( */), &rt::g_checked(n::G_WORD_NUMBERS, "WORD_NUMBERS")?)?, rt::k(K + 170 /* |a|an|couple|few)\\s+( */))?, &rt::method(rt::k(K + 105 /* | */), "join", &[rt::b(B::sorted, &[rt::generator({ let mut l270: Vec<V> = Vec::new();
    for x271 in rt::iter(&rt::g_checked(n::G_DOUBT_UNITS, "DOUBT_UNITS")?)? {
    let v_unit = x271;
    l270.push(rt::b(B::re_escape, &[v_unit.clone()], &[])?);
    }
l270 })], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?)?, rt::k(K + 171 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G_WORD_FIGURE_COUNTS, rt::k(K + 172).clone());
    rt::gset(n::G__a_word_figure, rt::def(&SIG__a_word_figure, vec![], self::_a_word_figure));
    rt::gset(n::G__the_last_figure_in, rt::def(&SIG__the_last_figure_in, vec![], self::_the_last_figure_in));
    rt::gset(n::G__in_the_same_league, rt::def(&SIG__in_the_same_league, vec![], self::_in_the_same_league));
    rt::gset(n::G__answer_before, rt::def(&SIG__answer_before, vec![V::Undef, V::None], self::_answer_before));
    rt::gset(n::G__figure_since, rt::def(&SIG__figure_since, vec![V::Undef, V::Undef, V::Bool(false)], self::_figure_since));
    rt::gset(n::G_A_CLOCK_TIME_BEFORE, rt::pattern(rt::k(K + 173 /* \\b(?:at|by|until|till|til|before|after|past)\\s*$ */), &V::Int(2))?);
    rt::gset(n::G_A_CLOCK_TIME_AFTER, rt::pattern(rt::k(K + 174 /* ^\\s*(?:am|pm|a\\.m|p\\.m|o'?clock)\\b */), &V::Int(2))?);
    rt::gset(n::G__a_clock_time, rt::def(&SIG__a_clock_time, vec![], self::_a_clock_time));
    rt::gset(n::G__the_figure_in, rt::def(&SIG__the_figure_in, vec![], self::_the_figure_in));
    rt::gset(n::G_ASKS_FOR_A_PRICE, rt::k(K + 175).clone());
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_ASKS_FOR_A_FIGURE, rt::k(K + 176).clone());
    rt::gset(n::G_NO_PRICE_SAID, rt::k(K + 177).clone());
    rt::gset(n::G_A_LONE_PRICE, rt::pattern(&rt::add(&rt::add(rt::k(K + 178), &rt::method(rt::k(K + 105 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_MONEY_WORDS, "MONEY_WORDS")?], &[])?], &[])?)?, rt::k(K + 171 /* )\\b */))?, &V::Int(0))?);
    rt::gset(n::G_THE_PRICE_IT_GAVE, rt::k(K + 179).clone());
    rt::gset(n::G__a_lone_price, rt::def(&SIG__a_lone_price, vec![], self::_a_lone_price));
    rt::gset(n::G_A_RANGE_THAT_IS_NOT_A_PRICE, rt::k(K + 180).clone());
    rt::gset(n::G_UNIT_WORDS, rt::k(K + 181).clone());
    rt::gset(n::G_THE_RANGE_ITSELF, rt::k(K + 182).clone());
    rt::gset(n::G_BELOW_THE_RANGE, rt::k(K + 183).clone());
    rt::gset(n::G_ABOVE_THE_RANGE, rt::k(K + 184).clone());
    rt::gset(n::G_SAID_LOW, rt::b(B::frozenset, &[rt::k(K + 185).clone()], &[])?);
    rt::gset(n::G_SAID_HIGH, rt::b(B::frozenset, &[rt::k(K + 186).clone()], &[])?);
    rt::gset(n::G_asks_for_the_figure, rt::def(&SIG_asks_for_the_figure, vec![], self::asks_for_the_figure));
    rt::gset(n::G__doubt_and_answer, rt::def(&SIG__doubt_and_answer, vec![], self::_doubt_and_answer));
    rt::gset(n::G__the_answer_is_about, rt::def(&SIG__the_answer_is_about, vec![], self::_the_answer_is_about));
    rt::gset(n::G__only_says_that, rt::def(&SIG__only_says_that, vec![], self::_only_says_that));
    rt::gset(n::G__the_usuals, rt::def(&SIG__the_usuals, vec![], self::_the_usuals));
    rt::gset(n::G__the_opening_sentence, rt::def(&SIG__the_opening_sentence, vec![], self::_the_opening_sentence));
    rt::gset(n::G_RIGHT_FOR_THE_THING, rt::k(K + 187).clone());
    rt::gset(n::G_HIGH_FOR_THE_THING, rt::k(K + 188).clone());
    rt::gset(n::G_LOW_FOR_THE_THING, rt::k(K + 189).clone());
    rt::gset(n::G_ENOUGH_FOR_THE_THING, rt::k(K + 190).clone());
    rt::gset(n::G_SHORT_FOR_THE_THING, rt::k(K + 191).clone());
    rt::gset(n::G_THE_LOW_SIDE_FOUND_FOR_THE_THING, rt::k(K + 192).clone());
    rt::gset(n::G__judged_on_its_subject, rt::def(&SIG__judged_on_its_subject, vec![], self::_judged_on_its_subject));
    rt::gset(n::G__POINTS_AT_IT, rt::b(B::frozenset, &[rt::split(rt::k(K + 193))?], &[])?);
    rt::gset(n::G__the_thing_the_chat_is_on, rt::def(&SIG__the_thing_the_chat_is_on, vec![], self::_the_thing_the_chat_is_on));
    rt::gset(n::G__the_doubt_with_its_thing, rt::def(&SIG__the_doubt_with_its_thing, vec![], self::_the_doubt_with_its_thing));
    rt::gset(n::G__its_own_subject_judges_it, rt::def(&SIG__its_own_subject_judges_it, vec![], self::_its_own_subject_judges_it));
    rt::gset(n::G__a_card_answers, rt::def(&SIG__a_card_answers, vec![], self::_a_card_answers));
    rt::gset(n::G_judges_a_figure, rt::def(&SIG_judges_a_figure, vec![], self::judges_a_figure));
    rt::gset(n::G_judges_the_figure_on_the_table, rt::def(&SIG_judges_the_figure_on_the_table, vec![], self::judges_the_figure_on_the_table));
    rt::gset(n::G_A_RATE_OF_THEIRS, rt::pattern(rt::k(K + 194), &V::Int(2))?);
    rt::gset(n::G__a_rate_of_theirs, rt::def(&SIG__a_rate_of_theirs, vec![], self::_a_rate_of_theirs));
    rt::gset(n::G__the_verdict_for_the_table, rt::def(&SIG__the_verdict_for_the_table, vec![], self::_the_verdict_for_the_table));
    rt::gset(n::G__the_price_verdict, rt::def(&SIG__the_price_verdict, vec![], self::_the_price_verdict));
    rt::gset(n::G__the_store_found_it_outside, rt::def(&SIG__the_store_found_it_outside, vec![], self::_the_store_found_it_outside));
    rt::gset(n::G_reply_to_a_doubt, rt::def(&SIG_reply_to_a_doubt, vec![], self::reply_to_a_doubt));
    rt::gset(n::G__the_answer_about_this_figure, rt::def(&SIG__the_answer_about_this_figure, vec![], self::_the_answer_about_this_figure));
    rt::gset(n::G_THEIR_FIGURE, rt::pattern(rt::k(K + 195), &V::Int(2))?);
    rt::gset(n::G_THEIR_NUMBER, rt::pattern(rt::k(K + 196), &V::Int(0))?);
    rt::gset(n::G_A_BILL, rt::b(B::frozenset, &[rt::k(K + 197).clone()], &[])?);
    rt::gset(n::G_A_PERIOD, rt::b(B::frozenset, &[rt::k(K + 198).clone()], &[])?);
    rt::gset(n::G_A_MONEY_PHRASE, rt::pattern(rt::k(K + 199), &V::Int(2))?);
    rt::gset(n::G_A_STRETCH, rt::b(B::frozenset, &[rt::k(K + 200).clone()], &[])?);
    rt::gset(n::G_A_DISTANCE, rt::b(B::frozenset, &[rt::k(K + 201).clone()], &[])?);
    rt::gset(n::G__figure_words, rt::def(&SIG__figure_words, vec![V::Undef, V::Undef, rt::k(K + 1 /*  */).clone()], self::_figure_words));
    rt::gset(n::G_A_PRICE_NEXT_TO, rt::k(K + 202).clone());
    rt::gset(n::G_A_JOURNEY_IS_TIME, rt::k(K + 203).clone());
    rt::gset(n::G_A_STRETCH_OF_TIME, rt::k(K + 204).clone());
    rt::gset(n::G_THE_REST_IS_UNSURE, rt::k(K + 205).clone());
    rt::gset(n::G_A_PRICE_VERB, rt::pattern(rt::k(K + 206), &V::Int(2))?);
    rt::gset(n::G__their_figure, rt::def(&SIG__their_figure, vec![V::Undef, V::Int(1)], self::_their_figure));
    rt::gset(n::G_A_MONEY_WORD, rt::pattern(rt::k(K + 207), &V::Int(2))?);
    rt::gset(n::G_BARE_CEILING, rt::pattern(rt::k(K + 208), &V::Int(2))?);
    rt::gset(n::G_A_CEILING, rt::b(B::frozenset, &[rt::k(K + 209).clone()], &[])?);
    rt::gset(n::G_ALREADY_JUDGED, rt::pattern(rt::k(K + 210), &V::Int(2))?);
    rt::gset(n::G__already_judged, rt::def(&SIG__already_judged, vec![], self::_already_judged));
    rt::gset(n::G__a_bare_doubt, rt::def(&SIG__a_bare_doubt, vec![], self::_a_bare_doubt));
    rt::gset(n::G_reply_to_a_bare_doubt, rt::def(&SIG_reply_to_a_bare_doubt, vec![], self::reply_to_a_bare_doubt));
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![], self::reply_for));
    rt::gset(n::G_INSIDE, rt::k(K + 211).clone());
    rt::gset(n::G_pick_inside, rt::def(&SIG_pick_inside, vec![], self::pick_inside));
    rt::gset(n::G__figure_of_the_answer, rt::def(&SIG__figure_of_the_answer, vec![], self::_figure_of_the_answer));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    init_1()?;
    Ok(())
}
