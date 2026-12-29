//! Generated from `bot/knowledge/consumer.py` by tools/py2rs.py.
//!
//! Consumer rights and complaints: refunds, faults, delays and the next step.
//!
//! The answers lane owns this domain. People bring the everyday fights with shops, airlines,
//! tradespeople and companies: something broke, a parcel never came, the flight was cancelled,
//! the policy says no. Each Entry is keyed by the problem, not by the wording, and answers with
//! the rule, the number and what to actually do next. Advice is UK law in plain words, because
//! that is where the replies are checked; elsewhere the mechanism is usually a local consumer
//! body, so a reply names the step rather than guessing a foreign statute.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 150;
const K: u32 = 14362;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 12014;
    pub const G_entry: u32 = 12015;
    pub const G_saving_for_a_trip: u32 = 12016;
    pub const G_TOOTH_OUT: u32 = 12017;
    pub const G_ANSWERS: u32 = 12018;
    pub const G_PAID_BY_MISTAKE: u32 = 12019;
    pub const G_AFTER_CANCEL: u32 = 12020;
    pub const G_FAULTY_REPLY: u32 = 12021;
    pub const G_SIX_MONTH_REVERSAL: u32 = 12022;
    pub const G_SIX_MONTH_PASSED: u32 = 12023;
    pub const G__AGE_COUNTS: u32 = 12024;
    pub const G__age_in_months: u32 = 12025;
    pub const G_KITCHEN_QUIET: u32 = 12026;
    pub const G__A_MARK_ON_ANYTHING: u32 = 12027;
    pub const G__A_BUYING_LINE: u32 = 12028;
    pub const G__IT_ARRIVED: u32 = 12029;
    pub const G__A_MARK_THAT_CAME_WITH_IT: u32 = 12030;
    pub const G__A_FIGURE_JUDGED: u32 = 12031;
    pub const G__not_a_figure_judged: u32 = 12032;
    pub const G__a_mark_that_came_with_it: u32 = 12033;
    pub const G__a_stain_a_shop_answers_for: u32 = 12034;
    pub const G__A_HOW_TO_ASK: u32 = 12035;
    pub const G__A_A_SHOP_OR_A_THING: u32 = 12036;
    pub const G__the_shop_or_the_thing_is_named: u32 = 12037;
    pub const G__A_REPAIR_OR_REPLACE: u32 = 12038;
    pub const G__not_a_how_to_about_their_own_thing: u32 = 12039;
    pub const G__A_SAVING_ACT: u32 = 12040;
    pub const G__A_DEPOSIT_PAID: u32 = 12041;
    pub const G__not_saving_for_a_deposit: u32 = 12042;
    pub const G__not_a_repair_or_replace_decision: u32 = 12043;
    pub const G__A_MACHINE_THAT_WEARS_OUT: u32 = 12044;
    pub const G__A_CLAIM_ON_IT: u32 = 12045;
    pub const G__not_an_old_machines_repair_decision: u32 = 12046;
    pub const G__A_PLACE_THAT_TAKES_BOOKINGS: u32 = 12047;
    pub const G__a_place_that_takes_bookings: u32 = 12048;
    pub const G__I_AM_THE_ONE_CANCELLING: u32 = 12049;
    pub const G__they_are_the_ones_cancelling: u32 = 12050;
    pub const G__GIVES_UP: u32 = 12051;
    pub const G__BEFORE_THE_OBJECT: u32 = 12052;
    pub const G__WHAT_PEOPLE_QUIT: u32 = 12053;
    pub const G__the_device_gave_up: u32 = 12054;
    pub const G__not_a_kitchen_or_a_stopped_machine: u32 = 12055;
    pub const G_HOTEL_ROOM_WORDS: u32 = 12056;
    pub const G_HOME_ROOM_WORDS: u32 = 12057;
    pub const G__A_DAMP: u32 = 12058;
    pub const G__A_FIX: u32 = 12059;
    pub const G__a_hotel_room_or_no_home: u32 = 12060;
    pub const G_FRIDGE_IS_THE_QUESTION: u32 = 12061;
    pub const G_THE_CLAIM: u32 = 12062;
    pub const G_THE_MONEY: u32 = 12063;
    pub const G__FOOD_NAMED: u32 = 12064;
    pub const G__APPLIANCE_TROUBLE: u32 = 12065;
    pub const G__not_the_fridge_asking_why: u32 = 12066;
    pub const G__not_a_kitchen_ask: u32 = 12067;
    pub const G_faulty_goods_reply: u32 = 12068;
    pub const G__CANCEL_WORDS: u32 = 12069;
    pub const G__FLAT_FEE_WORDS: u32 = 12070;
    pub const G_TRAVEL_SAID: u32 = 12071;
    pub const G_GONE_MISSING: u32 = 12072;
    pub const G_CAME_OFF_THE_BELT: u32 = 12073;
    pub const G_EMPLOYER_WORDS: u32 = 12074;
    pub const G__the_employer_is_who_stopped_it: u32 = 12075;
    pub const G__THE_NOTICE_IS_GIVEN: u32 = 12076;
    pub const G__NAMES_THE_LANDLORD: u32 = 12077;
    pub const G__the_notice_is_theirs_to_give: u32 = 12078;
    pub const G__not_a_leave_question: u32 = 12079;
    pub const G__a_bag_at_the_airport: u32 = 12080;
    pub const G__return_costs_reply: u32 = 12081;
    pub const G__MIND_LIKE: u32 = 12082;
    pub const G__A_PURCHASE_TRACE: u32 = 12083;
    pub const G__mind_is_about_goods: u32 = 12084;
    pub const G__described_reply: u32 = 12085;
    pub const G__WAS_USED_WORDS: u32 = 12086;
    pub const G__DESCRIBED_WORDS: u32 = 12087;
    pub const G__DESCRIBED_PHRASES: u32 = 12088;
    pub const G__A_STAKE_IN_A_COMPANY: u32 = 12089;
    pub const G__stock_is_not_a_parcel: u32 = 12090;
    pub const G__a_description_is_named: u32 = 12091;
    pub const G__SALE_TAG_WORDS: u32 = 12092;
    pub const G__shop_return_reply: u32 = 12093;
    pub const G__SERVICES_KINDS: u32 = 12094;
    pub const G__SERVICES_HAIR_WORDS: u32 = 12095;
    pub const G__services_ruined_reply: u32 = 12096;
    pub const G__PHONE_WORDS: u32 = 12097;
    pub const G__PENSION_STOPPED_WORDS: u32 = 12098;
    pub const G__PENSION_SEVERAL_WORDS: u32 = 12099;
    pub const G__PENSION_COMBINE_WORDS: u32 = 12100;
    pub const G__A_COUNT_FOLLOW_UP: u32 = 12101;
    pub const G__pension_reply: u32 = 12102;
    pub const G__SOMEONE_PUT_THE_PHONE_DOWN: u32 = 12103;
    pub const G__SELLING_WORDS: u32 = 12104;
    pub const G__seller_ignoring_reply: u32 = 12105;
    pub const G__fee_reply: u32 = 12106;
    pub const G__OTHER_FEE_WORDS: u32 = 12107;
    pub const G__CANCEL_FEE_WORDS: u32 = 12108;
    pub const G__LATE_FEE_WORDS: u32 = 12109;
    pub const G__fee_kind_reply: u32 = 12110;
    pub const G__TRIAL_WORDS: u32 = 12111;
    pub const G__DELIVERY_FEE_WORDS: u32 = 12112;
    pub const G__NEVER_HAPPENED_WORDS: u32 = 12113;
    pub const G__renewed_reply: u32 = 12114;
    pub const G_BROKEN: u32 = 12115;
    pub const G_THINGS: u32 = 12116;
    pub const G_MACHINES: u32 = 12117;
    pub const G__PURCHASE_IN_THE_LINE: u32 = 12118;
    pub const G__not_a_buy_or_repair_choice: u32 = 12119;
    pub const G__A_MACHINE: u32 = 12120;
    pub const G__BUY_OR_MEND: u32 = 12121;
    pub const G__A_CLAIM_AGAINST_A_SELLER: u32 = 12122;
    pub const G__a_machine_that_stopped: u32 = 12123;
    pub const G__RENTED_HOME: u32 = 12124;
    pub const G__FITTED_TO_THE_FLAT: u32 = 12125;
    pub const G__not_the_flats_own_appliance: u32 = 12126;
    pub const G__GRIEVANCE: u32 = 12127;
    pub const G__dentist_grievance: u32 = 12128;
    pub const G__HOLDING_KEPT: u32 = 12129;
    pub const G__HOLDING_WHAT: u32 = 12130;
    pub const G__holding_deposit: u32 = 12131;
    pub const G__MIND_A_TRIED_ON_ITEM: u32 = 12132;
    pub const G__CONDITION_LEAD: u32 = 12133;
    pub const G__which_condition: u32 = 12134;
    pub const G__condition_reply: u32 = 12135;
    pub const G__A_BICYCLE_CABLE: u32 = 12136;
    pub const G__A_REPAIR_ASK: u32 = 12137;
    pub const G__A_SHOP_CLAIM: u32 = 12138;
    pub const G__TOO_LATE: u32 = 12139;
    pub const G__STILL_TIME: u32 = 12140;
    pub const G__change_of_mind_verdict: u32 = 12141;
    pub const G__a_brake_cable_repair_ask: u32 = 12142;
    pub const G__A_WAIT: u32 = 12143;
    pub const G__a_stretch_of_waiting: u32 = 12144;
    pub const G_ENTRIES: u32 = 12145;
}


/// How old the line says the thing is, in months, or None if it does not say.
pub fn _age_in_months(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_i = V::Undef;
    let mut v_word = V::Undef;
    let mut v_before = V::Undef;
    let mut v_count = V::Undef;
    let mut v_digits = V::Undef;
    v_words = { let o1 = rt::get(&v_reading, rt::k(K + 1 /* words */))?; if rt::truthy(&o1) { o1 } else { rt::k(K + 0).clone() } };
    'l3: for x2 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w4 = x2;
        let u4 = rt::unpack(&w4, 2)?;
        v_i = u4[0].clone();
        v_word = u4[1].clone();
        if !rt::contains(rt::k(K + 2), &v_word)? {
            continue 'l3;
        }
        v_before = if rt::truthy(&v_i) { rt::index(&v_words, &rt::sub(&v_i, &V::Int(1))?)? } else { rt::k(K + 3 /*  */).clone() };
        v_count = rt::get(&rt::g(n::G__AGE_COUNTS), &v_before)?;
        if rt::is_none(&v_count) {
            v_digits = rt::join(rt::k(K + 3 /*  */), { let mut l5: Vec<V> = Vec::new();
            for x6 in rt::iter(&v_before)? {
            let v_ch = x6;
            if !rt::truthy(&rt::method(&v_ch, "isdigit", &[], &[])?) { continue; }
            l5.push(v_ch.clone());
            }
l5 })?;
            v_count = if rt::truthy(&v_digits) { rt::b(B::int, &[v_digits.clone()], &[])? } else { V::None };
        }
        if rt::is_none(&v_count) {
            continue 'l3;
        }
        return Ok(if (rt::truthy(&rt::method(&v_word, "startswith", &[rt::k(K + 4 /* yr */).clone()], &[])?) || rt::truthy(&rt::method(&v_word, "startswith", &[rt::k(K + 5 /* year */).clone()], &[])?)) { rt::mul(&v_count, &V::Int(12))? } else { v_count.clone() });
    }
    return Ok(V::None);
}
static SIG__age_in_months: rt::Sig = rt::Sig { name: "_age_in_months", params: &["reading"], positional: 1, vararg: false, kwarg: false };

