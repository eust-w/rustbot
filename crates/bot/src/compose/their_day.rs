//! Generated from `bot/compose/their_day.py` by tools/py2rs.py.
//!
//! A question about something of the person's own, when only they were there.
//!
//! "how was the trip", "how was the wedding", "how is work", "were the kids ok", "did the doctor
//! ring", "what did the vet say". Nothing in the modules can answer these, because the answer is
//! not in any record: the person was there and the bot was not. What happened on main is that they
//! reached the search hedge:
//!
//!     how was the wedding -> A quick search online will get you a solid answer
//!     did the doctor ring -> A pharmacist or your GP can answer that today
//!     were the kids ok    -> A quick search online will get you a solid answer
//!
//! Telling somebody to go and look up their own wedding is the worst line in the pool, and it is
//! the one a person gets for asking the thing they most want to talk about. The memory store
//! already answers the version of the same ask with a name in it ("how did the interview go" gets
//! "You tell me - how did the interview go?"), so the bot is doing the right thing in one branch
//! and the wrong thing in the other.
//!
//! What a friend does is the same thing without the name: say that it is theirs to tell, and ask
//! it back in their own words. No search engine, and no guess at how it went.
//!
//! The reading is deliberately a list of the things a person is present for - a trip, a shift, a
//! scan, the kids, the dog - rather than any noun after "how was". A fact nobody had to witness
//! ("how was the titanic built") belongs to the knowledge base, and how something was done ("how
//! was the car fixed", "how was the trip paid for") is a lookup; the trailing participle is what
//! tells those apart from "how did the car go". A machine or a record that another lane owns
//! ("has my parcel arrived yet", "is the car ok now", "how was the boiler") is left to that lane,
//! and the bot's own day ("how was your day", "hows your day going") is chat's to answer.
//!
//! A fact of theirs is the same family and reaches the same hedge. "whats my rent again", "is my
//! holiday next week", "does my mum like golf" and "and what size did i say" have no record in this
//! bot and no place to look them up: the answer is in the person's own head, their own calendar,
//! their own paperwork, or the head of somebody they know. Telling them to search the web for their
//! own rent is the worst line in the pool for the second time, so the reading here says the bot
//! cannot see it, names the thing that would have it - a statement, a confirmation email, the person
//! themselves - and asks the question that moves the talk on. It never guesses a figure, a date or a
//! taste (`own_fact_for`).

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 106;
const K: u32 = 8533;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 9655;
    pub const G_pick: u32 = 9656;
    pub const G__HOW: u32 = 9657;
    pub const G__THING: u32 = 9658;
    pub const G__AFTER: u32 = 9659;
    pub const G__TAIL: u32 = 9660;
    pub const G__PRONOUN: u32 = 9661;
    pub const G__PEOPLE: u32 = 9662;
    pub const G__STATE: u32 = 9663;
    pub const G__STATE_BARE: u32 = 9664;
    pub const G__NAMES: u32 = 9665;
    pub const G__HEARD_BACK: u32 = 9666;
    pub const G__SAID: u32 = 9667;
    pub const G__ABOUT_THE_BOT: u32 = 9668;
    pub const G_LINES: u32 = 9669;
    pub const G_CARE_LINES: u32 = 9670;
    pub const G__data: u32 = 9671;
    pub const G_WHO_TO_ASK: u32 = 9672;
    pub const G_pool_for: u32 = 9673;
    pub const G_reads: u32 = 9674;
    pub const G_OWN_FIGURE: u32 = 9675;
    pub const G_OWN_DATE: u32 = 9676;
    pub const G_OWN_POLICY: u32 = 9677;
    pub const G_OWN_FIGURE_LINES: u32 = 9678;
    pub const G_OWN_POLICY_LINES: u32 = 9679;
    pub const G_OWN_DATE_LINES: u32 = 9680;
    pub const G__A_LIFE_CHOICE: u32 = 9681;
    pub const G__OWN_TASTE: u32 = 9682;
    pub const G_OWN_LIFE_LINES: u32 = 9683;
    pub const G_OWN_TASTE_LINES: u32 = 9684;
    pub const G__ASKS_FOR_ADVICE: u32 = 9685;
    pub const G__ASKS: u32 = 9686;
    pub const G__MINE_AND_THING: u32 = 9687;
    pub const G__A_COMPOSITION: u32 = 9688;
    pub const G__AN_IDENTIFIER: u32 = 9689;
    pub const G__A_WHEN: u32 = 9690;
    pub const G__NOT_A_DIARY: u32 = 9691;
    pub const G__A_DEPOSIT: u32 = 9692;
    pub const G_own_fact: u32 = 9693;
    pub const G_own_fact_for: u32 = 9694;
}


