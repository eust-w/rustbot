//! Generated from `bot/modules/the_trouble_it_has.py` by tools/py2rs.py.
//!
//! One question back about the thing that is not working, instead of a stall.
//!
//! "my airpods are not showing up" and "my laptop is slow" are statements of a trouble, and the bot
//! answers them with "Got it. Is there anything you'd like a hand with?" or a search, which fits any
//! message at all. The question a friend asks instead is the same one for a boiler, a car and a
//! laptop - is it every time, and did anything change - and it is a question the bot can ask without
//! knowing a single fact about the thing.
//!
//! `bot/compose/a_trouble.py` finds the thing in the person's own words and the question that goes
//! with it. This module sits in the band `where_it_answers` uses - above greeting's hedge, below
//! every card - and stands down unless the composer's own reply says nothing about the line.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 495;
const K: u32 = 73126;

/// Where this module keeps its names.
pub mod n {
    pub const G_a_trouble: u32 = 38896;
    pub const G_fallback: u32 = 38897;
    pub const G_PRIORITY: u32 = 38898;
    pub const G_respond: u32 = 38899;
}


/// Ask about the trouble the person named, or say nothing and let the composer answer.
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_said = V::Undef;
    v_clean = crate::compose::fallback::_matchable(&[rt::call(&rt::g(crate::compose::fallback::n::G__plain), &[{ let o1 = rt::get(&{ let o3 = rt::get(&v_memory, rt::k(K + 0 /* understood */))?; if rt::truthy(&o3) { o3 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* clean */))?; if rt::truthy(&o1) { o1 } else { v_text.clone() } }], &[])?])?;
    v_pool = crate::compose::a_trouble::trouble_pool(&[v_clean.clone(), v_memory.clone()])?;
    if !rt::truthy(&v_pool) {
        return Ok(V::None);
    }
    v_said = crate::compose::fallback_chain::reply_for(&[v_text.clone(), v_memory.clone(), V::Bool(true)])?;
    if !rt::truthy(&crate::compose::a_trouble::says_nothing_about_the_line(&[v_said.clone(), crate::compose::fallback::_matchable(&[v_text.clone()])?])?) {
        return Ok(V::None);
    }
    return Ok(crate::compose::fallback_chain::_choose(&[rt::b(B::list, &[v_pool.clone()], &[])?, v_memory.clone(), crate::compose::fallback::_matchable(&[v_text.clone()])?, V::None])?);
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_a_trouble, rt::import_from(crate::compose::ID, "a_trouble")?);
    rt::gset(n::G_fallback, rt::import_from(crate::compose::ID, "fallback")?);
    rt::gset(n::G_PRIORITY, V::Int(-999));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
