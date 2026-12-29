//! Generated from `bot/modules/colour_on_the_body.py` by tools/py2rs.py.
//!
//! A colour on a part of the person's own body is answered, not filed.
//!
//! "my back is red", "my neck is blotchy", "my face has gone bright red" fell to the floor - "Got it.
//! Is there anything you'd like a hand with?" - and "my ears went red" reached the laundry card,
//! because the -ed catch-all read "red" as a past tense. The person is showing you something, and what
//! a patch like that usually is plus one question about it is a better reply than either.
//!
//! `bot/compose/colour_on_the_body.py` holds the reading and the wording. The band sits above the
//! small-talk pool and the floor and below the modules that know a subject: this is a shape and two
//! sentences, not knowledge. `respond` returns None on every line the reading cannot stand behind, so
//! another reader or the fallback keeps the turn.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 440;
const K: u32 = 69310;

/// Where this module keeps its names.
pub mod n {
    pub const G_colour_on_the_body: u32 = 34928;
    pub const G_PRIORITY: u32 = 34929;
    pub const G_respond: u32 = 34930;
}


/// The answer to a colour on the person's own body or a blush, or None.
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let r1: Result<(), rt::Exc> = 't1: {
        return Ok({ let o2 = rt::tr!('t1, crate::compose::colour_on_the_body::reply_for(&[v_text.clone(), v_memory.clone()])); if rt::truthy(&o2) { o2 } else { V::None } });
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

fn init_0() -> R<()> {
    rt::gset(n::G_colour_on_the_body, rt::import_from(crate::compose::ID, "colour_on_the_body")?);
    rt::gset(n::G_PRIORITY, V::Int(350));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
