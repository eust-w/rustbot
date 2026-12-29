//! Generated from `bot/compose/who.py` by tools/py2rs.py.
//!
//! Who to see, when the follow-up asks for the person and not the advice again.
//!
//! "my back hurts" gets what to do about it. "who should i see" is a second, different ask: it wants
//! the person and the way in - a GP, a vet, a dentist, a physio - and nothing else in the line. On
//! main it got the advice a second time (the back paragraph, the scratching paragraph), the flat
//! "That is everything I have on that one", or the search hedge.
//!
//! The person is usually already in the bot's own last line: the answer to a symptom, a pet or a
//! child's rash names the one to go to, because that is how the entry ends. So this reads the person
//! out of that answer and hands that sentence back, with one line of its own on how to get to them.
//! Nothing is invented about the subject: the sentence was said a moment ago, and the line after it
//! is only about booking, not about the condition.
//!
//! When the answer named nobody (the worry answer, the low-mood answer), the person comes from the
//! topic the line was read as: health and low mood to a GP, pets to a vet, with the obvious exception
//! read off the thread ("tooth" is a dentist, not a GP). Anything else - a household fault, a money
//! question, a bereavement - is left alone, because those threads already answer "who do i call"
//! themselves.
//!
//! It only reads a line that is nothing but the ask (a bare "who should i see", "who do i call then",
//! "who to ask about it"): a line that carries its own subject ("who do i call about the boiler",
//! "which doctor is best for skin") belongs to the entry that knows the subject.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 122;
const K: u32 = 9622;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 10577;
    pub const G_earlier: u32 = 10578;
    pub const G_understand: u32 = 10579;
    pub const G_pick: u32 = 10580;
    pub const G_EXPERTS: u32 = 10581;
    pub const G_LEAD: u32 = 10582;
    pub const G_WHO_ASK: u32 = 10583;
    pub const G_PREAMBLE: u32 = 10584;
    pub const G_EARLY: u32 = 10585;
    pub const G_BY_TOPIC: u32 = 10586;
    pub const G_THREAD: u32 = 10587;
    pub const G_QUIET: u32 = 10588;
    pub const G_CARE_TOPICS: u32 = 10589;
    pub const G__flat: u32 = 10590;
    pub const G_asks_who: u32 = 10591;
    pub const G__last_module: u32 = 10592;
    pub const G__last_reply: u32 = 10593;
    pub const G__names_no_subject: u32 = 10594;
    pub const G__the_subject: u32 = 10595;
    pub const G__thread_text: u32 = 10596;
    pub const G__sentence_at: u32 = 10597;
    pub const G__person_in: u32 = 10598;
    pub const G__cut_the_preamble: u32 = 10599;
    pub const G__tidy: u32 = 10600;
    pub const G__lead_of: u32 = 10601;
    pub const G__the_way_in: u32 = 10602;
    pub const G__says_it_again: u32 = 10603;
    pub const G__person_for_the_topic: u32 = 10604;
    pub const G__from_the_answer: u32 = 10605;
    pub const G_reply_for: u32 = 10606;
    pub const G_takes_as_it_comes: u32 = 10607;
    pub const G_TAKES_AS_IT_COMES: u32 = 10608;
}


