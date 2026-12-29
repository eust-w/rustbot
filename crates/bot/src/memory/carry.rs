//! Generated from `bot/memory/carry.py` by tools/py2rs.py.
//!
//! A condition added to a choice is answered about the choice, not about the condition.
//!
//! The person has just been given something to think about - a pet, a car, a move, a course - and
//! answers with the fact from their own life that decides it: "but i work long hours", "and i have a
//! small flat". The line names no thing of its own, so the knowledge entries for the choice cannot see
//! it, and whatever the condition reaches on its own wins the turn: "but i work long hours" after a
//! question about getting a cat was answered with the card about working hours and the rota, which is
//! a different conversation, while the pet entries hold exactly the answer wanted ("An adult cat is
//! fine with a working day...").
//!
//! This module carries the thing in hand into the line and asks the knowledge base the question the
//! person would have made of it. It answers only when
//!
//! - the line opens like an addition ("but", "and", "though", "only", "the thing is") and asks nothing,
//! - the store has nothing of its own for it, and
//! - the answer that comes back names the thing in hand, so an entry about something else cannot win.
//!
//! So a condition that has an answer of its own keeps it, and a line that opens a new subject never
//! reaches this at all.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 300;
const K: u32 = 56115;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 24382;
    pub const G_a_repair: u32 = 24383;
    pub const G_topics: u32 = 24384;
    pub const G_CONDITION: u32 = 24385;
    pub const G_MINE: u32 = 24386;
    pub const G_A_PLAN: u32 = 24387;
    pub const G_A_JOB: u32 = 24388;
    pub const G_DECIDING: u32 = 24389;
    pub const G_A_STATE: u32 = 24390;
    pub const G_A_DATE: u32 = 24391;
    pub const G_A_FIGURE: u32 = 24392;
    pub const G_ASKS: u32 = 24393;
    pub const G__flat: u32 = 24394;
    pub const G__the_thing_in_hand: u32 = 24395;
    pub const G__a_fresh_memory: u32 = 24396;
    pub const G__the_answer_without_the_condition: u32 = 24397;
    pub const G__named_in: u32 = 24398;
    pub const G__already_on_the_screen: u32 = 24399;
    pub const G_NOT_A_THING: u32 = 24400;
    pub const G_A_NAMED_THING: u32 = 24401;
    pub const G_THE_MOST_THINGS_A_VERDICT_TRIES: u32 = 24402;
    pub const G__a_verdict_on_the_other_thing: u32 = 24403;
    pub const G__a_decision_in_the_chat: u32 = 24404;
    pub const G_VERDICT: u32 = 24405;
    pub const G_VERDICT_FILLER: u32 = 24406;
    pub const G_ASKS_A_VERDICT: u32 = 24407;
    pub const G__a_verdict_asked: u32 = 24408;
    pub const G_the_verdict_in_the_chat: u32 = 24409;
    pub const G__the_verdict_answer: u32 = 24410;
    pub const G__the_answer_just_given: u32 = 24411;
    pub const G__the_things_the_verdict_is_about: u32 = 24412;
    pub const G__the_thing_they_named: u32 = 24413;
    pub const G_NOT_A_THING_AS_A_MEASURE: u32 = 24414;
    pub const G__the_lines_of_the_chat: u32 = 24415;
    pub const G_the_subject_in_the_condition: u32 = 24416;
    pub const G_QUALITY_LEAD: u32 = 24417;
    pub const G_QUALITY_WORDS: u32 = 24418;
    pub const G_A_PUDDING: u32 = 24419;
    pub const G_A_MEAL: u32 = 24420;
    pub const G__the_quality: u32 = 24421;
    pub const G_NOT_A_PUDDING: u32 = 24422;
    pub const G__the_course: u32 = 24423;
    pub const G__is_a_hedge: u32 = 24424;
    pub const G_the_quality_in_the_chat: u32 = 24425;
    pub const G__the_last_ask: u32 = 24426;
    pub const G_FREE_FROM_FOODS: u32 = 24427;
    pub const G__speaks_of: u32 = 24428;
    pub const G_FREE_FROM: u32 = 24429;
    pub const G__a_free_from: u32 = 24430;
    pub const G_CARRY_STOP: u32 = 24431;
    pub const G__the_subject_named: u32 = 24432;
    pub const G_the_limit_in_the_chat: u32 = 24433;
    pub const G_COOKS_AROUND_IT: u32 = 24434;
    pub const G__cooks_around_it: u32 = 24435;
}


