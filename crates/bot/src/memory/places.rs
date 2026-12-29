//! Generated from `bot/memory/places.py` by tools/py2rs.py.
//!
//! Where somebody lives, read out of what they said - and said back.
//!
//! These are the readers the store answers "where does my sister live" from: the town a line gave
//! ("my sister lives in cork"), the pronoun that stands for the person the chat has just been about
//! ("she moved to york"), the correction that moves somebody's town ("no, york"), and the say-back
//! line built from them.
//!
//! They live here rather than in `bot/modules/memory_store.py` because that module had grown past the
//! size the world accepts a change to. Nothing changed in the move: the store imports every name
//! back, so the readers and their callers are the same objects they were.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 352;
const K: u32 = 60147;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 27507;
    pub const G_extract: u32 = 27508;
    pub const G_others: u32 = 27509;
    pub const G_WHERE_ASK: u32 = 27510;
    pub const G_OTHER_PLACE: u32 = 27511;
    pub const G_OTHER_PLACE_PRONOUN: u32 = 27512;
    pub const G_PLACE_ENDS: u32 = 27513;
    pub const G_OTHER_PERSON_NAMED: u32 = 27514;
    pub const G_A_QUESTION_ASKED: u32 = 27515;
    pub const G__a_place: u32 = 27516;
    pub const G_NOT_A_PLACE_VALUE: u32 = 27517;
    pub const G__the_place_alone: u32 = 27518;
    pub const G__said_places: u32 = 27519;
    pub const G__a_town_moved: u32 = 27520;
    pub const G__other_place: u32 = 27521;
    pub const G__asked_person: u32 = 27522;
}


/// The place in a phrase of words, or None when the words are not one.
pub fn _a_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    let mut v_low = V::Undef;
    let mut v_first = V::Undef;
    v_words = V::list(vec![]);
    'l2: for x1 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 0 /* [ -] */).clone(), v_value.clone()], &[])?)? {
        v_word = x1;
        v_low = rt::lower(&v_word)?;
        if (rt::contains(&rt::g(n::G_PLACE_ENDS), &v_low)? || rt::contains(&rt::g(crate::memory::facts::n::G_NOT_PLACES), &v_low)? || rt::contains(&rt::g(crate::memory::facts::n::G_HOME_STOP), &v_low)?) {
            break 'l2;
        }
        let _ = rt::method(&v_words, "append", &[v_word.clone()], &[])?;
        if rt::eq(&V::int(rt::len(&v_words)?), &V::Int(2)) {
            break 'l2;
        }
    }
    if !rt::truthy(&v_words) {
        return Ok(V::None);
    }
    v_first = rt::lower(&rt::index(&v_words, &V::Int(0))?)?;
    if (rt::contains(&rt::g(crate::memory::facts::n::G_HOME_STOP), &v_first)? || rt::contains(&rt::g(crate::memory::facts::n::G_NOT_PLACES), &v_first)? || rt::contains(&rt::g(n::G_PLACE_ENDS), &v_first)?) {
        return Ok(V::None);
    }
    return Ok(rt::join(rt::k(K + 1 /*   */), { let mut l3: Vec<V> = Vec::new();
    for x4 in rt::iter(&v_words)? {
    let v_w = x4;
    l3.push(if rt::truthy(&rt::method(&v_w, "islower", &[], &[])?) { rt::add(&rt::method(&rt::slice(&v_w, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_w, &V::Int(1), &V::None, &V::None)?)? } else { v_w.clone() });
    }
l3 })?);
}
static SIG__a_place: rt::Sig = rt::Sig { name: "_a_place", params: &["value"], positional: 1, vararg: false, kwarg: false };

