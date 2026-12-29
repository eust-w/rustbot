//! Generated from `bot/modules/their_pastime.py` by tools/py2rs.py.
//!
//! What one of their people is into, does, or is coming down for: a question, not the line back.
//!
//! A fact about one of their people - "my sister is into yoga", "my brother plays the guitar", "my
//! mother in law is coming on sunday" - was answered by filing it: "Noted: your sister is into
//! yoga." The words handed back, nothing asked. STYLE.md calls that the coldest reply there is.
//!
//! This module reads the fact and asks the one thing anybody asks about a job, a hobby or a visit.
//! It answers nothing else, and it **only ever replaces a placeholder**: the composer's own reply is
//! read first (bot/compose/fallback.py), and unless that reply is the receipt or the listening line
//! this module stands down. So everything the rest of the bot already says better - the store's own
//! job, age and place readings, a loss, a worry, a safety line - keeps the turn.
//!
//! Two things must never happen: the question must not be asked about a problem rather than a hobby
//! ("my son is into drugs", "my husband is into another woman"), and it must not be asked on the
//! turn after a feeling, where the fact is the reason for the feeling.
//!
//! It is one module's own reading, so it can be judged on its lines alone: it proposes nothing for a
//! line it does not read whole, and it passes on every line where the composer already has an
//! answer.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 499;
const K: u32 = 73227;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 38961;
    pub const G_fallback: u32 = 38962;
    pub const G_pick: u32 = 38963;
    pub const G_THEIR_PERSON: u32 = 38964;
    pub const G__the_job_in: u32 = 38965;
    pub const G_fill_person: u32 = 38966;
    pub const G_person_pronouns: u32 = 38967;
    pub const G_PRIORITY: u32 = 38968;
    pub const G_THEIR_ANY: u32 = 38969;
    pub const G_WHAT_THEY_ARE_INTO: u32 = 38970;
    pub const G_WHAT_THEY_DO: u32 = 38971;
    pub const G_NOT_TAKEN_UP: u32 = 38972;
    pub const G_NOT_TAKEN_UP_PHRASES: u32 = 38973;
    pub const G_THEIR_INTO: u32 = 38974;
    pub const G_THEIR_LOVES: u32 = 38975;
    pub const G_THEIR_DOES: u32 = 38976;
    pub const G_THEIR_TOOK_UP: u32 = 38977;
    pub const G_THEIR_KEEPS: u32 = 38978;
    pub const G_THEIR_GOOD_AT: u32 = 38979;
    pub const G_THEIR_VISIT: u32 = 38980;
    pub const G_THEIR_IS_A_ROLE: u32 = 38981;
    pub const G_THEIRS_ROLE_LINES: u32 = 38982;
    pub const G_THEIRS_INTO_LINES: u32 = 38983;
    pub const G_THEIRS_LOVES_LINES: u32 = 38984;
    pub const G_THEIRS_DOES_LINES: u32 = 38985;
    pub const G_THEIRS_GOOD_AT_LINES: u32 = 38986;
    pub const G_THEIRS_VISIT_LINES: u32 = 38987;
    pub const G__starts_a_sentence: u32 = 38988;
    pub const G__the_turn_before_was_a_feeling: u32 = 38989;
    pub const G__a_thing_nobody_is_into: u32 = 38990;
    pub const G_NOT_PLURAL: u32 = 38991;
    pub const G__a_plural_thing: u32 = 38992;
    pub const G__it_word: u32 = 38993;
    pub const G_BEFORE_AN_AUDIENCE: u32 = 38994;
    pub const G__watched: u32 = 38995;
    pub const G__does_pool: u32 = 38996;
    pub const G__fill_it: u32 = 38997;
    pub const G_reading: u32 = 38998;
    pub const G_PLACEHOLDER_OPENINGS: u32 = 38999;
    pub const G__is_a_placeholder: u32 = 39000;
    pub const G_HEAVY_IN_THE_THREAD: u32 = 39001;
    pub const G__the_thread_is_heavy: u32 = 39002;
    pub const G_respond: u32 = 39003;
}


