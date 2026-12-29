//! Generated from `bot/memory/warmth.py` by tools/py2rs.py.
//!
//! How the person talks to the bot itself: warmth, and the line that says it is no help.
//!
//! A chat is a two-way thing, and now and then the line is *about* the conversation rather than
//! about the day: "i love you", "i like you", "youre my favourite", or the other way, "youre not
//! helping", "you dont get it", "youre useless". None of it asks for anything, so the pools that
//! answer an acknowledgement gave it a shrug - "i love you" got "Fair enough.", and "youre not
//! helping" got the same one - which reads as a bot agreeing that it is no help. The store's ack
//! pool cannot answer them either: it says the line back ("Noted: i love you"), and a line said to
//! the bot is not a fact about the person.
//!
//! Two things make the reply fit:
//!
//! * only the whole line counts. "i love your advice" and "i love this recipe" have the same
//!   opening, and they are praise of an answer or a fact about a thing, which other readers answer.
//!   So every shape here is anchored at both ends, with nothing left over but the softeners people
//!   put on affection ("so much", "lots", "really", "tbh").
//! * the bot stays honest about what it is. "i love you" gets a warm line that is fond of the chat
//!   and not a promise of a feeling a program cannot have, and the same line is not used twice
//!   running (bot.compose.pick, seeded on the line).
//!
//! The cross half is the same reading with the opposite sign: someone whose answer missed, or who
//! is fed up with talking to a machine. It says what went wrong and offers the next try, which is
//! all a friend can do - never a defence of the last answer, and never a lecture about being kind
//! to a bot.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 395;
const K: u32 = 65452;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 31830;
    pub const G_pick: u32 = 31831;
    pub const G_history: u32 = 31832;
    pub const G__SOFT_LEAD: u32 = 31833;
    pub const G__NO_LEAD: u32 = 31834;
    pub const G__SOFT_TAIL: u32 = 31835;
    pub const G__TIME_TAIL: u32 = 31836;
    pub const G__LOVE: u32 = 31837;
    pub const G__LIKE: u32 = 31838;
    pub const G__FAVOURITE: u32 = 31839;
    pub const G__APPRECIATE: u32 = 31840;
    pub const G__ON_FORM: u32 = 31841;
    pub const G__GOT_IT_WRONG: u32 = 31842;
    pub const G__THE_WRONG_THING: u32 = 31843;
    pub const G__NOT_WHAT_I_MEANT: u32 = 31844;
    pub const G__MIXED_UP: u32 = 31845;
    pub const G__THE_OTHER_ONE: u32 = 31846;
    pub const G__NO_NOT_THAT: u32 = 31847;
    pub const G__BARE_WRONG: u32 = 31848;
    pub const G__MACHINE: u32 = 31849;
    pub const G_PRAISED_REPLIES: u32 = 31850;
    pub const G_MACHINE_REPLIES: u32 = 31851;
    pub const G_WARM_REPLIES: u32 = 31852;
    pub const G__NO_HELP: u32 = 31853;
    pub const G__WRONG: u32 = 31854;
    pub const G__INVENTED: u32 = 31855;
    pub const G_FIRST_LINE_REPLIES: u32 = 31856;
    pub const G_FIRST_LINE_READING: u32 = 31857;
    pub const G__nothing_said_before: u32 = 31858;
    pub const G__a_complaint_reply: u32 = 31859;
    pub const G_MISSED_REPLIES: u32 = 31860;
    pub const G__MISS_TAIL: u32 = 31861;
    pub const G__OFF_THE_ASK: u32 = 31862;
    pub const G__NO_ANSWER: u32 = 31863;
    pub const G__REPEATED: u32 = 31864;
    pub const G__TOLD_BEFORE: u32 = 31865;
    pub const G__MUDDLED: u32 = 31866;
    pub const G_MISSED_ASK_REPLIES: u32 = 31867;
    pub const G_REPEATED_REPLIES: u32 = 31868;
    pub const G_TOLD_BEFORE_REPLIES: u32 = 31869;
    pub const G_MUDDLED_REPLIES: u32 = 31870;
    pub const G_WRONG_REPLIES: u32 = 31871;
    pub const G__BACK_TO_SOMETHING: u32 = 31872;
    pub const G__nothing_said_yet: u32 = 31873;
    pub const G__TYPED_SHORT: u32 = 31874;
    pub const G__YOUR_NOT: u32 = 31875;
    pub const G_reply: u32 = 31876;
}


