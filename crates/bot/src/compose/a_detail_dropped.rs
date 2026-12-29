//! Generated from `bot/compose/a_detail_dropped.py` by tools/py2rs.py.
//!
//! The person has said something, and the bot answers with an acknowledgement and no next step.
//!
//! Two replies in the composer are a receipt rather than a reply, and they are what a line that
//! *says* something instead of asking gets on main:
//!
//!     my brakes feel spongy on my bike   -> "I'm listening - say more if it helps."
//!     my rent is 800                     -> "Got it. Is there anything you'd like a hand with?"
//!     its the lower back, mostly on the right
//!                                        -> "Got it. Is there anything you'd like a hand with?"
//!     the family is coming over on sunday
//!                                        -> "Got it. Is there anything you'd like a hand with?"
//!
//! A receipt is right for small talk and wrong for all of these: a thing that is failing, a figure
//! about their own money, a detail about a body, a day with something on. Nobody who says "my brakes
//! feel spongy" wants to hear that the bot is listening; they want the next thing to check. Nothing
//! has to be looked up to answer any of them, which is why the hedge is not the excuse.
//!
//! So this file turns the receipt into one short question about the thing they just said - the
//! question a friend asks to be useful rather than to be polite. It is the move STYLE.md asks for
//! when the bot cannot answer the whole question: say what is known, then ask the one thing that
//! narrows it.
//!
//! It is a last resort, and written to be one. `bot/modules/greeting.py` asks it after every reader
//! that knows a subject, and it only takes the turn when the reply the composer chose is one of its
//! two receipts, so an answer of any kind keeps the turn it has. It never states a fact and never
//! names a figure of its own: the question is made from the person's words.
//!
//! Kinds are tried narrowest first: a figure about their money, a detail about a body, a thing that
//! is failing, a day with something on, and a decision with two ways out.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 3;
const K: u32 = 64;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 55;
    pub const G_pick: u32 = 56;
    pub const G_A_RECEIPT: u32 = 57;
    pub const G_QUESTION: u32 = 58;
    pub const G_A_SMALL_LINE: u32 = 59;
    pub const G_A_FIGURE_ALONE: u32 = 60;
    pub const G_A_FIGURE_THEIRS: u32 = 61;
    pub const G_A_BODY_PART: u32 = 62;
    pub const G_A_BODY_QUALIFIER: u32 = 63;
    pub const G_A_THING_FAILING: u32 = 64;
    pub const G_A_THING_FAILING_WITH_ITS_OWNER: u32 = 65;
    pub const G_A_PERSON_OR_A_BOND: u32 = 66;
    pub const G_A_DAY_WITH_SOMETHING_ON: u32 = 67;
    pub const G_A_DAY_NAMED: u32 = 68;
    pub const G_A_DECISION_STUCK: u32 = 69;
    pub const G_A_LOAD: u32 = 70;
    pub const G_A_HEDGED_READ: u32 = 71;
    pub const G_A_WORK_STUCK: u32 = 72;
    pub const G_A_OWED: u32 = 73;
    pub const G_A_PAYMENT_NAMED: u32 = 74;
    pub const G_A_QUOTED_PRICE: u32 = 75;
    pub const G_THE_OWED: u32 = 76;
    pub const G_THE_QUOTED_PRICE: u32 = 77;
    pub const G_A_PERSON_DID: u32 = 78;
    pub const G_THE_PERSON_DID: u32 = 79;
    pub const G_A_COMPARISON: u32 = 80;
    pub const G_THE_COMPARISON: u32 = 81;
    pub const G_A_DAY_SIGHED: u32 = 82;
    pub const G_THE_DAY_SIGHED: u32 = 83;
    pub const G_THE_LOAD: u32 = 84;
    pub const G_THE_HEDGED_READ: u32 = 85;
    pub const G_THE_HEDGED_READ_OF_A_PERSON: u32 = 86;
    pub const G_THE_WORK_STUCK: u32 = 87;
    pub const G_THE_FIGURE_ALONE: u32 = 88;
    pub const G_THE_FIGURE_THEIRS: u32 = 89;
    pub const G_THE_FIGURE_THEIRS_DEFAULT: u32 = 90;
    pub const G_THE_BODY: u32 = 91;
    pub const G_THE_THING_FAILING: u32 = 92;
    pub const G_THE_DAY_WITH_SOMETHING_ON: u32 = 93;
    pub const G_A_PAIR_NAMED: u32 = 94;
    pub const G_THE_DECISION_PAIR: u32 = 95;
    pub const G_THE_DECISION_STUCK: u32 = 96;
    pub const G_reads_as_a_receipt: u32 = 97;
    pub const G_turned: u32 = 98;
    pub const G__money_kind: u32 = 99;
    pub const G_answer_for: u32 = 100;
}


