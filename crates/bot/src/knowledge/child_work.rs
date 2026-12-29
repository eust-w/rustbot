//! Generated from `bot/knowledge/child_work.py` by tools/py2rs.py.
//!
//! Child work: a young person's job, and the hours it is allowed.
//!
//! Keyed by the person's age and what they are asking about it - the hours, the pay, the permit, the
//! list of jobs, whether a pub is allowed - because the answer is law rather than advice, and every
//! way of asking about it needs the same figures.
//!
//! It is a domain of its own rather than more rows on the end of work.py: `ANSWERS` says the topic is
//! work's, so a follow-up in a work chat is answered by it, and `bot/knowledge/answers.py` finds it
//! the same way it finds every other domain. Nothing has to be added to a shared file to keep rows
//! here, which is what lets two changes to the knowledge base be merged in either order.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 142;
const K: u32 = 12230;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 11559;
    pub const G_lexicon: u32 = 11560;
    pub const G_entry: u32 = 11561;
    pub const G_CHILD_WORK_WORDS: u32 = 11562;
    pub const G_CHILD_WORK_CHILD: u32 = 11563;
    pub const G_CHILD_WORK_ASK: u32 = 11564;
    pub const G_CHILD_WORK_ABROAD: u32 = 11565;
    pub const G_CHILD_WORK_GET: u32 = 11566;
    pub const G_CHILD_WORK_PUB: u32 = 11567;
    pub const G_CHILD_WORK_OLDER: u32 = 11568;
    pub const G_CHILD_WORK_HOLIDAY: u32 = 11569;
    pub const G_CHILD_WORK_HOURS_ASK: u32 = 11570;
    pub const G_CHILD_WORK_TIME_ASK: u32 = 11571;
    pub const G_CHILD_WORK_TOO_YOUNG: u32 = 11572;
    pub const G_CHILD_WORK_JOBS_ASK: u32 = 11573;
    pub const G_CHILD_WORK_PAY_ASK: u32 = 11574;
    pub const G_CHILD_WORK_PERMIT_ASK: u32 = 11575;
    pub const G_CHILD_WORK_AGE_ASK: u32 = 11576;
    pub const G_CHILD_WORK_HOURS: u32 = 11577;
    pub const G_CHILD_WORK_OLDER_REPLY: u32 = 11578;
    pub const G_CHILD_WORK_HOLIDAY_REPLY: u32 = 11579;
    pub const G_CHILD_WORK_JOBS: u32 = 11580;
    pub const G_CHILD_WORK_TIME: u32 = 11581;
    pub const G_CHILD_WORK_TOO_YOUNG_REPLY: u32 = 11582;
    pub const G_CHILD_WORK_AGE: u32 = 11583;
    pub const G_CHILD_WORK_PAY: u32 = 11584;
    pub const G_CHILD_WORK_ABROAD_REPLY: u32 = 11585;
    pub const G_CHILD_WORK_PUB_REPLY: u32 = 11586;
    pub const G_CHILD_WORK_PERMIT: u32 = 11587;
    pub const G__child_work: u32 = 11588;
    pub const G_CHILD_WORK_NOT_AN_AGE: u32 = 11589;
    pub const G__a_number_is_an_age: u32 = 11590;
    pub const G_ANSWERS: u32 = 11591;
    pub const G_ENTRIES: u32 = 11592;
}