/// True on the first line of a conversation: there is nothing earlier to answer about.
pub fn _nothing_said_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turn = V::Undef;
    'l3: for x1 in rt::iter(&{ let o2 = rt::get(&v_memory, rt::k(K + 0 /* turns */))?; if rt::truthy(&o2) { o2 } else { V::list(vec![]) } })? {
        v_turn = x1;
        if rt::truthy(&rt::strip(&rt::str(&{ let o4 = rt::get(&{ let o6 = v_turn.clone(); if rt::truthy(&o6) { o6 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* user */))?; if rt::truthy(&o4) { o4 } else { rt::k(K + 1 /*  */).clone() } }))?) {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool(true));
}
static SIG__nothing_said_before: rt::Sig = rt::Sig { name: "_nothing_said_before", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// A reply to a complaint about the conversation, and a first-line one when there is no
/// conversation yet to have complained about.
pub fn _a_complaint_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_pool = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_text = a[2].clone();
    let mut v_first = a[3].clone();
    if !rt::truthy(&self::_nothing_said_before(&[v_memory.clone()])?) {
        return Ok(crate::compose::pick(&[v_pool.clone(), v_memory.clone(), rt::str(&{ let o7 = v_text.clone(); if rt::truthy(&o7) { o7 } else { rt::k(K + 1 /*  */).clone() } })])?);
    }
    return Ok(crate::compose::pick(&[{ let o8 = v_first.clone(); if rt::truthy(&o8) { o8 } else { rt::g(n::G_FIRST_LINE_REPLIES) } }, v_memory.clone(), rt::str(&{ let o9 = v_text.clone(); if rt::truthy(&o9) { o9 } else { rt::k(K + 1 /*  */).clone() } })])?);
}
static SIG__a_complaint_reply: rt::Sig = rt::Sig { name: "_a_complaint_reply", params: &["pool", "memory", "text", "first"], positional: 4, vararg: false, kwarg: false };

