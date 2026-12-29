//! Generated from `bot/modules/a_fact_asked_again.py` by tools/py2rs.py.
//!
//! A fact asked for "again" is answered from the fact the store kept, not from the words of the ask.
//!
//! People finish a line with "again" when they mean "the thing I told you": "and whats my target
//! again", "what was i keeping away from again", "when is my return again". On `9cdc62fe0` all three
//! were punts in the chat that holds the answer:
//!
//!     im 14 stone / i want to get to 12 / and whats my target again
//!         -> That's beyond what I know well, sorry. Searching for it will turn up better sources...
//!     my daughter is allergic to nuts / what was i keeping away from again
//!         -> I don't know enough to answer that honestly. A search should sort you out quickly...
//!     im coming back on the 14th / when is my return again
//!         -> I'm not sure about that one, sorry - I'd rather not guess. A quick search online...
//!
//! The fault is not one wording. The store had already **kept** each of these facts under its own key -
//! `user["plans"]` holds "Get to 12" and "im coming back on the 14th", `others[0]["allergies"]` holds
//! "nuts" - and every reader in the store looks for the ask's own words in the chat. "target" is not
//! in "i want to get to 12", "keeping away from" is not in "allergic to nuts", "return" is not in
//! "coming back", so nothing matched and the turn fell to a search hedge.
//!
//! So the rule here is the other way round: **an "again" ask is a request for something already kept,
//! and the kind of thing it asks for picks the key.** A time asked for again is the dated plan they
//! told us; a thing to avoid asked for again is the allergy the store filed; a target asked for again
//! is the plan they stated. The words of the ask never have to appear in the line that answered it.
//!
//! Three things keep it off lines it should not answer:
//!
//! - **The store's own reading comes first.** `bot/memory/when.py::when_answer` answers "when is my
//!   flight again" from the words of the ask, and that answer is better than anything said back from a
//!   key, so this module passes whenever the store can read the time ask at all.
//! - **A question about the world is not a recall.** "should i eat less again", "what should i do
//!   again" want advice, and the "again" in them is not pointing at a fact.
//! - **One dated plan, or none.** A time asked for again is answered only when the chat holds a single
//!   dated plan. Two dates in the chat and there is no way to tell which one the ask means, so the
//!   turn is left alone rather than guessed at.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 410;
const K: u32 = 66013;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 32225;
    pub const G_when_store: u32 = 32226;
    pub const G_PRIORITY: u32 = 32227;
    pub const G_AGAIN: u32 = 32228;
    pub const G_AN_ASK: u32 = 32229;
    pub const G_NOT_A_RECALL: u32 = 32230;
    pub const G_A_TIME: u32 = 32231;
    pub const G_A_THING_TO_AVOID: u32 = 32232;
    pub const G_A_TARGET: u32 = 32233;
    pub const G_A_DATE: u32 = 32234;
    pub const G__the_plans: u32 = 32235;
    pub const G__the_allergies: u32 = 32236;
    pub const G__the_date_in: u32 = 32237;
    pub const G__the_time_asked_again: u32 = 32238;
    pub const G__the_thing_to_avoid_asked_again: u32 = 32239;
    pub const G_PLAN_OPENS: u32 = 32240;
    pub const G_THE_WORD_ASKED: u32 = 32241;
    pub const G__the_noun_asked: u32 = 32242;
    pub const G__a_name: u32 = 32243;
    pub const G__the_target_asked_again: u32 = 32244;
    pub const G_respond: u32 = 32245;
}


