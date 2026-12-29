//! Generated from `bot/knowledge/business.py` by tools/py2rs.py.
//!
//! Running your own work: going self-employed, pricing it, invoicing and getting paid.
//!
//! The knowledge base already answers "how do i register as self employed" and "how do i file a
//! self assessment". Everything round them was a shrug: what to do first, what to charge, where
//! the first client comes from, what an invoice has to say, what to do when a client does not pay,
//! whether to register for VAT, whether a business account is needed, sole trader against a limited
//! company, and what a contract has to contain.
//!
//! The entries are keyed by the thing being asked about - the step, the document, the payment -
//! not by the words "business" and "how", so a line reaches the same answer whichever way it is
//! put: "how do i price my work", "what should i charge", "how do i work out a day rate".
//!
//! These are everyday questions from people who have just started selling something, so every
//! answer has a number in it: the VAT threshold, the filing date, what counts as one contract,
//! what a claim costs. Wording about money is deliberately plain and the numbers are the ones that
//! have been stable for years; where a figure moves with the Bank of England it is named as a
//! formula rather than as a number, because a stale number is worse than a rule.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 138;
const K: u32 = 11335;

/// Where this module keeps its names.
pub mod n {
    pub const G_entry: u32 = 11368;
    pub const G_ANSWERS: u32 = 11369;
    pub const G_NOT_A_BUSINESS: u32 = 11370;
    pub const G_BUSINESS_ASK: u32 = 11371;
    pub const G_NOT_THIS: u32 = 11372;
    pub const G_TRADES: u32 = 11373;
    pub const G__GOING_ALONE: u32 = 11374;
    pub const G_NOT_THIS_ELSEWHERE: u32 = 11375;
    pub const G__a_trade_is_their_own: u32 = 11376;
    pub const G__the_start_out_names_no_thing: u32 = 11377;
    pub const G__the_person_is_the_row: u32 = 11378;
    pub const G_ENTRIES: u32 = 11379;
}


