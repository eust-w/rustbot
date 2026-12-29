//! Generated from `bot/compose/thread_detail.py` by tools/py2rs.py.
//!
//! A detail added to a thread, answered as a detail of that thread.
//!
//! The turn that goes wrong in the census is not the question, it is the sentence before it. A
//! person gives the bot something to work with - "she doesnt like surprises" at a party being
//! planned, "it was fine for two years" about a boiler, "ive said no once already" about a boss -
//! and the bot answers "I'm listening - say more if it helps", or says the line back ("Got it -
//! you've said no once already"), or shrugs at a search. The next turn, phrased as a question, gets
//! a real card: the bot had the thread all along and spent one turn of it saying nothing.
//!
//! So this reading takes that turn. Three kinds of detail are worth one question each, and the
//! question is the one that decides what happens next:
//!
//! * a **limit** somebody in the plan has ("she doesnt like surprises", "my dad wont eat pork",
//!   "one of us doesnt drink") - the plan works round it, and what matters is whether it is a hard
//!   no or a thing to keep off the plan;
//! * an **attempt** already made ("ive said no once already", "we tried that") - what matters is
//!   how it went down;
//! * a **history** ("it was fine for two years", "it started in march") - what matters is what
//!   changed, or how often it is happening now.
//!
//! Nothing here holds a fact about the world. The reply is the person's own clause said back once,
//! short, with the question that follows from it, which is what a friend does with a detail dropped
//! into a conversation. It speaks only where the composer would otherwise have said nothing about
//! the line - a hedge, the line given back, or a stock line that names none of it - so any reader
//! that found its own answer keeps the turn.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 110;
const K: u32 = 8694;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 9755;
    pub const G__a_hedge: u32 = 9756;
    pub const G_restates_the_line: u32 = 9757;
    pub const G_unlike_the_line: u32 = 9758;
    pub const G__fallback: u32 = 9759;
    pub const G_A_LIMIT: u32 = 9760;
    pub const G_A_PERSON: u32 = 9761;
    pub const G_A_MACHINE_VERB: u32 = 9762;
    pub const G__A_SAYING: u32 = 9763;
    pub const G_AN_ATTEMPT: u32 = 9764;
    pub const G_A_HISTORY: u32 = 9765;
    pub const G__REPLIES: u32 = 9766;
    pub const G__TIDY: u32 = 9767;
    pub const G__LEAD: u32 = 9768;
    pub const G__QUESTION_OPEN: u32 = 9769;
    pub const G__clean_line: u32 = 9770;
    pub const G_SERIOUS: u32 = 9771;
    pub const G_the_thread_is_serious: u32 = 9772;
    pub const G_fallback_heavy: u32 = 9773;
    pub const G_the_clause_said_back: u32 = 9774;
    pub const G_the_kind_of_detail: u32 = 9775;
    pub const G_detail_pool: u32 = 9776;
    pub const G__SECOND_PERSON_WORDS: u32 = 9777;
    pub const G__second_person: u32 = 9778;
    pub const G_says_nothing_about_the_line: u32 = 9779;
}


pub fn _clean_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?, "replace", &[rt::k(K + 2 /* ’ */).clone(), rt::k(K + 3 /* ' */).clone()], &[])?)?], &[])?);
}
static SIG__clean_line: rt::Sig = rt::Sig { name: "_clean_line", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when this thread is about somebody's health, safety or grief rather than a plan.
pub fn the_thread_is_serious(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_turns = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::add(&rt::add(&rt::join(rt::k(K + 0 /*   */), { let mut l2: Vec<V> = Vec::new();
    for x3 in rt::iter(&{ let o4 = v_turns.clone(); if rt::truthy(&o4) { o4 } else { rt::k(K + 4).clone() } })? {
    let v_one = x3;
    l2.push(rt::str(&{ let o5 = rt::get(&v_one, rt::k(K + 5 /* user */))?; if rt::truthy(&o5) { o5 } else { rt::k(K + 1 /*  */).clone() } }));
    }
l2 })?, rt::k(K + 0 /*   */))?, &rt::str(&{ let o6 = v_line.clone(); if rt::truthy(&o6) { o6 } else { rt::k(K + 1 /*  */).clone() } }))?;
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_SERIOUS), "search", &[v_said.clone()], &[])?)));
}
static SIG_the_thread_is_serious: rt::Sig = rt::Sig { name: "the_thread_is_serious", params: &["turns", "line"], positional: 2, vararg: false, kwarg: false };

