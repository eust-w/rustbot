//! Generated from `bot/compose/missing_half.py` by tools/py2rs.py.
//!
//! A comparison of two ages where only one of the ages was ever given.
//!
//!     I'm 34 and my wife is 32.
//!     Am I older than my brother?
//!       "I'm not sure about that one, sorry - I'd rather not guess. A quick search online will get
//!        you a solid answer, and I can help you make sense of what you find."
//!
//! The store is right to keep the turn free - the wife's age is no answer to a brother whose age was
//! never given - but the search hedge is not true here either. Nobody's brother's age is on the web,
//! and the person is not asking the web: they are asking whether the numbers in front of them can be
//! put together, and one of the two was never said. The honest half is short and worth saying: which
//! ages the bot has, which one it has not got, and what would settle it.
//!
//! It is asked from `bot/modules/greeting.py`, last, and only in place of a hedge, so every
//! comparison the store can do with two real ages is answered by the store before this is consulted.
//!
//! What it keeps off, because a confident wrong line is worse than the hedge it replaces:
//!
//! - a group ("who is the oldest in my family", "who is older in my class"): three or more people,
//!   and no line here fits;
//! - one made thing and a person ("am i older than my car"): the two halves are a birth and a year of
//!   manufacture, which is not a sum, and "when the two were made" is false about the person;
//! - a line whose other half is somebody else's ("is he older than his cousin"): the missing age
//!   belongs to the cousin, and pointing at the son would be pointing at the wrong person;
//! - a pair of made things where the line names the year itself.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 53;
const K: u32 = 5720;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 7471;
    pub const G_A_COMPARISON: u32 = 7472;
    pub const G_A_GAP: u32 = 7473;
    pub const G_A_GROUP: u32 = 7474;
    pub const G_KIN: u32 = 7475;
    pub const G_A_PERSON_NAMED: u32 = 7476;
    pub const G_A_THING_NAMED: u32 = 7477;
    pub const G_A_SOMEONE: u32 = 7478;
    pub const G_A_THROUGH_SOMEONE: u32 = 7479;
    pub const G_A_MYSELF: u32 = 7480;
    pub const G_WITH_MINE: u32 = 7481;
    pub const G_WITHOUT_MINE: u32 = 7482;
    pub const G_BOTH_MISSING: u32 = 7483;
    pub const G_NOBODY_ELSE: u32 = 7484;
    pub const G_TWO_THINGS: u32 = 7485;
    pub const G_THEIR_AGE_ONLY: u32 = 7486;
    pub const G_HIM_OR_HER: u32 = 7487;
    pub const G_THEY_ARE_OLDER: u32 = 7488;
    pub const G_I_AM_OLDER: u32 = 7489;
    pub const G_SAME_AGE: u32 = 7490;
    pub const G__choose: u32 = 7491;
    pub const G__a_sentence: u32 = 7492;
    pub const G_FEMALE: u32 = 7493;
    pub const G_MALE: u32 = 7494;
    pub const G__fits: u32 = 7495;
    pub const G__given_beside: u32 = 7496;
    pub const G__the_ages: u32 = 7497;
    pub const G__the_known_list: u32 = 7498;
    pub const G_the_missing_half: u32 = 7499;
    pub const G___all__: u32 = 7500;
}


/// The same line for the same words, so a chat is not a slot machine.
pub fn _choose(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_pool = a[0].clone();
    let mut v_text = a[1].clone();
    return Ok(rt::index(&v_pool, &rt::rem(&rt::b(B::sum, &[rt::generator({ let mut l1: Vec<V> = Vec::new();
    for x2 in rt::iter(&v_text)? {
    let v_one = x2;
    l1.push(rt::b(B::ord, &[v_one.clone()], &[])?);
    }
l1 })], &[])?, &V::int(rt::len(&v_pool)?))?)?);
}
static SIG__choose: rt::Sig = rt::Sig { name: "_choose", params: &["pool", "text"], positional: 2, vararg: false, kwarg: false };

