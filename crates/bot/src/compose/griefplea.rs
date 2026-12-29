//! Generated from `bot/compose/griefplea.py` by tools/py2rs.py.
//!
//! The plea for a hand, said into a chat that is already a bereavement.
//!
//! "i dont know what to do" a turn after "my mum died last month" is not a request for a search
//! result. It is the person asking how to keep going, and the composer had two replies for it that
//! are the worst lines in the file: the search hedge ("That's beyond what I know well, sorry.
//! Searching for it will turn up better sources than I can offer") and the nod ("I'm listening - say
//! more if it helps"). Neither is true of a bereavement, and both send somebody who has just said
//! they are lost to a search engine.
//!
//! The line names no death and no subject of its own, so nothing else can read it as part of this
//! chat: the death is in the turns above. `loss.continues` is what says so, and the words below are
//! the ones that ask for nothing in particular.
//!
//! What is replaced is only a reply that left the answer where it was - the nod or one of the two
//! search hedges (`fallback.NEUTRAL`, `fallback.UNKNOWN`). A reading with something of its own to say
//! to the line keeps the turn: "i dont know what to do" after "our dog was put down yesterday" is
//! already answered by the pool that starts with "Keep it small. One phone call, one meal", and that
//! is better than anything here, so this file stands down the moment the composer has an answer.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 36;
const K: u32 = 4795;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 6530;
    pub const G_fallback: u32 = 6531;
    pub const G_loss: u32 = 6532;
    pub const G_TAIL_SO_FAR: u32 = 6533;
    pub const G_A_PLEA_WITH_NOTHING_IN_IT: u32 = 6534;
    pub const G_NOTHING_OF_ITS_OWN: u32 = 6535;
    pub const G__said: u32 = 6536;
    pub const G_reply_for: u32 = 6537;
}


pub fn _said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?);
}
static SIG__said: rt::Sig = rt::Sig { name: "_said", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// A keeping-going line for a plea inside a bereavement, or None.
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_reply = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_said = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_already = V::Undef;
    let mut v_fresh = V::Undef;
    v_said = self::_said(&[v_text.clone()])?;
    if (!rt::truthy(&v_said) || !rt::truthy(&rt::method(&rt::g(n::G_A_PLEA_WITH_NOTHING_IN_IT), "match", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (!rt::isa(&v_memory, &[B::dict]) || !rt::truthy(&rt::strip(&rt::str(&{ let o2 = v_reply.clone(); if rt::truthy(&o2) { o2 } else { rt::k(K + 1 /*  */).clone() } }))?)) {
        return Ok(V::None);
    }
    if !rt::truthy(&crate::compose::fallback::_in_a_pool(&[v_reply.clone(), rt::g(n::G_NOTHING_OF_ITS_OWN)])?) {
        return Ok(V::None);
    }
    if !rt::truthy(&crate::compose::loss::continues(&[v_memory.clone()])?) {
        return Ok(V::None);
    }
    v_pool = rt::g(crate::compose::loss::n::G_GETTING_THROUGH_REPLIES);
    v_turns = V::list({ let mut l3: Vec<V> = Vec::new();
    for x4 in rt::iter(&{ let o5 = rt::get(&v_memory, rt::k(K + 2 /* turns */))?; if rt::truthy(&o5) { o5 } else { V::list(vec![]) } })? {
    let v_turn = x4;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l3.push(v_turn.clone());
    }
l3 });
    v_already = V::set({ let mut t6 = rt::Set::default();
    for x7 in rt::iter(&v_turns)? {
    let v_turn = x7;
    let y6 = rt::str(&{ let o8 = rt::get(&v_turn, rt::k(K + 3 /* bot */))?; if rt::truthy(&o8) { o8 } else { rt::k(K + 1 /*  */).clone() } });
    rt::set_put(&mut t6, y6)?;
    }
t6 });
    v_fresh = { let o9 = V::list({ let mut l10: Vec<V> = Vec::new();
    for x11 in rt::iter(&v_pool)? {
    let v_line = x11;
    if !!rt::contains(&v_already, &v_line)? { continue; }
    l10.push(v_line.clone());
    }
l10 }); if rt::truthy(&o9) { o9 } else { rt::b(B::list, &[v_pool.clone()], &[])? } };
    return Ok(crate::compose::pick(&[v_fresh.clone(), { let o13 = rt::get(&v_memory, rt::k(K + 4 /* understood */))?; if rt::truthy(&o13) { o13 } else { V::dict(rt::Dict::default()) } }, v_said.clone()])?);
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["text", "reply", "memory"], positional: 3, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_fallback, rt::import_from(crate::compose::ID, "fallback")?);
    rt::gset(n::G_loss, rt::import_from(crate::compose::ID, "loss")?);
    rt::gset(n::G_TAIL_SO_FAR, rt::k(K + 5).clone());
    rt::gset(n::G_A_PLEA_WITH_NOTHING_IN_IT, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 6), &rt::g_checked(n::G_TAIL_SO_FAR, "TAIL_SO_FAR")?)?, rt::k(K + 7))?, &rt::g_checked(n::G_TAIL_SO_FAR, "TAIL_SO_FAR")?)?, rt::k(K + 8))?, &rt::g_checked(n::G_TAIL_SO_FAR, "TAIL_SO_FAR")?)?, rt::k(K + 9))?, &rt::g_checked(n::G_TAIL_SO_FAR, "TAIL_SO_FAR")?)?, rt::k(K + 10 /* |(?:not\\s+sure|no\\s+idea)\\s+what\\s+to\\s+do */))?, &rt::g_checked(n::G_TAIL_SO_FAR, "TAIL_SO_FAR")?)?, rt::k(K + 11 /* ) */))?, &V::Int(2))?);
    rt::gset(n::G_NOTHING_OF_ITS_OWN, V::tuple(vec![rt::g_checked(crate::compose::fallback::n::G_NEUTRAL, "NEUTRAL")?, rt::g_checked(crate::compose::fallback::n::G_UNKNOWN, "UNKNOWN")?, rt::g_checked(crate::compose::fallback::n::G_TIPS_LINES, "TIPS_LINES")?]));
    rt::gset(n::G__said, rt::def(&SIG__said, vec![], self::_said));
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![], self::reply_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