pub fn _flat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?);
}
static SIG__flat: rt::Sig = rt::Sig { name: "_flat", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The subject of the chat before this line: the newest topic that is not this line itself.
pub fn _the_thing_in_hand(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_seen = V::Undef;
    let mut v_record = V::Undef;
    let mut v_topics_seen = V::Undef;
    let mut v_other = V::Undef;
    let mut v_words = V::Undef;
    let mut v_thing = V::Undef;
    v_said = rt::method(&rt::lower(&self::_flat(&[v_text.clone()])?)?, "rstrip", &[rt::k(K + 2 /* . */).clone()], &[])?;
    v_seen = V::list(vec![]);
    v_record = rt::get(&v_memory, rt::k(K + 3 /* topic */))?;
    if rt::isa(&v_record, &[B::dict]) {
        let _ = rt::method(&v_seen, "append", &[v_record.clone()], &[])?;
    }
    v_topics_seen = rt::get(&v_memory, rt::k(K + 4 /* topics */))?;
    if rt::isa(&v_topics_seen, &[B::list]) {
        let _ = rt::method(&v_seen, "extend", &[rt::generator({ let mut l2: Vec<V> = Vec::new();
        for x3 in rt::iter(&rt::b(B::reversed, &[v_topics_seen.clone()], &[])?)? {
        let v_other = x3;
        if !rt::isa(&v_other, &[B::dict]) { continue; }
        l2.push(v_other.clone());
        }
l2 })], &[])?;
    }
    'l5: for x4 in rt::iter(&v_seen)? {
        v_other = x4;
        v_words = self::_flat(&[rt::get(&v_other, rt::k(K + 5 /* text */))?])?;
        if (!rt::truthy(&v_words) || rt::eq(&rt::method(&rt::lower(&v_words)?, "rstrip", &[rt::k(K + 2 /* . */).clone()], &[])?, &v_said)) {
            continue 'l5;
        }
        v_thing = crate::memory::repair::_the_thing_the_last_line_named(&[v_words.clone()])?;
        if rt::truthy(&v_thing) {
            return Ok(V::tuple(vec![v_words.clone(), v_thing.clone()]));
        }
    }
    return Ok(rt::k(K + 6).clone());
}
static SIG__the_thing_in_hand: rt::Sig = rt::Sig { name: "_the_thing_in_hand", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The facts the person stated, without the chat: the ask is read as a line of its own.
///
/// `aside` says so to the modules that read the store's own bookkeeping: the chat is not here, so
/// nothing in it was just said, and a name in the facts is one the person gave turns ago
/// (`bot/compose/__init__.py: _name_just_given`).
pub fn _a_fresh_memory(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_fresh = V::Undef;
    let mut v_key = V::Undef;
    let _ = rt::import_from(crate::understanding::ID, "understand")?;
    v_fresh = { let mut d6 = rt::Dict::default();
rt::dict_put(&mut d6, rt::k(K + 7 /* turns */).clone(), V::list(vec![]))?;
rt::dict_put(&mut d6, rt::k(K + 8 /* aside */).clone(), V::Bool(true))?;
V::dict(d6) };
    'l8: for x7 in rt::iter(rt::k(K + 9))? {
        v_key = x7;
        if rt::contains(&v_memory, &v_key)? {
            let w9 = rt::index(&v_memory, &v_key)?;
            rt::set_index(&v_fresh, &v_key, w9)?;
        }
    }
    return Ok(v_fresh.clone());
}
static SIG__a_fresh_memory: rt::Sig = rt::Sig { name: "_a_fresh_memory", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// What the knowledge base says to this line as it was said, on its own.
pub fn _the_answer_without_the_condition(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_subject_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let _ = rt::import_from(crate::modules::ID, "answers")?;
    let r10: Result<(), rt::Exc> = 't10: {
        return Ok({ let o11 = rt::tr!('t10, rt::call(&rt::g(crate::modules::answers::n::G_respond), &[v_subject_text.clone(), rt::tr!('t10, self::_a_fresh_memory(&[v_memory.clone()]))], &[])); if rt::truthy(&o11) { o11 } else { rt::k(K + 1 /*  */).clone() } });
        Ok(())
    };
    if let Err(e10) = r10 {
        {
            return Ok(rt::k(K + 1 /*  */).clone());
        }
    }
    unreachable!();
}
static SIG__the_answer_without_the_condition: rt::Sig = rt::Sig { name: "_the_answer_without_the_condition", params: &["subject_text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Does the answer talk about the thing in hand? A plural counts as its own word.
pub fn _named_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_thing = a[1].clone();
    let mut v_subject = a[2].clone();
    let mut v_said = V::Undef;
    let mut v_word = V::Undef;
    let mut v_forms = V::Undef;
    let mut v_form = V::Undef;
    v_said = rt::lower(&self::_flat(&[v_reply.clone()])?)?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    'l13: for x12 in rt::iter(&crate::memory::topics::keywords(&[v_subject.clone()])?)? {
        v_word = x12;
        v_forms = { let o14 = crate::memory::topics::forms(&[v_word.clone()])?; if rt::truthy(&o14) { o14 } else { rt::set(vec![v_word.clone()])? } };
        if (rt::eq(&v_word, &v_thing) || rt::truthy(&crate::memory::topics::alike(&[v_word.clone(), v_thing.clone()])?)) {
            v_forms = rt::bit_or(&rt::bit_or(&rt::b(B::set, &[v_forms.clone()], &[])?, &rt::b(B::set, &[{ let o15 = crate::memory::topics::forms(&[v_thing.clone()])?; if rt::truthy(&o15) { o15 } else { rt::k(K + 10).clone() } }], &[])?)?, &rt::set(vec![v_thing.clone()])?)?;
        }
        'l17: for x16 in rt::iter(&v_forms)? {
            v_form = x16;
            if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 11 /* \\b */), &rt::b(B::re_escape, &[v_form.clone()], &[])?)?, rt::k(K + 11 /* \\b */))?, v_said.clone()], &[])?) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__named_in: rt::Sig = rt::Sig { name: "_named_in", params: &["reply", "thing", "subject"], positional: 3, vararg: false, kwarg: false };

/// Is this the answer the person has just read? Then the condition added nothing to it.
///
/// "but we go away a lot" after "should i get a cat or a dog" reaches the same comparison the
/// person has just been given, word for word, and a second copy of it framed as "same answer"
/// is worse than the plain acknowledgement the composer would have said. The check is on the
/// opening of the answer, which every entry writes its own way, and it searches the replies
/// rather than matching them exactly, because a repeat is framed with a lead-in in front of the
/// same body.
pub fn _already_on_the_screen(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_said = V::Undef;
    let mut v_opening = V::Undef;
    v_turns = rt::get(&v_memory, rt::k(K + 7 /* turns */))?;
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(V::Bool(false));
    }
    v_said = rt::lower(&self::_flat(&[v_reply.clone()])?)?;
    v_opening = rt::method(rt::k(K + 0 /*   */), "join", &[rt::slice(&rt::split(&v_said)?, &V::None, &V::Int(10), &V::None)?], &[])?;
    if !rt::truthy(&v_opening) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r18 = false;
    'g18: for x19 in rt::iter(&v_turns)? {
    let v_turn = x19;
    if rt::contains(&rt::lower(&self::_flat(&[rt::get(&{ let o21 = v_turn.clone(); if rt::truthy(&o21) { o21 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 12 /* bot */))?])?)?, &v_opening)? { r18 = true; break 'g18; }
    }
r18 }));
}
static SIG__already_on_the_screen: rt::Sig = rt::Sig { name: "_already_on_the_screen", params: &["reply", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the answer weighs the thing in hand against a thing the condition named.
///
/// "im thinking of getting a rescue dog" / "but i already have a cat" is a question about a dog
/// in a house with a cat. The condition names a thing of its own - a cat - and the answer that
/// came back is the cat-or-dog verdict: "Dogs, by a whisker... A cat is the kinder choice if
/// you're out all day." That is an answer to a different question, so this module stands down
/// and lets the chat say what it was going to say. A condition that names nothing ("but i work
/// long hours", "but its busy in term time") is not this, and keeps its carried answer.
pub fn _a_verdict_on_the_other_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_condition = a[1].clone();
    let mut v_thing = a[2].clone();
    let mut v_subject = a[3].clone();
    let mut v_said = V::Undef;
    let mut v_held = V::Undef;
    let mut v_word = V::Undef;
    v_said = rt::lower(&self::_flat(&[v_reply.clone()])?)?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    v_held = V::list({ let mut l22: Vec<V> = Vec::new();
    for x23 in rt::iter(&{ let o24 = crate::memory::topics::keywords(&[v_subject.clone()])?; if rt::truthy(&o24) { o24 } else { rt::k(K + 10).clone() } })? {
    let v_word = x23;
    l22.push(rt::lower(&rt::str(&v_word))?);
    }
l22 });
    'l26: for x25 in rt::iter(&rt::method(&rt::g(n::G_A_NAMED_THING), "findall", &[rt::lower(&self::_flat(&[v_condition.clone()])?)?], &[])?)? {
        v_word = x25;
        if (rt::contains(&rt::g(n::G_NOT_A_THING), &v_word)? || { let mut r27 = false;
        'g27: for x28 in rt::iter(&v_held)? {
        let v_one = x28;
        if rt::truthy(&crate::memory::topics::alike(&[v_word.clone(), v_one.clone()])?) { r27 = true; break 'g27; }
        }
r27 }) {
            continue 'l26;
        }
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 11 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 11 /* \\b */))?, v_said.clone()], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_verdict_on_the_other_thing: rt::Sig = rt::Sig { name: "_a_verdict_on_the_other_thing", params: &["reply", "condition", "thing", "subject"], positional: 4, vararg: false, kwarg: false };

