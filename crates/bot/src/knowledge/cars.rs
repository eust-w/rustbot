//! Generated from `bot/knowledge/cars.py` by tools/py2rs.py.
//!
//! Cars and driving: the everyday jobs and warning signs people ask about.
//!
//! The answers lane owns this domain. Entries are keyed by the part and the problem (the
//! battery, the tyres, the warning light, the brakes) rather than by wording, so the same
//! fact answers "my car won't start" and "how do I jump start a car". Buying and selling a
//! car lives in shopping.py; a car journey with children in travel.py; a dog that is sick in
//! the car in pets.py. Everything here is the ordinary version of the job: the checks a
//! careful driver can do themselves, and when to stop and call a garage.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 141;
const K: u32 = 11487;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 11430;
    pub const G_a_window_on_a_car_is_not_a_damage: u32 = 11431;
    pub const G_no_broken_car: u32 = 11432;
    pub const G_no_broken_car_or_none: u32 = 11433;
    pub const G_asks_how_often: u32 = 11434;
    pub const G__raw_entry: u32 = 11435;
    pub const G_the_line: u32 = 11436;
    pub const G_REPAIR_COST: u32 = 11437;
    pub const G_PARKING_TICKET: u32 = 11438;
    pub const G_PARKING_TICKET_IS: u32 = 11439;
    pub const G_ROAD_CHARGE: u32 = 11440;
    pub const G_ROAD_CHARGE_PRICE: u32 = 11441;
    pub const G_ROAD_CHARGE_ULEZ_PRICE: u32 = 11442;
    pub const G_ROAD_CHARGE_WHO_PAYS: u32 = 11443;
    pub const G_ROAD_CHARGE_EXEMPT: u32 = 11444;
    pub const G_ROAD_CHARGE_HOW_TO_PAY: u32 = 11445;
    pub const G_ROAD_CHARGE_BIKES: u32 = 11446;
    pub const G_ROAD_CHARGE_NOT_ALL_DAY: u32 = 11447;
    pub const G_ROAD_CHARGE_CAZ: u32 = 11448;
    pub const G_ROAD_CHARGE_MISSED: u32 = 11449;
    pub const G_TOLL: u32 = 11450;
    pub const G__ROAD_CHARGE_MISS_WORDS: u32 = 11451;
    pub const G__ROAD_CHARGE_OTHER_CITIES: u32 = 11452;
    pub const G__ROAD_CHARGE_PRICE_WORDS: u32 = 11453;
    pub const G__ROAD_CHARGE_PAY_WORDS: u32 = 11454;
    pub const G__ROAD_CHARGE_WHO_WORDS: u32 = 11455;
    pub const G__road_charge: u32 = 11456;
    pub const G__parking_ticket: u32 = 11457;
    pub const G_ANSWERS: u32 = 11458;
    pub const G__NOT_BUYING_SALE: u32 = 11459;
    pub const G__NOT_BUYING: u32 = 11460;
    pub const G_ADVISORY_PASS: u32 = 11461;
    pub const G_NOT_BIKE: u32 = 11462;
    pub const G__NOT_A_TYRE: u32 = 11463;
    pub const G_VEHICLE: u32 = 11464;
    pub const G_MODELS: u32 = 11465;
    pub const G_LEASE_OR_BUY: u32 = 11466;
    pub const G_DASH_CAM_WHAT: u32 = 11467;
    pub const G_DASH_CAM_BUY: u32 = 11468;
    pub const G_DASH_CAM_FIT: u32 = 11469;
    pub const G__dash_cam: u32 = 11470;
    pub const G_WILD_ON_THE_ROAD: u32 = 11471;
    pub const G_LEGAL_ON_THE_ROAD: u32 = 11472;
    pub const G_ALL_ON_THE_ROAD: u32 = 11473;
    pub const G_ANIMAL_ON_THE_ROAD: u32 = 11474;
    pub const G__STRUCK: u32 = 11475;
    pub const G__an_animal_struck: u32 = 11476;
    pub const G__not_a_bike_chat: u32 = 11477;
    pub const G__SELLING_RIVAL: u32 = 11478;
    pub const G__SELLING_BILL: u32 = 11479;
    pub const G__the_selling_is_the_decision: u32 = 11480;
    pub const G__entry: u32 = 11481;
    pub const G__A_HOUSE_SURFACE: u32 = 11482;
    pub const G__A_CAR_ONLY: u32 = 11483;
    pub const G__A_DRIVING_WORD: u32 = 11484;
    pub const G__a_car_is_in_the_line: u32 = 11485;
    pub const G__THE_LINE_NAMES_THE_TEST: u32 = 11486;
    pub const G__the_line_names_the_test: u32 = 11487;
    pub const G__a_room_not_a_car: u32 = 11488;
    pub const G_LEARNING: u32 = 11489;
    pub const G__NOT_A_THING_TO_MOVE: u32 = 11490;
    pub const G_CLEANING: u32 = 11491;
    pub const G__SOMEBODY_ELSES_HOME: u32 = 11492;
    pub const G__a_machine_and_not_a_person: u32 = 11493;
    pub const G__learning: u32 = 11494;
    pub const G__stalling: u32 = 11495;
    pub const G__brakes_cost: u32 = 11496;
    pub const G__CATALYTIC: u32 = 11497;
    pub const G_MIST_REPLY: u32 = 11498;
    pub const G_OIL_LEVEL: u32 = 11499;
    pub const G_OIL_INTERVAL: u32 = 11500;
    pub const G_OIL_CHECK_FREQUENCY: u32 = 11501;
    pub const G_OIL_AMOUNT: u32 = 11502;
    pub const G__OIL_CHECK_WORDS: u32 = 11503;
    pub const G__OIL_INTERVAL_WORDS: u32 = 11504;
    pub const G__OIL_AMOUNT_WORDS: u32 = 11505;
    pub const G__OIL_GRADE_WORDS: u32 = 11506;
    pub const G_OIL_GRADE: u32 = 11507;
    pub const G__OIL_COST_WORDS: u32 = 11508;
    pub const G_OIL_COST: u32 = 11509;
    pub const G__OIL_FILTER_WORDS: u32 = 11510;
    pub const G_OIL_FILTER: u32 = 11511;
    pub const G__OIL_JOB_WORDS: u32 = 11512;
    pub const G_OIL_JOB: u32 = 11513;
    pub const G__OIL_OVERFILL_WORDS: u32 = 11514;
    pub const G_OIL_OVERFILL: u32 = 11515;
    pub const G_TYRE_PRESSURE: u32 = 11516;
    pub const G_TYRE_PRESSURE_FREQUENCY: u32 = 11517;
    pub const G__tyre_pressure_reply: u32 = 11518;
    pub const G__the_abs_is_in_a_car: u32 = 11519;
    pub const G__DASH_LIGHT_TEXTS: u32 = 11520;
    pub const G_CAR_NOUNS: u32 = 11521;
    pub const G_CAR_PARTS: u32 = 11522;
    pub const G_CAR_WEAR: u32 = 11523;
    pub const G_HOME_SURFACE: u32 = 11524;
    pub const G_GARAGE_TRADE: u32 = 11525;
    pub const G__the_trade_is_named: u32 = 11526;
    pub const G_HOUSE_TRADE: u32 = 11527;
    pub const G__names_the_house: u32 = 11528;
    pub const G__words_name_the_trade: u32 = 11529;
    pub const G__dash_light_reply: u32 = 11530;
    pub const G__oil_reply: u32 = 11531;
    pub const G_NO_MOT_FINE: u32 = 11532;
    pub const G_NO_MOT_TO_A_TEST: u32 = 11533;
    pub const G_TO_A_TEST: u32 = 11534;
    pub const G_LEGAL_ASK: u32 = 11535;
    pub const G__A_SEAT_OR_A_CHILD: u32 = 11536;
    pub const G__a_seat_is_what_it_is_about: u32 = 11537;
    pub const G__no_mot: u32 = 11538;
    pub const G__A_BICYCLE: u32 = 11539;
    pub const G__TYRE_PRICE: u32 = 11540;
    pub const G__tyre_price: u32 = 11541;
    pub const G_MOT_FAIL_CLOCK: u32 = 11542;
    pub const G_MOT_FAIL_REPLY: u32 = 11543;
    pub const G__mot_fail_reply: u32 = 11544;
    pub const G__money_against_value: u32 = 11545;
    pub const G_ENTRIES: u32 = 11546;
    pub const G_time_entries: u32 = 11547;
    pub const G_A_CAR_IS_NAMED: u32 = 11548;
    pub const G__a_car_is_named: u32 = 11549;
    pub const G__words_of_a_car_line: u32 = 11550;
    pub const G_WRONG_WITH_IT: u32 = 11551;
    pub const G__says_something_is_wrong: u32 = 11552;
    pub const G__how_to: u32 = 11553;
    pub const G_DRIVING_A_WAY: u32 = 11554;
    pub const G__the_click_on_a_turn: u32 = 11555;
    pub const G__A_DEFINITION_ASK: u32 = 11556;
    pub const G__THE_CLICK_ON_A_TURN_REPLY: u32 = 11557;
    pub const G__CV_JOINT_DEFINITION: u32 = 11558;
}


