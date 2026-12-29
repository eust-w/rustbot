//! Generated from `bot/knowledge/power_heat.py` by tools/py2rs.py.
//!
//! Mains power that is hot: a plug, a socket, a cable or a charger.
//!
//! `use-the-washer` asks on the bare phrase "the washing", so a line about a hot plug beside a
//! washing machine was answered with how to sort a load, and `after-a-tooth-out` keys "socket",
//! so a hot wall socket was answered as a socket in the mouth. Both are the row that owns the
//! word, not the row that owns the question.
//!
//! This row owns the question: electrical hardware that is hot, warm, buzzing, scorched or
//! smoking. It stands down for the dial of a wash, for a tooth, and for a how-to-use question.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 249;
const K: u32 = 43157;

/// Where this module keeps its names.
pub mod n {
    pub const G_entry: u32 = 20576;
    pub const G_ANSWERS: u32 = 20577;
    pub const G__HEAT: u32 = 20578;
    pub const G__HARDWARE: u32 = 20579;
    pub const G__NOT_A_WASH: u32 = 20580;
    pub const G_ENTRIES: u32 = 20581;
}


fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 0).clone());
    rt::gset(n::G__HEAT, rt::k(K + 1).clone());
    rt::gset(n::G__HARDWARE, rt::k(K + 2).clone());
    rt::gset(n::G__NOT_A_WASH, rt::k(K + 3).clone());
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 4 /* power-hot */).clone(), V::tuple(vec![rt::g_checked(n::G__HARDWARE, "_HARDWARE")?, rt::g_checked(n::G__HEAT, "_HEAT")?]), rt::k(K + 5).clone(), rt::g_checked(n::G__NOT_A_WASH, "_NOT_A_WASH")?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
