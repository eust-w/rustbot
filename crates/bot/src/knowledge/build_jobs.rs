//! Generated from `bot/knowledge/build_jobs.py` by tools/py2rs.py.
//!
//! A thing being put up: how long it takes, and what it needs.
//!
//! The answers lane owns this domain. Two questions come before anybody builds a shed, a
//! playhouse or a flat-pack wardrobe - how long will it take, and what will we need - and the
//! bot answered neither: with a shed on order, "how long does one take to put up" and "what
//! tools will we need" were both search hedges (report 137542), while a repair has its own
//! clock ("how long to fix a dishwasher") and a shelf its own fixings.
//!
//! Why its own domain: a job being put up is not a fault and not a coat of something. The
//! treating, repairing and lifespan rows all key the same nouns (shed, deck, fence panel) with
//! the same ask ("how long"), so a table of figures sitting among them is read against the
//! wrong question. Here the job is the subject and the ask picks which half of the card is
//! owed, so one table answers a shed, a bike store, a gazebo and a chest of drawers, and a new
//! job is one line of data rather than a new row.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 137;
const K: u32 = 11319;

/// Where this module keeps its names.
pub mod n {
    pub const G__entry: u32 = 11358;
    pub const G_ANSWERS: u32 = 11359;
    pub const G__BUILD_JOBS: u32 = 11360;
    pub const G__A_TIME_ASK: u32 = 11361;
    pub const G__A_TOOLS_ASK: u32 = 11362;
    pub const G__NOT_A_BUILD: u32 = 11363;
    pub const G__a_build_job: u32 = 11364;
    pub const G__opens_with: u32 = 11365;
    pub const G__a_job_being_put_up: u32 = 11366;
    pub const G_ENTRIES: u32 = 11367;
}


