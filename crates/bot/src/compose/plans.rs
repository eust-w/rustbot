//! Generated from `bot/compose/plans.py` by tools/py2rs.py.
//!
//! The ask about a plan the person has just told us about.
//!
//! "we fly on the 12th" then "what time do i need to leave". No knowledge entry holds it, nothing on
//! the web has it, and the hedge ("A search should sort you out quickly") sends a person to a search
//! engine about their own booking. The plan is theirs and the missing half is in their ticket or their
//! letter. What a friend does is give the rule of thumb that is worth knowing and ask the one thing
//! that fills the gap: "What time do you need to be there? Work back from the journey, and add half an
//! hour for the queue."
//!
//! The reader is narrow on two sides. The ask has to be about them (i, me, we, us) and it has to name
//! no record to look up, because "when does my parcel arrive" is a delivery with its own answer. And
//! the plan has to have been told to us in this chat, a few lines back: a bare "what time do i need to
//! leave" with nothing before it belongs to whoever can answer it, not here.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 75;
const K: u32 = 6690;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 8262;
    pub const G_TRIP_TOLD: u32 = 8263;
    pub const G_WORK_TOLD: u32 = 8264;
    pub const G_HEALTH_TOLD: u32 = 8265;
    pub const G_MOVE_TOLD: u32 = 8266;
    pub const G_EVENT_TOLD: u32 = 8267;
    pub const G_PLACE_AND_MONTH: u32 = 8268;
    pub const G_PLAN_KINDS: u32 = 8269;
    pub const G_A_PLACE_NAMED: u32 = 8270;
    pub const G_PLAN_NOT_A_PLACE: u32 = 8271;
    pub const G_WHO_WITH_ME: u32 = 8272;
    pub const G_WHAT_TIME: u32 = 8273;
    pub const G_TIME_DOING: u32 = 8274;
    pub const G_WHAT_TO_TAKE: u32 = 8275;
    pub const G_WHAT_FIRST: u32 = 8276;
    pub const G_WHAT_MISSED: u32 = 8277;
    pub const G_ABOUT_THEMSELVES: u32 = 8278;
    pub const G__the_plan_told: u32 = 8279;
    pub const G__the_ask: u32 = 8280;
    pub const G_answer_for: u32 = 8281;
    pub const G__the_line: u32 = 8282;
}


/// (kind, place, word) of a plan the chat has named, or None. Only the last few lines count.
pub fn _the_plan_told(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_clean = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_behind = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_found = V::Undef;
    let mut v_place = V::Undef;
    let mut v_named = V::Undef;
    let mut v_word = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    v_turns = { let o1 = rt::get(&v_memory, rt::k(K + 0 /* turns */))?; if rt::truthy(&o1) { o1 } else { V::list(vec![]) } };
    v_mine = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o2 = v_clean.clone(); if rt::truthy(&o2) { o2 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?;
    v_behind = V::Int(0);
    'l4: for x3 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_turns, &V::Int(-6), &V::None, &V::None)?], &[])?)? {
        v_turn = x3;
        v_said = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o5 = rt::get(&v_turn, rt::k(K + 3 /* user */))?; if rt::truthy(&o5) { o5 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?;
        if (!rt::truthy(&v_said) || rt::eq(&v_said, &v_mine)) {
            continue 'l4;
        }
        let z6 = V::Int(1);
        rt::iadd(&mut v_behind, &z6)?;
        if rt::gt(&v_behind, &V::Int(3))? {
            break 'l4;
        }
        'l8: for x7 in rt::iter(&rt::g(n::G_PLAN_KINDS))? {
            let w9 = x7;
            let u9 = rt::unpack(&w9, 2)?;
            v_kind = u9[0].clone();
            v_pattern = u9[1].clone();
            v_found = rt::method(&v_pattern, "search", &[v_said.clone()], &[])?;
            if !rt::truthy(&v_found) {
                continue 'l8;
            }
            v_place = rt::k(K + 2 /*  */).clone();
            if rt::eq_str(&v_kind, "trip") {
                'l11: for x10 in rt::iter(&rt::method(&rt::g(n::G_A_PLACE_NAMED), "finditer", &[v_said.clone()], &[])?)? {
                    v_named = x10;
                    v_word = rt::method(&v_named, "group", &[V::Int(1)], &[])?;
                    if !rt::contains(&rt::g(n::G_PLAN_NOT_A_PLACE), &v_word)? {
                        v_place = v_word.clone();
                        break 'l11;
                    }
                }
            }
            v_word = if rt::truthy(&rt::method(&v_found, "groups", &[], &[])?) { rt::method(&v_found, "group", &[V::Int(1)], &[])? } else { rt::k(K + 2 /*  */).clone() };
            return Ok(V::tuple(vec![v_kind.clone(), v_place.clone(), v_word.clone()]));
        }
        v_named = rt::method(&rt::g(n::G_PLACE_AND_MONTH), "search", &[v_said.clone()], &[])?;
        if (rt::truthy(&v_named) && !rt::contains(&rt::g(n::G_PLAN_NOT_A_PLACE), &rt::method(&v_named, "group", &[V::Int(1)], &[])?)?) {
            return Ok(V::tuple(vec![rt::k(K + 4 /* trip */).clone(), rt::method(&v_named, "group", &[V::Int(1)], &[])?, rt::k(K + 2 /*  */).clone()]));
        }
    }
    return Ok(V::None);
}
static SIG__the_plan_told: rt::Sig = rt::Sig { name: "_the_plan_told", params: &["memory", "clean"], positional: 2, vararg: false, kwarg: false };

