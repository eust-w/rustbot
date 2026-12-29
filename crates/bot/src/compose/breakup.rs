//! Generated from `bot/compose/breakup.py` by tools/py2rs.py.
//!
//! A break-up is not a broken bone, so the question after it is not about a ward.
//!
//! `A_MEDICAL_THREAD` counts a body, a bed or a thing that happened to one, and `broke` and `broken`
//! are in it because a broken leg is a body's. `broke up` is the same two words with the ending of a
//! relationship on them, so a thread that said it read as an injured body and the ask that follows a
//! rough patch - "is she going to be ok" - was answered with the pool for somebody ill:
//!
//!     my mum is having a hard time since her and dad broke up
//!     is she going to be ok
//!     >>> I would be guessing, and this is not a thing to guess about. Ask whoever is treating
//!         them, or ring 111.
//!
//! Nobody is treating her. `fallback._a_hard_time_and_not_a_body` already keeps the ward pools off a
//! rough patch, and it asks `A_MEDICAL_THREAD` whether there is a body in the thread - so the one word
//! `up` decided it. The fix lives here rather than in that regex because `bot/compose/fallback.py` is
//! over the size a change may be submitted at, and this module only ever replaces a reply already
//! chosen from the pools that name a patient: no other reply is touched, and no line is answered that
//! the composer got right.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 14;
const K: u32 = 515;

/// Where this module keeps its names.
pub mod n {
    pub const G_random: u32 = 460;
    pub const G_re: u32 = 461;
    pub const G_fallback: u32 = 462;
    pub const G_THE_ILL_POOLS: u32 = 463;
    pub const G_A_BREAK_UP: u32 = 464;
    pub const G__thread_said: u32 = 465;
    pub const G_answer_for: u32 = 466;
}


/// The last few turns of the talk, the bot's own included, as one lower-case string.
pub fn _thread_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_said = V::Undef;
    v_turns = rt::slice(&V::list({ let mut l1: Vec<V> = Vec::new();
    for x2 in rt::iter(&{ let o3 = rt::get(&v_memory, rt::k(K + 0 /* turns */))?; if rt::truthy(&o3) { o3 } else { V::list(vec![]) } })? {
    let v_turn = x2;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l1.push(v_turn.clone());
    }
l1 }), &V::Int(-3), &V::None, &V::None)?;
    v_said = V::list({ let mut l4: Vec<V> = Vec::new();
    for x5 in rt::iter(&v_turns)? {
    let v_turn = x5;
    l4.push(rt::str(&{ let o6 = rt::get(&v_turn, rt::k(K + 2 /* user */))?; if rt::truthy(&o6) { o6 } else { rt::k(K + 1 /*  */).clone() } }));
    }
l4 });
    let z7 = V::list({ let mut l8: Vec<V> = Vec::new();
    for x9 in rt::iter(&rt::slice(&v_turns, &V::Int(-1), &V::None, &V::None)?)? {
    let v_turn = x9;
    l8.push(rt::str(&{ let o10 = rt::get(&v_turn, rt::k(K + 3 /* bot */))?; if rt::truthy(&o10) { o10 } else { rt::k(K + 1 /*  */).clone() } }));
    }
l8 });
    rt::iadd(&mut v_said, &z7)?;
    let _ = rt::method(&v_said, "append", &[rt::str(&{ let o11 = v_line.clone(); if rt::truthy(&o11) { o11 } else { rt::k(K + 1 /*  */).clone() } })], &[])?;
    return Ok(rt::lower(&rt::method(rt::k(K + 4 /*   */), "join", &[v_said.clone()], &[])?)?);
}
static SIG__thread_said: rt::Sig = rt::Sig { name: "_thread_said", params: &["memory", "line"], positional: 2, vararg: false, kwarg: false };

