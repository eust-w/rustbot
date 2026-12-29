//! Generated from `bot/memory/taking.py` by tools/py2rs.py.
//!
//! A bare "what can i take" is a question about the thing the chat is on.
//!
//! The four words name nothing to take and nothing to take it for, so every reader that needs a
//! subject reads them off the words alone. On main the person who had just said "i keep getting
//! heartburn" got a packing question, and the person who had just said "my back is killing me" got
//! the duty-free allowance:
//!
//!     i keep getting heartburn / is it normal / what can i take
//!       -> "What are you going to, and how long for? Then I can say what to take and what to leave."
//!     my back is killing me / what can i take
//!       -> "Coming into the UK you can bring 4 litres of spirits, 18 litres of wine..."
//!
//! The knowledge base has the answer to the question the person is actually asking. What it cannot
//! do is see the thing the chat is on: a line with no subject in it reaches no entry. So this module
//! puts the subject in and asks, in the words the entries are keyed on ("what can i take for
//! heartburn", "what can i take for back pain"), and answers only when
//!
//! - the line is the bare ask and names nothing itself - a thing of its own ("what can i take to
//!   spain", "can i take ibuprofen") is left to the readers that can read it,
//! - the chat is not a trip, where the packing question is the right answer,
//! - the chat says a subject with the person in it ("my back is killing me", not "the boiler is
//!   making a noise" - nothing is taken for a boiler), and
//! - the answer the entry gives names that subject and is not the answer already on the screen.
//!
//! Everything else is passed on, and the reply the person is getting today stands.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 383;
const K: u32 = 63929;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 30451;
    pub const G_topics: u32 = 30452;
    pub const G_FILLER: u32 = 30453;
    pub const G_NOTHING_NAMED: u32 = 30454;
    pub const G_TRIP: u32 = 30455;
    pub const G_THEIRS: u32 = 30456;
    pub const G_NOT_A_THING: u32 = 30457;
    pub const G_A_FORM_OF_A_VERB: u32 = 30458;
    pub const G_FORMULAS: u32 = 30459;
    pub const G_PAINKILLER_ASKS: u32 = 30460;
    pub const G_IN_PAIN: u32 = 30461;
    pub const G_FEEDING: u32 = 30462;
    pub const G_PREGNANT: u32 = 30463;
    pub const G_A_SENTENCE: u32 = 30464;
    pub const G_A_CARD_IS_LONG: u32 = 30465;
    pub const G_THE_SUBJECTS_A_CHAT_HAS: u32 = 30466;
    pub const G_THE_WORDS_A_SUBJECT_HAS: u32 = 30467;
    pub const G_THE_ASKS_A_LINE_MAKES: u32 = 30468;
    pub const G__flat: u32 = 30469;
    pub const G__asks_what_to_take: u32 = 30470;
    pub const G__complaint_words: u32 = 30471;
    pub const G_COMPLAINT: u32 = 30472;
    pub const G_NOT_THEIRS: u32 = 30473;
    pub const G__someone_else: u32 = 30474;
    pub const G__a_complaint: u32 = 30475;
    pub const G__subjects: u32 = 30476;
    pub const G__the_things_to_take_for: u32 = 30477;
    pub const G__a_trip_above: u32 = 30478;
    pub const G__the_answer: u32 = 30479;
    pub const G__the_said_in_the_chat: u32 = 30480;
    pub const G__the_last_reply: u32 = 30481;
    pub const G__the_situation_this_chat_is_in: u32 = 30482;
    pub const G__the_answer_today: u32 = 30483;
    pub const G__the_same_answer: u32 = 30484;
    pub const G__names: u32 = 30485;
    pub const G__the_answer_above: u32 = 30486;
    pub const G__the_subjects_to_answer: u32 = 30487;
    pub const G_the_ask_and_the_subject: u32 = 30488;
    pub const G_reply_for: u32 = 30489;
}


