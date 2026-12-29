//! Generated from `bot/modules/live_times.py` by tools/py2rs.py.
//!
//! A bus or train time is live, and the bot should say where the next one is.
//!
//! "When is the next bus into town" and "has the 2 oclock train been cancelled" are not plans the
//! person told us about: the answer is a departure board, which the bot cannot see. The memory store
//! read the first as a thing coming up and said "Nothing so far - you haven't mentioned anything
//! coming up", and the knowledge base read the second as a delay-repay claim. Both are the wrong
//! subject for a question about a live service.
//!
//! So this module answers only a line that names a scheduled service and asks for its time or
//! state, and it says the two things a friend can: I cannot see it from here, and the operator's own
//! app or the board at the stop has it. A line with "my" or "our" in it is their own plan and stays
//! with the memory store, and a line about the price or the worth of a ticket is not a time.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 462;
const K: u32 = 69719;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 35382;
    pub const G_PRIORITY: u32 = 35383;
    pub const G_ANSWERS: u32 = 35384;
    pub const G_VEHICLE: u32 = 35385;
    pub const G_TIME: u32 = 35386;
    pub const G_STATUS: u32 = 35387;
    pub const G_PLATFORM: u32 = 35388;
    pub const G_PLACE_OPENING: u32 = 35389;
    pub const G_MONEY: u32 = 35390;
    pub const G_ADVICE: u32 = 35391;
    pub const G_DELAYED: u32 = 35392;
    pub const G_BOARD_ASK: u32 = 35393;
    pub const G_FLIGHT_LIVE: u32 = 35394;
    pub const G_ASK: u32 = 35395;
    pub const G_WHEN_ASK: u32 = 35396;
    pub const G_NEWS: u32 = 35397;
    pub const G_SERVICE: u32 = 35398;
    pub const G__service_named: u32 = 35399;
    pub const G_CLOCK: u32 = 35400;
    pub const G_VEHICLE_STEM: u32 = 35401;
    pub const G__their_own_time: u32 = 35402;
    pub const G__clean: u32 = 35403;
    pub const G_respond: u32 = 35404;
    pub const G_BUS: u32 = 35405;
    pub const G_THE_BOARD_THAT_KEEPS_THEM: u32 = 35406;
    pub const G_RAIL: u32 = 35407;
    pub const G_TRAIN: u32 = 35408;
    pub const G_FLIGHT: u32 = 35409;
    pub const G_FERRY: u32 = 35410;
    pub const G__the_wording: u32 = 35411;
    pub const G_TAKES_AS_IT_COMES: u32 = 35412;
}


