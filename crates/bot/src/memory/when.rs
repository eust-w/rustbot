//! Generated from `bot/memory/when.py` by tools/py2rs.py.
//!
//! A "when ..." follow-up, answered from what the person already told us.
//!
//! People ask about their own dates with the thing itself and no time in the ask: "when am I
//! moving?", "when's my exam?", "when is it?". The line that stated it is in the conversation, and
//! it carries the date, so the answer is the date alone rather than the whole plan again.
//!
//!     i'm moving house in march            / when am i moving    -> In March.
//!     my exam is in june                   / when's my exam      -> In June.
//!     i have a dentist appointment on tuesday / when is it       -> On Tuesday.
//!
//! The helper answers only when the ask and an earlier line are about the same thing: a word in the
//! ask has to be in that line (in any of its forms, so "moving" finds "move"), and the line has to
//! carry a date. When a line carries two dates - "i'm going to japan in march and i've got a
//! dentist appointment on tuesday" - the date that belongs to the thing asked is the one just after
//! it. Everything else is left to the modules that know about it.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 397;
const K: u32 = 65559;

/// Where this module keeps its names.
pub mod n {
    pub const G_datetime: u32 = 31896;
    pub const G_re: u32 = 31897;
    pub const G_DAYS: u32 = 31898;
    pub const G_DETERMINERS: u32 = 31899;
    pub const G_FUTURE: u32 = 31900;
    pub const G_MONTHS: u32 = 31901;
    pub const G_a_date_put_right: u32 = 31902;
    pub const G_a_moved_time: u32 = 31903;
    pub const G_the_date_put_right: u32 = 31904;
    pub const G_content: u32 = 31905;
    pub const G_forms: u32 = 31906;
    pub const G_WHEN_ASK: u32 = 31907;
    pub const G_BARE_CALENDAR_ASK: u32 = 31908;
    pub const G_WHEN_SAID: u32 = 31909;
    pub const G_WORD: u32 = 31910;
    pub const G_CALENDAR_NOW: u32 = 31911;
    pub const G_ASK_THROWS: u32 = 31912;
    pub const G_WHAT_DAY_SAYS: u32 = 31913;
    pub const G_MONTH_NAMES: u32 = 31914;
    pub const G_SHORT_DATE: u32 = 31915;
    pub const G_BARE_DAY: u32 = 31916;
    pub const G_PAST_WHEN: u32 = 31917;
    pub const G_TRIP_WORDS: u32 = 31918;
    pub const G_TRIP_LINE: u32 = 31919;
    pub const G_TRIP_BOOKED: u32 = 31920;
    pub const G_BOOKING: u32 = 31921;
    pub const G_TRIP_BOOKED_ONLY_WITH_A_BOOKING: u32 = 31922;
    pub const G__is_a_trip_line: u32 = 31923;
    pub const G_POINTS_BACK: u32 = 31924;
    pub const G_BACK_TURNS: u32 = 31925;
    pub const G_EVENT_NAME: u32 = 31926;
    pub const G__names_that_event: u32 = 31927;
    pub const G_NOT_A_DATE_TO_GIVE: u32 = 31928;
    pub const G_THEIR_OWN_DEATH: u32 = 31929;
    pub const G_NO_DATE_YET: u32 = 31930;
    pub const G_NOT_A_DATE_ASK: u32 = 31931;
    pub const G_EVENT_WORD: u32 = 31932;
    pub const G_WANT_LINE: u32 = 31933;
    pub const G_PLAN_VERB_ASK: u32 = 31934;
    pub const G_asks_what_today_is: u32 = 31935;
    pub const G__more_than_one_day: u32 = 31936;
    pub const G_when_answer: u32 = 31937;
    pub const G_ASK_OPENER: u32 = 31938;
    pub const G__is_an_ask: u32 = 31939;
    pub const G__backs_off: u32 = 31940;
    pub const G__no_date_yet: u32 = 31941;
    pub const G__a_day_and_a_month: u32 = 31942;
    pub const G__points_back: u32 = 31943;
    pub const G_the_plan: u32 = 31944;
    pub const G__said_in_the_last_few_turns: u32 = 31945;
    pub const G__names_a_thing: u32 = 31946;
    pub const G_NOT_A_THING: u32 = 31947;
    pub const G__the_thing_before_the_date: u32 = 31948;
    pub const G_THE_MEAN_NOTE: u32 = 31949;
    pub const G_JOINED_TO_A_DATE: u32 = 31950;
    pub const G__the_line_put_right: u32 = 31951;
    pub const G__dated: u32 = 31952;
    pub const G_LEAD: u32 = 31953;
    pub const G__lead: u32 = 31954;
    pub const G__time_for: u32 = 31955;
    pub const G_MONTH_AFTER_THE_DAY: u32 = 31956;
    pub const G_A_THING_NAMED: u32 = 31957;
    pub const G__with_the_month_after: u32 = 31958;
    pub const G__names_a_thing_of_its_own: u32 = 31959;
    pub const G__a_doing_word: u32 = 31960;
    pub const G__plain: u32 = 31961;
    pub const G__put_right: u32 = 31962;
    pub const G_SAME_THING: u32 = 31963;
    pub const G__a_date_said: u32 = 31964;
    pub const G__same: u32 = 31965;
    pub const G__root: u32 = 31966;
    pub const G_NOT_A_PLURAL: u32 = 31967;
    pub const G__a_plural_stem: u32 = 31968;
    pub const G_ASKS_WHERE: u32 = 31969;
    pub const G_ASKS_WHEN: u32 = 31970;
    pub const G_ASKS_THE_MONTH: u32 = 31971;
    pub const G_ASKS_THE_DAY: u32 = 31972;
    pub const G_NO_PLACE: u32 = 31973;
    pub const G_A_VERB: u32 = 31974;
    pub const G_GOES_TO: u32 = 31975;
    pub const G_PLACE_PREP: u32 = 31976;
    pub const G_TRAILING_JOINER: u32 = 31977;
    pub const G_the_part_asked: u32 = 31978;
    pub const G__the_place: u32 = 31979;
    pub const G__a_name: u32 = 31980;
    pub const G__without_the_date: u32 = 31981;
    pub const G__names_a_place: u32 = 31982;
    pub const G__the_dates_in: u32 = 31983;
    pub const G__the_date_asked: u32 = 31984;
    pub const G_SAYS_IT_IS_COMING: u32 = 31985;
    pub const G_GOING_ON: u32 = 31986;
    pub const G_WAS_GOING_ON: u32 = 31987;
    pub const G_ALREADY_DONE_ASK: u32 = 31988;
    pub const G_SAYS_IT_AGAIN: u32 = 31989;
    pub const G_HOW_OFTEN: u32 = 31990;
    pub const G_already_answer: u32 = 31991;
    pub const G_AN_ASK_IN_THE_PAST: u32 = 31992;
    pub const G__has_happened: u32 = 31993;
    pub const G__was_sentence: u32 = 31994;
    pub const G__sentence: u32 = 31995;
    pub const G_AN_INTERVAL_AHEAD: u32 = 31996;
    pub const G_INTERVAL_JOINERS: u32 = 31997;
    pub const G__the_interval_it_means: u32 = 31998;
    pub const G__said_before_now: u32 = 31999;
    pub const G_UNTIL_A_LEARNING: u32 = 32000;
    pub const G_UNTIL_ASK: u32 = 32001;
    pub const G_AGO_ASK: u32 = 32002;
    pub const G_SAID_IN_THE_PAST: u32 = 32003;
    pub const G_NOT_IN_THE_PAST: u32 = 32004;
    pub const G__said_in_the_past: u32 = 32005;
    pub const G_UNTIL_COUNTDOWN: u32 = 32006;
    pub const G_UNTIL_NAMES_THE_EVENT: u32 = 32007;
    pub const G_BARE_UNIT_ASK: u32 = 32008;
    pub const G_A_LENGTH_IN_THE_LINE: u32 = 32009;
    pub const G_A_COUNT_TAIL: u32 = 32010;
    pub const G_A_TRIP_SAID: u32 = 32011;
    pub const G_A_GOING: u32 = 32012;
    pub const G_NOT_A_PLACE: u32 = 32013;
    pub const G__a_trip_is_named: u32 = 32014;
    pub const G__a_bare_unit_ask_wants_a_length: u32 = 32015;
    pub const G_until_ask_matches: u32 = 32016;
    pub const G_UNTIL_THROWS: u32 = 32017;
    pub const G_MONTH_NUMBER: u32 = 32018;
    pub const G_MONTH_NAME: u32 = 32019;
    pub const G_WEEKDAY_NUMBER: u32 = 32020;
    pub const G_WEEKDAY_NAME: u32 = 32021;
    pub const G__today: u32 = 32022;
    pub const G_until_answer: u32 = 32023;
    pub const G__the_date_it_means: u32 = 32024;
    pub const G__the_newest_date: u32 = 32025;
    pub const G__a_day_but_no_month: u32 = 32026;
    pub const G__the_month_in_play: u32 = 32027;
    pub const G_A_DATE_WORD: u32 = 32028;
    pub const G_DAY_NUMBER: u32 = 32029;
    pub const G_A_DATE_ITSELF: u32 = 32030;
    pub const G_FILLER: u32 = 32031;
    pub const G__a_day_number: u32 = 32032;
    pub const G__the_day: u32 = 32033;
    pub const G__this_month_or_next: u32 = 32034;
    pub const G__a_year_for: u32 = 32035;
    pub const G__days_in: u32 = 32036;
    pub const G__last_day: u32 = 32037;
    pub const G__add_months: u32 = 32038;
    pub const G__how_long: u32 = 32039;
    pub const G__how_long_ago: u32 = 32040;
    pub const G__a_day_in_the_past: u32 = 32041;
    pub const G__the_day_said: u32 = 32042;
    pub const G__DAY_NAMED: u32 = 32043;
    pub const G__MOVED: u32 = 32044;
    pub const G__PLAN_VERB: u32 = 32045;
    pub const G__POINTS_AT_IT: u32 = 32046;
    pub const G_a_plan_moved_to_a_day: u32 = 32047;
    pub const G_HOW_LONG_ASK: u32 = 32048;
    pub const G_NOT_A_LENGTH_ASK: u32 = 32049;
    pub const G_AGO_LENGTH: u32 = 32050;
    pub const G_LAST_LENGTH: u32 = 32051;
    pub const G_FOR_LENGTH: u32 = 32052;
    pub const G_WEEKDAY_SAID: u32 = 32053;
    pub const G_WEEKDAYS: u32 = 32054;
    pub const G_A_YEAR_SAID: u32 = 32055;
    pub const G_BEGAN: u32 = 32056;
    pub const G_ASKED_ABOUT_THE_THING: u32 = 32057;
    pub const G_NUMBER_WORDS: u32 = 32058;
    pub const G_A_UNIT_OF_TIME: u32 = 32059;
    pub const G_how_long_answer: u32 = 32060;
    pub const G_DAY_PUT_RIGHT: u32 = 32061;
    pub const G_A_DAY_FORM: u32 = 32062;
    pub const G__a_day_put_right: u32 = 32063;
    pub const G__the_lines_that_began: u32 = 32064;
    pub const G__names_it: u32 = 32065;
    pub const G__the_length_from: u32 = 32066;
    pub const G_memory_of_one: u32 = 32067;
    pub const G__a_count: u32 = 32068;
    pub const G__the_day_a_span_names: u32 = 32069;
    pub const G__the_day_a_weekday_names: u32 = 32070;
    pub const G__the_month_number: u32 = 32071;
    pub const G__the_month_back: u32 = 32072;
    pub const G__the_month_name: u32 = 32073;
    pub const G__a_day_said: u32 = 32074;
    pub const G__an_ordinal_end: u32 = 32075;
    pub const G_SPELLED_COUNT: u32 = 32076;
    pub const G__a_count_said: u32 = 32077;
    pub const G__a_length_in_words: u32 = 32078;
    pub const G__about: u32 = 32079;
    pub const G__tidy: u32 = 32080;
}


