//! Generated from `bot/compose/routes.py` by tools/py2rs.py.
//!
//! Where a person would find out what the bot cannot know.
//!
//! The bot has no network and no files, so it cannot read the small print of an insurance policy or a
//! travel pass, and it cannot say what somebody else's rules allow. Those are ordinary questions that
//! people bring here often, and they used to end in the honest hedge ("a search should sort you out
//! quickly"), which is true and no help at all.
//!
//! The live table in fallback.py already does the right thing for the weather, opening hours, live
//! prices and stock of a named thing, and `bot/compose/prices.py` reads a price asked as a shape.
//! This module is the same move for the two kinds those do not carry: **the terms a thing is sold
//! under** (what the policy, the pass or the warranty covers) and **whose rules allow something**
//! (is that legal, can I bring this in, what can my landlord ask for).
//!
//! `options(clean)` returns a pool of replies, or None when the line is not one of those kinds. The
//! caller is `bot/modules/where_it_answers.py`, a module of its own at PRIORITY -999: it asks the
//! composer first and stands down unless that reply is a hedge, so this can only ever take the place
//! of a hedge, never a card's turn or a reply of the composer's own. It is a module rather than a hook
//! in `bot/compose/fallback.py` because that file is over the world's 1,048,576-byte cap on main.
//!
//! Nothing here invents a fact. Each reply says, in a few words, what the bot cannot see and then
//! names the one place the answer actually lives: the terms page for what is included, the insurer
//! for a policy, the operator for what you can bring on, the council for its own rules, and Citizens
//! Advice or ACAS for a tenancy or a job. "Not knowing, honestly" in STYLE.md is the bar: a short
//! honest route beats a confident guess, and a confident guess here is somebody travelling on a
//! made-up rule or claiming on a policy that never covered them.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 87;
const K: u32 = 7760;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 9027;
    pub const G_INSURANCE_WORD: u32 = 9028;
    pub const G_TERMS_THING: u32 = 9029;
    pub const G_PRICE_THING: u32 = 9030;
    pub const G_INCLUDED_ASK: u32 = 9031;
    pub const G_COVERED_PHRASE: u32 = 9032;
    pub const G_TERMS_ASK: u32 = 9033;
    pub const G_WORKING_OUT: u32 = 9034;
    pub const G_ALLOWED_ASK: u32 = 9035;
    pub const G_TAKE_ON: u32 = 9036;
    pub const G_TAKE_TO: u32 = 9037;
    pub const G_NEEDED_THING: u32 = 9038;
    pub const G_NEEDED_ASK: u32 = 9039;
    pub const G_AGREEMENT_WORD: u32 = 9040;
    pub const G_NOT_AN_AGREEMENT: u32 = 9041;
    pub const G_LEAVING_ASK: u32 = 9042;
    pub const G_GET_OUT_OF: u32 = 9043;
    pub const G_SHIFT_WORD: u32 = 9044;
    pub const G_LEAVE_EARLY: u32 = 9045;
    pub const G_CANCEL_TERMS: u32 = 9046;
    pub const G_HARM_NOUN: u32 = 9047;
    pub const G_TERM_SHAPE: u32 = 9048;
    pub const G_PRICE_ASK: u32 = 9049;
    pub const G_TERM_WORD: u32 = 9050;
    pub const G_COUNT_AS: u32 = 9051;
    pub const G_ALLOWANCE_WORD: u32 = 9052;
    pub const G_NAMED_OBJECT: u32 = 9053;
    pub const G_VENUE_WORDS: u32 = 9054;
    pub const G_CONTRACT_WORDS: u32 = 9055;
    pub const G_ISSUER: u32 = 9056;
    pub const G_LOCAL: u32 = 9057;
    pub const G_QUESTION: u32 = 9058;
    pub const G_WARD: u32 = 9059;
    pub const G_VISITOR: u32 = 9060;
    pub const G_SOMEONES_PERSON: u32 = 9061;
    pub const G_LAW_NAMED: u32 = 9062;
    pub const G_CARRYING: u32 = 9063;
    pub const G_TO_INSIDE: u32 = 9064;
    pub const G_PERSON_ALLOWED: u32 = 9065;
    pub const G_COURT_ARM: u32 = 9066;
    pub const G_LOCAL_WORDS: u32 = 9067;
    pub const G_SERVICE_WORDS: u32 = 9068;
    pub const G_NOISE: u32 = 9069;
    pub const G_COMPLAINT: u32 = 9070;
    pub const G_NOT_A_SERVICE: u32 = 9071;
    pub const G_ASKING_SHAPE: u32 = 9072;
    pub const G_BODY_STATE: u32 = 9073;
    pub const G_COVER_IT: u32 = 9074;
    pub const G_COVERED_IN: u32 = 9075;
    pub const G_TERMS: u32 = 9076;
    pub const G_INCLUDED: u32 = 9077;
    pub const G_LOCAL_SERVICE: u32 = 9078;
    pub const G_TICKET_WORD: u32 = 9079;
    pub const G_OPERATOR: u32 = 9080;
    pub const G_INSURER: u32 = 9081;
    pub const G_ALLOWED: u32 = 9082;
    pub const G_VENUE: u32 = 9083;
    pub const G_CONTRACT: u32 = 9084;
    pub const G_A_PLACE: u32 = 9085;
    pub const G_A_FACILITY: u32 = 9086;
    pub const G_A_ROOM_FACILITY: u32 = 9087;
    pub const G_A_HAS_ASK: u32 = 9088;
    pub const G_NOT_A_HAS: u32 = 9089;
    pub const G_THE_OLD_ONE: u32 = 9090;
    pub const G_MOVING_THE_OLD: u32 = 9091;
    pub const G_NOT_THE_OLD_ONE: u32 = 9092;
    pub const G_A_PLACE_HAS: u32 = 9093;
    pub const G_THE_OLD_ONE_POOL: u32 = 9094;
    pub const G_options: u32 = 9095;
}


