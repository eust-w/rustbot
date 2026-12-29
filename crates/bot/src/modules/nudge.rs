//! Generated from `bot/modules/nudge.py` by tools/py2rs.py.
//!
//! A short nudge after an answer is not the end of the conversation.
//!
//! These are the replies on the whole bot after "my knee is sore when i run":
//!
//!     and                    "Alright then - good luck with it."
//!     go on                  "Thanks for telling me - I'm here if you want to dig into any of that."
//!     and then               "You've got it: Cut the distance and the speed for a week or two: ..."
//!
//! The first two close a conversation the person is still in, and the third hands back the answer's
//! opening sentence - the part they have already had. A nudge names nothing of its own, so nothing in
//! the line says the person is finished; what it says is "keep going". This module repeats nothing and
//! closes nothing: it says the answer is finished and offers the way back in.
//!
//! The reading and the wording live in `bot/compose/still.py`, next to the answer they read; this
//! module is here so the claim has a PRIORITY of its own. That is the point of a module rather than a
//! branch inside the composer's own hook: a nudge has to be answered before the chat module's goodbye
//! and after every module that has a real answer for the line, and that is what a band says. The hook
//! is declared as well, because the claim is narrow - it is true only on a line that is a nudge and
//! only when there is an answer behind it - and a claim that narrow should not be a band at all.
//!
//! A module that answers only the lines it is good at passes on everything else: `respond` returns
//! None on every other line and the bot answers it as it did before.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 471;
const K: u32 = 70130;

/// Where this module keeps its names.
pub mod n {
    pub const G_still: u32 = 36351;
    pub const G_PRIORITY: u32 = 36352;
    pub const G_respond: u32 = 36353;
    pub const G_takes_as_it_comes: u32 = 36354;
    pub const G_TAKES_AS_IT_COMES: u32 = 36355;
}


/// The honest end of the last answer, for a nudge that names nothing of its own. Else None.
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let r1: Result<(), rt::Exc> = 't1: {
        return Ok(rt::tr!('t1, crate::compose::still::reply_for(&[v_text.clone(), v_memory.clone()])));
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

/// Only on a nudge with an answer behind it: the line is read whole, and nowhere else.
pub fn takes_as_it_comes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let r2: Result<(), rt::Exc> = 't2: {
        return Ok(V::Bool(rt::truthy(&rt::tr!('t2, crate::compose::still::takes_as_it_comes(&[v_text.clone(), v_memory.clone()])))));
        Ok(())
    };
    if let Err(e2) = r2 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG_takes_as_it_comes: rt::Sig = rt::Sig { name: "takes_as_it_comes", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_still, rt::import_from(crate::compose::ID, "still")?);
    rt::gset(n::G_PRIORITY, V::Int(-950));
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
