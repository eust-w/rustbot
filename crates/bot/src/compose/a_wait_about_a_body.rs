//! Generated from `bot/compose/a_wait_about_a_body.py` by tools/py2rs.py.
//!
//! Waiting for an answer about a body is not a bad day at work.
//!
//! Five lines were answered by the generic pool, whose warmest line is "That sounds rough. If you
//! want, I can help you think through what to do next." - the line a person gets for a missed bus, said
//! to somebody in the fortnight between a scan and an answer:
//!
//!     they think its cancer            -> "That sounds rough. If you want, I can help you..."
//!     theyre testing me for cancer     -> "Ugh, that's a lot to carry."
//!     my mum might have cancer         -> "I'm sorry - that's frustrating. Want a hand..."
//!     im worried about my results      -> "Nerves before something big are normal..."  (the driving test)
//!     its not cancer                   -> "Sorry to hear that."   (the opposite of the news)
//!
//! Nothing is known yet in four of them, and the fifth is the news going the right way, so no card and
//! no pool for a bad day is the right thing to say. What is knowable is the wait itself and the one
//! thing worth doing in it, and that is what this file says - it holds no fact about the world, so it
//! cannot be wrong about it.
//!
//! Three readings, one direction each: the wait about the person's own body, the same wait about
//! somebody they love (a different question, and a different pool), and the serious thing ruled out.
//!
//! A module reads these when the composer's own reply is one of the generic ones
//! (bot/modules/the_wait_about_a_body.py); a card, an entry or a pool that names the condition keeps the
//! turn.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 11;
const K: u32 = 358;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 294;
    pub const G_pick: u32 = 295;
    pub const G_OWN_SERIOUS_CONDITION: u32 = 296;
    pub const G_A_FINDING: u32 = 297;
    pub const G_A_BENIGN_FINDING: u32 = 298;
    pub const G_ITS_THE_SPEAKERS: u32 = 299;
    pub const G_NOT_ABOUT_THEIR_BODY: u32 = 300;
    pub const G_A_SCARE: u32 = 301;
    pub const G_A_GOOD_TURN: u32 = 302;
    pub const G_NOT_LANDED: u32 = 303;
    pub const G_A_WORRY: u32 = 304;
    pub const G_A_MEDICAL_TEST: u32 = 305;
    pub const G_NOT_A_MEDICAL_TEST: u32 = 306;
    pub const G_AN_ANIMAL: u32 = 307;
    pub const G_A_QUESTION_ABOUT_IT: u32 = 308;
    pub const G_KIN: u32 = 309;
    pub const G__A_RELATIVE: u32 = 310;
    pub const G_RULED_OUT: u32 = 311;
    pub const G_NEGATED_CONDITION: u32 = 312;
    pub const G_RULED_OUT_TAIL: u32 = 313;
    pub const G_THE_WAIT: u32 = 314;
    pub const G_THE_WAIT_AFTER_A_TEST: u32 = 315;
    pub const G_THEIR_WAIT: u32 = 316;
    pub const G_THE_NEWS: u32 = 317;
    pub const G_THE_ILLNESS_GOING: u32 = 318;
    pub const G_THE_THING_RULED_OUT: u32 = 319;
    pub const G__the_relative: u32 = 320;
    pub const G__the_wait: u32 = 321;
    pub const G_tells_of_a_condition_of_their_own: u32 = 322;
    pub const G_reads_as_the_wait_of_their_own: u32 = 323;
    pub const G_reads_as_the_wait_of_somebody_elses: u32 = 324;
    pub const G_reads_as_a_thing_ruled_out: u32 = 325;
    pub const G_reads_as_the_news_of_their_own: u32 = 326;
    pub const G_reads_as_the_illness_going: u32 = 327;
    pub const G_pool_for: u32 = 328;
    pub const G_names_a_condition: u32 = 329;
    pub const G_reply_for: u32 = 330;
}


