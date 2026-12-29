//! Generated from `bot/knowledge/prices.py` by tools/py2rs.py.
//!
//! What an everyday thing costs: the price of a pint, a loaf, a bottle of wine.
//!
//! The answers lane owns this domain. A price on a shelf moves, so nothing here is a live figure -
//! but "how much is a pint of beer" and "how much does a loaf cost" had no card at all, and the rows
//! that took them answered a different question: the 14-units-a-week limit for the pint, a wine
//! pairing for the bottle, and "Prices move too fast for me to know. A quick look at the seller's own
//! site will beat any guess" for the milk, which is a shop rather than a price.
//!
//! What is held here is the ordinary range, the year it was written, and what makes the top of the
//! range, because that is the part that stays true: a supermarket pint is a third of a pub one and
//! London is dearer than a small town. A line that asks how much it *weighs*, how much goes *in* a
//! cake, or how much is *too much* is another domain's question and this one stands down.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 251;
const K: u32 = 43393;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 20667;
    pub const G_entry: u32 = 20668;
    pub const G_ANSWERS: u32 = 20669;
    pub const G__ITEMS: u32 = 20670;
    pub const G__ITEM_NAMES: u32 = 20671;
    pub const G__ASKED: u32 = 20672;
    pub const G__A_FIGURE: u32 = 20673;
    pub const G__A_JUDGEMENT: u32 = 20674;
    pub const G__MONEY_WORD: u32 = 20675;
    pub const G__JUDGING: u32 = 20676;
    pub const G_a_price_is_judged: u32 = 20677;
    pub const G__PRICE: u32 = 20678;
    pub const G__NOT_A_PRICE: u32 = 20679;
    pub const G__NOT_AN_ITEM: u32 = 20680;
    pub const G__the_text: u32 = 20681;
    pub const G__a_price_was_asked: u32 = 20682;
    pub const G__the_item_reply: u32 = 20683;
    pub const G_ENTRIES: u32 = 20684;
}


/// True when the line brings a figure in money and asks whether it is a lot.
///
/// The cards that answer the subject itself stand down on this, because the question is about
/// the money: the verdict is put against the range the same thing sells at, which is what the
/// person's figure is being compared with.
///
///     a_price_is_judged("is 3 pounds a lot for a chicken")   -> True
///     a_price_is_judged("is 3 pounds a lot for a chicken") -> True
///     a_price_is_judged("how long do i roast a 4 pound chicken")  -> False
///     a_price_is_judged("how much is a chicken")                  -> False
pub fn a_price_is_judged(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    v_text = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__JUDGING), "search", &[v_text.clone()], &[])?)));
}
static SIG_a_price_is_judged: rt::Sig = rt::Sig { name: "a_price_is_judged", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The line as it was said, from the reading every entry is handed.
pub fn _the_text(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_words = V::Undef;
    if !rt::isa(&v_reading, &[B::dict]) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_text = { let o2 = rt::get(&v_reading, rt::k(K + 3 /* clean */))?; if rt::truthy(&o2) { o2 } else { rt::get(&v_reading, rt::k(K + 2 /* text */))? } };
    if !rt::truthy(&v_text) {
        v_words = rt::get(&v_reading, rt::k(K + 4 /* words */))?;
        v_text = if rt::isa(&v_words, &[B::list, B::tuple]) { rt::method(rt::k(K + 0 /*   */), "join", &[v_words.clone()], &[])? } else { rt::k(K + 1 /*  */).clone() };
    }
    return Ok(rt::lower(&rt::str(&v_text))?);
}
static SIG__the_text: rt::Sig = rt::Sig { name: "_the_text", params: &["reading"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks what an everyday thing costs, and nothing else about it.
pub fn _a_price_was_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_judged = V::Undef;
    let mut v_figured = V::Undef;
    v_text = self::_the_text(&[v_reading.clone()])?;
    if (!rt::truthy(&v_text) || rt::truthy(&rt::method(&rt::g(n::G__NOT_AN_ITEM), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__NOT_A_PRICE), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    v_judged = V::Bool(rt::truthy(&rt::method(&rt::g(n::G__A_JUDGEMENT), "search", &[v_text.clone()], &[])?));
    v_figured = V::Bool(rt::truthy(&rt::method(&rt::g(n::G__A_FIGURE), "search", &[v_text.clone()], &[])?));
    if (rt::truthy(&v_judged) && !rt::truthy(&v_figured) && !rt::truthy(&rt::method(&rt::g(n::G__MONEY_WORD), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__PRICE), "search", &[v_text.clone()], &[])?) || (rt::truthy(&v_judged) && rt::truthy(&v_figured)))));
}
static SIG__a_price_was_asked: rt::Sig = rt::Sig { name: "_a_price_was_asked", params: &["reading", "memory"], positional: 2, vararg: false, kwarg: false };

/// The price of the one item the line names, or the general line when it names several.
pub fn _the_item_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_said = V::Undef;
    let mut v_named = V::Undef;
    let mut v_names = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_hit = V::Undef;
    let mut v_longest = V::Undef;
    let mut v_words = V::Undef;
    v_text = self::_the_text(&[v_reading.clone()])?;
    v_said = V::list(vec![]);
    v_named = V::list(vec![]);
    'l4: for x3 in rt::iter(&rt::g(n::G__ITEMS))? {
        let w5 = x3;
        let u5 = rt::unpack(&w5, 2)?;
        v_names = u5[0].clone();
        v_reply = u5[1].clone();
        v_hit = V::list({ let mut l6: Vec<V> = Vec::new();
        for x7 in rt::iter(&v_names)? {
        let v_name = x7;
        if !rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 5 /* \\b */), &rt::b(B::re_escape, &[v_name.clone()], &[])?)?, rt::k(K + 5 /* \\b */))?, v_text.clone()], &[])?) { continue; }
        l6.push(v_name.clone());
        }
