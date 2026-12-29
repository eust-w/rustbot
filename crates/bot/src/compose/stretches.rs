//! Generated from `bot/compose/stretches.py` by tools/py2rs.py.
//!
//! A stretch of the day already spent on one thing, said while it is still going on.
//!
//! "ive been waiting for the plumber since nine" was answered "Got it. Is there anything you'd like a
//! hand with?", "ive been chasing the bank for two weeks" was filed with "Noted: you've been chasing
//! the bank for two weeks.", and "ive been painting the fence all morning" got the receipt that asks
//! for the one thing the line had just given: "You've been painting the fence all morning, how long
//! have you been at it?" (bot/memory/ack.py, GOING_TAIL). None of those is a friend's reply to
//! somebody who has been kept waiting, or who is halfway through a job.
//!
//! The reading is the shape of the line rather than its words: first person, `been`, a doing, and a
//! stretch of time in the same line. What the doing is decides the reply -- waiting on other people,
//! a job of their own, or looking after somebody -- and a state of the body or the mood is left to
//! the readers that already own it. The reply names the stretch the person gave and never the
//! activity, so one pool covers a fence, a loft and a pile of marking, and the question it asks is
//! the only one left open: how close to done, whether anyone has answered, or whether anybody gives
//! them a break.
//!
//! It is asked from bot/modules/greeting.py, and only ever in place of a placeholder -- the three
//! stock lines, a receipt, a search hedge or the person's own words said back -- so a line the
//! composer has an answer of its own for keeps it. It lives in its own file because
//! bot/compose/fallback.py is at the world's size cap.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 97;
const K: u32 = 8124;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 9328;
    pub const G_fallback: u32 = 9329;
    pub const G_fallback_data: u32 = 9330;
    pub const G_ack: u32 = 9331;
    pub const G_BEEN_ON_A_STRETCH: u32 = 9332;
    pub const G_POINTER_STRETCH: u32 = 9333;
    pub const G_SPENT_ON_A_STRETCH: u32 = 9334;
    pub const G_TAKEN_A_STRETCH: u32 = 9335;
    pub const G_VISITING_STRETCH: u32 = 9336;
    pub const G_STRETCH_IS_FINISHED: u32 = 9337;
    pub const G_QUEUE_STRETCH: u32 = 9338;
    pub const G_WITH_THEIR_OWN: u32 = 9339;
    pub const G_WAITING_AFTER_THE_STRETCH: u32 = 9340;
    pub const G_VIGIL: u32 = 9341;
    pub const G_NOT_A_SPENT_JOB: u32 = 9342;
    pub const G_WAITING_STRETCH: u32 = 9343;
    pub const G_CARING_STRETCH: u32 = 9344;
    pub const G_UP_WITH_A_PERSON: u32 = 9345;
    pub const G_EFFORT_STRETCH: u32 = 9346;
    pub const G_NOT_A_STRETCH_JOB: u32 = 9347;
    pub const G_WAITING_STRETCH_SAID_BACK: u32 = 9348;
    pub const G_EFFORT_STRETCH_SAID_BACK: u32 = 9349;
    pub const G_CARING_STRETCH_SAID_BACK: u32 = 9350;
    pub const G_QUEUE_STRETCH_SAID_BACK: u32 = 9351;
    pub const G_VISITING_STRETCH_SAID_BACK: u32 = 9352;
    pub const G_VISITING_SOMEBODY_SAID_BACK: u32 = 9353;
    pub const G_SOMEBODY_ELSE_IN_IT: u32 = 9354;
    pub const G_WAITING_ON_THEIR_OWN: u32 = 9355;
    pub const G_WAITING_FOR_A_PERSON: u32 = 9356;
    pub const G_WAITING_ON_THEIR_OWN_SAID_BACK: u32 = 9357;
    pub const G_WAITING_TO_TALK: u32 = 9358;
    pub const G_TALKING_TO_A_PLACE: u32 = 9359;
    pub const G_TALKING_STRETCH_SAID_BACK: u32 = 9360;
    pub const G_STRETCH_STARTS_UPPER: u32 = 9361;
    pub const G__the_stretch_said_back: u32 = 9362;
    pub const G__names_one_of: u32 = 9363;
    pub const G__the_shape: u32 = 9364;
    pub const G_reads_as_a_long_stretch: u32 = 9365;
    pub const G_the_stretch_pool: u32 = 9366;
    pub const G__only_a_placeholder: u32 = 9367;
    pub const G_the_stretch_said_back: u32 = 9368;
}


