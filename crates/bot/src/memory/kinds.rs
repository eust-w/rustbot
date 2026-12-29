//! Generated from `bot/memory/kinds.py` by tools/py2rs.py.
//!
//! The kind of detail a line asks for, and the earlier line of theirs that gives that kind.
//!
//! `bot/memory/lineback.py` is the one check for "is there an earlier turn this line is about", and
//! its readers are matched on the words an ask shares with their lines. A whole family of asks shares
//! no word with the line that answers them:
//!
//!     the plumber is coming tuesday at 10                              what time again
//!     its a worcester bosch, about six years old                       and what make is the boiler
//!     its a dulox one, the blue tin                                     what colour was it
//!     we paid 28 pounds for it                                          how much was it again
//!
//! The ask names the *kind* of detail it wants - the time, the make, the colour, the price - and the
//! line gives that kind without ever using the word. So the question underneath is not "which line
//! shares a word with this ask" but "does an earlier line of theirs hold the kind of detail this line
//! asks for, about the thing this line names (or, when it names nothing, about anything the chat has
//! been on)".
//!
//! This module is the table for that question and nothing else: it reads, and never decides a reply.
//! `bot/memory/lineback.py` asks it last, after the readers that match on words, and says the line
//! back in its own voice.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 329;
const K: u32 = 58731;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 26432;
    pub const G_ASKS: u32 = 26433;
    pub const G_GIVES: u32 = 26434;
    pub const G_BACK_REF: u32 = 26435;
    pub const G_LEAD: u32 = 26436;
    pub const G_FRAME: u32 = 26437;
    pub const G_A_RECALL_SAID: u32 = 26438;
    pub const G_A_QUESTION: u32 = 26439;
    pub const G_UNNAMED_KINDS: u32 = 26440;
    pub const G_AN_END: u32 = 26441;
    pub const G_A_START: u32 = 26442;
    pub const G__the_other_end: u32 = 26443;
    pub const G_ASKS_WHAT_TO_DO: u32 = 26444;
    pub const G__flat: u32 = 26445;
    pub const G__words: u32 = 26446;
    pub const G__mentions: u32 = 26447;
    pub const G__their_lines: u32 = 26448;
    pub const G_the_kind_asked: u32 = 26449;
    pub const G_the_line_that_gives: u32 = 26450;
}


/// Whether the ask and the line are about different ends of the same plan.
pub fn _the_other_end(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_ask = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_asking_end = V::Undef;
    let mut v_asking_start = V::Undef;
    v_asking_end = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_AN_END), "search", &[v_ask.clone()], &[])?));
    v_asking_start = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_START), "search", &[v_ask.clone()], &[])?));
    if rt::eq(&v_asking_end, &v_asking_start) {
        return Ok(V::Bool(false));
    }
    return Ok(if rt::truthy(&v_asking_end) { V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_START), "search", &[v_line.clone()], &[])?)) } else { V::Bool(rt::truthy(&rt::method(&rt::g(n::G_AN_END), "search", &[v_line.clone()], &[])?)) });
}
static SIG__the_other_end: rt::Sig = rt::Sig { name: "_the_other_end", params: &["ask", "line"], positional: 2, vararg: false, kwarg: false };

pub fn _flat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?);
}
static SIG__flat: rt::Sig = rt::Sig { name: "_flat", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The words of a line worth matching on, stemmed the way people vary them.
pub fn _words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_length = a[1].clone();
    let mut v_out = V::Undef;
    let mut v_word = V::Undef;
    v_out = rt::b(B::set, &[], &[])?;
    'l3: for x2 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 2 /* [a-z][a-z'\\-]* */).clone(), self::_flat(&[v_line.clone()])?], &[])?)? {
        v_word = x2;
        v_word = rt::method(&v_word, "strip", &[rt::k(K + 3 /* '- */).clone()], &[])?;
        if (rt::lt(&V::int(rt::len(&v_word)?), &V::Int(3))? || rt::contains(&rt::g(n::G_FRAME), &v_word)?) {
            continue 'l3;
        }
        let _ = rt::method(&v_out, "add", &[v_word.clone()], &[])?;
        if (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(4))? && rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 4 /* s */).clone()], &[])?)) {
            let _ = rt::method(&v_out, "add", &[rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?], &[])?;
        }
    }
    return Ok(v_out.clone());
}
static SIG__words: rt::Sig = rt::Sig { name: "_words", params: &["line", "length"], positional: 2, vararg: false, kwarg: false };

