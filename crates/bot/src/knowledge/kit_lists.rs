//! Generated from `bot/knowledge/kit_lists.py` by tools/py2rs.py.
//!
//! The kit for a small plan: a picnic, a gym bag, a spa day, an interview, a barbecue, a day at
//! the beach, an exam, a cold, a race, a hospital bag, a driving test and a swim.
//!
//! "What do i need for a picnic", "what should i take to a barbecue" and the like are the commonest
//! of the everyday kit questions, and 42 of the 103 deck turns that ask what somebody needs for a
//! thing were answered with a shrug (answers, #answers 16). Each row is keyed by the plan and asks
//! for a need word, so "how do i cook on a barbecue" keeps its own answer.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 206;
const K: u32 = 33571;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 17467;
    pub const G_entry: u32 = 17468;
    pub const G_ANSWERS: u32 = 17469;
    pub const G__NEEDS: u32 = 17470;
    pub const G__A_TRIP_OF_SOME_LENGTH: u32 = 17471;
    pub const G__a_trip_of_some_length: u32 = 17472;
    pub const G__asks_for_the_kit: u32 = 17473;
    pub const G__a_trip_said_before: u32 = 17474;
    pub const G__the_day_at_the_beach: u32 = 17475;
    pub const G_ENTRIES: u32 = 17476;
}


