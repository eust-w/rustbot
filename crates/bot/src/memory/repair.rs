//! Generated from `bot/memory/repair.py` by tools/py2rs.py.
//!
//! They swapped the thing they were asking about: "no i meant the front room".
//!
//! A person asks about one thing, gets an answer, and then says the thing they meant was a different
//! one. It is a repair, and it keeps the ask: the question is the same question about a different
//! thing. Main reads only the value side of that - `no i said 700`, `sorry, i meant the 13th of june`
//! - and there the store has a fact to move. When the thing swapped is the *subject* of the ask and
//! no fact holds it, the line was left to the composer, and the person who corrected themselves got
//! no answer at all:
//!
//! ```
//! i need to pick a paint colour for the hall
//!   -> "Pick the thing you cannot change - the floor, the tiles, the worktop..."
//! no i meant the front room
//!   -> "Thanks for telling me - I'm here if you want to dig into any of that."
//! its quite dark in there
//!   -> "It's quite dark in there - noted."
//! ```
//!
//! Two turns lost after a good answer. What they asked for is the same advice about the front room,
//! and the bot has it: read as the ask they would have said if they had said it right the first time,
//! it answers.
//!
//! So this module builds that ask. The thing the last line named is its last content word - the plan
//! is kept as the sentence it arrived in ("Pick a paint colour for the hall"), so the word that moves
//! is the one at the end of it - and the new thing takes its place:
//!
//!     i need to pick a paint colour for the hall  ->  i need to pick a paint colour for the front room
//!
//! Three rules keep it to the lines it is good at:
//!
//! * the whole line has to be the repair and a thing: "no i meant the front room", "sorry, i meant
//!   the other one" is refused because a pronoun names no thing, and "no i meant 500" is refused
//!   because a value is the store's own correction to make, not a subject to re-ask.
//! * the thing has to replace something: a word of its own already in the line ("no i meant the
//!   hall" after the hall) leaves the ask exactly as it was, and answering it again is a repeat.
//! * the answers have to have something to say about the ask they would have made. When they do not
//!   ("i live in bristol" / "no i meant leeds" is a fact to change, not an ask to answer) this module
//!   says nothing and the turn goes back to the rest of the bot, which knows how to move a fact.
//!
//! The store also keeps the swap, so the turns after it are about the thing they meant: the topic is
//! the corrected line and the plan says the new thing, or "its quite dark in there" is answered about
//! the hall they have just taken back.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 367;
const K: u32 = 61029;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 28053;
    pub const G_pick: u32 = 28054;
    pub const G_current: u32 = 28055;
    pub const G_last_user: u32 = 28056;
    pub const G_extract: u32 = 28057;
    pub const G_answer_in_hand: u32 = 28058;
    pub const G_keywords: u32 = 28059;
    pub const G_REPAIR: u32 = 28060;
    pub const G_BARE_REPAIR: u32 = 28061;
    pub const G_NOT_A_SWAP: u32 = 28062;
    pub const G_A_POSSESSION_REPAIR: u32 = 28063;
    pub const G_A_VERB_IN_THE_THING: u32 = 28064;
    pub const G_AN_INTENTION: u32 = 28065;
    pub const G_A_VALUE: u32 = 28066;
    pub const G_A_CONTRAST: u32 = 28067;
    pub const G_AN_ASK: u32 = 28068;
    pub const G_NOT_A_THING: u32 = 28069;
    pub const G_A_REMARK: u32 = 28070;
    pub const G_NOT_THE_THING: u32 = 28071;
    pub const G_A_DETERMINER: u32 = 28072;
    pub const G__the_thing: u32 = 28073;
    pub const G__a_different_thing: u32 = 28074;
    pub const G__content_words: u32 = 28075;
    pub const G__READINGS: u32 = 28076;
    pub const G__the_reading: u32 = 28077;
    pub const G__the_thing_the_reading_named: u32 = 28078;
    pub const G__the_thing_the_last_line_named: u32 = 28079;
    pub const G_A_POINTER: u32 = 28080;
    pub const G__the_noun_the_line_named: u32 = 28081;
    pub const G__the_pointer_refines: u32 = 28082;
    pub const G__the_relation: u32 = 28083;
    pub const G__the_person_the_line_named: u32 = 28084;
    pub const G__swapped: u32 = 28085;
    pub const G__no_repeat: u32 = 28086;
    pub const G__the_answer: u32 = 28087;
    pub const G__the_plain_answer: u32 = 28088;
    pub const G__about_the_same_thing: u32 = 28089;
    pub const G__the_shape_the_swap_had: u32 = 28090;
    pub const G__a_state_not_a_thing: u32 = 28091;
    pub const G__keep_the_swap: u32 = 28092;
    pub const G__the_paragraph_already_given: u32 = 28093;
    pub const G__names: u32 = 28094;
    pub const G__without_the_repeat_lead: u32 = 28095;
    pub const G__still_the_old_thing: u32 = 28096;
    pub const G__bare: u32 = 28097;
    pub const G__said_before: u32 = 28098;
    pub const G_A_FIGURE_REPAIR: u32 = 28099;
    pub const G_FIGURE_UNITS: u32 = 28100;
    pub const G_A_FIGURE: u32 = 28101;
    pub const G_FIGURE_OR_WORD: u32 = 28102;
    pub const G_SENTENCE_END: u32 = 28103;
    pub const G__the_same_words: u32 = 28104;
    pub const G__the_figure_in: u32 = 28105;
    pub const G__the_figure_they_meant: u32 = 28106;
    pub const G_THE_WORD_FOR: u32 = 28107;
    pub const G__the_answer_says: u32 = 28108;
    pub const G__the_figures_that_moved: u32 = 28109;
    pub const G__keep_the_corrected_answer: u32 = 28110;
    pub const G_SWAPPED: u32 = 28111;
    pub const G_AN_ASK_OPENS: u32 = 28112;
    pub const G_HEDGE: u32 = 28113;
    pub const G_A_REAL_ANSWER: u32 = 28114;
    pub const G_REPEAT_LEAD: u32 = 28115;
    pub const G_SAME_AGAIN: u32 = 28116;
    pub const G_SAME_ADVICE: u32 = 28117;
    pub const G_THE_FACT_MOVED: u32 = 28118;
    pub const G__KEEP: u32 = 28119;
    pub const G__a_fact_of_the_person: u32 = 28120;
    pub const G__a_list_of: u32 = 28121;
    pub const G__the_fact_moved_to_the_person_they_meant: u32 = 28122;
    pub const G__the_fact_moved_line: u32 = 28123;
    pub const G__the_swap_in_the_line: u32 = 28124;
    pub const G_keep_the_correction: u32 = 28125;
    pub const G_the_thing_they_meant: u32 = 28126;
}


/// The thing the repair names, in the words it was said in, or None.
pub fn _the_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_match = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_words = V::Undef;
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    if rt::truthy(&rt::method(&rt::g(n::G_AN_INTENTION), "search", &[v_said.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_CONTRAST), "search", &[v_said.clone()], &[])?) {
        return Ok(V::None);
    }
    v_match = rt::method(&rt::g(n::G_REPAIR), "match", &[v_said.clone()], &[])?;
    v_bare = V::Bool(false);
    if !rt::truthy(&v_match) {
        v_match = rt::method(&rt::g(n::G_A_POSSESSION_REPAIR), "match", &[v_said.clone()], &[])?;
        if !rt::truthy(&v_match) {
            v_match = rt::method(&rt::g(n::G_BARE_REPAIR), "match", &[v_said.clone()], &[])?;
            if rt::truthy(&v_match) {
                v_bare = V::Bool(true);
            }
        }
        if !rt::truthy(&v_match) {
            return Ok(V::None);
        }
    }
    v_thing = rt::b(B::re_sub, &[rt::k(K + 2 /* ^to\\s+(?:say\\s+|mean\\s+)? */).clone(), rt::k(K + 1 /*  */).clone(), rt::strip(&rt::method(&v_match, "group", &[rt::k(K + 3 /* thing */).clone()], &[])?)?], &[])?;
    v_thing = rt::method(&v_thing, "strip", &[rt::k(K + 4 /*  ,.!?;:\"' */).clone()], &[])?;
    if (!rt::truthy(&v_thing) || rt::truthy(&rt::method(&rt::g(n::G_A_VALUE), "search", &[v_thing.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_words = V::list({ let mut l2: Vec<V> = Vec::new();
    for x3 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 5 /* [a-z0-9']+ */).clone(), rt::lower(&v_thing)?], &[])?)? {
    let v_word = x3;
    l2.push(rt::method(&v_word, "strip", &[rt::k(K + 6 /* ' */).clone()], &[])?);
    }
l2 });
    if (!rt::truthy(&v_words) || { let mut r4 = true;
    'g4: for x5 in rt::iter(&v_words)? {
    let v_word = x5;
    if !rt::contains(&rt::g(n::G_NOT_A_THING), &v_word)? { r4 = false; break 'g4; }
    }
r4 }) {
        return Ok(V::None);
    }
    if rt::contains(&rt::g(n::G_A_REMARK), &rt::index(&v_words, &V::Int(0))?)? {
        return Ok(V::None);
    }
    if (rt::truthy(&v_bare) && !rt::truthy(&rt::method(&rt::g(n::G_A_DETERMINER), "match", &[v_thing.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&v_bare) && { let mut r6 = true;
    'g6: for x7 in rt::iter(&v_words)? {
    let v_word = x7;
    if !!rt::contains(&rt::g(n::G_NOT_THE_THING), &v_word)? { continue; }
    if !rt::contains(&rt::g(n::G_NOT_A_SWAP), &v_word)? { r6 = false; break 'g6; }
    }
r6 }) {
        return Ok(V::None);
    }
    if (rt::truthy(&v_bare) && { let mut r8 = false;
    'g8: for x9 in rt::iter(&v_words)? {
    let v_word = x9;
    if rt::contains(&rt::g(n::G_A_VERB_IN_THE_THING), &v_word)? { r8 = true; break 'g8; }
    }
r8 }) {
        return Ok(V::None);
    }
    if rt::contains(&rt::g(n::G_AN_ASK), &rt::index(&v_words, &V::Int(0))?)? {
        return Ok(V::None);
    }
    if (rt::contains(&rt::g(n::G_NOT_A_THING), &rt::index(&v_words, &V::Int(-1))?)? && !rt::eq(&rt::index(&v_words, &V::Int(-1))?, &rt::index(&v_words, &V::Int(0))?)) {
        return Ok(if !{ let mut r10 = true;
        'g10: for x11 in rt::iter(&v_words)? {
        let v_word = x11;
        if !rt::contains(&rt::bit_or(&rt::g(n::G_NOT_A_THING), &rt::g(n::G_NOT_THE_THING))?, &v_word)? { r10 = false; break 'g10; }
        }
r10 } { v_thing.clone() } else { V::None });
    }
    return Ok(v_thing.clone());
}
static SIG__the_thing: rt::Sig = rt::Sig { name: "_the_thing", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether the thing they meant is a thing of its own, and not the one already in the ask.
///
/// A word of the old thing inside the new one is a refinement, not a repeat: "i lost my keys"
/// then "no my car keys" is the answer about car keys, and "how long do i boil an egg" then "no a
/// duck egg" is the egg answer for a duck egg. The line is unchanged only when the new thing says
/// nothing the old one did not - "no i meant the hall" after the hall is the same ask, and
/// answering it again is a repeat.
pub fn _a_different_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_old = a[0].clone();
    let mut v_thing = a[1].clone();
    let mut v_held = V::Undef;
    let mut v_said = V::Undef;
    v_held = self::_content_words(&[v_old.clone()])?;
    v_said = self::_content_words(&[v_thing.clone()])?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::sub(&v_said, &v_held)?)));
}
static SIG__a_different_thing: rt::Sig = rt::Sig { name: "_a_different_thing", params: &["old", "thing"], positional: 2, vararg: false, kwarg: false };

