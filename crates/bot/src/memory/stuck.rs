//! Generated from `bot/memory/stuck.py` by tools/py2rs.py.
//!
//! Where to start, when the person says they don't know and the hard thing is already on the table.
//!
//!     my wife left me        -> That sounds rough. If you want, I can help you think through ...
//!     i dont know what to do -> Got it. Is there anything you'd like a hand with?
//!
//! The second line names nothing new: it carries the first one over. The stock nod answers it with
//! "is there anything you'd like a hand with", which is exactly what the person has just said they
//! cannot do, and it would fit any message in the conversation. What they are asking for is the next
//! step, and the only thing that can say what the next step is, is the line before it - which the
//! store keeps in memory["turns"]. So this reads that line and answers with the first thing a friend
//! would say to that kind of news: money has dates, a death has paperwork and none of it is today, a
//! diagnosis has a question for the doctor.
//!
//! Only the line that carries nothing of its own comes here, and only when the turn before it was one
//! of those kinds. Anything else returns None, so "i dont know what to do with my life" still reaches
//! the direction pool in bot/compose/fallback.py, which is written for it.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 380;
const K: u32 = 63760;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 30323;
    pub const G_reads_as_bad_news: u32 = 30324;
    pub const G_topics: u32 = 30325;
    pub const G__NOTHING_ELSE: u32 = 30326;
    pub const G__STATE_SOURCE: u32 = 30327;
    pub const G__STATE: u32 = 30328;
    pub const G__LEADS: u32 = 30329;
    pub const G__ASK_BODY: u32 = 30330;
    pub const G_STUCK: u32 = 30331;
    pub const G_AN_ASK_AT_THE_END: u32 = 30332;
    pub const G_REACTION_FRAME: u32 = 30333;
    pub const G_NAMES_A_THING: u32 = 30334;
    pub const G__a_reaction_to_what_was_said: u32 = 30335;
    pub const G_the_ask_in: u32 = 30336;
    pub const G__DEATH: u32 = 30337;
    pub const G__AN_OBJECT: u32 = 30338;
    pub const G__ENDING: u32 = 30339;
    pub const G__JOB: u32 = 30340;
    pub const G__OWED: u32 = 30341;
    pub const G__MONEY: u32 = 30342;
    pub const G__SKINT: u32 = 30343;
    pub const G__ILLNESS: u32 = 30344;
    pub const G__FEELING: u32 = 30345;
    pub const G__FLAT: u32 = 30346;
    pub const G__PLAN: u32 = 30347;
    pub const G__MAKING: u32 = 30348;
    pub const G__SELF: u32 = 30349;
    pub const G_DEATH: u32 = 30350;
    pub const G_ENDING: u32 = 30351;
    pub const G_JOB: u32 = 30352;
    pub const G_MONEY: u32 = 30353;
    pub const G_ILLNESS: u32 = 30354;
    pub const G_FEELING: u32 = 30355;
    pub const G_PLAN: u32 = 30356;
    pub const G_SELF: u32 = 30357;
    pub const G_HARD: u32 = 30358;
    pub const G__ANIMAL: u32 = 30359;
    pub const G_PET_LOSS: u32 = 30360;
    pub const G_EMERGENCY: u32 = 30361;
    pub const G_URGENT_ALREADY_GIVEN: u32 = 30362;
    pub const G_FIRST_SENTENCE: u32 = 30363;
    pub const G_A_CONDITION_IN_FRONT: u32 = 30364;
    pub const G_FIRST_LINE: u32 = 30365;
    pub const G__opens_with_an_emergency: u32 = 30366;
    pub const G_the_advice_was_to_get_seen: u32 = 30367;
    pub const G_POOLS: u32 = 30368;
    pub const G_pool: u32 = 30369;
    pub const G_DOING: u32 = 30370;
    pub const G__the_answer_gave_a_step: u32 = 30371;
    pub const G__not_said_again: u32 = 30372;
    pub const G__START_ASK: u32 = 30373;
    pub const G__before: u32 = 30374;
}


