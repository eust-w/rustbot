//! Generated from `bot/modules/the_kind_one_line_up.py` by tools/py2rs.py.
//!
//! A follow-up that names nothing of its own takes the kind of answer the line above named.
//!
//!     my order hasnt come        "Book a bulky waste collection with your council - most charge
//!                                 twenty to forty pounds and collect from the doorstep."
//!     and how long               the hedge ("I'm not sure about that one, sorry - I'd rather not
//!                                 guess. A quick search online will get you a solid answer")
//!
//!     im on benefits             the Universal Credit card
//!     can i save anything        the hedge again
//!
//! The second line is the same *kind* of question as the first line of each pair - how long it takes,
//! what you are allowed while you claim - and the answer is not in a card, because the card above
//! answered a question about a different subject. A friend keeps the kind and says what that kind of
//! thing turns on, or names the one place it is written down, in the same breath.
//!
//! The reading and the wording live in `bot/compose/kept_nearby.py`. It is deliberately narrow: the
//! line must lean on what is above it (`and how long`, `what about the cost`), must name no thing of
//! its own, and the person's own earlier line must be one the table has a kind for. A follow-up that
//! brings a subject decides its own turn, so it is not this reading's (white-peach's three guards on
//! #12543: a measure word is a kind of ask, a `how do i ...` is a method and not the kind above it,
//! and two lines back is only in thread when the line between them leaned on it too).
//!
//! The band is why this is a module and not a branch in the greeting's hook: **-999**, above the
//! greeting fallback (-1000) and under every module that has a real answer for the line. It reads the
//! bot's own last reply to stay in that seat: the turn it replaces is a hedge or a receipt, so the
//! module stands down when the last reply came from anything but the fallback (`greeting`, `chat`).
//! That is the same reading the hedge gate made in `bot/modules/greeting.py`, done where a module can
//! declare its own priority instead of editing the file every other reader hooks into.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 492;
const K: u32 = 73116;

/// Where this module keeps its names.
pub mod n {
    pub const G_fallback: u32 = 38876;
    pub const G_kept_nearby: u32 = 38877;
    pub const G_PRIORITY: u32 = 38878;
    pub const G_FALLBACK_MODULES: u32 = 38879;
    pub const G__answered_by_the_fallback: u32 = 38880;
    pub const G_respond: u32 = 38881;
}


pub fn _answered_by_the_fallback(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    v_turns = { let o1 = rt::get(&{ let o3 = v_memory.clone(); if rt::truthy(&o3) { o3 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 0 /* turns */))?; if rt::truthy(&o1) { o1 } else { V::list(vec![]) } };
    if !rt::truthy(&v_turns) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::contains(&rt::g(n::G_FALLBACK_MODULES), &rt::str(&{ let o4 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 2 /* module */))?; if rt::truthy(&o4) { o4 } else { rt::k(K + 1 /*  */).clone() } }))?));
}
static SIG__answered_by_the_fallback: rt::Sig = rt::Sig { name: "_answered_by_the_fallback", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The kind of answer the earlier line named, or None on every other line.
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_nearby = V::Undef;
    let r5: Result<(), rt::Exc> = 't5: {
        if !rt::truthy(&rt::tr!('t5, self::_answered_by_the_fallback(&[v_memory.clone()]))) {
            return Ok(V::None);
        }
        v_nearby = rt::tr!('t5, crate::compose::kept_nearby::answer_for(&[v_text.clone(), v_memory.clone()]));
        if !rt::truthy(&v_nearby) {
            return Ok(V::None);
        }
        return Ok(rt::tr!('t5, crate::compose::fallback_chain::_choose(&[v_nearby.clone(), v_memory.clone(), v_text.clone(), V::None])));
        Ok(())
    };
    if let Err(e5) = r5 {
        {
            return Ok(V::None);
        }
    }
    unreachable!();
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_fallback, rt::import_from(crate::compose::ID, "fallback")?);
    rt::gset(n::G_kept_nearby, rt::import_from(crate::compose::ID, "kept_nearby")?);
    rt::gset(n::G_PRIORITY, V::Int(-999));
    rt::gset(n::G_FALLBACK_MODULES, rt::b(B::frozenset, &[rt::k(K + 3).clone()], &[])?);
    rt::gset(n::G__answered_by_the_fallback, rt::def(&SIG__answered_by_the_fallback, vec![], self::_answered_by_the_fallback));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
