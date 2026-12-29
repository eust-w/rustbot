//! Generated from `bot/memory/opening.py` by tools/py2rs.py.
//!
//! The first line of a chat is answered, not filed.
//!
//! `bot/memory/ack.py` says the fact back, which is the right thing on turn five: the person has
//! just added a detail to something the chat is already about, and "Noted: your daughter's 6 next
//! month" reads as the bot keeping it. As the *first* thing anybody says it is a filing cabinet -
//! nothing comes back about the six-year-old, the revision or the week. The person typed a line
//! expecting a reply, and a receipt of their own sentence is not one.
//!
//! So on an opener the plain receipt frames are swapped for the one question a friend asks about
//! that fact. Which question follows the fact, not the words, and there are three shapes:
//!
//! * a day coming for somebody - an age, a birthday, a start date: what the day will be like;
//! * something they are doing at a time - revising tonight, exams in May: how it is going;
//! * a standing state - six days a week, living with parents: how it is working out.
//!
//! The subject's pronoun comes from the person the fact is about, so a line about their daughter
//! asks "how is she" and a line about themselves asks "how are you". The pools are read through
//! bot.compose.pick, so two openers of the same shape do not get the same sentence.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 344;
const K: u32 = 59881;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 27315;
    pub const G_pick: u32 = 27316;
    pub const G_A_DAY_FOR_SOMEONE: u32 = 27317;
    pub const G_A_TIME: u32 = 27318;
    pub const G_A_STANDING_STATE: u32 = 27319;
    pub const G_A_TASTE: u32 = 27320;
    pub const G_A_TASTE_OF_A_PERSON: u32 = 27321;
    pub const G_A_CRUSH: u32 = 27322;
    pub const G_A_PERSON_AS_OBJECT: u32 = 27323;
    pub const G_A_START: u32 = 27324;
    pub const G_SHE: u32 = 27325;
    pub const G_HE: u32 = 27326;
    pub const G_THEY: u32 = 27327;
    pub const G_A_DAY_TAILS: u32 = 27328;
    pub const G_A_LIKED_TAILS: u32 = 27329;
    pub const G_A_DOING_TAILS: u32 = 27330;
    pub const G_A_STATE_TAILS: u32 = 27331;
    pub const G_A_PAST: u32 = 27332;
    pub const G_MONEY: u32 = 27333;
    pub const G_A_MEASURE: u32 = 27334;
    pub const G_A_MONTHS: u32 = 27335;
    pub const G_NOT_AN_OCCASION: u32 = 27336;
    pub const G_A_CORRECTION: u32 = 27337;
    pub const G__the_day_is_the_point: u32 = 27338;
    pub const G__names_my: u32 = 27339;
    pub const G__who: u32 = 27340;
    pub const G__said_before: u32 = 27341;
    pub const G_the_opening: u32 = 27342;
}


/// Whether the age is what the line is about rather than background: "my daughter is 14 and
/// sleeping till noon" is a complaint with an age in it, not a birthday, and "i'm 34 and my wife
/// is 32" has two days in it, so "it" would stand for neither of them.
pub fn _the_day_is_the_point(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_match = a[1].clone();
    if rt::gt(&V::int(rt::len(&rt::method(&rt::g(n::G_A_DAY_FOR_SOMEONE), "findall", &[v_clean.clone()], &[])?)?), &V::Int(1))? {
        return Ok(V::Bool(false));
    }
    if rt::gt(&V::int(rt::len(&rt::b(B::re_findall, &[rt::k(K + 0 /* \\b\\d{1,3}\\b */).clone(), v_clean.clone()], &[])?)?), &V::Int(1))? {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&rt::b(B::re_search, &[rt::k(K + 1 /* \\b(?:and|but|n)\\b */).clone(), rt::slice(&v_clean, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?, V::Int(2)], &[])?)));
}
static SIG__the_day_is_the_point: rt::Sig = rt::Sig { name: "_the_day_is_the_point", params: &["clean", "match"], positional: 2, vararg: false, kwarg: false };

