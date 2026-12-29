//! Generated from `bot/compose/the_trouble_named.py` by tools/py2rs.py.
//!
//! A thing named as the trouble - "its the electric thats the problem", "the problem is the car".
//!
//! Five of seven wordings of this shape reached the intake form on main: "I'm listening - say more if
//! it helps", "Thanks for telling me - I'm here if you want to dig into any of that", "Got it. Is
//! there anything you'd like a hand with?". A person who names the trouble has handed over the
//! subject of the next few turns; a nod hands it back to them and asks for nothing.
//!
//! What a friend does with it is say the two ways that thing usually goes wrong and ask which one it
//! is, because from there the next step is obvious and it is a different next step for each: a bill
//! is a payment plan, and a supply that has gone is the supplier's. That is one short question about
//! the thing they named, not a shrug and not a list - the shape STYLE.md shows for "this spreadsheet
//! is killing me" ("What's it fighting you on, formulas or formatting?").
//!
//! Only the things where two branches really are the whole of it are here: a supply, the heating,
//! water, a vehicle, a connection, a bill. A body part named as the trouble ("its my back thats the
//! problem") is a health line with its own cards, a pet is not a thing that goes wrong in twos, and
//! anything else returns None and keeps the reply it had.
//!
//! And the question is only ever better than a *shrug*. The composer is asked what it would have said
//! first, and unless that is a receipt, a neutral line or a hedge, this stands down: "the problem is
//! the council" is a Citizens Advice pointer and "its the boiler thats the problem" is a plumber, and
//! both keep their turn. The same trade `where_it_answers` makes, for the same reason.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 104;
const K: u32 = 8499;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 9625;
    pub const G_fallback: u32 = 9626;
    pub const G_A_THE_TROUBLE: u32 = 9627;
    pub const G_A_BROKEN_NOW: u32 = 9628;
    pub const G_A_ASK: u32 = 9629;
    pub const G_FILLER: u32 = 9630;
    pub const G__has: u32 = 9631;
    pub const G_SUPPLY: u32 = 9632;
    pub const G_HEATING: u32 = 9633;
    pub const G_WATER: u32 = 9634;
    pub const G_VEHICLE: u32 = 9635;
    pub const G_CONNECTION: u32 = 9636;
    pub const G_BILL: u32 = 9637;
    pub const G_SAY: u32 = 9638;
    pub const G__family: u32 = 9639;
    pub const G__the_wording: u32 = 9640;
    pub const G_reply_for: u32 = 9641;
}


pub fn _has(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = a[1].clone();
    return Ok(V::Bool(rt::meets(&rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), v_text.clone()], &[])?], &[])?, &rt::b(B::set, &[v_words.clone()], &[])?)?));
}
static SIG__has: rt::Sig = rt::Sig { name: "_has", params: &["text", "words"], positional: 2, vararg: false, kwarg: false };

/// The two-way family the named thing belongs to, or None.
pub fn _family(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    if rt::truthy(&self::_has(&[v_thing.clone(), rt::g(n::G_VEHICLE)])?) {
        return Ok(rt::k(K + 1 /* vehicle */).clone());
    }
    if rt::truthy(&self::_has(&[v_thing.clone(), rt::g(n::G_CONNECTION)])?) {
        return Ok(rt::k(K + 2 /* connection */).clone());
    }
    if rt::truthy(&self::_has(&[v_thing.clone(), rt::g(n::G_BILL)])?) {
        return Ok(rt::k(K + 3 /* bill */).clone());
    }
    if rt::truthy(&self::_has(&[v_thing.clone(), rt::g(n::G_SUPPLY)])?) {
        return Ok(rt::k(K + 4 /* supply */).clone());
    }
    if rt::truthy(&self::_has(&[v_thing.clone(), rt::g(n::G_HEATING)])?) {
        return Ok(rt::k(K + 5 /* heating */).clone());
    }
    if rt::truthy(&self::_has(&[v_thing.clone(), rt::g(n::G_WATER)])?) {
        return Ok(rt::k(K + 6 /* water */).clone());
    }
    return Ok(V::None);
}
static SIG__family: rt::Sig = rt::Sig { name: "_family", params: &["thing"], positional: 1, vararg: false, kwarg: false };