pub fn _flat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?);
}
static SIG__flat: rt::Sig = rt::Sig { name: "_flat", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line is the bare ask and names nothing to take or to take it for.
pub fn _asks_what_to_take(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::strip(&rt::method(&rt::g(n::G_FILLER), "sub", &[rt::k(K + 1 /*  */).clone(), rt::lower(&self::_flat(&[v_text.clone()])?)?], &[])?)?;
    if (!rt::truthy(&v_said) || !rt::truthy(&rt::method(&rt::g(n::G_NOTHING_NAMED), "match", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__asks_what_to_take: rt::Sig = rt::Sig { name: "_asks_what_to_take", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The words that make a line a complaint, taken from the health knowledge where it has them.
///
/// A bare "what can i take" is a question about a body only where something is wrong with it:
/// "im getting the train to manchester" and "im off to my brothers tonight" are conversations
/// where the packing list is the right answer, and this is the test that keeps them.
pub fn _complaint_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = V::Undef;
    v_words = rt::b(B::set, &[], &[])?;
    let r2: Result<(), rt::Exc> = 't2: {
        let _ = rt::tr!('t2, rt::import_from(crate::knowledge::ID, "body"));
        let _ = rt::tr!('t2, rt::method(&v_words, "update", &[rt::g(crate::knowledge::body::n::G_HURT)], &[]));
        let _ = rt::tr!('t2, rt::method(&v_words, "update", &[rt::g(crate::knowledge::body::n::G__SORE_ANYWHERE)], &[]));
        Ok(())
    };
    if let Err(e2) = r2 {
        {
        }
    }
    let _ = rt::method(&v_words, "update", &[rt::split(rt::k(K + 2))?], &[])?;
    return Ok(rt::freeze({ let mut t3 = rt::Set::default();
    for x4 in rt::iter(&v_words)? {
    let v_word = x4;
    if !rt::truthy(&v_word) { continue; }
    let y3 = v_word.clone();
    rt::set_put(&mut t3, y3)?;
    }
t3 }));
}
static SIG__complaint_words: rt::Sig = rt::Sig { name: "_complaint_words", params: &[], positional: 0, vararg: false, kwarg: false };

/// The words that make a complaint someone else's ("my son", "his back").
pub fn _someone_else(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrases = V::Undef;
    let r5: Result<(), rt::Exc> = 't5: {
        let _ = rt::tr!('t5, rt::import_from(crate::knowledge::ID, "body"));
        v_phrases = rt::tr!('t5, rt::b(B::sorted, &[rt::g(crate::knowledge::body::n::G_THIRD_PARTY)], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))]));
        return Ok(rt::tr!('t5, rt::b(B::re_compile, &[rt::tr!('t5, rt::add(&rt::tr!('t5, rt::add(rt::k(K + 3 /* \\b(?: */), &rt::tr!('t5, rt::join(rt::k(K + 4 /* | */), { let mut l6: Vec<V> = Vec::new();
        for x7 in rt::tr!('t5, rt::iter(&v_phrases)) {
        let v_phrase = x7;
        l6.push(rt::tr!('t5, rt::b(B::re_escape, &[v_phrase.clone()], &[])));
        }
l6 })))), rt::k(K + 5 /* )\\b */))), V::Int(2)], &[])));
        Ok(())
    };
    if let Err(e5) = r5 {
        {
            return Ok(V::None);
        }
    }
    unreachable!();
}
static SIG__someone_else: rt::Sig = rt::Sig { name: "_someone_else", params: &[], positional: 0, vararg: false, kwarg: false };

/// True when the person's own line says something is wrong with them.
pub fn _a_complaint(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_subject = a[0].clone();
    let mut v_said = V::Undef;
    if rt::is_none(&rt::g(n::G_COMPLAINT)) {
        rt::gset(n::G_COMPLAINT, rt::b(B::re_compile, &[rt::add(&rt::add(rt::k(K + 3 /* \\b(?: */), &rt::join(rt::k(K + 4 /* | */), { let mut l8: Vec<V> = Vec::new();
        for x9 in rt::iter(&rt::b(B::sorted, &[self::_complaint_words(&[])?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
        let v_word = x9;
        l8.push(rt::b(B::re_escape, &[v_word.clone()], &[])?);
        }
l8 })?)?, rt::k(K + 5 /* )\\b */))?, V::Int(2)], &[])?);
        rt::gset(n::G_NOT_THEIRS, self::_someone_else(&[])?);
    }
    v_said = self::_flat(&[v_subject.clone()])?;
    if (!rt::is_none(&rt::g(n::G_NOT_THEIRS)) && rt::truthy(&rt::method(&rt::g(n::G_NOT_THEIRS), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_COMPLAINT), "search", &[v_said.clone()], &[])?)));
}
static SIG__a_complaint: rt::Sig = rt::Sig { name: "_a_complaint", params: &["subject"], positional: 1, vararg: false, kwarg: false };

/// The things the chat has been on, newest first, as the person's own lines.
pub fn _subjects(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_seen = V::Undef;
    let mut v_out = V::Undef;
    let mut v_record = V::Undef;
    let mut v_others = V::Undef;
    let mut v_other = V::Undef;
    let mut v_said = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::list(vec![]));
    }
    let p10_0 = V::list(vec![]);
    let p10_1 = V::list(vec![]);
    v_seen = p10_0;
    v_out = p10_1;
    v_record = rt::get(&v_memory, rt::k(K + 6 /* topic */))?;
    if rt::isa(&v_record, &[B::dict]) {
        let _ = rt::method(&v_seen, "append", &[v_record.clone()], &[])?;
    }
    v_others = rt::get(&v_memory, rt::k(K + 7 /* topics */))?;
    if rt::isa(&v_others, &[B::list]) {
        let _ = rt::method(&v_seen, "extend", &[rt::generator({ let mut l11: Vec<V> = Vec::new();
        for x12 in rt::iter(&rt::b(B::reversed, &[v_others.clone()], &[])?)? {
        let v_other = x12;
        if !rt::isa(&v_other, &[B::dict]) { continue; }
        l11.push(v_other.clone());
        }
l11 })], &[])?;
    }
    'l14: for x13 in rt::iter(&v_seen)? {
        v_other = x13;
        v_said = self::_flat(&[rt::get(&v_other, rt::k(K + 8 /* text */))?])?;
        if (rt::truthy(&v_said) && !rt::contains(&v_out, &v_said)?) {
            let _ = rt::method(&v_out, "append", &[v_said.clone()], &[])?;
        }
    }
    return Ok(rt::slice(&v_out, &V::None, &rt::g(n::G_THE_SUBJECTS_A_CHAT_HAS), &V::None)?);
}
static SIG__subjects: rt::Sig = rt::Sig { name: "_subjects", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The words of the person's line that name something to take something for.
pub fn _the_things_to_take_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_subject = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    v_words = V::list(vec![]);
    'l16: for x15 in rt::iter(&crate::memory::topics::keywords(&[v_subject.clone()])?)? {
        v_word = x15;
        if (rt::lt(&V::int(rt::len(&v_word)?), &V::Int(3))? || rt::contains(&rt::g(n::G_NOT_A_THING), &v_word)? || !rt::truthy(&rt::b(B::re_match, &[rt::k(K + 9 /* ^[a-z]+$ */).clone(), v_word.clone()], &[])?)) {
            continue 'l16;
        }
        if rt::truthy(&rt::method(&rt::g(n::G_A_FORM_OF_A_VERB), "match", &[v_word.clone()], &[])?) {
            v_word = if rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 10 /* ing */).clone()], &[])?) { rt::slice(&v_word, &V::None, &V::Int(-3), &V::None)? } else { rt::slice(&v_word, &V::None, &V::Int(-2), &V::None)? };
            if (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(3))? && rt::eq(&rt::index(&v_word, &V::Int(-1))?, &rt::index(&v_word, &V::Int(-2))?)) {
                v_word = rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?;
            }
            if (rt::lt(&V::int(rt::len(&v_word)?), &V::Int(3))? || rt::contains(&rt::g(n::G_NOT_A_THING), &v_word)?) {
                continue 'l16;
            }
        }
        if !rt::contains(&v_words, &v_word)? {
            let _ = rt::method(&v_words, "append", &[v_word.clone()], &[])?;
        }
    }
    return Ok(rt::slice(&v_words, &V::None, &rt::g(n::G_THE_WORDS_A_SUBJECT_HAS), &V::None)?);
}
static SIG__the_things_to_take_for: rt::Sig = rt::Sig { name: "_the_things_to_take_for", params: &["subject"], positional: 1, vararg: false, kwarg: false };

