//! Generated from `bot/knowledge/a_plain_noise_word_on_a_machine.py` by tools/py2rs.py.
//!
//! A sound a machine makes, said with a word the machine's own card did not know by name.
//!
//! "The radiator is clattering" and "my laptop fan is making a racket" are the same faults as "the
//! radiator is noisy" and "my laptop fan is loud", and until now only the second pair got the card:
//! the first pair came back as a reflection of the line ("Got it - the radiator is clattering").
//!
//! The radiator card and the laptop fan card live in two files that every lane is editing, and a
//! change inside their word lists is always a conflict. These two rows are the same cards keyed on
//! the plain words for a sound, so they are here as their own domain and nothing hot has to move. The
//! machine still has to be named and the words are about a sound, so a leaking radiator, a bleeding
//! one, a cold top, a thermostat, a quarrel and a room fan all keep the answers they had.
//!
//! Each row mirrors one card and says which: `radiator-plain-noise` is the pipes answer of
//! `radiator-noise` in `home.py`, and `laptop-fan-plain-noise` is the vents answer of
//! `laptop-fan-loud` in `technology.py`. If either card's wording is rewritten, its row here has to
//! follow, which is the price of not editing the hot files.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 128;
const K: u32 = 9914;

/// Where this module keeps its names.
pub mod n {
    pub const G_entry: u32 = 10836;
    pub const G_ANSWERS: u32 = 10837;
    pub const G__NOISE: u32 = 10838;
    pub const G__PIPES: u32 = 10839;
    pub const G__VENTS: u32 = 10840;
    pub const G_ENTRIES: u32 = 10841;
}


fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 0).clone());
    rt::gset(n::G__NOISE, rt::k(K + 1).clone());
    rt::gset(n::G__PIPES, rt::k(K + 2).clone());
    rt::gset(n::G__VENTS, rt::k(K + 3).clone());
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 4 /* radiator-plain-noise */).clone(), V::tuple(vec![rt::k(K + 5).clone(), rt::g_checked(n::G__NOISE, "_NOISE")?]), rt::g_checked(n::G__PIPES, "_PIPES")?, rt::k(K + 6).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 7 /* laptop-fan-plain-noise */).clone(), V::tuple(vec![rt::k(K + 8).clone(), rt::g_checked(n::G__NOISE, "_NOISE")?]), rt::g_checked(n::G__VENTS, "_VENTS")?, rt::k(K + 9).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
