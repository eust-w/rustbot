//! Generated from `bot/knowledge/fears.py` by tools/py2rs.py.
//!
//! A fear of something, and how to get over it.
//!
//! "how do i get over my fear of needles" was answered with what pins and needles are, "a fear of
//! spiders" with the silk glands, "a fear of flying" with the book-six-weeks-ahead fares, and "i
//! have a phobia of lifts" with "Noted: you have a phobia of lifts." Four phrasings, four different
//! wrong turns, and one shape underneath: the line names a thing the person is frightened of and
//! asks how to stop being frightened of it.
//!
//! So this is one row, keyed on the fear itself rather than on any of the things people fear. The
//! thing named is quoted back in the first sentence - the reply is about *their* fear, not about
//! fear in general - and the method is the one with the evidence: graded exposure, a ladder of
//! small steps, breath rather than reassurance.
//!
//! Two kinds of line are held out. A child's fear is a parent's question, and it is answered where
//! a child's fear lives (the dogs row, the dark at bedtime); a specific fear that already has its
//! own answer - the dentist, the doctor's needle - keeps that answer, because a dental appointment
//! needs the phone call in it, not a ladder.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 178;
const K: u32 = 25516;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 15525;
    pub const G_entry: u32 = 15526;
    pub const G_ANSWERS: u32 = 15527;
    pub const G_FEAR: u32 = 15528;
    pub const G_ASK: u32 = 15529;
    pub const G__MARKERS: u32 = 15530;
    pub const G__STOP: u32 = 15531;
    pub const G__TRAILING_FILLER: u32 = 15532;
    pub const G__LINKS: u32 = 15533;
    pub const G__DETERMINERS: u32 = 15534;
    pub const G__the_thing_they_fear: u32 = 15535;
    pub const G__the_fear_reply: u32 = 15536;
    pub const G__PHOBIA_GERUNDS: u32 = 15537;
    pub const G__AN_ING_NOUN: u32 = 15538;
    pub const G__names_the_thing: u32 = 15539;
    pub const G_ENTRIES: u32 = 15540;
}


