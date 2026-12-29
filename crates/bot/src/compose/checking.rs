//! Generated from `bot/compose/checking.py` by tools/py2rs.py.
//!
//! The things the bot cannot see, and the one place that does see them.
//!
//! The floor of this bot is one reply for everything nobody knows, and on main that reply is the
//! honest shrug: "I'm not sure about that one, sorry - a quick search online will get you a solid
//! answer". It is honest, and it is useless to somebody who asked a question with a *place* behind
//! it. STYLE.md draws the line this module sits on:
//!
//!     What time does the post office on Hill Road close today?
//!     I can't check live opening hours, sorry. Search for the branch online: its listing on a map
//!     app usually shows today's hours, holidays included.
//!
//! Three things make that reply good, and none of them is in the shrug: it says what the bot cannot
//! do (check live hours), it names the one place that can (the branch's listing on a map app), and it
//! does not guess. The pool cannot do that for every line - it does not know what the line is about -
//! so this module reads the line for the *kind* of thing being asked about and gives the limit, the
//! place to look and, where it helps, one short question.
//!
//!     is it on iplayer                      "I can't see what's on iPlayer from here, sorry..."
//!     what time is the last train to leeds  "...no live train times from me - a journey planner..."
//!     whats the best beach in cornwall      "...I don't know the beaches round there well enough..."
//!     how about moving to spain             "...it depends on your passport - gov.uk's living
//!                                            abroad pages and the country's own official site..."
//!     will it frost tonight                 "...no live weather from me - a forecast app has
//!                                            today's, hour by hour..."
//!
//! Six kinds are here and no more, because each one has either a *named* place that knows or a list
//! the bot has already given, and that is what makes the reply worth more than a search: a service's
//! own catalogue, a journey planner, the place's own listing, the government that writes the rules,
//! the sky over the person's own postcode, and - the sixth - the checks the bot itself named a turn or
//! two ago, handed back when the person asks what to check before they commit.
//! Anything else stands down (returns None) and the floor answers as it did before.
//!
//! Two more were added after the operator's note that a pointer on its own is not an answer: a choice
//! between two named things, and an ask for a shortlist. Neither names a subject - that is exactly
//! what the line does not have - so each one says the part that is true of every question of its
//! shape, what to look for and the usual first step, and then asks the one thing only the person
//! knows. That is STYLE.md's "what to look for" half of "Not knowing, honestly", and it comes before
//! any mention of where the rest lives.
//!
//! This is a last resort and it is written to be one: `bot/modules/greeting.py` asks it alongside the
//! detail of an answer and the composer, and the composer is asked first, so a line any entry, any
//! module or the composer can answer never reaches this file. What it can lose is a line the shrug
//! would have got; what it cannot do is take a turn away from a better answer, or invent a fact to
//! fill the gap. Nothing here is a fact about the world: every reply says only what the bot cannot
//! check, what decides a thing of that kind, and where a person can find the rest.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 16;
const K: u32 = 537;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 481;
    pub const G_COUNTRIES: u32 = 482;
    pub const G_HOME_NATIONS: u32 = 483;
    pub const G_pick: u32 = 484;
    pub const G_HOME_COUNTRIES: u32 = 485;
    pub const G_NOT_HOME_COUNTRIES: u32 = 486;
    pub const G_MOVE_HOME_NAMES: u32 = 487;
    pub const G__A_NAMED_COUNTRY: u32 = 488;
    pub const G__a_named_country_in: u32 = 489;
    pub const G_SERVICES: u32 = 490;
    pub const G_NOT_AVAILABILITY: u32 = 491;
    pub const G_TRAVEL: u32 = 492;
    pub const G__A_COMPARISON: u32 = 493;
    pub const G_GET_FROM_TO: u32 = 494;
    pub const G_WANTS_A_TIME: u32 = 495;
    pub const G_NOT_A_DESTINATION: u32 = 496;
    pub const G_NOT_A_JOURNEY: u32 = 497;
    pub const G_PICKS: u32 = 498;
    pub const G_SHOPS: u32 = 499;
    pub const G_SHOP_ASK: u32 = 500;
    pub const G_PICK_NOT: u32 = 501;
    pub const G_A_TIME_NOT_A_PLACE: u32 = 502;
    pub const G_A_NOT_A_PLACE: u32 = 503;
    pub const G_A_PLACE: u32 = 504;
    pub const G_WANTS_A_PICK: u32 = 505;
    pub const G_A_MEAL_TIME: u32 = 506;
    pub const G_A_PART_OF_DAY: u32 = 507;
    pub const G_WANTS_A_PLAN: u32 = 508;
    pub const G_AN_ON_ASK: u32 = 509;
    pub const G_MEAL_TIME_POOL: u32 = 510;
    pub const G_PART_OF_DAY_POOL: u32 = 511;
    pub const G__a_time_of_day: u32 = 512;
    pub const G_THINGS_TO_DO_POOL: u32 = 513;
    pub const G_WANTS_A_THING_DONE: u32 = 514;
    pub const G_ASKS_WHAT_TO_DO: u32 = 515;
    pub const G_WANTS_A_DAY_OUT: u32 = 516;
    pub const G_DAY_OUT_NOT: u32 = 517;
    pub const G_A_THING_IN_HAND: u32 = 518;
    pub const G_A_PLACE_THERE: u32 = 519;
    pub const G_A_BARE_DAY_OUT: u32 = 520;
    pub const G_A_TRIP_BEFORE: u32 = 521;
    pub const G_NOT_A_DAY_OUT_PLACE: u32 = 522;
    pub const G_A_TIME_AFTER: u32 = 523;
    pub const G_ABROAD: u32 = 524;
    pub const G_MOVING: u32 = 525;
    pub const G_GOING_AWAY: u32 = 526;
    pub const G_A_THING_NOT_A_PLACE: u32 = 527;
    pub const G_NOT_THE_PAPERWORK: u32 = 528;
    pub const G_MOVING_HOUSE: u32 = 529;
    pub const G_COUNCIL_WORD: u32 = 530;
    pub const G_PARKING_RULE: u32 = 531;
    pub const G_WANTS_THE_RULES: u32 = 532;
    pub const G_SERVICES_POOL: u32 = 533;
    pub const G_JOURNEY_POOL: u32 = 534;
    pub const G_ROUTE_ENDS_POOL: u32 = 535;
    pub const G__THE_ENDS: u32 = 536;
    pub const G__THE_ENDS_REVERSED: u32 = 537;
    pub const G__NOT_THE_PLACE: u32 = 538;
    pub const G__the_route_ends: u32 = 539;
    pub const G__A_QUALIFIER_AFTER_THE_PLACE: u32 = 540;
    pub const G__A_NAME_PART: u32 = 541;
    pub const G__without_a_qualifier: u32 = 542;
    pub const G__a_place_name: u32 = 543;
    pub const G_ROUTE_POOL: u32 = 544;
    pub const G_PICK_POOL: u32 = 545;
    pub const G_SHOP_POOL: u32 = 546;
    pub const G_ABROAD_POOL: u32 = 547;
    pub const G_WEATHER_POOL: u32 = 548;
    pub const G_A_SKY_ASK: u32 = 549;
    pub const G_A_SETTING: u32 = 550;
    pub const G_COUNCIL_POOL: u32 = 551;
    pub const G_CHOICE_POOL: u32 = 552;
    pub const G_SHORTLIST_POOL: u32 = 553;
    pub const G_FORM_FROM_POOL: u32 = 554;
    pub const G_FORM_TO_POOL: u32 = 555;
    pub const G__said: u32 = 556;
    pub const G__the_line_before: u32 = 557;
    pub const G__the_answers_before: u32 = 558;
    pub const G__the_checks_in: u32 = 559;
    pub const G__about_a_check: u32 = 560;
    pub const G__named_service: u32 = 561;
    pub const G__about_a_service: u32 = 562;
    pub const G__about_a_shop: u32 = 563;
    pub const G__the_mode_named: u32 = 564;
    pub const G__about_a_journey: u32 = 565;
    pub const G_ONLY_A_SUBJECT: u32 = 566;
    pub const G_HAS_A_VERB: u32 = 567;
    pub const G_A_QUESTION_OF_ITS_OWN: u32 = 568;
    pub const G_A_FEW_WORDS: u32 = 569;
    pub const G_POINTING_WORDS: u32 = 570;
    pub const G_SUBJECT_KINDS: u32 = 571;
    pub const G__SUBJECT_LABEL: u32 = 572;
    pub const G__SUBJECT_MODE: u32 = 573;
    pub const G__a_country_not_home: u32 = 574;
    pub const G__about_the_subject_named: u32 = 575;
    pub const G__about_a_pick: u32 = 576;
    pub const G__the_home_town: u32 = 577;
    pub const G__the_lines_of_this_question: u32 = 578;
    pub const G__the_move_was_to_their_own_town: u32 = 579;
    pub const G__a_day_out: u32 = 580;
    pub const G__about_the_rules: u32 = 581;
    pub const G_WANTS_A_CHOICE: u32 = 582;
    pub const G_NOT_A_CHOICE: u32 = 583;
    pub const G_WANTS_A_SHORTLIST: u32 = 584;
    pub const G_NOT_A_SHORTLIST: u32 = 585;
    pub const G_GET_A_FORM: u32 = 586;
    pub const G_SEND_A_FORM: u32 = 587;
    pub const G_NOT_A_FORM: u32 = 588;
    pub const G__a_form: u32 = 589;
    pub const G__a_choice: u32 = 590;
    pub const G__a_shortlist: u32 = 591;
    pub const G__about_the_sky: u32 = 592;
    pub const G_WANTS_A_CHECK: u32 = 593;
    pub const G_CHECK_OF_SOMETHING_ELSE: u32 = 594;
    pub const G_A_CHECK_SENTENCE: u32 = 595;
    pub const G_NOT_A_CHECK_SENTENCE: u32 = 596;
    pub const G_A_CONDITION: u32 = 597;
    pub const G_CHECKS_POOL: u32 = 598;
    pub const G_the_checks_already_named: u32 = 599;
    pub const G_answer_for: u32 = 600;
}