/// True when what the chat is about is something the person is weighing up.
pub fn _a_decision_in_the_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_topic = V::Undef;
    v_said = V::list(vec![]);
    'l31: for x29 in rt::iter(&rt::slice(&{ let o30 = rt::get(&v_memory, rt::k(K + 7 /* turns */))?; if rt::truthy(&o30) { o30 } else { V::list(vec![]) } }, &V::Int(-6), &V::None, &V::None)?)? {
        v_turn = x29;
        if (rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::get(&v_turn, rt::k(K + 13 /* user */))?)) {
            let _ = rt::method(&v_said, "append", &[rt::str(&rt::index(&v_turn, rt::k(K + 13 /* user */))?)], &[])?;
        }
    }
    v_topic = rt::get(&v_memory, rt::k(K + 3 /* topic */))?;
    if (rt::isa(&v_topic, &[B::dict]) && rt::truthy(&rt::get(&v_topic, rt::k(K + 5 /* text */))?)) {
        let _ = rt::method(&v_said, "append", &[rt::str(&rt::index(&v_topic, rt::k(K + 5 /* text */))?)], &[])?;
    }
    return Ok(V::Bool({ let mut r32 = false;
    'g32: for x33 in rt::iter(&v_said)? {
    let v_one = x33;
    if rt::truthy(&rt::method(&rt::g(n::G_DECIDING), "search", &[v_one.clone()], &[])?) { r32 = true; break 'g32; }
    }
r32 }));
}
static SIG__a_decision_in_the_chat: rt::Sig = rt::Sig { name: "_a_decision_in_the_chat", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the whole line is a verdict asked about the chat, not a thing of its own.
pub fn _a_verdict_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_word = V::Undef;
    v_low = rt::method(&rt::lower(&v_clean)?, "strip", &[rt::k(K + 14 /*  .! */).clone()], &[])?;
    if (!rt::truthy(&v_low) || !rt::truthy(&rt::method(&rt::g(n::G_VERDICT), "search", &[v_low.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (!rt::contains(&v_clean, rt::k(K + 15 /* ? */))? && !rt::truthy(&rt::method(&rt::g(n::G_ASKS_A_VERDICT), "match", &[v_low.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    'l35: for x34 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 16 /* [a-z']+ */).clone(), v_low.clone()], &[])?)? {
        v_word = x34;
        if (rt::contains(&rt::g(n::G_VERDICT_FILLER), &v_word)? || rt::truthy(&rt::method(&rt::g(n::G_VERDICT), "search", &[v_word.clone()], &[])?)) {
            continue 'l35;
        }
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__a_verdict_asked: rt::Sig = rt::Sig { name: "_a_verdict_asked", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The verdict on the thing in hand, asked with what the person has since said, or None.
///
/// Only the facts they have added since the thing was named go in front of it ("we both work
/// full time"), because those are what the verdict is about: a chat about a dog and then a fact
/// about working hours is a question about a dog left alone all day. The ask is read as a line
/// of its own, and the answer has to name the thing in hand, so an entry that scored on the
/// words of the fact alone cannot win.
pub fn the_verdict_in_the_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_subject_text = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_since = V::Undef;
    let mut v_reply = V::Undef;
    v_line = self::_flat(&[v_text.clone()])?;
    if (rt::gt(&V::int(rt::len(&rt::split(&v_line)?)?), &V::Int(8))? || !rt::truthy(&self::_a_verdict_asked(&[v_line.clone()])?)) {
        return Ok(V::None);
    }
    'l37: for x36 in rt::iter(&self::_the_things_the_verdict_is_about(&[v_memory.clone(), v_line.clone()])?)? {
        let w38 = x36;
        let u38 = rt::unpack(&w38, 3)?;
        v_subject_text = u38[0].clone();
        v_thing = u38[1].clone();
        v_since = u38[2].clone();
        v_reply = self::_the_verdict_answer(&[v_memory.clone(), v_line.clone(), v_subject_text.clone(), v_thing.clone(), v_since.clone()])?;
        if rt::truthy(&v_reply) {
            return Ok(v_reply.clone());
        }
    }
    return Ok(V::None);
}
static SIG_the_verdict_in_the_chat: rt::Sig = rt::Sig { name: "the_verdict_in_the_chat", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The answer to a verdict about one thing the chat named, or None.
pub fn _the_verdict_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_subject_text = a[2].clone();
    let mut v_thing = a[3].clone();
    let mut v_since = a[4].clone();
    let mut v_asked = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_framed = V::Undef;
    if (!rt::truthy(&v_subject_text) || !rt::truthy(&v_thing)) {
        return Ok(V::None);
    }
    let _ = rt::import_from(crate::modules::ID, "answers")?;
    v_asked = rt::method(rt::k(K + 17 /* ,  */), "join", &[rt::add(&V::list({ let mut l39: Vec<V> = Vec::new();
    for x40 in rt::iter(&v_since)? {
    let v_one = x40;
    if !rt::truthy(&v_one) { continue; }
    l39.push(v_one.clone());
    }
l39 }), &V::list(vec![v_subject_text.clone(), v_line.clone()]))?], &[])?;
    let r41: Result<(), rt::Exc> = 't41: {
        v_reply = rt::tr!('t41, rt::call(&rt::g(crate::modules::answers::n::G_respond), &[v_asked.clone(), rt::tr!('t41, self::_a_fresh_memory(&[v_memory.clone()]))], &[]));
        Ok(())
    };
    if let Err(e41) = r41 {
        {
            return Ok(V::None);
        }
    }
    if (!rt::isa(&v_reply, &[B::str]) || !rt::truthy(&rt::strip(&v_reply)?)) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::_named_in(&[v_reply.clone(), v_thing.clone(), v_subject_text.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_already_on_the_screen(&[v_reply.clone(), v_memory.clone()])?) {
        if !rt::truthy(&self::_the_answer_just_given(&[v_reply.clone(), v_memory.clone()])?) {
            let r42: Result<(), rt::Exc> = 't42: {
                let _ = rt::tr!('t42, rt::import_from(crate::memory::ID, "again"));
                v_framed = rt::tr!('t42, crate::memory::again::already_had(&[v_reply.clone(), v_memory.clone()]));
                Ok(())
            };
            if let Err(e42) = r42 {
                {
                    v_framed = V::None;
                }
            }
            if rt::truthy(&v_framed) {
                return Ok(v_framed.clone());
            }
        }
        return Ok(V::None);
    }
    return Ok(rt::strip(&v_reply)?);
}
static SIG__the_verdict_answer: rt::Sig = rt::Sig { name: "_the_verdict_answer", params: &["memory", "line", "subject_text", "thing", "since"], positional: 5, vararg: false, kwarg: false };

/// True when this reply is the last answer word for word, or the opening of it.
pub fn _the_answer_just_given(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_last = V::Undef;
    v_turns = rt::get(&v_memory, rt::k(K + 7 /* turns */))?;
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns) || !rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict])) {
        return Ok(V::Bool(false));
    }
    v_mine = rt::lower(&self::_flat(&[v_reply.clone()])?)?;
    v_last = rt::lower(&self::_flat(&[rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 12 /* bot */))?])?)?;
    if (!rt::truthy(&v_mine) || !rt::truthy(&v_last)) {
        return Ok(V::Bool(false));
    }
    return Ok({ let o44 = V::Bool(rt::eq(&v_mine, &v_last)); if rt::truthy(&o44) { o44 } else { { let o43 = rt::method(&v_last, "startswith", &[v_mine.clone()], &[])?; if rt::truthy(&o43) { o43 } else { rt::method(&v_mine, "startswith", &[rt::method(rt::k(K + 0 /*   */), "join", &[rt::slice(&rt::split(&v_last)?, &V::None, &V::Int(10), &V::None)?], &[])?], &[])? } } } });
}
static SIG__the_answer_just_given: rt::Sig = rt::Sig { name: "_the_answer_just_given", params: &["reply", "memory"], positional: 2, vararg: false, kwarg: false };

