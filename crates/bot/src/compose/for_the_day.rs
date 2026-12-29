//! Generated from `bot/compose/for_the_day.py` by tools/py2rs.py.
//!
//! A question about today's weather that is really a decision: what decides it, then the figure.
//!
//! `is it too hot to run` is not a forecast - the bot cannot see today's sky and never will - but it
//! is not unanswerable either: what is too hot is the same in every case, and that part is worth
//! saying before naming the place that has the number. The search hedge, which was the reply, says
//! nothing about heat at all. A laundry pool was written beside it and cut, because on today's main
//! every washing line is answered by a card before this is reached and the pool could never fire.
//!
//! It only stands in for the hedge: it is consulted where nothing else claimed the line, and it says
//! nothing at all unless the line names an activity the day is being weighed against.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 33;
const K: u32 = 4427;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 6271;
    pub const G_A_DAY_WEIGHED: u32 = 6272;
    pub const G_A_DAY_ASKED: u32 = 6273;
    pub const G_TOO_HOT: u32 = 6274;
    pub const G_TOO_COLD: u32 = 6275;
    pub const G_A_COLD_DAY: u32 = 6276;
    pub const G_POOLS: u32 = 6277;
    pub const G_for_the_ask: u32 = 6278;
}


/// The pool of lines for a day weighed against an activity, or None.
pub fn for_the_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_repaired = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_said = V::Undef;
    'l2: for x1 in rt::iter(&V::tuple(vec![v_clean.clone(), v_repaired.clone()]))? {
        v_line = x1;
        v_said = rt::str(&{ let o3 = v_line.clone(); if rt::truthy(&o3) { o3 } else { rt::k(K + 0 /*  */).clone() } });
        if !rt::truthy(&v_said) {
            continue 'l2;
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_A_DAY_WEIGHED), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_DAY_ASKED), "search", &[rt::strip(&v_said)?], &[])?)) {
            return Ok(if rt::truthy(&rt::method(&rt::g(n::G_A_COLD_DAY), "search", &[v_said.clone()], &[])?) { rt::g(n::G_TOO_COLD) } else { rt::g(n::G_TOO_HOT) });
        }
    }
    return Ok(V::None);
}
static SIG_for_the_ask: rt::Sig = rt::Sig { name: "for_the_ask", params: &["clean", "repaired"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_A_DAY_WEIGHED, rt::pattern(rt::k(K + 1), &V::Int(2))?);
    rt::gset(n::G_A_DAY_ASKED, rt::pattern(rt::k(K + 2), &V::Int(2))?);
    rt::gset(n::G_TOO_HOT, rt::k(K + 3).clone());
    rt::gset(n::G_TOO_COLD, rt::k(K + 4).clone());
    rt::gset(n::G_A_COLD_DAY, rt::pattern(rt::k(K + 5), &V::Int(2))?);
    rt::gset(n::G_POOLS, V::tuple(vec![rt::g_checked(n::G_TOO_HOT, "TOO_HOT")?, rt::g_checked(n::G_TOO_COLD, "TOO_COLD")?]));
    rt::gset(n::G_for_the_ask, rt::def(&SIG_for_the_ask, vec![V::Undef, V::None], self::for_the_ask));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
