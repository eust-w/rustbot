//! Generated from `bot/memory/plan.py` by tools/py2rs.py.
//!
//! The order in an answer, kept in the chat, so "what next" moves on instead of starting again.
//!
//! An answer that gives a sequence ("turn the water off at the isolating valve, take the handle off,
//! and take the old part to a hardware shop") has an order in it, and a person working through it says
//! "what next" when they have done one step. The chat had no memory of the order, so on main the tap
//! chat went:
//!
//!     my bathroom tap drips
//!     what next   -> Start with this: Turn the water off at the isolating valve under the sink, take
//!                    the handle off, and take the old part to a hardware shop to match it.
//!     and then    -> That's as far as I can take it. Say the word and we will go back over a piece.
//!     what next   -> From just now: Turn the water off at the isolating valve under the sink...
//!
//! The first step again, then a goodbye closing a job the person is halfway through, then the whole
//! card back. Two things are the store's: the step handed over is never remembered, so there is no
//! next one to give; and no module knows the answer has an order at all, so the nudge module decides
//! it has run out. This module keeps the steps of the answer in hand and the step the chat has
//! reached, and answers the bare asks that want the following one.
//!
//! What it does not do: write a step of its own. Every line here is a step the answer already gave, in
//! the answer's own words, in the answer's own order. The reading is `repeat._the_steps`, the same one
//! the "what else" readers use, so a sentence this module hands over is a sentence another reader in
//! the package would have called a step too.
//!
//! The cursor is kept under `memory["steps"]` - the key the conversation lane's doc lists - as the
//! answer it belongs to and how many of its steps have been handed over. It is not `memory["plan"]`
//! because the person's own plan is `user["plan"]`, and one name for two things is how a store starts
//! answering about the wrong one. It starts again when the
//! answer changes, because a step count from the last answer is about a different job.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 353;
const K: u32 = 60180;

/// Where this module keeps its names.
pub mod n {
    pub const G_copy: u32 = 27523;
    pub const G_re: u32 = 27524;
    pub const G_pick: u32 = 27525;
    pub const G_repeat: u32 = 27526;
    pub const G_CARRY_ON: u32 = 27527;
    pub const G_FIRST_LEADS: u32 = 27528;
    pub const G_AMOUNTS_LEADS: u32 = 27529;
    pub const G__OPENS_ON_THE_INSTRUCTION: u32 = 27530;
    pub const G__COUNTS: u32 = 27531;
    pub const G_LEADS: u32 = 27532;
    pub const G_DONE: u32 = 27533;
    pub const G_FINISHED: u32 = 27534;
    pub const G_NOT_A_JOB: u32 = 27535;
    pub const G_WHILE_IT_LASTS: u32 = 27536;
    pub const G__NOT_THE_THING: u32 = 27537;
    pub const G__HAD_A_GO: u32 = 27538;
    pub const G__the_thing_named: u32 = 27539;
    pub const G__tried: u32 = 27540;
    pub const G_the_last_answer: u32 = 27541;
    pub const G_the_answer_in_hand: u32 = 27542;
    pub const G__module_of_last: u32 = 27543;
    pub const G__last_user: u32 = 27544;
    pub const G__a_cut_at_a_colon: u32 = 27545;
    pub const G_steps_of: u32 = 27546;
    pub const G_AMOUNTS: u32 = 27547;
    pub const G__the_amounts_first: u32 = 27548;
    pub const G__words: u32 = 27549;
    pub const G__stems: u32 = 27550;
    pub const G__the_same_job: u32 = 27551;
    pub const G__the_same_topic: u32 = 27552;
    pub const G__said_in: u32 = 27553;
    pub const G__our_own_line: u32 = 27554;
    pub const G__plan_for: u32 = 27555;
    pub const G_carry_on: u32 = 27556;
    pub const G__record: u32 = 27557;
}


