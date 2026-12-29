//! Generated from `bot/knowledge/school_days.py` by tools/py2rs.py.
//!
//! A day cut out of school: the office, the note, the lesson that will be missed.
//!
//! One question whoever types it, so it is keyed on the day and the appointment rather than on
//! whether a pupil or a parent is asking. It lives in its own file rather than in `study.py`
//! because that file is edited by several lanes at once and a row added in the middle of it is the
//! first thing a rebase takes away; a domain file that exists only for this question costs nothing
//! and cannot collide.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 259;
const K: u32 = 43654;

/// Where this module keeps its names.
pub mod n {
    pub const G_entry: u32 = 20798;
    pub const G_ANSWERS: u32 = 20799;
    pub const G_ENTRIES: u32 = 20800;
}


fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 0).clone());
    rt::gset(n::G_ENTRIES, V::list(vec![]));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1 /* school-leaving-early */).clone(), rt::k(K + 2).clone(), rt::k(K + 3).clone(), rt::k(K + 4).clone(), V::Int(1), rt::k(K + 5).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