/// The words a thing is named with, determiner and all left out.
pub fn _content_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = V::Undef;
    v_words = V::list({ let mut l12: Vec<V> = Vec::new();
    for x13 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 5 /* [a-z0-9']+ */).clone(), rt::lower(&rt::str(&{ let o14 = v_text.clone(); if rt::truthy(&o14) { o14 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)? {
    let v_word = x13;
    l12.push(rt::method(&v_word, "strip", &[rt::k(K + 6 /* ' */).clone()], &[])?);
    }
l12 });
    return Ok(V::set({ let mut t15 = rt::Set::default();
    for x16 in rt::iter(&v_words)? {
    let v_word = x16;
    if !(rt::truthy(&v_word) && !rt::contains(rt::k(K + 7), &v_word)?) { continue; }
    let y15 = v_word.clone();
    rt::set_put(&mut t15, y15)?;
    }
t15 }));
}
static SIG__content_words: rt::Sig = rt::Sig { name: "_content_words", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The understanding of the line the correction is about, read once and kept.
pub fn _the_reading(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_read = V::Undef;
    v_said = rt::str(&{ let o17 = v_line.clone(); if rt::truthy(&o17) { o17 } else { rt::k(K + 1 /*  */).clone() } });
    if rt::contains(&rt::g(n::G__READINGS), &v_said)? {
        return Ok(rt::index(&rt::g(n::G__READINGS), &v_said)?);
    }
    let _ = rt::import_from(crate::understanding::ID, "understand")?;
    let r18: Result<(), rt::Exc> = 't18: {
        v_read = rt::tr!('t18, crate::understanding::understand(&[v_said.clone(), { let mut d19 = rt::Dict::default();
rt::tr!('t18, rt::dict_put(&mut d19, rt::k(K + 8 /* turns */).clone(), V::list(vec![])));
V::dict(d19) }]));
        Ok(())
    };
    if let Err(e18) = r18 {
        {
            v_read = V::dict(rt::Dict::default());
        }
    }
    if !rt::isa(&v_read, &[B::dict]) {
        v_read = V::dict(rt::Dict::default());
    }
    if rt::gt(&V::int(rt::len(&rt::g(n::G__READINGS))?), &V::Int(12))? {
        let _ = rt::method(&rt::g(n::G__READINGS), "clear", &[], &[])?;
    }
    let w22 = v_read.clone();
    rt::set_index(&rt::g(n::G__READINGS), &v_said, w22)?;
    return Ok(v_read.clone());
}
static SIG__the_reading: rt::Sig = rt::Sig { name: "_the_reading", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The thing the reading finds in the line, or "" when it finds no single one.
///
/// "the washing machine is broken" then "no the dishwasher" is a swap of the machine. The last
/// content word of that line is "broken" - the state the thing is in, not the thing - so the
/// corrected ask came out as "the washing machine is dishwasher" and the row on how to run a
/// wash answered it. The reading names one thing there ("washing machine"), and the swap made on
/// that gives "the dishwasher is broken", which is the dishwasher's own row. Only a thing, never
/// a person: a correction of a person is `_the_person_the_line_named`'s to move.
pub fn _the_thing_the_reading_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_read = V::Undef;
    let mut v_found = V::Undef;
    let mut v_one = V::Undef;
    let mut v_text = V::Undef;
    let mut v_at = V::Undef;
    let mut v_index = V::Undef;
    let mut v_before = V::Undef;
    let mut v_said = V::Undef;
    v_read = self::_the_reading(&[v_line.clone()])?;
    v_found = V::list(vec![]);
    'l25: for x23 in rt::iter(&{ let o24 = rt::get(&v_read, rt::k(K + 10 /* entities */))?; if rt::truthy(&o24) { o24 } else { rt::k(K + 9).clone() } })? {
        v_one = x23;
        if !rt::isa(&v_one, &[B::dict]) {
            continue 'l25;
        }
        if !rt::contains(rt::k(K + 11), &rt::str(&{ let o26 = rt::get(&v_one, rt::k(K + 12 /* type */))?; if rt::truthy(&o26) { o26 } else { rt::k(K + 1 /*  */).clone() } }))? {
            continue 'l25;
        }
        v_text = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o27 = rt::get(&v_one, rt::k(K + 13 /* text */))?; if rt::truthy(&o27) { o27 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
        if !rt::truthy(&v_text) {
            continue 'l25;
        }
        v_at = rt::get(&v_one, rt::k(K + 14 /* at */))?;
        v_at = if rt::isa(&v_at, &[B::int]) { v_at.clone() } else { V::None };
        let _ = rt::method(&v_found, "append", &[V::tuple(vec![v_at.clone(), v_text.clone()])], &[])?;
    }
    if !rt::truthy(&v_found) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    let _ = rt::method(&v_found, "sort", &[], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["pair"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_pair = a[0].clone();
    Ok(V::tuple(vec![V::Bool(rt::is_none(&rt::index(&v_pair, &V::Int(0))?)), rt::index(&v_pair, &V::Int(0))?]))
}) })])?;
    v_one = rt::index(&rt::index(&v_found, &V::Int(0))?, &V::Int(1))?;
    'l29: for x28 in rt::iter(&rt::b(B::enumerate, &[rt::slice(&v_found, &V::Int(1), &V::None, &V::None)?], &[("start", V::Int(1))])?)? {
        let w30 = x28;
        let u30 = rt::unpack(&w30, 2)?;
        v_index = u30[0].clone();
        let w31 = u30[1].clone();
        let u31 = rt::unpack(&w31, 2)?;
        v_at = u31[0].clone();
        v_text = u31[1].clone();
        v_before = rt::index(&v_found, &rt::sub(&v_index, &V::Int(1))?)?;
        if (!rt::is_none(&v_at) && !rt::is_none(&rt::index(&v_before, &V::Int(0))?) && rt::eq(&v_at, &rt::add(&rt::index(&v_before, &V::Int(0))?, &V::int(rt::len(&rt::split(&rt::index(&v_before, &V::Int(1))?)?)?))?)) {
            v_one = rt::add(&rt::add(&v_one, rt::k(K + 0 /*   */))?, &v_text)?;
        } else {
            return Ok(rt::k(K + 1 /*  */).clone());
        }
    }
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o32 = v_line.clone(); if rt::truthy(&o32) { o32 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    return Ok(if rt::contains(&v_said, &v_one)? { v_one.clone() } else { rt::k(K + 1 /*  */).clone() });
}
static SIG__the_thing_the_reading_named: rt::Sig = rt::Sig { name: "_the_thing_the_reading_named", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The thing the ask before the repair was about: its last content word, or None.
///
/// A plan is kept as the sentence it arrived in, so the thing a line is about is at the end of
/// it: "pick a paint colour for the hall" is about the hall, "cook a whole chicken" is about the
/// chicken. A line that ends on a grammar word, a figure or a date named no thing this way, and
/// the swap is not made.
pub fn _the_thing_the_last_line_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    v_words = V::list({ let mut l33: Vec<V> = Vec::new();
    for x34 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 5 /* [a-z0-9']+ */).clone(), rt::lower(&rt::str(&{ let o35 = v_line.clone(); if rt::truthy(&o35) { o35 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)? {
    let v_word = x34;
    l33.push(rt::method(&v_word, "strip", &[rt::k(K + 6 /* ' */).clone()], &[])?);
    }
l33 });
    'l37: for x36 in rt::iter(&rt::b(B::reversed, &[v_words.clone()], &[])?)? {
        v_word = x36;
        if (rt::lt(&V::int(rt::len(&v_word)?), &V::Int(3))? || rt::contains(&rt::g(n::G_NOT_THE_THING), &v_word)? || rt::contains(&rt::g(n::G_NOT_A_THING), &v_word)?) {
            continue 'l37;
        }
        if (rt::contains(&rt::g(crate::memory::facts::n::G_MONTHS), &v_word)? || rt::contains(&rt::g(crate::memory::facts::n::G_DAYS), &v_word)? || rt::truthy(&rt::method(&v_word, "isdigit", &[], &[])?)) {
            return Ok(V::None);
        }
        if rt::truthy(&crate::memory::topics::keywords(&[v_word.clone()])?) {
            return Ok(v_word.clone());
        }
        return Ok(V::None);
    }
    return Ok(V::None);
}
static SIG__the_thing_the_last_line_named: rt::Sig = rt::Sig { name: "_the_thing_the_last_line_named", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The thing a pointer counts: the last noun the ask named, with the verbs passed over.
///
/// "my back hurts" names the back, not the hurting, and the hurting is the word at the end of the
/// line. A word that says what the thing is doing is not the thing.
pub fn _the_noun_the_line_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    v_words = V::list({ let mut l38: Vec<V> = Vec::new();
    for x39 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 5 /* [a-z0-9']+ */).clone(), rt::lower(&rt::str(&{ let o40 = v_line.clone(); if rt::truthy(&o40) { o40 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)? {
    let v_word = x39;
    l38.push(rt::method(&v_word, "strip", &[rt::k(K + 6 /* ' */).clone()], &[])?);
    }
l38 });
    'l42: for x41 in rt::iter(&rt::b(B::reversed, &[v_words.clone()], &[])?)? {
        v_word = x41;
        if (rt::lt(&V::int(rt::len(&v_word)?), &V::Int(3))? || rt::contains(&rt::g(n::G_NOT_THE_THING), &v_word)? || rt::contains(&rt::g(n::G_NOT_A_THING), &v_word)?) {
            continue 'l42;
        }
        if (rt::contains(&rt::g(n::G_A_VERB_IN_THE_THING), &v_word)? || rt::contains(&rt::g(crate::memory::facts::n::G_MONTHS), &v_word)? || rt::contains(&rt::g(crate::memory::facts::n::G_DAYS), &v_word)?) {
            continue 'l42;
        }
        if rt::truthy(&crate::memory::topics::keywords(&[v_word.clone()])?) {
            return Ok(v_word.clone());
        }
        return Ok(V::None);
    }
    return Ok(V::None);
}
static SIG__the_noun_the_line_named: rt::Sig = rt::Sig { name: "_the_noun_the_line_named", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// What the pointer refines, as the thing to swap in, or None.
///
/// Returns the pair (the word it counts, the thing to put in its place): "the lower one" about
/// "my back hurts" is ("back", "lower back").
pub fn _the_pointer_refines(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_mods = V::Undef;
    let mut v_noun = V::Undef;
    v_words = V::list({ let mut l43: Vec<V> = Vec::new();
    for x44 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 5 /* [a-z0-9']+ */).clone(), rt::lower(&rt::str(&{ let o45 = v_thing.clone(); if rt::truthy(&o45) { o45 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)? {
    let v_word = x44;
    l43.push(rt::method(&v_word, "strip", &[rt::k(K + 6 /* ' */).clone()], &[])?);
    }
l43 });
    if (!rt::truthy(&v_words) || !rt::contains(&rt::g(n::G_A_POINTER), &rt::index(&v_words, &V::Int(-1))?)?) {
        return Ok(V::None);
    }
    v_mods = V::list({ let mut l46: Vec<V> = Vec::new();
    for x47 in rt::iter(&rt::slice(&v_words, &V::None, &V::Int(-1), &V::None)?)? {
    let v_word = x47;
    if !(rt::ge(&V::int(rt::len(&v_word)?), &V::Int(2))? && !rt::contains(&rt::g(n::G_NOT_THE_THING), &v_word)? && !rt::contains(&rt::g(n::G_NOT_A_THING), &v_word)?) { continue; }
    l46.push(v_word.clone());
    }
l46 });
    if !rt::truthy(&v_mods) {
        return Ok(V::None);
    }
    v_noun = self::_the_noun_the_line_named(&[v_line.clone()])?;
    if !rt::truthy(&v_noun) {
        return Ok(V::None);
    }
    return Ok(V::tuple(vec![v_noun.clone(), rt::add(&rt::add(&rt::method(rt::k(K + 0 /*   */), "join", &[v_mods.clone()], &[])?, rt::k(K + 0 /*   */))?, &v_noun)?]));
}
static SIG__the_pointer_refines: rt::Sig = rt::Sig { name: "_the_pointer_refines", params: &["thing", "line"], positional: 2, vararg: false, kwarg: false };

/// The relation a word names, allowing for the way it is typed: "grans" is "gran".
///
/// "my grans 84" is "my gran's 84" with the apostrophe dropped, which is how most people type
/// it, and the word that moves on "sorry i meant my nan" is that gran. Without this the line was
/// read as being about a "grans", which is nobody, so the correction had no person to move and
/// the age stayed on the gran.
pub fn _the_relation(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_plain = V::Undef;
    v_plain = rt::method(&rt::lower(&rt::strip(&rt::str(&{ let o48 = v_word.clone(); if rt::truthy(&o48) { o48 } else { rt::k(K + 1 /*  */).clone() } }))?)?, "strip", &[rt::k(K + 6 /* ' */).clone()], &[])?;
    if rt::contains(&rt::g(crate::memory::facts::n::G_RELATIONS), &v_plain)? {
        return Ok(v_plain.clone());
    }
    if rt::truthy(&rt::method(&v_plain, "endswith", &[rt::k(K + 15 /* 's */).clone()], &[])?) {
        v_plain = rt::slice(&v_plain, &V::None, &V::Int(-2), &V::None)?;
    } else {
        if rt::truthy(&rt::method(&v_plain, "endswith", &[rt::k(K + 16 /* s */).clone()], &[])?) {
            v_plain = rt::slice(&v_plain, &V::None, &V::Int(-1), &V::None)?;
        }
    }
    if rt::contains(&rt::g(crate::memory::facts::n::G_RELATIONS), &v_plain)? {
        return Ok(v_plain.clone());
    }
    if rt::truthy(&rt::method(&v_plain, "endswith", &[rt::k(K + 6 /* ' */).clone()], &[])?) {
        v_plain = rt::slice(&v_plain, &V::None, &V::Int(-1), &V::None)?;
    }
    return Ok(if rt::contains(&rt::g(crate::memory::facts::n::G_RELATIONS), &v_plain)? { v_plain.clone() } else { V::None });
}
static SIG__the_relation: rt::Sig = rt::Sig { name: "_the_relation", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The person a correction of who is about: "my son has a cough" / "sorry, i meant my daughter".
///
/// A correction of a person often names somebody who would not fit where the last content word
/// of the line goes - "my son has a cough" with "my daughter" is not "my son has a my daughter" -
/// and the word that moves is the person the line was about. Only a correction that names a
/// person of its own is read this way; anything else keeps to the last content word.
pub fn _the_person_the_line_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_thing = a[1].clone();
    let mut v_named = V::Undef;
    let mut v_word = V::Undef;
    let mut v_person = V::Undef;
    v_named = V::set({ let mut t49 = rt::Set::default();
    for x50 in { let mut l51: Vec<V> = Vec::new();
    for x52 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 17 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o53 = v_thing.clone(); if rt::truthy(&o53) { o53 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)? {
    let v_word = x52;
    l51.push(self::_the_relation(&[v_word.clone()])?);
    }
l51 }.into_iter() {
    let v_person = x50;
    if !rt::truthy(&v_person) { continue; }
    let y49 = v_person.clone();
    rt::set_put(&mut t49, y49)?;
    }
t49 });
    if !rt::truthy(&v_named) {
        return Ok(V::None);
    }
    'l56: for x54 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 17 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o55 = v_line.clone(); if rt::truthy(&o55) { o55 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)? {
        v_word = x54;
        v_person = self::_the_relation(&[v_word.clone()])?;
        if (rt::truthy(&v_person) && !rt::contains(&v_named, &v_person)?) {
            return Ok(v_person.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_person_the_line_named: rt::Sig = rt::Sig { name: "_the_person_the_line_named", params: &["line", "thing"], positional: 2, vararg: false, kwarg: false };

/// The ask they would have said if they had said it right the first time.
pub fn _swapped(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_old = a[1].clone();
    let mut v_thing = a[2].clone();
    let mut v_said = V::Undef;
    let mut v_new = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_match = V::Undef;
    let mut v_before = V::Undef;
    let mut v_out = V::Undef;
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o57 = v_line.clone(); if rt::truthy(&o57) { o57 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    v_new = rt::strip(&rt::str(&{ let o58 = v_thing.clone(); if rt::truthy(&o58) { o58 } else { rt::k(K + 1 /*  */).clone() } }))?;
    v_tail = if rt::contains(&rt::g(crate::memory::facts::n::G_RELATIONS), &v_old)? { rt::k(K + 18 /* (?:'s|s)? */).clone() } else { rt::k(K + 1 /*  */).clone() };
    v_match = rt::b(B::re_search, &[rt::add(&rt::add(&rt::add(rt::k(K + 19 /* \\b */), &rt::b(B::re_escape, &[rt::str(&v_old)], &[])?)?, &v_tail)?, rt::k(K + 19 /* \\b */))?, v_said.clone(), V::Int(2)], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_before = rt::split(&rt::slice(&v_said, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?)?;
    if (rt::truthy(&v_before) && rt::truthy(&rt::b(B::re_match, &[rt::k(K + 20).clone(), v_new.clone(), V::Int(2)], &[])?)) {
        v_new = rt::b(B::re_sub, &[rt::k(K + 21).clone(), rt::k(K + 1 /*  */).clone(), v_new.clone()], &[("count", V::Int(1)), ("flags", V::Int(2))])?;
    }
    v_out = rt::add(&rt::add(&rt::slice(&v_said, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?, &v_new)?, &rt::slice(&v_said, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?)?;
    v_out = self::_no_repeat(&[rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&v_out)?], &[])?])?;
    return Ok(if rt::eq(&rt::lower(&v_out)?, &rt::lower(&v_said)?) { rt::k(K + 1 /*  */).clone() } else { v_out.clone() });
}
static SIG__swapped: rt::Sig = rt::Sig { name: "_swapped", params: &["line", "old", "thing"], positional: 3, vararg: false, kwarg: false };

/// The line without a run of words the swap made twice: "a new new shower" -> "a new shower".
///
/// The new thing brings its own words and the old one had them in front of it, so "i need a new
/// boiler" with "a new shower" is "i need a new new shower" unless one run goes. The words before
/// the thing are read from the left, so a thing that repeats a word already in the sentence keeps
/// the sentence's own word and drops its copy.
pub fn _no_repeat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_out = V::Undef;
    let mut v_word = V::Undef;
    v_words = rt::split(&v_line)?;
    v_out = V::list(vec![]);
    'l60: for x59 in rt::iter(&v_words)? {
        v_word = x59;
        if (rt::truthy(&v_out) && rt::eq(&rt::lower(&v_word)?, &rt::lower(&rt::index(&v_out, &V::Int(-1))?)?)) {
            continue 'l60;
        }
        let _ = rt::method(&v_out, "append", &[v_word.clone()], &[])?;
    }
    return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[v_out.clone()], &[])?);
}
static SIG__no_repeat: rt::Sig = rt::Sig { name: "_no_repeat", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// What the answers say about the ask they would have made, or None.
///
/// The readers are given this turn's memory, so the line is read on its own the way the
/// corrected ask would have been read on the turn it was first made: a swap is not a follow-up
/// to the thing it takes back.
pub fn _the_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_fresh = V::Undef;
    let mut v_key = V::Undef;
    let mut v_reply = V::Undef;
    let _ = rt::import_from(crate::modules::ID, "answers")?;
    let _ = rt::import_from(crate::understanding::ID, "understand")?;
    v_fresh = { let mut d61 = rt::Dict::default();
rt::dict_put(&mut d61, rt::k(K + 8 /* turns */).clone(), V::list(vec![]))?;
rt::dict_put(&mut d61, rt::k(K + 22 /* aside */).clone(), V::Bool(true))?;
rt::dict_put(&mut d61, rt::k(K + 23 /* understood */).clone(), crate::understanding::understand(&[v_line.clone(), { let mut d62 = rt::Dict::default();
rt::dict_put(&mut d62, rt::k(K + 8 /* turns */).clone(), V::list(vec![]))?;
V::dict(d62) }])?)?;
V::dict(d61) };
    'l64: for x63 in rt::iter(rt::k(K + 24))? {
        v_key = x63;
        if rt::contains(&v_memory, &v_key)? {
            let w65 = rt::index(&v_memory, &v_key)?;
            rt::set_index(&v_fresh, &v_key, w65)?;
        }
    }
    let r66: Result<(), rt::Exc> = 't66: {
        v_reply = rt::tr!('t66, rt::call(&rt::g(crate::modules::answers::n::G_respond), &[v_line.clone(), v_fresh.clone()], &[]));
        Ok(())
    };
    if let Err(e66) = r66 {
        {
            return Ok(V::None);
        }
    }
    if (rt::isa(&v_reply, &[B::str]) && rt::truthy(&rt::strip(&v_reply)?)) {
        'l68: for x67 in rt::iter(rt::k(K + 25))? {
            v_key = x67;
            if rt::contains(&v_fresh, &v_key)? {
                let w69 = rt::index(&v_fresh, &v_key)?;
                rt::set_index(&v_memory, &v_key, w69)?;
            }
        }
        return Ok(rt::strip(&v_reply)?);
    }
    return Ok(V::None);
}
static SIG__the_answer: rt::Sig = rt::Sig { name: "_the_answer", params: &["line", "memory"], positional: 2, vararg: false, kwarg: false };

/// What the answers say about the line as it stands, read with the chat it is in.
pub fn _the_plain_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_reply = V::Undef;
    let mut v_said = V::Undef;
    let _ = rt::import_from(crate::modules::ID, "answers")?;
    let r70: Result<(), rt::Exc> = 't70: {
        v_reply = rt::tr!('t70, rt::call(&rt::g(crate::modules::answers::n::G_respond), &[v_text.clone(), v_memory.clone()], &[]));
        Ok(())
    };
    if let Err(e70) = r70 {
        {
            return Ok(V::None);
        }
    }
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o71 = v_reply.clone(); if rt::truthy(&o71) { o71 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    return Ok({ let o72 = v_said.clone(); if rt::truthy(&o72) { o72 } else { V::None } });
}
static SIG__the_plain_answer: rt::Sig = rt::Sig { name: "_the_plain_answer", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether two answers are about the same thing, by the content words they share.
///
/// A correction line is read for an answer of its own, and that answer only counts when it is
/// about the thing the person just named: "sorry, i meant my dad" read whole reached the row on
/// how to word an apology and never says "dad", so it is an answer to the word "sorry" and not to
/// what they meant, while "sorry i meant a turkey" read whole is the turkey. The words are the
/// content words of both, stemmed, so "turkeys" and "turkey" are one thing.
pub fn _about_the_same_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_first = a[0].clone();
    let mut v_second = a[1].clone();
    let mut v_left = V::Undef;
    let mut v_right = V::Undef;
    v_left = V::set({ let mut t73 = rt::Set::default();
    for x74 in rt::iter(&crate::memory::topics::keywords(&[rt::str(&{ let o75 = v_first.clone(); if rt::truthy(&o75) { o75 } else { rt::k(K + 1 /*  */).clone() } })])?)? {
    let v_word = x74;
    if !rt::gt(&V::int(rt::len(&v_word)?), &V::Int(3))? { continue; }
    let y73 = v_word.clone();
    rt::set_put(&mut t73, y73)?;
    }
t73 });
    v_right = V::set({ let mut t76 = rt::Set::default();
    for x77 in rt::iter(&crate::memory::topics::keywords(&[rt::str(&{ let o78 = v_second.clone(); if rt::truthy(&o78) { o78 } else { rt::k(K + 1 /*  */).clone() } })])?)? {
    let v_word = x77;
    if !rt::gt(&V::int(rt::len(&v_word)?), &V::Int(3))? { continue; }
    let y76 = v_word.clone();
    rt::set_put(&mut t76, y76)?;
    }
t76 });
    return Ok(V::Bool(rt::meets(&v_left, &v_right)?));
}
static SIG__about_the_same_thing: rt::Sig = rt::Sig { name: "_about_the_same_thing", params: &["first", "second"], positional: 2, vararg: false, kwarg: false };

/// The corrected line written the way the store has always written it: the word at the end of
/// the line swapped for the new thing.
///
/// The reply to a correction is about the thing the line named ("the washing machine is broken" /
/// "no the dishwasher" is answered about dishwashers). The record the follow-ups are read against
/// is a different matter: everything downstream - the rewritten line a bare "what about a duck"
/// is read as, the words a part or a measure ask is filled from - was written against the store's
/// own shape, which swaps the last word of the line. Handing that a reshaped sentence changed
/// turns that answered before: "how long does a chicken take to roast" / "i meant a turkey" /
/// "what about a duck" reached the duck on the old shape and got a search hedge on the new one.
/// So the reply keeps the better reading and the bookkeeping keeps the old shape, and no chat
/// downstream of a correction moves.
pub fn _the_shape_the_swap_had(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_old = a[2].clone();
    let mut v_thing = a[3].clone();
    let mut v_last = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_older = V::Undef;
    v_last = rt::str(&{ let o79 = crate::memory::last_user(&[v_memory.clone(), V::Int(1)])?; if rt::truthy(&o79) { o79 } else { rt::k(K + 1 /*  */).clone() } });
    v_tail = if rt::truthy(&v_last) { self::_the_thing_the_last_line_named(&[v_last.clone()])? } else { rt::k(K + 1 /*  */).clone() };
    if (rt::truthy(&v_tail) && rt::truthy(&self::_a_state_not_a_thing(&[v_last.clone(), v_tail.clone()])?)) {
        return Ok(v_line.clone());
    }
    if (rt::truthy(&v_tail) && !rt::eq(&v_tail, &v_old) && rt::truthy(&self::_a_different_thing(&[v_tail.clone(), v_thing.clone()])?)) {
        v_older = self::_swapped(&[v_last.clone(), v_tail.clone(), v_thing.clone()])?;
        if rt::truthy(&v_older) {
            return Ok(v_older.clone());
        }
    }
    return Ok(v_line.clone());
}
static SIG__the_shape_the_swap_had: rt::Sig = rt::Sig { name: "_the_shape_the_swap_had", params: &["memory", "line", "old", "thing"], positional: 4, vararg: false, kwarg: false };

/// True when the word the line ends on is what the thing is doing or is, not a thing itself.
///
/// "the boiler is noisy" ends on what it is like, and "i need a new boiler" ends on the thing. The
/// copula in front of it is what tells the two apart, and it is the whole of the test on purpose:
/// a state word chosen from a list would miss the next one somebody says.
pub fn _a_state_not_a_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_tail = a[1].clone();
    let mut v_pattern = V::Undef;
    v_pattern = rt::add(&rt::add(rt::k(K + 26), &rt::b(B::re_escape, &[rt::str(&v_tail)], &[])?)?, rt::k(K + 19 /* \\b */))?;
    return Ok(V::Bool(rt::truthy(&rt::b(B::re_search, &[v_pattern.clone(), rt::str(&{ let o80 = v_line.clone(); if rt::truthy(&o80) { o80 } else { rt::k(K + 1 /*  */).clone() } }), V::Int(2)], &[])?)));
}
static SIG__a_state_not_a_thing: rt::Sig = rt::Sig { name: "_a_state_not_a_thing", params: &["line", "tail"], positional: 2, vararg: false, kwarg: false };

/// The topic and the plan are the corrected line, so the turns after it are about the thing
/// they meant rather than the one they took back.
pub fn _keep_the_swap(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_old = a[2].clone();
    let mut v_thing = a[3].clone();
    let mut v_record = V::Undef;
    let mut v_topics = V::Undef;
    let mut v_known = V::Undef;
    let mut v_key = V::Undef;
    let mut v_held = V::Undef;
    let mut v_moved = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_value = V::Undef;
    v_line = self::_the_shape_the_swap_had(&[v_memory.clone(), v_line.clone(), v_old.clone(), v_thing.clone()])?;
    v_record = crate::memory::topics::current(&[v_memory.clone()])?;
    if rt::isa(&v_record, &[B::dict]) {
        let w81 = v_line.clone();
        rt::set_index(&v_record, rt::k(K + 13 /* text */), w81)?;
        let w82 = crate::memory::topics::keywords(&[v_line.clone()])?;
        rt::set_index(&v_record, rt::k(K + 27 /* words */), w82)?;
        let w83 = v_thing.clone();
        rt::set_index(&v_record, rt::k(K + 28 /* corrected */), w83)?;
        v_topics = rt::get(&v_memory, rt::k(K + 29 /* topics */))?;
        if (rt::isa(&v_topics, &[B::list]) && rt::truthy(&v_topics) && !rt::is(&rt::index(&v_topics, &V::Int(-1))?, &v_record)) {
            let w84 = v_record.clone();
            rt::set_index(&v_topics, &V::Int(-1), w84)?;
        }
    }
    v_known = rt::get(&v_memory, rt::k(K + 30 /* user */))?;
    if !rt::isa(&v_known, &[B::dict]) {
        return Ok(V::None);
    }
    'l86: for x85 in rt::iter(rt::k(K + 31))? {
        v_key = x85;
        v_held = rt::get(&v_known, &v_key)?;
        if rt::isa(&v_held, &[B::str]) {
            v_moved = self::_swapped(&[v_held.clone(), v_old.clone(), v_thing.clone()])?;
            if rt::truthy(&v_moved) {
                let w87 = v_moved.clone();
                rt::set_index(&v_known, &v_key, w87)?;
            }
        } else {
            if rt::isa(&v_held, &[B::list]) {
                let w91 = V::list({ let mut l88: Vec<V> = Vec::new();
                for x89 in rt::iter(&v_held)? {
                let v_one = x89;
                l88.push({ let o90 = self::_swapped(&[rt::str(&v_one), v_old.clone(), v_thing.clone()])?; if rt::truthy(&o90) { o90 } else { rt::str(&v_one) } });
                }
l88 });
                rt::set_index(&v_known, &v_key, w91)?;
            }
        }
    }
    'l94: for x92 in rt::iter(&rt::b(B::reversed, &[rt::slice(&rt::b(B::list, &[{ let o93 = rt::get(&v_memory, rt::k(K + 32 /* facts_log */))?; if rt::truthy(&o93) { o93 } else { V::list(vec![]) } }], &[])?, &V::None, &V::Int(6), &V::None)?], &[])?)? {
        v_entry = x92;
        if (!rt::isa(&v_entry, &[B::dict]) || !rt::contains(rt::k(K + 31), &rt::get(&v_entry, rt::k(K + 33 /* key */))?)?) {
            continue 'l94;
        }
        v_value = rt::get(&v_entry, rt::k(K + 34 /* value */))?;
        if rt::isa(&v_value, &[B::str]) {
            v_moved = self::_swapped(&[v_value.clone(), v_old.clone(), v_thing.clone()])?;
            if rt::truthy(&v_moved) {
                let w95 = v_moved.clone();
                rt::set_index(&v_entry, rt::k(K + 34 /* value */), w95)?;
            }
        }
    }
    Ok(V::None)
}
static SIG__keep_the_swap: rt::Sig = rt::Sig { name: "_keep_the_swap", params: &["memory", "line", "old", "thing"], positional: 4, vararg: false, kwarg: false };

/// True when this answer is the one the chat has just read, with the thing's word changed.
///
/// `the washing machine is broken` / `no the dishwasher` gets the dishwasher card, and the store's
/// two cards for a machine that stops dead are the same paragraph with the machine's own word in
/// it. Read out, it is the same answer twice in two turns, which is what the rest of this module
/// spends its time preventing; what the person asked for was the swap, not the paragraph again.
pub fn _the_paragraph_already_given(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_old = a[2].clone();
    let mut v_thing = a[3].clone();
    let mut v_said = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_earlier = V::Undef;
    let mut v_other = V::Undef;
    let mut v_shared = V::Undef;
    v_said = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 5 /* [a-z0-9']+ */).clone(), rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o96 = v_answer.clone(); if rt::truthy(&o96) { o96 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?], &[])?], &[])?;
    if rt::lt(&V::int(rt::len(&v_said)?), &V::Int(25))? {
        return Ok(V::Bool(false));
    }
    v_turns = rt::get(&v_memory, rt::k(K + 8 /* turns */))?;
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(V::Bool(false));
    }
    'l98: for x97 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_turns, &V::Int(-4), &V::None, &V::None)?], &[])?)? {
        v_turn = x97;
        v_earlier = rt::str(&{ let o99 = rt::get(&{ let o101 = v_turn.clone(); if rt::truthy(&o101) { o101 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 35 /* bot */))?; if rt::truthy(&o99) { o99 } else { rt::k(K + 1 /*  */).clone() } });
        if rt::lt(&V::int(rt::len(&rt::split(&v_earlier)?)?), &V::Int(20))? {
            continue 'l98;
        }
        v_other = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 5 /* [a-z0-9']+ */).clone(), rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&v_earlier)?)?], &[])?], &[])?], &[])?;
        if !rt::truthy(&v_other) {
            continue 'l98;
        }
        v_shared = rt::div(&V::int(rt::len(&rt::bit_and(&v_said, &v_other)?)?), &rt::b(B::float, &[V::int(rt::len(&rt::bit_or(&v_said, &v_other)?)?)], &[])?)?;
        if rt::lt(&v_shared, &V::Float(0.8))? {
            continue 'l98;
        }
        if !(rt::truthy(&crate::memory::topics::keywords(&[v_thing.clone()])?) && rt::truthy(&crate::memory::topics::keywords(&[v_old.clone()])?)) {
            continue 'l98;
        }
        if (!rt::truthy(&self::_names(&[v_said.clone(), crate::memory::topics::keywords(&[v_thing.clone()])?])?) || !rt::truthy(&self::_names(&[v_other.clone(), crate::memory::topics::keywords(&[v_old.clone()])?])?)) {
            continue 'l98;
        }
        if rt::truthy(&self::_names(&[v_said.clone(), crate::memory::topics::keywords(&[v_old.clone()])?])?) {
            continue 'l98;
        }
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG__the_paragraph_already_given: rt::Sig = rt::Sig { name: "_the_paragraph_already_given", params: &["answer", "memory", "old", "thing"], positional: 4, vararg: false, kwarg: false };

