//! Generated from `bot/memory/pending.py` by tools/py2rs.py.
//!
//! A plan with something still missing is the question the person did not ask.
//!
//! People announce the occasion and the gap in one breath, and the store files both:
//!
//!     ive got a wedding in 3 weeks and i still havent got an outfit
//!       -> "Noted: you've got a wedding in 3 weeks and you still haven't got an outfit."
//!
//! Filing it is right - the follow-up turns need the wedding and the deadline - but it is not an
//! answer, and the ask they left out is one the knowledge base already has:
//!
//!     what should i wear to a wedding in 3 weeks
//!       -> "White and cream are the one thing to avoid at a wedding ..."
//!     what should i get for a wedding
//!       -> "About fifty pounds is the usual gift from a friend ..."
//!
//! So a line that names what it has not got, and names an occasion it is for, is read as that
//! question and answered from the entry it reaches. Three rules keep it honest: the line has to say
//! in its own words that the thing is not got yet (not that it is wanted, not that it is lost), the
//! thing has to be one of the kinds an occasion actually raises - something worn, or something given
//! - and the rewritten question has to reach an entry, because a plan the knowledge base has nothing
//! for is left to the reply that files it, exactly as before.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 349;
const K: u32 = 60088;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 27460;
    pub const G_lookup: u32 = 27461;
    pub const G_understand: u32 = 27462;
    pub const G_plans: u32 = 27463;
    pub const G__NOT_GOT: u32 = 27464;
    pub const G__OCCASION: u32 = 27465;
    pub const G__OCCASION_HEAD: u32 = 27466;
    pub const G_WORN: u32 = 27467;
    pub const G_GIVEN: u32 = 27468;
    pub const G_GENERIC: u32 = 27469;
    pub const G__clauses: u32 = 27470;
    pub const G_STOP: u32 = 27471;
    pub const G__content: u32 = 27472;
    pub const G__what_is_missing: u32 = 27473;
    pub const G__the_occasion: u32 = 27474;
    pub const G_as_question: u32 = 27475;
    pub const G_answer: u32 = 27476;
}