/// True when this line is about a journey, whether said by its verb or by what was booked.
pub fn _is_a_trip_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    if (rt::truthy(&rt::method(&rt::g(n::G_TRIP_LINE), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_TRIP_BOOKED), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_TRIP_BOOKED_ONLY_WITH_A_BOOKING), "search", &[v_said.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_BOOKING), "search", &[v_said.clone()], &[])?))));
}
static SIG__is_a_trip_line: rt::Sig = rt::Sig { name: "_is_a_trip_line", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// True when the line states, with `other`, the event the ask named with `word`.
pub fn _names_that_event(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_other = a[1].clone();
    let mut v_name = V::Undef;
    let mut v_says = V::Undef;
    'l2: for x1 in rt::iter(&rt::method(&rt::g(n::G_EVENT_NAME), "items", &[], &[])?)? {
        let w3 = x1;
        let u3 = rt::unpack(&w3, 2)?;
        v_name = u3[0].clone();
        v_says = u3[1].clone();
        if (rt::truthy(&self::_same(&[v_word.clone(), v_name.clone()])?) && { let mut r4 = false;
        'g4: for x5 in rt::iter(&v_says)? {
        let v_one = x5;
        if rt::truthy(&self::_same(&[v_one.clone(), v_other.clone()])?) { r4 = true; break 'g4; }
        }
r4 }) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__names_that_event: rt::Sig = rt::Sig { name: "_names_that_event", params: &["word", "other"], positional: 2, vararg: false, kwarg: false };

/// "What day is it", "what's the date", "what date is it today": the calendar now.
///
/// A question about today, not about anything the chat is on. The store reads an ask that names
/// a fact and leaves the value out as one about the thing being talked about, which is right for
/// "and my job?" and wrong here: in a chat about a new job the dress code for a first day
/// answered "what day is it", and in a chat about a bad week a sympathy line did. The date is
/// the answer, and the calendar is read where the calendar is read.
pub fn asks_what_today_is(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    v_line = rt::method(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o6 = v_text.clone(); if rt::truthy(&o6) { o6 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?, "rstrip", &[rt::k(K + 2 /* ?!.  */).clone()], &[])?;
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_CALENDAR_NOW), "match", &[v_line.clone()], &[])?)));
}
static SIG_asks_what_today_is: rt::Sig = rt::Sig { name: "asks_what_today_is", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the chat holds two different days, and neither of them is a day put right.
///
/// A correction is them telling us which day to use ("i start monday" / "actually i meant
/// tuesday"), so the two days are one answer and the newest is right. Two days about two things
/// are a choice the line has to make, and a line with no words of its own cannot make it.
pub fn _more_than_one_day(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_dated = V::Undef;
    v_dated = self::_dated(&[v_memory.clone()])?;
    if { let mut r7 = false;
    'g7: for x8 in rt::iter(&v_dated)? {
    let u9 = rt::unpack(&x8, 2)?;
    let v_said = u9[0].clone();
    let v_spans = u9[1].clone();
    if rt::truthy(&crate::memory::facts::a_date_put_right(&[v_said.clone()])?) { r7 = true; break 'g7; }
    }
r7 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::gt(&V::int(rt::len(&V::set({ let mut t10 = rt::Set::default();
    for x11 in rt::iter(&v_dated)? {
    let u12 = rt::unpack(&x11, 2)?;
    let v_said = u12[0].clone();
    let v_spans = u12[1].clone();
    if !rt::truthy(&v_spans) { continue; }
    let y10 = rt::index(&rt::index(&v_spans, &V::Int(-1))?, &V::Int(0))?;
    rt::set_put(&mut t10, y10)?;
    }
t10 }))?), &V::Int(1))?));
}
static SIG__more_than_one_day: rt::Sig = rt::Sig { name: "_more_than_one_day", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The date of the thing the line asks about, or None when no earlier line says it.
pub fn when_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_words = V::Undef;
    let mut v_dated = V::Undef;
    let mut v_joined = V::Undef;
    let mut v_said = V::Undef;
    let mut v_spans = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_trip = V::Undef;
    let mut v_said_before = V::Undef;
    let mut v_anchors = V::Undef;
    let mut v_put_right = V::Undef;
    let mut v_when = V::Undef;
    let mut v_said_date = V::Undef;
    let mut v_above = V::Undef;
    v_line = rt::str(&{ let o13 = v_text.clone(); if rt::truthy(&o13) { o13 } else { rt::k(K + 1 /*  */).clone() } });
    if rt::truthy(&rt::method(&rt::g(n::G_CALENDAR_NOW), "match", &[v_line.clone()], &[])?) {
        return Ok(V::None);
    }
    if (!rt::truthy(&rt::method(&rt::g(n::G_WHEN_ASK), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_WHEN_SAID), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_BARE_CALENDAR_ASK), "match", &[rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&v_line)?], &[])?], &[])?) {
        return Ok(V::None);
    }
    v_words = V::list({ let mut l14: Vec<V> = Vec::new();
    for x15 in rt::iter(&crate::memory::topics::content(&[v_line.clone()])?)? {
    let v_word = x15;
    if !(!rt::contains(&rt::g(n::G_ASK_THROWS), &v_word)? && !rt::contains(&rt::g(n::G_WHAT_DAY_SAYS), &v_word)?) { continue; }
    l14.push(v_word.clone());
    }
l14 });
    if rt::truthy(&rt::method(&rt::g(n::G_NOT_A_DATE_TO_GIVE), "search", &[v_line.clone()], &[])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&v_words) && rt::truthy(&self::_points_back(&[v_line.clone()])?)) {
        v_dated = self::_dated(&[v_memory.clone()])?;
        if (rt::truthy(&v_dated) && rt::truthy(&crate::memory::facts::a_date_put_right(&[rt::index(&rt::index(&v_dated, &V::Int(0))?, &V::Int(0))?])?) && rt::truthy(&self::_said_in_the_last_few_turns(&[v_memory.clone(), rt::index(&rt::index(&v_dated, &V::Int(0))?, &V::Int(0))?])?)) {
            v_joined = if rt::gt(&V::int(rt::len(&v_dated)?), &V::Int(1))? { self::_a_day_and_a_month(&[rt::index(&rt::index(&rt::index(&rt::index(&v_dated, &V::Int(0))?, &V::Int(1))?, &V::Int(-1))?, &V::Int(0))?, rt::index(&rt::index(&rt::index(&rt::index(&v_dated, &V::Int(1))?, &V::Int(1))?, &V::Int(-1))?, &V::Int(0))?])? } else { rt::k(K + 1 /*  */).clone() };
            if rt::truthy(&v_joined) {
                return Ok(self::_sentence(&[v_joined.clone()])?);
            }
        }
        'l17: for x16 in rt::iter(&rt::slice(&v_dated, &V::None, &V::Int(1), &V::None)?)? {
            let w18 = x16;
            let u18 = rt::unpack(&w18, 2)?;
            v_said = u18[0].clone();
            v_spans = u18[1].clone();
            if rt::truthy(&self::_said_in_the_last_few_turns(&[v_memory.clone(), v_said.clone()])?) {
                return Ok(self::_sentence(&[rt::index(&rt::index(&v_spans, &V::Int(-1))?, &V::Int(0))?])?);
            }
        }
        return Ok(V::None);
    }
    v_asked = V::list({ let mut l19: Vec<V> = Vec::new();
    for x20 in rt::iter(&v_words)? {
    let v_word = x20;
    if !!rt::contains(&rt::g(n::G_TRIP_WORDS), &v_word)? { continue; }
    l19.push(v_word.clone());
    }
l19 });
    v_trip = V::Bool(!rt::eq(&v_asked, &v_words));
    if !rt::truthy(&v_asked) {
        v_said_before = V::set({ let mut t21 = rt::Set::default();
        for x22 in rt::iter(&self::_dated(&[v_memory.clone()])?)? {
        let u23 = rt::unpack(&x22, 2)?;
        let v_said = u23[0].clone();
        let v_spans = u23[1].clone();
        for x24 in rt::iter(&crate::memory::topics::content(&[v_said.clone()])?)? {
        let v_word = x24;
        let y21 = v_word.clone();
        rt::set_put(&mut t21, y21)?;
        }
        }
t21 });
        v_anchors = V::list({ let mut l25: Vec<V> = Vec::new();
        for x26 in rt::iter(&crate::memory::topics::content(&[v_line.clone()])?)? {
        let v_word = x26;
        if !rt::contains(&v_said_before, &v_word)? { continue; }
        l25.push(v_word.clone());
        }
l25 });
        if rt::truthy(&v_anchors) {
            let p27_0 = v_anchors.clone();
            let p27_1 = V::Bool(false);
            v_asked = p27_0;
            v_trip = p27_1;
        } else {
            if rt::truthy(&self::_more_than_one_day(&[v_memory.clone()])?) {
                return Ok(V::None);
            }
        }
    }
    v_put_right = rt::k(K + 1 /*  */).clone();
    'l29: for x28 in rt::iter(&self::_dated(&[v_memory.clone()])?)? {
        let w30 = x28;
        let u30 = rt::unpack(&w30, 2)?;
        v_said = u30[0].clone();
        v_spans = u30[1].clone();
        if rt::truthy(&rt::method(&rt::g(n::G_NOT_A_DATE_TO_GIVE), "search", &[v_said.clone()], &[])?) {
            continue 'l29;
        }
        if rt::truthy(&crate::memory::facts::a_date_put_right(&[v_said.clone()])?) {
            v_put_right = { let o31 = v_put_right.clone(); if rt::truthy(&o31) { o31 } else { rt::index(&rt::index(&v_spans, &V::Int(-1))?, &V::Int(0))? } };
            continue 'l29;
        }
        if (rt::truthy(&v_trip) && !rt::truthy(&self::_is_a_trip_line(&[v_said.clone()])?)) {
            continue 'l29;
        }
        v_when = self::_time_for(&[v_asked.clone(), v_said.clone(), v_spans.clone()])?;
        if rt::truthy(&v_when) {
            v_said_date = { let o33 = self::_a_day_and_a_month(&[v_put_right.clone(), v_when.clone()])?; if rt::truthy(&o33) { o33 } else { { let o32 = v_put_right.clone(); if rt::truthy(&o32) { o32 } else { v_when.clone() } } } };
            if (rt::truthy(&self::_has_happened(&[v_said.clone()])?) && !rt::truthy(&rt::method(&rt::g(n::G_AN_ASK_IN_THE_PAST), "search", &[v_line.clone()], &[])?)) {
                return Ok(self::_was_sentence(&[v_said_date.clone()])?);
            }
            return Ok(self::_sentence(&[v_said_date.clone()])?);
        }
        if (rt::truthy(&v_asked) && !rt::truthy(&self::_names_a_thing(&[v_said.clone(), v_spans.clone()])?)) {
            v_above = self::_the_thing_before_the_date(&[v_memory.clone(), v_said.clone(), v_asked.clone()])?;
            if rt::truthy(&v_above) {
                return Ok(self::_sentence(&[{ let o35 = self::_a_day_and_a_month(&[v_put_right.clone(), rt::index(&rt::index(&v_spans, &V::Int(-1))?, &V::Int(0))?])?; if rt::truthy(&o35) { o35 } else { { let o34 = v_put_right.clone(); if rt::truthy(&o34) { o34 } else { rt::index(&rt::index(&v_spans, &V::Int(-1))?, &V::Int(0))? } } } }])?);
            }
        }
        v_put_right = rt::k(K + 1 /*  */).clone();
    }
    return Ok(self::_no_date_yet(&[v_asked.clone(), v_line.clone(), v_memory.clone()])?);
}
static SIG_when_answer: rt::Sig = rt::Sig { name: "when_answer", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the line is a question, not a statement of what they are doing.
pub fn _is_an_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::strip(&rt::str(&{ let o36 = v_line.clone(); if rt::truthy(&o36) { o36 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if !rt::truthy(&v_text) {
        return Ok(V::Bool(false));
    }
    return Ok({ let o37 = rt::method(&v_text, "endswith", &[rt::k(K + 3 /* ? */).clone()], &[])?; if rt::truthy(&o37) { o37 } else { V::Bool(rt::truthy(&rt::method(&rt::g(n::G_ASK_OPENER), "search", &[v_text.clone()], &[])?)) } });
}
static SIG__is_an_ask: rt::Sig = rt::Sig { name: "_is_an_ask", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the ask ends on a word that points at something already said.
///
/// The same test as `_points_back` with the words that ask where in the line the answer is
/// ("due", "exactly", "again") taken off first: "when is it due" points back through the "due".
pub fn _backs_off(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_tokens = V::Undef;
    v_tokens = rt::b(B::re_findall, &[rt::k(K + 4 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o38 = v_line.clone(); if rt::truthy(&o38) { o38 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    'l39: loop {
        if !(rt::truthy(&v_tokens) && rt::contains(&rt::g(n::G_ASK_THROWS), &rt::index(&v_tokens, &V::Int(-1))?)?) { break 'l39; }
        let _ = rt::method(&v_tokens, "pop", &[], &[])?;
    }
    return Ok(V::Bool((rt::truthy(&v_tokens) && rt::contains(&rt::g(n::G_POINTS_BACK), &rt::index(&v_tokens, &V::Int(-1))?)?)));
}
static SIG__backs_off: rt::Sig = rt::Sig { name: "_backs_off", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The reply for a thing they have told us about but never dated, or None.
///
/// Only when the newest line the ask is about carries no date at all: a line with a date in it is
/// the other readers' business, and saying "you haven't told me when" over a date they did give
/// would be worse than the hedge.
pub fn _no_date_yet(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_asked = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_turns = V::Undef;
    let mut v_plans = V::Undef;
    let mut v_latest = V::Undef;
    let mut v_recent = V::Undef;
    let mut v_said = V::Undef;
    let mut v_theirs = V::Undef;
    if (!rt::isa(&v_memory, &[B::dict]) || rt::truthy(&rt::method(&rt::g(n::G_NOT_A_DATE_ASK), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_turns = V::list({ let mut l40: Vec<V> = Vec::new();
    for x41 in rt::iter(&{ let o42 = rt::get(&v_memory, rt::k(K + 5 /* turns */))?; if rt::truthy(&o42) { o42 } else { V::list(vec![]) } })? {
    let v_turn = x41;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l40.push(rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o43 = rt::get(&v_turn, rt::k(K + 6 /* user */))?; if rt::truthy(&o43) { o43 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?);
    }
l40 });
    v_plans = V::list({ let mut l44: Vec<V> = Vec::new();
    for x45 in rt::iter(&{ let o46 = rt::get(&{ let o48 = rt::get(&v_memory, rt::k(K + 6 /* user */))?; if rt::truthy(&o48) { o48 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* plans */))?; if rt::truthy(&o46) { o46 } else { V::list(vec![]) } })? {
    let v_p = x45;
    if !rt::isa(&v_p, &[B::str]) { continue; }
    l44.push(rt::str(&v_p));
    }
l44 });
    v_latest = rt::get(&{ let o50 = rt::get(&v_memory, rt::k(K + 6 /* user */))?; if rt::truthy(&o50) { o50 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* plan */))?;
    if rt::isa(&v_latest, &[B::str]) {
        let _ = rt::method(&v_plans, "append", &[v_latest.clone()], &[])?;
    }
    v_recent = rt::slice(&V::list({ let mut l51: Vec<V> = Vec::new();
    for x52 in rt::iter(&v_turns)? {
    let v_said = x52;
    if !rt::truthy(&v_said) { continue; }
    l51.push(v_said.clone());
    }
l51 }), &rt::neg(&rt::g(n::G_BACK_TURNS))?, &V::None, &V::None)?;
    'l54: for x53 in rt::iter(&rt::add(&v_recent, &rt::b(B::list, &[rt::b(B::reversed, &[v_plans.clone()], &[])?], &[])?)?)? {
        v_said = x53;
        if (!rt::truthy(&v_said) || rt::truthy(&rt::method(&rt::g(n::G_NOT_A_DATE_TO_GIVE), "search", &[v_said.clone()], &[])?)) {
            continue 'l54;
        }
        if rt::truthy(&self::_is_an_ask(&[v_said.clone()])?) {
            continue 'l54;
        }
        if (rt::truthy(&rt::b(B::list, &[rt::method(&rt::g(n::G_FUTURE), "finditer", &[v_said.clone()], &[])?], &[])?) || rt::truthy(&rt::b(B::list, &[rt::method(&rt::g(n::G_SHORT_DATE), "finditer", &[v_said.clone()], &[])?], &[])?)) {
            return Ok(V::None);
        }
        if rt::truthy(&v_asked) {
            v_theirs = V::list({ let mut l55: Vec<V> = Vec::new();
            for x56 in rt::iter(&crate::memory::topics::content(&[v_said.clone()])?)? {
            let v_word = x56;
            if !!rt::contains(&rt::g(n::G_ASK_THROWS), &v_word)? { continue; }
            l55.push(v_word.clone());
            }
l55 });
            if !{ let mut r57 = false;
            'g57: for x58 in rt::iter(&v_asked)? {
            let v_word = x58;
            for x59 in rt::iter(&v_theirs)? {
            let v_other = x59;
            if rt::truthy(&self::_same(&[v_word.clone(), v_other.clone()])?) { r57 = true; break 'g57; }
            }
            }
r57 } {
                continue 'l54;
            }
        } else {
            if !(rt::truthy(&self::_backs_off(&[v_line.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G_PLAN_VERB_ASK), "search", &[v_line.clone()], &[])?)) {
                return Ok(V::None);
            }
            if (!rt::truthy(&rt::method(&rt::g(n::G_EVENT_WORD), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_WANT_LINE), "search", &[v_said.clone()], &[])?)) {
                continue 'l54;
            }
        }
        return Ok(rt::index(&rt::g(n::G_NO_DATE_YET), &rt::rem(&V::int(rt::len(&v_turns)?), &V::int(rt::len(&rt::g(n::G_NO_DATE_YET))?))?)?);
    }
    return Ok(V::None);
}
static SIG__no_date_yet: rt::Sig = rt::Sig { name: "_no_date_yet", params: &["asked", "line", "memory"], positional: 3, vararg: false, kwarg: false };

/// The two halves of one date joined: "on the 4th" put right under "in june".
///
/// A day put right says the day and nothing else, so the month has to come from the line it
/// corrects: "i'm going to spain in june" / "sorry, it's the 4th" / "when do we fly" is
/// "On the 4th of june.", not "On the 4th." (no month) or "In June." (the month they took
/// back). Returns "" unless one half is a day and the other a month.
pub fn _a_day_and_a_month(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_day = a[0].clone();
    let mut v_month = a[1].clone();
    let mut v_the_day = V::Undef;
    let mut v_a_month = V::Undef;
    v_the_day = rt::b(B::re_search, &[rt::k(K + 9 /* \\b\\d{1,2}(?:st|nd|rd|th)\\b */).clone(), rt::str(&{ let o60 = v_day.clone(); if rt::truthy(&o60) { o60 } else { rt::k(K + 1 /*  */).clone() } })], &[])?;
    v_a_month = 'n61: {     for x62 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 10 /* [A-Za-z]+ */).clone(), rt::str(&{ let o63 = v_month.clone(); if rt::truthy(&o63) { o63 } else { rt::k(K + 1 /*  */).clone() } })], &[])?)? {
    let v_word = x62;
    if !rt::contains(&rt::g(n::G_MONTHS), &rt::lower(&v_word)?)? { continue; }
    break 'n61 v_word.clone();
    }
rt::k(K + 1 /*  */).clone() };
    if !(rt::truthy(&v_the_day) && rt::truthy(&v_a_month)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    return Ok(rt::rem(rt::k(K + 11 /* on the %s of %s */), &V::tuple(vec![rt::method(&v_the_day, "group", &[V::Int(0)], &[])?, rt::lower(&v_a_month)?]))?);
}
static SIG__a_day_and_a_month: rt::Sig = rt::Sig { name: "_a_day_and_a_month", params: &["day", "month"], positional: 2, vararg: false, kwarg: false };

/// True when the ask ends on a word that points at something already said.
///
/// "when is the best time to prep for it" is about the thing "it" names; "when is the best
/// time to take a mortgage" ends on a thing of its own and is a question about the world.
pub fn _points_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_tokens = V::Undef;
    v_tokens = rt::b(B::re_findall, &[rt::k(K + 4 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o64 = v_line.clone(); if rt::truthy(&o64) { o64 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    return Ok(V::Bool((rt::truthy(&v_tokens) && rt::contains(&rt::g(n::G_POINTS_BACK), &rt::index(&v_tokens, &V::Int(-1))?)?)));
}
static SIG__points_back: rt::Sig = rt::Sig { name: "_points_back", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The newest plan the store keeps, in the person's own words, or None.
///
/// The store rewrites this line when the plan is corrected, so "i'm going to lisbon in may"
/// followed by "sorry, june" leaves *this* as "Lisbon in June". Anything that reads a time out
/// of the conversation should read it from here before it reads the older turns, or a value the
/// person has already taken back goes on being used.
pub fn the_plan(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_known = V::Undef;
    let mut v_plan = V::Undef;
    let mut v_plans = V::Undef;
    v_known = if rt::isa(&v_memory, &[B::dict]) { { let o66 = rt::get(&v_memory, rt::k(K + 6 /* user */))?; if rt::truthy(&o66) { o66 } else { V::dict(rt::Dict::default()) } } } else { V::dict(rt::Dict::default()) };
    if !rt::isa(&v_known, &[B::dict]) {
        return Ok(V::None);
    }
    v_plan = rt::get(&v_known, rt::k(K + 8 /* plan */))?;
    if (rt::isa(&v_plan, &[B::str]) && rt::truthy(&rt::strip(&v_plan)?)) {
        return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&v_plan)?], &[])?);
    }
    v_plans = V::list({ let mut l68: Vec<V> = Vec::new();
    for x69 in rt::iter(&{ let o70 = rt::get(&v_known, rt::k(K + 7 /* plans */))?; if rt::truthy(&o70) { o70 } else { V::list(vec![]) } })? {
    let v_p = x69;
    if !(rt::isa(&v_p, &[B::str]) && rt::truthy(&rt::strip(&v_p)?)) { continue; }
    l68.push(v_p.clone());
    }
l68 });
    return Ok(if rt::truthy(&v_plans) { rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::index(&v_plans, &V::Int(-1))?)?], &[])? } else { V::None });
}
static SIG_the_plan: rt::Sig = rt::Sig { name: "the_plan", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when that line is still one of the last few things the person typed.
pub fn _said_in_the_last_few_turns(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_key = V::Undef;
    v_turns = V::list({ let mut l71: Vec<V> = Vec::new();
    for x72 in rt::iter(&{ let o73 = rt::get(&v_memory, rt::k(K + 5 /* turns */))?; if rt::truthy(&o73) { o73 } else { V::list(vec![]) } })? {
    let v_turn = x72;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l71.push(rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o74 = rt::get(&v_turn, rt::k(K + 6 /* user */))?; if rt::truthy(&o74) { o74 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?);
    }
l71 });
    v_key = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o75 = v_said.clone(); if rt::truthy(&o75) { o75 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    return Ok(V::Bool(rt::contains(&rt::slice(&v_turns, &rt::neg(&rt::g(n::G_BACK_TURNS))?, &V::None, &V::None)?, &v_key)?));
}
static SIG__said_in_the_last_few_turns: rt::Sig = rt::Sig { name: "_said_in_the_last_few_turns", params: &["memory", "said"], positional: 2, vararg: false, kwarg: false };

/// True when the line names something other than the date it carries.
///
/// "my test is on the 3rd of may" names a test; "its going to be on friday" names nothing but
/// the day, so the date in it belongs to whatever the line before it is about. The date itself
/// is taken out before the words are counted, and the little words that only carry a date along
/// ("going", "sorry", "wrong") are not things.
pub fn _names_a_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_spans = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_when = V::Undef;
    let mut v__start = V::Undef;
    let mut v_left = V::Undef;
    v_said = rt::str(&{ let o76 = v_text.clone(); if rt::truthy(&o76) { o76 } else { rt::k(K + 1 /*  */).clone() } });
    'l78: for x77 in rt::iter(&rt::b(B::sorted, &[v_spans.clone()], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["span"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_span = a[0].clone();
    Ok(rt::neg(&rt::index(&v_span, &V::Int(1))?)?)
}) })])?)? {
        let w79 = x77;
        let u79 = rt::unpack(&w79, 2)?;
        v_when = u79[0].clone();
        v__start = u79[1].clone();
        v_said = rt::method(&v_said, "replace", &[v_when.clone(), rt::k(K + 0 /*   */).clone(), V::Int(1)], &[])?;
    }
    v_left = V::list({ let mut l80: Vec<V> = Vec::new();
    for x81 in rt::iter(&crate::memory::topics::content(&[v_said.clone()])?)? {
    let v_word = x81;
    if !!rt::contains(&rt::g(n::G_NOT_A_THING), &v_word)? { continue; }
    l80.push(v_word.clone());
    }
l80 });
    return Ok(V::Bool(rt::truthy(&v_left)));
}
static SIG__names_a_thing: rt::Sig = rt::Sig { name: "_names_a_thing", params: &["text", "spans"], positional: 2, vararg: false, kwarg: false };

/// The earlier line the ask is about, when the date was said with no subject of its own.
///
/// "weve got my in laws coming for dinner" / "its going to be on friday" / "when is the
/// dinner" is Friday: the second line says the date with an "it" and names nothing, so read on
/// its own the date has nothing to belong to and the ask was answered "you haven't told me
/// when". The thing is the nearest line above that the ask's own words match, within the last
/// few turns, so a date from long ago is still a different thing.
///
/// A date said with a subject of its own is not bridged: "my test is on the 3rd of may" is the
/// test's date, and an ask about the boiler is not answered with it.
pub fn _the_thing_before_the_date(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_asked = a[2].clone();
    let mut v_turns = V::Undef;
    let mut v_key = V::Undef;
    let mut v_cut = V::Undef;
    let mut v_line = V::Undef;
    let mut v_spans = V::Undef;
    v_turns = V::list({ let mut l82: Vec<V> = Vec::new();
    for x83 in rt::iter(&{ let o84 = rt::get(&v_memory, rt::k(K + 5 /* turns */))?; if rt::truthy(&o84) { o84 } else { V::list(vec![]) } })? {
    let v_turn = x83;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l82.push(rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o85 = rt::get(&v_turn, rt::k(K + 6 /* user */))?; if rt::truthy(&o85) { o85 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?);
    }
l82 });
    v_key = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o86 = v_said.clone(); if rt::truthy(&o86) { o86 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    if rt::contains(&v_turns, &v_key)? {
        v_cut = rt::sub(&rt::sub(&V::int(rt::len(&v_turns)?), &V::Int(1))?, &rt::method(&rt::slice(&v_turns, &V::None, &V::None, &V::Int(-1))?, "index", &[v_key.clone()], &[])?)?;
    } else {
        v_cut = V::int(rt::len(&v_turns)?);
    }
    'l88: for x87 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_turns, &rt::b(B::max, &[V::Int(0), rt::sub(&v_cut, &rt::mul(&rt::g(n::G_BACK_TURNS), &V::Int(2))?)?], &[])?, &v_cut, &V::None)?], &[])?)? {
        v_line = x87;
        if (!rt::truthy(&v_line) || rt::eq(&v_line, &v_key)) {
            continue 'l88;
        }
        v_spans = V::list({ let mut l89: Vec<V> = Vec::new();
        for x90 in rt::iter(&rt::method(&rt::g(n::G_FUTURE), "finditer", &[v_line.clone()], &[])?)? {
        let v_found = x90;
        l89.push(rt::method(&v_found, "group", &[V::Int(0)], &[])?);
        }
l89 });
        let z91 = V::list({ let mut l92: Vec<V> = Vec::new();
        for x93 in rt::iter(&rt::method(&rt::g(n::G_SHORT_DATE), "finditer", &[v_line.clone()], &[])?)? {
        let v_found = x93;
        l92.push(rt::method(&v_found, "group", &[V::Int(0)], &[])?);
        }
l92 });
        rt::iadd(&mut v_spans, &z91)?;
        if rt::truthy(&crate::memory::facts::a_date_put_right(&[v_line.clone()])?) {
            continue 'l88;
        }
        if !rt::truthy(&self::_names_a_thing(&[v_line.clone(), V::list({ let mut l94: Vec<V> = Vec::new();
        for x95 in rt::iter(&v_spans)? {
        let v_span = x95;
        l94.push(V::tuple(vec![v_span.clone(), V::Int(0)]));
        }
l94 })])?) {
            continue 'l88;
        }
        if rt::truthy(&v_spans) {
            break 'l88;
        }
        if { let mut r96 = false;
        'g96: for x97 in rt::iter(&v_asked)? {
        let v_word = x97;
        for x98 in rt::iter(&rt::method(&rt::g(n::G_WORD), "findall", &[v_line.clone()], &[])?)? {
        let v_found = x98;
        if rt::truthy(&self::_same(&[v_word.clone(), v_found.clone()])?) { r96 = true; break 'g96; }
        }
        }
r96 } {
            return Ok(v_line.clone());
        }
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__the_thing_before_the_date: rt::Sig = rt::Sig { name: "_the_thing_before_the_date", params: &["memory", "said", "asked"], positional: 3, vararg: false, kwarg: false };

/// The topic's line with the value they meant in place of the date they took back.
///
/// The store writes the correction onto the topic as a note after the line ("... on saturday
/// (mean Sunday)") and files the corrected plan beside it. The note is what says which date is
/// in force once the turn of the correction has gone by: without it the newest line they typed
/// still carries the old date, and a later ask about the day is answered with the date they had
/// already put right. Returns the line they meant and the date it replaced, or ("", "").
pub fn _the_line_put_right(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_record = V::Undef;
    let mut v_text = V::Undef;
    let mut v_note = V::Undef;
    let mut v_meant = V::Undef;
    let mut v_line = V::Undef;
    let mut v_spans = V::Undef;
    let mut v_last = V::Undef;
    let mut v_joined = V::Undef;
    let mut v_swapped = V::Undef;
    let mut v_old = V::Undef;
    v_record = if rt::isa(&v_memory, &[B::dict]) { rt::get(&{ let o100 = v_memory.clone(); if rt::truthy(&o100) { o100 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 12 /* topic */))? } else { V::None };
    v_text = if rt::isa(&v_record, &[B::dict]) { rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o101 = rt::get(&v_record, rt::k(K + 13 /* text */))?; if rt::truthy(&o101) { o101 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])? } else { rt::k(K + 1 /*  */).clone() };
    v_note = rt::method(&rt::g(n::G_THE_MEAN_NOTE), "search", &[v_text.clone()], &[])?;
    if !rt::truthy(&v_note) {
        return Ok(rt::k(K + 14).clone());
    }
    v_meant = rt::method(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::method(&v_note, "group", &[V::Int(1)], &[])?)?], &[])?, "strip", &[rt::k(K + 15 /*  ., */).clone()], &[])?;
    v_line = rt::method(&rt::slice(&v_text, &V::None, &rt::method(&v_note, "start", &[], &[])?, &V::None)?, "strip", &[rt::k(K + 16 /*  ,; */).clone()], &[])?;
    if (!rt::truthy(&v_line) || !rt::truthy(&v_meant)) {
        return Ok(rt::k(K + 14).clone());
    }
    if !rt::truthy(&crate::memory::facts::a_moved_time(&[v_meant.clone()])?) {
        return Ok(rt::k(K + 14).clone());
    }
    v_spans = rt::add(&rt::b(B::list, &[rt::method(&rt::g(n::G_FUTURE), "finditer", &[v_line.clone()], &[])?], &[])?, &rt::b(B::list, &[rt::method(&rt::g(n::G_SHORT_DATE), "finditer", &[v_line.clone()], &[])?], &[])?)?;
    if !rt::truthy(&v_spans) {
        return Ok(rt::k(K + 14).clone());
    }
    v_last = rt::b(B::max, &[v_spans.clone()], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["found"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_found = a[0].clone();
    Ok(V::tuple(vec![rt::method(&v_found, "start", &[], &[])?, V::int(rt::len(&rt::method(&v_found, "group", &[V::Int(0)], &[])?)?)]))
}) })])?;
    v_joined = rt::method(&rt::method(&rt::g(n::G_JOINED_TO_A_DATE), "match", &[rt::method(&v_last, "group", &[V::Int(0)], &[])?], &[])?, "group", &[V::Int(0)], &[])?;
    v_swapped = rt::add(&rt::add(&rt::add(&rt::slice(&v_line, &V::None, &rt::method(&v_last, "start", &[], &[])?, &V::None)?, &v_joined)?, &v_meant)?, &rt::slice(&v_line, &rt::method(&v_last, "end", &[], &[])?, &V::None, &V::None)?)?;
    v_old = rt::method(&rt::g(n::G_JOINED_TO_A_DATE), "sub", &[rt::k(K + 1 /*  */).clone(), rt::method(&v_last, "group", &[V::Int(0)], &[])?], &[("count", V::Int(1))])?;
    return Ok(V::tuple(vec![rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&v_swapped)?], &[])?, self::_plain(&[v_old.clone()])?]));
}
static SIG__the_line_put_right: rt::Sig = rt::Sig { name: "_the_line_put_right", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Every earlier line that carries a date, with its dates: newest first.
///
/// The plans are the dated lines the store keeps as plans, and the turns are every line the
/// person typed, so "the wedding is in september" answers a "when" ask even though the store
/// keeps no plan for it.
pub fn _dated(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_seen = V::Undef;
    let mut v_known = V::Undef;
    let mut v_plans = V::Undef;
    let mut v_latest = V::Undef;
    let mut v_typed = V::Undef;
    let mut v_lines = V::Undef;
    let mut v_fixed_sentence = V::Undef;
    let mut v_replaced = V::Undef;
    let mut v_theirs = V::Undef;
    let mut v_said = V::Undef;
    let mut v_key = V::Undef;
    let mut v_spans = V::Undef;
    let mut v_places = V::Undef;
    let mut v_found = V::Undef;
    let p102_0 = V::list(vec![]);
    let p102_1 = rt::b(B::set, &[], &[])?;
    v_out = p102_0;
    v_seen = p102_1;
    v_known = if rt::isa(&v_memory, &[B::dict]) { { let o104 = rt::get(&v_memory, rt::k(K + 6 /* user */))?; if rt::truthy(&o104) { o104 } else { V::dict(rt::Dict::default()) } } } else { V::dict(rt::Dict::default()) };
    v_plans = V::list({ let mut l106: Vec<V> = Vec::new();
    for x107 in rt::iter(&{ let o108 = rt::get(&v_known, rt::k(K + 7 /* plans */))?; if rt::truthy(&o108) { o108 } else { V::list(vec![]) } })? {
    let v_p = x107;
    if !rt::isa(&v_p, &[B::str]) { continue; }
    l106.push(v_p.clone());
    }
l106 });
    v_latest = rt::get(&v_known, rt::k(K + 8 /* plan */))?;
    if (rt::isa(&v_latest, &[B::str]) && !rt::contains(&v_plans, &v_latest)?) {
        let _ = rt::method(&v_plans, "append", &[v_latest.clone()], &[])?;
    }
    v_typed = V::list({ let mut l109: Vec<V> = Vec::new();
    for x110 in rt::iter(&rt::b(B::reversed, &[{ let o111 = rt::get(&v_memory, rt::k(K + 5 /* turns */))?; if rt::truthy(&o111) { o111 } else { V::list(vec![]) } }], &[])?)? {
    let v_turn = x110;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l109.push(rt::str(&{ let o112 = rt::get(&v_turn, rt::k(K + 6 /* user */))?; if rt::truthy(&o112) { o112 } else { rt::k(K + 1 /*  */).clone() } }));
    }
l109 });
    v_lines = v_typed.clone();
    let w113 = self::_put_right(&[v_memory.clone()])?;
    let u113 = rt::unpack(&w113, 2)?;
    v_fixed_sentence = u113[0].clone();
    v_replaced = u113[1].clone();
    if !rt::truthy(&v_fixed_sentence) {
        let w114 = self::_the_line_put_right(&[v_memory.clone()])?;
        let u114 = rt::unpack(&w114, 2)?;
        v_fixed_sentence = u114[0].clone();
        v_replaced = u114[1].clone();
    }
    if rt::truthy(&v_fixed_sentence) {
        v_lines = rt::add(&V::list(vec![v_fixed_sentence.clone()]), &v_lines)?;
    }
    v_theirs = V::set({ let mut t115 = rt::Set::default();
    for x116 in rt::iter(&v_typed)? {
    let v_line = x116;
    let y115 = rt::lower(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&v_line)?], &[])?)?;
    rt::set_put(&mut t115, y115)?;
    }
t115 });
    'l118: for x117 in rt::iter(&rt::add(&v_lines, &rt::b(B::list, &[rt::b(B::reversed, &[v_plans.clone()], &[])?], &[])?)?)? {
        v_said = x117;
        v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&v_said)?], &[])?;
        v_key = rt::lower(&v_said)?;
        if (!rt::truthy(&v_said) || rt::contains(&v_seen, &v_key)?) {
            continue 'l118;
        }
        let p119_0 = V::list(vec![]);
        let p119_1 = rt::b(B::set, &[], &[])?;
        v_spans = p119_0;
        v_places = p119_1;
        'l121: for x120 in rt::iter(&rt::method(&rt::g(n::G_FUTURE), "finditer", &[v_said.clone()], &[])?)? {
            v_found = x120;
            let _ = rt::method(&v_spans, "append", &[V::tuple(vec![self::_lead(&[self::_with_the_month_after(&[v_said.clone(), v_found.clone()])?])?, rt::method(&v_found, "start", &[], &[])?])], &[])?;
            let _ = rt::method(&v_places, "add", &[rt::method(&v_found, "start", &[], &[])?], &[])?;
        }
        'l123: for x122 in rt::iter(&rt::method(&rt::g(n::G_SHORT_DATE), "finditer", &[v_said.clone()], &[])?)? {
            v_found = x122;
            if rt::contains(&v_places, &rt::method(&v_found, "start", &[], &[])?)? {
                continue 'l123;
            }
            let _ = rt::method(&v_spans, "append", &[V::tuple(vec![self::_lead(&[rt::method(&v_found, "group", &[V::Int(0)], &[])?])?, rt::method(&v_found, "start", &[], &[])?])], &[])?;
            let _ = rt::method(&v_places, "add", &[rt::method(&v_found, "start", &[], &[])?], &[])?;
        }
        'l125: for x124 in rt::iter(&rt::method(&rt::g(n::G_PAST_WHEN), "finditer", &[v_said.clone()], &[])?)? {
            v_found = x124;
            if rt::contains(&v_places, &rt::method(&v_found, "start", &[], &[])?)? {
                continue 'l125;
            }
            let _ = rt::method(&v_spans, "append", &[V::tuple(vec![self::_lead(&[rt::method(&v_found, "group", &[V::Int(0)], &[])?])?, rt::method(&v_found, "start", &[], &[])?])], &[])?;
            let _ = rt::method(&v_places, "add", &[rt::method(&v_found, "start", &[], &[])?], &[])?;
        }
        'l127: for x126 in rt::iter(&rt::method(&rt::g(n::G_BARE_DAY), "finditer", &[v_said.clone()], &[])?)? {
            v_found = x126;
            if rt::contains(&v_places, &rt::method(&v_found, "start", &[V::Int(1)], &[])?)? {
                continue 'l127;
            }
            let _ = rt::method(&v_spans, "append", &[V::tuple(vec![self::_lead(&[rt::add(rt::k(K + 17 /* on  */), &rt::method(&v_found, "group", &[V::Int(1)], &[])?)?])?, rt::method(&v_found, "start", &[V::Int(1)], &[])?])], &[])?;
            let _ = rt::method(&v_places, "add", &[rt::method(&v_found, "start", &[V::Int(1)], &[])?], &[])?;
        }
        if (!rt::truthy(&v_spans) && rt::truthy(&crate::memory::facts::a_date_put_right(&[v_said.clone()])?)) {
            let _ = rt::method(&v_spans, "append", &[V::tuple(vec![self::_a_date_said(&[crate::memory::facts::the_date_put_right(&[v_said.clone()])?])?, V::Int(0)])], &[])?;
        }
        let _ = rt::method(&v_spans, "sort", &[], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["span"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
        let _depth = rt::enter()?;
        let mut v_span = a[0].clone();
        Ok(rt::index(&v_span, &V::Int(1))?)
}) })])?;
        if (rt::truthy(&v_replaced) && rt::contains(&v_theirs, &v_key)?) {
            v_spans = V::list({ let mut l128: Vec<V> = Vec::new();
            for x129 in rt::iter(&v_spans)? {
            let v_span = x129;
            if !!rt::contains(&rt::split(&self::_plain(&[rt::index(&v_span, &V::Int(0))?])?)?, &v_replaced)? { continue; }
            l128.push(v_span.clone());
            }
l128 });
        }
        if !rt::truthy(&v_spans) {
            continue 'l118;
        }
        let _ = rt::method(&v_seen, "add", &[v_key.clone()], &[])?;
        let _ = rt::method(&v_out, "append", &[V::tuple(vec![v_said.clone(), v_spans.clone()])], &[])?;
    }
    return Ok(v_out.clone());
}
static SIG__dated: rt::Sig = rt::Sig { name: "_dated", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// A date given with the word that joins it to the thing it belongs to.
///
/// "the wedding *is* september" is September, and "i booked a trip *for* april" is April: the
/// joining word says what the date is for, not that it is a deadline. The date is said back with
/// the preposition a date takes ("in july", "on tuesday") so that a copula is never the answer:
/// "my dentist appointment is tuesday" / "when is it" is "On Tuesday.", not "Is Tuesday."
pub fn _lead(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_found = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_words = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_first = V::Undef;
    v_text = rt::method(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&v_found))?], &[])?, "strip", &[rt::k(K + 18 /*  ,;. */).clone()], &[])?;
    v_words = rt::split(&v_text)?;
    if (rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))? && rt::contains(&rt::g(n::G_LEAD), &rt::lower(&rt::index(&v_words, &V::Int(0))?)?)?) {
        v_rest = rt::method(rt::k(K + 0 /*   */), "join", &[rt::slice(&v_words, &V::Int(1), &V::None, &V::None)?], &[])?;
        if rt::truthy(&rt::method(&rt::lower(&v_rest)?, "startswith", &[rt::k(K + 19).clone()], &[])?) {
            return Ok(v_rest.clone());
        }
        v_first = rt::lower(&rt::index(&rt::b(B::re_split, &[rt::k(K + 20 /* [\\s,] */).clone(), v_rest.clone()], &[])?, &V::Int(0))?)?;
        if (rt::contains(&rt::g(n::G_MONTHS), &v_first)? || rt::contains(rt::k(K + 21), &v_first)?) {
            return Ok(rt::add(rt::k(K + 22 /* in  */), &v_rest)?);
        }
        return Ok(rt::add(rt::k(K + 17 /* on  */), &v_rest)?);
    }
    return Ok(v_text.clone());
}
static SIG__lead: rt::Sig = rt::Sig { name: "_lead", params: &["found"], positional: 1, vararg: false, kwarg: false };

