//! Generated from `bot/compose/clause.py` by tools/py2rs.py.
//!
//! The question is the clause after the comma.
//!
//! People lead with the situation and ask at the end: "camping, might rain, what to pack", "5 foot 2,
//! trousers for work, what do i look for when buying a pair". The understanding engine already splits
//! the line - `understood["focus"]` is the clause after the last comma - but the shape of answer is
//! read from the whole line, and a lead-in can change what that reading looks like: "might rain"
//! carries an auxiliary, so the line reads as a yes/no, and the person who asked what to pack is owed
//! a list rather than a verdict.
//!
//! Two things are read here, and only where the whole-line reading is weak:
//!
//! - the clause after the comma, when it is a question of its own (`what to pack`, `what do i need`,
//!   `what do i look for`) and the line is one clause no longer;
//! - a thing the person has not got ("wedding in september, nothing to wear"), which is the thing they
//!   are asking for.
//!
//! A line that already asks for a shape of its own keeps it: this can only lift a reading that came
//! back as nothing or as a yes/no, never overrule a time, an amount or a place. `bot/modules/intent.py`
//! calls `shape()` after `fit.wants()`, and the arbiter reads the result as it always has.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 19;
const K: u32 = 743;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 626;
    pub const G_fit: u32 = 627;
    pub const G_WHAT_TO_LOOK: u32 = 628;
    pub const G_NOTHING_TO_A_THING: u32 = 629;
    pub const G__OPENS_A_QUESTION: u32 = 630;
    pub const G__SHAPES_FROM_A_CLAUSE: u32 = 631;
    pub const G__said: u32 = 632;
    pub const G__focus: u32 = 633;
    pub const G_the_clause_ask: u32 = 634;
    pub const G_shape: u32 = 635;
}


pub fn _said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_read = a[0].clone();
    return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o2 = rt::get(&v_read, rt::k(K + 3 /* clean */))?; if rt::truthy(&o2) { o2 } else { { let o1 = rt::get(&v_read, rt::k(K + 2 /* text */))?; if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } } } }))?)?], &[])?);
}
static SIG__said: rt::Sig = rt::Sig { name: "_said", params: &["read"], positional: 1, vararg: false, kwarg: false };

/// The clause after the last comma, or None when the line is one clause.
pub fn _focus(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_read = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_focus = V::Undef;
    v_focus = rt::get(&v_read, rt::k(K + 4 /* focus */))?;
    if rt::isa(&v_focus, &[B::list, B::tuple]) {
        v_focus = rt::join(rt::k(K + 0 /*   */), { let mut l3: Vec<V> = Vec::new();
        for x4 in rt::iter(&v_focus)? {
        let v_word = x4;
        l3.push(rt::str(&v_word));
        }
l3 })?;
    }
    if !rt::isa(&v_focus, &[B::str]) {
        return Ok(V::None);
    }
    v_focus = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&v_focus)?, "replace", &[rt::k(K + 5 /* ’ */).clone(), rt::k(K + 6 /* ' */).clone()], &[])?)?], &[])?;
    if (!rt::truthy(&v_focus) || rt::eq(&v_focus, &v_said)) {
        return Ok(V::None);
    }
    if rt::gt(&V::int(rt::len(&v_focus)?), &rt::mul(&V::Float(0.85), &rt::b(B::max, &[V::int(rt::len(&v_said)?), V::Int(1)], &[])?)?)? {
        return Ok(V::None);
    }
    return Ok(v_focus.clone());
}
static SIG__focus: rt::Sig = rt::Sig { name: "_focus", params: &["read", "said"], positional: 2, vararg: false, kwarg: false };

