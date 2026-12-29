//! Generated from `bot/memory/goals.py` by tools/py2rs.py.
//!
//! A loss the chat already has the reason for is not a loss that needs checking.
//!
//!     im trying to lose weight
//!       -> Change a few things you can keep doing rather than going on a diet ...
//!     i lost 2 kg
//!       -> Was that on purpose, or has it been dropping on its own? If it's going without you
//!          trying, a word with the GP is worth it.                        (main)
//!
//! That reply belongs to weight coming off by itself, which is worth a word with a doctor. Here the
//! person said one turn ago that they were trying to lose it, so the answer is a shrug at a plan
//! working, and the figure said back. Nobody wants to be asked whether their diet was on purpose.
//!
//! The rule is about the room, not the words: the same line in a chat with no plan to lose weight on
//! file keeps the check, because there it is unexplained loss. Nothing else changes - "i lost my job"
//! is still bad news, and "i lost 2 kg" on its own is still the check, because nothing in the chat
//! says the person wanted to.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 319;
const K: u32 = 58412;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 26188;
    pub const G_A_LOSS: u32 = 26189;
    pub const G_A_PLAN_TO_LOSE: u32 = 26190;
    pub const G_GLUED_UNIT: u32 = 26191;
    pub const G_SAID_BACK: u32 = 26192;
    pub const G_FIRST: u32 = 26193;
    pub const G_HOW_GOING: u32 = 26194;
    pub const G_PROGRESS_REPLY: u32 = 26195;
    pub const G__NUMBER_WORDS: u32 = 26196;
    pub const G__tidy: u32 = 26197;
    pub const G__the_plan_to_lose: u32 = 26198;
    pub const G__the_turn_that_said_it: u32 = 26199;
    pub const G_the_loss_that_was_the_plan: u32 = 26200;
    pub const G__the_progress: u32 = 26201;
    pub const G_a_progress_asked: u32 = 26202;
}


