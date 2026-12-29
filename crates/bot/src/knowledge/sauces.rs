//! Generated from `bot/knowledge/sauces.py` by tools/py2rs.py.
//!
//! The sauces that go with a roast, one row each, keyed by the sauce rather than the wording.
//!
//! Main answered "how do i make bread sauce" with a white loaf - 500g of strong flour, 7g of yeast,
//! 350ml of water - because the word "bread" is the recipe's and the sauce was never a subject. The
//! same shape took the other three: "how do i make cranberry sauce" and "how do i make mint sauce"
//! were shrugs, and "how do i make apple sauce" was answered with the goodness of apple skin. A roast
//! dinner is the meal people cook for a table of guests and the sauces are the part they ask about,
//! so the four are here, with the horseradish and the brandy butter that go with the beef and the
//! pudding.
//!
//! Why its own domain: each sauce is a short recipe and a keeping rule, and cooking_entries.py is
//! where one-off rows go - this is a table of them. It answers the cooking topic and is gated on the
//! word "sauce", so the herb itself, the fruit itself and the cranberry juice are somebody else's
//! question.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 257;
const K: u32 = 43602;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 20772;
    pub const G__entry: u32 = 20773;
    pub const G_ANSWERS: u32 = 20774;
    pub const G__IS_A_SAUCE: u32 = 20775;
    pub const G__ASKING: u32 = 20776;
    pub const G__NOT_A_RECIPE: u32 = 20777;
    pub const G__KEEPING: u32 = 20778;
    pub const G__A_KEEPING_WORD: u32 = 20779;
    pub const G__A_COOKING_TIME: u32 = 20780;
    pub const G__AN_UNTIL: u32 = 20781;
    pub const G__A_STEP_LENGTH: u32 = 20782;
    pub const G__KEEPS: u32 = 20783;
    pub const G__SAUCE_OR_TOUM: u32 = 20784;
    pub const G__SAUCE_OR_HOLLANDAISE: u32 = 20785;
    pub const G__IS_A_BRANDY_BUTTER: u32 = 20786;
    pub const G__GARLIC_EMULSION: u32 = 20787;
    pub const G__GARLIC_YOGHURT: u32 = 20788;
    pub const G__garlic_sauce: u32 = 20789;
    pub const G__SAUCES: u32 = 20790;
    pub const G__MADE_IN_THE_PAN: u32 = 20791;
    pub const G__keeps: u32 = 20792;
    pub const G__rows: u32 = 20793;
    pub const G_ENTRIES: u32 = 20794;
}


