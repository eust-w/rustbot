//! Generated from `bot/memory/reminded.py` by tools/py2rs.py.
//!
//! A line that asks to be reminded of the thing they told us about, and not about the world.
//!
//! "my boiler keeps losing pressure" then "what was wrong with my boiler again" is the person
//! going back over what they said: the past tense and the "again" are the reminder, and the answer
//! they want is their own line. Read as a question about the world it is a fault to diagnose, so
//! the answers lane took it and handed back the flow-temperature card, and the store - which had
//! the boiler on file - was never asked.
//!
//! The reading is a shape, not a phrase. What makes a line this ask is all three of:
//!
//!   * a past-tense ask ("what was", "what did", "remind me what was"),
//!   * an ask about a thing's state rather than its price or its recipe ("wrong", "up", "the
//!     problem", "happening", "keep doing"), and
//!   * a thing named after "with" - "with my boiler", "with the car", "with it" - where the thing
//!     is one they really did say something about earlier. A boiler they only heard the bot
//!     mention is not theirs to be reminded of, and a present-tense "what's wrong with my boiler"
//!     is a fault to diagnose, not a reminder: only the past tense and the reminding frames below
//!     (with "again", with "remind me") make it about the chat.
//!
//! A pronoun is the thing the understanding engine resolved it to (`memory["understood"]["ref"]`),
//! which is how "what was wrong with it again" reaches the boiler and not the last line said.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 365;
const K: u32 = 60999;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 28018;
    pub const G_recent: u32 = 28019;
    pub const G_content: u32 = 28020;
    pub const G_forms: u32 = 28021;
    pub const G_stem: u32 = 28022;
    pub const G_WITH_THE_THING: u32 = 28023;
    pub const G_TRAILING: u32 = 28024;
    pub const G_EMPTY: u32 = 28025;
    pub const G_STATE_ASKS: u32 = 28026;
    pub const G_STATE_SAID: u32 = 28027;
    pub const G_IN_THE_PAST: u32 = 28028;
    pub const G_AGAIN: u32 = 28029;
    pub const G_REMINDING: u32 = 28030;
    pub const G_THEIR_THING: u32 = 28031;
    pub const G_ASK_WORDS: u32 = 28032;
    pub const G_THING_TAIL: u32 = 28033;
    pub const G_WHAT_IT_DID: u32 = 28034;
    pub const G__trim: u32 = 28035;
    pub const G__said_before: u32 = 28036;
    pub const G_the_thing: u32 = 28037;
    pub const G__the_thing_itself: u32 = 28038;
    pub const G__resolved: u32 = 28039;
    pub const G__said_what_was_wrong: u32 = 28040;
    pub const G_about_a_thing_they_said: u32 = 28041;
}


