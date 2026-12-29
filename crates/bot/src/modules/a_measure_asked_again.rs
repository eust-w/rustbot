//! Generated from `bot/modules/a_measure_asked_again.py` by tools/py2rs.py.
//!
//! A follow-up that asks the measure again is answered from the answer above, not looked up again.
//!
//! "and how much" after "how much water should i drink a day" reached the alcohol card, because the
//! three words name nothing and the knowledge base read them as a question of their own. The figure
//! is in the answer the person just read, so the answer is that sentence of it. The reading and the
//! wording live in `bot/memory/measure.py`.
//!
//! This module sits above the knowledge base (0) - the entry that answered these lines was the
//! knowledge base reading a bare measure as a subject - and below the safety band and the loss and
//! grief modules, which keep their turns: "and how long" in a chat about a diagnosis is not a
//! question about a cooking time. It returns None on every line that is not only a measure.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 418;
const K: u32 = 66211;

/// Where this module keeps its names.
pub mod n {
    pub const G_measure: u32 = 32330;
    pub const G_PRIORITY: u32 = 32331;
    pub const G_respond: u32 = 32332;
    pub const G_takes_as_it_comes: u32 = 32333;
    pub const G_TAKES_AS_IT_COMES: u32 = 32334;
}


/// The sentence of the answer above that answers the measure again, or None.
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let r1: Result<(), rt::Exc> = 't1: {
        return Ok(rt::tr!('t1, crate::memory::measure::reply_for(&[v_text.clone(), v_memory.clone()])));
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

/// Only on a line that is nothing but a measure, and only when the answer above has it.
pub fn takes_as_it_comes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let r2: Result<(), rt::Exc> = 't2: {
        return Ok(V::Bool(rt::truthy(&rt::tr!('t2, crate::memory::measure::reply_for(&[v_text.clone(), v_memory.clone()])))));
        Ok(())
    };
    if let Err(e2) = r2 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG_takes_as_it_comes: rt::Sig = rt::Sig { name: "takes_as_it_comes", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_measure, rt::import_from(crate::memory::ID, "measure")?);
    rt::gset(n::G_PRIORITY, V::Int(1000));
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
