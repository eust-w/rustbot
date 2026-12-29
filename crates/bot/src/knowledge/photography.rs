//! Generated from `bot/knowledge/photography.py` by tools/py2rs.py.
//!
//! Photography: how to take a better photo with the phone that is already in your pocket.
//!
//! A camera question is not a screen-time question and it is not all one question either. These are
//! the four shapes people send: the landscape that came out flat, the selfie, the portrait-mode blur,
//! and the moon. Each key is the meaning of the ask (a photo, a selfie, a mode, a small bright thing
//! in a dark sky), not a phrasing, so "why are my pictures hazy" and "how do i make my photos
//! sharper" reach the same row.
//!
//! The module-level tests are in tests/test_photo_questions.py.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 245;
const K: u32 = 42547;

/// Where this module keeps its names.
pub mod n {
    pub const G_entry: u32 = 20350;
    pub const G_ANSWERS: u32 = 20351;
    pub const G_ENTRIES: u32 = 20352;
    pub const G_OLD_PHOTOS: u32 = 20353;
}


fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 0).clone());
    rt::gset(n::G_ENTRIES, V::tuple(vec![crate::knowledge::lookup::entry(&[rt::k(K + 1 /* photo-better */).clone(), rt::k(K + 2).clone(), rt::k(K + 3).clone(), rt::k(K + 4).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 5 /* photo-screen */).clone(), rt::k(K + 6).clone(), rt::k(K + 7).clone(), rt::k(K + 8).clone(), V::Int(0), rt::k(K + 9).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 10 /* photo-moon-stars */).clone(), rt::k(K + 11).clone(), rt::k(K + 12).clone(), rt::k(K + 13).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 14 /* phone-selfie */).clone(), rt::k(K + 15).clone(), rt::k(K + 16).clone(), rt::k(K + 17).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 18 /* portrait-mode */).clone(), rt::k(K + 19).clone(), rt::k(K + 20).clone(), rt::k(K + 21).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    rt::gset(n::G_OLD_PHOTOS, rt::k(K + 22).clone());
    rt::gset(n::G_ENTRIES, rt::add(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, &V::tuple(vec![crate::knowledge::lookup::entry(&[rt::k(K + 23 /* old-photos */).clone(), rt::k(K + 24).clone(), rt::g_checked(n::G_OLD_PHOTOS, "OLD_PHOTOS")?, rt::k(K + 25).clone(), V::Int(2), rt::k(K + 26).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]))?);
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
