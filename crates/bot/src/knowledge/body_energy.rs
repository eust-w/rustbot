//! Generated from `bot/knowledge/body_energy.py` by tools/py2rs.py.
//!
//! The energy a person has, which is not the energy they buy.
//!
//! The answers lane owns this domain. Everything here is data: the row is keyed by meaning (the
//! dip after lunch, and the tiredness that comes with it) and phrased the way a sensible friend
//! would answer.
//!
//! Why the row is here rather than in `sleep` or `home`: the tariff answer (`cheapest-hours`) keys
//! the word `energy` beside the hours of the day, because on a two-rate tariff the night is
//! cheaper and people ask when to run a machine. So "how do i keep my energy up in the afternoon"
//! and "i have no energy in the afternoons" were answered with Economy 7 and a tumble dryer - the
//! single most confident wrong answer in the knowledge base. `sleep` has `afternoon-slump` and it
//! says the right thing, but no line carrying the word `energy` could reach it while the tariff
//! row scored on the same afternoon.
//!
//! So this row takes the body's energy as its own subject, and the guard keeps the tariff, the
//! bill, the meter and the appliances out of it.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 136;
const K: u32 = 11307;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 11350;
    pub const G_entry: u32 = 11351;
    pub const G_ANSWERS: u32 = 11352;
    pub const G__A_BODYS_ENERGY: u32 = 11353;
    pub const G__IN_THE_DAY: u32 = 11354;
    pub const G__THE_HOUSE: u32 = 11355;
    pub const G__the_energy_is_the_bodys: u32 = 11356;
    pub const G_ENTRIES: u32 = 11357;
}


/// Whether the energy in the line is the person's, not the house's.
///
/// True means this row may answer. A line about a tariff, a bill, a meter, an appliance or a
/// cheaper hour stands down here and keeps the answer it had, and so does a line about charging
/// a car or a phone.
pub fn _the_energy_is_the_bodys(a: &[V]) -> R {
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
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__THE_HOUSE), "search", &[v_text.clone()], &[])?)));
}
static SIG__the_energy_is_the_bodys: rt::Sig = rt::Sig { name: "_the_energy_is_the_bodys", params: &["understood"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 6).clone());
    rt::gset(n::G__A_BODYS_ENERGY, rt::k(K + 7).clone());
    rt::gset(n::G__IN_THE_DAY, rt::k(K + 8).clone());
    rt::gset(n::G__THE_HOUSE, rt::pattern(rt::k(K + 9), &V::Int(2))?);
    rt::gset(n::G__the_energy_is_the_bodys, rt::def(&SIG__the_energy_is_the_bodys, vec![], self::_the_energy_is_the_bodys));
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 10 /* the-afternoon-dip */).clone(), V::tuple(vec![rt::g_checked(n::G__A_BODYS_ENERGY, "_A_BODYS_ENERGY")?, rt::g_checked(n::G__IN_THE_DAY, "_IN_THE_DAY")?]), rt::k(K + 11).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_energy_is_the_bodys), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
