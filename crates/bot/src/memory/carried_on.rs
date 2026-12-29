//! Generated from `bot/memory/carried_on.py` by tools/py2rs.py.
//!
//! A follow-up that says which step of the last answer they have done gets the step after it.
//!
//! "how do i get red wine out of a cream carpet" / "it happened last night and i blotted it" was
//! answered "Thanks for telling me - I'm here if you want to dig into any of that", which is the one
//! reply a follow-up must never get. The person has not asked anything new: they have told the bot
//! where they are in the job, and the useful thing a friend says next is the next bit of the job -
//! in the words the answer already used, because those words are the ones they are following.
//!
//!     how do i get red wine out of a cream carpet
//!       Blot it, don't rub, with kitchen paper, then pour on cold water and blot again, ...
//!     it happened last night and i blotted it
//!       Good - blotting first is right. Now pour on cold water and blot again.
//!
//! The reading is deliberately narrow, because the same words after a different kind of answer are
//! not a report on it:
//!
//! * the turn before must have been an answer from `answers` that gave instructions, and the line
//!   before it must have been a how-to ask ("how do i", "how to", "what's the best way");
//! * the line must be short and carry no question of its own, so "i blotted it, will that be
//!   enough?" is still a question and is answered as one;
//! * the person has to be in the line, saying what they did ("i blotted it", "we gave it a go"): "it
//!   boiled over" and "it happened last night" report the thing, not a step of theirs;
//! * it must name the step, in one of the two ways a person does that: an action in the past
//!   ("blotted", "scrubbed") that the answer used, or a thing they finished with a completion verb
//!   in front of it ("i did the bicarbonate bit", "i used the vinegar"). The words are matched
//!   against the answer, never a list of jobs here;
//! * it must not be a different kind of line wearing the same words - a lack ("i dont have any
//!   vinegar"), a mishap ("i boiled it dry", "it boiled over"), or a feeling ("i hate this kettle")
//!   is something to answer, never praise for a step nobody took;
//! * the clause the action came from must not be one the answer forbade ("don't rub"), so a person
//!   who rubbed it is not told they did the right thing;
//! * something must come after that step in the answer, and it must be an instruction rather than
//!   the other half of a pair ("or a sachet of citric acid" belongs to the step before it). If they
//!   have done the last one, this has nothing to say and passes the turn back.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 299;
const K: u32 = 56069;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 24355;
    pub const G_tried: u32 = 24356;
    pub const G_WORD: u32 = 24357;
    pub const G_HOW_TO: u32 = 24358;
    pub const G_A_QUESTION: u32 = 24359;
    pub const G_FRAME: u32 = 24360;
    pub const G_SHORT: u32 = 24361;
    pub const G_STEP_WORDS: u32 = 24362;
    pub const G_DANGLING: u32 = 24363;
    pub const G__a_whole_step: u32 = 24364;
    pub const G_FORBADE: u32 = 24365;
    pub const G_CLAUSE: u32 = 24366;
    pub const G_THEY_DID: u32 = 24367;
    pub const G_FINISHED_IT: u32 = 24368;
    pub const G_NOT_A_STEP: u32 = 24369;
    pub const G_SOFT: u32 = 24370;
    pub const G_TENSE: u32 = 24371;
    pub const G__stem: u32 = 24372;
    pub const G__words: u32 = 24373;
    pub const G_POINTS_BACK: u32 = 24374;
    pub const G_QUALIFIER: u32 = 24375;
    pub const G_VERB: u32 = 24376;
    pub const G_JOINING: u32 = 24377;
    pub const G__steps: u32 = 24378;
    pub const G__doing: u32 = 24379;
    pub const G__the_action: u32 = 24380;
    pub const G_reply_for: u32 = 24381;
}


