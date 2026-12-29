//! Generated from `bot/knowledge/newborn.py` by tools/py2rs.py.
//!
//! The first fortnight with a newborn: the cord, going out, cluster feeding, the birth weight.
//!
//! These rows were built inside `bot/knowledge/family.py` and moved out here, unchanged, because that
//! file is at the publisher's 1 MiB ceiling: a file over it cannot be uploaded at all, so a change to
//! it has to make it smaller. The domain is the baby itself rather than the family in general - the
//! news, the cord stump, the first trip out, the evening that never ends, the weight at birth - and
//! every row stands down for the question that is really about a temperature, a feed, a nappy, a cot,
//! a jab or a name, which keeps its own card.
//!
//! The guard matters more than usual: `the-first-fortnight` is the fallback for the news and the age,
//! so it must take itself out of the running when the line is something else (a follow-up that names
//! nothing, an older baby, somebody else's baby) rather than answer "Congratulations" and leave the
//! real question with nothing.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 227;
const K: u32 = 39523;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 19404;
    pub const G_entry: u32 = 19405;
    pub const G_ANSWERS: u32 = 19406;
    pub const G_ENTRIES: u32 = 19407;
    pub const G__THE_FIRST_FORTNIGHT: u32 = 19408;
    pub const G__CORD: u32 = 19409;
    pub const G__OUT_AND_ABOUT: u32 = 19410;
    pub const G__CLUSTER_FEEDING: u32 = 19411;
    pub const G__BIRTH_WEIGHT: u32 = 19412;
    pub const G__WEIGHT_SAID: u32 = 19413;
    pub const G__DAYS_OLD: u32 = 19414;
    pub const G__WEEKS_OLD: u32 = 19415;
    pub const G__A_NEWBORN_WORD: u32 = 19416;
    pub const G__NOT_THE_FORTNIGHT: u32 = 19417;
    pub const G__the_line_said: u32 = 19418;
    pub const G__SOMEONE_ELSE_BABY: u32 = 19419;
    pub const G__the_line_is_the_news: u32 = 19420;
    pub const G__is_an_older_baby: u32 = 19421;
    pub const G__is_a_newborn: u32 = 19422;
    pub const G__a_birth_just_happened: u32 = 19423;
    pub const G__the_birth_weight: u32 = 19424;
}


