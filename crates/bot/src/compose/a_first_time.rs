//! Generated from `bot/compose/a_first_time.py` by tools/py2rs.py.
//!
//! A first time is a task the person is facing, not a first taste.
//!
//! Two plain accounts that reached the floor. "how do i give a talk at work" then "ive never done one
//! before" was answered "I'm listening - say more if it helps", and the person is standing in front of
//! the thing already. Nothing here needs to know what the first is: that the first one is the worst
//! one, and that the preparation people skip is saying it out loud once, is true of a talk, a race and
//! a first shift.
//!
//! A first that is a loss, a birth or a body is fenced off (grief and health own those), and so is a
//! first taste ("ive never had a curry before"), which is a thing eaten rather than a thing faced.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 5;
const K: u32 = 146;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 115;
    pub const G_fallback: u32 = 116;
    pub const G_A_FIRST_TIME: u32 = 117;
    pub const G_A_FIRST_FENCED: u32 = 118;
    pub const G_A_A_TASK: u32 = 119;
    pub const G_A_FIRST_NAMES_ITS_THING: u32 = 120;
    pub const G__a_task_they_faced: u32 = 121;
    pub const G_FIRST_TIME: u32 = 122;
    pub const G_reply_for: u32 = 123;
}


/// True when the first they are talking about is a task, in this line or the one before.
pub fn _a_task_they_faced(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    if rt::truthy(&rt::method(&rt::g(n::G_A_A_TASK), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_FIRST_NAMES_ITS_THING), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&{ let o2 = v_memory.clone(); if rt::truthy(&o2) { o2 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 0 /* turns */))? } else { V::None };
    'l5: for x3 in rt::iter(&rt::b(B::reversed, &[rt::slice(&rt::b(B::list, &[{ let o4 = v_turns.clone(); if rt::truthy(&o4) { o4 } else { V::list(vec![]) } }], &[])?, &V::Int(-4), &V::None, &V::None)?], &[])?)? {
        v_turn = x3;
        if (rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::get(&v_turn, rt::k(K + 1 /* user */))?) && rt::truthy(&rt::method(&rt::g(n::G_A_A_TASK), "search", &[rt::str(&rt::index(&v_turn, rt::k(K + 1 /* user */))?)], &[])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_task_they_faced: rt::Sig = rt::Sig { name: "_a_task_they_faced", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The one thing that helps a first time, or None for the floor to answer as before.
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_low = V::Undef;
    if !rt::truthy(&v_text) {
        return Ok(V::None);
    }
    v_low = rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&v_text))?)?], &[])?;
    if (!rt::truthy(&v_low) || rt::truthy(&rt::method(&v_low, "endswith", &[rt::k(K + 3 /* ? */).clone()], &[])?)) {
        return Ok(V::None);
    }
    if (!rt::truthy(&rt::method(&rt::g(n::G_A_FIRST_TIME), "search", &[v_low.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_FIRST_FENCED), "search", &[v_low.clone()], &[])?)) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::_a_task_they_faced(&[v_low.clone(), { let o7 = v_memory.clone(); if rt::truthy(&o7) { o7 } else { V::dict(rt::Dict::default()) } }])?) {
        return Ok(V::None);
    }
    return Ok(crate::compose::fallback_chain::_choose(&[rt::g(n::G_FIRST_TIME), { let o9 = v_memory.clone(); if rt::truthy(&o9) { o9 } else { V::dict(rt::Dict::default()) } }, v_low.clone(), V::None])?);
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_fallback, rt::import_from(crate::compose::ID, "fallback")?);
    rt::gset(n::G_A_FIRST_TIME, rt::pattern(rt::k(K + 4), &V::Int(2))?);
    rt::gset(n::G_A_FIRST_FENCED, rt::pattern(rt::k(K + 5), &V::Int(2))?);
    rt::gset(n::G_A_A_TASK, rt::pattern(rt::k(K + 6), &V::Int(2))?);
    rt::gset(n::G_A_FIRST_NAMES_ITS_THING, rt::pattern(rt::k(K + 7), &V::Int(2))?);
    rt::gset(n::G__a_task_they_faced, rt::def(&SIG__a_task_they_faced, vec![], self::_a_task_they_faced));
    rt::gset(n::G_FIRST_TIME, rt::k(K + 8).clone());
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![V::Undef, V::None], self::reply_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
