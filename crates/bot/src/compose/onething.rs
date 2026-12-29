//! Generated from `bot/compose/onething.py` by tools/py2rs.py.
//!
//! Nothing in the store knows the line: say the one thing that is true about what it names.
//!
//! A plain account of something with nothing on the end of it - "the tap has been running all
//! morning", "i think theyre underpaying me", "my shift starts at half 5 in the morning", "my
//! vision is gone when i stand up" - is not a question, so no pool answers it, and it reached the
//! intake form: "Got it. Is there anything you'd like a hand with?". That reply offers help with a
//! task nobody mentioned and could have come before any message at all.
//!
//! What a friend does with a line like that is say the one thing they know about it: that water
//! where it should not be is a today job and the stopcock comes first, that a short payslip is
//! usually one of three things, that a half-five start is decided the night before. So the family
//! of thing the line names decides the reply - water in the house, pay, an early shift, a body, a
//! child under a year, a visit that is booked - and each pool says the part that is true whatever
//! the details are, with no number of theirs invented and no promise about how it ends.
//!
//! Only ever a reply where nothing answered. The caller runs this last, before the intake form,
//! so a pool with something of its own has already had its turn.
//!
//! There is no general body family here on purpose. "my dad is having chest pain" and "my head is
//! bleeding badly" are statements about a body too, and no line this pool could write is right for
//! them; the health and urgent pools read those, and a wrong reply there is worse than the intake
//! form. The one body shape here is standing up and the vision going, where the usual cause is
//! ordinary and the safe advice is the same for everybody.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 64;
const K: u32 = 6131;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 7812;
    pub const G_A_QUESTION_OPENER: u32 = 7813;
    pub const G_A_QUESTION_ANYWHERE: u32 = 7814;
    pub const G_WATER_THINGS: u32 = 7815;
    pub const G_A_WATER_TROUBLE: u32 = 7816;
    pub const G_A_PAY_OWN: u32 = 7817;
    pub const G_A_PAY_SOMEBODY_ELSE: u32 = 7818;
    pub const G_A_SHORT_PAY: u32 = 7819;
    pub const G_A_SHIFT: u32 = 7820;
    pub const G_AN_EARLY_HOUR: u32 = 7821;
    pub const G_POSTURAL: u32 = 7822;
    pub const G_A_STANDING: u32 = 7823;
    pub const G_A_BABY: u32 = 7824;
    pub const G_AN_AGE_UNDER_A_YEAR: u32 = 7825;
    pub const G_WATER_IN_THE_HOUSE: u32 = 7826;
    pub const G_SHORT_PAY: u32 = 7827;
    pub const G_EARLY_START: u32 = 7828;
    pub const G_A_STANDING_UP: u32 = 7829;
    pub const G_UNDER_A_YEAR: u32 = 7830;
    pub const G_A_FEED: u32 = 7831;
    pub const G_A_FEED_FIGHT: u32 = 7832;
    pub const G_A_FEED_FIGHT_REPLY: u32 = 7833;
    pub const G_VISITORS: u32 = 7834;
    pub const G_A_COMING_VISIT: u32 = 7835;
    pub const G_A_VISIT_DAY: u32 = 7836;
    pub const G_A_CARE_VISITOR: u32 = 7837;
    pub const G_A_TRADE_VISITOR: u32 = 7838;
    pub const G_A_VISIT_CARE: u32 = 7839;
    pub const G_A_VISIT_TRADE: u32 = 7840;
    pub const G_A_VISIT_PLACE: u32 = 7841;
    pub const G_A_PAST_VISIT: u32 = 7842;
    pub const G_A_PERSON_IN_THE_VISIT: u32 = 7843;
    pub const G_A_COMING_THAT_IS_NOT_A_VISIT: u32 = 7844;
    pub const G__a_visit: u32 = 7845;
    pub const G__the_visit_family: u32 = 7846;
    pub const G__has: u32 = 7847;
    pub const G_A_MEDS: u32 = 7848;
    pub const G_A_MEDS_CHANGE: u32 = 7849;
    pub const G_A_MEDS_MINE: u32 = 7850;
    pub const G_A_MEDS_SYMPTOM: u32 = 7851;
    pub const G_A_MEDS_CHANGE_REPLY: u32 = 7852;
    pub const G_A_SUBJECT_FAMILY: u32 = 7853;
    pub const G_A_SUBJECT_FILLER: u32 = 7854;
    pub const G_A_SUBJECT_BESIDE: u32 = 7855;
    pub const G__a_subject_alone: u32 = 7856;
    pub const G__a_statement: u32 = 7857;
    pub const G_pool: u32 = 7858;
}


