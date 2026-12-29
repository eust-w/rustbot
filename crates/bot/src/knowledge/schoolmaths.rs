//! Generated from `bot/knowledge/schoolmaths.py` by tools/py2rs.py.
//!
//! School maths: the method, when the question has no numbers in it.
//!
//! "How do i solve for x", "what is pythagoras theorem", "how do i use a protractor" name a method
//! and give nothing to work out, so the arithmetic answers in maths.py have nothing to do and these
//! used to be shrugs. Two of them had another subject's answer: a square root came back as a plant's
//! roots, and the angles of a triangle came back as whatever row held "work out".
//!
//! One row per method, keyed by what the person is asking about - the method's own name - with a
//! second group for the wording of the request, so "explain pythagoras", "how does pythagoras work"
//! and "what is the pythagoras theorem" are the same question. A sum with numbers in it is handled by
//! maths.py before this file is reached, which is why the square root of 144 is worked out rather
//! than explained.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 260;
const K: u32 = 43660;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 20801;
    pub const G_entry: u32 = 20802;
    pub const G_ANSWERS: u32 = 20803;
    pub const G__BRACKET_MATHS: u32 = 20804;
    pub const G__a_bracket_is_a_sum: u32 = 20805;
    pub const G_ENTRIES: u32 = 20806;
}


/// True when the line about a bracket is about the sum rather than the mark.
pub fn _a_bracket_is_a_sum(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_name = V::Undef;
    v_said = rt::k(K + 0 /*  */).clone();
    'l2: for x1 in rt::iter(rt::k(K + 1))? {
        v_name = x1;
        v_said = rt::str(&{ let o3 = rt::get(&{ let o5 = v_understood.clone(); if rt::truthy(&o5) { o5 } else { V::dict(rt::Dict::default()) } }, &v_name)?; if rt::truthy(&o3) { o3 } else { rt::k(K + 0 /*  */).clone() } });
        if rt::truthy(&v_said) {
            break 'l2;
        }
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__BRACKET_MATHS), "search", &[rt::lower(&v_said)?], &[])?)));
}
static SIG__a_bracket_is_a_sum: rt::Sig = rt::Sig { name: "_a_bracket_is_a_sum", params: &["understood"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 2).clone());
    rt::gset(n::G__BRACKET_MATHS, rt::pattern(rt::k(K + 3), &V::Int(64))?);
    rt::gset(n::G__a_bracket_is_a_sum, rt::def(&SIG__a_bracket_is_a_sum, vec![], self::_a_bracket_is_a_sum));
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 4 /* solve-for-x */).clone(), rt::k(K + 5).clone(), rt::k(K + 6).clone(), rt::k(K + 7).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 8 /* expand-brackets */).clone(), rt::k(K + 9).clone(), rt::k(K + 10).clone(), rt::k(K + 11).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_bracket_is_a_sum), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 12 /* long-multiply */).clone(), rt::k(K + 13).clone(), rt::k(K + 14).clone(), rt::k(K + 15).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 16 /* pythagoras */).clone(), rt::k(K + 17).clone(), rt::k(K + 18).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 19 /* protractor */).clone(), rt::k(K + 20).clone(), rt::k(K + 21).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 22 /* square-root-how */).clone(), rt::k(K + 23).clone(), rt::k(K + 24).clone(), rt::k(K + 25).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 26 /* decimal-to-percent */).clone(), rt::k(K + 27).clone(), rt::k(K + 28).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 29 /* counting-up-change */).clone(), rt::k(K + 30).clone(), rt::k(K + 31).clone(), rt::k(K + 32).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 33 /* tip-arithmetic */).clone(), rt::k(K + 34).clone(), rt::k(K + 35).clone(), rt::k(K + 36).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 37 /* percentage-change */).clone(), rt::k(K + 38).clone(), rt::k(K + 39).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 40 /* maths-from-scratch */).clone(), rt::k(K + 41).clone(), rt::k(K + 42).clone(), rt::k(K + 43).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
