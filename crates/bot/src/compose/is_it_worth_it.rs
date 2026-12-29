//! Generated from `bot/compose/is_it_worth_it.py` by tools/py2rs.py.
//!
//! "Is it worth it" - the number to weigh, and the page that has the number.
//!
//! "is it worth fixing", "is the castle worth the money", "are gore tex ones worth it": the composer
//! has no card behind them, because none is a question about a fact. The person wants a verdict, and
//! a verdict without the price, the quote or the hours is a guess. Main answered them with the search
//! hedge, which helps least of all: a search returns other people's verdicts and cannot know what the
//! repair costs in their town, or what the ticket price is.
//!
//! STYLE.md's "Not knowing, honestly" has the shape that does help: say what the bot cannot see, name
//! the one place that has the figure, and stay with the person for the rest. So each family here says
//! what decides it (the quote against a replacement, the price against the use, the price against how
//! long you would stay), where that number comes from, and the one question the bot can act on. No
//! price, no deadline and no verdict is written here - the bot can see none of them.
//!
//! It is a last resort. `bot/modules/greeting.py` asks it after the composer and only when the
//! composer's reply is a hedge, so a line any card answers never reaches it. It reads five shapes and
//! returns None on everything else, including a watched or read thing, a job, a course, a move, a
//! relationship, money trouble and anything medical or in a safety thread - those have readers of
//! their own, and a wrong card here would be worse than the hedge it replaced.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 44;
const K: u32 = 5065;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 6745;
    pub const G_fallback: u32 = 6746;
    pub const G_pick: u32 = 6747;
    pub const G_FIX_OR_REPLACE: u32 = 6748;
    pub const G_A_TRADE: u32 = 6749;
    pub const G_A_SUGGESTIONS: u32 = 6750;
    pub const G_A_VISIT: u32 = 6751;
    pub const G_PLACE_WORD: u32 = 6752;
    pub const G_A_PURCHASE: u32 = 6753;
    pub const G_A_SMALL_THING: u32 = 6754;
    pub const G_A_NAMED_THING: u32 = 6755;
    pub const G_A_REPLACE_WORD: u32 = 6756;
    pub const G_A_APPLIANCE: u32 = 6757;
    pub const G_A_MONEY: u32 = 6758;
    pub const G_A_RESALE_THING: u32 = 6759;
    pub const G_A_MINE: u32 = 6760;
    pub const G_A_USED_MARK: u32 = 6761;
    pub const G_A_SALE_ASK: u32 = 6762;
    pub const G_A_NEW_PRICE: u32 = 6763;
    pub const G_AN_APPEAL: u32 = 6764;
    pub const G_THEIR_OWN_LIFE: u32 = 6765;
    pub const G_A_LIVING_THING: u32 = 6766;
    pub const G_STAND_DOWN: u32 = 6767;
    pub const G_A_FIX_REPLY: u32 = 6768;
    pub const G_A_SMALL_THING_REPLY: u32 = 6769;
    pub const G_A_DAY_OUT_REPLY: u32 = 6770;
    pub const G_A_TRADE_REPLY: u32 = 6771;
    pub const G_A_VISIT_REPLY: u32 = 6772;
    pub const G_A_PURCHASE_REPLY: u32 = 6773;
    pub const G_A_VALUATION_REPLY: u32 = 6774;
    pub const G_AN_APPEAL_REPLY: u32 = 6775;
    pub const G_A_TRIP: u32 = 6776;
    pub const G_A_GOING: u32 = 6777;
    pub const G_GOING_ANYWAY: u32 = 6778;
    pub const G_A_TROUBLE_THREAD: u32 = 6779;
    pub const G_A_BODY_THREAD: u32 = 6780;
    pub const G_A_DEAL_THREAD: u32 = 6781;
    pub const G_A_STUDY: u32 = 6782;
    pub const G_A_PAID_PERSON: u32 = 6783;
    pub const G_NOT_AN_ASK: u32 = 6784;
    pub const G_A_REPORT: u32 = 6785;
    pub const G__a_destination: u32 = 6786;
    pub const G__a_trip_in_the_thread: u32 = 6787;
    pub const G__the_thread: u32 = 6788;
    pub const G__is_it_worth_it: u32 = 6789;
    pub const G_A_FAULT_ALREADY_SAID: u32 = 6790;
    pub const G_LAST_ASK: u32 = 6791;
    pub const G__with_what_they_said: u32 = 6792;
    pub const G_is_it_worth_it: u32 = 6793;
}