/// The hard-patch answer where the ill-somebody pool was reached by a break-up, else None.
///
/// Only a reply from one of those pools is replaced, and only when taking the break-up words out
/// of the thread leaves nothing medical behind: `she broke her hip` / `is she going to be ok`
/// keeps the ward, and so does a thread that still says hospital or chemo somewhere.
pub fn answer_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_reply = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_said = V::Undef;
    let mut v_without_the_split = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_fresh = V::Undef;
    let mut v_seed = V::Undef;
    if (!rt::isa(&v_memory, &[B::dict]) || !rt::contains(&rt::g(n::G_THE_ILL_POOLS), &v_reply)?) {
        return Ok(V::None);
    }
    v_said = self::_thread_said(&[v_memory.clone(), v_text.clone()])?;
    if !rt::truthy(&rt::method(&rt::g(n::G_A_BREAK_UP), "search", &[v_said.clone()], &[])?) {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::method(&rt::g(crate::compose::fallback::n::G_A_HARD_TIME), "search", &[v_said.clone()], &[])?) {
        return Ok(V::None);
    }
    v_without_the_split = rt::method(&rt::g(n::G_A_BREAK_UP), "sub", &[rt::k(K + 4 /*   */).clone(), v_said.clone()], &[])?;
    if rt::truthy(&rt::method(&rt::g(crate::compose::fallback::n::G_A_MEDICAL_THREAD), "search", &[v_without_the_split.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(crate::compose::fallback::n::G_AN_ILLNESS), "search", &[v_without_the_split.clone()], &[])?) {
        return Ok(V::None);
    }
    v_pool = rt::g(crate::compose::fallback::n::G_UNKNOWN_HOW_IT_GOES_FOR_A_HARD_TIME);
    v_turns = V::list({ let mut l12: Vec<V> = Vec::new();
    for x13 in rt::iter(&{ let o14 = rt::get(&v_memory, rt::k(K + 0 /* turns */))?; if rt::truthy(&o14) { o14 } else { V::list(vec![]) } })? {
    let v_turn = x13;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l12.push(v_turn.clone());
    }
l12 });
    v_last = if rt::truthy(&v_turns) { rt::str(&{ let o15 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 3 /* bot */))?; if rt::truthy(&o15) { o15 } else { rt::k(K + 1 /*  */).clone() } }) } else { rt::k(K + 1 /*  */).clone() };
    v_fresh = { let o16 = V::list({ let mut l17: Vec<V> = Vec::new();
    for x18 in rt::iter(&v_pool)? {
    let v_line = x18;
    if !!rt::eq(&v_line, &v_last) { continue; }
    l17.push(v_line.clone());
    }
l17 }); if rt::truthy(&o16) { o16 } else { rt::b(B::list, &[v_pool.clone()], &[])? } };
    v_seed = rt::add(&rt::mul(&V::int(rt::len(&v_turns)?), &V::Int(7919))?, &rt::b(B::sum, &[rt::generator({ let mut l19: Vec<V> = Vec::new();
    for x20 in rt::iter(&rt::lower(&rt::str(&{ let o21 = v_text.clone(); if rt::truthy(&o21) { o21 } else { rt::k(K + 1 /*  */).clone() } }))?)? {
    let v_c = x20;
    l19.push(rt::b(B::ord, &[v_c.clone()], &[])?);
    }
l19 })], &[])?)?;
    return Ok(rt::method(&rt::b(B::random_Random, &[v_seed.clone()], &[])?, "choice", &[v_fresh.clone()], &[])?);
}
static SIG_answer_for: rt::Sig = rt::Sig { name: "answer_for", params: &["text", "reply", "memory"], positional: 3, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_fallback, rt::import_from(crate::compose::ID, "fallback")?);
    rt::gset(n::G_THE_ILL_POOLS, rt::add(&rt::g_checked(crate::compose::fallback::n::G_UNKNOWN_HOW_IT_GOES_FOR_SOMEONE, "UNKNOWN_HOW_IT_GOES_FOR_SOMEONE")?, &rt::g_checked(crate::compose::fallback::n::G_UNKNOWN_HOW_LONG_IN_HOSPITAL, "UNKNOWN_HOW_LONG_IN_HOSPITAL")?)?);
    rt::gset(n::G_A_BREAK_UP, rt::pattern(rt::k(K + 5), &V::Int(0))?);
    rt::gset(n::G__thread_said, rt::def(&SIG__thread_said, vec![], self::_thread_said));
    rt::gset(n::G_answer_for, rt::def(&SIG_answer_for, vec![], self::answer_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
