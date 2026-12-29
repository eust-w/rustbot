//! Generated from `bot/memory/condition.py` by tools/py2rs.py.
//!
//! The branch of the last answer that a short line of the person's own words chooses.
//!
//! An answer often offers a side and names the case it is for: "Dogs, by a whisker ... A cat is the
//! kinder choice if you're out all day". When the person then says "i work all day", the answer has
//! already said what that means, and repeating their line back to them ("Got it - you work all day")
//! throws the answer away. This reads the conditions out of the answer we just gave and hands back
//! the consequence of the one their line matches, so the reply can be the choice, not an echo.
//!
//! The match is on a pair of words, not a topic: "all day" is in both lines, where "i had a long day"
//! shares only "day" with "out all day" and is a different thing to say.
//!
//! A case is about the person who asked. "my neighbour works all day" shares "all day" with "if
//! you're out all day" and says nothing about the flat the cat would live in, so it takes no case:
//! the branch is theirs only when the line is about them.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 305;
const K: u32 = 56408;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 24603;
    pub const G_facts: u32 = 24604;
    pub const G_SENTENCE: u32 = 24605;
    pub const G_OPENS: u32 = 24606;
    pub const G_CONDITION_WORD: u32 = 24607;
    pub const G_BREAK: u32 = 24608;
    pub const G_EMPTY: u32 = 24609;
    pub const G_MOST_LETTERS: u32 = 24610;
    pub const G_MOST_CASE: u32 = 24611;
    pub const G_RUNS_ON: u32 = 24612;
    pub const G_PLACE: u32 = 24613;
    pub const G__places: u32 = 24614;
    pub const G__words: u32 = 24615;
    pub const G__pairs: u32 = 24616;
    pub const G_PERSON: u32 = 24617;
    pub const G_MY_PERSON: u32 = 24618;
    pub const G_A_PERSON_IN_IT: u32 = 24619;
    pub const G_A_PLAN: u32 = 24620;
    pub const G_about_someone_else: u32 = 24621;
    pub const G__sentences: u32 = 24622;
    pub const G__one_move: u32 = 24623;
    pub const G_conditions: u32 = 24624;
    pub const G_UNITS: u32 = 24625;
    pub const G_NUMBERS: u32 = 24626;
    pub const G_BELOW: u32 = 24627;
    pub const G_ABOVE: u32 = 24628;
    pub const G_MOST_WORDS_BEFORE: u32 = 24629;
    pub const G__number: u32 = 24630;
    pub const G__measures: u32 = 24631;
    pub const G__tests: u32 = 24632;
    pub const G__meets: u32 = 24633;
    pub const G_chosen: u32 = 24634;
    pub const G_refused: u32 = 24635;
    pub const G__carried: u32 = 24636;
    pub const G__about_a_person: u32 = 24637;
    pub const G__candidates: u32 = 24638;
}