pub fn _flat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    v_text = rt::lower(&rt::strip(&rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } }))?)?;
    v_text = rt::method(&rt::method(&v_text, "replace", &[rt::k(K + 1 /* ’ */).clone(), rt::k(K + 2 /* ' */).clone()], &[])?, "replace", &[rt::k(K + 3 /* ‘ */).clone(), rt::k(K + 2 /* ' */).clone()], &[])?;
    return Ok(rt::b(B::re_sub, &[rt::k(K + 4 /* \\s+ */).clone(), rt::k(K + 5 /*   */).clone(), v_text.clone()], &[])?);
}
static SIG__flat: rt::Sig = rt::Sig { name: "_flat", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line is nothing but a request for the person to see.
pub fn asks_who(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_WHO_ASK), "match", &[rt::method(&self::_flat(&[v_text.clone()])?, "strip", &[rt::k(K + 6 /*  .!? */).clone()], &[])?], &[])?)));
}
static SIG_asks_who: rt::Sig = rt::Sig { name: "asks_who", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn _last_module(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    return Ok(crate::memory::holds::last_module(&[v_memory.clone()])?);
}
static SIG__last_module: rt::Sig = rt::Sig { name: "_last_module", params: &["memory"], positional: 1, vararg: false, kwarg: false };

pub fn _last_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    return Ok(crate::memory::holds::last_reply(&[v_memory.clone()])?);
}
static SIG__last_reply: rt::Sig = rt::Sig { name: "_last_reply", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True for a line that only says to go on: "what can i do", "and then", "thanks".
///
/// The understander's keywords are what is left of a line once the grammar is gone, so a line
/// with none of them named nothing: it is a follow-up about the subject before it.
pub fn _names_no_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_read = V::Undef;
    if rt::truthy(&self::asks_who(&[v_line.clone()])?) {
        return Ok(V::Bool(true));
    }
    v_read = crate::understanding::understand(&[self::_flat(&[v_line.clone()])?, V::dict(rt::Dict::default())])?;
    return Ok(V::Bool(!rt::truthy(&V::list({ let mut l3: Vec<V> = Vec::new();
    for x4 in rt::iter(&{ let o5 = rt::get(&v_read, rt::k(K + 7 /* keywords */))?; if rt::truthy(&o5) { o5 } else { V::list(vec![]) } })? {
    let v_word = x4;
    if !rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))? { continue; }
    l3.push(v_word.clone());
    }
l3 }))));
}
static SIG__names_no_subject: rt::Sig = rt::Sig { name: "_names_no_subject", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// (turn index, the answer to it) for the last line that named a subject.
///
/// A bare "who do i ring" is about the last thing the person described, which is not always the
/// last line and is almost never the last answer. "she keeps falling" is answered "a second one
/// is worth a GP visit", "what can i do" is answered with the grab-rails checklist, and the ask
/// arrives after an answer that names nobody: the person the thread named is in the answer to the
/// line that named the subject.
pub fn _the_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_index = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 8 /* turns */))? } else { V::None };
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(V::None);
    }
    'l7: for x6 in rt::iter(&rt::b(B::range, &[rt::sub(&V::int(rt::len(&v_turns)?), &V::Int(1))?, V::Int(-1), V::Int(-1)], &[])?)? {
        v_index = x6;
        v_turn = rt::index(&v_turns, &v_index)?;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l7;
        }
        v_line = rt::str(&{ let o8 = rt::get(&v_turn, rt::k(K + 9 /* user */))?; if rt::truthy(&o8) { o8 } else { rt::k(K + 0 /*  */).clone() } });
        if (!rt::truthy(&v_line) || rt::truthy(&self::_names_no_subject(&[v_line.clone()])?)) {
            continue 'l7;
        }
        return Ok(V::tuple(vec![v_index.clone(), rt::str(&{ let o9 = rt::get(&v_turn, rt::k(K + 10 /* bot */))?; if rt::truthy(&o9) { o9 } else { rt::k(K + 0 /*  */).clone() } }), v_line.clone()]));
    }
    return Ok(V::None);
}
static SIG__the_subject: rt::Sig = rt::Sig { name: "_the_subject", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// What the person said over the last few lines, which is what the thread is about.
///
/// Their own words only. The bot's answers are where the *person* is read from, and they are the
/// worst place to read the subject from: advice names things the person never mentioned, as the
/// thing to rule out or to check. "my mum keeps falling" / "what can i do" ends "...and get the
/// eyes checked", and "who do i ring" was answered "An optician: book an eye test" - the mother
/// had fallen, and a passing mention in the advice became the subject of the thread.
pub fn _thread_text(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_answer = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_turn = V::Undef;
    v_said = V::list(vec![v_answer.clone()]);
    'l11: for x10 in rt::iter(&rt::slice(&crate::memory::holds::turns(&[v_memory.clone()])?, &V::Int(-3), &V::None, &V::None)?)? {
        v_turn = x10;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l11;
        }
        let _ = rt::method(&v_said, "append", &[rt::str(&{ let o12 = rt::get(&v_turn, rt::k(K + 9 /* user */))?; if rt::truthy(&o12) { o12 } else { rt::k(K + 0 /*  */).clone() } })], &[])?;
    }
    return Ok(rt::join(rt::k(K + 5 /*   */), { let mut l13: Vec<V> = Vec::new();
    for x14 in rt::iter(&v_said)? {
    let v_part = x14;
    if !rt::truthy(&v_part) { continue; }
    l13.push(v_part.clone());
    }
l13 })?);
}
static SIG__thread_text: rt::Sig = rt::Sig { name: "_thread_text", params: &["memory", "answer"], positional: 2, vararg: false, kwarg: false };

