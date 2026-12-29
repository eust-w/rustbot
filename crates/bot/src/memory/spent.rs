//! Generated from `bot/memory/spent.py` by tools/py2rs.py.
//!
//! What they have told you they spent, and what they ask about it afterwards.
//!
//! People report money as it goes out - "i spent 300 on food this month", "i paid 80 for the
//! train", "40 on a takeaway" - and then ask the one question that needs the bot to have kept it:
//!
//!     i spent 300 on food this month
//!     how much have i spent      before  I'm not sure about that one, sorry - I'd rather not guess.
//!                                       A quick search online will get you a solid answer.
//!                                now     You've told me 300 on food this month. Tell me the rest
//!                                        and I'll keep a tally.
//!     how much did i spend on food   before  a cooking tip about shopping with a list
//!                                    now     You told me 300 on food this month.
//!
//! Nothing here writes to the store. Every line the person typed is in `memory["turns"]`, so the
//! tally is read from what they actually said: a spend the store did not file is still a spend they
//! reported, and a reading that only reads cannot file the wrong thing.
//!
//! Guards, because a money word is everywhere:
//!
//! * the person has to be the one spending ("i spent", "we paid", "it cost me"), so a price asked
//!   about in the world ("how much does a pint cost", "how much is a train to leeds") is left to
//!   the knowledge base.
//! * the amount has to be a number in the line, and the thing it went on is what follows "on" or
//!   "for" ("on food", "for the train"). A line with a number and no thing ("i spent 300") is
//!   still a spend and is counted, with nothing named.
//! * an ask is only the ask. "how much have i spent" and "what did i spend on food" are read; a
//!   line with a spend in it is a report, not a question about one.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 375;
const K: u32 = 61842;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 28830;
    pub const G__MONEY: u32 = 28831;
    pub const G__CURRENCY: u32 = 28832;
    pub const G_SPENT: u32 = 28833;
    pub const G_COST: u32 = 28834;
    pub const G_BARE_ON: u32 = 28835;
    pub const G__WHEN_TAIL: u32 = 28836;
    pub const G__TAIL_OFF: u32 = 28837;
    pub const G__TRAILING: u32 = 28838;
    pub const G_ASK: u32 = 28839;
    pub const G_ON_A_THING: u32 = 28840;
    pub const G__ASK_FILLER: u32 = 28841;
    pub const G_CATEGORIES: u32 = 28842;
    pub const G__amount: u32 = 28843;
    pub const G__the_thing: u32 = 28844;
    pub const G__TWO_SPENDS: u32 = 28845;
    pub const G__SAID_AS_A_COST: u32 = 28846;
    pub const G__PEOPLE: u32 = 28847;
    pub const G__TWO_FIGURES: u32 = 28848;
    pub const G__A_PERIOD: u32 = 28849;
    pub const G__PAY_FOR: u32 = 28850;
    pub const G__PAY_THING: u32 = 28851;
    pub const G__a_bill: u32 = 28852;
    pub const G__an_age_not_a_bill: u32 = 28853;
    pub const G__one: u32 = 28854;
    pub const G__PLAIN: u32 = 28855;
    pub const G__PLAIN_BACK: u32 = 28856;
    pub const G__plain: u32 = 28857;
    pub const G_readings: u32 = 28858;
    pub const G_reading: u32 = 28859;
    pub const G_the_lines: u32 = 28860;
    pub const G_the_spends: u32 = 28861;
    pub const G_PRESENT_ASK: u32 = 28862;
    pub const G_A_POSSESSIVE_ASK: u32 = 28863;
    pub const G__named: u32 = 28864;
    pub const G__about: u32 = 28865;
    pub const G__family: u32 = 28866;
    pub const G_the_total: u32 = 28867;
    pub const G__listed: u32 = 28868;
    pub const G_answer: u32 = 28869;
    pub const G__HELD_SCALE: u32 = 28870;
    pub const G_HELD: u32 = 28871;
    pub const G_BUDGET_HELD: u32 = 28872;
    pub const G_SAVINGS_HELD: u32 = 28873;
    pub const G_ON_A_BUDGET: u32 = 28874;
    pub const G_THERE_LEFT: u32 = 28875;
    pub const G__A_COUNTED_NOUN: u32 = 28876;
    pub const G__A_CURRENCY_PLURAL: u32 = 28877;
    pub const G__A_TIME_SCOPE: u32 = 28878;
    pub const G__A_SCOPE_OF_A_THING: u32 = 28879;
    pub const G__A_MONEY_PLURAL: u32 = 28880;
    pub const G__A_PLURAL: u32 = 28881;
    pub const G__a_count_of_a_thing: u32 = 28882;
    pub const G__HELD_SCOPE: u32 = 28883;
    pub const G_LEFT: u32 = 28884;
    pub const G_AFFORD: u32 = 28885;
    pub const G__figure: u32 = 28886;
    pub const G__with_scale: u32 = 28887;
    pub const G__held_in: u32 = 28888;
    pub const G_the_held: u32 = 28889;
    pub const G__a_thing_to_buy: u32 = 28890;
    pub const G_A_PRICE: u32 = 28891;
    pub const G__the_price: u32 = 28892;
    pub const G__bare_thing: u32 = 28893;
    pub const G__ASK_WORDS: u32 = 28894;
    pub const G__only_the_ask: u32 = 28895;
    pub const G__nothing_before: u32 = 28896;
    pub const G_A_WHAT_IF: u32 = 28897;
    pub const G_A_LENGTH_NOT_MONEY: u32 = 28898;
    pub const G__the_what_if: u32 = 28899;
    pub const G_what_is_left: u32 = 28900;
}


/// The figure as the person typed it: 300, 12.50.
pub fn _amount(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_number = a[0].clone();
    return Ok(rt::strip(&{ let o1 = v_number.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } })?);
}
static SIG__amount: rt::Sig = rt::Sig { name: "_amount", params: &["number"], positional: 1, vararg: false, kwarg: false };

/// The thing the money went on, in the words the person used, or "".
pub fn _the_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_rest = a[0].clone();
    v_rest = rt::strip(&{ let o2 = v_rest.clone(); if rt::truthy(&o2) { o2 } else { rt::k(K + 0 /*  */).clone() } })?;
    if !rt::truthy(&v_rest) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_rest = rt::index(&rt::b(B::re_split, &[rt::k(K + 1 /* [,;.] */).clone(), v_rest.clone()], &[])?, &V::Int(0))?;
    v_rest = if rt::truthy(&rt::method(&rt::lower(&v_rest)?, "startswith", &[rt::k(K + 2).clone()], &[])?) { rt::b(B::re_sub, &[rt::k(K + 3 /* ^(?:at|in|on|for)\\s+ */).clone(), rt::k(K + 0 /*  */).clone(), v_rest.clone()], &[("flags", V::Int(2))])? } else { v_rest.clone() };
    v_rest = rt::method(&rt::g(n::G__WHEN_TAIL), "sub", &[rt::k(K + 0 /*  */).clone(), v_rest.clone()], &[])?;
    v_rest = rt::method(&rt::g(n::G__TAIL_OFF), "sub", &[rt::k(K + 0 /*  */).clone(), v_rest.clone()], &[])?;
    v_rest = rt::strip(&rt::method(&rt::g(n::G__TRAILING), "sub", &[rt::k(K + 0 /*  */).clone(), v_rest.clone()], &[])?)?;
    return Ok(if rt::gt(&V::int(rt::len(&v_rest)?), &V::Int(1))? { v_rest.clone() } else { rt::k(K + 0 /*  */).clone() });
}
static SIG__the_thing: rt::Sig = rt::Sig { name: "_the_thing", params: &["rest"], positional: 1, vararg: false, kwarg: false };

