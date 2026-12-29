//! Generated from `bot/modules/confusing.py` by tools/py2rs.py.
//!
//! A thing the person cannot follow is asked about, by name.
//!
//! "the instructions are confusing", "i cant follow the recipe", "im baffled by my payslip", "my head
//! is spinning with all this": the person has said that something specific will not go in. What a
//! friend does with that is ask about the thing - which bit, where it lost them - because the thing
//! is the only place the answer can come from.
//!
//! On main every one of those got a reply that asked them to start again: "I'm listening - say more
//! if it helps", or "Thanks for telling me - I'm here if you want to dig into any of that", and
//! "im baffled by my payslip" got "Good to hear. What was the best bit?" - a congratulation for a
//! thing that would not go in.
//!
//! The reading is the understanding engine's (`memory["understood"]["confusion"]`,
//! `bot/understanding/kinds.py::confusion_of`): the shape of the line and the thing it named. This
//! module is the wording, at priority -900, just above the composer floor and below every module that
//! can answer for itself.
//!
//! Nothing is taken from a real answer. The composer's floor is not only the shrug: it gives a form
//! nobody can read the three things to look for, and "im confused about my medication" the medication
//! row. So the composer is asked first (`bot/compose/hedge.py`), and this module answers only where
//! it has nothing - or where its answer is a congratulation, which a line about a thing that will not
//! go in cannot be.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 441;
const K: u32 = 69310;

/// Where this module keeps its names.
pub mod n {
    pub const G_random: u32 = 34931;
    pub const G_re: u32 = 34932;
    pub const G_fallback: u32 = 34933;
    pub const G_hedge: u32 = 34934;
    pub const G_PRIORITY: u32 = 34935;
    pub const G_WITH_A_THING_LINES: u32 = 34936;
    pub const G_WITHOUT_A_THING_LINES: u32 = 34937;
    pub const G_SECOND_PERSON: u32 = 34938;
    pub const G_SECOND_PERSON_RE: u32 = 34939;
    pub const G__said_back: u32 = 34940;
    pub const G_respond: u32 = 34941;
}


/// The thing as it is said to the person: "my payslip" -> "your payslip".
pub fn _said_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    return Ok(rt::strip(&rt::method(&rt::g(n::G_SECOND_PERSON_RE), "sub", &[{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["m"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_m = a[0].clone();
    Ok(rt::index(&rt::g(n::G_SECOND_PERSON), &rt::method(&v_m, "group", &[V::Int(1)], &[])?)?)
}) }, { let o1 = v_thing.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } }], &[])?)?);
}
static SIG__said_back: rt::Sig = rt::Sig { name: "_said_back", params: &["thing"], positional: 1, vararg: false, kwarg: false };

/// The reply to a thing the person cannot follow, or None for every other line.
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_understood = V::Undef;
    let mut v_confusion = V::Undef;
    let mut v_clean = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_state = V::Undef;
    v_understood = { let o3 = rt::get(&v_memory, rt::k(K + 1 /* understood */))?; if rt::truthy(&o3) { o3 } else { V::dict(rt::Dict::default()) } };
    v_confusion = { let o5 = rt::get(&v_understood, rt::k(K + 2 /* confusion */))?; if rt::truthy(&o5) { o5 } else { V::dict(rt::Dict::default()) } };
    if !rt::truthy(&v_confusion) {
        return Ok(V::None);
    }
    v_clean = crate::compose::fallback::_matchable(&[v_text.clone()])?;
    if !rt::truthy(&crate::compose::hedge::only_a_shrug(&[v_text.clone(), v_memory.clone(), rt::g(crate::compose::hedge::n::G_MISREAD_AS_GOOD_NEWS)])?) {
        return Ok(V::None);
    }
    v_thing = self::_said_back(&[rt::get(&v_confusion, rt::k(K + 3 /* thing */))?])?;
    v_state = rt::b(B::random_getstate, &[], &[])?;
    let f6: Result<Option<V>, rt::Exc> = 't6: {
        if rt::truthy(&v_thing) {
            break 't6 Ok(Some(rt::tr!('t6, crate::compose::fallback_chain::_choose(&[V::list({ let mut l7: Vec<V> = Vec::new();
            for x8 in rt::tr!('t6, rt::iter(&rt::g(n::G_WITH_A_THING_LINES))) {
            let v_line = x8;
            l7.push(rt::tr!('t6, rt::method(&v_line, "format", &[], &[("thing", v_thing.clone())])));
            }
l7 }), v_memory.clone(), v_clean.clone(), V::None]))));
        }
        break 't6 Ok(Some(rt::tr!('t6, crate::compose::fallback_chain::_choose(&[rt::g(n::G_WITHOUT_A_THING_LINES), v_memory.clone(), v_clean.clone(), V::None]))));
        Ok(None)
    };
    let _ = rt::b(B::random_setstate, &[v_state.clone()], &[])?;
    match f6 {
    Ok(None) => {}
    Ok(Some(v)) => {
    return Ok(v);
    }
    Err(e) => {
    return Err(e);
    }
    }
    unreachable!();
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_fallback, rt::import_from(crate::compose::ID, "fallback")?);
    rt::gset(n::G_hedge, rt::import_from(crate::compose::ID, "hedge")?);
    rt::gset(n::G_PRIORITY, V::Int(-900));
    rt::gset(n::G_WITH_A_THING_LINES, rt::k(K + 4).clone());
    rt::gset(n::G_WITHOUT_A_THING_LINES, rt::k(K + 5).clone());
    rt::gset(n::G_SECOND_PERSON, rt::k(K + 6).clone());
    rt::gset(n::G_SECOND_PERSON_RE, rt::pattern(rt::k(K + 7 /* \\b(my|our|me|us|mine|ours)\\b */), &V::Int(0))?);
    rt::gset(n::G__said_back, rt::def(&SIG__said_back, vec![], self::_said_back));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
