//! Generated from `bot/compose/what_it_asks.py` by tools/py2rs.py.
//!
//! The shape a line asks for, where `fit.wants` reads it as something else.
//!
//! `fit.wants` reads the question words of a line and the kinds of thing it names, and for three
//! everyday asks it lands on a shape that is not the one the person is owed. Each is read from the
//! person's own words, and nothing else comes back changed.
//!
//! A money verb after "what should i" is read as a method, because the chain reads a `what should i`
//! as "how do I". The money verb is what makes it a question of how much:
//!
//!     what should i tip my hairdresser        -> amount
//!     what should i spend on my mums birthday -> amount
//!
//! "what should i spend it on" is the other way round: the money is in hand and the person wants the
//! thing to spend it on, so the `it` keeps it a pick, and that `it` is the whole difference from
//! "what should i spend on my mum".
//!
//! And a present asked for by who or what it is for asks nothing the chain can see: "present for a new
//! puppy", "gifts for kids under a tenner" carry no question word, so the shape was left unset and the
//! reply was never checked against the ask at all. A present asked for is a few things to choose
//! between.
//!
//! The last line of each arm is the one that names alternatives: "what should i pay my landlord first
//! the rent or the gas bill" has a money verb and an object, and is still a pick, because a line that
//! puts two things either side of an `or` is asking which. That is read as a stand-down rather than a
//! pick: the chain has already read it, and nothing here overrides a reading it did not come for.
//!
//! It is read after `fit.wants`. The present arm only fills a shape the chain left unset; the two
//! money arms read the line themselves and stand down on a line that names alternatives.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 121;
const K: u32 = 9611;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 10565;
    pub const G_AMOUNT: u32 = 10566;
    pub const G_OPTIONS: u32 = 10567;
    pub const G_PICK: u32 = 10568;
    pub const G_MONEY_VERB_ASK: u32 = 10569;
    pub const G_SPEND_IT_ON: u32 = 10570;
    pub const G_PRESENT_LOOKING: u32 = 10571;
    pub const G_NOT_A_PRESENT_ASK: u32 = 10572;
    pub const G_ALTERNATIVES: u32 = 10573;
    pub const G__names_alternatives: u32 = 10574;
    pub const G__the_line_once: u32 = 10575;
    pub const G_the_shape_it_asks: u32 = 10576;
}


/// Whether the clause the money verb is in puts two things either side of an `or`.
///
/// Read clause by clause, so an `or` in a later sentence ("what should i tip a hairdresser? or is
/// ten percent rude") does not take the ask away. Standing down rather than answering `PICK`,
/// because the chain has already read the line and this is the arm for a line it read as a method.
pub fn _names_alternatives(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_match = a[1].clone();
    let mut v_window = V::Undef;
    let mut v_seat = V::Undef;
    let mut v_spent = V::Undef;
    let mut v_part = V::Undef;
    v_window = rt::slice(&v_line, &rt::b(B::max, &[V::Int(0), rt::sub(&rt::method(&v_match, "start", &[], &[])?, &V::Int(80))?], &[])?, &rt::add(&rt::method(&v_match, "end", &[], &[])?, &V::Int(80))?, &V::None)?;
    v_seat = rt::sub(&rt::method(&v_match, "start", &[], &[])?, &rt::b(B::max, &[V::Int(0), rt::sub(&rt::method(&v_match, "start", &[], &[])?, &V::Int(80))?], &[])?)?;
    v_spent = V::Int(0);
    'l2: for x1 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 0 /* [,;:?.!] */).clone(), v_window.clone()], &[])?)? {
        v_part = x1;
        if { let c3_0 = v_spent.clone(); let c3_1 = v_seat.clone(); rt::le(&c3_0, &c3_1)? && { let c3_2 = rt::add(&v_spent, &V::int(rt::len(&v_part)?))?; rt::le(&c3_1, &c3_2)? } } {
            return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_ALTERNATIVES), "search", &[v_part.clone()], &[])?)));
        }
        let z4 = rt::add(&V::int(rt::len(&v_part)?), &V::Int(1))?;
        rt::iadd(&mut v_spent, &z4)?;
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_ALTERNATIVES), "search", &[v_window.clone()], &[])?)));
}
static SIG__names_alternatives: rt::Sig = rt::Sig { name: "_names_alternatives", params: &["line", "match"], positional: 2, vararg: false, kwarg: false };

