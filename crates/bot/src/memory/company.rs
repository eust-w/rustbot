//! Generated from `bot/memory/company.py` by tools/py2rs.py.
//!
//! Who is going with them, and the ask that wants it back.
//!
//! "im travelling with my mum" was acknowledged and then dropped: "who is coming with me" three turns
//! later got a search shrug, and "who am i going with" got "You haven't told me your name yet." The
//! companion is a fact about the chat, said by the person in their own words, and a friend answers it
//! from what they were told.
//!
//! This module keeps the companion and answers the ask for it. A line that puts the companion right
//! ("actually its my sister not my wife") replaces the one held, so the second answer is the true one.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 304;
const K: u32 = 56322;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 24568;
    pub const G_pick: u32 = 24569;
    pub const G__GOING: u32 = 24570;
    pub const G_SAID_WITH: u32 = 24571;
    pub const G_OFF_TO_WITH: u32 = 24572;
    pub const G_TAKING: u32 = 24573;
    pub const G_COMING_WITH: u32 = 24574;
    pub const G__NOT_COMING_ALONG: u32 = 24575;
    pub const G__STOP: u32 = 24576;
    pub const G__A_PERSON: u32 = 24577;
    pub const G_EITHER_SIDE: u32 = 24578;
    pub const G_ASK: u32 = 24579;
    pub const G_IS_COMING_TOO: u32 = 24580;
    pub const G_ASKS_FOR_A_DETAIL: u32 = 24581;
    pub const G__ABOUT_SOMEONE_ELSE: u32 = 24582;
    pub const G_PUT_RIGHT: u32 = 24583;
    pub const G__bare: u32 = 24584;
    pub const G__the_companion: u32 = 24585;
    pub const G__as_you_would_say_it: u32 = 24586;
    pub const G__more_than_one: u32 = 24587;
    pub const G__the_correction: u32 = 24588;
    pub const G_ON_THEIR_OWN: u32 = 24589;
    pub const G__a_trip_is_here: u32 = 24590;
    pub const G__on_their_own: u32 = 24591;
    pub const G__ASKS: u32 = 24592;
    pub const G__THE_MONTHS: u32 = 24593;
    pub const G__TO_THE_TRIP: u32 = 24594;
    pub const G__the_phrase_a_frame_can_say: u32 = 24595;
    pub const G__the_trip_on_the_table: u32 = 24596;
    pub const G__new_to_the_chat: u32 = 24597;
    pub const G__the_one_person_asked_about: u32 = 24598;
    pub const G__the_companion_joins: u32 = 24599;
    pub const G__the_plan_is_this_line: u32 = 24600;
    pub const G_observe: u32 = 24601;
    pub const G_answer: u32 = 24602;
}


/// The companion without the possessive in front: "my wife" -> "wife".
pub fn _bare(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_who = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::split(&rt::lower(&rt::str(&{ let o1 = v_who.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } }))?)?;
    'l2: loop {
        if !(rt::truthy(&v_words) && rt::contains(rt::k(K + 1), &rt::index(&v_words, &V::Int(0))?)?) { break 'l2; }
        let _ = rt::method(&v_words, "pop", &[V::Int(0)], &[])?;
    }
    return Ok(rt::method(rt::k(K + 2 /*   */), "join", &[v_words.clone()], &[])?);
}
static SIG__bare: rt::Sig = rt::Sig { name: "_bare", params: &["who"], positional: 1, vararg: false, kwarg: false };

