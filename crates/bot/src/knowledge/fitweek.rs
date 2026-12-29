//! Generated from `bot/knowledge/fitweek.py` by tools/py2rs.py.
//!
//! Fitness: the shape of an exercise week, in a module of its own.
//!
//! Five everyday exercise questions that had no owner on the current main, or got a health-triage
//! pointer: the cool-down, coming back after years off, the kit worth buying for a home gym, the
//! running load that causes repeated injuries, and training on an empty stomach. Each reply leads
//! with the number or the one thing to buy, because that is what the person asked for.
//!
//! The five rows live here rather than in `fitness.py` and `sport.py` because those two files are
//! edited by other lanes several times an hour; nothing about the rows is specific to this file.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 180;
const K: u32 = 25862;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 15580;
    pub const G_entry: u32 = 15581;
    pub const G_SMALL_APPLIANCES: u32 = 15582;
    pub const G_WHITE_GOODS: u32 = 15583;
    pub const G_MACHINE_WORDS: u32 = 15584;
    pub const G_ANSWERS: u32 = 15585;
    pub const G_ENTRIES: u32 = 15586;
    pub const G__ALREADY_HURT: u32 = 15587;
    pub const G__the_hurt_already_happened: u32 = 15588;
}


/// True when the line says the injury has already happened, not how to avoid one.
pub fn _the_hurt_already_happened(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_reading = V::Undef;
    let mut v_line = V::Undef;
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_line = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o3 = rt::get(&v_reading, rt::k(K + 3 /* clean */))?; if rt::truthy(&o3) { o3 } else { { let o2 = rt::get(&v_reading, rt::k(K + 2 /* text */))?; if rt::truthy(&o2) { o2 } else { rt::k(K + 1 /*  */).clone() } } } }))?)?], &[])?;
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__ALREADY_HURT), "search", &[v_line.clone()], &[])?)));
}
static SIG__the_hurt_already_happened: rt::Sig = rt::Sig { name: "_the_hurt_already_happened", params: &["understood"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_SMALL_APPLIANCES, rt::import_from(crate::knowledge::home::ID, "SMALL_APPLIANCES")?);
    rt::gset(n::G_WHITE_GOODS, rt::import_from(crate::knowledge::home::ID, "WHITE_GOODS")?);
    rt::gset(n::G_MACHINE_WORDS, rt::b(B::tuple, &[rt::b(B::dict_fromkeys, &[rt::add(&V::list({ let mut l4: Vec<V> = Vec::new();
    for x5 in rt::iter(&rt::add(&rt::g_checked(n::G_WHITE_GOODS, "WHITE_GOODS")?, &rt::g_checked(n::G_SMALL_APPLIANCES, "SMALL_APPLIANCES")?)?)? {
    let v_pair = x5;
    for x6 in rt::iter(&v_pair)? {
    let v_word = x6;
    l4.push(v_word.clone());
    }
    }
l4 }), &rt::k(K + 4).clone())?], &[])?], &[])?);
    rt::gset(n::G_ANSWERS, rt::k(K + 5).clone());
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 6 /* cool-down */).clone(), rt::k(K + 7).clone(), rt::k(K + 8).clone(), V::tuple({ let mut i7: Vec<V> = Vec::new();
i7.push(rt::k(K + 9 /* hamstring */).clone());
i7.push(rt::k(K + 10 /* calf */).clone());
i7.push(rt::k(K + 11 /* cramp */).clone());
i7.push(rt::k(K + 12 /* how do i stretch */).clone());
i7.push(rt::k(K + 13 /* stretches for */).clone());
i7.push(rt::k(K + 14 /* before or after */).clone());
i7.push(rt::k(K + 15 /* warm up */).clone());
i7.push(rt::k(K + 16 /* aching */).clone());
i7.push(rt::k(K + 17 /* ache */).clone());
i7.push(rt::k(K + 18 /* sore */).clone());
i7.push(rt::k(K + 19 /* doms */).clone());
i7.push(rt::k(K + 20 /* stiff */).clone());
i7.push(rt::k(K + 21 /* room */).clone());
i7.push(rt::k(K + 22 /* bedroom */).clone());
i7.push(rt::k(K + 23 /* house */).clone());
i7.push(rt::k(K + 24 /* flat */).clone());
i7.push(rt::k(K + 25 /* summer */).clone());
i7.push(rt::k(K + 26 /* weather */).clone());
i7.push(rt::k(K + 27 /* dog */).clone());
i7.push(rt::k(K + 28 /* baby */).clone());
i7.push(rt::k(K + 29 /* car */).clone());
i7.push(rt::k(K + 30 /* drink */).clone());
i7.push(rt::k(K + 31 /* fever */).clone());
i7.push(rt::k(K + 32 /* temperature */).clone());
i7.push(rt::k(K + 33 /* bath */).clone());
i7.push(rt::k(K + 34 /* shower */).clone());
i7.push(rt::g_checked(n::G_MACHINE_WORDS, "MACHINE_WORDS")?);
i7.push(rt::k(K + 35 /* eat */).clone());
i7.push(rt::k(K + 36 /* eating */).clone());
i7.push(rt::k(K + 37 /* ate */).clone());
i7.push(rt::k(K + 38 /* food */).clone());
i7.push(rt::k(K + 39 /* protein */).clone());
i7.push(rt::k(K + 40 /* carb */).clone());
i7.push(rt::k(K + 41 /* carbs */).clone());
i7.push(rt::k(K + 42 /* snack */).clone());
i7.push(rt::k(K + 43 /* snacks */).clone());
i7.push(rt::k(K + 44 /* meal */).clone());
i7.push(rt::k(K + 45 /* breakfast */).clone());
i7.push(rt::k(K + 46 /* lunch */).clone());
i7.push(rt::k(K + 47 /* dinner */).clone());
i7.push(rt::k(K + 48 /* shake */).clone());
i7.push(rt::k(K + 49 /* calories */).clone());
i7.push(rt::k(K + 50 /* curry */).clone());
i7.push(rt::k(K + 51 /* chilli */).clone());
i7.push(rt::k(K + 52 /* chili */).clone());
i7.push(rt::k(K + 53 /* stew */).clone());
i7.push(rt::k(K + 54 /* sauce */).clone());
i7.push(rt::k(K + 55 /* soup */).clone());
i7.push(rt::k(K + 56 /* rice */).clone());
i7.push(rt::k(K + 57 /* pasta */).clone());
i7.push(rt::k(K + 58 /* casserole */).clone()); i7 }), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 59 /* back-to-exercise */).clone(), rt::k(K + 60).clone(), rt::k(K + 61).clone(), rt::k(K + 62).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 63 /* every-day-exercise */).clone(), rt::k(K + 64).clone(), rt::k(K + 65).clone(), rt::k(K + 66).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 67 /* home-gym-kit */).clone(), rt::k(K + 68).clone(), rt::k(K + 69).clone(), rt::k(K + 70).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 71 /* running-load */).clone(), rt::k(K + 72).clone(), rt::k(K + 73).clone(), rt::k(K + 74).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 75 /* fasted-exercise */).clone(), rt::k(K + 76).clone(), rt::k(K + 77).clone(), rt::k(K + 78).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 79 /* training-injuries */).clone(), rt::k(K + 80).clone(), rt::k(K + 81).clone(), rt::k(K + 82).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["u"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_u = a[0].clone();
    Ok(V::Bool(!rt::truthy(&self::_the_hurt_already_happened(&[v_u.clone()])?)))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    rt::gset(n::G__ALREADY_HURT, rt::pattern(rt::k(K + 83), &V::Int(0))?);
    rt::gset(n::G__the_hurt_already_happened, rt::def(&SIG__the_hurt_already_happened, vec![], self::_the_hurt_already_happened));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