/// The named thing without the words that point at the remembering rather than the thing.
pub fn _trim(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_kept = V::Undef;
    v_kept = V::list({ let mut l1: Vec<V> = Vec::new();
    for x2 in rt::iter(&rt::split(&rt::str(&{ let o3 = v_words.clone(); if rt::truthy(&o3) { o3 } else { rt::k(K + 0 /*  */).clone() } }))?)? {
    let v_word = x2;
    if !!rt::contains(&rt::g(n::G_TRAILING), &rt::lower(&v_word)?)? { continue; }
    l1.push(v_word.clone());
    }
l1 });
    return Ok(rt::method(&rt::method(rt::k(K + 1 /*   */), "join", &[v_kept.clone()], &[])?, "strip", &[rt::k(K + 2 /*  .,!? */).clone()], &[])?);
}
static SIG__trim: rt::Sig = rt::Sig { name: "_trim", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// True when one of their own earlier lines names this thing.
///
/// The guard is what keeps the reading to the chat: a boiler the bot mentioned, or one named
/// for the first time in the ask itself ("my boiler is making a noise again" / "what was wrong
/// with my boiler again" in the same breath), has no line of theirs to be reminded of.
pub fn _said_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    let mut v_said = V::Undef;
    v_words = V::list({ let mut l4: Vec<V> = Vec::new();
    for x5 in rt::iter(&crate::memory::topics::content(&[v_thing.clone()])?)? {
    let v_word = x5;
    if !!rt::contains(&rt::g(n::G_EMPTY), &v_word)? { continue; }
    l4.push(v_word.clone());
    }
l4 });
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(false));
    }
    'l7: for x6 in rt::iter(&crate::memory::recent(&[v_memory.clone(), V::Int(12)])?)? {
        v_turn = x6;
        v_line = if rt::isa(&v_turn, &[B::dict]) { rt::get(&v_turn, rt::k(K + 3 /* user */))? } else { V::None };
        if !rt::truthy(&v_line) {
            continue 'l7;
        }
        v_said = rt::b(B::set, &[crate::memory::topics::content(&[v_line.clone()])?], &[])?;
        if { let mut r8 = true;
        'g8: for x9 in rt::iter(&v_words)? {
        let v_word = x9;
        if !{ let mut r10 = false;
        'g10: for x11 in rt::iter(&v_said)? {
        let v_seen = x11;
        if (rt::eq(&v_word, &v_seen) || rt::meets(&crate::memory::topics::forms(&[v_word.clone()])?, &crate::memory::topics::forms(&[v_seen.clone()])?)? || rt::eq(&crate::memory::topics::stem(&[v_word.clone()])?, &crate::memory::topics::stem(&[v_seen.clone()])?)) { r10 = true; break 'g10; }
        }
r10 } { r8 = false; break 'g8; }
        }
r8 } {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__said_before: rt::Sig = rt::Sig { name: "_said_before", params: &["thing", "memory"], positional: 2, vararg: false, kwarg: false };

/// The thing a reminder is about ("my boiler", "the car", "it"), or None when the line is
/// not a reminder about a thing they named.
///
/// The reading is shared by the gate that says the line is about the chat (the store's
/// `_about_this_chat`) and the reply that quotes the line (`_recall_reply`), so the two cannot
/// disagree about which lines are reminders.
pub fn the_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_named = V::Undef;
    let mut v_did = V::Undef;
    let mut v_theirs = V::Undef;
    v_line = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o12 = v_text.clone(); if rt::truthy(&o12) { o12 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_line) {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_STATE_ASKS), "search", &[v_line.clone()], &[])?) {
        return Ok(V::None);
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G_IN_THE_PAST), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_REMINDING), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_AGAIN), "search", &[v_line.clone()], &[])?) {
        return Ok(V::None);
    }
    v_thing = rt::k(K + 0 /*  */).clone();
    v_named = rt::method(&rt::g(n::G_WITH_THE_THING), "search", &[v_line.clone()], &[])?;
    if rt::truthy(&v_named) {
        if rt::truthy(&rt::method(&v_named, "group", &[V::Int(1)], &[])?) {
            v_thing = self::_trim(&[rt::method(&v_named, "group", &[V::Int(1)], &[])?])?;
        } else {
            v_thing = self::_resolved(&[rt::method(&v_named, "group", &[V::Int(2)], &[])?, v_memory.clone()])?;
        }
    } else {
        v_did = rt::method(&rt::g(n::G_WHAT_IT_DID), "search", &[v_line.clone()], &[])?;
        if rt::truthy(&v_did) {
            v_thing = self::_trim(&[rt::method(&v_did, "group", &[V::Int(1)], &[])?])?;
        } else {
            v_theirs = rt::method(&rt::g(n::G_THEIR_THING), "search", &[v_line.clone()], &[])?;
            if rt::truthy(&v_theirs) {
                v_thing = self::_the_thing_itself(&[{ let o13 = rt::method(&v_theirs, "group", &[V::Int(1)], &[])?; if rt::truthy(&o13) { o13 } else { rt::method(&v_theirs, "group", &[V::Int(2)], &[])? } }])?;
            }
        }
    }
    if (!rt::truthy(&v_thing) || !rt::truthy(&crate::memory::topics::content(&[v_thing.clone()])?)) {
        return Ok(V::None);
    }
    return Ok(v_thing.clone());
}
static SIG_the_thing: rt::Sig = rt::Sig { name: "the_thing", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The thing out of "my bike problem": the phrase without the words that ask about its state.
pub fn _the_thing_itself(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    let mut v_words = V::Undef;
    v_words = V::list({ let mut l14: Vec<V> = Vec::new();
    for x15 in rt::iter(&rt::split(&rt::str(&{ let o16 = v_phrase.clone(); if rt::truthy(&o16) { o16 } else { rt::k(K + 0 /*  */).clone() } }))?)? {
    let v_word = x15;
    if !rt::truthy(&v_word) { continue; }
    l14.push(v_word.clone());
    }
l14 });
    'l17: loop {
        if !(rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))? && rt::contains(&rt::g(n::G_THING_TAIL), &rt::lower(&rt::method(&rt::index(&v_words, &V::Int(-1))?, "strip", &[rt::k(K + 4 /* .,!? */).clone()], &[])?)?)?) { break 'l17; }
        v_words = rt::slice(&v_words, &V::None, &V::Int(-1), &V::None)?;
    }
    return Ok(self::_trim(&[rt::method(rt::k(K + 1 /*   */), "join", &[v_words.clone()], &[])?])?);
}
static SIG__the_thing_itself: rt::Sig = rt::Sig { name: "_the_thing_itself", params: &["phrase"], positional: 1, vararg: false, kwarg: false };