/// True when the line names a country other than this one.
pub fn _a_named_country_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_names = V::Undef;
    if rt::is_none(&rt::g(n::G__A_NAMED_COUNTRY)) {
        let _ = rt::import_from(crate::knowledge::geography::ID, "COUNTRIES")?;
        let _ = rt::import_from(crate::knowledge::geography::ID, "_COUNTRY_ALIASES")?;
        v_names = rt::b(B::sorted, &[rt::sub(&rt::bit_or(&rt::b(B::set, &[rt::g(crate::knowledge::geography::n::G_COUNTRIES)], &[])?, &rt::b(B::set, &[rt::g(crate::knowledge::geography::n::G__COUNTRY_ALIASES)], &[])?)?, &rt::g(n::G_MOVE_HOME_NAMES))?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?;
        rt::gset(n::G__A_NAMED_COUNTRY, rt::b(B::re_compile, &[rt::add(&rt::add(rt::k(K + 0 /* \\b(?: */), &rt::join(rt::k(K + 1 /* | */), { let mut l1: Vec<V> = Vec::new();
        for x2 in rt::iter(&v_names)? {
        let v_name = x2;
        l1.push(rt::b(B::re_escape, &[v_name.clone()], &[])?);
        }
l1 })?)?, rt::k(K + 2 /* )\\b */))?, V::Int(2)], &[])?);
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__A_NAMED_COUNTRY), "search", &[{ let o3 = v_text.clone(); if rt::truthy(&o3) { o3 } else { rt::k(K + 3 /*  */).clone() } }], &[])?)));
}
static SIG__a_named_country_in: rt::Sig = rt::Sig { name: "_a_named_country_in", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The reply for a plan asked about a meal or a part of the day, or None.
///
/// Only a line that names a time and asks what to do with it. A place named as well as the time
/// ("what should we do in the evening in rome") is the day-out reading's, a person or a ward is
/// not a plan at all, and a line that asks what to cook has a card of its own.
pub fn _a_time_of_day(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_meal = V::Undef;
    let mut v_part = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_match = V::Undef;
    let mut v_meal_pool = V::Undef;
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    v_meal = rt::method(&rt::g(n::G_A_MEAL_TIME), "search", &[v_said.clone()], &[])?;
    v_part = rt::method(&rt::g(n::G_A_PART_OF_DAY), "search", &[v_said.clone()], &[])?;
    if (!(rt::truthy(&v_meal) || rt::truthy(&v_part)) || !rt::truthy(&rt::method(&rt::g(n::G_WANTS_A_PLAN), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_NOT_A_DAY_OUT_PLACE), "search", &[v_said.clone()], &[])?) {
        return Ok(V::None);
    }
    v_rest = v_said.clone();
    'l5: for x4 in rt::iter(&V::tuple(vec![v_meal.clone(), v_part.clone()]))? {
        v_match = x4;
        if rt::truthy(&v_match) {
            v_rest = rt::method(&v_rest, "replace", &[rt::method(&v_match, "group", &[V::Int(0)], &[])?, rt::k(K + 4 /*   */).clone()], &[])?;
        }
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_PLACE), "search", &[v_rest.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_PLACE_THERE), "search", &[v_rest.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_meal_pool = { let o6 = v_meal.clone(); if !rt::truthy(&o6) { o6 } else { V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_AN_ON_ASK), "search", &[v_said.clone()], &[])?)) } };
    return Ok(crate::compose::pick(&[if rt::truthy(&v_meal_pool) { rt::g(n::G_MEAL_TIME_POOL) } else { rt::g(n::G_PART_OF_DAY_POOL) }, V::dict(rt::Dict::default()), v_said.clone()])?);
}
static SIG__a_time_of_day: rt::Sig = rt::Sig { name: "_a_time_of_day", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The two places in a route ask, as the person wrote them, or None.
///
/// The line is a route question already, so the ends are the last two place-like runs of words
/// around "from" and "to". Anything longer than four words is not a place name a person typed,
/// and a line whose ends are only "the"/"my" has none to say back.
pub fn _the_route_ends(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_pattern = V::Undef;
    let mut v_found = V::Undef;
    let mut v_end = V::Undef;
    let mut v_start = V::Undef;
    'l9: for x8 in rt::iter(&V::tuple(vec![rt::g(n::G__THE_ENDS), rt::g(n::G__THE_ENDS_REVERSED)]))? {
        v_pattern = x8;
        v_found = rt::method(&v_pattern, "search", &[v_said.clone()], &[])?;
        if !rt::truthy(&v_found) {
            continue 'l9;
        }
        v_end = self::_a_place_name(&[rt::method(&v_found, "group", &[rt::k(K + 5 /* end */).clone()], &[])?])?;
        v_start = self::_a_place_name(&[rt::method(&v_found, "group", &[rt::k(K + 6 /* start */).clone()], &[])?])?;
        if (rt::truthy(&v_end) && rt::truthy(&v_start) && !rt::eq(&rt::lower(&v_end)?, &rt::lower(&v_start)?)) {
            return Ok(V::tuple(vec![v_start.clone(), v_end.clone()]));
        }
    }
    return Ok(V::None);
}
static SIG__the_route_ends: rt::Sig = rt::Sig { name: "_the_route_ends", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The place alone, with anything said after it about how or when cut off.
pub fn _without_a_qualifier(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_run = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_found = V::Undef;
    let mut v_rest = V::Undef;
    v_text = rt::method(&rt::str(&{ let o10 = v_run.clone(); if rt::truthy(&o10) { o10 } else { rt::k(K + 3 /*  */).clone() } }), "strip", &[rt::k(K + 7 /*  .?,' */).clone()], &[])?;
    'l12: for x11 in rt::iter(&rt::method(&rt::g(n::G__A_QUALIFIER_AFTER_THE_PLACE), "finditer", &[v_text.clone()], &[])?)? {
        v_found = x11;
        if rt::contains(rt::k(K + 8), &rt::lower(&rt::method(&v_found, "group", &[rt::k(K + 9 /* word */).clone()], &[])?)?)? {
            v_rest = rt::split(&rt::slice(&v_text, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?)?;
            if (rt::truthy(&v_rest) && rt::contains(&rt::g(n::G__A_NAME_PART), &rt::lower(&rt::method(&rt::index(&v_rest, &V::Int(0))?, "strip", &[rt::k(K + 10 /* ., */).clone()], &[])?)?)?) {
                continue 'l12;
            }
        }
        return Ok(rt::slice(&v_text, &V::None, &rt::method(&v_found, "start", &[], &[])?, &V::None)?);
    }
    return Ok(v_text.clone());
}
static SIG__without_a_qualifier: rt::Sig = rt::Sig { name: "_without_a_qualifier", params: &["run"], positional: 1, vararg: false, kwarg: false };

pub fn _a_place_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_run = a[0].clone();
    let mut v_words = V::Undef;
    v_words = V::list({ let mut l13: Vec<V> = Vec::new();
    for x14 in rt::iter(&rt::split(&self::_without_a_qualifier(&[v_run.clone()])?)?)? {
    let v_word = x14;
    if !rt::truthy(&v_word) { continue; }
    l13.push(v_word.clone());
    }
l13 });
    'l15: loop {
        if !(rt::truthy(&v_words) && rt::contains(&rt::g(n::G__NOT_THE_PLACE), &rt::index(&v_words, &V::Int(-1))?)?) { break 'l15; }
        let _ = rt::method(&v_words, "pop", &[], &[])?;
    }
    'l16: loop {
        if !(rt::truthy(&v_words) && rt::contains(rt::k(K + 11), &rt::index(&v_words, &V::Int(0))?)?) { break 'l16; }
        let _ = rt::method(&v_words, "pop", &[V::Int(0)], &[])?;
    }
    if (!rt::truthy(&v_words) || rt::gt(&V::int(rt::len(&v_words)?), &V::Int(4))? || { let mut r17 = false;
    'g17: for x18 in rt::iter(&v_words)? {
    let v_word = x18;
    if rt::contains(rt::k(K + 12), &v_word)? { r17 = true; break 'g17; }
    }
r17 }) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    return Ok(rt::method(rt::k(K + 4 /*   */), "join", &[v_words.clone()], &[])?);
}
static SIG__a_place_name: rt::Sig = rt::Sig { name: "_a_place_name", params: &["run"], positional: 1, vararg: false, kwarg: false };

pub fn _said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::lower(&rt::str(&{ let o19 = v_text.clone(); if rt::truthy(&o19) { o19 } else { rt::k(K + 3 /*  */).clone() } }))?);
}
static SIG__said: rt::Sig = rt::Sig { name: "_said", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// What the person said in the last few turns, or "" on the first turn.
///
/// A follow-up names what is being asked about and not where: "we're thinking of moving to spain"
/// then "what paperwork do i need", and "we're going to cornwall in august" ... then "any good
/// beaches for the kids" are one question in two turns, and the second turn alone has no country
/// and no place in it. Only the kind is read from the earlier lines, never the answer, and the
/// last three are enough for a person to have changed the subject.
pub fn _the_line_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_said = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_turns = V::list({ let mut l20: Vec<V> = Vec::new();
    for x21 in rt::iter(&{ let o22 = rt::get(&v_memory, rt::k(K + 13 /* turns */))?; if rt::truthy(&o22) { o22 } else { V::list(vec![]) } })? {
    let v_turn = x21;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l20.push(v_turn.clone());
    }
l20 });
    v_said = V::list({ let mut l23: Vec<V> = Vec::new();
    for x24 in rt::iter(&rt::slice(&v_turns, &V::Int(-3), &V::None, &V::None)?)? {
    let v_turn = x24;
    l23.push(rt::lower(&rt::str(&{ let o25 = rt::get(&v_turn, rt::k(K + 14 /* user */))?; if rt::truthy(&o25) { o25 } else { rt::k(K + 3 /*  */).clone() } }))?);
    }
l23 });
    return Ok(rt::method(rt::k(K + 4 /*   */), "join", &[v_said.clone()], &[])?);
}
static SIG__the_line_before: rt::Sig = rt::Sig { name: "_the_line_before", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The bot's own last few answers, newest first, or [] on the first turn.
///
/// Newest first because a person asking what to check is asking about the thing that is still on
/// the table: "what should i check" three turns after the price came up is about the price, and an
/// answer from before that is about something they have moved on from.
pub fn _the_answers_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_count = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_found = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::list(vec![]));
    }
    v_turns = V::list({ let mut l26: Vec<V> = Vec::new();
    for x27 in rt::iter(&{ let o28 = rt::get(&v_memory, rt::k(K + 13 /* turns */))?; if rt::truthy(&o28) { o28 } else { V::list(vec![]) } })? {
    let v_turn = x27;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l26.push(v_turn.clone());
    }
l26 });
    v_found = V::list({ let mut l29: Vec<V> = Vec::new();
    for x30 in rt::iter(&rt::slice(&v_turns, &rt::neg(&v_count)?, &V::None, &V::None)?)? {
    let v_turn = x30;
    l29.push(rt::strip(&rt::str(&{ let o31 = rt::get(&v_turn, rt::k(K + 15 /* bot */))?; if rt::truthy(&o31) { o31 } else { rt::k(K + 3 /*  */).clone() } }))?);
    }
l29 });
    return Ok(V::list({ let mut l32: Vec<V> = Vec::new();
    for x33 in rt::iter(&rt::b(B::reversed, &[v_found.clone()], &[])?)? {
    let v_line = x33;
    if !rt::truthy(&v_line) { continue; }
    l32.push(v_line.clone());
    }
l32 }));
}
static SIG__the_answers_before: rt::Sig = rt::Sig { name: "_the_answers_before", params: &["memory", "count"], positional: 2, vararg: false, kwarg: false };

