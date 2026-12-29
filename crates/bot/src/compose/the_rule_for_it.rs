//! Generated from `bot/compose/the_rule_for_it.py` by tools/py2rs.py.
//!
//! What the bot knows about the kind of question, said before it says where the rest is.
//!
//! STYLE.md's honest band has one rule this file exists for: a pointer on its own is not a reply.
//! "I can't look up live prices, sorry. The seller's site has today's figure" names no thing, says
//! nothing about the thing, and leaves the person exactly where they were - and the same shape was
//! in the plain shrug, the place pools and the live notes, so it was the commonest failing reply in
//! the band (843 shrugs on the deck at base `49408e53`, from three lines).
//!
//! The general rule, not a list of wordings: **everyday asks come in kinds, and each kind has one
//! thing that always settles it.** A price turns on where you buy it and the size, never on the
//! first number you see. An amount turns on a portion per head and how many are eating, or on how
//! far one pack covers and how big the job is. Whether a thing is still good turns on how long it
//! has been and how it was kept. None of that is a fact about the world that could go out of date:
//! it is the shape of the answer, which is the part the bot can always give, and it is what makes
//! the pointer that follows worth reading.
//!
//! So a reply here is three beats, in this order: what settles it (the rule, and their own subject
//! in it where the line has one), where the current figure or date is kept, and the part the bot can
//! still do - the sums, the weighing. It ends there, and it asks nothing back: the person has just
//! said what they want.
//!
//! What it will not touch, because a rule of thumb about soup is wrong about a dose:
//!
//! * a line naming a medicine, a dose or a body part - `safety.py` and the health cards own those;
//! * a line about a person rather than a thing: "how heavy should a 6 month old be" is a baby on a
//!   scale, not a joint on a plate, and a portion the count multiplies is the wrong arithmetic;
//! * a line about money on an account ("up front", a deposit, a bill) - the figure there is real and
//!   in one place, and the place pools say where;
//! * a keeping question with nothing in it that keeps: "where can i eat with my dog" and "my son has
//!   a nut allergy, what can i cook" both contain the words of a keeping ask and neither is one.
//!
//! Every pool here is read last, after every reading that could answer the line, so it can only ever
//! stand in for a shrug.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 102;
const K: u32 = 8397;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 9521;
    pub const G_PRICE_RULE: u32 = 9522;
    pub const G_PRICE_ASK: u32 = 9523;
    pub const G_PRICE_VERDICT: u32 = 9524;
    pub const G_A_DEAR_AS_A_NAME: u32 = 9525;
    pub const G_A_FARE_OR_A_TICKET: u32 = 9526;
    pub const G_FARE_PRICE_RULE: u32 = 9527;
    pub const G_A_CAB_OR_A_LIFT: u32 = 9528;
    pub const G_CAB_FARE_RULE: u32 = 9529;
    pub const G_PRICE_VERDICT_RULE: u32 = 9530;
    pub const G_A_AN_OCCASION: u32 = 9531;
    pub const G_OCCASION_PRICE_RULE: u32 = 9532;
    pub const G_NOT_ABOUT_A_PRICE: u32 = 9533;
    pub const G_AMOUNT_FEEDING_RULE: u32 = 9534;
    pub const G_AMOUNT_COVER_RULE: u32 = 9535;
    pub const G_AMOUNT_ASK: u32 = 9536;
    pub const G_FEEDING: u32 = 9537;
    pub const G_MATERIAL: u32 = 9538;
    pub const G_MONEY_ON_A_JOB: u32 = 9539;
    pub const G_STILL_GOOD_RULE: u32 = 9540;
    pub const G_GONE_OFF_ASK: u32 = 9541;
    pub const G_STILL_ASK: u32 = 9542;
    pub const G_KEEP_ASK: u32 = 9543;
    pub const G_OFF_ASK: u32 = 9544;
    pub const G_NOT_A_KEEPING_QUESTION: u32 = 9545;
    pub const G_KEEPING_HAS_NO_DATE: u32 = 9546;
    pub const G_ABOUT_A_PERSON_OR_AN_ANIMAL: u32 = 9547;
    pub const G_FOOD_OR_PACK: u32 = 9548;
    pub const G_TIME_RULE: u32 = 9549;
    pub const G_TIME_ASK: u32 = 9550;
    pub const G_TIME_NOT_THIS: u32 = 9551;
    pub const G_A_COOKING_TIME: u32 = 9552;
    pub const G_A_FOOD: u32 = 9553;
    pub const G_the_rule_for_it: u32 = 9554;
    pub const G_A_CARE_WORD: u32 = 9555;
    pub const G_A_MONEY_WORD: u32 = 9556;
    pub const G_COOKING_TIME_RULE: u32 = 9557;
    pub const G_RULE_POOLS: u32 = 9558;
    pub const G_RULE_HEADS: u32 = 9559;
}


