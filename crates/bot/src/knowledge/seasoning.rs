//! Generated from `bot/knowledge/seasoning.py` by tools/py2rs.py.
//!
//! Seasoning: how much of a spice goes in the dish, as a figure rather than a rule.
//!
//! "How much cinnamon in a cake", "how many cloves of garlic in a curry", "how many cloves for
//! mulled wine" and "how much chilli powder for four" are one question about one ingredient, and
//! none of them had an owner here: the cake's tin table read out the tin sizes, the spice row
//! answered "spices are not bad for you", the units row took the mulled wine and the planting row
//! took the garlic. The amount is a fact about the spice and is the same whatever dish is named
//! beside it, so it is a table read by the spice - one line per ingredient - rather than a rule
//! per dish. Garlic sits first so that "cloves of garlic" is the garlic figure and not the clove
//! one.
//!
//! A line that is not a dose stays out: growing a spice, whether it is good for you, a pet that
//! ate it, a jar that went off, the price of the jar and a count of buns for a crowd all have
//! their own answers, and each of them is a word in _SPICE_NOT_A_DOSE.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 262;
const K: u32 = 46440;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 21143;
    pub const G_entry: u32 = 21144;
    pub const G_ANSWERS: u32 = 21145;
    pub const G__SPICE_AMOUNTS: u32 = 21146;
    pub const G__SPICE_NOT_A_DOSE: u32 = 21147;
    pub const G__MULLED_WINE: u32 = 21148;
    pub const G__PUMPKIN_LATTE: u32 = 21149;
    pub const G__spice_amount: u32 = 21150;
    pub const G_ENTRIES: u32 = 21151;
}


/// The figure for one spice, when the line asks how much of it goes in a dish.
pub fn _spice_amount(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_first_at = V::Undef;
    let mut v_first_len = V::Undef;
    let mut v_first_reply = V::Undef;
    let mut v_variants = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_variant = V::Undef;
    let mut v_found = V::Undef;
    let mut v_at = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::b(B::re_sub, &[rt::k(K + 1 /* [^a-z0-9 ]+ */).clone(), rt::k(K + 0 /*   */).clone(), rt::lower(&rt::str(&{ let o1 = rt::get(&{ let o3 = v_understood.clone(); if rt::truthy(&o3) { o3 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o1) { o1 } else { rt::k(K + 2 /*  */).clone() } }))?], &[])?)?, rt::k(K + 0 /*   */))?;
    if { let mut r4 = false;
    'g4: for x5 in rt::iter(&rt::g(n::G__SPICE_NOT_A_DOSE))? {
    let v_word = x5;
    if rt::contains(&v_said, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_word)?, rt::k(K + 0 /*   */))?)? { r4 = true; break 'g4; }
    }
r4 } {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    if rt::contains(&v_said, rt::k(K + 4 /* mulled wine */))? {
        return Ok(rt::g(n::G__MULLED_WINE));
    }
    if (rt::contains(&v_said, rt::k(K + 5 /* pumpkin spice */))? && { let mut r6 = false;
    'g6: for x7 in rt::iter(rt::k(K + 6))? {
    let v_drink = x7;
    if rt::contains(&v_said, &v_drink)? { r6 = true; break 'g6; }
    }
r6 }) {
        return Ok(rt::g(n::G__PUMPKIN_LATTE));
    }
    let p8_0 = V::None;
    let p8_1 = V::Int(0);
    let p8_2 = rt::k(K + 2 /*  */).clone();
    v_first_at = p8_0;
    v_first_len = p8_1;
    v_first_reply = p8_2;
    'l10: for x9 in rt::iter(&rt::g(n::G__SPICE_AMOUNTS))? {
        let w11 = x9;
        let u11 = rt::unpack(&w11, 2)?;
        v_variants = u11[0].clone();
        v_reply = u11[1].clone();
        'l13: for x12 in rt::iter(&v_variants)? {
            v_variant = x12;
            v_found = rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 7 /* \\b */), &v_variant)?, rt::k(K + 7 /* \\b */))?, v_said.clone()], &[])?;
            if rt::is_none(&v_found) {
                continue 'l13;
            }
            v_at = rt::method(&v_found, "start", &[], &[])?;
            if (rt::is_none(&v_first_at) || rt::lt(&v_at, &v_first_at)? || (rt::eq(&v_at, &v_first_at) && rt::gt(&V::int(rt::len(&v_variant)?), &v_first_len)?)) {
                let p14_0 = v_at.clone();
                let p14_1 = V::int(rt::len(&v_variant)?);
                let p14_2 = v_reply.clone();
                v_first_at = p14_0;
                v_first_len = p14_1;
                v_first_reply = p14_2;
            }
        }
    }
    return Ok(v_first_reply.clone());
}
static SIG__spice_amount: rt::Sig = rt::Sig { name: "_spice_amount", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 8).clone());
    rt::gset(n::G__SPICE_AMOUNTS, rt::k(K + 9).clone());
    rt::gset(n::G__SPICE_NOT_A_DOSE, rt::k(K + 10).clone());
    rt::gset(n::G__MULLED_WINE, rt::k(K + 11).clone());
    rt::gset(n::G__PUMPKIN_LATTE, rt::k(K + 12).clone());
    rt::gset(n::G__spice_amount, rt::def(&SIG__spice_amount, vec![], self::_spice_amount));
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 13 /* spice-amount */).clone(), rt::k(K + 14).clone(), rt::g(n::G__spice_amount), rt::add(&rt::g_checked(n::G__SPICE_NOT_A_DOSE, "_SPICE_NOT_A_DOSE")?, rt::k(K + 15))?, V::Int(3), rt::k(K + 16).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
