//! Generated from `bot/compose/waited_for.py` by tools/py2rs.py.
//!
//! A date somebody else holds: when the thing they are waiting on will be done.
//!
//! "i ordered a new bed" / "how long do i have to wait", "the engineer is coming tuesday" / "will it
//! be fixed by friday", "i want a winter coat" / "will it still be on sale next week" all got the
//! search shrug ("A quick search online will get you a solid answer, and I can help you make sense of
//! what you find"), which names neither the thing nor the place. None of these is a fact about the
//! world that the bot could learn: they are the shop's date, the repairer's date, the offer's end
//! date. So the reply says what is knowable about that kind of wait - what decides it, what the desk
//! will ask for, what the paperwork has on it - and then names the one who settles the rest.
//!
//! It only stands in for a hedge (`pool is UNKNOWN`) and only where the thread says what is being
//! waited on, so a line with its own answer never reaches it.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 117;
const K: u32 = 9451;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 10452;
    pub const G_earlier: u32 = 10453;
    pub const G_A_WAIT_ASK: u32 = 10454;
    pub const G_A_WAIT_LENGTH: u32 = 10455;
    pub const G_ORDER_WORDS: u32 = 10456;
    pub const G_REPAIR_WORDS: u32 = 10457;
    pub const G_BOOKING_WORDS: u32 = 10458;
    pub const G_REPLY_WORDS: u32 = 10459;
    pub const G_OFFER_WORDS: u32 = 10460;
    pub const G_NOT_OURS: u32 = 10461;
    pub const G_THE_ASK: u32 = 10462;
    pub const G_NOTHING_HELD: u32 = 10463;
    pub const G_WAITING_FOR_AN_ORDER: u32 = 10464;
    pub const G_WAITING_FOR_A_REPAIR: u32 = 10465;
    pub const G_WAITING_FOR_A_REPLY: u32 = 10466;
    pub const G_WAITING_FOR_A_BOOKING: u32 = 10467;
    pub const G_WAITING_FOR_AN_OFFER: u32 = 10468;
    pub const G_WAITING_A_DECISION: u32 = 10469;
    pub const G_asks_for_a_date: u32 = 10470;
    pub const G__the_thread: u32 = 10471;
    pub const G__the_kind: u32 = 10472;
    pub const G_for_the_ask: u32 = 10473;
    pub const G_POOLS: u32 = 10474;
}