/// Whether a clause in front of the ask is only the person's reaction to the last turn.
pub fn _a_reaction_to_what_was_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_lead = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_found = V::Undef;
    v_text = rt::method(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o1 = v_lead.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?, "strip", &[rt::k(K + 2 /*  ,;:.!?-— */).clone()], &[])?;
    if !rt::truthy(&v_text) {
        return Ok(V::Bool(false));
    }
    v_found = rt::method(&rt::g(n::G_REACTION_FRAME), "match", &[v_text.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_NAMES_A_THING), "search", &[rt::method(&v_found, "group", &[rt::k(K + 3 /* about */).clone()], &[])?], &[])?)));
}
static SIG__a_reaction_to_what_was_said: rt::Sig = rt::Sig { name: "_a_reaction_to_what_was_said", params: &["lead"], positional: 1, vararg: false, kwarg: false };

/// The ask in the line: the whole of it, or the ask at the end of a reaction to the last turn.
///
/// "" when the line is not a stuck ask at all, which is most lines.
pub fn the_ask_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_low = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_found = V::Undef;
    let mut v_lead = V::Undef;
    v_text = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o2 = v_low.clone(); if rt::truthy(&o2) { o2 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    if rt::truthy(&rt::method(&rt::g(n::G_STUCK), "match", &[v_text.clone()], &[])?) {
        return Ok(v_text.clone());
    }
    v_found = rt::method(&rt::g(n::G_AN_ASK_AT_THE_END), "search", &[v_text.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_lead = rt::method(&rt::slice(&v_text, &V::None, &rt::method(&v_found, "start", &[], &[])?, &V::None)?, "strip", &[rt::k(K + 2 /*  ,;:.!?-— */).clone()], &[])?;
    if (rt::truthy(&v_lead) && !rt::truthy(&self::_a_reaction_to_what_was_said(&[v_lead.clone()])?)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    return Ok(rt::method(&rt::method(&v_found, "group", &[V::Int(0)], &[])?, "strip", &[rt::k(K + 2 /*  ,;:.!?-— */).clone()], &[])?);
}
static SIG_the_ask_in: rt::Sig = rt::Sig { name: "the_ask_in", params: &["low"], positional: 1, vararg: false, kwarg: false };

/// Whether the reply's first sentence is the emergency, said without a condition on it.
pub fn _opens_with_an_emergency(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    let mut v_end = V::Undef;
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o3 = v_reply.clone(); if rt::truthy(&o3) { o3 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    v_found = rt::method(&rt::g(n::G_EMERGENCY), "search", &[v_said.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::Bool(false));
    }
    v_end = rt::method(&rt::g(n::G_FIRST_SENTENCE), "search", &[v_said.clone()], &[])?;
    if (rt::truthy(&v_end) && rt::ge(&rt::method(&v_found, "start", &[], &[])?, &rt::method(&v_end, "end", &[], &[])?)?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_A_CONDITION_IN_FRONT), "search", &[rt::slice(&v_said, &V::None, &rt::method(&v_found, "start", &[], &[])?, &V::None)?], &[])?)));
}
static SIG__opens_with_an_emergency: rt::Sig = rt::Sig { name: "_opens_with_an_emergency", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// Whether the bot's last reply opened by telling them to get seen today.
///
/// A reply that says "ring 111" or "go to A&E" in its first sentence has already given the step,
/// and a line that asks where to start after it is asking about everything else. Read from the
/// last thing the bot said, so a chat that never reached one of those answers is untouched.
pub fn the_advice_was_to_get_seen(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 4 /* turns */))? } else { V::None };
    'l6: for x4 in rt::iter(&rt::b(B::reversed, &[{ let o5 = v_turns.clone(); if rt::truthy(&o5) { o5 } else { V::list(vec![]) } }], &[])?)? {
        v_turn = x4;
        if (rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::strip(&rt::str(&{ let o7 = rt::get(&v_turn, rt::k(K + 5 /* bot */))?; if rt::truthy(&o7) { o7 } else { rt::k(K + 1 /*  */).clone() } }))?)) {
            return Ok(self::_opens_with_an_emergency(&[rt::str(&rt::index(&v_turn, rt::k(K + 5 /* bot */))?)])?);
        }
    }
    return Ok(V::Bool(false));
}
static SIG_the_advice_was_to_get_seen: rt::Sig = rt::Sig { name: "the_advice_was_to_get_seen", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The pool of next steps for a stuck line, or None when the line is not that or nothing hard
/// came before it.
pub fn pool(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_low = V::Undef;
    let mut v_ask = V::Undef;
    let mut v_before = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_replies = V::Undef;
    v_low = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::str(&{ let o8 = v_text.clone(); if rt::truthy(&o8) { o8 } else { rt::k(K + 1 /*  */).clone() } }))?, "replace", &[rt::k(K + 6 /* ’ */).clone(), rt::k(K + 7 /* ' */).clone()], &[])?)?], &[])?;
    v_ask = self::the_ask_in(&[v_low.clone()])?;
    if !rt::truthy(&v_ask) {
        return Ok(V::None);
    }
    v_before = self::_before(&[v_memory.clone()])?;
    if !rt::truthy(&v_before) {
        if rt::truthy(&rt::method(&rt::g(n::G__START_ASK), "match", &[v_ask.clone()], &[])?) {
            return Ok(self::_not_said_again(&[rt::g(n::G_HARD), v_memory.clone()])?);
        }
        if rt::truthy(&rt::method(&rt::g(n::G__STATE), "match", &[v_low.clone()], &[])?) {
            return Ok(V::None);
        }
        return Ok(self::_not_said_again(&[rt::g(n::G_FIRST_LINE), v_memory.clone()])?);
    }
    if rt::truthy(&self::the_advice_was_to_get_seen(&[v_memory.clone()])?) {
        return Ok(self::_not_said_again(&[rt::g(n::G_URGENT_ALREADY_GIVEN), v_memory.clone()])?);
    }
    'l10: for x9 in rt::iter(&rt::g(n::G_POOLS))? {
        let w11 = x9;
        let u11 = rt::unpack(&w11, 2)?;
        v_pattern = u11[0].clone();
        v_replies = u11[1].clone();
        if (rt::is(&v_pattern, &rt::g(n::G__PLAN)) && rt::truthy(&rt::method(&rt::g(n::G__MAKING), "search", &[v_before.clone()], &[])?)) {
            continue 'l10;
        }
        if (rt::is(&v_pattern, &rt::g(n::G__PLAN)) && rt::truthy(&rt::method(&rt::g(n::G__SELF), "search", &[v_before.clone()], &[])?)) {
            if rt::truthy(&self::_the_answer_gave_a_step(&[v_memory.clone()])?) {
                continue 'l10;
            }
            return Ok(self::_not_said_again(&[rt::g(n::G_SELF), v_memory.clone()])?);
        }
        if rt::truthy(&rt::method(&v_pattern, "search", &[v_before.clone()], &[])?) {
            if (rt::is(&v_pattern, &rt::g(n::G__DEATH)) && rt::truthy(&rt::method(&rt::g(n::G__ANIMAL), "search", &[v_before.clone()], &[])?)) {
                continue 'l10;
            }
            return Ok(self::_not_said_again(&[v_replies.clone(), v_memory.clone()])?);
        }
    }
    if rt::truthy(&crate::compose::badnews::reads_as_bad_news(&[v_before.clone()])?) {
        return Ok(self::_not_said_again(&[rt::g(n::G_HARD), v_memory.clone()])?);
    }
    return Ok(V::None);
}
static SIG_pool: rt::Sig = rt::Sig { name: "pool", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether the bot's last reply already told the person something to do.
pub fn _the_answer_gave_a_step(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_said = V::Undef;
    let mut v_turn = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 4 /* turns */))? } else { V::None };
    v_said = rt::k(K + 1 /*  */).clone();
    'l14: for x12 in rt::iter(&rt::b(B::reversed, &[{ let o13 = v_turns.clone(); if rt::truthy(&o13) { o13 } else { V::list(vec![]) } }], &[])?)? {
        v_turn = x12;
        if (rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::strip(&rt::str(&{ let o15 = rt::get(&v_turn, rt::k(K + 5 /* bot */))?; if rt::truthy(&o15) { o15 } else { rt::k(K + 1 /*  */).clone() } }))?)) {
            v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&rt::index(&v_turn, rt::k(K + 5 /* bot */))?))?)?], &[])?;
            break 'l14;
        }
    }
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::b(B::re_search, &[rt::k(K + 8 /* \\d */).clone(), v_said.clone()], &[])?) || rt::contains(&v_said, rt::k(K + 9 /* : */))?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r16 = false;
    'g16: for x17 in rt::iter(&rt::slice(&rt::b(B::re_findall, &[rt::k(K + 10 /* [a-z']+ */).clone(), v_said.clone()], &[])?, &V::None, &V::Int(6), &V::None)?)? {
    let v_w = x17;
    if rt::contains(&rt::g(n::G_DOING), &v_w)? { r16 = true; break 'g16; }
    }
r16 }));
}
static SIG__the_answer_gave_a_step: rt::Sig = rt::Sig { name: "_the_answer_gave_a_step", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The pool with the steps the bot has already said in the last few turns pushed back.
///
/// "im drained" is answered "give yourself half an hour doing nothing before the next thing", and
/// the stuck line after it was answered with the same half hour: two turns, one idea. The step
/// that shares most of its words with what the bot just said goes to the back, and the freshest
/// one comes first; nothing is dropped, because a repeated step is still better than the nod.
pub fn _not_said_again(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_replies = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_said = V::Undef;
    let mut v_written = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 4 /* turns */))? } else { V::None };
    v_said = rt::join(rt::k(K + 0 /*   */), { let mut l18: Vec<V> = Vec::new();
    for x19 in rt::iter(&rt::slice(&{ let o20 = v_turns.clone(); if rt::truthy(&o20) { o20 } else { V::list(vec![]) } }, &V::Int(-4), &V::None, &V::None)?)? {
    let v_turn = x19;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l18.push(rt::lower(&rt::str(&{ let o21 = rt::get(&v_turn, rt::k(K + 5 /* bot */))?; if rt::truthy(&o21) { o21 } else { rt::k(K + 1 /*  */).clone() } }))?);
    }
l18 })?;
    if !rt::truthy(&v_said) {
        return Ok(v_replies.clone());
    }
    v_written = { static SIG: rt::Sig = rt::Sig { name: "written", params: &["reply"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_said = v_said.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_shared = V::Undef;
    v_words = V::list({ let mut l22: Vec<V> = Vec::new();
    for x23 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 10 /* [a-z']+ */).clone(), rt::lower(&v_reply)?], &[])?)? {
    let v_w = x23;
    if !(rt::gt(&V::int(rt::len(&v_w)?), &V::Int(3))? && !rt::contains(&rt::g(crate::memory::topics::n::G_STOPWORDS), &v_w)?) { continue; }
    l22.push(v_w.clone());
    }
l22 });
    v_shared = rt::b(B::sum, &[rt::generator({ let mut l24: Vec<V> = Vec::new();
    for x25 in rt::iter(&v_words)? {
    let v_w = x25;
    if !rt::contains(&v_said, &rt::method(&v_w, "rstrip", &[rt::k(K + 11 /* s */).clone()], &[])?)? { continue; }
    l24.push(V::Int(1));
    }
l24 })], &[])?;
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::ge(&v_shared, &V::Int(3))? && rt::ge(&rt::div(&v_shared, &V::int(rt::len(&v_words)?))?, &V::Float(0.35))?)));
}) };
    return Ok(rt::b(B::tuple, &[rt::b(B::sorted, &[v_replies.clone()], &[("key", v_written.clone())])?], &[])?);
}
static SIG__not_said_again: rt::Sig = rt::Sig { name: "_not_said_again", params: &["replies", "memory"], positional: 2, vararg: false, kwarg: false };