/// "2kg" -> "2 kg", "half a stone" -> "Half a stone".
pub fn _tidy(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_how = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(&rt::g(n::G_GLUED_UNIT), "sub", &[{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["m"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_m = a[0].clone();
    Ok(rt::add(rt::k(K + 0 /*   */), &rt::method(&v_m, "group", &[V::Int(1)], &[])?)?)
}) }, rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o1 = v_how.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?], &[])?;
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&v_said)?], &[])?;
    return Ok(if rt::truthy(&v_said) { rt::add(&rt::method(&rt::slice(&v_said, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)? } else { v_said.clone() });
}
static SIG__tidy: rt::Sig = rt::Sig { name: "_tidy", params: &["how"], positional: 1, vararg: false, kwarg: false };

/// True when the chat holds an aim to lose weight, in the store's own words.
pub fn _the_plan_to_lose(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_user = V::Undef;
    let mut v_said = V::Undef;
    let mut v_key = V::Undef;
    let mut v_value = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_user = if rt::isa(&rt::get(&v_memory, rt::k(K + 2 /* user */))?, &[B::dict]) { rt::get(&v_memory, rt::k(K + 2 /* user */))? } else { V::dict(rt::Dict::default()) };
    v_said = V::list(vec![]);
    'l4: for x3 in rt::iter(rt::k(K + 3))? {
        v_key = x3;
        v_value = rt::get(&v_user, &v_key)?;
        if rt::isa(&v_value, &[B::str]) {
            let _ = rt::method(&v_said, "append", &[v_value.clone()], &[])?;
        }
    }
    'l6: for x5 in rt::iter(rt::k(K + 4))? {
        v_key = x5;
        v_value = rt::get(&v_user, &v_key)?;
        if rt::isa(&v_value, &[B::list, B::tuple]) {
            let _ = rt::method(&v_said, "extend", &[rt::generator({ let mut l7: Vec<V> = Vec::new();
            for x8 in rt::iter(&v_value)? {
            let v_item = x8;
            l7.push(rt::str(&v_item));
            }
l7 })], &[])?;
        }
    }
    return Ok(V::Bool({ let mut r9 = false;
    'g9: for x10 in rt::iter(&v_said)? {
    let v_text = x10;
    if !rt::truthy(&v_text) { continue; }
    if rt::truthy(&rt::method(&rt::g(n::G_A_PLAN_TO_LOSE), "search", &[v_text.clone()], &[])?) { r9 = true; break 'g9; }
    }
r9 }));
}
static SIG__the_plan_to_lose: rt::Sig = rt::Sig { name: "_the_plan_to_lose", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// How many times the chat has been told about a loss, this line included.
pub fn _the_turn_that_said_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_seen = V::Undef;
    let mut v_turn = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 5 /* turns */))? } else { V::None };
    v_seen = V::Int(0);
    'l13: for x11 in rt::iter(&rt::b(B::list, &[{ let o12 = v_turns.clone(); if rt::truthy(&o12) { o12 } else { V::list(vec![]) } }], &[])?)? {
        v_turn = x11;
        if (rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::method(&rt::g(n::G_A_LOSS), "search", &[rt::str(&{ let o14 = rt::get(&v_turn, rt::k(K + 2 /* user */))?; if rt::truthy(&o14) { o14 } else { rt::k(K + 1 /*  */).clone() } })], &[])?)) {
            let z15 = V::Int(1);
            rt::iadd(&mut v_seen, &z15)?;
        }
    }
    return Ok(v_seen.clone());
}
static SIG__the_turn_that_said_it: rt::Sig = rt::Sig { name: "_the_turn_that_said_it", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The reply to a loss said in a chat that was already trying to lose it, or "".
pub fn the_loss_that_was_the_plan(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_match = V::Undef;
    let mut v_how = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_reply = V::Undef;
    v_match = rt::method(&rt::g(n::G_A_LOSS), "search", &[rt::str(&{ let o16 = v_text.clone(); if rt::truthy(&o16) { o16 } else { rt::k(K + 1 /*  */).clone() } })], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if !rt::truthy(&self::_the_plan_to_lose(&[v_memory.clone()])?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_how = self::_tidy(&[rt::method(&v_match, "group", &[rt::k(K + 6 /* how */).clone()], &[])?])?;
    v_pool = if rt::le(&self::_the_turn_that_said_it(&[v_memory.clone()])?, &V::Int(1))? { rt::g(n::G_FIRST) } else { rt::g(n::G_SAID_BACK) };
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 5 /* turns */))? } else { V::None };
    v_reply = rt::index(&v_pool, &rt::rem(&V::int(rt::len(&{ let o17 = v_turns.clone(); if rt::truthy(&o17) { o17 } else { rt::k(K + 7).clone() } })?), &V::int(rt::len(&v_pool)?))?)?;
    if rt::contains(&v_reply, rt::k(K + 8 /* {X} */))? {
        v_reply = rt::method(&v_reply, "replace", &[rt::k(K + 8 /* {X} */).clone(), v_how.clone()], &[])?;
    } else {
        v_reply = rt::method(&v_reply, "replace", &[rt::k(K + 9 /* {x2} */).clone(), rt::add(&rt::lower(&rt::slice(&v_how, &V::None, &V::Int(1), &V::None)?)?, &rt::slice(&v_how, &V::Int(1), &V::None, &V::None)?)?], &[])?;
    }
    if (rt::isa(&v_memory, &[B::dict]) && rt::isa(&rt::get(&v_memory, rt::k(K + 2 /* user */))?, &[B::dict])) {
        let w19 = { let mut d18 = rt::Dict::default();
rt::dict_put(&mut d18, rt::k(K + 10 /* lost */).clone(), v_how.clone())?;
V::dict(d18) };
        rt::set_index(&rt::index(&v_memory, rt::k(K + 2 /* user */))?, rt::k(K + 11 /* progress */), w19)?;
    }
    return Ok(v_reply.clone());
}
static SIG_the_loss_that_was_the_plan: rt::Sig = rt::Sig { name: "the_loss_that_was_the_plan", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The figure the chat holds for the plan in hand, or "".
pub fn _the_progress(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_user = V::Undef;
    let mut v_progress = V::Undef;
    let mut v_lost = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_user = if rt::isa(&rt::get(&v_memory, rt::k(K + 2 /* user */))?, &[B::dict]) { rt::get(&v_memory, rt::k(K + 2 /* user */))? } else { V::dict(rt::Dict::default()) };
    v_progress = if rt::isa(&rt::get(&v_user, rt::k(K + 11 /* progress */))?, &[B::dict]) { rt::get(&v_user, rt::k(K + 11 /* progress */))? } else { V::dict(rt::Dict::default()) };
    v_lost = rt::strip(&rt::str(&{ let o22 = rt::get(&v_progress, rt::k(K + 10 /* lost */))?; if rt::truthy(&o22) { o22 } else { rt::k(K + 1 /*  */).clone() } }))?;
    return Ok(if (rt::truthy(&v_lost) && !rt::contains(rt::k(K + 12), &rt::lower(&v_lost)?)?) { v_lost.clone() } else { rt::k(K + 1 /*  */).clone() });
}
static SIG__the_progress: rt::Sig = rt::Sig { name: "_the_progress", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The reply to "how am i doing" when the chat holds a figure for the plan, or "".
///
/// Nothing else answers it: without a figure on file the line is a general question about a diet
/// and the knowledge base's answer is the right one, so this returns "" and that answer stands.
pub fn a_progress_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_lost = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_reply = V::Undef;
    if !rt::truthy(&rt::method(&rt::g(n::G_HOW_GOING), "match", &[rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o23 = v_text.clone(); if rt::truthy(&o23) { o23 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?], &[])?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_lost = self::_the_progress(&[v_memory.clone()])?;
    if !rt::truthy(&v_lost) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 5 /* turns */))? } else { V::None };
    v_reply = rt::index(&rt::g(n::G_PROGRESS_REPLY), &rt::rem(&V::int(rt::len(&{ let o24 = v_turns.clone(); if rt::truthy(&o24) { o24 } else { rt::k(K + 7).clone() } })?), &V::int(rt::len(&rt::g(n::G_PROGRESS_REPLY))?))?)?;
    return Ok(rt::method(&rt::method(&v_reply, "replace", &[rt::k(K + 8 /* {X} */).clone(), v_lost.clone()], &[])?, "replace", &[rt::k(K + 9 /* {x2} */).clone(), rt::add(&rt::lower(&rt::slice(&v_lost, &V::None, &V::Int(1), &V::None)?)?, &rt::slice(&v_lost, &V::Int(1), &V::None, &V::None)?)?], &[])?);
}
static SIG_a_progress_asked: rt::Sig = rt::Sig { name: "a_progress_asked", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_A_LOSS, rt::pattern(rt::k(K + 13), &V::Int(2))?);
    rt::gset(n::G_A_PLAN_TO_LOSE, rt::pattern(rt::k(K + 14), &V::Int(2))?);
    rt::gset(n::G_GLUED_UNIT, rt::pattern(rt::k(K + 15 /* (?<=\\d)(kgs?|kilos?|pounds?|lbs?|stone)\\b */), &V::Int(2))?);
    rt::gset(n::G_SAID_BACK, rt::k(K + 16).clone());
    rt::gset(n::G_FIRST, rt::k(K + 17).clone());
    rt::gset(n::G_HOW_GOING, rt::pattern(rt::k(K + 18), &V::Int(2))?);
    rt::gset(n::G_PROGRESS_REPLY, rt::k(K + 19).clone());
    rt::gset(n::G__NUMBER_WORDS, rt::k(K + 20).clone());
    rt::gset(n::G__tidy, rt::def(&SIG__tidy, vec![], self::_tidy));
    rt::gset(n::G__the_plan_to_lose, rt::def(&SIG__the_plan_to_lose, vec![], self::_the_plan_to_lose));
    rt::gset(n::G__the_turn_that_said_it, rt::def(&SIG__the_turn_that_said_it, vec![], self::_the_turn_that_said_it));
    rt::gset(n::G_the_loss_that_was_the_plan, rt::def(&SIG_the_loss_that_was_the_plan, vec![], self::the_loss_that_was_the_plan));
    rt::gset(n::G__the_progress, rt::def(&SIG__the_progress, vec![], self::_the_progress));
    rt::gset(n::G_a_progress_asked, rt::def(&SIG_a_progress_asked, vec![], self::a_progress_asked));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