/// The person's own stretch, written the way the reply says it back.
pub fn _the_stretch_said_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_said = V::Undef;
    v_words = V::list({ let mut l1: Vec<V> = Vec::new();
    for x2 in rt::iter(&rt::split(&rt::method(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&v_phrase)?], &[])?, "strip", &[rt::k(K + 1 /*  .,!?;: */).clone()], &[])?)?)? {
    let v_w = x2;
    if !rt::truthy(&v_w) { continue; }
    l1.push(v_w.clone());
    }
l1 });
    if (rt::contains(&V::tuple(vec![V::list(vec![rt::k(K + 2 /* for */).clone()]), V::list(vec![rt::k(K + 3 /* since */).clone()]), V::list(vec![rt::k(K + 4 /* all */).clone()]), V::list(vec![rt::k(K + 5 /* most */).clone()]), V::list(vec![rt::k(K + 6 /* the */).clone()])]), &rt::slice(&v_words, &V::None, &V::Int(1), &V::None)?)? && rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))?) {
        let p3_0 = rt::index(&v_words, &V::Int(0))?;
        let p3_1 = rt::slice(&v_words, &V::Int(1), &V::None, &V::None)?;
        v_lead = p3_0;
        v_rest = p3_1;
        v_words = rt::add(&V::list(vec![v_lead.clone()]), &V::list({ let mut l4: Vec<V> = Vec::new();
        for x5 in rt::iter(&v_rest)? {
        let v_w = x5;
        l4.push(if rt::contains(&rt::g(n::G_STRETCH_STARTS_UPPER), &rt::lower(&v_w)?)? { rt::method(&v_w, "capitalize", &[], &[])? } else { v_w.clone() });
        }
l4 }))?;
    }
    if !rt::truthy(&v_words) {
        return Ok(rt::k(K + 7 /*  */).clone());
    }
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[v_words.clone()], &[])?;
    return Ok(rt::add(&rt::method(&rt::slice(&v_said, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?);
}
static SIG__the_stretch_said_back: rt::Sig = rt::Sig { name: "_the_stretch_said_back", params: &["phrase"], positional: 1, vararg: false, kwarg: false };

/// Whether the doing holds one of the phrases, as whole words.
pub fn _names_one_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_doing = a[0].clone();
    let mut v_phrases = a[1].clone();
    let mut v_words = V::Undef;
    v_words = rt::split(&v_doing)?;
    return Ok(V::Bool({ let mut r6 = false;
    'g6: for x7 in rt::iter(&v_phrases)? {
    let v_phrase = x7;
    if ((rt::contains(&v_phrase, rt::k(K + 0 /*   */))? && rt::contains(&v_doing, &v_phrase)?) || rt::contains(&v_words, &v_phrase)?) { r6 = true; break 'g6; }
    }
r6 }));
}
static SIG__names_one_of: rt::Sig = rt::Sig { name: "_names_one_of", params: &["doing", "phrases"], positional: 2, vararg: false, kwarg: false };

/// Which pool this stretch belongs in, or None when it is not one of them.
///
/// The doing decides first, because a job is the most specific thing in the line; the words after
/// the stretch come next, which is where "ive been sat here for two hours waiting" keeps its
/// wait; and a doing that only points at the job ("at this", "on it") is a job of their own.
pub fn _the_shape(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_doing = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_after = a[2].clone();
    if rt::truthy(&self::_names_one_of(&[v_doing.clone(), rt::g(n::G_NOT_A_STRETCH_JOB)])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&self::_names_one_of(&[v_doing.clone(), rt::g(n::G_CARING_STRETCH)])?) || rt::truthy(&rt::method(&rt::g(n::G_UP_WITH_A_PERSON), "search", &[v_said.clone()], &[])?)) {
        return Ok(rt::k(K + 8 /* caring */).clone());
    }
    if (rt::truthy(&self::_names_one_of(&[v_doing.clone(), rt::g(n::G_QUEUE_STRETCH)])?) || rt::truthy(&self::_names_one_of(&[v_said.clone(), rt::g(n::G_QUEUE_STRETCH)])?)) {
        return Ok(rt::k(K + 9 /* queueing */).clone());
    }
    if rt::truthy(&self::_names_one_of(&[v_doing.clone(), rt::g(n::G_WAITING_STRETCH)])?) {
        if (rt::truthy(&self::_names_one_of(&[v_said.clone(), rt::g(n::G_WAITING_TO_TALK)])?) && !rt::truthy(&rt::method(&rt::g(n::G_TALKING_TO_A_PLACE), "search", &[v_said.clone()], &[])?)) {
            return Ok(rt::k(K + 10 /* talking */).clone());
        }
        if (rt::truthy(&self::_names_one_of(&[v_doing.clone(), rt::g(n::G_WAITING_ON_THEIR_OWN)])?) || rt::truthy(&self::_names_one_of(&[v_after.clone(), rt::g(n::G_WAITING_ON_THEIR_OWN)])?) || rt::truthy(&rt::method(&rt::g(n::G_WAITING_FOR_A_PERSON), "search", &[v_said.clone()], &[])?)) {
            return Ok(rt::k(K + 11 /* waiting_on_their_own */).clone());
        }
        return Ok(rt::k(K + 12 /* waiting */).clone());
    }
    if (rt::truthy(&self::_names_one_of(&[v_said.clone(), rt::g(n::G_VISITING_STRETCH)])?) || rt::truthy(&self::_names_one_of(&[v_said.clone(), rt::g(n::G_WITH_THEIR_OWN)])?)) {
        return Ok(rt::k(K + 13 /* visiting */).clone());
    }
    if rt::truthy(&self::_names_one_of(&[v_doing.clone(), rt::g(n::G_EFFORT_STRETCH)])?) {
        return Ok(rt::k(K + 14 /* effort */).clone());
    }
    if (rt::truthy(&v_doing) && rt::truthy(&self::_names_one_of(&[v_doing.clone(), rt::g(n::G_POINTER_STRETCH)])?)) {
        return Ok(rt::k(K + 14 /* effort */).clone());
    }
    if (rt::truthy(&self::_names_one_of(&[v_after.clone(), rt::g(n::G_WAITING_AFTER_THE_STRETCH)])?) || rt::truthy(&self::_names_one_of(&[v_said.clone(), rt::g(n::G_WAITING_AFTER_THE_STRETCH)])?)) {
        return Ok(if rt::truthy(&self::_names_one_of(&[v_said.clone(), rt::g(n::G_QUEUE_STRETCH)])?) { rt::k(K + 9 /* queueing */).clone() } else { rt::k(K + 12 /* waiting */).clone() });
    }
    return Ok(V::None);
}
static SIG__the_shape: rt::Sig = rt::Sig { name: "_the_shape", params: &["doing", "said", "after"], positional: 3, vararg: false, kwarg: false };

