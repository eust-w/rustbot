//! Generated from `bot/memory/rates.py` by tools/py2rs.py.
//!
//! How often a thing they do happens, said of themselves.
//!
//!     i go to the gym twice a week
//!     how often was that again
//!       "You go to the gym twice a week."
//!
//! The store kept the hours a person's day runs on (`bot/modules/memory_store.py`, `_the_times`)
//! but nothing about how often they do a thing, so a late "how often was that again" reached the
//! detail ask-back and asked them the question they were asking the bot ("You haven't said - how
//! often was that?"), and "how often do i go to the gym" was answered from the exercise entry's
//! guideline rather than from the twice they had told it. This is the same shape of fact as a time
//! of day with a different unit, so it is filed the same way: against the doing they named, newest
//! winning, and read back in their own words.
//!
//! Only a first-person line is filed, so "my husband goes to the gym twice a week" is not put on
//! them; a pronoun in the ask never names a doing ("how often should i feed them" after "i water
//! them every day" is about feeding, which nothing here holds); and a rate asked for as advice
//! ("how often should i water them") is the knowledge base's, not this reader's.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 360;
const K: u32 = 60464;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 27722;
    pub const G_pick: u32 = 27723;
    pub const G_RATES_TEXT: u32 = 27724;
    pub const G_RATES_END: u32 = 27725;
    pub const G_RATES_SAID: u32 = 27726;
    pub const G_RATES_SUBJECT: u32 = 27727;
    pub const G_RATES_FIX_LEAD: u32 = 27728;
    pub const G_RATES_IGNORE: u32 = 27729;
    pub const G_RATES_ASK_LEAD: u32 = 27730;
    pub const G_RATES_LEAD: u32 = 27731;
    pub const G_RATES_CORRECTION_LEAD: u32 = 27732;
    pub const G_RATES_CORRECTION_TAIL: u32 = 27733;
    pub const G_A_BARE_COUNT: u32 = 27734;
    pub const G_A_BARE_RATE: u32 = 27735;
    pub const G_A_COUNT_AND_PERIOD: u32 = 27736;
    pub const G__the_rates: u32 = 27737;
    pub const G_RATES_FILLER_LEAD: u32 = 27738;
    pub const G__keep_a_rate_of_a_doing: u32 = 27739;
    pub const G__keep_a_rate: u32 = 27740;
    pub const G__the_newest_recent_rate: u32 = 27741;
    pub const G__the_rate_put_right: u32 = 27742;
    pub const G_keep: u32 = 27743;
    pub const G_RATES_ADVICE: u32 = 27744;
    pub const G_RATES_ASK: u32 = 27745;
    pub const G_COUNTS_A_PERIOD: u32 = 27746;
    pub const G_RATES_PRONOUN: u32 = 27747;
    pub const G_RATES_ASK_FILLER: u32 = 27748;
    pub const G_is_a_rate_ask: u32 = 27749;
    pub const G_answer: u32 = 27750;
}


