//! Generated from `bot/modules/a_thing_being_weighed.py` by tools/py2rs.py.
//!
//! A statement that names something the person is deciding gets help, not a receipt.
//!
//! "im looking at an electric blanket for the winter", "we are looking at a venue for the wedding",
//! "its for a warehouse supervisor role": nobody asked a question, so nothing is looked up, and the
//! seed fallback answers with one of its three receipts - "Got it. Is there anything you'd like a
//! hand with?". That is the right answer to "the dog did a funny thing today" and the wrong answer to
//! somebody standing in front of a decision: they have said which decision, and the bot has said
//! nothing about it.
//!
//! The reply is built in `bot/compose/a_thing_being_weighed.py`: the kind of decision is read off the
//! words, the thing is said back in the words the person used, and the two or three things that settle
//! that kind of decision come with the one question a friend would ask next. Nothing is looked up and
//! no price, model or date is named, so no line here can go stale.
//!
//! Why this is a module of its own rather than one more reader inside the seed fallback: a reader
//! added to `bot/modules/greeting.py` has to be inserted at the end of a chain other lanes add to
//! every few minutes, so it cannot be landed without a rebase, and a rebase that re-cuts somebody
//! else's reader is how a fallback loses a turn it had. As a module it is one new file, and the rule
//! it needs is the one the chain already has: a receipt answers when nothing else does.
//!
//! It sits at -999, above the seed fallback (-1000) and beside the other modules that replace one of
//! its lines (`bulky`, `a_day_somebody_else_keeps`). It asks the seed fallback for the reply it would
//! give (`greeting.respond`, the same turn the runtime would have run) and answers only where that
//! reply is one of the three receipts in `fallback_data.NEUTRAL`, so every card, every entry and
//! every reader's own answer keeps its turn: `looking at a new boiler` is still the boiler-age card's,
//! `looking at an air fryer` is still the air fryer's.
//!
//! The reading is narrow on purpose and passes on almost every line: it needs a thing named, the kind
//! read off the last word of the name, and no reason to think the thing is already theirs
//! ("im thinking of selling my car").

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 424;
const K: u32 = 66272;

/// Where this module keeps its names.
pub mod n {
    pub const G_a_thing_being_weighed: u32 = 32406;
    pub const G_greeting: u32 = 32407;
    pub const G_PRIORITY: u32 = 32408;
    pub const G_respond: u32 = 32409;
}


pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_reply = V::Undef;
    if !rt::truthy(&crate::compose::a_thing_being_weighed::pool(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    let r1: Result<(), rt::Exc> = 't1: {
        v_reply = rt::tr!('t1, rt::call(&rt::g(crate::modules::greeting::n::G_respond), &[v_text.clone(), v_memory.clone()], &[]));
        Ok(())
    };
    if let Err(e1) = r1 {
        {
            return Ok(V::None);
        }
    }
    if (!rt::isa(&v_reply, &[B::str]) || !rt::truthy(&rt::strip(&v_reply)?)) {
        return Ok(V::None);
    }
    return Ok(crate::compose::a_thing_being_weighed::answer_for(&[v_text.clone(), v_memory.clone(), v_reply.clone()])?);
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_a_thing_being_weighed, rt::import_from(crate::compose::ID, "a_thing_being_weighed")?);
    rt::gset(n::G_greeting, rt::import_from(crate::modules::ID, "greeting")?);
    rt::gset(n::G_PRIORITY, V::Int(-999));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
