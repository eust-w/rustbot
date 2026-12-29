//! Generated from `bot/memory/asked_about.py` by tools/py2rs.py.
//!
//! The answer this chat already gave, when a later line names the thing it was about.
//!
//!     i havent slept much          -> Nights like that wear you down ...
//!     i keep waking at 3           -> Waking in the night is normal - sleep runs in cycles ...
//!     my head is full              -> The fix is what you do in those minutes ...
//!     and how do i get some sleep  -> I'm not sure about that one, sorry - I'd rather not guess.
//!
//! The chat had the sleep answer three turns up and then said it did not know enough. Nothing read
//! the line: every reader that hands an earlier answer back is reached only when a module *serves*
//! that answer again, and on this line nothing does - the composer has no card for "some sleep", so
//! the search hedge is the only candidate left, and it is the one answer that cannot help when the
//! chat itself holds the answer.
//!
//! `topics.answer_about` already finds that card: it scores the line's own words against every
//! `answers` turn in the last six and returns the one they belong to. Nothing asked it on this path.
//! So this is the asking, and the reply is the sentence of that card which carries the words the
//! line asked with, said as the return it is - "Back to sleep: ...".
//!
//! Narrow on purpose:
//!
//! * it is only ever read in place of a hedge (`bot/modules/greeting.py`), so a line with an answer
//!   of its own keeps it. That is the same gate the answer-on-screen reader uses;
//! * the line has to name a thing, a content word the card also names, so a bare "and what should i
//!   do" - which belongs to every answer that gives a step - is left to the readers that own it;
//! * the sentence said back may not be one the bot has just said, so this cannot be a repeat dressed
//!   as a return, and the whole card is never handed over: it is the part that answers the line.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 294;
const K: u32 = 55916;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 24265;
    pub const G_topics: u32 = 24266;
    pub const G_SENTENCE: u32 = 24267;
    pub const G_RETURN: u32 = 24268;
    pub const G_RETURN_UNNAMED: u32 = 24269;
    pub const G_SHORT: u32 = 24270;
    pub const G_MOST: u32 = 24271;
    pub const G__sentences: u32 = 24272;
    pub const G__NOT_A_THING: u32 = 24273;
    pub const G__the_words_asked: u32 = 24274;
    pub const G__A_CONTINUATION: u32 = 24275;
    pub const G__the_part_that_answers: u32 = 24276;
    pub const G_the_answer_this_chat_gave: u32 = 24277;
}


