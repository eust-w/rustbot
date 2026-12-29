//! Generated from `bot/modules/a_habit_is_raised.py` by tools/py2rs.py.
//!
//! Somebody else's habit, said out loud, gets the sentence to raise it with.
//!
//! "My brother keeps asking me for money", "my son keeps leaving his shoes in the hall", "my mate
//! never invites me to anything", "the kids keep leaving their toys everywhere": each of these
//! reached a line that fits any message - "Got it. Is there anything you'd like a hand with?", "I'm
//! listening - say more if it helps.", "Noted: your brother keeps asking for money". The composer
//! has a pool for the same shape (GRIEVANCE), but it keys on the verb, so the two commonest ways
//! people say it - an imposition ("asks me for money", "uses my toothbrush", "leaves her dishes in
//! the sink") and a neglect ("never invites me", "never thanks me", "never notices") - are not in
//! its list.
//!
//! The one help a fallback can honestly give here is the sentence to raise it with: the bot cannot
//! see the brother or the hall, and a question back ("what would you like to do about it") leaves
//! the person holding the whole of it. bot/compose/habit.py reads the shape and holds the words.
//!
//! Three kinds of placeholder are replaced and nothing else - the pools that mean "I cannot answer"
//! (`fallback._is_a_hedge`), the neutral lines that fit any message, and a receipt (the person's own
//! sentence handed back with nothing added). A line any entry or module answered never gets here:
//! this sits at PRIORITY -999, above the greeting band and below every module that knows the
//! subject, so a knowledge card, the small talk, or a safety line keeps its turn.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 414;
const K: u32 = 66064;

/// Where this module keeps its names.
pub mod n {
    pub const G_fallback: u32 = 32271;
    pub const G_habit: u32 = 32272;
    pub const G_ack: u32 = 32273;
    pub const G_PRIORITY: u32 = 32274;
    pub const G_respond: u32 = 32275;
}


/// The sentence to raise it with, or None when this is not that shape.
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_raised = V::Undef;
    let mut v_said = V::Undef;
    v_raised = crate::compose::habit::answer_for(&[v_text.clone(), v_memory.clone()])?;
    if !rt::truthy(&v_raised) {
        return Ok(V::None);
    }
    v_said = crate::compose::fallback_chain::reply_for(&[v_text.clone(), v_memory.clone(), V::Bool(true)])?;
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    if !(rt::truthy(&crate::compose::fallback::_is_a_hedge(&[v_said.clone()])?) || rt::truthy(&crate::compose::fallback::_in_a_pool(&[v_said.clone(), V::tuple(vec![rt::g(crate::compose::fallback::n::G_NEUTRAL)])])?) || rt::truthy(&crate::memory::ack::reads_as_a_receipt(&[v_said.clone()])?)) {
        return Ok(V::None);
    }
    return Ok(v_raised.clone());
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_fallback, rt::import_from(crate::compose::ID, "fallback")?);
    rt::gset(n::G_habit, rt::import_from(crate::compose::ID, "habit")?);
    rt::gset(n::G_ack, rt::import_from(crate::memory::ID, "ack")?);
    rt::gset(n::G_PRIORITY, V::Int(-999));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
