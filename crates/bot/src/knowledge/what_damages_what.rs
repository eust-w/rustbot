//! Generated from `bot/knowledge/what_damages_what.py` by tools/py2rs.py.
//!
//! A thing put on another thing: bleach on a mattress, vinegar on granite.
//!
//! The everyday question of this shape is "can i use <product> on <surface>", and the bot had no
//! row of that shape at all: every cleaning row asks what the *job* is ("how do i clean a mattress",
//! "how do i get a stain out of the sofa"), so a line that names a product and a surface skipped all
//! of them and landed on whatever row held one of the two words:
//!
//!     can i use bleach on a mattress          -> how to bleach white cotton
//!     can i use vinegar on a phone screen     -> how much screen time for children
//!     can i use a metal scourer on a non stick pan -> why food tastes of metal
//!     can i use white vinegar on a granite worktop -> a search hedge
//!
//! The rows here are keyed by the *pair*: the product in the first group, the surface in the second,
//! because "will this damage that" is the question and either word alone is something else. Each
//! answer says what happens and what to use instead, which is what the person wanted to know.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 282;
const K: u32 = 53013;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 22815;
    pub const G_entry: u32 = 22816;
    pub const G__MATTRESS: u32 = 22817;
    pub const G__bleach_on_bedding: u32 = 22818;
    pub const G_ANSWERS: u32 = 22819;
    pub const G__ACID: u32 = 22820;
    pub const G__STONE: u32 = 22821;
    pub const G__BLEACH: u32 = 22822;
    pub const G__BEDDING: u32 = 22823;
    pub const G__WET: u32 = 22824;
    pub const G__SCREEN: u32 = 22825;
    pub const G__ABRASIVE: u32 = 22826;
    pub const G__COATED: u32 = 22827;
    pub const G__HAND_LIQUID: u32 = 22828;
    pub const G__MACHINE: u32 = 22829;
    pub const G__ANY_MACHINE: u32 = 22830;
    pub const G__NOT_WASHABLE: u32 = 22831;
    pub const G__HOW_ASK: u32 = 22832;
    pub const G__WOOD: u32 = 22833;
    pub const G__KNIFE: u32 = 22834;
    pub const G__IRON: u32 = 22835;
    pub const G__SOFT_METAL: u32 = 22836;
    pub const G__DELICATE: u32 = 22837;
    pub const G__TRAPPED: u32 = 22838;
    pub const G__STONEWARE: u32 = 22839;
    pub const G__COATING: u32 = 22840;
    pub const G__names: u32 = 22841;
    pub const G__HARD_STONE: u32 = 22842;
    pub const G__acid_on_stone: u32 = 22843;
    pub const G__what_the_machine_ruins: u32 = 22844;
    pub const G_ENTRIES: u32 = 22845;
}