/// (the sentence of `text` the offset `at` sits in, where that sentence starts).
pub fn _sentence_at(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_at = a[1].clone();
    let mut v_begin = V::Undef;
    let mut v_found = V::Undef;
    v_begin = V::Int(0);
    'l16: for x15 in rt::iter(&rt::b(B::re_finditer, &[rt::k(K + 11 /* (?<=[.!?])  */).clone(), v_text.clone()], &[])?)? {
        v_found = x15;
        if rt::ge(&rt::method(&v_found, "start", &[], &[])?, &v_at)? {
            return Ok(V::tuple(vec![rt::slice(&v_text, &v_begin, &rt::method(&v_found, "start", &[], &[])?, &V::None)?, v_begin.clone()]));
        }
        v_begin = rt::method(&v_found, "end", &[], &[])?;
    }
    return Ok(V::tuple(vec![rt::slice(&v_text, &v_begin, &V::None, &V::None)?, v_begin.clone()]));
}
static SIG__sentence_at: rt::Sig = rt::Sig { name: "_sentence_at", params: &["text", "at"], positional: 2, vararg: false, kwarg: false };

/// (person, the sentence that names them, offset of the person in it) from an answer, or None.
pub fn _person_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_best = V::Undef;
    let mut v_name = V::Undef;
    let mut v_words = V::Undef;
    let mut v__way = V::Undef;
    let mut v_found = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_start = V::Undef;
    v_best = V::None;
    'l18: for x17 in rt::iter(&rt::g(n::G_EXPERTS))? {
        let w19 = x17;
        let u19 = rt::unpack(&w19, 3)?;
        v_name = u19[0].clone();
        v_words = u19[1].clone();
        v__way = u19[2].clone();
        v_found = rt::method(&v_words, "search", &[v_said.clone()], &[])?;
        if !rt::truthy(&v_found) {
            continue 'l18;
        }
        if (!rt::is_none(&v_best) && rt::ge(&rt::method(&v_found, "start", &[], &[])?, &rt::index(&v_best, &V::Int(3))?)?) {
            continue 'l18;
        }
        let w20 = self::_sentence_at(&[v_said.clone(), rt::method(&v_found, "start", &[], &[])?])?;
        let u20 = rt::unpack(&w20, 2)?;
        v_sentence = u20[0].clone();
        v_start = u20[1].clone();
        v_best = V::tuple(vec![v_name.clone(), v_sentence.clone(), rt::b(B::max, &[V::Int(0), rt::sub(&rt::method(&v_found, "start", &[], &[])?, &v_start)?], &[])?, rt::method(&v_found, "start", &[], &[])?]);
    }
    if rt::is_none(&v_best) {
        return Ok(V::None);
    }
    return Ok(V::tuple(vec![rt::index(&v_best, &V::Int(0))?, rt::index(&v_best, &V::Int(1))?, rt::index(&v_best, &V::Int(2))?]));
}
static SIG__person_in: rt::Sig = rt::Sig { name: "_person_in", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The referral from the person's own clause in, without the run-up to it.
///
/// "Weeks of it is not a bad day any more, and it is worth saying to a GP rather than waiting it
/// out" is a referral from the "and": handed back whole, the person gets the mood sentence again
/// before the name they asked for.
pub fn _cut_the_preamble(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_at = a[1].clone();
    let mut v_start = V::Undef;
    let mut v_found = V::Undef;
    v_start = V::Int(0);
    'l22: for x21 in rt::iter(&rt::method(&rt::g(n::G_PREAMBLE), "finditer", &[v_sentence.clone()], &[])?)? {
        v_found = x21;
        if rt::gt(&rt::method(&v_found, "end", &[], &[])?, &v_at)? {
            break 'l22;
        }
        if rt::le(&rt::sub(&v_at, &rt::method(&v_found, "end", &[], &[])?)?, &V::Int(80))? {
            v_start = rt::method(&v_found, "end", &[], &[])?;
        }
    }
    return Ok(V::tuple(vec![rt::strip(&rt::slice(&v_sentence, &v_start, &V::None, &V::None)?)?, v_start.clone()]));
}
static SIG__cut_the_preamble: rt::Sig = rt::Sig { name: "_cut_the_preamble", params: &["sentence", "at"], positional: 2, vararg: false, kwarg: false };