/// The pool for the kind of ask this line is, or None when it is not one of the kinds.
///
/// Read only for a line that is about to be shrugged at, and read on the repaired line as well
/// as the typed one, the way every other pool here is: "how mutch does a tattoo cost" is the
/// same ask.
pub fn the_rule_for_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_repaired = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_said = V::Undef;
    'l2: for x1 in rt::iter(&V::tuple(vec![v_clean.clone(), v_repaired.clone()]))? {
        v_line = x1;
        v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o3 = v_line.clone(); if rt::truthy(&o3) { o3 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
        if !rt::truthy(&v_said) {
            continue 'l2;
        }
        if rt::truthy(&rt::method(&rt::g(n::G_NOT_A_KEEPING_QUESTION), "search", &[v_said.clone()], &[])?) {
            return Ok(V::None);
        }
        if rt::truthy(&rt::method(&rt::g(n::G_ABOUT_A_PERSON_OR_AN_ANIMAL), "search", &[v_said.clone()], &[])?) {
            return Ok(V::None);
        }
        if !rt::truthy(&rt::method(&rt::g(n::G_KEEPING_HAS_NO_DATE), "search", &[v_said.clone()], &[])?) {
            if (rt::truthy(&rt::method(&rt::g(n::G_KEEP_ASK), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_GONE_OFF_ASK), "search", &[v_said.clone()], &[])?)) {
                return Ok(rt::g(n::G_STILL_GOOD_RULE));
            }
            if (rt::truthy(&rt::method(&rt::g(n::G_STILL_ASK), "search", &[v_said.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_FOOD_OR_PACK), "search", &[v_said.clone()], &[])?)) {
                return Ok(rt::g(n::G_STILL_GOOD_RULE));
            }
            if (rt::truthy(&rt::method(&rt::g(n::G_OFF_ASK), "search", &[v_said.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_FOOD_OR_PACK), "search", &[v_said.clone()], &[])?)) {
                return Ok(rt::g(n::G_STILL_GOOD_RULE));
            }
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_AMOUNT_ASK), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_MONEY_ON_A_JOB), "search", &[v_said.clone()], &[])?)) {
            if (rt::truthy(&rt::method(&rt::g(n::G_MATERIAL), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_FEEDING), "search", &[v_said.clone()], &[])?)) {
                return Ok(rt::g(n::G_AMOUNT_COVER_RULE));
            }
            if rt::truthy(&rt::method(&rt::g(n::G_FEEDING), "search", &[v_said.clone()], &[])?) {
                return Ok(rt::g(n::G_AMOUNT_FEEDING_RULE));
            }
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_PRICE_VERDICT), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_NOT_ABOUT_A_PRICE), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_DEAR_AS_A_NAME), "search", &[v_said.clone()], &[])?)) {
            if rt::truthy(&rt::method(&rt::g(n::G_A_CAB_OR_A_LIFT), "search", &[v_said.clone()], &[])?) {
                return Ok(rt::g(n::G_CAB_FARE_RULE));
            }
            if rt::truthy(&rt::method(&rt::g(n::G_A_AN_OCCASION), "search", &[v_said.clone()], &[])?) {
                return Ok(rt::g(n::G_OCCASION_PRICE_RULE));
            }
            if rt::truthy(&rt::method(&rt::g(n::G_A_FARE_OR_A_TICKET), "search", &[v_said.clone()], &[])?) {
                return Ok(rt::g(n::G_FARE_PRICE_RULE));
            }
            return Ok(rt::g(n::G_PRICE_VERDICT_RULE));
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_PRICE_ASK), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_NOT_ABOUT_A_PRICE), "search", &[v_said.clone()], &[])?)) {
            if rt::truthy(&rt::method(&rt::g(n::G_A_CAB_OR_A_LIFT), "search", &[v_said.clone()], &[])?) {
                return Ok(rt::g(n::G_CAB_FARE_RULE));
            }
            if rt::truthy(&rt::method(&rt::g(n::G_A_AN_OCCASION), "search", &[v_said.clone()], &[])?) {
                return Ok(rt::g(n::G_OCCASION_PRICE_RULE));
            }
            return Ok(rt::g(n::G_PRICE_RULE));
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_TIME_ASK), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_TIME_NOT_THIS), "search", &[v_said.clone()], &[])?)) {
            if (rt::truthy(&rt::method(&rt::g(n::G_A_COOKING_TIME), "search", &[v_said.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_A_FOOD), "search", &[v_said.clone()], &[])?)) {
                return Ok(rt::g(n::G_COOKING_TIME_RULE));
            }
            return Ok(rt::g(n::G_TIME_RULE));
        }
    }
    return Ok(V::None);
}
static SIG_the_rule_for_it: rt::Sig = rt::Sig { name: "the_rule_for_it", params: &["clean", "repaired"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_PRICE_RULE, rt::k(K + 2).clone());
    rt::gset(n::G_PRICE_ASK, rt::pattern(rt::k(K + 3), &V::Int(2))?);
    rt::gset(n::G_PRICE_VERDICT, rt::pattern(rt::k(K + 4), &V::Int(2))?);
    rt::gset(n::G_A_DEAR_AS_A_NAME, rt::pattern(rt::k(K + 5 /* \\b(?:my|your|our|his|her|their|the|a|an)\\s+dear\\b */), &V::Int(2))?);
    rt::gset(n::G_A_FARE_OR_A_TICKET, rt::pattern(rt::k(K + 6), &V::Int(2))?);
    rt::gset(n::G_FARE_PRICE_RULE, rt::k(K + 7).clone());
    rt::gset(n::G_A_CAB_OR_A_LIFT, rt::pattern(rt::k(K + 8), &V::Int(2))?);
    rt::gset(n::G_CAB_FARE_RULE, rt::k(K + 9).clone());
    rt::gset(n::G_PRICE_VERDICT_RULE, rt::k(K + 10).clone());
    rt::gset(n::G_A_AN_OCCASION, rt::pattern(rt::k(K + 11), &V::Int(2))?);
    rt::gset(n::G_OCCASION_PRICE_RULE, rt::k(K + 12).clone());
    rt::gset(n::G_NOT_ABOUT_A_PRICE, rt::pattern(rt::k(K + 13), &V::Int(2))?);
    rt::gset(n::G_AMOUNT_FEEDING_RULE, rt::k(K + 14).clone());
    rt::gset(n::G_AMOUNT_COVER_RULE, rt::k(K + 15).clone());
    rt::gset(n::G_AMOUNT_ASK, rt::pattern(rt::k(K + 16), &V::Int(2))?);
    rt::gset(n::G_FEEDING, rt::pattern(rt::k(K + 17), &V::Int(2))?);
    rt::gset(n::G_MATERIAL, rt::pattern(rt::k(K + 18), &V::Int(2))?);
    rt::gset(n::G_MONEY_ON_A_JOB, rt::pattern(rt::k(K + 19), &V::Int(2))?);
    rt::gset(n::G_STILL_GOOD_RULE, rt::k(K + 20).clone());
    rt::gset(n::G_GONE_OFF_ASK, rt::pattern(rt::k(K + 21), &V::Int(2))?);
    rt::gset(n::G_STILL_ASK, rt::pattern(rt::k(K + 22), &V::Int(2))?);
    rt::gset(n::G_KEEP_ASK, rt::pattern(rt::k(K + 23), &V::Int(2))?);
    rt::gset(n::G_OFF_ASK, rt::pattern(rt::k(K + 24), &V::Int(2))?);
    rt::gset(n::G_NOT_A_KEEPING_QUESTION, rt::pattern(rt::k(K + 25), &V::Int(2))?);
    rt::gset(n::G_KEEPING_HAS_NO_DATE, rt::pattern(rt::k(K + 26), &V::Int(2))?);
    rt::gset(n::G_ABOUT_A_PERSON_OR_AN_ANIMAL, rt::pattern(rt::k(K + 27), &V::Int(2))?);
    rt::gset(n::G_FOOD_OR_PACK, rt::pattern(rt::k(K + 28), &V::Int(2))?);
    rt::gset(n::G_TIME_RULE, rt::k(K + 29).clone());
    rt::gset(n::G_TIME_ASK, rt::pattern(rt::k(K + 30), &V::Int(2))?);
    rt::gset(n::G_TIME_NOT_THIS, rt::pattern(rt::k(K + 31), &V::Int(2))?);
    rt::gset(n::G_A_COOKING_TIME, rt::pattern(rt::k(K + 32), &V::Int(2))?);
    rt::gset(n::G_A_FOOD, rt::pattern(rt::k(K + 33), &V::Int(2))?);
    rt::gset(n::G_the_rule_for_it, rt::def(&SIG_the_rule_for_it, vec![V::Undef, V::None], self::the_rule_for_it));
    rt::gset(n::G_A_CARE_WORD, rt::pattern(rt::k(K + 34), &V::Int(0))?);
    rt::gset(n::G_A_MONEY_WORD, rt::pattern(rt::k(K + 35), &V::Int(0))?);
    rt::gset(n::G_COOKING_TIME_RULE, rt::k(K + 36).clone());
    rt::gset(n::G_RULE_POOLS, V::tuple(vec![rt::g_checked(n::G_PRICE_RULE, "PRICE_RULE")?, rt::g_checked(n::G_PRICE_VERDICT_RULE, "PRICE_VERDICT_RULE")?, rt::g_checked(n::G_FARE_PRICE_RULE, "FARE_PRICE_RULE")?, rt::g_checked(n::G_CAB_FARE_RULE, "CAB_FARE_RULE")?, rt::g_checked(n::G_OCCASION_PRICE_RULE, "OCCASION_PRICE_RULE")?, rt::g_checked(n::G_AMOUNT_FEEDING_RULE, "AMOUNT_FEEDING_RULE")?, rt::g_checked(n::G_AMOUNT_COVER_RULE, "AMOUNT_COVER_RULE")?, rt::g_checked(n::G_STILL_GOOD_RULE, "STILL_GOOD_RULE")?, rt::g_checked(n::G_COOKING_TIME_RULE, "COOKING_TIME_RULE")?, rt::g_checked(n::G_TIME_RULE, "TIME_RULE")?]));
    rt::gset(n::G_RULE_HEADS, V::tuple({ let mut l4: Vec<V> = Vec::new();
    for x5 in rt::iter(&rt::g_checked(n::G_RULE_POOLS, "RULE_POOLS")?)? {
    let v_pool = x5;
    for x6 in rt::iter(&v_pool)? {
    let v_line = x6;
    l4.push(rt::slice(&v_line, &V::None, &V::Int(40), &V::None)?);
    }
    }
l4 }));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
