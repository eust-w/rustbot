//! Generated from `bot/modules/ruled_out.py` by tools/py2rs.py.
//!
//! A thing the person rules out is answered against the answer they just got.
//!
//! After "what should i watch tonight" the bot offered three films, and "not a series" got a fresh
//! list with two series in it; after "how do i sleep better", "not tablets" reached the repeat
//! prescription card; after "what car should i buy", "not a diesel" got the misfuelling paragraph.
//! Those are the plainest form of "the bot did not listen to itself": the person is steering the
//! answer they have, and what they ruled out was never in it.
//!
//! `bot/compose/ruledout.py` holds the reading and the wording; this module is here so the claim has
//! a band of its own. The hook is the one this shape needs: the line has nothing in it that a topic
//! entry can match, so every module that proposes on it is guessing, and the entry that answered the
//! thing in the first place is the one that gets it wrong - "not a diesel" is a car line, and the
//! answer to it is not the card about putting petrol in a diesel tank.
//!
//! A line whose thing the answer does name is left to the entry that gave the answer, and a line that
//! names no thing at all (`nothing that needs much water`, `not really`) is left alone: `respond`
//! returns None on every other line.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 479;
const K: u32 = 70191;

/// Where this module keeps its names.
pub mod n {
    pub const G_ruledout: u32 = 36416;
    pub const G_PRIORITY: u32 = 36417;
    pub const G_respond: u32 = 36418;
    pub const G_takes_as_it_comes: u32 = 36419;
    pub const G_TAKES_AS_IT_COMES: u32 = 36420;
}


/// The thing ruled out, said back against the answer, or None.
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let r1: Result<(), rt::Exc> = 't1: {
        return Ok({ let o2 = rt::tr!('t1, crate::compose::ruledout::reply_for(&[v_text.clone(), v_memory.clone()])); if rt::truthy(&o2) { o2 } else { V::None } });
        Ok(())
    };
    if let Err(e1) = r1 {
        {
            return Ok(V::None);
        }
    }
    unreachable!();
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Only on a line that is nothing but the rejection of something the answer never offered.
pub fn takes_as_it_comes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let r3: Result<(), rt::Exc> = 't3: {
        return Ok(V::Bool(rt::truthy(&rt::tr!('t3, crate::compose::ruledout::takes_as_it_comes(&[v_text.clone(), v_memory.clone()])))));
        Ok(())
    };
    if let Err(e3) = r3 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG_takes_as_it_comes: rt::Sig = rt::Sig { name: "takes_as_it_comes", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_ruledout, rt::import_from(crate::compose::ID, "ruledout")?);
    rt::gset(n::G_PRIORITY, V::Int(-450));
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
