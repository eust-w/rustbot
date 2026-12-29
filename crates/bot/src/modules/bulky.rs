//! Generated from `bot/modules/bulky.py` by tools/py2rs.py.
//!
//! A thing too big for the bin is a bulky waste job, and the composer had nothing for it.
//!
//! "What do i do with old carpet" and "how do i get rid of an old trampoline" reached nothing: the
//! knowledge base has the mattress, the wardrobe, the washing machine and the paint tin, but not the
//! carpet or the trampoline, so the composer fell back to "I'm not sure about that one, sorry - I'd
//! rather not guess. A quick search online will get you a solid answer". The person is left holding
//! the thing and a search box.
//!
//! The answer is the same three routes any bulky thing takes: the council's bulky waste collection,
//! the recycling centre, or a charity that collects if the thing is still usable. The first step is
//! the one that makes it moveable - roll a carpet, take a wardrobe apart - and the fee is the
//! council's, so the reply says where to check it rather than inventing a number.
//!
//! This sits above the greeting band (PRIORITY -1000) and below every knowledge module, so it only
//! ever answers a line no entry reached. A mattress, a wardrobe, a washing machine and a tin of paint
//! keep their own answers. The thing can be in the line or in the line before it ("we are replacing
//! the carpet" / "what do i do with the old one"), because a pronoun names no thing on its own.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 434;
const K: u32 = 67225;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 33557;
    pub const G_PRIORITY: u32 = 33558;
    pub const G_FLOOR: u32 = 33559;
    pub const G_FURNITURE: u32 = 33560;
    pub const G_ELECTRICAL: u32 = 33561;
    pub const G_GARDEN: u32 = 33562;
    pub const G_DISPOSAL: u32 = 33563;
    pub const G_REPLACING: u32 = 33564;
    pub const G_FINISHED: u32 = 33565;
    pub const G_POINTING: u32 = 33566;
    pub const G_NOT_OURS: u32 = 33567;
    pub const G_KEEPS_ITS_ANSWER: u32 = 33568;
    pub const G__clean: u32 = 33569;
    pub const G__group: u32 = 33570;
    pub const G__the_thing: u32 = 33571;
    pub const G__reply: u32 = 33572;
    pub const G_respond: u32 = 33573;
}


pub fn _clean(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?);
}
static SIG__clean: rt::Sig = rt::Sig { name: "_clean", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn _group(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_name = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_found = V::Undef;
    'l3: for x2 in rt::iter(&V::tuple(vec![V::tuple(vec![rt::k(K + 2 /* floor */).clone(), rt::g(n::G_FLOOR)]), V::tuple(vec![rt::k(K + 3 /* furniture */).clone(), rt::g(n::G_FURNITURE)]), V::tuple(vec![rt::k(K + 4 /* electrical */).clone(), rt::g(n::G_ELECTRICAL)]), V::tuple(vec![rt::k(K + 5 /* garden */).clone(), rt::g(n::G_GARDEN)])]))? {
        let w4 = x2;
        let u4 = rt::unpack(&w4, 2)?;
        v_name = u4[0].clone();
        v_pattern = u4[1].clone();
        v_found = rt::method(&v_pattern, "search", &[v_text.clone()], &[])?;
        if rt::truthy(&v_found) {
            return Ok(V::tuple(vec![v_name.clone(), rt::lower(&rt::method(&v_found, "group", &[V::Int(0)], &[])?)?]));
        }
    }
    return Ok(rt::k(K + 6).clone());
}
static SIG__group: rt::Sig = rt::Sig { name: "_group", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The thing the line is about, from this line or the one before it.
pub fn _the_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_group = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_said = V::Undef;
    let w5 = self::_group(&[v_text.clone()])?;
    let u5 = rt::unpack(&w5, 2)?;
    v_group = u5[0].clone();
    v_thing = u5[1].clone();
    if rt::truthy(&v_thing) {
        return Ok(V::tuple(vec![v_group.clone(), v_thing.clone()]));
    }
    if (!rt::truthy(&rt::method(&rt::g(n::G_POINTING), "search", &[v_text.clone()], &[])?) || !rt::isa(&v_memory, &[B::dict])) {
        return Ok(rt::k(K + 6).clone());
    }
    v_turns = rt::get(&v_memory, rt::k(K + 7 /* turns */))?;
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(rt::k(K + 6).clone());
    }
    'l7: for x6 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_turns, &V::Int(-3), &V::None, &V::None)?], &[])?)? {
        v_said = x6;
        if !rt::isa(&v_said, &[B::dict]) {
            continue 'l7;
        }
        let w9 = self::_group(&[rt::str(&{ let o8 = rt::get(&v_said, rt::k(K + 8 /* user */))?; if rt::truthy(&o8) { o8 } else { rt::k(K + 1 /*  */).clone() } })])?;
        let u9 = rt::unpack(&w9, 2)?;
        v_group = u9[0].clone();
        v_thing = u9[1].clone();
        if rt::truthy(&v_thing) {
            return Ok(V::tuple(vec![v_group.clone(), v_thing.clone()]));
        }
    }
    return Ok(rt::k(K + 6).clone());
}
static SIG__the_thing: rt::Sig = rt::Sig { name: "_the_thing", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

pub fn _reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_group = a[0].clone();
    let mut v_thing = a[1].clone();
    if rt::eq_str(&v_group, "floor") {
        return Ok(rt::method(rt::k(K + 9), "format", &[v_thing.clone()], &[])?);
    }
    if rt::eq_str(&v_group, "furniture") {
        return Ok(rt::method(rt::k(K + 10), "format", &[v_thing.clone()], &[])?);
    }
    if rt::eq_str(&v_group, "electrical") {
        return Ok(rt::method(rt::k(K + 11), "format", &[v_thing.clone()], &[])?);
    }
    return Ok(rt::method(rt::k(K + 12), "format", &[v_thing.clone()], &[])?);
}
static SIG__reply: rt::Sig = rt::Sig { name: "_reply", params: &["group", "thing"], positional: 2, vararg: false, kwarg: false };

pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_group = V::Undef;
    let mut v_thing = V::Undef;
    v_clean = self::_clean(&[v_text.clone()])?;
    if !rt::truthy(&v_clean) {
        return Ok(V::None);
    }
    if (!rt::truthy(&rt::method(&rt::g(n::G_DISPOSAL), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_REPLACING), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_NOT_OURS), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_KEEPS_ITS_ANSWER), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    let w10 = self::_the_thing(&[v_clean.clone(), v_memory.clone()])?;
    let u10 = rt::unpack(&w10, 2)?;
    v_group = u10[0].clone();
    v_thing = u10[1].clone();
    if !rt::truthy(&v_thing) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_REPLACING), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_DISPOSAL), "search", &[v_clean.clone()], &[])?)) {
        if !rt::eq_str(&v_group, "floor") {
            return Ok(V::None);
        }
        return Ok(rt::k(K + 13).clone());
    }
    if (!rt::truthy(&rt::method(&rt::g(n::G_FINISHED), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_POINTING), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    return Ok(self::_reply(&[v_group.clone(), v_thing.clone()])?);
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_PRIORITY, V::Int(-999));
    rt::gset(n::G_FLOOR, rt::pattern(rt::k(K + 14), &V::Int(2))?);
    rt::gset(n::G_FURNITURE, rt::pattern(rt::k(K + 15), &V::Int(2))?);
    rt::gset(n::G_ELECTRICAL, rt::pattern(rt::k(K + 16), &V::Int(2))?);
    rt::gset(n::G_GARDEN, rt::pattern(rt::k(K + 17), &V::Int(2))?);
    rt::gset(n::G_DISPOSAL, rt::pattern(rt::k(K + 18), &V::Int(2))?);
    rt::gset(n::G_REPLACING, rt::pattern(rt::k(K + 19), &V::Int(2))?);
    rt::gset(n::G_FINISHED, rt::pattern(rt::k(K + 20), &V::Int(2))?);
    rt::gset(n::G_POINTING, rt::pattern(rt::k(K + 21 /* \\b(?:it|that|this|one|them|those|these)\\b */), &V::Int(2))?);
    rt::gset(n::G_NOT_OURS, rt::pattern(rt::k(K + 22), &V::Int(2))?);
    rt::gset(n::G_KEEPS_ITS_ANSWER, rt::pattern(rt::k(K + 23), &V::Int(2))?);
    rt::gset(n::G__clean, rt::def(&SIG__clean, vec![], self::_clean));
    rt::gset(n::G__group, rt::def(&SIG__group, vec![], self::_group));
    rt::gset(n::G__the_thing, rt::def(&SIG__the_thing, vec![], self::_the_thing));
    rt::gset(n::G__reply, rt::def(&SIG__reply, vec![], self::_reply));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
