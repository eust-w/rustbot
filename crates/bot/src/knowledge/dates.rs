//! Generated from `bot/knowledge/dates.py` by tools/py2rs.py.
//!
//! The dates of famous things: when it was built, discovered, introduced or first happened.
//!
//! @lemon-wasp measured five `when` lines on main and each of them fell over a different way: "when
//! was the eiffel tower built" and "when was penicillin discovered" were a search punt, "when did the
//! empire windrush arrive" was told the bot cannot see the news, "when did the poll tax start" got
//! the self-assessment card because of the word tax, and "when was the last ice age" was answered
//! "You haven't told me about anything coming up yet".
//!
//! The history table in `history.py` already answers `who was brunel` and `when did the titanic sink`
//! by the thing the line names, so the mechanism was right and the rows were missing: a date is a
//! fact about a thing, and the thing is the key. Every reply opens with the date, because that is
//! the half a `when` line asks about. A domain of its own rather than more rows in `history.py`,
//! which is at the publisher's size ceiling.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 163;
const K: u32 = 20393;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 13970;
    pub const G_entry: u32 = 13971;
    pub const G_ANSWERS: u32 = 13972;
    pub const G__DATES: u32 = 13973;
    pub const G__NAMES: u32 = 13974;
    pub const G__ASK: u32 = 13975;
    pub const G__LONG: u32 = 13976;
    pub const G__said: u32 = 13977;
    pub const G__the_row: u32 = 13978;
    pub const G__named: u32 = 13979;
    pub const G_the_date: u32 = 13980;
    pub const G_names_a_row: u32 = 13981;
    pub const G_ENTRIES: u32 = 13982;
}


/// The line as typed and as read, so a name survives whatever the reader repairs.
pub fn _said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let mut v_parts = V::Undef;
    v_reading = { let o2 = v_reading.clone(); if rt::truthy(&o2) { o2 } else { V::dict(rt::Dict::default()) } };
    v_parts = V::tuple(vec![rt::get(&v_reading, rt::k(K + 0 /* plain */))?, rt::get(&v_reading, rt::k(K + 1 /* clean */))?, rt::get(&v_reading, rt::k(K + 2 /* text */))?]);
    return Ok(rt::lower(&rt::join(rt::k(K + 3 /*   */), { let mut l3: Vec<V> = Vec::new();
    for x4 in rt::iter(&v_parts)? {
    let v_part = x4;
    if !rt::truthy(&v_part) { continue; }
    l3.push(v_part.clone());
    }
l3 })?)?);
}
static SIG__said: rt::Sig = rt::Sig { name: "_said", params: &["reading"], positional: 1, vararg: false, kwarg: false };

/// The row a line names, longest name first, or None when it names none of them.
pub fn _the_row(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_best = V::Undef;
    let mut v_best_len = V::Undef;
    let mut v_row = V::Undef;
    let mut v_name = V::Undef;
    let p5_0 = V::None;
    let p5_1 = V::Int(0);
    v_best = p5_0;
    v_best_len = p5_1;
    'l7: for x6 in rt::iter(&rt::method(&rt::g(n::G__DATES), "values", &[], &[])?)? {
        v_row = x6;
        if { let mut r8 = false;
        'g8: for x9 in rt::iter(&rt::method(&v_row, "get", &[rt::k(K + 4 /* off */).clone(), rt::k(K + 5).clone()], &[])?)? {
        let v_word = x9;
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 6 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 6 /* \\b */))?, v_text.clone()], &[])?) { r8 = true; break 'g8; }
        }
