//! Generated from `bot/modules/a_return_brings_back_the_advice.py` by tools/py2rs.py.
//!
//! A return to a subject brings back what was said about it, not a question about where we were.
//!
//! A person can leave a subject for a turn or two and come back to it by its name alone:
//!
//!     my boiler is making a noise
//!     how much is a new one
//!     i rent so who pays
//!     back to the noise          -> "OK, back to the noise. Where were we?"
//!
//! The bot had the subject, what the person said about it and what it had answered, and it handed the
//! question back. A friend asked to go back to the boiler says what they said about it the first time:
//! "Back to the noise: banging or rumbling when the heating starts is usually air or a pump set too
//! fast, so bleed the radiators and check the pressure is 1 to 1.5 bar."
//!
//! Nothing new is read here. The store's own reading (`bot/memory/topics.py`) has already noted that
//! this line goes back to an earlier topic (`memory["returned"]`), and it has already moved the answer
//! that belongs to that topic to the top of the kept answers. This module adds the one thing the
//! store's pool of return lines does not have - the substance - and passes on every return with an ask
//! of its own ("back to the laptop, is it worth servicing?"), because the module for the thing named
//! answers those with the question in front of it.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 422;
const K: u32 = 66228;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 32356;
    pub const G_topics: u32 = 32357;
    pub const G_PRIORITY: u32 = 32358;
    pub const G_LEADS: u32 = 32359;
    pub const G_A_RECEIPT: u32 = 32360;
    pub const G_SUBSTANCE: u32 = 32361;
    pub const G_SENTENCE: u32 = 32362;
    pub const G__the_advice: u32 = 32363;
    pub const G__the_answers_for: u32 = 32364;
    pub const G__the_turn_answers_for: u32 = 32365;
    pub const G__said_recently: u32 = 32366;
    pub const G__has_substance: u32 = 32367;
    pub const G__the_return_advice: u32 = 32368;
    pub const G_respond: u32 = 32369;
    pub const G_CLAIMS_INSTEAD: u32 = 32370;
}


/// The sentence of the earlier answer that carries the advice, or "" when it has none.
pub fn _the_advice(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_kept = V::Undef;
    v_text = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o1 = v_answer.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&v_text) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_parts = V::list({ let mut l2: Vec<V> = Vec::new();
    for x3 in rt::iter(&rt::method(&rt::g(n::G_SENTENCE), "split", &[v_text.clone()], &[])?)? {
    let v_part = x3;
    if !rt::truthy(&rt::strip(&v_part)?) { continue; }
    l2.push(rt::strip(&v_part)?);
    }
l2 });
    if !rt::truthy(&v_parts) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_kept = rt::slice(&v_parts, &V::None, &V::Int(1), &V::None)?;
    if (rt::lt(&V::int(rt::len(&rt::split(&rt::index(&v_parts, &V::Int(0))?)?)?), &V::Int(5))? && rt::gt(&V::int(rt::len(&v_parts)?), &V::Int(1))?) {
        v_kept = rt::slice(&v_parts, &V::None, &V::Int(2), &V::None)?;
    }
    return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[v_kept.clone()], &[])?);
}
static SIG__the_advice: rt::Sig = rt::Sig { name: "_the_advice", params: &["answer"], positional: 1, vararg: false, kwarg: false };