/// A line that may open on a lower-case name ("your mum is 70 ...") said as a sentence.
pub fn _a_sentence(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    return Ok(if rt::truthy(&v_line) { rt::add(&rt::method(&rt::index(&v_line, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_line, &V::Int(1), &V::None, &V::None)?)? } else { v_line.clone() });
}
static SIG__a_sentence: rt::Sig = rt::Sig { name: "_a_sentence", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// Whether a pronoun in the line can only be the person the store holds under `who`.
pub fn _fits(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_low = a[0].clone();
    let mut v_who = a[1].clone();
    let mut v_she = V::Undef;
    let mut v_he = V::Undef;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 0 /* \\b(?:them|they)\\b */).clone(), v_low.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    v_she = V::Bool(!rt::is_none(&rt::b(B::re_search, &[rt::k(K + 1 /* \\bher\\b|\\bshe\\b */).clone(), v_low.clone()], &[])?));
    v_he = V::Bool(!rt::is_none(&rt::b(B::re_search, &[rt::k(K + 2 /* \\bhim\\b|\\bhis\\b|\\bhe\\b */).clone(), v_low.clone()], &[])?));
    if (rt::truthy(&v_she) && !rt::truthy(&v_he)) {
        return Ok(V::Bool(rt::contains(&rt::g(n::G_FEMALE), &v_who)?));
    }
    if (rt::truthy(&v_he) && !rt::truthy(&v_she)) {
        return Ok(V::Bool(rt::contains(&rt::g(n::G_MALE), &v_who)?));
    }
    return Ok(V::Bool(true));
}
static SIG__fits: rt::Sig = rt::Sig { name: "_fits", params: &["low", "who"], positional: 2, vararg: false, kwarg: false };

/// Whether the line puts an age on this person itself ("my brother who is 40").
///
/// A line that does has no missing half to point out, while a line that gives somebody else's age
/// ("my wife is 32, am i older than my brother") still leaves the brother's missing.
pub fn _given_beside(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_low = a[0].clone();
    let mut v_who = a[1].clone();
    return Ok(V::Bool(!rt::is_none(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 3 /* \\bmy\\s+ */), &v_who)?, rt::k(K + 4 /* \\b[^.!?,]{0,16}?\\b\\d{1,3}\\b */))?, v_low.clone()], &[])?)));
}
static SIG__given_beside: rt::Sig = rt::Sig { name: "_given_beside", params: &["low", "who"], positional: 2, vararg: false, kwarg: false };

/// The ages the store holds: the person's own, and the ones they gave for other people.
pub fn _the_ages(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_mine = V::Undef;
    let mut v_user = V::Undef;
    let mut v_others = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_who = V::Undef;
    v_mine = V::None;
    v_user = { let o4 = rt::get(&v_memory, rt::k(K + 5 /* user */))?; if rt::truthy(&o4) { o4 } else { V::dict(rt::Dict::default()) } };
    let r5: Result<(), rt::Exc> = 't5: {
        if !rt::is_none(&rt::tr!('t5, rt::get(&v_user, rt::k(K + 6 /* age */)))) {
            v_mine = rt::tr!('t5, rt::b(B::int, &[rt::tr!('t5, rt::get(&v_user, rt::k(K + 6 /* age */)))], &[]));
        }
        Ok(())
    };
    if let Err(e5) = r5 {
        if e5.is(&[rt::Kind::TypeError, rt::Kind::ValueError]) {
            v_mine = V::None;
        } else
        {
        return Err(e5);
        }
    }
    v_others = V::dict(rt::Dict::default());
    'l9: for x7 in rt::iter(&{ let o8 = rt::get(&v_memory, rt::k(K + 7 /* others */))?; if rt::truthy(&o8) { o8 } else { V::list(vec![]) } })? {
        v_entry = x7;
        if (!rt::isa(&v_entry, &[B::dict]) || rt::is_none(&rt::get(&v_entry, rt::k(K + 6 /* age */))?)) {
            continue 'l9;
        }
        v_who = rt::lower(&rt::strip(&rt::str(&{ let o10 = rt::get(&v_entry, rt::k(K + 9 /* who */))?; if rt::truthy(&o10) { o10 } else { rt::k(K + 8 /*  */).clone() } }))?)?;
        if !rt::truthy(&v_who) {
            continue 'l9;
        }
        let r11: Result<(), rt::Exc> = 't11: {
            let w12 = rt::tr!('t11, rt::b(B::int, &[rt::tr!('t11, rt::get(&v_entry, rt::k(K + 6 /* age */)))], &[]));
            rt::tr!('t11, rt::set_index(&v_others, &v_who, w12));
            Ok(())
        };
        if let Err(e11) = r11 {
            if e11.is(&[rt::Kind::TypeError, rt::Kind::ValueError]) {
                continue 'l9;
            } else
            {
            return Err(e11);
            }
        }
    }
    return Ok(V::tuple(vec![v_mine.clone(), v_others.clone()]));
}
static SIG__the_ages: rt::Sig = rt::Sig { name: "_the_ages", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// "your wife at 32" out of the ages the store holds, in the order they were given. Said
/// mid-sentence, so nothing here is capitalised: a name lifted from the store is not a sentence.
pub fn _the_known_list(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_others = a[0].clone();
    let mut v_parts = V::Undef;
    let mut v_who = V::Undef;
    let mut v_age = V::Undef;
    v_parts = V::list(vec![]);
    'l14: for x13 in rt::iter(&rt::slice(&rt::b(B::list, &[rt::method(&v_others, "items", &[], &[])?], &[])?, &V::None, &V::Int(2), &V::None)?)? {
        let w15 = x13;
        let u15 = rt::unpack(&w15, 2)?;
        v_who = u15[0].clone();
        v_age = u15[1].clone();
        let _ = rt::method(&v_parts, "append", &[rt::add(&rt::add(&rt::add(rt::k(K + 10 /* your  */), &v_who)?, rt::k(K + 11 /*  at  */))?, &rt::str(&v_age))?], &[])?;
    }
    if rt::eq(&V::int(rt::len(&v_parts)?), &V::Int(2)) {
        return Ok(rt::add(&rt::add(&rt::index(&v_parts, &V::Int(0))?, rt::k(K + 12 /*  and  */))?, &rt::index(&v_parts, &V::Int(1))?)?);
    }
    if !rt::truthy(&v_parts) {
        return Ok(rt::k(K + 13 /* nothing */).clone());
    }
    return Ok(rt::index(&v_parts, &V::Int(0))?);
}
static SIG__the_known_list: rt::Sig = rt::Sig { name: "_the_known_list", params: &["others"], positional: 1, vararg: false, kwarg: false };