/// The date in that line that belongs to the thing asked about.
pub fn _time_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_asked = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_spans = a[2].clone();
    let mut v_hits = V::Undef;
    let mut v_seen = V::Undef;
    let mut v_found = V::Undef;
    let mut v_word = V::Undef;
    let mut v_best = V::Undef;
    let mut v_when = V::Undef;
    let mut v_start = V::Undef;
    let mut v_after = V::Undef;
    let mut v_score = V::Undef;
    if !rt::truthy(&v_asked) {
        return Ok(rt::index(&rt::index(&v_spans, &V::Int(-1))?, &V::Int(0))?);
    }
    let p130_0 = V::list(vec![]);
    let p130_1 = rt::b(B::set, &[], &[])?;
    v_hits = p130_0;
    v_seen = p130_1;
    'l132: for x131 in rt::iter(&rt::method(&rt::g(n::G_WORD), "finditer", &[v_said.clone()], &[])?)? {
        v_found = x131;
        'l134: for x133 in rt::iter(&v_asked)? {
            v_word = x133;
            if (!rt::contains(&v_seen, &v_word)? && (rt::truthy(&self::_same(&[v_word.clone(), rt::method(&v_found, "group", &[V::Int(0)], &[])?])?) || rt::truthy(&self::_names_that_event(&[v_word.clone(), rt::method(&v_found, "group", &[V::Int(0)], &[])?])?))) {
                let _ = rt::method(&v_seen, "add", &[v_word.clone()], &[])?;
                let _ = rt::method(&v_hits, "append", &[rt::method(&v_found, "start", &[], &[])?], &[])?;
            }
        }
    }
    if (rt::lt(&V::int(rt::len(&v_seen)?), &V::int(rt::len(&v_asked)?))? && (rt::lt(&V::int(rt::len(&v_asked)?), &V::Int(3))? || rt::lt(&V::int(rt::len(&v_seen)?), &rt::sub(&V::int(rt::len(&v_asked)?), &V::Int(1))?)?)) {
        return Ok(V::None);
    }
    v_best = V::None;
    'l136: for x135 in rt::iter(&v_spans)? {
        let w137 = x135;
        let u137 = rt::unpack(&w137, 2)?;
        v_when = u137[0].clone();
        v_start = u137[1].clone();
        v_after = V::list({ let mut l138: Vec<V> = Vec::new();
        for x139 in rt::iter(&v_hits)? {
        let v_hit = x139;
        if !rt::ge(&v_start, &v_hit)? { continue; }
        l138.push(rt::sub(&v_start, &v_hit)?);
        }
l138 });
        v_score = if rt::truthy(&v_after) { V::tuple(vec![rt::b(B::min, &[v_after.clone()], &[])?, V::Int(0)]) } else { V::tuple(vec![rt::b(B::min, &[rt::generator({ let mut l140: Vec<V> = Vec::new();
        for x141 in rt::iter(&v_hits)? {
        let v_hit = x141;
        l140.push(rt::b(B::abs, &[rt::sub(&v_start, &v_hit)?], &[])?);
        }
l140 })], &[])?, V::Int(1)]) };
        if (rt::is_none(&v_best) || rt::lt(&v_score, &rt::index(&v_best, &V::Int(0))?)?) {
            v_best = V::tuple(vec![v_score.clone(), v_when.clone()]);
        }
    }
    return Ok(rt::index(&v_best, &V::Int(1))?);
}
static SIG__time_for: rt::Sig = rt::Sig { name: "_time_for", params: &["asked", "said", "spans"], positional: 3, vararg: false, kwarg: false };

/// The date text, plus the month said right after a bare day number.
pub fn _with_the_month_after(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_found = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_after = V::Undef;
    v_text = rt::method(&v_found, "group", &[V::Int(0)], &[])?;
    if !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 23 /* \\d{1,2}(?:st|nd|rd|th)$ */).clone(), rt::strip(&v_text)?], &[])?) {
        return Ok(v_text.clone());
    }
    v_after = rt::method(&rt::g(n::G_MONTH_AFTER_THE_DAY), "match", &[{ let o142 = rt::slice(&v_said, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?; if rt::truthy(&o142) { o142 } else { rt::k(K + 1 /*  */).clone() } }], &[])?;
    if !rt::truthy(&v_after) {
        return Ok(v_text.clone());
    }
    return Ok(rt::add(&v_text, &rt::method(&v_after, "group", &[V::Int(0)], &[])?)?);
}
static SIG__with_the_month_after: rt::Sig = rt::Sig { name: "_with_the_month_after", params: &["said", "found"], positional: 2, vararg: false, kwarg: false };

/// Whether a countdown ask names a thing the dated line is not about.
///
/// "i have an exam in june" / "how long until my food arrives" is a question about the food - the
/// date in the chat is not what is being counted to, and the answer said "about 7 months away -
/// sometime in June" to somebody waiting on a delivery. Same for "how long until the boiler is
/// fixed" after a scan date. The thing is a noun behind a determiner ("my food", "the boiler"),
/// and it is this line's own subject unless the dated line says that word too, which is what keeps
/// "how long have i got to revise" (a bare verb, no thing) and "how long until my exam" (the exam
/// is the dated line) answered as before.
///
/// A thing needs no determiner to be its own: "how many weeks till christmas" and "how many days
/// till payday" were counted to a holiday in June, 204 days to a payday that was never in the
/// chat. "Till" and "until" are followed by the event itself, so a countdown that uses one and
/// whose words the dated line does not hold is about that event. The other countdown leads are
/// not: "have i got to revise" and "to go" say what the time is for, and they keep the date.
pub fn _names_a_thing_of_its_own(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_found = V::Undef;
    let mut v_body = V::Undef;
    let mut v_dated = V::Undef;
    let mut v_words = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_behind = V::Undef;
    let mut v_match = V::Undef;
    let mut v_thing = V::Undef;
    v_found = rt::method(&rt::g(n::G_UNTIL_COUNTDOWN), "search", &[v_line.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::Bool(false));
    }
    v_body = rt::slice(&v_line, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?;
    if rt::truthy(&rt::method(&rt::g(n::G__POINTS_AT_IT), "search", &[v_body.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_dated = rt::b(B::set, &[rt::method(&rt::g(n::G_WORD), "findall", &[rt::lower(&rt::str(&{ let o143 = v_said.clone(); if rt::truthy(&o143) { o143 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?], &[])?;
    if rt::contains(&rt::g(n::G_UNTIL_NAMES_THE_EVENT), &rt::lower(&{ let o144 = rt::method(&v_found, "group", &[V::Int(1)], &[])?; if rt::truthy(&o144) { o144 } else { rt::k(K + 1 /*  */).clone() } })?)? {
        v_words = rt::method(&rt::g(n::G_WORD), "findall", &[rt::lower(&v_body)?], &[])?;
        'l146: for x145 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
            let w147 = x145;
            let u147 = rt::unpack(&w147, 2)?;
            v_index = u147[0].clone();
            v_word = u147[1].clone();
            if (rt::contains(&rt::g(n::G_UNTIL_THROWS), &v_word)? || rt::contains(&rt::g(n::G_ASK_THROWS), &v_word)?) {
                continue 'l146;
            }
            if (rt::contains(&v_dated, &v_word)? || { let mut r148 = false;
            'g148: for x149 in rt::iter(&v_dated)? {
            let v_held = x149;
            if rt::truthy(&self::_same(&[v_word.clone(), v_held.clone()])?) { r148 = true; break 'g148; }
            }
r148 }) {
                continue 'l146;
            }
            v_behind = if rt::truthy(&v_index) { rt::index(&v_words, &rt::sub(&v_index, &V::Int(1))?)? } else { rt::k(K + 1 /*  */).clone() };
            if (rt::contains(&rt::g(n::G_DETERMINERS), &v_behind)? && !rt::truthy(&self::_a_doing_word(&[rt::slice(&v_words, &rt::add(&v_index, &V::Int(1))?, &V::None, &V::None)?])?)) {
                continue 'l146;
            }
            return Ok(V::Bool(true));
        }
    }
    'l151: for x150 in rt::iter(&rt::method(&rt::g(n::G_A_THING_NAMED), "finditer", &[v_body.clone()], &[])?)? {
        v_match = x150;
        v_thing = rt::lower(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?;
        if (rt::contains(&v_dated, &v_thing)? || { let mut r152 = false;
        'g152: for x153 in rt::iter(&v_dated)? {
        let v_word = x153;
        if rt::truthy(&self::_same(&[v_thing.clone(), v_word.clone()])?) { r152 = true; break 'g152; }
        }
r152 }) {
            continue 'l151;
        }
        if rt::contains(&rt::g(n::G_UNTIL_THROWS), &v_thing)? {
            continue 'l151;
        }
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG__names_a_thing_of_its_own: rt::Sig = rt::Sig { name: "_names_a_thing_of_its_own", params: &["line", "said"], positional: 2, vararg: false, kwarg: false };

/// Whether any of the words says what is done, rather than naming the thing.
///
/// "until the boiler is fixed" and "until my food arrives" say what will happen to the thing;
/// "till the wedding" only names it. Read from the shape of the word, so no list of verbs has to
/// be kept: a participle or a third-person form ends the thing named and starts the event.
pub fn _a_doing_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    return Ok(V::Bool({ let mut r154 = false;
    'g154: for x155 in rt::iter(&v_words)? {
    let v_word = x155;
    if !!rt::contains(rt::k(K + 24), &v_word)? { continue; }
    if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 25).clone()], &[])?) || (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(3))? && rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 26 /* s */).clone()], &[])?))) { r154 = true; break 'g154; }
    }
r154 }));
}
static SIG__a_doing_word: rt::Sig = rt::Sig { name: "_a_doing_word", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// The date with the word that joins it stripped: "in july" -> "july".
pub fn _plain(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_when = a[0].clone();
    let mut v_words = V::Undef;
    v_words = V::list({ let mut l156: Vec<V> = Vec::new();
    for x157 in rt::iter(&rt::split(&rt::lower(&rt::str(&{ let o158 = v_when.clone(); if rt::truthy(&o158) { o158 } else { rt::k(K + 1 /*  */).clone() } }))?)?)? {
    let v_word = x157;
    l156.push(v_word.clone());
    }
l156 });
    'l159: loop {
        if !(rt::truthy(&v_words) && rt::contains(&rt::g(n::G_LEAD), &rt::index(&v_words, &V::Int(0))?)?) { break 'l159; }
        let _ = rt::method(&v_words, "pop", &[V::Int(0)], &[])?;
    }
    return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[v_words.clone()], &[])?);
}
static SIG__plain: rt::Sig = rt::Sig { name: "_plain", params: &["when"], positional: 1, vararg: false, kwarg: false };

/// The date a correction settled on, and the old one it replaced.
///
/// The store keeps the line the person used to put it right (`say`/`from`/`sentence`), and the
/// date they were put right on is the date in it. Returns ("", "") when nothing was corrected
/// or the corrected line carries no date, so every other chat is unchanged.
pub fn _put_right(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_fixed = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_old = V::Undef;
    let mut v_found = V::Undef;
    v_fixed = if rt::isa(&v_memory, &[B::dict]) { rt::get(&{ let o161 = v_memory.clone(); if rt::truthy(&o161) { o161 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 27 /* correction */))? } else { V::None };
    if !rt::isa(&v_fixed, &[B::dict]) {
        return Ok(rt::k(K + 14).clone());
    }
    v_sentence = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o162 = rt::get(&v_fixed, rt::k(K + 28 /* sentence */))?; if rt::truthy(&o162) { o162 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    v_old = self::_plain(&[rt::get(&v_fixed, rt::k(K + 29 /* from */))?])?;
    if (!rt::truthy(&v_sentence) || !rt::truthy(&v_old)) {
        return Ok(rt::k(K + 14).clone());
    }
    v_found = rt::add(&rt::b(B::list, &[rt::method(&rt::g(n::G_FUTURE), "finditer", &[v_sentence.clone()], &[])?], &[])?, &rt::b(B::list, &[rt::method(&rt::g(n::G_SHORT_DATE), "finditer", &[v_sentence.clone()], &[])?], &[])?)?;
    if !rt::truthy(&v_found) {
        return Ok(rt::k(K + 14).clone());
    }
    return Ok(V::tuple(vec![v_sentence.clone(), v_old.clone()]));
}
static SIG__put_right: rt::Sig = rt::Sig { name: "_put_right", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// A bare date said back the way a date is said: "june" -> "in June", "the 4th" -> "on the
/// 4th", "4th may" -> "on the 4th of may".
///
/// The date is stored the way it was typed, and the answer has to be a date somebody would say,
/// so the joining word is put back on it. A month takes "in" and a day takes "on", which is the
/// same rule `_lead` follows for a date that already had its joining word.
pub fn _a_date_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_phrase = V::Undef;
    let mut v_words = V::Undef;
    let mut v_rest = V::Undef;
    v_phrase = rt::method(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o163 = v_value.clone(); if rt::truthy(&o163) { o163 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?, "strip", &[rt::k(K + 30 /*  .,!? */).clone()], &[])?;
    v_words = rt::split(&rt::lower(&v_phrase)?)?;
    if !rt::truthy(&v_words) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if (rt::ge(&V::int(rt::len(&v_words)?), &V::Int(2))? && rt::truthy(&rt::b(B::re_fullmatch, &[rt::k(K + 31 /* \\d{1,2}(?:st|nd|rd|th)? */).clone(), rt::index(&v_words, &V::Int(0))?], &[])?) && (rt::contains(&rt::g(n::G_MONTHS), &rt::index(&v_words, &V::Int(1))?)? || (rt::gt(&V::int(rt::len(&v_words)?), &V::Int(2))? && rt::eq_str(&rt::index(&v_words, &V::Int(1))?, "of")))) {
        v_rest = if rt::contains(&rt::g(n::G_MONTHS), &rt::index(&v_words, &V::Int(1))?)? { rt::method(rt::k(K + 0 /*   */), "join", &[rt::slice(&v_words, &V::Int(1), &V::None, &V::None)?], &[])? } else { rt::method(rt::k(K + 0 /*   */), "join", &[rt::slice(&v_words, &V::Int(2), &V::None, &V::None)?], &[])? };
        return Ok(rt::add(&rt::add(&rt::add(rt::k(K + 33 /* on the  */), &rt::index(&v_words, &V::Int(0))?)?, rt::k(K + 34 /*  of  */))?, &v_rest)?);
    }
    if (rt::contains(&rt::g(n::G_MONTHS), &rt::index(&v_words, &V::Int(0))?)? || rt::contains(rt::k(K + 21), &rt::index(&v_words, &V::Int(0))?)?) {
        return Ok(rt::add(rt::k(K + 22 /* in  */), &v_phrase)?);
    }
    return Ok(rt::add(rt::k(K + 17 /* on  */), &v_phrase)?);
}
static SIG__a_date_said: rt::Sig = rt::Sig { name: "_a_date_said", params: &["value"], positional: 1, vararg: false, kwarg: false };

/// True when the two words are the same word, with or without a verb ending on it.
pub fn _same(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_other = a[1].clone();
    let p164_0 = rt::lower(&v_word)?;
    let p164_1 = rt::lower(&v_other)?;
    v_word = p164_0;
    v_other = p164_1;
    if (rt::eq(&v_word, &v_other) || rt::meets(&crate::memory::topics::forms(&[v_word.clone()])?, &crate::memory::topics::forms(&[v_other.clone()])?)?) {
        return Ok(V::Bool(true));
    }
    if rt::eq(&self::_root(&[v_word.clone()])?, &self::_root(&[v_other.clone()])?) {
        return Ok(V::Bool(true));
    }
    if (rt::eq(&self::_a_plural_stem(&[v_word.clone()])?, &v_other) || rt::eq(&v_word, &self::_a_plural_stem(&[v_other.clone()])?)) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::contains(&rt::method(&rt::g(n::G_SAME_THING), "get", &[v_word.clone(), rt::k(K + 35).clone()], &[])?, &v_other)? || rt::contains(&rt::method(&rt::g(n::G_SAME_THING), "get", &[v_other.clone(), rt::k(K + 35).clone()], &[])?, &v_word)?)));
}
static SIG__same: rt::Sig = rt::Sig { name: "_same", params: &["word", "other"], positional: 2, vararg: false, kwarg: false };