/// The lines for a question about something of their own, or None.
///
/// `care` is the pool after a death or a diagnosis: "you tell me" is the right hand-back to a
/// wedding and a cold one to a scan that might not have gone well.
pub fn pool_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_care = a[1].clone();
    let mut v_ask = V::Undef;
    let mut v_said_back = V::Undef;
    v_ask = self::reads(&[v_text.clone(), V::None])?;
    if !rt::truthy(&v_ask) {
        let _ = rt::import_from(crate::understanding::ID, "understand")?;
        v_ask = self::reads(&[{ let o1 = rt::get(&crate::understanding::understand(&[v_text.clone(), V::None])?, rt::k(K + 1 /* plain */))?; if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } }, V::None])?;
    }
    if !rt::truthy(&v_ask) {
        return Ok(V::None);
    }
    v_said_back = rt::add(&rt::method(&rt::slice(&v_ask, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_ask, &V::Int(1), &V::None, &V::None)?)?;
    return Ok(V::tuple({ let mut l2: Vec<V> = Vec::new();
    for x3 in rt::iter(&if rt::truthy(&v_care) { rt::g(n::G_CARE_LINES) } else { rt::g(n::G_LINES) })? {
    let v_line = x3;
    l2.push(rt::method(&v_line, "format", &[], &[("ask", v_ask.clone()), ("Ask", v_said_back.clone())])?);
    }
l2 }));
}
static SIG_pool_for: rt::Sig = rt::Sig { name: "pool_for", params: &["text", "care"], positional: 2, vararg: false, kwarg: false };