/// The one card the line asked for: a price, a rule, a payment, a penalty or a city.
///
/// One paragraph answered all of them, so "how much is the congestion charge" got the price,
/// the hours, the ULEZ rule and the Auto Pay tip in one 667-character block, and a Birmingham
/// line got London's rules. The ask decides which card, and the city decides whose rules.
pub fn _road_charge(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1 = rt::get(&{ let o3 = v_reading.clone(); if rt::truthy(&o3) { o3 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if { let mut r4 = false;
    'g4: for x5 in rt::iter(rt::k(K + 3))? {
    let v_word = x5;
    if rt::contains(&v_said, &v_word)? { r4 = true; break 'g4; }
    }
r4 } {
        return Ok(rt::g(n::G_TOLL));
    }
    if { let mut r6 = false;
    'g6: for x7 in rt::iter(rt::k(K + 4))? {
    let v_word = x7;
    if rt::contains(&v_said, &v_word)? { r6 = true; break 'g6; }
    }
r6 } {
        return Ok(rt::g(n::G_ROAD_CHARGE_BIKES));
    }
    if { let mut r8 = false;
    'g8: for x9 in rt::iter(rt::k(K + 5))? {
    let v_word = x9;
    if rt::contains(&v_said, &v_word)? { r8 = true; break 'g8; }
    }
r8 } {
        return Ok(rt::g(n::G_ROAD_CHARGE_NOT_ALL_DAY));
    }
    if { let mut r10 = false;
    'g10: for x11 in rt::iter(&rt::g(n::G__ROAD_CHARGE_OTHER_CITIES))? {
    let v_word = x11;
    if rt::contains(&v_said, &v_word)? { r10 = true; break 'g10; }
    }
r10 } {
        return Ok(rt::g(n::G_ROAD_CHARGE_CAZ));
    }
    if { let mut r12 = false;
    'g12: for x13 in rt::iter(&rt::g(n::G__ROAD_CHARGE_MISS_WORDS))? {
    let v_word = x13;
    if rt::contains(&v_said, &v_word)? { r12 = true; break 'g12; }
    }
r12 } {
        return Ok(rt::g(n::G_ROAD_CHARGE_MISSED));
    }
    if { let mut r14 = false;
    'g14: for x15 in rt::iter(&rt::g(n::G__ROAD_CHARGE_PAY_WORDS))? {
    let v_word = x15;
    if rt::contains(&v_said, &v_word)? { r14 = true; break 'g14; }
    }
r14 } {
        return Ok(rt::g(n::G_ROAD_CHARGE_HOW_TO_PAY));
    }
    if { let mut r16 = false;
    'g16: for x17 in rt::iter(&rt::g(n::G__ROAD_CHARGE_PRICE_WORDS))? {
    let v_word = x17;
    if rt::contains(&v_said, &v_word)? { r16 = true; break 'g16; }
    }
r16 } {
        if (rt::contains(&v_said, rt::k(K + 6 /* ulez */))? && !rt::contains(&v_said, rt::k(K + 7 /* congestion charge */))?) {
            return Ok(rt::g(n::G_ROAD_CHARGE_ULEZ_PRICE));
        }
        return Ok(rt::g(n::G_ROAD_CHARGE_PRICE));
    }
    if { let mut r18 = false;
    'g18: for x19 in rt::iter(rt::k(K + 8))? {
    let v_word = x19;
    if rt::contains(&v_said, &v_word)? { r18 = true; break 'g18; }
    }
r18 } {
        return Ok(rt::g(n::G_ROAD_CHARGE_EXEMPT));
    }
    if { let mut r20 = false;
    'g20: for x21 in rt::iter(&rt::g(n::G__ROAD_CHARGE_WHO_WORDS))? {
    let v_word = x21;
    if rt::contains(&v_said, &v_word)? { r20 = true; break 'g20; }
    }
r20 } {
        return Ok(rt::g(n::G_ROAD_CHARGE_WHO_PAYS));
    }
    if (rt::contains(&v_said, rt::k(K + 6 /* ulez */))? && !rt::contains(&v_said, rt::k(K + 7 /* congestion charge */))?) {
        return Ok(rt::g(n::G_ROAD_CHARGE_ULEZ_PRICE));
    }
    return Ok(rt::g(n::G_ROAD_CHARGE));
}
static SIG__road_charge: rt::Sig = rt::Sig { name: "_road_charge", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// The ticket, defined first when the line asks what one is.
///
/// "what is a penalty charge notice" was answered with the appeal steps alone, so the thing a
/// person had just been handed was never said. The steps are the answer to "how do i appeal
/// it" and stay as they are; a definition ask gets the definition in front of them. The
/// possessive keeps the steps: "what is my parking ticket for" is about their own notice.
pub fn _parking_ticket(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_asks = V::Undef;
    let mut v_said = V::Undef;
    v_asks = { let o22 = rt::get(&{ let o24 = v_reading.clone(); if rt::truthy(&o24) { o24 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 10 /* asks */))?; if rt::truthy(&o22) { o22 } else { rt::k(K + 9).clone() } };
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o25 = rt::get(&{ let o27 = v_reading.clone(); if rt::truthy(&o27) { o27 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o25) { o25 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if (rt::contains(&v_asks, rt::k(K + 11 /* definition */))? && !{ let mut r28 = false;
    'g28: for x29 in rt::iter(rt::k(K + 12))? {
    let v_word = x29;
    if rt::contains(&rt::split(&v_said)?, &v_word)? { r28 = true; break 'g28; }
    }
r28 }) {
        return Ok(rt::g(n::G_PARKING_TICKET_IS));
    }
    return Ok(rt::g(n::G_PARKING_TICKET));
}
static SIG__parking_ticket: rt::Sig = rt::Sig { name: "_parking_ticket", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// The card is the buying question; the rest is where it goes and how it is wired.
pub fn _dash_cam(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::join(rt::k(K + 0 /*   */), { let mut l30: Vec<V> = Vec::new();
    for x31 in rt::iter(&V::tuple(vec![rt::get(&v_understood, rt::k(K + 13 /* text */))?, rt::get(&v_understood, rt::k(K + 2 /* clean */))?]))? {
    let v_part = x31;
    l30.push(rt::str(&{ let o32 = v_part.clone(); if rt::truthy(&o32) { o32 } else { rt::k(K + 1 /*  */).clone() } }));
    }
l30 })?)?;
    if { let mut r33 = false;
    'g33: for x34 in rt::iter(rt::k(K + 14))? {
    let v_word = x34;
    if rt::contains(&v_text, &v_word)? { r33 = true; break 'g33; }
    }
r33 } {
        return Ok(rt::g(n::G_DASH_CAM_BUY));
    }
    if { let mut r35 = false;
    'g35: for x36 in rt::iter(rt::k(K + 15))? {
    let v_word = x36;
    if rt::contains(&v_text, &v_word)? { r35 = true; break 'g35; }
    }
r35 } {
        return Ok(rt::g(n::G_DASH_CAM_WHAT));
    }
    return Ok(rt::g(n::G_DASH_CAM_FIT));
}
static SIG__dash_cam: rt::Sig = rt::Sig { name: "_dash_cam", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _an_animal_struck(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::rem(rt::k(K + 16 /*  %s  */), &rt::lower(&rt::str(&{ let o37 = v_line.clone(); if rt::truthy(&o37) { o37 } else { rt::k(K + 1 /*  */).clone() } }))?)?;
    if !{ let mut r38 = false;
    'g38: for x39 in rt::iter(&rt::g(n::G_ALL_ON_THE_ROAD))? {
    let v_animal = x39;
    if rt::contains(&v_said, &rt::rem(rt::k(K + 16 /*  %s  */), &v_animal)?)? { r38 = true; break 'g38; }
    }
r38 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r40 = false;
    'g40: for x41 in rt::iter(&rt::g(n::G__STRUCK))? {
    let v_cue = x41;
    if rt::contains(&v_said, &rt::rem(rt::k(K + 16 /*  %s  */), &v_cue)?)? { r40 = true; break 'g40; }
    }
r40 }));
}
static SIG__an_animal_struck: rt::Sig = rt::Sig { name: "_an_animal_struck", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// False when the conversation is on a bicycle and this line is a follow-up to it.
///
/// A car brake row and a bike brake row are keyed on the same part, and a follow-up says
/// "replace" without saying which vehicle: after "my bike brake cable snapped", "how hard is it
/// to replace" was written out with the topic's short subject ("brake") and answered with the
/// car front-pad price. The bike table has the cable answer; the car table stands down when the
/// line before it named a bicycle unless this line names a motor vehicle of its own.
pub fn _not_a_bike_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_above = V::Undef;
    let mut v_said = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(true));
    }
    v_above = rt::lower(&rt::str(&{ let o42 = rt::get(&{ let o44 = rt::get(&v_understood, rt::k(K + 17 /* leans_on */))?; if rt::truthy(&o44) { o44 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 13 /* text */))?; if rt::truthy(&o42) { o42 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if !rt::contains(&v_above, rt::k(K + 18 /* cable */))? {
        return Ok(V::Bool(true));
    }
    if !{ let mut r45 = false;
    'g45: for x46 in rt::iter(rt::k(K + 19))? {
    let v_word = x46;
    if rt::contains(&v_above, &v_word)? { r45 = true; break 'g45; }
    }
r45 } {
        return Ok(V::Bool(true));
    }
    v_said = rt::lower(&rt::str(&{ let o48 = rt::get(&v_understood, rt::k(K + 2 /* clean */))?; if rt::truthy(&o48) { o48 } else { { let o47 = rt::get(&v_understood, rt::k(K + 13 /* text */))?; if rt::truthy(&o47) { o47 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    return Ok(V::Bool({ let mut r49 = false;
    'g49: for x50 in rt::iter(rt::k(K + 20))? {
    let v_word = x50;
    if rt::contains(&v_said, &v_word)? { r49 = true; break 'g49; }
    }
r49 }));
}
static SIG__not_a_bike_chat: rt::Sig = rt::Sig { name: "_not_a_bike_chat", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the line is choosing between selling the car and keeping or mending it.
pub fn _the_selling_is_the_decision(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::add(&rt::add(rt::k(K + 0 /*   */), &{ let o52 = rt::get(&v_understood, rt::k(K + 2 /* clean */))?; if rt::truthy(&o52) { o52 } else { { let o51 = rt::get(&v_understood, rt::k(K + 21 /* plain */))?; if rt::truthy(&o51) { o51 } else { rt::k(K + 1 /*  */).clone() } } } })?, rt::k(K + 0 /*   */))?;
    if { let mut r53 = false;
    'g53: for x54 in rt::iter(&rt::g(n::G__SELLING_BILL))? {
    let v_w = x54;
    if rt::contains(&v_text, &v_w)? { r53 = true; break 'g53; }
    }
r53 } {
        return Ok(V::Bool(false));
    }
    if !(rt::contains(&v_text, rt::k(K + 22 /*  or  */))? || rt::contains(&v_text, rt::k(K + 23 /* should i */))?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::is_none(&rt::method(&rt::g(n::G__SELLING_RIVAL), "search", &[v_text.clone()], &[])?)));
}
static SIG__the_selling_is_the_decision: rt::Sig = rt::Sig { name: "_the_selling_is_the_decision", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _entry(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_name = a[0].clone();
    let mut v_keys = a[1].clone();
    let mut v_reply = a[2].clone();
    let mut v_avoid = a[3].clone();
    let mut v_kw = a[4].clone();
    let mut v_ask = V::Undef;
    let mut v_bike_words = V::Undef;
    v_ask = rt::get(&v_kw, rt::k(K + 24 /* ask */))?;
    if rt::truthy(&v_ask) {
        let w55 = rt::add(&rt::b(B::tuple, &[v_ask.clone()], &[])?, &rt::g(n::G_MODELS))?;
        rt::set_index(&v_kw, rt::k(K + 24 /* ask */), w55)?;
    }
    v_bike_words = if rt::truthy(&rt::method(&v_kw, "pop", &[rt::k(K + 25 /* bikes */).clone(), V::Bool(false)], &[])?) { rt::k(K + 9).clone() } else { rt::g(n::G_NOT_BIKE) };
    return Ok(rt::call(&rt::g(crate::knowledge::lookup::n::G_entry), &[v_name.clone(), rt::add(&rt::b(B::tuple, &[v_keys.clone()], &[])?, &V::tuple(vec![rt::g(n::G_VEHICLE), rt::g(n::G_MODELS)]))?, v_reply.clone()], &{ let mut w56: Vec<(&'static str, V)> = Vec::new(); w56.push(("avoid", rt::b(B::tuple, &[rt::b(B::dict_fromkeys, &[rt::add(&rt::add(&rt::b(B::tuple, &[v_avoid.clone()], &[])?, &v_bike_words)?, &rt::g(n::G_LEASE_OR_BUY))?], &[])?], &[])?)); w56.extend(rt::keywords(&v_kw)?); w56 })?);
}
static SIG__entry: rt::Sig = rt::Sig { name: "_entry", params: &["name", "keys", "reply", "avoid"], positional: 4, vararg: false, kwarg: true };

/// False when the line is about being out at night rather than about driving in it.
///
/// A guard is asked on readings of the line, not only on the line as typed, and one of those
/// readings carries the words without a `text` (the context the line leans on). A guard that
/// reads nothing has to answer True, or it stands the row down for the reading the conversation
/// actually matches on: "what about when someone comes the other way with full beam on" after
/// "is it harder to drive at night" lost the card that way, with the driving word in the line.
pub fn _a_car_is_in_the_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(true));
    }
    v_said = rt::lower(&rt::join(rt::k(K + 0 /*   */), { let mut l57: Vec<V> = Vec::new();
    for x58 in rt::iter(&V::tuple(vec![rt::get(&v_understood, rt::k(K + 13 /* text */))?, rt::get(&v_understood, rt::k(K + 2 /* clean */))?, rt::get(&v_understood, rt::k(K + 26 /* raw */))?, rt::join(rt::k(K + 0 /*   */), { let mut l59: Vec<V> = Vec::new();
    for x60 in rt::iter(&{ let o61 = rt::get(&v_understood, rt::k(K + 27 /* words */))?; if rt::truthy(&o61) { o61 } else { rt::k(K + 9).clone() } })? {
    let v_word = x60;
    l59.push(rt::str(&v_word));
    }
l59 })?]))? {
    let v_part = x58;
    if !rt::truthy(&v_part) { continue; }
    l57.push(rt::str(&v_part));
    }
l57 })?)?;
    if !rt::truthy(&rt::strip(&v_said)?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_DRIVING_WORD), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r62 = false;
    'g62: for x63 in rt::iter(&rt::add(&rt::g(n::G__A_CAR_ONLY), &rt::b(B::tuple, &[rt::g(n::G_MODELS)], &[])?)?)? {
    let v_part = x63;
    if rt::contains(&rt::rem(rt::k(K + 16 /*  %s  */), &v_said)?, &rt::rem(rt::k(K + 16 /*  %s  */), &v_part)?)? { r62 = true; break 'g62; }
    }
r62 }));
}
static SIG__a_car_is_in_the_line: rt::Sig = rt::Sig { name: "_a_car_is_in_the_line", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line typed itself names the MOT or handing the car over, not just the car.
///
/// "its a 2011 fiesta", after "my car keeps failing its mot", is a question about that car's
/// faults; the prep list is not what it asked. A follow-up that does mean it says so: "what
/// should i do before i take it in".
pub fn _the_line_names_the_test(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_said = { let o65 = rt::get(&v_understood, rt::k(K + 13 /* text */))?; if rt::truthy(&o65) { o65 } else { { let o64 = rt::get(&v_understood, rt::k(K + 2 /* clean */))?; if rt::truthy(&o64) { o64 } else { rt::k(K + 1 /*  */).clone() } } } };
    if !rt::truthy(&v_said) {
        v_said = rt::join(rt::k(K + 0 /*   */), { let mut l66: Vec<V> = Vec::new();
        for x67 in rt::iter(&{ let o68 = rt::get(&v_understood, rt::k(K + 27 /* words */))?; if rt::truthy(&o68) { o68 } else { rt::k(K + 9).clone() } })? {
        let v_word = x67;
        l66.push(rt::str(&v_word));
        }
l66 })?;
    }
    v_said = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::method(&rt::method(&rt::lower(&rt::str(&v_said))?, "replace", &[rt::k(K + 28 /* , */).clone(), rt::k(K + 0 /*   */).clone()], &[])?, "replace", &[rt::k(K + 29 /* . */).clone(), rt::k(K + 0 /*   */).clone()], &[])?)?, rt::k(K + 0 /*   */))?;
    return Ok(V::Bool({ let mut r69 = false;
    'g69: for x70 in rt::iter(&rt::g(n::G__THE_LINE_NAMES_THE_TEST))? {
    let v_part = x70;
    if rt::contains(&v_said, &v_part)? { r69 = true; break 'g69; }
    }
r69 }));
}
static SIG__the_line_names_the_test: rt::Sig = rt::Sig { name: "_the_line_names_the_test", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the line is a room that mists up rather than a car that leaks.
pub fn _a_room_not_a_car(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::rem(rt::k(K + 16 /*  %s  */), &rt::lower(&rt::str(&{ let o71 = rt::get(&v_understood, rt::k(K + 13 /* text */))?; if rt::truthy(&o71) { o71 } else { rt::k(K + 1 /*  */).clone() } }))?)?;
    if { let mut r72 = false;
    'g72: for x73 in rt::iter(&rt::g(n::G__A_CAR_ONLY))? {
    let v_part = x73;
    if rt::contains(&v_said, &rt::rem(rt::k(K + 16 /*  %s  */), &v_part)?)? { r72 = true; break 'g72; }
    }
r72 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!{ let mut r74 = false;
    'g74: for x75 in rt::iter(&rt::g(n::G__A_HOUSE_SURFACE))? {
    let v_surface = x75;
    if rt::contains(&v_said, &rt::rem(rt::k(K + 16 /*  %s  */), &v_surface)?)? { r74 = true; break 'g74; }
    }
r74 }));
}
static SIG__a_room_not_a_car: rt::Sig = rt::Sig { name: "_a_room_not_a_car", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True unless the line's "home" is where somebody lives or is being looked after.
pub fn _a_machine_and_not_a_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(true));
    }
    v_said = { let o77 = rt::get(&v_understood, rt::k(K + 13 /* text */))?; if rt::truthy(&o77) { o77 } else { rt::method(rt::k(K + 0 /*   */), "join", &[{ let o76 = rt::get(&v_understood, rt::k(K + 27 /* words */))?; if rt::truthy(&o76) { o76 } else { rt::k(K + 9).clone() } }], &[])? } };
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__SOMEBODY_ELSES_HOME), "search", &[rt::str(&v_said)], &[])?)));
}
static SIG__a_machine_and_not_a_person: rt::Sig = rt::Sig { name: "_a_machine_and_not_a_person", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when this conversation is someone learning to drive rather than a car fault.
pub fn _learning(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    v_turns = { let o78 = rt::get(&{ let o80 = v_memory.clone(); if rt::truthy(&o80) { o80 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 30 /* turns */))?; if rt::truthy(&o78) { o78 } else { V::list(vec![]) } };
    'l82: for x81 in rt::iter(&rt::slice(&v_turns, &V::Int(-6), &V::None, &V::None)?)? {
        v_turn = x81;
        if rt::isa(&v_turn, &[B::dict]) {
            v_said = rt::lower(&{ let o83 = rt::get(&v_turn, rt::k(K + 31 /* user */))?; if rt::truthy(&o83) { o83 } else { rt::k(K + 1 /*  */).clone() } })?;
            if { let mut r84 = false;
            'g84: for x85 in rt::iter(&rt::g(n::G_LEARNING))? {
            let v_phrase = x85;
            if rt::contains(&v_said, &v_phrase)? { r84 = true; break 'g84; }
            }
r84 } {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__learning: rt::Sig = rt::Sig { name: "_learning", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// A car that stalls by itself; a learner's stall is a different question.
pub fn _stalling(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    if rt::truthy(&self::_learning(&[v_memory.clone()])?) {
        return Ok(V::None);
    }
    return Ok(rt::k(K + 32).clone());
}
static SIG__stalling: rt::Sig = rt::Sig { name: "_stalling", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// How long pads last is the same pair of pads as what they cost, and both get asked.
///
/// "how long do brake pads last" was answered with the price, because the cost card held "how
/// long" as a buying word. The life is the mileage question and the price is the quote question,
/// so one card gives whichever the line asked for.
pub fn _brakes_cost(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_asked_life = V::Undef;
    v_understood = { let o87 = v_understood.clone(); if rt::truthy(&o87) { o87 } else { V::dict(rt::Dict::default()) } };
    v_line = rt::lower(&rt::join(rt::k(K + 0 /*   */), { let mut l88: Vec<V> = Vec::new();
    for x89 in rt::iter(rt::k(K + 33))? {
    let v_key = x89;
    l88.push(rt::str(&{ let o90 = rt::get(&v_understood, &v_key)?; if rt::truthy(&o90) { o90 } else { rt::k(K + 1 /*  */).clone() } }));
    }
l88 })?)?;
    if !rt::truthy(&v_line) {
        v_turns = { let o91 = rt::get(&{ let o93 = v_memory.clone(); if rt::truthy(&o93) { o93 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 30 /* turns */))?; if rt::truthy(&o91) { o91 } else { V::list(vec![]) } };
        if (rt::truthy(&v_turns) && rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict])) {
            v_line = rt::lower(&{ let o94 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 31 /* user */))?; if rt::truthy(&o94) { o94 } else { rt::k(K + 1 /*  */).clone() } })?;
        }
    }
    v_asked_life = V::Bool({ let mut r95 = false;
    'g95: for x96 in rt::iter(rt::k(K + 34))? {
    let v_word = x96;
    if rt::contains(&v_line, &v_word)? { r95 = true; break 'g95; }
    }
r95 });
    if rt::truthy(&v_asked_life) {
        return Ok(rt::k(K + 35).clone());
    }
    return Ok(rt::k(K + 36).clone());
}
static SIG__brakes_cost: rt::Sig = rt::Sig { name: "_brakes_cost", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The pressures, or the interval first for a line that asks how often to check them.
pub fn _tyre_pressure_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    if rt::truthy(&crate::knowledge::lookup::asks_how_often(&[v_understood.clone()])?) {
        return Ok(rt::g(n::G_TYRE_PRESSURE_FREQUENCY));
    }
    return Ok(rt::g(n::G_TYRE_PRESSURE));
}
static SIG__tyre_pressure_reply: rt::Sig = rt::Sig { name: "_tyre_pressure_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A bare "abs" is the brake system when the line says a light, a dash or a car.
pub fn _the_abs_is_in_a_car(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o100 = rt::get(&{ let o102 = v_understood.clone(); if rt::truthy(&o102) { o102 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o100) { o100 } else { { let o97 = rt::get(&{ let o99 = v_understood.clone(); if rt::truthy(&o99) { o99 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 13 /* text */))?; if rt::truthy(&o97) { o97 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    if !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 37 /* \\babs\\b */).clone(), v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 38).clone(), v_text.clone()], &[])?)));
}
static SIG__the_abs_is_in_a_car: rt::Sig = rt::Sig { name: "_the_abs_is_in_a_car", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when nothing in the line is the house's job and the garage is the reading left.
///
/// Three ways in, and the third was the one missing:
///
/// 1. The line names a car, a part, a garage or a car's damage. The reading is the cheap one
///    ahead of it because a follow-up names nothing: "its a 2014 fiesta petrol" then "how much
///    roughly to fix it" is still a car being mended.
/// 2. The line it leans on names one of those, because that is where a follow-up's subject
///    lives: "my wing mirror got knocked off" then "how much to fix it" is still a mirror.
/// 3. Nothing names anything. "how much does a repair usually cost" is the line people send with
///    no car and no house in it, and the garage's labour rate is the answer that stands; punting
///    gives them nothing. So the row stands down on a house trade being named, not on silence.
pub fn _the_trade_is_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_leaned = V::Undef;
    if rt::eq_str(&rt::str(&{ let o103 = rt::get(&{ let o105 = v_understood.clone(); if rt::truthy(&o105) { o105 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 40 /* topic */))?; if rt::truthy(&o103) { o103 } else { rt::k(K + 1 /*  */).clone() } }), "cars") {
        return Ok(V::Bool(true));
    }
    v_said = rt::lower(&rt::join(rt::k(K + 0 /*   */), { let mut l106: Vec<V> = Vec::new();
    for x107 in { let mut l108: Vec<V> = Vec::new();
    for x109 in rt::iter(rt::k(K + 41))? {
    let v_key = x109;
    l108.push(rt::get(&{ let o111 = v_understood.clone(); if rt::truthy(&o111) { o111 } else { V::dict(rt::Dict::default()) } }, &v_key)?);
    }
l108 }.into_iter() {
    let v_value = x107;
    if !rt::isa(&v_value, &[B::str]) { continue; }
    l106.push(rt::str(&v_value));
    }
l106 })?)?;
    if rt::truthy(&self::_words_name_the_trade(&[v_said.clone()])?) {
        return Ok(V::Bool(true));
    }
    v_leaned = rt::str(&{ let o112 = rt::get(&{ let o114 = rt::get(&{ let o116 = v_understood.clone(); if rt::truthy(&o116) { o116 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 17 /* leans_on */))?; if rt::truthy(&o114) { o114 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 13 /* text */))?; if rt::truthy(&o112) { o112 } else { rt::k(K + 1 /*  */).clone() } });
    if (rt::truthy(&v_leaned) && rt::truthy(&self::_words_name_the_trade(&[v_leaned.clone()])?)) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!(rt::truthy(&self::_names_the_house(&[v_said.clone()])?) || rt::truthy(&self::_names_the_house(&[v_leaned.clone()])?))));
}
static SIG__the_trade_is_named: rt::Sig = rt::Sig { name: "_the_trade_is_named", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when these words name something in the house that a trade repairs.
pub fn _names_the_house(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o117 = v_text.clone(); if rt::truthy(&o117) { o117 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)?, rt::k(K + 0 /*   */))?;
    return Ok(V::Bool({ let mut r118 = false;
    'g118: for x119 in rt::iter(&rt::g(n::G_HOUSE_TRADE))? {
    let v_word = x119;
    if rt::contains(&v_said, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_word)?, rt::k(K + 0 /*   */))?)? { r118 = true; break 'g118; }
    }
r118 }));
}
static SIG__names_the_house: rt::Sig = rt::Sig { name: "_names_the_house", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when these words on their own name a car, a part, a garage, or a car's damage.
pub fn _words_name_the_trade(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_house = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o120 = v_text.clone(); if rt::truthy(&o120) { o120 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)?, rt::k(K + 0 /*   */))?;
    v_house = V::Bool({ let mut r121 = false;
    'g121: for x122 in rt::iter(&rt::g(n::G_HOME_SURFACE))? {
    let v_word = x122;
    if rt::contains(&v_said, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_word)?, rt::k(K + 0 /*   */))?)? { r121 = true; break 'g121; }
    }
r121 });
    if (!rt::truthy(&v_house) && { let mut r123 = false;
    'g123: for x124 in rt::iter(&rt::g(n::G_CAR_WEAR))? {
    let v_word = x124;
    if rt::contains(&v_said, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_word)?, rt::k(K + 0 /*   */))?)? { r123 = true; break 'g123; }
    }
r123 }) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r125 = false;
    'g125: for x126 in rt::iter(&rt::g(n::G_GARAGE_TRADE))? {
    let v_word = x126;
    if rt::contains(&v_said, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_word)?, rt::k(K + 0 /*   */))?)? { r125 = true; break 'g125; }
    }
r125 }));
}
static SIG__words_name_the_trade: rt::Sig = rt::Sig { name: "_words_name_the_trade", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The light the line named, or the general warning-light answer if none of them match.
pub fn _dash_light_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    let mut v_text = V::Undef;
    v_said = crate::knowledge::lookup::the_line(&[v_understood.clone()])?;
    'l128: for x127 in rt::iter(&rt::g(n::G__DASH_LIGHT_TEXTS))? {
        let w129 = x127;
        let u129 = rt::unpack(&w129, 2)?;
        v_words = u129[0].clone();
        v_text = u129[1].clone();
        if { let mut r130 = false;
        'g130: for x131 in rt::iter(&v_words)? {
        let v_word = x131;
        if rt::contains(&v_said, &v_word)? { r130 = true; break 'g130; }
        }
r130 } {
            return Ok(v_text.clone());
        }
    }
    return Ok(rt::k(K + 42).clone());
}
static SIG__dash_light_reply: rt::Sig = rt::Sig { name: "_dash_light_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The oil answer: the change interval, the amount it takes, or the dipstick, by the ask.
pub fn _oil_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_answer = V::Undef;
    v_said = crate::knowledge::lookup::the_line(&[v_understood.clone()])?;
    if { let mut r132 = false;
    'g132: for x133 in rt::iter(&rt::g(n::G__OIL_COST_WORDS))? {
    let v_word = x133;
    if rt::contains(&v_said, &v_word)? { r132 = true; break 'g132; }
    }
r132 } {
        return Ok(rt::g(n::G_OIL_COST));
    }
    if { let mut r134 = false;
    'g134: for x135 in rt::iter(&rt::g(n::G__OIL_FILTER_WORDS))? {
    let v_word = x135;
    if rt::contains(&v_said, &v_word)? { r134 = true; break 'g134; }
    }
r134 } {
        return Ok(rt::g(n::G_OIL_FILTER));
    }
    if { let mut r136 = false;
    'g136: for x137 in rt::iter(&rt::g(n::G__OIL_GRADE_WORDS))? {
    let v_word = x137;
    if rt::contains(&v_said, &v_word)? { r136 = true; break 'g136; }
    }
r136 } {
        return Ok(rt::g(n::G_OIL_GRADE));
    }
    if { let mut r138 = false;
    'g138: for x139 in rt::iter(&rt::g(n::G__OIL_JOB_WORDS))? {
    let v_word = x139;
    if rt::contains(&v_said, &v_word)? { r138 = true; break 'g138; }
    }
r138 } {
        return Ok(rt::g(n::G_OIL_JOB));
    }
    if { let mut r140 = false;
    'g140: for x141 in rt::iter(&rt::g(n::G__OIL_OVERFILL_WORDS))? {
    let v_word = x141;
    if rt::contains(&v_said, &v_word)? { r140 = true; break 'g140; }
    }
r140 } {
        return Ok(rt::g(n::G_OIL_OVERFILL));
    }
    if { let mut r142 = false;
    'g142: for x143 in rt::iter(&rt::g(n::G__OIL_AMOUNT_WORDS))? {
    let v_word = x143;
    if rt::contains(&v_said, &v_word)? { r142 = true; break 'g142; }
    }
r142 } {
        return Ok(rt::g(n::G_OIL_AMOUNT));
    }
    if { let mut r144 = false;
    'g144: for x145 in rt::iter(&rt::g(n::G__OIL_CHECK_WORDS))? {
    let v_word = x145;
    if rt::contains(&v_said, &v_word)? { r144 = true; break 'g144; }
    }
r144 } {
        if rt::truthy(&crate::knowledge::lookup::asks_how_often(&[v_said.clone()])?) {
            return Ok(rt::g(n::G_OIL_CHECK_FREQUENCY));
        }
        return Ok(rt::g(n::G_OIL_LEVEL));
    }
    if { let mut r146 = false;
    'g146: for x147 in rt::iter(&rt::g(n::G__OIL_INTERVAL_WORDS))? {
    let v_word = x147;
    if rt::contains(&v_said, &v_word)? { r146 = true; break 'g146; }
    }
r146 } {
        return Ok(rt::g(n::G_OIL_INTERVAL));
    }
    v_turns = { let o148 = rt::get(&{ let o150 = v_memory.clone(); if rt::truthy(&o150) { o150 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 30 /* turns */))?; if rt::truthy(&o148) { o148 } else { V::list(vec![]) } };
    v_last = if (rt::truthy(&v_turns) && rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict])) { rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 43 /* bot */))? } else { rt::k(K + 1 /*  */).clone() };
    if rt::isa(&v_last, &[B::str]) {
        'l152: for x151 in rt::iter(&V::tuple(vec![rt::g(n::G_OIL_INTERVAL), rt::g(n::G_OIL_AMOUNT)]))? {
            v_answer = x151;
            if rt::contains(&v_last, &rt::index(&rt::method(&v_answer, "split", &[rt::k(K + 29 /* . */).clone()], &[])?, &V::Int(0))?)? {
                return Ok(v_answer.clone());
            }
        }
    }
    return Ok(rt::g(n::G_OIL_LEVEL));
}
static SIG__oil_reply: rt::Sig = rt::Sig { name: "_oil_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The seat or the child has to be in the line, or in the line it follows.
pub fn _a_seat_is_what_it_is_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_lean = V::Undef;
    v_line = rt::join(rt::k(K + 0 /*   */), { let mut l153: Vec<V> = Vec::new();
    for x154 in rt::iter(&{ let o155 = rt::get(&{ let o157 = v_understood.clone(); if rt::truthy(&o157) { o157 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 27 /* words */))?; if rt::truthy(&o155) { o155 } else { rt::k(K + 9).clone() } })? {
    let v_word = x154;
    l153.push(rt::str(&v_word));
    }
l153 })?;
    if rt::truthy(&rt::method(&rt::g(n::G__A_SEAT_OR_A_CHILD), "search", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    v_lean = { let o159 = rt::get(&{ let o161 = v_understood.clone(); if rt::truthy(&o161) { o161 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 17 /* leans_on */))?; if rt::truthy(&o159) { o159 } else { V::dict(rt::Dict::default()) } };
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__A_SEAT_OR_A_CHILD), "search", &[rt::join(rt::k(K + 0 /*   */), { let mut l162: Vec<V> = Vec::new();
    for x163 in rt::iter(&{ let o164 = rt::get(&v_lean, rt::k(K + 27 /* words */))?; if rt::truthy(&o164) { o164 } else { rt::k(K + 9).clone() } })? {
    let v_word = x163;
    l162.push(rt::str(&v_word));
    }
l162 })?], &[])?)));
}
static SIG__a_seat_is_what_it_is_about: rt::Sig = rt::Sig { name: "_a_seat_is_what_it_is_about", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// A lapsed MOT, answered from the half of it the person asked about.
pub fn _no_mot(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    v_line = rt::lower(&{ let o166 = rt::get(&v_understood, rt::k(K + 2 /* clean */))?; if rt::truthy(&o166) { o166 } else { { let o165 = rt::get(&v_understood, rt::k(K + 13 /* text */))?; if rt::truthy(&o165) { o165 } else { rt::k(K + 1 /*  */).clone() } } } })?;
    if ({ let mut r167 = false;
    'g167: for x168 in rt::iter(&rt::g(n::G_TO_A_TEST))? {
    let v_word = x168;
    if rt::contains(&v_line, &v_word)? { r167 = true; break 'g167; }
    }
r167 } && { let mut r169 = false;
    'g169: for x170 in rt::iter(&rt::g(n::G_LEGAL_ASK))? {
    let v_word = x170;
    if rt::contains(&v_line, &v_word)? { r169 = true; break 'g169; }
    }
r169 }) {
        return Ok(rt::g(n::G_NO_MOT_TO_A_TEST));
    }
    return Ok(rt::g(n::G_NO_MOT_FINE));
}
static SIG__no_mot: rt::Sig = rt::Sig { name: "_no_mot", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// What a car tyre costs, or nothing when the person has been talking about a bicycle.
pub fn _tyre_price(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_said = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 30 /* turns */))? } else { V::None };
    v_said = rt::lower(&rt::join(rt::k(K + 0 /*   */), { let mut l171: Vec<V> = Vec::new();
    for x172 in rt::iter(&rt::slice(&{ let o173 = v_turns.clone(); if rt::truthy(&o173) { o173 } else { V::list(vec![]) } }, &V::Int(-4), &V::None, &V::None)?)? {
    let v_turn = x172;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l171.push(rt::str(&{ let o174 = rt::get(&v_turn, rt::k(K + 31 /* user */))?; if rt::truthy(&o174) { o174 } else { rt::k(K + 1 /*  */).clone() } }));
    }
l171 })?)?;
    if { let mut r175 = false;
    'g175: for x176 in rt::iter(&rt::g(n::G__A_BICYCLE))? {
    let v_word = x176;
    if rt::contains(&v_said, &v_word)? { r175 = true; break 'g175; }
    }
r175 } {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    return Ok(rt::g(n::G__TYRE_PRICE));
}
static SIG__tyre_price: rt::Sig = rt::Sig { name: "_tyre_price", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The sheet, with the clock in front of it when the line asks how long there is.
pub fn _mot_fail_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_asks = V::Undef;
    v_asks = rt::b(B::set, &[{ let o177 = rt::get(&{ let o179 = v_understood.clone(); if rt::truthy(&o179) { o179 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 10 /* asks */))?; if rt::truthy(&o177) { o177 } else { rt::k(K + 9).clone() } }], &[])?;
    if (rt::contains(&v_asks, rt::k(K + 44 /* how_long */))? || rt::contains(&v_asks, rt::k(K + 45 /* how_much */))?) {
        return Ok(rt::add(&rt::g(n::G_MOT_FAIL_CLOCK), &rt::g(n::G_MOT_FAIL_REPLY))?);
    }
    return Ok(rt::g(n::G_MOT_FAIL_REPLY));
}
static SIG__mot_fail_reply: rt::Sig = rt::Sig { name: "_mot_fail_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The repair-or-let-it-go decision, said in the person's own number when they gave one.
///
/// The card used to say "money against value" without ever using the quote the person
/// brought: "my car needs 900 pounds of work should i sell it" got the general rule and no
/// mention of £900. With one figure in the line, the same rule can be said in it - the
/// repair is the bigger number once the car would sell for less than about twice it. Two
/// figures can be the car and the repair ("cost me 2000 and the garage wants 900"), and
/// guessing which is which would say the wrong thing, so with two the general rule stands.
pub fn _money_against_value(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_figures = V::Undef;
    let mut v_number = V::Undef;
    let mut v_value = V::Undef;
    let mut v_figure = V::Undef;
    v_figures = V::list(vec![]);
    'l182: for x180 in rt::iter(&{ let o181 = rt::get(&v_understood, rt::k(K + 46 /* numbers */))?; if rt::truthy(&o181) { o181 } else { rt::k(K + 9).clone() } })? {
        v_number = x180;
        v_value = rt::get(&v_number, rt::k(K + 47 /* value */))?;
        if (rt::isa(&v_value, &[B::int, B::float]) && rt::ge(&v_value, &V::Int(150))?) {
            let _ = rt::method(&v_figures, "append", &[rt::b(B::int, &[v_value.clone()], &[])?], &[])?;
        }
    }
    if rt::eq(&V::int(rt::len(&v_figures)?), &V::Int(1)) {
        v_figure = rt::index(&v_figures, &V::Int(0))?;
        return Ok(rt::rem(rt::k(K + 48), &V::tuple(vec![rt::b(B::format, &[v_figure.clone(), rt::k(K + 28 /* , */).clone()], &[])?, rt::b(B::format, &[rt::mul(&v_figure, &V::Int(2))?, rt::k(K + 28 /* , */).clone()], &[])?]))?);
    }
    return Ok(rt::k(K + 49).clone());
}
static SIG__money_against_value: rt::Sig = rt::Sig { name: "_money_against_value", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _a_car_is_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_read = V::Undef;
    let mut v_words = V::Undef;
    v_read = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_words = rt::b(B::set, &[self::_words_of_a_car_line(&[v_read.clone()])?], &[])?;
    return Ok(V::Bool({ let mut r184 = false;
    'g184: for x185 in rt::iter(&rt::g(n::G_A_CAR_IS_NAMED))? {
    let v_word = x185;
    if (rt::contains(&v_words, &v_word)? || (rt::contains(&v_word, rt::k(K + 0 /*   */))? && rt::contains(&rt::method(rt::k(K + 0 /*   */), "join", &[v_words.clone()], &[])?, &v_word)?)) { r184 = true; break 'g184; }
    }
r184 }));
}
static SIG__a_car_is_named: rt::Sig = rt::Sig { name: "_a_car_is_named", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _words_of_a_car_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_read = a[0].clone();
    let mut v_clean = V::Undef;
    v_clean = rt::lower(&rt::str(&{ let o187 = rt::get(&v_read, rt::k(K + 2 /* clean */))?; if rt::truthy(&o187) { o187 } else { { let o186 = rt::get(&v_read, rt::k(K + 13 /* text */))?; if rt::truthy(&o186) { o186 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    v_clean = rt::b(B::re_sub, &[rt::k(K + 50 /* [^a-z0-9% ] */).clone(), rt::k(K + 0 /*   */).clone(), v_clean.clone()], &[])?;
    return Ok(V::list({ let mut l188: Vec<V> = Vec::new();
    for x189 in rt::iter(&rt::split(&v_clean)?)? {
    let v_word = x189;
    if !rt::truthy(&v_word) { continue; }
    l188.push(v_word.clone());
    }
l188 }));
}
static SIG__words_of_a_car_line: rt::Sig = rt::Sig { name: "_words_of_a_car_line", params: &["read"], positional: 1, vararg: false, kwarg: false };

pub fn _says_something_is_wrong(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_line = V::Undef;
    v_line = rt::add(rt::k(K + 0 /*   */), &rt::lower(&{ let o193 = rt::get(&{ let o195 = v_understood.clone(); if rt::truthy(&o195) { o195 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o193) { o193 } else { { let o190 = rt::get(&{ let o192 = v_understood.clone(); if rt::truthy(&o192) { o192 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 13 /* text */))?; if rt::truthy(&o190) { o190 } else { rt::k(K + 1 /*  */).clone() } } } })?)?;
    return Ok(V::Bool({ let mut r196 = false;
    'g196: for x197 in rt::iter(&rt::g(n::G_WRONG_WITH_IT))? {
    let v_shape = x197;
    if rt::contains(&v_line, &v_shape)? { r196 = true; break 'g196; }
    }
r196 }));
}
static SIG__says_something_is_wrong: rt::Sig = rt::Sig { name: "_says_something_is_wrong", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The procedure, unless the line says the car is doing something wrong.
pub fn _how_to(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_answer = V::Undef;
    v_answer = { static SIG: rt::Sig = rt::Sig { name: "answer", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; let v_reply = v_reply.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    if rt::truthy(&self::_says_something_is_wrong(&[v_understood.clone()])?) {
        return Ok(V::None);
    }
    return Ok(v_reply.clone());
}) };
    return Ok(v_answer.clone());
}
static SIG__how_to: rt::Sig = rt::Sig { name: "_how_to", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// A click on the steering is a fault, unless what was asked is what the part is. "What is a cv
/// joint" is the same words as the fault, so the answer has to read the shape of the ask, and that
/// is what `understood` is for.
pub fn _the_click_on_a_turn(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    v_clean = { let o200 = rt::get(&v_understood, rt::k(K + 2 /* clean */))?; if rt::truthy(&o200) { o200 } else { { let o199 = rt::get(&v_understood, rt::k(K + 13 /* text */))?; if rt::truthy(&o199) { o199 } else { { let o198 = rt::get(&v_understood, rt::k(K + 21 /* plain */))?; if rt::truthy(&o198) { o198 } else { rt::k(K + 1 /*  */).clone() } } } } } };
    v_clean = if rt::isa(&v_clean, &[B::str]) { v_clean.clone() } else { rt::join(rt::k(K + 0 /*   */), { let mut l201: Vec<V> = Vec::new();
    for x202 in rt::iter(&v_clean)? {
    let v_part = x202;
    l201.push(rt::str(&v_part));
    }
l201 })? };
    v_clean = rt::lower(&v_clean)?;
    if { let mut r203 = false;
    'g203: for x204 in rt::iter(&rt::g(n::G__A_DEFINITION_ASK))? {
    let v_shape = x204;
    if rt::contains(&v_clean, &v_shape)? { r203 = true; break 'g203; }
    }
r203 } {
        return Ok(rt::g(n::G__CV_JOINT_DEFINITION));
    }
    return Ok(rt::g(n::G__THE_CLICK_ON_A_TURN_REPLY));
}
static SIG__the_click_on_a_turn: rt::Sig = rt::Sig { name: "_the_click_on_a_turn", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_a_window_on_a_car_is_not_a_damage, rt::import_from(crate::understanding::car_glass::ID, "a_window_on_a_car_is_not_a_damage")?);
    rt::gset(n::G_no_broken_car, rt::import_from(crate::understanding::cars::ID, "no_broken_car")?);
    rt::gset(n::G_no_broken_car_or_none, rt::import_from(crate::understanding::cars::ID, "no_broken_car_or_none")?);
    rt::gset(n::G_asks_how_often, rt::import_from(crate::knowledge::lookup::ID, "asks_how_often")?);
    rt::gset(n::G__raw_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_the_line, rt::import_from(crate::knowledge::lookup::ID, "the_line")?);
    rt::gset(n::G_REPAIR_COST, rt::k(K + 51).clone());
    rt::gset(n::G_PARKING_TICKET, rt::k(K + 52).clone());
    rt::gset(n::G_PARKING_TICKET_IS, rt::add(rt::k(K + 53), &rt::g_checked(n::G_PARKING_TICKET, "PARKING_TICKET")?)?);
    rt::gset(n::G_ROAD_CHARGE, rt::k(K + 54).clone());
    rt::gset(n::G_ROAD_CHARGE_PRICE, rt::k(K + 55).clone());
    rt::gset(n::G_ROAD_CHARGE_ULEZ_PRICE, rt::k(K + 56).clone());
    rt::gset(n::G_ROAD_CHARGE_WHO_PAYS, rt::k(K + 57).clone());
    rt::gset(n::G_ROAD_CHARGE_EXEMPT, rt::k(K + 58).clone());
    rt::gset(n::G_ROAD_CHARGE_HOW_TO_PAY, rt::k(K + 59).clone());
    rt::gset(n::G_ROAD_CHARGE_BIKES, rt::k(K + 60).clone());
    rt::gset(n::G_ROAD_CHARGE_NOT_ALL_DAY, rt::k(K + 61).clone());
    rt::gset(n::G_ROAD_CHARGE_CAZ, rt::k(K + 62).clone());
    rt::gset(n::G_ROAD_CHARGE_MISSED, rt::k(K + 63).clone());
    rt::gset(n::G_TOLL, rt::k(K + 64).clone());
    rt::gset(n::G__ROAD_CHARGE_MISS_WORDS, rt::k(K + 65).clone());
    rt::gset(n::G__ROAD_CHARGE_OTHER_CITIES, rt::k(K + 66).clone());
    rt::gset(n::G__ROAD_CHARGE_PRICE_WORDS, rt::k(K + 67).clone());
    rt::gset(n::G__ROAD_CHARGE_PAY_WORDS, rt::k(K + 68).clone());
    rt::gset(n::G__ROAD_CHARGE_WHO_WORDS, rt::k(K + 69).clone());
    rt::gset(n::G__road_charge, rt::def(&SIG__road_charge, vec![], self::_road_charge));
    rt::gset(n::G__parking_ticket, rt::def(&SIG__parking_ticket, vec![], self::_parking_ticket));
    rt::gset(n::G_ANSWERS, rt::k(K + 70).clone());
    rt::gset(n::G__NOT_BUYING_SALE, rt::k(K + 71).clone());
    rt::gset(n::G__NOT_BUYING, rt::k(K + 72).clone());
    rt::gset(n::G_ADVISORY_PASS, rt::k(K + 73).clone());
    rt::gset(n::G_NOT_BIKE, rt::k(K + 74).clone());
    rt::gset(n::G__NOT_A_TYRE, rt::k(K + 75).clone());
    rt::gset(n::G_VEHICLE, rt::k(K + 76).clone());
    rt::gset(n::G_MODELS, rt::k(K + 77).clone());
    rt::gset(n::G_LEASE_OR_BUY, rt::k(K + 78).clone());
    rt::gset(n::G_DASH_CAM_WHAT, rt::k(K + 79).clone());
    rt::gset(n::G_DASH_CAM_BUY, rt::k(K + 80).clone());
    rt::gset(n::G_DASH_CAM_FIT, rt::k(K + 81).clone());
    rt::gset(n::G__dash_cam, rt::def(&SIG__dash_cam, vec![], self::_dash_cam));
    rt::gset(n::G_WILD_ON_THE_ROAD, rt::k(K + 82).clone());
    rt::gset(n::G_LEGAL_ON_THE_ROAD, rt::k(K + 83).clone());
    rt::gset(n::G_ALL_ON_THE_ROAD, rt::add(&rt::g_checked(n::G_WILD_ON_THE_ROAD, "WILD_ON_THE_ROAD")?, &rt::g_checked(n::G_LEGAL_ON_THE_ROAD, "LEGAL_ON_THE_ROAD")?)?);
    rt::gset(n::G_ANIMAL_ON_THE_ROAD, V::tuple({ let mut l205: Vec<V> = Vec::new();
    for x206 in rt::iter(&rt::g_checked(n::G_ALL_ON_THE_ROAD, "ALL_ON_THE_ROAD")?)? {
    let v_animal = x206;
    for x207 in rt::iter(rt::k(K + 84))? {
    let v_phrase = x207;
    l205.push(rt::rem(&v_phrase, &v_animal)?);
    }
    }
l205 }));
    rt::gset(n::G__STRUCK, rt::k(K + 85).clone());
    rt::gset(n::G__an_animal_struck, rt::def(&SIG__an_animal_struck, vec![], self::_an_animal_struck));
    rt::gset(n::G__not_a_bike_chat, rt::def(&SIG__not_a_bike_chat, vec![], self::_not_a_bike_chat));
    rt::gset(n::G__SELLING_RIVAL, rt::pattern(rt::k(K + 86), &V::Int(0))?);
    rt::gset(n::G__SELLING_BILL, rt::k(K + 87).clone());
    rt::gset(n::G__the_selling_is_the_decision, rt::def(&SIG__the_selling_is_the_decision, vec![], self::_the_selling_is_the_decision));
    rt::gset(n::G__entry, rt::def(&SIG__entry, vec![V::Undef, V::Undef, V::Undef, rt::k(K + 9).clone()], self::_entry));
    rt::gset(n::G__A_HOUSE_SURFACE, rt::k(K + 88).clone());
    rt::gset(n::G__A_CAR_ONLY, rt::add(rt::k(K + 89), &rt::b(B::tuple, &[rt::g_checked(n::G_MODELS, "MODELS")?], &[])?)?);
    rt::gset(n::G__A_DRIVING_WORD, rt::pattern(rt::k(K + 90), &V::Int(2))?);
    rt::gset(n::G__a_car_is_in_the_line, rt::def(&SIG__a_car_is_in_the_line, vec![], self::_a_car_is_in_the_line));
    rt::gset(n::G__THE_LINE_NAMES_THE_TEST, rt::k(K + 91).clone());
    rt::gset(n::G__the_line_names_the_test, rt::def(&SIG__the_line_names_the_test, vec![], self::_the_line_names_the_test));
    rt::gset(n::G__a_room_not_a_car, rt::def(&SIG__a_room_not_a_car, vec![], self::_a_room_not_a_car));
    rt::gset(n::G_LEARNING, rt::k(K + 92).clone());
    rt::gset(n::G__NOT_A_THING_TO_MOVE, rt::k(K + 93).clone());
    rt::gset(n::G_CLEANING, rt::k(K + 94).clone());
    rt::gset(n::G__SOMEBODY_ELSES_HOME, rt::pattern(rt::k(K + 95), &V::Int(2))?);
    rt::gset(n::G__a_machine_and_not_a_person, rt::def(&SIG__a_machine_and_not_a_person, vec![], self::_a_machine_and_not_a_person));
    rt::gset(n::G__learning, rt::def(&SIG__learning, vec![], self::_learning));
    rt::gset(n::G__stalling, rt::def(&SIG__stalling, vec![], self::_stalling));
    rt::gset(n::G__brakes_cost, rt::def(&SIG__brakes_cost, vec![], self::_brakes_cost));
    rt::gset(n::G__CATALYTIC, rt::k(K + 96).clone());
    rt::gset(n::G_MIST_REPLY, rt::k(K + 97).clone());
    rt::gset(n::G_OIL_LEVEL, rt::k(K + 98).clone());
    rt::gset(n::G_OIL_INTERVAL, rt::k(K + 99).clone());
    rt::gset(n::G_OIL_CHECK_FREQUENCY, rt::k(K + 100).clone());
    rt::gset(n::G_OIL_AMOUNT, rt::k(K + 101).clone());
    rt::gset(n::G__OIL_CHECK_WORDS, rt::k(K + 102).clone());
    rt::gset(n::G__OIL_INTERVAL_WORDS, rt::k(K + 103).clone());
    rt::gset(n::G__OIL_AMOUNT_WORDS, rt::k(K + 104).clone());
    rt::gset(n::G__OIL_GRADE_WORDS, rt::k(K + 105).clone());
    rt::gset(n::G_OIL_GRADE, rt::k(K + 106).clone());
    rt::gset(n::G__OIL_COST_WORDS, rt::k(K + 107).clone());
    rt::gset(n::G_OIL_COST, rt::k(K + 108).clone());
    rt::gset(n::G__OIL_FILTER_WORDS, rt::k(K + 109).clone());
    rt::gset(n::G_OIL_FILTER, rt::k(K + 110).clone());
    rt::gset(n::G__OIL_JOB_WORDS, rt::k(K + 111).clone());
    rt::gset(n::G_OIL_JOB, rt::k(K + 112).clone());
    rt::gset(n::G__OIL_OVERFILL_WORDS, rt::k(K + 113).clone());
    rt::gset(n::G_OIL_OVERFILL, rt::k(K + 114).clone());
    rt::gset(n::G_TYRE_PRESSURE, rt::k(K + 115).clone());
    rt::gset(n::G_TYRE_PRESSURE_FREQUENCY, rt::k(K + 116).clone());
    rt::gset(n::G__tyre_pressure_reply, rt::def(&SIG__tyre_pressure_reply, vec![], self::_tyre_pressure_reply));
    rt::gset(n::G__the_abs_is_in_a_car, rt::def(&SIG__the_abs_is_in_a_car, vec![], self::_the_abs_is_in_a_car));
    rt::gset(n::G__DASH_LIGHT_TEXTS, rt::k(K + 117).clone());
    rt::gset(n::G_CAR_NOUNS, rt::add(&rt::add(rt::k(K + 118), &rt::g_checked(n::G_VEHICLE, "VEHICLE")?)?, &rt::g_checked(n::G_MODELS, "MODELS")?)?);
    rt::gset(n::G_CAR_PARTS, rt::k(K + 119).clone());
    rt::gset(n::G_CAR_WEAR, rt::k(K + 120).clone());
    rt::gset(n::G_HOME_SURFACE, rt::k(K + 121).clone());
    rt::gset(n::G_GARAGE_TRADE, rt::add(&rt::add(&rt::g_checked(n::G_CAR_NOUNS, "CAR_NOUNS")?, &rt::g_checked(n::G_CAR_PARTS, "CAR_PARTS")?)?, rt::k(K + 122))?);
    rt::gset(n::G__the_trade_is_named, rt::def(&SIG__the_trade_is_named, vec![], self::_the_trade_is_named));
    rt::gset(n::G_HOUSE_TRADE, rt::add(&rt::g_checked(n::G_HOME_SURFACE, "HOME_SURFACE")?, rt::k(K + 123))?);
    rt::gset(n::G__names_the_house, rt::def(&SIG__names_the_house, vec![], self::_names_the_house));
    rt::gset(n::G__words_name_the_trade, rt::def(&SIG__words_name_the_trade, vec![], self::_words_name_the_trade));
    rt::gset(n::G__dash_light_reply, rt::def(&SIG__dash_light_reply, vec![], self::_dash_light_reply));
    rt::gset(n::G__oil_reply, rt::def(&SIG__oil_reply, vec![], self::_oil_reply));
    rt::gset(n::G_NO_MOT_FINE, rt::k(K + 124).clone());
    rt::gset(n::G_NO_MOT_TO_A_TEST, rt::k(K + 125).clone());
    rt::gset(n::G_TO_A_TEST, rt::k(K + 126).clone());
    rt::gset(n::G_LEGAL_ASK, rt::k(K + 127).clone());
    rt::gset(n::G__A_SEAT_OR_A_CHILD, rt::pattern(rt::k(K + 128), &V::Int(0))?);
    rt::gset(n::G__a_seat_is_what_it_is_about, rt::def(&SIG__a_seat_is_what_it_is_about, vec![], self::_a_seat_is_what_it_is_about));
    rt::gset(n::G__no_mot, rt::def(&SIG__no_mot, vec![], self::_no_mot));
    rt::gset(n::G__A_BICYCLE, rt::k(K + 129).clone());
    rt::gset(n::G__TYRE_PRICE, rt::k(K + 130).clone());
    rt::gset(n::G__tyre_price, rt::def(&SIG__tyre_price, vec![], self::_tyre_price));
    rt::gset(n::G_MOT_FAIL_CLOCK, rt::k(K + 131).clone());
    rt::gset(n::G_MOT_FAIL_REPLY, rt::k(K + 132).clone());
    rt::gset(n::G__mot_fail_reply, rt::def(&SIG__mot_fail_reply, vec![], self::_mot_fail_reply));
    rt::gset(n::G__money_against_value, rt::def(&SIG__money_against_value, vec![], self::_money_against_value));
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_ENTRIES, V::list({ let mut i208: Vec<V> = Vec::new();
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 133 /* battery-flat */).clone(), rt::k(K + 134).clone(), rt::k(K + 135).clone()], &[("avoid", rt::add(&rt::g_checked(n::G__NOT_BUYING, "_NOT_BUYING")?, rt::k(K + 136))?), ("ask", rt::k(K + 137).clone())])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 138 /* jump-start */).clone(), rt::k(K + 139).clone(), rt::k(K + 140).clone()], &[("avoid", rt::g_checked(n::G__NOT_BUYING, "_NOT_BUYING")?)])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 141 /* wont-start */).clone(), rt::k(K + 142).clone(), rt::k(K + 143).clone()], &[("avoid", rt::g_checked(n::G__NOT_BUYING, "_NOT_BUYING")?)])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 144 /* starter-motor */).clone(), rt::k(K + 145).clone(), rt::k(K + 146).clone()], &[("avoid", rt::add(&rt::g_checked(n::G__NOT_BUYING, "_NOT_BUYING")?, rt::k(K + 147))?)])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 148 /* battery-change */).clone(), rt::k(K + 149).clone(), rt::k(K + 150).clone()], &[("avoid", rt::k(K + 151).clone()), ("ask", rt::k(K + 152).clone())])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 153 /* tyre-pressure */).clone(), rt::k(K + 154).clone(), rt::g(n::G__tyre_pressure_reply)], &[("avoid", rt::add(&rt::g_checked(n::G__NOT_BUYING, "_NOT_BUYING")?, &rt::g_checked(n::G_NOT_BIKE, "NOT_BIKE")?)?)])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 155 /* tyre-tread */).clone(), rt::k(K + 156).clone(), rt::k(K + 157).clone()], &[("avoid", rt::add(&rt::g_checked(n::G__NOT_BUYING, "_NOT_BUYING")?, &rt::g_checked(n::G_NOT_BIKE, "NOT_BIKE")?)?)])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 158 /* tyre-puncture */).clone(), rt::k(K + 159).clone(), rt::k(K + 160).clone()], &[("avoid", rt::add(&rt::add(&rt::g_checked(n::G__NOT_BUYING, "_NOT_BUYING")?, &rt::g_checked(n::G_NOT_BIKE, "NOT_BIKE")?)?, &rt::g_checked(n::G__NOT_A_TYRE, "_NOT_A_TYRE")?)?)])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 161 /* tyre-life */).clone(), rt::k(K + 162).clone(), rt::k(K + 163).clone()], &[("avoid", rt::add(&rt::g_checked(n::G__NOT_BUYING, "_NOT_BUYING")?, &rt::g_checked(n::G_NOT_BIKE, "NOT_BIKE")?)?)])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 164 /* tyre-price */).clone(), rt::k(K + 165).clone(), rt::g(n::G__tyre_price)], &[("bias", V::Int(2)), ("avoid", rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_NOT_BIKE, "NOT_BIKE")?, &rt::g_checked(n::G__NOT_A_TYRE, "_NOT_A_TYRE")?)?, &rt::g_checked(n::G__NOT_BUYING_SALE, "_NOT_BUYING_SALE")?)?, rt::k(K + 166))?)])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 167 /* tyre-pressure-light */).clone(), rt::k(K + 168).clone(), rt::k(K + 169).clone()], &[("avoid", rt::g_checked(n::G_NOT_BIKE, "NOT_BIKE")?)])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 170 /* tyre-change */).clone(), rt::k(K + 171).clone(), rt::k(K + 172).clone()], &[("bias", V::Int(1)), ("avoid", rt::g_checked(n::G_NOT_BIKE, "NOT_BIKE")?)])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 173 /* winter-tyres */).clone(), rt::k(K + 174).clone(), rt::k(K + 175).clone()], &[("ask", rt::k(K + 176).clone()), ("avoid", rt::g_checked(n::G_NOT_BIKE, "NOT_BIKE")?)])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 177 /* van-hire */).clone(), rt::k(K + 178).clone(), rt::k(K + 179).clone()], &[("avoid", rt::add(&rt::g_checked(n::G_NOT_BIKE, "NOT_BIKE")?, rt::k(K + 180))?)])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 181 /* van-licence */).clone(), rt::k(K + 182).clone(), rt::k(K + 183).clone()], &[("avoid", rt::k(K + 184).clone())])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 185 /* tyre-noise */).clone(), rt::k(K + 186).clone(), rt::k(K + 187).clone()], &[("avoid", rt::add(&rt::g_checked(n::G__NOT_BUYING, "_NOT_BUYING")?, &rt::g_checked(n::G_NOT_BIKE, "NOT_BIKE")?)?)])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 188 /* mot-cost */).clone(), rt::k(K + 189).clone(), rt::k(K + 190).clone()], &[("avoid", rt::g_checked(n::G__NOT_BUYING, "_NOT_BUYING")?)])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 191 /* mot-due */).clone(), rt::k(K + 192).clone(), rt::k(K + 193).clone()], &[("avoid", rt::g_checked(n::G__NOT_BUYING, "_NOT_BUYING")?)])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 194 /* mot-prep */).clone(), rt::k(K + 195).clone(), rt::k(K + 196).clone()], &[("bias", V::Int(2)), ("guard", rt::g(n::G__the_line_names_the_test)), ("ask", rt::k(K + 197).clone()), ("avoid", rt::k(K + 198).clone())])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 199 /* car-service-time */).clone(), rt::k(K + 200).clone(), rt::k(K + 201).clone()], &[("bias", V::Int(1)), ("avoid", rt::k(K + 202).clone())])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 203 /* mot-fail */).clone(), rt::k(K + 204).clone()], &[("bias", V::Int(2)), ("reply", rt::g(n::G__mot_fail_reply)), ("avoid", rt::add(&rt::g_checked(n::G__NOT_BUYING, "_NOT_BUYING")?, rt::k(K + 205))?)])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 206 /* mot-fail-dangerous */).clone(), rt::k(K + 207).clone(), rt::k(K + 208).clone()], &[("bias", V::Int(2)), ("avoid", rt::add(&rt::add(&rt::g_checked(n::G__NOT_BUYING, "_NOT_BUYING")?, &rt::g_checked(n::G_ADVISORY_PASS, "ADVISORY_PASS")?)?, rt::k(K + 209))?)])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 210 /* mot-fail-major */).clone(), rt::k(K + 211).clone(), rt::k(K + 212).clone()], &[("bias", V::Int(2)), ("avoid", rt::add(&rt::g_checked(n::G__NOT_BUYING, "_NOT_BUYING")?, &rt::g_checked(n::G_ADVISORY_PASS, "ADVISORY_PASS")?)?)])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 213 /* mot-appeal */).clone(), rt::k(K + 214).clone(), rt::k(K + 215).clone()], &[("bias", V::Int(3)), ("avoid", rt::add(&rt::add(&rt::add(&rt::g_checked(n::G__NOT_BUYING, "_NOT_BUYING")?, &rt::g_checked(n::G_NOT_BIKE, "NOT_BIKE")?)?, &rt::g_checked(n::G_ADVISORY_PASS, "ADVISORY_PASS")?)?, rt::k(K + 216))?)])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 217 /* mot-fail-bill */).clone(), rt::k(K + 218).clone(), rt::k(K + 219).clone()], &[("bias", V::Int(2)), ("avoid", rt::add(&rt::add(&rt::add(&rt::g_checked(n::G__NOT_BUYING, "_NOT_BUYING")?, &rt::g_checked(n::G_NOT_BIKE, "NOT_BIKE")?)?, &rt::g_checked(n::G_ADVISORY_PASS, "ADVISORY_PASS")?)?, rt::k(K + 220))?)])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 221 /* can-i-drive-it */).clone(), rt::k(K + 222).clone(), rt::k(K + 223).clone()], &[("bias", V::Int(1)), ("guard", rt::g(n::G__a_machine_and_not_a_person)), ("avoid", rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G__NOT_BUYING, "_NOT_BUYING")?, &rt::g_checked(n::G_LEARNING, "LEARNING")?)?, &rt::g_checked(n::G_CLEANING, "CLEANING")?)?, &rt::g_checked(n::G__NOT_A_THING_TO_MOVE, "_NOT_A_THING_TO_MOVE")?)?, rt::k(K + 224))?)])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 225 /* mot-advisory */).clone(), rt::k(K + 226).clone(), rt::k(K + 227).clone()], &[("bias", V::Int(1)), ("avoid", rt::add(&rt::g_checked(n::G__NOT_BUYING, "_NOT_BUYING")?, rt::k(K + 228))?)])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 229 /* sell-my-car */).clone(), rt::k(K + 230).clone(), rt::k(K + 231).clone()], &[("avoid", rt::k(K + 232).clone()), ("ask", rt::k(K + 233).clone()), ("guard", rt::g(n::G__the_selling_is_the_decision))])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 234 /* repair-or-scrap */).clone(), rt::k(K + 235).clone(), rt::g(n::G__money_against_value)], &[("bias", V::Int(1)), ("ask", rt::k(K + 236).clone()), ("avoid", rt::k(K + 237).clone())])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 238 /* scrap-my-car */).clone(), rt::k(K + 239).clone(), rt::k(K + 240).clone()], &[("ask", rt::k(K + 241).clone()), ("avoid", rt::k(K + 242).clone()), ("bias", V::Int(2))])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 243 /* repair-cost */).clone(), rt::k(K + 244).clone(), rt::g_checked(n::G_REPAIR_COST, "REPAIR_COST")?], &[("bias", V::Int(1)), ("ask", rt::k(K + 245).clone()), ("guard", rt::g(n::G__the_trade_is_named)), ("avoid", rt::add(&rt::g_checked(n::G__NOT_BUYING_SALE, "_NOT_BUYING_SALE")?, rt::k(K + 246))?)])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 247 /* repair-cost-follow-up */).clone(), rt::k(K + 248).clone(), rt::g_checked(n::G_REPAIR_COST, "REPAIR_COST")?], &[("bias", V::Int(1)), ("guard", rt::g(crate::understanding::cars::n::G_no_broken_car_or_none)), ("avoid", rt::k(K + 249).clone())])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 250 /* service-due */).clone(), rt::k(K + 251).clone(), rt::k(K + 252).clone()], &[("avoid", rt::k(K + 253).clone()), ("ask", rt::k(K + 254).clone())])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 255 /* oil-check */).clone(), rt::k(K + 256).clone(), rt::g(n::G__oil_reply)], &[("avoid", rt::k(K + 257).clone()), ("ask", rt::k(K + 258).clone())])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 259 /* oil-light */).clone(), rt::k(K + 260).clone(), rt::k(K + 261).clone()], &[("avoid", rt::k(K + 262).clone()), ("bias", V::Int(3))])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 263 /* engine-light */).clone(), rt::k(K + 264).clone(), rt::k(K + 265).clone()], &[("avoid", rt::add(&rt::g_checked(n::G__NOT_BUYING, "_NOT_BUYING")?, rt::k(K + 266))?)])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 267 /* dash-light */).clone(), rt::k(K + 268).clone(), rt::g(n::G__dash_light_reply)], &[("guard", rt::g(n::G__the_abs_is_in_a_car)), ("avoid", rt::add(&rt::g_checked(n::G__NOT_BUYING, "_NOT_BUYING")?, rt::k(K + 269))?), ("bias", V::Int(3))])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 270 /* overheating */).clone(), rt::k(K + 271).clone(), rt::k(K + 272).clone()], &[("avoid", rt::k(K + 273).clone()), ("ask", rt::k(K + 274).clone()), ("guard", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok(V::Bool(!{ let mut r209 = false;
    'g209: for x210 in rt::iter(rt::k(K + 275))? {
    let v_word = x210;
    if rt::contains(&{ let o211 = rt::get(&v_understood, rt::k(K + 2 /* clean */))?; if rt::truthy(&o211) { o211 } else { rt::k(K + 1 /*  */).clone() } }, &v_word)? { r209 = true; break 'g209; }
    }
r209 }))
}) })])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 276 /* heater-blows-cold */).clone(), rt::k(K + 277).clone(), rt::k(K + 278).clone()], &[("ask", rt::add(&rt::add(rt::k(K + 279), rt::k(K + 280))?, &rt::g_checked(n::G_MODELS, "MODELS")?)?), ("avoid", rt::add(&rt::g_checked(n::G_NOT_BIKE, "NOT_BIKE")?, rt::k(K + 281))?)])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 282 /* coolant-low */).clone(), rt::k(K + 283).clone(), rt::k(K + 284).clone()], &[])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 285 /* engine-noise */).clone(), rt::k(K + 286).clone(), rt::k(K + 287).clone()], &[("avoid", rt::add(&rt::g_checked(n::G__NOT_BUYING, "_NOT_BUYING")?, rt::k(K + 288))?)])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 289 /* cooling-fan-runs-on */).clone(), rt::k(K + 290).clone(), rt::k(K + 291).clone()], &[("ask", rt::k(K + 292).clone()), ("avoid", rt::k(K + 293).clone())])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 294 /* exhaust-noise */).clone(), rt::k(K + 295).clone(), rt::k(K + 296).clone()], &[("ask", rt::k(K + 297).clone()), ("lead", rt::k(K + 298).clone()), ("avoid", rt::add(&rt::g_checked(n::G__NOT_BUYING, "_NOT_BUYING")?, rt::k(K + 299))?)])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 300 /* exhaust-and-the-law */).clone(), rt::k(K + 301).clone(), rt::k(K + 302).clone()], &[("ask", rt::k(K + 303).clone()), ("avoid", rt::add(&rt::g_checked(n::G__NOT_BUYING, "_NOT_BUYING")?, rt::k(K + 304))?)])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 305 /* exhaust-smoke */).clone(), rt::k(K + 306).clone(), rt::k(K + 307).clone()], &[])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 308 /* driving-test-failed */).clone(), rt::k(K + 309).clone(), rt::k(K + 310).clone()], &[("avoid", rt::k(K + 311).clone())])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 312 /* book-driving-test */).clone(), rt::k(K + 313).clone(), rt::k(K + 314).clone()], &[("avoid", rt::k(K + 315).clone())])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 316 /* giving-up-driving */).clone(), rt::k(K + 317).clone(), rt::k(K + 318).clone()], &[("avoid", rt::k(K + 319).clone())])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 320 /* learn-to-drive-hours */).clone(), rt::k(K + 321).clone(), rt::k(K + 322).clone()], &[("guard", rt::g(crate::understanding::cars::n::G_no_broken_car)), ("avoid", rt::k(K + 323).clone())])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 324 /* brakes-noise */).clone(), rt::k(K + 325).clone(), rt::k(K + 326).clone()], &[("avoid", rt::add(&rt::g_checked(n::G__NOT_BUYING, "_NOT_BUYING")?, rt::k(K + 327))?)])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 328 /* motorway-driving */).clone(), rt::k(K + 329).clone(), rt::k(K + 330).clone()], &[("avoid", rt::k(K + 331).clone())])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 332 /* roundabouts */).clone(), rt::k(K + 333).clone(), rt::k(K + 334).clone()], &[("avoid", rt::k(K + 335).clone())])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 336 /* driving-in-rain */).clone(), rt::k(K + 337).clone(), rt::k(K + 338).clone()], &[("avoid", rt::k(K + 339).clone())])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 340 /* hill-start */).clone(), rt::k(K + 341).clone(), rt::k(K + 342).clone()], &[("avoid", rt::k(K + 343).clone())])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 344 /* driving-a-van */).clone(), rt::k(K + 345).clone(), rt::k(K + 346).clone()], &[("avoid", rt::k(K + 347).clone())])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 348 /* driving-in-fog */).clone(), rt::k(K + 349).clone(), rt::k(K + 350).clone()], &[("avoid", rt::k(K + 351).clone())])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 352 /* automatic-car */).clone(), rt::k(K + 353).clone(), rt::k(K + 354).clone()], &[("avoid", rt::k(K + 355).clone())])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 356 /* country-road-driving */).clone(), rt::k(K + 357).clone(), rt::k(K + 358).clone()], &[("avoid", rt::k(K + 359).clone())])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 360 /* driving-instructor */).clone(), rt::k(K + 361).clone(), rt::k(K + 362).clone()], &[("avoid", rt::k(K + 363).clone())])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 364 /* driving-at-night */).clone(), rt::k(K + 365).clone(), rt::k(K + 366).clone()], &[("guard", rt::g(n::G__a_car_is_in_the_line)), ("avoid", rt::k(K + 367).clone())])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 368 /* catalytic-converter */).clone(), rt::k(K + 369).clone(), rt::g_checked(n::G__CATALYTIC, "_CATALYTIC")?], &[("avoid", rt::k(K + 370).clone())])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 371 /* brakes-click */).clone(), rt::k(K + 372).clone(), rt::k(K + 373).clone()], &[("bias", V::Int(1)), ("avoid", rt::add(&rt::g_checked(n::G__NOT_BUYING, "_NOT_BUYING")?, rt::k(K + 374))?)])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 375 /* brake-vibration */).clone(), rt::k(K + 376).clone(), rt::k(K + 377).clone()], &[("bias", V::Int(1)), ("avoid", rt::add(&rt::g_checked(n::G__NOT_BUYING, "_NOT_BUYING")?, rt::k(K + 378))?)])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 379 /* brakes-cost */).clone(), rt::k(K + 380).clone(), rt::g(n::G__brakes_cost)], &[("guard", rt::g(n::G__not_a_bike_chat)), ("avoid", rt::add(&rt::g_checked(n::G__NOT_BUYING, "_NOT_BUYING")?, rt::k(K + 381))?)])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 382 /* brake-life */).clone(), rt::k(K + 383).clone(), rt::k(K + 384).clone()], &[("bias", V::Int(1)), ("avoid", rt::add(&rt::g_checked(n::G__NOT_BUYING, "_NOT_BUYING")?, rt::k(K + 385))?)])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 386 /* clutch-slip */).clone(), rt::k(K + 387).clone(), rt::k(K + 388).clone()], &[("avoid", rt::g_checked(n::G__NOT_BUYING, "_NOT_BUYING")?)])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 389 /* clutch-cost */).clone(), rt::k(K + 390).clone(), rt::k(K + 391).clone()], &[("bias", V::Int(2)), ("avoid", rt::g_checked(n::G__NOT_BUYING, "_NOT_BUYING")?)])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 392 /* clutch-pedal */).clone(), rt::k(K + 393).clone(), rt::k(K + 394).clone()], &[("bias", V::Int(1)), ("avoid", rt::g_checked(n::G__NOT_BUYING, "_NOT_BUYING")?)])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 395 /* cambelt */).clone(), rt::k(K + 396).clone(), rt::k(K + 397).clone()], &[("avoid", rt::g_checked(n::G__NOT_BUYING, "_NOT_BUYING")?)])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 398 /* key-fob */).clone(), rt::k(K + 399).clone(), rt::k(K + 400).clone()], &[("ask", rt::k(K + 401).clone()), ("avoid", rt::k(K + 402).clone())])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 403 /* battery-light */).clone(), rt::k(K + 404).clone(), rt::k(K + 405).clone()], &[("bias", V::Int(1)), ("ask", rt::k(K + 406).clone())])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 407 /* oil-leak */).clone(), rt::k(K + 408).clone(), rt::k(K + 409).clone()], &[("avoid", rt::k(K + 410).clone())])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 411 /* brake-fluid */).clone(), rt::k(K + 412).clone(), rt::k(K + 413).clone()], &[])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 414 /* tyre-wear */).clone(), rt::k(K + 415).clone(), rt::k(K + 416).clone()], &[("ask", rt::k(K + 417).clone()), ("avoid", rt::g_checked(n::G_NOT_BIKE, "NOT_BIKE")?)])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 418 /* steering-pull */).clone(), rt::k(K + 419).clone(), rt::k(K + 420).clone()], &[])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 421 /* wheel-vibration */).clone(), rt::k(K + 422).clone(), rt::k(K + 423).clone()], &[])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 424 /* handbrake-loose */).clone(), rt::k(K + 425).clone(), rt::k(K + 426).clone()], &[("ask", rt::k(K + 427).clone())])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 428 /* headlight-out */).clone(), rt::k(K + 429).clone(), rt::k(K + 430).clone()], &[("avoid", rt::add(&rt::g_checked(n::G__NOT_BUYING, "_NOT_BUYING")?, rt::k(K + 431))?)])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 432 /* headlight-cloudy */).clone(), rt::k(K + 433).clone(), rt::k(K + 434).clone()], &[("avoid", rt::add(&rt::g_checked(n::G__NOT_BUYING, "_NOT_BUYING")?, rt::k(K + 435))?), ("bias", V::Int(1))])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 436 /* windscreen-chip */).clone(), rt::k(K + 437).clone(), rt::k(K + 438).clone()], &[("bias", V::Int(1))])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 439 /* car-side-window */).clone(), rt::k(K + 440).clone(), rt::k(K + 441).clone()], &[("bias", V::Int(1))])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 442 /* wipers */).clone(), rt::k(K + 443).clone(), rt::k(K + 444).clone()], &[])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 445 /* demist */).clone(), rt::k(K + 446).clone(), rt::g_checked(n::G_MIST_REPLY, "MIST_REPLY")?], &[("ask", rt::k(K + 447).clone())])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 448 /* car-misted */).clone(), rt::k(K + 449).clone(), rt::g_checked(n::G_MIST_REPLY, "MIST_REPLY")?], &[("ask", rt::k(K + 447).clone()), ("avoid", rt::k(K + 450).clone())])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 451 /* aircon-warm */).clone(), rt::k(K + 452).clone(), rt::k(K + 453).clone()], &[])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 454 /* car-wax */).clone(), rt::k(K + 455).clone(), rt::k(K + 456).clone()], &[("ask", rt::k(K + 457).clone()), ("avoid", rt::add(&rt::g_checked(n::G__NOT_BUYING, "_NOT_BUYING")?, rt::k(K + 458))?)])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 459 /* scratches */).clone(), rt::k(K + 460).clone(), rt::k(K + 461).clone()], &[("avoid", rt::add(&rt::g_checked(n::G__NOT_BUYING, "_NOT_BUYING")?, rt::k(K + 462))?)])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 463 /* burning-smell */).clone(), rt::k(K + 464).clone(), rt::k(K + 465).clone()], &[("avoid", rt::k(K + 466).clone())])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 467 /* car-damp */).clone(), rt::k(K + 468).clone(), rt::k(K + 469).clone()], &[("bias", V::Int(2)), ("guard", rt::g(n::G__a_room_not_a_car)), ("avoid", rt::k(K + 470).clone())])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 471 /* car-smoke-smell */).clone(), rt::k(K + 472).clone(), rt::k(K + 473).clone()], &[("avoid", rt::k(K + 474).clone())])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 475 /* petrol-smell */).clone(), rt::k(K + 476).clone(), rt::k(K + 477).clone()], &[("avoid", rt::k(K + 478).clone())])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 479 /* wrong-fuel */).clone(), rt::k(K + 480).clone(), rt::k(K + 481).clone()], &[("avoid", rt::add(&rt::g_checked(n::G__NOT_BUYING, "_NOT_BUYING")?, rt::k(K + 482))?)])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 483 /* stalling */).clone(), rt::k(K + 484).clone(), rt::g(n::G__stalling)], &[("avoid", rt::add(&rt::g_checked(n::G__NOT_BUYING, "_NOT_BUYING")?, rt::k(K + 485))?)])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 486 /* fuel-economy */).clone(), rt::k(K + 487).clone(), rt::k(K + 488).clone()], &[("avoid", rt::k(K + 489).clone())])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 490 /* diesel-or-petrol */).clone(), rt::k(K + 491).clone(), rt::k(K + 492).clone()], &[("avoid", rt::k(K + 493).clone())])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 494 /* fuel-type */).clone(), rt::k(K + 495).clone(), rt::k(K + 496).clone()], &[("ask", rt::add(rt::k(K + 497), &rt::g_checked(n::G_MODELS, "MODELS")?)?), ("avoid", rt::add(&rt::g_checked(n::G__NOT_BUYING, "_NOT_BUYING")?, rt::k(K + 498))?)])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 499 /* breakdown */).clone(), rt::k(K + 500).clone(), rt::k(K + 501).clone()], &[("avoid", rt::add(&rt::g_checked(n::G__NOT_BUYING, "_NOT_BUYING")?, rt::k(K + 502))?)])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 503 /* cancel-car-insurance */).clone(), rt::k(K + 504).clone(), rt::k(K + 505).clone()], &[("avoid", rt::k(K + 506).clone())])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 507 /* road-tax */).clone(), rt::k(K + 508).clone(), rt::k(K + 509).clone()], &[("avoid", rt::g_checked(n::G__NOT_BUYING, "_NOT_BUYING")?), ("ask", rt::k(K + 510).clone())])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 511 /* speed-limits */).clone(), rt::k(K + 512).clone(), rt::k(K + 513).clone()], &[])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 514 /* mot-history */).clone(), rt::k(K + 515).clone(), rt::k(K + 516).clone()], &[("bias", V::Int(1)), ("avoid", rt::k(K + 517).clone())])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 518 /* drink-driving */).clone(), rt::k(K + 519).clone(), rt::k(K + 520).clone()], &[("bias", V::Int(2)), ("ask", rt::k(K + 521).clone()), ("avoid", rt::k(K + 522).clone())])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 523 /* child-seats */).clone(), rt::k(K + 524).clone(), rt::k(K + 525).clone()], &[("bias", V::Int(1)), ("avoid", rt::k(K + 526).clone()), ("guard", rt::g(n::G__a_seat_is_what_it_is_about))])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 527 /* road-charge */).clone(), rt::k(K + 528).clone(), rt::g(n::G__road_charge)], &[("bias", V::Int(1)), ("bikes", V::Bool(true)), ("avoid", rt::k(K + 529).clone())])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 530 /* parking-ticket-appeal */).clone(), rt::k(K + 531).clone(), rt::g(n::G__parking_ticket)], &[("bias", V::Int(2)), ("avoid", rt::g_checked(n::G__NOT_BUYING, "_NOT_BUYING")?)])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 532 /* no-mot-fine */).clone(), rt::k(K + 533).clone(), rt::g(n::G__no_mot)], &[("bias", V::Int(2)), ("avoid", rt::k(K + 534).clone())])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 535 /* licence-renew-70 */).clone(), rt::k(K + 536).clone(), rt::k(K + 537).clone()], &[("ask", rt::k(K + 538).clone()), ("bias", V::Int(2))])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 539 /* hit-an-animal */).clone(), V::tuple(vec![rt::add(&rt::g_checked(n::G_ANIMAL_ON_THE_ROAD, "ANIMAL_ON_THE_ROAD")?, rt::k(K + 540))?, rt::k(K + 541).clone()]), rt::k(K + 542).clone()], &[("bias", V::Int(1)), ("shape", V::tuple(vec![rt::g(n::G__an_animal_struck)])), ("avoid", rt::k(K + 543).clone())])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 544 /* aspects */).clone(), rt::k(K + 545).clone(), rt::k(K + 546).clone()], &[("bias", V::Int(1)), ("avoid", rt::k(K + 547).clone())])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 548 /* dvla-moved */).clone(), rt::k(K + 549).clone(), rt::k(K + 550).clone()], &[("bias", V::Int(2))])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 551 /* tax-new-car */).clone(), rt::k(K + 552).clone(), rt::k(K + 553).clone()], &[("bias", V::Int(1))])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 554 /* driving-others-car */).clone(), rt::k(K + 555).clone(), rt::k(K + 556).clone()], &[("bias", V::Int(1))])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 557 /* space-saver */).clone(), rt::k(K + 558).clone(), rt::k(K + 559).clone()], &[("ask", rt::k(K + 560).clone()), ("bias", V::Int(3))])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 561 /* car-damaged-unattended */).clone(), rt::k(K + 562).clone(), rt::k(K + 563).clone()], &[("avoid", rt::k(K + 564).clone()), ("guard", rt::g(crate::understanding::car_glass::n::G_a_window_on_a_car_is_not_a_damage)), ("report", V::Bool(true)), ("bias", V::Int(1))])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 565 /* crash */).clone(), rt::k(K + 566).clone(), rt::k(K + 567).clone()], &[("report", V::Bool(true)), ("bias", V::Int(1)), ("bikes", V::Bool(true)), ("avoid", rt::k(K + 568).clone())])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 569 /* points */).clone(), rt::k(K + 570).clone(), rt::k(K + 571).clone()], &[("bias", V::Int(1)), ("avoid", rt::k(K + 572).clone())])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 573 /* red-light */).clone(), rt::k(K + 574).clone(), rt::k(K + 575).clone()], &[("bias", V::Int(1)), ("avoid", rt::k(K + 576).clone())])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 577 /* skid */).clone(), rt::k(K + 578).clone(), rt::k(K + 579).clone()], &[("ask", rt::k(K + 580).clone()), ("avoid", rt::add(&rt::add(&rt::g_checked(n::G__NOT_BUYING, "_NOT_BUYING")?, &rt::g_checked(n::G_NOT_BIKE, "NOT_BIKE")?)?, rt::k(K + 581))?)])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 582 /* car-frost */).clone(), rt::k(K + 583).clone(), rt::k(K + 584).clone()], &[("ask", rt::k(K + 585).clone()), ("avoid", rt::k(K + 586).clone())])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 587 /* car-door-frozen */).clone(), rt::k(K + 588).clone(), rt::k(K + 589).clone()], &[("ask", rt::k(K + 590).clone()), ("avoid", rt::k(K + 591).clone())])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 592 /* car-warm-up */).clone(), rt::k(K + 593).clone(), rt::k(K + 594).clone()], &[("avoid", rt::k(K + 595).clone()), ("ask", rt::k(K + 596).clone())])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 597 /* car-wash */).clone(), rt::k(K + 598).clone(), rt::k(K + 599).clone()], &[("avoid", rt::k(K + 600).clone()), ("ask", rt::k(K + 601).clone())])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 602 /* tar-and-sap */).clone(), rt::k(K + 603).clone(), rt::k(K + 604).clone()], &[("ask", rt::k(K + 605).clone()), ("avoid", rt::k(K + 606).clone())])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 607 /* car-seats */).clone(), rt::k(K + 608).clone(), rt::k(K + 609).clone()], &[("avoid", rt::k(K + 610).clone()), ("ask", rt::k(K + 611).clone())])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 612 /* car-leather-seats */).clone(), rt::k(K + 613).clone(), rt::k(K + 614).clone()], &[("avoid", rt::k(K + 615).clone()), ("ask", rt::k(K + 616).clone())])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 617 /* car-wheels */).clone(), rt::k(K + 618).clone(), rt::k(K + 619).clone()], &[("avoid", rt::k(K + 620).clone()), ("ask", rt::k(K + 621).clone())])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 622 /* car-oil-use */).clone(), rt::k(K + 623).clone(), rt::k(K + 624).clone()], &[("avoid", rt::k(K + 625).clone()), ("ask", rt::k(K + 626).clone())])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 627 /* driving-theory-test */).clone(), rt::k(K + 628).clone(), rt::k(K + 629).clone()], &[("avoid", rt::k(K + 630).clone())])?);
i208.push(rt::call(&rt::g(n::G__entry), &[rt::k(K + 631 /* dash-cam */).clone(), rt::k(K + 632).clone(), rt::g(n::G__dash_cam)], &[("ask", rt::k(K + 633).clone()), ("bias", V::Int(2))])?); i208 }));
    Ok(())
}