pub fn _tidy(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    v_clause = rt::method(&rt::strip(&rt::method(&rt::strip(&v_clause)?, "strip", &[rt::k(K + 12 /* \" */).clone()], &[])?)?, "rstrip", &[rt::k(K + 13 /*  ,;: */).clone()], &[])?;
    if (rt::truthy(&v_clause) && !rt::truthy(&rt::method(&v_clause, "endswith", &[rt::k(K + 14).clone()], &[])?)) {
        let z23 = rt::k(K + 15 /* . */).clone();
        rt::iadd(&mut v_clause, &z23)?;
    }
    if rt::truthy(&rt::method(&rt::slice(&v_clause, &V::None, &V::Int(1), &V::None)?, "islower", &[], &[])?) {
        v_clause = rt::add(&rt::method(&rt::index(&v_clause, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_clause, &V::Int(1), &V::None, &V::None)?)?;
    }
    return Ok(v_clause.clone());
}
static SIG__tidy: rt::Sig = rt::Sig { name: "_tidy", params: &["clause"], positional: 1, vararg: false, kwarg: false };

pub fn _lead_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_name = a[0].clone();
    return Ok(rt::method(&rt::g(n::G_LEAD), "get", &[v_name.clone(), v_name.clone()], &[])?);
}
static SIG__lead_of: rt::Sig = rt::Sig { name: "_lead_of", params: &["name"], positional: 1, vararg: false, kwarg: false };

/// The one line of the reply that is not the answer's: how to get to the person.
///
/// A way in the answer already gave ("ring the practice", "ask for the earliest appointment") is
/// not said again: the line is there to add the step, not to say it twice.
pub fn _the_way_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_name = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = a[2].clone();
    let mut v_clause = a[3].clone();
    let mut v_ways = V::Undef;
    let mut v_other = V::Undef;
    let mut v__words = V::Undef;
    let mut v_options = V::Undef;
    let mut v_said_flat = V::Undef;
    let mut v_fresh = V::Undef;
    v_ways = rt::k(K + 16).clone();
    'l25: for x24 in rt::iter(&rt::g(n::G_EXPERTS))? {
        let w26 = x24;
        let u26 = rt::unpack(&w26, 3)?;
        v_other = u26[0].clone();
        v__words = u26[1].clone();
        v_options = u26[2].clone();
        if rt::eq(&v_other, &v_name) {
            v_ways = v_options.clone();
        }
    }
    if !rt::truthy(&v_ways) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_said_flat = self::_flat(&[v_clause.clone()])?;
    v_fresh = V::list({ let mut l27: Vec<V> = Vec::new();
    for x28 in rt::iter(&v_ways)? {
    let v_way = x28;
    if !!rt::truthy(&self::_says_it_again(&[v_way.clone(), v_said_flat.clone()])?) { continue; }
    l27.push(v_way.clone());
    }
l27 });
    return Ok(crate::compose::pick(&[{ let o29 = v_fresh.clone(); if rt::truthy(&o29) { o29 } else { rt::b(B::list, &[v_ways.clone()], &[])? } }, v_memory.clone(), v_said.clone()])?);
}
static SIG__the_way_in: rt::Sig = rt::Sig { name: "_the_way_in", params: &["name", "memory", "said", "clause"], positional: 4, vararg: false, kwarg: false };

