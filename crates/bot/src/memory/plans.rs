//! Generated from `bot/memory/plans.py` by tools/py2rs.py.
//!
//! A plan announced is the question the plan implies.
//!
//! People do not ask for help with a plan, they announce it:
//!
//!     im planning a trip           -> Noted: you're planning a trip.
//!     im getting married in june   -> Noted: you're getting married in june.
//!     im moving house next month   -> Noted: you're moving house next month.
//!     i start a new job on monday  -> Noted: you start a new job on monday.
//!
//! Filing it is right - the follow-up turns need the plan remembered - but it is not an answer, and
//! the knowledge base already holds the answer to the question the announcement implies:
//!
//!     how do i plan a trip             -> Two months out: check the passport has six months left...
//!     how do i plan a wedding          -> Guest list first, because it sets the cost of everything...
//!     what do i need to do to move house -> Do the paper trail in one afternoon: tell the council...
//!     first day at a new job           -> Dress one step smarter than the job's everyday clothes...
//!
//! So the announcement is read as that question, and answered from the entry it reaches. Two rules
//! keep it honest: the line must be the person's own plan, said as a statement (not a question, not a
//! plan they are arguing with, not somebody else's), and the rewrite must reach an entry - a plan the
//! knowledge base has no answer for is left to the reply that files it, exactly as before.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 354;
const K: u32 = 60213;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 27558;
    pub const G_pick: u32 = 27559;
    pub const G_lookup: u32 = 27560;
    pub const G_understand: u32 = 27561;
    pub const G_CALENDAR_NOW: u32 = 27562;
    pub const G__SELF: u32 = 27563;
    pub const G__WHO: u32 = 27564;
    pub const G__PLANNING: u32 = 27565;
    pub const G__MOVING: u32 = 27566;
    pub const G__MARRYING: u32 = 27567;
    pub const G__NEW_JOB: u32 = 27568;
    pub const G__WORK_WHEN: u32 = 27569;
    pub const G__a_first_day: u32 = 27570;
    pub const G__ASK_FOR: u32 = 27571;
    pub const G__ASKING: u32 = 27572;
    pub const G__TURNED: u32 = 27573;
    pub const G__DENIED: u32 = 27574;
    pub const G__ABOUT_A_DEATH: u32 = 27575;
    pub const G_as_question: u32 = 27576;
    pub const G__implied: u32 = 27577;
    pub const G__the_reply: u32 = 27578;
    pub const G_answer: u32 = 27579;
    pub const G_PLANNING_KEYS: u32 = 27580;
    pub const G__about_planning: u32 = 27581;
    pub const G__PART_WORDS: u32 = 27582;
    pub const G__A_LENGTH_ASK: u32 = 27583;
    pub const G__SPAN_HEAD: u32 = 27584;
    pub const G__the_clauses: u32 = 27585;
    pub const G__the_step: u32 = 27586;
    pub const G__A_CLAUSE_BREAK: u32 = 27587;
    pub const G__the_first_step: u32 = 27588;
    pub const G__a_countdown_step: u32 = 27589;
    pub const G__ASK_WORDS: u32 = 27590;
    pub const G__another_thing: u32 = 27591;
    pub const G__A_FIRST_ASK: u32 = 27592;
    pub const G__ORDER_WORDS: u32 = 27593;
    pub const G__part_words: u32 = 27594;
    pub const G__was_a_plan: u32 = 27595;
    pub const G__PLAN_ASK: u32 = 27596;
    pub const G_follow_up: u32 = 27597;
}


