//! Generated from `bot/compose/a_trouble.py` by tools/py2rs.py.
//!
//! One question back about a trouble, named, instead of a stall that fits any message.
//!
//! The census turn (`notes/tools/stockline.py`) that leaves people nowhere is a plain statement of a
//! trouble with no card behind it:
//!
//!     my airpods are not showing up          -> Got it. Is there anything you'd like a hand with?
//!     my electric blanket is smoking          -> the same stall, on main and after this change
//!
//! The first is answerable with one question, and it is the same question for a boiler, a car
//! and a laptop: is it every time or only sometimes, and did anything change. A friend who cannot
//! see the thing asks that rather than "tell me more", because the answer decides what to ask next.
//!
//! So the reply names the thing from the person's own line - one word of it, the most specific - and
//! asks one of the three questions a troubleshooter asks first. It holds no fact, so it cannot be
//! wrong, and it leaves the thread somewhere to go.
//!
//! It is not for a decision ("im chucking up my evening class"), a feeling, or anything a card
//! answers: `A_TROUBLE` is the words that mean a thing is not doing its job, and the module stands
//! down unless the composer's own reply says nothing about the line.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 10;
const K: u32 = 333;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 270;
    pub const G__a_hedge: u32 = 271;
    pub const G_restates_the_line: u32 = 272;
    pub const G_unlike_the_line: u32 = 273;
    pub const G__VERBING: u32 = 274;
    pub const G_A_TROUBLE: u32 = 275;
    pub const G_NOT_A_MACHINE: u32 = 276;
    pub const G_FIRE_WORD: u32 = 277;
    pub const G__NOT_THE_THING: u32 = 278;
    pub const G_ITS_THE_WEATHER: u32 = 279;
    pub const G__REPLIES: u32 = 280;
    pub const G__DETERMINERS: u32 = 281;
    pub const G__FUNCTION: u32 = 282;
    pub const G__STOP: u32 = 283;
    pub const G_the_thing: u32 = 284;
    pub const G__named: u32 = 285;
    pub const G__heavy: u32 = 286;
    pub const G_trouble_pool: u32 = 287;
    pub const G__STOCK_LENGTH: u32 = 288;
    pub const G__ALREADY_NARROWING: u32 = 289;
    pub const G__A_BARE_OFFER: u32 = 290;
    pub const G__a_bare_offer: u32 = 291;
    pub const G_STALL: u32 = 292;
    pub const G_says_nothing_about_the_line: u32 = 293;
}


/// The most specific thing the line is about, with its determiner, or "" when there is none.
pub fn the_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_spans = V::Undef;
    let mut v_trouble_words = V::Undef;
    let mut v_start = V::Undef;
    let mut v_end = V::Undef;
    let mut v_found = V::Undef;
    v_clean = rt::str(&{ let o1 = v_clean.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } });
    v_words = rt::split(&v_clean)?;
    v_spans = V::list({ let mut l2: Vec<V> = Vec::new();
    for x3 in rt::iter(&rt::method(&rt::g(n::G_A_TROUBLE), "finditer", &[v_clean.clone()], &[])?)? {
    let v_one = x3;
    l2.push(V::tuple(vec![rt::method(&v_one, "start", &[], &[])?, rt::method(&v_one, "end", &[], &[])?]));
    }
l2 });
    v_trouble_words = rt::b(B::set, &[], &[])?;
    'l5: for x4 in rt::iter(&v_spans)? {
        let w6 = x4;
        let u6 = rt::unpack(&w6, 2)?;
        v_start = u6[0].clone();
        v_end = u6[1].clone();
        let _ = rt::method(&v_trouble_words, "update", &[rt::split(&rt::slice(&v_clean, &v_start, &v_end, &V::None)?)?], &[])?;
    }
    v_found = V::list({ let mut l7: Vec<V> = Vec::new();
    for x8 in rt::iter(&v_words)? {
    let v_word = x8;
    if !(rt::ge(&V::int(rt::len(&v_word)?), &V::Int(3))? && !rt::contains(&rt::g(n::G__FUNCTION), &v_word)? && !rt::contains(&rt::g(n::G__NOT_THE_THING), &v_word)? && !rt::contains(&v_trouble_words, &v_word)? && rt::truthy(&rt::method(&v_word, "isalpha", &[], &[])?)) { continue; }
    l7.push(v_word.clone());
    }
l7 });
    if !rt::truthy(&v_found) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(self::_named(&[v_clean.clone(), v_words.clone(), v_found.clone(), v_spans.clone()])?);
}
static SIG_the_thing: rt::Sig = rt::Sig { name: "the_thing", params: &["clean"], positional: 1, vararg: false, kwarg: false };