/// The things the chat named that the verdict could be about, newest first.
///
/// The thing is the last one the chat named with a word in front of it - "a dog", "the kitchen" -
/// and a line that names no thing ("we both work full time") is what the verdict is about rather
/// than the thing it is about, so it is carried along in front of it and never becomes one.
///
/// More than one is offered because the newest thing named can be the person's own plan for the
/// chat's subject - "my boiler keeps losing pressure" / "im going to bleed the radiators" /
/// "is that dangerous" - and no entry answers a verdict about a plan: the question is still about
/// the boiler, so the thing named before it is tried in its place.
pub fn _the_things_the_verdict_is_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_order = V::Undef;
    let mut v_other = V::Undef;
    let mut v_words = V::Undef;
    let mut v_found = V::Undef;
    let mut v_index = V::Undef;
    let mut v_one = V::Undef;
    let mut v_thing = V::Undef;
    v_said = rt::method(&rt::lower(&self::_flat(&[v_line.clone()])?)?, "rstrip", &[rt::k(K + 2 /* . */).clone()], &[])?;
    v_order = V::list(vec![]);
    'l46: for x45 in rt::iter(&self::_the_lines_of_the_chat(&[v_memory.clone()])?)? {
        v_other = x45;
        v_words = self::_flat(&[v_other.clone()])?;
        if (!rt::truthy(&v_words) || rt::eq(&rt::method(&rt::lower(&v_words)?, "rstrip", &[rt::k(K + 2 /* . */).clone()], &[])?, &v_said)) {
            continue 'l46;
        }
        if (rt::truthy(&v_order) && rt::eq(&rt::method(&rt::lower(&rt::index(&v_order, &V::Int(-1))?)?, "rstrip", &[rt::k(K + 2 /* . */).clone()], &[])?, &rt::method(&rt::lower(&v_words)?, "rstrip", &[rt::k(K + 2 /* . */).clone()], &[])?)) {
            continue 'l46;
        }
        let _ = rt::method(&v_order, "append", &[v_words.clone()], &[])?;
    }
    v_found = V::list(vec![]);
    'l48: for x47 in rt::iter(&rt::b(B::range, &[rt::sub(&V::int(rt::len(&v_order)?), &V::Int(1))?, V::Int(-1), V::Int(-1)], &[])?)? {
        v_index = x47;
        v_one = rt::index(&v_order, &v_index)?;
        v_thing = self::_the_thing_they_named(&[v_one.clone()])?;
        if rt::truthy(&v_thing) {
            let _ = rt::method(&v_found, "append", &[V::tuple(vec![v_one.clone(), v_thing.clone(), rt::slice(&v_order, &rt::add(&v_index, &V::Int(1))?, &V::None, &V::None)?])], &[])?;
            if rt::ge(&V::int(rt::len(&v_found)?), &rt::g(n::G_THE_MOST_THINGS_A_VERDICT_TRIES))? {
                break 'l48;
            }
        }
    }
    return Ok(v_found.clone());
}
static SIG__the_things_the_verdict_is_about: rt::Sig = rt::Sig { name: "_the_things_the_verdict_is_about", params: &["memory", "line"], positional: 2, vararg: false, kwarg: false };