/// The pool line with its first letter capitalised, since it opens the reply.
///
/// One line begins with the verb in front of the pronoun - "{is} {they} staying with you" - and
/// "is she staying" is not how a sentence starts.
pub fn _starts_a_sentence(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::str(&{ let o1 = v_line.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } });
    return Ok(if rt::truthy(&v_said) { rt::add(&rt::method(&rt::slice(&v_said, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)? } else { v_said.clone() });
}
static SIG__starts_a_sentence: rt::Sig = rt::Sig { name: "_starts_a_sentence", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the last line they said was a feeling, so this fact is the reason for it.
///
/// The reading is the store's own (bot/memory/ack.py): a fact added the turn after a feeling is
/// the explanation of that feeling, and it keeps the reply the store has for it.
pub fn _the_turn_before_was_a_feeling(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_read = V::Undef;
    let _ = rt::import_from(crate::memory::ID, "ack")?;
    v_read = rt::b(B::getattr_, &[V::Module(crate::memory::ack::ID), rt::k(K + 1 /* _after_a_feeling */).clone(), V::None], &[])?;
    return Ok(V::Bool((rt::truthy(&v_read) && rt::truthy(&rt::call(&v_read.clone(), &[v_clean.clone(), v_memory.clone()], &[])?))));
}
static SIG__the_turn_before_was_a_feeling: rt::Sig = rt::Sig { name: "_the_turn_before_was_a_feeling", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// True for the things that are a problem rather than a hobby ("is into drugs").
///
/// A phrase is read first, because the words in "another woman" and "trouble at school" are
/// ordinary words that mean nothing on their own.
pub fn _a_thing_nobody_is_into(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_parts = V::Undef;
    v_said = rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o2 = v_thing.clone(); if rt::truthy(&o2) { o2 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if { let mut r3 = false;
    'g3: for x4 in rt::iter(&rt::g(n::G_NOT_TAKEN_UP_PHRASES))? {
    let v_phrase = x4;
    if rt::contains(&v_said, &v_phrase)? { r3 = true; break 'g3; }
    }
r3 } {
        return Ok(V::Bool(true));
    }
    v_parts = V::list({ let mut l5: Vec<V> = Vec::new();
    for x6 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 3 /* [^a-z\\-]+ */).clone(), v_said.clone()], &[])?)? {
    let v_word = x6;
    if !rt::truthy(&v_word) { continue; }
    l5.push(v_word.clone());
    }
l5 });
    return Ok(V::Bool({ let mut r7 = false;
    'g7: for x8 in rt::iter(&v_parts)? {
    let v_word = x8;
    if rt::contains(&rt::g(n::G_NOT_TAKEN_UP), &v_word)? { r7 = true; break 'g7; }
    }
r7 }));
}
static SIG__a_thing_nobody_is_into: rt::Sig = rt::Sig { name: "_a_thing_nobody_is_into", params: &["thing"], positional: 1, vararg: false, kwarg: false };

/// True when the thing named is plural, so the reply says "them" and not "it".
pub fn _a_plural_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_last = V::Undef;
    v_words = V::list({ let mut l9: Vec<V> = Vec::new();
    for x10 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 3 /* [^a-z\\-]+ */).clone(), rt::lower(&rt::str(&{ let o11 = v_thing.clone(); if rt::truthy(&o11) { o11 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?)? {
    let v_word = x10;
    if !rt::truthy(&v_word) { continue; }
    l9.push(v_word.clone());
    }
l9 });
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(false));
    }
    v_last = rt::index(&v_words, &V::Int(-1))?;
    if (rt::contains(&rt::g(n::G_NOT_PLURAL), &v_last)? || rt::lt(&V::int(rt::len(&v_last)?), &V::Int(4))?) {
        return Ok(V::Bool(false));
    }
    return Ok({ let o12 = rt::method(&v_last, "endswith", &[rt::k(K + 5 /* s */).clone()], &[])?; if !rt::truthy(&o12) { o12 } else { V::Bool(!rt::truthy(&rt::method(&v_last, "endswith", &[rt::k(K + 4).clone()], &[])?)) } });
}
static SIG__a_plural_thing: rt::Sig = rt::Sig { name: "_a_plural_thing", params: &["thing"], positional: 1, vararg: false, kwarg: false };

/// The word the pool line uses for the thing: "them" for dinosaurs, "it" for baking.
pub fn _it_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    return Ok(if rt::truthy(&self::_a_plural_thing(&[v_thing.clone()])?) { rt::k(K + 6 /* them */).clone() } else { rt::k(K + 7 /* it */).clone() });
}
static SIG__it_word: rt::Sig = rt::Sig { name: "_it_word", params: &["thing"], positional: 1, vararg: false, kwarg: false };