/// True when the chat is about going somewhere, where the packing answer is the right one.
pub fn _a_trip_above(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_turns = V::Undef;
    if rt::truthy(&rt::method(&rt::g(n::G_TRIP), "search", &[self::_flat(&[v_text.clone()])?], &[])?) {
        return Ok(V::Bool(true));
    }
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_turns = V::list({ let mut l17: Vec<V> = Vec::new();
    for x18 in rt::iter(&{ let o19 = rt::get(&v_memory, rt::k(K + 11 /* turns */))?; if rt::truthy(&o19) { o19 } else { V::list(vec![]) } })? {
    let v_turn = x18;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l17.push(v_turn.clone());
    }
l17 });
    return Ok(V::Bool({ let mut r20 = false;
    'g20: for x21 in rt::iter(&rt::slice(&v_turns, &V::Int(-2), &V::None, &V::None)?)? {
    let v_turn = x21;
    if rt::truthy(&rt::method(&rt::g(n::G_TRIP), "search", &[self::_flat(&[rt::get(&v_turn, rt::k(K + 12 /* user */))?])?], &[])?) { r20 = true; break 'g20; }
    }
r20 }));
}
static SIG__a_trip_above: rt::Sig = rt::Sig { name: "_a_trip_above", params: &["memory", "text"], positional: 2, vararg: false, kwarg: false };

