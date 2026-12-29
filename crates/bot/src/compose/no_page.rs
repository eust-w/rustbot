//! Generated from `bot/compose/no_page.py` by tools/py2rs.py.
//!
//! How to handle a person or a day of their own: there is no page, so name the parts.
//!
//! Three lines from the fallback census, all the same shape:
//!
//!     how do i handle christmas        -> "I don't know enough to answer that honestly. A search
//!     how do i manage my mum           ->  should sort you out quickly"
//!     how do i sort my life out        -> the same hedge
//!
//! A search cannot answer any of them, and that is not a gap in the search: how to handle Christmas
//! depends on the money, the days and who is in the room, and how to manage somebody's mum depends
//! on the mum and on the person asking. There is nothing written down to go and read. The hedge is
//! worse than useless here - it sends a person looking for a page that does not exist.
//!
//! What a friend does is the one thing that is always true: say the ask is too big for one answer,
//! name the two or three parts it is really made of, and ask which one to take first. That is a
//! question a person can answer in four words, and it turns a shrug into a conversation.
//!
//! Three kinds, and only these:
//!   - "person"   - a person of theirs ("how do i deal with my ex", "how do i manage my mum")
//!   - "occasion" - a named day or season ("how do i handle christmas", "how do i get through
//!                  half term")
//!   - "whole"    - no thing at all ("how do i sort my life out", "how do i get through the week")
//!
//! It never invents the answer, and it never guesses at a thing it was not asked about: an ask with
//! no "handle/deal with/manage/cope with/get through/sort out" in it is left alone, so every how-to
//! with a real method (`how do i clean the filter`, `how do i drain the pasta`) and every body or
//! dose question (`how do i manage the pain`) keep the reply they have.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 60;
const K: u32 = 5950;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 7663;
    pub const G_DOING: u32 = 7664;
    pub const G_FEMALE: u32 = 7665;
    pub const G_MALE: u32 = 7666;
    pub const G_PLURAL: u32 = 7667;
    pub const G_PERSON: u32 = 7668;
    pub const G_OCCASION_WORDS: u32 = 7669;
    pub const G_STRETCH_WORDS: u32 = 7670;
    pub const G_OCCASION: u32 = 7671;
    pub const G_WHOLE: u32 = 7672;
    pub const G_BODY: u32 = 7673;
    pub const G_NOT_THIS: u32 = 7674;
    pub const G_PROSE: u32 = 7675;
    pub const G_FEMALE_WORDS: u32 = 7676;
    pub const G_PLURAL_WORDS: u32 = 7677;
    pub const G__bare: u32 = 7678;
    pub const G__who: u32 = 7679;
    pub const G_TAIL_OK: u32 = 7680;
    pub const G__tail_ok: u32 = 7681;
    pub const G_reads: u32 = 7682;
    pub const G_reply_for: u32 = 7683;
}


pub fn _bare(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::lower(&rt::method(&rt::b(B::re_sub, &[rt::k(K + 0 /* \\s+ */).clone(), rt::k(K + 1 /*   */).clone(), rt::strip(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 2 /*  */).clone() } })?], &[])?, "strip", &[rt::k(K + 3 /*  .!, */).clone()], &[])?)?);
}
static SIG__bare: rt::Sig = rt::Sig { name: "_bare", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The person as they were named, and the pronoun that goes with them.
pub fn _who(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_match = a[0].clone();
    let mut v_phrase = V::Undef;
    let mut v_words = V::Undef;
    let mut v_them = V::Undef;
    v_phrase = rt::strip(&{ let o2 = rt::method(&v_match, "group", &[rt::k(K + 4 /* who */).clone()], &[])?; if rt::truthy(&o2) { o2 } else { rt::k(K + 2 /*  */).clone() } })?;
    v_phrase = rt::b(B::re_sub, &[rt::k(K + 5 /* ^(?:my|our|the)\\s+ */).clone(), rt::k(K + 6 /* your  */).clone(), v_phrase.clone()], &[])?;
    v_words = V::list({ let mut l3: Vec<V> = Vec::new();
    for x4 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 7 /* [a-z-]+ */).clone(), rt::lower(&v_phrase)?], &[])?)? {
    let v_w = x4;
    l3.push(v_w.clone());
    }
