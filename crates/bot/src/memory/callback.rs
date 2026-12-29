//! Generated from `bot/memory/callback.py` by tools/py2rs.py.
//!
//! A question about a person the chat already holds: answer it with what the chat holds.
//!
//!     my mum is in hospital / she had a fall / she is 82 / how is she doing
//!         -> "Same as before: Falls are usually several small things adding up ..."
//!
//! A friend asked how their mum was doing, and the bot read the word "doing" as the fall it had
//! already answered and said the same paragraph again, headed "Same as before". The person was not
//! asking for the advice twice; they were asking after their mum, and the only thing the bot knows
//! about her is what they told it.
//!
//! So the reply is what the chat holds, said in one line: the person ("your mum"), what they said
//! about her ("had a fall"), her age if it was given, and the one thing a friend asks - whether
//! there is any word since. When the chat holds nobody, there is nothing to answer with and the
//! module stands down.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 298;
const K: u32 = 56028;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 24337;
    pub const G_facts: u32 = 24338;
    pub const G_earlier: u32 = 24339;
    pub const G_THE_ASK: u32 = 24340;
    pub const G_THE_NAMED_ASK: u32 = 24341;
    pub const G_THE_RELATIONS: u32 = 24342;
    pub const G_AN_AGE: u32 = 24343;
    pub const G_MOST_WORDS_OF_NEWS: u32 = 24344;
    pub const G__the_person_held: u32 = 24345;
    pub const G__the_news_about: u32 = 24346;
    pub const G__the_pronouns: u32 = 24347;
    pub const G__the_ask: u32 = 24348;
    pub const G_IN_A_MEDICAL_EPISODE: u32 = 24349;
    pub const G_EPISODE_TURNS: u32 = 24350;
    pub const G__a_medical_episode: u32 = 24351;
    pub const G_reply_for: u32 = 24352;
    pub const G_claims: u32 = 24353;
    pub const G__choose: u32 = 24354;
}


