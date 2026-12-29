//! Generated from `bot/knowledge/trades.py` by tools/py2rs.py.
//!
//! Trades: getting a plumber, an electrician or a locksmith to come out.
//!
//! The answers lane owns this domain. The row is here rather than in `home.py` for the reason
//! `land.py` gives: `home.py` is what every property line already reaches, and this question -
//! when a trade comes and what they charge - is a service question, not a thing about the house.
//!
//! The composer's hand-off to a trade ("a plumber or electrician will spot it in minutes") is
//! written for a line with something broken in it. This row answers first for the lines that ask
//! how to get hold of one, so the hand-off is only reached by a line that names a fault.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 274;
const K: u32 = 51106;

/// Where this module keeps its names.
pub mod n {
    pub const G_entry: u32 = 21938;
    pub const G_ANSWERS: u32 = 21939;
    pub const G_ENTRIES: u32 = 21940;
}


fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 0).clone());
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 1 /* trades-out-of-hours */).clone(), rt::k(K + 2).clone(), rt::k(K + 3).clone(), rt::k(K + 4).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
