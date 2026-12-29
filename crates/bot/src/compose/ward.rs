//! Generated from `bot/compose/ward.py` by tools/py2rs.py.
//!
//! A question about somebody's care is the ward's to answer, not a search.
//!
//! On main the questions families actually ask while somebody is in hospital all reach the
//! composer's search hedge - "I don't know enough to answer that honestly. A search should sort you
//! out quickly":
//!
//!     how long will she be in hospital        -> the search hedge
//!     when can she come home from hospital    -> "That's beyond what I know well, sorry"
//!     what ward is she on                     -> the search hedge
//!     is he allowed visitors                  -> the search hedge
//!     what time is her operation              -> the search hedge
//!     has she had the scan results yet        -> "That's beyond what I know well, sorry"
//!
//! No search settles any of them. How long a stay is, when somebody is discharged, which ward they
//! are on, when the theatre list runs and whether the results are back are all in that person's
//! notes, and the only people holding the notes are the ones looking after them. Telling somebody
//! to look it up sends them away from the one place that can answer, which is the failure STYLE.md's
//! "Not knowing, honestly" is written against: say what the bot cannot do, then name who knows.
//!
//! So every reply does two things and nothing else: it says plainly that nothing here can see the
//! notes, and it names the ward and the one thing to do - ring, ask for the nurse looking after them
//! and put the question as it was put here. Nothing is guessed: not a number of days, not a ward
//! name, not a visiting hour. The reading is the same for all of them because the reply is the same:
//! this is somebody else's patient and the notes are not here.
//!
//! What is read, in the line, is
//!
//!   - somebody it is about: he/she/they, or "my/our/his/her/their <person>" (mum, dad, son,
//!     daughter, wife, husband, partner, gran, grandad, sister, brother, friend, baby, ...), or the
//!     speaker with a place of care in the line - "how long will i be in hospital" is their own
//!     notes as much as anybody's;
//!   - a place or a person of care - hospital, ward, hospice, care home, clinic, unit, theatre,
//!     consultant, doctor, nurse, midwife - or one of the care facts that live in the notes: the
//!     operation, the scan, the results, the discharge, the visitors;
//!   - and a practical ask about it: how long, when, what time, which, where, whether they are in
//!     or out, have they had, can i, is he allowed.
//!
//! It stands down where another reading owns the line, because those are answers and this file is
//! the last resort: a symptom or an injury ("is her chest infection serious", "her wound is
//! bleeding") is the health cards', a how-to about doing something ("should i drive after the
//! operation") is knowledge the bot has, a thing of theirs to tell ("how did the scan go") is
//! how_it_went.py, and a pet's stay is the vet's line, which the composer already has. Like the
//! other readers of a hedge, `bot/modules/greeting.py` asks this only when the composer has nothing
//! but a shrug, so a line with an answer of its own never reaches this file.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 118;
const K: u32 = 9476;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 10475;
    pub const G_PERSON: u32 = 10476;
    pub const G_SELF: u32 = 10477;
    pub const G_PLACE: u32 = 10478;
    pub const G_STAFF: u32 = 10479;
    pub const G_DETAIL: u32 = 10480;
    pub const G_ASK: u32 = 10481;
    pub const G_SOMETHING_WRONG: u32 = 10482;
    pub const G_A_PET: u32 = 10483;
    pub const G_HOME_AGAIN: u32 = 10484;
    pub const G_A_STAY_IN_THE_LINE: u32 = 10485;
    pub const G_THE_BOT: u32 = 10486;
    pub const G_THE_WARD_KNOWS: u32 = 10487;
    pub const G_WHOSE: u32 = 10488;
    pub const G__whom: u32 = 10489;
    pub const G__the_place_before: u32 = 10490;
    pub const G_answer_for: u32 = 10491;
}


