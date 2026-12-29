//! Generated from `bot/modules/their_life.py` by tools/py2rs.py.
//!
//! A fact about the person's own life, said on its own, gets its own turn.
//!
//! People drop the shape of their life into a conversation while it is about something else:
//! "we live near the park", "i live in a flat", "we rent", "we have a dog", "i've got two cats".
//! Said mid-thread, none of them is a detail of the answer before it, and today two things can
//! happen instead of an answer to it:
//!
//! - after a knowledge answer, the rest of that answer is handed over again: "my laptop broke"
//!   then "we live near the park" is answered "If there is no light on the charger at all, try
//!   another socket and cable" (bot/modules/greeting.py, `the_step_they_have_not_had`, whose
//!   `A_DETAIL_OF_IT` matches any "in/near/on the X" - the intended line there, "its fine in the
//!   kitchen", has no subject of its own, and "we live" does);
//! - the thread decides the entry: "my back hurts" then "we have a dog" is answered about a dog
//!   in pain, which the person never said;
//!
//! and a fact with nothing else in the line is only nodded back ("Noted: you have a sister and a
//! brother.", "Noted: you're 34." - the `FRAMES` receipt in bot/memory/ack.py, which knows the fact
//! and has nothing to say about it).
//!
//! What a friend does with any of these is take the fact in and ask the one thing about it. That is
//! all this module does, for the five shapes of ordinary life that turn up this way - where they
//! live, the animals in the house, the brothers and sisters they have, how old they are, and a
//! plain detail about somebody else in their life - so a person who mentions their dog is not
//! answered about their back, and a person who mentions their sister is not handed their own
//! sentence back. The last of those is the same fault one person out: "my mum is 71" and "my wife
//! works three days a week" were said back as "Noted: your mum is 71." by the composer, which knows
//! the fact and has nothing to say about it, and a question about the person who was mentioned is
//! what a friend asks.
//!
//! What a friend does with "we live near the park" is take the fact in and ask the one thing about
//! it. That is all this module does, for the two shapes of ordinary life that turn up this way -
//! where they live, and the animals in the house - so a person who mentions their dog is not left
//! with the answer to their back.
//!
//! Only a whole line is one of these facts: a line that goes on to say something else ("we have a
//! dog that keeps barking at the postman", "we live near the park and the gate is broken") keeps
//! the reading it has. A line in a heavy thread, or one carrying a symptom or a loss, is not a
//! fact about the shape of their life, and stands this down.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 498;
const K: u32 = 73140;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 38916;
    pub const G_PRIORITY: u32 = 38917;
    pub const G__PLACES: u32 = 38918;
    pub const G__ONE_PET: u32 = 38919;
    pub const G__PETS: u32 = 38920;
    pub const G__NUMBER_WORDS: u32 = 38921;
    pub const G__NOT_A_SHAPE: u32 = 38922;
    pub const G__STORY: u32 = 38923;
    pub const G__TONE: u32 = 38924;
    pub const G__LIVE: u32 = 38925;
    pub const G__PLACE_KINDS: u32 = 38926;
    pub const G__PET: u32 = 38927;
    pub const G__SIBLINGS: u32 = 38928;
    pub const G__SIBLING_LINES: u32 = 38929;
    pub const G__AGE: u32 = 38930;
    pub const G__NOT_AN_AGE: u32 = 38931;
    pub const G__AGE_LINES: u32 = 38932;
    pub const G__RELATION: u32 = 38933;
    pub const G__SOMEONE: u32 = 38934;
    pub const G__SOMEONE_WORK: u32 = 38935;
    pub const G__SOMEONE_HOURS: u32 = 38936;
    pub const G__SOMEONE_AGE: u32 = 38937;
    pub const G__AGE_READ_ELSEWHERE: u32 = 38938;
    pub const G__SOMEONE_KIDS: u32 = 38939;
    pub const G__HER: u32 = 38940;
    pub const G__HIM: u32 = 38941;
    pub const G__SOMEONE_WORK_LINES: u32 = 38942;
    pub const G__SOMEONE_HOURS_LINES: u32 = 38943;
    pub const G__SOMEONE_AGE_LINES: u32 = 38944;
    pub const G__SOMEONE_KIDS_LINES: u32 = 38945;
    pub const G__NUMBER_WORD: u32 = 38946;
    pub const G__MORE_THAN_ONE: u32 = 38947;
    pub const G__more_than_one: u32 = 38948;
    pub const G__line: u32 = 38949;
    pub const G__a_fact_about_their_life: u32 = 38950;
    pub const G__a_detail_about_someone: u32 = 38951;
    pub const G__their_pronoun: u32 = 38952;
    pub const G__where_words: u32 = 38953;
    pub const G_respond: u32 = 38954;
    pub const G__THE_LINE_BEFORE_IS_HEAVY: u32 = 38955;
    pub const G__the_line_before: u32 = 38956;
    pub const G__the_fact: u32 = 38957;
    pub const G__the_someone_line: u32 = 38958;
    pub const G__plural: u32 = 38959;
    pub const G__pick: u32 = 38960;
}