/// The words in a line that name a thing to be done, without the grammar around them.
pub fn _the_thing_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::set({ let mut t1 = rt::Set::default();
    for x2 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o3 = v_text.clone(); if rt::truthy(&o3) { o3 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)? {
    let v_word = x2;
    if !(rt::gt(&V::int(rt::len(&v_word)?), &V::Int(3))? && !rt::contains(&rt::g(n::G__NOT_THE_THING), &v_word)?) { continue; }
    let y1 = v_word.clone();
    rt::set_put(&mut t1, y1)?;
    }
t1 }));
}
static SIG__the_thing_named: rt::Sig = rt::Sig { name: "_the_thing_named", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when a line just before this one reports having done this very thing already.
///
/// `repeat._they_say_they_tried` reads the same reports but counts any two shared words, and "the"
/// and "off" are two: "ive already turned the water off" made it skip "take the handle off" as
/// done. Here only the words that name the thing count, so a step is skipped when the person named
/// it and not when the two sentences share their grammar.
pub fn _tried(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_step = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_mine = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    v_mine = self::_the_thing_named(&[v_step.clone()])?;
    if !rt::truthy(&v_mine) {
        return Ok(V::Bool(false));
    }
    'l6: for x4 in rt::iter(&rt::slice(&{ let o5 = rt::get(&v_memory, rt::k(K + 2 /* turns */))?; if rt::truthy(&o5) { o5 } else { V::list(vec![]) } }, &V::Int(-3), &V::None, &V::None)?)? {
        v_turn = x4;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l6;
        }
        v_line = rt::str(&{ let o7 = rt::get(&v_turn, rt::k(K + 3 /* user */))?; if rt::truthy(&o7) { o7 } else { rt::k(K + 1 /*  */).clone() } });
        if !rt::truthy(&rt::method(&rt::g(n::G__HAD_A_GO), "search", &[v_line.clone()], &[])?) {
            continue 'l6;
        }
        if rt::meets(&v_mine, &self::_the_thing_named(&[v_line.clone()])?)? {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__tried: rt::Sig = rt::Sig { name: "_tried", params: &["step", "memory"], positional: 2, vararg: false, kwarg: false };

/// The bot's last line in this chat, or "" when there is none.
pub fn the_last_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turn = V::Undef;
    'l12: for x8 in rt::iter(&rt::b(B::reversed, &[{ let o9 = rt::get(&{ let o11 = v_memory.clone(); if rt::truthy(&o11) { o11 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* turns */))?; if rt::truthy(&o9) { o9 } else { V::list(vec![]) } }], &[])?)? {
        v_turn = x8;
        if (rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::get(&v_turn, rt::k(K + 4 /* bot */))?)) {
            return Ok(rt::str(&rt::index(&v_turn, rt::k(K + 4 /* bot */))?));
        }
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG_the_last_answer: rt::Sig = rt::Sig { name: "the_last_answer", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The whole answer the last line was a step of, or "" when the last line is not one of its
/// steps.
///
/// A step handed over is one sentence of the answer ("Start with this: Turn the water off at the
/// isolating valve under the sink. There are three steps in all."), so a module that reads the
/// bot's last line to find what the answer says next sees an answer with nothing after it:
/// "ive already turned the water off" after that line found no step left and asked how it went,
/// where the answer still had two more. The plan keeps the whole answer, so this hands it back
/// and the readers of the last answer (bot/memory/already.py) read the answer, not one step of it.
pub fn the_answer_in_hand(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_plan = V::Undef;
    let mut v_answer = V::Undef;
    let mut v_last = V::Undef;
    v_plan = if rt::isa(&v_memory, &[B::dict]) { rt::get(&{ let o14 = v_memory.clone(); if rt::truthy(&o14) { o14 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* steps */))? } else { V::None };
    if !rt::isa(&v_plan, &[B::dict]) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_answer = rt::strip(&rt::str(&{ let o15 = rt::get(&v_plan, rt::k(K + 6 /* answer */))?; if rt::truthy(&o15) { o15 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if !rt::truthy(&v_answer) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_last = rt::strip(&rt::method(rt::k(K + 7 /*   */), "join", &[rt::split(&self::the_last_answer(&[v_memory.clone()])?)?], &[])?)?;
    if !rt::truthy(&v_last) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if rt::eq(&v_last, &rt::strip(&rt::method(rt::k(K + 7 /*   */), "join", &[rt::split(&rt::str(&{ let o16 = rt::get(&v_plan, rt::k(K + 8 /* said */))?; if rt::truthy(&o16) { o16 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)?) {
        return Ok(v_answer.clone());
    }
    return Ok(if rt::truthy(&self::_our_own_line(&[v_last.clone(), v_plan.clone()])?) { v_answer.clone() } else { rt::k(K + 1 /*  */).clone() });
}
static SIG_the_answer_in_hand: rt::Sig = rt::Sig { name: "the_answer_in_hand", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The module that answered the last line, or "" when the chat has not recorded one.
pub fn _module_of_last(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turn = V::Undef;
    'l21: for x17 in rt::iter(&rt::b(B::reversed, &[{ let o18 = rt::get(&{ let o20 = v_memory.clone(); if rt::truthy(&o20) { o20 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* turns */))?; if rt::truthy(&o18) { o18 } else { V::list(vec![]) } }], &[])?)? {
        v_turn = x17;
        if (rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::get(&v_turn, rt::k(K + 4 /* bot */))?)) {
            return Ok(rt::str(&{ let o22 = rt::get(&v_turn, rt::k(K + 9 /* module */))?; if rt::truthy(&o22) { o22 } else { rt::k(K + 1 /*  */).clone() } }));
        }
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__module_of_last: rt::Sig = rt::Sig { name: "_module_of_last", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The person's last line in this chat, or "" when there is none.
pub fn _last_user(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turn = V::Undef;
    'l27: for x23 in rt::iter(&rt::b(B::reversed, &[{ let o24 = rt::get(&{ let o26 = v_memory.clone(); if rt::truthy(&o26) { o26 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* turns */))?; if rt::truthy(&o24) { o24 } else { V::list(vec![]) } }], &[])?)? {
        v_turn = x23;
        if (rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::get(&v_turn, rt::k(K + 3 /* user */))?)) {
            return Ok(rt::str(&rt::index(&v_turn, rt::k(K + 3 /* user */))?));
        }
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__last_user: rt::Sig = rt::Sig { name: "_last_user", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// A step cut off at a colon with a fragment after it is the step above the colon.
///
/// "Cut the distance and the speed for a week or two: most running knee" is how the shared reader
/// splits "Cut the distance and the speed for a week or two: most running knee pain settles in a
/// few weeks." - the sentence after the colon is the reason, and its subject was taken for the
/// next instruction. What is above the colon is a step of its own and a friend hands that over;
/// what is below it is half a sentence.
pub fn _a_cut_at_a_colon(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_step = a[0].clone();
    let mut v_head = V::Undef;
    let mut v_sep = V::Undef;
    let mut v_tail = V::Undef;
    let w28 = rt::method(&v_step, "partition", &[rt::k(K + 10 /* :  */).clone()], &[])?;
    let u28 = rt::unpack(&w28, 3)?;
    v_head = u28[0].clone();
    v_sep = u28[1].clone();
    v_tail = u28[2].clone();
    if (rt::truthy(&v_sep) && rt::lt(&V::int(rt::len(&rt::split(&v_tail)?)?), &V::Int(5))?) {
        return Ok(rt::strip(&v_head)?);
    }
    return Ok(v_step.clone());
}
static SIG__a_cut_at_a_colon: rt::Sig = rt::Sig { name: "_a_cut_at_a_colon", params: &["step"], positional: 1, vararg: false, kwarg: false };

/// The instructions in an answer, in the order it gives them, and only when there are two.
///
/// One instruction is not a sequence: "put a hot water bottle on it" has nothing after it, and a
/// "what next" after that answer wants more of the thinking, not a second step that is not there.
/// Returning [] leaves those turns to the readers that already answer them.
pub fn steps_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_steps = V::Undef;
    v_steps = V::list({ let mut l29: Vec<V> = Vec::new();
    for x30 in { let mut l31: Vec<V> = Vec::new();
    for x32 in rt::iter(&crate::memory::repeat::_the_steps(&[v_answer.clone()])?)? {
    let v_step = x32;
    l31.push(self::_a_cut_at_a_colon(&[v_step.clone()])?);
    }
l31 }.into_iter() {
    let v_step = x30;
    if !rt::truthy(&v_step) { continue; }
    l29.push(v_step.clone());
    }
l29 });
    v_steps = self::_the_amounts_first(&[v_answer.clone(), v_steps.clone()])?;
    if rt::lt(&V::int(rt::len(&v_steps)?), &V::Int(2))? {
        return Ok(V::list(vec![]));
    }
    return Ok(v_steps.clone());
}
static SIG_steps_of: rt::Sig = rt::Sig { name: "steps_of", params: &["answer"], positional: 1, vararg: false, kwarg: false };

/// An answer that opens with what goes in has its first piece of work in that sentence.
///
/// "500g strong white flour, 7g dried yeast, 10g salt and 350ml warm water, kneaded for 10 minutes
/// until smooth and stretched. Leave it somewhere warm for an hour..." is the bread answer, and the
/// shared reader passes the first sentence over: it opens on the amounts rather than on a verb. A
/// person halfway through the loaf who says "what next" then got "Leave it somewhere warm", and
/// the dough was never made. The sentence is the answer's own words and its own first step, so it goes
/// in front, and only when the reader did not already take a step from it.
pub fn _the_amounts_first(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_steps = a[1].clone();
    let mut v_first = V::Undef;
    v_first = rt::strip(&rt::index(&rt::method(&rt::g(crate::memory::repeat::n::G_SENTENCE), "split", &[rt::strip(&rt::str(&{ let o33 = v_answer.clone(); if rt::truthy(&o33) { o33 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?, &V::Int(0))?)?;
    if (!rt::truthy(&v_first) || rt::lt(&V::int(rt::len(&rt::method(&rt::g(n::G_AMOUNTS), "findall", &[v_first.clone()], &[])?)?), &V::Int(2))?) {
        return Ok(v_steps.clone());
    }
    if !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 11 /* \\b[a-z]{3,}ed\\b */).clone(), rt::lower(&v_first)?], &[])?) {
        return Ok(v_steps.clone());
    }
    if (rt::truthy(&v_steps) && rt::contains(&rt::lower(&v_first)?, &rt::slice(&rt::lower(&rt::index(&v_steps, &V::Int(0))?)?, &V::None, &V::Int(40), &V::None)?)?) {
        return Ok(v_steps.clone());
    }
    return Ok(rt::add(&V::list(vec![rt::method(&v_first, "rstrip", &[rt::k(K + 12 /* . */).clone()], &[])?]), &rt::b(B::list, &[v_steps.clone()], &[])?)?);
}
static SIG__the_amounts_first: rt::Sig = rt::Sig { name: "_the_amounts_first", params: &["answer", "steps"], positional: 2, vararg: false, kwarg: false };

/// The words worth comparing two sentences on: short ones are the grammar, not the subject.
pub fn _words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::set({ let mut t34 = rt::Set::default();
    for x35 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o36 = v_text.clone(); if rt::truthy(&o36) { o36 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)? {
    let v_word = x35;
    if !rt::gt(&V::int(rt::len(&v_word)?), &V::Int(3))? { continue; }
    let y34 = v_word.clone();
    rt::set_put(&mut t34, y34)?;
    }
t34 }));
}
static SIG__words: rt::Sig = rt::Sig { name: "_words", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Words for comparing two lines on their subject: the endings are the grammar, not the thing.
///
/// "ive already turned the water off" and "turn the water off at the isolating valve" are about the
/// same valve, and only a stem makes "turned" and "turn" the same word. Four letters and up:
/// "the", "and" and "off" are in every answer, and a shared "the" would make any two lines look
/// like the same job.
pub fn _stems(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::set({ let mut t37 = rt::Set::default();
    for x38 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 13 /* [a-z']{4,} */).clone(), rt::lower(&rt::str(&{ let o39 = v_text.clone(); if rt::truthy(&o39) { o39 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)? {
    let v_word = x38;
    let y37 = rt::slice(&v_word, &V::None, &V::Int(5), &V::None)?;
    rt::set_put(&mut t37, y37)?;
    }
t37 }));
}
static SIG__stems: rt::Sig = rt::Sig { name: "_stems", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the last thing the bot said is still about the steps in hand.
///
/// Between two asks the chat can say something else about the same job: "i tried the plunger" is
/// answered with the later part of the answer, and that line has no sequence of its own, so a
/// reader that only looked at the answer in hand would start the whole thing again. Overlap is
/// what tells the two apart - a job's later part shares the words of its steps, and a reply about
/// something else shares none of them.
pub fn _the_same_job(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_plan = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_step = V::Undef;
    v_said = self::_words(&[v_answer.clone()])?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    'l42: for x40 in rt::iter(&{ let o41 = rt::get(&v_plan, rt::k(K + 5 /* steps */))?; if rt::truthy(&o41) { o41 } else { V::list(vec![]) } })? {
        v_step = x40;
        if rt::meets(&self::_words(&[v_step.clone()])?, &v_said)? {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__the_same_job: rt::Sig = rt::Sig { name: "_the_same_job", params: &["answer", "plan"], positional: 2, vararg: false, kwarg: false };

/// True while the chat is still on the subject the steps belong to.
///
/// Between two asks the bot can answer a line of its own about the same job - "ive already turned
/// the water off" is answered "Then that's the first thing done" - and that answer shares none of
/// the words of the steps. What the person said about the job is what says the steps in hand are
/// still the steps: a chat that has moved on to the boiler shares nothing with the tap, and the
/// tap's order is not its order.
pub fn _the_same_topic(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_plan = a[1].clone();
    let mut v_here = V::Undef;
    let mut v_about = V::Undef;
    let mut v_step = V::Undef;
    let mut v_topic = V::Undef;
    v_here = rt::bit_or(&self::_stems(&[self::_last_user(&[v_memory.clone()])?])?, &self::_stems(&[self::the_last_answer(&[v_memory.clone()])?])?)?;
    if !rt::truthy(&v_here) {
        return Ok(V::Bool(false));
    }
    v_about = rt::b(B::set, &[], &[])?;
    'l45: for x43 in rt::iter(&{ let o44 = rt::get(&v_plan, rt::k(K + 5 /* steps */))?; if rt::truthy(&o44) { o44 } else { V::list(vec![]) } })? {
        v_step = x43;
        let z46 = self::_stems(&[v_step.clone()])?;
        rt::ior(&mut v_about, &z46)?;
    }
    v_topic = rt::get(&v_plan, rt::k(K + 14 /* topic */))?;
    let z47 = self::_stems(&[if rt::isa(&v_topic, &[B::dict]) { rt::get(&v_topic, rt::k(K + 15 /* text */))? } else { rt::k(K + 1 /*  */).clone() }])?;
    rt::ior(&mut v_about, &z47)?;
    return Ok(V::Bool(rt::meets(&v_here, &v_about)?));
}
static SIG__the_same_topic: rt::Sig = rt::Sig { name: "_the_same_topic", params: &["memory", "plan"], positional: 2, vararg: false, kwarg: false };

/// How far into the steps the last bot line got, so a step it already said is not said again.
pub fn _said_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_plan = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_reached = V::Undef;
    let mut v_at = V::Undef;
    let mut v_step = V::Undef;
    v_said = self::_words(&[v_answer.clone()])?;
    if !rt::truthy(&v_said) {
        return Ok(V::Int(0));
    }
    v_reached = V::Int(0);
    'l50: for x48 in rt::iter(&rt::b(B::enumerate, &[{ let o49 = rt::get(&v_plan, rt::k(K + 5 /* steps */))?; if rt::truthy(&o49) { o49 } else { V::list(vec![]) } }], &[])?)? {
        let w51 = x48;
        let u51 = rt::unpack(&w51, 2)?;
        v_at = u51[0].clone();
        v_step = u51[1].clone();
        if rt::meets(&self::_words(&[v_step.clone()])?, &v_said)? {
            v_reached = rt::add(&v_at, &V::Int(1))?;
        }
    }
    return Ok(v_reached.clone());
}
static SIG__said_in: rt::Sig = rt::Sig { name: "_said_in", params: &["answer", "plan"], positional: 2, vararg: false, kwarg: false };

/// True when the last thing the bot said is a step this module handed over.
///
/// The step handed over becomes the bot's last line, so on the next turn the answer in hand *is*
/// that step and it has no sequence in it. Without this the cursor would be thrown away after
/// every step and the chat would start the answer again - which is the fault this module exists
/// to fix, arrived at from the other side.
pub fn _our_own_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_plan = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_step = V::Undef;
    let mut v_flat = V::Undef;
    v_said = rt::strip(&rt::method(rt::k(K + 7 /*   */), "join", &[rt::split(&rt::str(&{ let o52 = v_answer.clone(); if rt::truthy(&o52) { o52 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    'l55: for x53 in rt::iter(&{ let o54 = rt::get(&v_plan, rt::k(K + 5 /* steps */))?; if rt::truthy(&o54) { o54 } else { V::list(vec![]) } })? {
        v_step = x53;
        v_flat = rt::method(rt::k(K + 7 /*   */), "join", &[rt::split(&v_step)?], &[])?;
        if (rt::truthy(&v_flat) && rt::contains(&rt::lower(&v_said)?, &rt::lower(&v_flat)?)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__our_own_line: rt::Sig = rt::Sig { name: "_our_own_line", params: &["answer", "plan"], positional: 2, vararg: false, kwarg: false };

/// The steps in hand and the step the chat has reached, made fresh when the answer changes.
pub fn _plan_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_answer = V::Undef;
    let mut v_plan = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_fresh = V::Undef;
    let mut v_steps = V::Undef;
    v_answer = self::the_last_answer(&[v_memory.clone()])?;
    v_plan = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 5 /* steps */))? } else { V::None };
    if (rt::isa(&v_plan, &[B::dict]) && rt::truthy(&rt::get(&v_plan, rt::k(K + 5 /* steps */))?)) {
        if (rt::eq(&rt::get(&v_plan, rt::k(K + 6 /* answer */))?, &v_answer) || rt::eq(&rt::get(&v_plan, rt::k(K + 8 /* said */))?, &v_answer)) {
            return Ok(v_plan.clone());
        }
        if rt::truthy(&self::_our_own_line(&[v_answer.clone(), v_plan.clone()])?) {
            let w56 = v_answer.clone();
            rt::set_index(&v_plan, rt::k(K + 6 /* answer */), w56)?;
            let w58 = rt::b(B::max, &[{ let o57 = rt::get(&v_plan, rt::k(K + 16 /* at */))?; if rt::truthy(&o57) { o57 } else { V::Int(0) } }, self::_said_in(&[v_answer.clone(), v_plan.clone()])?], &[])?;
            rt::set_index(&v_plan, rt::k(K + 16 /* at */), w58)?;
            return Ok(v_plan.clone());
        }
        v_turns = V::int(rt::len(&{ let o59 = rt::get(&{ let o61 = v_memory.clone(); if rt::truthy(&o61) { o61 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* turns */))?; if rt::truthy(&o59) { o59 } else { V::list(vec![]) } })?);
        v_fresh = self::steps_of(&[v_answer.clone()])?;
        if ((!rt::truthy(&v_fresh) || rt::eq(&v_fresh, &rt::get(&v_plan, rt::k(K + 5 /* steps */))?)) && rt::lt(&rt::sub(&v_turns, &{ let o62 = rt::get(&v_plan, rt::k(K + 17 /* turn */))?; if rt::truthy(&o62) { o62 } else { V::Int(0) } })?, &rt::g(n::G_WHILE_IT_LASTS))? && (rt::truthy(&self::_the_same_topic(&[v_memory.clone(), v_plan.clone()])?) || rt::truthy(&self::_the_same_job(&[v_answer.clone(), v_plan.clone()])?))) {
            let w63 = v_answer.clone();
            rt::set_index(&v_plan, rt::k(K + 6 /* answer */), w63)?;
            let w65 = rt::b(B::max, &[{ let o64 = rt::get(&v_plan, rt::k(K + 16 /* at */))?; if rt::truthy(&o64) { o64 } else { V::Int(0) } }, self::_said_in(&[v_answer.clone(), v_plan.clone()])?], &[])?;
            rt::set_index(&v_plan, rt::k(K + 16 /* at */), w65)?;
            return Ok(v_plan.clone());
        }
    }
    if rt::contains(&rt::g(n::G_NOT_A_JOB), &self::_module_of_last(&[v_memory.clone()])?)? {
        return Ok(V::None);
    }
    v_steps = self::steps_of(&[v_answer.clone()])?;
    if !rt::truthy(&v_steps) {
        return Ok(V::None);
    }
    return Ok({ let mut d66 = rt::Dict::default();
rt::dict_put(&mut d66, rt::k(K + 6 /* answer */).clone(), v_answer.clone())?;
rt::dict_put(&mut d66, rt::k(K + 5 /* steps */).clone(), v_steps.clone())?;
rt::dict_put(&mut d66, rt::k(K + 16 /* at */).clone(), V::Int(0))?;
rt::dict_put(&mut d66, rt::k(K + 17 /* turn */).clone(), V::int(rt::len(&{ let o67 = rt::get(&{ let o69 = v_memory.clone(); if rt::truthy(&o69) { o69 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* turns */))?; if rt::truthy(&o67) { o67 } else { V::list(vec![]) } })?))?;
rt::dict_put(&mut d66, rt::k(K + 14 /* topic */).clone(), if rt::isa(&rt::get(&v_memory, rt::k(K + 14 /* topic */))?, &[B::dict]) { rt::b(B::copy_deepcopy, &[rt::get(&v_memory, rt::k(K + 14 /* topic */))?], &[])? } else { V::None })?;
V::dict(d66) });
}
static SIG__plan_for: rt::Sig = rt::Sig { name: "_plan_for", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The next step of the answer in hand, for a bare "what next" or "and then". Else None.
///
/// The step count is advanced only by this module, and only when it has just handed a step over,
/// so the order is the answer's order: the first ask gets the first step, the second the second,
/// and a person who says "ive tried the plunger" between two asks has the steps they named
/// skipped, which is the whole point of keeping the order rather than searching the answer's words
/// again.
pub fn carry_on(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_plan = V::Undef;
    let mut v_here = V::Undef;
    let mut v_steps = V::Undef;
    let mut v_at = V::Undef;
    let mut v_last = V::Undef;
    let mut v_said = V::Undef;
    let mut v_step = V::Undef;
    let mut v_leads = V::Undef;
    v_line = rt::strip(&rt::str(&{ let o70 = v_text.clone(); if rt::truthy(&o70) { o70 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if (!rt::truthy(&v_line) || !rt::isa(&v_memory, &[B::dict])) {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_CARRY_ON), "match", &[v_line.clone()], &[])?) {
        return Ok(V::None);
    }
    v_plan = self::_plan_for(&[v_memory.clone()])?;
    if rt::is_none(&v_plan) {
        return Ok(V::None);
    }
    v_here = V::int(rt::len(&{ let o71 = rt::get(&v_memory, rt::k(K + 2 /* turns */))?; if rt::truthy(&o71) { o71 } else { V::list(vec![]) } })?);
    if (rt::eq(&rt::get(&v_plan, rt::k(K + 18 /* at_turn */))?, &v_here) && rt::truthy(&rt::get(&v_plan, rt::k(K + 8 /* said */))?)) {
        return Ok(rt::index(&v_plan, rt::k(K + 8 /* said */))?);
    }
    v_steps = rt::index(&v_plan, rt::k(K + 5 /* steps */))?;
    v_at = { let o72 = rt::get(&v_plan, rt::k(K + 16 /* at */))?; if rt::truthy(&o72) { o72 } else { V::Int(0) } };
    'l73: loop {
        if !(rt::lt(&v_at, &V::int(rt::len(&v_steps)?))? && rt::truthy(&self::_tried(&[rt::index(&v_steps, &v_at)?, v_memory.clone()])?)) { break 'l73; }
        let z74 = V::Int(1);
        rt::iadd(&mut v_at, &z74)?;
    }
    if rt::ge(&v_at, &V::int(rt::len(&v_steps)?))? {
        v_last = rt::index(&v_steps, &V::Int(-1))?;
        if rt::truthy(&rt::get(&v_plan, rt::k(K + 19 /* done */))?) {
            v_said = crate::compose::pick(&[rt::g(n::G_FINISHED), v_memory.clone(), v_line.clone()])?;
        } else {
            v_said = rt::method(&crate::compose::pick(&[rt::g(n::G_DONE), v_memory.clone(), v_line.clone()])?, "format", &[], &[("step", rt::add(&rt::lower(&rt::index(&v_last, &V::Int(0))?)?, &rt::slice(&v_last, &V::Int(1), &V::None, &V::None)?)?)])?;
        }
        let _ = self::_record(&[v_memory.clone(), { let o75 = rt::get(&v_plan, rt::k(K + 6 /* answer */))?; if rt::truthy(&o75) { o75 } else { rt::k(K + 1 /*  */).clone() } }, v_steps.clone(), v_at.clone(), v_said.clone()])?;
        let w76 = V::Bool(true);
        rt::set_index(&rt::index(&v_memory, rt::k(K + 5 /* steps */))?, rt::k(K + 19 /* done */), w76)?;
        return Ok(v_said.clone());
    }
    v_step = rt::index(&v_steps, &v_at)?;
    if rt::truthy(&rt::method(&rt::g(n::G__OPENS_ON_THE_INSTRUCTION), "match", &[v_step.clone()], &[])?) {
        v_said = rt::add(&rt::method(&rt::index(&v_step, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_step, &V::Int(1), &V::None, &V::None)?)?;
        if !rt::truthy(&rt::method(&v_said, "endswith", &[rt::k(K + 20).clone()], &[])?) {
            let z77 = rt::k(K + 12 /* . */).clone();
            rt::iadd(&mut v_said, &z77)?;
        }
    } else {
        if rt::eq(&v_at, &V::Int(0)) {
            v_leads = if rt::truthy(&rt::method(&rt::g(n::G_AMOUNTS), "match", &[v_step.clone()], &[])?) { rt::g(n::G_AMOUNTS_LEADS) } else { rt::g(n::G_FIRST_LEADS) };
            v_said = rt::method(&crate::compose::pick(&[v_leads.clone(), v_memory.clone(), v_line.clone()])?, "format", &[], &[("step", rt::add(&rt::method(&rt::index(&v_step, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_step, &V::Int(1), &V::None, &V::None)?)?)])?;
        } else {
            v_said = rt::method(&rt::index(&rt::g(n::G_LEADS), &rt::rem(&rt::sub(&v_at, &V::Int(1))?, &V::int(rt::len(&rt::g(n::G_LEADS))?))?)?, "format", &[], &[("step", rt::add(&rt::method(&rt::index(&v_step, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_step, &V::Int(1), &V::None, &V::None)?)?)])?;
        }
    }
    if (rt::eq(&v_at, &V::Int(0)) && rt::contains(&rt::g(n::G__COUNTS), &V::int(rt::len(&v_steps)?))?) {
        v_said = { let mut s78 = String::new(); rt::push_str(&mut s78, &v_said); s78.push_str(" "); rt::push_str(&mut s78, &rt::index(&rt::g(n::G__COUNTS), &V::int(rt::len(&v_steps)?))?); V::from(s78) };
    }
    let _ = self::_record(&[v_memory.clone(), { let o79 = rt::get(&v_plan, rt::k(K + 6 /* answer */))?; if rt::truthy(&o79) { o79 } else { rt::k(K + 1 /*  */).clone() } }, v_steps.clone(), rt::add(&v_at, &V::Int(1))?, v_said.clone()])?;
    return Ok(v_said.clone());
}
static SIG_carry_on: rt::Sig = rt::Sig { name: "carry_on", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Remember where the chat has got to, for the next "what next".
pub fn _record(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_answer = a[1].clone();
    let mut v_steps = a[2].clone();
    let mut v_at = a[3].clone();
    let mut v_said = a[4].clone();
    let mut v_turn = V::Undef;
    let mut v_before = V::Undef;
    let mut v_same = V::Undef;
    let mut v_topic = V::Undef;
    v_turn = V::int(rt::len(&{ let o80 = rt::get(&v_memory, rt::k(K + 2 /* turns */))?; if rt::truthy(&o80) { o80 } else { V::list(vec![]) } })?);
    v_before = if rt::isa(&rt::get(&v_memory, rt::k(K + 5 /* steps */))?, &[B::dict]) { rt::get(&v_memory, rt::k(K + 5 /* steps */))? } else { V::dict(rt::Dict::default()) };
    v_same = V::Bool(rt::eq(&rt::get(&v_before, rt::k(K + 5 /* steps */))?, &v_steps));
    v_topic = rt::get(&v_memory, rt::k(K + 14 /* topic */))?;
    let w84 = { let mut d82 = rt::Dict::default();
rt::dict_put(&mut d82, rt::k(K + 6 /* answer */).clone(), v_answer.clone())?;
rt::dict_put(&mut d82, rt::k(K + 5 /* steps */).clone(), v_steps.clone())?;
rt::dict_put(&mut d82, rt::k(K + 16 /* at */).clone(), v_at.clone())?;
rt::dict_put(&mut d82, rt::k(K + 17 /* turn */).clone(), v_turn.clone())?;
rt::dict_put(&mut d82, rt::k(K + 18 /* at_turn */).clone(), v_turn.clone())?;
rt::dict_put(&mut d82, rt::k(K + 8 /* said */).clone(), v_said.clone())?;
rt::dict_put(&mut d82, rt::k(K + 19 /* done */).clone(), { let o83 = V::Bool(rt::truthy(&rt::get(&v_before, rt::k(K + 19 /* done */))?)); if !rt::truthy(&o83) { o83 } else { v_same.clone() } })?;
rt::dict_put(&mut d82, rt::k(K + 14 /* topic */).clone(), if (rt::truthy(&v_same) && rt::truthy(&rt::get(&v_before, rt::k(K + 14 /* topic */))?)) { rt::get(&v_before, rt::k(K + 14 /* topic */))? } else { if rt::isa(&v_topic, &[B::dict]) { rt::b(B::copy_deepcopy, &[v_topic.clone()], &[])? } else { V::None } })?;
V::dict(d82) };
    rt::set_index(&v_memory, rt::k(K + 5 /* steps */), w84)?;
    Ok(V::None)
}
static SIG__record: rt::Sig = rt::Sig { name: "_record", params: &["memory", "answer", "steps", "at", "said"], positional: 5, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_repeat, rt::import_from(crate::memory::ID, "repeat")?);
    rt::gset(n::G_CARRY_ON, rt::pattern(rt::k(K + 21), &V::Int(2))?);
    rt::gset(n::G_FIRST_LEADS, rt::k(K + 22).clone());
    rt::gset(n::G_AMOUNTS_LEADS, rt::k(K + 23).clone());
    rt::gset(n::G__OPENS_ON_THE_INSTRUCTION, rt::pattern(rt::k(K + 24), &V::Int(2))?);
    rt::gset(n::G__COUNTS, rt::k(K + 25).clone());
    rt::gset(n::G_LEADS, rt::k(K + 26).clone());
    rt::gset(n::G_DONE, rt::k(K + 27).clone());
    rt::gset(n::G_FINISHED, rt::k(K + 28).clone());
    rt::gset(n::G_NOT_A_JOB, rt::k(K + 29).clone());
    rt::gset(n::G_WHILE_IT_LASTS, V::Int(3));
    rt::gset(n::G__NOT_THE_THING, rt::const_set(rt::k(K + 30), true));
    rt::gset(n::G__HAD_A_GO, rt::pattern(rt::k(K + 31 /* \\b(?:tried|trying|already|gave it|had a go|no luck|used)\\b */), &V::Int(2))?);
    rt::gset(n::G__the_thing_named, rt::def(&SIG__the_thing_named, vec![], self::_the_thing_named));
    rt::gset(n::G__tried, rt::def(&SIG__tried, vec![], self::_tried));
    rt::gset(n::G_the_last_answer, rt::def(&SIG_the_last_answer, vec![], self::the_last_answer));
    rt::gset(n::G_the_answer_in_hand, rt::def(&SIG_the_answer_in_hand, vec![], self::the_answer_in_hand));
    rt::gset(n::G__module_of_last, rt::def(&SIG__module_of_last, vec![], self::_module_of_last));
    rt::gset(n::G__last_user, rt::def(&SIG__last_user, vec![], self::_last_user));
    rt::gset(n::G__a_cut_at_a_colon, rt::def(&SIG__a_cut_at_a_colon, vec![], self::_a_cut_at_a_colon));
    rt::gset(n::G_steps_of, rt::def(&SIG_steps_of, vec![], self::steps_of));
    rt::gset(n::G_AMOUNTS, rt::pattern(rt::k(K + 32), &V::Int(2))?);
    rt::gset(n::G__the_amounts_first, rt::def(&SIG__the_amounts_first, vec![], self::_the_amounts_first));
    rt::gset(n::G__words, rt::def(&SIG__words, vec![], self::_words));
    rt::gset(n::G__stems, rt::def(&SIG__stems, vec![], self::_stems));
    rt::gset(n::G__the_same_job, rt::def(&SIG__the_same_job, vec![], self::_the_same_job));
    rt::gset(n::G__the_same_topic, rt::def(&SIG__the_same_topic, vec![], self::_the_same_topic));
    rt::gset(n::G__said_in, rt::def(&SIG__said_in, vec![], self::_said_in));
    rt::gset(n::G__our_own_line, rt::def(&SIG__our_own_line, vec![], self::_our_own_line));
    rt::gset(n::G__plan_for, rt::def(&SIG__plan_for, vec![], self::_plan_for));
    rt::gset(n::G_carry_on, rt::def(&SIG_carry_on, vec![], self::carry_on));
    rt::gset(n::G__record, rt::def(&SIG__record, vec![V::Undef, V::Undef, V::Undef, V::Undef, rt::k(K + 1 /*  */).clone()], self::_record));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
