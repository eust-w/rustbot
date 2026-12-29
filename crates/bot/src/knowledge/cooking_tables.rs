//! Generated from `bot/knowledge/cooking_tables.py` by tools/py2rs.py.
//!
//! The big tables of cooking: what a recipe is, what is in a pantry, what a food holds.
//!
//! Kept here so bot/knowledge/cooking.py stays under the size the uploader takes. Data only:
//! nothing in this module reads a line.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 158;
const K: u32 = 20065;

/// Where this module keeps its names.
pub mod n {
    pub const G_NOT_WANTED: u32 = 13875;
    pub const G_MEAL_IDEAS: u32 = 13876;
    pub const G_SIDES: u32 = 13877;
    pub const G_SEASONINGS: u32 = 13878;
    pub const G_DIET_VARIANTS: u32 = 13879;
    pub const G_FREEZE_FACTS: u32 = 13880;
    pub const G_FOOD_CALORIES: u32 = 13881;
    pub const G_FOOD_NUTRIENTS: u32 = 13882;
    pub const G_FOOD_CALORIE_MEALS: u32 = 13883;
    pub const G_BAKES: u32 = 13884;
    pub const G_KEEPS: u32 = 13885;
    pub const G_PANTRY: u32 = 13886;
    pub const G_DISHES: u32 = 13887;
    pub const G_RECIPES: u32 = 13888;
}


fn init_0() -> R<()> {
    rt::gset(n::G_NOT_WANTED, rt::k(K + 0).clone());
    rt::gset(n::G_MEAL_IDEAS, rt::k(K + 1).clone());
    rt::gset(n::G_SIDES, rt::k(K + 2).clone());
    rt::gset(n::G_SEASONINGS, rt::k(K + 3).clone());
    rt::gset(n::G_DIET_VARIANTS, rt::k(K + 4).clone());
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_FREEZE_FACTS, rt::k(K + 5).clone());
    rt::gset(n::G_FOOD_CALORIES, rt::k(K + 6).clone());
    Ok(())
}

fn init_2() -> R<()> {
    rt::gset(n::G_FOOD_NUTRIENTS, rt::k(K + 7).clone());
    Ok(())
}

fn init_3() -> R<()> {
    rt::gset(n::G_FOOD_CALORIE_MEALS, rt::k(K + 8).clone());
    rt::gset(n::G_BAKES, rt::k(K + 9).clone());
    rt::gset(n::G_KEEPS, rt::k(K + 10).clone());
    Ok(())
}

fn init_4() -> R<()> {
    rt::gset(n::G_PANTRY, rt::k(K + 11).clone());
    Ok(())
}

fn init_5() -> R<()> {
    rt::gset(n::G_DISHES, rt::k(K + 12).clone());
    Ok(())
}

fn init_6() -> R<()> {
    rt::gset(n::G_RECIPES, rt::k(K + 13).clone());
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    init_1()?;
    init_2()?;
    init_3()?;
    init_4()?;
    init_5()?;
    init_6()?;
    Ok(())
}