r8 } {
            continue 'l7;
        }
        if (!rt::is_none(&rt::get(&v_row, rt::k(K + 7 /* off_re */))?) && rt::truthy(&rt::method(&rt::index(&v_row, rt::k(K + 7 /* off_re */))?, "search", &[v_text.clone()], &[])?)) {
            continue 'l7;
        }
        'l11: for x10 in rt::iter(&rt::index(&v_row, rt::k(K + 8 /* names */))?)? {
            v_name = x10;
            if (rt::gt(&V::int(rt::len(&v_name)?), &v_best_len)? && rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 6 /* \\b */), &rt::b(B::re_escape, &[v_name.clone()], &[])?)?, rt::k(K + 6 /* \\b */))?, v_text.clone()], &[])?)) {
                let p12_0 = v_row.clone();
                let p12_1 = V::int(rt::len(&v_name)?);
                v_best = p12_0;
                v_best_len = p12_1;
            }
        }
    }
    return Ok(v_best.clone());
}
static SIG__the_row: rt::Sig = rt::Sig { name: "_the_row", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn _named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(self::_the_row(&[v_text.clone()])?);
}
static SIG__named: rt::Sig = rt::Sig { name: "_named", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The date of the thing the line names, or None so another row can answer.
pub fn the_date(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_row = V::Undef;
    v_text = self::_said(&[v_reading.clone()])?;
    v_row = self::_the_row(&[v_text.clone()])?;
    if rt::is_none(&v_row) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::get(&v_row, rt::k(K + 9 /* long */))?) && rt::truthy(&rt::method(&rt::g(n::G__LONG), "search", &[v_text.clone()], &[])?)) {
        return Ok(rt::index(&v_row, rt::k(K + 9 /* long */))?);
    }
    return Ok(rt::index(&v_row, rt::k(K + 10 /* tell */))?);
}
static SIG_the_date: rt::Sig = rt::Sig { name: "the_date", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// The guard is asked while the line is scored, so a row this table does not hold is not
/// written off by the table's own bias: "why did world war one start" is not a date.
pub fn names_a_row(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    return Ok(V::Bool(!rt::is_none(&self::_the_row(&[self::_said(&[v_reading.clone()])?])?)));
}
static SIG_names_a_row: rt::Sig = rt::Sig { name: "names_a_row", params: &["reading"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 11).clone());
    rt::gset(n::G__DATES, { let mut d13 = rt::Dict::default();
rt::dict_put(&mut d13, rt::k(K + 12 /* eiffel-tower */).clone(), rt::k(K + 13).clone())?;
rt::dict_put(&mut d13, rt::k(K + 14 /* penicillin */).clone(), rt::k(K + 15).clone())?;
rt::dict_put(&mut d13, rt::k(K + 16 /* last-ice-age */).clone(), { let mut d14 = rt::Dict::default();
rt::dict_put(&mut d14, rt::k(K + 8 /* names */).clone(), rt::k(K + 17).clone())?;
rt::dict_put(&mut d14, rt::k(K + 4 /* off */).clone(), rt::k(K + 18).clone())?;
rt::dict_put(&mut d14, rt::k(K + 7 /* off_re */).clone(), rt::pattern(rt::k(K + 19), &V::Int(2))?)?;
rt::dict_put(&mut d14, rt::k(K + 10 /* tell */).clone(), rt::k(K + 20).clone())?;
rt::dict_put(&mut d14, rt::k(K + 9 /* long */).clone(), rt::k(K + 21).clone())?;
V::dict(d14) })?;
rt::dict_put(&mut d13, rt::k(K + 22 /* poll-tax */).clone(), rt::k(K + 23).clone())?;
rt::dict_put(&mut d13, rt::k(K + 24 /* empire-windrush */).clone(), rt::k(K + 25).clone())?;
rt::dict_put(&mut d13, rt::k(K + 26 /* statue-of-liberty */).clone(), rt::k(K + 27).clone())?;
rt::dict_put(&mut d13, rt::k(K + 28 /* nhs-founded */).clone(), rt::k(K + 29).clone())?;
V::dict(d13) });
    rt::gset(n::G__NAMES, V::tuple({ let mut l15: Vec<V> = Vec::new();
    for x16 in rt::iter(&rt::method(&rt::g_checked(n::G__DATES, "_DATES")?, "values", &[], &[])?)? {
    let v_row = x16;
    for x17 in rt::iter(&rt::index(&v_row, rt::k(K + 8 /* names */))?)? {
    let v_name = x17;
    l15.push(v_name.clone());
    }
    }
l15 }));
    rt::gset(n::G__ASK, rt::k(K + 30).clone());
    rt::gset(n::G__LONG, rt::pattern(rt::k(K + 31 /* \\b(?:how long|long|lasted)\\b */), &V::Int(2))?);
    rt::gset(n::G__said, rt::def(&SIG__said, vec![], self::_said));
    rt::gset(n::G__the_row, rt::def(&SIG__the_row, vec![], self::_the_row));
    rt::gset(n::G__named, rt::def(&SIG__named, vec![], self::_named));
    rt::gset(n::G_the_date, rt::def(&SIG_the_date, vec![], self::the_date));
    rt::gset(n::G_names_a_row, rt::def(&SIG_names_a_row, vec![], self::names_a_row));
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 32 /* the-date-of-a-thing */).clone(), V::tuple(vec![rt::g_checked(n::G__NAMES, "_NAMES")?, rt::g_checked(n::G__ASK, "_ASK")?]), rt::g(n::G_the_date), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(4), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G_names_a_row), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
