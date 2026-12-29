//! Generated from `bot/modules/aboutachild.py` by tools/py2rs.py.
//!
//! A question about a child is asked with the age the store has for that child.
//!
//! "my son is 5" then "how much sleep does he need" is a line with no age in it, and the sleep
//! answer a pronoun reaches is the adult one - seven to nine hours, coffee at three - while the
//! five year old's is ten to thirteen. The store kept the age a turn ago, so the line is written
//! out as "how much sleep does a five year old need" and answered from the child's own row.
//!
//! It passes on everything else: no child in the store, no pronoun in the line, or a written ask
//! that reaches no row. The line then goes on to the module it went to before this one existed.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 427;
const K: u32 = 66276;

/// Where this module keeps its names.
pub mod n {
    pub const G_copy: u32 = 32421;
    pub const G_aboutthem: u32 = 32422;
    pub const G_understand: u32 = 32423;
    pub const G_answers: u32 = 32424;
    pub const G_PRIORITY: u32 = 32425;
    pub const G_TAKES_AS_IT_COMES: u32 = 32426;
    pub const G_respond: u32 = 32427;
}


/// This line is the one to answer as it comes: it asks about the child the store keeps.
pub fn TAKES_AS_IT_COMES(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    return Ok(V::Bool(rt::truthy(&crate::memory::aboutthem::with_the_age(&[v_text.clone(), v_memory.clone()])?)));
}
static SIG_TAKES_AS_IT_COMES: rt::Sig = rt::Sig { name: "TAKES_AS_IT_COMES", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_written = V::Undef;
    let mut v_seen = V::Undef;
    let mut v_reply = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    v_written = crate::memory::aboutthem::with_the_age(&[v_text.clone(), v_memory.clone()])?;
    if !rt::truthy(&v_written) {
        return Ok(V::None);
    }
    v_seen = rt::b(B::copy_deepcopy, &[v_memory.clone()], &[])?;
    let w1 = crate::understanding::understand(&[v_written.clone(), v_seen.clone()])?;
    rt::set_index(&v_seen, rt::k(K + 0 /* understood */), w1)?;
    v_reply = crate::modules::answers::_answer(&[v_written.clone(), v_seen.clone()])?;
    if !rt::truthy(&v_reply) {
        return Ok(V::None);
    }
    return Ok({ let o2 = rt::strip(&rt::str(&v_reply))?; if rt::truthy(&o2) { o2 } else { V::None } });
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_aboutthem, rt::import_from(crate::memory::ID, "aboutthem")?);
    rt::gset(n::G_understand, rt::import_from(crate::understanding::ID, "understand")?);
    rt::gset(n::G_answers, rt::import_from(crate::modules::ID, "answers")?);
    rt::gset(n::G_PRIORITY, V::Int(1100));
    rt::gset(n::G_TAKES_AS_IT_COMES, rt::def(&SIG_TAKES_AS_IT_COMES, vec![], self::TAKES_AS_IT_COMES));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
