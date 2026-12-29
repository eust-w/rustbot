//! Generated from `bot/modules/theirperson.py` by tools/py2rs.py.
//!
//! Somebody they are close to is in a rough patch: answer the person, not the receipt.
//!
//! The reading and the wording are in `bot/compose/theirperson.py`, which says why the shape is
//! worth one question back. This is the module that offers it, and the reason it is a module of its
//! own rather than four lines in the seed fallback: the shape is a *shape*, and a hook in the
//! fallback would have to grow a branch for the next one too.
//!
//! PRIORITY 250 puts it above the seed fallback (-1000) and below every module that can answer the
//! line for itself: `chat` (300) keeps "my mate has been really down lately", `answers` (1100) keeps
//! "my best friend is struggling with his reading", and `loss` (2000) keeps "my mum is having a hard
//! time" when the line also says somebody died. What it can lose is a receipt; what it cannot do is
//! take a turn from a better answer.
//!
//! It also asks the composer what it would have said, and stands down unless that line was a
//! placeholder (`bot/compose/theirperson.py`, `may_replace`): a pool line with a feeling in it -
//! "That sounds rough. If you want, I can help you think through what to do next." - is a reply, and
//! this module has nothing to add to it. The composer is asked here and again by the fallback, which
//! is the price of not touching a file every lane edits.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 501;
const K: u32 = 73327;

/// Where this module keeps its names.
pub mod n {
    pub const G_fallback: u32 = 39036;
    pub const G_theirperson: u32 = 39037;
    pub const G_PRIORITY: u32 = 39038;
    pub const G_respond: u32 = 39039;
}


pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_reply = V::Undef;
    v_reply = crate::compose::theirperson::reply_for(&[v_text.clone(), v_memory.clone()])?;
    if !rt::truthy(&v_reply) {
        return Ok(V::None);
    }
    if !rt::truthy(&crate::compose::theirperson::may_replace(&[crate::compose::fallback_chain::reply_for(&[v_text.clone(), v_memory.clone(), V::Bool(true)])?, v_text.clone()])?) {
        return Ok(V::None);
    }
    return Ok(v_reply.clone());
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_fallback, rt::import_from(crate::compose::ID, "fallback")?);
    rt::gset(n::G_theirperson, rt::import_from(crate::compose::ID, "theirperson")?);
    rt::gset(n::G_PRIORITY, V::Int(250));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
