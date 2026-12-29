//! Generated from `bot/knowledge/pay.py` by tools/py2rs.py.
//!
//! The words on a payslip: gross, net, take home, PAYE, and the student loan.
//!
//! Two numbers sit at the top of a payslip and most of what people ask about pay is the
//! difference between them. "What is net pay" had a card; "what is gross pay", "is gross before
//! tax", "does gross include tax", "gross vs net", "what does take home mean", "salary before
//! tax", "does paye come out of my pay" and "does student loan come out of my wages" did not -
//! they met a shrug, the duty-free allowance, the income-tax rates, or "that is an order to work
//! out, not a taste to pick".
//!
//! So the three questions are keyed on what the line is about rather than on the phrase the
//! knowledge base happened to have:
//!
//! - `gross-and-net`, keyed on the two words people use and the pay they are about, so one row
//!   answers every wording, and the reply leads with the half of the pair that was asked about.
//! - `paye-taken-from-pay`, because an acronym asked about as a deduction from pay is the same
//!   question as the acronym asked by name, and the name row only answers the name.
//! - `student-loan-taken-from-pay`, for the same reason: the money row answers whether it is
//!   worth paying off early, which is a different question from what comes off this month.
//!
//! The avoid lists are what keeps them narrow: "this soup is gross", "gross misconduct", "net
//! worth", "net weight", "net zero", a fishing net and a netball are not pay, and "income tax",
//! "tax code", "how much tax on 30k", "minimum wage" and "a week" each have their own answer.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 239;
const K: u32 = 40613;

/// Where this module keeps its names.
pub mod n {
    pub const G_entry: u32 = 19763;
    pub const G__GROSS_WORDS: u32 = 19764;
    pub const G__QUOTED_PAY_WORDS: u32 = 19765;
    pub const G__NET_WORDS: u32 = 19766;
    pub const G__PAY_WORDS: u32 = 19767;
    pub const G__GROSS_AND_NET_COMPARED: u32 = 19768;
    pub const G__GROSS_AND_NET_INCLUDES: u32 = 19769;
    pub const G__GROSS_AND_NET_THREE: u32 = 19770;
    pub const G__GROSS_AND_NET_GROSS: u32 = 19771;
    pub const G__GROSS_AND_NET_NET: u32 = 19772;
    pub const G__GROSS_AND_NET_INCLUDES_REPLY: u32 = 19773;
    pub const G__about_pay: u32 = 19774;
    pub const G__gross_or_net: u32 = 19775;
    pub const G_ENTRIES: u32 = 19776;
    pub const G_ANSWERS: u32 = 19777;
}


