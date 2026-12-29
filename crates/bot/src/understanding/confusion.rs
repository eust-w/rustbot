//! Generated from `bot/understanding/confusion.py` by tools/py2rs.py.
//!
//! The thing a line says it cannot follow: "the instructions are confusing".
//!
//! Read once per turn for every module, from `bot/understanding/__init__.py`. It is a reading of its
//! own with its own words and shapes - which thing the line names, and how it says it - so it lives
//! here rather than at the end of kinds.py.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 519;
const K: u32 = 73817;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 39455;
    pub const G_DENY_BEFORE: u32 = 39456;
    pub const G_CONFUSION_A_THING: u32 = 39457;
    pub const G_CONFUSION_CUT: u32 = 39458;
    pub const G_CONFUSION_TRAILING: u32 = 39459;
    pub const G_CONFUSION_SAID_OF_A_THING: u32 = 39460;
    pub const G_CONFUSION_POINTS_AT_NOTHING: u32 = 39461;
    pub const G_CONFUSION_CANNOT_FOLLOW: u32 = 39462;
    pub const G_CONFUSION_BY_A_THING: u32 = 39463;
    pub const G_CONFUSION_HARD_TO: u32 = 39464;
    pub const G_CONFUSION_HEAD_NOR_TAIL: u32 = 39465;
    pub const G_CONFUSION_MAKES_NO_SENSE: u32 = 39466;
    pub const G_CONFUSION_HEAD_SPINNING: u32 = 39467;
    pub const G_CONFUSION_HELPER_NOT: u32 = 39468;
    pub const G__a_confusion_ruled_out: u32 = 39469;
    pub const G__a_thing_trimmed: u32 = 39470;
    pub const G_confusion_of: u32 = 39471;
}


/// True when the words in front of the cue rule it out ("im not confused about the manual").
pub fn _a_confusion_ruled_out(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_before_cue = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_DENY_BEFORE), "search", &[rt::method(&rt::g(n::G_CONFUSION_HELPER_NOT), "sub", &[rt::k(K + 0 /*  */).clone(), v_before_cue.clone()], &[])?], &[])?)));
}
static SIG__a_confusion_ruled_out: rt::Sig = rt::Sig { name: "_a_confusion_ruled_out", params: &["before_cue"], positional: 1, vararg: false, kwarg: false };

/// The thing itself: up to where it is joined to something else, then trimmed of little words.
///
/// "the instructions for the new boiler" is the instructions, and "this" or "it" on its own names
/// nothing to ask about.
pub fn _a_thing_trimmed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    v_words = V::list(vec![]);
    'l3: for x1 in rt::iter(&rt::split(&{ let o2 = v_thing.clone(); if rt::truthy(&o2) { o2 } else { rt::k(K + 0 /*  */).clone() } })?)? {
        v_word = x1;
        if rt::contains(&rt::g(n::G_CONFUSION_CUT), &v_word)? {
            break 'l3;
        }
        let _ = rt::method(&v_words, "append", &[v_word.clone()], &[])?;
    }
    'l4: loop {
        if !(rt::truthy(&v_words) && rt::contains(&rt::g(n::G_CONFUSION_TRAILING), &rt::index(&v_words, &V::Int(-1))?)?) { break 'l4; }
        let _ = rt::method(&v_words, "pop", &[], &[])?;
    }
    if (rt::lt(&V::int(rt::len(&v_words)?), &V::Int(2))? || !{ let mut r5 = false;
    'g5: for x6 in rt::iter(&rt::slice(&v_words, &V::Int(1), &V::None, &V::None)?)? {
    let v_word = x6;
    if !rt::contains(&rt::g(n::G_CONFUSION_TRAILING), &v_word)? { r5 = true; break 'g5; }
    }
r5 }) {
        return Ok(V::None);
    }
    return Ok(rt::method(rt::k(K + 1 /*   */), "join", &[v_words.clone()], &[])?);
}
static SIG__a_thing_trimmed: rt::Sig = rt::Sig { name: "_a_thing_trimmed", params: &["thing"], positional: 1, vararg: false, kwarg: false };