pub fn _bleach_on_bedding(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&{ let o1 = rt::get(&v_understood, rt::k(K + 1 /* text */))?; if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } })?;
    if rt::truthy(&self::_names(&[v_text.clone(), rt::g(n::G__MATTRESS)])?) {
        return Ok(rt::k(K + 2).clone());
    }
    return Ok(rt::k(K + 3).clone());
}
static SIG__bleach_on_bedding: rt::Sig = rt::Sig { name: "_bleach_on_bedding", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _names(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = a[1].clone();
    return Ok(V::Bool({ let mut r2 = false;
    'g2: for x3 in rt::iter(&v_words)? {
    let v_word = x3;
    if rt::truthy(&rt::b(B::re_search, &[rt::rem(rt::k(K + 4 /* \\b%s\\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, v_text.clone()], &[])?) { r2 = true; break 'g2; }
    }
r2 }));
}
static SIG__names: rt::Sig = rt::Sig { name: "_names", params: &["text", "words"], positional: 2, vararg: false, kwarg: false };

pub fn _acid_on_stone(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_acid = V::Undef;
    v_text = rt::add(&rt::add(rt::k(K + 5 /*   */), &rt::lower(&rt::str(&{ let o4 = rt::get(&{ let o6 = v_understood.clone(); if rt::truthy(&o6) { o6 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* text */))?; if rt::truthy(&o4) { o4 } else { rt::k(K + 0 /*  */).clone() } }))?)?, rt::k(K + 5 /*   */))?;
    if rt::truthy(&self::_names(&[v_text.clone(), rt::k(K + 6).clone()])?) {
        v_acid = rt::k(K + 7 /* descaler */).clone();
    } else {
        if rt::truthy(&self::_names(&[v_text.clone(), rt::k(K + 8).clone()])?) {
            v_acid = rt::k(K + 9 /* lemon juice */).clone();
        } else {
            v_acid = rt::k(K + 10 /* vinegar */).clone();
        }
    }
    if rt::truthy(&self::_names(&[v_text.clone(), rt::g(n::G__HARD_STONE)])?) {
        return Ok(rt::add(&rt::add(rt::k(K + 11), &v_acid)?, rt::k(K + 12))?);
    }
    return Ok(rt::add(&rt::add(rt::k(K + 13), &v_acid)?, rt::k(K + 14))?);
}
static SIG__acid_on_stone: rt::Sig = rt::Sig { name: "_acid_on_stone", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The reason the thing in the person's hand cannot go in the machine.
///
/// The row answers every "can i put X in the dishwasher" line, and a reply that lists wood, steel
/// aluminium and crystal answers none of them well. The line is read for the material it names
/// and the reply is about that one, with the by-hand rule after it.
pub fn _what_the_machine_ruins(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_after = V::Undef;
    v_text = rt::add(&rt::add(rt::k(K + 5 /*   */), &rt::lower(&rt::str(&{ let o10 = rt::get(&{ let o12 = v_understood.clone(); if rt::truthy(&o12) { o12 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 15 /* clean */))?; if rt::truthy(&o10) { o10 } else { { let o7 = rt::get(&{ let o9 = v_understood.clone(); if rt::truthy(&o9) { o9 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* text */))?; if rt::truthy(&o7) { o7 } else { rt::k(K + 0 /*  */).clone() } } } }))?)?, rt::k(K + 5 /*   */))?;
    v_after = rt::k(K + 16).clone();
    if rt::truthy(&self::_names(&[v_text.clone(), rt::g(n::G__IRON)])?) {
        return Ok(rt::k(K + 17).clone());
    }
    if rt::truthy(&self::_names(&[v_text.clone(), rt::g(n::G__WOOD)])?) {
        return Ok(rt::k(K + 18).clone());
    }
    if rt::truthy(&self::_names(&[v_text.clone(), rt::g(n::G__KNIFE)])?) {
        return Ok(rt::k(K + 19).clone());
    }
    if rt::truthy(&self::_names(&[v_text.clone(), rt::g(n::G__SOFT_METAL)])?) {
        return Ok(rt::k(K + 20).clone());
    }
    if rt::truthy(&self::_names(&[v_text.clone(), rt::g(n::G__TRAPPED)])?) {
        return Ok(rt::k(K + 21).clone());
    }
    if rt::truthy(&self::_names(&[v_text.clone(), rt::g(n::G__STONEWARE)])?) {
        return Ok(rt::k(K + 22).clone());
    }
    if rt::truthy(&self::_names(&[v_text.clone(), rt::g(n::G__DELICATE)])?) {
        return Ok(rt::k(K + 23).clone());
    }
    if rt::truthy(&self::_names(&[v_text.clone(), rt::g(n::G__COATING)])?) {
        return Ok(rt::k(K + 24).clone());
    }
    return Ok(rt::k(K + 25).clone());
}
static SIG__what_the_machine_ruins: rt::Sig = rt::Sig { name: "_what_the_machine_ruins", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G__MATTRESS, rt::k(K + 26).clone());
    rt::gset(n::G__bleach_on_bedding, rt::def(&SIG__bleach_on_bedding, vec![], self::_bleach_on_bedding));
    rt::gset(n::G_ANSWERS, rt::k(K + 27).clone());
    rt::gset(n::G__ACID, rt::k(K + 28).clone());
    rt::gset(n::G__STONE, rt::k(K + 29).clone());
    rt::gset(n::G__BLEACH, rt::k(K + 30).clone());
    rt::gset(n::G__BEDDING, rt::k(K + 31).clone());
    rt::gset(n::G__WET, rt::k(K + 32).clone());
    rt::gset(n::G__SCREEN, rt::k(K + 33).clone());
    rt::gset(n::G__ABRASIVE, rt::k(K + 34).clone());
    rt::gset(n::G__COATED, rt::k(K + 35).clone());
    rt::gset(n::G__HAND_LIQUID, rt::k(K + 36).clone());
    rt::gset(n::G__MACHINE, rt::k(K + 37).clone());
    rt::gset(n::G__ANY_MACHINE, rt::add(&rt::g_checked(n::G__MACHINE, "_MACHINE")?, rt::k(K + 38))?);
    rt::gset(n::G__NOT_WASHABLE, rt::k(K + 39).clone());
    rt::gset(n::G__HOW_ASK, rt::pattern(rt::k(K + 40), &V::Int(2))?);
    rt::gset(n::G__WOOD, rt::k(K + 41).clone());
    rt::gset(n::G__KNIFE, rt::k(K + 42).clone());
    rt::gset(n::G__IRON, rt::k(K + 43).clone());
    rt::gset(n::G__SOFT_METAL, rt::k(K + 44).clone());
    rt::gset(n::G__DELICATE, rt::k(K + 45).clone());
    rt::gset(n::G__TRAPPED, rt::k(K + 46).clone());
    rt::gset(n::G__STONEWARE, rt::k(K + 47).clone());
    rt::gset(n::G__NOT_WASHABLE, rt::add(&rt::add(&rt::g_checked(n::G__NOT_WASHABLE, "_NOT_WASHABLE")?, &rt::g_checked(n::G__TRAPPED, "_TRAPPED")?)?, &rt::g_checked(n::G__STONEWARE, "_STONEWARE")?)?);
    rt::gset(n::G__COATING, rt::k(K + 48).clone());
    rt::gset(n::G__names, rt::def(&SIG__names, vec![], self::_names));
    rt::gset(n::G__HARD_STONE, rt::k(K + 49).clone());
    rt::gset(n::G__acid_on_stone, rt::def(&SIG__acid_on_stone, vec![], self::_acid_on_stone));
    rt::gset(n::G__what_the_machine_ruins, rt::def(&SIG__what_the_machine_ruins, vec![], self::_what_the_machine_ruins));
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 50 /* acid-on-stone */).clone(), V::tuple(vec![rt::g_checked(n::G__ACID, "_ACID")?, rt::g_checked(n::G__STONE, "_STONE")?]), rt::g(n::G__acid_on_stone), rt::k(K + 51).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 52 /* bleach-on-a-mattress */).clone(), V::tuple(vec![rt::g_checked(n::G__BLEACH, "_BLEACH")?, rt::g_checked(n::G__BEDDING, "_BEDDING")?]), rt::g(n::G__bleach_on_bedding), rt::k(K + 53).clone(), V::Int(4), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 54 /* bleach-on-wood */).clone(), V::tuple(vec![rt::g_checked(n::G__BLEACH, "_BLEACH")?, rt::k(K + 55).clone()]), rt::k(K + 56).clone(), rt::k(K + 57).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 58 /* bleach-on-skin */).clone(), V::tuple(vec![rt::g_checked(n::G__BLEACH, "_BLEACH")?, rt::k(K + 59).clone()]), rt::k(K + 60).clone(), rt::k(K + 61).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 62 /* bleach-on-grout */).clone(), V::tuple(vec![rt::g_checked(n::G__BLEACH, "_BLEACH")?, rt::k(K + 63).clone()]), rt::k(K + 64).clone(), rt::k(K + 65).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 66 /* liquid-on-a-screen */).clone(), V::tuple(vec![rt::g_checked(n::G__WET, "_WET")?, rt::g_checked(n::G__SCREEN, "_SCREEN")?]), rt::k(K + 67).clone(), rt::k(K + 68).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 69 /* abrasive-on-a-coated-pan */).clone(), V::tuple(vec![rt::g_checked(n::G__ABRASIVE, "_ABRASIVE")?, rt::g_checked(n::G__COATED, "_COATED")?]), rt::k(K + 70).clone(), rt::k(K + 71).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 72 /* hand-liquid-in-a-machine */).clone(), V::tuple(vec![rt::g_checked(n::G__HAND_LIQUID, "_HAND_LIQUID")?, rt::g_checked(n::G__ANY_MACHINE, "_ANY_MACHINE")?]), rt::k(K + 73).clone(), rt::k(K + 74).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 75 /* fine-in-the-dishwasher */).clone(), V::tuple(vec![rt::k(K + 76).clone(), rt::g_checked(n::G__MACHINE, "_MACHINE")?]), rt::k(K + 77).clone(), rt::k(K + 78).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 79 /* what-a-dishwasher-ruins */).clone(), V::tuple(vec![rt::g_checked(n::G__NOT_WASHABLE, "_NOT_WASHABLE")?, rt::g_checked(n::G__MACHINE, "_MACHINE")?]), rt::g(n::G__what_the_machine_ruins), rt::k(K + 80).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
