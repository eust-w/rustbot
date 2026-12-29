//! Generated from `bot/knowledge/rice.py` by tools/py2rs.py.
//!
//! Rice, on its own: which sort for a dish, and what stands in for what.
//!
//! Rice was the one everyday food where main gave the same answer to every question. Asking about
//! the rice for a paella got "Try egg fried rice: fry cold cooked rice in hot oil for 5 minutes...",
//! asking whether brown rice could stand in for white got a paragraph on fibre, and
//! "can i use arborio instead of risotto rice" got "That's beyond what I know well, sorry."
//!
//! The differences are real and they are two numbers each - how much water, how long - so they live
//! here as one table of sorts. A question about a swap or about a dish asks for the two numbers of
//! the sort that is coming out of the cupboard, so one table answers every way of asking it.
//!
//! This is its own domain rather than a part of bot/knowledge/cooking.py: the cooking table is the
//! busiest list in the repository, and bot/knowledge/__init__.py takes a domain as one file with
//! ENTRIES and ANSWERS.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 254;
const K: u32 = 43479;

/// Where this module keeps its names.
pub mod n {
    pub const G_entry: u32 = 20698;
    pub const G_ANSWERS: u32 = 20699;
    pub const G_SORTS: u32 = 20700;
    pub const G_NAMES: u32 = 20701;
    pub const G_DISHE_DEFAULT: u32 = 20702;
    pub const G_DISHES: u32 = 20703;
    pub const G_ANY_SORT: u32 = 20704;
    pub const G_SWAP_ASK: u32 = 20705;
    pub const G_DISH_ASK: u32 = 20706;
    pub const G_NOT_A_SWAP: u32 = 20707;
    pub const G__said: u32 = 20708;
    pub const G__sort_named: u32 = 20709;
    pub const G__dish_recent: u32 = 20710;
    pub const G__dish_named: u32 = 20711;
    pub const G__swap: u32 = 20712;
    pub const G__dish: u32 = 20713;
    pub const G__swap_reply: u32 = 20714;
    pub const G__dish_reply: u32 = 20715;
    pub const G_ENTRIES: u32 = 20716;
}


/// The line as one lowercase string, for the dish names, which are phrases.
pub fn _said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::str(&{ let o1 = rt::get(&{ let o3 = v_understood.clone(); if rt::truthy(&o3) { o3 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* clean */))?; if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } });
    if !rt::truthy(&v_said) {
        v_said = rt::method(rt::k(K + 2 /*   */), "join", &[{ let o4 = rt::get(&{ let o6 = v_understood.clone(); if rt::truthy(&o6) { o6 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* words */))?; if rt::truthy(&o4) { o4 } else { V::list(vec![]) } }], &[])?;
    }
    return Ok(rt::add(&rt::add(rt::k(K + 2 /*   */), &rt::lower(&v_said)?)?, rt::k(K + 2 /*   */))?);
}
static SIG__said: rt::Sig = rt::Sig { name: "_said", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Every sort the line names, in the order the line names them.
///
/// The order matters: in "can i use jasmine instead of basmati" the jasmine is what the person
/// is holding and the basmati is what it has to replace, so the first one named is the one the
/// reply has to describe.
pub fn _sort_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_names = a[1].clone();
    let mut v_found = V::Undef;
    let mut v_key = V::Undef;
    let mut v_words = V::Undef;
    let mut v_at = V::Undef;
    let mut v_word = V::Undef;
    let mut v_form = V::Undef;
    let mut v_where = V::Undef;
    v_found = V::list(vec![]);
    'l9: for x7 in rt::iter(&rt::method(&{ let o8 = v_names.clone(); if rt::truthy(&o8) { o8 } else { rt::g(n::G_NAMES) } }, "items", &[], &[])?)? {
        let w10 = x7;
        let u10 = rt::unpack(&w10, 2)?;
        v_key = u10[0].clone();
        v_words = u10[1].clone();
        v_at = V::int(rt::len(&v_said)?);
        'l12: for x11 in rt::iter(&v_words)? {
            v_word = x11;
            'l14: for x13 in rt::iter(&V::tuple(vec![rt::add(&rt::add(rt::k(K + 2 /*   */), &v_word)?, rt::k(K + 2 /*   */))?, rt::add(&rt::add(rt::k(K + 2 /*   */), &v_word)?, rt::k(K + 4 /* s  */))?]))? {
                v_form = x13;
                v_where = rt::method(&v_said, "find", &[v_form.clone()], &[])?;
                if (rt::ge(&v_where, &V::Int(0))? && rt::lt(&v_where, &v_at)?) {
                    v_at = v_where.clone();
                    break 'l14;
                }
            }
        }
        if rt::lt(&v_at, &V::int(rt::len(&v_said)?))? {
            let _ = rt::method(&v_found, "append", &[V::tuple(vec![v_at.clone(), v_key.clone()])], &[])?;
        }
    }
    return Ok(V::list({ let mut l15: Vec<V> = Vec::new();
    for x16 in rt::iter(&rt::b(B::sorted, &[v_found.clone()], &[])?)? {
    let u17 = rt::unpack(&x16, 2)?;
    let v__ = u17[0].clone();
    let v_key = u17[1].clone();
    l15.push(v_key.clone());
    }
l15 }));
}
static SIG__sort_named: rt::Sig = rt::Sig { name: "_sort_named", params: &["said", "names"], positional: 2, vararg: false, kwarg: false };

