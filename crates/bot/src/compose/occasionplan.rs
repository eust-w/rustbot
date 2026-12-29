//! Generated from `bot/compose/occasionplan.py` by tools/py2rs.py.
//!
//! A birthday already on file, and the line that asks what to do for it.
//!
//! "my sister turns 30 on saturday" is stored as a person with an age and a day still to come
//! (`memory["others"]`, `{"who": "sister", "age": 30, "turns": "on saturday"}`). The next line,
//! "i want to plan something", asks for a plan for exactly that, and on main the store was not read
//! at all: the line got a question back ("Good thing to take on. What's the first step from where
//! you are?") or a plan for a plain Saturday ("Pick two things and put them in the diary by Friday:
//! ... a market on a Saturday morning"). Neither is a 30th, and the person had already said whose
//! day it was.
//!
//! So this reads the occasion the store holds and answers for it: the one thing worth booking, the
//! one thing worth doing today, and the reason. Nothing is invented about the person - only their
//! name for them, the age and the day they gave - and the plan is the ordinary one that works for a
//! group at short notice (a table with a time on it, the guest list told today).
//!
//! Two gates, so it cannot take a turn it does not know:
//!
//! * the line asks for a plan and names nothing else ("i want to plan something", "any ideas",
//!   "what should we do", "help me sort something out"). A line that carries its own subject
//!   ("how do i plan my diet", "i want to plan the route", "ideas for tea") is somebody else's,
//!   because what it is about is on the line and not in the store.
//! * the store holds exactly one person with an age and a day still to come. Two is not one thing
//!   to plan, and an age with no day ("my mum is 70") is a fact rather than a date.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 63;
const K: u32 = 6073;

/// Where this module keeps its names.
pub mod n {
    pub const G_random: u32 = 7778;
    pub const G_re: u32 = 7779;
    pub const G__DAY_TO_COME: u32 = 7780;
    pub const G__ASKS_FOR_A_PLAN: u32 = 7781;
    pub const G__OWN_SUBJECT: u32 = 7782;
    pub const G__NOT_A_PLAN_ASK: u32 = 7783;
    pub const G_PLANS: u32 = 7784;
    pub const G_CHILD_PLANS: u32 = 7785;
    pub const G__SOON: u32 = 7786;
    pub const G_SOON_PLANS: u32 = 7787;
    pub const G__ordinal: u32 = 7788;
    pub const G__whose: u32 = 7789;
    pub const G__A_MONTH_ON_ITS_OWN: u32 = 7790;
    pub const G__BIRTHDAY_IN_PLAN: u32 = 7791;
    pub const G__TURNS_AGE: u32 = 7792;
    pub const G__the_day: u32 = 7793;
    pub const G__the_age: u32 = 7794;
    pub const G__STILL_TALKING_ABOUT: u32 = 7795;
    pub const G__said_how_long_ago: u32 = 7796;
    pub const G_RELATIONS: u32 = 7797;
    pub const G__SPOKEN_FOR: u32 = 7798;
    pub const G__MINE_BEFORE_THE_DAY: u32 = 7799;
    pub const G__A_POSSESSIVE_BEFORE_THE_DAY: u32 = 7800;
    pub const G__A_NAME_BEFORE_THE_DAY: u32 = 7801;
    pub const G__SOMEONE_ELSES_DAY: u32 = 7802;
    pub const G__the_person: u32 = 7803;
    pub const G__the_recent_age: u32 = 7804;
    pub const G__the_occasion: u32 = 7805;
    pub const G__cap: u32 = 7806;
    pub const G__DAY_SAID: u32 = 7807;
    pub const G__ANOTHER_PERSON: u32 = 7808;
    pub const G__reads_as_a_plan_ask: u32 = 7809;
    pub const G_takes_as_it_comes: u32 = 7810;
    pub const G_reply_for: u32 = 7811;
}


