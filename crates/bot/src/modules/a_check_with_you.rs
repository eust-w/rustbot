//! Generated from `bot/modules/a_check_with_you.py` by tools/py2rs.py.
//!
//! A check of a plan against the bot gets the agreement, not a search hedge or a receipt.
//!
//! "u ok with that", "are you ok with that", "you good with that plan", "does that work for you" -
//! seven different placeholder landings for one shape (see bot/compose/check_with_you.py). The
//! person is not asking about the world, so no card can answer it, and a question back ("what would
//! you like to do?") hands the decision back to someone who has just made it.
//!
//! It sits at PRIORITY -999: above the greeting band, which is where all seven of those landings
//! come from, and below every module that knows a subject. So a card, the small talk and every
//! safety line keep their turn, and only a fallback line is ever replaced.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 405;
const K: u32 = 65976;

/// Where this module keeps its names.
pub mod n {
    pub const G_check_with_you: u32 = 32174;
    pub const G_PRIORITY: u32 = 32175;
    pub const G_respond: u32 = 32176;
}


/// The agreement line, or None when this is not a check-with-you question.
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    return Ok(crate::compose::check_with_you::answer_for(&[v_text.clone(), v_memory.clone(), V::None])?);
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_check_with_you, rt::import_from(crate::compose::ID, "check_with_you")?);
    rt::gset(n::G_PRIORITY, V::Int(-999));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
