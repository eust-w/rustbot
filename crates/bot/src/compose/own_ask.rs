//! Generated from `bot/compose/own_ask.py` by tools/py2rs.py.
//!
//! An ask about the asker's own feeling or conduct is not a look-up.
//!
//! The search hedge is written for the one gap it fits: a fact that lives somewhere - tonight's
//! trading hours, the bus time, a branch's phone number. Put in front of "what should i do about the
//! guilt" it answers a question nobody asked: there is nothing to search for, and sending somebody to
//! read about themselves is the one reply that cannot help. Main does this for seven of the eight
//! shapes below:
//!
//!     what should i do about the guilt     -> "That's beyond what I know well... Searching for it"
//!     why do i feel like this              -> the same
//!     what can i do about the shame        -> the same
//!     how do i forgive myself              -> the same
//!     how do i stop the panic              -> the same
//!     what is wrong with me                -> the same
//!
//! The rule, and the reason this file is written as one reader rather than six, is about the *shape*
//! of the line and not its wording: **when the person's own feeling is the whole subject of the ask,
//! no fact is being asked for**. So the reading is two halves, and a line has to have both:
//!
//! - an ask frame - "how do i <verb>", "what can i do about", "why do i <feel>", "what is wrong with
//!   me";
//! - and, after the ask is taken out, nothing left in the line that names a thing. "how do i stop the
//!   panic" is the feeling; "how do i stop the smoke alarm", "how do i get rid of the moths", "how do
//!   i stop the fan humming" are things, and every one of them keeps the answer it had. This is the
//!   same fence `bot/compose/loss.py` uses for the grief ask (`_a_question_about_the_feeling`), and
//!   it is what makes the reader safe against new wording: a word it does not know makes the reader
//!   stand down rather than guess.
//!
//! What it says, when it does answer: the same three things STYLE.md's "Not knowing, honestly" asks
//! for, in the order a friend says them - the honest limit in a few words (nobody can tell you why
//! from the outside; that is not a fact anyone can check), then the part that is true of this kind of
//! thing and is worth having (what guilt is for, what shame is heavier than, what helps while panic is
//! happening, the question underneath anger), then one question that opens the next turn. Nothing
//! here is a fact about the person: the pools only say what these feelings are like in general.
//!
//! A feeling that has a knowledge card keeps the card: this reader is asked at the very end, after
//! every pool, every advisor and both the bot's-own-answer and where-is-it-kept readers. Everything it
//! can see has already been given the turn.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 70;
const K: u32 = 6450;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 8082;
    pub const G_GUILT: u32 = 8083;
    pub const G_SHAME: u32 = 8084;
    pub const G_FEAR: u32 = 8085;
    pub const G_ANGER: u32 = 8086;
    pub const G_LOW: u32 = 8087;
    pub const G_SELF: u32 = 8088;
    pub const G_THE_ASK: u32 = 8089;
    pub const G_WRONG_WITH_ME: u32 = 8090;
    pub const G_ASK_WORDS: u32 = 8091;
    pub const G_ABOUT_WORDS: u32 = 8092;
    pub const G_APPRAISAL: u32 = 8093;
    pub const G__words: u32 = 8094;
    pub const G__named_thing: u32 = 8095;
    pub const G_GUILT_LINES: u32 = 8096;
    pub const G_SHAME_LINES: u32 = 8097;
    pub const G_FEAR_LINES: u32 = 8098;
    pub const G_ANGER_LINES: u32 = 8099;
    pub const G_LOW_LINES: u32 = 8100;
    pub const G_WHAT_IS_WRONG_LINES: u32 = 8101;
    pub const G_POOLS: u32 = 8102;
    pub const G__family: u32 = 8103;
    pub const G_answer: u32 = 8104;
}


