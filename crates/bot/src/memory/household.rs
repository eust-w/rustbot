//! Generated from `bot/memory/household.py` by tools/py2rs.py.
//!
//! Who lives with the person: "its just me and my daughter", and the ask that follows it.
//!
//! The store keeps the people a person names and the plans they make, but not the household itself,
//! so the two plainest lines about it had nowhere to land:
//!
//!     i moved here in march
//!     its just me and my daughter
//!       -> "Tell them as soon as it is certain, and keep it concrete: which room is theirs..."
//!
//! The line names a child and the word "just", and the only reading that fitted was the one for
//! telling a child about a move, so a person saying who they live with was told how to break the
//! news to their daughter. And the ask about it was answered by the store's place reader, which
//! looked for a town and found none:
//!
//!     who lives with us
//!       -> "You haven't mentioned a place yet."
//!
//! A friend answers both from what they have been told, and asks when they have not been told.
//!
//! The household is filed on the chat's own memory as `memory["household"]`, so every module can see
//! it: {"people": ["daughter"], "alone": False} or {"people": [], "alone": True}. Somebody else
//! living alone is filed beside it as `memory["their_households"]` ({"mum": True}), because "my mum
//! lives on her own" is a fact about her and "does she live on her own" is the ask about it. Only the shape
//! that says who is at home is read - "its just me and my daughter", "the two of us", "just me" -
//! because "i live with my mum" is also a place ("i live with my mum in leeds") and the store reads
//! that one.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 327;
const K: u32 = 58648;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 26382;
    pub const G_pick: u32 = 26383;
    pub const G_counts: u32 = 26384;
    pub const G_WHO_LIVES: u32 = 26385;
    pub const G_JUST_ME_AND: u32 = 26386;
    pub const G_JUST_ME: u32 = 26387;
    pub const G_ON_MY_OWN: u32 = 26388;
    pub const G_SHOULD_I_MORE: u32 = 26389;
    pub const G_YES_AND_NO: u32 = 26390;
    pub const G_THEIR_HOUSE_ASK: u32 = 26391;
    pub const G_THEIR_ALONE_SAID: u32 = 26392;
    pub const G_THEIR_HOUSE_WHO: u32 = 26393;
    pub const G_THEIR: u32 = 26394;
    pub const G_WITH_SOMEONE: u32 = 26395;
    pub const G_ALONE: u32 = 26396;
    pub const G_NOT_SAID: u32 = 26397;
    pub const G_THEIR_HOUSE: u32 = 26398;
    pub const G_THEIRS_NOT_SAID: u32 = 26399;
    pub const G_THEIRS_NOT_SAID_WHO: u32 = 26400;
    pub const G_SHOULD_MORE: u32 = 26401;
    pub const G_THEN_ALONE: u32 = 26402;
    pub const G_THEN_NOT_ALONE: u32 = 26403;
    pub const G_THEIRS_WITH: u32 = 26404;
    pub const G_THEIRS_ALONE: u32 = 26405;
    pub const G__who_said: u32 = 26406;
    pub const G__who_asked: u32 = 26407;
    pub const G__OBJECTS: u32 = 26408;
    pub const G__who_held: u32 = 26409;
    pub const G_THE_ANSWER_ASKED: u32 = 26410;
    pub const G__the_ask_it_answers: u32 = 26411;
    pub const G__their_households: u32 = 26412;
    pub const G__held: u32 = 26413;
    pub const G_observe: u32 = 26414;
    pub const G_answer: u32 = 26415;
    pub const G_takes_as_it_comes: u32 = 26416;
}


/// The relation as it goes back to them: "daughter" -> "your daughter".
pub fn _who_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_who = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::strip(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o1 = v_who.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)?)?;
    if !rt::truthy(&v_said) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    return Ok(rt::add(rt::k(K + 2 /* your  */), &v_said)?);
}
static SIG__who_said: rt::Sig = rt::Sig { name: "_who_said", params: &["who"], positional: 1, vararg: false, kwarg: false };