/// True when the thread is heavy news, read through the composer's own test for it.
pub fn fallback_heavy(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_turns = a[0].clone();
    let r7: Result<(), rt::Exc> = 't7: {
        return Ok(V::Bool((rt::truthy(&rt::tr!('t7, crate::compose::badnews::reads_as_heavy_news(&[rt::tr!('t7, self::_clean_line(&[rt::tr!('t7, rt::get(&rt::tr!('t7, rt::index(&v_turns, &V::Int(-1))), rt::k(K + 5 /* user */)))]))]))) || rt::truthy(&rt::tr!('t7, crate::compose::fallback::_the_thread_is_heavy(&[{ let mut d8 = rt::Dict::default();
rt::tr!('t7, rt::dict_put(&mut d8, rt::k(K + 6 /* turns */).clone(), v_turns.clone()));
V::dict(d8) }]))))));
        Ok(())
    };
    if let Err(e7) = r7 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG_fallback_heavy: rt::Sig = rt::Sig { name: "fallback_heavy", params: &["turns"], positional: 1, vararg: false, kwarg: false };

/// The person's clause, as the bot would write it: leading join words off, punctuation off.
pub fn the_clause_said_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_shorter = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_instead = V::Undef;
    v_said = rt::method(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o9 = v_text.clone(); if rt::truthy(&o9) { o9 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?, "strip", &[rt::k(K + 7 /*  .,!?- */).clone()], &[])?;
    'l10: loop {
        v_shorter = rt::method(&rt::g(n::G__LEAD), "sub", &[rt::k(K + 1 /*  */).clone(), v_said.clone()], &[])?;
        if rt::eq(&v_shorter, &v_said) {
            break 'l10;
        }
        v_said = v_shorter.clone();
    }
    'l12: for x11 in rt::iter(&rt::g(n::G__TIDY))? {
        let w13 = x11;
        let u13 = rt::unpack(&w13, 2)?;
        v_pattern = u13[0].clone();
        v_instead = u13[1].clone();
        v_said = rt::b(B::re_sub, &[v_pattern.clone(), v_instead.clone(), v_said.clone()], &[("flags", V::Int(2))])?;
    }
    if !rt::truthy(&v_said) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    return Ok(rt::add(&rt::method(&rt::index(&v_said, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?);
}
static SIG_the_clause_said_back: rt::Sig = rt::Sig { name: "the_clause_said_back", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Which kind of detail the line drops into the thread, or None when it drops none.
pub fn the_kind_of_detail(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    if (rt::truthy(&rt::method(&rt::g(n::G_A_LIMIT), "search", &[v_clean.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_A_PERSON), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_MACHINE_VERB), "search", &[v_clean.clone()], &[])?)) {
        return Ok(rt::k(K + 8 /* limit */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_AN_ATTEMPT), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 9 /* attempt */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_HISTORY), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 10 /* history */).clone());
    }
    return Ok(V::None);
}
static SIG_the_kind_of_detail: rt::Sig = rt::Sig { name: "the_kind_of_detail", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The one question the detail raises, or None when this turn is not that turn.
pub fn detail_pool(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_said = V::Undef;
    v_clean = self::_clean_line(&[v_clean.clone()])?;
    if (rt::lt(&V::int(rt::len(&rt::split(&v_clean)?)?), &V::Int(3))? || rt::contains(&v_clean, rt::k(K + 11 /* ? */))? || rt::truthy(&rt::method(&rt::g(n::G__QUESTION_OPEN), "match", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_turns = V::list({ let mut l14: Vec<V> = Vec::new();
    for x15 in rt::iter(&{ let o16 = rt::get(&{ let o18 = v_memory.clone(); if rt::truthy(&o18) { o18 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* turns */))?; if rt::truthy(&o16) { o16 } else { V::list(vec![]) } })? {
    let v_turn = x15;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l14.push(v_turn.clone());
    }
l14 });
    if !rt::truthy(&v_turns) {
        return Ok(V::None);
    }
    if (rt::truthy(&self::fallback_heavy(&[v_turns.clone()])?) || rt::truthy(&self::the_thread_is_serious(&[v_turns.clone(), rt::default(n::G_the_thread_is_serious, 1)])?)) {
        return Ok(V::None);
    }
    v_kind = self::the_kind_of_detail(&[v_clean.clone()])?;
    if !rt::truthy(&v_kind) {
        return Ok(V::None);
    }
    v_clause = self::the_clause_said_back(&[v_clean.clone()])?;
    if rt::lt(&V::int(rt::len(&rt::split(&v_clause)?)?), &V::Int(3))? {
        return Ok(V::None);
    }
    v_said = self::_second_person(&[v_clause.clone()])?;
    return Ok(V::tuple({ let mut l19: Vec<V> = Vec::new();
    for x20 in rt::iter(&rt::index(&rt::g(n::G__REPLIES), &v_kind)?)? {
    let v_line = x20;
    l19.push(rt::rem(&v_line, &v_said)?);
    }
l19 }));
}
static SIG_detail_pool: rt::Sig = rt::Sig { name: "detail_pool", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

pub fn _second_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_at = V::Undef;
    let mut v_word = V::Undef;
    let mut v_core = V::Undef;
    let mut v_swap = V::Undef;
    v_words = V::list(vec![]);
    'l23: for x21 in rt::iter(&rt::b(B::enumerate, &[rt::split(&rt::str(&{ let o22 = v_clause.clone(); if rt::truthy(&o22) { o22 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)? {
        let w24 = x21;
        let u24 = rt::unpack(&w24, 2)?;
        v_at = u24[0].clone();
        v_word = u24[1].clone();
        v_core = rt::method(&v_word, "rstrip", &[rt::k(K + 12 /* ,.?! */).clone()], &[])?;
        v_swap = rt::get(&rt::g(n::G__SECOND_PERSON_WORDS), &rt::method(&rt::method(&rt::lower(&v_core)?, "replace", &[rt::k(K + 2 /* ’ */).clone(), rt::k(K + 3 /* ' */).clone()], &[])?, "replace", &[rt::k(K + 3 /* ' */).clone(), rt::k(K + 3 /* ' */).clone()], &[])?)?;
        if !rt::truthy(&v_swap) {
            let _ = rt::method(&v_words, "append", &[v_word.clone()], &[])?;
            continue 'l23;
        }
        if rt::eq(&v_at, &V::Int(0)) {
            v_swap = rt::add(&rt::method(&rt::slice(&v_swap, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_swap, &V::Int(1), &V::None, &V::None)?)?;
        }
        let _ = rt::method(&v_words, "append", &[rt::add(&v_swap, &rt::slice(&v_word, &V::int(rt::len(&v_core)?), &V::None, &V::None)?)?], &[])?;
    }
    return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[v_words.clone()], &[])?);
}
static SIG__second_person: rt::Sig = rt::Sig { name: "_second_person", params: &["clause"], positional: 1, vararg: false, kwarg: false };

/// True when a reply is a hedge, the line given back, or a stock line about nothing.
pub fn says_nothing_about_the_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_about = V::Undef;
    let mut v_said = V::Undef;
    v_reply = rt::str(&{ let o25 = v_reply.clone(); if rt::truthy(&o25) { o25 } else { rt::k(K + 1 /*  */).clone() } });
    if !rt::truthy(&rt::strip(&v_reply)?) {
        return Ok(V::Bool(true));
    }
    if rt::gt(&V::int(rt::len(&rt::split(&v_reply)?)?), &V::Int(22))? {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&crate::compose::aboutness::is_a_hedge(&[v_reply.clone()])?) || rt::truthy(&crate::compose::aboutness::restates_the_line(&[v_reply.clone(), v_text.clone()])?)) {
        return Ok(V::Bool(true));
    }
    let w26 = crate::compose::aboutness::unlike_the_line(&[v_reply.clone(), v_text.clone()])?;
    let u26 = rt::unpack(&w26, 2)?;
    v_about = u26[0].clone();
    v_said = u26[1].clone();
    return Ok(V::Bool((rt::truthy(&v_about) && !rt::truthy(&v_said))));
}
static SIG_says_nothing_about_the_line: rt::Sig = rt::Sig { name: "says_nothing_about_the_line", params: &["reply", "text"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G__a_hedge, rt::import_from(crate::compose::aboutness::ID, "is_a_hedge")?);
    rt::gset(n::G_restates_the_line, rt::import_from(crate::compose::aboutness::ID, "restates_the_line")?);
    rt::gset(n::G_unlike_the_line, rt::import_from(crate::compose::aboutness::ID, "unlike_the_line")?);
    rt::gset(n::G__fallback, rt::import_from(crate::compose::ID, "fallback")?);
    rt::gset(n::G_A_LIMIT, rt::pattern(rt::k(K + 13), &V::Int(2))?);
    rt::gset(n::G_A_PERSON, rt::pattern(rt::k(K + 14), &V::Int(2))?);
    rt::gset(n::G_A_MACHINE_VERB, rt::pattern(rt::k(K + 15), &V::Int(2))?);
    rt::gset(n::G__A_SAYING, rt::k(K + 16).clone());
    rt::gset(n::G_AN_ATTEMPT, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 17), &rt::g_checked(n::G__A_SAYING, "_A_SAYING")?)?, rt::k(K + 18 /* )\\b|\\b(?: */))?, &rt::g_checked(n::G__A_SAYING, "_A_SAYING")?)?, rt::k(K + 19 /* )\\s+(?:that|it|him|her|them)\\b|\\b(?:already|just)\\s+(?: */))?, &rt::g_checked(n::G__A_SAYING, "_A_SAYING")?)?, rt::k(K + 20 /* )\\b|\\bi\\s+did\\s+that\\b|\\bsaid\\s+no\\b) */))?, &V::Int(2))?);
    rt::gset(n::G_A_HISTORY, rt::pattern(rt::k(K + 21), &V::Int(2))?);
    rt::gset(n::G__REPLIES, rt::k(K + 22).clone());
    rt::gset(n::G__TIDY, rt::add(rt::k(K + 23), &V::tuple({ let mut l27: Vec<V> = Vec::new();
    for x28 in rt::iter(rt::k(K + 24))? {
    let v_word = x28;
    l27.push(V::tuple(vec![rt::rem(rt::k(K + 25 /* \\b%s\\b */), &v_word)?, rt::method(&v_word, "capitalize", &[], &[])?]));
    }
l27 }))?);
    rt::gset(n::G__LEAD, rt::pattern(rt::k(K + 26 /* ^(?:and|but|so|also|well|ok|okay|oh|ah|right|yeah|yes)\\s+ */), &V::Int(2))?);
    rt::gset(n::G__QUESTION_OPEN, rt::pattern(rt::k(K + 27), &V::Int(2))?);
    rt::gset(n::G__clean_line, rt::def(&SIG__clean_line, vec![], self::_clean_line));
    rt::gset(n::G_SERIOUS, rt::pattern(rt::k(K + 28), &V::Int(2))?);
    rt::gset(n::G_the_thread_is_serious, rt::def(&SIG_the_thread_is_serious, vec![V::Undef, rt::k(K + 1 /*  */).clone()], self::the_thread_is_serious));
    rt::gset(n::G_fallback_heavy, rt::def(&SIG_fallback_heavy, vec![], self::fallback_heavy));
    rt::gset(n::G_the_clause_said_back, rt::def(&SIG_the_clause_said_back, vec![], self::the_clause_said_back));
    rt::gset(n::G_the_kind_of_detail, rt::def(&SIG_the_kind_of_detail, vec![], self::the_kind_of_detail));
    rt::gset(n::G_detail_pool, rt::def(&SIG_detail_pool, vec![], self::detail_pool));
    rt::gset(n::G__SECOND_PERSON_WORDS, rt::k(K + 29).clone());
    rt::gset(n::G__second_person, rt::def(&SIG__second_person, vec![], self::_second_person));
    rt::gset(n::G_says_nothing_about_the_line, rt::def(&SIG_says_nothing_about_the_line, vec![], self::says_nothing_about_the_line));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
