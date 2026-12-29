//! Generated from `bot/compose/ruledout.py` by tools/py2rs.py.
//!
//! A thing the person rules out, answered against the answer they just got.
//!
//! "not a series" after three films, "i dont like the gym" after an answer about half a plate of
//! vegetables, "not tablets" after a sleep answer. The person is steering, and what they ruled out was
//! never in the answer. What those lines got on main was the flat echo back ("Got it - not the
//! chemical stuff"), "Thanks for telling me - I'm here if you want to dig into any of that.", or a
//! wrong entry entirely: "not a diesel" reached the misfuelling card and "not tablets" the repeat
//! prescription one.
//!
//! The reply says the thing was never in the answer and hands back the stretch of it that still
//! stands, so the person can go on from there without reading the paragraph again.
//!
//! This module only reads: the choosing helper and the shrug list it avoids live in
//! `bot/compose/fallback.py` and are used here as they are, with no change to them.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 89;
const K: u32 = 7846;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 9118;
    pub const G_PUNT: u32 = 9119;
    pub const G__choose: u32 = 9120;
    pub const G_names_a_claim: u32 = 9121;
    pub const G_RULED_OUT: u32 = 9122;
    pub const G_RULED_OUT_WORDS: u32 = 9123;
    pub const G_RULED_OUT_QUALITY: u32 = 9124;
    pub const G_RULED_OUT_NOT_A_THING: u32 = 9125;
    pub const G_RULED_OUT_TAIL: u32 = 9126;
    pub const G_RULED_OUT_PREP: u32 = 9127;
    pub const G_RULED_OUT_OPENS_WITH: u32 = 9128;
    pub const G_RULED_OUT_SOFTENING: u32 = 9129;
    pub const G_RULED_OUT_KEEPS: u32 = 9130;
    pub const G_RULED_OUT_REPLIES_PLAIN: u32 = 9131;
    pub const G_RULED_OUT_REPLIES_THE: u32 = 9132;
    pub const G_A_ROW_BETWEEN_PEOPLE: u32 = 9133;
    pub const G_A_ROW_NAMES: u32 = 9134;
    pub const G_RULED_OUT_REPLIES_A_ROW: u32 = 9135;
    pub const G_RULED_OUT_CLASS: u32 = 9136;
    pub const G_RULED_OUT_INSTANCES: u32 = 9137;
    pub const G_RULED_OUT_NAMED: u32 = 9138;
    pub const G__named_picks: u32 = 9139;
    pub const G__class_of: u32 = 9140;
    pub const G__a_class_word: u32 = 9141;
    pub const G__an_answer_of_that_class: u32 = 9142;
    pub const G_RULED_OUT_KEEP_WHOLE: u32 = 9143;
    pub const G_RULED_OUT_SYMPATHY: u32 = 9144;
    pub const G_RULED_OUT_OPENING: u32 = 9145;
    pub const G_RULED_OUT_WHOLE: u32 = 9146;
    pub const G_MANNERS: u32 = 9147;
    pub const G__without_the_manners: u32 = 9148;
    pub const G_RULED_OUT_THEN_ELSE: u32 = 9149;
    pub const G_RULED_OUT_NOT_THEN_ELSE: u32 = 9150;
    pub const G_RULED_OUT_NO_THEN_ELSE: u32 = 9151;
    pub const G__ruled_out_thing: u32 = 9152;
    pub const G_RULED_OUT_PARTICLES: u32 = 9153;
    pub const G__a_row_thing: u32 = 9154;
    pub const G__names_it: u32 = 9155;
    pub const G_RULED_OUT_NO_ANSWER: u32 = 9156;
    pub const G__the_whole_answer: u32 = 9157;
    pub const G__the_standing_part: u32 = 9158;
    pub const G_CLAIM_OF_FAILURE: u32 = 9159;
    pub const G_CLAIM_SMALL: u32 = 9160;
    pub const G_CLAIM_LEADS: u32 = 9161;
    pub const G_CLAIM_CONDITION: u32 = 9162;
    pub const G_STEP_ELSEWHERE: u32 = 9163;
    pub const G_CLAIM_LEADS_IF: u32 = 9164;
    pub const G__a_claim_of_failure: u32 = 9165;
    pub const G_PET_NAMED: u32 = 9166;
    pub const G_WANTED_ONE: u32 = 9167;
    pub const G__a_pet_turned_down: u32 = 9168;
    pub const G_TITLES_IN_ANSWER: u32 = 9169;
    pub const G_KINDS_A_LIST_CAN_SWAP: u32 = 9170;
    pub const G__a_list_that_can_be_swapped: u32 = 9171;
    pub const G__rules_out_what_i_never_said: u32 = 9172;
    pub const G__ruled_out_reply: u32 = 9173;
    pub const G_reply_for: u32 = 9174;
    pub const G_takes_as_it_comes: u32 = 9175;
}


