//! Generated from `bot/modules/years_in.py` by tools/py2rs.py.
//!
//! How long they have been at the job they filed, said back as something worth a word.
//!
//!     im a teacher
//!     i have been doing it for 10 years
//!
//! The first turn is answered well. The second was answered by the greeting fallback with "Got it -
//! you have been doing it for 10 years" - the line said back with a receipt on it. It knows nothing
//! about the job filed a turn ago and nothing about what ten years means, and it is the whole reply:
//! no warmth, nothing to say next. Telling someone how long you have stuck at something is a bid to
//! talk about it, not a fact being filed.
//!
//! `bot/memory/years_in.py` holds the reading and the wording. This module is the turn it is asked
//! on: a band above the chat module, so the length is answered as the follow-up it is, and the store's
//! own readers keep every other line. `respond` returns None on a line it is not about, so a chat
//! with no job in it, or a line with a feeling or a question in it, is answered as it was before.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 512;
const K: u32 = 73410;

/// Where this module keeps its names.
pub mod n {
    pub const G_years_in: u32 = 39142;
    pub const G_PRIORITY: u32 = 39143;
    pub const G_respond: u32 = 39144;
    pub const G_takes_as_it_comes: u32 = 39145;
    pub const G_TAKES_AS_IT_COMES: u32 = 39146;
}


/// The reply for a line that is only how long they have been at their job, else None.
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    return Ok({ let o2 = crate::memory::years_in::the_years_in_the_doing(&[v_text.clone(), v_memory.clone()])?; if rt::truthy(&o2) { o2 } else { { let o1 = crate::memory::years_in::the_years_in_their_doing(&[v_text.clone(), v_memory.clone()])?; if rt::truthy(&o1) { o1 } else { V::None } } } });
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// This line is a length I read whole, so it is answered as it comes.
///
/// Without the hook the specialist rule hands the turn to the knowledge base: "ive been teaching
/// for 20 years" is read as a school line by the word "teaching", the cooking entry declares the
/// area too, and an oven-dish card answered it. The claim says what is true - this line is the
/// length of the job the chat already filed, and nothing else in it is a subject to look up.
pub fn takes_as_it_comes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&crate::memory::years_in::the_years_in_the_doing(&[v_text.clone(), v_memory.clone()])?) || rt::truthy(&crate::memory::years_in::the_years_in_their_doing(&[v_text.clone(), v_memory.clone()])?))));
}
static SIG_takes_as_it_comes: rt::Sig = rt::Sig { name: "takes_as_it_comes", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_years_in, rt::import_from(crate::memory::ID, "years_in")?);
    rt::gset(n::G_PRIORITY, V::Int(1150));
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
