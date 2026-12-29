//! Generated from `bot/modules/the_shape_of_the_answer.py` by tools/py2rs.py.
//!
//! The last resort: the shape of the answer, when the bot has not got the fact itself.
//!
//! Nothing in the bot knows some lines. "what would you recommend instead", "how much does a
//! replacement one go for", "when should i start" - no card claims them, no route to a place fits
//! them, and the reply is one of three search hedges: "I'm not sure about that one, sorry - I'd rather
//! not guess. A quick search online will get you a solid answer." That is true of every line ever
//! typed and tells the person nothing about the one they asked. Pointing elsewhere is not a reply.
//!
//! There is one thing the bot still knows about a line like that, and it is the shape of the answer: a
//! pick wants the thing that decides a pick, a figure wants the three things that set it, a verdict
//! wants what deciding one would weigh. That is what a friend says while getting to the detail, and it
//! is the difference between "go and look it up" and "here is what the answer depends on".
//!
//! `bot/modules/intent.py` has already written the shape to `memory["understood"]["wants"]`, so this
//! reads that and never a word list of its own (bot/compose/the_shape_without_the_fact.py holds the
//! pools and the readings it corrects). It sits one band above `greeting`, which is the module that
//! says the hedge, so it only ever stands where the reply would have been that hedge or a bare
//! receipt: a real answer from any module is above this one, and the composer's own line is asked for
//! and read, so a hedge that already says something about this line keeps its turn.
//!
//! It replaces the three plain hedges and the receipts only. The composer has its own lines for the
//! shapes it knows - "That's your call, not mine. Tell me what you're weighing and I'll help you pick"
//! for a decision - and a general frame over the top of one of those is a step down from it.
//!
//! Three ways this was worse before the guards went in, each kept as a test:
//!
//!   - a date printed on a paper is read off the paper, not weighed: "my car insurance is up for
//!     renewal in march" ... "ok and when does it run out" is on the policy;
//!   - food that is still good is a fact, not a decision: "the stuffing burnt" ... "is the rest still
//!     ok" wants the keeping row for a joint, not a test for a decision;
//!   - a count of the thing just named in the thread is written on the page for that thing, not a sum.
//!
//! And it stands down on a care, loss or crisis thread and on a question about the body, where a
//! general frame about how to choose is the wrong thing to say to somebody worried about a person.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 494;
const K: u32 = 73120;

/// Where this module keeps its names.
pub mod n {
    pub const G_fallback: u32 = 38886;
    pub const G_the_shape_without_the_fact: u32 = 38887;
    pub const G_PRIORITY: u32 = 38888;
    pub const G__A_HEADS: u32 = 38889;
    pub const G__the_reply_is_only_a_placeholder: u32 = 38890;
    pub const G__the_composer_would_hedge: u32 = 38891;
    pub const G__the_floor_would_say_a_placeholder: u32 = 38892;
    pub const G__a_copy_of: u32 = 38893;
    pub const G__a_thread_with_a_person_in_trouble: u32 = 38894;
    pub const G_respond: u32 = 38895;
}


