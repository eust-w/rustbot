//! Generated from `bot/knowledge/odours.py` by tools/py2rs.py.
//!
//! Odours in clothes: the smoke a coat holds, a smell a garment has picked up, and gym kit.
//!
//! Three everyday questions, and none of them had its own answer:
//!
//!   how do i get smoke smell out of a coat     the room: "Air the room hard, wash the soft things
//!                                              (curtains, cushions, throws)"
//!   how do i get the smell out of my coat      "I'm not sure about that one, sorry"
//!   my jacket smells of bonfire                "Thanks for telling me - I'm here if you want to dig
//!                                              into any of that."
//!   how do i get smoke out of a wool coat      nothing
//!   my gym kit smells even after washing       "Buy one adjustable dumbbell or one kettlebell ..."
//!   how do i get sweat smell out of gym clothes the biology of nervous sweat, and no fix
//!
//! The smoke card is about a room - open the windows, wash the curtains - so a coat that came back
//! from a bonfire gets told to air the house. The gym kit line reached a strength-training answer
//! because "kit" is what a home gym is called in Britain.
//!
//! Each row names the garment and the smell that is in it, so the room, the washing machine, the shoes,
//! the towels and the fridge keep the cards they already answer well.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 233;
const K: u32 = 40184;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 19582;
    pub const G_a_food_is_being_kept: u32 = 19583;
    pub const G_entry: u32 = 19584;
    pub const G_only_a_container: u32 = 19585;
    pub const G_ANSWERS: u32 = 19586;
    pub const G_GARMENT: u32 = 19587;
    pub const G_SMELL: u32 = 19588;
    pub const G_NOT_A_GARMENT: u32 = 19589;
    pub const G_ASK: u32 = 19590;
    pub const G__GARMENT_THEN_FOOD: u32 = 19591;
    pub const G_SMELL_SAID: u32 = 19592;
    pub const G__ODOUR_SOURCE: u32 = 19593;
    pub const G__a_source_is_not_a_smell: u32 = 19594;
    pub const G__a_garment_is_not_a_food: u32 = 19595;
    pub const G_ENTRIES: u32 = 19596;
}


