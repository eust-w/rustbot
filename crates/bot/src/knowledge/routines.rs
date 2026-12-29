//! Generated from `bot/knowledge/routines.py` by tools/py2rs.py.
//!
//! Routines: starting one, keeping it going after a slip, and stopping one you do not want.
//!
//! The answers lane owns this domain. The habits.py domain next door answers the habits people
//! name (vaping, drinking); this one answers the behaviour around any habit at all, so a line that
//! does name smoking or drinking is left to those entries by the avoid lists below. People ask
//! about habits in their own words and about anything: walking every morning, practising an
//! instrument, saving, flossing, cutting down on phone time. The useful answer is the same every
//! time — make it small, tie it to something that already happens, do not rely on feeling like it
//! — so the entries here are keyed by the shape of the question (build one, keep one going after a
//! slip, break one, get off the phone) rather than by the subject of the habit.
//!
//! Nothing here repeats a domain's own facts: the training plan is sport.py's, the sleep routine is
//! health.py's, quitting smoking and cutting down on alcohol are health's and safety's, and study
//! technique is study.py's. This domain only holds behaviour change, which is what nobody else has.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 255;
const K: u32 = 43512;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 20717;
    pub const G__the_nail_is_a_persons: u32 = 20718;
    pub const G_screens_are_somebody_elses: u32 = 20719;
    pub const G_a_food_is_being_kept: u32 = 20720;
    pub const G_entry: u32 = 20721;
    pub const G_ANSWERS: u32 = 20722;
    pub const G_HABIT_ASK: u32 = 20723;
    pub const G_MACHINE_THAT_KEEPS: u32 = 20724;
    pub const G_FOOD_THAT_KEEPS: u32 = 20725;
    pub const G__STATE_WORDS: u32 = 20726;
    pub const G_GOODS_THAT_KEEP: u32 = 20727;
    pub const G__a_machine_behaving_badly: u32 = 20728;
    pub const G_KEEPS_SUBJECTS: u32 = 20729;
    pub const G_KEEPS_VERB: u32 = 20730;
    pub const G__SMOKING_IS_NOT_A_HABIT: u32 = 20731;
    pub const G__a_thing_behaving_badly: u32 = 20732;
    pub const G__MONEY_WORDS: u32 = 20733;
    pub const G__not_about_money: u32 = 20734;
    pub const G_ENTRIES: u32 = 20735;
}


