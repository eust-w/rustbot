//! Generated from `bot/understanding/senses.py` by tools/py2rs.py.
//!
//! A word that names two everyday things, read from the whole line rather than the word.
//!
//! Some words are the name of one thing in a line and another thing in the next. "room" is the space
//! in a kitchen and a bed for the night; "bat" is a wooden thing you hit a ball with even though the
//! line says nothing about a game. The knowledge base matches on words, so a row that owns one sense
//! answers the other sense's line: "i have no room in my kitchen" was sent the hotel-overbooking card,
//! because "room" and "no room" are that row's key, and the same line typed "no room in my kitchen"
//! reached the storage answer. The rows had fenced each other with phrases ("have no room" was on the
//! storage row's `avoid` list to stop a hotel line being told to put a shelf up), so the same words
//! meant two things and only the phrase said which.
//!
//! Which sense a line means is not in the word: it is in the rest of the sentence. "in my kitchen",
//! "cupboard", "put away", "too much stuff" say the space; "hotel", "booking", "two nights",
//! "reception" say the bed. So this module reads the whole line - every word of it, wherever the word
//! stands - and reports the sense the line supports.
//!
//! The trick is the word nobody says: a line that says nothing either way gets **no reading**, and the
//! rows that own a sense stand aside instead of guessing. "my bat is broken" names a bat and a break,
//! and nothing in it says the animal or the game, so `senses()` says nothing about it and a row keyed
//! on the game does not answer it. Guessing is what put the cricket coaching on a broken bat.
//!
//! `understand()` reports the lot under one key, `sense`: a dict of word to the sense the line
//! supports, holding only the words the line actually settles. A row guards on it with a plain test,
//! so a word added here is a row's guard away from fixing every line about it.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 524;
const K: u32 = 75569;

/// Where this module keeps its names.
pub mod n {
    pub const G_CUES: u32 = 40868;
    pub const G_CUES_AFTER_A_FIGURE: u32 = 40869;
    pub const G__A_FIGURE: u32 = 40870;
    pub const G__a_figure_before: u32 = 40871;
    pub const G__forms: u32 = 40872;
    pub const G__the_words: u32 = 40873;
    pub const G__how_many_words: u32 = 40874;
    pub const G_senses: u32 = 40875;
}


