//! Generated from `bot/memory/saving.py` by tools/py2rs.py.
//!
//! A saving goal carries its own arithmetic, and the sum is a follow-up waiting to happen.
//!
//! People say the goal before they say the date: "i want to save 2000 pounds" and then "by june".
//! Both lines on their own name nothing to work out - a goal is a statement, and a date is a date -
//! so neither reached the money entry, and the chat module answered the goal with "start with the
//! smallest version of it, not the whole thing", which is advice about a habit and says nothing
//! about money; the date after it got "got it - is there anything you'd like a hand with".
//!
//! The two lines are one question, and the knowledge base already knows how to answer it: the sum,
//! the date and the weeks left give the weekly figure. This module reads that question:
//!
//! * a saving goal with a sum in it is that question, with the date if the line carries one;
//! * a line that is only a date ("by june", "actually make that by april") is the same question
//!   about the sum the person named a turn or two ago;
//! * nothing else is a saving question, so every other line passes.
//!
//! What it hands back is a plain question in the person's own terms, which `bot/modules/answers.py`
//! answers from `bot/knowledge/money.py`.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 372;
const K: u32 = 61598;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 28606;
    pub const G_SAVING: u32 = 28607;
    pub const G_SUM: u32 = 28608;
    pub const G_NOT_A_POT: u32 = 28609;
    pub const G_BARE_FIGURE: u32 = 28610;
    pub const G_MONTHS: u32 = 28611;
    pub const G_NAMED_WHEN: u32 = 28612;
    pub const G_WHEN_WORDS: u32 = 28613;
    pub const G_END_OF: u32 = 28614;
    pub const G_DATE: u32 = 28615;
    pub const G_CORRECTING: u32 = 28616;
    pub const G_END_OF_RELATIVE: u32 = 28617;
    pub const G_BARE_END_OF_RELATIVE: u32 = 28618;
    pub const G_BARE_DATE: u32 = 28619;
    pub const G_ALREADY: u32 = 28620;
    pub const G_INTENT: u32 = 28621;
    pub const G_PAST_SAVING: u32 = 28622;
    pub const G_HELD: u32 = 28623;
    pub const G__a_sum: u32 = 28624;
    pub const G__a_date: u32 = 28625;
    pub const G__month_of: u32 = 28626;
    pub const G_TOGETHER: u32 = 28627;
    pub const G__two_sums_added: u32 = 28628;
    pub const G_HELD_SAID: u32 = 28629;
    pub const G_FURTHER_SAID: u32 = 28630;
    pub const G__pounds: u32 = 28631;
    pub const G_the_pot_and_the_rest: u32 = 28632;
    pub const G_POT_REPORTED: u32 = 28633;
    pub const G_ALREADY_HELD: u32 = 28634;
    pub const G_ALREADY_AFTER: u32 = 28635;
    pub const G_AIM_AT_A_SUM: u32 = 28636;
    pub const G_BY_A_DATE: u32 = 28637;
    pub const G_the_pot_said_alone: u32 = 28638;
    pub const G_AT_A_FIGURE: u32 = 28639;
    pub const G_the_pot_they_are_on: u32 = 28640;
    pub const G_A_RATE: u32 = 28641;
    pub const G__a_rate: u32 = 28642;
    pub const G__the_pot_they_are_on: u32 = 28643;
    pub const G_HOW_FAR_OFF: u32 = 28644;
    pub const G_NEED_A_FIGURE: u32 = 28645;
    pub const G__the_goal_they_need: u32 = 28646;
    pub const G_asks_how_far_off: u32 = 28647;
    pub const G_the_gap_left: u32 = 28648;
    pub const G__the_gap_said: u32 = 28649;
    pub const G__the_gap_was_just_said: u32 = 28650;
    pub const G__the_gap_again: u32 = 28651;
    pub const G_the_goal_and_the_pot: u32 = 28652;
    pub const G_the_pot_position: u32 = 28653;
    pub const G__a_sum_that_is_a_goal: u32 = 28654;
    pub const G_rate_question_for: u32 = 28655;
    pub const G_the_money_already_held: u32 = 28656;
    pub const G__the_money_already_held: u32 = 28657;
    pub const G_POT_OPENER: u32 = 28658;
    pub const G_without_the_pot_opener: u32 = 28659;
    pub const G__names_a_goal: u32 = 28660;
    pub const G_HOW_LONG_ASK: u32 = 28661;
    pub const G_HOW_LONG_UNTIL: u32 = 28662;
    pub const G_WHEN_AT_THE_GOAL: u32 = 28663;
    pub const G_asks_how_long: u32 = 28664;
    pub const G_how_long_it_takes: u32 = 28665;
    pub const G__only_a_date: u32 = 28666;
    pub const G_is_only_a_date: u32 = 28667;
    pub const G__only_a_sum: u32 = 28668;
    pub const G_asks_about_saving: u32 = 28669;
    pub const G__the_money_still_to_find: u32 = 28670;
    pub const G__the_goal_in_the_chat: u32 = 28671;
    pub const G__the_goal_named_in_a_line: u32 = 28672;
    pub const G_PRICE_WORDS: u32 = 28673;
    pub const G_A_TRAILING_SUM: u32 = 28674;
    pub const G_NOT_A_PRICE: u32 = 28675;
    pub const G__the_goal_said_as_a_price: u32 = 28676;
    pub const G_A_GOAL_STATED: u32 = 28677;
    pub const G_A_LENGTH_WAS_ASKED: u32 = 28678;
    pub const G_A_LENGTH_SAID: u32 = 28679;
    pub const G_a_length_was_said: u32 = 28680;
    pub const G__a_length_was_asked: u32 = 28681;
    pub const G__the_line_before: u32 = 28682;
    pub const G__the_goal_in_the_answer: u32 = 28683;
    pub const G_ANOTHER_SUM: u32 = 28684;
    pub const G_A_GOAL_SUM: u32 = 28685;
    pub const G_another_sum_asked: u32 = 28686;
    pub const G__a_rate_is_settled: u32 = 28687;
    pub const G_A_RATE_ANY_OTHER_PERIOD: u32 = 28688;
    pub const G_MONTHS_IN_A: u32 = 28689;
    pub const G__the_length_at_that_rate: u32 = 28690;
    pub const G__a_rate_in_another_period: u32 = 28691;
    pub const G_INCOME_FRAME: u32 = 28692;
    pub const G_OUTGOING_FRAME: u32 = 28693;
    pub const G_CLAUSE_EDGE: u32 = 28694;
    pub const G__is_an_income: u32 = 28695;
    pub const G__is_an_outgoing: u32 = 28696;
    pub const G__is_not_a_rate: u32 = 28697;
    pub const G__the_income_in_the_chat: u32 = 28698;
    pub const G_A_RATE_PUT_RIGHT: u32 = 28699;
    pub const G_A_CAN_CARRY_IT: u32 = 28700;
    pub const G_A_SUM_A_MONTH: u32 = 28701;
    pub const G__OTHER_FIGURE_WORDS: u32 = 28702;
    pub const G_A_LONE_SUM: u32 = 28703;
    pub const G_A_CORRECTION_AND_A_FIGURE: u32 = 28704;
    pub const G__NOT_THE_RATE: u32 = 28705;
    pub const G_A_NO_THEN_A_RATE: u32 = 28706;
    pub const G_A_SPENT_ON: u32 = 28707;
    pub const G_A_MORE_LIKE: u32 = 28708;
    pub const G__is_a_rate_line: u32 = 28709;
    pub const G_a_rate_put_right: u32 = 28710;
    pub const G__a_sum_named: u32 = 28711;
    pub const G__the_rate_in_the_chat: u32 = 28712;
    pub const G_HOW_MUCH: u32 = 28713;
    pub const G__the_date_in_the_chat: u32 = 28714;
    pub const G__months_left: u32 = 28715;
    pub const G__months: u32 = 28716;
    pub const G_a_date_on_a_settled_rate: u32 = 28717;
    pub const G__a_date_on_a_rate: u32 = 28718;
    pub const G_A_WEEK_FIGURE: u32 = 28719;
    pub const G_ASKS_IF_ENOUGH: u32 = 28720;
    pub const G_asks_if_the_rate_is_enough: u32 = 28721;
    pub const G_a_yes_no_about_the_rate: u32 = 28722;
    pub const G_ASKS_HOW_MUCH_MORE: u32 = 28723;
    pub const G_asks_how_much_more_a_month: u32 = 28724;
    pub const G_the_extra_a_month_asked: u32 = 28725;
    pub const G_the_same_figure_a_month: u32 = 28726;
    pub const G_A_NEW_RATE: u32 = 28727;
    pub const G_a_rate_restated: u32 = 28728;
    pub const G_A_RATE_WITH_A_VERB: u32 = 28729;
    pub const G_a_rate_put_in_with_a_verb: u32 = 28730;
    pub const G_ASKS_A_LENGTH: u32 = 28731;
    pub const G_a_length_at_the_rate_in_the_chat: u32 = 28732;
    pub const G_a_rate_with_no_date: u32 = 28733;
    pub const G_asks_the_rate: u32 = 28734;
    pub const G__KNOWN_TO_THE_MONEY_ENTRY: u32 = 28735;
    pub const G__in_the_money_readers_words: u32 = 28736;
    pub const G__THE_END_OF_A_SEASON: u32 = 28737;
    pub const G_rate_question: u32 = 28738;
    pub const G_OTHER_POT: u32 = 28739;
    pub const G_RATE_GIVEN: u32 = 28740;
    pub const G_RATE_VERB: u32 = 28741;
    pub const G_FILLER_LEAD: u32 = 28742;
    pub const G_BARE_RATE: u32 = 28743;
    pub const G_SAVE_VERB: u32 = 28744;
    pub const G_CONDITIONAL: u32 = 28745;
    pub const G__a_rate_said: u32 = 28746;
    pub const G_a_rate_for_the_goal: u32 = 28747;
    pub const G_ADDED: u32 = 28748;
    pub const G_A_RESTATED_RATE: u32 = 28749;
    pub const G__the_added_sum: u32 = 28750;
    pub const G_a_rate_raised: u32 = 28751;
    pub const G__said_a_rate_at: u32 = 28752;
    pub const G__a_rate_against_the_goal: u32 = 28753;
    pub const G_SAVING_CLOSERS: u32 = 28754;
    pub const G__a_closer: u32 = 28755;
    pub const G__a_said_sentence: u32 = 28756;
    pub const G_said_already: u32 = 28757;
    pub const G_A_WEEK_ASK: u32 = 28758;
    pub const G__weeks_left: u32 = 28759;
    pub const G_A_MONTH_FIGURE: u32 = 28760;
    pub const G_a_figure_each_week: u32 = 28761;
    pub const G_the_figure_a_week: u32 = 28762;
    pub const G_without_what_was_just_said: u32 = 28763;
    pub const G_ASKS_A_LENGTH_FOR_A_THING: u32 = 28764;
    pub const G_THE_THING_WANTED: u32 = 28765;
    pub const G_A_THING_NAMED: u32 = 28766;
    pub const G_NOT_A_THING: u32 = 28767;
    pub const G_PUT_BY: u32 = 28768;
    pub const G_MONEY_OUT: u32 = 28769;
    pub const G__the_rate_put_by: u32 = 28770;
    pub const G_a_length_with_no_price: u32 = 28771;
    pub const G__already_asked_for_the_price: u32 = 28772;
    pub const G_a_price_in_an_answer: u32 = 28773;
}


/// The sum of money in the line, as a plain number, or None.
pub fn _a_sum(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_match = V::Undef;
    let mut v_figure = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_value = V::Undef;
    v_line = { let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } };
    'l3: for x2 in rt::iter(&rt::method(&rt::g(n::G_SUM), "finditer", &[v_line.clone()], &[])?)? {
        v_match = x2;
        v_figure = { let o5 = rt::method(&v_match, "group", &[V::Int(1)], &[])?; if rt::truthy(&o5) { o5 } else { { let o4 = rt::method(&v_match, "group", &[V::Int(3)], &[])?; if rt::truthy(&o4) { o4 } else { rt::k(K + 0 /*  */).clone() } } } };
        v_unit = rt::lower(&{ let o7 = rt::method(&v_match, "group", &[V::Int(2)], &[])?; if rt::truthy(&o7) { o7 } else { { let o6 = rt::method(&v_match, "group", &[V::Int(4)], &[])?; if rt::truthy(&o6) { o6 } else { rt::k(K + 0 /*  */).clone() } } } })?;
        if !rt::truthy(&v_figure) {
            continue 'l3;
        }
        if rt::truthy(&rt::method(&rt::g(n::G_NOT_A_POT), "match", &[rt::slice(&v_line, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?], &[])?) {
            continue 'l3;
        }
        let r8: Result<(), rt::Exc> = 't8: {
            v_value = rt::tr!('t8, rt::b(B::float, &[rt::tr!('t8, rt::method(&v_figure, "replace", &[rt::k(K + 1 /* , */).clone(), rt::k(K + 0 /*  */).clone()], &[]))], &[]));
            Ok(())
        };
        if let Err(e8) = r8 {
            if e8.is(&[rt::Kind::ValueError]) {
                continue 'l3;
            } else
            {
            return Err(e8);
            }
        }
        if rt::contains(rt::k(K + 2), &v_unit)? {
            let mut y9 = v_value.clone();
            let z9 = V::Int(1000);
            y9 = rt::mul(&y9, &z9)?;
            v_value = y9;
        }
        if rt::lt(&v_value, &V::Int(20))? {
            continue 'l3;
        }
        return Ok(rt::b(B::int, &[rt::b(B::round, &[v_value.clone()], &[])?], &[])?);
    }
    'l11: for x10 in rt::iter(&rt::method(&rt::g(n::G_BARE_FIGURE), "finditer", &[v_line.clone()], &[])?)? {
        v_match = x10;
        let r12: Result<(), rt::Exc> = 't12: {
            v_value = rt::tr!('t12, rt::b(B::int, &[rt::tr!('t12, rt::method(&v_match, "group", &[V::Int(1)], &[]))], &[]));
            Ok(())
        };
        if let Err(e12) = r12 {
            if e12.is(&[rt::Kind::ValueError]) {
                continue 'l11;
            } else
            {
            return Err(e12);
            }
        }
        if (rt::lt(&v_value, &V::Int(100))? || { let c13_0 = V::Int(1990); let c13_1 = v_value.clone(); rt::le(&c13_0, &c13_1)? && { let c13_2 = V::Int(2100); rt::le(&c13_1, &c13_2)? } }) {
            continue 'l11;
        }
        if rt::truthy(&rt::method(&rt::g(n::G_NOT_A_POT), "match", &[rt::slice(&v_line, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?], &[])?) {
            continue 'l11;
        }
        return Ok(v_value.clone());
    }
    return Ok(V::None);
}
static SIG__a_sum: rt::Sig = rt::Sig { name: "_a_sum", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The date the line puts the goal in, in the person's own words ("june", "christmas"), or "".
///
/// The word is kept as they said it so the answer can use it back - "£500 by Christmas" reads
/// better than "£500 by December" - and `_month_of` turns it into a month to count with.
/// "The end of" is kept with it: it names the last day of the month rather than the first, and
/// the two are a month apart.
pub fn _a_date(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_relative = V::Undef;
    let mut v_match = V::Undef;
    let mut v_word = V::Undef;
    let mut v_said = V::Undef;
    v_relative = rt::method(&rt::g(n::G_END_OF_RELATIVE), "search", &[{ let o14 = v_text.clone(); if rt::truthy(&o14) { o14 } else { rt::k(K + 0 /*  */).clone() } }], &[])?;
    if rt::truthy(&v_relative) {
        return Ok(rt::add(rt::k(K + 3 /* the end of  */), &rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::method(&v_relative, "group", &[V::Int(1)], &[])?)?)?], &[])?)?);
    }
    v_match = rt::method(&rt::g(n::G_DATE), "search", &[{ let o15 = v_text.clone(); if rt::truthy(&o15) { o15 } else { rt::k(K + 0 /*  */).clone() } }], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_word = rt::lower(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?;
    v_said = rt::lower(&rt::method(&v_match, "group", &[V::Int(0)], &[])?)?;
    if rt::contains(&v_said, rt::k(K + 5 /* end of */))? {
        return Ok(rt::add(rt::k(K + 3 /* the end of  */), &v_word)?);
    }
    return Ok(v_word.clone());
}
static SIG__a_date: rt::Sig = rt::Sig { name: "_a_date", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The month a date falls in, so a named one can be counted: "christmas" is December.
pub fn _month_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_when = a[0].clone();
    let mut v_word = V::Undef;
    let mut v_step = V::Undef;
    let mut v_name = V::Undef;
    let mut v_month = V::Undef;
    v_word = rt::strip(&rt::lower(&rt::str(&{ let o16 = v_when.clone(); if rt::truthy(&o16) { o16 } else { rt::k(K + 0 /*  */).clone() } }))?)?;
    if rt::truthy(&rt::method(&v_word, "startswith", &[rt::k(K + 3 /* the end of  */).clone()], &[])?) {
        v_word = rt::strip(&rt::slice(&v_word, &V::int(rt::len(rt::k(K + 3 /* the end of  */))?), &V::None, &V::None)?)?;
    }
    if rt::contains(rt::k(K + 6), &v_word)? {
        v_step = if rt::eq_str(&v_word, "this month") { V::Int(1) } else { V::Int(2) };
        return Ok(rt::index(&rt::g(n::G_MONTHS), &rt::rem(&rt::sub(&rt::add(&rt::getattr(&rt::b(B::datetime_today, &[], &[])?, "month")?, &v_step)?, &V::Int(2))?, &V::Int(12))?)?);
    }
    if rt::contains(&rt::g(n::G_MONTHS), &v_word)? {
        return Ok(v_word.clone());
    }
    'l18: for x17 in rt::iter(&rt::g(n::G_NAMED_WHEN))? {
        let w19 = x17;
        let u19 = rt::unpack(&w19, 2)?;
        v_name = u19[0].clone();
        v_month = u19[1].clone();
        if rt::contains(&v_word, &v_name)? {
            return Ok(v_month.clone());
        }
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__month_of: rt::Sig = rt::Sig { name: "_month_of", params: &["when"], positional: 1, vararg: false, kwarg: false };

/// The two sums the line adds together, or 0 when it names only one.
pub fn _two_sums_added(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_total = V::Undef;
    let mut v_figure = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_value = V::Undef;
    v_found = rt::method(&rt::g(n::G_TOGETHER), "search", &[rt::str(&{ let o20 = v_line.clone(); if rt::truthy(&o20) { o20 } else { rt::k(K + 0 /*  */).clone() } })], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::Int(0));
    }
    v_total = V::Int(0);
    'l22: for x21 in rt::iter(&V::tuple(vec![V::tuple(vec![rt::method(&v_found, "group", &[V::Int(1)], &[])?, rt::method(&v_found, "group", &[V::Int(2)], &[])?]), V::tuple(vec![rt::method(&v_found, "group", &[V::Int(3)], &[])?, rt::method(&v_found, "group", &[V::Int(4)], &[])?])]))? {
        let w23 = x21;
        let u23 = rt::unpack(&w23, 2)?;
        v_figure = u23[0].clone();
        v_unit = u23[1].clone();
        let r24: Result<(), rt::Exc> = 't24: {
            v_value = rt::tr!('t24, rt::b(B::float, &[rt::tr!('t24, rt::method(&v_figure, "replace", &[rt::k(K + 1 /* , */).clone(), rt::k(K + 0 /*  */).clone()], &[]))], &[]));
            Ok(())
        };
        if let Err(e24) = r24 {
            if e24.is(&[rt::Kind::TypeError, rt::Kind::ValueError]) {
                return Ok(V::Int(0));
            } else
            {
            return Err(e24);
            }
        }
        if rt::contains(rt::k(K + 2), &rt::lower(&{ let o25 = v_unit.clone(); if rt::truthy(&o25) { o25 } else { rt::k(K + 0 /*  */).clone() } })?)? {
            let mut y26 = v_value.clone();
            let z26 = V::Int(1000);
            y26 = rt::mul(&y26, &z26)?;
            v_value = y26;
        }
        let z27 = rt::b(B::int, &[rt::b(B::round, &[v_value.clone()], &[])?], &[])?;
        rt::iadd(&mut v_total, &z27)?;
    }
    return Ok(if rt::ge(&v_total, &V::Int(20))? { v_total.clone() } else { V::Int(0) });
}
static SIG__two_sums_added: rt::Sig = rt::Sig { name: "_two_sums_added", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// A figure written as people write it ("2", "2k", "2 grand") as a number, or 0.
pub fn _pounds(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_figure = a[0].clone();
    let mut v_unit = a[1].clone();
    let mut v_value = V::Undef;
    let r28: Result<(), rt::Exc> = 't28: {
        v_value = rt::tr!('t28, rt::b(B::float, &[rt::tr!('t28, rt::method(&rt::str(&{ let o29 = v_figure.clone(); if rt::truthy(&o29) { o29 } else { rt::k(K + 0 /*  */).clone() } }), "replace", &[rt::k(K + 1 /* , */).clone(), rt::k(K + 0 /*  */).clone()], &[]))], &[]));
        Ok(())
    };
    if let Err(e28) = r28 {
        if e28.is(&[rt::Kind::TypeError, rt::Kind::ValueError]) {
            return Ok(V::Int(0));
        } else
        {
        return Err(e28);
        }
    }
    if rt::contains(rt::k(K + 2), &rt::lower(&{ let o30 = v_unit.clone(); if rt::truthy(&o30) { o30 } else { rt::k(K + 0 /*  */).clone() } })?)? {
        let mut y31 = v_value.clone();
        let z31 = V::Int(1000);
        y31 = rt::mul(&y31, &z31)?;
        v_value = y31;
    }
    return Ok(if rt::ge(&v_value, &V::Int(20))? { rt::b(B::int, &[rt::b(B::round, &[v_value.clone()], &[])?], &[])? } else { V::Int(0) });
}
static SIG__pounds: rt::Sig = rt::Sig { name: "_pounds", params: &["figure", "unit"], positional: 2, vararg: false, kwarg: false };