/// The money a line says a thing of theirs costs, or None.
pub fn _a_bill(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_pattern = V::Undef;
    let mut v_amount_group = V::Undef;
    let mut v_thing_group = V::Undef;
    let mut v_currency_group = V::Undef;
    let mut v_match = V::Undef;
    let mut v_thing = V::Undef;
    'l4: for x3 in rt::iter(&V::tuple(vec![V::tuple(vec![rt::g(n::G__SAID_AS_A_COST), V::Int(2), V::Int(1), V::Int(3)]), V::tuple(vec![rt::g(n::G__PAY_FOR), V::Int(1), V::Int(3), V::Int(2)]), V::tuple(vec![rt::g(n::G__PAY_THING), V::Int(1), V::Int(3), V::Int(2)])]))? {
        let w5 = x3;
        let u5 = rt::unpack(&w5, 4)?;
        v_pattern = u5[0].clone();
        v_amount_group = u5[1].clone();
        v_thing_group = u5[2].clone();
        v_currency_group = u5[3].clone();
        v_match = rt::method(&v_pattern, "search", &[v_text.clone()], &[])?;
        if !rt::truthy(&v_match) {
            continue 'l4;
        }
        v_thing = rt::method(&{ let o6 = rt::method(&v_match, "group", &[v_thing_group.clone()], &[])?; if rt::truthy(&o6) { o6 } else { rt::k(K + 0 /*  */).clone() } }, "strip", &[rt::k(K + 4 /*  ., */).clone()], &[])?;
        if !rt::truthy(&self::_family(&[v_thing.clone()])?) {
            continue 'l4;
        }
        if (!rt::truthy(&rt::method(&v_match, "group", &[v_currency_group.clone()], &[])?) && rt::truthy(&self::_an_age_not_a_bill(&[v_match.clone(), v_thing.clone(), v_pattern.clone()])?)) {
            continue 'l4;
        }
        return Ok({ let mut d7 = rt::Dict::default();
rt::dict_put(&mut d7, rt::k(K + 5 /* amount */).clone(), self::_amount(&[rt::method(&v_match, "group", &[v_amount_group.clone()], &[])?])?)?;
rt::dict_put(&mut d7, rt::k(K + 6 /* thing */).clone(), v_thing.clone())?;
V::dict(d7) });
    }
    return Ok(V::None);
}
static SIG__a_bill: rt::Sig = rt::Sig { name: "_a_bill", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether a cost said as a fact is really somebody's age.
pub fn _an_age_not_a_bill(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_match = a[0].clone();
    let mut v_thing = a[1].clone();
    let mut v_pattern = a[2].clone();
    if !rt::is(&v_pattern, &rt::g(n::G__SAID_AS_A_COST)) {
        return Ok(V::Bool(false));
    }
    if rt::meets(&rt::b(B::set, &[rt::split(&rt::lower(&v_thing)?)?], &[])?, &rt::g(n::G__PEOPLE))? {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__TWO_FIGURES), "match", &[{ let o8 = rt::slice(&rt::getattr(&v_match, "string")?, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?; if rt::truthy(&o8) { o8 } else { rt::k(K + 0 /*  */).clone() } }], &[])?)));
}
static SIG__an_age_not_a_bill: rt::Sig = rt::Sig { name: "_an_age_not_a_bill", params: &["match", "thing", "pattern"], positional: 3, vararg: false, kwarg: false };

/// The spend one clause reports, or None.
pub fn _one(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_match = V::Undef;
    v_match = rt::method(&rt::g(n::G_SPENT), "search", &[v_text.clone()], &[])?;
    if rt::truthy(&v_match) {
        return Ok({ let mut d9 = rt::Dict::default();
rt::dict_put(&mut d9, rt::k(K + 5 /* amount */).clone(), self::_amount(&[rt::method(&v_match, "group", &[V::Int(1)], &[])?])?)?;
rt::dict_put(&mut d9, rt::k(K + 6 /* thing */).clone(), self::_the_thing(&[rt::method(&v_match, "group", &[V::Int(2)], &[])?])?)?;
V::dict(d9) });
    }
    v_match = rt::method(&rt::g(n::G_COST), "search", &[v_text.clone()], &[])?;
    if rt::truthy(&v_match) {
        return Ok({ let mut d10 = rt::Dict::default();
rt::dict_put(&mut d10, rt::k(K + 5 /* amount */).clone(), self::_amount(&[rt::method(&v_match, "group", &[V::Int(1)], &[])?])?)?;
rt::dict_put(&mut d10, rt::k(K + 6 /* thing */).clone(), self::_the_thing(&[rt::method(&v_match, "group", &[V::Int(2)], &[])?])?)?;
V::dict(d10) });
    }
    v_match = rt::method(&rt::g(n::G_BARE_ON), "match", &[v_text.clone()], &[])?;
    if rt::truthy(&v_match) {
        return Ok({ let mut d11 = rt::Dict::default();
rt::dict_put(&mut d11, rt::k(K + 5 /* amount */).clone(), self::_amount(&[rt::method(&v_match, "group", &[V::Int(1)], &[])?])?)?;
rt::dict_put(&mut d11, rt::k(K + 6 /* thing */).clone(), self::_the_thing(&[rt::method(&v_match, "group", &[V::Int(2)], &[])?])?)?;
V::dict(d11) });
    }
    return Ok(self::_a_bill(&[v_text.clone()])?);
}
static SIG__one: rt::Sig = rt::Sig { name: "_one", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The line with the pronoun contractions spelled the way the readers expect.
pub fn _plain(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::method(&rt::g(n::G__PLAIN), "sub", &[{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["m"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_m = a[0].clone();
    Ok(rt::index(&rt::g(n::G__PLAIN_BACK), &rt::lower(&rt::method(&v_m, "group", &[V::Int(1)], &[])?)?)?)
}) }, v_text.clone()], &[])?);
}
static SIG__plain: rt::Sig = rt::Sig { name: "_plain", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Every spend a line reports, in the order they were said.
pub fn readings(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_found = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_spend = V::Undef;
    v_text = self::_plain(&[rt::method(rt::k(K + 7 /*   */), "join", &[rt::split(&rt::str(&{ let o12 = v_line.clone(); if rt::truthy(&o12) { o12 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?])?;
    if (!rt::truthy(&v_text) || rt::contains(&v_text, rt::k(K + 8 /* ? */))?) {
        return Ok(V::list(vec![]));
    }
    v_found = V::list(vec![]);
    'l14: for x13 in rt::iter(&rt::method(&rt::g(n::G__TWO_SPENDS), "split", &[v_text.clone()], &[])?)? {
        v_clause = x13;
        v_spend = self::_one(&[v_clause.clone()])?;
        if rt::truthy(&v_spend) {
            let _ = rt::method(&v_found, "append", &[v_spend.clone()], &[])?;
        }
    }
    return Ok(v_found.clone());
}
static SIG_readings: rt::Sig = rt::Sig { name: "readings", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The first spend a line reports, as {"amount": "300", "thing": "food"}, or None.
///
/// Only the person's own money counts, and only where the amount is in the line.
pub fn reading(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_found = V::Undef;
    v_found = self::readings(&[v_line.clone()])?;
    return Ok(if rt::truthy(&v_found) { rt::index(&v_found, &V::Int(0))? } else { V::None });
}
static SIG_reading: rt::Sig = rt::Sig { name: "reading", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// Every line the person has said this chat, oldest first, with `text` last if given.
pub fn the_lines(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_lines = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    v_lines = V::list(vec![]);
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 9 /* turns */))? } else { V::None };
    'l16: for x15 in rt::iter(&if rt::isa(&v_turns, &[B::list]) { v_turns.clone() } else { rt::k(K + 10).clone() })? {
        v_turn = x15;
        v_said = if rt::isa(&v_turn, &[B::dict]) { rt::str(&{ let o17 = rt::get(&{ let o19 = v_turn.clone(); if rt::truthy(&o19) { o19 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 11 /* user */))?; if rt::truthy(&o17) { o17 } else { rt::k(K + 0 /*  */).clone() } }) } else { rt::k(K + 0 /*  */).clone() };
        if rt::truthy(&rt::strip(&v_said)?) {
            let _ = rt::method(&v_lines, "append", &[v_said.clone()], &[])?;
        }
    }
    if (rt::truthy(&v_text) && (!rt::truthy(&v_lines) || !rt::eq(&rt::index(&v_lines, &V::Int(-1))?, &v_text))) {
        let _ = rt::method(&v_lines, "append", &[rt::str(&v_text)], &[])?;
    }
    return Ok(v_lines.clone());
}
static SIG_the_lines: rt::Sig = rt::Sig { name: "the_lines", params: &["memory", "text"], positional: 2, vararg: false, kwarg: false };

/// What they have said they spent, oldest first: [{"amount", "thing", "line"}].
pub fn the_spends(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_found = V::Undef;
    let mut v_line = V::Undef;
    let mut v_spend = V::Undef;
    v_found = V::list(vec![]);
    'l21: for x20 in rt::iter(&self::the_lines(&[v_memory.clone(), v_text.clone()])?)? {
        v_line = x20;
        'l23: for x22 in rt::iter(&self::readings(&[v_line.clone()])?)? {
            v_spend = x22;
            let w24 = v_line.clone();
            rt::set_index(&v_spend, rt::k(K + 12 /* line */), w24)?;
            let _ = rt::method(&v_found, "append", &[v_spend.clone()], &[])?;
        }
    }
    return Ok(v_found.clone());
}
static SIG_the_spends: rt::Sig = rt::Sig { name: "the_spends", params: &["memory", "text"], positional: 2, vararg: false, kwarg: false };

/// Whether a spend went on the very thing the present-tense ask names.
///
/// Stricter than `_about`, which shares a family: "how much do i spend on water" is the water
/// bill they gave, not the electricity one that sits in the same family of bills.
pub fn _named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_wanted = a[1].clone();
    let p25_0 = rt::strip(&rt::lower(&{ let o26 = v_thing.clone(); if rt::truthy(&o26) { o26 } else { rt::k(K + 0 /*  */).clone() } })?)?;
    let p25_1 = rt::strip(&rt::lower(&{ let o27 = v_wanted.clone(); if rt::truthy(&o27) { o27 } else { rt::k(K + 0 /*  */).clone() } })?)?;
    v_thing = p25_0;
    v_wanted = p25_1;
    if (!rt::truthy(&v_thing) || !rt::truthy(&v_wanted)) {
        return Ok(V::Bool(false));
    }
    if (rt::contains(&v_thing, &v_wanted)? || rt::contains(&v_wanted, &v_thing)?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&v_wanted, "rstrip", &[rt::k(K + 13 /* s */).clone()], &[])?) && rt::contains(&v_thing, &rt::method(&v_wanted, "rstrip", &[rt::k(K + 13 /* s */).clone()], &[])?)?)));
}
static SIG__named: rt::Sig = rt::Sig { name: "_named", params: &["thing", "wanted"], positional: 2, vararg: false, kwarg: false };