pub fn _root(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_ending = V::Undef;
    'l166: for x165 in rt::iter(rt::k(K + 36))? {
        v_ending = x165;
        if (rt::truthy(&rt::method(&v_word, "endswith", &[v_ending.clone()], &[])?) && rt::ge(&rt::sub(&V::int(rt::len(&v_word)?), &V::int(rt::len(&v_ending)?))?, &V::Int(2))?) {
            return Ok(rt::slice(&v_word, &V::None, &rt::neg(&V::int(rt::len(&v_ending)?))?, &V::None)?);
        }
    }
    return Ok(v_word.clone());
}
static SIG__root: rt::Sig = rt::Sig { name: "_root", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The word without a plural "s", or "" when there is none to take off.
pub fn _a_plural_stem(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    if (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(3))? && rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 26 /* s */).clone()], &[])?) && !rt::truthy(&rt::method(&v_word, "endswith", &[rt::g(n::G_NOT_A_PLURAL)], &[])?)) {
        return Ok(rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?);
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__a_plural_stem: rt::Sig = rt::Sig { name: "_a_plural_stem", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The part of a plan an ask names on its own, as a whole sentence, or "".
///
/// "where are we going again" after "we're off to portugal in august" is "Portugal.", and
/// "which month are we going" is "In August.". The plan read out whole is right and is what the
/// bot said the turn before, so a person asking for a part gets the part. "" means the ask names
/// a part this plan does not carry (a where ask on a plan with no place, a month ask on a plan
/// with only a day), and the caller keeps its own answer.
///
/// `line` is the sentence the plan was said in, when the store can find it. A plan is kept
/// without its verb ("house in june"), and only that sentence can say whether anybody is going
/// anywhere: it is where the place after "to" comes from. `is_a_place` is the caller's own
/// reading of a place (the store has one), used to tell a place named on its own ("Portugal",
/// "Bristol") from the object of a verb kept without it ("House").
pub fn the_part_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_plan = a[0].clone();
    let mut v_low = a[1].clone();
    let mut v_line = a[2].clone();
    let mut v_is_a_place = a[3].clone();
    let mut v_text = V::Undef;
    let mut v_ask = V::Undef;
    let mut v_spans = V::Undef;
    let mut v_place = V::Undef;
    let mut v_when = V::Undef;
    v_text = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o167 = v_plan.clone(); if rt::truthy(&o167) { o167 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    v_ask = rt::str(&{ let o168 = v_low.clone(); if rt::truthy(&o168) { o168 } else { rt::k(K + 1 /*  */).clone() } });
    if (!rt::truthy(&v_text) || !rt::truthy(&v_ask)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_spans = self::_the_dates_in(&[v_text.clone()])?;
    if rt::truthy(&rt::method(&rt::g(n::G_ASKS_WHERE), "search", &[v_ask.clone()], &[])?) {
        v_place = self::_the_place(&[v_text.clone(), v_line.clone(), v_is_a_place.clone()])?;
        if !rt::truthy(&v_place) {
            return Ok(rt::k(K + 1 /*  */).clone());
        }
        return Ok(rt::add(&self::_a_name(&[v_place.clone()])?, rt::k(K + 37 /* . */))?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_ASKS_WHEN), "search", &[v_ask.clone()], &[])?) {
        v_when = self::_the_date_asked(&[v_ask.clone(), V::list({ let mut l169: Vec<V> = Vec::new();
        for x170 in rt::iter(&v_spans)? {
        let u171 = rt::unpack(&x170, 3)?;
        let v__ = u171[0].clone();
        let v__ = u171[1].clone();
        let v_said = u171[2].clone();
        l169.push(v_said.clone());
        }
l169 })])?;
        return Ok(if rt::truthy(&v_when) { self::_sentence(&[v_when.clone()])? } else { rt::k(K + 1 /*  */).clone() });
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG_the_part_asked: rt::Sig = rt::Sig { name: "the_part_asked", params: &["plan", "low", "line", "is_a_place"], positional: 4, vararg: false, kwarg: false };

/// The place a plan carries, said the way the person said it, or "" when it has none.
///
/// The sentence the plan came from is asked first, because it still has the verb that makes the
/// place one ("i'm going to the gym tomorrow" -> "the gym"). The plan on its own is used only
/// when what is left of it is a place by the caller's own reading ("Portugal in august" ->
/// "Portugal"), which is how the store keeps a place it lifted out of a trip; "house in june"
/// is the object of a move, and a where ask about it keeps the plan sentence.
pub fn _the_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_plan = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_is_a_place = a[2].clone();
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    let mut v_place = V::Undef;
    let mut v_cut = V::Undef;
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o172 = v_line.clone(); if rt::truthy(&o172) { o172 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    if rt::truthy(&v_said) {
        v_found = rt::method(&rt::g(n::G_GOES_TO), "search", &[v_said.clone()], &[])?;
        if rt::truthy(&v_found) {
            v_place = self::_without_the_date(&[rt::method(&v_found, "group", &[V::Int(1)], &[])?])?;
            v_place = rt::method(&rt::method(&rt::g(n::G_TRAILING_JOINER), "sub", &[rt::k(K + 1 /*  */).clone(), v_place.clone()], &[])?, "strip", &[rt::k(K + 38 /*  .,;:!?- */).clone()], &[])?;
            if rt::truthy(&self::_names_a_place(&[v_place.clone()])?) {
                return Ok(v_place.clone());
            }
        }
    }
    v_place = self::_without_the_date(&[v_plan.clone()])?;
    v_place = rt::method(&rt::method(&rt::g(n::G_TRAILING_JOINER), "sub", &[rt::k(K + 1 /*  */).clone(), v_place.clone()], &[])?, "strip", &[rt::k(K + 38 /*  .,;:!?- */).clone()], &[])?;
    v_cut = rt::method(&rt::g(n::G_PLACE_PREP), "search", &[v_place.clone()], &[])?;
    if rt::truthy(&v_cut) {
        v_place = rt::method(&rt::method(&v_cut, "group", &[V::Int(1)], &[])?, "strip", &[rt::k(K + 38 /*  .,;:!?- */).clone()], &[])?;
    }
    if !rt::truthy(&self::_names_a_place(&[v_place.clone()])?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if (!rt::is_none(&v_is_a_place) && !rt::truthy(&rt::call(&v_is_a_place.clone(), &[v_place.clone()], &[])?)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    return Ok(v_place.clone());
}
static SIG__the_place: rt::Sig = rt::Sig { name: "_the_place", params: &["plan", "line", "is_a_place"], positional: 3, vararg: false, kwarg: false };

/// A place said as a name: "new york" -> "New York", "the gym" -> "The gym".
///
/// A name of more than one word with no small word in it is a proper name and is written in
/// title case ("New York"); everything else keeps its own capitals and takes one on the first
/// letter, so "the gym" is not "The Gym".
pub fn _a_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_place = a[0].clone();
    let mut v_small = V::Undef;
    let mut v_words = V::Undef;
    let mut v_title = V::Undef;
    let mut v_out = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_word = V::Undef;
    v_small = rt::b(B::frozenset, &[rt::split(rt::k(K + 39 /* the a an of and in on at for to */))?], &[])?;
    v_words = rt::split(&v_place)?;
    v_title = V::Bool((rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))? && !{ let mut r175 = false;
    'g175: for x176 in rt::iter(&v_words)? {
    let v_word = x176;
    if rt::contains(&v_small, &rt::lower(&v_word)?)? { r175 = true; break 'g175; }
    }
r175 }));
    v_out = V::list(vec![]);
    'l178: for x177 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w179 = x177;
        let u179 = rt::unpack(&w179, 2)?;
        v_turn = u179[0].clone();
        v_word = u179[1].clone();
        if (rt::truthy(&rt::method(&rt::slice(&v_word, &V::None, &V::Int(1), &V::None)?, "isalpha", &[], &[])?) && (rt::eq(&v_turn, &V::Int(0)) || rt::truthy(&v_title))) {
            v_word = rt::add(&rt::method(&rt::slice(&v_word, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_word, &V::Int(1), &V::None, &V::None)?)?;
        }
        let _ = rt::method(&v_out, "append", &[v_word.clone()], &[])?;
    }
    return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[v_out.clone()], &[])?);
}
static SIG__a_name: rt::Sig = rt::Sig { name: "_a_name", params: &["place"], positional: 1, vararg: false, kwarg: false };

/// A phrase with every date taken out of it: "portugal in august" -> "portugal".
pub fn _without_the_date(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_start = V::Undef;
    let mut v_end = V::Undef;
    let mut v__ = V::Undef;
    v_out = rt::str(&{ let o180 = v_text.clone(); if rt::truthy(&o180) { o180 } else { rt::k(K + 1 /*  */).clone() } });
    'l182: for x181 in rt::iter(&rt::b(B::reversed, &[self::_the_dates_in(&[v_out.clone()])?], &[])?)? {
        let w183 = x181;
        let u183 = rt::unpack(&w183, 3)?;
        v_start = u183[0].clone();
        v_end = u183[1].clone();
        v__ = u183[2].clone();
        v_out = rt::add(&rt::add(&rt::slice(&v_out, &V::None, &v_start, &V::None)?, rt::k(K + 0 /*   */))?, &rt::slice(&v_out, &v_end, &V::None, &V::None)?)?;
    }
    return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&v_out)?], &[])?);
}
static SIG__without_the_date: rt::Sig = rt::Sig { name: "_without_the_date", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when a phrase left over from a plan is a place and not the remains of a sentence.
pub fn _names_a_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_place = a[0].clone();
    let mut v_plain = V::Undef;
    let mut v_words = V::Undef;
    if (!rt::truthy(&v_place) || !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 40 /* [a-z] */).clone(), v_place.clone(), V::Int(2)], &[])?)) {
        return Ok(V::Bool(false));
    }
    v_plain = rt::method(&rt::lower(&v_place)?, "strip", &[rt::k(K + 38 /*  .,;:!?- */).clone()], &[])?;
    if rt::contains(&rt::g(n::G_NO_PLACE), &v_plain)? {
        return Ok(V::Bool(false));
    }
    v_words = rt::b(B::re_findall, &[rt::k(K + 4 /* [a-z']+ */).clone(), v_plain.clone()], &[])?;
    if (!rt::truthy(&v_words) || rt::meets(&rt::b(B::set, &[v_words.clone()], &[])?, &rt::g(n::G_A_VERB))?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&rt::b(B::re_search, &[rt::k(K + 41 /* \\b(?:is|are|was|were|am|and|with|for|about)\\b */).clone(), v_plain.clone()], &[])?)));
}
static SIG__names_a_place: rt::Sig = rt::Sig { name: "_names_a_place", params: &["place"], positional: 1, vararg: false, kwarg: false };

/// Every date in a piece of a line, in the order it is said, with where it sits.
pub fn _the_dates_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_found = V::Undef;
    v_out = V::list(vec![]);
    'l185: for x184 in rt::iter(&V::tuple(vec![rt::g(n::G_FUTURE), rt::g(n::G_SHORT_DATE), rt::g(n::G_PAST_WHEN)]))? {
        v_pattern = x184;
        'l187: for x186 in rt::iter(&rt::method(&v_pattern, "finditer", &[v_text.clone()], &[])?)? {
            v_found = x186;
            if { let mut r188 = false;
            'g188: for x189 in rt::iter(&v_out)? {
            let u190 = rt::unpack(&x189, 3)?;
            let v_start = u190[0].clone();
            let v_end = u190[1].clone();
            let v__ = u190[2].clone();
            if (rt::lt(&rt::method(&v_found, "start", &[], &[])?, &v_end)? && rt::lt(&v_start, &rt::method(&v_found, "end", &[], &[])?)?) { r188 = true; break 'g188; }
            }
r188 } {
                continue 'l187;
            }
            let _ = rt::method(&v_out, "append", &[V::tuple(vec![rt::method(&v_found, "start", &[], &[])?, rt::method(&v_found, "end", &[], &[])?, rt::method(&v_found, "group", &[V::Int(0)], &[])?])], &[])?;
        }
    }
    let _ = rt::method(&v_out, "sort", &[], &[])?;
    return Ok(v_out.clone());
}
static SIG__the_dates_in: rt::Sig = rt::Sig { name: "_the_dates_in", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The date the ask names the kind of: the month it asks for, the day it asks for.
pub fn _the_date_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_ask = a[0].clone();
    let mut v_dates = a[1].clone();
    let mut v_when = V::Undef;
    let mut v_plain = V::Undef;
    let mut v_words = V::Undef;
    'l192: for x191 in rt::iter(&rt::b(B::reversed, &[v_dates.clone()], &[])?)? {
        v_when = x191;
        v_plain = rt::lower(&self::_plain(&[v_when.clone()])?)?;
        v_words = rt::b(B::set, &[rt::split(&v_plain)?], &[])?;
        if (rt::truthy(&rt::method(&rt::g(n::G_ASKS_THE_MONTH), "search", &[v_ask.clone()], &[])?) && !rt::meets(&v_words, &rt::g(n::G_MONTHS))?) {
            continue 'l192;
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_ASKS_THE_DAY), "search", &[v_ask.clone()], &[])?) && !(rt::meets(&v_words, &rt::g(n::G_DAYS))? || rt::truthy(&rt::b(B::re_search, &[rt::k(K + 42 /* \\d */).clone(), v_plain.clone()], &[])?))) {
            continue 'l192;
        }
        return Ok(v_when.clone());
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__the_date_asked: rt::Sig = rt::Sig { name: "_the_date_asked", params: &["ask", "dates"], positional: 2, vararg: false, kwarg: false };

/// Whether the thing the person asks about has happened, from the line that dated it.
pub fn already_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_words = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_said = V::Undef;
    let mut v_spans = V::Undef;
    let mut v_when = V::Undef;
    let mut v_plain = V::Undef;
    let mut v_said_when = V::Undef;
    v_line = rt::str(&{ let o193 = v_text.clone(); if rt::truthy(&o193) { o193 } else { rt::k(K + 1 /*  */).clone() } });
    if (!rt::truthy(&rt::method(&rt::g(n::G_ALREADY_DONE_ASK), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_WHEN_ASK), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_SAYS_IT_AGAIN), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_HOW_OFTEN), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_NOT_A_DATE_TO_GIVE), "search", &[v_line.clone()], &[])?) {
        return Ok(V::None);
    }
    v_words = V::list({ let mut l194: Vec<V> = Vec::new();
    for x195 in rt::iter(&crate::memory::topics::content(&[v_line.clone()])?)? {
    let v_word = x195;
    if !!rt::contains(&rt::g(n::G_ASK_THROWS), &v_word)? { continue; }
    l194.push(v_word.clone());
    }
l194 });
    v_asked = V::list({ let mut l196: Vec<V> = Vec::new();
    for x197 in rt::iter(&v_words)? {
    let v_word = x197;
    if !!rt::contains(&rt::g(n::G_TRIP_WORDS), &v_word)? { continue; }
    l196.push(v_word.clone());
    }
l196 });
    'l199: for x198 in rt::iter(&rt::slice(&self::_dated(&[v_memory.clone()])?, &V::None, &V::Int(2), &V::None)?)? {
        let w200 = x198;
        let u200 = rt::unpack(&w200, 2)?;
        v_said = u200[0].clone();
        v_spans = u200[1].clone();
        if (rt::truthy(&rt::method(&rt::g(n::G_NOT_A_DATE_TO_GIVE), "search", &[v_said.clone()], &[])?) || !rt::truthy(&self::_said_in_the_last_few_turns(&[v_memory.clone(), v_said.clone()])?)) {
            continue 'l199;
        }
        v_when = { let o201 = if rt::truthy(&v_asked) { self::_time_for(&[v_asked.clone(), v_said.clone(), v_spans.clone()])? } else { rt::k(K + 1 /*  */).clone() }; if rt::truthy(&o201) { o201 } else { if rt::truthy(&v_spans) { rt::index(&rt::index(&v_spans, &V::Int(-1))?, &V::Int(0))? } else { rt::k(K + 1 /*  */).clone() } } };
        if !rt::truthy(&v_when) {
            continue 'l199;
        }
        v_plain = rt::split(&self::_plain(&[v_when.clone()])?)?;
        if rt::truthy(&self::_has_happened(&[v_said.clone()])?) {
            if (rt::truthy(&v_plain) && (rt::contains(&rt::g(n::G_MONTHS), &rt::index(&v_plain, &V::Int(0))?)? || rt::contains(&rt::g(n::G_DAYS), &rt::index(&v_plain, &V::Int(0))?)?)) {
                return Ok(rt::add(rt::k(K + 43 /* Yes - that was in  */), &self::_sentence(&[v_when.clone()])?)?);
            }
            v_said_when = self::_sentence(&[v_when.clone()])?;
            return Ok(rt::add(&rt::add(rt::k(K + 44 /* Yes - that was  */), &rt::lower(&rt::slice(&v_said_when, &V::None, &V::Int(1), &V::None)?)?)?, &rt::slice(&v_said_when, &V::Int(1), &V::None, &V::None)?)?);
        }
        if (rt::truthy(&v_plain) && (rt::contains(&rt::g(n::G_MONTHS), &rt::index(&v_plain, &V::Int(0))?)? || rt::contains(&rt::g(n::G_DAYS), &rt::index(&v_plain, &V::Int(0))?)?)) {
            return Ok(rt::add(rt::k(K + 45 /* No - that's in  */), &self::_sentence(&[v_when.clone()])?)?);
        }
        v_said_when = self::_sentence(&[v_when.clone()])?;
        return Ok(rt::add(&rt::add(rt::k(K + 46 /* No - that's  */), &rt::lower(&rt::slice(&v_said_when, &V::None, &V::Int(1), &V::None)?)?)?, &rt::slice(&v_said_when, &V::Int(1), &V::None, &V::None)?)?);
    }
    return Ok(V::None);
}
static SIG_already_answer: rt::Sig = rt::Sig { name: "already_answer", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether the line that gave the date says the thing is behind the person, not ahead.
pub fn _has_happened(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    v_said = rt::str(&{ let o202 = v_said.clone(); if rt::truthy(&o202) { o202 } else { rt::k(K + 1 /*  */).clone() } });
    if rt::truthy(&rt::method(&rt::g(n::G_SAYS_IT_IS_COMING), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_GOING_ON), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_WAS_GOING_ON), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(self::_said_in_the_past(&[v_said.clone()])?);
}
static SIG__has_happened: rt::Sig = rt::Sig { name: "_has_happened", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// A date the line says has already happened: "in june" -> "That was in June."
pub fn _was_sentence(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_when = a[0].clone();
    let mut v_plain = V::Undef;
    let mut v_said = V::Undef;
    v_plain = rt::split(&self::_plain(&[v_when.clone()])?)?;
    if (rt::truthy(&v_plain) && (rt::contains(&rt::g(n::G_MONTHS), &rt::index(&v_plain, &V::Int(0))?)? || rt::contains(&rt::g(n::G_DAYS), &rt::index(&v_plain, &V::Int(0))?)?)) {
        return Ok(rt::add(rt::k(K + 47 /* That was in  */), &self::_sentence(&[v_when.clone()])?)?);
    }
    v_said = self::_sentence(&[v_when.clone()])?;
    return Ok(rt::add(&rt::add(rt::k(K + 48 /* That was  */), &rt::lower(&rt::slice(&v_said, &V::None, &V::Int(1), &V::None)?)?)?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?);
}
static SIG__was_sentence: rt::Sig = rt::Sig { name: "_was_sentence", params: &["when"], positional: 1, vararg: false, kwarg: false };

/// A date said on its own: "in march" -> "In March."
pub fn _sentence(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_when = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_word = V::Undef;
    let mut v_low = V::Undef;
    let mut v_said = V::Undef;
    v_out = V::list(vec![]);
    'l204: for x203 in rt::iter(&rt::split(&v_when)?)? {
        v_word = x203;
        v_low = rt::method(&rt::lower(&v_word)?, "strip", &[rt::k(K + 49 /* ,;: */).clone()], &[])?;
        if (rt::contains(&rt::g(n::G_MONTHS), &v_low)? || rt::contains(&rt::g(n::G_DAYS), &v_low)?) {
            v_word = rt::add(&rt::method(&rt::slice(&v_word, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_word, &V::Int(1), &V::None, &V::None)?)?;
        }
        let _ = rt::method(&v_out, "append", &[v_word.clone()], &[])?;
    }
    v_said = rt::method(&rt::method(rt::k(K + 0 /*   */), "join", &[v_out.clone()], &[])?, "rstrip", &[rt::k(K + 50 /*  . */).clone()], &[])?;
    return Ok(rt::add(&rt::add(&rt::method(&rt::slice(&v_said, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?, rt::k(K + 37 /* . */))?);
}
static SIG__sentence: rt::Sig = rt::Sig { name: "_sentence", params: &["when"], positional: 1, vararg: false, kwarg: false };

/// The length said for the thing the ask names, or "" when no recent line gives one.
///
/// Only a line that is still one of the last few things they said counts, and the ask has to name
/// that line's thing - or point back at it ("how long have i got", "how many weeks left") - so a
/// length said about one thing is not handed to an ask about another. Nothing here counts
/// calendar days: the line gave a length, not a date, so the answer is that length said back and
/// the honest note that it was measured from when they said it.
pub fn _the_interval_it_means(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said_lines = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_named = V::Undef;
    let mut v_points_back = V::Undef;
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    let mut v_line_words = V::Undef;
    let mut v_length = V::Undef;
    v_said_lines = V::list({ let mut l205: Vec<V> = Vec::new();
    for x206 in rt::iter(&rt::slice(&{ let o207 = rt::get(&v_memory, rt::k(K + 5 /* turns */))?; if rt::truthy(&o207) { o207 } else { V::list(vec![]) } }, &rt::neg(&rt::g(n::G_BACK_TURNS))?, &V::None, &V::None)?)? {
    let v_turn = x206;
    l205.push(self::_said_before_now(&[v_memory.clone(), v_turn.clone()])?);
    }
l205 });
    v_said_lines = V::list({ let mut l208: Vec<V> = Vec::new();
    for x209 in rt::iter(&v_said_lines)? {
    let v_said = x209;
    if !rt::truthy(&v_said) { continue; }
    l208.push(v_said.clone());
    }
l208 });
    if !rt::truthy(&v_said_lines) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_asked = V::list({ let mut l210: Vec<V> = Vec::new();
    for x211 in rt::iter(&crate::memory::topics::content(&[v_line.clone()])?)? {
    let v_word = x211;
    if !(!rt::contains(&rt::g(n::G_ASK_THROWS), &v_word)? && !rt::contains(&rt::g(n::G_UNTIL_THROWS), &v_word)?) { continue; }
    l210.push(v_word.clone());
    }
l210 });
    v_named = V::list({ let mut l212: Vec<V> = Vec::new();
    for x213 in rt::iter(&v_asked)? {
    let v_word = x213;
    if !!rt::contains(&rt::g(n::G_TRIP_WORDS), &v_word)? { continue; }
    l212.push(v_word.clone());
    }
l212 });
    v_points_back = { let o214 = self::_points_back(&[v_line.clone()])?; if rt::truthy(&o214) { o214 } else { V::Bool(!rt::truthy(&v_asked)) } };
    'l216: for x215 in rt::iter(&rt::b(B::reversed, &[v_said_lines.clone()], &[])?)? {
        v_said = x215;
        v_found = rt::method(&rt::g(n::G_AN_INTERVAL_AHEAD), "search", &[v_said.clone()], &[])?;
        if !rt::truthy(&v_found) {
            continue 'l216;
        }
        if (rt::truthy(&rt::method(&rt::lower(&rt::method(&v_found, "group", &[rt::k(K + 51 /* unit */).clone()], &[])?)?, "endswith", &[rt::k(K + 52).clone()], &[])?) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 53 /* \\b(?:ago|since)\\b */).clone(), v_said.clone(), V::Int(2)], &[])?)) {
            continue 'l216;
        }
        if (!rt::truthy(&v_points_back) && rt::truthy(&v_named)) {
            v_line_words = rt::b(B::set, &[crate::memory::topics::content(&[v_said.clone()])?], &[])?;
            if !{ let mut r217 = false;
            'g217: for x218 in rt::iter(&v_named)? {
            let v_word = x218;
            for x219 in rt::iter(&v_line_words)? {
            let v_other = x219;
            if rt::truthy(&self::_same(&[v_word.clone(), v_other.clone()])?) { r217 = true; break 'g217; }
            }
            }
r217 } {
                continue 'l216;
            }
        }
        v_length = rt::method(rt::k(K + 0 /*   */), "join", &[rt::slice(&rt::split(&rt::method(&v_found, "group", &[V::Int(0)], &[])?)?, &V::Int(1), &V::None, &V::None)?], &[])?;
        return Ok({ let mut s220 = String::new(); s220.push_str("You said "); rt::push_str(&mut s220, &v_length); s220.push_str(", so a little less than that by now."); V::from(s220) });
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__the_interval_it_means: rt::Sig = rt::Sig { name: "_the_interval_it_means", params: &["line", "memory"], positional: 2, vararg: false, kwarg: false };

/// The line the person typed on that turn, or "" when it is the bot's own turn.
pub fn _said_before_now(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turn = a[1].clone();
    let mut v_said = V::Undef;
    v_said = if rt::isa(&v_turn, &[B::dict]) { rt::get(&v_turn, rt::k(K + 6 /* user */))? } else { V::None };
    return Ok(if rt::isa(&v_said, &[B::str]) { rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&v_said)?], &[])? } else { rt::k(K + 1 /*  */).clone() });
}
static SIG__said_before_now: rt::Sig = rt::Sig { name: "_said_before_now", params: &["memory", "turn"], positional: 2, vararg: false, kwarg: false };

