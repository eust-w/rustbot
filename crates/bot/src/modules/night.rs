//! Generated from `bot/modules/night.py` by tools/py2rs.py.
//!
//! The two ends of one night, when the chat gives them one line at a time.
//!
//! A night is told in pieces, and only the first piece has a bedtime in it:
//!
//!     i feel knackered all the time   ->  the constant-tiredness card
//!     i go to bed at about 11         ->  "11pm is a good bedtime - eight hours before a seven
//!                                         o'clock start"
//!     and wake at 6                   ->  "Waking at the same time every night is common and it
//!                                         passes" (advice for somebody who cannot stay asleep)
//!
//! The last line was read on its own, so the person who had just said their night is eleven to six
//! was given the wrong leaflet. `bot/memory/asleep.py` holds the reading: the bedtime, the alarm, the
//! hours between them, and the seven to nine most adults need. This module is the turn it is asked
//! on, and it answers nothing else - `answer_for` returns None for every line that does not give a
//! night, so the chatter band and the knowledge entries keep every other turn.
//!
//! A sleep that names the thing it depends on - "i cant fall asleep without the telly on", "i need
//! the fan on to get to sleep" - is the same night told by its aid. `bot/knowledge/sleep_aids.py`
//! holds those rows, and this module answers them here before `chat` can read the line as a bad week.
//!
//! Above `chat` (300), which owns the night-waking pool this line used to fall into, and below the
//! memory store and the safety bands, whose turns these are not.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 469;
const K: u32 = 70130;

/// Where this module keeps its names.
pub mod n {
    pub const G_sleep_aids: u32 = 36343;
    pub const G_asleep: u32 = 36344;
    pub const G_PRIORITY: u32 = 36345;
    pub const G_respond: u32 = 36346;
}


/// The hours between the two ends of the night they described, or None.
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_aid = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    v_aid = crate::knowledge::sleep_aids::answer_for(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_aid) {
        return Ok(v_aid.clone());
    }
    return Ok({ let o1 = crate::memory::asleep::answer_for(&[v_text.clone(), v_memory.clone()])?; if rt::truthy(&o1) { o1 } else { V::None } });
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_sleep_aids, rt::import_from(crate::knowledge::ID, "sleep_aids")?);
    rt::gset(n::G_asleep, rt::import_from(crate::memory::ID, "asleep")?);
    rt::gset(n::G_PRIORITY, V::Int(1100));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
