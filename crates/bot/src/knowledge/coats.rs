//! Generated from `bot/knowledge/coats.py` by tools/py2rs.py.
//!
//! Whether today needs a coat: the one clothes question with no garment to buy, wash or mend.
//!
//! "Do I need a coat today" is a yes or no about the next few hours, and two rows in this package
//! say in their own comments that they leave it to somebody else: `clothing.py`'s `child-coat`
//! keeps "today" and "weather" out of its key because "do the kids need a coat today" is a forecast
//! question, and `shopping.py`'s `coat-worth` keeps "tonight", "tomorrow" and "umbrella" out for the
//! same reason. Nothing answered it, so those lines got a shrug ("That's your call, not mine"), a
//! weather note with no answer in it ("A weather app has the next few days in one tap"), or a card
//! about something else entirely ("is it cold enough for a coat" was answered with the washing
//! machine's 30C setting).
//!
//! The bot cannot see a forecast. What a friend says is the rule: take it, because being cold or
//! wet for an hour costs more than carrying a coat you never put on, and read the forecast for the
//! hours you will actually be out rather than the day's high.
//!
//! The row lives in its own domain rather than in `clothing.py` because the garment words are shared
//! with the buying card, the washing card and a coat of paint, and the guard below is what keeps
//! them apart - a rule about the next few hours, not a fact about a coat.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 146;
const K: u32 = 13937;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 11942;
    pub const G_entry: u32 = 11943;
    pub const G_ANSWERS: u32 = 11944;
    pub const G_OUT_WHEN: u32 = 11945;
    pub const G_OUT_TAKE: u32 = 11946;
    pub const G__NOT_ABOUT_TODAY: u32 = 11947;
    pub const G__OUT_WHEN: u32 = 11948;
    pub const G__LOST_OR_TAKEN: u32 = 11949;
    pub const G__A_CLOCK: u32 = 11950;
    pub const G__a_garment_to_take: u32 = 11951;
    pub const G_ENTRIES: u32 = 11952;
}


/// True when the line is a yes or no about taking a garment out today.
///
/// The garment words are shared by a buying question, a washing question and a coat of paint, so
/// the reading is done here rather than in the key: what this card answers is whether the thing
/// goes on today, and every other question about a coat wants a price, a fabric, a wash or a
/// fault instead.
pub fn _a_garment_to_take(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_filler = V::Undef;
    let mut v_word = V::Undef;
    v_said = rt::lower(&rt::join(rt::k(K + 0 /*   */), { let mut l1: Vec<V> = Vec::new();
    for x2 in rt::iter(rt::k(K + 1))? {
    let v_key = x2;
    l1.push(rt::str(&{ let o3 = rt::get(&v_understood, &v_key)?; if rt::truthy(&o3) { o3 } else { rt::k(K + 2 /*  */).clone() } }));
    }
l1 })?)?;
    'l5: for x4 in rt::iter(rt::k(K + 3 /* [],' */))? {
        v_filler = x4;
        v_said = rt::method(&v_said, "replace", &[v_filler.clone(), rt::k(K + 0 /*   */).clone()], &[])?;
    }
    'l7: for x6 in rt::iter(&rt::add(rt::k(K + 4), &rt::g(n::G__NOT_ABOUT_TODAY))?)? {
        v_word = x6;
        if rt::contains(&v_said, &v_word)? {
            return Ok(V::Bool(false));
        }
    }
    if rt::truthy(&rt::method(&rt::g(n::G__LOST_OR_TAKEN), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__OUT_WHEN), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_CLOCK), "search", &[v_said.clone()], &[])?))));
}
static SIG__a_garment_to_take: rt::Sig = rt::Sig { name: "_a_garment_to_take", params: &["understood"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 5).clone());
    rt::gset(n::G_OUT_WHEN, rt::k(K + 6).clone());
    rt::gset(n::G_OUT_TAKE, rt::k(K + 7).clone());
    rt::gset(n::G__NOT_ABOUT_TODAY, rt::k(K + 8).clone());
    rt::gset(n::G__OUT_WHEN, rt::pattern(&rt::add(&rt::add(rt::k(K + 9 /* \\b(?: */), &rt::join(rt::k(K + 10 /* | */), { let mut l8: Vec<V> = Vec::new();
    for x9 in rt::iter(&rt::b(B::sorted, &[rt::g_checked(n::G_OUT_WHEN, "OUT_WHEN")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
    let v_word = x9;
    l8.push(rt::b(B::re_escape, &[v_word.clone()], &[])?);
    }
l8 })?)?, rt::k(K + 11 /* )\\b */))?, &V::Int(0))?);
    rt::gset(n::G__LOST_OR_TAKEN, rt::pattern(rt::k(K + 12), &V::Int(2))?);
    rt::gset(n::G__A_CLOCK, rt::pattern(rt::k(K + 13 /* \\b\\d{1,2}\\s?(?:am|pm)\\b */), &V::Int(2))?);
    rt::gset(n::G__a_garment_to_take, rt::def(&SIG__a_garment_to_take, vec![], self::_a_garment_to_take));
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 14 /* coat-out-today */).clone(), V::tuple(vec![rt::k(K + 15).clone(), rt::k(K + 16).clone(), rt::g_checked(n::G_OUT_WHEN, "OUT_WHEN")?]), rt::g_checked(n::G_OUT_TAKE, "OUT_TAKE")?, rt::k(K + 17).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_garment_to_take), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
