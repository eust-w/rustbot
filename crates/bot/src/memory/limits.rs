//! Generated from `bot/memory/limits.py` by tools/py2rs.py.
//!
//! A limit on what somebody can do, said out loud: a fact about the plan, not a symptom.
//!
//! People bring a trip or an afternoon out with a limit already in it - "Im taking my mum to Rome in
//! April." / "She cant walk far.", "my dad cant walk far so we need somewhere flat", "two adults, one
//! is in a wheelchair" - and on main every one of those lines was answered badly, in three different
//! ways:
//!
//!     She cant walk far.                     -> How long has that been going on with your mum?
//!     Two adults, one is in a wheelchair.    -> Got it - two adults, one is in a wheelchair.
//!     my dad cant walk far so we need ...    -> Somewhere flat - fair enough. What's stopped it
//!                                               happening so far?
//!     she cant walk far                      -> I'm with you. Keep going if you want to.
//!
//! The first is the worst of them. A person saying what their mum can manage on a trip is not asking
//! for a health interview about her, and the question ("how long has that been going on") reads as if
//! the holiday had not been mentioned. A friend hears a limit and says what it means for the plan: one
//! thing a morning, a sit-down between, a taxi for the last stretch, and the step-free way in.
//!
//! Four things keep this from answering lines it has no business in:
//!
//! * the shape is a limit in the words people use for one - cannot walk far, cannot manage stairs,
//!   cannot stand for long, uses a stick, is in a wheelchair - and nothing else.
//! * a line that reports a symptom is not a limit: "she cant walk far and her leg is swollen" is for
//!   the health answers and safety's first. The same goes for a diagnosis or a treatment, because the
//!   question there is about the illness rather than the plan.
//! * an animal's limit is its own conversation ("my dog is 14 and cant walk far" is a question about
//!   the end of a dog's life, not about a step-free entrance).
//! * a line that asks something is left to the module that can answer it, so "can my mum with a stick
//!   get round the museum" keeps its question.
//!
//! The limit is also kept in `memory["limits"]`, because it is a fact about the person that holds for
//! the rest of the chat: a plan offered two turns later should know the walk is short.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 331;
const K: u32 = 58882;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 26533;
    pub const G_pick: u32 = 26534;
    pub const G__PERSON: u32 = 26535;
    pub const G__CANNOT: u32 = 26536;
    pub const G__WALK: u32 = 26537;
    pub const G__LIMIT_VERB: u32 = 26538;
    pub const G__AID: u32 = 26539;
    pub const G__IN_A_CHAIR: u32 = 26540;
    pub const G__FLAT: u32 = 26541;
    pub const G__NO_WALKS: u32 = 26542;
    pub const G__RULE_LEAD: u32 = 26543;
    pub const G__RULE_TAIL: u32 = 26544;
    pub const G__STAIRS_SAID: u32 = 26545;
    pub const G__REFUSES_AID: u32 = 26546;
    pub const G__DISLIKES_THE_WALK: u32 = 26547;
    pub const G__PUSHCHAIR: u32 = 26548;
    pub const G__FLAT_IS_A_HOME: u32 = 26549;
    pub const G__ILLNESS: u32 = 26550;
    pub const G__PET: u32 = 26551;
    pub const G__ASKS: u32 = 26552;
    pub const G__A_TRIP: u32 = 26553;
    pub const G__the_trip_is_on: u32 = 26554;
    pub const G_WALK_REPLIES: u32 = 26555;
    pub const G_STAIRS_REPLIES: u32 = 26556;
    pub const G_CHAIR_REPLIES: u32 = 26557;
    pub const G__kind: u32 = 26558;
    pub const G_names_a_limit: u32 = 26559;
    pub const G_reply: u32 = 26560;
    pub const G__turns: u32 = 26561;
    pub const G_said: u32 = 26562;
}


