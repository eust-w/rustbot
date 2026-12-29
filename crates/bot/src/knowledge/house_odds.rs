//! Generated from `bot/knowledge/house_odds.py` by tools/py2rs.py.
//!
//! Everyday house questions that a row that nearly fitted answered instead.
//!
//! Each one had an answer on the day it was written, and each was the wrong one:
//!
//!   how do i get a coffee stain out of a mug   "Measure it by the mug: two level tablespoons of
//!                                               ground coffee per 200ml" - brewing, not cleaning
//!   tea stains in my mug                       "Blot up as much as you can with kitchen paper" -
//!                                               there is nothing to blot inside a mug
//!   my mug is stained inside                   "Got it - your mug is stained inside."
//!   how do i clean a greasy cooker hood        the noise answer, because the row keyed the noise
//!                                               and filter words and not the grease
//!   how do i stop my watch strap smelling      "A jeweller fits a new strap while you wait" -
//!                                               replacing a strap that wants washing
//!   my football kit is covered in mud          "Start with very little: trainers or astro boots,
//!                                               shorts or leggings" - the kit list
//!   how many tiles do i need for a floor       "Got it. Is there anything you'd like a hand
//!                                               with?" - a sum is not a job to explain
//!
//! The rows live here rather than in cleaning.py, clothing.py and home.py because those tables are
//! where the competing rows are: a new row beside them is where the question is decided, and it
//! costs one import in answers.py and nothing on a line it does not know.
//!
//! The thread through the cleaning rows is that the thing is not ruined, it is dirty, and the
//! stuff to clean it with is already in the kitchen. The answer says what the dirt is in the first
//! sentence, because that is what tells a person the fix will work.
//!
//! The tiles row is here for the other half of the same reason: what a person wants is a number,
//! and the rows that nearly fitted answer with a method, a price or a shrug. It gives the sum and
//! the two per cent figures that make it right, because a tile count is the one thing in this file
//! a person cannot work out from the answer to a different question.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 194;
const K: u32 = 33004;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 17153;
    pub const G_entry: u32 = 17154;
    pub const G_ANSWERS: u32 = 17155;
    pub const G_MUG_WORDS: u32 = 17156;
    pub const G_HOOD_NOISE_WORDS: u32 = 17157;
    pub const G_HOOD_GREASE_TEXT: u32 = 17158;
    pub const G_HOOD_NOISE_TEXT: u32 = 17159;
    pub const G__hood_reply: u32 = 17160;
    pub const G__STRAP: u32 = 17161;
    pub const G__SOAKING: u32 = 17162;
    pub const G__a_strap_not_the_device: u32 = 17163;
    pub const G__THE_MACHINE: u32 = 17164;
    pub const G__THE_PLUMBING: u32 = 17165;
    pub const G__the_machine_its_own_bang: u32 = 17166;
    pub const G_ENTRIES: u32 = 17167;
}


