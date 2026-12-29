//! Generated from `bot/knowledge/whenbuy.py` by tools/py2rs.py.
//!
//! When to buy things: the month a mattress, a sofa, a car or a coat is cheapest.
//!
//! A "when" question is not a "which one" question. "When is the best time to buy a mattress" was
//! answered with how to choose a mattress, "when should i buy a new car" with how to pick a car and
//! "when is the best time to buy a winter coat" with what to look for in a coat: fluent, about the
//! same object, and no answer to the question that was asked. The choosing rows in
//! bot/knowledge/shopping.py are about the object and this domain is about the calendar, so a line
//! that asks the calendar question reaches a row here.
//!
//! Each row is an item, the weeks it is actually cheap, and the one thing that catches people out.
//! The facts are the retail calendar everybody can check: the January sales, the Black Friday week
//! at the end of November, the end of a season for the things that season sells, and the quiet
//! months at a car dealer. Where a "sale" price is not a real discount - mattresses, most of all -
//! the row says so instead of pretending.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 283;
const K: u32 = 53094;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 22846;
    pub const G_asks_where_a_shop_answers: u32 = 22847;
    pub const G_entry: u32 = 22848;
    pub const G_ANSWERS: u32 = 22849;
    pub const G_TIME_ASK: u32 = 22850;
    pub const G_TIME_ASK_SHAPE: u32 = 22851;
    pub const G_WHEN_ASKING: u32 = 22852;
    pub const G_PRICE_ASK: u32 = 22853;
    pub const G_WHEN_ASK: u32 = 22854;
    pub const G_PERIOD_NOUNS: u32 = 22855;
    pub const G_PERIOD_PREPOSITION: u32 = 22856;
    pub const G_COMPARING: u32 = 22857;
    pub const G__a_period_beside_a_comparison: u32 = 22858;
    pub const G_NOT_THE_CALENDAR: u32 = 22859;
    pub const G__HAS_FAILED: u32 = 22860;
    pub const G__BUY_THE_NEXT: u32 = 22861;
    pub const G__line: u32 = 22862;
    pub const G__says_it: u32 = 22863;
    pub const G__one_edit_apart: u32 = 22864;
    pub const G__asks_the_calendar: u32 = 22865;
    pub const G__avoid_for: u32 = 22866;
    pub const G__whenbuy: u32 = 22867;
    pub const G_WHEN_TO_BUY: u32 = 22868;
    pub const G_SALES_CALENDAR: u32 = 22869;
    pub const G__general_sales: u32 = 22870;
    pub const G__christmas: u32 = 22871;
    pub const G_ENTRIES: u32 = 22872;
}


