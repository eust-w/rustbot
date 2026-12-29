//! Generated from `bot/memory/doing_it.py` by tools/py2rs.py.
//!
//! An ask about how long to do a thing, written out with the thing the chat is about.
//!
//!     i started learning guitar last month
//!     my fingers hurt
//!     how long should i practise          -> "About six weeks for most bones - six for a wrist or
//!                                             collarbone, six to eight for an arm ..."
//!
//! The last line is a question about the practice, and the chat is on the guitar: an answer about a
//! fracture is the wrong answer to a person who has said nothing about a break. The line was read
//! against the line before it, whose words are a complaint about fingers, and the entry on bone
//! healing keys both "fingers" and "how long", so it took the turn.
//!
//! The doing word in the line ("practise") is what the ask is about, and the thing it is done with
//! ("guitar") is what the chat has been doing. Written out with that thing - "how long should i
//! practise guitar?" - the entry filed for the instrument answers seven words, which is the answer
//! the person wanted. The module only offers the rewrites: the caller looks each one up and takes the
//! first that answers with a length, so a line whose thing reaches nothing keeps the turn it had.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 311;
const K: u32 = 56987;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 25059;
    pub const G_topics: u32 = 25060;
    pub const G_LENGTH_ASK: u32 = 25061;
    pub const G_ASK_WORDS: u32 = 25062;
    pub const G_TIME_WORDS: u32 = 25063;
    pub const G_NOT_A_THING_DONE: u32 = 25064;
    pub const G_LOOKBACK: u32 = 25065;
    pub const G__is_doing: u32 = 25066;
    pub const G_doing_word: u32 = 25067;
    pub const G_asks_about_doing: u32 = 25068;
    pub const G__the_things: u32 = 25069;
    pub const G_written_out: u32 = 25070;
    pub const G_A_MOAN: u32 = 25071;
    pub const G_MOAN_VERB: u32 = 25072;
    pub const G_the_ask_behind_a_moan: u32 = 25073;
}


