//! Generated from `bot/modules/where_it_answers.py` by tools/py2rs.py.
//!
//! The questions whose answer is nowhere in this bot, said where the answer lives.
//!
//! What a pass, a warranty or a policy covers, what somebody else's rules allow, what is in a hotel
//! room, and what happens to the old unit when the new one arrives cannot be answered from here: the
//! small print, the rules and the booking page are theirs, and a guess would be worse than none.
//! `bot/compose/routes.py` reads those kinds and names the one place that holds the answer - the terms
//! page, the insurer, the operator, the council, the booking page, Citizens Advice or ACAS.
//!
//! This module sits just above greeting's honest hedge ("a search should sort you out quickly") and
//! below every light remark and every card, so it only ever speaks where the bot would otherwise have
//! told the person to go and search. It asks the composer first and stands down unless the answer
//! really is a hedge, so a reader in `bot/compose/fallback.py` that has found the right body to ask
//! (the landlord, the union, the school office) keeps its turn even though this module outranks
//! greeting. There are two exceptions, and they are one fault: a card whose subject is not the
//! question. A card about the *rate* for parking, answering a line that only asked whether there is
//! any, and a card about today's timetables, answering whether a venue has disabled access. In both
//! the person has not been told the thing is there yet, so the rate or the timetable is an answer to a
//! question they did not ask, and the pool says both.
//!
//! Nothing here holds a fact about the world, so nothing here can be wrong or go stale, and
//! `routes.py` stands down on a statement, on a lid rather than a policy, on a child's own permission
//! and on any line a card answers.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 509;
const K: u32 = 73386;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 39105;
    pub const G_fallback: u32 = 39106;
    pub const G_findout: u32 = 39107;
    pub const G_routes: u32 = 39108;
    pub const G_SEARCH_ONLY: u32 = 39109;
    pub const G_A_YES_OR_NO_ASK: u32 = 39110;
    pub const G_LIVE_ONLY: u32 = 39111;
    pub const G_INCLUDED_ASK: u32 = 39112;
    pub const G_A_FIGURE_REPLY: u32 = 39113;
    pub const G_MONEY_WORDS: u32 = 39114;
    pub const G_QUESTION_FILLER: u32 = 39115;
    pub const G_OLD_ONE_VERBS: u32 = 39116;
    pub const G__content: u32 = 39117;
    pub const G_PRIORITY: u32 = 39118;
    pub const G__would_be_said: u32 = 39119;
    pub const G__answers_the_ask: u32 = 39120;
    pub const G_respond: u32 = 39121;
}


/// The words of a line that carry its subject: no filler, no figure, and no verb of the ask.
pub fn _content(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_skip = a[1].clone();
    return Ok(V::set({ let mut t1 = rt::Set::default();
    for x2 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z]+ */).clone(), rt::lower(&{ let o3 = v_text.clone(); if rt::truthy(&o3) { o3 } else { rt::k(K + 1 /*  */).clone() } })?], &[])?)? {
    let v_w = x2;
    if !(rt::gt(&V::int(rt::len(&v_w)?), &V::Int(2))? && !rt::contains(&rt::g(n::G_QUESTION_FILLER), &v_w)? && !rt::contains(&v_skip, &v_w)?) { continue; }
    let y1 = v_w.clone();
    rt::set_put(&mut t1, y1)?;
    }
t1 }));
}
static SIG__content: rt::Sig = rt::Sig { name: "_content", params: &["text", "skip"], positional: 2, vararg: false, kwarg: false };