/// True on the first line of a chat, where there is no earlier turn to answer about.
pub fn _nothing_said_yet(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    return Ok(V::Bool(!rt::truthy(&crate::memory::history::an_earlier_turn(&[v_memory.clone(), rt::default(crate::memory::history::n::G_an_earlier_turn, 1)])?)));
}
static SIG__nothing_said_yet: rt::Sig = rt::Sig { name: "_nothing_said_yet", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// A reply to warmth said to the bot, or to being told it missed - else None.
pub fn reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_nothing_before_it = V::Undef;
    let mut v_first = V::Undef;
    v_clean = rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::str(&{ let o10 = v_text.clone(); if rt::truthy(&o10) { o10 } else { rt::k(K + 1 /*  */).clone() } }))?, "replace", &[rt::k(K + 4 /* ’ */).clone(), rt::k(K + 5 /* ' */).clone()], &[])?)?], &[])?;
    v_clean = rt::join(rt::k(K + 3 /*   */), { let mut l11: Vec<V> = Vec::new();
    for x12 in rt::iter(&rt::split(&v_clean)?)? {
    let v_word = x12;
    l11.push(rt::method(&rt::g(n::G__TYPED_SHORT), "get", &[v_word.clone(), v_word.clone()], &[])?);
    }
l11 })?;
    v_clean = rt::method(&rt::g(n::G__YOUR_NOT), "sub", &[rt::k(K + 6 /* youre \\1 */).clone(), v_clean.clone()], &[])?;
    v_clean = rt::method(&v_clean, "strip", &[rt::k(K + 7 /*  \t */).clone()], &[])?;
    if (!rt::truthy(&v_clean) || rt::gt(&V::int(rt::len(&rt::split(&v_clean)?)?), &V::Int(8))?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__LOVE), "match", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__LIKE), "match", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__FAVOURITE), "match", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__APPRECIATE), "match", &[v_clean.clone()], &[])?)) {
        return Ok(crate::compose::pick(&[rt::g(n::G_WARM_REPLIES), v_memory.clone(), rt::str(&{ let o13 = v_text.clone(); if rt::truthy(&o13) { o13 } else { rt::k(K + 1 /*  */).clone() } })])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__ON_FORM), "match", &[v_clean.clone()], &[])?) {
        return Ok(crate::compose::pick(&[rt::g(n::G_PRAISED_REPLIES), v_memory.clone(), rt::str(&{ let o14 = v_text.clone(); if rt::truthy(&o14) { o14 } else { rt::k(K + 1 /*  */).clone() } })])?);
    }
    v_nothing_before_it = V::Bool(!{ let mut r15 = false;
    'g15: for x16 in rt::iter(&{ let o17 = rt::get(&v_memory, rt::k(K + 0 /* turns */))?; if rt::truthy(&o17) { o17 } else { V::list(vec![]) } })? {
    let v_turn = x16;
    if rt::truthy(&rt::strip(&rt::str(&{ let o18 = rt::get(&{ let o20 = v_turn.clone(); if rt::truthy(&o20) { o20 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* user */))?; if rt::truthy(&o18) { o18 } else { rt::k(K + 1 /*  */).clone() } }))?) { r15 = true; break 'g15; }
    }
r15 });
    if (!rt::truthy(&v_nothing_before_it) && (rt::truthy(&rt::method(&rt::g(n::G__GOT_IT_WRONG), "match", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__THE_WRONG_THING), "match", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__NOT_WHAT_I_MEANT), "match", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__MIXED_UP), "match", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__THE_OTHER_ONE), "match", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__NO_NOT_THAT), "match", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__BARE_WRONG), "match", &[v_clean.clone()], &[])?))) {
        return Ok(crate::compose::pick(&[rt::g(n::G_WRONG_REPLIES), v_memory.clone(), rt::str(&{ let o21 = v_text.clone(); if rt::truthy(&o21) { o21 } else { rt::k(K + 1 /*  */).clone() } })])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__MACHINE), "match", &[v_clean.clone()], &[])?) {
        return Ok(crate::compose::pick(&[rt::g(n::G_MACHINE_REPLIES), v_memory.clone(), rt::str(&{ let o22 = v_text.clone(); if rt::truthy(&o22) { o22 } else { rt::k(K + 1 /*  */).clone() } })])?);
    }
    v_first = self::_nothing_said_yet(&[v_memory.clone()])?;
    if (rt::truthy(&v_first) && (rt::truthy(&rt::method(&rt::g(n::G__BACK_TO_SOMETHING), "match", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__TOLD_BEFORE), "match", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__REPEATED), "match", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__OFF_THE_ASK), "match", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__NO_ANSWER), "match", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__MUDDLED), "match", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__WRONG), "match", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__INVENTED), "match", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__NO_HELP), "match", &[v_clean.clone()], &[])?))) {
        return Ok(crate::compose::pick(&[rt::g(n::G_FIRST_LINE_REPLIES), v_memory.clone(), rt::str(&{ let o23 = v_text.clone(); if rt::truthy(&o23) { o23 } else { rt::k(K + 1 /*  */).clone() } })])?);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__WRONG), "match", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__INVENTED), "match", &[v_clean.clone()], &[])?)) {
        return Ok(crate::compose::pick(&[rt::g(n::G_WRONG_REPLIES), v_memory.clone(), rt::str(&{ let o24 = v_text.clone(); if rt::truthy(&o24) { o24 } else { rt::k(K + 1 /*  */).clone() } })])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__NO_HELP), "match", &[v_clean.clone()], &[])?) {
        return Ok(self::_a_complaint_reply(&[rt::g(n::G_MISSED_REPLIES), v_memory.clone(), v_text.clone(), V::None])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__REPEATED), "match", &[v_clean.clone()], &[])?) {
        return Ok(self::_a_complaint_reply(&[rt::g(n::G_REPEATED_REPLIES), v_memory.clone(), v_text.clone(), V::None])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__TOLD_BEFORE), "match", &[v_clean.clone()], &[])?) {
        return Ok(self::_a_complaint_reply(&[rt::g(n::G_TOLD_BEFORE_REPLIES), v_memory.clone(), v_text.clone(), V::None])?);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__OFF_THE_ASK), "match", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__NO_ANSWER), "match", &[v_clean.clone()], &[])?)) {
        return Ok(self::_a_complaint_reply(&[rt::g(n::G_MISSED_ASK_REPLIES), v_memory.clone(), v_text.clone(), V::None])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__MUDDLED), "match", &[v_clean.clone()], &[])?) {
        return Ok(self::_a_complaint_reply(&[rt::g(n::G_MUDDLED_REPLIES), v_memory.clone(), v_text.clone(), rt::g(n::G_FIRST_LINE_READING)])?);
    }
    return Ok(V::None);
}
static SIG_reply: rt::Sig = rt::Sig { name: "reply", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_history, rt::import_from(crate::memory::ID, "history")?);
    rt::gset(n::G__SOFT_LEAD, rt::k(K + 8).clone());
    rt::gset(n::G__NO_LEAD, rt::k(K + 9 /* (?:(?:no+|nah|nope)(?:,)? )? */).clone());
    rt::gset(n::G__SOFT_TAIL, rt::k(K + 10).clone());
    rt::gset(n::G__TIME_TAIL, rt::k(K + 11).clone());
    rt::gset(n::G__LOVE, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 12 /* ^ */), &rt::g_checked(n::G__SOFT_LEAD, "_SOFT_LEAD")?)?, rt::k(K + 13))?, &rt::g_checked(n::G__SOFT_TAIL, "_SOFT_TAIL")?)?, rt::k(K + 14 /* $ */))?, &V::Int(0))?);
    rt::gset(n::G__LIKE, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 12 /* ^ */), &rt::g_checked(n::G__SOFT_LEAD, "_SOFT_LEAD")?)?, rt::k(K + 15))?, &rt::g_checked(n::G__SOFT_TAIL, "_SOFT_TAIL")?)?, rt::k(K + 14 /* $ */))?, &V::Int(0))?);
    rt::gset(n::G__FAVOURITE, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 12 /* ^ */), &rt::g_checked(n::G__SOFT_LEAD, "_SOFT_LEAD")?)?, rt::k(K + 16))?, &rt::g_checked(n::G__SOFT_TAIL, "_SOFT_TAIL")?)?, rt::k(K + 14 /* $ */))?, &V::Int(0))?);
    rt::gset(n::G__APPRECIATE, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 12 /* ^ */), &rt::g_checked(n::G__SOFT_LEAD, "_SOFT_LEAD")?)?, rt::k(K + 17))?, &rt::g_checked(n::G__SOFT_TAIL, "_SOFT_TAIL")?)?, rt::k(K + 14 /* $ */))?, &V::Int(0))?);
    rt::gset(n::G__ON_FORM, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 12 /* ^ */), &rt::g_checked(n::G__SOFT_LEAD, "_SOFT_LEAD")?)?, rt::k(K + 18))?, &rt::g_checked(n::G__TIME_TAIL, "_TIME_TAIL")?)?, &rt::g_checked(n::G__SOFT_TAIL, "_SOFT_TAIL")?)?, rt::k(K + 14 /* $ */))?, &V::Int(0))?);
    rt::gset(n::G__GOT_IT_WRONG, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 12 /* ^ */), &rt::g_checked(n::G__SOFT_LEAD, "_SOFT_LEAD")?)?, rt::k(K + 19))?, &rt::g_checked(n::G__SOFT_TAIL, "_SOFT_TAIL")?)?, rt::k(K + 14 /* $ */))?, &V::Int(0))?);
    rt::gset(n::G__THE_WRONG_THING, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 12 /* ^ */), &rt::g_checked(n::G__SOFT_LEAD, "_SOFT_LEAD")?)?, rt::k(K + 20))?, &rt::g_checked(n::G__SOFT_TAIL, "_SOFT_TAIL")?)?, rt::k(K + 14 /* $ */))?, &V::Int(0))?);
    rt::gset(n::G__NOT_WHAT_I_MEANT, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 12 /* ^ */), &rt::g_checked(n::G__SOFT_LEAD, "_SOFT_LEAD")?)?, rt::k(K + 21))?, &rt::g_checked(n::G__SOFT_TAIL, "_SOFT_TAIL")?)?, rt::k(K + 14 /* $ */))?, &V::Int(0))?);
    rt::gset(n::G__MIXED_UP, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 12 /* ^ */), &rt::g_checked(n::G__SOFT_LEAD, "_SOFT_LEAD")?)?, rt::k(K + 22))?, &rt::g_checked(n::G__SOFT_TAIL, "_SOFT_TAIL")?)?, rt::k(K + 14 /* $ */))?, &V::Int(0))?);
    rt::gset(n::G__THE_OTHER_ONE, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 12 /* ^ */), &rt::g_checked(n::G__SOFT_LEAD, "_SOFT_LEAD")?)?, rt::k(K + 23))?, &rt::g_checked(n::G__SOFT_TAIL, "_SOFT_TAIL")?)?, rt::k(K + 14 /* $ */))?, &V::Int(0))?);
    rt::gset(n::G__NO_NOT_THAT, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 12 /* ^ */), &rt::g_checked(n::G__SOFT_LEAD, "_SOFT_LEAD")?)?, rt::k(K + 24 /* (?:no|nope|nah),? (?:not|no) (?:that|this) one */))?, &rt::g_checked(n::G__SOFT_TAIL, "_SOFT_TAIL")?)?, rt::k(K + 14 /* $ */))?, &V::Int(0))?);
    rt::gset(n::G__BARE_WRONG, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 12 /* ^ */), &rt::g_checked(n::G__SOFT_LEAD, "_SOFT_LEAD")?)?, rt::k(K + 25 /* wrong(?: again| then| still)? */))?, &rt::g_checked(n::G__SOFT_TAIL, "_SOFT_TAIL")?)?, rt::k(K + 14 /* $ */))?, &V::Int(0))?);
    rt::gset(n::G__MACHINE, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 12 /* ^ */), &rt::g_checked(n::G__SOFT_LEAD, "_SOFT_LEAD")?)?, rt::k(K + 26))?, &rt::g_checked(n::G__SOFT_TAIL, "_SOFT_TAIL")?)?, rt::k(K + 14 /* $ */))?, &V::Int(0))?);
    rt::gset(n::G_PRAISED_REPLIES, rt::k(K + 27).clone());
    rt::gset(n::G_MACHINE_REPLIES, rt::k(K + 28).clone());
    rt::gset(n::G_WARM_REPLIES, rt::k(K + 29).clone());
    rt::gset(n::G__NO_HELP, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 12 /* ^ */), &rt::g_checked(n::G__SOFT_LEAD, "_SOFT_LEAD")?)?, rt::k(K + 30))?, &rt::g_checked(n::G__TIME_TAIL, "_TIME_TAIL")?)?, &rt::g_checked(n::G__SOFT_TAIL, "_SOFT_TAIL")?)?, rt::k(K + 14 /* $ */))?, &V::Int(0))?);
    rt::gset(n::G__WRONG, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 12 /* ^ */), &rt::g_checked(n::G__SOFT_LEAD, "_SOFT_LEAD")?)?, &rt::g_checked(n::G__NO_LEAD, "_NO_LEAD")?)?, rt::k(K + 31))?, &rt::g_checked(n::G__SOFT_TAIL, "_SOFT_TAIL")?)?, rt::k(K + 14 /* $ */))?, &V::Int(0))?);
    rt::gset(n::G__INVENTED, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 12 /* ^ */), &rt::g_checked(n::G__SOFT_LEAD, "_SOFT_LEAD")?)?, rt::k(K + 32))?, &rt::g_checked(n::G__SOFT_TAIL, "_SOFT_TAIL")?)?, rt::k(K + 14 /* $ */))?, &V::Int(0))?);
    rt::gset(n::G_FIRST_LINE_REPLIES, rt::k(K + 33).clone());
    rt::gset(n::G_FIRST_LINE_READING, rt::k(K + 34).clone());
    rt::gset(n::G__nothing_said_before, rt::def(&SIG__nothing_said_before, vec![], self::_nothing_said_before));
    rt::gset(n::G__a_complaint_reply, rt::def(&SIG__a_complaint_reply, vec![V::Undef, V::Undef, V::Undef, V::None], self::_a_complaint_reply));
    rt::gset(n::G_MISSED_REPLIES, rt::k(K + 35).clone());
    rt::gset(n::G__MISS_TAIL, rt::add(rt::k(K + 36), &rt::g_checked(n::G__SOFT_TAIL, "_SOFT_TAIL")?)?);
    rt::gset(n::G__OFF_THE_ASK, rt::pattern(&rt::add(&rt::add(&rt::add(rt::k(K + 12 /* ^ */), &rt::g_checked(n::G__SOFT_LEAD, "_SOFT_LEAD")?)?, rt::k(K + 37))?, &rt::g_checked(n::G__MISS_TAIL, "_MISS_TAIL")?)?, &V::Int(0))?);
    rt::gset(n::G__NO_ANSWER, rt::pattern(&rt::add(&rt::add(&rt::add(rt::k(K + 12 /* ^ */), &rt::g_checked(n::G__SOFT_LEAD, "_SOFT_LEAD")?)?, rt::k(K + 38))?, &rt::g_checked(n::G__MISS_TAIL, "_MISS_TAIL")?)?, &V::Int(0))?);
    rt::gset(n::G__REPEATED, rt::pattern(&rt::add(&rt::add(&rt::add(rt::k(K + 12 /* ^ */), &rt::g_checked(n::G__SOFT_LEAD, "_SOFT_LEAD")?)?, rt::k(K + 39))?, &rt::g_checked(n::G__MISS_TAIL, "_MISS_TAIL")?)?, &V::Int(0))?);
    rt::gset(n::G__TOLD_BEFORE, rt::pattern(&rt::add(&rt::add(&rt::add(rt::k(K + 12 /* ^ */), &rt::g_checked(n::G__SOFT_LEAD, "_SOFT_LEAD")?)?, rt::k(K + 40))?, &rt::g_checked(n::G__MISS_TAIL, "_MISS_TAIL")?)?, &V::Int(0))?);
    rt::gset(n::G__MUDDLED, rt::pattern(&rt::add(&rt::add(&rt::add(rt::k(K + 12 /* ^ */), &rt::g_checked(n::G__SOFT_LEAD, "_SOFT_LEAD")?)?, rt::k(K + 41))?, &rt::g_checked(n::G__MISS_TAIL, "_MISS_TAIL")?)?, &V::Int(0))?);
    rt::gset(n::G_MISSED_ASK_REPLIES, rt::k(K + 42).clone());
    rt::gset(n::G_REPEATED_REPLIES, rt::k(K + 43).clone());
    rt::gset(n::G_TOLD_BEFORE_REPLIES, rt::k(K + 44).clone());
    rt::gset(n::G_MUDDLED_REPLIES, rt::k(K + 45).clone());
    rt::gset(n::G_WRONG_REPLIES, rt::k(K + 46).clone());
    rt::gset(n::G__BACK_TO_SOMETHING, rt::pattern(&rt::add(&rt::add(&rt::add(rt::k(K + 12 /* ^ */), &rt::g_checked(n::G__SOFT_LEAD, "_SOFT_LEAD")?)?, rt::k(K + 47))?, &rt::g_checked(n::G__SOFT_TAIL, "_SOFT_TAIL")?)?, &V::Int(0))?);
    rt::gset(n::G_FIRST_LINE_REPLIES, rt::k(K + 48).clone());
    rt::gset(n::G__nothing_said_yet, rt::def(&SIG__nothing_said_yet, vec![], self::_nothing_said_yet));
    rt::gset(n::G__TYPED_SHORT, rt::k(K + 49).clone());
    rt::gset(n::G__YOUR_NOT, rt::pattern(rt::k(K + 50 /* \\byour (not|n't|being|making|repeating|saying|getting)\\b */), &V::Int(0))?);
    rt::gset(n::G_reply, rt::def(&SIG_reply, vec![], self::reply));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