/// True when the thing named is one somebody watches as well as does.
pub fn _watched(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_words = V::Undef;
    v_words = V::list({ let mut l13: Vec<V> = Vec::new();
    for x14 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 8 /* [^a-z]+ */).clone(), rt::lower(&rt::str(&{ let o15 = v_thing.clone(); if rt::truthy(&o15) { o15 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?)? {
    let v_word = x14;
    if !rt::truthy(&v_word) { continue; }
    l13.push(v_word.clone());
    }
l13 });
    if { let mut r16 = false;
    'g16: for x17 in rt::iter(&v_words)? {
    let v_word = x17;
    if rt::contains(&rt::g(n::G_BEFORE_AN_AUDIENCE), &v_word)? { r16 = true; break 'g16; }
    }
r16 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::contains(&rt::g(n::G_BEFORE_AN_AUDIENCE), &rt::method(rt::k(K + 2 /*   */), "join", &[v_words.clone()], &[])?)?));
}
static SIG__watched: rt::Sig = rt::Sig { name: "_watched", params: &["thing"], positional: 1, vararg: false, kwarg: false };

/// The pool for a thing they do, without the audience question for a thing done alone.
pub fn _does_pool(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    if rt::truthy(&self::_watched(&[v_thing.clone()])?) {
        return Ok(rt::g(n::G_THEIRS_DOES_LINES));
    }
    return Ok(V::tuple({ let mut l18: Vec<V> = Vec::new();
    for x19 in rt::iter(&rt::g(n::G_THEIRS_DOES_LINES))? {
    let v_line = x19;
    if !!rt::contains(&v_line, rt::k(K + 9 /* watch */))? { continue; }
    l18.push(v_line.clone());
    }
l18 }));
}
static SIG__does_pool: rt::Sig = rt::Sig { name: "_does_pool", params: &["thing"], positional: 1, vararg: false, kwarg: false };

/// The pool line with the person's pronouns, the verb that agrees, and the thing's number.
///
/// {they} and the rest of the pronouns are the store's own fill_person (bot/compose/remark.py);
/// {has}, {is} and {it} are this pool's, because the verb in front of the pronoun and the number
/// of the thing are facts about the line rather than about the person. A line that opens on one
/// of them is capitalised once it is filled.
pub fn _fill_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_person_word = a[1].clone();
    let mut v_it_word = a[2].clone();
    let mut v_they = V::Undef;
    let mut v_them = V::Undef;
    let mut v_their = V::Undef;
    let mut v_do = V::Undef;
    let mut v_are = V::Undef;
    let mut v_said = V::Undef;
    let w20 = crate::compose::remark::person_pronouns(&[v_person_word.clone()])?;
    let u20 = rt::unpack(&w20, 5)?;
    v_they = u20[0].clone();
    v_them = u20[1].clone();
    v_their = u20[2].clone();
    v_do = u20[3].clone();
    v_are = u20[4].clone();
    v_said = crate::compose::remark::fill_person(&[v_line.clone(), v_person_word.clone()])?;
    v_said = rt::method(&rt::method(&rt::method(&v_said, "replace", &[rt::k(K + 10 /* {has} */).clone(), if rt::eq_str(&v_do, "do") { rt::k(K + 12 /* have */).clone() } else { rt::k(K + 13 /* has */).clone() }], &[])?, "replace", &[rt::k(K + 14 /* {is} */).clone(), if rt::eq_str(&v_are, "are") { rt::k(K + 15 /* are */).clone() } else { rt::k(K + 16 /* is */).clone() }], &[])?, "replace", &[rt::k(K + 17 /* {it} */).clone(), v_it_word.clone()], &[])?;
    v_said = rt::method(&rt::method(&rt::method(&rt::method(&rt::method(&rt::method(&v_said, "replace", &[rt::k(K + 18 /* has they */).clone(), rt::k(K + 19 /* have they */).clone()], &[])?, "replace", &[rt::k(K + 20 /* Has they */).clone(), rt::k(K + 21 /* Have they */).clone()], &[])?, "replace", &[rt::k(K + 22 /* is they */).clone(), rt::k(K + 23 /* are they */).clone()], &[])?, "replace", &[rt::k(K + 24 /* Is they */).clone(), rt::k(K + 25 /* Are they */).clone()], &[])?, "replace", &[rt::k(K + 26 /* does they */).clone(), rt::k(K + 27 /* do they */).clone()], &[])?, "replace", &[rt::k(K + 28 /* Does they */).clone(), rt::k(K + 29 /* Do they */).clone()], &[])?;
    return Ok(if rt::truthy(&v_said) { rt::add(&rt::method(&rt::slice(&v_said, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)? } else { v_said.clone() });
}
static SIG__fill_it: rt::Sig = rt::Sig { name: "_fill_it", params: &["line", "person_word", "it_word"], positional: 3, vararg: false, kwarg: false };

/// The pool line for a whole-line fact about one of their people, or None.
pub fn reading(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_match = V::Undef;
    let mut v_job = V::Undef;
    if rt::truthy(&self::_the_turn_before_was_a_feeling(&[v_clean.clone(), v_memory.clone()])?) {
        return Ok(V::None);
    }
    v_match = rt::method(&rt::g(n::G_THEIR_IS_A_ROLE), "match", &[v_clean.clone()], &[])?;
    if rt::truthy(&v_match) {
        v_job = crate::compose::remark::_the_job_in(&[rt::method(&v_match, "group", &[rt::k(K + 30 /* role */).clone()], &[])?])?;
        if rt::truthy(&v_job) {
            return Ok(self::_fill_it(&[rt::method(&crate::compose::pick(&[rt::g(n::G_THEIRS_ROLE_LINES), v_memory.clone(), v_clean.clone()])?, "replace", &[rt::k(K + 31 /* {Job} */).clone(), v_job.clone()], &[])?, rt::method(&v_match, "group", &[rt::k(K + 32 /* person */).clone()], &[])?, rt::default(n::G__fill_it, 2)])?);
        }
    }
    v_match = rt::method(&rt::g(n::G_THEIR_INTO), "match", &[v_clean.clone()], &[])?;
    if (rt::truthy(&v_match) && !rt::truthy(&self::_a_thing_nobody_is_into(&[rt::method(&v_match, "group", &[rt::k(K + 33 /* thing */).clone()], &[])?])?)) {
        return Ok(self::_fill_it(&[crate::compose::pick(&[rt::g(n::G_THEIRS_INTO_LINES), v_memory.clone(), v_clean.clone()])?, rt::method(&v_match, "group", &[rt::k(K + 32 /* person */).clone()], &[])?, self::_it_word(&[rt::method(&v_match, "group", &[rt::k(K + 33 /* thing */).clone()], &[])?])?])?);
    }
    v_match = rt::method(&rt::g(n::G_THEIR_LOVES), "match", &[v_clean.clone()], &[])?;
    if (rt::truthy(&v_match) && !rt::truthy(&self::_a_thing_nobody_is_into(&[rt::method(&v_match, "group", &[rt::k(K + 33 /* thing */).clone()], &[])?])?)) {
        return Ok(self::_fill_it(&[crate::compose::pick(&[rt::g(n::G_THEIRS_LOVES_LINES), v_memory.clone(), v_clean.clone()])?, rt::method(&v_match, "group", &[rt::k(K + 32 /* person */).clone()], &[])?, self::_it_word(&[rt::method(&v_match, "group", &[rt::k(K + 33 /* thing */).clone()], &[])?])?])?);
    }
    v_match = rt::method(&rt::g(n::G_THEIR_DOES), "match", &[v_clean.clone()], &[])?;
    if (rt::truthy(&v_match) && !rt::truthy(&self::_a_thing_nobody_is_into(&[rt::method(&v_match, "group", &[rt::k(K + 33 /* thing */).clone()], &[])?])?)) {
        return Ok(self::_fill_it(&[crate::compose::pick(&[self::_does_pool(&[rt::method(&v_match, "group", &[rt::k(K + 33 /* thing */).clone()], &[])?])?, v_memory.clone(), v_clean.clone()])?, rt::method(&v_match, "group", &[rt::k(K + 32 /* person */).clone()], &[])?, rt::default(n::G__fill_it, 2)])?);
    }
    v_match = rt::method(&rt::g(n::G_THEIR_GOOD_AT), "match", &[v_clean.clone()], &[])?;
    if (rt::truthy(&v_match) && !rt::truthy(&self::_a_thing_nobody_is_into(&[rt::method(&v_match, "group", &[rt::k(K + 33 /* thing */).clone()], &[])?])?)) {
        return Ok(self::_fill_it(&[crate::compose::pick(&[rt::g(n::G_THEIRS_GOOD_AT_LINES), v_memory.clone(), v_clean.clone()])?, rt::method(&v_match, "group", &[rt::k(K + 32 /* person */).clone()], &[])?, rt::default(n::G__fill_it, 2)])?);
    }
    v_match = rt::method(&rt::g(n::G_THEIR_KEEPS), "match", &[v_clean.clone()], &[])?;
    if rt::truthy(&v_match) {
        return Ok(self::_fill_it(&[crate::compose::pick(&[rt::g(n::G_THEIRS_DOES_LINES), v_memory.clone(), v_clean.clone()])?, rt::method(&v_match, "group", &[rt::k(K + 32 /* person */).clone()], &[])?, rt::default(n::G__fill_it, 2)])?);
    }
    v_match = rt::method(&rt::g(n::G_THEIR_TOOK_UP), "match", &[v_clean.clone()], &[])?;
    if (rt::truthy(&v_match) && !rt::truthy(&self::_a_thing_nobody_is_into(&[rt::method(&v_match, "group", &[rt::k(K + 33 /* thing */).clone()], &[])?])?)) {
        return Ok(self::_fill_it(&[crate::compose::pick(&[self::_does_pool(&[rt::method(&v_match, "group", &[rt::k(K + 33 /* thing */).clone()], &[])?])?, v_memory.clone(), v_clean.clone()])?, rt::method(&v_match, "group", &[rt::k(K + 32 /* person */).clone()], &[])?, rt::default(n::G__fill_it, 2)])?);
    }
    v_match = rt::method(&rt::g(n::G_THEIR_VISIT), "match", &[v_clean.clone()], &[])?;
    if rt::truthy(&v_match) {
        return Ok(self::_fill_it(&[crate::compose::pick(&[rt::g(n::G_THEIRS_VISIT_LINES), v_memory.clone(), v_clean.clone()])?, rt::method(&v_match, "group", &[rt::k(K + 32 /* person */).clone()], &[])?, rt::default(n::G__fill_it, 2)])?);
    }
    return Ok(V::None);
}
static SIG_reading: rt::Sig = rt::Sig { name: "reading", params: &["clean", "words", "memory"], positional: 3, vararg: false, kwarg: false };

/// True when the composer's own reply for this line is one of the placeholder shapes.
pub fn _is_a_placeholder(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::strip(&rt::str(&{ let o21 = v_said.clone(); if rt::truthy(&o21) { o21 } else { rt::k(K + 0 /*  */).clone() } }))?)?;
    return Ok(V::Bool({ let mut r22 = false;
    'g22: for x23 in rt::iter(&rt::g(n::G_PLACEHOLDER_OPENINGS))? {
    let v_opening = x23;
    if rt::truthy(&rt::method(&v_text, "startswith", &[v_opening.clone()], &[])?) { r22 = true; break 'g22; }
    }
r22 }));
}
static SIG__is_a_placeholder: rt::Sig = rt::Sig { name: "_is_a_placeholder", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// True when the line just before this one was a person ill, lost, bullied or in hospital.
pub fn _the_thread_is_heavy(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_before = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_said = V::Undef;
    v_before = if rt::truthy(&rt::b(B::hasattr, &[V::Module(crate::compose::fallback::ID), rt::k(K + 34 /* _the_line_before */).clone()], &[])?) { crate::compose::fallback::_the_line_before(&[v_memory.clone()])? } else { rt::k(K + 0 /*  */).clone() };
    if !rt::truthy(&v_before) {
        v_turns = V::list({ let mut l24: Vec<V> = Vec::new();
        for x25 in rt::iter(&{ let o26 = rt::get(&{ let o28 = v_memory.clone(); if rt::truthy(&o28) { o28 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 35 /* turns */))?; if rt::truthy(&o26) { o26 } else { V::list(vec![]) } })? {
        let v_turn = x25;
        if !rt::isa(&v_turn, &[B::dict]) { continue; }
        l24.push(v_turn.clone());
        }
l24 });
        v_before = if rt::truthy(&v_turns) { rt::str(&{ let o29 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 36 /* user */))?; if rt::truthy(&o29) { o29 } else { rt::k(K + 0 /*  */).clone() } }) } else { rt::k(K + 0 /*  */).clone() };
    }
    v_said = rt::lower(&rt::str(&{ let o30 = v_before.clone(); if rt::truthy(&o30) { o30 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&crate::compose::fallback::_reads_as_heavy_news(&[v_said.clone()])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_HEAVY_IN_THE_THREAD), "search", &[v_said.clone()], &[])?)));
}
static SIG__the_thread_is_heavy: rt::Sig = rt::Sig { name: "_the_thread_is_heavy", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The turn for a fact about one of their people, when nothing better answers it.
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_theirs = V::Undef;
    if (!rt::truthy(&v_text) || rt::contains(&v_text, rt::k(K + 37 /* ? */))?) {
        return Ok(V::None);
    }
    v_clean = rt::b(B::re_sub, &[rt::k(K + 38 /* [^a-z0-9' ]+ */).clone(), rt::k(K + 2 /*   */).clone(), rt::lower(&rt::str(&v_text))?], &[])?;
    v_clean = rt::strip(&rt::b(B::re_sub, &[rt::k(K + 39 /* \\s+ */).clone(), rt::k(K + 2 /*   */).clone(), v_clean.clone()], &[])?)?;
    if !rt::truthy(&rt::method(&v_clean, "startswith", &[rt::k(K + 40 /* my  */).clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_the_thread_is_heavy(&[v_memory.clone()])?) {
        return Ok(V::None);
    }
    v_mine = self::reading(&[v_clean.clone(), rt::split(&v_clean)?, v_memory.clone()])?;
    if !rt::truthy(&v_mine) {
        return Ok(V::None);
    }
    v_theirs = V::None;
    let r31: Result<(), rt::Exc> = 't31: {
        v_theirs = rt::tr!('t31, crate::compose::fallback_chain::reply_for(&[v_text.clone(), v_memory.clone(), V::Bool(true)]));
        Ok(())
    };
    if let Err(e31) = r31 {
        {
            v_theirs = V::None;
        }
    }
    if (rt::truthy(&v_theirs) && !rt::truthy(&self::_is_a_placeholder(&[v_theirs.clone()])?)) {
        return Ok(V::None);
    }
    return Ok(v_mine.clone());
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_fallback, rt::import_from(crate::compose::ID, "fallback")?);
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_THEIR_PERSON, rt::import_from(crate::compose::remark::ID, "THEIR_PERSON")?);
    rt::gset(n::G__the_job_in, rt::import_from(crate::compose::remark::ID, "_the_job_in")?);
    rt::gset(n::G_fill_person, rt::import_from(crate::compose::remark::ID, "fill_person")?);
    rt::gset(n::G_person_pronouns, rt::import_from(crate::compose::remark::ID, "person_pronouns")?);
    rt::gset(n::G_PRIORITY, V::Int(300));
    rt::gset(n::G_THEIR_ANY, rt::add(&rt::add(rt::k(K + 41 /* (?: */), &rt::g_checked(n::G_THEIR_PERSON, "THEIR_PERSON")?)?, rt::k(K + 42))?);
    rt::gset(n::G_WHAT_THEY_ARE_INTO, rt::k(K + 43).clone());
    rt::gset(n::G_WHAT_THEY_DO, rt::k(K + 44).clone());
    rt::gset(n::G_NOT_TAKEN_UP, rt::b(B::frozenset, &[rt::k(K + 45).clone()], &[])?);
    rt::gset(n::G_NOT_TAKEN_UP_PHRASES, rt::k(K + 46).clone());
    rt::gset(n::G_THEIR_INTO, rt::pattern(&rt::add(&rt::add(rt::k(K + 47 /* ^my (?P<person> */), &rt::g_checked(n::G_THEIR_ANY, "THEIR_ANY")?)?, rt::k(K + 48))?, &V::Int(0))?);
    rt::gset(n::G_THEIR_LOVES, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 47 /* ^my (?P<person> */), &rt::g_checked(n::G_THEIR_ANY, "THEIR_ANY")?)?, rt::k(K + 49 /* )(?:'?s)?  */))?, &rt::g_checked(n::G_WHAT_THEY_ARE_INTO, "WHAT_THEY_ARE_INTO")?)?, rt::k(K + 50 /*  (?P<thing>[a-z][a-z' \\-]{1,22})$ */))?, &V::Int(0))?);
    rt::gset(n::G_THEIR_DOES, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 47 /* ^my (?P<person> */), &rt::g_checked(n::G_THEIR_ANY, "THEIR_ANY")?)?, rt::k(K + 49 /* )(?:'?s)?  */))?, &rt::g_checked(n::G_WHAT_THEY_DO, "WHAT_THEY_DO")?)?, rt::k(K + 51 /*  (?:in |with |for |at )?(?P<thing>[a-z][a-z' \\-]{1,22})$ */))?, &V::Int(0))?);
    rt::gset(n::G_THEIR_TOOK_UP, rt::pattern(&rt::add(&rt::add(rt::k(K + 47 /* ^my (?P<person> */), &rt::g_checked(n::G_THEIR_ANY, "THEIR_ANY")?)?, rt::k(K + 52))?, &V::Int(0))?);
    rt::gset(n::G_THEIR_KEEPS, rt::pattern(&rt::add(&rt::add(rt::k(K + 47 /* ^my (?P<person> */), &rt::g_checked(n::G_THEIR_ANY, "THEIR_ANY")?)?, rt::k(K + 53))?, &V::Int(0))?);
    rt::gset(n::G_THEIR_GOOD_AT, rt::pattern(&rt::add(&rt::add(rt::k(K + 47 /* ^my (?P<person> */), &rt::g_checked(n::G_THEIR_ANY, "THEIR_ANY")?)?, rt::k(K + 54))?, &V::Int(0))?);
    rt::gset(n::G_THEIR_VISIT, rt::pattern(&rt::add(&rt::add(rt::k(K + 47 /* ^my (?P<person> */), &rt::g_checked(n::G_THEIR_ANY, "THEIR_ANY")?)?, rt::k(K + 55))?, &V::Int(0))?);
    rt::gset(n::G_THEIR_IS_A_ROLE, rt::pattern(&rt::add(&rt::add(rt::k(K + 47 /* ^my (?P<person> */), &rt::g_checked(n::G_THEIR_ANY, "THEIR_ANY")?)?, rt::k(K + 56))?, &V::Int(0))?);
    rt::gset(n::G_THEIRS_ROLE_LINES, rt::k(K + 57).clone());
    rt::gset(n::G_THEIRS_INTO_LINES, rt::k(K + 58).clone());
    rt::gset(n::G_THEIRS_LOVES_LINES, rt::k(K + 59).clone());
    rt::gset(n::G_THEIRS_DOES_LINES, rt::k(K + 60).clone());
    rt::gset(n::G_THEIRS_GOOD_AT_LINES, rt::k(K + 61).clone());
    rt::gset(n::G_THEIRS_VISIT_LINES, rt::k(K + 62).clone());
    rt::gset(n::G__starts_a_sentence, rt::def(&SIG__starts_a_sentence, vec![], self::_starts_a_sentence));
    rt::gset(n::G__the_turn_before_was_a_feeling, rt::def(&SIG__the_turn_before_was_a_feeling, vec![], self::_the_turn_before_was_a_feeling));
    rt::gset(n::G__a_thing_nobody_is_into, rt::def(&SIG__a_thing_nobody_is_into, vec![], self::_a_thing_nobody_is_into));
    rt::gset(n::G_NOT_PLURAL, rt::b(B::frozenset, &[rt::k(K + 63).clone()], &[])?);
    rt::gset(n::G__a_plural_thing, rt::def(&SIG__a_plural_thing, vec![], self::_a_plural_thing));
    rt::gset(n::G__it_word, rt::def(&SIG__it_word, vec![], self::_it_word));
    rt::gset(n::G_BEFORE_AN_AUDIENCE, rt::b(B::frozenset, &[rt::k(K + 64).clone()], &[])?);
    rt::gset(n::G__watched, rt::def(&SIG__watched, vec![], self::_watched));
    rt::gset(n::G__does_pool, rt::def(&SIG__does_pool, vec![], self::_does_pool));
    rt::gset(n::G__fill_it, rt::def(&SIG__fill_it, vec![V::Undef, V::Undef, rt::k(K + 7 /* it */).clone()], self::_fill_it));
    rt::gset(n::G_reading, rt::def(&SIG_reading, vec![], self::reading));
    rt::gset(n::G_PLACEHOLDER_OPENINGS, rt::k(K + 65).clone());
    rt::gset(n::G__is_a_placeholder, rt::def(&SIG__is_a_placeholder, vec![], self::_is_a_placeholder));
    rt::gset(n::G_HEAVY_IN_THE_THREAD, rt::pattern(rt::k(K + 66), &V::Int(0))?);
    rt::gset(n::G__the_thread_is_heavy, rt::def(&SIG__the_thread_is_heavy, vec![], self::_the_thread_is_heavy));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
