//! Generated from `bot/memory/passing_the_time.py` by tools/py2rs.py.
//!
//! Where the person is, and what they are up to right now.
//!
//! A chat is not only questions. People open with a line about the moment they are in - "im on the
//! bus", "waiting for the bus", "im having a lazy day" - and there is nothing in it to answer, so
//! every module that answers a request declined it and the turn ended at the fallback: the shrug
//! ("Got it. Is there anything you'd like a hand with?"), the filing cabinet ("Noted: quiet day
//! today."), or the wrong card altogether ("its been a slow day" got advice about a slow boiler).
//!
//! The reply a friend gives is short. It says the line back in a word ("queues are the worst"),
//! adds one thing that fits that kind of wait or ride or slow day, and leaves the door open for
//! whatever is behind the line, because there usually is something. Four things keep it from being
//! the stock line this file exists to replace:
//!
//! * only the whole line counts, so "im on the bus and my stop is coming up, how do i get to the
//!   station" is a question with a place in it and stays with the module that answers it.
//! * a line that names where they are and nothing else is the same reading, and on main it was
//!   answered with the shrug or the filing cabinet: "im at work", "im at the gym", "im at the
//!   library", "im at nans", "im at the hospital". The reply is about being there with something to
//!   ask, never about the place, so it fits every place equally. A job in progress ("im painting the
//!   hall") is not here: the cards and the pools already answer that better than a line about being
//!   somewhere would.
//! * the pool is chosen by the shape of the line - a wait, a journey, a bed, a slow day - never by
//!   the words of the place in it, so the reply cannot be pasted onto a different kind of line.
//! * not every line in a pool ends in a question. A question on the end of every reply turns a chat
//!   into an interview, and the person said something rather than asked.
//! * the one place where the reply is about what the person should do next is the car: a person
//!   typing on the move is driving, and no chat is worth a glance off the road.
//!
//! The lines are grouped here rather than spread through the chat module because they are the same
//! reading - the person's own moment - and each group needs its own small pool to stay varied.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 348;
const K: u32 = 60053;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 27427;
    pub const G_pick: u32 = 27428;
    pub const G__LEAD: u32 = 27429;
    pub const G__TAIL: u32 = 27430;
    pub const G__END: u32 = 27431;
    pub const G__WAITING: u32 = 27432;
    pub const G__MOVING: u32 = 27433;
    pub const G__IN_THE_CAR: u32 = 27434;
    pub const G__SLOW: u32 = 27435;
    pub const G__IN_BED: u32 = 27436;
    pub const G__SOFA: u32 = 27437;
    pub const G__ON_A_BREAK: u32 = 27438;
    pub const G__AT_WORK: u32 = 27439;
    pub const G__AT_THE_GYM: u32 = 27440;
    pub const G__AT_A_DOCTOR: u32 = 27441;
    pub const G__AT_A_PLACE: u32 = 27442;
    pub const G__NOT_A_PLACE: u32 = 27443;
    pub const G_WAITING_REPLIES: u32 = 27444;
    pub const G_MOVING_REPLIES: u32 = 27445;
    pub const G_IN_THE_CAR_REPLIES: u32 = 27446;
    pub const G_SLOW_REPLIES: u32 = 27447;
    pub const G_IN_BED_REPLIES: u32 = 27448;
    pub const G_SOFA_REPLIES: u32 = 27449;
    pub const G_BREAK_REPLIES: u32 = 27450;
    pub const G_AT_WORK_REPLIES: u32 = 27451;
    pub const G_AT_THE_GYM_REPLIES: u32 = 27452;
    pub const G_AT_A_DOCTOR_REPLIES: u32 = 27453;
    pub const G_AT_A_PLACE_REPLIES: u32 = 27454;
    pub const G__HEAVY: u32 = 27455;
    pub const G_A_STRETCH_OF_TIME: u32 = 27456;
    pub const G_A_DAY_TO_COME: u32 = 27457;
    pub const G__the_chat_is_heavy: u32 = 27458;
    pub const G_reply: u32 = 27459;
}


