//! Generated from `bot/modules/first_line_open.py` by tools/py2rs.py.
//!
//! A first line is not receipted for something never said.
//!
//! Two of the composer's three floor lines say the bot has taken something in ("Got it. Is there
//! anything you'd like a hand with?", "Thanks for telling me - I'm here if you want to dig into any of
//! that"). A chat's first line is the one turn where nothing has been said yet, so the receipt claims
//! a turn that did not happen: thirty of the deck's nine hundred first lines got one of the two.
//!
//! On the first turn only, a receipt with nothing behind it is replaced by an opener that says nothing
//! about the line and asks for the thing an answer would start from. This module sits above `greeting`
//! (-1000) and below every module that answers a line of its own, and it asks greeting what it would
//! say, so a card, a place named in the answer, an ask for hands and a limit all keep the turn
//! ("the laundry needs doing" keeps the chore card, a fence down in the wind keeps the damage card,
//! "my glucose is 2.9" keeps the hypo card). The same receipt is right on every later turn, where
//! there is a turn behind it.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 449;
const K: u32 = 69444;

/// Where this module keeps its names.
pub mod n {
    pub const G_fallback: u32 = 35052;
    pub const G_A_RECEIPT_OF_NOTHING: u32 = 35053;
    pub const G_COLD_OPEN: u32 = 35054;
    pub const G_greeting: u32 = 35055;
    pub const G_PRIORITY: u32 = 35056;
    pub const G__has_a_turn_behind_it: u32 = 35057;
    pub const G_respond: u32 = 35058;
}


pub fn _has_a_turn_behind_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_one = V::Undef;
    'l3: for x1 in rt::iter(&{ let o2 = rt::get(&v_memory, rt::k(K + 0 /* turns */))?; if rt::truthy(&o2) { o2 } else { V::list(vec![]) } })? {
        v_one = x1;
        if (rt::isa(&v_one, &[B::dict]) && rt::truthy(&rt::strip(&rt::str(&{ let o4 = rt::get(&v_one, rt::k(K + 2 /* bot */))?; if rt::truthy(&o4) { o4 } else { rt::k(K + 1 /*  */).clone() } }))?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__has_a_turn_behind_it: rt::Sig = rt::Sig { name: "_has_a_turn_behind_it", params: &["memory"], positional: 1, vararg: false, kwarg: false };

pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_reply = V::Undef;
    let mut v_clean = V::Undef;
    if rt::truthy(&self::_has_a_turn_behind_it(&[v_memory.clone()])?) {
        return Ok(V::None);
    }
    let r5: Result<(), rt::Exc> = 't5: {
        v_reply = rt::tr!('t5, rt::call(&rt::g(crate::modules::greeting::n::G_respond), &[v_text.clone(), v_memory.clone()], &[]));
        Ok(())
    };
    if let Err(e5) = r5 {
        {
            return Ok(V::None);
        }
    }
    if (!rt::truthy(&v_reply) || !rt::truthy(&rt::method(&rt::g(n::G_A_RECEIPT_OF_NOTHING), "search", &[rt::str(&v_reply)], &[])?)) {
        return Ok(V::None);
    }
    v_clean = rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::str(&{ let o6 = v_text.clone(); if rt::truthy(&o6) { o6 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    return Ok(crate::compose::fallback_chain::_choose(&[rt::g(n::G_COLD_OPEN), v_memory.clone(), v_clean.clone(), V::None])?);
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_fallback, rt::import_from(crate::compose::ID, "fallback")?);
    rt::gset(n::G_A_RECEIPT_OF_NOTHING, rt::import_from(crate::compose::fallback_data::ID, "A_RECEIPT_OF_NOTHING")?);
    rt::gset(n::G_COLD_OPEN, rt::import_from(crate::compose::fallback_data::ID, "COLD_OPEN")?);
    rt::gset(n::G_greeting, rt::import_from(crate::modules::ID, "greeting")?);
    rt::gset(n::G_PRIORITY, V::Float(-999.5));
    rt::gset(n::G__has_a_turn_behind_it, rt::def(&SIG__has_a_turn_behind_it, vec![], self::_has_a_turn_behind_it));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
