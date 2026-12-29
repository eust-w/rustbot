//! Generated from `bot/compose/handoff.py` by tools/py2rs.py.
//!
//! A line that says something is coming and has not said it yet: "one more thing", "quick one".
//!
//! These lines carry no subject of their own. Nothing has been asked, so there is nothing to answer,
//! and nothing to search for either - main answered "one more thing" with a knowledge entry about
//! studying ("Test yourself instead of rereading") because "one" and "thing" are words in the base,
//! and "another thing" with "Another thing — I'll remember that.", which files away a line that has
//! said nothing at all. A friend says go on. Anything more is invented: the person has not said what
//! the thing is.
//!
//! So the whole line has to be the hand-off and nothing else. "quick one, how do i descale a
//! kettle" names the thing after the comma and keeps whatever answers it, and a hand-off with a
//! subject ("one more thing about the boiler") has something in it to go on with.
//!
//! Read by the arbiter as well as by the composer: the line has no words to match, so the module
//! that answered last would otherwise keep the turn and reply to its own last answer. The composer
//! says it read this line, and the arbiter asks that before the never-repeat rule (README.md,
//! "Interface").

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 38;
const K: u32 = 4878;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 6611;
    pub const G_pick: u32 = 6612;
    pub const G__FRONT: u32 = 6613;
    pub const G_BACK: u32 = 6614;
    pub const G__CORE: u32 = 6615;
    pub const G_HANDOFF: u32 = 6616;
    pub const G_ABOUT: u32 = 6617;
    pub const G__POINTS_AT_NOTHING: u32 = 6618;
    pub const G__NOT_A_SUBJECT: u32 = 6619;
    pub const G_ABOUT_THE_THING: u32 = 6620;
    pub const G_reads_as_handoff_about_a_thing: u32 = 6621;
    pub const G__NAMES_A_QUESTION: u32 = 6622;
    pub const G_ASK_AWAY: u32 = 6623;
    pub const G_GO_ON: u32 = 6624;
    pub const G_reads_as_handoff: u32 = 6625;
    pub const G_takes_as_it_comes: u32 = 6626;
    pub const G_reply_for: u32 = 6627;
}


