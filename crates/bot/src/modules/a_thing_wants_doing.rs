//! Generated from `bot/modules/a_thing_wants_doing.py` by tools/py2rs.py.
//!
//! A thing of theirs in a state that wants doing is asked about, not receipted.
//!
//! "the grass is long", "the car is dirty", "the windows are filthy", "my shoes are worn out" and
//! "my coat is tatty" were all answered with the composer's receipt - "Thanks for telling me - I'm
//! here if you want to dig into any of that" - which says nothing back about the thing the person has
//! just handed over and asks nothing about it. Dumping the candidates for two of them shows nothing
//! else proposes anything at all: there is no card for either, though `when should i cut it` two turns
//! later gets the mowing card. So this is the floor, and the floor was a shrug in better words.
//!
//! `bot/compose/a_thing_wants_doing.py` reads the shape - `my/our/the <thing> is <state>`, with a
//! state that wants doing - and stands down for a body part, for a person, for a thing gone wrong or
//! simply old, and for anything the line says the person feels.
//!
//! This module sits just above `greeting` (-1000) and below every card, so it only ever speaks where
//! the bot would otherwise have receipted the line. It asks `greeting.respond` first - the composer
//! and every reader in it - and stands down unless the answer that came back really is that receipt,
//! so a card, an entry, a reader of the composer's own and the day pools all keep their turn even
//! though this module outranks greeting. It writes nothing about the world, so nothing here can be
//! wrong or go stale, and like the reading it is asked only on a line it recognises.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 425;
const K: u32 = 66272;

/// Where this module keeps its names.
pub mod n {
    pub const G_a_thing_wants_doing: u32 = 32410;
    pub const G_fallback: u32 = 32411;
    pub const G_greeting: u32 = 32412;
    pub const G_PRIORITY: u32 = 32413;
    pub const G__the_thing_and_its_state: u32 = 32414;
    pub const G_respond: u32 = 32415;
}


pub fn _the_thing_and_its_state(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_understood = V::Undef;
    let mut v_clean = V::Undef;
    v_understood = { let o2 = rt::get(&v_memory, rt::k(K + 0 /* understood */))?; if rt::truthy(&o2) { o2 } else { V::dict(rt::Dict::default()) } };
    v_clean = { let o4 = if rt::isa(&v_understood, &[B::dict]) { rt::get(&v_understood, rt::k(K + 3 /* clean */))? } else { V::None }; if rt::truthy(&o4) { o4 } else { rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o3 = v_text.clone(); if rt::truthy(&o3) { o3 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])? } };
    return Ok(V::tuple(vec![v_clean.clone(), crate::compose::a_thing_wants_doing::pool(&[v_clean.clone(), v_memory.clone()])?]));
}
static SIG__the_thing_and_its_state: rt::Sig = rt::Sig { name: "_the_thing_and_its_state", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// A question about the thing, or None where the bot already said something about it.
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_said = V::Undef;
    let w5 = self::_the_thing_and_its_state(&[v_text.clone(), v_memory.clone()])?;
    let u5 = rt::unpack(&w5, 2)?;
    v_clean = u5[0].clone();
    v_pool = u5[1].clone();
    if !rt::truthy(&v_pool) {
        return Ok(V::None);
    }
    v_said = { let o6 = rt::call(&rt::g(crate::modules::greeting::n::G_respond), &[v_text.clone(), v_memory.clone()], &[])?; if rt::truthy(&o6) { o6 } else { crate::compose::fallback_chain::reply_for(&[v_text.clone(), v_memory.clone(), V::Bool(true)])? } };
    if !rt::truthy(&crate::compose::fallback::_in_a_pool(&[v_said.clone(), V::tuple(vec![rt::g(crate::compose::fallback::n::G_NEUTRAL)])])?) {
        return Ok(V::None);
    }
    return Ok(crate::compose::fallback_chain::_choose(&[v_pool.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_a_thing_wants_doing, rt::import_from(crate::compose::ID, "a_thing_wants_doing")?);
    rt::gset(n::G_fallback, rt::import_from(crate::compose::ID, "fallback")?);
    rt::gset(n::G_greeting, rt::import_from(crate::modules::ID, "greeting")?);
    rt::gset(n::G_PRIORITY, V::Int(-999));
    rt::gset(n::G__the_thing_and_its_state, rt::def(&SIG__the_thing_and_its_state, vec![], self::_the_thing_and_its_state));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
