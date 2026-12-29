//! Generated from `bot/modules/pace.py` by tools/py2rs.py.
//!
//! How slowly or how fast to go at the plan in hand: "how slowly should i build up".
//!
//! The answer above already carries the rate - "run-walk to start, one minute of easy jogging to two
//! of walking, twenty minutes, three times a week, and add a minute of running a week" - and the next
//! line asks how fast to go at it. The knowledge base read the line's own words and answered from an
//! entry about fuelling a long run, so a person building back up to running was told what to eat
//! before an hour of it: a reply about a different question, on the same subject.
//!
//! The reading and the wording live in `bot/compose/pace.py`: the reply hands back the answer's own
//! step ("add a minute of running a week for six weeks") and then the answer's own test ("keep every
//! run slow enough to talk"), because that is what a friend says when asked how fast to go at the
//! plan they just gave.
//!
//! It sits above the knowledge base (0) and returns None on every line that names a thing of its own
//! ("how fast should i run a 5k" has an entry of its own) and on every line with no rate in the
//! answer above it.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 474;
const K: u32 = 70134;

/// Where this module keeps its names.
pub mod n {
    pub const G_pace: u32 = 36367;
    pub const G_PRIORITY: u32 = 36368;
    pub const G_respond: u32 = 36369;
    pub const G_takes_as_it_comes: u32 = 36370;
    pub const G_TAKES_AS_IT_COMES: u32 = 36371;
}


/// The pace of the answer just given, or None for every other line.
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let r1: Result<(), rt::Exc> = 't1: {
        return Ok(rt::tr!('t1, crate::compose::pace::reply_for(&[v_text.clone(), v_memory.clone()])));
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

/// Only on a rate asked about the plan just given, and nowhere else.
///
/// The knowledge base reads "running" in "how fast should i be running" as a subject of its own
/// and answers it from the fuelling entry, which is a reply about a different question - so on
/// this line the module that read the whole line takes the turn.
pub fn takes_as_it_comes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let r2: Result<(), rt::Exc> = 't2: {
        return Ok({ let o3 = rt::tr!('t2, crate::compose::pace::the_pace_line(&[v_text.clone(), v_memory.clone()])); if rt::truthy(&o3) { o3 } else { rt::tr!('t2, crate::compose::pace::the_keep_up_line(&[v_text.clone(), v_memory.clone()])) } });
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
    rt::gset(n::G_pace, rt::import_from(crate::compose::ID, "pace")?);
    rt::gset(n::G_PRIORITY, V::Int(1300));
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