/// A pool of "here is where to find out" replies for this line, or None.
///
/// `clean` is the matchable line the rest of the composer reads: lower case, no apostrophes,
/// single spaces. Terms are read first, because "is my phone covered if it gets stolen at the
/// festival" is a question about a policy, not about the festival's rules.
pub fn options(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_asking = V::Undef;
    let mut v_terms = V::Undef;
    let mut v_early_exit = V::Undef;
    let mut v_leaving = V::Undef;
    let mut v_taking = V::Undef;
    if (!rt::isa(&v_clean, &[B::str]) || !rt::truthy(&v_clean)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_COVER_IT), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_COVERED_IN), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_PERSON_ALLOWED), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_WORKING_OUT), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_BODY_STATE), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_VISITOR), "search", &[v_clean.clone()], &[])?) && (rt::truthy(&rt::method(&rt::g(n::G_WARD), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_SOMEONES_PERSON), "search", &[v_clean.clone()], &[])?))) {
        return Ok(V::None);
    }
    v_asking = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_QUESTION), "search", &[v_clean.clone()], &[])?));
    if rt::truthy(&rt::b(B::re_match, &[rt::k(K + 0 /* \\s*(?:was|were)\\b */).clone(), v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&v_asking) && rt::truthy(&rt::method(&rt::g(n::G_THE_OLD_ONE), "search", &[v_clean.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_MOVING_THE_OLD), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_NOT_THE_OLD_ONE), "search", &[v_clean.clone()], &[])?)) {
        return Ok(rt::g(n::G_THE_OLD_ONE_POOL));
    }
    if (rt::truthy(&v_asking) && (rt::truthy(&rt::method(&rt::g(n::G_A_PLACE), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_ROOM_FACILITY), "search", &[v_clean.clone()], &[])?)) && rt::truthy(&rt::method(&rt::g(n::G_A_FACILITY), "search", &[v_clean.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_A_HAS_ASK), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_NOT_A_HAS), "search", &[v_clean.clone()], &[])?)) {
        return Ok(rt::g(n::G_A_PLACE_HAS));
    }
    if (rt::truthy(&v_asking) && rt::truthy(&rt::method(&rt::g(n::G_CANCEL_TERMS), "search", &[v_clean.clone()], &[])?)) {
        return Ok(rt::g(n::G_TERMS));
    }
    if (rt::truthy(&v_asking) && rt::truthy(&rt::method(&rt::g(n::G_HARM_NOUN), "search", &[v_clean.clone()], &[])?) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 1 /* \\bcover(?:ed|s)?\\b */).clone(), v_clean.clone()], &[])?)) {
        return Ok(rt::g(n::G_INSURER));
    }
    if (rt::truthy(&v_asking) && rt::truthy(&rt::method(&rt::g(n::G_TERM_SHAPE), "search", &[v_clean.clone()], &[])?)) {
        if (rt::truthy(&rt::method(&rt::g(n::G_PRICE_ASK), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_TERM_WORD), "search", &[v_clean.clone()], &[])?)) {
            return Ok(V::None);
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_INSURANCE_WORD), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_HARM_NOUN), "search", &[v_clean.clone()], &[])?)) {
            return Ok(rt::g(n::G_INSURER));
        }
        if rt::truthy(&rt::method(&rt::g(n::G_TICKET_WORD), "search", &[v_clean.clone()], &[])?) {
            return Ok(rt::g(n::G_OPERATOR));
        }
        if rt::truthy(&rt::method(&rt::g(n::G_CONTRACT_WORDS), "search", &[v_clean.clone()], &[])?) {
            return Ok(rt::g(n::G_CONTRACT));
        }
        return Ok(rt::g(n::G_TERMS));
    }
    v_terms = { let o1 = rt::method(&rt::g(n::G_TERMS_THING), "search", &[v_clean.clone()], &[])?; if rt::truthy(&o1) { o1 } else { rt::method(&rt::g(n::G_COVERED_PHRASE), "search", &[v_clean.clone()], &[])? } };
    if (rt::truthy(&v_asking) && !rt::truthy(&v_terms) && rt::truthy(&rt::method(&rt::g(n::G_INCLUDED_ASK), "search", &[v_clean.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_PRICE_THING), "search", &[v_clean.clone()], &[])?)) {
        return Ok(rt::g(n::G_INCLUDED));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_COURT_ARM), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&v_asking) && rt::truthy(&v_terms) && rt::truthy(&rt::method(&rt::g(n::G_TERMS_ASK), "search", &[v_clean.clone()], &[])?)) {
        if rt::truthy(&rt::method(&rt::g(n::G_INSURANCE_WORD), "search", &[v_clean.clone()], &[])?) {
            return Ok(rt::g(n::G_INSURER));
        }
        if rt::truthy(&rt::method(&rt::g(n::G_TICKET_WORD), "search", &[v_clean.clone()], &[])?) {
            return Ok(rt::g(n::G_OPERATOR));
        }
        return Ok(rt::g(n::G_TERMS));
    }
    v_early_exit = { let o2 = rt::b(B::re_search, &[rt::k(K + 2 /* \\bearly\\b */).clone(), v_clean.clone()], &[])?; if !rt::truthy(&o2) { o2 } else { rt::method(&rt::g(n::G_AGREEMENT_WORD), "search", &[v_clean.clone()], &[])? } };
    v_leaving = { let o5 = rt::method(&rt::g(n::G_LEAVING_ASK), "search", &[v_clean.clone()], &[])?; if rt::truthy(&o5) { o5 } else { { let o4 = v_early_exit.clone(); if rt::truthy(&o4) { o4 } else { { let o3 = rt::method(&rt::g(n::G_GET_OUT_OF), "search", &[v_clean.clone()], &[])?; if !rt::truthy(&o3) { o3 } else { rt::method(&rt::g(n::G_AGREEMENT_WORD), "search", &[v_clean.clone()], &[])? } } } } } };
    if (rt::truthy(&v_leaving) && rt::truthy(&rt::method(&rt::g(n::G_LEAVE_EARLY), "search", &[v_clean.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_SHIFT_WORD), "search", &[v_clean.clone()], &[])?)) {
        v_leaving = V::Bool(false);
    }
    if (rt::truthy(&v_leaving) && !rt::truthy(&rt::method(&rt::g(n::G_NOT_AN_AGREEMENT), "search", &[v_clean.clone()], &[])?)) {
        return Ok(rt::g(n::G_CONTRACT));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_COUNT_AS), "search", &[v_clean.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_ALLOWANCE_WORD), "search", &[v_clean.clone()], &[])?)) {
        return Ok(rt::g(n::G_VENUE));
    }
    if (rt::truthy(&v_asking) && rt::truthy(&rt::method(&rt::g(n::G_NEEDED_THING), "search", &[v_clean.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_NEEDED_ASK), "search", &[v_clean.clone()], &[])?)) {
        return Ok(rt::g(n::G_ISSUER));
    }
    v_taking = { let o8 = V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_NAMED_OBJECT), "search", &[v_clean.clone()], &[])?)); if !rt::truthy(&o8) { o8 } else { { let o7 = rt::method(&rt::g(n::G_TAKE_ON), "search", &[v_clean.clone()], &[])?; if rt::truthy(&o7) { o7 } else { { let o6 = rt::method(&rt::g(n::G_TAKE_TO), "search", &[v_clean.clone()], &[])?; if !rt::truthy(&o6) { o6 } else { rt::method(&rt::g(n::G_VENUE_WORDS), "search", &[v_clean.clone()], &[])? } } } } } };
    if (rt::truthy(&rt::method(&rt::g(n::G_ALLOWED_ASK), "search", &[v_clean.clone()], &[])?) || rt::truthy(&v_taking)) {
        if rt::truthy(&rt::method(&rt::g(n::G_LOCAL_WORDS), "search", &[v_clean.clone()], &[])?) {
            return Ok(rt::g(n::G_LOCAL));
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_LAW_NAMED), "search", &[v_clean.clone()], &[])?) && !(rt::truthy(&rt::method(&rt::g(n::G_CARRYING), "search", &[v_clean.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_TO_INSIDE), "search", &[v_clean.clone()], &[])?))) {
            return Ok(V::None);
        }
        if rt::truthy(&rt::method(&rt::g(n::G_VENUE_WORDS), "search", &[v_clean.clone()], &[])?) {
            return Ok(rt::g(n::G_VENUE));
        }
        if rt::truthy(&rt::method(&rt::g(n::G_CONTRACT_WORDS), "search", &[v_clean.clone()], &[])?) {
            return Ok(rt::g(n::G_CONTRACT));
        }
        return Ok(rt::g(n::G_ALLOWED));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_ASKING_SHAPE), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_NOT_A_SERVICE), "search", &[v_clean.clone()], &[])?) && (rt::truthy(&rt::method(&rt::g(n::G_SERVICE_WORDS), "search", &[v_clean.clone()], &[])?) || (rt::truthy(&rt::method(&rt::g(n::G_NOISE), "search", &[v_clean.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_COMPLAINT), "search", &[v_clean.clone()], &[])?)))) {
        return Ok(rt::g(n::G_LOCAL_SERVICE));
    }
    return Ok(V::None);
}
static SIG_options: rt::Sig = rt::Sig { name: "options", params: &["clean"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_INSURANCE_WORD, rt::pattern(rt::k(K + 3), &V::Int(0))?);
    rt::gset(n::G_TERMS_THING, rt::pattern(rt::k(K + 4), &V::Int(0))?);
    rt::gset(n::G_PRICE_THING, rt::pattern(rt::k(K + 5), &V::Int(0))?);
    rt::gset(n::G_INCLUDED_ASK, rt::pattern(rt::k(K + 6), &V::Int(0))?);
    rt::gset(n::G_COVERED_PHRASE, rt::pattern(rt::k(K + 7), &V::Int(0))?);
    rt::gset(n::G_TERMS_ASK, rt::pattern(rt::k(K + 8), &V::Int(0))?);
    rt::gset(n::G_WORKING_OUT, rt::pattern(rt::k(K + 9 /* \\bwork(?:s|ed|ing)?\\s+out\\b */), &V::Int(0))?);
    rt::gset(n::G_ALLOWED_ASK, rt::pattern(rt::k(K + 10), &V::Int(0))?);
    rt::gset(n::G_TAKE_ON, rt::pattern(rt::k(K + 11), &V::Int(0))?);
    rt::gset(n::G_TAKE_TO, rt::pattern(rt::k(K + 12), &V::Int(0))?);
    rt::gset(n::G_NEEDED_THING, rt::pattern(rt::k(K + 13), &V::Int(0))?);
    rt::gset(n::G_NEEDED_ASK, rt::pattern(rt::k(K + 14), &V::Int(0))?);
    rt::gset(n::G_AGREEMENT_WORD, rt::pattern(rt::k(K + 15), &V::Int(0))?);
    rt::gset(n::G_NOT_AN_AGREEMENT, rt::pattern(rt::k(K + 16), &V::Int(0))?);
    rt::gset(n::G_LEAVING_ASK, rt::pattern(rt::k(K + 17), &V::Int(0))?);
    rt::gset(n::G_GET_OUT_OF, rt::pattern(rt::k(K + 18 /* \\bget(?:ting)?\\s+out\\s+of\\b */), &V::Int(0))?);
    rt::gset(n::G_SHIFT_WORD, rt::pattern(rt::k(K + 19 /* \\b(?:rota|shift|shifts|boss|manager|supervisor)\\b */), &V::Int(0))?);
    rt::gset(n::G_LEAVE_EARLY, rt::pattern(rt::k(K + 20 /* \\bleav(?:e|ing)\\s+early\\b */), &V::Int(0))?);
    rt::gset(n::G_CANCEL_TERMS, rt::pattern(rt::k(K + 21), &V::Int(0))?);
    rt::gset(n::G_HARM_NOUN, rt::pattern(rt::k(K + 22), &V::Int(0))?);
    rt::gset(n::G_TERM_SHAPE, rt::pattern(rt::k(K + 23), &V::Int(0))?);
    rt::gset(n::G_PRICE_ASK, rt::pattern(rt::k(K + 24), &V::Int(0))?);
    rt::gset(n::G_TERM_WORD, rt::pattern(rt::k(K + 25), &V::Int(0))?);
    rt::gset(n::G_COUNT_AS, rt::pattern(rt::k(K + 26 /* \\bcount(?:s|ed|ing)?\\s+(?:towards|toward|as)\\b */), &V::Int(0))?);
    rt::gset(n::G_ALLOWANCE_WORD, rt::pattern(rt::k(K + 27), &V::Int(0))?);
    rt::gset(n::G_NAMED_OBJECT, rt::pattern(rt::k(K + 28), &V::Int(0))?);
    rt::gset(n::G_VENUE_WORDS, rt::pattern(rt::k(K + 29), &V::Int(0))?);
    rt::gset(n::G_CONTRACT_WORDS, rt::pattern(rt::k(K + 30), &V::Int(0))?);
    rt::gset(n::G_ISSUER, rt::k(K + 31).clone());
    rt::gset(n::G_LOCAL, rt::k(K + 32).clone());
    rt::gset(n::G_QUESTION, rt::pattern(rt::k(K + 33), &V::Int(0))?);
    rt::gset(n::G_WARD, rt::pattern(rt::k(K + 34), &V::Int(0))?);
    rt::gset(n::G_VISITOR, rt::pattern(rt::k(K + 35 /* \\b(?:visitors?|visiting|visit)\\b */), &V::Int(0))?);
    rt::gset(n::G_SOMEONES_PERSON, rt::pattern(rt::k(K + 36), &V::Int(0))?);
    rt::gset(n::G_LAW_NAMED, rt::pattern(rt::k(K + 37), &V::Int(0))?);
    rt::gset(n::G_CARRYING, rt::pattern(rt::k(K + 38), &V::Int(0))?);
    rt::gset(n::G_TO_INSIDE, rt::pattern(rt::k(K + 39), &V::Int(0))?);
    rt::gset(n::G_PERSON_ALLOWED, rt::pattern(rt::k(K + 40), &V::Int(0))?);
    rt::gset(n::G_COURT_ARM, rt::pattern(rt::k(K + 41), &V::Int(0))?);
    rt::gset(n::G_LOCAL_WORDS, rt::pattern(rt::k(K + 42), &V::Int(0))?);
    rt::gset(n::G_SERVICE_WORDS, rt::pattern(rt::k(K + 43), &V::Int(0))?);
    rt::gset(n::G_NOISE, rt::pattern(rt::k(K + 44 /* \\bnoise\\b|\\bnoisy\\b */), &V::Int(0))?);
    rt::gset(n::G_COMPLAINT, rt::pattern(rt::k(K + 45), &V::Int(0))?);
    rt::gset(n::G_NOT_A_SERVICE, rt::pattern(rt::k(K + 46), &V::Int(0))?);
    rt::gset(n::G_ASKING_SHAPE, rt::pattern(rt::k(K + 47), &V::Int(0))?);
    rt::gset(n::G_BODY_STATE, rt::pattern(rt::k(K + 48), &V::Int(0))?);
    rt::gset(n::G_COVER_IT, rt::pattern(rt::k(K + 49 /* \\b(?:should|shall|do|can)\\s+(?:i|we)\\s+(?:cover|covering)\\b */), &V::Int(0))?);
    rt::gset(n::G_COVERED_IN, rt::pattern(rt::k(K + 50 /* \\bcovered\\s+(?:in|with)\\b */), &V::Int(0))?);
    rt::gset(n::G_TERMS, rt::k(K + 51).clone());
    rt::gset(n::G_INCLUDED, rt::k(K + 52).clone());
    rt::gset(n::G_LOCAL_SERVICE, rt::k(K + 53).clone());
    rt::gset(n::G_TICKET_WORD, rt::pattern(rt::k(K + 54), &V::Int(0))?);
    rt::gset(n::G_OPERATOR, rt::k(K + 55).clone());
    rt::gset(n::G_INSURER, rt::k(K + 56).clone());
    rt::gset(n::G_ALLOWED, rt::k(K + 57).clone());
    rt::gset(n::G_VENUE, rt::k(K + 58).clone());
    rt::gset(n::G_CONTRACT, rt::k(K + 59).clone());
    rt::gset(n::G_A_PLACE, rt::pattern(rt::k(K + 60), &V::Int(0))?);
    rt::gset(n::G_A_FACILITY, rt::pattern(rt::k(K + 61), &V::Int(0))?);
    rt::gset(n::G_A_ROOM_FACILITY, rt::pattern(rt::k(K + 62), &V::Int(0))?);
    rt::gset(n::G_A_HAS_ASK, rt::pattern(rt::k(K + 63), &V::Int(0))?);
    rt::gset(n::G_NOT_A_HAS, rt::pattern(rt::k(K + 64), &V::Int(0))?);
    rt::gset(n::G_THE_OLD_ONE, rt::pattern(rt::k(K + 65), &V::Int(0))?);
    rt::gset(n::G_MOVING_THE_OLD, rt::pattern(rt::k(K + 66), &V::Int(0))?);
    rt::gset(n::G_NOT_THE_OLD_ONE, rt::pattern(rt::k(K + 67), &V::Int(0))?);
    rt::gset(n::G_A_PLACE_HAS, rt::k(K + 68).clone());
    rt::gset(n::G_THE_OLD_ONE_POOL, rt::k(K + 69).clone());
    rt::gset(n::G_options, rt::def(&SIG_options, vec![], self::options));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
