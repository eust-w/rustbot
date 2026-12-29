//! Generated from `bot/knowledge/icing.py` by tools/py2rs.py.
//!
//! The icing on a cake: how long it keeps, where to keep it, and whether it freezes.
//!
//! The commonest question about a frosting is not how to make one - it is whether it can be made
//! tomorrow, whether it survives the fridge and what to do with what is left. Every one of those is
//! a keeping question about the icing, and the icing is a subject of its own: buttercream is not the
//! cake, and the numbers are different (a cake keeps 3 days in a tin; a buttercream keeps 3 to 4 days
//! in a tub in the fridge and 2 months in the freezer).
//!
//! Why a domain of its own: "frost" is the first four letters of "frosting", and a short key word
//! matches the start of a longer line word so that "friend" reaches "friends". That made the icing
//! the wrong kind of frost in three tables at once - the garden's frost cover answered "how do i
//! store the frosting", the freezer's defrost card answered "can i keep the frosting in the fridge",
//! and the general cooked-food keeping table answered "how long does frosting last in the fridge".
//! Each of those rows can be fenced in its own file, and each fence then has to be repeated for the
//! next row added beside it. Naming the icing as its own subject here is the one change that gives
//! the icing question an answer of its own, whichever of those rows is next to take the words.
//!
//! The ask words are the keeping words and never the icing itself, so one row answers all of the
//! phrasings: "how long does the icing last", "can i keep the frosting in the fridge", "should
//! buttercream be kept in the fridge", "does the ganache freeze", "can i make the icing the day
//! before". The bag of icing sugar in the cupboard is not an icing on a cake, and sugar paste and
//! royal icing set rather than keep soft, so each has its own row or its own fence.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 196;
const K: u32 = 33104;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 17181;
    pub const G_entry: u32 = 17182;
    pub const G_ANSWERS: u32 = 17183;
    pub const G_ICING: u32 = 17184;
    pub const G_ICING_KEEP: u32 = 17185;
    pub const G__FROSTING_UP: u32 = 17186;
    pub const G__not_a_freezer_frosting_up: u32 = 17187;
    pub const G_NOT_THE_ICING: u32 = 17188;
    pub const G_SET_ICING: u32 = 17189;
    pub const G_ENTRIES: u32 = 17190;
}


/// False when the line is a freezer frosting up rather than an icing being kept.
pub fn _not_a_freezer_frosting_up(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_line = V::Undef;
    v_line = { let o2 = rt::get(&v_understood, rt::k(K + 2 /* clean */))?; if rt::truthy(&o2) { o2 } else { { let o1 = rt::get(&v_understood, rt::k(K + 1 /* text */))?; if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } } } };
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__FROSTING_UP), "search", &[v_line.clone()], &[])?)));
}
static SIG__not_a_freezer_frosting_up: rt::Sig = rt::Sig { name: "_not_a_freezer_frosting_up", params: &["understood"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 3).clone());
    rt::gset(n::G_ICING, rt::k(K + 4).clone());
    rt::gset(n::G_ICING_KEEP, rt::k(K + 5).clone());
    rt::gset(n::G__FROSTING_UP, rt::pattern(rt::k(K + 6 /* \\b(?:frosting|frosted|icing|iced) up\\b|\\bice building up\\b */), &V::Int(2))?);
    rt::gset(n::G__not_a_freezer_frosting_up, rt::def(&SIG__not_a_freezer_frosting_up, vec![], self::_not_a_freezer_frosting_up));
    rt::gset(n::G_NOT_THE_ICING, rt::k(K + 7).clone());
    rt::gset(n::G_SET_ICING, rt::k(K + 8).clone());
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 9 /* icing-keeps */).clone(), V::tuple(vec![rt::g_checked(n::G_ICING, "ICING")?, rt::g_checked(n::G_ICING_KEEP, "ICING_KEEP")?]), rt::k(K + 10).clone(), rt::g_checked(n::G_NOT_THE_ICING, "NOT_THE_ICING")?, V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_a_freezer_frosting_up), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 11 /* icing-that-sets */).clone(), V::tuple(vec![rt::g_checked(n::G_SET_ICING, "SET_ICING")?, rt::g_checked(n::G_ICING_KEEP, "ICING_KEEP")?]), rt::k(K + 12).clone(), rt::g_checked(n::G_NOT_THE_ICING, "NOT_THE_ICING")?, V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