/// Whether a line with a garment and a smell source in it is really about the smell.
///
/// A food, a bleach or a fire in the line is a smell question only when the line says the thing
/// smells: "my coat smells of curry" is, "how do i get curry out of my white shirt" is a stain. A
/// line with no source word at all is left alone, because "how do i stop my coat smelling" names
/// nothing but the smell.
pub fn _a_source_is_not_a_smell(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_text = V::Undef;
    v_words = V::list({ let mut l1: Vec<V> = Vec::new();
    for x2 in rt::iter(&{ let o3 = rt::get(&{ let o5 = v_understood.clone(); if rt::truthy(&o5) { o5 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* words */))?; if rt::truthy(&o3) { o3 } else { rt::k(K + 0).clone() } })? {
    let v_one = x2;
    l1.push(rt::lower(&rt::str(&v_one))?);
    }
l1 });
    v_text = rt::method(rt::k(K + 2 /*   */), "join", &[v_words.clone()], &[])?;
    if !{ let mut r6 = false;
    'g6: for x7 in rt::iter(&rt::g(n::G__ODOUR_SOURCE))? {
    let v_source = x7;
    if rt::contains(&v_text, &v_source)? { r6 = true; break 'g6; }
    }
r6 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r8 = false;
    'g8: for x9 in rt::iter(&rt::g(n::G_SMELL_SAID))? {
    let v_named = x9;
    if rt::contains(&v_text, &v_named)? { r8 = true; break 'g8; }
    }
r8 }));
}
static SIG__a_source_is_not_a_smell: rt::Sig = rt::Sig { name: "_a_source_is_not_a_smell", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Whether a line with a garment word and a smell word in it is about a garment at all.
///
/// A garment word straight in front of a food word names the food: "jacket potato", "jacket
/// potatoes". Anything else - "my jacket smells of cooking", "my coat smells of roast dinner" -
/// is still the garment, however many kitchen words it carries.
///
/// A bag is where the shopping is, so a line about a food going mouldy or stale in one is the
/// food's question: "why does bread go mouldy faster in a bag" was told to air itself outside
/// for a day and wash at 30C. That is the only garment word in such a line, which is what
/// `only_a_container` checks; "my gym bag smells musty" has no food in it and keeps its answer.
pub fn _a_garment_is_not_a_food(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_text = V::Undef;
    v_words = { let o10 = rt::get(&{ let o12 = v_understood.clone(); if rt::truthy(&o12) { o12 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* words */))?; if rt::truthy(&o10) { o10 } else { rt::k(K + 0).clone() } };
    v_text = rt::lower(&rt::join(rt::k(K + 2 /*   */), { let mut l13: Vec<V> = Vec::new();
    for x14 in rt::iter(&v_words)? {
    let v_one = x14;
    l13.push(rt::str(&v_one));
    }
l13 })?)?;
    if rt::truthy(&rt::method(&rt::g(n::G__GARMENT_THEN_FOOD), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&crate::knowledge::lookup::a_food_is_being_kept(&[v_understood.clone()])?) && rt::truthy(&crate::knowledge::lookup::only_a_container(&[v_understood.clone(), rt::g(n::G_GARMENT)])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__a_garment_is_not_a_food: rt::Sig = rt::Sig { name: "_a_garment_is_not_a_food", params: &["understood"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_a_food_is_being_kept, rt::import_from(crate::knowledge::lookup::ID, "a_food_is_being_kept")?);
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_only_a_container, rt::import_from(crate::knowledge::lookup::ID, "only_a_container")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 3).clone());
    rt::gset(n::G_GARMENT, rt::k(K + 4).clone());
    rt::gset(n::G_SMELL, rt::k(K + 5).clone());
    rt::gset(n::G_NOT_A_GARMENT, rt::k(K + 6).clone());
    rt::gset(n::G_ASK, rt::k(K + 7).clone());
    rt::gset(n::G__GARMENT_THEN_FOOD, rt::pattern(&rt::add(&rt::add(rt::k(K + 8 /* \\b(?: */), &rt::method(rt::k(K + 9 /* | */), "join", &[rt::g_checked(n::G_GARMENT, "GARMENT")?], &[])?)?, rt::k(K + 10 /* )\\s+(?:potato|potatoes|baked potato|jacket potato)\\b */))?, &V::Int(0))?);
    rt::gset(n::G_SMELL_SAID, rt::k(K + 11).clone());
    rt::gset(n::G__ODOUR_SOURCE, rt::k(K + 12).clone());
    rt::gset(n::G__a_source_is_not_a_smell, rt::def(&SIG__a_source_is_not_a_smell, vec![], self::_a_source_is_not_a_smell));
    rt::gset(n::G__a_garment_is_not_a_food, rt::def(&SIG__a_garment_is_not_a_food, vec![], self::_a_garment_is_not_a_food));
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 13 /* smoke-in-clothes */).clone(), V::tuple(vec![rt::add(&rt::g_checked(n::G_GARMENT, "GARMENT")?, rt::k(K + 14))?, rt::k(K + 15).clone()]), rt::k(K + 16).clone(), rt::add(&rt::g_checked(n::G_NOT_A_GARMENT, "NOT_A_GARMENT")?, rt::k(K + 17))?, V::Int(4), rt::g_checked(n::G_SMELL, "SMELL")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 18 /* gym-kit-smell */).clone(), rt::k(K + 19).clone(), rt::k(K + 20).clone(), rt::add(&rt::g_checked(n::G_NOT_A_GARMENT, "NOT_A_GARMENT")?, rt::k(K + 21))?, V::Int(4), rt::g_checked(n::G_SMELL, "SMELL")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 22 /* smell-in-a-garment */).clone(), V::tuple(vec![rt::g_checked(n::G_GARMENT, "GARMENT")?, rt::add(&rt::g_checked(n::G_SMELL, "SMELL")?, rt::k(K + 23))?]), rt::k(K + 24).clone(), rt::add(&rt::g_checked(n::G_NOT_A_GARMENT, "NOT_A_GARMENT")?, rt::k(K + 25))?, V::Int(2), rt::g_checked(n::G_SMELL, "SMELL")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok({ let o15 = self::_a_garment_is_not_a_food(&[v_understood.clone()])?; if !rt::truthy(&o15) { o15 } else { self::_a_source_is_not_a_smell(&[v_understood.clone()])? } })
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 26 /* smell-in-a-garment-why */).clone(), V::tuple(vec![rt::g_checked(n::G_GARMENT, "GARMENT")?, rt::add(&rt::g_checked(n::G_SMELL, "SMELL")?, rt::k(K + 23))?]), rt::k(K + 27).clone(), rt::add(&rt::g_checked(n::G_NOT_A_GARMENT, "NOT_A_GARMENT")?, rt::k(K + 28))?, V::Int(3), rt::k(K + 29).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok({ let o16 = self::_a_garment_is_not_a_food(&[v_understood.clone()])?; if !rt::truthy(&o16) { o16 } else { self::_a_source_is_not_a_smell(&[v_understood.clone()])? } })
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