/// Whether the thing a spend went on is the thing the ask names.
///
/// The ask often reaches for a broader word than the spend did: "40 on a takeaway" is money on
/// food, and "12.50 on lunch" is too, so "how much did i spend on food" counts both. Only the
/// words in one family are shared, so "how much did i spend on petrol" is still just petrol.
pub fn _about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_wanted = a[1].clone();
    let p28_0 = rt::lower(&v_thing)?;
    let p28_1 = rt::strip(&rt::lower(&v_wanted)?)?;
    v_thing = p28_0;
    v_wanted = p28_1;
    if !rt::truthy(&v_wanted) {
        return Ok(V::Bool(true));
    }
    if !rt::truthy(&v_thing) {
        return Ok(V::Bool(false));
    }
    if (rt::contains(&v_thing, &v_wanted)? || rt::contains(&v_wanted, &v_thing)? || (rt::truthy(&rt::method(&v_wanted, "rstrip", &[rt::k(K + 13 /* s */).clone()], &[])?) && rt::contains(&v_thing, &rt::method(&v_wanted, "rstrip", &[rt::k(K + 13 /* s */).clone()], &[])?)?)) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&self::_family(&[v_thing.clone()])?, "isdisjoint", &[self::_family(&[v_wanted.clone()])?], &[])?)));
}
static SIG__about: rt::Sig = rt::Sig { name: "_about", params: &["thing", "wanted"], positional: 2, vararg: false, kwarg: false };

/// The words one spend and one ask can both be named by: a broad name and its members.
pub fn _family(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_low = V::Undef;
    let mut v_name = V::Undef;
    let mut v_members = V::Undef;
    v_words = rt::b(B::set, &[], &[])?;
    v_low = rt::lower(&v_thing)?;
    'l30: for x29 in rt::iter(&rt::g(n::G_CATEGORIES))? {
        let w31 = x29;
        let u31 = rt::unpack(&w31, 2)?;
        v_name = u31[0].clone();
        v_members = u31[1].clone();
        if (rt::contains(&v_low, &v_name)? || { let mut r32 = false;
        'g32: for x33 in rt::iter(&v_members)? {
        let v_member = x33;
        if rt::contains(&v_low, &v_member)? { r32 = true; break 'g32; }
        }
r32 }) {
            let _ = rt::method(&v_words, "add", &[v_name.clone()], &[])?;
            let _ = rt::method(&v_words, "update", &[v_members.clone()], &[])?;
        }
    }
    return Ok(v_words.clone());
}
static SIG__family: rt::Sig = rt::Sig { name: "_family", params: &["thing"], positional: 1, vararg: false, kwarg: false };

/// The spends added up, as a figure that reads like the ones they typed.
pub fn the_total(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_spends = a[0].clone();
    let mut v_total = V::Undef;
    let mut v_spend = V::Undef;
    v_total = V::Float(0.0);
    'l35: for x34 in rt::iter(&v_spends)? {
        v_spend = x34;
        let r36: Result<(), rt::Exc> = 't36: {
            let z37 = rt::tr!('t36, rt::b(B::float, &[{ let o38 = rt::tr!('t36, rt::get(&v_spend, rt::k(K + 5 /* amount */))); if rt::truthy(&o38) { o38 } else { V::Int(0) } }], &[]));
            rt::tr!('t36, rt::iadd(&mut v_total, &z37));
            Ok(())
        };
        if let Err(e36) = r36 {
            if e36.is(&[rt::Kind::TypeError, rt::Kind::ValueError]) {
                continue 'l35;
            } else
            {
            return Err(e36);
            }
        }
    }
    if !rt::truthy(&v_total) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::lt(&rt::b(B::abs, &[rt::sub(&v_total, &rt::b(B::round, &[v_total.clone()], &[])?)?], &[])?, &V::Float(0.005))? {
        return Ok(rt::str(&rt::b(B::int, &[rt::b(B::round, &[v_total.clone()], &[])?], &[])?));
    }
    return Ok(rt::rem(rt::k(K + 14 /* %.2f */), &v_total)?);
}
static SIG_the_total: rt::Sig = rt::Sig { name: "the_total", params: &["spends"], positional: 1, vararg: false, kwarg: false };

/// "300 on food and 40 on the train".
pub fn _listed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_spends = a[0].clone();
    let mut v_parts = V::Undef;
    let mut v_spend = V::Undef;
    let mut v_thing = V::Undef;
    v_parts = V::list(vec![]);
    'l40: for x39 in rt::iter(&v_spends)? {
        v_spend = x39;
        v_thing = rt::get(&v_spend, rt::k(K + 6 /* thing */))?;
        let _ = rt::method(&v_parts, "append", &[rt::add(&rt::index(&v_spend, rt::k(K + 5 /* amount */))?, &if rt::truthy(&v_thing) { rt::add(rt::k(K + 15 /*  on  */), &v_thing)? } else { rt::k(K + 0 /*  */).clone() })?], &[])?;
    }
    if rt::eq(&V::int(rt::len(&v_parts)?), &V::Int(1)) {
        return Ok(rt::index(&v_parts, &V::Int(0))?);
    }
    return Ok(rt::add(&rt::add(&rt::method(rt::k(K + 16 /* ,  */), "join", &[rt::slice(&v_parts, &V::None, &V::Int(-1), &V::None)?], &[])?, rt::k(K + 17 /*  and  */))?, &rt::index(&v_parts, &V::Int(-1))?)?);
}
static SIG__listed: rt::Sig = rt::Sig { name: "_listed", params: &["spends"], positional: 1, vararg: false, kwarg: false };

