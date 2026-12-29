//! Generated from `bot/modules/hardpast.py` by tools/py2rs.py.
//!
//! A hard thing in the past is not a small account of the day.
//!
//! One fresh process a line, on main:
//!
//!     my dad was an alcoholic        -> "Sounds alright. Anything good in it?"
//!     i was homeless for a bit       -> "Good to hear. What was the best bit?"
//!     my marriage ended two years ago -> "Nice one. How did the rest of it go?"
//!     my dad walked out when i was ten -> "Sounds alright. Anything good in it?"
//!
//! Reported by ample-fan on `#routing` (94443). The person has just said the worst thing in their
//! life, flat, as where they come from, and the bot claps.
//!
//! Every guard there passes the line: the subject is the person's own ("my dad", "my marriage"), the
//! verb is a past tense ("was", "ended", "walked"), the line is short, and the bad-day list is a list
//! of one bad day - hospital, sacked, a row - rather than of a life event said once.
//!
//! So this is a band of its own, not a reading inside the small-day pool: the words below name
//! something that is still the person's history whatever else the line says, and a pool of the
//! greeting's must not be the answer to any of them.
//!
//! Under `answers` (0) and every module with something of its own, because a card built for the line
//! is a better answer than this: "my dad was a heavy drinker" keeps the calm, sober moment, and
//! "i had a crash on the motorway" keeps the roadside card. Above the greeting module's pools
//! (-1000), which is what these lines were reaching. A line that asks something ("is my dad an
//! alcoholic") is not this module's: nothing is being told, so the hedge and the cards keep it.
//!
//! Two things are fenced out of it, and both were found by a reviewer rather than by me:
//!
//! - **The hard thing has to be theirs.** A noun and a past tense say nothing about whose the prison
//!   is, so "the prison was built in 1800" and "the divorce rate went down last year" were being
//!   condoled with. The thing hangs on the person when a possessive or a family word stands in front
//!   of it ("my dad", "mum", "our marriage") or when the person is the subject ("i was homeless",
//!   "i went to prison", "we were"). Anything else is the world's, and this module passes on it.
//! - **A loss is the grief module's.** "my wife had a miscarriage last year" and "my baby was
//!   stillborn" had a warmer line already ("I'm so sorry. That's a real loss"), and this pool took it
//!   away, so a death, a lost pregnancy and a widow keep their own pool.
//! - **A blow is the safety modules'.** "my dad used to hit me" and "he beat me up" had a line that
//!   offers something ("Sorry to hear that. What would help most right now?"), and a pool that only
//!   asks about it is the weaker answer to the one line in a chat where somebody was hurt, so the
//!   violence words are not in the list at all.
//!
//! The words of the pool are said by `pick`, which keeps the last one it said out of the way, and
//! none of them opens on "Noted": that is the store's receipt word, the very thing this module
//! exists to stop answering these lines. None of them says anything about the person's present
//! either - "it is still in your week", "it still comes up", "how much of it is around now" were
//! claims about today that the line may have just contradicted, so every line is about the past and
//! leaves the door open without a tense.
//!
//! - **A hard thing the line says is over is not this module's.** "i went to prison years ago but i
//!   have a job now", "i was in rehab in 2019 and im clean since", "my dad was an alcoholic but hes
//!   been dry 20 years" are one sentence about a hard past and a good present, and a pool that has
//!   nothing to say about the ending must not answer the sentence that has one (`A_CLOSED`).
//!
//! A module that answers only the lines it is good at passes on everything else: `respond` returns
//! None on every other line and the bot answers it as it did before.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 453;
const K: u32 = 69611;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 35255;
    pub const G_pick: u32 = 35256;
    pub const G_A_HARD_PAST: u32 = 35257;
    pub const G_A_THE_PAST: u32 = 35258;
    pub const G_A_NEWS_ARRIVING: u32 = 35259;
    pub const G_A_CLOSING_WORD: u32 = 35260;
    pub const G_A_CLOSED: u32 = 35261;
    pub const G_A_OWNED: u32 = 35262;
    pub const G_A_BETWEEN: u32 = 35263;
    pub const G_A_SUBJECT: u32 = 35264;
    pub const G_A_LOSS: u32 = 35265;
    pub const G_A_HARD_PAST_SAID: u32 = 35266;
    pub const G_PRIORITY: u32 = 35267;
    pub const G__hangs_on_the_person: u32 = 35268;
    pub const G__the_hard_thing: u32 = 35269;
    pub const G_takes_as_it_comes: u32 = 35270;
    pub const G_respond: u32 = 35271;
}