/// True when a period named after a preposition is being compared: "cheaper in the summer months".
pub fn _a_period_beside_a_comparison(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_at = V::Undef;
    let mut v_word = V::Undef;
    v_words = rt::split(&v_line)?;
    if (!{ let mut r1 = false;
    'g1: for x2 in rt::iter(&v_words)? {
    let v_word = x2;
    if rt::contains(&rt::g(n::G_COMPARING), &v_word)? { r1 = true; break 'g1; }
    }
r1 } && !{ let mut r3 = false;
    'g3: for x4 in rt::iter(rt::k(K + 0))? {
    let v_phrase = x4;
    if rt::contains(&v_line, &v_phrase)? { r3 = true; break 'g3; }
    }
r3 }) {
        return Ok(V::Bool(false));
    }
    'l6: for x5 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w7 = x5;
        let u7 = rt::unpack(&w7, 2)?;
        v_at = u7[0].clone();
        v_word = u7[1].clone();
        if !rt::contains(&rt::g(n::G_PERIOD_NOUNS), &v_word)? {
            continue 'l6;
        }
        if { let mut r8 = false;
        'g8: for x9 in rt::iter(&rt::slice(&v_words, &rt::b(B::max, &[V::Int(0), rt::sub(&v_at, &V::Int(3))?], &[])?, &v_at, &V::None)?)? {
        let v_before = x9;
        if rt::contains(&rt::g(n::G_PERIOD_PREPOSITION), &v_before)? { r8 = true; break 'g8; }
        }
r8 } {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_period_beside_a_comparison: rt::Sig = rt::Sig { name: "_a_period_beside_a_comparison", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The line as words, from the reading, so a row reads the same text the matcher did.
pub fn _line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_reading_ = V::Undef;
    let mut v_text = V::Undef;
    v_reading_ = { let o11 = v_understood.clone(); if rt::truthy(&o11) { o11 } else { V::dict(rt::Dict::default()) } };
    v_text = { let o13 = rt::get(&v_reading_, rt::k(K + 3 /* clean */))?; if rt::truthy(&o13) { o13 } else { { let o12 = rt::get(&v_reading_, rt::k(K + 2 /* norm_text */))?; if rt::truthy(&o12) { o12 } else { rt::k(K + 1 /*  */).clone() } } } };
    if (!rt::truthy(&v_text) && rt::truthy(&rt::get(&v_reading_, rt::k(K + 4 /* words */))?)) {
        v_text = rt::method(rt::k(K + 5 /*   */), "join", &[rt::index(&v_reading_, rt::k(K + 4 /* words */))?], &[])?;
    }
    return Ok(rt::add(&rt::add(rt::k(K + 5 /*   */), &rt::lower(&rt::str(&v_text))?)?, rt::k(K + 5 /*   */))?);
}
static SIG__line: rt::Sig = rt::Sig { name: "_line", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line has this word itself, not just a word the matcher's families cover.
///
/// The tables list both forms of everything that comes in two ("tv"/"tvs", "sofa"/"sofas"), so
/// asking for the word itself costs nothing. It is here because a family can be a coincidence:
/// the family of "telly" is "tell", so "when do i tell work im pregnant" and "when should i tell
/// my mum" were answered with the price of a new television. "tell" is not "telly".
pub fn _says_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_name = a[1].clone();
    let mut v_forms = V::Undef;
    let mut v_word = V::Undef;
    v_forms = rt::set(vec![v_name.clone(), rt::add(&v_name, rt::k(K + 6 /* s */))?, rt::add(&v_name, rt::k(K + 7 /* es */))?])?;
    if rt::truthy(&rt::method(&v_name, "endswith", &[rt::k(K + 6 /* s */).clone()], &[])?) {
        let _ = rt::method(&v_forms, "add", &[rt::slice(&v_name, &V::None, &V::Int(-1), &V::None)?], &[])?;
    }
    if { let mut r14 = false;
    'g14: for x15 in rt::iter(&v_forms)? {
    let v_form = x15;
    if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 8 /* (?<![a-z]) */), &rt::b(B::re_escape, &[v_form.clone()], &[])?)?, rt::k(K + 9 /* (?![a-z]) */))?, v_line.clone()], &[])?) { r14 = true; break 'g14; }
    }