/// The place a line names with no frame around it: "no, york", "sorry, in york", "i meant york".
///
/// A correction that names only the new value leaves the frame to the line it corrects, and a
/// place for somebody else is read out of the whole conversation rather than out of one line, so
/// "my sister lives in perth" then "no, york" had nothing to move: the walk below only ever read
/// a place out of a line with a person and a live verb in it. Only a line that opens with a
/// take-back and carries a single place is read this way - "no, tree nuts" and "no, seven" name
/// no town, and a line that states a fact of its own is left to the readers that claim it.
pub fn _the_place_alone(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_opener = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_words = V::Undef;
    v_low = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::strip(&rt::str(&{ let o5 = v_text.clone(); if rt::truthy(&o5) { o5 } else { rt::k(K + 2 /*  */).clone() } }))?)?, "rstrip", &[rt::k(K + 3 /* .!, */).clone()], &[])?)?], &[])?;
    if (!rt::truthy(&v_low) || rt::truthy(&rt::method(&v_low, "endswith", &[rt::k(K + 4 /* ? */).clone()], &[])?)) {
        return Ok(V::None);
    }
    v_opener = rt::method(&rt::g(crate::memory::facts::n::G_CORRECTION_OPENER), "match", &[v_low.clone()], &[])?;
    if !rt::truthy(&v_opener) {
        v_opener = rt::b(B::re_match, &[rt::k(K + 5 /* not\\s+[a-z'-]+[, ]+ */).clone(), v_low.clone()], &[])?;
        if !rt::truthy(&v_opener) {
            return Ok(V::None);
        }
    }
    v_rest = rt::method(&rt::slice(&v_low, &rt::method(&v_opener, "end", &[], &[])?, &V::None, &V::None)?, "strip", &[rt::k(K + 6 /*  .,!- */).clone()], &[])?;
    v_rest = rt::b(B::re_sub, &[rt::k(K + 7 /* ^(?:in|to|at|from|near)\\s+ */).clone(), rt::k(K + 2 /*  */).clone(), v_rest.clone()], &[])?;
    v_words = rt::split(&v_rest)?;
    if (!rt::truthy(&v_words) || rt::gt(&V::int(rt::len(&v_words)?), &V::Int(2))? || { let mut r6 = false;
    'g6: for x7 in rt::iter(&v_words)? {
    let v_word = x7;
    if rt::contains(&rt::g(n::G_NOT_A_PLACE_VALUE), &v_word)? { r6 = true; break 'g6; }
    }
r6 }) {
        return Ok(V::None);
    }
    return Ok({ let o8 = crate::memory::facts::place_value(&[v_rest.clone()])?; if rt::truthy(&o8) { o8 } else { V::None } });
}
static SIG__the_place_alone: rt::Sig = rt::Sig { name: "_the_place_alone", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Every place the user gave for somebody else, in the order they gave them.
///
/// The person is named in the line ("my sister lives in cork") or left to the pronoun that
/// stands for the last person named ("she moved to york"), so the walk carries the two
/// together: what the chat says last about somebody is what the store says back. A correction
/// that names only the new town ("no, york") is the same thing said again, so it moves the town
/// of the person the line before it gave one for - and only there, so a bare "no, york" about
/// their own city never moves somebody else's.
pub fn _said_places(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_last = V::Undef;
    let mut v_fresh = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_text = V::Undef;
    let mut v_named = V::Undef;
    let mut v_gave = V::Undef;
    let mut v_match = V::Undef;
    let mut v_place = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_alone = V::Undef;
    v_found = V::list(vec![]);
    v_last = rt::k(K + 2 /*  */).clone();
    v_fresh = V::Bool(false);
    'l11: for x9 in rt::iter(&{ let o10 = rt::get(&v_memory, rt::k(K + 8 /* turns */))?; if rt::truthy(&o10) { o10 } else { V::list(vec![]) } })? {
        v_turn = x9;
        v_text = { let o12 = rt::get(&v_turn, rt::k(K + 9 /* user */))?; if rt::truthy(&o12) { o12 } else { rt::k(K + 2 /*  */).clone() } };
        if (!rt::truthy(&v_text) || rt::truthy(&rt::method(&rt::method(&v_text, "rstrip", &[], &[])?, "endswith", &[rt::k(K + 4 /* ? */).clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_QUESTION_ASKED), "search", &[v_text.clone()], &[])?)) {
            v_fresh = V::Bool(false);
            continue 'l11;
        }
        v_named = rt::k(K + 2 /*  */).clone();
        v_gave = V::Bool(false);
        'l14: for x13 in rt::iter(&rt::method(&rt::g(n::G_OTHER_PLACE), "finditer", &[v_text.clone()], &[])?)? {
            v_match = x13;
            v_place = self::_a_place(&[rt::method(&v_match, "group", &[V::Int(2)], &[])?])?;
            v_named = rt::method(&v_match, "group", &[V::Int(1)], &[])?;
            if rt::truthy(&v_place) {
                let _ = rt::method(&v_found, "append", &[V::tuple(vec![v_named.clone(), v_place.clone()])], &[])?;
                v_gave = V::Bool(true);
            }
        }
        if !rt::truthy(&v_named) {
            v_asked = rt::method(&rt::g(n::G_OTHER_PERSON_NAMED), "search", &[rt::method(&v_text, "rstrip", &[], &[])?], &[])?;
            if rt::truthy(&v_asked) {
                v_named = rt::method(&v_asked, "group", &[V::Int(1)], &[])?;
            }
        }
        if rt::truthy(&v_named) {
            v_last = v_named.clone();
        } else {
            if (rt::truthy(&v_last) && !rt::truthy(&rt::method(&rt::g(n::G_OTHER_PLACE_PRONOUN), "search", &[v_text.clone()], &[])?) && rt::truthy(&v_fresh)) {
                v_alone = self::_the_place_alone(&[v_text.clone()])?;
                if rt::truthy(&v_alone) {
                    let _ = rt::method(&v_found, "append", &[V::tuple(vec![v_last.clone(), v_alone.clone()])], &[])?;
                    v_gave = V::Bool(true);
                }
            }
        }
        if (rt::truthy(&v_last) && !rt::truthy(&v_gave)) {
            'l16: for x15 in rt::iter(&rt::method(&rt::g(n::G_OTHER_PLACE_PRONOUN), "finditer", &[v_text.clone()], &[])?)? {
                v_match = x15;
                v_place = self::_a_place(&[rt::method(&v_match, "group", &[V::Int(1)], &[])?])?;
                if rt::truthy(&v_place) {
                    let _ = rt::method(&v_found, "append", &[V::tuple(vec![v_last.clone(), v_place.clone()])], &[])?;
                    v_gave = V::Bool(true);
                }
            }
        }
        v_fresh = v_gave.clone();
    }
    return Ok(v_found.clone());
}
static SIG__said_places: rt::Sig = rt::Sig { name: "_said_places", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The place a correction names for somebody else, said back as a line.
///
/// "my sister lives in perth" then "no, york" was a shrug and the store still said Perth, so the
/// correction is answered where it is made and not only a turn later when they ask about her.
pub fn _a_town_moved(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_alone = V::Undef;
    let mut v_low = V::Undef;
    let mut v_frame = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_before = V::Undef;
    let mut v_said = V::Undef;
    let mut v_who = V::Undef;
    let mut v_plural = V::Undef;
    v_alone = self::_the_place_alone(&[v_text.clone()])?;
    if !rt::truthy(&v_alone) {
        v_low = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::strip(&rt::str(&{ let o17 = v_text.clone(); if rt::truthy(&o17) { o17 } else { rt::k(K + 2 /*  */).clone() } }))?)?)?], &[])?;
        v_frame = if rt::truthy(&rt::method(&rt::g(crate::memory::facts::n::G_CORRECTION_OPENER), "match", &[v_low.clone()], &[])?) { rt::method(&rt::g(n::G_OTHER_PLACE_PRONOUN), "search", &[v_low.clone()], &[])? } else { V::None };
        if !rt::truthy(&v_frame) {
            return Ok(V::None);
        }
        v_alone = self::_a_place(&[rt::method(&v_frame, "group", &[V::Int(1)], &[])?])?;
        if !rt::truthy(&v_alone) {
            return Ok(V::None);
        }
    }
    v_turns = V::list({ let mut l18: Vec<V> = Vec::new();
    for x19 in rt::iter(&{ let o20 = rt::get(&v_memory, rt::k(K + 8 /* turns */))?; if rt::truthy(&o20) { o20 } else { V::list(vec![]) } })? {
    let v_turn = x19;
    l18.push({ let o21 = rt::get(&v_turn, rt::k(K + 9 /* user */))?; if rt::truthy(&o21) { o21 } else { rt::k(K + 2 /*  */).clone() } });
    }
l18 });
    v_before = if rt::truthy(&v_turns) { rt::index(&v_turns, &V::Int(-1))? } else { rt::k(K + 2 /*  */).clone() };
    if (!rt::truthy(&v_before) || !(rt::truthy(&rt::method(&rt::g(n::G_OTHER_PLACE), "search", &[v_before.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_OTHER_PLACE_PRONOUN), "search", &[v_before.clone()], &[])?))) {
        return Ok(V::None);
    }
    v_said = self::_said_places(&[v_memory.clone()])?;
    if (!rt::truthy(&v_said) || rt::eq(&rt::lower(&rt::index(&rt::index(&v_said, &V::Int(-1))?, &V::Int(1))?)?, &rt::lower(&v_alone)?)) {
        return Ok(V::None);
    }
    v_who = rt::lower(&rt::str(&rt::index(&rt::index(&v_said, &V::Int(-1))?, &V::Int(0))?))?;
    v_plural = rt::method(&v_who, "endswith", &[rt::k(K + 10 /* s */).clone()], &[])?;
    return Ok(rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 11 /* Got it — your  */), &v_who)?, &if rt::truthy(&v_plural) { rt::k(K + 12 /*  live in  */).clone() } else { rt::k(K + 13 /*  lives in  */).clone() })?, &v_alone)?, rt::k(K + 14 /* . */))?);
}
static SIG__a_town_moved: rt::Sig = rt::Sig { name: "_a_town_moved", params: &["memory", "text"], positional: 2, vararg: false, kwarg: false };

