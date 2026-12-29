//! Generated from `bot/knowledge/vaccines.py` by tools/py2rs.py.
//!
//! Vaccinations: which jab a disease names, when a booster is due, and whether it is safe.
//!
//! The answers lane owns this domain. It is a domain of its own rather than another run of rows at
//! the end of bot/knowledge/health.py for two reasons. The word "booster" is three things - a jab, a
//! wifi repeater and the child car seat - and the rows that own the other two live in
//! bot/knowledge/technology.py and bot/knowledge/cars.py, so the jab's rows are the third side of
//! that cross-product and read best together with the comment that says so. And health.py is the
//! largest file in the knowledge base, close enough to the uploader's size ceiling that every
//! append there is a conflict with whoever appended last; a new domain file is one file the other
//! lanes never touch.
//!
//! Imported back from health.py, not copied: `PETS` (a dog's booster is the vet's) and `_the_line`,
//! the wording reader every guard in that file uses.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 278;
const K: u32 = 52863;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 22716;
    pub const G_PETS: u32 = 22717;
    pub const G__the_line: u32 = 22718;
    pub const G_entry: u32 = 22719;
    pub const G_ANSWERS: u32 = 22720;
    pub const G_VACCINE_BOOSTER_ANSWER: u32 = 22721;
    pub const G_TETANUS_JAB_ANSWER: u32 = 22722;
    pub const G_MEASLES_JAB_ANSWER: u32 = 22723;
    pub const G_SHINGLES_JAB_ANSWER: u32 = 22724;
    pub const G_PNEUMONIA_JAB_ANSWER: u32 = 22725;
    pub const G_JAB_SAFETY_ANSWER: u32 = 22726;
    pub const G_PREGNANCY_JAB_ANSWER: u32 = 22727;
    pub const G__AN_APPOINTMENT_DAY: u32 = 22728;
    pub const G__it_is_not_an_appointment_already: u32 = 22729;
    pub const G__the_vaccine_row_is_the_answer: u32 = 22730;
    pub const G__A_JAB_WORD: u32 = 22731;
    pub const G__the_booster_is_the_jab: u32 = 22732;
    pub const G__not_the_flu_on_its_own: u32 = 22733;
    pub const G__JAB_BY_DISEASE: u32 = 22734;
    pub const G__ASKING_IF_IT_IS_SAFE: u32 = 22735;
    pub const G__vaccine_booster_answer: u32 = 22736;
    pub const G_ENTRIES: u32 = 22737;
}


