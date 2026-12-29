//! Generated from `bot/knowledge/pasta.py` by tools/py2rs.py.
//!
//! Pasta, on its own: how long a shape takes, and the questions that were answered next door.
//!
//! Pasta is the one everyday food whose answer depends on which shape is in the pan - a strand of
//! thin spaghetti is done in eight minutes, a tube of rigatoni needs thirteen, and fresh pasta
//! needs two - so a single "8 to 12" answers nobody. The times live here as data, one row per
//! shape, and the entry asks for a word for cooking or timing as well, so "what goes with pasta"
//! and "how do i keep leftover pasta" stay with the entries that answer them.
//!
//! The rest is pasta that was being answered by a neighbour: a mushy pan read as rice, lasagne
//! sheets read as bed linen, a squash read as a strand, and pasta in the oven read as nothing.
//! Each one names its own subject here rather than taking the neighbour's answer.
//!
//! This is a domain of its own rather than a part of bot/knowledge/cooking.py because the cooking
//! table is the busiest list in the repository - every cooking entry lands at the end of it - and a
//! domain is one file with ENTRIES, per bot/knowledge/__init__.py.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 238;
const K: u32 = 40553;

/// Where this module keeps its names.
pub mod n {
    pub const G_entry: u32 = 19745;
    pub const G_ANSWERS: u32 = 19746;
    pub const G_TIME_ASK: u32 = 19747;
    pub const G_PASTA_MINUTES: u32 = 19748;
    pub const G_NOODLES: u32 = 19749;
    pub const G_SHAPES: u32 = 19750;
    pub const G_NOT_A_TIME: u32 = 19751;
    pub const G_PASTA_KINDS: u32 = 19752;
    pub const G_KINDS_ASK: u32 = 19753;
    pub const G__the_kinds: u32 = 19754;
    pub const G__minutes: u32 = 19755;
    pub const G__pasta_time: u32 = 19756;
    pub const G_PASTA_FOR_DISH: u32 = 19757;
    pub const G_DISH_WORDS: u32 = 19758;
    pub const G_NOT_A_DISH: u32 = 19759;
    pub const G__A_FAULT_IN_THE_DISH: u32 = 19760;
    pub const G__for_the_dish: u32 = 19761;
    pub const G_ENTRIES: u32 = 19762;
}


