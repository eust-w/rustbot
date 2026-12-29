//! Generated from `bot/compose/pleased.py` by tools/py2rs.py.
//!
//! A pleased remark is answered as pleasure, not as something to look up.
//!
//! "What a lovely day", "what a beautiful morning", "what a brilliant day" and "what a gorgeous day"
//! all reach the composer's search hedge on main - "A quick search online will get you a solid
//! answer" - and so do the short ones that carry the same feeling with no thing in them: "what a
//! relief", "what a result". Nothing about the weather is being asked and nothing needs looking up;
//! the person has said that something is good, and the reply a friend gives says so back in a few
//! words and gives them somewhere to go with it.
//!
//! The bad half of the same shape already reads well ("what a nightmare" gets "Ouch is right. Go
//! on.", "what a shame" gets "What happened, then?"), which is the whole reading this file needs: the
//! feeling is in the words "what a" and in whether the word after them is one of pleasure. The pool
//! that follows is the one thing the bot can honestly do with a good moment it cannot see - say it
//! sounds good and ask one light question about it - and the outside words (a day, a morning, a
//! window) get the pool that talks about being out in it, because that is what people say next.
//!
//! Two things are deliberately left alone. A thing that is not good however the adjective reads
//! ("what a fine mess", "a great shame") is a complaint, and it stands down here. And a remark that
//! names nothing of its own and has no adjective ("what a day") is already read as a rough one by
//! `bot/modules/chat.py`; if this file took it, a hard day would be congratulated.
//!
//! This is a last resort and it is written to be one: `bot/modules/greeting.py` asks it where the
//! other readers of a hedge are asked, and only a hedge is replaced.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 76;
const K: u32 = 6739;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 8283;
    pub const G_pick: u32 = 8284;
    pub const G_GOOD: u32 = 8285;
    pub const G_THING: u32 = 8286;
    pub const G_OUTSIDE: u32 = 8287;
    pub const G_NOT_GOOD: u32 = 8288;
    pub const G_WHAT_A: u32 = 8289;
    pub const G_RELIEF_LINE: u32 = 8290;
    pub const G_RESULT_LINE: u32 = 8291;
    pub const G_NEWS_LINE: u32 = 8292;
    pub const G_PLEASED: u32 = 8293;
    pub const G_OUT_IN_IT: u32 = 8294;
    pub const G_RELIEF: u32 = 8295;
    pub const G_NEWS: u32 = 8296;
    pub const G_RESULT: u32 = 8297;
    pub const G__thing: u32 = 8298;
    pub const G_answer_for: u32 = 8299;
}


pub fn _thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_match = a[0].clone();
    return Ok(rt::strip(&{ let o2 = rt::method(&v_match, "group", &[rt::k(K + 2 /* thing */).clone()], &[])?; if rt::truthy(&o2) { o2 } else { { let o1 = rt::method(&v_match, "group", &[rt::k(K + 1 /* thing2 */).clone()], &[])?; if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } } } })?);
}
static SIG__thing: rt::Sig = rt::Sig { name: "_thing", params: &["match"], positional: 1, vararg: false, kwarg: false };

