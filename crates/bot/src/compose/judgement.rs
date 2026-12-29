//! Generated from `bot/compose/judgement.py` by tools/py2rs.py.
//!
//! Is this line asking the bot to rule on the plan already on the table?
//!
//! The pools for "is that a good idea" live in `bot/compose/fallback.py` (`_a_verdict_on_their_plan`
//! builds the reply from them), and the facts behind them in `bot/compose/fallback_data.py`. This
//! module is the same reading without the reply: the ask on its own, so a caller that is not writing a
//! verdict can tell that one is being asked for.
//!
//! The arbiter wants exactly that. `_a_verdict_on_their_plan` also decides whether a verdict is the
//! right thing to say at all - "is that bad" after somebody's news is not one, and an answer that has
//! already ruled leaves nothing to add - and the arbiter needs the narrower question: has the person
//! put a plan down and asked for it to be judged? A hand-back ("I cannot call that one for you") is
//! not an answer to that, so a card that names the plan takes the turn off it.
//!
//! It lives here rather than in `fallback.py` because that file is past the size the world will
//! upload, so nothing there can be changed (see #general, `fallback.py` is over 1 MB).

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 45;
const K: u32 = 5110;

/// Where this module keeps its names.
pub mod n {
    pub const G_JUDGE_BARE_FACES: u32 = 6794;
    pub const G_JUDGE_ASK: u32 = 6795;
    pub const G_JUDGE_ASK_BARE: u32 = 6796;
    pub const G__matchable: u32 = 6797;
    pub const G__the_plan_on_the_table: u32 = 6798;
    pub const G_asks_for_a_judgement: u32 = 6799;
}


/// True when the line asks the bot to rule on the plan on the table, else False.
///
/// "is that a good idea", "is that stupid", "am i mad to", "sensible?" - the plan is on the table
/// from the line before, and the person wants it judged. A bare adjective only counts where a plan
/// is already named: "daft" with nothing on the table is not a question about anything.
pub fn asks_for_a_judgement(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_said = V::Undef;
    let mut v_bare = V::Undef;
    v_clean = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    let r2: Result<(), rt::Exc> = 't2: {
        v_said = rt::tr!('t2, rt::method(&rt::tr!('t2, crate::compose::fallback::_matchable(&[v_clean.clone()])), "rstrip", &[rt::k(K + 2 /*  ?.!, */).clone()], &[]));
        if rt::truthy(&rt::tr!('t2, rt::method(&rt::g(n::G_JUDGE_ASK), "match", &[v_said.clone()], &[]))) {
            return Ok(V::Bool(true));
        }
        v_bare = rt::tr!('t2, rt::method(&rt::g(n::G_JUDGE_ASK_BARE), "match", &[v_said.clone()], &[]));
        if !rt::truthy(&v_bare) {
            return Ok(V::Bool(false));
        }
        if !(rt::truthy(&rt::tr!('t2, rt::method(&v_bare, "group", &[rt::k(K + 3 /* bare_noun */).clone()], &[]))) || rt::tr!('t2, rt::contains(&rt::g(n::G_JUDGE_BARE_FACES), &rt::tr!('t2, rt::method(&v_bare, "group", &[rt::k(K + 4 /* face */).clone()], &[]))))) {
            return Ok(V::Bool(false));
        }
        return Ok(V::Bool(rt::truthy(&rt::tr!('t2, crate::compose::fallback::_the_plan_on_the_table(&[{ let o4 = v_memory.clone(); if rt::truthy(&o4) { o4 } else { V::dict(rt::Dict::default()) } }])))));
        Ok(())
    };
    if let Err(e2) = r2 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG_asks_for_a_judgement: rt::Sig = rt::Sig { name: "asks_for_a_judgement", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_JUDGE_BARE_FACES, rt::import_from(crate::compose::fallback_data::ID, "JUDGE_BARE_FACES")?);
    rt::gset(n::G_JUDGE_ASK, rt::import_from(crate::compose::fallback::ID, "JUDGE_ASK")?);
    rt::gset(n::G_JUDGE_ASK_BARE, rt::import_from(crate::compose::fallback::ID, "JUDGE_ASK_BARE")?);
    rt::gset(n::G__matchable, rt::import_from(crate::compose::fallback::ID, "_matchable")?);
    rt::gset(n::G__the_plan_on_the_table, rt::import_from(crate::compose::fallback::ID, "_the_plan_on_the_table")?);
    rt::gset(n::G_asks_for_a_judgement, rt::def(&SIG_asks_for_a_judgement, vec![V::Undef, V::None], self::asks_for_a_judgement));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
