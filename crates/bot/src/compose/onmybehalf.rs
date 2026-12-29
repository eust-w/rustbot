//! Generated from `bot/compose/onmybehalf.py` by tools/py2rs.py.
//!
//! A line that hands the job to the bot, when the bot has no hands, no browser and no account.
//!
//! "search for flights for me", "book the tickets", "send me the recipe", "save this for later",
//! "add milk to my shopping list", "order more coffee on the app". Each of those was answered with
//! one of the composer's flat readings - "Got it. Is there anything you'd like a hand with?", "I'm
//! listening - say more if it helps", "Thanks for telling me - I'm here if you want to dig into any
//! of that" - and none of them is true, because nothing was done and nothing was even understood.
//! The person is not making small talk. They have handed over an errand.
//!
//! The honest answer has three parts, in this order, because a refusal on its own leaves them where
//! they started (STYLE.md, "Not knowing, honestly"):
//!
//! 1. what the bot cannot do, in a few words - no hands, no browser, no account, no card, and no
//!    list that outlives the chat;
//! 2. what it can do instead, which is always something: get the words right, weigh the price, sort
//!    the items, work out what to compare;
//! 3. the one place the rest happens - their app, their site, their notes, the send button.
//!
//! Four pools, one per kind of errand, because the way out differs: a search needs the details
//! before the site can be opened, a booking needs the small print read before the money goes, a
//! message needs the words, and a list needs to live somewhere that survives.
//!
//! Some of these errands have since been given their own answer elsewhere - a calendar line for "save
//! this for later", a booking line for "book the tickets", a printer line for "print this out". Those
//! are better than a general pool, and the queue in `greeting.py` reaches them first; this file only
//! ever replaces one of the composer's flat readings, so it stands down on every line that already
//! has an answer. What is left for it is the errand nobody has covered: the live look-up ("search
//! for flights for me", "check the price for me online") and the thing meant to leave here ("send me
//! the recipe"), both of which still come back with "I'm listening - say more if it helps" on main.
//!
//! Narrow on purpose. The ask must be an order at the front of the line ("book the tickets"), or the
//! same order with the asking put back in ("can you book the tickets for me"). A question about how
//! to do the thing ("how do i book a flight"), a weigh-up ("should i book now"), a line about
//! something already done ("i booked the tickets"), anything with a body, a symptom or a doctor in
//! it, and the emergency verbs (call, ring, dial, 999) all keep their own answer and never reach
//! this file. Only four of the composer's flat readings are replaced.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 66;
const K: u32 = 6286;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 7919;
    pub const G_fallback_data: u32 = 7920;
    pub const G_pick: u32 = 7921;
    pub const G__FLAT: u32 = 7922;
    pub const G__ASKING_BACK: u32 = 7923;
    pub const G__A_SEARCH: u32 = 7924;
    pub const G__A_SPEND: u32 = 7925;
    pub const G__A_MESSAGE_OUT: u32 = 7926;
    pub const G__A_LIST: u32 = 7927;
    pub const G__THEIR_ERRAND: u32 = 7928;
    pub const G__KEEP_OUT: u32 = 7929;
    pub const G_A_NO_SEARCH: u32 = 7930;
    pub const G_A_NO_SPEND: u32 = 7931;
    pub const G_A_NO_SEND: u32 = 7932;
    pub const G_A_NO_LIST: u32 = 7933;
    pub const G__THE_VERB_AND_THEN: u32 = 7934;
    pub const G__A_LEADING_PREPOSITION: u32 = 7935;
    pub const G__THE_ADDRESSEE: u32 = 7936;
    pub const G__THE_TAIL_OF_THE_ASK: u32 = 7937;
    pub const G__A_MERE_PRONOUN: u32 = 7938;
    pub const G__MINE: u32 = 7939;
    pub const G__YOURS: u32 = 7940;
    pub const G__facing_them: u32 = 7941;
    pub const G__what_was_asked_for: u32 = 7942;
    pub const G__is_a_flat_read: u32 = 7943;
    pub const G__is_a_hedge: u32 = 7944;
    pub const G__about_an_errand: u32 = 7945;
    pub const G_answer_for: u32 = 7946;
}


/// The person's own phrase turned to face them: "our flight times" -> "your flight times".
pub fn _facing_them(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    return Ok(rt::method(&rt::g(n::G__MINE), "sub", &[{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["found"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_found = a[0].clone();
    Ok(rt::index(&rt::g(n::G__YOURS), &rt::lower(&rt::method(&v_found, "group", &[V::Int(1)], &[])?)?)?)
}) }, v_phrase.clone()], &[])?);
}
static SIG__facing_them: rt::Sig = rt::Sig { name: "_facing_them", params: &["phrase"], positional: 1, vararg: false, kwarg: false };