/// The last place the user gave for this person, said back as a line.
pub fn _other_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_who = a[1].clone();
    let mut v_want = V::Undef;
    let mut v_found = V::Undef;
    let mut v_said = V::Undef;
    let mut v_place = V::Undef;
    let mut v_plural = V::Undef;
    v_want = rt::method(&rt::lower(&{ let o22 = v_who.clone(); if rt::truthy(&o22) { o22 } else { rt::k(K + 2 /*  */).clone() } })?, "rstrip", &[rt::k(K + 10 /* s */).clone()], &[])?;
    v_found = V::list({ let mut l23: Vec<V> = Vec::new();
    for x24 in rt::iter(&self::_said_places(&[v_memory.clone()])?)? {
    let u25 = rt::unpack(&x24, 2)?;
    let v_said = u25[0].clone();
    let v_place = u25[1].clone();
    if !(!rt::truthy(&v_want) || rt::eq(&rt::method(&rt::lower(&v_said)?, "rstrip", &[rt::k(K + 10 /* s */).clone()], &[])?, &v_want)) { continue; }
    l23.push(V::tuple(vec![v_said.clone(), v_place.clone()]));
    }
l23 });
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    let w26 = rt::index(&v_found, &V::Int(-1))?;
    let u26 = rt::unpack(&w26, 2)?;
    v_said = u26[0].clone();
    v_place = u26[1].clone();
    v_plural = rt::method(&rt::lower(&v_said)?, "endswith", &[rt::k(K + 10 /* s */).clone()], &[])?;
    return Ok(rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 15 /* Your  */), &rt::lower(&v_said)?)?, &if rt::truthy(&v_plural) { rt::k(K + 12 /*  live in  */).clone() } else { rt::k(K + 13 /*  lives in  */).clone() })?, &v_place)?, rt::k(K + 14 /* . */))?);
}
static SIG__other_place: rt::Sig = rt::Sig { name: "_other_place", params: &["memory", "who"], positional: 2, vararg: false, kwarg: false };