/// The sentence of an answer that names the conditions, or "".
///
/// Taken whole, and not cut at a comma: the conditions *are* the sentence, and "A second-hand one
/// is fine if the frame is straight" without the brakes and the fabric is half the list the person
/// asked for. A long sentence is handed back as it is for the same reason; the only answers
/// skipped are the ones that are a question or a shrug, which name nothing.
pub fn _the_checks_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_sentence = V::Undef;
    v_found = V::list(vec![]);
    'l36: for x34 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 16 /* (?<=[.!?])\\s+ */).clone(), rt::str(&{ let o35 = v_answer.clone(); if rt::truthy(&o35) { o35 } else { rt::k(K + 3 /*  */).clone() } })], &[])?)? {
        v_sentence = x34;
        v_sentence = rt::strip(&rt::method(&rt::strip(&v_sentence)?, "strip", &[rt::k(K + 17 /* \"'“” */).clone()], &[])?)?;
        if (!rt::truthy(&v_sentence) || rt::gt(&V::int(rt::len(&v_sentence)?), &V::Int(320))?) {
            continue 'l36;
        }
        if rt::truthy(&rt::method(&rt::g(n::G_NOT_A_CHECK_SENTENCE), "search", &[v_sentence.clone()], &[])?) {
            continue 'l36;
        }
        if rt::truthy(&rt::method(&rt::g(n::G_A_CHECK_SENTENCE), "search", &[v_sentence.clone()], &[])?) {
            let _ = rt::method(&v_found, "append", &[v_sentence.clone()], &[])?;
        }
    }
    'l38: for x37 in rt::iter(&v_found)? {
        v_sentence = x37;
        if rt::truthy(&rt::method(&rt::g(n::G_A_CONDITION), "search", &[v_sentence.clone()], &[])?) {
            return Ok(v_sentence.clone());
        }
    }
    return Ok(if rt::truthy(&v_found) { rt::index(&v_found, &V::Int(0))? } else { rt::k(K + 3 /*  */).clone() });
}
static SIG__the_checks_in: rt::Sig = rt::Sig { name: "_the_checks_in", params: &["answer"], positional: 1, vararg: false, kwarg: false };

/// The checks the bot has named, handed back, or None.
///
/// The reply is the bot's own sentence with one line about what to do with it and, in two of the
/// three, a short question. Nothing is added to the list: a check this file made up would be a
/// fact about a pram or a boiler that the knowledge base has not got, which is the one thing a
/// last resort may not do. So an ask with no such sentence behind it stands down and the floor
/// answers as it did before.
pub fn _about_a_check(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_answer = V::Undef;
    let mut v_checks = V::Undef;
    if (rt::is_none(&rt::method(&rt::g(n::G_WANTS_A_CHECK), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_CHECK_OF_SOMETHING_ELSE), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    'l40: for x39 in rt::iter(&self::_the_answers_before(&[v_memory.clone(), V::Int(4)])?)? {
        v_answer = x39;
        v_checks = self::_the_checks_in(&[v_answer.clone()])?;
        if !rt::truthy(&v_checks) {
            continue 'l40;
        }
        if !rt::contains(rt::k(K + 18 /* .!? */), &rt::index(&v_checks, &V::Int(-1))?)? {
            let z41 = rt::k(K + 19 /* . */).clone();
            rt::iadd(&mut v_checks, &z41)?;
        }
        return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_CHECKS_POOL), { let o43 = v_understood.clone(); if rt::truthy(&o43) { o43 } else { V::dict(rt::Dict::default()) } }, v_said.clone()])?, "replace", &[rt::k(K + 20 /* {checks} */).clone(), v_checks.clone()], &[])?);
    }
    return Ok(V::None);
}
static SIG__about_a_check: rt::Sig = rt::Sig { name: "_about_a_check", params: &["said", "understood", "memory"], positional: 3, vararg: false, kwarg: false };

/// The service a line names, as (the word in the line, the name on screen), or ("", "").
///
/// The longest name wins, because "bbc iplayer" and "iplayer" are the same service and "sky go"
/// is a narrower thing than "sky".
pub fn _named_service(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_best = V::Undef;
    let mut v_word = V::Undef;
    let mut v_shown = V::Undef;
    let mut v_chosen = V::Undef;
    v_best = rt::k(K + 3 /*  */).clone();
    'l45: for x44 in rt::iter(&rt::g(n::G_SERVICES))? {
        let w46 = x44;
        let u46 = rt::unpack(&w46, 2)?;
        v_word = u46[0].clone();
        v_shown = u46[1].clone();
        if (rt::gt(&V::int(rt::len(&v_word)?), &V::int(rt::len(&v_best)?))? && rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 21 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 21 /* \\b */))?, v_said.clone()], &[])?)) {
            let p47_0 = v_word.clone();
            let p47_1 = v_shown.clone();
            v_best = p47_0;
            v_chosen = p47_1;
        }
    }
    return Ok(if rt::truthy(&v_best) { V::tuple(vec![v_best.clone(), rt::bound(&v_chosen, "chosen")?]) } else { rt::k(K + 22).clone() });
}
static SIG__named_service: rt::Sig = rt::Sig { name: "_named_service", params: &["said"], positional: 1, vararg: false, kwarg: false };

pub fn _about_a_service(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_word = V::Undef;
    let mut v_service = V::Undef;
    let mut v_platform = V::Undef;
    let w48 = self::_named_service(&[v_said.clone()])?;
    let u48 = rt::unpack(&w48, 2)?;
    v_word = u48[0].clone();
    v_service = u48[1].clone();
    if (!rt::truthy(&v_word) || rt::truthy(&rt::method(&rt::g(n::G_NOT_AVAILABILITY), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_platform = rt::b(B::re_compile, &[rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 23 /* \\b(?:on|from|at|via|in)\\s+(?:the\\s+)? */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 24 /* \\b|\\b */))?, &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 25 /* (?:'s|s')\\b|\\b */))?, &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 26))?, &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 21 /* \\b */))?, V::Int(2)], &[])?;
    if !rt::truthy(&rt::method(&v_platform, "search", &[v_said.clone()], &[])?) {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 27).clone(), v_said.clone(), V::Int(2)], &[])?) {
        return Ok(V::None);
    }
    return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_SERVICES_POOL), { let o50 = v_understood.clone(); if rt::truthy(&o50) { o50 } else { V::dict(rt::Dict::default()) } }, v_said.clone()])?, "replace", &[rt::k(K + 28 /* {service} */).clone(), v_service.clone()], &[])?);
}
static SIG__about_a_service: rt::Sig = rt::Sig { name: "_about_a_service", params: &["said", "understood"], positional: 2, vararg: false, kwarg: false };

/// The shop a line asks about, in the form the reply uses, or "".
///
/// The name alone is not the shop: "my boots creak when i walk" is about footwear and "boots"
/// there is a pair of them, so the name has to be in a frame that makes it a shop - at, in, from,
/// to, "does", or its own possessive.
pub fn _about_a_shop(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_best = V::Undef;
    let mut v_word = V::Undef;
    let mut v_shown = V::Undef;
    let mut v_frame = V::Undef;
    let mut v_chosen = V::Undef;
    v_best = rt::k(K + 3 /*  */).clone();
    'l52: for x51 in rt::iter(&rt::g(n::G_SHOPS))? {
        let w53 = x51;
        let u53 = rt::unpack(&w53, 2)?;
        v_word = u53[0].clone();
        v_shown = u53[1].clone();
        v_frame = rt::b(B::re_search, &[rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 29), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 30 /* \\b)|(?:\\b */))?, &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 31 /* (?:'s|s')\\b) */))?, v_said.clone()], &[])?;
        if (rt::truthy(&v_frame) && rt::gt(&V::int(rt::len(&v_word)?), &V::int(rt::len(&v_best)?))?) {
            let p54_0 = v_word.clone();
            let p54_1 = v_shown.clone();
            v_best = p54_0;
            v_chosen = p54_1;
        }
    }
    if (!rt::truthy(&v_best) || !rt::truthy(&rt::method(&rt::g(n::G_SHOP_ASK), "search", &[v_said.clone()], &[])?)) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    return Ok(rt::bound(&v_chosen, "chosen")?);
}
static SIG__about_a_shop: rt::Sig = rt::Sig { name: "_about_a_shop", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The service noun as the pools need it: a modifier before "times", so always singular.
///
/// The line can name the service in the plural - "how often do the buses run", "how often do the
/// trains run on sunday" - and the slot it fills is "No live {mode} times", where the noun is
/// doing the work of an adjective. So a plural is put in the singular there; "no live buses
/// times" is not a sentence anybody says. Which plural belongs to which singular is already the
/// table above, so nothing is guessed from the ending of the word.
pub fn _the_mode_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_mode = a[0].clone();
    let mut v_single = V::Undef;
    v_single = rt::index(&{ let o55 = rt::get(&rt::g(n::G_TRAVEL), &rt::lower(&{ let o56 = v_mode.clone(); if rt::truthy(&o56) { o56 } else { rt::k(K + 3 /*  */).clone() } })?)?; if rt::truthy(&o55) { o55 } else { rt::k(K + 22).clone() } }, &V::Int(0))?;
    return Ok({ let o57 = v_single.clone(); if rt::truthy(&o57) { o57 } else { v_mode.clone() } });
}
static SIG__the_mode_named: rt::Sig = rt::Sig { name: "_the_mode_named", params: &["mode"], positional: 1, vararg: false, kwarg: false };