/// 30 -> "30th", 21 -> "21st", 22 -> "22nd", 23 -> "23rd".
pub fn _ordinal(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_age = a[0].clone();
    let mut v_suffix = V::Undef;
    if { let c1_0 = V::Int(10); let c1_1 = rt::rem(&v_age, &V::Int(100))?; rt::le(&c1_0, &c1_1)? && { let c1_2 = V::Int(20); rt::le(&c1_1, &c1_2)? } } {
        v_suffix = rt::k(K + 0 /* th */).clone();
    } else {
        v_suffix = rt::method(&{ let mut d2 = rt::Dict::default();
rt::dict_put(&mut d2, V::Int(1), rt::k(K + 1 /* st */).clone())?;
rt::dict_put(&mut d2, V::Int(2), rt::k(K + 2 /* nd */).clone())?;
rt::dict_put(&mut d2, V::Int(3), rt::k(K + 3 /* rd */).clone())?;
V::dict(d2) }, "get", &[rt::rem(&v_age, &V::Int(10))?, rt::k(K + 0 /* th */).clone()], &[])?;
    }
    return Ok(rt::rem(rt::k(K + 4 /* %d%s */), &V::tuple(vec![v_age.clone(), v_suffix.clone()]))?);
}
static SIG__ordinal: rt::Sig = rt::Sig { name: "_ordinal", params: &["age"], positional: 1, vararg: false, kwarg: false };

/// "sister" -> "your sister's"; a name is said as it is: "Jess" -> "Jess's".
pub fn _whose(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_who = a[0].clone();
    let mut v_low = V::Undef;
    v_who = rt::strip(&rt::str(&{ let o3 = v_who.clone(); if rt::truthy(&o3) { o3 } else { rt::k(K + 5 /*  */).clone() } }))?;
    if !rt::truthy(&v_who) {
        return Ok(rt::k(K + 5 /*  */).clone());
    }
    v_low = rt::lower(&v_who)?;
    if rt::truthy(&rt::method(&v_low, "startswith", &[rt::k(K + 6).clone()], &[])?) {
        v_low = rt::index(&rt::method(&v_low, "split", &[rt::k(K + 7 /*   */).clone(), V::Int(1)], &[])?, &V::Int(1))?;
    }
    if rt::truthy(&rt::method(&rt::slice(&v_who, &V::None, &V::Int(1), &V::None)?, "isupper", &[], &[])?) {
        return Ok(rt::add(&v_who, rt::k(K + 8 /* 's */))?);
    }
    return Ok(rt::add(&rt::add(rt::k(K + 9 /* your  */), &v_low)?, &if rt::truthy(&rt::method(&v_low, "endswith", &[rt::k(K + 10 /* s */).clone()], &[])?) { rt::k(K + 11 /* ' */).clone() } else { rt::k(K + 8 /* 's */).clone() })?);
}
static SIG__whose: rt::Sig = rt::Sig { name: "_whose", params: &["who"], positional: 1, vararg: false, kwarg: false };

/// Just the day phrase out of a birthday line, as the reply says it.
///
/// "my daughters birthday is next month she turns 7" keeps the whole clause in the store, and
/// the reply needs "next month" from it and not the clause; "3rd may" is said with an "on" in
/// front because a reply reads "your birthday on 3rd May" and not "your birthday 3rd May".
pub fn _the_day(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_when = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_phrase = V::Undef;
    v_when = rt::method(rt::k(K + 7 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o4 = v_when.clone(); if rt::truthy(&o4) { o4 } else { rt::k(K + 5 /*  */).clone() } }))?)?], &[])?;
    v_found = rt::method(&rt::g(n::G__DAY_TO_COME), "search", &[v_when.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(rt::k(K + 5 /*  */).clone());
    }
    v_phrase = rt::method(&rt::g(n::G__DAY_SAID), "sub", &[rt::g(n::G__cap), rt::strip(&rt::method(&v_found, "group", &[V::Int(0)], &[])?)?], &[])?;
    if rt::truthy(&rt::method(&rt::g(n::G__A_MONTH_ON_ITS_OWN), "fullmatch", &[rt::lower(&v_phrase)?], &[])?) {
        return Ok(rt::add(rt::k(K + 12 /* in  */), &v_phrase)?);
    }
    if !rt::truthy(&rt::method(&v_phrase, "startswith", &[rt::k(K + 13).clone()], &[])?) {
        v_phrase = rt::add(rt::k(K + 14 /* on  */), &v_phrase)?;
    }
    return Ok(v_phrase.clone());
}
static SIG__the_day: rt::Sig = rt::Sig { name: "_the_day", params: &["when"], positional: 1, vararg: false, kwarg: false };

