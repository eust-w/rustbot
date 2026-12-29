//! Generated from `bot/knowledge/family_more.py` by tools/py2rs.py.
//!
//! The family rows from "the questions a parent asks in the first years" to the end.
//!
//! `family.py` went over the publisher's 1 MiB file limit (1,051,549 bytes) and the world then
//! refused every PR whose clone carried it, with `{"error": "file too large: bot/knowledge/family.py
//! is over 1048576 bytes"}`, so no lane could change the family cards at all. The rows are data
//! rather than code and they are the end of the list, so they move as one block, the way
//! `home_craft.py`, `cooking_more.py` and `cooking_entries.py` hold the rows for their own files.
//!
//! Nothing about the rows changed. `family.py` imports this file at the end, where these rows used
//! to stand, and extends its own list with this one, so `family.ENTRIES` holds the same entries in
//! the same order as before. The helpers this block defines (`_school_date`, `_half_term`,
//! `_said_date`, ...) travel with it; the three names it borrows from `family.py` are imported by
//! name, which works because `family.py` only imports this module after every helper it needs is
//! already defined, and this module has no ENTRIES of its own for the registry to read as a domain.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 177;
const K: u32 = 25342;

/// Where this module keeps its names.
pub mod n {
    pub const G_datetime: u32 = 15467;
    pub const G_re: u32 = 15468;
    pub const G_entry: u32 = 15469;
    pub const G__ADULT_RELATION: u32 = 15470;
    pub const G__a_phone_rule_and_an_age: u32 = 15471;
    pub const G__a_teenager_is_named: u32 = 15472;
    pub const G__the_child_pronouns: u32 = 15473;
    pub const G_ENTRIES: u32 = 15474;
    pub const G__LEFT_THE_COUNTRY: u32 = 15475;
    pub const G__another_country_is_in_the_line: u32 = 15476;
    pub const G__GROWN_UP_SAID: u32 = 15477;
    pub const G__AGE_FIGURE: u32 = 15478;
    pub const G__AGE_SPELLED: u32 = 15479;
    pub const G__NOT_A_UNIT: u32 = 15480;
    pub const G__ADULT_AGE: u32 = 15481;
    pub const G__the_child_is_not_grown: u32 = 15482;
    pub const G__NAPPY_AGES: u32 = 15483;
    pub const G__nappies_a_day: u32 = 15484;
    pub const G__A_NAPPY_BAG: u32 = 15485;
    pub const G__BREAST_PAIN: u32 = 15486;
    pub const G__BREAST_LENGTH: u32 = 15487;
    pub const G__BREAST_ILL: u32 = 15488;
    pub const G__BREAST_COULD_NOT: u32 = 15489;
    pub const G__A_NURSING_CAREER: u32 = 15490;
    pub const G__not_a_nursing_career: u32 = 15491;
    pub const G__BREAST_PUBLIC: u32 = 15492;
    pub const G__breastfeeding_basics: u32 = 15493;
    pub const G__SCHOOL_WORDS: u32 = 15494;
    pub const G__TRAVEL_HOLIDAY: u32 = 15495;
    pub const G__SCHOOL_TIME_ASK: u32 = 15496;
    pub const G__said_date: u32 = 15497;
    pub const G__school_date: u32 = 15498;
    pub const G__this_or_next: u32 = 15499;
    pub const G__about_days: u32 = 15500;
    pub const G__asks_the_length: u32 = 15501;
    pub const G__counts_the_wait: u32 = 15502;
    pub const G__NATION_WORDS: u32 = 15503;
    pub const G__SCHOOL_YEAR: u32 = 15504;
    pub const G__THE_DATES_ARE_LOCAL: u32 = 15505;
    pub const G__the_nation_said: u32 = 15506;
    pub const G__the_nations_year: u32 = 15507;
    pub const G_SUMMER_BREAK: u32 = 15508;
    pub const G_WINTER_BREAK: u32 = 15509;
    pub const G_EASTER_BREAK: u32 = 15510;
    pub const G__summer_break: u32 = 15511;
    pub const G__winter_break: u32 = 15512;
    pub const G__easter_break: u32 = 15513;
    pub const G__half_term: u32 = 15514;
    pub const G__TERM_STARTS: u32 = 15515;
    pub const G__back_to_school: u32 = 15516;
    pub const G__school_holidays_general: u32 = 15517;
    pub const G_THE_FIRST_HOUR: u32 = 15518;
    pub const G_THE_STOPPED: u32 = 15519;
    pub const G_THE_QUESTIONED: u32 = 15520;
    pub const G__police_matter: u32 = 15521;
    pub const G__the_age_in_the_line: u32 = 15522;
    pub const G__a_teenagers_tattoo: u32 = 15523;
    pub const G__a_teenagers_piercing: u32 = 15524;
}