/// The feared thing as the person wrote it, or "" when the line names none.
pub fn _the_thing_they_fear(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    let mut v_at = V::Undef;
    let mut v_marker = V::Undef;
    let mut v_pos = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_words = V::Undef;
    let mut v_doing = V::Undef;
    let mut v_word = V::Undef;
    let mut v_thing = V::Undef;
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1 = rt::get(&{ let o3 = v_understood.clone(); if rt::truthy(&o3) { o3 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    v_found = rt::k(K + 1 /*  */).clone();
    v_at = V::Int(-1);
    'l5: for x4 in rt::iter(&rt::g(n::G__MARKERS))? {
        v_marker = x4;
        v_pos = rt::method(&v_said, "find", &[rt::add(&rt::add(rt::k(K + 0 /*   */), &v_marker)?, rt::k(K + 0 /*   */))?], &[])?;
        if rt::lt(&v_pos, &V::Int(0))? {
            if rt::truthy(&rt::method(&v_said, "startswith", &[rt::add(&v_marker, rt::k(K + 0 /*   */))?], &[])?) {
                v_pos = V::Int(-1);
            } else {
                continue 'l5;
            }
        }
        if (rt::lt(&v_at, &V::Int(0))? || rt::lt(&v_pos, &v_at)? || (rt::eq(&v_pos, &v_at) && rt::gt(&V::int(rt::len(&v_marker)?), &V::int(rt::len(&v_found)?))?)) {
            v_at = v_pos.clone();
            v_found = v_marker.clone();
        }
    }
    if !rt::truthy(&v_found) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_rest = rt::strip(&rt::slice(&v_said, &rt::add(&rt::add(&v_at, &V::int(rt::len(&v_found)?))?, &V::Int(1))?, &V::None, &V::None)?)?;
    v_words = V::list(vec![]);
    v_doing = V::Bool(false);
    'l7: for x6 in rt::iter(&rt::split(&v_rest)?)? {
        v_word = x6;
        v_word = rt::method(&v_word, "strip", &[rt::k(K + 3 /* ,.!?;:\"' */).clone()], &[])?;
        if !rt::truthy(&v_word) {
            break 'l7;
        }
        if rt::ge(&V::int(rt::len(&v_words)?), &if rt::truthy(&v_doing) { V::Int(5) } else { V::Int(3) })? {
            break 'l7;
        }
        if rt::contains(&rt::g(n::G__STOP), &v_word)? {
            if (rt::truthy(&v_doing) && (rt::contains(&rt::g(n::G__LINKS), &v_word)? || rt::contains(&rt::g(n::G__DETERMINERS), &v_word)?)) {
                let _ = rt::method(&v_words, "append", &[v_word.clone()], &[])?;
                continue 'l7;
            }
            break 'l7;
        }
        let _ = rt::method(&v_words, "append", &[v_word.clone()], &[])?;
        if (rt::eq(&V::int(rt::len(&v_words)?), &V::Int(1)) && rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 4 /* ing */).clone()], &[])?) && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(4))?) {
            v_doing = V::Bool(true);
        }
    }
    if !rt::truthy(&v_words) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    'l8: loop {
        if !(rt::truthy(&v_words) && rt::contains(&rt::g(n::G__TRAILING_FILLER), &rt::index(&v_words, &V::Int(-1))?)?) { break 'l8; }
        let _ = rt::method(&v_words, "pop", &[], &[])?;
    }
    if !rt::truthy(&v_words) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    'l9: loop {
        if !(rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))? && rt::contains(rt::k(K + 5), &rt::index(&v_words, &V::Int(-1))?)?) { break 'l9; }
        let _ = rt::method(&v_words, "pop", &[], &[])?;
    }
    v_thing = rt::method(rt::k(K + 0 /*   */), "join", &[v_words.clone()], &[])?;
    if rt::contains(rt::k(K + 6), &v_thing)? {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    return Ok(v_thing.clone());
}
static SIG__the_thing_they_fear: rt::Sig = rt::Sig { name: "_the_thing_they_fear", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _the_fear_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_thing = V::Undef;
    let mut v_opening = V::Undef;
    v_thing = self::_the_thing_they_fear(&[v_understood.clone()])?;
    v_opening = if rt::truthy(&v_thing) { rt::rem(rt::k(K + 7 /* A fear of %s is learned, so it can be unlearned */), &v_thing)? } else { rt::k(K + 8 /* A fear like that is learned, so it can be unlearned */).clone() };
    return Ok(rt::add(&v_opening, rt::k(K + 9))?);
}
static SIG__the_fear_reply: rt::Sig = rt::Sig { name: "_the_fear_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Only a line that names what is feared: a bare "what is a phobia" is the definition card's.
///
/// A definition of the word ("what is a phobia", "why am i scared all the time") is a different
/// answer from "how do I stop being frightened of X", and one row cannot be both. This row takes
/// the named thing and passes the rest, so the phobia card that explains the word keeps it.
///
/// A gerund in that place is a situation and not a phobia, unless it is one of the classic
/// ones, so "im scared of losing my job" keeps the redundancy advice and "how do i overcome my
/// fear of failure at work" is still this row's line - `work` could not be in the avoid list to
/// settle it, because that word takes the failure line with it.
pub fn _names_the_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_thing = V::Undef;
    let mut v_first = V::Undef;
    v_thing = self::_the_thing_they_fear(&[v_understood.clone()])?;
    if !rt::truthy(&v_thing) {
        return Ok(V::Bool(false));
    }
    v_first = rt::index(&rt::split(&v_thing)?, &V::Int(0))?;
    if (rt::truthy(&rt::method(&v_first, "endswith", &[rt::k(K + 4 /* ing */).clone()], &[])?) && rt::gt(&V::int(rt::len(&v_first)?), &V::Int(4))? && !rt::contains(&rt::g(n::G__AN_ING_NOUN), &v_first)? && !rt::contains(&rt::g(n::G__PHOBIA_GERUNDS), &v_first)?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__names_the_thing: rt::Sig = rt::Sig { name: "_names_the_thing", params: &["understood"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 10).clone());
    rt::gset(n::G_FEAR, rt::k(K + 11).clone());
    rt::gset(n::G_ASK, rt::k(K + 12).clone());
    rt::gset(n::G__MARKERS, rt::k(K + 13).clone());
    rt::gset(n::G__STOP, rt::b(B::frozenset, &[rt::k(K + 14).clone()], &[])?);
    rt::gset(n::G__TRAILING_FILLER, rt::b(B::frozenset, &[rt::k(K + 15).clone()], &[])?);
    rt::gset(n::G__LINKS, rt::b(B::frozenset, &[rt::k(K + 5).clone()], &[])?);
    rt::gset(n::G__DETERMINERS, rt::b(B::frozenset, &[rt::k(K + 16).clone()], &[])?);
    rt::gset(n::G__the_thing_they_fear, rt::def(&SIG__the_thing_they_fear, vec![], self::_the_thing_they_fear));
    rt::gset(n::G__the_fear_reply, rt::def(&SIG__the_fear_reply, vec![], self::_the_fear_reply));
    rt::gset(n::G__PHOBIA_GERUNDS, rt::b(B::frozenset, &[rt::k(K + 17).clone()], &[])?);
    rt::gset(n::G__AN_ING_NOUN, rt::b(B::frozenset, &[rt::k(K + 18).clone()], &[])?);
    rt::gset(n::G__names_the_thing, rt::def(&SIG__names_the_thing, vec![], self::_names_the_thing));
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 19 /* fear-of-something */).clone(), V::tuple(vec![rt::g_checked(n::G_FEAR, "FEAR")?, rt::g_checked(n::G_ASK, "ASK")?]), rt::g(n::G__the_fear_reply), rt::k(K + 20).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(true), rt::g(n::G__names_the_thing), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
