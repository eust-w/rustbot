//! Generated from `bot/knowledge/quantity.py` by tools/py2rs.py.
//!
//! A figure with a unit on it is an amount, not a code.
//!
//! A degree class is written with a dot or a colon in it, and a phone writes "2:1" as "2 1", so the
//! knowledge base has to hold "2.1" and "2.2" as words of their own. A joint of meat weighing 2.2
//! kilos is then the same two characters: "the lamb is 2.2 kilos not 2" was answered with what a
//! degree passes at, in the middle of a slow roast.
//!
//! The understanding engine already reads a number and the unit it is counted in - "2.2 kilos" comes
//! back as a number of 2.2 with a unit of kg - so a card keyed on the digits alone can ask here and
//! stand down when a unit is on them.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 253;
const K: u32 = 43472;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 20694;
    pub const G_UNITS: u32 = 20695;
    pub const G_AFTER_A_FIGURE: u32 = 20696;
    pub const G_a_figure_with_a_unit: u32 = 20697;
}


/// True when the line counts something in a unit, so a figure is an amount, not a code.
pub fn a_figure_with_a_unit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_numbers = V::Undef;
    let mut v_number = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_body = V::Undef;
    v_numbers = { let o1 = rt::get(&{ let o3 = v_understood.clone(); if rt::truthy(&o3) { o3 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 0 /* numbers */))?; if rt::truthy(&o1) { o1 } else { V::list(vec![]) } };
    'l5: for x4 in rt::iter(&v_numbers)? {
        v_number = x4;
        if !rt::isa(&v_number, &[B::dict]) {
            continue 'l5;
        }
        v_unit = rt::lower(&rt::strip(&rt::str(&{ let o6 = rt::get(&v_number, rt::k(K + 2 /* unit */))?; if rt::truthy(&o6) { o6 } else { rt::k(K + 1 /*  */).clone() } }))?)?;
        if rt::contains(&rt::g(n::G_UNITS), &v_unit)? {
            return Ok(V::Bool(true));
        }
    }
    v_body = { let o13 = v_text.clone(); if rt::truthy(&o13) { o13 } else { rt::str(&{ let o10 = rt::get(&{ let o12 = v_understood.clone(); if rt::truthy(&o12) { o12 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* clean */))?; if rt::truthy(&o10) { o10 } else { { let o7 = rt::get(&{ let o9 = v_understood.clone(); if rt::truthy(&o9) { o9 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* text */))?; if rt::truthy(&o7) { o7 } else { rt::k(K + 1 /*  */).clone() } } } }) } };
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_AFTER_A_FIGURE), "search", &[v_body.clone()], &[])?)));
}
static SIG_a_figure_with_a_unit: rt::Sig = rt::Sig { name: "a_figure_with_a_unit", params: &["understood", "text"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_UNITS, rt::b(B::frozenset, &[rt::split(rt::k(K + 5))?], &[])?);
    rt::gset(n::G_AFTER_A_FIGURE, rt::pattern(rt::k(K + 6), &V::Int(2))?);
    rt::gset(n::G_a_figure_with_a_unit, rt::def(&SIG_a_figure_with_a_unit, vec![V::None, rt::k(K + 1 /*  */).clone()], self::a_figure_with_a_unit));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
