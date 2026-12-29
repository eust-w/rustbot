//! Generated from `bot/modules/trip_date_said_again.py` by tools/py2rs.py.
//!
//! A trip already on record, said again with the month they now mean.
//!
//!     im going to spain in june
//!     actually we fly in september        ->  Got it - you're going to Spain in September.
//!     when do we fly                      ->  In September.
//!
//! It also reads the version with the reason for the change after it, which names the date with no
//! going verb at all: "im going to lisbon in may" / "actually its june now, my sister moved her
//! holiday" is the same move, said the way people say it when they explain themselves.
//!
//! The line names how they travel rather than the date alone, so the words are unremarkable - a
//! trip being told sounds the same. Only the store can tell the two apart, because a date is a
//! correction just when there is a trip for it to move: with no plan on record the same line is a
//! trip being told, and a birthday, a dentist appointment or a fear of flying in the same chat is
//! not the trip the line is about.
//!
//! The store's own reader cannot be extended for it (its file is at the world's size limit), so the
//! date is read here, by bot/memory/facts.py, and handed to the store's correction path - which owns
//! the plan, the acknowledgement and the fact log. This module only decides that the line is a
//! correction of the trip on record.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 503;
const K: u32 = 73347;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 39057;
    pub const G_extract: u32 = 39058;
    pub const G_trips: u32 = 39059;
    pub const G_memory_store: u32 = 39060;
    pub const G_PRIORITY: u32 = 39061;
    pub const G_A_DATE_SAID_NOW: u32 = 39062;
    pub const G_A_MARKER_SAID: u32 = 39063;
    pub const G__a_date_said_now: u32 = 39064;
    pub const G__the_first_clause: u32 = 39065;
    pub const G__the_trip_it_moves: u32 = 39066;
    pub const G__the_month_taken_back: u32 = 39067;
    pub const G__a_dated_fact_beside_it: u32 = 39068;
    pub const G_observe: u32 = 39069;
}