/// The person an ask about somebody else is about: ("your mum", "mum") or ("she", "").
///
/// A line that names the relation ("is your dad on his own") says who it means. A bare "she" is
/// the person the chat was last about, which the store keeps in `memory["others"]`.
pub fn _who_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_who = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_held = V::Undef;
    let mut v_person = V::Undef;
    let mut v_name = V::Undef;
    let mut v_alone = V::Undef;
    let mut v_only = V::Undef;
    v_said = rt::lower(&rt::strip(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o2 = v_who.clone(); if rt::truthy(&o2) { o2 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)?)?;
    if rt::truthy(&rt::method(&v_said, "startswith", &[rt::k(K + 2 /* your  */).clone()], &[])?) {
        return Ok(V::tuple(vec![v_said.clone(), rt::slice(&v_said, &V::Int(5), &V::None, &V::None)?]));
    }
    v_held = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 3 /* others */))? } else { V::None };
    if rt::isa(&v_held, &[B::list]) {
        'l4: for x3 in rt::iter(&rt::b(B::reversed, &[v_held.clone()], &[])?)? {
            v_person = x3;
            v_name = if rt::isa(&v_person, &[B::dict]) { rt::get(&v_person, rt::k(K + 4 /* who */))? } else { V::None };
            if (rt::isa(&v_name, &[B::str]) && rt::truthy(&rt::strip(&v_name)?)) {
                v_name = rt::lower(&rt::strip(&v_name)?)?;
                return Ok(V::tuple(vec![rt::add(rt::k(K + 2 /* your  */), &v_name)?, v_name.clone()]));
            }
        }
    }
    v_alone = self::_their_households(&[v_memory.clone()])?;
    if rt::eq(&V::int(rt::len(&v_alone)?), &V::Int(1)) {
        v_only = rt::b(B::next, &[rt::b(B::iter, &[v_alone.clone()], &[])?], &[])?;
        return Ok(V::tuple(vec![rt::add(rt::k(K + 2 /* your  */), &rt::str(&v_only))?, rt::str(&v_only)]));
    }
    return Ok(V::tuple(vec![v_said.clone(), rt::k(K + 1 /*  */).clone()]));
}
static SIG__who_asked: rt::Sig = rt::Sig { name: "_who_asked", params: &["who", "memory"], positional: 2, vararg: false, kwarg: false };

/// The person as the object of a sentence: "she" -> "her", "your mum" -> "your mum".
pub fn _who_held(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_who = a[0].clone();
    let mut v_key = a[1].clone();
    return Ok(if rt::truthy(&v_key) { v_who.clone() } else { rt::method(&rt::g(n::G__OBJECTS), "get", &[v_who.clone(), v_who.clone()], &[])? });
}
static SIG__who_held: rt::Sig = rt::Sig { name: "_who_held", params: &["who", "key"], positional: 2, vararg: false, kwarg: false };

/// The question about this on the last turn, if this line answers it.
pub fn _the_ask_it_answers(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_found = V::Undef;
    let mut v_who = V::Undef;
    let mut v_key = V::Undef;
    if !rt::truthy(&rt::method(&rt::g(n::G_YES_AND_NO), "match", &[v_said.clone()], &[])?) {
        return Ok(V::None);
    }
    v_turns = { let o5 = rt::get(&v_memory, rt::k(K + 5 /* turns */))?; if rt::truthy(&o5) { o5 } else { V::list(vec![]) } };
    v_last = if (rt::truthy(&v_turns) && rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict])) { rt::index(&v_turns, &V::Int(-1))? } else { V::dict(rt::Dict::default()) };
    v_asked = rt::get(&v_memory, rt::k(K + 6 /* household_asked */))?;
    if (rt::isa(&v_asked, &[B::dict]) && rt::eq_str(&rt::get(&v_asked, rt::k(K + 8 /* ask */))?, "alone") && rt::eq_str(&rt::get(&v_last, rt::k(K + 10 /* module */))?, "household")) {
        return Ok(v_asked.clone());
    }
    v_found = rt::method(&rt::g(n::G_THE_ANSWER_ASKED), "search", &[{ let o7 = rt::get(&v_last, rt::k(K + 11 /* bot */))?; if rt::truthy(&o7) { o7 } else { rt::k(K + 1 /*  */).clone() } }], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    let w8 = self::_who_asked(&[rt::method(&v_found, "group", &[rt::k(K + 4 /* who */).clone()], &[])?, v_memory.clone()])?;
    let u8 = rt::unpack(&w8, 2)?;
    v_who = u8[0].clone();
    v_key = u8[1].clone();
    return Ok({ let mut d9 = rt::Dict::default();
rt::dict_put(&mut d9, rt::k(K + 4 /* who */).clone(), v_who.clone())?;
rt::dict_put(&mut d9, rt::k(K + 12 /* key */).clone(), v_key.clone())?;
rt::dict_put(&mut d9, rt::k(K + 8 /* ask */).clone(), rt::k(K + 7 /* alone */).clone())?;
V::dict(d9) });
}
static SIG__the_ask_it_answers: rt::Sig = rt::Sig { name: "_the_ask_it_answers", params: &["said", "memory"], positional: 2, vararg: false, kwarg: false };

