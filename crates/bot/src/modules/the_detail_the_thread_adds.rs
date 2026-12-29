//! Generated from `bot/modules/the_detail_the_thread_adds.py` by tools/py2rs.py.
//!
//! The detail a person drops into a thread, taken up rather than nodded at.
//!
//! "she doesnt like surprises" while a 70th is being planned, "it was fine for two years" about a
//! boiler, "ive said no once already" about a boss: the turn after each of those is where the bot
//! says nothing - "I'm listening - say more if it helps", the line said back, or a search - and the
//! turn after that, asked as a question, gets a real card. The thread was there all along.
//!
//! `bot/compose/thread_detail.py` does the reading: three kinds of detail (a limit somebody has, an
//! attempt already made, a history), and the one question each of them raises. This module sits in
//! the band `where_it_answers` and `a_day_somebody_else_keeps` use - above greeting's hedge, below
//! every card - and stands down unless the composer's own reply says nothing about the line, so any
//! reader that found its own answer keeps the turn.
//!
//! Nothing here holds a fact, so nothing here can be wrong or go stale.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 491;
const K: u32 = 73114;

/// Where this module keeps its names.
pub mod n {
    pub const G_fallback: u32 = 38872;
    pub const G_thread_detail: u32 = 38873;
    pub const G_PRIORITY: u32 = 38874;
    pub const G_respond: u32 = 38875;
}


/// Ask the one question the detail raises, or say nothing and let the composer answer.
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_said = V::Undef;
    v_clean = crate::compose::fallback::_matchable(&[rt::call(&rt::g(crate::compose::fallback::n::G__plain), &[{ let o1 = rt::get(&{ let o3 = rt::get(&v_memory, rt::k(K + 0 /* understood */))?; if rt::truthy(&o3) { o3 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* clean */))?; if rt::truthy(&o1) { o1 } else { v_text.clone() } }], &[])?])?;
    v_pool = crate::compose::thread_detail::detail_pool(&[v_clean.clone(), v_memory.clone()])?;
    if !rt::truthy(&v_pool) {
        return Ok(V::None);
    }
    v_said = crate::compose::fallback_chain::reply_for(&[v_text.clone(), v_memory.clone(), V::Bool(true)])?;
    if !rt::truthy(&crate::compose::thread_detail::says_nothing_about_the_line(&[v_said.clone(), crate::compose::fallback::_matchable(&[v_text.clone()])?])?) {
        return Ok(V::None);
    }
    return Ok(crate::compose::fallback_chain::_choose(&[rt::b(B::list, &[v_pool.clone()], &[])?, v_memory.clone(), crate::compose::fallback::_matchable(&[v_text.clone()])?, V::None])?);
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_fallback, rt::import_from(crate::compose::ID, "fallback")?);
    rt::gset(n::G_thread_detail, rt::import_from(crate::compose::ID, "thread_detail")?);
    rt::gset(n::G_PRIORITY, V::Int(-999));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