r14 } {
        return Ok(V::Bool(true));
    }
    if (rt::contains(&v_name, rt::k(K + 5 /*   */))? || rt::lt(&V::int(rt::len(&v_name)?), &V::Int(6))?) {
        return Ok(V::Bool(false));
    }
    'l17: for x16 in rt::iter(&rt::split(&v_line)?)? {
        v_word = x16;
        v_word = rt::method(&v_word, "strip", &[rt::k(K + 10 /* .,!?;:'\"() */).clone()], &[])?;
        if (rt::ge(&V::int(rt::len(&v_word)?), &V::Int(5))? && rt::truthy(&self::_one_edit_apart(&[v_word.clone(), v_name.clone()])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__says_it: rt::Sig = rt::Sig { name: "_says_it", params: &["line", "name"], positional: 2, vararg: false, kwarg: false };

/// True when `typed` is `name` with one letter added, dropped or swapped.
pub fn _one_edit_apart(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_typed = a[0].clone();
    let mut v_name = a[1].clone();
    let mut v_short = V::Undef;
    let mut v_long_ = V::Undef;
    if rt::gt(&rt::b(B::abs, &[rt::sub(&V::int(rt::len(&v_typed)?), &V::int(rt::len(&v_name)?))?], &[])?, &V::Int(1))? {
        return Ok(V::Bool(false));
    }
    if rt::eq(&V::int(rt::len(&v_typed)?), &V::int(rt::len(&v_name)?)) {
        return Ok(V::Bool(rt::le(&rt::b(B::sum, &[rt::generator({ let mut l18: Vec<V> = Vec::new();
        for x19 in rt::iter(&rt::b(B::zip, &[v_typed.clone(), v_name.clone()], &[])?)? {
        let u20 = rt::unpack(&x19, 2)?;
        let v_a = u20[0].clone();
        let v_b = u20[1].clone();
        if !!rt::eq(&v_a, &v_b) { continue; }
        l18.push(V::Int(1));
        }
l18 })], &[])?, &V::Int(1))?));
    }
    let w21 = if rt::lt(&V::int(rt::len(&v_typed)?), &V::int(rt::len(&v_name)?))? { V::tuple(vec![v_typed.clone(), v_name.clone()]) } else { V::tuple(vec![v_name.clone(), v_typed.clone()]) };
    let u21 = rt::unpack(&w21, 2)?;
    v_short = u21[0].clone();
    v_long_ = u21[1].clone();
    return Ok(V::Bool({ let mut r22 = false;
    'g22: for x23 in rt::iter(&rt::b(B::range, &[V::int(rt::len(&v_long_)?)], &[])?)? {
    let v_i = x23;
    if rt::eq(&rt::add(&rt::slice(&v_long_, &V::None, &v_i, &V::None)?, &rt::slice(&v_long_, &rt::add(&v_i, &V::Int(1))?, &V::None, &V::None)?)?, &v_short) { r22 = true; break 'g22; }
    }
r22 }));
}
static SIG__one_edit_apart: rt::Sig = rt::Sig { name: "_one_edit_apart", params: &["typed", "name"], positional: 2, vararg: false, kwarg: false };

/// True when the line asks when, and is not a how-long/repair/care question wearing a when.
///
/// The row's own item is taken out of the line first: "a washing machine" carries the word
/// "washing", which is how a care question is said, and reading it as one would stand the row
/// down for every washing-machine line it exists to answer.
pub fn _asks_the_calendar(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_own = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_name = V::Undef;
    let mut v_ask = V::Undef;
    let mut v_compared_period = V::Undef;
    v_line = self::_line(&[v_understood.clone()])?;
    if (rt::truthy(&v_own) && !{ let mut r24 = false;
    'g24: for x25 in rt::iter(&v_own)? {
    let v_name = x25;
    if rt::truthy(&self::_says_it(&[v_line.clone(), v_name.clone()])?) { r24 = true; break 'g24; }
    }
r24 }) {
        return Ok(V::Bool(false));
    }
    'l27: for x26 in rt::iter(&v_own)? {
        v_name = x26;
        v_line = rt::method(&v_line, "replace", &[rt::add(&rt::add(rt::k(K + 5 /*   */), &v_name)?, rt::k(K + 5 /*   */))?, rt::k(K + 5 /*   */).clone()], &[])?;
        v_line = rt::method(&v_line, "replace", &[rt::add(&rt::add(rt::k(K + 5 /*   */), &v_name)?, rt::k(K + 11 /* s  */))?, rt::k(K + 5 /*   */).clone()], &[])?;
    }
    v_ask = V::list({ let mut l28: Vec<V> = Vec::new();
    for x29 in rt::iter(&rt::g(n::G_TIME_ASK))? {
    let v_phrase = x29;
    if !rt::contains(&v_line, &v_phrase)? { continue; }
    l28.push(v_phrase.clone());
    }
l28 });
    v_compared_period = self::_a_period_beside_a_comparison(&[v_line.clone()])?;
    if !({ let mut r30 = false;
    'g30: for x31 in rt::iter(&rt::g(n::G_TIME_ASK_SHAPE))? {
    let v_shape = x31;
    if rt::truthy(&rt::method(&v_shape, "search", &[v_line.clone()], &[])?) { r30 = true; break 'g30; }
    }
r30 } || rt::truthy(&v_compared_period)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&v_ask) && !rt::truthy(&V::list({ let mut l32: Vec<V> = Vec::new();
    for x33 in rt::iter(&v_ask)? {
    let v_phrase = x33;
    if !!rt::eq_str(&v_phrase, "when") { continue; }
    l32.push(v_phrase.clone());
    }
l32 }))) {
        if !{ let mut r34 = false;
        'g34: for x35 in rt::iter(&rt::g(n::G_WHEN_ASKING))? {
        let v_phrase = x35;
        if rt::contains(&v_line, &v_phrase)? { r34 = true; break 'g34; }
        }
r34 } {
            return Ok(V::Bool(false));
        }
    }
    if ({ let mut r36 = false;
    'g36: for x37 in rt::iter(&rt::g(n::G__HAS_FAILED))? {
    let v_phrase = x37;
    if rt::contains(&v_line, &v_phrase)? { r36 = true; break 'g36; }
    }
r36 } && !{ let mut r38 = false;
    'g38: for x39 in rt::iter(&rt::g(n::G__BUY_THE_NEXT))? {
    let v_phrase = x39;
    if rt::contains(&v_line, &v_phrase)? { r38 = true; break 'g38; }
    }
r38 }) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!{ let mut r40 = false;
    'g40: for x41 in rt::iter(&rt::g(n::G_NOT_THE_CALENDAR))? {
    let v_phrase = x41;
    if rt::contains(&v_line, &v_phrase)? { r40 = true; break 'g40; }
    }
r40 }));
}
static SIG__asks_the_calendar: rt::Sig = rt::Sig { name: "_asks_the_calendar", params: &["understood", "own"], positional: 2, vararg: false, kwarg: false };