/// A place they say they are going to, and not one of the errands.
pub fn _a_destination(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_word = V::Undef;
    'l2: for x1 in rt::iter(&rt::method(&rt::g(n::G_A_GOING), "findall", &[v_said.clone()], &[])?)? {
        v_word = x1;
        if (!rt::contains(&rt::g(n::G_GOING_ANYWAY), &v_word)? && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))?) {
            return Ok(v_word.clone());
        }
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__a_destination: rt::Sig = rt::Sig { name: "_a_destination", params: &["said"], positional: 1, vararg: false, kwarg: false };

pub fn _a_trip_in_the_thread(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_said = V::Undef;
    v_turns = V::list({ let mut l3: Vec<V> = Vec::new();
    for x4 in rt::iter(&{ let o5 = rt::get(&{ let o7 = v_memory.clone(); if rt::truthy(&o7) { o7 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* turns */))?; if rt::truthy(&o5) { o5 } else { V::list(vec![]) } })? {
    let v_t = x4;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l3.push(v_t.clone());
    }
l3 });
    v_said = rt::lower(&rt::join(rt::k(K + 2 /*   */), { let mut l8: Vec<V> = Vec::new();
    for x9 in rt::iter(&rt::slice(&v_turns, &V::Int(-4), &V::None, &V::None)?)? {
    let v_t = x9;
    l8.push(rt::str(&{ let o10 = rt::get(&v_t, rt::k(K + 3 /* user */))?; if rt::truthy(&o10) { o10 } else { rt::k(K + 0 /*  */).clone() } }));
    }
l8 })?)?;
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_TRIP), "search", &[v_said.clone()], &[])?)));
}
static SIG__a_trip_in_the_thread: rt::Sig = rt::Sig { name: "_a_trip_in_the_thread", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The last turn or two of the person's own lines - the subject this ask is about.
///
/// Two, not four: "my marriage is on the rocks" then "is it worth fixing" is a marriage, but the
/// same thread two turns later ("is it worth getting a rice cooker") is a rice cooker, and a guard
/// that reads four turns keeps standing down on a subject the person has already left.
pub fn _the_thread(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_back = a[1].clone();
    let mut v_turns = V::Undef;
    v_turns = V::list({ let mut l11: Vec<V> = Vec::new();
    for x12 in rt::iter(&{ let o13 = rt::get(&{ let o15 = v_memory.clone(); if rt::truthy(&o15) { o15 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* turns */))?; if rt::truthy(&o13) { o13 } else { V::list(vec![]) } })? {
    let v_t = x12;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l11.push(v_t.clone());
    }
l11 });
    return Ok(rt::lower(&rt::join(rt::k(K + 2 /*   */), { let mut l16: Vec<V> = Vec::new();
    for x17 in rt::iter(&rt::slice(&v_turns, &rt::neg(&v_back)?, &V::None, &V::None)?)? {
    let v_t = x17;
    l16.push(rt::str(&{ let o18 = rt::get(&v_t, rt::k(K + 3 /* user */))?; if rt::truthy(&o18) { o18 } else { rt::k(K + 0 /*  */).clone() } }));
    }
l16 })?)?);
}
static SIG__the_thread: rt::Sig = rt::Sig { name: "_the_thread", params: &["memory", "back"], positional: 2, vararg: false, kwarg: false };

/// The number to weigh for a "worth it" the composer hedged on, or None.
pub fn _is_it_worth_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_reply = a[2].clone();
    let mut v_said = V::Undef;
    let mut v_around = V::Undef;
    let mut v_reads_thread = V::Undef;
    let mut v_small = V::Undef;
    let mut v_appliance = V::Undef;
    let mut v_a_place = V::Undef;
    if (!rt::truthy(&v_reply) || !rt::truthy(&rt::call(&rt::g(crate::compose::fallback::n::G_is_a_hedge), &[v_reply.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_said = rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o19 = v_text.clone(); if rt::truthy(&o19) { o19 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_said) || !rt::truthy(&rt::method(&rt::g(n::G_A_SALE_ASK), "search", &[v_said.clone()], &[])?) || rt::gt(&V::int(rt::len(&rt::split(&v_said)?)?), &V::Int(12))?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_STAND_DOWN), "search", &[v_said.clone()], &[])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_MONEY), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_NEW_PRICE), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_STUDY), "search", &[rt::add(&rt::add(&v_said, rt::k(K + 2 /*   */))?, &self::_the_thread(&[v_memory.clone(), V::Int(2)])?)?], &[])?) && (rt::truthy(&rt::method(&rt::g(n::G_A_RESALE_THING), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_RESALE_THING), "search", &[self::_the_thread(&[v_memory.clone(), V::Int(2)])?], &[])?))) {
        return Ok(crate::compose::pick(&[rt::g(n::G_A_VALUATION_REPLY), v_memory.clone(), v_said.clone()])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_THEIR_OWN_LIFE), "search", &[v_said.clone()], &[])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_STUDY), "search", &[rt::add(&rt::add(&v_said, rt::k(K + 2 /*   */))?, &self::_the_thread(&[v_memory.clone(), V::Int(2)])?)?], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_RESALE_THING), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_LIVING_THING), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_PAID_PERSON), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NOT_AN_ASK), "match", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_REPORT), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_around = self::_the_thread(&[v_memory.clone(), V::Int(2)])?;
    if (rt::truthy(&rt::method(&rt::g(n::G_A_TROUBLE_THREAD), "search", &[v_around.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_BODY_THREAD), "search", &[v_around.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_DEAL_THREAD), "search", &[v_around.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&crate::compose::fallback::in_a_safety_thread(&[v_memory.clone()])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_MONEY), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_NEW_PRICE), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_STUDY), "search", &[rt::add(&rt::add(&v_said, rt::k(K + 2 /*   */))?, &self::_the_thread(&[v_memory.clone(), V::Int(2)])?)?], &[])?) && (rt::truthy(&rt::method(&rt::g(n::G_A_MINE), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_USED_MARK), "search", &[v_said.clone()], &[])?))) {
        return Ok(crate::compose::pick(&[rt::g(n::G_A_VALUATION_REPLY), v_memory.clone(), v_said.clone()])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_TRADE), "search", &[v_said.clone()], &[])?) {
        return Ok(crate::compose::pick(&[rt::g(n::G_A_TRADE_REPLY), v_memory.clone(), v_said.clone()])?);
    }
    v_reads_thread = V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_A_NAMED_THING), "search", &[v_said.clone()], &[])?));
    v_small = { let o21 = rt::method(&rt::g(n::G_A_SMALL_THING), "search", &[v_said.clone()], &[])?; if rt::truthy(&o21) { o21 } else { { let o20 = v_reads_thread.clone(); if !rt::truthy(&o20) { o20 } else { rt::method(&rt::g(n::G_A_SMALL_THING), "search", &[v_around.clone()], &[])? } } } };
    v_appliance = { let o23 = rt::method(&rt::g(n::G_A_APPLIANCE), "search", &[v_said.clone()], &[])?; if rt::truthy(&o23) { o23 } else { { let o22 = v_reads_thread.clone(); if !rt::truthy(&o22) { o22 } else { rt::method(&rt::g(n::G_A_APPLIANCE), "search", &[v_around.clone()], &[])? } } } };
    if ((rt::truthy(&v_small) || rt::truthy(&v_appliance)) && (rt::truthy(&rt::method(&rt::g(n::G_FIX_OR_REPLACE), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_PURCHASE), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_REPLACE_WORD), "search", &[v_said.clone()], &[])?))) {
        return Ok(crate::compose::pick(&[if rt::truthy(&v_small) { rt::g(n::G_A_SMALL_THING_REPLY) } else { rt::g(n::G_A_FIX_REPLY) }, v_memory.clone(), v_said.clone()])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_FIX_OR_REPLACE), "search", &[v_said.clone()], &[])?) {
        return Ok(crate::compose::pick(&[rt::g(n::G_A_FIX_REPLY), v_memory.clone(), v_said.clone()])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_TRADE), "search", &[v_said.clone()], &[])?) {
        return Ok(crate::compose::pick(&[rt::g(n::G_A_TRADE_REPLY), v_memory.clone(), v_said.clone()])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_AN_APPEAL), "search", &[v_said.clone()], &[])?) {
        return Ok(crate::compose::pick(&[rt::g(n::G_AN_APPEAL_REPLY), v_memory.clone(), v_said.clone()])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_SUGGESTIONS), "search", &[v_said.clone()], &[])?) {
        return Ok(crate::compose::pick(&[rt::g(n::G_A_DAY_OUT_REPLY), v_memory.clone(), v_said.clone()])?);
    }
    v_a_place = { let o28 = rt::method(&rt::g(n::G_A_VISIT), "search", &[v_said.clone()], &[])?; if rt::truthy(&o28) { o28 } else { { let o27 = rt::method(&rt::g(n::G_PLACE_WORD), "search", &[v_said.clone()], &[])?; if rt::truthy(&o27) { o27 } else { { let o26 = self::_a_trip_in_the_thread(&[v_memory.clone()])?; if rt::truthy(&o26) { o26 } else { { let o25 = v_reads_thread.clone(); if !rt::truthy(&o25) { o25 } else { { let o24 = rt::method(&rt::g(n::G_PLACE_WORD), "search", &[v_around.clone()], &[])?; if rt::truthy(&o24) { o24 } else { self::_a_destination(&[v_around.clone()])? } } } } } } } } } };
    if rt::truthy(&v_a_place) {
        return Ok(crate::compose::pick(&[rt::g(n::G_A_VISIT_REPLY), v_memory.clone(), v_said.clone()])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_PURCHASE), "search", &[v_said.clone()], &[])?) {
        return Ok(crate::compose::pick(&[rt::g(n::G_A_PURCHASE_REPLY), v_memory.clone(), v_said.clone()])?);
    }
    return Ok(V::None);
}
static SIG__is_it_worth_it: rt::Sig = rt::Sig { name: "_is_it_worth_it", params: &["text", "memory", "reply"], positional: 3, vararg: false, kwarg: false };