/// The thing the line names with a word in front of it: "a dog", "my dog", "the kitchen".
///
/// A thing comes with a determiner, and that is what tells the thing a verdict is about from a
/// word that is only part of a figure or a way they live: "i take 1000 units of vitamin d" names
/// no thing this way, and the question about it is the store's, not a verdict on a vitamin.
pub fn _the_thing_they_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_found = V::Undef;
    v_found = V::list({ let mut l49: Vec<V> = Vec::new();
    for x50 in rt::iter(&rt::method(&rt::g(n::G_A_NAMED_THING), "findall", &[rt::lower(&self::_flat(&[v_line.clone()])?)?], &[])?)? {
    let v_word = x50;
    if !(!rt::contains(&rt::g(n::G_NOT_A_THING), &v_word)? && !rt::contains(&rt::g(n::G_NOT_A_THING_AS_A_MEASURE), &v_word)?) { continue; }
    l49.push(v_word.clone());
    }
l49 });
    return Ok(if rt::truthy(&v_found) { rt::index(&v_found, &V::Int(-1))? } else { V::None });
}
static SIG__the_thing_they_named: rt::Sig = rt::Sig { name: "_the_thing_they_named", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// Every line the person said, oldest first.
///
/// The history is the whole chat, including the lines nothing kept a topic for: "we go away a
/// lot" after a question about a cat is answered by the greeting pool, so the topic record never
/// moved, and reading the topics alone lost the fact the verdict is about.
pub fn _the_lines_of_the_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_order = V::Undef;
    let mut v_turns = V::Undef;
    v_order = V::list(vec![]);
    v_turns = rt::get(&v_memory, rt::k(K + 7 /* turns */))?;
    if rt::isa(&v_turns, &[B::list]) {
        let _ = rt::method(&v_order, "extend", &[rt::generator({ let mut l51: Vec<V> = Vec::new();
        for x52 in rt::iter(&v_turns)? {
        let v_turn = x52;
        if !rt::isa(&v_turn, &[B::dict]) { continue; }
        l51.push(rt::get(&{ let o54 = v_turn.clone(); if rt::truthy(&o54) { o54 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 13 /* user */))?);
        }
l51 })], &[])?;
    }
    return Ok(V::list({ let mut l55: Vec<V> = Vec::new();
    for x56 in { let mut l57: Vec<V> = Vec::new();
    for x58 in rt::iter(&v_order)? {
    let v_line = x58;
    l57.push(self::_flat(&[v_line.clone()])?);
    }
l57 }.into_iter() {
    let v_one = x56;
    if !rt::truthy(&v_one) { continue; }
    l55.push(v_one.clone());
    }
l55 }));
}
static SIG__the_lines_of_the_chat: rt::Sig = rt::Sig { name: "_the_lines_of_the_chat", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The answer to the choice with the person's own condition in it, or None.
pub fn the_subject_in_the_condition(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_found = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_subject_text = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_condition = V::Undef;
    let mut v_job_thing = V::Undef;
    let mut v_ask = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_held = V::Undef;
    let mut v_own = V::Undef;
    v_line = self::_flat(&[v_text.clone()])?;
    if (!rt::truthy(&v_line) || rt::truthy(&rt::method(&rt::g(n::G_ASKS), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_found = rt::method(&rt::g(n::G_CONDITION), "match", &[rt::lower(&v_line)?], &[])?;
    v_mine = V::None;
    if !rt::truthy(&v_found) {
        v_mine = rt::method(&rt::g(n::G_MINE), "match", &[rt::lower(&v_line)?], &[])?;
        if (!rt::truthy(&v_mine) || rt::truthy(&rt::method(&rt::g(n::G_A_FIGURE), "search", &[rt::lower(&v_line)?], &[])?)) {
            return Ok(V::None);
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_A_STATE), "match", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_DATE), "search", &[v_line.clone()], &[])?)) {
            return Ok(V::None);
        }
        if rt::truthy(&rt::method(&rt::g(n::G_A_PLAN), "match", &[rt::strip(&rt::slice(&rt::lower(&v_line)?, &rt::method(&v_mine, "end", &[], &[])?, &V::None, &V::None)?)?], &[])?) {
            return Ok(V::None);
        }
        v_found = v_mine.clone();
    }
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::_a_decision_in_the_chat(&[v_memory.clone()])?) {
        return Ok(V::None);
    }
    let w59 = self::_the_thing_in_hand(&[v_text.clone(), v_memory.clone()])?;
    let u59 = rt::unpack(&w59, 2)?;
    v_subject_text = u59[0].clone();
    v_thing = u59[1].clone();
    if !rt::truthy(&v_thing) {
        return Ok(V::None);
    }
    let _ = rt::import_from(crate::modules::ID, "answers")?;
    v_condition = rt::method(&rt::slice(&v_line, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?, "strip", &[rt::k(K + 18 /*  ,.?! */).clone()], &[])?;
    if !rt::truthy(&v_condition) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_JOB), "search", &[v_condition.clone()], &[])?) {
        v_job_thing = crate::memory::repair::_the_thing_the_last_line_named(&[v_condition.clone()])?;
        if (rt::truthy(&v_job_thing) && !rt::eq(&v_job_thing, &self::_flat(&[v_thing.clone()])?)) {
            return Ok(V::None);
        }
    }
    v_ask = rt::rem(rt::k(K + 19 /* %s, %s */), &V::tuple(vec![v_condition.clone(), v_subject_text.clone()]))?;
    let r60: Result<(), rt::Exc> = 't60: {
        v_reply = rt::tr!('t60, rt::call(&rt::g(crate::modules::answers::n::G_respond), &[v_ask.clone(), rt::tr!('t60, self::_a_fresh_memory(&[v_memory.clone()]))], &[]));
        Ok(())
    };
    if let Err(e60) = r60 {
        {
            return Ok(V::None);
        }
    }
    if (!rt::isa(&v_reply, &[B::str]) || !rt::truthy(&rt::strip(&v_reply)?)) {
        return Ok(V::None);
    }
    v_held = rt::b(B::list, &[{ let o61 = crate::memory::topics::keywords(&[v_condition.clone()])?; if rt::truthy(&o61) { o61 } else { rt::k(K + 10).clone() } }], &[])?;
    v_own = self::_the_answer_without_the_condition(&[v_line.clone(), v_memory.clone()])?;
    if (rt::truthy(&v_own) && rt::truthy(&v_held) && { let mut r62 = false;
    'g62: for x63 in rt::iter(&rt::slice(&v_held, &V::Int(-1), &V::None, &V::None)?)? {
    let v_word = x63;
    if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 11 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 11 /* \\b */))?, rt::lower(&v_own)?], &[])?) { r62 = true; break 'g62; }
    }