/// True when the way in repeats a run of three words the clause already used.
pub fn _says_it_again(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_way = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_at = V::Undef;
    v_words = rt::split(&self::_flat(&[v_way.clone()])?)?;
    'l31: for x30 in rt::iter(&rt::b(B::range, &[V::Int(0), rt::b(B::max, &[V::Int(0), rt::sub(&V::int(rt::len(&v_words)?), &V::Int(2))?], &[])?], &[])?)? {
        v_at = x30;
        if rt::contains(&v_said, &rt::method(rt::k(K + 5 /*   */), "join", &[rt::slice(&v_words, &v_at, &rt::add(&v_at, &V::Int(3))?, &V::None)?], &[])?)? {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__says_it_again: rt::Sig = rt::Sig { name: "_says_it_again", params: &["way", "said"], positional: 2, vararg: false, kwarg: false };

/// The person the thread is about, when the answer named nobody.
///
/// `subject` is the last line that named one: its reading beats the carried topic, which can be
/// a topic of its own ("my dog keeps scratching" then "my boiler is noisy" left `pets` on the
/// reading of a who-ask, and "who do i call" was answered "A vet").
pub fn _person_for_the_topic(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_subject = a[2].clone();
    let mut v_read = V::Undef;
    let mut v_topics = V::Undef;
    let mut v_one = V::Undef;
    let mut v_theirs = V::Undef;
    let mut v_care = V::Undef;
    let mut v_thread = V::Undef;
    let mut v_name = V::Undef;
    let mut v_words = V::Undef;
    let mut v_topic = V::Undef;
    v_read = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 17 /* understood */))? } else { V::None };
    v_topics = V::list(vec![]);
    if rt::isa(&v_read, &[B::dict]) {
        v_topics = V::list({ let mut l32: Vec<V> = Vec::new();
        for x33 in rt::iter(&{ let o34 = rt::get(&v_read, rt::k(K + 18 /* topics */))?; if rt::truthy(&o34) { o34 } else { V::list(vec![]) } })? {
        let v_t = x33;
        l32.push(rt::lower(&rt::str(&v_t))?);
        }
l32 });
        v_one = rt::lower(&rt::str(&{ let o35 = rt::get(&v_read, rt::k(K + 19 /* topic */))?; if rt::truthy(&o35) { o35 } else { rt::k(K + 0 /*  */).clone() } }))?;
        if rt::truthy(&v_one) {
            let _ = rt::method(&v_topics, "append", &[v_one.clone()], &[])?;
        }
    }
    if rt::truthy(&v_subject) {
        v_theirs = crate::understanding::understand(&[self::_flat(&[v_subject.clone()])?, V::dict(rt::Dict::default())])?;
        if (rt::isa(&v_theirs, &[B::dict]) && rt::truthy(&rt::get(&v_theirs, rt::k(K + 18 /* topics */))?)) {
            v_topics = V::list({ let mut l37: Vec<V> = Vec::new();
            for x38 in rt::iter(&rt::index(&v_theirs, rt::k(K + 18 /* topics */))?)? {
            let v_t = x38;
            l37.push(rt::lower(&rt::str(&v_t))?);
            }
l37 });
        }
    }
    v_care = V::list({ let mut l39: Vec<V> = Vec::new();
    for x40 in rt::iter(&v_topics)? {
    let v_topic = x40;
    if !rt::contains(&rt::g(n::G_CARE_TOPICS), &v_topic)? { continue; }
    l39.push(v_topic.clone());
    }
l39 });
    if rt::truthy(&v_care) {
        v_thread = self::_thread_text(&[v_memory.clone(), v_said.clone()])?;
        'l42: for x41 in rt::iter(&rt::g(n::G_THREAD))? {
            let w43 = x41;
            let u43 = rt::unpack(&w43, 2)?;
            v_name = u43[0].clone();
            v_words = u43[1].clone();
            if rt::truthy(&rt::method(&v_words, "search", &[v_thread.clone()], &[])?) {
                return Ok(v_name.clone());
            }
        }
    }
    'l45: for x44 in rt::iter(&rt::g(n::G_BY_TOPIC))? {
        let w46 = x44;
        let u46 = rt::unpack(&w46, 2)?;
        v_topic = u46[0].clone();
        v_name = u46[1].clone();
        if rt::contains(&v_topics, &v_topic)? {
            return Ok(v_name.clone());
        }
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__person_for_the_topic: rt::Sig = rt::Sig { name: "_person_for_the_topic", params: &["memory", "said", "subject"], positional: 3, vararg: false, kwarg: false };

