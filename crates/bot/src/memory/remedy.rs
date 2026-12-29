//! Generated from `bot/memory/remedy.py` by tools/py2rs.py.
//!
//! A named thing they tried after advice, said back as a question about whether it helped.
//!
//! "my back hurts" is answered with what usually helps, and the next line - "i tried a hot bath" - is
//! not news and not a new question: it is where they are with the advice, and the thing a friend says
//! to it is whether it did anything. The bot said "Good to hear. What was the best bit?", which reads a
//! remedy that has just been tried as a good time they had.
//!
//! This reader answers the line only when all four of these hold, so nothing else is taken:
//!
//! - the line is an attempt at something, said as a person does ("i tried", "ive just tried", "i took",
//!   "i used", "we gave it a go"), and it names the thing ("a hot bath", "some paracetamol");
//! - it carries no verdict of its own ("it didnt help", "no better", "that helped", "it made it
//!   worse"), because a report on the answer is `bot/memory/tried.py`'s line;
//! - the thing is a thing and not a pronoun - "i tried that" is the answer's own steps, not this;
//! - the turn before was advice (`answers` or `safety`), and the chat has a problem in it, so a happy
//!   "i tried the new thai place" after a where-to-eat answer is left where it was.
//!
//! Everything else is passed on, unchanged, to the modules that were going to answer it.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 364;
const K: u32 = 60968;

/// Where this module keeps its names.
pub mod n {
    pub const G_random: u32 = 28001;
    pub const G_re: u32 = 28002;
    pub const G_ATTEMPT: u32 = 28003;
    pub const G_A_THING_LEADS: u32 = 28004;
    pub const G_VERDICT: u32 = 28005;
    pub const G_POINTING: u32 = 28006;
    pub const G_A_PROBLEM: u32 = 28007;
    pub const G_ADVICE_MODULES: u32 = 28008;
    pub const G_ASK_IF_IT_HELPED: u32 = 28009;
    pub const G_LEADS: u32 = 28010;
    pub const G_NOT_THE_THING: u32 = 28011;
    pub const G_reply_for: u32 = 28012;
    pub const G__the_thing: u32 = 28013;
    pub const G__advice_was_given: u32 = 28014;
    pub const G__a_problem_was_spoken_of: u32 = 28015;
    pub const G__fill: u32 = 28016;
    pub const G__fresh: u32 = 28017;
}


/// The question about the thing they tried, or "" when this is not that line.
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_match = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_options = V::Undef;
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_match = rt::method(&rt::g(n::G_ATTEMPT), "match", &[v_said.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_thing = self::_the_thing(&[rt::method(&v_match, "group", &[rt::k(K + 2 /* thing */).clone()], &[])?, rt::method(&v_match, "group", &[rt::k(K + 3 /* verb */).clone()], &[])?])?;
    if !rt::truthy(&v_thing) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_VERDICT), "search", &[{ let o2 = rt::slice(&rt::method(&v_match, "group", &[rt::k(K + 2 /* thing */).clone()], &[])?, &V::int(rt::len(&v_thing)?), &V::None, &V::None)?; if rt::truthy(&o2) { o2 } else { rt::k(K + 1 /*  */).clone() } }], &[])?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if (!rt::truthy(&self::_a_problem_was_spoken_of(&[v_memory.clone()])?) || !rt::truthy(&self::_advice_was_given(&[v_memory.clone()])?)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_options = V::list({ let mut l3: Vec<V> = Vec::new();
    for x4 in rt::iter(&rt::g(n::G_ASK_IF_IT_HELPED))? {
    let v_template = x4;
    l3.push(self::_fill(&[v_template.clone(), v_thing.clone()])?);
    }
l3 });
    return Ok(self::_fresh(&[v_options.clone(), v_memory.clone()])?);
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The named thing they tried, without the article, as the words a sentence can carry.
pub fn _the_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_rest = a[0].clone();
    let mut v_verb = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o5 = v_rest.clone(); if rt::truthy(&o5) { o5 } else { rt::k(K + 1 /*  */).clone() } }))?;
    v_said = rt::index(&rt::b(B::re_split, &[rt::k(K + 4 /* \\b(?:but|so|then|though|because|again|twice|afterwards)\\b */).clone(), v_said.clone()], &[])?, &V::Int(0))?;
    v_said = rt::index(&rt::b(B::re_split, &[rt::k(K + 5).clone(), v_said.clone()], &[])?, &V::Int(0))?;
    v_words = rt::b(B::re_findall, &[rt::k(K + 6 /* [a-z0-9']+ */).clone(), v_said.clone()], &[])?;
    if (!rt::truthy(&v_words) || rt::contains(&rt::g(n::G_POINTING), &rt::index(&v_words, &V::Int(0))?)? || rt::contains(&rt::g(n::G_NOT_THE_THING), &rt::index(&v_words, &V::Int(0))?)? || rt::eq_str(&rt::index(&v_words, &V::Int(0))?, "to")) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if rt::eq_str(&v_verb, "gave") {
        if (!rt::eq(&rt::slice(&v_words, &V::Int(-2), &V::None, &V::None)?, &V::list(vec![rt::k(K + 9 /* a */).clone(), rt::k(K + 10 /* go */).clone()])) && !rt::eq(&rt::slice(&v_words, &V::Int(-2), &V::None, &V::None)?, &V::list(vec![rt::k(K + 9 /* a */).clone(), rt::k(K + 11 /* try */).clone()]))) {
            return Ok(rt::k(K + 1 /*  */).clone());
        }
        v_words = rt::slice(&v_words, &V::None, &V::Int(-2), &V::None)?;
    }
    v_words = rt::slice(&v_words, &V::None, &V::Int(5), &V::None)?;
    'l6: loop {
        if !(rt::truthy(&v_words) && rt::contains(rt::k(K + 12), &rt::index(&v_words, &V::Int(-1))?)?) { break 'l6; }
        let _ = rt::method(&v_words, "pop", &[], &[])?;
    }
    'l7: loop {
        if !(rt::truthy(&v_words) && rt::contains(rt::k(K + 13), &rt::index(&v_words, &V::Int(0))?)?) { break 'l7; }
        if rt::lt(&V::int(rt::len(&v_words)?), &V::Int(2))? {
            return Ok(rt::k(K + 1 /*  */).clone());
        }
        v_words = rt::slice(&v_words, &V::Int(1), &V::None, &V::None)?;
    }
    if (rt::truthy(&v_words) && rt::contains(rt::k(K + 14), &rt::index(&v_words, &V::Int(0))?)?) {
        v_words = rt::slice(&v_words, &V::Int(1), &V::None, &V::None)?;
    }
    return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[v_words.clone()], &[])?);
}
static SIG__the_thing: rt::Sig = rt::Sig { name: "_the_thing", params: &["rest", "verb"], positional: 2, vararg: false, kwarg: false };

