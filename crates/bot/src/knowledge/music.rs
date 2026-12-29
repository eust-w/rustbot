//! Generated from `bot/knowledge/music.py` by tools/py2rs.py.
//!
//! The instrument in the corner: its strings, its upkeep and the practice on it.
//!
//! The picks (what to listen to, what to play next) are `entertainment.py`, and the first
//! steps into a new hobby are its activity table. What was missing was the instrument itself
//! and the work of keeping it playable: a string that broke, a guitar that needs cleaning, the
//! neighbours hearing you, sore fingertips, a barre that will not ring, reading the dots. Those
//! lines were a shrug or, worse, a neighbour's card - "my guitar string broke" was told "Ugh,
//! that's a lot to carry" and "how do i restring a guitar" was sold a beginner's acoustic.
//!
//! Each row keys on the instrument and the thing being asked about it, so one answer covers
//! every guitar, ukulele and violin people type, and a line that only names an instrument
//! ("i want to learn guitar") stays with the learning rows it already had.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 225;
const K: u32 = 39206;

/// Where this module keeps its names.
pub mod n {
    pub const G_entry: u32 = 19345;
    pub const G_ANSWERS: u32 = 19346;
    pub const G_STRINGS: u32 = 19347;
    pub const G_KIT: u32 = 19348;
    pub const G_PLAYING: u32 = 19349;
    pub const G_OVERHEARD: u32 = 19350;
    pub const G_MINE_HEARD: u32 = 19351;
    pub const G_BROKEN: u32 = 19352;
    pub const G_NEW_STRINGS: u32 = 19353;
    pub const G_CLEANING: u32 = 19354;
    pub const G_QUIET: u32 = 19355;
    pub const G_FINGERS: u32 = 19356;
    pub const G__not_an_infection: u32 = 19357;
    pub const G__a_musical_line: u32 = 19358;
    pub const G__MUSIC_AROUND_STAFF: u32 = 19359;
    pub const G__MUSIC_PHRASES: u32 = 19360;
    pub const G__STAFF_MEANS_PEOPLE: u32 = 19361;
    pub const G__STAFF_TAILS: u32 = 19362;
    pub const G__staff_is_the_five_lines: u32 = 19363;
    pub const G_ENTRIES: u32 = 19364;
}