/// The hours, the jobs, the pay or the permit, whichever the line asks for.
pub fn _child_work(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o4 = rt::get(&{ let o6 = v_understood.clone(); if rt::truthy(&o6) { o6 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o4) { o4 } else { { let o1 = rt::get(&{ let o3 = v_understood.clone(); if rt::truthy(&o3) { o3 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* text */))?; if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    if rt::truthy(&rt::method(&rt::g(n::G_CHILD_WORK_GET), "search", &[v_said.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_CHILD_WORK_PUB), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::g(n::G_CHILD_WORK_PUB_REPLY));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_CHILD_WORK_OLDER), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::g(n::G_CHILD_WORK_OLDER_REPLY));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_CHILD_WORK_ABROAD), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::g(n::G_CHILD_WORK_ABROAD_REPLY));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_CHILD_WORK_TOO_YOUNG), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::g(n::G_CHILD_WORK_TOO_YOUNG_REPLY));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_CHILD_WORK_PERMIT_ASK), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::g(n::G_CHILD_WORK_PERMIT));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_CHILD_WORK_JOBS_ASK), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::g(n::G_CHILD_WORK_JOBS));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_CHILD_WORK_PAY_ASK), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::g(n::G_CHILD_WORK_PAY));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_CHILD_WORK_HOLIDAY), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::g(n::G_CHILD_WORK_HOLIDAY_REPLY));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_CHILD_WORK_TIME_ASK), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::g(n::G_CHILD_WORK_TIME));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_CHILD_WORK_HOURS_ASK), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::g(n::G_CHILD_WORK_HOURS));
    }
    return Ok(rt::g(n::G_CHILD_WORK_AGE));
}
static SIG__child_work: rt::Sig = rt::Sig { name: "_child_work", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _a_number_is_an_age(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o10 = rt::get(&{ let o12 = v_understood.clone(); if rt::truthy(&o12) { o12 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o10) { o10 } else { { let o7 = rt::get(&{ let o9 = v_understood.clone(); if rt::truthy(&o9) { o9 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* text */))?; if rt::truthy(&o7) { o7 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_CHILD_WORK_NOT_AN_AGE), "search", &[v_said.clone()], &[])?)));
}
static SIG__a_number_is_an_age: rt::Sig = rt::Sig { name: "_a_number_is_an_age", params: &["understood"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_lexicon, rt::import_from(crate::understanding::ID, "lexicon")?);
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_CHILD_WORK_WORDS, rt::k(K + 3).clone());
    rt::gset(n::G_CHILD_WORK_CHILD, rt::k(K + 4).clone());
    rt::gset(n::G_CHILD_WORK_ASK, rt::k(K + 5).clone());
    rt::gset(n::G_CHILD_WORK_ABROAD, rt::pattern(rt::k(K + 6), &V::Int(0))?);
    rt::gset(n::G_CHILD_WORK_GET, rt::pattern(rt::k(K + 7), &V::Int(0))?);
    rt::gset(n::G_CHILD_WORK_PUB, rt::pattern(rt::k(K + 8), &V::Int(0))?);
    rt::gset(n::G_CHILD_WORK_OLDER, rt::pattern(rt::k(K + 9), &V::Int(0))?);
    rt::gset(n::G_CHILD_WORK_HOLIDAY, rt::pattern(rt::k(K + 10), &V::Int(0))?);
    rt::gset(n::G_CHILD_WORK_HOURS_ASK, rt::pattern(rt::k(K + 11), &V::Int(0))?);
    rt::gset(n::G_CHILD_WORK_TIME_ASK, rt::pattern(rt::k(K + 12), &V::Int(0))?);
    rt::gset(n::G_CHILD_WORK_TOO_YOUNG, rt::pattern(rt::k(K + 13), &V::Int(0))?);
    rt::gset(n::G_CHILD_WORK_JOBS_ASK, rt::pattern(rt::k(K + 14), &V::Int(0))?);
    rt::gset(n::G_CHILD_WORK_PAY_ASK, rt::pattern(rt::k(K + 15), &V::Int(0))?);
    rt::gset(n::G_CHILD_WORK_PERMIT_ASK, rt::pattern(rt::k(K + 16), &V::Int(0))?);
    rt::gset(n::G_CHILD_WORK_AGE_ASK, rt::pattern(rt::k(K + 17), &V::Int(0))?);
    rt::gset(n::G_CHILD_WORK_HOURS, rt::k(K + 18).clone());
    rt::gset(n::G_CHILD_WORK_OLDER_REPLY, rt::k(K + 19).clone());
    rt::gset(n::G_CHILD_WORK_HOLIDAY_REPLY, rt::k(K + 20).clone());
    rt::gset(n::G_CHILD_WORK_JOBS, rt::k(K + 21).clone());
    rt::gset(n::G_CHILD_WORK_TIME, rt::k(K + 22).clone());
    rt::gset(n::G_CHILD_WORK_TOO_YOUNG_REPLY, rt::k(K + 23).clone());
    rt::gset(n::G_CHILD_WORK_AGE, rt::k(K + 24).clone());
    rt::gset(n::G_CHILD_WORK_PAY, rt::k(K + 25).clone());
    rt::gset(n::G_CHILD_WORK_ABROAD_REPLY, rt::k(K + 26).clone());
    rt::gset(n::G_CHILD_WORK_PUB_REPLY, rt::k(K + 27).clone());
    rt::gset(n::G_CHILD_WORK_PERMIT, rt::k(K + 28).clone());
    rt::gset(n::G__child_work, rt::def(&SIG__child_work, vec![], self::_child_work));
    rt::gset(n::G_CHILD_WORK_NOT_AN_AGE, rt::pattern(rt::k(K + 29), &V::Int(0))?);
    rt::gset(n::G__a_number_is_an_age, rt::def(&SIG__a_number_is_an_age, vec![], self::_a_number_is_an_age));
    rt::gset(n::G_ANSWERS, rt::k(K + 30).clone());
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 31 /* a-child-with-a-job */).clone(), V::tuple(vec![rt::g_checked(n::G_CHILD_WORK_WORDS, "CHILD_WORK_WORDS")?, rt::g_checked(n::G_CHILD_WORK_CHILD, "CHILD_WORK_CHILD")?]), rt::g(n::G__child_work), rt::k(K + 32).clone(), V::Int(2), rt::g_checked(n::G_CHILD_WORK_ASK, "CHILD_WORK_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_number_is_an_age), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
