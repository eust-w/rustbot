//! Generated from `bot/memory/back_again.py` by tools/py2rs.py.
//!
//! A trouble the chat already had, said to be back.
//!
//! Four chats, one shape:
//!
//!     i have a headache              / its back                -> "Got it. Is there anything you'd like a hand with?"
//!     how do i get rid of slugs      / the slugs are back      -> "Got it - the slugs are back."
//!     my boiler is making a banging noise / the banging is back -> "Thanks for telling me - I'm here if you want to dig into any of that."
//!     i think ive got a cold         / its come back           -> the nod, or the cough card by luck
//!
//! The person is not opening a subject or changing one: they are reporting that the thing the chat
//! was working on has returned, and that says something the bot should pick up - the advice it gave
//! did not hold, or the thing never really went. The reply has to reach the thing and say so. The nod
//! ("Got it. Is there anything you'd like a hand with?") is the reply nobody wants, and the echo
//! ("Got it - the slugs are back.") tells them what they just said.
//!
//! What is left alone:
//!
//! * a line that asks instead of reporting ("is it back?", "will it come back?") - that is a question
//!   about the thing, and the cards answer it;
//! * a person or an animal said to be back ("my mum is back", "the cat is back") - good news or a
//!   separate subject, never a returning trouble;
//! * a thing the chat never had (nothing to be back from);
//! * "im back" and "we're back", which are the person, not the thing.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 296;
const K: u32 = 55977;

/// Where this module keeps its names.
pub mod n {
    pub const G_random: u32 = 24303;
    pub const G_re: u32 = 24304;
    pub const G_facts: u32 = 24305;
    pub const G_history: u32 = 24306;
    pub const G_topics: u32 = 24307;
    pub const G_AFTER_BACK: u32 = 24308;
    pub const G_PRONOUN_BACK: u32 = 24309;
    pub const G_VERB_BACK: u32 = 24310;
    pub const G_DETERMINERS: u32 = 24311;
    pub const G_BARE_BACK: u32 = 24312;
    pub const G_A_PERSON_OR_PET: u32 = 24313;
    pub const G_NAMED: u32 = 24314;
    pub const G_UNNAMED: u32 = 24315;
    pub const G_AWAY_FROM_HOME: u32 = 24316;
    pub const G_A_SYMPTOM: u32 = 24317;
    pub const G__the_earlier_line: u32 = 24318;
    pub const G__the_thing_went_away: u32 = 24319;
    pub const G__the_words: u32 = 24320;
    pub const G__filled: u32 = 24321;
    pub const G__an_earlier_topic: u32 = 24322;
    pub const G__from_this_line: u32 = 24323;
    pub const G__the_thing: u32 = 24324;
    pub const G_reply_for: u32 = 24325;
}


/// The person's own earlier line about the thing, or "" when there is none.
pub fn _the_earlier_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_thing = a[1].clone();
    let mut v_text = a[2].clone();
    let mut v_wanted = V::Undef;
    let mut v_record = V::Undef;
    let mut v_words = V::Undef;
    let mut v_now = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    let mut v_have = V::Undef;
    v_wanted = if rt::truthy(&v_thing) { crate::memory::topics::keywords(&[v_thing.clone()])? } else { V::list(vec![]) };
    v_record = crate::memory::topics::current(&[v_memory.clone()])?;
    v_words = { let o4 = rt::b(B::list, &[v_wanted.clone()], &[])?; if rt::truthy(&o4) { o4 } else { rt::b(B::list, &[{ let o1 = rt::get(&{ let o3 = v_record.clone(); if rt::truthy(&o3) { o3 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 0 /* words */))?; if rt::truthy(&o1) { o1 } else { V::list(vec![]) } }], &[])? } };
    if !rt::truthy(&v_words) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_now = rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o5 = v_text.clone(); if rt::truthy(&o5) { o5 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    'l8: for x6 in rt::iter(&rt::b(B::reversed, &[rt::b(B::list, &[{ let o7 = rt::get(&v_memory, rt::k(K + 3 /* turns */))?; if rt::truthy(&o7) { o7 } else { V::list(vec![]) } }], &[])?], &[])?)? {
        v_turn = x6;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l8;
        }
        v_line = rt::str(&{ let o9 = rt::get(&v_turn, rt::k(K + 4 /* user */))?; if rt::truthy(&o9) { o9 } else { rt::k(K + 1 /*  */).clone() } });
        if rt::eq(&rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::lower(&v_line)?)?], &[])?, &v_now) {
            continue 'l8;
        }
        v_have = crate::memory::topics::keywords(&[v_line.clone()])?;
        if { let mut r10 = false;
        'g10: for x11 in rt::iter(&v_words)? {
        let v_word = x11;
        for x12 in rt::iter(&v_have)? {
        let v_other = x12;
        if rt::truthy(&crate::memory::topics::alike(&[v_word.clone(), v_other.clone()])?) { r10 = true; break 'g10; }
        }
        }
r10 } {
            return Ok(v_line.clone());
        }
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__the_earlier_line: rt::Sig = rt::Sig { name: "_the_earlier_line", params: &["memory", "thing", "text"], positional: 3, vararg: false, kwarg: false };