/// The line as the person typed it, once.
///
/// `fit._said` piles the reading's own copies of the line together - `norm`, `norm_text`, `clean`
/// and `text` - which is right for a word searched anywhere and wrong for a shape read from the
/// head of the line or the end of it.
pub fn _the_line_once(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_key = V::Undef;
    let mut v_value = V::Undef;
    'l6: for x5 in rt::iter(rt::k(K + 1))? {
        v_key = x5;
        v_value = rt::get(&v_understood, &v_key)?;
        if (rt::isa(&v_value, &[B::str]) && rt::truthy(&rt::strip(&v_value)?)) {
            return Ok(rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&v_value)?, "replace", &[rt::k(K + 3 /* ’ */).clone(), rt::k(K + 4 /* ' */).clone()], &[])?)?], &[])?);
        }
    }
    return Ok(rt::k(K + 5 /*  */).clone());
}
static SIG__the_line_once: rt::Sig = rt::Sig { name: "_the_line_once", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// `want`, corrected for the three asks above; every other line comes back as it was read.
pub fn the_shape_it_asks(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_want = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_money = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(v_want.clone());
    }
    v_line = self::_the_line_once(&[v_understood.clone()])?;
    if !rt::truthy(&v_line) {
        return Ok(v_want.clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_SPEND_IT_ON), "search", &[v_line.clone()], &[])?) {
        return Ok(rt::g(n::G_PICK));
    }
    v_money = rt::method(&rt::g(n::G_MONEY_VERB_ASK), "search", &[v_line.clone()], &[])?;
    if (rt::truthy(&v_money) && !rt::truthy(&self::_names_alternatives(&[v_line.clone(), v_money.clone()])?)) {
        return Ok(rt::g(n::G_AMOUNT));
    }
    if (rt::is_none(&v_want) && rt::truthy(&rt::method(&rt::g(n::G_PRESENT_LOOKING), "search", &[v_line.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_NOT_A_PRESENT_ASK), "search", &[v_line.clone()], &[])?)) {
        return Ok(rt::g(n::G_OPTIONS));
    }
    return Ok(v_want.clone());
}
static SIG_the_shape_it_asks: rt::Sig = rt::Sig { name: "the_shape_it_asks", params: &["understood", "want"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_AMOUNT, rt::import_from(crate::compose::fit::ID, "AMOUNT")?);
    rt::gset(n::G_OPTIONS, rt::import_from(crate::compose::fit::ID, "OPTIONS")?);
    rt::gset(n::G_PICK, rt::import_from(crate::compose::fit::ID, "PICK")?);
    rt::gset(n::G_MONEY_VERB_ASK, rt::pattern(rt::k(K + 6), &V::Int(2))?);
    rt::gset(n::G_SPEND_IT_ON, rt::pattern(rt::k(K + 7), &V::Int(2))?);
    rt::gset(n::G_PRESENT_LOOKING, rt::pattern(rt::k(K + 8 /* \\b(?:present|gift|pressie)s?\\b[^?.!]{0,20}?\\bfor\\b */), &V::Int(2))?);
    rt::gset(n::G_NOT_A_PRESENT_ASK, rt::pattern(rt::k(K + 9), &V::Int(2))?);
    rt::gset(n::G_ALTERNATIVES, rt::pattern(rt::k(K + 10 /* \\bor\\b */), &V::Int(2))?);
    rt::gset(n::G__names_alternatives, rt::def(&SIG__names_alternatives, vec![], self::_names_alternatives));
    rt::gset(n::G__the_line_once, rt::def(&SIG__the_line_once, vec![], self::_the_line_once));
    rt::gset(n::G_the_shape_it_asks, rt::def(&SIG_the_shape_it_asks, vec![], self::the_shape_it_asks));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
