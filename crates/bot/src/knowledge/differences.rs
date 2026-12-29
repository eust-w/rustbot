//! Generated from `bot/knowledge/differences.py` by tools/py2rs.py.
//!
//! Two everyday things side by side: "what is the difference between X and Y".
//!
//! People ask for the difference between two things more than almost any other shape of question -
//! butter or margarine, single or double cream, a counsellor or a therapist, a debit or a credit
//! card - and the knowledge base read those lines one word at a time. One of the two names was a
//! subject it knew and the other was not:
//!
//!     difference between butter and margarine   -> "Got it. Is there anything you'd like a hand with?"
//!     difference between a calorie and a kilojoule -> "I'm listening - say more if it helps."
//!     difference between double cream and single cream -> "Got it. Is there anything..."
//!     difference between a cold sore and a mouth ulcer -> the cold-and-flu answer
//!     difference between hay fever and a cold   -> the pet-allergy answer
//!     difference between a deposit and a holding deposit -> "Got it. Is there anything..."
//!
//! The cause is the shape, not the subjects. A row about butter answers "is butter better for
//! pastry" and a row about margarine answers "is margarine vegan", but a line that names both is
//! asking for the pair, and no single-subject row can answer it: whichever row wins tells you about
//! half the question, and the cold-and-flu row told a person with a mouth ulcer about sneezing.
//!
//! So the pairs are data, one row per pair, and the row is keyed by the two names and nothing else.
//! It answers only when the line names both - and only when the line is comparing them, because
//! "difference", "different", "versus", "vs", "compare", "compared" or "or" has to be in it too.
//! "my tablet won't connect to my laptop" names both and is not this question, and it is not
//! answered here.
//!
//! Names are in the key as whole phrases ("holding deposit", not "deposit"), so a pair with a
//! longer name wins over a pair that only shares a word with it.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 167;
const K: u32 = 20587;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 14088;
    pub const G_entry: u32 = 14089;
    pub const G_ANSWERS: u32 = 14090;
    pub const G__COMPARING: u32 = 14091;
    pub const G__PAIRS: u32 = 14092;
    pub const G__with_cream: u32 = 14093;
    pub const G__slug: u32 = 14094;
    pub const G__pair: u32 = 14095;
    pub const G_ENTRIES: u32 = 14096;
    pub const G__ABOUT_CREAM: u32 = 14097;
}


/// The line says cream somewhere: "single or double cream" is the same question as the pair,
/// and "single" and "double" on their own are far too common to key anything.
pub fn _with_cream(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(V::Bool(rt::contains(&rt::lower(&{ let o1 = rt::get(&{ let o3 = v_understood.clone(); if rt::truthy(&o3) { o3 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* clean */))?; if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } })?, rt::k(K + 2 /* cream */))?));
}
static SIG__with_cream: rt::Sig = rt::Sig { name: "_with_cream", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// A row id from the two names, so a duplicate pair shows up as a duplicate id.
pub fn _slug(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_name = a[0].clone();
    return Ok(rt::method(&rt::b(B::re_sub, &[rt::k(K + 3 /* [^a-z0-9]+ */).clone(), rt::k(K + 4 /* - */).clone(), rt::lower(&v_name)?], &[])?, "strip", &[rt::k(K + 4 /* - */).clone()], &[])?);
}
static SIG__slug: rt::Sig = rt::Sig { name: "_slug", params: &["name"], positional: 1, vararg: false, kwarg: false };

/// One pair: the two names as the two key groups, and only a comparing line reaches it.
pub fn _pair(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_row = a[0].clone();
    let mut v_first = V::Undef;
    let mut v_second = V::Undef;
    let mut v_said = V::Undef;
    let p4_0 = rt::index(&v_row, &V::Int(0))?;
    let p4_1 = rt::index(&v_row, &V::Int(1))?;
    let p4_2 = rt::index(&v_row, &V::Int(2))?;
    v_first = p4_0;
    v_second = p4_1;
    v_said = p4_2;
    return Ok(crate::knowledge::lookup::entry(&[rt::add(&rt::add(&rt::add(rt::k(K + 5 /* difference- */), &self::_slug(&[rt::index(&v_first, &V::Int(0))?])?)?, rt::k(K + 6 /* -and- */))?, &self::_slug(&[rt::index(&v_second, &V::Int(0))?])?)?, V::tuple(vec![rt::b(B::tuple, &[v_first.clone()], &[])?, rt::b(B::tuple, &[v_second.clone()], &[])?]), v_said.clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::g(n::G__COMPARING), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
}
static SIG__pair: rt::Sig = rt::Sig { name: "_pair", params: &["row"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 7).clone());
    rt::gset(n::G__COMPARING, rt::k(K + 8).clone());
    rt::gset(n::G__PAIRS, rt::k(K + 9).clone());
    rt::gset(n::G__with_cream, rt::def(&SIG__with_cream, vec![], self::_with_cream));
    rt::gset(n::G__slug, rt::def(&SIG__slug, vec![], self::_slug));
    rt::gset(n::G__pair, rt::def(&SIG__pair, vec![], self::_pair));
    rt::gset(n::G_ENTRIES, V::list({ let mut l5: Vec<V> = Vec::new();
    for x6 in rt::iter(&rt::g_checked(n::G__PAIRS, "_PAIRS")?)? {
    let v_row = x6;
    l5.push(self::_pair(&[v_row.clone()])?);
    }
l5 }));
    rt::gset(n::G__ABOUT_CREAM, rt::k(K + 10).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 11 /* difference-single-or-double-cream */).clone(), rt::k(K + 12).clone(), rt::g_checked(n::G__ABOUT_CREAM, "_ABOUT_CREAM")?, rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::g_checked(n::G__COMPARING, "_COMPARING")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__with_cream), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