/// The dish the last few turns were about, for a follow-up that names no dish of its own.
///
/// "im making a paella tonight" then "what rice should i use" is one question in two lines: the
/// second turn has no dish word in it at all, so without this it got cooking.py's plain rice pan
/// method and the paella was lost.
pub fn _dish_recent(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_dish = V::Undef;
    let mut v_dish_word = V::Undef;
    'l22: for x18 in rt::iter(&rt::b(B::reversed, &[rt::slice(&{ let o19 = rt::get(&{ let o21 = v_memory.clone(); if rt::truthy(&o21) { o21 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* turns */))?; if rt::truthy(&o19) { o19 } else { V::list(vec![]) } }, &V::Int(-4), &V::None, &V::None)?], &[])?)? {
        v_turn = x18;
        v_said = rt::add(&rt::add(rt::k(K + 2 /*   */), &rt::lower(&rt::str(&{ let o23 = rt::get(&v_turn, rt::k(K + 6 /* user */))?; if rt::truthy(&o23) { o23 } else { rt::k(K + 0 /*  */).clone() } }))?)?, rt::k(K + 2 /*   */))?;
        let w24 = self::_dish_named(&[v_said.clone()])?;
        let u24 = rt::unpack(&w24, 2)?;
        v_dish = u24[0].clone();
        v_dish_word = u24[1].clone();
        if rt::truthy(&v_dish) {
            return Ok(V::tuple(vec![v_dish.clone(), v_dish_word.clone()]));
        }
    }
    return Ok(rt::k(K + 7).clone());
}
static SIG__dish_recent: rt::Sig = rt::Sig { name: "_dish_recent", params: &["memory"], positional: 1, vararg: false, kwarg: false };

