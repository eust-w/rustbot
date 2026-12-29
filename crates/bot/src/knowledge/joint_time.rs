//! Generated from `bot/knowledge/joint_time.py` by tools/py2rs.py.
//!
//! A joint asked about by its weight: the roast timetable, not the diet card.
//!
//! `bot/knowledge/cooking.py`'s `roast-joint` row wants the joint named, either as a cut ("joint of
//! beef", "leg of lamb") or as the pair ("roast joint"). "How long does a 2 kilo joint take" names
//! neither: it has a weight, the word "joint" and a time. So it matched no cooking row at all, and
//! fell to the diet advice, whose key carries a weight word and the word "how".
//!
//! The row here is that one shape - the bare "joint" with a weight - and nothing else. A line that
//! names its meat ("how long do i cook a joint of beef for") still goes to `roast-joint`, and the
//! avoid list keeps a knee out of it, because an aching joint is a body before it is a dinner.
//!
//! The timetable itself is not copied: `_roast_joint` is asked for the answer it would give a named
//! joint, so the two rows cannot drift apart. This is its own module rather than an edit to
//! cooking.py because cooking.py is at the 1 MB file wall.
//!
//! The answers lane owns this file; pass a line you do not answer rather than guessing.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 201;
const K: u32 = 33182;

/// Where this module keeps its names.
pub mod n {
    pub const G_JOINT_BEEF: u32 = 17243;
    pub const G_JOINT_PORK: u32 = 17244;
    pub const G__roast_joint: u32 = 17245;
    pub const G_entry: u32 = 17246;
    pub const G_ANSWERS: u32 = 17247;
    pub const G__BOTH: u32 = 17248;
    pub const G__PORK_IN_SHORT: u32 = 17249;
    pub const G__SLOW_COOKER: u32 = 17250;
    pub const G__WEIGHTS: u32 = 17251;
    pub const G__MEATS: u32 = 17252;
    pub const G__NUMBERS: u32 = 17253;
    pub const G__BY_WEIGHT: u32 = 17254;
    pub const G__joint_by_weight: u32 = 17255;
    pub const G__SLOW_WORDS: u32 = 17256;
    pub const G__not_a_gammon_in_the_oven: u32 = 17257;
    pub const G__joint_time: u32 = 17258;
    pub const G_ENTRIES: u32 = 17259;
}


