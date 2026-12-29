//! Generated from `bot/compose/no_advice.py` by tools/py2rs.py.
//!
//! A line that says it does not want advice wants to be heard, not fixed.
//!
//! Nobody types "and i dont want advice" to a machine unless they have had advice they did not ask
//! for, and the worst thing to do with it is hand them a card. Yet every one of these reached a card
//! or a search pointer:
//!
//!     my son was in an accident and i dont want advice     -> "a search should sort you out"
//!     my dog is ill and i dont want advice                 -> "What would help most right now?"
//!     i dont want advice, i just want to talk              -> "That's beyond what I know well"
//!     not looking for a solution, just want to know what you think
//!                                                          -> the chemistry definition of a solution
//!     i dont need advice, just someone to listen           -> a card about listening to people
//!     im not looking for advice, only to say it out loud   -> "I'm not sure about that one"
//!     i know what to do, i just wanted to tell someone     -> a place to visit
//!
//! The words of the line are the words of the thing they do not want, so each of them was a lookup
//! that found exactly the wrong entry. Nothing about it is a question to look up. What the bot knows
//! is the shape of the turn itself: somebody is telling it something, and the useful reply is to say
//! they have been heard and make it easy to go on - no advice, no card, and no "search for it".
//!
//! Two shapes, because they ask for different things. Most decline the fixing altogether. A few
//! decline the fix and ask for a view instead ("just want to know what you think"), and a view is
//! something the bot can give once it knows the situation, so that shape asks for the situation.
//!
//! The matcher needs a decline, in the same clause as the thing declined, so a line that asks for
//! advice keeps its answer ("what advice would you give my sister", "should i take advice from a
//! broker"), and "i dont want to give advice" - about somebody else - is not this line either.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 58;
const K: u32 = 5813;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 7557;
    pub const G__DECLINED_LITERAL: u32 = 7558;
    pub const G__NO_ADVICE: u32 = 7559;
    pub const G__WANT_TO_BE_HEARD: u32 = 7560;
    pub const G__JUST_LISTEN: u32 = 7561;
    pub const G__ASKS_A_VIEW: u32 = 7562;
    pub const G__NOT_THIS: u32 = 7563;
    pub const G__AN_ASK: u32 = 7564;
    pub const G__A_DECLINE: u32 = 7565;
    pub const G__AN_ASK_LATER: u32 = 7566;
    pub const G__NOT_AN_ASK: u32 = 7567;
    pub const G__what_is_left_after_the_decline: u32 = 7568;
    pub const G_asks_something_of_its_own: u32 = 7569;
    pub const G_A_DEATH: u32 = 7570;
    pub const G__plain: u32 = 7571;
    pub const G_says_a_death: u32 = 7572;
    pub const G_asks_for_a_view: u32 = 7573;
    pub const G_says_no_advice: u32 = 7574;
    pub const G_pool_name: u32 = 7575;
    pub const G_HEARD: u32 = 7576;
    pub const G_A_VIEW: u32 = 7577;
    pub const G_lines_for: u32 = 7578;
    pub const G_reply_for: u32 = 7579;
}


/// The rest of the line once the decline is taken out of it.
pub fn _what_is_left_after_the_decline(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(&rt::g(n::G__A_DECLINE), "search", &[v_line.clone()], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(v_line.clone());
    }
    return Ok(rt::slice(&v_line, &rt::method(&v_said, "end", &[], &[])?, &V::None, &V::None)?);
}
static SIG__what_is_left_after_the_decline: rt::Sig = rt::Sig { name: "_what_is_left_after_the_decline", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks something besides the decline, so the ask is the turn.
pub fn asks_something_of_its_own(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_left = V::Undef;
    v_left = rt::method(&rt::g(n::G__NOT_AN_ASK), "sub", &[rt::k(K + 0 /*   */).clone(), self::_what_is_left_after_the_decline(&[v_line.clone()])?], &[])?;
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__AN_ASK_LATER), "search", &[v_left.clone()], &[])?)));
}
static SIG_asks_something_of_its_own: rt::Sig = rt::Sig { name: "asks_something_of_its_own", params: &["line"], positional: 1, vararg: false, kwarg: false };