/// True when a set of words of an answer holds one of the words, plural or possessive.
///
/// "the dishwasher" is in a card that says "most dishwashers that will not start", and the swap
/// is only worth standing down when the answer itself is about the thing they meant.
pub fn _names(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_wanted = a[1].clone();
    let mut v_one = V::Undef;
    let mut v_word = V::Undef;
    'l103: for x102 in rt::iter(&v_wanted)? {
        v_one = x102;
        v_one = rt::lower(&rt::str(&{ let o104 = v_one.clone(); if rt::truthy(&o104) { o104 } else { rt::k(K + 1 /*  */).clone() } }))?;
        if !rt::truthy(&v_one) {
            continue 'l103;
        }
        'l106: for x105 in rt::iter(&v_words)? {
            v_word = x105;
            if (rt::eq(&v_word, &v_one) || rt::eq(&v_word, &rt::add(&v_one, rt::k(K + 16 /* s */))?) || rt::eq(&rt::method(&v_word, "rstrip", &[rt::k(K + 16 /* s */).clone()], &[])?, &v_one)) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__names: rt::Sig = rt::Sig { name: "_names", params: &["words", "wanted"], positional: 2, vararg: false, kwarg: false };

/// The answer itself, without a lead-in that already names the thing they meant.
pub fn _without_the_repeat_lead(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(&rt::g(n::G_REPEAT_LEAD), "sub", &[rt::k(K + 1 /*  */).clone(), rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o107 = v_answer.clone(); if rt::truthy(&o107) { o107 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?], &[])?;
    return Ok(if rt::ge(&V::int(rt::len(&v_said)?), &V::Int(40))? { v_said.clone() } else { v_answer.clone() });
}
static SIG__without_the_repeat_lead: rt::Sig = rt::Sig { name: "_without_the_repeat_lead", params: &["answer"], positional: 1, vararg: false, kwarg: false };

/// True when the store's own answer is still about the thing they took back.
///
/// Read with the chat, "sorry i meant a turkey" is widened back to the chicken, and the answer
/// that comes back is a chicken curry - the thing they just replaced. An answer that opens on the
/// thing they meant is not this: "The same goes for the front room: before paint you need ..."
/// names the room, and only then talks about the paint both rooms share.
pub fn _still_the_old_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_old = a[1].clone();
    let mut v_thing = a[2].clone();
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    let mut v_opening = V::Undef;
    let mut v_word = V::Undef;
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o108 = v_answer.clone(); if rt::truthy(&o108) { o108 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_old) {
        return Ok(V::Bool(false));
    }
    v_words = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 17 /* [a-z']+ */).clone(), v_said.clone()], &[])?], &[])?;
    if !{ let mut r109 = false;
    'g109: for x110 in rt::iter(&{ let o111 = crate::memory::topics::keywords(&[v_old.clone()])?; if rt::truthy(&o111) { o111 } else { rt::k(K + 9).clone() } })? {
    let v_word = x110;
    if rt::contains(&v_words, &rt::lower(&rt::str(&v_word))?)? { r109 = true; break 'g109; }
    }
r109 } {
        return Ok(V::Bool(false));
    }
    v_opening = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 17 /* [a-z']+ */).clone(), rt::method(rt::k(K + 0 /*   */), "join", &[rt::slice(&rt::split(&v_said)?, &V::None, &V::Int(12), &V::None)?], &[])?], &[])?], &[])?;
    'l114: for x112 in rt::iter(&{ let o113 = crate::memory::topics::keywords(&[v_thing.clone()])?; if rt::truthy(&o113) { o113 } else { rt::k(K + 9).clone() } })? {
        v_word = x112;
        if rt::contains(&v_opening, &rt::lower(&rt::str(&v_word))?)? {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool(true));
}
static SIG__still_the_old_thing: rt::Sig = rt::Sig { name: "_still_the_old_thing", params: &["answer", "old", "thing"], positional: 3, vararg: false, kwarg: false };

