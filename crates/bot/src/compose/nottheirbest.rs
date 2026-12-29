//! Generated from `bot/compose/nottheirbest.py` by tools/py2rs.py.
//!
//! A day that is not their best is not a good one, and it is not a search.
//!
//! Three shapes reached the wrong pool on main, and both pools are wrong in the same way - they read
//! the words and missed that the person was reporting a bad time:
//!
//!     not my best day           -> "That sounds like a good time - what was the best of it?"
//!     morning / could be better -> "A quick search online will get you a solid answer"
//!     ive had better weeks      -> "I'd rather not guess... a search will sort you out"
//!
//! The first congratulates somebody on the bad day they had just reported, because "best day" is a good
//! word in a good-time pool that cannot see the "not" in front of it. The other two are a day graded low
//! by comparison rather than named bad - no BAD_STRETCH word in the line at all - so nothing in the
//! composer recognised them, and the understanding engine read the shape as a request and sent them to
//! the search hedge. Nobody looks up how their own week is going.
//!
//! The reply is the warm pool a bad week already gets (`BAD_STRETCH_REPLIES`): one question back about
//! what has made it like that. Nothing is invented and no fact is added, and only a reply that is a
//! congratulation, a neutral ack or a hedge is replaced, so a line with an answer of its own keeps it.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 62;
const K: u32 = 6063;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 7765;
    pub const G_pick: u32 = 7766;
    pub const G_BAD_STRETCH_REPLIES: u32 = 7767;
    pub const G_A_DAY_DENIED: u32 = 7768;
    pub const G_A_HAD_BETTER: u32 = 7769;
    pub const G_A_DAY_OWNS_THE_GRADE: u32 = 7770;
    pub const G_A_DAY_GRADED_ALONE: u32 = 7771;
    pub const G_QUESTION_OPENERS: u32 = 7772;
    pub const G_A_CHEER: u32 = 7773;
    pub const G_A_SHRUG: u32 = 7774;
    pub const G_reads_as_a_low_day: u32 = 7775;
    pub const G__may_replace: u32 = 7776;
    pub const G_answer_for: u32 = 7777;
}


/// True when the line is the person's own day or week, denied or graded low by comparison.
pub fn reads_as_a_low_day(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_clean = V::Undef;
    let mut v_graded = V::Undef;
    v_clean = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_clean) {
        return Ok(V::Bool(false));
    }
    v_graded = V::Bool((rt::truthy(&rt::method(&rt::g(n::G_A_DAY_GRADED_ALONE), "search", &[v_clean.clone()], &[])?) || ((rt::truthy(&rt::method(&rt::g(n::G_A_DAY_DENIED), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_HAD_BETTER), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_DAY_OWNS_THE_GRADE), "search", &[v_clean.clone()], &[])?)) && !rt::contains(&rt::g(n::G_QUESTION_OPENERS), &rt::index(&{ let o3 = rt::split(&v_clean)?; if rt::truthy(&o3) { o3 } else { V::list(vec![rt::k(K + 1 /*  */).clone()]) } }, &V::Int(0))?)?)));
    return Ok(v_graded.clone());
}
static SIG_reads_as_a_low_day: rt::Sig = rt::Sig { name: "reads_as_a_low_day", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the composer's line says the wrong thing about a day like this.
///
/// Only the three kinds are replaced - a congratulation, a shrug of an ack, and a hedge - so a
/// card's own answer to a line that happens to carry the shape keeps the turn.
pub fn _may_replace(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    if !rt::truthy(&v_reply) {
        return Ok(V::Bool(false));
    }
    let _ = rt::import_from(crate::compose::fallback::ID, "is_a_hedge")?;
    if rt::truthy(&rt::call(&rt::g(crate::compose::fallback::n::G_is_a_hedge), &[v_reply.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&v_reply, "startswith", &[rt::k(K + 2 /* Noted: */).clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_A_CHEER), "search", &[v_reply.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_SHRUG), "search", &[v_reply.clone()], &[])?))));
}
static SIG__may_replace: rt::Sig = rt::Sig { name: "_may_replace", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// The bad-week pool for a day denied or graded low, or None.
pub fn answer_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_reply = a[1].clone();
    let mut v_memory = a[2].clone();
    if !rt::truthy(&self::reads_as_a_low_day(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::_may_replace(&[v_reply.clone()])?) {
        return Ok(V::None);
    }
    return Ok(crate::compose::pick(&[rt::g(n::G_BAD_STRETCH_REPLIES), if rt::isa(&v_memory, &[B::dict]) { v_memory.clone() } else { V::dict(rt::Dict::default()) }, v_text.clone()])?);
}
static SIG_answer_for: rt::Sig = rt::Sig { name: "answer_for", params: &["text", "reply", "memory"], positional: 3, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_BAD_STRETCH_REPLIES, rt::import_from(crate::compose::fallback_data::ID, "BAD_STRETCH_REPLIES")?);
    rt::gset(n::G_A_DAY_DENIED, rt::pattern(rt::k(K + 3), &V::Int(0))?);
    rt::gset(n::G_A_HAD_BETTER, rt::pattern(rt::k(K + 4), &V::Int(0))?);
    rt::gset(n::G_A_DAY_OWNS_THE_GRADE, rt::pattern(rt::k(K + 5), &V::Int(0))?);
    rt::gset(n::G_A_DAY_GRADED_ALONE, rt::pattern(rt::k(K + 6), &V::Int(0))?);
    rt::gset(n::G_QUESTION_OPENERS, rt::b(B::frozenset, &[rt::split(rt::k(K + 7))?], &[])?);
    rt::gset(n::G_A_CHEER, rt::pattern(rt::k(K + 8), &V::Int(2))?);
    rt::gset(n::G_A_SHRUG, rt::pattern(rt::k(K + 9), &V::Int(2))?);
    rt::gset(n::G_reads_as_a_low_day, rt::def(&SIG_reads_as_a_low_day, vec![], self::reads_as_a_low_day));
    rt::gset(n::G__may_replace, rt::def(&SIG__may_replace, vec![], self::_may_replace));
    rt::gset(n::G_answer_for, rt::def(&SIG_answer_for, vec![V::Undef, V::Undef, V::None], self::answer_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