pub fn _about_a_journey(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_word = V::Undef;
    let mut v_single = V::Undef;
    let mut v_plural = V::Undef;
    let mut v_noun = V::Undef;
    let mut v_mode = V::Undef;
    if (rt::truthy(&rt::method(&rt::g(n::G_GET_FROM_TO), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_NOT_A_DESTINATION), "search", &[v_said.clone()], &[])?) && !{ let mut r58 = false;
    'g58: for x59 in rt::iter(&rt::g(n::G_TRAVEL))? {
    let v_word = x59;
    if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 21 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 21 /* \\b */))?, v_said.clone()], &[])?) { r58 = true; break 'g58; }
    }
r58 }) {
        return Ok(rt::k(K + 32 /* route */).clone());
    }
    'l61: for x60 in rt::iter(&rt::method(&rt::g(n::G_TRAVEL), "items", &[], &[])?)? {
        let w62 = x60;
        let u62 = rt::unpack(&w62, 2)?;
        v_word = u62[0].clone();
        let w63 = u62[1].clone();
        let u63 = rt::unpack(&w63, 2)?;
        v_single = u63[0].clone();
        v_plural = u63[1].clone();
        v_noun = rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 33), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 21 /* \\b */))?, v_said.clone()], &[])?;
        if !rt::truthy(&v_noun) {
            continue 'l61;
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_NOT_A_JOURNEY), "search", &[v_said.clone()], &[])?) || !rt::truthy(&rt::method(&rt::g(n::G_WANTS_A_TIME), "search", &[v_said.clone()], &[])?)) {
            return Ok(V::None);
        }
        if rt::contains(rt::k(K + 34), &v_word)? {
            v_mode = rt::k(K + 35 /* Tube */).clone();
        } else {
            v_mode = v_single.clone();
        }
        return Ok(v_mode.clone());
    }
    return Ok(V::None);
}
static SIG__about_a_journey: rt::Sig = rt::Sig { name: "_about_a_journey", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The first country in the line that is not this one, or "".
///
/// Read from the knowledge base's own country list rather than a short list of holiday names,
/// because the thread can leave the UK in any direction and a council is then the wrong body.
pub fn _a_country_not_home(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_name = V::Undef;
    'l65: for x64 in rt::iter(&rt::g(n::G_NOT_HOME_COUNTRIES))? {
        v_name = x64;
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 21 /* \\b */), &rt::b(B::re_escape, &[v_name.clone()], &[])?)?, rt::k(K + 21 /* \\b */))?, v_text.clone()], &[])?) {
            return Ok(v_name.clone());
        }
    }
    return Ok(rt::k(K + 3 /*  */).clone());
}
static SIG__a_country_not_home: rt::Sig = rt::Sig { name: "_a_country_not_home", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The limit and the place that knows, for a follow-up that names only a subject.
///
/// "what about the schools" after a house move is a question about admissions, and it went to
/// the search shrug because there is no verb to read. The noun is the whole of it, and it names
/// a kind with a place behind it, so the answer here is the same one the long version of the
/// line would have got. Anything else - a subject nobody keeps ("what about the parsnips",
/// "what about a stainless steel one") - is left to the floor, which is where it was.
pub fn _about_the_subject_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_before = a[2].clone();
    let mut v_lead = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_words_in_line = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_words = V::Undef;
    let mut v_named = V::Undef;
    let mut v_left = V::Undef;
    let mut v_word = V::Undef;
    let mut v_thing = V::Undef;
    v_lead = rt::method(&rt::g(n::G_ONLY_A_SUBJECT), "match", &[v_said.clone()], &[])?;
    if !rt::truthy(&v_lead) {
        return Ok(V::None);
    }
    v_rest = rt::method(&rt::slice(&v_said, &rt::method(&v_lead, "end", &[], &[])?, &V::None, &V::None)?, "strip", &[rt::k(K + 36 /*  ?.!, */).clone()], &[])?;
    if (!rt::truthy(&v_rest) || rt::gt(&V::int(rt::len(&rt::split(&v_rest)?)?), &rt::g(n::G_A_FEW_WORDS))? || rt::truthy(&rt::method(&rt::g(n::G_A_QUESTION_OF_ITS_OWN), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::strip(&rt::slice(&v_said, &rt::method(&v_lead, "start", &[], &[])?, &rt::method(&v_lead, "end", &[], &[])?, &V::None)?)?, "startswith", &[rt::k(K + 37).clone()], &[])?) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 38 /* what about */).clone(), rt::slice(&v_said, &V::None, &rt::method(&v_lead, "end", &[], &[])?, &V::None)?, V::Int(2)], &[])?)) {
        if rt::truthy(&rt::method(&rt::g(n::G_HAS_A_VERB), "search", &[v_said.clone()], &[])?) {
            return Ok(V::None);
        }
    }
    v_words_in_line = V::list({ let mut l66: Vec<V> = Vec::new();
    for x67 in rt::iter(&rt::split(&v_rest)?)? {
    let v_word = x67;
    l66.push(rt::method(&v_word, "strip", &[rt::k(K + 39 /* ?,.!' */).clone()], &[])?);
    }
l66 });
    'l69: for x68 in rt::iter(&rt::g(n::G_SUBJECT_KINDS))? {
        let w70 = x68;
        let u70 = rt::unpack(&w70, 2)?;
        v_kind = u70[0].clone();
        v_words = u70[1].clone();
        v_named = rt::method(&v_words, "search", &[v_rest.clone()], &[])?;
        if !rt::truthy(&v_named) {
            continue 'l69;
        }
        v_left = rt::b(B::list, &[v_words_in_line.clone()], &[])?;
        'l72: for x71 in rt::iter(&rt::split(&rt::lower(&rt::method(&v_named, "group", &[V::Int(0)], &[])?)?)?)? {
            v_word = x71;
            if rt::contains(&v_left, &v_word)? {
                let _ = rt::method(&v_left, "remove", &[v_word.clone()], &[])?;
            }
        }
        if rt::truthy(&V::list({ let mut l73: Vec<V> = Vec::new();
        for x74 in rt::iter(&v_left)? {
        let v_word = x74;
        if !(rt::truthy(&v_word) && !rt::contains(&rt::g(n::G_POINTING_WORDS), &v_word)?) { continue; }
        l73.push(v_word.clone());
        }
l73 })) {
            continue 'l69;
        }
        if rt::eq_str(&v_kind, "council") {
            if (rt::truthy(&rt::method(&rt::g(n::G_ABROAD), "search", &[v_before.clone()], &[])?) || rt::truthy(&self::_a_country_not_home(&[v_before.clone()])?) || rt::truthy(&self::_a_country_not_home(&[v_said.clone()])?)) {
                return Ok(V::None);
            }
            return Ok(crate::compose::pick(&[rt::g(n::G_COUNCIL_POOL), { let o76 = v_understood.clone(); if rt::truthy(&o76) { o76 } else { V::dict(rt::Dict::default()) } }, v_said.clone()])?);
        }
        if rt::eq_str(&v_kind, "journey") {
            v_word = rt::lower(&rt::method(&v_named, "group", &[V::Int(0)], &[])?)?;
            return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_JOURNEY_POOL), { let o78 = v_understood.clone(); if rt::truthy(&o78) { o78 } else { V::dict(rt::Dict::default()) } }, v_said.clone()])?, "replace", &[rt::k(K + 42 /* {mode} */).clone(), self::_the_mode_named(&[rt::method(&rt::g(n::G__SUBJECT_MODE), "get", &[v_word.clone(), v_word.clone()], &[])?])?], &[])?);
        }
        v_thing = rt::get(&rt::g(n::G__SUBJECT_LABEL), &rt::lower(&rt::method(&v_named, "group", &[V::Int(0)], &[])?)?)?;
        if !rt::truthy(&v_thing) {
            return Ok(V::None);
        }
        if !(rt::truthy(&rt::method(&rt::g(n::G_A_PLACE), "search", &[v_rest.clone()], &[])?) || rt::truthy(&rt::b(B::re_search, &[rt::k(K + 43 /* \\b(?:there|here|nearby|local)\\b */).clone(), v_rest.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_PLACE), "search", &[v_before.clone()], &[])?) || rt::truthy(&rt::b(B::re_search, &[rt::k(K + 43 /* \\b(?:there|here|nearby|local)\\b */).clone(), v_before.clone()], &[])?)) {
            return Ok(V::None);
        }
        return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_PICK_POOL), { let o80 = v_understood.clone(); if rt::truthy(&o80) { o80 } else { V::dict(rt::Dict::default()) } }, v_said.clone()])?, "replace", &[rt::k(K + 44 /* {thing} */).clone(), v_thing.clone()], &[])?);
    }
    return Ok(V::None);
}
static SIG__about_the_subject_named: rt::Sig = rt::Sig { name: "_about_the_subject_named", params: &["said", "understood", "before"], positional: 3, vararg: false, kwarg: false };

