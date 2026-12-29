//! Generated from `bot/modules/receiving_end.py` by tools/py2rs.py.
//!
//! A person in a role who keeps doing the same thing has a band of its own.
//!
//! "my boss keeps moving the goalposts", "my landlord shrugs it off", "the school says thats life"
//! name no ask, so they reached the pools that fit any message. The reading and the wording live in
//! `bot/compose/receiving_end.py`; this module is here so the claim has a band just above the greeting
//! fallback and below the nudge, and so the fallback file - which is over the size the world accepts -
//! does not have to change. `respond` returns None on every line that is not this turn.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 477;
const K: u32 = 70160;

/// Where this module keeps its names.
pub mod n {
    pub const G_receiving_end: u32 = 36387;
    pub const G_PRIORITY: u32 = 36388;
    pub const G_respond: u32 = 36389;
}


/// The reply to a role that keeps doing it, or None for every other line.
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_understood = V::Undef;
    let mut v_clean = V::Undef;
    let mut v_repaired = V::Undef;
    v_understood = rt::get(&v_memory, rt::k(K + 0 /* understood */))?;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::None);
    }
    v_clean = { let o2 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o2) { o2 } else { rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])? } };
    v_repaired = { let o3 = rt::get(&v_understood, rt::k(K + 4 /* plain */))?; if rt::truthy(&o3) { o3 } else { v_clean.clone() } };
    return Ok(crate::compose::receiving_end::reply_for(&[v_clean.clone(), v_repaired.clone(), v_memory.clone()])?);
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_receiving_end, rt::import_from(crate::compose::ID, "receiving_end")?);
    rt::gset(n::G_PRIORITY, V::Int(-980));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
