//! Generated from `bot/memory/whereabout.py` by tools/py2rs.py.
//!
//! A place said on its own is the question just asked, in that place.
//!
//!     any ideas for a cheap day out with kids
//!       -> Free ones that work: a walk with a purpose (a park, a canal, the woods) ...
//!     near leeds
//!       -> I'm listening - say more if it helps.                              (main)
//!
//! "near leeds" is not news about the person, and it is not a question of its own. It is the question
//! they asked a turn ago with a place put on it, and the knowledge base answers that question: "Day
//! trips from Leeds: York (25 minutes by train), the Yorkshire Dales (an hour by car), Harrogate for
//! a spa afternoon". Main had nothing to do with the place, so it handed the line to the filler that
//! asks for more, which is the one thing a place is not.
//!
//! So this reads the place out of the line, puts the question back with the place in it, and hands
//! that back as the line to answer. It decides nothing about the reply: the caller answers the
//! question it returns the way it answers any other question, and drops it when the answer it gets is
//! the hedge or the answer already on screen. That last part is what keeps a place said after a
//! question no place can narrow ("im knackered" then "near leeds") from being answered as if it were
//! the question.
//!
//! A place is not only a name. "somewhere warm and cheap" after "i need a holiday" is the same
//! shape said as a wish: it is the question with what they want put on it, and the knowledge base
//! answers the two together ("The cheapest sun is the Algarve or the Costa Blanca outside July and
//! August"). Main answered the wish with "Thanks for telling me - I'm here if you want to dig into
//! any of that."
//!
//! The rule is narrow on purpose:
//! * the line has to be a place and nothing else - "near leeds", "somewhere near leeds", "in
//!   birmingham", "round here" - so "its near leeds and the traffic was awful" stays a line of its
//!   own, and a bare "leeds" is left alone because a town on its own is as likely to be a plan as a
//!   place to go;
//! * the place has to be a place, so "in june", "in the morning", "near the oven" and "in bed" are
//!   not read as one;
//! * there has to be a question in the turn just finished, and one a place narrows ("where", "any
//!   ideas", "what should i do", "can you recommend"), so a place said after a statement is left
//!   alone;
//! * the place must be one the answer on screen does not already say, so an answer that named Leeds
//!   is not the whole question asked again.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 398;
const K: u32 = 65827;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 32081;
    pub const G_PLACE_LINE: u32 = 32082;
    pub const G_QUALIFIED_LINE: u32 = 32083;
    pub const G_NOT_A_PLACE: u32 = 32084;
    pub const G_ASKS_FOR_A_PLACE: u32 = 32085;
    pub const G_the_place: u32 = 32086;
    pub const G_the_question_with_the_place: u32 = 32087;
}


/// The place a line that is only a place says, or "" for any other line.
pub fn the_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_match = V::Undef;
    let mut v_place = V::Undef;
    let mut v_first = V::Undef;
    v_text = rt::lower(&rt::method(&rt::strip(&{ let o1 = v_line.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } })?, "strip", &[rt::k(K + 1 /*  .!, */).clone()], &[])?)?;
    if (!rt::truthy(&v_text) || rt::gt(&V::int(rt::len(&rt::split(&v_text)?)?), &V::Int(5))?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_match = rt::method(&rt::g(n::G_PLACE_LINE), "match", &[v_text.clone()], &[])?;
    if !rt::truthy(&v_match) {
        v_match = rt::method(&rt::g(n::G_QUALIFIED_LINE), "match", &[v_text.clone()], &[])?;
        if !rt::truthy(&v_match) {
            return Ok(rt::k(K + 0 /*  */).clone());
        }
    }
    v_place = rt::method(&rt::method(&v_match, "group", &[rt::k(K + 2 /* place */).clone()], &[])?, "strip", &[rt::k(K + 3 /*  . */).clone()], &[])?;
    if !rt::truthy(&v_place) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_first = rt::index(&rt::split(&v_place)?, &V::Int(0))?;
    if (rt::contains(&rt::g(n::G_NOT_A_PLACE), &v_first)? || rt::contains(&rt::g(n::G_NOT_A_PLACE), &v_place)?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::contains(rt::k(K + 4), &v_first)? {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if (rt::truthy(&rt::method(&v_place, "startswith", &[rt::k(K + 5 /* the  */).clone()], &[])?) && rt::contains(&rt::g(n::G_NOT_A_PLACE), &rt::slice(&v_place, &V::Int(4), &V::None, &V::None)?)?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(v_place.clone());
}
static SIG_the_place: rt::Sig = rt::Sig { name: "the_place", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The question this line puts a place on, with the place in it; or "".
///
/// The question is looked for in the three turns before this one, not only the last, because a
/// place is often said after something else about the answer: "any ideas for a cheap day out with
/// kids" then "its raining" then "near leeds" is still the day-out question with a place on it,
/// and the answer the bot gave to the rain ("I'm listening - say more if it helps") is the one
/// thing a place is not.
pub fn the_question_with_the_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_place = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_said = V::Undef;
    v_place = self::the_place(&[v_text.clone()])?;
    if !rt::truthy(&v_place) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 6 /* turns */))? } else { V::None };
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    'l3: for x2 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_turns, &V::Int(-3), &V::None, &V::None)?], &[])?)? {
        v_turn = x2;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l3;
        }
        v_asked = rt::strip(&rt::str(&{ let o4 = rt::get(&v_turn, rt::k(K + 7 /* user */))?; if rt::truthy(&o4) { o4 } else { rt::k(K + 0 /*  */).clone() } }))?;
        if (!rt::truthy(&v_asked) || !rt::truthy(&rt::method(&rt::g(n::G_ASKS_FOR_A_PLACE), "search", &[v_asked.clone()], &[])?)) {
            continue 'l3;
        }
        v_said = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 8 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o5 = rt::get(&v_turn, rt::k(K + 9 /* bot */))?; if rt::truthy(&o5) { o5 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?], &[])?;
        if rt::contains(&v_said, &rt::index(&rt::split(&v_place)?, &V::Int(0))?)? {
            return Ok(rt::k(K + 0 /*  */).clone());
        }
        return Ok(rt::add(&rt::add(&rt::method(&v_asked, "rstrip", &[rt::k(K + 10 /*  ?. */).clone()], &[])?, rt::k(K + 11 /*   */))?, &rt::method(&rt::strip(&{ let o6 = v_text.clone(); if rt::truthy(&o6) { o6 } else { rt::k(K + 0 /*  */).clone() } })?, "strip", &[rt::k(K + 12 /*  .! */).clone()], &[])?)?);
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG_the_question_with_the_place: rt::Sig = rt::Sig { name: "the_question_with_the_place", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_PLACE_LINE, rt::pattern(rt::k(K + 13), &V::Int(2))?);
    rt::gset(n::G_QUALIFIED_LINE, rt::pattern(rt::k(K + 14), &V::Int(2))?);
    rt::gset(n::G_NOT_A_PLACE, rt::b(B::frozenset, &[rt::split(rt::k(K + 15))?], &[])?);
    rt::gset(n::G_ASKS_FOR_A_PLACE, rt::pattern(rt::k(K + 16), &V::Int(2))?);
    rt::gset(n::G_the_place, rt::def(&SIG_the_place, vec![], self::the_place));
    rt::gset(n::G_the_question_with_the_place, rt::def(&SIG_the_question_with_the_place, vec![], self::the_question_with_the_place));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