/// The kind of place a line asks to be told about, or None.
///
/// Two things have to hold, and both of them are about the word being the thing asked *for*
/// rather than a place named on the way: an ask word ("best", "any good", "recommend") has to come
/// just before it, and it must not be the object of a preposition of place, so "anywhere nice to
/// eat near the beach" is a question about eating and not about beaches.
pub fn _about_a_pick(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_before = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_word = V::Undef;
    let mut v_match = V::Undef;
    let mut v_blocked = V::Undef;
    if (!rt::truthy(&rt::method(&rt::g(n::G_A_PLACE), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_PLACE), "search", &[v_before.clone()], &[])?)) {
        return Ok(V::None);
    }
    'l82: for x81 in rt::iter(&rt::g(n::G_PICKS))? {
        let w83 = x81;
        let u83 = rt::unpack(&w83, 2)?;
        v_words = u83[0].clone();
        v_thing = u83[1].clone();
        'l85: for x84 in rt::iter(&v_words)? {
            v_word = x84;
            'l87: for x86 in rt::iter(&rt::b(B::re_finditer, &[rt::add(&rt::add(rt::k(K + 21 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 21 /* \\b */))?, v_said.clone()], &[])?)? {
                v_match = x86;
                v_blocked = rt::get(&rt::g(n::G_PICK_NOT), &rt::index(&v_words, &V::Int(0))?)?;
                if (!rt::is_none(&v_blocked) && rt::truthy(&rt::method(&v_blocked, "search", &[v_said.clone()], &[])?)) {
                    break 'l87;
                }
                v_before = rt::slice(&v_said, &rt::b(B::max, &[V::Int(0), rt::sub(&rt::method(&v_match, "start", &[], &[])?, &V::Int(26))?], &[])?, &rt::method(&v_match, "start", &[], &[])?, &V::None)?;
                if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 45).clone(), v_before.clone()], &[])?) {
                    continue 'l87;
                }
                if !rt::truthy(&rt::method(&rt::g(n::G_WANTS_A_PICK), "search", &[v_before.clone()], &[])?) {
                    continue 'l87;
                }
                return Ok(v_thing.clone());
            }
        }
    }
    return Ok(V::None);
}
static SIG__about_a_pick: rt::Sig = rt::Sig { name: "_about_a_pick", params: &["said", "before"], positional: 2, vararg: false, kwarg: false };

/// The town the person's own words already put them in, lowercased, or ().
///
/// The understanding engine files a move already made as a home ("i just moved to bristol" is
/// `home: true`, `city: Bristol`), and a move being planned as a place or a plan instead
/// ("we're thinking of moving to spain" is a place with no home), so this reads the one and
/// not the other.
///
/// A country is not a town, and the engine files "i moved to france last year" the same way it
/// files the move to Bristol - `home: true`, `city: France` - so the guard read that home as the
/// town they are in and stood the paperwork down for the person who needs it most: "what
/// paperwork do i need to stay" after moving to France was answered with the search hedge. The
/// guard is about a town the move brought them to, so a country named as the home is left out -
/// except the four nations of the UK, where a move is a move at home and "what classes are on"
/// after "i moved to scotland" is the class question, not the paperwork.
pub fn _the_home_town(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_user = V::Undef;
    let mut v_plans = V::Undef;
    let mut v_found = V::Undef;
    let mut v_key = V::Undef;
    let mut v_value = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(rt::k(K + 46).clone());
    }
    v_user = rt::get(&v_memory, rt::k(K + 14 /* user */))?;
    if (!rt::isa(&v_user, &[B::dict]) || !rt::truthy(&rt::get(&v_user, rt::k(K + 47 /* home */))?)) {
        return Ok(rt::k(K + 46).clone());
    }
    v_plans = rt::get(&v_user, rt::k(K + 48 /* plans */))?;
    if rt::isa(&v_plans, &[B::str]) {
        v_plans = V::tuple(vec![v_plans.clone()]);
    }
    if rt::isa(&v_plans, &[B::list, B::tuple]) {
        if { let mut r88 = false;
        'g88: for x89 in rt::iter(&v_plans)? {
        let v_plan = x89;
        if (rt::truthy(&rt::method(&rt::g(n::G_GOING_AWAY), "search", &[rt::str(&v_plan)], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_MOVING), "search", &[rt::str(&v_plan)], &[])?)) { r88 = true; break 'g88; }
        }
r88 } {
            return Ok(rt::k(K + 46).clone());
        }
    }
    v_found = V::list(vec![]);
    'l91: for x90 in rt::iter(rt::k(K + 49))? {
        v_key = x90;
        v_value = rt::get(&v_user, &v_key)?;
        if rt::isa(&v_value, &[B::str]) {
            let _ = rt::method(&v_found, "append", &[rt::lower(&rt::strip(&v_value)?)?], &[])?;
        }
    }
    return Ok(V::tuple({ let mut l92: Vec<V> = Vec::new();
    for x93 in rt::iter(&v_found)? {
    let v_word = x93;
    if !(rt::truthy(&v_word) && (rt::contains(&rt::g(n::G_HOME_NATIONS), &v_word)? || !rt::contains(&rt::g(n::G_COUNTRIES), &v_word)?)) { continue; }
    l92.push(v_word.clone());
    }
l92 }));
}
static SIG__the_home_town: rt::Sig = rt::Sig { name: "_the_home_town", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The last few turns and this one, oldest first, as the person said them.
///
/// `_the_line_before` glues the earlier lines into one string, which is enough to say that
/// something was said about moving and not enough to say which came last. A move already made
/// and a move still to come are told apart by which of them is the newer.
pub fn _the_lines_of_this_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_earlier = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::list(vec![v_said.clone()]));
    }
    v_turns = V::list({ let mut l94: Vec<V> = Vec::new();
    for x95 in rt::iter(&{ let o96 = rt::get(&v_memory, rt::k(K + 13 /* turns */))?; if rt::truthy(&o96) { o96 } else { V::list(vec![]) } })? {
    let v_turn = x95;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l94.push(v_turn.clone());
    }
l94 });
    v_earlier = V::list({ let mut l97: Vec<V> = Vec::new();
    for x98 in rt::iter(&rt::slice(&v_turns, &V::Int(-3), &V::None, &V::None)?)? {
    let v_turn = x98;
    l97.push(rt::lower(&rt::str(&{ let o99 = rt::get(&v_turn, rt::k(K + 14 /* user */))?; if rt::truthy(&o99) { o99 } else { rt::k(K + 3 /*  */).clone() } }))?);
    }
l97 });
    return Ok(rt::add(&v_earlier, &V::list(vec![v_said.clone()]))?);
}
static SIG__the_lines_of_this_question: rt::Sig = rt::Sig { name: "_the_lines_of_this_question", params: &["said", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the newest thing said about moving is the move that brought them where they are.
///
/// "i just moved to bristol" is a statement about the town the person lives in now, and it was
/// still being read three turns later: after "whats a good way to meet people here" and "i dont
/// really drink", the line "ok what about classes or clubs" was answered with the paperwork for
/// living abroad, because "moved to" is a move and nothing checked the destination. A place
/// already in their own words as where they are is not a somewhere-else they are planning.
///
/// Only the newest line that talks about moving counts. "i just moved to bristol" and then
/// "we are planning to emigrate" is a person in Bristol who is still going, and the paperwork
/// answer is theirs; the home move is only the last word on the subject when nothing after it
/// says the move is still to come.
pub fn _the_move_was_to_their_own_town(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_places = V::Undef;
    let mut v_line = V::Undef;
    let mut v_move = V::Undef;
    let mut v_destination = V::Undef;
    let mut v_place = V::Undef;
    v_places = self::_the_home_town(&[v_memory.clone()])?;
    if !rt::truthy(&v_places) {
        return Ok(V::Bool(false));
    }
    'l101: for x100 in rt::iter(&rt::b(B::reversed, &[self::_the_lines_of_this_question(&[v_said.clone(), v_memory.clone()])?], &[])?)? {
        v_line = x100;
        v_move = rt::method(&rt::g(n::G_MOVING), "search", &[v_line.clone()], &[])?;
        if rt::truthy(&v_move) {
            v_destination = rt::slice(&v_line, &rt::method(&v_move, "end", &[], &[])?, &rt::add(&rt::method(&v_move, "end", &[], &[])?, &V::Int(30))?, &V::None)?;
            'l103: for x102 in rt::iter(&v_places)? {
                v_place = x102;
                if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 50 /* (?:^|[^a-z]) */), &rt::b(B::re_escape, &[v_place.clone()], &[])?)?, rt::k(K + 51 /* (?:[^a-z]|$) */))?, v_destination.clone()], &[])?) {
                    return Ok(V::Bool(true));
                }
            }
            return Ok(V::Bool(false));
        }
        if rt::truthy(&rt::method(&rt::g(n::G_GOING_AWAY), "search", &[v_line.clone()], &[])?) {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__the_move_was_to_their_own_town: rt::Sig = rt::Sig { name: "_the_move_was_to_their_own_town", params: &["said", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the line asks what to do or see in the place the thread is already about.
///
/// The place has to be somewhere real: named on this line ("what should we see in rome"), or
/// only pointed at ("what should i do there", "anything good to do while we are there") with a
/// trip in the last few lines, which is how a follow-up is asked. A line with an object of its
/// own ("what should i do about my knee", "what should i do with it") is not this reading,
/// neither is a day at home ("what should i do in the garden" is the garden's), and neither is
/// a visit to a ward or to see somebody.
pub fn _a_day_out(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_before = a[1].clone();
    if (!rt::truthy(&v_said) || !rt::truthy(&rt::method(&rt::g(n::G_WANTS_A_DAY_OUT), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_DAY_OUT_NOT), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_ASKS_WHAT_TO_DO), "search", &[v_said.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_A_THING_IN_HAND), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_PLACE), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_NOT_A_DAY_OUT_PLACE), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G_A_PLACE_THERE), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_BARE_DAY_OUT), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_A_TRIP_BEFORE), "search", &[v_before.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_NOT_A_DAY_OUT_PLACE), "search", &[v_before.clone()], &[])?))));
}
static SIG__a_day_out: rt::Sig = rt::Sig { name: "_a_day_out", params: &["said", "before"], positional: 2, vararg: false, kwarg: false };

