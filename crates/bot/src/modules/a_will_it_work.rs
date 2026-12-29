//! Generated from `bot/modules/a_will_it_work.py` by tools/py2rs.py.
//!
//! A line asking whether the advice will work is answered with what the advice achieves.
//!
//! "will that work" after a how-to names nothing of its own, and the chat module read it as a nod.
//! The card the bot had just printed already says what the method achieves ("almost nothing needs
//! scrubbing after that"), so the reply is that clause with the yes in front of it. The reading and
//! the wording live in `bot/memory/will_it_work.py`.
//!
//! The band sits above the small talk (chat.py, 300), which is what answered these lines with a stock
//! line, and below the memory store and the safety band: a check inside a crisis is never this
//! module's, and a verdict the store holds ("No: a satay is made with nuts") is said back by
//! `thread.checking_the_verdict`. It returns None on every line that is not only this check, and on
//! every card that does not say what it achieves.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 426;
const K: u32 = 66276;

/// Where this module keeps its names.
pub mod n {
    pub const G_will_it_work: u32 = 32416;
    pub const G_PRIORITY: u32 = 32417;
    pub const G_respond: u32 = 32418;
    pub const G_takes_as_it_comes: u32 = 32419;
    pub const G_TAKES_AS_IT_COMES: u32 = 32420;
}


/// The yes with the card's own account of why, or None.
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let r1: Result<(), rt::Exc> = 't1: {
        return Ok(rt::tr!('t1, crate::memory::will_it_work::reply_for(&[v_text.clone(), v_memory.clone()])));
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

/// Only on a line that is nothing but the check, and only when the card above says why.
pub fn takes_as_it_comes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let r2: Result<(), rt::Exc> = 't2: {
        return Ok(V::Bool(rt::truthy(&rt::tr!('t2, crate::memory::will_it_work::reply_for(&[v_text.clone(), v_memory.clone()])))));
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
    rt::gset(n::G_will_it_work, rt::import_from(crate::memory::ID, "will_it_work")?);
    rt::gset(n::G_PRIORITY, V::Int(1000));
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