/// True when the line says the person is going to some other country, not just away.
///
/// A country's name is the plainest way to say it, so the names the knowledge base already
/// holds are the test rather than a second list to keep. "moving to" with a town in it is a
/// move down the road: the line has to name somewhere in another country, or say `abroad`,
/// `overseas` or `emigrating`.
pub fn _another_country_is_in_the_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_low = V::Undef;
    v_low = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&rt::join(rt::k(K + 0 /*   */), { let mut l1: Vec<V> = Vec::new();
    for x2 in rt::iter(&V::tuple(vec![rt::get(&v_understood, rt::k(K + 1 /* text */))?, rt::get(&v_understood, rt::k(K + 2 /* clean */))?]))? {
    let v_part = x2;
    l1.push(rt::str(&{ let o3 = v_part.clone(); if rt::truthy(&o3) { o3 } else { rt::k(K + 3 /*  */).clone() } }));
    }
l1 })?)?)?, rt::k(K + 0 /*   */))?;
    if rt::truthy(&rt::method(&rt::g(n::G__LEFT_THE_COUNTRY), "search", &[v_low.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    let _ = rt::import_from(crate::knowledge::ID, "geography")?;
    return Ok(V::Bool({ let mut r4 = false;
    'g4: for x5 in rt::iter(&rt::g(crate::knowledge::geography::n::G_COUNTRIES))? {
    let v_name = x5;
    if rt::contains(&v_low, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_name)?, rt::k(K + 0 /*   */))?)? { r4 = true; break 'g4; }
    }
r4 }));
}
static SIG__another_country_is_in_the_line: rt::Sig = rt::Sig { name: "_another_country_is_in_the_line", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the child the line is about has a grown-up's age or life on them.
pub fn _the_child_is_not_grown(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_text = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(true));
    }
    v_words = V::list({ let mut l6: Vec<V> = Vec::new();
    for x7 in rt::iter(&{ let o8 = rt::get(&v_understood, rt::k(K + 5 /* words */))?; if rt::truthy(&o8) { o8 } else { rt::k(K + 4).clone() } })? {
    let v_word = x7;
    l6.push(rt::lower(&rt::str(&v_word))?);
    }
l6 });
    v_text = rt::method(rt::k(K + 0 /*   */), "join", &[v_words.clone()], &[])?;
    if { let mut r9 = false;
    'g9: for x10 in rt::iter(&rt::g(n::G__GROWN_UP_SAID))? {
    let v_said = x10;
    if rt::contains(&v_text, &v_said)? { r9 = true; break 'g9; }
    }
r9 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__ADULT_AGE), "search", &[v_text.clone()], &[])?)));
}
static SIG__the_child_is_not_grown: rt::Sig = rt::Sig { name: "_the_child_is_not_grown", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// How many nappies a day, at the age the line names.
pub fn _nappies_a_day(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_ages = V::Undef;
    let mut v_answer = V::Undef;
    let mut v_age = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&{ let o11 = rt::get(&v_understood, rt::k(K + 2 /* clean */))?; if rt::truthy(&o11) { o11 } else { rt::k(K + 3 /*  */).clone() } })?)?, rt::k(K + 0 /*   */))?;
    'l13: for x12 in rt::iter(&rt::g(n::G__NAPPY_AGES))? {
        let w14 = x12;
        let u14 = rt::unpack(&w14, 2)?;
        v_ages = u14[0].clone();
        v_answer = u14[1].clone();
        'l16: for x15 in rt::iter(&v_ages)? {
            v_age = x15;
            if rt::contains(&v_said, &rt::rem(rt::k(K + 6 /*  %s  */), &v_age)?)? {
                return Ok(v_answer.clone());
            }
        }
    }
    return Ok(rt::k(K + 7).clone());
}
static SIG__nappies_a_day: rt::Sig = rt::Sig { name: "_nappies_a_day", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// False when the line is about the job rather than about feeding a baby.
pub fn _not_a_nursing_career(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_text = V::Undef;
    v_said = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_text = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&rt::str(&{ let o19 = rt::get(&v_said, rt::k(K + 2 /* clean */))?; if rt::truthy(&o19) { o19 } else { { let o18 = rt::get(&v_said, rt::k(K + 1 /* text */))?; if rt::truthy(&o18) { o18 } else { rt::k(K + 3 /*  */).clone() } } } }))?)?, rt::k(K + 0 /*   */))?;
    return Ok(V::Bool(!{ let mut r20 = false;
    'g20: for x21 in rt::iter(&rt::g(n::G__A_NURSING_CAREER))? {
    let v_word = x21;
    if (rt::contains(&v_text, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_word)?, rt::k(K + 0 /*   */))?)? || rt::truthy(&rt::method(&rt::strip(&v_text)?, "endswith", &[v_word.clone()], &[])?)) { r20 = true; break 'g20; }
    }
r20 }));
}
static SIG__not_a_nursing_career: rt::Sig = rt::Sig { name: "_not_a_nursing_career", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _breastfeeding_basics(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    v_clean = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&rt::str(&{ let o22 = rt::get(&{ let o24 = v_understood.clone(); if rt::truthy(&o24) { o24 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o22) { o22 } else { rt::k(K + 3 /*  */).clone() } }))?)?, rt::k(K + 0 /*   */))?;
    if { let mut r25 = false;
    'g25: for x26 in rt::iter(&rt::g(n::G__BREAST_COULD_NOT))? {
    let v_word = x26;
    if rt::contains(&v_clean, &v_word)? { r25 = true; break 'g25; }
    }
r25 } {
        return Ok(rt::k(K + 8).clone());
    }
    if { let mut r27 = false;
    'g27: for x28 in rt::iter(&rt::g(n::G__BREAST_PUBLIC))? {
    let v_word = x28;
    if rt::contains(&v_clean, &v_word)? { r27 = true; break 'g27; }
    }
r27 } {
        return Ok(rt::k(K + 9).clone());
    }
    if { let mut r29 = false;
    'g29: for x30 in rt::iter(&rt::g(n::G__BREAST_PAIN))? {
    let v_word = x30;
    if rt::contains(&v_clean, &v_word)? { r29 = true; break 'g29; }
    }
r29 } {
        return Ok(rt::k(K + 10).clone());
    }
    if { let mut r31 = false;
    'g31: for x32 in rt::iter(&rt::g(n::G__BREAST_ILL))? {
    let v_word = x32;
    if rt::contains(&v_clean, &v_word)? { r31 = true; break 'g31; }
    }
r31 } {
        return Ok(rt::k(K + 11).clone());
    }
    if { let mut r33 = false;
    'g33: for x34 in rt::iter(&rt::g(n::G__BREAST_LENGTH))? {
    let v_word = x34;
    if rt::contains(&v_clean, &v_word)? { r33 = true; break 'g33; }
    }
r33 } {
        return Ok(rt::k(K + 12).clone());
    }
    if (rt::contains(&v_clean, rt::k(K + 13 /*  formula */))? || rt::contains(&v_clean, rt::k(K + 14 /*  bottle  */))? || rt::contains(&v_clean, rt::k(K + 15 /*  bottles  */))?) {
        return Ok(rt::k(K + 16).clone());
    }
    return Ok(rt::k(K + 17).clone());
}
static SIG__breastfeeding_basics: rt::Sig = rt::Sig { name: "_breastfeeding_basics", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A date said the way a person says it: "Tuesday 21 July", with the year when it is not the
/// one we are in, because a break-up date said in November is next year's.
pub fn _said_date(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_found = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::rem(rt::k(K + 18 /* %s %d %s */), &V::tuple(vec![rt::method(&v_found, "strftime", &[rt::k(K + 19 /* %A */).clone()], &[])?, rt::getattr(&v_found, "day")?, rt::method(&v_found, "strftime", &[rt::k(K + 20 /* %B */).clone()], &[])?]))?;
    if !rt::eq(&rt::getattr(&v_found, "year")?, &rt::getattr(&rt::b(B::datetime_today, &[], &[])?, "year")?) {
        let z35 = rt::rem(rt::k(K + 21 /*  %d */), &rt::getattr(&v_found, "year")?)?;
        rt::iadd(&mut v_said, &z35)?;
    }
    return Ok(v_said.clone());
}
static SIG__said_date: rt::Sig = rt::Sig { name: "_said_date", params: &["found"], positional: 1, vararg: false, kwarg: false };

/// The usual date of a school break, this year if it has not been and gone, else next year.
pub fn _school_date(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_month = a[0].clone();
    let mut v_day = a[1].clone();
    let mut v_today = V::Undef;
    let mut v_year = V::Undef;
    let mut v_found = V::Undef;
    v_today = rt::b(B::datetime_today, &[], &[])?;
    'l37: for x36 in rt::iter(&V::tuple(vec![rt::getattr(&v_today, "year")?, rt::add(&rt::getattr(&v_today, "year")?, &V::Int(1))?]))? {
        v_year = x36;
        v_found = rt::b(B::datetime_date, &[v_year.clone(), v_month.clone(), v_day.clone()], &[])?;
        if rt::ge(&v_found, &v_today)? {
            return Ok(v_found.clone());
        }
    }
    return Ok(rt::b(B::datetime_date, &[rt::add(&rt::getattr(&v_today, "year")?, &V::Int(1))?, v_month.clone(), v_day.clone()], &[])?);
}
static SIG__school_date: rt::Sig = rt::Sig { name: "_school_date", params: &["month", "day"], positional: 2, vararg: false, kwarg: false };

