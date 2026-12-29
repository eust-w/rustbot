//! Generated from `bot/knowledge/kitchen_odds.py` by tools/py2rs.py.
//!
//! Six kitchen questions about the tools rather than the food, and none of them had an answer.
//!
//! The board, the spoon, the knife and the pan are the things a person picks up every day, and on
//! main every line below was a shrug - the "I'm not sure about that one, sorry" family, or "Got it.
//! Is there anything you'd like a hand with?" - because the cooking table only knows food and the
//! cleaning table only knows the state of a thing (smelly, mouldy, rusty):
//!
//!   how do i stop my chopping board sliding   I'm not sure about that one, sorry
//!   my chopping board keeps slipping          Got it. Is there anything you'd like a hand with?
//!   my wooden spoon split                     Thanks for telling me
//!   how do i hold a knife properly            I don't know enough to answer that honestly
//!   my pan handle is loose                    Got it. Is there anything you'd like a hand with?
//!   my saucepan handle gets hot              Got it. Is there anything you'd like a hand with?
//!   how do i season a wooden chopping board   That's beyond what I know well, sorry
//!
//! Cooking itself is too big to add to: bot/knowledge/cooking.py is over the hub's one-megabyte
//! upload limit, so this is the file the kitchen's new rows go in, next to cooking_gaps.py.
//!
//! The neighbours keep their own lines, and the avoid lists below are what does it: a board that
//! smells is `cooking.board-smell`, a wooden spoon gone mouldy is `cleaning.mouldy-wood`, rusty
//! kitchen kit is `cooking.rusty-kitchen-gear`, and a knife that needs sharpening is
//! `cooking.kitchen-knives`. Those are four different questions with four different answers.
//!
//! Cause first, then the fix, in three sentences: that is what a person wants back.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 208;
const K: u32 = 33701;

/// Where this module keeps its names.
pub mod n {
    pub const G_a_persons_temperature: u32 = 17483;
    pub const G_entry: u32 = 17484;
    pub const G_ANSWERS: u32 = 17485;
    pub const G_AIR_FRYER: u32 = 17486;
    pub const G_AIR_FRYER_BASKET: u32 = 17487;
    pub const G__air_fryer_basket: u32 = 17488;
    pub const G_a_dish_has_its_own_heat: u32 = 17489;
    pub const G_ENTRIES: u32 = 17490;
}


