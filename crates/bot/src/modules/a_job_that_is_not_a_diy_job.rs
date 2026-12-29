//! Generated from `bot/modules/a_job_that_is_not_a_diy_job.py` by tools/py2rs.py.
//!
//! A job nobody should try first is answered with the trade that does it, and the reason.
//!
//! "how do i repoint a chimney", "can i rewire the fuse box myself" and "can i take out a chimney
//! breast myself" name a job the bot holds no card for, so they fell to the hedge - "that's beyond
//! what I know well, sorry. Searching for it will turn up better sources" - which is true of every
//! line and hands a person a ladder. `STYLE.md` asks for the part that can be known and then where
//! the rest lives: for these jobs the trade is not a matter of taste, and neither is the reason.
//!
//! The reading is a job from the table below plus the line saying it is the person's own hands on it
//! ("how do i ...", "can i ... myself", "on my own"), so it is a shape and not a list of wordings.
//! Two general rules, both tested:
//!
//! * **A hazard word in front of its own noun names the job**; standing alone it is a report. "fix a
//!   leaking skylight" is a plan for a roofer, "the water is leaking through the skylight" is
//!   happening now and keeps the answer it already has.
//! * **A line that hires, prices or books somebody stands down**, because the reader for that names
//!   a directory of people near you rather than the trade as such.
//!
//! Nothing here is a fact about the world that could be wrong: the trade is the one that does that
//! kind of work, and the reason is why it is not a weekend's job. The priority sits above the
//! composer's intake form and hedge (-1000) and below every card, so a repair answer, a safety card
//! or a knowledge entry keeps its turn, and the fences are as much the point as the table.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 415;
const K: u32 = 66064;

/// Where this module keeps its names.
pub mod n {
    pub const G_random: u32 = 32276;
    pub const G_re: u32 = 32277;
    pub const G_last_bot: u32 = 32278;
    pub const G_PRIORITY: u32 = 32279;
    pub const G_NOT_A_JOB_TO_TRY: u32 = 32280;
    pub const G_TRY_IT_MYSELF: u32 = 32281;
    pub const G_SELF_WORDS: u32 = 32282;
    pub const G_NOT_TRYING_IT: u32 = 32283;
    pub const G_NOW_WORDS: u32 = 32284;
    pub const G_A_HAZARD_NAMING_THE_JOB: u32 = 32285;
    pub const G_NOT_A_TREE: u32 = 32286;
    pub const G_CARRIED_AND_UNPLUGGED: u32 = 32287;
    pub const G_THE_WIRING_ITSELF: u32 = 32288;
    pub const G_NOT_A_JOB_TO_TRY_POOL: u32 = 32289;
    pub const G_REGISTER_HINT: u32 = 32290;
    pub const G__has: u32 = 32291;
    pub const G__the_job: u32 = 32292;
    pub const G_respond: u32 = 32293;
}


/// True when one of the phrases is in the line as a whole word or phrase.
pub fn _has(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_phrases = a[1].clone();
    let mut v_phrase = V::Undef;
    'l2: for x1 in rt::iter(&v_phrases)? {
        v_phrase = x1;
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 0 /* (?<![a-z0-9]) */), &rt::b(B::re_escape, &[v_phrase.clone()], &[])?)?, rt::k(K + 1 /* (?![a-z0-9]) */))?, v_line.clone()], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__has: rt::Sig = rt::Sig { name: "_has", params: &["line", "phrases"], positional: 2, vararg: false, kwarg: false };

/// (who does it, why it is not a weekend's job) for the job this line names, or None.
pub fn _the_job(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_pattern = V::Undef;
    let mut v_who = V::Undef;
    let mut v_why = V::Undef;
    'l4: for x3 in rt::iter(&rt::g(n::G_NOT_A_JOB_TO_TRY))? {
        let w5 = x3;
        let u5 = rt::unpack(&w5, 3)?;
        v_pattern = u5[0].clone();
        v_who = u5[1].clone();
        v_why = u5[2].clone();
        if rt::truthy(&rt::method(&v_pattern, "search", &[v_said.clone()], &[])?) {
            return Ok(V::tuple(vec![v_who.clone(), v_why.clone()]));
        }
    }
    return Ok(V::None);
}
static SIG__the_job: rt::Sig = rt::Sig { name: "_the_job", params: &["said"], positional: 1, vararg: false, kwarg: false };

pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_job = V::Undef;
    let mut v_who = V::Undef;
    let mut v_why = V::Undef;
    let mut v_said_pool = V::Undef;
    let mut v_hint = V::Undef;
    let mut v_last = V::Undef;
    let mut v_fresh = V::Undef;
    v_said = rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o6 = v_text.clone(); if rt::truthy(&o6) { o6 } else { rt::k(K + 3 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    if (rt::truthy(&self::_has(&[v_said.clone(), rt::g(n::G_NOT_TRYING_IT)])?) || rt::truthy(&self::_has(&[rt::method(&rt::g(n::G_A_HAZARD_NAMING_THE_JOB), "sub", &[rt::k(K + 3 /*  */).clone(), v_said.clone()], &[])?, rt::g(n::G_NOW_WORDS)])?)) {
        return Ok(V::None);
    }
    if (!rt::truthy(&rt::method(&rt::g(n::G_TRY_IT_MYSELF), "search", &[v_said.clone()], &[])?) && !rt::truthy(&self::_has(&[v_said.clone(), rt::g(n::G_SELF_WORDS)])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_has(&[v_said.clone(), rt::g(n::G_NOT_A_TREE)])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&self::_has(&[v_said.clone(), rt::g(n::G_CARRIED_AND_UNPLUGGED)])?) && !rt::truthy(&self::_has(&[v_said.clone(), rt::g(n::G_THE_WIRING_ITSELF)])?)) {
        return Ok(V::None);
    }
    v_job = self::_the_job(&[v_said.clone()])?;
    if !rt::truthy(&v_job) {
        return Ok(V::None);
    }
    let w7 = v_job.clone();
    let u7 = rt::unpack(&w7, 2)?;
    v_who = u7[0].clone();
    v_why = u7[1].clone();
    v_said_pool = V::list({ let mut l8: Vec<V> = Vec::new();
    for x9 in rt::iter(&rt::g(n::G_NOT_A_JOB_TO_TRY_POOL))? {
    let v_line = x9;
    l8.push(rt::method(&v_line, "format", &[], &[("who", v_who.clone()), ("who_cap", rt::add(&rt::method(&rt::index(&v_who, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_who, &V::Int(1), &V::None, &V::None)?)?), ("why", v_why.clone())])?);
    }
l8 });
    v_hint = rt::get(&rt::g(n::G_REGISTER_HINT), &v_who)?;
    if rt::truthy(&v_hint) {
        v_said_pool = V::list({ let mut l10: Vec<V> = Vec::new();
        for x11 in rt::iter(&v_said_pool)? {
        let v_line = x11;
        l10.push(rt::method(rt::k(K + 2 /*   */), "join", &[V::tuple(vec![v_line.clone(), v_hint.clone()])], &[])?);
        }
l10 });
    }
    v_last = rt::strip(&rt::str(&{ let o12 = crate::memory::last_bot(&[v_memory.clone()])?; if rt::truthy(&o12) { o12 } else { rt::k(K + 3 /*  */).clone() } }))?;
    v_fresh = V::list({ let mut l13: Vec<V> = Vec::new();
    for x14 in rt::iter(&v_said_pool)? {
    let v_line = x14;
    if !!rt::eq(&v_line, &v_last) { continue; }
    l13.push(v_line.clone());
    }
l13 });
    return Ok(rt::b(B::random_choice, &[{ let o15 = v_fresh.clone(); if rt::truthy(&o15) { o15 } else { v_said_pool.clone() } }], &[])?);
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_last_bot, rt::import_from(crate::memory::ID, "last_bot")?);
    rt::gset(n::G_PRIORITY, V::Int(-999));
    rt::gset(n::G_NOT_A_JOB_TO_TRY, V::tuple(vec![V::tuple(vec![rt::pattern(rt::k(K + 4), &V::Int(0))?, rt::k(K + 5 /* a builder with a structural engineer */).clone(), rt::k(K + 6).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 7), &V::Int(0))?, rt::k(K + 8 /* a chimney sweep */).clone(), rt::k(K + 9).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 10), &V::Int(0))?, rt::k(K + 11 /* a Gas Safe registered engineer */).clone(), rt::k(K + 12).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 13), &V::Int(0))?, rt::k(K + 14 /* an electrician */).clone(), rt::k(K + 15).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 16), &V::Int(0))?, rt::k(K + 5 /* a builder with a structural engineer */).clone(), rt::k(K + 17).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 18), &V::Int(0))?, rt::k(K + 19 /* a tree surgeon */).clone(), rt::k(K + 20).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 21), &V::Int(0))?, rt::k(K + 22 /* a pest controller */).clone(), rt::k(K + 23).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 24), &V::Int(0))?, rt::k(K + 25 /* a licensed asbestos remover */).clone(), rt::k(K + 26).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 27), &V::Int(0))?, rt::k(K + 28 /* a plumber */).clone(), rt::k(K + 29).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 30), &V::Int(0))?, rt::k(K + 31 /* a roofer */).clone(), rt::k(K + 32).clone()])]));
    rt::gset(n::G_TRY_IT_MYSELF, rt::pattern(rt::k(K + 33), &V::Int(0))?);
    rt::gset(n::G_SELF_WORDS, rt::k(K + 34).clone());
    rt::gset(n::G_NOT_TRYING_IT, rt::k(K + 35).clone());
    rt::gset(n::G_NOW_WORDS, rt::k(K + 36).clone());
    rt::gset(n::G_A_HAZARD_NAMING_THE_JOB, rt::pattern(rt::k(K + 37), &V::Int(0))?);
    rt::gset(n::G_NOT_A_TREE, rt::k(K + 38).clone());
    rt::gset(n::G_CARRIED_AND_UNPLUGGED, rt::k(K + 39).clone());
    rt::gset(n::G_THE_WIRING_ITSELF, rt::k(K + 40).clone());
    rt::gset(n::G_NOT_A_JOB_TO_TRY_POOL, rt::k(K + 41).clone());
    rt::gset(n::G_REGISTER_HINT, rt::k(K + 42).clone());
    rt::gset(n::G__has, rt::def(&SIG__has, vec![], self::_has));
    rt::gset(n::G__the_job, rt::def(&SIG__the_job, vec![], self::_the_job));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![V::Undef, V::None], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