/// Whether the line is a thing that keeps doing something, not a habit of the person's.
pub fn _a_machine_behaving_badly(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_field = V::Undef;
    let mut v_value = V::Undef;
    if rt::truthy(&crate::knowledge::lookup::a_food_is_being_kept(&[v_understood.clone()])?) {
        return Ok(V::Bool(true));
    }
    v_said = rt::k(K + 0 /*  */).clone();
    'l2: for x1 in rt::iter(rt::k(K + 1))? {
        v_field = x1;
        v_value = if rt::isa(&v_understood, &[B::dict]) { rt::get(&{ let o4 = v_understood.clone(); if rt::truthy(&o4) { o4 } else { V::dict(rt::Dict::default()) } }, &v_field)? } else { V::None };
        if (rt::isa(&v_value, &[B::str]) && rt::truthy(&v_value)) {
            v_said = v_value.clone();
            break 'l2;
        }
    }
    if rt::truthy(&rt::method(&rt::g(n::G_MACHINE_THAT_KEEPS), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_GOODS_THAT_KEEP), "search", &[v_said.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__STATE_WORDS), "search", &[v_said.clone()], &[])?))));
}
static SIG__a_machine_behaving_badly: rt::Sig = rt::Sig { name: "_a_machine_behaving_badly", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Whether a machine or a pot of food keeps doing something, rather than a habit.
///
/// Both are the same reading of "keeps": the subject in front of the verb is a thing going
/// wrong, so the fault card owns the line and the habit card stands down. A person is still a
/// person - "i keep burning the rice" names the rice after the verb, not before it.
pub fn _a_thing_behaving_badly(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_field = V::Undef;
    let mut v_value = V::Undef;
    let mut v_said = V::Undef;
    let mut v_subjects = V::Undef;
    if rt::truthy(&self::_a_machine_behaving_badly(&[v_understood.clone()])?) {
        return Ok(V::Bool(true));
    }
    'l6: for x5 in rt::iter(rt::k(K + 1))? {
        v_field = x5;
        v_value = if rt::isa(&v_understood, &[B::dict]) { rt::get(&{ let o8 = v_understood.clone(); if rt::truthy(&o8) { o8 } else { V::dict(rt::Dict::default()) } }, &v_field)? } else { V::None };
        if (rt::isa(&v_value, &[B::str]) && rt::truthy(&v_value)) {
            v_said = rt::lower(&v_value)?;
            if rt::truthy(&rt::method(&rt::g(n::G_FOOD_THAT_KEEPS), "search", &[v_said.clone()], &[])?) {
                return Ok(V::Bool(true));
            }
            v_subjects = rt::method(&rt::g(n::G_KEEPS_VERB), "findall", &[v_said.clone()], &[])?;
            if (rt::truthy(&v_subjects) && !{ let mut r9 = true;
            'g9: for x10 in rt::iter(&v_subjects)? {
            let v_word = x10;
            if !rt::contains(&rt::g(n::G_KEEPS_SUBJECTS), &v_word)? { r9 = false; break 'g9; }
            }
r9 }) {
                return Ok(V::Bool(true));
            }
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_thing_behaving_badly: rt::Sig = rt::Sig { name: "_a_thing_behaving_badly", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the line asks about paying, so the habit rows stand down for it.
pub fn _not_about_money(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::join(rt::k(K + 2 /*   */), { let mut l11: Vec<V> = Vec::new();
    for x12 in rt::iter(rt::k(K + 3))? {
    let v_key = x12;
    l11.push(rt::str(&{ let o13 = rt::get(&{ let o15 = v_understood.clone(); if rt::truthy(&o15) { o15 } else { V::dict(rt::Dict::default()) } }, &v_key)?; if rt::truthy(&o13) { o13 } else { rt::k(K + 0 /*  */).clone() } }));
    }
l11 })?)?;
    return Ok(V::Bool(!{ let mut r16 = false;
    'g16: for x17 in rt::iter(&rt::g(n::G__MONEY_WORDS))? {
    let v_word = x17;
    if rt::contains(&v_said, &v_word)? { r16 = true; break 'g16; }
    }
r16 }));
}
static SIG__not_about_money: rt::Sig = rt::Sig { name: "_not_about_money", params: &["understood"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G__the_nail_is_a_persons, rt::import_from(crate::knowledge::body::ID, "_the_nail_is_a_persons")?);
    rt::gset(n::G_screens_are_somebody_elses, rt::import_from(crate::knowledge::wording::ID, "screens_are_somebody_elses")?);
    rt::gset(n::G_a_food_is_being_kept, rt::import_from(crate::knowledge::lookup::ID, "a_food_is_being_kept")?);
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 4).clone());
    rt::gset(n::G_HABIT_ASK, rt::k(K + 5).clone());
    rt::gset(n::G_MACHINE_THAT_KEEPS, rt::pattern(rt::k(K + 6), &V::Int(2))?);
    rt::gset(n::G_FOOD_THAT_KEEPS, rt::pattern(rt::k(K + 7), &V::Int(2))?);
    rt::gset(n::G__STATE_WORDS, rt::pattern(rt::k(K + 8), &V::Int(2))?);
    rt::gset(n::G_GOODS_THAT_KEEP, rt::pattern(rt::k(K + 9), &V::Int(2))?);
    rt::gset(n::G__a_machine_behaving_badly, rt::def(&SIG__a_machine_behaving_badly, vec![], self::_a_machine_behaving_badly));
    rt::gset(n::G_KEEPS_SUBJECTS, rt::b(B::frozenset, &[rt::k(K + 10).clone()], &[])?);
    rt::gset(n::G_KEEPS_VERB, rt::pattern(rt::k(K + 11 /* \\b([a-z]+)\\s+(?:keeps|keep|kept)\\b */), &V::Int(2))?);
    rt::gset(n::G__SMOKING_IS_NOT_A_HABIT, rt::k(K + 12).clone());
    rt::gset(n::G__a_thing_behaving_badly, rt::def(&SIG__a_thing_behaving_badly, vec![], self::_a_thing_behaving_badly));
    rt::gset(n::G__MONEY_WORDS, rt::k(K + 13).clone());
    rt::gset(n::G__not_about_money, rt::def(&SIG__not_about_money, vec![], self::_not_about_money));
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 14 /* habit-build-routine */).clone(), rt::k(K + 15).clone(), rt::k(K + 16).clone(), rt::add(&rt::g_checked(n::G__SMOKING_IS_NOT_A_HABIT, "_SMOKING_IS_NOT_A_HABIT")?, rt::k(K + 17))?, V::Int(0), rt::g_checked(n::G_HABIT_ASK, "HABIT_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 18 /* habit-restart */).clone(), rt::k(K + 19).clone(), rt::k(K + 20).clone(), rt::add(&rt::add(rt::k(K + 21), &rt::g_checked(n::G__SMOKING_IS_NOT_A_HABIT, "_SMOKING_IS_NOT_A_HABIT")?)?, rt::k(K + 22))?, V::Int(0), rt::g_checked(n::G_HABIT_ASK, "HABIT_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok(V::Bool(!rt::truthy(&self::_a_thing_behaving_badly(&[v_understood.clone()])?)))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 23 /* habit-break */).clone(), rt::k(K + 24).clone(), rt::k(K + 25).clone(), rt::add(&rt::g_checked(n::G__SMOKING_IS_NOT_A_HABIT, "_SMOKING_IS_NOT_A_HABIT")?, rt::k(K + 26))?, V::Int(2), rt::g_checked(n::G_HABIT_ASK, "HABIT_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 27 /* nail-biting */).clone(), rt::k(K + 28).clone(), rt::k(K + 29).clone(), rt::k(K + 30).clone(), V::Int(0), rt::k(K + 31).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(crate::knowledge::body::n::G__the_nail_is_a_persons), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 32 /* phone-distraction */).clone(), rt::k(K + 33).clone(), rt::k(K + 34).clone(), rt::k(K + 35).clone(), V::Int(0), rt::k(K + 36).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["reading"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    Ok({ let o18 = self::_not_about_money(&[v_reading.clone()])?; if !rt::truthy(&o18) { o18 } else { V::Bool(!rt::truthy(&crate::knowledge::wording::screens_are_somebody_elses(&[v_reading.clone()])?)) } })
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 37 /* morning-rush */).clone(), rt::k(K + 38).clone(), rt::k(K + 39).clone(), rt::k(K + 40).clone(), V::Int(1), rt::k(K + 41).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
