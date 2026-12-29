//! Generated from `bot/modules/done_ask.py` by tools/py2rs.py.
//!
//! A doneness ask names a state and no dish, so it is read against the dish the chat is on.
//!
//!     im cooking a roast chicken for six on sunday
//!       About 20 minutes per 500g plus 20 minutes at 190C ... check the thigh juices run clear.
//!     its about two kilos
//!       About two kilos, then. ...
//!     and how do i know its cooked
//!       Chicken is cooked when the thickest part reaches 75C on a digital thermometer ...
//!
//! The last line asks about a state ("cooked") and names nothing, so on its own words it reaches
//! no entry and the person is told the bot would rather not guess - about the roast it has just
//! given the timings for. The dish is in the chat, so its own word goes in front of the line
//! ("chicken how do i know its cooked") and the reading in memory carries that.
//!
//! The fill is written to `memory["understood"]` by an observer, because that is the reading every
//! module below answers from: the answers, the composer and the store's own recall all read it, so
//! a fill-in written anywhere else would only move one of them. The module answers nothing itself
//! - it has no `respond` - so it can only ever change how a line is read, never take a turn.
//!
//! The rule is general, not a list of dishes. A word from the chat's own topic counts only when all
//! three hold:
//!
//! 1. the entry it reaches is keyed to the word;
//! 2. that key is the entry's *first* group, the thing the entry is about, not the words it is
//!    asked by, so "oven how will I know when it's done" does not reach the when-to-buy entry
//!    through "when";
//! 3. the entry is keyed to a done state ("done", "cooked", "ready", "temperature", ...).
//!
//! A line that names its own dish needs nothing filled in, so it is left exactly as it came in,
//! and a chat with no such dish ("we are out all day" / "is it ready yet") keeps the answer it
//! already had.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 443;
const K: u32 = 69318;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 34945;
    pub const G__topics: u32 = 34946;
    pub const G_PRIORITY: u32 = 34947;
    pub const G_A_DONENESS_ASK: u32 = 34948;
    pub const G_DONENESS_WORDS: u32 = 34949;
    pub const G_DONENESS_KEYS: u32 = 34950;
    pub const G__entry: u32 = 34951;
    pub const G__the_answer_to_lean_on: u32 = 34952;
    pub const G__the_topics_on_the_chat: u32 = 34953;
    pub const G__key_groups: u32 = 34954;
    pub const G__keys_the_word: u32 = 34955;
    pub const G__about_the_thing: u32 = 34956;
    pub const G__says_how_it_turns_out: u32 = 34957;
    pub const G__the_thing_words: u32 = 34958;
    pub const G__the_chat_has_moved_on: u32 = 34959;
    pub const G_the_done_state_of_the_thing_in_hand: u32 = 34960;
    pub const G_observe: u32 = 34961;
}