/// True unless the fingertip is red, hot, swollen or weeping: that is a whitlow's question.
pub fn _not_an_infection(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_word = V::Undef;
    v_text = if rt::isa(&rt::get(&v_understood, rt::k(K + 0 /* norm */))?, &[B::str]) { { let o1 = rt::get(&v_understood, rt::k(K + 0 /* norm */))?; if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } } } else { rt::k(K + 1 /*  */).clone() };
    v_text = { let o3 = v_text.clone(); if rt::truthy(&o3) { o3 } else { { let o2 = rt::get(&v_understood, rt::k(K + 2 /* clean */))?; if rt::truthy(&o2) { o2 } else { rt::k(K + 1 /*  */).clone() } } } };
    'l5: for x4 in rt::iter(rt::k(K + 3))? {
        v_word = x4;
        if rt::contains(&v_text, &v_word)? {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool(true));
}
static SIG__not_an_infection: rt::Sig = rt::Sig { name: "_not_an_infection", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line is about making music, so a neighbour noise row cannot take a dog.
pub fn _a_musical_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_word = V::Undef;
    v_text = if rt::isa(&rt::get(&v_understood, rt::k(K + 0 /* norm */))?, &[B::str]) { { let o6 = rt::get(&v_understood, rt::k(K + 0 /* norm */))?; if rt::truthy(&o6) { o6 } else { rt::k(K + 1 /*  */).clone() } } } else { rt::k(K + 1 /*  */).clone() };
    v_text = rt::add(&rt::add(&{ let o7 = v_text.clone(); if rt::truthy(&o7) { o7 } else { rt::k(K + 1 /*  */).clone() } }, rt::k(K + 4 /*   */))?, &{ let o8 = rt::get(&v_understood, rt::k(K + 2 /* clean */))?; if rt::truthy(&o8) { o8 } else { rt::k(K + 1 /*  */).clone() } })?;
    'l10: for x9 in rt::iter(rt::k(K + 5))? {
        v_word = x9;
        if (rt::contains(&rt::split(&v_text)?, &v_word)? || rt::contains(&rt::add(&rt::add(rt::k(K + 4 /*   */), &v_text)?, rt::k(K + 4 /*   */))?, &rt::add(&rt::add(rt::k(K + 4 /*   */), &v_word)?, rt::k(K + 4 /*   */))?)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_musical_line: rt::Sig = rt::Sig { name: "_a_musical_line", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Whether "staff" in this line is the music, rather than the people who work somewhere.
pub fn _staff_is_the_five_lines(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_clean = V::Undef;
    let mut v_words = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(true));
    }
    v_clean = rt::lower(&rt::str(&{ let o12 = rt::get(&v_understood, rt::k(K + 2 /* clean */))?; if rt::truthy(&o12) { o12 } else { { let o11 = rt::get(&v_understood, rt::k(K + 6 /* text */))?; if rt::truthy(&o11) { o11 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    v_words = rt::b(B::set, &[rt::split(&rt::method(&v_clean, "replace", &[rt::k(K + 7 /* ' */).clone(), rt::k(K + 1 /*  */).clone()], &[])?)?], &[])?;
    if !{ let mut r13 = false;
    'g13: for x14 in rt::iter(&v_words)? {
    let v_word = x14;
    if (rt::truthy(&rt::method(&v_word, "startswith", &[rt::k(K + 8 /* staff */).clone()], &[])?) && rt::contains(&rt::g(n::G__STAFF_TAILS), &rt::slice(&v_word, &V::Int(5), &V::None, &V::None)?)?) { r13 = true; break 'g13; }
    }
r13 } {
        return Ok(V::Bool(true));
    }
    if { let mut r15 = false;
    'g15: for x16 in rt::iter(&rt::g(n::G__MUSIC_PHRASES))? {
    let v_phrase = x16;
    if rt::contains(&v_clean, &v_phrase)? { r15 = true; break 'g15; }
    }
r15 } {
        return Ok(V::Bool(true));
    }
    if { let mut r17 = false;
    'g17: for x18 in rt::iter(&rt::g(n::G__STAFF_MEANS_PEOPLE))? {
    let v_phrase = x18;
    if rt::contains(&v_clean, &v_phrase)? { r17 = true; break 'g17; }
    }
r17 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::meets(&v_words, &rt::g(n::G__MUSIC_AROUND_STAFF))?));
}
static SIG__staff_is_the_five_lines: rt::Sig = rt::Sig { name: "_staff_is_the_five_lines", params: &["understood"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 9).clone());
    rt::gset(n::G_STRINGS, rt::k(K + 10).clone());
    rt::gset(n::G_KIT, rt::add(&rt::g_checked(n::G_STRINGS, "STRINGS")?, rt::k(K + 11))?);
    rt::gset(n::G_PLAYING, rt::k(K + 12).clone());
    rt::gset(n::G_OVERHEARD, rt::k(K + 13).clone());
    rt::gset(n::G_MINE_HEARD, rt::k(K + 14).clone());
    rt::gset(n::G_BROKEN, rt::k(K + 15).clone());
    rt::gset(n::G_NEW_STRINGS, rt::k(K + 16).clone());
    rt::gset(n::G_CLEANING, rt::k(K + 17).clone());
    rt::gset(n::G_QUIET, rt::k(K + 18).clone());
    rt::gset(n::G_FINGERS, rt::k(K + 19).clone());
    rt::gset(n::G__not_an_infection, rt::def(&SIG__not_an_infection, vec![], self::_not_an_infection));
    rt::gset(n::G__a_musical_line, rt::def(&SIG__a_musical_line, vec![], self::_a_musical_line));
    rt::gset(n::G__MUSIC_AROUND_STAFF, rt::b(B::frozenset, &[rt::k(K + 20).clone()], &[])?);
    rt::gset(n::G__MUSIC_PHRASES, rt::k(K + 21).clone());
    rt::gset(n::G__STAFF_MEANS_PEOPLE, rt::k(K + 22).clone());
    rt::gset(n::G__STAFF_TAILS, rt::b(B::frozenset, &[rt::k(K + 23).clone()], &[])?);
    rt::gset(n::G__staff_is_the_five_lines, rt::def(&SIG__staff_is_the_five_lines, vec![], self::_staff_is_the_five_lines));
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 24 /* instrument-string-broke */).clone(), V::tuple(vec![rt::g_checked(n::G_STRINGS, "STRINGS")?, rt::g_checked(n::G_BROKEN, "BROKEN")?]), rt::k(K + 25).clone(), rt::k(K + 26).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 27 /* instrument-string-change */).clone(), V::tuple(vec![rt::add(&rt::g_checked(n::G_STRINGS, "STRINGS")?, rt::k(K + 28))?, rt::g_checked(n::G_NEW_STRINGS, "NEW_STRINGS")?]), rt::k(K + 29).clone(), rt::k(K + 30).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 31 /* instrument-clean */).clone(), V::tuple(vec![rt::g_checked(n::G_KIT, "KIT")?, rt::g_checked(n::G_CLEANING, "CLEANING")?]), rt::k(K + 32).clone(), rt::k(K + 33).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 34 /* instrument-play-quietly */).clone(), V::tuple(vec![rt::add(&rt::g_checked(n::G_KIT, "KIT")?, rt::k(K + 35))?, rt::g_checked(n::G_QUIET, "QUIET")?]), rt::k(K + 36).clone(), rt::k(K + 37).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 38 /* instrument-overheard */).clone(), V::tuple(vec![rt::g_checked(n::G_OVERHEARD, "OVERHEARD")?, rt::g_checked(n::G_MINE_HEARD, "MINE_HEARD")?]), rt::k(K + 39).clone(), rt::k(K + 40).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_musical_line), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 41 /* instrument-sore-fingers */).clone(), V::tuple(vec![rt::g_checked(n::G_PLAYING, "PLAYING")?, rt::g_checked(n::G_FINGERS, "FINGERS")?]), rt::k(K + 42).clone(), rt::k(K + 43).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_an_infection), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 44 /* instrument-amp-noise */).clone(), rt::k(K + 45).clone(), rt::k(K + 46).clone(), rt::k(K + 47).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 48 /* instrument-pick */).clone(), rt::k(K + 49).clone(), rt::k(K + 50).clone(), rt::k(K + 51).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 52 /* instrument-get-faster */).clone(), V::tuple(vec![rt::g_checked(n::G_PLAYING, "PLAYING")?, rt::k(K + 53).clone()]), rt::k(K + 54).clone(), rt::k(K + 55).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 56 /* instrument-barre-chords */).clone(), rt::k(K + 57).clone(), rt::k(K + 58).clone(), rt::k(K + 59).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 60 /* instrument-first-chords */).clone(), rt::k(K + 61).clone(), rt::k(K + 62).clone(), rt::k(K + 63).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 64 /* sing-better */).clone(), rt::k(K + 65).clone(), rt::k(K + 66).clone(), rt::k(K + 67).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 68 /* read-sheet-music */).clone(), rt::k(K + 69).clone(), rt::k(K + 70).clone(), rt::k(K + 71).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__staff_is_the_five_lines), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 72 /* piano-keys-layout */).clone(), rt::k(K + 73).clone(), rt::k(K + 74).clone(), rt::k(K + 75).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 76 /* first-keyboard */).clone(), rt::k(K + 77).clone(), rt::k(K + 78).clone(), rt::k(K + 79).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