/// The thing the line says it cannot follow, as {"shape", "thing"}, or None.
///
/// `shape` says how the line said it - `said_of_a_thing` ("the instructions are confusing"),
/// `cannot_follow` ("i cant follow the recipe"), `by_a_thing` ("im baffled by my payslip"),
/// `head_spinning` ("my head is spinning with all this") or `nothing_named` ("this is so
/// confusing") - and `thing` is the thing itself, or None when the line named none.
///
/// None for a line that rules it out ("im not confused", "the instructions are not confusing"),
/// for someone else's trouble ("my son cant follow the instructions"), and for every line with no
/// thing that will not go in, which is what keeps "i dont understand why shes angry" (a question
/// about her) and "im confused" (the state, nothing named) where they were.
pub fn confusion_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_clause = V::Undef;
    let mut v_found = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_shape = V::Undef;
    let mut v_before_cue = V::Undef;
    let mut v_thing = V::Undef;
    'l11: for x7 in rt::iter(&V::list({ let mut l8: Vec<V> = Vec::new();
    for x9 in rt::iter(&rt::method(&rt::str(&{ let o10 = rt::get(&v_line, rt::k(K + 2 /* norm_text */))?; if rt::truthy(&o10) { o10 } else { rt::k(K + 0 /*  */).clone() } }), "split", &[rt::k(K + 3 /* | */).clone()], &[])?)? {
    let v_part = x9;
    l8.push(rt::strip(&v_part)?);
    }