/// The step, cut to STEP_WORDS words without cutting a sentence in the middle.
///
/// The cut lands on a clause boundary when the step has one (a colon, a semicolon or a comma in
/// the first STEP_WORDS words), which keeps a whole instruction; otherwise it walks back to the
/// last word that could end a sentence. The caller's frame supplies the full stop.
pub fn _a_whole_step(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_at = V::Undef;
    v_words = rt::split(&v_said)?;
    if rt::le(&V::int(rt::len(&v_words)?), &rt::g(n::G_STEP_WORDS))? {
        return Ok(rt::method(&v_said, "strip", &[rt::k(K + 0 /*  ,;: */).clone()], &[])?);
    }
    v_words = rt::slice(&v_words, &V::None, &rt::g(n::G_STEP_WORDS), &V::None)?;
    let mut else2 = true;
    'l2: for x1 in rt::iter(&rt::b(B::range, &[rt::sub(&V::int(rt::len(&v_words)?), &V::Int(1))?, V::Int(2), V::Int(-1)], &[])?)? {
        v_at = x1;
        if rt::truthy(&rt::method(&rt::index(&v_words, &rt::sub(&v_at, &V::Int(1))?)?, "endswith", &[rt::k(K + 1).clone()], &[])?) {
            v_words = rt::slice(&v_words, &V::None, &v_at, &V::None)?;
            let w3 = rt::method(&rt::index(&v_words, &rt::sub(&v_at, &V::Int(1))?)?, "rstrip", &[rt::k(K + 2 /* :;, */).clone()], &[])?;
            rt::set_index(&v_words, &rt::sub(&v_at, &V::Int(1))?, w3)?;
            else2 = false;
            break 'l2;
        }
    }
    if else2 {
        'l4: loop {
            if !(rt::gt(&V::int(rt::len(&v_words)?), &V::Int(2))? && (rt::contains(&rt::g(n::G_DANGLING), &rt::method(&rt::lower(&rt::index(&v_words, &V::Int(-1))?)?, "strip", &[rt::k(K + 3 /* ,;: */).clone()], &[])?)? || rt::truthy(&rt::method(&rt::index(&v_words, &V::Int(-1))?, "endswith", &[rt::k(K + 4).clone()], &[])?))) { break 'l4; }
            v_words = rt::slice(&v_words, &V::None, &V::Int(-1), &V::None)?;
        }
    }
    return Ok(rt::method(&rt::method(rt::k(K + 5 /*   */), "join", &[v_words.clone()], &[])?, "strip", &[rt::k(K + 0 /*  ,;: */).clone()], &[])?);
}
static SIG__a_whole_step: rt::Sig = rt::Sig { name: "_a_whole_step", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// "blotted" -> "blot", "pouring" -> "pour", "boils" -> "boil".
pub fn _stem(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    v_word = rt::lower(&rt::str(&{ let o5 = v_word.clone(); if rt::truthy(&o5) { o5 } else { rt::k(K + 6 /*  */).clone() } }))?;
    if (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(4))? && rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 7 /* ied */).clone()], &[])?)) {
        v_word = rt::add(&rt::slice(&v_word, &V::None, &V::Int(-3), &V::None)?, rt::k(K + 8 /* y */))?;
    }
    v_word = rt::method(&rt::g(n::G_TENSE), "sub", &[rt::k(K + 6 /*  */).clone(), v_word.clone()], &[])?;
    if (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(3))? && rt::eq(&rt::index(&v_word, &V::Int(-1))?, &rt::index(&v_word, &V::Int(-2))?) && !rt::contains(rt::k(K + 9 /* lsz */), &rt::index(&v_word, &V::Int(-1))?)?) {
        v_word = rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?;
    }
    return Ok(v_word.clone());
}
static SIG__stem: rt::Sig = rt::Sig { name: "_stem", params: &["word"], positional: 1, vararg: false, kwarg: false };