/// True for "two", "4", "10" - the count in front of the animal, when there is one.
pub fn _more_than_one(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_num = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::strip(&rt::str(&{ let o1 = v_num.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if rt::contains(&rt::g(n::G__MORE_THAN_ONE), &v_said)? {
        return Ok(V::Bool(true));
    }
    return Ok({ let o2 = rt::method(&rt::slice(&v_said, &V::None, &V::Int(1), &V::None)?, "isdigit", &[], &[])?; if !rt::truthy(&o2) { o2 } else { V::Bool(!rt::contains(rt::k(K + 1), &v_said)?) } });
}
static SIG__more_than_one: rt::Sig = rt::Sig { name: "_more_than_one", params: &["num"], positional: 1, vararg: false, kwarg: false };

/// The line as this reader wants it: lower case, no edge punctuation, no tone on the end.
pub fn _line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_trimmed = V::Undef;
    v_said = rt::lower(&rt::strip(&rt::method(&rt::str(&{ let o3 = v_text.clone(); if rt::truthy(&o3) { o3 } else { rt::k(K + 0 /*  */).clone() } }), "replace", &[rt::k(K + 2 /* ’ */).clone(), rt::k(K + 3 /* ' */).clone()], &[])?)?)?;
    v_said = rt::method(&v_said, "strip", &[rt::k(K + 4 /*  .,!;:-\"' */).clone()], &[])?;
    v_said = rt::b(B::re_sub, &[rt::k(K + 5 /* \\s+ */).clone(), rt::k(K + 6 /*   */).clone(), v_said.clone()], &[])?;
    'l4: loop {
        v_trimmed = rt::method(&rt::g(n::G__TONE), "sub", &[rt::k(K + 0 /*  */).clone(), v_said.clone()], &[])?;
        if rt::eq(&v_trimmed, &v_said) {
            return Ok(v_said.clone());
        }
        v_said = v_trimmed.clone();
    }
}
static SIG__line: rt::Sig = rt::Sig { name: "_line", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The kind of fact this is, or None: "place", "pet", "siblings" or "age".
pub fn _a_fact_about_their_life(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_lived = V::Undef;
    let mut v_siblings = V::Undef;
    let mut v_what = V::Undef;
    let mut v_age = V::Undef;
    let mut v_pet = V::Undef;
    let mut v_num = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_someone = V::Undef;
    let mut v_detail = V::Undef;
    if (!rt::truthy(&v_said) || rt::contains(&v_said, rt::k(K + 7 /* ? */))? || rt::truthy(&rt::method(&rt::g(n::G__NOT_A_SHAPE), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_lived = rt::method(&rt::g(n::G__LIVE), "match", &[v_said.clone()], &[])?;
    if (rt::truthy(&v_lived) && rt::truthy(&rt::method(&rt::g(n::G__PLACE_KINDS), "match", &[rt::method(&v_lived, "group", &[rt::k(K + 8 /* where */).clone()], &[])?], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__STORY), "search", &[rt::method(&v_lived, "group", &[rt::k(K + 8 /* where */).clone()], &[])?], &[])?)) {
        return Ok(rt::k(K + 9 /* place */).clone());
    }
    v_siblings = rt::method(&rt::g(n::G__SIBLINGS), "match", &[v_said.clone()], &[])?;
    if (rt::truthy(&v_siblings) && !rt::truthy(&rt::method(&rt::g(n::G__STORY), "search", &[rt::slice(&v_said, &rt::method(&v_siblings, "end", &[], &[])?, &V::None, &V::None)?], &[])?)) {
        v_what = rt::method(&rt::method(&rt::g(n::G__TONE), "sub", &[rt::k(K + 0 /*  */).clone(), rt::method(&v_siblings, "group", &[rt::k(K + 10 /* what */).clone()], &[])?], &[])?, "strip", &[rt::k(K + 11 /*  , */).clone()], &[])?;
        if rt::truthy(&v_what) {
            return Ok(rt::add(rt::k(K + 12 /* siblings: */), &v_what)?);
        }
    }
    v_age = rt::method(&rt::g(n::G__AGE), "match", &[v_said.clone()], &[])?;
    if (rt::truthy(&v_age) && !rt::truthy(&rt::method(&rt::g(n::G__NOT_AN_AGE), "search", &[v_said.clone()], &[])?) && { let c5_0 = V::Int(13); let c5_1 = rt::b(B::int, &[rt::method(&v_age, "group", &[rt::k(K + 13 /* age */).clone()], &[])?], &[])?; rt::le(&c5_0, &c5_1)? && { let c5_2 = V::Int(99); rt::le(&c5_1, &c5_2)? } }) {
        return Ok(rt::add(rt::k(K + 14 /* age: */), &rt::method(&v_age, "group", &[rt::k(K + 13 /* age */).clone()], &[])?)?);
    }
    v_pet = rt::method(&rt::g(n::G__PET), "match", &[v_said.clone()], &[])?;
    if (rt::truthy(&v_pet) && !rt::truthy(&rt::method(&rt::g(n::G__STORY), "search", &[rt::slice(&v_said, &rt::method(&v_pet, "end", &[], &[])?, &V::None, &V::None)?], &[])?)) {
        v_num = rt::strip(&{ let o6 = rt::method(&v_pet, "group", &[rt::k(K + 15 /* num */).clone()], &[])?; if rt::truthy(&o6) { o6 } else { rt::k(K + 0 /*  */).clone() } })?;
        v_kind = if rt::truthy(&self::_more_than_one(&[v_num.clone()])?) { rt::k(K + 16 /* two_pets */).clone() } else { rt::k(K + 17 /* pet */).clone() };
        return Ok(rt::add(&rt::add(&rt::add(&rt::add(&v_kind, rt::k(K + 18 /* : */))?, &v_num)?, rt::k(K + 18 /* : */))?, &rt::method(&v_pet, "group", &[rt::k(K + 17 /* pet */).clone()], &[])?)?);
    }
    v_someone = rt::method(&rt::g(n::G__SOMEONE), "match", &[v_said.clone()], &[])?;
    if rt::truthy(&v_someone) {
        v_detail = self::_a_detail_about_someone(&[rt::method(&v_someone, "group", &[rt::k(K + 19 /* rel */).clone()], &[])?, rt::method(&v_someone, "group", &[rt::k(K + 20 /* rest */).clone()], &[])?])?;
        if rt::truthy(&v_detail) {
            return Ok(rt::add(&rt::add(&rt::add(rt::k(K + 21 /* someone: */), &rt::method(&v_someone, "group", &[rt::k(K + 19 /* rel */).clone()], &[])?)?, rt::k(K + 18 /* : */))?, &v_detail)?);
        }
    }
    return Ok(V::None);
}
static SIG__a_fact_about_their_life: rt::Sig = rt::Sig { name: "_a_fact_about_their_life", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The plain detail said about somebody in their life, or None.
///
/// Three shapes, each written out as the detail the person named: "work:a bank", "hours:nights",
/// "age:71", "kids:three". Anything else about them is not this reader's - a symptom, a plan, a
/// judgement, a line with something else after the detail, and the animals or the place they live
/// in (tests/test_the_shape_of_their_life.py keeps those out of this reader). A child's age is not
/// asked here either: the composer's age bands answer it better (_AGE_READ_ELSEWHERE).
pub fn _a_detail_about_someone(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_rel = a[0].clone();
    let mut v_rest = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_worked = V::Undef;
    let mut v_hours = V::Undef;
    let mut v_age = V::Undef;
    let mut v_kids = V::Undef;
    v_said = rt::strip(&{ let o7 = v_rest.clone(); if rt::truthy(&o7) { o7 } else { rt::k(K + 0 /*  */).clone() } })?;
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    v_worked = rt::method(&rt::g(n::G__SOMEONE_WORK), "match", &[v_said.clone()], &[])?;
    if (rt::truthy(&v_worked) && !rt::truthy(&rt::method(&rt::g(n::G__STORY), "search", &[rt::method(&v_worked, "group", &[rt::k(K + 9 /* place */).clone()], &[])?], &[])?)) {
        return Ok(rt::add(rt::k(K + 22 /* work: */), &rt::strip(&rt::method(&v_worked, "group", &[rt::k(K + 9 /* place */).clone()], &[])?)?)?);
    }
    v_hours = rt::method(&rt::g(n::G__SOMEONE_HOURS), "match", &[v_said.clone()], &[])?;
    if rt::truthy(&v_hours) {
        return Ok(rt::add(rt::k(K + 23 /* hours: */), &rt::strip(&rt::method(&v_hours, "group", &[rt::k(K + 24 /* hours */).clone()], &[])?)?)?);
    }
    v_age = rt::method(&rt::g(n::G__SOMEONE_AGE), "match", &[v_said.clone()], &[])?;
    if (rt::truthy(&v_age) && { let c8_0 = V::Int(1); let c8_1 = rt::b(B::int, &[rt::method(&v_age, "group", &[rt::k(K + 13 /* age */).clone()], &[])?], &[])?; rt::le(&c8_0, &c8_1)? && { let c8_2 = V::Int(99); rt::le(&c8_1, &c8_2)? } }) {
        if !rt::contains(&rt::g(n::G__AGE_READ_ELSEWHERE), &rt::strip(&{ let o9 = v_rel.clone(); if rt::truthy(&o9) { o9 } else { rt::k(K + 0 /*  */).clone() } })?)? {
            return Ok(rt::add(rt::k(K + 14 /* age: */), &rt::str(&rt::b(B::int, &[rt::method(&v_age, "group", &[rt::k(K + 13 /* age */).clone()], &[])?], &[])?))?);
        }
    }
    v_kids = rt::method(&rt::g(n::G__SOMEONE_KIDS), "match", &[v_said.clone()], &[])?;
    if rt::truthy(&v_kids) {
        return Ok(rt::add(rt::k(K + 25 /* kids: */), &rt::strip(&rt::method(&v_kids, "group", &[rt::k(K + 15 /* num */).clone()], &[])?)?)?);
    }
    return Ok(V::None);
}
static SIG__a_detail_about_someone: rt::Sig = rt::Sig { name: "_a_detail_about_someone", params: &["rel", "rest"], positional: 2, vararg: false, kwarg: false };

/// Somebody in their life as an object: "my mum" -> "her", "my cousin" -> "them".
pub fn _their_pronoun(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_rel = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::b(B::re_sub, &[rt::k(K + 5 /* \\s+ */).clone(), rt::k(K + 6 /*   */).clone(), rt::strip(&{ let o10 = v_rel.clone(); if rt::truthy(&o10) { o10 } else { rt::k(K + 0 /*  */).clone() } })?], &[])?;
    if rt::contains(&rt::g(n::G__HER), &v_said)? {
        return Ok(rt::k(K + 26 /* her */).clone());
    }
    if rt::contains(&rt::g(n::G__HIM), &v_said)? {
        return Ok(rt::k(K + 27 /* him */).clone());
    }
    return Ok(rt::k(K + 28 /* them */).clone());
}
static SIG__their_pronoun: rt::Sig = rt::Sig { name: "_their_pronoun", params: &["rel"], positional: 1, vararg: false, kwarg: false };

/// The place said back in their own words: "near the park" -> "Near the park".
pub fn _where_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_lived = V::Undef;
    let mut v_where = V::Undef;
    v_lived = rt::method(&rt::g(n::G__LIVE), "match", &[v_said.clone()], &[])?;
    v_where = if rt::truthy(&v_lived) { rt::method(&v_lived, "group", &[rt::k(K + 8 /* where */).clone()], &[])? } else { v_said.clone() };
    return Ok(rt::add(&rt::method(&rt::slice(&v_where, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_where, &V::Int(1), &V::None, &V::None)?)?);
}
static SIG__where_words: rt::Sig = rt::Sig { name: "_where_words", params: &["said"], positional: 1, vararg: false, kwarg: false };

pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    let mut v_kind = V::Undef;
    let mut v__ = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_num = V::Undef;
    let mut v_animal = V::Undef;
    v_said = self::_line(&[v_text.clone()])?;
    v_found = self::_a_fact_about_their_life(&[v_said.clone()])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    let w11 = rt::method(&v_found, "partition", &[rt::k(K + 18 /* : */).clone()], &[])?;
    let u11 = rt::unpack(&w11, 3)?;
    v_kind = u11[0].clone();
    v__ = u11[1].clone();
    v_rest = u11[2].clone();
    if rt::contains(rt::k(K + 29), &v_kind)? {
        let p12_0 = v_rest.clone();
        let p12_1 = rt::k(K + 0 /*  */).clone();
        v_num = p12_0;
        v_animal = p12_1;
    } else {
        if rt::contains(rt::k(K + 30), &v_kind)? {
            let w13 = rt::method(&v_rest, "split", &[rt::k(K + 18 /* : */).clone(), V::Int(1)], &[])?;
            let u13 = rt::unpack(&w13, 2)?;
            v_num = u13[0].clone();
            v_animal = u13[1].clone();
        } else {
            let p14_0 = rt::k(K + 0 /*  */).clone();
            let p14_1 = rt::k(K + 0 /*  */).clone();
            v_num = p14_0;
            v_animal = p14_1;
        }
    }
    let _ = rt::import_from(crate::compose::ID, "fallback")?;
    if (rt::truthy(&crate::compose::fallback::_the_thread_is_heavy(&[v_memory.clone()])?) || rt::truthy(&crate::compose::fallback::_reads_as_heavy_news(&[v_said.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G__THE_LINE_BEFORE_IS_HEAVY), "search", &[self::_the_line_before(&[v_memory.clone()])?], &[])?)) {
        return Ok(V::None);
    }
    return Ok(self::_the_fact(&[v_kind.clone(), v_num.clone(), v_animal.clone(), v_said.clone(), v_memory.clone()])?);
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// What the person said on the turn before this one, or "" on the first turn.
pub fn _the_line_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    v_turns = V::list({ let mut l15: Vec<V> = Vec::new();
    for x16 in rt::iter(&{ let o17 = rt::get(&{ let o19 = v_memory.clone(); if rt::truthy(&o19) { o19 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 31 /* turns */))?; if rt::truthy(&o17) { o17 } else { V::list(vec![]) } })? {
    let v_turn = x16;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l15.push(v_turn.clone());
    }
l15 });
    return Ok(if rt::truthy(&v_turns) { rt::str(&{ let o20 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 32 /* user */))?; if rt::truthy(&o20) { o20 } else { rt::k(K + 0 /*  */).clone() } }) } else { rt::k(K + 0 /*  */).clone() });
}
static SIG__the_line_before: rt::Sig = rt::Sig { name: "_the_line_before", params: &["memory"], positional: 1, vararg: false, kwarg: false };

pub fn _the_fact(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_kind = a[0].clone();
    let mut v_num = a[1].clone();
    let mut v_animal = a[2].clone();
    let mut v_said = a[3].clone();
    let mut v_memory = a[4].clone();
    let mut v_what = V::Undef;
    let mut v_line = V::Undef;
    let mut v_rel = V::Undef;
    let mut v__ = V::Undef;
    let mut v_detail = V::Undef;
    let mut v_count = V::Undef;
    if rt::eq_str(&v_kind, "siblings") {
        v_what = rt::add(&rt::method(&rt::slice(&v_num, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_num, &V::Int(1), &V::None, &V::None)?)?;
        return Ok(rt::method(&self::_pick(&[rt::g(n::G__SIBLING_LINES), v_memory.clone()])?, "replace", &[rt::k(K + 34 /* {What} */).clone(), v_what.clone()], &[])?);
    }
    if rt::eq_str(&v_kind, "age") {
        v_line = self::_pick(&[rt::g(n::G__AGE_LINES), v_memory.clone()])?;
        return Ok(rt::method(&rt::method(&v_line, "replace", &[rt::k(K + 35 /* {Age} */).clone(), v_num.clone()], &[])?, "replace", &[rt::k(K + 36 /* {Next} */).clone(), rt::str(&rt::add(&rt::b(B::int, &[v_num.clone()], &[])?, &V::Int(1))?)], &[])?);
    }
    if rt::eq_str(&v_kind, "place") {
        return Ok(rt::method(&self::_pick(&[rt::g(n::G__PLACES), v_memory.clone()])?, "replace", &[rt::k(K + 37 /* {Where} */).clone(), self::_where_words(&[v_said.clone()])?], &[])?);
    }
    if rt::eq_str(&v_kind, "someone") {
        let w21 = rt::method(&v_num, "partition", &[rt::k(K + 18 /* : */).clone()], &[])?;
        let u21 = rt::unpack(&w21, 3)?;
        v_rel = u21[0].clone();
        v__ = u21[1].clone();
        v_detail = u21[2].clone();
        return Ok(self::_the_someone_line(&[v_rel.clone(), v_detail.clone(), v_memory.clone()])?);
    }
    if rt::eq_str(&v_kind, "two_pets") {
        v_line = self::_pick(&[rt::g(n::G__PETS), v_memory.clone()])?;
        v_count = rt::method(&rt::g(n::G__NUMBER_WORDS), "get", &[v_num.clone(), rt::k(K + 39 /* The */).clone()], &[])?;
        return Ok(rt::method(&v_line, "replace", &[rt::k(K + 40 /* {Pets} */).clone(), rt::add(&rt::add(&v_count, rt::k(K + 6 /*   */))?, &self::_plural(&[v_animal.clone()])?)?], &[])?);
    }
    v_line = self::_pick(&[rt::g(n::G__ONE_PET), v_memory.clone()])?;
    return Ok(rt::method(&v_line, "replace", &[rt::k(K + 41 /* {Pet} */).clone(), rt::add(&if rt::contains(rt::k(K + 42 /* aeiou */), &rt::slice(&v_animal, &V::None, &V::Int(1), &V::None)?)? { rt::k(K + 43 /* An  */).clone() } else { rt::k(K + 44 /* A  */).clone() }, &v_animal)?], &[])?);
}
static SIG__the_fact: rt::Sig = rt::Sig { name: "_the_fact", params: &["kind", "num", "animal", "said", "memory"], positional: 5, vararg: false, kwarg: false };

/// The question about the person who was mentioned: "my mum is 71" -> "71 - do you see much
/// of her?".
pub fn _the_someone_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_rel = a[0].clone();
    let mut v_detail = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_kind = V::Undef;
    let mut v__ = V::Undef;
    let mut v_said = V::Undef;
    let mut v_them = V::Undef;
    let mut v_line = V::Undef;
    let mut v_place = V::Undef;
    let mut v_num = V::Undef;
    let w22 = rt::method(&v_detail, "partition", &[rt::k(K + 18 /* : */).clone()], &[])?;
    let u22 = rt::unpack(&w22, 3)?;
    v_kind = u22[0].clone();
    v__ = u22[1].clone();
    v_said = u22[2].clone();
    v_them = self::_their_pronoun(&[v_rel.clone()])?;
    if rt::eq_str(&v_kind, "work") {
        v_line = self::_pick(&[rt::g(n::G__SOMEONE_WORK_LINES), v_memory.clone()])?;
        v_place = if rt::truthy(&rt::method(&v_line, "startswith", &[rt::k(K + 46 /* {Place} */).clone()], &[])?) { rt::method(&v_said, "capitalize", &[], &[])? } else { v_said.clone() };
        return Ok(rt::method(&rt::method(&v_line, "replace", &[rt::k(K + 46 /* {Place} */).clone(), v_place.clone()], &[])?, "replace", &[rt::k(K + 47 /* {them} */).clone(), v_them.clone()], &[])?);
    }
    if rt::eq_str(&v_kind, "hours") {
        v_line = self::_pick(&[rt::g(n::G__SOMEONE_HOURS_LINES), v_memory.clone()])?;
        return Ok(rt::method(&rt::method(&v_line, "replace", &[rt::k(K + 48 /* {Hours} */).clone(), rt::method(&v_said, "capitalize", &[], &[])?], &[])?, "replace", &[rt::k(K + 47 /* {them} */).clone(), v_them.clone()], &[])?);
    }
    if rt::eq_str(&v_kind, "age") {
        v_line = self::_pick(&[rt::g(n::G__SOMEONE_AGE_LINES), v_memory.clone()])?;
        return Ok(rt::method(&rt::method(&v_line, "replace", &[rt::k(K + 35 /* {Age} */).clone(), v_said.clone()], &[])?, "replace", &[rt::k(K + 47 /* {them} */).clone(), v_them.clone()], &[])?);
    }
    v_line = self::_pick(&[rt::g(n::G__SOMEONE_KIDS_LINES), v_memory.clone()])?;
    v_num = rt::method(&rt::g(n::G__NUMBER_WORD), "get", &[v_said.clone(), rt::method(&v_said, "capitalize", &[], &[])?], &[])?;
    return Ok(rt::method(&v_line, "replace", &[rt::k(K + 49 /* {Num} */).clone(), v_num.clone()], &[])?);
}
static SIG__the_someone_line: rt::Sig = rt::Sig { name: "_the_someone_line", params: &["rel", "detail", "memory"], positional: 3, vararg: false, kwarg: false };

/// The animal as more than one, whatever the person typed: "cat" -> "cats".
pub fn _plural(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::str(&{ let o23 = v_word.clone(); if rt::truthy(&o23) { o23 } else { rt::k(K + 0 /*  */).clone() } });
    if (rt::truthy(&rt::method(&v_said, "endswith", &[rt::k(K + 50 /* s */).clone()], &[])?) || rt::contains(rt::k(K + 51), &v_said)?) {
        return Ok(v_said.clone());
    }
    if rt::truthy(&rt::method(&v_said, "endswith", &[rt::k(K + 52 /* y */).clone()], &[])?) {
        return Ok(rt::add(&rt::slice(&v_said, &V::None, &V::Int(-1), &V::None)?, rt::k(K + 53 /* ies */))?);
    }
    return Ok(rt::add(&v_said, rt::k(K + 50 /* s */))?);
}
static SIG__plural: rt::Sig = rt::Sig { name: "_plural", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The first line of the pool this conversation has not said yet.
pub fn _pick(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_pool = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    v_said = rt::b(B::set, &[], &[])?;
    'l26: for x24 in rt::iter(&{ let o25 = rt::get(&v_memory, rt::k(K + 31 /* turns */))?; if rt::truthy(&o25) { o25 } else { V::list(vec![]) } })? {
        v_turn = x24;
        if (rt::isa(&v_turn, &[B::dict]) && rt::isa(&rt::get(&v_turn, rt::k(K + 54 /* bot */))?, &[B::str])) {
            let _ = rt::method(&v_said, "add", &[rt::strip(&rt::index(&v_turn, rt::k(K + 54 /* bot */))?)?], &[])?;
        }
    }
    'l28: for x27 in rt::iter(&v_pool)? {
        v_line = x27;
        if !rt::contains(&v_said, &v_line)? {
            return Ok(v_line.clone());
        }
    }
    return Ok(rt::index(&v_pool, &V::Int(0))?);
}
static SIG__pick: rt::Sig = rt::Sig { name: "_pick", params: &["pool", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_PRIORITY, V::Int(100));
    rt::gset(n::G__PLACES, rt::k(K + 55).clone());
    rt::gset(n::G__ONE_PET, rt::k(K + 56).clone());
    rt::gset(n::G__PETS, rt::k(K + 57).clone());
    rt::gset(n::G__NUMBER_WORDS, rt::k(K + 58).clone());
    rt::gset(n::G__NOT_A_SHAPE, rt::pattern(rt::k(K + 59), &V::Int(2))?);
    rt::gset(n::G__STORY, rt::pattern(rt::k(K + 60), &V::Int(2))?);
    rt::gset(n::G__TONE, rt::pattern(rt::k(K + 61), &V::Int(2))?);
    rt::gset(n::G__LIVE, rt::pattern(rt::k(K + 62), &V::Int(0))?);
    rt::gset(n::G__PLACE_KINDS, rt::pattern(rt::k(K + 63), &V::Int(0))?);
    rt::gset(n::G__PET, rt::pattern(rt::k(K + 64), &V::Int(0))?);
    rt::gset(n::G__SIBLINGS, rt::pattern(rt::k(K + 65), &V::Int(0))?);
    rt::gset(n::G__SIBLING_LINES, rt::k(K + 66).clone());
    rt::gset(n::G__AGE, rt::pattern(rt::k(K + 67), &V::Int(0))?);
    rt::gset(n::G__NOT_AN_AGE, rt::pattern(rt::k(K + 68), &V::Int(2))?);
    rt::gset(n::G__AGE_LINES, rt::k(K + 69).clone());
    rt::gset(n::G__RELATION, rt::k(K + 70).clone());
    rt::gset(n::G__SOMEONE, rt::pattern(&rt::add(&rt::add(rt::k(K + 71 /* ^(?P<who>my|our)\\s+(?P<rel> */), &rt::g_checked(n::G__RELATION, "_RELATION")?)?, rt::k(K + 72 /* )\\s+(?P<rest>[a-z0-9 ']+)$ */))?, &V::Int(0))?);
    rt::gset(n::G__SOMEONE_WORK, rt::pattern(rt::k(K + 73), &V::Int(0))?);
    rt::gset(n::G__SOMEONE_HOURS, rt::pattern(rt::k(K + 74), &V::Int(0))?);
    rt::gset(n::G__SOMEONE_AGE, rt::pattern(rt::k(K + 75), &V::Int(0))?);
    rt::gset(n::G__AGE_READ_ELSEWHERE, rt::b(B::frozenset, &[rt::k(K + 76).clone()], &[])?);
    rt::gset(n::G__SOMEONE_KIDS, rt::pattern(rt::k(K + 77), &V::Int(0))?);
    rt::gset(n::G__HER, rt::b(B::frozenset, &[rt::k(K + 78).clone()], &[])?);
    rt::gset(n::G__HIM, rt::b(B::frozenset, &[rt::k(K + 79).clone()], &[])?);
    rt::gset(n::G__SOMEONE_WORK_LINES, rt::k(K + 80).clone());
    rt::gset(n::G__SOMEONE_HOURS_LINES, rt::k(K + 81).clone());
    rt::gset(n::G__SOMEONE_AGE_LINES, rt::k(K + 82).clone());
    rt::gset(n::G__SOMEONE_KIDS_LINES, rt::k(K + 83).clone());
    rt::gset(n::G__NUMBER_WORD, rt::k(K + 84).clone());
    rt::gset(n::G__MORE_THAN_ONE, rt::b(B::frozenset, &[rt::k(K + 85).clone()], &[])?);
    rt::gset(n::G__more_than_one, rt::def(&SIG__more_than_one, vec![], self::_more_than_one));
    rt::gset(n::G__line, rt::def(&SIG__line, vec![], self::_line));
    rt::gset(n::G__a_fact_about_their_life, rt::def(&SIG__a_fact_about_their_life, vec![], self::_a_fact_about_their_life));
    rt::gset(n::G__a_detail_about_someone, rt::def(&SIG__a_detail_about_someone, vec![], self::_a_detail_about_someone));
    rt::gset(n::G__their_pronoun, rt::def(&SIG__their_pronoun, vec![], self::_their_pronoun));
    rt::gset(n::G__where_words, rt::def(&SIG__where_words, vec![], self::_where_words));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    rt::gset(n::G__THE_LINE_BEFORE_IS_HEAVY, rt::pattern(rt::k(K + 86), &V::Int(2))?);
    rt::gset(n::G__the_line_before, rt::def(&SIG__the_line_before, vec![], self::_the_line_before));
    rt::gset(n::G__the_fact, rt::def(&SIG__the_fact, vec![], self::_the_fact));
    rt::gset(n::G__the_someone_line, rt::def(&SIG__the_someone_line, vec![], self::_the_someone_line));
    rt::gset(n::G__plural, rt::def(&SIG__plural, vec![], self::_plural));
    rt::gset(n::G__pick, rt::def(&SIG__pick, vec![], self::_pick));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