pub fn _the_rates(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_held = V::Undef;
    v_held = rt::get(&v_memory, rt::k(K + 0 /* rates */))?;
    return Ok(if rt::isa(&v_held, &[B::list]) { v_held.clone() } else { V::list(vec![]) });
}
static SIG__the_rates: rt::Sig = rt::Sig { name: "_the_rates", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// File a rate a line says of a doing that is not put as their own: "the boiler gets serviced
/// once a year", "our 7 month old is waking every 2 hours".
///
/// A question ("how often should i water them") and advice to them ("you should water them twice
/// a week") are not things to keep; a line whose rate is the whole of it ("twice a week") is an
/// answer to a question the bot asked, not a fact about a doing.
pub fn _keep_a_rate_of_a_doing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_rate = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_words = V::Undef;
    let mut v_what = V::Undef;
    let mut v_lead = V::Undef;
    v_words = rt::split(&v_said)?;
    if (!rt::truthy(&v_words) || rt::contains(&rt::g(n::G_RATES_ASK_LEAD), &rt::index(&v_words, &V::Int(0))?)? || rt::truthy(&rt::method(&rt::g(n::G_RATES_ASK), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_RATES_ADVICE), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::contains(rt::k(K + 1), &rt::index(&v_words, &V::Int(0))?)? {
        return Ok(V::None);
    }
    v_what = rt::method(&rt::g(n::G_RATES_SAID), "sub", &[rt::k(K + 2 /*   */).clone(), v_said.clone()], &[])?;
    v_what = rt::method(&rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&v_what)?], &[])?, "strip", &[rt::k(K + 3 /*  .,!;:- */).clone()], &[])?;
    v_lead = rt::slice(&rt::split(&v_what)?, &V::None, &V::Int(1), &V::None)?;
    if (rt::truthy(&v_lead) && rt::contains(&rt::g(n::G_RATES_FILLER_LEAD), &rt::index(&v_lead, &V::Int(0))?)?) {
        v_what = rt::method(&rt::method(rt::k(K + 2 /*   */), "join", &[rt::slice(&rt::split(&v_what)?, &V::Int(1), &V::None, &V::None)?], &[])?, "strip", &[rt::k(K + 3 /*  .,!;:- */).clone()], &[])?;
    }
    if (!rt::truthy(&v_what) || !rt::truthy(&V::list({ let mut l1: Vec<V> = Vec::new();
    for x2 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 4 /* [a-z']+ */).clone(), v_what.clone()], &[])?)? {
    let v_w = x2;
    if !!rt::contains(&rt::g(n::G_RATES_IGNORE), &v_w)? { continue; }
    l1.push(v_w.clone());
    }
l1 }))) {
        return Ok(V::None);
    }
    let _ = self::_keep_a_rate(&[v_memory.clone(), v_what.clone(), rt::method(&v_rate, "group", &[rt::k(K + 5 /* how */).clone()], &[])?, v_said.clone(), V::Bool(false)])?;
    Ok(V::None)
}
static SIG__keep_a_rate_of_a_doing: rt::Sig = rt::Sig { name: "_keep_a_rate_of_a_doing", params: &["said", "rate", "memory"], positional: 3, vararg: false, kwarg: false };

/// File one rate they said of a doing, newest winning for that doing.
///
/// `own` is whether the doing is theirs ("i go to the gym twice a week") or somebody else's
/// ("our 7 month old is waking every 2 hours"); only the first is said back as what they do.
pub fn _keep_a_rate(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_what = a[1].clone();
    let mut v_how = a[2].clone();
    let mut v_said = a[3].clone();
    let mut v_own = a[4].clone();
    let mut v_held = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_item = V::Undef;
    v_what = rt::method(&rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::str(&{ let o3 = v_what.clone(); if rt::truthy(&o3) { o3 } else { rt::k(K + 6 /*  */).clone() } }))?], &[])?, "strip", &[rt::k(K + 3 /*  .,!;:- */).clone()], &[])?;
    v_how = rt::method(&rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::str(&{ let o4 = v_how.clone(); if rt::truthy(&o4) { o4 } else { rt::k(K + 6 /*  */).clone() } }))?], &[])?, "strip", &[rt::k(K + 3 /*  .,!;:- */).clone()], &[])?;
    if (!rt::truthy(&v_what) || !rt::truthy(&v_how)) {
        return Ok(V::None);
    }
    v_held = self::_the_rates(&[v_memory.clone()])?;
    v_turn = V::int(rt::len(&{ let o5 = rt::get(&v_memory, rt::k(K + 7 /* turns */))?; if rt::truthy(&o5) { o5 } else { V::list(vec![]) } })?);
    let mut else7 = true;
    'l7: for x6 in rt::iter(&v_held)? {
        v_item = x6;
        if (rt::isa(&v_item, &[B::dict]) && rt::eq(&rt::get(&v_item, rt::k(K + 8 /* what */))?, &v_what)) {
            let w8 = v_how.clone();
            rt::set_index(&v_item, rt::k(K + 5 /* how */), w8)?;
            let w9 = v_said.clone();
            rt::set_index(&v_item, rt::k(K + 9 /* said */), w9)?;
            let w10 = v_turn.clone();
            rt::set_index(&v_item, rt::k(K + 10 /* turn */), w10)?;
            let w11 = V::Bool(rt::truthy(&v_own));
            rt::set_index(&v_item, rt::k(K + 11 /* own */), w11)?;
            else7 = false;
            break 'l7;
        }
    }
    if else7 {
        let _ = rt::method(&v_held, "append", &[{ let mut d12 = rt::Dict::default();
rt::dict_put(&mut d12, rt::k(K + 8 /* what */).clone(), v_what.clone())?;
rt::dict_put(&mut d12, rt::k(K + 5 /* how */).clone(), v_how.clone())?;
rt::dict_put(&mut d12, rt::k(K + 9 /* said */).clone(), v_said.clone())?;
rt::dict_put(&mut d12, rt::k(K + 10 /* turn */).clone(), v_turn.clone())?;
rt::dict_put(&mut d12, rt::k(K + 11 /* own */).clone(), V::Bool(rt::truthy(&v_own)))?;
V::dict(d12) }], &[])?;
    }
    let w13 = rt::slice(&v_held, &V::Int(-8), &V::None, &V::None)?;
    rt::set_index(&v_memory, rt::k(K + 0 /* rates */), w13)?;
    Ok(V::None)
}
static SIG__keep_a_rate: rt::Sig = rt::Sig { name: "_keep_a_rate", params: &["memory", "what", "how", "said", "own"], positional: 5, vararg: false, kwarg: false };