/// Whether the line is asking whether a figure they have is a normal one.
///
/// The overpayment row is keyed on a mistake word beside a payee, and its mistake words include
/// `too much` and `twice`, which are also how people ask whether a price is high or how often
/// something is done. A judgement on a figure is the price reader's question - it answers with
/// the usual range for the thing - so this row stands down for it. A statement of the mistake
/// is not this shape: "i paid the plumber too much" has no figure being judged and keeps the
/// card, which is the line the row was written for.
pub fn _not_a_figure_judged(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::join(rt::k(K + 6 /*   */), { let mut l7: Vec<V> = Vec::new();
    for x8 in rt::iter(&{ let o9 = rt::get(&{ let o11 = v_understood.clone(); if rt::truthy(&o11) { o11 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* words */))?; if rt::truthy(&o9) { o9 } else { rt::k(K + 0).clone() } })? {
    let v_one = x8;
    l7.push(rt::str(&v_one));
    }
l7 })?)?;
    if !rt::truthy(&v_text) {
        v_text = rt::str(&{ let o15 = rt::get(&{ let o17 = v_understood.clone(); if rt::truthy(&o17) { o17 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o15) { o15 } else { { let o12 = rt::get(&{ let o14 = v_understood.clone(); if rt::truthy(&o14) { o14 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o12) { o12 } else { rt::k(K + 3 /*  */).clone() } } } });
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__A_FIGURE_JUDGED), "search", &[v_text.clone()], &[])?)));
}
static SIG__not_a_figure_judged: rt::Sig = rt::Sig { name: "_not_a_figure_judged", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Whether the mark is the delivery's rather than a fault found later.
///
/// `scratch`, `dented` and `chipped` sit in BROKEN beside `damaged`, because a mark that came
/// with the thing is the shop's complaint either way. Which card answers it is the difference
/// between a note on the delivery note and the six-month reversal: "my sofa arrived with a
/// scratch" wants the first, "my sofa is scratched" is a fault like any other. The arrival word
/// is what tells them apart, so a line with both hands the ladder back.
pub fn _a_mark_that_came_with_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::join(rt::k(K + 6 /*   */), { let mut l18: Vec<V> = Vec::new();
    for x19 in rt::iter(&{ let o20 = rt::get(&{ let o22 = v_understood.clone(); if rt::truthy(&o22) { o22 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* words */))?; if rt::truthy(&o20) { o20 } else { rt::k(K + 0).clone() } })? {
    let v_one = x19;
    l18.push(rt::str(&v_one));
    }
l18 })?)?;
    if !rt::truthy(&v_text) {
        v_text = rt::lower(&rt::str(&{ let o26 = rt::get(&{ let o28 = v_understood.clone(); if rt::truthy(&o28) { o28 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o26) { o26 } else { { let o23 = rt::get(&{ let o25 = v_understood.clone(); if rt::truthy(&o25) { o25 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o23) { o23 } else { rt::k(K + 3 /*  */).clone() } } } }))?;
    }
    return Ok(V::Bool(!(rt::truthy(&rt::method(&rt::g(n::G__IT_ARRIVED), "search", &[v_text.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__A_MARK_THAT_CAME_WITH_IT), "search", &[v_text.clone()], &[])?))));
}
static SIG__a_mark_that_came_with_it: rt::Sig = rt::Sig { name: "_a_mark_that_came_with_it", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Whether a line with a stain in it is about the thing being bought rather than cleaned.
///
/// "stained" sits beside "damaged" and "scratched" in BROKEN because a mark that came with the
/// thing is the same complaint as a phone that will not switch on. On its own, though, the word
/// is just as often a housekeeping question - "there is a stain on my sofa", "how do i get a
/// stain out of a mattress", "my shoes are stained" - and the ladder's answer ("take it back to
/// the shop and say you are rejecting it") is nonsense for a sofa somebody has had a year. The
/// two are told apart by whether the line says the thing is new, has just come, or is going
/// back, so the row asks this first. A line with no stain in it is not this guard's business.
pub fn _a_stain_a_shop_answers_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::join(rt::k(K + 6 /*   */), { let mut l29: Vec<V> = Vec::new();
    for x30 in rt::iter(&{ let o31 = rt::get(&{ let o33 = v_understood.clone(); if rt::truthy(&o33) { o33 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* words */))?; if rt::truthy(&o31) { o31 } else { rt::k(K + 0).clone() } })? {
    let v_one = x30;
    l29.push(rt::str(&v_one));
    }
l29 })?)?;
    if !rt::truthy(&v_text) {
        v_text = rt::lower(&rt::str(&{ let o37 = rt::get(&{ let o39 = v_understood.clone(); if rt::truthy(&o39) { o39 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o37) { o37 } else { { let o34 = rt::get(&{ let o36 = v_understood.clone(); if rt::truthy(&o36) { o36 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o34) { o34 } else { rt::k(K + 3 /*  */).clone() } } } }))?;
    }
    if !rt::truthy(&rt::method(&rt::g(n::G__A_MARK_ON_ANYTHING), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__A_BUYING_LINE), "search", &[v_text.clone()], &[])?)));
}
static SIG__a_stain_a_shop_answers_for: rt::Sig = rt::Sig { name: "_a_stain_a_shop_answers_for", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False for a blame with no shop and no thing in it: that is not a sale yet.
pub fn _the_shop_or_the_thing_is_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::join(rt::k(K + 6 /*   */), { let mut l40: Vec<V> = Vec::new();
    for x41 in rt::iter(&{ let o42 = rt::get(&{ let o44 = v_understood.clone(); if rt::truthy(&o44) { o44 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* words */))?; if rt::truthy(&o42) { o42 } else { rt::k(K + 0).clone() } })? {
    let v_one = x41;
    l40.push(rt::str(&v_one));
    }
l40 })?)?;
    if !rt::truthy(&v_text) {
        v_text = rt::lower(&rt::str(&{ let o48 = rt::get(&{ let o50 = v_understood.clone(); if rt::truthy(&o50) { o50 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o48) { o48 } else { { let o45 = rt::get(&{ let o47 = v_understood.clone(); if rt::truthy(&o47) { o47 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o45) { o45 } else { rt::k(K + 3 /*  */).clone() } } } }))?;
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__A_A_SHOP_OR_A_THING), "search", &[v_text.clone()], &[])?)));
}
static SIG__the_shop_or_the_thing_is_named: rt::Sig = rt::Sig { name: "_the_shop_or_the_thing_is_named", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False for a how-to that says nothing about buying, selling or the rights.
pub fn _not_a_how_to_about_their_own_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::join(rt::k(K + 6 /*   */), { let mut l51: Vec<V> = Vec::new();
    for x52 in rt::iter(&{ let o53 = rt::get(&{ let o55 = v_understood.clone(); if rt::truthy(&o55) { o55 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* words */))?; if rt::truthy(&o53) { o53 } else { rt::k(K + 0).clone() } })? {
    let v_one = x52;
    l51.push(rt::str(&v_one));
    }
l51 })?)?;
    if !rt::truthy(&v_text) {
        v_text = rt::lower(&rt::str(&{ let o59 = rt::get(&{ let o61 = v_understood.clone(); if rt::truthy(&o61) { o61 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o59) { o59 } else { { let o56 = rt::get(&{ let o58 = v_understood.clone(); if rt::truthy(&o58) { o58 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o56) { o56 } else { rt::k(K + 3 /*  */).clone() } } } }))?;
    }
    if !rt::truthy(&rt::method(&rt::g(n::G__A_HOW_TO_ASK), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__A_BUYING_LINE), "search", &[v_text.clone()], &[])?)));
}
static SIG__not_a_how_to_about_their_own_thing: rt::Sig = rt::Sig { name: "_not_a_how_to_about_their_own_thing", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the deposit is a savings goal rather than a payment already made.
pub fn _not_saving_for_a_deposit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::join(rt::k(K + 6 /*   */), { let mut l62: Vec<V> = Vec::new();
    for x63 in rt::iter(&{ let o64 = rt::get(&{ let o66 = v_understood.clone(); if rt::truthy(&o66) { o66 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* words */))?; if rt::truthy(&o64) { o64 } else { rt::k(K + 0).clone() } })? {
    let v_one = x63;
    l62.push(rt::str(&v_one));
    }
l62 })?)?;
    if !rt::truthy(&v_text) {
        v_text = rt::lower(&rt::str(&{ let o70 = rt::get(&{ let o72 = v_understood.clone(); if rt::truthy(&o72) { o72 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o70) { o70 } else { { let o67 = rt::get(&{ let o69 = v_understood.clone(); if rt::truthy(&o69) { o69 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o67) { o67 } else { rt::k(K + 3 /*  */).clone() } } } }))?;
    }
    if !rt::truthy(&rt::method(&rt::g(n::G__A_SAVING_ACT), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__A_DEPOSIT_PAID), "search", &[v_text.clone()], &[])?)));
}
static SIG__not_saving_for_a_deposit: rt::Sig = rt::Sig { name: "_not_saving_for_a_deposit", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the line is deciding whether to mend the thing or buy a new one.
pub fn _not_a_repair_or_replace_decision(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::join(rt::k(K + 6 /*   */), { let mut l73: Vec<V> = Vec::new();
    for x74 in rt::iter(&{ let o75 = rt::get(&{ let o77 = v_understood.clone(); if rt::truthy(&o77) { o77 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* words */))?; if rt::truthy(&o75) { o75 } else { rt::k(K + 0).clone() } })? {
    let v_one = x74;
    l73.push(rt::str(&v_one));
    }
l73 })?)?;
    if !rt::truthy(&v_text) {
        v_text = rt::lower(&rt::str(&{ let o81 = rt::get(&{ let o83 = v_understood.clone(); if rt::truthy(&o83) { o83 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o81) { o81 } else { { let o78 = rt::get(&{ let o80 = v_understood.clone(); if rt::truthy(&o80) { o80 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o78) { o78 } else { rt::k(K + 3 /*  */).clone() } } } }))?;
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__A_REPAIR_OR_REPLACE), "search", &[v_text.clone()], &[])?)));
}
static SIG__not_a_repair_or_replace_decision: rt::Sig = rt::Sig { name: "_not_a_repair_or_replace_decision", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when an old machine in the house is being weighed up for repair or replacement.
pub fn _not_an_old_machines_repair_decision(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    if rt::truthy(&self::_not_a_repair_or_replace_decision(&[v_understood.clone()])?) {
        return Ok(V::Bool(true));
    }
    v_text = rt::lower(&rt::join(rt::k(K + 6 /*   */), { let mut l84: Vec<V> = Vec::new();
    for x85 in rt::iter(&{ let o86 = rt::get(&{ let o88 = v_understood.clone(); if rt::truthy(&o88) { o88 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* words */))?; if rt::truthy(&o86) { o86 } else { rt::k(K + 0).clone() } })? {
    let v_one = x85;
    l84.push(rt::str(&v_one));
    }
l84 })?)?;
    if !rt::truthy(&v_text) {
        v_text = rt::lower(&rt::str(&{ let o92 = rt::get(&{ let o94 = v_understood.clone(); if rt::truthy(&o94) { o94 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o92) { o92 } else { { let o89 = rt::get(&{ let o91 = v_understood.clone(); if rt::truthy(&o91) { o91 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o89) { o89 } else { rt::k(K + 3 /*  */).clone() } } } }))?;
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_CLAIM_ON_IT), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__A_MACHINE_THAT_WEARS_OUT), "search", &[v_text.clone()], &[])?)));
}
static SIG__not_an_old_machines_repair_decision: rt::Sig = rt::Sig { name: "_not_an_old_machines_repair_decision", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Whether the line names something a booking is taken for, rather than money held on a home.
///
/// "can i get my deposit back" was this row's while it keyed "deposit" and "back" alone, and the
/// answer - cancel in writing, the notice they set - is nonsense for a landlord. The tenancy
/// answer is the right one there, and it is a different row.
pub fn _a_place_that_takes_bookings(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::join(rt::k(K + 6 /*   */), { let mut l95: Vec<V> = Vec::new();
    for x96 in rt::iter(&{ let o97 = rt::get(&{ let o99 = v_understood.clone(); if rt::truthy(&o99) { o99 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* words */))?; if rt::truthy(&o97) { o97 } else { rt::k(K + 0).clone() } })? {
    let v_one = x96;
    l95.push(rt::str(&v_one));
    }
l95 })?)?;
    if !rt::truthy(&v_text) {
        v_text = rt::lower(&rt::str(&{ let o103 = rt::get(&{ let o105 = v_understood.clone(); if rt::truthy(&o105) { o105 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o103) { o103 } else { { let o100 = rt::get(&{ let o102 = v_understood.clone(); if rt::truthy(&o102) { o102 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o100) { o100 } else { rt::k(K + 3 /*  */).clone() } } } }))?;
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__A_PLACE_THAT_TAKES_BOOKINGS), "search", &[v_text.clone()], &[])?)));
}
static SIG__a_place_that_takes_bookings: rt::Sig = rt::Sig { name: "_a_place_that_takes_bookings", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Whether the line is about the place calling the booking off rather than the person.
///
/// "i need to cancel my booking" and "i forgot to cancel my booking" were both told "if they
/// cancel, the deposit comes back", which answers a question the person had not asked. The row
/// answers the other direction, so a line where the person is the one cancelling stands it down.
pub fn _they_are_the_ones_cancelling(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::join(rt::k(K + 6 /*   */), { let mut l106: Vec<V> = Vec::new();
    for x107 in rt::iter(&{ let o108 = rt::get(&{ let o110 = v_understood.clone(); if rt::truthy(&o110) { o110 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* words */))?; if rt::truthy(&o108) { o108 } else { rt::k(K + 0).clone() } })? {
    let v_one = x107;
    l106.push(rt::str(&v_one));
    }
l106 })?)?;
    if !rt::truthy(&v_text) {
        v_text = rt::lower(&rt::str(&{ let o114 = rt::get(&{ let o116 = v_understood.clone(); if rt::truthy(&o116) { o116 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o114) { o114 } else { { let o111 = rt::get(&{ let o113 = v_understood.clone(); if rt::truthy(&o113) { o113 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o111) { o111 } else { rt::k(K + 3 /*  */).clone() } } } }))?;
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__I_AM_THE_ONE_CANCELLING), "search", &[v_text.clone()], &[])?)));
}
static SIG__they_are_the_ones_cancelling: rt::Sig = rt::Sig { name: "_they_are_the_ones_cancelling", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the line's dying phrase is a habit the person gave up instead.
///
/// Read off the whole line, because neither word decides on its own: "gave up" is a machine
/// dying, "gave up smoking" is a person quitting, and the word after the phrase says which.
pub fn _the_device_gave_up(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_text = V::Undef;
    let mut v_hit = V::Undef;
    let mut v_after = V::Undef;
    let mut v_object_word = V::Undef;
    v_words = V::list({ let mut l117: Vec<V> = Vec::new();
    for x118 in rt::iter(&{ let o119 = rt::get(&{ let o121 = v_understood.clone(); if rt::truthy(&o121) { o121 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* words */))?; if rt::truthy(&o119) { o119 } else { rt::k(K + 0).clone() } })? {
    let v_one = x118;
    l117.push(rt::lower(&rt::str(&v_one))?);
    }
l117 });
    if !rt::truthy(&v_words) {
        v_text = rt::str(&{ let o125 = rt::get(&{ let o127 = v_understood.clone(); if rt::truthy(&o127) { o127 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o125) { o125 } else { { let o122 = rt::get(&{ let o124 = v_understood.clone(); if rt::truthy(&o124) { o124 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o122) { o122 } else { rt::k(K + 3 /*  */).clone() } } } });
        v_words = rt::split(&rt::lower(&v_text)?)?;
    }
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(true));
    }
    if { let mut r128 = false;
    'g128: for x129 in rt::iter(&v_words)? {
    let v_word = x129;
    if rt::contains(&rt::g(n::G_THINGS), &v_word)? { r128 = true; break 'g128; }
    }
r128 } {
        return Ok(V::Bool(true));
    }
    v_hit = rt::method(&rt::g(n::G__GIVES_UP), "search", &[rt::method(rt::k(K + 6 /*   */), "join", &[v_words.clone()], &[])?], &[])?;
    if rt::is_none(&v_hit) {
        return Ok(V::Bool(true));
    }
    v_after = rt::split(&rt::slice(&rt::method(rt::k(K + 6 /*   */), "join", &[v_words.clone()], &[])?, &rt::method(&v_hit, "end", &[], &[])?, &V::None, &V::None)?)?;
    'l130: loop {
        if !(rt::truthy(&v_after) && rt::contains(&rt::g(n::G__BEFORE_THE_OBJECT), &rt::index(&v_after, &V::Int(0))?)?) { break 'l130; }
        let _ = rt::method(&v_after, "pop", &[V::Int(0)], &[])?;
    }
    if !rt::truthy(&v_after) {
        return Ok(V::Bool(true));
    }
    v_object_word = rt::index(&v_after, &V::Int(0))?;
    if rt::eq_str(&v_object_word, "ghost") {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&v_object_word, "endswith", &[rt::k(K + 10 /* ing */).clone()], &[])?) && rt::gt(&V::int(rt::len(&v_object_word)?), &V::Int(4))?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::contains(&rt::g(n::G__WHAT_PEOPLE_QUIT), &v_object_word)?));
}
static SIG__the_device_gave_up: rt::Sig = rt::Sig { name: "_the_device_gave_up", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The guards on the faulty-goods entry: any one of them hands the line back.
pub fn _not_a_kitchen_or_a_stopped_machine(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok({ let o138 = self::_not_a_kitchen_ask(&[v_understood.clone()])?; if !rt::truthy(&o138) { o138 } else { { let o137 = self::_a_machine_that_stopped(&[v_understood.clone()])?; if !rt::truthy(&o137) { o137 } else { { let o136 = self::_the_device_gave_up(&[v_understood.clone()])?; if !rt::truthy(&o136) { o136 } else { { let o135 = self::_a_stain_a_shop_answers_for(&[v_understood.clone()])?; if !rt::truthy(&o135) { o135 } else { { let o134 = self::_not_the_flats_own_appliance(&[v_understood.clone()])?; if !rt::truthy(&o134) { o134 } else { { let o133 = self::_a_mark_that_came_with_it(&[v_understood.clone()])?; if !rt::truthy(&o133) { o133 } else { { let o132 = self::_not_a_how_to_about_their_own_thing(&[v_understood.clone()])?; if !rt::truthy(&o132) { o132 } else { { let o131 = self::_not_a_repair_or_replace_decision(&[v_understood.clone()])?; if !rt::truthy(&o131) { o131 } else { self::_a_brake_cable_repair_ask(&[v_understood.clone()])? } } } } } } } } } } } } } } } });
}
static SIG__not_a_kitchen_or_a_stopped_machine: rt::Sig = rt::Sig { name: "_not_a_kitchen_or_a_stopped_machine", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Whether a bad-room line is a room that came with a booking.
pub fn _a_hotel_room_or_no_home(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::join(rt::k(K + 6 /*   */), { let mut l139: Vec<V> = Vec::new();
    for x140 in rt::iter(&{ let o141 = rt::get(&{ let o143 = v_understood.clone(); if rt::truthy(&o143) { o143 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* words */))?; if rt::truthy(&o141) { o141 } else { rt::k(K + 0).clone() } })? {
    let v_one = x140;
    l139.push(rt::str(&v_one));
    }
l139 })?)?;
    if !rt::truthy(&v_text) {
        v_text = rt::lower(&rt::str(&{ let o147 = rt::get(&{ let o149 = v_understood.clone(); if rt::truthy(&o149) { o149 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o147) { o147 } else { { let o144 = rt::get(&{ let o146 = v_understood.clone(); if rt::truthy(&o146) { o146 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o144) { o144 } else { rt::k(K + 3 /*  */).clone() } } } }))?;
    }
    if { let mut r150 = false;
    'g150: for x151 in rt::iter(rt::k(K + 11))? {
    let v_phrase = x151;
    if rt::contains(&v_text, &v_phrase)? { r150 = true; break 'g150; }
    }
r150 } {
        return Ok(V::Bool(false));
    }
    if { let mut r152 = false;
    'g152: for x153 in rt::iter(&rt::g(n::G_HOTEL_ROOM_WORDS))? {
    let v_phrase = x153;
    if rt::contains(&v_text, &v_phrase)? { r152 = true; break 'g152; }
    }
r152 } {
        return Ok(V::Bool(true));
    }
    if { let mut r154 = false;
    'g154: for x155 in rt::iter(&rt::g(n::G_HOME_ROOM_WORDS))? {
    let v_phrase = x155;
    if rt::contains(&v_text, &v_phrase)? { r154 = true; break 'g154; }
    }
r154 } {
        return Ok(V::Bool(false));
    }
    if ({ let mut r156 = false;
    'g156: for x157 in rt::iter(&rt::g(n::G__A_DAMP))? {
    let v_word = x157;
    if rt::contains(&v_text, &v_word)? { r156 = true; break 'g156; }
    }
r156 } && { let mut r158 = false;
    'g158: for x159 in rt::iter(&rt::g(n::G__A_FIX))? {
    let v_word = x159;
    if rt::contains(&v_text, &v_word)? { r158 = true; break 'g158; }
    }
r158 }) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__a_hotel_room_or_no_home: rt::Sig = rt::Sig { name: "_a_hotel_room_or_no_home", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the line is about the fridge being warm rather than the food in it.
///
/// Unless it also asks who pays for the food: that is this row's question even when the fridge
/// is the thing that is warm.
pub fn _not_the_fridge_asking_why(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::join(rt::k(K + 6 /*   */), { let mut l160: Vec<V> = Vec::new();
    for x161 in rt::iter(&{ let o162 = rt::get(&{ let o164 = v_understood.clone(); if rt::truthy(&o164) { o164 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* words */))?; if rt::truthy(&o162) { o162 } else { rt::k(K + 0).clone() } })? {
    let v_one = x161;
    l160.push(rt::str(&v_one));
    }
l160 })?)?;
    if !rt::truthy(&v_text) {
        v_text = rt::lower(&rt::str(&{ let o168 = rt::get(&{ let o170 = v_understood.clone(); if rt::truthy(&o170) { o170 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o168) { o168 } else { { let o165 = rt::get(&{ let o167 = v_understood.clone(); if rt::truthy(&o167) { o167 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o165) { o165 } else { rt::k(K + 3 /*  */).clone() } } } }))?;
    }
    if { let mut r171 = false;
    'g171: for x172 in rt::iter(&rt::g(n::G_THE_MONEY))? {
    let v_phrase = x172;
    if rt::contains(&v_text, &v_phrase)? { r171 = true; break 'g171; }
    }
r171 } {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__FOOD_NAMED), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__APPLIANCE_TROUBLE), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!{ let mut r173 = false;
    'g173: for x174 in rt::iter(&rt::g(n::G_FRIDGE_IS_THE_QUESTION))? {
    let v_phrase = x174;
    if rt::contains(&v_text, &v_phrase)? { r173 = true; break 'g173; }
    }
r173 }));
}
static SIG__not_the_fridge_asking_why: rt::Sig = rt::Sig { name: "_not_the_fridge_asking_why", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Whether this is the refund answer rather than the what-can-i-cook-now answer.
///
/// The kitchen answer is written for a person whose appliance has gone and who still has to
/// eat or bake, and it is the better reply to "i want to bake a cake but my oven is broken" -
/// which was getting the refund ladder, because an oven that has broken is an oven the kitchen
/// has not got. A line that asks about the money is not one it answers, so the ladder keeps
/// every right question and hands back only the cooking ones.
pub fn _not_a_kitchen_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    let _ = rt::import_from(crate::knowledge::cooking::ID, "without")?;
    v_text = rt::lower(&rt::join(rt::k(K + 6 /*   */), { let mut l175: Vec<V> = Vec::new();
    for x176 in rt::iter(&{ let o177 = rt::get(&{ let o179 = v_understood.clone(); if rt::truthy(&o179) { o179 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* words */))?; if rt::truthy(&o177) { o177 } else { rt::k(K + 0).clone() } })? {
    let v_one = x176;
    l175.push(rt::str(&v_one));
    }
l175 })?)?;
    if !rt::truthy(&v_text) {
        v_text = rt::lower(&rt::str(&{ let o183 = rt::get(&{ let o185 = v_understood.clone(); if rt::truthy(&o185) { o185 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o183) { o183 } else { { let o180 = rt::get(&{ let o182 = v_understood.clone(); if rt::truthy(&o182) { o182 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o180) { o180 } else { rt::k(K + 3 /*  */).clone() } } } }))?;
    }
    if { let mut r186 = false;
    'g186: for x187 in rt::iter(&rt::g(n::G_KITCHEN_QUIET))? {
    let v_phrase = x187;
    if rt::contains(&v_text, &v_phrase)? { r186 = true; break 'g186; }
    }
r186 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::truthy(&rt::strip(&{ let o188 = crate::knowledge::cooking::without(&[v_understood.clone()])?; if rt::truthy(&o188) { o188 } else { rt::k(K + 3 /*  */).clone() } })?)));
}
static SIG__not_a_kitchen_ask: rt::Sig = rt::Sig { name: "_not_a_kitchen_ask", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The refund ladder, with the six-month reversal only while it is still the rule.
pub fn faulty_goods_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_months = V::Undef;
    v_months = self::_age_in_months(&[v_reading.clone()])?;
    if (!rt::is_none(&v_months) && rt::gt(&v_months, &V::Int(6))?) {
        return Ok(rt::add(&rt::g(n::G_FAULTY_REPLY), &rt::g(n::G_SIX_MONTH_PASSED))?);
    }
    return Ok(rt::add(&rt::g(n::G_FAULTY_REPLY), &rt::g(n::G_SIX_MONTH_REVERSAL))?);
}
static SIG_faulty_goods_reply: rt::Sig = rt::Sig { name: "faulty_goods_reply", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// Whether the leave here is booked with an employer rather than a travel company.
pub fn _the_employer_is_who_stopped_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_word = V::Undef;
    if rt::isa(&v_understood, &[B::dict]) {
        v_text = rt::join(rt::k(K + 6 /*   */), { let mut l189: Vec<V> = Vec::new();
        for x190 in rt::iter(&V::tuple(vec![rt::get(&v_understood, rt::k(K + 8 /* clean */))?, rt::get(&v_understood, rt::k(K + 7 /* text */))?, rt::get(&v_understood, rt::k(K + 12 /* raw */))?, rt::join(rt::k(K + 6 /*   */), { let mut l191: Vec<V> = Vec::new();
        for x192 in rt::iter(&{ let o193 = rt::get(&v_understood, rt::k(K + 1 /* words */))?; if rt::truthy(&o193) { o193 } else { rt::k(K + 0).clone() } })? {
        let v_word = x192;
        l191.push(rt::str(&v_word));
        }
l191 })?]))? {
        let v_one = x190;
        l189.push(rt::str(&v_one));
        }
l189 })?;
    } else {
        v_text = rt::str(&{ let o194 = v_understood.clone(); if rt::truthy(&o194) { o194 } else { rt::k(K + 3 /*  */).clone() } });
    }
    v_text = rt::add(&rt::add(rt::k(K + 6 /*   */), &rt::method(rt::k(K + 6 /*   */), "join", &[rt::split(&rt::method(&rt::method(&rt::lower(&v_text)?, "replace", &[rt::k(K + 13 /* ' */).clone(), rt::k(K + 3 /*  */).clone()], &[])?, "replace", &[rt::k(K + 14 /* , */).clone(), rt::k(K + 6 /*   */).clone()], &[])?)?], &[])?)?, rt::k(K + 6 /*   */))?;
    'l196: for x195 in rt::iter(rt::k(K + 15))? {
        v_word = x195;
        if rt::contains(&v_text, &rt::rem(rt::k(K + 16 /*  %s  */), &v_word)?)? {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool({ let mut r197 = false;
    'g197: for x198 in rt::iter(&rt::g(n::G_EMPLOYER_WORDS))? {
    let v_word = x198;
    if rt::contains(&v_text, &rt::rem(rt::k(K + 16 /*  %s  */), &v_word)?)? { r197 = true; break 'g197; }
    }
r197 }));
}
static SIG__the_employer_is_who_stopped_it: rt::Sig = rt::Sig { name: "_the_employer_is_who_stopped_it", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the line is the notice the tenant writes, which is the leaving-letter row.
pub fn _the_notice_is_theirs_to_give(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(true));
    }
    v_text = rt::str(&{ let o200 = rt::get(&v_understood, rt::k(K + 8 /* clean */))?; if rt::truthy(&o200) { o200 } else { { let o199 = rt::get(&v_understood, rt::k(K + 7 /* text */))?; if rt::truthy(&o199) { o199 } else { rt::k(K + 3 /*  */).clone() } } } });
    return Ok(V::Bool(!(rt::truthy(&rt::method(&rt::g(n::G__THE_NOTICE_IS_GIVEN), "search", &[v_text.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__NAMES_THE_LANDLORD), "search", &[v_text.clone()], &[])?))));
}
static SIG__the_notice_is_theirs_to_give: rt::Sig = rt::Sig { name: "_the_notice_is_theirs_to_give", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when it is leave from work: the work rows answer that one.
pub fn _not_a_leave_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(V::Bool(!rt::truthy(&self::_the_employer_is_who_stopped_it(&[v_understood.clone()])?)));
}
static SIG__not_a_leave_question: rt::Sig = rt::Sig { name: "_not_a_leave_question", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Whether the airline's baggage desk is the right place to send this bag.
///
/// It answers a bag that was on a plane: the line says travel, or it says a bag is gone (lost,
/// missing, never arrived), or the thing named is "baggage" or "luggage", which are travel
/// words themselves. A bag that has broken at home keeps its own answer, because a zip that
/// went in a doorway is not a PIR reference.
pub fn _a_bag_at_the_airport(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::join(rt::k(K + 6 /*   */), { let mut l201: Vec<V> = Vec::new();
    for x202 in rt::iter(&{ let o203 = rt::get(&{ let o205 = v_understood.clone(); if rt::truthy(&o205) { o205 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* words */))?; if rt::truthy(&o203) { o203 } else { rt::k(K + 0).clone() } })? {
    let v_one = x202;
    l201.push(rt::str(&v_one));
    }
l201 })?)?;
    if !rt::truthy(&v_text) {
        v_text = rt::lower(&rt::str(&{ let o209 = rt::get(&{ let o211 = v_understood.clone(); if rt::truthy(&o211) { o211 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o209) { o209 } else { { let o206 = rt::get(&{ let o208 = v_understood.clone(); if rt::truthy(&o208) { o208 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o206) { o206 } else { rt::k(K + 3 /*  */).clone() } } } }))?;
    }
    v_text = rt::add(&rt::add(rt::k(K + 6 /*   */), &rt::method(rt::k(K + 6 /*   */), "join", &[rt::split(&rt::method(&rt::method(&v_text, "replace", &[rt::k(K + 14 /* , */).clone(), rt::k(K + 6 /*   */).clone()], &[])?, "replace", &[rt::k(K + 17 /* . */).clone(), rt::k(K + 6 /*   */).clone()], &[])?)?], &[])?)?, rt::k(K + 6 /*   */))?;
    if { let mut r212 = false;
    'g212: for x213 in rt::iter(&rt::g(n::G_TRAVEL_SAID))? {
    let v_word = x213;
    if rt::contains(&v_text, &rt::rem(rt::k(K + 16 /*  %s  */), &v_word)?)? { r212 = true; break 'g212; }
    }
r212 } {
        return Ok(V::Bool(true));
    }
    if { let mut r214 = false;
    'g214: for x215 in rt::iter(&rt::g(n::G_CAME_OFF_THE_BELT))? {
    let v_phrase = x215;
    if rt::contains(&v_text, &rt::rem(rt::k(K + 16 /*  %s  */), &v_phrase)?)? { r214 = true; break 'g214; }
    }
r214 } {
        return Ok(V::Bool(true));
    }
    if (rt::contains(&v_text, rt::k(K + 18 /* baggage */))? || rt::contains(&v_text, rt::k(K + 19 /* luggage */))?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r216 = false;
    'g216: for x217 in rt::iter(&rt::g(n::G_GONE_MISSING))? {
    let v_word = x217;
    if rt::contains(&v_text, &rt::rem(rt::k(K + 16 /*  %s  */), &v_word)?)? { r216 = true; break 'g216; }
    }
r216 }));
}
static SIG__a_bag_at_the_airport: rt::Sig = rt::Sig { name: "_a_bag_at_the_airport", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Who pays to send it back, unless a flat fee is the question.
///
/// A restocking or handling fee charged on a return is a different sentence from who pays the
/// postage, so a line that names one gets that rule first.
pub fn _return_costs_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = rt::k(K + 3 /*  */).clone();
    if rt::isa(&v_understood, &[B::dict]) {
        v_text = rt::lower(&rt::method(rt::k(K + 6 /*   */), "join", &[V::tuple(vec![rt::str(&{ let o218 = rt::get(&v_understood, rt::k(K + 8 /* clean */))?; if rt::truthy(&o218) { o218 } else { rt::k(K + 3 /*  */).clone() } }), rt::str(&{ let o219 = rt::get(&v_understood, rt::k(K + 7 /* text */))?; if rt::truthy(&o219) { o219 } else { rt::k(K + 3 /*  */).clone() } }), rt::str(&{ let o220 = rt::get(&v_understood, rt::k(K + 12 /* raw */))?; if rt::truthy(&o220) { o220 } else { rt::k(K + 3 /*  */).clone() } }), rt::join(rt::k(K + 6 /*   */), { let mut l221: Vec<V> = Vec::new();
        for x222 in rt::iter(&{ let o223 = rt::get(&v_understood, rt::k(K + 1 /* words */))?; if rt::truthy(&o223) { o223 } else { rt::k(K + 0).clone() } })? {
        let v_w = x222;
        l221.push(rt::str(&v_w));
        }
l221 })?])], &[])?)?;
    }
    if { let mut r224 = false;
    'g224: for x225 in rt::iter(&rt::g(n::G__FLAT_FEE_WORDS))? {
    let v_phrase = x225;
    if rt::contains(&v_text, &v_phrase)? { r224 = true; break 'g224; }
    }
r224 } {
        return Ok(rt::k(K + 20).clone());
    }
    return Ok(rt::k(K + 21).clone());
}
static SIG__return_costs_reply: rt::Sig = rt::Sig { name: "_return_costs_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True unless the only mind in the line is a taste, with nothing bought named beside it.
pub fn _mind_is_about_goods(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::add(&rt::add(rt::k(K + 6 /*   */), &rt::lower(&rt::str(&{ let o229 = rt::get(&{ let o231 = v_understood.clone(); if rt::truthy(&o231) { o231 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o229) { o229 } else { { let o226 = rt::get(&{ let o228 = v_understood.clone(); if rt::truthy(&o228) { o228 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o226) { o226 } else { rt::k(K + 3 /*  */).clone() } } } }))?)?, rt::k(K + 6 /*   */))?;
    if !rt::truthy(&rt::method(&rt::g(n::G__MIND_LIKE), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__A_PURCHASE_TRACE), "search", &[v_text.clone()], &[])?)));
}
static SIG__mind_is_about_goods: rt::Sig = rt::Sig { name: "_mind_is_about_goods", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Goods that are not what they were said to be, in the two shapes people send.
///
/// A fabric or a colour that is not as advertised, and a thing sold as new that was used, a
/// shop's display model or a refurb. Both are misdescription under the same Act, but the first
/// sentence a person needs is different, so the line picks it.
pub fn _described_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = rt::k(K + 3 /*  */).clone();
    if rt::isa(&v_understood, &[B::dict]) {
        v_text = rt::lower(&rt::method(rt::k(K + 6 /*   */), "join", &[V::tuple(vec![rt::str(&{ let o232 = rt::get(&v_understood, rt::k(K + 8 /* clean */))?; if rt::truthy(&o232) { o232 } else { rt::k(K + 3 /*  */).clone() } }), rt::str(&{ let o233 = rt::get(&v_understood, rt::k(K + 7 /* text */))?; if rt::truthy(&o233) { o233 } else { rt::k(K + 3 /*  */).clone() } }), rt::str(&{ let o234 = rt::get(&v_understood, rt::k(K + 12 /* raw */))?; if rt::truthy(&o234) { o234 } else { rt::k(K + 3 /*  */).clone() } })])], &[])?)?;
        let z235 = rt::add(rt::k(K + 6 /*   */), &rt::join(rt::k(K + 6 /*   */), { let mut l236: Vec<V> = Vec::new();
        for x237 in rt::iter(&{ let o238 = rt::get(&v_understood, rt::k(K + 1 /* words */))?; if rt::truthy(&o238) { o238 } else { rt::k(K + 0).clone() } })? {
        let v_w = x237;
        l236.push(rt::lower(&rt::str(&v_w))?);
        }
l236 })?)?;
        rt::iadd(&mut v_text, &z235)?;
    }
    if { let mut r239 = false;
    'g239: for x240 in rt::iter(&rt::g(n::G__WAS_USED_WORDS))? {
    let v_phrase = x240;
    if rt::contains(&v_text, &v_phrase)? { r239 = true; break 'g239; }
    }
r239 } {
        return Ok(rt::k(K + 22).clone());
    }
    return Ok(rt::k(K + 23).clone());
}
static SIG__described_reply: rt::Sig = rt::Sig { name: "_described_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// False when the line's "stock" is a share in a company rather than goods on a shelf.
pub fn _stock_is_not_a_parcel(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(true));
    }
    v_text = rt::lower(&rt::method(rt::k(K + 6 /*   */), "join", &[V::tuple(vec![rt::str(&{ let o241 = rt::get(&v_understood, rt::k(K + 8 /* clean */))?; if rt::truthy(&o241) { o241 } else { rt::k(K + 3 /*  */).clone() } }), rt::str(&{ let o242 = rt::get(&v_understood, rt::k(K + 7 /* text */))?; if rt::truthy(&o242) { o242 } else { rt::k(K + 3 /*  */).clone() } }), rt::str(&{ let o243 = rt::get(&v_understood, rt::k(K + 12 /* raw */))?; if rt::truthy(&o243) { o243 } else { rt::k(K + 3 /*  */).clone() } })])], &[])?)?;
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__A_STAKE_IN_A_COMPANY), "search", &[v_text.clone()], &[])?)));
}
static SIG__stock_is_not_a_parcel: rt::Sig = rt::Sig { name: "_stock_is_not_a_parcel", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Whether the line names what the goods should have been, not just a pronoun and a product.
pub fn _a_description_is_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_text = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(true));
    }
    v_words = V::set({ let mut t244 = rt::Set::default();
    for x245 in rt::iter(&{ let o246 = rt::get(&v_understood, rt::k(K + 1 /* words */))?; if rt::truthy(&o246) { o246 } else { rt::k(K + 0).clone() } })? {
    let v_word = x245;
    let y244 = rt::lower(&rt::str(&v_word))?;
    rt::set_put(&mut t244, y244)?;
    }
t244 });
    if rt::meets(&v_words, &rt::g(n::G__DESCRIBED_WORDS))? {
        return Ok(V::Bool(true));
    }
    v_text = rt::lower(&rt::method(rt::k(K + 6 /*   */), "join", &[V::tuple(vec![rt::str(&{ let o247 = rt::get(&v_understood, rt::k(K + 8 /* clean */))?; if rt::truthy(&o247) { o247 } else { rt::k(K + 3 /*  */).clone() } }), rt::str(&{ let o248 = rt::get(&v_understood, rt::k(K + 7 /* text */))?; if rt::truthy(&o248) { o248 } else { rt::k(K + 3 /*  */).clone() } }), rt::str(&{ let o249 = rt::get(&v_understood, rt::k(K + 12 /* raw */))?; if rt::truthy(&o249) { o249 } else { rt::k(K + 3 /*  */).clone() } }), rt::method(rt::k(K + 6 /*   */), "join", &[v_words.clone()], &[])?])], &[])?)?;
    return Ok(V::Bool({ let mut r250 = false;
    'g250: for x251 in rt::iter(&rt::g(n::G__DESCRIBED_PHRASES))? {
    let v_phrase = x251;
    if rt::contains(&v_text, &v_phrase)? { r250 = true; break 'g250; }
    }
r250 }));
}
static SIG__a_description_is_named: rt::Sig = rt::Sig { name: "_a_description_is_named", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Bringing something back to a shop, with the sale-tag excuse only when they raise it.
///
/// A jumper in the wrong size is the shop's own policy on a change of mind. A shop that says
/// "it was in the sale" is using a tag as a reason, and that needs the one extra sentence.
pub fn _shop_return_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_reply = V::Undef;
    v_text = rt::k(K + 3 /*  */).clone();
    if rt::isa(&v_understood, &[B::dict]) {
        v_text = rt::lower(&rt::method(rt::k(K + 6 /*   */), "join", &[V::tuple(vec![rt::str(&{ let o252 = rt::get(&v_understood, rt::k(K + 8 /* clean */))?; if rt::truthy(&o252) { o252 } else { rt::k(K + 3 /*  */).clone() } }), rt::str(&{ let o253 = rt::get(&v_understood, rt::k(K + 7 /* text */))?; if rt::truthy(&o253) { o253 } else { rt::k(K + 3 /*  */).clone() } }), rt::str(&{ let o254 = rt::get(&v_understood, rt::k(K + 12 /* raw */))?; if rt::truthy(&o254) { o254 } else { rt::k(K + 3 /*  */).clone() } })])], &[])?)?;
        let z255 = rt::add(rt::k(K + 6 /*   */), &rt::join(rt::k(K + 6 /*   */), { let mut l256: Vec<V> = Vec::new();
        for x257 in rt::iter(&{ let o258 = rt::get(&v_understood, rt::k(K + 1 /* words */))?; if rt::truthy(&o258) { o258 } else { rt::k(K + 0).clone() } })? {
        let v_w = x257;
        l256.push(rt::lower(&rt::str(&v_w))?);
        }
l256 })?)?;
        rt::iadd(&mut v_text, &z255)?;
    }
    v_reply = rt::k(K + 24).clone();
    if { let mut r259 = false;
    'g259: for x260 in rt::iter(&rt::g(n::G__SALE_TAG_WORDS))? {
    let v_word = x260;
    if rt::contains(&v_text, &v_word)? { r259 = true; break 'g259; }
    }
r259 } {
        let z261 = rt::k(K + 25).clone();
        rt::iadd(&mut v_reply, &z261)?;
    }
    return Ok(v_reply.clone());
}
static SIG__shop_return_reply: rt::Sig = rt::Sig { name: "_shop_return_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A job done badly, with the sentence that job needs.
///
/// The same entry answers a haircut, a dry cleaner, a repair and a groomer, and what each of
/// those owes is different: a garment is what it costs to replace, a repair is the repairer's
/// bill, an animal is the vet's. A cut or a tattoo cannot be undone, so that kind is told to get
/// a second opinion in writing first.
pub fn _services_ruined_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_words = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_tokens = V::Undef;
    let mut v_phrases = V::Undef;
    let mut v_sentence = V::Undef;
    v_text = rt::k(K + 3 /*  */).clone();
    if rt::isa(&v_understood, &[B::dict]) {
        v_text = rt::lower(&rt::method(rt::k(K + 6 /*   */), "join", &[V::tuple(vec![rt::str(&{ let o262 = rt::get(&v_understood, rt::k(K + 8 /* clean */))?; if rt::truthy(&o262) { o262 } else { rt::k(K + 3 /*  */).clone() } }), rt::str(&{ let o263 = rt::get(&v_understood, rt::k(K + 7 /* text */))?; if rt::truthy(&o263) { o263 } else { rt::k(K + 3 /*  */).clone() } }), rt::str(&{ let o264 = rt::get(&v_understood, rt::k(K + 12 /* raw */))?; if rt::truthy(&o264) { o264 } else { rt::k(K + 3 /*  */).clone() } })])], &[])?)?;
        let z265 = rt::add(rt::k(K + 6 /*   */), &rt::join(rt::k(K + 6 /*   */), { let mut l266: Vec<V> = Vec::new();
        for x267 in rt::iter(&{ let o268 = rt::get(&v_understood, rt::k(K + 1 /* words */))?; if rt::truthy(&o268) { o268 } else { rt::k(K + 0).clone() } })? {
        let v_w = x267;
        l266.push(rt::lower(&rt::str(&v_w))?);
        }
l266 })?)?;
        rt::iadd(&mut v_text, &z265)?;
    }
    v_words = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 26 /* [a-z']+ */).clone(), v_text.clone()], &[])?], &[])?;
    v_reply = rt::k(K + 27).clone();
    'l270: for x269 in rt::iter(&rt::g(n::G__SERVICES_KINDS))? {
        let w271 = x269;
        let u271 = rt::unpack(&w271, 3)?;
        v_tokens = u271[0].clone();
        v_phrases = u271[1].clone();
        v_sentence = u271[2].clone();
        if (rt::meets(&v_words, &rt::b(B::set, &[v_tokens.clone()], &[])?)? || { let mut r272 = false;
        'g272: for x273 in rt::iter(&v_phrases)? {
        let v_phrase = x273;
        if rt::contains(&v_text, &v_phrase)? { r272 = true; break 'g272; }
        }
r272 }) {
            return Ok(rt::add(&rt::add(&v_reply, rt::k(K + 6 /*   */))?, &v_sentence)?);
        }
    }
    if rt::meets(&v_words, &rt::b(B::set, &[rt::g(n::G__SERVICES_HAIR_WORDS)], &[])?)? {
        return Ok(rt::add(&v_reply, rt::k(K + 28))?);
    }
    return Ok(rt::add(&v_reply, rt::k(K + 29))?);
}
static SIG__services_ruined_reply: rt::Sig = rt::Sig { name: "_services_ruined_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A payment that has stopped is not a lost scheme.
///
/// "My pension hasnt been paid" and "how do i trace an old pension" are two different first
/// moves: one is a phone call to the scheme or the payroll, the other is the tracing service.
/// The line picks which comes first rather than opening with the tracer for both. Several old
/// pots covers neither, and has its own first move: the tracer finds them, then a statement
/// from each decides whether any of them is worth leaving alone.
pub fn _pension_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_last = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_words = V::Undef;
    v_text = rt::k(K + 3 /*  */).clone();
    if rt::isa(&v_understood, &[B::dict]) {
        v_text = rt::method(rt::k(K + 6 /*   */), "join", &[V::tuple(vec![rt::str(&{ let o274 = rt::get(&v_understood, rt::k(K + 8 /* clean */))?; if rt::truthy(&o274) { o274 } else { rt::k(K + 3 /*  */).clone() } }), rt::str(&{ let o275 = rt::get(&v_understood, rt::k(K + 7 /* text */))?; if rt::truthy(&o275) { o275 } else { rt::k(K + 3 /*  */).clone() } }), rt::str(&{ let o276 = rt::get(&v_understood, rt::k(K + 12 /* raw */))?; if rt::truthy(&o276) { o276 } else { rt::k(K + 3 /*  */).clone() } })])], &[])?;
        let z277 = rt::add(rt::k(K + 6 /*   */), &rt::join(rt::k(K + 6 /*   */), { let mut l278: Vec<V> = Vec::new();
        for x279 in rt::iter(&{ let o280 = rt::get(&v_understood, rt::k(K + 1 /* words */))?; if rt::truthy(&o280) { o280 } else { rt::k(K + 0).clone() } })? {
        let v_w = x279;
        l278.push(rt::str(&v_w));
        }
l278 })?)?;
        rt::iadd(&mut v_text, &z277)?;
    }
    v_text = rt::lower(&v_text)?;
    if { let mut r281 = false;
    'g281: for x282 in rt::iter(&rt::g(n::G__PENSION_STOPPED_WORDS))? {
    let v_phrase = x282;
    if rt::contains(&v_text, &v_phrase)? { r281 = true; break 'g281; }
    }
r281 } {
        return Ok(rt::k(K + 30).clone());
    }
    v_asked = rt::lower(&rt::join(rt::k(K + 6 /*   */), { let mut l283: Vec<V> = Vec::new();
    for x284 in rt::iter(rt::k(K + 31))? {
    let v_k = x284;
    l283.push(rt::str(&{ let o285 = rt::get(&{ let o287 = v_understood.clone(); if rt::truthy(&o287) { o287 } else { V::dict(rt::Dict::default()) } }, &v_k)?; if rt::truthy(&o285) { o285 } else { rt::k(K + 3 /*  */).clone() } }));
    }
l283 })?)?;
    if rt::truthy(&rt::method(&rt::g(n::G__A_COUNT_FOLLOW_UP), "search", &[v_asked.clone()], &[])?) {
        v_last = rt::k(K + 3 /*  */).clone();
        v_turns = V::list({ let mut l288: Vec<V> = Vec::new();
        for x289 in rt::iter(&{ let o290 = rt::get(&{ let o292 = v_memory.clone(); if rt::truthy(&o292) { o292 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 32 /* turns */))?; if rt::truthy(&o290) { o290 } else { V::list(vec![]) } })? {
        let v_t = x289;
        if !rt::isa(&v_t, &[B::dict]) { continue; }
        l288.push(v_t.clone());
        }
l288 });
        if rt::truthy(&v_turns) {
            v_last = rt::lower(&rt::str(&{ let o293 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 33 /* bot */))?; if rt::truthy(&o293) { o293 } else { rt::k(K + 3 /*  */).clone() } }))?;
        }
        if (rt::contains(&v_last, rt::k(K + 34 /* old pots */))? || rt::contains(&v_last, rt::k(K + 35 /* old pensions */))?) {
            return Ok(rt::k(K + 36).clone());
        }
    }
    v_words = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 26 /* [a-z']+ */).clone(), v_text.clone()], &[])?], &[])?;
    if ({ let mut r294 = false;
    'g294: for x295 in rt::iter(&rt::g(n::G__PENSION_SEVERAL_WORDS))? {
    let v_phrase = x295;
    if rt::contains(&v_text, &v_phrase)? { r294 = true; break 'g294; }
    }
r294 } || rt::meets(&v_words, &rt::g(n::G__PENSION_COMBINE_WORDS))?) {
        return Ok(rt::k(K + 37).clone());
    }
    return Ok(rt::k(K + 38).clone());
}
static SIG__pension_reply: rt::Sig = rt::Sig { name: "_pension_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A seller who will not answer, in a letter or on the phone.
///
/// The same entry answers a shop that ignores emails and a company whose call centre keeps
/// cutting the line: the letter is the step that wins either way, and a phone line needs the
/// call log on top of it.
pub fn _seller_ignoring_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_words = V::Undef;
    v_text = rt::k(K + 3 /*  */).clone();
    if rt::isa(&v_understood, &[B::dict]) {
        v_text = rt::lower(&rt::method(rt::k(K + 6 /*   */), "join", &[V::tuple(vec![rt::str(&{ let o296 = rt::get(&v_understood, rt::k(K + 8 /* clean */))?; if rt::truthy(&o296) { o296 } else { rt::k(K + 3 /*  */).clone() } }), rt::str(&{ let o297 = rt::get(&v_understood, rt::k(K + 7 /* text */))?; if rt::truthy(&o297) { o297 } else { rt::k(K + 3 /*  */).clone() } }), rt::str(&{ let o298 = rt::get(&v_understood, rt::k(K + 12 /* raw */))?; if rt::truthy(&o298) { o298 } else { rt::k(K + 3 /*  */).clone() } })])], &[])?)?;
        let z299 = rt::add(rt::k(K + 6 /*   */), &rt::join(rt::k(K + 6 /*   */), { let mut l300: Vec<V> = Vec::new();
        for x301 in rt::iter(&{ let o302 = rt::get(&v_understood, rt::k(K + 1 /* words */))?; if rt::truthy(&o302) { o302 } else { rt::k(K + 0).clone() } })? {
        let v_w = x301;
        l300.push(rt::lower(&rt::str(&v_w))?);
        }
l300 })?)?;
        rt::iadd(&mut v_text, &z299)?;
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__SOMEONE_PUT_THE_PHONE_DOWN), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__SELLING_WORDS), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_reply = rt::k(K + 39).clone();
    v_words = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 26 /* [a-z']+ */).clone(), v_text.clone()], &[])?], &[])?;
    if (rt::meets(&v_words, &rt::b(B::set, &[rt::g(n::G__PHONE_WORDS)], &[])?)? || rt::contains(&v_text, rt::k(K + 40 /* customer service */))?) {
        let z303 = rt::k(K + 41).clone();
        rt::iadd(&mut v_reply, &z303)?;
    }
    return Ok(v_reply.clone());
}
static SIG__seller_ignoring_reply: rt::Sig = rt::Sig { name: "_seller_ignoring_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A fee sprung at the checkout, or a fee for a booking that never happened.
///
/// Both are the same entry - money taken that was never agreed - but the first move is
/// different: a drip-priced fee is disputed for being hidden, a cancellation or no-show fee is
/// disputed because there was nothing to charge for.
pub fn _fee_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = rt::k(K + 3 /*  */).clone();
    if rt::isa(&v_understood, &[B::dict]) {
        v_text = rt::lower(&rt::method(rt::k(K + 6 /*   */), "join", &[V::tuple(vec![rt::str(&{ let o304 = rt::get(&v_understood, rt::k(K + 8 /* clean */))?; if rt::truthy(&o304) { o304 } else { rt::k(K + 3 /*  */).clone() } }), rt::str(&{ let o305 = rt::get(&v_understood, rt::k(K + 7 /* text */))?; if rt::truthy(&o305) { o305 } else { rt::k(K + 3 /*  */).clone() } }), rt::str(&{ let o306 = rt::get(&v_understood, rt::k(K + 12 /* raw */))?; if rt::truthy(&o306) { o306 } else { rt::k(K + 3 /*  */).clone() } })])], &[])?)?;
        let z307 = rt::add(rt::k(K + 6 /*   */), &rt::join(rt::k(K + 6 /*   */), { let mut l308: Vec<V> = Vec::new();
        for x309 in rt::iter(&{ let o310 = rt::get(&v_understood, rt::k(K + 1 /* words */))?; if rt::truthy(&o310) { o310 } else { rt::k(K + 0).clone() } })? {
        let v_w = x309;
        l308.push(rt::lower(&rt::str(&v_w))?);
        }
l308 })?)?;
        rt::iadd(&mut v_text, &z307)?;
    }
    if { let mut r311 = false;
    'g311: for x312 in rt::iter(&rt::g(n::G__DELIVERY_FEE_WORDS))? {
    let v_phrase = x312;
    if rt::contains(&v_text, &v_phrase)? { r311 = true; break 'g311; }
    }
r311 } {
        return Ok(rt::k(K + 42).clone());
    }
    if { let mut r313 = false;
    'g313: for x314 in rt::iter(&rt::g(n::G__NEVER_HAPPENED_WORDS))? {
    let v_phrase = x314;
    if rt::contains(&v_text, &v_phrase)? { r313 = true; break 'g313; }
    }
r313 } {
        return Ok(rt::k(K + 43).clone());
    }
    return Ok(rt::k(K + 44).clone());
}
static SIG__fee_reply: rt::Sig = rt::Sig { name: "_fee_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The plain ask about a named fee: what it is, whether it comes back, whether it is allowed.
///
/// The same row answers four fees and each has its own first sentence, because "A booking fee is
/// a charge for arranging the booking" is the wrong answer to "what is a late fee".
pub fn _fee_kind_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_article = V::Undef;
    v_text = rt::k(K + 3 /*  */).clone();
    if rt::isa(&v_understood, &[B::dict]) {
        v_text = rt::lower(&rt::method(rt::k(K + 6 /*   */), "join", &[V::tuple(vec![rt::str(&{ let o315 = rt::get(&v_understood, rt::k(K + 8 /* clean */))?; if rt::truthy(&o315) { o315 } else { rt::k(K + 3 /*  */).clone() } }), rt::str(&{ let o316 = rt::get(&v_understood, rt::k(K + 7 /* text */))?; if rt::truthy(&o316) { o316 } else { rt::k(K + 3 /*  */).clone() } }), rt::str(&{ let o317 = rt::get(&v_understood, rt::k(K + 12 /* raw */))?; if rt::truthy(&o317) { o317 } else { rt::k(K + 3 /*  */).clone() } })])], &[])?)?;
        let z318 = rt::add(rt::k(K + 6 /*   */), &rt::join(rt::k(K + 6 /*   */), { let mut l319: Vec<V> = Vec::new();
        for x320 in rt::iter(&{ let o321 = rt::get(&v_understood, rt::k(K + 1 /* words */))?; if rt::truthy(&o321) { o321 } else { rt::k(K + 0).clone() } })? {
        let v_w = x320;
        l319.push(rt::lower(&rt::str(&v_w))?);
        }
l319 })?)?;
        rt::iadd(&mut v_text, &z318)?;
    }
    if { let mut r322 = false;
    'g322: for x323 in rt::iter(&rt::g(n::G__LATE_FEE_WORDS))? {
    let v_phrase = x323;
    if rt::contains(&v_text, &v_phrase)? { r322 = true; break 'g322; }
    }
r322 } {
        return Ok(rt::k(K + 45).clone());
    }
    if { let mut r324 = false;
    'g324: for x325 in rt::iter(&rt::g(n::G__CANCEL_FEE_WORDS))? {
    let v_phrase = x325;
    if rt::contains(&v_text, &v_phrase)? { r324 = true; break 'g324; }
    }
r324 } {
        return Ok(rt::k(K + 46).clone());
    }
    'l327: for x326 in rt::iter(&rt::g(n::G__OTHER_FEE_WORDS))? {
        v_phrase = x326;
        if rt::contains(&v_text, &v_phrase)? {
            v_article = if rt::contains(rt::k(K + 47 /* aeiou */), &rt::index(&v_phrase, &V::Int(0))?)? { rt::k(K + 48 /* an */).clone() } else { rt::k(K + 49 /* a */).clone() };
            return Ok({ let mut s328 = String::new(); rt::push_str(&mut s328, &rt::method(&v_article, "capitalize", &[], &[])?); s328.push_str(" "); rt::push_str(&mut s328, &v_phrase); s328.push_str(" is a charge added on top of the thing you are buying rather than payment for the thing itself, and it has to be inside the total price you are shown before you pay - not added at the last screen. Ask what it covers before you agree to it, and if you were quoted a price without it, ask them to take it off: a fee that was never disclosed is not one you owed, and the card provider can charge it back if they will not refund it."); V::from(s328) });
        }
    }
    if rt::contains(&v_text, rt::k(K + 50 /* cleaning fee */))? {
        return Ok(rt::k(K + 51).clone());
    }
    return Ok(rt::k(K + 52).clone());
}
static SIG__fee_kind_reply: rt::Sig = rt::Sig { name: "_fee_kind_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A renewal nobody warned about, or a payment taken after the person cancelled.
///
/// Both are the same entry: the company kept taking money it should not have. Which of the two
/// a person is asking decides the first thing they can do, so the line picks the opening.
pub fn _renewed_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_text = V::Undef;
    v_words = rt::b(B::set, &[], &[])?;
    if rt::isa(&v_understood, &[B::dict]) {
        v_words = V::set({ let mut t329 = rt::Set::default();
        for x330 in rt::iter(&{ let o331 = rt::get(&v_understood, rt::k(K + 1 /* words */))?; if rt::truthy(&o331) { o331 } else { rt::k(K + 0).clone() } })? {
        let v_w = x330;
        let y329 = rt::lower(&rt::str(&v_w))?;
        rt::set_put(&mut t329, y329)?;
        }
t329 });
        let _ = rt::method(&v_words, "update", &[rt::split(&rt::lower(&rt::str(&{ let o332 = rt::get(&v_understood, rt::k(K + 8 /* clean */))?; if rt::truthy(&o332) { o332 } else { rt::k(K + 3 /*  */).clone() } }))?)?], &[])?;
    }
    v_text = rt::method(rt::k(K + 6 /*   */), "join", &[V::tuple(vec![if rt::isa(&v_understood, &[B::dict]) { rt::str(&{ let o333 = rt::get(&v_understood, rt::k(K + 8 /* clean */))?; if rt::truthy(&o333) { o333 } else { rt::k(K + 3 /*  */).clone() } }) } else { rt::k(K + 3 /*  */).clone() }, rt::join(rt::k(K + 6 /*   */), { let mut l334: Vec<V> = Vec::new();
    for x335 in rt::iter(&if rt::isa(&v_understood, &[B::dict]) { { let o336 = rt::get(&v_understood, rt::k(K + 1 /* words */))?; if rt::truthy(&o336) { o336 } else { rt::k(K + 0).clone() } } } else { rt::k(K + 0).clone() })? {
    let v_w = x335;
    l334.push(rt::lower(&rt::str(&v_w))?);
    }
l334 })?])], &[])?;
    if { let mut r337 = false;
    'g337: for x338 in rt::iter(&rt::g(n::G__TRIAL_WORDS))? {
    let v_phrase = x338;
    if rt::contains(&rt::lower(&v_text)?, &v_phrase)? { r337 = true; break 'g337; }
    }
r337 } {
        return Ok(rt::k(K + 53).clone());
    }
    if rt::meets(&v_words, &rt::b(B::set, &[rt::g(n::G__CANCEL_WORDS)], &[])?)? {
        return Ok(rt::k(K + 54).clone());
    }
    return Ok(rt::k(K + 55).clone());
}
static SIG__renewed_reply: rt::Sig = rt::Sig { name: "_renewed_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// False when the line is deciding what to spend on a machine they already own.
///
/// "should i get a new boiler or repair this one" and "should i replace my old boiler or repair
/// it" were both answered with the 30-day refund ladder, because `repair` and `or` are in the key
/// and no shop, receipt or claim is anywhere in the line: the question is the money rule for a
/// machine that has worn out (`home.py`'s `repair-or-replace`), not a remedy against a seller.
/// A line that does name the shop side keeps this row, so "my boiler broke after a month, can i
/// get a refund or a repair" is still the ladder's.
pub fn _not_a_buy_or_repair_choice(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_reading = V::Undef;
    let mut v_text = V::Undef;
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_text = rt::lower(&rt::join(rt::k(K + 6 /*   */), { let mut l340: Vec<V> = Vec::new();
    for x341 in rt::iter(&{ let o342 = rt::get(&v_reading, rt::k(K + 1 /* words */))?; if rt::truthy(&o342) { o342 } else { rt::k(K + 0).clone() } })? {
    let v_one = x341;
    l340.push(rt::str(&v_one));
    }
l340 })?)?;
    if !rt::truthy(&v_text) {
        v_text = rt::lower(&rt::str(&{ let o344 = rt::get(&v_reading, rt::k(K + 8 /* clean */))?; if rt::truthy(&o344) { o344 } else { { let o343 = rt::get(&v_reading, rt::k(K + 7 /* text */))?; if rt::truthy(&o343) { o343 } else { rt::k(K + 3 /*  */).clone() } } } }))?;
    }
    if (!rt::truthy(&rt::method(&rt::g(n::G__A_MACHINE), "search", &[v_text.clone()], &[])?) || !rt::truthy(&rt::method(&rt::g(n::G__BUY_OR_MEND), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__A_CLAIM_AGAINST_A_SELLER), "search", &[v_text.clone()], &[])?)));
}
static SIG__not_a_buy_or_repair_choice: rt::Sig = rt::Sig { name: "_not_a_buy_or_repair_choice", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False for a machine the line says has stopped, with nothing about buying it in the line.
pub fn _a_machine_that_stopped(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_line = V::Undef;
    v_words = V::list({ let mut l345: Vec<V> = Vec::new();
    for x346 in rt::iter(&{ let o347 = rt::get(&v_reading, rt::k(K + 1 /* words */))?; if rt::truthy(&o347) { o347 } else { rt::k(K + 0).clone() } })? {
    let v_one = x346;
    l345.push(rt::lower(&rt::str(&v_one))?);
    }
l345 });
    v_line = { let o349 = rt::method(rt::k(K + 6 /*   */), "join", &[v_words.clone()], &[])?; if rt::truthy(&o349) { o349 } else { rt::lower(&rt::str(&{ let o348 = rt::get(&v_reading, rt::k(K + 8 /* clean */))?; if rt::truthy(&o348) { o348 } else { rt::k(K + 3 /*  */).clone() } }))? } };
    if !{ let mut r350 = false;
    'g350: for x351 in rt::iter(&rt::g(n::G_MACHINES))? {
    let v_word = x351;
    if rt::contains(&v_line, &v_word)? { r350 = true; break 'g350; }
    }
r350 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r352 = false;
    'g352: for x353 in rt::iter(&v_words)? {
    let v_word = x353;
    if rt::contains(&rt::g(n::G__PURCHASE_IN_THE_LINE), &v_word)? { r352 = true; break 'g352; }
    }
r352 }));
}
static SIG__a_machine_that_stopped: rt::Sig = rt::Sig { name: "_a_machine_that_stopped", params: &["reading"], positional: 1, vararg: false, kwarg: false };