pub fn _dish_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_sort = V::Undef;
    let mut v_word = V::Undef;
    'l26: for x25 in rt::iter(&rt::g(n::G_DISHES))? {
        let w27 = x25;
        let u27 = rt::unpack(&w27, 2)?;
        v_words = u27[0].clone();
        v_sort = u27[1].clone();
        'l29: for x28 in rt::iter(&v_words)? {
            v_word = x28;
            if (rt::contains(&v_said, &rt::add(&rt::add(rt::k(K + 2 /*   */), &v_word)?, rt::k(K + 2 /*   */))?)? || rt::contains(&v_said, &rt::add(&rt::add(rt::k(K + 2 /*   */), &v_word)?, rt::k(K + 4 /* s  */))?)?) {
                return Ok(V::tuple(vec![v_sort.clone(), v_word.clone()]));
            }
        }
    }
    return Ok(rt::k(K + 7).clone());
}
static SIG__dish_named: rt::Sig = rt::Sig { name: "_dish_named", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// One sort standing in for another, or one sort named for a dish: the numbers that change.
pub fn _swap(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_named = V::Undef;
    let mut v_dish = V::Undef;
    let mut v_dish_word = V::Undef;
    let mut v_wanted_for_dish = V::Undef;
    let mut v_held = V::Undef;
    let mut v_wanted = V::Undef;
    let mut v_h = V::Undef;
    let mut v_w = V::Undef;
    v_said = self::_said(&[v_understood.clone()])?;
    v_named = self::_sort_named(&[v_said.clone(), V::None])?;
    let w30 = self::_dish_named(&[v_said.clone()])?;
    let u30 = rt::unpack(&w30, 2)?;
    v_dish = u30[0].clone();
    v_dish_word = u30[1].clone();
    if (!rt::truthy(&v_dish) && (rt::truthy(&v_named) || rt::truthy(&rt::index(&self::_dish_recent(&[v_memory.clone()])?, &V::Int(0))?))) {
        let w31 = self::_dish_recent(&[v_memory.clone()])?;
        let u31 = rt::unpack(&w31, 2)?;
        v_dish = u31[0].clone();
        v_dish_word = u31[1].clone();
    }
    v_wanted_for_dish = rt::method(&rt::g(n::G_SORTS), "get", &[v_dish.clone(), V::dict(rt::Dict::default())], &[])?;
    if (rt::gt(&V::int(rt::len(&v_named)?), &V::Int(1))? && !rt::eq(&rt::index(&v_named, &V::Int(0))?, &rt::index(&v_named, &V::Int(1))?)) {
        let p33_0 = rt::index(&v_named, &V::Int(0))?;
        let p33_1 = rt::index(&v_named, &V::Int(1))?;
        v_held = p33_0;
        v_wanted = p33_1;
        let p34_0 = rt::index(&rt::g(n::G_SORTS), &v_held)?;
        let p34_1 = rt::index(&rt::g(n::G_SORTS), &v_wanted)?;
        v_h = p34_0;
        v_w = p34_1;
        if rt::eq(&V::tuple(vec![rt::index(&v_h, rt::k(K + 8 /* water */))?, rt::index(&v_h, rt::k(K + 9 /* time */))?]), &V::tuple(vec![rt::index(&v_w, rt::k(K + 8 /* water */))?, rt::index(&v_w, rt::k(K + 9 /* time */))?])) {
            return Ok(rt::rem(rt::k(K + 10), &V::tuple(vec![rt::method(&rt::index(&v_h, rt::k(K + 11 /* label */))?, "capitalize", &[], &[])?, rt::index(&v_w, rt::k(K + 11 /* label */))?, rt::index(&v_h, rt::k(K + 8 /* water */))?, rt::index(&v_h, rt::k(K + 9 /* time */))?, rt::index(&v_h, rt::k(K + 12 /* what */))?]))?);
        }
        return Ok(rt::rem(rt::k(K + 13), &V::tuple(vec![rt::method(&rt::index(&v_h, rt::k(K + 11 /* label */))?, "capitalize", &[], &[])?, rt::index(&v_w, rt::k(K + 11 /* label */))?, rt::index(&v_h, rt::k(K + 8 /* water */))?, rt::index(&v_h, rt::k(K + 9 /* time */))?, rt::index(&v_w, rt::k(K + 11 /* label */))?, rt::index(&v_w, rt::k(K + 8 /* water */))?, rt::index(&v_w, rt::k(K + 9 /* time */))?, rt::index(&v_h, rt::k(K + 12 /* what */))?]))?);
    }
    if (rt::truthy(&v_dish) && (!rt::truthy(&v_named) || rt::eq(&rt::index(&v_named, &V::Int(0))?, &v_dish))) {
        v_w = v_wanted_for_dish.clone();
        v_said = rt::rem(rt::k(K + 14 /* For %s, %s is the one: %s, %s. It is %s. */), &V::tuple(vec![v_dish_word.clone(), rt::index(&v_w, rt::k(K + 11 /* label */))?, rt::index(&v_w, rt::k(K + 8 /* water */))?, rt::index(&v_w, rt::k(K + 9 /* time */))?, rt::index(&v_w, rt::k(K + 12 /* what */))?]))?;
        if rt::truthy(&rt::get(&v_w, rt::k(K + 15 /* stands_in */))?) {
            let z35 = rt::add(rt::k(K + 2 /*   */), &rt::index(&v_w, rt::k(K + 15 /* stands_in */))?)?;
            rt::iadd(&mut v_said, &z35)?;
        }
        return Ok(v_said.clone());
    }
    if (rt::truthy(&v_dish) && rt::truthy(&v_named)) {
        v_held = rt::index(&v_named, &V::Int(0))?;
        let p36_0 = rt::index(&rt::g(n::G_SORTS), &v_held)?;
        let p36_1 = v_wanted_for_dish.clone();
        v_h = p36_0;
        v_w = p36_1;
        return Ok(rt::rem(rt::k(K + 16), &V::tuple(vec![rt::index(&v_h, rt::k(K + 11 /* label */))?, v_dish_word.clone(), rt::index(&v_w, rt::k(K + 11 /* label */))?, rt::index(&v_w, rt::k(K + 8 /* water */))?, rt::index(&v_w, rt::k(K + 9 /* time */))?, rt::method(&rt::index(&v_w, rt::k(K + 11 /* label */))?, "capitalize", &[], &[])?, rt::index(&v_w, rt::k(K + 12 /* what */))?, rt::index(&v_h, rt::k(K + 11 /* label */))?, rt::index(&v_h, rt::k(K + 12 /* what */))?]))?);
    }
    if rt::truthy(&v_dish) {
        v_w = v_wanted_for_dish.clone();
        v_said = rt::rem(rt::k(K + 14 /* For %s, %s is the one: %s, %s. It is %s. */), &V::tuple(vec![v_dish_word.clone(), rt::index(&v_w, rt::k(K + 11 /* label */))?, rt::index(&v_w, rt::k(K + 8 /* water */))?, rt::index(&v_w, rt::k(K + 9 /* time */))?, rt::index(&v_w, rt::k(K + 12 /* what */))?]))?;
        if rt::truthy(&rt::get(&v_w, rt::k(K + 15 /* stands_in */))?) {
            let z37 = rt::add(rt::k(K + 2 /*   */), &rt::index(&v_w, rt::k(K + 15 /* stands_in */))?)?;
            rt::iadd(&mut v_said, &z37)?;
        }
        return Ok(v_said.clone());
    }
    if !rt::truthy(&v_named) {
        return Ok(rt::rem(rt::k(K + 17), &V::tuple(vec![rt::index(&rt::index(&rt::g(n::G_SORTS), rt::k(K + 18 /* long grain */))?, rt::k(K + 8 /* water */))?, rt::index(&rt::index(&rt::g(n::G_SORTS), rt::k(K + 18 /* long grain */))?, rt::k(K + 9 /* time */))?, rt::index(&rt::index(&rt::g(n::G_SORTS), rt::k(K + 19 /* brown */))?, rt::k(K + 8 /* water */))?, rt::index(&rt::index(&rt::g(n::G_SORTS), rt::k(K + 19 /* brown */))?, rt::k(K + 9 /* time */))?]))?);
    }
    v_held = rt::index(&v_named, &V::Int(0))?;
    v_h = rt::index(&rt::g(n::G_SORTS), &v_held)?;
    return Ok(rt::rem(rt::k(K + 20 /* %s works in place of white rice: %s, %s. It is %s. */), &V::tuple(vec![rt::method(&rt::index(&v_h, rt::k(K + 11 /* label */))?, "capitalize", &[], &[])?, rt::index(&v_h, rt::k(K + 8 /* water */))?, rt::index(&v_h, rt::k(K + 9 /* time */))?, rt::index(&v_h, rt::k(K + 12 /* what */))?]))?);
}
static SIG__swap: rt::Sig = rt::Sig { name: "_swap", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Which sort a named dish wants, and the numbers for it.
pub fn _dish(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    return Ok(self::_swap(&[v_memory.clone(), v_understood.clone()])?);
}
static SIG__dish: rt::Sig = rt::Sig { name: "_dish", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _swap_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    return Ok(self::_swap(&[v_memory.clone(), v_understood.clone()])?);
}
static SIG__swap_reply: rt::Sig = rt::Sig { name: "_swap_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _dish_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    return Ok(self::_swap(&[v_memory.clone(), v_understood.clone()])?);
}
static SIG__dish_reply: rt::Sig = rt::Sig { name: "_dish_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 21).clone());
    rt::gset(n::G_SORTS, rt::k(K + 22).clone());
    rt::gset(n::G_NAMES, rt::k(K + 23).clone());
    rt::gset(n::G_DISHE_DEFAULT, V::None);
    rt::gset(n::G_DISHES, rt::k(K + 24).clone());
    rt::gset(n::G_ANY_SORT, rt::k(K + 25).clone());
    rt::gset(n::G_SWAP_ASK, rt::k(K + 26).clone());
    rt::gset(n::G_DISH_ASK, rt::k(K + 27).clone());
    rt::gset(n::G_NOT_A_SWAP, rt::k(K + 28).clone());
    rt::gset(n::G__said, rt::def(&SIG__said, vec![], self::_said));
    rt::gset(n::G__sort_named, rt::def(&SIG__sort_named, vec![V::Undef, V::None], self::_sort_named));
    rt::gset(n::G__dish_recent, rt::def(&SIG__dish_recent, vec![], self::_dish_recent));
    rt::gset(n::G__dish_named, rt::def(&SIG__dish_named, vec![], self::_dish_named));
    rt::gset(n::G__swap, rt::def(&SIG__swap, vec![], self::_swap));
    rt::gset(n::G__dish, rt::def(&SIG__dish, vec![], self::_dish));
    rt::gset(n::G__swap_reply, rt::def(&SIG__swap_reply, vec![], self::_swap_reply));
    rt::gset(n::G__dish_reply, rt::def(&SIG__dish_reply, vec![], self::_dish_reply));
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 29 /* rice-swap */).clone(), V::tuple(vec![rt::g_checked(n::G_ANY_SORT, "ANY_SORT")?, rt::b(B::tuple, &[rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?], &[])?]), rt::g(n::G__swap_reply), rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 30 /* rice-for-dish */).clone(), V::tuple(vec![rt::k(K + 31).clone(), rt::b(B::tuple, &[rt::g_checked(n::G_DISH_ASK, "DISH_ASK")?], &[])?]), rt::g(n::G__dish_reply), rt::add(&rt::g_checked(n::G_NOT_A_SWAP, "NOT_A_SWAP")?, rt::k(K + 32))?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