/// The companion a line names, as they said it, or "" when the line names nobody.
pub fn _the_companion(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_match = V::Undef;
    let mut v_who = V::Undef;
    let mut v_cut = V::Undef;
    let mut v_first = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_words = V::Undef;
    v_said = rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::str(&{ let o3 = v_text.clone(); if rt::truthy(&o3) { o3 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    v_said = rt::b(B::re_sub, &[rt::k(K + 3 /* \\b([a-z]+)\\s+in[\\s-]+(laws?)\\b */).clone(), rt::k(K + 4 /* \\1-in-\\2 */).clone(), v_said.clone()], &[("flags", V::Int(2))])?;
    if (!rt::truthy(&v_said) || rt::truthy(&rt::method(&rt::method(&v_said, "rstrip", &[], &[])?, "endswith", &[rt::k(K + 5 /* ? */).clone()], &[])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    'l5: for x4 in rt::iter(&V::tuple(vec![rt::g(n::G_SAID_WITH), rt::g(n::G_OFF_TO_WITH), rt::g(n::G_TAKING), rt::g(n::G_COMING_WITH), rt::g(n::G_EITHER_SIDE)]))? {
        v_pattern = x4;
        v_match = rt::method(&v_pattern, "search", &[v_said.clone()], &[])?;
        if !rt::truthy(&v_match) {
            continue 'l5;
        }
        v_who = { let o7 = rt::method(&v_match, "group", &[rt::k(K + 7 /* who */).clone()], &[])?; if rt::truthy(&o7) { o7 } else { { let o6 = rt::method(&v_match, "group", &[rt::k(K + 6 /* other */).clone()], &[])?; if rt::truthy(&o6) { o6 } else { rt::k(K + 0 /*  */).clone() } } } };
        v_cut = rt::method(&rt::g(n::G__STOP), "search", &[v_who.clone()], &[])?;
        if rt::truthy(&v_cut) {
            v_who = rt::slice(&v_who, &V::None, &rt::method(&v_cut, "start", &[], &[])?, &V::None)?;
        }
        v_who = rt::method(&v_who, "strip", &[rt::k(K + 8 /*  ,.;:-'’ */).clone()], &[])?;
        if !rt::truthy(&v_who) {
            continue 'l5;
        }
        if rt::contains(&v_who, rt::k(K + 9 /*  and  */))? {
            let w8 = rt::method(&v_who, "split", &[rt::k(K + 9 /*  and  */).clone(), V::Int(1)], &[])?;
            let u8 = rt::unpack(&w8, 2)?;
            v_first = u8[0].clone();
            v_rest = u8[1].clone();
            if (rt::truthy(&rt::method(&rt::g(n::G__A_PERSON), "match", &[v_rest.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_PERSON), "match", &[rt::add(rt::k(K + 10 /* my  */), &v_rest)?], &[])?)) {
                v_who = rt::add(&rt::add(&v_first, rt::k(K + 9 /*  and  */))?, &v_rest)?;
            } else {
                v_who = v_first.clone();
            }
        }
        v_words = rt::split(&v_who)?;
        if rt::gt(&V::int(rt::len(&v_words)?), &V::Int(5))? {
            continue 'l5;
        }
        if (rt::is(&v_pattern, &rt::g(n::G_COMING_WITH)) && rt::truthy(&rt::method(&rt::g(n::G__NOT_COMING_ALONG), "search", &[v_said.clone()], &[])?)) {
            continue 'l5;
        }
        if !(rt::truthy(&rt::method(&rt::g(n::G__A_PERSON), "match", &[v_who.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_PERSON), "match", &[rt::add(rt::k(K + 10 /* my  */), &v_who)?], &[])?)) {
            continue 'l5;
        }
        return Ok(v_who.clone());
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__the_companion: rt::Sig = rt::Sig { name: "_the_companion", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The companion said back to the person: "my mum" -> "your mum".
pub fn _as_you_would_say_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_who = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_yours = V::Undef;
    v_said = rt::strip(&v_who)?;
    'l10: for x9 in rt::iter(rt::k(K + 11))? {
        let w11 = x9;
        let u11 = rt::unpack(&w11, 2)?;
        v_mine = u11[0].clone();
        v_yours = u11[1].clone();
        if rt::truthy(&rt::method(&v_said, "startswith", &[v_mine.clone()], &[])?) {
            return Ok(rt::add(&v_yours, &rt::slice(&v_said, &V::int(rt::len(&v_mine)?), &V::None, &V::None)?)?);
        }
    }
    return Ok(v_said.clone());
}
static SIG__as_you_would_say_it: rt::Sig = rt::Sig { name: "_as_you_would_say_it", params: &["who"], positional: 1, vararg: false, kwarg: false };

/// Whether the companion is more than one person, so the verb is "are".
pub fn _more_than_one(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_who = a[0].clone();
    let mut v_low = V::Undef;
    v_low = rt::lower(&v_who)?;
    return Ok({ let o12 = V::Bool(rt::contains(&v_low, rt::k(K + 9 /*  and  */))?); if rt::truthy(&o12) { o12 } else { rt::method(&rt::index(&rt::split(&v_low)?, &V::Int(-1))?, "endswith", &[rt::k(K + 12 /* s */).clone()], &[])? } });
}
static SIG__more_than_one: rt::Sig = rt::Sig { name: "_more_than_one", params: &["who"], positional: 1, vararg: false, kwarg: false };

/// The companion the line puts right, or "" when the line corrects something else.
pub fn _the_correction(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_held = V::Undef;
    let mut v_match = V::Undef;
    let mut v_old = V::Undef;
    let mut v_new = V::Undef;
    v_held = rt::get(&v_memory, rt::k(K + 13 /* company */))?;
    if (!rt::isa(&v_held, &[B::dict]) || !rt::truthy(&rt::get(&v_held, rt::k(K + 7 /* who */))?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_match = rt::method(&rt::g(n::G_PUT_RIGHT), "search", &[rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o13 = v_text.clone(); if rt::truthy(&o13) { o13 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_old = self::_bare(&[rt::method(&v_match, "group", &[rt::k(K + 14 /* old */).clone()], &[])?])?;
    if (!rt::truthy(&v_old) || !rt::eq(&v_old, &self::_bare(&[rt::index(&v_held, rt::k(K + 7 /* who */))?])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_new = rt::method(&rt::method(&v_match, "group", &[rt::k(K + 15 /* new */).clone()], &[])?, "strip", &[rt::k(K + 16 /*  ,.;:- */).clone()], &[])?;
    return Ok(if (rt::truthy(&rt::method(&rt::g(n::G__A_PERSON), "match", &[v_new.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_PERSON), "match", &[rt::add(rt::k(K + 10 /* my  */), &v_new)?], &[])?)) { v_new.clone() } else { rt::k(K + 0 /*  */).clone() });
}
static SIG__the_correction: rt::Sig = rt::Sig { name: "_the_correction", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether the chat holds a plan, which is what the ask for company is about.
pub fn _a_trip_is_here(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_user = V::Undef;
    let mut v_plans = V::Undef;
    v_user = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 17 /* user */))? } else { V::None };
    v_plans = { let o14 = rt::get(&{ let o16 = v_user.clone(); if rt::truthy(&o16) { o16 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 18 /* plans */))?; if rt::truthy(&o14) { o14 } else { V::list(vec![]) } };
    return Ok(V::Bool({ let mut r17 = false;
    'g17: for x18 in rt::iter(&v_plans)? {
    let v_plan = x18;
    if rt::truthy(&rt::strip(&rt::str(&{ let o19 = v_plan.clone(); if rt::truthy(&o19) { o19 } else { rt::k(K + 0 /*  */).clone() } }))?) { r17 = true; break 'g17; }
    }
r17 }));
}
static SIG__a_trip_is_here: rt::Sig = rt::Sig { name: "_a_trip_is_here", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Whether the plan they gave says they are going alone.
pub fn _on_their_own(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_user = V::Undef;
    let mut v_plans = V::Undef;
    v_user = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 17 /* user */))? } else { V::None };
    v_plans = { let o20 = rt::get(&{ let o22 = v_user.clone(); if rt::truthy(&o22) { o22 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 18 /* plans */))?; if rt::truthy(&o20) { o20 } else { V::list(vec![]) } };
    return Ok(V::Bool({ let mut r23 = false;
    'g23: for x24 in rt::iter(&v_plans)? {
    let v_plan = x24;
    if rt::truthy(&rt::method(&rt::g(n::G_ON_THEIR_OWN), "search", &[rt::str(&{ let o25 = v_plan.clone(); if rt::truthy(&o25) { o25 } else { rt::k(K + 0 /*  */).clone() } })], &[])?) { r23 = true; break 'g23; }
    }
r23 }));
}
static SIG__on_their_own: rt::Sig = rt::Sig { name: "_on_their_own", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The trip as a phrase, from a plan that may be the whole line it was said in.
///
/// "me and the kids are going to spain in july" is how a person says the plan, and it is not
/// what a frame can put in a sentence: the two frames here read it back as "the kids along for
/// me and the kids are going to Spain in july, then" and "the kids coming too. the kids and i
/// are off to Spain in july goes better shared", which is the person's own line pasted into the
/// reply. Cut at the travel verb and the phrase is theirs: "Spain in july".
pub fn _the_phrase_a_frame_can_say(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_plan = a[0].clone();
    let mut v_found = V::Undef;
    v_plan = rt::method(&rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::str(&{ let o26 = v_plan.clone(); if rt::truthy(&o26) { o26 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?, "strip", &[rt::k(K + 19 /*  . */).clone()], &[])?;
    v_found = rt::method(&rt::g(n::G__TO_THE_TRIP), "search", &[v_plan.clone()], &[])?;
    if (rt::truthy(&v_found) && rt::truthy(&rt::method(&rt::method(&v_found, "group", &[rt::k(K + 20 /* rest */).clone()], &[])?, "strip", &[rt::k(K + 19 /*  . */).clone()], &[])?)) {
        v_plan = rt::method(&rt::method(&v_found, "group", &[rt::k(K + 20 /* rest */).clone()], &[])?, "strip", &[rt::k(K + 19 /*  . */).clone()], &[])?;
    }
    if !rt::truthy(&v_plan) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_plan = rt::method(&rt::g(n::G__THE_MONTHS), "sub", &[{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["m"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_m = a[0].clone();
    Ok(rt::method(&rt::method(&v_m, "group", &[V::Int(0)], &[])?, "capitalize", &[], &[])?)
}) }, v_plan.clone()], &[])?;
    return Ok(rt::add(&rt::method(&rt::slice(&v_plan, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_plan, &V::Int(1), &V::None, &V::None)?)?);
}
static SIG__the_phrase_a_frame_can_say: rt::Sig = rt::Sig { name: "_the_phrase_a_frame_can_say", params: &["plan"], positional: 1, vararg: false, kwarg: false };

/// The trip the chat is on, in as few words as the plan was said: "Cornwall in july".
///
/// A plan is not always a trip: "im making a birthday cake" files a plan too, and "my son is
/// coming too" after it is about the cake, not about somebody travelling. The place is what
/// makes it a trip, and the plan has to name it.
pub fn _the_trip_on_the_table(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_user = V::Undef;
    let mut v_places = V::Undef;
    let mut v_place = V::Undef;
    let mut v_plan = V::Undef;
    v_user = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 17 /* user */))? } else { V::None };
    v_places = { let o27 = rt::get(&{ let o29 = v_user.clone(); if rt::truthy(&o29) { o29 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 21 /* places */))?; if rt::truthy(&o27) { o27 } else { V::list(vec![]) } };
    if !rt::truthy(&v_places) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_place = rt::method(&rt::str(&rt::index(&v_places, &V::Int(-1))?), "strip", &[rt::k(K + 19 /*  . */).clone()], &[])?;
    v_plan = rt::method(&rt::str(&{ let o30 = rt::get(&{ let o32 = v_user.clone(); if rt::truthy(&o32) { o32 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 22 /* plan */))?; if rt::truthy(&o30) { o30 } else { rt::k(K + 0 /*  */).clone() } }), "strip", &[rt::k(K + 19 /*  . */).clone()], &[])?;
    if (!rt::truthy(&v_place) || (rt::truthy(&v_plan) && !rt::contains(&rt::lower(&v_plan)?, &rt::lower(&v_place)?)?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok({ let o33 = self::_the_phrase_a_frame_can_say(&[v_plan.clone()])?; if rt::truthy(&o33) { o33 } else { v_place.clone() } });
}
static SIG__the_trip_on_the_table: rt::Sig = rt::Sig { name: "_the_trip_on_the_table", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Whether this is the first line of the chat that names them.
///
/// A companion said once is news; said again it is not, and a line that comes back to them
/// ("my mum is coming too, shes 60") is a detail about her, not the trip gaining a person.
pub fn _new_to_the_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_who = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_bare = V::Undef;
    let mut v_said = V::Undef;
    let mut v_turns = V::Undef;
    v_bare = self::_bare(&[v_who.clone()])?;
    if !rt::truthy(&v_bare) {
        return Ok(V::Bool(false));
    }
    v_said = rt::b(B::re_compile, &[rt::add(&rt::add(rt::k(K + 23 /* \\b */), &rt::b(B::re_escape, &[v_bare.clone()], &[])?)?, rt::k(K + 23 /* \\b */))?, V::Int(2)], &[])?;
    v_turns = V::list({ let mut l34: Vec<V> = Vec::new();
    for x35 in rt::iter(&{ let o36 = rt::get(&v_memory, rt::k(K + 24 /* turns */))?; if rt::truthy(&o36) { o36 } else { V::list(vec![]) } })? {
    let v_t = x35;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l34.push(rt::str(&{ let o37 = rt::get(&v_t, rt::k(K + 17 /* user */))?; if rt::truthy(&o37) { o37 } else { rt::k(K + 0 /*  */).clone() } }));
    }
l34 });
    if (rt::truthy(&v_turns) && rt::eq(&rt::strip(&rt::index(&v_turns, &V::Int(-1))?)?, &rt::strip(&rt::str(&{ let o38 = rt::get(&rt::method(&v_memory, "get", &[rt::k(K + 25 /* understood */).clone(), V::dict(rt::Dict::default())], &[])?, rt::k(K + 26 /* text */))?; if rt::truthy(&o38) { o38 } else { rt::k(K + 0 /*  */).clone() } }))?)) {
        v_turns = rt::slice(&v_turns, &V::None, &V::Int(-1), &V::None)?;
    }
    return Ok(V::Bool(!{ let mut r40 = false;
    'g40: for x41 in rt::iter(&v_turns)? {
    let v_line = x41;
    if rt::truthy(&rt::method(&v_said, "search", &[v_line.clone()], &[])?) { r40 = true; break 'g40; }
    }
r40 }));
}
static SIG__new_to_the_chat: rt::Sig = rt::Sig { name: "_new_to_the_chat", params: &["who", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether that very person is coming, or None when the line does not ask about one.
///
/// "we are going to cornwall in july" / "my mum is coming too" / "is my mum coming too?" got a
/// search hedge, which is the one answer a chat that has just been told cannot give. A person the
/// chat was not told about is still answered honestly - nothing was said about them.
pub fn _the_one_person_asked_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_low = V::Undef;
    let mut v_found = V::Undef;
    let mut v_named = V::Undef;
    let mut v_held = V::Undef;
    let mut v_who = V::Undef;
    v_low = rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o42 = v_text.clone(); if rt::truthy(&o42) { o42 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_low) || rt::truthy(&rt::method(&rt::g(n::G__NOT_COMING_ALONG), "search", &[v_low.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_ASKS_FOR_A_DETAIL), "search", &[v_low.clone()], &[])?) {
        return Ok(V::None);
    }
    v_found = rt::method(&rt::g(n::G_IS_COMING_TOO), "search", &[v_low.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    v_named = self::_bare(&[rt::method(&v_found, "group", &[rt::k(K + 7 /* who */).clone()], &[])?])?;
    if (!rt::truthy(&v_named) || (!rt::truthy(&rt::method(&rt::g(n::G__A_PERSON), "match", &[v_named.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__A_PERSON), "match", &[rt::add(rt::k(K + 10 /* my  */), &v_named)?], &[])?))) {
        return Ok(V::None);
    }
    v_held = rt::get(&v_memory, rt::k(K + 13 /* company */))?;
    if (!rt::isa(&v_held, &[B::dict]) || !rt::truthy(&rt::get(&v_held, rt::k(K + 7 /* who */))?)) {
        if !rt::truthy(&self::_a_trip_is_here(&[v_memory.clone()])?) {
            return Ok(V::None);
        }
        return Ok({ let o43 = crate::compose::pick(&[V::list(vec![rt::add(&rt::add(rt::k(K + 27 /* Nothing said about your  */), &v_named)?, rt::k(K + 28 /*  - you have not said who is coming with you. */))?, rt::add(&rt::add(rt::k(K + 29), &v_named)?, rt::k(K + 30 /* . */))?]), v_memory.clone(), v_low.clone()])?; if rt::truthy(&o43) { o43 } else { V::None } });
    }
    v_who = self::_as_you_would_say_it(&[rt::index(&v_held, rt::k(K + 7 /* who */))?])?;
    if rt::eq(&v_named, &self::_bare(&[rt::index(&v_held, rt::k(K + 7 /* who */))?])?) {
        return Ok({ let o44 = crate::compose::pick(&[V::list(vec![rt::add(&rt::add(rt::k(K + 31 /* Yes - you said  */), &v_who)?, rt::k(K + 32 /*  is coming with you. */))?, rt::add(&rt::add(rt::k(K + 33 /* You said  */), &v_who)?, rt::k(K + 34 /*  is coming, so yes. */))?, rt::add(&rt::method(&v_who, "capitalize", &[], &[])?, rt::k(K + 35 /*  - that is who you said was coming. */))?]), v_memory.clone(), v_low.clone()])?; if rt::truthy(&o44) { o44 } else { V::None } });
    }
    return Ok({ let o45 = crate::compose::pick(&[V::list(vec![rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 36 /* You only said  */), &v_who)?, rt::k(K + 37 /*  was coming - nothing about your  */))?, &v_named)?, rt::k(K + 30 /* . */))?, rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 27 /* Nothing said about your  */), &v_named)?, rt::k(K + 38 /*  - it was  */))?, &v_who)?, rt::k(K + 39 /*  you told me about. */))?]), v_memory.clone(), v_low.clone()])?; if rt::truthy(&o45) { o45 } else { V::None } });
}
static SIG__the_one_person_asked_about: rt::Sig = rt::Sig { name: "_the_one_person_asked_about", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The line puts somebody on the plan the chat already has, or None.
///
/// "we are going to cornwall in july" / "my mum is coming too": the store keeps the companion,
/// and the turn is the trip gaining a person. That is what a friend takes up - "your mum as
/// well, good". Left alone, the carry reader answered it with the tail of the answer just given
/// ("July takes the school holidays, so the prices only go one way"), which is the one thing a
/// second sentence of a conversation must not be.
pub fn _the_companion_joins(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_low = V::Undef;
    let mut v_place = V::Undef;
    let mut v_who = V::Undef;
    let mut v_said = V::Undef;
    let mut v_options = V::Undef;
    v_low = rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o46 = v_text.clone(); if rt::truthy(&o46) { o46 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_low) || rt::truthy(&rt::method(&rt::method(&v_low, "rstrip", &[], &[])?, "endswith", &[rt::k(K + 5 /* ? */).clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__ASKS), "match", &[v_low.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_place = self::_the_trip_on_the_table(&[v_memory.clone()])?;
    if !rt::truthy(&v_place) {
        return Ok(V::None);
    }
    v_who = self::_the_companion(&[v_text.clone()])?;
    if (!rt::truthy(&v_who) || !rt::truthy(&self::_new_to_the_chat(&[v_who.clone(), v_memory.clone()])?)) {
        return Ok(V::None);
    }
    v_said = self::_as_you_would_say_it(&[v_who.clone()])?;
    if rt::truthy(&self::_the_plan_is_this_line(&[v_text.clone(), v_memory.clone()])?) {
        return Ok({ let o47 = crate::compose::pick(&[V::list(vec![rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 40 /* Nice -  */), &v_place)?, rt::k(K + 41 /*  with  */))?, &v_said)?, rt::k(K + 30 /* . */))?, rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 42 /* Lovely -  */), &v_place)?, rt::k(K + 41 /*  with  */))?, &v_said)?, rt::k(K + 30 /* . */))?, rt::add(&rt::add(&rt::add(&v_place, rt::k(K + 41 /*  with  */))?, &v_said)?, rt::k(K + 43 /*  - good. */))?]), v_memory.clone(), v_low.clone()])?; if rt::truthy(&o47) { o47 } else { V::None } });
    }
    v_options = V::list(vec![rt::add(&rt::add(&rt::add(&rt::method(&v_said, "capitalize", &[], &[])?, rt::k(K + 44 /*  as well - good.  */))?, &v_place)?, rt::k(K + 45 /*  is better with company. */))?, rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 46 /* Nice,  */), &v_said)?, rt::k(K + 47 /*  coming too.  */))?, &v_place)?, rt::k(K + 48 /*  goes better shared. */))?, rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 49 /* Good -  */), &v_said)?, rt::k(K + 50 /*  along for  */))?, &v_place)?, rt::k(K + 51 /* , then. */))?]);
    return Ok({ let o48 = crate::compose::pick(&[v_options.clone(), v_memory.clone(), v_low.clone()])?; if rt::truthy(&o48) { o48 } else { V::None } });
}
static SIG__the_companion_joins: rt::Sig = rt::Sig { name: "_the_companion_joins", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether the plan the chat holds is the line being answered, said in one breath.
///
/// "me and the kids are going to spain in july" makes the plan and names who is going: the
/// companion is not joining anything, and the reply is the trip with them on it.
pub fn _the_plan_is_this_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_plan = V::Undef;
    v_line = rt::method(&rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o49 = v_text.clone(); if rt::truthy(&o49) { o49 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?, "strip", &[rt::k(K + 19 /*  . */).clone()], &[])?;
    v_plan = rt::method(&rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o50 = rt::get(&{ let o52 = rt::get(&{ let o54 = v_memory.clone(); if rt::truthy(&o54) { o54 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 17 /* user */))?; if rt::truthy(&o52) { o52 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 22 /* plan */))?; if rt::truthy(&o50) { o50 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?, "strip", &[rt::k(K + 19 /*  . */).clone()], &[])?;
    return Ok({ let o56 = V::Bool(rt::truthy(&v_line)); if !rt::truthy(&o56) { o56 } else { { let o55 = V::Bool(rt::truthy(&v_plan)); if !rt::truthy(&o55) { o55 } else { V::Bool((rt::eq(&v_plan, &v_line) || rt::contains(&v_plan, &v_line)? || rt::contains(&v_line, &v_plan)?)) } } } });
}
static SIG__the_plan_is_this_line: rt::Sig = rt::Sig { name: "_the_plan_is_this_line", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Keep the companion the line names, or the one it puts right. None either way.
pub fn observe(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_fixed = V::Undef;
    let mut v_who = V::Undef;
    v_fixed = self::_the_correction(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_fixed) {
        let w59 = { let mut d57 = rt::Dict::default();
rt::dict_put(&mut d57, rt::k(K + 7 /* who */).clone(), v_fixed.clone())?;
rt::dict_put(&mut d57, rt::k(K + 24 /* turns */).clone(), V::int(rt::len(&{ let o58 = rt::get(&v_memory, rt::k(K + 24 /* turns */))?; if rt::truthy(&o58) { o58 } else { V::list(vec![]) } })?))?;
rt::dict_put(&mut d57, rt::k(K + 52 /* corrected */).clone(), V::Bool(true))?;
V::dict(d57) };
        rt::set_index(&v_memory, rt::k(K + 13 /* company */), w59)?;
        return Ok(V::None);
    }
    v_who = self::_the_companion(&[v_text.clone()])?;
    if !rt::truthy(&v_who) {
        return Ok(V::None);
    }
    let w62 = { let mut d60 = rt::Dict::default();
rt::dict_put(&mut d60, rt::k(K + 7 /* who */).clone(), v_who.clone())?;
rt::dict_put(&mut d60, rt::k(K + 24 /* turns */).clone(), V::int(rt::len(&{ let o61 = rt::get(&v_memory, rt::k(K + 24 /* turns */))?; if rt::truthy(&o61) { o61 } else { V::list(vec![]) } })?))?;
V::dict(d60) };
    rt::set_index(&v_memory, rt::k(K + 13 /* company */), w62)?;
    return Ok(V::None);
}
static SIG_observe: rt::Sig = rt::Sig { name: "observe", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The companion, said back, or the addition taken up. None when the line does neither.
pub fn answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_low = V::Undef;
    let mut v_one = V::Undef;
    let mut v_held = V::Undef;
    let mut v_who = V::Undef;
    let mut v_verb = V::Undef;
    let mut v_options = V::Undef;
    let mut v_reply = V::Undef;
    v_low = rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o63 = v_text.clone(); if rt::truthy(&o63) { o63 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&rt::method(&rt::g(n::G_ASK), "search", &[v_low.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__ABOUT_SOMEONE_ELSE), "search", &[v_low.clone()], &[])?)) {
        v_one = self::_the_one_person_asked_about(&[v_text.clone(), v_memory.clone()])?;
        if rt::truthy(&v_one) {
            return Ok(v_one.clone());
        }
        return Ok(self::_the_companion_joins(&[v_text.clone(), v_memory.clone()])?);
    }
    v_held = rt::get(&v_memory, rt::k(K + 13 /* company */))?;
    if (!rt::isa(&v_held, &[B::dict]) || !rt::truthy(&rt::get(&v_held, rt::k(K + 7 /* who */))?)) {
        if !rt::truthy(&self::_a_trip_is_here(&[v_memory.clone()])?) {
            return Ok(V::None);
        }
        if rt::truthy(&self::_on_their_own(&[v_memory.clone()])?) {
            return Ok({ let o64 = crate::compose::pick(&[V::list(vec![rt::k(K + 53 /* You said you were going on your own. */).clone(), rt::k(K + 54 /* On your own, you said - nobody else was named. */).clone()]), v_memory.clone(), v_low.clone()])?; if rt::truthy(&o64) { o64 } else { V::None } });
        }
        return Ok({ let o65 = crate::compose::pick(&[V::list(vec![rt::k(K + 55 /* You haven't said who's going with you. */).clone(), rt::k(K + 56 /* Nobody yet - you haven't said who is going with you. */).clone()]), v_memory.clone(), v_low.clone()])?; if rt::truthy(&o65) { o65 } else { V::None } });
    }
    v_who = self::_as_you_would_say_it(&[rt::index(&v_held, rt::k(K + 7 /* who */))?])?;
    v_verb = if rt::truthy(&self::_more_than_one(&[v_who.clone()])?) { rt::k(K + 57 /* are */).clone() } else { rt::k(K + 58 /* is */).clone() };
    if rt::truthy(&rt::method(&rt::method(&v_low, "rstrip", &[], &[])?, "endswith", &[rt::k(K + 59).clone()], &[])?) {
        return Ok(rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 60 /* Not on your own -  */), &v_who)?, rt::k(K + 2 /*   */))?, &v_verb)?, rt::k(K + 61 /*  coming with you. */))?);
    }
    v_options = V::list(vec![rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 33 /* You said  */), &v_who)?, rt::k(K + 2 /*   */))?, &v_verb)?, rt::k(K + 61 /*  coming with you. */))?, rt::add(&rt::method(&v_who, "capitalize", &[], &[])?, rt::k(K + 62 /*  - that is who you said you were going with. */))?, rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 33 /* You said  */), &v_who)?, rt::k(K + 2 /*   */))?, &v_verb)?, rt::k(K + 63 /*  coming with you, and that is all I know. */))?]);
    if rt::truthy(&rt::method(&v_who, "startswith", &[rt::k(K + 64 /* your  */).clone()], &[])?) {
        let _ = rt::method(&v_options, "insert", &[V::Int(1), rt::add(&rt::add(rt::k(K + 65 /* Your  */), &rt::index(&rt::method(&v_who, "split", &[rt::k(K + 2 /*   */).clone(), V::Int(1)], &[])?, &V::Int(1))?)?, rt::k(K + 66 /* , you told me. */))?], &[])?;
    }
    v_reply = crate::compose::pick(&[v_options.clone(), v_memory.clone(), v_low.clone()])?;
    return Ok({ let o66 = v_reply.clone(); if rt::truthy(&o66) { o66 } else { V::None } });
}
static SIG_answer: rt::Sig = rt::Sig { name: "answer", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G__GOING, rt::k(K + 67).clone());
    rt::gset(n::G_SAID_WITH, rt::pattern(&rt::add(&rt::add(rt::k(K + 68 /* \\b(?:i'?m|im|i am|we'?re|were|we are)\\s+ */), &rt::g_checked(n::G__GOING, "_GOING")?)?, rt::k(K + 69))?, &V::Int(2))?);
    rt::gset(n::G_OFF_TO_WITH, rt::pattern(&rt::add(&rt::add(rt::k(K + 68 /* \\b(?:i'?m|im|i am|we'?re|were|we are)\\s+ */), &rt::g_checked(n::G__GOING, "_GOING")?)?, rt::k(K + 70))?, &V::Int(2))?);
    rt::gset(n::G_TAKING, rt::pattern(rt::k(K + 71), &V::Int(2))?);
    rt::gset(n::G_COMING_WITH, rt::pattern(rt::k(K + 72), &V::Int(2))?);
    rt::gset(n::G__NOT_COMING_ALONG, rt::pattern(rt::k(K + 73), &V::Int(2))?);
    rt::gset(n::G__STOP, rt::pattern(rt::k(K + 74), &V::Int(2))?);
    rt::gset(n::G__A_PERSON, rt::pattern(rt::k(K + 75), &V::Int(2))?);
    rt::gset(n::G_EITHER_SIDE, rt::pattern(rt::k(K + 76), &V::Int(2))?);
    rt::gset(n::G_ASK, rt::pattern(rt::k(K + 77), &V::Int(2))?);
    rt::gset(n::G_IS_COMING_TOO, rt::pattern(rt::k(K + 78), &V::Int(2))?);
    rt::gset(n::G_ASKS_FOR_A_DETAIL, rt::pattern(rt::k(K + 79), &V::Int(2))?);
    rt::gset(n::G__ABOUT_SOMEONE_ELSE, rt::pattern(rt::k(K + 80 /* \\bwith\\s+(?:my|our|your)\\s+\\w+ */), &V::Int(2))?);
    rt::gset(n::G_PUT_RIGHT, rt::pattern(rt::k(K + 81), &V::Int(2))?);
    rt::gset(n::G__bare, rt::def(&SIG__bare, vec![], self::_bare));
    rt::gset(n::G__the_companion, rt::def(&SIG__the_companion, vec![], self::_the_companion));
    rt::gset(n::G__as_you_would_say_it, rt::def(&SIG__as_you_would_say_it, vec![], self::_as_you_would_say_it));
    rt::gset(n::G__more_than_one, rt::def(&SIG__more_than_one, vec![], self::_more_than_one));
    rt::gset(n::G__the_correction, rt::def(&SIG__the_correction, vec![], self::_the_correction));
    rt::gset(n::G_ON_THEIR_OWN, rt::pattern(rt::k(K + 82 /* \\b(?:on my own|alone|by myself|solo|just me)\\b */), &V::Int(2))?);
    rt::gset(n::G__a_trip_is_here, rt::def(&SIG__a_trip_is_here, vec![], self::_a_trip_is_here));
    rt::gset(n::G__on_their_own, rt::def(&SIG__on_their_own, vec![], self::_on_their_own));
    rt::gset(n::G__ASKS, rt::pattern(rt::k(K + 83), &V::Int(2))?);
    rt::gset(n::G__THE_MONTHS, rt::pattern(rt::k(K + 84), &V::Int(2))?);
    rt::gset(n::G__TO_THE_TRIP, rt::pattern(rt::k(K + 85), &V::Int(2))?);
    rt::gset(n::G__the_phrase_a_frame_can_say, rt::def(&SIG__the_phrase_a_frame_can_say, vec![], self::_the_phrase_a_frame_can_say));
    rt::gset(n::G__the_trip_on_the_table, rt::def(&SIG__the_trip_on_the_table, vec![], self::_the_trip_on_the_table));
    rt::gset(n::G__new_to_the_chat, rt::def(&SIG__new_to_the_chat, vec![], self::_new_to_the_chat));
    rt::gset(n::G__the_one_person_asked_about, rt::def(&SIG__the_one_person_asked_about, vec![], self::_the_one_person_asked_about));
    rt::gset(n::G__the_companion_joins, rt::def(&SIG__the_companion_joins, vec![], self::_the_companion_joins));
    rt::gset(n::G__the_plan_is_this_line, rt::def(&SIG__the_plan_is_this_line, vec![], self::_the_plan_is_this_line));
    rt::gset(n::G_observe, rt::def(&SIG_observe, vec![], self::observe));
    rt::gset(n::G_answer, rt::def(&SIG_answer, vec![], self::answer));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
