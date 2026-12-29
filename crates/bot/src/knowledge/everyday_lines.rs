//! Generated from `bot/knowledge/everyday_lines.py` by tools/py2rs.py.
//!
//! Everyday lines that another card was answering: a benefit, a leave plan, a full stomach.
//!
//! A line reaches the matcher as words, and the card that scores them can be about something else
//! entirely: "how do i apply for pip" is the benefit and not the seed, "im on annual leave next
//! week" is the plan and not the letter that ends a job, and "i ate too much at lunch" is the hour
//! after the meal and not the pot to put it in. The rows here are the ones those lines are about:
//! each names its own subject and the words that make the line a question about it, so a line that
//! only brushes past a word is left to the card that was already answering it.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 173;
const K: u32 = 22500;

/// Where this module keeps its names.
pub mod n {
    pub const G_entry: u32 = 15021;
    pub const G_ANSWERS: u32 = 15022;
    pub const G_ENTRIES: u32 = 15023;
}


fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 0).clone());
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 1 /* pip-claim-steps */).clone(), rt::k(K + 2).clone(), rt::k(K + 3).clone(), rt::k(K + 4).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 5 /* leave-already-booked */).clone(), rt::k(K + 6).clone(), rt::k(K + 7).clone(), rt::k(K + 8).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 9 /* too-much-at-one-meal */).clone(), rt::k(K + 10).clone(), rt::k(K + 11).clone(), rt::k(K + 12).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
