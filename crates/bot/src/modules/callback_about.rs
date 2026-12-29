//! Generated from `bot/modules/callback_about.py` by tools/py2rs.py.
//!
//! Asking after a person the chat already holds: answer with what the chat holds.
//!
//! The reading and the wording are in `bot/memory/callback.py`. This is the module that offers it,
//! and it is a module of its own for the reason `theirperson` is one: the shape is a shape, and a
//! hook in the seed fallback would have to grow a branch for the next one.
//!
//! PRIORITY 260 puts it above `answers` (0) and below `chat` (300) and `theirperson` (250 is below
//! it, and both stand down unless the line is their shape). What it can take is the answer to
//! `how is she doing`, which without it was the last paragraph the chat had already had, headed
//! "Same as before"; what it cannot take is a line with its own reading.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 435;
const K: u32 = 67249;

/// Where this module keeps its names.
pub mod n {
    pub const G_callback: u32 = 33574;
    pub const G_PRIORITY: u32 = 33575;
    pub const G_ANSWERS: u32 = 33576;
    pub const G_respond: u32 = 33577;
    pub const G_CLAIMS_INSTEAD: u32 = 33578;
}


pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    return Ok({ let o1 = crate::memory::callback::reply_for(&[v_text.clone(), v_memory.clone()])?; if rt::truthy(&o1) { o1 } else { V::None } });
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The ask after a person the chat holds, where a module below claims the follow-up.
pub fn CLAIMS_INSTEAD(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    return Ok(crate::memory::callback::claims(&[v_text.clone(), v_memory.clone()])?);
}
static SIG_CLAIMS_INSTEAD: rt::Sig = rt::Sig { name: "CLAIMS_INSTEAD", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_callback, rt::import_from(crate::memory::ID, "callback")?);
    rt::gset(n::G_PRIORITY, V::Int(260));
    rt::gset(n::G_ANSWERS, rt::k(K + 0).clone());
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    rt::gset(n::G_CLAIMS_INSTEAD, rt::def(&SIG_CLAIMS_INSTEAD, vec![], self::CLAIMS_INSTEAD));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