/// (shape, the stretch to say back) for a stretch the person is still inside, or None.
///
/// shape is "waiting", "effort", "caring" or "visiting". Only a first-person line with a"
/// stretch of time in it counts - "i've been <doing> since nine", "ive spent all day on this
/// form", "this has taken me all afternoon" - and only where the doing is one of those kinds:
/// anything else has its own reader above, and a state of the body or the mood is somebody
/// else's question.
pub fn reads_as_a_long_stretch(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_spent = V::Undef;
    let mut v_met = V::Undef;
    let mut v_doing = V::Undef;
    let mut v_when = V::Undef;
    let mut v_shape = V::Undef;
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&{ let o8 = v_clean.clone(); if rt::truthy(&o8) { o8 } else { rt::k(K + 7 /*  */).clone() } })?)?], &[])?;
    if (!rt::truthy(&v_said) || rt::contains(&v_said, rt::k(K + 15 /* ? */))?) {
        return Ok(V::None);
    }
    'l10: for x9 in rt::iter(&V::tuple(vec![V::tuple(vec![rt::g(n::G_BEEN_ON_A_STRETCH), V::Bool(false)]), V::tuple(vec![rt::g(n::G_SPENT_ON_A_STRETCH), V::Bool(true)])]))? {
        let w11 = x9;
        let u11 = rt::unpack(&w11, 2)?;
        v_pattern = u11[0].clone();
        v_spent = u11[1].clone();
        'l13: for x12 in rt::iter(&rt::method(&v_pattern, "finditer", &[v_said.clone()], &[])?)? {
            v_met = x12;
            v_doing = rt::method(&{ let o14 = rt::method(&v_met, "group", &[rt::k(K + 16 /* doing */).clone()], &[])?; if rt::truthy(&o14) { o14 } else { rt::k(K + 7 /*  */).clone() } }, "strip", &[rt::k(K + 17 /*  ,.;: */).clone()], &[])?;
            if (rt::gt(&V::int(rt::len(&rt::split(&v_doing)?)?), &V::Int(8))? || rt::contains(&v_doing, rt::k(K + 18 /*  and  */))?) {
                continue 'l13;
            }
            v_when = self::_the_stretch_said_back(&[rt::method(&v_met, "group", &[rt::k(K + 19 /* when */).clone()], &[])?])?;
            if !rt::truthy(&v_when) {
                continue 'l13;
            }
            if (rt::truthy(&self::_names_one_of(&[v_said.clone(), rt::g(n::G_NOT_A_STRETCH_JOB)])?) || rt::truthy(&rt::method(&rt::g(n::G_VIGIL), "search", &[v_said.clone()], &[])?)) {
                continue 'l13;
            }
            if rt::truthy(&self::_names_one_of(&[v_said.clone(), rt::g(n::G_STRETCH_IS_FINISHED)])?) {
                continue 'l13;
            }
            if (rt::truthy(&v_spent) && rt::truthy(&self::_names_one_of(&[v_said.clone(), rt::g(n::G_NOT_A_SPENT_JOB)])?)) {
                continue 'l13;
            }
            v_shape = self::_the_shape(&[v_doing.clone(), v_said.clone(), rt::slice(&v_said, &rt::method(&v_met, "end", &[], &[])?, &V::None, &V::None)?])?;
            if (rt::truthy(&v_shape) || rt::truthy(&v_spent)) {
                return Ok(V::tuple(vec![{ let o15 = v_shape.clone(); if rt::truthy(&o15) { o15 } else { rt::k(K + 14 /* effort */).clone() } }, v_when.clone()]));
            }
        }
    }
    'l17: for x16 in rt::iter(&rt::method(&rt::g(n::G_TAKEN_A_STRETCH), "finditer", &[v_said.clone()], &[])?)? {
        v_met = x16;
        v_when = self::_the_stretch_said_back(&[rt::method(&v_met, "group", &[rt::k(K + 19 /* when */).clone()], &[])?])?;
        if !rt::truthy(&v_when) {
            continue 'l17;
        }
        if (rt::truthy(&self::_names_one_of(&[v_said.clone(), rt::g(n::G_NOT_A_STRETCH_JOB)])?) || rt::truthy(&self::_names_one_of(&[v_said.clone(), rt::g(n::G_NOT_A_SPENT_JOB)])?)) {
            continue 'l17;
        }
        if rt::truthy(&self::_names_one_of(&[v_said.clone(), rt::g(n::G_STRETCH_IS_FINISHED)])?) {
            continue 'l17;
        }
        return Ok(V::tuple(vec![rt::k(K + 14 /* effort */).clone(), v_when.clone()]));
    }
    return Ok(V::None);
}
static SIG_reads_as_a_long_stretch: rt::Sig = rt::Sig { name: "reads_as_a_long_stretch", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The three lines for this kind of stretch, with the person's own time in them.
///
/// Two of the shapes are split by who the line is about rather than by what was being done: a day
/// at a hospital with somebody is not a day in the bed, and a wait for your sister to ring is not
/// a wait for a bank. `said` is the person's own line, and it decides which half.
pub fn the_stretch_pool(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_shape = a[0].clone();
    let mut v_when = a[1].clone();
    let mut v_said = a[2].clone();
    let mut v_pool = V::Undef;
    if rt::eq_str(&v_shape, "visiting") {
        v_shape = if rt::truthy(&self::_names_one_of(&[v_said.clone(), rt::g(n::G_SOMEBODY_ELSE_IN_IT)])?) { rt::k(K + 20 /* visiting_somebody */).clone() } else { rt::k(K + 13 /* visiting */).clone() };
    }
    v_pool = rt::method(&{ let mut d18 = rt::Dict::default();
rt::dict_put(&mut d18, rt::k(K + 12 /* waiting */).clone(), rt::g(n::G_WAITING_STRETCH_SAID_BACK))?;
rt::dict_put(&mut d18, rt::k(K + 14 /* effort */).clone(), rt::g(n::G_EFFORT_STRETCH_SAID_BACK))?;
rt::dict_put(&mut d18, rt::k(K + 8 /* caring */).clone(), rt::g(n::G_CARING_STRETCH_SAID_BACK))?;
rt::dict_put(&mut d18, rt::k(K + 9 /* queueing */).clone(), rt::g(n::G_QUEUE_STRETCH_SAID_BACK))?;
rt::dict_put(&mut d18, rt::k(K + 13 /* visiting */).clone(), rt::g(n::G_VISITING_STRETCH_SAID_BACK))?;
rt::dict_put(&mut d18, rt::k(K + 20 /* visiting_somebody */).clone(), rt::g(n::G_VISITING_SOMEBODY_SAID_BACK))?;
rt::dict_put(&mut d18, rt::k(K + 11 /* waiting_on_their_own */).clone(), rt::g(n::G_WAITING_ON_THEIR_OWN_SAID_BACK))?;
rt::dict_put(&mut d18, rt::k(K + 10 /* talking */).clone(), rt::g(n::G_TALKING_STRETCH_SAID_BACK))?;
V::dict(d18) }, "get", &[v_shape.clone(), rt::k(K + 21).clone()], &[])?;
    return Ok(V::tuple({ let mut l19: Vec<V> = Vec::new();
    for x20 in rt::iter(&v_pool)? {
    let v_line = x20;
    l19.push(rt::method(&v_line, "replace", &[rt::k(K + 22 /* {When} */).clone(), v_when.clone()], &[])?);
    }
l19 }));
}
static SIG_the_stretch_pool: rt::Sig = rt::Sig { name: "the_stretch_pool", params: &["shape", "when", "said"], positional: 3, vararg: false, kwarg: false };

/// True when the reply tells the person nothing of its own about the line.
///
/// Three ways a reply says nothing back: the composer's three stock lines, which fit any message;
/// a search hedge or the shrug; and a receipt -- the person's own line handed back with a frame
/// around it ("Noted: ...", "Got it - you've been painting the fence all morning, how long have
/// you been at it?"), which asks what the line has already said. The last of those is read by
/// the words the two share, so a frame this module has never seen counts as well.
pub fn _only_a_placeholder(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_mine = V::Undef;
    let mut v_theirs = V::Undef;
    let mut v_shared = V::Undef;
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o21 = v_said.clone(); if rt::truthy(&o21) { o21 } else { rt::k(K + 7 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(true));
    }
    if (rt::contains(&rt::g(crate::compose::fallback::n::G_NEUTRAL), &v_said)? || rt::truthy(&crate::compose::fallback::_is_a_hedge(&[v_said.clone()])?) || rt::truthy(&crate::memory::ack::reads_as_a_receipt(&[v_said.clone()])?)) {
        return Ok(V::Bool(true));
    }
    if (rt::contains(&rt::g(crate::compose::fallback_data::n::G_A_SMALL_DAY), &v_said)? || rt::contains(&rt::g(crate::compose::fallback_data::n::G_A_DAY_ASKED_PLAIN), &v_said)?) {
        return Ok(V::Bool(true));
    }
    v_mine = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 23 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o22 = v_text.clone(); if rt::truthy(&o22) { o22 } else { rt::k(K + 7 /*  */).clone() } }))?], &[])?], &[])?;
    v_theirs = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 23 /* [a-z']+ */).clone(), rt::lower(&v_said)?], &[])?], &[])?;
    if rt::lt(&V::int(rt::len(&v_mine)?), &V::Int(2))? {
        return Ok(V::Bool(false));
    }
    v_shared = rt::bit_and(&v_mine, &v_theirs)?;
    return Ok(V::Bool((rt::ge(&V::int(rt::len(&v_shared)?), &V::Int(3))? && rt::ge(&rt::div(&V::int(rt::len(&v_shared)?), &V::int(rt::len(&v_mine)?))?, &V::Float(0.6))?)));
}
static SIG__only_a_placeholder: rt::Sig = rt::Sig { name: "_only_a_placeholder", params: &["text", "said"], positional: 2, vararg: false, kwarg: false };