pub fn _the_wording(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_family = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_wordings = V::Undef;
    let r1: Result<(), rt::Exc> = 't1: {
        v_turns = { let o2 = rt::tr!('t1, rt::get(&v_memory, rt::k(K + 8 /* turns */))); if rt::truthy(&o2) { o2 } else { rt::k(K + 7).clone() } };
        Ok(())
    };
    if let Err(e1) = r1 {
        if e1.is(&[rt::Kind::AttributeError]) {
            v_turns = rt::k(K + 7).clone();
        } else
        {
        return Err(e1);
        }
    }
    v_wordings = rt::index(&rt::g(n::G_SAY), &v_family)?;
    return Ok(rt::index(&v_wordings, &rt::rem(&V::int(rt::len(&v_turns)?), &V::int(rt::len(&v_wordings)?))?)?);
}
static SIG__the_wording: rt::Sig = rt::Sig { name: "_the_wording", params: &["memory", "family"], positional: 2, vararg: false, kwarg: false };

/// A question about the thing they named as the trouble, or None when it is another line.
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_match = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_words = V::Undef;
    let mut v_family = V::Undef;
    let mut v_said = V::Undef;
    v_clean = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o3 = v_text.clone(); if rt::truthy(&o3) { o3 } else { rt::k(K + 10 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_clean) || rt::contains(&v_clean, rt::k(K + 11 /* ? */))?) {
        return Ok(V::None);
    }
    v_match = rt::method(&rt::g(n::G_A_THE_TROUBLE), "search", &[v_clean.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_thing = rt::strip(&{ let o5 = rt::method(&v_match, "group", &[rt::k(K + 13 /* thing */).clone()], &[])?; if rt::truthy(&o5) { o5 } else { { let o4 = rt::method(&v_match, "group", &[rt::k(K + 12 /* thing2 */).clone()], &[])?; if rt::truthy(&o4) { o4 } else { rt::k(K + 10 /*  */).clone() } } } })?;
    if !rt::truthy(&v_thing) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_ASK), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    v_rest = rt::add(&rt::add(&rt::slice(&v_clean, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?, rt::k(K + 9 /*   */))?, &rt::slice(&v_clean, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?)?;
    if rt::truthy(&V::list({ let mut l6: Vec<V> = Vec::new();
    for x7 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), v_rest.clone()], &[])?)? {
    let v_word = x7;
    if !!rt::contains(&rt::g(n::G_FILLER), &v_word)? { continue; }
    l6.push(v_word.clone());
    }
l6 })) {
        return Ok(V::None);
    }
    v_words = V::list({ let mut l8: Vec<V> = Vec::new();
    for x9 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), v_thing.clone()], &[])?)? {
    let v_word = x9;
    if !!rt::contains(&rt::g(n::G_FILLER), &v_word)? { continue; }
    l8.push(v_word.clone());
    }
l8 });
    if !rt::truthy(&v_words) {
        return Ok(V::None);
    }
    v_family = self::_family(&[v_thing.clone()])?;
    if rt::is_none(&v_family) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_BROKEN_NOW), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    v_said = crate::compose::fallback_chain::reply_for(&[v_text.clone(), if !rt::is_none(&v_memory) { v_memory.clone() } else { V::dict(rt::Dict::default()) }, V::Bool(true)])?;
    if (rt::truthy(&v_said) && !(rt::truthy(&crate::compose::fallback::_nothing_to_stand_behind(&[v_said.clone()])?) || rt::truthy(&crate::compose::fallback::_is_a_hedge(&[v_said.clone()])?))) {
        return Ok(V::None);
    }
    return Ok(self::_the_wording(&[if !rt::is_none(&v_memory) { v_memory.clone() } else { V::dict(rt::Dict::default()) }, v_family.clone()])?);
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_fallback, rt::import_from(crate::compose::ID, "fallback")?);
    rt::gset(n::G_A_THE_TROUBLE, rt::pattern(rt::k(K + 14), &V::Int(2))?);
    rt::gset(n::G_A_BROKEN_NOW, rt::pattern(rt::k(K + 15), &V::Int(2))?);
    rt::gset(n::G_A_ASK, rt::pattern(rt::k(K + 16), &V::Int(2))?);
    rt::gset(n::G_FILLER, rt::const_set(rt::k(K + 17), true));
    rt::gset(n::G__has, rt::def(&SIG__has, vec![], self::_has));
    rt::gset(n::G_SUPPLY, rt::k(K + 18).clone());
    rt::gset(n::G_HEATING, rt::k(K + 19).clone());
    rt::gset(n::G_WATER, rt::k(K + 20).clone());
    rt::gset(n::G_VEHICLE, rt::k(K + 21).clone());
    rt::gset(n::G_CONNECTION, rt::k(K + 22).clone());
    rt::gset(n::G_BILL, rt::k(K + 23).clone());
    rt::gset(n::G_SAY, rt::k(K + 24).clone());
    rt::gset(n::G__family, rt::def(&SIG__family, vec![], self::_family));
    rt::gset(n::G__the_wording, rt::def(&SIG__the_wording, vec![], self::_the_wording));
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![V::Undef, V::None], self::reply_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
