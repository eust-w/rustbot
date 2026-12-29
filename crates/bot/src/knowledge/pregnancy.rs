//! Generated from `bot/knowledge/pregnancy.py` by tools/py2rs.py.
//!
//! Pregnancy: what is off the menu, and what is not.
//!
//! "Can I eat brie when pregnant" is one of the most asked questions in the world, and the answer
//! is not a lecture about a healthy diet: it is a short list of foods a pregnant woman should skip,
//! each with the reason, and the reassurance that most of the kitchen is still fine. So the table is
//! keyed on the food and on the pregnancy, the same way keeping.py keys a food that has gone off on
//! the food and the sign, and one row is a food or a group of foods that share a verdict.
//!
//! The advice is the NHS line as it stands in the UK, because the details people ask about are UK
//! details: British Lion eggs are fine runny, hard cheese is fine, and the caffeine figure is 200mg
//! a day. Where a line has no food in it at all ("what can I eat", "how much coffee") the row is
//! keyed on the general words, so "what can't i eat when pregnant" still gets the list.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 250;
const K: u32 = 43163;

/// Where this module keeps its names.
pub mod n {
    pub const G_datetime: u32 = 20582;
    pub const G_re: u32 = 20583;
    pub const G_entry: u32 = 20584;
    pub const G_ANSWERS: u32 = 20585;
    pub const G__a_late_that_is_not_a_period: u32 = 20586;
    pub const G_PREGNANT: u32 = 20587;
    pub const G_PREGNANT_MOVEMENT: u32 = 20588;
    pub const G_NOT_FOOD: u32 = 20589;
    pub const G_LIST: u32 = 20590;
    pub const G_PREG_WORRY_FOODS: u32 = 20591;
    pub const G_DRINKS_WITH_THEIR_OWN_ANSWER: u32 = 20592;
    pub const G_PREG_ANY_FOOD: u32 = 20593;
    pub const G__preg_food: u32 = 20594;
    pub const G_AM_I: u32 = 20595;
    pub const G_WHEN: u32 = 20596;
    pub const G_TEST_WORDS: u32 = 20597;
    pub const G_PREGNANT_ALREADY: u32 = 20598;
    pub const G_CYCLE_SHAPE: u32 = 20599;
    pub const G_FERTILITY: u32 = 20600;
    pub const G_NOT_A_TEST: u32 = 20601;
    pub const G_TEST_REPLY: u32 = 20602;
    pub const G_POSITIVE_REPLY: u32 = 20603;
    pub const G_NEGATIVE_REPLY: u32 = 20604;
    pub const G_EARLY_REPLY: u32 = 20605;
    pub const G_CYCLE_REPLY: u32 = 20606;
    pub const G_LATE_REPLY: u32 = 20607;
    pub const G__FEEDING_WORDS: u32 = 20608;
    pub const G__DUE_SHAPE: u32 = 20609;
    pub const G__PREG_WORD: u32 = 20610;
    pub const G__PREG_SOFT: u32 = 20611;
    pub const G__OTHER_SUBJECT: u32 = 20612;
    pub const G__DUE_ELSEWHERE: u32 = 20613;
    pub const G__A_MILESTONE: u32 = 20614;
    pub const G__PERIOD_ONLY: u32 = 20615;
    pub const G__PERIOD_WITH_A_PREGNANCY: u32 = 20616;
    pub const G__MONTHS: u32 = 20617;
    pub const G__DAY_THEN_MONTH: u32 = 20618;
    pub const G__MONTH_THEN_DAY: u32 = 20619;
    pub const G__A_PREGNANCY: u32 = 20620;
    pub const G__MY_OWN: u32 = 20621;
    pub const G__ASKS_WEEKS: u32 = 20622;
    pub const G__WEEKS_NOW: u32 = 20623;
    pub const G__SHORT_ASK: u32 = 20624;
    pub const G__ASKED: u32 = 20625;
    pub const G__GIVES_THE_DAY: u32 = 20626;
    pub const G__A_MONTH: u32 = 20627;
    pub const G__gives_a_month: u32 = 20628;
    pub const G__asks_when_due: u32 = 20629;
    pub const G__the_day: u32 = 20630;
    pub const G__the_date_named: u32 = 20631;
    pub const G__the_date_in_this_year: u32 = 20632;
    pub const G__the_weeks_named: u32 = 20633;
    pub const G_CARD: u32 = 20634;
    pub const G__preg_due_date: u32 = 20635;
    pub const G__preg_hair_dye: u32 = 20636;
    pub const G__TIME_ASK: u32 = 20637;
    pub const G__BIRTH_WORD: u32 = 20638;
    pub const G__NOT_THE_BIRTH: u32 = 20639;
    pub const G__SECOND_BIRTH: u32 = 20640;
    pub const G__AFTER_THE_BIRTH: u32 = 20641;
    pub const G__the_line: u32 = 20642;
    pub const G__asks_a_birth_time: u32 = 20643;
    pub const G__asks_about_the_bag: u32 = 20644;
    pub const G__preg_labour_length: u32 = 20645;
    pub const G__preg_bag: u32 = 20646;
    pub const G__PREG_SAID: u32 = 20647;
    pub const G__PREG_DENIED: u32 = 20648;
    pub const G_HEAD_PREGNANCY_REPLY: u32 = 20649;
    pub const G__said_pregnant: u32 = 20650;
    pub const G_ENTRIES: u32 = 20651;
    pub const G__BIRTH_WORDS: u32 = 20652;
    pub const G__BIRTH_WORD_KEY: u32 = 20653;
    pub const G__BIRTH_WORD_NAMES: u32 = 20654;
    pub const G__BIRTH_ASK: u32 = 20655;
    pub const G__AMBIGUOUS: u32 = 20656;
    pub const G__NOT_A_BIRTH_LINE: u32 = 20657;
    pub const G__a_birth_word: u32 = 20658;
    pub const G__A_BIRTH_LINE: u32 = 20659;
    pub const G__WHEN_TO_CALL: u32 = 20660;
    pub const G__DO_THEY_HURT: u32 = 20661;
    pub const G__HOW_FAR_APART: u32 = 20662;
    pub const G__THEY_HURT: u32 = 20663;
    pub const G__a_labour_contraction: u32 = 20664;
    pub const G__POSTNATAL_BLEED: u32 = 20665;
    pub const G__POSTNATAL_BIRTH: u32 = 20666;
}


