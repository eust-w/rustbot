//! Generated from `bot/memory/a_year_of_birth.py` by tools/py2rs.py.
//!
//! A year of birth told in chat is the age, said the long way.
//!
//!     i was born in 1990
//!     how old am i          -> main: "You haven't told me your age yet."
//!
//! The store has always answered "how old am i" from the age it was told ("You told me you're 34"),
//! and it reads a figure after "i am" or "i'm". A year of birth is the same fact in other words, and
//! nothing read it: the person says when they were born, asks their age a turn later, and is told
//! they never said.
//!
//! So the year is filed as the age this chat would work out from it, and the store's own answer does
//! the rest - which is what the person hears in the wording the store already uses, not a second
//! voice saying the same thing in its own way.
//!
//! Only the person's own year is taken. Somebody else's ("my son was born in 2015") is a fact about a
//! person the store keeps, and the readers that answer "how old is my son" own it. A line that gives
//! both keeps them apart: "i was born in 1990 and im 35" leaves the age it states.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 287;
const K: u32 = 54906;

/// Where this module keeps its names.
pub mod n {
    pub const G_datetime: u32 = 23365;
    pub const G_re: u32 = 23366;
    pub const G_A_BIRTH_YEAR: u32 = 23367;
    pub const G__A_BORN: u32 = 23368;
    pub const G__SOMEONE_ELSE_BORN: u32 = 23369;
    pub const G__ALSO_AN_AGE: u32 = 23370;
    pub const G__today: u32 = 23371;
    pub const G__the_store: u32 = 23372;
    pub const G__a_slip: u32 = 23373;
    pub const G_reply: u32 = 23374;
    pub const G_observe: u32 = 23375;
}


pub fn _today(a: &[V]) -> R {
    let _depth = rt::enter()?;
    return Ok(rt::b(B::datetime_today, &[], &[])?);
}
static SIG__today: rt::Sig = rt::Sig { name: "_today", params: &[], positional: 0, vararg: false, kwarg: false };

