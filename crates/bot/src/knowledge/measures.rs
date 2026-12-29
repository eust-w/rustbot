//! Generated from `bot/knowledge/measures.py` by tools/py2rs.py.
//!
//! Kitchen measures that are not a unit conversion: a pinch, and a strength of coffee.
//!
//! The conversions themselves are `bot/knowledge/units.py`'s job, and it is one table:
//! `how many grams in a cup of flour`, `how many grams in a teaspoon of salt` (6 g),
//! `what gas mark is 160 fan` and `how many ml in a pint` are all answered from there, so this
//! file holds no second copy of any of them.
//!
//! What is left over is the everyday kitchen where the unit is approximate or the answer is not
//! a number at all: a pinch or a dash has no exact weight, and "how many tablespoons of coffee
//! per cup" is a question about strength, not about tablespoons. Both are the answers lane's
//! own data about cooking, keyed by meaning.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 220;
const K: u32 = 37316;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 18969;
    pub const G_DISH_ASK: u32 = 18970;
    pub const G_entry: u32 = 18971;
    pub const G_ANSWERS: u32 = 18972;
    pub const G__ASKED_BEFORE: u32 = 18973;
    pub const G__NOT_PRICE: u32 = 18974;
    pub const G_CAFFEINE_MG: u32 = 18975;
    pub const G__caffeine_per_drink: u32 = 18976;
    pub const G__BAKED_WITH_COFFEE: u32 = 18977;
    pub const G__COFFEE_CROWD: u32 = 18978;
    pub const G__COFFEE_TIME: u32 = 18979;
    pub const G__COFFEE_RATIO: u32 = 18980;
    pub const G__COFFEE_METHOD: u32 = 18981;
    pub const G__coffee_strength: u32 = 18982;
    pub const G_COUNT_IN_PACK: u32 = 18983;
    pub const G__COUNT_ASK: u32 = 18984;
    pub const G__COUNT_NOT_COUNTING: u32 = 18985;
    pub const G__count_in_a_pack: u32 = 18986;
    pub const G_AMOUNT_IN_A_DISH: u32 = 18987;
    pub const G__RECIPE_ASK: u32 = 18988;
    pub const G__NOT_A_RECIPE: u32 = 18989;
    pub const G__PORTION: u32 = 18990;
    pub const G__ONLY_MADE: u32 = 18991;
    pub const G__amount_in_a_dish: u32 = 18992;
    pub const G__COOKING_WORDS: u32 = 18993;
    pub const G__cooking_words: u32 = 18994;
    pub const G__DRESS_IS_A_GARMENT: u32 = 18995;
    pub const G__a_dress_is_not_dressing: u32 = 18996;
    pub const G_ENTRIES: u32 = 18997;
}