/// The knowledge entry a line reaches, or None (the knowledge base is read, not changed).
pub fn _entry(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let _ = rt::import_from(crate::knowledge::lookup::ID, "find")?;
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    return Ok(crate::knowledge::lookup::find(&[{ let mut d2 = rt::Dict::default();
rt::dict_put(&mut d2, rt::k(K + 2 /* clean */).clone(), v_said.clone())?;
rt::dict_put(&mut d2, rt::k(K + 3 /* words */).clone(), crate::memory::topics::words(&[v_said.clone()])?)?;
V::dict(d2) }, V::None, V::None, V::Bool(false)])?);
}
static SIG__entry: rt::Sig = rt::Sig { name: "_entry", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The bot's last reply, or ''.
pub fn _the_answer_to_lean_on(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_one = V::Undef;
    let mut v_said = V::Undef;
    'l7: for x3 in rt::iter(&rt::b(B::reversed, &[{ let o4 = rt::get(&{ let o6 = v_memory.clone(); if rt::truthy(&o6) { o6 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* turns */))?; if rt::truthy(&o4) { o4 } else { rt::k(K + 4).clone() } }], &[])?)? {
        v_one = x3;
        v_said = rt::str(&{ let o8 = rt::get(&{ let o10 = v_one.clone(); if rt::truthy(&o10) { o10 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* bot */))?; if rt::truthy(&o8) { o8 } else { rt::k(K + 1 /*  */).clone() } });
        if rt::truthy(&v_said) {
            return Ok(v_said.clone());
        }
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__the_answer_to_lean_on: rt::Sig = rt::Sig { name: "_the_answer_to_lean_on", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The topic in hand first, then the ones the chat has been on, newest first.
pub fn _the_topics_on_the_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_one = V::Undef;
    let mut v_said = V::Undef;
    let mut v_record = V::Undef;
    v_out = V::list(vec![]);
    'l15: for x11 in rt::iter(&rt::b(B::reversed, &[{ let o12 = rt::get(&{ let o14 = v_memory.clone(); if rt::truthy(&o14) { o14 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* topics */))?; if rt::truthy(&o12) { o12 } else { rt::k(K + 4).clone() } }], &[])?)? {
        v_one = x11;
        v_said = rt::str(&{ let o16 = rt::get(&{ let o18 = v_one.clone(); if rt::truthy(&o18) { o18 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* text */))?; if rt::truthy(&o16) { o16 } else { rt::k(K + 1 /*  */).clone() } });
        if (rt::truthy(&v_said) && !rt::contains(&v_out, &v_said)?) {
            let _ = rt::method(&v_out, "append", &[v_said.clone()], &[])?;
        }
    }
    v_record = rt::get(&{ let o20 = v_memory.clone(); if rt::truthy(&o20) { o20 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* topic */))?;
    v_said = if rt::isa(&v_record, &[B::dict]) { rt::str(&{ let o21 = rt::get(&v_record, rt::k(K + 8 /* text */))?; if rt::truthy(&o21) { o21 } else { rt::k(K + 1 /*  */).clone() } }) } else { rt::k(K + 1 /*  */).clone() };
    if rt::contains(&v_out, &v_said)? {
        let _ = rt::method(&v_out, "remove", &[v_said.clone()], &[])?;
    }
    if rt::truthy(&v_said) {
        let _ = rt::method(&v_out, "insert", &[V::Int(0), v_said.clone()], &[])?;
    }
    return Ok(v_out.clone());
}
static SIG__the_topics_on_the_chat: rt::Sig = rt::Sig { name: "_the_topics_on_the_chat", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The groups of phrases an entry is keyed by, in the order the entry says them.
pub fn _key_groups(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_groups = V::Undef;
    let mut v_part = V::Undef;
    v_groups = V::list(vec![]);
    'l24: for x22 in rt::iter(&{ let o23 = rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 10 /* key */).clone(), rt::k(K + 4).clone()], &[])?; if rt::truthy(&o23) { o23 } else { rt::k(K + 4).clone() } })? {
        v_part = x22;
        if rt::isa(&v_part, &[B::str]) {
            let _ = rt::method(&v_groups, "append", &[V::tuple(vec![v_part.clone()])], &[])?;
        } else {
            if rt::isa(&v_part, &[B::tuple, B::list]) {
                let _ = rt::method(&v_groups, "append", &[V::tuple({ let mut l25: Vec<V> = Vec::new();
                for x26 in rt::iter(&v_part)? {
                let v_one = x26;
                if !rt::isa(&v_one, &[B::str]) { continue; }
                l25.push(v_one.clone());
                }
l25 })], &[])?;
            }
        }
    }
    return Ok(v_groups.clone());
}
static SIG__key_groups: rt::Sig = rt::Sig { name: "_key_groups", params: &["item"], positional: 1, vararg: false, kwarg: false };

/// Whether a key group holds the word, in any of the forms it takes ("cooked" for "cook").
pub fn _keys_the_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrases = a[0].clone();
    let mut v_word = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_one = V::Undef;
    v_word = rt::str(&{ let o27 = v_word.clone(); if rt::truthy(&o27) { o27 } else { rt::k(K + 1 /*  */).clone() } });
    if !rt::truthy(&v_word) {
        return Ok(V::Bool(false));
    }
    v_said = rt::b(B::set, &[], &[])?;
    'l29: for x28 in rt::iter(&v_phrases)? {
        v_phrase = x28;
        let _ = rt::method(&v_said, "update", &[crate::memory::topics::words(&[v_phrase.clone()])?], &[])?;
    }
    if rt::contains(&v_said, &v_word)? {
        return Ok(V::Bool(true));
    }
    'l31: for x30 in rt::iter(&v_said)? {
        v_one = x30;
        let r32: Result<(), rt::Exc> = 't32: {
            if (rt::tr!('t32, rt::contains(&rt::tr!('t32, crate::memory::topics::forms(&[v_one.clone()])), &v_word)) || rt::tr!('t32, rt::contains(&rt::tr!('t32, crate::memory::topics::forms(&[v_word.clone()])), &v_one))) {
                return Ok(V::Bool(true));
            }
            Ok(())
        };
        if let Err(e32) = r32 {
            {
                continue 'l31;
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__keys_the_word: rt::Sig = rt::Sig { name: "_keys_the_word", params: &["phrases", "word"], positional: 2, vararg: false, kwarg: false };

/// True when the entry's first key group is the word as the thing it is about.
///
/// An entry's first group is the thing and the groups after it are how the thing is asked
/// about, so "roast how will I know when it's done" reaches the general roasting entry through
/// a word of its ask group, where the dish is a word it happens to mention. Only the first
/// group says the entry is about the word.
pub fn _about_the_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_word = a[1].clone();
    let mut v_groups = V::Undef;
    v_groups = self::_key_groups(&[v_item.clone()])?;
    return Ok({ let o33 = V::Bool(rt::truthy(&v_groups)); if !rt::truthy(&o33) { o33 } else { self::_keys_the_word(&[rt::index(&v_groups, &V::Int(0))?, v_word.clone()])? } });
}
static SIG__about_the_thing: rt::Sig = rt::Sig { name: "_about_the_thing", params: &["item", "word"], positional: 2, vararg: false, kwarg: false };

/// True when the entry is keyed to a done state, not only to the thing.
///
/// A group holds the state as it is written ("cooked through", "how can i tell"), so every
/// word of the state has to be in one group: a "cook" somewhere and a "through" somewhere else
/// is not the entry that says how the thing turns out.
pub fn _says_how_it_turns_out(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_group = V::Undef;
    let mut v_said = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_one = V::Undef;
    'l35: for x34 in rt::iter(&self::_key_groups(&[v_item.clone()])?)? {
        v_group = x34;
        v_said = rt::b(B::set, &[], &[])?;
        'l37: for x36 in rt::iter(&v_group)? {
            v_phrase = x36;
            let _ = rt::method(&v_said, "update", &[crate::memory::topics::words(&[v_phrase.clone()])?], &[])?;
        }
        'l39: for x38 in rt::iter(&rt::g(n::G_DONENESS_KEYS))? {
            v_one = x38;
            if rt::le(&rt::b(B::set, &[crate::memory::topics::words(&[v_one.clone()])?], &[])?, &v_said)? {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__says_how_it_turns_out: rt::Sig = rt::Sig { name: "_says_how_it_turns_out", params: &["item"], positional: 1, vararg: false, kwarg: false };

/// The words of the things the chat has been on, newest first, that the line does not say.
pub fn _the_thing_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_said_words = a[1].clone();
    let mut v_out = V::Undef;
    let mut v_topic = V::Undef;
    let mut v_word = V::Undef;
    v_out = V::list(vec![]);
    'l41: for x40 in rt::iter(&self::_the_topics_on_the_chat(&[v_memory.clone()])?)? {
        v_topic = x40;
        'l43: for x42 in rt::iter(&crate::memory::topics::keywords(&[v_topic.clone()])?)? {
            v_word = x42;
            if (rt::contains(&v_said_words, &v_word)? || rt::contains(&rt::g(crate::memory::topics::n::G_MEASURE_WORDS), &v_word)? || rt::contains(&v_out, &v_word)?) {
                continue 'l43;
            }
            let _ = rt::method(&v_out, "append", &[v_word.clone()], &[])?;
        }
    }
    return Ok(v_out.clone());
}
static SIG__the_thing_words: rt::Sig = rt::Sig { name: "_the_thing_words", params: &["memory", "said_words"], positional: 2, vararg: false, kwarg: false };