/// False when the thing that broke came with a home the person rents.
pub fn _not_the_flats_own_appliance(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::join(rt::k(K + 6 /*   */), { let mut l354: Vec<V> = Vec::new();
    for x355 in rt::iter(&{ let o356 = rt::get(&{ let o358 = v_understood.clone(); if rt::truthy(&o358) { o358 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* words */))?; if rt::truthy(&o356) { o356 } else { rt::k(K + 0).clone() } })? {
    let v_one = x355;
    l354.push(rt::str(&v_one));
    }
l354 })?)?;
    if !rt::truthy(&v_text) {
        v_text = rt::lower(&rt::str(&{ let o362 = rt::get(&{ let o364 = v_understood.clone(); if rt::truthy(&o364) { o364 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o362) { o362 } else { { let o359 = rt::get(&{ let o361 = v_understood.clone(); if rt::truthy(&o361) { o361 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o359) { o359 } else { rt::k(K + 3 /*  */).clone() } } } }))?;
    }
    if !rt::truthy(&rt::method(&rt::g(n::G__RENTED_HOME), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_BUYING_LINE), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__FITTED_TO_THE_FLAT), "search", &[v_text.clone()], &[])?)));
}
static SIG__not_the_flats_own_appliance: rt::Sig = rt::Sig { name: "_not_the_flats_own_appliance", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line is about the treatment, false when it is about the tooth.
pub fn _dentist_grievance(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o365 = rt::get(&{ let o367 = v_understood.clone(); if rt::truthy(&o367) { o367 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o365) { o365 } else { rt::k(K + 3 /*  */).clone() } }))?;
    return Ok(V::Bool({ let mut r368 = false;
    'g368: for x369 in rt::iter(&rt::g(n::G__GRIEVANCE))? {
    let v_word = x369;
    if rt::contains(&v_said, &v_word)? { r368 = true; break 'g368; }
    }
r368 }));
}
static SIG__dentist_grievance: rt::Sig = rt::Sig { name: "_dentist_grievance", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _holding_deposit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 6 /*   */), &rt::join(rt::k(K + 6 /*   */), { let mut l370: Vec<V> = Vec::new();
    for x371 in rt::iter(rt::k(K + 56))? {
    let v_key = x371;
    l370.push(rt::lower(&rt::str(&{ let o372 = rt::get(&{ let o374 = v_understood.clone(); if rt::truthy(&o374) { o374 } else { V::dict(rt::Dict::default()) } }, &v_key)?; if rt::truthy(&o372) { o372 } else { rt::k(K + 3 /*  */).clone() } }))?);
    }
l370 })?)?, rt::k(K + 6 /*   */))?;
    if { let mut r375 = false;
    'g375: for x376 in rt::iter(rt::k(K + 57))? {
    let v_word = x376;
    if rt::contains(&v_said, &v_word)? { r375 = true; break 'g375; }
    }
r375 } {
        return Ok(rt::g(n::G__HOLDING_KEPT));
    }
    return Ok(rt::g(n::G__HOLDING_WHAT));
}
static SIG__holding_deposit: rt::Sig = rt::Sig { name: "_holding_deposit", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Which condition of a thing the line names: tags, opened, slept, or worn.
pub fn _which_condition(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let v_said = rt::cell(a[0].clone());
    let mut v_words = V::Undef;
    let mut v_has = V::Undef;
    v_words = rt::split(&v_said.get())?;
    v_said.set(rt::rem(rt::k(K + 16 /*  %s  */), &rt::method(rt::k(K + 6 /*   */), "join", &[v_words.clone()], &[])?)?);
    v_has = { static SIG: rt::Sig = rt::Sig { name: "has", params: &[], positional: 0, vararg: true, kwarg: false }; let defaults = vec![]; let v_said = v_said.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_items = a[0].clone();
    return Ok(V::Bool({ let mut r377 = false;
    'g377: for x378 in rt::iter(&v_items)? {
    let v_item = x378;
    if rt::contains(&rt::bound(&v_said.get(), "said")?, &rt::rem(rt::k(K + 16 /*  %s  */), &v_item)?)? { r377 = true; break 'g377; }
    }
r377 }));
}) };
    if (rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 58 /* tag */).clone(), rt::k(K + 59 /* tags */).clone(), rt::k(K + 60 /* label */).clone(), rt::k(K + 61 /* labels */).clone(), rt::k(K + 62 /* tagged */).clone()], &[])?) && rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 63 /* without */).clone(), rt::k(K + 64 /* no */).clone(), rt::k(K + 65 /* missing */).clone(), rt::k(K + 66 /* lost */).clone(), rt::k(K + 67 /* off */).clone(), rt::k(K + 68 /* ripped */).clone(), rt::k(K + 69 /* removed */).clone(), rt::k(K + 70 /* cut */).clone()], &[])?)) {
        return Ok(rt::k(K + 59 /* tags */).clone());
    }
    if (rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 58 /* tag */).clone(), rt::k(K + 59 /* tags */).clone()], &[])?) && !rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 71 /* worn */).clone(), rt::k(K + 72 /* wore */).clone(), rt::k(K + 73 /* slept */).clone()], &[])?)) {
        return Ok(rt::k(K + 59 /* tags */).clone());
    }
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 74 /* opened */).clone(), rt::k(K + 75 /* opening */).clone(), rt::k(K + 76 /* unopened */).clone(), rt::k(K + 77 /* box */).clone(), rt::k(K + 78 /* packaging */).clone(), rt::k(K + 79 /* packet */).clone(), rt::k(K + 80 /* seal */).clone(), rt::k(K + 81 /* sealed */).clone(), rt::k(K + 82 /* unwrapped */).clone(), rt::k(K + 83 /* wrapper */).clone(), rt::k(K + 84 /* shrink wrap */).clone(), rt::k(K + 85 /* shrinkwrap */).clone()], &[])?) {
        return Ok(rt::k(K + 74 /* opened */).clone());
    }
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 73 /* slept */).clone(), rt::k(K + 73 /* slept */).clone(), rt::k(K + 86 /* mattress */).clone(), rt::k(K + 87 /* bed */).clone(), rt::k(K + 88 /* duvet */).clone()], &[])?) {
        return Ok(rt::k(K + 73 /* slept */).clone());
    }
    return Ok(rt::k(K + 71 /* worn */).clone());
}
static SIG__which_condition: rt::Sig = rt::Sig { name: "_which_condition", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The returns card for a thing that has been worn, opened, slept on or has no tags.
pub fn _condition_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understanding = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o382 = rt::get(&{ let o384 = v_understanding.clone(); if rt::truthy(&o384) { o384 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o382) { o382 } else { { let o379 = rt::get(&{ let o381 = v_understanding.clone(); if rt::truthy(&o381) { o381 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o379) { o379 } else { rt::k(K + 3 /*  */).clone() } } } }))?;
    return Ok(rt::index(&rt::g(n::G__CONDITION_LEAD), &self::_which_condition(&[v_said.clone()])?)?);
}
static SIG__condition_reply: rt::Sig = rt::Sig { name: "_condition_reply", params: &["memory", "understanding"], positional: 2, vararg: false, kwarg: false };

/// The sentence the change-of-mind row owes, read off which way round the line asks.
pub fn _change_of_mind_verdict(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o385 = rt::get(&{ let o387 = v_understood.clone(); if rt::truthy(&o387) { o387 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o385) { o385 } else { rt::k(K + 3 /*  */).clone() } }))?;
    if rt::truthy(&rt::method(&rt::g(n::G__TOO_LATE), "search", &[v_text.clone()], &[])?) {
        return Ok(rt::k(K + 89 /* No, not if it is within 14 days */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__STILL_TIME), "search", &[v_text.clone()], &[])?) {
        return Ok(rt::k(K + 90 /* Yes, if it is within 14 days */).clone());
    }
    return Ok(rt::k(K + 91 /* Yes */).clone());
}
static SIG__change_of_mind_verdict: rt::Sig = rt::Sig { name: "_change_of_mind_verdict", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Whether a bicycle brake cable line is a repair question rather than a shop claim.
///
/// "my bike brake cable snapped" is answered by the bike cable card, but the follow-up "how
/// hard is it to replace" carries only the subject from the turn before, and "replace" is one
/// of the words the faulty-goods ladder is keyed on: the person was told to take the cable
/// back to the shop with the receipt. A line with a brake cable in it that asks how to fit one
/// belongs to the repair card; one that asks for a refund, a return or a replacement keeps the
/// ladder. A line with no bicycle cable in it is not this guard's business.
pub fn _a_brake_cable_repair_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_above = V::Undef;
    let mut v_said = V::Undef;
    let mut v_text = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(true));
    }
    v_above = rt::str(&{ let o388 = rt::get(&{ let o390 = rt::get(&v_understood, rt::k(K + 92 /* leans_on */))?; if rt::truthy(&o390) { o390 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o388) { o388 } else { rt::k(K + 3 /*  */).clone() } });
    v_said = rt::str(&{ let o392 = rt::get(&v_understood, rt::k(K + 8 /* clean */))?; if rt::truthy(&o392) { o392 } else { { let o391 = rt::get(&v_understood, rt::k(K + 7 /* text */))?; if rt::truthy(&o391) { o391 } else { rt::k(K + 3 /*  */).clone() } } } });
    v_text = rt::lower(&rt::add(&rt::add(&v_above, rt::k(K + 6 /*   */))?, &v_said)?)?;
    if !rt::truthy(&rt::method(&rt::g(n::G__A_BICYCLE_CABLE), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if !{ let mut r393 = false;
    'g393: for x394 in rt::iter(rt::k(K + 93))? {
    let v_word = x394;
    if rt::contains(&v_text, &v_word)? { r393 = true; break 'g393; }
    }
r393 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__A_SHOP_CLAIM), "search", &[v_text.clone()], &[])?) || !rt::truthy(&rt::method(&rt::g(n::G__A_REPAIR_ASK), "search", &[v_text.clone()], &[])?))));
}
static SIG__a_brake_cable_repair_ask: rt::Sig = rt::Sig { name: "_a_brake_cable_repair_ask", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line says how long the parcel has been sitting where it is.
pub fn _a_stretch_of_waiting(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__A_WAIT), "search", &[rt::str(&{ let o395 = v_said.clone(); if rt::truthy(&o395) { o395 } else { rt::k(K + 3 /*  */).clone() } })], &[])?)));
}
static SIG__a_stretch_of_waiting: rt::Sig = rt::Sig { name: "_a_stretch_of_waiting", params: &["said"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_saving_for_a_trip, rt::import_from(crate::knowledge::lookup::ID, "saving_for_a_trip")?);
    rt::gset(n::G_TOOTH_OUT, rt::import_from(crate::knowledge::lookup::ID, "TOOTH_OUT")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 94).clone());
    rt::gset(n::G_PAID_BY_MISTAKE, rt::k(K + 95).clone());
    rt::gset(n::G_AFTER_CANCEL, rt::k(K + 96).clone());
    rt::gset(n::G_FAULTY_REPLY, rt::k(K + 97).clone());
    rt::gset(n::G_SIX_MONTH_REVERSAL, rt::k(K + 98).clone());
    rt::gset(n::G_SIX_MONTH_PASSED, rt::k(K + 99).clone());
    rt::gset(n::G__AGE_COUNTS, rt::k(K + 100).clone());
    rt::gset(n::G__age_in_months, rt::def(&SIG__age_in_months, vec![], self::_age_in_months));
    rt::gset(n::G_KITCHEN_QUIET, rt::k(K + 101).clone());
    rt::gset(n::G__A_MARK_ON_ANYTHING, rt::pattern(rt::k(K + 102 /* \\bstain(?:ed|s|ing)?\\b */), &V::Int(2))?);
    rt::gset(n::G__A_BUYING_LINE, rt::pattern(rt::k(K + 103), &V::Int(2))?);
    rt::gset(n::G__IT_ARRIVED, rt::pattern(rt::k(K + 104), &V::Int(2))?);
    rt::gset(n::G__A_MARK_THAT_CAME_WITH_IT, rt::pattern(rt::k(K + 105), &V::Int(2))?);
    rt::gset(n::G__A_FIGURE_JUDGED, rt::pattern(rt::k(K + 106), &V::Int(2))?);
    rt::gset(n::G__not_a_figure_judged, rt::def(&SIG__not_a_figure_judged, vec![], self::_not_a_figure_judged));
    rt::gset(n::G__a_mark_that_came_with_it, rt::def(&SIG__a_mark_that_came_with_it, vec![], self::_a_mark_that_came_with_it));
    rt::gset(n::G__a_stain_a_shop_answers_for, rt::def(&SIG__a_stain_a_shop_answers_for, vec![], self::_a_stain_a_shop_answers_for));
    rt::gset(n::G__A_HOW_TO_ASK, rt::pattern(rt::k(K + 107), &V::Int(2))?);
    rt::gset(n::G__A_A_SHOP_OR_A_THING, rt::pattern(rt::k(K + 108), &V::Int(2))?);
    rt::gset(n::G__the_shop_or_the_thing_is_named, rt::def(&SIG__the_shop_or_the_thing_is_named, vec![], self::_the_shop_or_the_thing_is_named));
    rt::gset(n::G__A_REPAIR_OR_REPLACE, rt::pattern(rt::k(K + 109), &V::Int(2))?);
    rt::gset(n::G__not_a_how_to_about_their_own_thing, rt::def(&SIG__not_a_how_to_about_their_own_thing, vec![], self::_not_a_how_to_about_their_own_thing));
    rt::gset(n::G__A_SAVING_ACT, rt::pattern(rt::k(K + 110), &V::Int(0))?);
    rt::gset(n::G__A_DEPOSIT_PAID, rt::pattern(rt::k(K + 111), &V::Int(0))?);
    rt::gset(n::G__not_saving_for_a_deposit, rt::def(&SIG__not_saving_for_a_deposit, vec![], self::_not_saving_for_a_deposit));
    rt::gset(n::G__not_a_repair_or_replace_decision, rt::def(&SIG__not_a_repair_or_replace_decision, vec![], self::_not_a_repair_or_replace_decision));
    rt::gset(n::G__A_MACHINE_THAT_WEARS_OUT, rt::pattern(rt::k(K + 112), &V::Int(2))?);
    rt::gset(n::G__A_CLAIM_ON_IT, rt::pattern(rt::k(K + 113), &V::Int(2))?);
    rt::gset(n::G__not_an_old_machines_repair_decision, rt::def(&SIG__not_an_old_machines_repair_decision, vec![], self::_not_an_old_machines_repair_decision));
    rt::gset(n::G__A_PLACE_THAT_TAKES_BOOKINGS, rt::pattern(rt::k(K + 114), &V::Int(0))?);
    rt::gset(n::G__a_place_that_takes_bookings, rt::def(&SIG__a_place_that_takes_bookings, vec![], self::_a_place_that_takes_bookings));
    rt::gset(n::G__I_AM_THE_ONE_CANCELLING, rt::pattern(rt::k(K + 115), &V::Int(0))?);
    rt::gset(n::G__they_are_the_ones_cancelling, rt::def(&SIG__they_are_the_ones_cancelling, vec![], self::_they_are_the_ones_cancelling));
    rt::gset(n::G__GIVES_UP, rt::pattern(rt::k(K + 116), &V::Int(0))?);
    rt::gset(n::G__BEFORE_THE_OBJECT, rt::b(B::frozenset, &[rt::split(rt::k(K + 117))?], &[])?);
    rt::gset(n::G__WHAT_PEOPLE_QUIT, rt::b(B::frozenset, &[rt::split(rt::k(K + 118))?], &[])?);
    rt::gset(n::G__the_device_gave_up, rt::def(&SIG__the_device_gave_up, vec![], self::_the_device_gave_up));
    rt::gset(n::G__not_a_kitchen_or_a_stopped_machine, rt::def(&SIG__not_a_kitchen_or_a_stopped_machine, vec![], self::_not_a_kitchen_or_a_stopped_machine));
    rt::gset(n::G_HOTEL_ROOM_WORDS, rt::k(K + 119).clone());
    rt::gset(n::G_HOME_ROOM_WORDS, rt::k(K + 120).clone());
    rt::gset(n::G__A_DAMP, rt::k(K + 121).clone());
    rt::gset(n::G__A_FIX, rt::k(K + 122).clone());
    rt::gset(n::G__a_hotel_room_or_no_home, rt::def(&SIG__a_hotel_room_or_no_home, vec![], self::_a_hotel_room_or_no_home));
    rt::gset(n::G_FRIDGE_IS_THE_QUESTION, rt::k(K + 123).clone());
    rt::gset(n::G_THE_CLAIM, rt::k(K + 124).clone());
    rt::gset(n::G_THE_MONEY, rt::k(K + 125).clone());
    rt::gset(n::G__FOOD_NAMED, rt::pattern(rt::k(K + 126), &V::Int(0))?);
    rt::gset(n::G__APPLIANCE_TROUBLE, rt::pattern(rt::k(K + 127), &V::Int(0))?);
    rt::gset(n::G__not_the_fridge_asking_why, rt::def(&SIG__not_the_fridge_asking_why, vec![], self::_not_the_fridge_asking_why));
    rt::gset(n::G__not_a_kitchen_ask, rt::def(&SIG__not_a_kitchen_ask, vec![], self::_not_a_kitchen_ask));
    rt::gset(n::G_faulty_goods_reply, rt::def(&SIG_faulty_goods_reply, vec![], self::faulty_goods_reply));
    rt::gset(n::G__CANCEL_WORDS, rt::k(K + 128).clone());
    rt::gset(n::G__FLAT_FEE_WORDS, rt::k(K + 129).clone());
    rt::gset(n::G_TRAVEL_SAID, rt::k(K + 130).clone());
    rt::gset(n::G_GONE_MISSING, rt::k(K + 131).clone());
    rt::gset(n::G_CAME_OFF_THE_BELT, rt::k(K + 132).clone());
    rt::gset(n::G_EMPLOYER_WORDS, rt::k(K + 133).clone());
    rt::gset(n::G__the_employer_is_who_stopped_it, rt::def(&SIG__the_employer_is_who_stopped_it, vec![], self::_the_employer_is_who_stopped_it));
    rt::gset(n::G__THE_NOTICE_IS_GIVEN, rt::pattern(rt::k(K + 134), &V::Int(2))?);
    rt::gset(n::G__NAMES_THE_LANDLORD, rt::pattern(rt::k(K + 135 /* \\blandlords?\\b|\\blandlady\\b|\\bletting agents?\\b */), &V::Int(2))?);
    rt::gset(n::G__the_notice_is_theirs_to_give, rt::def(&SIG__the_notice_is_theirs_to_give, vec![], self::_the_notice_is_theirs_to_give));
    rt::gset(n::G__not_a_leave_question, rt::def(&SIG__not_a_leave_question, vec![], self::_not_a_leave_question));
    rt::gset(n::G__a_bag_at_the_airport, rt::def(&SIG__a_bag_at_the_airport, vec![], self::_a_bag_at_the_airport));
    rt::gset(n::G__return_costs_reply, rt::def(&SIG__return_costs_reply, vec![], self::_return_costs_reply));
    rt::gset(n::G__MIND_LIKE, rt::pattern(rt::k(K + 136), &V::Int(2))?);
    rt::gset(n::G__A_PURCHASE_TRACE, rt::pattern(rt::k(K + 137), &V::Int(2))?);
    rt::gset(n::G__mind_is_about_goods, rt::def(&SIG__mind_is_about_goods, vec![], self::_mind_is_about_goods));
    rt::gset(n::G__described_reply, rt::def(&SIG__described_reply, vec![], self::_described_reply));
    rt::gset(n::G__WAS_USED_WORDS, rt::k(K + 138).clone());
    rt::gset(n::G__DESCRIBED_WORDS, rt::b(B::frozenset, &[rt::k(K + 139).clone()], &[])?);
    rt::gset(n::G__DESCRIBED_PHRASES, rt::k(K + 140).clone());
    rt::gset(n::G__A_STAKE_IN_A_COMPANY, rt::pattern(rt::k(K + 141), &V::Int(0))?);
    rt::gset(n::G__stock_is_not_a_parcel, rt::def(&SIG__stock_is_not_a_parcel, vec![], self::_stock_is_not_a_parcel));
    rt::gset(n::G__a_description_is_named, rt::def(&SIG__a_description_is_named, vec![], self::_a_description_is_named));
    rt::gset(n::G__SALE_TAG_WORDS, rt::k(K + 142).clone());
    rt::gset(n::G__shop_return_reply, rt::def(&SIG__shop_return_reply, vec![], self::_shop_return_reply));
    rt::gset(n::G__SERVICES_KINDS, rt::k(K + 143).clone());
    rt::gset(n::G__SERVICES_HAIR_WORDS, rt::k(K + 144).clone());
    rt::gset(n::G__services_ruined_reply, rt::def(&SIG__services_ruined_reply, vec![], self::_services_ruined_reply));
    rt::gset(n::G__PHONE_WORDS, rt::k(K + 145).clone());
    rt::gset(n::G__PENSION_STOPPED_WORDS, rt::k(K + 146).clone());
    rt::gset(n::G__PENSION_SEVERAL_WORDS, rt::k(K + 147).clone());
    rt::gset(n::G__PENSION_COMBINE_WORDS, rt::b(B::frozenset, &[rt::k(K + 148).clone()], &[])?);
    rt::gset(n::G__A_COUNT_FOLLOW_UP, rt::pattern(rt::k(K + 149), &V::Int(2))?);
    rt::gset(n::G__pension_reply, rt::def(&SIG__pension_reply, vec![], self::_pension_reply));
    rt::gset(n::G__SOMEONE_PUT_THE_PHONE_DOWN, rt::pattern(rt::k(K + 150), &V::Int(0))?);
    rt::gset(n::G__SELLING_WORDS, rt::pattern(rt::k(K + 151), &V::Int(0))?);
    rt::gset(n::G__seller_ignoring_reply, rt::def(&SIG__seller_ignoring_reply, vec![], self::_seller_ignoring_reply));
    rt::gset(n::G__fee_reply, rt::def(&SIG__fee_reply, vec![], self::_fee_reply));
    rt::gset(n::G__OTHER_FEE_WORDS, rt::k(K + 152).clone());
    rt::gset(n::G__CANCEL_FEE_WORDS, rt::k(K + 153).clone());
    rt::gset(n::G__LATE_FEE_WORDS, rt::k(K + 154).clone());
    rt::gset(n::G__fee_kind_reply, rt::def(&SIG__fee_kind_reply, vec![], self::_fee_kind_reply));
    rt::gset(n::G__TRIAL_WORDS, rt::k(K + 155).clone());
    rt::gset(n::G__DELIVERY_FEE_WORDS, rt::k(K + 156).clone());
    rt::gset(n::G__NEVER_HAPPENED_WORDS, rt::k(K + 157).clone());
    rt::gset(n::G__renewed_reply, rt::def(&SIG__renewed_reply, vec![], self::_renewed_reply));
    rt::gset(n::G_BROKEN, rt::k(K + 158).clone());
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_THINGS, rt::k(K + 159).clone());
    rt::gset(n::G_MACHINES, rt::k(K + 160).clone());
    rt::gset(n::G__PURCHASE_IN_THE_LINE, rt::b(B::frozenset, &[rt::split(rt::k(K + 161))?], &[])?);
    rt::gset(n::G__not_a_buy_or_repair_choice, rt::def(&SIG__not_a_buy_or_repair_choice, vec![], self::_not_a_buy_or_repair_choice));
    rt::gset(n::G__A_MACHINE, rt::pattern(rt::k(K + 162), &V::Int(0))?);
    rt::gset(n::G__BUY_OR_MEND, rt::pattern(rt::k(K + 163), &V::Int(0))?);
    rt::gset(n::G__A_CLAIM_AGAINST_A_SELLER, rt::pattern(rt::k(K + 164), &V::Int(0))?);
    rt::gset(n::G__a_machine_that_stopped, rt::def(&SIG__a_machine_that_stopped, vec![], self::_a_machine_that_stopped));
    rt::gset(n::G__RENTED_HOME, rt::pattern(rt::k(K + 165), &V::Int(0))?);
    rt::gset(n::G__FITTED_TO_THE_FLAT, rt::pattern(rt::k(K + 166), &V::Int(0))?);
    rt::gset(n::G__not_the_flats_own_appliance, rt::def(&SIG__not_the_flats_own_appliance, vec![], self::_not_the_flats_own_appliance));
    rt::gset(n::G__GRIEVANCE, rt::k(K + 167).clone());
    rt::gset(n::G__dentist_grievance, rt::def(&SIG__dentist_grievance, vec![], self::_dentist_grievance));
    rt::gset(n::G__HOLDING_KEPT, rt::k(K + 168).clone());
    rt::gset(n::G__HOLDING_WHAT, rt::k(K + 169).clone());
    rt::gset(n::G__holding_deposit, rt::def(&SIG__holding_deposit, vec![], self::_holding_deposit));
    rt::gset(n::G__MIND_A_TRIED_ON_ITEM, rt::k(K + 170).clone());
    rt::gset(n::G__CONDITION_LEAD, { let mut d396 = rt::Dict::default();
rt::dict_put(&mut d396, rt::k(K + 59 /* tags */).clone(), rt::add(rt::k(K + 171), &rt::g_checked(n::G__MIND_A_TRIED_ON_ITEM, "_MIND_A_TRIED_ON_ITEM")?)?)?;
rt::dict_put(&mut d396, rt::k(K + 74 /* opened */).clone(), rt::add(rt::k(K + 172), &rt::g_checked(n::G__MIND_A_TRIED_ON_ITEM, "_MIND_A_TRIED_ON_ITEM")?)?)?;
rt::dict_put(&mut d396, rt::k(K + 73 /* slept */).clone(), rt::k(K + 173).clone())?;
rt::dict_put(&mut d396, rt::k(K + 71 /* worn */).clone(), rt::add(rt::k(K + 174), &rt::g_checked(n::G__MIND_A_TRIED_ON_ITEM, "_MIND_A_TRIED_ON_ITEM")?)?)?;
V::dict(d396) });
    rt::gset(n::G__which_condition, rt::def(&SIG__which_condition, vec![], self::_which_condition));
    rt::gset(n::G__condition_reply, rt::def(&SIG__condition_reply, vec![], self::_condition_reply));
    rt::gset(n::G__A_BICYCLE_CABLE, rt::pattern(rt::k(K + 175 /* \\bbrake cables?\\b */), &V::Int(2))?);
    rt::gset(n::G__A_REPAIR_ASK, rt::pattern(rt::k(K + 176), &V::Int(2))?);
    rt::gset(n::G__A_SHOP_CLAIM, rt::pattern(rt::k(K + 177), &V::Int(2))?);
    rt::gset(n::G__TOO_LATE, rt::pattern(rt::k(K + 178), &V::Int(0))?);
    rt::gset(n::G__STILL_TIME, rt::pattern(rt::k(K + 179), &V::Int(0))?);
    rt::gset(n::G__change_of_mind_verdict, rt::def(&SIG__change_of_mind_verdict, vec![], self::_change_of_mind_verdict));
    rt::gset(n::G__a_brake_cable_repair_ask, rt::def(&SIG__a_brake_cable_repair_ask, vec![], self::_a_brake_cable_repair_ask));
    rt::gset(n::G__A_WAIT, rt::pattern(rt::k(K + 180), &V::Int(2))?);
    rt::gset(n::G__a_stretch_of_waiting, rt::def(&SIG__a_stretch_of_waiting, vec![], self::_a_stretch_of_waiting));
    Ok(())
}

