//! Generated from `bot/memory/onset.py` by tools/py2rs.py.
//!
//! When the thing we were just on began: "it started when i moved house".
//!
//! A person who has just described how they are often adds *when* it began, and the clause holds the
//! cause rather than a new subject:
//!
//!     i cant sleep
//!     it started when i moved house
//!
//! Read as a line of its own, `house` is a kind of music and `moved in` is a removals checklist, so
//! the bot answered a question about the wrong thing - the same failure `_filling_in_an_emergency`
//! prevents after a safety turn, in a shape every ordinary topic has.
//!
//! What is in here:
//!
//! - `reads_as_onset(line)` says whether the line is an onset statement, and what it says began it:
//!   a life event (`moved house`, `lost my job`, `had the baby`, `my dad died`, `we split up`,
//!   `money`) or only a length of time (`about a month ago`, `since christmas`).
//! - `reply(line, memory)` turns those into the short answer a friend would give: name the cause,
//!   say what it usually does to a person, and give the one thing worth doing about it.
//!
//! It stays out of the way of everything else. No onset frame, no reply. A cause it does not know
//! ("it started when i lifted a wardrobe") is left to the module that answers the pain itself, and a
//! body complaint in the line before it stands the whole reading down, because a move that hurt
//! someone's back is a lifting injury, not a life event that is keeping them awake.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 343;
const K: u32 = 59840;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 27275;
    pub const G_pick: u32 = 27276;
    pub const G_ONSET: u32 = 27277;
    pub const G_BODY: u32 = 27278;
    pub const G_THE_PERSON: u32 = 27279;
    pub const G_MOVED: u32 = 27280;
    pub const G_JOB_LOST: u32 = 27281;
    pub const G_BABY: u32 = 27282;
    pub const G_DIED: u32 = 27283;
    pub const G_SPLIT: u32 = 27284;
    pub const G_MONEY: u32 = 27285;
    pub const G_OTHER: u32 = 27286;
    pub const G_CAUSES: u32 = 27287;
    pub const G_NAMED: u32 = 27288;
    pub const G_NAMED_DAYS: u32 = 27289;
    pub const G_LENGTH: u32 = 27290;
    pub const G_BARE_UNIT: u32 = 27291;
    pub const G_NUMBER_WORDS: u32 = 27292;
    pub const G_MOVED_REPLIES: u32 = 27293;
    pub const G_JOB_REPLIES: u32 = 27294;
    pub const G_BABY_REPLIES: u32 = 27295;
    pub const G_DIED_REPLIES: u32 = 27296;
    pub const G_SPLIT_REPLIES: u32 = 27297;
    pub const G_MONEY_REPLIES: u32 = 27298;
    pub const G_OTHER_REPLIES: u32 = 27299;
    pub const G_BODY_REPLIES: u32 = 27300;
    pub const G_LENGTH_REPLIES: u32 = 27301;
    pub const G_BY_CAUSE: u32 = 27302;
    pub const G_LEAVE_IT: u32 = 27303;
    pub const G_LONG_ENOUGH: u32 = 27304;
    pub const G_UNIT_DAYS: u32 = 27305;
    pub const G__clean: u32 = 27306;
    pub const G__pattern: u32 = 27307;
    pub const G__days: u32 = 27308;
    pub const G__clause: u32 = 27309;
    pub const G_reads_as_onset: u32 = 27310;
    pub const G__body_before: u32 = 27311;
    pub const G__the_person_before: u32 = 27312;
    pub const G__answered_before: u32 = 27313;
    pub const G_reply: u32 = 27314;
}


