//! Generated from `bot/compose/a_thing_wants_doing.py` by tools/py2rs.py.
//!
//! A thing of theirs in a state that wants doing, and nobody in the line.
//!
//! "the grass is long", "the car is dirty", "the windows are filthy", "my shoes are worn out" and
//! "my coat is tatty" were all answered with the composer's receipt - "Thanks for telling me - I'm
//! here if you want to dig into any of that" - which says nothing back about the thing the person has
//! just handed over and asks nothing about it either. A friend looks at the thing with them: how bad
//! it is, whether it is a quick job, where they would start.
//!
//! The reading is the shape `my/our/the <thing> is <state>`, where the state is one of the adjectives
//! that says the thing wants doing rather than that it has gone wrong (`trouble` has the gone-wrong
//! ones: broken, cracked, leaking). It stands down for a body part, for a person, and for anything the
//! line says the person feels - those have answers of their own - and it is asked only on a receipt,
//! so a card, an entry or any other reply keeps the turn.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 9;
const K: u32 = 324;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 261;
    pub const G_BODY_PARTS: u32 = 262;
    pub const G_A_STATE: u32 = 263;
    pub const G_A_PERSON: u32 = 264;
    pub const G_A_FEELING: u32 = 265;
    pub const G_THE_THING_IS: u32 = 266;
    pub const G_A_THING_WANTS_DOING: u32 = 267;
    pub const G_reads: u32 = 268;
    pub const G_pool: u32 = 269;
}


/// The thing the line hands over, when it is in a state that wants doing.
pub fn reads(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_flat = V::Undef;
    let mut v_found = V::Undef;
    let mut v_state = V::Undef;
    let mut v_thing = V::Undef;
    v_flat = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_flat) || rt::gt(&V::int(rt::len(&rt::split(&v_flat)?)?), &V::Int(8))?) {
        return Ok(V::None);
    }
    if { let mut r2 = false;
    'g2: for x3 in rt::iter(&rt::split(&v_flat)?)? {
    let v_word = x3;
    if rt::contains(&rt::g(n::G_A_FEELING), &v_word)? { r2 = true; break 'g2; }
    }
r2 } {
        return Ok(V::None);
    }
    v_found = rt::method(&rt::g(n::G_THE_THING_IS), "match", &[v_flat.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    let p4_0 = rt::method(&v_found, "group", &[rt::k(K + 2 /* state */).clone()], &[])?;
    let p4_1 = rt::method(&v_found, "group", &[rt::k(K + 3 /* thing */).clone()], &[])?;
    v_state = p4_0;
    v_thing = p4_1;
    if !rt::contains(&rt::g(n::G_A_STATE), &v_state)? {
        return Ok(V::None);
    }
    if { let mut r5 = false;
    'g5: for x6 in rt::iter(&rt::split(&v_thing)?)? {
    let v_word = x6;
    if (rt::contains(&rt::g(n::G_A_PERSON), &v_word)? || rt::contains(&rt::g(n::G_BODY_PARTS), &v_word)?) { r5 = true; break 'g5; }
    }
r5 } {
        return Ok(V::None);
    }
    return Ok(v_thing.clone());
}
static SIG_reads: rt::Sig = rt::Sig { name: "reads", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

pub fn pool(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    if !rt::truthy(&self::reads(&[v_text.clone(), v_memory.clone()])?) {
        return Ok(V::None);
    }
    return Ok(rt::g(n::G_A_THING_WANTS_DOING));
}
static SIG_pool: rt::Sig = rt::Sig { name: "pool", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_BODY_PARTS, rt::import_from(crate::compose::fallback_data::ID, "BODY_PARTS")?);
    rt::gset(n::G_A_STATE, rt::b(B::frozenset, &[rt::k(K + 4).clone()], &[])?);
    rt::gset(n::G_A_PERSON, rt::b(B::frozenset, &[rt::split(rt::k(K + 5))?], &[])?);
    rt::gset(n::G_A_FEELING, rt::b(B::frozenset, &[rt::split(rt::k(K + 6))?], &[])?);
    rt::gset(n::G_THE_THING_IS, rt::pattern(rt::k(K + 7), &V::Int(2))?);
    rt::gset(n::G_A_THING_WANTS_DOING, rt::k(K + 8).clone());
    rt::gset(n::G_reads, rt::def(&SIG_reads, vec![V::Undef, V::None], self::reads));
    rt::gset(n::G_pool, rt::def(&SIG_pool, vec![V::Undef, V::None], self::pool));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
