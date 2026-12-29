//! Generated from `bot/modules/a_figure_of_a_dish.py` by tools/py2rs.py.
//!
//! A figure about something the person made is not a look-up (PRIORITY -997).
//!
//! "how many calories in my stew", "how many grams of sugar in a flapjack", "how many grams in an
//! apple pie", "how many carbs in my dinner", "how many calories in a quiche" all reached the seed
//! fallback - "I'm not sure about that one, sorry - I'd rather not guess. A quick search online will
//! get you a solid answer". Nothing can know those numbers: the recipe, the portion and what went
//! into it are what decide them, and the figures are on the recipe card or the label on the pack.
//! A search engine is the wrong instrument for somebody's own stew.
//!
//! This is a module rather than a kind in bot/compose/gap.py because that file is shared with every
//! lane, and a new file cannot conflict. PRIORITY -997 puts it just above the seed fallback (-1000)
//! and below every module that can answer, so it only ever speaks where nothing else did: the food
//! rows that know their figures keep their turn.
//!
//! The measure shape alone is never enough, which is the whole fence here. A conversion ("how many
//! ml in a bath"), a brand ("how many calories in a big mac"), a meal deal and a staple ("how many
//! grams of rice for two people") all have the same shape and are all answered elsewhere or not
//! this kind at all, so a line needs a dish word or the person's own cooking and portion. "How much
//! sugar is in a flapjack" is the same ask with "much" in it, so both words are read.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 412;
const K: u32 = 66058;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 32261;
    pub const G_PRIORITY: u32 = 32262;
    pub const G_A_FIGURE: u32 = 32263;
    pub const G_DISH: u32 = 32264;
    pub const G_THEIRS: u32 = 32265;
    pub const G_POOL: u32 = 32266;
    pub const G_respond: u32 = 32267;
}


pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    v_clean = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_clean) {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_A_FIGURE), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G_DISH), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_THEIRS), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    return Ok(rt::index(&rt::g(n::G_POOL), &V::Int(0))?);
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_PRIORITY, V::Int(-997));
    rt::gset(n::G_A_FIGURE, rt::pattern(rt::k(K + 2), &V::Int(2))?);
    rt::gset(n::G_DISH, rt::pattern(rt::k(K + 3), &V::Int(2))?);
    rt::gset(n::G_THEIRS, rt::pattern(rt::k(K + 4), &V::Int(2))?);
    rt::gset(n::G_POOL, rt::k(K + 5).clone());
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
