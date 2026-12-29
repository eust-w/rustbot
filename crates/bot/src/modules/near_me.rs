//! Generated from `bot/modules/near_me.py` by tools/py2rs.py.
//!
//! A near-me ask with the thing left out is answered with the thing put back in.
//!
//! "Is there one close by" after "im looking for a launderette" fell to the search hedge, although
//! the named form of the same question - "is there a launderette near me" - has an answer: there is no
//! local list here, a map app shows what is close, a phone call settles the rest. The pronoun is the
//! thing the person said a turn ago, so the answer is the named answer with their own word in it.
//!
//! `bot/compose/nearby_one.py` holds the reading and the wording. The band sits just above the
//! fallback, because this is a pointer and a shape, not knowledge: any module that knows something
//! about the thing keeps the turn, and so does every module above -1000. Nothing else is claimed:
//! `respond` returns None on a named ask, on a line whose thread named no thing, and on a cold line.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 468;
const K: u32 = 70130;

/// Where this module keeps its names.
pub mod n {
    pub const G_nearby_one: u32 = 36340;
    pub const G_PRIORITY: u32 = 36341;
    pub const G_respond: u32 = 36342;
}


/// The map-app answer to a pronoun near-me ask, or None.
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let r1: Result<(), rt::Exc> = 't1: {
        return Ok({ let o2 = rt::tr!('t1, crate::compose::nearby_one::reply_for(&[v_text.clone(), v_memory.clone()])); if rt::truthy(&o2) { o2 } else { V::None } });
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

fn init_0() -> R<()> {
    rt::gset(n::G_nearby_one, rt::import_from(crate::compose::ID, "nearby_one")?);
    rt::gset(n::G_PRIORITY, V::Int(-995));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
