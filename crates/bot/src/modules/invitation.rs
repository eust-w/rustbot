//! Generated from `bot/modules/invitation.py` by tools/py2rs.py.
//!
//! An invitation to the bot, answered as a friend who cannot come answers it.
//!
//! "do you fancy a walk" is a person asking for company. Every module that could have answered it
//! read it as a question about the world: the composer's last resort sent it to the search hedge
//! ("that's beyond what I know well, sorry") and the other wording of it to the intake form ("Got
//! it. Is there anything you'd like a hand with?"). This module proposes the reply that fits - the
//! refusal said plainly, then the next question about the thing itself (bot/compose/invitation.py).
//!
//! The PRIORITY is below the knowledge base on purpose. An invitation that names something the
//! answers know is still that thing's turn: "shall we get a takeaway" keeps the fish and chips and
//! "you up for a curry on friday" keeps the quick curry, because those replies are better than
//! anything about the invitation would be. What is left here is the invitation nothing else answers.
//!
//! That rule is declared, not implied. A module that proposes from the fallback band has to say
//! what it answers and when it stands aside (the routing contract, `tests/test_routing_contract.py`),
//! otherwise the band is a place to hide a catch-all in: `ANSWERS_INSTEAD` says the invitation
//! reading takes the line in place of the small-talk entries, and `DEFERS_TO` says the standing
//! aside - every answer at a real priority keeps its turn, which is the knowledge base's turn on the
//! line that names a thing. So this module is the floor of one shape of line, not a competitor for
//! any topic.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 457;
const K: u32 = 69655;

/// Where this module keeps its names.
pub mod n {
    pub const G_invitation: u32 = 35302;
    pub const G_PRIORITY: u32 = 35303;
    pub const G_ANSWERS_INSTEAD: u32 = 35304;
    pub const G_DEFERS_TO: u32 = 35305;
    pub const G_respond: u32 = 35306;
}


/// Yes for every answer at a real priority: the invitation is the floor of its shape.
///
/// The arbiter asks this of the candidates that are not in the fallback band (see
/// `arbiter._defers`), so an answer that a lane stands behind keeps the turn and the refusal is
/// left for the line nobody else answered: "shall we get a takeaway" keeps the fish and chips.
/// The wording is the composer's and the bands are the arbiter's; this only says out loud what
/// the PRIORITY already meant, so that a module in the fallback band cannot quietly become the
/// answer to everything.
pub fn DEFERS_TO(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_text = a[1].clone();
    return Ok(V::Bool(true));
}
static SIG_DEFERS_TO: rt::Sig = rt::Sig { name: "DEFERS_TO", params: &["reply", "text"], positional: 2, vararg: false, kwarg: false };

/// The line an invitation to the bot gets; None for every other line.
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    if !rt::isa(&v_memory, &[B::dict]) {
        v_memory = V::dict(rt::Dict::default());
    }
    return Ok(crate::compose::invitation::reply_for(&[v_text.clone(), v_memory.clone()])?);
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_invitation, rt::import_from(crate::compose::ID, "invitation")?);
    rt::gset(n::G_PRIORITY, V::Int(-500));
    rt::gset(n::G_ANSWERS_INSTEAD, rt::k(K + 0).clone());
    rt::gset(n::G_DEFERS_TO, rt::def(&SIG_DEFERS_TO, vec![], self::DEFERS_TO));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