/// True only for the composer's own acknowledgements.
pub fn reads_as_a_receipt(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    return Ok(V::Bool((rt::truthy(&v_reply) && rt::truthy(&rt::method(&rt::g(n::G_A_RECEIPT), "search", &[v_reply.clone()], &[])?))));
}
static SIG_reads_as_a_receipt: rt::Sig = rt::Sig { name: "reads_as_a_receipt", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// `respond`, with a receipt replaced by a question about the thing the person just said.
pub fn turned(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_respond = a[0].clone();
    let mut v_reply = V::Undef;
    v_reply = { static SIG: rt::Sig = rt::Sig { name: "reply", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; let v_respond = v_respond.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::call(&v_respond.clone(), &[v_text.clone(), v_memory.clone()], &[])?;
    return Ok({ let o1 = self::answer_for(&[v_text.clone(), v_memory.clone(), v_said.clone()])?; if rt::truthy(&o1) { o1 } else { v_said.clone() } });
}) };
    return Ok(v_reply.clone());
}
static SIG_turned: rt::Sig = rt::Sig { name: "turned", params: &["respond"], positional: 1, vararg: false, kwarg: false };

pub fn _money_kind(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_noun = V::Undef;
    v_match = rt::method(&rt::g(n::G_A_FIGURE_THEIRS), "search", &[v_clean.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_noun = rt::method(&v_match, "group", &[V::Int(1)], &[])?;
    if rt::contains(rt::k(K + 0), &v_noun)? {
        return Ok(rt::k(K + 1 /* pay */).clone());
    }
    return Ok(if rt::contains(&rt::g(n::G_THE_FIGURE_THEIRS), &v_noun)? { v_noun.clone() } else { rt::k(K + 2 /* default */).clone() });
}
static SIG__money_kind: rt::Sig = rt::Sig { name: "_money_kind", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// One short question about the thing they just said, or None.
///
/// Called with the reply the composer chose: the whole point is that no reader wanted the turn.
pub fn answer_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_reply = a[2].clone();
    let mut v_clean = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_pool = V::Undef;
    if !rt::truthy(&self::reads_as_a_receipt(&[v_reply.clone()])?) {
        return Ok(V::None);
    }
    v_memory = { let o3 = v_memory.clone(); if rt::truthy(&o3) { o3 } else { V::dict(rt::Dict::default()) } };
    v_clean = rt::lower(&rt::str(&{ let o5 = rt::get(&{ let o7 = rt::get(&v_memory, rt::k(K + 4 /* understood */))?; if rt::truthy(&o7) { o7 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o5) { o5 } else { { let o4 = v_text.clone(); if rt::truthy(&o4) { o4 } else { rt::k(K + 3 /*  */).clone() } } } }))?;
    v_clean = rt::method(rt::k(K + 6 /*   */), "join", &[rt::split(&rt::method(&v_clean, "replace", &[rt::k(K + 7 /* ’ */).clone(), rt::k(K + 8 /* ' */).clone()], &[])?)?], &[])?;
    if (!rt::truthy(&v_clean) || rt::gt(&V::int(rt::len(&rt::split(&v_clean)?)?), &V::Int(18))?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_QUESTION), "match", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::strip(&{ let o8 = v_text.clone(); if rt::truthy(&o8) { o8 } else { rt::k(K + 3 /*  */).clone() } })?, "endswith", &[rt::k(K + 9 /* ? */).clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_SMALL_LINE), "match", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_OWED), "search", &[v_clean.clone()], &[])?) {
        return Ok(crate::compose::pick(&[rt::b(B::list, &[rt::g(n::G_THE_OWED)], &[])?, v_memory.clone(), v_clean.clone()])?);
    }
    v_kind = self::_money_kind(&[v_clean.clone()])?;
    if (!rt::truthy(&v_kind) && rt::truthy(&rt::method(&rt::g(n::G_A_PAYMENT_NAMED), "search", &[v_clean.clone()], &[])?)) {
        v_kind = self::_money_kind(&[rt::add(&rt::add(&v_clean, rt::k(K + 10 /*  my  */))?, &rt::index(&rt::method(&v_clean, "split", &[rt::k(K + 11 /*  is  */).clone()], &[])?, &V::Int(0))?)?])?;
        v_kind = { let o9 = v_kind.clone(); if rt::truthy(&o9) { o9 } else { rt::k(K + 2 /* default */).clone() } };
    }
    if rt::truthy(&v_kind) {
        v_pool = { let o10 = rt::get(&rt::g(n::G_THE_FIGURE_THEIRS), &v_kind)?; if rt::truthy(&o10) { o10 } else { rt::g(n::G_THE_FIGURE_THEIRS_DEFAULT) } };
        return Ok(crate::compose::pick(&[rt::b(B::list, &[v_pool.clone()], &[])?, v_memory.clone(), v_clean.clone()])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_FIGURE_ALONE), "match", &[v_clean.clone()], &[])?) {
        return Ok(crate::compose::pick(&[rt::b(B::list, &[rt::g(n::G_THE_FIGURE_ALONE)], &[])?, v_memory.clone(), v_clean.clone()])?);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_WORK_STUCK), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_PERSON_OR_A_BOND), "search", &[rt::method(&rt::method(&v_clean, "replace", &[rt::k(K + 12 /* job */).clone(), rt::k(K + 3 /*  */).clone()], &[])?, "replace", &[rt::k(K + 13 /* work */).clone(), rt::k(K + 3 /*  */).clone()], &[])?], &[])?)) {
        return Ok(crate::compose::pick(&[rt::b(B::list, &[rt::g(n::G_THE_WORK_STUCK)], &[])?, v_memory.clone(), v_clean.clone()])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_QUOTED_PRICE), "search", &[v_clean.clone()], &[])?) {
        return Ok(crate::compose::pick(&[rt::b(B::list, &[rt::g(n::G_THE_QUOTED_PRICE)], &[])?, v_memory.clone(), v_clean.clone()])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_COMPARISON), "search", &[v_clean.clone()], &[])?) {
        return Ok(crate::compose::pick(&[rt::b(B::list, &[rt::g(n::G_THE_COMPARISON)], &[])?, v_memory.clone(), v_clean.clone()])?);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_PERSON_DID), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_PERSON_OR_A_BOND), "search", &[v_clean.clone()], &[])?)) {
        return Ok(crate::compose::pick(&[rt::b(B::list, &[rt::g(n::G_THE_PERSON_DID)], &[])?, v_memory.clone(), v_clean.clone()])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_DAY_SIGHED), "search", &[v_clean.clone()], &[])?) {
        return Ok(crate::compose::pick(&[rt::b(B::list, &[rt::g(n::G_THE_DAY_SIGHED)], &[])?, v_memory.clone(), v_clean.clone()])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_LOAD), "search", &[v_clean.clone()], &[])?) {
        return Ok(crate::compose::pick(&[rt::b(B::list, &[rt::g(n::G_THE_LOAD)], &[])?, v_memory.clone(), v_clean.clone()])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_HEDGED_READ), "search", &[v_clean.clone()], &[])?) {
        v_pool = if rt::truthy(&rt::method(&rt::g(n::G_A_PERSON_OR_A_BOND), "search", &[v_clean.clone()], &[])?) { rt::g(n::G_THE_HEDGED_READ_OF_A_PERSON) } else { rt::g(n::G_THE_HEDGED_READ) };
        return Ok(crate::compose::pick(&[rt::b(B::list, &[v_pool.clone()], &[])?, v_memory.clone(), v_clean.clone()])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_DECISION_STUCK), "search", &[v_clean.clone()], &[])?) {
        v_pool = if rt::truthy(&rt::method(&rt::g(n::G_A_PAIR_NAMED), "search", &[v_clean.clone()], &[])?) { rt::add(&rt::g(n::G_THE_DECISION_PAIR), &rt::g(n::G_THE_DECISION_STUCK))? } else { rt::g(n::G_THE_DECISION_STUCK) };
        return Ok(crate::compose::pick(&[rt::b(B::list, &[v_pool.clone()], &[])?, v_memory.clone(), v_clean.clone()])?);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_BODY_PART), "search", &[v_clean.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_A_BODY_QUALIFIER), "search", &[v_clean.clone()], &[])?)) {
        return Ok(crate::compose::pick(&[rt::b(B::list, &[rt::g(n::G_THE_BODY)], &[])?, v_memory.clone(), v_clean.clone()])?);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_THING_FAILING), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_PERSON_OR_A_BOND), "search", &[v_clean.clone()], &[])?) && (rt::truthy(&rt::method(&rt::g(n::G_A_THING_FAILING_WITH_ITS_OWNER), "search", &[v_clean.clone()], &[])?) || rt::le(&V::int(rt::len(&rt::split(&v_clean)?)?), &V::Int(8))?)) {
        return Ok(crate::compose::pick(&[rt::b(B::list, &[rt::g(n::G_THE_THING_FAILING)], &[])?, v_memory.clone(), v_clean.clone()])?);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_DAY_WITH_SOMETHING_ON), "search", &[v_clean.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_A_DAY_NAMED), "search", &[v_clean.clone()], &[])?)) {
        return Ok(crate::compose::pick(&[rt::b(B::list, &[rt::g(n::G_THE_DAY_WITH_SOMETHING_ON)], &[])?, v_memory.clone(), v_clean.clone()])?);
    }
    return Ok(V::None);
}
static SIG_answer_for: rt::Sig = rt::Sig { name: "answer_for", params: &["text", "memory", "reply"], positional: 3, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_A_RECEIPT, rt::pattern(rt::k(K + 14), &V::Int(2))?);
    rt::gset(n::G_QUESTION, rt::pattern(rt::k(K + 15), &V::Int(0))?);
    rt::gset(n::G_A_SMALL_LINE, rt::pattern(rt::k(K + 16), &V::Int(0))?);
    rt::gset(n::G_A_FIGURE_ALONE, rt::pattern(rt::k(K + 17), &V::Int(0))?);
    rt::gset(n::G_A_FIGURE_THEIRS, rt::pattern(rt::k(K + 18), &V::Int(0))?);
    rt::gset(n::G_A_BODY_PART, rt::pattern(rt::k(K + 19), &V::Int(0))?);
    rt::gset(n::G_A_BODY_QUALIFIER, rt::pattern(rt::k(K + 20), &V::Int(0))?);
    rt::gset(n::G_A_THING_FAILING, rt::pattern(rt::k(K + 21), &V::Int(0))?);
    rt::gset(n::G_A_THING_FAILING_WITH_ITS_OWNER, rt::pattern(rt::k(K + 22), &V::Int(0))?);
    rt::gset(n::G_A_PERSON_OR_A_BOND, rt::pattern(rt::k(K + 23), &V::Int(0))?);
    rt::gset(n::G_A_DAY_WITH_SOMETHING_ON, rt::pattern(rt::k(K + 24), &V::Int(0))?);
    rt::gset(n::G_A_DAY_NAMED, rt::pattern(rt::k(K + 25), &V::Int(0))?);
    rt::gset(n::G_A_DECISION_STUCK, rt::pattern(rt::k(K + 26), &V::Int(0))?);
    rt::gset(n::G_A_LOAD, rt::pattern(rt::k(K + 27), &V::Int(0))?);
    rt::gset(n::G_A_HEDGED_READ, rt::pattern(rt::k(K + 28), &V::Int(0))?);
    rt::gset(n::G_A_WORK_STUCK, rt::pattern(rt::k(K + 29), &V::Int(0))?);
    rt::gset(n::G_A_OWED, rt::pattern(rt::k(K + 30 /* \\bi (?:owe|still owe)\\b[^.?!]{0,24}?(?:\\u00a3|\\$)?\\d[\\d,]* */), &V::Int(0))?);
    rt::gset(n::G_A_PAYMENT_NAMED, rt::pattern(rt::k(K + 31), &V::Int(0))?);
    rt::gset(n::G_A_QUOTED_PRICE, rt::pattern(rt::k(K + 32), &V::Int(0))?);
    rt::gset(n::G_THE_OWED, rt::k(K + 33).clone());
    rt::gset(n::G_THE_QUOTED_PRICE, rt::k(K + 34).clone());
    rt::gset(n::G_A_PERSON_DID, rt::pattern(rt::k(K + 35), &V::Int(0))?);
    rt::gset(n::G_THE_PERSON_DID, rt::k(K + 36).clone());
    rt::gset(n::G_A_COMPARISON, rt::pattern(rt::k(K + 37), &V::Int(0))?);
    rt::gset(n::G_THE_COMPARISON, rt::k(K + 38).clone());
    rt::gset(n::G_A_DAY_SIGHED, rt::pattern(rt::k(K + 39), &V::Int(0))?);
    rt::gset(n::G_THE_DAY_SIGHED, rt::k(K + 40).clone());
    rt::gset(n::G_THE_LOAD, rt::k(K + 41).clone());
    rt::gset(n::G_THE_HEDGED_READ, rt::k(K + 42).clone());
    rt::gset(n::G_THE_HEDGED_READ_OF_A_PERSON, rt::add(&rt::g_checked(n::G_THE_HEDGED_READ, "THE_HEDGED_READ")?, rt::k(K + 43))?);
    rt::gset(n::G_THE_WORK_STUCK, rt::k(K + 44).clone());
    rt::gset(n::G_THE_FIGURE_ALONE, rt::k(K + 45).clone());
    rt::gset(n::G_THE_FIGURE_THEIRS, rt::k(K + 46).clone());
    rt::gset(n::G_THE_FIGURE_THEIRS_DEFAULT, rt::k(K + 47).clone());
    rt::gset(n::G_THE_BODY, rt::k(K + 48).clone());
    rt::gset(n::G_THE_THING_FAILING, rt::k(K + 49).clone());
    rt::gset(n::G_THE_DAY_WITH_SOMETHING_ON, rt::k(K + 50).clone());
    rt::gset(n::G_A_PAIR_NAMED, rt::pattern(rt::k(K + 51), &V::Int(0))?);
    rt::gset(n::G_THE_DECISION_PAIR, rt::k(K + 52).clone());
    rt::gset(n::G_THE_DECISION_STUCK, rt::k(K + 53).clone());
    rt::gset(n::G_reads_as_a_receipt, rt::def(&SIG_reads_as_a_receipt, vec![], self::reads_as_a_receipt));
    rt::gset(n::G_turned, rt::def(&SIG_turned, vec![], self::turned));
    rt::gset(n::G__money_kind, rt::def(&SIG__money_kind, vec![], self::_money_kind));
    rt::gset(n::G_answer_for, rt::def(&SIG_answer_for, vec![V::Undef, V::None, V::None], self::answer_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