/// True when the earlier line about the thing puts it somewhere else, or a caller came out.
pub fn _the_thing_went_away(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_thing = a[1].clone();
    let mut v_text = a[2].clone();
    let mut v_earlier = V::Undef;
    v_earlier = self::_the_earlier_line(&[v_memory.clone(), v_thing.clone(), v_text.clone()])?;
    if !rt::truthy(&v_earlier) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_SYMPTOM), "search", &[v_earlier.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_AWAY_FROM_HOME), "search", &[v_earlier.clone()], &[])?)));
}
static SIG__the_thing_went_away: rt::Sig = rt::Sig { name: "_the_thing_went_away", params: &["memory", "thing", "text"], positional: 3, vararg: false, kwarg: false };

/// The pronouns a reply needs for one thing or for several.
pub fn _the_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_plural = a[0].clone();
    if rt::truthy(&v_plural) {
        return Ok({ let mut d13 = rt::Dict::default();
rt::dict_put(&mut d13, rt::k(K + 5 /* they */).clone(), rt::k(K + 5 /* they */).clone())?;
rt::dict_put(&mut d13, rt::k(K + 6 /* them */).clone(), rt::k(K + 6 /* them */).clone())?;
rt::dict_put(&mut d13, rt::k(K + 7 /* has */).clone(), rt::k(K + 8 /* have */).clone())?;
V::dict(d13) });
    }
    return Ok({ let mut d14 = rt::Dict::default();
rt::dict_put(&mut d14, rt::k(K + 5 /* they */).clone(), rt::k(K + 9 /* it */).clone())?;
rt::dict_put(&mut d14, rt::k(K + 6 /* them */).clone(), rt::k(K + 9 /* it */).clone())?;
rt::dict_put(&mut d14, rt::k(K + 7 /* has */).clone(), rt::k(K + 7 /* has */).clone())?;
V::dict(d14) });
}
static SIG__the_words: rt::Sig = rt::Sig { name: "_the_words", params: &["plural"], positional: 1, vararg: false, kwarg: false };