/// The families of shape, what each is for, and the times those shapes already have.
pub fn _the_kinds(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_members = V::Undef;
    v_members = V::list({ let mut l1: Vec<V> = Vec::new();
    for x2 in rt::iter(&rt::g(n::G_PASTA_KINDS))? {
    let u3 = rt::unpack(&x2, 3)?;
    let v_family = u3[0].clone();
    let v_shapes = u3[1].clone();
    let v_for_what = u3[2].clone();
    l1.push(rt::rem(rt::k(K + 0 /* %s (%s) for %s */), &V::tuple(vec![v_family.clone(), v_shapes.clone(), v_for_what.clone()]))?);
    }
l1 });
    return Ok(rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 1), &rt::method(rt::k(K + 2 /* ;  */), "join", &[rt::slice(&v_members, &V::None, &V::Int(-1), &V::None)?], &[])?)?, rt::k(K + 3 /*  and  */))?, &rt::index(&v_members, &V::Int(-1))?)?, rt::k(K + 4))?);
}
static SIG__the_kinds: rt::Sig = rt::Sig { name: "_the_kinds", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The minutes for the shape the line names, or the range that covers dried pasta.
pub fn _minutes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_joined = V::Undef;
    let mut v_keys = V::Undef;
    let mut v_minutes = V::Undef;
    v_joined = rt::method(rt::k(K + 5 /*   */), "join", &[v_words.clone()], &[])?;
    if (rt::contains(&v_joined, rt::k(K + 6 /* noodle */))? || rt::contains(&v_joined, rt::k(K + 7 /* noodles */))?) {
        return Ok(rt::g(n::G_NOODLES));
    }
    'l5: for x4 in rt::iter(&rt::g(n::G_PASTA_MINUTES))? {
        let w6 = x4;
        let u6 = rt::unpack(&w6, 2)?;
        v_keys = u6[0].clone();
        v_minutes = u6[1].clone();
        if { let mut r7 = false;
        'g7: for x8 in rt::iter(&v_keys)? {
        let v_key = x8;
        if rt::contains(&v_joined, &v_key)? { r7 = true; break 'g7; }
        }
r7 } {
            return Ok(rt::rem(rt::k(K + 8 /* About %s for that one. */), &v_minutes)?);
        }
    }
    return Ok(rt::k(K + 9).clone());
}
static SIG__minutes: rt::Sig = rt::Sig { name: "_minutes", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// The time by shape, then the two things that decide whether it is right.
pub fn _pasta_time(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_first = V::Undef;
    v_words = V::list({ let mut l9: Vec<V> = Vec::new();
    for x10 in rt::iter(&{ let o11 = rt::get(&v_understood, rt::k(K + 10 /* words */))?; if rt::truthy(&o11) { o11 } else { V::list(vec![]) } })? {
    let v_word = x10;
    l9.push(rt::lower(&rt::str(&v_word))?);
    }
l9 });
    if rt::contains(&v_words, rt::k(K + 11 /* fresh */))? {
        v_first = rt::k(K + 12).clone();
    } else {
        v_first = self::_minutes(&[v_words.clone()])?;
    }
    return Ok(rt::add(&v_first, rt::k(K + 13))?);
}
static SIG__pasta_time: rt::Sig = rt::Sig { name: "_pasta_time", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The shapes for the dish the line names, then why those and not the ones next to them.
pub fn _for_the_dish(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_keys = V::Undef;
    let mut v_shapes = V::Undef;
    let mut v_why = V::Undef;
    v_said = rt::join(rt::k(K + 5 /*   */), { let mut l12: Vec<V> = Vec::new();
    for x13 in rt::iter(&{ let o14 = rt::get(&v_understood, rt::k(K + 10 /* words */))?; if rt::truthy(&o14) { o14 } else { V::list(vec![]) } })? {
    let v_word = x13;
    l12.push(rt::lower(&rt::str(&v_word))?);
    }
l12 })?;
    v_said = { let o16 = v_said.clone(); if rt::truthy(&o16) { o16 } else { rt::lower(&rt::str(&{ let o15 = rt::get(&v_understood, rt::k(K + 15 /* clean */))?; if rt::truthy(&o15) { o15 } else { rt::k(K + 14 /*  */).clone() } }))? } };
    'l18: for x17 in rt::iter(&rt::g(n::G_PASTA_FOR_DISH))? {
        let w19 = x17;
        let u19 = rt::unpack(&w19, 3)?;
        v_keys = u19[0].clone();
        v_shapes = u19[1].clone();
        v_why = u19[2].clone();
        if { let mut r20 = false;
        'g20: for x21 in rt::iter(&v_keys)? {
        let v_key = x21;
        if rt::contains(&v_said, &v_key)? { r20 = true; break 'g20; }
        }
r20 } {
            return Ok(rt::rem(rt::k(K + 16 /* %s, because %s. */), &V::tuple(vec![v_shapes.clone(), v_why.clone()]))?);
        }
    }
    return Ok(rt::k(K + 17).clone());
}
static SIG__for_the_dish: rt::Sig = rt::Sig { name: "_for_the_dish", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 18).clone());
    rt::gset(n::G_TIME_ASK, rt::b(B::frozenset, &[rt::k(K + 19).clone()], &[])?);
    rt::gset(n::G_PASTA_MINUTES, rt::k(K + 20).clone());
    rt::gset(n::G_NOODLES, rt::k(K + 21).clone());
    rt::gset(n::G_SHAPES, rt::add(&V::tuple({ let mut l22: Vec<V> = Vec::new();
    for x23 in rt::iter(&rt::g_checked(n::G_PASTA_MINUTES, "PASTA_MINUTES")?)? {
    let u24 = rt::unpack(&x23, 2)?;
    let v_keys = u24[0].clone();
    let v__minutes = u24[1].clone();
    for x25 in rt::iter(&v_keys)? {
    let v_shape = x25;
    l22.push(v_shape.clone());
    }
    }
l22 }), rt::k(K + 22))?);
    rt::gset(n::G_NOT_A_TIME, rt::k(K + 23).clone());
    rt::gset(n::G_PASTA_KINDS, rt::k(K + 24).clone());
    rt::gset(n::G_KINDS_ASK, rt::k(K + 25).clone());
    rt::gset(n::G__the_kinds, rt::def(&SIG__the_kinds, vec![V::None, V::None], self::_the_kinds));
    rt::gset(n::G__minutes, rt::def(&SIG__minutes, vec![], self::_minutes));
    rt::gset(n::G__pasta_time, rt::def(&SIG__pasta_time, vec![], self::_pasta_time));
    rt::gset(n::G_PASTA_FOR_DISH, rt::k(K + 26).clone());
    rt::gset(n::G_DISH_WORDS, V::tuple({ let mut l26: Vec<V> = Vec::new();
    for x27 in rt::iter(&rt::g_checked(n::G_PASTA_FOR_DISH, "PASTA_FOR_DISH")?)? {
    let u28 = rt::unpack(&x27, 3)?;
    let v_keys = u28[0].clone();
    let v__shapes = u28[1].clone();
    let v__why = u28[2].clone();
    for x29 in rt::iter(&v_keys)? {
    let v_word = x29;
    l26.push(v_word.clone());
    }
    }
l26 }));
    rt::gset(n::G_NOT_A_DISH, V::tuple({ let mut l30: Vec<V> = Vec::new();
    for x31 in rt::iter(&rt::g_checked(n::G_NOT_A_TIME, "NOT_A_TIME")?)? {
    let v_word = x31;
    if !!rt::contains(&rt::g_checked(n::G_DISH_WORDS, "DISH_WORDS")?, &v_word)? { continue; }
    l30.push(v_word.clone());
    }
l30 }));
    rt::gset(n::G__A_FAULT_IN_THE_DISH, rt::k(K + 27).clone());
    rt::gset(n::G__for_the_dish, rt::def(&SIG__for_the_dish, vec![V::None, V::None], self::_for_the_dish));
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 28 /* pasta-for-dish */).clone(), V::tuple(vec![rt::k(K + 29).clone(), rt::b(B::tuple, &[rt::g_checked(n::G_DISH_WORDS, "DISH_WORDS")?], &[])?]), rt::g(n::G__for_the_dish), rt::add(&rt::add(&rt::g_checked(n::G_NOT_A_DISH, "NOT_A_DISH")?, &rt::g_checked(n::G__A_FAULT_IN_THE_DISH, "_A_FAULT_IN_THE_DISH")?)?, rt::k(K + 30))?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 31 /* pasta-kinds */).clone(), V::tuple(vec![rt::k(K + 32).clone(), rt::b(B::tuple, &[rt::g_checked(n::G_KINDS_ASK, "KINDS_ASK")?], &[])?]), rt::g(n::G__the_kinds), rt::add(&rt::g_checked(n::G_NOT_A_DISH, "NOT_A_DISH")?, rt::k(K + 33))?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 34 /* pasta-time */).clone(), V::tuple(vec![rt::k(K + 35).clone(), rt::b(B::tuple, &[rt::b(B::sorted, &[rt::g_checked(n::G_TIME_ASK, "TIME_ASK")?], &[])?], &[])?]), rt::g(n::G__pasta_time), rt::g_checked(n::G_NOT_A_TIME, "NOT_A_TIME")?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 36 /* pasta-pan */).clone(), rt::k(K + 37).clone(), rt::k(K + 38).clone(), rt::add(&rt::g_checked(n::G_NOT_A_TIME, "NOT_A_TIME")?, rt::k(K + 39))?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 40 /* pasta-bake */).clone(), rt::k(K + 41).clone(), rt::k(K + 42).clone(), rt::k(K + 43).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 44 /* squash-roast */).clone(), rt::k(K + 45).clone(), rt::k(K + 46).clone(), rt::k(K + 47).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 48 /* pasta-soft */).clone(), rt::k(K + 49).clone(), rt::k(K + 50).clone(), rt::k(K + 51).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 52 /* drain-the-pot */).clone(), rt::k(K + 53).clone(), rt::k(K + 54).clone(), rt::add(&rt::g_checked(n::G_NOT_A_TIME, "NOT_A_TIME")?, rt::k(K + 55))?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 56 /* lasagne-sheets */).clone(), rt::k(K + 57).clone(), rt::k(K + 58).clone(), rt::k(K + 59).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