/// The newest rate on file said a turn or two ago, which a bare correction can be about.
pub fn _the_newest_recent_rate(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_within = a[1].clone();
    let mut v_turn = V::Undef;
    let mut v_item = V::Undef;
    v_turn = V::int(rt::len(&{ let o14 = rt::get(&v_memory, rt::k(K + 7 /* turns */))?; if rt::truthy(&o14) { o14 } else { V::list(vec![]) } })?);
    'l16: for x15 in rt::iter(&rt::b(B::reversed, &[self::_the_rates(&[v_memory.clone()])?], &[])?)? {
        v_item = x15;
        if (!rt::isa(&v_item, &[B::dict]) || !rt::truthy(&rt::get(&v_item, rt::k(K + 5 /* how */))?)) {
            continue 'l16;
        }
        if rt::le(&rt::sub(&v_turn, &rt::b(B::int, &[{ let o17 = rt::get(&v_item, rt::k(K + 10 /* turn */))?; if rt::truthy(&o17) { o17 } else { V::Int(0) } }], &[])?)?, &v_within)? {
            return Ok(v_item.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_newest_recent_rate: rt::Sig = rt::Sig { name: "_the_newest_recent_rate", params: &["memory", "within"], positional: 2, vararg: false, kwarg: false };

/// File a correction of a rate that names no doing of its own, when there is one to correct.
///
/// "actually 5 times" and "no wait, twice a week" are the line before, put right. The count alone
/// keeps the period the rate was said with, because the person is changing how many and not how
/// often the period runs: "i walk 3 times a week" then "actually 5 times" is five times a week,
/// not five times ever.
pub fn _the_rate_put_right(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_count = V::Undef;
    let mut v_whole = V::Undef;
    let mut v_item = V::Undef;
    let mut v_period = V::Undef;
    let mut v_held = V::Undef;
    v_said = rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::str(&{ let o18 = v_text.clone(); if rt::truthy(&o18) { o18 } else { rt::k(K + 6 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    v_count = rt::method(&rt::g(n::G_A_BARE_COUNT), "match", &[v_said.clone()], &[])?;
    v_whole = if rt::truthy(&v_count) { V::None } else { rt::method(&rt::g(n::G_A_BARE_RATE), "match", &[v_said.clone()], &[])? };
    if (!rt::truthy(&v_count) && !rt::truthy(&v_whole)) {
        return Ok(V::Bool(false));
    }
    v_item = self::_the_newest_recent_rate(&[v_memory.clone(), V::Int(2)])?;
    if rt::is_none(&v_item) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&v_count) {
        v_period = rt::method(&v_count, "group", &[rt::k(K + 12 /* period */).clone()], &[])?;
        if !rt::truthy(&v_period) {
            v_held = rt::method(&rt::g(n::G_A_COUNT_AND_PERIOD), "match", &[rt::strip(&rt::str(&{ let o19 = rt::get(&v_item, rt::k(K + 5 /* how */))?; if rt::truthy(&o19) { o19 } else { rt::k(K + 6 /*  */).clone() } }))?], &[])?;
            if rt::is_none(&v_held) {
                return Ok(V::Bool(false));
            }
            v_period = rt::method(&v_held, "group", &[rt::k(K + 12 /* period */).clone()], &[])?;
        }
        let w20 = rt::add(&rt::add(&rt::lower(&rt::method(&v_count, "group", &[rt::k(K + 13 /* num */).clone()], &[])?)?, rt::k(K + 14 /*  times a  */))?, &rt::lower(&v_period)?)?;
        rt::set_index(&v_item, rt::k(K + 5 /* how */), w20)?;
    } else {
        let w21 = rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::lower(&rt::method(&v_whole, "group", &[rt::k(K + 5 /* how */).clone()], &[])?)?)?], &[])?;
        rt::set_index(&v_item, rt::k(K + 5 /* how */), w21)?;
    }
    let w22 = rt::lower(&v_said)?;
    rt::set_index(&v_item, rt::k(K + 9 /* said */), w22)?;
    let w24 = V::int(rt::len(&{ let o23 = rt::get(&v_memory, rt::k(K + 7 /* turns */))?; if rt::truthy(&o23) { o23 } else { V::list(vec![]) } })?);
    rt::set_index(&v_item, rt::k(K + 10 /* turn */), w24)?;
    let w25 = self::_the_rates(&[v_memory.clone()])?;
    rt::set_index(&v_memory, rt::k(K + 0 /* rates */), w25)?;
    return Ok(V::Bool(true));
}
static SIG__the_rate_put_right: rt::Sig = rt::Sig { name: "_the_rate_put_right", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Keep a rate a line says of a doing: "i go to the gym twice a week".
///
/// A rate said of somebody else's doing ("our 7 month old is waking every 2 hours") is kept
/// too, filed against the doing as the line put it, because the late ask is the same ask ("how
/// often was he waking") and it was being answered with the first line's card again.
pub fn keep(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clause = V::Undef;
    let mut v_said = V::Undef;
    let mut v_rate = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_inner = V::Undef;
    let mut v_what = V::Undef;
    let mut v_words = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_held = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_item = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_theirs = V::Undef;
    if (!rt::isa(&v_text, &[B::str]) || !rt::isa(&v_memory, &[B::dict])) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_the_rate_put_right(&[v_text.clone(), v_memory.clone()])?) {
        return Ok(V::None);
    }
    'l27: for x26 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 15 /* [.;!?,]|\\band\\b|\\bbut\\b */).clone(), rt::lower(&v_text)?], &[])?)? {
        v_clause = x26;
        v_said = rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&v_clause)?], &[])?;
        if !rt::truthy(&v_said) {
            continue 'l27;
        }
        v_rate = rt::method(&rt::g(n::G_RATES_SAID), "search", &[v_said.clone()], &[])?;
        if !rt::truthy(&v_rate) {
            continue 'l27;
        }
        v_subject = rt::method(&rt::g(n::G_RATES_SUBJECT), "match", &[v_said.clone()], &[])?;
        if !rt::truthy(&v_subject) {
            let _ = self::_keep_a_rate_of_a_doing(&[v_said.clone(), v_rate.clone(), v_memory.clone()])?;
            continue 'l27;
        }
        if !rt::contains(rt::k(K + 16), &rt::lower(&rt::method(&v_subject, "group", &[rt::k(K + 17 /* subj */).clone()], &[])?)?)? {
            let _ = self::_keep_a_rate_of_a_doing(&[v_said.clone(), v_rate.clone(), v_memory.clone()])?;
            continue 'l27;
        }
        v_rest = rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::method(&v_subject, "group", &[rt::k(K + 18 /* rest */).clone()], &[])?)?], &[])?;
        v_inner = rt::method(&rt::g(n::G_RATES_SAID), "search", &[v_rest.clone()], &[])?;
        v_what = rt::method(&if rt::truthy(&v_inner) { rt::slice(&v_rest, &V::None, &rt::method(&v_inner, "start", &[], &[])?, &V::None)? } else { rt::k(K + 6 /*  */).clone() }, "strip", &[rt::k(K + 19 /*  .,!;:-! */).clone()], &[])?;
        v_what = rt::join(rt::k(K + 2 /*   */), { let mut l28: Vec<V> = Vec::new();
        for x29 in rt::iter(&rt::split(&v_what)?)? {
        let v_word = x29;
        l28.push(v_word.clone());
        }
l28 })?;
        v_words = V::list({ let mut l30: Vec<V> = Vec::new();
        for x31 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 4 /* [a-z']+ */).clone(), v_what.clone()], &[])?)? {
        let v_word = x31;
        if !!rt::contains(&rt::g(n::G_RATES_IGNORE), &v_word)? { continue; }
        l30.push(v_word.clone());
        }