r62 }) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::_named_in(&[v_reply.clone(), v_thing.clone(), v_subject_text.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_a_verdict_on_the_other_thing(&[v_reply.clone(), v_condition.clone(), v_thing.clone(), v_subject_text.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_already_on_the_screen(&[v_reply.clone(), v_memory.clone()])?) {
        return Ok(V::None);
    }
    return Ok(rt::strip(&v_reply)?);
}
static SIG_the_subject_in_the_condition: rt::Sig = rt::Sig { name: "the_subject_in_the_condition", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The quality the line asks for, as "something cold", or None.
pub fn _the_quality(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_words = V::Undef;
    v_said = rt::lower(&rt::method(&rt::b(B::re_sub, &[rt::k(K + 20 /* \\s+ */).clone(), rt::k(K + 0 /*   */).clone(), v_line.clone()], &[])?, "strip", &[rt::k(K + 21 /*  ,.!? */).clone()], &[])?)?;
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    v_lead = rt::method(&rt::g(n::G_QUALITY_LEAD), "match", &[v_said.clone()], &[])?;
    if rt::truthy(&v_lead) {
        v_said = rt::method(&rt::slice(&v_said, &rt::method(&v_lead, "end", &[], &[])?, &V::None, &V::None)?, "strip", &[rt::k(K + 21 /*  ,.!? */).clone()], &[])?;
    }
    if !rt::truthy(&rt::method(&v_said, "startswith", &[rt::k(K + 22).clone()], &[])?) {
        return Ok(V::None);
    }
    v_words = rt::split(&v_said)?;
    if (rt::lt(&V::int(rt::len(&v_words)?), &V::Int(2))? || rt::gt(&V::int(rt::len(&v_words)?), &V::Int(4))?) {
        return Ok(V::None);
    }
    if { let mut r64 = false;
    'g64: for x65 in rt::iter(&rt::slice(&v_words, &V::Int(1), &V::None, &V::None)?)? {
    let v_word = x65;
    if !rt::contains(&rt::g(n::G_QUALITY_WORDS), &v_word)? { r64 = true; break 'g64; }
    }
r64 } {
        return Ok(V::None);
    }
    return Ok(rt::add(rt::k(K + 23 /* something  */), &rt::method(rt::k(K + 0 /*   */), "join", &[rt::slice(&v_words, &V::Int(1), &V::None, &V::None)?], &[])?)?);
}
static SIG__the_quality: rt::Sig = rt::Sig { name: "_the_quality", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// "pudding" when the chat is about the sweet, "dinner" when it is about the meal, else None.
pub fn _the_course(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_quality = a[1].clone();
    let mut v_lines = V::Undef;
    let mut v_record = V::Undef;
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    v_lines = V::list({ let mut l66: Vec<V> = Vec::new();
    for x67 in rt::iter(&rt::slice(&{ let o68 = rt::get(&v_memory, rt::k(K + 7 /* turns */))?; if rt::truthy(&o68) { o68 } else { V::list(vec![]) } }, &V::Int(-4), &V::None, &V::None)?)? {
    let v_turn = x67;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l66.push(rt::str(&{ let o69 = rt::get(&v_turn, rt::k(K + 13 /* user */))?; if rt::truthy(&o69) { o69 } else { rt::k(K + 1 /*  */).clone() } }));
    }
l66 });
    v_record = rt::get(&v_memory, rt::k(K + 3 /* topic */))?;
    if rt::isa(&v_record, &[B::dict]) {
        let _ = rt::method(&v_lines, "append", &[rt::str(&{ let o70 = rt::get(&v_record, rt::k(K + 5 /* text */))?; if rt::truthy(&o70) { o70 } else { rt::k(K + 1 /*  */).clone() } })], &[])?;
    }
    if (!rt::truthy(&v_lines) || !{ let mut r71 = false;
    'g71: for x72 in rt::iter(&v_lines)? {
    let v_line = x72;
    if rt::truthy(&rt::strip(&v_line)?) { r71 = true; break 'g71; }
    }
r71 }) {
        return Ok(V::None);
    }
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[v_lines.clone()], &[])?;
    v_words = rt::b(B::set, &[rt::split(&rt::str(&{ let o73 = v_quality.clone(); if rt::truthy(&o73) { o73 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    if (rt::truthy(&rt::method(&rt::g(n::G_A_PUDDING), "search", &[v_said.clone()], &[])?) && !rt::meets(&v_words, &rt::g(n::G_NOT_A_PUDDING))?) {
        return Ok(rt::k(K + 24 /* pudding */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_MEAL), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::k(K + 25 /* dinner */).clone());
    }
    return Ok(V::None);
}
static SIG__the_course: rt::Sig = rt::Sig { name: "_the_course", params: &["memory", "quality"], positional: 2, vararg: false, kwarg: false };

pub fn _is_a_hedge(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let _ = rt::import_from(crate::compose::ID, "fallback")?;
    let r74: Result<(), rt::Exc> = 't74: {
        return Ok(V::Bool(rt::truthy(&rt::tr!('t74, rt::call(&rt::g(crate::compose::fallback::n::G_is_a_hedge), &[v_reply.clone()], &[])))));
        Ok(())
    };
    if let Err(e74) = r74 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__is_a_hedge: rt::Sig = rt::Sig { name: "_is_a_hedge", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// The dish that answers the quality the person asked for, or None.
pub fn the_quality_in_the_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_quality = V::Undef;
    let mut v_course = V::Undef;
    let mut v_probe = V::Undef;
    let mut v_direct = V::Undef;
    let mut v_ask = V::Undef;
    let mut v_reply = V::Undef;
    v_line = self::_flat(&[v_text.clone()])?;
    if !rt::truthy(&v_line) {
        return Ok(V::None);
    }
    v_quality = self::_the_quality(&[v_line.clone()])?;
    if !rt::truthy(&v_quality) {
        return Ok(V::None);
    }
    v_course = self::_the_course(&[v_memory.clone(), v_quality.clone()])?;
    if !rt::truthy(&v_course) {
        return Ok(V::None);
    }
    let _ = rt::import_from(crate::modules::ID, "answers")?;
    v_probe = rt::b(B::dict, &[v_memory.clone()], &[])?;
    let r75: Result<(), rt::Exc> = 't75: {
        v_direct = rt::tr!('t75, rt::call(&rt::g(crate::modules::answers::n::G_respond), &[v_line.clone(), v_probe.clone()], &[]));
        Ok(())
    };
    if let Err(e75) = r75 {
        {
            v_direct = V::None;
        }
    }
    if (rt::truthy(&v_direct) && !rt::truthy(&self::_is_a_hedge(&[v_direct.clone()])?)) {
        return Ok(V::None);
    }
    v_ask = rt::rem(rt::k(K + 26 /* %s for %s */), &V::tuple(vec![v_quality.clone(), v_course.clone()]))?;
    let r76: Result<(), rt::Exc> = 't76: {
        v_reply = rt::tr!('t76, rt::call(&rt::g(crate::modules::answers::n::G_respond), &[v_ask.clone(), rt::tr!('t76, self::_a_fresh_memory(&[v_memory.clone()]))], &[]));
        Ok(())
    };
    if let Err(e76) = r76 {
        {
            return Ok(V::None);
        }
    }
    if (!rt::isa(&v_reply, &[B::str]) || !rt::truthy(&rt::strip(&v_reply)?)) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_is_a_hedge(&[v_reply.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_already_on_the_screen(&[v_reply.clone(), v_memory.clone()])?) {
        return Ok(V::None);
    }
    return Ok(rt::strip(&v_reply)?);
}
static SIG_the_quality_in_the_chat: rt::Sig = rt::Sig { name: "the_quality_in_the_chat", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The last line of the person's own that asked for something, near enough to still be on.
pub fn _the_last_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_lines = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_words = V::Undef;
    'l78: for x77 in rt::iter(&rt::b(B::reversed, &[v_lines.clone()], &[])?)? {
        v_line = x77;
        v_words = rt::strip(&self::_flat(&[v_line.clone()])?)?;
        if (!rt::truthy(&v_words) || rt::eq(&rt::method(&rt::lower(&v_words)?, "rstrip", &[rt::k(K + 2 /* . */).clone()], &[])?, &v_said)) {
            continue 'l78;
        }
        if rt::gt(&V::int(rt::len(&rt::split(&v_words)?)?), &V::Int(14))? {
            return Ok(V::None);
        }
        return Ok(v_words.clone());
    }
    return Ok(V::None);
}
static SIG__the_last_ask: rt::Sig = rt::Sig { name: "_the_last_ask", params: &["lines", "said"], positional: 2, vararg: false, kwarg: false };

/// True when the answer carries the thing that was ruled out, by its name or as a food.
pub fn _speaks_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_things = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_forms = V::Undef;
    let mut v_food = V::Undef;
    let mut v_form = V::Undef;
    v_said = rt::lower(&self::_flat(&[v_reply.clone()])?)?;
    'l80: for x79 in rt::iter(&v_things)? {
        v_thing = x79;
        v_forms = rt::bit_or(&rt::set(vec![v_thing.clone()])?, &rt::b(B::set, &[{ let o81 = crate::memory::topics::forms(&[v_thing.clone()])?; if rt::truthy(&o81) { o81 } else { rt::k(K + 10).clone() } }], &[])?)?;
        'l83: for x82 in rt::iter(&rt::method(&rt::g(n::G_FREE_FROM_FOODS), "get", &[rt::lower(&v_thing)?, rt::k(K + 10).clone()], &[])?)? {
            v_food = x82;
            let z84 = rt::bit_or(&rt::set(vec![v_food.clone()])?, &rt::b(B::set, &[{ let o85 = crate::memory::topics::forms(&[v_food.clone()])?; if rt::truthy(&o85) { o85 } else { rt::k(K + 10).clone() } }], &[])?)?;
            rt::ior(&mut v_forms, &z84)?;
        }
        'l87: for x86 in rt::iter(&v_forms)? {
            v_form = x86;
            if (rt::truthy(&v_form) && rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 11 /* \\b */), &rt::b(B::re_escape, &[v_form.clone()], &[])?)?, rt::k(K + 11 /* \\b */))?, v_said.clone()], &[])?)) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__speaks_of: rt::Sig = rt::Sig { name: "_speaks_of", params: &["reply", "things"], positional: 2, vararg: false, kwarg: false };

pub fn _a_free_from(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_things = a[0].clone();
    return Ok(V::Bool({ let mut r88 = true;
    'g88: for x89 in rt::iter(&v_things)? {
    let v_word = x89;
    if !{ let mut r90 = false;
    'g90: for x91 in rt::iter(&rt::g(n::G_FREE_FROM))? {
    let v_known = x91;
    if rt::truthy(&crate::memory::topics::alike(&[v_word.clone(), v_known.clone()])?) { r90 = true; break 'g90; }
    }
r90 } { r88 = false; break 'g88; }
    }
r88 }));
}
static SIG__a_free_from: rt::Sig = rt::Sig { name: "_a_free_from", params: &["things"], positional: 1, vararg: false, kwarg: false };

/// Does the answer name the thing the ask was about? Then the ask was answered, not another.
pub fn _the_subject_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_base = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_word = V::Undef;
    let mut v_form = V::Undef;
    v_said = rt::lower(&self::_flat(&[v_reply.clone()])?)?;
    'l93: for x92 in rt::iter(&crate::memory::topics::keywords(&[v_base.clone()])?)? {
        v_word = x92;
        if rt::contains(&rt::g(n::G_CARRY_STOP), &v_word)? {
            continue 'l93;
        }
        'l96: for x94 in rt::iter(&rt::bit_or(&rt::set(vec![v_word.clone()])?, &rt::b(B::set, &[{ let o95 = crate::memory::topics::forms(&[v_word.clone()])?; if rt::truthy(&o95) { o95 } else { rt::k(K + 10).clone() } }], &[])?)?)? {
            v_form = x94;
            if (rt::truthy(&v_form) && rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 11 /* \\b */), &rt::b(B::re_escape, &[v_form.clone()], &[])?)?, rt::k(K + 11 /* \\b */))?, v_said.clone()], &[])?)) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__the_subject_named: rt::Sig = rt::Sig { name: "_the_subject_named", params: &["reply", "base"], positional: 2, vararg: false, kwarg: false };

