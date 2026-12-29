//! Generated from `bot/memory/change.py` by tools/py2rs.py.
//!
//! A line that reports a change to a fact the store keeps is news, not a question about it.
//!
//! "i want to lose a bit of weight" / "ive changed my diet" was answered "You haven't told me about
//! your diet." The person had just told the store about their diet, and the store denied the lot: the
//! ask pattern reads the words "my diet" as a request for the fact, and a line that reports a change
//! to the fact is not a request for it.
//!
//! What is missing after "ive changed my diet" is not whether they changed it, it is what it is now,
//! so the honest reply asks for that (or runs with it when the store holds the value). The same
//! shape said as a wish ("i want to change my diet", "should i change my diet", "im thinking of
//! changing my diet") wants a hand with the change rather than a denial.
//!
//! The subject is the caller's: it passes the word the fact is kept under ("diet", "budget", "my
//! hours") and gets back how the line stands to it, so this is one reading for every fact the store
//! can be asked about rather than a rule for the diet.
//!
//! Two things are left alone. A line that gives the new value ("i changed jobs, im in a hospital
//! now", "ive changed my diet to vegan") is a fact the readers that keep facts have already taken,
//! and this reader stands down so they keep it. A how-to ask ("how do i change my diet") is a
//! request for advice, which the advice modules answer with something concrete.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 302;
const K: u32 = 56235;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 24488;
    pub const G_CHANGED: u32 = 24489;
    pub const G_SUBJECT_CHANGED: u32 = 24490;
    pub const G_WANTS: u32 = 24491;
    pub const G_HOW_TO: u32 = 24492;
    pub const G_WHEN_TAIL: u32 = 24493;
    pub const G_FILLER: u32 = 24494;
    pub const G_ASKS: u32 = 24495;
    pub const G_WISHES: u32 = 24496;
    pub const G_KEPT: u32 = 24497;
    pub const G_DROPPING: u32 = 24498;
    pub const G_CHANGED_ASK: u32 = 24499;
    pub const G_WISHED: u32 = 24500;
    pub const G_NOT_WANTING: u32 = 24501;
    pub const G__names: u32 = 24502;
    pub const G__left_over: u32 = 24503;
    pub const G_reported: u32 = 24504;
    pub const G_reply: u32 = 24505;
}


/// Whether the line names the fact: the subject's own words, in any case.
pub fn _names(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_subject = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_pattern = V::Undef;
    v_words = rt::strip(&rt::str(&{ let o1 = v_subject.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(false));
    }
    v_pattern = rt::add(&rt::add(rt::k(K + 1 /* \\b */), &rt::join(rt::k(K + 2 /* \\s+ */), { let mut l2: Vec<V> = Vec::new();
    for x3 in rt::iter(&rt::split(&v_words)?)? {
    let v_part = x3;
    l2.push(rt::b(B::re_escape, &[v_part.clone()], &[])?);
    }
l2 })?)?, rt::k(K + 1 /* \\b */))?;
    return Ok(V::Bool(!rt::is_none(&rt::b(B::re_search, &[v_pattern.clone(), v_line.clone(), V::Int(2)], &[])?)));
}
static SIG__names: rt::Sig = rt::Sig { name: "_names", params: &["line", "subject"], positional: 2, vararg: false, kwarg: false };

/// The words of the line that are neither the fact, nor the change, nor filler.
pub fn _left_over(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_subject = a[1].clone();
    let mut v_mine = V::Undef;
    let mut v_words = V::Undef;
    let mut v_pattern = V::Undef;
    v_mine = rt::str(&{ let o4 = v_line.clone(); if rt::truthy(&o4) { o4 } else { rt::k(K + 0 /*  */).clone() } });
    v_words = rt::strip(&rt::str(&{ let o5 = v_subject.clone(); if rt::truthy(&o5) { o5 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if rt::truthy(&v_words) {
        v_mine = rt::b(B::re_sub, &[rt::add(&rt::add(rt::k(K + 1 /* \\b */), &rt::join(rt::k(K + 2 /* \\s+ */), { let mut l6: Vec<V> = Vec::new();
        for x7 in rt::iter(&rt::split(&v_words)?)? {
        let v_part = x7;
        l6.push(rt::b(B::re_escape, &[v_part.clone()], &[])?);
        }
l6 })?)?, rt::k(K + 1 /* \\b */))?, rt::k(K + 3 /*   */).clone(), v_mine.clone()], &[("flags", V::Int(2))])?;
    }
    v_mine = rt::method(&rt::g(n::G_WHEN_TAIL), "sub", &[rt::k(K + 3 /*   */).clone(), v_mine.clone()], &[])?;
    'l9: for x8 in rt::iter(&V::tuple(vec![rt::g(n::G_CHANGED), rt::g(n::G_SUBJECT_CHANGED), rt::g(n::G_WANTS)]))? {
        v_pattern = x8;
        v_mine = rt::method(&v_pattern, "sub", &[rt::k(K + 3 /*   */).clone(), v_mine.clone()], &[])?;
    }
    return Ok(V::list({ let mut l10: Vec<V> = Vec::new();
    for x11 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 4 /* [a-z']+ */).clone(), rt::lower(&v_mine)?], &[])?)? {
    let v_word = x11;
    if !(!rt::contains(&rt::g(n::G_FILLER), &v_word)? && !rt::contains(&rt::split(&rt::lower(&v_words)?)?, &v_word)?) { continue; }
    l10.push(v_word.clone());
    }
l10 }));
}
static SIG__left_over: rt::Sig = rt::Sig { name: "_left_over", params: &["line", "subject"], positional: 2, vararg: false, kwarg: false };

