//! Generated from `bot/modules/on_record.py` by tools/py2rs.py.
//!
//! A question about the person's own record is answered by the store, even when it holds nothing.
//!
//! "Where did i park?" -> "You haven't told me where you parked." Nobody else can answer a question
//! about the person's own life: the store is the only part of the bot that could, and the store
//! saying it holds nothing is the whole of the answer there is. `bot/compose/fit.py` reads those
//! words as a shrug - `PUNT` opens "you haven't told me ..." - so the reply that is exactly right for
//! the line was counted a miss for every shape, and the answer the person needed (that the bot has
//! nothing on record, and would like to be told) lost its credit to nothing.
//!
//! The fence is the one the store's own sentence gives us:
//!
//!   * only the fact shapes a question about their own record can ask for - a pick, a method, a
//!     reason or a few ideas is the bot's own judgement, and "You haven't told me what you like" is
//!     a question back rather than the pick that was asked for;
//!   * the sentence has to be the opening one, so a paragraph that carries the words somewhere past
//!     the middle is not credited;
//!   * no "?" anywhere in the reply: a question back is not an answer, whatever it says before it;
//!   * a short reply, so the store's own one-liner is what is being read.
//!
//! It is a module rather than a line in `bot/compose/fit.py` only because the foot of that file is
//! where every arm of the swarm lands at once and a change there is refused while main moves. It
//! wraps `fit.gives` once, at import, and saves the function it wrapped; `bot/modules/arbiter.py`
//! and `bot/compose/lead.py` both call `fit.gives` by attribute, so both see this check. Every
//! reading it does not name is the one `fit.gives` gives.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 472;
const K: u32 = 70130;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 36356;
    pub const G_fit: u32 = 36357;
    pub const G_ON_RECORD: u32 = 36358;
    pub const G_NOT_ON_RECORD: u32 = 36359;
    pub const G_LONGEST: u32 = 36360;
    pub const G__gives_before_this_module: u32 = 36361;
    pub const G_gives: u32 = 36362;
}


/// `fit.gives`, with the store's own "i hold nothing about that" counted as the answer.
pub fn gives(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_want = a[1].clone();
    let mut v_line = a[2].clone();
    let mut v_got = V::Undef;
    let mut v_text = V::Undef;
    v_got = rt::call(&rt::g(n::G__gives_before_this_module), &[v_reply.clone(), v_want.clone(), v_line.clone()], &[])?;
    if (rt::is(&v_got, &V::Bool(true)) || !rt::contains(&rt::g(n::G_ON_RECORD), &v_want)?) {
        return Ok(v_got.clone());
    }
    v_text = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o1 = v_reply.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    if (rt::contains(&v_text, rt::k(K + 2 /* ? */))? || rt::gt(&V::int(rt::len(&v_text)?), &rt::g(n::G_LONGEST))?) {
        return Ok(v_got.clone());
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_NOT_ON_RECORD), "search", &[crate::compose::fit::first_sentence(&[v_text.clone()])?], &[])?) {
        return Ok(v_got.clone());
    }
    return Ok(V::Bool(true));
}
static SIG_gives: rt::Sig = rt::Sig { name: "gives", params: &["reply", "want", "line"], positional: 3, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_fit, rt::import_from(crate::compose::ID, "fit")?);
    rt::gset(n::G_ON_RECORD, rt::b(B::frozenset, &[V::tuple(vec![rt::g_checked(crate::compose::fit::n::G_TIME, "TIME")?, rt::g_checked(crate::compose::fit::n::G_AMOUNT, "AMOUNT")?, rt::g_checked(crate::compose::fit::n::G_PLACE, "PLACE")?, rt::g_checked(crate::compose::fit::n::G_PERSON, "PERSON")?, rt::g_checked(crate::compose::fit::n::G_MEANING, "MEANING")?, rt::g_checked(crate::compose::fit::n::G_YESNO, "YESNO")?])], &[])?);
    rt::gset(n::G_NOT_ON_RECORD, rt::pattern(rt::k(K + 3), &V::Int(2))?);
    rt::gset(n::G_LONGEST, V::Int(180));
    rt::gset(n::G__gives_before_this_module, rt::g_checked(crate::compose::fit::n::G_gives, "gives")?);
    rt::gset(n::G_gives, rt::def(&SIG_gives, vec![V::Undef, V::Undef, V::None], self::gives));
    let w2 = rt::g(n::G_gives);
    rt::setattr(&V::Module(crate::compose::fit::ID), "gives", w2)?;
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