/// The person the answer named, with the one line on how to get to them.
///
/// `repeat` is False when the sentence comes from an answer the person has already heard: the
/// answer above the last one is not said again, so the reply is the person and the way in.
pub fn _from_the_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_name = a[0].clone();
    let mut v_sentence = a[1].clone();
    let mut v_at = a[2].clone();
    let mut v_memory = a[3].clone();
    let mut v_said = a[4].clone();
    let mut v_repeat = a[5].clone();
    let mut v_clause = V::Undef;
    let mut v_start = V::Undef;
    let mut v_way = V::Undef;
    let mut v_body = V::Undef;
    let w47 = self::_cut_the_preamble(&[v_sentence.clone(), v_at.clone()])?;
    let u47 = rt::unpack(&w47, 2)?;
    v_clause = u47[0].clone();
    v_start = u47[1].clone();
    v_way = self::_the_way_in(&[v_name.clone(), v_memory.clone(), v_said.clone(), v_clause.clone()])?;
    if !rt::truthy(&v_way) {
        return Ok(V::None);
    }
    if (rt::truthy(&v_repeat) && rt::le(&rt::sub(&v_at, &v_start)?, &rt::g(n::G_EARLY))?) {
        v_body = self::_tidy(&[v_clause.clone()])?;
        if (rt::truthy(&v_way) && !rt::truthy(&self::_says_it_again(&[v_way.clone(), self::_flat(&[v_body.clone()])?])?)) {
            v_body = rt::add(&rt::add(&rt::add(&rt::add(&v_body, rt::k(K + 5 /*   */))?, &rt::method(&rt::index(&v_way, &V::Int(0))?, "upper", &[], &[])?)?, &rt::slice(&v_way, &V::Int(1), &V::None, &V::None)?)?, rt::k(K + 15 /* . */))?;
        }
        return Ok(v_body.clone());
    }
    return Ok(rt::add(&rt::add(&rt::add(&self::_lead_of(&[v_name.clone()])?, rt::k(K + 20 /* :  */))?, &v_way)?, rt::k(K + 15 /* . */))?);
}
static SIG__from_the_answer: rt::Sig = rt::Sig { name: "_from_the_answer", params: &["name", "sentence", "at", "memory", "said", "repeat"], positional: 6, vararg: false, kwarg: false };