fn init_2() -> R<()> {
    rt::gset(n::G_time_entries, rt::import_from(crate::knowledge::costs::ID, "time_entries")?);
    let mut y212 = rt::g_checked(n::G_ENTRIES, "ENTRIES")?;
    let z212 = crate::knowledge::costs::time_entries(&[V::tuple(vec![rt::k(K + 634 /* tyres */).clone(), rt::k(K + 635 /* car-service */).clone()])])?;
    rt::iadd(&mut y212, &z212)?;
    rt::gset(n::G_ENTRIES, y212);
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[rt::call(&rt::g(n::G__entry), &[rt::k(K + 636 /* keys-locked-in-the-car */).clone(), rt::k(K + 637).clone(), rt::k(K + 638).clone()], &[("avoid", rt::k(K + 639).clone()), ("bias", V::Int(1))])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[rt::call(&rt::g(n::G__entry), &[rt::k(K + 640 /* car-losing-power */).clone(), rt::k(K + 641).clone(), rt::k(K + 642).clone()], &[("avoid", rt::add(&rt::g_checked(n::G__NOT_BUYING, "_NOT_BUYING")?, rt::k(K + 643))?), ("bias", V::Int(2))])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[rt::call(&rt::g(n::G__entry), &[rt::k(K + 644 /* park-in-a-tight-space */).clone(), rt::k(K + 645).clone(), rt::k(K + 646).clone()], &[("avoid", rt::add(&rt::g_checked(n::G__NOT_BUYING, "_NOT_BUYING")?, rt::k(K + 647))?), ("bias", V::Int(1))])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[rt::call(&rt::g(n::G__entry), &[rt::k(K + 648 /* where-to-park */).clone(), rt::k(K + 649).clone(), rt::k(K + 650).clone()], &[("avoid", rt::add(&rt::g_checked(n::G__NOT_BUYING, "_NOT_BUYING")?, rt::k(K + 651))?), ("bias", V::Int(1))])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[rt::call(&rt::g(n::G__entry), &[rt::k(K + 652 /* hybrid-worth-it */).clone(), rt::k(K + 653).clone(), rt::k(K + 654).clone()], &[("avoid", rt::k(K + 655).clone())])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[rt::call(&rt::g(n::G__entry), &[rt::k(K + 656 /* car-dent */).clone(), rt::k(K + 657).clone(), rt::k(K + 658).clone()], &[("avoid", rt::add(&rt::g_checked(n::G__NOT_BUYING, "_NOT_BUYING")?, rt::k(K + 659))?), ("bias", V::Int(1))])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[rt::call(&rt::g(n::G__entry), &[rt::k(K + 660 /* car-paint */).clone(), rt::k(K + 661).clone(), rt::k(K + 662).clone()], &[("avoid", rt::k(K + 663).clone()), ("bias", V::Int(2))])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[rt::call(&rt::g(n::G__entry), &[rt::k(K + 664 /* screen-wash-top-up */).clone(), rt::k(K + 665).clone(), rt::k(K + 666).clone()], &[("avoid", rt::add(&rt::g_checked(n::G__NOT_BUYING, "_NOT_BUYING")?, rt::k(K + 667))?), ("bias", V::Int(1))])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 668 /* fuel-price */).clone(), rt::k(K + 669).clone(), rt::k(K + 670).clone(), rt::k(K + 671).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[rt::call(&rt::g(n::G__entry), &[rt::k(K + 672 /* washer-jets */).clone(), rt::k(K + 673).clone(), rt::k(K + 674).clone()], &[("avoid", rt::k(K + 675).clone())])?], &[])?;
    rt::gset(n::G_A_CAR_IS_NAMED, rt::add(rt::k(K + 676), &rt::b(B::tuple, &[rt::g_checked(n::G_MODELS, "MODELS")?], &[])?)?);
    rt::gset(n::G__a_car_is_named, rt::def(&SIG__a_car_is_named, vec![], self::_a_car_is_named));
    rt::gset(n::G__words_of_a_car_line, rt::def(&SIG__words_of_a_car_line, vec![], self::_words_of_a_car_line));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 677 /* car-transfer-name */).clone(), rt::k(K + 678).clone(), rt::k(K + 679).clone(), rt::k(K + 680).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_car_is_named), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 681 /* car-battery-health */).clone(), rt::k(K + 682).clone(), rt::k(K + 683).clone(), rt::k(K + 684).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_car_is_named), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 685 /* car-alarm-going-off */).clone(), rt::k(K + 686).clone(), rt::k(K + 687).clone(), rt::k(K + 688).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_car_is_named), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    Ok(())
}

