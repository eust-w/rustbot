//! Generated from `bot/modules/particles.py` by tools/py2rs.py.
//!
//! The tail of a phrasal verb belongs to the verb, not to the thing the person named.
//!
//! "i need my dress taken up" names a dress, and what they want done to it. The bot read the last
//! word as the thing and asked "What kind of up do you usually go for?"; "i need my car washed" got
//! "What kind of washed do you usually go for?". Neither is a sentence a person can answer, because
//! the thing being talked about is the dress and the car, and the rest of the line says what is to be
//! done to it.
//!
//! So the words that make up a "something done" tail - the verb of it and its particle - are kept
//! here, and `bot/modules/chat.py` asks this module before it decides a thing comes in kinds. The
//! list is deliberately only the verbs people use for work somebody else does on something of theirs,
//! so an ordinary "i need my car" or "i want a clean shirt" is untouched.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 475;
const K: u32 = 70134;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 36372;
    pub const G_A_PARTICLE: u32 = 36373;
    pub const G_A_VERB_TAIL: u32 = 36374;
    pub const G_a_thing_without_its_tail: u32 = 36375;
    pub const G_a_job_word: u32 = 36376;
}


/// The thing said back without the job worded after it: "your dress taken up" -> "your dress".
///
/// Only whole words come off, and never the last one: a line that is all tail keeps what it has,
/// because an empty thing is worse than an awkward one.
pub fn a_thing_without_its_tail(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::split(&rt::str(&{ let o1 = v_said.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } }))?;
    'l2: loop {
        if !(rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))? && rt::contains(&rt::bit_or(&rt::g(n::G_A_PARTICLE), &rt::g(n::G_A_VERB_TAIL))?, &rt::method(&rt::lower(&rt::index(&v_words, &V::Int(-1))?)?, "strip", &[rt::k(K + 1 /* .,!? */).clone()], &[])?)?) { break 'l2; }
        let _ = rt::method(&v_words, "pop", &[], &[])?;
    }
    return Ok(rt::method(rt::k(K + 2 /*   */), "join", &[v_words.clone()], &[])?);
}
static SIG_a_thing_without_its_tail: rt::Sig = rt::Sig { name: "a_thing_without_its_tail", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// True when this word is the verb or particle of a job, not a thing to pick a kind of.
pub fn a_job_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    return Ok(V::Bool(rt::contains(&rt::bit_or(&rt::g(n::G_A_VERB_TAIL), &rt::g(n::G_A_PARTICLE))?, &rt::method(&rt::lower(&rt::str(&{ let o3 = v_word.clone(); if rt::truthy(&o3) { o3 } else { rt::k(K + 0 /*  */).clone() } }))?, "strip", &[rt::k(K + 3 /*  .,!?;:'\"() */).clone()], &[])?)?));
}
static SIG_a_job_word: rt::Sig = rt::Sig { name: "a_job_word", params: &["word"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_A_PARTICLE, rt::b(B::frozenset, &[rt::split(rt::k(K + 4 /* up down in out off over away along through round back */))?], &[])?);
    rt::gset(n::G_A_VERB_TAIL, rt::b(B::frozenset, &[rt::split(rt::k(K + 5))?], &[])?);
    rt::gset(n::G_a_thing_without_its_tail, rt::def(&SIG_a_thing_without_its_tail, vec![], self::a_thing_without_its_tail));
    rt::gset(n::G_a_job_word, rt::def(&SIG_a_job_word, vec![], self::a_job_word));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
