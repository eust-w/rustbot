//! Generated from `bot/knowledge/school_day.py` by tools/py2rs.py.
//!
//! The first day at secondary school: a school year is not a length of time.
//!
//! The answers lane owns this domain. It is one question, asked over and over in the last week of
//! August by a parent who has just been told which form their child is in: what do I send them with.
//!
//! Both rows that used to answer it were answering a different question. The gone-quiet row is keyed
//! on "in years", the length of time a silence is measured in, and the matcher folds inflections, so
//! "my daughter is in year 7, what should she take on her first day" reached "A relative going quiet
//! is usually nothing more than a busy year". The weaning card is keyed on a child's words plus
//! "first", so "what should my son take on his first day at secondary school" reached "Start with
//! soft food they can hold themselves".
//!
//! A school year is a phrase in its own right here - "year 7" to "year 11", "first day of year 8",
//! "starting secondary", "big school" - so the row reaches the same line the gone-quiet row reaches
//! and scores higher on the day itself, rather than standing another row down.
//!
//! Everything else about a child that age already has a good answer and keeps it: the school's
//! uniform list, whether they need a phone, packed lunch ideas, being nervous about the change, and
//! what time the day starts. Each of those is fenced out of this row by name.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 258;
const K: u32 = 43648;

/// Where this module keeps its names.
pub mod n {
    pub const G_entry: u32 = 20795;
    pub const G_ANSWERS: u32 = 20796;
    pub const G_ENTRIES: u32 = 20797;
}


fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 0).clone());
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 1 /* secondary-first-day-kit */).clone(), rt::k(K + 2).clone(), rt::k(K + 3).clone(), rt::k(K + 4).clone(), V::Int(2), rt::k(K + 5).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
