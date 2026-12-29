//! Generated from `bot/knowledge/water_out.py` by tools/py2rs.py.
//!
//! Getting the water out of a bath, a hose, a freezer, a loft tank, a waterbed or a fish tank.
//!
//! The answers lane owns this domain. All six are one question - how do I get a lot of water out
//! of a thing - and the thing is what decides how they are emptied, so this file holds the table
//! and the one row that reads it, the thing out of the line, rather than four rows opening with
//! the same sentence.
//!
//! Why a file of its own: the rows for the house live in `home.py` and its tail `home_craft.py`,
//! and that tail is at 879 KB of the publisher's 1 MiB ceiling, so a new block of rows and its
//! table goes beside them, the way `bake_faults.py` sits beside `cooking.py`. Nothing else needs
//! to change: a domain is a file with ENTRIES.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 281;
const K: u32 = 52999;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 22808;
    pub const G_entry: u32 = 22809;
    pub const G_ANSWERS: u32 = 22810;
    pub const G_WATER_OUT_OF: u32 = 22811;
    pub const G_WATER_OUT_ASK: u32 = 22812;
    pub const G__water_out_of_a_thing: u32 = 22813;
    pub const G_ENTRIES: u32 = 22814;
}


/// The way out of the thing the line names, or the general way when it names none.
///
/// The table is in the order the things are told apart: a caravan has a water tank in it, so
/// the caravan comes before the tank, and "how do i empty a caravan water tank" gets the
/// caravan's drain plug and taps rather than the loft tank's float valve.
pub fn _water_out_of_a_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_words = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_word = V::Undef;
    v_line = rt::lower(&{ let o2 = rt::get(&v_reading, rt::k(K + 2 /* clean */))?; if rt::truthy(&o2) { o2 } else { { let o1 = rt::get(&v_reading, rt::k(K + 1 /* text */))?; if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } } } })?;
    if !rt::truthy(&v_line) {
        v_line = rt::lower(&rt::join(rt::k(K + 3 /*   */), { let mut l3: Vec<V> = Vec::new();
        for x4 in rt::iter(&{ let o5 = rt::get(&v_reading, rt::k(K + 5 /* words */))?; if rt::truthy(&o5) { o5 } else { rt::k(K + 4).clone() } })? {
        let v_one = x4;
        l3.push(rt::str(&v_one));
        }
l3 })?)?;
    }
    'l7: for x6 in rt::iter(&rt::g(n::G_WATER_OUT_OF))? {
        let w8 = x6;
        let u8 = rt::unpack(&w8, 2)?;
        v_words = u8[0].clone();
        v_reply = u8[1].clone();
        'l10: for x9 in rt::iter(&v_words)? {
            v_word = x9;
            if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 6 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 6 /* \\b */))?, v_line.clone()], &[])?) {
                return Ok(v_reply.clone());
            }
        }
    }
    return Ok(rt::k(K + 7).clone());
}
static SIG__water_out_of_a_thing: rt::Sig = rt::Sig { name: "_water_out_of_a_thing", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 8).clone());
    rt::gset(n::G_WATER_OUT_OF, rt::k(K + 9).clone());
    rt::gset(n::G_WATER_OUT_ASK, rt::k(K + 10).clone());
    rt::gset(n::G__water_out_of_a_thing, rt::def(&SIG__water_out_of_a_thing, vec![], self::_water_out_of_a_thing));
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 11 /* water-out-of-a-thing */).clone(), V::tuple(vec![rt::k(K + 12).clone(), rt::g_checked(n::G_WATER_OUT_ASK, "WATER_OUT_ASK")?]), rt::g(n::G__water_out_of_a_thing), rt::k(K + 13).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
