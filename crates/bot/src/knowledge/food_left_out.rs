//! Generated from `bot/knowledge/food_left_out.py` by tools/py2rs.py.
//!
//! A plate left out: the clock, for the line that names no food at all.
//!
//! "How long can food sit out", "left out of the fridge all night is it ok", "I left my lunch out on
//! the counter" - the keeping rows in cooking.py answer these for a food that is named ("the chicken
//! was left out all night is it safe" gets the chicken card, with its own clock) and cannot answer
//! them when no food is named, because their key is the food. Until this row existed those lines
//! came back as small talk: the reading heard "left out" as being left out of the group and the
//! composer said "Loneliness is rough." to somebody asking about their dinner.
//!
//! So the key here is the state - left out, sat out, out of the fridge, out on the counter - and the
//! reply is the general rule that holds whatever the food is. A named food is held out in AVOID, so
//! the food's own card keeps every line it can answer and this row answers only what is left: the
//! line that says "food", "lunch", "dinner", "leftovers", or nothing but the question.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 181;
const K: u32 = 25946;

/// Where this module keeps its names.
pub mod n {
    pub const G_entry: u32 = 15589;
    pub const G_ANSWERS: u32 = 15590;
    pub const G_OUT: u32 = 15591;
    pub const G_ASKS: u32 = 15592;
    pub const G_NAMED: u32 = 15593;
    pub const G_NOT_FOOD: u32 = 15594;
    pub const G_ENTRIES: u32 = 15595;
}


fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 0).clone());
    rt::gset(n::G_OUT, rt::k(K + 1).clone());
    rt::gset(n::G_ASKS, rt::k(K + 2).clone());
    rt::gset(n::G_NAMED, rt::k(K + 3).clone());
    rt::gset(n::G_NOT_FOOD, rt::k(K + 4).clone());
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 5 /* left-out-clock */).clone(), V::tuple(vec![rt::g_checked(n::G_OUT, "OUT")?, rt::g_checked(n::G_ASKS, "ASKS")?]), rt::k(K + 6).clone(), rt::add(&rt::g_checked(n::G_NAMED, "NAMED")?, &rt::g_checked(n::G_NOT_FOOD, "NOT_FOOD")?)?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