/// The oil emulsion, or the spoonful-in-yoghurt version when the line says yoghurt.
pub fn _garlic_sauce(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    v_line = rt::lower(&{ let o4 = rt::get(&{ let o6 = v_understood.clone(); if rt::truthy(&o6) { o6 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o4) { o4 } else { { let o1 = rt::get(&{ let o3 = v_understood.clone(); if rt::truthy(&o3) { o3 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* text */))?; if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } } } })?;
    if (rt::contains(&v_line, rt::k(K + 3 /* yoghurt */))? || rt::contains(&v_line, rt::k(K + 4 /* yogurt */))?) {
        return Ok(rt::g(n::G__GARLIC_YOGHURT));
    }
    return Ok(rt::g(n::G__GARLIC_EMULSION));
}
static SIG__garlic_sauce: rt::Sig = rt::Sig { name: "_garlic_sauce", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The sauce's own keeping answer when the line asks how long it lasts, else the recipe.
pub fn _keeps(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_keeping = a[1].clone();
    let mut v_answer = V::Undef;
    v_answer = { static SIG: rt::Sig = rt::Sig { name: "answer", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; let v_keeping = v_keeping.clone(); let v_reply = v_reply.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_line = V::Undef;
    v_line = rt::k(K + 0 /*  */).clone();
    if rt::isa(&v_reading, &[B::dict]) {
        v_line = rt::str(&{ let o9 = rt::get(&v_reading, rt::k(K + 5 /* norm_text */))?; if rt::truthy(&o9) { o9 } else { { let o8 = rt::get(&v_reading, rt::k(K + 2 /* clean */))?; if rt::truthy(&o8) { o8 } else { { let o7 = rt::get(&v_reading, rt::k(K + 1 /* text */))?; if rt::truthy(&o7) { o7 } else { rt::k(K + 0 /*  */).clone() } } } } } });
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_KEEPING_WORD), "search", &[v_line.clone()], &[])?) {
        return Ok({ let o10 = v_keeping.clone(); if rt::truthy(&o10) { o10 } else { V::None } });
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__AN_UNTIL), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_STEP_LENGTH), "search", &[v_line.clone()], &[])?)) {
        return Ok(if rt::truthy(&rt::b(B::callable, &[v_reply.clone()], &[])?) { rt::call(&v_reply.clone(), &[v_memory.clone(), v_reading.clone()], &[])? } else { v_reply.clone() });
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_COOKING_TIME), "search", &[v_line.clone()], &[])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&v_keeping) && rt::truthy(&rt::method(&rt::g(n::G__KEEPING), "search", &[v_line.clone()], &[])?)) {
        return Ok(v_keeping.clone());
    }
    if (!rt::truthy(&v_keeping) && rt::truthy(&rt::method(&rt::g(n::G__KEEPING), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    return Ok(if rt::truthy(&rt::b(B::callable, &[v_reply.clone()], &[])?) { rt::call(&v_reply.clone(), &[v_memory.clone(), v_reading.clone()], &[])? } else { v_reply.clone() });
}) };
    return Ok(v_answer.clone());
}
static SIG__keeps: rt::Sig = rt::Sig { name: "_keeps", params: &["reply", "keeping"], positional: 2, vararg: false, kwarg: false };

