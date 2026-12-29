//! Generated from `bot/modules/my_work.py` by tools/py2rs.py.
//!
//! A line that says where they work is answered with the job the chat already holds.
//!
//! `bot/memory/workplace.py` reads the line; this module is the turn it is asked on. Priorities:
//! the general helpful band, above `answers` (0), so a workplace line is not answered by the
//! pre-school-places card the words "primary school" reach, and below the loss, grief and safety
//! bands, which must lead on a hard line.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 466;
const K: u32 = 70122;

/// Where this module keeps its names.
pub mod n {
    pub const G_workplace: u32 = 36323;
    pub const G_PRIORITY: u32 = 36324;
    pub const G_TAKES_AS_IT_COMES: u32 = 36325;
    pub const G_respond: u32 = 36326;
}


/// This line is the one to answer as it comes: it says where the person's work is.
///
/// `answers` claims a line whose words reach one of its entries - "primary school" reaches the
/// pre-school-places card - and a claim is given up only to a module that says the line is its
/// own answer at a higher PRIORITY. This is that module for a workplace line.
pub fn TAKES_AS_IT_COMES(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    return Ok(V::Bool(rt::truthy(&crate::memory::workplace::the_place_the_person_works(&[v_text.clone(), v_memory.clone()])?)));
}
static SIG_TAKES_AS_IT_COMES: rt::Sig = rt::Sig { name: "TAKES_AS_IT_COMES", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    return Ok(crate::memory::workplace::the_place_the_person_works(&[v_text.clone(), v_memory.clone()])?);
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_workplace, rt::import_from(crate::memory::ID, "workplace")?);
    rt::gset(n::G_PRIORITY, V::Int(1150));
    rt::gset(n::G_TAKES_AS_IT_COMES, rt::def(&SIG_TAKES_AS_IT_COMES, vec![], self::TAKES_AS_IT_COMES));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
