//! Generated from `bot/knowledge/how_it_works.py` by tools/py2rs.py.
//!
//! How an everyday thing works: the mechanism, said in one short card.
//!
//! `explains.py` owns this question and its asking words, and these eight subjects had no row in
//! it, so the line fell through to the composer and came back as something else entirely:
//!
//!     how does a hearing aid work        "Nothing of it reached me here, so tell me: how did it go?"
//!     how does a pacemaker work          the same card again
//!     how does a septic tank work        the same card again
//!     how does a sail work               "I wasn't there, so you're the one who knows"
//!     what is a spinning class           "I'm not sure about that one, sorry"
//!     what does cruise control do        "I don't know enough to answer that honestly"
//!     what is decaf coffee               "That's beyond what I know well, sorry"
//!     how does an induction hob work     the instructions for cleaning a hob
//!
//! That last one is the worst of them: the hob's cleaning row keys the word "hob", so a person
//! asking how induction heats a pan was told to wipe it with hot soapy water. Each row here needs
//! the thing *and* the ask for its mechanism, so "how much does a hearing aid cost", "my septic
//! tank smells" and "how do i clean an induction hob" keep the answers they had.
//!
//! A separate file rather than rows inside `explains.py` because that file is over 2,000 lines and
//! a new domain registers itself.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 195;
const K: u32 = 33075;

/// Where this module keeps its names.
pub mod n {
    pub const G_MECHANISM: u32 = 17168;
    pub const G_TROUBLE: u32 = 17169;
    pub const G_entry: u32 = 17170;
    pub const G_ANSWERS: u32 = 17171;
    pub const G_A_HEARING_AID: u32 = 17172;
    pub const G_A_PACEMAKER: u32 = 17173;
    pub const G_A_SEPTIC_TANK: u32 = 17174;
    pub const G_A_SPIN_CLASS: u32 = 17175;
    pub const G_A_SAIL: u32 = 17176;
    pub const G_CRUISE_CONTROL: u32 = 17177;
    pub const G_DECAF: u32 = 17178;
    pub const G_AN_INDUCTION_HOB: u32 = 17179;
    pub const G_ENTRIES: u32 = 17180;
}


fn init_0() -> R<()> {
    rt::gset(n::G_MECHANISM, rt::k(K + 0).clone());
    rt::gset(n::G_TROUBLE, rt::k(K + 1).clone());
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 2).clone());
    rt::gset(n::G_A_HEARING_AID, rt::k(K + 3).clone());
    rt::gset(n::G_A_PACEMAKER, rt::k(K + 4).clone());
    rt::gset(n::G_A_SEPTIC_TANK, rt::k(K + 5).clone());
    rt::gset(n::G_A_SPIN_CLASS, rt::k(K + 6).clone());
    rt::gset(n::G_A_SAIL, rt::k(K + 7).clone());
    rt::gset(n::G_CRUISE_CONTROL, rt::k(K + 8).clone());
    rt::gset(n::G_DECAF, rt::k(K + 9).clone());
    rt::gset(n::G_AN_INDUCTION_HOB, rt::k(K + 10).clone());
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 11 /* how-a-hearing-aid-works */).clone(), V::tuple(vec![rt::k(K + 12).clone(), rt::g_checked(n::G_MECHANISM, "MECHANISM")?]), rt::g_checked(n::G_A_HEARING_AID, "A_HEARING_AID")?, rt::g_checked(n::G_TROUBLE, "TROUBLE")?, V::Int(1), rt::g_checked(n::G_MECHANISM, "MECHANISM")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 13 /* how-a-pacemaker-works */).clone(), V::tuple(vec![rt::k(K + 14).clone(), rt::g_checked(n::G_MECHANISM, "MECHANISM")?]), rt::g_checked(n::G_A_PACEMAKER, "A_PACEMAKER")?, rt::g_checked(n::G_TROUBLE, "TROUBLE")?, V::Int(1), rt::g_checked(n::G_MECHANISM, "MECHANISM")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 15 /* how-a-septic-tank-works */).clone(), V::tuple(vec![rt::k(K + 16).clone(), rt::g_checked(n::G_MECHANISM, "MECHANISM")?]), rt::g_checked(n::G_A_SEPTIC_TANK, "A_SEPTIC_TANK")?, rt::g_checked(n::G_TROUBLE, "TROUBLE")?, V::Int(1), rt::g_checked(n::G_MECHANISM, "MECHANISM")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 17 /* what-a-spinning-class-is */).clone(), V::tuple(vec![rt::k(K + 18).clone(), rt::g_checked(n::G_MECHANISM, "MECHANISM")?]), rt::g_checked(n::G_A_SPIN_CLASS, "A_SPIN_CLASS")?, rt::g_checked(n::G_TROUBLE, "TROUBLE")?, V::Int(1), rt::g_checked(n::G_MECHANISM, "MECHANISM")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 19 /* how-a-sail-works */).clone(), rt::k(K + 20).clone(), rt::g_checked(n::G_A_SAIL, "A_SAIL")?, rt::add(&rt::g_checked(n::G_TROUBLE, "TROUBLE")?, rt::k(K + 21))?, V::Int(1), rt::g_checked(n::G_MECHANISM, "MECHANISM")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 22 /* what-cruise-control-does */).clone(), V::tuple(vec![rt::k(K + 23).clone(), rt::g_checked(n::G_MECHANISM, "MECHANISM")?]), rt::g_checked(n::G_CRUISE_CONTROL, "CRUISE_CONTROL")?, rt::g_checked(n::G_TROUBLE, "TROUBLE")?, V::Int(1), rt::g_checked(n::G_MECHANISM, "MECHANISM")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 24 /* what-decaf-coffee-is */).clone(), V::tuple(vec![rt::k(K + 25).clone(), rt::g_checked(n::G_MECHANISM, "MECHANISM")?]), rt::g_checked(n::G_DECAF, "DECAF")?, rt::g_checked(n::G_TROUBLE, "TROUBLE")?, V::Int(1), rt::g_checked(n::G_MECHANISM, "MECHANISM")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 26 /* how-an-induction-hob-works */).clone(), V::tuple(vec![rt::k(K + 27).clone(), rt::g_checked(n::G_MECHANISM, "MECHANISM")?]), rt::g_checked(n::G_AN_INDUCTION_HOB, "AN_INDUCTION_HOB")?, rt::add(&rt::g_checked(n::G_TROUBLE, "TROUBLE")?, rt::k(K + 28))?, V::Int(1), rt::g_checked(n::G_MECHANISM, "MECHANISM")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
