//! Generated from `bot/modules/no_advice.py` by tools/py2rs.py.
//!
//! A line that says it does not want advice is heard, not answered with the thing it declined.
//!
//! Nobody types "and i dont want advice" to a machine unless they have had advice they did not ask
//! for, and the one reply they cannot have is the card for the thing they have just said no to. Yet
//! that is what every one of these got:
//!
//!     my son was in an accident and i dont want advice   -> "A search should sort you out quickly"
//!     i dont want advice, i just want to talk            -> "That's beyond what I know well"
//!     not looking for a solution, just want to know...   -> the chemistry definition of a solution
//!     i dont need advice, just someone to listen         -> a card on listening to people
//!     i dont want medical advice                         -> a search hedge
//!     dont tell me what to do, just listen               -> a list of albums to listen to
//!     i just wanted to say it out loud                   -> a card on asking a neighbour to be quiet
//!
//! The line names the thing it refuses, so a lookup finds exactly the wrong entry: nothing here is a
//! question about the world. `bot/compose/no_advice.py` holds the reading and the wording; this
//! module is here so the claim has a band of its own.
//!
//! The claim is the whole of what this module has: the words of the line are the words of a card, so
//! the specialist rule would hand the turn back to it every time (`_a_declaring_specialist_besides`),
//! which is what `TAKES_AS_IT_COMES` is for. The band sits above the knowledge base and the small talk
//! and below the loss and safety bands, and the guards below keep a death and an emergency out of it:
//! a line that also carries a question of its own keeps that question's answer.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 470;
const K: u32 = 70130;

/// Where this module keeps its names.
pub mod n {
    pub const G_no_advice: u32 = 36347;
    pub const G_PRIORITY: u32 = 36348;
    pub const G_respond: u32 = 36349;
    pub const G_TAKES_AS_IT_COMES: u32 = 36350;
}


/// The listening line, or None on every other line.
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_pool = V::Undef;
    let r1: Result<(), rt::Exc> = 't1: {
        v_pool = rt::tr!('t1, crate::compose::no_advice::pool_name(&[v_text.clone()]));
        Ok(())
    };
    if let Err(e1) = r1 {
        {
            return Ok(V::None);
        }
    }
    if !rt::truthy(&v_pool) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::TAKES_AS_IT_COMES(&[v_text.clone(), v_memory.clone()])?) {
        return Ok(V::None);
    }
    let r2: Result<(), rt::Exc> = 't2: {
        return Ok(rt::tr!('t2, crate::compose::no_advice::reply_for(&[v_pool.clone(), v_text.clone(), v_memory.clone()])));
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

/// The lines this module read whole and no entry has any business answering.
pub fn TAKES_AS_IT_COMES(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let r3: Result<(), rt::Exc> = 't3: {
        if !rt::truthy(&rt::tr!('t3, crate::compose::no_advice::says_no_advice(&[v_text.clone()]))) {
            return Ok(V::Bool(false));
        }
        return Ok(V::Bool(!rt::truthy(&rt::tr!('t3, crate::compose::no_advice::says_a_death(&[v_text.clone()])))));
        Ok(())
    };
    if let Err(e3) = r3 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG_TAKES_AS_IT_COMES: rt::Sig = rt::Sig { name: "TAKES_AS_IT_COMES", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_no_advice, rt::import_from(crate::compose::ID, "no_advice")?);
    rt::gset(n::G_PRIORITY, V::Int(1050));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    rt::gset(n::G_TAKES_AS_IT_COMES, rt::def(&SIG_TAKES_AS_IT_COMES, vec![V::Undef, V::None], self::TAKES_AS_IT_COMES));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