fn init_2() -> R<()> {
    rt::gset(n::G_ENTRIES, V::list({ let mut i397: Vec<V> = Vec::new();
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 181 /* faulty-goods */).clone(), V::tuple(vec![rt::g_checked(n::G_BROKEN, "BROKEN")?, rt::add(rt::k(K + 182), &rt::g_checked(n::G_THINGS, "THINGS")?)?]), rt::g(n::G_faulty_goods_reply), rt::add(&rt::add(&rt::add(rt::k(K + 183), &V::tuple({ let mut l398: Vec<V> = Vec::new();
    for x399 in rt::iter(rt::k(K + 184))? {
    let v_thing = x399;
    l398.push(rt::add(rt::k(K + 185 /* stain on my  */), &v_thing)?);
    }
l398 }))?, &V::tuple({ let mut l400: Vec<V> = Vec::new();
    for x401 in rt::iter(rt::k(K + 186))? {
    let v_thing = x401;
    l400.push(rt::add(&v_thing, rt::k(K + 187 /*  is stained */))?);
    }
l400 }))?, &V::tuple({ let mut l402: Vec<V> = Vec::new();
    for x403 in rt::iter(rt::k(K + 188))? {
    let v_thing = x403;
    l402.push(rt::add(rt::k(K + 189 /* mark on my  */), &v_thing)?);
    }
l402 }))?, V::Int(3), rt::k(K + 190).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_a_kitchen_or_a_stopped_machine), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 191 /* broke-it-in-a-shop */).clone(), rt::k(K + 192).clone(), rt::k(K + 193).clone(), rt::k(K + 194).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 195 /* shop-blames-me */).clone(), rt::k(K + 196).clone(), rt::k(K + 197).clone(), rt::k(K + 198).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_shop_or_the_thing_is_named), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 199 /* goods-aged */).clone(), rt::k(K + 200).clone(), rt::k(K + 201).clone(), rt::k(K + 202).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_an_old_machines_repair_decision), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 203 /* no-refunds-sign */).clone(), rt::k(K + 204).clone(), rt::k(K + 205).clone(), rt::k(K + 206).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 207 /* wont-take-back */).clone(), rt::k(K + 208).clone(), rt::k(K + 209).clone(), rt::k(K + 210).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 211 /* refund-or-repair */).clone(), rt::k(K + 212).clone(), rt::k(K + 213).clone(), rt::k(K + 214).clone(), V::Int(3), rt::k(K + 215).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_a_buy_or_repair_choice), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 216 /* not-as-described */).clone(), rt::k(K + 217).clone(), rt::g(n::G__described_reply), rt::k(K + 218).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_description_is_named), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 219 /* manufacturer-blame */).clone(), rt::k(K + 220).clone(), rt::k(K + 221).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 222 /* worn-return */).clone(), rt::k(K + 223).clone(), rt::g(n::G__condition_reply), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 224 /* refund-timing */).clone(), rt::k(K + 225).clone(), rt::k(K + 226).clone(), rt::k(K + 227).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 228 /* refund-online */).clone(), rt::k(K + 229).clone(), rt::k(K + 230).clone(), rt::k(K + 231).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 232 /* consumer-return-window */).clone(), rt::k(K + 233).clone(), rt::k(K + 234).clone(), rt::k(K + 235).clone(), V::Int(0), rt::k(K + 236).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 237 /* gift-return */).clone(), rt::k(K + 238).clone(), rt::k(K + 239).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 240 /* warranty */).clone(), rt::k(K + 241).clone(), rt::k(K + 242).clone(), rt::k(K + 243).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 244 /* missold-cover */).clone(), rt::k(K + 245).clone(), rt::k(K + 246).clone(), rt::k(K + 247).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 248 /* used-car-dealer */).clone(), rt::k(K + 249).clone(), rt::k(K + 250).clone(), rt::k(K + 251).clone(), V::Int(0), rt::k(K + 252).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 253 /* second-hand-private */).clone(), rt::k(K + 254).clone(), rt::k(K + 255).clone(), rt::k(K + 256).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 257 /* credit-card-claim */).clone(), rt::k(K + 258).clone(), rt::k(K + 259).clone(), rt::k(K + 260).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_saving_for_a_deposit), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 261 /* duplicate-charge */).clone(), rt::k(K + 262).clone(), rt::k(K + 263).clone(), rt::k(K + 264).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 265 /* chargeback */).clone(), rt::k(K + 266).clone(), rt::k(K + 267).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 268 /* parcel-missing */).clone(), rt::k(K + 269).clone(), rt::k(K + 270).clone(), rt::k(K + 271).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 272 /* tracking-not-moving */).clone(), rt::k(K + 273).clone(), rt::k(K + 274).clone(), rt::k(K + 275).clone(), V::Int(1), rt::k(K + 276).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, V::tuple(vec![rt::g(n::G__a_stretch_of_waiting)]), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 277 /* courier-damage */).clone(), rt::k(K + 278).clone(), rt::k(K + 279).clone(), rt::k(K + 280).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 281 /* taxi-fare */).clone(), rt::k(K + 282).clone(), rt::k(K + 283).clone(), rt::k(K + 284).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 285 /* consumer-train-delay */).clone(), rt::k(K + 286).clone(), rt::k(K + 287).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 288).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 289 /* bus-service-complaint */).clone(), rt::k(K + 290).clone(), rt::k(K + 291).clone(), rt::k(K + 292).clone(), V::Int(1), rt::k(K + 293).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 294 /* hotel-cancel */).clone(), rt::k(K + 295).clone(), rt::k(K + 296).clone(), rt::k(K + 297).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 298 /* hotel-room-bad */).clone(), rt::k(K + 299).clone(), rt::k(K + 300).clone(), rt::k(K + 301).clone(), V::Int(1), rt::k(K + 302).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_hotel_room_or_no_home), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 303 /* holiday-refund */).clone(), rt::k(K + 304).clone(), rt::k(K + 305).clone(), rt::k(K + 306).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_a_leave_question), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 307 /* holiday-changed */).clone(), rt::k(K + 308).clone(), rt::k(K + 309).clone(), rt::k(K + 310).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 311 /* holiday-cancel-mine */).clone(), rt::k(K + 312).clone(), rt::k(K + 313).clone(), rt::k(K + 314).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_a_leave_question), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 315 /* holiday-ruined */).clone(), rt::k(K + 316).clone(), rt::k(K + 317).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_a_leave_question), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 318 /* holiday-deadline */).clone(), rt::k(K + 319).clone(), rt::k(K + 320).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(crate::knowledge::lookup::n::G_saving_for_a_trip), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 321 /* delivery-upstairs */).clone(), rt::k(K + 322).clone(), rt::k(K + 323).clone(), rt::k(K + 324).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 325 /* damaged-delivery */).clone(), rt::k(K + 326).clone(), rt::k(K + 327).clone(), rt::k(K + 328).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 329 /* complain-formally */).clone(), rt::k(K + 330).clone(), rt::k(K + 331).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 332 /* ombudsman */).clone(), rt::k(K + 333).clone(), rt::k(K + 334).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 335 /* consumer-bank-complaint */).clone(), rt::k(K + 336).clone(), rt::k(K + 337).clone(), rt::k(K + 338).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 339 /* gym-cancel */).clone(), rt::k(K + 340).clone(), rt::k(K + 341).clone(), rt::k(K + 342).clone(), V::Int(2), rt::k(K + 343).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 344 /* consumer-gym-worth-it */).clone(), rt::k(K + 345).clone(), rt::k(K + 346).clone(), rt::k(K + 347).clone(), V::Int(0), rt::k(K + 348).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 349 /* insurance-refused */).clone(), rt::k(K + 350).clone(), rt::k(K + 351).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 352 /* consumer-parking-ticket */).clone(), rt::k(K + 353).clone(), rt::k(K + 354).clone(), rt::k(K + 355).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 356 /* builder-unfinished */).clone(), rt::k(K + 357).clone(), rt::k(K + 358).clone(), rt::k(K + 359).clone(), V::Int(0), rt::k(K + 360).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 361 /* builder-deposit */).clone(), rt::k(K + 362).clone(), rt::k(K + 363).clone(), rt::k(K + 364).clone(), V::Int(1), rt::k(K + 365).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 366 /* car-repair-bill */).clone(), rt::k(K + 367).clone(), rt::k(K + 368).clone(), rt::k(K + 369).clone(), V::Int(2), rt::k(K + 370).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 371 /* find-a-tradesman */).clone(), rt::k(K + 372).clone(), rt::k(K + 373).clone(), rt::k(K + 374).clone(), V::Int(2), rt::k(K + 375).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 376 /* check-a-trade */).clone(), rt::k(K + 377).clone(), rt::k(K + 378).clone(), rt::k(K + 379).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 380 /* auto-renewal */).clone(), rt::k(K + 381).clone(), rt::g(n::G__renewed_reply), rt::k(K + 382).clone(), V::Int(3), rt::k(K + 383).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 384 /* dentist-complaint */).clone(), rt::k(K + 385).clone(), rt::k(K + 386).clone(), rt::add(rt::k(K + 387), &rt::g_checked(n::G_TOOTH_OUT, "TOOTH_OUT")?)?, V::Int(4), rt::k(K + 388).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__dentist_grievance), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 389 /* renewal-rise */).clone(), rt::k(K + 390).clone(), rt::k(K + 391).clone(), rt::k(K + 392).clone(), V::Int(2), rt::k(K + 393).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 394 /* extra-item-sent */).clone(), rt::k(K + 395).clone(), rt::k(K + 396).clone(), rt::k(K + 397).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 398 /* delivery-promise */).clone(), rt::k(K + 399).clone(), rt::k(K + 400).clone(), rt::k(K + 401).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__stock_is_not_a_parcel), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 402 /* late-delivery */).clone(), rt::k(K + 403).clone(), rt::k(K + 404).clone(), rt::k(K + 405).clone(), V::Int(1), rt::k(K + 406).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 407 /* care-agency */).clone(), rt::k(K + 408).clone(), rt::k(K + 409).clone(), rt::k(K + 410).clone(), V::Int(1), rt::k(K + 411).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 412 /* care-home-fees */).clone(), rt::k(K + 413).clone(), rt::k(K + 414).clone(), rt::k(K + 415).clone(), V::Int(1), rt::k(K + 416).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 417 /* care-home-cost */).clone(), rt::k(K + 418).clone(), rt::k(K + 419).clone(), rt::k(K + 420).clone(), V::Int(2), rt::k(K + 421).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 422 /* callout-charge */).clone(), rt::k(K + 423).clone(), rt::k(K + 424).clone(), rt::k(K + 425).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 426 /* withheld-work */).clone(), rt::k(K + 427).clone(), rt::k(K + 428).clone(), rt::k(K + 429).clone(), V::Int(1), rt::k(K + 430).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 431 /* wrong-item */).clone(), rt::k(K + 432).clone(), rt::k(K + 433).clone(), rt::k(K + 434).clone(), V::Int(1), rt::k(K + 435).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 436 /* short-order */).clone(), rt::k(K + 437).clone(), rt::k(K + 438).clone(), rt::k(K + 439).clone(), V::Int(0), rt::k(K + 440).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 441 /* return-costs */).clone(), rt::k(K + 442).clone(), rt::g(n::G__return_costs_reply), rt::k(K + 443).clone(), V::Int(1), rt::k(K + 444).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 445 /* change-of-mind */).clone(), rt::k(K + 446).clone(), rt::k(K + 447).clone(), rt::k(K + 448).clone(), V::Int(2), rt::k(K + 449).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), V::tuple(vec![rt::k(K + 450 /* yesno */).clone(), rt::g(n::G__change_of_mind_verdict)]), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 451 /* mind-changed-thing */).clone(), rt::k(K + 452).clone(), rt::k(K + 453).clone(), rt::k(K + 454).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__mind_is_about_goods), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 455 /* mind-taken-back-plan */).clone(), rt::k(K + 456).clone(), rt::k(K + 457).clone(), rt::k(K + 458).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 459 /* shop-return */).clone(), rt::k(K + 460).clone(), rt::g(n::G__shop_return_reply), rt::k(K + 461).clone(), V::Int(1), rt::k(K + 462).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 463 /* doesnt-fit */).clone(), rt::k(K + 464).clone(), rt::k(K + 465).clone(), rt::k(K + 466).clone(), V::Int(1), rt::k(K + 467).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 468 /* meal-complaint */).clone(), rt::k(K + 469).clone(), rt::k(K + 470).clone(), rt::k(K + 471).clone(), V::Int(1), rt::k(K + 472).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 473 /* meal-bill-wrong */).clone(), rt::k(K + 474).clone(), rt::k(K + 475).clone(), rt::k(K + 476).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 477 /* ask-for-the-bill */).clone(), rt::k(K + 478).clone(), rt::k(K + 479).clone(), rt::k(K + 480).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 481 /* taking-food-home */).clone(), rt::k(K + 482).clone(), rt::k(K + 483).clone(), rt::k(K + 484).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 485 /* asking-at-a-table */).clone(), rt::k(K + 486).clone(), rt::k(K + 487).clone(), rt::k(K + 488).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 489 /* asking-about-allergens-at-a-table */).clone(), rt::k(K + 490).clone(), rt::k(K + 491).clone(), rt::k(K + 492).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 493 /* table-fully-booked */).clone(), rt::k(K + 494).clone(), rt::k(K + 495).clone(), rt::k(K + 496).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 497 /* holding-deposit */).clone(), rt::k(K + 498).clone(), rt::g(n::G__holding_deposit), rt::k(K + 499).clone(), V::Int(2), rt::k(K + 500).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 501 /* hotel-bill */).clone(), rt::k(K + 502).clone(), rt::k(K + 503).clone(), rt::k(K + 504).clone(), V::Int(1), rt::k(K + 505).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 506 /* water-leak */).clone(), rt::k(K + 507).clone(), rt::k(K + 508).clone(), rt::k(K + 509).clone(), V::Int(5), rt::k(K + 510).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 511 /* water-bill-high */).clone(), rt::k(K + 512).clone(), rt::k(K + 513).clone(), rt::k(K + 514).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 515 /* lost-repair */).clone(), rt::k(K + 516).clone(), rt::k(K + 517).clone(), rt::k(K + 518).clone(), V::Int(2), rt::k(K + 519).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 520 /* digital-content */).clone(), rt::k(K + 521).clone(), rt::k(K + 522).clone(), rt::k(K + 523).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 524 /* pension-missing */).clone(), rt::k(K + 525).clone(), rt::g(n::G__pension_reply), rt::k(K + 526).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 527 /* seller-ignoring */).clone(), rt::k(K + 528).clone(), rt::g(n::G__seller_ignoring_reply), rt::k(K + 529).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 530 /* paypal-refund */).clone(), rt::k(K + 531).clone(), rt::k(K + 532).clone(), rt::k(K + 533).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 534 /* booking-cancelled-mine */).clone(), rt::k(K + 535).clone(), rt::k(K + 536).clone(), rt::k(K + 537).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 538 /* venue-cancelled */).clone(), rt::k(K + 539).clone(), rt::k(K + 540).clone(), rt::k(K + 541).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 542 /* food-spoiled */).clone(), rt::k(K + 543).clone(), rt::k(K + 544).clone(), rt::k(K + 545).clone(), V::Int(1), rt::k(K + 546).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_the_fridge_asking_why), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 547 /* builder-quotes */).clone(), rt::k(K + 548).clone(), rt::k(K + 549).clone(), rt::k(K + 550).clone(), V::Int(0), rt::k(K + 551).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 552 /* above-the-quote */).clone(), rt::k(K + 553).clone(), rt::k(K + 554).clone(), rt::k(K + 555).clone(), V::Int(3), rt::k(K + 556).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 557 /* charged-what-i-didnt-order */).clone(), rt::k(K + 558).clone(), rt::k(K + 559).clone(), rt::k(K + 560).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 561 /* repair-taking-too-long */).clone(), rt::k(K + 562).clone(), rt::k(K + 563).clone(), rt::k(K + 564).clone(), V::Int(0), rt::k(K + 565).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 566 /* repair-failed */).clone(), rt::k(K + 567).clone(), rt::k(K + 568).clone(), rt::k(K + 569).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 570 /* private-parking-charge */).clone(), rt::k(K + 571).clone(), rt::k(K + 572).clone(), rt::k(K + 573).clone(), V::Int(1), rt::k(K + 574).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 575 /* return-lost-in-post */).clone(), rt::k(K + 576).clone(), rt::k(K + 577).clone(), rt::k(K + 578).clone(), V::Int(0), rt::k(K + 579).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 580 /* booking-something */).clone(), rt::k(K + 581).clone(), rt::k(K + 582).clone(), rt::k(K + 583).clone(), V::Int(0), rt::k(K + 584).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 585 /* confirm-a-booking */).clone(), rt::k(K + 586).clone(), rt::k(K + 587).clone(), rt::k(K + 588).clone(), V::Int(2), rt::k(K + 589).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 590 /* refund-on-a-booking */).clone(), rt::k(K + 591).clone(), rt::k(K + 592).clone(), rt::k(K + 593).clone(), V::Int(3), rt::k(K + 594).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_place_that_takes_bookings), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 595 /* cancelled-by-them */).clone(), rt::k(K + 596).clone(), rt::k(K + 597).clone(), rt::k(K + 598).clone(), V::Int(2), rt::k(K + 599).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__they_are_the_ones_cancelling), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 600 /* deposit-on-a-booking */).clone(), rt::k(K + 601).clone(), rt::k(K + 602).clone(), rt::k(K + 603).clone(), V::Int(2), rt::k(K + 604).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_place_that_takes_bookings), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 605 /* book-a-slot */).clone(), rt::k(K + 606).clone(), rt::k(K + 607).clone(), rt::k(K + 608).clone(), V::Int(1), rt::k(K + 609).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 610 /* calling-off-late */).clone(), rt::k(K + 611).clone(), rt::k(K + 612).clone(), rt::k(K + 613).clone(), V::Int(2), rt::k(K + 614).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 615 /* move-a-booking */).clone(), rt::k(K + 616).clone(), rt::k(K + 617).clone(), rt::k(K + 618).clone(), V::Int(2), rt::k(K + 619).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 620 /* no-one-turned-up */).clone(), rt::k(K + 621).clone(), rt::k(K + 622).clone(), rt::k(K + 623).clone(), V::Int(0), rt::k(K + 624).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 625 /* overcharged-till */).clone(), rt::k(K + 626).clone(), rt::k(K + 627).clone(), rt::k(K + 628).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 629 /* refund-old-card */).clone(), rt::k(K + 630).clone(), rt::k(K + 631).clone(), rt::k(K + 632).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 633 /* gift-card-shop-closed */).clone(), rt::k(K + 634).clone(), rt::k(K + 635).clone(), rt::k(K + 636).clone(), V::Int(0), rt::k(K + 637).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 638 /* shop-gone-bust */).clone(), rt::k(K + 639).clone(), rt::k(K + 640).clone(), rt::k(K + 641).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 642 /* out-of-date-food */).clone(), rt::k(K + 643).clone(), rt::k(K + 644).clone(), rt::k(K + 645).clone(), V::Int(2), rt::k(K + 646).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 647 /* takeaway-missing */).clone(), rt::k(K + 648).clone(), rt::k(K + 649).clone(), rt::k(K + 650).clone(), V::Int(1), rt::k(K + 651).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 652 /* unexpected-fee */).clone(), rt::k(K + 653).clone(), rt::g(n::G__fee_reply), rt::k(K + 654).clone(), V::Int(1), rt::k(K + 655).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 656 /* booking-fee */).clone(), rt::k(K + 657).clone(), rt::g(n::G__fee_kind_reply), rt::k(K + 658).clone(), V::Int(1), rt::k(K + 659).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 660 /* order-cancelled-by-shop */).clone(), rt::k(K + 661).clone(), rt::k(K + 662).clone(), rt::k(K + 663).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 664 /* price-rise */).clone(), rt::k(K + 665).clone(), rt::k(K + 666).clone(), rt::k(K + 667).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 668 /* broadband-cancel */).clone(), rt::k(K + 669).clone(), rt::k(K + 670).clone(), rt::k(K + 671).clone(), V::Int(1), rt::k(K + 672).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 673 /* phone-cancel */).clone(), rt::k(K + 674).clone(), rt::k(K + 675).clone(), rt::k(K + 676).clone(), V::Int(0), rt::k(K + 677).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 678 /* broadband-speed */).clone(), rt::k(K + 679).clone(), rt::k(K + 680).clone(), rt::k(K + 681).clone(), V::Int(0), rt::k(K + 682).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 683 /* mobile-contract */).clone(), rt::k(K + 684).clone(), rt::k(K + 685).clone(), rt::k(K + 686).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 687 /* cancel-after-a-death */).clone(), rt::k(K + 688).clone(), rt::k(K + 689).clone(), rt::k(K + 690).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 691 /* tenancy-early */).clone(), rt::k(K + 692).clone(), rt::k(K + 693).clone(), rt::k(K + 694).clone(), V::Int(0), rt::k(K + 695).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_notice_is_theirs_to_give), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 696 /* consumer-insurance-claim */).clone(), rt::k(K + 697).clone(), rt::k(K + 698).clone(), rt::k(K + 699).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 700 /* consumer-car-hire */).clone(), rt::k(K + 701).clone(), rt::k(K + 702).clone(), rt::k(K + 703).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 704 /* holiday-theft */).clone(), rt::k(K + 705).clone(), rt::k(K + 706).clone(), rt::k(K + 707).clone(), V::Int(2), rt::k(K + 708).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 709 /* broken-bag */).clone(), rt::k(K + 710).clone(), rt::k(K + 711).clone(), rt::k(K + 712).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 713 /* baggage-lost */).clone(), rt::k(K + 714).clone(), rt::k(K + 715).clone(), rt::k(K + 716).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_bag_at_the_airport), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 717 /* hotel-lost-property */).clone(), rt::k(K + 718).clone(), rt::k(K + 719).clone(), rt::k(K + 720).clone(), V::Int(1), rt::k(K + 721).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 722 /* consumer-app-refund */).clone(), rt::k(K + 723).clone(), rt::k(K + 724).clone(), rt::k(K + 725).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 726 /* card-swallowed */).clone(), rt::k(K + 727).clone(), rt::k(K + 728).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 729 /* tradesman-damage */).clone(), rt::k(K + 730).clone(), rt::k(K + 731).clone(), rt::k(K + 732).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 733 /* bank-transfer-scam */).clone(), rt::k(K + 734).clone(), rt::k(K + 735).clone(), rt::k(K + 736).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 737 /* wrong-account-transfer */).clone(), rt::k(K + 738).clone(), rt::k(K + 739).clone(), rt::k(K + 740).clone(), V::Int(4), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 741 /* overpaid-someone */).clone(), V::tuple(vec![rt::g_checked(n::G_PAID_BY_MISTAKE, "PAID_BY_MISTAKE")?, rt::k(K + 742).clone()]), rt::k(K + 743).clone(), rt::k(K + 744).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_a_figure_judged), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 745 /* food-poisoning */).clone(), rt::k(K + 746).clone(), rt::k(K + 747).clone(), rt::k(K + 748).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 749 /* noise-neighbour */).clone(), rt::k(K + 750).clone(), rt::k(K + 751).clone(), rt::k(K + 752).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 753 /* a-nuisance-from-a-place */).clone(), rt::k(K + 754).clone(), rt::k(K + 755).clone(), rt::k(K + 756).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 757 /* injury-claim */).clone(), rt::k(K + 758).clone(), rt::k(K + 759).clone(), rt::k(K + 760).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 761 /* hotel-overbooked */).clone(), rt::k(K + 762).clone(), rt::k(K + 763).clone(), rt::k(K + 764).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_hotel_room_or_no_home), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 765 /* car-hit-parked */).clone(), rt::k(K + 766).clone(), rt::k(K + 767).clone(), rt::k(K + 768).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 769 /* car-insurance-sold */).clone(), rt::k(K + 770).clone(), rt::k(K + 771).clone(), rt::k(K + 772).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 773 /* unauthorised-payment */).clone(), rt::k(K + 774).clone(), rt::k(K + 775).clone(), rt::k(K + 776).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 777 /* services-ruined */).clone(), rt::k(K + 778).clone(), rt::g(n::G__services_ruined_reply), rt::k(K + 779).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 780 /* letting-agent-fees */).clone(), rt::k(K + 781).clone(), rt::k(K + 782).clone(), rt::k(K + 783).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i397.push(crate::knowledge::lookup::entry(&[rt::k(K + 784 /* direct-debit-rise */).clone(), rt::k(K + 785).clone(), rt::k(K + 786).clone(), rt::k(K + 787).clone(), V::Int(0), rt::k(K + 788).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?); i397 }));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    init_1()?;
    init_2()?;
    Ok(())
}