/// Whether a trip or a day out is on the table for this limit to shape.
///
/// The line itself can bring one ("my dad cant walk far so we need somewhere flat", "where should
/// we go at half term"), or the chat already has one - a place, a plan, or a turn that named a
/// trip. The place is the strongest sign, because a person who has said where they are going does
/// not have to say it again when the limit comes up a turn later.
pub fn _the_trip_is_on(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_known = V::Undef;
    let mut v_turn = V::Undef;
    if rt::truthy(&rt::method(&rt::g(n::G__A_TRIP), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__FLAT), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__FLAT_IS_A_HOME), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    v_known = if rt::isa(&v_memory, &[B::dict]) { rt::get(&{ let o2 = v_memory.clone(); if rt::truthy(&o2) { o2 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 0 /* user */))? } else { V::None };
    if rt::isa(&v_known, &[B::dict]) {
        if rt::truthy(&V::list({ let mut l3: Vec<V> = Vec::new();
        for x4 in rt::iter(&{ let o5 = rt::get(&v_known, rt::k(K + 1 /* places */))?; if rt::truthy(&o5) { o5 } else { V::list(vec![]) } })? {
        let v_place = x4;
        if !rt::truthy(&rt::strip(&rt::str(&v_place))?) { continue; }
        l3.push(v_place.clone());
        }
l3 })) {
            return Ok(V::Bool(true));
        }
        if rt::truthy(&rt::method(&rt::g(n::G__A_TRIP), "search", &[rt::str(&{ let o6 = rt::get(&v_known, rt::k(K + 3 /* plan */))?; if rt::truthy(&o6) { o6 } else { rt::k(K + 2 /*  */).clone() } })], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    'l8: for x7 in rt::iter(&rt::slice(&self::_turns(&[v_memory.clone()])?, &V::Int(-4), &V::None, &V::None)?)? {
        v_turn = x7;
        if (rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::method(&rt::g(n::G__A_TRIP), "search", &[rt::str(&{ let o9 = rt::get(&v_turn, rt::k(K + 0 /* user */))?; if rt::truthy(&o9) { o9 } else { rt::k(K + 2 /*  */).clone() } })], &[])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__the_trip_is_on: rt::Sig = rt::Sig { name: "_the_trip_is_on", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// Which limit the line is, or None. The aid comes first: an aid decides a whole day.
pub fn _kind(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_aid = V::Undef;
    let mut v_said = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_rule = V::Undef;
    if rt::truthy(&rt::method(&rt::g(n::G__IN_A_CHAIR), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 4 /* chair */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__AID), "search", &[v_clean.clone()], &[])?) {
        v_aid = rt::lower(&rt::method(&rt::method(&rt::g(n::G__AID), "search", &[v_clean.clone()], &[])?, "group", &[V::Int(0)], &[])?)?;
        if (rt::contains(&v_aid, rt::k(K + 5 /* wheelchair */))? || rt::contains(&v_aid, rt::k(K + 6 /* scooter */))?) {
            return Ok(rt::k(K + 4 /* chair */).clone());
        }
        return Ok(rt::k(K + 7 /* walk */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__LIMIT_VERB), "search", &[v_clean.clone()], &[])?) {
        v_said = rt::lower(&rt::method(&rt::method(&rt::g(n::G__LIMIT_VERB), "search", &[v_clean.clone()], &[])?, "group", &[V::Int(0)], &[])?)?;
        if rt::contains(&v_said, rt::k(K + 8 /* stairs */))? {
            return Ok(rt::k(K + 8 /* stairs */).clone());
        }
        return Ok(rt::k(K + 7 /* walk */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__DISLIKES_THE_WALK), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 7 /* walk */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__FLAT), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 7 /* walk */).clone());
    }
    v_lead = rt::method(&rt::g(n::G__RULE_LEAD), "match", &[v_clean.clone()], &[])?;
    v_rule = rt::method(&rt::g(n::G__NO_WALKS), "match", &[v_clean.clone(), if rt::truthy(&v_lead) { rt::method(&v_lead, "end", &[], &[])? } else { V::Int(0) }], &[])?;
    if (rt::truthy(&v_rule) && rt::truthy(&rt::method(&rt::g(n::G__RULE_TAIL), "match", &[rt::slice(&v_clean, &rt::method(&v_rule, "end", &[], &[])?, &V::None, &V::None)?], &[])?)) {
        return Ok(if rt::truthy(&rt::method(&rt::g(n::G__STAIRS_SAID), "search", &[rt::method(&v_rule, "group", &[V::Int(0)], &[])?], &[])?) { rt::k(K + 8 /* stairs */).clone() } else { rt::k(K + 7 /* walk */).clone() });
    }
    return Ok(V::None);
}
static SIG__kind: rt::Sig = rt::Sig { name: "_kind", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// Whether the line names something the person cannot do, or None.
///
/// "she cant walk far", "he is in a wheelchair", "two adults, one needs the stairs to himself":
/// the kind of limit, without needing the chat to be about a trip. A line like this is a fact
/// about somebody, and a sentence of the answer already given is not the answer to it.
pub fn names_a_limit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(self::_kind(&[rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::method(&rt::str(&{ let o10 = v_text.clone(); if rt::truthy(&o10) { o10 } else { rt::k(K + 2 /*  */).clone() } }), "replace", &[rt::k(K + 10 /* ’ */).clone(), rt::k(K + 11 /* ' */).clone()], &[])?)?], &[])?])?);
}
static SIG_names_a_limit: rt::Sig = rt::Sig { name: "names_a_limit", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// A reply that turns a limit into a plan, or None when the line is not one.
pub fn reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_limits = V::Undef;
    let mut v_pool = V::Undef;
    v_clean = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::method(&rt::str(&{ let o11 = v_text.clone(); if rt::truthy(&o11) { o11 } else { rt::k(K + 2 /*  */).clone() } }), "replace", &[rt::k(K + 10 /* ’ */).clone(), rt::k(K + 11 /* ' */).clone()], &[])?)?], &[])?;
    if (!rt::truthy(&v_clean) || rt::gt(&V::int(rt::len(&rt::split(&v_clean)?)?), &V::Int(18))?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__PET), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__ILLNESS), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__REFUSES_AID), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__PUSHCHAIR), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_kind = self::_kind(&[v_clean.clone()])?;
    if !rt::truthy(&v_kind) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::method(&v_clean, "rstrip", &[], &[])?, "endswith", &[rt::k(K + 12 /* ? */).clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__ASKS), "match", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::_the_trip_is_on(&[v_clean.clone(), v_memory.clone()])?) {
        return Ok(V::None);
    }
    v_kept = { let mut d12 = rt::Dict::default();
rt::dict_put(&mut d12, rt::k(K + 13 /* kind */).clone(), v_kind.clone())?;
rt::dict_put(&mut d12, rt::k(K + 14 /* text */).clone(), v_clean.clone())?;
rt::dict_put(&mut d12, rt::k(K + 15 /* turn */).clone(), V::int(rt::len(&self::_turns(&[v_memory.clone()])?)?))?;
V::dict(d12) };
    if rt::isa(&v_memory, &[B::dict]) {
        v_limits = rt::get(&v_memory, rt::k(K + 16 /* limits */))?;
        if !rt::isa(&v_limits, &[B::list]) {
            v_limits = V::list(vec![]);
        }
        let _ = rt::method(&v_limits, "append", &[v_kept.clone()], &[])?;
        let w13 = rt::slice(&v_limits, &V::Int(-6), &V::None, &V::None)?;
        rt::set_index(&v_memory, rt::k(K + 16 /* limits */), w13)?;
    }
    v_pool = rt::index(&{ let mut d14 = rt::Dict::default();
rt::dict_put(&mut d14, rt::k(K + 7 /* walk */).clone(), rt::g(n::G_WALK_REPLIES))?;
rt::dict_put(&mut d14, rt::k(K + 8 /* stairs */).clone(), rt::g(n::G_STAIRS_REPLIES))?;
rt::dict_put(&mut d14, rt::k(K + 4 /* chair */).clone(), rt::g(n::G_CHAIR_REPLIES))?;
V::dict(d14) }, &v_kind)?;
    return Ok(crate::compose::pick(&[v_pool.clone(), v_memory.clone(), rt::str(&{ let o15 = v_text.clone(); if rt::truthy(&o15) { o15 } else { rt::k(K + 2 /*  */).clone() } })])?);
}
static SIG_reply: rt::Sig = rt::Sig { name: "reply", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

pub fn _turns(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&{ let o17 = v_memory.clone(); if rt::truthy(&o17) { o17 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 17 /* turns */))? } else { V::None };
    return Ok(if rt::isa(&v_turns, &[B::list]) { v_turns.clone() } else { V::list(vec![]) });
}
static SIG__turns: rt::Sig = rt::Sig { name: "_turns", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The last limit told in this chat, or None - what a plan offered later should know about.
pub fn said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_limits = V::Undef;
    let mut v_last = V::Undef;
    v_limits = if rt::isa(&v_memory, &[B::dict]) { rt::get(&{ let o19 = v_memory.clone(); if rt::truthy(&o19) { o19 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 16 /* limits */))? } else { V::None };
    if (rt::isa(&v_limits, &[B::list]) && rt::truthy(&v_limits)) {
        v_last = rt::index(&v_limits, &V::Int(-1))?;
        if rt::isa(&v_last, &[B::dict]) {
            return Ok(v_last.clone());
        }
    }
    return Ok(V::None);
}
static SIG_said: rt::Sig = rt::Sig { name: "said", params: &["memory"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G__PERSON, rt::k(K + 18).clone());
    rt::gset(n::G__CANNOT, rt::k(K + 19).clone());
    rt::gset(n::G__WALK, rt::k(K + 20).clone());
    rt::gset(n::G__LIMIT_VERB, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 21 /* \\b */), &rt::g_checked(n::G__PERSON, "_PERSON")?)?, rt::k(K + 22 /* \\s+ */))?, &rt::g_checked(n::G__CANNOT, "_CANNOT")?)?, rt::k(K + 23 /* \\s+(?:really |even |anymore |any more )? */))?, &rt::g_checked(n::G__WALK, "_WALK")?)?, rt::k(K + 21 /* \\b */))?, &V::Int(2))?);
    rt::gset(n::G__AID, rt::pattern(rt::k(K + 24), &V::Int(2))?);
    rt::gset(n::G__IN_A_CHAIR, rt::pattern(rt::k(K + 25), &V::Int(2))?);
    rt::gset(n::G__FLAT, rt::pattern(rt::k(K + 26), &V::Int(2))?);
    rt::gset(n::G__NO_WALKS, rt::pattern(rt::k(K + 27), &V::Int(2))?);
    rt::gset(n::G__RULE_LEAD, rt::pattern(rt::k(K + 28), &V::Int(2))?);
    rt::gset(n::G__RULE_TAIL, rt::pattern(rt::k(K + 29), &V::Int(2))?);
    rt::gset(n::G__STAIRS_SAID, rt::pattern(rt::k(K + 30 /* \\b(?:stairs|steps|climbing)\\b */), &V::Int(2))?);
    rt::gset(n::G__REFUSES_AID, rt::pattern(rt::k(K + 31), &V::Int(2))?);
    rt::gset(n::G__DISLIKES_THE_WALK, rt::pattern(rt::k(K + 32), &V::Int(2))?);
    rt::gset(n::G__PUSHCHAIR, rt::pattern(rt::k(K + 33), &V::Int(2))?);
    rt::gset(n::G__FLAT_IS_A_HOME, rt::pattern(rt::k(K + 34), &V::Int(2))?);
    rt::gset(n::G__ILLNESS, rt::pattern(rt::k(K + 35), &V::Int(2))?);
    rt::gset(n::G__PET, rt::pattern(rt::k(K + 36), &V::Int(2))?);
    rt::gset(n::G__ASKS, rt::pattern(rt::k(K + 37), &V::Int(2))?);
    rt::gset(n::G__A_TRIP, rt::pattern(rt::k(K + 38), &V::Int(2))?);
    rt::gset(n::G__the_trip_is_on, rt::def(&SIG__the_trip_is_on, vec![], self::_the_trip_is_on));
    rt::gset(n::G_WALK_REPLIES, rt::k(K + 39).clone());
    rt::gset(n::G_STAIRS_REPLIES, rt::k(K + 40).clone());
    rt::gset(n::G_CHAIR_REPLIES, rt::k(K + 41).clone());
    rt::gset(n::G__kind, rt::def(&SIG__kind, vec![], self::_kind));
    rt::gset(n::G_names_a_limit, rt::def(&SIG_names_a_limit, vec![], self::names_a_limit));
    rt::gset(n::G_reply, rt::def(&SIG_reply, vec![], self::reply));
    rt::gset(n::G__turns, rt::def(&SIG__turns, vec![], self::_turns));
    rt::gset(n::G_said, rt::def(&SIG_said, vec![], self::said));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
