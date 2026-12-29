//! Generated from `bot/knowledge/crisis_replies.py` by tools/py2rs.py.
//!
//! The crisis and emergency card texts, kept as data rather than code.
//!
//! These are the answers `bot/modules/safety.py` gives when a line is an emergency: the card for a
//! person in danger, the numbers to ring, and the one instruction that matters most for each kind of
//! harm. They live here, as one table keyed by meaning, so the module that decides *when* to say one
//! stays readable and stays under the publisher's 1 MiB file limit. Nothing in this file is logic,
//! and the wording is the safety lane's: moving a card does not change a word of it.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 162;
const K: u32 = 20387;

/// Where this module keeps its names.
pub mod n {
    pub const G_REPLIES: u32 = 13966;
    pub const G_GENERAL: u32 = 13967;
    pub const G_WAITING: u32 = 13968;
    pub const G_AFTER: u32 = 13969;
}


fn init_0() -> R<()> {
    rt::gset(n::G_REPLIES, rt::k(K + 0).clone());
    rt::gset(n::G_GENERAL, rt::k(K + 1).clone());
    rt::gset(n::G_WAITING, rt::k(K + 2).clone());
    rt::gset(n::G_AFTER, rt::k(K + 3).clone());
    let w1 = rt::k(K + 4).clone();
    rt::set_index(&rt::g_checked(n::G_REPLIES, "REPLIES")?, rt::k(K + 5 /* swallow_gone */), w1)?;
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
