//! Generated from `bot/modules/a_plan_the_thread_holds.py` by tools/py2rs.py.
//!
//! The plan of a day, when the thread already holds every part of it.
//!
//! A day out is said over several turns - a gig on Saturday, three of us, eating first, staying
//! over, cheap and cheerful - and then somebody asks the obvious question: "so whats the plan for
//! the day then". No card answers that, because nobody can look up somebody else's day. The order of
//! a day out is not knowledge either: the hour that cannot move, the meal, the bed. Every constraint
//! on it was said by the person, so the reply lays the order out, says their own words back, and
//! names the one hour the bot cannot know instead of guessing it.
//!
//! This module sits just above greeting's honest hedge and below every light remark and every card,
//! so it only ever speaks where the bot would otherwise have told the person to go and search. It
//! asks the composer first and stands down unless the answer really is a hedge, so any reader in
//! `bot/compose/fallback.py` that has found its own body (a venue's page, a booking, a timetable)
//! keeps its turn even though this module outranks greeting.
//!
//! `bot/compose/plan_ask.py` does the reading. Nothing here holds a fact about the world: the order
//! is cut to the day the thread describes, a train home the same evening is not told to book a room,
//! a booking that is already made is not made again, and a meal cooked at home is not a day out.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 420;
const K: u32 = 66211;

/// Where this module keeps its names.
pub mod n {
    pub const G_fallback: u32 = 32338;
    pub const G_plan_ask: u32 = 32339;
    pub const G_SEARCH_ONLY: u32 = 32340;
    pub const G_PRIORITY: u32 = 32341;
    pub const G_respond: u32 = 32342;
}


/// Lay out the plan the thread holds, or say nothing and let the composer answer as it did.
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_said = V::Undef;
    v_clean = crate::compose::fallback::_matchable(&[rt::call(&rt::g(crate::compose::fallback::n::G__plain), &[{ let o1 = rt::get(&{ let o3 = rt::get(&v_memory, rt::k(K + 0 /* understood */))?; if rt::truthy(&o3) { o3 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* clean */))?; if rt::truthy(&o1) { o1 } else { v_text.clone() } }], &[])?])?;
    v_pool = crate::compose::plan_ask::plan_ask_pool(&[v_clean.clone(), v_memory.clone()])?;
    if rt::is_none(&v_pool) {
        return Ok(V::None);
    }
    v_said = crate::compose::fallback_chain::reply_for(&[v_text.clone(), v_memory.clone(), V::Bool(true)])?;
    if !rt::truthy(&crate::compose::fallback::_is_a_hedge(&[{ let o4 = v_said.clone(); if rt::truthy(&o4) { o4 } else { rt::k(K + 2 /*  */).clone() } }])?) {
        return Ok(V::None);
    }
    return Ok(crate::compose::fallback_chain::_choose(&[v_pool.clone(), v_memory.clone(), crate::compose::fallback::_matchable(&[v_text.clone()])?, V::None])?);
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_fallback, rt::import_from(crate::compose::ID, "fallback")?);
    rt::gset(n::G_plan_ask, rt::import_from(crate::compose::ID, "plan_ask")?);
    rt::gset(n::G_SEARCH_ONLY, rt::g(crate::compose::fallback::n::G__is_a_hedge));
    rt::gset(n::G_PRIORITY, V::Int(-999));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