pub fn _words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::list({ let mut l6: Vec<V> = Vec::new();
    for x7 in rt::iter(&rt::method(&rt::g(n::G_WORD), "findall", &[rt::method(&rt::lower(&rt::str(&{ let o8 = v_text.clone(); if rt::truthy(&o8) { o8 } else { rt::k(K + 6 /*  */).clone() } }))?, "replace", &[rt::k(K + 10 /* ’ */).clone(), rt::k(K + 11 /* ' */).clone()], &[])?], &[])?)? {
    let v_w = x7;
    l6.push(v_w.clone());
    }
l6 }));
}
static SIG__words: rt::Sig = rt::Sig { name: "_words", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The answer cut at its clause breaks, which is where one instruction stops and the next
/// starts: "blot it, don't rub, with kitchen paper, then pour on cold water and blot again".
pub fn _steps(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_part = V::Undef;
    let mut v_words = V::Undef;
    v_out = V::list(vec![]);
    'l11: for x9 in rt::iter(&rt::method(&rt::g(n::G_CLAUSE), "split", &[rt::str(&{ let o10 = v_answer.clone(); if rt::truthy(&o10) { o10 } else { rt::k(K + 6 /*  */).clone() } })], &[])?)? {
        v_part = x9;
        v_part = rt::method(&v_part, "strip", &[rt::k(K + 12 /*  .;,- */).clone()], &[])?;
        v_words = rt::split(&v_part)?;
        'l12: loop {
            if !(rt::truthy(&v_words) && rt::contains(&rt::g(n::G_JOINING), &rt::method(&rt::lower(&rt::index(&v_words, &V::Int(-1))?)?, "strip", &[rt::k(K + 0 /*  ,;: */).clone()], &[])?)?) { break 'l12; }
            let _ = rt::method(&v_words, "pop", &[], &[])?;
        }
        v_part = rt::method(&rt::method(rt::k(K + 5 /*   */), "join", &[v_words.clone()], &[])?, "strip", &[rt::k(K + 0 /*  ,;: */).clone()], &[])?;
        if !rt::truthy(&v_part) {
            continue 'l11;
        }
        let _ = rt::method(&v_out, "append", &[v_part.clone()], &[])?;
    }
    return Ok(v_out.clone());
}
static SIG__steps: rt::Sig = rt::Sig { name: "_steps", params: &["answer"], positional: 1, vararg: false, kwarg: false };

