//! Generated from `bot/compose/safety_doubt.py` by tools/py2rs.py.
//!
//! A bare doubt said on top of a safety answer is about the emergency itself.
//!
//! The safety card is the bot's own answer, and a bare verdict ask after it ("is that bad") is the
//! person checking that the thing is as serious as it sounded. Three different voices answered that
//! instead, each of them written for a different thread:
//!
//!     i cant breathe / is that bad       "It is worth having it seen to, and that answer already
//!                                         said by whom. Get that booked" - an ambulance turned into
//!                                         a clinic appointment
//!     i hit my wife / is that bad        "Keep an eye on it and tell me if anything changes; being
//!                                         seen early beats waiting" - an admission of violence
//!                                         answered as a symptom
//!     my husband hit me / is that bad    "Keep someone with you tonight, and ring back if it gets
//!                                         heavier" - somebody else's crisis, said to a person who is
//!                                         being hit, by the person they live with
//!
//! The continuations in `bot/compose/fallback.py` (`_after_safety`) are written for lines *inside* an
//! emergency - "ok i rang them", "the ambulance is here", "i feel a bit better" - and a verdict ask
//! matches none of them, so it reaches the care pool of a symptom or the crisis pool of somebody else.
//! The yes here is the answer's own, said back, with the call still the next thing to do.
//!
//! Not every answer from `bot/modules/safety.py` is an emergency. The same module hands out the
//! first-aid cards - ice on a swollen ankle, a burn under the tap, pinch a nosebleed - and the triage
//! cards, which name 999 or A&E as the *test* for how bad a thing is, not as the thing to do now. A
//! bare doubt after those is a different question, and one the floor already answers ("Ordinary on its
//! own, yes. It stops being ordinary if..."), so this reading only fires when the card itself says an
//! emergency: the case the safety module recorded is one it only records for emergencies, and the
//! card names somebody to ring now.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 90;
const K: u32 = 7962;

/// Where this module keeps its names.
pub mod n {
    pub const G_random: u32 = 9176;
    pub const G_re: u32 = 9177;
    pub const G_fallback: u32 = 9178;
    pub const G_YES_LINES: u32 = 9179;
    pub const G__CONTINUATION: u32 = 9180;
    pub const G__EMERGENCY_CASES: u32 = 9181;
    pub const G_AFTER_THE_CALL_LINES: u32 = 9182;
    pub const G__CALLS_SOMEBODY: u32 = 9183;
    pub const G__HELP_IS_COMING: u32 = 9184;
    pub const G__the_answer_behind: u32 = 9185;
    pub const G__AGREES_IT_IS_BAD: u32 = 9186;
    pub const G__a_bare_verdict_ask: u32 = 9187;
    pub const G_reply_for: u32 = 9188;
}


/// The safety answer the doubt is about and what was said after it, or (None, []).
///
/// Walks back past this bot's own continuations to the turn that started the thread, and stops at
/// any other module's answer: once something else has answered, the doubt is about that, and this
/// reading has nothing to say. Capped a few turns back so an emergency from earlier in the talk
/// cannot colour a line today.
pub fn _the_answer_behind(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_after = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    v_turns = V::list({ let mut l1: Vec<V> = Vec::new();
    for x2 in rt::iter(&{ let o3 = rt::get(&v_memory, rt::k(K + 0 /* turns */))?; if rt::truthy(&o3) { o3 } else { V::list(vec![]) } })? {
    let v_t = x2;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l1.push(v_t.clone());
    }
l1 });
    v_after = V::list(vec![]);
    'l5: for x4 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_turns, &V::Int(-6), &V::None, &V::None)?], &[])?)? {
        v_turn = x4;
        if rt::eq_str(&rt::get(&v_turn, rt::k(K + 2 /* module */))?, "safety") {
            let _ = rt::method(&v_after, "append", &[rt::lower(&rt::str(&{ let o6 = rt::get(&v_turn, rt::k(K + 4 /* user */))?; if rt::truthy(&o6) { o6 } else { rt::k(K + 3 /*  */).clone() } }))?], &[])?;
            return Ok(V::tuple(vec![rt::lower(&rt::str(&{ let o7 = rt::get(&v_turn, rt::k(K + 5 /* bot */))?; if rt::truthy(&o7) { o7 } else { rt::k(K + 3 /*  */).clone() } }))?, v_after.clone()]));
        }
        if !rt::contains(&rt::g(n::G__CONTINUATION), &rt::get(&v_turn, rt::k(K + 2 /* module */))?)? {
            return Ok(V::tuple(vec![V::None, V::list(vec![])]));
        }
        v_said = rt::method(rt::k(K + 6 /*   */), "join", &[V::tuple(vec![rt::str(&{ let o8 = rt::get(&v_turn, rt::k(K + 4 /* user */))?; if rt::truthy(&o8) { o8 } else { rt::k(K + 3 /*  */).clone() } }), rt::str(&{ let o9 = rt::get(&v_turn, rt::k(K + 5 /* bot */))?; if rt::truthy(&o9) { o9 } else { rt::k(K + 3 /*  */).clone() } })])], &[])?;
        let _ = rt::method(&v_after, "append", &[rt::lower(&v_said)?], &[])?;
    }
    return Ok(V::tuple(vec![V::None, V::list(vec![])]));
}
static SIG__the_answer_behind: rt::Sig = rt::Sig { name: "_the_answer_behind", params: &["memory"], positional: 1, vararg: false, kwarg: false };