pub fn _the_reply_is_only_a_placeholder(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1 = v_reply.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&crate::compose::fallback::_in_a_pool(&[v_reply.clone(), V::tuple(vec![rt::g(crate::compose::fallback::n::G_NEUTRAL)])])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::contains(&V::list({ let mut l2: Vec<V> = Vec::new();
    for x3 in rt::iter(&rt::g(crate::compose::fallback::n::G_UNKNOWN))? {
    let v_line = x3;
    l2.push(rt::slice(&rt::lower(&v_line)?, &V::None, &rt::g(n::G__A_HEADS), &V::None)?);
    }
l2 }), &rt::slice(&v_said, &V::None, &rt::g(n::G__A_HEADS), &V::None)?)?));
}
static SIG__the_reply_is_only_a_placeholder: rt::Sig = rt::Sig { name: "_the_reply_is_only_a_placeholder", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// True when the composer's own line for this turn is a placeholder, not an answer.
pub fn _the_composer_would_hedge(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_reply = V::Undef;
    let r4: Result<(), rt::Exc> = 't4: {
        v_reply = rt::tr!('t4, crate::compose::fallback_chain::reply_for(&[v_text.clone(), v_memory.clone(), V::Bool(true)]));
        Ok(())
    };
    if let Err(e4) = r4 {
        {
            return Ok(V::Bool(false));
        }
    }
    return Ok(self::_the_reply_is_only_a_placeholder(&[v_reply.clone()])?);
}
static SIG__the_composer_would_hedge: rt::Sig = rt::Sig { name: "_the_composer_would_hedge", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when `greeting` - the module that says the hedge - would say a placeholder this turn.
///
/// The composer is only part of what the floor does: `greeting` also hands back a step of the
/// answer above, and a follow-up like "what about the containers" is that step, not a hedge. A
/// rule read off the composer alone took the turn from it - twice on a 200-chat sample - so the
/// module that would otherwise answer is asked, on a copy of memory, and its own line decides.
pub fn _the_floor_would_say_a_placeholder(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_reply = V::Undef;
    let r5: Result<(), rt::Exc> = 't5: {
        let _ = rt::tr!('t5, rt::import_from(crate::modules::ID, "greeting"));
        v_reply = rt::tr!('t5, rt::call(&rt::g(crate::modules::greeting::n::G_respond), &[v_text.clone(), rt::tr!('t5, self::_a_copy_of(&[v_memory.clone()]))], &[]));
        Ok(())
    };
    if let Err(e5) = r5 {
        {
            return Ok(V::Bool(false));
        }
    }
    return Ok(self::_the_reply_is_only_a_placeholder(&[v_reply.clone()])?);
}
static SIG__the_floor_would_say_a_placeholder: rt::Sig = rt::Sig { name: "_the_floor_would_say_a_placeholder", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Memory as a module may read it: everything copied, the turns shared, as the runtime does.
pub fn _a_copy_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let r6: Result<(), rt::Exc> = 't6: {
        return Ok({ let mut d7 = rt::Dict::default();
        for x8 in rt::tr!('t6, rt::iter(&rt::tr!('t6, rt::method(&v_memory, "items", &[], &[])))) {
        let u9 = rt::tr!('t6, rt::unpack(&x8, 2));
        let v_key = u9[0].clone();
        let v_value = u9[1].clone();
        let (a7, b7) = (v_key.clone(), if rt::eq_str(&v_key, "turns") { v_value.clone() } else { rt::tr!('t6, rt::b(B::copy_deepcopy, &[v_value.clone()], &[])) });
        rt::tr!('t6, rt::dict_put(&mut d7, a7, b7));
        }
V::dict(d7) });
        Ok(())
    };
    if let Err(e6) = r6 {
        {
            return Ok(rt::b(B::dict, &[v_memory.clone()], &[])?);
        }
    }
    unreachable!();
}
static SIG__a_copy_of: rt::Sig = rt::Sig { name: "_a_copy_of", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// A worry about somebody's health, a death, a crisis, or a line about the body.
///
/// A general frame about how to weigh a choice is the wrong thing to say to somebody whose mother
/// is in hospital, and the bot has readers of its own for those turns.
pub fn _a_thread_with_a_person_in_trouble(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reader = V::Undef;
    'l11: for x10 in rt::iter(rt::k(K + 3))? {
        v_reader = x10;
        let r12: Result<(), rt::Exc> = 't12: {
            if rt::truthy(&rt::tr!('t12, rt::call(&rt::tr!('t12, rt::b(B::getattr_, &[V::Module(crate::compose::fallback::ID), v_reader.clone()], &[])), &[v_memory.clone()], &[]))) {
                return Ok(V::Bool(true));
            }
            Ok(())
        };
        if let Err(e12) = r12 {
            {
                continue 'l11;
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_thread_with_a_person_in_trouble: rt::Sig = rt::Sig { name: "_a_thread_with_a_person_in_trouble", params: &["memory"], positional: 1, vararg: false, kwarg: false };

pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_understood = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_clean = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    v_understood = rt::get(&v_memory, rt::k(K + 4 /* understood */))?;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::None);
    }
    v_pool = crate::compose::the_shape_without_the_fact::the_shape_without_the_fact(&[v_understood.clone(), v_memory.clone()])?;
    if rt::is_none(&v_pool) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_a_thread_with_a_person_in_trouble(&[v_memory.clone()])?) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::_the_composer_would_hedge(&[v_text.clone(), v_memory.clone()])?) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::_the_floor_would_say_a_placeholder(&[v_text.clone(), v_memory.clone()])?) {
        return Ok(V::None);
    }
    v_clean = { let o14 = rt::get(&v_understood, rt::k(K + 5 /* clean */))?; if rt::truthy(&o14) { o14 } else { rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o13 = v_text.clone(); if rt::truthy(&o13) { o13 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])? } };
    return Ok(crate::compose::fallback_chain::_choose(&[v_pool.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_fallback, rt::import_from(crate::compose::ID, "fallback")?);
    rt::gset(n::G_the_shape_without_the_fact, rt::import_from(crate::compose::the_shape_without_the_fact::ID, "the_shape_without_the_fact")?);
    rt::gset(n::G_PRIORITY, V::Float(-999.5));
    rt::gset(n::G__A_HEADS, V::Int(40));
    rt::gset(n::G__the_reply_is_only_a_placeholder, rt::def(&SIG__the_reply_is_only_a_placeholder, vec![], self::_the_reply_is_only_a_placeholder));
    rt::gset(n::G__the_composer_would_hedge, rt::def(&SIG__the_composer_would_hedge, vec![], self::_the_composer_would_hedge));
    rt::gset(n::G__the_floor_would_say_a_placeholder, rt::def(&SIG__the_floor_would_say_a_placeholder, vec![], self::_the_floor_would_say_a_placeholder));
    rt::gset(n::G__a_copy_of, rt::def(&SIG__a_copy_of, vec![], self::_a_copy_of));
    rt::gset(n::G__a_thread_with_a_person_in_trouble, rt::def(&SIG__a_thread_with_a_person_in_trouble, vec![], self::_a_thread_with_a_person_in_trouble));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