/// The same reply without its closing question when the person has just answered it.
pub fn _with_what_they_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = a[2].clone();
    let mut v_before = V::Undef;
    let mut v_stripped = V::Undef;
    if !rt::truthy(&v_reply) {
        return Ok(v_reply.clone());
    }
    v_before = rt::lower(&rt::join(rt::k(K + 2 /*   */), { let mut l29: Vec<V> = Vec::new();
    for x30 in rt::iter(&rt::slice(&{ let o31 = rt::get(&v_memory, rt::k(K + 1 /* turns */))?; if rt::truthy(&o31) { o31 } else { V::list(vec![]) } }, &V::Int(-2), &V::None, &V::None)?)? {
    let v_t = x30;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l29.push(rt::str(&{ let o32 = rt::get(&v_t, rt::k(K + 3 /* user */))?; if rt::truthy(&o32) { o32 } else { rt::k(K + 0 /*  */).clone() } }));
    }
l29 })?)?;
    if rt::truthy(&rt::method(&rt::g(n::G_A_FAULT_ALREADY_SAID), "search", &[rt::add(&rt::add(&v_said, rt::k(K + 2 /*   */))?, &v_before)?], &[])?) {
        v_stripped = rt::method(&rt::g(n::G_LAST_ASK), "sub", &[rt::k(K + 0 /*  */).clone(), v_reply.clone()], &[])?;
        if (rt::truthy(&v_stripped) && !rt::eq(&v_stripped, &v_reply) && rt::truthy(&rt::method(&v_stripped, "endswith", &[rt::k(K + 4 /* . */).clone()], &[])?)) {
            return Ok(v_stripped.clone());
        }
    }
    return Ok(v_reply.clone());
}
static SIG__with_what_they_said: rt::Sig = rt::Sig { name: "_with_what_they_said", params: &["reply", "memory", "said"], positional: 3, vararg: false, kwarg: false };

