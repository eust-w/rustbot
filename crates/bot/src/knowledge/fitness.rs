//! Generated from `bot/knowledge/fitness.py` by tools/py2rs.py.
//!
//! Fitness: getting started, how much to do, and what a short session is worth.
//!
//! The answers lane owns this domain. Data only, on the shared matcher: one Entry per thing
//! people ask about (starting to run, a first 10k, sore muscles, steps) and the help a good
//! coach would give in two sentences.
//!
//! It also holds the session itself - how many sets and reps, how heavy, how long between sets,
//! when to add weight, how long to be there, whether to train to failure. Each of those is a
//! different question with a different answer, so each is its own entry, keyed on the words its
//! own question is asked with and leading with the number the person came for.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 179;
const K: u32 = 25537;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 15541;
    pub const G_A_HOUSE_WARMING_UP: u32 = 15542;
    pub const G_entry: u32 = 15543;
    pub const G_the_back_is_a_body_part: u32 = 15544;
    pub const G__the_part_is_a_persons: u32 = 15545;
    pub const G__MINUTE_WORDS: u32 = 15546;
    pub const G__MINUTES_COUNTED: u32 = 15547;
    pub const G__MINUTES_NAMED: u32 = 15548;
    pub const G__minutes: u32 = 15549;
    pub const G__minute_phrase: u32 = 15550;
    pub const G__PRESS_UP_PLAN: u32 = 15551;
    pub const G__PULL_UP_PLAN: u32 = 15552;
    pub const G__the_rep_plan: u32 = 15553;
    pub const G__ACHE_DAY: u32 = 15554;
    pub const G__ACHE_SOMEONE_ELSE: u32 = 15555;
    pub const G__the_ache_has_its_day: u32 = 15556;
    pub const G__short_workout: u32 = 15557;
    pub const G_THE_COUNT_OF_SESSIONS: u32 = 15558;
    pub const G_THE_HOUR_ITSELF: u32 = 15559;
    pub const G__MONEY_IN_THE_LINE: u32 = 15560;
    pub const G__not_a_fare: u32 = 15561;
    pub const G__a_count_beside_the_hour: u32 = 15562;
    pub const G__A_TIME_IS_ASKED: u32 = 15563;
    pub const G__a_time_is_asked: u32 = 15564;
    pub const G__short_cardio: u32 = 15565;
    pub const G__stretch_when: u32 = 15566;
    pub const G_ANSWERS: u32 = 15567;
    pub const G__ABS_NAMES: u32 = 15568;
    pub const G__tone_or_abs: u32 = 15569;
    pub const G__EVERY_DAY_ASK: u32 = 15570;
    pub const G__an_ask_about_training_every_day: u32 = 15571;
    pub const G_GYM_KIT_ASKS: u32 = 15572;
    pub const G_ENTRIES: u32 = 15573;
    pub const G__WALK_PACE: u32 = 15574;
    pub const G__WALK_PACE_ASK: u32 = 15575;
    pub const G__PACE_WORD: u32 = 15576;
    pub const G__NOT_A_WALK: u32 = 15577;
    pub const G__a_question_about_pace: u32 = 15578;
    pub const G_activity: u32 = 15579;
}