l3 });
    v_them = rt::k(K + 8 /* them */).clone();
    if !{ let mut r5 = false;
    'g5: for x6 in rt::iter(&v_words)? {
    let v_w = x6;
    if rt::contains(&rt::g(n::G_PLURAL_WORDS), &v_w)? { r5 = true; break 'g5; }
    }
r5 } {
        if { let mut r7 = false;
        'g7: for x8 in rt::iter(&v_words)? {
        let v_w = x8;
        if rt::contains(&rt::g(n::G_FEMALE_WORDS), &v_w)? { r7 = true; break 'g7; }
        }
r7 } {
            v_them = rt::k(K + 9 /* her */).clone();
        } else {
            if { let mut r9 = false;
            'g9: for x10 in rt::iter(&v_words)? {
            let v_w = x10;
            if rt::contains(rt::k(K + 10), &v_w)? { r9 = true; break 'g9; }
            }
r9 } {
                v_them = rt::k(K + 8 /* them */).clone();
            } else {
                v_them = rt::k(K + 11 /* him */).clone();
            }
        }
    }
    return Ok(V::tuple(vec![v_phrase.clone(), v_them.clone()]));
}
static SIG__who: rt::Sig = rt::Sig { name: "_who", params: &["match"], positional: 1, vararg: false, kwarg: false };

pub fn _tail_ok(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_match = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_tail = V::Undef;
    v_tail = rt::method(&rt::slice(&v_line, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?, "strip", &[rt::k(K + 3 /*  .!, */).clone()], &[])?;
    return Ok({ let o11 = V::Bool(rt::contains(&rt::g(n::G_TAIL_OK), &v_tail)?); if rt::truthy(&o11) { o11 } else { rt::method(&v_tail, "startswith", &[rt::k(K + 12 /* when  */).clone()], &[])? } });
}
static SIG__tail_ok: rt::Sig = rt::Sig { name: "_tail_ok", params: &["match", "line"], positional: 2, vararg: false, kwarg: false };

/// The kind of ask this is - "person", "occasion", "whole" - or None.
pub fn reads(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_person = V::Undef;
    let mut v_occasion = V::Undef;
    v_line = self::_bare(&[v_text.clone()])?;
    if (!rt::truthy(&v_line) || !rt::truthy(&rt::method(&rt::g(n::G_DOING), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_NOT_THIS), "search", &[v_line.clone()], &[])?) {
        return Ok(V::None);
    }
    if { let mut r12 = false;
    'g12: for x13 in rt::iter(&rt::g(n::G_BODY))? {
    let v_word = x13;
    if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 13 /* \\b */), &v_word)?, rt::k(K + 13 /* \\b */))?, v_line.clone()], &[])?) { r12 = true; break 'g12; }
    }