/// The date a line moves the trip to when it says the reason in the same breath, or "".
///
/// A question moves nothing ("is it june now?"), and the value has to read as a date once it is
/// read - "actually its done now" and "sorry its broken now" name no date. The words in front are
/// the ones the trip readers take, so the two spellings of the same move cannot drift apart.
pub fn _a_date_said_now(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_found = V::Undef;
    let mut v_group = V::Undef;
    v_line = rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } });
    if rt::contains(&v_line, rt::k(K + 1 /* ? */))? {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_found = rt::method(&rt::g(n::G_A_DATE_SAID_NOW), "search", &[v_line.clone()], &[])?;
    if rt::is_none(&v_found) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_A_MARKER_SAID), "search", &[rt::slice(&v_line, &V::None, &rt::method(&v_found, "start", &[V::Int(1)], &[])?, &V::None)?], &[])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    'l3: for x2 in rt::iter(&rt::method(&v_found, "groups", &[], &[])?)? {
        v_group = x2;
        if (rt::truthy(&v_group) && rt::truthy(&crate::memory::facts::_a_date(&[v_group.clone()])?)) {
            return Ok(crate::memory::facts::_tidy(&[v_group.clone()])?);
        }
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__a_date_said_now: rt::Sig = rt::Sig { name: "_a_date_said_now", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The line up to its first comma, when that leaves a clause to read.
///
/// A change is often said first and explained after it: "actually we fly in september, my sister
/// moved her holiday". The trip reader finishes at the end of the line, so the explanation stopped
/// it - and the explanation is never the part that names the date.
pub fn _the_first_clause(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_head = V::Undef;
    v_head = rt::strip(&rt::index(&rt::method(&rt::str(&{ let o4 = v_text.clone(); if rt::truthy(&o4) { o4 } else { rt::k(K + 0 /*  */).clone() } }), "split", &[rt::k(K + 2 /* , */).clone()], &[])?, &V::Int(0))?)?;
    return Ok(if rt::ge(&V::int(rt::len(&rt::split(&v_head)?)?), &V::Int(2))? { v_head.clone() } else { rt::k(K + 0 /*  */).clone() });
}
static SIG__the_first_clause: rt::Sig = rt::Sig { name: "_the_first_clause", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The plan the date is about, or None when there is no trip for it to move.
///
/// A birthday or an appointment can be the newest plan in the store, so the trip on record has
/// to be the plan in hand as well: its own words have to be the ones the chat has up front.
pub fn _the_trip_it_moves(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_plan = V::Undef;
    let mut v_trip = V::Undef;
    let mut v_on_record = V::Undef;
    let mut v_said_before = V::Undef;
    v_plan = { let o5 = crate::memory::corrected::_stated_plan(&[v_memory.clone()])?; if rt::truthy(&o5) { o5 } else { rt::get(&rt::call(&rt::g(crate::modules::memory_store::n::G_user), &[v_memory.clone()], &[])?, rt::k(K + 3 /* plan */))? } };
    if (!rt::isa(&v_plan, &[B::str]) || !rt::truthy(&rt::strip(&v_plan)?)) {
        return Ok(V::None);
    }
    v_trip = crate::memory::trips::_the_trip_so_far(&[v_memory.clone()])?;
    if !rt::truthy(&v_trip) {
        return Ok(V::None);
    }
    v_on_record = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o6 = rt::get(&v_trip, rt::k(K + 3 /* plan */))?; if rt::truthy(&o6) { o6 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_on_record) {
        return Ok(V::None);
    }
    if rt::eq(&v_on_record, &rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&v_plan)?)?], &[])?) {
        return Ok(v_plan.clone());
    }
    v_said_before = V::list({ let mut l7: Vec<V> = Vec::new();
    for x8 in rt::iter(&{ let o9 = rt::get(&rt::call(&rt::g(crate::modules::memory_store::n::G_user), &[v_memory.clone()], &[])?, rt::k(K + 5 /* plans */))?; if rt::truthy(&o9) { o9 } else { V::list(vec![]) } })? {
    let v_one = x8;
    l7.push(rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o10 = v_one.clone(); if rt::truthy(&o10) { o10 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?);
    }
l7 });
    if rt::contains(&v_said_before, &v_on_record)? {
        return Ok(rt::get(&v_trip, rt::k(K + 3 /* plan */))?);
    }
    return Ok(V::None);
}
static SIG__the_trip_it_moves: rt::Sig = rt::Sig { name: "_the_trip_it_moves", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The month the trip on record says, when the store keeps a plan that says it.
///
/// The store's correction path reads a date before it reads a plan, and a birthday in the same
/// chat is a date of its own, so a bare month would be moved in the birthday and not in the
/// trip. Naming the month the trip says puts the reader on the plan that says it - and when no
/// plan says it, nothing is moved rather than the wrong date.
pub fn _the_month_taken_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_trip = V::Undef;
    let mut v_month = V::Undef;
    let mut v_said = V::Undef;
    v_trip = { let o12 = crate::memory::trips::_the_trip_so_far(&[v_memory.clone()])?; if rt::truthy(&o12) { o12 } else { V::dict(rt::Dict::default()) } };
    v_month = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o13 = rt::get(&v_trip, rt::k(K + 6 /* month */))?; if rt::truthy(&o13) { o13 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_month) {
        return Ok(V::None);
    }
    'l16: for x14 in rt::iter(&{ let o15 = rt::get(&rt::call(&rt::g(crate::modules::memory_store::n::G_user), &[v_memory.clone()], &[])?, rt::k(K + 5 /* plans */))?; if rt::truthy(&o15) { o15 } else { V::list(vec![]) } })? {
        v_said = x14;
        if rt::contains(&rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o17 = v_said.clone(); if rt::truthy(&o17) { o17 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?, &v_month)? {
            return Ok(v_month.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_month_taken_back: rt::Sig = rt::Sig { name: "_the_month_taken_back", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Whether someone else's dated fact - a birthday, an appointment - is in the store.
///
/// Such a fact is a date of its own, and the store reads a date before it reads a plan, so a bare
/// month can be moved in the birthday rather than in the trip. Only then does the month have to
/// be named.
pub fn _a_dated_fact_beside_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_other = V::Undef;
    'l20: for x18 in rt::iter(&{ let o19 = rt::get(&v_memory, rt::k(K + 7 /* others */))?; if rt::truthy(&o19) { o19 } else { V::list(vec![]) } })? {
        v_other = x18;
        if !rt::isa(&v_other, &[B::dict]) {
            continue 'l20;
        }
        if { let mut r21 = false;
        'g21: for x22 in rt::iter(rt::k(K + 8))? {
        let v_key = x22;
        if rt::truthy(&rt::get(&v_other, &v_key)?) { r21 = true; break 'g21; }
        }
r21 } {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_dated_fact_beside_it: rt::Sig = rt::Sig { name: "_a_dated_fact_beside_it", params: &["memory"], positional: 1, vararg: false, kwarg: false };

pub fn observe(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_moved = V::Undef;
    let mut v_taken_back = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    v_moved = { let o24 = crate::memory::facts::a_trip_date_put_right(&[v_text.clone()])?; if rt::truthy(&o24) { o24 } else { { let o23 = crate::memory::facts::a_trip_date_put_right(&[self::_the_first_clause(&[v_text.clone()])?])?; if rt::truthy(&o23) { o23 } else { self::_a_date_said_now(&[v_text.clone()])? } } } };
    if !rt::truthy(&v_moved) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::_the_trip_it_moves(&[v_memory.clone()])?) {
        return Ok(V::None);
    }
    v_taken_back = if rt::truthy(&self::_a_dated_fact_beside_it(&[v_memory.clone()])?) { self::_the_month_taken_back(&[v_memory.clone()])? } else { V::None };
    let _ = crate::memory::corrected::_apply_correction(&[v_memory.clone(), { let mut d25 = rt::Dict::default();
rt::dict_put(&mut d25, rt::k(K + 9 /* to */).clone(), v_moved.clone())?;
rt::dict_put(&mut d25, rt::k(K + 10 /* from */).clone(), v_taken_back.clone())?;
V::dict(d25) }, v_text.clone()])?;
    Ok(V::None)
}
static SIG_observe: rt::Sig = rt::Sig { name: "observe", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_extract, rt::import_from(crate::memory::ID, "facts")?);
    rt::gset(n::G_trips, rt::import_from(crate::memory::ID, "trips")?);
    rt::gset(n::G_memory_store, rt::import_from(crate::modules::ID, "memory_store")?);
    rt::gset(n::G_PRIORITY, V::Int(6900));
    rt::gset(n::G_A_DATE_SAID_NOW, rt::pattern(&rt::add(&rt::add(rt::k(K + 11), &rt::g_checked(crate::memory::facts::n::G_A_DATE_VALUE, "A_DATE_VALUE")?)?, rt::k(K + 12 /* \\s+now\\b */))?, &V::Int(2))?);
    rt::gset(n::G_A_MARKER_SAID, rt::pattern(rt::k(K + 13 /* \\b(?:no|nope|sorry|actually|oops|wait|ah|oh|hmm)\\b */), &V::Int(2))?);
    rt::gset(n::G__a_date_said_now, rt::def(&SIG__a_date_said_now, vec![], self::_a_date_said_now));
    rt::gset(n::G__the_first_clause, rt::def(&SIG__the_first_clause, vec![], self::_the_first_clause));
    rt::gset(n::G__the_trip_it_moves, rt::def(&SIG__the_trip_it_moves, vec![], self::_the_trip_it_moves));
    rt::gset(n::G__the_month_taken_back, rt::def(&SIG__the_month_taken_back, vec![], self::_the_month_taken_back));
    rt::gset(n::G__a_dated_fact_beside_it, rt::def(&SIG__a_dated_fact_beside_it, vec![], self::_a_dated_fact_beside_it));
    rt::gset(n::G_observe, rt::def(&SIG_observe, vec![], self::observe));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