/// True when the line says somebody is turning up on a day.
pub fn _a_visit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    if !rt::truthy(&self::_has(&[v_text.clone(), rt::g(n::G_VISITORS)])?) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&self::_has(&[v_text.clone(), rt::g(n::G_A_PERSON_IN_THE_VISIT)])?) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_A_VISIT_DAY), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_PAST_VISIT), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_COMING_THAT_IS_NOT_A_VISIT), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_COMING_VISIT), "search", &[v_text.clone()], &[])?)));
}
static SIG__a_visit: rt::Sig = rt::Sig { name: "_a_visit", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The pool for who is coming: a person's care, a thing in the house, or the place itself.
pub fn _the_visit_family(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    if rt::truthy(&self::_has(&[v_text.clone(), rt::g(n::G_A_CARE_VISITOR)])?) {
        return Ok(rt::g(n::G_A_VISIT_CARE));
    }
    if rt::truthy(&self::_has(&[v_text.clone(), rt::g(n::G_A_TRADE_VISITOR)])?) {
        return Ok(rt::g(n::G_A_VISIT_TRADE));
    }
    return Ok(rt::g(n::G_A_VISIT_PLACE));
}
static SIG__the_visit_family: rt::Sig = rt::Sig { name: "_the_visit_family", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn _has(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = a[1].clone();
    return Ok(V::Bool(rt::meets(&rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), v_text.clone()], &[])?], &[])?, &rt::b(B::set, &[v_words.clone()], &[])?)?));
}
static SIG__has: rt::Sig = rt::Sig { name: "_has", params: &["text", "words"], positional: 2, vararg: false, kwarg: false };

/// The family for a line that is nothing but the name of a subject, else None.
///
/// Every family word is stripped out of the line first, so "ikea wardrobe" and "tax return"
/// are two subjects and not a subject with a word left over. What is left has to be filler
/// ("my cv", "help with the boiler service") or the line names a verb or a number and belongs
/// to the readings above.
pub fn _a_subject_alone(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_stripped = V::Undef;
    let mut v_family = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_lines = V::Undef;
    v_stripped = v_text.clone();
    v_family = V::None;
    'l2: for x1 in rt::iter(&rt::g(n::G_A_SUBJECT_FAMILY))? {
        let w3 = x1;
        let u3 = rt::unpack(&w3, 2)?;
        v_pattern = u3[0].clone();
        v_lines = u3[1].clone();
        if !rt::truthy(&rt::method(&v_pattern, "search", &[v_stripped.clone()], &[])?) {
            continue 'l2;
        }
        v_family = { let o4 = v_family.clone(); if rt::truthy(&o4) { o4 } else { v_lines.clone() } };
        v_stripped = rt::method(&v_pattern, "sub", &[rt::k(K + 1 /*   */).clone(), v_stripped.clone()], &[])?;
    }
    if rt::is_none(&v_family) {
        return Ok(V::None);
    }
    if rt::truthy(&V::list({ let mut l5: Vec<V> = Vec::new();
    for x6 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), v_stripped.clone()], &[])?)? {
    let v_w = x6;
    if !(!rt::contains(&rt::g(n::G_A_SUBJECT_FILLER), &v_w)? && !rt::contains(&rt::g(n::G_A_SUBJECT_BESIDE), &v_w)?) { continue; }
    l5.push(v_w.clone());
    }
