//! Generated from `bot/knowledge/chilli.py` by tools/py2rs.py.
//!
//! Chillies as a vegetable: what to do with a glut, how hot the thing is, and what stands in.
//!
//! The answers lane owns this domain. A chilli is a dish as well as a vegetable, and the dish
//! answers every way of asking for the recipe, so these are the questions the recipe is the wrong
//! answer to: keeping a box of them, freezing them, drying them, chopping them, how hot one is and
//! what to use when there are none. Each row is keyed by the chilli names plus the words that name
//! the job or the property, so "how hot is a jalapeno" and "how spicy is a chilli" reach the same
//! answer without either of them naming a chilli variety.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 143;
const K: u32 = 12263;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 11593;
    pub const G_lookup: u32 = 11594;
    pub const G_entry: u32 = 11595;
    pub const G_said_in_this_line: u32 = 11596;
    pub const G_ANSWERS: u32 = 11597;
    pub const G_DISH: u32 = 11598;
    pub const G_COOKED: u32 = 11599;
    pub const G__CHILLI_IN_THE_LINE: u32 = 11600;
    pub const G__the_vegetables_or_the_pot: u32 = 11601;
    pub const G__a_dish_in_the_chat: u32 = 11602;
    pub const G__the_plans_keeping_answer: u32 = 11603;
    pub const G__the_cooked_dish_freezing_answer: u32 = 11604;
    pub const G__a_chilli_in_this_line: u32 = 11605;
    pub const G_HEAT_WORDS: u32 = 11606;
    pub const G_CURRY_HEAT: u32 = 11607;
    pub const G_CURRY_NAMES: u32 = 11608;
    pub const G_CURRY_ORDER_LINE: u32 = 11609;
    pub const G__HEAT_WORDS: u32 = 11610;
    pub const G__A_FAULT_IN_THE_DISH: u32 = 11611;
    pub const G__curry_heat: u32 = 11612;
    pub const G__SHORTAGE: u32 = 11613;
    pub const G__BEAN_STEMS: u32 = 11614;
    pub const G__short_of_something_else: u32 = 11615;
    pub const G_A_COOK_CLOCK_VERB: u32 = 11616;
    pub const G_A_KEEPING_CUE: u32 = 11617;
    pub const G_A_POT_OF_CHILLI_KEEPS: u32 = 11618;
    pub const G__the_pot_keeps: u32 = 11619;
    pub const G_ENTRIES: u32 = 11620;
}


/// The vegetable's answer, or the cooked dish's when this line is only pointing at one.
///
/// "im making a chilli tonight", "how long does it need", and then "can i freeze it" was answered
/// "Freeze them whole in a bag and slice them still frozen", which is a bag of peppers, not a pot
/// of stew. The last line names nothing, so the thing being asked about is the dish the talk is
/// on, and the answer for a cooked dish is one this base already keeps: the dish's own plan
/// sentence, or the freezing table in `bot/knowledge/cooking_entries.py`. Both are imported
/// rather than said again here, and a chat with no dish in it still gets the vegetable's answer.
pub fn _the_vegetables_or_the_pot(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_vegetable_answer = a[2].clone();
    let mut v_pot_answer = a[3].clone();
    let mut v_pot = V::Undef;
    if rt::truthy(&self::_a_chilli_in_this_line(&[v_memory.clone(), v_understood.clone()])?) {
        return Ok(v_vegetable_answer.clone());
    }
    if (rt::isa(&v_memory, &[B::dict]) && rt::truthy(&self::_a_dish_in_the_chat(&[v_memory.clone(), v_understood.clone()])?)) {
        v_pot = rt::call(&v_pot_answer.clone(), &[v_memory.clone(), v_understood.clone()], &[])?;
        if (rt::isa(&v_pot, &[B::str]) && rt::truthy(&rt::strip(&v_pot)?)) {
            return Ok(v_pot.clone());
        }
    }
    return Ok(v_vegetable_answer.clone());
}
static SIG__the_vegetables_or_the_pot: rt::Sig = rt::Sig { name: "_the_vegetables_or_the_pot", params: &["memory", "understood", "vegetable_answer", "pot_answer"], positional: 4, vararg: false, kwarg: false };

