//! Generated from `bot/knowledge/idioms.py` by tools/py2rs.py.
//!
//! Idioms: the everyday figures of speech, kept as one table and answered as language.
//!
//! The answers lane owns this domain, and it exists because an idiom is the one kind of line the
//! rest of the knowledge base reads word by word and gets wrong in the same shape every time:
//!
//!     i have my hands full this week   -> "A hand that has been sore for a week or more is usually
//!                                          a tendon or a strained muscle"   (sore-wrist-weeks)
//!     im pulling your leg              -> "A pulled thigh or calf muscle ..."  (sore-leg)
//!     its raining cats and dogs        -> "A cat and a dog - how long have they been with you?"
//!     im in the dark about it          -> "Leave a small warm light on ..."  (child-light-at-night)
//!     let me sleep on it               -> "An extra hour or two is usually the good call ..."
//!     its a piece of cake              -> a shrug
//!
//! None of those is a question about a hand, a leg, a cat, a light or a cake. The fix is the
//! ordinary one for this lane: the meaning is data, keyed by the phrase and not by the wording
//! around it, and one row per idiom answers every way of saying it - "what does X mean", "he said
//! X", "X", "why do people say X".
//!
//! The phrase is in both key groups on purpose. A row needs two covered positions to answer
//! (MIN_SCORE in lookup.py), and a phrase scores three: with the same phrase in both groups the row
//! scores six and wins over a body row that caught one of its words, without any avoid lists in the
//! modules that were answering these by accident.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 197;
const K: u32 = 33117;

/// Where this module keeps its names.
pub mod n {
    pub const G_entry: u32 = 17191;
    pub const G_ANSWERS: u32 = 17192;
    pub const G__IDIOMS: u32 = 17193;
    pub const G__LITERAL_NEIGHBOURS: u32 = 17194;
    pub const G__slug: u32 = 17195;
    pub const G__NOT_THE_EXPRESSION: u32 = 17196;
    pub const G__idiom: u32 = 17197;
    pub const G_ENTRIES: u32 = 17198;
}


pub fn _slug(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    return Ok(rt::method(rt::k(K + 0 /* - */), "join", &[rt::split(&rt::join(rt::k(K + 1 /*  */), { let mut l1: Vec<V> = Vec::new();
    for x2 in rt::iter(&v_phrase)? {
    let v_ch = x2;
    l1.push(if rt::truthy(&rt::method(&v_ch, "isalnum", &[], &[])?) { v_ch.clone() } else { rt::k(K + 2 /*   */).clone() });
    }
l1 })?)?], &[])?);
}
static SIG__slug: rt::Sig = rt::Sig { name: "_slug", params: &["phrase"], positional: 1, vararg: false, kwarg: false };

/// One idiom: the phrase in both key groups, so it scores six and beats a body row.
pub fn _idiom(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_row = a[0].clone();
    let mut v_phrase = V::Undef;
    let mut v_also = V::Undef;
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    let mut v_avoid = V::Undef;
    let p3_0 = rt::index(&v_row, &V::Int(0))?;
    let p3_1 = rt::index(&v_row, &V::Int(1))?;
    let p3_2 = rt::index(&v_row, &V::Int(2))?;
    v_phrase = p3_0;
    v_also = p3_1;
    v_said = p3_2;
    v_words = rt::add(&V::tuple(vec![v_phrase.clone()]), &V::tuple({ let mut l4: Vec<V> = Vec::new();
    for x5 in rt::iter(&v_also)? {
    let v_one = x5;
    if !!rt::eq(&v_one, &v_phrase) { continue; }
    l4.push(v_one.clone());
    }
l4 }))?;
    v_avoid = rt::add(&rt::add(&rt::g(n::G__NOT_THE_EXPRESSION), &rt::method(&rt::g(n::G__LITERAL_NEIGHBOURS), "get", &[v_phrase.clone(), rt::k(K + 3).clone()], &[])?)?, &if rt::gt(&V::int(rt::len(&v_row)?), &V::Int(3))? { rt::index(&v_row, &V::Int(3))? } else { rt::k(K + 3).clone() })?;
    return Ok(crate::knowledge::lookup::entry(&[rt::add(rt::k(K + 4 /* idiom- */), &self::_slug(&[v_phrase.clone()])?)?, V::tuple(vec![v_words.clone(), v_words.clone(), v_words.clone()]), v_said.clone(), v_avoid.clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
}
static SIG__idiom: rt::Sig = rt::Sig { name: "_idiom", params: &["row"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 5).clone());
    rt::gset(n::G__IDIOMS, rt::k(K + 6).clone());
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G__LITERAL_NEIGHBOURS, rt::k(K + 7).clone());
    rt::gset(n::G__slug, rt::def(&SIG__slug, vec![], self::_slug));
    rt::gset(n::G__NOT_THE_EXPRESSION, rt::k(K + 8).clone());
    rt::gset(n::G__idiom, rt::def(&SIG__idiom, vec![], self::_idiom));
    rt::gset(n::G_ENTRIES, V::list({ let mut l6: Vec<V> = Vec::new();
    for x7 in rt::iter(&rt::g_checked(n::G__IDIOMS, "_IDIOMS")?)? {
    let v_row = x7;
    l6.push(self::_idiom(&[v_row.clone()])?);
    }
l6 }));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    init_1()?;
    Ok(())
}