/// The pool's reply, minus a question the person has already answered this conversation.
pub fn is_it_worth_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_reply = a[2].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o33 = v_text.clone(); if rt::truthy(&o33) { o33 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    return Ok(self::_with_what_they_said(&[self::_is_it_worth_it(&[v_text.clone(), v_memory.clone(), v_reply.clone()])?, v_memory.clone(), v_said.clone()])?);
}
static SIG_is_it_worth_it: rt::Sig = rt::Sig { name: "is_it_worth_it", params: &["text", "memory", "reply"], positional: 3, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_fallback, rt::import_from(crate::compose::ID, "fallback")?);
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_FIX_OR_REPLACE, rt::pattern(rt::k(K + 5), &V::Int(0))?);
    rt::gset(n::G_A_TRADE, rt::pattern(rt::k(K + 6), &V::Int(0))?);
    rt::gset(n::G_A_SUGGESTIONS, rt::pattern(rt::k(K + 7), &V::Int(0))?);
    rt::gset(n::G_A_VISIT, rt::pattern(rt::k(K + 8), &V::Int(0))?);
    rt::gset(n::G_PLACE_WORD, rt::pattern(rt::k(K + 9), &V::Int(0))?);
    rt::gset(n::G_A_PURCHASE, rt::pattern(rt::k(K + 10), &V::Int(0))?);
    rt::gset(n::G_A_SMALL_THING, rt::pattern(rt::k(K + 11), &V::Int(0))?);
    rt::gset(n::G_A_NAMED_THING, rt::pattern(rt::k(K + 12), &V::Int(0))?);
    rt::gset(n::G_A_REPLACE_WORD, rt::pattern(rt::k(K + 13), &V::Int(0))?);
    rt::gset(n::G_A_APPLIANCE, rt::pattern(rt::k(K + 14), &V::Int(0))?);
    rt::gset(n::G_A_MONEY, rt::pattern(rt::k(K + 15 /* £\\s?\\d[\\d,]*(?:\\.\\d{2})?|\\b\\d[\\d,]{2,}(?:\\.\\d{2})?\\b */), &V::Int(0))?);
    rt::gset(n::G_A_RESALE_THING, rt::pattern(rt::k(K + 16), &V::Int(0))?);
    rt::gset(n::G_A_MINE, rt::pattern(rt::k(K + 17 /* \\b(?:my|our)\\b */), &V::Int(0))?);
    rt::gset(n::G_A_USED_MARK, rt::pattern(rt::k(K + 18), &V::Int(0))?);
    rt::gset(n::G_A_SALE_ASK, rt::pattern(rt::k(K + 19), &V::Int(0))?);
    rt::gset(n::G_A_NEW_PRICE, rt::pattern(rt::k(K + 20), &V::Int(0))?);
    rt::gset(n::G_AN_APPEAL, rt::pattern(rt::k(K + 21), &V::Int(0))?);
    rt::gset(n::G_THEIR_OWN_LIFE, rt::pattern(rt::k(K + 22), &V::Int(0))?);
    rt::gset(n::G_A_LIVING_THING, rt::pattern(rt::k(K + 23), &V::Int(0))?);
    rt::gset(n::G_STAND_DOWN, rt::pattern(rt::k(K + 24), &V::Int(0))?);
    rt::gset(n::G_A_FIX_REPLY, rt::k(K + 25).clone());
    rt::gset(n::G_A_SMALL_THING_REPLY, rt::k(K + 26).clone());
    rt::gset(n::G_A_DAY_OUT_REPLY, rt::k(K + 27).clone());
    rt::gset(n::G_A_TRADE_REPLY, rt::k(K + 28).clone());
    rt::gset(n::G_A_VISIT_REPLY, rt::k(K + 29).clone());
    rt::gset(n::G_A_PURCHASE_REPLY, rt::k(K + 30).clone());
    rt::gset(n::G_A_VALUATION_REPLY, rt::k(K + 31).clone());
    rt::gset(n::G_AN_APPEAL_REPLY, rt::k(K + 32).clone());
    rt::gset(n::G_A_TRIP, rt::pattern(rt::k(K + 33), &V::Int(0))?);
    rt::gset(n::G_A_GOING, rt::pattern(rt::k(K + 34), &V::Int(0))?);
    rt::gset(n::G_GOING_ANYWAY, rt::b(B::frozenset, &[rt::k(K + 35).clone()], &[])?);
    rt::gset(n::G_A_TROUBLE_THREAD, rt::pattern(rt::k(K + 36), &V::Int(0))?);
    rt::gset(n::G_A_BODY_THREAD, rt::pattern(rt::k(K + 37), &V::Int(0))?);
    rt::gset(n::G_A_DEAL_THREAD, rt::pattern(rt::k(K + 38), &V::Int(0))?);
    rt::gset(n::G_A_STUDY, rt::pattern(rt::k(K + 39), &V::Int(0))?);
    rt::gset(n::G_A_PAID_PERSON, rt::pattern(rt::k(K + 40), &V::Int(0))?);
    rt::gset(n::G_NOT_AN_ASK, rt::pattern(rt::k(K + 41), &V::Int(0))?);
    rt::gset(n::G_A_REPORT, rt::pattern(rt::k(K + 42), &V::Int(0))?);
    rt::gset(n::G__a_destination, rt::def(&SIG__a_destination, vec![], self::_a_destination));
    rt::gset(n::G__a_trip_in_the_thread, rt::def(&SIG__a_trip_in_the_thread, vec![], self::_a_trip_in_the_thread));
    rt::gset(n::G__the_thread, rt::def(&SIG__the_thread, vec![V::Undef, V::Int(2)], self::_the_thread));
    rt::gset(n::G__is_it_worth_it, rt::def(&SIG__is_it_worth_it, vec![], self::_is_it_worth_it));
    rt::gset(n::G_A_FAULT_ALREADY_SAID, rt::pattern(rt::k(K + 43), &V::Int(0))?);
    rt::gset(n::G_LAST_ASK, rt::pattern(rt::k(K + 44), &V::Int(0))?);
    rt::gset(n::G__with_what_they_said, rt::def(&SIG__with_what_they_said, vec![], self::_with_what_they_said));
    rt::gset(n::G_is_it_worth_it, rt::def(&SIG_is_it_worth_it, vec![], self::is_it_worth_it));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
