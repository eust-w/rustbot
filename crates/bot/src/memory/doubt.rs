//! Generated from `bot/memory/doubt.py` by tools/py2rs.py.
//!
//! A line that takes issue with the answer just given is answered about that answer.
//!
//! A person who says the bot's own last sentence makes no sense is not shrugging at the weather and
//! is not upset about something of their own: they are asking for it again, or they think it is
//! wrong. Nothing in the line names a thing of its own, so no knowledge entry can answer it, and
//! every fallback pool on main read it as a shrug or as bad news about the person:
//!
//!     that makes no sense        -> "Fair enough."
//!     that doesnt make sense     -> "I'm listening - say more if it helps."
//!     youre not making sense     -> "Thanks for telling me - I'm here if you want to dig into any
//!                                   of that."
//!     that cant be right         -> "Got it. Is there anything you'd like a hand with?"
//!     youre confusing me         -> "Got it. Is there anything you'd like a hand with?"
//!
//! Each one says the bot heard nothing, when the person has just said the bot's paragraph did not
//! land. The reading here is deliberately narrow, because the same words are ordinary inside a
//! sentence about something else: "it doesnt make sense to buy new" is a line about buying new and
//! "that makes no sense, the council said they would ring" is a line about the council. Only a doubt
//! that is *what the line says*, bar a little chatter after it, is read here.
//!
//! Two things are told apart, because they want different answers. A line that says the answer is
//! *wrong* ("that cant be right", "are you sure") is conceding nothing of the person's: the bot says
//! where it got it, since the person has already pointed at what they doubt. A line that says it is
//! *unclear* ("i dont follow", "youre confusing me") is the bot's paragraph failing, so the bot owns
//! that ("That is on me") rather than sending the person away to say it better - the fault is the
//! sentence the bot chose, not the person's words.
//!
//! Where the bot has a real answer it can hand back plainer, it does that instead of asking which
//! bit: "i dont follow" after the egg card wants the first move again in fewer words, and
//! `bot/memory/meant.py` already knows how to do that. Its "nothing of mine to go back over yet" is
//! not a hand-back, so that is left to the pool.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 312;
const K: u32 = 57008;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 25074;
    pub const G_pick: u32 = 25075;
    pub const G_meant: u32 = 25076;
    pub const G_DOUBTS_THE_ANSWER: u32 = 25077;
    pub const G_SAYS_THE_ANSWER_IS_WRONG: u32 = 25078;
    pub const G_DOUBT_TAIL: u32 = 25079;
    pub const G_UNCLEAR_ANSWER: u32 = 25080;
    pub const G_DOUBTING: u32 = 25081;
    pub const G__MEANT_LEADS: u32 = 25082;
    pub const G_SHORTEST_ANSWER: u32 = 25083;
    pub const G_MOST_WORDS_IN_A_DOUBT: u32 = 25084;
    pub const G__the_answer_just_given: u32 = 25085;
    pub const G_the_doubt: u32 = 25086;
    pub const G_reply_for: u32 = 25087;
}