/// The ask it is theirs to answer, in their own words, or None.
///
/// `repaired` is the understanding engine's spelling back of the same line. It is only read, never
/// echoed: "hows the weddng" is asked back as they typed it, and a line with a typo or a "lol" on
/// the end is the same question as the clean one.
pub fn reads(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_repaired = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_plain = V::Undef;
    let mut v_match = V::Undef;
    let mut v_ask = V::Undef;
    let mut v_how = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_pattern = V::Undef;
    v_text = rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::str(&{ let o4 = v_clean.clone(); if rt::truthy(&o4) { o4 } else { rt::k(K + 0 /*  */).clone() } }))?, "replace", &[rt::k(K + 3 /* ’ */).clone(), rt::k(K + 4 /* ' */).clone()], &[])?)?], &[])?;
    if (!rt::truthy(&v_text) || rt::gt(&V::int(rt::len(&rt::split(&v_text)?)?), &V::Int(14))?) {
        return Ok(V::None);
    }
    v_plain = rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::str(&{ let o5 = v_repaired.clone(); if rt::truthy(&o5) { o5 } else { rt::k(K + 0 /*  */).clone() } }))?, "replace", &[rt::k(K + 3 /* ’ */).clone(), rt::k(K + 4 /* ' */).clone()], &[])?)?], &[])?;
    v_match = rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::b(B::re_sub, &[rt::k(K + 5 /* \\bhow'd\\b|\\bhowd\\b */).clone(), rt::k(K + 6 /* how did */).clone(), rt::b(B::re_sub, &[rt::k(K + 7 /* \\bhow's\\b|\\bhows\\b */).clone(), rt::k(K + 8 /* how is */).clone(), { let o6 = v_plain.clone(); if rt::truthy(&o6) { o6 } else { v_text.clone() } }], &[])?], &[])?)?], &[])?;
    if (rt::truthy(&rt::method(&rt::g(n::G__ABOUT_THE_BOT), "match", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__ABOUT_THE_BOT), "match", &[v_plain.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__ABOUT_THE_BOT), "match", &[v_match.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_ask = rt::method(&rt::strip(&rt::b(B::re_sub, &[rt::k(K + 9 /* ^hows\\b */).clone(), rt::k(K + 10 /* how's */).clone(), rt::b(B::re_sub, &[rt::k(K + 11 /* ^howd\\b */).clone(), rt::k(K + 12 /* how'd */).clone(), v_text.clone()], &[])?], &[])?)?, "rstrip", &[rt::k(K + 13 /* ?.!  */).clone()], &[])?;
    v_how = rt::method(&rt::g(n::G__HOW), "match", &[v_match.clone()], &[])?;
    if rt::truthy(&v_how) {
        v_rest = rt::method(&v_how, "group", &[rt::k(K + 14 /* rest */).clone()], &[])?;
        v_thing = rt::method(&rt::g(n::G__THING), "match", &[v_rest.clone()], &[])?;
        if (rt::truthy(&v_thing) && rt::truthy(&rt::method(&rt::g(n::G__TAIL), "match", &[rt::slice(&v_rest, &rt::method(&v_thing, "end", &[], &[])?, &V::None, &V::None)?], &[])?)) {
            return Ok(v_ask.clone());
        }
    }
    'l8: for x7 in rt::iter(&V::tuple(vec![rt::g(n::G__STATE), rt::g(n::G__STATE_BARE), rt::g(n::G__SAID), rt::g(n::G__HEARD_BACK), rt::g(n::G__PRONOUN), rt::g(n::G__NAMES)]))? {
        v_pattern = x7;
        if rt::truthy(&rt::method(&v_pattern, "match", &[v_match.clone()], &[])?) {
            return Ok(v_ask.clone());
        }
    }
    return Ok(V::None);
}
static SIG_reads: rt::Sig = rt::Sig { name: "reads", params: &["clean", "repaired"], positional: 2, vararg: false, kwarg: false };

/// The bucket a question about a fact of theirs belongs in, or None.
///
/// `kind` is "figure", "date", "policy", "taste" or "life".
pub fn own_fact(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_order = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_words = V::Undef;
    v_line = rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::str(&{ let o9 = v_text.clone(); if rt::truthy(&o9) { o9 } else { rt::k(K + 0 /*  */).clone() } }))?, "replace", &[rt::k(K + 3 /* ’ */).clone(), rt::k(K + 4 /* ' */).clone()], &[])?)?], &[])?;
    if (!rt::truthy(&v_line) || rt::gt(&V::int(rt::len(&rt::split(&v_line)?)?), &V::Int(14))?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__ASKS_FOR_ADVICE), "match", &[v_line.clone()], &[])?) || !rt::truthy(&rt::method(&rt::g(n::G__ASKS), "match", &[rt::method(rt::k(K + 2 /*   */), "join", &[rt::slice(&rt::split(&v_line)?, &V::None, &V::Int(3), &V::None)?], &[])?], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_LIFE_CHOICE), "search", &[v_line.clone()], &[])?) {
        return Ok(rt::k(K + 15).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__OWN_TASTE), "search", &[v_line.clone()], &[])?) {
        return Ok(rt::k(K + 16).clone());
    }
    v_mine = rt::method(&rt::g(n::G__MINE_AND_THING), "search", &[v_line.clone()], &[])?;
    if !rt::truthy(&v_mine) {
        return Ok(V::None);
    }
    v_thing = rt::method(&v_mine, "group", &[rt::k(K + 17 /* thing */).clone()], &[])?;
    if rt::truthy(&rt::method(&rt::g(n::G__NOT_A_DIARY), "search", &[v_line.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_DEPOSIT), "search", &[v_line.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__AN_IDENTIFIER), "search", &[v_line.clone()], &[])?) {
        return Ok(V::None);
    }
    v_order = V::tuple(vec![V::tuple(vec![rt::k(K + 18 /* policy */).clone(), rt::g(n::G_OWN_POLICY)]), V::tuple(vec![rt::k(K + 19 /* figure */).clone(), rt::g(n::G_OWN_FIGURE)]), V::tuple(vec![rt::k(K + 20 /* date */).clone(), rt::g(n::G_OWN_DATE)])]);
    if rt::truthy(&rt::method(&rt::g(n::G__A_WHEN), "search", &[v_line.clone()], &[])?) {
        v_order = V::tuple(vec![V::tuple(vec![rt::k(K + 20 /* date */).clone(), rt::g(n::G_OWN_DATE)]), V::tuple(vec![rt::k(K + 18 /* policy */).clone(), rt::g(n::G_OWN_POLICY)]), V::tuple(vec![rt::k(K + 19 /* figure */).clone(), rt::g(n::G_OWN_FIGURE)])]);
    }
    'l11: for x10 in rt::iter(&v_order)? {
        let w12 = x10;
        let u12 = rt::unpack(&w12, 2)?;
        v_kind = u12[0].clone();
        v_words = u12[1].clone();
        if !{ let mut r13 = false;
        'g13: for x14 in rt::iter(&v_words)? {
        let v_word = x14;
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 21 /* (?<![a-z]) */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 22 /* (?![a-z]) */))?, v_thing.clone()], &[])?) { r13 = true; break 'g13; }
        }
