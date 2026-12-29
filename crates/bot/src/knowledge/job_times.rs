//! Generated from `bot/knowledge/job_times.py` by tools/py2rs.py.
//!
//! How long the everyday jobs in the house take, kept apart from the big home domain.
//!
//! `bot/knowledge/home.py` is past the publisher's 1 MiB file limit, so a row added to it cannot
//! ship: this file answers the home job whose length people ask for - a house survey - and declares
//! the same topic, so it answers exactly what a row in `home.py` would. The row itself is built
//! from `JOB_TIMES` in `bot/knowledge/costs.py`, beside the prices for the same jobs, and a job's
//! row is only built where its length is missing from another card: the boiler service already has
//! its length on main, so it is not in that table.
//!
//! Being a small separate domain has a second use: a mistake in an import line here loses this row
//! and nothing else, where a broken import in `home.py` would take the whole house with it
//! (`domains()` skips a module that fails to import).

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 200;
const K: u32 = 33180;

/// Where this module keeps its names.
pub mod n {
    pub const G_time_entries: u32 = 17240;
    pub const G_ANSWERS: u32 = 17241;
    pub const G_ENTRIES: u32 = 17242;
}


fn init_0() -> R<()> {
    rt::gset(n::G_time_entries, rt::import_from(crate::knowledge::costs::ID, "time_entries")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 0).clone());
    rt::gset(n::G_ENTRIES, crate::knowledge::costs::time_entries(&[V::tuple(vec![rt::k(K + 1 /* house-survey */).clone()])])?);
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
