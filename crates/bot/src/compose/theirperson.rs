//! Generated from `bot/compose/theirperson.py` by tools/py2rs.py.
//!
//! Somebody they are close to is having a rough patch, and the store only says it back.
//!
//! Half the hard things a person brings a chatbot are second-hand: "my husband is having a hard
//! time", "my mate is going through a rough time", "my daughter is going through a rough patch".
//! Nothing in this bot knows their husband, so no card takes the line, and the composer does not read
//! it as a feeling either - the feeling is not theirs, and every feeling pool stands down when a line
//! names somebody else (`bot/compose/trouble.py`, `OTHERS`). What is left is the ack, so the person
//! tells the bot that somebody they love is struggling and gets their own sentence handed back:
//!
//!     my wife is having a rough time        "Your wife is having a rough time, good to know."
//!     my neighbour is having a hard time    "Noted: your neighbour is having a hard time."
//!     my brother is having a tough time     "Your brother is having a tough time - noted."
//!     my daughter is going through a rough patch   "Got it - your daughter is going through a
//!                                                   rough patch."
//!
//! STYLE.md asks a reply to answer the person in its first sentence, and to be concrete. A receipt
//! is neither: it adds nothing to what they just said, and it does not notice that the thing they
//! brought was hard. The one thing this bot can honestly do with the shape is say the true thing -
//! it is hard to watch - and ask the question that helps a person in that position, which is about
//! the person they are worried about.
//!
//! This module reads only that shape, and only to answer; it never says a fact about anybody. No
//! cause, no diagnosis, no advice about treatment: "they are depressed", "it is probably the move",
//! "they should see a doctor" are all things this file must never say. What it knows is what the
//! person just told it, and what it asks is the next thing a friend would ask.
//!
//! It checks out of everything else (`STANDS_DOWN`). A line that names a body part or an illness, a
//! death, or that asks the bot something ("what do i say to her", "how can i help") has a card of
//! its own - `bot/compose/trouble.py` for the body, `bot/compose/loss.py` for a death, the knowledge
//! base for anything asked as advice - and a fallback that took one of those turns would make the
//! bot worse, not better.
//!
//! It is called from `bot/modules/greeting.py`, and only where the composer's line was a hedge or
//! was the person's own words back: a module with an answer for the line has already answered.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 109;
const K: u32 = 8666;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 9736;
    pub const G_pick: u32 = 9737;
    pub const G_SOMEONE: u32 = 9738;
    pub const G_BETWEEN: u32 = 9739;
    pub const G_A_PERSON_OF_THEIRS: u32 = 9740;
    pub const G_A_ROUGH_PATCH: u32 = 9741;
    pub const G_A_NOT_COPING: u32 = 9742;
    pub const G_A_LOW: u32 = 9743;
    pub const G_A_CONDITION: u32 = 9744;
    pub const G_A_WONDERING: u32 = 9745;
    pub const G_A_CONDITION_STATED: u32 = 9746;
    pub const G_A_CONDITION_WONDERED: u32 = 9747;
    pub const G_STANDS_DOWN: u32 = 9748;
    pub const G_POOL: u32 = 9749;
    pub const G_NAMED: u32 = 9750;
    pub const G__said: u32 = 9751;
    pub const G__who: u32 = 9752;
    pub const G_reply_for: u32 = 9753;
    pub const G_may_replace: u32 = 9754;
}


