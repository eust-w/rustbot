//! Generated from `bot/modules/understand.py` by tools/py2rs.py.
//!
//! Runs the understanding engine (bot/understanding) before any module proposes a reply.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 504;
const K: u32 = 73361;

/// Where this module keeps its names.
pub mod n {
    pub const G_recall: u32 = 39070;
    pub const G_the_thing_it_is: u32 = 39071;
    pub const G_understand: u32 = 39072;
    pub const G_PRIORITY: u32 = 39073;
    pub const G_observe: u32 = 39074;
}


pub fn observe(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_read = V::Undef;
    let mut v_filled = V::Undef;
    v_read = crate::understanding::understand(&[v_text.clone(), v_memory.clone()])?;
    v_filled = crate::memory::topics::the_thing_it_is(&[v_read.clone(), v_memory.clone()])?;
    if rt::is_none(&v_filled) {
        let _ = rt::import_from(crate::memory::topics::ID, "the_advice_ask_with_its_doing")?;
        v_filled = crate::memory::topics::the_advice_ask_with_its_doing(&[v_read.clone(), v_memory.clone()])?;
    }
    let w1 = if !rt::is_none(&v_filled) { v_filled.clone() } else { v_read.clone() };
    rt::set_index(&v_memory, rt::k(K + 0 /* understood */), w1)?;
    let w2 = crate::memory::recall::the_earlier_turn(&[v_text.clone(), v_memory.clone()])?;
    rt::set_index(&rt::index(&v_memory, rt::k(K + 0 /* understood */))?, rt::k(K + 1 /* looks_back */), w2)?;
    Ok(V::None)
}
static SIG_observe: rt::Sig = rt::Sig { name: "observe", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_recall, rt::import_from(crate::memory::ID, "recall")?);
    rt::gset(n::G_the_thing_it_is, rt::import_from(crate::memory::ID, "the_thing_it_is")?);
    rt::gset(n::G_understand, rt::import_from(crate::understanding::ID, "understand")?);
    rt::gset(n::G_PRIORITY, V::Int(10000));
    rt::gset(n::G_observe, rt::def(&SIG_observe, vec![], self::observe));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