/// The grease answer for a grease question, the noise answer for a noise one.
pub fn _hood_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    v_words = rt::b(B::set, &[{ let o1 = rt::get(&{ let o3 = v_understood.clone(); if rt::truthy(&o3) { o3 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* words */))?; if rt::truthy(&o1) { o1 } else { rt::k(K + 0).clone() } }], &[])?;
    if rt::meets(&v_words, &rt::g(n::G_HOOD_NOISE_WORDS))? {
        return Ok(rt::g(n::G_HOOD_NOISE_TEXT));
    }
    return Ok(rt::g(n::G_HOOD_GREASE_TEXT));
}
static SIG__hood_reply: rt::Sig = rt::Sig { name: "_hood_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True for the strap itself; False for a watch that got washed or wet.
pub fn _a_strap_not_the_device(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o4 = rt::get(&{ let o6 = v_understood.clone(); if rt::truthy(&o6) { o6 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o4) { o4 } else { rt::k(K + 2 /*  */).clone() } }))?;
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__STRAP), "search", &[v_text.clone()], &[])?) || !rt::truthy(&rt::method(&rt::g(n::G__SOAKING), "search", &[v_text.clone()], &[])?))));
}
static SIG__a_strap_not_the_device: rt::Sig = rt::Sig { name: "_a_strap_not_the_device", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _the_machine_its_own_bang(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory_or_understood = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_read = V::Undef;
    let mut v_words = V::Undef;
    v_read = if !rt::is_none(&v_understood) { v_understood.clone() } else { v_memory_or_understood.clone() };
    v_words = rt::add(&rt::add(rt::k(K + 4 /*   */), &rt::method(rt::k(K + 4 /*   */), "join", &[{ let o7 = rt::get(&{ let o9 = v_read.clone(); if rt::truthy(&o9) { o9 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* words */))?; if rt::truthy(&o7) { o7 } else { rt::k(K + 0).clone() } }], &[])?)?, rt::k(K + 4 /*   */))?;
    if !{ let mut r10 = false;
    'g10: for x11 in rt::iter(&rt::g(n::G__THE_MACHINE))? {
    let v_machine = x11;
    if rt::contains(&v_words, &{ let mut s12 = String::new(); s12.push_str(" "); rt::push_str(&mut s12, &v_machine); s12.push_str(" "); V::from(s12) })? { r10 = true; break 'g10; }
    }
r10 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!{ let mut r13 = false;
    'g13: for x14 in rt::iter(&rt::g(n::G__THE_PLUMBING))? {
    let v_part = x14;
    if rt::contains(&v_words, &{ let mut s15 = String::new(); s15.push_str(" "); rt::push_str(&mut s15, &v_part); s15.push_str(" "); V::from(s15) })? { r13 = true; break 'g13; }
    }
r13 }));
}
static SIG__the_machine_its_own_bang: rt::Sig = rt::Sig { name: "_the_machine_its_own_bang", params: &["memory_or_understood", "understood"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 5).clone());
    rt::gset(n::G_MUG_WORDS, rt::k(K + 6).clone());
    rt::gset(n::G_HOOD_NOISE_WORDS, rt::b(B::frozenset, &[rt::k(K + 7).clone()], &[])?);
    rt::gset(n::G_HOOD_GREASE_TEXT, rt::k(K + 8).clone());
    rt::gset(n::G_HOOD_NOISE_TEXT, rt::k(K + 9).clone());
    rt::gset(n::G__hood_reply, rt::def(&SIG__hood_reply, vec![], self::_hood_reply));
    rt::gset(n::G__STRAP, rt::pattern(rt::k(K + 10 /* \\b(?:strap|straps|band|bands|wristband|collar)\\b */), &V::Int(2))?);
    rt::gset(n::G__SOAKING, rt::pattern(rt::k(K + 11), &V::Int(2))?);
    rt::gset(n::G__a_strap_not_the_device, rt::def(&SIG__a_strap_not_the_device, vec![], self::_a_strap_not_the_device));
    rt::gset(n::G__THE_MACHINE, rt::k(K + 12).clone());
    rt::gset(n::G__THE_PLUMBING, rt::k(K + 13).clone());
    rt::gset(n::G__the_machine_its_own_bang, rt::def(&SIG__the_machine_its_own_bang, vec![V::Undef, V::None], self::_the_machine_its_own_bang));
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 14 /* loft-ladder */).clone(), rt::k(K + 15).clone(), rt::k(K + 16).clone(), rt::k(K + 17).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 18 /* loft-boarding */).clone(), rt::k(K + 19).clone(), rt::k(K + 20).clone(), rt::k(K + 21).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 22 /* mug-stain */).clone(), V::tuple(vec![rt::g_checked(n::G_MUG_WORDS, "MUG_WORDS")?, rt::k(K + 23).clone()]), rt::k(K + 24).clone(), rt::k(K + 25).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 26 /* hood-grease */).clone(), rt::k(K + 27).clone(), rt::g(n::G__hood_reply), rt::k(K + 28).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 29 /* watch-strap-smell */).clone(), rt::k(K + 30).clone(), rt::k(K + 31).clone(), rt::k(K + 32).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_strap_not_the_device), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 33 /* mud-on-a-kit */).clone(), rt::k(K + 34).clone(), rt::k(K + 35).clone(), rt::k(K + 36).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 37 /* radiator-remove */).clone(), rt::k(K + 38).clone(), rt::k(K + 39).clone(), rt::k(K + 40).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 41 /* water-hammer */).clone(), rt::k(K + 42).clone(), rt::k(K + 43).clone(), rt::k(K + 44).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok(V::Bool(!rt::truthy(&self::_the_machine_its_own_bang(&[v_understood.clone(), V::None])?)))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 45 /* downpipe-blocked */).clone(), rt::k(K + 46).clone(), rt::k(K + 47).clone(), rt::k(K + 48).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 49 /* find-a-stud */).clone(), rt::k(K + 50).clone(), rt::k(K + 51).clone(), rt::k(K + 52).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 53 /* boiler-relight */).clone(), rt::k(K + 54).clone(), rt::k(K + 55).clone(), rt::k(K + 56).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 57 /* tiles-quantity */).clone(), rt::k(K + 58).clone(), rt::k(K + 59).clone(), rt::k(K + 60).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 61 /* lintel */).clone(), rt::k(K + 62).clone(), rt::k(K + 63).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(true), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 64 /* joist */).clone(), rt::k(K + 65).clone(), rt::k(K + 66).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(true), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 67 /* rcd */).clone(), rt::k(K + 68).clone(), rt::k(K + 69).clone(), rt::k(K + 70).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(true), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
