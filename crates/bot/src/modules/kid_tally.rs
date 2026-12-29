//! Generated from `bot/modules/kid_tally.py` by tools/py2rs.py.
//!
//! The number of children, counted from the children the chat already holds.
//!
//! `my son is 6` and `and my daughter is 9` are two children with their ages, and `how many children
//! do i have` after them was answered "You've mentioned your son - how many have you got
//! altogether?". No line said a number, so the store's count stayed empty, and it answered about the
//! one child it could see. The children are in the chat all the same.
//!
//! `bot/memory/kidcount.py` holds the reading and the wording; this module is here so the claim
//! has a band of its own. It answers only the ask, and only when the store has no number of its own:
//! every other line, and a chat that said how many, is left to the store exactly as before.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 460;
const K: u32 = 69687;

/// Where this module keeps its names.
pub mod n {
    pub const G_kidcount: u32 = 35340;
    pub const G_PRIORITY: u32 = 35341;
    pub const G_ANSWERS: u32 = 35342;
    pub const G_respond: u32 = 35343;
}


/// The count said back, or None.
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let r1: Result<(), rt::Exc> = 't1: {
        return Ok({ let o2 = rt::tr!('t1, crate::memory::kidcount::reply_for(&[v_text.clone(), v_memory.clone()])); if rt::truthy(&o2) { o2 } else { V::None } });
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
    rt::gset(n::G_kidcount, rt::import_from(crate::memory::ID, "kidcount")?);
    rt::gset(n::G_PRIORITY, V::Int(7050));
    rt::gset(n::G_ANSWERS, rt::k(K + 0).clone());
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
