//! Generated from `bot/memory/will_it_work.py` by tools/py2rs.py.
//!
//! A line that asks whether the advice will work is answered with what the advice achieves.
//!
//! "will that work" names nothing of its own. After a how-to it is not a new question and not small
//! talk: it is the one thing a person asks before they spend an hour on someone else's method. On
//! main it was answered with a stock nod to the method ("Done that way, it needs no one else: that is
//! the method I would use."), which says nothing about whether the method works:
//!
//!     how do i clean a burnt pan
//!       Put an inch of water and two tablespoons of bicarbonate of soda in it and simmer for ten ...
//!     will that work
//!       Done that way, it needs no one else: that is the method I would use.
//!
//! The card has already answered it, in its own words - "almost nothing needs scrubbing after that",
//! "the glass catches the rest in a day or two", "a post with height lets her do it properly" - so the
//! reply is that clause, with the yes the person asked for in front of it. Nothing is judged and
//! nothing is added: a card with no such clause passes, and the line is answered as it was.
//!
//! Narrow on purpose:
//!
//! * the line has to be *only* the check - "will that work", "does that help", "would that fix it" -
//!   with nothing of its own after it, because "will that work for a dark stain too" asks about a
//!   stain;
//! * the bot's last turn has to be a card it really said (`measure._the_card_said_last`, the same
//!   check the measure follow-up uses), so a chat line is never quoted back as an answer;
//! * the clause has to say the method *achieves* something, and a clause that says it achieves
//!   nothing ("rice does nothing except leave grit in the ports") is not that.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 400;
const K: u32 = 65851;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 32097;
    pub const G_measure: u32 = 32098;
    pub const G_WORK_CHECK: u32 = 32099;
    pub const G_ACHIEVES: u32 = 32100;
    pub const G_NOT_ACHIEVING: u32 = 32101;
    pub const G_JOINS_ON: u32 = 32102;
    pub const G_YES_IN_FRONT: u32 = 32103;
    pub const G_THE_MOST_QUOTED: u32 = 32104;
    pub const G_TRAILING_FILLER: u32 = 32105;
    pub const G_A_NEW_CLAUSE: u32 = 32106;
    pub const G_SENTENCE: u32 = 32107;
    pub const G_asks_if_it_will_work: u32 = 32108;
    pub const G__the_clauses: u32 = 32109;
    pub const G__without_filler: u32 = 32110;
    pub const G__what_it_achieves: u32 = 32111;
    pub const G_reply_for: u32 = 32112;
}


/// True when the line is nothing but a check that the advice works.
pub fn asks_if_it_will_work(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::method(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o1 = v_line.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?, "strip", &[rt::k(K + 2 /*  ?.!, */).clone()], &[])?;
    return Ok(V::Bool((rt::truthy(&v_text) && rt::truthy(&rt::method(&rt::g(n::G_WORK_CHECK), "match", &[v_text.clone()], &[])?))));
}
static SIG_asks_if_it_will_work: rt::Sig = rt::Sig { name: "asks_if_it_will_work", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The clauses of a sentence, in order: a card puts the method in one and its result in the
/// next ("then lift the burnt layer with a wooden spoon: almost nothing needs scrubbing").
pub fn _the_clauses(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_parts = V::Undef;
    v_parts = rt::b(B::re_split, &[rt::k(K + 3 /* [,;:]\\s+|\\s+-\\s+ */).clone(), rt::str(&v_sentence)], &[])?;
    return Ok(V::list({ let mut l2: Vec<V> = Vec::new();
    for x3 in rt::iter(&v_parts)? {
    let v_part = x3;
    if !rt::truthy(&rt::method(&v_part, "strip", &[rt::k(K + 4 /*  . */).clone()], &[])?) { continue; }
    l2.push(rt::method(&v_part, "strip", &[rt::k(K + 4 /*  . */).clone()], &[])?);
    }
l2 }));
}
static SIG__the_clauses: rt::Sig = rt::Sig { name: "_the_clauses", params: &["sentence"], positional: 1, vararg: false, kwarg: false };

/// The clause without the words that only join it to the rest of the card ("... help too").
pub fn _without_filler(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_filler = V::Undef;
    v_said = rt::method(&v_clause, "strip", &[rt::k(K + 4 /*  . */).clone()], &[])?;
    'l5: for x4 in rt::iter(&rt::g(n::G_TRAILING_FILLER))? {
        v_filler = x4;
        if rt::truthy(&rt::method(&rt::lower(&v_said)?, "endswith", &[rt::add(rt::k(K + 0 /*   */), &v_filler)?], &[])?) {
            v_said = rt::method(&rt::slice(&v_said, &V::None, &rt::sub(&rt::neg(&V::int(rt::len(&v_filler)?))?, &V::Int(1))?, &V::None)?, "rstrip", &[rt::k(K + 5 /*  ,. */).clone()], &[])?;
        }
    }
    return Ok(v_said.clone());
}
static SIG__without_filler: rt::Sig = rt::Sig { name: "_without_filler", params: &["clause"], positional: 1, vararg: false, kwarg: false };