/// What the store kept as their plans, oldest first, newest last.
pub fn _the_plans(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_user = V::Undef;
    let mut v_plans = V::Undef;
    let mut v_latest = V::Undef;
    v_user = { let o2 = rt::get(&{ let o4 = v_memory.clone(); if rt::truthy(&o4) { o4 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 0 /* user */))?; if rt::truthy(&o2) { o2 } else { V::dict(rt::Dict::default()) } };
    v_plans = V::list({ let mut l5: Vec<V> = Vec::new();
    for x6 in rt::iter(&{ let o7 = rt::get(&v_user, rt::k(K + 1 /* plans */))?; if rt::truthy(&o7) { o7 } else { V::list(vec![]) } })? {
    let v_plan = x6;
    if !(rt::isa(&v_plan, &[B::str]) && rt::truthy(&rt::strip(&v_plan)?)) { continue; }
    l5.push(v_plan.clone());
    }
l5 });
    v_latest = rt::get(&v_user, rt::k(K + 2 /* plan */))?;
    if (rt::isa(&v_latest, &[B::str]) && rt::truthy(&rt::strip(&v_latest)?) && !rt::contains(&v_plans, &v_latest)?) {
        let _ = rt::method(&v_plans, "append", &[v_latest.clone()], &[])?;
    }
    return Ok(V::list({ let mut l8: Vec<V> = Vec::new();
    for x9 in rt::iter(&v_plans)? {
    let v_plan = x9;
    l8.push(rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&v_plan)?], &[])?);
    }
l8 }));
}
static SIG__the_plans: rt::Sig = rt::Sig { name: "_the_plans", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// [(who, what)] the store filed for the people in the chat, newest last.
pub fn _the_allergies(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_one = V::Undef;
    let mut v_who = V::Undef;
    let mut v_what = V::Undef;
    v_out = V::list(vec![]);
    'l14: for x10 in rt::iter(&{ let o11 = rt::get(&{ let o13 = v_memory.clone(); if rt::truthy(&o13) { o13 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* others */))?; if rt::truthy(&o11) { o11 } else { V::list(vec![]) } })? {
        v_one = x10;
        if !rt::isa(&v_one, &[B::dict]) {
            continue 'l14;
        }
        v_who = rt::strip(&rt::str(&{ let o15 = rt::get(&v_one, rt::k(K + 6 /* who */))?; if rt::truthy(&o15) { o15 } else { rt::k(K + 5 /*  */).clone() } }))?;
        'l18: for x16 in rt::iter(&{ let o17 = rt::get(&v_one, rt::k(K + 7 /* allergies */))?; if rt::truthy(&o17) { o17 } else { V::list(vec![]) } })? {
            v_what = x16;
            v_what = rt::strip(&rt::str(&{ let o19 = v_what.clone(); if rt::truthy(&o19) { o19 } else { rt::k(K + 5 /*  */).clone() } }))?;
            if rt::truthy(&v_what) {
                let _ = rt::method(&v_out, "append", &[V::tuple(vec![v_who.clone(), v_what.clone()])], &[])?;
            }
        }
    }
    return Ok(v_out.clone());
}
static SIG__the_allergies: rt::Sig = rt::Sig { name: "_the_allergies", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The date a plan carries, in the words the plan says it, or None.
pub fn _the_date_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_plan = a[0].clone();
    let mut v_pattern = V::Undef;
    let mut v_match = V::Undef;
    'l21: for x20 in rt::iter(&rt::g(n::G_A_DATE))? {
        v_pattern = x20;
        v_match = rt::method(&v_pattern, "search", &[v_plan.clone()], &[])?;
        if rt::truthy(&v_match) {
            return Ok(rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::method(&v_match, "group", &[V::Int(0)], &[])?)?], &[])?);
        }
    }
    return Ok(V::None);
}
static SIG__the_date_in: rt::Sig = rt::Sig { name: "_the_date_in", params: &["plan"], positional: 1, vararg: false, kwarg: false };