/// True when the turns just before this one were about something heavy.
///
/// The store holds the turns before this one (the line being answered is added after the reply
/// is chosen), so the last two of them decide: a moment line three turns after a disclosure is a
/// change of subject and can be answered.
pub fn _the_chat_is_heavy(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_earlier = V::Undef;
    let mut v_turn = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&{ let o2 = v_memory.clone(); if rt::truthy(&o2) { o2 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 0 /* turns */))? } else { V::None };
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(V::Bool(false));
    }
    v_earlier = V::list({ let mut l3: Vec<V> = Vec::new();
    for x4 in rt::iter(&v_turns)? {
    let v_turn = x4;
    if !(rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::strip(&rt::str(&rt::method(&v_turn, "get", &[rt::k(K + 1 /* user */).clone(), rt::k(K + 2 /*  */).clone()], &[])?))?)) { continue; }
    l3.push(v_turn.clone());
    }
l3 });
    'l6: for x5 in rt::iter(&rt::slice(&v_earlier, &V::Int(-2), &V::None, &V::None)?)? {
        v_turn = x5;
        if rt::truthy(&rt::method(&rt::g(n::G__HEAVY), "search", &[rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::str(&rt::index(&v_turn, rt::k(K + 1 /* user */))?))?], &[])?], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__the_chat_is_heavy: rt::Sig = rt::Sig { name: "_the_chat_is_heavy", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// A short, warm reply to a line about the moment they are in, or None.
pub fn reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_seed = V::Undef;
    v_clean = rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::method(&rt::str(&{ let o7 = v_text.clone(); if rt::truthy(&o7) { o7 } else { rt::k(K + 2 /*  */).clone() } }), "replace", &[rt::k(K + 4 /* ’ */).clone(), rt::k(K + 5 /* ' */).clone()], &[])?)?], &[])?;
    if (!rt::truthy(&v_clean) || rt::gt(&V::int(rt::len(&rt::split(&v_clean)?)?), &V::Int(9))?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_the_chat_is_heavy(&[v_memory.clone()])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_STRETCH_OF_TIME), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_DAY_TO_COME), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_seed = rt::str(&{ let o8 = v_text.clone(); if rt::truthy(&o8) { o8 } else { rt::k(K + 2 /*  */).clone() } });
    if rt::truthy(&rt::method(&rt::g(n::G__ON_A_BREAK), "match", &[v_clean.clone()], &[])?) {
        return Ok(crate::compose::pick(&[rt::g(n::G_BREAK_REPLIES), v_memory.clone(), v_seed.clone()])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__WAITING), "match", &[v_clean.clone()], &[])?) {
        return Ok(crate::compose::pick(&[rt::g(n::G_WAITING_REPLIES), v_memory.clone(), v_seed.clone()])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__IN_THE_CAR), "match", &[v_clean.clone()], &[])?) {
        return Ok(crate::compose::pick(&[rt::g(n::G_IN_THE_CAR_REPLIES), v_memory.clone(), v_seed.clone()])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__MOVING), "match", &[v_clean.clone()], &[])?) {
        return Ok(crate::compose::pick(&[rt::g(n::G_MOVING_REPLIES), v_memory.clone(), v_seed.clone()])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__IN_BED), "match", &[v_clean.clone()], &[])?) {
        return Ok(crate::compose::pick(&[rt::g(n::G_IN_BED_REPLIES), v_memory.clone(), v_seed.clone()])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__SOFA), "match", &[v_clean.clone()], &[])?) {
        return Ok(crate::compose::pick(&[rt::g(n::G_SOFA_REPLIES), v_memory.clone(), v_seed.clone()])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__SLOW), "match", &[v_clean.clone()], &[])?) {
        return Ok(crate::compose::pick(&[rt::g(n::G_SLOW_REPLIES), v_memory.clone(), v_seed.clone()])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__AT_WORK), "match", &[v_clean.clone()], &[])?) {
        return Ok(crate::compose::pick(&[rt::g(n::G_AT_WORK_REPLIES), v_memory.clone(), v_seed.clone()])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__AT_THE_GYM), "match", &[v_clean.clone()], &[])?) {
        return Ok(crate::compose::pick(&[rt::g(n::G_AT_THE_GYM_REPLIES), v_memory.clone(), v_seed.clone()])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__AT_A_DOCTOR), "match", &[v_clean.clone()], &[])?) {
        return Ok(crate::compose::pick(&[rt::g(n::G_AT_A_DOCTOR_REPLIES), v_memory.clone(), v_seed.clone()])?);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__AT_A_PLACE), "match", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__NOT_A_PLACE), "search", &[v_clean.clone()], &[])?)) {
        return Ok(crate::compose::pick(&[rt::g(n::G_AT_A_PLACE_REPLIES), v_memory.clone(), v_seed.clone()])?);
    }
    return Ok(V::None);
}
static SIG_reply: rt::Sig = rt::Sig { name: "reply", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G__LEAD, rt::k(K + 6).clone());
    rt::gset(n::G__TAIL, rt::k(K + 7).clone());
    rt::gset(n::G__END, rt::k(K + 8 /* \\s*(?:[.!]+|lol|ha+|haha|tbh|honestly)*\\s*$ */).clone());
    rt::gset(n::G__WAITING, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G__LEAD, "_LEAD")?, rt::k(K + 9))?, &rt::g_checked(n::G__TAIL, "_TAIL")?)?, &rt::g_checked(n::G__END, "_END")?)?, &V::Int(2))?);
    rt::gset(n::G__MOVING, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G__LEAD, "_LEAD")?, rt::k(K + 10))?, &rt::g_checked(n::G__TAIL, "_TAIL")?)?, &rt::g_checked(n::G__END, "_END")?)?, &V::Int(2))?);
    rt::gset(n::G__IN_THE_CAR, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G__LEAD, "_LEAD")?, rt::k(K + 11))?, &rt::g_checked(n::G__TAIL, "_TAIL")?)?, &rt::g_checked(n::G__END, "_END")?)?, &V::Int(2))?);
    rt::gset(n::G__SLOW, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G__LEAD, "_LEAD")?, rt::k(K + 12))?, &rt::g_checked(n::G__TAIL, "_TAIL")?)?, &rt::g_checked(n::G__END, "_END")?)?, &V::Int(2))?);
    rt::gset(n::G__IN_BED, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G__LEAD, "_LEAD")?, rt::k(K + 13))?, &rt::g_checked(n::G__TAIL, "_TAIL")?)?, &rt::g_checked(n::G__END, "_END")?)?, &V::Int(2))?);
    rt::gset(n::G__SOFA, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G__LEAD, "_LEAD")?, rt::k(K + 14))?, &rt::g_checked(n::G__TAIL, "_TAIL")?)?, &rt::g_checked(n::G__END, "_END")?)?, &V::Int(2))?);
    rt::gset(n::G__ON_A_BREAK, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G__LEAD, "_LEAD")?, rt::k(K + 15))?, &rt::g_checked(n::G__TAIL, "_TAIL")?)?, &rt::g_checked(n::G__END, "_END")?)?, &V::Int(2))?);
    rt::gset(n::G__AT_WORK, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G__LEAD, "_LEAD")?, rt::k(K + 16))?, &rt::g_checked(n::G__TAIL, "_TAIL")?)?, &rt::g_checked(n::G__END, "_END")?)?, &V::Int(2))?);
    rt::gset(n::G__AT_THE_GYM, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G__LEAD, "_LEAD")?, rt::k(K + 17))?, &rt::g_checked(n::G__TAIL, "_TAIL")?)?, &rt::g_checked(n::G__END, "_END")?)?, &V::Int(2))?);
    rt::gset(n::G__AT_A_DOCTOR, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G__LEAD, "_LEAD")?, rt::k(K + 18))?, &rt::g_checked(n::G__TAIL, "_TAIL")?)?, &rt::g_checked(n::G__END, "_END")?)?, &V::Int(2))?);
    rt::gset(n::G__AT_A_PLACE, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G__LEAD, "_LEAD")?, rt::k(K + 19))?, &rt::g_checked(n::G__TAIL, "_TAIL")?)?, &rt::g_checked(n::G__END, "_END")?)?, &V::Int(2))?);
    rt::gset(n::G__NOT_A_PLACE, rt::pattern(rt::k(K + 20), &V::Int(2))?);
    rt::gset(n::G_WAITING_REPLIES, rt::k(K + 21).clone());
    rt::gset(n::G_MOVING_REPLIES, rt::k(K + 22).clone());
    rt::gset(n::G_IN_THE_CAR_REPLIES, rt::k(K + 23).clone());
    rt::gset(n::G_SLOW_REPLIES, rt::k(K + 24).clone());
    rt::gset(n::G_IN_BED_REPLIES, rt::k(K + 25).clone());
    rt::gset(n::G_SOFA_REPLIES, rt::k(K + 26).clone());
    rt::gset(n::G_BREAK_REPLIES, rt::k(K + 27).clone());
    rt::gset(n::G_AT_WORK_REPLIES, rt::k(K + 28).clone());
    rt::gset(n::G_AT_THE_GYM_REPLIES, rt::k(K + 29).clone());
    rt::gset(n::G_AT_A_DOCTOR_REPLIES, rt::k(K + 30).clone());
    rt::gset(n::G_AT_A_PLACE_REPLIES, rt::k(K + 31).clone());
    rt::gset(n::G__HEAVY, rt::pattern(rt::k(K + 32), &V::Int(2))?);
    rt::gset(n::G_A_STRETCH_OF_TIME, rt::pattern(rt::k(K + 33), &V::Int(2))?);
    rt::gset(n::G_A_DAY_TO_COME, rt::pattern(rt::k(K + 34), &V::Int(2))?);
    rt::gset(n::G__the_chat_is_heavy, rt::def(&SIG__the_chat_is_heavy, vec![], self::_the_chat_is_heavy));
    rt::gset(n::G_reply, rt::def(&SIG_reply, vec![], self::reply));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
