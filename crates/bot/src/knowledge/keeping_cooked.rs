//! Generated from `bot/knowledge/keeping_cooked.py` by tools/py2rs.py.
//!
//! Keeping for food that is already cooked.
//!
//! A food that is already cooked keeps on a different clock from the same food raw, and the
//! cooking-time entry for it owns every word of the question: "how long does cooked bacon keep" was
//! answered with the oven time, "how long does cooked mince last" with how to brown it, and the fish
//! with how long to bake it. One table, because the second half of every one of these questions is
//! the same question: how many days, in what, and how do I reheat it.
//!
//! The rows are data only. bot/knowledge/cooking.py builds an Entry out of each one and appends it
//! to its ENTRIES, so the table is still one table and the matcher, the ranking and the domain stay
//! cooking's. They live here because cooking.py is close to the thousand-kilobyte file that the
//! world refuses to accept, and a keeping row per food is the part of it that grows.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 204;
const K: u32 = 33551;

/// Where this module keeps its names.
pub mod n {
    pub const G_ANSWERS: u32 = 17449;
    pub const G_COOKED_KEEP_ASK: u32 = 17450;
    pub const G_LEFT_OUT_WORDS: u32 = 17451;
    pub const G_REHEAT_AGAIN: u32 = 17452;
    pub const G_FOOD_SAFETY: u32 = 17453;
    pub const G_HOW_REHEAT: u32 = 17454;
    pub const G_COOKED_KEEP_AVOID: u32 = 17455;
    pub const G_COOKED_KEEPS: u32 = 17456;
}


fn init_0() -> R<()> {
    rt::gset(n::G_ANSWERS, rt::k(K + 0).clone());
    rt::gset(n::G_COOKED_KEEP_ASK, rt::k(K + 1).clone());
    rt::gset(n::G_LEFT_OUT_WORDS, rt::k(K + 2).clone());
    rt::gset(n::G_REHEAT_AGAIN, rt::k(K + 3).clone());
    rt::gset(n::G_FOOD_SAFETY, rt::k(K + 4).clone());
    rt::gset(n::G_HOW_REHEAT, rt::k(K + 5).clone());
    rt::gset(n::G_COOKED_KEEP_AVOID, rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_LEFT_OUT_WORDS, "LEFT_OUT_WORDS")?, &rt::g_checked(n::G_REHEAT_AGAIN, "REHEAT_AGAIN")?)?, &rt::g_checked(n::G_FOOD_SAFETY, "FOOD_SAFETY")?)?, &rt::g_checked(n::G_HOW_REHEAT, "HOW_REHEAT")?)?, rt::k(K + 6))?);
    rt::gset(n::G_COOKED_KEEPS, rt::k(K + 7).clone());
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