/// The reply for "how much have i spent" and its many wordings, or None.
pub fn answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_past = V::Undef;
    let mut v_present = V::Undef;
    let mut v_wanted = V::Undef;
    let mut v_on = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_spends = V::Undef;
    v_said = rt::method(rt::k(K + 7 /*   */), "join", &[rt::split(&rt::str(&{ let o41 = v_text.clone(); if rt::truthy(&o41) { o41 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    v_past = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_ASK), "search", &[v_said.clone()], &[])?));
    v_present = V::Bool((rt::truthy(&rt::method(&rt::g(n::G_PRESENT_ASK), "search", &[v_said.clone()], &[])?) && !rt::truthy(&v_past)));
    if (!rt::truthy(&v_past) && !rt::truthy(&v_present)) {
        return Ok(V::None);
    }
    v_wanted = rt::k(K + 0 /*  */).clone();
    v_on = rt::method(&rt::g(n::G_ON_A_THING), "search", &[v_said.clone()], &[])?;
    if rt::truthy(&v_on) {
        v_wanted = rt::join(rt::k(K + 7 /*   */), { let mut l42: Vec<V> = Vec::new();
        for x43 in rt::iter(&rt::split(&rt::method(&v_on, "group", &[V::Int(1)], &[])?)?)? {
        let v_word = x43;
        if !!rt::contains(&rt::g(n::G__ASK_FILLER), &rt::lower(&v_word)?)? { continue; }
        l42.push(v_word.clone());
        }
l42 })?;
    }
    if rt::truthy(&v_present) {
        if !rt::truthy(&v_wanted) {
            v_mine = rt::method(&rt::g(n::G_A_POSSESSIVE_ASK), "search", &[v_said.clone()], &[])?;
            if rt::truthy(&v_mine) {
                v_wanted = rt::join(rt::k(K + 7 /*   */), { let mut l44: Vec<V> = Vec::new();
                for x45 in rt::iter(&rt::split(&rt::method(&v_mine, "group", &[V::Int(1)], &[])?)?)? {
                let v_word = x45;
                if !!rt::contains(&rt::g(n::G__ASK_FILLER), &rt::lower(&v_word)?)? { continue; }
                l44.push(v_word.clone());
                }
l44 })?;
            }
        }
        if !rt::truthy(&v_wanted) {
            return Ok(V::None);
        }
        v_spends = V::list({ let mut l46: Vec<V> = Vec::new();
        for x47 in rt::iter(&self::the_spends(&[v_memory.clone(), v_said.clone()])?)? {
        let v_spend = x47;
        if !rt::truthy(&self::_named(&[{ let o48 = rt::get(&v_spend, rt::k(K + 6 /* thing */))?; if rt::truthy(&o48) { o48 } else { rt::k(K + 0 /*  */).clone() } }, v_wanted.clone()])?) { continue; }
        l46.push(v_spend.clone());
        }
l46 });
        if !rt::truthy(&v_spends) {
            return Ok(V::None);
        }
    } else {
        v_spends = self::the_spends(&[v_memory.clone(), v_said.clone()])?;
    }
    if rt::truthy(&v_wanted) {
        v_spends = V::list({ let mut l49: Vec<V> = Vec::new();
        for x50 in rt::iter(&v_spends)? {
        let v_spend = x50;
        if !rt::truthy(&self::_about(&[{ let o51 = rt::get(&v_spend, rt::k(K + 6 /* thing */))?; if rt::truthy(&o51) { o51 } else { rt::k(K + 0 /*  */).clone() } }, v_wanted.clone()])?) { continue; }
        l49.push(v_spend.clone());
        }
l49 });
        if !rt::truthy(&v_spends) {
            return Ok(rt::add(&rt::add(rt::k(K + 18 /* You haven't told me what you spent on  */), &v_wanted)?, rt::k(K + 19 /* . Tell me and I'll keep a tally. */))?);
        }
        if rt::eq(&V::int(rt::len(&v_spends)?), &V::Int(1)) {
            return Ok(rt::add(&rt::add(rt::k(K + 20 /* You told me  */), &self::_listed(&[v_spends.clone()])?)?, rt::k(K + 21 /* . */))?);
        }
        return Ok(rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 22 /* You've told me  */), &self::_listed(&[v_spends.clone()])?)?, rt::k(K + 23 /*  -  */))?, &self::the_total(&[v_spends.clone()])?)?, rt::k(K + 15 /*  on  */))?, &v_wanted)?, rt::k(K + 24 /*  in all. */))?);
    }
    if !rt::truthy(&v_spends) {
        return Ok(rt::k(K + 25).clone());
    }
    if rt::eq(&V::int(rt::len(&v_spends)?), &V::Int(1)) {
        return Ok(rt::add(&rt::add(rt::k(K + 22 /* You've told me  */), &self::_listed(&[v_spends.clone()])?)?, rt::k(K + 26 /* . Tell me the rest and I'll keep a tally. */))?);
    }
    return Ok(rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 22 /* You've told me  */), &self::_listed(&[v_spends.clone()])?)?, rt::k(K + 23 /*  -  */))?, &self::the_total(&[v_spends.clone()])?)?, rt::k(K + 24 /*  in all. */))?);
}
static SIG_answer: rt::Sig = rt::Sig { name: "answer", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the figure in the line counts something, so it is not money of theirs.
pub fn _a_count_of_a_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_noun = V::Undef;
    let mut v_before = V::Undef;
    let mut v_word = V::Undef;
    'l53: for x52 in rt::iter(&rt::method(&rt::g(n::G__A_COUNTED_NOUN), "findall", &[v_text.clone()], &[])?)? {
        v_noun = x52;
        if !rt::contains(&rt::g(n::G__A_CURRENCY_PLURAL), &rt::lower(&v_noun)?)? {
            return Ok(V::Bool(true));
        }
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_SCOPE_OF_A_THING), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    v_before = if rt::contains(&v_text, rt::k(K + 27 /* there */))? { rt::index(&rt::method(&v_text, "split", &[rt::k(K + 27 /* there */).clone(), V::Int(1)], &[])?, &V::Int(0))? } else { rt::k(K + 0 /*  */).clone() };
    'l55: for x54 in rt::iter(&rt::method(&rt::g(n::G__A_PLURAL), "findall", &[v_before.clone()], &[])?)? {
        v_word = x54;
        v_word = rt::lower(&v_word)?;
        if (rt::contains(&rt::g(n::G__A_MONEY_PLURAL), &v_word)? || rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 28 /* ss */).clone()], &[])?)) {
            continue 'l55;
        }
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG__a_count_of_a_thing: rt::Sig = rt::Sig { name: "_a_count_of_a_thing", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// A sum of money the way the person's own figures read: 20, 14, 37.50.
pub fn _figure(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    v_value = rt::b(B::float, &[{ let o56 = v_value.clone(); if rt::truthy(&o56) { o56 } else { V::Int(0) } }], &[])?;
    if rt::lt(&rt::b(B::abs, &[rt::sub(&v_value, &rt::b(B::round, &[v_value.clone()], &[])?)?], &[])?, &V::Float(0.005))? {
        return Ok(rt::str(&rt::b(B::int, &[rt::b(B::round, &[v_value.clone()], &[])?], &[])?));
    }
    return Ok(rt::rem(rt::k(K + 14 /* %.2f */), &v_value)?);
}
static SIG__figure: rt::Sig = rt::Sig { name: "_figure", params: &["value"], positional: 1, vararg: false, kwarg: false };

/// A figure with the size word written after it: "6 thousand" -> "6000", "2k" -> "2000".
///
/// Pence ("50p") and plain pounds are left exactly as typed: only the size words multiply, so
/// the one thing this changes is the figure a person meant when they said how much they had.
pub fn _with_scale(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_number = a[0].clone();
    let mut v_word = a[1].clone();
    let mut v_value = V::Undef;
    v_word = rt::lower(&rt::strip(&{ let o57 = v_word.clone(); if rt::truthy(&o57) { o57 } else { rt::k(K + 0 /*  */).clone() } })?)?;
    if !(rt::truthy(&rt::method(&v_word, "startswith", &[rt::k(K + 29 /* k */).clone()], &[])?) || rt::truthy(&rt::method(&v_word, "startswith", &[rt::k(K + 30 /* thousand */).clone()], &[])?) || rt::truthy(&rt::method(&v_word, "startswith", &[rt::k(K + 31 /* grand */).clone()], &[])?)) {
        return Ok(v_number.clone());
    }
    let r58: Result<(), rt::Exc> = 't58: {
        v_value = rt::tr!('t58, rt::mul(&rt::tr!('t58, rt::b(B::float, &[v_number.clone()], &[])), &V::Int(1000)));
        Ok(())
    };
    if let Err(e58) = r58 {
        if e58.is(&[rt::Kind::TypeError, rt::Kind::ValueError]) {
            return Ok(v_number.clone());
        } else
        {
        return Err(e58);
        }
    }
    return Ok(if rt::lt(&rt::b(B::abs, &[rt::sub(&v_value, &rt::b(B::round, &[v_value.clone()], &[])?)?], &[])?, &V::Float(0.005))? { rt::str(&rt::b(B::int, &[rt::b(B::round, &[v_value.clone()], &[])?], &[])?) } else { v_number.clone() });
}
static SIG__with_scale: rt::Sig = rt::Sig { name: "_with_scale", params: &["number", "word"], positional: 2, vararg: false, kwarg: false };

