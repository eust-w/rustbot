//! Generated from `bot/modules/who_to_see.py` by tools/py2rs.py.
//!
//! The person to see, when the follow-up asks who and not what to do about it.
//!
//! "my back hurts" is answered with the back paragraph. "who should i see" is a different ask, and
//! on main it got the paragraph again, "That is everything I have on that one", or a search hedge.
//!
//! `bot/compose/who.py` holds the reading and the wording, so this module is the claim and nothing
//! else. The hook is the one this shape needs: a bare "who should i see" matches no topic entry, so
//! every module that proposes on it is guessing, and the entry that answered the symptom is the one
//! that has the person in it - it is where the bot wrote "See a GP if it is no better in a
//! fortnight", or "have the vet look before the skin is broken".
//!
//! It sits above the generalists (chat, words, the follow-ups about an answer) because what it hands
//! back is a second reading of the bot's own answer, not a fresh paragraph about it, and stands well
//! under the specialists: `respond` returns None on every line that is not a bare ask.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 510;
const K: u32 = 73399;

/// Where this module keeps its names.
pub mod n {
    pub const G_who: u32 = 39122;
    pub const G_PRIORITY: u32 = 39123;
    pub const G_respond: u32 = 39124;
    pub const G_takes_as_it_comes: u32 = 39125;
    pub const G_TAKES_AS_IT_COMES: u32 = 39126;
}


/// The person to see and the condition on them, or None.
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let r1: Result<(), rt::Exc> = 't1: {
        return Ok({ let o2 = rt::tr!('t1, crate::compose::who::reply_for(&[v_text.clone(), v_memory.clone()])); if rt::truthy(&o2) { o2 } else { V::None } });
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

/// Only on a line that is nothing but the ask, over a thread that has a person to name.
pub fn takes_as_it_comes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let r3: Result<(), rt::Exc> = 't3: {
        return Ok(V::Bool(rt::truthy(&rt::tr!('t3, crate::compose::who::takes_as_it_comes(&[v_text.clone(), v_memory.clone()])))));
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
    rt::gset(n::G_who, rt::import_from(crate::compose::ID, "who")?);
    rt::gset(n::G_PRIORITY, V::Int(1500));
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