pub fn _named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_found = a[2].clone();
    let mut v_spans = a[3].clone();
    let mut v_best = V::Undef;
    let mut v_at = V::Undef;
    let mut v_name = V::Undef;
    let mut v_after = V::Undef;
    let mut v_before = V::Undef;
    v_best = rt::index(&v_found, &V::Int(0))?;
    v_at = rt::method(&v_words, "index", &[v_best.clone()], &[])?;
    v_name = v_best.clone();
    v_after = if rt::lt(&rt::add(&v_at, &V::Int(1))?, &V::int(rt::len(&v_words)?))? { rt::index(&v_words, &rt::add(&v_at, &V::Int(1))?)? } else { rt::k(K + 0 /*  */).clone() };
    if (rt::truthy(&v_after) && rt::truthy(&rt::method(&v_after, "isalpha", &[], &[])?) && rt::ge(&V::int(rt::len(&v_after)?), &V::Int(4))? && rt::contains(&v_found, &v_after)? && !rt::contains(&rt::g(n::G__STOP), &v_after)?) {
        v_name = rt::rem(rt::k(K + 1 /* %s %s */), &V::tuple(vec![v_best.clone(), v_after.clone()]))?;
    }
    v_before = if rt::truthy(&v_at) { rt::index(&v_words, &rt::sub(&v_at, &V::Int(1))?)? } else { rt::k(K + 0 /*  */).clone() };
    if rt::contains(&rt::g(n::G__DETERMINERS), &v_before)? {
        return Ok(rt::rem(rt::k(K + 1 /* %s %s */), &V::tuple(vec![v_before.clone(), v_name.clone()]))?);
    }
    return Ok(rt::rem(rt::k(K + 2 /* the %s */), &v_name)?);
}
static SIG__named: rt::Sig = rt::Sig { name: "_named", params: &["clean", "words", "found", "spans"], positional: 4, vararg: false, kwarg: false };

