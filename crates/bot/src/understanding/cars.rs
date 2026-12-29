//! Generated from `bot/understanding/cars.py` by tools/py2rs.py.
//!
//! A car with something wrong with it, which is not a question about learning to drive.
//!
//! The two things share a word. "drive" is the verb of a lesson and the verb of a broken car, so a
//! chat about a car that has gone wrong collects the learning-to-drive rows:
//!
//!     my punto makes a clicking noise when i turn
//!     is it safe to drive
//!     what will it cost roughly   -> "Most people need around 45 hours of lessons..."
//!
//! The price of a repair answered with the price of lessons. Nothing in the third line says which
//! car it is: the fault is two lines back, and a bare "what will it cost roughly" is the same
//! sentence for a clutch and for a test. So the reading is made from the chat, once per turn: a car
//! and something wrong with it in the last few lines, and nothing in this line about learning.
//!
//! A line that does name the learning keeps its own row - "how much do driving lessons cost" after a
//! car fault is still the lessons question - so the learning words here take the reading back.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 518;
const K: u32 = 73807;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 39441;
    pub const G_CAR: u32 = 39442;
    pub const G_FAULT: u32 = 39443;
    pub const G_LEARNING: u32 = 39444;
    pub const G_LOOKBACK: u32 = 39445;
    pub const G_CLAUSE_BREAK: u32 = 39446;
    pub const G_NOT_A_FAULT: u32 = 39447;
    pub const G_NOT_THE_MACHINE: u32 = 39448;
    pub const G__a_fault_that_is_not_undone: u32 = 39449;
    pub const G__the_car_in: u32 = 39450;
    pub const G__says_a_broken_car: u32 = 39451;
    pub const G_a_broken_car_is_the_subject: u32 = 39452;
    pub const G_no_broken_car: u32 = 39453;
    pub const G_no_broken_car_or_none: u32 = 39454;
}