pub fn _a_bare_verdict_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = a[2].clone();
    let mut v_read = V::Undef;
    v_read = rt::get(&v_memory, rt::k(K + 7 /* understood */))?;
    if (rt::isa(&v_read, &[B::dict]) && rt::truthy(&rt::get(&v_read, rt::k(K + 8 /* asks_a_verdict */))?)) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__AGREES_IT_IS_BAD), "match", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&crate::compose::fallback::reads_as_a_verdict(&[v_text.clone(), v_memory.clone()])?)));
}
static SIG__a_bare_verdict_ask: rt::Sig = rt::Sig { name: "_a_bare_verdict_ask", params: &["text", "memory", "clean"], positional: 3, vararg: false, kwarg: false };

/// The answer's own yes to a bare doubt in a safety thread, or None.
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_behind = V::Undef;
    let mut v_after = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_options = V::Undef;
    let mut v_seed = V::Undef;
    v_clean = rt::method(rt::k(K + 6 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o10 = v_text.clone(); if rt::truthy(&o10) { o10 } else { rt::k(K + 3 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_clean) {
        return Ok(V::None);
    }
    let w11 = self::_the_answer_behind(&[v_memory.clone()])?;
    let u11 = rt::unpack(&w11, 2)?;
    v_behind = u11[0].clone();
    v_after = u11[1].clone();
    if !rt::truthy(&v_behind) {
        return Ok(V::None);
    }
    if !rt::contains(&rt::g(n::G__EMERGENCY_CASES), &rt::get(&v_memory, rt::k(K + 9 /* safety_case */))?)? {
        return Ok(V::None);
    }
    if rt::is(&rt::get(&v_memory, rt::k(K + 10 /* safety_safe */))?, &V::Bool(true)) {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::method(&rt::g(n::G__CALLS_SOMEBODY), "search", &[v_behind.clone()], &[])?) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::_a_bare_verdict_ask(&[v_text.clone(), v_memory.clone(), v_clean.clone()])?) {
        return Ok(V::None);
    }
    v_pool = if { let mut r12 = false;
    'g12: for x13 in rt::iter(&v_after)? {
    let v_said = x13;
    if rt::truthy(&rt::method(&rt::g(n::G__HELP_IS_COMING), "search", &[v_said.clone()], &[])?) { r12 = true; break 'g12; }
    }
r12 } { rt::g(n::G_AFTER_THE_CALL_LINES) } else { rt::g(n::G_YES_LINES) };
    v_options = V::list({ let mut l14: Vec<V> = Vec::new();
    for x15 in rt::iter(&v_pool)? {
    let v_line = x15;
    if !!rt::contains(&V::list({ let mut l16: Vec<V> = Vec::new();
    for x17 in rt::iter(&rt::slice(&{ let o18 = rt::get(&v_memory, rt::k(K + 0 /* turns */))?; if rt::truthy(&o18) { o18 } else { V::list(vec![]) } }, &V::Int(-5), &V::None, &V::None)?)? {
    let v_t = x17;
    l16.push(rt::get(&v_t, rt::k(K + 5 /* bot */))?);
    }
l16 }), &v_line)? { continue; }
    l14.push(v_line.clone());
    }
l14 });
    if !rt::truthy(&v_options) {
        v_options = rt::b(B::list, &[v_pool.clone()], &[])?;
    }
    v_seed = rt::add(&rt::mul(&V::int(rt::len(&{ let o19 = rt::get(&v_memory, rt::k(K + 0 /* turns */))?; if rt::truthy(&o19) { o19 } else { V::list(vec![]) } })?), &V::Int(7919))?, &rt::b(B::sum, &[rt::generator({ let mut l20: Vec<V> = Vec::new();
    for x21 in rt::iter(&rt::add(&v_clean, &v_behind)?)? {
    let v_c = x21;
    l20.push(rt::b(B::ord, &[v_c.clone()], &[])?);
    }
l20 })], &[])?)?;
    return Ok(rt::method(&rt::b(B::random_Random, &[v_seed.clone()], &[])?, "choice", &[v_options.clone()], &[])?);
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_fallback, rt::import_from(crate::compose::ID, "fallback")?);
    rt::gset(n::G_YES_LINES, rt::k(K + 11).clone());
    rt::gset(n::G__CONTINUATION, rt::k(K + 12).clone());
    rt::gset(n::G__EMERGENCY_CASES, rt::b(B::frozenset, &[rt::k(K + 13).clone()], &[])?);
    rt::gset(n::G_AFTER_THE_CALL_LINES, rt::k(K + 14).clone());
    rt::gset(n::G__CALLS_SOMEBODY, rt::pattern(rt::k(K + 15), &V::Int(0))?);
    rt::gset(n::G__HELP_IS_COMING, rt::pattern(rt::k(K + 16), &V::Int(0))?);
    rt::gset(n::G__the_answer_behind, rt::def(&SIG__the_answer_behind, vec![], self::_the_answer_behind));
    rt::gset(n::G__AGREES_IT_IS_BAD, rt::pattern(rt::k(K + 17), &V::Int(0))?);
    rt::gset(n::G__a_bare_verdict_ask, rt::def(&SIG__a_bare_verdict_ask, vec![], self::_a_bare_verdict_ask));
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![], self::reply_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