/// The thing without the word in front of it, for a sentence that has one of its own.
pub fn _bare(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::split(&rt::method(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o115 = v_thing.clone(); if rt::truthy(&o115) { o115 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?, "strip", &[rt::k(K + 36 /*  ., */).clone()], &[])?)?;
    if (rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))? && rt::contains(rt::k(K + 37), &rt::lower(&rt::index(&v_words, &V::Int(0))?)?)?) {
        return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[rt::slice(&v_words, &V::Int(1), &V::None, &V::None)?], &[])?);
    }
    return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[v_words.clone()], &[])?);
}
static SIG__bare: rt::Sig = rt::Sig { name: "_bare", params: &["thing"], positional: 1, vararg: false, kwarg: false };

/// True when this answer is one the chat has already read, word for word.
///
/// The same ask about a thing of the same kind often reaches the same entry: "i need to pick a
/// paint colour for the hall" / "no i meant the front room" is the paint advice again, because
/// the advice is about paint and not about which room. Read out a second time with a nod in
/// front it is not a new answer, and the arbiter passes it over as an echo, which leaves the
/// turn to whatever else scored on the line. Said as the same advice for the thing they meant,
/// it is the answer, and it keeps the full paragraph for the follow-up that asks for it.
pub fn _said_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_opening = V::Undef;
    v_turns = rt::get(&v_memory, rt::k(K + 8 /* turns */))?;
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(V::Bool(false));
    }
    v_opening = rt::method(rt::k(K + 0 /*   */), "join", &[rt::slice(&rt::split(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&v_answer)?)?], &[])?)?, &V::None, &V::Int(10), &V::None)?], &[])?;
    if !rt::truthy(&v_opening) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r116 = false;
    'g116: for x117 in rt::iter(&v_turns)? {
    let v_turn = x117;
    if rt::contains(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o118 = rt::get(&{ let o120 = v_turn.clone(); if rt::truthy(&o120) { o120 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 35 /* bot */))?; if rt::truthy(&o118) { o118 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?, &v_opening)? { r116 = true; break 'g116; }
    }
r116 }));
}
static SIG__said_before: rt::Sig = rt::Sig { name: "_said_before", params: &["answer", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether two sentences are the same advice once their figures are taken out of them.
///
/// A figure takes its unit with it when it moves: "a 2kg bird takes roughly 1 hour 40 minutes"
/// and "a 3kg bird takes roughly 2 hours 20 minutes" are the same sentence with the arithmetic
/// done again, and the singular turning plural is part of the arithmetic, not a new sentence.
pub fn _the_same_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_one = a[0].clone();
    let mut v_other = a[1].clone();
    let mut v_stemmed = V::Undef;
    v_stemmed = { static SIG: rt::Sig = rt::Sig { name: "stemmed", params: &["sentence"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::split(&rt::method(&rt::g(n::G_FIGURE_OR_WORD), "sub", &[rt::k(K + 38 /* # */).clone(), rt::lower(&rt::str(&{ let o121 = v_sentence.clone(); if rt::truthy(&o121) { o121 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)?;
    return Ok(V::list({ let mut l122: Vec<V> = Vec::new();
    for x123 in rt::iter(&v_words)? {
    let v_word = x123;
    l122.push(if (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(3))? && rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 16 /* s */).clone()], &[])?)) { rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)? } else { v_word.clone() });
    }
l122 }));
}) };
    return Ok(V::Bool(rt::eq(&rt::call(&v_stemmed.clone(), &[v_one.clone()], &[])?, &rt::call(&v_stemmed.clone(), &[v_other.clone()], &[])?)));
}
static SIG__the_same_words: rt::Sig = rt::Sig { name: "_the_same_words", params: &["one", "other"], positional: 2, vararg: false, kwarg: false };

/// The figure at the end of the line a correction is about, and the unit said with it.
///
/// "im doing a roast for 6" -> the 6, with no unit of its own; "i need 2 kilos of potatoes" ->
/// the 2, in kilos. The last figure of the line is the one a person corrects, because it is the
/// one they have just said.
pub fn _the_figure_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_match = V::Undef;
    let mut v_unit = V::Undef;
    v_found = V::None;
    'l126: for x124 in rt::iter(&rt::method(&rt::g(n::G_A_FIGURE), "finditer", &[rt::str(&{ let o125 = v_line.clone(); if rt::truthy(&o125) { o125 } else { rt::k(K + 1 /*  */).clone() } })], &[])?)? {
        v_match = x124;
        v_unit = rt::lower(&{ let o127 = rt::method(&v_match, "group", &[rt::k(K + 39 /* unit */).clone()], &[])?; if rt::truthy(&o127) { o127 } else { rt::k(K + 1 /*  */).clone() } })?;
        v_found = V::tuple(vec![v_match.clone(), if rt::contains(&rt::g(n::G_FIGURE_UNITS), &v_unit)? { v_unit.clone() } else { rt::k(K + 1 /*  */).clone() }]);
    }
    return Ok(v_found.clone());
}
static SIG__the_figure_in: rt::Sig = rt::Sig { name: "_the_figure_in", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The answer worked out again for the figure they put right, or "".
///
/// "im doing a roast for 6" is answered with the joint to buy and the time in the oven for six,
/// and "sorry i meant 8" was met with "Thanks for telling me - I'm here if you want to dig into
/// any of that.": the number the whole answer was worked out from had changed, and nothing was
/// worked out again.
///
/// So the line is said again with the new figure in it and read as the ask it is, and what comes
/// back is the part of the answer that moved - the joint, the time - rather than the paragraph
/// the person has just read. That is only the right turn when the change really is only a
/// figure: both answers have to be word for word the same once the figures are taken out of
/// them. A correction that reaches a different answer altogether is a different question, and
/// the rest of the bot answers it.
pub fn _the_figure_they_meant(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_match = V::Undef;
    let mut v_figure = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_before = V::Undef;
    let mut v_found = V::Undef;
    let mut v_held = V::Undef;
    let mut v_held_unit = V::Undef;
    let mut v_line = V::Undef;
    let mut v_said = V::Undef;
    let mut v_scratch = V::Undef;
    let mut v_redone = V::Undef;
    let mut v_changed = V::Undef;
    v_match = rt::method(&rt::g(n::G_A_FIGURE_REPAIR), "match", &[rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o128 = v_text.clone(); if rt::truthy(&o128) { o128 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_figure = rt::method(&v_match, "group", &[rt::k(K + 40 /* figure */).clone()], &[])?;
    v_unit = rt::lower(&{ let o129 = rt::method(&v_match, "group", &[rt::k(K + 39 /* unit */).clone()], &[])?; if rt::truthy(&o129) { o129 } else { rt::k(K + 1 /*  */).clone() } })?;
    if (rt::truthy(&v_unit) && !rt::contains(&rt::g(n::G_FIGURE_UNITS), &v_unit)?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_before = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o130 = crate::memory::last_user(&[v_memory.clone(), V::Int(1)])?; if rt::truthy(&o130) { o130 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&v_before) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_found = self::_the_figure_in(&[v_before.clone()])?;
    if !rt::truthy(&v_found) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    let w131 = v_found.clone();
    let u131 = rt::unpack(&w131, 2)?;
    v_held = u131[0].clone();
    v_held_unit = u131[1].clone();
    if rt::eq(&rt::method(&v_held, "group", &[rt::k(K + 40 /* figure */).clone()], &[])?, &v_figure) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if (rt::truthy(&v_unit) && !rt::eq(&v_unit, &v_held_unit)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_line = rt::add(&rt::add(&rt::slice(&v_before, &V::None, &rt::method(&v_held, "start", &[rt::k(K + 40 /* figure */).clone()], &[])?, &V::None)?, &v_figure)?, &rt::slice(&v_before, &rt::method(&v_held, "end", &[rt::k(K + 40 /* figure */).clone()], &[])?, &V::None, &V::None)?)?;
    v_said = { let o133 = crate::memory::topics::answer_in_hand(&[v_memory.clone()])?; if rt::truthy(&o133) { o133 } else { V::dict(rt::Dict::default()) } };
    v_said = if rt::isa(&v_said, &[B::dict]) { rt::str(&{ let o134 = rt::get(&{ let o136 = v_said.clone(); if rt::truthy(&o136) { o136 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 35 /* bot */))?; if rt::truthy(&o134) { o134 } else { rt::k(K + 1 /*  */).clone() } }) } else { rt::k(K + 1 /*  */).clone() };
    if (!rt::truthy(&v_said) || !rt::truthy(&self::_the_answer_says(&[v_said.clone(), rt::method(&v_held, "group", &[rt::k(K + 40 /* figure */).clone()], &[])?])?)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_scratch = rt::b(B::dict, &[v_memory.clone()], &[])?;
    v_redone = self::_the_answer(&[v_line.clone(), v_scratch.clone()])?;
    if !rt::truthy(&v_redone) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_changed = self::_the_figures_that_moved(&[v_said.clone(), v_redone.clone()])?;
    if !rt::truthy(&v_changed) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    let _ = self::_keep_the_corrected_answer(&[v_memory.clone(), v_scratch.clone(), v_line.clone()])?;
    return Ok(v_changed.clone());
}
static SIG__the_figure_they_meant: rt::Sig = rt::Sig { name: "_the_figure_they_meant", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether the answer on the screen was worked out from this figure, in figures or words.
pub fn _the_answer_says(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_figure = a[1].clone();
    let mut v_spelling = V::Undef;
    'l138: for x137 in rt::iter(&V::tuple(vec![rt::str(&v_figure), rt::method(&rt::g(n::G_THE_WORD_FOR), "get", &[rt::str(&v_figure), rt::k(K + 1 /*  */).clone()], &[])?]))? {
        v_spelling = x137;
        if !rt::truthy(&v_spelling) {
            continue 'l138;
        }
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 41 /* (?<![\\d.]) */), &rt::b(B::re_escape, &[v_spelling.clone()], &[])?)?, rt::k(K + 42 /* (?![\\d]) */))?, v_said.clone(), V::Int(2)], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__the_answer_says: rt::Sig = rt::Sig { name: "_the_answer_says", params: &["said", "figure"], positional: 2, vararg: false, kwarg: false };

/// The sentences of the answer worked out again that carry a figure the first one did not.
///
/// Nothing comes back unless every sentence of the two is word for word the same once the
/// figures are out of them: then the advice has not changed and only the arithmetic has, so the
/// sentences whose arithmetic moved are the whole of what the person needs.
pub fn _the_figures_that_moved(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_redone = a[1].clone();
    let mut v_before = V::Undef;
    let mut v_after = V::Undef;
    let mut v_changed = V::Undef;
    let mut v_old = V::Undef;
    let mut v_new = V::Undef;
    v_before = V::list({ let mut l139: Vec<V> = Vec::new();
    for x140 in rt::iter(&rt::method(&rt::g(n::G_SENTENCE_END), "split", &[rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o141 = v_said.clone(); if rt::truthy(&o141) { o141 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?], &[])?)? {
    let v_one = x140;
    if !rt::truthy(&v_one) { continue; }
    l139.push(v_one.clone());
    }
l139 });
    v_after = V::list({ let mut l142: Vec<V> = Vec::new();
    for x143 in rt::iter(&rt::method(&rt::g(n::G_SENTENCE_END), "split", &[rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o144 = v_redone.clone(); if rt::truthy(&o144) { o144 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?], &[])?)? {
    let v_one = x143;
    if !rt::truthy(&v_one) { continue; }
    l142.push(v_one.clone());
    }
l142 });
    if (!rt::truthy(&v_before) || !rt::eq(&V::int(rt::len(&v_before)?), &V::int(rt::len(&v_after)?))) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_changed = V::list(vec![]);
    'l146: for x145 in rt::iter(&rt::b(B::zip, &[v_before.clone(), v_after.clone()], &[])?)? {
        let w147 = x145;
        let u147 = rt::unpack(&w147, 2)?;
        v_old = u147[0].clone();
        v_new = u147[1].clone();
        if !rt::truthy(&self::_the_same_words(&[v_old.clone(), v_new.clone()])?) {
            return Ok(rt::k(K + 1 /*  */).clone());
        }
        if !rt::eq(&v_old, &v_new) {
            let _ = rt::method(&v_changed, "append", &[v_new.clone()], &[])?;
        }
    }
    if !rt::truthy(&v_changed) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_said = rt::strip(&rt::method(rt::k(K + 0 /*   */), "join", &[v_changed.clone()], &[])?)?;
    return Ok(rt::add(&rt::method(&rt::slice(&v_said, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?);
}
static SIG__the_figures_that_moved: rt::Sig = rt::Sig { name: "_the_figures_that_moved", params: &["said", "redone"], positional: 2, vararg: false, kwarg: false };

/// The answers' note and the topic are the line with the right figure in it.
///
/// The reply below is part of a long answer, and the turn after it asks for another part of the
/// same one: "and how long does that take" after the joint and the time for eight has to reach
/// the eight, not the six the entry was first asked about.
pub fn _keep_the_corrected_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_scratch = a[1].clone();
    let mut v_line = a[2].clone();
    let mut v_key = V::Undef;
    let mut v_record = V::Undef;
    'l149: for x148 in rt::iter(rt::k(K + 25))? {
        v_key = x148;
        if rt::contains(&v_scratch, &v_key)? {
            let w150 = rt::index(&v_scratch, &v_key)?;
            rt::set_index(&v_memory, &v_key, w150)?;
        }
    }
    v_record = crate::memory::topics::current(&[v_memory.clone()])?;
    if rt::isa(&v_record, &[B::dict]) {
        let w151 = v_line.clone();
        rt::set_index(&v_record, rt::k(K + 13 /* text */), w151)?;
        let w152 = crate::memory::topics::keywords(&[v_line.clone()])?;
        rt::set_index(&v_record, rt::k(K + 27 /* words */), w152)?;
    }
    Ok(V::None)
}
static SIG__keep_the_corrected_answer: rt::Sig = rt::Sig { name: "_keep_the_corrected_answer", params: &["memory", "scratch", "line"], positional: 3, vararg: false, kwarg: false };

/// The first fact the store holds about somebody, as a person would say it: "84".
pub fn _a_fact_of_the_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_entry = a[0].clone();
    let mut v_age = V::Undef;
    let mut v_allergies = V::Undef;
    v_age = rt::get(&v_entry, rt::k(K + 43 /* age */))?;
    if rt::truthy(&v_age) {
        return Ok(rt::str(&v_age));
    }
    v_allergies = rt::get(&v_entry, rt::k(K + 44 /* allergies */))?;
    if rt::truthy(&v_allergies) {
        return Ok(rt::add(rt::k(K + 45 /* allergic to  */), &self::_a_list_of(&[v_allergies.clone()])?)?);
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__a_fact_of_the_person: rt::Sig = rt::Sig { name: "_a_fact_of_the_person", params: &["entry"], positional: 1, vararg: false, kwarg: false };

/// `nuts` -> "nuts", `nuts` and `dairy` -> "nuts and dairy".
pub fn _a_list_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_things = a[0].clone();
    let mut v_said = V::Undef;
    v_said = V::list({ let mut l153: Vec<V> = Vec::new();
    for x154 in rt::iter(&v_things)? {
    let v_one = x154;
    if !rt::truthy(&rt::strip(&rt::str(&v_one))?) { continue; }
    l153.push(rt::strip(&rt::str(&v_one))?);
    }
l153 });
    if !rt::truthy(&v_said) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if rt::eq(&V::int(rt::len(&v_said)?), &V::Int(1)) {
        return Ok(rt::index(&v_said, &V::Int(0))?);
    }
    return Ok(rt::add(&rt::add(&rt::method(rt::k(K + 46 /* ,  */), "join", &[rt::slice(&v_said, &V::None, &V::Int(-1), &V::None)?], &[])?, rt::k(K + 47 /*  and  */))?, &rt::index(&v_said, &V::Int(-1))?)?);
}
static SIG__a_list_of: rt::Sig = rt::Sig { name: "_a_list_of", params: &["things"], positional: 1, vararg: false, kwarg: false };

/// The facts filed under the person they took back, moved onto the person they meant.
///
/// A correction of who says the words were wrong and the person is one: there is no gran to keep
/// an 84 for. The entry is put back through the store's own merge, so a name on it and a person
/// already held under the new word are read the same way as any other fact.
pub fn _the_fact_moved_to_the_person_they_meant(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_old = a[1].clone();
    let mut v_thing = a[2].clone();
    let mut v_text = a[3].clone();
    let mut v_wanted = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_fact = V::Undef;
    let mut v_moved = V::Undef;
    let _ = rt::import_from(crate::memory::ID, "others")?;
    let _ = rt::import_from(crate::memory::ID, "remember_other")?;
    v_wanted = crate::memory::facts::a_person_word(&[self::_bare(&[v_thing.clone()])?])?;
    if (!rt::truthy(&v_wanted) || rt::eq(&v_wanted, &crate::memory::facts::a_person_word(&[v_old.clone()])?)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    'l156: for x155 in rt::iter(&rt::b(B::list, &[crate::memory::others(&[v_memory.clone()])?], &[])?)? {
        v_entry = x155;
        if !rt::eq(&crate::memory::facts::a_person_word(&[rt::get(&v_entry, rt::k(K + 48 /* who */))?])?, &crate::memory::facts::a_person_word(&[v_old.clone()])?) {
            continue 'l156;
        }
        v_fact = self::_a_fact_of_the_person(&[v_entry.clone()])?;
        if !rt::truthy(&v_fact) {
            return Ok(rt::k(K + 1 /*  */).clone());
        }
        let _ = rt::method(&crate::memory::others(&[v_memory.clone()])?, "remove", &[v_entry.clone()], &[])?;
        v_moved = { let mut d157 = rt::Dict::default();
        for x158 in rt::iter(&rt::method(&v_entry, "items", &[], &[])?)? {
        let u159 = rt::unpack(&x158, 2)?;
        let v_key = u159[0].clone();
        let v_value = u159[1].clone();
        if !!rt::eq_str(&v_key, "who") { continue; }
        let (a157, b157) = (v_key.clone(), v_value.clone());
        rt::dict_put(&mut d157, a157, b157)?;
        }
V::dict(d157) };
        let w160 = v_wanted.clone();
        rt::set_index(&v_moved, rt::k(K + 48 /* who */), w160)?;
        let _ = crate::memory::remember_other(&[v_memory.clone(), v_moved.clone(), rt::str(&v_text)])?;
        return Ok(v_fact.clone());
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__the_fact_moved_to_the_person_they_meant: rt::Sig = rt::Sig { name: "_the_fact_moved_to_the_person_they_meant", params: &["memory", "old", "thing", "text"], positional: 4, vararg: false, kwarg: false };

/// The reply to a correction of who, when the fact is the only thing worth saying.
pub fn _the_fact_moved_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_fact = a[0].clone();
    let mut v_old = a[1].clone();
    let mut v_thing = a[2].clone();
    let mut v_text = a[3].clone();
    let mut v_memory = a[4].clone();
    let mut v_said = V::Undef;
    if !rt::truthy(&v_fact) {
        return Ok(V::None);
    }
    v_said = rt::method(&crate::compose::pick(&[rt::g(n::G_THE_FACT_MOVED), v_memory.clone(), rt::str(&v_text)])?, "format", &[], &[("new", self::_bare(&[v_thing.clone()])?), ("old", self::_bare(&[v_old.clone()])?), ("fact", v_fact.clone())])?;
    return Ok(if rt::truthy(&rt::method(&v_said, "endswith", &[rt::k(K + 49).clone()], &[])?) { v_said.clone() } else { rt::add(&v_said, rt::k(K + 50 /* . */))? });
}
static SIG__the_fact_moved_line: rt::Sig = rt::Sig { name: "_the_fact_moved_line", params: &["fact", "old", "thing", "text", "memory"], positional: 5, vararg: false, kwarg: false };

/// What the line swaps: (the last line, the words that could be the old thing, the new thing).
///
/// None when the line is no correction of a thing, or when there is no earlier line to correct.
/// The old thing is tried in order: the person the last line named, then the thing its reading
/// names - the thing and not the state it is in ("the washing machine is broken" names the
/// machine, not the broken) - then the word at the end of the line, which is what a row keyed on
/// the whole sentence was reached by.
pub fn _the_swap_in_the_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_thing = V::Undef;
    let mut v_last = V::Undef;
    let mut v_refined = V::Undef;
    let mut v_old = V::Undef;
    let mut v_olds = V::Undef;
    let mut v_one = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    v_thing = self::_the_thing(&[v_text.clone()])?;
    if (!rt::truthy(&v_thing) || rt::truthy(&rt::method(&rt::g(n::G_AN_ASK_OPENS), "match", &[v_thing.clone()], &[])?) || rt::truthy(&rt::method(&rt::method(&v_thing, "rstrip", &[], &[])?, "endswith", &[rt::k(K + 51 /* ? */).clone()], &[])?)) {
        return Ok(V::None);
    }
    v_last = rt::str(&{ let o161 = crate::memory::last_user(&[v_memory.clone(), V::Int(1)])?; if rt::truthy(&o161) { o161 } else { rt::k(K + 1 /*  */).clone() } });
    if !rt::truthy(&v_last) {
        return Ok(V::None);
    }
    v_refined = self::_the_pointer_refines(&[v_thing.clone(), v_last.clone()])?;
    if rt::truthy(&v_refined) {
        let w162 = v_refined.clone();
        let u162 = rt::unpack(&w162, 2)?;
        v_old = u162[0].clone();
        v_thing = u162[1].clone();
        return Ok(V::tuple(vec![v_last.clone(), V::list(vec![v_old.clone()]), v_thing.clone(), v_refined.clone()]));
    }
    v_old = self::_the_person_the_line_named(&[v_last.clone(), v_thing.clone()])?;
    v_olds = if rt::truthy(&v_old) { V::list(vec![v_old.clone()]) } else { V::list(vec![]) };
    'l164: for x163 in rt::iter(&V::tuple(vec![self::_the_thing_the_reading_named(&[v_last.clone()])?, self::_the_thing_the_last_line_named(&[v_last.clone()])?]))? {
        v_one = x163;
        if (rt::truthy(&v_one) && !rt::contains(&v_olds, &v_one)?) {
            let _ = rt::method(&v_olds, "append", &[v_one.clone()], &[])?;
        }
    }
    if !rt::truthy(&v_olds) {
        return Ok(V::None);
    }
    return Ok(V::tuple(vec![v_last.clone(), v_olds.clone(), v_thing.clone(), V::None]));
}
static SIG__the_swap_in_the_line: rt::Sig = rt::Sig { name: "_the_swap_in_the_line", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Keep the swap the line made, for a correction another reader answered.
///
/// "how long does a chicken take to roast" then "i meant a turkey" reads right either way - the
/// turkey row answers the correction itself - but the chat has still been corrected, and the line
/// after it has to be read against the turkey: asked "what about a duck" the chat was still on
/// the chicken, so the duck row was never reached and the person got a search hedge. Called by
/// the store whatever gave the reply, so the bookkeeping does not depend on which reader won the
/// turn.
pub fn keep_the_correction(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_found = V::Undef;
    let mut v_last = V::Undef;
    let mut v_olds = V::Undef;
    let mut v_thing = V::Undef;
    let mut v__refined = V::Undef;
    let mut v_one = V::Undef;
    let mut v_swapped = V::Undef;
    v_found = self::_the_swap_in_the_line(&[v_text.clone(), v_memory.clone()])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    let w165 = v_found.clone();
    let u165 = rt::unpack(&w165, 4)?;
    v_last = u165[0].clone();
    v_olds = u165[1].clone();
    v_thing = u165[2].clone();
    v__refined = u165[3].clone();
    'l167: for x166 in rt::iter(&v_olds)? {
        v_one = x166;
        if !rt::truthy(&self::_a_different_thing(&[v_one.clone(), v_thing.clone()])?) {
            continue 'l167;
        }
        v_swapped = self::_swapped(&[v_last.clone(), v_one.clone(), v_thing.clone()])?;
        if rt::truthy(&v_swapped) {
            let _ = self::_keep_the_swap(&[v_memory.clone(), v_swapped.clone(), v_one.clone(), v_thing.clone()])?;
            return Ok(V::None);
        }
    }
    Ok(V::None)
}
static SIG_keep_the_correction: rt::Sig = rt::Sig { name: "keep_the_correction", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The answer about the thing they said they meant, or None.
///
/// Called when the rest of the store has nothing to say about the line, so a value correction
/// and a fact to move have already had their turn.
pub fn the_thing_they_meant(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_figure = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_answer = V::Undef;
    let mut v_last = V::Undef;
    let mut v_olds = V::Undef;
    let mut v_refined = V::Undef;
    let mut v_held = V::Undef;
    let mut v_fact = V::Undef;
    let mut v_line = V::Undef;
    let mut v_old = V::Undef;
    let mut v_one = V::Undef;
    let mut v_swapped = V::Undef;
    let mut v_found = V::Undef;
    let mut v_plain = V::Undef;
    let mut v_shown = V::Undef;
    let mut v_said = V::Undef;
    let mut v_shape = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    v_figure = self::_the_figure_they_meant(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_figure) {
        return Ok(v_figure.clone());
    }
    v_thing = self::_the_thing(&[v_text.clone()])?;
    if !rt::truthy(&v_thing) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_AN_ASK_OPENS), "match", &[v_thing.clone()], &[])?) || rt::truthy(&rt::method(&rt::method(&v_thing, "rstrip", &[], &[])?, "endswith", &[rt::k(K + 51 /* ? */).clone()], &[])?)) {
        v_answer = self::_the_answer(&[v_thing.clone(), v_memory.clone()])?;
        if !rt::truthy(&v_answer) {
            return Ok(V::None);
        }
        v_answer = self::_without_the_repeat_lead(&[v_answer.clone()])?;
        if rt::truthy(&self::_said_before(&[v_answer.clone(), v_memory.clone()])?) {
            return Ok(V::None);
        }
        return Ok(if rt::truthy(&rt::method(&v_answer, "endswith", &[rt::k(K + 49).clone()], &[])?) { v_answer.clone() } else { rt::add(&v_answer, rt::k(K + 50 /* . */))? });
    }
    let w168 = self::_the_swap_in_the_line(&[v_text.clone(), v_memory.clone()])?;
    let u168 = rt::unpack(&w168, 4)?;
    v_last = u168[0].clone();
    v_olds = u168[1].clone();
    v_thing = u168[2].clone();
    v_refined = u168[3].clone();
    v_held = rt::index(&v_olds, &V::Int(0))?;
    v_fact = self::_the_fact_moved_to_the_person_they_meant(&[v_memory.clone(), v_held.clone(), v_thing.clone(), v_text.clone()])?;
    let p169_0 = rt::k(K + 1 /*  */).clone();
    let p169_1 = rt::k(K + 1 /*  */).clone();
    let p169_2 = rt::k(K + 1 /*  */).clone();
    v_answer = p169_0;
    v_line = p169_1;
    v_old = p169_2;
    'l171: for x170 in rt::iter(&v_olds)? {
        v_one = x170;
        if !rt::truthy(&self::_a_different_thing(&[v_one.clone(), v_thing.clone()])?) {
            continue 'l171;
        }
        v_swapped = self::_swapped(&[v_last.clone(), v_one.clone(), v_thing.clone()])?;
        if !rt::truthy(&v_swapped) {
            continue 'l171;
        }
        v_found = self::_the_answer(&[v_swapped.clone(), v_memory.clone()])?;
        if rt::truthy(&v_found) {
            let p172_0 = v_found.clone();
            let p172_1 = v_swapped.clone();
            let p172_2 = v_one.clone();
            v_answer = p172_0;
            v_line = p172_1;
            v_old = p172_2;
            break 'l171;
        }
    }
    if !rt::truthy(&v_answer) {
        return Ok(self::_the_fact_moved_line(&[v_fact.clone(), v_held.clone(), v_thing.clone(), v_text.clone(), v_memory.clone()])?);
    }
    v_answer = self::_without_the_repeat_lead(&[v_answer.clone()])?;
    v_plain = self::_the_plain_answer(&[v_text.clone(), v_memory.clone()])?;
    if (rt::truthy(&v_plain) && !(rt::truthy(&self::_about_the_same_thing(&[v_plain.clone(), v_thing.clone()])?) || rt::truthy(&self::_about_the_same_thing(&[v_plain.clone(), v_answer.clone()])?))) {
        v_plain = V::None;
    }
    if (rt::truthy(&v_plain) && rt::eq(&self::_without_the_repeat_lead(&[v_plain.clone()])?, &v_answer)) {
        let _ = self::_keep_the_swap(&[v_memory.clone(), v_line.clone(), v_old.clone(), v_thing.clone()])?;
        return Ok(V::None);
    }
    if (rt::truthy(&v_plain) && rt::gt(&V::int(rt::len(&v_plain)?), &rt::g(n::G_A_REAL_ANSWER))? && !rt::truthy(&rt::method(&rt::g(n::G_HEDGE), "search", &[v_plain.clone()], &[])?) && !rt::truthy(&self::_still_the_old_thing(&[v_plain.clone(), v_old.clone(), v_thing.clone()])?)) {
        if rt::truthy(&self::_said_before(&[v_plain.clone(), v_memory.clone()])?) {
            return Ok(V::None);
        }
        let _ = self::_keep_the_swap(&[v_memory.clone(), v_line.clone(), v_old.clone(), v_thing.clone()])?;
        return Ok(if rt::truthy(&rt::method(&v_plain, "endswith", &[rt::k(K + 49).clone()], &[])?) { v_plain.clone() } else { rt::add(&v_plain, rt::k(K + 50 /* . */))? });
    }
    if rt::eq(&v_plain, &v_answer) {
        let _ = self::_keep_the_swap(&[v_memory.clone(), v_line.clone(), v_old.clone(), v_thing.clone()])?;
        return Ok(V::None);
    }
    let _ = self::_keep_the_swap(&[v_memory.clone(), v_line.clone(), v_old.clone(), v_thing.clone()])?;
    if (rt::truthy(&v_refined) && !rt::truthy(&self::_said_before(&[v_answer.clone(), v_memory.clone()])?)) {
        return Ok(if rt::truthy(&rt::method(&v_answer, "endswith", &[rt::k(K + 49).clone()], &[])?) { v_answer.clone() } else { rt::add(&v_answer, rt::k(K + 50 /* . */))? });
    }
    v_shown = rt::add(&rt::method(&rt::slice(&v_thing, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_thing, &V::Int(1), &V::None, &V::None)?)?;
    if rt::truthy(&self::_the_paragraph_already_given(&[v_answer.clone(), v_memory.clone(), v_old.clone(), v_thing.clone()])?) {
        v_held = self::_bare(&[v_thing.clone()])?;
        if rt::contains(rt::k(K + 52), &rt::lower(&rt::index(&rt::split(&v_shown)?, &V::Int(0))?)?)? {
            v_held = rt::add(&rt::lower(&rt::slice(&v_shown, &V::None, &V::Int(1), &V::None)?)?, &rt::slice(&v_shown, &V::Int(1), &V::None, &V::None)?)?;
        }
        v_said = rt::method(&crate::compose::pick(&[rt::g(n::G_SAME_ADVICE), v_memory.clone(), rt::str(&v_text)])?, "format", &[], &[("said", v_shown.clone()), ("thing", v_held.clone()), ("old", self::_bare(&[v_old.clone()])?)])?;
        return Ok(if rt::truthy(&rt::method(&v_said, "endswith", &[rt::k(K + 49).clone()], &[])?) { v_said.clone() } else { rt::add(&v_said, rt::k(K + 50 /* . */))? });
    }
    if rt::truthy(&self::_said_before(&[v_answer.clone(), v_memory.clone()])?) {
        v_held = self::_bare(&[v_thing.clone()])?;
        if rt::contains(rt::k(K + 52), &rt::lower(&rt::index(&rt::split(&v_shown)?, &V::Int(0))?)?)? {
            v_held = rt::add(&rt::lower(&rt::slice(&v_shown, &V::None, &V::Int(1), &V::None)?)?, &rt::slice(&v_shown, &V::Int(1), &V::None, &V::None)?)?;
        }
        v_said = rt::method(&crate::compose::pick(&[rt::g(n::G_SAME_AGAIN), v_memory.clone(), rt::str(&v_text)])?, "format", &[], &[("said", v_shown.clone()), ("thing", v_held.clone()), ("old", self::_bare(&[v_old.clone()])?), ("answer", rt::add(&rt::lower(&rt::slice(&v_answer, &V::None, &V::Int(1), &V::None)?)?, &rt::slice(&v_answer, &V::Int(1), &V::None, &V::None)?)?)])?;
        return Ok(if rt::truthy(&rt::method(&v_said, "endswith", &[rt::k(K + 49).clone()], &[])?) { v_said.clone() } else { rt::add(&v_said, rt::k(K + 50 /* . */))? });
    }
    v_shape = crate::compose::pick(&[rt::g(n::G_SWAPPED), v_memory.clone(), rt::str(&v_text)])?;
    if !rt::truthy(&rt::method(&v_shape, "startswith", &[rt::k(K + 53 /* {thing} */).clone()], &[])?) {
        if rt::contains(rt::k(K + 52), &rt::lower(&rt::index(&rt::split(&v_shown)?, &V::Int(0))?)?)? {
            v_shown = rt::add(&rt::lower(&rt::slice(&v_shown, &V::None, &V::Int(1), &V::None)?)?, &rt::slice(&v_shown, &V::Int(1), &V::None, &V::None)?)?;
        }
    }
    v_said = rt::method(&v_shape, "format", &[], &[("thing", v_shown.clone())])?;
    return Ok(rt::strip(&rt::add(&rt::add(&v_said, rt::k(K + 0 /*   */))?, &v_answer)?)?);
}
static SIG_the_thing_they_meant: rt::Sig = rt::Sig { name: "the_thing_they_meant", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_current, rt::import_from(crate::memory::ID, "current")?);
    rt::gset(n::G_last_user, rt::import_from(crate::memory::ID, "last_user")?);
    rt::gset(n::G_extract, rt::import_from(crate::memory::ID, "facts")?);
    rt::gset(n::G_answer_in_hand, rt::import_from(crate::memory::topics::ID, "answer_in_hand")?);
    rt::gset(n::G_keywords, rt::import_from(crate::memory::topics::ID, "keywords")?);
    rt::gset(n::G_REPAIR, rt::pattern(rt::k(K + 54), &V::Int(2))?);
    rt::gset(n::G_BARE_REPAIR, rt::pattern(rt::k(K + 55), &V::Int(2))?);
    rt::gset(n::G_NOT_A_SWAP, rt::b(B::frozenset, &[rt::split(rt::k(K + 56))?], &[])?);
    rt::gset(n::G_A_POSSESSION_REPAIR, rt::pattern(rt::k(K + 57), &V::Int(2))?);
    rt::gset(n::G_A_VERB_IN_THE_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 58))?], &[])?);
    rt::gset(n::G_AN_INTENTION, rt::pattern(rt::k(K + 59 /* \\b(?:i|we)\\s+meant\\s+to\\s+(?!say\\b) */), &V::Int(2))?);
    rt::gset(n::G_A_VALUE, rt::pattern(rt::k(K + 60 /* \\d */), &V::Int(2))?);
    rt::gset(n::G_A_CONTRAST, rt::pattern(rt::k(K + 61 /* \\b(?:not|instead|isn'?t|wasn'?t|isnt|wasnt)\\b */), &V::Int(2))?);
    rt::gset(n::G_AN_ASK, rt::b(B::frozenset, &[rt::split(rt::k(K + 62))?], &[])?);
    rt::gset(n::G_NOT_A_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 63))?], &[])?);
    rt::gset(n::G_A_REMARK, rt::b(B::frozenset, &[rt::split(rt::k(K + 64))?], &[])?);
    rt::gset(n::G_NOT_THE_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 65))?], &[])?);
    rt::gset(n::G_A_DETERMINER, rt::pattern(rt::k(K + 20), &V::Int(2))?);
    rt::gset(n::G__the_thing, rt::def(&SIG__the_thing, vec![], self::_the_thing));
    rt::gset(n::G__a_different_thing, rt::def(&SIG__a_different_thing, vec![], self::_a_different_thing));
    rt::gset(n::G__content_words, rt::def(&SIG__content_words, vec![], self::_content_words));
    rt::gset(n::G__READINGS, V::dict(rt::Dict::default()));
    rt::gset(n::G__the_reading, rt::def(&SIG__the_reading, vec![], self::_the_reading));
    rt::gset(n::G__the_thing_the_reading_named, rt::def(&SIG__the_thing_the_reading_named, vec![], self::_the_thing_the_reading_named));
    rt::gset(n::G__the_thing_the_last_line_named, rt::def(&SIG__the_thing_the_last_line_named, vec![], self::_the_thing_the_last_line_named));
    rt::gset(n::G_A_POINTER, rt::b(B::frozenset, &[rt::k(K + 66).clone()], &[])?);
    rt::gset(n::G__the_noun_the_line_named, rt::def(&SIG__the_noun_the_line_named, vec![], self::_the_noun_the_line_named));
    rt::gset(n::G__the_pointer_refines, rt::def(&SIG__the_pointer_refines, vec![], self::_the_pointer_refines));
    rt::gset(n::G__the_relation, rt::def(&SIG__the_relation, vec![], self::_the_relation));
    rt::gset(n::G__the_person_the_line_named, rt::def(&SIG__the_person_the_line_named, vec![], self::_the_person_the_line_named));
    rt::gset(n::G__swapped, rt::def(&SIG__swapped, vec![], self::_swapped));
    rt::gset(n::G__no_repeat, rt::def(&SIG__no_repeat, vec![], self::_no_repeat));
    rt::gset(n::G__the_answer, rt::def(&SIG__the_answer, vec![], self::_the_answer));
    rt::gset(n::G__the_plain_answer, rt::def(&SIG__the_plain_answer, vec![], self::_the_plain_answer));
    rt::gset(n::G__about_the_same_thing, rt::def(&SIG__about_the_same_thing, vec![], self::_about_the_same_thing));
    rt::gset(n::G__the_shape_the_swap_had, rt::def(&SIG__the_shape_the_swap_had, vec![], self::_the_shape_the_swap_had));
    rt::gset(n::G__a_state_not_a_thing, rt::def(&SIG__a_state_not_a_thing, vec![], self::_a_state_not_a_thing));
    rt::gset(n::G__keep_the_swap, rt::def(&SIG__keep_the_swap, vec![], self::_keep_the_swap));
    rt::gset(n::G__the_paragraph_already_given, rt::def(&SIG__the_paragraph_already_given, vec![], self::_the_paragraph_already_given));
    rt::gset(n::G__names, rt::def(&SIG__names, vec![], self::_names));
    rt::gset(n::G__without_the_repeat_lead, rt::def(&SIG__without_the_repeat_lead, vec![], self::_without_the_repeat_lead));
    rt::gset(n::G__still_the_old_thing, rt::def(&SIG__still_the_old_thing, vec![], self::_still_the_old_thing));
    rt::gset(n::G__bare, rt::def(&SIG__bare, vec![], self::_bare));
    rt::gset(n::G__said_before, rt::def(&SIG__said_before, vec![], self::_said_before));
    rt::gset(n::G_A_FIGURE_REPAIR, rt::pattern(rt::k(K + 67), &V::Int(2))?);
    rt::gset(n::G_FIGURE_UNITS, rt::b(B::frozenset, &[rt::split(rt::k(K + 68))?], &[])?);
    rt::gset(n::G_A_FIGURE, rt::pattern(rt::k(K + 69 /* \\b(?P<figure>\\d+(?:\\.\\d+)?)\\s*(?P<unit>[a-z]{0,12}) */), &V::Int(2))?);
    rt::gset(n::G_FIGURE_OR_WORD, rt::pattern(rt::k(K + 70), &V::Int(2))?);
    rt::gset(n::G_SENTENCE_END, rt::pattern(rt::k(K + 71 /* (?<=[.!?])\\s+ */), &V::Int(0))?);
    rt::gset(n::G__the_same_words, rt::def(&SIG__the_same_words, vec![], self::_the_same_words));
    rt::gset(n::G__the_figure_in, rt::def(&SIG__the_figure_in, vec![], self::_the_figure_in));
    rt::gset(n::G__the_figure_they_meant, rt::def(&SIG__the_figure_they_meant, vec![], self::_the_figure_they_meant));
    rt::gset(n::G_THE_WORD_FOR, { let mut d174 = rt::Dict::default();
    for x175 in rt::iter(&rt::method(&rt::g_checked(crate::memory::facts::n::G_FIGURE_WORDS, "FIGURE_WORDS")?, "items", &[], &[])?)? {
    let u176 = rt::unpack(&x175, 2)?;
    let v_word = u176[0].clone();
    let v_number = u176[1].clone();
    let (a174, b174) = (v_number.clone(), v_word.clone());
    rt::dict_put(&mut d174, a174, b174)?;
    }
V::dict(d174) });
    rt::gset(n::G__the_answer_says, rt::def(&SIG__the_answer_says, vec![], self::_the_answer_says));
    rt::gset(n::G__the_figures_that_moved, rt::def(&SIG__the_figures_that_moved, vec![], self::_the_figures_that_moved));
    rt::gset(n::G__keep_the_corrected_answer, rt::def(&SIG__keep_the_corrected_answer, vec![], self::_keep_the_corrected_answer));
    rt::gset(n::G_SWAPPED, rt::k(K + 72).clone());
    rt::gset(n::G_AN_ASK_OPENS, rt::pattern(rt::k(K + 73), &V::Int(2))?);
    rt::gset(n::G_HEDGE, rt::pattern(rt::k(K + 74), &V::Int(2))?);
    rt::gset(n::G_A_REAL_ANSWER, V::Int(80));
    rt::gset(n::G_REPEAT_LEAD, rt::pattern(rt::k(K + 75), &V::Int(2))?);
    rt::gset(n::G_SAME_AGAIN, rt::k(K + 76).clone());
    rt::gset(n::G_SAME_ADVICE, rt::k(K + 77).clone());
    rt::gset(n::G_THE_FACT_MOVED, rt::k(K + 78).clone());
    rt::gset(n::G__KEEP, V::Bool(true));
    rt::gset(n::G__a_fact_of_the_person, rt::def(&SIG__a_fact_of_the_person, vec![], self::_a_fact_of_the_person));
    rt::gset(n::G__a_list_of, rt::def(&SIG__a_list_of, vec![], self::_a_list_of));
    rt::gset(n::G__the_fact_moved_to_the_person_they_meant, rt::def(&SIG__the_fact_moved_to_the_person_they_meant, vec![], self::_the_fact_moved_to_the_person_they_meant));
    rt::gset(n::G__the_fact_moved_line, rt::def(&SIG__the_fact_moved_line, vec![], self::_the_fact_moved_line));
    rt::gset(n::G__the_swap_in_the_line, rt::def(&SIG__the_swap_in_the_line, vec![], self::_the_swap_in_the_line));
    rt::gset(n::G_keep_the_correction, rt::def(&SIG_keep_the_correction, vec![], self::keep_the_correction));
    rt::gset(n::G_the_thing_they_meant, rt::def(&SIG_the_thing_they_meant, vec![], self::the_thing_they_meant));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
