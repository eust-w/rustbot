//! Generated from `bot/modules/the_trouble_named.py` by tools/py2rs.py.
//!
//! A thing named as the trouble is the subject of the next turn, so the reply asks which way it is.
//!
//! "Its the electric thats the problem", "the problem is the car", "its my wifi thats the problem",
//! "the trouble is the hot water" all reached the intake form - "I'm listening - say more if it
//! helps", "Got it. Is there anything you'd like a hand with?" - which hands the subject back and
//! asks for nothing. The pool in `bot/compose/the_trouble_named.py` says the two ways that thing
//! goes wrong and asks which one it is, because the next step is different for each.
//!
//! PRIORITY is the floor of the floor: above the greeting band, below every module that gives a
//! person something to do. A card that already answers a boiler, a leak, a dead car or a council tax
//! question keeps its turn - "the problem is the council" is a Citizens Advice pointer and "its the
//! boiler thats the problem" is the plumber line, and a question is only ever better than a shrug, not
//! better than an answer. A body part, a pet and anything else stay as they were: the pool returns
//! None for them.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 496;
const K: u32 = 73128;

/// Where this module keeps its names.
pub mod n {
    pub const G_pool: u32 = 38900;
    pub const G_PRIORITY: u32 = 38901;
    pub const G_respond: u32 = 38902;
    pub const G_TAKES_AS_IT_COMES: u32 = 38903;
}


pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    return Ok(crate::compose::the_trouble_named::reply_for(&[v_text.clone(), v_memory.clone()])?);
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// This module read the line whole as a thing named as the trouble, so it takes it as it comes.
pub fn TAKES_AS_IT_COMES(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    return Ok(V::Bool(!rt::is_none(&self::respond(&[v_text.clone(), v_memory.clone()])?)));
}
static SIG_TAKES_AS_IT_COMES: rt::Sig = rt::Sig { name: "TAKES_AS_IT_COMES", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pool, rt::import_from(crate::compose::ID, "the_trouble_named")?);
    rt::gset(n::G_PRIORITY, V::Int(-997));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    rt::gset(n::G_TAKES_AS_IT_COMES, rt::def(&SIG_TAKES_AS_IT_COMES, vec![V::Undef, V::None], self::TAKES_AS_IT_COMES));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