/// The thing a pronoun points at, as the understanding engine read it.
pub fn _resolved(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_pronoun = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_read = V::Undef;
    let mut v_ref = V::Undef;
    let mut v_value = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_read = rt::get(&v_memory, rt::k(K + 5 /* understood */))?;
    if !rt::isa(&v_read, &[B::dict]) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_ref = rt::get(&v_read, rt::k(K + 6 /* ref */))?;
    if !rt::isa(&v_ref, &[B::dict]) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_value = rt::get(&v_ref, &rt::lower(&rt::str(&{ let o18 = v_pronoun.clone(); if rt::truthy(&o18) { o18 } else { rt::k(K + 0 /*  */).clone() } }))?)?;
    if (rt::isa(&v_value, &[B::str]) && rt::truthy(&rt::strip(&v_value)?)) {
        return Ok(self::_trim(&[v_value.clone()])?);
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__resolved: rt::Sig = rt::Sig { name: "_resolved", params: &["pronoun", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when one of their own lines says something happened to this thing.
///
/// The reminder names a thing and asks for its state, so the chat has to hold the state as well
/// as the name. A line that only mentions the thing in passing does not: asking "what was my
/// bike problem again" after "my bike is red" was answered `You said: "my bike is red"` - a
/// claim the chat does not support, since nothing was said to be wrong with the bike. With no
/// line of theirs saying so, the reading is not a reminder at all and the turn goes to whoever
/// the words belong to, which is where the ask was answered before.
pub fn _said_what_was_wrong(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    let mut v_said = V::Undef;
    v_words = V::list({ let mut l19: Vec<V> = Vec::new();
    for x20 in rt::iter(&crate::memory::topics::content(&[v_thing.clone()])?)? {
    let v_word = x20;
    if !!rt::contains(&rt::g(n::G_EMPTY), &v_word)? { continue; }
    l19.push(v_word.clone());
    }
l19 });
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(false));
    }
    'l22: for x21 in rt::iter(&crate::memory::recent(&[v_memory.clone(), V::Int(12)])?)? {
        v_turn = x21;
        v_line = if rt::isa(&v_turn, &[B::dict]) { rt::get(&v_turn, rt::k(K + 3 /* user */))? } else { V::None };
        if (!rt::truthy(&v_line) || !rt::truthy(&rt::method(&rt::g(n::G_STATE_SAID), "search", &[v_line.clone()], &[])?)) {
            continue 'l22;
        }
        v_said = rt::b(B::set, &[crate::memory::topics::content(&[v_line.clone()])?], &[])?;
        if { let mut r23 = true;
        'g23: for x24 in rt::iter(&v_words)? {
        let v_word = x24;
        if !{ let mut r25 = false;
        'g25: for x26 in rt::iter(&v_said)? {
        let v_seen = x26;
        if (rt::eq(&v_word, &v_seen) || rt::meets(&crate::memory::topics::forms(&[v_word.clone()])?, &crate::memory::topics::forms(&[v_seen.clone()])?)? || rt::eq(&crate::memory::topics::stem(&[v_word.clone()])?, &crate::memory::topics::stem(&[v_seen.clone()])?)) { r25 = true; break 'g25; }
        }
r25 } { r23 = false; break 'g23; }
        }
r23 } {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__said_what_was_wrong: rt::Sig = rt::Sig { name: "_said_what_was_wrong", params: &["thing", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the line is a reminder about a thing of theirs, so the chat is what it asks
/// about rather than the world.
pub fn about_a_thing_they_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_thing = V::Undef;
    let r27: Result<(), rt::Exc> = 't27: {
        v_thing = rt::tr!('t27, self::the_thing(&[v_text.clone(), v_memory.clone()]));
        return Ok({ let o29 = V::Bool(rt::truthy(&v_thing)); if !rt::truthy(&o29) { o29 } else { { let o28 = rt::tr!('t27, self::_said_before(&[v_thing.clone(), v_memory.clone()])); if !rt::truthy(&o28) { o28 } else { rt::tr!('t27, self::_said_what_was_wrong(&[v_thing.clone(), v_memory.clone()])) } } } });
        Ok(())
    };
    if let Err(e27) = r27 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG_about_a_thing_they_said: rt::Sig = rt::Sig { name: "about_a_thing_they_said", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_recent, rt::import_from(crate::memory::ID, "recent")?);
    rt::gset(n::G_content, rt::import_from(crate::memory::topics::ID, "content")?);
    rt::gset(n::G_forms, rt::import_from(crate::memory::topics::ID, "forms")?);
    rt::gset(n::G_stem, rt::import_from(crate::memory::topics::ID, "stem")?);
    rt::gset(n::G_WITH_THE_THING, rt::pattern(rt::k(K + 7), &V::Int(2))?);
    rt::gset(n::G_TRAILING, rt::b(B::frozenset, &[rt::split(rt::k(K + 8))?], &[])?);
    rt::gset(n::G_EMPTY, rt::b(B::frozenset, &[rt::split(rt::k(K + 9 /* one ones thing things stuff lot */))?], &[])?);
    rt::gset(n::G_STATE_ASKS, rt::pattern(rt::k(K + 10), &V::Int(2))?);
    rt::gset(n::G_STATE_SAID, rt::pattern(rt::k(K + 11), &V::Int(2))?);
    rt::gset(n::G_IN_THE_PAST, rt::pattern(rt::k(K + 12), &V::Int(2))?);
    rt::gset(n::G_AGAIN, rt::pattern(rt::k(K + 13), &V::Int(2))?);
    rt::gset(n::G_REMINDING, rt::pattern(rt::k(K + 14), &V::Int(2))?);
    rt::gset(n::G_THEIR_THING, rt::pattern(rt::k(K + 15), &V::Int(2))?);
    rt::gset(n::G_ASK_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 16))?], &[])?);
    rt::gset(n::G_THING_TAIL, rt::bit_or(&rt::g_checked(n::G_ASK_WORDS, "ASK_WORDS")?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 17 /* was were is are be been being did does has have had */))?], &[])?)?);
    rt::gset(n::G_WHAT_IT_DID, rt::pattern(rt::k(K + 18), &V::Int(2))?);
    rt::gset(n::G__trim, rt::def(&SIG__trim, vec![], self::_trim));
    rt::gset(n::G__said_before, rt::def(&SIG__said_before, vec![], self::_said_before));
    rt::gset(n::G_the_thing, rt::def(&SIG_the_thing, vec![V::Undef, V::None], self::the_thing));
    rt::gset(n::G__the_thing_itself, rt::def(&SIG__the_thing_itself, vec![], self::_the_thing_itself));
    rt::gset(n::G__resolved, rt::def(&SIG__resolved, vec![], self::_resolved));
    rt::gset(n::G__said_what_was_wrong, rt::def(&SIG__said_what_was_wrong, vec![], self::_said_what_was_wrong));
    rt::gset(n::G_about_a_thing_they_said, rt::def(&SIG_about_a_thing_they_said, vec![V::Undef, V::None], self::about_a_thing_they_said));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
