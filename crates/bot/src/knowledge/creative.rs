//! Generated from `bot/knowledge/creative.py` by tools/py2rs.py.
//!
//! Writing craft: why a draft feels flat, and how to get a story moving.
//!
//! The verse requests are already answered (`bot/knowledge/entertainment.py` has the poem, limerick,
//! haiku and rhyme tables), so nothing here writes anything for you. What was still a shrug is the
//! craft question underneath: "how do i make my writing less boring" came back as "I'd rather not
//! guess", and "how do i start a story" got a sample story rather than the thing that makes one run.
//!
//! Two entries only, both about the writing rather than the subject, and both pass (return None) on
//! anything that names a subject to write about, so entertainment.py keeps every verse request.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 161;
const K: u32 = 20362;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 13953;
    pub const G_entry: u32 = 13954;
    pub const G_ANSWERS: u32 = 13955;
    pub const G__story: u32 = 13956;
    pub const G__prose: u32 = 13957;
    pub const G__naming: u32 = 13958;
    pub const G__THE_METHOD: u32 = 13959;
    pub const G__COSTUME_TIPS: u32 = 13960;
    pub const G__costume_word: u32 = 13961;
    pub const G__COSTUME_MAKING: u32 = 13962;
    pub const G__making_a_costume: u32 = 13963;
    pub const G__a_costume: u32 = 13964;
    pub const G_ENTRIES: u32 = 13965;
}


/// A story that holds up: the engine, and what makes a detail believable.
pub fn _story(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    return Ok(rt::k(K + 0).clone());
}
static SIG__story: rt::Sig = rt::Sig { name: "_story", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// How to make flat writing less flat, in the order that changes the most per minute.
pub fn _prose(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    return Ok(rt::k(K + 1).clone());
}
static SIG__prose: rt::Sig = rt::Sig { name: "_prose", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A name for a shop, a band, a stall: the method, with the examples that show it.
pub fn _naming(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    return Ok(rt::k(K + 2).clone());
}
static SIG__naming: rt::Sig = rt::Sig { name: "_naming", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The tip for the character the line names, or "" when it names none of them.
pub fn _costume_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_tip = V::Undef;
    let mut v_word = V::Undef;
    'l2: for x1 in rt::iter(&rt::g(n::G__COSTUME_TIPS))? {
        let w3 = x1;
        let u3 = rt::unpack(&w3, 2)?;
        v_words = u3[0].clone();
        v_tip = u3[1].clone();
        'l5: for x4 in rt::iter(&v_words)? {
            v_word = x4;
            if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 3 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 3 /* \\b */))?, v_line.clone()], &[])?) {
                return Ok(v_tip.clone());
            }
        }
    }
    return Ok(rt::k(K + 4 /*  */).clone());
}
static SIG__costume_word: rt::Sig = rt::Sig { name: "_costume_word", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// Whether the line asks for a costume to be made or worn, not for what to do that day.
pub fn _making_a_costume(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_line = V::Undef;
    v_line = { let o9 = rt::get(&{ let o11 = v_understood.clone(); if rt::truthy(&o11) { o11 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o9) { o9 } else { { let o6 = rt::get(&{ let o8 = v_understood.clone(); if rt::truthy(&o8) { o8 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* text */))?; if rt::truthy(&o6) { o6 } else { rt::k(K + 4 /*  */).clone() } } } };
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__COSTUME_MAKING), "search", &[rt::str(&v_line)], &[])?)));
}
static SIG__making_a_costume: rt::Sig = rt::Sig { name: "_making_a_costume", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// How to make a costume at home: the method, then the character if the line names one.
pub fn _a_costume(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_tip = V::Undef;
    v_line = rt::lower(&rt::str(&{ let o13 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o13) { o13 } else { { let o12 = rt::get(&v_understood, rt::k(K + 5 /* text */))?; if rt::truthy(&o12) { o12 } else { rt::k(K + 4 /*  */).clone() } } } }))?;
    v_tip = self::_costume_word(&[v_line.clone()])?;
    if rt::truthy(&v_tip) {
        return Ok(rt::add(&rt::add(&rt::g(n::G__THE_METHOD), rt::k(K + 7 /*   */))?, &v_tip)?);
    }
    return Ok(rt::g(n::G__THE_METHOD));
}
static SIG__a_costume: rt::Sig = rt::Sig { name: "_a_costume", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 8).clone());
    rt::gset(n::G__story, rt::def(&SIG__story, vec![], self::_story));
    rt::gset(n::G__prose, rt::def(&SIG__prose, vec![], self::_prose));
    rt::gset(n::G__naming, rt::def(&SIG__naming, vec![], self::_naming));
    rt::gset(n::G__THE_METHOD, rt::k(K + 9).clone());
    rt::gset(n::G__COSTUME_TIPS, rt::k(K + 10).clone());
    rt::gset(n::G__costume_word, rt::def(&SIG__costume_word, vec![], self::_costume_word));
    rt::gset(n::G__COSTUME_MAKING, rt::pattern(rt::k(K + 11), &V::Int(2))?);
    rt::gset(n::G__making_a_costume, rt::def(&SIG__making_a_costume, vec![], self::_making_a_costume));
    rt::gset(n::G__a_costume, rt::def(&SIG__a_costume, vec![], self::_a_costume));
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 12 /* story-craft */).clone(), rt::k(K + 13).clone(), rt::g(n::G__story), rt::k(K + 14).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 15 /* make-writing-better */).clone(), rt::k(K + 16).clone(), rt::g(n::G__prose), rt::k(K + 17).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 18 /* name-a-business */).clone(), rt::k(K + 19).clone(), rt::g(n::G__naming), rt::k(K + 20).clone(), V::Int(1), rt::k(K + 21).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 22 /* a-costume-at-home */).clone(), rt::k(K + 23).clone(), rt::g(n::G__a_costume), rt::k(K + 24).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__making_a_costume), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
