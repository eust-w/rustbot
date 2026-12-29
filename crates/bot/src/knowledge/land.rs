//! Generated from `bot/knowledge/land.py` by tools/py2rs.py.
//!
//! Land and title: who owns a piece of ground, and how you find out.
//!
//! The answers lane owns this domain. The rows are here rather than in `home.py` because
//! `home.py` is where every property line already lands: an append to a file that a dozen other
//! answers change every day is a merge conflict waiting to happen, and the ground and the
//! register that records who holds it are a domain of their own, not one more thing about a
//! kitchen.
//!
//! The Moon stays out of this row by its own avoid list ("moon", "planet", "space", "orbit",
//! "satellite"): "who owns the moon" is a space question, and `history.py`'s `moon-landing` keeps it.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 211;
const K: u32 = 33957;

/// Where this module keeps its names.
pub mod n {
    pub const G_entry: u32 = 17534;
    pub const G_ANSWERS: u32 = 17535;
    pub const G_ENTRIES: u32 = 17536;
}


fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 0).clone());
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 1 /* who-owns-some-land */).clone(), rt::k(K + 2).clone(), rt::k(K + 3).clone(), rt::k(K + 4).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
