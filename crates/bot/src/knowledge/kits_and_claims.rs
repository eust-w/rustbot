//! Generated from `bot/knowledge/kits_and_claims.py` by tools/py2rs.py.
//!
//! Three questions people ask that the neighbouring cards could not answer, as data.
//!
//! Each row here answers a line that was reaching a card about something next door:
//!
//! - a car the person's own insurer has written off is a settlement question. `write-off-category`
//!   explains Cat S and Cat N, the dealer row in `consumer.py` is about buying one, and
//!   `repair-or-scrap` in `cars.py` is the decision to mend or sell, so "my car was written off, do
//!   i get a payout" was answered with the dealer's duty and "how much will my insurer pay" with a
//!   savings ladder.
//! - "what do i need for a home office" is a shopping list, and `work-from-home-council` answered it
//!   with council tax.
//! - "what do i need for a day case" is a bag, and the 111 line answered it while "what should i
//!   take to hospital for an operation" got the gift card.
//!
//! They live in one module rather than three because each is a single row and a row belongs beside
//! the rows it shares words with, which here is nothing: the three subjects have no keys in common.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 210;
const K: u32 = 33943;

/// Where this module keeps its names.
pub mod n {
    pub const G_entry: u32 = 17532;
    pub const G_ENTRIES: u32 = 17533;
}


fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 0 /* car-write-off-payout */).clone(), rt::k(K + 1).clone(), rt::k(K + 2).clone(), rt::k(K + 3).clone(), V::Int(2), rt::k(K + 4).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 5 /* home-office-desk */).clone(), rt::k(K + 6).clone(), rt::k(K + 7).clone(), rt::k(K + 8).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 9 /* hospital-bag-for-an-operation */).clone(), rt::k(K + 10).clone(), rt::k(K + 11).clone(), rt::k(K + 12).clone(), V::Int(2), rt::k(K + 13).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