/// Whether the line the date came from says the thing has already happened.
pub fn _said_in_the_past(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::str(&{ let o221 = v_line.clone(); if rt::truthy(&o221) { o221 } else { rt::k(K + 1 /*  */).clone() } });
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_SAID_IN_THE_PAST), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_NOT_IN_THE_PAST), "search", &[v_said.clone()], &[])?))));
}
static SIG__said_in_the_past: rt::Sig = rt::Sig { name: "_said_in_the_past", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// Whether the line says a trip or a journey to a place of its own.
pub fn _a_trip_is_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_dated = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_place = V::Undef;
    let mut v_word = V::Undef;
    v_words = rt::b(B::re_findall, &[rt::k(K + 4 /* [a-z']+ */).clone(), rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o222 = v_dated.clone(); if rt::truthy(&o222) { o222 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?], &[])?;
    if { let mut r223 = false;
    'g223: for x224 in rt::iter(&v_words)? {
    let v_word = x224;
    if rt::contains(&rt::g(n::G_A_TRIP_SAID), &v_word)? { r223 = true; break 'g223; }
    }
r223 } {
        return Ok(V::Bool(true));
    }
    'l226: for x225 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w227 = x225;
        let u227 = rt::unpack(&w227, 2)?;
        v_place = u227[0].clone();
        v_word = u227[1].clone();
        if (rt::contains(&rt::g(n::G_A_GOING), &v_word)? && rt::lt(&rt::add(&v_place, &V::Int(2))?, &V::int(rt::len(&v_words)?))? && rt::eq_str(&rt::index(&v_words, &rt::add(&v_place, &V::Int(1))?)?, "to")) {
            if !rt::contains(&rt::g(n::G_NOT_A_PLACE), &rt::index(&v_words, &rt::add(&v_place, &V::Int(2))?)?)? {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_trip_is_named: rt::Sig = rt::Sig { name: "_a_trip_is_named", params: &["dated"], positional: 1, vararg: false, kwarg: false };

/// Whether a bare unit ask is about a length, not a countdown.
pub fn _a_bare_unit_ask_wants_a_length(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_dated = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_day = V::Undef;
    let mut v_kind = V::Undef;
    v_said = rt::str(&{ let o228 = v_line.clone(); if rt::truthy(&o228) { o228 } else { rt::k(K + 1 /*  */).clone() } });
    if rt::truthy(&rt::method(&rt::g(n::G_A_COUNT_TAIL), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_dated = rt::str(&{ let o229 = v_dated.clone(); if rt::truthy(&o229) { o229 } else { rt::k(K + 1 /*  */).clone() } });
    if rt::truthy(&rt::method(&rt::g(n::G_A_LENGTH_IN_THE_LINE), "search", &[v_dated.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 55 /* \\bdays?\\b */).clone(), v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    let w230 = self::_the_day(&[v_dated.clone(), V::None])?;
    let u230 = rt::unpack(&w230, 2)?;
    v_day = u230[0].clone();
    v_kind = u230[1].clone();
    if (!rt::is_none(&v_day) && !rt::eq_str(&v_kind, "month")) {
        return Ok(V::Bool(false));
    }
    return Ok(self::_a_trip_is_named(&[v_dated.clone()])?);
}
static SIG__a_bare_unit_ask_wants_a_length: rt::Sig = rt::Sig { name: "_a_bare_unit_ask_wants_a_length", params: &["line", "dated"], positional: 2, vararg: false, kwarg: false };

/// Whether the line asks how long until something, a bare unit ask counting as one.
pub fn until_ask_matches(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_again = a[1].clone();
    if rt::is_none(&v_again) {
        v_again = rt::method(&rt::g(n::G_BARE_UNIT_ASK), "match", &[rt::str(&{ let o231 = v_line.clone(); if rt::truthy(&o231) { o231 } else { rt::k(K + 1 /*  */).clone() } })], &[])?;
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_UNTIL_ASK), "search", &[v_line.clone()], &[])?) || rt::truthy(&v_again))));
}
static SIG_until_ask_matches: rt::Sig = rt::Sig { name: "until_ask_matches", params: &["line", "again"], positional: 2, vararg: false, kwarg: false };

/// The day these replies count from. A plain function so a test can stand still.
pub fn _today(a: &[V]) -> R {
    let _depth = rt::enter()?;
    return Ok(rt::b(B::datetime_today, &[], &[])?);
}
static SIG__today: rt::Sig = rt::Sig { name: "_today", params: &[], positional: 0, vararg: false, kwarg: false };

/// How long until the thing the line asks about, or None when no line dates it.
///
/// Every line is offered this: the ask has to be a how-long-until ask and a dated line has to be
/// in the last few turns, and anything else falls through untouched.
pub fn until_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_again = V::Undef;
    let mut v_when = V::Undef;
    let mut v_dated = V::Undef;
    let mut v_month = V::Undef;
    let mut v_day = V::Undef;
    let mut v_kind = V::Undef;
    v_line = rt::str(&{ let o232 = v_text.clone(); if rt::truthy(&o232) { o232 } else { rt::k(K + 1 /*  */).clone() } });
    v_again = rt::method(&rt::g(n::G_BARE_UNIT_ASK), "match", &[v_line.clone()], &[])?;
    if (!rt::truthy(&self::until_ask_matches(&[v_line.clone(), v_again.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G_WHEN_SAID), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_NOT_A_DATE_TO_GIVE), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_THEIR_OWN_DEATH), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_UNTIL_A_LEARNING), "search", &[v_line.clone()], &[])?) {
        return Ok(V::None);
    }
    let w233 = self::_the_date_it_means(&[if rt::truthy(&v_again) { rt::k(K + 57 /* how long until that */).clone() } else { v_line.clone() }, v_memory.clone()])?;
    let u233 = rt::unpack(&w233, 2)?;
    v_when = u233[0].clone();
    v_dated = u233[1].clone();
    if !rt::truthy(&v_when) {
        return Ok({ let o234 = self::_the_interval_it_means(&[v_line.clone(), v_memory.clone()])?; if rt::truthy(&o234) { o234 } else { V::None } });
    }
    if (rt::truthy(&v_again) && rt::truthy(&self::_a_bare_unit_ask_wants_a_length(&[v_line.clone(), v_dated.clone()])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_AN_INTERVAL_AHEAD), "search", &[v_when.clone()], &[])?) {
        return Ok({ let o235 = self::_the_interval_it_means(&[v_line.clone(), v_memory.clone()])?; if rt::truthy(&o235) { o235 } else { V::None } });
    }
    v_month = rt::k(K + 1 /*  */).clone();
    if rt::truthy(&self::_a_day_but_no_month(&[v_when.clone()])?) {
        v_month = self::_the_month_in_play(&[v_when.clone(), v_memory.clone()])?;
    }
    let w236 = self::_the_day(&[if rt::truthy(&v_month) { rt::add(&rt::add(&v_when, rt::k(K + 0 /*   */))?, &v_month)? } else { v_when.clone() }, V::None])?;
    let u236 = rt::unpack(&w236, 2)?;
    v_day = u236[0].clone();
    v_kind = u236[1].clone();
    if rt::is_none(&v_day) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_said_in_the_past(&[v_dated.clone()])?) {
        if !rt::truthy(&rt::method(&rt::g(n::G_AGO_ASK), "search", &[v_line.clone()], &[])?) {
            return Ok(V::None);
        }
        return Ok(self::_how_long_ago(&[v_day.clone(), v_kind.clone(), v_line.clone()])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_AGO_ASK), "search", &[v_line.clone()], &[])?) {
        return Ok(V::None);
    }
    return Ok(self::_how_long(&[v_day.clone(), v_kind.clone(), v_line.clone()])?);
}
static SIG_until_answer: rt::Sig = rt::Sig { name: "until_answer", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The date words the ask is about, or None. The ask's own body, not a `when` ask.
pub fn _the_date_it_means(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_trip = V::Undef;
    let mut v_said = V::Undef;
    let mut v_spans = V::Undef;
    let mut v_when = V::Undef;
    let mut v_newest = V::Undef;
    v_words = V::list({ let mut l237: Vec<V> = Vec::new();
    for x238 in rt::iter(&crate::memory::topics::content(&[v_line.clone()])?)? {
    let v_word = x238;
    if !(!rt::contains(&rt::g(n::G_ASK_THROWS), &v_word)? && !rt::contains(&rt::g(n::G_UNTIL_THROWS), &v_word)?) { continue; }
    l237.push(v_word.clone());
    }
l237 });
    if (!rt::truthy(&v_words) || rt::truthy(&self::_points_back(&[v_line.clone()])?)) {
        return Ok(self::_the_newest_date(&[v_memory.clone()])?);
    }
    v_asked = V::list({ let mut l239: Vec<V> = Vec::new();
    for x240 in rt::iter(&v_words)? {
    let v_word = x240;
    if !!rt::contains(&rt::g(n::G_TRIP_WORDS), &v_word)? { continue; }
    l239.push(v_word.clone());
    }
l239 });
    v_trip = V::Bool(!rt::eq(&v_asked, &v_words));
    'l242: for x241 in rt::iter(&self::_dated(&[v_memory.clone()])?)? {
        let w243 = x241;
        let u243 = rt::unpack(&w243, 2)?;
        v_said = u243[0].clone();
        v_spans = u243[1].clone();
        if (rt::truthy(&rt::method(&rt::g(n::G_NOT_A_DATE_TO_GIVE), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_THEIR_OWN_DEATH), "search", &[v_said.clone()], &[])?)) {
            continue 'l242;
        }
        if (rt::truthy(&v_trip) && !rt::truthy(&self::_is_a_trip_line(&[v_said.clone()])?)) {
            continue 'l242;
        }
        v_when = self::_time_for(&[v_asked.clone(), v_said.clone(), v_spans.clone()])?;
        if rt::truthy(&v_when) {
            return Ok(V::tuple(vec![v_when.clone(), v_said.clone()]));
        }
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_UNTIL_COUNTDOWN), "search", &[v_line.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_NOT_A_DATE_ASK), "search", &[v_line.clone()], &[])?)) {
        let w244 = self::_the_newest_date(&[v_memory.clone()])?;
        let u244 = rt::unpack(&w244, 2)?;
        v_newest = u244[0].clone();
        v_said = u244[1].clone();
        if (rt::truthy(&v_newest) && rt::truthy(&self::_names_a_thing_of_its_own(&[v_line.clone(), v_said.clone()])?)) {
            return Ok(rt::k(K + 58).clone());
        }
        return Ok(V::tuple(vec![v_newest.clone(), v_said.clone()]));
    }
    return Ok(rt::k(K + 58).clone());
}
static SIG__the_date_it_means: rt::Sig = rt::Sig { name: "_the_date_it_means", params: &["line", "memory"], positional: 2, vararg: false, kwarg: false };

/// The date on the newest line they dated, or None when that line has gone cold.
///
/// A date on a death is not a date to count down to, and a line from ten turns ago is not what
/// "how long till that" means. A date they put right counts as the newest line: the store
/// rewrites those in their own words, so the rewritten line is not among the turns.
pub fn _the_newest_date(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_fixed = V::Undef;
    let mut v__ = V::Undef;
    let mut v_said = V::Undef;
    let mut v_spans = V::Undef;
    let w245 = self::_put_right(&[v_memory.clone()])?;
    let u245 = rt::unpack(&w245, 2)?;
    v_fixed = u245[0].clone();
    v__ = u245[1].clone();
    v_fixed = if rt::truthy(&v_fixed) { rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&v_fixed)?], &[])? } else { rt::k(K + 1 /*  */).clone() };
    'l247: for x246 in rt::iter(&self::_dated(&[v_memory.clone()])?)? {
        let w248 = x246;
        let u248 = rt::unpack(&w248, 2)?;
        v_said = u248[0].clone();
        v_spans = u248[1].clone();
        if (rt::truthy(&rt::method(&rt::g(n::G_NOT_A_DATE_TO_GIVE), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_THEIR_OWN_DEATH), "search", &[v_said.clone()], &[])?)) {
            continue 'l247;
        }
        if (rt::truthy(&self::_said_in_the_last_few_turns(&[v_memory.clone(), v_said.clone()])?) || (rt::truthy(&v_fixed) && rt::eq(&v_said, &v_fixed))) {
            return Ok(V::tuple(vec![rt::index(&rt::index(&v_spans, &V::Int(-1))?, &V::Int(0))?, v_said.clone()]));
        }
        return Ok(rt::k(K + 58).clone());
    }
    return Ok(rt::k(K + 58).clone());
}
static SIG__the_newest_date: rt::Sig = rt::Sig { name: "_the_newest_date", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Whether the date says which day of the month and not which month.
///
/// "on the 12th" is half a date and the month it belongs to is the one in play; "on the 12th of
/// may", "in march", "on monday", "tomorrow" are whole enough to read by themselves.
pub fn _a_day_but_no_month(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_when = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::split(&rt::method(&self::_plain(&[v_when.clone()])?, "replace", &[rt::k(K + 59 /* , */).clone(), rt::k(K + 0 /*   */).clone()], &[])?)?;
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(false));
    }
    if { let mut r249 = false;
    'g249: for x250 in rt::iter(&v_words)? {
    let v_word = x250;
    if (rt::contains(&rt::g(n::G_MONTH_NUMBER), &v_word)? || rt::contains(&rt::g(n::G_WEEKDAY_NUMBER), &v_word)?) { r249 = true; break 'g249; }
    }
r249 } {
        return Ok(V::Bool(false));
    }
    if { let mut r251 = false;
    'g251: for x252 in rt::iter(&v_words)? {
    let v_word = x252;
    if rt::contains(rt::k(K + 60), &v_word)? { r251 = true; break 'g251; }
    }
r251 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r253 = false;
    'g253: for x254 in rt::iter(&v_words)? {
    let v_word = x254;
    if rt::truthy(&rt::b(B::re_fullmatch, &[rt::k(K + 31 /* \\d{1,2}(?:st|nd|rd|th)? */).clone(), v_word.clone()], &[])?) { r253 = true; break 'g253; }
    }
r253 }));
}
static SIG__a_day_but_no_month: rt::Sig = rt::Sig { name: "_a_day_but_no_month", params: &["when"], positional: 1, vararg: false, kwarg: false };

/// The month a recent line named, for a day given on its own ("on the 12th").
///
/// A date is often given in two goes - "we're going to rome in may", then "we fly on the 12th" -
/// and the second line is the same date completed. The month is taken from the newest line that
/// named one, and only while that line is still in play: a month from ten turns ago is a different
/// thing's month, and guessing it would put the count on a day nobody gave.
pub fn _the_month_in_play(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_when = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_month = V::Undef;
    let mut v_said = V::Undef;
    let mut v_spans = V::Undef;
    let mut v_span = V::Undef;
    let mut v_words = V::Undef;
    let mut v_named = V::Undef;
    v_month = rt::k(K + 1 /*  */).clone();
    'l256: for x255 in rt::iter(&self::_dated(&[v_memory.clone()])?)? {
        let w257 = x255;
        let u257 = rt::unpack(&w257, 2)?;
        v_said = u257[0].clone();
        v_spans = u257[1].clone();
        if !rt::truthy(&self::_said_in_the_last_few_turns(&[v_memory.clone(), v_said.clone()])?) {
            break 'l256;
        }
        'l259: for x258 in rt::iter(&v_spans)? {
            v_span = x258;
            v_words = rt::split(&rt::method(&self::_plain(&[rt::index(&v_span, &V::Int(0))?])?, "replace", &[rt::k(K + 59 /* , */).clone(), rt::k(K + 0 /*   */).clone()], &[])?)?;
            if { let mut r260 = false;
            'g260: for x261 in rt::iter(&v_words)? {
            let v_word = x261;
            if rt::contains(&rt::g(n::G_MONTH_NUMBER), &v_word)? { r260 = true; break 'g260; }
            }
r260 } {
                v_named = rt::index(&V::list({ let mut l262: Vec<V> = Vec::new();
                for x263 in rt::iter(&v_words)? {
                let v_word = x263;
                if !rt::contains(&rt::g(n::G_MONTH_NUMBER), &v_word)? { continue; }
                l262.push(v_word.clone());
                }
l262 }), &V::Int(-1))?;
                if !rt::eq(&rt::strip(&self::_plain(&[rt::index(&v_span, &V::Int(0))?])?)?, &rt::strip(&self::_plain(&[v_when.clone()])?)?) {
                    return Ok(v_named.clone());
                }
                v_month = { let o264 = v_month.clone(); if rt::truthy(&o264) { o264 } else { rt::k(K + 1 /*  */).clone() } };
            }
        }
    }
    return Ok(v_month.clone());
}
static SIG__the_month_in_play: rt::Sig = rt::Sig { name: "_the_month_in_play", params: &["when", "memory"], positional: 2, vararg: false, kwarg: false };

pub fn _a_day_number(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_DAY_NUMBER), "match", &[v_word.clone()], &[])?)));
}
static SIG__a_day_number: rt::Sig = rt::Sig { name: "_a_day_number", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The calendar day a date said the short way falls on, and how it was said.
///
/// The kinds are how much of the date the person gave, because the reply says back only that
/// much: a month alone is "sometime in October", a day is "Tuesday 14 October". A date already
/// gone is the next time it comes round, which is how people say "in march" in November.
pub fn _the_day(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_when = a[0].clone();
    let mut v_today = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_month = V::Undef;
    let mut v_day = V::Undef;
    let mut v_weekday = V::Undef;
    let mut v_early = V::Undef;
    let mut v_has_end = V::Undef;
    let mut v_has_next = V::Undef;
    let mut v_has_this = V::Undef;
    let mut v_has_month = V::Undef;
    let mut v_has_week = V::Undef;
    let mut v_dated = V::Undef;
    let mut v_anchored = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_started = V::Undef;
    let mut v_when_day = V::Undef;
    let mut v_ahead = V::Undef;
    let mut v_upcoming = V::Undef;
    let mut v_kind = V::Undef;
    v_today = { let o265 = v_today.clone(); if rt::truthy(&o265) { o265 } else { self::_today(&[])? } };
    v_words = V::list({ let mut l266: Vec<V> = Vec::new();
    for x267 in rt::iter(&rt::split(&rt::method(&self::_plain(&[v_when.clone()])?, "replace", &[rt::k(K + 59 /* , */).clone(), rt::k(K + 0 /*   */).clone()], &[])?)?)? {
    let v_word = x267;
    if !rt::truthy(&v_word) { continue; }
    l266.push(v_word.clone());
    }
l266 });
    let q268 = V::None;
    v_month = q268.clone();
    v_day = q268.clone();
    v_weekday = q268.clone();
    let q269 = V::Bool(false);
    v_early = q269.clone();
    v_has_end = q269.clone();
    v_has_next = q269.clone();
    v_has_this = q269.clone();
    v_has_month = q269.clone();
    v_has_week = q269.clone();
    v_dated = V::Bool(false);
    v_anchored = V::Bool({ let mut r270 = false;
    'g270: for x271 in rt::iter(&v_words)? {
    let v_word = x271;
    if (rt::contains(&rt::g(n::G_MONTH_NUMBER), &v_word)? || rt::contains(&rt::g(n::G_WEEKDAY_NUMBER), &v_word)?) { r270 = true; break 'g270; }
    }
r270 });
    'l273: for x272 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w274 = x272;
        let u274 = rt::unpack(&w274, 2)?;
        v_index = u274[0].clone();
        v_word = u274[1].clone();
        if !rt::truthy(&v_dated) {
            v_started = V::Bool(rt::contains(&rt::g(n::G_A_DATE_ITSELF), &v_word)?);
            if (!rt::truthy(&v_started) && rt::truthy(&self::_a_day_number(&[v_word.clone()])?)) {
                v_started = { let o277 = v_anchored.clone(); if rt::truthy(&o277) { o277 } else { V::Bool(!rt::truthy(&V::list({ let mut l275: Vec<V> = Vec::new();
                for x276 in rt::iter(&rt::slice(&v_words, &V::None, &v_index, &V::None)?)? {
                let v_word = x276;
                if !!rt::contains(&rt::g(n::G_FILLER), &v_word)? { continue; }
                l275.push(v_word.clone());
                }
l275 }))) } };
            }
            if !rt::truthy(&v_started) {
                continue 'l273;
            }
        }
        v_dated = V::Bool(true);
        if rt::contains(&rt::g(n::G_MONTH_NUMBER), &v_word)? {
            v_month = rt::index(&rt::g(n::G_MONTH_NUMBER), &v_word)?;
        } else {
            if rt::contains(&rt::g(n::G_WEEKDAY_NUMBER), &v_word)? {
                v_weekday = rt::index(&rt::g(n::G_WEEKDAY_NUMBER), &v_word)?;
            } else {
                if rt::contains(rt::k(K + 21), &v_word)? {
                    v_early = V::Bool(true);
                    v_day = rt::index(&{ let mut d278 = rt::Dict::default();
rt::dict_put(&mut d278, rt::k(K + 61 /* early */).clone(), V::Int(1))?;
rt::dict_put(&mut d278, rt::k(K + 62 /* mid */).clone(), V::Int(15))?;
rt::dict_put(&mut d278, rt::k(K + 63 /* late */).clone(), V::Int(25))?;
V::dict(d278) }, &v_word)?;
                } else {
                    if rt::contains(rt::k(K + 64), &v_word)? {
                        v_has_end = V::Bool(true);
                    } else {
                        if rt::eq_str(&v_word, "next") {
                            v_has_next = V::Bool(true);
                        } else {
                            if rt::eq_str(&v_word, "this") {
                                v_has_this = V::Bool(true);
                            } else {
                                if rt::eq_str(&v_word, "month") {
                                    v_has_month = V::Bool(true);
                                } else {
                                    if rt::eq_str(&v_word, "week") {
                                        v_has_week = V::Bool(true);
                                    } else {
                                        if rt::truthy(&rt::b(B::re_fullmatch, &[rt::k(K + 31 /* \\d{1,2}(?:st|nd|rd|th)? */).clone(), v_word.clone()], &[])?) {
                                            v_day = rt::b(B::int, &[rt::method(&rt::b(B::re_match, &[rt::k(K + 68 /* \\d{1,2} */).clone(), v_word.clone()], &[])?, "group", &[V::Int(0)], &[])?], &[])?;
                                        } else {
                                            if rt::contains(rt::k(K + 69), &v_word)? {
                                                continue 'l273;
                                            } else {
                                                return Ok(rt::k(K + 70).clone());
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (rt::truthy(&v_has_month) && rt::truthy(&v_has_next)) {
        return Ok(V::tuple(vec![self::_add_months(&[rt::method(&v_today, "replace", &[], &[("day", V::Int(1))])?, V::Int(1)])?, rt::k(K + 56 /* month */).clone()]));
    }
    if (rt::truthy(&v_has_month) && rt::truthy(&v_has_this)) {
        return Ok(V::tuple(vec![rt::method(&v_today, "replace", &[], &[("day", V::Int(1))])?, rt::k(K + 56 /* month */).clone()]));
    }
    if (rt::truthy(&v_has_end) && rt::is_none(&v_day)) {
        if !rt::is_none(&v_month) {
            return Ok(V::tuple(vec![self::_last_day(&[self::_a_year_for(&[v_today.clone(), v_month.clone(), V::Int(1)])?])?, rt::k(K + 71 /* end */).clone()]));
        }
        if rt::truthy(&v_has_next) {
            return Ok(V::tuple(vec![self::_last_day(&[self::_add_months(&[rt::method(&v_today, "replace", &[], &[("day", V::Int(1))])?, V::Int(1)])?])?, rt::k(K + 71 /* end */).clone()]));
        }
        return Ok(V::tuple(vec![self::_last_day(&[rt::method(&v_today, "replace", &[], &[("day", V::Int(1))])?])?, rt::k(K + 71 /* end */).clone()]));
    }
    if (rt::truthy(&v_has_week) && rt::truthy(&v_has_next)) {
        return Ok(V::tuple(vec![rt::add(&v_today, &rt::b(B::datetime_timedelta, &[], &[("days", V::Int(7))])?)?, rt::k(K + 67 /* week */).clone()]));
    }
    if !rt::is_none(&v_month) {
        v_when_day = self::_a_year_for(&[v_today.clone(), v_month.clone(), v_day.clone()])?;
        return Ok(V::tuple(vec![v_when_day.clone(), if (rt::is_none(&v_day) || rt::truthy(&v_early)) { rt::k(K + 56 /* month */).clone() } else { rt::k(K + 72 /* date */).clone() }]));
    }
    if !rt::is_none(&v_weekday) {
        v_ahead = { let o279 = rt::rem(&rt::sub(&v_weekday, &rt::method(&v_today, "weekday", &[], &[])?)?, &V::Int(7))?; if rt::truthy(&o279) { o279 } else { V::Int(7) } };
        return Ok(V::tuple(vec![rt::add(&v_today, &rt::b(B::datetime_timedelta, &[], &[("days", v_ahead.clone())])?)?, rt::k(K + 72 /* date */).clone()]));
    }
    if !rt::is_none(&v_day) {
        let w280 = self::_this_month_or_next(&[v_today.clone(), v_day.clone()])?;
        let u280 = rt::unpack(&w280, 2)?;
        v_upcoming = u280[0].clone();
        v_kind = u280[1].clone();
        return Ok(V::tuple(vec![v_upcoming.clone(), if rt::truthy(&v_early) { rt::k(K + 56 /* month */).clone() } else { v_kind.clone() }]));
    }
    return Ok(rt::k(K + 70).clone());
}
static SIG__the_day: rt::Sig = rt::Sig { name: "_the_day", params: &["when", "today"], positional: 2, vararg: false, kwarg: false };

/// That day number in this month, or next month when this month's has gone.
pub fn _this_month_or_next(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_today = a[0].clone();
    let mut v_day = a[1].clone();
    let mut v_found = V::Undef;
    let r281: Result<(), rt::Exc> = 't281: {
        v_found = rt::tr!('t281, rt::method(&v_today, "replace", &[], &[("day", v_day.clone())]));
        Ok(())
    };
    if let Err(e281) = r281 {
        if e281.is(&[rt::Kind::ValueError]) {
            return Ok(V::tuple(vec![self::_a_year_for(&[v_today.clone(), rt::add(&rt::getattr(&v_today, "month")?, &V::Int(1))?, v_day.clone()])?, rt::k(K + 72 /* date */).clone()]));
        } else
        {
        return Err(e281);
        }
    }
    if rt::ge(&v_found, &v_today)? {
        return Ok(V::tuple(vec![v_found.clone(), rt::k(K + 72 /* date */).clone()]));
    }
    return Ok(V::tuple(vec![self::_a_year_for(&[v_today.clone(), rt::add(&rt::getattr(&v_today, "month")?, &V::Int(1))?, v_day.clone()])?, rt::k(K + 72 /* date */).clone()]));
}
static SIG__this_month_or_next: rt::Sig = rt::Sig { name: "_this_month_or_next", params: &["today", "day"], positional: 2, vararg: false, kwarg: false };

/// That month and day in the year it next comes round, spoken of as a date.
pub fn _a_year_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_today = a[0].clone();
    let mut v_month = a[1].clone();
    let mut v_day = a[2].clone();
    let mut v_year = V::Undef;
    let mut v_found = V::Undef;
    'l282: loop {
        if !rt::gt(&v_month, &V::Int(12))? { break 'l282; }
        let z283 = V::Int(12);
        rt::isub(&mut v_month, &z283)?;
        v_today = rt::method(&v_today, "replace", &[], &[("year", rt::add(&rt::getattr(&v_today, "year")?, &V::Int(1))?)])?;
    }
    v_day = { let o284 = v_day.clone(); if rt::truthy(&o284) { o284 } else { V::Int(1) } };
    'l286: for x285 in rt::iter(&V::tuple(vec![rt::getattr(&v_today, "year")?, rt::add(&rt::getattr(&v_today, "year")?, &V::Int(1))?]))? {
        v_year = x285;
        let r287: Result<(), rt::Exc> = 't287: {
            v_found = rt::tr!('t287, rt::b(B::datetime_date, &[v_year.clone(), v_month.clone(), rt::tr!('t287, rt::b(B::min, &[v_day.clone(), rt::tr!('t287, self::_days_in(&[v_year.clone(), v_month.clone()]))], &[]))], &[]));
            Ok(())
        };
        if let Err(e287) = r287 {
            if e287.is(&[rt::Kind::ValueError]) {
                continue 'l286;
            } else
            {
            return Err(e287);
            }
        }
        if rt::ge(&v_found, &v_today)? {
            return Ok(v_found.clone());
        }
    }
    return Ok(rt::b(B::datetime_date, &[rt::add(&rt::getattr(&v_today, "year")?, &V::Int(1))?, v_month.clone(), V::Int(1)], &[])?);
}
static SIG__a_year_for: rt::Sig = rt::Sig { name: "_a_year_for", params: &["today", "month", "day"], positional: 3, vararg: false, kwarg: false };

pub fn _days_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_year = a[0].clone();
    let mut v_month = a[1].clone();
    if rt::eq(&v_month, &V::Int(12)) {
        return Ok(V::Int(31));
    }
    return Ok(rt::getattr(&rt::sub(&rt::b(B::datetime_date, &[v_year.clone(), rt::add(&v_month, &V::Int(1))?, V::Int(1)], &[])?, &rt::b(B::datetime_date, &[v_year.clone(), v_month.clone(), V::Int(1)], &[])?)?, "days")?);
}
static SIG__days_in: rt::Sig = rt::Sig { name: "_days_in", params: &["year", "month"], positional: 2, vararg: false, kwarg: false };

pub fn _last_day(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_first_of_month = a[0].clone();
    return Ok(rt::method(&v_first_of_month, "replace", &[], &[("day", self::_days_in(&[rt::getattr(&v_first_of_month, "year")?, rt::getattr(&v_first_of_month, "month")?])?)])?);
}
static SIG__last_day: rt::Sig = rt::Sig { name: "_last_day", params: &["first_of_month"], positional: 1, vararg: false, kwarg: false };

pub fn _add_months(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_day = a[0].clone();
    let mut v_months = a[1].clone();
    let mut v_month = V::Undef;
    let mut v_year = V::Undef;
    v_month = rt::add(&rt::getattr(&v_day, "month")?, &v_months)?;
    v_year = rt::getattr(&v_day, "year")?;
    'l288: loop {
        if !rt::gt(&v_month, &V::Int(12))? { break 'l288; }
        let z289 = V::Int(12);
        rt::isub(&mut v_month, &z289)?;
        let z290 = V::Int(1);
        rt::iadd(&mut v_year, &z290)?;
    }
    return Ok(rt::b(B::datetime_date, &[v_year.clone(), v_month.clone(), V::Int(1)], &[])?);
}
static SIG__add_months: rt::Sig = rt::Sig { name: "_add_months", params: &["day", "months"], positional: 2, vararg: false, kwarg: false };

/// The reply: how many days or weeks off it is, and the day itself when they said one.
pub fn _how_long(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_day = a[0].clone();
    let mut v_kind = a[1].clone();
    let mut v_line = a[2].clone();
    let mut v_today = V::Undef;
    let mut v_days = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_named = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_head = V::Undef;
    let mut v_weeks = V::Undef;
    let mut v_months = V::Undef;
    let mut v_said = V::Undef;
    v_today = self::_today(&[])?;
    v_days = rt::getattr(&rt::sub(&v_day, &v_today)?, "days")?;
    if rt::lt(&v_days, &V::Int(0))? {
        return Ok(V::None);
    }
    if rt::eq(&v_days, &V::Int(0)) {
        return Ok(rt::k(K + 73 /* That's today. */).clone());
    }
    if rt::eq(&v_days, &V::Int(1)) {
        return Ok(rt::k(K + 74 /* That's tomorrow. */).clone());
    }
    v_asked = rt::lower(&rt::str(&{ let o291 = v_line.clone(); if rt::truthy(&o291) { o291 } else { rt::k(K + 1 /*  */).clone() } }))?;
    v_named = rt::k(K + 1 /*  */).clone();
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 75 /* \\bweeks?\\b */).clone(), v_asked.clone()], &[])?) {
        let q292 = rt::k(K + 67 /* week */).clone();
        v_named = q292.clone();
        v_unit = q292.clone();
    } else {
        if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 55 /* \\bdays?\\b */).clone(), v_asked.clone()], &[])?) {
            let q293 = rt::k(K + 76 /* day */).clone();
            v_named = q293.clone();
            v_unit = q293.clone();
        } else {
            if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 77 /* \\bmonths?\\b */).clone(), v_asked.clone()], &[])?) {
                let q294 = rt::k(K + 56 /* month */).clone();
                v_named = q294.clone();
                v_unit = q294.clone();
            } else {
                if rt::le(&v_days, &V::Int(14))? {
                    v_unit = rt::k(K + 76 /* day */).clone();
                } else {
                    if rt::le(&v_days, &V::Int(84))? {
                        v_unit = rt::k(K + 67 /* week */).clone();
                    } else {
                        v_unit = rt::k(K + 56 /* month */).clone();
                    }
                }
            }
        }
    }
    if rt::eq_str(&v_unit, "day") {
        v_head = rt::rem(rt::k(K + 78 /* That's %d days away */), &v_days)?;
    } else {
        if rt::eq_str(&v_unit, "week") {
            v_weeks = rt::b(B::int, &[rt::b(B::round, &[rt::div(&v_days, &V::Float(7.0))?], &[])?], &[])?;
            if rt::le(&v_weeks, &V::Int(1))? {
                v_head = rt::k(K + 79 /* That's just over a week away */).clone();
            } else {
                if (rt::eq_str(&v_named, "week") || rt::le(&v_weeks, &V::Int(30))?) {
                    v_head = rt::rem(rt::k(K + 80 /* That's about %d weeks away */), &v_weeks)?;
                } else {
                    v_unit = rt::k(K + 56 /* month */).clone();
                }
            }
        }
    }
    if rt::eq_str(&v_unit, "month") {
        v_months = rt::b(B::int, &[rt::b(B::round, &[rt::div(&v_days, &V::Float(30.44))?], &[])?], &[])?;
        v_head = if rt::le(&v_months, &V::Int(1))? { rt::k(K + 81 /* That's about a month away */).clone() } else { rt::rem(rt::k(K + 82 /* That's about %d months away */), &v_months)? };
    }
    v_said = self::_the_day_said(&[v_day.clone(), v_kind.clone()])?;
    return Ok(if rt::truthy(&v_said) { rt::add(&rt::add(&rt::add(&rt::bound(&v_head, "head")?, rt::k(K + 83 /*  -  */))?, &v_said)?, rt::k(K + 37 /* . */))? } else { rt::add(&rt::bound(&v_head, "head")?, rt::k(K + 37 /* . */))? });
}
static SIG__how_long: rt::Sig = rt::Sig { name: "_how_long", params: &["day", "kind", "line"], positional: 3, vararg: false, kwarg: false };