/// What the knowledge base says to this line, asked on its own.
pub fn _the_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_fresh = V::Undef;
    let mut v_key = V::Undef;
    let _ = rt::import_from(crate::modules::ID, "answers")?;
    v_fresh = { let mut d22 = rt::Dict::default();
rt::dict_put(&mut d22, rt::k(K + 11 /* turns */).clone(), V::list(vec![]))?;
rt::dict_put(&mut d22, rt::k(K + 13 /* aside */).clone(), V::Bool(true))?;
V::dict(d22) };
    'l24: for x23 in rt::iter(rt::k(K + 14))? {
        v_key = x23;
        if rt::contains(&v_memory, &v_key)? {
            let w25 = rt::index(&v_memory, &v_key)?;
            rt::set_index(&v_fresh, &v_key, w25)?;
        }
    }
    let r26: Result<(), rt::Exc> = 't26: {
        return Ok({ let o27 = rt::tr!('t26, rt::call(&rt::g(crate::modules::answers::n::G_respond), &[v_text.clone(), v_fresh.clone()], &[])); if rt::truthy(&o27) { o27 } else { rt::k(K + 1 /*  */).clone() } });
        Ok(())
    };
    if let Err(e26) = r26 {
        {
            return Ok(rt::k(K + 1 /*  */).clone());
        }
    }
    unreachable!();
}
static SIG__the_answer: rt::Sig = rt::Sig { name: "_the_answer", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Every line the person has typed in this chat, as one string.
pub fn _the_said_in_the_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_turns = V::list({ let mut l28: Vec<V> = Vec::new();
    for x29 in rt::iter(&{ let o30 = rt::get(&v_memory, rt::k(K + 11 /* turns */))?; if rt::truthy(&o30) { o30 } else { V::list(vec![]) } })? {
    let v_turn = x29;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l28.push(v_turn.clone());
    }
l28 });
    return Ok(rt::join(rt::k(K + 0 /*   */), { let mut l31: Vec<V> = Vec::new();
    for x32 in rt::iter(&v_turns)? {
    let v_turn = x32;
    l31.push(self::_flat(&[rt::get(&v_turn, rt::k(K + 12 /* user */))?])?);
    }
l31 })?);
}
static SIG__the_said_in_the_chat: rt::Sig = rt::Sig { name: "_the_said_in_the_chat", params: &["memory"], positional: 1, vararg: false, kwarg: false };

pub fn _the_last_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_turns = V::list({ let mut l33: Vec<V> = Vec::new();
    for x34 in rt::iter(&{ let o35 = rt::get(&v_memory, rt::k(K + 11 /* turns */))?; if rt::truthy(&o35) { o35 } else { V::list(vec![]) } })? {
    let v_turn = x34;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l33.push(v_turn.clone());
    }
l33 });
    return Ok(if rt::truthy(&v_turns) { self::_flat(&[rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 15 /* bot */))?])? } else { rt::k(K + 1 /*  */).clone() });
}
static SIG__the_last_reply: rt::Sig = rt::Sig { name: "_the_last_reply", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The card, cut to the situation the person is actually in.
///
/// Only one cut is made, and only where the chat has said it: a card that answers for pregnancy
/// and for feeding is read by a pregnant person as the pregnancy part. Nothing is added and
/// nothing is reworded - a sentence about another situation is left out.
pub fn _the_situation_this_chat_is_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_kept = V::Undef;
    v_said = self::_the_said_in_the_chat(&[v_memory.clone()])?;
    if (rt::truthy(&rt::method(&rt::g(n::G_FEEDING), "search", &[v_said.clone()], &[])?) || !rt::truthy(&rt::method(&rt::g(n::G_PREGNANT), "search", &[v_said.clone()], &[])?) || !rt::truthy(&rt::method(&rt::g(n::G_FEEDING), "search", &[v_reply.clone()], &[])?)) {
        return Ok(v_reply.clone());
    }
    v_kept = V::list({ let mut l36: Vec<V> = Vec::new();
    for x37 in rt::iter(&rt::method(&rt::g(n::G_A_SENTENCE), "findall", &[v_reply.clone()], &[])?)? {
    let v_sentence = x37;
    if !!rt::truthy(&rt::method(&rt::g(n::G_FEEDING), "search", &[v_sentence.clone()], &[])?) { continue; }
    l36.push(v_sentence.clone());
    }
l36 });
    if (!rt::truthy(&v_kept) || rt::eq(&V::int(rt::len(&v_kept)?), &V::int(rt::len(&rt::method(&rt::g(n::G_A_SENTENCE), "findall", &[v_reply.clone()], &[])?)?))) {
        return Ok(v_reply.clone());
    }
    return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::method(rt::k(K + 0 /*   */), "join", &[v_kept.clone()], &[])?)?], &[])?);
}
static SIG__the_situation_this_chat_is_in: rt::Sig = rt::Sig { name: "_the_situation_this_chat_is_in", params: &["reply", "memory"], positional: 2, vararg: false, kwarg: false };