/// A jab booked for a day is news to react to, not the schedule question.
pub fn _it_is_not_an_appointment_already(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    if rt::eq_str(&rt::str(&{ let o1 = rt::get(&{ let o3 = v_understood.clone(); if rt::truthy(&o3) { o3 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* kind */))?; if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }), "question") {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__AN_APPOINTMENT_DAY), "search", &[crate::knowledge::health::_the_line(&[v_understood.clone()])?], &[])?)));
}
static SIG__it_is_not_an_appointment_already: rt::Sig = rt::Sig { name: "_it_is_not_an_appointment_already", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Every gate: not a booked jab, not the flu on its own, and not a booster of another kind.
pub fn _the_vaccine_row_is_the_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok({ let o5 = self::_it_is_not_an_appointment_already(&[v_understood.clone()])?; if !rt::truthy(&o5) { o5 } else { { let o4 = self::_not_the_flu_on_its_own(&[v_understood.clone()])?; if !rt::truthy(&o4) { o4 } else { self::_the_booster_is_the_jab(&[v_understood.clone()])? } } } });
}
static SIG__the_vaccine_row_is_the_answer: rt::Sig = rt::Sig { name: "_the_vaccine_row_is_the_answer", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// A booster alone is the jab only when the chat it follows is about a jab as well.
pub fn _the_booster_is_the_jab(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_lean = V::Undef;
    let mut v_said = V::Undef;
    if rt::truthy(&rt::method(&rt::g(n::G__A_JAB_WORD), "search", &[crate::knowledge::health::_the_line(&[v_understood.clone()])?], &[])?) {
        return Ok(V::Bool(true));
    }
    v_lean = { let o7 = rt::get(&{ let o9 = v_understood.clone(); if rt::truthy(&o9) { o9 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* leans_on */))?; if rt::truthy(&o7) { o7 } else { V::dict(rt::Dict::default()) } };
    if !rt::truthy(&rt::strip(&rt::str(&{ let o10 = rt::get(&v_lean, rt::k(K + 4 /* text */))?; if rt::truthy(&o10) { o10 } else { rt::k(K + 1 /*  */).clone() } }))?) {
        return Ok(V::Bool(true));
    }
    v_said = rt::lower(&rt::method(rt::k(K + 5 /*   */), "join", &[V::list(vec![rt::str(&{ let o11 = rt::get(&v_lean, rt::k(K + 4 /* text */))?; if rt::truthy(&o11) { o11 } else { rt::k(K + 1 /*  */).clone() } }), rt::str(&{ let o12 = rt::get(&v_lean, rt::k(K + 6 /* subject */))?; if rt::truthy(&o12) { o12 } else { rt::k(K + 1 /*  */).clone() } }), rt::join(rt::k(K + 5 /*   */), { let mut l13: Vec<V> = Vec::new();
    for x14 in rt::iter(&{ let o15 = rt::get(&v_lean, rt::k(K + 8 /* words */))?; if rt::truthy(&o15) { o15 } else { rt::k(K + 7).clone() } })? {
    let v_word = x14;
    l13.push(rt::str(&v_word));
    }
l13 })?])], &[])?)?;
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__A_JAB_WORD), "search", &[v_said.clone()], &[])?)));
}
static SIG__the_booster_is_the_jab: rt::Sig = rt::Sig { name: "_the_booster_is_the_jab", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// A plain flu question is the flu-jab row's, which is the more specific answer.
///
/// The flu on its own ("when do I get my flu vaccine") names the same jab this row does, so it
/// scored here too and took the flu card's line. It stays with the flu card unless the line adds
/// what makes it this row's question - a pregnancy, or the word booster.
pub fn _not_the_flu_on_its_own(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_line = V::Undef;
    v_line = crate::knowledge::health::_the_line(&[v_understood.clone()])?;
    if (rt::contains(&v_line, rt::k(K + 9 /* flu */))? && !{ let mut r16 = false;
    'g16: for x17 in rt::iter(rt::k(K + 10))? {
    let v_word = x17;
    if rt::contains(&v_line, &v_word)? { r16 = true; break 'g16; }
    }
r16 }) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__not_the_flu_on_its_own: rt::Sig = rt::Sig { name: "_not_the_flu_on_its_own", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The disease names the jab; the timings are the pregnancy, the wound and the autumn.
pub fn _vaccine_booster_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_words = V::Undef;
    let mut v_answer = V::Undef;
    v_line = crate::knowledge::health::_the_line(&[v_understood.clone()])?;
    if { let mut r18 = false;
    'g18: for x19 in rt::iter(rt::k(K + 11))? {
    let v_word = x19;
    if rt::contains(&v_line, &v_word)? { r18 = true; break 'g18; }
    }
r18 } {
        return Ok(rt::g(n::G_PREGNANCY_JAB_ANSWER));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__ASKING_IF_IT_IS_SAFE), "search", &[v_line.clone()], &[])?) {
        return Ok(rt::g(n::G_JAB_SAFETY_ANSWER));
    }
    'l21: for x20 in rt::iter(&rt::g(n::G__JAB_BY_DISEASE))? {
        let w22 = x20;
        let u22 = rt::unpack(&w22, 2)?;
        v_words = u22[0].clone();
        v_answer = u22[1].clone();
        if { let mut r23 = false;
        'g23: for x24 in rt::iter(&v_words)? {
        let v_word = x24;
        if rt::contains(&v_line, &v_word)? { r23 = true; break 'g23; }
        }
r23 } {
            return Ok(v_answer.clone());
        }
    }
    if (rt::contains(&v_line, rt::k(K + 12 /* tetanus */))? || rt::contains(&v_line, rt::k(K + 13 /* lockjaw */))?) {
        return Ok(rt::g(n::G_TETANUS_JAB_ANSWER));
    }
    return Ok(rt::g(n::G_VACCINE_BOOSTER_ANSWER));
}
static SIG__vaccine_booster_answer: rt::Sig = rt::Sig { name: "_vaccine_booster_answer", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_PETS, rt::import_from(crate::knowledge::health::ID, "PETS")?);
    rt::gset(n::G__the_line, rt::import_from(crate::knowledge::health::ID, "_the_line")?);
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 14).clone());
    rt::gset(n::G_VACCINE_BOOSTER_ANSWER, rt::k(K + 15).clone());
    rt::gset(n::G_TETANUS_JAB_ANSWER, rt::k(K + 16).clone());
    rt::gset(n::G_MEASLES_JAB_ANSWER, rt::k(K + 17).clone());
    rt::gset(n::G_SHINGLES_JAB_ANSWER, rt::k(K + 18).clone());
    rt::gset(n::G_PNEUMONIA_JAB_ANSWER, rt::k(K + 19).clone());
    rt::gset(n::G_JAB_SAFETY_ANSWER, rt::k(K + 20).clone());
    rt::gset(n::G_PREGNANCY_JAB_ANSWER, rt::k(K + 21).clone());
    rt::gset(n::G__AN_APPOINTMENT_DAY, rt::pattern(rt::k(K + 22), &V::Int(0))?);
    rt::gset(n::G__it_is_not_an_appointment_already, rt::def(&SIG__it_is_not_an_appointment_already, vec![], self::_it_is_not_an_appointment_already));
    rt::gset(n::G__the_vaccine_row_is_the_answer, rt::def(&SIG__the_vaccine_row_is_the_answer, vec![], self::_the_vaccine_row_is_the_answer));
    rt::gset(n::G__A_JAB_WORD, rt::pattern(rt::k(K + 23), &V::Int(0))?);
    rt::gset(n::G__the_booster_is_the_jab, rt::def(&SIG__the_booster_is_the_jab, vec![], self::_the_booster_is_the_jab));
    rt::gset(n::G__not_the_flu_on_its_own, rt::def(&SIG__not_the_flu_on_its_own, vec![], self::_not_the_flu_on_its_own));
    rt::gset(n::G__JAB_BY_DISEASE, V::tuple(vec![V::tuple(vec![rt::k(K + 24).clone(), rt::g_checked(n::G_MEASLES_JAB_ANSWER, "MEASLES_JAB_ANSWER")?]), V::tuple(vec![rt::k(K + 25).clone(), rt::g_checked(n::G_SHINGLES_JAB_ANSWER, "SHINGLES_JAB_ANSWER")?]), V::tuple(vec![rt::k(K + 26).clone(), rt::g_checked(n::G_PNEUMONIA_JAB_ANSWER, "PNEUMONIA_JAB_ANSWER")?])]));
    rt::gset(n::G__ASKING_IF_IT_IS_SAFE, rt::pattern(rt::k(K + 27), &V::Int(0))?);
    rt::gset(n::G__vaccine_booster_answer, rt::def(&SIG__vaccine_booster_answer, vec![], self::_vaccine_booster_answer));
    rt::gset(n::G_ENTRIES, V::list(vec![]));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 28 /* vaccine-booster */).clone(), rt::k(K + 29).clone(), rt::g(n::G__vaccine_booster_answer), rt::add(rt::k(K + 30), &rt::g_checked(n::G_PETS, "PETS")?)?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_vaccine_row_is_the_answer), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
