//! Generated from `bot/modules/ward.py` by tools/py2rs.py.
//!
//! A question about somebody's care is the ward's, not a search (bot/compose/ward.py).
//!
//! "How long will she be in hospital", "when can she come home", "what ward is she on", "is he
//! allowed visitors" all reach the composer's search hedge, and no search settles any of them: the
//! stay, the discharge, the ward, the theatre list and the results are in that person's notes, and
//! the people holding the notes are the ones looking after them. Each reply says plainly that
//! nothing here can see the notes, then names the ward and the one thing to do - ring and ask for
//! the nurse looking after them. Nothing is guessed: no number of days, no ward name, no visiting
//! hour. The reading itself is in `bot/compose/ward.py`; this module is only where it is asked from.
//!
//! `PRIORITY = -985` puts it above the composer's own fallback (-1000) and below every real answer,
//! so a knowledge card keeps every line it already answers. It is also above the verdict reader
//! (`a_verdict`, -990): a care question beats a question about how to word something.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 506;
const K: u32 = 73365;

/// Where this module keeps its names.
pub mod n {
    pub const G_ward: u32 = 39080;
    pub const G_PRIORITY: u32 = 39081;
    pub const G_respond: u32 = 39082;
}


pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    return Ok(crate::compose::ward::answer_for(&[v_text.clone(), v_memory.clone()])?);
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_ward, rt::import_from(crate::compose::ID, "ward")?);
    rt::gset(n::G_PRIORITY, V::Int(-985));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