/// The person to see, or None on every line that is not a bare ask for one.
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_answer = V::Undef;
    let mut v_found = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_name = V::Undef;
    let mut v_way = V::Undef;
    v_memory = if rt::isa(&v_memory, &[B::dict]) { v_memory.clone() } else { V::dict(rt::Dict::default()) };
    if !rt::truthy(&self::asks_who(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    if rt::contains(&rt::g(n::G_QUIET), &self::_last_module(&[v_memory.clone()])?)? {
        return Ok(V::None);
    }
    v_answer = self::_last_reply(&[v_memory.clone()])?;
    if !rt::truthy(&v_answer) {
        return Ok(V::None);
    }
    v_found = self::_person_in(&[v_answer.clone()])?;
    if rt::truthy(&v_found) {
        v_reply = rt::call(&rt::g(n::G__from_the_answer), &{ let mut i49: Vec<V> = Vec::new();
i49.extend(rt::collect(&v_found)?); i49 }, &[("memory", v_memory.clone()), ("said", v_text.clone())])?;
        if rt::truthy(&v_reply) {
            return Ok(v_reply.clone());
        }
    }
    v_subject = self::_the_subject(&[v_memory.clone()])?;
    v_turns = { let o50 = rt::get(&v_memory, rt::k(K + 8 /* turns */))?; if rt::truthy(&o50) { o50 } else { V::list(vec![]) } };
    if (rt::truthy(&v_subject) && rt::truthy(&rt::index(&v_subject, &V::Int(1))?) && !rt::eq(&rt::index(&v_subject, &V::Int(0))?, &rt::sub(&V::int(rt::len(&v_turns)?), &V::Int(1))?)) {
        v_found = self::_person_in(&[rt::index(&v_subject, &V::Int(1))?])?;
        if rt::truthy(&v_found) {
            v_reply = rt::call(&rt::g(n::G__from_the_answer), &{ let mut i51: Vec<V> = Vec::new();
i51.extend(rt::collect(&v_found)?); i51 }, &[("memory", v_memory.clone()), ("said", v_text.clone()), ("repeat", V::Bool(false))])?;
            if rt::truthy(&v_reply) {
                return Ok(v_reply.clone());
            }
        }
    }
    v_name = self::_person_for_the_topic(&[v_memory.clone(), v_text.clone(), if rt::truthy(&v_subject) { rt::index(&v_subject, &V::Int(2))? } else { rt::k(K + 0 /*  */).clone() }])?;
    if !rt::truthy(&v_name) {
        return Ok(V::None);
    }
    v_way = self::_the_way_in(&[v_name.clone(), v_memory.clone(), v_text.clone(), rt::default(n::G__the_way_in, 3)])?;
    if !rt::truthy(&v_way) {
        return Ok(V::None);
    }
    return Ok(rt::add(&rt::add(&rt::add(&self::_lead_of(&[v_name.clone()])?, rt::k(K + 20 /* :  */))?, &v_way)?, rt::k(K + 15 /* . */))?);
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Only on a line that is nothing but the ask, over a thread that has a person to name.
pub fn takes_as_it_comes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let r52: Result<(), rt::Exc> = 't52: {
        return Ok(V::Bool(!rt::is_none(&rt::tr!('t52, self::reply_for(&[v_text.clone(), v_memory.clone()])))));
        Ok(())
    };
    if let Err(e52) = r52 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG_takes_as_it_comes: rt::Sig = rt::Sig { name: "takes_as_it_comes", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_earlier, rt::import_from(crate::memory::ID, "holds")?);
    rt::gset(n::G_understand, rt::import_from(crate::understanding::ID, "understand")?);
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_EXPERTS, V::tuple(vec![V::tuple(vec![rt::k(K + 21 /* health visitor */).clone(), rt::pattern(rt::k(K + 22 /* \\bhealth visitors?\\b */), &V::Int(2))?, rt::k(K + 23).clone()]), V::tuple(vec![rt::k(K + 24 /* vet */).clone(), rt::pattern(rt::k(K + 25 /* \\bvets?\\b|\\bvet's\\b|\\bveterinary\\b */), &V::Int(2))?, rt::k(K + 26).clone()]), V::tuple(vec![rt::k(K + 27 /* dentist */).clone(), rt::pattern(rt::k(K + 28 /* \\bdentists?\\b|\\bhygienist\\b|\\bdental (?:practice|surgery)\\b */), &V::Int(2))?, rt::k(K + 29).clone()]), V::tuple(vec![rt::k(K + 30 /* GP */).clone(), rt::pattern(rt::k(K + 31 /* \\bgp\\b|\\bgp's\\b|\\bdoctors?\\b|\\bfamily doctor\\b */), &V::Int(2))?, rt::k(K + 32).clone()]), V::tuple(vec![rt::k(K + 33 /* physio */).clone(), rt::pattern(rt::k(K + 34 /* \\bphysios?\\b|\\bphysiotherapist\\b */), &V::Int(2))?, rt::k(K + 35).clone()]), V::tuple(vec![rt::k(K + 36 /* optician */).clone(), rt::pattern(rt::k(K + 37 /* \\bopticians?\\b|\\boptometrist\\b */), &V::Int(2))?, rt::k(K + 38).clone()]), V::tuple(vec![rt::k(K + 39 /* pharmacist */).clone(), rt::pattern(rt::k(K + 40 /* \\bpharmacists?\\b|\\bchemist\\b */), &V::Int(2))?, rt::k(K + 41).clone()]), V::tuple(vec![rt::k(K + 42 /* midwife */).clone(), rt::pattern(rt::k(K + 43 /* \\bmidwives?\\b|\\bmaternity unit\\b */), &V::Int(2))?, rt::k(K + 44).clone()]), V::tuple(vec![rt::k(K + 45 /* nurse */).clone(), rt::pattern(rt::k(K + 46 /* \\bpractice nurse\\b|\\bnurse\\b */), &V::Int(2))?, rt::k(K + 47).clone()])]));
    rt::gset(n::G_LEAD, rt::k(K + 48).clone());
    rt::gset(n::G_WHO_ASK, rt::pattern(rt::k(K + 49), &V::Int(2))?);
    rt::gset(n::G_PREAMBLE, rt::pattern(rt::k(K + 50 /* (?:,\\s*(?:and|but|so)\\s+|;\\s*|\\.\\s+) */), &V::Int(2))?);
    rt::gset(n::G_EARLY, V::Int(45));
    rt::gset(n::G_BY_TOPIC, rt::k(K + 51).clone());
    rt::gset(n::G_THREAD, V::tuple(vec![V::tuple(vec![rt::k(K + 27 /* dentist */).clone(), rt::pattern(rt::k(K + 52), &V::Int(2))?]), V::tuple(vec![rt::k(K + 36 /* optician */).clone(), rt::pattern(rt::k(K + 53), &V::Int(2))?]), V::tuple(vec![rt::k(K + 42 /* midwife */).clone(), rt::pattern(rt::k(K + 54 /* \\bpregnan|\\bmidwife\\b|\\bmaternity\\b|\\bunborn\\b */), &V::Int(2))?])]));
    rt::gset(n::G_QUIET, rt::b(B::frozenset, &[rt::k(K + 55).clone()], &[])?);
    rt::gset(n::G_CARE_TOPICS, rt::b(B::frozenset, &[rt::k(K + 56).clone()], &[])?);
    rt::gset(n::G__flat, rt::def(&SIG__flat, vec![], self::_flat));
    rt::gset(n::G_asks_who, rt::def(&SIG_asks_who, vec![], self::asks_who));
    rt::gset(n::G__last_module, rt::def(&SIG__last_module, vec![], self::_last_module));
    rt::gset(n::G__last_reply, rt::def(&SIG__last_reply, vec![], self::_last_reply));
    rt::gset(n::G__names_no_subject, rt::def(&SIG__names_no_subject, vec![], self::_names_no_subject));
    rt::gset(n::G__the_subject, rt::def(&SIG__the_subject, vec![], self::_the_subject));
    rt::gset(n::G__thread_text, rt::def(&SIG__thread_text, vec![V::Undef, rt::k(K + 0 /*  */).clone()], self::_thread_text));
    rt::gset(n::G__sentence_at, rt::def(&SIG__sentence_at, vec![], self::_sentence_at));
    rt::gset(n::G__person_in, rt::def(&SIG__person_in, vec![], self::_person_in));
    rt::gset(n::G__cut_the_preamble, rt::def(&SIG__cut_the_preamble, vec![], self::_cut_the_preamble));
    rt::gset(n::G__tidy, rt::def(&SIG__tidy, vec![], self::_tidy));
    rt::gset(n::G__lead_of, rt::def(&SIG__lead_of, vec![], self::_lead_of));
    rt::gset(n::G__the_way_in, rt::def(&SIG__the_way_in, vec![V::Undef, V::Undef, V::Undef, rt::k(K + 0 /*  */).clone()], self::_the_way_in));
    rt::gset(n::G__says_it_again, rt::def(&SIG__says_it_again, vec![], self::_says_it_again));
    rt::gset(n::G__person_for_the_topic, rt::def(&SIG__person_for_the_topic, vec![V::Undef, rt::k(K + 0 /*  */).clone(), rt::k(K + 0 /*  */).clone()], self::_person_for_the_topic));
    rt::gset(n::G__from_the_answer, rt::def(&SIG__from_the_answer, vec![V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, V::Bool(true)], self::_from_the_answer));
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![], self::reply_for));
    rt::gset(n::G_takes_as_it_comes, rt::def(&SIG_takes_as_it_comes, vec![], self::takes_as_it_comes));
    rt::gset(n::G_TAKES_AS_IT_COMES, rt::g(n::G_takes_as_it_comes));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