l5 })) {
        return Ok(V::None);
    }
    return Ok(v_family.clone());
}
static SIG__a_subject_alone: rt::Sig = rt::Sig { name: "_a_subject_alone", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The line when it is an account and not a question, else None.
pub fn _a_statement(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o7 = v_clean.clone(); if rt::truthy(&o7) { o7 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_text) || rt::contains(&v_text, rt::k(K + 3 /* ? */))? || rt::truthy(&rt::method(&rt::g(n::G_A_QUESTION_OPENER), "match", &[v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_QUESTION_ANYWHERE), "search", &[v_text.clone()], &[])?) {
        return Ok(V::None);
    }
    if (rt::lt(&V::int(rt::len(&rt::split(&v_text)?)?), &V::Int(3))? && !(rt::truthy(&rt::method(&rt::g(n::G_A_MEDS), "search", &[v_text.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_A_MEDS_CHANGE), "search", &[v_text.clone()], &[])?))) {
        return Ok(V::None);
    }
    return Ok(v_text.clone());
}
static SIG__a_statement: rt::Sig = rt::Sig { name: "_a_statement", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// One thing that is true about what the line names, or None when it names nothing.
pub fn pool(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_whole = V::Undef;
    let mut v_family = V::Undef;
    let mut v_text = V::Undef;
    let mut v_day = V::Undef;
    let mut v_word = V::Undef;
    v_whole = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o8 = v_clean.clone(); if rt::truthy(&o8) { o8 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?;
    if (rt::truthy(&v_whole) && !rt::contains(&v_whole, rt::k(K + 3 /* ? */))? && !rt::truthy(&rt::method(&rt::g(n::G_A_QUESTION_OPENER), "match", &[v_whole.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_QUESTION_ANYWHERE), "search", &[v_whole.clone()], &[])?)) {
        v_family = self::_a_subject_alone(&[v_whole.clone()])?;
        if rt::truthy(&v_family) {
            return Ok(v_family.clone());
        }
    }
    v_text = self::_a_statement(&[v_clean.clone()])?;
    if rt::is_none(&v_text) {
        return Ok(V::None);
    }
    if ((rt::truthy(&rt::method(&rt::g(n::G_A_STANDING), "search", &[v_text.clone()], &[])?) && rt::truthy(&self::_has(&[v_text.clone(), rt::g(n::G_POSTURAL)])?)) || (rt::truthy(&self::_has(&[v_text.clone(), rt::k(K + 4).clone()])?) && rt::truthy(&rt::method(&rt::g(n::G_A_STANDING), "search", &[v_text.clone()], &[])?))) {
        return Ok(rt::g(n::G_A_STANDING_UP));
    }
    if (rt::truthy(&self::_has(&[v_text.clone(), rt::g(n::G_WATER_THINGS)])?) && rt::truthy(&rt::method(&rt::g(n::G_A_WATER_TROUBLE), "search", &[v_text.clone()], &[])?)) {
        return Ok(rt::g(n::G_WATER_IN_THE_HOUSE));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_PAY_OWN), "search", &[v_text.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_A_SHORT_PAY), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_PAY_SOMEBODY_ELSE), "search", &[v_text.clone()], &[])?)) {
        return Ok(rt::g(n::G_SHORT_PAY));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_BABY), "search", &[v_text.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_A_FEED), "search", &[v_text.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_A_FEED_FIGHT), "search", &[v_text.clone()], &[])?)) {
        return Ok(rt::g(n::G_A_FEED_FIGHT_REPLY));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_BABY), "search", &[v_text.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_AN_AGE_UNDER_A_YEAR), "search", &[v_text.clone()], &[])?)) {
        return Ok(rt::g(n::G_UNDER_A_YEAR));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_SHIFT), "search", &[v_text.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_AN_EARLY_HOUR), "search", &[v_text.clone()], &[])?)) {
        return Ok(rt::g(n::G_EARLY_START));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_MEDS), "search", &[v_text.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_A_MEDS_CHANGE), "search", &[v_text.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_A_MEDS_MINE), "match", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_MEDS_SYMPTOM), "search", &[v_text.clone()], &[])?)) {
        return Ok(rt::g(n::G_A_MEDS_CHANGE_REPLY));
    }
    if rt::truthy(&self::_a_visit(&[v_text.clone()])?) {
        v_day = rt::method(&rt::g(n::G_A_VISIT_DAY), "search", &[v_text.clone()], &[])?;
        v_word = rt::lower(&rt::method(&v_day, "group", &[V::Int(1)], &[])?)?;
        return Ok(V::tuple({ let mut l9: Vec<V> = Vec::new();
        for x10 in rt::iter(&self::_the_visit_family(&[v_text.clone()])?)? {
        let v_line = x10;
        l9.push(rt::method(&v_line, "format", &[], &[("day", v_word.clone()), ("Day", rt::add(&rt::method(&rt::slice(&v_word, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_word, &V::Int(1), &V::None, &V::None)?)?)])?);
        }
l9 }));
    }
    return Ok(V::None);
}
static SIG_pool: rt::Sig = rt::Sig { name: "pool", params: &["clean", "understood", "memory"], positional: 3, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_A_QUESTION_OPENER, rt::pattern(rt::k(K + 5), &V::Int(2))?);
    rt::gset(n::G_A_QUESTION_ANYWHERE, rt::pattern(rt::k(K + 6), &V::Int(2))?);
    rt::gset(n::G_WATER_THINGS, rt::b(B::frozenset, &[rt::split(rt::k(K + 7))?], &[])?);
    rt::gset(n::G_A_WATER_TROUBLE, rt::pattern(rt::k(K + 8), &V::Int(2))?);
    rt::gset(n::G_A_PAY_OWN, rt::pattern(rt::k(K + 9), &V::Int(2))?);
    rt::gset(n::G_A_PAY_SOMEBODY_ELSE, rt::pattern(rt::k(K + 10), &V::Int(2))?);
    rt::gset(n::G_A_SHORT_PAY, rt::pattern(rt::k(K + 11), &V::Int(2))?);
    rt::gset(n::G_A_SHIFT, rt::pattern(rt::k(K + 12 /* \\b(?:shift|shifts|rota|alarm)\\b */), &V::Int(2))?);
    rt::gset(n::G_AN_EARLY_HOUR, rt::pattern(rt::k(K + 13), &V::Int(2))?);
    rt::gset(n::G_POSTURAL, rt::b(B::frozenset, &[rt::split(rt::k(K + 14))?], &[])?);
    rt::gset(n::G_A_STANDING, rt::pattern(rt::k(K + 15), &V::Int(2))?);
    rt::gset(n::G_A_BABY, rt::pattern(rt::k(K + 16), &V::Int(2))?);
    rt::gset(n::G_AN_AGE_UNDER_A_YEAR, rt::pattern(rt::k(K + 17), &V::Int(2))?);
    rt::gset(n::G_WATER_IN_THE_HOUSE, rt::k(K + 18).clone());
    rt::gset(n::G_SHORT_PAY, rt::k(K + 19).clone());
    rt::gset(n::G_EARLY_START, rt::k(K + 20).clone());
    rt::gset(n::G_A_STANDING_UP, rt::k(K + 21).clone());
    rt::gset(n::G_UNDER_A_YEAR, rt::k(K + 22).clone());
    rt::gset(n::G_A_FEED, rt::pattern(rt::k(K + 23), &V::Int(2))?);
    rt::gset(n::G_A_FEED_FIGHT, rt::pattern(rt::k(K + 24), &V::Int(2))?);
    rt::gset(n::G_A_FEED_FIGHT_REPLY, rt::k(K + 25).clone());
    rt::gset(n::G_VISITORS, rt::b(B::frozenset, &[rt::split(rt::k(K + 26))?], &[])?);
    rt::gset(n::G_A_COMING_VISIT, rt::pattern(rt::k(K + 27), &V::Int(2))?);
    rt::gset(n::G_A_VISIT_DAY, rt::pattern(rt::k(K + 28), &V::Int(2))?);
    rt::gset(n::G_A_CARE_VISITOR, rt::b(B::frozenset, &[rt::split(rt::k(K + 29))?], &[])?);
    rt::gset(n::G_A_TRADE_VISITOR, rt::b(B::frozenset, &[rt::split(rt::k(K + 30))?], &[])?);
    rt::gset(n::G_A_VISIT_CARE, rt::k(K + 31).clone());
    rt::gset(n::G_A_VISIT_TRADE, rt::k(K + 32).clone());
    rt::gset(n::G_A_VISIT_PLACE, rt::k(K + 33).clone());
    rt::gset(n::G_A_PAST_VISIT, rt::pattern(rt::k(K + 34), &V::Int(2))?);
    rt::gset(n::G_A_PERSON_IN_THE_VISIT, rt::b(B::frozenset, &[rt::split(rt::k(K + 35))?], &[])?);
    rt::gset(n::G_A_COMING_THAT_IS_NOT_A_VISIT, rt::pattern(rt::k(K + 36), &V::Int(2))?);
    rt::gset(n::G__a_visit, rt::def(&SIG__a_visit, vec![], self::_a_visit));
    rt::gset(n::G__the_visit_family, rt::def(&SIG__the_visit_family, vec![], self::_the_visit_family));
    rt::gset(n::G__has, rt::def(&SIG__has, vec![], self::_has));
    rt::gset(n::G_A_MEDS, rt::pattern(rt::k(K + 37), &V::Int(2))?);
    rt::gset(n::G_A_MEDS_CHANGE, rt::pattern(rt::k(K + 38), &V::Int(2))?);
    rt::gset(n::G_A_MEDS_MINE, rt::pattern(rt::k(K + 39), &V::Int(2))?);
    rt::gset(n::G_A_MEDS_SYMPTOM, rt::pattern(rt::k(K + 40), &V::Int(2))?);
    rt::gset(n::G_A_MEDS_CHANGE_REPLY, rt::k(K + 41).clone());
    rt::gset(n::G_A_SUBJECT_FAMILY, V::tuple(vec![V::tuple(vec![rt::pattern(rt::k(K + 42 /* \\b(?:mortgages?|remortgag\\w*|re-?mortgag\\w*)\\b */), &V::Int(0))?, rt::k(K + 43).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 44), &V::Int(0))?, rt::k(K + 45).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 46), &V::Int(0))?, rt::k(K + 47).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 48), &V::Int(0))?, rt::k(K + 49).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 50), &V::Int(0))?, rt::k(K + 51).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 52), &V::Int(0))?, rt::k(K + 53).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 54), &V::Int(0))?, rt::k(K + 55).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 56), &V::Int(0))?, rt::k(K + 57).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 58), &V::Int(0))?, rt::k(K + 59).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 60), &V::Int(0))?, rt::k(K + 61).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 62), &V::Int(0))?, rt::k(K + 63).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 64 /* \\b(?:mot|mots|car service|bike chains?|brakes?|clutch)\\b */), &V::Int(0))?, rt::k(K + 65).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 66), &V::Int(0))?, rt::k(K + 67).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 68), &V::Int(0))?, rt::k(K + 69).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 70), &V::Int(0))?, rt::k(K + 71).clone()])]));
    rt::gset(n::G_A_SUBJECT_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 72))?], &[])?);
    rt::gset(n::G_A_SUBJECT_BESIDE, rt::b(B::frozenset, &[rt::split(rt::k(K + 73))?], &[])?);
    rt::gset(n::G__a_subject_alone, rt::def(&SIG__a_subject_alone, vec![], self::_a_subject_alone));
    rt::gset(n::G__a_statement, rt::def(&SIG__a_statement, vec![], self::_a_statement));
    rt::gset(n::G_pool, rt::def(&SIG_pool, vec![V::Undef, V::None, V::None], self::pool));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