/// The one dated plan the chat holds, said back, or None.
pub fn _the_time_asked_again(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_dated = V::Undef;
    let r22: Result<(), rt::Exc> = 't22: {
        if rt::truthy(&rt::tr!('t22, crate::memory::when::when_answer(&[v_text.clone(), v_memory.clone()]))) {
            return Ok(V::None);
        }
        Ok(())
    };
    if let Err(e22) = r22 {
        {
            return Ok(V::None);
        }
    }
    v_dated = V::list({ let mut l23: Vec<V> = Vec::new();
    for x24 in { let mut l25: Vec<V> = Vec::new();
    for x26 in rt::iter(&self::_the_plans(&[v_memory.clone()])?)? {
    let v_plan = x26;
    l25.push(self::_the_date_in(&[v_plan.clone()])?);
    }
l25 }.into_iter() {
    let v_date = x24;
    if !rt::truthy(&v_date) { continue; }
    l23.push(v_date.clone());
    }
l23 });
    if !rt::eq(&V::int(rt::len(&v_dated)?), &V::Int(1)) {
        return Ok(V::None);
    }
    return Ok(rt::add(&rt::add(rt::k(K + 8 /* You said  */), &rt::index(&v_dated, &V::Int(0))?)?, rt::k(K + 9 /* . */))?);
}
static SIG__the_time_asked_again: rt::Sig = rt::Sig { name: "_the_time_asked_again", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The allergy the store filed, said back, or None.
pub fn _the_thing_to_avoid_asked_again(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_allergies = V::Undef;
    let mut v_who = V::Undef;
    let mut v_what = V::Undef;
    v_allergies = self::_the_allergies(&[v_memory.clone()])?;
    if !rt::truthy(&v_allergies) {
        return Ok(V::None);
    }
    let w27 = rt::index(&v_allergies, &V::Int(-1))?;
    let u27 = rt::unpack(&w27, 2)?;
    v_who = u27[0].clone();
    v_what = u27[1].clone();
    if rt::truthy(&v_who) {
        return Ok(rt::add(&rt::add(&rt::add(&rt::method(&v_what, "capitalize", &[], &[])?, rt::k(K + 10 /*  - your  */))?, &v_who)?, rt::k(K + 11 /*  is allergic to them. */))?);
    }
    return Ok(rt::add(&rt::method(&v_what, "capitalize", &[], &[])?, rt::k(K + 9 /* . */))?);
}
static SIG__the_thing_to_avoid_asked_again: rt::Sig = rt::Sig { name: "_the_thing_to_avoid_asked_again", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The person's own word for the thing they asked about again.
pub fn _the_noun_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_word = V::Undef;
    let mut v_noun = V::Undef;
    v_low = rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::lower(&v_text)?)?], &[])?;
    'l29: for x28 in rt::iter(&rt::g(n::G_THE_WORD_ASKED))? {
        let w30 = x28;
        let u30 = rt::unpack(&w30, 2)?;
        v_word = u30[0].clone();
        v_noun = u30[1].clone();
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 12 /* \\b */), &v_word)?, rt::k(K + 13 /* s?\\b */))?, v_low.clone()], &[])?) {
            return Ok(v_noun.clone());
        }
    }
    return Ok(rt::k(K + 2 /* plan */).clone());
}
static SIG__the_noun_asked: rt::Sig = rt::Sig { name: "_the_noun_asked", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether the word the plan opens on is somebody's or something's name, so it keeps its capital.
pub fn _a_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_plan = a[0].clone();
    let mut v_first = V::Undef;
    v_first = if rt::truthy(&rt::split(&v_plan)?) { rt::index(&rt::split(&v_plan)?, &V::Int(0))? } else { rt::k(K + 5 /*  */).clone() };
    return Ok({ let o31 = V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 14).clone(), v_first.clone(), V::Int(2)], &[])?)); if !rt::truthy(&o31) { o31 } else { rt::method(&rt::slice(&v_first, &V::None, &V::Int(1), &V::None)?, "isupper", &[], &[])? } });
}
static SIG__a_name: rt::Sig = rt::Sig { name: "_a_name", params: &["plan"], positional: 1, vararg: false, kwarg: false };