/// The subject a hand-off names ("one more thing about the boiler"), or None.
pub fn reads_as_handoff_about_a_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_clean = V::Undef;
    let mut v_found = V::Undef;
    let mut v_thing = V::Undef;
    v_clean = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    v_found = rt::method(&rt::g(n::G_ABOUT), "match", &[v_clean.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    v_thing = rt::method(&rt::method(&v_found, "group", &[rt::k(K + 2 /* thing */).clone()], &[])?, "strip", &[rt::k(K + 3 /*  ,.?!:- */).clone()], &[])?;
    if (!rt::truthy(&v_thing) || rt::contains(&rt::g(n::G__POINTS_AT_NOTHING), &rt::index(&rt::split(&v_thing)?, &V::Int(0))?)?) {
        return Ok(V::None);
    }
    if (rt::contains(&rt::g(n::G__POINTS_AT_NOTHING), &v_thing)? || rt::contains(&rt::g(n::G__NOT_A_SUBJECT), &rt::index(&rt::split(&v_thing)?, &V::Int(0))?)?) {
        return Ok(V::None);
    }
    return Ok(v_thing.clone());
}
static SIG_reads_as_handoff_about_a_thing: rt::Sig = rt::Sig { name: "reads_as_handoff_about_a_thing", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Is the whole line a hand-off with nothing said after it?
pub fn reads_as_handoff(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_HANDOFF), "match", &[rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o2 = v_text.clone(); if rt::truthy(&o2) { o2 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?], &[])?)));
}
static SIG_reads_as_handoff: rt::Sig = rt::Sig { name: "reads_as_handoff", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Read by the arbiter: a hand-off has no words to match, so this module answers it.
///
/// It says yes to every bare hand-off and no to every line that goes on to say something, and it
/// says yes to a hand-off that names its subject, which the composer answers by taking it.
pub fn takes_as_it_comes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    return Ok({ let o3 = self::reads_as_handoff(&[v_text.clone()])?; if rt::truthy(&o3) { o3 } else { V::Bool(rt::truthy(&self::reads_as_handoff_about_a_thing(&[v_text.clone()])?)) } });
}
static SIG_takes_as_it_comes: rt::Sig = rt::Sig { name: "takes_as_it_comes", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The reply to a hand-off, or None when the line says something after it.
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_lines = V::Undef;
    v_clean = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o4 = v_text.clone(); if rt::truthy(&o4) { o4 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    v_thing = self::reads_as_handoff_about_a_thing(&[v_clean.clone()])?;
    if rt::truthy(&v_thing) {
        v_lines = V::tuple({ let mut l5: Vec<V> = Vec::new();
        for x6 in rt::iter(&rt::g(n::G_ABOUT_THE_THING))? {
        let v_line = x6;
        l5.push(rt::method(&v_line, "format", &[], &[("thing", v_thing.clone()), ("Thing", rt::add(&rt::method(&rt::index(&v_thing, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_thing, &V::Int(1), &V::None, &V::None)?)?)])?);
        }
l5 });
        return Ok(crate::compose::pick(&[v_lines.clone(), v_memory.clone(), v_clean.clone()])?);
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_HANDOFF), "match", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    return Ok(crate::compose::pick(&[if rt::truthy(&rt::method(&rt::g(n::G__NAMES_A_QUESTION), "search", &[v_clean.clone()], &[])?) { rt::g(n::G_ASK_AWAY) } else { rt::g(n::G_GO_ON) }, v_memory.clone(), v_clean.clone()])?);
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G__FRONT, rt::k(K + 4).clone());
    rt::gset(n::G_BACK, rt::k(K + 5).clone());
    rt::gset(n::G__CORE, rt::k(K + 6).clone());
    rt::gset(n::G_HANDOFF, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 7 /* ^ */), &rt::g_checked(n::G__FRONT, "_FRONT")?)?, rt::k(K + 8 /* (?: */))?, &rt::g_checked(n::G__CORE, "_CORE")?)?, rt::k(K + 9 /* ) */))?, &rt::g_checked(n::G_BACK, "BACK")?)?, rt::k(K + 10 /* [\\s.?!,]*$ */))?, &V::Int(2))?);
    rt::gset(n::G_ABOUT, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 7 /* ^ */), &rt::g_checked(n::G__FRONT, "_FRONT")?)?, rt::k(K + 8 /* (?: */))?, &rt::g_checked(n::G__CORE, "_CORE")?)?, rt::k(K + 9 /* ) */))?, &rt::g_checked(n::G_BACK, "BACK")?)?, rt::k(K + 11))?, &V::Int(2))?);
    rt::gset(n::G__POINTS_AT_NOTHING, rt::b(B::frozenset, &[rt::k(K + 12).clone()], &[])?);
    rt::gset(n::G__NOT_A_SUBJECT, rt::b(B::frozenset, &[rt::k(K + 13).clone()], &[])?);
    rt::gset(n::G_ABOUT_THE_THING, rt::k(K + 14).clone());
    rt::gset(n::G_reads_as_handoff_about_a_thing, rt::def(&SIG_reads_as_handoff_about_a_thing, vec![], self::reads_as_handoff_about_a_thing));
    rt::gset(n::G__NAMES_A_QUESTION, rt::pattern(rt::k(K + 15 /* \\b(?:question|questions|q|qs|ask|asks|query|queries)\\b */), &V::Int(2))?);
    rt::gset(n::G_ASK_AWAY, rt::k(K + 16).clone());
    rt::gset(n::G_GO_ON, rt::k(K + 17).clone());
    rt::gset(n::G_reads_as_handoff, rt::def(&SIG_reads_as_handoff, vec![], self::reads_as_handoff));
    rt::gset(n::G_takes_as_it_comes, rt::def(&SIG_takes_as_it_comes, vec![], self::takes_as_it_comes));
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![], self::reply_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