pub fn _about_the_rules(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_before = a[2].clone();
    let mut v_memory = a[3].clone();
    let mut v_both = V::Undef;
    let mut v_strong = V::Undef;
    if !rt::truthy(&rt::method(&rt::g(n::G_WANTS_THE_RULES), "search", &[v_said.clone()], &[])?) {
        return Ok(V::None);
    }
    v_both = rt::add(&rt::add(&v_said, rt::k(K + 4 /*   */))?, &v_before)?;
    v_strong = rt::b(B::re_search, &[rt::k(K + 52).clone(), v_said.clone()], &[])?;
    if (rt::truthy(&rt::method(&rt::g(n::G_ABROAD), "search", &[v_both.clone()], &[])?) && (rt::truthy(&v_strong) || rt::truthy(&self::_a_named_country_in(&[v_both.clone()])?)) && !rt::truthy(&self::_the_move_was_to_their_own_town(&[v_said.clone(), v_memory.clone()])?) && !rt::truthy(&rt::method(&rt::g(n::G_NOT_THE_PAPERWORK), "search", &[v_said.clone()], &[])?)) {
        if ((rt::truthy(&v_strong) || !rt::truthy(&rt::method(&rt::g(n::G_A_THING_NOT_A_PLACE), "search", &[v_said.clone()], &[])?)) && !(rt::truthy(&rt::method(&rt::g(n::G_MOVING_HOUSE), "search", &[v_both.clone()], &[])?) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 53 /* \\b(?:abroad|overseas|country)\\b */).clone(), v_both.clone()], &[])?))) {
            return Ok(crate::compose::pick(&[rt::g(n::G_ABROAD_POOL), { let o105 = v_understood.clone(); if rt::truthy(&o105) { o105 } else { V::dict(rt::Dict::default()) } }, v_said.clone()])?);
        }
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_COUNCIL_WORD), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_PARKING_RULE), "search", &[v_said.clone()], &[])?)) {
        return Ok(crate::compose::pick(&[rt::g(n::G_COUNCIL_POOL), { let o107 = v_understood.clone(); if rt::truthy(&o107) { o107 } else { V::dict(rt::Dict::default()) } }, v_said.clone()])?);
    }
    return Ok(V::None);
}
static SIG__about_the_rules: rt::Sig = rt::Sig { name: "_about_the_rules", params: &["said", "understood", "before", "memory"], positional: 4, vararg: false, kwarg: false };

/// Where a form comes from, or where it goes back to, or None.
pub fn _a_form(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_understood = a[1].clone();
    if rt::truthy(&rt::method(&rt::g(n::G_NOT_A_FORM), "search", &[v_said.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_SEND_A_FORM), "search", &[v_said.clone()], &[])?) {
        return Ok(crate::compose::pick(&[rt::g(n::G_FORM_TO_POOL), { let o109 = v_understood.clone(); if rt::truthy(&o109) { o109 } else { V::dict(rt::Dict::default()) } }, v_said.clone()])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_GET_A_FORM), "search", &[v_said.clone()], &[])?) {
        return Ok(crate::compose::pick(&[rt::g(n::G_FORM_FROM_POOL), { let o111 = v_understood.clone(); if rt::truthy(&o111) { o111 } else { V::dict(rt::Dict::default()) } }, v_said.clone()])?);
    }
    return Ok(V::None);
}
static SIG__a_form: rt::Sig = rt::Sig { name: "_a_form", params: &["said", "understood"], positional: 2, vararg: false, kwarg: false };

