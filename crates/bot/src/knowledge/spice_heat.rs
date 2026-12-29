//! Generated from `bot/knowledge/spice_heat.py` by tools/py2rs.py.
//!
//! How hot a named spice is: one table, one row for each line of it.
//!
//! "Is paprika spicy", "how hot is cumin" and "is cinnamon hot" all reached a search hedge, and
//! "how hot is a paprika" reached the weather card because the only "hot" the bot knew about was
//! the outdoors. Heat is a fact about a named spice, not a judgement, so it lives here as a table:
//! the names people write on a jar, the band the spice sits in, and the one thing worth knowing
//! about using it. Adding a spice is adding a line.
//!
//! Every row is keyed on the names plus the words that ask the question, so "is cayenne spicy",
//! "how hot is cayenne", "how strong is cayenne" and "does cayenne make it hot" reach the same
//! verdict without the wording mattering. The ranges are the ordinary published Scoville bands and
//! they are said as ranges, because the same spice varies from jar to jar.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 266;
const K: u32 = 47171;

/// Where this module keeps its names.
pub mod n {
    pub const G_entry: u32 = 21381;
    pub const G_ANSWERS: u32 = 21382;
    pub const G_HOT: u32 = 21383;
    pub const G_NOT_A_SPICE_LINE: u32 = 21384;
    pub const G_HEAT: u32 = 21385;
    pub const G_EXTRA: u32 = 21386;
    pub const G__rows: u32 = 21387;
    pub const G_ENTRIES: u32 = 21388;
}


/// One row per spice: the names it is written as, and the verdict, in the same shape.
pub fn _rows(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_built = V::Undef;
    let mut v_number = V::Undef;
    let mut v_names = V::Undef;
    let mut v_reply = V::Undef;
    v_built = V::list(vec![]);
    'l2: for x1 in rt::iter(&rt::b(B::enumerate, &[rt::g(n::G_HEAT)], &[])?)? {
        let w3 = x1;
        let u3 = rt::unpack(&w3, 2)?;
        v_number = u3[0].clone();
        let w4 = u3[1].clone();
        let u4 = rt::unpack(&w4, 2)?;
        v_names = u4[0].clone();
        v_reply = u4[1].clone();
        let _ = rt::method(&v_built, "append", &[crate::knowledge::lookup::entry(&[rt::add(rt::k(K + 0 /* spice-heat- */), &rt::method(&rt::method(&rt::index(&v_names, &V::Int(0))?, "replace", &[rt::k(K + 1 /*   */).clone(), rt::k(K + 2 /* - */).clone()], &[])?, "replace", &[rt::k(K + 3 /* ' */).clone(), rt::k(K + 4 /*  */).clone()], &[])?)?, V::tuple(vec![v_names.clone(), rt::g(n::G_HOT)]), v_reply.clone(), rt::add(&rt::g(n::G_NOT_A_SPICE_LINE), rt::k(K + 5))?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    }
    return Ok(rt::b(B::tuple, &[v_built.clone()], &[])?);
}
static SIG__rows: rt::Sig = rt::Sig { name: "_rows", params: &[], positional: 0, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 6).clone());
    rt::gset(n::G_HOT, rt::k(K + 7).clone());
    rt::gset(n::G_NOT_A_SPICE_LINE, rt::k(K + 8).clone());
    rt::gset(n::G_HEAT, rt::k(K + 9).clone());
    rt::gset(n::G_EXTRA, V::tuple(vec![crate::knowledge::lookup::entry(&[rt::k(K + 10 /* spice-hottest-chilli */).clone(), rt::k(K + 11).clone(), rt::k(K + 12).clone(), rt::g_checked(n::G_NOT_A_SPICE_LINE, "NOT_A_SPICE_LINE")?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 13 /* spice-mildest-chilli */).clone(), rt::k(K + 14).clone(), rt::k(K + 15).clone(), rt::g_checked(n::G_NOT_A_SPICE_LINE, "NOT_A_SPICE_LINE")?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    rt::gset(n::G__rows, rt::def(&SIG__rows, vec![], self::_rows));
    rt::gset(n::G_ENTRIES, rt::add(&self::_rows(&[])?, &rt::g_checked(n::G_EXTRA, "EXTRA")?)?);
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