/// The plan they stated, said back under the word they used for it, or None.
pub fn _the_target_asked_again(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_plans = V::Undef;
    let mut v_plan = V::Undef;
    let mut v_low = V::Undef;
    let mut v_opener = V::Undef;
    let mut v_noun = V::Undef;
    v_plans = self::_the_plans(&[v_memory.clone()])?;
    if !rt::truthy(&v_plans) {
        return Ok(V::None);
    }
    v_plan = rt::index(&v_plans, &V::Int(-1))?;
    v_low = rt::lower(&v_plan)?;
    'l33: for x32 in rt::iter(&rt::g(n::G_PLAN_OPENS))? {
        v_opener = x32;
        if rt::truthy(&rt::method(&v_low, "startswith", &[v_opener.clone()], &[])?) {
            v_plan = rt::slice(&v_plan, &V::int(rt::len(&v_opener)?), &V::None, &V::None)?;
            break 'l33;
        }
    }
    v_noun = self::_the_noun_asked(&[v_text.clone()])?;
    if (rt::truthy(&rt::method(&rt::slice(&v_plan, &V::None, &V::Int(1), &V::None)?, "isupper", &[], &[])?) && !rt::truthy(&rt::method(&rt::slice(&v_plan, &V::None, &V::Int(2), &V::None)?, "isupper", &[], &[])?) && !rt::truthy(&self::_a_name(&[v_plan.clone()])?)) {
        v_plan = rt::add(&rt::lower(&rt::index(&v_plan, &V::Int(0))?)?, &rt::slice(&v_plan, &V::Int(1), &V::None, &V::None)?)?;
    }
    return Ok(rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 15 /* You said your  */), &v_noun)?, rt::k(K + 16 /*  is to  */))?, &rt::method(&v_plan, "rstrip", &[rt::k(K + 17 /* .!? */).clone()], &[])?)?, rt::k(K + 9 /* . */))?);
}
static SIG__the_target_asked_again: rt::Sig = rt::Sig { name: "_the_target_asked_again", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The fact the store kept for the kind of thing the line asks for again, or None.
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_low = V::Undef;
    if (!rt::isa(&v_text, &[B::str]) || !rt::isa(&v_memory, &[B::dict])) {
        return Ok(V::None);
    }
    v_low = rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::lower(&v_text)?)?], &[])?;
    if (!rt::truthy(&rt::method(&rt::g(n::G_AGAIN), "search", &[v_low.clone()], &[])?) || !rt::truthy(&rt::method(&rt::g(n::G_AN_ASK), "search", &[v_low.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NOT_A_RECALL), "search", &[v_low.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_TIME), "search", &[v_low.clone()], &[])?) {
        return Ok(self::_the_time_asked_again(&[v_text.clone(), v_memory.clone()])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_THING_TO_AVOID), "search", &[v_low.clone()], &[])?) {
        return Ok(self::_the_thing_to_avoid_asked_again(&[v_text.clone(), v_memory.clone()])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_TARGET), "search", &[v_low.clone()], &[])?) {
        return Ok(self::_the_target_asked_again(&[v_text.clone(), v_memory.clone()])?);
    }
    return Ok(V::None);
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_when_store, rt::import_from(crate::memory::ID, "when")?);
    rt::gset(n::G_PRIORITY, V::Int(7050));
    rt::gset(n::G_AGAIN, rt::pattern(rt::k(K + 18 /* \\bagain\\b */), &V::Int(2))?);
    rt::gset(n::G_AN_ASK, rt::pattern(rt::k(K + 19), &V::Int(2))?);
    rt::gset(n::G_NOT_A_RECALL, rt::pattern(rt::k(K + 20), &V::Int(2))?);
    rt::gset(n::G_A_TIME, rt::pattern(rt::k(K + 21 /* \\bwhen\\b|\\bwhat (?:day|date|time)\\b */), &V::Int(2))?);
    rt::gset(n::G_A_THING_TO_AVOID, rt::pattern(rt::k(K + 22), &V::Int(2))?);
    rt::gset(n::G_A_TARGET, rt::pattern(rt::k(K + 23), &V::Int(2))?);
    rt::gset(n::G_A_DATE, V::tuple(vec![rt::pattern(rt::k(K + 24), &V::Int(2))?, rt::pattern(rt::k(K + 25), &V::Int(2))?, rt::pattern(rt::k(K + 26), &V::Int(2))?, rt::pattern(rt::k(K + 27 /* \\b(?:the\\s+)?\\d{1,2}(?:st|nd|rd|th)\\b */), &V::Int(2))?, rt::pattern(rt::k(K + 28), &V::Int(2))?, rt::pattern(rt::k(K + 29), &V::Int(2))?]));
    rt::gset(n::G__the_plans, rt::def(&SIG__the_plans, vec![], self::_the_plans));
    rt::gset(n::G__the_allergies, rt::def(&SIG__the_allergies, vec![], self::_the_allergies));
    rt::gset(n::G__the_date_in, rt::def(&SIG__the_date_in, vec![], self::_the_date_in));
    rt::gset(n::G__the_time_asked_again, rt::def(&SIG__the_time_asked_again, vec![], self::_the_time_asked_again));
    rt::gset(n::G__the_thing_to_avoid_asked_again, rt::def(&SIG__the_thing_to_avoid_asked_again, vec![], self::_the_thing_to_avoid_asked_again));
    rt::gset(n::G_PLAN_OPENS, rt::k(K + 30).clone());
    rt::gset(n::G_THE_WORD_ASKED, rt::k(K + 31).clone());
    rt::gset(n::G__the_noun_asked, rt::def(&SIG__the_noun_asked, vec![], self::_the_noun_asked));
    rt::gset(n::G__a_name, rt::def(&SIG__a_name, vec![], self::_a_name));
    rt::gset(n::G__the_target_asked_again, rt::def(&SIG__the_target_asked_again, vec![], self::_the_target_asked_again));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