/// True when the line is a first day at a new job, not a shift or a job on the house.
pub fn _a_first_day(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_after = V::Undef;
    v_found = rt::method(&rt::g(n::G__NEW_JOB), "search", &[{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } }], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::Bool(false));
    }
    if rt::eq_str(&rt::lower(&rt::method(&v_found, "group", &[rt::k(K + 2 /* what */).clone()], &[])?)?, "job") {
        return Ok(V::Bool(true));
    }
    v_after = rt::b(B::re_sub, &[rt::k(K + 3 /* [\\s.,!?;:'\\\"()] */).clone(), rt::k(K + 0 /*  */).clone(), { let o2 = rt::method(&v_found, "group", &[rt::k(K + 4 /* after */).clone()], &[])?; if rt::truthy(&o2) { o2 } else { rt::k(K + 0 /*  */).clone() } }], &[])?;
    if !rt::truthy(&v_after) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__WORK_WHEN), "match", &[{ let o3 = rt::method(&v_found, "group", &[rt::k(K + 4 /* after */).clone()], &[])?; if rt::truthy(&o3) { o3 } else { rt::k(K + 0 /*  */).clone() } }], &[])?)));
}
static SIG__a_first_day: rt::Sig = rt::Sig { name: "_a_first_day", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The question a plan announcement implies, or None when the line is not one.
pub fn as_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_question = V::Undef;
    let mut v__ = V::Undef;
    let w4 = self::_implied(&[v_text.clone()])?;
    let u4 = rt::unpack(&w4, 2)?;
    v_question = u4[0].clone();
    v__ = u4[1].clone();
    return Ok(v_question.clone());
}
static SIG_as_question: rt::Sig = rt::Sig { name: "as_question", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The question the line implies, and whether it is one of the kinds read by hand.
///
/// A kind read by hand names its own entry ("what do i need to do to move house"), so that entry
/// answers it. The general kind ("im planning a kitchen") only has "how do i plan a ...", and the
/// entry that reaches can be about the thing rather than about planning it: kitchen-routine
/// cleans a kitchen, and the person was talking about planning one.
pub fn _implied(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_clean = V::Undef;
    let mut v_test = V::Undef;
    let mut v_ask = V::Undef;
    let mut v_found = V::Undef;
    let mut v_thing = V::Undef;
    v_clean = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o5 = v_text.clone(); if rt::truthy(&o5) { o5 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_clean) || rt::truthy(&rt::method(&rt::g(n::G__ASKING), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__TURNED), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__DENIED), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__ABOUT_A_DEATH), "search", &[v_clean.clone()], &[])?)) {
        return Ok(rt::k(K + 6).clone());
    }
    'l7: for x6 in rt::iter(&rt::g(n::G__ASK_FOR))? {
        let w8 = x6;
        let u8 = rt::unpack(&w8, 2)?;
        v_test = u8[0].clone();
        v_ask = u8[1].clone();
        if rt::truthy(&rt::call(&v_test.clone(), &[v_clean.clone()], &[])?) {
            return Ok(V::tuple(vec![v_ask.clone(), V::Bool(true)]));
        }
    }
    v_found = rt::method(&rt::g(n::G__PLANNING), "search", &[v_clean.clone()], &[])?;
    if rt::truthy(&v_found) {
        v_thing = rt::method(&rt::method(&v_found, "group", &[rt::k(K + 7 /* thing */).clone()], &[])?, "strip", &[rt::k(K + 8 /*  .!, */).clone()], &[])?;
        if rt::truthy(&rt::method(&v_thing, "startswith", &[rt::k(K + 9 /* to  */).clone()], &[])?) {
            return Ok(rt::k(K + 6).clone());
        }
        v_thing = rt::strip(&rt::b(B::re_sub, &[rt::k(K + 10 /* \\s+(?:next|this|in|on|for)\\s+\\w+.*$ */).clone(), rt::k(K + 0 /*  */).clone(), v_thing.clone()], &[])?)?;
        if rt::truthy(&v_thing) {
            if rt::truthy(&rt::method(&v_thing, "startswith", &[rt::k(K + 11).clone()], &[])?) {
                return Ok(V::tuple(vec![rt::add(rt::k(K + 12 /* how do i plan  */), &v_thing)?, V::Bool(false)]));
            }
            return Ok(V::tuple(vec![rt::add(rt::k(K + 13 /* how do i plan a  */), &v_thing)?, V::Bool(false)]));
        }
    }
    return Ok(rt::k(K + 6).clone());
}
static SIG__implied: rt::Sig = rt::Sig { name: "_implied", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The entry's answer said, the way the composer will say it.
///
/// An entry's reply is a string, a list of phrasings or a function of the line and the store
/// (`bot/compose`), and the last two are most of the knowledge base. Reading only the string left
/// every such entry looking as if it had no answer at all, so a plan announced reached nothing
/// and fell back to "Noted: ..." on any main where the entry had moved to a function.
pub fn _the_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_entry = a[0].clone();
    let mut v_question = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_reply = V::Undef;
    v_reply = rt::b(B::getattr_, &[v_entry.clone(), rt::k(K + 14 /* reply */).clone(), V::None], &[])?;
    if rt::truthy(&rt::b(B::callable, &[v_reply.clone()], &[])?) {
        let r9: Result<(), rt::Exc> = 't9: {
            v_reply = rt::tr!('t9, rt::call(&v_reply.clone(), &[if rt::isa(&v_memory, &[B::dict]) { v_memory.clone() } else { V::dict(rt::Dict::default()) }, rt::tr!('t9, crate::understanding::understand(&[v_question.clone(), if rt::isa(&v_memory, &[B::dict]) { v_memory.clone() } else { V::dict(rt::Dict::default()) }]))], &[]));
            Ok(())
        };
        if let Err(e9) = r9 {
            {
                return Ok(rt::k(K + 0 /*  */).clone());
            }
        }
    } else {
        if rt::isa(&v_reply, &[B::list, B::tuple]) {
            v_reply = crate::compose::pick(&[v_reply.clone(), if rt::isa(&v_memory, &[B::dict]) { v_memory.clone() } else { V::dict(rt::Dict::default()) }, rt::default(crate::compose::n::G_pick, 2)])?;
        }
    }
    return Ok(if rt::isa(&v_reply, &[B::str]) { v_reply.clone() } else { rt::k(K + 0 /*  */).clone() });
}
static SIG__the_reply: rt::Sig = rt::Sig { name: "_the_reply", params: &["entry", "question", "memory"], positional: 3, vararg: false, kwarg: false };

