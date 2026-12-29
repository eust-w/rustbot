//! Generated from `bot/modules/figure_asked_again.py` by tools/py2rs.py.
//!
//! A yes/no about a figure the bot itself gave: "so is eight weeks still right".
//!
//! The figure is the answer's - the chat already said eight weeks - and the question is whether it
//! still stands. Nothing in the line names a thing of its own, so the knowledge base read the words
//! it could see and answered from an entry about something else: "so is eight weeks still right"
//! after a 5k plan got "Ask in writing and name what you want: a refund, a repair, or money for the
//! trouble. Once eight weeks pass..." - a consumer-complaint entry, reached by the figure's words.
//!
//! The reading and the wording live in `bot/memory/stands.py`: the answer is the figure with the
//! reason the chat already gave for it, because that is the sentence the bot used and a friend who is
//! asked "is that still right" says where the number came from rather than looking it up again.
//!
//! This module sits above the knowledge base (0), because the entry that answered these lines was the
//! knowledge base reading a figure as a subject, and below the safety band and the loss and grief
//! modules, which keep their turns: "is three sessions a week still right" during a bereavement is
//! not a question about the figure. It returns None on every line that is not a yes/no about a figure
//! of this chat's own answers.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 448;
const K: u32 = 69444;

/// Where this module keeps its names.
pub mod n {
    pub const G_stands: u32 = 35047;
    pub const G_PRIORITY: u32 = 35048;
    pub const G_respond: u32 = 35049;
    pub const G_takes_as_it_comes: u32 = 35050;
    pub const G_TAKES_AS_IT_COMES: u32 = 35051;
}


/// The reply to a yes/no about a figure the bot gave, or None for every other line.
///
/// Two shapes: a figure in the line ("so is eight weeks still right"), and a change with no figure
/// in it ("does that change the time?", after "actually its a veggie one, no mince"). Both are the
/// chat's own answer handed back, and both are here because the answer is the same figure.
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    return Ok({ let o1 = crate::memory::stands::reply_for(&[v_text.clone(), v_memory.clone()])?; if rt::truthy(&o1) { o1 } else { crate::memory::stands::change_reply(&[v_text.clone(), v_memory.clone()])? } });
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Only on a yes/no about a figure of this chat's own answers, and nowhere else.
pub fn takes_as_it_comes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let r2: Result<(), rt::Exc> = 't2: {
        return Ok(V::Bool((rt::truthy(&rt::tr!('t2, crate::memory::stands::the_figure_asked_about(&[v_text.clone(), v_memory.clone()]))) || rt::truthy(&rt::tr!('t2, crate::memory::stands::the_change_asked_about(&[v_text.clone(), v_memory.clone()]))))));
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
    rt::gset(n::G_stands, rt::import_from(crate::memory::ID, "stands")?);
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
