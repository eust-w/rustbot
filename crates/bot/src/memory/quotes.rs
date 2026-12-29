//! Generated from `bot/memory/quotes.py` by tools/py2rs.py.
//!
//! The words an answer hands over to say, kept whole when the answer is cut down.
//!
//! A lot of the knowledge base's best answers end in the words the person can send: a letter to a
//! landlord, a message to a neighbour, the sentence to say at a counter. Those words sit inside
//! quotation marks, and they have full stops of their own - a letter is two or three sentences long.
//!
//! Every short form of an answer is made by cutting it at a full stop. That is right for a paragraph
//! of advice, and wrong for a quoted letter: the cut landed inside the quotes and the person was
//! given
//!
//!     Keep it short, dated and specific, and ask for a date: "Hi — I reported the boiler on [date]
//!     and nothing has been done.
//!
//! - half a letter, with the opening quotation mark never closed. Said after "how do i ask him
//! again", that is what the bot printed. Half a quotation is not a shorter version of the answer,
//! it is a broken one.
//!
//! So the two marks are counted, and a cut that stops with a quote still open is carried on until the
//! quote closes. Nothing else about the cut changes: a reply with no quotation in it comes back
//! exactly as the caller would have cut it.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 359;
const K: u32 = 60455;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 27715;
    pub const G_left_open: u32 = 27716;
    pub const G_closed: u32 = 27717;
    pub const G_NAME_END: u32 = 27718;
    pub const G_OPENS_ON_A_FIGURE: u32 = 27719;
    pub const G_a_name: u32 = 27720;
    pub const G_sentences: u32 = 27721;
}


/// True when `said` opens a quotation it does not close.
///
/// Each convention is counted on its own: an odd number of straight quotes, or more curly openers
/// than closers. Cheap, and it does not need to know which one an entry writes in.
pub fn left_open(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    v_said = rt::str(&{ let o1 = v_said.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } });
    if rt::truthy(&rt::rem(&rt::method(&v_said, "count", &[rt::k(K + 1 /* \" */).clone()], &[])?, &V::Int(2))?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::gt(&rt::method(&v_said, "count", &[rt::k(K + 3 /* “ */).clone()], &[])?, &rt::method(&v_said, "count", &[rt::k(K + 2 /* ” */).clone()], &[])?)?));
}
static SIG_left_open: rt::Sig = rt::Sig { name: "left_open", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// `said` carried on through `rest` until the quotation in it closes.
///
/// `said` is the short form the caller cut, `rest` the sentences after it in the same order, and
/// `whole` the answer they came from. A quote that never closes inside the answer cannot be cut
/// short at all, and `whole` is what comes back: it is long, but it is not broken.
pub fn closed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_rest = a[1].clone();
    let mut v_whole = a[2].clone();
    let mut v_part = V::Undef;
    v_said = rt::strip(&rt::str(&{ let o2 = v_said.clone(); if rt::truthy(&o2) { o2 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if !rt::truthy(&self::left_open(&[v_said.clone()])?) {
        return Ok(v_said.clone());
    }
    'l4: for x3 in rt::iter(&v_rest)? {
        v_part = x3;
        v_said = rt::strip(&rt::add(&rt::add(&v_said, rt::k(K + 4 /*   */))?, &rt::strip(&rt::str(&{ let o5 = v_part.clone(); if rt::truthy(&o5) { o5 } else { rt::k(K + 0 /*  */).clone() } }))?)?)?;
        if !rt::truthy(&self::left_open(&[v_said.clone()])?) {
            return Ok(v_said.clone());
        }
    }
    return Ok(rt::strip(&rt::str(&{ let o6 = v_whole.clone(); if rt::truthy(&o6) { o6 } else { v_said.clone() } }))?);
}
static SIG_closed: rt::Sig = rt::Sig { name: "closed", params: &["said", "rest", "whole"], positional: 3, vararg: false, kwarg: false };

/// True when the full stop ending `text[start:end]` is part of a name rather than a sentence.
pub fn a_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_start = a[1].clone();
    let mut v_end = a[2].clone();
    let mut v_before = V::Undef;
    let mut v_after = V::Undef;
    v_before = rt::strip(&rt::str(&rt::slice(&v_text, &v_start, &v_end, &V::None)?))?;
    if !rt::truthy(&rt::method(&v_before, "endswith", &[rt::k(K + 5 /* . */).clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_NAME_END), "search", &[v_before.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_after = rt::method(&rt::str(&rt::slice(&v_text, &v_end, &V::None, &V::None)?), "lstrip", &[], &[])?;
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_OPENS_ON_A_FIGURE), "match", &[v_after.clone()], &[])?)));
}
static SIG_a_name: rt::Sig = rt::Sig { name: "a_name", params: &["text", "start", "end"], positional: 3, vararg: false, kwarg: false };