/// The reply the person would get if this module said nothing, which is greeting's.
///
/// `fallback.reply_for` is one layer below that: greeting's own tables answer a good many of
/// these lines before any pool is reached, so asking the fallback instead of the greeting threw a
/// real answer away for a page. `is there a plug socket in the room` had the watts-and-13-amp
/// answer and got the booking page. The gate has to be the reply that would actually be said, so
/// it is asked of greeting itself, and the fallback only when greeting passes.
pub fn _would_be_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let r4: Result<(), rt::Exc> = 't4: {
        let _ = rt::tr!('t4, rt::import_from(crate::modules::ID, "greeting"));
        v_said = rt::tr!('t4, rt::call(&rt::g(crate::modules::greeting::n::G_respond), &[v_text.clone(), v_memory.clone()], &[]));
        Ok(())
    };
    if let Err(e4) = r4 {
        {
            v_said = V::None;
        }
    }
    if !rt::truthy(&v_said) {
        v_said = crate::compose::fallback_chain::reply_for(&[v_text.clone(), v_memory.clone(), V::Bool(true)])?;
    }
    return Ok({ let o5 = v_said.clone(); if rt::truthy(&o5) { o5 } else { rt::k(K + 1 /*  */).clone() } });
}
static SIG__would_be_said: rt::Sig = rt::Sig { name: "_would_be_said", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether the reply the person would get is an answer to the question in `clean`.
///
/// Three ways a reply is not: a price instead of a yes ("That is a published rate..."), today's
/// listings instead of what a building has, and - the worst - a card about another subject taking
/// the line on one word of it. On the world's main "is there a lift at the station" gets a lifting
/// technique, "is there a freezer in the room" the maker's sheet for a machine, "can i keep the
/// old sofa" freezer times and "will they take the old fridge away" what to wear for the weather.
/// A reply about a thing shares a word with the question about it; one that shares none is
/// answering something else, and the honest "here is where the answer is" is the better line.
pub fn _answers_the_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_route = a[0].clone();
    let mut v_clean = a[1].clone();
    let mut v_said = a[2].clone();
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(true));
    }
    if (rt::is(&v_route, &rt::g(crate::compose::routes::n::G_A_PLACE_HAS)) && rt::truthy(&rt::method(&rt::g(n::G_A_YES_OR_NO_ASK), "search", &[v_clean.clone()], &[])?)) {
        if (rt::truthy(&rt::method(&rt::g(n::G_MONEY_WORDS), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_LIVE_ONLY), "search", &[v_said.clone()], &[])?)) {
            return Ok(V::Bool(false));
        }
        return Ok(V::Bool(rt::meets(&self::_content(&[v_said.clone(), rt::default(n::G__content, 1)])?, &self::_content(&[v_clean.clone(), rt::default(n::G__content, 1)])?)?));
    }
    if rt::is(&v_route, &rt::g(crate::compose::routes::n::G_THE_OLD_ONE_POOL)) {
        return Ok(V::Bool(rt::meets(&self::_content(&[v_said.clone(), rt::default(n::G__content, 1)])?, &self::_content(&[v_clean.clone(), rt::g(n::G_OLD_ONE_VERBS)])?)?));
    }
    if (rt::is(&v_route, &rt::g(crate::compose::routes::n::G_INCLUDED)) && rt::truthy(&rt::method(&rt::g(n::G_INCLUDED_ASK), "search", &[v_clean.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_A_FIGURE_REPLY), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__answers_the_ask: rt::Sig = rt::Sig { name: "_answers_the_ask", params: &["route", "clean", "said"], positional: 3, vararg: false, kwarg: false };

/// Name the place, or say nothing and let the composer answer as it did.
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_understood = V::Undef;
    let mut v_clean = V::Undef;
    let mut v_route = V::Undef;
    let mut v_said = V::Undef;
    v_understood = { let o7 = rt::get(&v_memory, rt::k(K + 2 /* understood */))?; if rt::truthy(&o7) { o7 } else { V::dict(rt::Dict::default()) } };
    v_clean = crate::compose::fallback::_matchable(&[rt::call(&rt::g(crate::compose::fallback::n::G__plain), &[{ let o8 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o8) { o8 } else { v_text.clone() } }], &[])?])?;
    if rt::truthy(&crate::compose::findout::reads_as_busy(&[v_clean.clone()])?) {
        return Ok(V::None);
    }
    v_route = crate::compose::routes::options(&[v_clean.clone()])?;
    if !rt::truthy(&v_route) {
        return Ok(V::None);
    }
    v_said = self::_would_be_said(&[v_text.clone(), v_memory.clone()])?;
    if (rt::truthy(&crate::compose::fallback::_is_a_hedge(&[v_said.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G_SEARCH_ONLY), "search", &[{ let o9 = v_said.clone(); if rt::truthy(&o9) { o9 } else { rt::k(K + 1 /*  */).clone() } }], &[])?)) {
        return Ok(crate::compose::fallback_chain::_choose(&[v_route.clone(), v_memory.clone(), crate::compose::fallback::_matchable(&[v_text.clone()])?, V::None])?);
    }
    if (rt::is(&v_route, &rt::g(crate::compose::routes::n::G_INCLUDED)) && rt::truthy(&rt::method(&rt::g(n::G_INCLUDED_ASK), "search", &[v_clean.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_A_FIGURE_REPLY), "search", &[{ let o10 = v_said.clone(); if rt::truthy(&o10) { o10 } else { rt::k(K + 1 /*  */).clone() } }], &[])?)) {
        return Ok(crate::compose::fallback_chain::_choose(&[v_route.clone(), v_memory.clone(), crate::compose::fallback::_matchable(&[v_text.clone()])?, V::None])?);
    }
    if !rt::truthy(&self::_answers_the_ask(&[v_route.clone(), v_clean.clone(), { let o11 = v_said.clone(); if rt::truthy(&o11) { o11 } else { rt::k(K + 1 /*  */).clone() } }])?) {
        return Ok(crate::compose::fallback_chain::_choose(&[v_route.clone(), v_memory.clone(), crate::compose::fallback::_matchable(&[v_text.clone()])?, V::None])?);
    }
    return Ok(V::None);
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_fallback, rt::import_from(crate::compose::ID, "fallback")?);
    rt::gset(n::G_findout, rt::import_from(crate::compose::ID, "findout")?);
    rt::gset(n::G_routes, rt::import_from(crate::compose::ID, "routes")?);
    rt::gset(n::G_SEARCH_ONLY, rt::pattern(rt::k(K + 4), &V::Int(2))?);
    rt::gset(n::G_A_YES_OR_NO_ASK, rt::pattern(rt::k(K + 5), &V::Int(0))?);
    rt::gset(n::G_LIVE_ONLY, rt::pattern(rt::k(K + 6), &V::Int(2))?);
    rt::gset(n::G_INCLUDED_ASK, rt::pattern(rt::k(K + 7), &V::Int(2))?);
    rt::gset(n::G_A_FIGURE_REPLY, rt::pattern(rt::k(K + 8), &V::Int(2))?);
    rt::gset(n::G_MONEY_WORDS, rt::pattern(rt::k(K + 9), &V::Int(2))?);
    rt::gset(n::G_QUESTION_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 10))?], &[])?);
    rt::gset(n::G_OLD_ONE_VERBS, rt::b(B::frozenset, &[rt::split(rt::k(K + 11))?], &[])?);
    rt::gset(n::G__content, rt::def(&SIG__content, vec![V::Undef, rt::k(K + 12).clone()], self::_content));
    rt::gset(n::G_PRIORITY, V::Int(-999));
    rt::gset(n::G__would_be_said, rt::def(&SIG__would_be_said, vec![], self::_would_be_said));
    rt::gset(n::G__answers_the_ask, rt::def(&SIG__answers_the_ask, vec![], self::_answers_the_ask));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