/// Who else the chat says lives alone, by relation: {"mum": True}.
pub fn _their_households(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_held = V::Undef;
    v_held = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 13 /* their_households */))? } else { V::None };
    return Ok(if rt::isa(&v_held, &[B::dict]) { v_held.clone() } else { V::dict(rt::Dict::default()) });
}
static SIG__their_households: rt::Sig = rt::Sig { name: "_their_households", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The household the chat has been told about, or None.
pub fn _held(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_held = V::Undef;
    let mut v_people = V::Undef;
    v_held = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 9 /* household */))? } else { V::None };
    if !rt::isa(&v_held, &[B::dict]) {
        return Ok(V::None);
    }
    v_people = V::list({ let mut l11: Vec<V> = Vec::new();
    for x12 in rt::iter(&{ let o13 = rt::get(&v_held, rt::k(K + 14 /* people */))?; if rt::truthy(&o13) { o13 } else { V::list(vec![]) } })? {
    let v_person = x12;
    if !(rt::isa(&v_person, &[B::str]) && rt::truthy(&v_person)) { continue; }
    l11.push(v_person.clone());
    }
l11 });
    if (!rt::truthy(&v_people) && !rt::truthy(&rt::get(&v_held, rt::k(K + 7 /* alone */))?)) {
        return Ok(V::None);
    }
    return Ok({ let mut d14 = rt::Dict::default();
rt::dict_put(&mut d14, rt::k(K + 14 /* people */).clone(), v_people.clone())?;
rt::dict_put(&mut d14, rt::k(K + 7 /* alone */).clone(), V::Bool(rt::truthy(&rt::get(&v_held, rt::k(K + 7 /* alone */))?)))?;
V::dict(d14) });
}
static SIG__held: rt::Sig = rt::Sig { name: "_held", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// File who lives with them, and say nothing: the reply is this module's `respond`.
pub fn observe(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_theirs = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_found = V::Undef;
    let mut v_people = V::Undef;
    let mut v_more = V::Undef;
    let mut v_second = V::Undef;
    if (!rt::isa(&v_text, &[B::str]) || !rt::isa(&v_memory, &[B::dict])) {
        return Ok(V::None);
    }
    v_said = rt::method(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&v_text)?)?], &[])?, "strip", &[rt::k(K + 15 /*  .!, */).clone()], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    'l16: for x15 in rt::iter(&rt::method(&rt::g(n::G_THEIR_ALONE_SAID), "finditer", &[v_said.clone()], &[])?)? {
        v_theirs = x15;
        v_kept = rt::method(&v_memory, "setdefault", &[rt::k(K + 13 /* their_households */).clone(), V::dict(rt::Dict::default())], &[])?;
        if rt::isa(&v_kept, &[B::dict]) {
            let w18 = V::Bool(true);
            rt::set_index(&v_kept, &rt::lower(&rt::method(&v_theirs, "group", &[rt::k(K + 4 /* who */).clone()], &[])?)?, w18)?;
        }
    }
    if rt::truthy(&rt::method(&rt::g(n::G_ON_MY_OWN), "search", &[v_said.clone()], &[])?) {
        let w20 = { let mut d19 = rt::Dict::default();
rt::dict_put(&mut d19, rt::k(K + 14 /* people */).clone(), V::list(vec![]))?;
rt::dict_put(&mut d19, rt::k(K + 7 /* alone */).clone(), V::Bool(true))?;
rt::dict_put(&mut d19, rt::k(K + 16 /* said */).clone(), v_said.clone())?;
V::dict(d19) };
        rt::set_index(&v_memory, rt::k(K + 9 /* household */), w20)?;
        return Ok(V::None);
    }
    v_found = rt::method(&rt::g(n::G_JUST_ME_AND), "match", &[v_said.clone()], &[])?;
    if rt::truthy(&v_found) {
        v_people = V::list(vec![self::_who_said(&[rt::method(&v_found, "group", &[rt::k(K + 4 /* who */).clone()], &[])?])?]);
        v_more = rt::method(&v_found, "group", &[rt::k(K + 17 /* more */).clone()], &[])?;
        if rt::truthy(&v_more) {
            v_second = self::_who_said(&[v_more.clone()])?;
            if (rt::truthy(&v_second) && !rt::contains(&v_people, &v_second)?) {
                let _ = rt::method(&v_people, "append", &[v_second.clone()], &[])?;
            }
        }
        let w22 = { let mut d21 = rt::Dict::default();
rt::dict_put(&mut d21, rt::k(K + 14 /* people */).clone(), v_people.clone())?;
rt::dict_put(&mut d21, rt::k(K + 7 /* alone */).clone(), V::Bool(false))?;
rt::dict_put(&mut d21, rt::k(K + 16 /* said */).clone(), v_said.clone())?;
V::dict(d21) };
        rt::set_index(&v_memory, rt::k(K + 9 /* household */), w22)?;
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_JUST_ME), "match", &[v_said.clone()], &[])?) {
        let w24 = { let mut d23 = rt::Dict::default();
rt::dict_put(&mut d23, rt::k(K + 14 /* people */).clone(), V::list(vec![]))?;
rt::dict_put(&mut d23, rt::k(K + 7 /* alone */).clone(), V::Bool(true))?;
rt::dict_put(&mut d23, rt::k(K + 16 /* said */).clone(), v_said.clone())?;
V::dict(d23) };
        rt::set_index(&v_memory, rt::k(K + 9 /* household */), w24)?;
    }
    Ok(V::None)
}
static SIG_observe: rt::Sig = rt::Sig { name: "observe", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The ask, or the household said back and nothing else, or None.
pub fn answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_yes = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_who = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_found = V::Undef;
    let mut v_named = V::Undef;
    let mut v_key = V::Undef;
    let mut v_them = V::Undef;
    let mut v_held = V::Undef;
    let mut v_people = V::Undef;
    if (!rt::isa(&v_text, &[B::str]) || !rt::isa(&v_memory, &[B::dict])) {
        return Ok(V::None);
    }
    v_said = rt::method(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&v_text)?)?], &[])?, "strip", &[rt::k(K + 15 /*  .!, */).clone()], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    v_asked = self::_the_ask_it_answers(&[v_said.clone(), v_memory.clone()])?;
    if rt::truthy(&v_asked) {
        let _ = rt::method(&v_memory, "pop", &[rt::k(K + 6 /* household_asked */).clone(), V::None], &[])?;
        v_yes = V::Bool(!(rt::truthy(&rt::method(&v_said, "startswith", &[rt::k(K + 18).clone()], &[])?) || rt::contains(&v_said, rt::k(K + 19 /*  doesnt */))? || rt::contains(&v_said, rt::k(K + 20 /*  doesn't */))? || rt::contains(&v_said, rt::k(K + 21 /*  dont */))? || rt::contains(&v_said, rt::k(K + 22 /*  don't */))? || rt::contains(&v_said, rt::k(K + 23 /*  isnt */))? || rt::contains(&v_said, rt::k(K + 24 /*  isn't */))? || rt::contains(&v_said, rt::k(K + 25 /*  arent */))? || rt::contains(&v_said, rt::k(K + 26 /*  aren't */))?));
        v_kept = rt::method(&v_memory, "setdefault", &[rt::k(K + 13 /* their_households */).clone(), V::dict(rt::Dict::default())], &[])?;
        if (rt::isa(&v_kept, &[B::dict]) && rt::truthy(&rt::get(&v_asked, rt::k(K + 12 /* key */))?)) {
            let w26 = v_yes.clone();
            rt::set_index(&v_kept, &rt::index(&v_asked, rt::k(K + 12 /* key */))?, w26)?;
        }
        v_who = self::_who_held(&[{ let o27 = rt::get(&v_asked, rt::k(K + 4 /* who */))?; if rt::truthy(&o27) { o27 } else { rt::k(K + 27 /* them */).clone() } }, { let o28 = rt::get(&v_asked, rt::k(K + 12 /* key */))?; if rt::truthy(&o28) { o28 } else { rt::k(K + 1 /*  */).clone() } }])?;
        return Ok(rt::method(&crate::compose::pick(&[if rt::truthy(&v_yes) { rt::g(n::G_THEN_ALONE) } else { rt::g(n::G_THEN_NOT_ALONE) }, v_memory.clone(), v_text.clone()])?, "format", &[], &[("who", v_who.clone())])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_SHOULD_I_MORE), "search", &[v_said.clone()], &[])?) {
        v_turns = { let o29 = rt::get(&v_memory, rt::k(K + 5 /* turns */))?; if rt::truthy(&o29) { o29 } else { V::list(vec![]) } };
        v_last = if (rt::truthy(&v_turns) && rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict])) { rt::index(&v_turns, &V::Int(-1))? } else { V::dict(rt::Dict::default()) };
        if rt::eq_str(&rt::get(&v_last, rt::k(K + 10 /* module */))?, "household") {
            return Ok(crate::compose::pick(&[rt::g(n::G_SHOULD_MORE), v_memory.clone(), v_text.clone()])?);
        }
    }
    v_found = rt::method(&rt::g(n::G_THEIR_HOUSE_WHO), "search", &[v_said.clone()], &[])?;
    if rt::truthy(&v_found) {
        v_named = { let o31 = rt::method(&v_found, "group", &[rt::k(K + 4 /* who */).clone()], &[])?; if rt::truthy(&o31) { o31 } else { rt::method(&v_found, "group", &[rt::k(K + 28 /* who2 */).clone()], &[])? } };
        if rt::truthy(&v_named) {
            let w32 = self::_who_asked(&[v_named.clone(), v_memory.clone()])?;
            let u32 = rt::unpack(&w32, 2)?;
            v_who = u32[0].clone();
            v_key = u32[1].clone();
            v_them = self::_who_held(&[v_who.clone(), v_key.clone()])?;
        } else {
            v_them = rt::method(&v_found, "group", &[rt::k(K + 29 /* who3 */).clone()], &[])?;
        }
        let w34 = { let mut d33 = rt::Dict::default();
rt::dict_put(&mut d33, rt::k(K + 4 /* who */).clone(), if rt::truthy(&v_named) { rt::bound(&v_who, "who")? } else { v_them.clone() })?;
rt::dict_put(&mut d33, rt::k(K + 12 /* key */).clone(), if rt::truthy(&v_named) { rt::bound(&v_key, "key")? } else { rt::k(K + 1 /*  */).clone() })?;
rt::dict_put(&mut d33, rt::k(K + 8 /* ask */).clone(), rt::k(K + 4 /* who */).clone())?;
V::dict(d33) };
        rt::set_index(&v_memory, rt::k(K + 6 /* household_asked */), w34)?;
        return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_THEIRS_NOT_SAID_WHO), v_memory.clone(), v_text.clone()])?, "format", &[], &[("who", v_them.clone())])?);
    }
    v_found = rt::method(&rt::g(n::G_THEIR_HOUSE_ASK), "search", &[v_said.clone()], &[])?;
    if rt::truthy(&v_found) {
        let w37 = self::_who_asked(&[{ let o36 = rt::method(&v_found, "group", &[rt::k(K + 4 /* who */).clone()], &[])?; if rt::truthy(&o36) { o36 } else { { let o35 = rt::method(&v_found, "group", &[rt::k(K + 28 /* who2 */).clone()], &[])?; if rt::truthy(&o35) { o35 } else { rt::k(K + 1 /*  */).clone() } } } }, v_memory.clone()])?;
        let u37 = rt::unpack(&w37, 2)?;
        v_who = u37[0].clone();
        v_key = u37[1].clone();
        v_held = if rt::truthy(&v_key) { rt::get(&self::_their_households(&[v_memory.clone()])?, &v_key)? } else { V::None };
        if rt::is(&v_held, &V::Bool(true)) {
            return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_THEIRS_ALONE), v_memory.clone(), v_text.clone()])?, "format", &[], &[("who", v_who.clone())])?);
        }
        if rt::is(&v_held, &V::Bool(false)) {
            return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_THEIRS_WITH), v_memory.clone(), v_text.clone()])?, "format", &[], &[("who", self::_who_held(&[v_who.clone(), v_key.clone()])?)])?);
        }
        let w39 = { let mut d38 = rt::Dict::default();
rt::dict_put(&mut d38, rt::k(K + 4 /* who */).clone(), v_who.clone())?;
rt::dict_put(&mut d38, rt::k(K + 12 /* key */).clone(), v_key.clone())?;
rt::dict_put(&mut d38, rt::k(K + 8 /* ask */).clone(), rt::k(K + 7 /* alone */).clone())?;
V::dict(d38) };
        rt::set_index(&v_memory, rt::k(K + 6 /* household_asked */), w39)?;
        return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_THEIRS_NOT_SAID), v_memory.clone(), v_text.clone()])?, "format", &[], &[("who", v_who.clone())])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_WHO_LIVES), "search", &[v_said.clone()], &[])?) {
        v_held = self::_held(&[v_memory.clone()])?;
        if rt::is_none(&v_held) {
            if rt::truthy(&crate::memory::counts::answer(&[v_said.clone(), v_memory.clone()])?) {
                return Ok(V::None);
            }
            return Ok(crate::compose::pick(&[rt::g(n::G_NOT_SAID), v_memory.clone(), v_text.clone()])?);
        }
        if rt::truthy(&rt::index(&v_held, rt::k(K + 7 /* alone */))?) {
            return Ok(crate::compose::pick(&[rt::g(n::G_ALONE), v_memory.clone(), v_text.clone()])?);
        }
        v_people = rt::index(&v_held, rt::k(K + 14 /* people */))?;
        if rt::eq(&V::int(rt::len(&v_people)?), &V::Int(1)) {
            v_who = rt::index(&v_people, &V::Int(0))?;
        } else {
            if rt::eq(&V::int(rt::len(&v_people)?), &V::Int(2)) {
                v_who = rt::add(&rt::add(&rt::index(&v_people, &V::Int(0))?, rt::k(K + 30 /*  and  */))?, &rt::index(&v_people, &V::Int(1))?)?;
            } else {
                v_who = rt::add(&rt::add(&rt::method(rt::k(K + 31 /* ,  */), "join", &[rt::slice(&v_people, &V::None, &V::Int(-1), &V::None)?], &[])?, rt::k(K + 30 /*  and  */))?, &rt::index(&v_people, &V::Int(-1))?)?;
            }
        }
        return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_WITH_SOMEONE), v_memory.clone(), v_text.clone()])?, "format", &[], &[("who", v_who.clone())])?);
    }
    v_found = { let o40 = rt::method(&rt::g(n::G_JUST_ME_AND), "match", &[v_said.clone()], &[])?; if rt::truthy(&o40) { o40 } else { rt::method(&rt::g(n::G_JUST_ME), "match", &[v_said.clone()], &[])? } };
    if (rt::truthy(&v_found) && !(rt::truthy(&rt::get(&rt::method(&v_found, "groupdict", &[], &[])?, rt::k(K + 4 /* who */))?) || false)) {
        return Ok(V::None);
    }
    if rt::truthy(&v_found) {
        v_who = self::_who_said(&[rt::get(&rt::method(&v_found, "groupdict", &[], &[])?, rt::k(K + 4 /* who */))?])?;
        if !rt::truthy(&v_who) {
            return Ok(V::None);
        }
        return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_THEIR_HOUSE), v_memory.clone(), v_text.clone()])?, "format", &[], &[("who", v_who.clone()), ("Who", rt::add(&rt::method(&rt::slice(&v_who, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_who, &V::Int(1), &V::None, &V::None)?)?)])?);
    }
    return Ok(V::None);
}
static SIG_answer: rt::Sig = rt::Sig { name: "answer", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// This line, because the household is the whole of it.
pub fn takes_as_it_comes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_found = V::Undef;
    if !rt::isa(&v_text, &[B::str]) {
        return Ok(V::Bool(false));
    }
    v_said = rt::method(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&v_text)?)?], &[])?, "strip", &[rt::k(K + 15 /*  .!, */).clone()], &[])?;
    if rt::truthy(&rt::method(&rt::g(n::G_WHO_LIVES), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(!rt::truthy(&crate::memory::counts::answer(&[v_said.clone(), v_memory.clone()])?)));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_THEIR_HOUSE_ASK), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_THEIR_HOUSE_WHO), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&self::_the_ask_it_answers(&[v_said.clone(), v_memory.clone()])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_SHOULD_I_MORE), "search", &[v_said.clone()], &[])?) {
        v_turns = { let o41 = rt::get(&v_memory, rt::k(K + 5 /* turns */))?; if rt::truthy(&o41) { o41 } else { V::list(vec![]) } };
        v_last = if (rt::truthy(&v_turns) && rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict])) { rt::index(&v_turns, &V::Int(-1))? } else { V::dict(rt::Dict::default()) };
        return Ok(V::Bool(rt::eq_str(&rt::get(&v_last, rt::k(K + 10 /* module */))?, "household")));
    }
    v_found = { let o43 = rt::method(&rt::g(n::G_JUST_ME_AND), "match", &[v_said.clone()], &[])?; if rt::truthy(&o43) { o43 } else { rt::method(&rt::g(n::G_JUST_ME), "match", &[v_said.clone()], &[])? } };
    return Ok(V::Bool((rt::truthy(&v_found) && rt::truthy(&rt::get(&rt::method(&v_found, "groupdict", &[], &[])?, rt::k(K + 4 /* who */))?))));
}
static SIG_takes_as_it_comes: rt::Sig = rt::Sig { name: "takes_as_it_comes", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_counts, rt::import_from(crate::memory::ID, "counts")?);
    rt::gset(n::G_WHO_LIVES, rt::pattern(rt::k(K + 32), &V::Int(2))?);
    rt::gset(n::G_JUST_ME_AND, rt::pattern(rt::k(K + 33), &V::Int(2))?);
    rt::gset(n::G_JUST_ME, rt::pattern(rt::k(K + 34), &V::Int(2))?);
    rt::gset(n::G_ON_MY_OWN, rt::pattern(rt::k(K + 35), &V::Int(2))?);
    rt::gset(n::G_SHOULD_I_MORE, rt::pattern(rt::k(K + 36), &V::Int(2))?);
    rt::gset(n::G_YES_AND_NO, rt::pattern(rt::k(K + 37), &V::Int(2))?);
    rt::gset(n::G_THEIR_HOUSE_ASK, rt::pattern(rt::k(K + 38), &V::Int(2))?);
    rt::gset(n::G_THEIR_ALONE_SAID, rt::pattern(rt::k(K + 39), &V::Int(2))?);
    rt::gset(n::G_THEIR_HOUSE_WHO, rt::pattern(rt::k(K + 40), &V::Int(2))?);
    rt::gset(n::G_THEIR, rt::k(K + 41 /* {who} */).clone());
    rt::gset(n::G_WITH_SOMEONE, rt::k(K + 42).clone());
    rt::gset(n::G_ALONE, rt::k(K + 43).clone());
    rt::gset(n::G_NOT_SAID, rt::k(K + 44).clone());
    rt::gset(n::G_THEIR_HOUSE, rt::k(K + 45).clone());
    rt::gset(n::G_THEIRS_NOT_SAID, rt::k(K + 46).clone());
    rt::gset(n::G_THEIRS_NOT_SAID_WHO, rt::k(K + 47).clone());
    rt::gset(n::G_SHOULD_MORE, rt::k(K + 48).clone());
    rt::gset(n::G_THEN_ALONE, rt::k(K + 49).clone());
    rt::gset(n::G_THEN_NOT_ALONE, rt::k(K + 50).clone());
    rt::gset(n::G_THEIRS_WITH, rt::k(K + 51).clone());
    rt::gset(n::G_THEIRS_ALONE, rt::k(K + 52).clone());
    rt::gset(n::G__who_said, rt::def(&SIG__who_said, vec![], self::_who_said));
    rt::gset(n::G__who_asked, rt::def(&SIG__who_asked, vec![], self::_who_asked));
    rt::gset(n::G__OBJECTS, rt::k(K + 53).clone());
    rt::gset(n::G__who_held, rt::def(&SIG__who_held, vec![], self::_who_held));
    rt::gset(n::G_THE_ANSWER_ASKED, rt::pattern(rt::k(K + 54), &V::Int(2))?);
    rt::gset(n::G__the_ask_it_answers, rt::def(&SIG__the_ask_it_answers, vec![], self::_the_ask_it_answers));
    rt::gset(n::G__their_households, rt::def(&SIG__their_households, vec![], self::_their_households));
    rt::gset(n::G__held, rt::def(&SIG__held, vec![], self::_held));
    rt::gset(n::G_observe, rt::def(&SIG_observe, vec![], self::observe));
    rt::gset(n::G_answer, rt::def(&SIG_answer, vec![], self::answer));
    rt::gset(n::G_takes_as_it_comes, rt::def(&SIG_takes_as_it_comes, vec![], self::takes_as_it_comes));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