pub fn _caffeine_per_drink(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_words = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_word = V::Undef;
    let mut v_rest = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::b(B::re_sub, &[rt::k(K + 1 /* [^a-z0-9% ]+ */).clone(), rt::k(K + 0 /*   */).clone(), rt::lower(&rt::str(&{ let o1 = rt::get(&{ let o3 = v_understood.clone(); if rt::truthy(&o3) { o3 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o1) { o1 } else { rt::k(K + 2 /*  */).clone() } }))?], &[])?)?, rt::k(K + 0 /*   */))?;
    v_lead = rt::k(K + 2 /*  */).clone();
    'l5: for x4 in rt::iter(&rt::g(n::G_CAFFEINE_MG))? {
        let w6 = x4;
        let u6 = rt::unpack(&w6, 2)?;
        v_words = u6[0].clone();
        v_phrase = u6[1].clone();
        'l8: for x7 in rt::iter(&v_words)? {
            v_word = x7;
            if rt::contains(&v_said, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_word)?, rt::k(K + 0 /*   */))?)? {
                v_lead = v_phrase.clone();
                break 'l8;
            }
        }
        if rt::truthy(&v_lead) {
            break 'l5;
        }
    }
    v_rest = rt::k(K + 4).clone();
    if !rt::truthy(&v_lead) {
        return Ok(rt::add(rt::k(K + 5), &v_rest)?);
    }
    return Ok(rt::add(&rt::add(&v_lead, rt::k(K + 6 /* .  */))?, &v_rest)?);
}
static SIG__caffeine_per_drink: rt::Sig = rt::Sig { name: "_caffeine_per_drink", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// How much coffee to make, in the order the line asked for it.
pub fn _coffee_strength(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_says = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::b(B::re_sub, &[rt::k(K + 1 /* [^a-z0-9% ]+ */).clone(), rt::k(K + 0 /*   */).clone(), rt::lower(&rt::str(&{ let o9 = rt::get(&{ let o11 = v_understood.clone(); if rt::truthy(&o11) { o11 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o9) { o9 } else { rt::k(K + 2 /*  */).clone() } }))?], &[])?)?, rt::k(K + 0 /*   */))?;
    v_says = { static SIG: rt::Sig = rt::Sig { name: "says", params: &["words"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_said = v_said.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    return Ok(V::Bool({ let mut r12 = false;
    'g12: for x13 in rt::iter(&v_words)? {
    let v_word = x13;
    if rt::contains(&v_said, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_word)?, rt::k(K + 0 /*   */))?)? { r12 = true; break 'g12; }
    }
r12 }));
}) };
    if rt::truthy(&rt::call(&v_says.clone(), &[rt::g(n::G__COFFEE_TIME)], &[])?) {
        return Ok(rt::add(&rt::add(rt::k(K + 7), &rt::g(n::G__COFFEE_RATIO))?, rt::k(K + 8 /* . */))?);
    }
    if rt::truthy(&rt::call(&v_says.clone(), &[rt::g(n::G__COFFEE_CROWD)], &[])?) {
        return Ok(rt::add(&rt::add(rt::k(K + 9), &rt::method(&rt::g(n::G__COFFEE_METHOD), "capitalize", &[], &[])?)?, rt::k(K + 10 /* . Go stronger for espresso, weaker with milk. */))?);
    }
    return Ok(rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 11 /* Measure it by the mug:  */), &rt::g(n::G__COFFEE_RATIO))?, rt::k(K + 6 /* .  */))?, &rt::method(&rt::g(n::G__COFFEE_METHOD), "capitalize", &[], &[])?)?, rt::k(K + 12 /* . Stronger for espresso, weaker with milk. */))?);
}
static SIG__coffee_strength: rt::Sig = rt::Sig { name: "_coffee_strength", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// How many come in the bunch or the pack, from COUNT_IN_PACK, or nothing.
pub fn _count_in_a_pack(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_things = V::Undef;
    let mut v_packs = V::Undef;
    let mut v_count = V::Undef;
    let mut v_note = V::Undef;
    let mut v_names = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::b(B::re_sub, &[rt::k(K + 13 /* [^a-z0-9 ]+ */).clone(), rt::k(K + 0 /*   */).clone(), rt::lower(&rt::str(&{ let o14 = rt::get(&{ let o16 = v_understood.clone(); if rt::truthy(&o16) { o16 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o14) { o14 } else { rt::k(K + 2 /*  */).clone() } }))?], &[])?)?, rt::k(K + 0 /*   */))?;
    if { let mut r17 = false;
    'g17: for x18 in rt::iter(&rt::g(n::G__COUNT_NOT_COUNTING))? {
    let v_word = x18;
    if rt::contains(&v_said, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_word)?, rt::k(K + 0 /*   */))?)? { r17 = true; break 'g17; }
    }
r17 } {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    if !{ let mut r19 = false;
    'g19: for x20 in rt::iter(&rt::g(n::G__COUNT_ASK))? {
    let v_phrase = x20;
    if rt::contains(&v_said, &v_phrase)? { r19 = true; break 'g19; }
    }
r19 } {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    'l22: for x21 in rt::iter(&rt::g(n::G_COUNT_IN_PACK))? {
        let w23 = x21;
        let u23 = rt::unpack(&w23, 4)?;
        v_things = u23[0].clone();
        v_packs = u23[1].clone();
        v_count = u23[2].clone();
        v_note = u23[3].clone();
        if !{ let mut r24 = false;
        'g24: for x25 in rt::iter(&v_packs)? {
        let v_word = x25;
        if (rt::contains(&v_said, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_word)?, rt::k(K + 0 /*   */))?)? || rt::contains(&v_said, &rt::add(rt::k(K + 0 /*   */), &v_word)?)?) { r24 = true; break 'g24; }
        }
r24 } {
            continue 'l22;
        }
        v_names = V::list({ let mut l26: Vec<V> = Vec::new();
        for x27 in rt::iter(&v_things)? {
        let v_word = x27;
        if !rt::contains(&v_said, &v_word)? { continue; }
        l26.push(v_word.clone());
        }
l26 });
        if !rt::truthy(&v_names) {
            continue 'l22;
        }
        return Ok(rt::add(&rt::add(&rt::add(&v_count, rt::k(K + 14 /* :  */))?, &v_note)?, rt::k(K + 15 /* , so buy by weight and use the count as a guide. */))?);
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG__count_in_a_pack: rt::Sig = rt::Sig { name: "_count_in_a_pack", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// How much of an ingredient goes into the dish the line names, or nothing.
pub fn _amount_in_a_dish(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_dish_words = V::Undef;
    let mut v_amounts = V::Undef;
    let mut v_named = V::Undef;
    let mut v_ingredients = V::Undef;
    let mut v_row = V::Undef;
    let mut v_amount = V::Undef;
    let mut v_note = V::Undef;
    let mut v_as_eaten = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::b(B::re_sub, &[rt::k(K + 13 /* [^a-z0-9 ]+ */).clone(), rt::k(K + 0 /*   */).clone(), rt::lower(&rt::str(&{ let o28 = rt::get(&{ let o30 = v_understood.clone(); if rt::truthy(&o30) { o30 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o28) { o28 } else { rt::k(K + 2 /*  */).clone() } }))?], &[])?)?, rt::k(K + 0 /*   */))?;
    if !{ let mut r31 = false;
    'g31: for x32 in rt::iter(&rt::g(n::G__RECIPE_ASK))? {
    let v_phrase = x32;
    if rt::contains(&v_said, &v_phrase)? { r31 = true; break 'g31; }
    }
r31 } {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    'l34: for x33 in rt::iter(&rt::g(n::G_AMOUNT_IN_A_DISH))? {
        let w35 = x33;
        let u35 = rt::unpack(&w35, 2)?;
        v_dish_words = u35[0].clone();
        v_amounts = u35[1].clone();
        v_named = V::list({ let mut l36: Vec<V> = Vec::new();
        for x37 in rt::iter(&v_dish_words)? {
        let v_dish = x37;
        if !rt::contains(&v_said, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_dish)?, rt::k(K + 0 /*   */))?)? { continue; }
        l36.push(v_dish.clone());
        }
l36 });
        if !rt::truthy(&v_named) {
            continue 'l34;
        }
        'l39: for x38 in rt::iter(&rt::method(&v_amounts, "items", &[], &[])?)? {
            let w40 = x38;
            let u40 = rt::unpack(&w40, 2)?;
            v_ingredients = u40[0].clone();
            v_row = u40[1].clone();
            if !{ let mut r41 = false;
            'g41: for x42 in rt::iter(&v_ingredients)? {
            let v_word = x42;
            if (rt::contains(&v_said, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_word)?, rt::k(K + 0 /*   */))?)? || rt::contains(&v_said, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_word)?, rt::k(K + 16 /* s  */))?)?) { r41 = true; break 'g41; }
            }
