//! Generated from `bot/modules/name_taken_back.py` by tools/py2rs.py.
//!
//! The name on record, taken back by the person who gave it.
//!
//!     my name is kay
//!     im not kay                     ->  Sorry — I had you as Kay. What should I call you?
//!     dave                           ->  Hi Dave — good to meet you.
//!     whats my name                  ->  You're Dave.
//!
//! Three things went wrong on main `bc4425e`, and the store was the last of them. The line was
//! answered with nothing at all ("I'm listening — say more if it helps"), or with the person's own
//! words said back ("Got it — that's not your name.", "Got it — your names not ok."), and the name
//! stayed on record, so every turn after it called them by the name they had just said was wrong. A
//! person who says the bot has their name wrong is asking it to stop using it; the reply that does
//! that is an apology and one question, and the next bare word is the answer to it.
//!
//! The reading is `bot/memory/facts.py:the_name_they_take_back`, because it is the same reader for
//! the store's own name (pets, and the names of people they mention) and it belongs beside them. It
//! fires only against the name the store holds, so "im not sure" and "im not hungry" - the commonest
//! openings of any line - are never read as a denial of a name nobody gave.
//!
//! This module exists rather than a branch inside `bot/modules/memory_store.py` because that file is
//! past the world's size cap and cannot be uploaded (the same reason as
//! `bot/modules/trip_date_said_again.py`). It keeps the store's own record up to date and asks for
//! nothing else: `memory["asked_for"]` is the store's marker for a name question the bot has just
//! asked, which is what makes the bare "dave" on the next line read as a name rather than as noise.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 467;
const K: u32 = 70122;

/// Where this module keeps its names.
pub mod n {
    pub const G_pick: u32 = 36327;
    pub const G_extract: u32 = 36328;
    pub const G_user: u32 = 36329;
    pub const G_PRIORITY: u32 = 36330;
    pub const G_NAME_TAKEN_BACK_SAY: u32 = 36331;
    pub const G_NAME_TAKEN_BACK_BARE: u32 = 36332;
    pub const G__the_name_i_had: u32 = 36333;
    pub const G__note: u32 = 36334;
    pub const G_observe: u32 = 36335;
    pub const G__this_line: u32 = 36336;
    pub const G_respond: u32 = 36337;
    pub const G_takes_as_it_comes: u32 = 36338;
    pub const G_TAKES_AS_IT_COMES: u32 = 36339;
}


/// The name the store holds for the person, or "" when it holds none.
pub fn _the_name_i_had(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(rt::strip(&rt::str(&{ let o1 = rt::get(&crate::memory::user(&[v_memory.clone()])?, rt::k(K + 1 /* name */))?; if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } }))?);
}
static SIG__the_name_i_had: rt::Sig = rt::Sig { name: "_the_name_i_had", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The line as the store keeps it for comparing one turn with the next.
pub fn _note(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o2 = v_text.clone(); if rt::truthy(&o2) { o2 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?);
}
static SIG__note: rt::Sig = rt::Sig { name: "_note", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Take the name off the record, and leave the note the reply is written from.
///
/// The name goes here rather than in `respond` because the store keeps what a line says whatever
/// its own reply is: left in place, the next turn calls the person by the name they have just
/// said is wrong, and that is the fault this module is for.
pub fn observe(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_known = V::Undef;
    let mut v_taken = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    v_known = self::_the_name_i_had(&[v_memory.clone()])?;
    v_taken = crate::memory::facts::the_name_they_take_back(&[v_text.clone(), v_known.clone()])?;
    if rt::is_none(&v_taken) {
        return Ok(V::None);
    }
    let _ = rt::method(&crate::memory::user(&[v_memory.clone()])?, "pop", &[rt::k(K + 1 /* name */).clone(), V::None], &[])?;
    let w4 = { let mut d3 = rt::Dict::default();
rt::dict_put(&mut d3, rt::k(K + 1 /* name */).clone(), rt::str(&v_taken))?;
rt::dict_put(&mut d3, rt::k(K + 3 /* said */).clone(), self::_note(&[v_text.clone()])?)?;
V::dict(d3) };
    rt::set_index(&v_memory, rt::k(K + 4 /* name_taken_back */), w4)?;
    let w5 = rt::k(K + 1 /* name */).clone();
    rt::set_index(&v_memory, rt::k(K + 5 /* asked_for */), w5)?;
    Ok(V::None)
}
static SIG_observe: rt::Sig = rt::Sig { name: "observe", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The note left by `observe` when it was made on this line, else None.
pub fn _this_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_held = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    v_held = rt::get(&v_memory, rt::k(K + 4 /* name_taken_back */))?;
    if (!rt::isa(&v_held, &[B::dict]) || !rt::eq(&rt::get(&v_held, rt::k(K + 3 /* said */))?, &self::_note(&[v_text.clone()])?)) {
        return Ok(V::None);
    }
    return Ok(v_held.clone());
}
static SIG__this_line: rt::Sig = rt::Sig { name: "_this_line", params: &["memory", "text"], positional: 2, vararg: false, kwarg: false };

pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_held = V::Undef;
    let mut v_name = V::Undef;
    v_held = self::_this_line(&[v_memory.clone(), v_text.clone()])?;
    if rt::is_none(&v_held) {
        return Ok(V::None);
    }
    v_name = rt::strip(&rt::str(&{ let o6 = rt::get(&v_held, rt::k(K + 1 /* name */))?; if rt::truthy(&o6) { o6 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if !rt::truthy(&v_name) {
        return Ok(crate::compose::pick(&[rt::g(n::G_NAME_TAKEN_BACK_BARE), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    return Ok(crate::compose::pick(&[V::list({ let mut l7: Vec<V> = Vec::new();
    for x8 in rt::iter(&rt::g(n::G_NAME_TAKEN_BACK_SAY))? {
    let v_line = x8;
    l7.push(rt::method(&v_line, "format", &[], &[("name", v_name.clone())])?);
    }
l7 }), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True only on a line that denies the name on record: nothing else has this answer.
pub fn takes_as_it_comes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    return Ok(V::Bool(!rt::is_none(&self::_this_line(&[v_memory.clone(), v_text.clone()])?)));
}
static SIG_takes_as_it_comes: rt::Sig = rt::Sig { name: "takes_as_it_comes", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_extract, rt::import_from(crate::memory::ID, "facts")?);
    rt::gset(n::G_user, rt::import_from(crate::memory::ID, "user")?);
    rt::gset(n::G_PRIORITY, V::Int(6600));
    rt::gset(n::G_NAME_TAKEN_BACK_SAY, rt::k(K + 6).clone());
    rt::gset(n::G_NAME_TAKEN_BACK_BARE, rt::k(K + 7).clone());
    rt::gset(n::G__the_name_i_had, rt::def(&SIG__the_name_i_had, vec![], self::_the_name_i_had));
    rt::gset(n::G__note, rt::def(&SIG__note, vec![], self::_note));
    rt::gset(n::G_observe, rt::def(&SIG_observe, vec![], self::observe));
    rt::gset(n::G__this_line, rt::def(&SIG__this_line, vec![], self::_this_line));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    rt::gset(n::G_takes_as_it_comes, rt::def(&SIG_takes_as_it_comes, vec![], self::takes_as_it_comes));
    rt::gset(n::G_TAKES_AS_IT_COMES, rt::g(n::G_takes_as_it_comes));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