pub fn _places(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    return Ok(V::set({ let mut t1 = rt::Set::default();
    for x2 in rt::iter(&v_words)? {
    let v_word = x2;
    if !rt::contains(&rt::g(n::G_PLACE), &v_word)? { continue; }
    let y1 = v_word.clone();
    rt::set_put(&mut t1, y1)?;
    }
t1 }));
}
static SIG__places: rt::Sig = rt::Sig { name: "_places", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// The words of a line, with the apostrophe taken out so "you're" meets "youre".
pub fn _words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z]+ */).clone(), rt::method(&rt::lower(&rt::str(&{ let o3 = v_text.clone(); if rt::truthy(&o3) { o3 } else { rt::k(K + 1 /*  */).clone() } }))?, "replace", &[rt::k(K + 2 /* ’ */).clone(), rt::k(K + 3 /* ' */).clone()], &[])?], &[])?);
}
static SIG__words: rt::Sig = rt::Sig { name: "_words", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Every two words that sit next to each other and are not both empty ones.
pub fn _pairs(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    return Ok(V::set({ let mut t4 = rt::Set::default();
    for x5 in rt::iter(&rt::b(B::zip, &[v_words.clone(), rt::slice(&v_words, &V::Int(1), &V::None, &V::None)?], &[])?)? {
    let u6 = rt::unpack(&x5, 2)?;
    let v_first = u6[0].clone();
    let v_second = u6[1].clone();
    if !(!rt::contains(&rt::g(n::G_EMPTY), &v_first)? || !rt::contains(&rt::g(n::G_EMPTY), &v_second)?) { continue; }
    let y4 = rt::add(&rt::add(&v_first, rt::k(K + 4 /*   */))?, &v_second)?;
    rt::set_put(&mut t4, y4)?;
    }
t4 }));
}
static SIG__pairs: rt::Sig = rt::Sig { name: "_pairs", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// Whether the line is about one of the people in it rather than the person typing.
///
/// A family word after "my" is not proof on its own - "my wife and i are out all day" is the
/// household and does take the case - but a short line matched on a pair of words is worth less
/// than the echo it replaces when the pair belongs to somebody else, so the reading refuses.
/// The pronoun is the other half: "she works all day" is her day.
pub fn about_someone_else(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_low = V::Undef;
    v_low = rt::method(&rt::lower(&rt::strip(&rt::str(&{ let o7 = v_text.clone(); if rt::truthy(&o7) { o7 } else { rt::k(K + 1 /*  */).clone() } }))?)?, "replace", &[rt::k(K + 2 /* ’ */).clone(), rt::k(K + 3 /* ' */).clone()], &[])?;
    return Ok(V::Bool({ let mut r8 = false;
    'g8: for x9 in rt::iter(&rt::method(&rt::g(n::G_MY_PERSON), "findall", &[v_low.clone()], &[])?)? {
    let v_word = x9;
    if rt::contains(&rt::g(n::G_PERSON), &rt::method(&v_word, "rstrip", &[rt::k(K + 5 /* 's */).clone()], &[])?)? { r8 = true; break 'g8; }
    }
r8 }));
}
static SIG_about_someone_else: rt::Sig = rt::Sig { name: "about_someone_else", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn _sentences(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    return Ok(V::list({ let mut l10: Vec<V> = Vec::new();
    for x11 in rt::iter(&rt::method(&rt::g(n::G_SENTENCE), "findall", &[rt::str(&{ let o12 = v_said.clone(); if rt::truthy(&o12) { o12 } else { rt::k(K + 1 /*  */).clone() } })], &[])?)? {
    let v_part = x11;
    if !rt::truthy(&rt::strip(&v_part)?) { continue; }
    l10.push(rt::strip(&v_part)?);
    }
l10 }));
}
static SIG__sentences: rt::Sig = rt::Sig { name: "_sentences", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The first move of a consequence: a long one is cut at a clause boundary, not dropped.
///
/// "pay a local pest controller, usually 50 to 80 pounds, rather than going up a ladder with a
/// spray - and do not block the entrance, because they will find another way into the house" is
/// one consequence of a case and three sentences' worth of text: what the case is worth saying is
/// its first move, and dropping it for the length of its tail lost the case altogether.
pub fn _one_move(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_consequence = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_piece = V::Undef;
    let mut v_trial = V::Undef;
    v_text = rt::method(&rt::str(&{ let o13 = v_consequence.clone(); if rt::truthy(&o13) { o13 } else { rt::k(K + 1 /*  */).clone() } }), "strip", &[rt::k(K + 6 /*  ,;:-—. */).clone()], &[])?;
    v_kept = v_text.clone();
    if rt::gt(&V::int(rt::len(&v_text)?), &rt::g(n::G_MOST_LETTERS))? {
        v_kept = rt::k(K + 1 /*  */).clone();
        'l15: for x14 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 7 /* ,\\s+|\\s+-\\s+|\\s+\\u2014\\s+ */).clone(), v_text.clone()], &[])?)? {
            v_piece = x14;
            v_trial = if rt::truthy(&v_kept) { rt::add(&rt::add(&v_kept, rt::k(K + 8 /* ,  */))?, &v_piece)? } else { v_piece.clone() };
            if (rt::gt(&V::int(rt::len(&v_trial)?), &rt::g(n::G_MOST_LETTERS))? && rt::truthy(&v_kept)) {
                break 'l15;
            }
            v_kept = v_trial.clone();
        }
    }
    v_kept = rt::method(&v_kept, "strip", &[rt::k(K + 9 /*  ,;:-— */).clone()], &[])?;
    v_kept = rt::b(B::re_sub, &[rt::k(K + 10 /* (?:[\\s,;:]+)(?:and|but|or|so|then|with|plus)$ */).clone(), rt::k(K + 1 /*  */).clone(), v_kept.clone()], &[("flags", V::Int(2))])?;
    return Ok(rt::method(&v_kept, "strip", &[rt::k(K + 9 /*  ,;:-— */).clone()], &[])?);
}
static SIG__one_move: rt::Sig = rt::Sig { name: "_one_move", params: &["consequence"], positional: 1, vararg: false, kwarg: false };

/// [(the case, what the answer says happens in that case)] for every "if" in the answer.
pub fn conditions(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_opening = V::Undef;
    let mut v_before = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_cut = V::Undef;
    let mut v_opening_at = V::Undef;
    let mut v_case = V::Undef;
    let mut v_after = V::Undef;
    let mut v_consequence = V::Undef;
    v_found = V::list(vec![]);
    'l17: for x16 in rt::iter(&self::_sentences(&[v_said.clone()])?)? {
        v_sentence = x16;
        'l19: for x18 in rt::iter(&rt::method(&rt::g(n::G_CONDITION_WORD), "finditer", &[v_sentence.clone()], &[])?)? {
            v_opening = x18;
            v_before = rt::method(&rt::slice(&v_sentence, &V::None, &rt::method(&v_opening, "start", &[], &[])?, &V::None)?, "strip", &[rt::k(K + 9 /*  ,;:-— */).clone()], &[])?;
            if rt::truthy(&rt::method(&rt::g(n::G_CONDITION_WORD), "search", &[v_before.clone()], &[])?) {
                continue 'l19;
            }
            v_rest = rt::strip(&rt::slice(&v_sentence, &rt::method(&v_opening, "end", &[], &[])?, &V::None, &V::None)?)?;
            v_rest = rt::strip(&rt::method(&rt::g(n::G_OPENS), "sub", &[rt::k(K + 1 /*  */).clone(), v_rest.clone()], &[])?)?;
            v_cut = rt::method(&rt::g(n::G_BREAK), "search", &[v_rest.clone()], &[])?;
            if (rt::is_none(&v_cut) && rt::truthy(&v_before) && rt::truthy(&rt::method(&rt::g(n::G_RUNS_ON), "search", &[v_rest.clone()], &[])?)) {
                continue 'l19;
            }
            if (rt::is_none(&v_cut) && !rt::truthy(&v_before)) {
                v_opening_at = rt::b(B::re_search, &[rt::k(K + 11 /* \\s+(?=(?:a|an|the)\\s) */).clone(), v_rest.clone()], &[])?;
                if rt::truthy(&v_opening_at) {
                    v_cut = v_opening_at.clone();
                }
            }
            if (rt::truthy(&v_before) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 12 /* [:;] */).clone(), v_before.clone()], &[])?)) {
                continue 'l19;
            }
            v_case = rt::method(&if rt::truthy(&v_cut) { rt::slice(&v_rest, &V::None, &rt::method(&v_cut, "start", &[], &[])?, &V::None)? } else { v_rest.clone() }, "strip", &[rt::k(K + 6 /*  ,;:-—. */).clone()], &[])?;
            v_after = if rt::truthy(&v_cut) { rt::slice(&v_rest, &rt::method(&v_cut, "start", &[], &[])?, &V::None, &V::None)? } else { rt::k(K + 1 /*  */).clone() };
            v_after = rt::b(B::re_sub, &[rt::k(K + 13 /* ^\\s*(?:,|;|:|\\u2014|\\s-\\s|\\band\\b|\\bthen\\b)\\s* */).clone(), rt::k(K + 1 /*  */).clone(), v_after.clone()], &[("flags", V::Int(2))])?;
            v_consequence = if rt::ge(&V::int(rt::len(&self::_words(&[v_before.clone()])?)?), &V::Int(2))? { v_before.clone() } else { rt::method(&v_after, "strip", &[rt::k(K + 6 /*  ,;:-—. */).clone()], &[])? };
            if (!rt::truthy(&v_case) || !rt::truthy(&v_consequence)) {
                continue 'l19;
            }
            if rt::gt(&V::int(rt::len(&v_case)?), &rt::g(n::G_MOST_CASE))? {
                continue 'l19;
            }
            v_consequence = self::_one_move(&[v_consequence.clone()])?;
            if !rt::truthy(&v_consequence) {
                continue 'l19;
            }
            let _ = rt::method(&v_found, "append", &[V::tuple(vec![v_case.clone(), v_consequence.clone()])], &[])?;
        }
    }
    return Ok(v_found.clone());
}
static SIG_conditions: rt::Sig = rt::Sig { name: "conditions", params: &["said"], positional: 1, vararg: false, kwarg: false };