/// How the date is introduced: "this year that is Wednesday 21 July", or "the next one is".
pub fn _this_or_next(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_found = a[0].clone();
    if rt::eq(&rt::getattr(&v_found, "year")?, &rt::getattr(&rt::b(B::datetime_today, &[], &[])?, "year")?) {
        return Ok(rt::rem(rt::k(K + 22 /* this year that is %s */), &self::_said_date(&[v_found.clone()])?)?);
    }
    return Ok(rt::rem(rt::k(K + 23 /* the next one is %s */), &self::_said_date(&[v_found.clone()])?)?);
}
static SIG__this_or_next: rt::Sig = rt::Sig { name: "_this_or_next", params: &["found"], positional: 1, vararg: false, kwarg: false };

/// "36 days (five weeks)" - the count in days, and in weeks when it is worth saying.
pub fn _about_days(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_days = a[0].clone();
    let mut v_weeks = V::Undef;
    if rt::le(&v_days, &V::Int(10))? {
        return Ok(rt::rem(rt::k(K + 24 /* %d days */), &v_days)?);
    }
    v_weeks = rt::b(B::int, &[rt::b(B::round, &[rt::div(&v_days, &V::Float(7.0))?], &[])?], &[])?;
    return Ok(rt::rem(rt::k(K + 25 /* %d days (about %d weeks) */), &V::tuple(vec![v_days.clone(), v_weeks.clone()]))?);
}
static SIG__about_days: rt::Sig = rt::Sig { name: "_about_days", params: &["days"], positional: 1, vararg: false, kwarg: false };

/// "How long are the summer holidays" wants six weeks, not the days until they start.
pub fn _asks_the_length(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 26).clone(), v_clean.clone(), V::Int(2)], &[])?)));
}
static SIG__asks_the_length: rt::Sig = rt::Sig { name: "_asks_the_length", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the line wants the days until a break rather than when it is or how long.
pub fn _counts_the_wait(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    if rt::truthy(&self::_asks_the_length(&[v_clean.clone()])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 27).clone(), v_clean.clone(), V::Int(2)], &[])?)));
}
static SIG__counts_the_wait: rt::Sig = rt::Sig { name: "_counts_the_wait", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The nation whose school year the line is asking about, or "" when it names none.
pub fn _the_nation_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_nation = V::Undef;
    let mut v_words = V::Undef;
    'l39: for x38 in rt::iter(&rt::g(n::G__NATION_WORDS))? {
        let w40 = x38;
        let u40 = rt::unpack(&w40, 2)?;
        v_nation = u40[0].clone();
        v_words = u40[1].clone();
        if { let mut r41 = false;
        'g41: for x42 in rt::iter(&v_words)? {
        let v_word = x42;
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 28 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 28 /* \\b */))?, v_text.clone()], &[])?) { r41 = true; break 'g41; }
        }
