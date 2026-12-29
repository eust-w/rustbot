//! Generated from `bot/modules/an_age_ahead.py` by tools/py2rs.py.
//!
//! An age asked for further ahead is the age the store keeps, moved on.
//!
//! "my son is 6" then "how old will he be next year" was answered by the store's own card - "You
//! haven't said - how old will he be next year?" - because the line asks about the conversation the
//! bot has had rather than about the world, and the store's reading of that claim is the one that
//! leads the turn. The store keeps one age at one day; a day further ahead is arithmetic on what it
//! keeps, which no entry and no card can answer.
//!
//! `bot/memory/aboutthem.py` reads it (`an_age_ahead`), so a child kept in months and a day that names
//! no length ("next summer", "on his birthday") are left exactly as they were.
//!
//! Priorities: above the memory store's recall band (7000), because this module's reply is the answer
//! to the line the store claims, and it declares `CLAIMS_INSTEAD` so the claim is given up only on
//! the lines where that is true. It sits below the safety band, which must lead on a hard line.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 430;
const K: u32 = 66277;

/// Where this module keeps its names.
pub mod n {
    pub const G_aboutthem: u32 = 32435;
    pub const G_PRIORITY: u32 = 32436;
    pub const G_TAKES_AS_IT_COMES: u32 = 32437;
    pub const G_CLAIMS_INSTEAD: u32 = 32438;
    pub const G_respond: u32 = 32439;
}


/// This line is the one to answer as it comes: it asks for an age further ahead.
pub fn TAKES_AS_IT_COMES(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    return Ok(V::Bool(rt::truthy(&crate::memory::aboutthem::an_age_ahead(&[v_text.clone(), v_memory.clone()])?)));
}
static SIG_TAKES_AS_IT_COMES: rt::Sig = rt::Sig { name: "TAKES_AS_IT_COMES", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The store claims this line as about the chat; the answer here is about the child.
pub fn CLAIMS_INSTEAD(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    return Ok(V::Bool(rt::truthy(&crate::memory::aboutthem::an_age_ahead(&[v_text.clone(), v_memory.clone()])?)));
}
static SIG_CLAIMS_INSTEAD: rt::Sig = rt::Sig { name: "CLAIMS_INSTEAD", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    return Ok({ let o1 = crate::memory::aboutthem::an_age_ahead(&[v_text.clone(), v_memory.clone()])?; if rt::truthy(&o1) { o1 } else { V::None } });
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_aboutthem, rt::import_from(crate::memory::ID, "aboutthem")?);
    rt::gset(n::G_PRIORITY, V::Int(7150));
    rt::gset(n::G_TAKES_AS_IT_COMES, rt::def(&SIG_TAKES_AS_IT_COMES, vec![], self::TAKES_AS_IT_COMES));
    rt::gset(n::G_CLAIMS_INSTEAD, rt::def(&SIG_CLAIMS_INSTEAD, vec![], self::CLAIMS_INSTEAD));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
