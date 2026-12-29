//! Generated from `bot/knowledge/ingredient_swaps.py` by tools/py2rs.py.
//!
//! What stands in for an ingredient: the sugar a recipe runs out of, and the flour.
//!
//! The rest of the swap family (butter, egg, milk, yeast, self-raising) lives in
//! bot/knowledge/cooking.py. These two are here because they were the shapes that had no answer
//! at all: "i ran out of sugar" was read as a feeling and answered "Nice one - how did that feel?",
//! "out of sugar" got "I'm listening", and "what can i use instead of sugar" reached the
//! cut-down-on-sugar card in nutrition, which is a diet question and the wrong job for someone
//! mid-recipe with a cake in the bowl.
//!
//! A shortage and a swap are the same question - "im out of sugar", "no sugar, what can i use",
//! "can i use granulated instead of caster sugar" - so both rows are keyed on the ingredient plus a
//! shortage-or-swap phrase. The diet lines keep their own answer in nutrition, and a flourless
//! recipe keeps its own answer, so the sugar row stands down on "cut down", "give up", "sweets" and
//! on comparison questions ("difference", "vs", "same as"), and the flour row stands down on
//! "without flour" and "flourless".

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 199;
const K: u32 = 33174;

/// Where this module keeps its names.
pub mod n {
    pub const G_entry: u32 = 17232;
    pub const G_ANSWERS: u32 = 17233;
    pub const G_SWAP_ASK: u32 = 17234;
    pub const G_OUT_ASK: u32 = 17235;
    pub const G_ASK: u32 = 17236;
    pub const G_NOT_A_DIET: u32 = 17237;
    pub const G_HONEY_COMES_IN: u32 = 17238;
    pub const G_NOT_A_SWAP: u32 = 17239;
}


fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 0).clone());
    rt::gset(n::G_SWAP_ASK, rt::k(K + 1).clone());
    rt::gset(n::G_OUT_ASK, rt::k(K + 2).clone());
    rt::gset(n::G_ASK, rt::add(&rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, &rt::g_checked(n::G_OUT_ASK, "OUT_ASK")?)?);
    rt::gset(n::G_NOT_A_DIET, rt::k(K + 3).clone());
    rt::gset(n::G_HONEY_COMES_IN, rt::k(K + 4).clone());
    rt::gset(n::G_NOT_A_SWAP, rt::k(K + 5).clone());
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