/// The reply to a count-back: how long ago the day they gave was, and the day itself.
///
/// The day on file is the next time that date comes round (that is how a date said the short way
/// is read), so the same month and day a year or two back is the one they mean: "i had an exam in
/// june" asked "how long ago was that" is "That was about 5 months ago - in June."
pub fn _how_long_ago(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_day = a[0].clone();
    let mut v_kind = a[1].clone();
    let mut v_line = a[2].clone();
    let mut v_today = V::Undef;
    let mut v_past = V::Undef;
    let mut v_days = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_head = V::Undef;
    let mut v_weeks = V::Undef;
    let mut v_months = V::Undef;
    let mut v_said = V::Undef;
    v_today = self::_today(&[])?;
    v_past = self::_a_day_in_the_past(&[v_day.clone(), v_today.clone()])?;
    if rt::is_none(&v_past) {
        return Ok(V::None);
    }
    v_days = rt::getattr(&rt::sub(&v_today, &v_past)?, "days")?;
    if rt::le(&v_days, &V::Int(0))? {
        return Ok(V::None);
    }
    v_asked = rt::lower(&rt::str(&{ let o295 = v_line.clone(); if rt::truthy(&o295) { o295 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 75 /* \\bweeks?\\b */).clone(), v_asked.clone()], &[])?) {
        v_unit = rt::k(K + 67 /* week */).clone();
    } else {
        if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 55 /* \\bdays?\\b */).clone(), v_asked.clone()], &[])?) {
            v_unit = rt::k(K + 76 /* day */).clone();
        } else {
            if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 77 /* \\bmonths?\\b */).clone(), v_asked.clone()], &[])?) {
                v_unit = rt::k(K + 56 /* month */).clone();
            } else {
                if rt::le(&v_days, &V::Int(14))? {
                    v_unit = rt::k(K + 76 /* day */).clone();
                } else {
                    if rt::le(&v_days, &V::Int(84))? {
                        v_unit = rt::k(K + 67 /* week */).clone();
                    } else {
                        v_unit = rt::k(K + 56 /* month */).clone();
                    }
                }
            }
        }
    }
    if rt::eq_str(&v_unit, "day") {
        v_head = rt::rem(rt::k(K + 84 /* That was %d days ago */), &v_days)?;
    } else {
        if rt::eq_str(&v_unit, "week") {
            v_weeks = rt::b(B::int, &[rt::b(B::round, &[rt::div(&v_days, &V::Float(7.0))?], &[])?], &[])?;
            v_head = if rt::le(&v_weeks, &V::Int(1))? { rt::k(K + 85 /* That was just over a week ago */).clone() } else { rt::rem(rt::k(K + 86 /* That was about %d weeks ago */), &v_weeks)? };
        } else {
            v_months = rt::b(B::int, &[rt::b(B::round, &[rt::div(&v_days, &V::Float(30.44))?], &[])?], &[])?;
            v_head = if rt::le(&v_months, &V::Int(1))? { rt::k(K + 87 /* That was about a month ago */).clone() } else { rt::rem(rt::k(K + 88 /* That was about %d months ago */), &v_months)? };
        }
    }
    if rt::eq_str(&v_kind, "month") {
        v_said = rt::add(rt::k(K + 22 /* in  */), &rt::index(&rt::g(n::G_MONTH_NAME), &rt::getattr(&v_past, "month")?)?)?;
    } else {
        if rt::eq_str(&v_kind, "end") {
            v_said = rt::add(rt::k(K + 89 /* at the end of  */), &rt::index(&rt::g(n::G_MONTH_NAME), &rt::getattr(&v_past, "month")?)?)?;
        } else {
            v_said = self::_the_day_said(&[v_past.clone(), v_kind.clone()])?;
        }
    }
    return Ok(if rt::truthy(&v_said) { rt::add(&rt::add(&rt::add(&v_head, rt::k(K + 83 /*  -  */))?, &v_said)?, rt::k(K + 37 /* . */))? } else { rt::add(&v_head, rt::k(K + 37 /* . */))? });
}
static SIG__how_long_ago: rt::Sig = rt::Sig { name: "_how_long_ago", params: &["day", "kind", "line"], positional: 3, vararg: false, kwarg: false };