/// The deciding factor for a choice between two things, or None.
///
/// "Which is better, water or oil based" names no subject the bot can look up, and a search is
/// a poor second to saying the one thing that is true of every choice of that shape: what it is
/// used for and how hard it is worked decides it. The question at the end is the way in.
pub fn _a_choice(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_understood = a[1].clone();
    if (!rt::truthy(&rt::method(&rt::g(n::G_WANTS_A_CHOICE), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NOT_A_CHOICE), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    return Ok(crate::compose::pick(&[rt::g(n::G_CHOICE_POOL), { let o113 = v_understood.clone(); if rt::truthy(&o113) { o113 } else { V::dict(rt::Dict::default()) } }, v_said.clone()])?);
}
static SIG__a_choice: rt::Sig = rt::Sig { name: "_a_choice", params: &["said", "understood"], positional: 2, vararg: false, kwarg: false };

/// What a shortlist has to come from, or None: the bot cannot draw one out of nothing.
pub fn _a_shortlist(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_understood = a[1].clone();
    if (!rt::truthy(&rt::method(&rt::g(n::G_WANTS_A_SHORTLIST), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NOT_A_SHORTLIST), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    return Ok(crate::compose::pick(&[rt::g(n::G_SHORTLIST_POOL), { let o115 = v_understood.clone(); if rt::truthy(&o115) { o115 } else { V::dict(rt::Dict::default()) } }, v_said.clone()])?);
}
static SIG__a_shortlist: rt::Sig = rt::Sig { name: "_a_shortlist", params: &["said", "understood"], positional: 2, vararg: false, kwarg: false };

/// The weather a line asks about, as a reply naming where it is read, or None.
///
/// The composer has its own weather line for the asks it recognises ("whats the weather like",
/// "is it going to rain on saturday"), and this reading only ever runs on a line the composer
/// left at the shrug: a sky word in an asking frame that it did not have words for, which is
/// every frost, ice, hail, sleet, fog, mist, gust, thunder, drizzle, muggy or freeze question.
/// A reading of a thing rather than the sky - the oven, the fridge, the car - stands down, so
/// "will it be hot in the oven" keeps the roast answer it has.
pub fn _about_the_sky(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_understood = a[1].clone();
    if !rt::truthy(&rt::method(&rt::g(n::G_A_SKY_ASK), "search", &[v_said.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_SETTING), "search", &[v_said.clone()], &[])?) {
        return Ok(V::None);
    }
    return Ok(crate::compose::pick(&[rt::g(n::G_WEATHER_POOL), { let o117 = v_understood.clone(); if rt::truthy(&o117) { o117 } else { V::dict(rt::Dict::default()) } }, v_said.clone()])?);
}
static SIG__about_the_sky: rt::Sig = rt::Sig { name: "_about_the_sky", params: &["said", "understood"], positional: 2, vararg: false, kwarg: false };

/// The checks the bot named earlier, handed back, or None.
///
/// The same reading `answer_for` makes, under a name `bot/modules/greeting.py` can call for the
/// one kind of line that does not always reach it as a hedge: "anything i should be careful of"
/// after the price of a second-hand pram is filed by the composer's neutral pool ("Got it. Is
/// there anything you'd like a hand with?"), which is a receipt rather than an answer, and the
/// receipt is what the reading replaces there.
pub fn the_checks_already_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_read = V::Undef;
    let mut v_candidate = V::Undef;
    v_said = self::_said(&[v_text.clone()])?;
    if !rt::truthy(&rt::strip(&v_said)?) {
        return Ok(V::None);
    }
    v_read = V::dict(rt::Dict::default());
    if rt::isa(&v_memory, &[B::dict]) {
        v_candidate = rt::get(&v_memory, rt::k(K + 54 /* understood */))?;
        if rt::isa(&v_candidate, &[B::dict]) {
            v_read = v_candidate.clone();
        }
    }
    return Ok(self::_about_a_check(&[v_said.clone(), v_read.clone(), v_memory.clone()])?);
}
static SIG_the_checks_already_named: rt::Sig = rt::Sig { name: "the_checks_already_named", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The honest limit and the place that knows, or None when the line is not one of these.
///
/// Only six kinds are read, and each one names a place the person can go to today or hands back
/// the checks the bot gave earlier. A line that fits none of them is left to the floor, which is
/// where it was before this module existed.
pub fn answer_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_read = V::Undef;
    let mut v_candidate = V::Undef;
    let mut v_service = V::Undef;
    let mut v_sky = V::Undef;
    let mut v_mode = V::Undef;
    let mut v_ends = V::Undef;
    let mut v_shop = V::Undef;
    let mut v_before = V::Undef;
    let mut v_time_of_day = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_checks = V::Undef;
    let mut v_rules = V::Undef;
    v_said = self::_said(&[v_text.clone()])?;
    if !rt::truthy(&rt::strip(&v_said)?) {
        return Ok(V::None);
    }
    v_read = V::dict(rt::Dict::default());
    if rt::isa(&v_memory, &[B::dict]) {
        v_candidate = rt::get(&v_memory, rt::k(K + 54 /* understood */))?;
        if rt::isa(&v_candidate, &[B::dict]) {
            v_read = v_candidate.clone();
        }
    }
    v_service = self::_about_a_service(&[v_said.clone(), v_read.clone()])?;
    if rt::truthy(&v_service) {
        return Ok(v_service.clone());
    }
    v_sky = self::_about_the_sky(&[v_said.clone(), v_read.clone()])?;
    if rt::truthy(&v_sky) {
        return Ok(v_sky.clone());
    }
    v_mode = self::_about_a_journey(&[v_said.clone()])?;
    if rt::eq_str(&v_mode, "route") {
        v_ends = self::_the_route_ends(&[v_said.clone()])?;
        if rt::truthy(&v_ends) {
            return Ok(rt::method(&rt::method(&crate::compose::pick(&[rt::g(n::G_ROUTE_ENDS_POOL), v_read.clone(), v_said.clone()])?, "replace", &[rt::k(K + 55 /* {start} */).clone(), rt::index(&v_ends, &V::Int(0))?], &[])?, "replace", &[rt::k(K + 56 /* {end} */).clone(), rt::index(&v_ends, &V::Int(1))?], &[])?);
        }
        return Ok(crate::compose::pick(&[rt::g(n::G_ROUTE_POOL), v_read.clone(), v_said.clone()])?);
    }
    if rt::truthy(&v_mode) {
        return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_JOURNEY_POOL), v_read.clone(), v_said.clone()])?, "replace", &[rt::k(K + 42 /* {mode} */).clone(), self::_the_mode_named(&[v_mode.clone()])?], &[])?);
    }
    v_shop = self::_about_a_shop(&[v_said.clone()])?;
    if rt::truthy(&v_shop) {
        return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_SHOP_POOL), v_read.clone(), v_said.clone()])?, "replace", &[rt::k(K + 57 /* {shop} */).clone(), v_shop.clone()], &[])?);
    }
    v_before = self::_the_line_before(&[v_memory.clone()])?;
    v_time_of_day = self::_a_time_of_day(&[v_said.clone()])?;
    if rt::truthy(&v_time_of_day) {
        return Ok(v_time_of_day.clone());
    }
    if rt::truthy(&self::_a_day_out(&[v_said.clone(), v_before.clone()])?) {
        return Ok(crate::compose::pick(&[rt::g(n::G_THINGS_TO_DO_POOL), v_read.clone(), v_said.clone()])?);
    }
    v_thing = self::_about_a_pick(&[v_said.clone(), v_before.clone()])?;
    if rt::truthy(&v_thing) {
        return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_PICK_POOL), v_read.clone(), v_said.clone()])?, "replace", &[rt::k(K + 44 /* {thing} */).clone(), v_thing.clone()], &[])?);
    }
    v_subject = self::_about_the_subject_named(&[v_said.clone(), v_read.clone(), v_before.clone()])?;
    if rt::truthy(&v_subject) {
        return Ok(v_subject.clone());
    }
    v_checks = self::_about_a_check(&[v_said.clone(), v_read.clone(), v_memory.clone()])?;
    if rt::truthy(&v_checks) {
        return Ok(v_checks.clone());
    }
    v_rules = self::_about_the_rules(&[v_said.clone(), v_read.clone(), v_before.clone(), v_memory.clone()])?;
    if rt::truthy(&v_rules) {
        return Ok(v_rules.clone());
    }
    return Ok({ let o121 = self::_a_choice(&[v_said.clone(), v_read.clone()])?; if rt::truthy(&o121) { o121 } else { { let o120 = self::_a_shortlist(&[v_said.clone(), v_read.clone()])?; if rt::truthy(&o120) { o120 } else { self::_a_form(&[v_said.clone(), v_read.clone()])? } } } });
}
static SIG_answer_for: rt::Sig = rt::Sig { name: "answer_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_COUNTRIES, rt::import_from(crate::memory::facts::ID, "COUNTRIES")?);
    rt::gset(n::G_HOME_NATIONS, rt::b(B::frozenset, &[rt::split(rt::k(K + 58 /* england scotland wales britain uk ireland northern ireland */))?], &[])?);
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_HOME_COUNTRIES, rt::b(B::frozenset, &[rt::k(K + 59).clone()], &[])?);
    rt::gset(n::G_NOT_HOME_COUNTRIES, rt::b(B::tuple, &[rt::b(B::sorted, &[rt::generator({ let mut l122: Vec<V> = Vec::new();
    for x123 in rt::iter(&rt::g_checked(n::G_COUNTRIES, "COUNTRIES")?)? {
    let v_name = x123;
    if !!rt::contains(&rt::g_checked(n::G_HOME_COUNTRIES, "HOME_COUNTRIES")?, &v_name)? { continue; }
    l122.push(v_name.clone());
    }
l122 })], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?);
    rt::gset(n::G_MOVE_HOME_NAMES, rt::b(B::frozenset, &[rt::k(K + 60).clone()], &[])?);
    rt::gset(n::G__A_NAMED_COUNTRY, V::None);
    rt::gset(n::G__a_named_country_in, rt::def(&SIG__a_named_country_in, vec![], self::_a_named_country_in));
    rt::gset(n::G_SERVICES, rt::k(K + 61).clone());
    rt::gset(n::G_NOT_AVAILABILITY, rt::pattern(rt::k(K + 62), &V::Int(2))?);
    rt::gset(n::G_TRAVEL, rt::k(K + 63).clone());
    rt::gset(n::G__A_COMPARISON, rt::k(K + 64).clone());
    rt::gset(n::G_GET_FROM_TO, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 65), &rt::g_checked(n::G__A_COMPARISON, "_A_COMPARISON")?)?, rt::k(K + 66))?, &rt::g_checked(n::G__A_COMPARISON, "_A_COMPARISON")?)?, rt::k(K + 67))?, &rt::g_checked(n::G__A_COMPARISON, "_A_COMPARISON")?)?, rt::k(K + 68 /* \\s+(?:way|route)\\s+from\\b[^?.]{0,30}\\bto\\b|\\b */))?, &rt::g_checked(n::G__A_COMPARISON, "_A_COMPARISON")?)?, rt::k(K + 69))?, &V::Int(2))?);
    rt::gset(n::G_WANTS_A_TIME, rt::pattern(rt::k(K + 70), &V::Int(2))?);
    rt::gset(n::G_NOT_A_DESTINATION, rt::pattern(rt::k(K + 71), &V::Int(2))?);
    rt::gset(n::G_NOT_A_JOURNEY, rt::pattern(rt::k(K + 72), &V::Int(2))?);
    rt::gset(n::G_PICKS, rt::k(K + 73).clone());
    rt::gset(n::G_SHOPS, rt::k(K + 74).clone());
    rt::gset(n::G_SHOP_ASK, rt::pattern(rt::k(K + 75), &V::Int(2))?);
    rt::gset(n::G_PICK_NOT, { let mut d124 = rt::Dict::default();
rt::dict_put(&mut d124, rt::k(K + 76 /* beach */).clone(), rt::pattern(rt::k(K + 77), &V::Int(2))?)?;
rt::dict_put(&mut d124, rt::k(K + 78 /* park */).clone(), rt::pattern(rt::k(K + 79), &V::Int(2))?)?;
rt::dict_put(&mut d124, rt::k(K + 80 /* walk */).clone(), rt::pattern(rt::k(K + 81), &V::Int(2))?)?;
rt::dict_put(&mut d124, rt::k(K + 82 /* market */).clone(), rt::pattern(rt::k(K + 83 /* \\b(?:the car|to buy|flog|sell)\\b */), &V::Int(2))?)?;
rt::dict_put(&mut d124, rt::k(K + 84 /* thing to do */).clone(), rt::pattern(rt::k(K + 85), &V::Int(2))?)?;
rt::dict_put(&mut d124, rt::k(K + 86 /* restaurant */).clone(), rt::pattern(rt::k(K + 87 /* \\b(?:wear|wearing|wore|dress|order|book a table|booking)\\b */), &V::Int(2))?)?;
rt::dict_put(&mut d124, rt::k(K + 88 /* chippy */).clone(), rt::pattern(rt::k(K + 89 /* \\b(?:order|nice from|to have|whats nice|what is nice)\\b */), &V::Int(2))?)?;
V::dict(d124) });
    rt::gset(n::G_A_TIME_NOT_A_PLACE, rt::k(K + 90).clone());
    rt::gset(n::G_A_NOT_A_PLACE, rt::add(&rt::add(rt::k(K + 91), &rt::g_checked(n::G_A_TIME_NOT_A_PLACE, "A_TIME_NOT_A_PLACE")?)?, rt::k(K + 2 /* )\\b */))?);
    rt::gset(n::G_A_PLACE, rt::pattern(&rt::add(&rt::add(rt::k(K + 92), &rt::g_checked(n::G_A_NOT_A_PLACE, "A_NOT_A_PLACE")?)?, rt::k(K + 93 /* )[a-z] */))?, &V::Int(2))?);
    rt::gset(n::G_WANTS_A_PICK, rt::pattern(rt::k(K + 94), &V::Int(2))?);
    rt::gset(n::G_A_MEAL_TIME, rt::pattern(rt::k(K + 95), &V::Int(2))?);
    rt::gset(n::G_A_PART_OF_DAY, rt::pattern(rt::k(K + 96), &V::Int(2))?);
    rt::gset(n::G_WANTS_A_PLAN, rt::pattern(rt::k(K + 97), &V::Int(2))?);
    rt::gset(n::G_AN_ON_ASK, rt::pattern(rt::k(K + 98), &V::Int(2))?);
    rt::gset(n::G_MEAL_TIME_POOL, rt::k(K + 99).clone());
    rt::gset(n::G_PART_OF_DAY_POOL, rt::k(K + 100).clone());
    rt::gset(n::G__a_time_of_day, rt::def(&SIG__a_time_of_day, vec![], self::_a_time_of_day));
    rt::gset(n::G_THINGS_TO_DO_POOL, rt::k(K + 101).clone());
    rt::gset(n::G_WANTS_A_THING_DONE, rt::pattern(rt::k(K + 102), &V::Int(2))?);
    rt::gset(n::G_ASKS_WHAT_TO_DO, rt::pattern(rt::k(K + 103), &V::Int(2))?);
    rt::gset(n::G_WANTS_A_DAY_OUT, rt::pattern(&rt::add(&rt::add(&rt::getattr(&rt::g_checked(n::G_WANTS_A_THING_DONE, "WANTS_A_THING_DONE")?, "pattern")?, rt::k(K + 1 /* | */))?, &rt::getattr(&rt::g_checked(n::G_ASKS_WHAT_TO_DO, "ASKS_WHAT_TO_DO")?, "pattern")?)?, &V::Int(2))?);
    rt::gset(n::G_DAY_OUT_NOT, rt::pattern(rt::k(K + 104), &V::Int(2))?);
    rt::gset(n::G_A_THING_IN_HAND, rt::pattern(rt::k(K + 105), &V::Int(2))?);
    rt::gset(n::G_A_PLACE_THERE, rt::pattern(rt::k(K + 106 /* \\b(?:there|here|nearby|round here|around here)\\b */), &V::Int(2))?);
    rt::gset(n::G_A_BARE_DAY_OUT, rt::pattern(rt::k(K + 107), &V::Int(2))?);
    rt::gset(n::G_A_TRIP_BEFORE, rt::pattern(rt::k(K + 108), &V::Int(2))?);
    rt::gset(n::G_NOT_A_DAY_OUT_PLACE, rt::pattern(rt::k(K + 109), &V::Int(2))?);
    rt::gset(n::G_A_TIME_AFTER, rt::k(K + 110).clone());
    rt::gset(n::G_ABROAD, rt::pattern(&rt::add(&rt::add(&rt::add(rt::k(K + 111), &rt::g_checked(n::G_A_TIME_AFTER, "A_TIME_AFTER")?)?, rt::k(K + 112 /* |\\bmov\\w*\\b(?!\\s*out\\b)[^?.]{0,25}\\b(?:to|in|abroad)\\b */))?, &rt::g_checked(n::G_A_TIME_AFTER, "A_TIME_AFTER")?)?, &V::Int(2))?);
    rt::gset(n::G_MOVING, rt::pattern(rt::k(K + 113), &V::Int(2))?);
    rt::gset(n::G_GOING_AWAY, rt::pattern(rt::k(K + 114), &V::Int(2))?);
    rt::gset(n::G_A_THING_NOT_A_PLACE, rt::pattern(rt::k(K + 115), &V::Int(2))?);
    rt::gset(n::G_NOT_THE_PAPERWORK, rt::pattern(rt::k(K + 116), &V::Int(2))?);
    rt::gset(n::G_MOVING_HOUSE, rt::pattern(rt::k(K + 117), &V::Int(2))?);
    rt::gset(n::G_COUNCIL_WORD, rt::pattern(rt::k(K + 118), &V::Int(2))?);
    rt::gset(n::G_PARKING_RULE, rt::pattern(rt::k(K + 119), &V::Int(2))?);
    rt::gset(n::G_WANTS_THE_RULES, rt::pattern(rt::k(K + 120), &V::Int(2))?);
    rt::gset(n::G_SERVICES_POOL, rt::k(K + 121).clone());
    rt::gset(n::G_JOURNEY_POOL, rt::k(K + 122).clone());
    rt::gset(n::G_ROUTE_ENDS_POOL, rt::k(K + 123).clone());
    rt::gset(n::G__THE_ENDS, rt::pattern(rt::k(K + 124 /* \\bto\\s+(?P<end>.+?)\\s+from\\s+(?P<start>.+?)\\s*[?.!,]*\\s*$ */), &V::Int(2))?);
    rt::gset(n::G__THE_ENDS_REVERSED, rt::pattern(rt::k(K + 125 /* \\bfrom\\s+(?P<start>.+?)\\s+to\\s+(?P<end>.+?)\\s*[?.!,]*\\s*$ */), &V::Int(2))?);
    rt::gset(n::G__NOT_THE_PLACE, rt::b(B::frozenset, &[rt::k(K + 126).clone()], &[])?);
    rt::gset(n::G__the_route_ends, rt::def(&SIG__the_route_ends, vec![], self::_the_route_ends));
    rt::gset(n::G__A_QUALIFIER_AFTER_THE_PLACE, rt::pattern(rt::k(K + 127), &V::Int(2))?);
    rt::gset(n::G__A_NAME_PART, rt::b(B::frozenset, &[rt::k(K + 128).clone()], &[])?);
    rt::gset(n::G__without_a_qualifier, rt::def(&SIG__without_a_qualifier, vec![], self::_without_a_qualifier));
    rt::gset(n::G__a_place_name, rt::def(&SIG__a_place_name, vec![], self::_a_place_name));
    rt::gset(n::G_ROUTE_POOL, rt::k(K + 129).clone());
    rt::gset(n::G_PICK_POOL, rt::k(K + 130).clone());
    rt::gset(n::G_SHOP_POOL, rt::k(K + 131).clone());
    rt::gset(n::G_ABROAD_POOL, rt::k(K + 132).clone());
    rt::gset(n::G_WEATHER_POOL, rt::k(K + 133).clone());
    rt::gset(n::G_A_SKY_ASK, rt::pattern(rt::k(K + 134), &V::Int(2))?);
    rt::gset(n::G_A_SETTING, rt::pattern(rt::k(K + 135), &V::Int(2))?);
    rt::gset(n::G_COUNCIL_POOL, rt::k(K + 136).clone());
    rt::gset(n::G_CHOICE_POOL, rt::k(K + 137).clone());
    rt::gset(n::G_SHORTLIST_POOL, rt::k(K + 138).clone());
    rt::gset(n::G_FORM_FROM_POOL, rt::k(K + 139).clone());
    rt::gset(n::G_FORM_TO_POOL, rt::k(K + 140).clone());
    rt::gset(n::G__said, rt::def(&SIG__said, vec![], self::_said));
    rt::gset(n::G__the_line_before, rt::def(&SIG__the_line_before, vec![], self::_the_line_before));
    rt::gset(n::G__the_answers_before, rt::def(&SIG__the_answers_before, vec![V::Undef, V::Int(4)], self::_the_answers_before));
    rt::gset(n::G__the_checks_in, rt::def(&SIG__the_checks_in, vec![], self::_the_checks_in));
    rt::gset(n::G__about_a_check, rt::def(&SIG__about_a_check, vec![], self::_about_a_check));
    rt::gset(n::G__named_service, rt::def(&SIG__named_service, vec![], self::_named_service));
    rt::gset(n::G__about_a_service, rt::def(&SIG__about_a_service, vec![], self::_about_a_service));
    rt::gset(n::G__about_a_shop, rt::def(&SIG__about_a_shop, vec![], self::_about_a_shop));
    rt::gset(n::G__the_mode_named, rt::def(&SIG__the_mode_named, vec![], self::_the_mode_named));
    rt::gset(n::G__about_a_journey, rt::def(&SIG__about_a_journey, vec![], self::_about_a_journey));
    rt::gset(n::G_ONLY_A_SUBJECT, rt::pattern(rt::k(K + 141), &V::Int(2))?);
    rt::gset(n::G_HAS_A_VERB, rt::pattern(rt::k(K + 142), &V::Int(2))?);
    rt::gset(n::G_A_QUESTION_OF_ITS_OWN, rt::pattern(rt::k(K + 143), &V::Int(2))?);
    rt::gset(n::G_A_FEW_WORDS, V::Int(5));
    rt::gset(n::G_POINTING_WORDS, rt::b(B::frozenset, &[rt::k(K + 144).clone()], &[])?);
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_SUBJECT_KINDS, V::tuple(vec![V::tuple(vec![rt::k(K + 40 /* council */).clone(), rt::pattern(rt::k(K + 145), &V::Int(2))?]), V::tuple(vec![rt::k(K + 146 /* map */).clone(), rt::pattern(rt::k(K + 147), &V::Int(2))?]), V::tuple(vec![rt::k(K + 41 /* journey */).clone(), rt::pattern(rt::k(K + 148), &V::Int(2))?])]));
    rt::gset(n::G__SUBJECT_LABEL, rt::k(K + 149).clone());
    rt::gset(n::G__SUBJECT_MODE, rt::k(K + 150).clone());
    rt::gset(n::G__a_country_not_home, rt::def(&SIG__a_country_not_home, vec![], self::_a_country_not_home));
    rt::gset(n::G__about_the_subject_named, rt::def(&SIG__about_the_subject_named, vec![V::Undef, V::Undef, rt::k(K + 3 /*  */).clone()], self::_about_the_subject_named));
    rt::gset(n::G__about_a_pick, rt::def(&SIG__about_a_pick, vec![V::Undef, rt::k(K + 3 /*  */).clone()], self::_about_a_pick));
    rt::gset(n::G__the_home_town, rt::def(&SIG__the_home_town, vec![], self::_the_home_town));
    rt::gset(n::G__the_lines_of_this_question, rt::def(&SIG__the_lines_of_this_question, vec![], self::_the_lines_of_this_question));
    rt::gset(n::G__the_move_was_to_their_own_town, rt::def(&SIG__the_move_was_to_their_own_town, vec![], self::_the_move_was_to_their_own_town));
    rt::gset(n::G__a_day_out, rt::def(&SIG__a_day_out, vec![V::Undef, rt::k(K + 3 /*  */).clone()], self::_a_day_out));
    rt::gset(n::G__about_the_rules, rt::def(&SIG__about_the_rules, vec![V::Undef, V::Undef, rt::k(K + 3 /*  */).clone(), V::None], self::_about_the_rules));
    rt::gset(n::G_WANTS_A_CHOICE, rt::pattern(rt::k(K + 151), &V::Int(2))?);
    rt::gset(n::G_NOT_A_CHOICE, rt::pattern(rt::k(K + 152), &V::Int(2))?);
    rt::gset(n::G_WANTS_A_SHORTLIST, rt::pattern(rt::k(K + 153), &V::Int(2))?);
    rt::gset(n::G_NOT_A_SHORTLIST, rt::pattern(rt::k(K + 154), &V::Int(2))?);
    rt::gset(n::G_GET_A_FORM, rt::pattern(rt::k(K + 155), &V::Int(2))?);
    rt::gset(n::G_SEND_A_FORM, rt::pattern(rt::k(K + 156), &V::Int(2))?);
    rt::gset(n::G_NOT_A_FORM, rt::pattern(rt::k(K + 157), &V::Int(2))?);
    rt::gset(n::G__a_form, rt::def(&SIG__a_form, vec![], self::_a_form));
    rt::gset(n::G__a_choice, rt::def(&SIG__a_choice, vec![], self::_a_choice));
    rt::gset(n::G__a_shortlist, rt::def(&SIG__a_shortlist, vec![], self::_a_shortlist));
    rt::gset(n::G__about_the_sky, rt::def(&SIG__about_the_sky, vec![], self::_about_the_sky));
    rt::gset(n::G_WANTS_A_CHECK, rt::pattern(rt::k(K + 158), &V::Int(2))?);
    rt::gset(n::G_CHECK_OF_SOMETHING_ELSE, rt::pattern(rt::k(K + 159), &V::Int(2))?);
    rt::gset(n::G_A_CHECK_SENTENCE, rt::pattern(rt::k(K + 160), &V::Int(2))?);
    rt::gset(n::G_NOT_A_CHECK_SENTENCE, rt::pattern(rt::k(K + 161), &V::Int(2))?);
    rt::gset(n::G_A_CONDITION, rt::pattern(rt::k(K + 162 /* \\b(?:fine )?if (?:the|it|there|they|you|your|its)\\b */), &V::Int(2))?);
    rt::gset(n::G_CHECKS_POOL, rt::k(K + 163).clone());
    rt::gset(n::G_the_checks_already_named, rt::def(&SIG_the_checks_already_named, vec![V::Undef, V::None], self::the_checks_already_named));
    rt::gset(n::G_answer_for, rt::def(&SIG_answer_for, vec![V::Undef, V::None], self::answer_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    init_1()?;
    Ok(())
}
