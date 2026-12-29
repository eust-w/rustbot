//! Generated from `bot/memory/aboutthem.py` by tools/py2rs.py.
//!
//! An ask about a person in the chat, written out with the age the store keeps for them.
//!
//! "my son is 5" then "how much sleep does he need" was answered with the adult figure - seven to
//! nine hours, coffee at three, how you feel by mid-afternoon - because a line whose subject is a
//! pronoun names no age for the knowledge base to read, and the sleep entries are keyed on the age
//! ("how much sleep does a 5 year old need" is the ten-to-thirteen answer). The store knew the age
//! all along: it filed it on the turn before.
//!
//! So the ask is written out as the question a person would ask if they were talking to someone who
//! could not see their family: the pronoun becomes "a 5 year old". Only a child, and only when the
//! store holds the age: an adult's sleep, water and bedtime are the figures the adult entries already
//! give, so there is nothing to write out and no answer to change.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 288;
const K: u32 = 54915;

/// Where this module keeps its names.
pub mod n {
    pub const G_datetime: u32 = 23376;
    pub const G_re: u32 = 23377;
    pub const G_topics: u32 = 23378;
    pub const G_HE: u32 = 23379;
    pub const G_SHE: u32 = 23380;
    pub const G_PRONOUN: u32 = 23381;
    pub const G_THEIR_AGE: u32 = 23382;
    pub const G_ASKS: u32 = 23383;
    pub const G_GIVEN: u32 = 23384;
    pub const G_CHILD_AGE: u32 = 23385;
    pub const G_BABY_MONTHS: u32 = 23386;
    pub const G_SPOKEN: u32 = 23387;
    pub const G__the_child: u32 = 23388;
    pub const G__people: u32 = 23389;
    pub const G_with_the_age: u32 = 23390;
    pub const G_AHEAD_ASK: u32 = 23391;
    pub const G_AHEAD_TIME: u32 = 23392;
    pub const G_COUNT: u32 = 23393;
    pub const G_KIN: u32 = 23394;
    pub const G_KIN_SAME: u32 = 23395;
    pub const G_an_age_ahead: u32 = 23396;
    pub const G__the_years_ahead: u32 = 23397;
    pub const G__the_day_named: u32 = 23398;
    pub const G__the_one_asked_about: u32 = 23399;
    pub const G__an_age_said: u32 = 23400;
    pub const G__the_subject: u32 = 23401;
    pub const G__the_future: u32 = 23402;
}