r13 } {
            continue 'l11;
        }
        if (rt::eq_str(&v_kind, "figure") && rt::truthy(&rt::method(&rt::g(n::G__A_COMPOSITION), "search", &[v_line.clone()], &[])?)) {
            return Ok(V::None);
        }
        return Ok(V::tuple(vec![v_kind.clone(), rt::k(K + 0 /*  */).clone()]));
    }
    return Ok(V::None);
}
static SIG_own_fact: rt::Sig = rt::Sig { name: "own_fact", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The reply for a question about a fact of theirs, or None.
///
/// Read from the line as typed; a spelling the understanding engine repairs is not needed here,
/// because the nouns that decide the bucket are short and common. Only a hedge is replaced, so a
/// line with an answer of its own never reaches this.
pub fn own_fact_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_read = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_pool = V::Undef;
    v_read = self::own_fact(&[v_text.clone(), V::None])?;
    if !rt::truthy(&v_read) {
        return Ok(V::None);
    }
    v_kind = rt::index(&v_read, &V::Int(0))?;
    v_pool = rt::index(&{ let mut d15 = rt::Dict::default();
rt::dict_put(&mut d15, rt::k(K + 19 /* figure */).clone(), rt::g(n::G_OWN_FIGURE_LINES))?;
rt::dict_put(&mut d15, rt::k(K + 20 /* date */).clone(), rt::g(n::G_OWN_DATE_LINES))?;
rt::dict_put(&mut d15, rt::k(K + 18 /* policy */).clone(), rt::g(n::G_OWN_POLICY_LINES))?;
rt::dict_put(&mut d15, rt::k(K + 23 /* taste */).clone(), rt::g(n::G_OWN_TASTE_LINES))?;
rt::dict_put(&mut d15, rt::k(K + 24 /* life */).clone(), rt::g(n::G_OWN_LIFE_LINES))?;
V::dict(d15) }, &v_kind)?;
    return Ok(crate::compose::pick(&[v_pool.clone(), { let o17 = v_memory.clone(); if rt::truthy(&o17) { o17 } else { V::dict(rt::Dict::default()) } }, rt::lower(&rt::str(&{ let o18 = v_text.clone(); if rt::truthy(&o18) { o18 } else { rt::k(K + 0 /*  */).clone() } }))?])?);
}
static SIG_own_fact_for: rt::Sig = rt::Sig { name: "own_fact_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G__HOW, rt::pattern(rt::k(K + 25), &V::Int(2))?);
    rt::gset(n::G__THING, rt::pattern(rt::k(K + 26), &V::Int(2))?);
    rt::gset(n::G__AFTER, rt::k(K + 27).clone());
    rt::gset(n::G__TAIL, rt::pattern(rt::k(K + 28), &V::Int(2))?);
    rt::gset(n::G__PRONOUN, rt::pattern(rt::k(K + 29), &V::Int(2))?);
    rt::gset(n::G__PEOPLE, rt::k(K + 30).clone());
    rt::gset(n::G__STATE, rt::pattern(&rt::add(&rt::add(&rt::add(rt::k(K + 31), &rt::g_checked(n::G__PEOPLE, "_PEOPLE")?)?, rt::k(K + 32))?, &rt::g_checked(n::G__AFTER, "_AFTER")?)?, &V::Int(2))?);
    rt::gset(n::G__STATE_BARE, rt::pattern(&rt::add(rt::k(K + 33), &rt::g_checked(n::G__AFTER, "_AFTER")?)?, &V::Int(2))?);
    rt::gset(n::G__NAMES, rt::pattern(rt::k(K + 34), &V::Int(2))?);
    rt::gset(n::G__HEARD_BACK, rt::pattern(rt::k(K + 35), &V::Int(2))?);
    rt::gset(n::G__SAID, rt::pattern(&rt::add(&rt::add(rt::k(K + 36), &rt::g_checked(n::G__PEOPLE, "_PEOPLE")?)?, rt::k(K + 37))?, &V::Int(2))?);
    rt::gset(n::G__ABOUT_THE_BOT, rt::pattern(rt::k(K + 38), &V::Int(2))?);
    rt::gset(n::G_LINES, rt::k(K + 39).clone());
    rt::gset(n::G_CARE_LINES, rt::k(K + 40).clone());
    rt::gset(n::G__data, rt::import_from(crate::compose::ID, "fallback_data")?);
    rt::gset(n::G_WHO_TO_ASK, rt::b(B::tuple, &[rt::b(B::sorted, &[rt::bit_or(&V::set({ let mut t19 = rt::Set::default();
    for x20 in rt::iter(&rt::g_checked(crate::compose::fallback_data::n::G_WHO_TO_ASK, "WHO_TO_ASK")?)? {
    let u21 = rt::unpack(&x20, 2)?;
    let v__words = u21[0].clone();
    let v_who = u21[1].clone();
    let y19 = v_who.clone();
    rt::set_put(&mut t19, y19)?;
    }
t19 }), &V::set({ let mut t22 = rt::Set::default();
    for x23 in rt::iter(&rt::method(&rt::namespace(crate::compose::fallback_data::ID)?, "items", &[], &[])?)? {
    let u24 = rt::unpack(&x23, 2)?;
    let v_name = u24[0].clone();
    let v_value = u24[1].clone();
    if !(rt::truthy(&rt::method(&v_name, "endswith", &[rt::k(K + 41 /* _WHO */).clone()], &[])?) && rt::isa(&v_value, &[B::str])) { continue; }
    let y22 = v_value.clone();
    rt::set_put(&mut t22, y22)?;
    }
t22 }))?], &[])?], &[])?);
    rt::gset(n::G_pool_for, rt::def(&SIG_pool_for, vec![V::Undef, V::Bool(false)], self::pool_for));
    rt::gset(n::G_reads, rt::def(&SIG_reads, vec![V::Undef, V::None], self::reads));
    rt::gset(n::G_OWN_FIGURE, rt::k(K + 42).clone());
    rt::gset(n::G_OWN_DATE, rt::k(K + 43).clone());
    rt::gset(n::G_OWN_POLICY, rt::k(K + 44).clone());
    rt::gset(n::G_OWN_FIGURE_LINES, rt::k(K + 45).clone());
    rt::gset(n::G_OWN_POLICY_LINES, rt::k(K + 46).clone());
    rt::gset(n::G_OWN_DATE_LINES, rt::k(K + 47).clone());
    rt::gset(n::G__A_LIFE_CHOICE, rt::pattern(rt::k(K + 48), &V::Int(0))?);
    rt::gset(n::G__OWN_TASTE, rt::pattern(rt::k(K + 49), &V::Int(0))?);
    rt::gset(n::G_OWN_LIFE_LINES, rt::k(K + 50).clone());
    rt::gset(n::G_OWN_TASTE_LINES, rt::k(K + 51).clone());
    rt::gset(n::G__ASKS_FOR_ADVICE, rt::pattern(rt::k(K + 52), &V::Int(0))?);
    rt::gset(n::G__ASKS, rt::pattern(rt::k(K + 53), &V::Int(2))?);
    rt::gset(n::G__MINE_AND_THING, rt::pattern(rt::k(K + 54 /* \\b(?:my|our)\\s+(?P<thing>[a-z][a-z' ]{0,40}) */), &V::Int(0))?);
    rt::gset(n::G__A_COMPOSITION, rt::pattern(rt::k(K + 55), &V::Int(0))?);
    rt::gset(n::G__AN_IDENTIFIER, rt::pattern(rt::k(K + 56), &V::Int(0))?);
    rt::gset(n::G__A_WHEN, rt::pattern(rt::k(K + 57), &V::Int(0))?);
    rt::gset(n::G__NOT_A_DIARY, rt::pattern(rt::k(K + 58 /* \\b(?:due|baby|pregnan\\w*|midwife|scan|test results|biopsy)\\b */), &V::Int(0))?);
    rt::gset(n::G__A_DEPOSIT, rt::pattern(rt::k(K + 59 /* \\bdeposits?\\b */), &V::Int(0))?);
    rt::gset(n::G_own_fact, rt::def(&SIG_own_fact, vec![V::Undef, V::None], self::own_fact));
    rt::gset(n::G_own_fact_for, rt::def(&SIG_own_fact_for, vec![V::Undef, V::None], self::own_fact_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
