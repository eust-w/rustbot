//! Generated from `bot/knowledge/cooling.py` by tools/py2rs.py.
//!
//! A hot thing asked how long it takes to cool gets a length of time.
//!
//! Four cards answered "how long does tea take to cool" and each was wrong on its own word: the
//! shelf-life card said tea does not go off, the caffeine card said five hours, the picnic cool bag
//! took the rest. Three more hot things had the same fault: "how long does a hot water bottle take to
//! cool down" was the five-minute easy walk, "how long does boiled water take to cool for a baby" was
//! a first labour, and "how long does rice take to cool" was how long rice takes to cook.
//!
//! Each line is the right topic and the wrong shape, so this is a shape row of its own: the thing and
//! a cooling phrase together, answered with the minutes the heat takes to come down. It lives in a
//! file of its own because the rows are keyed on a phrase (a cooling verb) rather than on a food, and
//! because the per-thing times are the part of this that will keep growing.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 159;
const K: u32 = 20079;

/// Where this module keeps its names.
pub mod n {
    pub const G_entry: u32 = 13889;
    pub const G_ANSWERS: u32 = 13890;
    pub const G_ENTRIES: u32 = 13891;
    pub const G_DRINK_COOLING_NAMES: u32 = 13892;
    pub const G_DRINK_COOLING_ASKS: u32 = 13893;
    pub const G_HOT_THING_COOLING: u32 = 13894;
}


fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 0).clone());
    rt::gset(n::G_ENTRIES, V::list(vec![]));
    rt::gset(n::G_DRINK_COOLING_NAMES, rt::k(K + 1).clone());
    rt::gset(n::G_DRINK_COOLING_ASKS, rt::k(K + 2).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 3 /* a-drink-cooling */).clone(), V::tuple(vec![rt::g_checked(n::G_DRINK_COOLING_NAMES, "DRINK_COOLING_NAMES")?, rt::g_checked(n::G_DRINK_COOLING_ASKS, "DRINK_COOLING_ASKS")?]), rt::k(K + 4).clone(), rt::k(K + 5).clone(), V::Int(6), rt::g_checked(n::G_DRINK_COOLING_ASKS, "DRINK_COOLING_ASKS")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_HOT_THING_COOLING, rt::k(K + 6).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 7 /* a-hot-water-bottle-cooling */).clone(), V::tuple(vec![rt::k(K + 8).clone(), rt::g_checked(n::G_HOT_THING_COOLING, "HOT_THING_COOLING")?]), rt::k(K + 9).clone(), rt::k(K + 10).clone(), V::Int(6), rt::g_checked(n::G_HOT_THING_COOLING, "HOT_THING_COOLING")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 11 /* boiled-water-for-a-feed-cooling */).clone(), V::tuple(vec![rt::k(K + 12).clone(), rt::g_checked(n::G_HOT_THING_COOLING, "HOT_THING_COOLING")?]), rt::k(K + 13).clone(), rt::k(K + 14).clone(), V::Int(6), rt::g_checked(n::G_HOT_THING_COOLING, "HOT_THING_COOLING")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 15 /* a-pot-of-rice-cooling */).clone(), V::tuple(vec![rt::k(K + 16).clone(), rt::g_checked(n::G_HOT_THING_COOLING, "HOT_THING_COOLING")?]), rt::k(K + 17).clone(), rt::k(K + 18).clone(), V::Int(6), rt::g_checked(n::G_HOT_THING_COOLING, "HOT_THING_COOLING")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
