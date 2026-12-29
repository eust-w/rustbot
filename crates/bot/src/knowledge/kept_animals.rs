//! Generated from `bot/knowledge/kept_animals.py` by tools/py2rs.py.
//!
//! An animal somebody keeps is a pet, not a cut of meat.
//!
//! The pantry answers a staple by name and the storage rows answer a "keep", so the lines about a
//! kept animal were answered as if it were dinner: "how do i look after a rabbit" got the braise
//! ("a rabbit wants either a long braise or a fast roast"), "what do i feed a rabbit" a method for
//! cooking one, "how do i keep chickens" the shelf life of cooked chicken, "how do i look after a
//! duck" the watering of a houseplant, and "how do i look after a goat" a punt.
//!
//! What makes the line a keeper's is the pair: an animal people keep, and one of the care words that
//! belongs to keeping it. Each animal has its own basics card - what to house it in, what to feed it
//! and the one thing a new keeper gets wrong - and the pan words are stood aside so "how do i cook a
//! rabbit" and "rabbit stew" stay with the kitchen.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 205;
const K: u32 = 33559;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 17457;
    pub const G_entry: u32 = 17458;
    pub const G__KEEPING_ASKS: u32 = 17459;
    pub const G__KEEPING_AVOID: u32 = 17460;
    pub const G__AVOID: u32 = 17461;
    pub const G__ASKS: u32 = 17462;
    pub const G_keeping_an_animal: u32 = 17463;
    pub const G_ANIMALS: u32 = 17464;
    pub const G__ALL_NAMES: u32 = 17465;
    pub const G_ENTRIES: u32 = 17466;
}


/// True when the line asks how to keep an animal, rather than how to cook one.
///
/// how do i look after a rabbit   -> a keeper's question, not the braise
/// what do i feed a rabbit        -> a keeper's question
/// how do i keep chickens         -> not the shelf life of cooked chicken
/// how do i cook a rabbit         -> the kitchen keeps this line
/// rabbit stew                    -> and this one
/// how long can i keep chicken in the fridge -> cooked chicken, not a hen
pub fn keeping_an_animal(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_text = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_said = { let o2 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o2) { o2 } else { { let o1 = rt::get(&v_understood, rt::k(K + 1 /* clean */))?; if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } } } };
    if !rt::truthy(&v_said) {
        v_said = rt::method(rt::k(K + 3 /*   */), "join", &[{ let o3 = rt::get(&v_understood, rt::k(K + 5 /* words */))?; if rt::truthy(&o3) { o3 } else { rt::k(K + 4).clone() } }], &[])?;
    }
    v_text = rt::lower(&rt::str(&v_said))?;
    if !rt::truthy(&v_text) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__AVOID), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__ASKS), "search", &[v_text.clone()], &[])?)));
}
static SIG_keeping_an_animal: rt::Sig = rt::Sig { name: "keeping_an_animal", params: &["understood"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G__KEEPING_ASKS, rt::k(K + 6).clone());
    rt::gset(n::G__KEEPING_AVOID, rt::k(K + 7).clone());
    rt::gset(n::G__AVOID, rt::pattern(&rt::add(&rt::add(rt::k(K + 8 /* \\b(?: */), &rt::join(rt::k(K + 9 /* | */), { let mut l4: Vec<V> = Vec::new();
    for x5 in rt::iter(&rt::g_checked(n::G__KEEPING_AVOID, "_KEEPING_AVOID")?)? {
    let v_word = x5;
    l4.push(rt::b(B::re_escape, &[v_word.clone()], &[])?);
    }
l4 })?)?, rt::k(K + 10 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G__ASKS, rt::pattern(&rt::add(&rt::add(rt::k(K + 8 /* \\b(?: */), &rt::join(rt::k(K + 9 /* | */), { let mut l6: Vec<V> = Vec::new();
    for x7 in rt::iter(&rt::g_checked(n::G__KEEPING_ASKS, "_KEEPING_ASKS")?)? {
    let v_word = x7;
    l6.push(rt::b(B::re_escape, &[v_word.clone()], &[])?);
    }
l6 })?)?, rt::k(K + 10 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G_keeping_an_animal, rt::def(&SIG_keeping_an_animal, vec![], self::keeping_an_animal));
    rt::gset(n::G_ANIMALS, rt::k(K + 11).clone());
    rt::gset(n::G__ALL_NAMES, V::list({ let mut l8: Vec<V> = Vec::new();
    for x9 in rt::iter(&rt::g_checked(n::G_ANIMALS, "ANIMALS")?)? {
    let u10 = rt::unpack(&x9, 4)?;
    let v_names = u10[0].clone();
    let v__card = u10[1].clone();
    let v__reply = u10[2].clone();
    let v__extra = u10[3].clone();
    for x11 in rt::iter(&v_names)? {
    let v_name = x11;
    if !rt::gt(&V::int(rt::len(&v_name)?), &V::Int(3))? { continue; }
    l8.push(v_name.clone());
    }
    }
l8 }));
    rt::gset(n::G_ENTRIES, V::list({ let mut l12: Vec<V> = Vec::new();
    for x13 in rt::iter(&rt::g_checked(n::G_ANIMALS, "ANIMALS")?)? {
    let u14 = rt::unpack(&x13, 4)?;
    let v_names = u14[0].clone();
    let v_card = u14[1].clone();
    let v_reply = u14[2].clone();
    let v_extra = u14[3].clone();
    l12.push(crate::knowledge::lookup::entry(&[v_card.clone(), V::tuple(vec![v_names.clone(), rt::g_checked(n::G__KEEPING_ASKS, "_KEEPING_ASKS")?]), v_reply.clone(), rt::add(&rt::add(&rt::g_checked(n::G__KEEPING_AVOID, "_KEEPING_AVOID")?, &rt::b(B::tuple, &[v_extra.clone()], &[])?)?, &V::tuple({ let mut l15: Vec<V> = Vec::new();
    for x16 in rt::iter(&rt::g_checked(n::G__ALL_NAMES, "_ALL_NAMES")?)? {
    let v_name = x16;
    if !!rt::contains(&v_names, &v_name)? { continue; }
    l15.push(v_name.clone());
    }
l15 }))?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G_keeping_an_animal), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
    }
l12 }));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