/// How long the job takes, or what it needs, for the job the line names.
pub fn _a_build_job(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_words = V::Undef;
    let mut v_job = V::Undef;
    let mut v_names = V::Undef;
    let mut v_time = V::Undef;
    let mut v_tools = V::Undef;
    let mut v_caveat = V::Undef;
    let mut v_wants_time = V::Undef;
    let mut v_wants_tools = V::Undef;
    let mut v_chosen = V::Undef;
    let mut v_spare = V::Undef;
    let mut v_last = V::Undef;
    v_line = rt::lower(&{ let o2 = rt::get(&v_reading, rt::k(K + 2 /* clean */))?; if rt::truthy(&o2) { o2 } else { { let o1 = rt::get(&v_reading, rt::k(K + 1 /* text */))?; if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } } } })?;
    v_words = rt::b(B::set, &[{ let o3 = rt::get(&v_reading, rt::k(K + 4 /* words */))?; if rt::truthy(&o3) { o3 } else { rt::k(K + 3).clone() } }], &[])?;
    v_job = V::None;
    'l5: for x4 in rt::iter(&rt::g(n::G__BUILD_JOBS))? {
        let w6 = x4;
        let u6 = rt::unpack(&w6, 4)?;
        v_names = u6[0].clone();
        v_time = u6[1].clone();
        v_tools = u6[2].clone();
        v_caveat = u6[3].clone();
        if { let mut r7 = false;
        'g7: for x8 in rt::iter(&v_names)? {
        let v_name = x8;
        if (rt::contains(&v_words, &v_name)? || rt::contains(&v_line, &v_name)?) { r7 = true; break 'g7; }
        }
r7 } {
            v_job = V::tuple(vec![v_time.clone(), v_tools.clone(), v_caveat.clone()]);
            break 'l5;
        }
    }
    if rt::is_none(&v_job) {
        return Ok(V::None);
    }
    let w9 = v_job.clone();
    let u9 = rt::unpack(&w9, 3)?;
    v_time = u9[0].clone();
    v_tools = u9[1].clone();
    v_caveat = u9[2].clone();
    v_wants_time = V::Bool({ let mut r10 = false;
    'g10: for x11 in rt::iter(&rt::g(n::G__A_TIME_ASK))? {
    let v_ask = x11;
    if rt::contains(&v_line, &v_ask)? { r10 = true; break 'g10; }
    }
r10 });
    v_wants_tools = V::Bool({ let mut r12 = false;
    'g12: for x13 in rt::iter(&rt::g(n::G__A_TOOLS_ASK))? {
    let v_ask = x13;
    if rt::contains(&v_line, &v_ask)? { r12 = true; break 'g12; }
    }
r12 });
    let w14 = if (rt::truthy(&v_wants_tools) && !rt::truthy(&v_wants_time)) { V::tuple(vec![v_tools.clone(), v_time.clone()]) } else { V::tuple(vec![v_time.clone(), v_tools.clone()]) };
    let u14 = rt::unpack(&w14, 2)?;
    v_chosen = u14[0].clone();
    v_spare = u14[1].clone();
    v_last = rt::lower(&rt::str(&{ let o15 = rt::get(&{ let o17 = v_memory.clone(); if rt::truthy(&o17) { o17 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* last_answer */))?; if rt::truthy(&o15) { o15 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if (rt::truthy(&v_last) && rt::contains(&v_last, &rt::lower(&self::_opens_with(&[v_chosen.clone()])?)?)?) {
        if rt::contains(&v_last, &rt::lower(&self::_opens_with(&[v_spare.clone()])?)?)? {
            return Ok(V::None);
        }
        v_chosen = v_spare.clone();
    }
    return Ok(rt::rem(rt::k(K + 6 /* %s %s */), &V::tuple(vec![v_chosen.clone(), v_caveat.clone()]))?);
}
static SIG__a_build_job: rt::Sig = rt::Sig { name: "_a_build_job", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// The first clause of a card sentence, which is what says the same thing twice.
pub fn _opens_with(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    return Ok(rt::strip(&rt::index(&rt::method(&rt::index(&rt::method(&v_sentence, "split", &[rt::k(K + 7 /* , */).clone()], &[])?, &V::Int(0))?, "split", &[rt::k(K + 8 /*  -  */).clone()], &[])?, &V::Int(0))?)?);
}
static SIG__opens_with: rt::Sig = rt::Sig { name: "_opens_with", params: &["sentence"], positional: 1, vararg: false, kwarg: false };

/// True for a line about putting a thing up: it names a job and asks how long or what with.
pub fn _a_job_being_put_up(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::join(rt::k(K + 9 /*   */), { let mut l18: Vec<V> = Vec::new();
    for x19 in rt::iter(&{ let o20 = rt::get(&{ let o22 = v_understood.clone(); if rt::truthy(&o22) { o22 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* words */))?; if rt::truthy(&o20) { o20 } else { rt::k(K + 3).clone() } })? {
    let v_one = x19;
    l18.push(rt::str(&v_one));
    }
l18 })?)?;
    if !rt::truthy(&v_text) {
        v_text = rt::lower(&rt::str(&{ let o26 = rt::get(&{ let o28 = v_understood.clone(); if rt::truthy(&o28) { o28 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o26) { o26 } else { { let o23 = rt::get(&{ let o25 = v_understood.clone(); if rt::truthy(&o25) { o25 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* text */))?; if rt::truthy(&o23) { o23 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    }
    if { let mut r29 = false;
    'g29: for x30 in rt::iter(&rt::g(n::G__NOT_A_BUILD))? {
    let v_stop = x30;
    if rt::contains(&v_text, &v_stop)? { r29 = true; break 'g29; }
    }
r29 } {
        return Ok(V::Bool(false));
    }
    if !{ let mut r31 = false;
    'g31: for x32 in rt::iter(&rt::add(&rt::g(n::G__A_TIME_ASK), &rt::g(n::G__A_TOOLS_ASK))?)? {
    let v_ask = x32;
    if rt::contains(&v_text, &v_ask)? { r31 = true; break 'g31; }
    }
r31 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r33 = false;
    'g33: for x34 in rt::iter(&rt::g(n::G__BUILD_JOBS))? {
    let u35 = rt::unpack(&x34, 4)?;
    let v_names = u35[0].clone();
    let v__t = u35[1].clone();
    let v__l = u35[2].clone();
    let v__c = u35[3].clone();
    for x36 in rt::iter(&v_names)? {
    let v_name = x36;
    if rt::contains(&v_text, &v_name)? { r33 = true; break 'g33; }
    }
    }
r33 }));
}
static SIG__a_job_being_put_up: rt::Sig = rt::Sig { name: "_a_job_being_put_up", params: &["understood"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G__entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 10).clone());
    rt::gset(n::G__BUILD_JOBS, rt::k(K + 11).clone());
    rt::gset(n::G__A_TIME_ASK, rt::k(K + 12).clone());
    rt::gset(n::G__A_TOOLS_ASK, rt::k(K + 13).clone());
    rt::gset(n::G__NOT_A_BUILD, rt::k(K + 14).clone());
    rt::gset(n::G__a_build_job, rt::def(&SIG__a_build_job, vec![], self::_a_build_job));
    rt::gset(n::G__opens_with, rt::def(&SIG__opens_with, vec![], self::_opens_with));
    rt::gset(n::G__a_job_being_put_up, rt::def(&SIG__a_job_being_put_up, vec![], self::_a_job_being_put_up));
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 15 /* a-job-being-put-up */).clone(), V::tuple(vec![V::tuple({ let mut l37: Vec<V> = Vec::new();
    for x38 in rt::iter(&rt::g_checked(n::G__BUILD_JOBS, "_BUILD_JOBS")?)? {
    let u39 = rt::unpack(&x38, 4)?;
    let v_names = u39[0].clone();
    let v__time = u39[1].clone();
    let v__tools = u39[2].clone();
    let v__caveat = u39[3].clone();
    for x40 in rt::iter(&v_names)? {
    let v_name = x40;
    l37.push(v_name.clone());
    }
    }
l37 }), rt::add(&rt::g_checked(n::G__A_TIME_ASK, "_A_TIME_ASK")?, &rt::g_checked(n::G__A_TOOLS_ASK, "_A_TOOLS_ASK")?)?]), rt::g(n::G__a_build_job), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_job_being_put_up), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
