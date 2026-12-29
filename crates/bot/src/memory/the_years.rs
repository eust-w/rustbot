//! Generated from `bot/memory/the_years.py` by tools/py2rs.py.
//!
//! A line about feeling old, answered as the thing it is.
//!
//! Getting older comes up in ordinary chat and there was nothing to answer it with. On main every
//! one of these was a shrug, an echo or a line for a disclosure:
//!
//! ```
//! i feel old                                -> I'm listening - say more if it helps.
//! i feel ancient                            -> Thanks for telling me - I'm here if you want to dig into any of that.
//! im past it                                -> Got it. Is there anything you'd like a hand with?
//! i feel my age today                       -> Got it. Is there anything you'd like a hand with?
//! im too old for this                       -> Got it. Is there anything you'd like a hand with?
//! im turning 40 next month and i feel old   -> That's lovely news - and something to look forward to.
//! ```
//!
//! and one worse: **"im getting old" was answered "Nice. How long do you reckon it'll take?"**, the
//! reader for a length of time ("how long does a chicken take") taking the "getting" and the whole
//! line with it.
//!
//! A friend does three things with a line like this: agrees about the body in a word, refuses the
//! verdict (feeling old is usually a bad night, a birthday or a thing they cannot do any more rather
//! than an age), and asks what brought it on - because there always is something behind it.
//!
//! What keeps it narrow:
//!
//! * it is the person's own line. Somebody else's age ("how old is my mum") and a body that hurts
//!   in the cold ("my knees are 80 years old") belong to the readings that own them.
//! * a birthday on its own ("i turn 30 next week", "im 67") is news or a fact, not a feeling, and
//!   the pools here are only for the line that says how it feels.
//! * the age, when one is said, is answered as an age: "40 next month and i feel old" is a birthday
//!   coming, so the reply is about that rather than about being old in general.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 386;
const K: u32 = 64066;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 30578;
    pub const G_pick: u32 = 30579;
    pub const G__the_chat_is_heavy: u32 = 30580;
    pub const G__FORGETTING: u32 = 30581;
    pub const G__TREATMENT: u32 = 30582;
    pub const G__OWN_SUBJECT: u32 = 30583;
    pub const G__DISLIKE: u32 = 30584;
    pub const G__LIMIT: u32 = 30585;
    pub const G__FEELING: u32 = 30586;
    pub const G__SELF: u32 = 30587;
    pub const G__OTHER: u32 = 30588;
    pub const G__BODY_CLAIM: u32 = 30589;
    pub const G__ASK_START: u32 = 30590;
    pub const G__AGE: u32 = 30591;
    pub const G__BIRTHDAY: u32 = 30592;
    pub const G_OLD_LINES: u32 = 30593;
    pub const G_PAST_IT_LINES: u32 = 30594;
    pub const G_TOO_OLD_LINES: u32 = 30595;
    pub const G_MY_AGE_LINES: u32 = 30596;
    pub const G_BIRTHDAY_LINES: u32 = 30597;
    pub const G_COMPARISON_LINES: u32 = 30598;
    pub const G__the_turn: u32 = 30599;
    pub const G_reply: u32 = 30600;
}