/// Whether this word is one of the things a person does, in the form it is typed in.
///
/// The list is written in the stem form ("start", "learn", "practise") and people type "started"
/// and "learning", so a word counts when a doing word of four letters or more is how it begins.
/// Two-letter stems are left out of that: "dog" begins "do" and no one does a dog.
pub fn _is_doing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_doing = V::Undef;
    if (rt::contains(&rt::g(n::G_NOT_A_THING_DONE), &v_word)? || rt::contains(&rt::g(n::G_NOT_A_THING_DONE), &crate::memory::topics::stem(&[v_word.clone()])?)?) {
        return Ok(V::Bool(false));
    }
    if rt::contains(&rt::g(crate::memory::topics::n::G_ACTION), &v_word)? {
        return Ok(V::Bool(true));
    }
    'l2: for x1 in rt::iter(&rt::g(crate::memory::topics::n::G_ACTION))? {
        v_doing = x1;
        if (rt::lt(&V::int(rt::len(&v_doing)?), &V::Int(4))? || rt::le(&V::int(rt::len(&v_word)?), &V::int(rt::len(&v_doing)?))?) {
            continue 'l2;
        }
        if rt::truthy(&rt::method(&v_word, "startswith", &[v_doing.clone()], &[])?) {
            return Ok(V::Bool(true));
        }
        if (rt::truthy(&rt::method(&v_doing, "endswith", &[rt::k(K + 0 /* e */).clone()], &[])?) && rt::truthy(&rt::method(&v_word, "startswith", &[rt::slice(&v_doing, &V::None, &V::Int(-1), &V::None)?], &[])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__is_doing: rt::Sig = rt::Sig { name: "_is_doing", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The doing word in this line, in the words it is typed in, or None.
pub fn doing_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_word = V::Undef;
    'l4: for x3 in rt::iter(&crate::memory::topics::words(&[v_text.clone()])?)? {
        v_word = x3;
        if rt::truthy(&self::_is_doing(&[v_word.clone()])?) {
            return Ok(v_word.clone());
        }
    }
    return Ok(V::None);
}
static SIG_doing_word: rt::Sig = rt::Sig { name: "doing_word", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether this is a length ask about doing something, in the words it is typed in.
pub fn asks_about_doing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    v_line = rt::str(&{ let o5 = v_text.clone(); if rt::truthy(&o5) { o5 } else { rt::k(K + 1 /*  */).clone() } });
    if !rt::truthy(&rt::method(&rt::g(n::G_LENGTH_ASK), "search", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::is_none(&self::doing_word(&[v_line.clone()])?)));
}
static SIG_asks_about_doing: rt::Sig = rt::Sig { name: "asks_about_doing", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The things this chat has been about, newest first, as the words a line can be written on.
///
/// A thing is what a doing in the chat is done with: the nouns of an earlier line that names
/// something the person does ("started learning guitar" is a practice, and the guitar is what it
/// is done with), minus the doing words themselves (the ask has its own), the time words and the
/// grammar. A line with no doing in it names a state rather than the thing a practice is done
/// with: "my fingers hurt" is what happened to the person, and "how long should i practise
/// finger" is the bone-healing card, which is the fault this module exists for.
pub fn _the_things(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_record = V::Undef;
    let mut v_text = V::Undef;
    let mut v_word = V::Undef;
    v_out = V::list(vec![]);
    'l8: for x6 in rt::iter(&rt::b(B::reversed, &[rt::slice(&{ let o7 = rt::get(&v_memory, rt::k(K + 2 /* topics */))?; if rt::truthy(&o7) { o7 } else { V::list(vec![]) } }, &rt::neg(&rt::g(n::G_LOOKBACK))?, &V::None, &V::None)?], &[])?)? {
        v_record = x6;
        v_text = if rt::isa(&v_record, &[B::dict]) { rt::get(&v_record, rt::k(K + 3 /* text */))? } else { V::None };
        if (!rt::isa(&v_text, &[B::str]) || !rt::truthy(&rt::strip(&v_text)?)) {
            continue 'l8;
        }
        if rt::is_none(&self::doing_word(&[v_text.clone()])?) {
            continue 'l8;
        }
        'l10: for x9 in rt::iter(&crate::memory::topics::keywords(&[v_text.clone()])?)? {
            v_word = x9;
            if (rt::lt(&V::int(rt::len(&v_word)?), &V::Int(4))? || rt::contains(&rt::g(n::G_TIME_WORDS), &v_word)? || rt::truthy(&self::_is_doing(&[v_word.clone()])?)) {
                continue 'l10;
            }
            if !rt::contains(&v_out, &v_word)? {
                let _ = rt::method(&v_out, "append", &[v_word.clone()], &[])?;
            }
        }
    }
    return Ok(v_out.clone());
}
static SIG__the_things: rt::Sig = rt::Sig { name: "_the_things", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The line written out with each thing the chat is about, newest thing first.
///
/// Empty when the line is not a length ask about doing something, when it names a thing of its
/// own that is not the ask's grammar ("how long should i practise guitar" needs no rewrite), or
/// when the chat has done nothing yet.
pub fn written_out(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_out = V::Undef;
    let mut v_thing = V::Undef;
    v_said = rt::method(&rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::str(&{ let o11 = v_text.clone(); if rt::truthy(&o11) { o11 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?, "rstrip", &[rt::k(K + 5 /* ?.!  */).clone()], &[])?;
    if !rt::truthy(&self::asks_about_doing(&[v_said.clone()])?) {
        return Ok(rt::k(K + 6).clone());
    }
    if { let mut r12 = false;
    'g12: for x13 in rt::iter(&rt::split(&rt::lower(&v_said)?)?)? {
    let v_word = x13;
    if (!rt::contains(&rt::g(n::G_ASK_WORDS), &v_word)? && !rt::truthy(&self::_is_doing(&[v_word.clone()])?)) { r12 = true; break 'g12; }
    }
r12 } {
        return Ok(rt::k(K + 6).clone());
    }
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(rt::k(K + 6).clone());
    }
    v_out = V::list(vec![]);
    'l15: for x14 in rt::iter(&self::_the_things(&[v_memory.clone()])?)? {
        v_thing = x14;
        let _ = rt::method(&v_out, "append", &[rt::add(&rt::add(&rt::add(&v_said, rt::k(K + 4 /*   */))?, &v_thing)?, rt::k(K + 7 /* ? */))?], &[])?;
        let _ = rt::method(&v_out, "append", &[rt::add(&rt::add(&rt::add(&v_said, rt::k(K + 4 /*   */))?, &v_thing)?, rt::k(K + 8 /*  each day? */))?], &[])?;
    }
    return Ok(rt::b(B::tuple, &[v_out.clone()], &[])?);
}
static SIG_written_out: rt::Sig = rt::Sig { name: "written_out", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The how-to ask behind "i always get rice wrong", or "" when the line is not that.
///
/// Only the rewrite is offered; the caller looks it up and takes the answer only when it is
/// about the thing the person named, because read loosely the rewrite reaches anything ("how do
/// i get the kids to bed right" reaches the frost card, which is none of it).
pub fn the_ask_behind_a_moan(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_match = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_verb = V::Undef;
    v_said = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::str(&{ let o16 = v_text.clone(); if rt::truthy(&o16) { o16 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    if (!rt::truthy(&v_said) || rt::gt(&V::int(rt::len(&rt::split(&v_said)?)?), &V::Int(12))?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_match = rt::method(&rt::g(n::G_A_MOAN), "search", &[v_said.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_thing = rt::method(&rt::method(&v_match, "group", &[rt::k(K + 9 /* thing */).clone()], &[])?, "strip", &[rt::k(K + 10 /*  , */).clone()], &[])?;
    if (!rt::truthy(&rt::split(&v_thing)?) || rt::gt(&V::int(rt::len(&rt::split(&v_thing)?)?), &V::Int(4))?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if !rt::truthy(&crate::memory::topics::keywords(&[v_thing.clone()])?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_verb = rt::lower(&{ let o17 = rt::method(&v_match, "group", &[rt::k(K + 12 /* verb */).clone()], &[])?; if rt::truthy(&o17) { o17 } else { rt::k(K + 11 /* get */).clone() } })?;
    return Ok(rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 13 /* how do i  */), &rt::method(&rt::g(n::G_MOAN_VERB), "get", &[v_verb.clone(), v_verb.clone()], &[])?)?, rt::k(K + 4 /*   */))?, &v_thing)?, rt::k(K + 14 /*  right? */))?);
}
static SIG_the_ask_behind_a_moan: rt::Sig = rt::Sig { name: "the_ask_behind_a_moan", params: &["text"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_topics, rt::import_from(crate::memory::ID, "topics")?);
    rt::gset(n::G_LENGTH_ASK, rt::pattern(rt::k(K + 15), &V::Int(2))?);
    rt::gset(n::G_ASK_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 16))?], &[])?);
    rt::gset(n::G_TIME_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 17))?], &[])?);
    rt::gset(n::G_NOT_A_THING_DONE, rt::b(B::frozenset, &[rt::split(rt::k(K + 18 /* heal recover bleed */))?], &[])?);
    rt::gset(n::G_LOOKBACK, V::Int(12));
    rt::gset(n::G__is_doing, rt::def(&SIG__is_doing, vec![], self::_is_doing));
    rt::gset(n::G_doing_word, rt::def(&SIG_doing_word, vec![], self::doing_word));
    rt::gset(n::G_asks_about_doing, rt::def(&SIG_asks_about_doing, vec![], self::asks_about_doing));
    rt::gset(n::G__the_things, rt::def(&SIG__the_things, vec![], self::_the_things));
    rt::gset(n::G_written_out, rt::def(&SIG_written_out, vec![], self::written_out));
    rt::gset(n::G_A_MOAN, rt::pattern(rt::k(K + 19), &V::Int(2))?);
    rt::gset(n::G_MOAN_VERB, rt::k(K + 20).clone());
    rt::gset(n::G_the_ask_behind_a_moan, rt::def(&SIG_the_ask_behind_a_moan, vec![], self::the_ask_behind_a_moan));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