/// Whether the chat holds an answer for them to be partway through.
///
/// Read over the last few turns, not just the one before: "i tried a hot bath" then "i tried a
/// heat pad" is a second attempt at the same advice, and the turn in between is this module's own
/// question, which is not advice of its own.
pub fn _advice_was_given(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_module = V::Undef;
    let mut v_reply = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { V::list({ let mut l8: Vec<V> = Vec::new();
    for x9 in rt::iter(&{ let o10 = rt::get(&v_memory, rt::k(K + 15 /* turns */))?; if rt::truthy(&o10) { o10 } else { V::list(vec![]) } })? {
    let v_turn = x9;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l8.push(v_turn.clone());
    }
l8 }) } else { V::list(vec![]) };
    'l12: for x11 in rt::iter(&rt::slice(&rt::slice(&v_turns, &V::Int(-4), &V::None, &V::None)?, &V::None, &V::None, &V::Int(-1))?)? {
        v_turn = x11;
        v_module = rt::str(&{ let o13 = rt::get(&v_turn, rt::k(K + 16 /* module */))?; if rt::truthy(&o13) { o13 } else { rt::k(K + 1 /*  */).clone() } });
        if rt::contains(&rt::g(n::G_ADVICE_MODULES), &v_module)? {
            return Ok(V::Bool(true));
        }
        v_reply = rt::strip(&rt::str(&{ let o14 = rt::get(&v_turn, rt::k(K + 17 /* bot */))?; if rt::truthy(&o14) { o14 } else { rt::k(K + 1 /*  */).clone() } }))?;
        if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 18).clone(), rt::lower(&v_reply)?], &[])?) {
            return Ok(V::Bool(true));
        }
        if rt::truthy(&rt::method(&v_reply, "endswith", &[rt::k(K + 19 /* ? */).clone()], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__advice_was_given: rt::Sig = rt::Sig { name: "_advice_was_given", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Whether the last few turns have a problem in them, which is what an attempt is at.
///
/// Read over the last few turns rather than all of them: an attempt three turns after a problem
/// that has been answered and moved on from is a new experience ("i tried the thai place"), and
/// the reply it already had is the right one.
pub fn _a_problem_was_spoken_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_words = V::Undef;
    let mut v_turn = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { V::list({ let mut l15: Vec<V> = Vec::new();
    for x16 in rt::iter(&{ let o17 = rt::get(&v_memory, rt::k(K + 15 /* turns */))?; if rt::truthy(&o17) { o17 } else { V::list(vec![]) } })? {
    let v_turn = x16;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l15.push(v_turn.clone());
    }
l15 }) } else { V::list(vec![]) };
    v_words = rt::b(B::set, &[], &[])?;
    'l19: for x18 in rt::iter(&rt::slice(&v_turns, &V::Int(-3), &V::None, &V::None)?)? {
        v_turn = x18;
        let _ = rt::method(&v_words, "update", &[rt::b(B::re_findall, &[rt::k(K + 20 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o20 = rt::get(&v_turn, rt::k(K + 21 /* user */))?; if rt::truthy(&o20) { o20 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?], &[])?;
    }
    return Ok(V::Bool(rt::meets(&v_words, &rt::g(n::G_A_PROBLEM))?));
}
static SIG__a_problem_was_spoken_of: rt::Sig = rt::Sig { name: "_a_problem_was_spoken_of", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The template with the thing in it, capitalised where it opens the sentence.
pub fn _fill(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_template = a[0].clone();
    let mut v_thing = a[1].clone();
    return Ok(rt::method(&v_template, "format", &[], &[("thing", v_thing.clone()), ("Thing", rt::add(&rt::method(&rt::slice(&v_thing, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_thing, &V::Int(1), &V::None, &V::None)?)?)])?);
}
static SIG__fill: rt::Sig = rt::Sig { name: "_fill", params: &["template", "thing"], positional: 2, vararg: false, kwarg: false };

/// An option that has not just been said, so the same question does not come twice.
pub fn _fresh(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_options = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_unseen = V::Undef;
    let mut v_pool = V::Undef;
    v_said = if rt::isa(&v_memory, &[B::dict]) { rt::join(rt::k(K + 0 /*   */), { let mut l21: Vec<V> = Vec::new();
    for x22 in rt::iter(&{ let o23 = rt::get(&v_memory, rt::k(K + 15 /* turns */))?; if rt::truthy(&o23) { o23 } else { V::list(vec![]) } })? {
    let v_turn = x22;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l21.push(rt::str(&{ let o24 = rt::get(&v_turn, rt::k(K + 17 /* bot */))?; if rt::truthy(&o24) { o24 } else { rt::k(K + 1 /*  */).clone() } }));
    }
l21 })? } else { rt::k(K + 1 /*  */).clone() };
    v_unseen = V::list({ let mut l25: Vec<V> = Vec::new();
    for x26 in rt::iter(&v_options)? {
    let v_option = x26;
    if !!rt::contains(&rt::lower(&v_said)?, &rt::lower(&v_option)?)? { continue; }
    l25.push(v_option.clone());
    }
l25 });
    v_pool = { let o27 = v_unseen.clone(); if rt::truthy(&o27) { o27 } else { rt::b(B::list, &[v_options.clone()], &[])? } };
    return Ok(rt::method(&rt::b(B::random_Random, &[if rt::isa(&v_memory, &[B::dict]) { V::int(rt::len(&{ let o28 = rt::get(&v_memory, rt::k(K + 15 /* turns */))?; if rt::truthy(&o28) { o28 } else { V::list(vec![]) } })?) } else { V::Int(0) }], &[])?, "choice", &[v_pool.clone()], &[])?);
}
static SIG__fresh: rt::Sig = rt::Sig { name: "_fresh", params: &["options", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_ATTEMPT, rt::pattern(rt::k(K + 22), &V::Int(0))?);
    rt::gset(n::G_A_THING_LEADS, rt::pattern(rt::k(K + 23), &V::Int(2))?);
    rt::gset(n::G_VERDICT, rt::pattern(rt::k(K + 24), &V::Int(2))?);
    rt::gset(n::G_POINTING, rt::b(B::frozenset, &[rt::split(rt::k(K + 25))?], &[])?);
    rt::gset(n::G_A_PROBLEM, rt::b(B::frozenset, &[rt::split(rt::k(K + 26))?], &[])?);
    rt::gset(n::G_ADVICE_MODULES, rt::b(B::frozenset, &[rt::k(K + 27).clone()], &[])?);
    rt::gset(n::G_ASK_IF_IT_HELPED, rt::k(K + 28).clone());
    rt::gset(n::G_LEADS, rt::pattern(rt::k(K + 29 /* ^(?:and|but|so|oh|ok|okay|well|right|alright)\\s+ */), &V::Int(2))?);
    rt::gset(n::G_NOT_THE_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 30 /* to for at in on with about of it that this */))?], &[])?);
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![], self::reply_for));
    rt::gset(n::G__the_thing, rt::def(&SIG__the_thing, vec![], self::_the_thing));
    rt::gset(n::G__advice_was_given, rt::def(&SIG__advice_was_given, vec![], self::_advice_was_given));
    rt::gset(n::G__a_problem_was_spoken_of, rt::def(&SIG__a_problem_was_spoken_of, vec![], self::_a_problem_was_spoken_of));
    rt::gset(n::G__fill, rt::def(&SIG__fill, vec![], self::_fill));
    rt::gset(n::G__fresh, rt::def(&SIG__fresh, vec![], self::_fresh));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