/// "blotted" -> "blotting", so the lead-in reads like a person wrote it.
pub fn _doing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_base = V::Undef;
    v_low = rt::lower(&rt::str(&{ let o13 = v_word.clone(); if rt::truthy(&o13) { o13 } else { rt::k(K + 6 /*  */).clone() } }))?;
    if rt::lt(&V::int(rt::len(&v_low)?), &V::Int(3))? {
        return Ok(rt::k(K + 6 /*  */).clone());
    }
    if rt::truthy(&rt::method(&v_low, "endswith", &[rt::k(K + 13 /* ing */).clone()], &[])?) {
        return Ok(v_low.clone());
    }
    if (rt::truthy(&rt::method(&v_low, "endswith", &[rt::k(K + 7 /* ied */).clone()], &[])?) && rt::gt(&V::int(rt::len(&v_low)?), &V::Int(4))?) {
        v_base = rt::add(&rt::slice(&v_low, &V::None, &V::Int(-3), &V::None)?, rt::k(K + 8 /* y */))?;
    } else {
        if (rt::truthy(&rt::method(&v_low, "endswith", &[rt::k(K + 14 /* ed */).clone()], &[])?) && rt::gt(&V::int(rt::len(&v_low)?), &V::Int(3))?) {
            v_base = rt::slice(&v_low, &V::None, &V::Int(-2), &V::None)?;
        } else {
            if (rt::truthy(&rt::method(&v_low, "endswith", &[rt::k(K + 15 /* s */).clone()], &[])?) && rt::gt(&V::int(rt::len(&v_low)?), &V::Int(3))?) {
                v_base = rt::slice(&v_low, &V::None, &V::Int(-1), &V::None)?;
            } else {
                v_base = v_low.clone();
            }
        }
    }
    if (rt::gt(&V::int(rt::len(&v_base)?), &V::Int(3))? && rt::eq(&rt::index(&v_base, &V::Int(-1))?, &rt::index(&v_base, &V::Int(-2))?) && !rt::contains(rt::k(K + 9 /* lsz */), &rt::index(&v_base, &V::Int(-1))?)?) {
        return Ok(rt::add(&v_base, rt::k(K + 13 /* ing */))?);
    }
    if (rt::truthy(&rt::method(&v_base, "endswith", &[rt::k(K + 16 /* e */).clone()], &[])?) && rt::gt(&V::int(rt::len(&v_base)?), &V::Int(3))?) {
        return Ok(rt::add(&rt::slice(&v_base, &V::None, &V::Int(-1), &V::None)?, rt::k(K + 13 /* ing */))?);
    }
    if (rt::gt(&V::int(rt::len(&v_base)?), &V::Int(2))? && !rt::contains(rt::k(K + 17 /* aeiouwxy */), &rt::index(&v_base, &V::Int(-1))?)? && rt::contains(rt::k(K + 18 /* aeiou */), &rt::index(&v_base, &V::Int(-2))?)? && !rt::contains(rt::k(K + 18 /* aeiou */), &rt::index(&v_base, &V::Int(-3))?)?) {
        return Ok(rt::add(&rt::add(&v_base, &rt::index(&v_base, &V::Int(-1))?)?, rt::k(K + 13 /* ing */))?);
    }
    return Ok(rt::add(&v_base, rt::k(K + 13 /* ing */))?);
}
static SIG__doing: rt::Sig = rt::Sig { name: "_doing", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The action the person says they have done, as a stem, or None.
///
/// "it happened last night and i blotted it" -> "blot". The named thing has to be a verb in the
/// past that is not one of the words the frame around it is made of.
pub fn _the_action(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    let mut v_stem = V::Undef;
    v_words = V::list({ let mut l14: Vec<V> = Vec::new();
    for x15 in rt::iter(&self::_words(&[v_line.clone()])?)? {
    let v_w = x15;
    if !!rt::contains(&rt::g(n::G_FRAME), &v_w)? { continue; }
    l14.push(v_w.clone());
    }
l14 });
    if !rt::truthy(&v_words) {
        return Ok(V::None);
    }
    'l17: for x16 in rt::iter(&rt::b(B::reversed, &[v_words.clone()], &[])?)? {
        v_word = x16;
        if (rt::lt(&V::int(rt::len(&v_word)?), &V::Int(4))? || !rt::truthy(&rt::method(&rt::g(n::G_TENSE), "search", &[v_word.clone()], &[])?)) {
            continue 'l17;
        }
        v_stem = self::_stem(&[v_word.clone()])?;
        if (rt::truthy(&v_stem) && !rt::contains(&rt::g(n::G_FRAME), &v_stem)? && rt::gt(&V::int(rt::len(&v_stem)?), &V::Int(2))?) {
            return Ok(v_stem.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_action: rt::Sig = rt::Sig { name: "_the_action", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The next step of the last answer, when the line says which step they are on.
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_steps = V::Undef;
    let mut v_action = V::Undef;
    let mut v_things = V::Undef;
    let mut v_done = V::Undef;
    let mut v_at = V::Undef;
    let mut v_step = V::Undef;
    let mut v_after = V::Undef;
    let mut v_said = V::Undef;
    let mut v_first_word = V::Undef;
    let mut v_named_word = V::Undef;
    let mut v_first = V::Undef;
    let mut v_named = V::Undef;
    let mut v_shapes = V::Undef;
    let mut v_which = V::Undef;
    let mut v_lead = V::Undef;
    v_line = rt::method(rt::k(K + 5 /*   */), "join", &[self::_words(&[v_text.clone()])?], &[])?;
    if (!rt::truthy(&v_line) || rt::gt(&V::int(rt::len(&rt::split(&v_line)?)?), &rt::g(n::G_SHORT))?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_QUESTION), "search", &[rt::str(&{ let o18 = v_text.clone(); if rt::truthy(&o18) { o18 } else { rt::k(K + 6 /*  */).clone() } })], &[])?) {
        return Ok(V::None);
    }
    v_turns = V::list({ let mut l19: Vec<V> = Vec::new();
    for x20 in rt::iter(&{ let o21 = rt::get(&v_memory, rt::k(K + 19 /* turns */))?; if rt::truthy(&o21) { o21 } else { V::list(vec![]) } })? {
    let v_t = x20;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l19.push(v_t.clone());
    }
l19 });
    if !rt::truthy(&v_turns) {
        return Ok(V::None);
    }
    v_last = rt::index(&v_turns, &V::Int(-1))?;
    if !rt::eq_str(&rt::str(&{ let o22 = rt::get(&v_last, rt::k(K + 21 /* module */))?; if rt::truthy(&o22) { o22 } else { rt::k(K + 6 /*  */).clone() } }), "answers") {
        return Ok(V::None);
    }
    v_asked = rt::str(&{ let o23 = rt::get(&v_last, rt::k(K + 22 /* user */))?; if rt::truthy(&o23) { o23 } else { rt::k(K + 6 /*  */).clone() } });
    if !rt::truthy(&rt::method(&rt::g(n::G_HOW_TO), "search", &[v_asked.clone()], &[])?) {
        return Ok(V::None);
    }
    v_steps = self::_steps(&[rt::get(&v_last, rt::k(K + 23 /* bot */))?])?;
    if rt::lt(&V::int(rt::len(&v_steps)?), &V::Int(2))? {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_THEY_DID), "search", &[rt::str(&{ let o24 = v_text.clone(); if rt::truthy(&o24) { o24 } else { rt::k(K + 6 /*  */).clone() } })], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_NOT_A_STEP), "search", &[rt::str(&{ let o25 = v_text.clone(); if rt::truthy(&o25) { o25 } else { rt::k(K + 6 /*  */).clone() } })], &[])?) {
        return Ok(V::None);
    }
    v_action = self::_the_action(&[v_text.clone()])?;
    v_things = if rt::truthy(&rt::method(&rt::g(n::G_FINISHED_IT), "search", &[rt::str(&{ let o26 = v_text.clone(); if rt::truthy(&o26) { o26 } else { rt::k(K + 6 /*  */).clone() } })], &[])?) { V::set({ let mut t27 = rt::Set::default();
    for x28 in rt::iter(&self::_words(&[v_text.clone()])?)? {
    let v_w = x28;
    if !(!rt::contains(&rt::g(n::G_FRAME), &v_w)? && rt::gt(&V::int(rt::len(&v_w)?), &V::Int(3))?) { continue; }
    let y27 = self::_stem(&[v_w.clone()])?;
    rt::set_put(&mut t27, y27)?;
    }
t27 }) } else { rt::b(B::set, &[], &[])? };
    if (!rt::truthy(&v_action) && !rt::truthy(&v_things)) {
        return Ok(V::None);
    }
    v_done = V::None;
    'l30: for x29 in rt::iter(&rt::b(B::enumerate, &[v_steps.clone()], &[])?)? {
        let w31 = x29;
        let u31 = rt::unpack(&w31, 2)?;
        v_at = u31[0].clone();
        v_step = u31[1].clone();
        if rt::truthy(&rt::method(&rt::g(n::G_FORBADE), "search", &[v_step.clone()], &[])?) {
            continue 'l30;
        }
        if (rt::truthy(&v_action) && rt::contains(&V::set({ let mut t32 = rt::Set::default();
        for x33 in rt::iter(&self::_words(&[v_step.clone()])?)? {
        let v_w = x33;
        let y32 = self::_stem(&[v_w.clone()])?;
        rt::set_put(&mut t32, y32)?;
        }
t32 }), &v_action)?) {
            v_done = v_at.clone();
            break 'l30;
        }
    }
    if rt::is_none(&v_done) {
        'l35: for x34 in rt::iter(&rt::b(B::enumerate, &[v_steps.clone()], &[])?)? {
            let w36 = x34;
            let u36 = rt::unpack(&w36, 2)?;
            v_at = u36[0].clone();
            v_step = u36[1].clone();
            if rt::truthy(&rt::method(&rt::g(n::G_FORBADE), "search", &[v_step.clone()], &[])?) {
                continue 'l35;
            }
            if rt::meets(&v_things, &V::set({ let mut t37 = rt::Set::default();
            for x38 in rt::iter(&self::_words(&[v_step.clone()])?)? {
            let v_w = x38;
            let y37 = self::_stem(&[v_w.clone()])?;
            rt::set_put(&mut t37, y37)?;
            }
t37 }))? {
                v_done = v_at.clone();
                break 'l35;
            }
        }
    }
    if (rt::is_none(&v_done) || rt::ge(&v_done, &rt::sub(&V::int(rt::len(&v_steps)?), &V::Int(1))?)?) {
        return Ok(V::None);
    }
    v_after = V::list({ let mut l39: Vec<V> = Vec::new();
    for x40 in rt::iter(&rt::slice(&v_steps, &rt::add(&v_done, &V::Int(1))?, &V::None, &V::None)?)? {
    let v_step = x40;
    if !!rt::truthy(&rt::method(&rt::g(n::G_QUALIFIER), "search", &[v_step.clone()], &[])?) { continue; }
    l39.push(v_step.clone());
    }
l39 });
    if !rt::truthy(&v_after) {
        return Ok(V::None);
    }
    v_said = rt::index(&v_after, &V::Int(0))?;
    v_said = rt::b(B::re_sub, &[rt::k(K + 24 /* ^(?:and|then|but|so|also|plus|next)\\s+ */).clone(), rt::k(K + 6 /*  */).clone(), v_said.clone()], &[("flags", V::Int(2))])?;
    if rt::lt(&V::int(rt::len(&rt::split(&v_said)?)?), &V::Int(2))? {
        return Ok(V::None);
    }
    if { let mut r41 = true;
    'g41: for x42 in rt::iter(&self::_words(&[v_said.clone()])?)? {
    let v_w = x42;
    if !rt::contains(&rt::g(n::G_POINTS_BACK), &v_w)? { r41 = false; break 'g41; }
    }
r41 } {
        return Ok(V::None);
    }
    v_said = self::_a_whole_step(&[v_said.clone()])?;
    v_first_word = rt::index(&rt::split(&v_said)?, &V::Int(0))?;
    v_named_word = { let o43 = rt::method(&v_first_word, "isupper", &[], &[])?; if !rt::truthy(&o43) { o43 } else { V::Bool((rt::gt(&V::int(rt::len(&v_first_word)?), &V::Int(1))? || rt::eq_str(&v_first_word, "I"))) } };
    if (rt::truthy(&rt::method(&rt::slice(&v_said, &V::None, &V::Int(1), &V::None)?, "isupper", &[], &[])?) && !rt::truthy(&v_named_word)) {
        v_said = rt::add(&rt::lower(&rt::slice(&v_said, &V::None, &V::Int(1), &V::None)?)?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?;
    }
    v_first = rt::slice(&self::_words(&[rt::index(&v_steps, &v_done)?])?, &V::None, &V::Int(1), &V::None)?;
    v_named = rt::k(K + 6 /*  */).clone();
    if (rt::truthy(&v_action) && rt::truthy(&v_first) && rt::eq(&self::_stem(&[rt::index(&v_first, &V::Int(0))?])?, &v_action)) {
        v_named = self::_doing(&[v_action.clone()])?;
    }
    if rt::contains(rt::k(K + 26), &v_named)? {
        v_named = rt::k(K + 6 /*  */).clone();
    }
    v_shapes = rt::k(K + 27).clone();
    v_which = if rt::truthy(&v_named) { rt::index(&v_shapes, &rt::rem(&rt::b(B::sum, &[rt::b(B::map, &[V::Builtin(B::ord), v_said.clone()], &[])?], &[])?, &V::int(rt::len(&v_shapes)?))?)? } else { rt::index(&v_shapes, &V::Int(2))? };
    v_lead = rt::method(&v_which, "format", &[], &[("doing", v_named.clone()), ("step", v_said.clone())])?;
    v_lead = rt::method(&v_lead, "replace", &[rt::k(K + 28 /* Now then  */).clone(), rt::k(K + 29 /* Now  */).clone()], &[])?;
    return Ok(v_lead.clone());
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_tried, rt::import_from(crate::memory::ID, "tried")?);
    rt::gset(n::G_WORD, rt::pattern(rt::k(K + 30 /* [a-z0-9']+ */), &V::Int(0))?);
    rt::gset(n::G_HOW_TO, rt::pattern(rt::k(K + 31), &V::Int(2))?);
    rt::gset(n::G_A_QUESTION, rt::pattern(rt::k(K + 32), &V::Int(2))?);
    rt::gset(n::G_FRAME, rt::b(B::frozenset, &[rt::split(rt::k(K + 33))?], &[])?);
    rt::gset(n::G_SHORT, V::Int(14));
    rt::gset(n::G_STEP_WORDS, V::Int(22));
    rt::gset(n::G_DANGLING, rt::b(B::frozenset, &[rt::split(rt::k(K + 34))?], &[])?);
    rt::gset(n::G__a_whole_step, rt::def(&SIG__a_whole_step, vec![], self::_a_whole_step));
    rt::gset(n::G_FORBADE, rt::pattern(rt::k(K + 35 /* ^\\s*(?:don'?t|do not|never|avoid|not)\\b */), &V::Int(2))?);
    rt::gset(n::G_CLAUSE, rt::pattern(rt::k(K + 36 /* ;|,\\s*(?:then\\s+)?|(?<=\\.)\\s+|\\s+then\\s+ */), &V::Int(2))?);
    rt::gset(n::G_THEY_DID, rt::pattern(rt::k(K + 37 /* \\b(?:i|i've|ive|i'd|id|we|we've|weve|we'd|wed)\\b */), &V::Int(2))?);
    rt::gset(n::G_FINISHED_IT, rt::pattern(rt::k(K + 38), &V::Int(2))?);
    rt::gset(n::G_NOT_A_STEP, rt::pattern(rt::k(K + 39), &V::Int(2))?);
    rt::gset(n::G_SOFT, rt::b(B::frozenset, &[rt::split(rt::k(K + 40))?], &[])?);
    rt::gset(n::G_TENSE, rt::pattern(rt::k(K + 41 /* (?:ed|ing|s|d)$ */), &V::Int(0))?);
    rt::gset(n::G__stem, rt::def(&SIG__stem, vec![], self::_stem));
    rt::gset(n::G__words, rt::def(&SIG__words, vec![], self::_words));
    rt::gset(n::G_POINTS_BACK, rt::b(B::frozenset, &[rt::split(rt::k(K + 42))?], &[])?);
    rt::gset(n::G_QUALIFIER, rt::pattern(rt::k(K + 43), &V::Int(2))?);
    rt::gset(n::G_VERB, rt::pattern(rt::k(K + 44 /* \\b[a-z]{3,}(?:e|ed|ing|s)?\\b */), &V::Int(0))?);
    rt::gset(n::G_JOINING, rt::b(B::frozenset, &[rt::split(rt::k(K + 45 /* \n    and or but nor so yet plus then also next\n */))?], &[])?);
    rt::gset(n::G__steps, rt::def(&SIG__steps, vec![], self::_steps));
    rt::gset(n::G__doing, rt::def(&SIG__doing, vec![], self::_doing));
    rt::gset(n::G__the_action, rt::def(&SIG__the_action, vec![], self::_the_action));
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![], self::reply_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