/// True when the hard thing starting at `at` is the person's own rather than the world's.
pub fn _hangs_on_the_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_at = a[1].clone();
    let mut v_before = V::Undef;
    let mut v_word = V::Undef;
    let mut v_low = V::Undef;
    let mut v_seen = V::Undef;
    v_before = rt::slice(&rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), rt::slice(&v_clean, &V::None, &v_at, &V::None)?], &[])?, &V::Int(-6), &V::None, &V::None)?;
    'l2: for x1 in rt::iter(&rt::slice(&v_before, &V::Int(-4), &V::None, &V::None)?)? {
        v_word = x1;
        if (rt::contains(&rt::g(n::G_A_OWNED), &v_word)? || (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 1 /* 's */).clone()], &[])?) && rt::contains(&rt::g(n::G_A_OWNED), &rt::slice(&v_word, &V::None, &V::Int(-2), &V::None)?)?)) {
            return Ok(V::Bool(true));
        }
    }
    v_low = V::list({ let mut l3: Vec<V> = Vec::new();
    for x4 in rt::iter(&v_before)? {
    let v_word = x4;
    l3.push(rt::method(&v_word, "replace", &[rt::k(K + 2 /* ' */).clone(), rt::k(K + 3 /*  */).clone()], &[])?);
    }
l3 });
    v_seen = V::list({ let mut l5: Vec<V> = Vec::new();
    for x6 in rt::iter(&rt::b(B::enumerate, &[v_low.clone()], &[])?)? {
    let u7 = rt::unpack(&x6, 2)?;
    let v_i = u7[0].clone();
    let v_word = u7[1].clone();
    if !rt::contains(&rt::g(n::G_A_SUBJECT), &v_word)? { continue; }
    l5.push(v_i.clone());
    }
l5 });
    if rt::truthy(&v_seen) {
        return Ok(V::Bool({ let mut r8 = true;
        'g8: for x9 in rt::iter(&rt::slice(&v_low, &rt::add(&rt::index(&v_seen, &V::Int(-1))?, &V::Int(1))?, &V::None, &V::None)?)? {
        let v_word = x9;
        if !rt::contains(&rt::g(n::G_A_BETWEEN), &v_word)? { r8 = false; break 'g8; }
        }
r8 }));
    }
    return Ok(V::Bool(false));
}
static SIG__hangs_on_the_person: rt::Sig = rt::Sig { name: "_hangs_on_the_person", params: &["clean", "at"], positional: 2, vararg: false, kwarg: false };

