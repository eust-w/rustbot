//! Generated from `bot/memory/more.py` by tools/py2rs.py.
//!
//! They asked the bot to go on, and got told to run a search.
//!
//! "tell me more", "go on", "and?", "the rest of it" is the ordinary way to keep a friend talking
//! about the thing they are already on. The line names nothing of its own, so no entry can answer
//! it, and the bot fell through to the plain hedge ("A search should sort you out quickly") - a turn
//! after it had answered the subject in full. That reads as if the answer had never been given: the
//! person is asking about the answer, and a search engine cannot see it.
//!
//! So the answer behind the ask is handed back to, in the shape a friend uses when they have said
//! all they know: name the subject, say it is the whole of it, and ask which part to take further.
//! Nothing is invented, because there is nothing more in the base to give - an answer the bot cannot
//! back is worse than saying plainly that it has finished.
//!
//! The rule is narrow on purpose:
//! * the whole line has to be the continuation and nothing else ("tell me more about the boiler"
//!   names a subject and is answered from its own words);
//! * "what else" and "anything else" are not here: they ask for another option, which
//!   bot/compose/other.py answers from the answer already given;
//! * only the turn just before counts, and only an answer: "tell me more" after a stock line or a
//!   refusal has nothing behind it to go on with;
//! * the bot's own hedges are never continued from.
//!
//! The one thing that is handed over before saying there is nothing left: an answer that came back a
//! second time in its short form was still the whole answer, and the part the short form left out has
//! not been said again, so the person asking about it gets that part (`_the_rest`).

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 336;
const K: u32 = 59127;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 26717;
    pub const G_pick: u32 = 26718;
    pub const G_repeat: u32 = 26719;
    pub const G__FRONT: u32 = 26720;
    pub const G__BACK: u32 = 26721;
    pub const G_CONTINUE: u32 = 26722;
    pub const G_AN_ASK: u32 = 26723;
    pub const G_GO_ON_WITH: u32 = 26724;
    pub const G_NO_MORE: u32 = 26725;
    pub const G__its_ask: u32 = 26726;
    pub const G__as_a_line: u32 = 26727;
    pub const G_MORE_ABOUT: u32 = 26728;
    pub const G__saying_something: u32 = 26729;
    pub const G__about_what: u32 = 26730;
    pub const G__is_what_was_asked: u32 = 26731;
    pub const G__WORD: u32 = 26732;
    pub const G__flat: u32 = 26733;
    pub const G_MORE_OF_IT: u32 = 26734;
    pub const G__the_rest: u32 = 26735;
    pub const G_asks_for_more: u32 = 26736;
    pub const G_reply_for: u32 = 26737;
}