/// Gross or net is about pay: a bare "gross" is also the word for disgusting.
///
/// A pay word, "net", "take home", or the tax the pair is always about is what makes the line a
/// payslip question. "this is gross", "gross misconduct" and "gross negligence" have none of
/// them and are left where they were.
pub fn _about_pay(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_says_gross = V::Undef;
    let mut v_says_net = V::Undef;
    v_text = rt::rem(rt::k(K + 0 /*  %s  */), &rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o4 = rt::get(&{ let o6 = v_understood.clone(); if rt::truthy(&o6) { o6 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* clean */))?; if rt::truthy(&o4) { o4 } else { { let o1 = rt::get(&{ let o3 = v_understood.clone(); if rt::truthy(&o3) { o3 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* text */))?; if rt::truthy(&o1) { o1 } else { rt::k(K + 2 /*  */).clone() } } } }))?)?], &[])?)?;
    v_says_gross = V::Bool({ let mut r7 = false;
    'g7: for x8 in rt::iter(&rt::g(n::G__GROSS_WORDS))? {
    let v_word = x8;
    if rt::contains(&v_text, &rt::rem(rt::k(K + 0 /*  %s  */), &v_word)?)? { r7 = true; break 'g7; }
    }
r7 });
    v_says_net = V::Bool({ let mut r9 = false;
    'g9: for x10 in rt::iter(&rt::g(n::G__NET_WORDS))? {
    let v_word = x10;
    if rt::contains(&v_text, &rt::rem(rt::k(K + 0 /*  %s  */), &v_word)?)? { r9 = true; break 'g9; }
    }
r9 });
    if ({ let mut r11 = false;
    'g11: for x12 in rt::iter(&v_text)? {
    let v_ch = x12;
    if rt::truthy(&rt::method(&v_ch, "isdigit", &[], &[])?) { r11 = true; break 'g11; }
    }
r11 } && !{ let mut r13 = false;
    'g13: for x14 in rt::iter(rt::k(K + 5))? {
    let v_word = x14;
    if rt::contains(&v_text, &rt::rem(rt::k(K + 0 /*  %s  */), &v_word)?)? { r13 = true; break 'g13; }
    }
r13 }) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&v_says_gross) && rt::truthy(&v_says_net)) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&v_says_gross) || rt::truthy(&v_says_net)) {
        return Ok(V::Bool(({ let mut r17 = false;
        'g17: for x18 in rt::iter(&rt::g(n::G__PAY_WORDS))? {
        let v_word = x18;
        if rt::contains(&v_text, &rt::rem(rt::k(K + 0 /*  %s  */), &v_word)?)? { r17 = true; break 'g17; }
        }
r17 } || { let mut r19 = false;
        'g19: for x20 in rt::iter(rt::k(K + 6))? {
        let v_word = x20;
        if rt::contains(&v_text, &rt::rem(rt::k(K + 0 /*  %s  */), &v_word)?)? { r19 = true; break 'g19; }
        }
r19 })));
    }
    if !{ let mut r21 = false;
    'g21: for x22 in rt::iter(&rt::g(n::G__QUOTED_PAY_WORDS))? {
    let v_word = x22;
    if rt::contains(&v_text, &rt::rem(rt::k(K + 0 /*  %s  */), &v_word)?)? { r21 = true; break 'g21; }
    }
r21 } {
        return Ok(V::Bool(false));
    }
    if !{ let mut r23 = false;
    'g23: for x24 in rt::iter(rt::k(K + 6))? {
    let v_word = x24;
    if rt::contains(&v_text, &rt::rem(rt::k(K + 0 /*  %s  */), &v_word)?)? { r23 = true; break 'g23; }
    }
r23 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r25 = false;
    'g25: for x26 in rt::iter(rt::k(K + 7))? {
    let v_word = x26;
    if rt::contains(&v_text, &rt::rem(rt::k(K + 0 /*  %s  */), &v_word)?)? { r25 = true; break 'g25; }
    }
r25 }));
}
static SIG__about_pay: rt::Sig = rt::Sig { name: "_about_pay", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The half of the pair the line asked about, or the two together.
pub fn _gross_or_net(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_says_gross = V::Undef;
    let mut v_says_net = V::Undef;
    v_text = rt::rem(rt::k(K + 0 /*  %s  */), &rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o30 = rt::get(&{ let o32 = v_understood.clone(); if rt::truthy(&o32) { o32 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* clean */))?; if rt::truthy(&o30) { o30 } else { { let o27 = rt::get(&{ let o29 = v_understood.clone(); if rt::truthy(&o29) { o29 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* text */))?; if rt::truthy(&o27) { o27 } else { rt::k(K + 2 /*  */).clone() } } } }))?)?], &[])?)?;
    v_says_gross = V::Bool({ let mut r33 = false;
    'g33: for x34 in rt::iter(rt::k(K + 8))? {
    let v_word = x34;
    if rt::contains(&v_text, &rt::rem(rt::k(K + 0 /*  %s  */), &v_word)?)? { r33 = true; break 'g33; }
    }
r33 });
    v_says_net = V::Bool({ let mut r35 = false;
    'g35: for x36 in rt::iter(rt::k(K + 9))? {
    let v_word = x36;
    if rt::contains(&v_text, &rt::rem(rt::k(K + 0 /*  %s  */), &v_word)?)? { r35 = true; break 'g35; }
    }
r35 });
    if (rt::truthy(&v_says_gross) && rt::truthy(&v_says_net)) {
        return Ok(rt::g(n::G__GROSS_AND_NET_THREE));
    }
    if (rt::contains(&v_text, rt::k(K + 10 /*  before or after  */))? || rt::contains(&v_text, rt::k(K + 11 /*  after or before  */))? || rt::contains(&v_text, rt::k(K + 12 /*  gross or net  */))? || rt::contains(&v_text, rt::k(K + 13 /*  net or gross  */))?) {
        return Ok(rt::g(n::G__GROSS_AND_NET_THREE));
    }
    if ({ let mut r37 = false;
    'g37: for x38 in rt::iter(&rt::g(n::G__GROSS_AND_NET_COMPARED))? {
    let v_word = x38;
    if rt::contains(&v_text, &rt::rem(rt::k(K + 0 /*  %s  */), &v_word)?)? { r37 = true; break 'g37; }
    }
r37 } && rt::truthy(&v_says_gross)) {
        return Ok(rt::g(n::G__GROSS_AND_NET_THREE));
    }
    if { let mut r39 = false;
    'g39: for x40 in rt::iter(&rt::g(n::G__GROSS_AND_NET_INCLUDES))? {
    let v_word = x40;
    if rt::contains(&v_text, &rt::rem(rt::k(K + 0 /*  %s  */), &v_word)?)? { r39 = true; break 'g39; }
    }
r39 } {
        return Ok(rt::g(n::G__GROSS_AND_NET_INCLUDES_REPLY));
    }
    if rt::truthy(&v_says_net) {
        return Ok(rt::g(n::G__GROSS_AND_NET_NET));
    }
    if rt::truthy(&v_says_gross) {
        return Ok(rt::g(n::G__GROSS_AND_NET_GROSS));
    }
    return Ok(rt::g(n::G__GROSS_AND_NET_THREE));
}
static SIG__gross_or_net: rt::Sig = rt::Sig { name: "_gross_or_net", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G__GROSS_WORDS, rt::k(K + 14).clone());
    rt::gset(n::G__QUOTED_PAY_WORDS, rt::k(K + 15).clone());
    rt::gset(n::G__NET_WORDS, rt::k(K + 16).clone());
    rt::gset(n::G__PAY_WORDS, rt::k(K + 17).clone());
    rt::gset(n::G__GROSS_AND_NET_COMPARED, rt::k(K + 18).clone());
    rt::gset(n::G__GROSS_AND_NET_INCLUDES, rt::k(K + 19).clone());
    rt::gset(n::G__GROSS_AND_NET_THREE, rt::k(K + 20).clone());
    rt::gset(n::G__GROSS_AND_NET_GROSS, rt::k(K + 21).clone());
    rt::gset(n::G__GROSS_AND_NET_NET, rt::k(K + 22).clone());
    rt::gset(n::G__GROSS_AND_NET_INCLUDES_REPLY, rt::k(K + 23).clone());
    rt::gset(n::G__about_pay, rt::def(&SIG__about_pay, vec![], self::_about_pay));
    rt::gset(n::G__gross_or_net, rt::def(&SIG__gross_or_net, vec![], self::_gross_or_net));
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 24 /* gross-and-net */).clone(), V::tuple(vec![rt::add(&rt::add(&rt::g_checked(n::G__GROSS_WORDS, "_GROSS_WORDS")?, &rt::g_checked(n::G__NET_WORDS, "_NET_WORDS")?)?, &rt::g_checked(n::G__QUOTED_PAY_WORDS, "_QUOTED_PAY_WORDS")?)?, rt::add(&rt::g_checked(n::G__PAY_WORDS, "_PAY_WORDS")?, rt::k(K + 25))?]), rt::g(n::G__gross_or_net), rt::k(K + 26).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__about_pay), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 27 /* paye-taken-from-pay */).clone(), rt::k(K + 28).clone(), rt::k(K + 29).clone(), rt::k(K + 30).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 31 /* student-loan-taken-from-pay */).clone(), rt::k(K + 32).clone(), rt::k(K + 33).clone(), rt::k(K + 34).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    rt::gset(n::G_ANSWERS, rt::k(K + 35).clone());
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
