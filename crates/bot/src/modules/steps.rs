//! Generated from `bot/modules/steps.py` by tools/py2rs.py.
//!
//! The order in an answer, asked for again: "what next", "and then", "what now".
//!
//! An answer that gives its steps in order - "turn the water off at the valve, take the handle off, and
//! take the old part to a shop to match it" - has an order in it, and the person working through it
//! asks "what next" after each one. `bot/memory/plan.py` keeps that order and the step the chat has
//! reached; this module is the turn that hands the next one over.
//!
//! It runs at PRIORITY 7100, just above the memory store (7000), because the store answers these lines
//! out of the answer it has in hand: "what next" after the washing-machine answer came back as "The bit
//! of that answer worth doing first: Leaving the door and drawer open between washes ...", a sentence
//! from the end of it handed over as if it were the beginning. Nothing else moves: the line is read the
//! same way every turn, and a line that is not an ask for the next step leaves this module returning
//! None.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 488;
const K: u32 = 73106;

/// Where this module keeps its names.
pub mod n {
    pub const G_plan: u32 = 38847;
    pub const G_PRIORITY: u32 = 38848;
    pub const G_respond: u32 = 38849;
}


pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    return Ok(crate::memory::plan::carry_on(&[v_text.clone(), v_memory.clone()])?);
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_plan, rt::import_from(crate::memory::ID, "plan")?);
    rt::gset(n::G_PRIORITY, V::Int(7100));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
