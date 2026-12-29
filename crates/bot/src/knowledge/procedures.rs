//! Generated from `bot/knowledge/procedures.py` by tools/py2rs.py.
//!
//! The procedures people are sent for, asked about by name.
//!
//! The knowledge base holds conditions (conditions.py), symptoms (body.py), the scans (health.py)
//! and what to do before an appointment (appointments.py), but nothing held the procedure itself:
//! "what is a colonoscopy", "what happens during a vasectomy", "what is a root canal" were all
//! answered "That's beyond what I know well, sorry" or "I'm not sure about that one". A person who
//! has been handed a date for one of these wants four things, and the card is built in that order:
//! what it is, what happens on the day, how long it takes, and what the recovery is.
//!
//! So the subject here is the name of the procedure and the second half is how the line asks about
//! it: the explain shapes ("what is", "what happens during", "how does it work"), the length
//! shapes ("how long does it take", "how long in hospital"), the pain shapes ("does it hurt", "will
//! i be awake"), and the recovery shapes ("how long off work", "how long to recover"). `explain=True`
//! lets the bare name reach the card, and `report=True` lets a person say they are having one ("i
//! have a colonoscopy on friday") and hear the answer rather than "Got it".
//!
//! What these rows deliberately do not take: the preparation question, which is appointments.py
//! ("do i need to fast before", "what should i bring"), a scan, which is health.py ("what is an mri
//! scan"), and a named condition, which is conditions.py ("what is endometriosis"). A line about
//! pain, bleeding or a sudden turn for the worse is nobody's card here.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 252;
const K: u32 = 43414;

/// Where this module keeps its names.
pub mod n {
    pub const G_ASK_ABOUT: u32 = 20685;
    pub const G_entry: u32 = 20686;
    pub const G_ANSWERS: u32 = 20687;
    pub const G__WHAT_HAPPENS: u32 = 20688;
    pub const G__NOT_A_REQUEST_TO_EXPLAIN: u32 = 20689;
    pub const G__NOT_AN_EMERGENCY: u32 = 20690;
    pub const G__NOT_A_PERSON: u32 = 20691;
    pub const G__a_row: u32 = 20692;
    pub const G_ENTRIES: u32 = 20693;
}