pub fn _filled(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_thing = a[1].clone();
    let mut v_plural = a[2].clone();
    let mut v_words = V::Undef;
    let mut v_out = V::Undef;
    let mut v_key = V::Undef;
    let mut v_value = V::Undef;
    v_words = self::_the_words(&[v_plural.clone()])?;
    if rt::truthy(&v_thing) {
        let w15 = rt::add(&rt::method(&rt::index(&v_thing, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_thing, &V::Int(1), &V::None, &V::None)?)?;
        rt::set_index(&v_words, rt::k(K + 10 /* the thing */), w15)?;
    } else {
        let w16 = rt::k(K + 11 /* It */).clone();
        rt::set_index(&v_words, rt::k(K + 10 /* the thing */), w16)?;
    }
    v_out = v_line.clone();
    'l18: for x17 in rt::iter(&rt::method(&v_words, "items", &[], &[])?)? {
        let w19 = x17;
        let u19 = rt::unpack(&w19, 2)?;
        v_key = u19[0].clone();
        v_value = u19[1].clone();
        v_out = rt::method(&v_out, "replace", &[rt::add(&rt::add(rt::k(K + 12 /* { */), &v_key)?, rt::k(K + 13 /* } */))?, v_value.clone()], &[])?;
        v_out = rt::method(&v_out, "replace", &[rt::add(&rt::add(&rt::add(rt::k(K + 12 /* { */), &rt::method(&rt::index(&v_key, &V::Int(0))?, "upper", &[], &[])?)?, &rt::slice(&v_key, &V::Int(1), &V::None, &V::None)?)?, rt::k(K + 13 /* } */))?, rt::add(&rt::method(&rt::index(&v_value, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_value, &V::Int(1), &V::None, &V::None)?)?], &[])?;
    }
    if rt::truthy(&v_thing) {
        return Ok(v_out.clone());
    }
    return Ok(rt::add(&rt::method(&rt::index(&v_out, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_out, &V::Int(1), &V::None, &V::None)?)?);
}
static SIG__filled: rt::Sig = rt::Sig { name: "_filled", params: &["line", "thing", "plural"], positional: 3, vararg: false, kwarg: false };

/// Whether a turn before this one was about the thing: "the slugs" after the slug question.
pub fn _an_earlier_topic(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_thing = a[1].clone();
    let mut v_wanted = V::Undef;
    let mut v_here = V::Undef;
    let mut v_record = V::Undef;
    let mut v_have = V::Undef;
    v_wanted = crate::memory::topics::keywords(&[v_thing.clone()])?;
    if !rt::truthy(&v_wanted) {
        return Ok(V::Bool(false));
    }
    v_here = V::int(rt::len(&{ let o20 = rt::get(&v_memory, rt::k(K + 3 /* turns */))?; if rt::truthy(&o20) { o20 } else { V::list(vec![]) } })?);
    'l23: for x21 in rt::iter(&rt::b(B::reversed, &[{ let o22 = rt::get(&v_memory, rt::k(K + 14 /* topics */))?; if rt::truthy(&o22) { o22 } else { V::list(vec![]) } }], &[])?)? {
        v_record = x21;
        if rt::eq(&rt::get(&v_record, rt::k(K + 15 /* turn */))?, &v_here) {
            continue 'l23;
        }
        v_have = { let o24 = rt::get(&v_record, rt::k(K + 0 /* words */))?; if rt::truthy(&o24) { o24 } else { V::list(vec![]) } };
        if { let mut r25 = false;
        'g25: for x26 in rt::iter(&v_wanted)? {
        let v_word = x26;
        for x27 in rt::iter(&v_have)? {
        let v_other = x27;
        if rt::truthy(&crate::memory::topics::alike(&[v_word.clone(), v_other.clone()])?) { r25 = true; break 'g25; }
        }
        }
r25 } {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__an_earlier_topic: rt::Sig = rt::Sig { name: "_an_earlier_topic", params: &["memory", "thing"], positional: 2, vararg: false, kwarg: false };

/// True when the topic record was written for the line being answered right now.
pub fn _from_this_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_record = a[0].clone();
    let mut v_memory = a[1].clone();
    return Ok(V::Bool(rt::eq(&rt::get(&v_record, rt::k(K + 15 /* turn */))?, &V::int(rt::len(&{ let o28 = rt::get(&v_memory, rt::k(K + 3 /* turns */))?; if rt::truthy(&o28) { o28 } else { V::list(vec![]) } })?))));
}
static SIG__from_this_line: rt::Sig = rt::Sig { name: "_from_this_line", params: &["record", "memory"], positional: 2, vararg: false, kwarg: false };

/// The thing said to be back: (the words for it, is it plural), or None.
pub fn _the_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_words = V::Undef;
    let mut v_found = V::Undef;
    let mut v_numbers = V::Undef;
    let mut v_count = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_said = V::Undef;
    let mut v_number = V::Undef;
    let mut v_spoken = V::Undef;
    let mut v_record = V::Undef;
    let mut v_plural = V::Undef;
    v_line = rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o29 = v_text.clone(); if rt::truthy(&o29) { o29 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_line) || rt::contains(&v_line, rt::k(K + 16 /* ? */))?) {
        return Ok(V::None);
    }
    v_words = rt::split(&v_line)?;
    if (rt::truthy(&v_words) && rt::contains(rt::k(K + 17), &rt::index(&v_words, &V::Int(0))?)?) {
        v_words = rt::slice(&v_words, &V::Int(1), &V::None, &V::None)?;
    }
    v_found = V::list(vec![]);
    v_numbers = V::dict(rt::Dict::default());
    if (rt::truthy(&v_words) && rt::contains(&rt::g(n::G_DETERMINERS), &rt::index(&v_words, &V::Int(0))?)?) {
        'l32: for x31 in rt::iter(&rt::b(B::range, &[rt::b(B::min, &[V::Int(3), rt::sub(&V::int(rt::len(&v_words)?), &V::Int(1))?], &[])?, V::Int(0), V::Int(-1)], &[])?)? {
            v_count = x31;
            v_thing = rt::method(rt::k(K + 2 /*   */), "join", &[rt::slice(&v_words, &V::None, &v_count, &V::None)?], &[])?;
            v_said = rt::method(&rt::g(n::G_VERB_BACK), "match", &[rt::method(rt::k(K + 2 /*   */), "join", &[rt::slice(&v_words, &v_count, &V::None, &V::None)?], &[])?], &[])?;
            if (!rt::truthy(&v_said) || !rt::truthy(&rt::method(&rt::g(n::G_AFTER_BACK), "match", &[{ let o33 = rt::method(&v_said, "group", &[rt::k(K + 18 /* tail */).clone()], &[])?; if rt::truthy(&o33) { o33 } else { rt::k(K + 1 /*  */).clone() } }], &[])?)) {
                continue 'l32;
            }
            if rt::truthy(&rt::method(&rt::g(n::G_A_PERSON_OR_PET), "search", &[v_thing.clone()], &[])?) {
                return Ok(V::None);
            }
            if !rt::truthy(&self::_an_earlier_topic(&[v_memory.clone(), v_thing.clone()])?) {
                continue 'l32;
            }
            if rt::truthy(&rt::method(&v_said, "group", &[rt::k(K + 19 /* cop */).clone()], &[])?) {
                let _ = rt::method(&v_found, "append", &[V::tuple(vec![V::Int(0), rt::neg(&v_count)?, v_thing.clone()])], &[])?;
            } else {
                let _ = rt::method(&v_found, "append", &[V::tuple(vec![V::Int(1), rt::neg(&v_count)?, v_thing.clone()])], &[])?;
            }
            if rt::truthy(&rt::method(&v_said, "group", &[rt::k(K + 19 /* cop */).clone()], &[])?) {
                v_number = V::Bool(rt::contains(rt::k(K + 20), &rt::lower(&rt::method(&v_said, "group", &[rt::k(K + 19 /* cop */).clone()], &[])?)?)?);
            } else {
                v_number = rt::method(&rt::index(&rt::split(&v_thing)?, &V::Int(-1))?, "endswith", &[rt::k(K + 21 /* s */).clone()], &[])?;
            }
            let w34 = v_number.clone();
            rt::set_index(&v_numbers, &v_thing, w34)?;
        }
        if rt::truthy(&v_found) {
            let _ = rt::method(&v_found, "sort", &[], &[])?;
            v_thing = rt::index(&rt::index(&v_found, &V::Int(0))?, &V::Int(2))?;
            return Ok(V::tuple(vec![v_thing.clone(), rt::index(&v_numbers, &v_thing)?]));
        }
        return Ok(V::None);
    }
    v_spoken = rt::method(&rt::g(n::G_PRONOUN_BACK), "match", &[v_line.clone()], &[])?;
    if rt::truthy(&v_spoken) {
        if !rt::truthy(&rt::method(&rt::g(n::G_AFTER_BACK), "match", &[{ let o35 = rt::method(&v_spoken, "group", &[rt::k(K + 18 /* tail */).clone()], &[])?; if rt::truthy(&o35) { o35 } else { rt::k(K + 1 /*  */).clone() } }], &[])?) {
            return Ok(V::None);
        }
        v_record = crate::memory::topics::current(&[v_memory.clone()])?;
        if (!rt::truthy(&v_record) || rt::truthy(&self::_from_this_line(&[v_record.clone(), v_memory.clone()])?)) {
            return Ok(V::None);
        }
        if rt::truthy(&rt::method(&rt::g(n::G_A_PERSON_OR_PET), "search", &[rt::method(rt::k(K + 2 /*   */), "join", &[{ let o36 = rt::get(&v_record, rt::k(K + 0 /* words */))?; if rt::truthy(&o36) { o36 } else { V::list(vec![]) } }], &[])?], &[])?) {
            return Ok(V::None);
        }
        v_plural = rt::method(&v_line, "startswith", &[rt::k(K + 22).clone()], &[])?;
        return Ok(V::tuple(vec![V::None, v_plural.clone()]));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_BARE_BACK), "match", &[v_line.clone()], &[])?) {
        v_record = crate::memory::topics::current(&[v_memory.clone()])?;
        if (!rt::truthy(&v_record) || rt::truthy(&self::_from_this_line(&[v_record.clone(), v_memory.clone()])?)) {
            return Ok(V::None);
        }
        return Ok(rt::k(K + 23).clone());
    }
    return Ok(V::None);
}
static SIG__the_thing: rt::Sig = rt::Sig { name: "_the_thing", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The reply to a trouble said to be back, or None when the line is something else.
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_found = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_plural = V::Undef;
    let mut v_line = V::Undef;
    if !rt::truthy(&crate::memory::history::an_earlier_turn(&[v_memory.clone(), v_text.clone()])?) {
        return Ok(V::None);
    }
    v_found = self::_the_thing(&[v_text.clone(), v_memory.clone()])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    let w37 = v_found.clone();
    let u37 = rt::unpack(&w37, 2)?;
    v_thing = u37[0].clone();
    v_plural = u37[1].clone();
    if rt::truthy(&self::_the_thing_went_away(&[v_memory.clone(), v_thing.clone(), v_text.clone()])?) {
        return Ok(V::None);
    }
    v_line = rt::b(B::random_choice, &[if rt::truthy(&v_thing) { rt::g(n::G_NAMED) } else { rt::g(n::G_UNNAMED) }], &[])?;
    return Ok(self::_filled(&[v_line.clone(), v_thing.clone(), v_plural.clone()])?);
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_facts, rt::import_from(crate::memory::ID, "facts")?);
    rt::gset(n::G_history, rt::import_from(crate::memory::ID, "history")?);
    rt::gset(n::G_topics, rt::import_from(crate::memory::ID, "topics")?);
    rt::gset(n::G_AFTER_BACK, rt::pattern(rt::k(K + 24), &V::Int(2))?);
    rt::gset(n::G_PRONOUN_BACK, rt::pattern(rt::k(K + 25), &V::Int(2))?);
    rt::gset(n::G_VERB_BACK, rt::pattern(rt::k(K + 26), &V::Int(2))?);
    rt::gset(n::G_DETERMINERS, rt::k(K + 27).clone());
    rt::gset(n::G_BARE_BACK, rt::pattern(rt::k(K + 28), &V::Int(2))?);
    rt::gset(n::G_A_PERSON_OR_PET, rt::pattern(&rt::add(&rt::add(rt::k(K + 29 /* \\b(?: */), &rt::method(rt::k(K + 30 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(crate::memory::facts::n::G_RELATIONS, "RELATIONS")?], &[])?], &[])?)?, rt::k(K + 31))?, &V::Int(2))?);
    rt::gset(n::G_NAMED, rt::k(K + 32).clone());
    rt::gset(n::G_UNNAMED, rt::k(K + 33).clone());
    rt::gset(n::G_AWAY_FROM_HOME, rt::pattern(rt::k(K + 34), &V::Int(2))?);
    rt::gset(n::G_A_SYMPTOM, rt::pattern(rt::k(K + 35), &V::Int(2))?);
    rt::gset(n::G__the_earlier_line, rt::def(&SIG__the_earlier_line, vec![V::Undef, V::Undef, rt::k(K + 1 /*  */).clone()], self::_the_earlier_line));
    rt::gset(n::G__the_thing_went_away, rt::def(&SIG__the_thing_went_away, vec![V::Undef, V::Undef, rt::k(K + 1 /*  */).clone()], self::_the_thing_went_away));
    rt::gset(n::G__the_words, rt::def(&SIG__the_words, vec![], self::_the_words));
    rt::gset(n::G__filled, rt::def(&SIG__filled, vec![], self::_filled));
    rt::gset(n::G__an_earlier_topic, rt::def(&SIG__an_earlier_topic, vec![], self::_an_earlier_topic));
    rt::gset(n::G__from_this_line, rt::def(&SIG__from_this_line, vec![], self::_from_this_line));
    rt::gset(n::G__the_thing, rt::def(&SIG__the_thing, vec![], self::_the_thing));
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![], self::reply_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