/// True unless the line is about somebody else's trade work.
pub fn _a_trade_is_their_own(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(true));
    }
    v_text = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&rt::str(&{ let o2 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o2) { o2 } else { { let o1 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } } } }))?)?, rt::k(K + 0 /*   */))?;
    if !{ let mut r3 = false;
    'g3: for x4 in rt::iter(&rt::g(n::G_TRADES))? {
    let v_word = x4;
    if rt::contains(&v_text, &v_word)? { r3 = true; break 'g3; }
    }
r3 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r5 = false;
    'g5: for x6 in rt::iter(&rt::g(n::G__GOING_ALONE))? {
    let v_word = x6;
    if rt::contains(&v_text, &v_word)? { r5 = true; break 'g5; }
    }
r5 }));
}
static SIG__a_trade_is_their_own: rt::Sig = rt::Sig { name: "_a_trade_is_their_own", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True unless the line says what it is starting out *into*.
///
/// "How do i start out in running" is a question about running, and "how do i start out in
/// photography" about photography: both name a thing, and both were handed the sole-trader
/// answer because the row reads the two words "start out" as a business. A bare "how do i start
/// out" names nothing and is the bare ask ("pick the single next step").
///
/// The reader is the memory lane's, so that the row and the start ask are the same question about
/// the same words rather than two lists kept in step.
pub fn _the_start_out_names_no_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    let _ = rt::import_from(crate::memory::repeat::ID, "_starting_out_names_a_thing")?;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(true));
    }
    v_text = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&rt::str(&{ let o8 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o8) { o8 } else { { let o7 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o7) { o7 } else { rt::k(K + 1 /*  */).clone() } } } }))?)?, rt::k(K + 0 /*   */))?;
    if !rt::truthy(&crate::memory::repeat::_starting_out_names_a_thing(&[v_text.clone()])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r9 = false;
    'g9: for x10 in rt::iter(&rt::add(&rt::g(n::G__GOING_ALONE), rt::k(K + 4))?)? {
    let v_word = x10;
    if rt::contains(&v_text, &v_word)? { r9 = true; break 'g9; }
    }
r9 }));
}
static SIG__the_start_out_names_no_thing: rt::Sig = rt::Sig { name: "_the_start_out_names_no_thing", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Both guards of the start-a-business row: their own trade, and no thing started out into.
pub fn _the_person_is_the_row(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok({ let o11 = self::_a_trade_is_their_own(&[v_understood.clone()])?; if !rt::truthy(&o11) { o11 } else { self::_the_start_out_names_no_thing(&[v_understood.clone()])? } });
}
static SIG__the_person_is_the_row: rt::Sig = rt::Sig { name: "_the_person_is_the_row", params: &["understood"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 5).clone());
    rt::gset(n::G_NOT_A_BUSINESS, rt::k(K + 6).clone());
    rt::gset(n::G_BUSINESS_ASK, rt::k(K + 7).clone());
    rt::gset(n::G_NOT_THIS, rt::add(&rt::g_checked(n::G_NOT_A_BUSINESS, "NOT_A_BUSINESS")?, rt::k(K + 8))?);
    rt::gset(n::G_TRADES, rt::k(K + 9).clone());
    rt::gset(n::G__GOING_ALONE, rt::k(K + 10).clone());
    rt::gset(n::G_NOT_THIS_ELSEWHERE, V::tuple({ let mut l12: Vec<V> = Vec::new();
    for x13 in rt::iter(&rt::g_checked(n::G_NOT_THIS, "NOT_THIS")?)? {
    let v_word = x13;
    if !!rt::contains(&rt::g_checked(n::G_TRADES, "TRADES")?, &v_word)? { continue; }
    l12.push(v_word.clone());
    }
l12 }));
    rt::gset(n::G__a_trade_is_their_own, rt::def(&SIG__a_trade_is_their_own, vec![], self::_a_trade_is_their_own));
    rt::gset(n::G__the_start_out_names_no_thing, rt::def(&SIG__the_start_out_names_no_thing, vec![], self::_the_start_out_names_no_thing));
    rt::gset(n::G__the_person_is_the_row, rt::def(&SIG__the_person_is_the_row, vec![], self::_the_person_is_the_row));
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 11 /* start-a-business */).clone(), rt::k(K + 12).clone(), rt::k(K + 13).clone(), rt::add(&rt::g_checked(n::G_NOT_THIS_ELSEWHERE, "NOT_THIS_ELSEWHERE")?, rt::k(K + 14))?, V::Int(1), rt::add(&rt::g_checked(n::G_BUSINESS_ASK, "BUSINESS_ASK")?, rt::k(K + 15))?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_person_is_the_row), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 16 /* grow-your-business */).clone(), rt::k(K + 17).clone(), rt::k(K + 18).clone(), rt::add(&rt::g_checked(n::G_NOT_THIS, "NOT_THIS")?, rt::k(K + 19))?, V::Int(1), rt::add(&rt::g_checked(n::G_BUSINESS_ASK, "BUSINESS_ASK")?, rt::k(K + 20))?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 21 /* price-your-work */).clone(), V::tuple(vec![rt::k(K + 22).clone(), rt::g_checked(n::G_BUSINESS_ASK, "BUSINESS_ASK")?]), rt::k(K + 23).clone(), rt::add(&rt::g_checked(n::G_NOT_THIS, "NOT_THIS")?, rt::k(K + 24))?, V::Int(1), rt::g_checked(n::G_BUSINESS_ASK, "BUSINESS_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 25 /* going-freelance */).clone(), rt::k(K + 26).clone(), rt::k(K + 27).clone(), rt::add(&rt::g_checked(n::G_NOT_THIS, "NOT_THIS")?, rt::k(K + 28))?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 29 /* first-clients */).clone(), rt::k(K + 30).clone(), rt::k(K + 31).clone(), rt::g_checked(n::G_NOT_THIS, "NOT_THIS")?, V::Int(1), rt::add(&rt::g_checked(n::G_BUSINESS_ASK, "BUSINESS_ASK")?, rt::k(K + 32))?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 33 /* invoice-a-client */).clone(), rt::k(K + 34).clone(), rt::k(K + 35).clone(), rt::add(&rt::g_checked(n::G_NOT_THIS, "NOT_THIS")?, rt::k(K + 36))?, V::Int(1), rt::k(K + 37).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 38 /* client-not-paying */).clone(), rt::k(K + 39).clone(), rt::k(K + 40).clone(), rt::add(&rt::g_checked(n::G_NOT_THIS, "NOT_THIS")?, rt::k(K + 41))?, V::Int(1), rt::k(K + 42).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 43 /* vat-registration */).clone(), rt::k(K + 44).clone(), rt::k(K + 45).clone(), rt::add(&rt::g_checked(n::G_NOT_THIS, "NOT_THIS")?, rt::k(K + 46))?, V::Int(1), rt::k(K + 47).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 48 /* business-bank-account */).clone(), rt::k(K + 49).clone(), rt::k(K + 50).clone(), rt::add(&rt::g_checked(n::G_NOT_THIS, "NOT_THIS")?, rt::k(K + 51))?, V::Int(1), rt::k(K + 52).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 53 /* limited-or-sole-trader */).clone(), rt::k(K + 54).clone(), rt::k(K + 55).clone(), rt::add(&rt::g_checked(n::G_NOT_THIS, "NOT_THIS")?, rt::k(K + 56))?, V::Int(1), rt::k(K + 57).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 58 /* client-contract */).clone(), rt::k(K + 59).clone(), rt::k(K + 60).clone(), rt::add(&rt::g_checked(n::G_NOT_THIS, "NOT_THIS")?, rt::k(K + 61))?, V::Int(1), rt::k(K + 62).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