/// The pronoun for the person, from the words of the line: her, him, them or you.
pub fn _whom(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 0 /* (?<![a-z])she(?![a-z]) */).clone(), v_said.clone(), V::Int(2)], &[])?) {
        return Ok(rt::k(K + 1 /* her */).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 2 /* (?<![a-z])he(?![a-z]) */).clone(), v_said.clone(), V::Int(2)], &[])?) {
        return Ok(rt::k(K + 3 /* him */).clone());
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_PERSON), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::k(K + 4 /* you */).clone());
    }
    return Ok(rt::k(K + 5 /* them */).clone());
}
static SIG__whom: rt::Sig = rt::Sig { name: "_whom", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The care words of the last few turns, or "" on the first turn.
///
/// A family talks in two parts: "my mum went into hospital last night" and then "how long will
/// she be in for", "what room is she in", "can i stay overnight with her". The second turn names
/// the person and the question, and the place is one turn back. Only the place is read from the
/// earlier lines, never the answer, and three turns is enough for a person to have changed the
/// subject.
pub fn _the_place_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(rt::k(K + 6 /*  */).clone());
    }
    v_turns = V::list({ let mut l1: Vec<V> = Vec::new();
    for x2 in rt::iter(&{ let o3 = rt::get(&v_memory, rt::k(K + 7 /* turns */))?; if rt::truthy(&o3) { o3 } else { V::list(vec![]) } })? {
    let v_turn = x2;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l1.push(v_turn.clone());
    }
l1 });
    return Ok(rt::join(rt::k(K + 8 /*   */), { let mut l4: Vec<V> = Vec::new();
    for x5 in rt::iter(&rt::slice(&v_turns, &V::Int(-3), &V::None, &V::None)?)? {
    let v_turn = x5;
    l4.push(rt::lower(&rt::str(&{ let o6 = rt::get(&v_turn, rt::k(K + 9 /* user */))?; if rt::truthy(&o6) { o6 } else { rt::k(K + 6 /*  */).clone() } }))?);
    }
l4 })?);
}
static SIG__the_place_before: rt::Sig = rt::Sig { name: "_the_place_before", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The ward line for a question about somebody's care, or None to leave the reply alone.
pub fn answer_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_room = V::Undef;
    let mut v_whom = V::Undef;
    let mut v_seed = V::Undef;
    v_said = rt::method(rt::k(K + 8 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o7 = v_text.clone(); if rt::truthy(&o7) { o7 } else { rt::k(K + 6 /*  */).clone() } }))?)?], &[])?;
    if (rt::lt(&V::int(rt::len(&rt::split(&v_said)?)?), &V::Int(3))? || rt::truthy(&rt::method(&rt::g(n::G_THE_BOT), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_room = rt::method(rt::k(K + 8 /*   */), "join", &[V::tuple(vec![v_said.clone(), self::_the_place_before(&[v_memory.clone()])?])], &[])?;
    if (rt::truthy(&rt::method(&rt::g(n::G_A_PET), "search", &[v_room.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_SOMETHING_WRONG), "search", &[v_room.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_HOME_AGAIN), "search", &[v_room.clone()], &[])?)) {
        return Ok(V::None);
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G_PLACE), "search", &[v_room.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_STAFF), "search", &[v_room.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_DETAIL), "search", &[v_room.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (!(rt::truthy(&rt::method(&rt::g(n::G_PLACE), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_STAFF), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_DETAIL), "search", &[v_said.clone()], &[])?)) && !rt::truthy(&rt::method(&rt::g(n::G_A_STAY_IN_THE_LINE), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G_PERSON), "search", &[v_said.clone()], &[])?) || (rt::truthy(&rt::method(&rt::g(n::G_SELF), "search", &[v_said.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_PLACE), "search", &[v_room.clone()], &[])?))) {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_ASK), "search", &[v_said.clone()], &[])?) {
        return Ok(V::None);
    }
    v_whom = self::_whom(&[v_said.clone()])?;
    v_seed = rt::add(&rt::mul(&V::int(rt::len(&{ let o8 = rt::get(&{ let o10 = v_memory.clone(); if rt::truthy(&o10) { o10 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* turns */))?; if rt::truthy(&o8) { o8 } else { V::list(vec![]) } })?), &V::Int(31))?, &V::int(rt::len(&v_said)?))?;
    return Ok(rt::method(&rt::index(&rt::g(n::G_THE_WARD_KNOWS), &rt::rem(&v_seed, &V::int(rt::len(&rt::g(n::G_THE_WARD_KNOWS))?))?)?, "format", &[], &[("whose", rt::index(&rt::g(n::G_WHOSE), &v_whom)?), ("whom", v_whom.clone())])?);
}
static SIG_answer_for: rt::Sig = rt::Sig { name: "answer_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_PERSON, rt::pattern(rt::k(K + 10), &V::Int(2))?);
    rt::gset(n::G_SELF, rt::pattern(rt::k(K + 11 /* (?<![a-z])(?:i|me|my|mine|myself)(?![a-z]) */), &V::Int(2))?);
    rt::gset(n::G_PLACE, rt::pattern(rt::k(K + 12), &V::Int(2))?);
    rt::gset(n::G_STAFF, rt::pattern(rt::k(K + 13), &V::Int(2))?);
    rt::gset(n::G_DETAIL, rt::pattern(rt::k(K + 14), &V::Int(2))?);
    rt::gset(n::G_ASK, rt::pattern(rt::k(K + 15), &V::Int(2))?);
    rt::gset(n::G_SOMETHING_WRONG, rt::pattern(rt::k(K + 16), &V::Int(2))?);
    rt::gset(n::G_A_PET, rt::pattern(rt::k(K + 17), &V::Int(2))?);
    rt::gset(n::G_HOME_AGAIN, rt::pattern(rt::k(K + 18), &V::Int(2))?);
    rt::gset(n::G_A_STAY_IN_THE_LINE, rt::pattern(rt::k(K + 19), &V::Int(2))?);
    rt::gset(n::G_THE_BOT, rt::pattern(rt::k(K + 20 /* (?<![a-z])(?:you|your|yours|yourself)(?![a-z]) */), &V::Int(2))?);
    rt::gset(n::G_THE_WARD_KNOWS, rt::k(K + 21).clone());
    rt::gset(n::G_WHOSE, rt::k(K + 22).clone());
    rt::gset(n::G__whom, rt::def(&SIG__whom, vec![], self::_whom));
    rt::gset(n::G__the_place_before, rt::def(&SIG__the_place_before, vec![], self::_the_place_before));
    rt::gset(n::G_answer_for, rt::def(&SIG_answer_for, vec![V::Undef, V::None], self::answer_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
