//! Generated from `bot/compose/still.py` by tools/py2rs.py.
//!
//! A nudge after an answer is not the end of the conversation.
//!
//! A person who says "and" or "go on" after being told what to do is still in it. On main that line
//! is read as the conversation closing, or as an echo of the answer's first sentence:
//!
//!     my knee is sore when i run / and            "Alright then - good luck with it."
//!     my knee is sore when i run / and            "Thanks for telling me - I'm here if you want..."
//!     how do i clean my oven / and then           "That's the one: Make a paste of bicarbonate..."
//!     i want to start running / and               "Alright then - good luck with it."
//!
//! The first two close a conversation the person is still in, and the third hands back the sentence
//! they have just read. This module does not hand anything back: an answer that is already in front of
//! them has been read, so repeating it as "the other part" is the bot talking to itself. What a nudge
//! gets instead is the honest end of the answer, with the offer that is missing from a goodbye - the
//! person can go back over any part of it.
//!
//! So the three faults are answered with one rule: **nothing is ever repeated, and the turn is not
//! closed.** That is why the reading here is small. It has to know a nudge from a line with a subject
//! ("and the radiator" is a question about the radiator), and it has to know that there was an answer
//! behind it that gave something to do; everything else stands down and the floor answers as it did
//! before.
//!
//! The wording lives next to the reading in `bot/compose/still.py`, and `bot/modules/nudge.py` gives
//! it a band of its own, because a nudge has to be answered before the chat module's goodbye.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 96;
const K: u32 = 8100;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 9305;
    pub const G_fallback: u32 = 9306;
    pub const G_verdict: u32 = 9307;
    pub const G_another: u32 = 9308;
    pub const G_NUDGES: u32 = 9309;
    pub const G_LEADING: u32 = 9310;
    pub const G_SHORT_BACK: u32 = 9311;
    pub const G_SYMPATHY_OPEN: u32 = 9312;
    pub const G_STILL_END: u32 = 9313;
    pub const G_STILL_AFTER_A_LOSS: u32 = 9314;
    pub const G_STILL_AFTER_A_HARD_DAY: u32 = 9315;
    pub const G_SORROW_MODULES: u32 = 9316;
    pub const G_HARD_MODULES: u32 = 9317;
    pub const G__flat: u32 = 9318;
    pub const G__is_a_nudge: u32 = 9319;
    pub const G__ours: u32 = 9320;
    pub const G__answer_behind: u32 = 9321;
    pub const G__continues_an_answer: u32 = 9322;
    pub const G__a_hand_back: u32 = 9323;
    pub const G__sorrow_behind: u32 = 9324;
    pub const G__the_rest_is_anothers: u32 = 9325;
    pub const G_takes_as_it_comes: u32 = 9326;
    pub const G_reply_for: u32 = 9327;
}


pub fn _flat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?, "replace", &[rt::k(K + 2 /* ’ */).clone(), rt::k(K + 3 /* ' */).clone()], &[])?)?], &[])?);
}
static SIG__flat: rt::Sig = rt::Sig { name: "_flat", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True for a line that only says "go on", with any "ok"/"so" in front of it taken off.
pub fn _is_a_nudge(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_flat = a[0].clone();
    let mut v_words = V::Undef;
    if (!rt::truthy(&v_flat) || rt::gt(&V::int(rt::len(&rt::split(&v_flat)?)?), &V::Int(4))?) {
        return Ok(V::Bool(false));
    }
    v_words = V::list({ let mut l2: Vec<V> = Vec::new();
    for x3 in rt::iter(&rt::split(&v_flat)?)? {
    let v_w = x3;
    l2.push(rt::method(&v_w, "strip", &[rt::k(K + 4 /* .,!?;:- */).clone()], &[])?);
    }
l2 });
    if rt::contains(&rt::g(n::G_NUDGES), &rt::join(rt::k(K + 0 /*   */), { let mut l4: Vec<V> = Vec::new();
    for x5 in rt::iter(&v_words)? {
    let v_w = x5;
    if !rt::truthy(&v_w) { continue; }
    l4.push(v_w.clone());
    }
l4 })?)? {
        return Ok(V::Bool(true));
    }
    'l6: loop {
        if !(rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))? && rt::contains(&rt::g(n::G_LEADING), &rt::index(&v_words, &V::Int(0))?)?) { break 'l6; }
        v_words = rt::slice(&v_words, &V::Int(1), &V::None, &V::None)?;
    }
    v_words = V::list({ let mut l7: Vec<V> = Vec::new();
    for x8 in rt::iter(&v_words)? {
    let v_w = x8;
    if !rt::truthy(&v_w) { continue; }
    l7.push(v_w.clone());
    }
l7 });
    return Ok(V::Bool(rt::contains(&rt::g(n::G_NUDGES), &rt::method(rt::k(K + 0 /*   */), "join", &[v_words.clone()], &[])?)?));
}
static SIG__is_a_nudge: rt::Sig = rt::Sig { name: "_is_a_nudge", params: &["flat"], positional: 1, vararg: false, kwarg: false };