/// Whether the line names that relation of theirs, however it is typed: "my daughter",
/// "my daughters", "my daughter's 6", "my daughters' party".
pub fn _names_my(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_lower = a[0].clone();
    let mut v_word = a[1].clone();
    return Ok(V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 2 /* \\bmy (?:\\w+ )? */), &v_word)?, rt::k(K + 3 /* (?:s|'s|s')?\\b */))?, v_lower.clone()], &[])?)));
}
static SIG__names_my: rt::Sig = rt::Sig { name: "_names_my", params: &["lower", "word"], positional: 2, vararg: false, kwarg: false };

/// "you" for a fact about the speaker, and the third person for one about somebody named.
pub fn _who(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_lower = V::Undef;
    let mut v_starts = V::Undef;
    let mut v_who = V::Undef;
    let mut v_word = V::Undef;
    v_lower = rt::lower(&v_clean)?;
    v_lower = rt::b(B::re_sub, &[rt::k(K + 4).clone(), rt::k(K + 5 /*  */).clone(), v_lower.clone()], &[])?;
    v_starts = rt::b(B::re_match, &[rt::k(K + 6 /* ^\\s*(?:and |so |but |well )?(he|she|they|theyre|they're)\\b */).clone(), v_lower.clone()], &[])?;
    if rt::truthy(&v_starts) {
        v_who = rt::method(&v_starts, "group", &[V::Int(1)], &[])?;
        v_who = if rt::truthy(&rt::method(&v_who, "startswith", &[rt::k(K + 7 /* they */).clone()], &[])?) { rt::k(K + 7 /* they */).clone() } else { v_who.clone() };
        return Ok(V::tuple(vec![v_who.clone(), if rt::eq_str(&v_who, "they") { rt::k(K + 8 /* are */).clone() } else { rt::k(K + 9 /* is */).clone() }]));
    }
    'l2: for x1 in rt::iter(&rt::g(n::G_THEY))? {
        v_word = x1;
        if rt::truthy(&self::_names_my(&[v_lower.clone(), v_word.clone()])?) {
            return Ok(rt::k(K + 10).clone());
        }
    }
    'l4: for x3 in rt::iter(&rt::g(n::G_SHE))? {
        v_word = x3;
        if rt::truthy(&self::_names_my(&[v_lower.clone(), v_word.clone()])?) {
            return Ok(rt::k(K + 11).clone());
        }
    }
    'l6: for x5 in rt::iter(&rt::g(n::G_HE))? {
        v_word = x5;
        if rt::truthy(&self::_names_my(&[v_lower.clone(), v_word.clone()])?) {
            return Ok(rt::k(K + 12).clone());
        }
    }
    return Ok(rt::k(K + 13).clone());
}
static SIG__who: rt::Sig = rt::Sig { name: "_who", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// Whether anything has been answered yet: the current line is already in the turns with no
/// reply beside it, so the test is for a turn the bot has answered.
pub fn _said_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turn = V::Undef;
    'l11: for x7 in rt::iter(&{ let o8 = rt::get(&{ let o10 = v_memory.clone(); if rt::truthy(&o10) { o10 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 14 /* turns */))?; if rt::truthy(&o8) { o8 } else { V::list(vec![]) } })? {
        v_turn = x7;
        if (rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::strip(&rt::str(&{ let o12 = rt::get(&v_turn, rt::k(K + 15 /* bot */))?; if rt::truthy(&o12) { o12 } else { rt::k(K + 5 /*  */).clone() } }))?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__said_before: rt::Sig = rt::Sig { name: "_said_before", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The question about the fact, where the plain receipt would be the whole reply.
///
/// Only the first line of a chat: once anything has been said the receipt is a detail landing on
/// a conversation, which is what bot/memory/ack.py's frames are for.
pub fn the_opening(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_clean = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_subj = V::Undef;
    let mut v_be = V::Undef;
    let mut v_has = V::Undef;
    let mut v_them = V::Undef;
    let mut v_taste = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_day = V::Undef;
    let mut v_said = V::Undef;
    if (!rt::truthy(&v_thing) || !rt::truthy(&v_clean)) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_said_before(&[v_memory.clone()])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_PAST), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_MEASURE), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_MONTHS), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_CORRECTION), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_MONEY), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_MONEY), "search", &[v_thing.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NOT_AN_OCCASION), "search", &[v_thing.clone()], &[])?)) {
        return Ok(V::None);
    }
    let w13 = self::_who(&[v_clean.clone()])?;
    let u13 = rt::unpack(&w13, 2)?;
    v_subj = u13[0].clone();
    v_be = u13[1].clone();
    v_has = if rt::contains(rt::k(K + 16), &v_subj)? { rt::k(K + 17 /* have */).clone() } else { rt::k(K + 18 /* has */).clone() };
    v_them = rt::method(&{ let mut d14 = rt::Dict::default();
rt::dict_put(&mut d14, rt::k(K + 19 /* you */).clone(), rt::k(K + 19 /* you */).clone())?;
rt::dict_put(&mut d14, rt::k(K + 20 /* she */).clone(), rt::k(K + 21 /* her */).clone())?;
rt::dict_put(&mut d14, rt::k(K + 22 /* he */).clone(), rt::k(K + 23 /* him */).clone())?;
rt::dict_put(&mut d14, rt::k(K + 7 /* they */).clone(), rt::k(K + 24 /* them */).clone())?;
V::dict(d14) }, "get", &[v_subj.clone(), rt::k(K + 19 /* you */).clone()], &[])?;
    v_taste = rt::method(&rt::g(n::G_A_TASTE), "match", &[v_clean.clone()], &[])?;
    if (rt::truthy(&v_taste) && (rt::truthy(&rt::method(&rt::g(n::G_A_TASTE_OF_A_PERSON), "search", &[v_thing.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_CRUSH), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_PERSON_AS_OBJECT), "search", &[rt::slice(&v_clean, &rt::method(&v_taste, "end", &[], &[])?, &V::None, &V::None)?], &[])?) || rt::contains(&rt::slice(&v_clean, &rt::method(&v_taste, "end", &[], &[])?, &V::None, &V::None)?, rt::k(K + 25 /*  but  */))?)) {
        v_taste = V::None;
    }
    if rt::truthy(&v_taste) {
        v_pool = rt::g(n::G_A_LIKED_TAILS);
    }
    v_day = if rt::truthy(&v_taste) { V::None } else { rt::method(&rt::g(n::G_A_DAY_FOR_SOMEONE), "search", &[v_clean.clone()], &[])? };
    if (rt::truthy(&v_day) && rt::truthy(&self::_the_day_is_the_point(&[v_clean.clone(), v_day.clone()])?) && !rt::truthy(&rt::method(&rt::g(n::G_NOT_AN_OCCASION), "search", &[v_thing.clone()], &[])?)) {
        v_pool = if rt::eq_str(&v_subj, "you") { V::tuple({ let mut l15: Vec<V> = Vec::new();
        for x16 in rt::iter(&rt::g(n::G_A_DAY_TAILS))? {
        let v_t = x16;
        if !!rt::contains(&v_t, rt::k(K + 26 /* asked for */))? { continue; }
        l15.push(v_t.clone());
        }
l15 }) } else { rt::g(n::G_A_DAY_TAILS) };
        if rt::eq_str(&v_subj, "you") {
            v_pool = V::tuple({ let mut l17: Vec<V> = Vec::new();
            for x18 in rt::iter(&v_pool)? {
            let v_tail = x18;
            l17.push(if rt::contains(&v_tail, rt::k(K + 27 /* would {subj} like to do */))? { rt::k(K + 28 /* {Thing} — anything you're marking it with? */).clone() } else { v_tail.clone() });
            }
l17 });
        }
    } else {
        if rt::truthy(&v_day) {
            return Ok(V::None);
        } else {
            if rt::truthy(&v_taste) {
            } else {
                if (rt::truthy(&rt::method(&rt::g(n::G_A_TIME), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_START), "search", &[v_clean.clone()], &[])?)) {
                    v_pool = rt::g(n::G_A_DOING_TAILS);
                } else {
                    if rt::truthy(&rt::method(&rt::g(n::G_A_STANDING_STATE), "search", &[v_clean.clone()], &[])?) {
                        v_pool = rt::g(n::G_A_STATE_TAILS);
                    } else {
                        return Ok(V::None);
                    }
                }
            }
        }
    }
    v_said = rt::method(&crate::compose::pick(&[rt::bound(&v_pool, "pool")?, v_memory.clone(), v_clean.clone()])?, "format", &[], &[("Thing", rt::add(&rt::method(&rt::slice(&v_thing, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_thing, &V::Int(1), &V::None, &V::None)?)?), ("subj", v_subj.clone()), ("be", v_be.clone()), ("has", v_has.clone()), ("them", v_them.clone())])?;
    return Ok(rt::method(rt::k(K + 29 /*   */), "join", &[rt::split(&v_said)?], &[])?);
}
static SIG_the_opening: rt::Sig = rt::Sig { name: "the_opening", params: &["thing", "clean", "memory"], positional: 3, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_A_DAY_FOR_SOMEONE, rt::pattern(rt::k(K + 30), &V::Int(2))?);
    rt::gset(n::G_A_TIME, rt::pattern(rt::k(K + 31), &V::Int(2))?);
    rt::gset(n::G_A_STANDING_STATE, rt::pattern(rt::k(K + 32), &V::Int(2))?);
    rt::gset(n::G_A_TASTE, rt::pattern(rt::k(K + 33), &V::Int(2))?);
    rt::gset(n::G_A_TASTE_OF_A_PERSON, rt::pattern(rt::k(K + 34 /* \\b(?:you|me|him|her|them|us)\\s*[.!]*\\s*$ */), &V::Int(2))?);
    rt::gset(n::G_A_CRUSH, rt::pattern(rt::k(K + 35), &V::Int(2))?);
    rt::gset(n::G_A_PERSON_AS_OBJECT, rt::pattern(rt::k(K + 36), &V::Int(2))?);
    rt::gset(n::G_A_START, rt::pattern(rt::k(K + 37), &V::Int(2))?);
    rt::gset(n::G_SHE, rt::k(K + 38).clone());
    rt::gset(n::G_HE, rt::k(K + 39).clone());
    rt::gset(n::G_THEY, rt::k(K + 40).clone());
    rt::gset(n::G_A_DAY_TAILS, rt::k(K + 41).clone());
    rt::gset(n::G_A_LIKED_TAILS, rt::k(K + 42).clone());
    rt::gset(n::G_A_DOING_TAILS, rt::k(K + 43).clone());
    rt::gset(n::G_A_STATE_TAILS, rt::k(K + 44).clone());
    rt::gset(n::G_A_PAST, rt::pattern(rt::k(K + 45), &V::Int(2))?);
    rt::gset(n::G_MONEY, rt::pattern(rt::k(K + 46), &V::Int(2))?);
    rt::gset(n::G_A_MEASURE, rt::pattern(rt::k(K + 47), &V::Int(2))?);
    rt::gset(n::G_A_MONTHS, rt::pattern(rt::k(K + 48 /* \\b\\d+ months?\\b|\\bmonths? old\\b */), &V::Int(2))?);
    rt::gset(n::G_NOT_AN_OCCASION, rt::pattern(rt::k(K + 49 /* \\b(?:age|date of birth|dob|birthday|rent|savings)\\b */), &V::Int(2))?);
    rt::gset(n::G_A_CORRECTION, rt::pattern(rt::k(K + 50), &V::Int(2))?);
    rt::gset(n::G__the_day_is_the_point, rt::def(&SIG__the_day_is_the_point, vec![], self::_the_day_is_the_point));
    rt::gset(n::G__names_my, rt::def(&SIG__names_my, vec![], self::_names_my));
    rt::gset(n::G__who, rt::def(&SIG__who, vec![], self::_who));
    rt::gset(n::G__said_before, rt::def(&SIG__said_before, vec![], self::_said_before));
    rt::gset(n::G_the_opening, rt::def(&SIG_the_opening, vec![], self::the_opening));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