l30 });
        if !rt::truthy(&v_words) {
            continue 'l27;
        }
        v_lead = rt::split(&rt::strip(&{ let o32 = rt::method(&v_subject, "group", &[rt::k(K + 20 /* lead */).clone()], &[])?; if rt::truthy(&o32) { o32 } else { rt::k(K + 6 /*  */).clone() } })?)?;
        if (rt::truthy(&v_lead) && rt::contains(&rt::g(n::G_RATES_FIX_LEAD), &rt::index(&v_lead, &V::Int(0))?)?) {
            v_held = self::_the_rates(&[v_memory.clone()])?;
            v_turn = V::int(rt::len(&{ let o33 = rt::get(&v_memory, rt::k(K + 7 /* turns */))?; if rt::truthy(&o33) { o33 } else { V::list(vec![]) } })?);
            let mut else35 = true;
            'l35: for x34 in rt::iter(&rt::b(B::reversed, &[v_held.clone()], &[])?)? {
                v_item = x34;
                if (!rt::isa(&v_item, &[B::dict]) || !rt::truthy(&rt::get(&v_item, rt::k(K + 5 /* how */))?)) {
                    continue 'l35;
                }
                v_mine = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 4 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o36 = rt::get(&v_item, rt::k(K + 8 /* what */))?; if rt::truthy(&o36) { o36 } else { rt::k(K + 6 /*  */).clone() } }))?], &[])?], &[])?;
                v_theirs = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 4 /* [a-z']+ */).clone(), rt::lower(&v_what)?], &[])?], &[])?;
                if (rt::meets(&v_mine, &v_theirs)? || rt::le(&rt::sub(&v_turn, &rt::b(B::int, &[{ let o37 = rt::get(&v_item, rt::k(K + 10 /* turn */))?; if rt::truthy(&o37) { o37 } else { V::Int(0) } }], &[])?)?, &V::Int(2))?) {
                    let w39 = { let o38 = rt::get(&v_item, rt::k(K + 8 /* what */))?; if rt::truthy(&o38) { o38 } else { v_what.clone() } };
                    rt::set_index(&v_item, rt::k(K + 8 /* what */), w39)?;
                    let w40 = rt::method(&v_rate, "group", &[rt::k(K + 5 /* how */).clone()], &[])?;
                    rt::set_index(&v_item, rt::k(K + 5 /* how */), w40)?;
                    let w41 = v_said.clone();
                    rt::set_index(&v_item, rt::k(K + 9 /* said */), w41)?;
                    let w42 = v_turn.clone();
                    rt::set_index(&v_item, rt::k(K + 10 /* turn */), w42)?;
                    let w43 = v_held.clone();
                    rt::set_index(&v_memory, rt::k(K + 0 /* rates */), w43)?;
                    else35 = false;
                    break 'l35;
                }
            }
            if else35 {
                let _ = self::_keep_a_rate(&[v_memory.clone(), v_what.clone(), rt::method(&v_rate, "group", &[rt::k(K + 5 /* how */).clone()], &[])?, v_said.clone(), V::Bool(true)])?;
            }
            continue 'l27;
        }
        let _ = self::_keep_a_rate(&[v_memory.clone(), v_what.clone(), rt::method(&v_rate, "group", &[rt::k(K + 5 /* how */).clone()], &[])?, v_said.clone(), V::Bool(true)])?;
    }
    Ok(V::None)
}
static SIG_keep: rt::Sig = rt::Sig { name: "keep", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Is this line only the ask for one of the rates kept here?
pub fn is_a_rate_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    return Ok(V::Bool(rt::truthy(&self::answer(&[v_text.clone(), v_memory.clone()])?)));
}
static SIG_is_a_rate_ask: rt::Sig = rt::Sig { name: "is_a_rate_ask", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The rate of their own doing a late ask names, said back in their own words.
pub fn answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_held = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_named = V::Undef;
    let mut v_item = V::Undef;
    let mut v_held_item = V::Undef;
    let mut v_words = V::Undef;
    let mut v_lean_back = V::Undef;
    let mut v_what = V::Undef;
    let mut v_how = V::Undef;
    let mut v_said = V::Undef;
    if (!rt::isa(&v_text, &[B::str]) || !rt::isa(&v_memory, &[B::dict])) {
        return Ok(V::None);
    }
    v_held = V::list({ let mut l44: Vec<V> = Vec::new();
    for x45 in rt::iter(&self::_the_rates(&[v_memory.clone()])?)? {
    let v_item = x45;
    if !(rt::isa(&v_item, &[B::dict]) && rt::truthy(&rt::get(&v_item, rt::k(K + 5 /* how */))?)) { continue; }
    l44.push(v_item.clone());
    }
l44 });
    if !rt::truthy(&v_held) {
        return Ok(V::None);
    }
    v_asked = rt::method(&rt::g(n::G_RATES_ASK), "match", &[rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&v_text)?], &[])?], &[])?;
    if !rt::truthy(&v_asked) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_RATES_ADVICE), "search", &[rt::method(&v_asked, "group", &[V::Int(0)], &[])?], &[])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&v_asked, "group", &[rt::k(K + 21 /* c */).clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_COUNTS_A_PERIOD), "search", &[rt::method(&v_asked, "group", &[rt::k(K + 21 /* c */).clone()], &[])?], &[])?)) {
        return Ok(V::None);
    }
    v_rest = rt::lower(&{ let o48 = rt::method(&v_asked, "group", &[rt::k(K + 18 /* rest */).clone()], &[])?; if rt::truthy(&o48) { o48 } else { { let o47 = rt::method(&v_asked, "group", &[rt::k(K + 23 /* rest3 */).clone()], &[])?; if rt::truthy(&o47) { o47 } else { { let o46 = rt::method(&v_asked, "group", &[rt::k(K + 22 /* rest2 */).clone()], &[])?; if rt::truthy(&o46) { o46 } else { rt::k(K + 6 /*  */).clone() } } } } } })?;
    v_named = V::set({ let mut t49 = rt::Set::default();
    for x50 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 4 /* [a-z']+ */).clone(), v_rest.clone()], &[])?)? {
    let v_word = x50;
    if !(!rt::contains(&rt::g(n::G_RATES_ASK_FILLER), &v_word)? && !rt::contains(&rt::g(n::G_RATES_PRONOUN), &v_word)? && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))?) { continue; }
    let y49 = v_word.clone();
    rt::set_put(&mut t49, y49)?;
    }