pub fn _words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    return Ok(V::list({ let mut l1: Vec<V> = Vec::new();
    for x2 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 0 /* [^a-z']+ */).clone(), rt::lower(&rt::str(&{ let o3 = v_clean.clone(); if rt::truthy(&o3) { o3 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)? {
    let v_w = x2;
    if !rt::truthy(&v_w) { continue; }
    l1.push(v_w.clone());
    }
l1 }));
}
static SIG__words: rt::Sig = rt::Sig { name: "_words", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// A content word in the line that is not the ask and not the feeling.
///
/// One is enough: "how do i stop the panic" has none and is the feeling; "how do i stop the panic
/// alarm" has "alarm" and is a thing. A word nobody put in ASK_WORDS is a subject until proven
/// otherwise, so a new shape stands down rather than answer as if it were a feeling.
pub fn _named_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_feeling_seen = V::Undef;
    let mut v_word = V::Undef;
    v_feeling_seen = V::Bool(false);
    'l5: for x4 in rt::iter(&self::_words(&[v_clean.clone()])?)? {
        v_word = x4;
        if rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 2 /* 's */).clone()], &[])?) {
            v_word = rt::slice(&v_word, &V::None, &V::Int(-2), &V::None)?;
        }
        if (rt::contains(&rt::g(n::G_SELF), &v_word)? || rt::contains(&rt::g(n::G_APPRAISAL), &v_word)?) {
            v_feeling_seen = V::Bool(true);
            continue 'l5;
        }
        if (rt::truthy(&v_feeling_seen) && rt::contains(&rt::g(n::G_ABOUT_WORDS), &v_word)?) {
            return Ok(V::None);
        }
        if rt::contains(&rt::g(n::G_ASK_WORDS), &v_word)? {
            continue 'l5;
        }
        if (rt::lt(&V::int(rt::len(&v_word)?), &V::Int(3))? && !rt::contains(rt::k(K + 3), &v_word)?) {
            continue 'l5;
        }
        return Ok(v_word.clone());
    }
    return Ok(V::None);
}
static SIG__named_thing: rt::Sig = rt::Sig { name: "_named_thing", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The pool for the feeling in the line, or the what's-wrong-with-me one.
pub fn _family(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_feelings = V::Undef;
    let mut v_lines = V::Undef;
    v_words = rt::b(B::set, &[self::_words(&[v_clean.clone()])?], &[])?;
    if rt::truthy(&rt::method(&rt::g(n::G_WRONG_WITH_ME), "search", &[rt::str(&{ let o6 = v_clean.clone(); if rt::truthy(&o6) { o6 } else { rt::k(K + 1 /*  */).clone() } })], &[])?) {
        return Ok(rt::g(n::G_WHAT_IS_WRONG_LINES));
    }
    'l8: for x7 in rt::iter(&rt::g(n::G_POOLS))? {
        let w9 = x7;
        let u9 = rt::unpack(&w9, 2)?;
        v_feelings = u9[0].clone();
        v_lines = u9[1].clone();
        if rt::meets(&v_words, &v_feelings)? {
            return Ok(v_lines.clone());
        }
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 4 /* \\b(?:forgive|blame)\\s+(?:myself|me)\\b */).clone(), rt::str(&{ let o10 = v_clean.clone(); if rt::truthy(&o10) { o10 } else { rt::k(K + 1 /*  */).clone() } }), V::Int(2)], &[])?) {
        return Ok(rt::g(n::G_GUILT_LINES));
    }
    if rt::meets(&v_words, &rt::g(n::G_APPRAISAL))? {
        return Ok(rt::g(n::G_SHAME_LINES));
    }
    if rt::meets(&v_words, &rt::const_set(rt::k(K + 5), true))? {
        return Ok(rt::g(n::G_LOW_LINES));
    }
    return Ok(V::None);
}
static SIG__family: rt::Sig = rt::Sig { name: "_family", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// A reply for an ask about the asker's own feeling, or None.
///
/// Asked at the end of `_unknown`, so a line with a card, an entry, an advisor or a place keeps
/// all of them: this only ever stands where the search hedge would have been.
pub fn answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_lines = V::Undef;
    v_text = rt::strip(&rt::str(&{ let o11 = v_clean.clone(); if rt::truthy(&o11) { o11 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if !rt::truthy(&v_text) {
        return Ok(V::None);
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G_THE_ASK), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_WRONG_WITH_ME), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_named_thing(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    v_lines = self::_family(&[v_text.clone()])?;
    if !rt::truthy(&v_lines) {
        return Ok(V::None);
    }
    return Ok(rt::b(B::random_choice, &[v_lines.clone()], &[])?);
}
static SIG_answer: rt::Sig = rt::Sig { name: "answer", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_GUILT, rt::b(B::frozenset, &[rt::k(K + 6).clone()], &[])?);
    rt::gset(n::G_SHAME, rt::b(B::frozenset, &[rt::k(K + 7).clone()], &[])?);
    rt::gset(n::G_FEAR, rt::b(B::frozenset, &[rt::k(K + 8).clone()], &[])?);
    rt::gset(n::G_ANGER, rt::b(B::frozenset, &[rt::k(K + 9).clone()], &[])?);
    rt::gset(n::G_LOW, rt::b(B::frozenset, &[rt::k(K + 10).clone()], &[])?);
    rt::gset(n::G_SELF, rt::bit_or(&rt::bit_or(&rt::bit_or(&rt::bit_or(&rt::g_checked(n::G_GUILT, "GUILT")?, &rt::g_checked(n::G_SHAME, "SHAME")?)?, &rt::g_checked(n::G_FEAR, "FEAR")?)?, &rt::g_checked(n::G_ANGER, "ANGER")?)?, &rt::g_checked(n::G_LOW, "LOW")?)?);
    rt::gset(n::G_THE_ASK, rt::pattern(rt::k(K + 11), &V::Int(2))?);
    rt::gset(n::G_WRONG_WITH_ME, rt::pattern(rt::k(K + 12), &V::Int(2))?);
    rt::gset(n::G_ASK_WORDS, rt::bit_or(&rt::b(B::frozenset, &[rt::split(rt::k(K + 13))?], &[])?, &rt::g_checked(n::G_SELF, "SELF")?)?);
    rt::gset(n::G_ABOUT_WORDS, rt::b(B::frozenset, &[rt::k(K + 14).clone()], &[])?);
    rt::gset(n::G_APPRAISAL, rt::b(B::frozenset, &[rt::k(K + 15).clone()], &[])?);
    rt::gset(n::G__words, rt::def(&SIG__words, vec![], self::_words));
    rt::gset(n::G__named_thing, rt::def(&SIG__named_thing, vec![], self::_named_thing));
    rt::gset(n::G_GUILT_LINES, rt::k(K + 16).clone());
    rt::gset(n::G_SHAME_LINES, rt::k(K + 17).clone());
    rt::gset(n::G_FEAR_LINES, rt::k(K + 18).clone());
    rt::gset(n::G_ANGER_LINES, rt::k(K + 19).clone());
    rt::gset(n::G_LOW_LINES, rt::k(K + 20).clone());
    rt::gset(n::G_WHAT_IS_WRONG_LINES, rt::k(K + 21).clone());
    rt::gset(n::G_POOLS, V::tuple(vec![V::tuple(vec![rt::g_checked(n::G_GUILT, "GUILT")?, rt::g_checked(n::G_GUILT_LINES, "GUILT_LINES")?]), V::tuple(vec![rt::g_checked(n::G_SHAME, "SHAME")?, rt::g_checked(n::G_SHAME_LINES, "SHAME_LINES")?]), V::tuple(vec![rt::g_checked(n::G_FEAR, "FEAR")?, rt::g_checked(n::G_FEAR_LINES, "FEAR_LINES")?]), V::tuple(vec![rt::g_checked(n::G_ANGER, "ANGER")?, rt::g_checked(n::G_ANGER_LINES, "ANGER_LINES")?]), V::tuple(vec![rt::g_checked(n::G_LOW, "LOW")?, rt::g_checked(n::G_LOW_LINES, "LOW_LINES")?])]));
    rt::gset(n::G__family, rt::def(&SIG__family, vec![], self::_family));
    rt::gset(n::G_answer, rt::def(&SIG_answer, vec![V::Undef, V::None], self::answer));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