pub fn _service_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_words = V::Undef;
    let mut v_name = V::Undef;
    let mut v_dest = V::Undef;
    v_match = rt::method(&rt::g(n::G_SERVICE), "search", &[v_clean.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_words = V::list({ let mut l1: Vec<V> = Vec::new();
    for x2 in rt::iter(&V::tuple(vec![rt::method(&v_match, "group", &[rt::k(K + 0 /* clock */).clone()], &[])?, rt::method(&v_match, "group", &[rt::k(K + 1 /* qual */).clone()], &[])?, rt::method(&v_match, "group", &[rt::k(K + 2 /* vehicle */).clone()], &[])?]))? {
    let v_part = x2;
    if !rt::truthy(&v_part) { continue; }
    l1.push(v_part.clone());
    }
l1 });
    v_name = rt::method(rt::k(K + 3 /*   */), "join", &[v_words.clone()], &[])?;
    if rt::truthy(&rt::method(&v_match, "group", &[rt::k(K + 4 /* dest */).clone()], &[])?) {
        v_dest = rt::index(&rt::b(B::re_split, &[rt::k(K + 5).clone(), rt::method(&v_match, "group", &[rt::k(K + 4 /* dest */).clone()], &[])?], &[])?, &V::Int(0))?;
        v_dest = rt::strip(&rt::b(B::re_sub, &[rt::k(K + 6 /* (?:\\s*\\b(?:of|the|and|a|an|to|from|in|on|at|for|by)\\b)+$ */).clone(), rt::k(K + 7 /*  */).clone(), rt::strip(&v_dest)?], &[("flags", V::Int(2))])?)?;
        if rt::truthy(&v_dest) {
            let z3 = rt::add(&rt::add(&rt::add(rt::k(K + 3 /*   */), &rt::method(&v_match, "group", &[rt::k(K + 8 /* via */).clone()], &[])?)?, rt::k(K + 3 /*   */))?, &v_dest)?;
            rt::iadd(&mut v_name, &z3)?;
        }
    }
    return Ok(v_name.clone());
}
static SIG__service_named: rt::Sig = rt::Sig { name: "_service_named", params: &["clean"], positional: 1, vararg: false, kwarg: false };

pub fn _their_own_time(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_found = V::Undef;
    let mut v_word = V::Undef;
    let mut v_stem = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 9).clone(), v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_found = rt::method(&rt::g(n::G_VEHICLE), "search", &[v_clean.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::Bool(false));
    }
    v_word = rt::lower(&rt::method(&v_found, "group", &[V::Int(0)], &[])?)?;
    v_stem = rt::method(&rt::g(n::G_VEHICLE_STEM), "get", &[v_word.clone(), v_word.clone()], &[])?;
    let r4: Result<(), rt::Exc> = 't4: {
        v_turns = rt::tr!('t4, rt::b(B::list, &[{ let o5 = rt::tr!('t4, rt::get(&v_memory, rt::k(K + 11 /* turns */))); if rt::truthy(&o5) { o5 } else { rt::k(K + 10).clone() } }], &[]));
        Ok(())
    };
    if let Err(e4) = r4 {
        if e4.is(&[rt::Kind::AttributeError]) {
            return Ok(V::Bool(false));
        } else
        {
        return Err(e4);
        }
    }
    'l7: for x6 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_turns, &V::Int(-3), &V::None, &V::None)?], &[])?)? {
        v_turn = x6;
        v_said = if rt::isa(&v_turn, &[B::dict]) { rt::lower(&rt::str(&{ let o8 = rt::get(&v_turn, rt::k(K + 12 /* user */))?; if rt::truthy(&o8) { o8 } else { rt::k(K + 7 /*  */).clone() } }))? } else { rt::k(K + 7 /*  */).clone() };
        if (rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 13 /* \\b */), &rt::b(B::re_escape, &[v_stem.clone()], &[])?)?, rt::k(K + 14 /* s?\\b */))?, v_said.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_CLOCK), "search", &[v_said.clone()], &[])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__their_own_time: rt::Sig = rt::Sig { name: "_their_own_time", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

pub fn _clean(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o9 = v_text.clone(); if rt::truthy(&o9) { o9 } else { rt::k(K + 7 /*  */).clone() } }))?)?], &[])?);
}
static SIG__clean: rt::Sig = rt::Sig { name: "_clean", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_flight = V::Undef;
    let mut v_service = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_found = V::Undef;
    let mut v_vehicle = V::Undef;
    let mut v_named = V::Undef;
    let mut v_found_plural = V::Undef;
    v_clean = self::_clean(&[v_text.clone()])?;
    if (!rt::truthy(&v_clean) || !rt::truthy(&rt::method(&rt::g(n::G_VEHICLE), "search", &[v_clean.clone()], &[])?) || !rt::truthy(&rt::method(&rt::g(n::G_TIME), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_MONEY), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NEWS), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_PLACE_OPENING), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_ADVICE), "search", &[v_clean.clone()], &[])?) || rt::truthy(&self::_their_own_time(&[v_clean.clone(), v_memory.clone()])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_DELAYED), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_BOARD_ASK), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_flight = { let o11 = rt::b(B::re_search, &[rt::k(K + 16 /* \\b(?:flight|flights|plane)\\b */).clone(), v_clean.clone()], &[])?; if rt::truthy(&o11) { o11 } else { { let o10 = rt::b(B::re_search, &[rt::k(K + 15 /* \\bairport\\b */).clone(), v_clean.clone()], &[])?; if !rt::truthy(&o10) { o10 } else { V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_VEHICLE), "search", &[v_clean.clone()], &[])?)) } } } };
    if (rt::truthy(&v_flight) && !rt::truthy(&rt::method(&rt::g(n::G_FLIGHT_LIVE), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (!rt::truthy(&rt::method(&rt::g(n::G_ASK), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::strip(&rt::str(&{ let o12 = v_text.clone(); if rt::truthy(&o12) { o12 } else { rt::k(K + 7 /*  */).clone() } }))?, "endswith", &[rt::k(K + 17 /* ? */).clone()], &[])?)) {
        return Ok(V::None);
    }
    if (!rt::truthy(&rt::b(B::re_search, &[rt::k(K + 18 /* \\bnext\\b */).clone(), v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_STATUS), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_PLATFORM), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 19 /* \\bwhat\\s+time\\b */).clone(), v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_WHEN_ASK), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_service = self::_service_named(&[v_clean.clone()])?;
    v_lead = if rt::truthy(&v_service) { rt::add(&rt::add(rt::k(K + 20 /* For the  */), &v_service)?, rt::k(K + 21 /* :  */))? } else { rt::k(K + 7 /*  */).clone() };
    v_found = rt::method(&rt::g(n::G_SERVICE), "search", &[v_clean.clone()], &[])?;
    v_vehicle = if rt::truthy(&v_found) { rt::lower(&rt::method(&v_found, "group", &[rt::k(K + 2 /* vehicle */).clone()], &[])?)? } else { rt::k(K + 7 /*  */).clone() };
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 22 /* \\b(?:replacement|engineering\\s+works?)\\b */).clone(), v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 23).clone());
    }
    if (rt::eq_str(&v_vehicle, "flight") || (!rt::truthy(&v_vehicle) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 25 /* \\b(?:flight|flights|plane|airport)\\b */).clone(), v_clean.clone()], &[])?))) {
        return Ok(rt::add(&v_lead, &self::_the_wording(&[v_memory.clone(), rt::g(n::G_FLIGHT)])?)?);
    }
    if rt::eq_str(&v_vehicle, "ferry") {
        return Ok(rt::add(&v_lead, &self::_the_wording(&[v_memory.clone(), rt::g(n::G_FERRY)])?)?);
    }
    if (rt::contains(rt::k(K + 27), &v_vehicle)? || rt::truthy(&rt::b(B::re_search, &[rt::k(K + 28 /* \\b(?:trains|trams|coaches)\\b */).clone(), v_clean.clone()], &[])?)) {
        v_named = rt::method(&rt::g(n::G_VEHICLE_STEM), "get", &[v_vehicle.clone(), v_vehicle.clone()], &[])?;
        if !rt::truthy(&v_named) {
            v_found_plural = rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 29 /* \\b(?: */), &rt::method(rt::k(K + 30 /* | */), "join", &[rt::b(B::sorted, &[rt::g(n::G_VEHICLE_STEM)], &[])?], &[])?)?, rt::k(K + 31 /* )\\b */))?, v_clean.clone()], &[])?;
            v_named = if rt::truthy(&v_found_plural) { rt::method(&rt::g(n::G_VEHICLE_STEM), "get", &[rt::method(&v_found_plural, "group", &[V::Int(0)], &[])?, rt::method(&v_found_plural, "group", &[V::Int(0)], &[])?], &[])? } else { rt::k(K + 32 /* train */).clone() };
        }
        return Ok(rt::add(&v_lead, &rt::method(&self::_the_wording(&[v_memory.clone(), rt::g(n::G_RAIL)])?, "format", &[], &[("vehicle", v_named.clone()), ("where", rt::method(&rt::g(n::G_THE_BOARD_THAT_KEEPS_THEM), "get", &[v_named.clone(), rt::k(K + 33 /* the board at the station */).clone()], &[])?)])?)?);
    }
    return Ok(rt::add(&v_lead, &self::_the_wording(&[v_memory.clone(), rt::g(n::G_BUS)])?)?);
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

