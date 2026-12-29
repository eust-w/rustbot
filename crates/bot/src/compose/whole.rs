//! Generated from `bot/compose/whole.py` by tools/py2rs.py.
//!
//! A reply cut to length without ending on a condition whose doing was cut away.
//!
//! Handing back a part of an earlier answer means cutting it to the length of a reply, and the
//! usual cut is at the last comma that fits: "... 48 hours ahead?" If it keeps happening" is what
//! that gives, and "If it keeps happening." tells the person nothing to do - the step is in the
//! clause the cut took away. The fault is general: any sentence written "If X, do Y" loses Y when
//! it is cut between X and Y, and the same happens with "unless" and "in case".
//!
//! So the cut is checked before it is used: when the piece that fits would end on one of those
//! conditions, the cut moves on to the end of the doing that follows it, or, if that doing is too
//! long to carry, steps back to the clause before the condition. Either way the reply is a whole
//! step rather than a condition with its consequence missing.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 124;
const K: u32 = 9717;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 10635;
    pub const G__LAST_CLAUSE: u32 = 10636;
    pub const G__CONTINUES: u32 = 10637;
    pub const G__MOST_AFTER: u32 = 10638;
    pub const G_a_whole_cut: u32 = 10639;
}


/// ``text`` cut to about ``most`` characters, never ending on a hanging condition.
///
/// The caller asks for the last comma or semicolon inside ``most``; when that lands between a
/// condition and its doing, the cut is moved to the end of the doing, or back to before the
/// condition when the doing is too long. A text that already fits is returned unchanged.
pub fn a_whole_cut(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_most = a[1].clone();
    let mut v_whole = V::Undef;
    let mut v_cut = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_dropped = V::Undef;
    let mut v_hanging = V::Undef;
    let mut v_after = V::Undef;
    let mut v_end = V::Undef;
    let mut v_doing = V::Undef;
    v_whole = rt::strip(&rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if rt::le(&V::int(rt::len(&v_whole)?), &v_most)? {
        return Ok(v_whole.clone());
    }
    v_cut = rt::b(B::max, &[rt::method(&v_whole, "rfind", &[rt::k(K + 1 /* ,  */).clone(), V::Int(0), v_most.clone()], &[])?, rt::method(&v_whole, "rfind", &[rt::k(K + 2 /* ;  */).clone(), V::Int(0), v_most.clone()], &[])?], &[])?;
    if rt::lt(&v_cut, &V::Int(80))? {
        v_cut = rt::method(&v_whole, "rfind", &[rt::k(K + 3 /*   */).clone(), V::Int(0), v_most.clone()], &[])?;
    }
    v_cut = rt::b(B::max, &[v_cut.clone(), V::Int(80)], &[])?;
    v_kept = rt::method(&rt::slice(&v_whole, &V::None, &v_cut, &V::None)?, "strip", &[rt::k(K + 4 /*  ,;:- */).clone()], &[])?;
    v_dropped = rt::method(&rt::slice(&v_whole, &v_cut, &V::None, &V::None)?, "strip", &[rt::k(K + 4 /*  ,;:- */).clone()], &[])?;
    v_hanging = rt::method(&rt::g(n::G__LAST_CLAUSE), "search", &[v_kept.clone()], &[])?;
    if (!rt::truthy(&v_hanging) || !rt::truthy(&v_dropped) || rt::truthy(&rt::method(&rt::g(n::G__CONTINUES), "match", &[v_dropped.clone()], &[])?)) {
        return Ok(v_kept.clone());
    }
    v_after = rt::b(B::re_search, &[rt::k(K + 5 /* [,;]\\s */).clone(), rt::slice(&v_whole, &rt::add(&v_cut, &V::Int(2))?, &V::None, &V::None)?], &[])?;
    v_end = if rt::truthy(&v_after) { rt::add(&rt::add(&v_cut, &V::Int(2))?, &rt::method(&v_after, "start", &[], &[])?)? } else { V::int(rt::len(&v_whole)?) };
    v_doing = rt::slice(&v_whole, &v_cut, &v_end, &V::None)?;
    if (rt::le(&rt::sub(&v_end, &v_cut)?, &rt::g(n::G__MOST_AFTER))? && !rt::contains(&v_doing, rt::k(K + 6 /* ' */))? && !rt::contains(&v_doing, rt::k(K + 7 /* \" */))?) {
        return Ok(rt::method(&rt::slice(&v_whole, &V::None, &v_end, &V::None)?, "strip", &[rt::k(K + 4 /*  ,;:- */).clone()], &[])?);
    }
    return Ok(rt::method(&rt::slice(&v_kept, &V::None, &rt::method(&v_hanging, "start", &[V::Int(1)], &[])?, &V::None)?, "strip", &[rt::k(K + 4 /*  ,;:- */).clone()], &[])?);
}
static SIG_a_whole_cut: rt::Sig = rt::Sig { name: "a_whole_cut", params: &["text", "most"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G__LAST_CLAUSE, rt::pattern(rt::k(K + 8), &V::Int(2))?);
    rt::gset(n::G__CONTINUES, rt::pattern(rt::k(K + 9), &V::Int(2))?);
    rt::gset(n::G__MOST_AFTER, V::Int(90));
    rt::gset(n::G_a_whole_cut, rt::def(&SIG_a_whole_cut, vec![], self::a_whole_cut));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
