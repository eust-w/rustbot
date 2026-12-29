//! Generated from `bot/knowledge/decorating.py` by tools/py2rs.py.
//!
//! Decorating paint: the things that go wrong while a wall is being painted.
//!
//! Seven everyday lines about a brush and a roller, and six of them were answered about
//! something else:
//!
//!   how do i stop paint dripping                  the acrylics hobby card ("a starter set is under
//!                                                 twenty pounds")
//!   how do i stop paint running down the wall     most training injuries come from a jump in load
//!   paint keeps dripping down the wall            the ceiling-leak card ("a brown or yellow patch
//!                                                 on a ceiling is water")
//!   how do i stop the roller splattering          a search hedge
//!   how do i stop paint getting on the skirting   the sand-it-and-mask-the-carpet card
//!   which brush for gloss                         the key-the-old-gloss-first card
//!   how do i thin gloss paint                     the acrylics hobby card again
//!
//! The word "paint" is the whole problem: the art-and-hobbies row teaches a beginner what to buy,
//! the ceiling-leak row owns a patch on a wall, and the fitness row owns a word that is not in the
//! line at all. A person with a brush in their hand asked how to stop a run, and the bot told them
//! about acrylics.
//!
//! So every row here needs two things in the line: paint, or the tool it is being put on with, AND
//! the thing going wrong. `how do i paint a ceiling`, `how do i paint a door`, `how do i paint a
//! wall without streaks`, `how do i paint a radiator`, `what paint for a bathroom`, `how long
//! between coats of paint`, `how do i get paint off my hands`, `how do i get paint off a carpet` and
//! `how do i clean a paintbrush` are all answered well already, and none of them names a fault, so
//! they keep their cards.
//!
//! A leak keeps its own: a patch of water coming through a ceiling or a wall is the damp answer's
//! question, and "paint" in the line does not make it a decorating one.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 164;
const K: u32 = 20426;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 13983;
    pub const G_a_food_is_being_kept: u32 = 13984;
    pub const G_entry: u32 = 13985;
    pub const G_ANSWERS: u32 = 13986;
    pub const G_PAINT: u32 = 13987;
    pub const G_GOING_WRONG: u32 = 13988;
    pub const G_A_LEAK: u32 = 13989;
    pub const G_A_STAIN: u32 = 13990;
    pub const G_A_DIFFERENT_JOB: u32 = 13991;
    pub const G__PAINT_WORD: u32 = 13992;
    pub const G__DECORATED_SURFACE: u32 = 13993;
    pub const G__paint_is_the_subject: u32 = 13994;
    pub const G__STEPS: u32 = 13995;
    pub const G__ORDER_WORDS: u32 = 13996;
    pub const G__NOT_WOODWORK: u32 = 13997;
    pub const G__ASKS_THE_MATERIAL: u32 = 13998;
    pub const G__the_order_of_two_steps: u32 = 13999;
    pub const G__a_shelf_and_its_brackets: u32 = 14000;
    pub const G_ENTRIES: u32 = 14001;
}