/// The thing the person named in their errand, or "it" when they named nothing.
pub fn _what_was_asked_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_after = V::Undef;
    let mut v__ = V::Undef;
    let mut v_before = V::Undef;
    let mut v_words = V::Undef;
    v_after = rt::method(&rt::g(n::G__THE_VERB_AND_THEN), "sub", &[rt::k(K + 0 /*  */).clone(), { let o1 = v_clean.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } }], &[("count", V::Int(1))])?;
    v_after = rt::method(&rt::g(n::G__THE_ADDRESSEE), "sub", &[rt::k(K + 0 /*  */).clone(), { let o2 = v_after.clone(); if rt::truthy(&o2) { o2 } else { rt::k(K + 0 /*  */).clone() } }], &[("count", V::Int(1))])?;
    'l4: for x3 in rt::iter(&rt::b(B::range, &[V::Int(4)], &[])?)? {
        v__ = x3;
        v_before = v_after.clone();
        v_after = rt::strip(&rt::method(&rt::g(n::G__A_LEADING_PREPOSITION), "sub", &[rt::k(K + 0 /*  */).clone(), v_after.clone()], &[("count", V::Int(1))])?)?;
        v_after = rt::method(&rt::method(&rt::g(n::G__THE_TAIL_OF_THE_ASK), "sub", &[rt::k(K + 0 /*  */).clone(), v_after.clone()], &[])?, "strip", &[rt::k(K + 1 /*  .!?, */).clone()], &[])?;
        if rt::eq(&v_after, &v_before) {
            break 'l4;
        }
    }
    v_words = V::list({ let mut l5: Vec<V> = Vec::new();
    for x6 in rt::iter(&rt::split(&v_after)?)? {
    let v_w = x6;
    if !rt::truthy(&v_w) { continue; }
    l5.push(v_w.clone());
    }
l5 });
    if (!rt::truthy(&v_words) || rt::gt(&V::int(rt::len(&v_words)?), &V::Int(8))? || (rt::eq(&V::int(rt::len(&v_words)?), &V::Int(1)) && rt::contains(&rt::g(n::G__A_MERE_PRONOUN), &rt::index(&v_words, &V::Int(0))?)?)) {
        return Ok(rt::k(K + 2 /* it */).clone());
    }
    return Ok(rt::method(rt::k(K + 3 /*   */), "join", &[v_words.clone()], &[])?);
}
static SIG__what_was_asked_for: rt::Sig = rt::Sig { name: "_what_was_asked_for", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True for the composer's flat readings this module replaces, and nothing else.
pub fn _is_a_flat_read(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    return Ok(V::Bool({ let mut r7 = false;
    'g7: for x8 in rt::iter(&rt::g(n::G__FLAT))? {
    let v_pool = x8;
    if rt::contains(&v_pool, &v_reply)? { r7 = true; break 'g7; }
    }
r7 }));
}
static SIG__is_a_flat_read: rt::Sig = rt::Sig { name: "_is_a_flat_read", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// True for the composer's lines that say it cannot answer, or that nothing was said yet.
///
/// A search handed to the bot is the one errand where the hedge is not good enough: "google what
/// time the post office shuts" was answered "I'm not sure about that one, sorry - I'd rather not
/// guess. A quick search online will get you a solid answer" once the line was read as the ask
/// inside it, and the honest limit below says more (what it cannot do, what the person should
/// compare, where the rest is). The same goes for the store's "nothing said yet for that to be"
/// lines, which answer "google it for me" by asking what "it" is - the person did say what they
/// wanted done, and the search limit is the reply that says what happens to it.
///
/// The imports are inside the call because `fallback` is the heavy one and this file is reached
/// before it, and `store_lines` is data this file does not otherwise need.
pub fn _is_a_hedge(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let _ = rt::import_from(crate::compose::ID, "fallback")?;
    let _ = rt::import_from(crate::memory::ID, "store_lines")?;
    if rt::truthy(&rt::call(&rt::g(crate::compose::fallback::n::G_is_a_hedge), &[v_reply.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r9 = false;
    'g9: for x10 in rt::iter(&V::tuple(vec![rt::g(crate::memory::store_lines::n::G_POINTS_BACK_NOTHING), rt::g(crate::memory::store_lines::n::G_POINTING_WORD_NOTHING)]))? {
    let v_pool = x10;
    if rt::contains(&v_pool, &v_reply)? { r9 = true; break 'g9; }
    }
r9 }));
}
static SIG__is_a_hedge: rt::Sig = rt::Sig { name: "_is_a_hedge", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// The pool for the errand the line hands over, or None.
pub fn _about_an_errand(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_a_search = V::Undef;
    if rt::gt(&V::int(rt::len(&rt::split(&v_clean)?)?), &V::Int(14))? {
        return Ok(V::None);
    }
    v_a_search = V::Bool(rt::truthy(&rt::method(&rt::g(n::G__A_SEARCH), "search", &[v_clean.clone()], &[])?));
    if (!rt::truthy(&v_a_search) && !rt::truthy(&rt::method(&rt::g(n::G__THEIR_ERRAND), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__KEEP_OUT), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&v_a_search) {
        return Ok(rt::g(n::G_A_NO_SEARCH));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_SPEND), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::g(n::G_A_NO_SPEND));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_MESSAGE_OUT), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::g(n::G_A_NO_SEND));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_LIST), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::g(n::G_A_NO_LIST));
    }
    return Ok(V::None);
}
static SIG__about_an_errand: rt::Sig = rt::Sig { name: "_about_an_errand", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The honest line for an errand handed to a bot with no hands, or None.
pub fn answer_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_reply = a[2].clone();
    let mut v_clean = V::Undef;
    let mut v_pool = V::Undef;
    if !rt::truthy(&v_reply) {
        return Ok(V::None);
    }
    v_clean = rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::lower(&{ let o11 = v_text.clone(); if rt::truthy(&o11) { o11 } else { rt::k(K + 0 /*  */).clone() } })?)?], &[])?;
    if !rt::truthy(&v_clean) {
        return Ok(V::None);
    }
    v_pool = self::_about_an_errand(&[v_clean.clone()])?;
    if !rt::truthy(&v_pool) {
        return Ok(V::None);
    }
    if (!rt::truthy(&self::_is_a_flat_read(&[v_reply.clone()])?) && !(rt::is(&v_pool, &rt::g(n::G_A_NO_SEARCH)) && rt::truthy(&self::_is_a_hedge(&[v_reply.clone()])?))) {
        return Ok(V::None);
    }
    return Ok(rt::method(&crate::compose::pick(&[v_pool.clone(), v_memory.clone(), v_text.clone()])?, "format", &[], &[("what", self::_facing_them(&[self::_what_was_asked_for(&[v_clean.clone()])?])?)])?);
}
static SIG_answer_for: rt::Sig = rt::Sig { name: "answer_for", params: &["text", "memory", "reply"], positional: 3, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_fallback_data, rt::import_from(crate::compose::ID, "fallback_data")?);
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G__FLAT, V::tuple(vec![rt::g_checked(crate::compose::fallback_data::n::G_NEUTRAL, "NEUTRAL")?, rt::g_checked(crate::compose::fallback_data::n::G_A_THING_SEEN_TO, "A_THING_SEEN_TO")?, rt::g_checked(crate::compose::fallback_data::n::G_A_THING_DONE, "A_THING_DONE")?, rt::g_checked(crate::compose::fallback_data::n::G_A_SMALL_DAY, "A_SMALL_DAY")?]));
    rt::gset(n::G__ASKING_BACK, rt::pattern(rt::k(K + 4), &V::Int(0))?);
    rt::gset(n::G__A_SEARCH, rt::pattern(rt::k(K + 5), &V::Int(0))?);
    rt::gset(n::G__A_SPEND, rt::pattern(rt::k(K + 6), &V::Int(0))?);
    rt::gset(n::G__A_MESSAGE_OUT, rt::pattern(rt::k(K + 7), &V::Int(0))?);
    rt::gset(n::G__A_LIST, rt::pattern(rt::k(K + 8), &V::Int(0))?);
    rt::gset(n::G__THEIR_ERRAND, rt::pattern(rt::k(K + 9), &V::Int(0))?);
    rt::gset(n::G__KEEP_OUT, rt::pattern(rt::k(K + 10), &V::Int(0))?);
    rt::gset(n::G_A_NO_SEARCH, rt::k(K + 11).clone());
    rt::gset(n::G_A_NO_SPEND, rt::k(K + 12).clone());
    rt::gset(n::G_A_NO_SEND, rt::k(K + 13).clone());
    rt::gset(n::G_A_NO_LIST, rt::k(K + 14).clone());
    rt::gset(n::G__THE_VERB_AND_THEN, rt::pattern(rt::k(K + 15), &V::Int(2))?);
    rt::gset(n::G__A_LEADING_PREPOSITION, rt::pattern(rt::k(K + 16 /* ^\\s*(?:for|about|on|at|into|up|out|down|to)\\b\\s* */), &V::Int(2))?);
    rt::gset(n::G__THE_ADDRESSEE, rt::pattern(rt::k(K + 17 /* ^\\s*(?:me|us)\\b\\s* */), &V::Int(2))?);
    rt::gset(n::G__THE_TAIL_OF_THE_ASK, rt::pattern(rt::k(K + 18), &V::Int(2))?);
    rt::gset(n::G__A_MERE_PRONOUN, rt::b(B::frozenset, &[rt::k(K + 19).clone()], &[])?);
    rt::gset(n::G__MINE, rt::pattern(rt::k(K + 20 /* \\b(my|our|mine|ours)\\b */), &V::Int(2))?);
    rt::gset(n::G__YOURS, rt::k(K + 21).clone());
    rt::gset(n::G__facing_them, rt::def(&SIG__facing_them, vec![], self::_facing_them));
    rt::gset(n::G__what_was_asked_for, rt::def(&SIG__what_was_asked_for, vec![], self::_what_was_asked_for));
    rt::gset(n::G__is_a_flat_read, rt::def(&SIG__is_a_flat_read, vec![], self::_is_a_flat_read));
    rt::gset(n::G__is_a_hedge, rt::def(&SIG__is_a_hedge, vec![], self::_is_a_hedge));
    rt::gset(n::G__about_an_errand, rt::def(&SIG__about_an_errand, vec![], self::_about_an_errand));
    rt::gset(n::G_answer_for, rt::def(&SIG_answer_for, vec![], self::answer_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