/// The timetables come from cooking.py, so the two rows cannot drift apart.
pub fn _joint_by_weight(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = crate::knowledge::cooking::_roast_joint(&[v_memory.clone(), v_understood.clone()])?;
    if rt::eq(&v_said, &rt::g(n::G__BOTH)) {
        return Ok(rt::add(&rt::add(&rt::g(n::G_JOINT_BEEF), rt::k(K + 0 /*   */))?, &rt::g(n::G__PORK_IN_SHORT))?);
    }
    return Ok(v_said.clone());
}
static SIG__joint_by_weight: rt::Sig = rt::Sig { name: "_joint_by_weight", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _not_a_gammon_in_the_oven(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::join(rt::k(K + 0 /*   */), { let mut l1: Vec<V> = Vec::new();
    for x2 in rt::iter(&{ let o3 = rt::get(&v_understood, rt::k(K + 1 /* words */))?; if rt::truthy(&o3) { o3 } else { V::list(vec![]) } })? {
    let v_w = x2;
    l1.push(rt::str(&v_w));
    }
l1 })?;
    if !rt::contains(&v_words, rt::k(K + 2 /* gammon */))? {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r4 = false;
    'g4: for x5 in rt::iter(&rt::g(n::G__SLOW_WORDS))? {
    let v_phrase = x5;
    if rt::contains(&v_words, &v_phrase)? { r4 = true; break 'g4; }
    }
r4 }));
}
static SIG__not_a_gammon_in_the_oven: rt::Sig = rt::Sig { name: "_not_a_gammon_in_the_oven", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// One row for every joint time question: the slow cooker has its own hours, the oven its own.
pub fn _joint_time(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    v_words = rt::join(rt::k(K + 0 /*   */), { let mut l6: Vec<V> = Vec::new();
    for x7 in rt::iter(&{ let o8 = rt::get(&v_understood, rt::k(K + 1 /* words */))?; if rt::truthy(&o8) { o8 } else { V::list(vec![]) } })? {
    let v_w = x7;
    l6.push(rt::str(&v_w));
    }
l6 })?;
    if { let mut r9 = false;
    'g9: for x10 in rt::iter(&rt::g(n::G__SLOW_WORDS))? {
    let v_phrase = x10;
    if rt::contains(&v_words, &v_phrase)? { r9 = true; break 'g9; }
    }
r9 } {
        return Ok(rt::g(n::G__SLOW_COOKER));
    }
    return Ok(self::_joint_by_weight(&[v_memory.clone(), v_understood.clone()])?);
}
static SIG__joint_time: rt::Sig = rt::Sig { name: "_joint_time", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_JOINT_BEEF, rt::import_from(crate::knowledge::cooking::ID, "JOINT_BEEF")?);
    rt::gset(n::G_JOINT_PORK, rt::import_from(crate::knowledge::cooking::ID, "JOINT_PORK")?);
    rt::gset(n::G__roast_joint, rt::import_from(crate::knowledge::cooking::ID, "_roast_joint")?);
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 3).clone());
    rt::gset(n::G__BOTH, rt::add(&rt::add(&rt::g_checked(n::G_JOINT_BEEF, "JOINT_BEEF")?, rt::k(K + 0 /*   */))?, &rt::g_checked(n::G_JOINT_PORK, "JOINT_PORK")?)?);
    rt::gset(n::G__PORK_IN_SHORT, rt::k(K + 4).clone());
    rt::gset(n::G__SLOW_COOKER, rt::k(K + 5).clone());
    rt::gset(n::G__WEIGHTS, rt::k(K + 6).clone());
    rt::gset(n::G__MEATS, rt::k(K + 7).clone());
    rt::gset(n::G__NUMBERS, rt::k(K + 8).clone());
    rt::gset(n::G__BY_WEIGHT, rt::add(&V::tuple({ let mut l11: Vec<V> = Vec::new();
    for x12 in rt::iter(&rt::g_checked(n::G__WEIGHTS, "_WEIGHTS")?)? {
    let v_weight = x12;
    for x13 in rt::iter(&rt::g_checked(n::G__MEATS, "_MEATS")?)? {
    let v_meat = x13;
    l11.push(rt::add(&rt::add(&v_weight, rt::k(K + 9 /*  of  */))?, &v_meat)?);
    }
    }
l11 }), &V::tuple({ let mut l14: Vec<V> = Vec::new();
    for x15 in rt::iter(&rt::g_checked(n::G__NUMBERS, "_NUMBERS")?)? {
    let v_number = x15;
    for x16 in rt::iter(rt::k(K + 10))? {
    let v_unit = x16;
    for x17 in rt::iter(&rt::g_checked(n::G__MEATS, "_MEATS")?)? {
    let v_meat = x17;
    l14.push(rt::add(&rt::add(&rt::add(&v_number, &v_unit)?, rt::k(K + 9 /*  of  */))?, &v_meat)?);
    }
    }
    }
l14 }))?);
    rt::gset(n::G__joint_by_weight, rt::def(&SIG__joint_by_weight, vec![], self::_joint_by_weight));
    rt::gset(n::G__SLOW_WORDS, rt::k(K + 11).clone());
    rt::gset(n::G__not_a_gammon_in_the_oven, rt::def(&SIG__not_a_gammon_in_the_oven, vec![], self::_not_a_gammon_in_the_oven));
    rt::gset(n::G__joint_time, rt::def(&SIG__joint_time, vec![], self::_joint_time));
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 12 /* joint-time */).clone(), V::tuple(vec![rt::add(rt::k(K + 13), &rt::g_checked(n::G__BY_WEIGHT, "_BY_WEIGHT")?)?, rt::k(K + 14).clone()]), rt::g(n::G__joint_time), rt::k(K + 15).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_a_gammon_in_the_oven), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