/// True for a line this module wrote: the floor's end line is not the answer.
pub fn _ours(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_template = V::Undef;
    let mut v_head = V::Undef;
    v_low = rt::lower(&rt::str(&{ let o9 = v_said.clone(); if rt::truthy(&o9) { o9 } else { rt::k(K + 1 /*  */).clone() } }))?;
    'l11: for x10 in rt::iter(&rt::g(n::G_STILL_END))? {
        v_template = x10;
        v_head = rt::lower(&rt::strip(&rt::index(&rt::method(&v_template, "split", &[rt::k(K + 5 /* { */).clone()], &[])?, &V::Int(0))?)?)?;
        if (rt::truthy(&v_head) && rt::truthy(&rt::method(&v_low, "startswith", &[v_head.clone()], &[])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__ours: rt::Sig = rt::Sig { name: "_ours", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// Whether the last thing the bot said gave the person something to do, and what it was.
///
/// The walk back goes over this module's own end lines, nods and sign-offs, and stops at a
/// condolence or an emergency: "that's the lot of it" is not a thing to say after either, and a
/// line like that is not a list of steps to be finished with. A question the bot asked is not an
/// answer either - a nudge after it is a person thinking, not a person asking for more of a list.
pub fn _answer_behind(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_walked = V::Undef;
    let mut v_index = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 6 /* turns */))? } else { V::None };
    let r12: Result<(), rt::Exc> = 't12: {
        if rt::truthy(&rt::tr!('t12, crate::compose::fallback::_hedged_recently(&[v_memory.clone(), V::Int(3)]))) {
            return Ok(rt::k(K + 1 /*  */).clone());
        }
        Ok(())
    };
    if let Err(e12) = r12 {
        {
            return Ok(rt::k(K + 1 /*  */).clone());
        }
    }
    v_walked = rt::b(B::list, &[rt::b(B::reversed, &[{ let o13 = v_turns.clone(); if rt::truthy(&o13) { o13 } else { V::list(vec![]) } }], &[])?], &[])?;
    'l15: for x14 in rt::iter(&rt::b(B::enumerate, &[v_walked.clone()], &[])?)? {
        let w16 = x14;
        let u16 = rt::unpack(&w16, 2)?;
        v_index = u16[0].clone();
        v_turn = u16[1].clone();
        if !rt::isa(&v_turn, &[B::dict]) {
            return Ok(rt::k(K + 1 /*  */).clone());
        }
        if rt::contains(&rt::g(crate::compose::verdict::n::G_UNREADABLE), &rt::get(&v_turn, rt::k(K + 7 /* module */))?)? {
            return Ok(rt::k(K + 1 /*  */).clone());
        }
        v_said = rt::get(&v_turn, rt::k(K + 8 /* bot */))?;
        if (!rt::isa(&v_said, &[B::str]) || !rt::truthy(&rt::strip(&v_said)?) || rt::truthy(&self::_ours(&[v_said.clone()])?)) {
            continue 'l15;
        }
        if rt::eq_str(&rt::get(&v_turn, rt::k(K + 7 /* module */))?, "greeting") {
            if rt::truthy(&rt::method(&rt::strip(&v_said)?, "endswith", &[rt::k(K + 10 /* ? */).clone()], &[])?) {
                return Ok(rt::k(K + 1 /*  */).clone());
            }
            if !rt::truthy(&self::_continues_an_answer(&[rt::slice(&v_walked, &rt::add(&v_index, &V::Int(1))?, &V::None, &V::None)?])?) {
                return Ok(rt::k(K + 1 /*  */).clone());
            }
            continue 'l15;
        }
        if rt::truthy(&rt::method(&rt::strip(&v_said)?, "endswith", &[rt::k(K + 10 /* ? */).clone()], &[])?) {
            return Ok(rt::k(K + 1 /*  */).clone());
        }
        if rt::truthy(&rt::method(&self::_flat(&[v_said.clone()])?, "startswith", &[rt::g(n::G_SYMPATHY_OPEN)], &[])?) {
            return Ok(rt::k(K + 1 /*  */).clone());
        }
        if (rt::eq_str(&rt::get(&v_turn, rt::k(K + 7 /* module */))?, "memory_store") && rt::truthy(&self::_a_hand_back(&[v_said.clone()])?)) {
            return Ok(v_said.clone());
        }
        return Ok(if (rt::truthy(&crate::compose::verdict::_steps(&[v_said.clone()])?) || rt::gt(&V::int(rt::len(&rt::b(B::re_split, &[rt::k(K + 12 /* (?<=[.!?])  */).clone(), rt::strip(&v_said)?], &[])?)?), &V::Int(1))?) { v_said.clone() } else { rt::k(K + 1 /*  */).clone() });
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__answer_behind: rt::Sig = rt::Sig { name: "_answer_behind", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when one of the turns behind this floor line is an answer with something in it.
///
/// The raw test, not `_answer_behind`: this asks only whether the floor line was spoken for an
/// answer at all, so a question the bot asked and a sympathy opener are answers here - the walk
/// carries on and `_answer_behind` applies its own tests to whichever line it lands on.
pub fn _continues_an_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_behind = a[0].clone();
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    'l18: for x17 in rt::iter(&v_behind)? {
        v_turn = x17;
        if (!rt::isa(&v_turn, &[B::dict]) || rt::contains(&rt::add(rt::k(K + 13), &rt::b(B::tuple, &[rt::g(crate::compose::verdict::n::G_UNREADABLE)], &[])?)?, &rt::get(&v_turn, rt::k(K + 7 /* module */))?)?) {
            continue 'l18;
        }
        v_said = rt::get(&v_turn, rt::k(K + 8 /* bot */))?;
        if (rt::isa(&v_said, &[B::str]) && rt::ge(&V::int(rt::len(&rt::split(&v_said)?)?), &V::Int(5))?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__continues_an_answer: rt::Sig = rt::Sig { name: "_continues_an_answer", params: &["behind"], positional: 1, vararg: false, kwarg: false };

/// True when the memory store's line is part of an answer rather than a nod of its own.
///
/// The store writes both kinds: "If you only do one thing from that answer: Ice after a run and
/// run on softer ground..." hands over a sentence of the answer, while "Got it - they're 4 and 7"
/// is a nod. Only the first is something a nudge can be the end of, and the test is the length it
/// hands over rather than the lead in front of it, because the lead-in list is the store's to
/// change and this module should not keep a copy of it.
pub fn _a_hand_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_parts = V::Undef;
    v_text = rt::str(&{ let o19 = v_said.clone(); if rt::truthy(&o19) { o19 } else { rt::k(K + 1 /*  */).clone() } });
    let r20: Result<(), rt::Exc> = 't20: {
        let _ = rt::tr!('t20, rt::import_from(crate::memory::ID, "repeat"));
        v_parts = V::list({ let mut l21: Vec<V> = Vec::new();
        for x22 in rt::tr!('t20, rt::iter(&rt::tr!('t20, rt::method(&rt::g(crate::memory::repeat::n::G_SENTENCE), "split", &[rt::tr!('t20, rt::strip(&v_text))], &[])))) {
        let v_part = x22;
        if !rt::truthy(&rt::tr!('t20, rt::strip(&v_part))) { continue; }
        l21.push(rt::tr!('t20, rt::strip(&v_part)));
        }
l21 });
        Ok(())
    };
    if let Err(e20) = r20 {
        {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool((rt::truthy(&v_parts) && rt::ge(&V::int(rt::len(&rt::split(&rt::index(&v_parts, &V::Int(0))?)?)?), &V::Int(6))?)));
}
static SIG__a_hand_back: rt::Sig = rt::Sig { name: "_a_hand_back", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// Whether the last thing the bot said was a condolence, and which kind: "loss", "hard" or "".
///
/// Read off the turn itself and not off the answer's worth: a death answered by the loss module,
/// or any answer that opens by taking the hard thing in. An emergency is neither - "say more
/// whenever you want to" is the wrong line while somebody is waiting for an ambulance.
pub fn _sorrow_behind(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_module = V::Undef;
    let mut v_said = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 6 /* turns */))? } else { V::None };
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    let r23: Result<(), rt::Exc> = 't23: {
        if rt::truthy(&rt::tr!('t23, crate::compose::fallback::_hedged_recently(&[v_memory.clone(), V::Int(3)]))) {
            return Ok(rt::k(K + 1 /*  */).clone());
        }
        Ok(())
    };
    if let Err(e23) = r23 {
        {
            return Ok(rt::k(K + 1 /*  */).clone());
        }
    }
    v_last = rt::index(&v_turns, &V::Int(-1))?;
    if !rt::isa(&v_last, &[B::dict]) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_module = rt::get(&v_last, rt::k(K + 7 /* module */))?;
    if rt::contains(&rt::g(n::G_HARD_MODULES), &v_module)? {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if rt::contains(&rt::g(n::G_SORROW_MODULES), &v_module)? {
        return Ok(rt::k(K + 14 /* loss */).clone());
    }
    v_said = rt::get(&v_last, rt::k(K + 8 /* bot */))?;
    if (rt::isa(&v_said, &[B::str]) && rt::truthy(&rt::method(&self::_flat(&[v_said.clone()])?, "startswith", &[rt::g(n::G_SYMPATHY_OPEN)], &[])?)) {
        return Ok(rt::k(K + 15 /* hard */).clone());
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__sorrow_behind: rt::Sig = rt::Sig { name: "_sorrow_behind", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the module that owns the rest of an answer reads this line as asking for it.
///
/// `bot/memory/another.py` is the module that hands back an answer's second half, and it reads a
/// carry-on the same way this one does. Where it speaks it is the better answer - it gives the
/// rest of the answer where this module can only say there is no rest - so it keeps the line, and
/// the reading is asked for at call time rather than copied: whatever that module claims
/// tomorrow, this one stands down on, with no second list here to keep in step.
///
/// What is asked is whether it *has* the rest, not whether it reads the line as a carry-on: a
/// condolence has no second half in it, and a line that is read as a carry-on anyway is not a
/// reason to give up the turn. The loss threads are nudge's own sign-off ("That's all from me,
/// and there is no hurry") either way, which is the pool this module leaves to it.
pub fn _the_rest_is_anothers(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let r24: Result<(), rt::Exc> = 't24: {
        return Ok(V::Bool(!rt::is_none(&rt::tr!('t24, crate::memory::another::other_option(&[v_clean.clone(), v_memory.clone()])))));
        Ok(())
    };
    if let Err(e24) = r24 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__the_rest_is_anothers: rt::Sig = rt::Sig { name: "_the_rest_is_anothers", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// Only on a nudge with an answer behind it: the line is read whole, and nowhere else.
pub fn takes_as_it_comes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let r25: Result<(), rt::Exc> = 't25: {
        if rt::truthy(&rt::tr!('t25, self::_the_rest_is_anothers(&[v_text.clone(), v_memory.clone()]))) {
            return Ok(V::Bool(false));
        }
        return Ok(V::Bool((rt::truthy(&rt::tr!('t25, self::_is_a_nudge(&[rt::tr!('t25, self::_flat(&[v_text.clone()]))]))) && (rt::truthy(&rt::tr!('t25, self::_answer_behind(&[v_memory.clone()]))) || rt::truthy(&rt::tr!('t25, self::_sorrow_behind(&[v_memory.clone()])))))));
        Ok(())
    };
    if let Err(e25) = r25 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG_takes_as_it_comes: rt::Sig = rt::Sig { name: "takes_as_it_comes", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The honest end of the answer for a nudge that names nothing of its own. Else None.
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_sorrow = V::Undef;
    let mut v_pool = V::Undef;
    let r26: Result<(), rt::Exc> = 't26: {
        if !rt::truthy(&rt::tr!('t26, self::takes_as_it_comes(&[v_clean.clone(), v_memory.clone()]))) {
            return Ok(V::None);
        }
        v_sorrow = rt::tr!('t26, self::_sorrow_behind(&[v_memory.clone()]));
        v_pool = rt::tr!('t26, rt::method(&{ let mut d27 = rt::Dict::default();
rt::tr!('t26, rt::dict_put(&mut d27, rt::k(K + 14 /* loss */).clone(), rt::g(n::G_STILL_AFTER_A_LOSS)));
rt::tr!('t26, rt::dict_put(&mut d27, rt::k(K + 15 /* hard */).clone(), rt::g(n::G_STILL_AFTER_A_HARD_DAY)));
V::dict(d27) }, "get", &[v_sorrow.clone(), rt::g(n::G_STILL_END)], &[]));
        return Ok(rt::tr!('t26, rt::call(&rt::g(crate::compose::verdict::n::G__say), &[v_pool.clone(), v_memory.clone(), rt::tr!('t26, self::_flat(&[v_clean.clone()]))], &[])));
        Ok(())
    };
    if let Err(e26) = r26 {
        {
            return Ok(V::None);
        }
    }
    unreachable!();
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_fallback, rt::import_from(crate::compose::ID, "fallback")?);
    rt::gset(n::G_verdict, rt::import_from(crate::compose::ID, "verdict")?);
    rt::gset(n::G_another, rt::import_from(crate::memory::ID, "another")?);
    rt::gset(n::G_NUDGES, rt::b(B::frozenset, &[rt::k(K + 16).clone()], &[])?);
    rt::gset(n::G_LEADING, rt::b(B::frozenset, &[rt::k(K + 17).clone()], &[])?);
    rt::gset(n::G_SHORT_BACK, V::Int(120));
    rt::gset(n::G_SYMPATHY_OPEN, rt::k(K + 18).clone());
    rt::gset(n::G_STILL_END, rt::k(K + 19).clone());
    rt::gset(n::G_STILL_AFTER_A_LOSS, rt::k(K + 20).clone());
    rt::gset(n::G_STILL_AFTER_A_HARD_DAY, rt::k(K + 21).clone());
    rt::gset(n::G_SORROW_MODULES, rt::k(K + 22).clone());
    rt::gset(n::G_HARD_MODULES, rt::k(K + 23).clone());
    rt::gset(n::G__flat, rt::def(&SIG__flat, vec![], self::_flat));
    rt::gset(n::G__is_a_nudge, rt::def(&SIG__is_a_nudge, vec![], self::_is_a_nudge));
    rt::gset(n::G__ours, rt::def(&SIG__ours, vec![], self::_ours));
    rt::gset(n::G__answer_behind, rt::def(&SIG__answer_behind, vec![], self::_answer_behind));
    rt::gset(n::G__continues_an_answer, rt::def(&SIG__continues_an_answer, vec![], self::_continues_an_answer));
    rt::gset(n::G__a_hand_back, rt::def(&SIG__a_hand_back, vec![], self::_a_hand_back));
    rt::gset(n::G__sorrow_behind, rt::def(&SIG__sorrow_behind, vec![], self::_sorrow_behind));
    rt::gset(n::G__the_rest_is_anothers, rt::def(&SIG__the_rest_is_anothers, vec![V::Undef, V::None], self::_the_rest_is_anothers));
    rt::gset(n::G_takes_as_it_comes, rt::def(&SIG_takes_as_it_comes, vec![], self::takes_as_it_comes));
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![], self::reply_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