/// The line before this one, cleaned, or '' when there is none.
pub fn _before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 4 /* turns */))? } else { V::None };
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_last = rt::index(&v_turns, &V::Int(-1))?;
    if !rt::isa(&v_last, &[B::dict]) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::str(&{ let o26 = rt::get(&v_last, rt::k(K + 12 /* user */))?; if rt::truthy(&o26) { o26 } else { rt::k(K + 1 /*  */).clone() } }))?, "replace", &[rt::k(K + 6 /* ’ */).clone(), rt::k(K + 7 /* ' */).clone()], &[])?)?], &[])?);
}
static SIG__before: rt::Sig = rt::Sig { name: "_before", params: &["memory"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_reads_as_bad_news, rt::import_from(crate::compose::badnews::ID, "reads_as_bad_news")?);
    rt::gset(n::G_topics, rt::import_from(crate::memory::ID, "topics")?);
    rt::gset(n::G__NOTHING_ELSE, rt::k(K + 13 /* (?:\\s+(?:now|next|anymore|any more|at all))? */).clone());
    rt::gset(n::G__STATE_SOURCE, rt::k(K + 14).clone());
    rt::gset(n::G__STATE, rt::pattern(&rt::add(&rt::add(rt::k(K + 15 /* ^\\W*(?: */), &rt::g_checked(n::G__STATE_SOURCE, "_STATE_SOURCE")?)?, rt::k(K + 16 /* )\\s*(?:\\?|\\.|!)*\\s*$ */))?, &V::Int(0))?);
    rt::gset(n::G__LEADS, rt::k(K + 17).clone());
    rt::gset(n::G__ASK_BODY, rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 18), &rt::g_checked(n::G__NOTHING_ELSE, "_NOTHING_ELSE")?)?, rt::k(K + 19))?, &rt::g_checked(n::G__NOTHING_ELSE, "_NOTHING_ELSE")?)?, rt::k(K + 20))?, &rt::g_checked(n::G__NOTHING_ELSE, "_NOTHING_ELSE")?)?, rt::k(K + 21))?, &rt::g_checked(n::G__NOTHING_ELSE, "_NOTHING_ELSE")?)?, rt::k(K + 22 /* |what\\s+(?:do|should|shall|can|could)\\s+(?:i|we)\\s+do */))?, &rt::g_checked(n::G__NOTHING_ELSE, "_NOTHING_ELSE")?)?, rt::k(K + 23 /* |what\\s+(?:am|are)\\s+(?:i|we)\\s+supposed\\s+to\\s+do */))?, &rt::g_checked(n::G__NOTHING_ELSE, "_NOTHING_ELSE")?)?, rt::k(K + 24 /* |(?: */))?, &rt::g_checked(n::G__STATE_SOURCE, "_STATE_SOURCE")?)?, rt::k(K + 25 /* )) */))?);
    rt::gset(n::G_STUCK, rt::pattern(&rt::add(&rt::add(&rt::add(rt::k(K + 26 /* ^\\W* */), &rt::g_checked(n::G__LEADS, "_LEADS")?)?, &rt::g_checked(n::G__ASK_BODY, "_ASK_BODY")?)?, rt::k(K + 27 /* \\s*(?:\\?|\\.|!)*\\s*$ */))?, &V::Int(0))?);
    rt::gset(n::G_AN_ASK_AT_THE_END, rt::pattern(&rt::add(&rt::add(&rt::add(rt::k(K + 28 /* (?:^|[\\s,;:.!?\\u2014-]+) */), &rt::g_checked(n::G__LEADS, "_LEADS")?)?, &rt::g_checked(n::G__ASK_BODY, "_ASK_BODY")?)?, rt::k(K + 27 /* \\s*(?:\\?|\\.|!)*\\s*$ */))?, &V::Int(0))?);
    rt::gset(n::G_REACTION_FRAME, rt::pattern(rt::k(K + 29), &V::Int(2))?);
    rt::gset(n::G_NAMES_A_THING, rt::pattern(rt::k(K + 30), &V::Int(2))?);
    rt::gset(n::G__a_reaction_to_what_was_said, rt::def(&SIG__a_reaction_to_what_was_said, vec![], self::_a_reaction_to_what_was_said));
    rt::gset(n::G_the_ask_in, rt::def(&SIG_the_ask_in, vec![], self::the_ask_in));
    rt::gset(n::G__DEATH, rt::pattern(rt::k(K + 31), &V::Int(0))?);
    rt::gset(n::G__AN_OBJECT, rt::k(K + 32).clone());
    rt::gset(n::G__ENDING, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 33 /* \\b(?:left me */), &rt::g_checked(n::G__AN_OBJECT, "_AN_OBJECT")?)?, rt::k(K + 34 /* |walked out|threw me out|kicked me out|(?:broke|split) up */))?, &rt::g_checked(n::G__AN_OBJECT, "_AN_OBJECT")?)?, rt::k(K + 35))?, &V::Int(0))?);
    rt::gset(n::G__JOB, rt::pattern(rt::k(K + 36), &V::Int(0))?);
    rt::gset(n::G__OWED, rt::k(K + 37).clone());
    rt::gset(n::G__MONEY, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 38 /* \\b(?:in debt|arrears|behind on  */), &rt::g_checked(n::G__OWED, "_OWED")?)?, rt::k(K + 39 /* |behind with  */))?, &rt::g_checked(n::G__OWED, "_OWED")?)?, rt::k(K + 40))?, &V::Int(0))?);
    rt::gset(n::G__SKINT, rt::pattern(rt::k(K + 41), &V::Int(0))?);
    rt::gset(n::G__ILLNESS, rt::pattern(rt::k(K + 42), &V::Int(0))?);
    rt::gset(n::G__FEELING, rt::pattern(rt::k(K + 43), &V::Int(0))?);
    rt::gset(n::G__FLAT, rt::pattern(rt::k(K + 44), &V::Int(0))?);
    rt::gset(n::G__PLAN, rt::pattern(rt::k(K + 45), &V::Int(0))?);
    rt::gset(n::G__MAKING, rt::pattern(rt::k(K + 46), &V::Int(0))?);
    rt::gset(n::G__SELF, rt::pattern(rt::k(K + 47), &V::Int(0))?);
    rt::gset(n::G_DEATH, rt::k(K + 48).clone());
    rt::gset(n::G_ENDING, rt::k(K + 49).clone());
    rt::gset(n::G_JOB, rt::k(K + 50).clone());
    rt::gset(n::G_MONEY, rt::k(K + 51).clone());
    rt::gset(n::G_ILLNESS, rt::k(K + 52).clone());
    rt::gset(n::G_FEELING, rt::k(K + 53).clone());
    rt::gset(n::G_PLAN, rt::k(K + 54).clone());
    rt::gset(n::G_SELF, rt::k(K + 55).clone());
    rt::gset(n::G_HARD, rt::k(K + 56).clone());
    rt::gset(n::G__ANIMAL, rt::pattern(rt::k(K + 57), &V::Int(0))?);
    rt::gset(n::G_PET_LOSS, rt::k(K + 58).clone());
    rt::gset(n::G_EMERGENCY, rt::pattern(rt::k(K + 59), &V::Int(2))?);
    rt::gset(n::G_URGENT_ALREADY_GIVEN, rt::k(K + 60).clone());
    rt::gset(n::G_FIRST_SENTENCE, rt::pattern(rt::k(K + 61 /* [.!?](?:\\s|$) */), &V::Int(0))?);
    rt::gset(n::G_A_CONDITION_IN_FRONT, rt::pattern(rt::k(K + 62 /* \\b(?:if|unless|when|whether|in case)\\b */), &V::Int(2))?);
    rt::gset(n::G_FIRST_LINE, rt::k(K + 63).clone());
    rt::gset(n::G__opens_with_an_emergency, rt::def(&SIG__opens_with_an_emergency, vec![], self::_opens_with_an_emergency));
    rt::gset(n::G_the_advice_was_to_get_seen, rt::def(&SIG_the_advice_was_to_get_seen, vec![], self::the_advice_was_to_get_seen));
    rt::gset(n::G_POOLS, V::tuple(vec![V::tuple(vec![rt::g_checked(n::G__DEATH, "_DEATH")?, rt::g_checked(n::G_DEATH, "DEATH")?]), V::tuple(vec![rt::g_checked(n::G__ENDING, "_ENDING")?, rt::g_checked(n::G_ENDING, "ENDING")?]), V::tuple(vec![rt::g_checked(n::G__JOB, "_JOB")?, rt::g_checked(n::G_JOB, "JOB")?]), V::tuple(vec![rt::g_checked(n::G__MONEY, "_MONEY")?, rt::g_checked(n::G_MONEY, "MONEY")?]), V::tuple(vec![rt::g_checked(n::G__SKINT, "_SKINT")?, rt::g_checked(n::G_MONEY, "MONEY")?]), V::tuple(vec![rt::g_checked(n::G__ILLNESS, "_ILLNESS")?, rt::g_checked(n::G_ILLNESS, "ILLNESS")?]), V::tuple(vec![rt::g_checked(n::G__FEELING, "_FEELING")?, rt::g_checked(n::G_FEELING, "FEELING")?]), V::tuple(vec![rt::g_checked(n::G__FLAT, "_FLAT")?, rt::g_checked(n::G_FEELING, "FEELING")?]), V::tuple(vec![rt::g_checked(n::G__PLAN, "_PLAN")?, rt::g_checked(n::G_PLAN, "PLAN")?])]));
    rt::gset(n::G_pool, rt::def(&SIG_pool, vec![], self::pool));
    rt::gset(n::G_DOING, rt::b(B::frozenset, &[rt::split(rt::k(K + 64))?], &[])?);
    rt::gset(n::G__the_answer_gave_a_step, rt::def(&SIG__the_answer_gave_a_step, vec![], self::_the_answer_gave_a_step));
    rt::gset(n::G__not_said_again, rt::def(&SIG__not_said_again, vec![], self::_not_said_again));
    rt::gset(n::G__START_ASK, rt::pattern(rt::k(K + 65), &V::Int(2))?);
    rt::gset(n::G__before, rt::def(&SIG__before, vec![], self::_before));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
