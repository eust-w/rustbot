//! Generated from `bot/modules/what_decides_it.py` by tools/py2rs.py.
//!
//! A qualifier after a knowledge answer gets the test the answer gave, not a receipt.
//!
//!     i keep getting heartburn     "An antacid settles most heartburn ... See a GP if it lasts more
//!                                   than three weeks or you find food sticking on the way down."
//!     im 34 and not overweight     before: "I'm listening - say more if it helps."
//!                                   now: "Got it. The test does not turn on that: see a GP if it lasts
//!                                   more than three weeks or you find food sticking ... That is the
//!                                   bit that decides it."
//!
//! The person is not asking anything. They are putting a fact about themselves against what they were
//! just told, and the reply they get should say which part of it that fact bears on. The answer above
//! already gave the test, so this reading quotes it and invents nothing (bot/compose/what_decides_it.py
//! holds the whole reading and the guards).
//!
//! The band is -998: over the greeting fallback (-1000) where the receipt comes from, under every
//! module with a real answer for the line. It also reads memory to know it is in that seat: the bot's
//! own last turn has to have been a knowledge answer (`answers`), so a card, an entry, a question back
//! or the fallback's own line above means the line is not this reading's.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 507;
const K: u32 = 73365;

/// Where this module keeps its names.
pub mod n {
    pub const G_what_decides_it: u32 = 39083;
    pub const G_PRIORITY: u32 = 39084;
    pub const G_respond: u32 = 39085;
}


/// The test the answer above gave, or None on every other line.
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let r1: Result<(), rt::Exc> = 't1: {
        return Ok(rt::tr!('t1, crate::compose::what_decides_it::answer_for(&[v_text.clone(), v_memory.clone()])));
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
    rt::gset(n::G_what_decides_it, rt::import_from(crate::compose::ID, "what_decides_it")?);
    rt::gset(n::G_PRIORITY, V::Int(-998));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
