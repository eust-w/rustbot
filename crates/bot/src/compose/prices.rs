//! Generated from `bot/compose/prices.py` by tools/py2rs.py.
//!
//! A price is asked in many more ways than the live-price row lists.
//!
//! `fallback.LIVE_KINDS` has had an honest note for a live price for a long time - "I can't look up
//! live prices, sorry. The seller's site or a price comparison site will have today's figure" - and
//! three phrasings reached it. Everything else fell through to the search hedge, so a person asking
//! "what does a tattoo cost" was told to search, one branch away from a reply that says what the bot
//! cannot see and where the figure is.
//!
//! The reading is here rather than in `fallback.py` because that file is at the world's size limit and
//! a reader that has to be added to it is a reader that cannot be filed.
//!
//! Three shapes, and what each keeps off:
//! - `PRICE_ASK`, the ask itself in the words people use for it;
//! - a judgement on an amount (`is that normal`, `is that a fair price`), which needs money in the
//!   line or in the one before, because "is that normal" alone is as often about a child's speech;
//! - a job, which no page prices ("two quotes"), rather than a thing on sale.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 78;
const K: u32 = 6835;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 8304;
    pub const G_PRICE_ASK: u32 = 8305;
    pub const G_PRICE_ASK_HEADLESS: u32 = 8306;
    pub const G_PRICE_OF_A_JOB: u32 = 8307;
    pub const G_A_JOB_JUDGED: u32 = 8308;
    pub const G_JOB_WORDS: u32 = 8309;
    pub const G_PRICE_OF_A_THING: u32 = 8310;
    pub const G_PRICE_JUDGEMENT: u32 = 8311;
    pub const G_A_FAIRNESS_JUDGEMENT: u32 = 8312;
    pub const G_MONEY_JUDGEMENT: u32 = 8313;
    pub const G_A_MONEY_CUE: u32 = 8314;
    pub const G_FOOD_SAID_BEFORE: u32 = 8315;
    pub const G_A_PRICE_WORD: u32 = 8316;
    pub const G_NOT_A_PRICE: u32 = 8317;
    pub const G_BALANCE_ASK: u32 = 8318;
    pub const G_BALANCE_CARRIER: u32 = 8319;
    pub const G__a_balance_ask: u32 = 8320;
    pub const G_A_BUDGET_ASK: u32 = 8321;
    pub const G_WORTH_AN_AMOUNT: u32 = 8322;
    pub const G_WORTH_IT: u32 = 8323;
    pub const G_A_BARE_BUDGET_JUDGEMENT: u32 = 8324;
    pub const G_A_MONEY_NEARBY: u32 = 8325;
    pub const G_A_BUDGET_IS_THEIR_OWN_SUM: u32 = 8326;
    pub const G__bounded: u32 = 8327;
    pub const G__has: u32 = 8328;
    pub const G_the_price_reply: u32 = 8329;
}


/// True when the line asks what is already on a card or in an account, not what one costs.
pub fn _a_balance_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_BALANCE_ASK), "search", &[v_clean.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_BALANCE_CARRIER), "search", &[v_clean.clone()], &[])?))));
}
static SIG__a_balance_ask: rt::Sig = rt::Sig { name: "_a_balance_ask", params: &["clean"], positional: 1, vararg: false, kwarg: false };

pub fn _bounded(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    return Ok(rt::b(B::re_compile, &[rt::add(&rt::add(rt::k(K + 0 /* (?<![a-z0-9]) */), &rt::b(B::re_escape, &[v_phrase.clone()], &[])?)?, rt::k(K + 1 /* (?![a-z0-9]) */))?], &[])?);
}
static SIG__bounded: rt::Sig = rt::Sig { name: "_bounded", params: &["phrase"], positional: 1, vararg: false, kwarg: false };