/// The age a birthday line states, "she turns 7" / "turning 40", or None.
///
/// A figure on its own is not an age here: "my birthday is on the 3rd of May" has a 3 in it and
/// the person is not three.
pub fn _the_age(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_group = V::Undef;
    let mut v_age = V::Undef;
    v_found = rt::method(&rt::g(n::G__TURNS_AGE), "search", &[{ let o5 = v_text.clone(); if rt::truthy(&o5) { o5 } else { rt::k(K + 5 /*  */).clone() } }], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    'l7: for x6 in rt::iter(&rt::method(&v_found, "groups", &[], &[])?)? {
        v_group = x6;
        if rt::truthy(&v_group) {
            v_age = rt::b(B::int, &[v_group.clone()], &[])?;
            if { let c8_0 = V::Int(1); let c8_1 = v_age.clone(); rt::lt(&c8_0, &c8_1)? && { let c8_2 = V::Int(120); rt::lt(&c8_1, &c8_2)? } } {
                return Ok(v_age.clone());
            }
        }
    }
    return Ok(V::None);
}
static SIG__the_age: rt::Sig = rt::Sig { name: "_the_age", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Turns since the line that filed this birthday, or None when nothing filed it.
pub fn _said_how_long_ago(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_who = a[1].clone();
    let mut v_markers = a[2].clone();
    let mut v_turns = V::Undef;
    let mut v_now = V::Undef;
    let mut v_best = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_value = V::Undef;
    let mut v_text = V::Undef;
    let mut v_gap = V::Undef;
    v_turns = if rt::isa(&rt::get(&v_memory, rt::k(K + 15 /* turns */))?, &[B::list]) { rt::get(&v_memory, rt::k(K + 15 /* turns */))? } else { V::list(vec![]) };
    v_now = rt::sub(&V::int(rt::len(&v_turns)?), &V::Int(1))?;
    v_best = V::None;
    'l11: for x9 in rt::iter(&{ let o10 = rt::get(&v_memory, rt::k(K + 16 /* facts_log */))?; if rt::truthy(&o10) { o10 } else { V::list(vec![]) } })? {
        v_entry = x9;
        if (!rt::isa(&v_entry, &[B::dict]) || !rt::isa(&rt::get(&v_entry, rt::k(K + 17 /* turn */))?, &[B::int])) {
            continue 'l11;
        }
        let p12_0 = rt::get(&v_entry, rt::k(K + 18 /* value */))?;
        let p12_1 = rt::str(&{ let o13 = rt::get(&v_entry, rt::k(K + 19 /* text */))?; if rt::truthy(&o13) { o13 } else { rt::k(K + 5 /*  */).clone() } });
        v_value = p12_0;
        v_text = p12_1;
        if !rt::is_none(&v_who) {
            if (!rt::eq_str(&rt::get(&v_entry, rt::k(K + 21 /* key */))?, "other") || !rt::isa(&v_value, &[B::dict])) {
                continue 'l11;
            }
            if !rt::eq(&rt::lower(&rt::str(&{ let o14 = rt::get(&v_value, rt::k(K + 22 /* who */))?; if rt::truthy(&o14) { o14 } else { rt::k(K + 5 /*  */).clone() } }))?, &rt::lower(&rt::str(&v_who))?) {
                continue 'l11;
            }
        } else {
            if !rt::contains(rt::k(K + 23), &rt::get(&v_entry, rt::k(K + 21 /* key */))?)? {
                continue 'l11;
            }
            if (rt::truthy(&v_markers) && !rt::truthy(&rt::method(&v_markers, "search", &[rt::lower(&v_text)?], &[])?)) {
                continue 'l11;
            }
        }
        v_gap = rt::sub(&v_now, &rt::index(&v_entry, rt::k(K + 17 /* turn */))?)?;
        v_best = if rt::is_none(&v_best) { v_gap.clone() } else { rt::b(B::min, &[v_best.clone(), v_gap.clone()], &[])? };
    }
    return Ok(v_best.clone());
}
static SIG__said_how_long_ago: rt::Sig = rt::Sig { name: "_said_how_long_ago", params: &["memory", "who", "markers"], positional: 3, vararg: false, kwarg: false };