/// What to say about the thing the line wants to put in the basket.
pub fn _air_fryer_basket(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_thing = V::Undef;
    v_text = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&rt::str(&{ let o1 = rt::get(&{ let o3 = v_understood.clone(); if rt::truthy(&o3) { o3 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?)?, rt::k(K + 0 /*   */))?;
    'l5: for x4 in rt::iter(rt::k(K + 3))? {
        v_thing = x4;
        if rt::contains(&v_text, &v_thing)? {
            return Ok(rt::index(&rt::g(n::G_AIR_FRYER_BASKET), rt::k(K + 4 /* parchment */))?);
        }
    }
    'l7: for x6 in rt::iter(rt::k(K + 5))? {
        v_thing = x6;
        if rt::contains(&v_text, &v_thing)? {
            return Ok(rt::index(&rt::g(n::G_AIR_FRYER_BASKET), rt::k(K + 6 /* plastic */))?);
        }
    }
    if rt::contains(&v_text, rt::k(K + 7 /* foil */))? {
        return Ok(rt::index(&rt::g(n::G_AIR_FRYER_BASKET), rt::k(K + 7 /* foil */))?);
    }
    if (rt::contains(&v_text, rt::k(K + 8 /* whole chicken */))? || (rt::contains(&v_text, rt::k(K + 9 /* chicken */))? && rt::contains(&v_text, rt::k(K + 10 /* whole */))?)) {
        return Ok(rt::index(&rt::g(n::G_AIR_FRYER_BASKET), rt::k(K + 9 /* chicken */))?);
    }
    if { let mut r8 = false;
    'g8: for x9 in rt::iter(rt::k(K + 11))? {
    let v_word = x9;
    if rt::contains(&v_text, &v_word)? { r8 = true; break 'g8; }
    }
r8 } {
        return Ok(rt::index(&rt::g(n::G_AIR_FRYER_BASKET), rt::k(K + 12 /* glass */))?);
    }
    if (rt::contains(&v_text, rt::k(K + 13 /* silicone */))? || rt::contains(&v_text, rt::k(K + 14 /* sillicone */))?) {
        return Ok(rt::index(&rt::g(n::G_AIR_FRYER_BASKET), rt::k(K + 13 /* silicone */))?);
    }
    if { let mut r10 = false;
    'g10: for x11 in rt::iter(rt::k(K + 15))? {
    let v_word = x11;
    if rt::contains(&v_text, &v_word)? { r10 = true; break 'g10; }
    }
r10 } {
        return Ok(rt::index(&rt::g(n::G_AIR_FRYER_BASKET), rt::k(K + 16 /* metal */))?);
    }
    return Ok(V::None);
}
static SIG__air_fryer_basket: rt::Sig = rt::Sig { name: "_air_fryer_basket", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line names a dish the dish table has an oven heat for.
///
/// The probe answers the doneness of a joint; a dish with a number in the dish table answers
/// the heat it is cooked at, and it is the row that should take the line.
pub fn a_dish_has_its_own_heat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_plan = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_text = rt::str(&{ let o13 = rt::get(&v_understood, rt::k(K + 2 /* clean */))?; if rt::truthy(&o13) { o13 } else { { let o12 = rt::get(&v_understood, rt::k(K + 17 /* text */))?; if rt::truthy(&o12) { o12 } else { rt::k(K + 1 /*  */).clone() } } } });
    if !rt::truthy(&v_text) {
        return Ok(V::Bool(false));
    }
    let _ = rt::import_from(crate::knowledge::ID, "dishes")?;
    v_plan = rt::get(&rt::g(crate::knowledge::dishes::n::G_PLANS), &{ let o14 = crate::knowledge::dishes::dish_in(&[v_text.clone()])?; if rt::truthy(&o14) { o14 } else { rt::k(K + 1 /*  */).clone() } })?;
    return Ok(V::Bool((rt::isa(&v_plan, &[B::dict]) && rt::truthy(&rt::get(&v_plan, rt::k(K + 18 /* temp */))?))));
}
static SIG_a_dish_has_its_own_heat: rt::Sig = rt::Sig { name: "a_dish_has_its_own_heat", params: &["understood"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_a_persons_temperature, rt::import_from(crate::knowledge::body::ID, "a_persons_temperature")?);
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 19).clone());
    rt::gset(n::G_AIR_FRYER, rt::k(K + 20).clone());
    rt::gset(n::G_AIR_FRYER_BASKET, rt::k(K + 21).clone());
    rt::gset(n::G__air_fryer_basket, rt::def(&SIG__air_fryer_basket, vec![], self::_air_fryer_basket));
    rt::gset(n::G_a_dish_has_its_own_heat, rt::def(&SIG_a_dish_has_its_own_heat, vec![], self::a_dish_has_its_own_heat));
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 22 /* board-slide */).clone(), rt::k(K + 23).clone(), rt::k(K + 24).clone(), rt::k(K + 25).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 26 /* wooden-spoon-split */).clone(), rt::k(K + 27).clone(), rt::k(K + 28).clone(), rt::k(K + 29).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 30 /* knife-grip */).clone(), rt::k(K + 31).clone(), rt::k(K + 32).clone(), rt::k(K + 33).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 34 /* pan-handle-loose */).clone(), rt::k(K + 35).clone(), rt::k(K + 36).clone(), rt::k(K + 37).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 38 /* pan-handle-hot */).clone(), rt::k(K + 39).clone(), rt::k(K + 40).clone(), rt::k(K + 41).clone(), V::Int(0), rt::k(K + 42).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 43 /* board-season */).clone(), rt::k(K + 44).clone(), rt::k(K + 45).clone(), rt::k(K + 46).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 47 /* knife-care */).clone(), rt::k(K + 48).clone(), rt::k(K + 49).clone(), rt::k(K + 50).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 51 /* scales-use */).clone(), rt::k(K + 52).clone(), rt::k(K + 53).clone(), rt::k(K + 54).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 55 /* scales-wrong */).clone(), rt::k(K + 56).clone(), rt::k(K + 57).clone(), rt::k(K + 58).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 59 /* meat-thermometer */).clone(), rt::k(K + 60).clone(), rt::k(K + 61).clone(), rt::k(K + 62).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok(V::Bool((!rt::truthy(&crate::knowledge::body::a_persons_temperature(&[v_understood.clone()])?) && !rt::truthy(&self::a_dish_has_its_own_heat(&[v_understood.clone()])?))))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 63 /* scissors-clean */).clone(), rt::k(K + 64).clone(), rt::k(K + 65).clone(), rt::k(K + 66).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 67 /* knife-buying */).clone(), rt::k(K + 68).clone(), rt::k(K + 69).clone(), rt::k(K + 70).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 71 /* air-fryer-basket */).clone(), V::tuple(vec![rt::g_checked(n::G_AIR_FRYER, "AIR_FRYER")?, rt::k(K + 72).clone()]), rt::g(n::G__air_fryer_basket), rt::k(K + 73).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