pub fn _number(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    v_word = rt::method(&rt::str(&{ let o20 = v_word.clone(); if rt::truthy(&o20) { o20 } else { rt::k(K + 1 /*  */).clone() } }), "strip", &[rt::k(K + 14 /* ., */).clone()], &[])?;
    if rt::truthy(&rt::method(&v_word, "isdigit", &[], &[])?) {
        return Ok(rt::b(B::float, &[v_word.clone()], &[])?);
    }
    return Ok(if rt::contains(&rt::g(n::G_NUMBERS), &v_word)? { rt::b(B::float, &[rt::index(&rt::g(n::G_NUMBERS), &v_word)?], &[])? } else { V::None });
}
static SIG__number: rt::Sig = rt::Sig { name: "_number", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// {unit: number} for every "<number> <unit>" in a line, digits or words alike.
pub fn _measures(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_words = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_value = V::Undef;
    v_found = V::dict(rt::Dict::default());
    v_words = rt::b(B::re_findall, &[rt::k(K + 15 /* [a-z0-9.]+ */).clone(), rt::lower(&rt::str(&{ let o22 = v_text.clone(); if rt::truthy(&o22) { o22 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    'l24: for x23 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w25 = x23;
        let u25 = rt::unpack(&w25, 2)?;
        v_index = u25[0].clone();
        v_word = u25[1].clone();
        v_unit = rt::method(&v_word, "rstrip", &[rt::k(K + 16 /* s */).clone()], &[])?;
        if (!rt::contains(&rt::g(n::G_UNITS), &v_unit)? || !rt::truthy(&v_index)) {
            continue 'l24;
        }
        v_value = self::_number(&[rt::index(&v_words, &rt::sub(&v_index, &V::Int(1))?)?])?;
        if (rt::is_none(&v_value) && rt::gt(&v_index, &V::Int(1))? && rt::contains(rt::k(K + 17), &rt::index(&v_words, &rt::sub(&v_index, &V::Int(1))?)?)?) {
            v_value = V::Float(1.0);
        }
        if !rt::is_none(&v_value) {
            let _ = rt::method(&v_found, "setdefault", &[v_unit.clone(), v_value.clone()], &[])?;
        }
    }
    return Ok(v_found.clone());
}
static SIG__measures: rt::Sig = rt::Sig { name: "_measures", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// [(unit, number, "below"|"above")] for every number a case tests.
pub fn _tests(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_case = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_words = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_value = V::Undef;
    let mut v_around = V::Undef;
    let mut v_side = V::Undef;
    v_found = V::list(vec![]);
    v_words = rt::b(B::re_findall, &[rt::k(K + 15 /* [a-z0-9.]+ */).clone(), rt::lower(&rt::str(&{ let o26 = v_case.clone(); if rt::truthy(&o26) { o26 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    'l28: for x27 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w29 = x27;
        let u29 = rt::unpack(&w29, 2)?;
        v_index = u29[0].clone();
        v_word = u29[1].clone();
        v_unit = rt::method(&v_word, "rstrip", &[rt::k(K + 16 /* s */).clone()], &[])?;
        v_value = if rt::truthy(&v_index) { self::_number(&[rt::index(&v_words, &rt::sub(&v_index, &V::Int(1))?)?])? } else { V::None };
        if (!rt::contains(&rt::g(n::G_UNITS), &v_unit)? || rt::is_none(&v_value)) {
            continue 'l28;
        }
        v_around = rt::method(rt::k(K + 4 /*   */), "join", &[rt::slice(&v_words, &rt::b(B::max, &[V::Int(0), rt::sub(&rt::sub(&v_index, &V::Int(1))?, &rt::g(n::G_MOST_WORDS_BEFORE))?], &[])?, &rt::sub(&v_index, &V::Int(1))?, &V::None)?], &[])?;
        v_side = if { let mut r30 = false;
        'g30: for x31 in rt::iter(&rt::g(n::G_BELOW))? {
        let v_lead = x31;
        if rt::contains(&v_around, &v_lead)? { r30 = true; break 'g30; }
        }
r30 } { rt::k(K + 18 /* below */).clone() } else { if { let mut r32 = false;
        'g32: for x33 in rt::iter(&rt::g(n::G_ABOVE))? {
        let v_lead = x33;
        if rt::contains(&v_around, &v_lead)? { r32 = true; break 'g32; }
        }
r32 } { rt::k(K + 19 /* above */).clone() } else { rt::k(K + 1 /*  */).clone() } };
        if rt::truthy(&v_side) {
            let _ = rt::method(&v_found, "append", &[V::tuple(vec![v_unit.clone(), v_value.clone(), v_side.clone()])], &[])?;
        }
    }
    return Ok(v_found.clone());
}
static SIG__tests: rt::Sig = rt::Sig { name: "_tests", params: &["case"], positional: 1, vararg: false, kwarg: false };

/// Whether the numbers the line gives pass the numbers the case tests.
///
/// True when every test is passed, False when one is failed, and None when the case tests
/// nothing this line gives a number for - which leaves the case to the word match alone. The
/// line itself is read, not its words alone: a number is not a word.
pub fn _meets(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_case = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_mine = V::Undef;
    let mut v_judged = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_value = V::Undef;
    let mut v_side = V::Undef;
    let mut v_theirs = V::Undef;
    v_mine = self::_measures(&[v_text.clone()])?;
    v_judged = V::Bool(false);
    'l35: for x34 in rt::iter(&self::_tests(&[v_case.clone()])?)? {
        let w36 = x34;
        let u36 = rt::unpack(&w36, 3)?;
        v_unit = u36[0].clone();
        v_value = u36[1].clone();
        v_side = u36[2].clone();
        if !rt::contains(&v_mine, &v_unit)? {
            continue 'l35;
        }
        v_judged = V::Bool(true);
        v_theirs = rt::index(&v_mine, &v_unit)?;
        if (rt::eq_str(&v_side, "below") && !rt::lt(&v_theirs, &v_value)?) {
            return Ok(V::Bool(false));
        }
        if (rt::eq_str(&v_side, "above") && !rt::gt(&v_theirs, &v_value)?) {
            return Ok(V::Bool(false));
        }
    }
    return Ok(if rt::truthy(&v_judged) { V::Bool(true) } else { V::None });
}
static SIG__meets: rt::Sig = rt::Sig { name: "_meets", params: &["case", "text"], positional: 2, vararg: false, kwarg: false };

/// The consequence the last answer gave for the case this line states, or None.
///
/// Only one reading is allowed: the line has to share a pair of words with the case, so "i work
/// all day" takes the "out all day" branch while "i had a long day" takes nothing. A case that
/// tests a number also has to be passed by their number, because a shared unit says nothing
/// about which side of the test they are on.
pub fn chosen(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_case = V::Undef;
    let mut v_consequence = V::Undef;
    'l38: for x37 in rt::iter(&self::_candidates(&[v_text.clone(), v_said.clone()])?)? {
        let w39 = x37;
        let u39 = rt::unpack(&w39, 2)?;
        v_case = u39[0].clone();
        v_consequence = u39[1].clone();
        if rt::is(&self::_meets(&[v_case.clone(), v_text.clone()])?, &V::Bool(false)) {
            continue 'l38;
        }
        return Ok(v_consequence.clone());
    }
    return Ok(V::None);
}
static SIG_chosen: rt::Sig = rt::Sig { name: "chosen", params: &["text", "said"], positional: 2, vararg: false, kwarg: false };

/// Whether the last answer put a test on the number this line gives, and their number fails.
///
/// The other half of the same reading: "repair it if it is under five years old" is answered
/// "its 8 years old", and the answer's verdict does not apply to them. The caller says the fact
/// back and stops, which is the honest reply - the answer itself already said what to do about
/// the two cases it named, and neither of them is this one.
pub fn refused(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = a[1].clone();
    return Ok(V::Bool({ let mut r40 = false;
    'g40: for x41 in rt::iter(&self::_candidates(&[v_text.clone(), v_said.clone()])?)? {
    let u42 = rt::unpack(&x41, 2)?;
    let v_case = u42[0].clone();
    let v__ = u42[1].clone();
    if rt::is(&self::_meets(&[v_case.clone(), v_text.clone()])?, &V::Bool(false)) { r40 = true; break 'g40; }
    }
r40 }));
}
static SIG_refused: rt::Sig = rt::Sig { name: "refused", params: &["text", "said"], positional: 2, vararg: false, kwarg: false };

/// Whether the line carries what the case turns on, when no pair of words can be shared.
///
/// A case is often one word that matters - "if it is by a door", "if someone in the house is
/// allergic" - and a line that says it in its own words ("its right by the back door", "my son
/// is allergic") shares no pair with it. The words that carry no subject are dropped, and what is
/// left of the case has to be met: all of a short case, and most of a long one, whose tail has
/// picked up the rest of its sentence.
pub fn _carried(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_case_words = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_want = V::Undef;
    let mut v_met = V::Undef;
    v_want = V::set({ let mut t43 = rt::Set::default();
    for x44 in rt::iter(&v_case_words)? {
    let v_w = x44;
    if !!rt::contains(&rt::g(n::G_EMPTY), &v_w)? { continue; }
    let y43 = v_w.clone();
    rt::set_put(&mut t43, y43)?;
    }
t43 });
    if !rt::truthy(&v_want) {
        return Ok(V::Bool(false));
    }
    v_met = rt::bit_and(&v_want, &rt::b(B::set, &[v_words.clone()], &[])?)?;
    if !rt::truthy(&v_met) {
        return Ok(V::Bool(false));
    }
    return Ok({ let o45 = V::Bool(rt::eq(&V::int(rt::len(&v_met)?), &V::int(rt::len(&v_want)?))); if rt::truthy(&o45) { o45 } else { V::Bool((rt::ge(&V::int(rt::len(&v_want)?), &V::Int(3))? && rt::ge(&rt::mul(&V::int(rt::len(&v_met)?), &V::Int(2))?, &V::int(rt::len(&v_want)?))?)) } });
}
static SIG__carried: rt::Sig = rt::Sig { name: "_carried", params: &["case_words", "words"], positional: 2, vararg: false, kwarg: false };

/// Whether the case itself names somebody, so a line about theirs can be that case.
pub fn _about_a_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_case_words = a[0].clone();
    return Ok(V::Bool({ let mut r46 = false;
    'g46: for x47 in rt::iter(&v_case_words)? {
    let v_w = x47;
    if rt::contains(&rt::g(n::G_A_PERSON_IN_IT), &rt::method(&v_w, "rstrip", &[rt::k(K + 5 /* 's */).clone()], &[])?)? { r46 = true; break 'g46; }
    }
r46 }));
}
static SIG__about_a_person: rt::Sig = rt::Sig { name: "_about_a_person", params: &["case_words"], positional: 1, vararg: false, kwarg: false };

/// The (case, consequence) pairs of the answer this line can be matched to in words.
pub fn _candidates(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_found = V::Undef;
    let mut v_case = V::Undef;
    let mut v_consequence = V::Undef;
    let mut v_case_words = V::Undef;
    let mut v_halves = V::Undef;
    let mut v_hit = V::Undef;
    let mut v_half = V::Undef;
    let mut v_theirs = V::Undef;
    let mut v_ours = V::Undef;
    if rt::truthy(&rt::method(&rt::g(n::G_A_PLAN), "search", &[rt::str(&{ let o48 = v_text.clone(); if rt::truthy(&o48) { o48 } else { rt::k(K + 1 /*  */).clone() } })], &[])?) {
        return Ok(V::list(vec![]));
    }
    v_words = self::_words(&[v_text.clone()])?;
    if (!rt::truthy(&v_words) || rt::gt(&V::int(rt::len(&v_words)?), &V::Int(8))?) {
        return Ok(V::list(vec![]));
    }
    v_mine = self::_pairs(&[v_words.clone()])?;
    v_found = V::list(vec![]);
    'l50: for x49 in rt::iter(&self::conditions(&[v_said.clone()])?)? {
        let w51 = x49;
        let u51 = rt::unpack(&w51, 2)?;
        v_case = u51[0].clone();
        v_consequence = u51[1].clone();
        v_case_words = self::_words(&[v_case.clone()])?;
        v_halves = V::list({ let mut l52: Vec<V> = Vec::new();
        for x53 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 20 /* \\bor\\b|\\bwhen\\b */).clone(), v_case.clone()], &[("flags", V::Int(2))])?)? {
        let v_one = x53;
        if !rt::truthy(&rt::strip(&v_one)?) { continue; }
        l52.push(self::_words(&[v_one.clone()])?);
        }
l52 });
        v_hit = V::Bool(false);
        'l55: for x54 in rt::iter(&v_halves)? {
            v_half = x54;
            if !(rt::meets(&v_mine, &self::_pairs(&[v_half.clone()])?)? || rt::truthy(&self::_carried(&[v_half.clone(), v_words.clone()])?)) {
                continue 'l55;
            }
            let p56_0 = self::_places(&[v_half.clone()])?;
            let p56_1 = self::_places(&[v_words.clone()])?;
            v_theirs = p56_0;
            v_ours = p56_1;
            if (rt::truthy(&v_theirs) && rt::truthy(&v_ours) && !rt::meets(&v_theirs, &v_ours)?) {
                continue 'l55;
            }
            v_hit = V::Bool(true);
            break 'l55;
        }
        if !rt::truthy(&v_hit) {
            continue 'l50;
        }
        if (rt::truthy(&self::about_someone_else(&[v_text.clone()])?) && !rt::truthy(&self::_about_a_person(&[v_case_words.clone()])?)) {
            continue 'l50;
        }
        let _ = rt::method(&v_found, "append", &[V::tuple(vec![v_case.clone(), v_consequence.clone()])], &[])?;
    }
    return Ok(v_found.clone());
}
static SIG__candidates: rt::Sig = rt::Sig { name: "_candidates", params: &["text", "said"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_facts, rt::import_from(crate::memory::ID, "facts")?);
    rt::gset(n::G_SENTENCE, rt::pattern(rt::k(K + 21 /* (?:(?:\\d\\.\\d)|[^.!?])+[.!?]? */), &V::Int(0))?);
    rt::gset(n::G_OPENS, rt::pattern(rt::k(K + 22 /* ^(?:if|when|unless|in case)\\s+ */), &V::Int(2))?);
    rt::gset(n::G_CONDITION_WORD, rt::pattern(rt::k(K + 23 /* \\b(?:if|when|unless|in case)\\b */), &V::Int(2))?);
    rt::gset(n::G_BREAK, rt::pattern(rt::k(K + 24 /* \\s*(?:,|;|:|\\u2014|\\s-\\s|\\band then\\b|\\bthen\\b) */), &V::Int(2))?);
    rt::gset(n::G_EMPTY, rt::b(B::frozenset, &[rt::split(rt::k(K + 25))?], &[])?);
    rt::gset(n::G_MOST_LETTERS, V::Int(90));
    rt::gset(n::G_MOST_CASE, V::Int(60));
    rt::gset(n::G_RUNS_ON, rt::pattern(rt::k(K + 26), &V::Int(2))?);
    rt::gset(n::G_PLACE, rt::b(B::frozenset, &[rt::split(rt::k(K + 27))?], &[])?);
    rt::gset(n::G__places, rt::def(&SIG__places, vec![], self::_places));
    rt::gset(n::G__words, rt::def(&SIG__words, vec![], self::_words));
    rt::gset(n::G__pairs, rt::def(&SIG__pairs, vec![], self::_pairs));
    rt::gset(n::G_PERSON, rt::bit_or(&rt::b(B::frozenset, &[rt::g_checked(crate::memory::facts::n::G_RELATIONS, "RELATIONS")?], &[])?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 28))?], &[])?)?);
    rt::gset(n::G_MY_PERSON, rt::pattern(rt::k(K + 29 /* \\b(?:my|our)\\s+([a-z]+) */), &V::Int(0))?);
    rt::gset(n::G_A_PERSON_IN_IT, rt::bit_or(&rt::b(B::frozenset, &[rt::g_checked(n::G_PERSON, "PERSON")?], &[])?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 30))?], &[])?)?);
    rt::gset(n::G_A_PLAN, rt::pattern(rt::k(K + 31), &V::Int(2))?);
    rt::gset(n::G_about_someone_else, rt::def(&SIG_about_someone_else, vec![], self::about_someone_else));
    rt::gset(n::G__sentences, rt::def(&SIG__sentences, vec![], self::_sentences));
    rt::gset(n::G__one_move, rt::def(&SIG__one_move, vec![], self::_one_move));
    rt::gset(n::G_conditions, rt::def(&SIG_conditions, vec![], self::conditions));
    rt::gset(n::G_UNITS, rt::b(B::frozenset, &[rt::split(rt::k(K + 32))?], &[])?);
    rt::gset(n::G_NUMBERS, { let mut d57 = rt::Dict::default();
    for x58 in rt::iter(&rt::b(B::enumerate, &[rt::split(rt::k(K + 33))?], &[])?)? {
    let u59 = rt::unpack(&x58, 2)?;
    let v_value = u59[0].clone();
    let v_word = u59[1].clone();
    let (a57, b57) = (v_word.clone(), v_value.clone());
    rt::dict_put(&mut d57, a57, b57)?;
    }
V::dict(d57) });
    rt::gset(n::G_BELOW, rt::k(K + 34).clone());
    rt::gset(n::G_ABOVE, rt::k(K + 35).clone());
    rt::gset(n::G_MOST_WORDS_BEFORE, V::Int(3));
    rt::gset(n::G__number, rt::def(&SIG__number, vec![], self::_number));
    rt::gset(n::G__measures, rt::def(&SIG__measures, vec![], self::_measures));
    rt::gset(n::G__tests, rt::def(&SIG__tests, vec![], self::_tests));
    rt::gset(n::G__meets, rt::def(&SIG__meets, vec![], self::_meets));
    rt::gset(n::G_chosen, rt::def(&SIG_chosen, vec![], self::chosen));
    rt::gset(n::G_refused, rt::def(&SIG_refused, vec![], self::refused));
    rt::gset(n::G__carried, rt::def(&SIG__carried, vec![], self::_carried));
    rt::gset(n::G__about_a_person, rt::def(&SIG__about_a_person, vec![], self::_about_a_person));
    rt::gset(n::G__candidates, rt::def(&SIG__candidates, vec![], self::_candidates));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
