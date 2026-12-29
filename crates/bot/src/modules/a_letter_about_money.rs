//! Generated from `bot/modules/a_letter_about_money.py` by tools/py2rs.py.
//!
//! A letter about money is answered by what is on the page, not by guessing at it.
//!
//! "i got a letter about a benefit overpayment" and "i got a bill i wasnt expecting" name a piece
//! of post the person has and the bot cannot see. The knowledge base has cards for some of these
//! subjects, but the ones it does not know fell to the greeting - "Go on then - what was the answer?"
//! to a letter nobody had asked about, or "Noted: you got a bill you weren't expecting." That is the
//! wrong subject: the person needs to know what to do with the letter.
//!
//! So this module answers only a line that says a letter, notice or bill has arrived and names
//! money on it, and it says the three things a friend can: what to find on the page, to ask for the
//! breakdown and answer in writing, and to keep a copy. A card that knows the subject sits above
//! this one and keeps the turn; a letter about anything else is not this answer.
//!
//! The mirror line - "the bill hasnt arrived", "my benefit letter never arrived" - is the same
//! subject and the opposite state, and the arrival reader matches its verb. It gets its own short
//! answer (check the sender's account or phone line, confirm the address, note the date), because
//! telling somebody what is on a page they do not have is the confident wrong answer this module
//! exists to avoid.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 416;
const K: u32 = 66107;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 32294;
    pub const G_PRIORITY: u32 = 32295;
    pub const G__ARRIVED: u32 = 32296;
    pub const G__NOT_YET: u32 = 32297;
    pub const G__OUTGOING: u32 = 32298;
    pub const G__SPELLINGS: u32 = 32299;
    pub const G__MONEY: u32 = 32300;
    pub const G_LETTER_LINES: u32 = 32301;
    pub const G_BILL_LINES: u32 = 32302;
    pub const G_NOT_YET_LINES: u32 = 32303;
    pub const G__AMOUNT: u32 = 32304;
    pub const G__DATE: u32 = 32305;
    pub const G__ask_for_what_is_missing: u32 = 32306;
    pub const G_respond: u32 = 32307;
    pub const G__pick: u32 = 32308;
}


/// Point the question at the detail the line does not already carry.
///
/// The first reply asks for both the amount and the dates; a person who has just written
/// "my bill came to 80 pounds" has answered half of that. Asking it back reads as if the bot
/// did not listen, and the useful thing left is the period, the reference or what it is for.
pub fn _ask_for_what_is_missing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_clean = a[1].clone();
    let mut v_thing = a[2].clone();
    let mut v_has_amount = V::Undef;
    let mut v_has_date = V::Undef;
    v_has_amount = V::Bool(rt::truthy(&rt::method(&rt::g(n::G__AMOUNT), "search", &[v_clean.clone()], &[])?));
    v_has_date = V::Bool(rt::truthy(&rt::method(&rt::g(n::G__DATE), "search", &[v_clean.clone()], &[])?));
    if !rt::truthy(&v_has_amount) {
        if !rt::truthy(&v_has_date) {
            return Ok(v_line.clone());
        }
        return Ok(rt::method(&v_line, "replace", &[rt::k(K + 0).clone(), rt::k(K + 1 /* Tell me the amount on it and I'll help you check it. */).clone()], &[])?);
    }
    if !rt::truthy(&v_has_date) {
        return Ok(rt::method(&rt::method(&v_line, "replace", &[rt::k(K + 0).clone(), rt::k(K + 2 /* Tell me the dates it covers and I'll help you check it. */).clone()], &[])?, "replace", &[rt::k(K + 3 /* What is it for, and how much? */).clone(), rt::k(K + 4 /* What is it for, and what dates does it cover? */).clone()], &[])?);
    }
    return Ok(rt::method(&rt::method(&rt::method(&v_line, "replace", &[rt::k(K + 0).clone(), rt::k(K + 5 /* Tell me the reference and I'll help you check it. */).clone()], &[])?, "replace", &[rt::k(K + 6 /* What does it say the amount is? */).clone(), rt::k(K + 7 /* What is the reference on it? */).clone()], &[])?, "replace", &[rt::k(K + 3 /* What is it for, and how much? */).clone(), rt::k(K + 8 /* What is it for, and what is the reference? */).clone()], &[])?);
}
static SIG__ask_for_what_is_missing: rt::Sig = rt::Sig { name: "_ask_for_what_is_missing", params: &["line", "clean", "thing"], positional: 3, vararg: false, kwarg: false };

pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_right = V::Undef;
    let mut v_match = V::Undef;
    let mut v_thing = V::Undef;
    v_clean = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 10 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_clean) {
        return Ok(V::None);
    }
    'l3: for x2 in rt::iter(&rt::g(n::G__SPELLINGS))? {
        let w4 = x2;
        let u4 = rt::unpack(&w4, 2)?;
        v_pattern = u4[0].clone();
        v_right = u4[1].clone();
        v_clean = rt::method(&v_pattern, "sub", &[v_right.clone(), v_clean.clone()], &[])?;
    }
    v_match = rt::method(&rt::g(n::G__ARRIVED), "search", &[v_clean.clone()], &[])?;
    if rt::is_none(&v_match) {
        if (rt::truthy(&rt::method(&rt::g(n::G__NOT_YET), "search", &[v_clean.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__MONEY), "search", &[v_clean.clone()], &[])?) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 11 /* \\b(?:letter|notice|bill)\\b */).clone(), v_clean.clone(), V::Int(2)], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__OUTGOING), "search", &[v_clean.clone()], &[])?)) {
            return Ok(self::_pick(&[rt::g(n::G_NOT_YET_LINES), v_memory.clone()])?);
        }
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__OUTGOING), "search", &[rt::slice(&v_clean, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?], &[])?) {
        return Ok(V::None);
    }
    v_thing = rt::lower(&{ let o9 = rt::method(&v_match, "group", &[rt::k(K + 16 /* thing */).clone()], &[])?; if rt::truthy(&o9) { o9 } else { { let o8 = rt::method(&v_match, "group", &[rt::k(K + 15 /* thing2 */).clone()], &[])?; if rt::truthy(&o8) { o8 } else { { let o7 = rt::method(&v_match, "group", &[rt::k(K + 14 /* thing3 */).clone()], &[])?; if rt::truthy(&o7) { o7 } else { { let o6 = rt::method(&v_match, "group", &[rt::k(K + 13 /* thing4 */).clone()], &[])?; if rt::truthy(&o6) { o6 } else { { let o5 = rt::method(&v_match, "group", &[rt::k(K + 12 /* thing5 */).clone()], &[])?; if rt::truthy(&o5) { o5 } else { rt::k(K + 10 /*  */).clone() } } } } } } } } } })?;
    if !rt::truthy(&v_thing) {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::method(&rt::g(n::G__MONEY), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__NOT_YET), "search", &[v_clean.clone()], &[])?) {
        return Ok(self::_pick(&[rt::g(n::G_NOT_YET_LINES), v_memory.clone()])?);
    }
    if rt::eq_str(&v_thing, "bill") {
        return Ok(self::_ask_for_what_is_missing(&[self::_pick(&[rt::g(n::G_BILL_LINES), v_memory.clone()])?, v_clean.clone(), v_thing.clone()])?);
    }
    return Ok(self::_ask_for_what_is_missing(&[self::_pick(&[rt::g(n::G_LETTER_LINES), v_memory.clone()])?, v_clean.clone(), v_thing.clone()])?);
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Two wordings, so a second letter ask does not repeat the first reply word for word.
pub fn _pick(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_lines = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_last = V::Undef;
    let mut v_line = V::Undef;
    let r10: Result<(), rt::Exc> = 't10: {
        v_last = rt::str(&{ let o11 = rt::tr!('t10, rt::get(&rt::tr!('t10, rt::index(&{ let o13 = rt::tr!('t10, rt::get(&v_memory, rt::k(K + 18 /* turns */))); if rt::truthy(&o13) { o13 } else { V::list(vec![V::dict(rt::Dict::default())]) } }, &V::Int(-1))), rt::k(K + 19 /* bot */))); if rt::truthy(&o11) { o11 } else { rt::k(K + 10 /*  */).clone() } });
        Ok(())
    };
    if let Err(e10) = r10 {
        if e10.is(&[rt::Kind::AttributeError, rt::Kind::IndexError, rt::Kind::TypeError]) {
            v_last = rt::k(K + 10 /*  */).clone();
        } else
        {
        return Err(e10);
        }
    }
    'l15: for x14 in rt::iter(&v_lines)? {
        v_line = x14;
        if !rt::eq(&v_line, &v_last) {
            return Ok(v_line.clone());
        }
    }
    return Ok(rt::index(&v_lines, &V::Int(0))?);
}
static SIG__pick: rt::Sig = rt::Sig { name: "_pick", params: &["lines", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_PRIORITY, V::Int(-600));
    rt::gset(n::G__ARRIVED, rt::pattern(rt::k(K + 20), &V::Int(2))?);
    rt::gset(n::G__NOT_YET, rt::pattern(rt::k(K + 21), &V::Int(2))?);
    rt::gset(n::G__OUTGOING, rt::pattern(rt::k(K + 22), &V::Int(2))?);
    rt::gset(n::G__SPELLINGS, V::tuple(vec![V::tuple(vec![rt::pattern(rt::k(K + 23 /* \\brecieved\\b|\\brecived\\b|\\breceved\\b */), &V::Int(0))?, rt::k(K + 24 /* received */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 25 /* \\bbenifits?\\b|\\bbenfits?\\b */), &V::Int(0))?, rt::k(K + 26 /* benefits */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 27 /* \\blett(?:re|r|ar|e)\\b */), &V::Int(0))?, rt::k(K + 28 /* letter */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 29 /* \\buniveral\\b */), &V::Int(0))?, rt::k(K + 30 /* universal */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 31 /* \\boverpaymant\\b */), &V::Int(0))?, rt::k(K + 32 /* overpayment */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 33 /* \\bhousng\\b */), &V::Int(0))?, rt::k(K + 34 /* housing */).clone()])]));
    rt::gset(n::G__MONEY, rt::pattern(rt::k(K + 35), &V::Int(2))?);
    rt::gset(n::G_LETTER_LINES, rt::k(K + 36).clone());
    rt::gset(n::G_BILL_LINES, rt::k(K + 37).clone());
    rt::gset(n::G_NOT_YET_LINES, rt::k(K + 38).clone());
    rt::gset(n::G__AMOUNT, rt::pattern(rt::k(K + 39), &V::Int(0))?);
    rt::gset(n::G__DATE, rt::pattern(rt::k(K + 40), &V::Int(2))?);
    rt::gset(n::G__ask_for_what_is_missing, rt::def(&SIG__ask_for_what_is_missing, vec![], self::_ask_for_what_is_missing));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    rt::gset(n::G__pick, rt::def(&SIG__pick, vec![], self::_pick));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
