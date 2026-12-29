//! Generated from `bot/compose/setting_off.py` by tools/py2rs.py.
//!
//! What time to set off: the composer names where to look, and never how the time is worked out.
//!
//! "What time should i leave", "how early should i get there" and "when should i leave for the station"
//! reached the search hedge - "That's beyond what I know well, sorry. Searching for it will turn up
//! better sources than I can offer" - and "what time do i need to leave" got the live-timetable line:
//! "I can't check live times, sorry. The operator's app (or the board at the stop) is the one that
//! knows". Both name where to look and neither says how the answer is worked out, which is the part
//! that can be said: the hour they have to be there, minus the journey, minus the finding-the-door.
//!
//! So this answers with the method, says in a few words what it cannot see (today's traffic, the
//! timetable) and where that is (a planner, the operator's app, on the morning), and asks for the one
//! thing only the person knows when the line does not carry it. Where the hour is already in the line
//! it finishes the sum with them instead of asking for it again.
//!
//! The fences are the entries that already answer and the lines that are not a journey. An airport, a
//! flight, a train, a cruise, an interview and an appointment each have a card with their own figure,
//! and those answer the composer before this reader is reached, so they keep their turn. Leaving a
//! person, a job or a country is a different decision ("when should i leave him", "should i leave my
//! job"), leaving the light on or a message is not a departure, and somebody else's timetable ("what
//! time does the bus leave") is the operator's. A statement with the same words in it is not an ask
//! ("i will call you when i get there"), so the question has to be a question: the asking word and
//! then the verb and then them - "what time should i leave", "when do we need to set off".

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 94;
const K: u32 = 8059;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 9275;
    pub const G_ASK_SHAPE: u32 = 9276;
    pub const G_ASK_LATEST: u32 = 9277;
    pub const G_FIRST_PERSON: u32 = 9278;
    pub const G_THEIR_OWN_CHOICE: u32 = 9279;
    pub const G_SOMEBODY_ELSE: u32 = 9280;
    pub const G_SETTING_OFF: u32 = 9281;
    pub const G_NOT_A_JOURNEY: u32 = 9282;
    pub const G_SET_OFF_A_THING: u32 = 9283;
    pub const G_THEIR_TIMETABLE: u32 = 9284;
    pub const G_A_TIME_GIVEN: u32 = 9285;
    pub const G_THE_HOUR_IS_FIXED: u32 = 9286;
    pub const G_A_DESTINATION: u32 = 9287;
    pub const G_POINTERS: u32 = 9288;
    pub const G_NEEDS_THE_HOUR: u32 = 9289;
    pub const G_THE_HOUR_IS_KNOWN: u32 = 9290;
    pub const G_THE_HOUR_THEY_SAID: u32 = 9291;
    pub const G_A_PLACE_NAMED: u32 = 9292;
    pub const G__the_hour_already_said: u32 = 9293;
    pub const G_is_a_pointer: u32 = 9294;
    pub const G_reads_it: u32 = 9295;
    pub const G__choose: u32 = 9296;
    pub const G_answer_for: u32 = 9297;
}