/// True when the thread is heavy news, read through the composer's own test for it.
pub fn _heavy(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let _ = rt::import_from(crate::compose::ID, "fallback")?;
    v_turns = rt::b(B::list, &[{ let o9 = rt::get(&{ let o11 = v_memory.clone(); if rt::truthy(&o11) { o11 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* turns */))?; if rt::truthy(&o9) { o9 } else { V::list(vec![]) } }], &[])?;
    if !rt::truthy(&v_turns) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&crate::compose::badnews::reads_as_heavy_news(&[rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::str(&{ let o12 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 5 /* user */))?; if rt::truthy(&o12) { o12 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?])?) || rt::truthy(&crate::compose::fallback::_the_thread_is_heavy(&[{ let mut d13 = rt::Dict::default();
rt::dict_put(&mut d13, rt::k(K + 3 /* turns */).clone(), v_turns.clone())?;
V::dict(d13) }])?))));
}
static SIG__heavy: rt::Sig = rt::Sig { name: "_heavy", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The one question this trouble raises, or None when this is not a trouble.
pub fn trouble_pool(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_thing = V::Undef;
    let mut v_pool = V::Undef;
    v_clean = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o14 = v_clean.clone(); if rt::truthy(&o14) { o14 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if rt::truthy(&self::_heavy(&[v_memory.clone()])?) {
        return Ok(V::None);
    }
    let _ = rt::import_from(crate::compose::ID, "fallback")?;
    if rt::truthy(&crate::compose::badnews::reads_as_heavy_news(&[v_clean.clone()])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_NOT_A_MACHINE), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_FIRE_WORD), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_ITS_THE_WEATHER), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if (!rt::truthy(&v_clean) || rt::contains(&v_clean, rt::k(K + 6 /* ? */))? || rt::lt(&V::int(rt::len(&rt::split(&v_clean)?)?), &V::Int(3))?) {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_A_TROUBLE), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    v_thing = self::the_thing(&[v_clean.clone()])?;
    if !rt::truthy(&v_thing) {
        return Ok(V::None);
    }
    v_pool = V::tuple({ let mut l15: Vec<V> = Vec::new();
    for x16 in rt::iter(&rt::g(n::G__REPLIES))? {
    let v_line = x16;
    l15.push(rt::add(&rt::method(&rt::index(&rt::rem(&v_line, &v_thing)?, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&rt::rem(&v_line, &v_thing)?, &V::Int(1), &V::None, &V::None)?)?);
    }
l15 });
    return Ok(if { let mut r17 = true;
    'g17: for x18 in rt::iter(&v_pool)? {
    let v_line = x18;
    if !{ let c19_0 = V::Int(2); let c19_1 = V::int(rt::len(&rt::split(&v_line)?)?); rt::lt(&c19_0, &c19_1)? && { let c19_2 = V::Int(22); rt::lt(&c19_1, &c19_2)? } } { r17 = false; break 'g17; }
    }
r17 } { v_pool.clone() } else { V::None });
}
static SIG_trouble_pool: rt::Sig = rt::Sig { name: "trouble_pool", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

pub fn _a_bare_offer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__A_BARE_OFFER), "search", &[rt::str(&{ let o20 = v_reply.clone(); if rt::truthy(&o20) { o20 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)));
}
static SIG__a_bare_offer: rt::Sig = rt::Sig { name: "_a_bare_offer", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// True when the composer's own reply is a hedge, the line given back, or a stock line.
pub fn says_nothing_about_the_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_about = V::Undef;
    let mut v_said = V::Undef;
    v_reply = rt::method(&rt::str(&{ let o21 = v_reply.clone(); if rt::truthy(&o21) { o21 } else { rt::k(K + 0 /*  */).clone() } }), "replace", &[rt::k(K + 7 /* ’ */).clone(), rt::k(K + 8 /* ' */).clone()], &[])?;
    if !rt::truthy(&rt::strip(&v_reply)?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_STALL), "search", &[v_reply.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::gt(&V::int(rt::len(&rt::split(&v_reply)?)?), &rt::g(n::G__STOCK_LENGTH))? {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::method(&v_reply, "rstrip", &[], &[])?, "endswith", &[rt::k(K + 6 /* ? */).clone()], &[])?) && !rt::truthy(&self::_a_bare_offer(&[v_reply.clone()])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__ALREADY_NARROWING), "search", &[v_reply.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&crate::compose::aboutness::is_a_hedge(&[v_reply.clone()])?) || rt::truthy(&crate::compose::aboutness::restates_the_line(&[v_reply.clone(), v_text.clone()])?)) {
        return Ok(V::Bool(true));
    }
    let w22 = crate::compose::aboutness::unlike_the_line(&[v_reply.clone(), v_text.clone()])?;
    let u22 = rt::unpack(&w22, 2)?;
    v_about = u22[0].clone();
    v_said = u22[1].clone();
    return Ok(V::Bool((rt::truthy(&v_about) && !rt::truthy(&v_said))));
}
static SIG_says_nothing_about_the_line: rt::Sig = rt::Sig { name: "says_nothing_about_the_line", params: &["reply", "text"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G__a_hedge, rt::import_from(crate::compose::aboutness::ID, "is_a_hedge")?);
    rt::gset(n::G_restates_the_line, rt::import_from(crate::compose::aboutness::ID, "restates_the_line")?);
    rt::gset(n::G_unlike_the_line, rt::import_from(crate::compose::aboutness::ID, "unlike_the_line")?);
    rt::gset(n::G__VERBING, rt::k(K + 9).clone());
    rt::gset(n::G_A_TROUBLE, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 10), &rt::g_checked(n::G__VERBING, "_VERBING")?)?, rt::k(K + 11 /* |\\b(?:wont|won'?t|will\\s+not|wouldn'?t|refuses?\\s+to)\\s+ */))?, &rt::g_checked(n::G__VERBING, "_VERBING")?)?, rt::k(K + 12 /* |\\b(?:keeps?|kept|stopped|stops)\\s+ */))?, &rt::g_checked(n::G__VERBING, "_VERBING")?)?, rt::k(K + 13))?, &V::Int(2))?);
    rt::gset(n::G_NOT_A_MACHINE, rt::pattern(rt::k(K + 14), &V::Int(2))?);
    rt::gset(n::G_FIRE_WORD, rt::pattern(rt::k(K + 15), &V::Int(2))?);
    rt::gset(n::G__NOT_THE_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 16))?], &[])?);
    rt::gset(n::G_ITS_THE_WEATHER, rt::pattern(rt::k(K + 17), &V::Int(2))?);
    rt::gset(n::G__REPLIES, rt::k(K + 18).clone());
    rt::gset(n::G__DETERMINERS, rt::k(K + 19).clone());
    rt::gset(n::G__FUNCTION, rt::b(B::frozenset, &[rt::split(rt::k(K + 20))?], &[])?);
    rt::gset(n::G__STOP, rt::b(B::frozenset, &[rt::split(rt::k(K + 21))?], &[])?);
    rt::gset(n::G_the_thing, rt::def(&SIG_the_thing, vec![], self::the_thing));
    rt::gset(n::G__named, rt::def(&SIG__named, vec![], self::_named));
    rt::gset(n::G__heavy, rt::def(&SIG__heavy, vec![], self::_heavy));
    rt::gset(n::G_trouble_pool, rt::def(&SIG_trouble_pool, vec![], self::trouble_pool));
    rt::gset(n::G__STOCK_LENGTH, V::Int(14));
    rt::gset(n::G__ALREADY_NARROWING, rt::pattern(rt::k(K + 22), &V::Int(2))?);
    rt::gset(n::G__A_BARE_OFFER, rt::pattern(rt::k(K + 23), &V::Int(2))?);
    rt::gset(n::G__a_bare_offer, rt::def(&SIG__a_bare_offer, vec![], self::_a_bare_offer));
    rt::gset(n::G_STALL, rt::pattern(rt::k(K + 24), &V::Int(2))?);
    rt::gset(n::G_says_nothing_about_the_line, rt::def(&SIG_says_nothing_about_the_line, vec![], self::says_nothing_about_the_line));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
