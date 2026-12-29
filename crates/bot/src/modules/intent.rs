//! Generated from `bot/modules/intent.py` by tools/py2rs.py.
//!
//! The kind of answer the line wants, kept where every module and tool can read it.
//!
//! The understanding engine reads what the line is about and which question words it carries; this
//! watches that reading and writes `memory["understood"]["wants"]`: the shape of answer the person is
//! owed - a time, an amount, a place, a person, a meaning, a yes or no, a pick, steps, options or a
//! reason (`bot/compose/fit.py` holds the list and the check).
//!
//! It observes only, and it never replies. It runs at PRIORITY 9500: below `understand.py` (10000),
//! which writes `memory["understood"]`, and above every other observer (the memory store is 7000), so
//! the key exists before any module reads the line. A line that asks for no shape of its own - a
//! greeting, a feeling, a question about the bot itself - leaves `wants` unset rather than guessing,
//! and a module that does not find the key simply reads the line as it did before.
//!
//! `bot/compose/clause.py` reads the question out of the clause after the comma ("camping, might
//! rain, what to pack" is a list, not a verdict) and lifts a reading that the whole line made weak;
//! a shape the whole line gave is kept.
//!
//! The shape is kept in `memory["intent_wants"]` too, so the next line can be read against it: a bare
//! follow-up ("and for brown rice?", "what about once it is up in july") is asking the same kind of
//! answer about something else, and on its own words it asks for nothing in particular.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 456;
const K: u32 = 69652;

/// Where this module keeps its names.
pub mod n {
    pub const G_clause: u32 = 35297;
    pub const G_fit: u32 = 35298;
    pub const G_what_it_asks: u32 = 35299;
    pub const G_PRIORITY: u32 = 35300;
    pub const G_observe: u32 = 35301;
}


/// Write `memory["understood"]["wants"]` from this turn's reading, or leave it unset.
pub fn observe(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_read = V::Undef;
    let mut v_before = V::Undef;
    let mut v_want = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    v_read = rt::get(&v_memory, rt::k(K + 0 /* understood */))?;
    if !rt::isa(&v_read, &[B::dict]) {
        return Ok(V::None);
    }
    v_before = rt::get(&v_memory, rt::k(K + 1 /* intent_wants */))?;
    v_want = crate::compose::what_it_asks::the_shape_it_asks(&[v_read.clone(), crate::compose::clause::shape(&[v_read.clone(), crate::compose::fit::wants(&[v_read.clone(), if rt::isa(&v_before, &[B::str]) { v_before.clone() } else { V::None }])?])?])?;
    let w1 = v_want.clone();
    rt::set_index(&v_memory, rt::k(K + 1 /* intent_wants */), w1)?;
    if rt::truthy(&v_want) {
        let w2 = v_want.clone();
        rt::set_index(&v_read, rt::k(K + 2 /* wants */), w2)?;
    } else {
        let _ = rt::method(&v_read, "pop", &[rt::k(K + 2 /* wants */).clone(), V::None], &[])?;
    }
    Ok(V::None)
}
static SIG_observe: rt::Sig = rt::Sig { name: "observe", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_clause, rt::import_from(crate::compose::ID, "clause")?);
    rt::gset(n::G_fit, rt::import_from(crate::compose::ID, "fit")?);
    rt::gset(n::G_what_it_asks, rt::import_from(crate::compose::ID, "what_it_asks")?);
    rt::gset(n::G_PRIORITY, V::Int(9500));
    rt::gset(n::G_observe, rt::def(&SIG_observe, vec![], self::observe));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