pub fn _clauses(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::list({ let mut l1: Vec<V> = Vec::new();
    for x2 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 0 /* \\s*(?:,|;|\\band\\b|\\bbut\\b|\\bso\\b|\\bbecause\\b)\\s* */).clone(), rt::lower(&rt::str(&{ let o3 = v_text.clone(); if rt::truthy(&o3) { o3 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)? {
    let v_part = x2;
    if !rt::truthy(&rt::strip(&v_part)?) { continue; }
    l1.push(rt::method(&v_part, "strip", &[rt::k(K + 2 /*  .!?, */).clone()], &[])?);
    }
l1 }));
}
static SIG__clauses: rt::Sig = rt::Sig { name: "_clauses", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn _content(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::set({ let mut t4 = rt::Set::default();
    for x5 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 3 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o6 = v_text.clone(); if rt::truthy(&o6) { o6 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)? {
    let v_word = x5;
    if !!rt::contains(&rt::g(n::G_STOP), &v_word)? { continue; }
    let y4 = v_word.clone();
    rt::set_put(&mut t4, y4)?;
    }
t4 }));
}
static SIG__content: rt::Sig = rt::Sig { name: "_content", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The thing not got yet and the phrase it was said in, or None.
pub fn _what_is_missing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_clause = V::Undef;
    let mut v_frame = V::Undef;
    let mut v_found = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_thing = V::Undef;
    'l8: for x7 in rt::iter(&self::_clauses(&[v_text.clone()])?)? {
        v_clause = x7;
        'l10: for x9 in rt::iter(&rt::g(n::G__NOT_GOT))? {
            v_frame = x9;
            v_found = rt::method(&v_frame, "search", &[v_clause.clone()], &[])?;
            if rt::truthy(&v_found) {
                v_phrase = rt::strip(&rt::method(&v_found, "group", &[rt::k(K + 4 /* thing */).clone()], &[])?)?;
                v_thing = rt::b(B::re_sub, &[rt::k(K + 5 /* ^(?:a|an|the|my|our|any|some|another)\\s+ */).clone(), rt::k(K + 1 /*  */).clone(), v_phrase.clone()], &[])?;
                v_thing = rt::strip(&rt::index(&rt::b(B::re_split, &[rt::k(K + 6 /* \\s+(?:for|to|in|at|on|from)\\s+|\\s+yet\\b */).clone(), v_thing.clone()], &[])?, &V::Int(0))?)?;
                if rt::truthy(&v_thing) {
                    return Ok(V::tuple(vec![v_thing.clone(), v_phrase.clone()]));
                }
            }
        }
    }
    return Ok(V::None);
}
static SIG__what_is_missing: rt::Sig = rt::Sig { name: "_what_is_missing", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The occasion the missing thing is for, as the person said it, or None.
pub fn _the_occasion(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_missing = a[1].clone();
    let mut v_found_all = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_head = V::Undef;
    let mut v_found = V::Undef;
    let mut v_occ = V::Undef;
    let mut v_after = V::Undef;
    v_found_all = V::list(vec![]);
    'l12: for x11 in rt::iter(&self::_clauses(&[v_text.clone()])?)? {
        v_clause = x11;
        let _ = rt::method(&v_found_all, "extend", &[rt::method(&rt::g(n::G__OCCASION), "finditer", &[v_clause.clone()], &[])?], &[])?;
        v_head = rt::method(&rt::g(n::G__OCCASION_HEAD), "match", &[v_clause.clone()], &[])?;
        if rt::truthy(&v_head) {
            let _ = rt::method(&v_found_all, "append", &[v_head.clone()], &[])?;
        }
    }
    'l14: for x13 in rt::iter(&v_found_all)? {
        v_found = x13;
        v_occ = rt::method(&rt::method(&v_found, "group", &[rt::k(K + 7 /* occ */).clone()], &[])?, "strip", &[rt::k(K + 8 /*  - */).clone()], &[])?;
        v_after = rt::b(B::re_split, &[rt::k(K + 9 /* \\s+(?:for|to)\\s+ */).clone(), v_occ.clone()], &[])?;
        if rt::gt(&V::int(rt::len(&v_after)?), &V::Int(1))? {
            v_occ = rt::index(&v_after, &V::Int(-1))?;
        }
        v_occ = rt::method(&rt::b(B::re_sub, &[rt::k(K + 10 /* \\s+(?:in|on|at|for|to|next|this|the|with|of|yet)$ */).clone(), rt::k(K + 1 /*  */).clone(), v_occ.clone()], &[])?, "strip", &[rt::k(K + 8 /*  - */).clone()], &[])?;
        if (!rt::truthy(&v_occ) || rt::meets(&self::_content(&[v_occ.clone()])?, &self::_content(&[v_missing.clone()])?)?) {
            continue 'l14;
        }
        if rt::gt(&V::int(rt::len(&rt::split(&v_occ)?)?), &V::Int(7))? {
            continue 'l14;
        }
        return Ok(if rt::truthy(&rt::method(&rt::lower(&v_occ)?, "startswith", &[rt::k(K + 11 /* a  */).clone()], &[])?) { rt::slice(&v_occ, &V::Int(2), &V::None, &V::None)? } else { v_occ.clone() });
    }
    return Ok(V::None);
}
static SIG__the_occasion: rt::Sig = rt::Sig { name: "_the_occasion", params: &["text", "missing"], positional: 2, vararg: false, kwarg: false };