/// The same month and day as `day`, on the side of today that has already happened.
pub fn _a_day_in_the_past(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_day = a[0].clone();
    let mut v_today = a[1].clone();
    let mut v_month = V::Undef;
    let mut v_number = V::Undef;
    let mut v_year = V::Undef;
    let mut v_found = V::Undef;
    let p296_0 = rt::getattr(&v_day, "month")?;
    let p296_1 = rt::getattr(&v_day, "day")?;
    v_month = p296_0;
    v_number = p296_1;
    'l298: for x297 in rt::iter(&V::tuple(vec![rt::sub(&rt::getattr(&v_day, "year")?, &V::Int(1))?, rt::sub(&rt::getattr(&v_day, "year")?, &V::Int(2))?, rt::sub(&rt::getattr(&v_day, "year")?, &V::Int(3))?]))? {
        v_year = x297;
        let r299: Result<(), rt::Exc> = 't299: {
            v_found = rt::tr!('t299, rt::b(B::datetime_date, &[v_year.clone(), v_month.clone(), rt::tr!('t299, rt::b(B::min, &[v_number.clone(), rt::tr!('t299, self::_days_in(&[v_year.clone(), v_month.clone()]))], &[]))], &[]));
            Ok(())
        };
        if let Err(e299) = r299 {
            if e299.is(&[rt::Kind::ValueError]) {
                continue 'l298;
            } else
            {
            return Err(e299);
            }
        }
        if rt::le(&v_found, &v_today)? {
            return Ok(v_found.clone());
        }
    }
    return Ok(V::None);
}
static SIG__a_day_in_the_past: rt::Sig = rt::Sig { name: "_a_day_in_the_past", params: &["day", "today"], positional: 2, vararg: false, kwarg: false };

/// The day itself, said as much as the person said it: "sometime in October", "Sunday 15
/// November", "the end of November".
pub fn _the_day_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_day = a[0].clone();
    let mut v_kind = a[1].clone();
    let mut v_month = V::Undef;
    v_month = rt::index(&rt::g(n::G_MONTH_NAME), &rt::getattr(&v_day, "month")?)?;
    if rt::eq_str(&v_kind, "month") {
        return Ok(rt::add(rt::k(K + 90 /* sometime in  */), &v_month)?);
    }
    if rt::eq_str(&v_kind, "end") {
        return Ok(rt::add(rt::k(K + 91 /* the end of  */), &v_month)?);
    }
    if rt::eq_str(&v_kind, "week") {
        return Ok(rt::add(rt::k(K + 92 /* around  */), &rt::index(&rt::g(n::G_WEEKDAY_NAME), &rt::method(&v_day, "weekday", &[], &[])?)?)?);
    }
    return Ok(rt::rem(rt::k(K + 93 /* %s %d %s */), &V::tuple(vec![rt::index(&rt::g(n::G_WEEKDAY_NAME), &rt::method(&v_day, "weekday", &[], &[])?)?, rt::getattr(&v_day, "day")?, v_month.clone()]))?);
}
static SIG__the_day_said: rt::Sig = rt::Sig { name: "_the_day_said", params: &["day", "kind"], positional: 2, vararg: false, kwarg: false };

/// {"day": "friday night", "line": "can i make it ahead of time"}, or None.
///
/// "im cooking chilli for 6" / "can i make it friday night instead" is a plan moved to another
/// day, and the question inside it is whether the dish can be made ahead: the answer that says
/// it keeps three days and is better the next day is exactly what was asked, and it was given for
/// "can i make it the day before" already. The line is read by putting "ahead of time" where the
/// day was, so the same reader answers both, and the day is handed back so the reply can say the
/// day out loud.
///
/// None unless the line names a day, says the plan moved, names a plan verb and points back at
/// the plan with "it"/"that", so nothing that says what it is about is rewritten here.
pub fn a_plan_moved_to_a_day(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_day = V::Undef;
    let mut v_line = V::Undef;
    v_said = rt::method(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o300 = v_text.clone(); if rt::truthy(&o300) { o300 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?, "strip", &[rt::k(K + 94 /*  .!? */).clone()], &[])?;
    if (!rt::truthy(&v_said) || rt::gt(&V::int(rt::len(&rt::split(&v_said)?)?), &V::Int(14))?) {
        return Ok(V::None);
    }
    v_day = rt::method(&rt::g(n::G__DAY_NAMED), "search", &[v_said.clone()], &[])?;
    if !rt::truthy(&v_day) {
        return Ok(V::None);
    }
    if (!rt::truthy(&rt::method(&rt::g(n::G__MOVED), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::b(B::re_search, &[rt::add(rt::k(K + 95 /* \\b(?:on|till|until)\\s+ */), &rt::b(B::re_escape, &[rt::method(&v_day, "group", &[V::Int(0)], &[])?], &[])?)?, v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (!rt::truthy(&rt::method(&rt::g(n::G__PLAN_VERB), "search", &[v_said.clone()], &[])?) || !rt::truthy(&rt::method(&rt::g(n::G__POINTS_AT_IT), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_line = rt::method(&rt::g(n::G__DAY_NAMED), "sub", &[rt::k(K + 96 /* ahead of time */).clone(), v_said.clone()], &[("count", V::Int(1))])?;
    v_line = rt::method(&rt::g(n::G__MOVED), "sub", &[rt::k(K + 1 /*  */).clone(), v_line.clone()], &[])?;
    v_line = rt::b(B::re_sub, &[rt::k(K + 97 /* \\b(?:on|till|until)\\s+ahead of time\\b */).clone(), rt::k(K + 96 /* ahead of time */).clone(), v_line.clone()], &[])?;
    v_line = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&v_line)?], &[])?;
    if !rt::contains(&v_line, rt::k(K + 96 /* ahead of time */))? {
        return Ok(V::None);
    }
    return Ok({ let mut d301 = rt::Dict::default();
rt::dict_put(&mut d301, rt::k(K + 76 /* day */).clone(), rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::method(&v_day, "group", &[V::Int(0)], &[])?)?], &[])?)?;
rt::dict_put(&mut d301, rt::k(K + 98 /* line */).clone(), v_line.clone())?;
V::dict(d301) });
}
static SIG_a_plan_moved_to_a_day: rt::Sig = rt::Sig { name: "a_plan_moved_to_a_day", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The length the chat says it has been, or None.
///
/// Asked only of a line that is the "how long have/has" question and of no other, so every reply
/// it makes is about a day the person gave and nothing else in the bot changes.
pub fn how_long_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_put_right = V::Undef;
    let mut v_words = V::Undef;
    let mut v_named = V::Undef;
    let mut v_said = V::Undef;
    let mut v_said_words = V::Undef;
    let mut v_answer = V::Undef;
    v_line = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o302 = v_text.clone(); if rt::truthy(&o302) { o302 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    if (!rt::truthy(&rt::method(&rt::g(n::G_HOW_LONG_ASK), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NOT_A_LENGTH_ASK), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_CALENDAR_NOW), "match", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_WHEN_SAID), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_put_right = self::_a_day_put_right(&[v_memory.clone()])?;
    if rt::truthy(&v_put_right) {
        return Ok(v_put_right.clone());
    }
    v_words = V::list({ let mut l303: Vec<V> = Vec::new();
    for x304 in rt::iter(&crate::memory::topics::content(&[v_line.clone()])?)? {
    let v_word = x304;
    if !!rt::contains(&rt::g(n::G_ASK_THROWS), &v_word)? { continue; }
    l303.push(v_word.clone());
    }
l303 });
    v_named = V::list({ let mut l305: Vec<V> = Vec::new();
    for x306 in rt::iter(&v_words)? {
    let v_word = x306;
    if !!rt::contains(&rt::g(n::G_ASKED_ABOUT_THE_THING), &v_word)? { continue; }
    l305.push(v_word.clone());
    }
l305 });
    'l308: for x307 in rt::iter(&self::_the_lines_that_began(&[v_memory.clone()])?)? {
        let w309 = x307;
        let u309 = rt::unpack(&w309, 2)?;
        v_said = u309[0].clone();
        v_said_words = u309[1].clone();
        if (rt::truthy(&v_named) && !rt::truthy(&self::_names_it(&[v_named.clone(), v_said.clone()])?)) {
            continue 'l308;
        }
        v_answer = self::_the_length_from(&[v_said.clone()])?;
        if rt::truthy(&v_answer) {
            return Ok(v_answer.clone());
        }
    }
    return Ok(V::None);
}
static SIG_how_long_answer: rt::Sig = rt::Sig { name: "how_long_answer", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The length from a day the person has just put right, or None.
///
/// Only the newest line is read, and only when the line before it is one that began: a correction
/// of the bot's own last answer about something else is not a day of theirs.
pub fn _a_day_put_right(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_before = V::Undef;
    let mut v_said = V::Undef;
    let mut v_earlier = V::Undef;
    let mut v_found = V::Undef;
    let mut v_day = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 5 /* turns */))? } else { V::None };
    if (!rt::isa(&v_turns, &[B::list]) || rt::lt(&V::int(rt::len(&v_turns)?), &V::Int(2))?) {
        return Ok(V::None);
    }
    v_last = if rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict]) { rt::index(&v_turns, &V::Int(-1))? } else { V::None };
    v_before = if rt::isa(&rt::index(&v_turns, &V::Int(-2))?, &[B::dict]) { rt::index(&v_turns, &V::Int(-2))? } else { V::None };
    if (!rt::truthy(&v_last) || !rt::truthy(&v_before)) {
        return Ok(V::None);
    }
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o310 = rt::get(&v_last, rt::k(K + 6 /* user */))?; if rt::truthy(&o310) { o310 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    v_earlier = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o311 = rt::get(&v_before, rt::k(K + 6 /* user */))?; if rt::truthy(&o311) { o311 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    if (!rt::truthy(&v_said) || !rt::truthy(&v_earlier) || !rt::truthy(&rt::method(&rt::g(n::G_BEGAN), "search", &[v_earlier.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_found = rt::method(&rt::g(n::G_DAY_PUT_RIGHT), "search", &[v_said.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    v_day = rt::method(&v_found, "group", &[rt::k(K + 76 /* day */).clone()], &[])?;
    return Ok(self::_the_length_from(&[if !rt::truthy(&rt::method(&rt::g(n::G_A_DAY_FORM), "search", &[v_day.clone()], &[])?) { rt::add(rt::k(K + 99 /* it began in  */), &v_day)? } else { rt::add(rt::k(K + 100 /* it began  */), &v_day)? }])?);
}
static SIG__a_day_put_right: rt::Sig = rt::Sig { name: "_a_day_put_right", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The lines of theirs that say when something began, newest first, with their words.
///
/// A line counts when it says a thing began and when it says how long ago - "i moved to leeds two
/// years ago" has both, and either alone is a line the ask can lean on. A line that asks a
/// question is not one: "how long have you had that cough" is a question of theirs about the bot's
/// last line, not a day of their own.
pub fn _the_lines_that_began(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_found = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 5 /* turns */))? } else { V::None };
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(V::list(vec![]));
    }
    v_found = V::list(vec![]);
    'l313: for x312 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_turn = x312;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l313;
        }
        v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o314 = rt::get(&v_turn, rt::k(K + 6 /* user */))?; if rt::truthy(&o314) { o314 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
        if (!rt::truthy(&v_said) || rt::truthy(&self::_is_an_ask(&[v_said.clone()])?)) {
            continue 'l313;
        }
        if !rt::truthy(&rt::method(&rt::g(n::G_BEGAN), "search", &[v_said.clone()], &[])?) {
            continue 'l313;
        }
        let _ = rt::method(&v_found, "append", &[V::tuple(vec![v_said.clone(), crate::memory::topics::content(&[v_said.clone()])?])], &[])?;
        if rt::ge(&V::int(rt::len(&v_found)?), &V::Int(4))? {
            break 'l313;
        }
    }
    return Ok(v_found.clone());
}
static SIG__the_lines_that_began: rt::Sig = rt::Sig { name: "_the_lines_that_began", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the ask's own words are in the line the day came from.
///
/// "how long have i been playing the piano" after "i started learning the guitar in january" is a
/// different thing, and a length from the wrong line is worse than no answer. A word matches the
/// way people vary it, so "playing" finds "play" and "learning" finds "learn".
pub fn _names_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_named = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_said_words = V::Undef;
    let mut v_word = V::Undef;
    v_said_words = crate::memory::topics::content(&[v_said.clone()])?;
    'l316: for x315 in rt::iter(&v_named)? {
        v_word = x315;
        if !{ let mut r317 = false;
        'g317: for x318 in rt::iter(&v_said_words)? {
        let v_other = x318;
        if rt::truthy(&self::_same(&[v_word.clone(), v_other.clone()])?) { r317 = true; break 'g317; }
        }
r317 } {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool(true));
}
static SIG__names_it: rt::Sig = rt::Sig { name: "_names_it", params: &["named", "said"], positional: 2, vararg: false, kwarg: false };

/// The length from today back to the day this line names, said as a person says it, or None.
pub fn _the_length_from(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_ago = V::Undef;
    let mut v_count = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_days = V::Undef;
    let mut v_said_length = V::Undef;
    let mut v_when = V::Undef;
    let mut v_last = V::Undef;
    let mut v_held = V::Undef;
    let mut v_span = V::Undef;
    let mut v__at = V::Undef;
    let mut v_day = V::Undef;
    let mut v_weekday = V::Undef;
    let mut v_year = V::Undef;
    v_ago = rt::method(&rt::g(n::G_AGO_LENGTH), "search", &[v_said.clone()], &[])?;
    if rt::truthy(&v_ago) {
        v_count = self::_a_count(&[rt::method(&v_ago, "group", &[rt::k(K + 101 /* n */).clone()], &[])?])?;
        v_unit = rt::method(&rt::lower(&rt::method(&v_ago, "group", &[rt::k(K + 51 /* unit */).clone()], &[])?)?, "rstrip", &[rt::k(K + 26 /* s */).clone()], &[])?;
        if !rt::truthy(&v_count) {
            return Ok(V::None);
        }
        if rt::eq_str(&v_unit, "couple") {
            return Ok(self::_about(&[rt::k(K + 103 /* a couple of weeks */).clone(), rt::k(K + 1 /*  */).clone()])?);
        }
        v_days = rt::mul(&v_count, &rt::method(&rt::g(n::G_A_UNIT_OF_TIME), "get", &[v_unit.clone(), V::Int(0)], &[])?)?;
        v_said_length = rt::method(rt::k(K + 0 /*   */), "join", &[rt::slice(&rt::split(&rt::method(&v_ago, "group", &[V::Int(0)], &[])?)?, &V::None, &V::Int(-1), &V::None)?], &[])?;
        v_when = rt::k(K + 1 /*  */).clone();
        if rt::eq_str(&v_unit, "year") {
            v_when = rt::str(&rt::sub(&rt::getattr(&rt::b(B::datetime_today, &[], &[])?, "year")?, &v_count)?);
        }
        return Ok(if rt::truthy(&v_days) { self::_about(&[v_said_length.clone(), v_when.clone()])? } else { V::None });
    }
    v_last = rt::method(&rt::g(n::G_LAST_LENGTH), "search", &[v_said.clone()], &[])?;
    if rt::truthy(&v_last) {
        v_unit = rt::lower(&rt::method(&v_last, "group", &[rt::k(K + 51 /* unit */).clone()], &[])?)?;
        if rt::eq_str(&v_unit, "week") {
            return Ok(self::_about(&[rt::k(K + 105 /* a week */).clone(), rt::k(K + 1 /*  */).clone()])?);
        }
        if rt::eq_str(&v_unit, "fortnight") {
            return Ok(self::_about(&[rt::k(K + 107 /* a fortnight */).clone(), rt::k(K + 1 /*  */).clone()])?);
        }
        if rt::eq_str(&v_unit, "month") {
            return Ok(self::_about(&[rt::k(K + 108 /* a month */).clone(), self::_the_month_back(&[V::Int(1)])?])?);
        }
        if rt::eq_str(&v_unit, "year") {
            return Ok(self::_about(&[rt::k(K + 109 /* a year */).clone(), rt::str(&rt::sub(&rt::getattr(&rt::b(B::datetime_today, &[], &[])?, "year")?, &V::Int(1))?)])?);
        }
    }
    v_held = rt::method(&rt::g(n::G_FOR_LENGTH), "search", &[v_said.clone()], &[])?;
    if (rt::truthy(&v_held) && !rt::truthy(&rt::method(&rt::g(n::G_AGO_LENGTH), "search", &[v_said.clone()], &[])?)) {
        v_count = self::_a_count(&[rt::method(&v_held, "group", &[rt::k(K + 101 /* n */).clone()], &[])?])?;
        v_unit = rt::method(&rt::lower(&rt::method(&v_held, "group", &[rt::k(K + 51 /* unit */).clone()], &[])?)?, "rstrip", &[rt::k(K + 26 /* s */).clone()], &[])?;
        if (rt::truthy(&v_count) && rt::contains(&rt::g(n::G_A_UNIT_OF_TIME), &v_unit)?) {
            return Ok(self::_about(&[rt::rem(rt::k(K + 110 /* %s %s%s */), &V::tuple(vec![self::_a_count_said(&[v_count.clone()])?, v_unit.clone(), if rt::eq(&v_count, &V::Int(1)) { rt::k(K + 1 /*  */).clone() } else { rt::k(K + 26 /* s */).clone() }]))?, rt::k(K + 1 /*  */).clone()])?);
        }
    }
    'l320: for x319 in rt::iter(&self::_dated(&[self::memory_of_one(&[v_said.clone()])?])?)? {
        let w321 = x319;
        let u321 = rt::unpack(&w321, 2)?;
        v_span = u321[0].clone();
        v__at = u321[1].clone();
        v_day = self::_the_day_a_span_names(&[v_span.clone()])?;
        if !rt::truthy(&v_day) {
            continue 'l320;
        }
        return Ok(self::_about(&[self::_a_length_in_words(&[rt::getattr(&rt::sub(&rt::b(B::datetime_today, &[], &[])?, &v_day)?, "days")?])?, self::_a_day_said(&[v_day.clone()])?])?);
    }
    v_weekday = rt::method(&rt::g(n::G_WEEKDAY_SAID), "search", &[v_said.clone()], &[])?;
    if rt::truthy(&v_weekday) {
        v_day = self::_the_day_a_weekday_names(&[rt::method(&v_weekday, "group", &[rt::k(K + 76 /* day */).clone()], &[])?])?;
        if rt::truthy(&v_day) {
            return Ok(self::_about(&[self::_a_length_in_words(&[rt::getattr(&rt::sub(&rt::b(B::datetime_today, &[], &[])?, &v_day)?, "days")?])?, if rt::eq(&rt::getattr(&v_day, "day")?, &V::Int(1)) { self::_the_month_name(&[rt::getattr(&v_day, "month")?])? } else { rt::method(&rt::method(&v_weekday, "group", &[rt::k(K + 76 /* day */).clone()], &[])?, "capitalize", &[], &[])? }])?);
        }
    }
    v_year = rt::method(&rt::g(n::G_A_YEAR_SAID), "search", &[v_said.clone()], &[])?;
    if rt::truthy(&v_year) {
        v_day = self::_the_day_a_span_names(&[rt::method(&v_year, "group", &[V::Int(0)], &[])?])?;
        if rt::truthy(&v_day) {
            return Ok(self::_about(&[self::_a_length_in_words(&[rt::getattr(&rt::sub(&rt::b(B::datetime_today, &[], &[])?, &v_day)?, "days")?])?, rt::method(&v_year, "group", &[V::Int(0)], &[])?])?);
        }
    }
    return Ok(V::None);
}
static SIG__the_length_from: rt::Sig = rt::Sig { name: "_the_length_from", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// One line of theirs, in the shape the date readers take.
pub fn memory_of_one(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    return Ok({ let mut d322 = rt::Dict::default();
rt::dict_put(&mut d322, rt::k(K + 5 /* turns */).clone(), V::list(vec![{ let mut d323 = rt::Dict::default();
rt::dict_put(&mut d323, rt::k(K + 6 /* user */).clone(), v_said.clone())?;
rt::dict_put(&mut d323, rt::k(K + 111 /* bot */).clone(), rt::k(K + 1 /*  */).clone())?;
V::dict(d323) }]))?;
V::dict(d322) });
}
static SIG_memory_of_one: rt::Sig = rt::Sig { name: "memory_of_one", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The number a length is said with, or 0.
pub fn _a_count(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_word = V::Undef;
    v_word = rt::lower(&rt::strip(&rt::str(&{ let o324 = v_said.clone(); if rt::truthy(&o324) { o324 } else { rt::k(K + 1 /*  */).clone() } }))?)?;
    if rt::truthy(&rt::method(&v_word, "isdigit", &[], &[])?) {
        return Ok(rt::b(B::int, &[v_word.clone()], &[])?);
    }
    return Ok(rt::method(&rt::g(n::G_NUMBER_WORDS), "get", &[v_word.clone(), V::Int(0)], &[])?);
}
static SIG__a_count: rt::Sig = rt::Sig { name: "_a_count", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The day a date in a line names, as a date, choosing the one behind us.
///
/// "in january" said in November is this year's January and said in March is last year's: a thing
/// that began began, so the day is the most recent one that has already been.
pub fn _the_day_a_span_names(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_span = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_month = V::Undef;
    let mut v_day = V::Undef;
    let mut v_year = V::Undef;
    let mut v_word = V::Undef;
    let mut v_today = V::Undef;
    let mut v_back = V::Undef;
    let mut v_found = V::Undef;
    v_words = V::list({ let mut l325: Vec<V> = Vec::new();
    for x326 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 112 /* [^a-z0-9]+ */).clone(), rt::lower(&rt::str(&{ let o327 = v_span.clone(); if rt::truthy(&o327) { o327 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)? {
    let v_word = x326;
    if !rt::truthy(&v_word) { continue; }
    l325.push(v_word.clone());
    }
l325 });
    v_month = V::Int(0);
    v_day = V::Int(0);
    v_year = V::Int(0);
    'l329: for x328 in rt::iter(&v_words)? {
        v_word = x328;
        if rt::contains(&rt::g(n::G_MONTHS), &v_word)? {
            v_month = self::_the_month_number(&[v_word.clone()])?;
        } else {
            if rt::truthy(&rt::b(B::re_fullmatch, &[rt::k(K + 113 /* \\d{4} */).clone(), v_word.clone()], &[])?) {
                v_year = rt::b(B::int, &[v_word.clone()], &[])?;
            } else {
                if rt::truthy(&rt::b(B::re_fullmatch, &[rt::k(K + 31 /* \\d{1,2}(?:st|nd|rd|th)? */).clone(), v_word.clone()], &[])?) {
                    v_day = rt::b(B::int, &[rt::b(B::re_sub, &[rt::k(K + 114 /* \\D */).clone(), rt::k(K + 1 /*  */).clone(), v_word.clone()], &[])?], &[])?;
                } else {
                    if rt::contains(rt::k(K + 115), &v_word)? {
                        continue 'l329;
                    }
                }
            }
        }
    }
    v_today = rt::b(B::datetime_today, &[], &[])?;
    if rt::truthy(&v_year) {
        return Ok(rt::b(B::datetime_date, &[v_year.clone(), { let o330 = v_month.clone(); if rt::truthy(&o330) { o330 } else { V::Int(1) } }, { let o331 = v_day.clone(); if rt::truthy(&o331) { o331 } else { V::Int(1) } }], &[])?);
    }
    if !rt::truthy(&v_month) {
        return Ok(V::None);
    }
    'l333: for x332 in rt::iter(&rt::b(B::range, &[V::Int(0), V::Int(3)], &[])?)? {
        v_back = x332;
        let r334: Result<(), rt::Exc> = 't334: {
            v_found = rt::tr!('t334, rt::b(B::datetime_date, &[rt::tr!('t334, rt::sub(&rt::tr!('t334, rt::getattr(&v_today, "year")), &v_back)), v_month.clone(), { let o335 = v_day.clone(); if rt::truthy(&o335) { o335 } else { V::Int(1) } }], &[]));
            Ok(())
        };
        if let Err(e334) = r334 {
            if e334.is(&[rt::Kind::ValueError]) {
                return Ok(V::None);
            } else
            {
            return Err(e334);
            }
        }
        if rt::le(&v_found, &v_today)? {
            return Ok(v_found.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_day_a_span_names: rt::Sig = rt::Sig { name: "_the_day_a_span_names", params: &["span"], positional: 1, vararg: false, kwarg: false };

/// The most recent day with that name - today when today is that day.
pub fn _the_day_a_weekday_names(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_back = V::Undef;
    let r336: Result<(), rt::Exc> = 't336: {
        v_back = rt::tr!('t336, rt::rem(&rt::tr!('t336, rt::sub(&rt::tr!('t336, rt::method(&rt::tr!('t336, rt::b(B::datetime_today, &[], &[])), "weekday", &[], &[])), &rt::tr!('t336, rt::method(&rt::g(n::G_WEEKDAYS), "index", &[rt::tr!('t336, rt::lower(&rt::str(&{ let o337 = v_word.clone(); if rt::truthy(&o337) { o337 } else { rt::k(K + 1 /*  */).clone() } })))], &[])))), &V::Int(7)));
        Ok(())
    };
    if let Err(e336) = r336 {
        if e336.is(&[rt::Kind::ValueError]) {
            return Ok(V::None);
        } else
        {
        return Err(e336);
        }
    }
    return Ok(rt::sub(&rt::b(B::datetime_today, &[], &[])?, &rt::b(B::datetime_timedelta, &[], &[("days", v_back.clone())])?)?);
}
static SIG__the_day_a_weekday_names: rt::Sig = rt::Sig { name: "_the_day_a_weekday_names", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The number of a month, 1 to 12.
pub fn _the_month_number(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_order = V::Undef;
    v_order = V::list(vec![rt::k(K + 116 /* january */).clone(), rt::k(K + 117 /* february */).clone(), rt::k(K + 118 /* march */).clone(), rt::k(K + 119 /* april */).clone(), rt::k(K + 120 /* may */).clone(), rt::k(K + 121 /* june */).clone(), rt::k(K + 122 /* july */).clone(), rt::k(K + 123 /* august */).clone(), rt::k(K + 124 /* september */).clone(), rt::k(K + 125 /* october */).clone(), rt::k(K + 126 /* november */).clone(), rt::k(K + 127 /* december */).clone()]);
    let r338: Result<(), rt::Exc> = 't338: {
        return Ok(rt::tr!('t338, rt::add(&rt::tr!('t338, rt::method(&v_order, "index", &[rt::tr!('t338, rt::lower(&rt::str(&{ let o339 = v_word.clone(); if rt::truthy(&o339) { o339 } else { rt::k(K + 1 /*  */).clone() } })))], &[])), &V::Int(1))));
        Ok(())
    };
    if let Err(e338) = r338 {
        if e338.is(&[rt::Kind::ValueError]) {
            return Ok(V::Int(0));
        } else
        {
        return Err(e338);
        }
    }
    unreachable!();
}
static SIG__the_month_number: rt::Sig = rt::Sig { name: "_the_month_number", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The name of the month this many months ago.
pub fn _the_month_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_months = a[0].clone();
    let mut v_today = V::Undef;
    let mut v_year = V::Undef;
    let mut v_month = V::Undef;
    let mut v__ = V::Undef;
    v_today = rt::b(B::datetime_today, &[], &[])?;
    let p340_0 = rt::getattr(&v_today, "year")?;
    let p340_1 = rt::getattr(&v_today, "month")?;
    v_year = p340_0;
    v_month = p340_1;
    'l343: for x341 in rt::iter(&rt::b(B::range, &[rt::b(B::max, &[V::Int(1), rt::b(B::int, &[{ let o342 = v_months.clone(); if rt::truthy(&o342) { o342 } else { V::Int(1) } }], &[])?], &[])?], &[])?)? {
        v__ = x341;
        let z344 = V::Int(1);
        rt::isub(&mut v_month, &z344)?;
        if rt::lt(&v_month, &V::Int(1))? {
            let p345_0 = V::Int(12);
            let p345_1 = rt::sub(&v_year, &V::Int(1))?;
            v_month = p345_0;
            v_year = p345_1;
        }
    }
    return Ok(self::_the_month_name(&[v_month.clone()])?);
}
static SIG__the_month_back: rt::Sig = rt::Sig { name: "_the_month_back", params: &["months"], positional: 1, vararg: false, kwarg: false };

pub fn _the_month_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_number = a[0].clone();
    let mut v_order = V::Undef;
    v_order = V::list(vec![rt::k(K + 128 /* January */).clone(), rt::k(K + 129 /* February */).clone(), rt::k(K + 130 /* March */).clone(), rt::k(K + 131 /* April */).clone(), rt::k(K + 132 /* May */).clone(), rt::k(K + 133 /* June */).clone(), rt::k(K + 134 /* July */).clone(), rt::k(K + 135 /* August */).clone(), rt::k(K + 136 /* September */).clone(), rt::k(K + 137 /* October */).clone(), rt::k(K + 138 /* November */).clone(), rt::k(K + 139 /* December */).clone()]);
    return Ok(if { let c346_0 = V::Int(1); let c346_1 = v_number.clone(); rt::le(&c346_0, &c346_1)? && { let c346_2 = V::Int(12); rt::le(&c346_1, &c346_2)? } } { rt::index(&v_order, &rt::sub(&v_number, &V::Int(1))?)? } else { rt::k(K + 1 /*  */).clone() });
}
static SIG__the_month_name: rt::Sig = rt::Sig { name: "_the_month_name", params: &["number"], positional: 1, vararg: false, kwarg: false };

/// A date said the way a person says one in a sentence - "January", "the 4th of May".
pub fn _a_day_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_day = a[0].clone();
    if rt::eq(&rt::getattr(&v_day, "day")?, &V::Int(1)) {
        return Ok(self::_the_month_name(&[rt::getattr(&v_day, "month")?])?);
    }
    return Ok(rt::rem(rt::k(K + 140 /* the %d%s of %s */), &V::tuple(vec![rt::getattr(&v_day, "day")?, self::_an_ordinal_end(&[rt::getattr(&v_day, "day")?])?, self::_the_month_name(&[rt::getattr(&v_day, "month")?])?]))?);
}
static SIG__a_day_said: rt::Sig = rt::Sig { name: "_a_day_said", params: &["day"], positional: 1, vararg: false, kwarg: false };

pub fn _an_ordinal_end(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_number = a[0].clone();
    if { let c347_0 = V::Int(10); let c347_1 = rt::rem(&v_number, &V::Int(100))?; rt::le(&c347_0, &c347_1)? && { let c347_2 = V::Int(20); rt::le(&c347_1, &c347_2)? } } {
        return Ok(rt::k(K + 141 /* th */).clone());
    }
    return Ok(rt::method(&{ let mut d348 = rt::Dict::default();
rt::dict_put(&mut d348, V::Int(1), rt::k(K + 142 /* st */).clone())?;
rt::dict_put(&mut d348, V::Int(2), rt::k(K + 143 /* nd */).clone())?;
rt::dict_put(&mut d348, V::Int(3), rt::k(K + 144 /* rd */).clone())?;
V::dict(d348) }, "get", &[rt::rem(&v_number, &V::Int(10))?, rt::k(K + 141 /* th */).clone()], &[])?);
}
static SIG__an_ordinal_end: rt::Sig = rt::Sig { name: "_an_ordinal_end", params: &["number"], positional: 1, vararg: false, kwarg: false };

/// A small count as a word, a larger one as a figure.
pub fn _a_count_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_number = a[0].clone();
    v_number = rt::b(B::int, &[{ let o349 = v_number.clone(); if rt::truthy(&o349) { o349 } else { V::Int(0) } }], &[])?;
    return Ok(rt::method(&rt::g(n::G_SPELLED_COUNT), "get", &[v_number.clone(), rt::str(&v_number)], &[])?);
}
static SIG__a_count_said: rt::Sig = rt::Sig { name: "_a_count_said", params: &["number"], positional: 1, vararg: false, kwarg: false };

/// A number of days said the way a person says a length: "about five months", "two years".
pub fn _a_length_in_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_days = a[0].clone();
    let mut v_years = V::Undef;
    let mut v_halves = V::Undef;
    v_days = rt::b(B::max, &[V::Int(0), rt::b(B::int, &[{ let o350 = v_days.clone(); if rt::truthy(&o350) { o350 } else { V::Int(0) } }], &[])?], &[])?;
    if rt::lt(&v_days, &V::Int(1))? {
        return Ok(rt::k(K + 145 /* a day */).clone());
    }
    if rt::lt(&v_days, &V::Int(12))? {
        return Ok(rt::rem(rt::k(K + 146 /* %s %s */), &V::tuple(vec![self::_a_count_said(&[v_days.clone()])?, if rt::eq(&v_days, &V::Int(1)) { rt::k(K + 76 /* day */).clone() } else { rt::k(K + 147 /* days */).clone() }]))?);
    }
    if rt::lt(&v_days, &V::Int(60))? {
        return Ok(rt::rem(rt::k(K + 148 /* %s weeks */), &self::_a_count_said(&[rt::b(B::int, &[rt::b(B::round, &[rt::div(&v_days, &V::Float(7.0))?], &[])?], &[])?])?)?);
    }
    if rt::lt(&v_days, &V::Int(730))? {
        return Ok(rt::rem(rt::k(K + 149 /* %s months */), &self::_a_count_said(&[rt::b(B::int, &[rt::b(B::round, &[rt::div(&v_days, &V::Float(30.44))?], &[])?], &[])?])?)?);
    }
    v_years = rt::div(&v_days, &V::Float(365.25))?;
    v_halves = rt::div(&rt::b(B::int, &[rt::mul(&v_years, &V::Int(2))?], &[])?, &V::Float(2.0))?;
    if rt::eq(&v_halves, &rt::b(B::int, &[v_halves.clone()], &[])?) {
        return Ok(rt::rem(rt::k(K + 146 /* %s %s */), &V::tuple(vec![self::_a_count_said(&[rt::b(B::int, &[v_halves.clone()], &[])?])?, if rt::eq(&v_halves, &V::Int(1)) { rt::k(K + 104 /* year */).clone() } else { rt::k(K + 150 /* years */).clone() }]))?);
    }
    return Ok(rt::rem(rt::k(K + 151 /* %s and a half years */), &self::_a_count_said(&[rt::b(B::int, &[v_halves.clone()], &[])?])?)?);
}
static SIG__a_length_in_words: rt::Sig = rt::Sig { name: "_a_length_in_words", params: &["days"], positional: 1, vararg: false, kwarg: false };

/// The reply: the length, and the day it is counted from when the day adds something.
pub fn _about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_length = a[0].clone();
    let mut v_when = a[1].clone();
    v_length = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o351 = v_length.clone(); if rt::truthy(&o351) { o351 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&v_length) {
        return Ok(V::None);
    }
    if rt::truthy(&v_when) {
        return Ok(rt::rem(rt::k(K + 152 /* %s - since %s. */), &V::tuple(vec![self::_tidy(&[v_length.clone()])?, v_when.clone()]))?);
    }
    return Ok(rt::rem(rt::k(K + 153 /* %s. */), &self::_tidy(&[v_length.clone()])?)?);
}
static SIG__about: rt::Sig = rt::Sig { name: "_about", params: &["length", "when"], positional: 2, vararg: false, kwarg: false };

pub fn _tidy(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    v_said = rt::strip(&rt::str(&{ let o352 = v_said.clone(); if rt::truthy(&o352) { o352 } else { rt::k(K + 1 /*  */).clone() } }))?;
    return Ok(if rt::truthy(&v_said) { rt::add(&rt::method(&rt::slice(&v_said, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)? } else { v_said.clone() });
}
static SIG__tidy: rt::Sig = rt::Sig { name: "_tidy", params: &["said"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_DAYS, rt::import_from(crate::memory::facts::ID, "DAYS")?);
    rt::gset(n::G_DETERMINERS, rt::import_from(crate::memory::facts::ID, "DETERMINERS")?);
    rt::gset(n::G_FUTURE, rt::import_from(crate::memory::facts::ID, "FUTURE")?);
    rt::gset(n::G_MONTHS, rt::import_from(crate::memory::facts::ID, "MONTHS")?);
    rt::gset(n::G_a_date_put_right, rt::import_from(crate::memory::facts::ID, "a_date_put_right")?);
    rt::gset(n::G_a_moved_time, rt::import_from(crate::memory::facts::ID, "a_moved_time")?);
    rt::gset(n::G_the_date_put_right, rt::import_from(crate::memory::facts::ID, "the_date_put_right")?);
    rt::gset(n::G_content, rt::import_from(crate::memory::topics::ID, "content")?);
    rt::gset(n::G_forms, rt::import_from(crate::memory::topics::ID, "forms")?);
    rt::gset(n::G_WHEN_ASK, rt::pattern(rt::k(K + 154), &V::Int(2))?);
    rt::gset(n::G_BARE_CALENDAR_ASK, rt::pattern(rt::k(K + 155), &V::Int(2))?);
    rt::gset(n::G_WHEN_SAID, rt::pattern(rt::k(K + 156), &V::Int(2))?);
    rt::gset(n::G_WORD, rt::pattern(rt::k(K + 157 /* [a-z0-9']+ */), &V::Int(0))?);
    rt::gset(n::G_CALENDAR_NOW, rt::pattern(rt::k(K + 158), &V::Int(2))?);
    rt::gset(n::G_ASK_THROWS, rt::b(B::frozenset, &[rt::split(rt::k(K + 159))?], &[])?);
    rt::gset(n::G_WHAT_DAY_SAYS, rt::b(B::frozenset, &[rt::k(K + 160).clone()], &[])?);
    rt::gset(n::G_MONTH_NAMES, rt::method(rt::k(K + 161 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_MONTHS, "MONTHS")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?);
    rt::gset(n::G_SHORT_DATE, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 162), &rt::g_checked(n::G_MONTH_NAMES, "MONTH_NAMES")?)?, rt::k(K + 161 /* | */))?, &rt::method(rt::k(K + 161 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_DAYS, "DAYS")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?)?, rt::k(K + 163))?, &rt::g_checked(n::G_MONTH_NAMES, "MONTH_NAMES")?)?, rt::k(K + 164 /* ))?)\\b|\\b(?:is|was|it's|its)\\s+(?:in\\s+|on\\s+)?(?: */))?, &rt::method(rt::k(K + 161 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_MONTHS, "MONTHS")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?)?, rt::k(K + 165 /* ) */))?, &V::Int(2))?);
    rt::gset(n::G_BARE_DAY, rt::pattern(&rt::add(&rt::add(rt::k(K + 166), &rt::method(rt::k(K + 161 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_DAYS, "DAYS")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?)?, rt::k(K + 167 /* )\\b(?!\\s+(?:is|was|are|were)\\b) */))?, &V::Int(2))?);
    rt::gset(n::G_PAST_WHEN, rt::pattern(&rt::add(&rt::add(rt::k(K + 168 /* \\b(?:last|back in|this past)\\s+(?:(?:early|mid|late)\\s+)?(?: */), &rt::g_checked(n::G_MONTH_NAMES, "MONTH_NAMES")?)?, rt::k(K + 169 /* |spring|summer|autumn|winter|year)\\b */))?, &V::Int(2))?);
    rt::gset(n::G_TRIP_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 170))?], &[])?);
    rt::gset(n::G_TRIP_LINE, rt::pattern(rt::k(K + 171), &V::Int(2))?);
    rt::gset(n::G_TRIP_BOOKED, rt::pattern(rt::k(K + 172), &V::Int(2))?);
    rt::gset(n::G_BOOKING, rt::pattern(rt::k(K + 173 /* \\b(?:book(?:ed|ing)|reserv\\w*)\\b */), &V::Int(2))?);
    rt::gset(n::G_TRIP_BOOKED_ONLY_WITH_A_BOOKING, rt::pattern(rt::k(K + 174), &V::Int(2))?);
    rt::gset(n::G__is_a_trip_line, rt::def(&SIG__is_a_trip_line, vec![], self::_is_a_trip_line));
    rt::gset(n::G_POINTS_BACK, rt::b(B::frozenset, &[rt::split(rt::k(K + 175 /* it that this them there then him her those these */))?], &[])?);
    rt::gset(n::G_BACK_TURNS, V::Int(3));
    rt::gset(n::G_EVENT_NAME, rt::k(K + 176).clone());
    rt::gset(n::G__names_that_event, rt::def(&SIG__names_that_event, vec![], self::_names_that_event));
    rt::gset(n::G_NOT_A_DATE_TO_GIVE, rt::pattern(rt::k(K + 177), &V::Int(2))?);
    rt::gset(n::G_THEIR_OWN_DEATH, rt::pattern(rt::k(K + 178), &V::Int(2))?);
    rt::gset(n::G_NO_DATE_YET, rt::k(K + 179).clone());
    rt::gset(n::G_NOT_A_DATE_ASK, rt::pattern(rt::k(K + 180), &V::Int(2))?);
    rt::gset(n::G_EVENT_WORD, rt::pattern(rt::k(K + 181), &V::Int(2))?);
    rt::gset(n::G_WANT_LINE, rt::pattern(rt::k(K + 182), &V::Int(2))?);
    rt::gset(n::G_PLAN_VERB_ASK, rt::pattern(rt::k(K + 183), &V::Int(2))?);
    rt::gset(n::G_asks_what_today_is, rt::def(&SIG_asks_what_today_is, vec![], self::asks_what_today_is));
    rt::gset(n::G__more_than_one_day, rt::def(&SIG__more_than_one_day, vec![], self::_more_than_one_day));
    rt::gset(n::G_when_answer, rt::def(&SIG_when_answer, vec![], self::when_answer));
    rt::gset(n::G_ASK_OPENER, rt::pattern(rt::k(K + 184), &V::Int(2))?);
    rt::gset(n::G__is_an_ask, rt::def(&SIG__is_an_ask, vec![], self::_is_an_ask));
    rt::gset(n::G__backs_off, rt::def(&SIG__backs_off, vec![], self::_backs_off));
    rt::gset(n::G__no_date_yet, rt::def(&SIG__no_date_yet, vec![], self::_no_date_yet));
    rt::gset(n::G__a_day_and_a_month, rt::def(&SIG__a_day_and_a_month, vec![], self::_a_day_and_a_month));
    rt::gset(n::G__points_back, rt::def(&SIG__points_back, vec![], self::_points_back));
    rt::gset(n::G_the_plan, rt::def(&SIG_the_plan, vec![], self::the_plan));
    rt::gset(n::G__said_in_the_last_few_turns, rt::def(&SIG__said_in_the_last_few_turns, vec![], self::_said_in_the_last_few_turns));
    rt::gset(n::G__names_a_thing, rt::def(&SIG__names_a_thing, vec![], self::_names_a_thing));
    rt::gset(n::G_NOT_A_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 185))?], &[])?);
    rt::gset(n::G__the_thing_before_the_date, rt::def(&SIG__the_thing_before_the_date, vec![], self::_the_thing_before_the_date));
    rt::gset(n::G_THE_MEAN_NOTE, rt::pattern(rt::k(K + 186 /* \\s*\\(\\s*(?:i\\s+|sorry,?\\s+i\\s+)?mean\\s+([^)]*)\\)\\s*$ */), &V::Int(2))?);
    rt::gset(n::G_JOINED_TO_A_DATE, rt::pattern(rt::k(K + 187), &V::Int(0))?);
    rt::gset(n::G__the_line_put_right, rt::def(&SIG__the_line_put_right, vec![], self::_the_line_put_right));
    rt::gset(n::G__dated, rt::def(&SIG__dated, vec![], self::_dated));
    rt::gset(n::G_LEAD, rt::k(K + 188).clone());
    rt::gset(n::G__lead, rt::def(&SIG__lead, vec![], self::_lead));
    rt::gset(n::G__time_for, rt::def(&SIG__time_for, vec![], self::_time_for));
    rt::gset(n::G_MONTH_AFTER_THE_DAY, rt::pattern(&rt::add(&rt::add(rt::k(K + 189 /* ^\\s+(?:of\\s+)?(?: */), &rt::method(rt::k(K + 161 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_MONTHS, "MONTHS")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?)?, rt::k(K + 190 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G_A_THING_NAMED, rt::pattern(rt::k(K + 191), &V::Int(2))?);
    rt::gset(n::G__with_the_month_after, rt::def(&SIG__with_the_month_after, vec![], self::_with_the_month_after));
    rt::gset(n::G__names_a_thing_of_its_own, rt::def(&SIG__names_a_thing_of_its_own, vec![], self::_names_a_thing_of_its_own));
    rt::gset(n::G__a_doing_word, rt::def(&SIG__a_doing_word, vec![], self::_a_doing_word));
    rt::gset(n::G__plain, rt::def(&SIG__plain, vec![], self::_plain));
    rt::gset(n::G__put_right, rt::def(&SIG__put_right, vec![], self::_put_right));
    rt::gset(n::G_SAME_THING, { let mut d353 = rt::Dict::default();
rt::dict_put(&mut d353, rt::k(K + 192 /* wedding */).clone(), rt::b(B::frozenset, &[rt::split(rt::k(K + 193 /* married marry marrying wed weddings */))?], &[])?)?;
rt::dict_put(&mut d353, rt::k(K + 194 /* married */).clone(), rt::b(B::frozenset, &[rt::split(rt::k(K + 195 /* wedding weddings marry marrying wed */))?], &[])?)?;
rt::dict_put(&mut d353, rt::k(K + 196 /* marry */).clone(), rt::b(B::frozenset, &[rt::split(rt::k(K + 197 /* wedding weddings married marrying */))?], &[])?)?;
rt::dict_put(&mut d353, rt::k(K + 198 /* baby */).clone(), rt::b(B::frozenset, &[rt::split(rt::k(K + 199 /* pregnant pregnancy birth born due babies */))?], &[])?)?;
rt::dict_put(&mut d353, rt::k(K + 200 /* babies */).clone(), rt::b(B::frozenset, &[rt::split(rt::k(K + 201 /* pregnant pregnancy birth born due baby */))?], &[])?)?;
rt::dict_put(&mut d353, rt::k(K + 202 /* pregnant */).clone(), rt::b(B::frozenset, &[rt::split(rt::k(K + 203 /* baby babies pregnancy birth due */))?], &[])?)?;
rt::dict_put(&mut d353, rt::k(K + 204 /* pregnancy */).clone(), rt::b(B::frozenset, &[rt::split(rt::k(K + 205 /* baby babies pregnant birth due */))?], &[])?)?;
rt::dict_put(&mut d353, rt::k(K + 206 /* job */).clone(), rt::b(B::frozenset, &[rt::split(rt::k(K + 207 /* work working career */))?], &[])?)?;
rt::dict_put(&mut d353, rt::k(K + 208 /* work */).clone(), rt::b(B::frozenset, &[rt::split(rt::k(K + 209 /* job career */))?], &[])?)?;
V::dict(d353) });
    rt::gset(n::G__a_date_said, rt::def(&SIG__a_date_said, vec![], self::_a_date_said));
    rt::gset(n::G__same, rt::def(&SIG__same, vec![], self::_same));
    rt::gset(n::G__root, rt::def(&SIG__root, vec![], self::_root));
    rt::gset(n::G_NOT_A_PLURAL, rt::k(K + 210).clone());
    rt::gset(n::G__a_plural_stem, rt::def(&SIG__a_plural_stem, vec![], self::_a_plural_stem));
    rt::gset(n::G_ASKS_WHERE, rt::pattern(rt::k(K + 211 /* \\bwhere(?:abouts)?\\b */), &V::Int(2))?);
    rt::gset(n::G_ASKS_WHEN, rt::pattern(rt::k(K + 212), &V::Int(2))?);
    rt::gset(n::G_ASKS_THE_MONTH, rt::pattern(rt::k(K + 213 /* \\b(?:which|what) month\\b */), &V::Int(2))?);
    rt::gset(n::G_ASKS_THE_DAY, rt::pattern(rt::k(K + 214 /* \\b(?:which|what) (?:day|week)\\b */), &V::Int(2))?);
    rt::gset(n::G_NO_PLACE, rt::b(B::frozenset, &[rt::split(rt::k(K + 215))?], &[])?);
    rt::gset(n::G_A_VERB, rt::b(B::frozenset, &[rt::split(rt::k(K + 216))?], &[])?);
    rt::gset(n::G_GOES_TO, rt::pattern(rt::k(K + 217), &V::Int(2))?);
    rt::gset(n::G_PLACE_PREP, rt::pattern(rt::k(K + 218 /* \\b(?:to|towards|via)\\s+(\\S.*)$ */), &V::Int(2))?);
    rt::gset(n::G_TRAILING_JOINER, rt::pattern(rt::k(K + 219), &V::Int(2))?);
    rt::gset(n::G_the_part_asked, rt::def(&SIG_the_part_asked, vec![V::Undef, V::Undef, V::None, V::None], self::the_part_asked));
    rt::gset(n::G__the_place, rt::def(&SIG__the_place, vec![V::Undef, V::Undef, V::None], self::_the_place));
    rt::gset(n::G__a_name, rt::def(&SIG__a_name, vec![], self::_a_name));
    rt::gset(n::G__without_the_date, rt::def(&SIG__without_the_date, vec![], self::_without_the_date));
    rt::gset(n::G__names_a_place, rt::def(&SIG__names_a_place, vec![], self::_names_a_place));
    rt::gset(n::G__the_dates_in, rt::def(&SIG__the_dates_in, vec![], self::_the_dates_in));
    rt::gset(n::G__the_date_asked, rt::def(&SIG__the_date_asked, vec![], self::_the_date_asked));
    rt::gset(n::G_SAYS_IT_IS_COMING, rt::pattern(rt::k(K + 220), &V::Int(2))?);
    rt::gset(n::G_GOING_ON, rt::pattern(rt::k(K + 221 /* \\b(?:i|we|they|he|she)(?:'?m|'?re|'?s)?\\s+[a-z]+ing\\b */), &V::Int(2))?);
    rt::gset(n::G_WAS_GOING_ON, rt::pattern(rt::k(K + 222 /* \\b(?:was|were|had|been)\\b */), &V::Int(2))?);
    rt::gset(n::G_ALREADY_DONE_ASK, rt::pattern(rt::k(K + 223), &V::Int(2))?);
    rt::gset(n::G_SAYS_IT_AGAIN, rt::pattern(rt::k(K + 224), &V::Int(2))?);
    rt::gset(n::G_HOW_OFTEN, rt::pattern(rt::k(K + 225 /* \\bhow\\s+(?:often|many\\s+times)\\b */), &V::Int(2))?);
    rt::gset(n::G_already_answer, rt::def(&SIG_already_answer, vec![], self::already_answer));
    rt::gset(n::G_AN_ASK_IN_THE_PAST, rt::pattern(rt::k(K + 226 /* \\b(?:did|was|were|had|have\\s+i|has\\s+it)\\b */), &V::Int(2))?);
    rt::gset(n::G__has_happened, rt::def(&SIG__has_happened, vec![], self::_has_happened));
    rt::gset(n::G__was_sentence, rt::def(&SIG__was_sentence, vec![], self::_was_sentence));
    rt::gset(n::G__sentence, rt::def(&SIG__sentence, vec![], self::_sentence));
    rt::gset(n::G_AN_INTERVAL_AHEAD, rt::pattern(rt::k(K + 227), &V::Int(2))?);
    rt::gset(n::G_INTERVAL_JOINERS, rt::b(B::frozenset, &[rt::split(rt::k(K + 228))?], &[])?);
    rt::gset(n::G__the_interval_it_means, rt::def(&SIG__the_interval_it_means, vec![], self::_the_interval_it_means));
    rt::gset(n::G__said_before_now, rt::def(&SIG__said_before_now, vec![], self::_said_before_now));
    rt::gset(n::G_UNTIL_A_LEARNING, rt::pattern(rt::k(K + 229), &V::Int(2))?);
    rt::gset(n::G_UNTIL_ASK, rt::pattern(rt::k(K + 230), &V::Int(2))?);
    rt::gset(n::G_AGO_ASK, rt::pattern(rt::k(K + 231 /* \\b(?:ago|since|back\\s+was|has\\s+it\\s+been)\\b */), &V::Int(2))?);
    rt::gset(n::G_SAID_IN_THE_PAST, rt::pattern(rt::k(K + 232), &V::Int(2))?);
    rt::gset(n::G_NOT_IN_THE_PAST, rt::pattern(rt::k(K + 233), &V::Int(2))?);
    rt::gset(n::G__said_in_the_past, rt::def(&SIG__said_in_the_past, vec![], self::_said_in_the_past));
    rt::gset(n::G_UNTIL_COUNTDOWN, rt::pattern(rt::k(K + 234), &V::Int(2))?);
    rt::gset(n::G_UNTIL_NAMES_THE_EVENT, rt::b(B::frozenset, &[rt::k(K + 235).clone()], &[])?);
    rt::gset(n::G_BARE_UNIT_ASK, rt::pattern(rt::k(K + 236), &V::Int(2))?);
    rt::gset(n::G_A_LENGTH_IN_THE_LINE, rt::pattern(rt::k(K + 237), &V::Int(2))?);
    rt::gset(n::G_A_COUNT_TAIL, rt::pattern(rt::k(K + 238), &V::Int(2))?);
    rt::gset(n::G_A_TRIP_SAID, rt::b(B::frozenset, &[rt::split(rt::k(K + 239 /* trip vacation honeymoon */))?], &[])?);
    rt::gset(n::G_A_GOING, rt::b(B::frozenset, &[rt::split(rt::k(K + 240 /* going off flying travelling traveling heading driving */))?], &[])?);
    rt::gset(n::G_NOT_A_PLACE, rt::b(B::frozenset, &[rt::split(rt::k(K + 241))?], &[])?);
    rt::gset(n::G__a_trip_is_named, rt::def(&SIG__a_trip_is_named, vec![], self::_a_trip_is_named));
    rt::gset(n::G__a_bare_unit_ask_wants_a_length, rt::def(&SIG__a_bare_unit_ask_wants_a_length, vec![], self::_a_bare_unit_ask_wants_a_length));
    rt::gset(n::G_until_ask_matches, rt::def(&SIG_until_ask_matches, vec![V::Undef, V::None], self::until_ask_matches));
    rt::gset(n::G_UNTIL_THROWS, rt::b(B::frozenset, &[rt::split(rt::k(K + 242))?], &[])?);
    rt::gset(n::G_MONTH_NUMBER, rt::k(K + 243).clone());
    rt::gset(n::G_MONTH_NAME, { let mut d354 = rt::Dict::default();
    for x355 in rt::iter(&rt::method(&rt::g_checked(n::G_MONTH_NUMBER, "MONTH_NUMBER")?, "items", &[], &[])?)? {
    let u356 = rt::unpack(&x355, 2)?;
    let v_name = u356[0].clone();
    let v_number = u356[1].clone();
    let (a354, b354) = (v_number.clone(), rt::method(&v_name, "capitalize", &[], &[])?);
    rt::dict_put(&mut d354, a354, b354)?;
    }
V::dict(d354) });
    rt::gset(n::G_WEEKDAY_NUMBER, rt::k(K + 244).clone());
    rt::gset(n::G_WEEKDAY_NAME, { let mut d357 = rt::Dict::default();
    for x358 in rt::iter(&rt::method(&rt::g_checked(n::G_WEEKDAY_NUMBER, "WEEKDAY_NUMBER")?, "items", &[], &[])?)? {
    let u359 = rt::unpack(&x358, 2)?;
    let v_name = u359[0].clone();
    let v_number = u359[1].clone();
    let (a357, b357) = (v_number.clone(), rt::method(&v_name, "capitalize", &[], &[])?);
    rt::dict_put(&mut d357, a357, b357)?;
    }
V::dict(d357) });
    rt::gset(n::G__today, rt::def(&SIG__today, vec![], self::_today));
    rt::gset(n::G_until_answer, rt::def(&SIG_until_answer, vec![], self::until_answer));
    rt::gset(n::G__the_date_it_means, rt::def(&SIG__the_date_it_means, vec![], self::_the_date_it_means));
    rt::gset(n::G__the_newest_date, rt::def(&SIG__the_newest_date, vec![], self::_the_newest_date));
    rt::gset(n::G__a_day_but_no_month, rt::def(&SIG__a_day_but_no_month, vec![], self::_a_day_but_no_month));
    rt::gset(n::G__the_month_in_play, rt::def(&SIG__the_month_in_play, vec![], self::_the_month_in_play));
    rt::gset(n::G_A_DATE_WORD, rt::bit_or(&rt::bit_or(&rt::b(B::frozenset, &[rt::g_checked(n::G_MONTH_NUMBER, "MONTH_NUMBER")?], &[])?, &rt::b(B::frozenset, &[rt::g_checked(n::G_WEEKDAY_NUMBER, "WEEKDAY_NUMBER")?], &[])?)?, &rt::b(B::frozenset, &[rt::k(K + 245).clone()], &[])?)?);
    rt::gset(n::G_DAY_NUMBER, rt::pattern(rt::k(K + 246 /* ^\\d{1,2}(?:st|nd|rd|th)?$ */), &V::Int(0))?);
    rt::gset(n::G_A_DATE_ITSELF, rt::bit_or(&rt::bit_or(&rt::b(B::frozenset, &[rt::g_checked(n::G_MONTH_NUMBER, "MONTH_NUMBER")?], &[])?, &rt::b(B::frozenset, &[rt::g_checked(n::G_WEEKDAY_NUMBER, "WEEKDAY_NUMBER")?], &[])?)?, &rt::b(B::frozenset, &[rt::k(K + 247).clone()], &[])?)?);
    rt::gset(n::G_FILLER, rt::b(B::frozenset, &[rt::k(K + 248).clone()], &[])?);
    rt::gset(n::G__a_day_number, rt::def(&SIG__a_day_number, vec![], self::_a_day_number));
    rt::gset(n::G__the_day, rt::def(&SIG__the_day, vec![V::Undef, V::None], self::_the_day));
    rt::gset(n::G__this_month_or_next, rt::def(&SIG__this_month_or_next, vec![], self::_this_month_or_next));
    rt::gset(n::G__a_year_for, rt::def(&SIG__a_year_for, vec![], self::_a_year_for));
    rt::gset(n::G__days_in, rt::def(&SIG__days_in, vec![], self::_days_in));
    rt::gset(n::G__last_day, rt::def(&SIG__last_day, vec![], self::_last_day));
    rt::gset(n::G__add_months, rt::def(&SIG__add_months, vec![], self::_add_months));
    rt::gset(n::G__how_long, rt::def(&SIG__how_long, vec![], self::_how_long));
    rt::gset(n::G__how_long_ago, rt::def(&SIG__how_long_ago, vec![], self::_how_long_ago));
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G__a_day_in_the_past, rt::def(&SIG__a_day_in_the_past, vec![], self::_a_day_in_the_past));
    rt::gset(n::G__the_day_said, rt::def(&SIG__the_day_said, vec![], self::_the_day_said));
    rt::gset(n::G__DAY_NAMED, rt::pattern(rt::k(K + 249), &V::Int(2))?);
    rt::gset(n::G__MOVED, rt::pattern(rt::k(K + 250), &V::Int(2))?);
    rt::gset(n::G__PLAN_VERB, rt::pattern(rt::k(K + 251), &V::Int(2))?);
    rt::gset(n::G__POINTS_AT_IT, rt::pattern(rt::k(K + 252 /* \\b(?:it|that|this)\\b */), &V::Int(2))?);
    rt::gset(n::G_a_plan_moved_to_a_day, rt::def(&SIG_a_plan_moved_to_a_day, vec![], self::a_plan_moved_to_a_day));
    rt::gset(n::G_HOW_LONG_ASK, rt::pattern(rt::k(K + 253), &V::Int(2))?);
    rt::gset(n::G_NOT_A_LENGTH_ASK, rt::pattern(rt::k(K + 254), &V::Int(2))?);
    rt::gset(n::G_AGO_LENGTH, rt::pattern(rt::k(K + 255), &V::Int(2))?);
    rt::gset(n::G_LAST_LENGTH, rt::pattern(rt::k(K + 256 /* \\blast\\s+(?P<unit>week|fortnight|month|year)\\b */), &V::Int(2))?);
    rt::gset(n::G_FOR_LENGTH, rt::pattern(rt::k(K + 257), &V::Int(2))?);
    rt::gset(n::G_WEEKDAY_SAID, rt::pattern(rt::k(K + 258), &V::Int(2))?);
    rt::gset(n::G_WEEKDAYS, rt::k(K + 259).clone());
    rt::gset(n::G_A_YEAR_SAID, rt::pattern(rt::k(K + 260 /* \\b(?:19|20)\\d\\d\\b */), &V::Int(0))?);
    rt::gset(n::G_BEGAN, rt::pattern(rt::k(K + 261), &V::Int(2))?);
    rt::gset(n::G_ASKED_ABOUT_THE_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 262))?], &[])?);
    rt::gset(n::G_NUMBER_WORDS, rt::k(K + 263).clone());
    rt::gset(n::G_A_UNIT_OF_TIME, rt::k(K + 264).clone());
    rt::gset(n::G_how_long_answer, rt::def(&SIG_how_long_answer, vec![], self::how_long_answer));
    rt::gset(n::G_DAY_PUT_RIGHT, rt::pattern(rt::k(K + 265), &V::Int(2))?);
    rt::gset(n::G_A_DAY_FORM, rt::pattern(rt::k(K + 266 /* \\b(?:\\d+|last\\s+(?:week|month|year))\\b */), &V::Int(2))?);
    rt::gset(n::G__a_day_put_right, rt::def(&SIG__a_day_put_right, vec![], self::_a_day_put_right));
    rt::gset(n::G__the_lines_that_began, rt::def(&SIG__the_lines_that_began, vec![], self::_the_lines_that_began));
    rt::gset(n::G__names_it, rt::def(&SIG__names_it, vec![], self::_names_it));
    rt::gset(n::G__the_length_from, rt::def(&SIG__the_length_from, vec![], self::_the_length_from));
    rt::gset(n::G_memory_of_one, rt::def(&SIG_memory_of_one, vec![], self::memory_of_one));
    rt::gset(n::G__a_count, rt::def(&SIG__a_count, vec![], self::_a_count));
    rt::gset(n::G__the_day_a_span_names, rt::def(&SIG__the_day_a_span_names, vec![], self::_the_day_a_span_names));
    rt::gset(n::G__the_day_a_weekday_names, rt::def(&SIG__the_day_a_weekday_names, vec![], self::_the_day_a_weekday_names));
    rt::gset(n::G__the_month_number, rt::def(&SIG__the_month_number, vec![], self::_the_month_number));
    rt::gset(n::G__the_month_back, rt::def(&SIG__the_month_back, vec![], self::_the_month_back));
    rt::gset(n::G__the_month_name, rt::def(&SIG__the_month_name, vec![], self::_the_month_name));
    rt::gset(n::G__a_day_said, rt::def(&SIG__a_day_said, vec![], self::_a_day_said));
    rt::gset(n::G__an_ordinal_end, rt::def(&SIG__an_ordinal_end, vec![], self::_an_ordinal_end));
    rt::gset(n::G_SPELLED_COUNT, rt::k(K + 267).clone());
    rt::gset(n::G__a_count_said, rt::def(&SIG__a_count_said, vec![], self::_a_count_said));
    rt::gset(n::G__a_length_in_words, rt::def(&SIG__a_length_in_words, vec![], self::_a_length_in_words));
    rt::gset(n::G__about, rt::def(&SIG__about, vec![], self::_about));
    rt::gset(n::G__tidy, rt::def(&SIG__tidy, vec![], self::_tidy));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    init_1()?;
    Ok(())
}
