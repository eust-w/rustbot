//! Generated from `bot/compose/unseen.py` by tools/py2rs.py.
//!
//! Being around people and not being seen by them.
//!
//! "i feel like nobody cares", "nobody ever asks how i am", "i feel invisible at work" - the person
//! is not saying how they feel about a thing, a plan or a fact, so none of the modules that answer
//! those lines wants it, and what was left was the stock nod ("Got it. Is there anything you'd like
//! a hand with?", "I'm listening - say more if it helps"), which answers nothing at all to somebody
//! saying they are lonely in a room full of people.
//!
//! One reading, one pool: what a friend says to that is that it is a lonely way to feel, and then
//! one question. No advice - a weekly club is not the answer to "nobody at home asks how i am" -
//! and never the line said back.
//!
//! The shapes are the verb people use for the thing they are missing, with the person as its
//! object: nobody *listens to me*, no one *asks how i am*, nobody *is on my side*. A verb with a
//! thing after it is not this ("nobody cares about the bins", "nobody asked for a receipt"), which
//! is why the object is part of every shape rather than a word list alone.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 114;
const K: u32 = 8882;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 9924;
    pub const G__SEEN: u32 = 9925;
    pub const G__NOT_SEEN: u32 = 9926;
    pub const G_OTHER: u32 = 9927;
    pub const G_NOT_ME: u32 = 9928;
    pub const G_PROFESSIONAL: u32 = 9929;
    pub const G_RISK: u32 = 9930;
    pub const G_DENIED: u32 = 9931;
    pub const G_BARE_VERB: u32 = 9932;
    pub const G_THE_PERSON: u32 = 9933;
    pub const G_IGNORED_BY: u32 = 9934;
    pub const G_PEOPLE: u32 = 9935;
    pub const G_ME: u32 = 9936;
    pub const G_NAMED_PEOPLE: u32 = 9937;
    pub const G_NAMED_REGARD: u32 = 9938;
    pub const G_NAMED_OVER: u32 = 9939;
    pub const G_NAMED_TOLD: u32 = 9940;
    pub const G_NAMED: u32 = 9941;
    pub const G_LINES: u32 = 9942;
    pub const G_reads: u32 = 9943;
}


/// True when the line is about not being seen by the people around them.
pub fn reads(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_named = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_by = V::Undef;
    v_text = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1 = v_clean.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_text) || rt::truthy(&rt::method(&rt::g(n::G_RISK), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    v_named = V::Bool((rt::truthy(&rt::method(&rt::g(n::G_NAMED), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_NAMED_OVER), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_NAMED_TOLD), "search", &[v_text.clone()], &[])?)));
    if (!rt::truthy(&v_named) && !rt::truthy(&rt::method(&rt::g(n::G_ME), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_DENIED), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&v_named) {
        return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_PROFESSIONAL), "search", &[v_text.clone()], &[])?)));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_NOT_ME), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_OTHER), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_PROFESSIONAL), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    v_bare = rt::method(&rt::g(n::G_BARE_VERB), "search", &[v_text.clone()], &[])?;
    if (rt::truthy(&v_bare) && !rt::truthy(&rt::method(&rt::g(n::G_THE_PERSON), "match", &[rt::method(&v_bare, "group", &[rt::k(K + 2 /* tail */).clone()], &[])?], &[])?)) {
        return Ok(V::Bool(false));
    }
    v_by = rt::method(&rt::g(n::G_IGNORED_BY), "search", &[v_text.clone()], &[])?;
    if (rt::truthy(&v_by) && !rt::contains(&rt::g(n::G_PEOPLE), &rt::method(&v_by, "group", &[V::Int(1)], &[])?)?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG_reads: rt::Sig = rt::Sig { name: "reads", params: &["clean"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G__SEEN, rt::k(K + 3).clone());
    rt::gset(n::G__NOT_SEEN, rt::k(K + 4).clone());
    rt::gset(n::G_OTHER, rt::pattern(rt::k(K + 5), &V::Int(0))?);
    rt::gset(n::G_NOT_ME, rt::pattern(rt::k(K + 6), &V::Int(0))?);
    rt::gset(n::G_PROFESSIONAL, rt::pattern(rt::k(K + 7), &V::Int(0))?);
    rt::gset(n::G_RISK, rt::pattern(rt::k(K + 8), &V::Int(0))?);
    rt::gset(n::G_DENIED, rt::pattern(&rt::add(&rt::add(rt::k(K + 9), &rt::g_checked(n::G__NOT_SEEN, "_NOT_SEEN")?)?, rt::k(K + 10))?, &V::Int(0))?);
    rt::gset(n::G_BARE_VERB, rt::pattern(rt::k(K + 11), &V::Int(0))?);
    rt::gset(n::G_THE_PERSON, rt::pattern(rt::k(K + 12), &V::Int(0))?);
    rt::gset(n::G_IGNORED_BY, rt::pattern(rt::k(K + 13), &V::Int(0))?);
    rt::gset(n::G_PEOPLE, rt::b(B::frozenset, &[rt::k(K + 14).clone()], &[])?);
    rt::gset(n::G_ME, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 15), &rt::g_checked(n::G__SEEN, "_SEEN")?)?, rt::k(K + 16))?, &rt::g_checked(n::G__NOT_SEEN, "_NOT_SEEN")?)?, rt::k(K + 17 /* \\b|\\b(?:feel|feels|felt|feeling)\\s+(?:like\\s+)? */))?, &rt::g_checked(n::G__NOT_SEEN, "_NOT_SEEN")?)?, rt::k(K + 18 /* \\b */))?, &V::Int(0))?);
    rt::gset(n::G_NAMED_PEOPLE, rt::k(K + 19).clone());
    rt::gset(n::G_NAMED_REGARD, rt::k(K + 20).clone());
    rt::gset(n::G_NAMED_OVER, rt::pattern(rt::k(K + 21 /* \\b(?:want|love|need|miss|fancy)\\s+me\\s+(?:back|any\\s?more)\\b */), &V::Int(0))?);
    rt::gset(n::G_NAMED_TOLD, rt::pattern(rt::k(K + 22), &V::Int(0))?);
    rt::gset(n::G_NAMED, rt::pattern(&rt::method(rt::k(K + 23), "format", &[], &[("people", rt::g_checked(n::G_NAMED_PEOPLE, "NAMED_PEOPLE")?), ("regard", rt::g_checked(n::G_NAMED_REGARD, "NAMED_REGARD")?)])?, &V::Int(0))?);
    rt::gset(n::G_LINES, rt::k(K + 24).clone());
    rt::gset(n::G_reads, rt::def(&SIG_reads, vec![], self::reads));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