/// (money already held, money still to find) when the line names both, else (0, 0).
///
/// The two sums are the pot and the rest of it: "i have 1000 saved already and want another
/// 2000", "theres 500 put by and i want another 1500". Only a line with both is this shape - a
/// report of money saved with nothing further named is not a goal at all, and a further sum with
/// no pot behind it is an ordinary goal.
pub fn the_pot_and_the_rest(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_further = V::Undef;
    let mut v_held = V::Undef;
    let mut v_pot = V::Undef;
    let mut v_rest = V::Undef;
    v_line = rt::str(&{ let o32 = v_text.clone(); if rt::truthy(&o32) { o32 } else { rt::k(K + 0 /*  */).clone() } });
    if !rt::truthy(&rt::strip(&v_line)?) {
        return Ok(rt::k(K + 8).clone());
    }
    v_further = rt::method(&rt::g(n::G_FURTHER_SAID), "search", &[v_line.clone()], &[])?;
    v_held = rt::method(&rt::g(n::G_HELD_SAID), "search", &[v_line.clone()], &[])?;
    if (!rt::truthy(&v_further) || !rt::truthy(&v_held)) {
        return Ok(rt::k(K + 8).clone());
    }
    if rt::lt(&rt::method(&v_further, "start", &[], &[])?, &rt::method(&v_held, "start", &[], &[])?)? {
        return Ok(rt::k(K + 8).clone());
    }
    v_pot = self::_pounds(&[rt::method(&v_held, "group", &[V::Int(1)], &[])?, rt::method(&v_held, "group", &[V::Int(2)], &[])?])?;
    v_rest = self::_pounds(&[rt::method(&v_further, "group", &[V::Int(1)], &[])?, rt::method(&v_further, "group", &[V::Int(2)], &[])?])?;
    if (!rt::truthy(&v_pot) || !rt::truthy(&v_rest)) {
        return Ok(rt::k(K + 8).clone());
    }
    return Ok(V::tuple(vec![v_pot.clone(), v_rest.clone()]));
}
static SIG_the_pot_and_the_rest: rt::Sig = rt::Sig { name: "the_pot_and_the_rest", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The money the line says is already saved, when the line is only that, else 0.
pub fn the_pot_said_alone(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_held = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_found = V::Undef;
    let mut v_pot = V::Undef;
    v_line = rt::str(&{ let o33 = v_text.clone(); if rt::truthy(&o33) { o33 } else { rt::k(K + 0 /*  */).clone() } });
    if (!rt::truthy(&rt::strip(&v_line)?) || rt::truthy(&rt::method(&rt::g(n::G_FURTHER_SAID), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::Int(0));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_AIM_AT_A_SUM), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_BY_A_DATE), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::Int(0));
    }
    v_held = rt::method(&rt::g(n::G_HELD_SAID), "search", &[v_line.clone()], &[])?;
    if (rt::truthy(&v_held) && !rt::truthy(&rt::method(&rt::g(n::G_POT_REPORTED), "search", &[v_line.clone()], &[])?)) {
        if (rt::truthy(&rt::method(&rt::g(n::G_INTENT), "search", &[v_line.clone()], &[])?) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 9 /* \\b(?:have|has|got|got\\s+\\w+)\\b */).clone(), v_line.clone(), V::Int(2)], &[])?)) {
            return Ok(V::Int(0));
        }
        return Ok(self::_pounds(&[rt::method(&v_held, "group", &[V::Int(1)], &[])?, rt::method(&v_held, "group", &[V::Int(2)], &[])?])?);
    }
    'l35: for x34 in rt::iter(&V::tuple(vec![rt::g(n::G_ALREADY_HELD), rt::g(n::G_ALREADY_AFTER)]))? {
        v_pattern = x34;
        v_found = rt::method(&v_pattern, "search", &[v_line.clone()], &[])?;
        if !rt::truthy(&v_found) {
            continue 'l35;
        }
        v_pot = self::_pounds(&[rt::method(&v_found, "group", &[V::Int(1)], &[])?, rt::method(&v_found, "group", &[V::Int(2)], &[])?])?;
        if rt::ge(&v_pot, &V::Int(50))? {
            return Ok(v_pot.clone());
        }
    }
    return Ok(V::Int(0));
}
static SIG_the_pot_said_alone: rt::Sig = rt::Sig { name: "the_pot_said_alone", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The money the line says the person is on their way to, when that is what the line says.
///
/// "im on 4 thousand" against a goal of 20 thousand is £4,000 of the way there. Only a line that
/// says nothing but where they are counts: a line naming what they earn ("im 29 and on about
/// 30k") is a salary, not a pot, and a line naming a goal ("im on 4 thousand a month") is a rate.
pub fn the_pot_they_are_on(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_match = V::Undef;
    v_line = rt::str(&{ let o36 = v_text.clone(); if rt::truthy(&o36) { o36 } else { rt::k(K + 0 /*  */).clone() } });
    if (!rt::truthy(&rt::strip(&v_line)?) || rt::truthy(&rt::method(&rt::g(n::G_NOT_A_PRICE), "search", &[v_line.clone()], &[])?) || rt::truthy(&self::_a_rate(&[v_line.clone()])?)) {
        return Ok(V::Int(0));
    }
    v_match = rt::method(&rt::g(n::G_AT_A_FIGURE), "search", &[v_line.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::Int(0));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_NOT_A_POT), "match", &[rt::slice(&v_line, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?], &[])?) {
        return Ok(V::Int(0));
    }
    return Ok(self::_pounds(&[rt::method(&v_match, "group", &[V::Int(1)], &[])?, rt::method(&v_match, "group", &[V::Int(2)], &[])?])?);
}
static SIG_the_pot_they_are_on: rt::Sig = rt::Sig { name: "the_pot_they_are_on", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the figure in the line is a rate rather than a sum.
pub fn _a_rate(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_RATE), "search", &[rt::str(&{ let o37 = v_line.clone(); if rt::truthy(&o37) { o37 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)));
}
static SIG__a_rate: rt::Sig = rt::Sig { name: "_a_rate", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The last position the person said they were on towards the goal, or 0.
pub fn _the_pot_they_are_on(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_pot = V::Undef;
    v_turns = V::list({ let mut l38: Vec<V> = Vec::new();
    for x39 in rt::iter(&{ let o40 = rt::get(&{ let o42 = v_memory.clone(); if rt::truthy(&o42) { o42 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 10 /* turns */))?; if rt::truthy(&o40) { o40 } else { V::list(vec![]) } })? {
    let v_t = x39;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l38.push(v_t.clone());
    }
l38 });
    'l44: for x43 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_turns, &V::Int(-6), &V::None, &V::None)?], &[])?)? {
        v_turn = x43;
        v_pot = self::the_pot_they_are_on(&[rt::str(&{ let o45 = rt::get(&v_turn, rt::k(K + 11 /* user */))?; if rt::truthy(&o45) { o45 } else { rt::k(K + 0 /*  */).clone() } })])?;
        if rt::truthy(&v_pot) {
            return Ok(v_pot.clone());
        }
    }
    return Ok(V::Int(0));
}
static SIG__the_pot_they_are_on: rt::Sig = rt::Sig { name: "_the_pot_they_are_on", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The sum the chat says they need, when the chat has already said what they save for.
pub fn _the_goal_they_need(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_lines = V::Undef;
    let mut v_line = V::Undef;
    let mut v_wanted = V::Undef;
    v_turns = V::list({ let mut l46: Vec<V> = Vec::new();
    for x47 in rt::iter(&{ let o48 = rt::get(&{ let o50 = v_memory.clone(); if rt::truthy(&o50) { o50 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 10 /* turns */))?; if rt::truthy(&o48) { o48 } else { V::list(vec![]) } })? {
    let v_t = x47;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l46.push(v_t.clone());
    }
l46 });
    v_lines = V::list({ let mut l51: Vec<V> = Vec::new();
    for x52 in rt::iter(&rt::slice(&v_turns, &V::Int(-6), &V::None, &V::None)?)? {
    let v_t = x52;
    l51.push(rt::str(&{ let o53 = rt::get(&v_t, rt::k(K + 11 /* user */))?; if rt::truthy(&o53) { o53 } else { rt::k(K + 0 /*  */).clone() } }));
    }
l51 });
    if !{ let mut r54 = false;
    'g54: for x55 in rt::iter(&v_lines)? {
    let v_line = x55;
    if (rt::truthy(&rt::method(&rt::g(n::G_SAVING), "search", &[v_line.clone()], &[])?) && (!rt::truthy(&self::_a_sum(&[v_line.clone()])?) || rt::truthy(&self::_a_rate(&[v_line.clone()])?))) { r54 = true; break 'g54; }
    }
r54 } {
        return Ok(V::Int(0));
    }
    'l57: for x56 in rt::iter(&rt::b(B::reversed, &[v_lines.clone()], &[])?)? {
        v_line = x56;
        if (rt::truthy(&self::the_pot_they_are_on(&[v_line.clone()])?) || rt::truthy(&self::the_pot_said_alone(&[v_line.clone()])?) || rt::truthy(&self::_a_rate(&[v_line.clone()])?)) {
            continue 'l57;
        }
        if rt::truthy(&rt::method(&rt::g(n::G_NEED_A_FIGURE), "search", &[v_line.clone()], &[])?) {
            v_wanted = self::_a_sum(&[v_line.clone()])?;
            if rt::truthy(&v_wanted) {
                return Ok(v_wanted.clone());
            }
        }
    }
    return Ok(V::Int(0));
}
static SIG__the_goal_they_need: rt::Sig = rt::Sig { name: "_the_goal_they_need", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks how far off the goal the person is.
pub fn asks_how_far_off(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_HOW_FAR_OFF), "search", &[rt::str(&{ let o58 = v_text.clone(); if rt::truthy(&o58) { o58 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)));
}
static SIG_asks_how_far_off: rt::Sig = rt::Sig { name: "asks_how_far_off", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The money between the pot and the goal, said back, or "".
///
/// The two figures are the chat's own: the goal it named and the position it last heard. Only
/// when both are held and the pot is short of the goal - a gap of nothing is not a gap, and a
/// pot past the goal is a different answer ("you're there").
pub fn the_gap_left(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_goal = V::Undef;
    let mut v_pot = V::Undef;
    let mut v_said = V::Undef;
    v_line = rt::str(&{ let o59 = v_text.clone(); if rt::truthy(&o59) { o59 } else { rt::k(K + 0 /*  */).clone() } });
    if (!rt::truthy(&self::asks_how_far_off(&[v_line.clone()])?) || rt::truthy(&self::_a_sum(&[v_line.clone()])?) || rt::truthy(&self::_a_rate(&[v_line.clone()])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    let w60 = self::the_goal_and_the_pot(&[v_memory.clone()])?;
    let u60 = rt::unpack(&w60, 2)?;
    v_goal = u60[0].clone();
    v_pot = u60[1].clone();
    if !rt::truthy(&v_goal) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if (!rt::truthy(&v_pot) || rt::ge(&v_pot, &v_goal)?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_said = self::_the_gap_said(&[v_goal.clone(), v_pot.clone()])?;
    if rt::truthy(&self::_the_gap_was_just_said(&[v_said.clone(), v_memory.clone()])?) {
        return Ok(self::_the_gap_again(&[v_goal.clone(), v_pot.clone(), v_memory.clone()])?);
    }
    return Ok(v_said.clone());
}
static SIG_the_gap_left: rt::Sig = rt::Sig { name: "the_gap_left", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The two figures side by side: what is left, and how much of it is already there.
pub fn _the_gap_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_goal = a[0].clone();
    let mut v_pot = a[1].clone();
    let mut v_left = V::Undef;
    let mut v_share = V::Undef;
    v_left = rt::sub(&v_goal, &v_pot)?;
    v_share = rt::b(B::int, &[rt::b(B::round, &[rt::div(&rt::mul(&V::Float(100.0), &v_pot)?, &v_goal)?], &[])?], &[])?;
    return Ok(rt::rem(rt::k(K + 12 /* £%s to go of £%s - you're £%s in, %d%% of the way there. */), &V::tuple(vec![rt::b(B::format, &[v_left.clone(), rt::k(K + 1 /* , */).clone()], &[])?, rt::b(B::format, &[v_goal.clone(), rt::k(K + 1 /* , */).clone()], &[])?, rt::b(B::format, &[v_pot.clone(), rt::k(K + 1 /* , */).clone()], &[])?, v_share.clone()]))?);
}
static SIG__the_gap_said: rt::Sig = rt::Sig { name: "_the_gap_said", params: &["goal", "pot"], positional: 2, vararg: false, kwarg: false };

/// True when the bot's own last line was this same sentence.
///
/// The position line and the question after it both want the gap, so asking the question straight
/// after the position would hand the person the same sentence twice in a row - the one thing a
/// reply must never do.
pub fn _the_gap_was_just_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    v_turns = V::list({ let mut l61: Vec<V> = Vec::new();
    for x62 in rt::iter(&{ let o63 = rt::get(&{ let o65 = v_memory.clone(); if rt::truthy(&o65) { o65 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 10 /* turns */))?; if rt::truthy(&o63) { o63 } else { V::list(vec![]) } })? {
    let v_t = x62;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l61.push(v_t.clone());
    }
l61 });
    if !rt::truthy(&v_turns) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::eq(&rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::str(&{ let o66 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 13 /* bot */))?; if rt::truthy(&o66) { o66 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?, &rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&v_said)?], &[])?)));
}
static SIG__the_gap_was_just_said: rt::Sig = rt::Sig { name: "_the_gap_was_just_said", params: &["said", "memory"], positional: 2, vararg: false, kwarg: false };

/// The same gap said another way: the length at the rate they settled on, else a restatement.
///
/// A rate the chat has already settled on ("i can put by 300 a month") is the thing that turns the
/// gap into a date, which is the next thing a saver wants and not a number they have just read.
pub fn _the_gap_again(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_goal = a[0].clone();
    let mut v_pot = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_rate = V::Undef;
    let mut v_said = V::Undef;
    v_rate = self::_the_rate_in_the_chat(&[v_memory.clone()])?;
    if rt::truthy(&v_rate) {
        v_said = self::_the_length_at_that_rate(&[rt::sub(&v_goal, &v_pot)?, v_rate.clone(), rt::k(K + 14 /* month */).clone(), v_pot.clone()])?;
        if rt::truthy(&v_said) {
            return Ok(v_said.clone());
        }
    }
    return Ok(rt::rem(rt::k(K + 15 /* Still £%s to go - you've £%s of the £%s in the pot. */), &V::tuple(vec![rt::b(B::format, &[rt::sub(&v_goal, &v_pot)?, rt::k(K + 1 /* , */).clone()], &[])?, rt::b(B::format, &[v_pot.clone(), rt::k(K + 1 /* , */).clone()], &[])?, rt::b(B::format, &[v_goal.clone(), rt::k(K + 1 /* , */).clone()], &[])?]))?);
}
static SIG__the_gap_again: rt::Sig = rt::Sig { name: "_the_gap_again", params: &["goal", "pot", "memory"], positional: 3, vararg: false, kwarg: false };

/// (goal, pot) as the chat holds them, the goal from whichever reader knows it. (0, 0) else.
pub fn the_goal_and_the_pot(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_goal = V::Undef;
    let mut v_pot = V::Undef;
    v_goal = { let o68 = self::_the_goal_in_the_chat(&[v_memory.clone()])?; if rt::truthy(&o68) { o68 } else { { let o67 = self::_the_goal_said_as_a_price(&[v_memory.clone()])?; if rt::truthy(&o67) { o67 } else { self::_the_goal_they_need(&[v_memory.clone()])? } } } };
    if !rt::truthy(&v_goal) {
        return Ok(rt::k(K + 8).clone());
    }
    v_pot = { let o69 = self::_the_money_already_held(&[v_memory.clone()])?; if rt::truthy(&o69) { o69 } else { self::_the_pot_they_are_on(&[v_memory.clone()])? } };
    return Ok(V::tuple(vec![v_goal.clone(), v_pot.clone()]));
}
static SIG_the_goal_and_the_pot: rt::Sig = rt::Sig { name: "the_goal_and_the_pot", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The gap said back when the line reports the position itself, or "".
///
/// "i need 20 thousand" / "im on 4 thousand" is the same pair of figures the gap question asks
/// about, said without a question: on its own the line was answered with an echo ("On 4
/// thousand, then.") which told the person nothing they had not just typed.
pub fn the_pot_position(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_goal = V::Undef;
    let mut v_pot = V::Undef;
    if (!rt::truthy(&self::the_pot_they_are_on(&[v_text.clone()])?) || rt::truthy(&self::asks_how_far_off(&[v_text.clone()])?) || rt::truthy(&self::_a_sum_that_is_a_goal(&[v_text.clone()])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::truthy(&self::the_pot_said_alone(&[v_text.clone()])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    let w70 = self::the_goal_and_the_pot(&[v_memory.clone()])?;
    let u70 = rt::unpack(&w70, 2)?;
    v_goal = u70[0].clone();
    v_pot = u70[1].clone();
    v_pot = { let o71 = self::the_pot_they_are_on(&[v_text.clone()])?; if rt::truthy(&o71) { o71 } else { v_pot.clone() } };
    if (!rt::truthy(&v_goal) || !rt::truthy(&v_pot) || rt::ge(&v_pot, &v_goal)?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(self::_the_gap_said(&[v_goal.clone(), v_pot.clone()])?);
}
static SIG_the_pot_position: rt::Sig = rt::Sig { name: "the_pot_position", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the line carries a goal of its own, so it is not only a position.
pub fn _a_sum_that_is_a_goal(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    v_line = rt::str(&{ let o72 = v_text.clone(); if rt::truthy(&o72) { o72 } else { rt::k(K + 0 /*  */).clone() } });
    if rt::truthy(&self::_a_rate(&[v_line.clone()])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_NEED_A_FIGURE), "search", &[v_line.clone()], &[])?) && rt::truthy(&self::_a_sum(&[v_line.clone()])?))));
}
static SIG__a_sum_that_is_a_goal: rt::Sig = rt::Sig { name: "_a_sum_that_is_a_goal", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The money question about a sum the module works out itself, or "" - the money still to
/// find is not a figure the line names, so the question has to be written for it.
pub fn rate_question_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_amount = a[0].clone();
    let mut v_when = a[1].clone();
    if (!rt::truthy(&v_amount) || rt::lt(&v_amount, &V::Int(20))?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::truthy(&v_when) {
        return Ok(rt::rem(rt::k(K + 16 /* How much do i need to put by a week to have %s pounds by %s? */), &V::tuple(vec![rt::b(B::format, &[v_amount.clone(), rt::k(K + 1 /* , */).clone()], &[])?, self::_in_the_money_readers_words(&[v_when.clone()])?]))?);
    }
    return Ok(rt::rem(rt::k(K + 17 /* How much do i need to put by a week to have %s pounds? */), &rt::b(B::format, &[v_amount.clone(), rt::k(K + 1 /* , */).clone()], &[])?)?);
}
static SIG_rate_question_for: rt::Sig = rt::Sig { name: "rate_question_for", params: &["amount", "when"], positional: 2, vararg: false, kwarg: false };

/// Public name for the pot, for the arithmetic outside this module that reads it too.
pub fn the_money_already_held(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    return Ok(self::_the_money_already_held(&[v_memory.clone()])?);
}
static SIG_the_money_already_held: rt::Sig = rt::Sig { name: "the_money_already_held", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The money the person said is already in the pot, from the last few lines, or 0.
pub fn _the_money_already_held(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    let mut v_pot = V::Undef;
    let mut v__rest = V::Undef;
    v_turns = V::list({ let mut l73: Vec<V> = Vec::new();
    for x74 in rt::iter(&{ let o75 = rt::get(&{ let o77 = v_memory.clone(); if rt::truthy(&o77) { o77 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 10 /* turns */))?; if rt::truthy(&o75) { o75 } else { rt::k(K + 18).clone() } })? {
    let v_t = x74;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l73.push(v_t.clone());
    }
l73 });
    'l79: for x78 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_turns, &V::Int(-6), &V::None, &V::None)?], &[])?)? {
        v_turn = x78;
        v_line = rt::str(&{ let o80 = rt::get(&v_turn, rt::k(K + 11 /* user */))?; if rt::truthy(&o80) { o80 } else { rt::k(K + 0 /*  */).clone() } });
        let w81 = self::the_pot_and_the_rest(&[v_line.clone()])?;
        let u81 = rt::unpack(&w81, 2)?;
        v_pot = u81[0].clone();
        v__rest = u81[1].clone();
        if rt::truthy(&v_pot) {
            return Ok(v_pot.clone());
        }
        v_pot = self::the_pot_said_alone(&[v_line.clone()])?;
        if rt::truthy(&v_pot) {
            return Ok(v_pot.clone());
        }
        v_pot = self::the_pot_they_are_on(&[v_line.clone()])?;
        if rt::truthy(&v_pot) {
            return Ok(v_pot.clone());
        }
    }
    return Ok(V::Int(0));
}
static SIG__the_money_already_held: rt::Sig = rt::Sig { name: "_the_money_already_held", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The answer with its "For £2,000: " opener taken off, so a lead-in can say the pot once.
pub fn without_the_pot_opener(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    return Ok(rt::method(&rt::g(n::G_POT_OPENER), "sub", &[rt::k(K + 0 /*  */).clone(), rt::str(&{ let o82 = v_answer.clone(); if rt::truthy(&o82) { o82 } else { rt::k(K + 0 /*  */).clone() } })], &[("count", V::Int(1))])?);
}
static SIG_without_the_pot_opener: rt::Sig = rt::Sig { name: "without_the_pot_opener", params: &["answer"], positional: 1, vararg: false, kwarg: false };

/// The sum when the line is aiming at money rather than reporting money already put by.
///
/// A line with an aim in it ("i want to save 2000") is always a goal, whatever else it says.
/// Without one it is a report of what is in the pot, which is not a goal.
pub fn _names_a_goal(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_added = V::Undef;
    let mut v_pot = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_aim = V::Undef;
    v_line = rt::str(&{ let o83 = v_line.clone(); if rt::truthy(&o83) { o83 } else { rt::k(K + 0 /*  */).clone() } });
    v_added = self::_two_sums_added(&[v_line.clone()])?;
    if (rt::truthy(&v_added) && rt::truthy(&rt::method(&rt::g(n::G_SAVING), "search", &[v_line.clone()], &[])?)) {
        return Ok(v_added.clone());
    }
    let w84 = self::the_pot_and_the_rest(&[v_line.clone()])?;
    let u84 = rt::unpack(&w84, 2)?;
    v_pot = u84[0].clone();
    v_rest = u84[1].clone();
    if (rt::truthy(&v_pot) && rt::truthy(&v_rest) && rt::truthy(&rt::method(&rt::g(n::G_SAVING), "search", &[v_line.clone()], &[])?)) {
        return Ok(rt::add(&v_pot, &v_rest)?);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_INTENT), "search", &[v_line.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_SAVING), "search", &[v_line.clone()], &[])?)) {
        v_aim = self::_a_sum(&[v_line.clone()])?;
        if rt::truthy(&v_aim) {
            return Ok(v_aim.clone());
        }
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G_SAVING), "search", &[v_line.clone()], &[])?) && rt::truthy(&self::_a_sum(&[v_line.clone()])?)) {
        return Ok(V::Int(0));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_INTENT), "search", &[v_line.clone()], &[])?) {
        return Ok(self::_a_sum(&[v_line.clone()])?);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_ALREADY), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_PAST_SAVING), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_HELD), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::Int(0));
    }
    return Ok(self::_a_sum(&[v_line.clone()])?);
}
static SIG__names_a_goal: rt::Sig = rt::Sig { name: "_names_a_goal", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks how long the goal takes and names no figure itself.
pub fn asks_how_long(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    v_line = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o85 = v_text.clone(); if rt::truthy(&o85) { o85 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_line) || rt::gt(&V::int(rt::len(&rt::split(&v_line)?)?), &V::Int(8))? || rt::truthy(&rt::b(B::re_search, &[rt::k(K + 19 /* \\d */).clone(), v_line.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_HOW_LONG_ASK), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_HOW_LONG_UNTIL), "match", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_WHEN_AT_THE_GOAL), "match", &[v_line.clone()], &[])?))));
}
static SIG_asks_how_long: rt::Sig = rt::Sig { name: "asks_how_long", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The goal said as a length of time, at the gentle rate and one faster, or "".
///
/// The goal is read from the answer above when the line named a purpose instead of a sum
/// ("i want to save 2000 pounds for a holiday"), so the length is about the money that answer
/// offered rates for.
///
/// With no rate and no date in the chat yet, "how long will that take" has an answer that is
/// already known: the goal at a rate the pay can carry. Handed the options again the line said
/// nothing new; handed nothing it got a search hedge.
pub fn how_long_it_takes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_previous = V::Undef;
    let mut v_goal = V::Undef;
    let mut v_priced = V::Undef;
    let mut v_from_the_answer = V::Undef;
    let mut v_turns_said = V::Undef;
    let mut v_last_bot = V::Undef;
    let mut v_pot = V::Undef;
    let mut v_rate = V::Undef;
    let mut v_months = V::Undef;
    let mut v_said_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_period = V::Undef;
    let mut v_slow = V::Undef;
    let mut v_fast = V::Undef;
    let mut v_income = V::Undef;
    let mut v_said_goal = V::Undef;
    let mut v_said = V::Undef;
    if !rt::truthy(&v_memory) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_previous = self::_the_line_before(&[v_memory.clone()])?;
    v_goal = self::_the_goal_in_the_chat(&[v_memory.clone()])?;
    v_priced = if rt::truthy(&v_goal) { V::Int(0) } else { self::_the_goal_said_as_a_price(&[v_memory.clone()])? };
    if !rt::truthy(&v_goal) {
        v_goal = v_priced.clone();
    }
    v_from_the_answer = V::Bool(false);
    if !rt::truthy(&v_goal) {
        v_goal = self::_the_goal_in_the_answer(&[v_memory.clone()])?;
        v_turns_said = V::list({ let mut l86: Vec<V> = Vec::new();
        for x87 in rt::iter(&{ let o88 = rt::get(&v_memory, rt::k(K + 10 /* turns */))?; if rt::truthy(&o88) { o88 } else { V::list(vec![]) } })? {
        let v_t = x87;
        if !rt::isa(&v_t, &[B::dict]) { continue; }
        l86.push(v_t.clone());
        }
l86 });
        v_last_bot = if rt::truthy(&v_turns_said) { rt::str(&{ let o89 = rt::get(&{ let o91 = rt::index(&v_turns_said, &V::Int(-1))?; if rt::truthy(&o91) { o91 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 13 /* bot */))?; if rt::truthy(&o89) { o89 } else { rt::k(K + 0 /*  */).clone() } }) } else { rt::k(K + 0 /*  */).clone() };
        v_from_the_answer = V::Bool((rt::truthy(&v_goal) && rt::contains(&rt::lower(&v_last_bot)?, rt::k(K + 20 /* still to find */))?));
    }
    v_pot = if !rt::truthy(&v_from_the_answer) { self::_the_money_already_held(&[v_memory.clone()])? } else { V::Int(0) };
    if (rt::truthy(&v_goal) && { let c92_0 = V::Int(0); let c92_1 = v_pot.clone(); rt::lt(&c92_0, &c92_1)? && { let c92_2 = v_goal.clone(); rt::lt(&c92_1, &c92_2)? } }) {
        v_goal = rt::sub(&v_goal, &v_pot)?;
    } else {
        v_pot = V::Int(0);
    }
    if (!rt::truthy(&v_goal) || rt::lt(&v_goal, &V::Int(100))?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if (rt::truthy(&v_previous) && rt::truthy(&self::_a_length_was_asked(&[v_previous.clone()])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if (rt::truthy(&self::_the_rate_in_the_chat(&[v_memory.clone()])?) || rt::truthy(&self::_the_date_in_the_chat(&[v_memory.clone()])?)) {
        v_rate = self::_the_rate_in_the_chat(&[v_memory.clone()])?;
        if (rt::truthy(&v_rate) && rt::truthy(&v_goal) && rt::truthy(&v_priced) && !rt::truthy(&self::_the_date_in_the_chat(&[v_memory.clone()])?)) {
            return Ok(self::_the_length_at_that_rate(&[v_goal.clone(), v_rate.clone(), rt::k(K + 14 /* month */).clone(), v_pot.clone()])?);
        }
        if (rt::truthy(&v_rate) && rt::lt(&v_rate, &v_goal)?) {
            v_months = rt::neg(&rt::floor_div(&rt::neg(&v_goal)?, &v_rate)?)?;
            v_said_turns = V::list({ let mut l93: Vec<V> = Vec::new();
            for x94 in rt::iter(&{ let o95 = rt::get(&v_memory, rt::k(K + 10 /* turns */))?; if rt::truthy(&o95) { o95 } else { V::list(vec![]) } })? {
            let v_t = x94;
            if !rt::isa(&v_t, &[B::dict]) { continue; }
            l93.push(v_t.clone());
            }
l93 });
            v_last = if rt::truthy(&v_said_turns) { rt::str(&{ let o96 = rt::get(&{ let o98 = rt::index(&v_said_turns, &V::Int(-1))?; if rt::truthy(&o98) { o98 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 13 /* bot */))?; if rt::truthy(&o96) { o96 } else { rt::k(K + 0 /*  */).clone() } }) } else { rt::k(K + 0 /*  */).clone() };
            if !rt::truthy(&rt::b(B::re_search, &[rt::rem(rt::k(K + 21 /* \\b%d\\s+months?\\b */), &v_months)?, v_last.clone()], &[])?) {
                return Ok(self::without_what_was_just_said(&[self::_a_rate_against_the_goal(&[v_goal.clone(), v_rate.clone(), v_memory.clone()])?, v_memory.clone()])?);
            }
        }
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    let w99 = self::_a_rate_in_another_period(&[v_memory.clone()])?;
    let u99 = rt::unpack(&w99, 2)?;
    v_rate = u99[0].clone();
    v_period = u99[1].clone();
    if rt::truthy(&v_rate) {
        return Ok(self::_the_length_at_that_rate(&[v_goal.clone(), v_rate.clone(), v_period.clone(), v_pot.clone()])?);
    }
    v_slow = rt::neg(&rt::floor_div(&rt::neg(&v_goal)?, &V::Int(100))?)?;
    v_fast = rt::neg(&rt::floor_div(&rt::neg(&v_goal)?, &V::Int(250))?)?;
    v_income = self::_the_income_in_the_chat(&[v_memory.clone()])?;
    if rt::truthy(&v_income) {
        v_said_goal = if rt::truthy(&v_pot) { rt::rem(rt::k(K + 22 /* the £%s still to find */), &rt::b(B::format, &[v_goal.clone(), rt::k(K + 1 /* , */).clone()], &[])?)? } else { rt::rem(rt::k(K + 23 /* £%s */), &rt::b(B::format, &[v_goal.clone(), rt::k(K + 1 /* , */).clone()], &[])?)? };
        return Ok(rt::rem(rt::k(K + 24), &V::tuple(vec![rt::b(B::format, &[v_income.clone(), rt::k(K + 1 /* , */).clone()], &[])?, v_said_goal.clone(), self::_months(&[v_slow.clone()])?]))?);
    }
    v_said = if rt::truthy(&v_pot) { rt::rem(rt::k(K + 25 /* the £%s still to find takes  */), &rt::b(B::format, &[v_goal.clone(), rt::k(K + 1 /* , */).clone()], &[])?)? } else { rt::rem(rt::k(K + 26 /* £%s takes  */), &rt::b(B::format, &[v_goal.clone(), rt::k(K + 1 /* , */).clone()], &[])?)? };
    if rt::eq(&v_fast, &v_slow) {
        return Ok(rt::add(&rt::add(rt::k(K + 27 /* At £100 a month,  */), &v_said)?, &rt::rem(rt::k(K + 28), &self::_months(&[v_slow.clone()])?)?)?);
    }
    return Ok(rt::add(&rt::add(rt::k(K + 27 /* At £100 a month,  */), &v_said)?, &rt::rem(rt::k(K + 29 /* %s - or %s at £250 a month. Pick the one your pay can carry. */), &V::tuple(vec![self::_months(&[v_slow.clone()])?, self::_months(&[v_fast.clone()])?]))?)?);
}
static SIG_how_long_it_takes: rt::Sig = rt::Sig { name: "how_long_it_takes", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The month when the line is nothing but a date, or "".
pub fn _only_a_date(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_bare = V::Undef;
    let mut v_relative = V::Undef;
    let mut v_match = V::Undef;
    let mut v_word = V::Undef;
    v_bare = rt::strip(&{ let o100 = v_text.clone(); if rt::truthy(&o100) { o100 } else { rt::k(K + 0 /*  */).clone() } })?;
    v_bare = rt::strip(&rt::method(&rt::g(n::G_CORRECTING), "sub", &[rt::k(K + 0 /*  */).clone(), v_bare.clone()], &[])?)?;
    v_relative = rt::method(&rt::g(n::G_BARE_END_OF_RELATIVE), "match", &[v_bare.clone()], &[])?;
    if rt::truthy(&v_relative) {
        return Ok(rt::add(rt::k(K + 3 /* the end of  */), &rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::method(&v_relative, "group", &[V::Int(1)], &[])?)?)?], &[])?)?);
    }
    v_match = rt::method(&rt::g(n::G_BARE_DATE), "match", &[v_bare.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_word = rt::lower(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?;
    if rt::contains(&rt::lower(&rt::method(&v_match, "group", &[V::Int(0)], &[])?)?, rt::k(K + 5 /* end of */))? {
        return Ok(rt::add(rt::k(K + 3 /* the end of  */), &v_word)?);
    }
    return Ok(v_word.clone());
}
static SIG__only_a_date: rt::Sig = rt::Sig { name: "_only_a_date", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line is nothing but a date ("by june", "by christmas").
///
/// A date on its own is a follow-up, never a subject of its own: "by christmas" after a saving
/// goal used to be read as Christmas shopping and answered with a gift budget, and the money
/// question it really is never got asked.
pub fn is_only_a_date(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::Bool(rt::truthy(&self::_only_a_date(&[v_text.clone()])?)));
}
static SIG_is_only_a_date: rt::Sig = rt::Sig { name: "is_only_a_date", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The sum when the line corrects a figure with nothing but a figure, or 0.
///
/// A correction carries no saving word ("actually make that 1000", "sorry, 1500"), so a chat that
/// corrects its goal used to keep answering the sum it had before: the store said "Save 1000 pounds
/// - got it" and the date still worked on 500. The line has to be nothing but the figure, or "no,
/// 1000 a month" would be read as a new pot instead of a rate.
pub fn _only_a_sum(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_bare = V::Undef;
    let mut v_aim = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_figure = V::Undef;
    v_bare = rt::strip(&rt::method(&rt::g(n::G_CORRECTING), "sub", &[rt::k(K + 0 /*  */).clone(), rt::str(&{ let o101 = v_text.clone(); if rt::truthy(&o101) { o101 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)?;
    if (!rt::truthy(&v_bare) || rt::gt(&V::int(rt::len(&rt::split(&v_bare)?)?), &V::Int(4))?) {
        return Ok(V::Int(0));
    }
    v_aim = self::_a_sum(&[v_bare.clone()])?;
    v_rest = rt::strip(&rt::b(B::re_sub, &[rt::k(K + 30 /* [^a-z] */).clone(), rt::k(K + 0 /*  */).clone(), rt::lower(&rt::method(&rt::g(n::G_SUM), "sub", &[rt::k(K + 0 /*  */).clone(), v_bare.clone()], &[])?)?], &[])?)?;
    if rt::truthy(&v_rest) {
        return Ok(V::Int(0));
    }
    if !rt::truthy(&v_aim) {
        v_figure = rt::b(B::re_sub, &[rt::k(K + 31 /* [^0-9] */).clone(), rt::k(K + 0 /*  */).clone(), v_bare.clone()], &[])?;
        if (rt::ge(&V::int(rt::len(&v_figure)?), &V::Int(3))? && rt::ge(&rt::b(B::int, &[v_figure.clone()], &[])?, &V::Int(20))?) {
            return Ok(rt::b(B::int, &[v_figure.clone()], &[])?);
        }
        return Ok(V::Int(0));
    }
    return Ok(v_aim.clone());
}
static SIG__only_a_sum: rt::Sig = rt::Sig { name: "_only_a_sum", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line states a saving goal with a sum in it.
///
/// The chat module asks this before it offers a plan: "i want to save 2000 pounds by april" is a
/// money question, and "start with the smallest version of it" answers nothing about it.
pub fn asks_about_saving(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::Bool(rt::truthy(&self::_names_a_goal(&[v_text.clone()])?)));
}
static SIG_asks_about_saving: rt::Sig = rt::Sig { name: "asks_about_saving", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The goal less the money already in the pot: what is still to be found.
///
/// "i have 1000 saved already and want another 2000" is a £3,000 goal with £1,000 already there,
/// and every figure the person wants next - the monthly rate, the weeks left, the date - is about
/// the £2,000 still to find. The whole pot is the goal; the arithmetic is on the rest.
pub fn _the_money_still_to_find(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_whole = V::Undef;
    let mut v_held = V::Undef;
    v_whole = self::_the_goal_in_the_chat(&[v_memory.clone()])?;
    v_held = self::_the_money_already_held(&[v_memory.clone()])?;
    if (rt::truthy(&v_whole) && { let c102_0 = V::Int(0); let c102_1 = v_held.clone(); rt::lt(&c102_0, &c102_1)? && { let c102_2 = v_whole.clone(); rt::lt(&c102_1, &c102_2)? } }) {
        return Ok(rt::sub(&v_whole, &v_held)?);
    }
    return Ok(v_whole.clone());
}
static SIG__the_money_still_to_find: rt::Sig = rt::Sig { name: "_the_money_still_to_find", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The sum the person said they were saving, from the last few lines, or 0.
pub fn _the_goal_in_the_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    return Ok(self::_the_goal_named_in_a_line(&[v_memory.clone()])?);
}
static SIG__the_goal_in_the_chat: rt::Sig = rt::Sig { name: "_the_goal_in_the_chat", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The sum a line puts beside a saving word ("im saving 3000 for a car"), or 0.
pub fn _the_goal_named_in_a_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    let mut v_corrected = V::Undef;
    let mut v_aim = V::Undef;
    v_turns = V::list({ let mut l103: Vec<V> = Vec::new();
    for x104 in rt::iter(&{ let o105 = rt::get(&v_memory, rt::k(K + 10 /* turns */))?; if rt::truthy(&o105) { o105 } else { V::list(vec![]) } })? {
    let v_t = x104;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l103.push(v_t.clone());
    }
l103 });
    'l107: for x106 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_turns, &V::Int(-6), &V::None, &V::None)?], &[])?)? {
        v_turn = x106;
        v_line = rt::str(&{ let o108 = rt::get(&v_turn, rt::k(K + 11 /* user */))?; if rt::truthy(&o108) { o108 } else { rt::k(K + 0 /*  */).clone() } });
        v_corrected = self::_only_a_sum(&[v_line.clone()])?;
        if rt::truthy(&v_corrected) {
            return Ok(v_corrected.clone());
        }
        if rt::truthy(&self::the_pot_said_alone(&[v_line.clone()])?) {
            continue 'l107;
        }
        v_aim = self::_names_a_goal(&[v_line.clone()])?;
        if rt::truthy(&v_aim) {
            return Ok(v_aim.clone());
        }
    }
    return Ok(V::Int(0));
}
static SIG__the_goal_named_in_a_line: rt::Sig = rt::Sig { name: "_the_goal_named_in_a_line", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The sum said of the thing they are saving for, when no line named a goal, or 0.
pub fn _the_goal_said_as_a_price(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_recent = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    let mut v_aim = V::Undef;
    v_turns = V::list({ let mut l109: Vec<V> = Vec::new();
    for x110 in rt::iter(&{ let o111 = rt::get(&{ let o113 = v_memory.clone(); if rt::truthy(&o113) { o113 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 10 /* turns */))?; if rt::truthy(&o111) { o111 } else { V::list(vec![]) } })? {
    let v_t = x110;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l109.push(v_t.clone());
    }
l109 });
    v_recent = rt::slice(&v_turns, &V::Int(-6), &V::None, &V::None)?;
    if !{ let mut r114 = false;
    'g114: for x115 in rt::iter(&v_recent)? {
    let v_t = x115;
    if (rt::truthy(&rt::method(&rt::g(n::G_SAVING), "search", &[rt::str(&{ let o116 = rt::get(&v_t, rt::k(K + 11 /* user */))?; if rt::truthy(&o116) { o116 } else { rt::k(K + 0 /*  */).clone() } })], &[])?) && (!rt::truthy(&self::_a_sum(&[rt::str(&{ let o117 = rt::get(&v_t, rt::k(K + 11 /* user */))?; if rt::truthy(&o117) { o117 } else { rt::k(K + 0 /*  */).clone() } })])?) || rt::truthy(&self::_a_rate(&[rt::str(&{ let o118 = rt::get(&v_t, rt::k(K + 11 /* user */))?; if rt::truthy(&o118) { o118 } else { rt::k(K + 0 /*  */).clone() } })])?))) { r114 = true; break 'g114; }
    }
r114 } {
        return Ok(V::Int(0));
    }
    'l120: for x119 in rt::iter(&rt::b(B::reversed, &[v_recent.clone()], &[])?)? {
        v_turn = x119;
        v_line = rt::str(&{ let o121 = rt::get(&v_turn, rt::k(K + 11 /* user */))?; if rt::truthy(&o121) { o121 } else { rt::k(K + 0 /*  */).clone() } });
        if (!rt::truthy(&v_line) || rt::truthy(&self::the_pot_said_alone(&[v_line.clone()])?)) {
            continue 'l120;
        }
        if rt::truthy(&self::the_pot_they_are_on(&[v_line.clone()])?) {
            continue 'l120;
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_A_RATE), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_RATE_ANY_OTHER_PERIOD), "search", &[v_line.clone()], &[])?)) {
            continue 'l120;
        }
        if !(rt::truthy(&rt::method(&rt::g(n::G_PRICE_WORDS), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_TRAILING_SUM), "search", &[v_line.clone()], &[])?)) {
            continue 'l120;
        }
        if rt::truthy(&rt::method(&rt::g(n::G_NOT_A_PRICE), "search", &[v_line.clone()], &[])?) {
            continue 'l120;
        }
        v_aim = self::_a_sum(&[v_line.clone()])?;
        if (rt::truthy(&v_aim) && rt::ge(&v_aim, &V::Int(100))?) {
            return Ok(v_aim.clone());
        }
    }
    return Ok(V::Int(0));
}
static SIG__the_goal_said_as_a_price: rt::Sig = rt::Sig { name: "_the_goal_said_as_a_price", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the line names the time it has: "save 10k in 6 months", "5000 in a year".
///
/// A goal and a length are a whole question - the figure to put by each month - and the money
/// entry works it out from the line itself. Read as a goal on its own the same line got the
/// three rates nobody asked for ("For £10,000: £100 a month is 100 months, ...").
pub fn a_length_was_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_LENGTH_SAID), "search", &[rt::str(&{ let o122 = v_line.clone(); if rt::truthy(&o122) { o122 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)));
}
static SIG_a_length_was_said: rt::Sig = rt::Sig { name: "a_length_was_said", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when a line asks how long something takes, however much else it says.
pub fn _a_length_was_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_LENGTH_WAS_ASKED), "search", &[rt::str(&{ let o123 = v_line.clone(); if rt::truthy(&o123) { o123 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)));
}
static SIG__a_length_was_asked: rt::Sig = rt::Sig { name: "_a_length_was_asked", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The person's line before this one, or "" - the ask a follow-up is repeating.
pub fn _the_line_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    v_turns = V::list({ let mut l124: Vec<V> = Vec::new();
    for x125 in rt::iter(&{ let o126 = rt::get(&{ let o128 = v_memory.clone(); if rt::truthy(&o128) { o128 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 10 /* turns */))?; if rt::truthy(&o126) { o126 } else { rt::k(K + 18).clone() } })? {
    let v_t = x125;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l124.push(v_t.clone());
    }
l124 });
    if !rt::truthy(&v_turns) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(rt::str(&{ let o129 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 11 /* user */))?; if rt::truthy(&o129) { o129 } else { rt::k(K + 0 /*  */).clone() } }));
}
static SIG__the_line_before: rt::Sig = rt::Sig { name: "_the_line_before", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The pot stated in the bot's last few answers, or 0.
pub fn _the_goal_in_the_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_found = V::Undef;
    let mut v_value = V::Undef;
    v_turns = V::list({ let mut l130: Vec<V> = Vec::new();
    for x131 in rt::iter(&{ let o132 = rt::get(&v_memory, rt::k(K + 10 /* turns */))?; if rt::truthy(&o132) { o132 } else { V::list(vec![]) } })? {
    let v_t = x131;
    if !(rt::isa(&v_t, &[B::dict]) && rt::truthy(&rt::get(&v_t, rt::k(K + 13 /* bot */))?)) { continue; }
    l130.push(v_t.clone());
    }
l130 });
    'l134: for x133 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_turns, &V::Int(-3), &V::None, &V::None)?], &[])?)? {
        v_turn = x133;
        'l137: for x135 in rt::iter(&rt::method(&rt::g(n::G_A_GOAL_STATED), "finditer", &[rt::str(&{ let o136 = rt::get(&v_turn, rt::k(K + 13 /* bot */))?; if rt::truthy(&o136) { o136 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)? {
            v_found = x135;
            let r138: Result<(), rt::Exc> = 't138: {
                v_value = rt::tr!('t138, rt::b(B::float, &[rt::tr!('t138, rt::method(&rt::tr!('t138, rt::method(&v_found, "group", &[V::Int(1)], &[])), "replace", &[rt::k(K + 1 /* , */).clone(), rt::k(K + 0 /*  */).clone()], &[]))], &[]));
                Ok(())
            };
            if let Err(e138) = r138 {
                if e138.is(&[rt::Kind::ValueError]) {
                    continue 'l137;
                } else
                {
                return Err(e138);
                }
            }
            if rt::eq_str(&rt::lower(&{ let o139 = rt::method(&v_found, "group", &[V::Int(2)], &[])?; if rt::truthy(&o139) { o139 } else { rt::k(K + 0 /*  */).clone() } })?, "k") {
                let mut y140 = v_value.clone();
                let z140 = V::Int(1000);
                y140 = rt::mul(&y140, &z140)?;
                v_value = y140;
            }
            v_value = rt::b(B::int, &[v_value.clone()], &[])?;
            if rt::ge(&v_value, &V::Int(100))? {
                return Ok(v_value.clone());
            }
        }
    }
    return Ok(V::Int(0));
}
static SIG__the_goal_in_the_answer: rt::Sig = rt::Sig { name: "_the_goal_in_the_answer", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The line read as a saving goal on a new sum, or "".
///
/// Only when the line is that and nothing else, and only when a goal is already in the chat: a
/// sum with no question around it after one is the same arithmetic on a different figure.
pub fn another_sum_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_found = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_talked_money = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    let mut v_figure = V::Undef;
    v_found = { let o142 = rt::method(&rt::g(n::G_ANOTHER_SUM), "match", &[rt::str(&{ let o143 = v_text.clone(); if rt::truthy(&o143) { o143 } else { rt::k(K + 0 /*  */).clone() } })], &[])?; if rt::truthy(&o142) { o142 } else { rt::method(&rt::g(n::G_A_GOAL_SUM), "match", &[rt::str(&{ let o141 = v_text.clone(); if rt::truthy(&o141) { o141 } else { rt::k(K + 0 /*  */).clone() } })], &[])? } };
    if !rt::truthy(&v_found) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_turns = V::list({ let mut l144: Vec<V> = Vec::new();
    for x145 in rt::iter(&{ let o146 = rt::get(&v_memory, rt::k(K + 10 /* turns */))?; if rt::truthy(&o146) { o146 } else { V::list(vec![]) } })? {
    let v_t = x145;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l144.push(v_t.clone());
    }
l144 });
    v_talked_money = V::Bool(false);
    'l148: for x147 in rt::iter(&rt::slice(&v_turns, &V::Int(-2), &V::None, &V::None)?)? {
        v_turn = x147;
        v_line = rt::str(&{ let o149 = rt::get(&v_turn, rt::k(K + 11 /* user */))?; if rt::truthy(&o149) { o149 } else { rt::k(K + 0 /*  */).clone() } });
        if (rt::truthy(&self::_only_a_sum(&[v_line.clone()])?) || rt::truthy(&self::_names_a_goal(&[v_line.clone()])?)) {
            v_talked_money = V::Bool(true);
        }
    }
    if !rt::truthy(&v_talked_money) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_figure = self::_a_sum(&[v_text.clone()])?;
    if (!rt::truthy(&v_figure) || rt::lt(&v_figure, &V::Int(100))?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(rt::rem(rt::k(K + 33 /* save £%s */), &rt::b(B::format, &[v_figure.clone(), rt::k(K + 1 /* , */).clone()], &[])?)?);
}
static SIG_another_sum_asked: rt::Sig = rt::Sig { name: "another_sum_asked", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when a rate the person gave is already in the chat.
pub fn _a_rate_is_settled(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    v_turns = V::list({ let mut l150: Vec<V> = Vec::new();
    for x151 in rt::iter(&{ let o152 = rt::get(&v_memory, rt::k(K + 10 /* turns */))?; if rt::truthy(&o152) { o152 } else { V::list(vec![]) } })? {
    let v_t = x151;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l150.push(v_t.clone());
    }
l150 });
    'l154: for x153 in rt::iter(&rt::slice(&v_turns, &V::Int(-4), &V::None, &V::None)?)? {
        v_turn = x153;
        if rt::truthy(&rt::method(&rt::g(n::G_A_RATE), "search", &[rt::str(&{ let o155 = rt::get(&v_turn, rt::k(K + 11 /* user */))?; if rt::truthy(&o155) { o155 } else { rt::k(K + 0 /*  */).clone() } })], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_rate_is_settled: rt::Sig = rt::Sig { name: "_a_rate_is_settled", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The goal at a rate given in weeks, fortnights or years, in that same unit.
///
/// A part payment is another one, so a goal that does not divide exactly rounds up: £1,200 at £50
/// a week is 24 weeks, and £1,250 at the same rate is 25 payments.
pub fn _the_length_at_that_rate(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_goal = a[0].clone();
    let mut v_rate = a[1].clone();
    let mut v_period = a[2].clone();
    let mut v_pot = a[3].clone();
    let mut v_count = V::Undef;
    let mut v_said = V::Undef;
    let mut v_line = V::Undef;
    let mut v_months = V::Undef;
    v_count = rt::neg(&rt::floor_div(&rt::neg(&v_goal)?, &v_rate)?)?;
    v_said = if rt::truthy(&v_pot) { rt::rem(rt::k(K + 25 /* the £%s still to find takes  */), &rt::b(B::format, &[v_goal.clone(), rt::k(K + 1 /* , */).clone()], &[])?)? } else { rt::rem(rt::k(K + 26 /* £%s takes  */), &rt::b(B::format, &[v_goal.clone(), rt::k(K + 1 /* , */).clone()], &[])?)? };
    v_line = rt::rem(rt::k(K + 34 /* At £%s a %s, %s%s %s */), &V::tuple(vec![rt::b(B::format, &[v_rate.clone(), rt::k(K + 1 /* , */).clone()], &[])?, v_period.clone(), v_said.clone(), v_count.clone(), if rt::eq(&v_count, &V::Int(1)) { v_period.clone() } else { rt::add(&v_period, rt::k(K + 35 /* s */))? }]))?;
    if rt::eq_str(&v_period, "year") {
        return Ok(rt::add(&v_line, rt::k(K + 37 /* . */))?);
    }
    v_months = rt::b(B::int, &[rt::b(B::round, &[rt::mul(&v_count, &rt::index(&rt::g(n::G_MONTHS_IN_A), &v_period)?)?], &[])?], &[])?;
    if (!rt::eq_str(&v_period, "month") && rt::ge(&v_months, &V::Int(2))?) {
        let z156 = rt::rem(rt::k(K + 38 /*  (about %s) */), &self::_months(&[v_months.clone()])?)?;
        rt::iadd(&mut v_line, &z156)?;
    }
    return Ok(rt::add(&v_line, rt::k(K + 37 /* . */))?);
}
static SIG__the_length_at_that_rate: rt::Sig = rt::Sig { name: "_the_length_at_that_rate", params: &["goal", "rate", "period", "pot"], positional: 4, vararg: false, kwarg: false };

/// The rate and the period when the person gave one in weeks, fortnights or years.
pub fn _a_rate_in_another_period(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_found = V::Undef;
    let mut v_value = V::Undef;
    v_turns = V::list({ let mut l157: Vec<V> = Vec::new();
    for x158 in rt::iter(&{ let o159 = rt::get(&{ let o161 = v_memory.clone(); if rt::truthy(&o161) { o161 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 10 /* turns */))?; if rt::truthy(&o159) { o159 } else { V::list(vec![]) } })? {
    let v_t = x158;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l157.push(v_t.clone());
    }
l157 });
    'l163: for x162 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_turns, &V::Int(-6), &V::None, &V::None)?], &[])?)? {
        v_turn = x162;
        v_found = rt::method(&rt::g(n::G_A_RATE_ANY_OTHER_PERIOD), "search", &[rt::str(&{ let o164 = rt::get(&v_turn, rt::k(K + 11 /* user */))?; if rt::truthy(&o164) { o164 } else { rt::k(K + 0 /*  */).clone() } })], &[])?;
        if !rt::truthy(&v_found) {
            continue 'l163;
        }
        let r165: Result<(), rt::Exc> = 't165: {
            v_value = rt::tr!('t165, rt::b(B::int, &[rt::tr!('t165, rt::method(&rt::tr!('t165, rt::method(&v_found, "group", &[V::Int(1)], &[])), "replace", &[rt::k(K + 1 /* , */).clone(), rt::k(K + 0 /*  */).clone()], &[]))], &[]));
            Ok(())
        };
        if let Err(e165) = r165 {
            if e165.is(&[rt::Kind::ValueError]) {
                continue 'l163;
            } else
            {
            return Err(e165);
            }
        }
        if rt::ge(&v_value, &V::Int(5))? {
            return Ok(V::tuple(vec![v_value.clone(), rt::lower(&rt::method(&v_found, "group", &[V::Int(2)], &[])?)?]));
        }
    }
    return Ok(rt::k(K + 39).clone());
}
static SIG__a_rate_in_another_period: rt::Sig = rt::Sig { name: "_a_rate_in_another_period", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the figure in `found` is what the person is paid, not what they put by.
pub fn _is_an_income(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_found = a[1].clone();
    let mut v_before = V::Undef;
    v_before = rt::index(&rt::method(&rt::g(n::G_CLAUSE_EDGE), "split", &[rt::slice(&rt::str(&{ let o166 = v_line.clone(); if rt::truthy(&o166) { o166 } else { rt::k(K + 0 /*  */).clone() } }), &V::None, &rt::method(&v_found, "start", &[], &[])?, &V::None)?], &[])?, &V::Int(-1))?;
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_INCOME_FRAME), "search", &[v_before.clone()], &[])?)));
}
static SIG__is_an_income: rt::Sig = rt::Sig { name: "_is_an_income", params: &["line", "found"], positional: 2, vararg: false, kwarg: false };

/// True when the figure in `found` is money that goes out each month, not money put by.
pub fn _is_an_outgoing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_found = a[1].clone();
    let mut v_text = V::Undef;
    v_text = rt::str(&{ let o167 = v_line.clone(); if rt::truthy(&o167) { o167 } else { rt::k(K + 0 /*  */).clone() } });
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_OUTGOING_FRAME), "search", &[rt::slice(&v_text, &rt::b(B::max, &[V::Int(0), rt::sub(&rt::method(&v_found, "start", &[], &[])?, &V::Int(40))?], &[])?, &rt::add(&rt::method(&v_found, "end", &[], &[])?, &V::Int(40))?, &V::None)?], &[])?)));
}
static SIG__is_an_outgoing: rt::Sig = rt::Sig { name: "_is_an_outgoing", params: &["line", "found"], positional: 2, vararg: false, kwarg: false };

/// True when this figure a month is neither what they put by nor a sum towards a goal.
pub fn _is_not_a_rate(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_found = a[1].clone();
    return Ok({ let o168 = self::_is_an_income(&[v_line.clone(), v_found.clone()])?; if rt::truthy(&o168) { o168 } else { self::_is_an_outgoing(&[v_line.clone(), v_found.clone()])? } });
}
static SIG__is_not_a_rate: rt::Sig = rt::Sig { name: "_is_not_a_rate", params: &["line", "found"], positional: 2, vararg: false, kwarg: false };

/// The month's money the person says they are paid, or 0.
///
/// Kept apart from the rate because the two answer different questions: the pay is what the
/// length question has to ask about ("how much of that can you put by"), and the rate is what it
/// can already do the sum with.
pub fn _the_income_in_the_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    let mut v_found = V::Undef;
    let mut v_value = V::Undef;
    v_turns = V::list({ let mut l169: Vec<V> = Vec::new();
    for x170 in rt::iter(&{ let o171 = rt::get(&v_memory, rt::k(K + 10 /* turns */))?; if rt::truthy(&o171) { o171 } else { V::list(vec![]) } })? {
    let v_t = x170;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l169.push(v_t.clone());
    }
l169 });
    'l173: for x172 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_turns, &V::Int(-6), &V::None, &V::None)?], &[])?)? {
        v_turn = x172;
        v_line = rt::str(&{ let o174 = rt::get(&v_turn, rt::k(K + 11 /* user */))?; if rt::truthy(&o174) { o174 } else { rt::k(K + 0 /*  */).clone() } });
        'l176: for x175 in rt::iter(&rt::method(&rt::g(n::G_A_RATE), "finditer", &[v_line.clone()], &[])?)? {
            v_found = x175;
            if !rt::truthy(&self::_is_an_income(&[v_line.clone(), v_found.clone()])?) {
                continue 'l176;
            }
            v_value = self::_a_sum_named(&[rt::method(&v_found, "group", &[V::Int(1)], &[])?])?;
            if rt::truthy(&v_value) {
                return Ok(v_value.clone());
            }
        }
    }
    return Ok(V::Int(0));
}
static SIG__the_income_in_the_chat: rt::Sig = rt::Sig { name: "_the_income_in_the_chat", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the line puts money by at a rate, whatever else it says.
pub fn _is_a_rate_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_found = V::Undef;
    'l179: for x177 in rt::iter(&rt::method(&rt::g(n::G_A_RATE), "finditer", &[rt::str(&{ let o178 = v_line.clone(); if rt::truthy(&o178) { o178 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)? {
        v_found = x177;
        if !rt::truthy(&self::_is_not_a_rate(&[rt::str(&{ let o180 = v_line.clone(); if rt::truthy(&o180) { o180 } else { rt::k(K + 0 /*  */).clone() } }), v_found.clone()])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__is_a_rate_line: rt::Sig = rt::Sig { name: "_is_a_rate_line", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The monthly rate a line puts right, or 0.
///
/// "i can put by 250 a month" / "actually i can do 300 now ive paid the car off" is one rate
/// written twice, and the second one is the rate: the car is paid off, so the 250 is old news.
/// The sum in the second line often has no "a month" after it, because the month was never in
/// question, so `A_RATE` cannot see it - and every sum the chat works out afterwards (the
/// length, the figure a week, the date it lands) was worked out at the rate the person had
/// already left behind.
pub fn a_rate_put_right(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_before = a[1].clone();
    let mut v_figures = V::Undef;
    let mut v_after_a_no = V::Undef;
    let mut v_with_the_month = V::Undef;
    v_line = rt::str(&{ let o181 = v_line.clone(); if rt::truthy(&o181) { o181 } else { rt::k(K + 0 /*  */).clone() } });
    if (rt::truthy(&v_before) && rt::truthy(&rt::method(&rt::g(n::G_A_MORE_LIKE), "search", &[v_line.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_A_RATE_PUT_RIGHT), "search", &[v_line.clone()], &[])?) && rt::truthy(&self::_is_a_rate_line(&[v_before.clone()])?) && !rt::truthy(&rt::method(&rt::g(n::G__OTHER_FIGURE_WORDS), "search", &[v_line.clone()], &[])?)) {
        v_figures = rt::method(&rt::g(n::G_A_LONE_SUM), "findall", &[v_line.clone()], &[])?;
        if rt::eq(&V::int(rt::len(&v_figures)?), &V::Int(1)) {
            return Ok(self::_a_sum_named(&[rt::index(&v_figures, &V::Int(0))?])?);
        }
    }
    v_after_a_no = rt::method(&rt::g(n::G_A_NO_THEN_A_RATE), "search", &[v_line.clone()], &[])?;
    if (rt::truthy(&v_after_a_no) && !rt::truthy(&rt::method(&rt::g(n::G_A_SPENT_ON), "search", &[rt::slice(&v_line, &rt::method(&v_after_a_no, "end", &[], &[])?, &V::None, &V::None)?], &[])?)) {
        return Ok(self::_a_sum_named(&[rt::method(&v_after_a_no, "group", &[V::Int(1)], &[])?])?);
    }
    if (!rt::truthy(&rt::method(&rt::g(n::G_A_RATE_PUT_RIGHT), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__OTHER_FIGURE_WORDS), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::Int(0));
    }
    v_with_the_month = rt::method(&rt::g(n::G_A_SUM_A_MONTH), "search", &[v_line.clone()], &[])?;
    if rt::truthy(&v_with_the_month) {
        return Ok(self::_a_sum_named(&[rt::method(&v_with_the_month, "group", &[V::Int(1)], &[])?])?);
    }
    v_figures = rt::method(&rt::g(n::G_A_LONE_SUM), "findall", &[v_line.clone()], &[])?;
    if !rt::eq(&V::int(rt::len(&v_figures)?), &V::Int(1)) {
        return Ok(V::Int(0));
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_A_CAN_CARRY_IT), "search", &[v_line.clone()], &[])?) {
        if (!rt::truthy(&rt::method(&rt::g(n::G_A_CORRECTION_AND_A_FIGURE), "match", &[rt::strip(&v_line)?], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__NOT_THE_RATE), "search", &[v_line.clone()], &[])?)) {
            return Ok(V::Int(0));
        }
    }
    return Ok(self::_a_sum_named(&[rt::index(&v_figures, &V::Int(0))?])?);
}
static SIG_a_rate_put_right: rt::Sig = rt::Sig { name: "a_rate_put_right", params: &["line", "before"], positional: 2, vararg: false, kwarg: false };

/// One sum as a number, or 0 when it is not a rate anybody could put by.
pub fn _a_sum_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_figure = a[0].clone();
    let mut v_value = V::Undef;
    let r182: Result<(), rt::Exc> = 't182: {
        v_value = rt::tr!('t182, rt::b(B::int, &[rt::tr!('t182, rt::method(&rt::str(&v_figure), "replace", &[rt::k(K + 1 /* , */).clone(), rt::k(K + 0 /*  */).clone()], &[]))], &[]));
        Ok(())
    };
    if let Err(e182) = r182 {
        if e182.is(&[rt::Kind::TypeError, rt::Kind::ValueError]) {
            return Ok(V::Int(0));
        } else
        {
        return Err(e182);
        }
    }
    return Ok(if rt::ge(&v_value, &V::Int(10))? { v_value.clone() } else { V::Int(0) });
}
static SIG__a_sum_named: rt::Sig = rt::Sig { name: "_a_sum_named", params: &["figure"], positional: 1, vararg: false, kwarg: false };