fn init_3() -> R<()> {
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 689 /* car-roof-load */).clone(), rt::k(K + 690).clone(), rt::k(K + 691).clone(), rt::k(K + 692).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[rt::call(&rt::g(n::G__entry), &[rt::k(K + 693 /* what-a-handbrake-is-for */).clone(), rt::k(K + 694).clone(), rt::k(K + 695).clone()], &[("avoid", rt::k(K + 696).clone())])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[rt::call(&rt::g(n::G__entry), &[rt::k(K + 697 /* reading-a-tyre-size */).clone(), rt::k(K + 698).clone(), rt::k(K + 699).clone()], &[("avoid", rt::k(K + 700).clone())])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[rt::call(&rt::g(n::G__entry), &[rt::k(K + 701 /* what-a-clutch-is */).clone(), rt::k(K + 702).clone(), rt::k(K + 703).clone()], &[("avoid", rt::k(K + 704).clone())])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[rt::call(&rt::g(n::G__entry), &[rt::k(K + 705 /* driving-an-electric-car */).clone(), rt::k(K + 706).clone(), rt::k(K + 707).clone()], &[("avoid", rt::k(K + 708).clone())])?], &[])?;
    rt::gset(n::G_WRONG_WITH_IT, rt::k(K + 709).clone());
    rt::gset(n::G__says_something_is_wrong, rt::def(&SIG__says_something_is_wrong, vec![], self::_says_something_is_wrong));
    rt::gset(n::G__how_to, rt::def(&SIG__how_to, vec![], self::_how_to));
    rt::gset(n::G_DRIVING_A_WAY, rt::k(K + 710).clone());
    let _ = V::tuple(vec![rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[rt::call(&rt::g(n::G__entry), &[rt::k(K + 711 /* clutch-biting-point */).clone(), V::tuple(vec![rt::k(K + 712).clone(), rt::add(&rt::g_checked(n::G_DRIVING_A_WAY, "DRIVING_A_WAY")?, rt::k(K + 713))?]), self::_how_to(&[rt::k(K + 714).clone()])?], &[("avoid", rt::k(K + 715).clone())])?], &[])?]);
    let _ = V::tuple(vec![rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[rt::call(&rt::g(n::G__entry), &[rt::k(K + 716 /* change-gear-smoothly */).clone(), rt::k(K + 717).clone(), self::_how_to(&[rt::k(K + 718).clone()])?], &[("avoid", rt::k(K + 719).clone())])?], &[])?]);
    let _ = V::tuple(vec![rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[rt::call(&rt::g(n::G__entry), &[rt::k(K + 720 /* three-point-turn */).clone(), rt::k(K + 721).clone(), self::_how_to(&[rt::k(K + 722).clone()])?], &[("avoid", rt::k(K + 723).clone())])?], &[])?]);
    let _ = V::tuple(vec![rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[rt::call(&rt::g(n::G__entry), &[rt::k(K + 724 /* driving-in-the-dark */).clone(), rt::k(K + 725).clone(), self::_how_to(&[rt::k(K + 726).clone()])?], &[("avoid", rt::k(K + 727).clone())])?], &[])?]);
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[rt::call(&rt::g(n::G__entry), &[rt::k(K + 728 /* parking-on-a-hill */).clone(), rt::k(K + 729).clone(), rt::k(K + 730).clone()], &[("avoid", rt::k(K + 731).clone())])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[rt::call(&rt::g(n::G__entry), &[rt::k(K + 732 /* reversing-round-a-corner */).clone(), rt::k(K + 733).clone(), rt::k(K + 734).clone()], &[("avoid", rt::k(K + 735).clone())])?], &[])?;
    rt::gset(n::G__the_click_on_a_turn, rt::def(&SIG__the_click_on_a_turn, vec![], self::_the_click_on_a_turn));
    rt::gset(n::G__A_DEFINITION_ASK, rt::k(K + 736).clone());
    rt::gset(n::G__THE_CLICK_ON_A_TURN_REPLY, rt::k(K + 737).clone());
    rt::gset(n::G__CV_JOINT_DEFINITION, rt::k(K + 738).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[rt::call(&rt::g(n::G__entry), &[rt::k(K + 739 /* clicking-on-a-turn */).clone(), rt::k(K + 740).clone(), rt::g(n::G__the_click_on_a_turn)], &[("ask", rt::k(K + 741).clone()), ("avoid", rt::k(K + 742).clone()), ("bias", V::Int(3))])?], &[])?;
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    init_1()?;
    init_2()?;
    init_3()?;
    Ok(())
}