/// True when the answer offers two or more named things rather than describing them.
pub fn _named_picks(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    return Ok(V::Bool(rt::gt(&V::int(rt::len(&rt::method(&rt::g(n::G_RULED_OUT_NAMED), "findall", &[rt::str(&{ let o1 = v_answer.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)?), &V::Int(1))?));
}
static SIG__named_picks: rt::Sig = rt::Sig { name: "_named_picks", params: &["answer"], positional: 1, vararg: false, kwarg: false };

/// The classes a ruled-out word belongs to, read from the word itself.
///
/// One spelling is not one class. "not the chemical stuff" is the same class as "not chemicals"
/// with a different ending, and "not a film" is a member of the class the watching answer offers
/// as "series"/"episodes" - the answer's own suggestions are the instances, so the line names one
/// of them rather than the class.
pub fn _class_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_forms = V::Undef;
    let mut v_classes = V::Undef;
    let mut v_stem = V::Undef;
    let mut v_key = V::Undef;
    let mut v_members = V::Undef;
    v_word = rt::method(&v_word, "strip", &[rt::k(K + 1 /* ' */).clone()], &[])?;
    if !rt::truthy(&v_word) {
        return Ok(rt::b(B::frozenset, &[], &[])?);
    }
    v_forms = rt::set(vec![v_word.clone(), rt::add(&v_word, rt::k(K + 2 /* s */))?])?;
    if rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 3 /* es */).clone()], &[])?) {
        let _ = rt::method(&v_forms, "add", &[rt::slice(&v_word, &V::None, &V::Int(-2), &V::None)?], &[])?;
    }
    if rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 2 /* s */).clone()], &[])?) {
        let _ = rt::method(&v_forms, "add", &[rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?], &[])?;
    }
    v_classes = V::set({ let mut t2 = rt::Set::default();
    for x3 in rt::iter(&v_forms)? {
    let v_form = x3;
    if !rt::contains(&rt::g(n::G_RULED_OUT_CLASS), &v_form)? { continue; }
    let y2 = v_form.clone();
    rt::set_put(&mut t2, y2)?;
    }
t2 });
    if !rt::truthy(&v_classes) {
        v_stem = rt::slice(&v_word, &V::None, &V::Int(7), &V::None)?;
        if rt::ge(&V::int(rt::len(&v_stem)?), &V::Int(6))? {
            v_classes = V::set({ let mut t4 = rt::Set::default();
            for x5 in rt::iter(&rt::g(n::G_RULED_OUT_CLASS))? {
            let v_key = x5;
            if !rt::truthy(&rt::method(&v_key, "startswith", &[v_stem.clone()], &[])?) { continue; }
            let y4 = v_key.clone();
            rt::set_put(&mut t4, y4)?;
            }
t4 });
        }
    }
    if !rt::truthy(&v_classes) {
        'l7: for x6 in rt::iter(&rt::method(&rt::g(n::G_RULED_OUT_INSTANCES), "items", &[], &[])?)? {
            let w8 = x6;
            let u8 = rt::unpack(&w8, 2)?;
            v_key = u8[0].clone();
            v_members = u8[1].clone();
            if rt::meets(&v_forms, &v_members)? {
                let _ = rt::method(&v_classes, "add", &[v_key.clone()], &[])?;
            }
        }
    }
    return Ok(rt::b(B::frozenset, &[v_classes.clone()], &[])?);
}
static SIG__class_of: rt::Sig = rt::Sig { name: "_class_of", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// True when the word is one of the class names itself, in any spelling.
pub fn _a_class_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_forms = V::Undef;
    let mut v_stem = V::Undef;
    v_forms = rt::set(vec![v_word.clone(), rt::add(&v_word, rt::k(K + 2 /* s */))?])?;
    if rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 3 /* es */).clone()], &[])?) {
        let _ = rt::method(&v_forms, "add", &[rt::slice(&v_word, &V::None, &V::Int(-2), &V::None)?], &[])?;
    }
    if rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 2 /* s */).clone()], &[])?) {
        let _ = rt::method(&v_forms, "add", &[rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?], &[])?;
    }
    if rt::meets(&v_forms, &rt::g(n::G_RULED_OUT_CLASS))? {
        return Ok(V::Bool(true));
    }
    v_stem = rt::slice(&v_word, &V::None, &V::Int(7), &V::None)?;
    return Ok(V::Bool((rt::ge(&V::int(rt::len(&v_stem)?), &V::Int(6))? && { let mut r11 = false;
    'g11: for x12 in rt::iter(&rt::g(n::G_RULED_OUT_CLASS))? {
    let v_key = x12;
    if rt::truthy(&rt::method(&v_key, "startswith", &[v_stem.clone()], &[])?) { r11 = true; break 'g11; }
    }
r11 })));
}
static SIG__a_class_word: rt::Sig = rt::Sig { name: "_a_class_word", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// True when the answer names the ruled-out class or one of its members.
///
/// "not tablets" against an answer that says paracetamol, "not a thriller" against a murder
/// mystery: the answer's own suggestion is an instance of what was ruled out, and saying "that
/// one never mentions tablets at all" while handing two of them back reads as not listening.
pub fn _an_answer_of_that_class(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_thing = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_word = V::Undef;
    let mut v_classes = V::Undef;
    let mut v_key = V::Undef;
    let mut v_forms = V::Undef;
    let mut v_stem = V::Undef;
    v_said = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 4 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o13 = v_answer.clone(); if rt::truthy(&o13) { o13 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?], &[])?;
    'l15: for x14 in rt::iter(&rt::split(&rt::method(&rt::g(n::G_RULED_OUT_KEEPS), "sub", &[rt::k(K + 0 /*  */).clone(), v_thing.clone()], &[])?)?)? {
        v_word = x14;
        v_classes = self::_class_of(&[v_word.clone()])?;
        'l17: for x16 in rt::iter(&v_classes)? {
            v_key = x16;
            v_forms = rt::set(vec![v_key.clone(), rt::add(&v_key, rt::k(K + 2 /* s */))?])?;
            if rt::truthy(&rt::method(&v_key, "endswith", &[rt::k(K + 2 /* s */).clone()], &[])?) {
                let _ = rt::method(&v_forms, "add", &[rt::slice(&v_key, &V::None, &V::Int(-1), &V::None)?], &[])?;
            }
            if rt::meets(&v_forms, &v_said)? {
                return Ok(V::Bool(true));
            }
            if rt::meets(&rt::method(&rt::g(n::G_RULED_OUT_INSTANCES), "get", &[v_key.clone(), rt::b(B::frozenset, &[], &[])?], &[])?, &v_said)? {
                return Ok(V::Bool(true));
            }
            v_stem = rt::slice(&v_key, &V::None, &V::Int(7), &V::None)?;
            if (rt::ge(&V::int(rt::len(&v_stem)?), &V::Int(6))? && { let mut r18 = false;
            'g18: for x19 in rt::iter(&v_said)? {
            let v_said_word = x19;
            if rt::truthy(&rt::method(&v_said_word, "startswith", &[v_stem.clone()], &[])?) { r18 = true; break 'g18; }
            }
r18 }) {
                return Ok(V::Bool(true));
            }
        }
        if (rt::truthy(&v_classes) && !rt::truthy(&self::_a_class_word(&[v_word.clone()])?) && rt::truthy(&self::_named_picks(&[v_answer.clone()])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__an_answer_of_that_class: rt::Sig = rt::Sig { name: "_an_answer_of_that_class", params: &["answer", "thing"], positional: 2, vararg: false, kwarg: false };

/// The line with the politeness it ends on taken off.
pub fn _without_the_manners(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    return Ok(rt::strip(&rt::method(&rt::g(n::G_MANNERS), "sub", &[rt::k(K + 0 /*  */).clone(), rt::str(&{ let o20 = v_clean.clone(); if rt::truthy(&o20) { o20 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)?);
}
static SIG__without_the_manners: rt::Sig = rt::Sig { name: "_without_the_manners", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The thing a line rules out, in the person's own words, and whether it kept its "a"/"the".
pub fn _ruled_out_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_asked_for_the_other = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_patterns = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_with_determiner = V::Undef;
    let mut v_found = V::Undef;
    let mut v_words = V::Undef;
    v_clean = self::_without_the_manners(&[v_clean.clone()])?;
    v_asked_for_the_other = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_RULED_OUT_THEN_ELSE), "search", &[v_clean.clone()], &[])?));
    if rt::truthy(&v_asked_for_the_other) {
        v_clean = rt::method(&rt::method(&rt::g(n::G_RULED_OUT_THEN_ELSE), "sub", &[rt::k(K + 0 /*  */).clone(), v_clean.clone()], &[])?, "strip", &[rt::k(K + 5 /*  ,;:- */).clone()], &[])?;
    }
    if (!rt::truthy(&v_clean) || rt::gt(&V::int(rt::len(&rt::split(&v_clean)?)?), &V::Int(7))?) {
        return Ok(rt::k(K + 6).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_RULED_OUT_SOFTENING), "match", &[v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 6).clone());
    }
    let p21_0 = rt::k(K + 0 /*  */).clone();
    let p21_1 = V::Bool(false);
    v_thing = p21_0;
    v_kept = p21_1;
    v_patterns = rt::add(&rt::g(n::G_RULED_OUT), &if rt::truthy(&v_asked_for_the_other) { rt::add(&rt::g(n::G_RULED_OUT_NOT_THEN_ELSE), &rt::g(n::G_RULED_OUT_NO_THEN_ELSE))? } else { rt::k(K + 7).clone() })?;
    let mut else23 = true;
    'l23: for x22 in rt::iter(&v_patterns)? {
        let w24 = x22;
        let u24 = rt::unpack(&w24, 2)?;
        v_pattern = u24[0].clone();
        v_with_determiner = u24[1].clone();
        v_found = rt::method(&v_pattern, "match", &[v_clean.clone()], &[])?;
        if rt::truthy(&v_found) {
            let p25_0 = rt::method(&v_found, "group", &[rt::k(K + 8 /* thing */).clone()], &[])?;
            let p25_1 = v_with_determiner.clone();
            v_thing = p25_0;
            v_kept = p25_1;
            else23 = false;
            break 'l23;
        }
    }
    if else23 {
        return Ok(rt::k(K + 6).clone());
    }
    v_thing = rt::join(rt::k(K + 9 /*   */), { let mut l26: Vec<V> = Vec::new();
    for x27 in rt::iter(&rt::split(&v_thing)?)? {
    let v_word = x27;
    if !!rt::contains(&rt::g(n::G_RULED_OUT_WORDS), &v_word)? { continue; }
    l26.push(v_word.clone());
    }
l26 })?;
    v_thing = rt::method(&rt::method(&rt::g(n::G_RULED_OUT_TAIL), "sub", &[rt::k(K + 0 /*  */).clone(), v_thing.clone()], &[])?, "strip", &[rt::k(K + 10 /*  .,!?'\" */).clone()], &[])?;
    if (!rt::truthy(&v_thing) || rt::truthy(&rt::method(&rt::g(n::G_RULED_OUT_PREP), "search", &[v_thing.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_RULED_OUT_OPENS_WITH), "search", &[v_thing.clone()], &[])?)) {
        return Ok(rt::k(K + 6).clone());
    }
    if { let mut r28 = false;
    'g28: for x29 in rt::iter(&rt::split(&v_thing)?)? {
    let v_word = x29;
    if rt::contains(&rt::g(n::G_RULED_OUT_QUALITY), &v_word)? { r28 = true; break 'g28; }
    }
r28 } {
        return Ok(rt::k(K + 6).clone());
    }
    if { let mut r30 = false;
    'g30: for x31 in rt::iter(&rt::split(&v_thing)?)? {
    let v_word = x31;
    if rt::contains(&rt::g(n::G_RULED_OUT_NOT_A_THING), &v_word)? { r30 = true; break 'g30; }
    }
r30 } {
        return Ok(rt::k(K + 6).clone());
    }
    if (rt::truthy(&rt::method(&v_clean, "startswith", &[rt::k(K + 11 /* nothing */).clone()], &[])?) && { let mut r32 = false;
    'g32: for x33 in rt::iter(&rt::split(&v_thing)?)? {
    let v_word = x33;
    if rt::truthy(&crate::understanding::kinds::names_a_claim(&[v_word.clone()])?) { r32 = true; break 'g32; }
    }
r32 }) {
        return Ok(rt::k(K + 6).clone());
    }
    v_kept = V::Bool((rt::truthy(&v_kept) && rt::truthy(&rt::method(&rt::g(n::G_RULED_OUT_KEEPS), "match", &[v_thing.clone()], &[])?)));
    v_words = rt::split(&v_thing)?;
    if (rt::gt(&V::int(rt::len(&v_words)?), &V::Int(4))? || !{ let mut r34 = true;
    'g34: for x35 in rt::iter(&v_words)? {
    let v_word = x35;
    if !rt::truthy(&rt::method(&v_word, "isalpha", &[], &[])?) { r34 = false; break 'g34; }
    }
r34 }) {
        return Ok(rt::k(K + 6).clone());
    }
    return Ok(V::tuple(vec![v_thing.clone(), v_kept.clone()]));
}
static SIG__ruled_out_thing: rt::Sig = rt::Sig { name: "_ruled_out_thing", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The row in a ruled-out thing, or "" - trouble between people is how, not what.
pub fn _a_row_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_bare = V::Undef;
    let mut v_phrase = V::Undef;
    v_bare = rt::method(&rt::g(n::G_RULED_OUT_KEEPS), "sub", &[rt::k(K + 0 /*  */).clone(), rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::str(&{ let o36 = v_thing.clone(); if rt::truthy(&o36) { o36 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?], &[])?;
    if rt::contains(&rt::g(n::G_A_ROW_NAMES), &v_bare)? {
        return Ok(rt::index(&rt::g(n::G_A_ROW_NAMES), &v_bare)?);
    }
    'l38: for x37 in rt::iter(&rt::b(B::sorted, &[rt::g(n::G_A_ROW_NAMES)], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
        v_phrase = x37;
        if (rt::eq(&v_bare, &v_phrase) || rt::truthy(&rt::method(&v_bare, "startswith", &[rt::add(&v_phrase, rt::k(K + 9 /*   */))?], &[])?)) {
            return Ok(rt::index(&rt::g(n::G_A_ROW_NAMES), &v_phrase)?);
        }
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__a_row_thing: rt::Sig = rt::Sig { name: "_a_row_thing", params: &["thing"], positional: 1, vararg: false, kwarg: false };

/// True when an answer already names the thing, in any form it might be written in.
pub fn _names_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_thing = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    let mut v_carrying = V::Undef;
    let mut v_word = V::Undef;
    let mut v_forms = V::Undef;
    v_said = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 4 /* [a-z']+ */).clone(), rt::lower(&v_answer)?], &[])?], &[])?;
    v_words = rt::split(&rt::method(&rt::g(n::G_RULED_OUT_KEEPS), "sub", &[rt::k(K + 0 /*  */).clone(), v_thing.clone()], &[])?)?;
    v_carrying = V::list({ let mut l39: Vec<V> = Vec::new();
    for x40 in rt::iter(&v_words)? {
    let v_word = x40;
    if !!rt::contains(&rt::g(n::G_RULED_OUT_PARTICLES), &v_word)? { continue; }
    l39.push(v_word.clone());
    }
l39 });
    if rt::truthy(&v_carrying) {
        v_words = v_carrying.clone();
    }
    'l42: for x41 in rt::iter(&v_words)? {
        v_word = x41;
        v_forms = rt::set(vec![v_word.clone(), rt::add(&v_word, rt::k(K + 2 /* s */))?, rt::add(&v_word, rt::k(K + 3 /* es */))?, rt::add(&v_word, rt::k(K + 12 /* ing */))?, rt::add(&v_word, rt::k(K + 13 /* ed */))?])?;
        if rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 2 /* s */).clone()], &[])?) {
            let _ = rt::method(&v_forms, "add", &[rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?], &[])?;
        }
        if rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 3 /* es */).clone()], &[])?) {
            let _ = rt::method(&v_forms, "add", &[rt::slice(&v_word, &V::None, &V::Int(-2), &V::None)?], &[])?;
        }
        if rt::meets(&v_forms, &v_said)? {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__names_it: rt::Sig = rt::Sig { name: "_names_it", params: &["answer", "thing"], positional: 2, vararg: false, kwarg: false };

/// The bot's last line when it was an answer, not a nod, a question back or a shrug.
pub fn _the_whole_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    v_turns = V::list({ let mut l43: Vec<V> = Vec::new();
    for x44 in rt::iter(&{ let o45 = rt::get(&v_memory, rt::k(K + 14 /* turns */))?; if rt::truthy(&o45) { o45 } else { V::list(vec![]) } })? {
    let v_turn = x44;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l43.push(v_turn.clone());
    }
l43 });
    if !rt::truthy(&v_turns) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_last = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::str(&{ let o46 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 15 /* bot */))?; if rt::truthy(&o46) { o46 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    if (rt::lt(&V::int(rt::len(&v_last)?), &V::Int(60))? || rt::truthy(&rt::method(&v_last, "endswith", &[rt::k(K + 16 /* ? */).clone()], &[])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if { let mut r47 = false;
    'g47: for x48 in rt::iter(&rt::g(n::G_PUNT))? {
    let v_punt = x48;
    if rt::contains(&rt::lower(&v_last)?, &v_punt)? { r47 = true; break 'g47; }
    }
r47 } {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::truthy(&rt::method(&rt::lower(&v_last)?, "startswith", &[rt::g(n::G_RULED_OUT_NO_ANSWER)], &[])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_RULED_OUT_KEEP_WHOLE), "search", &[rt::lower(&v_last)?], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_RULED_OUT_SYMPATHY), "search", &[rt::lower(&v_last)?], &[])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(v_last.clone());
}
static SIG__the_whole_answer: rt::Sig = rt::Sig { name: "_the_whole_answer", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The stretch of an answer worth handing back: its first step, not the whole paragraph.
///
/// A short answer is handed back whole, because in a short answer every sentence is doing work
/// ("and don't drive yourself" is the second one). A longer one keeps its first step: the
/// lead-in is dropped ("If you want something easy and good tonight: *Groundhog Day*..."),
/// because a lead-in hands nothing back, and then the first clause long enough to carry a step.
/// "" when there is nothing short enough to be a reminder.
pub fn _the_standing_part(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_first = V::Undef;
    let mut v_head = V::Undef;
    let mut v__ = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_cut = V::Undef;
    let mut v_stretches = V::Undef;
    if rt::le(&V::int(rt::len(&v_answer)?), &rt::g(n::G_RULED_OUT_WHOLE))? {
        return Ok(rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&v_answer)?], &[])?);
    }
    v_first = rt::index(&rt::b(B::re_split, &[rt::k(K + 17 /* (?<=[.!?])\\s */).clone(), rt::strip(&v_answer)?], &[])?, &V::Int(0))?;
    let w49 = rt::method(&v_first, "partition", &[rt::k(K + 18 /* : */).clone()], &[])?;
    let u49 = rt::unpack(&w49, 3)?;
    v_head = u49[0].clone();
    v__ = u49[1].clone();
    v_tail = u49[2].clone();
    if (rt::truthy(&v_tail) && rt::le(&V::int(rt::len(&rt::split(&v_head)?)?), &V::Int(8))?) {
        v_first = v_tail.clone();
    }
    v_first = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&v_first)?], &[])?;
    if rt::le(&V::int(rt::len(&v_first)?), &rt::g(n::G_RULED_OUT_OPENING))? {
        return Ok(v_first.clone());
    }
    v_cut = rt::slice(&v_first, &V::None, &rt::g(n::G_RULED_OUT_OPENING), &V::None)?;
    v_stretches = V::list({ let mut l50: Vec<V> = Vec::new();
    for x51 in rt::iter(rt::k(K + 19))? {
    let v_mark = x51;
    if !rt::contains(&v_cut, &v_mark)? { continue; }
    l50.push(rt::method(&rt::slice(&v_cut, &V::None, &rt::method(&v_cut, "rfind", &[v_mark.clone()], &[])?, &V::None)?, "strip", &[rt::k(K + 5 /*  ,;:- */).clone()], &[])?);
    }
l50 });
    v_stretches = V::list({ let mut l52: Vec<V> = Vec::new();
    for x53 in rt::iter(&v_stretches)? {
    let v_stretch = x53;
    if !rt::ge(&V::int(rt::len(&rt::split(&v_stretch)?)?), &V::Int(4))? { continue; }
    l52.push(v_stretch.clone());
    }
l52 });
    if !rt::truthy(&v_stretches) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(rt::b(B::max, &[v_stretches.clone()], &[("key", V::Builtin(B::len))])?);
}
static SIG__the_standing_part: rt::Sig = rt::Sig { name: "_the_standing_part", params: &["answer"], positional: 1, vararg: false, kwarg: false };