/// The answers this chat gave for that subject, each one really said, oldest first.
///
/// A return goes back to the subject as it was first raised, and the answers that came after it
/// were about the questions that followed ("what should i say", "how much is a new one"). The
/// first answer for the subject is the one that says what the chat knows about it, and it is the
/// one a person who says "back to the noise" wants again. Only the answers that fit the subject
/// best are kept, and where two fit as well as each other the older one wins: a later answer is
/// about the question that followed ("what about a turkey") and it shares the word "roast".
///
/// Every record is checked against the turns, because the arbiter may have chosen another
/// module's reply and quoting an answer the person never saw would be inventing one.
pub fn _the_answers_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_topic_text = a[1].clone();
    let mut v_kept = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_wanted = V::Undef;
    let mut v_best_score = V::Undef;
    let mut v_found = V::Undef;
    let mut v_record = V::Undef;
    let mut v_text = V::Undef;
    let mut v_opening = V::Undef;
    let mut v_forms = V::Undef;
    let mut v_score = V::Undef;
    v_kept = rt::get(&v_memory, rt::k(K + 2 /* entry_answers */))?;
    if (!rt::isa(&v_kept, &[B::list]) || !rt::truthy(&v_kept)) {
        v_kept = V::list(vec![rt::get(&v_memory, rt::k(K + 3 /* entry_answer */))?]);
    }
    v_turns = rt::get(&v_memory, rt::k(K + 4 /* turns */))?;
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(V::list(vec![]));
    }
    v_wanted = V::set({ let mut t4 = rt::Set::default();
    for x5 in rt::iter(&crate::memory::topics::keywords(&[v_topic_text.clone()])?)? {
    let v_word = x5;
    for x6 in rt::iter(&V::tuple(vec![v_word.clone(), crate::memory::topics::stem(&[v_word.clone()])?]))? {
    let v_form = x6;
    let y4 = v_form.clone();
    rt::set_put(&mut t4, y4)?;
    }
    }
t4 });
    let z7 = rt::g(crate::memory::topics::n::G_STOPWORDS);
    rt::isub(&mut v_wanted, &z7)?;
    if !rt::truthy(&v_wanted) {
        return Ok(V::list(vec![]));
    }
    v_best_score = V::Int(0);
    v_found = V::list(vec![]);
    'l9: for x8 in rt::iter(&v_kept)? {
        v_record = x8;
        if !rt::isa(&v_record, &[B::dict]) {
            continue 'l9;
        }
        v_text = rt::strip(&rt::str(&{ let o10 = rt::get(&v_record, rt::k(K + 5 /* text */))?; if rt::truthy(&o10) { o10 } else { rt::k(K + 1 /*  */).clone() } }))?;
        if !rt::truthy(&v_text) {
            continue 'l9;
        }
        v_opening = rt::method(rt::k(K + 0 /*   */), "join", &[rt::slice(&rt::split(&rt::lower(&v_text)?)?, &V::None, &V::Int(8), &V::None)?], &[])?;
        if !{ let mut r11 = false;
        'g11: for x12 in rt::iter(&rt::slice(&v_turns, &rt::neg(&rt::g(crate::memory::topics::n::G_ANSWER_KEPT))?, &V::None, &V::None)?)? {
        let v_turn = x12;
        if (rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::method(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o13 = rt::get(&v_turn, rt::k(K + 6 /* bot */))?; if rt::truthy(&o13) { o13 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?, "startswith", &[v_opening.clone()], &[])?)) { r11 = true; break 'g11; }
        }
r11 } {
            continue 'l9;
        }
        v_forms = V::set({ let mut t14 = rt::Set::default();
        for x15 in rt::iter(&rt::b(B::set, &[{ let o16 = rt::get(&v_record, rt::k(K + 8 /* keys */))?; if rt::truthy(&o16) { o16 } else { rt::k(K + 7).clone() } }], &[])?)? {
        let v_key = x15;
        for x17 in rt::iter(&V::tuple(vec![v_key.clone(), crate::memory::topics::stem(&[v_key.clone()])?]))? {
        let v_form = x17;
        let y14 = v_form.clone();
        rt::set_put(&mut t14, y14)?;
        }
        }
t14 });
        v_score = V::int(rt::len(&rt::bit_and(&v_wanted, &rt::sub(&v_forms, &rt::g(crate::memory::topics::n::G_STOPWORDS))?)?)?);
        if rt::gt(&v_score, &v_best_score)? {
            let p18_0 = v_score.clone();
            let p18_1 = V::list(vec![v_text.clone()]);
            v_best_score = p18_0;
            v_found = p18_1;
        } else {
            if (rt::truthy(&v_score) && rt::eq(&v_score, &v_best_score)) {
                let _ = rt::method(&v_found, "append", &[v_text.clone()], &[])?;
            }
        }
    }
    return Ok(v_found.clone());
}
static SIG__the_answers_for: rt::Sig = rt::Sig { name: "_the_answers_for", params: &["memory", "topic_text"], positional: 2, vararg: false, kwarg: false };