/// True when the line is about paint going on a surface, not paint being kept or bought.
///
/// "how do i keep paint from drying out" and "where do i store paint" are keeping questions, and
/// a food in the same line ("how do i stop paint getting on the new rug while the cake cools")
/// is another card's. A line that names neither the paint nor a surface that is only ever painted
/// is not this row's either, however many of its verbs the key holds.
pub fn _paint_is_the_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&crate::knowledge::lookup::a_food_is_being_kept(&[v_understood.clone()])?) {
        return Ok(V::Bool(false));
    }
    v_said = rt::lower(&rt::join(rt::k(K + 0 /*   */), { let mut l1: Vec<V> = Vec::new();
    for x2 in rt::iter(&{ let o3 = rt::get(&v_understood, rt::k(K + 2 /* words */))?; if rt::truthy(&o3) { o3 } else { rt::k(K + 1).clone() } })? {
    let v_one = x2;
    l1.push(rt::str(&v_one));
    }
l1 })?)?;
    if !rt::truthy(&v_said) {
        v_said = rt::lower(&rt::str(&{ let o5 = rt::get(&v_understood, rt::k(K + 5 /* clean */))?; if rt::truthy(&o5) { o5 } else { { let o4 = rt::get(&v_understood, rt::k(K + 4 /* text */))?; if rt::truthy(&o4) { o4 } else { rt::k(K + 3 /*  */).clone() } } } }))?;
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__PAINT_WORD), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__DECORATED_SURFACE), "search", &[v_said.clone()], &[])?))));
}
static SIG__paint_is_the_subject: rt::Sig = rt::Sig { name: "_paint_is_the_subject", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line names two steps of finishing woodwork and asks which comes first.
pub fn _the_order_of_two_steps(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o9 = rt::get(&{ let o11 = v_understood.clone(); if rt::truthy(&o11) { o11 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* text */))?; if rt::truthy(&o9) { o9 } else { { let o6 = rt::get(&{ let o8 = v_understood.clone(); if rt::truthy(&o8) { o8 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o6) { o6 } else { rt::k(K + 3 /*  */).clone() } } } }))?;
    if { let mut r12 = false;
    'g12: for x13 in rt::iter(&rt::g(n::G__NOT_WOODWORK))? {
    let v_word = x13;
    if rt::contains(&v_text, &v_word)? { r12 = true; break 'g12; }
    }
r12 } {
        return Ok(V::Bool(false));
    }
    if { let mut r14 = false;
    'g14: for x15 in rt::iter(&rt::g(n::G__ASKS_THE_MATERIAL))? {
    let v_word = x15;
    if rt::contains(&v_text, &v_word)? { r14 = true; break 'g14; }
    }
r14 } {
        return Ok(V::Bool(false));
    }
    if !{ let mut r16 = false;
    'g16: for x17 in rt::iter(&rt::g(n::G__ORDER_WORDS))? {
    let v_word = x17;
    if rt::contains(&v_text, &v_word)? { r16 = true; break 'g16; }
    }
r16 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::ge(&V::int(rt::len(&V::set({ let mut t18 = rt::Set::default();
    for x19 in rt::iter(&rt::method(&rt::g(n::G__STEPS), "items", &[], &[])?)? {
    let u20 = rt::unpack(&x19, 2)?;
    let v_word = u20[0].clone();
    let v_step = u20[1].clone();
    if !rt::contains(&v_text, &v_word)? { continue; }
    let y18 = v_step.clone();
    rt::set_put(&mut t18, y18)?;
    }
t18 }))?), &V::Int(2))?));
}
static SIG__the_order_of_two_steps: rt::Sig = rt::Sig { name: "_the_order_of_two_steps", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line is about fixing a shelf and asks whether the shelf or the brackets first.
pub fn _a_shelf_and_its_brackets(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o24 = rt::get(&{ let o26 = v_understood.clone(); if rt::truthy(&o26) { o26 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* text */))?; if rt::truthy(&o24) { o24 } else { { let o21 = rt::get(&{ let o23 = v_understood.clone(); if rt::truthy(&o23) { o23 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o21) { o21 } else { rt::k(K + 3 /*  */).clone() } } } }))?;
    if (!rt::contains(&v_text, rt::k(K + 6 /* shelf */))? && !rt::contains(&v_text, rt::k(K + 7 /* shelves */))?) {
        return Ok(V::Bool(false));
    }
    if (!rt::contains(&v_text, rt::k(K + 8 /* bracket */))? && !rt::contains(&v_text, rt::k(K + 9 /* brackets */))?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r27 = false;
    'g27: for x28 in rt::iter(rt::k(K + 10))? {
    let v_word = x28;
    if rt::contains(&v_text, &v_word)? { r27 = true; break 'g27; }
    }
r27 }));
}
static SIG__a_shelf_and_its_brackets: rt::Sig = rt::Sig { name: "_a_shelf_and_its_brackets", params: &["understood"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_a_food_is_being_kept, rt::import_from(crate::knowledge::lookup::ID, "a_food_is_being_kept")?);
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 11).clone());
    rt::gset(n::G_PAINT, rt::k(K + 12).clone());
    rt::gset(n::G_GOING_WRONG, rt::k(K + 13).clone());
    rt::gset(n::G_A_LEAK, rt::k(K + 14).clone());
    rt::gset(n::G_A_STAIN, rt::k(K + 15).clone());
    rt::gset(n::G_A_DIFFERENT_JOB, rt::k(K + 16).clone());
    rt::gset(n::G__PAINT_WORD, rt::pattern(&rt::add(&rt::add(rt::k(K + 17 /* \\b(?: */), &rt::join(rt::k(K + 18 /* | */), { let mut l29: Vec<V> = Vec::new();
    for x30 in rt::iter(&rt::b(B::sorted, &[rt::g_checked(n::G_PAINT, "PAINT")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
    let v_word = x30;
    l29.push(rt::b(B::re_escape, &[v_word.clone()], &[])?);
    }
l29 })?)?, rt::k(K + 19 /* )\\b */))?, &V::Int(0))?);
    rt::gset(n::G__DECORATED_SURFACE, rt::pattern(rt::k(K + 20), &V::Int(0))?);
    rt::gset(n::G__paint_is_the_subject, rt::def(&SIG__paint_is_the_subject, vec![], self::_paint_is_the_subject));
    rt::gset(n::G__STEPS, rt::k(K + 21).clone());
    rt::gset(n::G__ORDER_WORDS, rt::k(K + 22).clone());
    rt::gset(n::G__NOT_WOODWORK, rt::k(K + 23).clone());
    rt::gset(n::G__ASKS_THE_MATERIAL, rt::k(K + 24).clone());
    rt::gset(n::G__the_order_of_two_steps, rt::def(&SIG__the_order_of_two_steps, vec![], self::_the_order_of_two_steps));
    rt::gset(n::G__a_shelf_and_its_brackets, rt::def(&SIG__a_shelf_and_its_brackets, vec![], self::_a_shelf_and_its_brackets));
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 25 /* paint-runs-and-sags */).clone(), V::tuple(vec![rt::g_checked(n::G_PAINT, "PAINT")?, rt::g_checked(n::G_GOING_WRONG, "GOING_WRONG")?]), rt::k(K + 26).clone(), rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_A_LEAK, "A_LEAK")?, &rt::g_checked(n::G_A_STAIN, "A_STAIN")?)?, &rt::g_checked(n::G_A_DIFFERENT_JOB, "A_DIFFERENT_JOB")?)?, rt::k(K + 27))?, V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__paint_is_the_subject), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 28 /* roller-splatter */).clone(), rt::k(K + 29).clone(), rt::k(K + 30).clone(), rt::add(&rt::add(&rt::g_checked(n::G_A_LEAK, "A_LEAK")?, &rt::g_checked(n::G_A_STAIN, "A_STAIN")?)?, rt::k(K + 31))?, V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__paint_is_the_subject), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 32 /* paint-on-the-skirting */).clone(), rt::k(K + 33).clone(), rt::k(K + 34).clone(), rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_A_LEAK, "A_LEAK")?, &rt::g_checked(n::G_A_STAIN, "A_STAIN")?)?, &rt::g_checked(n::G_A_DIFFERENT_JOB, "A_DIFFERENT_JOB")?)?, rt::k(K + 35))?, V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__paint_is_the_subject), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 36 /* brush-for-paint */).clone(), rt::k(K + 37).clone(), rt::k(K + 38).clone(), rt::k(K + 39).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__paint_is_the_subject), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 40 /* thinning-paint */).clone(), rt::k(K + 41).clone(), rt::k(K + 42).clone(), rt::add(&rt::g_checked(n::G_A_STAIN, "A_STAIN")?, rt::k(K + 43))?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__paint_is_the_subject), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 44 /* prep-before-finish */).clone(), rt::k(K + 45).clone(), rt::k(K + 46).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_order_of_two_steps), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 47 /* brackets-then-the-shelf */).clone(), rt::k(K + 48).clone(), rt::k(K + 49).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_shelf_and_its_brackets), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