/// False when "late" in this line is lateness, and the cycle rows should stand aside.
///
/// "im on lates this week" is a week of two-till-ten, not a period that is late: "lates" was
/// read as "late" and reached the cycle card. A line that names a period as well keeps the
/// entry: "im on lates and my period is late" is still a late period.
///
/// The second shape is the same fault without a roster in it: "they fired me for being late
/// every day" and "im late for work again" were answered with the advice for a period that has
/// not come, because "late" is on the key and nothing said which late it was. The reading says
/// it now - `understood["sense"]["late"]` is `time` when the line names something a person is
/// late for (a boss, a bus, an interview, a deadline) and `cycle` when it names the cycle - and
/// only `time` changes anything here: a line that says neither keeps the card it had.
pub fn _a_late_that_is_not_a_period(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(true));
    }
    if rt::eq_str(&rt::get(&{ let o2 = rt::get(&v_understood, rt::k(K + 1 /* sense */))?; if rt::truthy(&o2) { o2 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* late */))?, "time") {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&rt::get(&v_understood, rt::k(K + 3 /* shift */))?) {
        return Ok(V::Bool(true));
    }
    v_text = { let o3 = rt::get(&v_understood, rt::k(K + 5 /* clean */))?; if rt::truthy(&o3) { o3 } else { rt::k(K + 4 /*  */).clone() } };
    return Ok(V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 6 /* \\b(?:periods?|cycles?|pregnan\\w*|tests?)\\b */).clone(), v_text.clone(), V::Int(2)], &[])?)));
}
static SIG__a_late_that_is_not_a_period: rt::Sig = rt::Sig { name: "_a_late_that_is_not_a_period", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The worry food the line names, by meaning; otherwise the general safe-food answer.
pub fn _preg_food(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_joined = V::Undef;
    let mut v_names = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_name = V::Undef;
    v_words = rt::b(B::set, &[{ let o4 = rt::get(&v_understood, rt::k(K + 8 /* words */))?; if rt::truthy(&o4) { o4 } else { rt::k(K + 7).clone() } }], &[])?;
    v_joined = rt::method(rt::k(K + 9 /*   */), "join", &[{ let o5 = rt::get(&v_understood, rt::k(K + 8 /* words */))?; if rt::truthy(&o5) { o5 } else { rt::k(K + 7).clone() } }], &[])?;
    'l7: for x6 in rt::iter(&rt::g(n::G_PREG_WORRY_FOODS))? {
        let w8 = x6;
        let u8 = rt::unpack(&w8, 2)?;
        v_names = u8[0].clone();
        v_reply = u8[1].clone();
        'l10: for x9 in rt::iter(&v_names)? {
            v_name = x9;
            if rt::contains(&v_name, rt::k(K + 9 /*   */))? {
                if rt::contains(&v_joined, &v_name)? {
                    return Ok(v_reply.clone());
                }
                continue 'l10;
            }
            if (rt::contains(&v_words, &v_name)? || (rt::truthy(&rt::method(&v_name, "endswith", &[rt::k(K + 10 /* s */).clone()], &[])?) && rt::contains(&v_words, &rt::slice(&v_name, &V::None, &V::Int(-1), &V::None)?)?)) {
                return Ok(v_reply.clone());
            }
        }
    }
    return Ok(rt::g(n::G_PREG_ANY_FOOD));
}
static SIG__preg_food: rt::Sig = rt::Sig { name: "_preg_food", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A month in the line is a day being given, which is the answer to the bot's own question.
///
/// The bot asks for the first day of the last period, and the reply to that names a day and
/// asks nothing: "my last period was 3 may", "my last period started on 3 may", "lmp was 3 may".
/// None of those carries an ask word, so the row scored 0 and the cycle card, the puberty card
/// and the greeting took them. A month is the figure this row counts from, so it is a signal in
/// its own right - the same weight as a key word, so the subject still has to be in the line -
/// and `_asks_when_due` is what keeps a mention in passing ("baby is due in march") off it.
pub fn _gives_a_month(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__A_MONTH), "search", &[{ let o11 = v_line.clone(); if rt::truthy(&o11) { o11 } else { rt::k(K + 4 /*  */).clone() } }], &[])?)));
}
static SIG__gives_a_month: rt::Sig = rt::Sig { name: "_gives_a_month", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True for a line that asks when a baby is due, and for nothing that only looks like one.
pub fn _asks_when_due(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_line = V::Undef;
    v_line = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::str(&{ let o12 = rt::get(&{ let o14 = v_understood.clone(); if rt::truthy(&o14) { o14 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o12) { o12 } else { rt::k(K + 4 /*  */).clone() } }))?], &[])?;
    if (!rt::truthy(&v_line) || !rt::truthy(&rt::method(&rt::g(n::G__DUE_SHAPE), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (!rt::truthy(&rt::method(&rt::g(n::G__ASKED), "search", &[v_line.clone()], &[])?) && !(rt::truthy(&rt::method(&rt::g(n::G__GIVES_THE_DAY), "search", &[v_line.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__A_MONTH), "search", &[v_line.clone()], &[])?))) {
        if !(rt::truthy(&rt::method(&rt::g(n::G__SHORT_ASK), "search", &[v_line.clone()], &[])?) && rt::le(&V::int(rt::len(&rt::split(&v_line)?)?), &V::Int(4))?) {
            return Ok(V::Bool(false));
        }
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__DUE_ELSEWHERE), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_MILESTONE), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__PERIOD_ONLY), "search", &[v_line.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__PERIOD_WITH_A_PREGNANCY), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__PREG_WORD), "search", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__PREG_SOFT), "search", &[v_line.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__OTHER_SUBJECT), "search", &[v_line.clone()], &[])?))));
}
static SIG__asks_when_due: rt::Sig = rt::Sig { name: "_asks_when_due", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// A date as a person says it: "7 February", with the year only when it is not this one.
pub fn _the_day(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_date = a[0].clone();
    let mut v_today = a[1].clone();
    let mut v_said = V::Undef;
    v_said = { let mut s15 = String::new(); rt::push_str(&mut s15, &rt::getattr(&v_date, "day")?); s15.push_str(" "); rt::push_str(&mut s15, &rt::method(&v_date, "strftime", &[rt::k(K + 11 /* %B */).clone()], &[])?); V::from(s15) };
    return Ok(if rt::eq(&rt::getattr(&v_date, "year")?, &rt::getattr(&v_today, "year")?) { v_said.clone() } else { { let mut s16 = String::new(); rt::push_str(&mut s16, &v_said); s16.push_str(" "); rt::push_str(&mut s16, &rt::getattr(&v_date, "year")?); V::from(s16) } });
}
static SIG__the_day: rt::Sig = rt::Sig { name: "_the_day", params: &["date", "today"], positional: 2, vararg: false, kwarg: false };

/// The day the line names, or None. A last period is always in the past, so a date still to
/// come in this year is last year's: "my last period was 3 may" said in November is 3 May.
pub fn _the_date_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_today = a[1].clone();
    let mut v_match = V::Undef;
    let mut v_day = V::Undef;
    let mut v_month = V::Undef;
    let mut v_date = V::Undef;
    'l18: for x17 in rt::iter(&rt::method(&rt::g(n::G__DAY_THEN_MONTH), "finditer", &[v_line.clone()], &[])?)? {
        v_match = x17;
        let p19_0 = rt::b(B::int, &[rt::method(&v_match, "group", &[V::Int(1)], &[])?], &[])?;
        let p19_1 = rt::get(&rt::g(n::G__MONTHS), &rt::lower(&rt::method(&v_match, "group", &[V::Int(2)], &[])?)?)?;
        v_day = p19_0;
        v_month = p19_1;
        if !rt::is_none(&v_month) {
            v_date = self::_the_date_in_this_year(&[v_today.clone(), v_month.clone(), v_day.clone()])?;
            if rt::truthy(&v_date) {
                return Ok(v_date.clone());
            }
        }
    }
    'l21: for x20 in rt::iter(&rt::method(&rt::g(n::G__MONTH_THEN_DAY), "finditer", &[v_line.clone()], &[])?)? {
        v_match = x20;
        let p22_0 = rt::get(&rt::g(n::G__MONTHS), &rt::lower(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?)?;
        let p22_1 = rt::b(B::int, &[rt::method(&v_match, "group", &[V::Int(2)], &[])?], &[])?;
        v_month = p22_0;
        v_day = p22_1;
        if !rt::is_none(&v_month) {
            v_date = self::_the_date_in_this_year(&[v_today.clone(), v_month.clone(), v_day.clone()])?;
            if rt::truthy(&v_date) {
                return Ok(v_date.clone());
            }
        }
    }
    return Ok(V::None);
}
static SIG__the_date_named: rt::Sig = rt::Sig { name: "_the_date_named", params: &["line", "today"], positional: 2, vararg: false, kwarg: false };