pub fn _sentences(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    return Ok(V::list({ let mut l1: Vec<V> = Vec::new();
    for x2 in rt::iter(&rt::method(&rt::g(n::G_SENTENCE), "split", &[rt::strip(&rt::str(&{ let o3 = v_answer.clone(); if rt::truthy(&o3) { o3 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?)? {
    let v_one = x2;
    if !rt::truthy(&rt::strip(&v_one)?) { continue; }
    l1.push(rt::strip(&v_one)?);
    }
l1 }));
}
static SIG__sentences: rt::Sig = rt::Sig { name: "_sentences", params: &["answer"], positional: 1, vararg: false, kwarg: false };

/// The content words of the line, without the asking: "how do i get some sleep" -> sleep.
pub fn _the_words_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_word = V::Undef;
    v_out = V::list(vec![]);
    'l5: for x4 in rt::iter(&crate::memory::topics::keywords(&[v_text.clone()])?)? {
        v_word = x4;
        if (rt::contains(&rt::g(crate::memory::topics::n::G_ASK_ONLY), &v_word)? || rt::contains(&rt::g(n::G__NOT_A_THING), &v_word)? || rt::contains(&v_out, &v_word)?) {
            continue 'l5;
        }
        let _ = rt::method(&v_out, "append", &[v_word.clone()], &[])?;
    }
    return Ok(v_out.clone());
}
static SIG__the_words_asked: rt::Sig = rt::Sig { name: "_the_words_asked", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The sentence of the card that carries the words the line asked with, and its neighbour.
pub fn _the_part_that_answers(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_wanted = a[1].clone();
    let mut v_said_before = a[2].clone();
    let mut v_parts = V::Undef;
    let mut v_scored = V::Undef;
    let mut v_index = V::Undef;
    let mut v_part = V::Undef;
    let mut v_here = V::Undef;
    let mut v_score = V::Undef;
    let mut v_stands = V::Undef;
    let mut v_best = V::Undef;
    let mut v_out = V::Undef;
    let mut v_flat_before = V::Undef;
    v_parts = self::_sentences(&[v_answer.clone()])?;
    if !rt::truthy(&v_parts) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_scored = V::list(vec![]);
    'l7: for x6 in rt::iter(&rt::b(B::enumerate, &[v_parts.clone()], &[])?)? {
        let w8 = x6;
        let u8 = rt::unpack(&w8, 2)?;
        v_index = u8[0].clone();
        v_part = u8[1].clone();
        v_here = V::set({ let mut t9 = rt::Set::default();
        for x10 in rt::iter(&crate::memory::topics::keywords(&[v_part.clone()])?)? {
        let v_word = x10;
        let y9 = crate::memory::topics::stem(&[v_word.clone()])?;
        rt::set_put(&mut t9, y9)?;
        }
t9 });
        v_score = V::int(rt::len(&rt::bit_and(&v_here, &rt::b(B::set, &[v_wanted.clone()], &[])?)?)?);
        v_stands = if rt::truthy(&rt::method(&rt::g(n::G__A_CONTINUATION), "match", &[v_part.clone()], &[])?) { V::Int(0) } else { V::Int(1) };
        let _ = rt::method(&v_scored, "append", &[V::tuple(vec![v_score.clone(), v_stands.clone(), v_index.clone()])], &[])?;
    }
    let _ = rt::method(&v_scored, "sort", &[], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["triple"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_triple = a[0].clone();
    Ok(V::tuple(vec![rt::neg(&rt::index(&v_triple, &V::Int(0))?)?, rt::neg(&rt::index(&v_triple, &V::Int(1))?)?, rt::index(&v_triple, &V::Int(2))?]))
}) })])?;
    v_best = rt::index(&v_scored, &V::Int(0))?;
    if (rt::truthy(&rt::index(&v_best, &V::Int(0))?) && rt::truthy(&rt::index(&v_best, &V::Int(1))?)) {
        v_index = rt::index(&v_best, &V::Int(2))?;
    } else {
        if rt::truthy(&rt::index(&v_best, &V::Int(0))?) {
            v_index = 'n11: {             for x12 in rt::iter(&rt::b(B::enumerate, &[v_parts.clone()], &[])?)? {
            let u13 = rt::unpack(&x12, 2)?;
            let v_i = u13[0].clone();
            let v_part = u13[1].clone();
            if !!rt::truthy(&rt::method(&rt::g(n::G__A_CONTINUATION), "match", &[v_part.clone()], &[])?) { continue; }
            break 'n11 v_i.clone();
            }
rt::index(&v_best, &V::Int(2))? };
        } else {
            return Ok(rt::k(K + 0 /*  */).clone());
        }
    }
    v_out = rt::index(&v_parts, &v_index)?;
    if (rt::lt(&V::int(rt::len(&rt::split(&v_out)?)?), &rt::g(n::G_SHORT))? && rt::lt(&rt::add(&v_index, &V::Int(1))?, &V::int(rt::len(&v_parts)?))?) {
        v_out = rt::add(&rt::add(&v_out, rt::k(K + 1 /*   */))?, &rt::index(&v_parts, &rt::add(&v_index, &V::Int(1))?)?)?;
    }
    if rt::gt(&V::int(rt::len(&rt::split(&v_out)?)?), &rt::g(n::G_MOST))? {
        v_out = rt::add(&rt::method(&rt::method(rt::k(K + 1 /*   */), "join", &[rt::slice(&rt::split(&v_out)?, &V::None, &rt::g(n::G_MOST), &V::None)?], &[])?, "rstrip", &[rt::k(K + 2 /*  ,;: */).clone()], &[])?, rt::k(K + 3 /* . */))?;
    }
    v_flat_before = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o14 = v_said_before.clone(); if rt::truthy(&o14) { o14 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if (rt::truthy(&v_flat_before) && rt::contains(&v_flat_before, &rt::slice(&rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&v_out)?)?], &[])?, &V::None, &V::Int(60), &V::None)?)?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(v_out.clone());
}
static SIG__the_part_that_answers: rt::Sig = rt::Sig { name: "_the_part_that_answers", params: &["answer", "wanted", "said_before"], positional: 3, vararg: false, kwarg: false };