pub fn _clean(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    return Ok(rt::strip(&rt::lower(&rt::str(&{ let o1 = v_line.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } }))?)?);
}
static SIG__clean: rt::Sig = rt::Sig { name: "_clean", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The regex itself: the tables above are written as one-item tuples, like the other readers.
pub fn _pattern(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_found = a[0].clone();
    return Ok(if rt::isa(&v_found, &[B::tuple, B::list]) { rt::index(&v_found, &V::Int(0))? } else { v_found.clone() });
}
static SIG__pattern: rt::Sig = rt::Sig { name: "_pattern", params: &["found"], positional: 1, vararg: false, kwarg: false };

/// How long, in days, the length in the line is worth.
pub fn _days(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_match = a[0].clone();
    let mut v_word = V::Undef;
    let mut v_count = V::Undef;
    v_word = rt::b(B::re_sub, &[rt::k(K + 1 /* \\s+ */).clone(), rt::k(K + 2 /*   */).clone(), rt::strip(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?], &[])?;
    v_count = rt::get(&rt::g(n::G_NUMBER_WORDS), &v_word)?;
    if rt::is_none(&v_count) {
        let r2: Result<(), rt::Exc> = 't2: {
            v_count = rt::tr!('t2, rt::b(B::int, &[v_word.clone()], &[]));
            Ok(())
        };
        if let Err(e2) = r2 {
            if e2.is(&[rt::Kind::TypeError, rt::Kind::ValueError]) {
                return Ok(V::None);
            } else
            {
            return Err(e2);
            }
        }
    }
    return Ok(rt::mul(&v_count, &rt::method(&rt::g(n::G_UNIT_DAYS), "get", &[rt::method(&v_match, "group", &[V::Int(2)], &[])?, V::Int(1)], &[])?)?);
}
static SIG__days: rt::Sig = rt::Sig { name: "_days", params: &["match"], positional: 1, vararg: false, kwarg: false };

/// The words after the verb of beginning, or "" when the line has no onset frame.
pub fn _clause(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_found = V::Undef;
    v_found = rt::method(&rt::g(n::G_ONSET), "search", &[v_line.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(rt::method(&rt::slice(&v_line, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?, "strip", &[rt::k(K + 3 /*  .,!;:- */).clone()], &[])?);
}
static SIG__clause: rt::Sig = rt::Sig { name: "_clause", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// ("move"|"job"|"baby"|"died"|"split"|"money"|"time"|"other", days or None) or None.
///
/// None is the answer for every line that is not an onset statement.
pub fn reads_as_onset(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_clean = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_found = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_length = V::Undef;
    let mut v_name = V::Undef;
    let mut v_pattern = V::Undef;
    v_clean = self::_clean(&[v_line.clone()])?;
    if (!rt::truthy(&v_clean) || rt::contains(&v_clean, rt::k(K + 4 /* ? */))?) {
        return Ok(V::None);
    }
    v_clause = self::_clause(&[v_clean.clone()])?;
    if !rt::truthy(&v_clause) {
        return Ok(V::None);
    }
    v_found = rt::method(&rt::g(n::G_ONSET), "search", &[v_clean.clone()], &[])?;
    if (!rt::is_none(&v_found) && rt::eq(&rt::method(&v_found, "end", &[], &[])?, &rt::method(&v_found, "start", &[], &[])?)) {
        v_unit = rt::method(&rt::g(n::G_BARE_UNIT), "match", &[v_clause.clone()], &[])?;
        if rt::truthy(&v_unit) {
            return Ok(V::tuple(vec![rt::k(K + 5 /* time */).clone(), rt::method(&rt::g(n::G_UNIT_DAYS), "get", &[rt::method(&v_unit, "group", &[V::Int(1)], &[])?, V::Int(1)], &[])?]));
        }
        v_length = rt::method(&rt::g(n::G_LENGTH), "search", &[v_clause.clone()], &[])?;
        if (rt::truthy(&v_length) && !rt::is_none(&self::_days(&[v_length.clone()])?)) {
            return Ok(V::tuple(vec![rt::k(K + 5 /* time */).clone(), self::_days(&[v_length.clone()])?]));
        }
        return Ok(V::None);
    }
    'l4: for x3 in rt::iter(&rt::g(n::G_CAUSES))? {
        let w5 = x3;
        let u5 = rt::unpack(&w5, 2)?;
        v_name = u5[0].clone();
        v_pattern = u5[1].clone();
        if rt::truthy(&rt::b(B::re_search, &[self::_pattern(&[v_pattern.clone()])?, v_clause.clone()], &[])?) {
            return Ok(V::tuple(vec![v_name.clone(), V::None]));
        }
    }
    if rt::truthy(&rt::b(B::re_search, &[self::_pattern(&[rt::g(n::G_NAMED)])?, v_clean.clone()], &[])?) {
        return Ok(V::tuple(vec![rt::k(K + 5 /* time */).clone(), rt::g(n::G_NAMED_DAYS)]));
    }
    v_unit = rt::method(&rt::g(n::G_BARE_UNIT), "match", &[v_clause.clone()], &[])?;
    if rt::truthy(&v_unit) {
        return Ok(V::tuple(vec![rt::k(K + 5 /* time */).clone(), rt::method(&rt::g(n::G_UNIT_DAYS), "get", &[rt::method(&v_unit, "group", &[V::Int(1)], &[])?, V::Int(1)], &[])?]));
    }
    v_length = rt::method(&rt::g(n::G_LENGTH), "search", &[v_clause.clone()], &[])?;
    if (rt::truthy(&v_length) && !rt::is_none(&self::_days(&[v_length.clone()])?)) {
        return Ok(V::tuple(vec![rt::k(K + 5 /* time */).clone(), self::_days(&[v_length.clone()])?]));
    }
    return Ok(V::None);
}
static SIG_reads_as_onset: rt::Sig = rt::Sig { name: "reads_as_onset", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the line before this one was about a body, not a life.
pub fn _body_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_said = V::Undef;
    let r6: Result<(), rt::Exc> = 't6: {
        v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::tr!('t6, rt::get(&v_memory, rt::k(K + 6 /* turns */))) } else { V::None };
        Ok(())
    };
    if let Err(e6) = r6 {
        if e6.is(&[rt::Kind::AttributeError]) {
            return Ok(V::Bool(false));
        } else
        {
        return Err(e6);
        }
    }
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(V::Bool(false));
    }
    v_said = self::_clean(&[rt::get(&{ let o8 = rt::index(&v_turns, &V::Int(-1))?; if rt::truthy(&o8) { o8 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* user */))?])?;
    return Ok(V::Bool(rt::truthy(&rt::b(B::re_search, &[self::_pattern(&[rt::g(n::G_BODY)])?, v_said.clone()], &[])?)));
}
static SIG__body_before: rt::Sig = rt::Sig { name: "_body_before", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the line before this one was about the person themselves, not about a thing.
pub fn _the_person_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_said = V::Undef;
    let r9: Result<(), rt::Exc> = 't9: {
        v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::tr!('t9, rt::get(&v_memory, rt::k(K + 6 /* turns */))) } else { V::None };
        Ok(())
    };
    if let Err(e9) = r9 {
        if e9.is(&[rt::Kind::AttributeError]) {
            return Ok(V::Bool(false));
        } else
        {
        return Err(e9);
        }
    }
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(V::Bool(false));
    }
    v_said = self::_clean(&[rt::get(&{ let o11 = rt::index(&v_turns, &V::Int(-1))?; if rt::truthy(&o11) { o11 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* user */))?])?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&rt::b(B::re_search, &[self::_pattern(&[rt::g(n::G_BODY)])?, v_said.clone()], &[])?) || rt::truthy(&rt::b(B::re_search, &[self::_pattern(&[rt::g(n::G_THE_PERSON)])?, v_said.clone()], &[])?))));
}
static SIG__the_person_before: rt::Sig = rt::Sig { name: "_the_person_before", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the bot has just answered something: a card, not a nod.
pub fn _answered_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_said = V::Undef;
    let r12: Result<(), rt::Exc> = 't12: {
        v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::tr!('t12, rt::get(&v_memory, rt::k(K + 6 /* turns */))) } else { V::None };
        Ok(())
    };
    if let Err(e12) = r12 {
        if e12.is(&[rt::Kind::AttributeError]) {
            return Ok(V::Bool(false));
        } else
        {
        return Err(e12);
        }
    }
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(V::Bool(false));
    }
    v_said = rt::str(&{ let o13 = rt::get(&{ let o15 = rt::index(&v_turns, &V::Int(-1))?; if rt::truthy(&o15) { o15 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* bot */))?; if rt::truthy(&o13) { o13 } else { rt::k(K + 0 /*  */).clone() } });
    return Ok(V::Bool(rt::ge(&V::int(rt::len(&rt::strip(&v_said)?)?), &V::Int(60))?));
}
static SIG__answered_before: rt::Sig = rt::Sig { name: "_answered_before", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The answer to an onset statement about the thing just discussed, or None to pass.
pub fn reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_reading = V::Undef;
    let mut v_cause = V::Undef;
    let mut v_days = V::Undef;
    let mut v_pool = V::Undef;
    v_reading = self::reads_as_onset(&[v_line.clone()])?;
    if rt::is_none(&v_reading) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::_answered_before(&[v_memory.clone()])?) {
        return Ok(V::None);
    }
    let w16 = v_reading.clone();
    let u16 = rt::unpack(&w16, 2)?;
    v_cause = u16[0].clone();
    v_days = u16[1].clone();
    if rt::contains(&rt::g(n::G_LEAVE_IT), &v_cause)? {
        return Ok(V::None);
    }
    if rt::truthy(&self::_body_before(&[v_memory.clone()])?) {
        return Ok(if !rt::eq_str(&v_cause, "time") { crate::compose::pick(&[rt::g(n::G_BODY_REPLIES), v_memory.clone(), v_line.clone()])? } else { V::None });
    }
    if rt::eq_str(&v_cause, "time") {
        if (rt::is_none(&v_days) || rt::lt(&v_days, &rt::g(n::G_LONG_ENOUGH))?) {
            return Ok(V::None);
        }
        if !(rt::truthy(&self::_body_before(&[v_memory.clone()])?) || rt::truthy(&self::_the_person_before(&[v_memory.clone()])?)) {
            return Ok(V::None);
        }
        return Ok(crate::compose::pick(&[rt::g(n::G_LENGTH_REPLIES), v_memory.clone(), v_line.clone()])?);
    }
    v_pool = { let o17 = rt::get(&rt::g(n::G_BY_CAUSE), &v_cause)?; if rt::truthy(&o17) { o17 } else { rt::g(n::G_OTHER_REPLIES) } };
    return Ok(crate::compose::pick(&[v_pool.clone(), v_memory.clone(), v_line.clone()])?);
}
static SIG_reply: rt::Sig = rt::Sig { name: "reply", params: &["line", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_ONSET, rt::pattern(rt::k(K + 9), &V::Int(0))?);
    rt::gset(n::G_BODY, rt::k(K + 10).clone());
    rt::gset(n::G_THE_PERSON, rt::k(K + 11).clone());
    rt::gset(n::G_MOVED, rt::k(K + 12).clone());
    rt::gset(n::G_JOB_LOST, rt::k(K + 13).clone());
    rt::gset(n::G_BABY, rt::k(K + 14).clone());
    rt::gset(n::G_DIED, rt::k(K + 15).clone());
    rt::gset(n::G_SPLIT, rt::k(K + 16).clone());
    rt::gset(n::G_MONEY, rt::k(K + 17).clone());
    rt::gset(n::G_OTHER, rt::k(K + 18).clone());
    rt::gset(n::G_CAUSES, V::tuple(vec![V::tuple(vec![rt::k(K + 19 /* move */).clone(), rt::g_checked(n::G_MOVED, "MOVED")?]), V::tuple(vec![rt::k(K + 20 /* job */).clone(), rt::g_checked(n::G_JOB_LOST, "JOB_LOST")?]), V::tuple(vec![rt::k(K + 21 /* baby */).clone(), rt::g_checked(n::G_BABY, "BABY")?]), V::tuple(vec![rt::k(K + 22 /* died */).clone(), rt::g_checked(n::G_DIED, "DIED")?]), V::tuple(vec![rt::k(K + 23 /* split */).clone(), rt::g_checked(n::G_SPLIT, "SPLIT")?]), V::tuple(vec![rt::k(K + 24 /* money */).clone(), rt::g_checked(n::G_MONEY, "MONEY")?]), V::tuple(vec![rt::k(K + 25 /* other */).clone(), rt::g_checked(n::G_OTHER, "OTHER")?])]));
    rt::gset(n::G_NAMED, rt::k(K + 26).clone());
    rt::gset(n::G_NAMED_DAYS, V::Int(30));
    rt::gset(n::G_LENGTH, rt::pattern(rt::k(K + 27), &V::Int(0))?);
    rt::gset(n::G_BARE_UNIT, rt::pattern(rt::k(K + 28 /* ^(day|days|week|weeks|month|months|year|years)\\b */), &V::Int(0))?);
    rt::gset(n::G_NUMBER_WORDS, rt::k(K + 29).clone());
    rt::gset(n::G_MOVED_REPLIES, rt::k(K + 30).clone());
    rt::gset(n::G_JOB_REPLIES, rt::k(K + 31).clone());
    rt::gset(n::G_BABY_REPLIES, rt::k(K + 32).clone());
    rt::gset(n::G_DIED_REPLIES, rt::k(K + 33).clone());
    rt::gset(n::G_SPLIT_REPLIES, rt::k(K + 34).clone());
    rt::gset(n::G_MONEY_REPLIES, rt::k(K + 35).clone());
    rt::gset(n::G_OTHER_REPLIES, rt::k(K + 36).clone());
    rt::gset(n::G_BODY_REPLIES, rt::k(K + 37).clone());
    rt::gset(n::G_LENGTH_REPLIES, rt::k(K + 38).clone());
    rt::gset(n::G_BY_CAUSE, { let mut d18 = rt::Dict::default();
rt::dict_put(&mut d18, rt::k(K + 19 /* move */).clone(), rt::g_checked(n::G_MOVED_REPLIES, "MOVED_REPLIES")?)?;
rt::dict_put(&mut d18, rt::k(K + 23 /* split */).clone(), rt::g_checked(n::G_SPLIT_REPLIES, "SPLIT_REPLIES")?)?;
rt::dict_put(&mut d18, rt::k(K + 24 /* money */).clone(), rt::g_checked(n::G_MONEY_REPLIES, "MONEY_REPLIES")?)?;
V::dict(d18) });
    rt::gset(n::G_LEAVE_IT, rt::k(K + 39).clone());
    rt::gset(n::G_LONG_ENOUGH, V::Int(14));
    rt::gset(n::G_UNIT_DAYS, rt::k(K + 40).clone());
    rt::gset(n::G__clean, rt::def(&SIG__clean, vec![], self::_clean));
    rt::gset(n::G__pattern, rt::def(&SIG__pattern, vec![], self::_pattern));
    rt::gset(n::G__days, rt::def(&SIG__days, vec![], self::_days));
    rt::gset(n::G__clause, rt::def(&SIG__clause, vec![], self::_clause));
    rt::gset(n::G_reads_as_onset, rt::def(&SIG_reads_as_onset, vec![], self::reads_as_onset));
    rt::gset(n::G__body_before, rt::def(&SIG__body_before, vec![], self::_body_before));
    rt::gset(n::G__the_person_before, rt::def(&SIG__the_person_before, vec![], self::_the_person_before));
    rt::gset(n::G__answered_before, rt::def(&SIG__answered_before, vec![], self::_answered_before));
    rt::gset(n::G_reply, rt::def(&SIG_reply, vec![], self::reply));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