/// True when the line is about a stay of some days rather than one occasion.
pub fn _a_trip_of_some_length(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::str(&{ let o4 = rt::get(&{ let o6 = v_understood.clone(); if rt::truthy(&o6) { o6 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o4) { o4 } else { { let o1 = rt::get(&{ let o3 = v_understood.clone(); if rt::truthy(&o3) { o3 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* clean */))?; if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } } } });
    if !rt::truthy(&v_said) {
        v_said = rt::join(rt::k(K + 3 /*   */), { let mut l7: Vec<V> = Vec::new();
        for x8 in rt::iter(&{ let o9 = rt::get(&{ let o11 = v_understood.clone(); if rt::truthy(&o11) { o11 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* words */))?; if rt::truthy(&o9) { o9 } else { rt::k(K + 4).clone() } })? {
        let v_word = x8;
        l7.push(rt::str(&v_word));
        }
l7 })?;
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__A_TRIP_OF_SOME_LENGTH), "search", &[v_said.clone()], &[])?)));
}
static SIG__a_trip_of_some_length: rt::Sig = rt::Sig { name: "_a_trip_of_some_length", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line is asking what to have with them, for one occasion and not a trip.
pub fn _asks_for_the_kit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::b(B::set, &[{ let o12 = rt::get(&{ let o14 = v_understood.clone(); if rt::truthy(&o14) { o14 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* words */))?; if rt::truthy(&o12) { o12 } else { rt::k(K + 4).clone() } }], &[])?;
    return Ok(V::Bool(({ let mut r15 = false;
    'g15: for x16 in rt::iter(&rt::g(n::G__NEEDS))? {
    let v_word = x16;
    if rt::contains(&v_words, &v_word)? { r15 = true; break 'g15; }
    }
r15 } && !rt::truthy(&self::_a_trip_of_some_length(&[v_understood.clone()])?))));
}
static SIG__asks_for_the_kit: rt::Sig = rt::Sig { name: "_asks_for_the_kit", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when a turn or two back named a stay of some days rather than the day itself.
///
/// A guard cannot read the conversation, so the trip is read here: "my holiday is next week"
/// then "what should i pack for a beach" is the week's packing list, which another row answers,
/// and the day's sun cream is the wrong answer to it.
pub fn _a_trip_said_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_earlier = V::Undef;
    v_turns = rt::get(&{ let o18 = v_memory.clone(); if rt::truthy(&o18) { o18 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* turns */))?;
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(V::Bool(false));
    }
    v_earlier = V::list({ let mut l19: Vec<V> = Vec::new();
    for x20 in rt::iter(&rt::slice(&v_turns, &V::Int(-4), &V::None, &V::None)?)? {
    let v_one = x20;
    if !rt::isa(&v_one, &[B::dict]) { continue; }
    l19.push(rt::str(&{ let o21 = rt::get(&v_one, rt::k(K + 7 /* user */))?; if rt::truthy(&o21) { o21 } else { rt::k(K + 0 /*  */).clone() } }));
    }
l19 });
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__A_TRIP_OF_SOME_LENGTH), "search", &[rt::method(rt::k(K + 3 /*   */), "join", &[v_earlier.clone()], &[])?], &[])?)));
}
static SIG__a_trip_said_before: rt::Sig = rt::Sig { name: "_a_trip_said_before", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The kit for a day at the beach, or nothing when the conversation is a trip away.
pub fn _the_day_at_the_beach(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    if rt::truthy(&self::_a_trip_said_before(&[v_memory.clone()])?) {
        return Ok(V::None);
    }
    return Ok(rt::k(K + 8).clone());
}
static SIG__the_day_at_the_beach: rt::Sig = rt::Sig { name: "_the_day_at_the_beach", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 9).clone());
    rt::gset(n::G__NEEDS, rt::k(K + 10).clone());
    rt::gset(n::G__A_TRIP_OF_SOME_LENGTH, rt::pattern(rt::k(K + 11), &V::Int(2))?);
    rt::gset(n::G__a_trip_of_some_length, rt::def(&SIG__a_trip_of_some_length, vec![], self::_a_trip_of_some_length));
    rt::gset(n::G__asks_for_the_kit, rt::def(&SIG__asks_for_the_kit, vec![], self::_asks_for_the_kit));
    rt::gset(n::G__a_trip_said_before, rt::def(&SIG__a_trip_said_before, vec![], self::_a_trip_said_before));
    rt::gset(n::G__the_day_at_the_beach, rt::def(&SIG__the_day_at_the_beach, vec![], self::_the_day_at_the_beach));
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 12 /* a-picnic-kit */).clone(), V::tuple(vec![rt::k(K + 13).clone(), rt::g_checked(n::G__NEEDS, "_NEEDS")?]), rt::k(K + 14).clone(), rt::k(K + 15).clone(), V::Int(0), rt::g_checked(n::G__NEEDS, "_NEEDS")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__asks_for_the_kit), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 16 /* a-gym-bag-kit */).clone(), V::tuple(vec![rt::k(K + 17).clone(), rt::g_checked(n::G__NEEDS, "_NEEDS")?]), rt::k(K + 18).clone(), rt::k(K + 19).clone(), V::Int(3), rt::g_checked(n::G__NEEDS, "_NEEDS")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__asks_for_the_kit), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 20 /* a-spa-day-kit */).clone(), V::tuple(vec![rt::k(K + 21).clone(), rt::g_checked(n::G__NEEDS, "_NEEDS")?]), rt::k(K + 22).clone(), rt::k(K + 23).clone(), V::Int(0), rt::g_checked(n::G__NEEDS, "_NEEDS")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__asks_for_the_kit), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 24 /* an-interview-kit */).clone(), V::tuple(vec![rt::k(K + 25).clone(), rt::g_checked(n::G__NEEDS, "_NEEDS")?]), rt::k(K + 26).clone(), rt::k(K + 27).clone(), V::Int(0), rt::g_checked(n::G__NEEDS, "_NEEDS")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__asks_for_the_kit), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 28 /* a-barbecue-kit */).clone(), V::tuple(vec![rt::k(K + 29).clone(), rt::g_checked(n::G__NEEDS, "_NEEDS")?]), rt::k(K + 30).clone(), rt::k(K + 31).clone(), V::Int(0), rt::g_checked(n::G__NEEDS, "_NEEDS")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__asks_for_the_kit), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 32 /* a-beach-day-kit */).clone(), V::tuple(vec![rt::k(K + 33).clone(), rt::g_checked(n::G__NEEDS, "_NEEDS")?]), rt::g(n::G__the_day_at_the_beach), rt::k(K + 34).clone(), V::Int(0), rt::g_checked(n::G__NEEDS, "_NEEDS")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__asks_for_the_kit), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 35 /* an-exam-kit */).clone(), V::tuple(vec![rt::k(K + 36).clone(), rt::g_checked(n::G__NEEDS, "_NEEDS")?]), rt::k(K + 37).clone(), rt::k(K + 38).clone(), V::Int(0), rt::g_checked(n::G__NEEDS, "_NEEDS")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__asks_for_the_kit), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 39 /* a-cold-kit */).clone(), V::tuple(vec![rt::k(K + 40).clone(), rt::g_checked(n::G__NEEDS, "_NEEDS")?]), rt::k(K + 41).clone(), rt::k(K + 42).clone(), V::Int(0), rt::g_checked(n::G__NEEDS, "_NEEDS")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__asks_for_the_kit), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 43 /* a-race-day-kit */).clone(), V::tuple(vec![rt::k(K + 44).clone(), rt::g_checked(n::G__NEEDS, "_NEEDS")?]), rt::k(K + 45).clone(), rt::k(K + 46).clone(), V::Int(0), rt::g_checked(n::G__NEEDS, "_NEEDS")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__asks_for_the_kit), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 47 /* a-hospital-bag */).clone(), V::tuple(vec![rt::k(K + 48).clone(), rt::g_checked(n::G__NEEDS, "_NEEDS")?]), rt::k(K + 49).clone(), rt::k(K + 50).clone(), V::Int(0), rt::g_checked(n::G__NEEDS, "_NEEDS")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__asks_for_the_kit), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 51 /* a-driving-test-kit */).clone(), V::tuple(vec![rt::k(K + 52).clone(), rt::g_checked(n::G__NEEDS, "_NEEDS")?]), rt::k(K + 53).clone(), rt::k(K + 54).clone(), V::Int(0), rt::g_checked(n::G__NEEDS, "_NEEDS")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__asks_for_the_kit), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 55 /* a-swim-kit */).clone(), V::tuple(vec![rt::k(K + 56).clone(), rt::g_checked(n::G__NEEDS, "_NEEDS")?]), rt::k(K + 57).clone(), rt::k(K + 58).clone(), V::Int(0), rt::g_checked(n::G__NEEDS, "_NEEDS")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__asks_for_the_kit), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