pub fn _a_row(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_name = a[0].clone();
    let mut v_variants = a[1].clone();
    let mut v_reply = a[2].clone();
    let mut v_extra_avoid = a[3].clone();
    let mut v_bias = a[4].clone();
    return Ok(crate::knowledge::lookup::entry(&[v_name.clone(), V::tuple(vec![v_variants.clone(), rt::g(n::G__WHAT_HAPPENS)]), v_reply.clone(), rt::add(&rt::add(&rt::add(&rt::g(n::G__NOT_A_REQUEST_TO_EXPLAIN), &rt::g(n::G__NOT_AN_EMERGENCY))?, &rt::g(n::G__NOT_A_PERSON))?, &v_extra_avoid)?, v_bias.clone(), v_variants.clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(true), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(true), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
}
static SIG__a_row: rt::Sig = rt::Sig { name: "_a_row", params: &["name", "variants", "reply", "extra_avoid", "bias"], positional: 5, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_ASK_ABOUT, rt::import_from(crate::knowledge::lookup::ID, "ASK_ABOUT")?);
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 0).clone());
    rt::gset(n::G__WHAT_HAPPENS, rt::add(&rt::g_checked(n::G_ASK_ABOUT, "ASK_ABOUT")?, rt::k(K + 1))?);
    rt::gset(n::G__NOT_A_REQUEST_TO_EXPLAIN, rt::k(K + 2).clone());
    rt::gset(n::G__NOT_AN_EMERGENCY, rt::k(K + 3).clone());
    rt::gset(n::G__NOT_A_PERSON, rt::k(K + 4).clone());
    rt::gset(n::G__a_row, rt::def(&SIG__a_row, vec![V::Undef, V::Undef, V::Undef, rt::k(K + 5).clone(), V::Int(0)], self::_a_row));
    rt::gset(n::G_ENTRIES, V::list(vec![]));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[self::_a_row(&[rt::k(K + 6 /* colonoscopy */).clone(), rt::k(K + 7).clone(), rt::k(K + 8).clone(), rt::default(n::G__a_row, 3), V::Int(0)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[self::_a_row(&[rt::k(K + 9 /* endoscopy */).clone(), rt::k(K + 10).clone(), rt::k(K + 11).clone(), rt::default(n::G__a_row, 3), V::Int(0)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[self::_a_row(&[rt::k(K + 12 /* sigmoidoscopy */).clone(), rt::k(K + 13).clone(), rt::k(K + 14).clone(), rt::default(n::G__a_row, 3), V::Int(0)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[self::_a_row(&[rt::k(K + 15 /* cystoscopy */).clone(), rt::k(K + 16).clone(), rt::k(K + 17).clone(), rt::default(n::G__a_row, 3), V::Int(0)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[self::_a_row(&[rt::k(K + 18 /* angiogram */).clone(), rt::k(K + 19).clone(), rt::k(K + 20).clone(), rt::default(n::G__a_row, 3), V::Int(0)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[self::_a_row(&[rt::k(K + 21 /* angioplasty */).clone(), rt::k(K + 22).clone(), rt::k(K + 23).clone(), rt::default(n::G__a_row, 3), V::Int(0)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[self::_a_row(&[rt::k(K + 24 /* lumbar-puncture */).clone(), rt::k(K + 25).clone(), rt::k(K + 26).clone(), rt::default(n::G__a_row, 3), V::Int(0)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[self::_a_row(&[rt::k(K + 27 /* blood-transfusion */).clone(), rt::k(K + 28).clone(), rt::k(K + 29).clone(), rt::default(n::G__a_row, 3), V::Int(0)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[self::_a_row(&[rt::k(K + 30 /* dialysis */).clone(), rt::k(K + 31).clone(), rt::k(K + 32).clone(), rt::default(n::G__a_row, 3), V::Int(0)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[self::_a_row(&[rt::k(K + 33 /* radiotherapy */).clone(), rt::k(K + 34).clone(), rt::k(K + 35).clone(), rt::default(n::G__a_row, 3), V::Int(0)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[self::_a_row(&[rt::k(K + 36 /* chemotherapy */).clone(), rt::k(K + 37).clone(), rt::k(K + 38).clone(), rt::default(n::G__a_row, 3), V::Int(0)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[self::_a_row(&[rt::k(K + 39 /* hysterectomy */).clone(), rt::k(K + 40).clone(), rt::k(K + 41).clone(), rt::default(n::G__a_row, 3), V::Int(0)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[self::_a_row(&[rt::k(K + 42 /* keyhole-surgery */).clone(), rt::k(K + 43).clone(), rt::k(K + 44).clone(), rt::default(n::G__a_row, 3), V::Int(0)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[self::_a_row(&[rt::k(K + 45 /* vasectomy */).clone(), rt::k(K + 46).clone(), rt::k(K + 47).clone(), rt::default(n::G__a_row, 3), V::Int(0)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[self::_a_row(&[rt::k(K + 48 /* root-canal */).clone(), rt::k(K + 49).clone(), rt::k(K + 50).clone(), rt::default(n::G__a_row, 3), V::Int(0)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[self::_a_row(&[rt::k(K + 51 /* knee-replacement */).clone(), rt::k(K + 52).clone(), rt::k(K + 53).clone(), rt::k(K + 54).clone(), V::Int(0)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[self::_a_row(&[rt::k(K + 55 /* mammogram */).clone(), rt::k(K + 56).clone(), rt::k(K + 57).clone(), rt::default(n::G__a_row, 3), V::Int(0)])?], &[])?;
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