/// (how old the child is, written out, and the person) or (None, "").
pub fn _the_child(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    let mut v_word = V::Undef;
    let mut v_fits = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_who = V::Undef;
    let mut v_months = V::Undef;
    let mut v_age = V::Undef;
    v_said = rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } });
    if (!rt::truthy(&v_said) || !rt::isa(&v_memory, &[B::dict])) {
        return Ok(rt::k(K + 1).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_THEIR_AGE), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_GIVEN), "search", &[v_said.clone()], &[])?) || !rt::truthy(&rt::method(&rt::g(n::G_ASKS), "search", &[v_said.clone()], &[])?)) {
        return Ok(rt::k(K + 1).clone());
    }
    if (!rt::contains(&v_said, rt::k(K + 2 /* ? */))? && !rt::truthy(&crate::memory::topics::_leads_a_question(&[v_said.clone()])?)) {
        return Ok(rt::k(K + 1).clone());
    }
    v_found = rt::method(&rt::g(n::G_PRONOUN), "search", &[v_said.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(rt::k(K + 1).clone());
    }
    v_word = rt::lower(&{ let o4 = rt::method(&v_found, "group", &[rt::k(K + 5 /* who */).clone()], &[])?; if rt::truthy(&o4) { o4 } else { { let o3 = rt::method(&v_found, "group", &[rt::k(K + 4 /* own */).clone()], &[])?; if rt::truthy(&o3) { o3 } else { { let o2 = rt::method(&v_found, "group", &[rt::k(K + 3 /* obj */).clone()], &[])?; if rt::truthy(&o2) { o2 } else { rt::k(K + 0 /*  */).clone() } } } } } })?;
    if (rt::eq_str(&v_word, "she") || rt::eq_str(&v_word, "her")) {
        v_fits = rt::g(n::G_SHE);
    } else {
        if (rt::eq_str(&v_word, "he") || rt::eq_str(&v_word, "his")) {
            v_fits = rt::g(n::G_HE);
        } else {
            v_fits = rt::bit_or(&rt::g(n::G_SHE), &rt::g(n::G_HE))?;
        }
    }
    'l6: for x5 in rt::iter(&self::_people(&[v_memory.clone()])?)? {
        v_entry = x5;
        v_who = rt::lower(&rt::strip(&rt::str(&{ let o7 = rt::get(&v_entry, rt::k(K + 5 /* who */))?; if rt::truthy(&o7) { o7 } else { rt::k(K + 0 /*  */).clone() } }))?)?;
        if (!rt::truthy(&v_who) || !rt::contains(&v_fits, &v_who)?) {
            continue 'l6;
        }
        v_months = rt::get(&v_entry, rt::k(K + 10 /* months */))?;
        if (rt::isa(&v_months, &[B::int]) && { let c8_0 = V::Int(0); let c8_1 = v_months.clone(); rt::lt(&c8_0, &c8_1)? && { let c8_2 = rt::g(n::G_BABY_MONTHS); rt::lt(&c8_1, &c8_2)? } }) {
            return Ok(V::tuple(vec![rt::rem(rt::k(K + 11 /* %s month old */), &rt::method(&rt::g(n::G_SPOKEN), "get", &[v_months.clone(), rt::str(&v_months)], &[])?)?, v_who.clone()]));
        }
        v_age = rt::get(&v_entry, rt::k(K + 12 /* age */))?;
        if (rt::isa(&v_age, &[B::int]) && { let c9_0 = V::Int(0); let c9_1 = v_age.clone(); rt::lt(&c9_0, &c9_1)? && { let c9_2 = rt::g(n::G_CHILD_AGE); rt::lt(&c9_1, &c9_2)? } }) {
            return Ok(V::tuple(vec![rt::rem(rt::k(K + 13 /* %s year old */), &rt::method(&rt::g(n::G_SPOKEN), "get", &[v_age.clone(), rt::str(&v_age)], &[])?)?, v_who.clone()]));
        }
    }
    return Ok(rt::k(K + 1).clone());
}
static SIG__the_child: rt::Sig = rt::Sig { name: "_the_child", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The person the chat was last about first, then everybody the store keeps a fact about.
pub fn _people(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_person = V::Undef;
    let mut v_entry = V::Undef;
    v_found = V::list(vec![]);
    v_person = rt::get(&v_memory, rt::k(K + 14 /* person */))?;
    if (rt::isa(&v_person, &[B::dict]) && rt::truthy(&rt::get(&v_person, rt::k(K + 5 /* who */))?) && (!rt::is_none(&rt::get(&v_person, rt::k(K + 12 /* age */))?) || !rt::is_none(&rt::get(&v_person, rt::k(K + 10 /* months */))?))) {
        let _ = rt::method(&v_found, "append", &[v_person.clone()], &[])?;
    }
    'l12: for x10 in rt::iter(&{ let o11 = rt::get(&v_memory, rt::k(K + 16 /* others */))?; if rt::truthy(&o11) { o11 } else { rt::k(K + 15).clone() } })? {
        v_entry = x10;
        if rt::isa(&v_entry, &[B::dict]) {
            let _ = rt::method(&v_found, "append", &[v_entry.clone()], &[])?;
        }
    }
    return Ok(v_found.clone());
}
static SIG__people: rt::Sig = rt::Sig { name: "_people", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The line asked about a child of that age: "how much sleep does he need" -> "how much
/// sleep does a 5 year old need". The line itself when there is no child in it.
pub fn with_the_age(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_how_old = V::Undef;
    let mut v__who = V::Undef;
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_written = V::Undef;
    let w13 = self::_the_child(&[v_text.clone(), v_memory.clone()])?;
    let u13 = rt::unpack(&w13, 2)?;
    v_how_old = u13[0].clone();
    v__who = u13[1].clone();
    if !rt::truthy(&v_how_old) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_said = rt::str(&v_text);
    v_found = rt::method(&rt::g(n::G_PRONOUN), "search", &[v_said.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::truthy(&rt::method(&v_found, "group", &[rt::k(K + 4 /* own */).clone()], &[])?) {
        v_thing = rt::strip(&rt::method(&v_found, "group", &[rt::k(K + 17 /* thing */).clone()], &[])?)?;
        v_written = rt::add(&rt::add(&rt::slice(&v_said, &V::None, &rt::method(&v_found, "start", &[], &[])?, &V::None)?, &rt::rem(rt::k(K + 18 /* a %s's %s */), &V::tuple(vec![v_how_old.clone(), v_thing.clone()]))?)?, &rt::slice(&v_said, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?)?;
    } else {
        v_written = rt::add(&rt::add(&rt::add(&rt::slice(&v_said, &V::None, &rt::method(&v_found, "start", &[], &[])?, &V::None)?, rt::k(K + 19 /* a  */))?, &v_how_old)?, &rt::slice(&v_said, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?)?;
    }
    v_written = rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&v_written)?], &[])?;
    return Ok(if !rt::eq(&v_written, &v_said) { v_written.clone() } else { rt::k(K + 0 /*  */).clone() });
}
static SIG_with_the_age: rt::Sig = rt::Sig { name: "with_the_age", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The age the child will be at a day further ahead, said back, or None.
///
/// Only for a child whose age the store keeps in whole years: a baby kept in months is a length
/// the arithmetic here would get wrong, so its ask is left to whoever knows more.
pub fn an_age_ahead(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_when = V::Undef;
    let mut v_age = V::Undef;
    let mut v_words = V::Undef;
    let mut v_years = V::Undef;
    let mut v_day = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_verb = V::Undef;
    v_said = rt::method(rt::k(K + 20 /*   */), "join", &[rt::split(&rt::str(&{ let o14 = v_text.clone(); if rt::truthy(&o14) { o14 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    if (!rt::truthy(&v_said) || !rt::truthy(&rt::method(&rt::g(n::G_AHEAD_ASK), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_when = rt::method(&rt::g(n::G_AHEAD_TIME), "search", &[v_said.clone()], &[])?;
    if !rt::truthy(&v_when) {
        return Ok(V::None);
    }
    let w15 = self::_the_one_asked_about(&[v_said.clone(), v_memory.clone()])?;
    let u15 = rt::unpack(&w15, 2)?;
    v_age = u15[0].clone();
    v_words = u15[1].clone();
    if rt::is_none(&v_age) {
        return Ok(V::None);
    }
    v_years = self::_the_years_ahead(&[v_when.clone()])?;
    if (rt::is_none(&v_years) || rt::lt(&v_years, &V::Int(0))?) {
        return Ok(V::None);
    }
    v_day = self::_the_day_named(&[v_when.clone(), v_years.clone()])?;
    if !rt::truthy(&v_day) {
        return Ok(V::None);
    }
    v_subject = self::_the_subject(&[v_words.clone()])?;
    v_verb = rt::add(&if rt::truthy(&rt::method(&v_words, "startswith", &[rt::k(K + 21 /* your  */).clone()], &[])?) { rt::k(K + 20 /*   */).clone() } else { rt::k(K + 0 /*  */).clone() }, &self::_the_future(&[v_words.clone()])?)?;
    return Ok(rt::rem(rt::k(K + 22 /* %s%s %s %s. */), &V::tuple(vec![v_subject.clone(), v_verb.clone(), self::_an_age_said(&[rt::add(&v_age, &v_years)?])?, v_day.clone()]))?);
}
static SIG_an_age_ahead: rt::Sig = rt::Sig { name: "an_age_ahead", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// How many years ahead the ask is, or None when the day it names is one to leave alone.
pub fn _the_years_ahead(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_when = a[0].clone();
    let mut v_count = V::Undef;
    if rt::truthy(&rt::method(&v_when, "group", &[rt::k(K + 23 /* next */).clone()], &[])?) {
        return Ok(if rt::eq_str(&rt::lower(&rt::method(&v_when, "group", &[rt::k(K + 23 /* next */).clone()], &[])?)?, "year") { V::Int(1) } else { V::None });
    }
    if rt::truthy(&rt::method(&v_when, "group", &[rt::k(K + 24 /* year */).clone()], &[])?) {
        let r16: Result<(), rt::Exc> = 't16: {
            return Ok(rt::tr!('t16, rt::sub(&rt::tr!('t16, rt::b(B::int, &[rt::tr!('t16, rt::method(&v_when, "group", &[rt::k(K + 24 /* year */).clone()], &[]))], &[])), &rt::tr!('t16, rt::getattr(&rt::tr!('t16, rt::b(B::datetime_today, &[], &[])), "year")))));
            Ok(())
        };
        if let Err(e16) = r16 {
            if e16.is(&[rt::Kind::TypeError, rt::Kind::ValueError]) {
                return Ok(V::None);
            } else
            {
            return Err(e16);
            }
        }
        unreachable!();
    }
    v_count = rt::method(&v_when, "group", &[rt::k(K + 25 /* years */).clone()], &[])?;
    if !rt::truthy(&v_count) {
        return Ok(V::None);
    }
    return Ok(if rt::truthy(&rt::method(&v_count, "isdigit", &[], &[])?) { rt::b(B::int, &[v_count.clone()], &[])? } else { rt::get(&rt::g(n::G_COUNT), &rt::lower(&v_count)?)? });
}
static SIG__the_years_ahead: rt::Sig = rt::Sig { name: "_the_years_ahead", params: &["when"], positional: 1, vararg: false, kwarg: false };

/// The day the ask names, said the way a person says it: "next year", "in 2030", "in two years".
pub fn _the_day_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_when = a[0].clone();
    let mut v_years = a[1].clone();
    if rt::eq(&v_years, &V::Int(0)) {
        return Ok(if !rt::truthy(&rt::method(&v_when, "group", &[rt::k(K + 24 /* year */).clone()], &[])?) { rt::k(K + 26 /* now */).clone() } else { rt::rem(rt::k(K + 27 /* in %s */), &rt::method(&v_when, "group", &[rt::k(K + 24 /* year */).clone()], &[])?)? });
    }
    if rt::truthy(&rt::method(&v_when, "group", &[rt::k(K + 24 /* year */).clone()], &[])?) {
        return Ok(rt::rem(rt::k(K + 27 /* in %s */), &rt::method(&v_when, "group", &[rt::k(K + 24 /* year */).clone()], &[])?)?);
    }
    if rt::eq(&v_years, &V::Int(1)) {
        return Ok(rt::k(K + 28 /* next year */).clone());
    }
    return Ok(rt::rem(rt::k(K + 29 /* in %s years */), &rt::method(&rt::g(n::G_SPOKEN), "get", &[v_years.clone(), rt::str(&v_years)], &[])?)?);
}
static SIG__the_day_named: rt::Sig = rt::Sig { name: "_the_day_named", params: &["when", "years"], positional: 2, vararg: false, kwarg: false };

/// (the age the store keeps, the words the reply uses for that person) or (None, "").
pub fn _the_one_asked_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_people = V::Undef;
    let mut v_named = V::Undef;
    let mut v_who_said = V::Undef;
    let mut v_fits = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_who = V::Undef;
    let mut v_age = V::Undef;
    let mut v_found = V::Undef;
    let mut v_word = V::Undef;
    let mut v_said_who = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(rt::k(K + 1).clone());
    }
    v_people = self::_people(&[v_memory.clone()])?;
    v_named = rt::method(&rt::g(n::G_KIN), "search", &[v_said.clone()], &[])?;
    if rt::truthy(&v_named) {
        v_who_said = rt::lower(&rt::method(&v_named, "group", &[rt::k(K + 5 /* who */).clone()], &[])?)?;
        v_fits = rt::method(&rt::g(n::G_KIN_SAME), "get", &[v_who_said.clone(), V::tuple(vec![v_who_said.clone()])], &[])?;
        'l18: for x17 in rt::iter(&v_people)? {
            v_entry = x17;
            v_who = rt::lower(&rt::strip(&rt::str(&{ let o19 = rt::get(&v_entry, rt::k(K + 5 /* who */))?; if rt::truthy(&o19) { o19 } else { rt::k(K + 0 /*  */).clone() } }))?)?;
            if (!rt::truthy(&v_who) || !rt::contains(&v_fits, &v_who)?) {
                continue 'l18;
            }
            v_age = rt::get(&v_entry, rt::k(K + 12 /* age */))?;
            if (rt::isa(&v_age, &[B::int]) && { let c20_0 = V::Int(0); let c20_1 = v_age.clone(); rt::lt(&c20_0, &c20_1)? && { let c20_2 = rt::g(n::G_CHILD_AGE); rt::lt(&c20_1, &c20_2)? } }) {
                return Ok(V::tuple(vec![v_age.clone(), rt::add(rt::k(K + 21 /* your  */), &v_who_said)?]));
            }
        }
        return Ok(rt::k(K + 1).clone());
    }
    v_found = rt::method(&rt::g(n::G_PRONOUN), "search", &[v_said.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(rt::k(K + 1).clone());
    }
    v_word = rt::lower(&{ let o23 = rt::method(&v_found, "group", &[rt::k(K + 5 /* who */).clone()], &[])?; if rt::truthy(&o23) { o23 } else { { let o22 = rt::method(&v_found, "group", &[rt::k(K + 4 /* own */).clone()], &[])?; if rt::truthy(&o22) { o22 } else { { let o21 = rt::method(&v_found, "group", &[rt::k(K + 3 /* obj */).clone()], &[])?; if rt::truthy(&o21) { o21 } else { rt::k(K + 0 /*  */).clone() } } } } } })?;
    if rt::contains(rt::k(K + 30), &v_word)? {
        let p24_0 = rt::g(n::G_SHE);
        let p24_1 = rt::k(K + 6 /* she */).clone();
        v_fits = p24_0;
        v_said_who = p24_1;
    } else {
        if rt::contains(rt::k(K + 31), &v_word)? {
            let p25_0 = rt::g(n::G_HE);
            let p25_1 = rt::k(K + 8 /* he */).clone();
            v_fits = p25_0;
            v_said_who = p25_1;
        } else {
            let p26_0 = rt::bit_or(&rt::g(n::G_SHE), &rt::g(n::G_HE))?;
            let p26_1 = rt::k(K + 32 /* they */).clone();
            v_fits = p26_0;
            v_said_who = p26_1;
        }
    }
    'l28: for x27 in rt::iter(&v_people)? {
        v_entry = x27;
        v_who = rt::lower(&rt::strip(&rt::str(&{ let o29 = rt::get(&v_entry, rt::k(K + 5 /* who */))?; if rt::truthy(&o29) { o29 } else { rt::k(K + 0 /*  */).clone() } }))?)?;
        if (!rt::truthy(&v_who) || !rt::contains(&v_fits, &v_who)?) {
            continue 'l28;
        }
        v_age = rt::get(&v_entry, rt::k(K + 12 /* age */))?;
        if (rt::isa(&v_age, &[B::int]) && { let c30_0 = V::Int(0); let c30_1 = v_age.clone(); rt::lt(&c30_0, &c30_1)? && { let c30_2 = rt::g(n::G_CHILD_AGE); rt::lt(&c30_1, &c30_2)? } }) {
            return Ok(V::tuple(vec![v_age.clone(), v_said_who.clone()]));
        }
    }
    return Ok(rt::k(K + 1).clone());
}
static SIG__the_one_asked_about: rt::Sig = rt::Sig { name: "_the_one_asked_about", params: &["said", "memory"], positional: 2, vararg: false, kwarg: false };

/// An age said the way a person says it: "seven" while a child, "34" after that.
pub fn _an_age_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_age = a[0].clone();
    if (rt::isa(&v_age, &[B::int]) && { let c31_0 = V::Int(0); let c31_1 = v_age.clone(); rt::lt(&c31_0, &c31_1)? && { let c31_2 = V::Int(12); rt::le(&c31_1, &c31_2)? } }) {
        return Ok(rt::method(&rt::g(n::G_SPOKEN), "get", &[v_age.clone(), rt::str(&v_age)], &[])?);
    }
    return Ok(rt::str(&v_age));
}
static SIG__an_age_said: rt::Sig = rt::Sig { name: "_an_age_said", params: &["age"], positional: 1, vararg: false, kwarg: false };

/// The words a reply about that person opens with.
pub fn _the_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    v_words = rt::strip(&{ let o32 = v_words.clone(); if rt::truthy(&o32) { o32 } else { rt::k(K + 0 /*  */).clone() } })?;
    return Ok(if rt::truthy(&v_words) { rt::add(&rt::method(&rt::slice(&v_words, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_words, &V::Int(1), &V::None, &V::None)?)? } else { rt::k(K + 33 /* They */).clone() });
}
static SIG__the_subject: rt::Sig = rt::Sig { name: "_the_subject", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// The verb, joined to the person the way a person says it: "He'll be", "Your son will be".
pub fn _the_future(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    return Ok(if rt::truthy(&rt::method(&{ let o33 = v_words.clone(); if rt::truthy(&o33) { o33 } else { rt::k(K + 0 /*  */).clone() } }, "startswith", &[rt::k(K + 21 /* your  */).clone()], &[])?) { rt::k(K + 34 /* will be */).clone() } else { rt::k(K + 35 /* 'll be */).clone() });
}
static SIG__the_future: rt::Sig = rt::Sig { name: "_the_future", params: &["words"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_topics, rt::import_from(crate::memory::ID, "topics")?);
    rt::gset(n::G_HE, rt::import_from(crate::memory::facts::ID, "HE")?);
    rt::gset(n::G_SHE, rt::import_from(crate::memory::facts::ID, "SHE")?);
    rt::gset(n::G_PRONOUN, rt::pattern(rt::k(K + 36), &V::Int(2))?);
    rt::gset(n::G_THEIR_AGE, rt::pattern(rt::k(K + 37), &V::Int(2))?);
    rt::gset(n::G_ASKS, rt::pattern(rt::k(K + 38), &V::Int(2))?);
    rt::gset(n::G_GIVEN, rt::pattern(rt::k(K + 39), &V::Int(2))?);
    rt::gset(n::G_CHILD_AGE, V::Int(18));
    rt::gset(n::G_BABY_MONTHS, V::Int(24));
    rt::gset(n::G_SPOKEN, rt::k(K + 40).clone());
    rt::gset(n::G__the_child, rt::def(&SIG__the_child, vec![], self::_the_child));
    rt::gset(n::G__people, rt::def(&SIG__people, vec![], self::_people));
    rt::gset(n::G_with_the_age, rt::def(&SIG_with_the_age, vec![], self::with_the_age));
    rt::gset(n::G_AHEAD_ASK, rt::pattern(rt::k(K + 41 /* \\b(?:how\\s+old|what\\s+age)\\s+(?:will|would|is|does)\\b */), &V::Int(2))?);
    rt::gset(n::G_AHEAD_TIME, rt::pattern(rt::k(K + 42), &V::Int(2))?);
    rt::gset(n::G_COUNT, { let mut d34 = rt::Dict::default();
    for x35 in rt::iter(&rt::b(B::enumerate, &[rt::k(K + 43).clone(), V::Int(0)], &[])?)? {
    let u36 = rt::unpack(&x35, 2)?;
    let v_number = u36[0].clone();
    let v_word = u36[1].clone();
    let (a34, b34) = (v_word.clone(), v_number.clone());
    rt::dict_put(&mut d34, a34, b34)?;
    }
V::dict(d34) });
    rt::gset(n::G_KIN, rt::pattern(rt::k(K + 44), &V::Int(2))?);
    rt::gset(n::G_KIN_SAME, rt::k(K + 45).clone());
    rt::gset(n::G_an_age_ahead, rt::def(&SIG_an_age_ahead, vec![], self::an_age_ahead));
    rt::gset(n::G__the_years_ahead, rt::def(&SIG__the_years_ahead, vec![], self::_the_years_ahead));
    rt::gset(n::G__the_day_named, rt::def(&SIG__the_day_named, vec![], self::_the_day_named));
    rt::gset(n::G__the_one_asked_about, rt::def(&SIG__the_one_asked_about, vec![], self::_the_one_asked_about));
    rt::gset(n::G__an_age_said, rt::def(&SIG__an_age_said, vec![], self::_an_age_said));
    rt::gset(n::G__the_subject, rt::def(&SIG__the_subject, vec![], self::_the_subject));
    rt::gset(n::G__the_future, rt::def(&SIG__the_future, vec![], self::_the_future));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