/// Which question about the plan the line is, or None.
pub fn _the_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    if rt::truthy(&rt::method(&rt::g(n::G_WHAT_MISSED), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 5 /* missed */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_WHO_WITH_ME), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 6 /* who */).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_WHAT_TIME), "search", &[v_clean.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_TIME_DOING), "search", &[v_clean.clone()], &[])?)) {
        return Ok(rt::k(K + 7 /* time */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_WHAT_TO_TAKE), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 8 /* take */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_WHAT_FIRST), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 9 /* first */).clone());
    }
    return Ok(V::None);
}
static SIG__the_ask: rt::Sig = rt::Sig { name: "_the_ask", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The line for an ask about their own plan, or None.
///
/// Called where the composer has reached for the search hedge: a line it has an answer of its own
/// for keeps the turn.
pub fn answer_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_ask = V::Undef;
    let mut v_plan = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_place = V::Undef;
    let mut v_word = V::Undef;
    v_said = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o12 = v_text.clone(); if rt::truthy(&o12) { o12 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_ABOUT_THEMSELVES), "search", &[v_said.clone()], &[])?) {
        return Ok(V::None);
    }
    v_ask = self::_the_ask(&[v_said.clone()])?;
    if rt::is_none(&v_ask) {
        return Ok(V::None);
    }
    v_plan = self::_the_plan_told(&[v_memory.clone(), v_said.clone()])?;
    if rt::is_none(&v_plan) {
        return Ok(V::None);
    }
    let w13 = v_plan.clone();
    let u13 = rt::unpack(&w13, 3)?;
    v_kind = u13[0].clone();
    v_place = u13[1].clone();
    v_word = u13[2].clone();
    return Ok(self::_the_line(&[v_ask.clone(), v_kind.clone(), v_place.clone(), v_word.clone()])?);
}
static SIG_answer_for: rt::Sig = rt::Sig { name: "answer_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// One short question, and the rule worth knowing first where there is one.
pub fn _the_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_ask = a[0].clone();
    let mut v_kind = a[1].clone();
    let mut v_place = a[2].clone();
    let mut v_word = a[3].clone();
    let mut v_where = V::Undef;
    if rt::eq_str(&v_ask, "who") {
        if rt::eq_str(&v_kind, "health") {
            return Ok(rt::k(K + 11).clone());
        }
        if rt::eq_str(&v_kind, "event") {
            return Ok(rt::k(K + 13).clone());
        }
        if rt::truthy(&v_place) {
            return Ok(rt::rem(rt::k(K + 14), &rt::method(&v_place, "capitalize", &[], &[])?)?);
        }
        return Ok(rt::k(K + 15).clone());
    }
    if rt::eq_str(&v_ask, "time") {
        if rt::eq_str(&v_kind, "health") {
            v_where = if (rt::truthy(&v_word) && !rt::contains(rt::k(K + 16), &v_word)?) { rt::rem(rt::k(K + 17 /*  at the %s */), &v_word)? } else { rt::k(K + 18 /*  at the surgery */).clone() };
        } else {
            if rt::eq_str(&v_kind, "work") {
                v_where = rt::k(K + 20 /*  at work */).clone();
            } else {
                if rt::truthy(&v_place) {
                    v_where = rt::rem(rt::k(K + 21 /*  in %s */), &rt::method(&v_place, "capitalize", &[], &[])?)?;
                } else {
                    v_where = rt::k(K + 22 /*  there */).clone();
                }
            }
        }
        return Ok(rt::rem(rt::k(K + 23), &v_where)?);
    }
    if rt::eq_str(&v_ask, "take") {
        if rt::eq_str(&v_kind, "move") {
            return Ok(rt::k(K + 25).clone());
        }
        if rt::truthy(&v_place) {
            return Ok(rt::rem(rt::k(K + 26), &rt::method(&v_place, "capitalize", &[], &[])?)?);
        }
        return Ok(rt::k(K + 27).clone());
    }
    if rt::eq_str(&v_ask, "first") {
        if rt::eq_str(&v_kind, "move") {
            return Ok(rt::k(K + 28).clone());
        }
        if rt::eq_str(&v_kind, "health") {
            return Ok(rt::k(K + 29).clone());
        }
        if rt::eq_str(&v_kind, "work") {
            return Ok(rt::k(K + 30).clone());
        }
        return Ok(rt::k(K + 31).clone());
    }
    if rt::eq_str(&v_ask, "missed") {
        if rt::eq_str(&v_kind, "work") {
            return Ok(rt::k(K + 32).clone());
        }
        return Ok(rt::k(K + 33).clone());
    }
    return Ok(V::None);
}
static SIG__the_line: rt::Sig = rt::Sig { name: "_the_line", params: &["ask", "kind", "place", "word"], positional: 4, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_TRIP_TOLD, rt::pattern(rt::k(K + 34), &V::Int(0))?);
    rt::gset(n::G_WORK_TOLD, rt::pattern(rt::k(K + 35), &V::Int(0))?);
    rt::gset(n::G_HEALTH_TOLD, rt::pattern(rt::k(K + 36), &V::Int(0))?);
    rt::gset(n::G_MOVE_TOLD, rt::pattern(rt::k(K + 37), &V::Int(0))?);
    rt::gset(n::G_EVENT_TOLD, rt::pattern(rt::k(K + 38), &V::Int(0))?);
    rt::gset(n::G_PLACE_AND_MONTH, rt::pattern(rt::k(K + 39), &V::Int(0))?);
    rt::gset(n::G_PLAN_KINDS, V::tuple(vec![V::tuple(vec![rt::k(K + 24 /* move */).clone(), rt::g_checked(n::G_MOVE_TOLD, "MOVE_TOLD")?]), V::tuple(vec![rt::k(K + 10 /* health */).clone(), rt::g_checked(n::G_HEALTH_TOLD, "HEALTH_TOLD")?]), V::tuple(vec![rt::k(K + 19 /* work */).clone(), rt::g_checked(n::G_WORK_TOLD, "WORK_TOLD")?]), V::tuple(vec![rt::k(K + 12 /* event */).clone(), rt::g_checked(n::G_EVENT_TOLD, "EVENT_TOLD")?]), V::tuple(vec![rt::k(K + 4 /* trip */).clone(), rt::g_checked(n::G_TRIP_TOLD, "TRIP_TOLD")?])]));
    rt::gset(n::G_A_PLACE_NAMED, rt::pattern(rt::k(K + 40 /* \\b(?:to|in|back to|visiting|off to)\\s+([a-z][a-z'\\-]{2,})\\b */), &V::Int(0))?);
    rt::gset(n::G_PLAN_NOT_A_PLACE, rt::b(B::frozenset, &[rt::split(rt::k(K + 41))?], &[])?);
    rt::gset(n::G_WHO_WITH_ME, rt::pattern(rt::k(K + 42), &V::Int(0))?);
    rt::gset(n::G_WHAT_TIME, rt::pattern(rt::k(K + 43 /* \\b(?:what|which)\\s+time\\b */), &V::Int(0))?);
    rt::gset(n::G_TIME_DOING, rt::pattern(rt::k(K + 44), &V::Int(0))?);
    rt::gset(n::G_WHAT_TO_TAKE, rt::pattern(rt::k(K + 45), &V::Int(0))?);
    rt::gset(n::G_WHAT_FIRST, rt::pattern(rt::k(K + 46), &V::Int(0))?);
    rt::gset(n::G_WHAT_MISSED, rt::pattern(rt::k(K + 47), &V::Int(0))?);
    rt::gset(n::G_ABOUT_THEMSELVES, rt::pattern(rt::k(K + 48 /* \\b(?:i|me|my|we|us|our|i'm|im|i've|ive)\\b */), &V::Int(0))?);
    rt::gset(n::G__the_plan_told, rt::def(&SIG__the_plan_told, vec![V::Undef, rt::k(K + 2 /*  */).clone()], self::_the_plan_told));
    rt::gset(n::G__the_ask, rt::def(&SIG__the_ask, vec![], self::_the_ask));
    rt::gset(n::G_answer_for, rt::def(&SIG_answer_for, vec![], self::answer_for));
    rt::gset(n::G__the_line, rt::def(&SIG__the_line, vec![V::Undef, V::Undef, V::Undef, rt::k(K + 2 /*  */).clone()], self::_the_line));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