/// The hour the person fixed a line or two back, with the preposition off it: "9", "2.30pm".
pub fn _the_hour_already_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    let mut v_hour = V::Undef;
    v_turns = V::list({ let mut l1: Vec<V> = Vec::new();
    for x2 in rt::iter(&{ let o3 = rt::get(&{ let o5 = v_memory.clone(); if rt::truthy(&o5) { o5 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 0 /* turns */))?; if rt::truthy(&o3) { o3 } else { V::list(vec![]) } })? {
    let v_t = x2;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l1.push(v_t.clone());
    }
l1 });
    'l7: for x6 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_turns, &V::Int(-2), &V::None, &V::None)?], &[])?)? {
        v_turn = x6;
        v_said = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o8 = rt::get(&v_turn, rt::k(K + 3 /* user */))?; if rt::truthy(&o8) { o8 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?;
        if (!rt::truthy(&v_said) || !rt::truthy(&rt::method(&rt::g(n::G_THE_HOUR_IS_FIXED), "search", &[v_said.clone()], &[])?)) {
            continue 'l7;
        }
        v_found = rt::method(&rt::g(n::G_A_TIME_GIVEN), "search", &[v_said.clone()], &[])?;
        if !rt::truthy(&v_found) {
            continue 'l7;
        }
        v_hour = rt::b(B::re_sub, &[rt::k(K + 4 /* ^(?:at|by|for|before|until|till)\\s+ */).clone(), rt::k(K + 2 /*  */).clone(), rt::strip(&rt::method(&v_found, "group", &[V::Int(0)], &[])?)?], &[])?;
        return Ok(v_hour.clone());
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG__the_hour_already_said: rt::Sig = rt::Sig { name: "_the_hour_already_said", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the composer's line names where to look rather than giving an answer.
pub fn is_a_pointer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o9 = v_reply.clone(); if rt::truthy(&o9) { o9 } else { rt::k(K + 2 /*  */).clone() } }))?;
    return Ok(V::Bool({ let mut r10 = false;
    'g10: for x11 in rt::iter(&rt::g(n::G_POINTERS))? {
    let v_shape = x11;
    if rt::contains(&v_said, &v_shape)? { r10 = true; break 'g10; }
    }
r10 }));
}
static SIG_is_a_pointer: rt::Sig = rt::Sig { name: "is_a_pointer", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// True for a question about what time the person should set off.
pub fn reads_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o12 = v_text.clone(); if rt::truthy(&o12) { o12 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G_ASK_SHAPE), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_ASK_LATEST), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G_FIRST_PERSON), "search", &[v_said.clone()], &[])?) || (rt::truthy(&rt::method(&rt::g(n::G_THEIR_OWN_CHOICE), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_SOMEBODY_ELSE), "search", &[v_said.clone()], &[])?))) {
        return Ok(V::Bool(false));
    }
    if !{ let mut r13 = false;
    'g13: for x14 in rt::iter(&rt::g(n::G_SETTING_OFF))? {
    let v_verb = x14;
    if rt::contains(&v_said, &v_verb)? { r13 = true; break 'g13; }
    }
r13 } {
        return Ok(V::Bool(false));
    }
    if { let mut r15 = false;
    'g15: for x16 in rt::iter(&rt::g(n::G_NOT_A_JOURNEY))? {
    let v_fence = x16;
    if rt::contains(&v_said, &v_fence)? { r15 = true; break 'g15; }
    }
r15 } {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_SET_OFF_A_THING), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_THEIR_TIMETABLE), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG_reads_it: rt::Sig = rt::Sig { name: "reads_it", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn _choose(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_pool = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_line = V::Undef;
    v_turns = { let o17 = rt::get(&{ let o19 = v_memory.clone(); if rt::truthy(&o19) { o19 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 0 /* turns */))?; if rt::truthy(&o17) { o17 } else { V::list(vec![]) } };
    v_last = rt::k(K + 2 /*  */).clone();
    if (rt::truthy(&v_turns) && rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict])) {
        v_last = rt::str(&{ let o20 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 5 /* bot */))?; if rt::truthy(&o20) { o20 } else { rt::k(K + 2 /*  */).clone() } });
    }
    'l22: for x21 in rt::iter(&v_pool)? {
        v_line = x21;
        if (!rt::truthy(&v_last) || !rt::contains(&v_last, &rt::slice(&v_line, &V::None, &V::Int(30), &V::None)?)?) {
            return Ok(v_line.clone());
        }
    }
    return Ok(rt::index(&v_pool, &V::Int(0))?);
}
static SIG__choose: rt::Sig = rt::Sig { name: "_choose", params: &["pool", "memory"], positional: 2, vararg: false, kwarg: false };