/// The care words, less the ones the row's own item is written with.
///
/// "washing machine" is spelt with the word that says a care question ("wash"), and an avoid
/// word matches the forms of a word, so a token comparison is not enough: the two are compared
/// the way the matcher compares them.
pub fn _avoid_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_own = a[0].clone();
    return Ok(V::tuple({ let mut l42: Vec<V> = Vec::new();
    for x43 in rt::iter(&rt::g(n::G_NOT_THE_CALENDAR))? {
    let v_word = x43;
    if !!{ let mut r44 = false;
    'g44: for x45 in rt::iter(&v_own)? {
    let v_name = x45;
    for x46 in rt::iter(&rt::split(&v_name)?)? {
    let v_one = x46;
    if (rt::truthy(&rt::method(&v_one, "startswith", &[v_word.clone()], &[])?) || rt::truthy(&rt::method(&v_word, "startswith", &[v_one.clone()], &[])?)) { r44 = true; break 'g44; }
    }
    }
r44 } { continue; }
    l42.push(v_word.clone());
    }
l42 }));
}
static SIG__avoid_for: rt::Sig = rt::Sig { name: "_avoid_for", params: &["own"], positional: 1, vararg: false, kwarg: false };

/// A calendar row's answer, and None for a line that is not asking the calendar question.
pub fn _whenbuy(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_own = a[1].clone();
    let mut v_answer = V::Undef;
    v_answer = { static SIG: rt::Sig = rt::Sig { name: "answer", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; let v_own = v_own.clone(); let v_reply = v_reply.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    if !rt::truthy(&self::_asks_the_calendar(&[v_understood.clone(), v_own.clone()])?) {
        return Ok(V::None);
    }
    return Ok(v_reply.clone());
}) };
    return Ok(v_answer.clone());
}
static SIG__whenbuy: rt::Sig = rt::Sig { name: "_whenbuy", params: &["reply", "own"], positional: 2, vararg: false, kwarg: false };

