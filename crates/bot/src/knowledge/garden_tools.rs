//! Generated from `bot/knowledge/garden_tools.py` by tools/py2rs.py.
//!
//! The garden machines that are not a mower: a hedge trimmer, a strimmer, a leaf blower, a
//! chainsaw.
//!
//! "can i keep a hedge trimmer in a shed" and "how do i use a hedge trimmer" were answered with the
//! beard-trimming card - "trim it dry, on a guard a couple of steps longer than the length you
//! want... take the neckline just above the Adam's apple" - because "trimmer" is in that row's key
//! and a garden machine is not a face. "how do i store my strimmer" and "how do i use a strimmer"
//! were the mower's air filter, "how do i sharpen my hedge trimmer" was the razor blade, and
//! "what is a strimmer", "do i need a leaf blower" and "how do i change the line on a strimmer"
//! were punts.
//!
//! These machines share a mower's problems - a small engine, a cutting edge, a winter in a shed -
//! but not its answers, so they are their own domain with the machine named and the answer picked
//! from what the line asks: what it is, how it cuts, how it is looked after, how it is put away,
//! why it will not start, and which one to buy. The mower keeps its own rows in home.py, and the
//! hedge itself - how often to cut it, when, and what to plant - stays with garden.py.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 187;
const K: u32 = 27564;

/// Where this module keeps its names.
pub mod n {
    pub const G_entry: u32 = 16007;
    pub const G_ENTRIES: u32 = 16008;
    pub const G__GARDEN_MACHINES: u32 = 16009;
    pub const G__STORE_IT: u32 = 16010;
    pub const G__CARE_IT: u32 = 16011;
    pub const G__USE_IT: u32 = 16012;
    pub const G__FUEL_IT: u32 = 16013;
    pub const G__START_IT: u32 = 16014;
    pub const G__NOT_CUTTING: u32 = 16015;
    pub const G__WET_IT: u32 = 16016;
    pub const G__LINE_IT: u32 = 16017;
    pub const G__CHAIN_OFF: u32 = 16018;
    pub const G__NOT_FEEDING: u32 = 16019;
    pub const G__CUTS_PLANTS: u32 = 16020;
    pub const G__FAULT_IT: u32 = 16021;
    pub const G__DEFINITION_IT: u32 = 16022;
    pub const G__the_guard_question: u32 = 16023;
    pub const G__garden_machine: u32 = 16024;
    pub const G__MOWER_PUT_AWAY: u32 = 16025;
}


/// True for the safety question: what to wear, and how not to cut yourself.
pub fn _the_guard_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_line = a[1].clone();
    if rt::meets(&v_words, &rt::set(vec![rt::k(K + 0 /* safety */).clone(), rt::k(K + 1 /* protective */).clone(), rt::k(K + 2 /* goggles */).clone(), rt::k(K + 3 /* glasses */).clone(), rt::k(K + 4 /* visor */).clone(), rt::k(K + 5 /* chaps */).clone(), rt::k(K + 6 /* helmet */).clone(), rt::k(K + 7 /* defenders */).clone(), rt::k(K + 8 /* gloves */).clone(), rt::lower(rt::k(K + 9 /* ppE */))?])?)? {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r1 = false;
    'g1: for x2 in rt::iter(rt::k(K + 10))? {
    let v_phrase = x2;
    if rt::contains(&v_line, &v_phrase)? { r1 = true; break 'g1; }
    }
r1 }));
}
static SIG__the_guard_question: rt::Sig = rt::Sig { name: "_the_guard_question", params: &["words", "line"], positional: 2, vararg: false, kwarg: false };