/// The age comparison said plainly when one of its two ages was never given, else "".
pub fn the_missing_half(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_low = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_others = V::Undef;
    let mut v_named = V::Undef;
    let mut v_one = V::Undef;
    let mut v_things = V::Undef;
    let mut v_unknown = V::Undef;
    let mut v_theirs = V::Undef;
    let mut v_fits = V::Undef;
    let mut v_who = V::Undef;
    let mut v_their_age = V::Undef;
    v_low = rt::method(rt::k(K + 14 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o16 = v_text.clone(); if rt::truthy(&o16) { o16 } else { rt::k(K + 8 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_low) || !rt::truthy(&rt::method(&rt::g(n::G_A_COMPARISON), "search", &[v_low.clone()], &[])?)) {
        return Ok(rt::k(K + 8 /*  */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_GAP), "search", &[v_low.clone()], &[])?) {
        return Ok(rt::k(K + 8 /*  */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_GROUP), "search", &[v_low.clone()], &[])?) {
        return Ok(rt::k(K + 8 /*  */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_THROUGH_SOMEONE), "search", &[v_low.clone()], &[])?) {
        return Ok(rt::k(K + 8 /*  */).clone());
    }
    let w17 = self::_the_ages(&[v_memory.clone()])?;
    let u17 = rt::unpack(&w17, 2)?;
    v_mine = u17[0].clone();
    v_others = u17[1].clone();
    v_named = V::list(vec![]);
    'l19: for x18 in rt::iter(&rt::method(&rt::g(n::G_A_PERSON_NAMED), "findall", &[v_low.clone()], &[])?)? {
        v_one = x18;
        v_one = rt::lower(&v_one)?;
        if !rt::contains(&v_named, &v_one)? {
            let _ = rt::method(&v_named, "append", &[v_one.clone()], &[])?;
        }
    }
    v_things = V::list(vec![]);
    'l21: for x20 in rt::iter(&rt::method(&rt::g(n::G_A_THING_NAMED), "findall", &[v_low.clone()], &[])?)? {
        v_one = x20;
        v_one = rt::lower(&v_one)?;
        if (!rt::contains(&rt::g(n::G_KIN), &v_one)? && !rt::contains(&v_things, &v_one)?) {
            let _ = rt::method(&v_things, "append", &[v_one.clone()], &[])?;
        }
    }
    if rt::truthy(&v_named) {
        v_unknown = V::list({ let mut l22: Vec<V> = Vec::new();
        for x23 in rt::iter(&v_named)? {
        let v_one = x23;
        if !(!rt::contains(&v_others, &v_one)? && !rt::truthy(&self::_given_beside(&[v_low.clone(), v_one.clone()])?)) { continue; }
        l22.push(v_one.clone());
        }
l22 });
        if !rt::truthy(&v_unknown) {
            return Ok(rt::k(K + 8 /*  */).clone());
        }
        v_theirs = rt::add(rt::k(K + 10 /* your  */), &rt::index(&v_unknown, &V::Int(0))?)?;
        if rt::truthy(&v_things) {
            return Ok(rt::k(K + 8 /*  */).clone());
        }
        if !rt::is_none(&v_mine) {
            return Ok(rt::method(&self::_choose(&[rt::g(n::G_WITH_MINE), v_low.clone()])?, "format", &[], &[("mine", rt::str(&v_mine)), ("theirs", v_theirs.clone())])?);
        }
        if rt::truthy(&v_others) {
            return Ok(rt::method(&self::_choose(&[rt::g(n::G_BOTH_MISSING), v_low.clone()])?, "format", &[], &[("known", self::_the_known_list(&[v_others.clone()])?), ("theirs", v_theirs.clone())])?);
        }
        return Ok(self::_a_sentence(&[rt::method(&self::_choose(&[rt::g(n::G_WITHOUT_MINE), v_low.clone()])?, "format", &[], &[("theirs", v_theirs.clone())])?])?);
    }
    if rt::truthy(&v_things) {
        if (rt::ge(&V::int(rt::len(&v_things)?), &V::Int(2))? && !rt::truthy(&rt::method(&rt::g(n::G_A_SOMEONE), "search", &[v_low.clone()], &[])?)) {
            if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 15 /* \\b\\d{4}\\b|\\b(?:19|20)\\d\\d\\b */).clone(), v_low.clone()], &[])?) {
                return Ok(rt::k(K + 8 /*  */).clone());
            }
            return Ok(self::_a_sentence(&[self::_choose(&[rt::g(n::G_TWO_THINGS), v_low.clone()])?])?);
        }
        return Ok(rt::k(K + 8 /*  */).clone());
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_A_SOMEONE), "search", &[v_low.clone()], &[])?) {
        if (rt::truthy(&v_others) && !rt::is_none(&v_mine)) {
            return Ok(rt::k(K + 8 /*  */).clone());
        }
        if !rt::is_none(&v_mine) {
            return Ok(self::_a_sentence(&[rt::method(&self::_choose(&[rt::g(n::G_NOBODY_ELSE), v_low.clone()])?, "format", &[], &[("mine", rt::str(&v_mine))])?])?);
        }
        return Ok(rt::k(K + 8 /*  */).clone());
    }
    if !rt::truthy(&v_others) {
        return Ok(rt::k(K + 8 /*  */).clone());
    }
    v_fits = V::list({ let mut l24: Vec<V> = Vec::new();
    for x25 in rt::iter(&v_others)? {
    let v_who = x25;
    if !rt::truthy(&self::_fits(&[v_low.clone(), v_who.clone()])?) { continue; }
    l24.push(v_who.clone());
    }
l24 });
    if (rt::is_none(&v_mine) && rt::eq(&V::int(rt::len(&v_fits)?), &V::Int(1))) {
        v_who = rt::index(&v_fits, &V::Int(0))?;
        return Ok(self::_a_sentence(&[rt::method(&self::_choose(&[rt::g(n::G_THEIR_AGE_ONLY), v_low.clone()])?, "format", &[], &[("theirs", rt::add(rt::k(K + 10 /* your  */), &v_who)?), ("their_age", rt::str(&rt::index(&v_others, &v_who)?))])?])?);
    }
    if (!rt::is_none(&v_mine) && rt::eq(&V::int(rt::len(&v_fits)?), &V::Int(1))) {
        v_who = rt::index(&v_fits, &V::Int(0))?;
        v_their_age = rt::index(&v_others, &v_who)?;
        v_theirs = rt::add(rt::k(K + 10 /* your  */), &v_who)?;
        if rt::eq(&v_their_age, &v_mine) {
            return Ok(rt::method(&self::_choose(&[rt::g(n::G_SAME_AGE), v_low.clone()])?, "format", &[], &[("mine", rt::str(&v_mine))])?);
        }
        if rt::gt(&v_their_age, &v_mine)? {
            return Ok(rt::method(&self::_choose(&[rt::g(n::G_THEY_ARE_OLDER), v_low.clone()])?, "format", &[], &[("Theirs", rt::add(&rt::method(&rt::index(&v_theirs, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_theirs, &V::Int(1), &V::None, &V::None)?)?), ("their_age", rt::str(&v_their_age)), ("mine", rt::str(&v_mine))])?);
        }
        return Ok(self::_a_sentence(&[rt::method(&self::_choose(&[rt::g(n::G_I_AM_OLDER), v_low.clone()])?, "format", &[], &[("theirs", v_theirs.clone()), ("their_age", rt::str(&v_their_age)), ("mine", rt::str(&v_mine))])?])?);
    }
    return Ok(self::_a_sentence(&[rt::method(&self::_choose(&[rt::g(n::G_HIM_OR_HER), v_low.clone()])?, "format", &[], &[("known", self::_the_known_list(&[v_others.clone()])?)])?])?);
}
static SIG_the_missing_half: rt::Sig = rt::Sig { name: "the_missing_half", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_A_COMPARISON, rt::pattern(rt::k(K + 16), &V::Int(2))?);
    rt::gset(n::G_A_GAP, rt::pattern(rt::k(K + 17 /* \\bhow\\s+(?:much|many\\s+years)\\s+(?:older|younger)\\b */), &V::Int(2))?);
    rt::gset(n::G_A_GROUP, rt::pattern(rt::k(K + 18), &V::Int(2))?);
    rt::gset(n::G_KIN, rt::k(K + 19).clone());
    rt::gset(n::G_A_PERSON_NAMED, rt::pattern(&rt::add(&rt::add(rt::k(K + 20 /* \\b(?:my|our)\\s+( */), &rt::method(rt::k(K + 21 /* | */), "join", &[rt::g_checked(n::G_KIN, "KIN")?], &[])?)?, rt::k(K + 22 /* )(?:'s|s')?\\b */))?, &V::Int(2))?);
    rt::gset(n::G_A_THING_NAMED, rt::pattern(rt::k(K + 23 /* \\bmy\\s+([a-z][a-z'-]+)\\b */), &V::Int(2))?);
    rt::gset(n::G_A_SOMEONE, rt::pattern(rt::k(K + 24 /* \\b(?:him|her|them|they|he|she)\\b */), &V::Int(2))?);
    rt::gset(n::G_A_THROUGH_SOMEONE, rt::pattern(rt::k(K + 25 /* \\b(?:his|hers|her|their|theirs|its)\\s+[a-z][a-z'-]+ */), &V::Int(2))?);
    rt::gset(n::G_A_MYSELF, rt::pattern(rt::k(K + 26 /* \\b(?:i|i'm|im|me|my|mine|myself|we|us|our)\\b */), &V::Int(2))?);
    rt::gset(n::G_WITH_MINE, rt::k(K + 27).clone());
    rt::gset(n::G_WITHOUT_MINE, rt::k(K + 28).clone());
    rt::gset(n::G_BOTH_MISSING, rt::k(K + 29).clone());
    rt::gset(n::G_NOBODY_ELSE, rt::k(K + 30).clone());
    rt::gset(n::G_TWO_THINGS, rt::k(K + 31).clone());
    rt::gset(n::G_THEIR_AGE_ONLY, rt::k(K + 32).clone());
    rt::gset(n::G_HIM_OR_HER, rt::k(K + 33).clone());
    rt::gset(n::G_THEY_ARE_OLDER, rt::k(K + 34).clone());
    rt::gset(n::G_I_AM_OLDER, rt::k(K + 35).clone());
    rt::gset(n::G_SAME_AGE, rt::k(K + 36).clone());
    rt::gset(n::G__choose, rt::def(&SIG__choose, vec![], self::_choose));
    rt::gset(n::G__a_sentence, rt::def(&SIG__a_sentence, vec![], self::_a_sentence));
    rt::gset(n::G_FEMALE, rt::b(B::frozenset, &[rt::split(rt::k(K + 37))?], &[])?);
    rt::gset(n::G_MALE, rt::b(B::frozenset, &[rt::split(rt::k(K + 38))?], &[])?);
    rt::gset(n::G__fits, rt::def(&SIG__fits, vec![], self::_fits));
    rt::gset(n::G__given_beside, rt::def(&SIG__given_beside, vec![], self::_given_beside));
    rt::gset(n::G__the_ages, rt::def(&SIG__the_ages, vec![], self::_the_ages));
    rt::gset(n::G__the_known_list, rt::def(&SIG__the_known_list, vec![], self::_the_known_list));
    rt::gset(n::G_the_missing_half, rt::def(&SIG_the_missing_half, vec![], self::the_missing_half));
    rt::gset(n::G___all__, rt::k(K + 39).clone());
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