/// `splitter`'s sentences, with a quotation or a name kept in one piece.
///
/// The sentence splitters in this package cut at a full stop and a space, which is right for a
/// paragraph of advice and wrong inside a quoted letter: "...nothing has been done. Please let
/// me know when an engineer can come" is one thing to hand over and two sentences to a splitter.
/// Half of it reached the person as a sentence of its own - "how do i ask him again" after the
/// landlord answer came back as the first half of the letter, quote open. A part that opens a
/// quotation belongs with the parts after it until the quote closes, so it is only a sentence
/// when the quote in it is finished.
pub fn sentences(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_splitter = a[1].clone();
    let mut v_parts = V::Undef;
    let mut v_start = V::Undef;
    let mut v_end = V::Undef;
    let mut v_out = V::Undef;
    let mut v_part = V::Undef;
    v_text = rt::str(&{ let o7 = v_text.clone(); if rt::truthy(&o7) { o7 } else { rt::k(K + 0 /*  */).clone() } });
    if !rt::truthy(&rt::b(B::hasattr, &[v_splitter.clone(), rt::k(K + 6 /* finditer */).clone()], &[])?) {
        return Ok(V::list({ let mut l8: Vec<V> = Vec::new();
        for x9 in rt::iter(&rt::method(&v_splitter, "split", &[v_text.clone()], &[])?)? {
        let v_part = x9;
        if !rt::truthy(&rt::strip(&rt::str(&v_part))?) { continue; }
        l8.push(rt::strip(&v_part)?);
        }
l8 }));
    }
    let p10_0 = V::list(vec![]);
    let p10_1 = V::Int(0);
    v_parts = p10_0;
    v_start = p10_1;
    'l12: for x11 in rt::iter(&rt::method(&v_splitter, "finditer", &[v_text.clone()], &[])?)? {
        v_end = x11;
        if rt::truthy(&self::a_name(&[v_text.clone(), v_start.clone(), rt::method(&v_end, "start", &[], &[])?])?) {
            continue 'l12;
        }
        let _ = rt::method(&v_parts, "append", &[rt::strip(&rt::slice(&v_text, &v_start, &rt::method(&v_end, "start", &[], &[])?, &V::None)?)?], &[])?;
        v_start = rt::method(&v_end, "end", &[], &[])?;
    }
    let _ = rt::method(&v_parts, "append", &[rt::strip(&rt::slice(&v_text, &v_start, &V::None, &V::None)?)?], &[])?;
    v_parts = V::list({ let mut l13: Vec<V> = Vec::new();
    for x14 in rt::iter(&v_parts)? {
    let v_part = x14;
    if !rt::truthy(&v_part) { continue; }
    l13.push(v_part.clone());
    }
l13 });
    v_out = V::list(vec![]);
    'l16: for x15 in rt::iter(&v_parts)? {
        v_part = x15;
        if (rt::truthy(&v_out) && rt::truthy(&self::left_open(&[rt::index(&v_out, &V::Int(-1))?])?)) {
            let w17 = rt::strip(&rt::add(&rt::add(&rt::index(&v_out, &V::Int(-1))?, rt::k(K + 4 /*   */))?, &v_part)?)?;
            rt::set_index(&v_out, &V::Int(-1), w17)?;
        } else {
            let _ = rt::method(&v_out, "append", &[v_part.clone()], &[])?;
        }
    }
    return Ok(v_out.clone());
}
static SIG_sentences: rt::Sig = rt::Sig { name: "sentences", params: &["text", "splitter"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_left_open, rt::def(&SIG_left_open, vec![], self::left_open));
    rt::gset(n::G_closed, rt::def(&SIG_closed, vec![V::Undef, V::Undef, rt::k(K + 0 /*  */).clone()], self::closed));
    rt::gset(n::G_NAME_END, rt::pattern(rt::k(K + 7), &V::Int(2))?);
    rt::gset(n::G_OPENS_ON_A_FIGURE, rt::pattern(rt::k(K + 8 /* ^[\\d*\\u00a3$\\u20ac] */), &V::Int(0))?);
    rt::gset(n::G_a_name, rt::def(&SIG_a_name, vec![], self::a_name));
    rt::gset(n::G_sentences, rt::def(&SIG_sentences, vec![], self::sentences));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