/// Who a place ask is about, when it is about somebody other than the user.
///
/// "where does my sister live" names her, "and where does she live" leaves her to the pronoun
/// the chat has just been about, and "where does jane live" names her rather than her relation.
/// All three ask the same thing, so all three are read here and answered from the chat.
pub fn _asked_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_low = a[1].clone();
    let mut v_named = V::Undef;
    let mut v_person = V::Undef;
    let mut v_who = V::Undef;
    let mut v_said = V::Undef;
    let mut v_plain = V::Undef;
    let mut v_word = V::Undef;
    let mut v_by_name = V::Undef;
    let mut v_entry = V::Undef;
    v_named = rt::b(B::re_search, &[rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 16 /* \\b */), &rt::g(n::G_WHERE_ASK))?, rt::k(K + 17 /*  (?:does|do) my (\\w+) (?:live|come from)\\b|\\b */))?, &rt::g(n::G_WHERE_ASK))?, rt::k(K + 18 /*  is my (\\w+) (?:living|based)\\b */))?, v_low.clone()], &[])?;
    if rt::truthy(&v_named) {
        return Ok({ let o28 = rt::method(&v_named, "group", &[V::Int(1)], &[])?; if rt::truthy(&o28) { o28 } else { { let o27 = rt::method(&v_named, "group", &[V::Int(2)], &[])?; if rt::truthy(&o27) { o27 } else { rt::k(K + 2 /*  */).clone() } } } });
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 16 /* \\b */), &rt::g(n::G_WHERE_ASK))?, rt::k(K + 19 /*  (?:does|do) (?:he|she|they) (?:live|come from)\\b|\\b */))?, &rt::g(n::G_WHERE_ASK))?, rt::k(K + 20 /*  is (?:he|she|they) (?:living|based)\\b */))?, v_low.clone()], &[])?) {
        v_person = rt::get(&v_memory, rt::k(K + 21 /* person */))?;
        v_who = if rt::isa(&v_person, &[B::dict]) { rt::get(&v_person, rt::k(K + 22 /* who */))? } else { rt::k(K + 2 /*  */).clone() };
        if rt::truthy(&v_who) {
            return Ok(rt::lower(&rt::str(&v_who))?);
        }
        v_said = self::_said_places(&[v_memory.clone()])?;
        return Ok(if rt::truthy(&v_said) { rt::lower(&rt::str(&rt::index(&rt::index(&v_said, &V::Int(-1))?, &V::Int(0))?))? } else { rt::k(K + 2 /*  */).clone() });
    }
    v_plain = rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 16 /* \\b */), &rt::g(n::G_WHERE_ASK))?, rt::k(K + 23 /*  (?:is|are|was|were) (?:my|our) ([a-z]+)\\b */))?, v_low.clone()], &[])?;
    if rt::truthy(&v_plain) {
        v_word = rt::lower(&rt::method(&v_plain, "group", &[V::Int(1)], &[])?)?;
        if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 10 /* s */).clone()], &[])?) && rt::contains(&rt::g(crate::memory::facts::n::G_KIN_WORDS), &rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?)?) {
            v_word = rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?;
        }
        if (rt::contains(&rt::g(crate::memory::facts::n::G_KIN_WORDS), &v_word)? || rt::contains(&rt::g(crate::memory::facts::n::G_RELATIONS), &v_word)? || { let mut r29 = false;
        'g29: for x30 in rt::iter(&crate::memory::others(&[v_memory.clone()])?)? {
        let v_one = x30;
        if rt::eq(&rt::lower(&rt::str(&{ let o31 = rt::get(&v_one, rt::k(K + 22 /* who */))?; if rt::truthy(&o31) { o31 } else { rt::k(K + 2 /*  */).clone() } }))?, &v_word) { r29 = true; break 'g29; }
        }
r29 }) {
            return Ok(v_word.clone());
        }
    }
    v_by_name = rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 16 /* \\b */), &rt::g(n::G_WHERE_ASK))?, rt::k(K + 24 /*  (?:does|do) ([a-z][a-z'-]{1,}) (?:live|come from)\\b */))?, v_low.clone()], &[])?;
    if rt::truthy(&v_by_name) {
        v_word = rt::lower(&rt::method(&v_by_name, "group", &[V::Int(1)], &[])?)?;
        if rt::contains(rt::k(K + 25), &v_word)? {
            return Ok(rt::k(K + 2 /*  */).clone());
        }
        'l33: for x32 in rt::iter(&crate::memory::others(&[v_memory.clone()])?)? {
            v_entry = x32;
            if rt::eq(&rt::lower(&rt::str(&{ let o34 = rt::get(&v_entry, rt::k(K + 26 /* name */))?; if rt::truthy(&o34) { o34 } else { rt::k(K + 2 /*  */).clone() } }))?, &v_word) {
                return Ok(rt::lower(&rt::str(&{ let o35 = rt::get(&v_entry, rt::k(K + 22 /* who */))?; if rt::truthy(&o35) { o35 } else { rt::k(K + 2 /*  */).clone() } }))?);
            }
        }
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG__asked_person: rt::Sig = rt::Sig { name: "_asked_person", params: &["memory", "low"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_extract, rt::import_from(crate::memory::ID, "facts")?);
    rt::gset(n::G_others, rt::import_from(crate::memory::ID, "others")?);
    rt::gset(n::G_WHERE_ASK, rt::import_from(crate::memory::store_lines::ID, "WHERE_ASK")?);
    rt::gset(n::G_OTHER_PLACE, rt::pattern(rt::k(K + 27), &V::Int(2))?);
    rt::gset(n::G_OTHER_PLACE_PRONOUN, rt::pattern(rt::k(K + 28), &V::Int(2))?);
    rt::gset(n::G_PLACE_ENDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 29))?], &[])?);
    rt::gset(n::G_OTHER_PERSON_NAMED, rt::pattern(rt::k(K + 30), &V::Int(2))?);
    rt::gset(n::G_A_QUESTION_ASKED, rt::pattern(rt::k(K + 31), &V::Int(2))?);
    rt::gset(n::G__a_place, rt::def(&SIG__a_place, vec![], self::_a_place));
    rt::gset(n::G_NOT_A_PLACE_VALUE, rt::b(B::frozenset, &[rt::split(rt::k(K + 32))?], &[])?);
    rt::gset(n::G__the_place_alone, rt::def(&SIG__the_place_alone, vec![], self::_the_place_alone));
    rt::gset(n::G__said_places, rt::def(&SIG__said_places, vec![], self::_said_places));
    rt::gset(n::G__a_town_moved, rt::def(&SIG__a_town_moved, vec![], self::_a_town_moved));
    rt::gset(n::G__other_place, rt::def(&SIG__other_place, vec![], self::_other_place));
    rt::gset(n::G__asked_person, rt::def(&SIG__asked_person, vec![], self::_asked_person));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