/// The method for working out a leaving time, or None.
pub fn answer_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_hour = V::Undef;
    if !rt::truthy(&self::reads_it(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    v_said = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o23 = v_text.clone(); if rt::truthy(&o23) { o23 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?;
    if rt::truthy(&rt::method(&rt::g(n::G_A_TIME_GIVEN), "search", &[v_said.clone()], &[])?) {
        return Ok(self::_choose(&[rt::g(n::G_THE_HOUR_IS_KNOWN), v_memory.clone()])?);
    }
    v_hour = self::_the_hour_already_said(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_hour) {
        return Ok(self::_choose(&[V::tuple({ let mut l24: Vec<V> = Vec::new();
        for x25 in rt::iter(&rt::g(n::G_THE_HOUR_THEY_SAID))? {
        let v_line = x25;
        l24.push(rt::rem(&v_line, &v_hour)?);
        }
l24 }), v_memory.clone()])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_DESTINATION), "search", &[v_said.clone()], &[])?) {
        return Ok(self::_choose(&[rt::g(n::G_A_PLACE_NAMED), v_memory.clone()])?);
    }
    return Ok(self::_choose(&[rt::g(n::G_NEEDS_THE_HOUR), v_memory.clone()])?);
}
static SIG_answer_for: rt::Sig = rt::Sig { name: "answer_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_ASK_SHAPE, rt::pattern(rt::k(K + 6), &V::Int(0))?);
    rt::gset(n::G_ASK_LATEST, rt::pattern(rt::k(K + 7), &V::Int(0))?);
    rt::gset(n::G_FIRST_PERSON, rt::pattern(rt::k(K + 8), &V::Int(0))?);
    rt::gset(n::G_THEIR_OWN_CHOICE, rt::pattern(rt::k(K + 9), &V::Int(0))?);
    rt::gset(n::G_SOMEBODY_ELSE, rt::pattern(rt::k(K + 10), &V::Int(0))?);
    rt::gset(n::G_SETTING_OFF, rt::k(K + 11).clone());
    rt::gset(n::G_NOT_A_JOURNEY, rt::k(K + 12).clone());
    rt::gset(n::G_SET_OFF_A_THING, rt::pattern(rt::k(K + 13), &V::Int(0))?);
    rt::gset(n::G_THEIR_TIMETABLE, rt::pattern(rt::k(K + 14), &V::Int(0))?);
    rt::gset(n::G_A_TIME_GIVEN, rt::pattern(rt::k(K + 15), &V::Int(2))?);
    rt::gset(n::G_THE_HOUR_IS_FIXED, rt::pattern(rt::k(K + 16), &V::Int(0))?);
    rt::gset(n::G_A_DESTINATION, rt::pattern(rt::k(K + 17), &V::Int(0))?);
    rt::gset(n::G_POINTERS, rt::k(K + 18).clone());
    rt::gset(n::G_NEEDS_THE_HOUR, rt::k(K + 19).clone());
    rt::gset(n::G_THE_HOUR_IS_KNOWN, rt::k(K + 20).clone());
    rt::gset(n::G_THE_HOUR_THEY_SAID, rt::k(K + 21).clone());
    rt::gset(n::G_A_PLACE_NAMED, rt::k(K + 22).clone());
    rt::gset(n::G__the_hour_already_said, rt::def(&SIG__the_hour_already_said, vec![], self::_the_hour_already_said));
    rt::gset(n::G_is_a_pointer, rt::def(&SIG_is_a_pointer, vec![], self::is_a_pointer));
    rt::gset(n::G_reads_it, rt::def(&SIG_reads_it, vec![], self::reads_it));
    rt::gset(n::G__choose, rt::def(&SIG__choose, vec![], self::_choose));
    rt::gset(n::G_answer_for, rt::def(&SIG_answer_for, vec![V::Undef, V::None], self::answer_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