/// Whether the line names one of the words, in the shape a line would hold it.
pub fn _mentions(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_wanted = a[1].clone();
    let mut v_have = V::Undef;
    let mut v_flat = V::Undef;
    let mut v_word = V::Undef;
    v_have = self::_words(&[v_line.clone(), V::Int(2)])?;
    v_flat = self::_flat(&[v_line.clone()])?;
    'l5: for x4 in rt::iter(&v_wanted)? {
        v_word = x4;
        if (rt::contains(&v_have, &v_word)? || rt::contains(&v_flat, &v_word)?) {
            return Ok(V::Bool(true));
        }
        if (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(4))? && rt::contains(&v_have, &rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__mentions: rt::Sig = rt::Sig { name: "_mentions", params: &["line", "wanted"], positional: 2, vararg: false, kwarg: false };

/// Every line of theirs in the chat, oldest first, without their own questions.
///
/// Their question is what they asked, not something they told: quoting it back answers a question
/// with the same question ("what size chicken now" came back as You said: "what size chicken do i
/// need"). A count asked for is left out of the table for the same reason: how many of something
/// is worked out from the facts on file, and the line that carries one of the figures is not the
/// count that was asked for.
pub fn _their_lines(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_out = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    v_turns = rt::get(&v_memory, rt::k(K + 5 /* turns */))?;
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(V::list(vec![]));
    }
    v_out = V::list(vec![]);
    'l7: for x6 in rt::iter(&v_turns)? {
        v_turn = x6;
        if rt::isa(&v_turn, &[B::str]) {
            continue 'l7;
        }
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l7;
        }
        v_line = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o8 = rt::get(&v_turn, rt::k(K + 6 /* user */))?; if rt::truthy(&o8) { o8 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
        if (!rt::truthy(&v_line) || rt::truthy(&rt::method(&rt::g(n::G_A_QUESTION), "match", &[v_line.clone()], &[])?)) {
            continue 'l7;
        }
        let _ = rt::method(&v_out, "append", &[v_line.clone()], &[])?;
    }
    return Ok(v_out.clone());
}
static SIG__their_lines: rt::Sig = rt::Sig { name: "_their_lines", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The kinds of detail the line asks for, in the order the table reads them.
pub fn the_kind_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_low = V::Undef;
    v_low = self::_flat(&[v_text.clone()])?;
    return Ok(V::list({ let mut l9: Vec<V> = Vec::new();
    for x10 in rt::iter(&rt::g(n::G_ASKS))? {
    let u11 = rt::unpack(&x10, 2)?;
    let v_kind = u11[0].clone();
    let v_pattern = u11[1].clone();
    if !rt::truthy(&rt::method(&v_pattern, "search", &[v_low.clone()], &[])?) { continue; }
    l9.push(v_kind.clone());
    }
l9 }));
}
static SIG_the_kind_asked: rt::Sig = rt::Sig { name: "the_kind_asked", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The earlier line of theirs that holds the kind of detail the line asks for, or None.
///
/// Returned as a small reading - `{"line": ..., "kind": ...}` - so the caller phrases it. Nothing
/// comes back when no earlier line of theirs gives that kind, which is what keeps a question about
/// the world ("how much does a new boiler cost", in a chat that never gave a price) out of it.
pub fn the_line_that_gives(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_lines = a[1].clone();
    let mut v_kinds = V::Undef;
    let mut v_low = V::Undef;
    let mut v_named = V::Undef;
    let mut v_asking_again = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_gives = V::Undef;
    let mut v_index = V::Undef;
    let mut v_line = V::Undef;
    v_kinds = self::the_kind_asked(&[v_text.clone()])?;
    if !rt::truthy(&v_kinds) {
        return Ok(V::None);
    }
    v_lines = V::list({ let mut l12: Vec<V> = Vec::new();
    for x13 in rt::iter(&{ let o14 = v_lines.clone(); if rt::truthy(&o14) { o14 } else { V::list(vec![]) } })? {
    let v_line = x13;
    if !(rt::truthy(&v_line) && !rt::truthy(&rt::method(&rt::g(n::G_A_QUESTION), "match", &[v_line.clone()], &[])?)) { continue; }
    l12.push(v_line.clone());
    }
l12 });
    if !rt::truthy(&v_lines) {
        return Ok(V::None);
    }
    v_low = rt::method(&rt::g(n::G_LEAD), "sub", &[rt::k(K + 1 /*  */).clone(), self::_flat(&[v_text.clone()])?], &[])?;
    if !rt::truthy(&rt::method(&rt::g(n::G_A_QUESTION), "match", &[v_low.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_ASKS_WHAT_TO_DO), "search", &[v_low.clone()], &[])?) {
        return Ok(V::None);
    }
    v_named = V::set({ let mut t15 = rt::Set::default();
    for x16 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 2 /* [a-z][a-z'\\-]* */).clone(), v_low.clone()], &[])?)? {
    let v_word = x16;
    if !(!rt::contains(&rt::g(n::G_FRAME), &v_word)? && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))?) { continue; }
    let y15 = v_word.clone();
    rt::set_put(&mut t15, y15)?;
    }