/// True when the clause says something is wrong, with no word taking it back.
pub fn _a_fault_that_is_not_undone(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_before = V::Undef;
    let mut v_after = V::Undef;
    'l2: for x1 in rt::iter(&rt::method(&rt::g(n::G_FAULT), "finditer", &[v_clause.clone()], &[])?)? {
        v_match = x1;
        if rt::truthy(&rt::method(&rt::lower(&rt::method(&v_match, "group", &[V::Int(0)], &[])?)?, "startswith", &[rt::k(K + 0).clone()], &[])?) {
            return Ok(V::Bool(true));
        }
        v_before = rt::slice(&v_clause, &rt::b(B::max, &[V::Int(0), rt::sub(&rt::method(&v_match, "start", &[], &[])?, &V::Int(24))?], &[])?, &rt::method(&v_match, "start", &[], &[])?, &V::None)?;
        v_after = rt::slice(&v_clause, &rt::method(&v_match, "end", &[], &[])?, &rt::add(&rt::method(&v_match, "end", &[], &[])?, &V::Int(24))?, &V::None)?;
        if (rt::truthy(&rt::method(&rt::g(n::G_NOT_A_FAULT), "search", &[v_before.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NOT_A_FAULT), "search", &[v_after.clone()], &[])?)) {
            continue 'l2;
        }
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG__a_fault_that_is_not_undone: rt::Sig = rt::Sig { name: "_a_fault_that_is_not_undone", params: &["clause"], positional: 1, vararg: false, kwarg: false };

/// True when the clause names the machine itself, and not a bike's part or a bus.
pub fn _the_car_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_before = V::Undef;
    'l4: for x3 in rt::iter(&rt::method(&rt::g(n::G_CAR), "finditer", &[v_clause.clone()], &[])?)? {
        v_match = x3;
        v_before = rt::slice(&v_clause, &rt::b(B::max, &[V::Int(0), rt::sub(&rt::method(&v_match, "start", &[], &[])?, &V::Int(20))?], &[])?, &rt::method(&v_match, "start", &[], &[])?, &V::None)?;
        if rt::truthy(&rt::method(&rt::g(n::G_NOT_THE_MACHINE), "search", &[v_before.clone()], &[])?) {
            continue 'l4;
        }
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG__the_car_in: rt::Sig = rt::Sig { name: "_the_car_in", params: &["clause"], positional: 1, vararg: false, kwarg: false };

/// True when one clause of the line names the car and says something is wrong with it.
pub fn _says_a_broken_car(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_clause = V::Undef;
    v_low = rt::lower(&{ let o5 = v_text.clone(); if rt::truthy(&o5) { o5 } else { rt::k(K + 1 /*  */).clone() } })?;
    'l7: for x6 in rt::iter(&rt::method(&rt::g(n::G_CLAUSE_BREAK), "split", &[v_low.clone()], &[])?)? {
        v_clause = x6;
        if (rt::truthy(&self::_the_car_in(&[v_clause.clone()])?) && rt::truthy(&self::_a_fault_that_is_not_undone(&[v_clause.clone()])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__says_a_broken_car: rt::Sig = rt::Sig { name: "_says_a_broken_car", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when a car with something wrong with it is what this turn is about.
///
/// `earlier` is the person's own earlier lines, oldest first. The fault may be in this line or
/// in the last few, because a bare price question names none of it, and the learning words in
/// this line take the reading back: a lesson question is not a repair, however broken the car in
/// the chat is.
pub fn a_broken_car_is_the_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_earlier = a[1].clone();
    let mut v_low = V::Undef;
    v_low = rt::lower(&{ let o8 = v_text.clone(); if rt::truthy(&o8) { o8 } else { rt::k(K + 1 /*  */).clone() } })?;
    if rt::truthy(&rt::method(&rt::g(n::G_LEARNING), "search", &[v_low.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_says_a_broken_car(&[v_low.clone()])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r9 = false;
    'g9: for x10 in rt::iter(&rt::slice(&rt::b(B::list, &[v_earlier.clone()], &[])?, &rt::neg(&rt::g(n::G_LOOKBACK))?, &V::None, &V::None)?)? {
    let v_line = x10;
    if rt::truthy(&self::_says_a_broken_car(&[v_line.clone()])?) { r9 = true; break 'g9; }
    }
r9 }));
}
static SIG_a_broken_car_is_the_subject: rt::Sig = rt::Sig { name: "a_broken_car_is_the_subject", params: &["text", "earlier"], positional: 2, vararg: false, kwarg: false };

/// A guard for a row about learning or hiring a car: False when a broken one is the subject.
///
/// The row that answers "how much do driving lessons cost" answered a bare "what will it cost
/// roughly" two lines after a clicking noise, because the subject of the chat was the word
/// "drive". A row about lessons stands aside for the repair, and the line itself decides (see
/// `a_broken_car_is_the_subject`): "how much do driving lessons cost" is still the lessons.
pub fn no_broken_car(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(V::Bool(!(rt::isa(&v_understood, &[B::dict]) && rt::truthy(&rt::get(&v_understood, rt::k(K + 2 /* car_fault */))?))));
}
static SIG_no_broken_car: rt::Sig = rt::Sig { name: "no_broken_car", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// A guard for a row that answers because the chat says a car is broken: `car_fault` or no.
pub fn no_broken_car_or_none(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(V::Bool((rt::isa(&v_understood, &[B::dict]) && rt::truthy(&rt::get(&v_understood, rt::k(K + 2 /* car_fault */))?))));
}
static SIG_no_broken_car_or_none: rt::Sig = rt::Sig { name: "no_broken_car_or_none", params: &["understood"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_CAR, rt::pattern(rt::k(K + 3), &V::Int(0))?);
    rt::gset(n::G_FAULT, rt::pattern(rt::k(K + 4), &V::Int(0))?);
    rt::gset(n::G_LEARNING, rt::pattern(rt::k(K + 5), &V::Int(0))?);
    rt::gset(n::G_LOOKBACK, V::Int(3));
    rt::gset(n::G_CLAUSE_BREAK, rt::pattern(rt::k(K + 6), &V::Int(0))?);
    rt::gset(n::G_NOT_A_FAULT, rt::pattern(rt::k(K + 7), &V::Int(0))?);
    rt::gset(n::G_NOT_THE_MACHINE, rt::pattern(rt::k(K + 8), &V::Int(0))?);
    rt::gset(n::G__a_fault_that_is_not_undone, rt::def(&SIG__a_fault_that_is_not_undone, vec![], self::_a_fault_that_is_not_undone));
    rt::gset(n::G__the_car_in, rt::def(&SIG__the_car_in, vec![], self::_the_car_in));
    rt::gset(n::G__says_a_broken_car, rt::def(&SIG__says_a_broken_car, vec![], self::_says_a_broken_car));
    rt::gset(n::G_a_broken_car_is_the_subject, rt::def(&SIG_a_broken_car_is_the_subject, vec![V::Undef, rt::k(K + 9).clone()], self::a_broken_car_is_the_subject));
    rt::gset(n::G_no_broken_car, rt::def(&SIG_no_broken_car, vec![], self::no_broken_car));
    rt::gset(n::G_no_broken_car_or_none, rt::def(&SIG_no_broken_car_or_none, vec![], self::no_broken_car_or_none));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