r12 } {
        return Ok(V::None);
    }
    v_person = rt::method(&rt::g(n::G_PERSON), "search", &[v_line.clone()], &[])?;
    if (rt::truthy(&v_person) && rt::truthy(&self::_tail_ok(&[v_person.clone(), v_line.clone()])?)) {
        return Ok(rt::k(K + 14 /* person */).clone());
    }
    v_occasion = rt::method(&rt::g(n::G_OCCASION), "search", &[v_line.clone()], &[])?;
    if (rt::truthy(&v_occasion) && rt::truthy(&self::_tail_ok(&[v_occasion.clone(), v_line.clone()])?)) {
        if rt::truthy(&rt::method(&rt::g(n::G_STRETCH_WORDS), "search", &[v_line.clone()], &[])?) {
            return Ok(rt::k(K + 15 /* stretch */).clone());
        }
        return Ok(rt::k(K + 16 /* occasion */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_WHOLE), "search", &[v_line.clone()], &[])?) {
        return Ok(rt::k(K + 17 /* whole */).clone());
    }
    return Ok(V::None);
}
static SIG_reads: rt::Sig = rt::Sig { name: "reads", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The parts it is made of and the one question back, or None when this is not the ask.
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_kind = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_line = V::Undef;
    let mut v_who = V::Undef;
    let mut v_them = V::Undef;
    let mut v_what = V::Undef;
    let mut v_said = V::Undef;
    v_kind = self::reads(&[v_text.clone()])?;
    if !rt::truthy(&v_kind) {
        return Ok(V::None);
    }
    v_turns = V::int(rt::len(&V::list({ let mut l14: Vec<V> = Vec::new();
    for x15 in rt::iter(&{ let o16 = rt::get(&{ let o18 = v_memory.clone(); if rt::truthy(&o18) { o18 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 18 /* turns */))?; if rt::truthy(&o16) { o16 } else { V::list(vec![]) } })? {
    let v_t = x15;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l14.push(v_t.clone());
    }
l14 }))?);
    v_line = rt::index(&rt::index(&rt::g(n::G_PROSE), &v_kind)?, &rt::rem(&v_turns, &V::int(rt::len(&rt::index(&rt::g(n::G_PROSE), &v_kind)?)?))?)?;
    if rt::eq_str(&v_kind, "person") {
        let w19 = self::_who(&[rt::method(&rt::g(n::G_PERSON), "search", &[self::_bare(&[v_text.clone()])?], &[])?])?;
        let u19 = rt::unpack(&w19, 2)?;
        v_who = u19[0].clone();
        v_them = u19[1].clone();
        return Ok(rt::method(&v_line, "format", &[], &[("who", v_who.clone()), ("them", v_them.clone())])?);
    }
    if rt::contains(rt::k(K + 19), &v_kind)? {
        v_what = rt::method(&rt::method(&rt::g(n::G_OCCASION), "search", &[self::_bare(&[v_text.clone()])?], &[])?, "group", &[rt::k(K + 20 /* what */).clone()], &[])?;
        v_said = rt::method(&v_line, "format", &[], &[("what", v_what.clone())])?;
        return Ok(rt::add(&rt::method(&rt::index(&v_said, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?);
    }
    return Ok(v_line.clone());
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_DOING, rt::pattern(rt::k(K + 21), &V::Int(2))?);
    rt::gset(n::G_FEMALE, rt::k(K + 22).clone());
    rt::gset(n::G_MALE, rt::k(K + 23).clone());
    rt::gset(n::G_PLURAL, rt::k(K + 24).clone());
    rt::gset(n::G_PERSON, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 25), &rt::g_checked(n::G_FEMALE, "FEMALE")?)?, rt::k(K + 26 /* | */))?, &rt::g_checked(n::G_MALE, "MALE")?)?, rt::k(K + 26 /* | */))?, &rt::g_checked(n::G_PLURAL, "PLURAL")?)?, rt::k(K + 27))?, &V::Int(2))?);
    rt::gset(n::G_OCCASION_WORDS, rt::k(K + 28).clone());
    rt::gset(n::G_STRETCH_WORDS, rt::pattern(rt::k(K + 29), &V::Int(2))?);
    rt::gset(n::G_OCCASION, rt::pattern(&rt::add(&rt::add(rt::k(K + 30), &rt::g_checked(n::G_OCCASION_WORDS, "OCCASION_WORDS")?)?, rt::k(K + 31 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G_WHOLE, rt::pattern(rt::k(K + 32), &V::Int(2))?);
    rt::gset(n::G_BODY, rt::k(K + 33).clone());
    rt::gset(n::G_NOT_THIS, rt::pattern(rt::k(K + 34), &V::Int(2))?);
    rt::gset(n::G_PROSE, rt::k(K + 35).clone());
    rt::gset(n::G_FEMALE_WORDS, rt::b(B::tuple, &[rt::b(B::re_findall, &[rt::k(K + 7 /* [a-z-]+ */).clone(), rt::g_checked(n::G_FEMALE, "FEMALE")?], &[])?], &[])?);
    rt::gset(n::G_PLURAL_WORDS, rt::b(B::tuple, &[rt::b(B::re_findall, &[rt::k(K + 7 /* [a-z-]+ */).clone(), rt::g_checked(n::G_PLURAL, "PLURAL")?], &[])?], &[])?);
    rt::gset(n::G__bare, rt::def(&SIG__bare, vec![], self::_bare));
    rt::gset(n::G__who, rt::def(&SIG__who, vec![], self::_who));
    rt::gset(n::G_TAIL_OK, rt::b(B::frozenset, &[rt::k(K + 36).clone()], &[])?);
    rt::gset(n::G__tail_ok, rt::def(&SIG__tail_ok, vec![], self::_tail_ok));
    rt::gset(n::G_reads, rt::def(&SIG_reads, vec![], self::reads));
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![V::Undef, V::None], self::reply_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
