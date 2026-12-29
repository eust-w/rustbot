//! Generated from `bot/knowledge/containers_frost.py` by tools/py2rs.py.
//!
//! A pot is not a patch of ground, and the frost question about it is a different one.
//!
//! `do i need to bring my pots in tonight` was answered with the allotment-rules card: the word `pots`
//! took the line to the tenancy of a plot and nothing in it was about a plant. `should i bring my pots
//! inside` was a shrug. The cards that do know about frost answer a *plant in the ground* - water the
//! soil, cover the tender plants, leave the blackened leaves alone - and the one thing that matters
//! for a container is the one thing none of them says: a pot freezes from every side, so its roots sit
//! above the frost line and a night that a border shrugs off can kill a plant in a tub.
//!
//! So the question is read as the move, not the word: the line has to ask about bringing something in,
//! moving it, or leaving it out, and only then is a pot or a tender plant what it is about. A plant
//! that has already frozen is the frost-damage card's question, and a pot that will "survive the
//! frost" is the watering card's, so both are left alone.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 151;
const K: u32 = 15151;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 12146;
    pub const G_entry: u32 = 12147;
    pub const G_ANSWERS: u32 = 12148;
    pub const G__IN_A_POT: u32 = 12149;
    pub const G__THE_COLD_AND_THE_MOVE: u32 = 12150;
    pub const G__ASK: u32 = 12151;
    pub const G__HAS_ALREADY_FROZEN: u32 = 12152;
    pub const G__the_night_is_still_coming: u32 = 12153;
    pub const G__REPLY: u32 = 12154;
    pub const G_ENTRIES: u32 = 12155;
}


/// True while the frost is still ahead of the line, which is when moving a pot is the answer.
pub fn _the_night_is_still_coming(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    v_said = rt::k(K + 0 /*  */).clone();
    if rt::isa(&v_understood, &[B::dict]) {
        v_said = rt::str(&{ let o2 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o2) { o2 } else { { let o1 = rt::get(&v_understood, rt::k(K + 1 /* clean */))?; if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } } } });
        if !rt::truthy(&v_said) {
            v_words = rt::get(&v_understood, rt::k(K + 3 /* words */))?;
            v_said = if rt::isa(&v_words, &[B::list, B::tuple]) { rt::join(rt::k(K + 4 /*   */), { let mut l3: Vec<V> = Vec::new();
            for x4 in rt::iter(&v_words)? {
            let v_word = x4;
            l3.push(rt::str(&v_word));
            }
l3 })? } else { rt::k(K + 0 /*  */).clone() };
        }
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__HAS_ALREADY_FROZEN), "search", &[rt::str(&{ let o5 = v_said.clone(); if rt::truthy(&o5) { o5 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)));
}
static SIG__the_night_is_still_coming: rt::Sig = rt::Sig { name: "_the_night_is_still_coming", params: &["understood"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 5).clone());
    rt::gset(n::G__IN_A_POT, rt::k(K + 6).clone());
    rt::gset(n::G__THE_COLD_AND_THE_MOVE, rt::k(K + 7).clone());
    rt::gset(n::G__ASK, rt::k(K + 8).clone());
    rt::gset(n::G__HAS_ALREADY_FROZEN, rt::pattern(rt::k(K + 9), &V::Int(2))?);
    rt::gset(n::G__the_night_is_still_coming, rt::def(&SIG__the_night_is_still_coming, vec![], self::_the_night_is_still_coming));
    rt::gset(n::G__REPLY, rt::k(K + 10).clone());
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 11 /* a-pot-is-not-a-border */).clone(), V::tuple(vec![rt::g_checked(n::G__IN_A_POT, "_IN_A_POT")?, rt::g_checked(n::G__THE_COLD_AND_THE_MOVE, "_THE_COLD_AND_THE_MOVE")?]), rt::g_checked(n::G__REPLY, "_REPLY")?, rt::k(K + 12).clone(), V::Int(3), rt::g_checked(n::G__ASK, "_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_night_is_still_coming), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
