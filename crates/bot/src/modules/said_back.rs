//! Generated from `bot/modules/said_back.py` by tools/py2rs.py.
//!
//! A detail given earlier is said back when the person asks for it again.
//!
//!     its on the outside of the knee, just under the bone          (turn 2)
//!     and which knee was it          before  the whole iliotibial band card, said again
//!                                    now     You said: "its on the outside of the knee, just
//!                                            under the bone"
//!
//! The reading is `bot/memory/lineback.py`: it only answers the shapes people use to ask for
//! something said earlier, and only when a line they typed carries the words of the ask. So a
//! knowledge question is left to the entries, and a recall ask the store answers from a fact it
//! keeps is left to the store, which says it in the person's own words already.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 484;
const K: u32 = 73095;

/// Where this module keeps its names.
pub mod n {
    pub const G_lineback: u32 = 38813;
    pub const G_PRIORITY: u32 = 38814;
    pub const G_respond: u32 = 38815;
}


pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    return Ok(crate::memory::lineback::reply_for(&[v_text.clone(), v_memory.clone()])?);
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_lineback, rt::import_from(crate::memory::ID, "lineback")?);
    rt::gset(n::G_PRIORITY, V::Int(350));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