pub fn _the_store(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let _ = rt::import_from(crate::memory::ID, "user")?;
    return Ok(crate::memory::user(&[v_memory.clone()])?);
}
static SIG__the_store: rt::Sig = rt::Sig { name: "_the_store", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the line is only the year of birth, with no ask after it.
pub fn _a_slip(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_rest = V::Undef;
    let mut v_born = V::Undef;
    v_rest = rt::strip(&rt::str(&{ let o1 = v_clean.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } }))?;
    v_born = rt::method(&rt::g(n::G__A_BORN), "search", &[v_rest.clone()], &[])?;
    if rt::truthy(&v_born) {
        v_rest = rt::strip(&rt::add(&rt::add(&rt::slice(&v_rest, &V::None, &rt::method(&v_born, "start", &[], &[])?, &V::None)?, rt::k(K + 1 /*   */))?, &rt::slice(&v_rest, &rt::method(&v_born, "end", &[], &[])?, &V::None, &V::None)?)?)?;
    }
    return Ok(V::Bool(!rt::truthy(&rt::b(B::re_search, &[rt::k(K + 2).clone(), v_rest.clone(), V::Int(2)], &[])?)));
}
static SIG__a_slip: rt::Sig = rt::Sig { name: "_a_slip", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The answer to a line that only says the year they were born, or None.
pub fn reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_year = V::Undef;
    let mut v_turned = V::Undef;
    let mut v_stated = V::Undef;
    v_said = rt::str(&{ let o2 = v_text.clone(); if rt::truthy(&o2) { o2 } else { rt::k(K + 0 /*  */).clone() } });
    if (!rt::truthy(&v_said) || !rt::truthy(&rt::method(&rt::g(n::G__A_BORN), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__SOMEONE_ELSE_BORN), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (!rt::truthy(&self::_a_slip(&[v_said.clone()])?) || rt::gt(&V::int(rt::len(&rt::split(&v_said)?)?), &V::Int(12))?) {
        return Ok(V::None);
    }
    v_year = rt::get(&v_memory, rt::k(K + 3 /* born_year */))?;
    let r3: Result<(), rt::Exc> = 't3: {
        v_year = rt::tr!('t3, rt::b(B::int, &[v_year.clone()], &[]));
        Ok(())
    };
    if let Err(e3) = r3 {
        if e3.is(&[rt::Kind::TypeError, rt::Kind::ValueError]) {
            return Ok(V::None);
        } else
        {
        return Err(e3);
        }
    }
    v_turned = rt::sub(&rt::getattr(&self::_today(&[])?, "year")?, &v_year)?;
    let r4: Result<(), rt::Exc> = 't4: {
        v_stated = rt::tr!('t4, rt::get(&rt::tr!('t4, self::_the_store(&[v_memory.clone()])), rt::k(K + 4 /* age */)));
        if (!rt::is_none(&v_stated) && { let c5_0 = V::Int(0); let c5_1 = rt::tr!('t4, rt::b(B::int, &[v_stated.clone()], &[])); rt::tr!('t4, rt::lt(&c5_0, &c5_1)) && { let c5_2 = V::Int(130); rt::tr!('t4, rt::lt(&c5_1, &c5_2)) } }) {
            v_turned = rt::tr!('t4, rt::b(B::int, &[v_stated.clone()], &[]));
        }
        Ok(())
    };
    if let Err(e4) = r4 {
        {
        }
    }
    if !{ let c6_0 = V::Int(0); let c6_1 = v_turned.clone(); rt::lt(&c6_0, &c6_1)? && { let c6_2 = V::Int(130); rt::lt(&c6_1, &c6_2)? } } {
        return Ok(V::None);
    }
    let _ = rt::import_from(crate::compose::ID, "pick")?;
    return Ok(crate::compose::pick(&[V::tuple({ let mut l7: Vec<V> = Vec::new();
    for x8 in rt::iter(&rt::g(n::G_A_BIRTH_YEAR))? {
    let v_line = x8;
    l7.push(rt::method(&v_line, "format", &[], &[("born", v_year.clone()), ("turned", v_turned.clone())])?);
    }
l7 }), v_memory.clone(), v_said.clone()])?);
}
static SIG_reply: rt::Sig = rt::Sig { name: "reply", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// File a year of birth the line gives about the person as the age it works out to.
pub fn observe(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_born = V::Undef;
    let mut v_year = V::Undef;
    let mut v_this_year = V::Undef;
    let mut v_turned = V::Undef;
    let mut v_facts = V::Undef;
    v_said = rt::str(&{ let o9 = v_text.clone(); if rt::truthy(&o9) { o9 } else { rt::k(K + 0 /*  */).clone() } });
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    v_born = rt::method(&rt::g(n::G__A_BORN), "search", &[v_said.clone()], &[])?;
    if (!rt::truthy(&v_born) || rt::truthy(&rt::method(&rt::g(n::G__SOMEONE_ELSE_BORN), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    let r10: Result<(), rt::Exc> = 't10: {
        v_year = rt::tr!('t10, rt::b(B::int, &[rt::tr!('t10, rt::method(&v_born, "group", &[V::Int(1)], &[]))], &[]));
        Ok(())
    };
    if let Err(e10) = r10 {
        if e10.is(&[rt::Kind::TypeError, rt::Kind::ValueError]) {
            return Ok(V::None);
        } else
        {
        return Err(e10);
        }
    }
    v_this_year = rt::getattr(&self::_today(&[])?, "year")?;
    if !{ let c11_0 = V::Int(1900); let c11_1 = v_year.clone(); rt::le(&c11_0, &c11_1)? && { let c11_2 = v_this_year.clone(); rt::le(&c11_1, &c11_2)? } } {
        return Ok(V::None);
    }
    let w12 = v_year.clone();
    rt::set_index(&v_memory, rt::k(K + 3 /* born_year */), w12)?;
    if rt::truthy(&rt::method(&rt::g(n::G__ALSO_AN_AGE), "search", &[v_said.clone()], &[])?) {
        return Ok(V::None);
    }
    v_turned = rt::sub(&v_this_year, &v_year)?;
    if !{ let c13_0 = V::Int(0); let c13_1 = v_turned.clone(); rt::lt(&c13_0, &c13_1)? && { let c13_2 = V::Int(130); rt::lt(&c13_1, &c13_2)? } } {
        return Ok(V::None);
    }
    let r14: Result<(), rt::Exc> = 't14: {
        v_facts = rt::tr!('t14, self::_the_store(&[v_memory.clone()]));
        Ok(())
    };
    if let Err(e14) = r14 {
        {
            return Ok(V::None);
        }
    }
    if rt::contains(&v_facts, rt::k(K + 4 /* age */))? {
        return Ok(V::None);
    }
    let _ = rt::import_from(crate::memory::ID, "remember")?;
    let _ = crate::memory::remember(&[v_memory.clone(), rt::k(K + 4 /* age */).clone(), v_turned.clone(), v_said.clone()])?;
    Ok(V::None)
}
static SIG_observe: rt::Sig = rt::Sig { name: "observe", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_A_BIRTH_YEAR, rt::k(K + 5).clone());
    rt::gset(n::G__A_BORN, rt::pattern(rt::k(K + 6), &V::Int(2))?);
    rt::gset(n::G__SOMEONE_ELSE_BORN, rt::pattern(rt::k(K + 7), &V::Int(2))?);
    rt::gset(n::G__ALSO_AN_AGE, rt::pattern(rt::k(K + 8), &V::Int(2))?);
    rt::gset(n::G__today, rt::def(&SIG__today, vec![], self::_today));
    rt::gset(n::G__the_store, rt::def(&SIG__the_store, vec![], self::_the_store));
    rt::gset(n::G__a_slip, rt::def(&SIG__a_slip, vec![], self::_a_slip));
    rt::gset(n::G_reply, rt::def(&SIG_reply, vec![], self::reply));
    rt::gset(n::G_observe, rt::def(&SIG_observe, vec![], self::observe));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