pub fn _rows(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_entries = V::Undef;
    let mut v_number = V::Undef;
    let mut v_row = V::Undef;
    let mut v_names = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_avoid = V::Undef;
    let mut v_gate = V::Undef;
    v_entries = V::list(vec![]);
    'l12: for x11 in rt::iter(&rt::b(B::enumerate, &[rt::g(n::G__SAUCES)], &[])?)? {
        let w13 = x11;
        let u13 = rt::unpack(&w13, 2)?;
        v_number = u13[0].clone();
        v_row = u13[1].clone();
        let p14_0 = rt::index(&v_row, &V::Int(0))?;
        let p14_1 = rt::index(&v_row, &V::Int(1))?;
        let p14_2 = rt::index(&v_row, &V::Int(2))?;
        v_names = p14_0;
        v_reply = p14_1;
        v_avoid = p14_2;
        v_gate = if rt::gt(&V::int(rt::len(&v_row)?), &V::Int(3))? { rt::index(&v_row, &V::Int(3))? } else { rt::g(n::G__IS_A_SAUCE) };
        let _ = rt::method(&v_entries, "append", &[crate::knowledge::lookup::entry(&[rt::add(rt::k(K + 6 /* sauce- */), &rt::method(&rt::index(&v_names, &V::Int(0))?, "replace", &[rt::k(K + 7 /*   */).clone(), rt::k(K + 8 /* - */).clone()], &[])?)?, V::tuple(vec![v_names.clone(), rt::g(n::G__ASKING)]), self::_keeps(&[v_reply.clone(), rt::method(&rt::g(n::G__KEEPS), "get", &[rt::index(&v_names, &V::Int(0))?, rt::k(K + 0 /*  */).clone()], &[])?])?, rt::add(&rt::add(&v_avoid, &rt::g(n::G__NOT_A_RECIPE))?, &if rt::contains(&rt::g(n::G__MADE_IN_THE_PAN), &rt::index(&v_names, &V::Int(0))?)? { rt::k(K + 9).clone() } else { rt::k(K + 10).clone() })?, rt::add(&V::Int(2), &if rt::eq(&v_number, &V::Int(0)) { V::Int(1) } else { V::Int(0) })?, v_gate.clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    }
    return Ok(v_entries.clone());
}
static SIG__rows: rt::Sig = rt::Sig { name: "_rows", params: &[], positional: 0, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G__entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 11).clone());
    rt::gset(n::G__IS_A_SAUCE, rt::k(K + 12).clone());
    rt::gset(n::G__ASKING, rt::k(K + 13).clone());
    rt::gset(n::G__NOT_A_RECIPE, rt::k(K + 14).clone());
    rt::gset(n::G__KEEPING, rt::pattern(rt::k(K + 15), &V::Int(2))?);
    rt::gset(n::G__A_KEEPING_WORD, rt::pattern(rt::k(K + 16), &V::Int(2))?);
    rt::gset(n::G__A_COOKING_TIME, rt::pattern(rt::k(K + 17), &V::Int(2))?);
    rt::gset(n::G__AN_UNTIL, rt::pattern(rt::k(K + 18 /* \\b(?:till|until)\\b */), &V::Int(2))?);
    rt::gset(n::G__A_STEP_LENGTH, rt::pattern(rt::k(K + 19), &V::Int(2))?);
    rt::gset(n::G__KEEPS, rt::k(K + 20).clone());
    rt::gset(n::G__SAUCE_OR_TOUM, rt::add(&rt::g_checked(n::G__IS_A_SAUCE, "_IS_A_SAUCE")?, rt::k(K + 21))?);
    rt::gset(n::G__SAUCE_OR_HOLLANDAISE, rt::add(&rt::g_checked(n::G__IS_A_SAUCE, "_IS_A_SAUCE")?, rt::k(K + 22))?);
    rt::gset(n::G__IS_A_BRANDY_BUTTER, rt::k(K + 23).clone());
    rt::gset(n::G__GARLIC_EMULSION, rt::k(K + 24).clone());
    rt::gset(n::G__GARLIC_YOGHURT, rt::k(K + 25).clone());
    rt::gset(n::G__garlic_sauce, rt::def(&SIG__garlic_sauce, vec![], self::_garlic_sauce));
    rt::gset(n::G__SAUCES, V::tuple(vec![rt::k(K + 26).clone(), rt::k(K + 27).clone(), rt::k(K + 28).clone(), rt::k(K + 29).clone(), rt::k(K + 30).clone(), V::tuple(vec![rt::k(K + 31).clone(), rt::k(K + 32).clone(), rt::k(K + 33).clone(), rt::g_checked(n::G__IS_A_BRANDY_BUTTER, "_IS_A_BRANDY_BUTTER")?]), V::tuple(vec![rt::k(K + 34).clone(), rt::k(K + 35).clone(), rt::k(K + 36).clone(), rt::g_checked(n::G__IS_A_SAUCE, "_IS_A_SAUCE")?]), V::tuple(vec![rt::k(K + 37).clone(), rt::k(K + 38).clone(), rt::k(K + 39).clone(), rt::g_checked(n::G__IS_A_SAUCE, "_IS_A_SAUCE")?]), V::tuple(vec![rt::k(K + 40).clone(), rt::g(n::G__garlic_sauce), rt::k(K + 41).clone(), rt::g_checked(n::G__SAUCE_OR_TOUM, "_SAUCE_OR_TOUM")?]), V::tuple(vec![rt::k(K + 42).clone(), rt::k(K + 43).clone(), rt::k(K + 44).clone(), rt::g_checked(n::G__SAUCE_OR_HOLLANDAISE, "_SAUCE_OR_HOLLANDAISE")?])]));
    rt::gset(n::G__MADE_IN_THE_PAN, rt::k(K + 45).clone());
    rt::gset(n::G__keeps, rt::def(&SIG__keeps, vec![], self::_keeps));
    rt::gset(n::G__rows, rt::def(&SIG__rows, vec![], self::_rows));
    rt::gset(n::G_ENTRIES, self::_rows(&[])?);
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
