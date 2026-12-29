//! Generated from `bot/knowledge/parking.py` by tools/py2rs.py.
//!
//! Parking on the pavement, a verge or a kerb: the one legality ask with no card.
//!
//! `is it legal to park on the pavement` and `is it against the law to park on the pavement` both
//! reached the search hedge, while nine of the eleven legality lines in the deck answer from a card.
//! The answer depends on where the person lives, so the card says where it depends - an offence
//! right across London and in Scotland, elsewhere only where a traffic order covers that street -
//! and names the signs on that street and the council's own page as what decides their road, rather
//! than giving a flat yes or no.
//!
//! It is its own file rather than a row inside cars.py because the surface word is the whole
//! question, and a card about a footway has nothing to do with engines, tyres or warning lights.
//!
//! The row is gated on the surface word, so "where can i park" is not this question and keeps its
//! local-rules line, and a pavement that is broken, icy or covered in litter is a repair, a fall or
//! a report rather than a parking rule.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 237;
const K: u32 = 40547;

/// Where this module keeps its names.
pub mod n {
    pub const G__entry: u32 = 19742;
    pub const G_ANSWERS: u32 = 19743;
    pub const G_ENTRIES: u32 = 19744;
}


fn init_0() -> R<()> {
    rt::gset(n::G__entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 0).clone());
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 1 /* parking-on-the-pavement */).clone(), rt::k(K + 2).clone(), rt::k(K + 3).clone(), rt::k(K + 4).clone(), V::Int(0), rt::k(K + 5).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