pub fn _the_date_in_this_year(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_today = a[0].clone();
    let mut v_month = a[1].clone();
    let mut v_day = a[2].clone();
    let mut v_year = V::Undef;
    let mut v_date = V::Undef;
    'l24: for x23 in rt::iter(&V::tuple(vec![rt::getattr(&v_today, "year")?, rt::sub(&rt::getattr(&v_today, "year")?, &V::Int(1))?]))? {
        v_year = x23;
        let r25: Result<(), rt::Exc> = 't25: {
            v_date = rt::tr!('t25, rt::b(B::datetime_date, &[v_year.clone(), v_month.clone(), v_day.clone()], &[]));
            Ok(())
        };
        if let Err(e25) = r25 {
            if e25.is(&[rt::Kind::ValueError]) {
                return Ok(V::None);
            } else
            {
            return Err(e25);
            }
        }
        if rt::le(&v_date, &rt::add(&v_today, &rt::b(B::datetime_timedelta, &[], &[("days", V::Int(3))])?)?)? {
            return Ok(v_date.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_date_in_this_year: rt::Sig = rt::Sig { name: "_the_date_in_this_year", params: &["today", "month", "day"], positional: 3, vararg: false, kwarg: false };

/// How many weeks along the line says the person is, or None.
pub fn _the_weeks_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_figure = V::Undef;
    let mut v_weeks = V::Undef;
    'l27: for x26 in rt::iter(&rt::method(&rt::g(n::G__WEEKS_NOW), "finditer", &[v_line.clone()], &[])?)? {
        v_match = x26;
        v_figure = { let o28 = rt::method(&v_match, "group", &[V::Int(1)], &[])?; if rt::truthy(&o28) { o28 } else { rt::method(&v_match, "group", &[V::Int(2)], &[])? } };
        if rt::truthy(&v_figure) {
            v_weeks = rt::b(B::int, &[v_figure.clone()], &[])?;
            if { let c29_0 = V::Int(1); let c29_1 = v_weeks.clone(); rt::le(&c29_0, &c29_1)? && { let c29_2 = V::Int(45); rt::le(&c29_1, &c29_2)? } } {
                return Ok(v_weeks.clone());
            }
        }
    }
    return Ok(V::None);
}
static SIG__the_weeks_named: rt::Sig = rt::Sig { name: "_the_weeks_named", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// When the baby is due: the date from the figures the line gives, else the rule and an ask.
///
/// A due date is 40 weeks - 280 days - from the first day of the last period, so a line that
/// gives that day gets the date worked out, and a line that gives how many weeks the person is
/// now gets the weeks that are left counted on from today. A line that gives neither gets the
/// rule itself and one question, because the bot cannot see a date the person has not said.
pub fn _preg_due_date(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_today = V::Undef;
    let mut v_weeks = V::Undef;
    let mut v_left = V::Undef;
    let mut v_date = V::Undef;
    let mut v_named = V::Undef;
    let mut v_said = V::Undef;
    let mut v_days = V::Undef;
    v_line = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::str(&{ let o30 = rt::get(&{ let o32 = v_understood.clone(); if rt::truthy(&o32) { o32 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o30) { o30 } else { rt::k(K + 4 /*  */).clone() } }))?], &[])?;
    v_today = rt::b(B::datetime_today, &[], &[])?;
    v_weeks = self::_the_weeks_named(&[v_line.clone()])?;
    if !rt::is_none(&v_weeks) {
        v_left = rt::sub(&V::Int(40), &v_weeks)?;
        if rt::lt(&v_left, &V::Int(0))? {
            return Ok({ let mut s33 = String::new(); s33.push_str("At "); rt::push_str(&mut s33, &v_weeks); s33.push_str(" weeks you are past the 40-week due date, so the date on your notes and your midwife are the ones to go by now. Most places offer an induction by 41 or 42 weeks, and she will talk you through what happens next - worth asking her at your next appointment rather than waiting."); V::from(s33) });
        }
        v_date = rt::add(&v_today, &rt::b(B::datetime_timedelta, &[], &[("days", rt::mul(&v_left, &V::Int(7))?)])?)?;
        return Ok({ let mut s34 = String::new(); s34.push_str("Week "); rt::push_str(&mut s34, &v_weeks); s34.push_str(" of 40 leaves "); rt::push_str(&mut s34, &v_left); s34.push_str(" weeks to go, which puts the due date at about "); rt::push_str(&mut s34, &self::_the_day(&[v_date.clone(), v_today.clone()])?); s34.push_str(". That is the 40-week count, but the dating scan at 11 to 14 weeks is the date the midwife goes by, so go by what is on the notes if the scan moved it."); V::from(s34) });
    }
    v_named = self::_the_date_named(&[v_line.clone(), v_today.clone()])?;
    if !rt::is_none(&v_named) {
        v_date = rt::add(&v_named, &rt::b(B::datetime_timedelta, &[], &[("days", V::Int(280))])?)?;
        v_said = { let mut s35 = String::new(); s35.push_str("Counted from the first day of the last period, "); rt::push_str(&mut s35, &self::_the_day(&[v_named.clone(), v_today.clone()])?); s35.push_str(", the due date is about "); rt::push_str(&mut s35, &self::_the_day(&[v_date.clone(), v_today.clone()])?); s35.push_str(" - 40 weeks, or 280 days, later. "); V::from(s35) };
        v_days = rt::getattr(&rt::sub(&v_today, &v_named)?, "days")?;
        if { let c36_0 = V::Int(0); let c36_1 = v_days.clone(); rt::le(&c36_0, &c36_1)? && { let c36_2 = V::Int(300); rt::le(&c36_1, &c36_2)? } } {
            return Ok(rt::add(&v_said, &{ let mut s37 = String::new(); s37.push_str("That makes you "); rt::push_str(&mut s37, &rt::floor_div(&v_days, &V::Int(7))?); s37.push_str(" weeks now. The dating scan at 11 to 14 weeks is the date the midwife goes by, so if it moved the date, the scan is the one that counts."); V::from(s37) })?);
        }
        return Ok(rt::add(&v_said, rt::k(K + 12))?);
    }
    return Ok(rt::g(n::G_CARD));
}
static SIG__preg_due_date: rt::Sig = rt::Sig { name: "_preg_due_date", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Dyeing in pregnancy, or while breastfeeding - two different questions.
///
/// The row keys both, and its one card opened on pregnancy: a mother asking about feeding was
/// told it was fine in pregnancy and to wait twelve weeks, which answers a question she did not
/// ask. The feeding answer is shorter and has no twelve-week line in it, so the line decides.
pub fn _preg_hair_dye(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    v_line = rt::add(&rt::add(rt::k(K + 9 /*   */), &rt::str(&{ let o38 = rt::get(&{ let o40 = v_understood.clone(); if rt::truthy(&o40) { o40 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o38) { o38 } else { rt::k(K + 4 /*  */).clone() } }))?, rt::k(K + 9 /*   */))?;
    if { let mut r41 = false;
    'g41: for x42 in rt::iter(&rt::g(n::G__FEEDING_WORDS))? {
    let v_word = x42;
    if (rt::contains(&v_line, &rt::add(&rt::add(rt::k(K + 9 /*   */), &v_word)?, rt::k(K + 9 /*   */))?)? || rt::contains(&v_line, &v_word)?) { r41 = true; break 'g41; }
    }
r41 } {
        return Ok(rt::k(K + 13).clone());
    }
    return Ok(rt::k(K + 14).clone());
}
static SIG__preg_hair_dye: rt::Sig = rt::Sig { name: "_preg_hair_dye", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _the_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::str(&{ let o43 = rt::get(&{ let o45 = v_understood.clone(); if rt::truthy(&o45) { o45 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o43) { o43 } else { rt::k(K + 4 /*  */).clone() } }))?], &[])?);
}
static SIG__the_line: rt::Sig = rt::Sig { name: "_the_line", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True for a question about how long the birth takes, and for nothing that reads like one.
pub fn _asks_a_birth_time(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_words = V::Undef;
    v_line = self::_the_line(&[v_understood.clone()])?;
    if (!rt::truthy(&v_line) || !rt::truthy(&rt::method(&rt::g(n::G__TIME_ASK), "search", &[v_line.clone()], &[])?) || !rt::truthy(&rt::method(&rt::g(n::G__BIRTH_WORD), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__AFTER_THE_BIRTH), "search", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_words = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 15 /* [a-z']+ */).clone(), rt::lower(&v_line)?], &[])?], &[])?;
    return Ok(V::Bool(!rt::meets(&v_words, &rt::b(B::set, &[rt::g(n::G__NOT_THE_BIRTH)], &[])?)?));
}
static SIG__asks_a_birth_time: rt::Sig = rt::Sig { name: "_asks_a_birth_time", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True for "when do I pack the bag", so a labour question about going in does not get it.
pub fn _asks_about_the_bag(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_line = V::Undef;
    v_line = self::_the_line(&[v_understood.clone()])?;
    if (!rt::truthy(&v_line) || !rt::truthy(&rt::method(&rt::g(n::G__TIME_ASK), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 16 /* \\bpack\\b|\\bpacked\\b|\\bpacking\\b */).clone(), v_line.clone(), V::Int(2)], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 17 /* \\bhospital\\b|\\bmaternity\\b|\\bbag for\\b|\\bdelivery\\b */).clone(), v_line.clone(), V::Int(2)], &[])?)));
}
static SIG__asks_about_the_bag: rt::Sig = rt::Sig { name: "_asks_about_the_bag", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// How long a labour lasts: the figure people ask for, and what "early labour" really means.
///
/// Three questions hide behind the same words, and each has its own figure: the whole labour,
/// one contraction, and the stay in hospital afterwards. "how long do contractions last" was
/// answered with the 8 to 18 hours of a labour, which is a different question.
pub fn _preg_labour_length(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    v_line = self::_the_line(&[v_understood.clone()])?;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 18).clone(), v_line.clone(), V::Int(2)], &[])?) {
        return Ok(rt::k(K + 19).clone());
    }
    if (rt::truthy(&rt::b(B::re_search, &[rt::k(K + 20 /* \\bcontractions?\\b */).clone(), v_line.clone(), V::Int(2)], &[])?) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 21 /* \\blabour\\b|\\blabor\\b|\\bthe birth\\b|\\bgiv(?:e|ing) birth\\b */).clone(), v_line.clone(), V::Int(2)], &[])?)) {
        return Ok(rt::k(K + 22).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 23).clone(), v_line.clone(), V::Int(2)], &[])?) {
        return Ok(rt::k(K + 24).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 25).clone(), v_line.clone(), V::Int(2)], &[])?) {
        if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 26 /* \\bfirst\\b|\\b1st\\b */).clone(), v_line.clone(), V::Int(2)], &[])?) {
            return Ok(rt::k(K + 27).clone());
        }
        if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 28 /* \\bthird\\b|\\b3rd\\b|\\bplacenta\\b|\\bskin to skin\\b */).clone(), v_line.clone(), V::Int(2)], &[])?) {
            return Ok(rt::k(K + 29).clone());
        }
        return Ok(rt::k(K + 30).clone());
    }
    if (rt::truthy(&rt::b(B::re_search, &[rt::k(K + 31 /* \\bwaters?\\b */).clone(), v_line.clone(), V::Int(2)], &[])?) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 32 /* \\bbreak|broke|broken|gone|went|went off\\b */).clone(), v_line.clone(), V::Int(2)], &[])?)) {
        return Ok(rt::k(K + 33).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__SECOND_BIRTH), "search", &[v_line.clone()], &[])?) {
        return Ok(rt::k(K + 34).clone());
    }
    return Ok(rt::k(K + 35).clone());
}
static SIG__preg_labour_length: rt::Sig = rt::Sig { name: "_preg_labour_length", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// When the hospital bag gets packed, and what goes in it - the ask decides which.
pub fn _preg_bag(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_when = V::Undef;
    v_line = self::_the_line(&[v_understood.clone()])?;
    v_when = rt::k(K + 36).clone();
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 37).clone(), v_line.clone(), V::Int(2)], &[])?) {
        return Ok(rt::k(K + 38).clone());
    }
    return Ok(v_when.clone());
}
static SIG__preg_bag: rt::Sig = rt::Sig { name: "_preg_bag", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Whether the line itself says the person is pregnant, used as an entry guard.
///
/// The key holds the symptoms, so without this the row took every headache, every ibuprofen
/// question and a dog's bad leg: "is ibuprofen bad for my kidneys" was answered about
/// pre-eclampsia.
pub fn _said_pregnant(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::join(rt::k(K + 9 /*   */), { let mut l46: Vec<V> = Vec::new();
    for x47 in rt::iter(rt::k(K + 39))? {
    let v_key = x47;
    l46.push(rt::str(&{ let o48 = rt::get(&{ let o50 = v_understood.clone(); if rt::truthy(&o50) { o50 } else { V::dict(rt::Dict::default()) } }, &v_key)?; if rt::truthy(&o48) { o48 } else { rt::k(K + 4 /*  */).clone() } }));
    }
l46 })?)?;
    if rt::truthy(&rt::method(&rt::g(n::G__PREG_DENIED), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__PREG_SAID), "search", &[v_said.clone()], &[])?)));
}
static SIG__said_pregnant: rt::Sig = rt::Sig { name: "_said_pregnant", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The term the line names, defined; the longest name first so "birth plan" beats "birth".
pub fn _a_birth_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_reading = V::Undef;
    let mut v_said = V::Undef;
    let mut v_word = V::Undef;
    let mut v_reply = V::Undef;
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_said = rt::add(&rt::add(rt::k(K + 9 /*   */), &rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o53 = rt::get(&v_reading, rt::k(K + 41 /* plain */))?; if rt::truthy(&o53) { o53 } else { { let o52 = rt::get(&v_reading, rt::k(K + 40 /* text */))?; if rt::truthy(&o52) { o52 } else { rt::k(K + 4 /*  */).clone() } } } }))?)?], &[])?)?, rt::k(K + 9 /*   */))?;
    if rt::truthy(&rt::method(&rt::g(n::G__NOT_A_BIRTH_LINE), "search", &[v_said.clone()], &[])?) {
        return Ok(V::None);
    }
    'l55: for x54 in rt::iter(&rt::g(n::G__BIRTH_WORD_NAMES))? {
        let w56 = x54;
        let u56 = rt::unpack(&w56, 2)?;
        v_word = u56[0].clone();
        v_reply = u56[1].clone();
        if !rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 42 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 43 /* s?\\b */))?, v_said.clone()], &[])?) {
            continue 'l55;
        }
        if (rt::contains(&rt::g(n::G__AMBIGUOUS), &v_word)? && !rt::truthy(&rt::method(&rt::g(n::G__A_BIRTH_LINE), "search", &[v_said.clone()], &[])?)) {
            continue 'l55;
        }
        return Ok(v_reply.clone());
    }
    return Ok(V::None);
}
static SIG__a_birth_word: rt::Sig = rt::Sig { name: "_a_birth_word", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The contraction of labour, when the line has a birth in it, or asks about the timing.
pub fn _a_labour_contraction(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_reading = V::Undef;
    let mut v_said = V::Undef;
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_said = rt::str(&{ let o59 = rt::get(&v_reading, rt::k(K + 41 /* plain */))?; if rt::truthy(&o59) { o59 } else { { let o58 = rt::get(&v_reading, rt::k(K + 40 /* text */))?; if rt::truthy(&o58) { o58 } else { rt::k(K + 4 /*  */).clone() } } } });
    if rt::truthy(&rt::method(&rt::g(n::G__WHEN_TO_CALL), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::g(n::G__HOW_FAR_APART));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__DO_THEY_HURT), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::g(n::G__THEY_HURT));
    }
    if !rt::truthy(&rt::method(&rt::g(n::G__A_BIRTH_LINE), "search", &[v_said.clone()], &[])?) {
        return Ok(V::None);
    }
    return Ok(rt::k(K + 44).clone());
}
static SIG__a_labour_contraction: rt::Sig = rt::Sig { name: "_a_labour_contraction", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 45).clone());
    rt::gset(n::G__a_late_that_is_not_a_period, rt::def(&SIG__a_late_that_is_not_a_period, vec![], self::_a_late_that_is_not_a_period));
    rt::gset(n::G_PREGNANT, rt::k(K + 46).clone());
    rt::gset(n::G_PREGNANT_MOVEMENT, rt::k(K + 47).clone());
    rt::gset(n::G_NOT_FOOD, rt::k(K + 48).clone());
    rt::gset(n::G_LIST, rt::k(K + 49).clone());
    rt::gset(n::G_PREG_WORRY_FOODS, rt::k(K + 50).clone());
    rt::gset(n::G_DRINKS_WITH_THEIR_OWN_ANSWER, rt::k(K + 51).clone());
    rt::gset(n::G_PREG_ANY_FOOD, rt::k(K + 52).clone());
    rt::gset(n::G__preg_food, rt::def(&SIG__preg_food, vec![], self::_preg_food));
    rt::gset(n::G_AM_I, rt::k(K + 53).clone());
    rt::gset(n::G_WHEN, rt::k(K + 54).clone());
    rt::gset(n::G_TEST_WORDS, rt::k(K + 55).clone());
    rt::gset(n::G_PREGNANT_ALREADY, rt::k(K + 56).clone());
    rt::gset(n::G_CYCLE_SHAPE, rt::k(K + 57).clone());
    rt::gset(n::G_FERTILITY, rt::k(K + 58).clone());
    rt::gset(n::G_NOT_A_TEST, rt::k(K + 59).clone());
    rt::gset(n::G_TEST_REPLY, rt::k(K + 60).clone());
    rt::gset(n::G_POSITIVE_REPLY, rt::k(K + 61).clone());
    rt::gset(n::G_NEGATIVE_REPLY, rt::k(K + 62).clone());
    rt::gset(n::G_EARLY_REPLY, rt::k(K + 63).clone());
    rt::gset(n::G_CYCLE_REPLY, rt::k(K + 64).clone());
    rt::gset(n::G_LATE_REPLY, rt::k(K + 65).clone());
    rt::gset(n::G__FEEDING_WORDS, rt::k(K + 66).clone());
    rt::gset(n::G__DUE_SHAPE, rt::pattern(rt::k(K + 67), &V::Int(2))?);
    rt::gset(n::G__PREG_WORD, rt::pattern(rt::k(K + 68), &V::Int(2))?);
    rt::gset(n::G__PREG_SOFT, rt::pattern(rt::k(K + 69), &V::Int(2))?);
    rt::gset(n::G__OTHER_SUBJECT, rt::pattern(rt::k(K + 70), &V::Int(2))?);
    rt::gset(n::G__DUE_ELSEWHERE, rt::pattern(rt::k(K + 71), &V::Int(2))?);
    rt::gset(n::G__A_MILESTONE, rt::pattern(rt::k(K + 72), &V::Int(2))?);
    rt::gset(n::G__PERIOD_ONLY, rt::pattern(rt::k(K + 73 /* \\bperiods?\\b */), &V::Int(2))?);
    rt::gset(n::G__PERIOD_WITH_A_PREGNANCY, rt::pattern(rt::k(K + 74), &V::Int(2))?);
    rt::gset(n::G__MONTHS, rt::k(K + 75).clone());
    rt::gset(n::G__DAY_THEN_MONTH, rt::pattern(rt::k(K + 76 /* \\b(\\d{1,2})(?:st|nd|rd|th)?\\s+(?:of\\s+)?([a-z]{3,9})\\b */), &V::Int(2))?);
    rt::gset(n::G__MONTH_THEN_DAY, rt::pattern(rt::k(K + 77 /* \\b([a-z]{3,9})\\s+(?:the\\s+)?(\\d{1,2})(?:st|nd|rd|th)?\\b */), &V::Int(2))?);
    rt::gset(n::G__A_PREGNANCY, rt::pattern(rt::k(K + 78), &V::Int(2))?);
    rt::gset(n::G__MY_OWN, rt::pattern(rt::k(K + 79 /* \\b(?:am i|i am|i'?m|im|my|me|we|us|our)\\b */), &V::Int(2))?);
    rt::gset(n::G__ASKS_WEEKS, rt::pattern(rt::k(K + 80), &V::Int(2))?);
    rt::gset(n::G__WEEKS_NOW, rt::pattern(rt::k(K + 81), &V::Int(2))?);
    rt::gset(n::G__SHORT_ASK, rt::pattern(rt::k(K + 82 /* \\bdue date\\b|\\bhow far along\\b */), &V::Int(2))?);
    rt::gset(n::G__ASKED, rt::pattern(rt::k(K + 83), &V::Int(2))?);
    rt::gset(n::G__GIVES_THE_DAY, rt::pattern(rt::k(K + 84 /* \\b(?:last period|period started|lmp|first day)\\b */), &V::Int(2))?);
    rt::gset(n::G__A_MONTH, rt::pattern(rt::k(K + 85), &V::Int(2))?);
    rt::gset(n::G__gives_a_month, rt::def(&SIG__gives_a_month, vec![], self::_gives_a_month));
    rt::gset(n::G__asks_when_due, rt::def(&SIG__asks_when_due, vec![], self::_asks_when_due));
    rt::gset(n::G__the_day, rt::def(&SIG__the_day, vec![], self::_the_day));
    rt::gset(n::G__the_date_named, rt::def(&SIG__the_date_named, vec![], self::_the_date_named));
    rt::gset(n::G__the_date_in_this_year, rt::def(&SIG__the_date_in_this_year, vec![], self::_the_date_in_this_year));
    rt::gset(n::G__the_weeks_named, rt::def(&SIG__the_weeks_named, vec![], self::_the_weeks_named));
    rt::gset(n::G_CARD, rt::k(K + 86).clone());
    rt::gset(n::G__preg_due_date, rt::def(&SIG__preg_due_date, vec![], self::_preg_due_date));
    rt::gset(n::G__preg_hair_dye, rt::def(&SIG__preg_hair_dye, vec![], self::_preg_hair_dye));
    rt::gset(n::G__TIME_ASK, rt::pattern(rt::k(K + 87), &V::Int(2))?);
    rt::gset(n::G__BIRTH_WORD, rt::pattern(rt::k(K + 88), &V::Int(2))?);
    rt::gset(n::G__NOT_THE_BIRTH, rt::k(K + 89).clone());
    rt::gset(n::G__SECOND_BIRTH, rt::pattern(rt::k(K + 90), &V::Int(2))?);
    rt::gset(n::G__AFTER_THE_BIRTH, rt::pattern(rt::k(K + 91), &V::Int(2))?);
    rt::gset(n::G__the_line, rt::def(&SIG__the_line, vec![], self::_the_line));
    rt::gset(n::G__asks_a_birth_time, rt::def(&SIG__asks_a_birth_time, vec![], self::_asks_a_birth_time));
    rt::gset(n::G__asks_about_the_bag, rt::def(&SIG__asks_about_the_bag, vec![], self::_asks_about_the_bag));
    rt::gset(n::G__preg_labour_length, rt::def(&SIG__preg_labour_length, vec![], self::_preg_labour_length));
    rt::gset(n::G__preg_bag, rt::def(&SIG__preg_bag, vec![], self::_preg_bag));
    rt::gset(n::G__PREG_SAID, rt::pattern(rt::k(K + 92), &V::Int(0))?);
    rt::gset(n::G__PREG_DENIED, rt::pattern(rt::k(K + 93), &V::Int(0))?);
    rt::gset(n::G_HEAD_PREGNANCY_REPLY, rt::k(K + 94).clone());
    rt::gset(n::G__said_pregnant, rt::def(&SIG__said_pregnant, vec![], self::_said_pregnant));
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_ENTRIES, V::list({ let mut i60: Vec<V> = Vec::new();
i60.push(crate::knowledge::lookup::entry(&[rt::k(K + 95 /* preg-soft-cheese */).clone(), V::tuple(vec![rt::k(K + 96).clone(), rt::g_checked(n::G_PREGNANT, "PREGNANT")?]), rt::k(K + 97).clone(), rt::g_checked(n::G_NOT_FOOD, "NOT_FOOD")?, V::Int(2), rt::k(K + 98).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i60.push(crate::knowledge::lookup::entry(&[rt::k(K + 99 /* preg-cheese-list */).clone(), V::tuple(vec![rt::k(K + 100).clone(), rt::g_checked(n::G_PREGNANT, "PREGNANT")?]), rt::k(K + 101).clone(), rt::g_checked(n::G_NOT_FOOD, "NOT_FOOD")?, V::Int(2), rt::k(K + 102).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i60.push(crate::knowledge::lookup::entry(&[rt::k(K + 103 /* preg-feta-halloumi */).clone(), V::tuple(vec![rt::k(K + 104).clone(), rt::g_checked(n::G_PREGNANT, "PREGNANT")?]), rt::k(K + 105).clone(), rt::g_checked(n::G_NOT_FOOD, "NOT_FOOD")?, V::Int(2), rt::k(K + 106).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i60.push(crate::knowledge::lookup::entry(&[rt::k(K + 107 /* preg-raw-milk */).clone(), V::tuple(vec![rt::k(K + 108).clone(), rt::g_checked(n::G_PREGNANT, "PREGNANT")?]), rt::k(K + 109).clone(), rt::g_checked(n::G_NOT_FOOD, "NOT_FOOD")?, V::Int(2), rt::k(K + 110).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i60.push(crate::knowledge::lookup::entry(&[rt::k(K + 111 /* preg-pate-liver */).clone(), V::tuple(vec![rt::k(K + 112).clone(), rt::g_checked(n::G_PREGNANT, "PREGNANT")?]), rt::k(K + 113).clone(), rt::g_checked(n::G_NOT_FOOD, "NOT_FOOD")?, V::Int(2), rt::k(K + 114).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i60.push(crate::knowledge::lookup::entry(&[rt::k(K + 115 /* preg-raw-meat */).clone(), V::tuple(vec![rt::k(K + 116).clone(), rt::g_checked(n::G_PREGNANT, "PREGNANT")?]), rt::k(K + 117).clone(), rt::g_checked(n::G_NOT_FOOD, "NOT_FOOD")?, V::Int(2), rt::k(K + 106).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i60.push(crate::knowledge::lookup::entry(&[rt::k(K + 118 /* preg-raw-fish */).clone(), V::tuple(vec![rt::k(K + 119).clone(), rt::g_checked(n::G_PREGNANT, "PREGNANT")?]), rt::k(K + 120).clone(), rt::g_checked(n::G_NOT_FOOD, "NOT_FOOD")?, V::Int(2), rt::k(K + 106).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i60.push(crate::knowledge::lookup::entry(&[rt::k(K + 121 /* preg-big-fish */).clone(), V::tuple(vec![rt::k(K + 122).clone(), rt::g_checked(n::G_PREGNANT, "PREGNANT")?]), rt::k(K + 123).clone(), rt::g_checked(n::G_NOT_FOOD, "NOT_FOOD")?, V::Int(2), rt::k(K + 124).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i60.push(crate::knowledge::lookup::entry(&[rt::k(K + 125 /* preg-peanuts */).clone(), V::tuple(vec![rt::k(K + 126).clone(), rt::g_checked(n::G_PREGNANT, "PREGNANT")?]), rt::k(K + 127).clone(), rt::g_checked(n::G_NOT_FOOD, "NOT_FOOD")?, V::Int(2), rt::k(K + 106).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i60.push(crate::knowledge::lookup::entry(&[rt::k(K + 128 /* preg-herbal */).clone(), V::tuple(vec![rt::k(K + 129).clone(), rt::g_checked(n::G_PREGNANT, "PREGNANT")?]), rt::k(K + 130).clone(), rt::g_checked(n::G_NOT_FOOD, "NOT_FOOD")?, V::Int(2), rt::k(K + 131).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i60.push(crate::knowledge::lookup::entry(&[rt::k(K + 132 /* preg-listeria */).clone(), V::tuple(vec![rt::k(K + 133).clone(), rt::g_checked(n::G_PREGNANT, "PREGNANT")?]), rt::k(K + 134).clone(), rt::g_checked(n::G_NOT_FOOD, "NOT_FOOD")?, V::Int(2), rt::k(K + 135).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i60.push(crate::knowledge::lookup::entry(&[rt::k(K + 136 /* preg-what-can-i-eat */).clone(), V::tuple(vec![rt::k(K + 137).clone(), rt::g_checked(n::G_PREGNANT, "PREGNANT")?]), rt::g_checked(n::G_LIST, "LIST")?, rt::g_checked(n::G_NOT_FOOD, "NOT_FOOD")?, V::Int(0), rt::k(K + 138).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i60.push(crate::knowledge::lookup::entry(&[rt::k(K + 139 /* preg-hot-bath */).clone(), V::tuple(vec![rt::k(K + 140).clone(), rt::g_checked(n::G_PREGNANT, "PREGNANT")?]), rt::k(K + 141).clone(), rt::add(&rt::g_checked(n::G_NOT_FOOD, "NOT_FOOD")?, rt::k(K + 142))?, V::Int(2), rt::k(K + 143).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i60.push(crate::knowledge::lookup::entry(&[rt::k(K + 144 /* preg-flying */).clone(), V::tuple(vec![rt::k(K + 145).clone(), rt::g_checked(n::G_PREGNANT, "PREGNANT")?]), rt::k(K + 146).clone(), rt::add(&V::tuple({ let mut l61: Vec<V> = Vec::new();
    for x62 in rt::iter(&rt::g_checked(n::G_NOT_FOOD, "NOT_FOOD")?)? {
    let v_w = x62;
    if !!rt::contains(rt::k(K + 147), &v_w)? { continue; }
    l61.push(v_w.clone());
    }
l61 }), rt::k(K + 148))?, V::Int(2), rt::k(K + 149).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i60.push(crate::knowledge::lookup::entry(&[rt::k(K + 150 /* preg-hair-dye */).clone(), V::tuple(vec![rt::k(K + 151).clone(), rt::add(&rt::g_checked(n::G_PREGNANT, "PREGNANT")?, rt::k(K + 152))?]), rt::g(n::G__preg_hair_dye), rt::add(&V::tuple({ let mut l63: Vec<V> = Vec::new();
    for x64 in rt::iter(&rt::g_checked(n::G_NOT_FOOD, "NOT_FOOD")?)? {
    let v_w = x64;
    if !!rt::contains(rt::k(K + 153), &v_w)? { continue; }
    l63.push(v_w.clone());
    }
l63 }), rt::k(K + 154))?, V::Int(2), rt::k(K + 155).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i60.push(crate::knowledge::lookup::entry(&[rt::k(K + 156 /* preg-exercise */).clone(), V::tuple(vec![rt::g_checked(n::G_PREGNANT_MOVEMENT, "PREGNANT_MOVEMENT")?, rt::g_checked(n::G_PREGNANT, "PREGNANT")?]), rt::k(K + 157).clone(), rt::k(K + 158).clone(), V::Int(2), rt::k(K + 159).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i60.push(crate::knowledge::lookup::entry(&[rt::k(K + 160 /* preg-headache */).clone(), rt::k(K + 161).clone(), rt::g_checked(n::G_HEAD_PREGNANCY_REPLY, "HEAD_PREGNANCY_REPLY")?, rt::k(K + 162).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__said_pregnant), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i60.push(crate::knowledge::lookup::entry(&[rt::k(K + 163 /* preg-any-food */).clone(), V::tuple(vec![rt::add(&V::tuple({ let mut l65: Vec<V> = Vec::new();
    for x66 in rt::iter(&rt::g_checked(n::G_PREG_WORRY_FOODS, "PREG_WORRY_FOODS")?)? {
    let u67 = rt::unpack(&x66, 2)?;
    let v_names = u67[0].clone();
    let v__ = u67[1].clone();
    for x68 in rt::iter(&v_names)? {
    let v_name = x68;
    l65.push(v_name.clone());
    }
    }
l65 }), rt::k(K + 164))?, rt::g_checked(n::G_PREGNANT, "PREGNANT")?]), rt::g(n::G__preg_food), rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_NOT_FOOD, "NOT_FOOD")?, &rt::g_checked(n::G_PREGNANT_MOVEMENT, "PREGNANT_MOVEMENT")?)?, rt::k(K + 165))?, &rt::g_checked(n::G_DRINKS_WITH_THEIR_OWN_ANSWER, "DRINKS_WITH_THEIR_OWN_ANSWER")?)?, rt::k(K + 166))?, V::Int(1), rt::k(K + 167).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i60.push(crate::knowledge::lookup::entry(&[rt::k(K + 168 /* preg-milk */).clone(), rt::k(K + 169).clone(), rt::k(K + 170).clone(), rt::k(K + 171).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__said_pregnant), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i60.push(crate::knowledge::lookup::entry(&[rt::k(K + 172 /* preg-am-i */).clone(), V::tuple(vec![rt::k(K + 173).clone(), rt::add(&rt::add(&rt::g_checked(n::G_AM_I, "AM_I")?, &rt::g_checked(n::G_TEST_WORDS, "TEST_WORDS")?)?, &rt::g_checked(n::G_WHEN, "WHEN")?)?]), rt::g_checked(n::G_TEST_REPLY, "TEST_REPLY")?, rt::add(&rt::add(&rt::add(&rt::add(&V::tuple({ let mut l69: Vec<V> = Vec::new();
    for x70 in rt::iter(&rt::g_checked(n::G_NOT_FOOD, "NOT_FOOD")?)? {
    let v_w = x70;
    if !!rt::contains(rt::k(K + 174), &v_w)? { continue; }
    l69.push(v_w.clone());
    }
l69 }), &rt::g_checked(n::G_NOT_A_TEST, "NOT_A_TEST")?)?, &rt::g_checked(n::G_PREGNANT_ALREADY, "PREGNANT_ALREADY")?)?, &rt::g_checked(n::G_FERTILITY, "FERTILITY")?)?, rt::k(K + 175))?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i60.push(crate::knowledge::lookup::entry(&[rt::k(K + 176 /* preg-two-lines */).clone(), rt::k(K + 177).clone(), rt::g_checked(n::G_POSITIVE_REPLY, "POSITIVE_REPLY")?, rt::add(&rt::g_checked(n::G_NOT_A_TEST, "NOT_A_TEST")?, rt::k(K + 178))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i60.push(crate::knowledge::lookup::entry(&[rt::k(K + 179 /* preg-test-positive */).clone(), V::tuple(vec![rt::k(K + 180).clone(), rt::g_checked(n::G_TEST_WORDS, "TEST_WORDS")?]), rt::g_checked(n::G_POSITIVE_REPLY, "POSITIVE_REPLY")?, rt::add(&rt::g_checked(n::G_NOT_A_TEST, "NOT_A_TEST")?, rt::k(K + 178))?, V::Int(2), rt::k(K + 181).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i60.push(crate::knowledge::lookup::entry(&[rt::k(K + 182 /* preg-test-negative */).clone(), V::tuple(vec![rt::k(K + 183).clone(), rt::g_checked(n::G_TEST_WORDS, "TEST_WORDS")?]), rt::g_checked(n::G_NEGATIVE_REPLY, "NEGATIVE_REPLY")?, rt::add(&rt::g_checked(n::G_NOT_A_TEST, "NOT_A_TEST")?, rt::k(K + 184))?, V::Int(2), rt::k(K + 185).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i60.push(crate::knowledge::lookup::entry(&[rt::k(K + 186 /* preg-late-period */).clone(), V::tuple(vec![rt::g_checked(n::G_WHEN, "WHEN")?, rt::k(K + 187).clone()]), rt::g_checked(n::G_LATE_REPLY, "LATE_REPLY")?, rt::add(rt::k(K + 188), &rt::g_checked(n::G_FERTILITY, "FERTILITY")?)?, V::Int(0), rt::k(K + 189).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_late_that_is_not_a_period), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i60.push(crate::knowledge::lookup::entry(&[rt::k(K + 190 /* preg-cycle-normal */).clone(), V::tuple(vec![rt::k(K + 191).clone(), rt::add(&rt::g_checked(n::G_CYCLE_SHAPE, "CYCLE_SHAPE")?, rt::k(K + 192))?]), rt::g_checked(n::G_CYCLE_REPLY, "CYCLE_REPLY")?, rt::add(&rt::add(&rt::g_checked(n::G_NOT_A_TEST, "NOT_A_TEST")?, &rt::g_checked(n::G_NOT_FOOD, "NOT_FOOD")?)?, rt::k(K + 193))?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_late_that_is_not_a_period), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i60.push(crate::knowledge::lookup::entry(&[rt::k(K + 194 /* preg-pms-days */).clone(), rt::k(K + 195).clone(), rt::k(K + 196).clone(), rt::add(&rt::add(&rt::g_checked(n::G_NOT_FOOD, "NOT_FOOD")?, &rt::g_checked(n::G_NOT_A_TEST, "NOT_A_TEST")?)?, rt::k(K + 197))?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i60.push(crate::knowledge::lookup::entry(&[rt::k(K + 198 /* preg-early-period */).clone(), rt::k(K + 199).clone(), rt::g_checked(n::G_EARLY_REPLY, "EARLY_REPLY")?, rt::add(&rt::add(&rt::g_checked(n::G_NOT_FOOD, "NOT_FOOD")?, &rt::g_checked(n::G_NOT_A_TEST, "NOT_A_TEST")?)?, rt::k(K + 200))?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i60.push(crate::knowledge::lookup::entry(&[rt::k(K + 201 /* preg-due-date */).clone(), rt::k(K + 202).clone(), rt::g(n::G__preg_due_date), rt::add(&rt::add(&rt::g_checked(n::G_NOT_FOOD, "NOT_FOOD")?, &rt::g_checked(n::G_NOT_A_TEST, "NOT_A_TEST")?)?, rt::k(K + 203))?, V::Int(4), rt::k(K + 204).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__asks_when_due), V::tuple(vec![rt::g(n::G__gives_a_month)]), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i60.push(crate::knowledge::lookup::entry(&[rt::k(K + 205 /* preg-labour-length */).clone(), rt::k(K + 206).clone(), rt::g(n::G__preg_labour_length), rt::g_checked(n::G__NOT_THE_BIRTH, "_NOT_THE_BIRTH")?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__asks_a_birth_time), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i60.push(crate::knowledge::lookup::entry(&[rt::k(K + 207 /* preg-hospital-bag */).clone(), rt::k(K + 208).clone(), rt::g(n::G__preg_bag), rt::k(K + 209).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__asks_about_the_bag), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?); i60 }));
    Ok(())
}

fn init_2() -> R<()> {
    rt::gset(n::G__BIRTH_WORDS, rt::k(K + 210).clone());
    rt::gset(n::G__BIRTH_WORD_KEY, V::tuple({ let mut l71: Vec<V> = Vec::new();
    for x72 in rt::iter(&rt::g_checked(n::G__BIRTH_WORDS, "_BIRTH_WORDS")?)? {
    let u73 = rt::unpack(&x72, 2)?;
    let v_words = u73[0].clone();
    let v__ = u73[1].clone();
    for x74 in rt::iter(&v_words)? {
    let v_word = x74;
    l71.push(v_word.clone());
    }
    }
l71 }));
    rt::gset(n::G__BIRTH_WORD_NAMES, rt::b(B::tuple, &[rt::b(B::sorted, &[rt::generator({ let mut l75: Vec<V> = Vec::new();
    for x76 in rt::iter(&rt::g_checked(n::G__BIRTH_WORDS, "_BIRTH_WORDS")?)? {
    let u77 = rt::unpack(&x76, 2)?;
    let v_words = u77[0].clone();
    let v_reply = u77[1].clone();
    for x78 in rt::iter(&v_words)? {
    let v_word = x78;
    l75.push(V::tuple(vec![v_word.clone(), v_reply.clone()]));
    }
    }
l75 })], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["pair"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_pair = a[0].clone();
    Ok(V::int(rt::len(&rt::index(&v_pair, &V::Int(0))?)?))
}) }), ("reverse", V::Bool(true))])?], &[])?);
    rt::gset(n::G__BIRTH_ASK, rt::k(K + 211).clone());
    rt::gset(n::G__AMBIGUOUS, rt::b(B::frozenset, &[rt::k(K + 212).clone()], &[])?);
    rt::gset(n::G__NOT_A_BIRTH_LINE, rt::pattern(rt::k(K + 213), &V::Int(2))?);
    rt::gset(n::G__a_birth_word, rt::def(&SIG__a_birth_word, vec![], self::_a_birth_word));
    rt::gset(n::G__A_BIRTH_LINE, rt::pattern(rt::k(K + 214), &V::Int(2))?);
    rt::gset(n::G__WHEN_TO_CALL, rt::pattern(rt::k(K + 215), &V::Int(2))?);
    rt::gset(n::G__DO_THEY_HURT, rt::pattern(rt::k(K + 216 /* \\b(?:hurt|hurts|painful|pain|supposed to)\\b */), &V::Int(2))?);
    rt::gset(n::G__HOW_FAR_APART, rt::k(K + 217).clone());
    rt::gset(n::G__THEY_HURT, rt::k(K + 218).clone());
    rt::gset(n::G__a_labour_contraction, rt::def(&SIG__a_labour_contraction, vec![], self::_a_labour_contraction));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 219 /* birth-words */).clone(), V::tuple(vec![rt::g_checked(n::G__BIRTH_WORD_KEY, "_BIRTH_WORD_KEY")?, rt::g_checked(n::G__BIRTH_ASK, "_BIRTH_ASK")?]), rt::g(n::G__a_birth_word), rt::k(K + 220).clone(), V::Int(1), rt::g_checked(n::G__BIRTH_ASK, "_BIRTH_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 221 /* a-contraction-has-a-birth-in-it */).clone(), V::tuple(vec![rt::k(K + 222).clone(), rt::add(&rt::g_checked(n::G__BIRTH_ASK, "_BIRTH_ASK")?, rt::k(K + 223))?]), rt::g(n::G__a_labour_contraction), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(3), rt::add(&rt::g_checked(n::G__BIRTH_ASK, "_BIRTH_ASK")?, rt::k(K + 224))?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__POSTNATAL_BLEED, rt::k(K + 225).clone());
    rt::gset(n::G__POSTNATAL_BIRTH, rt::k(K + 226).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 227 /* postnatal-bleeding */).clone(), V::tuple(vec![rt::g_checked(n::G__POSTNATAL_BLEED, "_POSTNATAL_BLEED")?, rt::g_checked(n::G__POSTNATAL_BIRTH, "_POSTNATAL_BIRTH")?]), rt::k(K + 228).clone(), rt::k(K + 229).clone(), V::Int(4), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    init_1()?;
    init_2()?;
    Ok(())
}