r41 } {
                continue 'l39;
            }
            let p43_0 = rt::index(&v_row, &V::Int(0))?;
            let p43_1 = rt::index(&v_row, &V::Int(1))?;
            v_amount = p43_0;
            v_note = p43_1;
            v_as_eaten = if rt::gt(&V::int(rt::len(&v_row)?), &V::Int(2))? { rt::index(&v_row, &V::Int(2))? } else { rt::k(K + 2 /*  */).clone() };
            if { let mut r44 = false;
            'g44: for x45 in rt::iter(&rt::g(n::G__PORTION))? {
            let v_phrase = x45;
            if rt::contains(&v_said, &v_phrase)? { r44 = true; break 'g44; }
            }
r44 } {
                return Ok(rt::k(K + 2 /*  */).clone());
            }
            if ({ let mut r46 = false;
            'g46: for x47 in rt::iter(&rt::g(n::G__NOT_A_RECIPE))? {
            let v_phrase = x47;
            if rt::contains(&v_said, &v_phrase)? { r46 = true; break 'g46; }
            }
r46 } && !{ let mut r48 = false;
            'g48: for x49 in rt::iter(&v_named)? {
            let v_dish = x49;
            if rt::contains(&rt::g(n::G__ONLY_MADE), &v_dish)? { r48 = true; break 'g48; }
            }
r48 } && !rt::truthy(&self::_cooking_words(&[v_said.clone()])?)) {
                if !rt::truthy(&v_as_eaten) {
                    return Ok(rt::k(K + 2 /*  */).clone());
                }
                return Ok(rt::add(&v_as_eaten, &if rt::truthy(&rt::method(&v_as_eaten, "endswith", &[rt::k(K + 17).clone()], &[])?) { rt::k(K + 2 /*  */).clone() } else { rt::k(K + 8 /* . */).clone() })?);
            }
            return Ok(rt::add(&rt::add(&rt::add(&rt::add(&v_amount, rt::k(K + 6 /* .  */))?, &rt::method(&rt::slice(&v_note, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?)?, &rt::slice(&v_note, &V::Int(1), &V::None, &V::None)?)?, rt::k(K + 8 /* . */))?);
        }
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG__amount_in_a_dish: rt::Sig = rt::Sig { name: "_amount_in_a_dish", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The line asks for something to cook with, not for what is already in the food.
pub fn _cooking_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    return Ok(V::Bool({ let mut r50 = false;
    'g50: for x51 in rt::iter(&rt::g(n::G__COOKING_WORDS))? {
    let v_word = x51;
    if rt::contains(&v_said, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_word)?, rt::k(K + 0 /*   */))?)? { r50 = true; break 'g50; }
    }
r50 }));
}
static SIG__cooking_words: rt::Sig = rt::Sig { name: "_cooking_words", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// True unless the line's "dress" is the garment, for the rows that key "dressing".
pub fn _a_dress_is_not_dressing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o52 = rt::get(&{ let o54 = v_understood.clone(); if rt::truthy(&o54) { o54 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o52) { o52 } else { rt::k(K + 2 /*  */).clone() } }))?;
    if !rt::truthy(&v_said) {
        v_said = rt::lower(&rt::str(&{ let o55 = rt::get(&{ let o57 = v_understood.clone(); if rt::truthy(&o57) { o57 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 18 /* text */))?; if rt::truthy(&o55) { o55 } else { rt::k(K + 2 /*  */).clone() } }))?;
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__DRESS_IS_A_GARMENT), "search", &[v_said.clone()], &[])?)));
}
static SIG__a_dress_is_not_dressing: rt::Sig = rt::Sig { name: "_a_dress_is_not_dressing", params: &["understood"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_DISH_ASK, rt::import_from(crate::knowledge::lookup::ID, "DISH_ASK")?);
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 19).clone());
    rt::gset(n::G__ASKED_BEFORE, rt::k(K + 20).clone());
    rt::gset(n::G__NOT_PRICE, rt::k(K + 21).clone());
    rt::gset(n::G_CAFFEINE_MG, rt::k(K + 22).clone());
    rt::gset(n::G__caffeine_per_drink, rt::def(&SIG__caffeine_per_drink, vec![], self::_caffeine_per_drink));
    rt::gset(n::G__BAKED_WITH_COFFEE, rt::k(K + 23).clone());
    rt::gset(n::G__COFFEE_CROWD, rt::k(K + 24).clone());
    rt::gset(n::G__COFFEE_TIME, rt::k(K + 25).clone());
    rt::gset(n::G__COFFEE_RATIO, rt::k(K + 26).clone());
    rt::gset(n::G__COFFEE_METHOD, rt::k(K + 27).clone());
    rt::gset(n::G__coffee_strength, rt::def(&SIG__coffee_strength, vec![], self::_coffee_strength));
    rt::gset(n::G_COUNT_IN_PACK, rt::k(K + 28).clone());
    rt::gset(n::G__COUNT_ASK, rt::k(K + 29).clone());
    rt::gset(n::G__COUNT_NOT_COUNTING, rt::k(K + 30).clone());
    rt::gset(n::G__count_in_a_pack, rt::def(&SIG__count_in_a_pack, vec![], self::_count_in_a_pack));
    rt::gset(n::G_AMOUNT_IN_A_DISH, rt::k(K + 31).clone());
    rt::gset(n::G__RECIPE_ASK, rt::k(K + 32).clone());
    rt::gset(n::G__NOT_A_RECIPE, rt::k(K + 33).clone());
    rt::gset(n::G__PORTION, rt::k(K + 34).clone());
    rt::gset(n::G__ONLY_MADE, rt::b(B::frozenset, &[rt::k(K + 35).clone()], &[])?);
    rt::gset(n::G__amount_in_a_dish, rt::def(&SIG__amount_in_a_dish, vec![], self::_amount_in_a_dish));
    rt::gset(n::G__COOKING_WORDS, rt::k(K + 36).clone());
    rt::gset(n::G__cooking_words, rt::def(&SIG__cooking_words, vec![], self::_cooking_words));
    rt::gset(n::G__DRESS_IS_A_GARMENT, rt::pattern(rt::k(K + 37), &V::Int(2))?);
    rt::gset(n::G__a_dress_is_not_dressing, rt::def(&SIG__a_dress_is_not_dressing, vec![], self::_a_dress_is_not_dressing));
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 38 /* caffeine-per-drink */).clone(), rt::k(K + 39).clone(), rt::g(n::G__caffeine_per_drink), rt::k(K + 40).clone(), V::Int(0), rt::k(K + 41).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 42 /* pinch */).clone(), rt::k(K + 43).clone(), rt::k(K + 44).clone(), rt::g_checked(n::G__ASKED_BEFORE, "_ASKED_BEFORE")?, V::Int(0), rt::k(K + 45).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 46 /* splash */).clone(), rt::k(K + 47).clone(), rt::k(K + 48).clone(), rt::g_checked(n::G__ASKED_BEFORE, "_ASKED_BEFORE")?, V::Int(0), rt::k(K + 49).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 50 /* dressing-quantity */).clone(), rt::k(K + 51).clone(), rt::k(K + 52).clone(), rt::add(&rt::add(&rt::g_checked(n::G__ASKED_BEFORE, "_ASKED_BEFORE")?, &rt::g_checked(n::G__NOT_PRICE, "_NOT_PRICE")?)?, rt::k(K + 53))?, V::Int(0), rt::k(K + 54).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_dress_is_not_dressing), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 55 /* knob */).clone(), rt::k(K + 56).clone(), rt::k(K + 57).clone(), rt::add(&rt::g_checked(n::G__ASKED_BEFORE, "_ASKED_BEFORE")?, &rt::g_checked(n::G__NOT_PRICE, "_NOT_PRICE")?)?, V::Int(0), rt::k(K + 58).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 59 /* spoonful */).clone(), rt::k(K + 60).clone(), rt::k(K + 61).clone(), rt::add(&rt::add(&rt::g_checked(n::G__ASKED_BEFORE, "_ASKED_BEFORE")?, &rt::g_checked(n::G__NOT_PRICE, "_NOT_PRICE")?)?, rt::k(K + 62))?, V::Int(0), rt::k(K + 58).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 63 /* drop */).clone(), rt::k(K + 64).clone(), rt::k(K + 65).clone(), rt::add(&rt::g_checked(n::G__ASKED_BEFORE, "_ASKED_BEFORE")?, rt::k(K + 66))?, V::Int(0), rt::k(K + 58).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 67 /* bunch */).clone(), rt::k(K + 68).clone(), rt::k(K + 69).clone(), rt::add(&rt::add(&rt::add(&rt::g_checked(n::G__ASKED_BEFORE, "_ASKED_BEFORE")?, &rt::g_checked(n::G__NOT_PRICE, "_NOT_PRICE")?)?, &rt::g_checked(n::G_DISH_ASK, "DISH_ASK")?)?, rt::k(K + 70))?, V::Int(0), rt::k(K + 58).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 71 /* nip */).clone(), rt::k(K + 72).clone(), rt::k(K + 73).clone(), rt::add(&rt::g_checked(n::G__ASKED_BEFORE, "_ASKED_BEFORE")?, rt::k(K + 74))?, V::Int(0), rt::k(K + 58).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 75 /* coffee-strength */).clone(), rt::k(K + 76).clone(), rt::g(n::G__coffee_strength), rt::k(K + 77).clone(), V::Int(0), rt::k(K + 78).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 79 /* coffee-taste */).clone(), rt::k(K + 80).clone(), rt::k(K + 81).clone(), rt::add(&rt::g_checked(n::G__ASKED_BEFORE, "_ASKED_BEFORE")?, &rt::g_checked(n::G__BAKED_WITH_COFFEE, "_BAKED_WITH_COFFEE")?)?, V::Int(0), rt::k(K + 82).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 83 /* count-in-a-pack */).clone(), rt::k(K + 84).clone(), rt::g(n::G__count_in_a_pack), rt::add(&rt::add(&rt::g_checked(n::G__ASKED_BEFORE, "_ASKED_BEFORE")?, &rt::g_checked(n::G__NOT_PRICE, "_NOT_PRICE")?)?, rt::k(K + 85))?, V::Int(3), rt::k(K + 29).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 86 /* amount-in-a-dish */).clone(), rt::k(K + 87).clone(), rt::g(n::G__amount_in_a_dish), rt::add(&rt::add(&rt::g_checked(n::G__ASKED_BEFORE, "_ASKED_BEFORE")?, &rt::g_checked(n::G__NOT_PRICE, "_NOT_PRICE")?)?, rt::k(K + 88))?, V::Int(2), rt::k(K + 89).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    init_1()?;
    Ok(())
}
