//! Generated from `bot/knowledge/bake_faults.py` by tools/py2rs.py.
//!
//! The baking faults, kept apart from the rest of the cooking cards.
//!
//! A baking fault is the fault *and* the bake it happened in: a crack in a cheesecake is not a crack
//! in a macaron, a meringue that weeps is not a pastry that shrinks. `cooking.py` keeps the one entry
//! (`bake-fault`) that reaches the dispatcher below; the tables live here because that file sits on
//! the uploader's 1 MiB ceiling, and a card nobody can upload helps nobody.
//!
//! Nothing changed in the move: the same keys, the same paragraph per bake, and `_same` is the same
//! loose match the cooking cards use (eggs/egg, meringues/meringue).

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 133;
const K: u32 = 10411;

/// Where this module keeps its names.
pub mod n {
    pub const G__same: u32 = 11027;
    pub const G__BAKE_THING: u32 = 11028;
    pub const G__BAKE_FAULT: u32 = 11029;
    pub const G__bake_fault: u32 = 11030;
    pub const G__BAKE_FAULT_FAMILIES: u32 = 11031;
    pub const G__bake_always: u32 = 11032;
}


/// One word matches another loosely: eggs/egg, potatoes/potato, minced/mince.
pub fn _same(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_wanted = a[1].clone();
    return Ok({ let o3 = V::Bool(rt::truthy(&v_word)); if !rt::truthy(&o3) { o3 } else { { let o2 = V::Bool(rt::truthy(&v_wanted)); if !rt::truthy(&o2) { o2 } else { { let o1 = V::Bool(rt::eq(&v_word, &v_wanted)); if rt::truthy(&o1) { o1 } else { rt::method(&v_word, "startswith", &[v_wanted.clone()], &[])? } } } } } });
}
static SIG__same: rt::Sig = rt::Sig { name: "_same", params: &["word", "wanted"], positional: 2, vararg: false, kwarg: false };