/// The entry's answer to the question the plan implies, or None to leave the line as it was.
pub fn answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_question = V::Undef;
    let mut v_by_hand = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_reply = V::Undef;
    let w13 = self::_implied(&[v_text.clone()])?;
    let u13 = rt::unpack(&w13, 2)?;
    v_question = u13[0].clone();
    v_by_hand = u13[1].clone();
    if !rt::truthy(&v_question) {
        return Ok(V::None);
    }
    let r14: Result<(), rt::Exc> = 't14: {
        v_entry = rt::tr!('t14, crate::knowledge::lookup::find(&[rt::tr!('t14, crate::understanding::understand(&[v_question.clone(), if rt::isa(&v_memory, &[B::dict]) { v_memory.clone() } else { V::dict(rt::Dict::default()) }])), V::None, V::None, V::Bool(false)]));
        Ok(())
    };
    if let Err(e14) = r14 {
        {
            return Ok(V::None);
        }
    }
    if rt::is_none(&v_entry) {
        return Ok(V::None);
    }
    if (!rt::truthy(&v_by_hand) && !rt::truthy(&self::_about_planning(&[v_entry.clone()])?)) {
        return Ok(V::None);
    }
    v_reply = self::_the_reply(&[v_entry.clone(), v_question.clone(), v_memory.clone()])?;
    if (!rt::isa(&v_reply, &[B::str]) || !rt::truthy(&rt::strip(&v_reply)?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::slice(&v_reply, &V::None, &V::Int(1), &V::None)?, "islower", &[], &[])?) {
        return Ok(V::None);
    }
    return Ok(rt::strip(&v_reply)?);
}
static SIG_answer: rt::Sig = rt::Sig { name: "answer", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether the entry was written for a question about planning the thing.
pub fn _about_planning(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_entry = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_part = V::Undef;
    let mut v_piece = V::Undef;
    let mut v_word = V::Undef;
    v_words = rt::b(B::set, &[], &[])?;
    'l18: for x16 in rt::iter(&{ let o17 = rt::b(B::getattr_, &[v_entry.clone(), rt::k(K + 16 /* key */).clone(), rt::k(K + 15).clone()], &[])?; if rt::truthy(&o17) { o17 } else { rt::k(K + 15).clone() } })? {
        v_part = x16;
        'l20: for x19 in rt::iter(&if rt::isa(&v_part, &[B::tuple]) { v_part.clone() } else { V::tuple(vec![v_part.clone()]) })? {
            v_piece = x19;
            'l22: for x21 in rt::iter(&rt::split(&rt::method(&rt::lower(&rt::str(&v_piece))?, "replace", &[rt::k(K + 17 /* ' */).clone(), rt::k(K + 0 /*  */).clone()], &[])?)?)? {
                v_word = x21;
                let _ = rt::method(&v_words, "add", &[v_word.clone()], &[])?;
            }
        }
    }
    return Ok(V::Bool(rt::meets(&v_words, &rt::g(n::G_PLANNING_KEYS))?));
}
static SIG__about_planning: rt::Sig = rt::Sig { name: "_about_planning", params: &["entry"], positional: 1, vararg: false, kwarg: false };

pub fn _the_clauses(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_detail = a[0].clone();
    return Ok(V::list({ let mut l23: Vec<V> = Vec::new();
    for x24 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 18 /* ,\\s*|;\\s*|\\s+and\\s+ */).clone(), v_detail.clone()], &[])?)? {
    let v_part = x24;
    if !rt::truthy(&rt::method(&v_part, "strip", &[rt::k(K + 19 /*  .; */).clone()], &[])?) { continue; }
    l23.push(rt::method(&v_part, "strip", &[rt::k(K + 19 /*  .; */).clone()], &[])?);
    }
l23 }));
}
static SIG__the_clauses: rt::Sig = rt::Sig { name: "_the_clauses", params: &["detail"], positional: 1, vararg: false, kwarg: false };