/// How the line stands to the fact: "changed", "wanting", or None for anything else.
///
/// `subject` is the fact's own word, as the store keeps it ("diet", "budget", "my hours"), and
/// the line has to name it: "ive changed my diet" is about the diet, "ive changed the bedding"
/// is about something else and is left to the modules that answer it. A line with a new value in
/// it ("ive changed my diet to vegan") is left to the readers that keep facts.
pub fn reported(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_subject = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_moved = V::Undef;
    let mut v_before = V::Undef;
    v_line = rt::strip(&rt::str(&{ let o12 = v_text.clone(); if rt::truthy(&o12) { o12 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if (!rt::truthy(&v_line) || !rt::truthy(&self::_names(&[v_line.clone(), v_subject.clone()])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_HOW_TO), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NOT_WANTING), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_moved = { let o13 = rt::method(&rt::g(n::G_CHANGED), "search", &[v_line.clone()], &[])?; if rt::truthy(&o13) { o13 } else { rt::method(&rt::g(n::G_SUBJECT_CHANGED), "search", &[v_line.clone()], &[])? } };
    if !rt::truthy(&v_moved) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_left_over(&[v_line.clone(), v_subject.clone()])?) {
        return Ok(V::None);
    }
    v_before = rt::slice(&v_line, &V::None, &rt::method(&v_moved, "end", &[], &[])?, &V::None)?;
    if rt::truthy(&rt::method(&rt::g(n::G_WANTS), "search", &[v_before.clone()], &[])?) {
        return Ok(rt::k(K + 5 /* wanting */).clone());
    }
    return Ok(rt::k(K + 6 /* changed */).clone());
}
static SIG_reported: rt::Sig = rt::Sig { name: "reported", params: &["text", "subject"], positional: 2, vararg: false, kwarg: false };

/// What to say to a line that reports a change to the fact, or asks for one.
///
/// `was` is the value the store holds, when it holds one: the reply names it as the value it
/// stops using, so the person can see the store has moved on rather than being asked to say it
/// all again.
pub fn reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_kind = a[0].clone();
    let mut v_subject = a[1].clone();
    let mut v_was = a[2].clone();
    let mut v_key = V::Undef;
    let mut v_ask = V::Undef;
    let mut v_settled = V::Undef;
    v_key = rt::lower(&rt::strip(&rt::str(&{ let o14 = v_subject.clone(); if rt::truthy(&o14) { o14 } else { rt::k(K + 0 /*  */).clone() } }))?)?;
    if rt::eq_str(&v_kind, "wanting") {
        return Ok({ let o15 = rt::get(&rt::g(n::G_WISHES), &v_key)?; if rt::truthy(&o15) { o15 } else { rt::g(n::G_WISHED) } });
    }
    v_ask = { let o16 = rt::get(&rt::g(n::G_ASKS), &v_key)?; if rt::truthy(&o16) { o16 } else { rt::g(n::G_CHANGED_ASK) } };
    if !rt::truthy(&v_was) {
        return Ok(rt::add(&rt::g(n::G_KEPT), &v_ask)?);
    }
    v_settled = rt::method(&rt::strip(&rt::str(&v_was))?, "rstrip", &[rt::k(K + 7 /* . */).clone()], &[])?;
    if rt::truthy(&rt::method(&v_settled, "startswith", &[rt::k(K + 8 /* no  */).clone()], &[])?) {
        v_settled = rt::add(rt::k(K + 9 /* You don't eat  */), &rt::slice(&v_settled, &V::Int(3), &V::None, &V::None)?)?;
    } else {
        v_settled = rt::add(rt::k(K + 10 /* You were  */), &v_settled)?;
    }
    return Ok(rt::method(&rt::g(n::G_DROPPING), "format", &[], &[("was", v_settled.clone()), ("ask", rt::add(&rt::lower(&rt::index(&v_ask, &V::Int(0))?)?, &rt::slice(&v_ask, &V::Int(1), &V::None, &V::None)?)?)])?);
}
static SIG_reply: rt::Sig = rt::Sig { name: "reply", params: &["kind", "subject", "was"], positional: 3, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_CHANGED, rt::pattern(rt::k(K + 11), &V::Int(2))?);
    rt::gset(n::G_SUBJECT_CHANGED, rt::pattern(rt::k(K + 12), &V::Int(2))?);
    rt::gset(n::G_WANTS, rt::pattern(rt::k(K + 13), &V::Int(2))?);
    rt::gset(n::G_HOW_TO, rt::pattern(rt::k(K + 14), &V::Int(2))?);
    rt::gset(n::G_WHEN_TAIL, rt::pattern(rt::k(K + 15), &V::Int(2))?);
    rt::gset(n::G_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 16))?], &[])?);
    rt::gset(n::G_ASKS, rt::k(K + 17).clone());
    rt::gset(n::G_WISHES, rt::k(K + 18).clone());
    rt::gset(n::G_KEPT, rt::k(K + 19 /* Good to know.  */).clone());
    rt::gset(n::G_DROPPING, rt::k(K + 20 /* {was}, so I'll drop that - {ask} */).clone());
    rt::gset(n::G_CHANGED_ASK, rt::k(K + 21 /* What is it now? */).clone());
    rt::gset(n::G_WISHED, rt::k(K + 22).clone());
    rt::gset(n::G_NOT_WANTING, rt::pattern(rt::k(K + 23), &V::Int(2))?);
    rt::gset(n::G__names, rt::def(&SIG__names, vec![], self::_names));
    rt::gset(n::G__left_over, rt::def(&SIG__left_over, vec![], self::_left_over));
    rt::gset(n::G_reported, rt::def(&SIG_reported, vec![], self::reported));
    rt::gset(n::G_reply, rt::def(&SIG_reply, vec![V::Undef, V::Undef, V::None], self::reply));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