/// The clause of the card that says what the method achieves, or "" when it says nothing.
pub fn _what_it_achieves(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_card = a[0].clone();
    let mut v_sentence = V::Undef;
    let mut v_clause = V::Undef;
    'l9: for x6 in rt::iter(&rt::b(B::reversed, &[V::list({ let mut l7: Vec<V> = Vec::new();
    for x8 in rt::iter(&rt::method(&rt::g(n::G_SENTENCE), "split", &[rt::str(&v_card)], &[])?)? {
    let v_part = x8;
    if !rt::truthy(&rt::strip(&v_part)?) { continue; }
    l7.push(rt::strip(&v_part)?);
    }
l7 })], &[])?)? {
        v_sentence = x6;
        if (!rt::truthy(&rt::method(&rt::g(n::G_ACHIEVES), "search", &[v_sentence.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NOT_ACHIEVING), "search", &[v_sentence.clone()], &[])?)) {
            continue 'l9;
        }
        'l11: for x10 in rt::iter(&self::_the_clauses(&[v_sentence.clone()])?)? {
            v_clause = x10;
            if (!rt::truthy(&rt::method(&rt::g(n::G_ACHIEVES), "search", &[v_clause.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NOT_ACHIEVING), "search", &[v_clause.clone()], &[])?)) {
                continue 'l11;
            }
            if rt::contains(&rt::g(n::G_JOINS_ON), &rt::method(&rt::lower(&rt::index(&{ let o12 = rt::b(B::re_split, &[rt::k(K + 6 /* \\s+ */).clone(), v_clause.clone()], &[])?; if rt::truthy(&o12) { o12 } else { V::list(vec![rt::k(K + 1 /*  */).clone()]) } }, &V::Int(0))?)?, "strip", &[rt::k(K + 7 /* ,.;: */).clone()], &[])?)? {
                continue 'l11;
            }
            v_clause = self::_without_filler(&[v_clause.clone()])?;
            if { let c13_0 = V::Int(4); let c13_1 = V::int(rt::len(&rt::split(&v_clause)?)?); rt::le(&c13_0, &c13_1)? && { let c13_2 = rt::g(n::G_THE_MOST_QUOTED); rt::le(&c13_1, &c13_2)? } } {
                return Ok(v_clause.clone());
            }
        }
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__what_it_achieves: rt::Sig = rt::Sig { name: "_what_it_achieves", params: &["card"], positional: 1, vararg: false, kwarg: false };

/// The yes with the card's own account of why, or None.
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_card = V::Undef;
    let mut v_said = V::Undef;
    let mut v_at = V::Undef;
    if !rt::truthy(&self::asks_if_it_will_work(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    v_card = crate::memory::measure::_the_card_said_last(&[v_memory.clone()])?;
    if !rt::truthy(&v_card) {
        return Ok(V::None);
    }
    v_said = self::_what_it_achieves(&[v_card.clone()])?;
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::lower(&rt::method(&rt::str(&v_said), "lstrip", &[], &[])?)?, "startswith", &[rt::k(K + 8).clone()], &[])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::slice(&v_said, &V::None, &V::Int(1), &V::None)?, "isupper", &[], &[])?) && (rt::truthy(&rt::method(&rt::slice(&v_said, &V::Int(1), &V::Int(2), &V::None)?, "islower", &[], &[])?) || (rt::eq_str(&rt::slice(&v_said, &V::Int(1), &V::Int(2), &V::None)?, " ") && rt::truthy(&rt::method(&rt::slice(&v_said, &V::Int(2), &V::Int(3), &V::None)?, "islower", &[], &[])?)))) {
        v_said = rt::add(&rt::lower(&rt::index(&v_said, &V::Int(0))?)?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?;
    }
    v_said = rt::method(&v_said, "rstrip", &[rt::k(K + 4 /*  . */).clone()], &[])?;
    v_at = rt::rem(&rt::b(B::sum, &[rt::generator({ let mut l14: Vec<V> = Vec::new();
    for x15 in rt::iter(&rt::str(&{ let o16 = v_text.clone(); if rt::truthy(&o16) { o16 } else { rt::k(K + 1 /*  */).clone() } }))? {
    let v_letter = x15;
    l14.push(rt::b(B::ord, &[v_letter.clone()], &[])?);
    }
l14 })], &[])?, &V::int(rt::len(&rt::g(n::G_YES_IN_FRONT))?))?;
    return Ok(rt::rem(rt::k(K + 9 /* %s — %s. */), &V::tuple(vec![rt::index(&rt::g(n::G_YES_IN_FRONT), &v_at)?, v_said.clone()]))?);
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_measure, rt::import_from(crate::memory::ID, "measure")?);
    rt::gset(n::G_WORK_CHECK, rt::pattern(rt::k(K + 10), &V::Int(2))?);
    rt::gset(n::G_ACHIEVES, rt::pattern(rt::k(K + 11), &V::Int(2))?);
    rt::gset(n::G_NOT_ACHIEVING, rt::pattern(rt::k(K + 12), &V::Int(2))?);
    rt::gset(n::G_JOINS_ON, rt::b(B::frozenset, &[rt::k(K + 13).clone()], &[])?);
    rt::gset(n::G_YES_IN_FRONT, rt::k(K + 14).clone());
    rt::gset(n::G_THE_MOST_QUOTED, V::Int(11));
    rt::gset(n::G_TRAILING_FILLER, rt::k(K + 15).clone());
    rt::gset(n::G_A_NEW_CLAUSE, rt::b(B::frozenset, &[rt::split(rt::k(K + 16))?], &[])?);
    rt::gset(n::G_SENTENCE, rt::pattern(rt::k(K + 17 /* (?<=[.!?])\\s+ */), &V::Int(0))?);
    rt::gset(n::G_asks_if_it_will_work, rt::def(&SIG_asks_if_it_will_work, vec![], self::asks_if_it_will_work));
    rt::gset(n::G__the_clauses, rt::def(&SIG__the_clauses, vec![], self::_the_clauses));
    rt::gset(n::G__without_filler, rt::def(&SIG__without_filler, vec![], self::_without_filler));
    rt::gset(n::G__what_it_achieves, rt::def(&SIG__what_it_achieves, vec![], self::_what_it_achieves));
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![], self::reply_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