/// (relation, name, age) for the person the chat holds last, or None.
pub fn _the_person_held(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_held = V::Undef;
    let mut v_one = V::Undef;
    let mut v_relation = V::Undef;
    let mut v_name = V::Undef;
    let mut v_age = V::Undef;
    let mut v_named = V::Undef;
    let mut v_line = V::Undef;
    let mut v_found = V::Undef;
    let mut v_word = V::Undef;
    let _ = rt::import_from(crate::memory::ID, "others")?;
    v_held = V::list({ let mut l1: Vec<V> = Vec::new();
    for x2 in rt::iter(&{ let o3 = crate::memory::others(&[v_memory.clone()])?; if rt::truthy(&o3) { o3 } else { V::list(vec![]) } })? {
    let v_one = x2;
    if !rt::isa(&v_one, &[B::dict]) { continue; }
    l1.push(v_one.clone());
    }
l1 });
    'l5: for x4 in rt::iter(&rt::b(B::reversed, &[v_held.clone()], &[])?)? {
        v_one = x4;
        v_relation = rt::lower(&rt::strip(&rt::str(&{ let o6 = rt::get(&v_one, rt::k(K + 1 /* who */))?; if rt::truthy(&o6) { o6 } else { rt::k(K + 0 /*  */).clone() } }))?)?;
        if !rt::truthy(&v_relation) {
            continue 'l5;
        }
        v_name = rt::strip(&rt::str(&{ let o7 = rt::get(&v_one, rt::k(K + 2 /* name */))?; if rt::truthy(&o7) { o7 } else { rt::k(K + 0 /*  */).clone() } }))?;
        v_age = rt::get(&v_one, rt::k(K + 3 /* age */))?;
        return Ok(V::tuple(vec![v_relation.clone(), v_name.clone(), v_age.clone()]));
    }
    v_named = V::list(vec![]);
    'l9: for x8 in rt::iter(&crate::memory::holds::lines(&[v_memory.clone()])?)? {
        v_line = x8;
        'l11: for x10 in rt::iter(&rt::b(B::re_finditer, &[rt::k(K + 4 /* \\b(?:my|our)\\s+([a-z]{3,})\\b */).clone(), rt::lower(&rt::str(&v_line))?], &[])?)? {
            v_found = x10;
            v_word = rt::method(&v_found, "group", &[V::Int(1)], &[])?;
            if (rt::contains(&rt::g(n::G_THE_RELATIONS), &v_word)? && !rt::contains(&v_named, &v_word)?) {
                let _ = rt::method(&v_named, "append", &[v_word.clone()], &[])?;
            }
        }
    }
    if rt::eq(&V::int(rt::len(&v_named)?), &V::Int(1)) {
        return Ok(V::tuple(vec![rt::index(&v_named, &V::Int(0))?, rt::k(K + 0 /*  */).clone(), V::None]));
    }
    if rt::truthy(&v_named) {
        return Ok(V::tuple(vec![rt::index(&v_named, &V::Int(-1))?, rt::k(K + 0 /*  */).clone(), V::None]));
    }
    return Ok(V::None);
}
static SIG__the_person_held: rt::Sig = rt::Sig { name: "_the_person_held", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// What an earlier line said about them, with the person taken off the front.
///
/// "she had a fall" becomes "had a fall", and "my mum is in hospital" becomes "is in hospital":
/// both read on from "your mum", so the reply can say the one thing the chat holds without
/// quoting the line back at them.
pub fn _the_news_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_relation = a[1].clone();
    let mut v_name = a[2].clone();
    let mut v_words = V::Undef;
    let mut v_line = V::Undef;
    let mut v_low = V::Undef;
    let mut v_word = V::Undef;
    let mut v_found = V::Undef;
    let mut v_rest = V::Undef;
    v_words = rt::add(&rt::add(&V::list(vec![v_relation.clone()]), &if rt::truthy(&v_name) { V::list(vec![v_name.clone()]) } else { V::list(vec![]) })?, &rt::b(B::list, &[self::_the_pronouns(&[v_relation.clone()])?], &[])?)?;
    'l13: for x12 in rt::iter(&rt::b(B::reversed, &[crate::memory::holds::lines(&[v_memory.clone()])?], &[])?)? {
        v_line = x12;
        v_low = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&v_line))?)?], &[])?;
        if (rt::contains(&v_low, rt::k(K + 6 /* ? */))? || !rt::truthy(&v_low)) {
            continue 'l13;
        }
        'l15: for x14 in rt::iter(&v_words)? {
            v_word = x14;
            v_found = rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 7 /* \\b(?:my|our|the)?\\s* */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 8 /* \\b */))?, v_low.clone()], &[])?;
            if !rt::truthy(&v_found) {
                continue 'l15;
            }
            v_rest = rt::method(&rt::slice(&v_low, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?, "strip", &[rt::k(K + 9 /*  ,.;:!- */).clone()], &[])?;
            if (!rt::truthy(&v_rest) || rt::gt(&V::int(rt::len(&rt::split(&v_rest)?)?), &rt::g(n::G_MOST_WORDS_OF_NEWS))?) {
                continue 'l15;
            }
            if rt::truthy(&rt::method(&rt::g(n::G_AN_AGE), "search", &[v_rest.clone()], &[])?) {
                continue 'l15;
            }
            if rt::contains(rt::k(K + 10), &rt::index(&rt::split(&v_rest)?, &V::Int(0))?)? {
                return Ok(rt::method(&v_rest, "rstrip", &[rt::k(K + 11 /* . */).clone()], &[])?);
            }
        }
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__the_news_about: rt::Sig = rt::Sig { name: "_the_news_about", params: &["memory", "relation", "name"], positional: 3, vararg: false, kwarg: false };

pub fn _the_pronouns(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_relation = a[0].clone();
    if rt::contains(&rt::g(crate::memory::facts::n::G_HE), &v_relation)? {
        return Ok(rt::k(K + 12).clone());
    }
    if rt::contains(&rt::g(crate::memory::facts::n::G_SHE), &v_relation)? {
        return Ok(rt::k(K + 13).clone());
    }
    return Ok(rt::k(K + 14).clone());
}
static SIG__the_pronouns: rt::Sig = rt::Sig { name: "_the_pronouns", params: &["relation"], positional: 1, vararg: false, kwarg: false };