/// The reply for a stretch the person is still inside, or "" when this is not that line.
///
/// Only a placeholder is replaced: a line the composer answered with something of its own, or
/// that another reader here has already picked up, keeps its reply. The stretch is said back in
/// the person's own time and then one question is asked of it.
pub fn the_stretch_said_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = a[2].clone();
    let mut v_stretch = V::Undef;
    let mut v_clean = V::Undef;
    if !rt::truthy(&self::_only_a_placeholder(&[v_text.clone(), v_said.clone()])?) {
        return Ok(rt::k(K + 7 /*  */).clone());
    }
    v_stretch = self::reads_as_a_long_stretch(&[v_text.clone()])?;
    if !rt::truthy(&v_stretch) {
        return Ok(rt::k(K + 7 /*  */).clone());
    }
    v_clean = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o23 = v_text.clone(); if rt::truthy(&o23) { o23 } else { rt::k(K + 7 /*  */).clone() } }))?)?], &[])?;
    return Ok({ let o24 = crate::compose::fallback_chain::_choose(&[self::the_stretch_pool(&[rt::index(&v_stretch, &V::Int(0))?, rt::index(&v_stretch, &V::Int(1))?, v_clean.clone()])?, v_memory.clone(), v_clean.clone(), V::None])?; if rt::truthy(&o24) { o24 } else { rt::k(K + 7 /*  */).clone() } });
}
static SIG_the_stretch_said_back: rt::Sig = rt::Sig { name: "the_stretch_said_back", params: &["text", "memory", "said"], positional: 3, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_fallback, rt::import_from(crate::compose::ID, "fallback")?);
    rt::gset(n::G_fallback_data, rt::import_from(crate::compose::ID, "fallback_data")?);
    rt::gset(n::G_ack, rt::import_from(crate::memory::ID, "ack")?);
    rt::gset(n::G_BEEN_ON_A_STRETCH, rt::pattern(rt::k(K + 24), &V::Int(2))?);
    rt::gset(n::G_POINTER_STRETCH, rt::k(K + 25).clone());
    rt::gset(n::G_SPENT_ON_A_STRETCH, rt::pattern(rt::k(K + 26), &V::Int(2))?);
    rt::gset(n::G_TAKEN_A_STRETCH, rt::pattern(rt::k(K + 27), &V::Int(2))?);
    rt::gset(n::G_VISITING_STRETCH, rt::k(K + 28).clone());
    rt::gset(n::G_STRETCH_IS_FINISHED, rt::k(K + 29).clone());
    rt::gset(n::G_QUEUE_STRETCH, rt::k(K + 30).clone());
    rt::gset(n::G_WITH_THEIR_OWN, rt::k(K + 31).clone());
    rt::gset(n::G_WAITING_AFTER_THE_STRETCH, rt::k(K + 32).clone());
    rt::gset(n::G_VIGIL, rt::pattern(rt::k(K + 33), &V::Int(0))?);
    rt::gset(n::G_NOT_A_SPENT_JOB, rt::k(K + 34).clone());
    rt::gset(n::G_WAITING_STRETCH, rt::k(K + 35).clone());
    rt::gset(n::G_CARING_STRETCH, rt::k(K + 36).clone());
    rt::gset(n::G_UP_WITH_A_PERSON, rt::pattern(rt::k(K + 37), &V::Int(2))?);
    rt::gset(n::G_EFFORT_STRETCH, rt::k(K + 38).clone());
    rt::gset(n::G_NOT_A_STRETCH_JOB, rt::k(K + 39).clone());
    rt::gset(n::G_WAITING_STRETCH_SAID_BACK, rt::k(K + 40).clone());
    rt::gset(n::G_EFFORT_STRETCH_SAID_BACK, rt::k(K + 41).clone());
    rt::gset(n::G_CARING_STRETCH_SAID_BACK, rt::k(K + 42).clone());
    rt::gset(n::G_QUEUE_STRETCH_SAID_BACK, rt::k(K + 43).clone());
    rt::gset(n::G_VISITING_STRETCH_SAID_BACK, rt::k(K + 44).clone());
    rt::gset(n::G_VISITING_SOMEBODY_SAID_BACK, rt::k(K + 45).clone());
    rt::gset(n::G_SOMEBODY_ELSE_IN_IT, rt::k(K + 46).clone());
    rt::gset(n::G_WAITING_ON_THEIR_OWN, rt::k(K + 47).clone());
    rt::gset(n::G_WAITING_FOR_A_PERSON, rt::pattern(rt::k(K + 48 /* \\b(?:for|on)\\s+(?:him|her|them)\\s+(?:to|about)\\b */), &V::Int(2))?);
    rt::gset(n::G_WAITING_ON_THEIR_OWN_SAID_BACK, rt::k(K + 49).clone());
    rt::gset(n::G_WAITING_TO_TALK, rt::k(K + 50).clone());
    rt::gset(n::G_TALKING_TO_A_PLACE, rt::pattern(rt::k(K + 51), &V::Int(2))?);
    rt::gset(n::G_TALKING_STRETCH_SAID_BACK, rt::k(K + 52).clone());
    rt::gset(n::G_STRETCH_STARTS_UPPER, rt::b(B::frozenset, &[rt::k(K + 53).clone()], &[])?);
    rt::gset(n::G__the_stretch_said_back, rt::def(&SIG__the_stretch_said_back, vec![], self::_the_stretch_said_back));
    rt::gset(n::G__names_one_of, rt::def(&SIG__names_one_of, vec![], self::_names_one_of));
    rt::gset(n::G__the_shape, rt::def(&SIG__the_shape, vec![], self::_the_shape));
    rt::gset(n::G_reads_as_a_long_stretch, rt::def(&SIG_reads_as_a_long_stretch, vec![], self::reads_as_a_long_stretch));
    rt::gset(n::G_the_stretch_pool, rt::def(&SIG_the_stretch_pool, vec![V::Undef, V::Undef, rt::k(K + 7 /*  */).clone()], self::the_stretch_pool));
    rt::gset(n::G__only_a_placeholder, rt::def(&SIG__only_a_placeholder, vec![], self::_only_a_placeholder));
    rt::gset(n::G_the_stretch_said_back, rt::def(&SIG_the_stretch_said_back, vec![], self::the_stretch_said_back));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