/// The bot's own last line, or "" when there is none in this conversation yet.
pub fn _the_answer_just_given(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_turns = rt::get(&v_memory, rt::k(K + 1 /* turns */))?;
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_last = rt::index(&v_turns, &V::Int(-1))?;
    return Ok(if rt::isa(&v_last, &[B::dict]) { rt::str(&{ let o1 = rt::get(&v_last, rt::k(K + 2 /* bot */))?; if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } }) } else { rt::k(K + 0 /*  */).clone() });
}
static SIG__the_answer_just_given: rt::Sig = rt::Sig { name: "_the_answer_just_given", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Whether the line doubts the bot's own last answer: "wrong", "unclear", or None.
///
/// Only when the bot has said something to doubt: a first line of "that makes no sense" is a
/// person with nothing in front of them, and the pools for that are elsewhere.
pub fn the_doubt(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_line = V::Undef;
    let mut v_words = V::Undef;
    let mut v_hit = V::Undef;
    let mut v_found = V::Undef;
    let mut v_tail = V::Undef;
    v_said = self::_the_answer_just_given(&[v_memory.clone()])?;
    if rt::lt(&V::int(rt::len(&rt::strip(&v_said)?)?), &rt::g(n::G_SHORTEST_ANSWER))? {
        return Ok(V::None);
    }
    v_line = rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::str(&{ let o2 = v_text.clone(); if rt::truthy(&o2) { o2 } else { rt::k(K + 0 /*  */).clone() } }))?, "replace", &[rt::k(K + 4 /* ’ */).clone(), rt::k(K + 5 /* ' */).clone()], &[])?)?], &[])?;
    v_words = rt::split(&v_line)?;
    if (!rt::truthy(&v_words) || rt::gt(&V::int(rt::len(&v_words)?), &rt::g(n::G_MOST_WORDS_IN_A_DOUBT))?) {
        return Ok(V::None);
    }
    v_hit = V::None;
    'l4: for x3 in rt::iter(&rt::method(&rt::g(n::G_DOUBTS_THE_ANSWER), "finditer", &[v_line.clone()], &[])?)? {
        v_found = x3;
        v_tail = rt::method(&rt::slice(&v_line, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?, "strip", &[rt::k(K + 6 /*  .,!?;:- */).clone()], &[])?;
        if { let mut r5 = true;
        'g5: for x6 in rt::iter(&rt::split(&v_tail)?)? {
        let v_word = x6;
        if !rt::contains(&rt::g(n::G_DOUBT_TAIL), &v_word)? { r5 = false; break 'g5; }
        }
r5 } {
            v_hit = v_found.clone();
        }
    }
    if !rt::truthy(&v_hit) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_SAYS_THE_ANSWER_IS_WRONG), "search", &[v_line.clone()], &[])?) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 7 /* \\bsense\\b */).clone(), v_line.clone(), V::Int(2)], &[])?)) {
        return Ok(rt::k(K + 8 /* wrong */).clone());
    }
    return Ok(rt::k(K + 9 /* unclear */).clone());
}
static SIG_the_doubt: rt::Sig = rt::Sig { name: "the_doubt", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The reply to a line that doubts the bot's own answer, or None for every other line.
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_kind = V::Undef;
    let mut v_line = V::Undef;
    let mut v_plainer = V::Undef;
    v_kind = self::the_doubt(&[v_text.clone(), v_memory.clone()])?;
    if rt::is_none(&v_kind) {
        return Ok(V::None);
    }
    v_line = rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::str(&{ let o7 = v_text.clone(); if rt::truthy(&o7) { o7 } else { rt::k(K + 0 /*  */).clone() } }))?, "replace", &[rt::k(K + 4 /* ’ */).clone(), rt::k(K + 5 /* ' */).clone()], &[])?)?], &[])?;
    if rt::eq_str(&v_kind, "wrong") {
        return Ok(crate::compose::pick(&[rt::g(n::G_DOUBTING), v_memory.clone(), v_line.clone()])?);
    }
    v_plainer = if rt::isa(&v_memory, &[B::dict]) { crate::memory::meant::answer_for(&[v_line.clone(), v_memory.clone()])? } else { V::None };
    if (rt::truthy(&v_plainer) && rt::truthy(&rt::method(&rt::lower(&v_plainer)?, "startswith", &[rt::g(n::G__MEANT_LEADS)], &[])?)) {
        return Ok(V::None);
    }
    return Ok(crate::compose::pick(&[rt::g(n::G_UNCLEAR_ANSWER), v_memory.clone(), v_line.clone()])?);
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_meant, rt::import_from(crate::memory::ID, "meant")?);
    rt::gset(n::G_DOUBTS_THE_ANSWER, rt::pattern(rt::k(K + 10), &V::Int(2))?);
    rt::gset(n::G_SAYS_THE_ANSWER_IS_WRONG, rt::pattern(rt::k(K + 11), &V::Int(2))?);
    rt::gset(n::G_DOUBT_TAIL, rt::b(B::frozenset, &[rt::split(rt::k(K + 12))?], &[])?);
    rt::gset(n::G_UNCLEAR_ANSWER, rt::k(K + 13).clone());
    rt::gset(n::G_DOUBTING, rt::k(K + 14).clone());
    rt::gset(n::G__MEANT_LEADS, rt::b(B::tuple, &[rt::b(B::sorted, &[rt::generator({ let mut l8: Vec<V> = Vec::new();
    for x9 in rt::iter(&rt::add(&rt::g_checked(crate::memory::meant::n::G_REPEAT_LEADS, "REPEAT_LEADS")?, &rt::g_checked(crate::memory::meant::n::G_LEADS, "LEADS")?)?)? {
    let v_lead = x9;
    l8.push(rt::lower(&rt::strip(&rt::index(&rt::method(&v_lead, "split", &[rt::k(K + 15 /* { */).clone(), V::Int(1)], &[])?, &V::Int(0))?)?)?);
    }
l8 })], &[])?], &[])?);
    rt::gset(n::G_SHORTEST_ANSWER, V::Int(40));
    rt::gset(n::G_MOST_WORDS_IN_A_DOUBT, V::Int(9));
    rt::gset(n::G__the_answer_just_given, rt::def(&SIG__the_answer_just_given, vec![], self::_the_answer_just_given));
    rt::gset(n::G_the_doubt, rt::def(&SIG_the_doubt, vec![], self::the_doubt));
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![], self::reply_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