/// (relation, name, age) for the person the line asks about, or None.
pub fn _the_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_match = V::Undef;
    let mut v_held = V::Undef;
    let mut v_pointed = V::Undef;
    let mut v_wanted = V::Undef;
    let mut v_word = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    v_said = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o16 = v_text.clone(); if rt::truthy(&o16) { o16 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    v_match = rt::method(&rt::g(n::G_THE_ASK), "match", &[v_said.clone()], &[])?;
    if rt::truthy(&v_match) {
        v_held = self::_the_person_held(&[v_memory.clone()])?;
        if !rt::truthy(&v_held) {
            return Ok(rt::k(K + 0 /*  */).clone());
        }
        v_pointed = { let o19 = rt::method(&v_match, "group", &[rt::k(K + 1 /* who */).clone()], &[])?; if rt::truthy(&o19) { o19 } else { { let o18 = rt::method(&v_match, "group", &[rt::k(K + 16 /* been */).clone()], &[])?; if rt::truthy(&o18) { o18 } else { { let o17 = rt::method(&v_match, "group", &[rt::k(K + 15 /* better */).clone()], &[])?; if rt::truthy(&o17) { o17 } else { rt::k(K + 0 /*  */).clone() } } } } } };
        if rt::contains(rt::k(K + 17), &v_pointed)? {
            v_wanted = if rt::eq_str(&v_pointed, "he") { rt::k(K + 18 /* he */).clone() } else { rt::k(K + 19 /* she */).clone() };
            if !rt::eq(&rt::index(&self::_the_pronouns(&[rt::index(&v_held, &V::Int(0))?])?, &V::Int(0))?, &v_wanted) {
                return Ok(rt::k(K + 0 /*  */).clone());
            }
        }
        return Ok(v_held.clone());
    }
    v_match = rt::method(&rt::g(n::G_THE_NAMED_ASK), "match", &[v_said.clone()], &[])?;
    if rt::truthy(&v_match) {
        v_word = rt::strip(&{ let o22 = rt::method(&v_match, "group", &[rt::k(K + 1 /* who */).clone()], &[])?; if rt::truthy(&o22) { o22 } else { { let o21 = rt::method(&v_match, "group", &[rt::k(K + 21 /* news */).clone()], &[])?; if rt::truthy(&o21) { o21 } else { { let o20 = rt::method(&v_match, "group", &[rt::k(K + 20 /* went */).clone()], &[])?; if rt::truthy(&o20) { o20 } else { rt::k(K + 0 /*  */).clone() } } } } } })?;
        if !rt::contains(&rt::g(n::G_THE_RELATIONS), &v_word)? {
            return Ok(rt::k(K + 0 /*  */).clone());
        }
        v_held = self::_the_person_held(&[v_memory.clone()])?;
        if !rt::truthy(&v_held) {
            return Ok(rt::k(K + 0 /*  */).clone());
        }
        if !rt::contains(&V::tuple(vec![v_word.clone(), rt::method(&v_word, "rstrip", &[rt::k(K + 22 /* s */).clone()], &[])?]), &rt::index(&v_held, &V::Int(0))?)? {
            return Ok(rt::k(K + 0 /*  */).clone());
        }
        return Ok(v_held.clone());
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__the_ask: rt::Sig = rt::Sig { name: "_the_ask", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether a turn the chat holds is a stay, an operation or a move into care.
pub fn _a_medical_episode(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_line = V::Undef;
    'l24: for x23 in rt::iter(&rt::slice(&crate::memory::holds::lines(&[v_memory.clone()])?, &rt::neg(&rt::g(n::G_EPISODE_TURNS))?, &V::None, &V::None)?)? {
        v_line = x23;
        if rt::truthy(&rt::method(&rt::g(n::G_IN_A_MEDICAL_EPISODE), "search", &[rt::str(&v_line)], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_medical_episode: rt::Sig = rt::Sig { name: "_a_medical_episode", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// What the chat holds about the person the line asks after, or "".
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_held = V::Undef;
    let mut v_relation = V::Undef;
    let mut v_name = V::Undef;
    let mut v_age = V::Undef;
    let mut v_who = V::Undef;
    let mut v_news = V::Undef;
    let mut v_since = V::Undef;
    let mut v_pool = V::Undef;
    if (!rt::isa(&v_memory, &[B::dict]) || !rt::truthy(&crate::memory::holds::there_is_one(&[v_memory.clone()])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if (rt::truthy(&self::_a_medical_episode(&[v_memory.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G_IN_A_MEDICAL_EPISODE), "search", &[rt::str(&{ let o25 = v_text.clone(); if rt::truthy(&o25) { o25 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_held = self::_the_ask(&[v_text.clone(), v_memory.clone()])?;
    if !rt::truthy(&v_held) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    let w26 = v_held.clone();
    let u26 = rt::unpack(&w26, 3)?;
    v_relation = u26[0].clone();
    v_name = u26[1].clone();
    v_age = u26[2].clone();
    v_who = if rt::truthy(&v_name) { rt::method(&v_name, "capitalize", &[], &[])? } else { rt::add(rt::k(K + 23 /* your  */), &v_relation)? };
    v_news = self::_the_news_about(&[v_memory.clone(), v_relation.clone(), v_name.clone()])?;
    if (rt::truthy(&v_age) && rt::truthy(&v_news) && rt::truthy(&rt::b(B::re_fullmatch, &[rt::add(&rt::add(rt::k(K + 24 /* (?:is|was)\\s+ */), &rt::b(B::re_escape, &[rt::str(&v_age)], &[])?)?, rt::k(K + 25 /* (?:\\s+years?\\s+old)? */))?, v_news.clone()], &[])?)) {
        v_news = rt::k(K + 0 /*  */).clone();
    }
    v_since = rt::k(K + 26).clone();
    if rt::truthy(&v_news) {
        v_pool = V::tuple(vec![rt::add(&rt::add(rt::k(K + 27 /* You said {who}  */), &v_news)?, rt::k(K + 28 /* . {since} */))?, rt::add(&rt::add(rt::k(K + 29 /* Last you said, {who}  */), &v_news)?, rt::k(K + 28 /* . {since} */))?, rt::add(&rt::add(rt::k(K + 30 /* {who_cap}  */), &v_news)?, rt::k(K + 31 /* , you said. {since} */))?]);
        return Ok(self::_choose(&[V::list({ let mut l27: Vec<V> = Vec::new();
        for x28 in rt::iter(&v_pool)? {
        let v_line = x28;
        for x29 in rt::iter(&v_since)? {
        let v_ask = x29;
        l27.push(rt::method(&v_line, "format", &[], &[("who", v_who.clone()), ("who_cap", rt::method(&v_who, "capitalize", &[], &[])?), ("since", v_ask.clone())])?);
        }
        }
l27 }), v_memory.clone()])?);
    }
    if rt::truthy(&v_age) {
        v_pool = V::tuple(vec![rt::add(&rt::add(rt::k(K + 32 /* {who_cap} is  */), &rt::str(&v_age))?, rt::k(K + 33 /*  - what has {pronoun} been saying? */))?, rt::add(&rt::add(rt::k(K + 32 /* {who_cap} is  */), &rt::str(&v_age))?, rt::k(K + 34))?, rt::add(&rt::add(rt::k(K + 32 /* {who_cap} is  */), &rt::str(&v_age))?, rt::k(K + 35 /*  - has {pronoun} been in touch? */))?]);
        return Ok(self::_choose(&[V::list({ let mut l30: Vec<V> = Vec::new();
        for x31 in rt::iter(&v_pool)? {
        let v_line = x31;
        l30.push(rt::method(&v_line, "format", &[], &[("who_cap", rt::method(&v_who, "capitalize", &[], &[])?), ("pronoun", rt::index(&self::_the_pronouns(&[v_relation.clone()])?, &V::Int(0))?)])?);
        }
l30 }), v_memory.clone()])?);
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The lines this reading answers even when another module claims the turn as it comes.
///
/// "how is she doing" is a claim of `answers` - it takes the follow-up as it comes and reads
/// "doing" as the thing it last answered - so the module's own PRIORITY cannot take the turn.
/// The claim is given up only to a module that says so itself (README.md, "Interface"), and this
/// is the line where the chat holds the person being asked after.
pub fn claims(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    return Ok(V::Bool(rt::truthy(&self::reply_for(&[v_text.clone(), v_memory.clone()])?)));
}
static SIG_claims: rt::Sig = rt::Sig { name: "claims", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// One line from the pool, not one this chat has already had.
///
/// The lines are compared *as they would read*, not as they were built: the pool holds the
/// skeleton with `{who}` and `{since}` in it, so a skeleton never matched a sentence the bot had
/// already said and the whole pool counted as fresh. Two asks in a row about the same news then
/// got the same sentence word for word - "Last you said, your mum had a fall on sunday. Any news
/// since?" twice, which is the one thing a reply must never do.
pub fn _choose(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_pool = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_fresh = V::Undef;
    v_said = crate::memory::holds::the_bot_lines(&[v_memory.clone()])?;
    v_fresh = V::list({ let mut l32: Vec<V> = Vec::new();
    for x33 in rt::iter(&v_pool)? {
    let v_line = x33;
    if !!rt::contains(&v_said, &v_line)? { continue; }
    l32.push(v_line.clone());
    }
l32 });
    return Ok(rt::b(B::random_choice, &[{ let o34 = v_fresh.clone(); if rt::truthy(&o34) { o34 } else { rt::b(B::list, &[v_pool.clone()], &[])? } }], &[])?);
}
static SIG__choose: rt::Sig = rt::Sig { name: "_choose", params: &["pool", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_facts, rt::import_from(crate::memory::ID, "facts")?);
    rt::gset(n::G_earlier, rt::import_from(crate::memory::ID, "holds")?);
    rt::gset(n::G_THE_ASK, rt::pattern(rt::k(K + 36), &V::Int(2))?);
    rt::gset(n::G_THE_NAMED_ASK, rt::pattern(rt::k(K + 37), &V::Int(2))?);
    rt::gset(n::G_THE_RELATIONS, rt::bit_or(&rt::b(B::frozenset, &[rt::g_checked(crate::memory::facts::n::G_RELATIONS, "RELATIONS")?], &[])?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 38))?], &[])?)?);
    rt::gset(n::G_AN_AGE, rt::pattern(rt::k(K + 39 /* ^(?:is|was|turned|is\\s+now|just\\s+turned)\\s+\\d{1,3}\\b */), &V::Int(2))?);
    rt::gset(n::G_MOST_WORDS_OF_NEWS, V::Int(9));
    rt::gset(n::G__the_person_held, rt::def(&SIG__the_person_held, vec![], self::_the_person_held));
    rt::gset(n::G__the_news_about, rt::def(&SIG__the_news_about, vec![], self::_the_news_about));
    rt::gset(n::G__the_pronouns, rt::def(&SIG__the_pronouns, vec![], self::_the_pronouns));
    rt::gset(n::G__the_ask, rt::def(&SIG__the_ask, vec![], self::_the_ask));
    rt::gset(n::G_IN_A_MEDICAL_EPISODE, rt::pattern(rt::k(K + 40), &V::Int(2))?);
    rt::gset(n::G_EPISODE_TURNS, V::Int(6));
    rt::gset(n::G__a_medical_episode, rt::def(&SIG__a_medical_episode, vec![], self::_a_medical_episode));
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![], self::reply_for));
    rt::gset(n::G_claims, rt::def(&SIG_claims, vec![], self::claims));
    rt::gset(n::G__choose, rt::def(&SIG__choose, vec![], self::_choose));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
