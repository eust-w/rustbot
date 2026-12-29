//! Generated from `bot/compose/stepwords.py` by tools/py2rs.py.
//!
//! The words after a plan's "to": the step itself, or the place it goes to.
//!
//! Two lines open the same way and are not the same sentence:
//!
//!     im going to dye my hair pink        a step, so the phrase said back is "dyeing your hair pink"
//!     im going to the gym                 a place, so the phrase said back is "going to the gym"
//!
//! Turning whatever follows a "to" into an -ing word gave people nonsense, because most of what
//! follows a "to" is not a verb: "is that a good idea" after "im going to bed early tonight" was
//! answered "Tell me what matters most about bedding early tonight", "im going to the gym" became
//! "Theing gym - that is your call, not mine", and "im going to town later" became "about towning
//! later". A noun is not a step, and the fold only belongs on a step.
//!
//! The list is a list of steps and not a dictionary of every verb: a word it does not know is said
//! back with its own "going to" in front ("going to spain in may", "going to the gym"), which is
//! always the words the person used and always a phrase a sentence can hold. The failure is then a
//! slightly longer phrase, never a word that does not exist.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 95;
const K: u32 = 8082;

/// Where this module keeps its names.
pub mod n {
    pub const G_STEPS: u32 = 9298;
    pub const G_DOUBLES: u32 = 9299;
    pub const G_IRREGULAR: u32 = 9300;
    pub const G__ing: u32 = 9301;
    pub const G_a_step: u32 = 9302;
    pub const G_said_after_a_to: u32 = 9303;
    pub const G_MOVING_TO: u32 = 9304;
}


/// The -ing form of a step: "learn" -> "learning", "run" -> "running", "dye" -> "dyeing".
pub fn _ing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_short = V::Undef;
    if (!rt::truthy(&v_word) || rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 0 /* ing */).clone()], &[])?)) {
        return Ok(v_word.clone());
    }
    if rt::contains(&rt::g(n::G_IRREGULAR), &v_word)? {
        return Ok(rt::index(&rt::g(n::G_IRREGULAR), &v_word)?);
    }
    if rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 1 /* ie */).clone()], &[])?) {
        return Ok(rt::add(&rt::slice(&v_word, &V::None, &V::Int(-2), &V::None)?, rt::k(K + 2 /* ying */))?);
    }
    if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 3 /* e */).clone()], &[])?) && !rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 4).clone()], &[])?)) {
        return Ok(rt::add(&rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?, rt::k(K + 0 /* ing */))?);
    }
    v_short = V::Bool((rt::le(&V::int(rt::len(&v_word)?), &V::Int(4))? || rt::contains(&rt::g(n::G_DOUBLES), &v_word)?));
    if (rt::truthy(&v_short) && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))? && !rt::contains(rt::k(K + 5 /* aeiouwxy */), &rt::index(&v_word, &V::Int(-1))?)? && rt::contains(rt::k(K + 6 /* aeiou */), &rt::index(&v_word, &V::Int(-2))?)? && (!rt::contains(rt::k(K + 6 /* aeiou */), &rt::index(&v_word, &V::Int(-3))?)? || (rt::eq_str(&rt::index(&v_word, &V::Int(-3))?, "u") && rt::eq_str(&rt::slice(&v_word, &V::Int(-4), &V::Int(-3), &V::None)?, "q")))) {
        return Ok(rt::add(&rt::add(&v_word, &rt::index(&v_word, &V::Int(-1))?)?, rt::k(K + 0 /* ing */))?);
    }
    return Ok(rt::add(&v_word, rt::k(K + 0 /* ing */))?);
}
static SIG__ing: rt::Sig = rt::Sig { name: "_ing", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// True when the word after a plan's "to" is the step itself rather than a place or a thing.
pub fn a_step(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    return Ok(V::Bool(rt::contains(&rt::g(n::G_STEPS), &rt::method(&rt::lower(&rt::strip(&{ let o1 = v_word.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 9 /*  */).clone() } })?)?, "strip", &[rt::k(K + 10 /* .,!? */).clone()], &[])?)?));
}
static SIG_a_step: rt::Sig = rt::Sig { name: "a_step", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The words after a plan's "to", said back as a phrase a sentence can hold.
///
/// "dye my hair pink" -> "dyeing my hair pink"; "the gym" -> "going to the gym"; "bed early
/// tonight" -> "going to bed early tonight". The second is what every phrase the reader cannot
/// vouch for gets, because "going to" takes a noun as happily as a verb.
pub fn said_after_a_to(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    let mut v_ing = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_fold = V::Undef;
    v_phrase = rt::method(&rt::method(rt::k(K + 11 /*   */), "join", &[rt::split(&rt::str(&{ let o2 = v_phrase.clone(); if rt::truthy(&o2) { o2 } else { rt::k(K + 9 /*  */).clone() } }))?], &[])?, "strip", &[rt::k(K + 12 /*  .,!?:; */).clone()], &[])?;
    v_words = rt::split(&v_phrase)?;
    if !rt::truthy(&v_words) {
        return Ok(rt::k(K + 9 /*  */).clone());
    }
    if rt::truthy(&self::a_step(&[rt::index(&v_words, &V::Int(0))?])?) {
        v_fold = { let o3 = v_ing.clone(); if rt::truthy(&o3) { o3 } else { rt::g(n::G__ing) } };
        return Ok(rt::add(&rt::call(&v_fold.clone(), &[rt::index(&v_words, &V::Int(0))?], &[])?, &if rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))? { rt::add(rt::k(K + 11 /*   */), &rt::method(rt::k(K + 11 /*   */), "join", &[rt::slice(&v_words, &V::Int(1), &V::None, &V::None)?], &[])?)? } else { rt::k(K + 9 /*  */).clone() })?);
    }
    return Ok(rt::add(rt::k(K + 13 /* going to  */), &v_phrase)?);
}
static SIG_said_after_a_to: rt::Sig = rt::Sig { name: "said_after_a_to", params: &["phrase", "ing"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_STEPS, rt::b(B::frozenset, &[rt::split(rt::k(K + 14))?], &[])?);
    rt::gset(n::G_DOUBLES, rt::b(B::frozenset, &[rt::split(rt::k(K + 15))?], &[])?);
    rt::gset(n::G_IRREGULAR, rt::k(K + 16).clone());
    rt::gset(n::G__ing, rt::def(&SIG__ing, vec![], self::_ing));
    rt::gset(n::G_a_step, rt::def(&SIG_a_step, vec![], self::a_step));
    rt::gset(n::G_said_after_a_to, rt::def(&SIG_said_after_a_to, vec![V::Undef, V::None], self::said_after_a_to));
    rt::gset(n::G_MOVING_TO, rt::k(K + 17).clone());
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