pub fn _plain(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } })?], &[])?);
}
static SIG__plain: rt::Sig = rt::Sig { name: "_plain", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line carries a death, so a loss reader has the better answer.
pub fn says_a_death(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_DEATH), "search", &[self::_plain(&[v_text.clone()])?], &[])?)));
}
static SIG_says_a_death: rt::Sig = rt::Sig { name: "says_a_death", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the same line asks for the bot's view instead of a fix.
pub fn asks_for_a_view(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__ASKS_A_VIEW), "search", &[self::_plain(&[v_text.clone()])?], &[])?)));
}
static SIG_asks_for_a_view: rt::Sig = rt::Sig { name: "asks_for_a_view", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line declines advice, or asks only to be heard.
pub fn says_no_advice(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_said = V::Undef;
    let mut v_rest = V::Undef;
    v_line = self::_plain(&[v_text.clone()])?;
    if !rt::truthy(&v_line) {
        return Ok(V::Bool(false));
    }
    v_said = V::Bool((rt::truthy(&rt::method(&rt::g(n::G__NO_ADVICE), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__WANT_TO_BE_HEARD), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__JUST_LISTEN), "search", &[v_line.clone()], &[])?)));
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::asks_for_a_view(&[v_line.clone()])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__NOT_THIS), "search", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_rest = rt::method(&rt::g(n::G__JUST_LISTEN), "sub", &[rt::k(K + 0 /*   */).clone(), rt::method(&rt::g(n::G__WANT_TO_BE_HEARD), "sub", &[rt::k(K + 0 /*   */).clone(), v_line.clone()], &[])?], &[])?;
    if rt::truthy(&rt::method(&rt::g(n::G__AN_ASK), "search", &[v_rest.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::asks_something_of_its_own(&[v_line.clone()])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG_says_no_advice: rt::Sig = rt::Sig { name: "says_no_advice", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Which reply pool the line wants: the view one, or the plain "I'm listening" one, or None.
pub fn pool_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    if !rt::truthy(&self::says_no_advice(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    return Ok(if rt::truthy(&self::asks_for_a_view(&[v_text.clone()])?) { rt::k(K + 2 /* a_view */).clone() } else { rt::k(K + 3 /* no_advice */).clone() });
}
static SIG_pool_name: rt::Sig = rt::Sig { name: "pool_name", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The pool of lines for the turn: the listening ones or the view ones.
pub fn lines_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_pool = a[0].clone();
    return Ok(if rt::eq_str(&v_pool, "a_view") { rt::g(n::G_A_VIEW) } else { rt::g(n::G_HEARD) });
}
static SIG_lines_for: rt::Sig = rt::Sig { name: "lines_for", params: &["pool"], positional: 1, vararg: false, kwarg: false };

/// The line for this turn, varied on the person's own words so two lines do not read alike.
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_pool = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_memory = a[2].clone();
    let _ = rt::import_from(crate::compose::ID, "pick")?;
    return Ok(crate::compose::pick(&[rt::b(B::list, &[self::lines_for(&[v_pool.clone()])?], &[])?, v_memory.clone(), v_text.clone()])?);
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["pool", "text", "memory"], positional: 3, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G__DECLINED_LITERAL, rt::k(K + 4).clone());
    rt::gset(n::G__NO_ADVICE, rt::pattern(&rt::add(&rt::add(rt::k(K + 5), &rt::g_checked(n::G__DECLINED_LITERAL, "_DECLINED_LITERAL")?)?, rt::k(K + 6))?, &V::Int(2))?);
    rt::gset(n::G__WANT_TO_BE_HEARD, rt::pattern(rt::k(K + 7), &V::Int(2))?);
    rt::gset(n::G__JUST_LISTEN, rt::pattern(rt::k(K + 8), &V::Int(2))?);
    rt::gset(n::G__ASKS_A_VIEW, rt::pattern(rt::k(K + 9), &V::Int(2))?);
    rt::gset(n::G__NOT_THIS, rt::pattern(rt::k(K + 10), &V::Int(2))?);
    rt::gset(n::G__AN_ASK, rt::pattern(rt::k(K + 11), &V::Int(2))?);
    rt::gset(n::G__A_DECLINE, rt::pattern(&rt::rem(rt::k(K + 12 /* (?:%s)|(?:%s)|(?:%s) */), &V::tuple(vec![rt::getattr(&rt::g_checked(n::G__NO_ADVICE, "_NO_ADVICE")?, "pattern")?, rt::getattr(&rt::g_checked(n::G__WANT_TO_BE_HEARD, "_WANT_TO_BE_HEARD")?, "pattern")?, rt::getattr(&rt::g_checked(n::G__JUST_LISTEN, "_JUST_LISTEN")?, "pattern")?]))?, &V::Int(2))?);
    rt::gset(n::G__AN_ASK_LATER, rt::pattern(rt::k(K + 13), &V::Int(2))?);
    rt::gset(n::G__NOT_AN_ASK, rt::pattern(rt::k(K + 14), &V::Int(2))?);
    rt::gset(n::G__what_is_left_after_the_decline, rt::def(&SIG__what_is_left_after_the_decline, vec![], self::_what_is_left_after_the_decline));
    rt::gset(n::G_asks_something_of_its_own, rt::def(&SIG_asks_something_of_its_own, vec![], self::asks_something_of_its_own));
    rt::gset(n::G_A_DEATH, rt::pattern(rt::k(K + 15), &V::Int(2))?);
    rt::gset(n::G__plain, rt::def(&SIG__plain, vec![], self::_plain));
    rt::gset(n::G_says_a_death, rt::def(&SIG_says_a_death, vec![], self::says_a_death));
    rt::gset(n::G_asks_for_a_view, rt::def(&SIG_asks_for_a_view, vec![], self::asks_for_a_view));
    rt::gset(n::G_says_no_advice, rt::def(&SIG_says_no_advice, vec![], self::says_no_advice));
    rt::gset(n::G_pool_name, rt::def(&SIG_pool_name, vec![], self::pool_name));
    rt::gset(n::G_HEARD, rt::k(K + 16).clone());
    rt::gset(n::G_A_VIEW, rt::k(K + 17).clone());
    rt::gset(n::G_lines_for, rt::def(&SIG_lines_for, vec![], self::lines_for));
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![V::Undef, V::Undef, V::None], self::reply_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