/// The line's own words, lowercased: the reading rewrites some lines and the text is truest.
pub fn _the_line_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_field = V::Undef;
    let mut v_said = V::Undef;
    'l2: for x1 in rt::iter(rt::k(K + 0))? {
        v_field = x1;
        v_said = rt::get(&{ let o4 = v_understood.clone(); if rt::truthy(&o4) { o4 } else { V::dict(rt::Dict::default()) } }, &v_field)?;
        if (rt::isa(&v_said, &[B::str]) && rt::truthy(&rt::strip(&v_said)?)) {
            return Ok(rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&v_said)?)?], &[])?);
        }
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG__the_line_said: rt::Sig = rt::Sig { name: "_the_line_said", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Whether this line is the news of a new baby, or the age of one, and nothing else.
///
/// A guard rather than a check inside the reply: an entry whose reply returns None has already
/// won the line, so the card is gone and the question is left with no answer at all. A guard
/// takes the entry out of the running and the next card gets its turn, which is what "what
/// should i get them" after a birth needs.
pub fn _the_line_is_the_news(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = self::_the_line_said(&[v_understood.clone()])?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::b(B::re_search, &[rt::k(K + 3 /* \\b(?:she|he|they)\\s+(?:was|is|were|has been)\\b */).clone(), v_said.clone()], &[])?) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 4 /* \\b(?:my|our)\\b */).clone(), v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__SOMEONE_ELSE_BABY), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 5).clone(), v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_is_an_older_baby(&[v_said.clone()])?) {
        return Ok(V::Bool(false));
    }
    if { let mut r5 = false;
    'g5: for x6 in rt::iter(&rt::g(n::G__NOT_THE_FORTNIGHT))? {
    let v_word = x6;
    if rt::contains(&v_said, &v_word)? { r5 = true; break 'g5; }
    }
r5 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__the_line_is_the_news: rt::Sig = rt::Sig { name: "_the_line_is_the_news", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Whether the line gives the baby an age past the first fortnight.
///
/// The card this fences answers with the first fortnight - the cord, the first trip out, the
/// weight at birth - so "my baby is 3 weeks old" is past it: the fortnight's own answers read
/// as yesterday's news, and the stage and feeding cards have that line.
pub fn _is_an_older_baby(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_days = V::Undef;
    let mut v_weeks = V::Undef;
    v_days = rt::method(&rt::g(n::G__DAYS_OLD), "search", &[v_said.clone()], &[])?;
    if (rt::truthy(&v_days) && rt::gt(&rt::b(B::int, &[rt::method(&v_days, "group", &[V::Int(1)], &[])?], &[])?, &V::Int(14))?) {
        return Ok(V::Bool(true));
    }
    v_weeks = rt::method(&rt::g(n::G__WEEKS_OLD), "search", &[v_said.clone()], &[])?;
    if (rt::truthy(&v_weeks) && rt::gt(&rt::b(B::int, &[rt::method(&v_weeks, "group", &[V::Int(1)], &[])?], &[])?, &V::Int(2))?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::truthy(&rt::b(B::re_search, &[rt::k(K + 7 /* \\b(?:[2-9]|1[0-9]|2[0-4])\\s+months?\\s+old\\b */).clone(), v_said.clone()], &[])?) || rt::truthy(&rt::b(B::re_search, &[rt::k(K + 6 /* \\byears?\\s+old\\b */).clone(), v_said.clone()], &[])?))));
}
static SIG__is_an_older_baby: rt::Sig = rt::Sig { name: "_is_an_older_baby", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// Whether the line says an age in days, or in the first two weeks, for a baby.
pub fn _is_a_newborn(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_days = V::Undef;
    let mut v_weeks = V::Undef;
    v_days = rt::method(&rt::g(n::G__DAYS_OLD), "search", &[v_said.clone()], &[])?;
    if (rt::truthy(&v_days) && rt::le(&rt::b(B::int, &[rt::method(&v_days, "group", &[V::Int(1)], &[])?], &[])?, &V::Int(14))?) {
        return Ok(V::Bool(true));
    }
    v_weeks = rt::method(&rt::g(n::G__WEEKS_OLD), "search", &[v_said.clone()], &[])?;
    if (rt::truthy(&v_weeks) && rt::le(&rt::b(B::int, &[rt::method(&v_weeks, "group", &[V::Int(1)], &[])?], &[])?, &V::Int(2))?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG__is_a_newborn: rt::Sig = rt::Sig { name: "_is_a_newborn", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// Whether a baby was born in the line, or in the turn or two before it.
pub fn _a_birth_just_happened(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_turn = V::Undef;
    let _ = rt::import_from(crate::knowledge::family::ID, "_BIRTH_IN_THE_CHAT")?;
    v_said = V::list(vec![self::_the_line_said(&[v_understood.clone()])?]);
    'l9: for x7 in rt::iter(&if rt::isa(&v_memory, &[B::dict]) { rt::slice(&{ let o8 = rt::get(&v_memory, rt::k(K + 8 /* turns */))?; if rt::truthy(&o8) { o8 } else { V::list(vec![]) } }, &V::Int(-2), &V::None, &V::None)? } else { V::list(vec![]) })? {
        v_turn = x7;
        if rt::isa(&v_turn, &[B::dict]) {
            let _ = rt::method(&v_said, "append", &[rt::lower(&rt::str(&{ let o10 = rt::get(&v_turn, rt::k(K + 9 /* user */))?; if rt::truthy(&o10) { o10 } else { rt::k(K + 2 /*  */).clone() } }))?], &[])?;
        }
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(crate::knowledge::family::n::G__BIRTH_IN_THE_CHAT), "search", &[rt::method(rt::k(K + 1 /*   */), "join", &[v_said.clone()], &[])?], &[])?)));
}
static SIG__a_birth_just_happened: rt::Sig = rt::Sig { name: "_a_birth_just_happened", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The range a birth weight is normal in, for a weight said in a chat with a new baby.
pub fn _the_birth_weight(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_days = V::Undef;
    let mut v_weeks = V::Undef;
    v_said = self::_the_line_said(&[v_understood.clone()])?;
    if (!rt::truthy(&v_said) || !rt::truthy(&rt::method(&rt::g(n::G__WEIGHT_SAID), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::contains(&v_said, rt::k(K + 10 /* birth */))? || rt::contains(&v_said, rt::k(K + 11 /* at birth */))?) {
        return Ok(rt::g(n::G__BIRTH_WEIGHT));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__DAYS_OLD), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__WEEKS_OLD), "search", &[v_said.clone()], &[])?)) {
        v_days = rt::method(&rt::g(n::G__DAYS_OLD), "search", &[v_said.clone()], &[])?;
        v_weeks = rt::method(&rt::g(n::G__WEEKS_OLD), "search", &[v_said.clone()], &[])?;
        if ((rt::truthy(&v_days) && rt::gt(&rt::b(B::int, &[rt::method(&v_days, "group", &[V::Int(1)], &[])?], &[])?, &V::Int(21))?) || (rt::truthy(&v_weeks) && rt::gt(&rt::b(B::int, &[rt::method(&v_weeks, "group", &[V::Int(1)], &[])?], &[])?, &V::Int(6))?)) {
            return Ok(V::None);
        }
    }
    if !rt::truthy(&self::_a_birth_just_happened(&[v_memory.clone(), v_understood.clone()])?) {
        return Ok(V::None);
    }
    return Ok(rt::g(n::G__BIRTH_WEIGHT));
}
static SIG__the_birth_weight: rt::Sig = rt::Sig { name: "_the_birth_weight", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 12).clone());
    rt::gset(n::G_ENTRIES, V::list(vec![]));
    rt::gset(n::G__THE_FIRST_FORTNIGHT, rt::k(K + 13).clone());
    rt::gset(n::G__CORD, rt::k(K + 14).clone());
    rt::gset(n::G__OUT_AND_ABOUT, rt::k(K + 15).clone());
    rt::gset(n::G__CLUSTER_FEEDING, rt::k(K + 16).clone());
    rt::gset(n::G__BIRTH_WEIGHT, rt::k(K + 17).clone());
    rt::gset(n::G__WEIGHT_SAID, rt::pattern(rt::k(K + 18), &V::Int(2))?);
    rt::gset(n::G__DAYS_OLD, rt::pattern(rt::k(K + 19 /* \\b(\\d{1,2})\\s+days?\\s+old\\b */), &V::Int(2))?);
    rt::gset(n::G__WEEKS_OLD, rt::pattern(rt::k(K + 20 /* \\b(\\d{1,2})\\s+weeks?\\s+old\\b */), &V::Int(2))?);
    rt::gset(n::G__A_NEWBORN_WORD, rt::pattern(rt::k(K + 21), &V::Int(2))?);
    rt::gset(n::G__NOT_THE_FORTNIGHT, rt::k(K + 22).clone());
    rt::gset(n::G__the_line_said, rt::def(&SIG__the_line_said, vec![], self::_the_line_said));
    rt::gset(n::G__SOMEONE_ELSE_BABY, rt::pattern(rt::k(K + 23), &V::Int(2))?);
    rt::gset(n::G__the_line_is_the_news, rt::def(&SIG__the_line_is_the_news, vec![], self::_the_line_is_the_news));
    rt::gset(n::G__is_an_older_baby, rt::def(&SIG__is_an_older_baby, vec![], self::_is_an_older_baby));
    rt::gset(n::G__is_a_newborn, rt::def(&SIG__is_a_newborn, vec![], self::_is_a_newborn));
    rt::gset(n::G__a_birth_just_happened, rt::def(&SIG__a_birth_just_happened, vec![], self::_a_birth_just_happened));
    rt::gset(n::G__the_birth_weight, rt::def(&SIG__the_birth_weight, vec![], self::_the_birth_weight));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 24 /* a-cord-stump */).clone(), rt::k(K + 25).clone(), rt::g_checked(n::G__CORD, "_CORD")?, rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 26 /* a-newborn-out-and-about */).clone(), rt::k(K + 27).clone(), rt::g_checked(n::G__OUT_AND_ABOUT, "_OUT_AND_ABOUT")?, rt::k(K + 28).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 29 /* cluster-feeding */).clone(), rt::k(K + 30).clone(), rt::g_checked(n::G__CLUSTER_FEEDING, "_CLUSTER_FEEDING")?, rt::k(K + 31).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 32 /* a-birth-weight */).clone(), rt::k(K + 33).clone(), rt::g(n::G__the_birth_weight), rt::k(K + 34).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 35 /* the-first-fortnight */).clone(), rt::k(K + 36).clone(), rt::g_checked(n::G__THE_FIRST_FORTNIGHT, "_THE_FIRST_FORTNIGHT")?, rt::add(&rt::g_checked(n::G__NOT_THE_FORTNIGHT, "_NOT_THE_FORTNIGHT")?, rt::k(K + 37))?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_line_is_the_news), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