/// The answer the knowledge base gives this line in this chat, as the line stands.
pub fn _the_answer_today(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let _ = rt::import_from(crate::modules::ID, "answers")?;
    let r38: Result<(), rt::Exc> = 't38: {
        return Ok({ let o39 = rt::tr!('t38, rt::call(&rt::g(crate::modules::answers::n::G_respond), &[v_text.clone(), if rt::isa(&v_memory, &[B::dict]) { rt::tr!('t38, rt::b(B::dict, &[v_memory.clone()], &[])) } else { V::dict(rt::Dict::default()) }], &[])); if rt::truthy(&o39) { o39 } else { rt::k(K + 1 /*  */).clone() } });
        Ok(())
    };
    if let Err(e38) = r38 {
        {
            return Ok(rt::k(K + 1 /*  */).clone());
        }
    }
    unreachable!();
}
static SIG__the_answer_today: rt::Sig = rt::Sig { name: "_the_answer_today", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the knowledge base answers the line as asked with these same words.
///
/// The bare ask reaches an answer of its own, and where that answer is the one this module found
/// there is nothing to add: the reply the person gets is the one they were going to get, and a
/// module that takes the turn to say the same thing only makes the comparison harder to read.
/// `today` is a one-line cache for the turn, so the knowledge base is asked about the line once.
/// The answer on its own is not the answer the person gets, though: the composer frames a repeat
/// and cuts it ("From just now: ... take paracetamol or ibuprofen if you."), and where the last
/// turn was one of those short framed lines the whole card is the better reply and this module
/// is where it comes from. So a short line above the ask never counts as already answered.
pub fn _the_same_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_today = a[3].clone();
    if !rt::truthy(&v_today) {
        let _ = rt::method(&v_today, "append", &[self::_the_answer_today(&[v_text.clone(), v_memory.clone()])?], &[])?;
    }
    return Ok(V::Bool((rt::eq(&self::_flat(&[rt::index(&v_today, &V::Int(0))?])?, &self::_flat(&[v_reply.clone()])?) && rt::ge(&V::int(rt::len(&self::_the_last_reply(&[v_memory.clone()])?)?), &rt::g(n::G_A_CARD_IS_LONG))?)));
}
static SIG__the_same_answer: rt::Sig = rt::Sig { name: "_the_same_answer", params: &["reply", "text", "memory", "today"], positional: 4, vararg: false, kwarg: false };