/// The dish or list the person still wants, with what they ruled out, or None.
pub fn the_limit_in_the_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_read = V::Undef;
    let mut v_things = V::Undef;
    let mut v_lines = V::Undef;
    let mut v_base = V::Undef;
    let mut v_asks = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_ask = V::Undef;
    let mut v_reply = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    v_said = rt::strip(&self::_flat(&[v_text.clone()])?)?;
    v_read = rt::get(&v_memory, rt::k(K + 27 /* understood */))?;
    if (!rt::isa(&v_read, &[B::dict]) || !rt::truthy(&rt::get(&v_read, rt::k(K + 28 /* constraint */))?)) {
        return Ok(V::None);
    }
    v_things = V::list({ let mut l97: Vec<V> = Vec::new();
    for x98 in rt::iter(&{ let o99 = rt::get(&v_read, rt::k(K + 29 /* excludes */))?; if rt::truthy(&o99) { o99 } else { V::list(vec![]) } })? {
    let v_thing = x98;
    if !rt::truthy(&rt::strip(&rt::str(&v_thing))?) { continue; }
    l97.push(rt::strip(&rt::str(&v_thing))?);
    }
l97 });
    if (!rt::truthy(&v_things) || rt::gt(&V::int(rt::len(&rt::split(&v_said)?)?), &V::Int(5))? || !rt::truthy(&self::_a_free_from(&[v_things.clone()])?)) {
        return Ok(V::None);
    }
    v_lines = V::list({ let mut l100: Vec<V> = Vec::new();
    for x101 in rt::iter(&rt::slice(&{ let o102 = rt::get(&v_memory, rt::k(K + 7 /* turns */))?; if rt::truthy(&o102) { o102 } else { V::list(vec![]) } }, &V::Int(-3), &V::None, &V::None)?)? {
    let v_turn = x101;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l100.push(rt::str(&{ let o103 = rt::get(&v_turn, rt::k(K + 13 /* user */))?; if rt::truthy(&o103) { o103 } else { rt::k(K + 1 /*  */).clone() } }));
    }
l100 });
    v_base = self::_the_last_ask(&[v_lines.clone(), rt::lower(&v_said)?])?;
    if !rt::truthy(&v_base) {
        return Ok(V::None);
    }
    let _ = rt::import_from(crate::modules::ID, "answers")?;
    v_asks = V::list(vec![rt::rem(rt::k(K + 30 /* %s, no %s */), &V::tuple(vec![v_base.clone(), rt::method(rt::k(K + 31 /*  or  */), "join", &[v_things.clone()], &[])?]))?]);
    v_subject = V::list({ let mut l104: Vec<V> = Vec::new();
    for x105 in rt::iter(&crate::memory::topics::keywords(&[v_base.clone()])?)? {
    let v_word = x105;
    if !!rt::contains(&rt::g(n::G_CARRY_STOP), &v_word)? { continue; }
    l104.push(v_word.clone());
    }
l104 });
    if rt::truthy(&v_subject) {
        let _ = rt::method(&v_asks, "append", &[rt::rem(rt::k(K + 32 /* what can i cook with %s, no %s */), &V::tuple(vec![rt::method(rt::k(K + 0 /*   */), "join", &[rt::slice(&v_subject, &V::None, &V::Int(2), &V::None)?], &[])?, rt::method(rt::k(K + 31 /*  or  */), "join", &[v_things.clone()], &[])?]))?], &[])?;
    }
    'l107: for x106 in rt::iter(&v_asks)? {
        v_ask = x106;
        let r108: Result<(), rt::Exc> = 't108: {
            v_reply = rt::tr!('t108, rt::call(&rt::g(crate::modules::answers::n::G_respond), &[v_ask.clone(), rt::tr!('t108, self::_a_fresh_memory(&[v_memory.clone()]))], &[]));
            Ok(())
        };
        if let Err(e108) = r108 {
            {
                continue 'l107;
            }
        }
        if (!rt::isa(&v_reply, &[B::str]) || !rt::truthy(&rt::strip(&v_reply)?)) {
            continue 'l107;
        }
        if (rt::truthy(&self::_is_a_hedge(&[v_reply.clone()])?) || rt::truthy(&self::_already_on_the_screen(&[v_reply.clone(), v_memory.clone()])?)) {
            continue 'l107;
        }
        if rt::truthy(&self::_speaks_of(&[v_reply.clone(), v_things.clone()])?) {
            if !rt::truthy(&self::_cooks_around_it(&[v_reply.clone()])?) {
                continue 'l107;
            }
        } else {
            if !rt::truthy(&self::_the_subject_named(&[v_reply.clone(), v_base.clone()])?) {
                continue 'l107;
            }
        }
        return Ok(rt::strip(&v_reply)?);
    }
    return Ok(V::None);
}
static SIG_the_limit_in_the_chat: rt::Sig = rt::Sig { name: "the_limit_in_the_chat", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the answer names the thing ruled out in order to say what goes in its place.
pub fn _cooks_around_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_COOKS_AROUND_IT), "search", &[rt::lower(&self::_flat(&[v_reply.clone()])?)?], &[])?)));
}
static SIG__cooks_around_it: rt::Sig = rt::Sig { name: "_cooks_around_it", params: &["reply"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_a_repair, rt::import_from(crate::memory::ID, "repair")?);
    rt::gset(n::G_topics, rt::import_from(crate::memory::ID, "topics")?);
    rt::gset(n::G_CONDITION, rt::pattern(rt::k(K + 33), &V::Int(0))?);
    rt::gset(n::G_MINE, rt::pattern(rt::k(K + 34), &V::Int(0))?);
    rt::gset(n::G_A_PLAN, rt::pattern(rt::k(K + 35), &V::Int(0))?);
    rt::gset(n::G_A_JOB, rt::pattern(rt::k(K + 36), &V::Int(0))?);
    rt::gset(n::G_DECIDING, rt::pattern(rt::k(K + 37), &V::Int(2))?);
    rt::gset(n::G_A_STATE, rt::pattern(rt::k(K + 38), &V::Int(2))?);
    rt::gset(n::G_A_DATE, rt::pattern(rt::k(K + 39), &V::Int(2))?);
    rt::gset(n::G_A_FIGURE, rt::pattern(rt::k(K + 40), &V::Int(0))?);
    rt::gset(n::G_ASKS, rt::pattern(rt::k(K + 41), &V::Int(0))?);
    rt::gset(n::G__flat, rt::def(&SIG__flat, vec![], self::_flat));
    rt::gset(n::G__the_thing_in_hand, rt::def(&SIG__the_thing_in_hand, vec![], self::_the_thing_in_hand));
    rt::gset(n::G__a_fresh_memory, rt::def(&SIG__a_fresh_memory, vec![], self::_a_fresh_memory));
    rt::gset(n::G__the_answer_without_the_condition, rt::def(&SIG__the_answer_without_the_condition, vec![], self::_the_answer_without_the_condition));
    rt::gset(n::G__named_in, rt::def(&SIG__named_in, vec![], self::_named_in));
    rt::gset(n::G__already_on_the_screen, rt::def(&SIG__already_on_the_screen, vec![], self::_already_on_the_screen));
    rt::gset(n::G_NOT_A_THING, rt::b(B::frozenset, &[rt::k(K + 42).clone()], &[])?);
    rt::gset(n::G_A_NAMED_THING, rt::pattern(rt::k(K + 43), &V::Int(0))?);
    rt::gset(n::G_THE_MOST_THINGS_A_VERDICT_TRIES, V::Int(2));
    rt::gset(n::G__a_verdict_on_the_other_thing, rt::def(&SIG__a_verdict_on_the_other_thing, vec![], self::_a_verdict_on_the_other_thing));
    rt::gset(n::G__a_decision_in_the_chat, rt::def(&SIG__a_decision_in_the_chat, vec![], self::_a_decision_in_the_chat));
    rt::gset(n::G_VERDICT, rt::pattern(&rt::method(rt::k(K + 44), "replace", &[rt::k(K + 45 /* \n */).clone(), rt::k(K + 1 /*  */).clone()], &[])?, &V::Int(2))?);
    rt::gset(n::G_VERDICT_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 46))?], &[])?);
    rt::gset(n::G_ASKS_A_VERDICT, rt::pattern(rt::k(K + 47), &V::Int(2))?);
    rt::gset(n::G__a_verdict_asked, rt::def(&SIG__a_verdict_asked, vec![], self::_a_verdict_asked));
    rt::gset(n::G_the_verdict_in_the_chat, rt::def(&SIG_the_verdict_in_the_chat, vec![], self::the_verdict_in_the_chat));
    rt::gset(n::G__the_verdict_answer, rt::def(&SIG__the_verdict_answer, vec![], self::_the_verdict_answer));
    rt::gset(n::G__the_answer_just_given, rt::def(&SIG__the_answer_just_given, vec![], self::_the_answer_just_given));
    rt::gset(n::G__the_things_the_verdict_is_about, rt::def(&SIG__the_things_the_verdict_is_about, vec![], self::_the_things_the_verdict_is_about));
    rt::gset(n::G__the_thing_they_named, rt::def(&SIG__the_thing_they_named, vec![], self::_the_thing_they_named));
    rt::gset(n::G_NOT_A_THING_AS_A_MEASURE, rt::b(B::frozenset, &[rt::k(K + 48).clone()], &[])?);
    rt::gset(n::G__the_lines_of_the_chat, rt::def(&SIG__the_lines_of_the_chat, vec![], self::_the_lines_of_the_chat));
    rt::gset(n::G_the_subject_in_the_condition, rt::def(&SIG_the_subject_in_the_condition, vec![], self::the_subject_in_the_condition));
    rt::gset(n::G_QUALITY_LEAD, rt::pattern(rt::k(K + 49), &V::Int(2))?);
    rt::gset(n::G_QUALITY_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 50))?], &[])?);
    rt::gset(n::G_A_PUDDING, rt::pattern(rt::k(K + 51), &V::Int(2))?);
    rt::gset(n::G_A_MEAL, rt::pattern(rt::k(K + 52), &V::Int(2))?);
    rt::gset(n::G__the_quality, rt::def(&SIG__the_quality, vec![], self::_the_quality));
    rt::gset(n::G_NOT_A_PUDDING, rt::b(B::frozenset, &[rt::split(rt::k(K + 53 /* spicy savoury salty meaty fishy hearty filling substantial  */))?], &[])?);
    rt::gset(n::G__the_course, rt::def(&SIG__the_course, vec![V::Undef, rt::k(K + 1 /*  */).clone()], self::_the_course));
    rt::gset(n::G__is_a_hedge, rt::def(&SIG__is_a_hedge, vec![], self::_is_a_hedge));
    rt::gset(n::G_the_quality_in_the_chat, rt::def(&SIG_the_quality_in_the_chat, vec![], self::the_quality_in_the_chat));
    rt::gset(n::G__the_last_ask, rt::def(&SIG__the_last_ask, vec![], self::_the_last_ask));
    rt::gset(n::G_FREE_FROM_FOODS, rt::k(K + 54).clone());
    rt::gset(n::G__speaks_of, rt::def(&SIG__speaks_of, vec![], self::_speaks_of));
    rt::gset(n::G_FREE_FROM, rt::b(B::frozenset, &[rt::split(rt::k(K + 55))?], &[])?);
    rt::gset(n::G__a_free_from, rt::def(&SIG__a_free_from, vec![], self::_a_free_from));
    rt::gset(n::G_CARRY_STOP, rt::b(B::frozenset, &[rt::split(rt::k(K + 56))?], &[])?);
    rt::gset(n::G__the_subject_named, rt::def(&SIG__the_subject_named, vec![], self::_the_subject_named));
    rt::gset(n::G_the_limit_in_the_chat, rt::def(&SIG_the_limit_in_the_chat, vec![], self::the_limit_in_the_chat));
    rt::gset(n::G_COOKS_AROUND_IT, rt::pattern(rt::k(K + 57), &V::Int(0))?);
    rt::gset(n::G__cooks_around_it, rt::def(&SIG__cooks_around_it, vec![], self::_cooks_around_it));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
