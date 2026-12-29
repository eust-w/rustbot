//! Generated from `bot/modules/a_count_said.py` by tools/py2rs.py.
//!
//! A count the person reports, read against the count the last answer named.
//!
//! "how many steps should i do a day" names a figure to aim at ("about 7,000 to 8,000 steps a day"),
//! and the next thing people do is say how they are doing against it: "i have about 7000 steps". That
//! line was answered with a search hedge, a receipt or a greeting, because the answer's own figure is
//! said as a rate ("7,000 to 8,000 steps a day") and a rate is not read as an amount to compare with.
//!
//! `bot/memory/amounts.py` reads the two counts. This module is the thin part: one line in, one line
//! out, and it hands the line back (None) whenever the counts are not the same thing said the same
//! way - a count of something else, a question about an amount, a length that belongs to something
//! else ("2 hours of meetings"), or an answer naming two figures of that thing.
//!
//! It answers **only** the turn that reports the count. The turn after it ("how much more do i need",
//! "is that enough") belongs to the store, which already reads it and keeps its own guards, so
//! nothing here is kept in `memory` and nothing is claimed twice.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 407;
const K: u32 = 65979;

/// Where this module keeps its names.
pub mod n {
    pub const G_amounts: u32 = 32184;
    pub const G_PRIORITY: u32 = 32185;
    pub const G_observe: u32 = 32186;
    pub const G_respond: u32 = 32187;
}


/// Nothing to keep: the report turn is read from the answer above it, every time.
pub fn observe(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    return Ok(V::None);
}
static SIG_observe: rt::Sig = rt::Sig { name: "observe", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Where the count they reported stands against the answer above it, or None.
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_against = V::Undef;
    if !rt::isa(&v_text, &[B::str]) {
        return Ok(V::None);
    }
    v_said = crate::memory::amounts::a_count_they_report(&[v_text.clone()])?;
    if rt::is_none(&v_said) {
        return Ok(V::None);
    }
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 0 /* turns */))? } else { V::None };
    v_last = if (rt::isa(&v_turns, &[B::list]) && rt::truthy(&v_turns)) { rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 1 /* bot */))? } else { rt::k(K + 2 /*  */).clone() };
    v_against = crate::memory::amounts::against_the_last_answer(&[v_said.clone(), { let o1 = v_last.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 2 /*  */).clone() } }])?;
    if rt::is_none(&v_against) {
        return Ok(V::None);
    }
    return Ok(crate::memory::amounts::the_comparison(&[v_against.clone()])?);
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_amounts, rt::import_from(crate::memory::ID, "amounts")?);
    rt::gset(n::G_PRIORITY, V::Int(7000));
    rt::gset(n::G_observe, rt::def(&SIG_observe, vec![], self::observe));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