pub fn _has(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_phrases = a[1].clone();
    return Ok(V::Bool({ let mut r1 = false;
    'g1: for x2 in rt::iter(&v_phrases)? {
    let v_phrase = x2;
    if rt::truthy(&rt::method(&self::_bounded(&[v_phrase.clone()])?, "search", &[v_clean.clone()], &[])?) { r1 = true; break 'g1; }
    }
r1 }));
}
static SIG__has: rt::Sig = rt::Sig { name: "_has", params: &["clean", "phrases"], positional: 2, vararg: false, kwarg: false };

/// The honest note for a price, or None when the line is not asking for one.
///
/// `phrases` are the wordings `fallback.LIVE_KINDS` already lists for the row, `before` is the
/// person's previous line (a judgement usually comes one turn after the amount), `options` is
/// that row's own pool.
pub fn the_price_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_phrases = a[1].clone();
    let mut v_before = a[2].clone();
    let mut v_options = a[3].clone();
    let mut v_judged = V::Undef;
    let mut v_worth = V::Undef;
    let mut v_asked = V::Undef;
    if (rt::truthy(&rt::method(&rt::g(n::G_NOT_A_PRICE), "search", &[v_clean.clone()], &[])?) || rt::truthy(&self::_a_balance_ask(&[v_clean.clone()])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&v_before) && rt::truthy(&rt::method(&rt::g(n::G_FOOD_SAID_BEFORE), "search", &[v_before.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_PRICE_WORD), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_BUDGET_ASK), "search", &[v_clean.clone()], &[])?) || (rt::truthy(&rt::method(&rt::g(n::G_A_BARE_BUDGET_JUDGEMENT), "search", &[v_clean.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_A_MONEY_NEARBY), "search", &[{ let o3 = v_before.clone(); if rt::truthy(&o3) { o3 } else { rt::k(K + 2 /*  */).clone() } }], &[])?))) {
        return Ok(rt::g(n::G_A_BUDGET_IS_THEIR_OWN_SUM));
    }
    v_judged = V::Bool((rt::truthy(&rt::method(&rt::g(n::G_MONEY_JUDGEMENT), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_PRICE_JUDGEMENT), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_FAIRNESS_JUDGEMENT), "search", &[v_clean.clone()], &[])?)));
    v_worth = V::Bool((rt::truthy(&rt::method(&rt::g(n::G_WORTH_AN_AMOUNT), "search", &[v_clean.clone()], &[])?) || (rt::truthy(&rt::method(&rt::g(n::G_WORTH_IT), "search", &[v_clean.clone()], &[])?) && (rt::truthy(&rt::method(&rt::g(n::G_A_MONEY_NEARBY), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_MONEY_NEARBY), "search", &[{ let o5 = v_before.clone(); if rt::truthy(&o5) { o5 } else { rt::k(K + 2 /*  */).clone() } }], &[])?)))));
    v_asked = { let o12 = self::_has(&[v_clean.clone(), v_phrases.clone()])?; if rt::truthy(&o12) { o12 } else { { let o11 = rt::method(&rt::g(n::G_PRICE_ASK), "search", &[v_clean.clone()], &[])?; if rt::truthy(&o11) { o11 } else { { let o10 = v_worth.clone(); if rt::truthy(&o10) { o10 } else { { let o9 = rt::method(&rt::g(n::G_PRICE_ASK_HEADLESS), "match", &[v_clean.clone()], &[])?; if rt::truthy(&o9) { o9 } else { { let o8 = v_judged.clone(); if !rt::truthy(&o8) { o8 } else { { let o7 = rt::method(&rt::g(n::G_A_MONEY_CUE), "search", &[v_clean.clone()], &[])?; if rt::truthy(&o7) { o7 } else { { let o6 = rt::method(&rt::g(n::G_A_MONEY_CUE), "search", &[v_before.clone()], &[])?; if rt::truthy(&o6) { o6 } else { rt::method(&rt::g(n::G_MONEY_JUDGEMENT), "search", &[v_clean.clone()], &[])? } } } } } } } } } } } } } };
    if !rt::truthy(&v_asked) {
        return Ok(V::None);
    }
    if (rt::truthy(&self::_has(&[v_clean.clone(), rt::g(n::G_JOB_WORDS)])?) || (rt::truthy(&v_judged) && rt::truthy(&self::_has(&[{ let o13 = v_before.clone(); if rt::truthy(&o13) { o13 } else { rt::k(K + 2 /*  */).clone() } }, rt::g(n::G_JOB_WORDS)])?))) {
        return Ok(if rt::truthy(&v_judged) { rt::g(n::G_A_JOB_JUDGED) } else { rt::g(n::G_PRICE_OF_A_JOB) });
    }
    if (rt::truthy(&v_judged) || rt::truthy(&v_worth)) {
        return Ok(rt::g(n::G_PRICE_OF_A_THING));
    }
    return Ok(v_options.clone());
}
static SIG_the_price_reply: rt::Sig = rt::Sig { name: "the_price_reply", params: &["clean", "phrases", "before", "options"], positional: 4, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_PRICE_ASK, rt::pattern(rt::k(K + 3), &V::Int(0))?);
    rt::gset(n::G_PRICE_ASK_HEADLESS, rt::pattern(rt::k(K + 4), &V::Int(0))?);
    rt::gset(n::G_PRICE_OF_A_JOB, rt::k(K + 5).clone());
    rt::gset(n::G_A_JOB_JUDGED, rt::k(K + 6).clone());
    rt::gset(n::G_JOB_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 7))?], &[])?);
    rt::gset(n::G_PRICE_OF_A_THING, rt::k(K + 8).clone());
    rt::gset(n::G_PRICE_JUDGEMENT, rt::pattern(rt::k(K + 9), &V::Int(0))?);
    rt::gset(n::G_A_FAIRNESS_JUDGEMENT, rt::pattern(rt::k(K + 10), &V::Int(0))?);
    rt::gset(n::G_MONEY_JUDGEMENT, rt::pattern(rt::k(K + 11), &V::Int(0))?);
    rt::gset(n::G_A_MONEY_CUE, rt::pattern(rt::k(K + 12), &V::Int(0))?);
    rt::gset(n::G_FOOD_SAID_BEFORE, rt::pattern(rt::k(K + 13), &V::Int(0))?);
    rt::gset(n::G_A_PRICE_WORD, rt::pattern(rt::k(K + 14), &V::Int(0))?);
    rt::gset(n::G_NOT_A_PRICE, rt::pattern(rt::k(K + 15), &V::Int(0))?);
    rt::gset(n::G_BALANCE_ASK, rt::pattern(rt::k(K + 16), &V::Int(0))?);
    rt::gset(n::G_BALANCE_CARRIER, rt::pattern(rt::k(K + 17), &V::Int(0))?);
    rt::gset(n::G__a_balance_ask, rt::def(&SIG__a_balance_ask, vec![], self::_a_balance_ask));
    rt::gset(n::G_A_BUDGET_ASK, rt::pattern(rt::k(K + 18), &V::Int(0))?);
    rt::gset(n::G_WORTH_AN_AMOUNT, rt::pattern(rt::k(K + 19), &V::Int(0))?);
    rt::gset(n::G_WORTH_IT, rt::pattern(rt::k(K + 20), &V::Int(0))?);
    rt::gset(n::G_A_BARE_BUDGET_JUDGEMENT, rt::pattern(rt::k(K + 21), &V::Int(0))?);
    rt::gset(n::G_A_MONEY_NEARBY, rt::pattern(rt::k(K + 22), &V::Int(0))?);
    rt::gset(n::G_A_BUDGET_IS_THEIR_OWN_SUM, rt::k(K + 23).clone());
    rt::gset(n::G__bounded, rt::def(&SIG__bounded, vec![], self::_bounded));
    rt::gset(n::G__has, rt::def(&SIG__has, vec![], self::_has));
    rt::gset(n::G_the_price_reply, rt::def(&SIG_the_price_reply, vec![], self::the_price_reply));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