/// Whether a figure stands right in front of `word` in the line as typed.
pub fn _a_figure_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_word = a[1].clone();
    let mut v_forms = V::Undef;
    let mut v_i = V::Undef;
    let mut v_token = V::Undef;
    let mut v_before = V::Undef;
    v_forms = self::_forms(&[v_word.clone()])?;
    'l3: for x1 in rt::iter(&rt::b(B::enumerate, &[{ let o2 = rt::get(&v_line, rt::k(K + 0 /* norm */))?; if rt::truthy(&o2) { o2 } else { V::list(vec![]) } }], &[])?)? {
        let w4 = x1;
        let u4 = rt::unpack(&w4, 2)?;
        v_i = u4[0].clone();
        v_token = u4[1].clone();
        if (!rt::contains(&v_forms, &rt::lower(&rt::str(&v_token))?)? || rt::eq(&v_i, &V::Int(0))) {
            continue 'l3;
        }
        v_before = rt::method(&rt::lower(&rt::str(&rt::index(&rt::index(&v_line, rt::k(K + 0 /* norm */))?, &rt::sub(&v_i, &V::Int(1))?)?))?, "strip", &[rt::k(K + 1 /* .,!?;: */).clone()], &[])?;
        if (rt::truthy(&rt::method(&v_before, "isdigit", &[], &[])?) || rt::contains(&rt::g(n::G__A_FIGURE), &v_before)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_figure_before: rt::Sig = rt::Sig { name: "_a_figure_before", params: &["line", "word"], positional: 2, vararg: false, kwarg: false };

/// The word and the plain form the readers compare it by ("nights" is "night").
pub fn _forms(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_forms = V::Undef;
    v_forms = rt::set(vec![v_word.clone()])?;
    if (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(3))? && rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 2 /* s */).clone()], &[])?) && !rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 3 /* ss */).clone()], &[])?)) {
        let _ = rt::method(&v_forms, "add", &[rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?], &[])?;
    }
    if (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(5))? && rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 4 /* es */).clone()], &[])?)) {
        let _ = rt::method(&v_forms, "add", &[rt::slice(&v_word, &V::None, &V::Int(-2), &V::None)?], &[])?;
    }
    return Ok(v_forms.clone());
}
static SIG__forms: rt::Sig = rt::Sig { name: "_forms", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// Every word of the line, from the reading, folded to the forms a cue is written in.
pub fn _the_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    let mut v_clean = V::Undef;
    v_words = V::list(vec![]);
    'l7: for x5 in rt::iter(&{ let o6 = rt::get(&v_line, rt::k(K + 0 /* norm */))?; if rt::truthy(&o6) { o6 } else { V::list(vec![]) } })? {
        v_word = x5;
        let _ = rt::method(&v_words, "append", &[rt::lower(&rt::str(&v_word))?], &[])?;
    }
    v_clean = rt::lower(&rt::str(&{ let o8 = rt::get(&v_line, rt::k(K + 6 /* clean */))?; if rt::truthy(&o8) { o8 } else { rt::k(K + 5 /*  */).clone() } }))?;
    if rt::truthy(&v_clean) {
        let _ = rt::method(&v_words, "extend", &[rt::split(&v_clean)?], &[])?;
    }
    return Ok(V::set({ let mut t9 = rt::Set::default();
    for x10 in rt::iter(&v_words)? {
    let v_word = x10;
    for x11 in rt::iter(&self::_forms(&[v_word.clone()])?)? {
    let v_form = x11;
    let y9 = v_form.clone();
    rt::set_put(&mut t9, y9)?;
    }
    }
t9 }));
}
static SIG__the_words: rt::Sig = rt::Sig { name: "_the_words", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// How many of the line's words one sense accounts for, each one counted once.
///
/// A cue list is written in the forms a person types, so it often holds a word and its plural
/// beside each other ("hotel hotels", "kitchen kitchens"). Counting the list rather than the
/// words then lets one word said once outvote a line that says two other things: "my hotel room
/// is too small" scored booking 2 and space 1 on the word `hotel` alone.
pub fn _how_many_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_cues = a[0].clone();
    let mut v_words = a[1].clone();
    return Ok(V::int(rt::len(&V::set({ let mut t12 = rt::Set::default();
    for x13 in rt::iter(&v_cues)? {
    let v_cue = x13;
    for x14 in rt::iter(&rt::bit_and(&self::_forms(&[v_cue.clone()])?, &v_words)?)? {
    let v_form = x14;
    let y12 = v_form.clone();
    rt::set_put(&mut t12, y12)?;
    }
    }
t12 }))?));
}
static SIG__how_many_words: rt::Sig = rt::Sig { name: "_how_many_words", params: &["cues", "words"], positional: 2, vararg: false, kwarg: false };