/// Who the birthday is for, read off the line: "son" for "my sons 5th birthday", else None.
///
/// Empty string means somebody is named and cannot be placed: "my flatmate's birthday" is not a
/// person this can address, and "your birthday" would be the wrong person, so the plan stands
/// aside instead.
pub fn _the_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_shape = V::Undef;
    let mut v_found = V::Undef;
    let mut v_who = V::Undef;
    v_low = rt::method(rt::k(K + 7 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::str(&{ let o15 = v_said.clone(); if rt::truthy(&o15) { o15 } else { rt::k(K + 5 /*  */).clone() } }))?, "replace", &[rt::k(K + 24 /* ’ */).clone(), rt::k(K + 11 /* ' */).clone()], &[])?)?], &[])?;
    if rt::truthy(&rt::method(&rt::g(n::G__SOMEONE_ELSES_DAY), "search", &[v_low.clone()], &[])?) {
        return Ok(rt::k(K + 5 /*  */).clone());
    }
    'l17: for x16 in rt::iter(&V::tuple(vec![rt::g(n::G__MINE_BEFORE_THE_DAY), rt::g(n::G__A_POSSESSIVE_BEFORE_THE_DAY)]))? {
        v_shape = x16;
        v_found = rt::method(&v_shape, "search", &[v_low.clone()], &[])?;
        if !rt::truthy(&v_found) {
            continue 'l17;
        }
        v_who = rt::method(&rt::method(&v_found, "group", &[rt::k(K + 22 /* who */).clone()], &[])?, "strip", &[rt::k(K + 11 /* ' */).clone()], &[])?;
        if rt::contains(&rt::g(n::G__SPOKEN_FOR), &v_who)? {
            return Ok(rt::index(&rt::g(n::G__SPOKEN_FOR), &v_who)?);
        }
        if rt::contains(&rt::g(n::G_RELATIONS), &v_who)? {
            return Ok(v_who.clone());
        }
        if (rt::truthy(&rt::method(&v_who, "endswith", &[rt::k(K + 8 /* 's */).clone()], &[])?) && rt::contains(&rt::g(n::G_RELATIONS), &rt::slice(&v_who, &V::None, &V::Int(-2), &V::None)?)?) {
            return Ok(rt::slice(&v_who, &V::None, &V::Int(-2), &V::None)?);
        }
        if (rt::truthy(&rt::method(&v_who, "endswith", &[rt::k(K + 10 /* s */).clone()], &[])?) && rt::contains(&rt::g(n::G_RELATIONS), &rt::slice(&v_who, &V::None, &V::Int(-1), &V::None)?)?) {
            return Ok(rt::slice(&v_who, &V::None, &V::Int(-1), &V::None)?);
        }
        return Ok(if rt::truthy(&rt::method(&rt::g(n::G__A_NAME_BEFORE_THE_DAY), "search", &[v_low.clone()], &[])?) { rt::k(K + 5 /*  */).clone() } else { V::None });
    }
    return Ok(if rt::truthy(&rt::method(&rt::g(n::G__A_NAME_BEFORE_THE_DAY), "search", &[v_low.clone()], &[])?) { rt::k(K + 5 /*  */).clone() } else { V::None });
}
static SIG__the_person: rt::Sig = rt::Sig { name: "_the_person", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The one age said over the last few turns: "shes turning 8" after the plan was filed.
///
/// The plan the store keeps is the line that named the day, so an age said on a later turn
/// ("im trying to sort out my daughters birthday party next weekend" / "shes turning 8") is only
/// there. Two different ages in the window are not one birthday, so nothing is read.
pub fn _the_recent_age(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_upto = a[1].clone();
    let mut v_ages = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_text = V::Undef;
    let mut v_found = V::Undef;
    let mut v_age = V::Undef;
    let p18_0 = rt::b(B::set, &[], &[])?;
    let p18_1 = V::Int(0);
    v_ages = p18_0;
    v_turns = p18_1;
    'l21: for x19 in rt::iter(&rt::b(B::reversed, &[{ let o20 = rt::get(&v_memory, rt::k(K + 15 /* turns */))?; if rt::truthy(&o20) { o20 } else { V::list(vec![]) } }], &[])?)? {
        v_last = x19;
        if !rt::isa(&v_last, &[B::dict]) {
            continue 'l21;
        }
        let z22 = V::Int(1);
        rt::iadd(&mut v_turns, &z22)?;
        if rt::gt(&v_turns, &v_upto)? {
            break 'l21;
        }
        v_text = rt::lower(&rt::str(&{ let o23 = rt::get(&v_last, rt::k(K + 25 /* user */))?; if rt::truthy(&o23) { o23 } else { rt::k(K + 5 /*  */).clone() } }))?;
        'l25: for x24 in rt::iter(&rt::method(&rt::g(n::G__TURNS_AGE), "finditer", &[v_text.clone()], &[])?)? {
            v_found = x24;
            v_age = 'n26: {             for x27 in rt::iter(&rt::method(&v_found, "groups", &[], &[])?)? {
            let v_g = x27;
            if !rt::truthy(&v_g) { continue; }
            break 'n26 v_g.clone();
            }
rt::k(K + 5 /*  */).clone() };
            if rt::truthy(&v_age) {
                let _ = rt::method(&v_ages, "add", &[rt::b(B::int, &[v_age.clone()], &[])?], &[])?;
            }
        }
    }
    if rt::eq(&V::int(rt::len(&v_ages)?), &V::Int(1)) {
        v_age = rt::method(&v_ages, "pop", &[], &[])?;
        if { let c28_0 = V::Int(1); let c28_1 = v_age.clone(); rt::lt(&c28_0, &c28_1)? && { let c28_2 = V::Int(120); rt::lt(&c28_1, &c28_2)? } } {
            return Ok(v_age.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_recent_age: rt::Sig = rt::Sig { name: "_the_recent_age", params: &["memory", "upto"], positional: 2, vararg: false, kwarg: false };

/// The one birthday the store holds with a day still to come, else None.
///
/// Two shapes, one reading. Somebody else's day is a person in `memory["others"]` with the age
/// and the day kept apart ("my sister turns 30 on saturday") or together in the birthday text
/// ("my daughters birthday is next month she turns 7"). The person's own is their own record, and
/// "im turning 40 next month" reaches it as a plan in their own words, with no figure filed
/// beside it, so the figure is read out of that plan.
pub fn _the_occasion(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_told = V::Undef;
    let mut v_last = V::Undef;
    let mut v_met = V::Undef;
    let mut v_one = V::Undef;
    let mut v_who = V::Undef;
    let mut v_age = V::Undef;
    let mut v_when = V::Undef;
    let mut v_birthday = V::Undef;
    let mut v_gap = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_plans = V::Undef;
    let mut v_said = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    v_told = rt::k(K + 5 /*  */).clone();
    'l31: for x29 in rt::iter(&rt::b(B::reversed, &[{ let o30 = rt::get(&v_memory, rt::k(K + 15 /* turns */))?; if rt::truthy(&o30) { o30 } else { V::list(vec![]) } }], &[])?)? {
        v_last = x29;
        if (rt::isa(&v_last, &[B::dict]) && rt::truthy(&rt::get(&v_last, rt::k(K + 25 /* user */))?)) {
            v_told = rt::str(&rt::get(&v_last, rt::k(K + 25 /* user */))?);
            break 'l31;
        }
    }
    v_met = V::list(vec![]);
    'l34: for x32 in rt::iter(&{ let o33 = rt::get(&v_memory, rt::k(K + 26 /* others */))?; if rt::truthy(&o33) { o33 } else { V::list(vec![]) } })? {
        v_one = x32;
        if (!rt::isa(&v_one, &[B::dict]) || rt::truthy(&rt::get(&v_one, rt::k(K + 27 /* pronoun */))?)) {
            continue 'l34;
        }
        v_who = { let o35 = rt::get(&v_one, rt::k(K + 22 /* who */))?; if rt::truthy(&o35) { o35 } else { self::_the_person(&[v_told.clone()])? } };
        if !rt::truthy(&v_who) {
            continue 'l34;
        }
        let p36_0 = rt::get(&v_one, rt::k(K + 28 /* age */))?;
        let p36_1 = self::_the_day(&[rt::get(&v_one, rt::k(K + 15 /* turns */))?])?;
        v_age = p36_0;
        v_when = p36_1;
        if !rt::truthy(&v_when) {
            v_birthday = rt::str(&{ let o37 = rt::get(&v_one, rt::k(K + 29 /* birthday */))?; if rt::truthy(&o37) { o37 } else { rt::k(K + 5 /*  */).clone() } });
            v_when = self::_the_day(&[v_birthday.clone()])?;
            if rt::truthy(&v_when) {
                v_age = self::_the_age(&[v_birthday.clone()])?;
            }
        }
        if !rt::truthy(&v_when) {
            continue 'l34;
        }
        if (rt::isa(&v_age, &[B::bool]) || !rt::isa(&v_age, &[B::int]) || !{ let c38_0 = V::Int(1); let c38_1 = v_age.clone(); rt::lt(&c38_0, &c38_1)? && { let c38_2 = V::Int(120); rt::lt(&c38_1, &c38_2)? } }) {
            v_age = V::None;
        }
        v_gap = self::_said_how_long_ago(&[v_memory.clone(), v_who.clone(), rt::default(n::G__said_how_long_ago, 2)])?;
        if (!rt::is_none(&v_gap) && rt::gt(&v_gap, &rt::g(n::G__STILL_TALKING_ABOUT))?) {
            continue 'l34;
        }
        let _ = rt::method(&v_met, "append", &[V::tuple(vec![rt::k(K + 30 /* another */).clone(), v_who.clone(), v_age.clone(), v_when.clone()])], &[])?;
    }
    v_mine = if rt::isa(&rt::get(&v_memory, rt::k(K + 25 /* user */))?, &[B::dict]) { rt::get(&v_memory, rt::k(K + 25 /* user */))? } else { V::dict(rt::Dict::default()) };
    if (!rt::truthy(&v_met) && rt::truthy(&v_mine)) {
        v_plans = if rt::isa(&rt::get(&v_mine, rt::k(K + 31 /* plans */))?, &[B::list]) { rt::get(&v_mine, rt::k(K + 31 /* plans */))? } else { V::list(vec![]) };
        v_said = { let o41 = rt::join(rt::k(K + 7 /*   */), { let mut l42: Vec<V> = Vec::new();
        for x43 in rt::iter(&rt::slice(&v_plans, &V::Int(-1), &V::None, &V::None)?)? {
        let v_p = x43;
        l42.push(rt::str(&v_p));
        }
l42 })?; if rt::truthy(&o41) { o41 } else { rt::str(&{ let o40 = rt::get(&v_mine, rt::k(K + 32 /* plan */))?; if rt::truthy(&o40) { o40 } else { rt::k(K + 5 /*  */).clone() } }) } };
        v_when = if rt::truthy(&rt::method(&rt::g(n::G__BIRTHDAY_IN_PLAN), "search", &[v_said.clone()], &[])?) { self::_the_day(&[v_said.clone()])? } else { rt::k(K + 5 /*  */).clone() };
        v_who = if rt::truthy(&v_when) { self::_the_person(&[rt::add(&rt::add(&v_said, rt::k(K + 7 /*   */))?, &v_told)?])? } else { V::None };
        if (rt::truthy(&v_when) && rt::eq_str(&v_who, "")) {
            return Ok(V::None);
        }
        if rt::truthy(&v_when) {
            v_age = rt::get(&v_mine, rt::k(K + 28 /* age */))?;
            if (rt::isa(&v_age, &[B::bool]) || !rt::isa(&v_age, &[B::int]) || !{ let c44_0 = V::Int(1); let c44_1 = v_age.clone(); rt::lt(&c44_0, &c44_1)? && { let c44_2 = V::Int(120); rt::lt(&c44_1, &c44_2)? } }) {
                v_age = { let o45 = self::_the_age(&[v_said.clone()])?; if rt::truthy(&o45) { o45 } else { self::_the_recent_age(&[v_memory.clone(), V::Int(6)])? } };
            }
            v_gap = self::_said_how_long_ago(&[v_memory.clone(), V::None, rt::g(n::G__BIRTHDAY_IN_PLAN)])?;
            if (rt::is_none(&v_gap) || rt::le(&v_gap, &rt::g(n::G__STILL_TALKING_ABOUT))?) {
                let _ = rt::method(&v_met, "append", &[V::tuple(vec![rt::k(K + 33 /* you */).clone(), { let o46 = v_who.clone(); if rt::truthy(&o46) { o46 } else { V::None } }, v_age.clone(), v_when.clone()])], &[])?;
            }
        }
    }
    return Ok(if rt::eq(&V::int(rt::len(&v_met)?), &V::Int(1)) { rt::index(&v_met, &V::Int(0))? } else { V::None });
}
static SIG__the_occasion: rt::Sig = rt::Sig { name: "_the_occasion", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// A day word said back: "on saturday" reads as a day and not as a stray lower case word.
pub fn _cap(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_match = a[0].clone();
    return Ok(rt::add(&rt::method(&rt::slice(&rt::method(&v_match, "group", &[V::Int(0)], &[])?, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&rt::method(&v_match, "group", &[V::Int(0)], &[])?, &V::Int(1), &V::None, &V::None)?)?);
}
static SIG__cap: rt::Sig = rt::Sig { name: "_cap", params: &["match"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks for a plan for the thing in hand and names nothing else.
///
/// A follow-up leans on the turn before it, so "i want to plan something" carries no subject of
/// its own and the store is the only place the subject can come from. The subject words are
/// looked for only on the line itself: a word the earlier turn used ("my sister turns 30 on
/// saturday") is what the store already made of it.
pub fn _reads_as_a_plan_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_subject = V::Undef;
    v_said = rt::method(rt::k(K + 7 /*   */), "join", &[rt::split(&rt::lower(&{ let o47 = v_said.clone(); if rt::truthy(&o47) { o47 } else { rt::k(K + 5 /*  */).clone() } })?)?], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    v_words = rt::split(&rt::method(&rt::method(&rt::method(&v_said, "replace", &[rt::k(K + 34 /* ? */).clone(), rt::k(K + 7 /*   */).clone()], &[])?, "replace", &[rt::k(K + 35 /* ! */).clone(), rt::k(K + 7 /*   */).clone()], &[])?, "replace", &[rt::k(K + 36 /* . */).clone(), rt::k(K + 7 /*   */).clone()], &[])?)?;
    if rt::gt(&V::int(rt::len(&v_words)?), &V::Int(10))? {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&rt::method(&rt::g(n::G__ASKS_FOR_A_PLAN), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__NOT_A_PLAN_ASK), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_subject = rt::method(&rt::g(n::G__OWN_SUBJECT), "findall", &[v_said.clone()], &[])?;
    if rt::truthy(&v_subject) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__ANOTHER_PERSON), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__reads_as_a_plan_ask: rt::Sig = rt::Sig { name: "_reads_as_a_plan_ask", params: &["said", "memory"], positional: 2, vararg: false, kwarg: false };

/// The hook a module declares (`TAKES_AS_IT_COMES`): this line is the plan for the day on file.
///
/// Nothing in the entries knows whose birthday is in the store, so the card that answers a plan
/// ask in general plans a plain Saturday - "pick two things and put them in the diary by Friday"
/// - and the day the person named is lost. Said only on the lines `reply_for` answers, so every
/// other line this module proposes on is settled by the ordinary rules.
pub fn takes_as_it_comes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    return Ok(V::Bool(!rt::is_none(&self::reply_for(&[v_text.clone(), v_memory.clone()])?)));
}
static SIG_takes_as_it_comes: rt::Sig = rt::Sig { name: "takes_as_it_comes", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// A plan for the birthday the store holds, or None for every other line.
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_occasion = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_who = V::Undef;
    let mut v_age = V::Undef;
    let mut v_when = V::Undef;
    let mut v_whose = V::Undef;
    let mut v_day = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_seed = V::Undef;
    let mut v_line = V::Undef;
    v_occasion = self::_the_occasion(&[v_memory.clone()])?;
    if rt::is_none(&v_occasion) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::_reads_as_a_plan_ask(&[v_text.clone(), v_memory.clone()])?) {
        return Ok(V::None);
    }
    let w48 = v_occasion.clone();
    let u48 = rt::unpack(&w48, 4)?;
    v_kind = u48[0].clone();
    v_who = u48[1].clone();
    v_age = u48[2].clone();
    v_when = u48[3].clone();
    if rt::eq_str(&v_kind, "you") {
        v_whose = if rt::truthy(&v_who) { self::_whose(&[v_who.clone()])? } else { rt::k(K + 37 /* your */).clone() };
    } else {
        v_whose = self::_whose(&[v_who.clone()])?;
        if !rt::truthy(&v_whose) {
            return Ok(V::None);
        }
    }
    v_day = rt::join(rt::k(K + 7 /*   */), { let mut l49: Vec<V> = Vec::new();
    for x50 in rt::iter(&V::tuple(vec![v_whose.clone(), if rt::truthy(&v_age) { self::_ordinal(&[v_age.clone()])? } else { rt::k(K + 29 /* birthday */).clone() }, v_when.clone()]))? {
    let v_part = x50;
    if !rt::truthy(&v_part) { continue; }
    l49.push(v_part.clone());
    }
l49 })?;
    if (!rt::is_none(&v_age) && rt::lt(&v_age, &V::Int(16))?) {
        v_pool = rt::g(n::G_CHILD_PLANS);
    } else {
        if rt::truthy(&rt::method(&rt::g(n::G__SOON), "search", &[v_when.clone()], &[])?) {
            v_pool = rt::g(n::G_SOON_PLANS);
        } else {
            v_pool = rt::g(n::G_PLANS);
        }
    }
    v_turns = if rt::isa(&rt::get(&v_memory, rt::k(K + 15 /* turns */))?, &[B::list]) { rt::get(&v_memory, rt::k(K + 15 /* turns */))? } else { V::list(vec![]) };
    v_seed = rt::add(&rt::mul(&V::int(rt::len(&v_turns)?), &V::Int(7919))?, &rt::b(B::sum, &[rt::generator({ let mut l51: Vec<V> = Vec::new();
    for x52 in rt::iter(&rt::method(rt::k(K + 7 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o53 = v_text.clone(); if rt::truthy(&o53) { o53 } else { rt::k(K + 5 /*  */).clone() } }))?)?], &[])?)? {
    let v_c = x52;
    l51.push(rt::b(B::ord, &[v_c.clone()], &[])?);
    }
l51 })], &[])?)?;
    v_line = rt::method(&rt::b(B::random_Random, &[v_seed.clone()], &[])?, "choice", &[v_pool.clone()], &[])?;
    return Ok(rt::method(&v_line, "replace", &[rt::k(K + 38 /* {day} */).clone(), v_day.clone()], &[])?);
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G__DAY_TO_COME, rt::pattern(rt::k(K + 39), &V::Int(0))?);
    rt::gset(n::G__ASKS_FOR_A_PLAN, rt::pattern(rt::k(K + 40), &V::Int(0))?);
    rt::gset(n::G__OWN_SUBJECT, rt::pattern(rt::k(K + 41), &V::Int(0))?);
    rt::gset(n::G__NOT_A_PLAN_ASK, rt::pattern(rt::k(K + 42), &V::Int(0))?);
    rt::gset(n::G_PLANS, rt::k(K + 43).clone());
    rt::gset(n::G_CHILD_PLANS, rt::k(K + 44).clone());
    rt::gset(n::G__SOON, rt::pattern(rt::k(K + 45), &V::Int(0))?);
    rt::gset(n::G_SOON_PLANS, rt::k(K + 46).clone());
    rt::gset(n::G__ordinal, rt::def(&SIG__ordinal, vec![], self::_ordinal));
    rt::gset(n::G__whose, rt::def(&SIG__whose, vec![], self::_whose));
    rt::gset(n::G__A_MONTH_ON_ITS_OWN, rt::pattern(rt::k(K + 47), &V::Int(0))?);
    rt::gset(n::G__BIRTHDAY_IN_PLAN, rt::pattern(rt::k(K + 48), &V::Int(0))?);
    rt::gset(n::G__TURNS_AGE, rt::pattern(rt::k(K + 49), &V::Int(0))?);
    rt::gset(n::G__the_day, rt::def(&SIG__the_day, vec![], self::_the_day));
    rt::gset(n::G__the_age, rt::def(&SIG__the_age, vec![], self::_the_age));
    rt::gset(n::G__STILL_TALKING_ABOUT, V::Int(6));
    rt::gset(n::G__said_how_long_ago, rt::def(&SIG__said_how_long_ago, vec![V::Undef, V::None, rt::k(K + 5 /*  */).clone()], self::_said_how_long_ago));
    rt::gset(n::G_RELATIONS, rt::b(B::frozenset, &[rt::k(K + 50).clone()], &[])?);
    rt::gset(n::G__SPOKEN_FOR, rt::k(K + 51).clone());
    rt::gset(n::G__MINE_BEFORE_THE_DAY, rt::pattern(rt::k(K + 52), &V::Int(0))?);
    rt::gset(n::G__A_POSSESSIVE_BEFORE_THE_DAY, rt::pattern(rt::k(K + 53), &V::Int(0))?);
    rt::gset(n::G__A_NAME_BEFORE_THE_DAY, rt::pattern(rt::k(K + 54), &V::Int(0))?);
    rt::gset(n::G__SOMEONE_ELSES_DAY, rt::pattern(rt::k(K + 55 /* \\b(?:his|her|their|its)\\s+(?:birthday|bday)\\b */), &V::Int(0))?);
    rt::gset(n::G__the_person, rt::def(&SIG__the_person, vec![], self::_the_person));
    rt::gset(n::G__the_recent_age, rt::def(&SIG__the_recent_age, vec![V::Undef, V::Int(6)], self::_the_recent_age));
    rt::gset(n::G__the_occasion, rt::def(&SIG__the_occasion, vec![], self::_the_occasion));
    rt::gset(n::G__cap, rt::def(&SIG__cap, vec![], self::_cap));
    rt::gset(n::G__DAY_SAID, rt::pattern(rt::k(K + 56), &V::Int(0))?);
    rt::gset(n::G__ANOTHER_PERSON, rt::pattern(rt::k(K + 57), &V::Int(0))?);
    rt::gset(n::G__reads_as_a_plan_ask, rt::def(&SIG__reads_as_a_plan_ask, vec![], self::_reads_as_a_plan_ask));
    rt::gset(n::G_takes_as_it_comes, rt::def(&SIG_takes_as_it_comes, vec![], self::takes_as_it_comes));
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![], self::reply_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
