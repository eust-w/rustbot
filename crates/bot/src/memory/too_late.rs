//! Generated from `bot/memory/too_late.py` by tools/py2rs.py.
//!
//! Is it too late - answered by the answer already on the screen.
//!
//! "i never learned to swim im 45" is answered with the adult-lessons card, which says in as many
//! words that instructors teach adults who are frightened of the water. The next line, "is it too
//! late", is the person asking whether that card still applies to them, and it was answered with a
//! search hedge - as if nothing on the screen had been about it.
//!
//! The line names no thing of its own, so no entry is reached and the knowledge base cannot see it.
//! What can answer it is the answer itself: the sentence in it that says people like them do the
//! thing.
//!
//! The rules are narrow on purpose:
//!
//! * the line is only the doubt and nothing else, so "is it too late to plant tulips" - a question
//!   with a thing of its own - never comes here;
//! * the answer one or two turns back has to hold a sentence that says anybody can (beginners,
//!   adults, any age, most people, nobody is watching), so an answer about a deadline, a closing
//!   date or a cutting is never told it is not too late: nothing in it says that;
//! * a hedge is never answered from itself, and a hand-back already made is not made again.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 391;
const K: u32 = 64573;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 30943;
    pub const G_pick: u32 = 30944;
    pub const G_meant: u32 = 30945;
    pub const G_DOUBT: u32 = 30946;
    pub const G_ANYONE: u32 = 30947;
    pub const G_LEADS: u32 = 30948;
    pub const G_GET_ANY_GOOD: u32 = 30949;
    pub const G_WITHOUT_A_SUBJECT: u32 = 30950;
    pub const G_SAYS_IT: u32 = 30951;
    pub const G__the_sentence: u32 = 30952;
    pub const G__two_clauses: u32 = 30953;
    pub const G__the_reply: u32 = 30954;
    pub const G_answer_for: u32 = 30955;
}


/// The sentence of the answer that says anybody can, cut down to its gist, or None.
pub fn _the_sentence(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_sentence = V::Undef;
    let mut v_gist = V::Undef;
    'l2: for x1 in rt::iter(&crate::memory::meant::_sentences(&[v_said.clone()])?)? {
        v_sentence = x1;
        if rt::truthy(&rt::method(&rt::strip(&v_sentence)?, "endswith", &[rt::k(K + 0 /* ? */).clone()], &[])?) {
            continue 'l2;
        }
        if !rt::truthy(&rt::method(&rt::g(n::G_ANYONE), "search", &[v_sentence.clone()], &[])?) {
            continue 'l2;
        }
        v_gist = crate::memory::meant::_gist(&[v_sentence.clone()])?;
        if !rt::truthy(&rt::method(&rt::g(n::G_ANYONE), "search", &[v_gist.clone()], &[])?) {
            v_gist = { let o3 = self::_two_clauses(&[v_sentence.clone()])?; if rt::truthy(&o3) { o3 } else { v_gist.clone() } };
        }
        if rt::lt(&V::int(rt::len(&rt::split(&v_gist)?)?), &V::Int(4))? {
            continue 'l2;
        }
        return Ok(v_gist.clone());
    }
    return Ok(V::None);
}
static SIG__the_sentence: rt::Sig = rt::Sig { name: "_the_sentence", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// A sentence cut after its second clause, as a sentence: the one that says it, and what
/// it is said about.
pub fn _two_clauses(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_cuts = V::Undef;
    v_cuts = V::list({ let mut l4: Vec<V> = Vec::new();
    for x5 in rt::iter(&rt::method(&rt::g(crate::memory::meant::n::G_CLAUSE), "finditer", &[v_sentence.clone()], &[])?)? {
    let v_match = x5;
    l4.push(rt::method(&v_match, "start", &[], &[])?);
    }
l4 });
    if rt::ge(&V::int(rt::len(&v_cuts)?), &V::Int(2))? {
        return Ok(rt::add(&rt::method(&rt::slice(&v_sentence, &V::None, &rt::index(&v_cuts, &V::Int(1))?, &V::None)?, "strip", &[rt::k(K + 1 /*  ,;:-. */).clone()], &[])?, rt::k(K + 2 /* . */))?);
    }
    if (rt::eq(&V::int(rt::len(&v_cuts)?), &V::Int(1)) && rt::le(&V::int(rt::len(&rt::split(&v_sentence)?)?), &V::Int(40))?) {
        return Ok(rt::add(&rt::method(&rt::strip(&v_sentence)?, "rstrip", &[rt::k(K + 1 /*  ,;:-. */).clone()], &[])?, rt::k(K + 2 /* . */))?);
    }
    return Ok(rt::k(K + 3 /*  */).clone());
}
static SIG__two_clauses: rt::Sig = rt::Sig { name: "_two_clauses", params: &["sentence"], positional: 1, vararg: false, kwarg: false };

/// The sentence handed back under a plain lead, or on its own when it says it already.
pub fn _the_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = a[2].clone();
    let mut v_body = V::Undef;
    let mut v_said = V::Undef;
    v_body = rt::method(&v_sentence, "rstrip", &[rt::k(K + 4 /* .!? */).clone()], &[])?;
    if rt::truthy(&rt::method(&rt::g(n::G_SAYS_IT), "search", &[v_body.clone()], &[])?) {
        return Ok(rt::add(&rt::add(&rt::method(&rt::index(&v_body, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_body, &V::Int(1), &V::None, &V::None)?)?, &{ let o6 = rt::slice(&v_sentence, &V::int(rt::len(&v_body)?), &V::None, &V::None)?; if rt::truthy(&o6) { o6 } else { rt::k(K + 2 /* . */).clone() } })?);
    }
    v_said = rt::add(&rt::add(&rt::lower(&rt::index(&v_body, &V::Int(0))?)?, &rt::slice(&v_body, &V::Int(1), &V::None, &V::None)?)?, &{ let o7 = rt::slice(&v_sentence, &V::int(rt::len(&v_body)?), &V::None, &V::None)?; if rt::truthy(&o7) { o7 } else { rt::k(K + 2 /* . */).clone() } })?;
    return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_LEADS), v_memory.clone(), v_clean.clone()])?, "format", &[], &[("said", v_said.clone())])?);
}
static SIG__the_reply: rt::Sig = rt::Sig { name: "_the_reply", params: &["sentence", "memory", "clean"], positional: 3, vararg: false, kwarg: false };