/// The next part of the answer, for a line that says the answer's steps did not take.
pub fn _a_claim_of_failure(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_answer = V::Undef;
    let mut v_step = V::Undef;
    let mut v_conditional = V::Undef;
    let mut v_pool = V::Undef;
    if !rt::truthy(&rt::method(&rt::g(n::G_CLAIM_OF_FAILURE), "match", &[v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_words = rt::b(B::re_findall, &[rt::k(K + 4 /* [a-z']+ */).clone(), v_clean.clone()], &[])?;
    'l54: loop {
        if !(rt::truthy(&v_words) && rt::contains(rt::k(K + 20), &rt::index(&v_words, &V::Int(0))?)?) { break 'l54; }
        let _ = rt::method(&v_words, "pop", &[V::Int(0)], &[])?;
    }
    if (!rt::truthy(&v_words) || !{ let mut r55 = false;
    'g55: for x56 in rt::iter(&v_words)? {
    let v_word = x56;
    if rt::truthy(&crate::understanding::kinds::names_a_claim(&[v_word.clone()])?) { r55 = true; break 'g55; }
    }
r55 }) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if { let mut r57 = false;
    'g57: for x58 in rt::iter(&v_words)? {
    let v_word = x58;
    if (!rt::contains(&rt::g(n::G_CLAIM_SMALL), &v_word)? && !rt::truthy(&crate::understanding::kinds::names_a_claim(&[v_word.clone()])?)) { r57 = true; break 'g57; }
    }
r57 } {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_answer = self::_the_whole_answer(&[v_memory.clone()])?;
    if !rt::truthy(&v_answer) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::truthy(&rt::method(&rt::method(&v_answer, "rstrip", &[], &[])?, "endswith", &[rt::k(K + 16 /* ? */).clone()], &[])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    let r59: Result<(), rt::Exc> = 't59: {
        let _ = rt::tr!('t59, rt::import_from(crate::memory::repeat::ID, "_later_part"));
        v_step = rt::tr!('t59, rt::method(rt::k(K + 9 /*   */), "join", &[rt::tr!('t59, rt::split(&rt::str(&{ let o60 = rt::tr!('t59, crate::memory::repeat::_later_part(&[v_clean.clone(), v_answer.clone()])); if rt::truthy(&o60) { o60 } else { rt::k(K + 0 /*  */).clone() } })))], &[]));
        Ok(())
    };
    if let Err(e59) = r59 {
        {
            return Ok(rt::k(K + 0 /*  */).clone());
        }
    }
    if (rt::lt(&V::int(rt::len(&rt::split(&v_step)?)?), &V::Int(4))? || !rt::truthy(&v_step)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_conditional = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_CLAIM_CONDITION), "match", &[v_step.clone()], &[])?));
    if (!rt::truthy(&v_conditional) && !rt::truthy(&rt::method(&rt::g(n::G_STEP_ELSEWHERE), "search", &[v_step.clone()], &[])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_step = rt::add(&rt::method(&rt::slice(&v_step, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_step, &V::Int(1), &V::None, &V::None)?)?;
    v_pool = if rt::truthy(&v_conditional) { rt::g(n::G_CLAIM_LEADS_IF) } else { rt::g(n::G_CLAIM_LEADS) };
    return Ok(crate::compose::fallback_chain::_choose(&[V::list({ let mut l61: Vec<V> = Vec::new();
    for x62 in rt::iter(&v_pool)? {
    let v_line = x62;
    l61.push(rt::method(&v_line, "format", &[], &[("step", v_step.clone())])?);
    }
l61 }), { let o64 = v_memory.clone(); if rt::truthy(&o64) { o64 } else { V::dict(rt::Dict::default()) } }, v_clean.clone(), V::None])?);
}
static SIG__a_claim_of_failure: rt::Sig = rt::Sig { name: "_a_claim_of_failure", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the line turns down an animal the line above asked about getting one of.
pub fn _a_pet_turned_down(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_before = V::Undef;
    if !rt::truthy(&rt::method(&rt::g(n::G_PET_NAMED), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_turns = V::list({ let mut l65: Vec<V> = Vec::new();
    for x66 in rt::iter(&{ let o67 = rt::get(&v_memory, rt::k(K + 14 /* turns */))?; if rt::truthy(&o67) { o67 } else { V::list(vec![]) } })? {
    let v_turn = x66;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l65.push(v_turn.clone());
    }
l65 });
    'l69: for x68 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_turns, &V::Int(-2), &V::None, &V::None)?], &[])?)? {
        v_turn = x68;
        v_before = rt::lower(&rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::str(&{ let o70 = rt::get(&v_turn, rt::k(K + 21 /* user */))?; if rt::truthy(&o70) { o70 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?)?;
        if rt::truthy(&v_before) {
            return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_PET_NAMED), "search", &[v_before.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_WANTED_ONE), "search", &[v_before.clone()], &[])?))));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_pet_turned_down: rt::Sig = rt::Sig { name: "_a_pet_turned_down", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the answer is a list of picks and the thing ruled out is the kind in it.
pub fn _a_list_that_can_be_swapped(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_thing = a[1].clone();
    let mut v_words = V::Undef;
    v_words = rt::split(&rt::method(&rt::g(n::G_RULED_OUT_KEEPS), "sub", &[rt::k(K + 0 /*  */).clone(), rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::str(&{ let o71 = v_thing.clone(); if rt::truthy(&o71) { o71 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?], &[])?)?;
    if !{ let mut r72 = false;
    'g72: for x73 in rt::iter(&v_words)? {
    let v_word = x73;
    if rt::contains(&rt::g(n::G_KINDS_A_LIST_CAN_SWAP), &v_word)? { r72 = true; break 'g72; }
    }
r72 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::ge(&V::int(rt::len(&rt::method(&rt::g(n::G_TITLES_IN_ANSWER), "findall", &[v_answer.clone()], &[])?)?), &V::Int(2))?));
}
static SIG__a_list_that_can_be_swapped: rt::Sig = rt::Sig { name: "_a_list_that_can_be_swapped", params: &["answer", "thing"], positional: 2, vararg: false, kwarg: false };

/// The thing ruled out, whether it kept its "a"/"the", and the part that still stands.
pub fn _rules_out_what_i_never_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_answer = V::Undef;
    let mut v_opening = V::Undef;
    v_clean = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::str(&{ let o74 = v_text.clone(); if rt::truthy(&o74) { o74 } else { rt::k(K + 0 /*  */).clone() } }))?, "replace", &[rt::k(K + 22 /* ’ */).clone(), rt::k(K + 1 /* ' */).clone()], &[])?)?], &[])?;
    let w75 = self::_ruled_out_thing(&[v_clean.clone()])?;
    let u75 = rt::unpack(&w75, 2)?;
    v_thing = u75[0].clone();
    v_kept = u75[1].clone();
    if !rt::truthy(&v_thing) {
        return Ok(rt::k(K + 23).clone());
    }
    if rt::truthy(&self::_a_pet_turned_down(&[v_clean.clone(), v_memory.clone()])?) {
        return Ok(rt::k(K + 23).clone());
    }
    v_answer = self::_the_whole_answer(&[v_memory.clone()])?;
    if (!rt::truthy(&v_answer) || rt::truthy(&self::_names_it(&[v_answer.clone(), v_thing.clone()])?)) {
        return Ok(rt::k(K + 23).clone());
    }
    if rt::truthy(&self::_a_list_that_can_be_swapped(&[v_answer.clone(), v_thing.clone()])?) {
        return Ok(rt::k(K + 23).clone());
    }
    if rt::truthy(&self::_an_answer_of_that_class(&[v_answer.clone(), v_thing.clone()])?) {
        return Ok(rt::k(K + 23).clone());
    }
    v_opening = self::_the_standing_part(&[v_answer.clone()])?;
    if (!rt::truthy(&v_opening) || rt::truthy(&self::_names_it(&[v_opening.clone(), v_thing.clone()])?)) {
        return Ok(rt::k(K + 23).clone());
    }
    return Ok(V::tuple(vec![if rt::truthy(&v_kept) { v_thing.clone() } else { rt::method(&rt::g(n::G_RULED_OUT_KEEPS), "sub", &[rt::k(K + 0 /*  */).clone(), v_thing.clone()], &[])? }, v_kept.clone(), v_opening.clone()]));
}
static SIG__rules_out_what_i_never_said: rt::Sig = rt::Sig { name: "_rules_out_what_i_never_said", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// One line saying the thing just ruled out was never in the answer, and what still stands.
pub fn _ruled_out_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_clean = a[1].clone();
    let mut v_thing = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_opening = V::Undef;
    let mut v_row = V::Undef;
    let mut v_pool = V::Undef;
    let w76 = self::_rules_out_what_i_never_said(&[v_clean.clone(), v_memory.clone()])?;
    let u76 = rt::unpack(&w76, 3)?;
    v_thing = u76[0].clone();
    v_kept = u76[1].clone();
    v_opening = u76[2].clone();
    if !rt::truthy(&v_thing) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_opening = rt::add(&rt::method(&rt::slice(&v_opening, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_opening, &V::Int(1), &V::None, &V::None)?)?;
    v_row = self::_a_row_thing(&[v_thing.clone()])?;
    if rt::truthy(&v_row) {
        return Ok(crate::compose::fallback_chain::_choose(&[V::list({ let mut l77: Vec<V> = Vec::new();
        for x78 in rt::iter(&rt::g(n::G_RULED_OUT_REPLIES_A_ROW))? {
        let v_line = x78;
        l77.push(rt::method(&v_line, "format", &[], &[("thing", v_row.clone()), ("opening", v_opening.clone())])?);
        }
l77 }), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    v_pool = if rt::truthy(&v_kept) { rt::g(n::G_RULED_OUT_REPLIES_THE) } else { rt::g(n::G_RULED_OUT_REPLIES_PLAIN) };
    if (!rt::truthy(&v_kept) && rt::truthy(&rt::method(&rt::index(&rt::split(&v_thing)?, &V::Int(-1))?, "endswith", &[rt::k(K + 2 /* s */).clone()], &[])?)) {
        v_pool = rt::slice(&rt::g(n::G_RULED_OUT_REPLIES_PLAIN), &V::Int(1), &V::None, &V::None)?;
    }
    return Ok(crate::compose::fallback_chain::_choose(&[V::list({ let mut l79: Vec<V> = Vec::new();
    for x80 in rt::iter(&v_pool)? {
    let v_line = x80;
    l79.push(rt::method(&v_line, "format", &[], &[("thing", v_thing.clone()), ("opening", v_opening.clone())])?);
    }
l79 }), v_memory.clone(), v_clean.clone(), V::None])?);
}
static SIG__ruled_out_reply: rt::Sig = rt::Sig { name: "_ruled_out_reply", params: &["memory", "clean"], positional: 2, vararg: false, kwarg: false };

/// The rule-out answered against the answer above, or "" when this is not that shape.
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_claim = V::Undef;
    let r81: Result<(), rt::Exc> = 't81: {
        v_clean = rt::tr!('t81, rt::method(rt::k(K + 9 /*   */), "join", &[rt::tr!('t81, rt::split(&rt::tr!('t81, rt::method(&rt::tr!('t81, rt::lower(&rt::str(&{ let o82 = v_text.clone(); if rt::truthy(&o82) { o82 } else { rt::k(K + 0 /*  */).clone() } }))), "replace", &[rt::k(K + 22 /* ’ */).clone(), rt::k(K + 1 /* ' */).clone()], &[]))))], &[]));
        v_claim = rt::tr!('t81, self::_a_claim_of_failure(&[v_clean.clone(), v_memory.clone()]));
        if rt::truthy(&v_claim) {
            return Ok(v_claim.clone());
        }
        return Ok(rt::tr!('t81, self::_ruled_out_reply(&[v_memory.clone(), v_clean.clone()])));
        Ok(())
    };
    if let Err(e81) = r81 {
        {
            return Ok(rt::k(K + 0 /*  */).clone());
        }
    }
    unreachable!();
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Does this line steer the answer it followed? A hook is asked before the reply is made.
pub fn takes_as_it_comes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_thing = V::Undef;
    let mut v__kept = V::Undef;
    let mut v__opening = V::Undef;
    let r83: Result<(), rt::Exc> = 't83: {
        v_clean = rt::tr!('t83, rt::method(rt::k(K + 9 /*   */), "join", &[rt::tr!('t83, rt::split(&rt::tr!('t83, rt::method(&rt::tr!('t83, rt::lower(&rt::str(&{ let o84 = v_text.clone(); if rt::truthy(&o84) { o84 } else { rt::k(K + 0 /*  */).clone() } }))), "replace", &[rt::k(K + 22 /* ’ */).clone(), rt::k(K + 1 /* ' */).clone()], &[]))))], &[]));
        if rt::truthy(&rt::tr!('t83, self::_a_claim_of_failure(&[v_clean.clone(), v_memory.clone()]))) {
            return Ok(V::Bool(true));
        }
        let w85 = rt::tr!('t83, self::_rules_out_what_i_never_said(&[v_text.clone(), v_memory.clone()]));
        let u85 = rt::tr!('t83, rt::unpack(&w85, 3));
        v_thing = u85[0].clone();
        v__kept = u85[1].clone();
        v__opening = u85[2].clone();
        return Ok(V::Bool(rt::truthy(&v_thing)));
        Ok(())
    };
    if let Err(e83) = r83 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG_takes_as_it_comes: rt::Sig = rt::Sig { name: "takes_as_it_comes", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_PUNT, rt::import_from(crate::compose::fallback::ID, "PUNT")?);
    rt::gset(n::G__choose, rt::import_from(crate::compose::fallback::ID, "_choose")?);
    rt::gset(n::G_names_a_claim, rt::import_from(crate::understanding::kinds::ID, "names_a_claim")?);
    rt::gset(n::G_RULED_OUT, V::tuple(vec![V::tuple(vec![rt::pattern(rt::k(K + 24), &V::Int(0))?, V::Bool(true)]), V::tuple(vec![rt::pattern(rt::k(K + 25 /* ^(?:and\\s+|but\\s+)?not\\s+(?P<thing>[a-z][a-z' ]{0,20}s)$ */), &V::Int(0))?, V::Bool(false)]), V::tuple(vec![rt::pattern(rt::k(K + 26), &V::Int(0))?, V::Bool(false)]), V::tuple(vec![rt::pattern(rt::k(K + 27), &V::Int(0))?, V::Bool(false)]), V::tuple(vec![rt::pattern(rt::k(K + 28 /* ^(?:and\\s+|but\\s+)?nothing\\s+(?P<thing>[a-z][a-z' ]{1,24})$ */), &V::Int(0))?, V::Bool(false)]), V::tuple(vec![rt::pattern(rt::k(K + 29), &V::Int(0))?, V::Bool(false)]), V::tuple(vec![rt::pattern(rt::k(K + 30), &V::Int(0))?, V::Bool(false)]), V::tuple(vec![rt::pattern(rt::k(K + 31), &V::Int(0))?, V::Bool(true)]), V::tuple(vec![rt::pattern(rt::k(K + 32), &V::Int(0))?, V::Bool(true)]), V::tuple(vec![rt::pattern(rt::k(K + 33), &V::Int(0))?, V::Bool(false)])]));
    rt::gset(n::G_RULED_OUT_WORDS, rt::b(B::frozenset, &[rt::k(K + 34).clone()], &[])?);
    rt::gset(n::G_RULED_OUT_QUALITY, rt::b(B::frozenset, &[rt::k(K + 35).clone()], &[])?);
    rt::gset(n::G_RULED_OUT_NOT_A_THING, rt::b(B::frozenset, &[rt::k(K + 36).clone()], &[])?);
    rt::gset(n::G_RULED_OUT_TAIL, rt::pattern(rt::k(K + 37 /* \\s+(?:related|based|ish|esque)$ */), &V::Int(0))?);
    rt::gset(n::G_RULED_OUT_PREP, rt::pattern(rt::k(K + 38 /* \\s+(?:of|to|on|for|by|from|about)\\s+ */), &V::Int(0))?);
    rt::gset(n::G_RULED_OUT_OPENS_WITH, rt::pattern(rt::k(K + 39 /* ^(?:with|without|in|on|at|for|about|of|to)\\b */), &V::Int(0))?);
    rt::gset(n::G_RULED_OUT_SOFTENING, rt::pattern(rt::k(K + 40 /* ^(?:and\\s+|but\\s+)?nothing\\s+(?:too|very|that|which|of)\\b */), &V::Int(0))?);
    rt::gset(n::G_RULED_OUT_KEEPS, rt::pattern(rt::k(K + 41 /* ^(?:a|an|any|the|my|another)\\s+ */), &V::Int(0))?);
    rt::gset(n::G_RULED_OUT_REPLIES_PLAIN, rt::k(K + 42).clone());
    rt::gset(n::G_RULED_OUT_REPLIES_THE, rt::k(K + 43).clone());
    rt::gset(n::G_A_ROW_BETWEEN_PEOPLE, rt::b(B::frozenset, &[rt::k(K + 44).clone()], &[])?);
    rt::gset(n::G_A_ROW_NAMES, rt::k(K + 45).clone());
    rt::gset(n::G_RULED_OUT_REPLIES_A_ROW, rt::k(K + 46).clone());
    rt::gset(n::G_RULED_OUT_CLASS, rt::b(B::frozenset, &[rt::k(K + 47).clone()], &[])?);
    rt::gset(n::G_RULED_OUT_INSTANCES, { let mut d86 = rt::Dict::default();
rt::dict_put(&mut d86, rt::k(K + 48 /* tablets */).clone(), rt::b(B::frozenset, &[rt::k(K + 49).clone()], &[])?)?;
rt::dict_put(&mut d86, rt::k(K + 50 /* pills */).clone(), rt::b(B::frozenset, &[rt::k(K + 51).clone()], &[])?)?;
rt::dict_put(&mut d86, rt::k(K + 52 /* painkillers */).clone(), rt::b(B::frozenset, &[rt::k(K + 53).clone()], &[])?)?;
rt::dict_put(&mut d86, rt::k(K + 54 /* painkiller */).clone(), rt::b(B::frozenset, &[rt::k(K + 53).clone()], &[])?)?;
rt::dict_put(&mut d86, rt::k(K + 55 /* medication */).clone(), rt::b(B::frozenset, &[rt::k(K + 56).clone()], &[])?)?;
rt::dict_put(&mut d86, rt::k(K + 57 /* medicine */).clone(), rt::b(B::frozenset, &[rt::k(K + 58).clone()], &[])?)?;
rt::dict_put(&mut d86, rt::k(K + 59 /* medicines */).clone(), rt::b(B::frozenset, &[rt::k(K + 58).clone()], &[])?)?;
rt::dict_put(&mut d86, rt::k(K + 60 /* drugs */).clone(), rt::b(B::frozenset, &[rt::k(K + 61).clone()], &[])?)?;
rt::dict_put(&mut d86, rt::k(K + 62 /* antibiotics */).clone(), rt::b(B::frozenset, &[rt::k(K + 63).clone()], &[])?)?;
rt::dict_put(&mut d86, rt::k(K + 64 /* supplements */).clone(), rt::b(B::frozenset, &[rt::k(K + 65).clone()], &[])?)?;
rt::dict_put(&mut d86, rt::k(K + 66 /* vitamins */).clone(), rt::b(B::frozenset, &[rt::k(K + 67).clone()], &[])?)?;
rt::dict_put(&mut d86, rt::k(K + 68 /* creams */).clone(), rt::b(B::frozenset, &[rt::k(K + 69).clone()], &[])?)?;
rt::dict_put(&mut d86, rt::k(K + 70 /* series */).clone(), rt::b(B::frozenset, &[rt::k(K + 71).clone()], &[])?)?;
rt::dict_put(&mut d86, rt::k(K + 72 /* episodes */).clone(), rt::b(B::frozenset, &[rt::k(K + 73).clone()], &[])?)?;
rt::dict_put(&mut d86, rt::k(K + 74 /* thriller */).clone(), rt::b(B::frozenset, &[rt::k(K + 75).clone()], &[])?)?;
rt::dict_put(&mut d86, rt::k(K + 76 /* thrillers */).clone(), rt::b(B::frozenset, &[rt::k(K + 75).clone()], &[])?)?;
rt::dict_put(&mut d86, rt::k(K + 77 /* horror */).clone(), rt::b(B::frozenset, &[rt::k(K + 78).clone()], &[])?)?;
rt::dict_put(&mut d86, rt::k(K + 79 /* meat */).clone(), rt::b(B::frozenset, &[rt::k(K + 80).clone()], &[])?)?;
rt::dict_put(&mut d86, rt::k(K + 81 /* dairy */).clone(), rt::b(B::frozenset, &[rt::k(K + 82).clone()], &[])?)?;
rt::dict_put(&mut d86, rt::k(K + 83 /* gluten */).clone(), rt::b(B::frozenset, &[rt::k(K + 84).clone()], &[])?)?;
rt::dict_put(&mut d86, rt::k(K + 85 /* carbs */).clone(), rt::b(B::frozenset, &[rt::k(K + 86).clone()], &[])?)?;
rt::dict_put(&mut d86, rt::k(K + 87 /* carbohydrates */).clone(), rt::b(B::frozenset, &[rt::k(K + 86).clone()], &[])?)?;
rt::dict_put(&mut d86, rt::k(K + 88 /* sugar */).clone(), rt::b(B::frozenset, &[rt::k(K + 89).clone()], &[])?)?;
rt::dict_put(&mut d86, rt::k(K + 90 /* chemicals */).clone(), rt::b(B::frozenset, &[rt::k(K + 91).clone()], &[])?)?;
rt::dict_put(&mut d86, rt::k(K + 92 /* screens */).clone(), rt::b(B::frozenset, &[rt::k(K + 93).clone()], &[])?)?;
rt::dict_put(&mut d86, rt::k(K + 94 /* toys */).clone(), rt::b(B::frozenset, &[rt::k(K + 95).clone()], &[])?)?;
V::dict(d86) });
    rt::gset(n::G_RULED_OUT_NAMED, rt::pattern(rt::k(K + 96 /* \\*[^*]{2,}\\*|\\\"[^\\\"]{2,}\\\"|\\u201c[^\\u201d]{2,}\\u201d */), &V::Int(0))?);
    rt::gset(n::G__named_picks, rt::def(&SIG__named_picks, vec![], self::_named_picks));
    rt::gset(n::G__class_of, rt::def(&SIG__class_of, vec![], self::_class_of));
    rt::gset(n::G__a_class_word, rt::def(&SIG__a_class_word, vec![], self::_a_class_word));
    rt::gset(n::G__an_answer_of_that_class, rt::def(&SIG__an_answer_of_that_class, vec![], self::_an_answer_of_that_class));
    rt::gset(n::G_RULED_OUT_KEEP_WHOLE, rt::pattern(rt::k(K + 97), &V::Int(0))?);
    rt::gset(n::G_RULED_OUT_SYMPATHY, rt::pattern(rt::k(K + 98), &V::Int(0))?);
    rt::gset(n::G_RULED_OUT_OPENING, V::Int(120));
    rt::gset(n::G_RULED_OUT_WHOLE, V::Int(210));
    rt::gset(n::G_MANNERS, rt::pattern(rt::k(K + 99), &V::Int(0))?);
    rt::gset(n::G__without_the_manners, rt::def(&SIG__without_the_manners, vec![], self::_without_the_manners));
    rt::gset(n::G_RULED_OUT_THEN_ELSE, rt::pattern(rt::k(K + 100), &V::Int(0))?);
    rt::gset(n::G_RULED_OUT_NOT_THEN_ELSE, V::tuple(vec![V::tuple(vec![rt::pattern(rt::k(K + 24), &V::Int(0))?, V::Bool(true)]), V::tuple(vec![rt::pattern(rt::k(K + 101 /* ^(?:and\\s+|but\\s+)?not\\s+(?P<thing>[a-z][a-z' ]{1,24})$ */), &V::Int(0))?, V::Bool(false)])]));
    rt::gset(n::G_RULED_OUT_NO_THEN_ELSE, V::tuple(vec![V::tuple(vec![rt::pattern(rt::k(K + 102), &V::Int(0))?, V::Bool(true)]), V::tuple(vec![rt::pattern(rt::k(K + 103), &V::Int(0))?, V::Bool(false)])]));
    rt::gset(n::G__ruled_out_thing, rt::def(&SIG__ruled_out_thing, vec![], self::_ruled_out_thing));
    rt::gset(n::G_RULED_OUT_PARTICLES, rt::b(B::frozenset, &[rt::split(rt::k(K + 104))?], &[])?);
    rt::gset(n::G__a_row_thing, rt::def(&SIG__a_row_thing, vec![], self::_a_row_thing));
    rt::gset(n::G__names_it, rt::def(&SIG__names_it, vec![], self::_names_it));
    rt::gset(n::G_RULED_OUT_NO_ANSWER, rt::k(K + 105).clone());
    rt::gset(n::G__the_whole_answer, rt::def(&SIG__the_whole_answer, vec![], self::_the_whole_answer));
    rt::gset(n::G__the_standing_part, rt::def(&SIG__the_standing_part, vec![], self::_the_standing_part));
    rt::gset(n::G_CLAIM_OF_FAILURE, rt::pattern(rt::k(K + 106), &V::Int(0))?);
    rt::gset(n::G_CLAIM_SMALL, rt::b(B::frozenset, &[rt::split(rt::k(K + 107))?], &[])?);
    rt::gset(n::G_CLAIM_LEADS, rt::k(K + 108).clone());
    rt::gset(n::G_CLAIM_CONDITION, rt::pattern(rt::k(K + 109 /* ^(?:if|when|once|unless|before|after|until)\\b */), &V::Int(2))?);
    rt::gset(n::G_STEP_ELSEWHERE, rt::pattern(rt::k(K + 110), &V::Int(2))?);
    rt::gset(n::G_CLAIM_LEADS_IF, rt::k(K + 111).clone());
    rt::gset(n::G__a_claim_of_failure, rt::def(&SIG__a_claim_of_failure, vec![], self::_a_claim_of_failure));
    rt::gset(n::G_PET_NAMED, rt::pattern(rt::k(K + 112), &V::Int(0))?);
    rt::gset(n::G_WANTED_ONE, rt::pattern(rt::k(K + 113), &V::Int(0))?);
    rt::gset(n::G__a_pet_turned_down, rt::def(&SIG__a_pet_turned_down, vec![], self::_a_pet_turned_down));
    rt::gset(n::G_TITLES_IN_ANSWER, rt::pattern(rt::k(K + 114 /* \\*[^*]{2,60}\\* */), &V::Int(0))?);
    rt::gset(n::G_KINDS_A_LIST_CAN_SWAP, rt::k(K + 115).clone());
    rt::gset(n::G__a_list_that_can_be_swapped, rt::def(&SIG__a_list_that_can_be_swapped, vec![], self::_a_list_that_can_be_swapped));
    rt::gset(n::G__rules_out_what_i_never_said, rt::def(&SIG__rules_out_what_i_never_said, vec![], self::_rules_out_what_i_never_said));
    rt::gset(n::G__ruled_out_reply, rt::def(&SIG__ruled_out_reply, vec![], self::_ruled_out_reply));
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![], self::reply_for));
    rt::gset(n::G_takes_as_it_comes, rt::def(&SIG_takes_as_it_comes, vec![], self::takes_as_it_comes));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