/// True when the line asks how long a wait is, or whether a date holds.
pub fn asks_for_a_date(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_repaired = a[1].clone();
    let mut v_line = V::Undef;
    'l2: for x1 in rt::iter(&V::tuple(vec![v_clean.clone(), v_repaired.clone()]))? {
        v_line = x1;
        if (rt::truthy(&v_line) && rt::truthy(&rt::method(&rt::g(n::G_A_WAIT_ASK), "search", &[v_line.clone()], &[])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG_asks_for_a_date: rt::Sig = rt::Sig { name: "asks_for_a_date", params: &["clean", "repaired"], positional: 2, vararg: false, kwarg: false };

/// What the person has said lately, this line included, as one lowercase string.
///
/// Only the person's turns: the bot's last answer is written in its own words, and "a guaranteed
/// service such as next-day delivery" about a late sofa put a repairer in a thread about a shop.
pub fn _the_thread(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    v_said = V::list(vec![rt::str(&{ let o3 = v_clean.clone(); if rt::truthy(&o3) { o3 } else { rt::k(K + 0 /*  */).clone() } })]);
    let _ = rt::method(&v_said, "extend", &[rt::slice(&crate::memory::holds::lines(&[v_memory.clone()])?, &V::Int(-4), &V::None, &V::None)?], &[])?;
    return Ok(rt::lower(&rt::method(rt::k(K + 1 /*   */), "join", &[v_said.clone()], &[])?)?);
}
static SIG__the_thread: rt::Sig = rt::Sig { name: "_the_thread", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// 'order' | 'repair' | 'booking' | 'offer' | 'decision' | None for what is being waited on.
///
/// The line itself wins: "should i wait for the sales" is a decision however the thread reads.
/// A repair outranks an order, because the thing that is broken is the thing the date is about.
pub fn _the_kind(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_thread = a[1].clone();
    let mut v_kind = V::Undef;
    let mut v_words = V::Undef;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 2).clone(), { let o4 = v_clean.clone(); if rt::truthy(&o4) { o4 } else { rt::k(K + 0 /*  */).clone() } }], &[])?) {
        return Ok(rt::k(K + 3 /* decision */).clone());
    }
    'l6: for x5 in rt::iter(&V::tuple(vec![V::tuple(vec![rt::k(K + 4 /* repair */).clone(), rt::g(n::G_REPAIR_WORDS)]), V::tuple(vec![rt::k(K + 5 /* order */).clone(), rt::g(n::G_ORDER_WORDS)]), V::tuple(vec![rt::k(K + 6 /* booking */).clone(), rt::g(n::G_BOOKING_WORDS)]), V::tuple(vec![rt::k(K + 7 /* reply */).clone(), rt::g(n::G_REPLY_WORDS)]), V::tuple(vec![rt::k(K + 8 /* offer */).clone(), rt::g(n::G_OFFER_WORDS)])]))? {
        let w7 = x5;
        let u7 = rt::unpack(&w7, 2)?;
        v_kind = u7[0].clone();
        v_words = u7[1].clone();
        if rt::truthy(&rt::method(&v_words, "search", &[v_thread.clone()], &[])?) {
            return Ok(v_kind.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_kind: rt::Sig = rt::Sig { name: "_the_kind", params: &["clean", "thread"], positional: 2, vararg: false, kwarg: false };

/// The pool of lines for this wait, or None when the thread names nothing to wait for.
///
/// None is the answer for most lines: a wait about a body, a death, a pet or a safety thread is
/// somebody else's to settle and is read by the bands above this one.
pub fn for_the_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_repaired = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_thread = V::Undef;
    let mut v_kind = V::Undef;
    if !rt::truthy(&self::asks_for_a_date(&[v_clean.clone(), v_repaired.clone()])?) {
        return Ok(V::None);
    }
    v_thread = self::_the_thread(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&rt::method(&rt::g(n::G_NOT_OURS), "search", &[v_thread.clone()], &[])?) {
        return Ok(V::None);
    }
    v_kind = self::_the_kind(&[v_clean.clone(), v_thread.clone()])?;
    if rt::eq_str(&v_kind, "decision") {
        return Ok(rt::g(n::G_WAITING_A_DECISION));
    }
    if rt::eq_str(&v_kind, "repair") {
        return Ok(rt::g(n::G_WAITING_FOR_A_REPAIR));
    }
    if rt::eq_str(&v_kind, "order") {
        return Ok(rt::g(n::G_WAITING_FOR_AN_ORDER));
    }
    if rt::eq_str(&v_kind, "booking") {
        return Ok(rt::g(n::G_WAITING_FOR_A_BOOKING));
    }
    if rt::eq_str(&v_kind, "reply") {
        return Ok(rt::g(n::G_WAITING_FOR_A_REPLY));
    }
    if rt::eq_str(&v_kind, "offer") {
        return Ok(rt::g(n::G_WAITING_FOR_AN_OFFER));
    }
    return Ok(rt::g(n::G_NOTHING_HELD));
}
static SIG_for_the_ask: rt::Sig = rt::Sig { name: "for_the_ask", params: &["clean", "repaired", "memory"], positional: 3, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_earlier, rt::import_from(crate::memory::ID, "holds")?);
    rt::gset(n::G_A_WAIT_ASK, rt::pattern(rt::k(K + 9), &V::Int(0))?);
    rt::gset(n::G_A_WAIT_LENGTH, rt::pattern(rt::k(K + 10), &V::Int(0))?);
    rt::gset(n::G_ORDER_WORDS, rt::pattern(rt::k(K + 11), &V::Int(0))?);
    rt::gset(n::G_REPAIR_WORDS, rt::pattern(rt::k(K + 12), &V::Int(0))?);
    rt::gset(n::G_BOOKING_WORDS, rt::pattern(rt::k(K + 13), &V::Int(0))?);
    rt::gset(n::G_REPLY_WORDS, rt::pattern(rt::k(K + 14), &V::Int(0))?);
    rt::gset(n::G_OFFER_WORDS, rt::pattern(rt::k(K + 15), &V::Int(0))?);
    rt::gset(n::G_NOT_OURS, rt::pattern(rt::k(K + 16), &V::Int(0))?);
    rt::gset(n::G_THE_ASK, rt::k(K + 17).clone());
    rt::gset(n::G_NOTHING_HELD, rt::k(K + 18).clone());
    rt::gset(n::G_WAITING_FOR_AN_ORDER, rt::k(K + 19).clone());
    rt::gset(n::G_WAITING_FOR_A_REPAIR, rt::k(K + 20).clone());
    rt::gset(n::G_WAITING_FOR_A_REPLY, rt::k(K + 21).clone());
    rt::gset(n::G_WAITING_FOR_A_BOOKING, rt::k(K + 22).clone());
    rt::gset(n::G_WAITING_FOR_AN_OFFER, rt::k(K + 23).clone());
    rt::gset(n::G_WAITING_A_DECISION, rt::k(K + 24).clone());
    rt::gset(n::G_asks_for_a_date, rt::def(&SIG_asks_for_a_date, vec![V::Undef, V::None], self::asks_for_a_date));
    rt::gset(n::G__the_thread, rt::def(&SIG__the_thread, vec![], self::_the_thread));
    rt::gset(n::G__the_kind, rt::def(&SIG__the_kind, vec![], self::_the_kind));
    rt::gset(n::G_for_the_ask, rt::def(&SIG_for_the_ask, vec![], self::for_the_ask));
    rt::gset(n::G_POOLS, V::tuple(vec![rt::g_checked(n::G_WAITING_FOR_AN_ORDER, "WAITING_FOR_AN_ORDER")?, rt::g_checked(n::G_WAITING_FOR_A_REPAIR, "WAITING_FOR_A_REPAIR")?, rt::g_checked(n::G_WAITING_FOR_A_BOOKING, "WAITING_FOR_A_BOOKING")?, rt::g_checked(n::G_WAITING_FOR_A_REPLY, "WAITING_FOR_A_REPLY")?, rt::g_checked(n::G_WAITING_FOR_AN_OFFER, "WAITING_FOR_AN_OFFER")?, rt::g_checked(n::G_WAITING_A_DECISION, "WAITING_A_DECISION")?, rt::g_checked(n::G_NOTHING_HELD, "NOTHING_HELD")?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
