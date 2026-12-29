//! Generated from `bot/knowledge/phone_use.py` by tools/py2rs.py.
//!
//! A phone bought for what the person does with it.
//!
//! "i need a new phone" and then "i only use it for photos and calls" is one buying question, and the
//! use is the half of it that decides the answer: photos want storage and a decent camera, calls and
//! texts want the cheapest handset that still gets security updates. The transfer row in
//! `technology.py` keys "new phone" and "photos", so a use statement reached it and a person who had
//! not chosen a phone yet was told how to copy their data onto one.
//!
//! This is its own file rather than rows in `shopping.py` and `technology.py` because those two are
//! long and busy: a domain is one file with ENTRIES in it, and a use statement about a phone is not
//! the only row either of them needs. The key carries the use as a phrase ("use it for", "only use
//! it for") so it scores as the phrase it is against the transfer row's single word "photos", and
//! the guard below keeps it out of every line that is a move, a fault or a phone already in hand.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 244;
const K: u32 = 42528;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 20336;
    pub const G_entry: u32 = 20337;
    pub const G_ANSWERS: u32 = 20338;
    pub const G__PHOTOS: u32 = 20339;
    pub const G__CALLS: u32 = 20340;
    pub const G__PHONE_THING: u32 = 20341;
    pub const G__HEAVY: u32 = 20342;
    pub const G__NOT_A_USE: u32 = 20343;
    pub const G__A_BUYING_QUESTION: u32 = 20344;
    pub const G__the_use: u32 = 20345;
    pub const G__phone_words: u32 = 20346;
    pub const G__a_use: u32 = 20347;
    pub const G__phone_for_that_use: u32 = 20348;
    pub const G_ENTRIES: u32 = 20349;
}


/// The line as text: the reading carries it, and an entry only gets the dict.
pub fn _the_use(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(rt::str(&{ let o2 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o2) { o2 } else { { let o1 = rt::get(&v_understood, rt::k(K + 1 /* clean */))?; if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } } } }));
}
static SIG__the_use: rt::Sig = rt::Sig { name: "_the_use", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _phone_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__PHONE_THING), "search", &[v_line.clone()], &[])?)));
}
static SIG__phone_words: rt::Sig = rt::Sig { name: "_phone_words", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the line says what the phone is used for, rather than how to move or fix one.
pub fn _a_use(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_line = V::Undef;
    v_line = self::_the_use(&[v_understood.clone()])?;
    if !rt::truthy(&rt::strip(&v_line)?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__NOT_A_USE), "search", &[v_line.clone()], &[])?)));
}
static SIG__a_use: rt::Sig = rt::Sig { name: "_a_use", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The handset for what the line says the phone is used for, or None when it says no use.
pub fn _phone_for_that_use(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_before = V::Undef;
    let mut v_topic = V::Undef;
    let mut v_photos = V::Undef;
    let mut v_calls = V::Undef;
    let mut v_heavy = V::Undef;
    v_line = rt::lower(&self::_the_use(&[v_understood.clone()])?)?;
    v_before = rt::k(K + 0 /*  */).clone();
    if rt::isa(&v_memory, &[B::dict]) {
        v_topic = { let o4 = rt::get(&v_memory, rt::k(K + 3 /* topic */))?; if rt::truthy(&o4) { o4 } else { V::dict(rt::Dict::default()) } };
        if rt::isa(&v_topic, &[B::dict]) {
            v_before = rt::str(&{ let o6 = rt::get(&v_topic, rt::k(K + 2 /* text */))?; if rt::truthy(&o6) { o6 } else { { let o5 = rt::get(&v_topic, rt::k(K + 4 /* of */))?; if rt::truthy(&o5) { o5 } else { rt::k(K + 0 /*  */).clone() } } } });
        }
    }
    if (!rt::truthy(&self::_phone_words(&[v_line.clone()])?) && !rt::truthy(&self::_phone_words(&[v_before.clone()])?)) {
        return Ok(V::None);
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G__A_BUYING_QUESTION), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_BUYING_QUESTION), "search", &[v_before.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_photos = V::Bool(rt::truthy(&rt::method(&rt::g(n::G__PHOTOS), "search", &[v_line.clone()], &[])?));
    v_calls = V::Bool(rt::truthy(&rt::method(&rt::g(n::G__CALLS), "search", &[v_line.clone()], &[])?));
    v_heavy = V::Bool(rt::truthy(&rt::method(&rt::g(n::G__HEAVY), "search", &[v_line.clone()], &[])?));
    if !(rt::truthy(&v_photos) || rt::truthy(&v_calls) || rt::truthy(&v_heavy)) {
        return Ok(V::None);
    }
    if (rt::truthy(&v_photos) && !rt::truthy(&v_heavy)) {
        return Ok(rt::k(K + 5).clone());
    }
    if (rt::truthy(&v_calls) && !rt::truthy(&v_photos) && !rt::truthy(&v_heavy)) {
        return Ok(rt::k(K + 6).clone());
    }
    if (rt::truthy(&v_heavy) && !rt::truthy(&v_photos)) {
        return Ok(rt::k(K + 7).clone());
    }
    return Ok(rt::k(K + 8).clone());
}
static SIG__phone_for_that_use: rt::Sig = rt::Sig { name: "_phone_for_that_use", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 9).clone());
    rt::gset(n::G__PHOTOS, rt::pattern(rt::k(K + 10), &V::Int(2))?);
    rt::gset(n::G__CALLS, rt::pattern(rt::k(K + 11), &V::Int(2))?);
    rt::gset(n::G__PHONE_THING, rt::pattern(rt::k(K + 12 /* \\b(?:phone|phones|iphone|iphones|android|handset|mobiles?)\\b */), &V::Int(2))?);
    rt::gset(n::G__HEAVY, rt::pattern(rt::k(K + 13), &V::Int(2))?);
    rt::gset(n::G__NOT_A_USE, rt::pattern(rt::k(K + 14), &V::Int(2))?);
    rt::gset(n::G__A_BUYING_QUESTION, rt::pattern(rt::k(K + 15), &V::Int(2))?);
    rt::gset(n::G__the_use, rt::def(&SIG__the_use, vec![], self::_the_use));
    rt::gset(n::G__phone_words, rt::def(&SIG__phone_words, vec![], self::_phone_words));
    rt::gset(n::G__a_use, rt::def(&SIG__a_use, vec![], self::_a_use));
    rt::gset(n::G__phone_for_that_use, rt::def(&SIG__phone_for_that_use, vec![], self::_phone_for_that_use));
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 16 /* a-phone-for-that-use */).clone(), rt::k(K + 17).clone(), rt::g(n::G__phone_for_that_use), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(6), rt::k(K + 18).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_use), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