/// A hedge trimmer, a strimmer, a blower or a chainsaw: what it is, how it cuts, how it keeps.
pub fn _garden_machine(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_reading = V::Undef;
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    let mut v_line = V::Undef;
    let mut v_says = V::Undef;
    let mut v_hedge = V::Undef;
    let mut v_strimmer = V::Undef;
    let mut v_blower = V::Undef;
    let mut v_tiller = V::Undef;
    let mut v_saw = V::Undef;
    let mut v_putting_away = V::Undef;
    let mut v_named = V::Undef;
    let mut v_first = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_said_them = V::Undef;
    let mut v_warning = V::Undef;
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_said = V::list({ let mut l4: Vec<V> = Vec::new();
    for x5 in rt::iter(&{ let o6 = rt::get(&v_reading, rt::k(K + 11 /* words */))?; if rt::truthy(&o6) { o6 } else { V::list(vec![]) } })? {
    let v_word = x5;
    l4.push(rt::lower(&rt::str(&v_word))?);
    }
l4 });
    v_words = rt::b(B::set, &[v_said.clone()], &[])?;
    v_line = rt::add(&rt::add(rt::k(K + 12 /*   */), &rt::method(rt::k(K + 12 /*   */), "join", &[v_said.clone()], &[])?)?, rt::k(K + 12 /*   */))?;
    v_says = { static SIG: rt::Sig = rt::Sig { name: "says", params: &["phrases"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_line = v_line.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_phrases = a[0].clone();
    return Ok(V::Bool({ let mut r7 = false;
    'g7: for x8 in rt::iter(&v_phrases)? {
    let v_phrase = x8;
    if rt::contains(&v_line, &rt::add(&rt::add(rt::k(K + 12 /*   */), &v_phrase)?, rt::k(K + 12 /*   */))?)? { r7 = true; break 'g7; }
    }
r7 }));
}) };
    v_hedge = { let o9 = V::Bool(rt::meets(&v_words, &rt::const_set(rt::k(K + 14), true))?); if rt::truthy(&o9) { o9 } else { rt::call(&v_says.clone(), &[rt::k(K + 13).clone()], &[])? } };
    v_strimmer = { let o10 = V::Bool(rt::meets(&v_words, &rt::const_set(rt::k(K + 16), true))?); if rt::truthy(&o10) { o10 } else { rt::call(&v_says.clone(), &[rt::k(K + 15).clone()], &[])? } };
    if (rt::meets(&v_words, &rt::const_set(rt::k(K + 17), true))? && rt::meets(&v_words, &rt::const_set(rt::k(K + 18), true))?) {
        v_strimmer = V::Bool(true);
    }
    v_blower = { let o11 = V::Bool(rt::meets(&v_words, &rt::const_set(rt::k(K + 20), true))?); if rt::truthy(&o11) { o11 } else { rt::call(&v_says.clone(), &[rt::k(K + 19).clone()], &[])? } };
    v_tiller = { let o12 = V::Bool(rt::meets(&v_words, &rt::const_set(rt::k(K + 22), true))?); if rt::truthy(&o12) { o12 } else { rt::call(&v_says.clone(), &[rt::k(K + 21).clone()], &[])? } };
    v_saw = { let o13 = V::Bool(rt::meets(&v_words, &rt::const_set(rt::k(K + 24), true))?); if rt::truthy(&o13) { o13 } else { rt::call(&v_says.clone(), &[rt::k(K + 23).clone()], &[])? } };
    if (rt::truthy(&rt::call(&v_says.clone(), &[rt::g(n::G__LINE_IT)], &[])?) && (rt::truthy(&v_strimmer) || !(rt::truthy(&v_hedge) || rt::truthy(&v_blower) || rt::truthy(&v_saw)))) {
        return Ok(rt::k(K + 25).clone());
    }
    if rt::truthy(&rt::call(&v_says.clone(), &[rt::g(n::G__FUEL_IT)], &[])?) {
        if (rt::truthy(&v_strimmer) || rt::truthy(&v_saw)) {
            return Ok(rt::k(K + 26).clone());
        }
        return Ok(rt::k(K + 27).clone());
    }
    v_putting_away = rt::call(&v_says.clone(), &[rt::k(K + 28).clone()], &[])?;
    if (rt::truthy(&rt::call(&v_says.clone(), &[rt::g(n::G__STORE_IT)], &[])?) && (rt::truthy(&v_putting_away) || !rt::truthy(&rt::call(&v_says.clone(), &[rt::g(n::G__CARE_IT)], &[])?))) {
        if rt::truthy(&v_blower) {
            return Ok(rt::k(K + 29).clone());
        }
        if rt::truthy(&v_saw) {
            return Ok(rt::k(K + 30).clone());
        }
        if (rt::truthy(&v_strimmer) || rt::truthy(&v_hedge)) {
            return Ok(rt::k(K + 31).clone());
        }
        return Ok(rt::k(K + 32).clone());
    }
    if rt::truthy(&rt::call(&v_says.clone(), &[rt::g(n::G__USE_IT)], &[])?) {
        if rt::truthy(&v_tiller) {
            return Ok(rt::k(K + 33).clone());
        }
        if rt::truthy(&v_hedge) {
            return Ok(rt::k(K + 34).clone());
        }
        if rt::truthy(&v_strimmer) {
            return Ok(rt::k(K + 35).clone());
        }
        if rt::truthy(&v_blower) {
            return Ok(rt::k(K + 36).clone());
        }
        if rt::truthy(&v_saw) {
            return Ok(rt::k(K + 37).clone());
        }
    }
    if (rt::truthy(&rt::call(&v_says.clone(), &[rt::g(n::G__WET_IT)], &[])?) && (rt::meets(&v_words, &rt::const_set(rt::k(K + 38), true))? || rt::truthy(&v_strimmer))) {
        return Ok(rt::k(K + 39).clone());
    }
    if rt::truthy(&rt::call(&v_says.clone(), &[rt::g(n::G__NOT_CUTTING)], &[])?) {
        if rt::truthy(&v_hedge) {
            return Ok(rt::k(K + 40).clone());
        }
        if rt::truthy(&v_strimmer) {
            return Ok(rt::k(K + 41).clone());
        }
        if rt::truthy(&v_saw) {
            return Ok(rt::k(K + 42).clone());
        }
        return Ok(rt::k(K + 43).clone());
    }
    if rt::truthy(&self::_the_guard_question(&[v_words.clone(), v_line.clone()])?) {
        if rt::truthy(&v_saw) {
            return Ok(rt::k(K + 44).clone());
        }
        if rt::truthy(&v_hedge) {
            return Ok(rt::k(K + 45).clone());
        }
        if rt::truthy(&v_strimmer) {
            return Ok(rt::k(K + 46).clone());
        }
        return Ok(rt::k(K + 47).clone());
    }
    if rt::truthy(&rt::call(&v_says.clone(), &[rt::g(n::G__START_IT)], &[])?) {
        if (rt::truthy(&v_saw) || rt::truthy(&v_strimmer)) {
            return Ok(rt::k(K + 48).clone());
        }
        return Ok(rt::k(K + 49).clone());
    }
    if rt::truthy(&rt::call(&v_says.clone(), &[rt::g(n::G__CARE_IT)], &[])?) {
        if rt::truthy(&v_hedge) {
            return Ok(rt::k(K + 50).clone());
        }
        if rt::truthy(&v_saw) {
            return Ok(rt::k(K + 51).clone());
        }
        return Ok(rt::k(K + 52).clone());
    }
    if (rt::truthy(&rt::call(&v_says.clone(), &[rt::k(K + 53).clone()], &[])?) || rt::meets(&v_words, &rt::const_set(rt::k(K + 54), false))?) {
        if rt::truthy(&v_hedge) {
            return Ok(rt::k(K + 55).clone());
        }
        if rt::truthy(&v_strimmer) {
            return Ok(rt::k(K + 56).clone());
        }
        if rt::truthy(&v_blower) {
            return Ok(rt::k(K + 57).clone());
        }
        if rt::truthy(&v_saw) {
            return Ok(rt::k(K + 58).clone());
        }
        return Ok(rt::k(K + 59).clone());
    }
    if (rt::truthy(&rt::call(&v_says.clone(), &[rt::g(n::G__CHAIN_OFF)], &[])?) && (rt::truthy(&v_saw) || rt::meets(&v_words, &rt::const_set(rt::k(K + 60), true))?)) {
        return Ok(rt::k(K + 61).clone());
    }
    if rt::truthy(&rt::call(&v_says.clone(), &[rt::g(n::G__NOT_FEEDING)], &[])?) {
        return Ok(rt::k(K + 62).clone());
    }
    if (rt::truthy(&rt::call(&v_says.clone(), &[rt::g(n::G__CUTS_PLANTS)], &[])?) || (rt::truthy(&v_strimmer) && rt::truthy(&rt::call(&v_says.clone(), &[rt::k(K + 63).clone()], &[])?) && rt::meets(&v_words, &rt::const_set(rt::k(K + 64), true))?)) {
        return Ok(rt::k(K + 65).clone());
    }
    if (rt::truthy(&rt::call(&v_says.clone(), &[rt::g(n::G__FAULT_IT)], &[])?) && !rt::truthy(&rt::call(&v_says.clone(), &[rt::g(n::G__DEFINITION_IT)], &[])?)) {
        return Ok(rt::k(K + 66).clone());
    }
    v_named = V::list(vec![]);
    if rt::truthy(&v_strimmer) {
        let _ = rt::method(&v_named, "append", &[rt::k(K + 67).clone()], &[])?;
    }
    if rt::truthy(&v_hedge) {
        let _ = rt::method(&v_named, "append", &[rt::k(K + 68).clone()], &[])?;
    }
    if rt::truthy(&v_blower) {
        let _ = rt::method(&v_named, "append", &[rt::k(K + 69).clone()], &[])?;
    }
    if rt::truthy(&v_saw) {
        let _ = rt::method(&v_named, "append", &[rt::k(K + 70 /* a chainsaw is a loop of chain on a bar, for timber only */).clone()], &[])?;
    }
    if rt::truthy(&v_tiller) {
        let _ = rt::method(&v_named, "append", &[rt::k(K + 71).clone()], &[])?;
    }
    if rt::truthy(&v_named) {
        v_first = rt::index(&v_named, &V::Int(0))?;
        v_rest = rt::slice(&v_named, &V::Int(1), &V::None, &V::None)?;
        v_said_them = if !rt::truthy(&v_rest) { rt::k(K + 72 /*  */).clone() } else { rt::add(&rt::add(rt::k(K + 73 /*  The others in the shed:  */), &rt::method(rt::k(K + 74 /* ;  */), "join", &[v_rest.clone()], &[])?)?, rt::k(K + 75 /* . */))? };
        v_warning = if rt::truthy(&v_saw) { rt::k(K + 76).clone() } else { rt::k(K + 72 /*  */).clone() };
        return Ok(rt::add(&rt::add(&rt::add(&rt::add(&rt::method(&rt::index(&v_first, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_first, &V::Int(1), &V::None, &V::None)?)?, rt::k(K + 75 /* . */))?, &v_said_them)?, &v_warning)?);
    }
    return Ok(rt::k(K + 77).clone());
}
static SIG__garden_machine: rt::Sig = rt::Sig { name: "_garden_machine", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ENTRIES, V::list(vec![]));
    rt::gset(n::G__GARDEN_MACHINES, rt::k(K + 78).clone());
    rt::gset(n::G__STORE_IT, rt::k(K + 79).clone());
    rt::gset(n::G__CARE_IT, rt::k(K + 80).clone());
    rt::gset(n::G__USE_IT, rt::k(K + 81).clone());
    rt::gset(n::G__FUEL_IT, rt::k(K + 82).clone());
    rt::gset(n::G__START_IT, rt::k(K + 83).clone());
    rt::gset(n::G__NOT_CUTTING, rt::k(K + 84).clone());
    rt::gset(n::G__WET_IT, rt::k(K + 85).clone());
    rt::gset(n::G__LINE_IT, rt::k(K + 86).clone());
    rt::gset(n::G__CHAIN_OFF, rt::k(K + 87).clone());
    rt::gset(n::G__NOT_FEEDING, rt::k(K + 88).clone());
    rt::gset(n::G__CUTS_PLANTS, rt::k(K + 89).clone());
    rt::gset(n::G__FAULT_IT, rt::k(K + 90).clone());
    rt::gset(n::G__DEFINITION_IT, rt::k(K + 91).clone());
    rt::gset(n::G__the_guard_question, rt::def(&SIG__the_guard_question, vec![], self::_the_guard_question));
    rt::gset(n::G__garden_machine, rt::def(&SIG__garden_machine, vec![], self::_garden_machine));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 92 /* garden-machine */).clone(), V::tuple(vec![rt::g_checked(n::G__GARDEN_MACHINES, "_GARDEN_MACHINES")?, rt::k(K + 93).clone()]), rt::g(n::G__garden_machine), rt::k(K + 94).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__MOWER_PUT_AWAY, rt::k(K + 95).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 96 /* mower-put-away */).clone(), rt::k(K + 97).clone(), rt::g_checked(n::G__MOWER_PUT_AWAY, "_MOWER_PUT_AWAY")?, rt::k(K + 98).clone(), V::Int(6), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