/// The tidied line when it is a hard thing in the past told flat, else "".
pub fn _the_hard_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_understood = V::Undef;
    v_clean = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::str(&{ let o10 = v_text.clone(); if rt::truthy(&o10) { o10 } else { rt::k(K + 3 /*  */).clone() } }))?, "replace", &[rt::k(K + 5 /* ’ */).clone(), rt::k(K + 2 /* ' */).clone()], &[])?)?], &[])?;
    if (!rt::truthy(&v_clean) || rt::contains(&v_clean, rt::k(K + 6 /* ? */))?) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_understood = { let o12 = rt::get(&{ let o14 = v_memory.clone(); if rt::truthy(&o14) { o14 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* understood */))?; if rt::truthy(&o12) { o12 } else { V::dict(rt::Dict::default()) } };
    if (rt::isa(&v_understood, &[B::dict]) && rt::eq_str(&rt::str(&{ let o15 = rt::get(&v_understood, rt::k(K + 9 /* kind */))?; if rt::truthy(&o15) { o15 } else { rt::k(K + 3 /*  */).clone() } }), "question")) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_A_HARD_PAST), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    if !{ let mut r16 = false;
    'g16: for x17 in rt::iter(&rt::method(&rt::g(n::G_A_HARD_PAST), "finditer", &[v_clean.clone()], &[])?)? {
    let v_found = x17;
    if rt::truthy(&self::_hangs_on_the_person(&[v_clean.clone(), rt::method(&v_found, "start", &[], &[])?])?) { r16 = true; break 'g16; }
    }
r16 } {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_NEWS_ARRIVING), "search", &[v_clean.clone()], &[])?) || !rt::truthy(&rt::method(&rt::g(n::G_A_THE_PAST), "search", &[v_clean.clone()], &[])?)) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_LOSS), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_CLOSED), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    return Ok(v_clean.clone());
}
static SIG__the_hard_thing: rt::Sig = rt::Sig { name: "_the_hard_thing", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The claim is one reading of the whole line, so it is declared as well as banded.
pub fn takes_as_it_comes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let r18: Result<(), rt::Exc> = 't18: {
        return Ok(V::Bool(rt::truthy(&rt::tr!('t18, self::_the_hard_thing(&[v_text.clone(), v_memory.clone()])))));
        Ok(())
    };
    if let Err(e18) = r18 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG_takes_as_it_comes: rt::Sig = rt::Sig { name: "takes_as_it_comes", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// What a friend says to a hard thing from the past, or None on any other line.
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let r19: Result<(), rt::Exc> = 't19: {
        v_clean = rt::tr!('t19, self::_the_hard_thing(&[v_text.clone(), v_memory.clone()]));
        if !rt::truthy(&v_clean) {
            return Ok(V::None);
        }
        return Ok(rt::tr!('t19, crate::compose::pick(&[rt::g(n::G_A_HARD_PAST_SAID), v_memory.clone(), v_clean.clone()])));
        Ok(())
    };
    if let Err(e19) = r19 {
        {
            return Ok(V::None);
        }
    }
    unreachable!();
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_A_HARD_PAST, rt::pattern(rt::k(K + 10), &V::Int(0))?);
    rt::gset(n::G_A_THE_PAST, rt::pattern(rt::k(K + 11), &V::Int(0))?);
    rt::gset(n::G_A_NEWS_ARRIVING, rt::pattern(rt::k(K + 12), &V::Int(0))?);
    rt::gset(n::G_A_CLOSING_WORD, rt::k(K + 13).clone());
    rt::gset(n::G_A_CLOSED, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 14 /* \\b */), &rt::g_checked(n::G_A_CLOSING_WORD, "A_CLOSING_WORD")?)?, rt::k(K + 15))?, &rt::g_checked(n::G_A_CLOSING_WORD, "A_CLOSING_WORD")?)?, rt::k(K + 16))?, &V::Int(0))?);
    rt::gset(n::G_A_OWNED, rt::b(B::frozenset, &[rt::split(rt::k(K + 17))?], &[])?);
    rt::gset(n::G_A_BETWEEN, rt::b(B::frozenset, &[rt::split(rt::k(K + 18))?], &[])?);
    rt::gset(n::G_A_SUBJECT, rt::b(B::frozenset, &[rt::k(K + 19).clone()], &[])?);
    rt::gset(n::G_A_LOSS, rt::pattern(rt::k(K + 20), &V::Int(0))?);
    rt::gset(n::G_A_HARD_PAST_SAID, rt::k(K + 21).clone());
    rt::gset(n::G_PRIORITY, V::Int(-980));
    rt::gset(n::G__hangs_on_the_person, rt::def(&SIG__hangs_on_the_person, vec![], self::_hangs_on_the_person));
    rt::gset(n::G__the_hard_thing, rt::def(&SIG__the_hard_thing, vec![V::Undef, V::None], self::_the_hard_thing));
    rt::gset(n::G_takes_as_it_comes, rt::def(&SIG_takes_as_it_comes, vec![], self::takes_as_it_comes));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