/// The answers the chat gave on the turns about that subject, oldest first.
///
/// The kept answers are the entries' own replies and only the last few are held, so the answer to
/// the first turn about a subject can be gone by the time the person comes back to it: "my boss
/// wants a meeting" is followed by "i hate meetings" (small talk, not an entry) and "what should i
/// say", and the kept list holds only the last of the three. The transcript still has the turn the
/// subject was raised on, and its answer is what the chat said about it.
pub fn _the_turn_answers_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_topic_text = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_wanted = V::Undef;
    let mut v_best_score = V::Undef;
    let mut v_found = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_score = V::Undef;
    v_turns = rt::get(&v_memory, rt::k(K + 4 /* turns */))?;
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(V::list(vec![]));
    }
    v_wanted = V::set({ let mut t19 = rt::Set::default();
    for x20 in rt::iter(&crate::memory::topics::keywords(&[v_topic_text.clone()])?)? {
    let v_word = x20;
    for x21 in rt::iter(&V::tuple(vec![v_word.clone(), crate::memory::topics::stem(&[v_word.clone()])?]))? {
    let v_form = x21;
    let y19 = v_form.clone();
    rt::set_put(&mut t19, y19)?;
    }
    }
t19 });
    let z22 = rt::g(crate::memory::topics::n::G_STOPWORDS);
    rt::isub(&mut v_wanted, &z22)?;
    if !rt::truthy(&v_wanted) {
        return Ok(V::list(vec![]));
    }
    v_best_score = V::Int(0);
    v_found = V::list(vec![]);
    'l24: for x23 in rt::iter(&v_turns)? {
        v_turn = x23;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l24;
        }
        v_said = rt::str(&{ let o25 = rt::get(&v_turn, rt::k(K + 9 /* user */))?; if rt::truthy(&o25) { o25 } else { rt::k(K + 1 /*  */).clone() } });
        v_reply = rt::strip(&rt::str(&{ let o26 = rt::get(&v_turn, rt::k(K + 6 /* bot */))?; if rt::truthy(&o26) { o26 } else { rt::k(K + 1 /*  */).clone() } }))?;
        if (!rt::truthy(&v_said) || !rt::truthy(&v_reply)) {
            continue 'l24;
        }
        v_score = V::int(rt::len(&rt::bit_and(&v_wanted, &V::set({ let mut t27 = rt::Set::default();
        for x28 in rt::iter(&crate::memory::topics::keywords(&[v_said.clone()])?)? {
        let v_word = x28;
        for x29 in rt::iter(&V::tuple(vec![v_word.clone(), crate::memory::topics::stem(&[v_word.clone()])?]))? {
        let v_form = x29;
        let y27 = v_form.clone();
        rt::set_put(&mut t27, y27)?;
        }
        }
t27 }))?)?);
        if rt::gt(&v_score, &v_best_score)? {
            let p30_0 = v_score.clone();
            let p30_1 = V::list(vec![v_reply.clone()]);
            v_best_score = p30_0;
            v_found = p30_1;
        } else {
            if (rt::truthy(&v_score) && rt::eq(&v_score, &v_best_score)) {
                let _ = rt::method(&v_found, "append", &[v_reply.clone()], &[])?;
            }
        }
    }
    return Ok(v_found.clone());
}
static SIG__the_turn_answers_for: rt::Sig = rt::Sig { name: "_the_turn_answers_for", params: &["memory", "topic_text"], positional: 2, vararg: false, kwarg: false };