/// ("40 next month", ...) when the line says a birthday is coming, else None.
pub fn _the_turn(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_found = V::Undef;
    v_found = rt::method(&rt::g(n::G__BIRTHDAY), "search", &[v_clean.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::method(&v_found, "group", &[V::Int(0)], &[])?)?], &[])?);
}
static SIG__the_turn: rt::Sig = rt::Sig { name: "_the_turn", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// A warm, specific answer to a line about feeling old, or None.
pub fn reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_said = V::Undef;
    let mut v_seed = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_pool = V::Undef;
    v_clean = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::method(&rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }), "replace", &[rt::k(K + 2 /* ’ */).clone(), rt::k(K + 3 /* ' */).clone()], &[])?)?], &[])?;
    if (!rt::truthy(&v_clean) || rt::gt(&V::int(rt::len(&rt::split(&v_clean)?)?), &rt::g(n::G__LIMIT))?) {
        return Ok(V::None);
    }
    if (rt::contains(&v_clean, rt::k(K + 4 /* ? */))? || rt::truthy(&rt::method(&rt::g(n::G__ASK_START), "match", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::method(&rt::g(n::G__FEELING), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    v_said = V::Bool((rt::truthy(&rt::method(&rt::g(n::G__SELF), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::b(B::re_match, &[rt::k(K + 5 /* ^\\W*(?:the years|it is|its|age)\\b */).clone(), v_clean.clone(), V::Int(2)], &[])?)));
    if (!rt::truthy(&v_said) || rt::truthy(&rt::method(&rt::g(n::G__OTHER), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__BODY_CLAIM), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__FORGETTING), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__TREATMENT), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__OWN_SUBJECT), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__DISLIKE), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&crate::memory::passing_the_time::_the_chat_is_heavy(&[v_memory.clone()])?) {
        return Ok(V::None);
    }
    v_seed = rt::str(&{ let o2 = v_text.clone(); if rt::truthy(&o2) { o2 } else { rt::k(K + 1 /*  */).clone() } });
    v_turn = self::_the_turn(&[v_clean.clone()])?;
    if rt::truthy(&v_turn) {
        v_turn = rt::add(&rt::method(&rt::index(&v_turn, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_turn, &V::Int(1), &V::None, &V::None)?)?;
    }
    if rt::truthy(&v_turn) {
        v_pool = V::tuple({ let mut l3: Vec<V> = Vec::new();
        for x4 in rt::iter(&rt::g(n::G_BIRTHDAY_LINES))? {
        let v_line = x4;
        l3.push(rt::method(&v_line, "replace", &[rt::k(K + 6 /* {turn} */).clone(), v_turn.clone()], &[])?);
        }
l3 });
        return Ok(crate::compose::pick(&[v_pool.clone(), v_memory.clone(), v_seed.clone()])?);
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 7 /* \\b(?:past|passed) it\\b|\\bover the hill\\b */).clone(), v_clean.clone(), V::Int(2)], &[])?) {
        return Ok(crate::compose::pick(&[rt::g(n::G_PAST_IT_LINES), v_memory.clone(), v_seed.clone()])?);
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 8 /* \\btoo old\\b */).clone(), v_clean.clone(), V::Int(2)], &[])?) {
        return Ok(crate::compose::pick(&[rt::g(n::G_TOO_OLD_LINES), v_memory.clone(), v_seed.clone()])?);
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 9 /* look at|young people|teenagers|schoolchildren|all these kids */).clone(), v_clean.clone(), V::Int(2)], &[])?) {
        return Ok(crate::compose::pick(&[rt::g(n::G_COMPARISON_LINES), v_memory.clone(), v_seed.clone()])?);
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 10 /* \\bmy age\\b */).clone(), v_clean.clone(), V::Int(2)], &[])?) {
        return Ok(crate::compose::pick(&[rt::g(n::G_MY_AGE_LINES), v_memory.clone(), v_seed.clone()])?);
    }
    return Ok(crate::compose::pick(&[rt::g(n::G_OLD_LINES), v_memory.clone(), v_seed.clone()])?);
}
static SIG_reply: rt::Sig = rt::Sig { name: "reply", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G__the_chat_is_heavy, rt::import_from(crate::memory::passing_the_time::ID, "_the_chat_is_heavy")?);
    rt::gset(n::G__FORGETTING, rt::pattern(rt::k(K + 11), &V::Int(2))?);
    rt::gset(n::G__TREATMENT, rt::pattern(rt::k(K + 12), &V::Int(2))?);
    rt::gset(n::G__OWN_SUBJECT, rt::pattern(rt::k(K + 13), &V::Int(2))?);
    rt::gset(n::G__DISLIKE, rt::pattern(rt::k(K + 14), &V::Int(2))?);
    rt::gset(n::G__LIMIT, V::Int(16));
    rt::gset(n::G__FEELING, rt::pattern(rt::k(K + 15), &V::Int(2))?);
    rt::gset(n::G__SELF, rt::pattern(rt::k(K + 16 /* \\b(?:i|im|i'm|iam|i am|me|my|mine)\\b */), &V::Int(2))?);
    rt::gset(n::G__OTHER, rt::pattern(rt::k(K + 17), &V::Int(2))?);
    rt::gset(n::G__BODY_CLAIM, rt::pattern(rt::k(K + 18), &V::Int(2))?);
    rt::gset(n::G__ASK_START, rt::pattern(rt::k(K + 19), &V::Int(2))?);
    rt::gset(n::G__AGE, rt::pattern(rt::k(K + 20), &V::Int(2))?);
    rt::gset(n::G__BIRTHDAY, rt::pattern(rt::k(K + 21), &V::Int(2))?);
    rt::gset(n::G_OLD_LINES, rt::k(K + 22).clone());
    rt::gset(n::G_PAST_IT_LINES, rt::k(K + 23).clone());
    rt::gset(n::G_TOO_OLD_LINES, rt::k(K + 24).clone());
    rt::gset(n::G_MY_AGE_LINES, rt::k(K + 25).clone());
    rt::gset(n::G_BIRTHDAY_LINES, rt::k(K + 26).clone());
    rt::gset(n::G_COMPARISON_LINES, rt::k(K + 27).clone());
    rt::gset(n::G__the_turn, rt::def(&SIG__the_turn, vec![], self::_the_turn));
    rt::gset(n::G_reply, rt::def(&SIG_reply, vec![], self::reply));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