/// True when the answer says the word back, a plural or a form of it counting.
pub fn _names(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_word = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_other = V::Undef;
    v_said = rt::lower(&self::_flat(&[v_reply.clone()])?)?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    'l42: for x41 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 16 /* [a-z']+ */).clone(), v_said.clone()], &[])?)? {
        v_other = x41;
        if (rt::eq(&v_other, &v_word) || rt::truthy(&crate::memory::topics::alike(&[v_other.clone(), v_word.clone()])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__names: rt::Sig = rt::Sig { name: "_names", params: &["reply", "word"], positional: 2, vararg: false, kwarg: false };

/// True when this is the answer the person has just read, in its own opening words.
///
/// Only the turn before counts: an entry that said the same thing four turns back is saying it to
/// a different question now, and the chat has moved since.
pub fn _the_answer_above(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_opening = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_turns = V::list({ let mut l43: Vec<V> = Vec::new();
    for x44 in rt::iter(&{ let o45 = rt::get(&v_memory, rt::k(K + 11 /* turns */))?; if rt::truthy(&o45) { o45 } else { V::list(vec![]) } })? {
    let v_turn = x44;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l43.push(v_turn.clone());
    }
l43 });
    if !rt::truthy(&v_turns) {
        return Ok(V::Bool(false));
    }
    v_opening = rt::method(rt::k(K + 0 /*   */), "join", &[rt::slice(&rt::split(&rt::lower(&self::_flat(&[v_reply.clone()])?)?)?, &V::None, &V::Int(10), &V::None)?], &[])?;
    if !rt::truthy(&v_opening) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::contains(&rt::lower(&self::_flat(&[rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 15 /* bot */))?])?)?, &v_opening)?));
}
static SIG__the_answer_above: rt::Sig = rt::Sig { name: "_the_answer_above", params: &["reply", "memory"], positional: 2, vararg: false, kwarg: false };

/// The things in the chat it is worth answering a bare ask about, newest first.
///
/// A subject is worth answering when it is the person's own line, when it says something is
/// wrong with them, and when a word of it can be put into the question; everything else - a
/// house, a boiler, a train, a picnic, a question - is not something to take anything for.
pub fn _the_subjects_to_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_out = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_words = V::Undef;
    v_out = V::list(vec![]);
    'l47: for x46 in rt::iter(&self::_subjects(&[v_memory.clone()])?)? {
        v_subject = x46;
        if (!rt::truthy(&rt::method(&rt::g(n::G_THEIRS), "search", &[v_subject.clone()], &[])?) || rt::contains(&v_subject, rt::k(K + 17 /* ? */))?) {
            continue 'l47;
        }
        if !rt::truthy(&self::_a_complaint(&[v_subject.clone()])?) {
            continue 'l47;
        }
        v_words = self::_the_things_to_take_for(&[v_subject.clone()])?;
        if rt::truthy(&v_words) {
            let _ = rt::method(&v_out, "append", &[V::tuple(vec![v_subject.clone(), v_words.clone()])], &[])?;
        }
    }
    return Ok(v_out.clone());
}
static SIG__the_subjects_to_answer: rt::Sig = rt::Sig { name: "_the_subjects_to_answer", params: &["memory", "text"], positional: 2, vararg: false, kwarg: false };