/// Eight baking faults that came back as a shrug, each with its own cause and its own fix.
pub fn _bake_fault(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_said = V::Undef;
    let mut v_has = V::Undef;
    let mut v_says = V::Undef;
    let mut v_weeping = V::Undef;
    v_words = V::list({ let mut l4: Vec<V> = Vec::new();
    for x5 in rt::iter(&{ let o6 = rt::get(&v_understood, rt::k(K + 0 /* words */))?; if rt::truthy(&o6) { o6 } else { V::list(vec![]) } })? {
    let v_word = x5;
    l4.push(rt::lower(&rt::str(&v_word))?);
    }
l4 });
    v_said = rt::method(rt::k(K + 1 /*   */), "join", &[v_words.clone()], &[])?;
    v_has = { static SIG: rt::Sig = rt::Sig { name: "has", params: &[], positional: 0, vararg: true, kwarg: false }; let defaults = vec![]; let v_words = v_words.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_wanted = a[0].clone();
    return Ok(V::Bool({ let mut r7 = false;
    'g7: for x8 in rt::iter(&v_words)? {
    let v_word = x8;
    for x9 in rt::iter(&v_wanted)? {
    let v_want = x9;
    if rt::truthy(&self::_same(&[v_word.clone(), v_want.clone()])?) { r7 = true; break 'g7; }
    }
    }
r7 }));
}) };
    v_says = { static SIG: rt::Sig = rt::Sig { name: "says", params: &[], positional: 0, vararg: true, kwarg: false }; let defaults = vec![]; let v_said = v_said.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_phrases = a[0].clone();
    return Ok(V::Bool({ let mut r10 = false;
    'g10: for x11 in rt::iter(&v_phrases)? {
    let v_phrase = x11;
    if rt::contains(&v_said, &v_phrase)? { r10 = true; break 'g10; }
    }
r10 }));
}) };
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 2 /* cheesecake */).clone(), rt::k(K + 3 /* cheesecakes */).clone()], &[])?) {
        if rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 4 /* grainy */).clone(), rt::k(K + 5 /* gritty */).clone(), rt::k(K + 6 /* curdled */).clone()], &[])?) {
            return Ok(rt::k(K + 7).clone());
        }
        if rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 8 /* watery */).clone(), rt::k(K + 9 /* soggy */).clone(), rt::k(K + 10 /* set */).clone()], &[])?) {
            return Ok(rt::k(K + 11).clone());
        }
        return Ok(rt::k(K + 12).clone());
    }
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 13 /* ganache */).clone()], &[])?) {
        return Ok(rt::k(K + 14).clone());
    }
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 15 /* meringue */).clone(), rt::k(K + 16 /* meringues */).clone()], &[])?) {
        v_weeping = rt::k(K + 17).clone();
        if rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 18 /* weeping */).clone(), rt::k(K + 19 /* weeped */).clone(), rt::k(K + 20 /* weeps */).clone(), rt::k(K + 21 /* wept */).clone(), rt::k(K + 22 /* beading */).clone(), rt::k(K + 23 /* beaded */).clone(), rt::k(K + 24 /* beads */).clone(), rt::k(K + 5 /* gritty */).clone(), rt::k(K + 4 /* grainy */).clone()], &[])?) {
            return Ok(v_weeping.clone());
        }
        if rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 25 /* soft */).clone(), rt::k(K + 26 /* softened */).clone(), rt::k(K + 9 /* soggy */).clone(), rt::k(K + 27 /* sticky */).clone(), rt::k(K + 28 /* chewy */).clone(), rt::k(K + 29 /* floppy */).clone(), rt::k(K + 30 /* limp */).clone(), rt::k(K + 31 /* collapsed */).clone()], &[])?) {
            return Ok(rt::k(K + 32).clone());
        }
        return Ok(v_weeping.clone());
    }
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 33 /* macaron */).clone(), rt::k(K + 34 /* macarons */).clone()], &[])?) {
        if rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 35 /* hollow */).clone()], &[])?) {
            return Ok(rt::k(K + 36).clone());
        }
        if rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 25 /* soft */).clone(), rt::k(K + 26 /* softened */).clone(), rt::k(K + 37 /* softening */).clone(), rt::k(K + 9 /* soggy */).clone(), rt::k(K + 27 /* sticky */).clone(), rt::k(K + 28 /* chewy */).clone(), rt::k(K + 30 /* limp */).clone(), rt::k(K + 29 /* floppy */).clone(), rt::k(K + 31 /* collapsed */).clone(), rt::k(K + 38 /* sank */).clone()], &[])?) {
            return Ok(rt::k(K + 39).clone());
        }
        return Ok(rt::k(K + 40).clone());
    }
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 41 /* choux */).clone(), rt::k(K + 42 /* profiteroles */).clone(), rt::k(K + 43 /* profiterole */).clone(), rt::k(K + 44 /* eclairs */).clone(), rt::k(K + 45 /* eclair */).clone()], &[])?) {
        return Ok(rt::k(K + 46).clone());
    }
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 47 /* brownie */).clone(), rt::k(K + 48 /* brownies */).clone()], &[])?) {
        return Ok(rt::k(K + 49).clone());
    }
    if (rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 50 /* pastry */).clone(), rt::k(K + 51 /* tart */).clone(), rt::k(K + 52 /* tarts */).clone(), rt::k(K + 53 /* pie */).clone()], &[])?) || rt::truthy(&rt::call(&v_says.clone(), &[rt::k(K + 54 /* pie crust */).clone(), rt::k(K + 55 /* pie shell */).clone(), rt::k(K + 56 /* pastry case */).clone()], &[])?)) {
        if rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 25 /* soft */).clone(), rt::k(K + 26 /* softened */).clone(), rt::k(K + 9 /* soggy */).clone(), rt::k(K + 27 /* sticky */).clone(), rt::k(K + 57 /* greasy */).clone(), rt::k(K + 58 /* wet */).clone(), rt::k(K + 30 /* limp */).clone()], &[])?) {
            return Ok(rt::k(K + 59).clone());
        }
        if (rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 60 /* crack */).clone(), rt::k(K + 61 /* cracked */).clone(), rt::k(K + 62 /* cracks */).clone()], &[])?) && !rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 63 /* shrank */).clone(), rt::k(K + 64 /* shrunk */).clone(), rt::k(K + 65 /* shrinking */).clone()], &[])?)) {
            return Ok(rt::k(K + 66 /*  */).clone());
        }
        return Ok(rt::k(K + 67).clone());
    }
    if (rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 68 /* cake mixture */).clone(), rt::k(K + 69 /* cake batter */).clone(), rt::k(K + 70 /* sponge mixture */).clone()], &[])?) || rt::truthy(&rt::call(&v_says.clone(), &[rt::k(K + 68 /* cake mixture */).clone(), rt::k(K + 69 /* cake batter */).clone()], &[])?)) {
        return Ok(rt::k(K + 71).clone());
    }
    return Ok(rt::k(K + 66 /*  */).clone());
}
static SIG__bake_fault: rt::Sig = rt::Sig { name: "_bake_fault", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The cause and the next-time fix for the fault in "everything i bake comes out ...".
pub fn _bake_always(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_line = V::Undef;
    let mut v_both = V::Undef;
    let mut v_words = V::Undef;
    let mut v_cause = V::Undef;
    let mut v_fix = V::Undef;
    let mut v__use = V::Undef;
    v_said = rt::join(rt::k(K + 1 /*   */), { let mut l12: Vec<V> = Vec::new();
    for x13 in rt::iter(&{ let o14 = rt::get(&{ let o16 = v_understood.clone(); if rt::truthy(&o16) { o16 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 0 /* words */))?; if rt::truthy(&o14) { o14 } else { V::list(vec![]) } })? {
    let v_word = x13;
    l12.push(rt::lower(&rt::str(&v_word))?);
    }
l12 })?;
    v_line = rt::lower(&rt::str(&{ let o20 = rt::get(&{ let o22 = v_understood.clone(); if rt::truthy(&o22) { o22 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 73 /* text */))?; if rt::truthy(&o20) { o20 } else { { let o17 = rt::get(&{ let o19 = v_understood.clone(); if rt::truthy(&o19) { o19 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 72 /* clean */))?; if rt::truthy(&o17) { o17 } else { rt::k(K + 66 /*  */).clone() } } } }))?;
    v_both = rt::add(&rt::add(&v_said, rt::k(K + 1 /*   */))?, &v_line)?;
    'l24: for x23 in rt::iter(&rt::g(n::G__BAKE_FAULT_FAMILIES))? {
        let w25 = x23;
        let u25 = rt::unpack(&w25, 4)?;
        v_words = u25[0].clone();
        v_cause = u25[1].clone();
        v_fix = u25[2].clone();
        v__use = u25[3].clone();
        if { let mut r26 = false;
        'g26: for x27 in rt::iter(&v_words)? {
        let v_word = x27;
        if rt::contains(&v_both, &v_word)? { r26 = true; break 'g26; }
        }
r26 } {
            return Ok(rt::rem(rt::k(K + 74 /* %s. Next time: %s. */), &V::tuple(vec![v_cause.clone(), v_fix.clone()]))?);
        }
    }
    return Ok(rt::k(K + 66 /*  */).clone());
}
static SIG__bake_always: rt::Sig = rt::Sig { name: "_bake_always", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G__same, rt::def(&SIG__same, vec![], self::_same));
    rt::gset(n::G__BAKE_THING, rt::k(K + 75).clone());
    rt::gset(n::G__BAKE_FAULT, rt::k(K + 76).clone());
    rt::gset(n::G__bake_fault, rt::def(&SIG__bake_fault, vec![], self::_bake_fault));
    rt::gset(n::G__BAKE_FAULT_FAMILIES, rt::k(K + 77).clone());
    rt::gset(n::G__bake_always, rt::def(&SIG__bake_always, vec![], self::_bake_always));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