/// The earlier answer of this chat about the thing the line names, as the return it is.
pub fn the_answer_this_chat_gave(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_wanted = V::Undef;
    let mut v_answer = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_said_before = V::Undef;
    let mut v_part = V::Undef;
    let mut v_said = V::Undef;
    let mut v_just_said = V::Undef;
    let mut v_frame = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    v_wanted = self::_the_words_asked(&[v_text.clone()])?;
    if !rt::truthy(&v_wanted) {
        return Ok(V::None);
    }
    v_answer = crate::memory::topics::answer_about(&[v_text.clone(), v_memory.clone()])?;
    if !rt::truthy(&v_answer) {
        return Ok(V::None);
    }
    v_turns = V::list({ let mut l15: Vec<V> = Vec::new();
    for x16 in rt::iter(&{ let o17 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o17) { o17 } else { V::list(vec![]) } })? {
    let v_turn = x16;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l15.push(v_turn.clone());
    }
l15 });
    v_said_before = if rt::truthy(&v_turns) { rt::str(&{ let o18 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 5 /* bot */))?; if rt::truthy(&o18) { o18 } else { rt::k(K + 0 /*  */).clone() } }) } else { rt::k(K + 0 /*  */).clone() };
    v_part = self::_the_part_that_answers(&[v_answer.clone(), v_wanted.clone(), v_said_before.clone()])?;
    if !rt::truthy(&v_part) {
        return Ok(V::None);
    }
    v_said = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&v_part)?)?], &[])?;
    v_just_said = if rt::truthy(&v_turns) { rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o19 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 5 /* bot */))?; if rt::truthy(&o19) { o19 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])? } else { rt::k(K + 0 /*  */).clone() };
    if (rt::truthy(&rt::slice(&v_said, &V::None, &V::Int(60), &V::None)?) && rt::contains(&v_just_said, &rt::slice(&v_said, &V::None, &V::Int(60), &V::None)?)?) {
        return Ok(V::None);
    }
    v_frame = if rt::eq(&V::int(rt::len(&v_wanted)?), &V::Int(1)) { rt::index(&rt::g(n::G_RETURN), &rt::rem(&V::int(rt::len(&v_turns)?), &V::int(rt::len(&rt::g(n::G_RETURN))?))?)? } else { rt::index(&rt::g(n::G_RETURN_UNNAMED), &rt::rem(&V::int(rt::len(&v_turns)?), &V::int(rt::len(&rt::g(n::G_RETURN_UNNAMED))?))?)? };
    return Ok(rt::method(&v_frame, "format", &[], &[("thing", rt::index(&v_wanted, &V::Int(0))?), ("reply", v_part.clone())])?);
}
static SIG_the_answer_this_chat_gave: rt::Sig = rt::Sig { name: "the_answer_this_chat_gave", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_topics, rt::import_from(crate::memory::ID, "topics")?);
    rt::gset(n::G_SENTENCE, rt::pattern(rt::k(K + 6 /* (?<=[.!?])\\s+ */), &V::Int(0))?);
    rt::gset(n::G_RETURN, rt::k(K + 7).clone());
    rt::gset(n::G_RETURN_UNNAMED, rt::k(K + 8).clone());
    rt::gset(n::G_SHORT, V::Int(5));
    rt::gset(n::G_MOST, V::Int(45));
    rt::gset(n::G__sentences, rt::def(&SIG__sentences, vec![], self::_sentences));
    rt::gset(n::G__NOT_A_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 9))?], &[])?);
    rt::gset(n::G__the_words_asked, rt::def(&SIG__the_words_asked, vec![], self::_the_words_asked));
    rt::gset(n::G__A_CONTINUATION, rt::pattern(rt::k(K + 10), &V::Int(2))?);
    rt::gset(n::G__the_part_that_answers, rt::def(&SIG__the_part_that_answers, vec![], self::_the_part_that_answers));
    rt::gset(n::G_the_answer_this_chat_gave, rt::def(&SIG_the_answer_this_chat_gave, vec![], self::the_answer_this_chat_gave));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