/// The sum a month the person has settled on, reading the last few lines in order, or 0.
///
/// Read forwards, so the newest word on it wins: a rate put right after a rate is the rate, and
/// everything the chat works out from here - the length, the figure a week, the date it lands -
/// is worked out on what the person can put by now.
pub fn _the_rate_in_the_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_settled = V::Undef;
    let mut v_before = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    let mut v_found = V::Undef;
    let mut v_value = V::Undef;
    let mut v_put_right = V::Undef;
    v_turns = rt::slice(&V::list({ let mut l183: Vec<V> = Vec::new();
    for x184 in rt::iter(&{ let o185 = rt::get(&v_memory, rt::k(K + 10 /* turns */))?; if rt::truthy(&o185) { o185 } else { V::list(vec![]) } })? {
    let v_t = x184;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l183.push(v_t.clone());
    }
l183 }), &V::Int(-6), &V::None, &V::None)?;
    v_settled = V::Int(0);
    v_before = rt::k(K + 0 /*  */).clone();
    'l187: for x186 in rt::iter(&v_turns)? {
        v_turn = x186;
        v_line = rt::str(&{ let o188 = rt::get(&v_turn, rt::k(K + 11 /* user */))?; if rt::truthy(&o188) { o188 } else { rt::k(K + 0 /*  */).clone() } });
        'l190: for x189 in rt::iter(&rt::method(&rt::g(n::G_A_RATE), "finditer", &[v_line.clone()], &[])?)? {
            v_found = x189;
            if rt::truthy(&self::_is_not_a_rate(&[v_line.clone(), v_found.clone()])?) {
                continue 'l190;
            }
            v_value = self::_a_sum_named(&[rt::method(&v_found, "group", &[V::Int(1)], &[])?])?;
            if rt::truthy(&v_value) {
                v_settled = v_value.clone();
            }
            continue 'l190;
        }
        if rt::truthy(&v_settled) {
            v_put_right = self::a_rate_put_right(&[v_line.clone(), v_before.clone()])?;
            if rt::truthy(&v_put_right) {
                v_settled = v_put_right.clone();
            }
        }
        v_before = v_line.clone();
    }
    return Ok(v_settled.clone());
}
static SIG__the_rate_in_the_chat: rt::Sig = rt::Sig { name: "_the_rate_in_the_chat", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The month the goal was put in, from the last few lines, or "".
pub fn _the_date_in_the_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    let mut v_when = V::Undef;
    v_turns = V::list({ let mut l191: Vec<V> = Vec::new();
    for x192 in rt::iter(&{ let o193 = rt::get(&v_memory, rt::k(K + 10 /* turns */))?; if rt::truthy(&o193) { o193 } else { V::list(vec![]) } })? {
    let v_t = x192;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l191.push(v_t.clone());
    }
l191 });
    'l195: for x194 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_turns, &V::Int(-6), &V::None, &V::None)?], &[])?)? {
        v_turn = x194;
        v_line = rt::str(&{ let o196 = rt::get(&v_turn, rt::k(K + 11 /* user */))?; if rt::truthy(&o196) { o196 } else { rt::k(K + 0 /*  */).clone() } });
        v_when = { let o197 = self::_only_a_date(&[v_line.clone()])?; if rt::truthy(&o197) { o197 } else { self::_a_date(&[v_line.clone()])? } };
        if rt::truthy(&v_when) {
            return Ok(v_when.clone());
        }
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__the_date_in_the_chat: rt::Sig = rt::Sig { name: "_the_date_in_the_chat", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The months from this one to the month the person named: "by december" said in November is
/// one month off, whichever December that is.
pub fn _months_left(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_when = a[0].clone();
    let mut v_today = V::Undef;
    let mut v_word = V::Undef;
    let mut v_month = V::Undef;
    let mut v_number = V::Undef;
    let mut v_year = V::Undef;
    v_today = rt::b(B::datetime_today, &[], &[])?;
    v_word = rt::lower(&rt::str(&{ let o198 = v_when.clone(); if rt::truthy(&o198) { o198 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if (rt::contains(&v_word, rt::k(K + 7 /* this month */))? || rt::contains(&v_word, rt::k(K + 40 /* this week */))?) {
        return Ok(V::Int(0));
    }
    if rt::contains(&v_word, rt::k(K + 41 /* next month */))? {
        return Ok(V::Int(1));
    }
    v_month = self::_month_of(&[v_when.clone()])?;
    if !rt::truthy(&v_month) {
        return Ok(V::Int(0));
    }
    v_number = rt::add(&rt::method(&rt::g(n::G_MONTHS), "index", &[v_month.clone()], &[])?, &V::Int(1))?;
    v_year = rt::add(&rt::getattr(&v_today, "year")?, &if rt::le(&v_number, &rt::getattr(&v_today, "month")?)? { V::Int(1) } else { V::Int(0) })?;
    return Ok(rt::b(B::max, &[rt::add(&rt::mul(&rt::sub(&v_year, &rt::getattr(&v_today, "year")?)?, &V::Int(12))?, &rt::sub(&v_number, &rt::getattr(&v_today, "month")?)?)?, V::Int(0)], &[])?);
}
static SIG__months_left: rt::Sig = rt::Sig { name: "_months_left", params: &["when"], positional: 1, vararg: false, kwarg: false };

/// The length as months, with the years in it once it is over a year.
///
/// "£3,000 at £250 a month is 12 months" makes the person do the counting again; the money entry
/// already says "32 months, about 2 years and 8 months", and a length is only useful if it is
/// the length they can feel.
pub fn _months(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_n = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_years = V::Undef;
    let mut v_months = V::Undef;
    let mut v_parts = V::Undef;
    v_said = rt::rem(rt::k(K + 42 /* %s month%s */), &V::tuple(vec![rt::b(B::format, &[v_n.clone(), rt::k(K + 1 /* , */).clone()], &[])?, if rt::eq(&v_n, &V::Int(1)) { rt::k(K + 0 /*  */).clone() } else { rt::k(K + 35 /* s */).clone() }]))?;
    if rt::lt(&v_n, &V::Int(12))? {
        return Ok(v_said.clone());
    }
    let w199 = rt::b(B::divmod, &[v_n.clone(), V::Int(12)], &[])?;
    let u199 = rt::unpack(&w199, 2)?;
    v_years = u199[0].clone();
    v_months = u199[1].clone();
    v_parts = V::list(vec![]);
    if rt::truthy(&v_years) {
        let _ = rt::method(&v_parts, "append", &[rt::rem(rt::k(K + 43 /* %s year%s */), &V::tuple(vec![rt::b(B::format, &[v_years.clone(), rt::k(K + 1 /* , */).clone()], &[])?, if rt::eq(&v_years, &V::Int(1)) { rt::k(K + 0 /*  */).clone() } else { rt::k(K + 35 /* s */).clone() }]))?], &[])?;
    }
    if rt::truthy(&v_months) {
        let _ = rt::method(&v_parts, "append", &[rt::rem(rt::k(K + 42 /* %s month%s */), &V::tuple(vec![v_months.clone(), if rt::eq(&v_months, &V::Int(1)) { rt::k(K + 0 /*  */).clone() } else { rt::k(K + 35 /* s */).clone() }]))?], &[])?;
    }
    return Ok(rt::add(&rt::add(&v_said, rt::k(K + 44 /* , about  */))?, &rt::method(rt::k(K + 45 /*  and  */), "join", &[v_parts.clone()], &[])?)?);
}
static SIG__months: rt::Sig = rt::Sig { name: "_months", params: &["n"], positional: 1, vararg: false, kwarg: false };

/// The answer to a bare date asked after the rate was already chosen, or "".
///
/// Once someone has said what they can put by ("if we put by 150 a month"), a date on its own is
/// not a request for a new weekly figure - the money entry would answer it with "£3,000 by
/// December is about £700 a week", which argues with the rate they just gave. It asks whether
/// that rate gets there by then, and the honest answer puts the two figures side by side: how
/// long the rate takes, how far off the date is, and what it would take instead.
pub fn a_date_on_a_settled_rate(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_when = V::Undef;
    let mut v_rate = V::Undef;
    let mut v_goal = V::Undef;
    v_when = self::_only_a_date(&[v_text.clone()])?;
    if (!rt::truthy(&v_when) || !rt::truthy(&self::_a_rate_is_settled(&[v_memory.clone()])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    let p200_0 = self::_the_rate_in_the_chat(&[v_memory.clone()])?;
    let p200_1 = self::_the_money_still_to_find(&[v_memory.clone()])?;
    v_rate = p200_0;
    v_goal = p200_1;
    return Ok(self::_a_date_on_a_rate(&[v_goal.clone(), v_rate.clone(), v_when.clone()])?);
}
static SIG_a_date_on_a_settled_rate: rt::Sig = rt::Sig { name: "a_date_on_a_settled_rate", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The rate against the month it has to reach: whether it gets there, and what would.
pub fn _a_date_on_a_rate(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_goal = a[0].clone();
    let mut v_rate = a[1].clone();
    let mut v_when = a[2].clone();
    let mut v_left = V::Undef;
    let mut v_months = V::Undef;
    let mut v_name = V::Undef;
    let mut v_goal_text = V::Undef;
    let mut v_rate_text = V::Undef;
    let mut v_need = V::Undef;
    let mut v_part = V::Undef;
    v_left = self::_months_left(&[v_when.clone()])?;
    if (!rt::truthy(&v_rate) || !rt::truthy(&v_goal) || rt::le(&v_goal, &v_rate)? || rt::lt(&v_left, &V::Int(1))?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_months = rt::neg(&rt::floor_div(&rt::neg(&v_goal)?, &v_rate)?)?;
    v_name = if rt::truthy(&rt::method(&v_when, "startswith", &[rt::k(K + 3 /* the end of  */).clone()], &[])?) { v_when.clone() } else { rt::method(&v_when, "capitalize", &[], &[])? };
    v_goal_text = rt::rem(rt::k(K + 23 /* £%s */), &rt::b(B::format, &[v_goal.clone(), rt::k(K + 1 /* , */).clone()], &[])?)?;
    v_rate_text = rt::rem(rt::k(K + 46 /* £%s a month */), &rt::b(B::format, &[v_rate.clone(), rt::k(K + 1 /* , */).clone()], &[])?)?;
    if rt::le(&v_months, &v_left)? {
        return Ok(rt::rem(rt::k(K + 47), &V::tuple(vec![v_goal_text.clone(), v_rate_text.clone(), self::_months(&[v_months.clone()])?, v_name.clone(), self::_months(&[v_left.clone()])?]))?);
    }
    v_need = rt::neg(&rt::floor_div(&rt::neg(&v_goal)?, &v_left)?)?;
    v_need = rt::b(B::int, &[rt::mul(&rt::neg(&rt::floor_div(&rt::neg(&v_need)?, &V::Int(10))?)?, &V::Int(10))?], &[])?;
    v_part = rt::b(B::min, &[rt::mul(&v_rate, &v_left)?, v_goal.clone()], &[])?;
    return Ok(rt::rem(rt::k(K + 48), &V::tuple(vec![v_goal_text.clone(), v_rate_text.clone(), self::_months(&[v_months.clone()])?, v_name.clone(), self::_months(&[v_left.clone()])?, rt::b(B::format, &[v_need.clone(), rt::k(K + 1 /* , */).clone()], &[])?, v_rate_text.clone(), rt::b(B::format, &[v_part.clone(), rt::k(K + 1 /* , */).clone()], &[])?]))?);
}
static SIG__a_date_on_a_rate: rt::Sig = rt::Sig { name: "_a_date_on_a_rate", params: &["goal", "rate", "when"], positional: 3, vararg: false, kwarg: false };

/// True when the line asks whether the rate already in the chat does the job.
pub fn asks_if_the_rate_is_enough(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_ASKS_IF_ENOUGH), "match", &[rt::str(&{ let o201 = v_text.clone(); if rt::truthy(&o201) { o201 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)));
}
static SIG_asks_if_the_rate_is_enough: rt::Sig = rt::Sig { name: "asks_if_the_rate_is_enough", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The verdict on the rate the chat holds, in its short form, or "".
///
/// "i want to save 3000 pounds by christmas" / "i can put by 200 a month" / "is that enough"
/// ended in "Sounds good." - the opposite of what the answer a turn earlier had just worked out
/// (that the rate does not get there). The sum is already in `_a_date_on_a_rate`; what this line
/// wants is the verdict first and the figures behind it, not the same long sentence twice, so
/// the date is answered in one line and the figures are only the ones the verdict turns on.
pub fn a_yes_no_about_the_rate(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_goal = V::Undef;
    let mut v_rate = V::Undef;
    let mut v_months = V::Undef;
    let mut v_when = V::Undef;
    let mut v_left = V::Undef;
    let mut v_goal_text = V::Undef;
    let mut v_rate_only = V::Undef;
    let mut v_rate_text = V::Undef;
    let mut v_spare = V::Undef;
    let mut v_room = V::Undef;
    let mut v_part = V::Undef;
    if (!rt::truthy(&self::asks_if_the_rate_is_enough(&[v_text.clone()])?) || !rt::isa(&v_memory, &[B::dict])) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    let p202_0 = self::_the_money_still_to_find(&[v_memory.clone()])?;
    let p202_1 = self::_the_rate_in_the_chat(&[v_memory.clone()])?;
    v_goal = p202_0;
    v_rate = p202_1;
    if (!rt::truthy(&v_goal) || !rt::truthy(&v_rate)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_months = rt::neg(&rt::floor_div(&rt::neg(&v_goal)?, &v_rate)?)?;
    v_when = self::_the_date_in_the_chat(&[v_memory.clone()])?;
    v_left = if rt::truthy(&v_when) { self::_months_left(&[v_when.clone()])? } else { V::Int(0) };
    v_goal_text = rt::rem(rt::k(K + 23 /* £%s */), &rt::b(B::format, &[v_goal.clone(), rt::k(K + 1 /* , */).clone()], &[])?)?;
    v_rate_only = rt::rem(rt::k(K + 46 /* £%s a month */), &rt::b(B::format, &[v_rate.clone(), rt::k(K + 1 /* , */).clone()], &[])?)?;
    v_rate_text = rt::rem(rt::k(K + 49 /* at %s */), &v_rate_only)?;
    if (!rt::truthy(&v_when) || !rt::truthy(&v_left)) {
        return Ok(rt::rem(rt::k(K + 50), &V::tuple(vec![v_goal_text.clone(), v_rate_text.clone(), self::_months(&[v_months.clone()])?]))?);
    }
    if rt::le(&v_months, &v_left)? {
        v_spare = rt::sub(&v_left, &v_months)?;
        v_room = if rt::truthy(&v_spare) { rt::rem(rt::k(K + 51 /* %s month%s to spare */), &V::tuple(vec![v_spare.clone(), if rt::eq(&v_spare, &V::Int(1)) { rt::k(K + 0 /*  */).clone() } else { rt::k(K + 35 /* s */).clone() }]))? } else { rt::k(K + 52 /* nothing to spare */).clone() };
        return Ok(rt::rem(rt::k(K + 53), &V::tuple(vec![v_rate_only.clone(), v_goal_text.clone(), rt::method(&rt::str(&v_when), "capitalize", &[], &[])?, v_room.clone()]))?);
    }
    v_part = rt::b(B::min, &[rt::mul(&v_rate, &v_left)?, v_goal.clone()], &[])?;
    return Ok(rt::rem(rt::k(K + 54), &V::tuple(vec![v_rate_text.clone(), rt::b(B::format, &[v_part.clone(), rt::k(K + 1 /* , */).clone()], &[])?, v_goal_text.clone(), rt::method(&rt::str(&v_when), "capitalize", &[], &[])?, v_goal_text.clone(), self::_months(&[v_months.clone()])?]))?);
}
static SIG_a_yes_no_about_the_rate: rt::Sig = rt::Sig { name: "a_yes_no_about_the_rate", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the line asks what extra a month the goal and the date need.
pub fn asks_how_much_more_a_month(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_ASKS_HOW_MUCH_MORE), "match", &[rt::str(&{ let o203 = v_text.clone(); if rt::truthy(&o203) { o203 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)));
}
static SIG_asks_how_much_more_a_month: rt::Sig = rt::Sig { name: "asks_how_much_more_a_month", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The extra a month the date needs, or "" - the question the verdict above invites.
///
/// "so the rest wants more a month or a later date" is an invitation, and "and how much more a
/// month would do it" is the natural next line. Unread, it went to the goal's own entry and
/// printed the first answer again, word for word, three turns later.
pub fn the_extra_a_month_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_goal = V::Undef;
    let mut v_rate = V::Undef;
    let mut v_when = V::Undef;
    let mut v_left = V::Undef;
    let mut v_months = V::Undef;
    let mut v_spare = V::Undef;
    let mut v_need = V::Undef;
    let mut v_more = V::Undef;
    let mut v_left_text = V::Undef;
    if (!rt::truthy(&self::asks_how_much_more_a_month(&[v_text.clone()])?) || !rt::isa(&v_memory, &[B::dict])) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    let p204_0 = self::_the_money_still_to_find(&[v_memory.clone()])?;
    let p204_1 = self::_the_rate_in_the_chat(&[v_memory.clone()])?;
    v_goal = p204_0;
    v_rate = p204_1;
    v_when = self::_the_date_in_the_chat(&[v_memory.clone()])?;
    if (!rt::truthy(&v_goal) || !rt::truthy(&v_rate) || !rt::truthy(&v_when)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_left = self::_months_left(&[v_when.clone()])?;
    if !rt::truthy(&v_left) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_months = rt::neg(&rt::floor_div(&rt::neg(&v_goal)?, &v_rate)?)?;
    if rt::le(&v_months, &v_left)? {
        v_spare = rt::sub(&v_left, &v_months)?;
        return Ok(rt::rem(rt::k(K + 55), &V::tuple(vec![rt::rem(rt::k(K + 46 /* £%s a month */), &rt::b(B::format, &[v_rate.clone(), rt::k(K + 1 /* , */).clone()], &[])?)?, rt::b(B::format, &[v_goal.clone(), rt::k(K + 1 /* , */).clone()], &[])?, rt::method(&rt::str(&v_when), "capitalize", &[], &[])?, v_spare.clone(), if rt::eq(&v_spare, &V::Int(1)) { rt::k(K + 0 /*  */).clone() } else { rt::k(K + 35 /* s */).clone() }]))?);
    }
    v_need = rt::neg(&rt::floor_div(&rt::neg(&v_goal)?, &v_left)?)?;
    v_need = rt::b(B::int, &[rt::mul(&rt::neg(&rt::floor_div(&rt::neg(&v_need)?, &V::Int(10))?)?, &V::Int(10))?], &[])?;
    v_more = rt::b(B::max, &[rt::sub(&v_need, &v_rate)?, V::Int(0)], &[])?;
    v_left_text = if rt::eq(&v_left, &V::Int(1)) { rt::k(K + 56 /* the month that is left */).clone() } else { rt::rem(rt::k(K + 57 /* the %s left */), &self::_months(&[v_left.clone()])?)? };
    return Ok(rt::rem(rt::k(K + 58), &V::tuple(vec![rt::b(B::format, &[v_more.clone(), rt::k(K + 1 /* , */).clone()], &[])?, rt::b(B::format, &[v_need.clone(), rt::k(K + 1 /* , */).clone()], &[])?, v_left_text.clone(), rt::b(B::format, &[v_rate.clone(), rt::k(K + 1 /* , */).clone()], &[])?, rt::b(B::format, &[v_rate.clone(), rt::k(K + 1 /* , */).clone()], &[])?, rt::b(B::format, &[v_goal.clone(), rt::k(K + 1 /* , */).clone()], &[])?, self::_months(&[v_months.clone()])?]))?);
}
static SIG_the_extra_a_month_asked: rt::Sig = rt::Sig { name: "the_extra_a_month_asked", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The rate asked for in months, said in months, when the chat already gave it in weeks, or "".
///
/// "how much a month?" after "£2,000 by June is about £67 a week" asks for the same figure in
/// another unit, and working it out again from the goal gives the same sentence a second time.
/// Said in months from the figure already on the screen, the line gets an answer of its own.
pub fn the_same_figure_a_month(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_found = V::Undef;
    let mut v_a_week = V::Undef;
    let mut v_a_month = V::Undef;
    if !rt::truthy(&rt::method(&rt::g(n::G_HOW_MUCH), "search", &[rt::str(&{ let o205 = v_text.clone(); if rt::truthy(&o205) { o205 } else { rt::k(K + 0 /*  */).clone() } })], &[])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_turns = V::list({ let mut l206: Vec<V> = Vec::new();
    for x207 in rt::iter(&{ let o208 = rt::get(&v_memory, rt::k(K + 10 /* turns */))?; if rt::truthy(&o208) { o208 } else { V::list(vec![]) } })? {
    let v_t = x207;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l206.push(v_t.clone());
    }
l206 });
    'l210: for x209 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_turns, &V::Int(-4), &V::None, &V::None)?], &[])?)? {
        v_turn = x209;
        v_found = rt::method(&rt::g(n::G_A_WEEK_FIGURE), "search", &[rt::str(&{ let o211 = rt::get(&v_turn, rt::k(K + 13 /* bot */))?; if rt::truthy(&o211) { o211 } else { rt::k(K + 0 /*  */).clone() } })], &[])?;
        if !rt::truthy(&v_found) {
            continue 'l210;
        }
        let r212: Result<(), rt::Exc> = 't212: {
            v_a_week = rt::tr!('t212, rt::b(B::int, &[rt::tr!('t212, rt::method(&rt::tr!('t212, rt::method(&v_found, "group", &[V::Int(1)], &[])), "replace", &[rt::k(K + 1 /* , */).clone(), rt::k(K + 0 /*  */).clone()], &[]))], &[]));
            Ok(())
        };
        if let Err(e212) = r212 {
            if e212.is(&[rt::Kind::ValueError]) {
                return Ok(rt::k(K + 0 /*  */).clone());
            } else
            {
            return Err(e212);
            }
        }
        if rt::lt(&v_a_week, &V::Int(5))? {
            return Ok(rt::k(K + 0 /*  */).clone());
        }
        v_a_month = rt::mul(&rt::b(B::int, &[rt::b(B::round, &[rt::div(&rt::div(&rt::mul(&v_a_week, &V::Int(52))?, &V::Float(12.0))?, &V::Float(10.0))?], &[])?], &[])?, &V::Int(10))?;
        return Ok(rt::rem(rt::k(K + 59), &V::tuple(vec![rt::b(B::format, &[v_a_week.clone(), rt::k(K + 1 /* , */).clone()], &[])?, rt::b(B::format, &[v_a_month.clone(), rt::k(K + 1 /* , */).clone()], &[])?]))?);
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG_the_same_figure_a_month: rt::Sig = rt::Sig { name: "the_same_figure_a_month", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The goal worked out at the rate the line puts in place of the old one, or "".
///
/// "i need to save 3000" / "how long at 200 a month" / "and at 300 a month" is the same question
/// with one figure changed, and the rate on its own names neither the goal nor the money word: it
/// reached the knowledge entry as a line about nothing and came back as the 200 answer again, the
/// closing sentence and all.
pub fn a_rate_restated(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_said = V::Undef;
    let mut v_rate = V::Undef;
    let mut v_aim = V::Undef;
    v_line = rt::str(&{ let o213 = v_text.clone(); if rt::truthy(&o213) { o213 } else { rt::k(K + 0 /*  */).clone() } });
    v_said = rt::method(&rt::g(n::G_A_NEW_RATE), "match", &[v_line.clone()], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_PAST_SAVING), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_OTHER_POT), "search", &[v_line.clone()], &[])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if (rt::truthy(&self::_only_a_date(&[v_line.clone()])?) || rt::truthy(&self::_a_date(&[v_line.clone()])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    let r214: Result<(), rt::Exc> = 't214: {
        v_rate = rt::tr!('t214, rt::b(B::float, &[rt::tr!('t214, rt::method(&rt::tr!('t214, rt::method(&v_said, "group", &[V::Int(1)], &[])), "replace", &[rt::k(K + 1 /* , */).clone(), rt::k(K + 0 /*  */).clone()], &[]))], &[]));
        Ok(())
    };
    if let Err(e214) = r214 {
        if e214.is(&[rt::Kind::ValueError]) {
            return Ok(rt::k(K + 0 /*  */).clone());
        } else
        {
        return Err(e214);
        }
    }
    if rt::truthy(&rt::method(&v_said, "group", &[V::Int(2)], &[])?) {
        let mut y215 = v_rate.clone();
        let z215 = V::Int(1000);
        y215 = rt::mul(&y215, &z215)?;
        v_rate = y215;
    }
    v_rate = rt::b(B::int, &[rt::b(B::round, &[v_rate.clone()], &[])?], &[])?;
    if rt::lt(&v_rate, &V::Int(20))? {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_aim = self::_the_goal_in_the_chat(&[v_memory.clone()])?;
    if (!rt::truthy(&v_aim) || rt::ge(&v_rate, &v_aim)?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::eq(&v_rate, &self::_the_rate_in_the_chat(&[v_memory.clone()])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(self::without_what_was_just_said(&[self::_a_rate_against_the_goal(&[v_aim.clone(), v_rate.clone(), v_memory.clone()])?, v_memory.clone()])?);
}
static SIG_a_rate_restated: rt::Sig = rt::Sig { name: "a_rate_restated", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The goal at a new rate when the figure comes in without its unit, or "".
///
/// "i've got 200 a month to put away" / "how long until i can afford 5000" / "what if i put away
/// 300" is one goal and three rates. The third line names no unit, so on its own it is a sum,
/// and the money entry read it as the goal - a goal of 300, worked out at rates nobody asked
/// about. A rate already in the chat is what makes the bare figure a rate.
pub fn a_rate_put_in_with_a_verb(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_said = V::Undef;
    let mut v_rate = V::Undef;
    let mut v_aim = V::Undef;
    v_line = rt::str(&{ let o216 = v_text.clone(); if rt::truthy(&o216) { o216 } else { rt::k(K + 0 /*  */).clone() } });
    if (!rt::truthy(&rt::strip(&v_line)?) || rt::truthy(&rt::method(&rt::g(n::G_A_RATE), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_NEW_RATE), "match", &[v_line.clone()], &[])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if (rt::truthy(&self::_only_a_date(&[v_line.clone()])?) || rt::truthy(&self::_a_date(&[v_line.clone()])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_said = rt::method(&rt::g(n::G_A_RATE_WITH_A_VERB), "match", &[v_line.clone()], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_PAST_SAVING), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_OTHER_POT), "search", &[v_line.clone()], &[])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if !rt::truthy(&self::_a_rate_is_settled(&[v_memory.clone()])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    let r217: Result<(), rt::Exc> = 't217: {
        v_rate = rt::tr!('t217, rt::b(B::float, &[rt::tr!('t217, rt::method(&rt::tr!('t217, rt::method(&v_said, "group", &[V::Int(1)], &[])), "replace", &[rt::k(K + 1 /* , */).clone(), rt::k(K + 0 /*  */).clone()], &[]))], &[]));
        Ok(())
    };
    if let Err(e217) = r217 {
        if e217.is(&[rt::Kind::ValueError]) {
            return Ok(rt::k(K + 0 /*  */).clone());
        } else
        {
        return Err(e217);
        }
    }
    if rt::truthy(&rt::method(&v_said, "group", &[V::Int(2)], &[])?) {
        let mut y218 = v_rate.clone();
        let z218 = V::Int(1000);
        y218 = rt::mul(&y218, &z218)?;
        v_rate = y218;
    }
    v_rate = rt::b(B::int, &[rt::b(B::round, &[v_rate.clone()], &[])?], &[])?;
    if rt::lt(&v_rate, &V::Int(20))? {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_aim = { let o219 = self::_the_goal_in_the_chat(&[v_memory.clone()])?; if rt::truthy(&o219) { o219 } else { self::_the_goal_in_the_answer(&[v_memory.clone()])? } };
    if (!rt::truthy(&v_aim) || rt::ge(&v_rate, &v_aim)?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::eq(&v_rate, &self::_the_rate_in_the_chat(&[v_memory.clone()])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(self::without_what_was_just_said(&[self::_a_rate_against_the_goal(&[v_aim.clone(), v_rate.clone(), v_memory.clone()])?, v_memory.clone()])?);
}
static SIG_a_rate_put_in_with_a_verb: rt::Sig = rt::Sig { name: "a_rate_put_in_with_a_verb", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The money question about the goal in the line at the rate already in the chat, or "".
///
/// Written as the question the money entry answers in full ("how long will it take to save 5000
/// at 200 a month"), because the sum is the entry's - this reads only that the rate is the
/// chat's own and the line did not name another one.
pub fn a_length_at_the_rate_in_the_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_said = V::Undef;
    let mut v_rate = V::Undef;
    v_line = rt::str(&{ let o220 = v_text.clone(); if rt::truthy(&o220) { o220 } else { rt::k(K + 0 /*  */).clone() } });
    if (!rt::truthy(&rt::strip(&v_line)?) || !rt::truthy(&rt::method(&rt::g(n::G_ASKS_A_LENGTH), "search", &[v_line.clone()], &[])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_RATE), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_NEW_RATE), "match", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_RATE_WITH_A_VERB), "match", &[v_line.clone()], &[])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::truthy(&self::_the_date_in_the_chat(&[v_memory.clone()])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_said = self::_a_sum(&[v_line.clone()])?;
    if !rt::truthy(&v_said) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_rate = self::_the_rate_in_the_chat(&[v_memory.clone()])?;
    if (!rt::truthy(&v_rate) || rt::ge(&v_rate, &v_said)?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(rt::rem(rt::k(K + 60 /* How long will it take to save %s at %s a month? */), &V::tuple(vec![rt::b(B::format, &[v_said.clone(), rt::k(K + 1 /* , */).clone()], &[])?, rt::b(B::format, &[v_rate.clone(), rt::k(K + 1 /* , */).clone()], &[])?]))?);
}
static SIG_a_length_at_the_rate_in_the_chat: rt::Sig = rt::Sig { name: "a_length_at_the_rate_in_the_chat", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The rate asked for when the goal is in the chat but no date is, or "".
///
/// "how much a month?" with no month named is a question no entry can work out: the rate is the
/// sum over however many months they have in mind. Asking for that is the one honest answer, and
/// it is better than the figure for the goal alone, which the chat has already had.
pub fn a_rate_with_no_date(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_aim = V::Undef;
    v_line = rt::str(&{ let o221 = v_text.clone(); if rt::truthy(&o221) { o221 } else { rt::k(K + 0 /*  */).clone() } });
    if (!rt::truthy(&rt::method(&rt::g(n::G_HOW_MUCH), "search", &[v_line.clone()], &[])?) || rt::truthy(&self::_a_sum(&[v_line.clone()])?) || rt::truthy(&self::_only_a_date(&[v_line.clone()])?) || rt::truthy(&self::_a_date(&[v_line.clone()])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_aim = self::_the_goal_in_the_chat(&[v_memory.clone()])?;
    if (!rt::truthy(&v_aim) || rt::truthy(&self::_the_date_in_the_chat(&[v_memory.clone()])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(rt::rem(rt::k(K + 61), &rt::b(B::format, &[v_aim.clone(), rt::k(K + 1 /* , */).clone()], &[])?)?);
}
static SIG_a_rate_with_no_date: rt::Sig = rt::Sig { name: "a_rate_with_no_date", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the line asks for the rate and names neither the goal nor the date.
///
/// The money reading of a line has to go before the general one for this shape: "how much a
/// month?" is about the goal said two turns ago, and read on its own it is about nothing.
pub fn asks_the_rate(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    v_line = rt::str(&{ let o222 = v_text.clone(); if rt::truthy(&o222) { o222 } else { rt::k(K + 0 /*  */).clone() } });
    if (!rt::truthy(&rt::method(&rt::g(n::G_HOW_MUCH), "search", &[v_line.clone()], &[])?) || rt::truthy(&self::_a_sum(&[v_line.clone()])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&self::_only_a_date(&[v_line.clone()])?) || rt::truthy(&self::_a_date(&[v_line.clone()])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&self::_the_goal_in_the_chat(&[v_memory.clone()])?)));
}
static SIG_asks_the_rate: rt::Sig = rt::Sig { name: "asks_the_rate", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The date as the knowledge base can count it: a named day becomes the month it falls in.
///
/// "The end of" is carried through, because it is the whole of the difference between a goal
/// said "by december" and one said "by the end of december", and dropping it asked the money
/// entry for a fortnight's saving when there were seven weeks: "i need to save 3000 by the end
/// of the year" was answered "£3,000 by december is 20 days away" from the first of the month.
/// A season's end is the last day of its last month, which is a date, so "the end of autumn" is
/// the end of November rather than the September an autumn starts in.
pub fn _in_the_money_readers_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_when = a[0].clone();
    let mut v_word = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_season = V::Undef;
    let mut v_month = V::Undef;
    let mut v_name = V::Undef;
    v_word = rt::strip(&rt::lower(&rt::str(&{ let o223 = v_when.clone(); if rt::truthy(&o223) { o223 } else { rt::k(K + 0 /*  */).clone() } }))?)?;
    if (!rt::truthy(&v_word) || rt::contains(&rt::g(n::G_MONTHS), &v_word)? || rt::contains(&rt::g(n::G__KNOWN_TO_THE_MONEY_ENTRY), &v_word)?) {
        return Ok(v_word.clone());
    }
    if rt::truthy(&rt::method(&v_word, "startswith", &[rt::k(K + 3 /* the end of  */).clone()], &[])?) {
        v_rest = rt::strip(&rt::slice(&v_word, &V::int(rt::len(rt::k(K + 3 /* the end of  */))?), &V::None, &V::None)?)?;
        if rt::contains(rt::k(K + 62), &v_rest)? {
            return Ok(v_word.clone());
        }
        v_season = if rt::truthy(&rt::method(&v_rest, "startswith", &[rt::k(K + 63 /* the  */).clone()], &[])?) { rt::slice(&v_rest, &V::Int(4), &V::None, &V::None)? } else { v_rest.clone() };
        v_month = { let o224 = rt::get(&rt::g(n::G__THE_END_OF_A_SEASON), &v_season)?; if rt::truthy(&o224) { o224 } else { self::_in_the_money_readers_words(&[v_rest.clone()])? } };
        return Ok(if rt::truthy(&v_month) { rt::add(rt::k(K + 3 /* the end of  */), &v_month)? } else { v_word.clone() });
    }
    'l226: for x225 in rt::iter(&rt::g(n::G_NAMED_WHEN))? {
        let w227 = x225;
        let u227 = rt::unpack(&w227, 2)?;
        v_name = u227[0].clone();
        v_month = u227[1].clone();
        if rt::contains(&v_word, &v_name)? {
            return Ok(v_month.clone());
        }
    }
    return Ok(v_word.clone());
}
static SIG__in_the_money_readers_words: rt::Sig = rt::Sig { name: "_in_the_money_readers_words", params: &["when"], positional: 1, vararg: false, kwarg: false };

/// The money question this line really is, or "" when it is not one.
///
/// A goal with a sum is the question, and a date on its own is the same question about the sum
/// said a line or two ago - which is the follow-up people actually make: "i want to save 2000
/// pounds" / "by june".
pub fn rate_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_aim = V::Undef;
    let mut v_when = V::Undef;
    let mut v_held = V::Undef;
    v_line = rt::str(&{ let o228 = v_text.clone(); if rt::truthy(&o228) { o228 } else { rt::k(K + 0 /*  */).clone() } });
    if !rt::truthy(&rt::strip(&v_line)?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_HOW_MUCH), "search", &[v_line.clone()], &[])?) && !rt::truthy(&self::_a_sum(&[v_line.clone()])?)) {
        let p229_0 = self::_the_goal_in_the_chat(&[v_memory.clone()])?;
        let p229_1 = self::_the_date_in_the_chat(&[v_memory.clone()])?;
        v_aim = p229_0;
        v_when = p229_1;
        if !rt::truthy(&v_aim) {
            return Ok(rt::k(K + 0 /*  */).clone());
        }
        if rt::truthy(&v_when) {
            return Ok(rt::rem(rt::k(K + 16 /* How much do i need to put by a week to have %s pounds by %s? */), &V::tuple(vec![rt::b(B::format, &[v_aim.clone(), rt::k(K + 1 /* , */).clone()], &[])?, self::_in_the_money_readers_words(&[v_when.clone()])?]))?);
        }
        return Ok(rt::rem(rt::k(K + 17 /* How much do i need to put by a week to have %s pounds? */), &rt::b(B::format, &[v_aim.clone(), rt::k(K + 1 /* , */).clone()], &[])?)?);
    }
    if rt::truthy(&self::_names_a_goal(&[v_line.clone()])?) {
        let p230_0 = self::_names_a_goal(&[v_line.clone()])?;
        let p230_1 = self::_a_date(&[v_line.clone()])?;
        v_aim = p230_0;
        v_when = p230_1;
    } else {
        v_when = self::_only_a_date(&[v_line.clone()])?;
        if (!rt::truthy(&v_when) || rt::truthy(&self::_a_rate_is_settled(&[v_memory.clone()])?)) {
            return Ok(rt::k(K + 0 /*  */).clone());
        }
        v_aim = self::_the_goal_in_the_chat(&[v_memory.clone()])?;
    }
    if !rt::truthy(&v_aim) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_held = { let o231 = rt::index(&self::the_pot_and_the_rest(&[v_line.clone()])?, &V::Int(0))?; if rt::truthy(&o231) { o231 } else { self::_the_money_already_held(&[v_memory.clone()])? } };
    if (rt::truthy(&v_held) && { let c232_0 = V::Int(0); let c232_1 = v_held.clone(); rt::lt(&c232_0, &c232_1)? && { let c232_2 = v_aim.clone(); rt::lt(&c232_1, &c232_2)? } }) {
        v_aim = rt::sub(&v_aim, &v_held)?;
    }
    if rt::truthy(&v_when) {
        return Ok(rt::rem(rt::k(K + 16 /* How much do i need to put by a week to have %s pounds by %s? */), &V::tuple(vec![rt::b(B::format, &[v_aim.clone(), rt::k(K + 1 /* , */).clone()], &[])?, self::_in_the_money_readers_words(&[v_when.clone()])?]))?);
    }
    return Ok(rt::rem(rt::k(K + 17 /* How much do i need to put by a week to have %s pounds? */), &rt::b(B::format, &[v_aim.clone(), rt::k(K + 1 /* , */).clone()], &[])?)?);
}
static SIG_rate_question: rt::Sig = rt::Sig { name: "rate_question", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The sum a month the person says they will put by, and whether they named the period.
///
/// "im putting by 500 a month" names it; "and if i put away 300" right after the goal does not,
/// and in a chat about a saving goal the period is a month - nobody puts by 300 a year. Read as a
/// goal the line names a different pot ("For £300: £100 a month is 3 months") and works out a
/// number about the wrong figure, which is worse than saying nothing.
pub fn _a_rate_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_verb = V::Undef;
    let mut v_match = V::Undef;
    v_found = rt::method(&rt::g(n::G_A_RATE), "search", &[{ let o233 = v_line.clone(); if rt::truthy(&o233) { o233 } else { rt::k(K + 0 /*  */).clone() } }], &[])?;
    if rt::truthy(&v_found) {
        let r234: Result<(), rt::Exc> = 't234: {
            return Ok(V::tuple(vec![rt::tr!('t234, rt::b(B::int, &[rt::tr!('t234, rt::method(&rt::tr!('t234, rt::method(&v_found, "group", &[V::Int(1)], &[])), "replace", &[rt::k(K + 1 /* , */).clone(), rt::k(K + 0 /*  */).clone()], &[]))], &[])), V::Bool(true)]));
            Ok(())
        };
        if let Err(e234) = r234 {
            if e234.is(&[rt::Kind::ValueError]) {
                return Ok(rt::k(K + 64).clone());
            } else
            {
            return Err(e234);
            }
        }
        unreachable!();
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_INTENT), "search", &[{ let o235 = v_line.clone(); if rt::truthy(&o235) { o235 } else { rt::k(K + 0 /*  */).clone() } }], &[])?) || rt::truthy(&rt::b(B::re_search, &[rt::k(K + 65 /* £|\\bpounds?\\b|\\bquid\\b */).clone(), { let o236 = v_line.clone(); if rt::truthy(&o236) { o236 } else { rt::k(K + 0 /*  */).clone() } }, V::Int(2)], &[])?)) {
        return Ok(rt::k(K + 64).clone());
    }
    v_rest = rt::method(&rt::method(&rt::g(n::G_FILLER_LEAD), "sub", &[rt::k(K + 0 /*  */).clone(), rt::str(&{ let o237 = v_line.clone(); if rt::truthy(&o237) { o237 } else { rt::k(K + 0 /*  */).clone() } })], &[])?, "strip", &[rt::k(K + 66 /*  ,. */).clone()], &[])?;
    v_verb = { let o238 = rt::method(&rt::g(n::G_RATE_GIVEN), "match", &[v_rest.clone()], &[])?; if rt::truthy(&o238) { o238 } else { rt::method(&rt::g(n::G_RATE_VERB), "match", &[v_rest.clone()], &[])? } };
    if !rt::truthy(&v_verb) {
        return Ok(rt::k(K + 64).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_SAVE_VERB), "match", &[v_rest.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_CONDITIONAL), "search", &[{ let o239 = v_line.clone(); if rt::truthy(&o239) { o239 } else { rt::k(K + 0 /*  */).clone() } }], &[])?)) {
        return Ok(rt::k(K + 64).clone());
    }
    v_rest = rt::method(&rt::slice(&v_rest, &rt::method(&v_verb, "end", &[], &[])?, &V::None, &V::None)?, "strip", &[rt::k(K + 66 /*  ,. */).clone()], &[])?;
    v_match = rt::method(&rt::g(n::G_BARE_RATE), "fullmatch", &[v_rest.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(rt::k(K + 64).clone());
    }
    let r240: Result<(), rt::Exc> = 't240: {
        return Ok(V::tuple(vec![rt::tr!('t240, rt::b(B::int, &[rt::tr!('t240, rt::method(&rt::tr!('t240, rt::method(&v_match, "group", &[V::Int(1)], &[])), "replace", &[rt::k(K + 1 /* , */).clone(), rt::k(K + 0 /*  */).clone()], &[]))], &[])), V::Bool(false)]));
        Ok(())
    };
    if let Err(e240) = r240 {
        if e240.is(&[rt::Kind::ValueError]) {
            return Ok(rt::k(K + 64).clone());
        } else
        {
        return Err(e240);
        }
    }
    unreachable!();
}
static SIG__a_rate_said: rt::Sig = rt::Sig { name: "_a_rate_said", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The arithmetic for a rate the person states, when the goal is already in the chat, or "".
///
/// "i want to save 2000 pounds" / "im putting by 500 a month" is one question: at that rate the
/// goal takes four months. The line names no date, so it is not asked - but the answer is
/// arithmetic the person cannot do in their head, and it is the one thing they wanted.
pub fn a_rate_for_the_goal(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_rate = V::Undef;
    let mut v__period = V::Undef;
    let mut v_found = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_goal = V::Undef;
    let mut v_when = V::Undef;
    let mut v_against = V::Undef;
    let mut v_months = V::Undef;
    let mut v_closing = V::Undef;
    let mut v_said = V::Undef;
    v_line = rt::str(&{ let o241 = v_text.clone(); if rt::truthy(&o241) { o241 } else { rt::k(K + 0 /*  */).clone() } });
    if (!rt::isa(&v_memory, &[B::dict]) || !rt::truthy(&rt::strip(&v_line)?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if (!rt::truthy(&rt::method(&rt::g(n::G_RATE_GIVEN), "search", &[v_line.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_RATE_VERB), "search", &[v_line.clone()], &[])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if (rt::truthy(&self::_only_a_sum(&[v_line.clone()])?) || rt::truthy(&self::_only_a_date(&[v_line.clone()])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 67 /* \\bfor\\s+(?:\\d|a|an|two|three|four|five|six) */).clone(), v_line.clone(), V::Int(2)], &[])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    let w242 = self::_a_rate_said(&[v_line.clone()])?;
    let u242 = rt::unpack(&w242, 2)?;
    v_rate = u242[0].clone();
    v__period = u242[1].clone();
    if !rt::truthy(&v_rate) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_found = rt::method(&rt::g(n::G_A_RATE), "search", &[v_line.clone()], &[])?;
    if rt::truthy(&v_found) {
        v_tail = rt::slice(&v_line, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?;
        if (rt::truthy(&rt::method(&rt::g(n::G_NOT_A_POT), "match", &[v_tail.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_OTHER_POT), "match", &[v_tail.clone()], &[])?)) {
            return Ok(rt::k(K + 0 /*  */).clone());
        }
    }
    v_goal = self::_the_money_still_to_find(&[v_memory.clone()])?;
    if rt::le(&v_goal, &v_rate)? {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_when = self::_the_date_in_the_chat(&[v_memory.clone()])?;
    if rt::truthy(&v_when) {
        v_against = self::_a_date_on_a_rate(&[v_goal.clone(), v_rate.clone(), v_when.clone()])?;
        if rt::truthy(&v_against) {
            return Ok(v_against.clone());
        }
    }
    v_months = rt::neg(&rt::floor_div(&rt::neg(&v_goal)?, &v_rate)?)?;
    v_closing = self::_a_closer(&[v_memory.clone()])?;
    v_said = rt::rem(rt::k(K + 68 /* £%s at £%s a month is %s. */), &V::tuple(vec![rt::b(B::format, &[v_goal.clone(), rt::k(K + 1 /* , */).clone()], &[])?, rt::b(B::format, &[v_rate.clone(), rt::k(K + 1 /* , */).clone()], &[])?, self::_months(&[v_months.clone()])?]))?;
    return Ok(rt::add(&v_said, &if rt::truthy(&v_closing) { rt::add(rt::k(K + 4 /*   */), &v_closing)? } else { rt::k(K + 0 /*  */).clone() })?);
}
static SIG_a_rate_for_the_goal: rt::Sig = rt::Sig { name: "a_rate_for_the_goal", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The sum the line adds to the rate, or 0 when it names none.
pub fn _the_added_sum(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_value = V::Undef;
    v_found = rt::b(B::re_search, &[rt::k(K + 69 /* (?:£\\s*)?(\\d[\\d,]*(?:\\.\\d+)?)\\s*(k|grand|thousand)? */).clone(), { let o243 = v_line.clone(); if rt::truthy(&o243) { o243 } else { rt::k(K + 0 /*  */).clone() } }], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::Int(0));
    }
    let r244: Result<(), rt::Exc> = 't244: {
        v_value = rt::tr!('t244, rt::b(B::float, &[rt::tr!('t244, rt::method(&rt::tr!('t244, rt::method(&v_found, "group", &[V::Int(1)], &[])), "replace", &[rt::k(K + 1 /* , */).clone(), rt::k(K + 0 /*  */).clone()], &[]))], &[]));
        Ok(())
    };
    if let Err(e244) = r244 {
        if e244.is(&[rt::Kind::ValueError]) {
            return Ok(V::Int(0));
        } else
        {
        return Err(e244);
        }
    }
    if rt::contains(rt::k(K + 2), &rt::lower(&{ let o245 = rt::method(&v_found, "group", &[V::Int(2)], &[])?; if rt::truthy(&o245) { o245 } else { rt::k(K + 0 /*  */).clone() } })?)? {
        let mut y246 = v_value.clone();
        let z246 = V::Int(1000);
        y246 = rt::mul(&y246, &z246)?;
        v_value = y246;
    }
    v_value = rt::b(B::int, &[v_value.clone()], &[])?;
    if (rt::lt(&v_value, &V::Int(5))? || rt::gt(&v_value, &V::Int(5000))?) {
        return Ok(V::Int(0));
    }
    return Ok(v_value.clone());
}
static SIG__the_added_sum: rt::Sig = rt::Sig { name: "_the_added_sum", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The goal worked out again at the rate the line raises it to, or "".
///
/// "i can put by 400 a month" / "and if i cut the gym thats another 40" is the same question at
/// £440, and it is the arithmetic the person wants: the months, not the £40 on its own.
pub fn a_rate_raised(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_goal = V::Undef;
    let mut v_rate = V::Undef;
    let mut v_restated = V::Undef;
    let mut v_named = V::Undef;
    let mut v_added = V::Undef;
    let mut v_raised = V::Undef;
    v_line = rt::str(&{ let o247 = v_text.clone(); if rt::truthy(&o247) { o247 } else { rt::k(K + 0 /*  */).clone() } });
    if (!rt::isa(&v_memory, &[B::dict]) || !rt::truthy(&rt::strip(&v_line)?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_goal = { let o248 = self::_the_money_still_to_find(&[v_memory.clone()])?; if rt::truthy(&o248) { o248 } else { self::_the_goal_in_the_answer(&[v_memory.clone()])? } };
    v_rate = self::_the_rate_in_the_chat(&[v_memory.clone()])?;
    if (!rt::truthy(&v_goal) || !rt::truthy(&v_rate) || rt::le(&v_goal, &v_rate)?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_restated = rt::method(&rt::g(n::G_A_RESTATED_RATE), "match", &[v_line.clone()], &[])?;
    if rt::truthy(&v_restated) {
        let r249: Result<(), rt::Exc> = 't249: {
            v_named = rt::tr!('t249, rt::b(B::int, &[rt::tr!('t249, rt::method(&rt::tr!('t249, rt::method(&v_restated, "group", &[V::Int(1)], &[])), "replace", &[rt::k(K + 1 /* , */).clone(), rt::k(K + 0 /*  */).clone()], &[]))], &[]));
            Ok(())
        };
        if let Err(e249) = r249 {
            if e249.is(&[rt::Kind::ValueError]) {
                return Ok(rt::k(K + 0 /*  */).clone());
            } else
            {
            return Err(e249);
            }
        }
        if (rt::le(&v_named, &v_rate)? || rt::ge(&v_named, &v_goal)?) {
            return Ok(rt::k(K + 0 /*  */).clone());
        }
        if rt::truthy(&self::_said_a_rate_at(&[v_named.clone(), v_memory.clone()])?) {
            return Ok(rt::rem(rt::k(K + 70), &V::tuple(vec![rt::b(B::format, &[v_named.clone(), rt::k(K + 1 /* , */).clone()], &[])?, rt::b(B::format, &[v_goal.clone(), rt::k(K + 1 /* , */).clone()], &[])?]))?);
        }
        return Ok(self::_a_rate_against_the_goal(&[v_goal.clone(), v_named.clone(), v_memory.clone()])?);
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_ADDED), "search", &[v_line.clone()], &[])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::truthy(&self::_names_a_goal(&[v_line.clone()])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_added = self::_the_added_sum(&[v_line.clone()])?;
    if !rt::truthy(&v_added) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_raised = rt::add(&v_rate, &v_added)?;
    if rt::ge(&v_raised, &v_goal)? {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(self::_a_rate_against_the_goal(&[v_goal.clone(), v_raised.clone(), v_memory.clone()])?);
}
static SIG_a_rate_raised: rt::Sig = rt::Sig { name: "a_rate_raised", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the bot's last answer already worked the goal out at this rate.
pub fn _said_a_rate_at(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_rate = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    v_turns = V::list({ let mut l250: Vec<V> = Vec::new();
    for x251 in rt::iter(&{ let o252 = rt::get(&v_memory, rt::k(K + 10 /* turns */))?; if rt::truthy(&o252) { o252 } else { V::list(vec![]) } })? {
    let v_t = x251;
    if !(rt::isa(&v_t, &[B::dict]) && rt::truthy(&rt::get(&v_t, rt::k(K + 13 /* bot */))?)) { continue; }
    l250.push(v_t.clone());
    }
l250 });
    if !rt::truthy(&v_turns) {
        return Ok(V::Bool(false));
    }
    v_last = rt::str(&{ let o253 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 13 /* bot */))?; if rt::truthy(&o253) { o253 } else { rt::k(K + 0 /*  */).clone() } });
    return Ok(V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::rem(rt::k(K + 71 /* £\\s*%s\\s*a\\s+month */), &rt::method(&rt::b(B::format, &[v_rate.clone(), rt::k(K + 1 /* , */).clone()], &[])?, "replace", &[rt::k(K + 1 /* , */).clone(), rt::k(K + 72 /* ,? */).clone()], &[])?)?, v_last.clone()], &[])?)));
}
static SIG__said_a_rate_at: rt::Sig = rt::Sig { name: "_said_a_rate_at", params: &["rate", "memory"], positional: 2, vararg: false, kwarg: false };

/// The months the goal takes at this rate, and a closing line the reply above did not use.
pub fn _a_rate_against_the_goal(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_goal = a[0].clone();
    let mut v_rate = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_months = V::Undef;
    let mut v_said = V::Undef;
    let mut v_closing = V::Undef;
    v_months = rt::neg(&rt::floor_div(&rt::neg(&v_goal)?, &v_rate)?)?;
    v_said = rt::rem(rt::k(K + 68 /* £%s at £%s a month is %s. */), &V::tuple(vec![rt::b(B::format, &[v_goal.clone(), rt::k(K + 1 /* , */).clone()], &[])?, rt::b(B::format, &[v_rate.clone(), rt::k(K + 1 /* , */).clone()], &[])?, self::_months(&[v_months.clone()])?]))?;
    v_closing = self::_a_closer(&[v_memory.clone()])?;
    return Ok(rt::add(&v_said, &if rt::truthy(&v_closing) { rt::add(rt::k(K + 4 /*   */), &v_closing)? } else { rt::k(K + 0 /*  */).clone() })?);
}
static SIG__a_rate_against_the_goal: rt::Sig = rt::Sig { name: "_a_rate_against_the_goal", params: &["goal", "rate", "memory"], positional: 3, vararg: false, kwarg: false };

/// A closing line the reply just above did not already use, or "".
pub fn _a_closer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_said = V::Undef;
    let mut v_closing = V::Undef;
    let mut v_words = V::Undef;
    let mut v_here = V::Undef;
    v_turns = V::list({ let mut l254: Vec<V> = Vec::new();
    for x255 in rt::iter(&{ let o256 = rt::get(&v_memory, rt::k(K + 10 /* turns */))?; if rt::truthy(&o256) { o256 } else { V::list(vec![]) } })? {
    let v_t = x255;
    if !(rt::isa(&v_t, &[B::dict]) && rt::truthy(&rt::get(&v_t, rt::k(K + 13 /* bot */))?)) { continue; }
    l254.push(v_t.clone());
    }
l254 });
    v_last = if rt::truthy(&v_turns) { rt::lower(&rt::str(&{ let o257 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 13 /* bot */))?; if rt::truthy(&o257) { o257 } else { rt::k(K + 0 /*  */).clone() } }))? } else { rt::k(K + 0 /*  */).clone() };
    v_said = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 73 /* [a-z']+ */).clone(), v_last.clone()], &[])?], &[])?;
    'l259: for x258 in rt::iter(&rt::g(n::G_SAVING_CLOSERS))? {
        v_closing = x258;
        v_words = V::list({ let mut l260: Vec<V> = Vec::new();
        for x261 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 73 /* [a-z']+ */).clone(), rt::lower(&v_closing)?], &[])?)? {
        let v_word = x261;
        if !rt::gt(&V::int(rt::len(&v_word)?), &V::Int(3))? { continue; }
        l260.push(v_word.clone());
        }
l260 });
        v_here = rt::b(B::sum, &[rt::generator({ let mut l262: Vec<V> = Vec::new();
        for x263 in rt::iter(&v_words)? {
        let v_word = x263;
        if !rt::contains(&v_said, &v_word)? { continue; }
        l262.push(V::Int(1));
        }
l262 })], &[])?;
        if (rt::truthy(&v_words) && rt::ge(&rt::mul(&v_here, &V::Int(2))?, &V::int(rt::len(&v_words)?))?) {
            continue 'l259;
        }
        return Ok(v_closing.clone());
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__a_closer: rt::Sig = rt::Sig { name: "_a_closer", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when most of the words of this sentence are in the reply above.
pub fn _a_said_sentence(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_here = V::Undef;
    v_words = V::list({ let mut l264: Vec<V> = Vec::new();
    for x265 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 73 /* [a-z']+ */).clone(), rt::lower(&v_sentence)?], &[])?)? {
    let v_word = x265;
    if !rt::gt(&V::int(rt::len(&v_word)?), &V::Int(3))? { continue; }
    l264.push(v_word.clone());
    }
l264 });
    if rt::lt(&V::int(rt::len(&v_words)?), &V::Int(4))? {
        return Ok(V::Bool(false));
    }
    v_here = rt::b(B::sum, &[rt::generator({ let mut l266: Vec<V> = Vec::new();
    for x267 in rt::iter(&v_words)? {
    let v_word = x267;
    if !rt::contains(&v_said, &v_word)? { continue; }
    l266.push(V::Int(1));
    }
l266 })], &[])?;
    return Ok(V::Bool(rt::ge(&rt::mul(&v_here, &V::Int(4))?, &rt::mul(&V::int(rt::len(&v_words)?), &V::Int(3))?)?));
}
static SIG__a_said_sentence: rt::Sig = rt::Sig { name: "_a_said_sentence", params: &["sentence", "said"], positional: 2, vararg: false, kwarg: false };

/// True when the first sentence of `reply` is one the answer above already said.
///
/// "we want to save 3000 pounds" / "by december" / "how much should i put by a month" asks the
/// same question a second time, and the entry answers it with the same sentence - it is one pay
/// packet either way. `without_what_was_just_said` can only take the tail off, because its first
/// sentence is normally the part that is new, so the repeat itself has to be recognised here and
/// answered in the unit the person asked for.
pub fn said_already(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_first = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_said = V::Undef;
    v_first = rt::index(&rt::b(B::re_split, &[rt::k(K + 74 /* (?<=[.!?])\\s+ */).clone(), rt::strip(&rt::str(&{ let o268 = v_reply.clone(); if rt::truthy(&o268) { o268 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?, &V::Int(0))?;
    if !rt::truthy(&v_first) {
        return Ok(V::Bool(false));
    }
    v_turns = V::list({ let mut l269: Vec<V> = Vec::new();
    for x270 in rt::iter(&{ let o271 = rt::get(&v_memory, rt::k(K + 10 /* turns */))?; if rt::truthy(&o271) { o271 } else { V::list(vec![]) } })? {
    let v_t = x270;
    if !(rt::isa(&v_t, &[B::dict]) && rt::truthy(&rt::get(&v_t, rt::k(K + 13 /* bot */))?)) { continue; }
    l269.push(v_t.clone());
    }
l269 });
    if !rt::truthy(&v_turns) {
        return Ok(V::Bool(false));
    }
    v_said = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 73 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o272 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 13 /* bot */))?; if rt::truthy(&o272) { o272 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?], &[])?;
    return Ok({ let o273 = V::Bool(rt::truthy(&v_said)); if !rt::truthy(&o273) { o273 } else { self::_a_said_sentence(&[v_first.clone(), v_said.clone()])? } });
}
static SIG_said_already: rt::Sig = rt::Sig { name: "said_already", params: &["reply", "memory"], positional: 2, vararg: false, kwarg: false };

/// The weeks from this one to the month the person named, rounded up: a week left is a week.
pub fn _weeks_left(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_when = a[0].clone();
    let mut v_month = V::Undef;
    let mut v_today = V::Undef;
    let mut v_number = V::Undef;
    let mut v_year = V::Undef;
    let mut v_days = V::Undef;
    v_month = self::_month_of(&[v_when.clone()])?;
    if !rt::truthy(&v_month) {
        return Ok(V::Int(0));
    }
    v_today = rt::b(B::datetime_today, &[], &[])?;
    v_number = rt::add(&rt::method(&rt::g(n::G_MONTHS), "index", &[v_month.clone()], &[])?, &V::Int(1))?;
    v_year = rt::add(&rt::getattr(&v_today, "year")?, &if rt::le(&v_number, &rt::getattr(&v_today, "month")?)? { V::Int(1) } else { V::Int(0) })?;
    v_days = rt::getattr(&rt::sub(&rt::b(B::datetime_date, &[v_year.clone(), v_number.clone(), V::Int(1)], &[])?, &v_today)?, "days")?;
    return Ok(rt::b(B::max, &[rt::neg(&rt::floor_div(&rt::neg(&v_days)?, &V::Int(7))?)?, V::Int(0)], &[])?);
}
static SIG__weeks_left: rt::Sig = rt::Sig { name: "_weeks_left", params: &["when"], positional: 1, vararg: false, kwarg: false };

/// The goal divided by the weeks left, said as one figure, or "".
///
/// The last resort for "how much a month" when the answer above already said the goal in months:
/// the same requirement said in the unit that comes out of a pay packet is a figure they did not
/// have yet, where the sentence they just read again is nothing at all.
pub fn a_figure_each_week(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_aim = V::Undef;
    let mut v_when = V::Undef;
    let mut v_weeks = V::Undef;
    let mut v_a_week = V::Undef;
    let mut v_said = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_found = V::Undef;
    let mut v_closing = V::Undef;
    let p274_0 = self::_the_money_still_to_find(&[v_memory.clone()])?;
    let p274_1 = self::_the_date_in_the_chat(&[v_memory.clone()])?;
    v_aim = p274_0;
    v_when = p274_1;
    v_weeks = self::_weeks_left(&[v_when.clone()])?;
    if (!rt::truthy(&v_aim) || rt::lt(&v_weeks, &V::Int(2))?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_a_week = rt::neg(&rt::floor_div(&rt::neg(&v_aim)?, &v_weeks)?)?;
    v_said = V::None;
    v_turns = V::list({ let mut l275: Vec<V> = Vec::new();
    for x276 in rt::iter(&{ let o277 = rt::get(&v_memory, rt::k(K + 10 /* turns */))?; if rt::truthy(&o277) { o277 } else { V::list(vec![]) } })? {
    let v_t = x276;
    if !(rt::isa(&v_t, &[B::dict]) && rt::truthy(&rt::get(&v_t, rt::k(K + 13 /* bot */))?)) { continue; }
    l275.push(v_t.clone());
    }
l275 });
    v_found = if rt::truthy(&v_turns) { rt::method(&rt::g(n::G_A_MONTH_FIGURE), "search", &[rt::str(&{ let o278 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 13 /* bot */))?; if rt::truthy(&o278) { o278 } else { rt::k(K + 0 /*  */).clone() } })], &[])? } else { V::None };
    if rt::truthy(&v_found) {
        v_said = rt::rem(rt::k(K + 75 /* £%s a month is */), &rt::method(&v_found, "group", &[V::Int(1)], &[])?)?;
    }
    if !rt::truthy(&v_said) {
        v_said = rt::rem(rt::k(K + 76 /* £%s by %s is */), &V::tuple(vec![rt::b(B::format, &[v_aim.clone(), rt::k(K + 1 /* , */).clone()], &[])?, rt::method(&rt::str(&v_when), "capitalize", &[], &[])?]))?;
    }
    let z279 = rt::rem(rt::k(K + 77 /*  about £%s a week over the %s weeks left */), &V::tuple(vec![rt::b(B::format, &[v_a_week.clone(), rt::k(K + 1 /* , */).clone()], &[])?, rt::b(B::format, &[v_weeks.clone(), rt::k(K + 1 /* , */).clone()], &[])?]))?;
    rt::iadd(&mut v_said, &z279)?;
    v_closing = self::_a_closer(&[v_memory.clone()])?;
    if rt::truthy(&v_closing) {
        return Ok(rt::add(&rt::add(&rt::add(&v_said, rt::k(K + 78 /*  —  */))?, &rt::lower(&rt::index(&v_closing, &V::Int(0))?)?)?, &rt::slice(&v_closing, &V::Int(1), &V::None, &V::None)?)?);
    }
    return Ok(rt::add(&v_said, rt::k(K + 37 /* . */))?);
}
static SIG_a_figure_each_week: rt::Sig = rt::Sig { name: "a_figure_each_week", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The question that gets the figure each week, or "" when there is nothing to divide.
pub fn the_figure_a_week(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    if (!rt::truthy(&self::_the_goal_in_the_chat(&[v_memory.clone()])?) || !rt::truthy(&self::_the_date_in_the_chat(&[v_memory.clone()])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(rt::g(n::G_A_WEEK_ASK));
}
static SIG_the_figure_a_week: rt::Sig = rt::Sig { name: "the_figure_a_week", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// `reply` with any sentence of it the reply above already said taken off.
///
/// Only whole sentences go, and never the first: the answer itself is new - the rate is another
/// rate - so what is left is the figure with the same closing on it, and the closing is dropped.
/// A reply that is one sentence, or that says something wholly new, comes back untouched.
pub fn without_what_was_just_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_said = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_kept = V::Undef;
    v_reply = rt::str(&{ let o280 = v_reply.clone(); if rt::truthy(&o280) { o280 } else { rt::k(K + 0 /*  */).clone() } });
    if (!rt::truthy(&v_reply) || !rt::isa(&v_memory, &[B::dict])) {
        return Ok(v_reply.clone());
    }
    if rt::contains(&v_reply, rt::k(K + 79 /* \n */))? {
        return Ok(v_reply.clone());
    }
    v_turns = V::list({ let mut l281: Vec<V> = Vec::new();
    for x282 in rt::iter(&{ let o283 = rt::get(&v_memory, rt::k(K + 10 /* turns */))?; if rt::truthy(&o283) { o283 } else { V::list(vec![]) } })? {
    let v_t = x282;
    if !(rt::isa(&v_t, &[B::dict]) && rt::truthy(&rt::get(&v_t, rt::k(K + 13 /* bot */))?)) { continue; }
    l281.push(v_t.clone());
    }
l281 });
    if !rt::truthy(&v_turns) {
        return Ok(v_reply.clone());
    }
    v_said = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 73 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o284 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 13 /* bot */))?; if rt::truthy(&o284) { o284 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(v_reply.clone());
    }
    v_parts = V::list({ let mut l285: Vec<V> = Vec::new();
    for x286 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 74 /* (?<=[.!?])\\s+ */).clone(), rt::strip(&v_reply)?], &[])?)? {
    let v_part = x286;
    if !rt::truthy(&rt::strip(&v_part)?) { continue; }
    l285.push(v_part.clone());
    }
l285 });
    if rt::lt(&V::int(rt::len(&v_parts)?), &V::Int(2))? {
        return Ok(v_reply.clone());
    }
    v_kept = rt::add(&V::list(vec![rt::index(&v_parts, &V::Int(0))?]), &V::list({ let mut l287: Vec<V> = Vec::new();
    for x288 in rt::iter(&rt::slice(&v_parts, &V::Int(1), &V::None, &V::None)?)? {
    let v_part = x288;
    if !!rt::truthy(&self::_a_said_sentence(&[v_part.clone(), v_said.clone()])?) { continue; }
    l287.push(v_part.clone());
    }
l287 }))?;
    return Ok(rt::method(rt::k(K + 4 /*   */), "join", &[v_kept.clone()], &[])?);
}
static SIG_without_what_was_just_said: rt::Sig = rt::Sig { name: "without_what_was_just_said", params: &["reply", "memory"], positional: 2, vararg: false, kwarg: false };

/// The sum a month the person put by, from the last few lines, or 0.
///
/// `_the_rate_in_the_chat` reads any monthly figure, because it is only ever reached from a chat
/// already about saving. This reader is reached from an ordinary chat - "how long until i can buy
/// a bike" is not about saving - so the rate has to be recognisable as money put by, and a cost or
/// a wage has to count for nothing.
pub fn _the_rate_put_by(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_window = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    let mut v_found = V::Undef;
    let mut v_value = V::Undef;
    v_turns = V::list({ let mut l289: Vec<V> = Vec::new();
    for x290 in rt::iter(&{ let o291 = rt::get(&v_memory, rt::k(K + 10 /* turns */))?; if rt::truthy(&o291) { o291 } else { V::list(vec![]) } })? {
    let v_t = x290;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l289.push(v_t.clone());
    }
l289 });
    v_window = rt::slice(&v_turns, &V::Int(-6), &V::None, &V::None)?;
    if !{ let mut r292 = false;
    'g292: for x293 in rt::iter(&v_window)? {
    let v_turn = x293;
    if rt::truthy(&rt::method(&rt::g(n::G_PUT_BY), "search", &[rt::str(&{ let o294 = rt::get(&v_turn, rt::k(K + 11 /* user */))?; if rt::truthy(&o294) { o294 } else { rt::k(K + 0 /*  */).clone() } })], &[])?) { r292 = true; break 'g292; }
    }
r292 } {
        return Ok(V::Int(0));
    }
    'l296: for x295 in rt::iter(&rt::b(B::reversed, &[v_window.clone()], &[])?)? {
        v_turn = x295;
        v_line = rt::str(&{ let o297 = rt::get(&v_turn, rt::k(K + 11 /* user */))?; if rt::truthy(&o297) { o297 } else { rt::k(K + 0 /*  */).clone() } });
        v_found = rt::method(&rt::g(n::G_A_RATE), "search", &[v_line.clone()], &[])?;
        if (!rt::truthy(&v_found) || rt::truthy(&rt::method(&rt::g(n::G_MONEY_OUT), "search", &[v_line.clone()], &[])?)) {
            continue 'l296;
        }
        let r298: Result<(), rt::Exc> = 't298: {
            v_value = rt::tr!('t298, rt::b(B::int, &[rt::tr!('t298, rt::method(&rt::tr!('t298, rt::method(&v_found, "group", &[V::Int(1)], &[])), "replace", &[rt::k(K + 1 /* , */).clone(), rt::k(K + 0 /*  */).clone()], &[]))], &[]));
            Ok(())
        };
        if let Err(e298) = r298 {
            if e298.is(&[rt::Kind::ValueError]) {
                continue 'l296;
            } else
            {
            return Err(e298);
            }
        }
        if rt::ge(&v_value, &V::Int(10))? {
            return Ok(v_value.clone());
        }
    }
    return Ok(V::Int(0));
}
static SIG__the_rate_put_by: rt::Sig = rt::Sig { name: "_the_rate_put_by", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The rate said as the money it becomes, and the price asked for, or "".
///
/// Only when the length is asked and the price is missing: a line with a figure in it is the
/// money entry's ("how long until i can afford 600"), and a chat with a goal in it is the
/// arithmetic on the goal (`a_length_at_the_rate_in_the_chat`).
pub fn a_length_with_no_price(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_rate = V::Undef;
    let mut v_six_months = V::Undef;
    let mut v_a_year = V::Undef;
    let mut v_said = V::Undef;
    let mut v_named = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_asked = V::Undef;
    v_line = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o299 = v_text.clone(); if rt::truthy(&o299) { o299 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if (!rt::isa(&v_memory, &[B::dict]) || !rt::truthy(&v_line)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if (!rt::truthy(&rt::method(&rt::g(n::G_ASKS_A_LENGTH_FOR_A_THING), "search", &[v_line.clone()], &[])?) || !rt::truthy(&rt::method(&rt::g(n::G_THE_THING_WANTED), "search", &[v_line.clone()], &[])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 19 /* \\d */).clone(), v_line.clone()], &[])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_rate = self::_the_rate_put_by(&[v_memory.clone()])?;
    if rt::lt(&v_rate, &V::Int(10))? {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if (rt::truthy(&self::_the_goal_in_the_chat(&[v_memory.clone()])?) || rt::truthy(&self::_the_goal_in_the_answer(&[v_memory.clone()])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    let p300_0 = rt::mul(&v_rate, &V::Int(6))?;
    let p300_1 = rt::mul(&v_rate, &V::Int(12))?;
    v_six_months = p300_0;
    v_a_year = p300_1;
    v_said = rt::rem(rt::k(K + 80 /* £%s a month is £%s every six months, £%s in a year. */), &V::tuple(vec![rt::b(B::format, &[v_rate.clone(), rt::k(K + 1 /* , */).clone()], &[])?, rt::b(B::format, &[v_six_months.clone(), rt::k(K + 1 /* , */).clone()], &[])?, rt::b(B::format, &[v_a_year.clone(), rt::k(K + 1 /* , */).clone()], &[])?]))?;
    v_named = rt::method(&rt::g(n::G_A_THING_NAMED), "search", &[v_line.clone()], &[])?;
    v_thing = rt::k(K + 0 /*  */).clone();
    if (rt::truthy(&v_named) && !rt::contains(&rt::g(n::G_NOT_A_THING), &rt::lower(&rt::method(&v_named, "group", &[V::Int(1)], &[])?)?)?) {
        v_thing = rt::add(rt::k(K + 4 /*   */), &rt::lower(&rt::method(&v_named, "group", &[V::Int(1)], &[])?)?)?;
    }
    v_asked = if rt::truthy(&v_thing) { rt::rem(rt::k(K + 81 /* What's the%s going for? */), &v_thing)? } else { rt::k(K + 82 /* What's the price on it? */).clone() };
    if rt::truthy(&self::_already_asked_for_the_price(&[v_memory.clone()])?) {
        return Ok(rt::add(&v_said, rt::k(K + 83 /*  Tell me the price and I'll do the weeks. */))?);
    }
    return Ok(rt::add(&rt::add(&v_said, rt::k(K + 4 /*   */))?, &v_asked)?);
}
static SIG_a_length_with_no_price: rt::Sig = rt::Sig { name: "a_length_with_no_price", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the answer above already asked what the thing costs.
pub fn _already_asked_for_the_price(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_above = V::Undef;
    v_turns = V::list({ let mut l301: Vec<V> = Vec::new();
    for x302 in rt::iter(&{ let o303 = rt::get(&v_memory, rt::k(K + 10 /* turns */))?; if rt::truthy(&o303) { o303 } else { V::list(vec![]) } })? {
    let v_t = x302;
    if !(rt::isa(&v_t, &[B::dict]) && rt::truthy(&rt::get(&v_t, rt::k(K + 13 /* bot */))?)) { continue; }
    l301.push(v_t.clone());
    }
l301 });
    if !rt::truthy(&v_turns) {
        return Ok(V::Bool(false));
    }
    v_above = rt::lower(&rt::str(&{ let o304 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 13 /* bot */))?; if rt::truthy(&o304) { o304 } else { rt::k(K + 0 /*  */).clone() } }))?;
    return Ok(V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 84).clone(), v_above.clone()], &[])?)));
}
static SIG__already_asked_for_the_price: rt::Sig = rt::Sig { name: "_already_asked_for_the_price", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The arithmetic for a price given in reply to the question "what's it going for?", or "".
///
/// A price on its own line is a sum and nothing else, so read as a goal it would be answered as
/// "For £200: £100 a month is 2 months..." - a fresh set of rates for someone who has already
/// said what they can put by. It follows a question about the price, so the answer is the sum on
/// the rate already in the chat: £200 at £50 a month is four months.
pub fn a_price_in_an_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_price = V::Undef;
    let mut v_rate = V::Undef;
    let mut v_months = V::Undef;
    v_line = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o305 = v_text.clone(); if rt::truthy(&o305) { o305 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if (!rt::isa(&v_memory, &[B::dict]) || !rt::truthy(&v_line) || rt::gt(&V::int(rt::len(&rt::split(&v_line)?)?), &V::Int(7))?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_price = self::_a_sum(&[v_line.clone()])?;
    if (!rt::truthy(&v_price) || rt::truthy(&self::_only_a_date(&[v_line.clone()])?) || rt::truthy(&self::_a_date(&[v_line.clone()])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_rate = self::_the_rate_put_by(&[v_memory.clone()])?;
    if (!rt::truthy(&v_rate) || rt::ge(&v_rate, &v_price)?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if !rt::truthy(&self::_already_asked_for_the_price(&[v_memory.clone()])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_months = rt::neg(&rt::floor_div(&rt::neg(&v_price)?, &v_rate)?)?;
    return Ok(rt::rem(rt::k(K + 68 /* £%s at £%s a month is %s. */), &V::tuple(vec![rt::b(B::format, &[v_price.clone(), rt::k(K + 1 /* , */).clone()], &[])?, rt::b(B::format, &[v_rate.clone(), rt::k(K + 1 /* , */).clone()], &[])?, self::_months(&[v_months.clone()])?]))?);
}
static SIG_a_price_in_an_answer: rt::Sig = rt::Sig { name: "a_price_in_an_answer", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_SAVING, rt::pattern(rt::k(K + 85), &V::Int(2))?);
    rt::gset(n::G_SUM, rt::pattern(rt::k(K + 86), &V::Int(2))?);
    rt::gset(n::G_NOT_A_POT, rt::pattern(rt::k(K + 87), &V::Int(2))?);
    rt::gset(n::G_BARE_FIGURE, rt::pattern(rt::k(K + 88), &V::Int(2))?);
    rt::gset(n::G_MONTHS, rt::k(K + 89).clone());
    rt::gset(n::G_NAMED_WHEN, rt::k(K + 90).clone());
    rt::gset(n::G_WHEN_WORDS, rt::add(&rt::add(&rt::method(rt::k(K + 91 /* | */), "join", &[rt::g_checked(n::G_MONTHS, "MONTHS")?], &[])?, rt::k(K + 91 /* | */))?, &rt::join(rt::k(K + 91 /* | */), { let mut l306: Vec<V> = Vec::new();
    for x307 in rt::iter(&rt::g_checked(n::G_NAMED_WHEN, "NAMED_WHEN")?)? {
    let u308 = rt::unpack(&x307, 2)?;
    let v_word = u308[0].clone();
    let v__month = u308[1].clone();
    l306.push(v_word.clone());
    }
l306 })?)?);
    rt::gset(n::G_END_OF, rt::k(K + 92 /* (?:(?:at\\s+)?the\\s+end\\s+of\\s+|end\\s+of\\s+)? */).clone());
    rt::gset(n::G_DATE, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 93 /* \\b(?:by|before|until|till|for|in|at the end of|end of)\\s+ */), &rt::g_checked(n::G_END_OF, "END_OF")?)?, rt::k(K + 94 /* (?:next\\s+|this\\s+|early\\s+|late\\s+)?( */))?, &rt::g_checked(n::G_WHEN_WORDS, "WHEN_WORDS")?)?, rt::k(K + 95 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G_CORRECTING, rt::pattern(rt::k(K + 96), &V::Int(2))?);
    rt::gset(n::G_END_OF_RELATIVE, rt::pattern(rt::k(K + 97), &V::Int(2))?);
    rt::gset(n::G_BARE_END_OF_RELATIVE, rt::pattern(rt::k(K + 98), &V::Int(2))?);
    rt::gset(n::G_BARE_DATE, rt::pattern(&rt::add(&rt::add(rt::k(K + 99), &rt::g_checked(n::G_WHEN_WORDS, "WHEN_WORDS")?)?, rt::k(K + 100 /* )\\s*[.!,]?\\s*$ */))?, &V::Int(2))?);
    rt::gset(n::G_ALREADY, rt::pattern(rt::k(K + 101), &V::Int(2))?);
    rt::gset(n::G_INTENT, rt::pattern(rt::k(K + 102), &V::Int(2))?);
    rt::gset(n::G_PAST_SAVING, rt::pattern(rt::k(K + 103 /* \\b(?:saved|have\\s+saved|had\\s+saved|managed\\s+to\\s+save)\\b */), &V::Int(2))?);
    rt::gset(n::G_HELD, rt::pattern(rt::k(K + 104), &V::Int(2))?);
    rt::gset(n::G__a_sum, rt::def(&SIG__a_sum, vec![], self::_a_sum));
    rt::gset(n::G__a_date, rt::def(&SIG__a_date, vec![], self::_a_date));
    rt::gset(n::G__month_of, rt::def(&SIG__month_of, vec![], self::_month_of));
    rt::gset(n::G_TOGETHER, rt::pattern(rt::k(K + 105), &V::Int(2))?);
    rt::gset(n::G__two_sums_added, rt::def(&SIG__two_sums_added, vec![], self::_two_sums_added));
    rt::gset(n::G_HELD_SAID, rt::pattern(rt::k(K + 106), &V::Int(2))?);
    rt::gset(n::G_FURTHER_SAID, rt::pattern(rt::k(K + 107), &V::Int(2))?);
    rt::gset(n::G__pounds, rt::def(&SIG__pounds, vec![], self::_pounds));
    rt::gset(n::G_the_pot_and_the_rest, rt::def(&SIG_the_pot_and_the_rest, vec![], self::the_pot_and_the_rest));
    rt::gset(n::G_POT_REPORTED, rt::pattern(rt::k(K + 108), &V::Int(2))?);
    rt::gset(n::G_ALREADY_HELD, rt::pattern(rt::k(K + 109), &V::Int(2))?);
    rt::gset(n::G_ALREADY_AFTER, rt::pattern(rt::k(K + 110), &V::Int(2))?);
    rt::gset(n::G_AIM_AT_A_SUM, rt::pattern(rt::k(K + 111), &V::Int(2))?);
    rt::gset(n::G_BY_A_DATE, rt::pattern(rt::k(K + 112), &V::Int(2))?);
    rt::gset(n::G_the_pot_said_alone, rt::def(&SIG_the_pot_said_alone, vec![], self::the_pot_said_alone));
    rt::gset(n::G_AT_A_FIGURE, rt::pattern(rt::k(K + 113), &V::Int(2))?);
    rt::gset(n::G_the_pot_they_are_on, rt::def(&SIG_the_pot_they_are_on, vec![], self::the_pot_they_are_on));
    rt::gset(n::G_A_RATE, rt::pattern(rt::k(K + 114), &V::Int(2))?);
    rt::gset(n::G__a_rate, rt::def(&SIG__a_rate, vec![], self::_a_rate));
    rt::gset(n::G__the_pot_they_are_on, rt::def(&SIG__the_pot_they_are_on, vec![], self::_the_pot_they_are_on));
    rt::gset(n::G_HOW_FAR_OFF, rt::pattern(rt::k(K + 115), &V::Int(2))?);
    rt::gset(n::G_NEED_A_FIGURE, rt::pattern(rt::k(K + 116), &V::Int(2))?);
    rt::gset(n::G__the_goal_they_need, rt::def(&SIG__the_goal_they_need, vec![], self::_the_goal_they_need));
    rt::gset(n::G_asks_how_far_off, rt::def(&SIG_asks_how_far_off, vec![], self::asks_how_far_off));
    rt::gset(n::G_the_gap_left, rt::def(&SIG_the_gap_left, vec![], self::the_gap_left));
    rt::gset(n::G__the_gap_said, rt::def(&SIG__the_gap_said, vec![], self::_the_gap_said));
    rt::gset(n::G__the_gap_was_just_said, rt::def(&SIG__the_gap_was_just_said, vec![], self::_the_gap_was_just_said));
    rt::gset(n::G__the_gap_again, rt::def(&SIG__the_gap_again, vec![], self::_the_gap_again));
    rt::gset(n::G_the_goal_and_the_pot, rt::def(&SIG_the_goal_and_the_pot, vec![], self::the_goal_and_the_pot));
    rt::gset(n::G_the_pot_position, rt::def(&SIG_the_pot_position, vec![], self::the_pot_position));
    rt::gset(n::G__a_sum_that_is_a_goal, rt::def(&SIG__a_sum_that_is_a_goal, vec![], self::_a_sum_that_is_a_goal));
    rt::gset(n::G_rate_question_for, rt::def(&SIG_rate_question_for, vec![V::Undef, rt::k(K + 0 /*  */).clone()], self::rate_question_for));
    rt::gset(n::G_the_money_already_held, rt::def(&SIG_the_money_already_held, vec![], self::the_money_already_held));
    rt::gset(n::G__the_money_already_held, rt::def(&SIG__the_money_already_held, vec![], self::_the_money_already_held));
    rt::gset(n::G_POT_OPENER, rt::pattern(rt::k(K + 117 /* ^For\\s+£\\s*[\\d,]+:\\s* */), &V::Int(0))?);
    rt::gset(n::G_without_the_pot_opener, rt::def(&SIG_without_the_pot_opener, vec![], self::without_the_pot_opener));
    rt::gset(n::G__names_a_goal, rt::def(&SIG__names_a_goal, vec![], self::_names_a_goal));
    rt::gset(n::G_HOW_LONG_ASK, rt::pattern(rt::k(K + 118), &V::Int(2))?);
    rt::gset(n::G_HOW_LONG_UNTIL, rt::pattern(rt::k(K + 119), &V::Int(2))?);
    rt::gset(n::G_WHEN_AT_THE_GOAL, rt::pattern(rt::k(K + 120), &V::Int(2))?);
    rt::gset(n::G_asks_how_long, rt::def(&SIG_asks_how_long, vec![], self::asks_how_long));
    rt::gset(n::G_how_long_it_takes, rt::def(&SIG_how_long_it_takes, vec![], self::how_long_it_takes));
    rt::gset(n::G__only_a_date, rt::def(&SIG__only_a_date, vec![], self::_only_a_date));
    rt::gset(n::G_is_only_a_date, rt::def(&SIG_is_only_a_date, vec![], self::is_only_a_date));
    rt::gset(n::G__only_a_sum, rt::def(&SIG__only_a_sum, vec![], self::_only_a_sum));
    rt::gset(n::G_asks_about_saving, rt::def(&SIG_asks_about_saving, vec![], self::asks_about_saving));
    rt::gset(n::G__the_money_still_to_find, rt::def(&SIG__the_money_still_to_find, vec![], self::_the_money_still_to_find));
    rt::gset(n::G__the_goal_in_the_chat, rt::def(&SIG__the_goal_in_the_chat, vec![], self::_the_goal_in_the_chat));
    rt::gset(n::G__the_goal_named_in_a_line, rt::def(&SIG__the_goal_named_in_a_line, vec![], self::_the_goal_named_in_a_line));
    rt::gset(n::G_PRICE_WORDS, rt::pattern(rt::k(K + 121), &V::Int(2))?);
    rt::gset(n::G_A_TRAILING_SUM, rt::pattern(rt::k(K + 122 /* ,\\s*£?\\s*\\d */), &V::Int(0))?);
    rt::gset(n::G_NOT_A_PRICE, rt::pattern(rt::k(K + 123), &V::Int(2))?);
    rt::gset(n::G__the_goal_said_as_a_price, rt::def(&SIG__the_goal_said_as_a_price, vec![], self::_the_goal_said_as_a_price));
    rt::gset(n::G_A_GOAL_STATED, rt::pattern(rt::k(K + 124), &V::Int(2))?);
    rt::gset(n::G_A_LENGTH_WAS_ASKED, rt::pattern(rt::k(K + 125), &V::Int(2))?);
    rt::gset(n::G_A_LENGTH_SAID, rt::pattern(rt::k(K + 126), &V::Int(2))?);
    rt::gset(n::G_a_length_was_said, rt::def(&SIG_a_length_was_said, vec![], self::a_length_was_said));
    rt::gset(n::G__a_length_was_asked, rt::def(&SIG__a_length_was_asked, vec![], self::_a_length_was_asked));
    rt::gset(n::G__the_line_before, rt::def(&SIG__the_line_before, vec![], self::_the_line_before));
    rt::gset(n::G__the_goal_in_the_answer, rt::def(&SIG__the_goal_in_the_answer, vec![], self::_the_goal_in_the_answer));
    rt::gset(n::G_ANOTHER_SUM, rt::pattern(rt::k(K + 127), &V::Int(2))?);
    rt::gset(n::G_A_GOAL_SUM, rt::pattern(rt::k(K + 128), &V::Int(2))?);
    rt::gset(n::G_another_sum_asked, rt::def(&SIG_another_sum_asked, vec![], self::another_sum_asked));
    rt::gset(n::G_A_RATE, rt::pattern(rt::k(K + 129), &V::Int(2))?);
    rt::gset(n::G__a_rate_is_settled, rt::def(&SIG__a_rate_is_settled, vec![], self::_a_rate_is_settled));
    rt::gset(n::G_A_RATE_ANY_OTHER_PERIOD, rt::pattern(rt::k(K + 130), &V::Int(2))?);
    rt::gset(n::G_MONTHS_IN_A, { let mut d309 = rt::Dict::default();
rt::dict_put(&mut d309, rt::k(K + 131 /* week */).clone(), rt::div(&V::Int(12), &V::Float(52.0))?)?;
rt::dict_put(&mut d309, rt::k(K + 132 /* fortnight */).clone(), rt::div(&V::Int(12), &V::Float(26.0))?)?;
rt::dict_put(&mut d309, rt::k(K + 14 /* month */).clone(), V::Float(1.0))?;
rt::dict_put(&mut d309, rt::k(K + 36 /* year */).clone(), V::Float(12.0))?;
V::dict(d309) });
    rt::gset(n::G__the_length_at_that_rate, rt::def(&SIG__the_length_at_that_rate, vec![V::Undef, V::Undef, V::Undef, V::Int(0)], self::_the_length_at_that_rate));
    rt::gset(n::G__a_rate_in_another_period, rt::def(&SIG__a_rate_in_another_period, vec![], self::_a_rate_in_another_period));
    rt::gset(n::G_INCOME_FRAME, rt::pattern(rt::k(K + 133), &V::Int(2))?);
    rt::gset(n::G_OUTGOING_FRAME, rt::pattern(rt::k(K + 134), &V::Int(2))?);
    rt::gset(n::G_CLAUSE_EDGE, rt::pattern(rt::k(K + 135 /* [,;.]|\\band\\b|\\bbut\\b|\\bso\\b */), &V::Int(0))?);
    rt::gset(n::G__is_an_income, rt::def(&SIG__is_an_income, vec![], self::_is_an_income));
    rt::gset(n::G__is_an_outgoing, rt::def(&SIG__is_an_outgoing, vec![], self::_is_an_outgoing));
    rt::gset(n::G__is_not_a_rate, rt::def(&SIG__is_not_a_rate, vec![], self::_is_not_a_rate));
    rt::gset(n::G__the_income_in_the_chat, rt::def(&SIG__the_income_in_the_chat, vec![], self::_the_income_in_the_chat));
    rt::gset(n::G_A_RATE_PUT_RIGHT, rt::pattern(rt::k(K + 136), &V::Int(2))?);
    rt::gset(n::G_A_CAN_CARRY_IT, rt::pattern(rt::k(K + 137), &V::Int(2))?);
    rt::gset(n::G_A_SUM_A_MONTH, rt::pattern(rt::k(K + 138), &V::Int(2))?);
    rt::gset(n::G__OTHER_FIGURE_WORDS, rt::pattern(rt::k(K + 139), &V::Int(2))?);
    rt::gset(n::G_A_LONE_SUM, rt::pattern(rt::k(K + 140 /* (?<![\\d.,£$\\u20ac])(\\d[\\d,]*)(?![\\d.,]) */), &V::Int(0))?);
    rt::gset(n::G_A_CORRECTION_AND_A_FIGURE, rt::pattern(rt::k(K + 141), &V::Int(2))?);
    rt::gset(n::G__NOT_THE_RATE, rt::pattern(rt::k(K + 142), &V::Int(2))?);
    rt::gset(n::G_A_NO_THEN_A_RATE, rt::pattern(rt::k(K + 143), &V::Int(2))?);
    rt::gset(n::G_A_SPENT_ON, rt::pattern(rt::k(K + 144 /* \\b(?:on|spent|spending|costs?|bills?)\\b */), &V::Int(2))?);
    rt::gset(n::G_A_MORE_LIKE, rt::pattern(rt::k(K + 145), &V::Int(2))?);
    rt::gset(n::G__is_a_rate_line, rt::def(&SIG__is_a_rate_line, vec![], self::_is_a_rate_line));
    rt::gset(n::G_a_rate_put_right, rt::def(&SIG_a_rate_put_right, vec![V::Undef, rt::k(K + 0 /*  */).clone()], self::a_rate_put_right));
    rt::gset(n::G__a_sum_named, rt::def(&SIG__a_sum_named, vec![], self::_a_sum_named));
    rt::gset(n::G__the_rate_in_the_chat, rt::def(&SIG__the_rate_in_the_chat, vec![], self::_the_rate_in_the_chat));
    rt::gset(n::G_HOW_MUCH, rt::pattern(rt::k(K + 146), &V::Int(2))?);
    rt::gset(n::G__the_date_in_the_chat, rt::def(&SIG__the_date_in_the_chat, vec![], self::_the_date_in_the_chat));
    rt::gset(n::G__months_left, rt::def(&SIG__months_left, vec![], self::_months_left));
    rt::gset(n::G__months, rt::def(&SIG__months, vec![], self::_months));
    rt::gset(n::G_a_date_on_a_settled_rate, rt::def(&SIG_a_date_on_a_settled_rate, vec![], self::a_date_on_a_settled_rate));
    rt::gset(n::G__a_date_on_a_rate, rt::def(&SIG__a_date_on_a_rate, vec![], self::_a_date_on_a_rate));
    rt::gset(n::G_A_WEEK_FIGURE, rt::pattern(rt::k(K + 147 /* £\\s*(\\d[\\d,]*)\\s*a\\s+week */), &V::Int(2))?);
    rt::gset(n::G_ASKS_IF_ENOUGH, rt::pattern(rt::k(K + 148), &V::Int(2))?);
    rt::gset(n::G_asks_if_the_rate_is_enough, rt::def(&SIG_asks_if_the_rate_is_enough, vec![], self::asks_if_the_rate_is_enough));
    rt::gset(n::G_a_yes_no_about_the_rate, rt::def(&SIG_a_yes_no_about_the_rate, vec![], self::a_yes_no_about_the_rate));
    rt::gset(n::G_ASKS_HOW_MUCH_MORE, rt::pattern(rt::k(K + 149), &V::Int(2))?);
    rt::gset(n::G_asks_how_much_more_a_month, rt::def(&SIG_asks_how_much_more_a_month, vec![], self::asks_how_much_more_a_month));
    rt::gset(n::G_the_extra_a_month_asked, rt::def(&SIG_the_extra_a_month_asked, vec![], self::the_extra_a_month_asked));
    rt::gset(n::G_the_same_figure_a_month, rt::def(&SIG_the_same_figure_a_month, vec![], self::the_same_figure_a_month));
    rt::gset(n::G_A_NEW_RATE, rt::pattern(rt::k(K + 150), &V::Int(2))?);
    rt::gset(n::G_a_rate_restated, rt::def(&SIG_a_rate_restated, vec![], self::a_rate_restated));
    rt::gset(n::G_A_RATE_WITH_A_VERB, rt::pattern(rt::k(K + 151), &V::Int(2))?);
    rt::gset(n::G_a_rate_put_in_with_a_verb, rt::def(&SIG_a_rate_put_in_with_a_verb, vec![], self::a_rate_put_in_with_a_verb));
    rt::gset(n::G_ASKS_A_LENGTH, rt::pattern(rt::k(K + 152), &V::Int(2))?);
    rt::gset(n::G_a_length_at_the_rate_in_the_chat, rt::def(&SIG_a_length_at_the_rate_in_the_chat, vec![], self::a_length_at_the_rate_in_the_chat));
    rt::gset(n::G_a_rate_with_no_date, rt::def(&SIG_a_rate_with_no_date, vec![], self::a_rate_with_no_date));
    rt::gset(n::G_asks_the_rate, rt::def(&SIG_asks_the_rate, vec![], self::asks_the_rate));
    rt::gset(n::G__KNOWN_TO_THE_MONEY_ENTRY, rt::k(K + 153).clone());
    rt::gset(n::G__in_the_money_readers_words, rt::def(&SIG__in_the_money_readers_words, vec![], self::_in_the_money_readers_words));
    rt::gset(n::G__THE_END_OF_A_SEASON, rt::k(K + 154).clone());
    rt::gset(n::G_rate_question, rt::def(&SIG_rate_question, vec![], self::rate_question));
    rt::gset(n::G_OTHER_POT, rt::pattern(rt::k(K + 155), &V::Int(2))?);
    rt::gset(n::G_RATE_GIVEN, rt::pattern(rt::k(K + 156), &V::Int(2))?);
    rt::gset(n::G_RATE_VERB, rt::pattern(rt::k(K + 157), &V::Int(2))?);
    rt::gset(n::G_FILLER_LEAD, rt::pattern(rt::k(K + 158), &V::Int(2))?);
    rt::gset(n::G_BARE_RATE, rt::pattern(rt::k(K + 159 /* (?:£\\s*)?(\\d[\\d,]*)\\s*(?:pounds?|quid|aside|away|by|back)? */), &V::Int(2))?);
    rt::gset(n::G_SAVE_VERB, rt::pattern(rt::k(K + 160 /* ^\\s*sav(?:e|es|ing)\\b */), &V::Int(2))?);
    rt::gset(n::G_CONDITIONAL, rt::pattern(rt::k(K + 161 /* \\b(?:if|what\\s+if|could|can|would|might)\\b */), &V::Int(2))?);
    rt::gset(n::G__a_rate_said, rt::def(&SIG__a_rate_said, vec![], self::_a_rate_said));
    rt::gset(n::G_a_rate_for_the_goal, rt::def(&SIG_a_rate_for_the_goal, vec![], self::a_rate_for_the_goal));
    rt::gset(n::G_ADDED, rt::pattern(rt::k(K + 162 /* \\b(?:another|extra|plus|more|on\\s+top)\\b */), &V::Int(2))?);
    rt::gset(n::G_A_RESTATED_RATE, rt::pattern(rt::k(K + 163), &V::Int(2))?);
    rt::gset(n::G__the_added_sum, rt::def(&SIG__the_added_sum, vec![], self::_the_added_sum));
    rt::gset(n::G_a_rate_raised, rt::def(&SIG_a_rate_raised, vec![], self::a_rate_raised));
    rt::gset(n::G__said_a_rate_at, rt::def(&SIG__said_a_rate_at, vec![], self::_said_a_rate_at));
    rt::gset(n::G__a_rate_against_the_goal, rt::def(&SIG__a_rate_against_the_goal, vec![], self::_a_rate_against_the_goal));
    rt::gset(n::G_SAVING_CLOSERS, rt::k(K + 164).clone());
    rt::gset(n::G__a_closer, rt::def(&SIG__a_closer, vec![], self::_a_closer));
    rt::gset(n::G__a_said_sentence, rt::def(&SIG__a_said_sentence, vec![], self::_a_said_sentence));
    rt::gset(n::G_said_already, rt::def(&SIG_said_already, vec![], self::said_already));
    rt::gset(n::G_A_WEEK_ASK, rt::k(K + 165 /* how much should i put by each week */).clone());
    rt::gset(n::G__weeks_left, rt::def(&SIG__weeks_left, vec![], self::_weeks_left));
    rt::gset(n::G_A_MONTH_FIGURE, rt::pattern(rt::k(K + 166 /* £\\s*(\\d[\\d,]*)\\s*a\\s+month */), &V::Int(2))?);
    rt::gset(n::G_a_figure_each_week, rt::def(&SIG_a_figure_each_week, vec![], self::a_figure_each_week));
    rt::gset(n::G_the_figure_a_week, rt::def(&SIG_the_figure_a_week, vec![], self::the_figure_a_week));
    rt::gset(n::G_without_what_was_just_said, rt::def(&SIG_without_what_was_just_said, vec![], self::without_what_was_just_said));
    rt::gset(n::G_ASKS_A_LENGTH_FOR_A_THING, rt::pattern(rt::k(K + 167), &V::Int(2))?);
    rt::gset(n::G_THE_THING_WANTED, rt::pattern(rt::k(K + 168), &V::Int(2))?);
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_A_THING_NAMED, rt::pattern(rt::k(K + 169), &V::Int(2))?);
    rt::gset(n::G_NOT_A_THING, rt::b(B::frozenset, &[rt::k(K + 170).clone()], &[])?);
    rt::gset(n::G_PUT_BY, rt::pattern(rt::k(K + 171), &V::Int(2))?);
    rt::gset(n::G_MONEY_OUT, rt::pattern(rt::k(K + 172), &V::Int(2))?);
    rt::gset(n::G__the_rate_put_by, rt::def(&SIG__the_rate_put_by, vec![], self::_the_rate_put_by));
    rt::gset(n::G_a_length_with_no_price, rt::def(&SIG_a_length_with_no_price, vec![], self::a_length_with_no_price));
    rt::gset(n::G__already_asked_for_the_price, rt::def(&SIG__already_asked_for_the_price, vec![], self::_already_asked_for_the_price));
    rt::gset(n::G_a_price_in_an_answer, rt::def(&SIG_a_price_in_an_answer, vec![], self::a_price_in_an_answer));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    init_1()?;
    Ok(())
}
