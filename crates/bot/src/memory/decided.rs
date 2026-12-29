//! Generated from `bot/memory/decided.py` by tools/py2rs.py.
//!
//! What they settled on, and the ask that wants it back.
//!
//! A chat that weighs two things and then picks one keeps the choosing line ("actually a dog",
//! "lets go with spain") only as a line they said: "what did i decide to get" found no reader at all
//! and answered with a search hedge, "what did we settle on" and "which one did i pick" were taken
//! by the topic's advice (dog walking, holiday packing), and "what am i getting" got the advice
//! again. The choosing line is a small shape, and the answer to the ask is the thing it named, so
//! the shape is read here and kept as a decision of its own.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 309;
const K: u32 = 56778;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 24869;
    pub const G_string: u32 = 24870;
    pub const G_pick: u32 = 24871;
    pub const G_LEAD_IN: u32 = 24872;
    pub const G_SETTLING: u32 = 24873;
    pub const G_GOING: u32 = 24874;
    pub const G_ACTIVITY: u32 = 24875;
    pub const G_CORRECTING_LINE: u32 = 24876;
    pub const G_CHOOSING: u32 = 24877;
    pub const G_OPTIONS: u32 = 24878;
    pub const G_NOT_A_THING: u32 = 24879;
    pub const G_CLAUSE_CHOICE: u32 = 24880;
    pub const G_CORRECTING: u32 = 24881;
    pub const G_TAIL: u32 = 24882;
    pub const G_IDIOM: u32 = 24883;
    pub const G_MOST_WORDS: u32 = 24884;
    pub const G_ASK: u32 = 24885;
    pub const G_GUESSING_ASK: u32 = 24886;
    pub const G_TO_YOU: u32 = 24887;
    pub const G_INNER_DECIDE: u32 = 24888;
    pub const G__the_thing: u32 = 24889;
    pub const G_OPTION_FILLER: u32 = 24890;
    pub const G__two_things: u32 = 24891;
    pub const G__options_since: u32 = 24892;
    pub const G__the_pair_left_open: u32 = 24893;
    pub const G__as_typed: u32 = 24894;
    pub const G_read: u32 = 24895;
    pub const G_extract: u32 = 24896;
    pub const G__an_activity: u32 = 24897;
    pub const G__a_bare_thing: u32 = 24898;
    pub const G__options_on_the_table: u32 = 24899;
    pub const G_REACHES_FOR_A_CHOICE: u32 = 24900;
    pub const G_OPENING_QUESTION: u32 = 24901;
    pub const G__a_choice_reached_for: u32 = 24902;
    pub const G_DECIDING_WORD: u32 = 24903;
    pub const G__a_plan_since: u32 = 24904;
    pub const G_observe: u32 = 24905;
    pub const G_PLAN_KEYS: u32 = 24906;
    pub const G__the_plan_on_record: u32 = 24907;
    pub const G_said_back: u32 = 24908;
    pub const G_the_decision: u32 = 24909;
    pub const G_asks: u32 = 24910;
    pub const G_the_guess: u32 = 24911;
    pub const G__the_same_thing: u32 = 24912;
    pub const G__said_to_you: u32 = 24913;
    pub const G__a_verb_phrase: u32 = 24914;
    pub const G__the_choice_said: u32 = 24915;
    pub const G__at_the_start: u32 = 24916;
    pub const G_ASK_FRAME: u32 = 24917;
    pub const G_NOT_A_SUBJECT: u32 = 24918;
    pub const G_DOING: u32 = 24919;
    pub const G_COMPANION_VERBS: u32 = 24920;
    pub const G_COMPANION: u32 = 24921;
    pub const G__asks_about_another_thing: u32 = 24922;
    pub const G_answer: u32 = 24923;
}


/// The chosen thing as the store should keep it, or None when the phrase is not one.
pub fn _the_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    let mut v_trimmed = V::Undef;
    let mut v_words = V::Undef;
    let mut v_verb_phrase = V::Undef;
    v_phrase = rt::method(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o1 = v_phrase.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?, "strip", &[rt::k(K + 2 /*  ,.;:!? */).clone()], &[])?;
    'l2: loop {
        v_trimmed = rt::method(&rt::method(&rt::g(n::G_CORRECTING), "sub", &[rt::k(K + 1 /*  */).clone(), v_phrase.clone()], &[])?, "strip", &[rt::k(K + 2 /*  ,.;:!? */).clone()], &[])?;
        if rt::eq(&v_trimmed, &v_phrase) {
            break 'l2;
        }
        v_phrase = v_trimmed.clone();
    }
    'l3: loop {
        v_trimmed = rt::method(&rt::method(&rt::g(n::G_INNER_DECIDE), "sub", &[rt::k(K + 1 /*  */).clone(), v_phrase.clone()], &[])?, "strip", &[rt::k(K + 2 /*  ,.;:!? */).clone()], &[])?;
        if rt::eq(&v_trimmed, &v_phrase) {
            break 'l3;
        }
        v_phrase = v_trimmed.clone();
    }
    'l4: loop {
        v_trimmed = rt::method(&rt::method(&rt::g(n::G_TAIL), "sub", &[rt::k(K + 1 /*  */).clone(), v_phrase.clone()], &[])?, "strip", &[rt::k(K + 2 /*  ,.;:!? */).clone()], &[])?;
        if rt::eq(&v_trimmed, &v_phrase) {
            break 'l4;
        }
        v_phrase = v_trimmed.clone();
    }
    if rt::contains(&rt::g(n::G_IDIOM), &rt::lower(&v_phrase)?)? {
        return Ok(V::None);
    }
    if rt::truthy(&rt::b(B::re_fullmatch, &[rt::k(K + 3 /* [\\d.,]+ */).clone(), v_phrase.clone()], &[])?) {
        return Ok(V::None);
    }
    v_words = rt::split(&v_phrase)?;
    v_verb_phrase = V::Bool((rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))? && rt::eq_str(&rt::lower(&rt::index(&v_words, &V::Int(0))?)?, "to")));
    if (!rt::truthy(&v_words) || rt::gt(&V::int(rt::len(&v_words)?), &if rt::truthy(&v_verb_phrase) { rt::add(&rt::g(n::G_MOST_WORDS), &V::Int(4))? } else { rt::g(n::G_MOST_WORDS) })?) {
        return Ok(V::None);
    }
    if rt::contains(&rt::g(n::G_NOT_A_THING), &rt::lower(&rt::index(&v_words, &V::Int(0))?)?)? {
        return Ok(V::None);
    }
    if { let mut r5 = false;
    'g5: for x6 in rt::iter(&rt::slice(&v_words, &V::Int(1), &V::None, &V::None)?)? {
    let v_word = x6;
    if rt::contains(&rt::g(n::G_NOT_A_THING), &rt::lower(&v_word)?)? { r5 = true; break 'g5; }
    }
r5 } {
        return Ok(V::None);
    }
    return Ok(v_phrase.clone());
}
static SIG__the_thing: rt::Sig = rt::Sig { name: "_the_thing", params: &["phrase"], positional: 1, vararg: false, kwarg: false };