/// The clause of a sentence that names the part asked about, else the first clause.
pub fn _the_step(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_detail = a[0].clone();
    let mut v_wanted = a[1].clone();
    let mut v_first_only = a[2].clone();
    let mut v_clauses = V::Undef;
    let mut v_best = V::Undef;
    let mut v_best_hit = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_hit = V::Undef;
    if rt::truthy(&v_first_only) {
        v_clauses = self::_the_clauses(&[v_detail.clone()])?;
        return Ok(if rt::truthy(&v_clauses) { rt::index(&v_clauses, &V::Int(0))? } else { rt::method(&v_detail, "strip", &[rt::k(K + 20 /*  . */).clone()], &[])? });
    }
    let p25_0 = V::None;
    let p25_1 = V::Int(0);
    v_best = p25_0;
    v_best_hit = p25_1;
    'l27: for x26 in rt::iter(&self::_the_clauses(&[v_detail.clone()])?)? {
        v_clause = x26;
        v_hit = V::int(rt::len(&rt::bit_and(&v_wanted, &self::_part_words(&[v_clause.clone()])?)?)?);
        if rt::gt(&v_hit, &v_best_hit)? {
            let p28_0 = v_clause.clone();
            let p28_1 = v_hit.clone();
            v_best = p28_0;
            v_best_hit = p28_1;
        }
    }
    v_clauses = self::_the_clauses(&[v_detail.clone()])?;
    return Ok({ let o29 = v_best.clone(); if rt::truthy(&o29) { o29 } else { if rt::truthy(&v_clauses) { rt::index(&v_clauses, &V::Int(0))? } else { rt::method(&v_detail, "strip", &[rt::k(K + 20 /*  . */).clone()], &[])? } } });
}
static SIG__the_step: rt::Sig = rt::Sig { name: "_the_step", params: &["detail", "wanted", "first_only"], positional: 3, vararg: false, kwarg: false };

/// The opening step of the paragraph, said as a step rather than as the paragraph again.
///
/// "what do i do first" after "Work out how many nights you have first, then give each place at
/// least three of them: a base with day trips beats a list of cities..." wants the first thing to
/// do, and the opening sentence handed back is the paragraph they have just read - word for word,
/// so the arbiter takes it for a repeat and nobody answers the question. The first step of that
/// sentence, in front of a word that says it is the start, is both.
pub fn _the_first_step(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_step = V::Undef;
    let mut v_part = V::Undef;
    v_text = rt::method(&rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::str(&{ let o30 = v_sentence.clone(); if rt::truthy(&o30) { o30 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?, "rstrip", &[rt::k(K + 21 /* . */).clone()], &[])?;
    if !rt::truthy(&v_text) {
        return Ok(V::None);
    }
    v_parts = V::list({ let mut l31: Vec<V> = Vec::new();
    for x32 in rt::iter(&rt::method(&rt::g(n::G__A_CLAUSE_BREAK), "split", &[v_text.clone()], &[])?)? {
    let v_part = x32;
    if !rt::truthy(&rt::strip(&v_part)?) { continue; }
    l31.push(rt::strip(&v_part)?);
    }
l31 });
    v_step = rt::k(K + 0 /*  */).clone();
    'l34: for x33 in rt::iter(&v_parts)? {
        v_part = x33;
        v_step = if rt::truthy(&v_step) { rt::add(&rt::add(&v_step, rt::k(K + 22 /* ,  */))?, &v_part)? } else { v_part.clone() };
        if rt::ge(&V::int(rt::len(&rt::split(&v_step)?)?), &V::Int(4))? {
            break 'l34;
        }
    }
    if !rt::truthy(&v_step) {
        return Ok(V::None);
    }
    if rt::ge(&V::int(rt::len(&rt::split(&v_step)?)?), &V::int(rt::len(&rt::split(&v_text)?)?))? {
        v_step = v_text.clone();
    }
    return Ok(rt::add(&rt::add(&rt::add(rt::k(K + 23 /* Start with this:  */), &rt::lower(&rt::index(&v_step, &V::Int(0))?)?)?, &rt::slice(&v_step, &V::Int(1), &V::None, &V::None)?)?, rt::k(K + 21 /* . */))?);
}
static SIG__the_first_step: rt::Sig = rt::Sig { name: "_the_first_step", params: &["sentence"], positional: 1, vararg: false, kwarg: false };

/// A span heading with its step, short enough not to be the paragraph read out again.
///
/// The heading is the answer to "when should i book" and to "how long will it take": the step
/// alone is "a week out", and the whole sentence is the sentence they have just read.
pub fn _a_countdown_step(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_head = a[0].clone();
    let mut v_detail = a[1].clone();
    let mut v_wanted = a[2].clone();
    let mut v_about_the_start = a[3].clone();
    let mut v_step = V::Undef;
    let mut v_said = V::Undef;
    v_step = self::_the_step(&[v_detail.clone(), v_wanted.clone(), v_about_the_start.clone()])?;
    if !rt::truthy(&v_step) {
        return Ok(V::None);
    }
    v_said = rt::add(&rt::method(&rt::strip(&v_head)?, "rstrip", &[rt::k(K + 24 /* : */).clone()], &[])?, &if !rt::truthy(&v_about_the_start) { rt::k(K + 24 /* : */).clone() } else { rt::k(K + 25 /*  is when to start: */).clone() })?;
    return Ok(rt::add(&rt::add(&rt::add(&rt::add(&v_said, rt::k(K + 5 /*   */))?, &rt::lower(&rt::index(&v_step, &V::Int(0))?)?)?, &rt::slice(&v_step, &V::Int(1), &V::None, &V::None)?)?, rt::k(K + 21 /* . */))?);
}
static SIG__a_countdown_step: rt::Sig = rt::Sig { name: "_a_countdown_step", params: &["head", "detail", "wanted", "about_the_start"], positional: 4, vararg: false, kwarg: false };

/// True when the line names something the paragraph itself never mentions.
pub fn _another_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_wanted = a[0].clone();
    let mut v_said_words = a[1].clone();
    return Ok(V::Bool({ let mut r35 = false;
    'g35: for x36 in rt::iter(&v_wanted)? {
    let v_word = x36;
    if (!rt::contains(&rt::g(n::G__ASK_WORDS), &v_word)? && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(3))? && !rt::contains(&v_said_words, &v_word)?) { r35 = true; break 'g35; }
    }
r35 }));
}
static SIG__another_thing: rt::Sig = rt::Sig { name: "_another_thing", params: &["wanted", "said_words"], positional: 2, vararg: false, kwarg: false };