/// How many minutes the line is about, or 0 when it does not say.
pub fn _minutes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_match = V::Undef;
    let mut v_digits = V::Undef;
    let mut v_word = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } }))?;
    v_found = V::list(vec![]);
    'l3: for x2 in rt::iter(&rt::method(&rt::g(n::G__MINUTES_NAMED), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x2;
        let p4_0 = rt::method(&v_match, "group", &[V::Int(1)], &[])?;
        let p4_1 = rt::method(&{ let o5 = rt::method(&v_match, "group", &[V::Int(2)], &[])?; if rt::truthy(&o5) { o5 } else { rt::k(K + 0 /*  */).clone() } }, "replace", &[rt::k(K + 1 /* - */).clone(), rt::k(K + 2 /*   */).clone()], &[])?;
        v_digits = p4_0;
        v_word = p4_1;
        if rt::truthy(&v_digits) {
            let _ = rt::method(&v_found, "append", &[rt::b(B::int, &[v_digits.clone()], &[])?], &[])?;
        } else {
            if rt::contains(&rt::g(n::G__MINUTE_WORDS), &v_word)? {
                let _ = rt::method(&v_found, "append", &[rt::index(&rt::g(n::G__MINUTE_WORDS), &v_word)?], &[])?;
            }
        }
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 3 /* \\bhalf an hour\\b */).clone(), v_text.clone()], &[])?) {
        let _ = rt::method(&v_found, "append", &[V::Int(30)], &[])?;
    } else {
        if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 4 /* \\b(?:an|one|1)\\s+hour\\b */).clone(), v_text.clone()], &[])?) {
            let _ = rt::method(&v_found, "append", &[V::Int(60)], &[])?;
        }
    }
    return Ok(if rt::truthy(&v_found) { rt::b(B::max, &[v_found.clone()], &[])? } else { V::Int(0) });
}
static SIG__minutes: rt::Sig = rt::Sig { name: "_minutes", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The number as a word where it is a word people say, else the digits.
pub fn _minute_phrase(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_minutes = a[0].clone();
    return Ok({ let o6 = rt::get(&rt::g(n::G__MINUTES_COUNTED), &v_minutes)?; if rt::truthy(&o6) { o6 } else { rt::str(&v_minutes) } });
}
static SIG__minute_phrase: rt::Sig = rt::Sig { name: "_minute_phrase", params: &["minutes"], positional: 1, vararg: false, kwarg: false };

/// The progression for the move the line actually names.
pub fn _the_rep_plan(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o13 = rt::get(&{ let o15 = v_understood.clone(); if rt::truthy(&o15) { o15 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o13) { o13 } else { { let o10 = rt::get(&{ let o12 = v_understood.clone(); if rt::truthy(&o12) { o12 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o10) { o10 } else { rt::method(rt::k(K + 2 /*   */), "join", &[{ let o7 = rt::get(&{ let o9 = v_understood.clone(); if rt::truthy(&o9) { o9 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* words */))?; if rt::truthy(&o7) { o7 } else { rt::k(K + 5).clone() } }], &[])? } } } }))?;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 9 /* \\b(?:pull|chin)[\\s-]?ups?\\b */).clone(), v_text.clone()], &[])?) {
        return Ok(rt::g(n::G__PULL_UP_PLAN));
    }
    return Ok(rt::g(n::G__PRESS_UP_PLAN));
}
static SIG__the_rep_plan: rt::Sig = rt::Sig { name: "_the_rep_plan", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// False when the line names no day after the exercise, or the ache is somebody else's.
///
/// The part still has to belong to a person rather than a chair (body.py's test), because a
/// table's legs hurt too.
pub fn _the_ache_has_its_day(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    if !rt::truthy(&crate::knowledge::body::_the_part_is_a_persons(&[v_understood.clone()])?) {
        return Ok(V::Bool(false));
    }
    v_said = rt::lower(&rt::str(&{ let o19 = rt::get(&{ let o21 = v_understood.clone(); if rt::truthy(&o21) { o21 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o19) { o19 } else { { let o16 = rt::get(&{ let o18 = v_understood.clone(); if rt::truthy(&o18) { o18 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o16) { o16 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    if rt::truthy(&rt::method(&rt::g(n::G__ACHE_SOMEONE_ELSE), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__ACHE_DAY), "search", &[v_said.clone()], &[])?)));
}
static SIG__the_ache_has_its_day: rt::Sig = rt::Sig { name: "_the_ache_has_its_day", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The kitchen-floor circuit, sized to the minutes the person says they have.
pub fn _short_workout(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_minutes = V::Undef;
    let mut v_circuit = V::Undef;
    let mut v_keeps = V::Undef;
    v_minutes = self::_minutes(&[{ let o25 = rt::get(&{ let o27 = v_understood.clone(); if rt::truthy(&o27) { o27 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o25) { o25 } else { rt::method(rt::k(K + 2 /*   */), "join", &[{ let o22 = rt::get(&{ let o24 = v_understood.clone(); if rt::truthy(&o24) { o24 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* words */))?; if rt::truthy(&o22) { o22 } else { rt::k(K + 5).clone() } }], &[])? } }])?;
    v_circuit = rt::k(K + 10).clone();
    v_keeps = rt::k(K + 11).clone();
    if (rt::truthy(&v_minutes) && rt::le(&v_minutes, &V::Int(5))?) {
        return Ok(rt::add(&rt::add(&rt::add(rt::k(K + 12 /* Even  */), &self::_minute_phrase(&[v_minutes.clone()])?)?, rt::k(K + 13))?, &v_keeps)?);
    }
    if rt::truthy(&v_minutes) {
        if rt::ge(&v_minutes, &V::Int(30))? {
            return Ok(rt::add(&rt::add(&rt::add(rt::k(K + 14 /* With  */), &self::_minute_phrase(&[v_minutes.clone()])?)?, rt::k(K + 15))?, &v_keeps)?);
        }
        if rt::eq(&v_minutes, &V::Int(20)) {
            return Ok(rt::add(&rt::add(&rt::add(rt::k(K + 16 /* With 20 minutes, do a circuit:  */), &v_circuit)?, rt::k(K + 17 /* .  */))?, &v_keeps)?);
        }
        return Ok(rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 14 /* With  */), &self::_minute_phrase(&[v_minutes.clone()])?)?, rt::k(K + 18 /*  minutes, do a circuit:  */))?, &v_circuit)?, rt::k(K + 17 /* .  */))?, &v_keeps)?);
    }
    return Ok(rt::add(&rt::add(&rt::add(rt::k(K + 19 /* In the time you have, do a circuit:  */), &v_circuit)?, rt::k(K + 17 /* .  */))?, &v_keeps)?);
}
static SIG__short_workout: rt::Sig = rt::Sig { name: "_short_workout", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// False when the line is about what something costs: the circuit is no answer to a fare.
pub fn _not_a_fare(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 2 /*   */), &rt::lower(&rt::str(&{ let o28 = rt::get(&{ let o30 = v_understood.clone(); if rt::truthy(&o30) { o30 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o28) { o28 } else { rt::k(K + 0 /*  */).clone() } }))?)?, rt::k(K + 2 /*   */))?;
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__MONEY_IN_THE_LINE), "search", &[v_said.clone()], &[])?)));
}
static SIG__not_a_fare: rt::Sig = rt::Sig { name: "_not_a_fare", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the line asks how many times a week and names no hour of the day.
///
/// "how many times a week should i run" is a count of sessions, and the row that answers
/// "how often should i run" is the better one. But a count said *beside* an hour still asks
/// about the hour: "should i run in the morning if i only run twice a week" and "what time of
/// day should i run, i want to go 3 times a week" were both told how many runs to do, and the
/// second one reached a holiday card when this row stood down, because nothing else answered.
pub fn _a_count_beside_the_hour(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 2 /*   */), &rt::lower(&rt::str(&{ let o31 = rt::get(&{ let o33 = v_understood.clone(); if rt::truthy(&o33) { o33 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o31) { o31 } else { rt::k(K + 0 /*  */).clone() } }))?)?, rt::k(K + 2 /*   */))?;
    if !{ let mut r34 = false;
    'g34: for x35 in rt::iter(&rt::g(n::G_THE_COUNT_OF_SESSIONS))? {
    let v_phrase = x35;
    if rt::contains(&v_said, &v_phrase)? { r34 = true; break 'g34; }
    }
r34 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r36 = false;
    'g36: for x37 in rt::iter(&rt::g(n::G_THE_HOUR_ITSELF))? {
    let v_phrase = x37;
    if rt::contains(&v_said, &v_phrase)? { r36 = true; break 'g36; }
    }
r36 }));
}
static SIG__a_count_beside_the_hour: rt::Sig = rt::Sig { name: "_a_count_beside_the_hour", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the line does not ask when: a session already had, or a beginner's tips.
pub fn _a_time_is_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 2 /*   */), &rt::lower(&rt::str(&{ let o38 = rt::get(&{ let o40 = v_understood.clone(); if rt::truthy(&o40) { o40 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o38) { o38 } else { rt::k(K + 0 /*  */).clone() } }))?)?, rt::k(K + 2 /*   */))?;
    return Ok(V::Bool({ let mut r41 = false;
    'g41: for x42 in rt::iter(&rt::g(n::G__A_TIME_IS_ASKED))? {
    let v_phrase = x42;
    if rt::contains(&v_said, &v_phrase)? { r41 = true; break 'g41; }
    }
r41 }));
}
static SIG__a_time_is_asked: rt::Sig = rt::Sig { name: "_a_time_is_asked", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Twenty minutes a day, or honestly less when that is what the person has.
pub fn _short_cardio(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_minutes = V::Undef;
    v_minutes = self::_minutes(&[{ let o46 = rt::get(&{ let o48 = v_understood.clone(); if rt::truthy(&o48) { o48 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o46) { o46 } else { rt::method(rt::k(K + 2 /*   */), "join", &[{ let o43 = rt::get(&{ let o45 = v_understood.clone(); if rt::truthy(&o45) { o45 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* words */))?; if rt::truthy(&o43) { o43 } else { rt::k(K + 5).clone() } }], &[])? } }])?;
    if (rt::truthy(&v_minutes) && rt::lt(&v_minutes, &V::Int(20))?) {
        return Ok(rt::add(&rt::method(&self::_minute_phrase(&[v_minutes.clone()])?, "capitalize", &[], &[])?, rt::k(K + 20))?);
    }
    if (rt::truthy(&v_minutes) && rt::ge(&v_minutes, &V::Int(20))?) {
        return Ok(rt::add(&rt::method(&self::_minute_phrase(&[v_minutes.clone()])?, "capitalize", &[], &[])?, rt::k(K + 21))?);
    }
    return Ok(rt::k(K + 22).clone());
}
static SIG__short_cardio: rt::Sig = rt::Sig { name: "_short_cardio", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// After, not before - unless the line named a session that warms up first.
///
/// A line that already says "after" is asking to be told it is right, not for the comparison:
/// "will i need to stretch after?" opened with "After, not before" as if it had asked both.
pub fn _stretch_when(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_opening = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 2 /*   */), &rt::lower(&rt::str(&{ let o49 = rt::get(&{ let o51 = v_understood.clone(); if rt::truthy(&o51) { o51 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o49) { o49 } else { rt::k(K + 0 /*  */).clone() } }))?)?, rt::k(K + 2 /*   */))?;
    v_opening = rt::k(K + 23 /* Yes, after: */).clone();
    if (rt::contains(&v_said, rt::k(K + 24 /*  before  */))? && !rt::contains(&v_said, rt::k(K + 25 /*  after  */))?) {
        v_opening = rt::k(K + 26 /* Not before, no - after: */).clone();
    } else {
        if (rt::contains(&v_said, rt::k(K + 24 /*  before  */))? || !rt::contains(&v_said, rt::k(K + 25 /*  after  */))?) {
            v_opening = rt::k(K + 27 /* After, not before: */).clone();
        }
    }
    return Ok(rt::add(&v_opening, rt::k(K + 28))?);
}
static SIG__stretch_when: rt::Sig = rt::Sig { name: "_stretch_when", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// What abs are, or how to get them to show: the same muscle, the same deficit.
pub fn _tone_or_abs(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_words = V::Undef;
    let mut v_names_the_muscle = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o55 = rt::get(&{ let o57 = v_understood.clone(); if rt::truthy(&o57) { o57 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o55) { o55 } else { { let o52 = rt::get(&{ let o54 = v_understood.clone(); if rt::truthy(&o54) { o54 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o52) { o52 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    v_words = V::set({ let mut t58 = rt::Set::default();
    for x59 in rt::iter(&{ let o60 = rt::get(&{ let o62 = v_understood.clone(); if rt::truthy(&o62) { o62 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* words */))?; if rt::truthy(&o60) { o60 } else { rt::k(K + 5).clone() } })? {
    let v_one = x59;
    let y58 = rt::lower(&rt::str(&v_one))?;
    rt::set_put(&mut t58, y58)?;
    }
t58 });
    v_names_the_muscle = V::Bool(({ let mut r63 = false;
    'g63: for x64 in rt::iter(&rt::g(n::G__ABS_NAMES))? {
    let v_name = x64;
    if rt::contains(&v_text, &v_name)? { r63 = true; break 'g63; }
    }
r63 } || rt::meets(&v_words, &rt::const_set(rt::k(K + 29), false))?));
    if (rt::truthy(&v_names_the_muscle) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 30).clone(), v_text.clone()], &[])?)) {
        return Ok(rt::k(K + 31).clone());
    }
    return Ok(rt::k(K + 32).clone());
}
static SIG__tone_or_abs: rt::Sig = rt::Sig { name: "_tone_or_abs", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True only for a line that asks about training every day.
///
/// "i go to the gym every morning" is a routine told as news, and the chat acknowledges it; the
/// same words with a question in them ("should i go to the gym every morning", "is it bad to
/// work out every single day") are this row's question. The words alone cannot tell them apart,
/// because the row is keyed on "every morning" and "gym".
pub fn _an_ask_about_training_every_day(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_clean = V::Undef;
    v_clean = rt::str(&{ let o65 = rt::get(&{ let o67 = v_understood.clone(); if rt::truthy(&o67) { o67 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o65) { o65 } else { rt::k(K + 0 /*  */).clone() } });
    if rt::truthy(&rt::method(&rt::g(n::G__EVERY_DAY_ASK), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::get(&rt::method(&{ let o69 = v_understood.clone(); if rt::truthy(&o69) { o69 } else { V::dict(rt::Dict::default()) } }, "get", &[rt::k(K + 33 /* signals */).clone(), V::dict(rt::Dict::default())], &[])?, rt::k(K + 34 /* question_mark */))?)));
}
static SIG__an_ask_about_training_every_day: rt::Sig = rt::Sig { name: "_an_ask_about_training_every_day", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True only for a line that actually asks about the pace.
///
/// Two things the words alone cannot tell apart. First, a walk that has already happened
/// ("i walked 5 miles") is news the chat acknowledges, not a question - and the avoid list
/// cannot hold "walked" because it is a form of the row's own key word. Second, the key holds
/// "steps" and "minutes", which is any line with a number of minutes in it: in a chat about
/// dizzy spells, "i had to sit down on the step for ten minutes" was told the pace of a mile.
/// So the row answers only a line that carries a pace or a judgement word as well.
pub fn _a_question_about_pace(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_clean = V::Undef;
    v_clean = rt::str(&{ let o71 = rt::get(&{ let o73 = v_understood.clone(); if rt::truthy(&o73) { o73 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o71) { o71 } else { rt::k(K + 0 /*  */).clone() } });
    if rt::truthy(&rt::method(&rt::g(n::G__NOT_A_WALK), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 35 /* \\b(i|we|he|she|they)\\b[^.]*\\b(walked|went|did)\\b */).clone(), v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__PACE_WORD), "search", &[v_clean.clone()], &[])?)));
}
static SIG__a_question_about_pace: rt::Sig = rt::Sig { name: "_a_question_about_pace", params: &["understood"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_A_HOUSE_WARMING_UP, rt::import_from(crate::knowledge::lookup::ID, "A_HOUSE_WARMING_UP")?);
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_the_back_is_a_body_part, rt::import_from(crate::knowledge::lookup::ID, "the_back_is_a_body_part")?);
    rt::gset(n::G__the_part_is_a_persons, rt::import_from(crate::knowledge::body::ID, "_the_part_is_a_persons")?);
    rt::gset(n::G__MINUTE_WORDS, rt::k(K + 36).clone());
    rt::gset(n::G__MINUTES_COUNTED, rt::k(K + 37).clone());
    rt::gset(n::G__MINUTES_NAMED, rt::pattern(rt::k(K + 38), &V::Int(0))?);
    rt::gset(n::G__minutes, rt::def(&SIG__minutes, vec![], self::_minutes));
    rt::gset(n::G__minute_phrase, rt::def(&SIG__minute_phrase, vec![], self::_minute_phrase));
    rt::gset(n::G__PRESS_UP_PLAN, rt::k(K + 39).clone());
    rt::gset(n::G__PULL_UP_PLAN, rt::k(K + 40).clone());
    rt::gset(n::G__the_rep_plan, rt::def(&SIG__the_rep_plan, vec![], self::_the_rep_plan));
    rt::gset(n::G__ACHE_DAY, rt::pattern(rt::k(K + 41), &V::Int(0))?);
    rt::gset(n::G__ACHE_SOMEONE_ELSE, rt::pattern(rt::k(K + 42 /* \\b(?:his|her|their)\\b */), &V::Int(0))?);
    rt::gset(n::G__the_ache_has_its_day, rt::def(&SIG__the_ache_has_its_day, vec![], self::_the_ache_has_its_day));
    rt::gset(n::G__short_workout, rt::def(&SIG__short_workout, vec![], self::_short_workout));
    rt::gset(n::G_THE_COUNT_OF_SESSIONS, rt::k(K + 43).clone());
    rt::gset(n::G_THE_HOUR_ITSELF, rt::k(K + 44).clone());
    rt::gset(n::G__MONEY_IN_THE_LINE, rt::pattern(rt::k(K + 45), &V::Int(0))?);
    rt::gset(n::G__not_a_fare, rt::def(&SIG__not_a_fare, vec![], self::_not_a_fare));
    rt::gset(n::G__a_count_beside_the_hour, rt::def(&SIG__a_count_beside_the_hour, vec![], self::_a_count_beside_the_hour));
    rt::gset(n::G__A_TIME_IS_ASKED, rt::k(K + 46).clone());
    rt::gset(n::G__a_time_is_asked, rt::def(&SIG__a_time_is_asked, vec![], self::_a_time_is_asked));
    rt::gset(n::G__short_cardio, rt::def(&SIG__short_cardio, vec![], self::_short_cardio));
    rt::gset(n::G__stretch_when, rt::def(&SIG__stretch_when, vec![], self::_stretch_when));
    rt::gset(n::G_ANSWERS, rt::k(K + 47).clone());
    rt::gset(n::G__ABS_NAMES, rt::k(K + 48).clone());
    rt::gset(n::G__tone_or_abs, rt::def(&SIG__tone_or_abs, vec![], self::_tone_or_abs));
    rt::gset(n::G__EVERY_DAY_ASK, rt::pattern(rt::k(K + 49), &V::Int(2))?);
    rt::gset(n::G__an_ask_about_training_every_day, rt::def(&SIG__an_ask_about_training_every_day, vec![], self::_an_ask_about_training_every_day));
    rt::gset(n::G_GYM_KIT_ASKS, rt::k(K + 50).clone());
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_ENTRIES, V::list({ let mut i74: Vec<V> = Vec::new();
i74.push(crate::knowledge::lookup::entry(&[rt::k(K + 51 /* legs-after-run */).clone(), rt::k(K + 52).clone(), rt::k(K + 53).clone(), rt::k(K + 54).clone(), V::Int(0), rt::k(K + 55).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i74.push(crate::knowledge::lookup::entry(&[rt::k(K + 56 /* run-faster */).clone(), rt::k(K + 57).clone(), rt::k(K + 58).clone(), rt::k(K + 59).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i74.push(crate::knowledge::lookup::entry(&[rt::k(K + 60 /* knees-when-running */).clone(), rt::k(K + 61).clone(), rt::k(K + 62).clone(), rt::k(K + 63).clone(), V::Int(0), rt::k(K + 64).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i74.push(crate::knowledge::lookup::entry(&[rt::k(K + 65 /* back-after-running */).clone(), rt::k(K + 66).clone(), rt::k(K + 67).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::k(K + 68).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i74.push(crate::knowledge::lookup::entry(&[rt::k(K + 69 /* insoles-help */).clone(), rt::k(K + 70).clone(), rt::k(K + 71).clone(), rt::k(K + 72).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i74.push(crate::knowledge::lookup::entry(&[rt::k(K + 73 /* back-into-running */).clone(), rt::k(K + 74).clone(), rt::k(K + 75).clone(), rt::k(K + 76).clone(), V::Int(0), rt::k(K + 77).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i74.push(crate::knowledge::lookup::entry(&[rt::k(K + 78 /* run-again-after-rest */).clone(), rt::k(K + 79).clone(), rt::k(K + 80).clone(), rt::k(K + 81).clone(), V::Int(0), rt::k(K + 82).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i74.push(crate::knowledge::lookup::entry(&[rt::k(K + 83 /* hours-a-week */).clone(), rt::k(K + 84).clone(), rt::k(K + 85).clone(), rt::k(K + 86).clone(), V::Int(0), rt::k(K + 87).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i74.push(crate::knowledge::lookup::entry(&[rt::k(K + 88 /* what-exercise-to-do */).clone(), rt::k(K + 89).clone(), rt::k(K + 90).clone(), rt::k(K + 91).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i74.push(crate::knowledge::lookup::entry(&[rt::k(K + 92 /* cardio-or-weights */).clone(), rt::k(K + 93).clone(), rt::k(K + 94).clone(), rt::k(K + 95).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i74.push(crate::knowledge::lookup::entry(&[rt::k(K + 96 /* exercise-at-50 */).clone(), rt::k(K + 97).clone(), rt::k(K + 98).clone(), rt::k(K + 99).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i74.push(crate::knowledge::lookup::entry(&[rt::k(K + 100 /* stay-motivated */).clone(), rt::k(K + 101).clone(), rt::k(K + 102).clone(), rt::k(K + 103).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i74.push(crate::knowledge::lookup::entry(&[rt::k(K + 104 /* is-walking-enough */).clone(), rt::k(K + 105).clone(), rt::k(K + 106).clone(), rt::k(K + 107).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i74.push(crate::knowledge::lookup::entry(&[rt::k(K + 108 /* start-walking */).clone(), rt::k(K + 109).clone(), rt::k(K + 110).clone(), rt::k(K + 111).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i74.push(crate::knowledge::lookup::entry(&[rt::k(K + 112 /* 10k-training */).clone(), rt::k(K + 113).clone(), rt::k(K + 114).clone(), rt::k(K + 115).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i74.push(crate::knowledge::lookup::entry(&[rt::k(K + 116 /* race-morning */).clone(), rt::k(K + 117).clone(), rt::k(K + 118).clone(), rt::k(K + 119).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i74.push(crate::knowledge::lookup::entry(&[rt::k(K + 120 /* workout-time */).clone(), rt::k(K + 121).clone(), rt::k(K + 122).clone(), rt::k(K + 123).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok({ let o75 = self::_a_count_beside_the_hour(&[v_understood.clone()])?; if !rt::truthy(&o75) { o75 } else { self::_a_time_is_asked(&[v_understood.clone()])? } })
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i74.push(crate::knowledge::lookup::entry(&[rt::k(K + 124 /* treadmill-or-outside */).clone(), rt::k(K + 125).clone(), rt::k(K + 126).clone(), rt::k(K + 127).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i74.push(crate::knowledge::lookup::entry(&[rt::k(K + 128 /* hiit-or-steady */).clone(), rt::k(K + 129).clone(), rt::k(K + 130).clone(), rt::k(K + 131).clone(), V::Int(1), rt::k(K + 132).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i74.push(crate::knowledge::lookup::entry(&[rt::k(K + 133 /* weights-or-cardio-for-fat */).clone(), rt::k(K + 134).clone(), rt::k(K + 135).clone(), rt::k(K + 136).clone(), V::Int(2), rt::k(K + 137).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i74.push(crate::knowledge::lookup::entry(&[rt::k(K + 138 /* short-workout */).clone(), rt::k(K + 139).clone(), rt::g(n::G__short_workout), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_a_fare), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i74.push(crate::knowledge::lookup::entry(&[rt::k(K + 140 /* back-lifting */).clone(), rt::k(K + 141).clone(), rt::k(K + 142).clone(), rt::k(K + 143).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(crate::knowledge::lookup::n::G_the_back_is_a_body_part), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i74.push(crate::knowledge::lookup::entry(&[rt::k(K + 144 /* strength-start */).clone(), rt::k(K + 145).clone(), rt::k(K + 146).clone(), rt::k(K + 147).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i74.push(crate::knowledge::lookup::entry(&[rt::k(K + 148 /* grip-strength */).clone(), rt::k(K + 149).clone(), rt::k(K + 150).clone(), rt::k(K + 151).clone(), V::Int(0), rt::k(K + 152).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i74.push(crate::knowledge::lookup::entry(&[rt::k(K + 153 /* 20-min-cardio */).clone(), rt::k(K + 154).clone(), rt::g(n::G__short_cardio), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i74.push(crate::knowledge::lookup::entry(&[rt::k(K + 155 /* stretch-when */).clone(), rt::k(K + 156).clone(), rt::g(n::G__stretch_when), rt::k(K + 157).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i74.push(crate::knowledge::lookup::entry(&[rt::k(K + 158 /* stretch-how-long */).clone(), rt::k(K + 159).clone(), rt::k(K + 160).clone(), rt::k(K + 161).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i74.push(crate::knowledge::lookup::entry(&[rt::k(K + 162 /* stretch-worth */).clone(), rt::k(K + 163).clone(), rt::k(K + 164).clone(), rt::k(K + 165).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i74.push(crate::knowledge::lookup::entry(&[rt::k(K + 166 /* flexibility-routine */).clone(), rt::k(K + 167).clone(), rt::k(K + 168).clone(), rt::k(K + 169).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i74.push(crate::knowledge::lookup::entry(&[rt::k(K + 170 /* foam-roll */).clone(), rt::k(K + 171).clone(), rt::k(K + 172).clone(), rt::k(K + 173).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i74.push(crate::knowledge::lookup::entry(&[rt::k(K + 174 /* warm-up */).clone(), rt::k(K + 175).clone(), rt::k(K + 176).clone(), rt::add(rt::k(K + 177), &rt::g_checked(n::G_A_HOUSE_WARMING_UP, "A_HOUSE_WARMING_UP")?)?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i74.push(crate::knowledge::lookup::entry(&[rt::k(K + 178 /* eat-less-or-train-more */).clone(), rt::k(K + 179).clone(), rt::k(K + 180).clone(), rt::k(K + 181).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i74.push(crate::knowledge::lookup::entry(&[rt::k(K + 182 /* eat-around-workout */).clone(), rt::k(K + 183).clone(), rt::k(K + 184).clone(), rt::k(K + 185).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i74.push(crate::knowledge::lookup::entry(&[rt::k(K + 186 /* feet-after-run */).clone(), rt::k(K + 187).clone(), rt::k(K + 188).clone(), rt::k(K + 189).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i74.push(crate::knowledge::lookup::entry(&[rt::k(K + 190 /* plantar-fasciitis */).clone(), rt::k(K + 191).clone(), rt::k(K + 192).clone(), rt::k(K + 193).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i74.push(crate::knowledge::lookup::entry(&[rt::k(K + 194 /* swim-start */).clone(), rt::k(K + 195).clone(), rt::k(K + 196).clone(), rt::k(K + 197).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i74.push(crate::knowledge::lookup::entry(&[rt::k(K + 198 /* press-ups */).clone(), rt::k(K + 199).clone(), rt::g(n::G__the_rep_plan), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i74.push(crate::knowledge::lookup::entry(&[rt::k(K + 200 /* sit-up-form */).clone(), rt::k(K + 201).clone(), rt::k(K + 202).clone(), rt::k(K + 203).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i74.push(crate::knowledge::lookup::entry(&[rt::k(K + 204 /* plank-form */).clone(), rt::k(K + 205).clone(), rt::k(K + 206).clone(), rt::k(K + 207).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i74.push(crate::knowledge::lookup::entry(&[rt::k(K + 208 /* core-exercise-choice */).clone(), rt::k(K + 209).clone(), rt::k(K + 210).clone(), rt::k(K + 211).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i74.push(crate::knowledge::lookup::entry(&[rt::k(K + 212 /* lunge-form */).clone(), rt::k(K + 213).clone(), rt::k(K + 214).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i74.push(crate::knowledge::lookup::entry(&[rt::k(K + 215 /* deadlift-form */).clone(), rt::k(K + 216).clone(), rt::k(K + 217).clone(), rt::k(K + 218).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i74.push(crate::knowledge::lookup::entry(&[rt::k(K + 219 /* doms-two-days */).clone(), rt::k(K + 220).clone(), rt::k(K + 221).clone(), rt::k(K + 222).clone(), V::Int(0), rt::k(K + 223).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_ache_has_its_day), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i74.push(crate::knowledge::lookup::entry(&[rt::k(K + 224 /* stretch-calves */).clone(), rt::k(K + 225).clone(), rt::k(K + 226).clone(), rt::k(K + 227).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i74.push(crate::knowledge::lookup::entry(&[rt::k(K + 228 /* swim-shoulder */).clone(), rt::k(K + 229).clone(), rt::k(K + 230).clone(), rt::k(K + 231).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i74.push(crate::knowledge::lookup::entry(&[rt::k(K + 232 /* tone-up */).clone(), rt::k(K + 233).clone(), rt::g(n::G__tone_or_abs), rt::k(K + 234).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i74.push(crate::knowledge::lookup::entry(&[rt::k(K + 235 /* plank */).clone(), rt::k(K + 236).clone(), rt::k(K + 237).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i74.push(crate::knowledge::lookup::entry(&[rt::k(K + 238 /* yoga-or-pilates */).clone(), rt::k(K + 239).clone(), rt::k(K + 240).clone(), rt::k(K + 241).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i74.push(crate::knowledge::lookup::entry(&[rt::k(K + 242 /* yoga-good-for-you */).clone(), rt::k(K + 243).clone(), rt::k(K + 244).clone(), rt::k(K + 245).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i74.push(crate::knowledge::lookup::entry(&[rt::k(K + 246 /* gym-first-time */).clone(), rt::k(K + 247).clone(), rt::k(K + 248).clone(), rt::add(rt::k(K + 249), &rt::g_checked(n::G_GYM_KIT_ASKS, "GYM_KIT_ASKS")?)?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i74.push(crate::knowledge::lookup::entry(&[rt::k(K + 250 /* fit-at-home */).clone(), rt::k(K + 251).clone(), rt::k(K + 252).clone(), rt::k(K + 253).clone(), V::Int(1), rt::k(K + 254).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i74.push(crate::knowledge::lookup::entry(&[rt::k(K + 255 /* sets-and-reps */).clone(), rt::k(K + 256).clone(), rt::k(K + 257).clone(), rt::k(K + 258).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i74.push(crate::knowledge::lookup::entry(&[rt::k(K + 259 /* rest-between-sets */).clone(), rt::k(K + 260).clone(), rt::k(K + 261).clone(), rt::k(K + 262).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i74.push(crate::knowledge::lookup::entry(&[rt::k(K + 263 /* add-weight */).clone(), rt::k(K + 264).clone(), rt::k(K + 265).clone(), rt::k(K + 266).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i74.push(crate::knowledge::lookup::entry(&[rt::k(K + 267 /* how-heavy */).clone(), rt::k(K + 268).clone(), rt::k(K + 269).clone(), rt::k(K + 270).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i74.push(crate::knowledge::lookup::entry(&[rt::k(K + 271 /* train-to-failure */).clone(), rt::k(K + 272).clone(), rt::k(K + 273).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i74.push(crate::knowledge::lookup::entry(&[rt::k(K + 274 /* session-length */).clone(), rt::k(K + 275).clone(), rt::k(K + 276).clone(), rt::k(K + 277).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i74.push(crate::knowledge::lookup::entry(&[rt::k(K + 278 /* same-muscle-two-days */).clone(), rt::k(K + 279).clone(), rt::k(K + 280).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__an_ask_about_training_every_day), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i74.push(crate::knowledge::lookup::entry(&[rt::k(K + 281 /* stamina */).clone(), rt::k(K + 282).clone(), rt::k(K + 283).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i74.push(crate::knowledge::lookup::entry(&[rt::k(K + 284 /* squat-form */).clone(), rt::k(K + 285).clone(), rt::k(K + 286).clone(), rt::k(K + 287).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i74.push(crate::knowledge::lookup::entry(&[rt::k(K + 288 /* exercise-timeline */).clone(), rt::k(K + 289).clone(), rt::k(K + 290).clone(), rt::k(K + 291).clone(), V::Int(0), rt::k(K + 292).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?); i74 }));
    Ok(())
}

fn init_2() -> R<()> {
    rt::gset(n::G__WALK_PACE, rt::k(K + 293).clone());
    rt::gset(n::G__WALK_PACE_ASK, rt::k(K + 294).clone());
    rt::gset(n::G__PACE_WORD, rt::pattern(rt::k(K + 295), &V::Int(0))?);
    rt::gset(n::G__NOT_A_WALK, rt::pattern(rt::k(K + 296), &V::Int(0))?);
    rt::gset(n::G__a_question_about_pace, rt::def(&SIG__a_question_about_pace, vec![], self::_a_question_about_pace));
    rt::gset(n::G_activity, crate::knowledge::lookup::entry(&[rt::k(K + 297 /* walking-pace */).clone(), V::tuple(vec![rt::g_checked(n::G__WALK_PACE, "_WALK_PACE")?, rt::g_checked(n::G__WALK_PACE_ASK, "_WALK_PACE_ASK")?]), rt::k(K + 298).clone(), rt::k(K + 299).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_question_about_pace), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
    let w76 = V::Bool(true);
    rt::setattr(&rt::g_checked(n::G_activity, "activity")?, "explain", w76)?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[rt::g_checked(n::G_activity, "activity")?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 300 /* a-workout-routine */).clone(), rt::k(K + 301).clone(), rt::k(K + 302).clone(), rt::k(K + 303).clone(), V::Int(3), rt::k(K + 304).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 305 /* a-short-walk-limit */).clone(), rt::k(K + 306).clone(), rt::k(K + 307).clone(), rt::k(K + 308).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 309 /* out-of-the-house */).clone(), rt::k(K + 310).clone(), rt::k(K + 311).clone(), rt::k(K + 312).clone(), V::Int(4), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 313 /* negative-split */).clone(), rt::k(K + 314).clone(), rt::k(K + 315).clone(), rt::k(K + 316).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 317 /* tempo-run */).clone(), rt::k(K + 318).clone(), rt::k(K + 319).clone(), rt::k(K + 320).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 321 /* sports-bra */).clone(), rt::k(K + 322).clone(), rt::k(K + 323).clone(), rt::k(K + 324).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    init_1()?;
    init_2()?;
    Ok(())
}