pub fn _the_wording(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_wordings = a[1].clone();
    let mut v_turns = V::Undef;
    let r13: Result<(), rt::Exc> = 't13: {
        v_turns = { let o14 = rt::tr!('t13, rt::get(&v_memory, rt::k(K + 11 /* turns */))); if rt::truthy(&o14) { o14 } else { rt::k(K + 10).clone() } };
        Ok(())
    };
    if let Err(e13) = r13 {
        if e13.is(&[rt::Kind::AttributeError]) {
            v_turns = rt::k(K + 10).clone();
        } else
        {
        return Err(e13);
        }
    }
    return Ok(rt::index(&v_wordings, &rt::rem(&V::int(rt::len(&v_turns)?), &V::int(rt::len(&v_wordings)?))?)?);
}
static SIG__the_wording: rt::Sig = rt::Sig { name: "_the_wording", params: &["memory", "wordings"], positional: 2, vararg: false, kwarg: false };

/// This module read the line whole as a live service, so it takes it as it comes.
///
/// The travel cards are specialists on the same topic and the arbiter lets the specialist win;
/// "has the 2 oclock train been cancelled" was answered with the Delay Repay claim. The hook is
/// only true on a line the module already answers.
pub fn TAKES_AS_IT_COMES(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    return Ok(V::Bool(!rt::is_none(&self::respond(&[v_text.clone(), v_memory.clone()])?)));
}
static SIG_TAKES_AS_IT_COMES: rt::Sig = rt::Sig { name: "TAKES_AS_IT_COMES", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_PRIORITY, V::Int(7001));
    rt::gset(n::G_ANSWERS, rt::k(K + 34).clone());
    rt::gset(n::G_VEHICLE, rt::pattern(rt::k(K + 35), &V::Int(2))?);
    rt::gset(n::G_TIME, rt::pattern(rt::k(K + 36), &V::Int(2))?);
    rt::gset(n::G_STATUS, rt::pattern(rt::k(K + 37), &V::Int(2))?);
    rt::gset(n::G_PLATFORM, rt::pattern(rt::k(K + 38 /* \\b(?:platform|station|stop|interchange|departure\\s+board)\\b */), &V::Int(2))?);
    rt::gset(n::G_PLACE_OPENING, rt::pattern(rt::k(K + 39), &V::Int(2))?);
    rt::gset(n::G_MONEY, rt::pattern(rt::k(K + 40), &V::Int(2))?);
    rt::gset(n::G_ADVICE, rt::pattern(rt::k(K + 41), &V::Int(2))?);
    rt::gset(n::G_DELAYED, rt::pattern(rt::k(K + 42), &V::Int(2))?);
    rt::gset(n::G_BOARD_ASK, rt::pattern(rt::k(K + 43), &V::Int(2))?);
    rt::gset(n::G_FLIGHT_LIVE, rt::pattern(rt::k(K + 44), &V::Int(2))?);
    rt::gset(n::G_ASK, rt::pattern(rt::k(K + 45), &V::Int(2))?);
    rt::gset(n::G_WHEN_ASK, rt::pattern(rt::k(K + 46), &V::Int(2))?);
    rt::gset(n::G_NEWS, rt::pattern(rt::k(K + 47), &V::Int(2))?);
    rt::gset(n::G_SERVICE, rt::pattern(rt::k(K + 48), &V::Int(2))?);
    rt::gset(n::G__service_named, rt::def(&SIG__service_named, vec![], self::_service_named));
    rt::gset(n::G_CLOCK, rt::pattern(rt::k(K + 49), &V::Int(2))?);
    rt::gset(n::G_VEHICLE_STEM, rt::k(K + 50).clone());
    rt::gset(n::G__their_own_time, rt::def(&SIG__their_own_time, vec![], self::_their_own_time));
    rt::gset(n::G__clean, rt::def(&SIG__clean, vec![], self::_clean));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    rt::gset(n::G_BUS, rt::k(K + 51).clone());
    rt::gset(n::G_THE_BOARD_THAT_KEEPS_THEM, rt::k(K + 52).clone());
    rt::gset(n::G_RAIL, rt::k(K + 53).clone());
    rt::gset(n::G_TRAIN, V::tuple({ let mut l15: Vec<V> = Vec::new();
    for x16 in rt::iter(&rt::g_checked(n::G_RAIL, "RAIL")?)? {
    let v_text = x16;
    l15.push(rt::method(&v_text, "format", &[], &[("vehicle", rt::k(K + 32 /* train */).clone()), ("where", rt::k(K + 33 /* the board at the station */).clone())])?);
    }
l15 }));
    rt::gset(n::G_FLIGHT, rt::k(K + 54).clone());
    rt::gset(n::G_FERRY, rt::k(K + 55).clone());
    rt::gset(n::G__the_wording, rt::def(&SIG__the_wording, vec![], self::_the_wording));
    rt::gset(n::G_TAKES_AS_IT_COMES, rt::def(&SIG_TAKES_AS_IT_COMES, vec![V::Undef, V::None], self::TAKES_AS_IT_COMES));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