pub fn _part_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::set({ let mut t37 = rt::Set::default();
    for x38 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 26 /* [a-z']+ */).clone(), rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o39 = v_text.clone(); if rt::truthy(&o39) { o39 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?], &[])?)? {
    let v_word = x38;
    if !(!rt::contains(&rt::g(n::G__PART_WORDS), &v_word)? && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))?) { continue; }
    let y37 = v_word.clone();
    rt::set_put(&mut t37, y37)?;
    }
t37 }));
}
static SIG__part_words: rt::Sig = rt::Sig { name: "_part_words", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the person's line was a plan announced or a question about planning one.
pub fn _was_a_plan(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_clean = V::Undef;
    v_clean = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o40 = v_line.clone(); if rt::truthy(&o40) { o40 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_clean) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::index(&self::_implied(&[v_clean.clone()])?, &V::Int(0))?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__PLAN_ASK), "search", &[v_clean.clone()], &[])?)));
}
static SIG__was_a_plan: rt::Sig = rt::Sig { name: "_was_a_plan", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The sentence of the plan answer this line asks about, or None.
///
/// Only the turn straight after the announcement, and only while the paragraph the store gave is
/// still the last reply: the whole paragraph has just been read, so a question about one part of
/// it wants that sentence and not the paragraph again (which would be the same words twice) and
/// not a search hedge either.
pub fn follow_up(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_said = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_announced = V::Undef;
    let mut v_told = V::Undef;
    let mut v_whole = V::Undef;
    let mut v_wanted = V::Undef;
    let mut v_sentences = V::Undef;
    let mut v_head = V::Undef;
    let mut v_colon = V::Undef;
    let mut v_detail = V::Undef;
    let mut v_span = V::Undef;
    let mut v_opening = V::Undef;
    let mut v_asked_about = V::Undef;
    let mut v_best = V::Undef;
    let mut v_best_hit = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_words = V::Undef;
    let mut v_hit = V::Undef;
    if (!rt::isa(&v_memory, &[B::dict]) || !rt::isa(&v_text, &[B::str])) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_CALENDAR_NOW), "match", &[rt::method(&rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&v_text)?], &[])?, "strip", &[rt::k(K + 27 /*  .!?;, */).clone()], &[])?], &[])?) {
        return Ok(V::None);
    }
    v_turns = rt::get(&v_memory, rt::k(K + 28 /* turns */))?;
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns) || !rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict])) {
        return Ok(V::None);
    }
    v_last = rt::index(&v_turns, &V::Int(-1))?;
    v_said = rt::k(K + 0 /*  */).clone();
    v_reply = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o41 = rt::get(&v_last, rt::k(K + 29 /* bot */))?; if rt::truthy(&o41) { o41 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    v_kept = rt::get(&v_memory, rt::k(K + 30 /* plan_answer */))?;
    if (rt::isa(&v_kept, &[B::dict]) && rt::truthy(&self::_was_a_plan(&[rt::get(&v_kept, rt::k(K + 31 /* user */))?])?)) {
        v_announced = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o42 = rt::get(&v_kept, rt::k(K + 31 /* user */))?; if rt::truthy(&o42) { o42 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
        if (rt::truthy(&v_announced) && rt::eq(&v_announced, &rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o43 = rt::get(&v_last, rt::k(K + 31 /* user */))?; if rt::truthy(&o43) { o43 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?)) {
            v_said = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::str(&{ let o44 = rt::get(&v_kept, rt::k(K + 32 /* text */))?; if rt::truthy(&o44) { o44 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
        }
    }
    if !rt::truthy(&v_said) {
        v_told = rt::get(&v_memory, rt::k(K + 33 /* entry_answer */))?;
        v_said = rt::str(&{ let o45 = rt::get(&{ let o47 = v_told.clone(); if rt::truthy(&o47) { o47 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 32 /* text */))?; if rt::truthy(&o45) { o45 } else { rt::k(K + 0 /*  */).clone() } });
        v_whole = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&v_said)?)?], &[])?;
        if (!rt::truthy(&v_said) || !rt::truthy(&v_reply) || !(rt::contains(&v_reply, &rt::slice(&v_whole, &V::None, &V::Int(60), &V::None)?)? || rt::contains(&v_whole, &rt::slice(&v_reply, &V::None, &V::Int(60), &V::None)?)?)) {
            return Ok(V::None);
        }
        if (!rt::eq_str(&rt::get(&v_last, rt::k(K + 35 /* module */))?, "memory_store") && !rt::truthy(&self::_was_a_plan(&[rt::get(&v_last, rt::k(K + 31 /* user */))?])?)) {
            return Ok(V::None);
        }
    }
    if !(rt::truthy(&rt::method(&rt::method(&v_text, "rstrip", &[], &[])?, "endswith", &[rt::k(K + 36 /* ? */).clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__ASKING), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_FIRST_ASK), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_wanted = self::_part_words(&[v_text.clone()])?;
    v_sentences = V::list({ let mut l48: Vec<V> = Vec::new();
    for x49 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 37 /* (?<=[.!?])\\s+ */).clone(), v_said.clone()], &[])?)? {
    let v_part = x49;
    if !rt::truthy(&rt::strip(&v_part)?) { continue; }
    l48.push(rt::strip(&v_part)?);
    }
l48 });
    if (rt::truthy(&rt::method(&rt::g(n::G__A_FIRST_ASK), "search", &[v_text.clone()], &[])?) && !rt::truthy(&self::_another_thing(&[rt::sub(&v_wanted, &rt::g(n::G__ORDER_WORDS))?, self::_part_words(&[v_said.clone()])?])?)) {
        let w50 = if rt::truthy(&v_sentences) { rt::method(&rt::index(&v_sentences, &V::Int(0))?, "partition", &[rt::k(K + 24 /* : */).clone()], &[])? } else { rt::k(K + 38).clone() };
        let u50 = rt::unpack(&w50, 3)?;
        v_head = u50[0].clone();
        v_colon = u50[1].clone();
        v_detail = u50[2].clone();
        if (rt::truthy(&v_colon) && rt::truthy(&rt::method(&rt::g(n::G__SPAN_HEAD), "search", &[v_head.clone()], &[])?) && rt::truthy(&rt::strip(&v_detail)?)) {
            return Ok(self::_a_countdown_step(&[v_head.clone(), v_detail.clone(), rt::b(B::set, &[], &[])?, V::Bool(false)])?);
        }
        return Ok(if rt::truthy(&v_sentences) { self::_the_first_step(&[rt::index(&v_sentences, &V::Int(0))?])? } else { V::None });
    }
    if !rt::truthy(&v_wanted) {
        return Ok(V::None);
    }
    let w51 = if rt::truthy(&v_sentences) { rt::method(&rt::index(&v_sentences, &V::Int(0))?, "partition", &[rt::k(K + 24 /* : */).clone()], &[])? } else { rt::k(K + 38).clone() };
    let u51 = rt::unpack(&w51, 3)?;
    v_head = u51[0].clone();
    v_colon = u51[1].clone();
    v_detail = u51[2].clone();
    v_span = V::Bool((rt::truthy(&v_colon) && rt::truthy(&rt::method(&rt::g(n::G__SPAN_HEAD), "search", &[v_head.clone()], &[])?)));
    v_opening = V::None;
    v_asked_about = V::list(vec![]);
    if (rt::truthy(&v_colon) && rt::truthy(&rt::strip(&v_detail)?)) {
        v_opening = rt::add(&rt::method(&rt::index(&rt::strip(&v_detail)?, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&rt::strip(&v_detail)?, &V::Int(1), &V::None, &V::None)?)?;
        let _ = rt::method(&v_asked_about, "append", &[V::tuple(vec![v_opening.clone(), rt::bit_or(&self::_part_words(&[v_detail.clone()])?, &self::_part_words(&[v_head.clone()])?)?])], &[])?;
    }
    let z52 = V::list({ let mut l53: Vec<V> = Vec::new();
    for x54 in rt::iter(&rt::slice(&v_sentences, &V::Int(1), &V::None, &V::None)?)? {
    let v_sentence = x54;
    l53.push(V::tuple(vec![v_sentence.clone(), self::_part_words(&[v_sentence.clone()])?]));
    }
l53 });
    rt::iadd(&mut v_asked_about, &z52)?;
    let p55_0 = V::None;
    let p55_1 = V::Int(0);
    v_best = p55_0;
    v_best_hit = p55_1;
    'l57: for x56 in rt::iter(&v_asked_about)? {
        let w58 = x56;
        let u58 = rt::unpack(&w58, 2)?;
        v_sentence = u58[0].clone();
        v_words = u58[1].clone();
        if rt::truthy(&rt::method(&v_reply, "startswith", &[rt::slice(&rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&v_sentence)?)?], &[])?, &V::None, &V::Int(40), &V::None)?], &[])?) {
            continue 'l57;
        }
        v_hit = V::int(rt::len(&rt::bit_and(&v_wanted, &v_words)?)?);
        if (rt::truthy(&v_hit) && (rt::is_none(&v_best) || rt::ge(&v_hit, &v_best_hit)?)) {
            let p59_0 = v_sentence.clone();
            let p59_1 = v_hit.clone();
            v_best = p59_0;
            v_best_hit = p59_1;
        }
    }
    if rt::is_none(&v_best) {
        if (rt::truthy(&v_span) && rt::truthy(&rt::method(&rt::g(n::G__A_LENGTH_ASK), "search", &[v_text.clone()], &[])?) && !rt::truthy(&self::_another_thing(&[v_wanted.clone(), self::_part_words(&[v_said.clone()])?])?)) {
            return Ok(self::_a_countdown_step(&[v_head.clone(), v_detail.clone(), v_wanted.clone(), V::Bool(true)])?);
        }
        return Ok(V::None);
    }
    if (rt::eq(&v_best, &v_opening) && rt::truthy(&v_span)) {
        return Ok(self::_a_countdown_step(&[v_head.clone(), v_detail.clone(), v_wanted.clone(), V::Bool(rt::truthy(&rt::method(&rt::g(n::G__A_LENGTH_ASK), "search", &[v_text.clone()], &[])?))])?);
    }
    return Ok(v_best.clone());
}
static SIG_follow_up: rt::Sig = rt::Sig { name: "follow_up", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_lookup, rt::import_from(crate::knowledge::ID, "lookup")?);
    rt::gset(n::G_understand, rt::import_from(crate::understanding::ID, "understand")?);
    rt::gset(n::G_CALENDAR_NOW, rt::import_from(crate::memory::when::ID, "CALENDAR_NOW")?);
    rt::gset(n::G__SELF, rt::k(K + 39 /* ^(?:(?:so|ok|okay|and|also|well|right|hmm)[, ]+)* */).clone());
    rt::gset(n::G__WHO, rt::k(K + 40).clone());
    rt::gset(n::G__PLANNING, rt::pattern(&rt::add(&rt::add(&rt::g_checked(n::G__SELF, "_SELF")?, &rt::g_checked(n::G__WHO, "_WHO")?)?, rt::k(K + 41))?, &V::Int(2))?);
    rt::gset(n::G__MOVING, rt::pattern(&rt::add(&rt::add(&rt::g_checked(n::G__SELF, "_SELF")?, &rt::g_checked(n::G__WHO, "_WHO")?)?, rt::k(K + 42))?, &V::Int(2))?);
    rt::gset(n::G__MARRYING, rt::pattern(&rt::add(&rt::add(&rt::g_checked(n::G__SELF, "_SELF")?, &rt::g_checked(n::G__WHO, "_WHO")?)?, rt::k(K + 43 /* \\s+getting married\\b */))?, &V::Int(2))?);
    rt::gset(n::G__NEW_JOB, rt::pattern(&rt::add(&rt::g_checked(n::G__SELF, "_SELF")?, rt::k(K + 44))?, &V::Int(2))?);
    rt::gset(n::G__WORK_WHEN, rt::pattern(&rt::add(&rt::add(rt::k(K + 45 /* ^\\s*(?:(?:on|by)\\s+(?:the\\s+)?(?:\\d+|first|last| */), &rt::method(rt::k(K + 46 /* | */), "join", &[rt::k(K + 47).clone()], &[])?)?, rt::k(K + 48))?, &V::Int(2))?);
    rt::gset(n::G__a_first_day, rt::def(&SIG__a_first_day, vec![], self::_a_first_day));
    rt::gset(n::G__ASK_FOR, V::tuple(vec![V::tuple(vec![rt::getattr(&rt::g_checked(n::G__MARRYING, "_MARRYING")?, "search")?, rt::k(K + 49 /* how do i plan a wedding */).clone()]), V::tuple(vec![rt::getattr(&rt::g_checked(n::G__MOVING, "_MOVING")?, "search")?, rt::k(K + 50 /* what do i need to do to move house */).clone()]), V::tuple(vec![rt::g(n::G__a_first_day), rt::k(K + 51 /* first day at a new job */).clone()])]));
    rt::gset(n::G__ASKING, rt::pattern(rt::k(K + 52), &V::Int(2))?);
    rt::gset(n::G__TURNED, rt::pattern(rt::k(K + 53 /* \\bbut\\b|\\bthough\\b|\\bexcept\\b|\\bonly\\b|\\bhowever\\b */), &V::Int(2))?);
    rt::gset(n::G__DENIED, rt::pattern(rt::k(K + 54), &V::Int(2))?);
    rt::gset(n::G__ABOUT_A_DEATH, rt::pattern(rt::k(K + 55), &V::Int(2))?);
    rt::gset(n::G_as_question, rt::def(&SIG_as_question, vec![], self::as_question));
    rt::gset(n::G__implied, rt::def(&SIG__implied, vec![], self::_implied));
    rt::gset(n::G__the_reply, rt::def(&SIG__the_reply, vec![], self::_the_reply));
    rt::gset(n::G_answer, rt::def(&SIG_answer, vec![V::Undef, V::None], self::answer));
    rt::gset(n::G_PLANNING_KEYS, rt::b(B::frozenset, &[rt::split(rt::k(K + 56))?], &[])?);
    rt::gset(n::G__about_planning, rt::def(&SIG__about_planning, vec![], self::_about_planning));
    rt::gset(n::G__PART_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 57))?], &[])?);
    rt::gset(n::G__A_LENGTH_ASK, rt::pattern(rt::k(K + 58), &V::Int(2))?);
    rt::gset(n::G__SPAN_HEAD, rt::pattern(&rt::add(&rt::add(rt::k(K + 59 /* \\b(?: */), &rt::method(rt::k(K + 46 /* | */), "join", &[rt::k(K + 60).clone()], &[])?)?, rt::k(K + 61))?, &V::Int(2))?);
    rt::gset(n::G__the_clauses, rt::def(&SIG__the_clauses, vec![], self::_the_clauses));
    rt::gset(n::G__the_step, rt::def(&SIG__the_step, vec![V::Undef, V::Undef, V::Bool(false)], self::_the_step));
    rt::gset(n::G__A_CLAUSE_BREAK, rt::pattern(rt::k(K + 62 /* (?:,|;|\\s-\\s|:\\s) */), &V::Int(0))?);
    rt::gset(n::G__the_first_step, rt::def(&SIG__the_first_step, vec![], self::_the_first_step));
    rt::gset(n::G__a_countdown_step, rt::def(&SIG__a_countdown_step, vec![], self::_a_countdown_step));
    rt::gset(n::G__ASK_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 63))?], &[])?);
    rt::gset(n::G__another_thing, rt::def(&SIG__another_thing, vec![], self::_another_thing));
    rt::gset(n::G__A_FIRST_ASK, rt::pattern(rt::k(K + 64), &V::Int(2))?);
    rt::gset(n::G__ORDER_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 65))?], &[])?);
    rt::gset(n::G__part_words, rt::def(&SIG__part_words, vec![], self::_part_words));
    rt::gset(n::G__was_a_plan, rt::def(&SIG__was_a_plan, vec![], self::_was_a_plan));
    rt::gset(n::G__PLAN_ASK, rt::pattern(rt::k(K + 66), &V::Int(0))?);
    rt::gset(n::G_follow_up, rt::def(&SIG_follow_up, vec![], self::follow_up));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
