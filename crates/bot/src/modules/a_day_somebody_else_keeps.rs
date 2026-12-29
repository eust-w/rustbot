//! Generated from `bot/modules/a_day_somebody_else_keeps.py` by tools/py2rs.py.
//!
//! A day that belongs to a school or a club is named for whoever keeps it, not searched for.
//!
//! "What time does my son finish school" and "what time does my class start" reached the composer's
//! hedge - "I don't know enough to answer that honestly. A search should sort you out quickly", or
//! "That's beyond what I know well, sorry" - which names neither whose timetable it is nor where the
//! times live. Nobody can search that answer out of the air either: the finish time is set by the
//! school, the club or the class, and the one place that has it is their office, their app, the
//! newsletter or the letter.
//!
//! Each line leads with the part that is knowable - a school day holds steady through a term, and it
//! is the last day of term, an inset day or a trip that moves it; a class moves more often, because a
//! session can be cancelled or a tutor changed - then names who has the rest, then offers the part
//! that can still be done here: the arithmetic on the journey or the rest of the day. No time is ever
//! given, because none is known.
//!
//! The fences are the entries that already answer. Their own shift keeps the rota line ("what time do
//! i finish work"), a bus or a train keeps the operator's ("what time does my bus leave"), a surgery
//! keeps the record line ("what time does my appointment start"), and an exam or a results day is the
//! health record's, not a timetable's. A child's ordinary evening ("my son wont eat vegetables") is
//! not a timetable at all, and the ask pattern needs a start or finish verb to match at all.
//!
//! This sits above the greeting band (PRIORITY -1000) and below every knowledge module, so it only
//! ever answers a line no entry reached: a term-dates card, a starting-school card or an answers card
//! keeps its turn.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 408;
const K: u32 = 65982;

/// Where this module keeps its names.
pub mod n {
    pub const G_random: u32 = 32188;
    pub const G_re: u32 = 32189;
    pub const G_last_bot: u32 = 32190;
    pub const G_PRIORITY: u32 = 32191;
    pub const G_MY_CARE_ASK: u32 = 32192;
    pub const G_MY_CARE_NOT: u32 = 32193;
    pub const G_THEIR_CLASS: u32 = 32194;
    pub const G_A_CHILD: u32 = 32195;
    pub const G_SCHOOL_LINES: u32 = 32196;
    pub const G_CLASS_LINES: u32 = 32197;
    pub const G__clean: u32 = 32198;
    pub const G__choose: u32 = 32199;
    pub const G_respond: u32 = 32200;
}


pub fn _clean(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?);
}
static SIG__clean: rt::Sig = rt::Sig { name: "_clean", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// A line from the pool, never the same one twice running, and the same one every run.
///
/// `random.choice` here was unseeded, so the same line at the same turn of the same conversation
/// gave a different sentence in two runs of the bot. Every comparison the swarm makes is a diff of
/// two runs, so that read as a change no commit had made: the seed is the turn count and the line
/// itself, which is what `bot/compose/pick` does for every other pool.
pub fn _choose(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_pool = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = a[2].clone();
    let mut v_last = V::Undef;
    let mut v_fresh = V::Undef;
    let mut v_options = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_seed = V::Undef;
    v_last = rt::strip(&rt::str(&{ let o2 = crate::memory::last_bot(&[v_memory.clone()])?; if rt::truthy(&o2) { o2 } else { rt::k(K + 1 /*  */).clone() } }))?;
    v_fresh = V::list({ let mut l3: Vec<V> = Vec::new();
    for x4 in rt::iter(&v_pool)? {
    let v_line = x4;
    if !!rt::eq(&v_line, &v_last) { continue; }
    l3.push(v_line.clone());
    }
l3 });
    v_options = { let o5 = v_fresh.clone(); if rt::truthy(&o5) { o5 } else { rt::b(B::list, &[v_pool.clone()], &[])? } };
    v_turns = V::list({ let mut l6: Vec<V> = Vec::new();
    for x7 in rt::iter(&{ let o8 = rt::get(&v_memory, rt::k(K + 2 /* turns */))?; if rt::truthy(&o8) { o8 } else { V::list(vec![]) } })? {
    let v_turn = x7;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l6.push(v_turn.clone());
    }
l6 });
    v_seed = rt::add(&rt::mul(&V::int(rt::len(&v_turns)?), &V::Int(7919))?, &rt::b(B::sum, &[rt::generator({ let mut l9: Vec<V> = Vec::new();
    for x10 in rt::iter(&rt::lower(&rt::str(&{ let o11 = v_said.clone(); if rt::truthy(&o11) { o11 } else { rt::k(K + 1 /*  */).clone() } }))?)? {
    let v_c = x10;
    l9.push(rt::b(B::ord, &[v_c.clone()], &[])?);
    }
l9 })], &[])?)?;
    return Ok(rt::method(&rt::b(B::random_Random, &[v_seed.clone()], &[])?, "choice", &[v_options.clone()], &[])?);
}
static SIG__choose: rt::Sig = rt::Sig { name: "_choose", params: &["pool", "memory", "said"], positional: 3, vararg: false, kwarg: false };

pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_pool = V::Undef;
    v_said = self::_clean(&[v_text.clone()])?;
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_MY_CARE_NOT), "search", &[v_said.clone()], &[])?) {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_MY_CARE_ASK), "search", &[v_said.clone()], &[])?) {
        return Ok(V::None);
    }
    v_pool = if (rt::truthy(&rt::method(&rt::g(n::G_THEIR_CLASS), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_CHILD), "search", &[v_said.clone()], &[])?)) { rt::g(n::G_CLASS_LINES) } else { rt::g(n::G_SCHOOL_LINES) };
    return Ok(self::_choose(&[v_pool.clone(), v_memory.clone(), v_said.clone()])?);
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_last_bot, rt::import_from(crate::memory::ID, "last_bot")?);
    rt::gset(n::G_PRIORITY, V::Int(-999));
    rt::gset(n::G_MY_CARE_ASK, rt::pattern(rt::k(K + 3), &V::Int(2))?);
    rt::gset(n::G_MY_CARE_NOT, rt::pattern(rt::k(K + 4), &V::Int(2))?);
    rt::gset(n::G_THEIR_CLASS, rt::pattern(rt::k(K + 5), &V::Int(2))?);
    rt::gset(n::G_A_CHILD, rt::pattern(rt::k(K + 6), &V::Int(2))?);
    rt::gset(n::G_SCHOOL_LINES, rt::k(K + 7).clone());
    rt::gset(n::G_CLASS_LINES, rt::k(K + 8).clone());
    rt::gset(n::G__clean, rt::def(&SIG__clean, vec![], self::_clean));
    rt::gset(n::G__choose, rt::def(&SIG__choose, vec![V::Undef, V::Undef, rt::k(K + 1 /*  */).clone()], self::_choose));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
