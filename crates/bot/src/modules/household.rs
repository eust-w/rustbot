//! Generated from `bot/modules/household.py` by tools/py2rs.py.
//!
//! Who lives with the person, as a turn of its own.
//!
//! `bot/memory/household.py` holds the reading and the wording. This module is here because the two
//! lines it answers are ones the store and the knowledge base both read wrongly:
//!
//!     its just me and my daughter
//!       -> "Tell them as soon as it is certain... which room is theirs, where the school is..."
//!     who lives with us
//!       -> "You haven't mentioned a place yet."
//!
//! The first is the move-news card, because the line names a child and the word "just"; the second is
//! the place reader looking for a town in a line that asks about the household. Neither is a guess a
//! higher band should keep: the household is the whole of the line, so the claim is this module's.
//!
//! It sits just above the store's band, which is the band for the facts the chat holds, because the
//! place reader is in the store and would otherwise answer the ask with a denial.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 454;
const K: u32 = 69633;

/// Where this module keeps its names.
pub mod n {
    pub const G_household: u32 = 35272;
    pub const G_PRIORITY: u32 = 35273;
    pub const G_observe: u32 = 35274;
    pub const G_respond: u32 = 35275;
    pub const G_takes_as_it_comes: u32 = 35276;
    pub const G_TAKES_AS_IT_COMES: u32 = 35277;
}


/// File who lives with them, on the chat's own memory.
pub fn observe(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let r1: Result<(), rt::Exc> = 't1: {
        let _ = rt::tr!('t1, crate::memory::household::observe(&[v_text.clone(), v_memory.clone()]));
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

/// The household said back, or the ask answered, or None.
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let r2: Result<(), rt::Exc> = 't2: {
        return Ok({ let o3 = rt::tr!('t2, crate::memory::household::answer(&[v_text.clone(), v_memory.clone()])); if rt::truthy(&o3) { o3 } else { V::None } });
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

/// Only on a line that is nothing but the household.
pub fn takes_as_it_comes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let r4: Result<(), rt::Exc> = 't4: {
        return Ok(V::Bool(rt::truthy(&rt::tr!('t4, crate::memory::household::takes_as_it_comes(&[v_text.clone(), v_memory.clone()])))));
        Ok(())
    };
    if let Err(e4) = r4 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG_takes_as_it_comes: rt::Sig = rt::Sig { name: "takes_as_it_comes", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_household, rt::import_from(crate::memory::ID, "household")?);
    rt::gset(n::G_PRIORITY, V::Int(7050));
    rt::gset(n::G_observe, rt::def(&SIG_observe, vec![], self::observe));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    rt::gset(n::G_takes_as_it_comes, rt::def(&SIG_takes_as_it_comes, vec![], self::takes_as_it_comes));
    rt::gset(n::G_TAKES_AS_IT_COMES, rt::g(n::G_takes_as_it_comes));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