t15 });
    v_asking_again = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_RECALL_SAID), "search", &[v_low.clone()], &[])?));
    if (!rt::truthy(&v_named) && !rt::truthy(&v_asking_again) && !{ let mut r17 = false;
    'g17: for x18 in rt::iter(&v_kinds)? {
    let v_kind = x18;
    if rt::contains(&rt::g(n::G_UNNAMED_KINDS), &v_kind)? { r17 = true; break 'g17; }
    }
r17 }) {
        return Ok(V::None);
    }
    'l20: for x19 in rt::iter(&v_kinds)? {
        v_kind = x19;
        v_gives = rt::get(&rt::g(n::G_GIVES), &v_kind)?;
        if (rt::is_none(&v_gives) || (!rt::truthy(&v_named) && !rt::truthy(&v_asking_again) && !rt::contains(&rt::g(n::G_UNNAMED_KINDS), &v_kind)?)) {
            continue 'l20;
        }
        'l22: for x21 in rt::iter(&rt::b(B::range, &[rt::sub(&V::int(rt::len(&v_lines)?), &V::Int(1))?, V::Int(-1), V::Int(-1)], &[])?)? {
            v_index = x21;
            v_line = rt::index(&v_lines, &v_index)?;
            if !rt::truthy(&rt::method(&v_gives, "search", &[v_line.clone()], &[])?) {
                continue 'l22;
            }
            if rt::truthy(&self::_the_other_end(&[v_low.clone(), v_line.clone()])?) {
                continue 'l22;
            }
            if (!rt::truthy(&v_named) || rt::truthy(&self::_mentions(&[v_line.clone(), v_named.clone()])?)) {
                return Ok({ let mut d23 = rt::Dict::default();
rt::dict_put(&mut d23, rt::k(K + 7 /* line */).clone(), v_line.clone())?;
rt::dict_put(&mut d23, rt::k(K + 8 /* kind */).clone(), v_kind.clone())?;
V::dict(d23) });
            }
            if (rt::truthy(&v_index) && rt::truthy(&rt::method(&rt::g(n::G_BACK_REF), "match", &[v_line.clone()], &[])?) && rt::truthy(&self::_mentions(&[rt::index(&v_lines, &rt::sub(&v_index, &V::Int(1))?)?, v_named.clone()])?)) {
                return Ok({ let mut d24 = rt::Dict::default();
rt::dict_put(&mut d24, rt::k(K + 7 /* line */).clone(), v_line.clone())?;
rt::dict_put(&mut d24, rt::k(K + 8 /* kind */).clone(), v_kind.clone())?;
V::dict(d24) });
            }
        }
    }
    return Ok(V::None);
}
static SIG_the_line_that_gives: rt::Sig = rt::Sig { name: "the_line_that_gives", params: &["text", "lines"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_ASKS, V::tuple(vec![V::tuple(vec![rt::k(K + 9 /* time */).clone(), rt::pattern(rt::k(K + 10), &V::Int(2))?]), V::tuple(vec![rt::k(K + 11 /* day */).clone(), rt::pattern(rt::k(K + 12), &V::Int(2))?]), V::tuple(vec![rt::k(K + 13 /* when */).clone(), rt::pattern(rt::k(K + 14), &V::Int(2))?]), V::tuple(vec![rt::k(K + 15 /* make */).clone(), rt::pattern(rt::k(K + 16), &V::Int(2))?]), V::tuple(vec![rt::k(K + 17 /* price */).clone(), rt::pattern(rt::k(K + 18), &V::Int(2))?]), V::tuple(vec![rt::k(K + 19 /* duration */).clone(), rt::pattern(rt::k(K + 20 /* \\bhow\\s+long\\b */), &V::Int(2))?]), V::tuple(vec![rt::k(K + 21 /* size */).clone(), rt::pattern(rt::k(K + 22), &V::Int(2))?]), V::tuple(vec![rt::k(K + 23 /* age */).clone(), rt::pattern(rt::k(K + 24 /* \\bhow\\s+old\\b|\\b(?:what|which)\\s+age\\b */), &V::Int(2))?]), V::tuple(vec![rt::k(K + 25 /* colour */).clone(), rt::pattern(rt::k(K + 26), &V::Int(2))?]), V::tuple(vec![rt::k(K + 27 /* place */).clone(), rt::pattern(rt::k(K + 28 /* \\bwhere\\b|\\b(?:what|which)\\s+(?:place|town|city|airport)\\b */), &V::Int(2))?]), V::tuple(vec![rt::k(K + 29 /* name */).clone(), rt::pattern(rt::k(K + 30), &V::Int(2))?])]));
    rt::gset(n::G_GIVES, { let mut d25 = rt::Dict::default();
rt::dict_put(&mut d25, rt::k(K + 9 /* time */).clone(), rt::pattern(rt::k(K + 31), &V::Int(2))?)?;
rt::dict_put(&mut d25, rt::k(K + 11 /* day */).clone(), rt::pattern(rt::k(K + 32), &V::Int(2))?)?;
rt::dict_put(&mut d25, rt::k(K + 15 /* make */).clone(), rt::pattern(rt::k(K + 33), &V::Int(2))?)?;
rt::dict_put(&mut d25, rt::k(K + 17 /* price */).clone(), rt::pattern(rt::k(K + 34), &V::Int(2))?)?;
rt::dict_put(&mut d25, rt::k(K + 21 /* size */).clone(), rt::pattern(rt::k(K + 35), &V::Int(2))?)?;
rt::dict_put(&mut d25, rt::k(K + 23 /* age */).clone(), rt::pattern(rt::k(K + 36), &V::Int(2))?)?;
rt::dict_put(&mut d25, rt::k(K + 27 /* place */).clone(), rt::pattern(rt::k(K + 37), &V::Int(2))?)?;
rt::dict_put(&mut d25, rt::k(K + 13 /* when */).clone(), rt::pattern(rt::k(K + 38), &V::Int(2))?)?;
rt::dict_put(&mut d25, rt::k(K + 25 /* colour */).clone(), rt::pattern(rt::k(K + 39), &V::Int(2))?)?;
rt::dict_put(&mut d25, rt::k(K + 29 /* name */).clone(), rt::pattern(rt::k(K + 40), &V::Int(0))?)?;
V::dict(d25) });
    rt::gset(n::G_BACK_REF, rt::pattern(rt::k(K + 41), &V::Int(2))?);
    rt::gset(n::G_LEAD, rt::pattern(rt::k(K + 42), &V::Int(2))?);
    rt::gset(n::G_FRAME, rt::b(B::frozenset, &[rt::split(rt::k(K + 43))?], &[])?);
    rt::gset(n::G_A_RECALL_SAID, rt::pattern(rt::k(K + 44), &V::Int(2))?);
    rt::gset(n::G_A_QUESTION, rt::pattern(rt::k(K + 45), &V::Int(2))?);
    rt::gset(n::G_UNNAMED_KINDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 46 /* price colour size age make */))?], &[])?);
    rt::gset(n::G_AN_END, rt::pattern(rt::k(K + 47), &V::Int(2))?);
    rt::gset(n::G_A_START, rt::pattern(rt::k(K + 48), &V::Int(2))?);
    rt::gset(n::G__the_other_end, rt::def(&SIG__the_other_end, vec![], self::_the_other_end));
    rt::gset(n::G_ASKS_WHAT_TO_DO, rt::pattern(rt::k(K + 49), &V::Int(2))?);
    rt::gset(n::G__flat, rt::def(&SIG__flat, vec![], self::_flat));
    rt::gset(n::G__words, rt::def(&SIG__words, vec![V::Undef, V::Int(2)], self::_words));
    rt::gset(n::G__mentions, rt::def(&SIG__mentions, vec![], self::_mentions));
    rt::gset(n::G__their_lines, rt::def(&SIG__their_lines, vec![], self::_their_lines));
    rt::gset(n::G_the_kind_asked, rt::def(&SIG_the_kind_asked, vec![], self::the_kind_asked));
    rt::gset(n::G_the_line_that_gives, rt::def(&SIG_the_line_that_gives, vec![], self::the_line_that_gives));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