pub fn answer_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_match = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_words = V::Undef;
    let mut v_pool = V::Undef;
    v_line = rt::method(&rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::lower(&{ let o3 = v_text.clone(); if rt::truthy(&o3) { o3 } else { rt::k(K + 0 /*  */).clone() } })?)?], &[])?, "rstrip", &[rt::k(K + 4 /*  .!,;: */).clone()], &[])?;
    if (!rt::truthy(&v_line) || rt::gt(&V::int(rt::len(&rt::split(&v_line)?)?), &V::Int(6))?) {
        return Ok(V::None);
    }
    if rt::contains(&v_line, rt::k(K + 5 /* ? */))? {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_RELIEF_LINE), "match", &[v_line.clone()], &[])?) {
        return Ok(crate::compose::pick(&[rt::b(B::list, &[rt::g(n::G_RELIEF)], &[])?, { let o5 = v_memory.clone(); if rt::truthy(&o5) { o5 } else { V::dict(rt::Dict::default()) } }, v_line.clone()])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_RESULT_LINE), "match", &[v_line.clone()], &[])?) {
        return Ok(crate::compose::pick(&[rt::b(B::list, &[rt::g(n::G_RESULT)], &[])?, { let o7 = v_memory.clone(); if rt::truthy(&o7) { o7 } else { V::dict(rt::Dict::default()) } }, v_line.clone()])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_NEWS_LINE), "match", &[v_line.clone()], &[])?) {
        return Ok(crate::compose::pick(&[rt::b(B::list, &[rt::g(n::G_NEWS)], &[])?, { let o9 = v_memory.clone(); if rt::truthy(&o9) { o9 } else { V::dict(rt::Dict::default()) } }, v_line.clone()])?);
    }
    v_match = rt::method(&rt::g(n::G_WHAT_A), "match", &[v_line.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_thing = self::_thing(&[v_match.clone()])?;
    v_words = rt::b(B::set, &[rt::split(&v_thing)?], &[])?;
    if (!rt::truthy(&v_thing) || rt::meets(&v_words, &rt::g(n::G_NOT_GOOD))?) {
        return Ok(V::None);
    }
    v_pool = if rt::meets(&v_words, &rt::g(n::G_OUTSIDE))? { rt::g(n::G_OUT_IN_IT) } else { rt::g(n::G_PLEASED) };
    return Ok(crate::compose::pick(&[rt::b(B::list, &[v_pool.clone()], &[])?, { let o11 = v_memory.clone(); if rt::truthy(&o11) { o11 } else { V::dict(rt::Dict::default()) } }, v_line.clone()])?);
}
static SIG_answer_for: rt::Sig = rt::Sig { name: "answer_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_GOOD, rt::k(K + 6).clone());
    rt::gset(n::G_THING, rt::k(K + 7 /* [a-z][a-z' -]{0,24} */).clone());
    rt::gset(n::G_OUTSIDE, rt::b(B::frozenset, &[rt::k(K + 8).clone()], &[])?);
    rt::gset(n::G_NOT_GOOD, rt::b(B::frozenset, &[rt::split(rt::k(K + 9))?], &[])?);
    rt::gset(n::G_WHAT_A, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 10 /* ^(?:oh|ah|wow|ooh)[,\\s]+what a\\s+(?: */), &rt::g_checked(n::G_GOOD, "GOOD")?)?, rt::k(K + 11 /* )\\s+(?P<thing> */))?, &rt::g_checked(n::G_THING, "THING")?)?, rt::k(K + 12 /* )$|^(?:what|such) a\\s+(?: */))?, &rt::g_checked(n::G_GOOD, "GOOD")?)?, rt::k(K + 13 /* )\\s+(?P<thing2> */))?, &rt::g_checked(n::G_THING, "THING")?)?, rt::k(K + 14 /* )$ */))?, &V::Int(0))?);
    rt::gset(n::G_RELIEF_LINE, rt::pattern(rt::k(K + 15), &V::Int(0))?);
    rt::gset(n::G_RESULT_LINE, rt::pattern(rt::k(K + 16 /* ^(?:what|such) a (?:result|win|good result|great result)$ */), &V::Int(0))?);
    rt::gset(n::G_NEWS_LINE, rt::pattern(rt::k(K + 17 /* ^(?:lovely|great|wonderful|brilliant|smashing|nice) news$ */), &V::Int(0))?);
    rt::gset(n::G_PLEASED, rt::k(K + 18).clone());
    rt::gset(n::G_OUT_IN_IT, rt::k(K + 19).clone());
    rt::gset(n::G_RELIEF, rt::k(K + 20).clone());
    rt::gset(n::G_NEWS, rt::k(K + 21).clone());
    rt::gset(n::G_RESULT, rt::k(K + 22).clone());
    rt::gset(n::G__thing, rt::def(&SIG__thing, vec![], self::_thing));
    rt::gset(n::G_answer_for, rt::def(&SIG_answer_for, vec![V::Undef, V::None], self::answer_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