/// The money one line says they have, as a figure, or None.
pub fn _held_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_match = V::Undef;
    let mut v_currency = V::Undef;
    let mut v_tail = V::Undef;
    v_text = self::_plain(&[rt::method(rt::k(K + 7 /*   */), "join", &[rt::split(&rt::str(&{ let o59 = v_line.clone(); if rt::truthy(&o59) { o59 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?])?;
    if (!rt::truthy(&v_text) || rt::contains(&v_text, rt::k(K + 8 /* ? */))?) {
        return Ok(V::None);
    }
    v_match = { let o61 = rt::method(&rt::g(n::G_BUDGET_HELD), "search", &[v_text.clone()], &[])?; if rt::truthy(&o61) { o61 } else { { let o60 = rt::method(&rt::g(n::G_ON_A_BUDGET), "search", &[v_text.clone()], &[])?; if rt::truthy(&o60) { o60 } else { rt::method(&rt::g(n::G_SAVINGS_HELD), "search", &[v_text.clone()], &[])? } } } };
    if rt::truthy(&v_match) {
        return Ok(self::_with_scale(&[rt::method(&v_match, "group", &[V::Int(1)], &[])?, rt::method(&v_match, "group", &[V::Int(2)], &[])?])?);
    }
    v_match = rt::method(&rt::g(n::G_THERE_LEFT), "search", &[v_text.clone()], &[])?;
    if (rt::truthy(&v_match) && !rt::truthy(&self::_a_count_of_a_thing(&[v_text.clone()])?)) {
        return Ok(self::_with_scale(&[rt::method(&v_match, "group", &[V::Int(1)], &[])?, rt::method(&v_match, "group", &[V::Int(2)], &[])?])?);
    }
    v_match = rt::method(&rt::g(n::G_HELD), "search", &[v_text.clone()], &[])?;
    if rt::truthy(&v_match) {
        let p62_0 = rt::strip(&{ let o63 = rt::method(&v_match, "group", &[V::Int(2)], &[])?; if rt::truthy(&o63) { o63 } else { rt::k(K + 0 /*  */).clone() } })?;
        let p62_1 = { let o64 = rt::method(&v_match, "group", &[V::Int(3)], &[])?; if rt::truthy(&o64) { o64 } else { rt::k(K + 0 /*  */).clone() } };
        v_currency = p62_0;
        v_tail = p62_1;
        if (!rt::truthy(&v_currency) && !rt::contains(&rt::method(&v_match, "group", &[V::Int(0)], &[])?, rt::k(K + 32 /* £ */))? && !rt::truthy(&rt::method(&rt::g(n::G__HELD_SCOPE), "match", &[v_tail.clone()], &[])?)) {
            return Ok(V::None);
        }
        if (!rt::truthy(&v_currency) && !rt::contains(&rt::method(&v_match, "group", &[V::Int(0)], &[])?, rt::k(K + 32 /* £ */))? && rt::truthy(&self::_a_count_of_a_thing(&[v_text.clone()])?)) {
            return Ok(V::None);
        }
        return Ok(self::_with_scale(&[rt::method(&v_match, "group", &[V::Int(1)], &[])?, rt::method(&v_match, "group", &[V::Int(2)], &[])?])?);
    }
    return Ok(V::None);
}
static SIG__held_in: rt::Sig = rt::Sig { name: "_held_in", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The money they last said they had this chat, as {"amount", "line"}, or None.
pub fn the_held(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_found = V::Undef;
    let mut v_line = V::Undef;
    let mut v_amount = V::Undef;
    v_found = V::None;
    'l66: for x65 in rt::iter(&self::the_lines(&[v_memory.clone(), v_text.clone()])?)? {
        v_line = x65;
        v_amount = self::_held_in(&[v_line.clone()])?;
        if !rt::is_none(&v_amount) {
            v_found = { let mut d67 = rt::Dict::default();
rt::dict_put(&mut d67, rt::k(K + 5 /* amount */).clone(), v_amount.clone())?;
rt::dict_put(&mut d67, rt::k(K + 12 /* line */).clone(), v_line.clone())?;
V::dict(d67) };
        }
    }
    return Ok(v_found.clone());
}
static SIG_the_held: rt::Sig = rt::Sig { name: "the_held", params: &["memory", "text"], positional: 2, vararg: false, kwarg: false };

/// The thing an affordability ask names, in the words they used: "a takeaway", "new shoes".
pub fn _a_thing_to_buy(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_thing = V::Undef;
    v_match = rt::method(&rt::g(n::G_AFFORD), "search", &[v_said.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_thing = 'n68: {     for x69 in rt::iter(&rt::method(&v_match, "groups", &[], &[])?)? {
    let v_group = x69;
    if !rt::truthy(&v_group) { continue; }
    break 'n68 v_group.clone();
    }
rt::k(K + 0 /*  */).clone() };
    v_thing = rt::index(&rt::b(B::re_split, &[rt::k(K + 33 /* [,.!?;] */).clone(), rt::method(rt::k(K + 7 /*   */), "join", &[rt::split(&v_thing)?], &[])?], &[])?, &V::Int(0))?;
    v_thing = rt::strip(&rt::method(&rt::g(n::G__TAIL_OFF), "sub", &[rt::k(K + 0 /*  */).clone(), rt::method(&rt::g(n::G__TRAILING), "sub", &[rt::k(K + 0 /*  */).clone(), v_thing.clone()], &[])?], &[])?)?;
    v_thing = rt::strip(&rt::b(B::re_sub, &[rt::k(K + 34 /* ^(?:it|that|one|anything)\\b */).clone(), rt::k(K + 0 /*  */).clone(), v_thing.clone()], &[])?)?;
    return Ok(if { let c70_0 = V::Int(1); let c70_1 = V::int(rt::len(&v_thing)?); rt::lt(&c70_0, &c70_1)? && { let c70_2 = V::Int(40); rt::lt(&c70_1, &c70_2)? } } { v_thing.clone() } else { rt::k(K + 0 /*  */).clone() });
}
static SIG__a_thing_to_buy: rt::Sig = rt::Sig { name: "_a_thing_to_buy", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The price a thing is named with, or None: "a 200 coat" -> 200.0.
///
/// The affordability question is a comparison, so the half people leave out has to be read out of
/// the line: without it the reply says a thing is covered by money it was never checked against.
pub fn _the_price(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_group = V::Undef;
    let mut v_value = V::Undef;
    let mut v_item = V::Undef;
    v_match = rt::method(&rt::g(n::G_A_PRICE), "search", &[rt::str(&{ let o71 = v_thing.clone(); if rt::truthy(&o71) { o71 } else { rt::k(K + 0 /*  */).clone() } })], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    'l73: for x72 in rt::iter(rt::k(K + 35))? {
        v_group = x72;
        v_value = rt::method(&v_match, "group", &[v_group.clone()], &[])?;
        if rt::truthy(&v_value) {
            return Ok(rt::b(B::float, &[rt::method(&v_value, "replace", &[rt::k(K + 36 /* , */).clone(), rt::k(K + 0 /*  */).clone()], &[])?], &[])?);
        }
    }
    v_item = { let o74 = rt::method(&v_match, "group", &[rt::k(K + 37 /* item */).clone()], &[])?; if rt::truthy(&o74) { o74 } else { rt::k(K + 0 /*  */).clone() } };
    if (rt::truthy(&rt::method(&v_item, "endswith", &[rt::k(K + 13 /* s */).clone()], &[])?) && !rt::truthy(&rt::method(&v_item, "endswith", &[rt::k(K + 28 /* ss */).clone()], &[])?)) {
        return Ok(V::None);
    }
    v_value = rt::b(B::float, &[rt::method(&{ let o75 = rt::method(&v_match, "group", &[rt::k(K + 39 /* bare */).clone()], &[])?; if rt::truthy(&o75) { o75 } else { rt::k(K + 38 /* 0 */).clone() } }, "replace", &[rt::k(K + 36 /* , */).clone(), rt::k(K + 0 /*  */).clone()], &[])?], &[])?;
    return Ok(if rt::ge(&v_value, &V::Int(10))? { v_value.clone() } else { V::None });
}
static SIG__the_price: rt::Sig = rt::Sig { name: "_the_price", params: &["thing"], positional: 1, vararg: false, kwarg: false };

/// The thing without the little word in front of it: "a holiday" -> "holiday".
pub fn _bare_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    return Ok(rt::b(B::re_sub, &[rt::k(K + 40 /* ^(?:a|an|the|some|my|our|any)\\s+ */).clone(), rt::k(K + 0 /*  */).clone(), rt::strip(&rt::str(&{ let o76 = v_thing.clone(); if rt::truthy(&o76) { o76 } else { rt::k(K + 0 /*  */).clone() } }))?], &[("flags", V::Int(2))])?);
}
static SIG__bare_thing: rt::Sig = rt::Sig { name: "_bare_thing", params: &["thing"], positional: 1, vararg: false, kwarg: false };

/// True when the line is the sum asked and nothing else: "how much is left", "can i afford it".
pub fn _only_the_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_words = V::Undef;
    v_words = V::list({ let mut l77: Vec<V> = Vec::new();
    for x78 in rt::iter(&rt::split(&rt::str(&{ let o79 = v_said.clone(); if rt::truthy(&o79) { o79 } else { rt::k(K + 0 /*  */).clone() } }))?)? {
    let v_word = x78;
    l77.push(rt::lower(&rt::method(&v_word, "strip", &[rt::k(K + 41 /* .,!?;:'\" */).clone()], &[])?)?);
    }
l77 });
    return Ok(V::Bool(!rt::truthy(&V::list({ let mut l80: Vec<V> = Vec::new();
    for x81 in rt::iter(&v_words)? {
    let v_word = x81;
    if !(rt::truthy(&v_word) && !rt::contains(&rt::g(n::G__ASK_WORDS), &v_word)?) { continue; }
    l80.push(v_word.clone());
    }
l80 }))));
}
static SIG__only_the_ask: rt::Sig = rt::Sig { name: "_only_the_ask", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// True when this line is the first thing said in the chat.
pub fn _nothing_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_text = a[1].clone();
    return Ok(V::Bool(rt::le(&V::int(rt::len(&self::the_lines(&[v_memory.clone(), v_text.clone()])?)?), &V::Int(1))?));
}
static SIG__nothing_before: rt::Sig = rt::Sig { name: "_nothing_before", params: &["memory", "text"], positional: 2, vararg: false, kwarg: false };

/// The sum with a spend in it that has not happened, or None.
pub fn _the_what_if(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_match = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_currency = V::Undef;
    let mut v_amount = V::Undef;
    let mut v_held = V::Undef;
    let mut v_had = V::Undef;
    let mut v_spends = V::Undef;
    let mut v_left = V::Undef;
    v_currency = rt::lower(&rt::strip(&{ let o82 = rt::method(&v_match, "group", &[rt::k(K + 42 /* currency */).clone()], &[])?; if rt::truthy(&o82) { o82 } else { rt::k(K + 0 /*  */).clone() } })?)?;
    if rt::contains(rt::k(K + 43), &v_currency)? {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_LENGTH_NOT_MONEY), "match", &[{ let o83 = rt::method(&v_match, "group", &[rt::k(K + 44 /* tail */).clone()], &[])?; if rt::truthy(&o83) { o83 } else { rt::k(K + 0 /*  */).clone() } }], &[])?) {
        return Ok(V::None);
    }
    v_amount = rt::b(B::float, &[rt::method(&{ let o84 = rt::method(&v_match, "group", &[rt::k(K + 5 /* amount */).clone()], &[])?; if rt::truthy(&o84) { o84 } else { rt::k(K + 38 /* 0 */).clone() } }, "replace", &[rt::k(K + 36 /* , */).clone(), rt::k(K + 0 /*  */).clone()], &[])?], &[])?;
    v_held = self::the_held(&[v_memory.clone(), V::None])?;
    if (rt::is_none(&v_held) || rt::le(&v_amount, &V::Int(0))?) {
        return Ok(V::None);
    }
    let r85: Result<(), rt::Exc> = 't85: {
        v_had = rt::tr!('t85, rt::b(B::float, &[rt::tr!('t85, rt::index(&v_held, rt::k(K + 5 /* amount */)))], &[]));
        Ok(())
    };
    if let Err(e85) = r85 {
        if e85.is(&[rt::Kind::TypeError, rt::Kind::ValueError]) {
            return Ok(V::None);
        } else
        {
        return Err(e85);
        }
    }
    v_spends = self::the_spends(&[v_memory.clone(), V::None])?;
    v_left = rt::sub(&v_had, &if rt::truthy(&v_spends) { rt::b(B::sum, &[rt::generator({ let mut l86: Vec<V> = Vec::new();
    for x87 in rt::iter(&v_spends)? {
    let v_spend = x87;
    l86.push(rt::b(B::float, &[{ let o88 = rt::get(&v_spend, rt::k(K + 5 /* amount */))?; if rt::truthy(&o88) { o88 } else { V::Int(0) } }], &[])?);
    }
l86 })], &[])? } else { V::Float(0.0) })?;
    if rt::gt(&v_amount, &v_left)? {
        return Ok(rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 45 /* Spend  */), &self::_figure(&[v_amount.clone()])?)?, rt::k(K + 46 /*  more and you are  */))?, &self::_figure(&[rt::sub(&v_amount, &v_left)?])?)?, rt::k(K + 47 /*  over -  */))?, &self::_figure(&[v_left.clone()])?)?, rt::k(K + 48 /*  is what is left now. */))?);
    }
    if !rt::truthy(&v_spends) {
        return Ok(rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 45 /* Spend  */), &self::_figure(&[v_amount.clone()])?)?, rt::k(K + 49 /*  of the  */))?, &self::_figure(&[v_had.clone()])?)?, rt::k(K + 50 /*  you told me you have and  */))?, &self::_figure(&[rt::sub(&v_left, &v_amount)?])?)?, rt::k(K + 51 /*  is left. */))?);
    }
    return Ok(rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 45 /* Spend  */), &self::_figure(&[v_amount.clone()])?)?, rt::k(K + 52 /*  more and  */))?, &self::_figure(&[rt::sub(&v_left, &v_amount)?])?)?, rt::k(K + 51 /*  is left. */))?);
}
static SIG__the_what_if: rt::Sig = rt::Sig { name: "_the_what_if", params: &["match", "memory"], positional: 2, vararg: false, kwarg: false };

