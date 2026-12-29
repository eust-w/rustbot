//! Generated from `bot/knowledge/microwave_methods.py` by tools/py2rs.py.
//!
//! Cooking in the microwave: pasta, scrambled eggs and vegetables.
//!
//! The microwave answers were all about something else, because the word "microwave" is in the key of
//! the appliance cards rather than of a method:
//!
//!   how do i cook pasta in the microwave      "Empty one cupboard at a time, wipe the shelves with hot
//!                                             soapy water" - the cupboards card
//!   how do i scramble eggs in the microwave   "melt a knob of butter in a pan" - a hob recipe
//!   how do i steam vegetables in the microwave "That's beyond what I know well, sorry"
//!
//! The three that already answer well keep their lines: `how do i reheat rice safely`, `how do i cook
//! jacket potato in the microwave` and `how do i cook rice in the microwave` are not this table's
//! question, and "microwave" is not in these keys without a method word beside it.
//!
//! Each row needs the appliance and its own dish, so a hob recipe, a reheat and a fault stay where they
//! are.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 222;
const K: u32 = 37414;

/// Where this module keeps its names.
pub mod n {
    pub const G_entry: u32 = 19004;
    pub const G_ANSWERS: u32 = 19005;
    pub const G_MICROWAVE: u32 = 19006;
    pub const G_NOT_A_METHOD: u32 = 19007;
    pub const G_ENTRIES: u32 = 19008;
}


fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 0).clone());
    rt::gset(n::G_MICROWAVE, rt::k(K + 1).clone());
    rt::gset(n::G_NOT_A_METHOD, rt::k(K + 2).clone());
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 3 /* pasta-in-the-microwave */).clone(), V::tuple(vec![rt::g_checked(n::G_MICROWAVE, "MICROWAVE")?, rt::k(K + 4).clone()]), rt::k(K + 5).clone(), rt::g_checked(n::G_NOT_A_METHOD, "NOT_A_METHOD")?, V::Int(4), rt::k(K + 6).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 7 /* scrambled-eggs-in-the-microwave */).clone(), V::tuple(vec![rt::g_checked(n::G_MICROWAVE, "MICROWAVE")?, rt::k(K + 8).clone()]), rt::k(K + 9).clone(), rt::add(&rt::g_checked(n::G_NOT_A_METHOD, "NOT_A_METHOD")?, rt::k(K + 10))?, V::Int(4), rt::k(K + 11).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 12 /* veg-in-the-microwave */).clone(), V::tuple(vec![rt::g_checked(n::G_MICROWAVE, "MICROWAVE")?, rt::k(K + 13).clone()]), rt::k(K + 14).clone(), rt::add(&rt::g_checked(n::G_NOT_A_METHOD, "NOT_A_METHOD")?, rt::k(K + 15))?, V::Int(4), rt::k(K + 16).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
