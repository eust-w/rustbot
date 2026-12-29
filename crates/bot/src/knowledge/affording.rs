//! Generated from `bot/knowledge/affording.py` by tools/py2rs.py.
//!
//! Saying no to something you cannot afford: the invitation, not the price.
//!
//! The answers lane owns this domain. Everything here is data: the row is keyed by meaning (an
//! invitation that costs more than the person has) and phrased the way a sensible friend would
//! answer, not the way the money or the event happens to be worded.
//!
//! Why the row is here rather than in `money` or `family`: those two domains already hold
//! `gift-budget`, which keys `friend` beside `afford` because it answers what a present should
//! cost. Any line that says "I cannot afford it" and names a friend therefore reads as a question
//! about a price, and the answer a person got was "Roughly £10 to £15 covers a secret santa or a
//! colleague" - a figure, to somebody who has just said they cannot go. `family`'s
//! `friend-cant-afford-wedding` is the right card and answered weddings only. This row is the
//! other half of the subject in one place, so a holiday, a stag, a hen, a birthday dinner and a
//! share of a trip all reach the same answer, the price rows keep their own lines, and a wedding
//! keeps `friend-cant-afford-wedding`, which already says it well.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 129;
const K: u32 = 9924;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 10842;
    pub const G_entry: u32 = 10843;
    pub const G_ANSWERS: u32 = 10844;
    pub const G__NO_MONEY: u32 = 10845;
    pub const G__THE_OCCASION: u32 = 10846;
    pub const G__A_PERSON_OR_AN_INVITATION: u32 = 10847;
    pub const G__PLANNING: u32 = 10848;
    pub const G__an_invitation_is_what_they_cannot_afford: u32 = 10849;
    pub const G_ENTRIES: u32 = 10850;
}


/// Whether the money that is not there was for something somebody asked them to.
///
/// True means this row may answer. A line with no "cant afford" in it is untouched, so every
/// other way of saying the money is short keeps whatever row it had. A line with one has to
/// name the person or the invitation, and must not be a line about planning or pricing.
pub fn _an_invitation_is_what_they_cannot_afford(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_reading = V::Undef;
    let mut v_words = V::Undef;
    let mut v_text = V::Undef;
    v_reading = { let o2 = v_understood.clone(); if rt::truthy(&o2) { o2 } else { V::dict(rt::Dict::default()) } };
    v_words = rt::join(rt::k(K + 0 /*   */), { let mut l3: Vec<V> = Vec::new();
    for x4 in rt::iter(&{ let o5 = rt::get(&v_reading, rt::k(K + 2 /* words */))?; if rt::truthy(&o5) { o5 } else { rt::k(K + 1).clone() } })? {
    let v_one = x4;
    l3.push(rt::str(&v_one));
    }
l3 })?;
    v_text = { let o6 = rt::str(&{ let o8 = rt::get(&v_reading, rt::k(K + 5 /* clean */))?; if rt::truthy(&o8) { o8 } else { { let o7 = rt::get(&v_reading, rt::k(K + 4 /* text */))?; if rt::truthy(&o7) { o7 } else { rt::k(K + 3 /*  */).clone() } } } }); if rt::truthy(&o6) { o6 } else { v_words.clone() } };
    if !rt::truthy(&rt::method(&rt::g(n::G__A_PERSON_OR_AN_INVITATION), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__PLANNING), "search", &[v_text.clone()], &[])?)));
}
static SIG__an_invitation_is_what_they_cannot_afford: rt::Sig = rt::Sig { name: "_an_invitation_is_what_they_cannot_afford", params: &["understood"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 6).clone());
    rt::gset(n::G__NO_MONEY, rt::k(K + 7).clone());
    rt::gset(n::G__THE_OCCASION, rt::k(K + 8).clone());
    rt::gset(n::G__A_PERSON_OR_AN_INVITATION, rt::pattern(rt::k(K + 9), &V::Int(2))?);
    rt::gset(n::G__PLANNING, rt::pattern(rt::k(K + 10), &V::Int(2))?);
    rt::gset(n::G__an_invitation_is_what_they_cannot_afford, rt::def(&SIG__an_invitation_is_what_they_cannot_afford, vec![], self::_an_invitation_is_what_they_cannot_afford));
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 11 /* an-invitation-you-cannot-afford */).clone(), V::tuple(vec![rt::g_checked(n::G__NO_MONEY, "_NO_MONEY")?, rt::g_checked(n::G__THE_OCCASION, "_THE_OCCASION")?]), rt::k(K + 12).clone(), rt::k(K + 13).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__an_invitation_is_what_they_cannot_afford), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