/// The shape asked in the clause after the comma, or None when the clause asks for none.
///
/// Only the asks a clause can carry on its own are read - "what to cook, wear, pack or buy", "what
/// to do", "what do i need", "what do i look for" - so nothing else is invented from it.
pub fn the_clause_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_read = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_focus = V::Undef;
    if !rt::isa(&v_read, &[B::dict]) {
        return Ok(V::None);
    }
    v_said = self::_said(&[v_read.clone()])?;
    v_focus = self::_focus(&[v_read.clone(), v_said.clone()])?;
    if (rt::is_none(&v_focus) || !rt::truthy(&rt::method(&v_focus, "startswith", &[rt::g(n::G__OPENS_A_QUESTION)], &[])?)) {
        return Ok(V::None);
    }
    v_focus = rt::add(&rt::add(rt::k(K + 0 /*   */), &v_focus)?, rt::k(K + 0 /*   */))?;
    if rt::truthy(&rt::method(&rt::g(crate::compose::fit::n::G_WHAT_TO_PICK), "search", &[v_focus.clone()], &[])?) {
        return Ok(rt::k(K + 7 /* pick */).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(crate::compose::fit::n::G_WHAT_I_NEED), "search", &[v_focus.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(crate::compose::fit::n::G_WHAT_YOU_TAKE), "search", &[v_focus.clone()], &[])?)) {
        return Ok(rt::k(K + 8 /* options */).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(crate::compose::fit::n::G_WHAT_TO_STEPS), "search", &[v_focus.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(crate::compose::fit::n::G_WHAT_TO_DO), "search", &[v_focus.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_WHAT_TO_LOOK), "search", &[v_focus.clone()], &[])?)) {
        return Ok(rt::k(K + 9 /* steps */).clone());
    }
    return Ok(V::None);
}
static SIG_the_clause_ask: rt::Sig = rt::Sig { name: "the_clause_ask", params: &["read"], positional: 1, vararg: false, kwarg: false };

/// `want`, lifted to the shape the clause after the comma asks, or left alone.
///
/// A shape the whole line already gave - a time, an amount, a place, or a pick, options or steps
/// of its own - is kept: the clause is only read where the line came back as nothing or as a
/// yes/no a lead-in put there.
pub fn shape(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_read = a[0].clone();
    let mut v_want = a[1].clone();
    let mut v_said = V::Undef;
    if (rt::contains(&rt::g(n::G__SHAPES_FROM_A_CLAUSE), &v_want)? || rt::contains(rt::k(K + 10), &v_want)?) {
        return Ok(v_want.clone());
    }
    if !rt::isa(&v_read, &[B::dict]) {
        return Ok(v_want.clone());
    }
    v_said = self::_said(&[v_read.clone()])?;
    if (rt::truthy(&rt::method(&rt::g(n::G_NOTHING_TO_A_THING), "search", &[v_said.clone()], &[])?) && !rt::contains(&{ let o5 = rt::get(&v_read, rt::k(K + 12 /* asks */))?; if rt::truthy(&o5) { o5 } else { rt::k(K + 11).clone() } }, rt::k(K + 13 /* list */))?) {
        return Ok(rt::k(K + 7 /* pick */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_WHAT_TO_LOOK), "search", &[rt::add(&rt::add(rt::k(K + 0 /*   */), &v_said)?, rt::k(K + 0 /*   */))?], &[])?) {
        return Ok(rt::k(K + 9 /* steps */).clone());
    }
    return Ok({ let o6 = self::the_clause_ask(&[v_read.clone()])?; if rt::truthy(&o6) { o6 } else { v_want.clone() } });
}
static SIG_shape: rt::Sig = rt::Sig { name: "shape", params: &["read", "want"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_fit, rt::import_from(crate::compose::ID, "fit")?);
    rt::gset(n::G_WHAT_TO_LOOK, rt::pattern(rt::k(K + 14), &V::Int(2))?);
    rt::gset(n::G_NOTHING_TO_A_THING, rt::pattern(rt::k(K + 15), &V::Int(2))?);
    rt::gset(n::G__OPENS_A_QUESTION, rt::k(K + 16).clone());
    rt::gset(n::G__SHAPES_FROM_A_CLAUSE, rt::k(K + 17).clone());
    rt::gset(n::G__said, rt::def(&SIG__said, vec![], self::_said));
    rt::gset(n::G__focus, rt::def(&SIG__focus, vec![], self::_focus));
    rt::gset(n::G_the_clause_ask, rt::def(&SIG_the_clause_ask, vec![], self::the_clause_ask));
    rt::gset(n::G_shape, rt::def(&SIG_shape, vec![], self::shape));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