pub fn _said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z0-9'?!]+ */).clone(), rt::lower(&rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    return Ok(if rt::truthy(&v_words) { rt::add(&rt::add(rt::k(K + 2 /*   */), &rt::method(rt::k(K + 2 /*   */), "join", &[v_words.clone()], &[])?)?, rt::k(K + 2 /*   */))? } else { rt::k(K + 1 /*  */).clone() });
}
static SIG__said: rt::Sig = rt::Sig { name: "_said", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The person as the reply names them: "my best friend" is "best friend" (the line says
/// "your {who}", so the possessive is not said twice).
pub fn _who(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_person = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_phrase = V::Undef;
    v_phrase = rt::strip(&rt::slice(&v_said, &rt::method(&v_person, "start", &[], &[])?, &rt::method(&v_person, "end", &[], &[])?, &V::None)?)?;
    return Ok(rt::b(B::re_sub, &[rt::k(K + 3 /* ^(?:my|our)\\s+ */).clone(), rt::k(K + 1 /*  */).clone(), v_phrase.clone()], &[("flags", V::Int(2))])?);
}
static SIG__who: rt::Sig = rt::Sig { name: "_who", params: &["person", "said"], positional: 2, vararg: false, kwarg: false };

/// The friend's reply to somebody else's rough patch, or None when the line is not that.
///
/// Only the shape is read: a person of theirs, as the subject, having a rough time. Everything
/// else - the body, illness, a death, a question, an ask for advice - is left to the module that
/// owns it.
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_person = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_a_condition = V::Undef;
    let mut v_read = V::Undef;
    let mut v_plural = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_who = V::Undef;
    let mut v_worded = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    v_said = self::_said(&[v_text.clone()])?;
    if !rt::truthy(&rt::strip(&v_said)?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_STANDS_DOWN), "search", &[v_said.clone()], &[])?) {
        return Ok(V::None);
    }
    v_person = rt::method(&rt::g(n::G_A_PERSON_OF_THEIRS), "search", &[v_said.clone()], &[])?;
    if !rt::truthy(&v_person) {
        return Ok(V::None);
    }
    v_tail = rt::slice(&v_said, &rt::method(&v_person, "end", &[], &[])?, &V::None, &V::None)?;
    v_a_condition = rt::method(&rt::g(n::G_A_CONDITION), "match", &[v_tail.clone()], &[])?;
    if (rt::truthy(&v_a_condition) && rt::truthy(&rt::b(B::re_match, &[rt::k(K + 4 /* ^\\s*(?:could|might|may|must)\\s+have\\b */).clone(), v_tail.clone()], &[])?)) {
        return Ok(V::None);
    }
    if !(rt::truthy(&v_a_condition) || rt::truthy(&rt::method(&rt::g(n::G_A_ROUGH_PATCH), "match", &[v_tail.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_NOT_COPING), "match", &[v_tail.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_LOW), "match", &[v_tail.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&v_a_condition) && rt::truthy(&rt::b(B::re_match, &[rt::k(K + 5 /* ^\\s*(?:and|&)\\s+(?:i|me)\\b */).clone(), v_tail.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::b(B::re_match, &[rt::k(K + 5 /* ^\\s*(?:and|&)\\s+(?:i|me)\\b */).clone(), v_tail.clone()], &[])?) {
        return Ok(V::None);
    }
    v_read = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 6 /* understood */))? } else { V::None };
    v_read = if rt::isa(&v_read, &[B::dict]) { v_read.clone() } else { V::dict(rt::Dict::default()) };
    v_plural = V::Bool(rt::truthy(&rt::b(B::re_match, &[rt::k(K + 7 /* ^\\s*(?:are|were|have|have\\s+been|were\\s+being)\\b */).clone(), v_tail.clone()], &[])?));
    if rt::truthy(&v_a_condition) {
        v_pool = if rt::truthy(&rt::method(&rt::g(n::G_A_WONDERING), "search", &[v_tail.clone()], &[])?) { rt::g(n::G_A_CONDITION_WONDERED) } else { rt::g(n::G_A_CONDITION_STATED) };
    } else {
        v_pool = if rt::truthy(&v_plural) { rt::g(n::G_POOL) } else { rt::add(&rt::g(n::G_POOL), &rt::g(n::G_NAMED))? };
    }
    v_who = self::_who(&[v_person.clone(), v_said.clone()])?;
    v_worded = V::list({ let mut l3: Vec<V> = Vec::new();
    for x4 in rt::iter(&v_pool)? {
    let v_line = x4;
    l3.push(rt::method(&v_line, "replace", &[rt::k(K + 8 /* {who} */).clone(), v_who.clone()], &[])?);
    }
l3 });
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 9 /* turns */))? } else { V::None };
    v_last = if (rt::truthy(&v_turns) && rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict])) { rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 10 /* bot */))? } else { V::None };
    if (rt::truthy(&v_last) && rt::contains(&v_worded, &v_last)? && rt::gt(&V::int(rt::len(&v_worded)?), &V::Int(1))?) {
        v_worded = V::list({ let mut l5: Vec<V> = Vec::new();
        for x6 in rt::iter(&v_worded)? {
        let v_line = x6;
        if !!rt::eq(&v_line, &v_last) { continue; }
        l5.push(v_line.clone());
        }
l5 });
    }
    return Ok(crate::compose::pick(&[v_worded.clone(), v_read.clone(), rt::strip(&v_said)?])?);
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the bot's line for this turn says nothing about what the person brought.
pub fn may_replace(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_theirs = V::Undef;
    let mut v_shared = V::Undef;
    v_said = rt::strip(&rt::str(&{ let o7 = v_reply.clone(); if rt::truthy(&o7) { o7 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    let _ = rt::import_from(crate::compose::ID, "fallback")?;
    if (rt::truthy(&crate::compose::fallback::_is_a_hedge(&[v_said.clone()])?) || rt::truthy(&crate::compose::fallback::_in_a_pool(&[v_said.clone(), V::tuple(vec![rt::g(crate::compose::fallback::n::G_NEUTRAL)])])?)) {
        return Ok(V::Bool(true));
    }
    v_mine = crate::compose::fallback::_the_words(&[v_text.clone()])?;
    v_theirs = crate::compose::fallback::_the_words(&[v_said.clone()])?;
    if (rt::lt(&V::int(rt::len(&v_mine)?), &V::Int(2))? || !rt::truthy(&v_theirs)) {
        return Ok(V::Bool(false));
    }
    v_shared = rt::bit_and(&v_mine, &v_theirs)?;
    return Ok(V::Bool((rt::ge(&V::int(rt::len(&v_shared)?), &V::Int(2))? && rt::ge(&rt::div(&V::int(rt::len(&v_shared)?), &V::int(rt::len(&v_mine)?))?, &V::Float(0.6))?)));
}
static SIG_may_replace: rt::Sig = rt::Sig { name: "may_replace", params: &["reply", "text"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_SOMEONE, rt::k(K + 11).clone());
    rt::gset(n::G_BETWEEN, rt::k(K + 12).clone());
    rt::gset(n::G_A_PERSON_OF_THEIRS, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 13 /* \\b(?:my|our)\\s+ */), &rt::g_checked(n::G_BETWEEN, "BETWEEN")?)?, rt::k(K + 14 /* (?: */))?, &rt::join(rt::k(K + 15 /* | */), { let mut l8: Vec<V> = Vec::new();
    for x9 in rt::iter(&rt::b(B::sorted, &[rt::g_checked(n::G_SOMEONE, "SOMEONE")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
    let v_word = x9;
    l8.push(rt::method(&v_word, "replace", &[rt::k(K + 2 /*   */).clone(), rt::k(K + 16 /* [\\s-]? */).clone()], &[])?);
    }
l8 })?)?, rt::k(K + 17 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G_A_ROUGH_PATCH, rt::pattern(rt::k(K + 18), &rt::bit_or(&V::Int(2), &V::Int(64))?)?);
    rt::gset(n::G_A_NOT_COPING, rt::pattern(rt::k(K + 19), &rt::bit_or(&V::Int(2), &V::Int(64))?)?);
    rt::gset(n::G_A_LOW, rt::pattern(rt::k(K + 20), &rt::bit_or(&V::Int(2), &V::Int(64))?)?);
    rt::gset(n::G_A_CONDITION, rt::pattern(rt::k(K + 21), &rt::bit_or(&V::Int(2), &V::Int(64))?)?);
    rt::gset(n::G_A_WONDERING, rt::pattern(rt::k(K + 22 /* ^\\s*(?:could|might|may|must)\\s+(?:be|have)\\b|\\bmaybe\\b */), &V::Int(2))?);
    rt::gset(n::G_A_CONDITION_STATED, rt::k(K + 23).clone());
    rt::gset(n::G_A_CONDITION_WONDERED, rt::k(K + 24).clone());
    rt::gset(n::G_STANDS_DOWN, rt::pattern(rt::k(K + 25), &rt::bit_or(&V::Int(2), &V::Int(64))?)?);
    rt::gset(n::G_POOL, rt::k(K + 26).clone());
    rt::gset(n::G_NAMED, rt::k(K + 27).clone());
    rt::gset(n::G__said, rt::def(&SIG__said, vec![], self::_said));
    rt::gset(n::G__who, rt::def(&SIG__who, vec![], self::_who));
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![V::Undef, V::None], self::reply_for));
    rt::gset(n::G_may_replace, rt::def(&SIG_may_replace, vec![V::Undef, rt::k(K + 1 /*  */).clone()], self::may_replace));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