/// The sentence that answers the doubt, or None when this is not that turn.
pub fn answer_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_answers = V::Undef;
    let mut v_said = V::Undef;
    let mut v__asked = V::Undef;
    let mut v_sentence = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    v_clean = rt::strip(&{ let o8 = v_text.clone(); if rt::truthy(&o8) { o8 } else { rt::k(K + 3 /*  */).clone() } })?;
    if !rt::truthy(&rt::method(&rt::g(n::G_DOUBT), "match", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    v_answers = crate::memory::meant::_answers(&[v_memory.clone(), rt::default(crate::memory::meant::n::G__answers, 1)])?;
    if (rt::truthy(&v_answers) && rt::truthy(&rt::method(&rt::g(crate::memory::repeat::n::G_HEDGE), "search", &[rt::index(&rt::index(&v_answers, &V::Int(0))?, &V::Int(0))?], &[])?)) {
        return Ok(V::None);
    }
    'l10: for x9 in rt::iter(&v_answers)? {
        let w11 = x9;
        let u11 = rt::unpack(&w11, 2)?;
        v_said = u11[0].clone();
        v__asked = u11[1].clone();
        if rt::truthy(&rt::method(&rt::g(crate::memory::repeat::n::G_HEDGE), "search", &[v_said.clone()], &[])?) {
            continue 'l10;
        }
        v_sentence = self::_the_sentence(&[v_said.clone()])?;
        if rt::truthy(&v_sentence) {
            return Ok(self::_the_reply(&[v_sentence.clone(), v_memory.clone(), v_clean.clone()])?);
        }
    }
    if rt::truthy(&rt::method(&rt::g(n::G_GET_ANY_GOOD), "search", &[v_clean.clone()], &[])?) {
        return Ok(crate::compose::pick(&[rt::g(n::G_WITHOUT_A_SUBJECT), v_memory.clone(), v_clean.clone()])?);
    }
    return Ok(V::None);
}
static SIG_answer_for: rt::Sig = rt::Sig { name: "answer_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_meant, rt::import_from(crate::memory::ID, "meant")?);
    rt::gset(n::G_DOUBT, rt::pattern(rt::k(K + 5), &V::Int(2))?);
    rt::gset(n::G_ANYONE, rt::pattern(rt::k(K + 6), &V::Int(2))?);
    rt::gset(n::G_LEADS, rt::k(K + 7).clone());
    rt::gset(n::G_GET_ANY_GOOD, rt::pattern(rt::k(K + 8), &V::Int(2))?);
    rt::gset(n::G_WITHOUT_A_SUBJECT, rt::k(K + 9).clone());
    rt::gset(n::G_SAYS_IT, rt::pattern(rt::k(K + 10), &V::Int(2))?);
    rt::gset(n::G__the_sentence, rt::def(&SIG__the_sentence, vec![], self::_the_sentence));
    rt::gset(n::G__two_clauses, rt::def(&SIG__two_clauses, vec![], self::_two_clauses));
    rt::gset(n::G__the_reply, rt::def(&SIG__the_reply, vec![], self::_the_reply));
    rt::gset(n::G_answer_for, rt::def(&SIG_answer_for, vec![], self::answer_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
