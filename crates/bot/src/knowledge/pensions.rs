//! Generated from `bot/knowledge/pensions.py` by tools/py2rs.py.
//!
//! Money nobody explains out loud: when the state pension starts, and what it pays.
//!
//! The state pension is one number in two forms - the age it starts and the years behind it - and
//! the money domain answers neither: "what is a state pension" got the workplace-pension answer and
//! "when do i get my state pension" got a MoneyHelper pointer, which is the question restated. The
//! figures change every April, so each answer gives the current figure and where the live one is.
//!
//! This is a domain of its own because it is the one money table that nothing else shares: the
//! budget, the house deposit, the order to clear debts, a credit file and a mortgage are money.py,
//! and a private pension is money.py too, so this file says where it stops.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 240;
const K: u32 = 40649;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 19778;
    pub const G_a_thing_has_stopped: u32 = 19779;
    pub const G_entry: u32 = 19780;
    pub const G_ANSWERS: u32 = 19781;
    pub const G__state_pension: u32 = 19782;
    pub const G_ENTRIES: u32 = 19783;
}


/// Two questions, both about a number: when it starts, and how much.
///
/// A "when" line leads with the age, and the amount follows; a line about retiring early gets
/// one more sentence, because stopping work and claiming are not the same event and people mix
/// them up more than they mix up anything else here.
pub fn _state_pension(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_record = V::Undef;
    let mut v_asks_record = V::Undef;
    let mut v_when = V::Undef;
    let mut v_years = V::Undef;
    let mut v_counted = V::Undef;
    let mut v_asks_when = V::Undef;
    let mut v_asks_amount = V::Undef;
    let mut v_reply = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o4 = rt::get(&{ let o6 = v_understood.clone(); if rt::truthy(&o6) { o6 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o4) { o4 } else { { let o1 = rt::get(&{ let o3 = v_understood.clone(); if rt::truthy(&o3) { o3 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* text */))?; if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    v_record = rt::k(K + 3).clone();
    v_asks_record = V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 4 /* \\brecord\\b|\\bcheck\\b.*\\b(?:national insurance|\\bni\\b) */).clone(), v_text.clone()], &[])?));
    v_when = rt::k(K + 5).clone();
    v_years = rt::k(K + 6).clone();
    v_counted = rt::b(B::re_search, &[rt::k(K + 7).clone(), v_text.clone()], &[])?;
    v_asks_when = rt::b(B::re_search, &[rt::k(K + 8 /* \\bwhen\\b|how old|what age|\\bdate\\b|\\bretir(?:e|ing|ement)\\b */).clone(), v_text.clone()], &[])?;
    v_asks_amount = rt::b(B::re_search, &[rt::k(K + 9 /* \\bhow much\\b|\\bamount\\b|\\bper week\\b|\\ba week\\b */).clone(), v_text.clone()], &[])?;
    if (rt::truthy(&v_asks_record) && !rt::truthy(&v_asks_when)) {
        v_reply = rt::add(&rt::add(&rt::add(&rt::add(&v_record, rt::k(K + 10 /*   */))?, &v_years)?, rt::k(K + 10 /*   */))?, &v_when)?;
    } else {
        if ((rt::truthy(&v_asks_amount) || rt::truthy(&v_counted)) && !rt::truthy(&v_asks_when)) {
            v_reply = rt::add(&rt::add(&v_years, rt::k(K + 10 /*   */))?, &v_when)?;
        } else {
            v_reply = rt::add(&rt::add(&v_when, rt::k(K + 10 /*   */))?, &v_years)?;
        }
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 11 /* \\bretir(?:e|ing|ement)\\b|\\bstop(?:ping)?\\s+work */).clone(), v_text.clone()], &[])?) {
        let z7 = rt::k(K + 12).clone();
        rt::iadd(&mut v_reply, &z7)?;
    }
    return Ok(v_reply.clone());
}
static SIG__state_pension: rt::Sig = rt::Sig { name: "_state_pension", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_a_thing_has_stopped, rt::import_from(crate::knowledge::lookup::ID, "a_thing_has_stopped")?);
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 13).clone());
    rt::gset(n::G__state_pension, rt::def(&SIG__state_pension, vec![], self::_state_pension));
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 14 /* state-pension */).clone(), rt::k(K + 15).clone(), rt::g(n::G__state_pension), rt::k(K + 16).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok(V::Bool(!rt::truthy(&crate::knowledge::lookup::a_thing_has_stopped(&[v_understood.clone()])?)))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
