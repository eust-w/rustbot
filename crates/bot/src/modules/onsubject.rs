//! Generated from `bot/modules/onsubject.py` by tools/py2rs.py.
//!
//! A short follow-up names the thing the chat is on, not a search.
//!
//! "can he do that" after a rent rise, "do i need an adapter there" after a holiday in Spain, "will
//! they cut me off" after an electric bill: the line names nothing of its own, so no entry is reached
//! and the seed fallback answers it with the search hedge, as if the bot had not been listening. The
//! person said what they are talking about one line before, so a friend says it back and says who
//! settles it. That reply is built in `bot/compose/onsubject.py`.
//!
//! Why this is a module of its own rather than one more reader inside the seed fallback: a reader
//! added to `bot/modules/greeting.py` has to be inserted at the end of a chain that other lanes add to
//! every few minutes, so it cannot be landed without a rebase, and a rebase that re-cuts somebody
//! else's reader is how a fallback loses a turn it had. As a module it is one new file, and the only
//! rule it needs is the one the chain already has: a fallback answers when nothing else does.
//!
//! It sits at -998, above the seed fallback (-1000) and below every fallback-band module that answers
//! a line by name (`bulky`, -999, is the nearest: one thing being thrown out). It asks the composer
//! for the reply the seed would give (`fallback.reply_for`, the same call `greeting.respond` makes at
//! its top) and answers only where that reply is the plain "I don't know" pool - the search hedge,
//! the shrug, the echo. A hedge that already names who to ask keeps the turn, and so does any real
//! answer.
//!
//! The readers the seed runs after that reply is built keep their lines too, because the reading here
//! is narrower than any of them: a line with no question of its own that names the thing the chat has
//! just been on (`onsubject.pool`). An answer still on the person's screen, a judgement put to the
//! bot about their own people, a thing they want to find, and a thing of theirs damaged or refused
//! are all questions or statements about something else, and this passes them by. What is left is the
//! line that reaches the search hedge with nothing said back, which is this module's turn.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 473;
const K: u32 = 70134;

/// Where this module keeps its names.
pub mod n {
    pub const G_fallback: u32 = 36363;
    pub const G_onsubject: u32 = 36364;
    pub const G_PRIORITY: u32 = 36365;
    pub const G_respond: u32 = 36366;
}


pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_reading = V::Undef;
    let mut v_reply = V::Undef;
    v_reading = crate::compose::onsubject::pool(&[v_text.clone(), V::None, v_memory.clone()])?;
    if !rt::truthy(&v_reading) {
        v_reading = crate::compose::onsubject::place_pool(&[v_text.clone(), V::None, v_memory.clone()])?;
    }
    if !rt::truthy(&v_reading) {
        return Ok(V::None);
    }
    let r1: Result<(), rt::Exc> = 't1: {
        v_reply = rt::tr!('t1, crate::compose::fallback_chain::reply_for(&[v_text.clone(), v_memory.clone(), V::Bool(true)]));
        Ok(())
    };
    if let Err(e1) = r1 {
        {
            return Ok(V::None);
        }
    }
    if (!rt::isa(&v_reply, &[B::str]) || !rt::truthy(&crate::compose::fallback::_in_a_pool(&[v_reply.clone(), V::tuple(vec![rt::g(crate::compose::fallback::n::G_UNKNOWN)])])?)) {
        return Ok(V::None);
    }
    return Ok(v_reading.clone());
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_fallback, rt::import_from(crate::compose::ID, "fallback")?);
    rt::gset(n::G_onsubject, rt::import_from(crate::compose::ID, "onsubject")?);
    rt::gset(n::G_PRIORITY, V::Int(-998));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