/// The two things a line put side by side, as "X or Y", or None.
///
/// Used by the ask that finds nothing settled: naming the two things the chat left open is an
/// answer, and "Nothing settled yet." on its own tells the person less than they told us.
pub fn _two_things(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_left = V::Undef;
    let mut v_right = V::Undef;
    let mut v_head = V::Undef;
    let mut v_cut = V::Undef;
    let mut v_left_words = V::Undef;
    let mut v_right_words = V::Undef;
    v_low = rt::method(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o7 = v_said.clone(); if rt::truthy(&o7) { o7 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?, "strip", &[rt::k(K + 5 /*  ?.!, */).clone()], &[])?;
    let q8 = rt::k(K + 1 /*  */).clone();
    v_left = q8.clone();
    v_right = q8.clone();
    if (rt::contains(&v_low, rt::k(K + 6 /*  between  */))? && rt::contains(&rt::index(&rt::method(&v_low, "split", &[rt::k(K + 6 /*  between  */).clone(), V::Int(1)], &[])?, &V::Int(1))?, rt::k(K + 7 /*  and  */))?) {
        v_head = rt::index(&rt::method(&v_low, "split", &[rt::k(K + 6 /*  between  */).clone(), V::Int(1)], &[])?, &V::Int(1))?;
        let w9 = rt::method(&v_head, "split", &[rt::k(K + 7 /*  and  */).clone(), V::Int(1)], &[])?;
        let u9 = rt::unpack(&w9, 2)?;
        v_left = u9[0].clone();
        v_right = u9[1].clone();
    } else {
        if rt::contains(&v_low, rt::k(K + 8 /*  or  */))? {
            v_cut = rt::method(&v_low, "rfind", &[rt::k(K + 8 /*  or  */).clone()], &[])?;
            let p10_0 = rt::slice(&v_low, &V::None, &v_cut, &V::None)?;
            let p10_1 = rt::slice(&v_low, &rt::add(&v_cut, &V::Int(4))?, &V::None, &V::None)?;
            v_left = p10_0;
            v_right = p10_1;
        } else {
            return Ok(V::None);
        }
    }
    v_left_words = rt::split(&v_left)?;
    'l11: loop {
        if !(rt::truthy(&v_left_words) && rt::contains(&rt::g(n::G_OPTION_FILLER), &rt::method(&rt::index(&v_left_words, &V::Int(0))?, "strip", &[rt::k(K + 9 /* ,;: */).clone()], &[])?)?) { break 'l11; }
        let _ = rt::method(&v_left_words, "pop", &[V::Int(0)], &[])?;
    }
    v_right_words = rt::slice(&rt::split(&v_right)?, &V::None, &V::Int(3), &V::None)?;
    'l12: loop {
        if !(rt::truthy(&v_right_words) && rt::contains(&rt::g(n::G_OPTION_FILLER), &rt::method(&rt::index(&v_right_words, &V::Int(-1))?, "strip", &[rt::k(K + 9 /* ,;: */).clone()], &[])?)?) { break 'l12; }
        let _ = rt::method(&v_right_words, "pop", &[], &[])?;
    }
    v_left = rt::method(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::slice(&v_left_words, &V::Int(-3), &V::None, &V::None)?], &[])?, "strip", &[rt::k(K + 10 /*  ,;: */).clone()], &[])?;
    v_right = rt::method(&rt::method(rt::k(K + 0 /*   */), "join", &[v_right_words.clone()], &[])?, "strip", &[rt::k(K + 10 /*  ,;: */).clone()], &[])?;
    if (!rt::truthy(&v_left) || !rt::truthy(&v_right)) {
        return Ok(V::None);
    }
    if (rt::contains(&rt::g(n::G_IDIOM), &v_left)? || rt::contains(&rt::g(n::G_IDIOM), &v_right)? || rt::contains(&rt::g(n::G_NOT_A_THING), &v_left)? || rt::contains(&rt::g(n::G_NOT_A_THING), &v_right)?) {
        return Ok(V::None);
    }
    return Ok(rt::add(&rt::add(&v_left, rt::k(K + 8 /*  or  */))?, &v_right)?);
}
static SIG__two_things: rt::Sig = rt::Sig { name: "_two_things", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The pair put on the table after the choice on the book was made, or None.
///
/// "im thinking of getting a cat" / "actually a dog" is a choice; a later "we were thinking italy
/// or spain" is a new question, and answering it with the dog answers a chat that is over.
pub fn _options_since(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_key = V::Undef;
    let mut v_seen = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_pair = V::Undef;
    v_turns = rt::b(B::list, &[{ let o13 = rt::get(&{ let o15 = v_memory.clone(); if rt::truthy(&o15) { o15 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 11 /* turns */))?; if rt::truthy(&o13) { o13 } else { V::list(vec![]) } }], &[])?;
    v_key = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o16 = v_line.clone(); if rt::truthy(&o16) { o16 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_key) {
        return Ok(V::None);
    }
    v_seen = V::Bool(false);
    'l18: for x17 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_turns, &V::Int(-6), &V::None, &V::None)?], &[])?)? {
        v_turn = x17;
        v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o19 = rt::get(&{ let o21 = v_turn.clone(); if rt::truthy(&o21) { o21 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 12 /* user */))?; if rt::truthy(&o19) { o19 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
        if !rt::truthy(&v_said) {
            continue 'l18;
        }
        if rt::eq(&rt::lower(&v_said)?, &v_key) {
            v_seen = V::Bool(true);
            break 'l18;
        }
        if (rt::truthy(&self::asks(&[v_said.clone()])?) || !rt::truthy(&rt::method(&rt::g(n::G_OPTIONS), "search", &[v_said.clone()], &[])?)) {
            continue 'l18;
        }
        v_pair = self::_two_things(&[v_said.clone()])?;
        if rt::truthy(&v_pair) {
            return Ok(v_pair.clone());
        }
    }
    return Ok(V::None);
}
static SIG__options_since: rt::Sig = rt::Sig { name: "_options_since", params: &["memory", "line"], positional: 2, vararg: false, kwarg: false };

/// "italy or spain" for the last line that put two things in front of them, or None.
pub fn _the_pair_left_open(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_pair = V::Undef;
    'l26: for x22 in rt::iter(&rt::b(B::reversed, &[rt::slice(&rt::b(B::list, &[{ let o23 = rt::get(&{ let o25 = v_memory.clone(); if rt::truthy(&o25) { o25 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 11 /* turns */))?; if rt::truthy(&o23) { o23 } else { V::list(vec![]) } }], &[])?, &V::Int(-3), &V::None, &V::None)?], &[])?)? {
        v_turn = x22;
        v_said = rt::str(&{ let o27 = rt::get(&{ let o29 = v_turn.clone(); if rt::truthy(&o29) { o29 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 12 /* user */))?; if rt::truthy(&o27) { o27 } else { rt::k(K + 1 /*  */).clone() } });
        if (!rt::truthy(&v_said) || rt::truthy(&self::asks(&[v_said.clone()])?) || !rt::truthy(&rt::method(&rt::g(n::G_OPTIONS), "search", &[v_said.clone()], &[])?)) {
            continue 'l26;
        }
        v_pair = self::_two_things(&[v_said.clone()])?;
        if rt::truthy(&v_pair) {
            return Ok(v_pair.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_pair_left_open: rt::Sig = rt::Sig { name: "_the_pair_left_open", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The thing with the case the person typed it in: "Spain" stays, "spain" stays lower.
pub fn _as_typed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_thing = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_match = V::Undef;
    v_words = rt::split(&v_thing)?;
    if !rt::truthy(&v_words) {
        return Ok(v_thing.clone());
    }
    v_pattern = rt::add(&rt::add(rt::k(K + 13 /* \\b */), &rt::join(rt::k(K + 14 /* \\s+ */), { let mut l30: Vec<V> = Vec::new();
    for x31 in rt::iter(&v_words)? {
    let v_word = x31;
    l30.push(rt::b(B::re_escape, &[v_word.clone()], &[])?);
    }
l30 })?)?, rt::k(K + 13 /* \\b */))?;
    v_match = rt::b(B::re_search, &[v_pattern.clone(), rt::str(&{ let o32 = v_text.clone(); if rt::truthy(&o32) { o32 } else { rt::k(K + 1 /*  */).clone() } }), V::Int(2)], &[])?;
    return Ok(if rt::truthy(&v_match) { rt::method(&v_match, "group", &[V::Int(0)], &[])? } else { v_thing.clone() });
}
static SIG__as_typed: rt::Sig = rt::Sig { name: "_as_typed", params: &["text", "thing"], positional: 2, vararg: false, kwarg: false };

/// The choice a line makes: {"what": thing, "settled": bool}, or None.
///
/// "settled" says whether the line settles the choice by itself ("i've decided on the blue one",
/// "actually a dog") or only when the chat had options on the table ("lets go with spain").
pub fn read(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_trimmed = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_match = V::Undef;
    let mut v_patterns = V::Undef;
    let mut v_settled = V::Undef;
    v_line = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o33 = v_text.clone(); if rt::truthy(&o33) { o33 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_line) || rt::contains(&v_line, rt::k(K + 15 /* ? */))? || rt::gt(&V::int(rt::len(&rt::split(&v_line)?)?), &V::Int(14))?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::asks(&[v_line.clone()])?) {
        return Ok(V::None);
    }
    'l34: loop {
        v_trimmed = rt::method(&rt::g(n::G_LEAD_IN), "sub", &[rt::k(K + 1 /*  */).clone(), v_line.clone()], &[])?;
        if rt::eq(&v_trimmed, &v_line) {
            break 'l34;
        }
        v_line = v_trimmed.clone();
    }
    v_clause = rt::method(&rt::g(n::G_CLAUSE_CHOICE), "search", &[v_line.clone()], &[])?;
    if rt::truthy(&v_clause) {
        v_thing = self::_the_thing(&[rt::method(&v_clause, "group", &[rt::k(K + 16 /* what */).clone()], &[])?])?;
        if (rt::truthy(&v_thing) && !rt::truthy(&self::_an_activity(&[v_thing.clone()])?)) {
            return Ok({ let mut d35 = rt::Dict::default();
rt::dict_put(&mut d35, rt::k(K + 16 /* what */).clone(), self::_as_typed(&[v_text.clone(), v_thing.clone()])?)?;
rt::dict_put(&mut d35, rt::k(K + 17 /* settled */).clone(), V::Bool(true))?;
V::dict(d35) });
        }
    }
    'l37: for x36 in rt::iter(&rt::g(n::G_CORRECTING_LINE))? {
        v_pattern = x36;
        v_match = rt::method(&v_pattern, "search", &[v_line.clone()], &[])?;
        if rt::truthy(&v_match) {
            v_thing = self::_the_thing(&[rt::method(&v_match, "group", &[rt::k(K + 16 /* what */).clone()], &[])?])?;
            if rt::truthy(&v_thing) {
                return Ok({ let mut d38 = rt::Dict::default();
rt::dict_put(&mut d38, rt::k(K + 16 /* what */).clone(), self::_as_typed(&[v_text.clone(), v_thing.clone()])?)?;
rt::dict_put(&mut d38, rt::k(K + 17 /* settled */).clone(), V::Bool(false))?;
rt::dict_put(&mut d38, rt::k(K + 18 /* corrects */).clone(), V::Bool(true))?;
V::dict(d38) });
            }
        }
    }
    'l40: for x39 in rt::iter(&rt::g(n::G_GOING))? {
        v_pattern = x39;
        v_match = rt::method(&v_pattern, "search", &[v_line.clone()], &[])?;
        if !rt::truthy(&v_match) {
            continue 'l40;
        }
        v_thing = self::_the_thing(&[rt::method(&v_match, "group", &[rt::k(K + 16 /* what */).clone()], &[])?])?;
        if (rt::truthy(&v_thing) && !rt::truthy(&self::_an_activity(&[v_thing.clone()])?)) {
            return Ok({ let mut d41 = rt::Dict::default();
rt::dict_put(&mut d41, rt::k(K + 16 /* what */).clone(), self::_as_typed(&[v_text.clone(), v_thing.clone()])?)?;
rt::dict_put(&mut d41, rt::k(K + 17 /* settled */).clone(), V::Bool(true))?;
V::dict(d41) });
        }
    }
    'l43: for x42 in rt::iter(&V::tuple(vec![V::tuple(vec![rt::g(n::G_SETTLING), V::Bool(true)]), V::tuple(vec![rt::g(n::G_CHOOSING), V::Bool(false)])]))? {
        let w44 = x42;
        let u44 = rt::unpack(&w44, 2)?;
        v_patterns = u44[0].clone();
        v_settled = u44[1].clone();
        'l46: for x45 in rt::iter(&v_patterns)? {
            v_pattern = x45;
            v_match = rt::method(&v_pattern, "search", &[v_line.clone()], &[])?;
            if !rt::truthy(&v_match) {
                continue 'l46;
            }
            v_thing = self::_the_thing(&[rt::method(&v_match, "group", &[rt::k(K + 16 /* what */).clone()], &[])?])?;
            if rt::truthy(&v_thing) {
                return Ok({ let mut d47 = rt::Dict::default();
rt::dict_put(&mut d47, rt::k(K + 16 /* what */).clone(), self::_as_typed(&[v_text.clone(), v_thing.clone()])?)?;
rt::dict_put(&mut d47, rt::k(K + 17 /* settled */).clone(), v_settled.clone())?;
V::dict(d47) });
            }
        }
    }
    return Ok(V::None);
}
static SIG_read: rt::Sig = rt::Sig { name: "read", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The thing a choosing line settled on, or None.
///
/// "actually a dog" is one; so is "lets go with spain", "ive decided on the blue one" and "i
/// think ill go with fixing mine". "actually i live in leeds" is a correction, "actually its
/// tuesday" puts a day in place, and neither settles anything, so both are left alone.
pub fn extract(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_reading = V::Undef;
    v_reading = self::read(&[v_text.clone()])?;
    return Ok(if rt::truthy(&v_reading) { rt::index(&v_reading, rt::k(K + 16 /* what */))? } else { V::None });
}
static SIG_extract: rt::Sig = rt::Sig { name: "extract", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the thing after a going verb is something a person does, not something chosen.
pub fn _an_activity(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_words = V::Undef;
    v_words = V::list({ let mut l48: Vec<V> = Vec::new();
    for x49 in rt::iter(&rt::split(&rt::str(&{ let o50 = v_thing.clone(); if rt::truthy(&o50) { o50 } else { rt::k(K + 1 /*  */).clone() } }))?)? {
    let v_w = x49;
    l48.push(rt::lower(&rt::method(&v_w, "strip", &[rt::k(K + 2 /*  ,.;:!? */).clone()], &[])?)?);
    }
l48 });
    'l51: loop {
        if !(rt::truthy(&v_words) && rt::contains(rt::k(K + 19), &rt::index(&v_words, &V::Int(0))?)?) { break 'l51; }
        v_words = rt::slice(&v_words, &V::Int(1), &V::None, &V::None)?;
    }
    return Ok(V::Bool((rt::truthy(&v_words) && rt::contains(&rt::g(n::G_ACTIVITY), &rt::index(&v_words, &V::Int(0))?)?)));
}
static SIG__an_activity: rt::Sig = rt::Sig { name: "_an_activity", params: &["thing"], positional: 1, vararg: false, kwarg: false };

/// True when a line is one short thing and nothing else: "cat", "the blue one".
pub fn _a_bare_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_words = V::Undef;
    v_line = rt::method(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o52 = v_said.clone(); if rt::truthy(&o52) { o52 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?, "strip", &[rt::k(K + 2 /*  ,.;:!? */).clone()], &[])?;
    if (!rt::truthy(&v_line) || rt::contains(&v_line, rt::k(K + 15 /* ? */))?) {
        return Ok(V::Bool(false));
    }
    v_words = rt::split(&v_line)?;
    if (rt::gt(&V::int(rt::len(&v_words)?), &V::Int(2))? || { let mut r53 = false;
    'g53: for x54 in rt::iter(&v_words)? {
    let v_w = x54;
    if rt::contains(&rt::g(n::G_NOT_A_THING), &v_w)? { r53 = true; break 'g53; }
    }
r53 }) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(({ let mut r55 = true;
    'g55: for x56 in rt::iter(&v_words)? {
    let v_w = x56;
    if !rt::truthy(&rt::method(&v_w, "isalpha", &[], &[])?) { r55 = false; break 'g55; }
    }
r55 } && rt::gt(&V::int(rt::len(&rt::index(&v_words, &V::Int(-1))?)?), &V::Int(2))?)));
}
static SIG__a_bare_thing: rt::Sig = rt::Sig { name: "_a_bare_thing", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// Whether the last thing said put a choice in front of them.
///
/// Only the two turns before the choosing line count. A choice is made right after the options
/// are named ("i cant decide between spain and italy" then "lets go with spain"), and a word like
/// "between" from three turns back is about something else by then: it is what made "im torn
/// between the bike and the train", "ill go with the train" and then "i went for a walk" file the
/// walk as a choice.
pub fn _options_on_the_table(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    'l61: for x57 in rt::iter(&rt::b(B::reversed, &[rt::slice(&rt::b(B::list, &[{ let o58 = rt::get(&{ let o60 = v_memory.clone(); if rt::truthy(&o60) { o60 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 11 /* turns */))?; if rt::truthy(&o58) { o58 } else { V::list(vec![]) } }], &[])?, &V::Int(-2), &V::None, &V::None)?], &[])?)? {
        v_turn = x57;
        v_said = rt::str(&{ let o62 = rt::get(&{ let o64 = v_turn.clone(); if rt::truthy(&o64) { o64 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 12 /* user */))?; if rt::truthy(&o62) { o62 } else { rt::k(K + 1 /*  */).clone() } });
        if (rt::truthy(&rt::str(&{ let o65 = rt::get(&{ let o67 = v_turn.clone(); if rt::truthy(&o67) { o67 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 20 /* bot */))?; if rt::truthy(&o65) { o65 } else { rt::k(K + 1 /*  */).clone() } })) && !rt::truthy(&v_said)) {
            continue 'l61;
        }
        if rt::truthy(&self::_a_bare_thing(&[v_said.clone()])?) {
            return Ok(V::Bool(true));
        }
        if rt::truthy(&self::asks(&[v_said.clone()])?) {
            continue 'l61;
        }
        if rt::truthy(&rt::method(&rt::g(n::G_OPTIONS), "search", &[v_said.clone()], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__options_on_the_table: rt::Sig = rt::Sig { name: "_options_on_the_table", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Whether the last thing they said is a choice this reader could not name.
///
/// A line the store already holds is the one exception: it was named when it was said.
pub fn _a_choice_reached_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_kept_line = a[1].clone();
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    'l72: for x68 in rt::iter(&rt::b(B::reversed, &[rt::slice(&rt::b(B::list, &[{ let o69 = rt::get(&{ let o71 = v_memory.clone(); if rt::truthy(&o71) { o71 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 11 /* turns */))?; if rt::truthy(&o69) { o69 } else { V::list(vec![]) } }], &[])?, &V::Int(-3), &V::None, &V::None)?], &[])?)? {
        v_turn = x68;
        v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o73 = rt::get(&{ let o75 = v_turn.clone(); if rt::truthy(&o75) { o75 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 12 /* user */))?; if rt::truthy(&o73) { o73 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
        if (!rt::truthy(&v_said) || rt::truthy(&self::asks(&[v_said.clone()])?)) {
            continue 'l72;
        }
        if (rt::contains(&v_said, rt::k(K + 15 /* ? */))? || rt::truthy(&rt::method(&rt::g(n::G_OPENING_QUESTION), "match", &[v_said.clone()], &[])?)) {
            continue 'l72;
        }
        if (rt::truthy(&v_kept_line) && rt::eq(&rt::lower(&v_said)?, &rt::lower(&rt::str(&v_kept_line))?)) {
            return Ok(V::Bool(false));
        }
        return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_REACHES_FOR_A_CHOICE), "search", &[v_said.clone()], &[])?)));
    }
    return Ok(V::Bool(false));
}
static SIG__a_choice_reached_for: rt::Sig = rt::Sig { name: "_a_choice_reached_for", params: &["memory", "kept_line"], positional: 2, vararg: false, kwarg: false };

/// Whether the last thing they said was a plan still going: "im going for a run".
///
/// A plan is read and refused rather than unreadable, so the ask after it can be answered with
/// the truth ("Nothing settled yet.") instead of the module standing down.
pub fn _a_plan_since(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_match = V::Undef;
    'l80: for x76 in rt::iter(&rt::b(B::reversed, &[rt::slice(&rt::b(B::list, &[{ let o77 = rt::get(&{ let o79 = v_memory.clone(); if rt::truthy(&o79) { o79 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 11 /* turns */))?; if rt::truthy(&o77) { o77 } else { V::list(vec![]) } }], &[])?, &V::Int(-3), &V::None, &V::None)?], &[])?)? {
        v_turn = x76;
        v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o81 = rt::get(&{ let o83 = v_turn.clone(); if rt::truthy(&o83) { o83 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 12 /* user */))?; if rt::truthy(&o81) { o81 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
        if (!rt::truthy(&v_said) || rt::truthy(&self::asks(&[v_said.clone()])?) || rt::contains(&v_said, rt::k(K + 15 /* ? */))?) {
            continue 'l80;
        }
        'l85: for x84 in rt::iter(&rt::g(n::G_GOING))? {
            v_pattern = x84;
            v_match = rt::method(&v_pattern, "search", &[rt::lower(&v_said)?], &[])?;
            if rt::truthy(&v_match) {
                return Ok(V::Bool(rt::truthy(&self::_an_activity(&[{ let o86 = self::_the_thing(&[rt::method(&v_match, "group", &[rt::k(K + 16 /* what */).clone()], &[])?])?; if rt::truthy(&o86) { o86 } else { rt::k(K + 1 /*  */).clone() } }])?)));
            }
        }
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(false));
}
static SIG__a_plan_since: rt::Sig = rt::Sig { name: "_a_plan_since", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Keep the thing they settled on. A later choice is the one they settled on.
pub fn observe(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_reading = V::Undef;
    v_reading = self::read(&[v_text.clone()])?;
    if (!rt::truthy(&v_reading) || !rt::isa(&v_memory, &[B::dict])) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::get(&v_reading, rt::k(K + 18 /* corrects */))?) && !(rt::truthy(&self::the_decision(&[v_memory.clone()])?) || rt::truthy(&self::_options_on_the_table(&[v_memory.clone()])?))) {
        return Ok(V::None);
    }
    if (!rt::truthy(&rt::index(&v_reading, rt::k(K + 17 /* settled */))?) && !rt::truthy(&rt::get(&v_reading, rt::k(K + 18 /* corrects */))?) && !rt::truthy(&self::_options_on_the_table(&[v_memory.clone()])?)) {
        return Ok(V::None);
    }
    let w89 = { let mut d87 = rt::Dict::default();
rt::dict_put(&mut d87, rt::k(K + 16 /* what */).clone(), rt::index(&v_reading, rt::k(K + 16 /* what */))?)?;
rt::dict_put(&mut d87, rt::k(K + 21 /* line */).clone(), rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o88 = v_text.clone(); if rt::truthy(&o88) { o88 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?)?;
V::dict(d87) };
    rt::set_index(&v_memory, rt::k(K + 22 /* decided */), w89)?;
    return Ok(rt::index(&v_memory, rt::k(K + 22 /* decided */))?);
}
static SIG_observe: rt::Sig = rt::Sig { name: "observe", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The plan the chat has already said back to them, latest first, or None.
///
/// A plan the bot never said back is not one the chat settled: "im learning to swim" files the
/// plan "Swim", and "you settled on Swim" is a decision they never made. A plan the bot has
/// already confirmed - "Got it - you are going to Cornwall in September." - is the chat settled,
/// and the ask about it must not be told the chat settled nothing.
pub fn _the_plan_on_record(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_user = V::Undef;
    let mut v_plans = V::Undef;
    let mut v_plan = V::Undef;
    let mut v_words = V::Undef;
    v_user = if rt::isa(&v_memory, &[B::dict]) { rt::get(&{ let o91 = v_memory.clone(); if rt::truthy(&o91) { o91 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 12 /* user */))? } else { V::None };
    if !rt::isa(&v_user, &[B::dict]) {
        return Ok(V::None);
    }
    v_plans = if rt::truthy(&rt::get(&v_user, rt::k(K + 23 /* plan */))?) { V::list(vec![rt::get(&v_user, rt::k(K + 23 /* plan */))?]) } else { V::list(vec![]) };
    if rt::isa(&rt::get(&v_user, rt::k(K + 24 /* plans */))?, &[B::list]) {
        v_plans = rt::add(&rt::b(B::list, &[rt::index(&v_user, rt::k(K + 24 /* plans */))?], &[])?, &v_plans)?;
    }
    'l95: for x92 in rt::iter(&rt::b(B::reversed, &[V::list({ let mut l93: Vec<V> = Vec::new();
    for x94 in rt::iter(&v_plans)? {
    let v_p = x94;
    if !rt::truthy(&v_p) { continue; }
    l93.push(v_p.clone());
    }
l93 })], &[])?)? {
        v_plan = x92;
        v_plan = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o96 = v_plan.clone(); if rt::truthy(&o96) { o96 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
        v_words = V::list({ let mut l97: Vec<V> = Vec::new();
        for x98 in rt::iter(&rt::split(&rt::method(&rt::lower(&v_plan)?, "replace", &[rt::k(K + 25 /* , */).clone(), rt::k(K + 0 /*   */).clone()], &[])?)?)? {
        let v_w = x98;
        if !rt::gt(&V::int(rt::len(&v_w)?), &V::Int(2))? { continue; }
        l97.push(v_w.clone());
        }
l97 });
        if (rt::truthy(&v_words) && rt::truthy(&self::said_back(&[v_memory.clone(), v_words.clone()])?)) {
            return Ok(v_plan.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_plan_on_record: rt::Sig = rt::Sig { name: "_the_plan_on_record", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Whether an earlier reply of the bot already said these words.
pub fn said_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    'l103: for x99 in rt::iter(&rt::b(B::list, &[{ let o100 = rt::get(&{ let o102 = v_memory.clone(); if rt::truthy(&o102) { o102 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 11 /* turns */))?; if rt::truthy(&o100) { o100 } else { V::list(vec![]) } }], &[])?)? {
        v_turn = x99;
        v_said = rt::lower(&rt::str(&{ let o104 = rt::get(&{ let o106 = v_turn.clone(); if rt::truthy(&o106) { o106 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 20 /* bot */))?; if rt::truthy(&o104) { o104 } else { rt::k(K + 1 /*  */).clone() } }))?;
        if (rt::truthy(&v_said) && { let mut r107 = true;
        'g107: for x108 in rt::iter(&v_words)? {
        let v_w = x108;
        if !rt::contains(&v_said, &v_w)? { r107 = false; break 'g107; }
        }
r107 }) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG_said_back: rt::Sig = rt::Sig { name: "said_back", params: &["memory", "words"], positional: 2, vararg: false, kwarg: false };

/// The choice on record, or None.
pub fn the_decision(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_held = V::Undef;
    v_held = if rt::isa(&v_memory, &[B::dict]) { rt::get(&{ let o110 = v_memory.clone(); if rt::truthy(&o110) { o110 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 22 /* decided */))? } else { V::None };
    if (rt::isa(&v_held, &[B::dict]) && rt::truthy(&rt::strip(&rt::str(&{ let o111 = rt::get(&v_held, rt::k(K + 16 /* what */))?; if rt::truthy(&o111) { o111 } else { rt::k(K + 1 /*  */).clone() } }))?)) {
        return Ok(v_held.clone());
    }
    return Ok(V::None);
}
static SIG_the_decision: rt::Sig = rt::Sig { name: "the_decision", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Whether the line is asking back what the chat settled on.
pub fn asks(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_low = V::Undef;
    v_low = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o112 = v_text.clone(); if rt::truthy(&o112) { o112 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_ASK), "search", &[v_low.clone()], &[])?)));
}
static SIG_asks: rt::Sig = rt::Sig { name: "asks", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The thing an ask expects to hear back ("did we settle on spain"), or None.
pub fn the_guess(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_match = V::Undef;
    v_low = rt::method(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o113 = v_text.clone(); if rt::truthy(&o113) { o113 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?, "strip", &[rt::k(K + 5 /*  ?.!, */).clone()], &[])?;
    v_match = rt::method(&rt::g(n::G_GUESSING_ASK), "search", &[v_low.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    return Ok(self::_the_thing(&[rt::method(&v_match, "group", &[rt::k(K + 16 /* what */).clone()], &[])?])?);
}
static SIG_the_guess: rt::Sig = rt::Sig { name: "the_guess", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether the thing guessed is the thing on record: "spain" is "spain in may".
pub fn _the_same_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_held = a[1].clone();
    let mut v_one = V::Undef;
    let mut v_other = V::Undef;
    let mut v_first = V::Undef;
    let mut v_second = V::Undef;
    let mut v_verb_one = V::Undef;
    let mut v_verb_two = V::Undef;
    v_one = rt::method(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o114 = v_said.clone(); if rt::truthy(&o114) { o114 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?, "strip", &[rt::k(K + 5 /*  ?.!, */).clone()], &[])?;
    v_other = rt::method(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o115 = v_held.clone(); if rt::truthy(&o115) { o115 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?, "strip", &[rt::k(K + 5 /*  ?.!, */).clone()], &[])?;
    if (!rt::truthy(&v_one) || !rt::truthy(&v_other)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&v_one, "startswith", &[rt::k(K + 26 /* to  */).clone()], &[])?) {
        v_one = rt::slice(&v_one, &V::Int(3), &V::None, &V::None)?;
    }
    if rt::truthy(&rt::method(&v_other, "startswith", &[rt::k(K + 26 /* to  */).clone()], &[])?) {
        v_other = rt::slice(&v_other, &V::Int(3), &V::None, &V::None)?;
    }
    if (rt::eq(&v_one, &v_other) || rt::contains(&v_other, &v_one)? || rt::contains(&v_one, &v_other)?) {
        return Ok(V::Bool(true));
    }
    let p116_0 = rt::split(&v_one)?;
    let p116_1 = rt::split(&v_other)?;
    v_first = p116_0;
    v_second = p116_1;
    if (rt::gt(&V::int(rt::len(&v_first)?), &V::Int(2))? && rt::gt(&V::int(rt::len(&v_second)?), &V::Int(2))? && rt::eq(&rt::slice(&v_first, &V::Int(1), &V::None, &V::None)?, &rt::slice(&v_second, &V::Int(1), &V::None, &V::None)?)) {
        let p117_0 = rt::index(&v_first, &V::Int(0))?;
        let p117_1 = rt::index(&v_second, &V::Int(0))?;
        v_verb_one = p117_0;
        v_verb_two = p117_1;
        return Ok(V::Bool((rt::gt(&V::int(rt::len(&v_verb_one)?), &V::Int(2))? && rt::gt(&V::int(rt::len(&v_verb_two)?), &V::Int(2))? && rt::eq(&rt::slice(&v_verb_one, &V::None, &V::Int(3), &V::None)?, &rt::slice(&v_verb_two, &V::None, &V::Int(3), &V::None)?))));
    }
    return Ok(V::Bool(false));
}
static SIG__the_same_thing: rt::Sig = rt::Sig { name: "_the_same_thing", params: &["said", "held"], positional: 2, vararg: false, kwarg: false };

/// The thing in second person, in the case they typed it: "fixing mine" -> "fixing yours".
pub fn _said_to_you(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_swapped = V::Undef;
    v_words = V::list(vec![]);
    'l120: for x118 in rt::iter(&rt::split(&rt::str(&{ let o119 = v_thing.clone(); if rt::truthy(&o119) { o119 } else { rt::k(K + 1 /*  */).clone() } }))?)? {
        v_word = x118;
        v_bare = rt::method(&v_word, "strip", &[rt::k(K + 27 /* .,!?;: */).clone()], &[])?;
        v_swapped = rt::get(&rt::g(n::G_TO_YOU), &rt::lower(&v_bare)?)?;
        let _ = rt::method(&v_words, "append", &[if rt::truthy(&v_swapped) { v_swapped.clone() } else { v_word.clone() }], &[])?;
    }
    return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[v_words.clone()], &[])?);
}
static SIG__said_to_you: rt::Sig = rt::Sig { name: "_said_to_you", params: &["thing"], positional: 1, vararg: false, kwarg: false };

/// True for a decision stated as what they will do: "to give up sugar", "to take the job".
pub fn _a_verb_phrase(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::split(&rt::str(&{ let o121 = v_thing.clone(); if rt::truthy(&o121) { o121 } else { rt::k(K + 1 /*  */).clone() } }))?;
    return Ok(V::Bool((rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))? && rt::eq_str(&rt::lower(&rt::index(&v_words, &V::Int(0))?)?, "to"))));
}
static SIG__a_verb_phrase: rt::Sig = rt::Sig { name: "_a_verb_phrase", params: &["thing"], positional: 1, vararg: false, kwarg: false };

/// The choice in a sentence: "the blue one" -> "You went with the blue one.".
pub fn _the_choice_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    if rt::truthy(&self::_a_verb_phrase(&[v_thing.clone()])?) {
        return Ok(rt::add(&rt::add(rt::k(K + 28 /* You decided  */), &v_thing)?, rt::k(K + 29 /* . */))?);
    }
    return Ok(rt::add(&rt::add(rt::k(K + 30 /* You went with  */), &v_thing)?, rt::k(K + 29 /* . */))?);
}
static SIG__the_choice_said: rt::Sig = rt::Sig { name: "_the_choice_said", params: &["thing"], positional: 1, vararg: false, kwarg: false };

/// The thing where it opens the sentence: "fixing yours" -> "Fixing yours".
pub fn _at_the_start(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    return Ok(if rt::truthy(&v_thing) { rt::add(&rt::method(&rt::slice(&v_thing, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_thing, &V::Int(1), &V::None, &V::None)?)? } else { v_thing.clone() });
}
static SIG__at_the_start: rt::Sig = rt::Sig { name: "_at_the_start", params: &["thing"], positional: 1, vararg: false, kwarg: false };

/// True when the ask names a thing the choice on record is not about.
///
/// "my boiler is playing up" / "what did i decide about the boiler": the person is asking about
/// the boiler, and the chat never settled on one, so naming the dog would be a false memory and
/// "nothing settled yet" would throw away the boiler answer. The module stands down instead.
pub fn _asks_about_another_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_held = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_held_text = V::Undef;
    let mut v_words = V::Undef;
    let mut v_named = V::Undef;
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o122 = v_text.clone(); if rt::truthy(&o122) { o122 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    v_held_text = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o123 = rt::get(&{ let o125 = v_held.clone(); if rt::truthy(&o125) { o125 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 16 /* what */))?; if rt::truthy(&o123) { o123 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if rt::truthy(&rt::method(&rt::g(n::G_COMPANION), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    v_words = V::list({ let mut l126: Vec<V> = Vec::new();
    for x127 in rt::iter(&rt::split(&v_said)?)? {
    let v_w = x127;
    l126.push(rt::method(&v_w, "strip", &[rt::k(K + 31 /* !\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~ */).clone()], &[])?);
    }
l126 });
    v_named = V::list({ let mut l128: Vec<V> = Vec::new();
    for x129 in rt::iter(&v_words)? {
    let v_w = x129;
    if !(rt::truthy(&v_w) && !rt::contains(&rt::g(n::G_ASK_FRAME), &v_w)? && !rt::contains(&rt::g(n::G_NOT_A_SUBJECT), &v_w)? && !rt::contains(&rt::g(n::G_DOING), &v_w)? && rt::gt(&V::int(rt::len(&v_w)?), &V::Int(2))? && !rt::truthy(&rt::method(&v_w, "isdigit", &[], &[])?)) { continue; }
    l128.push(v_w.clone());
    }
l128 });
    if !rt::truthy(&v_named) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!{ let mut r130 = false;
    'g130: for x131 in rt::iter(&v_named)? {
    let v_w = x131;
    if (rt::contains(&v_held_text, &v_w)? || (rt::gt(&V::int(rt::len(&v_w)?), &V::Int(3))? && rt::truthy(&rt::method(&v_held_text, "startswith", &[rt::slice(&v_w, &V::None, &V::Int(4), &V::None)?], &[])?))) { r130 = true; break 'g130; }
    }
r130 }));
}
static SIG__asks_about_another_thing: rt::Sig = rt::Sig { name: "_asks_about_another_thing", params: &["text", "held"], positional: 2, vararg: false, kwarg: false };

/// The reply to an ask that wants the choice back, or None when the line is not one.
///
/// With nothing settled the answer says so: a choice the chat never made is not a fact, and
/// "you haven't picked one yet" is the one true thing to say.
pub fn answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_held = V::Undef;
    let mut v_moved_on = V::Undef;
    let mut v_plan = V::Undef;
    let mut v_pair = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_guess = V::Undef;
    if !rt::truthy(&self::asks(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    v_held = self::the_decision(&[v_memory.clone()])?;
    if rt::truthy(&v_held) {
        v_moved_on = self::_options_since(&[v_memory.clone(), rt::get(&v_held, rt::k(K + 21 /* line */))?])?;
        if (rt::truthy(&v_moved_on) && !rt::truthy(&self::_a_choice_reached_for(&[v_memory.clone(), rt::get(&v_held, rt::k(K + 21 /* line */))?])?)) {
            return Ok(crate::compose::pick(&[V::list(vec![rt::add(&rt::add(rt::k(K + 32 /* Nothing settled yet:  */), &v_moved_on)?, rt::k(K + 29 /* . */))?, rt::add(&rt::add(rt::k(K + 33 /* Not yet:  */), &v_moved_on)?, rt::k(K + 29 /* . */))?, rt::add(&rt::add(rt::k(K + 34 /* Neither one yet:  */), &v_moved_on)?, rt::k(K + 29 /* . */))?]), v_memory.clone(), rt::str(&{ let o132 = v_text.clone(); if rt::truthy(&o132) { o132 } else { rt::k(K + 1 /*  */).clone() } })])?);
        }
    }
    if (rt::truthy(&v_held) && !rt::truthy(&self::the_guess(&[v_text.clone()])?) && rt::truthy(&self::_asks_about_another_thing(&[v_text.clone(), v_held.clone()])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&v_held) && rt::truthy(&self::_a_choice_reached_for(&[v_memory.clone(), rt::get(&v_held, rt::k(K + 21 /* line */))?])?)) {
        return Ok(V::None);
    }
    if !rt::truthy(&v_held) {
        if (rt::truthy(&self::_asks_about_another_thing(&[v_text.clone(), v_held.clone()])?) && !rt::truthy(&self::the_guess(&[v_text.clone()])?)) {
            return Ok(V::None);
        }
        v_plan = self::_the_plan_on_record(&[v_memory.clone()])?;
        if (rt::truthy(&v_plan) && rt::truthy(&rt::method(&rt::g(n::G_DECIDING_WORD), "search", &[rt::str(&{ let o133 = v_text.clone(); if rt::truthy(&o133) { o133 } else { rt::k(K + 1 /*  */).clone() } })], &[])?) && !rt::truthy(&self::_asks_about_another_thing(&[v_text.clone(), { let mut d134 = rt::Dict::default();
rt::dict_put(&mut d134, rt::k(K + 16 /* what */).clone(), v_plan.clone())?;
V::dict(d134) }])?)) {
            return Ok(crate::compose::pick(&[V::list(vec![rt::add(&rt::add(rt::k(K + 35 /* You settled on  */), &v_plan)?, rt::k(K + 29 /* . */))?, rt::add(&rt::add(rt::k(K + 36 /* That's settled:  */), &v_plan)?, rt::k(K + 29 /* . */))?, rt::add(&rt::add(rt::k(K + 37 /* The chat settled it:  */), &v_plan)?, rt::k(K + 29 /* . */))?]), v_memory.clone(), rt::str(&{ let o135 = v_text.clone(); if rt::truthy(&o135) { o135 } else { rt::k(K + 1 /*  */).clone() } })])?);
        }
        if rt::truthy(&self::_a_choice_reached_for(&[v_memory.clone(), V::None])?) {
            if !(rt::truthy(&rt::method(&rt::g(n::G_DECIDING_WORD), "search", &[rt::str(&{ let o136 = v_text.clone(); if rt::truthy(&o136) { o136 } else { rt::k(K + 1 /*  */).clone() } })], &[])?) && rt::truthy(&self::_a_plan_since(&[v_memory.clone()])?)) {
                return Ok(V::None);
            }
        }
        v_pair = self::_the_pair_left_open(&[v_memory.clone()])?;
        if rt::truthy(&v_pair) {
            return Ok(crate::compose::pick(&[V::list(vec![rt::add(&rt::add(rt::k(K + 32 /* Nothing settled yet:  */), &v_pair)?, rt::k(K + 29 /* . */))?, rt::add(&rt::add(rt::k(K + 33 /* Not yet:  */), &v_pair)?, rt::k(K + 29 /* . */))?, rt::add(&rt::add(rt::k(K + 34 /* Neither one yet:  */), &v_pair)?, rt::k(K + 29 /* . */))?]), v_memory.clone(), rt::str(&{ let o137 = v_text.clone(); if rt::truthy(&o137) { o137 } else { rt::k(K + 1 /*  */).clone() } })])?);
        }
        return Ok(crate::compose::pick(&[V::list(vec![rt::k(K + 38 /* Nothing settled yet. */).clone(), rt::k(K + 39 /* You haven't picked one yet. */).clone(), rt::k(K + 40 /* You haven't settled on one yet. */).clone()]), v_memory.clone(), rt::str(&{ let o138 = v_text.clone(); if rt::truthy(&o138) { o138 } else { rt::k(K + 1 /*  */).clone() } })])?);
    }
    v_thing = self::_said_to_you(&[rt::get(&v_held, rt::k(K + 16 /* what */))?])?;
    v_guess = self::the_guess(&[v_text.clone()])?;
    if rt::truthy(&self::_a_verb_phrase(&[rt::get(&v_held, rt::k(K + 16 /* what */))?])?) {
        if rt::truthy(&v_guess) {
            if rt::truthy(&self::_the_same_thing(&[v_guess.clone(), rt::get(&v_held, rt::k(K + 16 /* what */))?])?) {
                return Ok(crate::compose::pick(&[V::list(vec![rt::add(&rt::add(rt::k(K + 41 /* That's right: you decided  */), &v_thing)?, rt::k(K + 29 /* . */))?, rt::add(&rt::add(rt::k(K + 42 /* Yes - you decided  */), &v_thing)?, rt::k(K + 29 /* . */))?]), v_memory.clone(), rt::str(&{ let o139 = v_text.clone(); if rt::truthy(&o139) { o139 } else { rt::k(K + 1 /*  */).clone() } })])?);
            }
            return Ok(crate::compose::pick(&[V::list(vec![rt::add(&rt::add(rt::k(K + 43 /* Not quite: you decided  */), &v_thing)?, rt::k(K + 29 /* . */))?, rt::add(&rt::add(rt::k(K + 44 /* The other one: you decided  */), &v_thing)?, rt::k(K + 29 /* . */))?]), v_memory.clone(), rt::str(&{ let o140 = v_text.clone(); if rt::truthy(&o140) { o140 } else { rt::k(K + 1 /*  */).clone() } })])?);
        }
        return Ok(crate::compose::pick(&[V::list(vec![rt::add(&rt::add(rt::k(K + 28 /* You decided  */), &v_thing)?, rt::k(K + 29 /* . */))?, rt::add(&rt::add(rt::k(K + 28 /* You decided  */), &v_thing)?, rt::k(K + 45 /* , in the end. */))?]), v_memory.clone(), rt::str(&{ let o141 = v_text.clone(); if rt::truthy(&o141) { o141 } else { rt::k(K + 1 /*  */).clone() } })])?);
    }
    if rt::truthy(&v_guess) {
        if rt::truthy(&self::_the_same_thing(&[v_guess.clone(), rt::get(&v_held, rt::k(K + 16 /* what */))?])?) {
            return Ok(crate::compose::pick(&[V::list(vec![rt::add(&rt::add(rt::k(K + 46 /* Yes -  */), &v_thing)?, rt::k(K + 45 /* , in the end. */))?, rt::add(&rt::add(rt::k(K + 47 /* That's right:  */), &v_thing)?, rt::k(K + 29 /* . */))?, rt::add(&rt::add(rt::k(K + 48 /* Yes,  */), &v_thing)?, rt::k(K + 29 /* . */))?]), v_memory.clone(), rt::str(&{ let o142 = v_text.clone(); if rt::truthy(&o142) { o142 } else { rt::k(K + 1 /*  */).clone() } })])?);
        }
        return Ok(crate::compose::pick(&[V::list(vec![rt::add(&rt::add(rt::k(K + 49 /* No -  */), &v_thing)?, rt::k(K + 45 /* , in the end. */))?, rt::add(&rt::add(rt::k(K + 50 /* Not quite:  */), &v_thing)?, rt::k(K + 45 /* , in the end. */))?, rt::add(&rt::add(rt::k(K + 51 /* The other one:  */), &v_thing)?, rt::k(K + 29 /* . */))?]), v_memory.clone(), rt::str(&{ let o143 = v_text.clone(); if rt::truthy(&o143) { o143 } else { rt::k(K + 1 /*  */).clone() } })])?);
    }
    return Ok(crate::compose::pick(&[V::list(vec![rt::add(&self::_at_the_start(&[v_thing.clone()])?, rt::k(K + 45 /* , in the end. */))?, rt::add(&rt::add(rt::k(K + 35 /* You settled on  */), &v_thing)?, rt::k(K + 29 /* . */))?, self::_the_choice_said(&[v_thing.clone()])?]), v_memory.clone(), rt::str(&{ let o144 = v_text.clone(); if rt::truthy(&o144) { o144 } else { rt::k(K + 1 /*  */).clone() } })])?);
}
static SIG_answer: rt::Sig = rt::Sig { name: "answer", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_LEAD_IN, rt::pattern(rt::k(K + 52 /* ^(?:ok(?:ay)?|so|right|well|then|hmm|oh|and|but)[, ]+ */), &V::Int(2))?);
    rt::gset(n::G_SETTLING, V::tuple(vec![rt::pattern(rt::k(K + 53), &V::Int(0))?, rt::pattern(rt::k(K + 54), &V::Int(0))?, rt::pattern(rt::k(K + 55), &V::Int(0))?, rt::pattern(rt::k(K + 56 /* \\b(?:i|we)\\s+(?:go|went|goes)\\s+with\\s+(?P<what>.+)$ */), &V::Int(0))?]));
    rt::gset(n::G_GOING, V::tuple(vec![rt::pattern(rt::k(K + 57), &V::Int(0))?, rt::pattern(rt::k(K + 58), &V::Int(0))?]));
    rt::gset(n::G_ACTIVITY, rt::b(B::frozenset, &[rt::split(rt::k(K + 59))?], &[])?);
    rt::gset(n::G_CORRECTING_LINE, V::tuple(vec![rt::pattern(rt::k(K + 60 /* ^(?:no|nah|nope)[,:]\\s*(?:i mean(?:t)?[, ]+)?(?P<what>.+)$ */), &V::Int(0))?, rt::pattern(rt::k(K + 61 /* ^(?:no|nah|nope)\\s+i mean(?:t)?[, ]+(?P<what>.+)$ */), &V::Int(0))?]));
    rt::gset(n::G_CHOOSING, V::tuple(vec![rt::pattern(rt::k(K + 62), &V::Int(0))?, rt::pattern(rt::k(K + 63 /* \\b(?:i|we)\\s+went for\\s+(?P<what>.+)$ */), &V::Int(0))?, rt::pattern(rt::k(K + 64 /* ^(?P<what>.{2,40}?),?\\s+i (?:think|reckon|suppose)$ */), &V::Int(0))?, rt::pattern(rt::k(K + 65 /* ^(?P<what>(?:a|an|the|some)\\s+[\\w'’-]+(?:\\s+[\\w'’-]+)?)$ */), &V::Int(0))?, rt::pattern(rt::k(K + 66 /* \\bmake it\\s+(?P<what>.+)$ */), &V::Int(0))?, rt::pattern(rt::k(K + 67), &V::Int(0))?, rt::pattern(rt::k(K + 68 /* \\b(?:i|we)\\s+said\\s+(?P<what>.+)$ */), &V::Int(0))?]));
    rt::gset(n::G_OPTIONS, rt::pattern(rt::k(K + 69), &V::Int(2))?);
    rt::gset(n::G_NOT_A_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 70))?], &[])?);
    rt::gset(n::G_CLAUSE_CHOICE, rt::pattern(rt::k(K + 71), &V::Int(2))?);
    rt::gset(n::G_CORRECTING, rt::pattern(rt::k(K + 72 /* ^(?:no|nah|nope|i mean|i meant|wait|sorry)[, ]+ */), &V::Int(2))?);
    rt::gset(n::G_TAIL, rt::pattern(rt::k(K + 73), &V::Int(2))?);
    rt::gset(n::G_IDIOM, rt::b(B::frozenset, &[rt::add(&rt::k(K + 74).clone(), &rt::split(rt::k(K + 75))?)?], &[])?);
    rt::gset(n::G_MOST_WORDS, V::Int(4));
    rt::gset(n::G_ASK, rt::pattern(rt::k(K + 76), &V::Int(0))?);
    rt::gset(n::G_GUESSING_ASK, rt::pattern(rt::k(K + 77), &V::Int(2))?);
    rt::gset(n::G_TO_YOU, rt::k(K + 78).clone());
    rt::gset(n::G_INNER_DECIDE, rt::pattern(rt::k(K + 79), &V::Int(2))?);
    rt::gset(n::G__the_thing, rt::def(&SIG__the_thing, vec![], self::_the_thing));
    rt::gset(n::G_OPTION_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 80))?], &[])?);
    rt::gset(n::G__two_things, rt::def(&SIG__two_things, vec![], self::_two_things));
    rt::gset(n::G__options_since, rt::def(&SIG__options_since, vec![], self::_options_since));
    rt::gset(n::G__the_pair_left_open, rt::def(&SIG__the_pair_left_open, vec![], self::_the_pair_left_open));
    rt::gset(n::G__as_typed, rt::def(&SIG__as_typed, vec![], self::_as_typed));
    rt::gset(n::G_read, rt::def(&SIG_read, vec![], self::read));
    rt::gset(n::G_extract, rt::def(&SIG_extract, vec![], self::extract));
    rt::gset(n::G__an_activity, rt::def(&SIG__an_activity, vec![], self::_an_activity));
    rt::gset(n::G__a_bare_thing, rt::def(&SIG__a_bare_thing, vec![], self::_a_bare_thing));
    rt::gset(n::G__options_on_the_table, rt::def(&SIG__options_on_the_table, vec![], self::_options_on_the_table));
    rt::gset(n::G_REACHES_FOR_A_CHOICE, rt::pattern(rt::k(K + 81), &V::Int(2))?);
    rt::gset(n::G_OPENING_QUESTION, rt::pattern(rt::k(K + 82), &V::Int(2))?);
    rt::gset(n::G__a_choice_reached_for, rt::def(&SIG__a_choice_reached_for, vec![V::Undef, V::None], self::_a_choice_reached_for));
    rt::gset(n::G_DECIDING_WORD, rt::pattern(rt::k(K + 83 /* \\b(?:decid|settl|pick|cho(?:o|s)|decided|deciding)\\w* */), &V::Int(2))?);
    rt::gset(n::G__a_plan_since, rt::def(&SIG__a_plan_since, vec![], self::_a_plan_since));
    rt::gset(n::G_observe, rt::def(&SIG_observe, vec![], self::observe));
    rt::gset(n::G_PLAN_KEYS, rt::k(K + 84).clone());
    rt::gset(n::G__the_plan_on_record, rt::def(&SIG__the_plan_on_record, vec![], self::_the_plan_on_record));
    rt::gset(n::G_said_back, rt::def(&SIG_said_back, vec![], self::said_back));
    rt::gset(n::G_the_decision, rt::def(&SIG_the_decision, vec![], self::the_decision));
    rt::gset(n::G_asks, rt::def(&SIG_asks, vec![], self::asks));
    rt::gset(n::G_the_guess, rt::def(&SIG_the_guess, vec![], self::the_guess));
    rt::gset(n::G__the_same_thing, rt::def(&SIG__the_same_thing, vec![], self::_the_same_thing));
    rt::gset(n::G__said_to_you, rt::def(&SIG__said_to_you, vec![], self::_said_to_you));
    rt::gset(n::G__a_verb_phrase, rt::def(&SIG__a_verb_phrase, vec![], self::_a_verb_phrase));
    rt::gset(n::G__the_choice_said, rt::def(&SIG__the_choice_said, vec![], self::_the_choice_said));
    rt::gset(n::G__at_the_start, rt::def(&SIG__at_the_start, vec![], self::_at_the_start));
    rt::gset(n::G_ASK_FRAME, rt::b(B::frozenset, &[rt::split(rt::k(K + 85))?], &[])?);
    rt::gset(n::G_NOT_A_SUBJECT, rt::b(B::frozenset, &[rt::split(rt::k(K + 86))?], &[])?);
    rt::gset(n::G_DOING, rt::b(B::frozenset, &[rt::split(rt::k(K + 87))?], &[])?);
    rt::gset(n::G_COMPANION_VERBS, rt::b(B::frozenset, &[rt::split(rt::k(K + 88))?], &[])?);
    rt::gset(n::G_COMPANION, rt::pattern(&rt::rem(rt::k(K + 89 /* \\b(?:%s)\\s+(?:with|alongside)\\b */), &rt::method(rt::k(K + 90 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_COMPANION_VERBS, "COMPANION_VERBS")?], &[])?], &[])?)?, &V::Int(0))?);
    rt::gset(n::G__asks_about_another_thing, rt::def(&SIG__asks_about_another_thing, vec![], self::_asks_about_another_thing));
    rt::gset(n::G_answer, rt::def(&SIG_answer, vec![], self::answer));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
