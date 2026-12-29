//! Generated from `bot/memory/rename.py` by tools/py2rs.py.
//!
//! A pet whose name has moved in the sentence: "we renamed him max", "hes max now".
//!
//! The store reads a name put right ("no hes called max") and a name given ("my dog is called rex"),
//! but not the line that says in as many words that the name has changed, and it kept the name it
//! had:
//!
//! ```
//! my dog is called rex / we renamed him max / whats my dog called
//!   before: You've got a dog called Rex.
//!   after:  You've got a dog called Max.
//! ```
//!
//! The frames are closed because each of them says a name has changed: `renamed`, `i changed it to`,
//! `we call him ... now`, `he answers to`, `now called`, `hes max now`. A line with only a pronoun
//! and a name in it ("hes max") is as often a fact about somebody as a rename, so it is not read
//! here.
//!
//! Two things keep this off the lines that only look like a rename. The name has to stand bare (a
//! determiner in front of it makes it a thing: "we renamed the pub", "he goes by the gate now"), and
//! the line has to be about the animal - a person in it is somebody else's name ("my son changed his
//! name to sam", "i changed my name to max").
//!
//! This lives here, and not in `bot/modules/memory_store.py`, because that file is at the size the
//! runtime allows; the store calls it the way it calls the other memory readers.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 366;
const K: u32 = 61018;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 28042;
    pub const G_extract: u32 = 28043;
    pub const G_RENAMING: u32 = 28044;
    pub const G_AFTER_A_NEW_NAME: u32 = 28045;
    pub const G_NOT_A_NEW_NAME: u32 = 28046;
    pub const G_A_THING_IN_FRONT: u32 = 28047;
    pub const G_A_PERSON_IN_THE_LINE: u32 = 28048;
    pub const G_THE_PERSONS_OWN_NAME: u32 = 28049;
    pub const G_moves: u32 = 28050;
    pub const G_the_name_it_gave: u32 = 28051;
    pub const G_the_name_a_line_moved_on: u32 = 28052;
}


/// True when the line says in as many words that a name has changed.
pub fn moves(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_low = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_RENAMING), "search", &[rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o1 = v_low.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?], &[])?)));
}
static SIG_moves: rt::Sig = rt::Sig { name: "moves", params: &["low"], positional: 1, vararg: false, kwarg: false };

/// The name at the end of a line that says the name has moved, or "".
///
/// People put the new name where the new name goes - at the end: "we renamed him max", "i changed
/// it to max", "he is now called max", "hes max now". Only the last word that is not a word the
/// line trails off with is read, and only when it holds up as a name on its own
/// (`facts.a_name_could_be`), so "i changed it to friday" and "we renamed him to the vet" keep
/// their own reading.
pub fn the_name_it_gave(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_low = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    v_words = V::list({ let mut l2: Vec<V> = Vec::new();
    for x3 in rt::iter(&rt::split(&rt::str(&{ let o4 = v_low.clone(); if rt::truthy(&o4) { o4 } else { rt::k(K + 1 /*  */).clone() } }))?)? {
    let v_word = x3;
    l2.push(rt::method(&v_word, "strip", &[rt::k(K + 2 /* .,!?;:'\" */).clone()], &[])?);
    }
l2 });
    'l5: loop {
        if !(rt::truthy(&v_words) && rt::contains(&rt::g(n::G_AFTER_A_NEW_NAME), &rt::lower(&rt::index(&v_words, &V::Int(-1))?)?)?) { break 'l5; }
        let _ = rt::method(&v_words, "pop", &[], &[])?;
    }
    if !rt::truthy(&v_words) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_word = rt::index(&v_words, &V::Int(-1))?;
    if (rt::lt(&V::int(rt::len(&v_word)?), &V::Int(2))? || rt::contains(&rt::g(n::G_NOT_A_NEW_NAME), &rt::lower(&v_word)?)?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if (rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))? && rt::contains(&rt::g(n::G_A_THING_IN_FRONT), &rt::lower(&rt::index(&v_words, &V::Int(-2))?)?)?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    return Ok(if rt::truthy(&crate::memory::facts::a_name_could_be(&[v_word.clone()])?) { v_word.clone() } else { rt::k(K + 1 /*  */).clone() });
}
static SIG_the_name_it_gave: rt::Sig = rt::Sig { name: "the_name_it_gave", params: &["low"], positional: 1, vararg: false, kwarg: false };