/// The reply for "how much have i got left" and "can i afford a takeaway", or None.
pub fn what_is_left(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_what_if = V::Undef;
    let mut v_held = V::Undef;
    let mut v_had = V::Undef;
    let mut v_spends = V::Undef;
    let mut v_out = V::Undef;
    let mut v_left = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_price = V::Undef;
    let mut v_name = V::Undef;
    let mut v_named = V::Undef;
    let mut v_cost = V::Undef;
    v_said = rt::method(rt::k(K + 7 /*   */), "join", &[rt::split(&rt::str(&{ let o89 = v_text.clone(); if rt::truthy(&o89) { o89 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    v_what_if = rt::method(&rt::g(n::G_A_WHAT_IF), "search", &[v_said.clone()], &[])?;
    if rt::truthy(&v_what_if) {
        return Ok(self::_the_what_if(&[v_what_if.clone(), v_memory.clone()])?);
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G_LEFT), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_AFFORD), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&self::readings(&[v_said.clone()])?) {
        return Ok(V::None);
    }
    v_held = self::the_held(&[v_memory.clone(), V::None])?;
    if rt::is_none(&v_held) {
        if (rt::truthy(&self::_nothing_before(&[v_memory.clone(), v_said.clone()])?) && rt::truthy(&self::_only_the_ask(&[v_said.clone()])?)) {
            if (rt::truthy(&rt::method(&rt::g(n::G_AFFORD), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_LEFT), "search", &[v_said.clone()], &[])?)) {
                return Ok(rt::k(K + 53).clone());
            }
            return Ok(rt::k(K + 54).clone());
        }
        return Ok(V::None);
    }
    let r90: Result<(), rt::Exc> = 't90: {
        v_had = rt::tr!('t90, rt::b(B::float, &[rt::tr!('t90, rt::index(&v_held, rt::k(K + 5 /* amount */)))], &[]));
        Ok(())
    };
    if let Err(e90) = r90 {
        if e90.is(&[rt::Kind::TypeError, rt::Kind::ValueError]) {
            return Ok(V::None);
        } else
        {
        return Err(e90);
        }
    }
    v_spends = self::the_spends(&[v_memory.clone(), V::None])?;
    if rt::truthy(&v_spends) {
        v_out = rt::b(B::sum, &[rt::generator({ let mut l91: Vec<V> = Vec::new();
        for x92 in rt::iter(&v_spends)? {
        let v_spend = x92;
        l91.push(rt::b(B::float, &[{ let o93 = rt::get(&v_spend, rt::k(K + 5 /* amount */))?; if rt::truthy(&o93) { o93 } else { V::Int(0) } }], &[])?);
        }
l91 })], &[])?;
    } else {
        v_out = V::Float(0.0);
    }
    v_left = rt::sub(&v_had, &v_out)?;
    if (rt::truthy(&rt::method(&rt::g(n::G_AFFORD), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_LEFT), "search", &[v_said.clone()], &[])?)) {
        v_thing = self::_a_thing_to_buy(&[v_said.clone()])?;
        v_price = self::_the_price(&[v_thing.clone()])?;
        v_name = self::_bare_thing(&[v_thing.clone()])?;
        v_named = if rt::truthy(&rt::b(B::re_match, &[rt::k(K + 55 /* (?:a|an|the|some|my|our|any)\\s */).clone(), v_thing.clone(), V::Int(2)], &[])?) { v_thing.clone() } else { if rt::truthy(&v_name) { rt::add(rt::k(K + 56 /* the  */), &v_name)? } else { rt::k(K + 0 /*  */).clone() } };
        v_cost = rt::add(&if rt::truthy(&v_named) { rt::add(rt::k(K + 57 /* Tell me the price of  */), &v_named)? } else { rt::k(K + 58 /* Tell me the price */).clone() }, rt::k(K + 59 /*  and I'll say whether it fits. */))?;
        if (rt::truthy(&v_spends) && rt::le(&v_left, &V::Int(0))?) {
            return Ok(rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 60 /* You had  */), &self::_figure(&[v_had.clone()])?)?, rt::k(K + 17 /*  and  */))?, &self::_listed(&[v_spends.clone()])?)?, rt::k(K + 61 /*  has gone, so you are  */))?, &self::_figure(&[rt::neg(&v_left)?])?)?, rt::k(K + 62 /*  over.  */))?, &if rt::truthy(&v_thing) { rt::add(&rt::method(&v_thing, "capitalize", &[], &[])?, rt::k(K + 63 /*  needs more coming in first. */))? } else { rt::k(K + 64 /* Tell me if more comes in and I'll work it out again. */).clone() })?);
        }
        if !rt::is_none(&v_price) {
            if rt::truthy(&v_spends) {
                if rt::gt(&v_price, &v_left)? {
                    return Ok(rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 65 /* No -  */), &v_thing)?, rt::k(K + 66 /*  is more than the  */))?, &self::_figure(&[v_left.clone()])?)?, rt::k(K + 67 /*  you have left. It wants  */))?, &self::_figure(&[rt::sub(&v_price, &v_left)?])?)?, rt::k(K + 68 /*  more. */))?);
                }
                return Ok(rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 69 /* Yes -  */), &v_thing)?, rt::k(K + 70 /*  comes out of the  */))?, &self::_figure(&[v_left.clone()])?)?, rt::k(K + 71 /*  you have left, with  */))?, &self::_figure(&[rt::sub(&v_left, &v_price)?])?)?, rt::k(K + 72 /*  spare. */))?);
            }
            if rt::gt(&v_price, &v_had)? {
                return Ok(rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 65 /* No -  */), &v_thing)?, rt::k(K + 66 /*  is more than the  */))?, &self::_figure(&[v_had.clone()])?)?, rt::k(K + 73 /*  you told me you have. It wants  */))?, &self::_figure(&[rt::sub(&v_price, &v_had)?])?)?, rt::k(K + 68 /*  more. */))?);
            }
            return Ok(rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 69 /* Yes -  */), &v_thing)?, rt::k(K + 70 /*  comes out of the  */))?, &self::_figure(&[v_had.clone()])?)?, rt::k(K + 74 /*  you told me you have, with  */))?, &self::_figure(&[rt::sub(&v_had, &v_price)?])?)?, rt::k(K + 72 /*  spare. */))?);
        }
        if !rt::truthy(&v_spends) {
            return Ok(rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 75 /* You told me you have  */), &self::_figure(&[v_had.clone()])?)?, rt::k(K + 76 /*  and nothing has gone out of it yet, so anything up to  */))?, &self::_figure(&[v_had.clone()])?)?, rt::k(K + 77 /*  is covered.  */))?, &v_cost)?);
        }
        return Ok(rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 60 /* You had  */), &self::_figure(&[v_had.clone()])?)?, rt::k(K + 17 /*  and  */))?, &self::_listed(&[v_spends.clone()])?)?, rt::k(K + 78 /*  has gone, so  */))?, &self::_figure(&[v_left.clone()])?)?, rt::k(K + 79 /*  is left.  */))?, &v_cost)?);
    }
    if !rt::truthy(&v_spends) {
        return Ok(rt::add(&rt::add(rt::k(K + 75 /* You told me you have  */), &self::_figure(&[v_had.clone()])?)?, rt::k(K + 80 /* , and you've not said that any of it has gone yet. */))?);
    }
    if rt::le(&v_left, &V::Int(0))? {
        return Ok(rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 60 /* You had  */), &self::_figure(&[v_had.clone()])?)?, rt::k(K + 17 /*  and  */))?, &self::_listed(&[v_spends.clone()])?)?, rt::k(K + 61 /*  has gone, so you are  */))?, &self::_figure(&[rt::neg(&v_left)?])?)?, rt::k(K + 81 /*  over. */))?);
    }
    return Ok(rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 60 /* You had  */), &self::_figure(&[v_had.clone()])?)?, rt::k(K + 17 /*  and  */))?, &self::_listed(&[v_spends.clone()])?)?, rt::k(K + 78 /*  has gone, so  */))?, &self::_figure(&[v_left.clone()])?)?, rt::k(K + 51 /*  is left. */))?);
}
static SIG_what_is_left: rt::Sig = rt::Sig { name: "what_is_left", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G__MONEY, rt::k(K + 82 /* (\\d{1,7}(?:\\.\\d{1,2})?) */).clone());
    rt::gset(n::G__CURRENCY, rt::k(K + 83 /* (?:\\s*(?:pounds?|quid|p\\b|gbp))? */).clone());
    rt::gset(n::G_SPENT, rt::pattern(&rt::add(&rt::add(&rt::add(rt::k(K + 84), &rt::g_checked(n::G__MONEY, "_MONEY")?)?, &rt::g_checked(n::G__CURRENCY, "_CURRENCY")?)?, rt::k(K + 85 /* \\s*(?:(?:on|for|in)\\s+)?(.*)$ */))?, &V::Int(2))?);
    rt::gset(n::G_COST, rt::pattern(&rt::add(&rt::add(&rt::add(rt::k(K + 86), &rt::g_checked(n::G__MONEY, "_MONEY")?)?, &rt::g_checked(n::G__CURRENCY, "_CURRENCY")?)?, rt::k(K + 87 /* \\s*(.*)$ */))?, &V::Int(2))?);
    rt::gset(n::G_BARE_ON, rt::pattern(&rt::add(&rt::add(&rt::add(rt::k(K + 88 /* ^\\s*(?:(?:and|then|also|so)\\s+)*(?:another\\s+)?£?\\s* */), &rt::g_checked(n::G__MONEY, "_MONEY")?)?, &rt::g_checked(n::G__CURRENCY, "_CURRENCY")?)?, rt::k(K + 89 /* \\s+(?:on|for)\\s+(.+)$ */))?, &V::Int(2))?);
    rt::gset(n::G__WHEN_TAIL, rt::pattern(rt::k(K + 90), &V::Int(2))?);
    rt::gset(n::G__TAIL_OFF, rt::pattern(rt::k(K + 91 /* \\s*\\b(?:too|as well|also|again|though|now|anyway)\\b\\s*$ */), &V::Int(2))?);
    rt::gset(n::G__TRAILING, rt::pattern(rt::k(K + 92 /* [\\s.,;:!?-]+$ */), &V::Int(0))?);
    rt::gset(n::G_ASK, rt::pattern(rt::k(K + 93), &V::Int(2))?);
    rt::gset(n::G_ON_A_THING, rt::pattern(rt::k(K + 94), &V::Int(2))?);
    rt::gset(n::G__ASK_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 95))?], &[])?);
    rt::gset(n::G_CATEGORIES, rt::k(K + 96).clone());
    rt::gset(n::G__amount, rt::def(&SIG__amount, vec![], self::_amount));
    rt::gset(n::G__the_thing, rt::def(&SIG__the_thing, vec![], self::_the_thing));
    rt::gset(n::G__TWO_SPENDS, rt::pattern(rt::k(K + 97 /* (?=[,;]\\s*(?:and\\s+)?£?\\d|\\s+and\\s+£?\\d) */), &V::Int(2))?);
    rt::gset(n::G__SAID_AS_A_COST, rt::pattern(rt::k(K + 98), &V::Int(2))?);
    rt::gset(n::G__PEOPLE, rt::b(B::frozenset, &[rt::split(rt::k(K + 99))?], &[])?);
    rt::gset(n::G__TWO_FIGURES, rt::pattern(rt::k(K + 100 /* ^\\s*(?:,|and|&|or)\\s*\\d{1,3}\\b */), &V::Int(0))?);
    rt::gset(n::G__A_PERIOD, rt::k(K + 101 /* (?:a|an|per|each|every)\\s+(?:month|week|fortnight|year) */).clone());
    rt::gset(n::G__PAY_FOR, rt::pattern(&rt::add(&rt::add(rt::k(K + 102), &rt::g_checked(n::G__A_PERIOD, "_A_PERIOD")?)?, rt::k(K + 103 /* \\s+(?:for|on)\\s+(?:my|our|the)?\\s*([a-z][a-z' -]{1,24}) */))?, &V::Int(2))?);
    rt::gset(n::G__PAY_THING, rt::pattern(&rt::add(rt::k(K + 104), &rt::g_checked(n::G__A_PERIOD, "_A_PERIOD")?)?, &V::Int(2))?);
    rt::gset(n::G__a_bill, rt::def(&SIG__a_bill, vec![], self::_a_bill));
    rt::gset(n::G__an_age_not_a_bill, rt::def(&SIG__an_age_not_a_bill, vec![], self::_an_age_not_a_bill));
    rt::gset(n::G__one, rt::def(&SIG__one, vec![], self::_one));
    rt::gset(n::G__PLAIN, rt::pattern(rt::k(K + 105 /* \\b(ive|weve|theyve|youve|hes|shes|im)\\b */), &V::Int(2))?);
    rt::gset(n::G__PLAIN_BACK, rt::k(K + 106).clone());
    rt::gset(n::G__plain, rt::def(&SIG__plain, vec![], self::_plain));
    rt::gset(n::G_readings, rt::def(&SIG_readings, vec![], self::readings));
    rt::gset(n::G_reading, rt::def(&SIG_reading, vec![], self::reading));
    rt::gset(n::G_the_lines, rt::def(&SIG_the_lines, vec![V::Undef, V::None], self::the_lines));
    rt::gset(n::G_the_spends, rt::def(&SIG_the_spends, vec![V::Undef, V::None], self::the_spends));
    rt::gset(n::G_PRESENT_ASK, rt::pattern(rt::k(K + 107), &V::Int(2))?);
    rt::gset(n::G_A_POSSESSIVE_ASK, rt::pattern(rt::k(K + 108), &V::Int(2))?);
    rt::gset(n::G__named, rt::def(&SIG__named, vec![], self::_named));
    rt::gset(n::G__about, rt::def(&SIG__about, vec![], self::_about));
    rt::gset(n::G__family, rt::def(&SIG__family, vec![], self::_family));
    rt::gset(n::G_the_total, rt::def(&SIG_the_total, vec![], self::the_total));
    rt::gset(n::G__listed, rt::def(&SIG__listed, vec![], self::_listed));
    rt::gset(n::G_answer, rt::def(&SIG_answer, vec![], self::answer));
    rt::gset(n::G__HELD_SCALE, rt::k(K + 109 /* (\\s*(?:k\\b|thousand\\b|grand\\b|p\\b|pounds?|quid|gbp))? */).clone());
    rt::gset(n::G_HELD, rt::pattern(&rt::add(&rt::add(&rt::add(rt::k(K + 110), &rt::g_checked(n::G__MONEY, "_MONEY")?)?, &rt::g_checked(n::G__HELD_SCALE, "_HELD_SCALE")?)?, rt::k(K + 111 /* (.*)$ */))?, &V::Int(2))?);
    rt::gset(n::G_BUDGET_HELD, rt::pattern(&rt::add(&rt::add(rt::k(K + 112), &rt::g_checked(n::G__MONEY, "_MONEY")?)?, &rt::g_checked(n::G__HELD_SCALE, "_HELD_SCALE")?)?, &V::Int(2))?);
    rt::gset(n::G_SAVINGS_HELD, rt::pattern(&rt::add(&rt::add(rt::k(K + 113), &rt::g_checked(n::G__MONEY, "_MONEY")?)?, rt::k(K + 114 /* (?!\\s*(?:k|p)\\b) */))?, &V::Int(2))?);
    rt::gset(n::G_ON_A_BUDGET, rt::pattern(&rt::add(&rt::add(rt::k(K + 115), &rt::g_checked(n::G__MONEY, "_MONEY")?)?, rt::k(K + 116 /* (\\s*(?:k\\b|p\\b|pounds?|quid|gbp))? */))?, &V::Int(2))?);
    rt::gset(n::G_THERE_LEFT, rt::pattern(&rt::add(&rt::add(rt::k(K + 117), &rt::g_checked(n::G__MONEY, "_MONEY")?)?, rt::k(K + 118))?, &V::Int(2))?);
    rt::gset(n::G__A_COUNTED_NOUN, rt::pattern(rt::k(K + 119 /* \\b\\d+\\s+([a-z]{3,}(?:s|es))\\b */), &V::Int(2))?);
    rt::gset(n::G__A_CURRENCY_PLURAL, rt::k(K + 120).clone());
    rt::gset(n::G__A_TIME_SCOPE, rt::add(&rt::add(rt::k(K + 121 /* (?![ \\t]*(?: */), &rt::method(rt::k(K + 122 /* | */), "join", &[rt::k(K + 123).clone()], &[])?)?, rt::k(K + 124 /* )\\b) */))?);
    rt::gset(n::G__A_SCOPE_OF_A_THING, rt::pattern(&rt::add(rt::k(K + 125), &rt::g_checked(n::G__A_TIME_SCOPE, "_A_TIME_SCOPE")?)?, &V::Int(2))?);
    rt::gset(n::G__A_MONEY_PLURAL, rt::k(K + 126).clone());
    rt::gset(n::G__A_PLURAL, rt::pattern(rt::k(K + 127 /* \\b([a-z]{4,}(?:s|es))\\b */), &V::Int(2))?);
    rt::gset(n::G__a_count_of_a_thing, rt::def(&SIG__a_count_of_a_thing, vec![], self::_a_count_of_a_thing));
    rt::gset(n::G__HELD_SCOPE, rt::pattern(rt::k(K + 128), &V::Int(2))?);
    rt::gset(n::G_LEFT, rt::pattern(rt::k(K + 129), &V::Int(2))?);
    rt::gset(n::G_AFFORD, rt::pattern(rt::k(K + 130), &V::Int(2))?);
    rt::gset(n::G__figure, rt::def(&SIG__figure, vec![], self::_figure));
    rt::gset(n::G__with_scale, rt::def(&SIG__with_scale, vec![], self::_with_scale));
    rt::gset(n::G__held_in, rt::def(&SIG__held_in, vec![], self::_held_in));
    rt::gset(n::G_the_held, rt::def(&SIG_the_held, vec![V::Undef, V::None], self::the_held));
    rt::gset(n::G__a_thing_to_buy, rt::def(&SIG__a_thing_to_buy, vec![], self::_a_thing_to_buy));
    rt::gset(n::G_A_PRICE, rt::pattern(rt::k(K + 131), &V::Int(2))?);
    rt::gset(n::G__the_price, rt::def(&SIG__the_price, vec![], self::_the_price));
    rt::gset(n::G__bare_thing, rt::def(&SIG__bare_thing, vec![], self::_bare_thing));
    rt::gset(n::G__ASK_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 132))?], &[])?);
    rt::gset(n::G__only_the_ask, rt::def(&SIG__only_the_ask, vec![], self::_only_the_ask));
    rt::gset(n::G__nothing_before, rt::def(&SIG__nothing_before, vec![], self::_nothing_before));
    rt::gset(n::G_A_WHAT_IF, rt::pattern(rt::k(K + 133), &V::Int(2))?);
    rt::gset(n::G_A_LENGTH_NOT_MONEY, rt::pattern(rt::k(K + 134), &V::Int(2))?);
    rt::gset(n::G__the_what_if, rt::def(&SIG__the_what_if, vec![], self::_the_what_if));
    rt::gset(n::G_what_is_left, rt::def(&SIG_what_is_left, vec![], self::what_is_left));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