r41 } {
            return Ok(v_nation.clone());
        }
    }
    return Ok(rt::k(K + 3 /*  */).clone());
}
static SIG__the_nation_said: rt::Sig = rt::Sig { name: "_the_nation_said", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The school year of the nation the chat is in, or None for a chat that names none.
///
/// A line that names no nation is still in one if an earlier line did: a chat that said Glasgow
/// two turns ago is a Glasgow chat, and its next question about term dates is about Scotland.
pub fn _the_nations_year(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_nation = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    v_text = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&rt::str(&{ let o43 = rt::get(&{ let o45 = v_understood.clone(); if rt::truthy(&o45) { o45 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o43) { o43 } else { rt::k(K + 3 /*  */).clone() } }))?)?, rt::k(K + 0 /*   */))?;
    v_nation = self::_the_nation_said(&[v_text.clone()])?;
    if (!rt::truthy(&v_nation) && rt::truthy(&v_memory)) {
        let _ = rt::import_from(crate::memory::ID, "recent")?;
        'l47: for x46 in rt::iter(&rt::b(B::reversed, &[crate::memory::recent(&[v_memory.clone(), V::Int(6)])?], &[])?)? {
            v_turn = x46;
            v_nation = self::_the_nation_said(&[rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&rt::str(&{ let o48 = rt::get(&v_turn, rt::k(K + 29 /* user */))?; if rt::truthy(&o48) { o48 } else { rt::k(K + 3 /*  */).clone() } }))?)?, rt::k(K + 0 /*   */))?])?;
            if rt::truthy(&v_nation) {
                break 'l47;
            }
        }
    }
    if !rt::truthy(&v_nation) {
        return Ok(V::None);
    }
    v_said = rt::get(&rt::g(n::G__SCHOOL_YEAR), &v_nation)?;
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    return Ok(rt::add(&v_said, &rt::g(n::G__THE_DATES_ARE_LOCAL))?);
}
static SIG__the_nations_year: rt::Sig = rt::Sig { name: "_the_nations_year", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// When the summer holidays start, or how long it is until they do.
pub fn _summer_break(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_there = V::Undef;
    let mut v_clean = V::Undef;
    let mut v_usual = V::Undef;
    let mut v_days = V::Undef;
    v_there = self::_the_nations_year(&[v_memory.clone(), v_understood.clone()])?;
    if rt::truthy(&v_there) {
        return Ok(v_there.clone());
    }
    v_clean = { let o49 = rt::get(&v_understood, rt::k(K + 2 /* clean */))?; if rt::truthy(&o49) { o49 } else { rt::k(K + 3 /*  */).clone() } };
    v_usual = self::_school_date(&[V::Int(7), V::Int(21)])?;
    if rt::truthy(&self::_asks_the_length(&[v_clean.clone()])?) {
        return Ok(rt::rem(rt::k(K + 30), &rt::g(n::G_SUMMER_BREAK))?);
    }
    if rt::truthy(&self::_counts_the_wait(&[v_clean.clone()])?) {
        v_days = rt::getattr(&rt::sub(&v_usual, &rt::b(B::datetime_today, &[], &[])?)?, "days")?;
        return Ok(rt::rem(rt::k(K + 31), &V::tuple(vec![self::_about_days(&[v_days.clone()])?, rt::g(n::G_SUMMER_BREAK), self::_said_date(&[v_usual.clone()])?]))?);
    }
    return Ok(rt::rem(rt::k(K + 32), &V::tuple(vec![rt::g(n::G_SUMMER_BREAK), self::_this_or_next(&[v_usual.clone()])?]))?);
}
static SIG__summer_break: rt::Sig = rt::Sig { name: "_summer_break", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The Christmas holidays, and the count to them when the line asks how long.
pub fn _winter_break(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_there = V::Undef;
    let mut v_clean = V::Undef;
    let mut v_usual = V::Undef;
    let mut v_days = V::Undef;
    v_there = self::_the_nations_year(&[v_memory.clone(), v_understood.clone()])?;
    if rt::truthy(&v_there) {
        return Ok(v_there.clone());
    }
    v_clean = { let o50 = rt::get(&v_understood, rt::k(K + 2 /* clean */))?; if rt::truthy(&o50) { o50 } else { rt::k(K + 3 /*  */).clone() } };
    v_usual = self::_school_date(&[V::Int(12), V::Int(19)])?;
    if rt::truthy(&self::_counts_the_wait(&[v_clean.clone()])?) {
        v_days = rt::getattr(&rt::sub(&v_usual, &rt::b(B::datetime_today, &[], &[])?)?, "days")?;
        return Ok(rt::rem(rt::k(K + 33), &V::tuple(vec![self::_about_days(&[v_days.clone()])?, self::_this_or_next(&[v_usual.clone()])?]))?);
    }
    return Ok(rt::rem(rt::k(K + 34), &V::tuple(vec![rt::g(n::G_WINTER_BREAK), self::_this_or_next(&[v_usual.clone()])?]))?);
}
static SIG__winter_break: rt::Sig = rt::Sig { name: "_winter_break", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The Easter holidays, which follow Easter weekend rather than a fixed date.
pub fn _easter_break(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_there = V::Undef;
    v_there = self::_the_nations_year(&[v_memory.clone(), v_understood.clone()])?;
    if rt::truthy(&v_there) {
        return Ok(v_there.clone());
    }
    return Ok(rt::rem(rt::k(K + 35), &rt::g(n::G_EASTER_BREAK))?);
}
static SIG__easter_break: rt::Sig = rt::Sig { name: "_easter_break", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Half term: a week in October, February and May, on the school's own dates.
pub fn _half_term(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_there = V::Undef;
    v_there = self::_the_nations_year(&[v_memory.clone(), v_understood.clone()])?;
    if rt::truthy(&v_there) {
        return Ok(v_there.clone());
    }
    return Ok(rt::k(K + 36).clone());
}
static SIG__half_term: rt::Sig = rt::Sig { name: "_half_term", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The day term starts: the term the line named, or all three returns when it names none.
pub fn _back_to_school(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_there = V::Undef;
    let mut v_clean = V::Undef;
    let mut v_words = V::Undef;
    let mut v_said = V::Undef;
    v_there = self::_the_nations_year(&[v_memory.clone(), v_understood.clone()])?;
    if rt::truthy(&v_there) {
        return Ok(v_there.clone());
    }
    v_clean = { let o51 = rt::get(&{ let o53 = v_understood.clone(); if rt::truthy(&o53) { o53 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o51) { o51 } else { rt::k(K + 3 /*  */).clone() } };
    'l55: for x54 in rt::iter(&rt::g(n::G__TERM_STARTS))? {
        let w56 = x54;
        let u56 = rt::unpack(&w56, 2)?;
        v_words = u56[0].clone();
        v_said = u56[1].clone();
        if { let mut r57 = false;
        'g57: for x58 in rt::iter(&v_words)? {
        let v_word = x58;
        if rt::contains(&v_clean, &v_word)? { r57 = true; break 'g57; }
        }
r57 } {
            return Ok(rt::rem(rt::k(K + 37), &v_said)?);
        }
    }
    return Ok(rt::k(K + 38).clone());
}
static SIG__back_to_school: rt::Sig = rt::Sig { name: "_back_to_school", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The shape of the school year, for a line that names no particular break.
///
/// A line like "when do the kids break up" names no break at all, so the useful half of the
/// answer is the next one on the calendar, and the dates of the two that have a usual date.
pub fn _school_holidays_general(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_there = V::Undef;
    let mut v_today = V::Undef;
    let mut v_summer = V::Undef;
    let mut v_winter = V::Undef;
    let mut v_soon = V::Undef;
    let mut v_days = V::Undef;
    v_there = self::_the_nations_year(&[v_memory.clone(), v_understood.clone()])?;
    if rt::truthy(&v_there) {
        return Ok(v_there.clone());
    }
    v_today = rt::b(B::datetime_today, &[], &[])?;
    v_summer = self::_school_date(&[V::Int(7), V::Int(21)])?;
    v_winter = self::_school_date(&[V::Int(12), V::Int(19)])?;
    if rt::lt(&v_winter, &v_summer)? {
        v_soon = rt::rem(rt::k(K + 39), &V::tuple(vec![self::_said_date(&[v_winter.clone()])?]))?;
    } else {
        v_soon = rt::rem(rt::k(K + 40), &V::tuple(vec![self::_said_date(&[v_summer.clone()])?]))?;
    }
    if rt::truthy(&self::_counts_the_wait(&[{ let o59 = rt::get(&v_understood, rt::k(K + 2 /* clean */))?; if rt::truthy(&o59) { o59 } else { rt::k(K + 3 /*  */).clone() } }])?) {
        v_days = rt::getattr(&rt::sub(&if rt::lt(&v_winter, &v_summer)? { v_winter.clone() } else { v_summer.clone() }, &v_today)?, "days")?;
        return Ok(rt::rem(rt::k(K + 41), &V::tuple(vec![self::_about_days(&[v_days.clone()])?, v_soon.clone()]))?);
    }
    return Ok(rt::rem(rt::k(K + 42), &v_soon)?);
}
static SIG__school_holidays_general: rt::Sig = rt::Sig { name: "_school_holidays_general", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The first hour of an arrest, or what a stop, a search or a questioning allows.
pub fn _police_matter(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&{ let o63 = rt::get(&{ let o65 = v_reading.clone(); if rt::truthy(&o65) { o65 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 43 /* norm_text */))?; if rt::truthy(&o63) { o63 } else { { let o60 = rt::get(&{ let o62 = v_reading.clone(); if rt::truthy(&o62) { o62 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o60) { o60 } else { rt::k(K + 3 /*  */).clone() } } } })?;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 44).clone(), v_said.clone()], &[])?) {
        return Ok(rt::g(n::G_THE_QUESTIONED));
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 45).clone(), v_said.clone()], &[])?) {
        return Ok(rt::g(n::G_THE_STOPPED));
    }
    return Ok(rt::g(n::G_THE_FIRST_HOUR));
}
static SIG__police_matter: rt::Sig = rt::Sig { name: "_police_matter", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// "a 15 year old" in the line, or None.
///
/// The two cards below are about a rule with an age in it, and a card that says "14" to a line
/// about a 16 year old is a different child and a different rule. So the age the parent gave is
/// the one the answer names, and the fallback is the rule's own wording ("under 18") rather than
/// a guess at the child.
pub fn _the_age_in_the_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_reading = V::Undef;
    let mut v_text = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_pair = V::Undef;
    let mut v_one = V::Undef;
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_text = rt::lower(&rt::str(&{ let o68 = rt::get(&v_reading, rt::k(K + 2 /* clean */))?; if rt::truthy(&o68) { o68 } else { { let o67 = rt::get(&v_reading, rt::k(K + 1 /* text */))?; if rt::truthy(&o67) { o67 } else { rt::k(K + 0 /*   */).clone() } } } }))?;
    v_pattern = rt::k(K + 46).clone();
    'l70: for x69 in rt::iter(&rt::b(B::re_findall, &[v_pattern.clone(), v_text.clone()], &[])?)? {
        v_pair = x69;
        'l72: for x71 in rt::iter(&v_pair)? {
            v_one = x71;
            if rt::truthy(&v_one) {
                return Ok(v_one.clone());
            }
        }
    }
    return Ok(V::None);
}
static SIG__the_age_in_the_line: rt::Sig = rt::Sig { name: "_the_age_in_the_line", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The tattoo rule first, because a tattoo is what the line asked about.
pub fn _a_teenagers_tattoo(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_reading = V::Undef;
    let mut v_text = V::Undef;
    let mut v_age = V::Undef;
    let mut v_who = V::Undef;
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_text = rt::lower(&rt::str(&{ let o75 = rt::get(&v_reading, rt::k(K + 2 /* clean */))?; if rt::truthy(&o75) { o75 } else { { let o74 = rt::get(&v_reading, rt::k(K + 1 /* text */))?; if rt::truthy(&o74) { o74 } else { rt::k(K + 0 /*   */).clone() } } } }))?;
    v_age = self::_the_age_in_the_line(&[v_understood.clone()])?;
    if (rt::truthy(&rt::b(B::re_search, &[rt::k(K + 47 /* \\b18th\\b|\\b(?:is|turns|turning|she is|he is)\\s+18\\b|\\b18\\b */).clone(), v_text.clone()], &[])?) && !rt::truthy(&v_age)) {
        return Ok(rt::k(K + 48).clone());
    }
    if rt::truthy(&v_age) {
        v_who = rt::rem(rt::k(K + 49), &v_age)?;
    } else {
        v_who = rt::k(K + 50).clone();
    }
    return Ok(rt::add(&v_who, rt::k(K + 51))?);
}
static SIG__a_teenagers_tattoo: rt::Sig = rt::Sig { name: "_a_teenagers_tattoo", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The piercing rule first: the person asked about an ear, not about a tattoo.
pub fn _a_teenagers_piercing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_age = V::Undef;
    let mut v_he = V::Undef;
    let mut v_him = V::Undef;
    let mut v_his = V::Undef;
    let mut v_does = V::Undef;
    let mut v_lead = V::Undef;
    v_age = self::_the_age_in_the_line(&[v_understood.clone()])?;
    let w76 = crate::knowledge::family::_the_child_pronouns(&[v_memory.clone(), v_understood.clone()])?;
    let u76 = rt::unpack(&w76, 4)?;
    v_he = u76[0].clone();
    v_him = u76[1].clone();
    v_his = u76[2].clone();
    v_does = u76[3].clone();
    if (rt::truthy(&v_age) && rt::truthy(&rt::method(&v_age, "isdigit", &[], &[])?) && rt::ge(&rt::b(B::int, &[v_age.clone()], &[])?, &V::Int(16))?) {
        v_lead = rt::rem(rt::k(K + 52), &V::tuple(vec![v_age.clone(), v_he.clone(), v_him.clone()]))?;
    } else {
        if rt::truthy(&v_age) {
            v_lead = rt::rem(rt::k(K + 53), &v_age)?;
        } else {
            v_lead = rt::k(K + 54).clone();
        }
    }
    return Ok(rt::add(&v_lead, rt::k(K + 55))?);
}
static SIG__a_teenagers_piercing: rt::Sig = rt::Sig { name: "_a_teenagers_piercing", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G__ADULT_RELATION, rt::import_from(crate::knowledge::family::ID, "_ADULT_RELATION")?);
    rt::gset(n::G__a_phone_rule_and_an_age, rt::import_from(crate::knowledge::family::ID, "_a_phone_rule_and_an_age")?);
    rt::gset(n::G__a_teenager_is_named, rt::import_from(crate::knowledge::family::ID, "_a_teenager_is_named")?);
    rt::gset(n::G__the_child_pronouns, rt::import_from(crate::knowledge::family::ID, "_the_child_pronouns")?);
    rt::gset(n::G_ENTRIES, V::list(vec![]));
    rt::gset(n::G__LEFT_THE_COUNTRY, rt::pattern(rt::k(K + 56), &V::Int(0))?);
    rt::gset(n::G__another_country_is_in_the_line, rt::def(&SIG__another_country_is_in_the_line, vec![], self::_another_country_is_in_the_line));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 57 /* a-person-going-to-live-abroad */).clone(), rt::k(K + 58).clone(), rt::k(K + 59).clone(), rt::k(K + 60).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__another_country_is_in_the_line), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 61 /* baby-refuses-the-bottle */).clone(), rt::k(K + 62).clone(), rt::k(K + 63).clone(), rt::add(rt::k(K + 64), &rt::g_checked(n::G__ADULT_RELATION, "_ADULT_RELATION")?)?, V::Int(1), rt::k(K + 65).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__GROWN_UP_SAID, rt::k(K + 66).clone());
    rt::gset(n::G__AGE_FIGURE, rt::k(K + 67 /* (?:1[89]|[2-9][0-9]) */).clone());
    rt::gset(n::G__AGE_SPELLED, rt::k(K + 68).clone());
    rt::gset(n::G__NOT_A_UNIT, rt::k(K + 69).clone());
    rt::gset(n::G__ADULT_AGE, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 70 /* \\b(?:is|are|was|were|turns?|turned|now)\\s+(?: */), &rt::g_checked(n::G__AGE_FIGURE, "_AGE_FIGURE")?)?, rt::k(K + 71 /* | */))?, &rt::g_checked(n::G__AGE_SPELLED, "_AGE_SPELLED")?)?, rt::k(K + 72 /* )\\b */))?, &rt::g_checked(n::G__NOT_A_UNIT, "_NOT_A_UNIT")?)?, rt::k(K + 73 /* |\\b(?: */))?, &rt::g_checked(n::G__AGE_FIGURE, "_AGE_FIGURE")?)?, rt::k(K + 71 /* | */))?, &rt::g_checked(n::G__AGE_SPELLED, "_AGE_SPELLED")?)?, rt::k(K + 74 /* )\\s*(?:years?|yrs?)(?:\\s*old)?\\b */))?, &V::Int(0))?);
    rt::gset(n::G__the_child_is_not_grown, rt::def(&SIG__the_child_is_not_grown, vec![], self::_the_child_is_not_grown));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 75 /* child-worry */).clone(), rt::k(K + 76).clone(), rt::k(K + 77).clone(), rt::add(rt::k(K + 78), &rt::g_checked(n::G__ADULT_RELATION, "_ADULT_RELATION")?)?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_child_is_not_grown), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 79 /* talk-about-puberty */).clone(), rt::k(K + 80).clone(), rt::k(K + 81).clone(), rt::k(K + 82).clone(), V::Int(1), rt::k(K + 83).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 84 /* flatmate-food */).clone(), rt::k(K + 85).clone(), rt::k(K + 86).clone(), rt::k(K + 87).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 88 /* teen-wont-get-up */).clone(), rt::k(K + 89).clone(), rt::k(K + 90).clone(), rt::k(K + 91).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(crate::knowledge::family::n::G__a_teenager_is_named), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 92 /* a-child-and-a-phone */).clone(), rt::k(K + 93).clone(), rt::g(crate::knowledge::family::n::G__a_phone_rule_and_an_age), rt::k(K + 94).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__NAPPY_AGES, rt::k(K + 95).clone());
    rt::gset(n::G__nappies_a_day, rt::def(&SIG__nappies_a_day, vec![], self::_nappies_a_day));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 96 /* nappies-how-many */).clone(), rt::k(K + 97).clone(), rt::g(n::G__nappies_a_day), rt::k(K + 98).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__A_NAPPY_BAG, rt::k(K + 99).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 100 /* nappy-bag */).clone(), rt::k(K + 101).clone(), rt::g_checked(n::G__A_NAPPY_BAG, "_A_NAPPY_BAG")?, rt::k(K + 102).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 103 /* nappy-bag-packing */).clone(), rt::k(K + 104).clone(), rt::g_checked(n::G__A_NAPPY_BAG, "_A_NAPPY_BAG")?, rt::k(K + 105).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 106 /* nappy-cream */).clone(), rt::k(K + 107).clone(), rt::k(K + 108).clone(), rt::k(K + 109).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__BREAST_PAIN, rt::k(K + 110).clone());
    rt::gset(n::G__BREAST_LENGTH, rt::k(K + 111).clone());
    rt::gset(n::G__BREAST_ILL, rt::k(K + 112).clone());
    rt::gset(n::G__BREAST_COULD_NOT, rt::k(K + 113).clone());
    rt::gset(n::G__A_NURSING_CAREER, rt::k(K + 114).clone());
    rt::gset(n::G__not_a_nursing_career, rt::def(&SIG__not_a_nursing_career, vec![], self::_not_a_nursing_career));
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G__BREAST_PUBLIC, rt::k(K + 115).clone());
    rt::gset(n::G__breastfeeding_basics, rt::def(&SIG__breastfeeding_basics, vec![], self::_breastfeeding_basics));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 116 /* breastfeeding-basics */).clone(), rt::k(K + 117).clone(), rt::g(n::G__breastfeeding_basics), rt::k(K + 118).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_a_nursing_career), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__SCHOOL_WORDS, rt::k(K + 119).clone());
    rt::gset(n::G__TRAVEL_HOLIDAY, rt::k(K + 120).clone());
    rt::gset(n::G__SCHOOL_TIME_ASK, rt::k(K + 121).clone());
    rt::gset(n::G__said_date, rt::def(&SIG__said_date, vec![], self::_said_date));
    rt::gset(n::G__school_date, rt::def(&SIG__school_date, vec![], self::_school_date));
    rt::gset(n::G__this_or_next, rt::def(&SIG__this_or_next, vec![], self::_this_or_next));
    rt::gset(n::G__about_days, rt::def(&SIG__about_days, vec![], self::_about_days));
    rt::gset(n::G__asks_the_length, rt::def(&SIG__asks_the_length, vec![], self::_asks_the_length));
    rt::gset(n::G__counts_the_wait, rt::def(&SIG__counts_the_wait, vec![], self::_counts_the_wait));
    rt::gset(n::G__NATION_WORDS, rt::k(K + 122).clone());
    rt::gset(n::G__SCHOOL_YEAR, rt::k(K + 123).clone());
    rt::gset(n::G__THE_DATES_ARE_LOCAL, rt::k(K + 124).clone());
    rt::gset(n::G__the_nation_said, rt::def(&SIG__the_nation_said, vec![], self::_the_nation_said));
    rt::gset(n::G__the_nations_year, rt::def(&SIG__the_nations_year, vec![], self::_the_nations_year));
    rt::gset(n::G_SUMMER_BREAK, rt::k(K + 125).clone());
    rt::gset(n::G_WINTER_BREAK, rt::k(K + 126).clone());
    rt::gset(n::G_EASTER_BREAK, rt::k(K + 127).clone());
    rt::gset(n::G__summer_break, rt::def(&SIG__summer_break, vec![], self::_summer_break));
    rt::gset(n::G__winter_break, rt::def(&SIG__winter_break, vec![], self::_winter_break));
    rt::gset(n::G__easter_break, rt::def(&SIG__easter_break, vec![], self::_easter_break));
    rt::gset(n::G__half_term, rt::def(&SIG__half_term, vec![], self::_half_term));
    rt::gset(n::G__TERM_STARTS, rt::k(K + 128).clone());
    rt::gset(n::G__back_to_school, rt::def(&SIG__back_to_school, vec![], self::_back_to_school));
    rt::gset(n::G__school_holidays_general, rt::def(&SIG__school_holidays_general, vec![], self::_school_holidays_general));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 129 /* school-break-summer */).clone(), V::tuple(vec![rt::k(K + 130).clone(), rt::g_checked(n::G__SCHOOL_TIME_ASK, "_SCHOOL_TIME_ASK")?]), rt::g(n::G__summer_break), rt::add(&rt::g_checked(n::G__TRAVEL_HOLIDAY, "_TRAVEL_HOLIDAY")?, rt::k(K + 131))?, V::Int(1), rt::g_checked(n::G__SCHOOL_WORDS, "_SCHOOL_WORDS")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 132 /* school-break-christmas */).clone(), V::tuple(vec![rt::k(K + 133).clone(), rt::g_checked(n::G__SCHOOL_TIME_ASK, "_SCHOOL_TIME_ASK")?]), rt::g(n::G__winter_break), rt::k(K + 134).clone(), V::Int(1), rt::g_checked(n::G__SCHOOL_WORDS, "_SCHOOL_WORDS")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 135 /* school-break-easter */).clone(), V::tuple(vec![rt::k(K + 136).clone(), rt::g_checked(n::G__SCHOOL_TIME_ASK, "_SCHOOL_TIME_ASK")?]), rt::g(n::G__easter_break), rt::k(K + 137).clone(), V::Int(1), rt::g_checked(n::G__SCHOOL_WORDS, "_SCHOOL_WORDS")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 138 /* school-half-term */).clone(), V::tuple(vec![rt::k(K + 139).clone(), rt::add(&rt::g_checked(n::G__SCHOOL_TIME_ASK, "_SCHOOL_TIME_ASK")?, rt::k(K + 140))?]), rt::g(n::G__half_term), rt::k(K + 141).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 142 /* school-back-to-school */).clone(), rt::k(K + 143).clone(), rt::g(n::G__back_to_school), rt::k(K + 144).clone(), V::Int(3), rt::k(K + 145).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 146 /* school-holidays-when */).clone(), V::tuple(vec![rt::k(K + 147).clone(), rt::g_checked(n::G__SCHOOL_TIME_ASK, "_SCHOOL_TIME_ASK")?]), rt::g(n::G__school_holidays_general), rt::add(&rt::g_checked(n::G__TRAVEL_HOLIDAY, "_TRAVEL_HOLIDAY")?, rt::k(K + 148))?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_THE_FIRST_HOUR, rt::k(K + 149).clone());
    rt::gset(n::G_THE_STOPPED, rt::k(K + 150).clone());
    rt::gset(n::G_THE_QUESTIONED, rt::k(K + 151).clone());
    rt::gset(n::G__police_matter, rt::def(&SIG__police_matter, vec![], self::_police_matter));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 152 /* a-police-matter-in-the-family */).clone(), rt::k(K + 153).clone(), rt::g(n::G__police_matter), rt::k(K + 154).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 155 /* child-lisp */).clone(), rt::k(K + 156).clone(), rt::k(K + 157).clone(), rt::k(K + 158).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 159 /* child-bedtime-tears */).clone(), rt::k(K + 160).clone(), rt::k(K + 161).clone(), rt::k(K + 162).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 163 /* child-anger */).clone(), rt::k(K + 164).clone(), rt::k(K + 165).clone(), rt::k(K + 166).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__the_age_in_the_line, rt::def(&SIG__the_age_in_the_line, vec![], self::_the_age_in_the_line));
    rt::gset(n::G__a_teenagers_tattoo, rt::def(&SIG__a_teenagers_tattoo, vec![], self::_a_teenagers_tattoo));
    rt::gset(n::G__a_teenagers_piercing, rt::def(&SIG__a_teenagers_piercing, vec![], self::_a_teenagers_piercing));
    let mut y77 = rt::g_checked(n::G_ENTRIES, "ENTRIES")?;
    let z77 = V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 167 /* a-teenager-wants-a-tattoo */).clone(), rt::k(K + 168).clone(), rt::g(n::G__a_teenagers_tattoo), rt::k(K + 169).clone(), V::Int(0), rt::k(K + 170).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 171 /* a-teenager-wants-a-piercing */).clone(), rt::k(K + 172).clone(), rt::g(n::G__a_teenagers_piercing), rt::k(K + 173).clone(), V::Int(0), rt::k(K + 170).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]);
    rt::iadd(&mut y77, &z77)?;
    rt::gset(n::G_ENTRIES, y77);
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    init_1()?;
    Ok(())
}