/// The new name for the animal a rename line is about, or "".
///
/// `pets` is the store's list and `animal_named` says whether the line names the animal ("we
/// renamed the dog milo"). Either the line names the animal, or the rename verb has a bare
/// pronoun for its object and the store holds one named animal, which is what the pronoun is
/// ("we renamed him max", "hes max now"). A line that names a person, or says the person's own
/// name has changed, is never the pet's rename.
pub fn the_name_a_line_moved_on(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_low = a[0].clone();
    let mut v_pets = a[1].clone();
    let mut v_animal_named = a[2].clone();
    v_low = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o6 = v_low.clone(); if rt::truthy(&o6) { o6 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    if (!rt::truthy(&v_low) || rt::truthy(&rt::method(&rt::g(n::G_A_PERSON_IN_THE_LINE), "search", &[v_low.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_THE_PERSONS_OWN_NAME), "search", &[v_low.clone()], &[])?)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_pets = V::list({ let mut l7: Vec<V> = Vec::new();
    for x8 in rt::iter(&{ let o9 = v_pets.clone(); if rt::truthy(&o9) { o9 } else { rt::k(K + 3).clone() } })? {
    let v_pet = x8;
    if !rt::isa(&v_pet, &[B::dict]) { continue; }
    l7.push(v_pet.clone());
    }
l7 });
    if !rt::truthy(&v_pets) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if (!rt::truthy(&v_animal_named) && !rt::eq(&V::int(rt::len(&V::list({ let mut l10: Vec<V> = Vec::new();
    for x11 in rt::iter(&v_pets)? {
    let v_pet = x11;
    if !rt::truthy(&rt::get(&v_pet, rt::k(K + 4 /* name */))?) { continue; }
    l10.push(v_pet.clone());
    }
l10 }))?), &V::Int(1))) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    return Ok(self::the_name_it_gave(&[v_low.clone()])?);
}
static SIG_the_name_a_line_moved_on: rt::Sig = rt::Sig { name: "the_name_a_line_moved_on", params: &["low", "pets", "animal_named"], positional: 3, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_extract, rt::import_from(crate::memory::ID, "facts")?);
    rt::gset(n::G_RENAMING, rt::pattern(rt::k(K + 5), &V::Int(2))?);
    rt::gset(n::G_AFTER_A_NEW_NAME, rt::b(B::frozenset, &[rt::split(rt::k(K + 6))?], &[])?);
    rt::gset(n::G_NOT_A_NEW_NAME, rt::b(B::frozenset, &[rt::split(rt::k(K + 7))?], &[])?);
    rt::gset(n::G_A_THING_IN_FRONT, rt::b(B::frozenset, &[rt::split(rt::k(K + 8))?], &[])?);
    rt::gset(n::G_A_PERSON_IN_THE_LINE, rt::pattern(rt::k(K + 9), &V::Int(2))?);
    rt::gset(n::G_THE_PERSONS_OWN_NAME, rt::pattern(rt::k(K + 10 /* \\b(?:my|our)\\s+names?\\b */), &V::Int(2))?);
    rt::gset(n::G_moves, rt::def(&SIG_moves, vec![], self::moves));
    rt::gset(n::G_the_name_it_gave, rt::def(&SIG_the_name_it_gave, vec![], self::the_name_it_gave));
    rt::gset(n::G_the_name_a_line_moved_on, rt::def(&SIG_the_name_a_line_moved_on, vec![], self::the_name_a_line_moved_on));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
