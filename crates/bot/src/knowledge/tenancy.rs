//! Generated from `bot/knowledge/tenancy.py` by tools/py2rs.py.
//!
//! A tenancy is not a rent rise and not a manager: what a tenant can do about the landlord.
//!
//! The home-and-DIY rows answer the fault itself (the damp, the boiler, the repair letter) and the
//! money rows answer the rent, so a complaint about a landlord fell between them. On main:
//!
//!     i want to raise a complaint about my landlord        -> the section 13 rent-rise card
//!     i need to raise an issue with my landlord about ...  -> "Ask for a short private meeting"
//!
//! Two things were wrong, and both are fixed here rather than in the files that held the rows, so that
//! this is one file with one subject and no half of somebody else's file changes under them:
//!
//! 1. `money.py`'s rent-rise row keys on "landlord" and on the verb "raise" alone, and `work.py`'s
//!    raise-with-boss row keys on the verb too. "raise" is a verb whose object decides the question: a
//!    rent rise is a raise of the rent, and a complaint, a concern, an issue, an alarm, a glass, a
//!    voice, prices or funds are somebody else's question. A tenancy is not a manager either. The two
//!    fences below stand those rows down, the way `bot/knowledge/__init__.py` gives a whole domain a
//!    STANDS_ASIDE guard - a row that already has a guard of its own keeps it.
//! 2. The complaint itself had no card anywhere, so the line fell to an echo. It is a procedure with
//!    its own order - the letter and 14 days, the agent's free redress scheme, the council's housing
//!    team for a hazard, the deposit scheme, Shelter or Citizens Advice - and it is the row below.
//!
//! The file is a domain like any other: ENTRIES, keyed on who runs the tenancy and on the act of
//! complaining, and nothing keyed on a wording.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 273;
const K: u32 = 51090;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 21926;
    pub const G_entry: u32 = 21927;
    pub const G__NOT_A_RENT_RAISE: u32 = 21928;
    pub const G__A_TENANCY: u32 = 21929;
    pub const G__said: u32 = 21930;
    pub const G__a_raise_with_an_object: u32 = 21931;
    pub const G__a_tenancy_and_not_a_manager: u32 = 21932;
    pub const G__fence: u32 = 21933;
    pub const G_money: u32 = 21934;
    pub const G_work: u32 = 21935;
    pub const G_ENTRIES: u32 = 21936;
    pub const G_ANSWERS: u32 = 21937;
}


pub fn _said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_reading = V::Undef;
    if rt::isa(&v_understood, &[B::str]) {
        return Ok(rt::lower(&v_understood)?);
    }
    v_reading = { let o2 = v_understood.clone(); if rt::truthy(&o2) { o2 } else { V::dict(rt::Dict::default()) } };
    return Ok(rt::lower(&rt::str(&{ let o4 = rt::get(&v_reading, rt::k(K + 2 /* clean */))?; if rt::truthy(&o4) { o4 } else { { let o3 = rt::get(&v_reading, rt::k(K + 1 /* text */))?; if rt::truthy(&o3) { o3 } else { rt::k(K + 0 /*  */).clone() } } } }))?);
}
static SIG__said: rt::Sig = rt::Sig { name: "_said", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the raise is of something that is not the rent.
pub fn _a_raise_with_an_object(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__NOT_A_RENT_RAISE), "search", &[self::_said(&[v_understood.clone()])?], &[])?)));
}
static SIG__a_raise_with_an_object: rt::Sig = rt::Sig { name: "_a_raise_with_an_object", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the landlord in the line makes it a tenancy question, not a manager one.
pub fn _a_tenancy_and_not_a_manager(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__A_TENANCY), "search", &[self::_said(&[v_understood.clone()])?], &[])?)));
}
static SIG__a_tenancy_and_not_a_manager: rt::Sig = rt::Sig { name: "_a_tenancy_and_not_a_manager", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Give one row of another domain a guard, unless it already has one of its own.
pub fn _fence(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_modules = a[0].clone();
    let mut v_row_id = a[1].clone();
    let mut v_when = a[2].clone();
    let mut v_module = V::Undef;
    let mut v_row = V::Undef;
    'l6: for x5 in rt::iter(&v_modules)? {
        v_module = x5;
        'l9: for x7 in rt::iter(&{ let o8 = rt::b(B::getattr_, &[v_module.clone(), rt::k(K + 4 /* ENTRIES */).clone(), rt::k(K + 3).clone()], &[])?; if rt::truthy(&o8) { o8 } else { rt::k(K + 3).clone() } })? {
            v_row = x7;
            if (rt::eq(&rt::getattr(&v_row, "id")?, &v_row_id) && rt::is_none(&rt::b(B::getattr_, &[v_row.clone(), rt::k(K + 5 /* guard */).clone(), V::None], &[])?)) {
                let w10 = { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood", "when"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![V::Undef, v_when.clone()]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
                let _depth = rt::enter()?;
                let mut v_understood = a[0].clone();
                let mut v_when = a[1].clone();
                Ok(V::Bool(!rt::truthy(&rt::call(&v_when.clone(), &[v_understood.clone()], &[])?)))
}) };
                rt::setattr(&v_row, "guard", w10)?;
            }
        }
    }
    Ok(V::None)
}
static SIG__fence: rt::Sig = rt::Sig { name: "_fence", params: &["modules", "row_id", "when"], positional: 3, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G__NOT_A_RENT_RAISE, rt::pattern(rt::k(K + 6), &V::Int(2))?);
    rt::gset(n::G__A_TENANCY, rt::pattern(rt::k(K + 7), &V::Int(2))?);
    rt::gset(n::G__said, rt::def(&SIG__said, vec![], self::_said));
    rt::gset(n::G__a_raise_with_an_object, rt::def(&SIG__a_raise_with_an_object, vec![], self::_a_raise_with_an_object));
    rt::gset(n::G__a_tenancy_and_not_a_manager, rt::def(&SIG__a_tenancy_and_not_a_manager, vec![], self::_a_tenancy_and_not_a_manager));
    rt::gset(n::G__fence, rt::def(&SIG__fence, vec![], self::_fence));
    rt::gset(n::G_money, rt::import_from(crate::knowledge::ID, "money")?);
    rt::gset(n::G_work, rt::import_from(crate::knowledge::ID, "work")?);
    let _ = self::_fence(&[V::tuple(vec![V::Module(crate::knowledge::money::ID)]), rt::k(K + 8 /* rent-rise */).clone(), rt::g(n::G__a_raise_with_an_object)])?;
    let _ = self::_fence(&[V::tuple(vec![V::Module(crate::knowledge::work::ID)]), rt::k(K + 9 /* raise-with-boss */).clone(), rt::g(n::G__a_tenancy_and_not_a_manager)])?;
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 10 /* landlord-complaint */).clone(), rt::k(K + 11).clone(), rt::k(K + 12).clone(), rt::k(K + 13).clone(), V::Int(1), rt::k(K + 14).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    rt::gset(n::G_ANSWERS, rt::k(K + 15).clone());
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
