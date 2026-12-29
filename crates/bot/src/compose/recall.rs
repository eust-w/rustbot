//! Generated from `bot/compose/recall.py` by tools/py2rs.py.
//!
//! A plan said back on its own, with something to say after it.
//!
//! "What am i doing this week" is answered out of the store, and when the store holds one plan the
//! answer is that line and nothing else:
//!
//!     i have an exam on friday  /  what am i doing this week
//!       "You have an exam on friday."
//!
//! It is the right fact and it is the whole reply. A friend told what the week holds says the thing
//! and then says something with it; reading the plan out and stopping is the person's own sentence
//! handed back, which is the one thing a reply must not be.
//!
//! So a single plan gets a short tail. The tail asks about the plan, never about the chat, and it is
//! left off when the plan is long enough that the line already has a shape of its own. Several plans
//! need no tail: two sentences read back are a list, and the second is the thing to say after the
//! first.
//!
//! Nor does a plan that was said back on the last turn: a repeat is framed as the repeat it is
//! ("Same answer, and it covers this: ..."), and that framing can only see the sentence itself.
//!
//! Two plans get no tail at all. One that names nothing but the days has no thing for "it" to hold,
//! and one that is a funeral is not an errand: after a death the reply does not move to the
//! arrangements unless the person asks.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 82;
const K: u32 = 7292;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 8650;
    pub const G_pick: u32 = 8651;
    pub const G_TAILS: u32 = 8652;
    pub const G_LONG_PLAN: u32 = 8653;
    pub const G_PLAN_WORDS: u32 = 8654;
    pub const G_GRIEF_PLAN: u32 = 8655;
    pub const G__is_a_death: u32 = 8656;
    pub const G__said_on_the_last_turn: u32 = 8657;
    pub const G__names_a_thing: u32 = 8658;
    pub const G_with_a_tail: u32 = 8659;
}


/// True when the plan itself is a death, a funeral, or the arrangements around one.
///
/// The arrangements are not the only way a plan names a death: "my mums death anniversary" and
/// "my dads death certificate appointment" are both a death with a date on it, and asking what
/// to have ready for them is the same misreading as asking it of a funeral.
pub fn _is_a_death(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_GRIEF_PLAN), "search", &[v_said.clone()], &[])?)));
}
static SIG__is_a_death: rt::Sig = rt::Sig { name: "_is_a_death", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// True when the bot's own last line was this plan.
///
/// The tail is a question the bot puts after its own sentence, so the repeat reading has to
/// look through it: the same plan handed back twice in a row is the same answer twice, and
/// the turn that says so can only see it if the second one is the sentence on its own.
pub fn _said_on_the_last_turn(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_bot = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 0 /* turns */))? } else { V::None };
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(V::Bool(false));
    }
    v_last = if rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict]) { rt::index(&v_turns, &V::Int(-1))? } else { V::dict(rt::Dict::default()) };
    v_bot = rt::strip(&rt::str(&{ let o2 = rt::get(&v_last, rt::k(K + 2 /* bot */))?; if rt::truthy(&o2) { o2 } else { rt::k(K + 1 /*  */).clone() } }))?;
    return Ok({ let o4 = V::Bool(rt::truthy(&v_bot)); if !rt::truthy(&o4) { o4 } else { { let o3 = V::Bool(rt::eq(&v_bot, &v_said)); if rt::truthy(&o3) { o3 } else { rt::method(&v_bot, "startswith", &[rt::add(&v_said, rt::k(K + 3 /*   */))?], &[])? } } } });
}
static SIG__said_on_the_last_turn: rt::Sig = rt::Sig { name: "_said_on_the_last_turn", params: &["said", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the plan says what it is about, so "it" in the tail has something to hold.
pub fn _names_a_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    return Ok(V::Bool({ let mut r5 = false;
    'g5: for x6 in rt::iter(&rt::slice(&rt::split(&rt::method(&v_said, "strip", &[rt::k(K + 4 /*  . */).clone()], &[])?)?, &V::Int(1), &V::None, &V::None)?)? {
    let v_word = x6;
    if (rt::truthy(&rt::method(&v_word, "isalpha", &[], &[])?) && !rt::contains(&rt::g(n::G_PLAN_WORDS), &rt::lower(&v_word)?)?) { r5 = true; break 'g5; }
    }
r5 }));
}
static SIG__names_a_thing: rt::Sig = rt::Sig { name: "_names_a_thing", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The one plan said back, and a short question after it.
///
/// `said` is the sentence the store already built, ending in a full stop. Nothing about the
/// plan is added, and the tail asks about the plan rather than saying anything about the world.
pub fn with_a_tail(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_memory = a[1].clone();
    v_said = rt::strip(&rt::str(&{ let o7 = v_said.clone(); if rt::truthy(&o7) { o7 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if (!rt::truthy(&v_said) || rt::gt(&V::int(rt::len(&v_said)?), &rt::g(n::G_LONG_PLAN))? || rt::gt(&rt::method(&v_said, "count", &[rt::k(K + 5 /* . */).clone()], &[])?, &V::Int(1))?) {
        return Ok(v_said.clone());
    }
    if (!rt::truthy(&self::_names_a_thing(&[v_said.clone()])?) || rt::truthy(&self::_is_a_death(&[v_said.clone()])?)) {
        return Ok(v_said.clone());
    }
    if rt::truthy(&self::_said_on_the_last_turn(&[v_said.clone(), v_memory.clone()])?) {
        return Ok(v_said.clone());
    }
    return Ok(rt::add(&rt::add(&v_said, rt::k(K + 3 /*   */))?, &crate::compose::pick(&[rt::b(B::list, &[rt::g(n::G_TAILS)], &[])?, v_memory.clone(), v_said.clone()])?)?);
}
static SIG_with_a_tail: rt::Sig = rt::Sig { name: "with_a_tail", params: &["said", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_TAILS, rt::k(K + 6).clone());
    rt::gset(n::G_LONG_PLAN, V::Int(78));
    rt::gset(n::G_PLAN_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 7))?], &[])?);
    rt::gset(n::G_GRIEF_PLAN, rt::pattern(rt::k(K + 8), &V::Int(2))?);
    rt::gset(n::G__is_a_death, rt::def(&SIG__is_a_death, vec![], self::_is_a_death));
    rt::gset(n::G__said_on_the_last_turn, rt::def(&SIG__said_on_the_last_turn, vec![], self::_said_on_the_last_turn));
    rt::gset(n::G__names_a_thing, rt::def(&SIG__names_a_thing, vec![], self::_names_a_thing));
    rt::gset(n::G_with_a_tail, rt::def(&SIG_with_a_tail, vec![], self::with_a_tail));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