l6 });
        if rt::truthy(&v_hit) {
            let _ = rt::method(&v_named, "append", &[v_hit.clone()], &[])?;
            let _ = rt::method(&v_said, "append", &[v_reply.clone()], &[])?;
        }
    }
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    v_longest = V::list({ let mut l8: Vec<V> = Vec::new();
    for x9 in rt::iter(&v_named)? {
    let v_hit = x9;
    l8.push(rt::b(B::max, &[v_hit.clone()], &[("key", V::Builtin(B::len))])?);
    }
l8 });
    v_words = V::list({ let mut l10: Vec<V> = Vec::new();
    for x11 in rt::iter(&v_longest)? {
    let v_name = x11;
    l10.push(rt::sub(&rt::b(B::set, &[rt::split(&v_name)?], &[])?, &rt::const_set(rt::k(K + 6), true))?);
    }
l10 });
    v_said = V::list({ let mut l12: Vec<V> = Vec::new();
    for x13 in rt::iter(&rt::b(B::zip, &[v_said.clone(), v_words.clone()], &[])?)? {
    let u14 = rt::unpack(&x13, 2)?;
    let v_reply = u14[0].clone();
    let v_mine = u14[1].clone();
    if !!{ let mut r15 = false;
    'g15: for x16 in rt::iter(&v_words)? {
    let v_other = x16;
    if rt::lt(&v_mine, &v_other)? { r15 = true; break 'g15; }
    }
r15 } { continue; }
    l12.push(v_reply.clone());
    }
l12 });
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    if rt::gt(&V::int(rt::len(&v_said)?), &V::Int(1))? {
        return Ok(rt::add(rt::k(K + 7 /* As a rough guide, in 2025:  */), &rt::method(rt::k(K + 0 /*   */), "join", &[rt::slice(&v_said, &V::None, &V::Int(3), &V::None)?], &[])?)?);
    }
    return Ok(rt::add(&rt::index(&v_said, &V::Int(0))?, rt::k(K + 8))?);
}
static SIG__the_item_reply: rt::Sig = rt::Sig { name: "_the_item_reply", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 9).clone());
    rt::gset(n::G__ITEMS, rt::k(K + 10).clone());
    rt::gset(n::G__ITEM_NAMES, rt::b(B::tuple, &[rt::b(B::sorted, &[V::set({ let mut t17 = rt::Set::default();
    for x18 in rt::iter(&rt::g_checked(n::G__ITEMS, "_ITEMS")?)? {
    let u19 = rt::unpack(&x18, 2)?;
    let v_names = u19[0].clone();
    let v__ = u19[1].clone();
    for x20 in rt::iter(&v_names)? {
    let v_name = x20;
    let y17 = v_name.clone();
    rt::set_put(&mut t17, y17)?;
    }
    }
t17 })], &[])?], &[])?);
    rt::gset(n::G__ASKED, rt::k(K + 11).clone());
    rt::gset(n::G__A_FIGURE, rt::pattern(rt::k(K + 12), &V::Int(0))?);
    rt::gset(n::G__A_JUDGEMENT, rt::pattern(rt::k(K + 13), &V::Int(0))?);
    rt::gset(n::G__MONEY_WORD, rt::pattern(rt::k(K + 14), &V::Int(0))?);
    rt::gset(n::G__JUDGING, rt::pattern(rt::k(K + 15), &V::Int(2))?);
    rt::gset(n::G_a_price_is_judged, rt::def(&SIG_a_price_is_judged, vec![], self::a_price_is_judged));
    rt::gset(n::G__PRICE, rt::pattern(rt::k(K + 16), &V::Int(0))?);
    rt::gset(n::G__NOT_A_PRICE, rt::pattern(rt::k(K + 17), &V::Int(0))?);
    rt::gset(n::G__NOT_AN_ITEM, rt::pattern(rt::k(K + 18), &V::Int(0))?);
    rt::gset(n::G__the_text, rt::def(&SIG__the_text, vec![], self::_the_text));
    rt::gset(n::G__a_price_was_asked, rt::def(&SIG__a_price_was_asked, vec![V::Undef, V::None], self::_a_price_was_asked));
    rt::gset(n::G__the_item_reply, rt::def(&SIG__the_item_reply, vec![], self::_the_item_reply));
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 19 /* everyday-prices */).clone(), V::tuple(vec![rt::g_checked(n::G__ASKED, "_ASKED")?, rt::g_checked(n::G__ITEM_NAMES, "_ITEM_NAMES")?]), rt::g(n::G__the_item_reply), rt::k(K + 20).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_price_was_asked), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