/// The question the line left out, or None when it left out nothing the base can answer.
pub fn as_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_missing = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_words = V::Undef;
    let mut v_occasion = V::Undef;
    if (!rt::isa(&v_text, &[B::str]) || !rt::truthy(&rt::strip(&v_text)?)) {
        return Ok(V::None);
    }
    v_said = rt::method(rt::k(K + 12 /*   */), "join", &[rt::split(&rt::lower(&v_text)?)?], &[])?;
    if rt::contains(&v_said, rt::k(K + 13 /* ? */))? {
        return Ok(V::None);
    }
    v_missing = self::_what_is_missing(&[v_said.clone()])?;
    if !rt::truthy(&v_missing) {
        return Ok(V::None);
    }
    let w15 = v_missing.clone();
    let u15 = rt::unpack(&w15, 2)?;
    v_thing = u15[0].clone();
    v_phrase = u15[1].clone();
    v_words = rt::bit_or(&self::_content(&[v_phrase.clone()])?, &self::_content(&[v_thing.clone()])?)?;
    v_occasion = self::_the_occasion(&[v_said.clone(), v_thing.clone()])?;
    if !rt::truthy(&v_occasion) {
        return Ok(V::None);
    }
    if rt::meets(&v_words, &rt::g(n::G_GIVEN))? {
        return Ok(rt::add(rt::k(K + 14 /* what should i get for  */), &v_occasion)?);
    }
    if (rt::meets(&v_words, &rt::g(n::G_WORN))? || rt::contains(&v_words, rt::k(K + 15 /* wear */))?) {
        return Ok(rt::add(rt::k(K + 16 /* what should i wear to  */), &v_occasion)?);
    }
    if rt::meets(&v_words, &rt::g(n::G_GENERIC))? {
        return Ok(rt::add(rt::k(K + 17 /* how do i plan  */), &v_occasion)?);
    }
    return Ok(V::None);
}
static SIG_as_question: rt::Sig = rt::Sig { name: "as_question", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The entry's answer to the question the line left out, or None to leave the line as it is.
pub fn answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_question = V::Undef;
    let mut v_store = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_reply = V::Undef;
    v_question = self::as_question(&[v_text.clone()])?;
    if !rt::truthy(&v_question) {
        return Ok(V::None);
    }
    v_store = if rt::isa(&v_memory, &[B::dict]) { v_memory.clone() } else { V::dict(rt::Dict::default()) };
    let r17: Result<(), rt::Exc> = 't17: {
        v_entry = rt::tr!('t17, crate::knowledge::lookup::find(&[rt::tr!('t17, crate::understanding::understand(&[v_question.clone(), v_store.clone()])), V::None, V::None, V::Bool(false)]));
        Ok(())
    };
    if let Err(e17) = r17 {
        {
            return Ok(V::None);
        }
    }
    if rt::is_none(&v_entry) {
        return Ok(V::None);
    }
    v_reply = crate::memory::plans::_the_reply(&[v_entry.clone(), v_question.clone(), v_store.clone()])?;
    if (!rt::isa(&v_reply, &[B::str]) || !rt::truthy(&rt::strip(&v_reply)?) || rt::truthy(&rt::method(&rt::slice(&v_reply, &V::None, &V::Int(1), &V::None)?, "islower", &[], &[])?)) {
        return Ok(V::None);
    }
    return Ok(rt::strip(&v_reply)?);
}
static SIG_answer: rt::Sig = rt::Sig { name: "answer", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_lookup, rt::import_from(crate::knowledge::ID, "lookup")?);
    rt::gset(n::G_understand, rt::import_from(crate::understanding::ID, "understand")?);
    rt::gset(n::G_plans, rt::import_from(crate::memory::ID, "plans")?);
    rt::gset(n::G__NOT_GOT, V::tuple(vec![rt::pattern(rt::k(K + 18), &V::Int(2))?, rt::pattern(rt::k(K + 19), &V::Int(2))?, rt::pattern(rt::k(K + 20 /* \\b(?:not|n't)\\s+(?:got|gotten)\\s+(?P<thing>[a-z][a-z' -]*)$ */), &V::Int(2))?, rt::pattern(rt::k(K + 21 /* \\b(?:no|without)\\s+(?P<thing>[a-z][a-z' -]*?)\\s+yet\\b */), &V::Int(2))?, rt::pattern(rt::k(K + 22 /* \\b(?:need|needs|needed)\\s+(?P<thing>[a-z][a-z' -]*)$ */), &V::Int(2))?]));
    rt::gset(n::G__OCCASION, rt::pattern(rt::k(K + 23), &V::Int(2))?);
    rt::gset(n::G__OCCASION_HEAD, rt::pattern(rt::k(K + 24), &V::Int(2))?);
    rt::gset(n::G_WORN, rt::b(B::frozenset, &[rt::split(rt::k(K + 25))?], &[])?);
    rt::gset(n::G_GIVEN, rt::b(B::frozenset, &[rt::split(rt::k(K + 26))?], &[])?);
    rt::gset(n::G_GENERIC, rt::b(B::frozenset, &[rt::split(rt::k(K + 27))?], &[])?);
    rt::gset(n::G__clauses, rt::def(&SIG__clauses, vec![], self::_clauses));
    rt::gset(n::G_STOP, rt::b(B::frozenset, &[rt::split(rt::k(K + 28))?], &[])?);
    rt::gset(n::G__content, rt::def(&SIG__content, vec![], self::_content));
    rt::gset(n::G__what_is_missing, rt::def(&SIG__what_is_missing, vec![], self::_what_is_missing));
    rt::gset(n::G__the_occasion, rt::def(&SIG__the_occasion, vec![], self::_the_occasion));
    rt::gset(n::G_as_question, rt::def(&SIG_as_question, vec![], self::as_question));
    rt::gset(n::G_answer, rt::def(&SIG_answer, vec![V::Undef, V::None], self::answer));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
