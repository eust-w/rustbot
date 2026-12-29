//! Generated from `bot/memory/deadline.py` by tools/py2rs.py.
//!
//! A line that is only a deadline is a deadline on the plan the chat is already on.
//!
//! "we want to save 3000 pounds" / "by december" is a person adding the date to a goal they have just
//! given, and the bot answered "I'm listening - say more if it helps." Nothing in "by december" can
//! be looked up on its own, so the lookup finds nothing, and every reader that wants a thing named
//! passes it by. The plan being paced is the one said a turn ago, and the date is the only new fact
//! in the line.
//!
//! So the line is read as the plan with the date on it ("we want to save 3000 pounds by december"),
//! and the entry that answered the goal answers that: the saving entry works the per-month figure out
//! from the date, where the goal alone gets the general advice. The words of the plan are never
//! invented - they are the turn before this one, unchanged - and the module passes on everything
//! else:
//!
//! * a deadline needs a plan in front of it. "by december" as the first thing said is a fragment,
//!   and a conversation that opens with it has nothing to pace yet.
//! * the plan has to be a plan: the line before has to ask for nothing and carry a goal in it ("we
//!   want to save 3000 pounds", "i need to get the kitchen done"). A date after a question is a
//!   date for that question's answer, and after a plain statement of fact ("my exam is in june") it
//!   is not a deadline at all.
//! * the line has to name nothing but a date. "by december i want to be in a flat" names what they
//!   want and keeps its own turn.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 308;
const K: u32 = 56766;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 24860;
    pub const G_topics: u32 = 24861;
    pub const G_DEADLINE: u32 = 24862;
    pub const G_WHEN: u32 = 24863;
    pub const G_MONEY: u32 = 24864;
    pub const G_FILLER: u32 = 24865;
    pub const G_the_deadline: u32 = 24866;
    pub const G__a_plan: u32 = 24867;
    pub const G_follow_up: u32 = 24868;
}


/// The date part of a line that is only a deadline ("by december" -> "december"), or "".
pub fn the_deadline(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_when = V::Undef;
    if !rt::isa(&v_text, &[B::str]) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_found = rt::method(&rt::g(n::G_DEADLINE), "match", &[v_text.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_when = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::method(&v_found, "group", &[rt::k(K + 2 /* when */).clone()], &[])?)?)?], &[])?;
    if (!rt::truthy(&v_when) || !rt::truthy(&rt::method(&rt::g(n::G_WHEN), "match", &[v_when.clone()], &[])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(v_when.clone());
}
static SIG_the_deadline: rt::Sig = rt::Sig { name: "the_deadline", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line before is a plan the date can be put on.
pub fn _a_plan(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_words = V::Undef;
    v_said = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1 = v_said.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_said) || rt::truthy(&rt::method(&v_said, "endswith", &[rt::k(K + 3 /* ? */).clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    v_words = V::list({ let mut l2: Vec<V> = Vec::new();
    for x3 in rt::iter(&crate::memory::topics::words(&[v_said.clone()])?)? {
    let v_word = x3;
    if !!rt::contains(&rt::g(n::G_FILLER), &v_word)? { continue; }
    l2.push(v_word.clone());
    }
l2 });
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_MONEY), "search", &[v_said.clone()], &[])?)));
}
static SIG__a_plan: rt::Sig = rt::Sig { name: "_a_plan", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The plan this deadline belongs to, or "" when the line is not that turn.
pub fn follow_up(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_when = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_plan = V::Undef;
    v_when = self::the_deadline(&[v_text.clone()])?;
    if !rt::truthy(&v_when) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_turns = V::list({ let mut l4: Vec<V> = Vec::new();
    for x5 in rt::iter(&{ let o6 = rt::get(&{ let o8 = v_memory.clone(); if rt::truthy(&o8) { o8 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* turns */))?; if rt::truthy(&o6) { o6 } else { V::list(vec![]) } })? {
    let v_turn = x5;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l4.push(v_turn.clone());
    }
l4 });
    'l10: for x9 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_turns, &V::Int(-3), &V::None, &V::None)?], &[])?)? {
        v_turn = x9;
        v_said = rt::str(&{ let o11 = rt::get(&v_turn, rt::k(K + 5 /* user */))?; if rt::truthy(&o11) { o11 } else { rt::k(K + 0 /*  */).clone() } });
        if rt::truthy(&self::_a_plan(&[v_said.clone()])?) {
            v_plan = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::method(&rt::strip(&v_said)?, "rstrip", &[rt::k(K + 6 /* .!, */).clone()], &[])?)?], &[])?;
            return Ok(rt::add(&rt::add(&v_plan, rt::k(K + 7 /*  by  */))?, &v_when)?);
        }
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG_follow_up: rt::Sig = rt::Sig { name: "follow_up", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_topics, rt::import_from(crate::memory::ID, "topics")?);
    rt::gset(n::G_DEADLINE, rt::pattern(rt::k(K + 8), &V::Int(2))?);
    rt::gset(n::G_WHEN, rt::pattern(rt::k(K + 9), &V::Int(2))?);
    rt::gset(n::G_MONEY, rt::pattern(rt::k(K + 10 /* £\\s?\\d|\\b\\d+\\s?(?:grand|pounds?|quid)\\b|\\b\\d{3,}\\b */), &V::Int(2))?);
    rt::gset(n::G_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 11))?], &[])?);
    rt::gset(n::G_the_deadline, rt::def(&SIG_the_deadline, vec![], self::the_deadline));
    rt::gset(n::G__a_plan, rt::def(&SIG__a_plan, vec![], self::_a_plan));
    rt::gset(n::G_follow_up, rt::def(&SIG_follow_up, vec![], self::follow_up));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