/// True when the chat has just said this, so bringing it back would be the same answer twice.
///
/// A return to a subject whose advice was the last thing said ("my boss wants a meeting" ... "what
/// should i say") has nothing new in it, and the arbiter passes over a reply that only says the
/// last turn again. Two turns back is enough: the answer to the turn the subject was raised on is
/// the source of the advice itself, and it is not a repeat to say it again later.
pub fn _said_recently(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_advice = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_opening = V::Undef;
    let mut v_turns = V::Undef;
    v_opening = rt::method(rt::k(K + 0 /*   */), "join", &[rt::slice(&rt::split(&rt::lower(&v_advice)?)?, &V::None, &V::Int(6), &V::None)?], &[])?;
    if !rt::truthy(&v_opening) {
        return Ok(V::Bool(false));
    }
    v_turns = rt::get(&v_memory, rt::k(K + 4 /* turns */))?;
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r31 = false;
    'g31: for x32 in rt::iter(&rt::slice(&v_turns, &V::Int(-2), &V::None, &V::None)?)? {
    let v_turn = x32;
    if (rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::method(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o33 = rt::get(&v_turn, rt::k(K + 6 /* bot */))?; if rt::truthy(&o33) { o33 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?, "startswith", &[v_opening.clone()], &[])?)) { r31 = true; break 'g31; }
    }
r31 }));
}
static SIG__said_recently: rt::Sig = rt::Sig { name: "_said_recently", params: &["advice", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when this is advice and not a receipt, a question or a shrug.
pub fn _has_substance(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_advice = a[0].clone();
    if rt::lt(&V::int(rt::len(&rt::split(&v_advice)?)?), &rt::g(n::G_SUBSTANCE))? {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_RECEIPT), "match", &[v_advice.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::method(&v_advice, "rstrip", &[], &[])?, "endswith", &[rt::k(K + 10 /* ? */).clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__has_substance: rt::Sig = rt::Sig { name: "_has_substance", params: &["advice"], positional: 1, vararg: false, kwarg: false };

/// The thing the person went back to and the advice we gave about it, or ("", "").
pub fn _the_return_advice(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_record = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_topic_text = V::Undef;
    let mut v_advice = V::Undef;
    let mut v_answers = V::Undef;
    let mut v_answer = V::Undef;
    let mut v_short = V::Undef;
    let r34: Result<(), rt::Exc> = 't34: {
        v_record = rt::tr!('t34, crate::memory::topics::resumed(&[v_memory.clone()]));
        if (!rt::isa(&v_record, &[B::dict]) || rt::truthy(&rt::tr!('t34, rt::get(&v_record, rt::k(K + 11 /* asks */))))) {
            return Ok(rt::k(K + 12).clone());
        }
        v_thing = rt::tr!('t34, rt::method(rt::k(K + 0 /*   */), "join", &[rt::tr!('t34, rt::split(&rt::str(&{ let o35 = rt::tr!('t34, rt::get(&v_record, rt::k(K + 13 /* asked */))); if rt::truthy(&o35) { o35 } else { rt::k(K + 1 /*  */).clone() } })))], &[]));
        if !rt::truthy(&v_thing) {
            return Ok(rt::k(K + 12).clone());
        }
        v_topic_text = rt::str(&{ let o36 = rt::tr!('t34, rt::get(&v_record, rt::k(K + 5 /* text */))); if rt::truthy(&o36) { o36 } else { rt::k(K + 1 /*  */).clone() } });
        v_advice = rt::k(K + 1 /*  */).clone();
        v_answers = rt::tr!('t34, rt::add(&rt::tr!('t34, rt::add(&rt::tr!('t34, self::_the_answers_for(&[v_memory.clone(), v_topic_text.clone()])), &rt::tr!('t34, self::_the_turn_answers_for(&[v_memory.clone(), v_topic_text.clone()])))), &V::list(vec![rt::tr!('t34, self::_the_advice(&[rt::tr!('t34, crate::memory::topics::entry_answer(&[v_memory.clone(), v_topic_text.clone()]))]))])));
        'l38: for x37 in rt::tr!('t34, rt::iter(&v_answers)) {
            v_answer = x37;
            v_short = rt::tr!('t34, self::_the_advice(&[v_answer.clone()]));
            if (rt::truthy(&rt::tr!('t34, self::_has_substance(&[v_short.clone()]))) && !rt::truthy(&rt::tr!('t34, self::_said_recently(&[v_short.clone(), v_memory.clone()])))) {
                v_advice = v_short.clone();
                break 'l38;
            }
        }
        Ok(())
    };
    if let Err(e34) = r34 {
        {
            return Ok(rt::k(K + 12).clone());
        }
    }
    if !rt::truthy(&self::_has_substance(&[v_advice.clone()])?) {
        return Ok(rt::k(K + 12).clone());
    }
    return Ok(V::tuple(vec![v_thing.clone(), v_advice.clone()]));
}
static SIG__the_return_advice: rt::Sig = rt::Sig { name: "_the_return_advice", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The advice this chat gave about the subject the person went back to.
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_thing = V::Undef;
    let mut v_advice = V::Undef;
    let mut v_lead = V::Undef;
    let w39 = self::_the_return_advice(&[v_memory.clone()])?;
    let u39 = rt::unpack(&w39, 2)?;
    v_thing = u39[0].clone();
    v_advice = u39[1].clone();
    if !rt::truthy(&v_thing) {
        return Ok(V::None);
    }
    v_lead = rt::index(&rt::g(n::G_LEADS), &rt::rem(&V::int(rt::len(&{ let o40 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o40) { o40 } else { V::list(vec![]) } })?), &V::int(rt::len(&rt::g(n::G_LEADS))?))?)?;
    return Ok(rt::method(&v_lead, "format", &[], &[("thing", v_thing.clone()), ("advice", v_advice.clone())])?);
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// This line is a bare return to a subject, and the advice is the answer to it.
///
/// The store answers the same lines from its pool of "Where were we?" lines as a claim - it read
/// the line as a return, which is right. The substance is the one thing its pool cannot have, so
/// the turn is asked for on the lines where the advice is in hand and nowhere else: a return that
/// carries an ask of its own is left to the module for the thing named, and a return to a subject
/// with no advice behind it keeps the store's question, which is the right reply there.
pub fn CLAIMS_INSTEAD(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_thing = V::Undef;
    let mut v_advice = V::Undef;
    let w41 = self::_the_return_advice(&[v_memory.clone()])?;
    let u41 = rt::unpack(&w41, 2)?;
    v_thing = u41[0].clone();
    v_advice = u41[1].clone();
    return Ok(V::Bool((rt::truthy(&v_thing) && rt::truthy(&v_advice))));
}
static SIG_CLAIMS_INSTEAD: rt::Sig = rt::Sig { name: "CLAIMS_INSTEAD", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_topics, rt::import_from(crate::memory::ID, "topics")?);
    rt::gset(n::G_PRIORITY, V::Int(7050));
    rt::gset(n::G_LEADS, rt::k(K + 14).clone());
    rt::gset(n::G_A_RECEIPT, rt::pattern(rt::k(K + 15), &V::Int(2))?);
    rt::gset(n::G_SUBSTANCE, V::Int(6));
    rt::gset(n::G_SENTENCE, rt::pattern(rt::k(K + 16 /* (?<=[.!?])\\s+ */), &V::Int(0))?);
    rt::gset(n::G__the_advice, rt::def(&SIG__the_advice, vec![], self::_the_advice));
    rt::gset(n::G__the_answers_for, rt::def(&SIG__the_answers_for, vec![], self::_the_answers_for));
    rt::gset(n::G__the_turn_answers_for, rt::def(&SIG__the_turn_answers_for, vec![], self::_the_turn_answers_for));
    rt::gset(n::G__said_recently, rt::def(&SIG__said_recently, vec![], self::_said_recently));
    rt::gset(n::G__has_substance, rt::def(&SIG__has_substance, vec![], self::_has_substance));
    rt::gset(n::G__the_return_advice, rt::def(&SIG__the_return_advice, vec![], self::_the_return_advice));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    rt::gset(n::G_CLAIMS_INSTEAD, rt::def(&SIG_CLAIMS_INSTEAD, vec![], self::CLAIMS_INSTEAD));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