/// `{word: sense}` for each two-sense word whose sense the whole line supports.
///
/// The line is the `normalise()` reading, so `norm` and `clean` are both read. A sense needs one
/// more cue than the other sense of the same word: a tie is a line that says both (or neither),
/// and there the honest answer is no reading at all.
pub fn senses(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_found = V::Undef;
    let mut v_word = V::Undef;
    let mut v_by_sense = V::Undef;
    let mut v_scored = V::Undef;
    if !rt::isa(&v_line, &[B::dict]) {
        return Ok(V::dict(rt::Dict::default()));
    }
    v_words = self::_the_words(&[v_line.clone()])?;
    if !rt::truthy(&v_words) {
        return Ok(V::dict(rt::Dict::default()));
    }
    v_found = V::dict(rt::Dict::default());
    'l19: for x18 in rt::iter(&rt::method(&rt::g(n::G_CUES), "items", &[], &[])?)? {
        let w20 = x18;
        let u20 = rt::unpack(&w20, 2)?;
        v_word = u20[0].clone();
        v_by_sense = u20[1].clone();
        if !rt::meets(&self::_forms(&[v_word.clone()])?, &v_words)? {
            continue 'l19;
        }
        v_scored = rt::b(B::sorted, &[rt::generator({ let mut l21: Vec<V> = Vec::new();
        for x22 in rt::iter(&rt::method(&v_by_sense, "items", &[], &[])?)? {
        let u23 = rt::unpack(&x22, 2)?;
        let v_sense = u23[0].clone();
        let v_cues = u23[1].clone();
        l21.push(V::tuple(vec![self::_how_many_words(&[v_cues.clone(), v_words.clone()])?, v_sense.clone()]));
        }
l21 })], &[("reverse", V::Bool(true))])?;
        if rt::lt(&V::int(rt::len(&v_scored)?), &V::Int(2))? {
            continue 'l19;
        }
        if rt::eq(&rt::index(&rt::index(&v_scored, &V::Int(0))?, &V::Int(0))?, &V::Int(0)) {
            if (rt::contains(&rt::g(n::G_CUES_AFTER_A_FIGURE), &v_word)? && rt::truthy(&self::_a_figure_before(&[v_line.clone(), v_word.clone()])?)) {
                let w24 = rt::index(&rt::g(n::G_CUES_AFTER_A_FIGURE), &v_word)?;
                rt::set_index(&v_found, &v_word, w24)?;
            }
            continue 'l19;
        }
        if rt::eq(&rt::index(&rt::index(&v_scored, &V::Int(0))?, &V::Int(0))?, &rt::index(&rt::index(&v_scored, &V::Int(1))?, &V::Int(0))?) {
            continue 'l19;
        }
        let w25 = rt::index(&rt::index(&v_scored, &V::Int(0))?, &V::Int(1))?;
        rt::set_index(&v_found, &v_word, w25)?;
    }
    return Ok(v_found.clone());
}
static SIG_senses: rt::Sig = rt::Sig { name: "senses", params: &["line"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_CUES, { let mut d26 = rt::Dict::default();
rt::dict_put(&mut d26, rt::k(K + 7 /* room */).clone(), { let mut d27 = rt::Dict::default();
rt::dict_put(&mut d27, rt::k(K + 8 /* space */).clone(), rt::b(B::frozenset, &[rt::split(rt::k(K + 9))?], &[])?)?;
rt::dict_put(&mut d27, rt::k(K + 10 /* booking */).clone(), rt::b(B::frozenset, &[rt::split(rt::k(K + 11))?], &[])?)?;
V::dict(d27) })?;
rt::dict_put(&mut d26, rt::k(K + 12 /* bat */).clone(), { let mut d28 = rt::Dict::default();
rt::dict_put(&mut d28, rt::k(K + 13 /* sport */).clone(), rt::b(B::frozenset, &[rt::split(rt::k(K + 14))?], &[])?)?;
rt::dict_put(&mut d28, rt::k(K + 15 /* animal */).clone(), rt::b(B::frozenset, &[rt::split(rt::k(K + 16))?], &[])?)?;
V::dict(d28) })?;
rt::dict_put(&mut d26, rt::k(K + 17 /* coach */).clone(), { let mut d29 = rt::Dict::default();
rt::dict_put(&mut d29, rt::k(K + 18 /* vehicle */).clone(), rt::b(B::frozenset, &[rt::split(rt::k(K + 19))?], &[])?)?;
rt::dict_put(&mut d29, rt::k(K + 20 /* teacher */).clone(), rt::b(B::frozenset, &[rt::split(rt::k(K + 21))?], &[])?)?;
rt::dict_put(&mut d29, rt::k(K + 22 /* furniture */).clone(), rt::b(B::frozenset, &[rt::split(rt::k(K + 23))?], &[])?)?;
V::dict(d29) })?;
rt::dict_put(&mut d26, rt::k(K + 24 /* degrees */).clone(), { let mut d30 = rt::Dict::default();
rt::dict_put(&mut d30, rt::k(K + 25 /* temperature */).clone(), rt::b(B::frozenset, &[rt::split(rt::k(K + 26))?], &[])?)?;
rt::dict_put(&mut d30, rt::k(K + 27 /* university */).clone(), rt::b(B::frozenset, &[rt::split(rt::k(K + 28))?], &[])?)?;
rt::dict_put(&mut d30, rt::k(K + 29 /* angle */).clone(), rt::b(B::frozenset, &[rt::split(rt::k(K + 30))?], &[])?)?;
V::dict(d30) })?;
rt::dict_put(&mut d26, rt::k(K + 31 /* late */).clone(), { let mut d31 = rt::Dict::default();
rt::dict_put(&mut d31, rt::k(K + 32 /* time */).clone(), rt::b(B::frozenset, &[rt::split(rt::k(K + 33))?], &[])?)?;
rt::dict_put(&mut d31, rt::k(K + 34 /* cycle */).clone(), rt::b(B::frozenset, &[rt::split(rt::k(K + 35))?], &[])?)?;
V::dict(d31) })?;
V::dict(d26) });
    rt::gset(n::G_CUES_AFTER_A_FIGURE, rt::k(K + 36).clone());
    rt::gset(n::G__A_FIGURE, rt::b(B::frozenset, &[rt::split(rt::k(K + 37))?], &[])?);
    rt::gset(n::G__a_figure_before, rt::def(&SIG__a_figure_before, vec![], self::_a_figure_before));
    rt::gset(n::G__forms, rt::def(&SIG__forms, vec![], self::_forms));
    rt::gset(n::G__the_words, rt::def(&SIG__the_words, vec![], self::_the_words));
    rt::gset(n::G__how_many_words, rt::def(&SIG__how_many_words, vec![], self::_how_many_words));
    rt::gset(n::G_senses, rt::def(&SIG_senses, vec![], self::senses));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