pub fn _the_relative(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::method(&rt::g(n::G__A_RELATIVE), "search", &[v_text.clone()], &[])?);
}
static SIG__the_relative: rt::Sig = rt::Sig { name: "_the_relative", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The thing the line is waiting on: a condition, a finding, or a test with an answer coming.
pub fn _the_wait(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    v_found = { let o1 = rt::method(&rt::g(n::G_OWN_SERIOUS_CONDITION), "search", &[v_text.clone()], &[])?; if rt::truthy(&o1) { o1 } else { rt::method(&rt::g(n::G_A_FINDING), "search", &[v_text.clone()], &[])? } };
    if rt::truthy(&v_found) {
        return Ok(v_found.clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_NOT_A_MEDICAL_TEST), "search", &[v_text.clone()], &[])?) {
        return Ok(V::None);
    }
    return Ok(rt::method(&rt::g(n::G_A_MEDICAL_TEST), "search", &[v_text.clone()], &[])?);
}
static SIG__the_wait: rt::Sig = rt::Sig { name: "_the_wait", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether the line tells the bot a serious condition about the person typing it.
pub fn tells_of_a_condition_of_their_own(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_condition = V::Undef;
    let mut v_owner = V::Undef;
    let mut v_landed = V::Undef;
    let mut v_mine = V::Undef;
    if (!rt::truthy(&v_text) || rt::truthy(&rt::method(&rt::g(n::G_NOT_ABOUT_THEIR_BODY), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_AN_ANIMAL), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_QUESTION_ABOUT_IT), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    v_condition = rt::method(&rt::g(n::G_OWN_SERIOUS_CONDITION), "search", &[v_text.clone()], &[])?;
    if !rt::truthy(&v_condition) {
        v_condition = rt::method(&rt::g(n::G_A_FINDING), "search", &[v_text.clone()], &[])?;
        if (!rt::truthy(&v_condition) || rt::truthy(&rt::method(&rt::g(n::G_A_BENIGN_FINDING), "search", &[v_text.clone()], &[])?)) {
            return Ok(V::Bool(false));
        }
    }
    v_owner = rt::method(&rt::g(n::G_ITS_THE_SPEAKERS), "search", &[v_text.clone()], &[])?;
    if !rt::truthy(&v_owner) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_SCARE), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_GOOD_TURN), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    v_landed = rt::method(&rt::g(n::G_NOT_LANDED), "search", &[v_text.clone()], &[])?;
    if (rt::truthy(&v_landed) && rt::lt(&rt::method(&v_landed, "start", &[], &[])?, &rt::method(&v_condition, "start", &[], &[])?)?) {
        return Ok(V::Bool(false));
    }
    v_mine = self::_the_relative(&[v_text.clone()])?;
    if (rt::truthy(&v_mine) && rt::lt(&rt::method(&v_mine, "start", &[], &[])?, &rt::method(&v_owner, "start", &[], &[])?)?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG_tells_of_a_condition_of_their_own: rt::Sig = rt::Sig { name: "tells_of_a_condition_of_their_own", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether the line is the wait before an answer about the person's own body.
pub fn reads_as_the_wait_of_their_own(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    if (!rt::truthy(&v_text) || rt::truthy(&rt::method(&rt::g(n::G_NOT_ABOUT_THEIR_BODY), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_AN_ANIMAL), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_QUESTION_ABOUT_IT), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_SCARE), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_GOOD_TURN), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (!rt::truthy(&rt::method(&rt::g(n::G_A_WORRY), "search", &[v_text.clone()], &[])?) || !rt::truthy(&self::_the_wait(&[v_text.clone()])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_the_relative(&[v_text.clone()])?) {
        return Ok(self::tells_of_a_condition_of_their_own(&[v_text.clone()])?);
    }
    return Ok(V::Bool(!rt::truthy(&self::tells_of_a_condition_of_their_own(&[v_text.clone()])?)));
}
static SIG_reads_as_the_wait_of_their_own: rt::Sig = rt::Sig { name: "reads_as_the_wait_of_their_own", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The same wait, about a relative: "my mum might have cancer", "my dads scan is on monday".
pub fn reads_as_the_wait_of_somebody_elses(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    if (!rt::truthy(&v_text) || rt::truthy(&rt::method(&rt::g(n::G_NOT_ABOUT_THEIR_BODY), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_AN_ANIMAL), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_QUESTION_ABOUT_IT), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_SCARE), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_GOOD_TURN), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (!rt::truthy(&rt::method(&rt::g(n::G_A_WORRY), "search", &[v_text.clone()], &[])?) || !rt::truthy(&self::_the_wait(&[v_text.clone()])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&self::_the_relative(&[v_text.clone()])?)));
}
static SIG_reads_as_the_wait_of_somebody_elses: rt::Sig = rt::Sig { name: "reads_as_the_wait_of_somebody_elses", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether the line says the serious thing was ruled out - the good direction, not a wait.
pub fn reads_as_a_thing_ruled_out(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_match = V::Undef;
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o2 = v_text.clone(); if rt::truthy(&o2) { o2 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_said) || rt::contains(&v_said, rt::k(K + 2 /* ? */))?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_QUESTION_ABOUT_IT), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::b(B::re_match, &[rt::k(K + 3).clone(), v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    'l4: for x3 in rt::iter(&rt::method(&rt::g(n::G_RULED_OUT), "finditer", &[v_said.clone()], &[])?)? {
        v_match = x3;
        if rt::truthy(&rt::method(&rt::g(n::G_RULED_OUT_TAIL), "match", &[rt::slice(&v_said, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    'l6: for x5 in rt::iter(&rt::method(&rt::g(n::G_NEGATED_CONDITION), "finditer", &[v_said.clone()], &[])?)? {
        v_match = x5;
        if rt::truthy(&rt::method(&rt::g(n::G_RULED_OUT_TAIL), "match", &[rt::slice(&v_said, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG_reads_as_a_thing_ruled_out: rt::Sig = rt::Sig { name: "reads_as_a_thing_ruled_out", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether the line tells the news itself about the person's own body: "i have cancer".
pub fn reads_as_the_news_of_their_own(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    if !rt::truthy(&self::tells_of_a_condition_of_their_own(&[v_text.clone()])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_A_WORRY), "search", &[v_text.clone()], &[])?)));
}
static SIG_reads_as_the_news_of_their_own: rt::Sig = rt::Sig { name: "reads_as_the_news_of_their_own", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether the line says the condition itself is over: "the cancer is gone", "my tumour shrank".
pub fn reads_as_the_illness_going(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_turn = V::Undef;
    if (!rt::truthy(&v_text) || rt::truthy(&rt::method(&rt::g(n::G_NOT_ABOUT_THEIR_BODY), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_OWN_SERIOUS_CONDITION), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_turn = rt::method(&rt::g(n::G_A_GOOD_TURN), "search", &[v_text.clone()], &[])?;
    if !rt::truthy(&v_turn) {
        return Ok(V::Bool(false));
    }
    if (rt::contains(&v_text, rt::k(K + 2 /* ? */))? || rt::truthy(&rt::method(&rt::g(n::G_NOT_LANDED), "search", &[{ let o7 = rt::slice(&v_text, &V::None, &rt::b(B::max, &[V::Int(0), rt::method(&v_turn, "start", &[], &[])?], &[])?, &V::None)?; if rt::truthy(&o7) { o7 } else { rt::k(K + 0 /*   */).clone() } }], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::b(B::re_match, &[rt::k(K + 4).clone(), v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_RULED_OUT_TAIL), "match", &[rt::slice(&v_text, &rt::method(&v_turn, "end", &[], &[])?, &V::None, &V::None)?], &[])?)));
}
static SIG_reads_as_the_illness_going: rt::Sig = rt::Sig { name: "reads_as_the_illness_going", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The pool this line belongs to, or None when it is not one of these five readings.
pub fn pool_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    if rt::truthy(&self::reads_as_a_thing_ruled_out(&[v_text.clone()])?) {
        return Ok(rt::g(n::G_THE_THING_RULED_OUT));
    }
    if rt::truthy(&self::reads_as_the_illness_going(&[v_text.clone()])?) {
        return Ok(rt::g(n::G_THE_ILLNESS_GOING));
    }
    if rt::truthy(&self::reads_as_the_news_of_their_own(&[v_text.clone()])?) {
        return Ok(rt::g(n::G_THE_NEWS));
    }
    if rt::truthy(&self::reads_as_the_wait_of_somebody_elses(&[v_text.clone()])?) {
        return Ok(rt::g(n::G_THEIR_WAIT));
    }
    if rt::truthy(&self::reads_as_the_wait_of_their_own(&[v_text.clone()])?) {
        return Ok(rt::g(n::G_THE_WAIT));
    }
    return Ok(V::None);
}
static SIG_pool_for: rt::Sig = rt::Sig { name: "pool_for", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether the line names a condition or a finding, not just a test that is booked.
pub fn names_a_condition(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o8 = v_text.clone(); if rt::truthy(&o8) { o8 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_OWN_SERIOUS_CONDITION), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_FINDING), "search", &[v_said.clone()], &[])?))));
}
static SIG_names_a_condition: rt::Sig = rt::Sig { name: "names_a_condition", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The line for the wait or the ruled-out thing, or None when this file has nothing to say.
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_pool = V::Undef;
    v_pool = self::pool_for(&[v_text.clone()])?;
    if !rt::truthy(&v_pool) {
        return Ok(V::None);
    }
    if (rt::is(&v_pool, &rt::g(n::G_THE_WAIT)) && !rt::truthy(&self::names_a_condition(&[v_text.clone()])?)) {
        v_pool = rt::g(n::G_THE_WAIT_AFTER_A_TEST);
    }
    return Ok(crate::compose::pick(&[v_pool.clone(), if rt::isa(&v_memory, &[B::dict]) { v_memory.clone() } else { V::dict(rt::Dict::default()) }, v_text.clone()])?);
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_OWN_SERIOUS_CONDITION, rt::pattern(rt::k(K + 5), &V::Int(2))?);
    rt::gset(n::G_A_FINDING, rt::pattern(rt::k(K + 6), &V::Int(2))?);
    rt::gset(n::G_A_BENIGN_FINDING, rt::pattern(rt::k(K + 7), &V::Int(2))?);
    rt::gset(n::G_ITS_THE_SPEAKERS, rt::pattern(rt::k(K + 8), &V::Int(2))?);
    rt::gset(n::G_NOT_ABOUT_THEIR_BODY, rt::pattern(rt::k(K + 9), &V::Int(2))?);
    rt::gset(n::G_A_SCARE, rt::pattern(rt::k(K + 10), &V::Int(2))?);
    rt::gset(n::G_A_GOOD_TURN, rt::pattern(rt::k(K + 11), &V::Int(2))?);
    rt::gset(n::G_NOT_LANDED, rt::pattern(rt::k(K + 12), &V::Int(2))?);
    rt::gset(n::G_A_WORRY, rt::pattern(rt::k(K + 13), &V::Int(2))?);
    rt::gset(n::G_A_MEDICAL_TEST, rt::pattern(rt::k(K + 14), &V::Int(2))?);
    rt::gset(n::G_NOT_A_MEDICAL_TEST, rt::pattern(rt::k(K + 15), &V::Int(2))?);
    rt::gset(n::G_AN_ANIMAL, rt::pattern(rt::k(K + 16), &V::Int(2))?);
    rt::gset(n::G_A_QUESTION_ABOUT_IT, rt::pattern(rt::k(K + 17), &V::Int(2))?);
    rt::gset(n::G_KIN, rt::k(K + 18).clone());
    rt::gset(n::G__A_RELATIVE, rt::pattern(&rt::add(&rt::add(rt::k(K + 19 /* \\b(?:my|our)\\s+(?: */), &rt::g_checked(n::G_KIN, "KIN")?)?, rt::k(K + 20 /* )(?:'?s)?\\b */))?, &V::Int(2))?);
    rt::gset(n::G_RULED_OUT, rt::pattern(rt::k(K + 21), &V::Int(2))?);
    rt::gset(n::G_NEGATED_CONDITION, rt::pattern(rt::k(K + 22), &V::Int(2))?);
    rt::gset(n::G_RULED_OUT_TAIL, rt::pattern(rt::k(K + 23), &V::Int(2))?);
    rt::gset(n::G_THE_WAIT, rt::k(K + 24).clone());
    rt::gset(n::G_THE_WAIT_AFTER_A_TEST, rt::slice(&rt::g_checked(n::G_THE_WAIT, "THE_WAIT")?, &V::None, &V::Int(2), &V::None)?);
    rt::gset(n::G_THEIR_WAIT, rt::k(K + 25).clone());
    rt::gset(n::G_THE_NEWS, rt::k(K + 26).clone());
    rt::gset(n::G_THE_ILLNESS_GOING, rt::k(K + 27).clone());
    rt::gset(n::G_THE_THING_RULED_OUT, rt::k(K + 28).clone());
    rt::gset(n::G__the_relative, rt::def(&SIG__the_relative, vec![], self::_the_relative));
    rt::gset(n::G__the_wait, rt::def(&SIG__the_wait, vec![], self::_the_wait));
    rt::gset(n::G_tells_of_a_condition_of_their_own, rt::def(&SIG_tells_of_a_condition_of_their_own, vec![], self::tells_of_a_condition_of_their_own));
    rt::gset(n::G_reads_as_the_wait_of_their_own, rt::def(&SIG_reads_as_the_wait_of_their_own, vec![], self::reads_as_the_wait_of_their_own));
    rt::gset(n::G_reads_as_the_wait_of_somebody_elses, rt::def(&SIG_reads_as_the_wait_of_somebody_elses, vec![], self::reads_as_the_wait_of_somebody_elses));
    rt::gset(n::G_reads_as_a_thing_ruled_out, rt::def(&SIG_reads_as_a_thing_ruled_out, vec![], self::reads_as_a_thing_ruled_out));
    rt::gset(n::G_reads_as_the_news_of_their_own, rt::def(&SIG_reads_as_the_news_of_their_own, vec![], self::reads_as_the_news_of_their_own));
    rt::gset(n::G_reads_as_the_illness_going, rt::def(&SIG_reads_as_the_illness_going, vec![], self::reads_as_the_illness_going));
    rt::gset(n::G_pool_for, rt::def(&SIG_pool_for, vec![], self::pool_for));
    rt::gset(n::G_names_a_condition, rt::def(&SIG_names_a_condition, vec![], self::names_a_condition));
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![V::Undef, V::None], self::reply_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