/// True when the last thing the chat was about reaches an entry in another domain.
///
/// The search walks every topic the chat has been on, so after the subject has changed an old
/// dish comes back: "im doing a roast chicken for six on sunday" / "how long do i cook it" /
/// "also my car needs a service" / "is it ready yet" has the car's "it", and a temperature for
/// the chicken is a confident answer about a thing the person has left. A wrong subject is worse
/// than the hedge it replaces.
///
/// The test is the newest topic that reaches an entry at all - the ask itself reaches none, and
/// neither does a line that only says how the oven is running, so neither of those is a move: in
/// a lamb roast, "my oven runs a bit cool" leaves the roast as what the chat is on.
pub fn _the_chat_has_moved_on(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_found = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_topic = V::Undef;
    let mut v_here = V::Undef;
    let mut v_theirs = V::Undef;
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o44 = rt::get(&rt::method(&{ let o46 = v_memory.clone(); if rt::truthy(&o46) { o46 } else { V::dict(rt::Dict::default()) } }, "get", &[rt::k(K + 11 /* understood */).clone(), V::dict(rt::Dict::default())], &[])?, rt::k(K + 2 /* clean */))?; if rt::truthy(&o44) { o44 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    v_mine = rt::str(&{ let o48 = rt::b(B::getattr_, &[v_found.clone(), rt::k(K + 12 /* domain */).clone(), rt::k(K + 1 /*  */).clone()], &[])?; if rt::truthy(&o48) { o48 } else { rt::k(K + 1 /*  */).clone() } });
    if !rt::truthy(&v_mine) {
        return Ok(V::Bool(false));
    }
    'l50: for x49 in rt::iter(&self::_the_topics_on_the_chat(&[v_memory.clone()])?)? {
        v_topic = x49;
        v_topic = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o51 = v_topic.clone(); if rt::truthy(&o51) { o51 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
        if (!rt::truthy(&v_topic) || rt::eq(&v_topic, &v_said)) {
            continue 'l50;
        }
        v_here = self::_entry(&[v_topic.clone()])?;
        if rt::is_none(&v_here) {
            continue 'l50;
        }
        v_theirs = rt::str(&{ let o52 = rt::b(B::getattr_, &[v_here.clone(), rt::k(K + 12 /* domain */).clone(), rt::k(K + 1 /*  */).clone()], &[])?; if rt::truthy(&o52) { o52 } else { rt::k(K + 1 /*  */).clone() } });
        return Ok(V::Bool((rt::truthy(&v_theirs) && !rt::eq(&v_theirs, &v_mine))));
    }
    return Ok(V::Bool(false));
}
static SIG__the_chat_has_moved_on: rt::Sig = rt::Sig { name: "_the_chat_has_moved_on", params: &["found", "memory"], positional: 2, vararg: false, kwarg: false };

/// The doneness ask with the word of the thing the chat is on in it, or "".
///
/// "and how will I know when it's done" after "a slow roast shoulder of lamb" names a state
/// and no dish, so it reached nothing and the person was told the bot would rather not guess
/// about its own roast answer. The dish is in the chat, so its own word is put in front of the
/// line: "lamb how will i know when its done" is the lamb temperature entry.
pub fn the_done_state_of_the_thing_in_hand(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_said_words = V::Undef;
    let mut v_word = V::Undef;
    let mut v_filled = V::Undef;
    let mut v_found = V::Undef;
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o53 = v_line.clone(); if rt::truthy(&o53) { o53 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_said) || !rt::truthy(&rt::method(&rt::g(n::G_A_DONENESS_ASK), "search", &[v_said.clone()], &[])?) || !rt::truthy(&rt::method(&rt::g(n::G_DONENESS_WORDS), "search", &[v_said.clone()], &[])?)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if !rt::truthy(&self::_the_answer_to_lean_on(&[v_memory.clone()])?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_said_words = rt::b(B::set, &[crate::memory::topics::words(&[v_said.clone()])?], &[])?;
    'l55: for x54 in rt::iter(&self::_the_thing_words(&[v_memory.clone(), v_said_words.clone()])?)? {
        v_word = x54;
        'l57: for x56 in rt::iter(&V::tuple(vec![rt::add(&rt::add(&v_word, rt::k(K + 0 /*   */))?, &v_said)?, rt::add(&rt::add(&rt::method(&v_said, "rstrip", &[rt::k(K + 13 /* ?.!  */).clone()], &[])?, rt::k(K + 0 /*   */))?, &v_word)?]))? {
            v_filled = x56;
            v_found = self::_entry(&[v_filled.clone()])?;
            if rt::is_none(&v_found) {
                continue 'l57;
            }
            if !rt::truthy(&self::_about_the_thing(&[v_found.clone(), v_word.clone()])?) {
                continue 'l57;
            }
            if !rt::truthy(&self::_says_how_it_turns_out(&[v_found.clone()])?) {
                continue 'l57;
            }
            if rt::truthy(&self::_the_chat_has_moved_on(&[v_found.clone(), v_memory.clone()])?) {
                return Ok(rt::k(K + 1 /*  */).clone());
            }
            return Ok(v_filled.clone());
        }
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG_the_done_state_of_the_thing_in_hand: rt::Sig = rt::Sig { name: "the_done_state_of_the_thing_in_hand", params: &["line", "memory"], positional: 2, vararg: false, kwarg: false };

/// Read a doneness ask against the dish the chat is on, and write that reading down.
pub fn observe(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_read = V::Undef;
    let mut v_said = V::Undef;
    let mut v_filled = V::Undef;
    let mut v_reading = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    v_read = rt::get(&v_memory, rt::k(K + 11 /* understood */))?;
    if !rt::isa(&v_read, &[B::dict]) {
        return Ok(V::None);
    }
    v_said = rt::str(&{ let o60 = rt::get(&v_read, rt::k(K + 2 /* clean */))?; if rt::truthy(&o60) { o60 } else { { let o59 = rt::get(&v_read, rt::k(K + 8 /* text */))?; if rt::truthy(&o59) { o59 } else { { let o58 = v_line.clone(); if rt::truthy(&o58) { o58 } else { rt::k(K + 1 /*  */).clone() } } } } } });
    v_filled = self::the_done_state_of_the_thing_in_hand(&[v_said.clone(), v_memory.clone()])?;
    if !rt::truthy(&v_filled) {
        return Ok(V::None);
    }
    v_reading = rt::b(B::dict, &[v_read.clone()], &[])?;
    let w61 = v_filled.clone();
    rt::set_index(&v_reading, rt::k(K + 2 /* clean */), w61)?;
    let w62 = crate::memory::topics::words(&[v_filled.clone()])?;
    rt::set_index(&v_reading, rt::k(K + 3 /* words */), w62)?;
    if rt::contains(&v_reading, rt::k(K + 14 /* norm_text */))? {
        let w63 = v_filled.clone();
        rt::set_index(&v_reading, rt::k(K + 14 /* norm_text */), w63)?;
    }
    let w64 = v_reading.clone();
    rt::set_index(&v_memory, rt::k(K + 11 /* understood */), w64)?;
    Ok(V::None)
}
static SIG_observe: rt::Sig = rt::Sig { name: "observe", params: &["line", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G__topics, rt::import_from(crate::memory::ID, "topics")?);
    rt::gset(n::G_PRIORITY, V::Int(6900));
    rt::gset(n::G_A_DONENESS_ASK, rt::pattern(rt::k(K + 15), &V::Int(2))?);
    rt::gset(n::G_DONENESS_WORDS, rt::pattern(rt::k(K + 16), &V::Int(2))?);
    rt::gset(n::G_DONENESS_KEYS, rt::k(K + 17).clone());
    rt::gset(n::G__entry, rt::def(&SIG__entry, vec![], self::_entry));
    rt::gset(n::G__the_answer_to_lean_on, rt::def(&SIG__the_answer_to_lean_on, vec![], self::_the_answer_to_lean_on));
    rt::gset(n::G__the_topics_on_the_chat, rt::def(&SIG__the_topics_on_the_chat, vec![], self::_the_topics_on_the_chat));
    rt::gset(n::G__key_groups, rt::def(&SIG__key_groups, vec![], self::_key_groups));
    rt::gset(n::G__keys_the_word, rt::def(&SIG__keys_the_word, vec![], self::_keys_the_word));
    rt::gset(n::G__about_the_thing, rt::def(&SIG__about_the_thing, vec![], self::_about_the_thing));
    rt::gset(n::G__says_how_it_turns_out, rt::def(&SIG__says_how_it_turns_out, vec![], self::_says_how_it_turns_out));
    rt::gset(n::G__the_thing_words, rt::def(&SIG__the_thing_words, vec![], self::_the_thing_words));
    rt::gset(n::G__the_chat_has_moved_on, rt::def(&SIG__the_chat_has_moved_on, vec![], self::_the_chat_has_moved_on));
    rt::gset(n::G_the_done_state_of_the_thing_in_hand, rt::def(&SIG_the_done_state_of_the_thing_in_hand, vec![], self::the_done_state_of_the_thing_in_hand));
    rt::gset(n::G_observe, rt::def(&SIG_observe, vec![], self::observe));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
