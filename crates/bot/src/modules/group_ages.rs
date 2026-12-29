//! Generated from `bot/modules/group_ages.py` by tools/py2rs.py.
//!
//! The ages of a group of people, said back as the list the person gave.
//!
//!     my parents are 66 and 70
//!     how old are they            ->  Your parents are 66 and 70.
//!
//!     my two kids theyre 4 and 7
//!     how old are they again      ->  Your kids are 4 and 7.
//!     how old is my youngest      ->  Your youngest is 4.
//!
//! Found late in a chat on main `f05d1112`. The store keeps one age for the person in the chat
//! (`memory["their_age"]`), so a line that gave two kept the first and dropped the rest: `how old are
//! they again` answered "They are 4.", `how old are my kids` answered "You haven't told me how old
//! they are.", and a chat with two parents in it said nothing about either. A list of two is not one
//! number, and it is not nothing.
//!
//! The reading and the wording live in `bot/memory/groupages.py`, which keeps the list under
//! `memory["group_ages"]`. This module exists rather than a branch inside
//! `bot/modules/memory_store.py` because that file is past the world's size cap and cannot be
//! uploaded (the same reason as `bot/modules/trip_date_said_again.py`).
//!
//! It answers nothing a chat has not said: with no list in the store it returns None and the line
//! goes on to the module it went to before this one existed, which is what keeps a first line - where
//! there is no memory at all - answered as the line it is.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 452;
const K: u32 = 69610;

/// Where this module keeps its names.
pub mod n {
    pub const G_groupages: u32 = 35249;
    pub const G_PRIORITY: u32 = 35250;
    pub const G_ANSWERS: u32 = 35251;
    pub const G_observe: u32 = 35252;
    pub const G_respond: u32 = 35253;
    pub const G_TAKES_AS_IT_COMES: u32 = 35254;
}


/// Keep the list a line gives (bot/memory/groupages.py).
pub fn observe(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let r1: Result<(), rt::Exc> = 't1: {
        let _ = rt::tr!('t1, crate::memory::groupages::watch(&[v_text.clone(), v_memory.clone()]));
        Ok(())
    };
    if let Err(e1) = r1 {
        {
            return Ok(V::None);
        }
    }
    Ok(V::None)
}
static SIG_observe: rt::Sig = rt::Sig { name: "observe", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The ages the chat holds, said back, or None for every other line.
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    let r2: Result<(), rt::Exc> = 't2: {
        return Ok({ let o3 = rt::tr!('t2, crate::memory::groupages::reply_for(&[v_text.clone(), v_memory.clone()])); if rt::truthy(&o3) { o3 } else { V::None } });
        Ok(())
    };
    if let Err(e2) = r2 {
        {
            return Ok(V::None);
        }
    }
    unreachable!();
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Only on an ask about a list the chat holds, and nowhere else.
pub fn TAKES_AS_IT_COMES(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    let r4: Result<(), rt::Exc> = 't4: {
        return Ok(rt::tr!('t4, crate::memory::groupages::asks_for_the_list(&[v_text.clone(), v_memory.clone()])));
        Ok(())
    };
    if let Err(e4) = r4 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG_TAKES_AS_IT_COMES: rt::Sig = rt::Sig { name: "TAKES_AS_IT_COMES", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_groupages, rt::import_from(crate::memory::ID, "groupages")?);
    rt::gset(n::G_PRIORITY, V::Int(7050));
    rt::gset(n::G_ANSWERS, rt::k(K + 0).clone());
    rt::gset(n::G_observe, rt::def(&SIG_observe, vec![], self::observe));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    rt::gset(n::G_TAKES_AS_IT_COMES, rt::def(&SIG_TAKES_AS_IT_COMES, vec![], self::TAKES_AS_IT_COMES));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
