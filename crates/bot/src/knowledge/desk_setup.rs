//! Generated from `bot/knowledge/desk_setup.py` by tools/py2rs.py.
//!
//! How high the screen sits, asked as "should i get a laptop stand".
//!
//! science.py's posture row already says what to do - screen at eye level, feet flat, elbows at
//! ninety degrees - but it is keyed on the complaint ("my back aches at my desk"), so the question
//! people actually ask when they are about to spend money, "should i get a laptop stand", scored on
//! "get" and "laptop" and landed on the laptop buying card with 16GB of RAM in it.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 165;
const K: u32 = 20476;

/// Where this module keeps its names.
pub mod n {
    pub const G_entry: u32 = 14002;
    pub const G_ANSWERS: u32 = 14003;
    pub const G__RAISE: u32 = 14004;
    pub const G__ASKING: u32 = 14005;
    pub const G_ENTRIES: u32 = 14006;
}


fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 0).clone());
    rt::gset(n::G__RAISE, rt::k(K + 1).clone());
    rt::gset(n::G__ASKING, rt::k(K + 2).clone());
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 3 /* desk-screen-height */).clone(), V::tuple(vec![rt::g_checked(n::G__RAISE, "_RAISE")?, rt::g_checked(n::G__ASKING, "_ASKING")?]), rt::k(K + 4).clone(), rt::k(K + 5).clone(), V::Int(4), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