/// The thing the answer asked for at its end, or "" when it asked for nothing.
pub fn _its_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_parts = V::Undef;
    let mut v_last = V::Undef;
    v_parts = V::list({ let mut l1: Vec<V> = Vec::new();
    for x2 in rt::iter(&rt::method(&rt::g(crate::memory::repeat::n::G_SENTENCE), "split", &[rt::strip(&v_said)?], &[])?)? {
    let v_part = x2;
    if !rt::truthy(&rt::strip(&v_part)?) { continue; }
    l1.push(rt::strip(&v_part)?);
    }
l1 });
    if !rt::truthy(&v_parts) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_last = rt::index(&v_parts, &V::Int(-1))?;
    if !(rt::truthy(&rt::method(&v_last, "endswith", &[rt::k(K + 1 /* ? */).clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_AN_ASK), "match", &[v_last.clone()], &[])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::gt(&V::int(rt::len(&rt::split(&v_last)?)?), &V::Int(22))? {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(v_last.clone());
}
static SIG__its_ask: rt::Sig = rt::Sig { name: "_its_ask", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The answer's ask as a sentence of its own: a capital only where one belongs.
pub fn _as_a_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_ask = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::strip(&v_ask)?;
    if (rt::truthy(&rt::method(&rt::slice(&v_said, &V::None, &V::Int(1), &V::None)?, "isupper", &[], &[])?) && !rt::truthy(&rt::method(&rt::slice(&v_said, &V::None, &V::Int(2), &V::None)?, "isupper", &[], &[])?)) {
        v_said = rt::add(&rt::lower(&rt::slice(&v_said, &V::None, &V::Int(1), &V::None)?)?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?;
    }
    return Ok(if rt::truthy(&rt::method(&v_said, "endswith", &[rt::k(K + 2).clone()], &[])?) { v_said.clone() } else { rt::add(&v_said, rt::k(K + 3 /* . */))? });
}
static SIG__as_a_line: rt::Sig = rt::Sig { name: "_as_a_line", params: &["ask"], positional: 1, vararg: false, kwarg: false };

/// The line as tidied words, or "" when it names a subject this reader cannot check.
pub fn _saying_something(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::str(&{ let o3 = v_text.clone(); if rt::truthy(&o3) { o3 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?);
}
static SIG__saying_something: rt::Sig = rt::Sig { name: "_saying_something", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// "tell me more about X": X, when the line is that ask and X is not "it" or "that".
pub fn _about_what(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_what = V::Undef;
    v_match = rt::method(&rt::g(n::G_MORE_ABOUT), "match", &[self::_saying_something(&[v_text.clone()])?], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_what = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::method(&v_match, "group", &[rt::k(K + 5 /* what */).clone()], &[])?)?], &[])?;
    if rt::contains(rt::k(K + 6), &rt::lower(&v_what)?)? {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(v_what.clone());
}
static SIG__about_what: rt::Sig = rt::Sig { name: "_about_what", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when every word of the thing named is a word of the line the answer was given to.
pub fn _is_what_was_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_what = a[0].clone();
    let mut v_asked = a[1].clone();
    let mut v_known = V::Undef;
    let mut v_word = V::Undef;
    v_known = rt::b(B::set, &[rt::split(&rt::lower(&rt::str(&{ let o4 = v_asked.clone(); if rt::truthy(&o4) { o4 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    let z5 = V::set({ let mut t6 = rt::Set::default();
    for x7 in rt::iter(&v_known)? {
    let v_word = x7;
    let y6 = rt::method(&v_word, "rstrip", &[rt::k(K + 7 /* s */).clone()], &[])?;
    rt::set_put(&mut t6, y6)?;
    }
t6 });
    rt::ior(&mut v_known, &z5)?;
    'l9: for x8 in rt::iter(&rt::split(&rt::lower(&v_what)?)?)? {
        v_word = x8;
        if rt::contains(rt::k(K + 8), &v_word)? {
            continue 'l9;
        }
        if (!rt::contains(&v_known, &v_word)? && !rt::contains(&v_known, &rt::method(&v_word, "rstrip", &[rt::k(K + 7 /* s */).clone()], &[])?)?) {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool(true));
}
static SIG__is_what_was_asked: rt::Sig = rt::Sig { name: "_is_what_was_asked", params: &["what", "asked"], positional: 2, vararg: false, kwarg: false };

pub fn _flat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::method(rt::k(K + 4 /*   */), "join", &[rt::method(&rt::g(n::G__WORD), "findall", &[rt::lower(&rt::str(&{ let o10 = v_text.clone(); if rt::truthy(&o10) { o10 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?], &[])?);
}
static SIG__flat: rt::Sig = rt::Sig { name: "_flat", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The part of a fuller answer from a turn or two back that the short one left out, or "".
///
/// The fuller answer has to open with the sentence just given, so it is the same answer and not
/// another one on the same subject, and every sentence before the first leftover one has to be in
/// the short answer already, so what is handed over is the part that has not been said.
pub fn _the_rest(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_answers = a[1].clone();
    let mut v_given = V::Undef;
    let mut v__back = V::Undef;
    let mut v__asked = V::Undef;
    let mut v_fuller = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_left = V::Undef;
    v_given = self::_flat(&[v_said.clone()])?;
    if (rt::lt(&V::int(rt::len(&rt::split(&v_given)?)?), &V::Int(6))? || !rt::truthy(&v_answers)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    'l12: for x11 in rt::iter(&rt::slice(&v_answers, &V::Int(1), &V::None, &V::None)?)? {
        let w13 = x11;
        let u13 = rt::unpack(&w13, 3)?;
        v__back = u13[0].clone();
        v__asked = u13[1].clone();
        v_fuller = u13[2].clone();
        v_parts = V::list({ let mut l14: Vec<V> = Vec::new();
        for x15 in rt::iter(&rt::method(&rt::g(crate::memory::repeat::n::G_SENTENCE), "split", &[rt::strip(&rt::str(&{ let o16 = v_fuller.clone(); if rt::truthy(&o16) { o16 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?)? {
        let v_part = x15;
        if !rt::truthy(&rt::strip(&v_part)?) { continue; }
        l14.push(rt::strip(&v_part)?);
        }
l14 });
        if (rt::lt(&V::int(rt::len(&v_parts)?), &V::Int(2))? || !rt::contains(&v_given, &self::_flat(&[rt::index(&v_parts, &V::Int(0))?])?)?) {
            continue 'l12;
        }
        v_left = V::list({ let mut l17: Vec<V> = Vec::new();
        for x18 in rt::iter(&rt::b(B::enumerate, &[v_parts.clone()], &[])?)? {
        let u19 = rt::unpack(&x18, 2)?;
        let v_index = u19[0].clone();
        let v_part = u19[1].clone();
        if !!rt::contains(&v_given, &self::_flat(&[v_part.clone()])?)? { continue; }
        l17.push(v_index.clone());
        }
l17 });
        if (!rt::truthy(&v_left) || rt::eq(&rt::index(&v_left, &V::Int(0))?, &V::Int(0))) {
            continue 'l12;
        }
        return Ok(rt::method(rt::k(K + 4 /*   */), "join", &[rt::slice(&v_parts, &rt::index(&v_left, &V::Int(0))?, &V::None, &V::None)?], &[])?);
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__the_rest: rt::Sig = rt::Sig { name: "_the_rest", params: &["said", "answers"], positional: 2, vararg: false, kwarg: false };

/// True when the whole line is "carry on" and nothing else.
pub fn asks_for_more(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    v_said = self::_saying_something(&[v_text.clone()])?;
    if (!rt::truthy(&v_said) || rt::gt(&V::int(rt::len(&rt::split(&v_said)?)?), &V::Int(8))?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_CONTINUE), "match", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_MORE_ABOUT), "match", &[v_said.clone()], &[])?))));
}
static SIG_asks_for_more: rt::Sig = rt::Sig { name: "asks_for_more", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Keep going on the answer just given, or None when this is not that turn.
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_named = V::Undef;
    let mut v_answers = V::Undef;
    let mut v_back = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_said = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_ask = V::Undef;
    let mut v_reply = V::Undef;
    if (!rt::isa(&v_memory, &[B::dict]) || !rt::truthy(&self::asks_for_more(&[v_text.clone()])?)) {
        return Ok(V::None);
    }
    v_named = self::_about_what(&[v_text.clone()])?;
    v_answers = crate::memory::repeat::_recent_answers(&[v_memory.clone()])?;
    if !rt::truthy(&v_answers) {
        return Ok(V::None);
    }
    let w20 = rt::index(&v_answers, &V::Int(0))?;
    let u20 = rt::unpack(&w20, 3)?;
    v_back = u20[0].clone();
    v_asked = u20[1].clone();
    v_said = u20[2].clone();
    if (rt::gt(&v_back, &V::Int(1))? && !rt::truthy(&crate::memory::repeat::_about_the_same_thing(&[v_asked.clone(), v_said.clone(), v_memory.clone()])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&v_named) && !rt::truthy(&self::_is_what_was_asked(&[v_named.clone(), v_asked.clone()])?)) {
        return Ok(V::None);
    }
    v_rest = self::_the_rest(&[v_said.clone(), v_answers.clone()])?;
    if (rt::truthy(&v_rest) && !rt::truthy(&crate::memory::repeat::_already_repeated(&[v_rest.clone(), v_memory.clone()])?)) {
        return Ok(rt::call(&rt::g(crate::memory::repeat::n::G_handed_back), &[v_memory.clone(), rt::method(&crate::compose::pick(&[rt::g(n::G_MORE_OF_IT), v_memory.clone(), v_text.clone()])?, "format", &[], &[("rest", v_rest.clone())])?], &[])?);
    }
    v_ask = self::_its_ask(&[v_said.clone()])?;
    if rt::truthy(&v_ask) {
        return Ok(rt::call(&rt::g(crate::memory::repeat::n::G_handed_back), &[v_memory.clone(), rt::method(&crate::compose::pick(&[rt::g(n::G_GO_ON_WITH), v_memory.clone(), v_text.clone()])?, "format", &[], &[("ask", self::_as_a_line(&[v_ask.clone()])?)])?], &[])?);
    }
    v_reply = crate::compose::pick(&[rt::g(n::G_NO_MORE), v_memory.clone(), v_text.clone()])?;
    if rt::truthy(&crate::memory::repeat::_already_repeated(&[v_reply.clone(), v_memory.clone()])?) {
        v_reply = rt::k(K + 9).clone();
        if rt::truthy(&crate::memory::repeat::_already_repeated(&[v_reply.clone(), v_memory.clone()])?) {
            return Ok(V::None);
        }
    }
    return Ok(rt::call(&rt::g(crate::memory::repeat::n::G_handed_back), &[v_memory.clone(), v_reply.clone()], &[])?);
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_repeat, rt::import_from(crate::memory::ID, "repeat")?);
    rt::gset(n::G__FRONT, rt::k(K + 10).clone());
    rt::gset(n::G__BACK, rt::k(K + 11).clone());
    rt::gset(n::G_CONTINUE, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 12 /* ^ */), &rt::g_checked(n::G__FRONT, "_FRONT")?)?, rt::k(K + 13))?, &rt::g_checked(n::G__BACK, "_BACK")?)?, rt::k(K + 14 /* [\\s.?!,]*$ */))?, &V::Int(2))?);
    rt::gset(n::G_AN_ASK, rt::pattern(rt::k(K + 15), &V::Int(2))?);
    rt::gset(n::G_GO_ON_WITH, rt::k(K + 16).clone());
    rt::gset(n::G_NO_MORE, rt::k(K + 17).clone());
    rt::gset(n::G__its_ask, rt::def(&SIG__its_ask, vec![], self::_its_ask));
    rt::gset(n::G__as_a_line, rt::def(&SIG__as_a_line, vec![], self::_as_a_line));
    rt::gset(n::G_MORE_ABOUT, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 12 /* ^ */), &rt::g_checked(n::G__FRONT, "_FRONT")?)?, rt::k(K + 18))?, &rt::g_checked(n::G__BACK, "_BACK")?)?, rt::k(K + 14 /* [\\s.?!,]*$ */))?, &V::Int(2))?);
    rt::gset(n::G__saying_something, rt::def(&SIG__saying_something, vec![], self::_saying_something));
    rt::gset(n::G__about_what, rt::def(&SIG__about_what, vec![], self::_about_what));
    rt::gset(n::G__is_what_was_asked, rt::def(&SIG__is_what_was_asked, vec![], self::_is_what_was_asked));
    rt::gset(n::G__WORD, rt::pattern(rt::k(K + 19 /* [a-z0-9']+ */), &V::Int(0))?);
    rt::gset(n::G__flat, rt::def(&SIG__flat, vec![], self::_flat));
    rt::gset(n::G_MORE_OF_IT, rt::k(K + 20).clone());
    rt::gset(n::G__the_rest, rt::def(&SIG__the_rest, vec![], self::_the_rest));
    rt::gset(n::G_asks_for_more, rt::def(&SIG_asks_for_more, vec![], self::asks_for_more));
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![], self::reply_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