/// The whole-year calendar, for a line that asks when things are on sale and names no item.
pub fn _general_sales(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    if !rt::truthy(&self::_asks_the_calendar(&[v_understood.clone(), rt::default(n::G__asks_the_calendar, 1)])?) {
        return Ok(V::None);
    }
    return Ok(rt::g(n::G_SALES_CALENDAR));
}
static SIG__general_sales: rt::Sig = rt::Sig { name: "_general_sales", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A tree is bought in December; the decorations are bought in the January after.
///
/// Both are the same calendar question and the opposite answer, so the line leads: "when should
/// i buy a christmas tree" is mid-December, "when are decorations cheapest" is the first week of
/// January, and a line that names neither gets both halves in that order.
pub fn _christmas(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_doing = V::Undef;
    let mut v_gone = V::Undef;
    let mut v_tree = V::Undef;
    let mut v_lights = V::Undef;
    if !rt::truthy(&self::_asks_the_calendar(&[v_understood.clone(), rt::default(n::G__asks_the_calendar, 1)])?) {
        return Ok(V::None);
    }
    v_line = self::_line(&[v_understood.clone()])?;
    v_doing = V::Bool({ let mut r47 = false;
    'g47: for x48 in rt::iter(rt::k(K + 13))? {
    let v_one = x48;
    if rt::contains(&v_line, &v_one)? { r47 = true; break 'g47; }
    }
r47 });
    v_gone = V::Bool({ let mut r49 = false;
    'g49: for x50 in rt::iter(rt::k(K + 14))? {
    let v_one = x50;
    if rt::contains(&v_line, &v_one)? { r49 = true; break 'g49; }
    }
r49 });
    if (rt::truthy(&v_doing) && rt::truthy(&v_gone)) {
        return Ok(V::None);
    }
    v_tree = V::Bool({ let mut r51 = false;
    'g51: for x52 in rt::iter(rt::k(K + 15))? {
    let v_one = x52;
    if rt::contains(&v_line, &v_one)? { r51 = true; break 'g51; }
    }
r51 });
    v_lights = V::Bool({ let mut r53 = false;
    'g53: for x54 in rt::iter(rt::k(K + 16))? {
    let v_one = x54;
    if rt::contains(&v_line, &v_one)? { r53 = true; break 'g53; }
    }
r53 });
    if (rt::truthy(&v_tree) && !rt::truthy(&v_lights)) {
        return Ok(rt::k(K + 17).clone());
    }
    if (rt::truthy(&v_lights) && !rt::truthy(&v_tree)) {
        return Ok(rt::k(K + 18).clone());
    }
    return Ok(rt::k(K + 19).clone());
}
static SIG__christmas: rt::Sig = rt::Sig { name: "_christmas", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_asks_where_a_shop_answers, rt::import_from(crate::knowledge::lookup::ID, "asks_where_a_shop_answers")?);
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 20).clone());
    rt::gset(n::G_TIME_ASK, rt::k(K + 21).clone());
    rt::gset(n::G_TIME_ASK_SHAPE, V::tuple({ let mut l55: Vec<V> = Vec::new();
    for x56 in rt::iter(&rt::g_checked(n::G_TIME_ASK, "TIME_ASK")?)? {
    let v_phrase = x56;
    l55.push(rt::pattern(&rt::add(&rt::add(rt::k(K + 5 /*   */), &rt::b(B::re_escape, &[v_phrase.clone()], &[])?)?, rt::k(K + 22 /* s?  */))?, &V::Int(0))?);
    }
l55 }));
    rt::gset(n::G_WHEN_ASKING, rt::k(K + 23).clone());
    rt::gset(n::G_PRICE_ASK, rt::k(K + 24).clone());
    rt::gset(n::G_WHEN_ASK, rt::add(&rt::g_checked(n::G_TIME_ASK, "TIME_ASK")?, &rt::g_checked(n::G_PRICE_ASK, "PRICE_ASK")?)?);
    rt::gset(n::G_PERIOD_NOUNS, rt::k(K + 25).clone());
    rt::gset(n::G_PERIOD_PREPOSITION, rt::k(K + 26).clone());
    rt::gset(n::G_COMPARING, rt::k(K + 27).clone());
    rt::gset(n::G__a_period_beside_a_comparison, rt::def(&SIG__a_period_beside_a_comparison, vec![], self::_a_period_beside_a_comparison));
    rt::gset(n::G_NOT_THE_CALENDAR, rt::k(K + 28).clone());
    rt::gset(n::G__HAS_FAILED, rt::k(K + 29).clone());
    rt::gset(n::G__BUY_THE_NEXT, rt::k(K + 30).clone());
    rt::gset(n::G__line, rt::def(&SIG__line, vec![], self::_line));
    rt::gset(n::G__says_it, rt::def(&SIG__says_it, vec![], self::_says_it));
    rt::gset(n::G__one_edit_apart, rt::def(&SIG__one_edit_apart, vec![], self::_one_edit_apart));
    rt::gset(n::G__asks_the_calendar, rt::def(&SIG__asks_the_calendar, vec![V::Undef, rt::k(K + 31).clone()], self::_asks_the_calendar));
    rt::gset(n::G__avoid_for, rt::def(&SIG__avoid_for, vec![], self::_avoid_for));
    rt::gset(n::G__whenbuy, rt::def(&SIG__whenbuy, vec![], self::_whenbuy));
    rt::gset(n::G_WHEN_TO_BUY, rt::k(K + 32).clone());
    rt::gset(n::G_SALES_CALENDAR, rt::k(K + 33).clone());
    rt::gset(n::G__general_sales, rt::def(&SIG__general_sales, vec![], self::_general_sales));
    rt::gset(n::G__christmas, rt::def(&SIG__christmas, vec![], self::_christmas));
    rt::gset(n::G_ENTRIES, rt::add(&V::list({ let mut l57: Vec<V> = Vec::new();
    for x58 in rt::iter(&rt::g_checked(n::G_WHEN_TO_BUY, "WHEN_TO_BUY")?)? {
    let u59 = rt::unpack(&x58, 2)?;
    let v_words = u59[0].clone();
    let v_reply = u59[1].clone();
    l57.push(crate::knowledge::lookup::entry(&[rt::add(rt::k(K + 34 /* whenbuy- */), &rt::method(&rt::index(&v_words, &V::Int(0))?, "replace", &[rt::k(K + 5 /*   */).clone(), rt::k(K + 35 /* - */).clone()], &[])?)?, V::tuple(vec![v_words.clone(), rt::g_checked(n::G_WHEN_ASK, "WHEN_ASK")?]), self::_whenbuy(&[v_reply.clone(), v_words.clone()])?, self::_avoid_for(&[v_words.clone()])?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok(V::Bool(!rt::truthy(&crate::knowledge::lookup::asks_where_a_shop_answers(&[v_understood.clone()])?)))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
    }
l57 }), &V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 36 /* whenbuy-christmas */).clone(), V::tuple(vec![rt::k(K + 37).clone(), rt::g_checked(n::G_WHEN_ASK, "WHEN_ASK")?]), rt::g(n::G__christmas), self::_avoid_for(&[rt::k(K + 38).clone()])?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok(V::Bool(!rt::truthy(&crate::knowledge::lookup::asks_where_a_shop_answers(&[v_understood.clone()])?)))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 39 /* whenbuy-sales-calendar */).clone(), rt::k(K + 40).clone(), rt::g(n::G__general_sales), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]))?);
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