/// True when the conversation is on a dish, so "it" is a pot and not a bag of peppers.
pub fn _a_dish_in_the_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let _ = rt::import_from(crate::knowledge::ID, "dishes")?;
    let r1: Result<(), rt::Exc> = 't1: {
        return Ok(V::Bool(rt::truthy(&rt::tr!('t1, crate::knowledge::dishes::dish_for(&[v_memory.clone(), v_understood.clone()])))));
        Ok(())
    };
    if let Err(e1) = r1 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__a_dish_in_the_chat: rt::Sig = rt::Sig { name: "_a_dish_in_the_chat", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The dish's own keeping sentence, for a pot the conversation is already on.
pub fn _the_plans_keeping_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let _ = rt::import_from(crate::knowledge::ID, "dishes")?;
    return Ok(crate::knowledge::dishes::follow_up(&[v_memory.clone(), v_understood.clone()])?);
}
static SIG__the_plans_keeping_answer: rt::Sig = rt::Sig { name: "_the_plans_keeping_answer", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The freezing answer for a cooked dish, from the table that keeps them all.
pub fn _the_cooked_dish_freezing_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let _ = rt::import_from(crate::knowledge::cooking_entries::ID, "freeze_cooked_answer")?;
    return Ok(crate::knowledge::cooking_entries::freeze_cooked_answer(&[v_memory.clone(), v_understood.clone()])?);
}
static SIG__the_cooked_dish_freezing_answer: rt::Sig = rt::Sig { name: "_the_cooked_dish_freezing_answer", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when this line names the vegetable rather than leaning on a dish said earlier.
pub fn _a_chilli_in_this_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&crate::knowledge::lookup::said_in_this_line(&[v_understood.clone(), v_memory.clone()])?)?;
    return Ok(V::Bool({ let mut r2 = false;
    'g2: for x3 in rt::iter(&rt::g(n::G__CHILLI_IN_THE_LINE))? {
    let v_word = x3;
    if rt::contains(&v_text, &v_word)? { r2 = true; break 'g2; }
    }
r2 }));
}
static SIG__a_chilli_in_this_line: rt::Sig = rt::Sig { name: "_a_chilli_in_this_line", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The dish's place on the menu's scale, or the whole order when the line names no dish.
pub fn _curry_heat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_said = V::Undef;
    let mut v_flat = V::Undef;
    let mut v_index = V::Undef;
    let mut v_names = V::Undef;
    let mut v_place = V::Undef;
    let mut v_name = V::Undef;
    v_words = V::list({ let mut l4: Vec<V> = Vec::new();
    for x5 in rt::iter(&{ let o6 = rt::get(&v_understood, rt::k(K + 0 /* words */))?; if rt::truthy(&o6) { o6 } else { V::list(vec![]) } })? {
    let v_word = x5;
    l4.push(rt::lower(&rt::str(&v_word))?);
    }
l4 });
    v_said = rt::method(rt::k(K + 1 /*   */), "join", &[v_words.clone()], &[])?;
    v_flat = rt::add(&rt::add(rt::k(K + 1 /*   */), &rt::lower(&rt::str(&{ let o8 = rt::get(&v_understood, rt::k(K + 4 /* clean */))?; if rt::truthy(&o8) { o8 } else { { let o7 = rt::get(&v_understood, rt::k(K + 3 /* text */))?; if rt::truthy(&o7) { o7 } else { rt::k(K + 2 /*  */).clone() } } } }))?)?, rt::k(K + 1 /*   */))?;
    v_flat = rt::b(B::re_sub, &[rt::k(K + 5 /* [^a-z0-9' ]+ */).clone(), rt::k(K + 1 /*   */).clone(), v_flat.clone()], &[])?;
    if { let mut r9 = false;
    'g9: for x10 in rt::iter(&rt::g(n::G__A_FAULT_IN_THE_DISH))? {
    let v_phrase = x10;
    if rt::contains(&v_flat, &v_phrase)? { r9 = true; break 'g9; }
    }
r9 } {
        return Ok(V::None);
    }
    'l12: for x11 in rt::iter(&rt::b(B::enumerate, &[rt::g(n::G_CURRY_HEAT)], &[])?)? {
        let w13 = x11;
        let u13 = rt::unpack(&w13, 2)?;
        v_index = u13[0].clone();
        let w14 = u13[1].clone();
        let u14 = rt::unpack(&w14, 2)?;
        v_names = u14[0].clone();
        v_place = u14[1].clone();
        'l16: for x15 in rt::iter(&v_names)? {
            v_name = x15;
            if rt::contains(&v_said, &v_name)? {
                return Ok(rt::rem(rt::k(K + 6), &V::tuple(vec![v_name.clone(), v_place.clone(), rt::g(n::G_CURRY_ORDER_LINE)]))?);
            }
        }
    }
    return Ok(rt::rem(rt::k(K + 7), &rt::g(n::G_CURRY_ORDER_LINE))?);
}
static SIG__curry_heat: rt::Sig = rt::Sig { name: "_curry_heat", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// False when the line says what it has run out of and that thing is not a bean.
pub fn _short_of_something_else(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_near = V::Undef;
    'l18: for x17 in rt::iter(&rt::method(&rt::g(n::G__SHORTAGE), "finditer", &[crate::knowledge::lookup::said_text(&[v_understood.clone()])?], &[])?)? {
        v_match = x17;
        v_near = rt::slice(&rt::split(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?, &V::None, &V::Int(3), &V::None)?;
        if !{ let mut r19 = false;
        'g19: for x20 in rt::iter(&v_near)? {
        let v_word = x20;
        if rt::truthy(&rt::method(&v_word, "startswith", &[rt::g(n::G__BEAN_STEMS)], &[])?) { r19 = true; break 'g19; }
        }
r19 } {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool(true));
}
static SIG__short_of_something_else: rt::Sig = rt::Sig { name: "_short_of_something_else", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The pot's keeping clock, or nothing when the line asks how long a pan takes to cook.
pub fn _the_pot_keeps(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o24 = rt::get(&{ let o26 = v_understood.clone(); if rt::truthy(&o26) { o26 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* clean */))?; if rt::truthy(&o24) { o24 } else { { let o21 = rt::get(&{ let o23 = v_understood.clone(); if rt::truthy(&o23) { o23 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* text */))?; if rt::truthy(&o21) { o21 } else { rt::k(K + 2 /*  */).clone() } } } }))?;
    if (rt::truthy(&rt::method(&rt::g(n::G_A_COOK_CLOCK_VERB), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_KEEPING_CUE), "search", &[v_said.clone()], &[])?)) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    return Ok(rt::g(n::G_A_POT_OF_CHILLI_KEEPS));
}
static SIG__the_pot_keeps: rt::Sig = rt::Sig { name: "_the_pot_keeps", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_lookup, rt::import_from(crate::knowledge::ID, "lookup")?);
    rt::gset(n::G_lookup, rt::import_from(crate::knowledge::ID, "lookup")?);
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_said_in_this_line, rt::import_from(crate::knowledge::lookup::ID, "said_in_this_line")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 8).clone());
    rt::gset(n::G_DISH, rt::k(K + 9).clone());
    rt::gset(n::G_COOKED, rt::k(K + 10).clone());
    rt::gset(n::G__CHILLI_IN_THE_LINE, rt::k(K + 11).clone());
    rt::gset(n::G__the_vegetables_or_the_pot, rt::def(&SIG__the_vegetables_or_the_pot, vec![], self::_the_vegetables_or_the_pot));
    rt::gset(n::G__a_dish_in_the_chat, rt::def(&SIG__a_dish_in_the_chat, vec![], self::_a_dish_in_the_chat));
    rt::gset(n::G__the_plans_keeping_answer, rt::def(&SIG__the_plans_keeping_answer, vec![], self::_the_plans_keeping_answer));
    rt::gset(n::G__the_cooked_dish_freezing_answer, rt::def(&SIG__the_cooked_dish_freezing_answer, vec![], self::_the_cooked_dish_freezing_answer));
    rt::gset(n::G__a_chilli_in_this_line, rt::def(&SIG__a_chilli_in_this_line, vec![], self::_a_chilli_in_this_line));
    rt::gset(n::G_HEAT_WORDS, rt::k(K + 12).clone());
    rt::gset(n::G_CURRY_HEAT, rt::k(K + 13).clone());
    rt::gset(n::G_CURRY_NAMES, { let mut d27 = rt::Dict::default();
    for x28 in rt::iter(&rt::g_checked(n::G_CURRY_HEAT, "CURRY_HEAT")?)? {
    let u29 = rt::unpack(&x28, 2)?;
    let v_names = u29[0].clone();
    let v__ = u29[1].clone();
    for x30 in rt::iter(&v_names)? {
    let v_name = x30;
    let (a27, b27) = (v_name.clone(), v_name.clone());
    rt::dict_put(&mut d27, a27, b27)?;
    }
    }
V::dict(d27) });
    rt::gset(n::G_CURRY_ORDER_LINE, rt::k(K + 14).clone());
    rt::gset(n::G__HEAT_WORDS, rt::k(K + 15).clone());
    rt::gset(n::G__A_FAULT_IN_THE_DISH, rt::k(K + 16).clone());
    rt::gset(n::G__curry_heat, rt::def(&SIG__curry_heat, vec![], self::_curry_heat));
    rt::gset(n::G__SHORTAGE, rt::pattern(rt::k(K + 17), &V::Int(0))?);
    rt::gset(n::G__BEAN_STEMS, rt::k(K + 18).clone());
    rt::gset(n::G__short_of_something_else, rt::def(&SIG__short_of_something_else, vec![], self::_short_of_something_else));
    rt::gset(n::G_A_COOK_CLOCK_VERB, rt::pattern(rt::k(K + 19), &V::Int(0))?);
    rt::gset(n::G_A_KEEPING_CUE, rt::pattern(rt::k(K + 20), &V::Int(0))?);
    rt::gset(n::G_A_POT_OF_CHILLI_KEEPS, rt::k(K + 21).clone());
    rt::gset(n::G__the_pot_keeps, rt::def(&SIG__the_pot_keeps, vec![], self::_the_pot_keeps));
    rt::gset(n::G_ENTRIES, V::tuple(vec![crate::knowledge::lookup::entry(&[rt::k(K + 22 /* chilli-keep */).clone(), rt::k(K + 23).clone(), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    Ok(self::_the_vegetables_or_the_pot(&[v_memory.clone(), v_understood.clone(), rt::k(K + 24).clone(), rt::g(n::G__the_plans_keeping_answer)])?)
}) }, rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_DISH, "DISH")?, &rt::g_checked(n::G_HEAT_WORDS, "HEAT_WORDS")?)?, rt::k(K + 25))?, &rt::g_checked(n::G_COOKED, "COOKED")?)?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 26 /* chilli-pot-keep */).clone(), rt::k(K + 27).clone(), rt::g(n::G__the_pot_keeps), rt::k(K + 28).clone(), V::Int(1), rt::k(K + 29).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 30 /* curry-heat */).clone(), V::tuple(vec![rt::k(K + 31).clone(), rt::g_checked(n::G__HEAT_WORDS, "_HEAT_WORDS")?]), rt::g(n::G__curry_heat), rt::k(K + 32).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 33 /* curry-yoghurt */).clone(), rt::k(K + 34).clone(), rt::k(K + 35).clone(), rt::k(K + 36).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 37 /* chilli-freeze */).clone(), rt::k(K + 38).clone(), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    Ok(self::_the_vegetables_or_the_pot(&[v_memory.clone(), v_understood.clone(), rt::k(K + 39).clone(), rt::g(n::G__the_cooked_dish_freezing_answer)])?)
}) }, rt::add(&rt::add(&rt::g_checked(n::G_DISH, "DISH")?, rt::k(K + 40))?, &rt::g_checked(n::G_COOKED, "COOKED")?)?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 41 /* chilli-dry */).clone(), rt::k(K + 42).clone(), rt::k(K + 43).clone(), rt::add(&rt::g_checked(n::G_DISH, "DISH")?, rt::k(K + 44))?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 45 /* chilli-vegetable */).clone(), rt::k(K + 46).clone(), rt::k(K + 47).clone(), rt::add(&rt::g_checked(n::G_DISH, "DISH")?, rt::k(K + 48))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 49 /* chilli-eye */).clone(), rt::k(K + 50).clone(), rt::k(K + 51).clone(), rt::g_checked(n::G_DISH, "DISH")?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 52 /* chilli-substitute */).clone(), rt::k(K + 53).clone(), rt::k(K + 54).clone(), rt::add(&rt::g_checked(n::G_DISH, "DISH")?, rt::k(K + 55))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 56 /* chilli-oil */).clone(), rt::k(K + 57).clone(), rt::k(K + 58).clone(), rt::add(&rt::g_checked(n::G_DISH, "DISH")?, rt::k(K + 59))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 60 /* chilli-beans */).clone(), rt::k(K + 61).clone(), rt::k(K + 62).clone(), rt::k(K + 63).clone(), V::Int(6), rt::k(K + 64).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__short_of_something_else), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