t49 });
    v_item = V::None;
    if rt::truthy(&v_named) {
        'l52: for x51 in rt::iter(&rt::b(B::reversed, &[v_held.clone()], &[])?)? {
            v_held_item = x51;
            v_words = V::set({ let mut t53 = rt::Set::default();
            for x54 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 4 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o55 = rt::get(&v_held_item, rt::k(K + 8 /* what */))?; if rt::truthy(&o55) { o55 } else { rt::k(K + 6 /*  */).clone() } }))?], &[])?)? {
            let v_word = x54;
            if !!rt::contains(&rt::g(n::G_RATES_PRONOUN), &v_word)? { continue; }
            let y53 = v_word.clone();
            rt::set_put(&mut t53, y53)?;
            }
t53 });
            if rt::meets(&v_named, &v_words)? {
                v_item = v_held_item.clone();
                break 'l52;
            }
        }
        if rt::is_none(&v_item) {
            return Ok(V::None);
        }
    } else {
        v_lean_back = rt::b(B::re_search, &[rt::k(K + 24 /* \\b(?:that|it|this|again|remind|said|say|told|tell)\\b */).clone(), rt::lower(&rt::method(&v_asked, "group", &[V::Int(0)], &[])?)?], &[])?;
        if (!rt::truthy(&v_lean_back) && !rt::truthy(&rt::method(&v_asked, "group", &[rt::k(K + 25 /* b */).clone()], &[])?) && !rt::truthy(&rt::method(&v_asked, "group", &[rt::k(K + 21 /* c */).clone()], &[])?)) {
            return Ok(V::None);
        }
        v_item = rt::index(&v_held, &V::Int(-1))?;
    }
    v_what = rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::str(&{ let o56 = rt::get(&v_item, rt::k(K + 8 /* what */))?; if rt::truthy(&o56) { o56 } else { rt::k(K + 6 /*  */).clone() } }))?], &[])?;
    v_how = rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::str(&{ let o57 = rt::get(&v_item, rt::k(K + 5 /* how */))?; if rt::truthy(&o57) { o57 } else { rt::k(K + 6 /*  */).clone() } }))?], &[])?;
    if (!rt::truthy(&v_what) || !rt::truthy(&v_how)) {
        return Ok(V::None);
    }
    v_what = rt::b(B::re_sub, &[rt::k(K + 26 /* \\bmy\\b */).clone(), rt::k(K + 27 /* your */).clone(), v_what.clone()], &[])?;
    v_what = rt::b(B::re_sub, &[rt::k(K + 28 /* \\bour\\b */).clone(), rt::k(K + 27 /* your */).clone(), v_what.clone()], &[])?;
    if rt::is(&rt::get(&v_item, rt::k(K + 11 /* own */))?, &V::Bool(false)) {
        return Ok(rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 29 /* You said  */), &v_what)?, rt::k(K + 2 /*   */))?, &v_how)?, rt::k(K + 30 /* . */))?);
    }
    if rt::eq(&crate::compose::pick(&[V::list(vec![V::Int(0), V::Int(1)]), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, &V::Int(0)) {
        v_said = rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 31 /* You  */), &v_what)?, rt::k(K + 2 /*   */))?, &v_how)?, rt::k(K + 30 /* . */))?;
    } else {
        v_said = rt::add(&rt::add(&rt::add(&rt::add(&rt::method(&rt::slice(&v_how, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_how, &V::Int(1), &V::None, &V::None)?)?, rt::k(K + 32 /*  — you  */))?, &v_what)?, rt::k(K + 30 /* . */))?;
    }
    return Ok(v_said.clone());
}
static SIG_answer: rt::Sig = rt::Sig { name: "answer", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_RATES_TEXT, rt::k(K + 33).clone());
    rt::gset(n::G_RATES_END, rt::k(K + 34 /* (?![a-z]) */).clone());
    rt::gset(n::G_RATES_SAID, rt::pattern(&rt::add(&rt::add(&rt::add(rt::k(K + 35 /* \\b(?P<how> */), &rt::g_checked(n::G_RATES_TEXT, "RATES_TEXT")?)?, rt::k(K + 36 /* ) */))?, &rt::g_checked(n::G_RATES_END, "RATES_END")?)?, &V::Int(2))?);
    rt::gset(n::G_RATES_SUBJECT, rt::pattern(rt::k(K + 37), &V::Int(2))?);
    rt::gset(n::G_RATES_FIX_LEAD, rt::b(B::frozenset, &[rt::k(K + 38).clone()], &[])?);
    rt::gset(n::G_RATES_IGNORE, rt::b(B::frozenset, &[rt::split(rt::k(K + 39))?], &[])?);
    rt::gset(n::G_RATES_ASK_LEAD, rt::b(B::frozenset, &[rt::split(rt::k(K + 40))?], &[])?);
    rt::gset(n::G_RATES_LEAD, rt::pattern(rt::k(K + 41 /* ^(?:and|so|but|also|oh|well|then|just|now|ok|okay|plus)\\s+ */), &V::Int(2))?);
    rt::gset(n::G_RATES_CORRECTION_LEAD, rt::k(K + 42).clone());
    rt::gset(n::G_RATES_CORRECTION_TAIL, rt::k(K + 43).clone());
    rt::gset(n::G_A_BARE_COUNT, rt::pattern(&rt::add(&rt::add(&rt::add(rt::k(K + 44 /* ^\\s* */), &rt::g_checked(n::G_RATES_CORRECTION_LEAD, "RATES_CORRECTION_LEAD")?)?, rt::k(K + 45))?, &rt::g_checked(n::G_RATES_CORRECTION_TAIL, "RATES_CORRECTION_TAIL")?)?, &V::Int(2))?);
    rt::gset(n::G_A_BARE_RATE, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 44 /* ^\\s* */), &rt::g_checked(n::G_RATES_CORRECTION_LEAD, "RATES_CORRECTION_LEAD")?)?, rt::k(K + 46 /* \\b[,\\s:]*(?P<how> */))?, &rt::g_checked(n::G_RATES_TEXT, "RATES_TEXT")?)?, rt::k(K + 36 /* ) */))?, &rt::g_checked(n::G_RATES_CORRECTION_TAIL, "RATES_CORRECTION_TAIL")?)?, &V::Int(2))?);
    rt::gset(n::G_A_COUNT_AND_PERIOD, rt::pattern(rt::k(K + 47), &V::Int(2))?);
    rt::gset(n::G__the_rates, rt::def(&SIG__the_rates, vec![], self::_the_rates));
    rt::gset(n::G_RATES_FILLER_LEAD, rt::b(B::frozenset, &[rt::split(rt::k(K + 48))?], &[])?);
    rt::gset(n::G__keep_a_rate_of_a_doing, rt::def(&SIG__keep_a_rate_of_a_doing, vec![], self::_keep_a_rate_of_a_doing));
    rt::gset(n::G__keep_a_rate, rt::def(&SIG__keep_a_rate, vec![V::Undef, V::Undef, V::Undef, V::Undef, V::Bool(true)], self::_keep_a_rate));
    rt::gset(n::G__the_newest_recent_rate, rt::def(&SIG__the_newest_recent_rate, vec![V::Undef, V::Int(2)], self::_the_newest_recent_rate));
    rt::gset(n::G__the_rate_put_right, rt::def(&SIG__the_rate_put_right, vec![], self::_the_rate_put_right));
    rt::gset(n::G_keep, rt::def(&SIG_keep, vec![], self::keep));
    rt::gset(n::G_RATES_ADVICE, rt::pattern(rt::k(K + 49), &V::Int(2))?);
    rt::gset(n::G_RATES_ASK, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 50), &rt::g_checked(n::G_RATES_TEXT, "RATES_TEXT")?)?, rt::k(K + 36 /* ) */))?, &rt::g_checked(n::G_RATES_END, "RATES_END")?)?, rt::k(K + 51))?, &V::Int(2))?);
    rt::gset(n::G_COUNTS_A_PERIOD, rt::pattern(rt::k(K + 52), &V::Int(2))?);
    rt::gset(n::G_RATES_PRONOUN, rt::b(B::frozenset, &[rt::split(rt::k(K + 53))?], &[])?);
    rt::gset(n::G_RATES_ASK_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 54))?], &[])?);
    rt::gset(n::G_is_a_rate_ask, rt::def(&SIG_is_a_rate_ask, vec![], self::is_a_rate_ask));
    rt::gset(n::G_answer, rt::def(&SIG_answer, vec![], self::answer));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