/// True when the line is the bare ask and the chat has something to answer it about.
///
/// Read by the arbiter as the module's claim (`TAKES_AS_IT_COMES`), so it asks no entry: the
/// reading of the chat is cheap, and the answer is not written until the turn is this module's.
pub fn the_ask_and_the_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let r48: Result<(), rt::Exc> = 't48: {
        if !rt::truthy(&rt::tr!('t48, self::_asks_what_to_take(&[v_text.clone()]))) {
            return Ok(V::Bool(false));
        }
        if rt::truthy(&rt::tr!('t48, self::_a_trip_above(&[v_memory.clone(), v_text.clone()]))) {
            return Ok(V::Bool(false));
        }
        return Ok(V::Bool(rt::truthy(&rt::tr!('t48, self::_the_subjects_to_answer(&[v_memory.clone(), v_text.clone()])))));
        Ok(())
    };
    if let Err(e48) = r48 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG_the_ask_and_the_subject: rt::Sig = rt::Sig { name: "the_ask_and_the_subject", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The answer to a bare "what can i take", about the thing the chat is on, or "".
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_asked = V::Undef;
    let mut v_today = V::Undef;
    let mut v_already = V::Undef;
    let mut v_in_pain = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_word = V::Undef;
    let mut v_formula = V::Undef;
    let mut v_reply = V::Undef;
    if !rt::truthy(&self::_asks_what_to_take(&[v_text.clone()])?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if rt::truthy(&self::_a_trip_above(&[v_memory.clone(), v_text.clone()])?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_asked = V::Int(0);
    v_today = V::list(vec![]);
    v_already = rt::k(K + 1 /*  */).clone();
    v_in_pain = rt::k(K + 1 /*  */).clone();
    'l50: for x49 in rt::iter(&self::_subjects(&[v_memory.clone()])?)? {
        v_subject = x49;
        if (!rt::truthy(&rt::method(&rt::g(n::G_THEIRS), "search", &[v_subject.clone()], &[])?) || rt::contains(&v_subject, rt::k(K + 17 /* ? */))?) {
            continue 'l50;
        }
        if !rt::truthy(&self::_a_complaint(&[v_subject.clone()])?) {
            continue 'l50;
        }
        'l52: for x51 in rt::iter(&self::_the_things_to_take_for(&[v_subject.clone()])?)? {
            v_word = x51;
            'l54: for x53 in rt::iter(&rt::g(n::G_FORMULAS))? {
                v_formula = x53;
                if rt::ge(&v_asked, &rt::g(n::G_THE_ASKS_A_LINE_MAKES))? {
                    return Ok(rt::k(K + 1 /*  */).clone());
                }
                let z55 = V::Int(1);
                rt::iadd(&mut v_asked, &z55)?;
                v_reply = self::_the_answer(&[rt::rem(&v_formula, &v_word)?, v_memory.clone()])?;
                if (!rt::truthy(&v_reply) || !rt::truthy(&self::_names(&[v_reply.clone(), v_word.clone()])?)) {
                    continue 'l54;
                }
                if rt::truthy(&self::_the_answer_above(&[v_reply.clone(), v_memory.clone()])?) {
                    if !rt::truthy(&v_already) {
                        v_already = v_reply.clone();
                        v_in_pain = v_subject.clone();
                    }
                    continue 'l54;
                }
                if rt::truthy(&self::_the_same_answer(&[v_reply.clone(), v_text.clone(), v_memory.clone(), v_today.clone()])?) {
                    continue 'l54;
                }
                return Ok(self::_the_situation_this_chat_is_in(&[v_reply.clone(), v_memory.clone()])?);
            }
        }
    }
    if (rt::truthy(&v_in_pain) && rt::truthy(&rt::method(&rt::g(n::G_IN_PAIN), "search", &[v_in_pain.clone()], &[])?)) {
        v_reply = self::_the_answer(&[rt::index(&rt::g(n::G_PAINKILLER_ASKS), &V::Int(0))?, v_memory.clone()])?;
        if (rt::truthy(&v_reply) && !rt::truthy(&self::_the_answer_above(&[v_reply.clone(), v_memory.clone()])?) && !rt::truthy(&self::_the_same_answer(&[v_reply.clone(), v_text.clone(), v_memory.clone(), v_today.clone()])?)) {
            return Ok(v_reply.clone());
        }
    }
    if (rt::truthy(&v_already) && rt::truthy(&self::_the_same_answer(&[v_already.clone(), v_text.clone(), v_memory.clone(), v_today.clone()])?)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    return Ok(v_already.clone());
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_topics, rt::import_from(crate::memory::ID, "topics")?);
    rt::gset(n::G_FILLER, rt::pattern(rt::k(K + 18), &V::Int(0))?);
    rt::gset(n::G_NOTHING_NAMED, rt::pattern(rt::k(K + 19), &V::Int(2))?);
    rt::gset(n::G_TRIP, rt::pattern(rt::k(K + 20), &V::Int(2))?);
    rt::gset(n::G_THEIRS, rt::pattern(rt::k(K + 21 /* \\b(?:i|im|i'm|ive|i've|id|i'd|my|me|we|we're|weve|our|us)\\b */), &V::Int(2))?);
    rt::gset(n::G_NOT_A_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 22))?], &[])?);
    rt::gset(n::G_A_FORM_OF_A_VERB, rt::pattern(rt::k(K + 23 /* ^(?:[a-z]{3,})(?:ing|ed)$ */), &V::Int(0))?);
    rt::gset(n::G_FORMULAS, rt::k(K + 24).clone());
    rt::gset(n::G_PAINKILLER_ASKS, rt::k(K + 25).clone());
    rt::gset(n::G_IN_PAIN, rt::pattern(rt::k(K + 26), &V::Int(2))?);
    rt::gset(n::G_FEEDING, rt::pattern(rt::k(K + 27), &V::Int(2))?);
    rt::gset(n::G_PREGNANT, rt::pattern(rt::k(K + 28), &V::Int(2))?);
    rt::gset(n::G_A_SENTENCE, rt::pattern(rt::k(K + 29 /* [^.!?]+(?:[.!?]+|$) */), &V::Int(0))?);
    rt::gset(n::G_A_CARD_IS_LONG, V::Int(120));
    rt::gset(n::G_THE_SUBJECTS_A_CHAT_HAS, V::Int(2));
    rt::gset(n::G_THE_WORDS_A_SUBJECT_HAS, V::Int(2));
    rt::gset(n::G_THE_ASKS_A_LINE_MAKES, V::Int(3));
    rt::gset(n::G__flat, rt::def(&SIG__flat, vec![], self::_flat));
    rt::gset(n::G__asks_what_to_take, rt::def(&SIG__asks_what_to_take, vec![], self::_asks_what_to_take));
    rt::gset(n::G__complaint_words, rt::def(&SIG__complaint_words, vec![], self::_complaint_words));
    rt::gset(n::G_COMPLAINT, V::None);
    rt::gset(n::G_NOT_THEIRS, V::None);
    rt::gset(n::G__someone_else, rt::def(&SIG__someone_else, vec![], self::_someone_else));
    rt::gset(n::G__a_complaint, rt::def(&SIG__a_complaint, vec![], self::_a_complaint));
    rt::gset(n::G__subjects, rt::def(&SIG__subjects, vec![], self::_subjects));
    rt::gset(n::G__the_things_to_take_for, rt::def(&SIG__the_things_to_take_for, vec![], self::_the_things_to_take_for));
    rt::gset(n::G__a_trip_above, rt::def(&SIG__a_trip_above, vec![], self::_a_trip_above));
    rt::gset(n::G__the_answer, rt::def(&SIG__the_answer, vec![], self::_the_answer));
    rt::gset(n::G__the_said_in_the_chat, rt::def(&SIG__the_said_in_the_chat, vec![], self::_the_said_in_the_chat));
    rt::gset(n::G__the_last_reply, rt::def(&SIG__the_last_reply, vec![], self::_the_last_reply));
    rt::gset(n::G__the_situation_this_chat_is_in, rt::def(&SIG__the_situation_this_chat_is_in, vec![], self::_the_situation_this_chat_is_in));
    rt::gset(n::G__the_answer_today, rt::def(&SIG__the_answer_today, vec![], self::_the_answer_today));
    rt::gset(n::G__the_same_answer, rt::def(&SIG__the_same_answer, vec![], self::_the_same_answer));
    rt::gset(n::G__names, rt::def(&SIG__names, vec![], self::_names));
    rt::gset(n::G__the_answer_above, rt::def(&SIG__the_answer_above, vec![], self::_the_answer_above));
    rt::gset(n::G__the_subjects_to_answer, rt::def(&SIG__the_subjects_to_answer, vec![], self::_the_subjects_to_answer));
    rt::gset(n::G_the_ask_and_the_subject, rt::def(&SIG_the_ask_and_the_subject, vec![], self::the_ask_and_the_subject));
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![], self::reply_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
