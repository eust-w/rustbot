//! Generated from `bot/modules/taking_asked_again.py` by tools/py2rs.py.
//!
//! A bare "what can i take" is about the thing the chat is on.
//!
//! Four words with nothing in them name nothing to take and nothing to take it for, so every reader
//! of the words alone answered them off the words:
//!
//!     i keep getting heartburn / is it normal / what can i take
//!       -> "What are you going to, and how long for? Then I can say what to take and what to leave."
//!     my back is killing me / what can i take
//!       -> "Coming into the UK you can bring 4 litres of spirits, 18 litres of wine ... 390 pounds."
//!     i have a cough / how long will it take to clear up / and what can i take
//!       -> "What is it for? The list for a night away is nothing like the one for a meeting."
//!
//! The knowledge base has all three answers; what it cannot do is see the subject of a line that has
//! none. The reading and the wording live in `bot/memory/taking.py`, which puts the subject of the
//! chat into the question the entries are keyed on ("what can i take for heartburn") and hands back
//! the knowledge base's own answer, and answers nothing else.
//!
//! This module sits above the knowledge base (0) and the small talk (300), because it is those two
//! that answered the lines above, and below loss (2000), grief (2100) and the safety band, which keep
//! their turns: a bereavement is not a question about what to take. It returns None on every line
//! that is not the bare ask with a complaint in the chat.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 489;
const K: u32 = 73106;

/// Where this module keeps its names.
pub mod n {
    pub const G_taking: u32 = 38850;
    pub const G_PRIORITY: u32 = 38851;
    pub const G_respond: u32 = 38852;
    pub const G_takes_as_it_comes: u32 = 38853;
    pub const G_TAKES_AS_IT_COMES: u32 = 38854;
}


/// The answer to a bare "what can i take", about the thing the chat is on, or None.
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    return Ok({ let o1 = crate::memory::taking::reply_for(&[v_text.clone(), v_memory.clone()])?; if rt::truthy(&o1) { o1 } else { V::None } });
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Only on the bare ask, and only where the chat has a complaint in it to answer about.
pub fn takes_as_it_comes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let r2: Result<(), rt::Exc> = 't2: {
        return Ok(V::Bool(rt::truthy(&rt::tr!('t2, crate::memory::taking::the_ask_and_the_subject(&[v_text.clone(), v_memory.clone()])))));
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
    rt::gset(n::G_taking, rt::import_from(crate::memory::ID, "taking")?);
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