l8 }))? {
        v_clause = x7;
        if !rt::truthy(&v_clause) {
            continue 'l11;
        }
        v_found = rt::method(&rt::g(n::G_CONFUSION_POINTS_AT_NOTHING), "search", &[v_clause.clone()], &[])?;
        if rt::truthy(&v_found) {
            return Ok({ let mut d12 = rt::Dict::default();
rt::dict_put(&mut d12, rt::k(K + 4 /* shape */).clone(), rt::k(K + 5 /* nothing_named */).clone())?;
rt::dict_put(&mut d12, rt::k(K + 6 /* thing */).clone(), V::None)?;
V::dict(d12) });
        }
        'l14: for x13 in rt::iter(&V::tuple(vec![V::tuple(vec![rt::g(n::G_CONFUSION_HARD_TO), rt::k(K + 7 /* hard_to */).clone()]), V::tuple(vec![rt::g(n::G_CONFUSION_SAID_OF_A_THING), rt::k(K + 8 /* said_of_a_thing */).clone()]), V::tuple(vec![rt::g(n::G_CONFUSION_MAKES_NO_SENSE), rt::k(K + 8 /* said_of_a_thing */).clone()]), V::tuple(vec![rt::g(n::G_CONFUSION_CANNOT_FOLLOW), rt::k(K + 9 /* cannot_follow */).clone()]), V::tuple(vec![rt::g(n::G_CONFUSION_HEAD_NOR_TAIL), rt::k(K + 9 /* cannot_follow */).clone()]), V::tuple(vec![rt::g(n::G_CONFUSION_BY_A_THING), rt::k(K + 10 /* by_a_thing */).clone()]), V::tuple(vec![rt::g(n::G_CONFUSION_HEAD_SPINNING), rt::k(K + 11 /* head_spinning */).clone()])]))? {
            let w15 = x13;
            let u15 = rt::unpack(&w15, 2)?;
            v_pattern = u15[0].clone();
            v_shape = u15[1].clone();
            v_found = rt::method(&v_pattern, "search", &[v_clause.clone()], &[])?;
            if !rt::truthy(&v_found) {
                continue 'l14;
            }
            v_before_cue = if rt::contains(&rt::method(&v_found, "groupdict", &[], &[])?, rt::k(K + 12 /* cue */))? { rt::slice(&v_clause, &V::None, &rt::method(&v_found, "start", &[rt::k(K + 12 /* cue */).clone()], &[])?, &V::None)? } else { rt::slice(&v_clause, &V::None, &rt::method(&v_found, "start", &[], &[])?, &V::None)? };
            if rt::truthy(&self::_a_confusion_ruled_out(&[v_before_cue.clone()])?) {
                continue 'l14;
            }
            v_thing = self::_a_thing_trimmed(&[rt::get(&rt::method(&v_found, "groupdict", &[], &[])?, rt::k(K + 6 /* thing */))?])?;
            return Ok({ let mut d16 = rt::Dict::default();
rt::dict_put(&mut d16, rt::k(K + 4 /* shape */).clone(), v_shape.clone())?;
rt::dict_put(&mut d16, rt::k(K + 6 /* thing */).clone(), v_thing.clone())?;
V::dict(d16) });
        }
    }
    return Ok(V::None);
}
static SIG_confusion_of: rt::Sig = rt::Sig { name: "confusion_of", params: &["line"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_DENY_BEFORE, rt::import_from(crate::understanding::kinds::ID, "DENY_BEFORE")?);
    rt::gset(n::G_CONFUSION_A_THING, rt::k(K + 13).clone());
    rt::gset(n::G_CONFUSION_CUT, rt::b(B::frozenset, &[rt::split(rt::k(K + 14))?], &[])?);
    rt::gset(n::G_CONFUSION_TRAILING, rt::b(B::frozenset, &[rt::split(rt::k(K + 15))?], &[])?);
    rt::gset(n::G_CONFUSION_SAID_OF_A_THING, rt::pattern(&rt::add(&rt::add(rt::k(K + 16 /* \\b(?P<thing> */), &rt::g_checked(n::G_CONFUSION_A_THING, "CONFUSION_A_THING")?)?, rt::k(K + 17))?, &V::Int(0))?);
    rt::gset(n::G_CONFUSION_POINTS_AT_NOTHING, rt::pattern(rt::k(K + 18), &V::Int(0))?);
    rt::gset(n::G_CONFUSION_CANNOT_FOLLOW, rt::pattern(&rt::add(&rt::add(rt::k(K + 19), &rt::g_checked(n::G_CONFUSION_A_THING, "CONFUSION_A_THING")?)?, rt::k(K + 20 /* ) */))?, &V::Int(0))?);
    rt::gset(n::G_CONFUSION_BY_A_THING, rt::pattern(&rt::add(&rt::add(rt::k(K + 21), &rt::g_checked(n::G_CONFUSION_A_THING, "CONFUSION_A_THING")?)?, rt::k(K + 20 /* ) */))?, &V::Int(0))?);
    rt::gset(n::G_CONFUSION_HARD_TO, rt::pattern(&rt::add(&rt::add(rt::k(K + 16 /* \\b(?P<thing> */), &rt::g_checked(n::G_CONFUSION_A_THING, "CONFUSION_A_THING")?)?, rt::k(K + 22))?, &V::Int(0))?);
    rt::gset(n::G_CONFUSION_HEAD_NOR_TAIL, rt::pattern(&rt::add(&rt::add(rt::k(K + 23), &rt::g_checked(n::G_CONFUSION_A_THING, "CONFUSION_A_THING")?)?, rt::k(K + 20 /* ) */))?, &V::Int(0))?);
    rt::gset(n::G_CONFUSION_MAKES_NO_SENSE, rt::pattern(&rt::add(&rt::add(rt::k(K + 16 /* \\b(?P<thing> */), &rt::g_checked(n::G_CONFUSION_A_THING, "CONFUSION_A_THING")?)?, rt::k(K + 24))?, &V::Int(0))?);
    rt::gset(n::G_CONFUSION_HEAD_SPINNING, rt::pattern(&rt::add(&rt::add(rt::k(K + 25), &rt::g_checked(n::G_CONFUSION_A_THING, "CONFUSION_A_THING")?)?, rt::k(K + 26 /* |all\\s+(?:this|that|it)|everything|it)\\b */))?, &V::Int(0))?);
    rt::gset(n::G_CONFUSION_HELPER_NOT, rt::pattern(rt::k(K + 27), &V::Int(0))?);
    rt::gset(n::G__a_confusion_ruled_out, rt::def(&SIG__a_confusion_ruled_out, vec![], self::_a_confusion_ruled_out));
    rt::gset(n::G__a_thing_trimmed, rt::def(&SIG__a_thing_trimmed, vec![], self::_a_thing_trimmed));
    rt::gset(n::G_confusion_of, rt::def(&SIG_confusion_of, vec![], self::confusion_of));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
