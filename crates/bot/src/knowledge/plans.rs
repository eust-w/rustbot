//! Generated from `bot/knowledge/plans.py` by tools/py2rs.py.
//!
//! Plans: the jobs with a date on them, and the order to do them in.
//!
//! The answers lane owns this domain. People don't ask about "project management", they ask
//! "where do I even start" about something with a deadline: a house move, a party, a wedding,
//! a kitchen, a baby, a holiday. The useful answer is always the same shape — what to settle
//! first, what to do how many weeks out, and the one thing that catches everyone out — so the
//! entries here are keyed by the event (moving house, a kids' party, a wedding, a renovation,
//! a new baby, a holiday, a clear-out, a dinner party, Christmas, a road trip) and the asking
//! part of the line (plan, start, organise, how much, what first).
//!
//! Nothing here repeats a domain's own facts: the cooking stays in cooking.py, the packing
//! list in travel.py, and the moving-day van in home.py. This domain only holds the order and
//! the timing, which is what nobody has when they ask.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 248;
const K: u32 = 42681;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 20400;
    pub const G_pick: u32 = 20401;
    pub const G_said_again: u32 = 20402;
    pub const G_amends_to: u32 = 20403;
    pub const G_line_of: u32 = 20404;
    pub const G_owns_the_deed: u32 = 20405;
    pub const G_ANNOUNCED_DISH: u32 = 20406;
    pub const G_RECIPES: u32 = 20407;
    pub const G_a_dish_is_already_the_plan: u32 = 20408;
    pub const G_A_HOURS_ASK: u32 = 20409;
    pub const G_A_WEATHER_ASK: u32 = 20410;
    pub const G_PEOPLE_FEMALE: u32 = 20411;
    pub const G_PEOPLE_MALE: u32 = 20412;
    pub const G_entry: u32 = 20413;
    pub const G_ANSWERS: u32 = 20414;
    pub const G_PLAN_ASK: u32 = 20415;
    pub const G__OWN_COUNT: u32 = 20416;
    pub const G__not_a_count_of_their_own: u32 = 20417;
    pub const G__A_DATE_ASK: u32 = 20418;
    pub const G__A_DO: u32 = 20419;
    pub const G__not_a_date_question: u32 = 20420;
    pub const G__WHAT_HAPPENED: u32 = 20421;
    pub const G__asks_for_ideas: u32 = 20422;
    pub const G__the_free_weekend_fits_and_is_asked: u32 = 20423;
    pub const G__ASKS_A_CLOCK: u32 = 20424;
    pub const G__PEOPLE: u32 = 20425;
    pub const G__A_PRESENT_FOR: u32 = 20426;
    pub const G__not_a_deed_of_their_own: u32 = 20427;
    pub const G__DECLUTTER_ASK: u32 = 20428;
    pub const G__DECLUTTER_ROOM: u32 = 20429;
    pub const G__DECLUTTER_STUFF: u32 = 20430;
    pub const G__BARE_RID: u32 = 20431;
    pub const G__JOB_NAMED: u32 = 20432;
    pub const G__TOO_MUCH: u32 = 20433;
    pub const G__declutter_fits: u32 = 20434;
    pub const G__WEDDING_PAPERS: u32 = 20435;
    pub const G__WEDDING_ASK: u32 = 20436;
    pub const G__WEDDING_COUNT: u32 = 20437;
    pub const G__WEDDING_WHEN: u32 = 20438;
    pub const G__WEDDING_GUESTS: u32 = 20439;
    pub const G__WEDDING_LEAD_TIME: u32 = 20440;
    pub const G__WEDDING_MONEY: u32 = 20441;
    pub const G_VAGUE_TOPICS: u32 = 20442;
    pub const G_TRY_ONCE_ASK: u32 = 20443;
    pub const G_TRY_ONCE: u32 = 20444;
    pub const G_TRY_ONCE_MORE: u32 = 20445;
    pub const G__try_once: u32 = 20446;
    pub const G__try_once_more: u32 = 20447;
    pub const G__wedding_plan: u32 = 20448;
    pub const G_FREE_TIME: u32 = 20449;
    pub const G_FREE_TIME_ASK: u32 = 20450;
    pub const G_DAY_PLAN: u32 = 20451;
    pub const G_DAY_OFF_PLAN: u32 = 20452;
    pub const G__THE_EVENING: u32 = 20453;
    pub const G_EVENING_PLAN: u32 = 20454;
    pub const G_WEEKEND_PLAN: u32 = 20455;
    pub const G_WEEK_OFF: u32 = 20456;
    pub const G_WEEK_PLAN: u32 = 20457;
    pub const G_SUMMER_WEEK: u32 = 20458;
    pub const G_WINTER_WEEK: u32 = 20459;
    pub const G_WEEK_PLAN_SKINT: u32 = 20460;
    pub const G_FREE_WEEKEND: u32 = 20461;
    pub const G_MEDICINE_NEEDS_A_REASON: u32 = 20462;
    pub const G__AN_IDEA_ASKED_FOR: u32 = 20463;
    pub const G__SWALLOWED_THING: u32 = 20464;
    pub const G__SWALLOWED: u32 = 20465;
    pub const G__BRING_IT: u32 = 20466;
    pub const G__OWN_ACTIVITY: u32 = 20467;
    pub const G__THE_WORLD: u32 = 20468;
    pub const G__ASKS_THE_WORLD: u32 = 20469;
    pub const G__asks_about_the_world: u32 = 20470;
    pub const G__said_words: u32 = 20471;
    pub const G__said_now: u32 = 20472;
    pub const G__A_MOVE_TO_PLAN: u32 = 20473;
    pub const G__A_MOVE_ELSEWHERE: u32 = 20474;
    pub const G__a_household_move: u32 = 20475;
    pub const G__HOME_IN_THE_LINE: u32 = 20476;
    pub const G__a_household_move_or_a_named_move: u32 = 20477;
    pub const G__TODAY_WORDS: u32 = 20478;
    pub const G__WEEKEND_WORDS: u32 = 20479;
    pub const G__a_free_weekend: u32 = 20480;
    pub const G__holds: u32 = 20481;
    pub const G__a_medicine_line: u32 = 20482;
    pub const G_FREE_TIME_TIME: u32 = 20483;
    pub const G_FREE_TIME_WORDS: u32 = 20484;
    pub const G_FREE_TIME_WHO: u32 = 20485;
    pub const G_HOLIDAY_PREFIX: u32 = 20486;
    pub const G_AT_HOME: u32 = 20487;
    pub const G_FREE_TIME_CUE: u32 = 20488;
    pub const G_A_DAY_CONDITION: u32 = 20489;
    pub const G__a_stretch_of_time_to_fill: u32 = 20490;
    pub const G__free_weekend_fits: u32 = 20491;
    pub const G__FOR_A_RAINY_DAY: u32 = 20492;
    pub const G__MONEY_WITH_IT: u32 = 20493;
    pub const G__a_rainy_day_is_money: u32 = 20494;
    pub const G_NO_MONEY: u32 = 20495;
    pub const G_MONEY_WORDS: u32 = 20496;
    pub const G__COLD: u32 = 20497;
    pub const G__COLD_WEATHER: u32 = 20498;
    pub const G__UNWELL: u32 = 20499;
    pub const G_NEWBORN_WEEK: u32 = 20500;
    pub const G__NOTE_ASK: u32 = 20501;
    pub const G__EVENT_AWAY: u32 = 20502;
    pub const G__WHERE_GO_PHRASES: u32 = 20503;
    pub const G__AMBIGUOUS_CITY_WORDS: u32 = 20504;
    pub const G__a_city_is_named: u32 = 20505;
    pub const G__TRIP_PHRASES: u32 = 20506;
    pub const G__WHEN_AWAY: u32 = 20507;
    pub const G__MONEY_ONLY: u32 = 20508;
    pub const G__GIFT_ASK: u32 = 20509;
    pub const G__EVENT_EVENING: u32 = 20510;
    pub const G__MEDIUM_NAMED: u32 = 20511;
    pub const G__MONTHS: u32 = 20512;
    pub const G__WORK_BLOCK: u32 = 20513;
    pub const G__TIME_WORDS: u32 = 20514;
    pub const G__NO_SUBJECT: u32 = 20515;
    pub const G__IDEA_FILLER: u32 = 20516;
    pub const G__IDEAS_FOR: u32 = 20517;
    pub const G__IDEAS_ASK: u32 = 20518;
    pub const G__IDEA_NONE: u32 = 20519;
    pub const G__ideas_about_a_thing: u32 = 20520;
    pub const G__A_THING_THE_PERSON_HAS: u32 = 20521;
    pub const G__ASKS_ABOUT_IT: u32 = 20522;
    pub const G__about_a_thing_the_person_has: u32 = 20523;
    pub const G__a_day_out_is_the_question: u32 = 20524;
    pub const G__ASKS: u32 = 20525;
    pub const G__SHORT_RUN: u32 = 20526;
    pub const G__PURPOSE_AFTER_RUN: u32 = 20527;
    pub const G__short_run: u32 = 20528;
    pub const G__REQUESTING_TIME: u32 = 20529;
    pub const G__FREE_BLOCK_WORDS: u32 = 20530;
    pub const G__ASK_WORDS: u32 = 20531;
    pub const G__JOB_WORDS: u32 = 20532;
    pub const G__COUNT_WORDS: u32 = 20533;
    pub const G__NOT_THE_THING: u32 = 20534;
    pub const G__BLOCK_QUALIFIERS: u32 = 20535;
    pub const G__AT_HOME: u32 = 20536;
    pub const G__AT_THE_PLACE_WORDS: u32 = 20537;
    pub const G__FOR_THE_PLACE_WORDS: u32 = 20538;
    pub const G__THE_OWNER: u32 = 20539;
    pub const G__the_place_the_block_is_at: u32 = 20540;
    pub const G__names_the_free_block: u32 = 20541;
    pub const G__covered_words: u32 = 20542;
    pub const G__MUSING: u32 = 20543;
    pub const G__names_a_thing_of_its_own: u32 = 20544;
    pub const G__said_as_the_thing_it_does_not_want: u32 = 20545;
    pub const G__free_time: u32 = 20546;
    pub const G__BABY_GEAR: u32 = 20547;
    pub const G__BABY_GEAR_FAULT: u32 = 20548;
    pub const G__BABY_GEAR_MEND: u32 = 20549;
    pub const G__gear_named: u32 = 20550;
    pub const G__has_word: u32 = 20551;
    pub const G__a_piece_of_baby_gear: u32 = 20552;
    pub const G__words_of: u32 = 20553;
    pub const G__dish_for_tonight: u32 = 20554;
    pub const G__ADULT_PARTY: u32 = 20555;
    pub const G__KIDS_PARTY: u32 = 20556;
    pub const G__CHILD_AT_PARTY: u32 = 20557;
    pub const G__AGE_AT_PARTY: u32 = 20558;
    pub const G__A_MILESTONE_PERSON: u32 = 20559;
    pub const G__A_CHILD_AT_A_MILESTONE: u32 = 20560;
    pub const G__A_MILESTONE_AGE: u32 = 20561;
    pub const G__A_MILESTONE_SOON: u32 = 20562;
    pub const G__A_PRESENT_ASKED: u32 = 20563;
    pub const G__MILESTONE_AGES: u32 = 20564;
    pub const G__MILESTONE_SAID: u32 = 20565;
    pub const G__a_milestone_said_as_an_age: u32 = 20566;
    pub const G__party_plan: u32 = 20567;
    pub const G__not_a_gift_ask: u32 = 20568;
    pub const G__not_a_gift_or_a_date: u32 = 20569;
    pub const G__KITCHEN_PLAN: u32 = 20570;
    pub const G__BATHROOM_PLAN: u32 = 20571;
    pub const G__UTILITY_PLAN: u32 = 20572;
    pub const G__A_PLANNED_ROOM: u32 = 20573;
    pub const G__a_room_plan: u32 = 20574;
    pub const G_ENTRIES: u32 = 20575;
}


/// False when the line counts what the person has rather than asking how many to invite.
///
/// Read on the line as typed, not on the words the memory of the chat lends it: "how many
/// children do we have" after a party question was read with the party's words added and reached
/// the party plan again.
pub fn _not_a_count_of_their_own(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_words = V::Undef;
    v_text = rt::get(&v_understood, rt::k(K + 0 /* text */))?;
    if (!rt::isa(&v_text, &[B::str]) || !rt::truthy(&v_text)) {
        v_words = { let o1 = rt::get(&v_understood, rt::k(K + 2 /* words */))?; if rt::truthy(&o1) { o1 } else { rt::k(K + 1).clone() } };
        v_text = rt::join(rt::k(K + 3 /*   */), { let mut l2: Vec<V> = Vec::new();
        for x3 in rt::iter(&v_words)? {
        let v_w = x3;
        if !rt::isa(&v_w, &[B::str]) { continue; }
        l2.push(v_w.clone());
        }
l2 })?;
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__OWN_COUNT), "search", &[rt::add(&rt::add(rt::k(K + 3 /*   */), &rt::lower(&v_text)?)?, rt::k(K + 3 /*   */))?], &[])?)));
}
static SIG__not_a_count_of_their_own: rt::Sig = rt::Sig { name: "_not_a_count_of_their_own", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the line asks for the date of a birthday rather than for a party.
///
/// Read on the line as typed, for the same reason _not_a_count_of_their_own is: the memory of a
/// party chat lends the row its own words back.
pub fn _not_a_date_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_words = V::Undef;
    let mut v_line = V::Undef;
    v_text = rt::get(&v_understood, rt::k(K + 0 /* text */))?;
    if (!rt::isa(&v_text, &[B::str]) || !rt::truthy(&v_text)) {
        v_words = { let o4 = rt::get(&v_understood, rt::k(K + 2 /* words */))?; if rt::truthy(&o4) { o4 } else { rt::k(K + 1).clone() } };
        v_text = rt::join(rt::k(K + 3 /*   */), { let mut l5: Vec<V> = Vec::new();
        for x6 in rt::iter(&v_words)? {
        let v_w = x6;
        if !rt::isa(&v_w, &[B::str]) { continue; }
        l5.push(v_w.clone());
        }
l5 })?;
    }
    v_line = rt::add(&rt::add(rt::k(K + 3 /*   */), &rt::lower(&v_text)?)?, rt::k(K + 3 /*   */))?;
    return Ok(V::Bool(!(rt::truthy(&rt::method(&rt::g(n::G__A_DATE_ASK), "search", &[v_line.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__A_DO), "search", &[v_line.clone()], &[])?))));
}
static SIG__not_a_date_question: rt::Sig = rt::Sig { name: "_not_a_date_question", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the line asks what happened rather than for something to do.
pub fn _asks_for_ideas(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_words = V::Undef;
    v_text = rt::get(&v_understood, rt::k(K + 0 /* text */))?;
    if (!rt::isa(&v_text, &[B::str]) || !rt::truthy(&v_text)) {
        v_words = { let o7 = rt::get(&v_understood, rt::k(K + 2 /* words */))?; if rt::truthy(&o7) { o7 } else { rt::k(K + 1).clone() } };
        v_text = rt::join(rt::k(K + 3 /*   */), { let mut l8: Vec<V> = Vec::new();
        for x9 in rt::iter(&v_words)? {
        let v_w = x9;
        if !rt::isa(&v_w, &[B::str]) { continue; }
        l8.push(v_w.clone());
        }
l8 })?;
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__WHAT_HAPPENED), "search", &[rt::add(&rt::add(rt::k(K + 3 /*   */), &rt::lower(&v_text)?)?, rt::k(K + 3 /*   */))?], &[])?)));
}
static SIG__asks_for_ideas: rt::Sig = rt::Sig { name: "_asks_for_ideas", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _the_free_weekend_fits_and_is_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok({ let o10 = self::_free_weekend_fits(&[v_understood.clone()])?; if !rt::truthy(&o10) { o10 } else { self::_asks_for_ideas(&[v_understood.clone()])? } });
}
static SIG__the_free_weekend_fits_and_is_asked: rt::Sig = rt::Sig { name: "_the_free_weekend_fits_and_is_asked", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the line reports something the person did to somebody: that is a repair.
///
/// "i forgot my mums birthday, what do i do" asks how to put it right, and the party plan -
/// guest count, buffet budget, invitations three weeks out - is a plan for a day that has gone.
/// "i didnt get my mum anything for her birthday" is the same turn, and it was reading as a
/// birthday still to plan as well (bot/compose/repair.py). An ask to put it right names no deed
/// of its own ("how do i make it up to my mum"), and in a chat that has just said the birthday
/// was missed it is the same turn again: the plan for the party took it.
pub fn _not_a_deed_of_their_own(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    return Ok(V::Bool(!(rt::truthy(&crate::compose::repair::owns_the_deed(&[v_reading.clone()])?) || rt::truthy(&crate::compose::repair::amends_to(&[crate::compose::repair::line_of(&[v_reading.clone()])?])?))));
}
static SIG__not_a_deed_of_their_own: rt::Sig = rt::Sig { name: "_not_a_deed_of_their_own", params: &["reading"], positional: 1, vararg: false, kwarg: false };

/// True when the line names a room or a pile to clear, or asks the job with nothing named.
///
/// The row keys the plainest ways of saying a clear-out, and most of them ("rid of", "mess",
/// "stuff", "too much") are also how a wart, a limescale stain or an exclamation is said.
pub fn _declutter_fits(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_clean = V::Undef;
    let mut v_names_room = V::Undef;
    let mut v_names_pile = V::Undef;
    v_text = { let o12 = rt::get(&v_understood, rt::k(K + 5 /* clean */))?; if rt::truthy(&o12) { o12 } else { { let o11 = rt::get(&v_understood, rt::k(K + 0 /* text */))?; if rt::truthy(&o11) { o11 } else { rt::k(K + 4 /*  */).clone() } } } };
    if !rt::isa(&v_text, &[B::str]) {
        v_text = rt::join(rt::k(K + 3 /*   */), { let mut l13: Vec<V> = Vec::new();
        for x14 in rt::iter(&{ let o15 = rt::get(&v_understood, rt::k(K + 2 /* words */))?; if rt::truthy(&o15) { o15 } else { rt::k(K + 1).clone() } })? {
        let v_w = x14;
        if !rt::isa(&v_w, &[B::str]) { continue; }
        l13.push(v_w.clone());
        }
l13 })?;
    }
    v_clean = rt::add(&rt::add(rt::k(K + 3 /*   */), &rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&v_text)?], &[])?)?, rt::k(K + 3 /*   */))?;
    if rt::truthy(&rt::method(&rt::g(n::G__BARE_RID), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if { let mut r16 = false;
    'g16: for x17 in rt::iter(&rt::g(n::G__JOB_NAMED))? {
    let v_job = x17;
    if rt::contains(&v_clean, &rt::add(&rt::add(rt::k(K + 3 /*   */), &v_job)?, rt::k(K + 3 /*   */))?)? { r16 = true; break 'g16; }
    }
r16 } {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__TOO_MUCH), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    v_names_room = V::Bool({ let mut r18 = false;
    'g18: for x19 in rt::iter(&rt::g(n::G__DECLUTTER_ROOM))? {
    let v_room = x19;
    if rt::contains(&v_clean, &rt::add(&rt::add(rt::k(K + 3 /*   */), &v_room)?, rt::k(K + 3 /*   */))?)? { r18 = true; break 'g18; }
    }
r18 });
    v_names_pile = V::Bool({ let mut r20 = false;
    'g20: for x21 in rt::iter(&rt::g(n::G__DECLUTTER_STUFF))? {
    let v_pile = x21;
    if rt::contains(&v_clean, &rt::add(&rt::add(rt::k(K + 3 /*   */), &v_pile)?, rt::k(K + 3 /*   */))?)? { r20 = true; break 'g20; }
    }
r20 });
    return Ok(V::Bool((rt::truthy(&v_names_room) || rt::truthy(&v_names_pile))));
}
static SIG__declutter_fits: rt::Sig = rt::Sig { name: "_declutter_fits", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// One thing worth trying once, or None when the line is about a subject of its own.
///
/// The pool holds no facts about anything in particular, so it can only answer a line that
/// asks for a suggestion and nothing more. A line that names a subject - "something new to try
/// with chicken", "something new to try at the gym" - is a question about that subject, and
/// the module that knows about it should take the turn rather than this pool.
pub fn _try_once(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    if rt::truthy(&rt::get(&{ let o23 = v_understood.clone(); if rt::truthy(&o23) { o23 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* subject */))?) {
        return Ok(V::None);
    }
    if !rt::contains(&rt::g(n::G_VAGUE_TOPICS), &rt::get(&{ let o25 = v_understood.clone(); if rt::truthy(&o25) { o25 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* topic */))?)? {
        return Ok(V::None);
    }
    return Ok(crate::compose::pick(&[rt::g(n::G_TRY_ONCE), v_memory.clone(), self::_words_of(&[v_understood.clone()])?])?);
}
static SIG__try_once: rt::Sig = rt::Sig { name: "_try_once", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Another thing to try, when the last reply was one - None for every other line.
///
/// "Give me another one" is the commonest thing said to this pool, and it names nothing at
/// all: the only way to read it is from what the bot just said. So the row takes the turn only
/// when the last reply was one of these, and the rest of the time it steps back and lets the
/// line be whatever else it was about.
pub fn _try_once_more(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    v_turns = { let o26 = rt::get(&v_memory, rt::k(K + 8 /* turns */))?; if rt::truthy(&o26) { o26 } else { V::list(vec![]) } };
    v_last = if (rt::truthy(&v_turns) && rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict])) { rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 9 /* bot */))? } else { rt::k(K + 4 /*  */).clone() };
    if !rt::contains(&V::set({ let mut t27 = rt::Set::default();
    for x28 in rt::iter(&rt::g(n::G_TRY_ONCE))? {
    let v_one = x28;
    let y27 = crate::compose::said_again(&[v_one.clone()])?;
    rt::set_put(&mut t27, y27)?;
    }
t27 }), &crate::compose::said_again(&[v_last.clone()])?)? {
        return Ok(V::None);
    }
    if rt::truthy(&rt::get(&{ let o30 = v_understood.clone(); if rt::truthy(&o30) { o30 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* subject */))?) {
        return Ok(V::None);
    }
    return Ok(crate::compose::pick(&[rt::g(n::G_TRY_ONCE), v_memory.clone(), self::_words_of(&[v_understood.clone()])?])?);
}
static SIG__try_once_more: rt::Sig = rt::Sig { name: "_try_once_more", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _wedding_plan(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    v_line = rt::add(&rt::add(rt::k(K + 3 /*   */), &rt::lower(&rt::str(&{ let o32 = rt::get(&v_understood, rt::k(K + 5 /* clean */))?; if rt::truthy(&o32) { o32 } else { { let o31 = rt::get(&v_understood, rt::k(K + 0 /* text */))?; if rt::truthy(&o31) { o31 } else { rt::k(K + 4 /*  */).clone() } } } }))?)?, rt::k(K + 3 /*   */))?;
    if { let mut r33 = false;
    'g33: for x34 in rt::iter(&rt::g(n::G__WEDDING_WHEN))? {
    let v_word = x34;
    if rt::contains(&v_line, &v_word)? { r33 = true; break 'g33; }
    }
r33 } {
        return Ok(rt::g(n::G__WEDDING_LEAD_TIME));
    }
    if ({ let mut r35 = false;
    'g35: for x36 in rt::iter(&rt::g(n::G__WEDDING_PAPERS))? {
    let v_word = x36;
    if rt::contains(&v_line, &v_word)? { r35 = true; break 'g35; }
    }
r35 } && !{ let mut r37 = false;
    'g37: for x38 in rt::iter(&rt::g(n::G__WEDDING_MONEY))? {
    let v_word = x38;
    if rt::contains(&v_line, &v_word)? { r37 = true; break 'g37; }
    }
r37 }) {
        return Ok(rt::k(K + 10).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__WEDDING_COUNT), "search", &[v_line.clone()], &[])?) {
        return Ok(rt::g(n::G__WEDDING_GUESTS));
    }
    return Ok(rt::k(K + 11).clone());
}
static SIG__wedding_plan: rt::Sig = rt::Sig { name: "_wedding_plan", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line is asking what is going on in the world rather than filling a day.
pub fn _asks_about_the_world(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    return Ok(V::Bool((rt::truthy(&self::_holds(&[v_said.clone(), rt::g(n::G__THE_WORLD)])?) && rt::truthy(&rt::method(&rt::g(n::G__ASKS_THE_WORLD), "search", &[v_said.clone()], &[])?))));
}
static SIG__asks_about_the_world: rt::Sig = rt::Sig { name: "_asks_about_the_world", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The line as one lowered string, from the clean text as well as the words.
pub fn _said_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_parts = V::Undef;
    v_parts = V::list(vec![rt::get(&{ let o40 = v_understood.clone(); if rt::truthy(&o40) { o40 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?, rt::get(&{ let o42 = v_understood.clone(); if rt::truthy(&o42) { o42 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 0 /* text */))?]);
    let _ = rt::method(&v_parts, "extend", &[{ let o43 = rt::get(&{ let o45 = v_understood.clone(); if rt::truthy(&o45) { o45 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* words */))?; if rt::truthy(&o43) { o43 } else { rt::k(K + 1).clone() } }], &[])?;
    return Ok(rt::lower(&rt::join(rt::k(K + 3 /*   */), { let mut l46: Vec<V> = Vec::new();
    for x47 in rt::iter(&v_parts)? {
    let v_part = x47;
    if !rt::truthy(&v_part) { continue; }
    l46.push(rt::str(&v_part));
    }
l46 })?)?);
}
static SIG__said_words: rt::Sig = rt::Sig { name: "_said_words", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// This line alone, without the turn before that a short follow-up arrives with.
///
/// `clean` and `text` carry the turn before when the line leans on it, so a chat about
/// "taking my mum to york" put "taking" in the context of the next line, and "what should we
/// see" was asked what the tablets were for. `clauses` is where the two are kept apart: the
/// last one is this line, and one clause means the line stood on its own.
pub fn _said_now(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_clauses = V::Undef;
    v_clauses = V::list({ let mut l48: Vec<V> = Vec::new();
    for x49 in rt::iter(&{ let o50 = rt::get(&{ let o52 = v_understood.clone(); if rt::truthy(&o52) { o52 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 12 /* clauses */))?; if rt::truthy(&o50) { o50 } else { V::list(vec![]) } })? {
    let v_clause = x49;
    if !rt::truthy(&v_clause) { continue; }
    l48.push(v_clause.clone());
    }
l48 });
    if rt::truthy(&v_clauses) {
        return Ok(rt::lower(&rt::join(rt::k(K + 3 /*   */), { let mut l53: Vec<V> = Vec::new();
        for x54 in rt::iter(&rt::index(&v_clauses, &V::Int(-1))?)? {
        let v_word = x54;
        l53.push(rt::str(&v_word));
        }
l53 })?)?);
    }
    return Ok(self::_said_words(&[v_understood.clone()])?);
}
static SIG__said_now: rt::Sig = rt::Sig { name: "_said_now", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks for the plan of a move of house, spelled without the word house.
pub fn _a_household_move(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = self::_said_words(&[v_understood.clone()])?;
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__A_MOVE_TO_PLAN), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__A_MOVE_ELSEWHERE), "search", &[v_said.clone()], &[])?))));
}
static SIG__a_household_move: rt::Sig = rt::Sig { name: "_a_household_move", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line names the home it is leaving, or asks for a move's plan without one.
///
/// The row's own key is written with the house in it ("moving house", "how do i move flat"),
/// so a line that says one of those keeps its answer. The guard only decides the newer guess -
/// "plan a move" with no house in it - which would otherwise take a move abroad or a move at
/// work.
pub fn _a_household_move_or_a_named_move(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    if rt::truthy(&rt::method(&rt::g(n::G__HOME_IN_THE_LINE), "search", &[self::_said_words(&[v_understood.clone()])?], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(self::_a_household_move(&[v_understood.clone()])?);
}
static SIG__a_household_move_or_a_named_move: rt::Sig = rt::Sig { name: "_a_household_move_or_a_named_move", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The free-weekend plan, or None when the line is asking about something you swallow.
///
/// "can i take anything tonight" and "can i take anything for it tonight" got the plan for a
/// weekend ("Pick two things and put them in the diary by Friday"): "tonight" is in this row's
/// key and "anything" is the rest of it, and neither says what the person is asking about. A
/// line that names a medicine, or asks whether to take one, is never a thing to do on a
/// Saturday. When it leans on the turn before ("what can i take for it", after a toothache) the
/// row stands down and the health rows answer it from the line it leans on; when it names
/// nothing at all, the honest answer is to ask what it is for.
pub fn _a_free_weekend(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = self::_said_words(&[v_understood.clone()])?;
    if rt::truthy(&self::_a_medicine_line(&[v_said.clone()])?) {
        return Ok(rt::g(n::G_MEDICINE_NEEDS_A_REASON));
    }
    if (rt::truthy(&self::_holds(&[v_said.clone(), rt::g(n::G__TODAY_WORDS)])?) && !rt::truthy(&self::_holds(&[v_said.clone(), rt::g(n::G__WEEKEND_WORDS)])?)) {
        if rt::truthy(&self::_holds(&[v_said.clone(), rt::k(K + 13).clone()])?) {
            return Ok(rt::g(n::G_EVENING_PLAN));
        }
        return Ok(rt::g(n::G_DAY_OFF_PLAN));
    }
    return Ok(rt::g(n::G_FREE_WEEKEND));
}
static SIG__a_free_weekend: rt::Sig = rt::Sig { name: "_a_free_weekend", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when one of `words` stands in `said` as a whole word or phrase.
pub fn _holds(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_words = a[1].clone();
    return Ok(V::Bool({ let mut r55 = false;
    'g55: for x56 in rt::iter(&v_words)? {
    let v_word = x56;
    if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 14 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 14 /* \\b */))?, v_said.clone()], &[])?) { r55 = true; break 'g55; }
    }
r55 }));
}
static SIG__holds: rt::Sig = rt::Sig { name: "_holds", params: &["said", "words"], positional: 2, vararg: false, kwarg: false };

/// True when the line is about something you swallow, not about a free day.
///
/// The verb on its own is too little: "give" and "take" are how people ask for a suggestion
/// ("give me some ideas for a rainy weekend", "take a look at my weekend"), and the medicine
/// branch answered the first of those with a question about a tablet. A swallowed thing named
/// by name keeps any line a medicine line; the verb only counts when the line is not asking
/// for ideas.
pub fn _a_medicine_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    if !rt::truthy(&self::_holds(&[v_said.clone(), rt::g(n::G__SWALLOWED)])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__AN_IDEA_ASKED_FOR), "search", &[v_said.clone()], &[])?) && !rt::truthy(&self::_holds(&[v_said.clone(), rt::g(n::G__SWALLOWED_THING)])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__a_medicine_line: rt::Sig = rt::Sig { name: "_a_medicine_line", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// Whether the line asks what to do with time it has, rather than about a thing it names.
///
/// The reading already says what the line is about: `subject` names the one thing it is about
/// and `entities` names the rest. A subject made only of time, money and company words is the
/// free day itself ("something to do on saturday without spending much" reads as `spending`,
/// "i have a week off in summer any ideas" as `summer`), and anything else is the subject the
/// line is asking about instead.
pub fn _a_stretch_of_time_to_fill(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_named = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_found = V::Undef;
    let mut v_line_said = V::Undef;
    let mut v_words_named = V::Undef;
    let mut v_covered = V::Undef;
    let mut v_here_now = V::Undef;
    let mut v_word = V::Undef;
    let mut v_line = V::Undef;
    let mut v_topic = V::Undef;
    v_named = V::list(vec![]);
    v_subject = rt::get(&v_understood, rt::k(K + 6 /* subject */))?;
    if rt::truthy(&v_subject) {
        let _ = rt::method(&v_named, "append", &[rt::lower(&rt::str(&v_subject))?], &[])?;
    }
    'l59: for x57 in rt::iter(&{ let o58 = rt::get(&v_understood, rt::k(K + 15 /* entities */))?; if rt::truthy(&o58) { o58 } else { rt::k(K + 1).clone() } })? {
        v_found = x57;
        if (rt::isa(&v_found, &[B::dict]) && rt::truthy(&rt::get(&v_found, rt::k(K + 0 /* text */))?)) {
            let _ = rt::method(&v_named, "append", &[rt::lower(&rt::str(&rt::index(&v_found, rt::k(K + 0 /* text */))?))?], &[])?;
        }
    }
    v_line_said = rt::lower(&rt::str(&{ let o60 = rt::get(&v_understood, rt::k(K + 5 /* clean */))?; if rt::truthy(&o60) { o60 } else { rt::k(K + 4 /*  */).clone() } }))?;
    if (rt::truthy(&rt::method(&rt::g(n::G_FREE_TIME_CUE), "search", &[v_line_said.clone()], &[])?) && { let mut r61 = true;
    'g61: for x62 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 16 /* [a-z']+ */).clone(), rt::lower(&rt::method(rt::k(K + 3 /*   */), "join", &[v_named.clone()], &[])?)?], &[])?)? {
    let v_word = x62;
    if !(rt::contains(&rt::g(n::G_FREE_TIME_WORDS), &v_word)? || rt::contains(&rt::g(n::G_FREE_TIME_WHO), &v_word)? || rt::contains(&rt::g(n::G_A_DAY_CONDITION), &v_word)? || rt::contains(&rt::g(n::G_FREE_TIME_TIME), &v_word)?) { r61 = false; break 'g61; }
    }
r61 }) {
        return Ok(V::Bool(true));
    }
    v_words_named = rt::b(B::re_findall, &[rt::k(K + 16 /* [a-z']+ */).clone(), rt::method(&rt::g(n::G_AT_HOME), "sub", &[rt::k(K + 3 /*   */).clone(), rt::lower(&rt::method(rt::k(K + 3 /*   */), "join", &[v_named.clone()], &[])?)?], &[])?], &[])?;
    if { let mut r63 = false;
    'g63: for x64 in rt::iter(&v_words_named)? {
    let v_word = x64;
    if rt::contains(&rt::g(n::G_FREE_TIME_TIME), &v_word)? { r63 = true; break 'g63; }
    }
r63 } {
        v_words_named = V::list({ let mut l65: Vec<V> = Vec::new();
        for x66 in rt::iter(&v_words_named)? {
        let v_word = x66;
        if !!rt::contains(&rt::g(n::G_HOLIDAY_PREFIX), &v_word)? { continue; }
        l65.push(v_word.clone());
        }
l65 });
    }
    v_covered = self::_covered_words(&[v_line_said.clone(), rt::g(n::G_FREE_TIME)])?;
    v_here_now = self::_the_place_the_block_is_at(&[v_line_said.clone(), V::Bool((rt::truthy(&v_covered) || rt::meets(&rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 16 /* [a-z']+ */).clone(), v_line_said.clone()], &[])?], &[])?, &rt::g(n::G_FREE_TIME_TIME))?))])?;
    'l68: for x67 in rt::iter(&v_words_named)? {
        v_word = x67;
        if (rt::contains(&rt::g(n::G_FREE_TIME_WORDS), &v_word)? || rt::contains(&rt::g(n::G_FREE_TIME_WHO), &v_word)?) {
            continue 'l68;
        }
        if (rt::contains(&v_covered, &v_word)? || rt::contains(&v_here_now, &v_word)?) {
            continue 'l68;
        }
        return Ok(V::Bool(false));
    }
    v_line = v_line_said.clone();
    if rt::meets(&rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 16 /* [a-z']+ */).clone(), v_line.clone()], &[])?], &[])?, &rt::g(n::G_FREE_TIME_TIME))? {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_AT_HOME), "search", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&v_covered) {
        return Ok(V::Bool(true));
    }
    v_topic = rt::method(&v_understood, "get", &[rt::k(K + 17 /* topic_own */).clone(), rt::get(&v_understood, rt::k(K + 7 /* topic */))?], &[])?;
    return Ok(V::Bool((!rt::truthy(&v_topic) || rt::eq_str(&v_topic, "small-talk"))));
}
static SIG__a_stretch_of_time_to_fill: rt::Sig = rt::Sig { name: "_a_stretch_of_time_to_fill", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the line is not a question about the weekend at all.
///
/// Three lines reached this row only because "tonight" is in its key: an ask for a medicine
/// that names no medicine ("can i take anything for it tonight", after a toothache), an ask
/// for something to take to a place ("anything i can take to a picnic this weekend"), and a
/// plan ask the turn after an illness ("i have a cold" then "anything i can do tonight"). The
/// row stands down on all three, so the row that knows the subject answers instead. A line
/// that names its own day or its own thing to do keeps the plan.
pub fn _free_weekend_fits(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_leans = V::Undef;
    let mut v_follows = V::Undef;
    if rt::truthy(&self::_about_a_thing_the_person_has(&[v_understood.clone()])?) {
        return Ok(V::Bool(false));
    }
    v_said = self::_said_words(&[v_understood.clone()])?;
    if rt::truthy(&rt::method(&rt::g(n::G__ASKS_A_CLOCK), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_asks_about_the_world(&[v_said.clone()])?) {
        return Ok(V::Bool(false));
    }
    v_leans = rt::get(&v_understood, rt::k(K + 19 /* leans_on */))?;
    v_follows = V::Bool((rt::isa(&v_leans, &[B::dict]) && rt::truthy(&rt::get(&v_leans, rt::k(K + 6 /* subject */))?)));
    if (rt::truthy(&self::_holds(&[v_said.clone(), rt::g(n::G__BRING_IT)])?) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 20).clone(), v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&self::_holds(&[v_said.clone(), rt::g(n::G__SWALLOWED)])?) && !rt::truthy(&self::_holds(&[self::_said_now(&[v_understood.clone()])?, rt::g(n::G__SWALLOWED)])?)) {
        return Ok(self::_holds(&[self::_said_now(&[v_understood.clone()])?, rt::g(n::G__OWN_ACTIVITY)])?);
    }
    if !rt::truthy(&self::_a_medicine_line(&[v_said.clone()])?) {
        if (rt::truthy(&v_follows) && rt::eq_str(&rt::get(&v_leans, rt::k(K + 7 /* topic */))?, "health") && !rt::truthy(&self::_holds(&[v_said.clone(), rt::g(n::G__OWN_ACTIVITY)])?)) {
            return Ok(V::Bool(false));
        }
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::truthy(&v_follows)));
}
static SIG__free_weekend_fits: rt::Sig = rt::Sig { name: "_free_weekend_fits", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when "for a rainy day" is the weather rather than the savings idiom.
pub fn _a_rainy_day_is_money(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let mut v_said = V::Undef;
    v_said = self::_said_words(&[v_reading.clone()])?;
    if !rt::truthy(&rt::method(&rt::g(n::G__FOR_A_RAINY_DAY), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__MONEY_WITH_IT), "search", &[v_said.clone()], &[])?)));
}
static SIG__a_rainy_day_is_money: rt::Sig = rt::Sig { name: "_a_rainy_day_is_money", params: &["reading"], positional: 1, vararg: false, kwarg: false };

/// True when the line names a city a guide answers for.
pub fn _a_city_is_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_city = V::Undef;
    let _ = rt::import_from(crate::knowledge::travel::ID, "CITIES")?;
    'l70: for x69 in rt::iter(&rt::g(crate::knowledge::travel::n::G_CITIES))? {
        v_city = x69;
        if rt::contains(&rt::g(n::G__AMBIGUOUS_CITY_WORDS), &v_city)? {
            continue 'l70;
        }
        if rt::truthy(&rt::b(B::re_search, &[rt::rem(rt::k(K + 22 /* (?<![a-z])%s(?![a-z]) */), &rt::b(B::re_escape, &[v_city.clone()], &[])?)?, rt::add(&rt::add(rt::k(K + 3 /*   */), &v_line)?, rt::k(K + 3 /*   */))?], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_city_is_named: rt::Sig = rt::Sig { name: "_a_city_is_named", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks for ideas about a named thing rather than about a free block.
///
/// "any ideas for a film tonight" and "cheap christmas present ideas" are the film row's and
/// the present row's question; "any ideas for the weekend" and "any ideas for tonight" are
/// this domain's. Read from the clean line, because it is the words as typed that say what the
/// ideas are for, and the reading drops the preposition the subject hangs on.
pub fn _ideas_about_a_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_clean = V::Undef;
    let mut v_found = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_words = V::Undef;
    let mut v_covered = V::Undef;
    let mut v_here = V::Undef;
    v_clean = rt::lower(&rt::str(&{ let o71 = rt::get(&{ let o73 = v_understood.clone(); if rt::truthy(&o73) { o73 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o71) { o71 } else { rt::k(K + 4 /*  */).clone() } }))?;
    if !rt::truthy(&v_clean) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__IDEA_NONE), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__IDEAS_ASK), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    v_found = rt::method(&rt::g(n::G__IDEAS_FOR), "search", &[v_clean.clone()], &[])?;
    if rt::truthy(&v_found) {
        v_rest = rt::method(&v_found, "group", &[V::Int(1)], &[])?;
        v_words = V::list({ let mut l74: Vec<V> = Vec::new();
        for x75 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 16 /* [a-z']+ */).clone(), v_rest.clone()], &[])?)? {
        let v_word = x75;
        if !!rt::contains(&rt::g(n::G__IDEA_FILLER), &v_word)? { continue; }
        l74.push(v_word.clone());
        }
l74 });
        if { let mut r76 = false;
        'g76: for x77 in rt::iter(&v_words)? {
        let v_word = x77;
        if rt::contains(rt::k(K + 23), &v_word)? { r76 = true; break 'g76; }
        }
r76 } {
            return Ok(V::Bool(true));
        }
        if !rt::truthy(&v_words) {
            return Ok(V::Bool(false));
        }
        v_covered = self::_covered_words(&[v_rest.clone(), rt::add(&rt::g(n::G_FREE_TIME), &rt::g(n::G_WEEK_OFF))?])?;
        v_here = self::_the_place_the_block_is_at(&[v_clean.clone(), V::Bool(true)])?;
        v_words = V::list({ let mut l78: Vec<V> = Vec::new();
        for x79 in rt::iter(&v_words)? {
        let v_word = x79;
        if !(!rt::contains(&v_covered, &v_word)? && !rt::contains(&v_here, &v_word)?) { continue; }
        l78.push(v_word.clone());
        }
l78 });
        if !rt::truthy(&v_words) {
            return Ok(V::Bool(false));
        }
        return Ok(V::Bool((!rt::contains(&rt::g(n::G__TIME_WORDS), &rt::index(&v_words, &V::Int(0))?)? && !rt::contains(&rt::g(n::G__NO_SUBJECT), &rt::index(&v_words, &V::Int(0))?)?)));
    }
    return Ok(V::Bool(false));
}
static SIG__ideas_about_a_thing: rt::Sig = rt::Sig { name: "_ideas_about_a_thing", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks what to do about an ache or a complaint of its own.
///
/// Three things have to hold, and each of them keeps a different line out. The subject has to
/// be named: "i have toothache at the weekend, what can i do" has one and "ideas for a weekend
/// when you are ill" does not. The topic has to be the body: "ive got half a cabbage left from
/// sunday, what can i do with it" is food, not a complaint. And the line has to ask what to do
/// about it: "i have nothing planned this weekend and it is cold" names a subject (the reading
/// calls the weather a cold) but asks about the weekend, and the plan is what it came for.
pub fn _about_a_thing_the_person_has(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    v_reading = { let o81 = v_reading.clone(); if rt::truthy(&o81) { o81 } else { V::dict(rt::Dict::default()) } };
    if !rt::truthy(&rt::get(&v_reading, rt::k(K + 6 /* subject */))?) {
        return Ok(V::Bool(false));
    }
    if !rt::contains(&rt::g(n::G__A_THING_THE_PERSON_HAS), &rt::get(&v_reading, rt::k(K + 17 /* topic_own */))?)? {
        return Ok(V::Bool(false));
    }
    return Ok(self::_holds(&[self::_said_words(&[v_reading.clone()])?, rt::g(n::G__ASKS_ABOUT_IT)])?);
}
static SIG__about_a_thing_the_person_has: rt::Sig = rt::Sig { name: "_about_a_thing_the_person_has", params: &["reading"], positional: 1, vararg: false, kwarg: false };

/// False when the line asks what to do about a thing of its own rather than about a free day.
///
/// "any ideas for a film tonight" names a film, "i have toothache at the weekend, what can i do"
/// names the toothache and "ive got half a cabbage left from sunday, what can i do with it" names
/// the cabbage: both rows here are for a line whose subject is the time or the money.
pub fn _a_day_out_is_the_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    if rt::truthy(&self::_ideas_about_a_thing(&[v_reading.clone()])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&self::_about_a_thing_the_person_has(&[v_reading.clone()])?)));
}
static SIG__a_day_out_is_the_question: rt::Sig = rt::Sig { name: "_a_day_out_is_the_question", params: &["reading"], positional: 1, vararg: false, kwarg: false };

/// The counted run of days in the line, unless the line says what the time is for.
pub fn _short_run(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_found = V::Undef;
    v_found = rt::method(&rt::g(n::G__SHORT_RUN), "search", &[v_line.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__PURPOSE_AFTER_RUN), "search", &[rt::slice(&v_line, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?], &[])?) {
        return Ok(V::None);
    }
    return Ok(v_found.clone());
}
static SIG__short_run: rt::Sig = rt::Sig { name: "_short_run", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The words of the room or corner the free block is spent in, if the line names one.
///
/// "in the garden", "at home", "on the balcony", "in the back garden": the time is spent
/// there, and what to do with it is still the question, so the plan is the answer. Read word
/// by word rather than by regex, because a place is often two words, the first of them alone
/// ("back", "front", "living") is not the place, and one match must not eat the next.
///
/// `block` says the line holds a free block, which is what makes "for the garden" a place the
/// time is spent in rather than the thing it is about.
pub fn _the_place_the_block_is_at(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_block = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_preps = V::Undef;
    let mut v_here = V::Undef;
    let mut v_i = V::Undef;
    let mut v_word = V::Undef;
    let mut v_j = V::Undef;
    let mut v_pair = V::Undef;
    v_words = rt::b(B::re_findall, &[rt::k(K + 16 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o82 = v_said.clone(); if rt::truthy(&o82) { o82 } else { rt::k(K + 4 /*  */).clone() } }))?], &[])?;
    v_preps = rt::bit_or(&rt::b(B::set, &[rt::g(n::G__AT_THE_PLACE_WORDS)], &[])?, &if rt::truthy(&v_block) { rt::b(B::set, &[rt::g(n::G__FOR_THE_PLACE_WORDS)], &[])? } else { rt::b(B::set, &[], &[])? })?;
    v_here = rt::b(B::set, &[], &[])?;
    'l84: for x83 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w85 = x83;
        let u85 = rt::unpack(&w85, 2)?;
        v_i = u85[0].clone();
        v_word = u85[1].clone();
        if !rt::contains(&v_preps, &v_word)? {
            continue 'l84;
        }
        v_j = rt::add(&v_i, &V::Int(1))?;
        if (rt::lt(&v_j, &V::int(rt::len(&v_words)?))? && rt::contains(&rt::g(n::G__THE_OWNER), &rt::index(&v_words, &v_j)?)?) {
            let z86 = V::Int(1);
            rt::iadd(&mut v_j, &z86)?;
        }
        v_pair = rt::method(rt::k(K + 3 /*   */), "join", &[rt::slice(&v_words, &v_j, &rt::add(&v_j, &V::Int(2))?, &V::None)?], &[])?;
        if rt::contains(&rt::g(n::G__AT_HOME), &v_pair)? {
            let _ = rt::method(&v_here, "update", &[rt::split(&v_pair)?], &[])?;
        } else {
            if (rt::lt(&v_j, &V::int(rt::len(&v_words)?))? && rt::contains(&rt::g(n::G__AT_HOME), &rt::index(&v_words, &v_j)?)?) {
                let _ = rt::method(&v_here, "add", &[rt::index(&v_words, &v_j)?], &[])?;
            }
        }
    }
    return Ok(v_here.clone());
}
static SIG__the_place_the_block_is_at: rt::Sig = rt::Sig { name: "_the_place_the_block_is_at", params: &["said", "block"], positional: 2, vararg: false, kwarg: false };

/// Whether the line's subject is the free block itself rather than a thing of its own.
pub fn _names_the_free_block(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_named = a[0].clone();
    let mut v_words = V::Undef;
    v_words = V::list({ let mut l87: Vec<V> = Vec::new();
    for x88 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 24 /* [^a-z0-9']+ */).clone(), rt::lower(&rt::str(&{ let o89 = v_named.clone(); if rt::truthy(&o89) { o89 } else { rt::k(K + 4 /*  */).clone() } }))?], &[])?)? {
    let v_word = x88;
    if !rt::truthy(&v_word) { continue; }
    l87.push(v_word.clone());
    }
l87 });
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r90 = true;
    'g90: for x91 in rt::iter(&v_words)? {
    let v_word = x91;
    if !(rt::contains(&rt::g(n::G__FREE_BLOCK_WORDS), &v_word)? || rt::contains(&rt::g(n::G__ASK_WORDS), &v_word)? || rt::contains(&rt::g(n::G__BLOCK_QUALIFIERS), &v_word)? || rt::contains(&rt::g(n::G__COUNT_WORDS), &v_word)?) { r90 = false; break 'g90; }
    }
r90 }));
}
static SIG__names_the_free_block: rt::Sig = rt::Sig { name: "_names_the_free_block", params: &["named"], positional: 1, vararg: false, kwarg: false };

/// The words of the phrases of `phrases` this line holds, counted once each.
///
/// A free block said as a phrase ("after work", "week off work", "day off tomorrow") brings
/// words of its own that name no thing: the plan is still the answer to "what should i do
/// after work". They come off the line before what is left is read as a thing.
pub fn _covered_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_phrases = a[1].clone();
    let mut v_covered = V::Undef;
    let mut v_left = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_word = V::Undef;
    v_covered = V::dict(rt::Dict::default());
    v_left = rt::rem(rt::k(K + 25 /*  %s  */), &v_text)?;
    'l94: for x93 in rt::iter(&rt::b(B::sorted, &[v_phrases.clone()], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
        v_phrase = x93;
        v_pattern = rt::rem(rt::k(K + 26 /* (?<![a-z0-9])%s(?![a-z0-9]) */), &rt::b(B::re_escape, &[v_phrase.clone()], &[])?)?;
        'l95: loop {
            if !rt::truthy(&rt::b(B::re_search, &[v_pattern.clone(), v_left.clone()], &[])?) { break 'l95; }
            v_left = rt::b(B::re_sub, &[v_pattern.clone(), rt::k(K + 3 /*   */).clone(), v_left.clone()], &[("count", V::Int(1))])?;
            'l97: for x96 in rt::iter(&rt::split(&v_phrase)?)? {
                v_word = x96;
                let w98 = rt::add(&rt::method(&v_covered, "get", &[v_word.clone(), V::Int(0)], &[])?, &V::Int(1))?;
                rt::set_index(&v_covered, &v_word, w98)?;
            }
        }
    }
    return Ok(v_covered.clone());
}
static SIG__covered_words: rt::Sig = rt::Sig { name: "_covered_words", params: &["text", "phrases"], positional: 2, vararg: false, kwarg: false };

/// Whether the line names a thing the plan is not about.
///
/// A free block plus an ask is this card's question ("what should i do this weekend", "any
/// ideas for a rainy day"), and every other word of such a line either says when it is or
/// what it is for. A line that carries a word outside that vocabulary is asking about that
/// word: "any ideas for a film tonight" is a film and "give me three ideas for a cheap date"
/// is a date - both were answered with a plan for the evening or for a free day instead.
pub fn _names_a_thing_of_its_own(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_said = V::Undef;
    let mut v_holds_block = V::Undef;
    let mut v_here = V::Undef;
    let mut v_shown = V::Undef;
    let mut v_left = V::Undef;
    let mut v_covered = V::Undef;
    let mut v_word = V::Undef;
    let mut v_low = V::Undef;
    v_words = V::set({ let mut t99 = rt::Set::default();
    for x100 in rt::iter(&{ let o101 = rt::get(&v_understood, rt::k(K + 27 /* keywords */))?; if rt::truthy(&o101) { o101 } else { rt::k(K + 1).clone() } })? {
    let v_word = x100;
    if !rt::isa(&v_word, &[B::str]) { continue; }
    let y99 = rt::method(&rt::lower(&v_word)?, "replace", &[rt::k(K + 28 /* ' */).clone(), rt::k(K + 4 /*  */).clone()], &[])?;
    rt::set_put(&mut t99, y99)?;
    }
t99 });
    if rt::meets(&v_words, &rt::g(n::G__JOB_WORDS))? {
        return Ok(V::Bool(false));
    }
    v_said = rt::rem(rt::k(K + 25 /*  %s  */), &rt::lower(&rt::str(&{ let o102 = rt::get(&v_understood, rt::k(K + 5 /* clean */))?; if rt::truthy(&o102) { o102 } else { rt::k(K + 4 /*  */).clone() } }))?)?;
    if rt::truthy(&rt::method(&rt::g(n::G__MUSING), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_holds_block = V::Bool((rt::truthy(&self::_covered_words(&[v_said.clone(), rt::add(&rt::add(&rt::g(n::G_FREE_TIME), &rt::g(n::G_WEEK_OFF))?, &rt::g(n::G__WORK_BLOCK))?])?) || rt::meets(&rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 16 /* [a-z']+ */).clone(), v_said.clone()], &[])?], &[])?, &rt::g(n::G_FREE_TIME_TIME))?));
    v_here = self::_the_place_the_block_is_at(&[v_said.clone(), v_holds_block.clone()])?;
    v_shown = rt::get(&v_understood, rt::k(K + 6 /* subject */))?;
    if (rt::isa(&v_shown, &[B::str]) && rt::truthy(&v_shown)) {
        v_left = rt::join(rt::k(K + 3 /*   */), { let mut l103: Vec<V> = Vec::new();
        for x104 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 24 /* [^a-z0-9']+ */).clone(), rt::lower(&v_shown)?], &[])?)? {
        let v_word = x104;
        if !(rt::truthy(&v_word) && !rt::contains(&v_here, &v_word)?) { continue; }
        l103.push(v_word.clone());
        }
l103 })?;
        if (rt::truthy(&v_left) && !rt::truthy(&self::_names_the_free_block(&[v_left.clone()])?)) {
            return Ok(V::Bool(true));
        }
    }
    v_covered = self::_covered_words(&[v_said.clone(), rt::add(&rt::add(&rt::add(&rt::add(&rt::g(n::G_FREE_TIME), &rt::g(n::G_WEEK_OFF))?, &rt::g(n::G_FREE_TIME_ASK))?, &rt::g(n::G__ASKS))?, &rt::g(n::G__WORK_BLOCK))?])?;
    'l107: for x105 in rt::iter(&{ let o106 = rt::get(&v_understood, rt::k(K + 27 /* keywords */))?; if rt::truthy(&o106) { o106 } else { rt::k(K + 1).clone() } })? {
        v_word = x105;
        if !rt::isa(&v_word, &[B::str]) {
            continue 'l107;
        }
        v_low = rt::method(&rt::lower(&v_word)?, "replace", &[rt::k(K + 28 /* ' */).clone(), rt::k(K + 4 /*  */).clone()], &[])?;
        if (rt::contains(&rt::g(n::G__FREE_BLOCK_WORDS), &v_low)? || rt::contains(&rt::g(n::G__ASK_WORDS), &v_low)? || rt::contains(&rt::g(n::G__BLOCK_QUALIFIERS), &v_low)? || rt::contains(&rt::g(n::G__COUNT_WORDS), &v_low)?) {
            continue 'l107;
        }
        if rt::truthy(&rt::method(&v_low, "isdigit", &[], &[])?) {
            continue 'l107;
        }
        if rt::contains(&v_here, &v_low)? {
            continue 'l107;
        }
        if rt::truthy(&rt::get(&v_covered, &v_low)?) {
            let mut y108 = rt::index(&v_covered, &v_low)?;
            let z108 = V::Int(1);
            rt::isub(&mut y108, &z108)?;
            let w109 = y108;
            rt::set_index(&v_covered, &v_low, w109)?;
            continue 'l107;
        }
        if rt::truthy(&self::_said_as_the_thing_it_does_not_want(&[rt::str(&{ let o110 = rt::get(&v_understood, rt::k(K + 5 /* clean */))?; if rt::truthy(&o110) { o110 } else { rt::k(K + 4 /*  */).clone() } }), v_low.clone()])?) {
            continue 'l107;
        }
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG__names_a_thing_of_its_own: rt::Sig = rt::Sig { name: "_names_a_thing_of_its_own", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Whether this word comes into the line as the thing the person wants to get away from.
pub fn _said_as_the_thing_it_does_not_want(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_word = a[1].clone();
    let mut v_found = V::Undef;
    let mut v_before = V::Undef;
    v_found = rt::b(B::re_search, &[rt::rem(rt::k(K + 26 /* (?<![a-z0-9])%s(?![a-z0-9]) */), &rt::b(B::re_escape, &[rt::lower(&v_word)?], &[])?)?, rt::lower(&v_line)?], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::Bool(false));
    }
    v_before = rt::split(&rt::lower(&rt::slice(&v_line, &V::None, &rt::method(&v_found, "start", &[], &[])?, &V::None)?)?)?;
    return Ok(V::Bool((rt::truthy(&rt::slice(&v_before, &V::Int(-2), &V::None, &V::None)?) && rt::meets(&rt::b(B::set, &[rt::slice(&v_before, &V::Int(-2), &V::None, &V::None)?], &[])?, &rt::g(n::G__NOT_THE_THING))?)));
}
static SIG__said_as_the_thing_it_does_not_want: rt::Sig = rt::Sig { name: "_said_as_the_thing_it_does_not_want", params: &["line", "word"], positional: 2, vararg: false, kwarg: false };

pub fn _free_time(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_clean = V::Undef;
    let mut v_line = V::Undef;
    let mut v_plan = V::Undef;
    v_said = rt::join(rt::k(K + 3 /*   */), { let mut l111: Vec<V> = Vec::new();
    for x112 in rt::iter(&{ let o113 = rt::get(&v_understood, rt::k(K + 2 /* words */))?; if rt::truthy(&o113) { o113 } else { V::list(vec![]) } })? {
    let v_word = x112;
    l111.push(rt::lower(&rt::str(&v_word))?);
    }
l111 })?;
    v_clean = rt::lower(&rt::str(&{ let o114 = rt::get(&v_understood, rt::k(K + 5 /* clean */))?; if rt::truthy(&o114) { o114 } else { rt::k(K + 4 /*  */).clone() } }))?;
    v_line = rt::add(&rt::add(&v_said, rt::k(K + 3 /*   */))?, &v_clean)?;
    if rt::truthy(&crate::knowledge::dishes::a_dish_is_already_the_plan(&[v_clean.clone()])?) {
        return Ok(V::None);
    }
    if { let mut r115 = false;
    'g115: for x116 in rt::iter(&rt::g(n::G__UNWELL))? {
    let v_word = x116;
    if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 29 /* (?<![a-z0-9]) */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 30 /* (?![a-z0-9]) */))?, v_line.clone()], &[])?) { r115 = true; break 'g115; }
    }
r115 } {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__COLD), "search", &[v_line.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__COLD_WEATHER), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    if ({ let mut r117 = false;
    'g117: for x118 in rt::iter(&rt::g(n::G__WHERE_GO_PHRASES))? {
    let v_phrase = x118;
    if rt::contains(&v_line, &v_phrase)? { r117 = true; break 'g117; }
    }
r117 } && { let mut r119 = false;
    'g119: for x120 in rt::iter(&rt::add(&rt::add(&rt::g(n::G_MONEY_WORDS), &rt::g(n::G__MONEY_ONLY))?, &rt::g(n::G__WHEN_AWAY))?)? {
    let v_word = x120;
    if rt::contains(&v_line, &v_word)? { r119 = true; break 'g119; }
    }
r119 }) {
        return Ok(V::None);
    }
    if { let mut r121 = false;
    'g121: for x122 in rt::iter(&rt::g(n::G__TRIP_PHRASES))? {
    let v_phrase = x122;
    if rt::contains(&v_line, &v_phrase)? { r121 = true; break 'g121; }
    }
r121 } {
        return Ok(V::None);
    }
    if { let mut r123 = false;
    'g123: for x124 in rt::iter(&rt::g(n::G__MONTHS))? {
    let v_word = x124;
    if rt::contains(&v_line, &v_word)? { r123 = true; break 'g123; }
    }
r123 } {
        return Ok(V::None);
    }
    if rt::truthy(&self::_a_city_is_named(&[v_line.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_dish_for_tonight(&[v_memory.clone(), v_understood.clone()])?) {
        return Ok(V::None);
    }
    if { let mut r125 = false;
    'g125: for x126 in rt::iter(&rt::g(n::G__NOTE_ASK))? {
    let v_phrase = x126;
    if rt::contains(&v_line, &v_phrase)? { r125 = true; break 'g125; }
    }
r125 } {
        return Ok(V::None);
    }
    if { let mut r127 = false;
    'g127: for x128 in rt::iter(&rt::g(n::G__EVENT_AWAY))? {
    let v_word = x128;
    if rt::contains(&v_line, &v_word)? { r127 = true; break 'g127; }
    }
r127 } {
        return Ok(V::None);
    }
    if { let mut r129 = false;
    'g129: for x130 in rt::iter(&rt::g(n::G__EVENT_EVENING))? {
    let v_phrase = x130;
    if rt::contains(&v_line, &v_phrase)? { r129 = true; break 'g129; }
    }
r129 } {
        return Ok(V::None);
    }
    if { let mut r131 = false;
    'g131: for x132 in rt::iter(&rt::g(n::G__MEDIUM_NAMED))? {
    let v_phrase = x132;
    if rt::contains(&v_line, &v_phrase)? { r131 = true; break 'g131; }
    }
r131 } {
        return Ok(V::None);
    }
    if { let mut r133 = false;
    'g133: for x134 in rt::iter(rt::k(K + 31))? {
    let v_word = x134;
    if rt::contains(&v_line, &v_word)? { r133 = true; break 'g133; }
    }
r133 } {
        return Ok(rt::g(n::G_NEWBORN_WEEK));
    }
    if { let mut r135 = false;
    'g135: for x136 in rt::iter(&rt::g(n::G__REQUESTING_TIME))? {
    let v_phrase = x136;
    if rt::contains(&v_line, &v_phrase)? { r135 = true; break 'g135; }
    }
r135 } {
        return Ok(V::None);
    }
    if ({ let mut r137 = false;
    'g137: for x138 in rt::iter(&rt::g(n::G__WORK_BLOCK))? {
    let v_phrase = x138;
    if rt::contains(&v_line, &v_phrase)? { r137 = true; break 'g137; }
    }
r137 } && !rt::truthy(&self::_short_run(&[v_line.clone()])?) && !{ let mut r139 = false;
    'g139: for x140 in rt::iter(&rt::g(n::G__ASKS))? {
    let v_phrase = x140;
    if rt::contains(&v_line, &v_phrase)? { r139 = true; break 'g139; }
    }
r139 }) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_ideas_about_a_thing(&[v_understood.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_about_a_thing_the_person_has(&[v_understood.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_names_a_thing_of_its_own(&[v_understood.clone()])?) {
        return Ok(V::None);
    }
    if { let mut r141 = false;
    'g141: for x142 in rt::iter(&rt::g(n::G__GIFT_ASK))? {
    let v_phrase = x142;
    if rt::contains(&v_line, &v_phrase)? { r141 = true; break 'g141; }
    }
r141 } {
        return Ok(V::None);
    }
    if { let mut r143 = false;
    'g143: for x144 in rt::iter(rt::k(K + 32))? {
    let v_word = x144;
    if rt::contains(&v_line, &v_word)? { r143 = true; break 'g143; }
    }
r143 } {
        v_plan = rt::g(n::G_DAY_PLAN);
    } else {
        if { let mut r145 = false;
        'g145: for x146 in rt::iter(rt::k(K + 33))? {
        let v_word = x146;
        if rt::contains(&v_line, &v_word)? { r145 = true; break 'g145; }
        }
r145 } {
            v_plan = rt::g(n::G_DAY_OFF_PLAN);
        } else {
            if { let mut r147 = false;
            'g147: for x148 in rt::iter(&rt::g(n::G__THE_EVENING))? {
            let v_word = x148;
            if rt::contains(&v_line, &v_word)? { r147 = true; break 'g147; }
            }
r147 } {
                v_plan = rt::g(n::G_EVENING_PLAN);
            } else {
                if ((rt::truthy(&self::_short_run(&[v_line.clone()])?) || { let mut r149 = false;
                'g149: for x150 in rt::iter(rt::k(K + 34))? {
                let v_word = x150;
                if rt::contains(&v_line, &v_word)? { r149 = true; break 'g149; }
                }
r149 }) && !{ let mut r151 = false;
                'g151: for x152 in rt::iter(rt::k(K + 35))? {
                let v_word = x152;
                if rt::contains(&v_line, &v_word)? { r151 = true; break 'g151; }
                }
r151 }) {
                    v_plan = rt::g(n::G_DAY_PLAN);
                } else {
                    if { let mut r153 = false;
                    'g153: for x154 in rt::iter(&rt::g(n::G_WEEK_OFF))? {
                    let v_word = x154;
                    if rt::contains(&v_line, &v_word)? { r153 = true; break 'g153; }
                    }
r153 } {
                        v_plan = rt::g(n::G_WEEK_PLAN);
                    } else {
                        v_plan = rt::g(n::G_WEEKEND_PLAN);
                    }
                }
            }
        }
    }
    if (rt::is(&v_plan, &rt::g(n::G_WEEK_PLAN)) && { let mut r155 = false;
    'g155: for x156 in rt::iter(&rt::add(&rt::g(n::G_MONEY_WORDS), &rt::g(n::G__MONEY_ONLY))?)? {
    let v_word = x156;
    if rt::contains(&v_line, &v_word)? { r155 = true; break 'g155; }
    }
r155 }) {
        v_plan = rt::g(n::G_WEEK_PLAN_SKINT);
    }
    if rt::is(&v_plan, &rt::g(n::G_WEEK_PLAN)) {
        if { let mut r157 = false;
        'g157: for x158 in rt::iter(rt::k(K + 36))? {
        let v_word = x158;
        if rt::contains(&v_line, &v_word)? { r157 = true; break 'g157; }
        }
r157 } {
            v_plan = rt::add(&rt::add(&v_plan, rt::k(K + 3 /*   */))?, &rt::g(n::G_SUMMER_WEEK))?;
        } else {
            if { let mut r159 = false;
            'g159: for x160 in rt::iter(rt::k(K + 37))? {
            let v_word = x160;
            if rt::contains(&v_line, &v_word)? { r159 = true; break 'g159; }
            }
r159 } {
                v_plan = rt::add(&rt::add(&v_plan, rt::k(K + 3 /*   */))?, &rt::g(n::G_WINTER_WEEK))?;
            }
        }
    }
    if { let mut r161 = false;
    'g161: for x162 in rt::iter(&rt::g(n::G_MONEY_WORDS))? {
    let v_word = x162;
    if rt::contains(&v_line, &v_word)? { r161 = true; break 'g161; }
    }
r161 } {
        v_plan = rt::add(&rt::add(&v_plan, rt::k(K + 3 /*   */))?, &rt::g(n::G_NO_MONEY))?;
    }
    return Ok(v_plan.clone());
}
static SIG__free_time: rt::Sig = rt::Sig { name: "_free_time", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The pieces of gear the line names, in the order they are in the table.
pub fn _gear_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    return Ok(V::list({ let mut l163: Vec<V> = Vec::new();
    for x164 in rt::iter(&rt::g(n::G__BABY_GEAR))? {
    let u165 = rt::unpack(&x164, 3)?;
    let v_keys = u165[0].clone();
    let v_name = u165[1].clone();
    let v__said = u165[2].clone();
    if !{ let mut r166 = false;
    'g166: for x167 in rt::iter(&v_keys)? {
    let v_key = x167;
    if rt::truthy(&self::_has_word(&[v_words.clone(), v_key.clone()])?) { r166 = true; break 'g166; }
    }
r166 } { continue; }
    l163.push(v_name.clone());
    }
l163 }));
}
static SIG__gear_named: rt::Sig = rt::Sig { name: "_gear_named", params: &["words"], positional: 1, vararg: false, kwarg: false };

pub fn _has_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_word = a[1].clone();
    return Ok(V::Bool(!rt::is_none(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 29 /* (?<![a-z0-9]) */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 30 /* (?![a-z0-9]) */))?, v_words.clone()], &[])?)));
}
static SIG__has_word: rt::Sig = rt::Sig { name: "_has_word", params: &["words", "word"], positional: 2, vararg: false, kwarg: false };

/// The one piece the line is about, answered first, or the whole first shop.
///
/// Every line that reached this row used to get the entire list, so the price of a pram opened
/// on a cot mattress and a pick between a pram and a carrier was not answered at all.
pub fn _a_piece_of_baby_gear(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_named = V::Undef;
    let mut v_fault = V::Undef;
    let mut v_carried = V::Undef;
    let mut v_topic = V::Undef;
    let mut v_said = V::Undef;
    let mut v_pair = V::Undef;
    let mut v_keys = V::Undef;
    let mut v_name = V::Undef;
    let mut v_sentence = V::Undef;
    v_words = self::_words_of(&[v_understood.clone()])?;
    v_named = self::_gear_named(&[v_words.clone()])?;
    v_fault = V::Bool({ let mut r168 = false;
    'g168: for x169 in rt::iter(&rt::g(n::G__BABY_GEAR_FAULT))? {
    let v_word = x169;
    if rt::truthy(&self::_has_word(&[v_words.clone(), v_word.clone()])?) { r168 = true; break 'g168; }
    }
r168 });
    if (rt::truthy(&v_fault) && !rt::truthy(&v_named)) {
        v_carried = { let o171 = rt::get(&{ let o173 = v_memory.clone(); if rt::truthy(&o173) { o173 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* topic */))?; if rt::truthy(&o171) { o171 } else { V::dict(rt::Dict::default()) } };
        v_topic = rt::lower(&rt::str(&{ let o174 = rt::get(&v_carried, rt::k(K + 0 /* text */))?; if rt::truthy(&o174) { o174 } else { rt::k(K + 4 /*  */).clone() } }))?;
        v_named = self::_gear_named(&[v_topic.clone()])?;
    }
    if (rt::truthy(&v_fault) && rt::truthy(&v_named)) {
        return Ok(rt::g(n::G__BABY_GEAR_MEND));
    }
    if (rt::ge(&V::int(rt::len(&v_named)?), &V::Int(2))? && (rt::contains(&v_words, rt::k(K + 38 /* which */))? || rt::contains(&v_words, rt::k(K + 39 /* better */))? || rt::contains(&rt::rem(rt::k(K + 25 /*  %s  */), &v_words)?, rt::k(K + 40 /*  or  */))? || rt::contains(&v_words, rt::k(K + 41 /* versus */))? || rt::contains(&v_words, rt::k(K + 42 /* vs */))?)) {
        v_said = { let mut d175 = rt::Dict::default();
        for x176 in rt::iter(&rt::g(n::G__BABY_GEAR))? {
        let u177 = rt::unpack(&x176, 3)?;
        let v__keys = u177[0].clone();
        let v_name = u177[1].clone();
        let v_sentence = u177[2].clone();
        let (a175, b175) = (v_name.clone(), v_sentence.clone());
        rt::dict_put(&mut d175, a175, b175)?;
        }
V::dict(d175) };
        v_pair = rt::join(rt::k(K + 3 /*   */), { let mut l178: Vec<V> = Vec::new();
        for x179 in rt::iter(&rt::slice(&v_named, &V::None, &V::Int(2), &V::None)?)? {
        let v_name = x179;
        l178.push(rt::index(&v_said, &v_name)?);
        }
l178 })?;
        return Ok(rt::strip(&rt::add(rt::k(K + 43 /* Whichever you use most is the one to spend on.  */), &v_pair)?)?);
    }
    if rt::eq(&V::int(rt::len(&v_named)?), &V::Int(1)) {
        'l181: for x180 in rt::iter(&rt::g(n::G__BABY_GEAR))? {
            let w182 = x180;
            let u182 = rt::unpack(&w182, 3)?;
            v_keys = u182[0].clone();
            v_name = u182[1].clone();
            v_sentence = u182[2].clone();
            if rt::eq(&v_name, &rt::index(&v_named, &V::Int(0))?) {
                return Ok(v_sentence.clone());
            }
        }
    }
    return Ok(rt::k(K + 44).clone());
}
static SIG__a_piece_of_baby_gear: rt::Sig = rt::Sig { name: "_a_piece_of_baby_gear", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The line, and the words it was read as, in one lowered string.
pub fn _words_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_parts = V::Undef;
    v_parts = V::list(vec![rt::get(&{ let o184 = v_understood.clone(); if rt::truthy(&o184) { o184 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?, rt::get(&{ let o186 = v_understood.clone(); if rt::truthy(&o186) { o186 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 0 /* text */))?]);
    let _ = rt::method(&v_parts, "extend", &[{ let o187 = rt::get(&{ let o189 = v_understood.clone(); if rt::truthy(&o189) { o189 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* words */))?; if rt::truthy(&o187) { o187 } else { rt::k(K + 1).clone() } }], &[])?;
    return Ok(rt::lower(&rt::join(rt::k(K + 3 /*   */), { let mut l190: Vec<V> = Vec::new();
    for x191 in rt::iter(&v_parts)? {
    let v_part = x191;
    if !rt::truthy(&v_part) { continue; }
    l190.push(rt::str(&v_part));
    }
l190 })?)?);
}
static SIG__words_of: rt::Sig = rt::Sig { name: "_words_of", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The recipe for the dish the line names for an evening, or None.
///
/// Only the names cooking.RECIPES already holds, so this row answers with the same words the
/// kitchen table does: "curry" is the 40-minute curry card, and a dish nobody has written a
/// card for is left to the module that might still know it.
pub fn _dish_for_tonight(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    let mut v_aliases = V::Undef;
    let mut v_keys = V::Undef;
    let mut v_body = V::Undef;
    let mut v_avoid = V::Undef;
    v_said = self::_words_of(&[v_understood.clone()])?;
    v_found = V::list(vec![]);
    'l193: for x192 in rt::iter(&rt::g(n::G_RECIPES))? {
        let w194 = x192;
        let u194 = rt::unpack(&w194, 4)?;
        v_aliases = u194[0].clone();
        v_keys = u194[1].clone();
        v_body = u194[2].clone();
        v_avoid = u194[3].clone();
        if !{ let mut r195 = false;
        'g195: for x196 in rt::iter(&v_aliases)? {
        let v_alias = x196;
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 14 /* \\b */), &rt::b(B::re_escape, &[v_alias.clone()], &[])?)?, rt::k(K + 14 /* \\b */))?, v_said.clone()], &[])?) { r195 = true; break 'g195; }
        }
r195 } {
            continue 'l193;
        }
        if { let mut r197 = false;
        'g197: for x198 in rt::iter(&v_avoid)? {
        let v_word = x198;
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 14 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 14 /* \\b */))?, v_said.clone()], &[])?) { r197 = true; break 'g197; }
        }
r197 } {
            continue 'l193;
        }
        let _ = rt::method(&v_found, "append", &[V::tuple(vec![rt::b(B::max, &[rt::generator({ let mut l199: Vec<V> = Vec::new();
        for x200 in rt::iter(&v_aliases)? {
        let v_alias = x200;
        if !rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 14 /* \\b */), &rt::b(B::re_escape, &[v_alias.clone()], &[])?)?, rt::k(K + 14 /* \\b */))?, v_said.clone()], &[])?) { continue; }
        l199.push(V::int(rt::len(&v_alias)?));
        }
l199 })], &[])?, v_body.clone()])], &[])?;
    }
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    return Ok(rt::index(&rt::b(B::max, &[v_found.clone()], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["pair"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_pair = a[0].clone();
    Ok(rt::index(&v_pair, &V::Int(0))?)
}) })])?, &V::Int(1))?);
}
static SIG__dish_for_tonight: rt::Sig = rt::Sig { name: "_dish_for_tonight", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line is somebody's birthday, said as an age and a day.
///
/// The age is a round one and a grown-up one, a day has to be near, and the person has to be
/// named: an age said of a boiler or a car is not a do, and a child's birthday has its own plan.
pub fn _a_milestone_said_as_an_age(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_age = V::Undef;
    let mut v_years = V::Undef;
    v_line = rt::lower(&rt::method(rt::k(K + 3 /*   */), "join", &[rt::add(&V::list(vec![rt::str(&{ let o201 = rt::get(&{ let o203 = v_understood.clone(); if rt::truthy(&o203) { o203 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o201) { o201 } else { rt::k(K + 4 /*  */).clone() } })]), &V::list({ let mut l204: Vec<V> = Vec::new();
    for x205 in rt::iter(&{ let o206 = rt::get(&{ let o208 = v_understood.clone(); if rt::truthy(&o208) { o208 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* words */))?; if rt::truthy(&o206) { o206 } else { rt::k(K + 1).clone() } })? {
    let v_word = x205;
    l204.push(rt::str(&v_word));
    }
l204 }))?], &[])?)?;
    if !rt::truthy(&rt::method(&rt::g(n::G__A_MILESTONE_PERSON), "search", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_age = rt::method(&rt::g(n::G__A_MILESTONE_AGE), "search", &[v_line.clone()], &[])?;
    if !rt::truthy(&v_age) {
        return Ok(V::Bool(false));
    }
    v_years = rt::b(B::int, &[rt::method(&v_age, "group", &[V::Int(1)], &[])?], &[])?;
    if (rt::lt(&v_years, &V::Int(18))? && !rt::truthy(&rt::method(&rt::g(n::G__A_CHILD_AT_A_MILESTONE), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_PRESENT_ASKED), "search", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__A_MILESTONE_SOON), "search", &[v_line.clone()], &[])?)));
}
static SIG__a_milestone_said_as_an_age: rt::Sig = rt::Sig { name: "_a_milestone_said_as_an_age", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The grown-up party plan, or the children's one when the line names a child.
///
/// "how do i plan a birthday party for my mum" and "...for my son" reach the same entry, and
/// an age-plus-one answer is wrong for one of them. The age in the line settles it when it is
/// there ("my sons 40th" is a grown-up do), and a child word settles it when it is not.
pub fn _party_plan(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_words = V::Undef;
    let mut v_line = V::Undef;
    let mut v_ages = V::Undef;
    v_clean = rt::lower(&rt::str(&{ let o209 = rt::get(&{ let o211 = v_reading.clone(); if rt::truthy(&o211) { o211 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o209) { o209 } else { rt::k(K + 4 /*  */).clone() } }))?;
    v_words = rt::join(rt::k(K + 3 /*   */), { let mut l212: Vec<V> = Vec::new();
    for x213 in rt::iter(&{ let o214 = rt::get(&{ let o216 = v_reading.clone(); if rt::truthy(&o216) { o216 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* words */))?; if rt::truthy(&o214) { o214 } else { rt::k(K + 1).clone() } })? {
    let v_word = x213;
    l212.push(rt::str(&v_word));
    }
l212 })?;
    v_line = rt::add(&rt::add(&v_clean, rt::k(K + 3 /*   */))?, &v_words)?;
    v_ages = V::list({ let mut l217: Vec<V> = Vec::new();
    for x218 in rt::iter(&rt::method(&rt::g(n::G__AGE_AT_PARTY), "findall", &[v_line.clone()], &[])?)? {
    let v_found = x218;
    if !{ let c219_0 = V::Int(1); let c219_1 = rt::b(B::int, &[v_found.clone()], &[])?; rt::le(&c219_0, &c219_1)? && { let c219_2 = V::Int(99); rt::le(&c219_1, &c219_2)? } } { continue; }
    l217.push(rt::b(B::int, &[v_found.clone()], &[])?);
    }
l217 });
    if rt::truthy(&v_ages) {
        return Ok(if rt::lt(&rt::b(B::min, &[v_ages.clone()], &[])?, &V::Int(13))? { rt::g(n::G__KIDS_PARTY) } else { rt::g(n::G__ADULT_PARTY) });
    }
    if { let mut r220 = false;
    'g220: for x221 in rt::iter(&rt::g(n::G__CHILD_AT_PARTY))? {
    let v_word = x221;
    if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 14 /* \\b */), &v_word)?, rt::k(K + 14 /* \\b */))?, v_line.clone()], &[])?) { r220 = true; break 'g220; }
    }
r220 } {
        return Ok(rt::g(n::G__KIDS_PARTY));
    }
    return Ok(rt::g(n::G__ADULT_PARTY));
}
static SIG__party_plan: rt::Sig = rt::Sig { name: "_party_plan", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// Whether the line is asking for a thing to give rather than for the do itself.
///
/// "what should i get my mum for her birthday" holds "birthday" and an ask, which is enough
/// for the party row, and the gift and the guest list are different answers. "how many people
/// should i invite to my mums 60th" names the do and not a present, so it keeps the plan.
pub fn _not_a_gift_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_line = V::Undef;
    v_line = rt::add(&rt::add(rt::k(K + 3 /*   */), &rt::lower(&rt::str(&{ let o222 = rt::get(&{ let o224 = v_understood.clone(); if rt::truthy(&o224) { o224 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o222) { o222 } else { rt::k(K + 4 /*  */).clone() } }))?)?, rt::k(K + 3 /*   */))?;
    let z225 = rt::add(&rt::join(rt::k(K + 3 /*   */), { let mut l226: Vec<V> = Vec::new();
    for x227 in rt::iter(&{ let o228 = rt::get(&{ let o230 = v_understood.clone(); if rt::truthy(&o230) { o230 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* words */))?; if rt::truthy(&o228) { o228 } else { rt::k(K + 1).clone() } })? {
    let v_word = x227;
    l226.push(rt::lower(&rt::str(&v_word))?);
    }
l226 })?, rt::k(K + 3 /*   */))?;
    rt::iadd(&mut v_line, &z225)?;
    return Ok(V::Bool(!{ let mut r231 = false;
    'g231: for x232 in rt::iter(&rt::g(n::G__GIFT_ASK))? {
    let v_phrase = x232;
    if rt::contains(&v_line, &v_phrase)? { r231 = true; break 'g231; }
    }
r231 }));
}
static SIG__not_a_gift_ask: rt::Sig = rt::Sig { name: "_not_a_gift_ask", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Both of the party row's stand-downs, so the row keeps neither a present nor a date.
///
/// The date question and the gift question arrive in the same words ("what should i do for my
/// mum's birthday this weekend" is neither), so the row asks both before it answers.
pub fn _not_a_gift_or_a_date(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok({ let o233 = self::_not_a_gift_ask(&[v_understood.clone()])?; if !rt::truthy(&o233) { o233 } else { self::_not_a_date_question(&[v_understood.clone()])? } });
}
static SIG__not_a_gift_or_a_date: rt::Sig = rt::Sig { name: "_not_a_gift_or_a_date", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The room the line names, planned in its own terms, or None for a line that names none.
///
/// "how do i plan a new bathroom" was answered with the kitchen's work triangle, because one
/// card served both rooms and a kitchen's numbers are not a bathroom's.
pub fn _a_room_plan(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o237 = rt::get(&{ let o239 = v_understood.clone(); if rt::truthy(&o239) { o239 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o237) { o237 } else { { let o234 = rt::get(&{ let o236 = v_understood.clone(); if rt::truthy(&o236) { o236 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 0 /* text */))?; if rt::truthy(&o234) { o234 } else { rt::k(K + 4 /*  */).clone() } } } }))?;
    if !rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 45 /* (?<![a-z0-9])(?: */), &rt::join(rt::k(K + 46 /* | */), { let mut l240: Vec<V> = Vec::new();
    for x241 in rt::iter(&rt::g(n::G__A_PLANNED_ROOM))? {
    let v_word = x241;
    l240.push(rt::b(B::re_escape, &[v_word.clone()], &[])?);
    }
l240 })?)?, rt::k(K + 47 /* )(?![a-z0-9]) */))?, v_said.clone()], &[])?) {
        return Ok(V::None);
    }
    if { let mut r242 = false;
    'g242: for x243 in rt::iter(rt::k(K + 48))? {
    let v_word = x243;
    if rt::contains(&v_said, &v_word)? { r242 = true; break 'g242; }
    }
r242 } {
        return Ok(rt::g(n::G__UTILITY_PLAN));
    }
    if { let mut r244 = false;
    'g244: for x245 in rt::iter(rt::k(K + 49))? {
    let v_word = x245;
    if rt::contains(&v_said, &v_word)? { r244 = true; break 'g244; }
    }
r244 } {
        return Ok(rt::g(n::G__BATHROOM_PLAN));
    }
    return Ok(rt::g(n::G__KITCHEN_PLAN));
}
static SIG__a_room_plan: rt::Sig = rt::Sig { name: "_a_room_plan", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_said_again, rt::import_from(crate::compose::ID, "said_again")?);
    rt::gset(n::G_amends_to, rt::import_from(crate::compose::repair::ID, "amends_to")?);
    rt::gset(n::G_line_of, rt::import_from(crate::compose::repair::ID, "line_of")?);
    rt::gset(n::G_owns_the_deed, rt::import_from(crate::compose::repair::ID, "owns_the_deed")?);
    rt::gset(n::G_ANNOUNCED_DISH, rt::import_from(crate::knowledge::cooking::ID, "ANNOUNCED_DISH")?);
    rt::gset(n::G_RECIPES, rt::import_from(crate::knowledge::cooking::ID, "RECIPES")?);
    rt::gset(n::G_a_dish_is_already_the_plan, rt::import_from(crate::knowledge::dishes::ID, "a_dish_is_already_the_plan")?);
    rt::gset(n::G_A_HOURS_ASK, rt::import_from(crate::knowledge::lookup::ID, "A_HOURS_ASK")?);
    rt::gset(n::G_A_WEATHER_ASK, rt::import_from(crate::knowledge::lookup::ID, "A_WEATHER_ASK")?);
    rt::gset(n::G_PEOPLE_FEMALE, rt::import_from(crate::knowledge::lookup::ID, "PEOPLE_FEMALE")?);
    rt::gset(n::G_PEOPLE_MALE, rt::import_from(crate::knowledge::lookup::ID, "PEOPLE_MALE")?);
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 50).clone());
    rt::gset(n::G_PLAN_ASK, rt::k(K + 51).clone());
    rt::gset(n::G__OWN_COUNT, rt::pattern(rt::k(K + 52), &V::Int(0))?);
    rt::gset(n::G__not_a_count_of_their_own, rt::def(&SIG__not_a_count_of_their_own, vec![], self::_not_a_count_of_their_own));
    rt::gset(n::G__A_DATE_ASK, rt::pattern(rt::k(K + 53 /* \\b(?:when|what date|which date|what day)\\b */), &V::Int(0))?);
    rt::gset(n::G__A_DO, rt::pattern(rt::k(K + 54), &V::Int(0))?);
    rt::gset(n::G__not_a_date_question, rt::def(&SIG__not_a_date_question, vec![], self::_not_a_date_question));
    rt::gset(n::G__WHAT_HAPPENED, rt::pattern(rt::k(K + 55), &V::Int(2))?);
    rt::gset(n::G__asks_for_ideas, rt::def(&SIG__asks_for_ideas, vec![], self::_asks_for_ideas));
    rt::gset(n::G__the_free_weekend_fits_and_is_asked, rt::def(&SIG__the_free_weekend_fits_and_is_asked, vec![], self::_the_free_weekend_fits_and_is_asked));
    rt::gset(n::G__ASKS_A_CLOCK, rt::pattern(rt::k(K + 56), &V::Int(2))?);
    rt::gset(n::G__PEOPLE, V::tuple({ let mut l246: Vec<V> = Vec::new();
    for x247 in rt::iter(&rt::add(&rt::g_checked(n::G_PEOPLE_MALE, "PEOPLE_MALE")?, &rt::g_checked(n::G_PEOPLE_FEMALE, "PEOPLE_FEMALE")?)?)? {
    let v_w = x247;
    if !!rt::contains(rt::k(K + 57), &v_w)? { continue; }
    l246.push(v_w.clone());
    }
l246 }));
    rt::gset(n::G__A_PRESENT_FOR, V::tuple({ let mut l248: Vec<V> = Vec::new();
    for x249 in rt::iter(rt::k(K + 58))? {
    let v_verb = x249;
    for x250 in rt::iter(&rt::g_checked(n::G__PEOPLE, "_PEOPLE")?)? {
    let v_who = x250;
    l248.push(rt::rem(rt::k(K + 59 /* %s my %s */), &V::tuple(vec![v_verb.clone(), v_who.clone()]))?);
    }
    }
l248 }));
    rt::gset(n::G__not_a_deed_of_their_own, rt::def(&SIG__not_a_deed_of_their_own, vec![], self::_not_a_deed_of_their_own));
    rt::gset(n::G__DECLUTTER_ASK, rt::k(K + 60).clone());
    rt::gset(n::G__DECLUTTER_ROOM, rt::k(K + 61).clone());
    rt::gset(n::G__DECLUTTER_STUFF, rt::k(K + 62).clone());
    rt::gset(n::G__BARE_RID, rt::pattern(rt::k(K + 63 /* \\bget rid of\\s*(?:$|[.?!]) */), &V::Int(0))?);
    rt::gset(n::G__JOB_NAMED, rt::k(K + 64).clone());
    rt::gset(n::G__TOO_MUCH, rt::pattern(rt::k(K + 65), &V::Int(0))?);
    rt::gset(n::G__declutter_fits, rt::def(&SIG__declutter_fits, vec![], self::_declutter_fits));
    rt::gset(n::G__WEDDING_PAPERS, rt::k(K + 66).clone());
    rt::gset(n::G__WEDDING_ASK, rt::k(K + 67).clone());
    rt::gset(n::G__WEDDING_COUNT, rt::pattern(rt::k(K + 68), &V::Int(0))?);
    rt::gset(n::G__WEDDING_WHEN, rt::k(K + 69).clone());
    rt::gset(n::G__WEDDING_GUESTS, rt::k(K + 70).clone());
    rt::gset(n::G__WEDDING_LEAD_TIME, rt::k(K + 71).clone());
    rt::gset(n::G__WEDDING_MONEY, rt::k(K + 72).clone());
    rt::gset(n::G_VAGUE_TOPICS, rt::k(K + 73).clone());
    rt::gset(n::G_TRY_ONCE_ASK, rt::k(K + 74).clone());
    rt::gset(n::G_TRY_ONCE, rt::k(K + 75).clone());
    rt::gset(n::G_TRY_ONCE_MORE, rt::k(K + 76).clone());
    rt::gset(n::G__try_once, rt::def(&SIG__try_once, vec![], self::_try_once));
    rt::gset(n::G__try_once_more, rt::def(&SIG__try_once_more, vec![], self::_try_once_more));
    rt::gset(n::G__wedding_plan, rt::def(&SIG__wedding_plan, vec![], self::_wedding_plan));
    rt::gset(n::G_FREE_TIME, rt::k(K + 77).clone());
    rt::gset(n::G_FREE_TIME_ASK, rt::k(K + 78).clone());
    rt::gset(n::G_DAY_PLAN, rt::k(K + 79).clone());
    rt::gset(n::G_DAY_OFF_PLAN, rt::k(K + 80).clone());
    rt::gset(n::G__THE_EVENING, rt::k(K + 81).clone());
    rt::gset(n::G_EVENING_PLAN, rt::k(K + 82).clone());
    rt::gset(n::G_WEEKEND_PLAN, rt::k(K + 83).clone());
    rt::gset(n::G_WEEK_OFF, rt::k(K + 84).clone());
    rt::gset(n::G_WEEK_PLAN, rt::k(K + 85).clone());
    rt::gset(n::G_SUMMER_WEEK, rt::k(K + 86).clone());
    rt::gset(n::G_WINTER_WEEK, rt::k(K + 87).clone());
    rt::gset(n::G_WEEK_PLAN_SKINT, rt::k(K + 88).clone());
    rt::gset(n::G_FREE_WEEKEND, rt::k(K + 89).clone());
    rt::gset(n::G_MEDICINE_NEEDS_A_REASON, rt::k(K + 90).clone());
    rt::gset(n::G__AN_IDEA_ASKED_FOR, rt::pattern(rt::k(K + 91), &V::Int(0))?);
    rt::gset(n::G__SWALLOWED_THING, rt::k(K + 92).clone());
    rt::gset(n::G__SWALLOWED, rt::k(K + 93).clone());
    rt::gset(n::G__BRING_IT, rt::k(K + 94).clone());
    rt::gset(n::G__OWN_ACTIVITY, rt::k(K + 95).clone());
    rt::gset(n::G__THE_WORLD, rt::k(K + 96).clone());
    rt::gset(n::G__ASKS_THE_WORLD, rt::pattern(rt::k(K + 97), &V::Int(2))?);
    rt::gset(n::G__asks_about_the_world, rt::def(&SIG__asks_about_the_world, vec![], self::_asks_about_the_world));
    rt::gset(n::G__said_words, rt::def(&SIG__said_words, vec![], self::_said_words));
    rt::gset(n::G__said_now, rt::def(&SIG__said_now, vec![], self::_said_now));
    rt::gset(n::G__A_MOVE_TO_PLAN, rt::pattern(rt::k(K + 98), &V::Int(2))?);
    rt::gset(n::G__A_MOVE_ELSEWHERE, rt::pattern(rt::k(K + 99), &V::Int(2))?);
    rt::gset(n::G__a_household_move, rt::def(&SIG__a_household_move, vec![], self::_a_household_move));
    rt::gset(n::G__HOME_IN_THE_LINE, rt::pattern(rt::k(K + 100), &V::Int(2))?);
    rt::gset(n::G__a_household_move_or_a_named_move, rt::def(&SIG__a_household_move_or_a_named_move, vec![], self::_a_household_move_or_a_named_move));
    rt::gset(n::G__TODAY_WORDS, rt::k(K + 101).clone());
    rt::gset(n::G__WEEKEND_WORDS, rt::k(K + 102).clone());
    rt::gset(n::G__a_free_weekend, rt::def(&SIG__a_free_weekend, vec![], self::_a_free_weekend));
    rt::gset(n::G__holds, rt::def(&SIG__holds, vec![], self::_holds));
    rt::gset(n::G__a_medicine_line, rt::def(&SIG__a_medicine_line, vec![], self::_a_medicine_line));
    rt::gset(n::G_FREE_TIME_TIME, rt::b(B::frozenset, &[rt::split(rt::k(K + 103))?], &[])?);
    rt::gset(n::G_FREE_TIME_WORDS, rt::bit_or(&rt::g_checked(n::G_FREE_TIME_TIME, "FREE_TIME_TIME")?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 104))?], &[])?)?);
    rt::gset(n::G_FREE_TIME_WHO, rt::b(B::frozenset, &[rt::split(rt::k(K + 105))?], &[])?);
    rt::gset(n::G_HOLIDAY_PREFIX, rt::b(B::frozenset, &[rt::split(rt::k(K + 106 /* bank public school */))?], &[])?);
    rt::gset(n::G_AT_HOME, rt::pattern(rt::k(K + 107), &V::Int(0))?);
    rt::gset(n::G_FREE_TIME_CUE, rt::pattern(rt::k(K + 108), &V::Int(2))?);
    rt::gset(n::G_A_DAY_CONDITION, rt::b(B::frozenset, &[rt::split(rt::k(K + 109))?], &[])?);
    rt::gset(n::G__a_stretch_of_time_to_fill, rt::def(&SIG__a_stretch_of_time_to_fill, vec![], self::_a_stretch_of_time_to_fill));
    rt::gset(n::G__free_weekend_fits, rt::def(&SIG__free_weekend_fits, vec![], self::_free_weekend_fits));
    rt::gset(n::G__FOR_A_RAINY_DAY, rt::pattern(rt::k(K + 110 /* \\bfor a rainy day\\b */), &V::Int(0))?);
    rt::gset(n::G__MONEY_WITH_IT, rt::pattern(rt::k(K + 111), &V::Int(0))?);
    rt::gset(n::G__a_rainy_day_is_money, rt::def(&SIG__a_rainy_day_is_money, vec![], self::_a_rainy_day_is_money));
    rt::gset(n::G_NO_MONEY, rt::k(K + 112).clone());
    rt::gset(n::G_MONEY_WORDS, rt::k(K + 113).clone());
    rt::gset(n::G__COLD, rt::pattern(rt::k(K + 114), &V::Int(0))?);
    rt::gset(n::G__COLD_WEATHER, rt::pattern(rt::k(K + 115), &V::Int(0))?);
    rt::gset(n::G__UNWELL, rt::k(K + 116).clone());
    rt::gset(n::G_NEWBORN_WEEK, rt::k(K + 117).clone());
    rt::gset(n::G__NOTE_ASK, rt::k(K + 118).clone());
    rt::gset(n::G__EVENT_AWAY, rt::k(K + 119).clone());
    rt::gset(n::G__WHERE_GO_PHRASES, rt::k(K + 120).clone());
    rt::gset(n::G__AMBIGUOUS_CITY_WORDS, rt::k(K + 121).clone());
    rt::gset(n::G__a_city_is_named, rt::def(&SIG__a_city_is_named, vec![], self::_a_city_is_named));
    rt::gset(n::G__TRIP_PHRASES, rt::k(K + 122).clone());
    rt::gset(n::G__WHEN_AWAY, rt::k(K + 123).clone());
    rt::gset(n::G__MONEY_ONLY, rt::k(K + 124).clone());
    rt::gset(n::G__GIFT_ASK, rt::k(K + 125).clone());
    rt::gset(n::G__EVENT_EVENING, rt::k(K + 126).clone());
    rt::gset(n::G__MEDIUM_NAMED, rt::k(K + 127).clone());
    rt::gset(n::G__MONTHS, rt::k(K + 128).clone());
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G__WORK_BLOCK, rt::k(K + 129).clone());
    rt::gset(n::G__TIME_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 130))?], &[])?);
    rt::gset(n::G__NO_SUBJECT, rt::b(B::frozenset, &[rt::split(rt::k(K + 131 /* things thing something anything stuff more other else */))?], &[])?);
    rt::gset(n::G__IDEA_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 132))?], &[])?);
    rt::gset(n::G__IDEAS_FOR, rt::pattern(rt::k(K + 133 /* \\bideas?\\s+(?:for|about|on)\\s+(.+) */), &V::Int(2))?);
    rt::gset(n::G__IDEAS_ASK, rt::pattern(rt::k(K + 134 /* \\bideas?\\s+(?:what|which|who|where|how|when)\\b */), &V::Int(2))?);
    rt::gset(n::G__IDEA_NONE, rt::pattern(rt::k(K + 135), &V::Int(2))?);
    rt::gset(n::G__ideas_about_a_thing, rt::def(&SIG__ideas_about_a_thing, vec![], self::_ideas_about_a_thing));
    rt::gset(n::G__A_THING_THE_PERSON_HAS, rt::k(K + 136).clone());
    rt::gset(n::G__ASKS_ABOUT_IT, rt::k(K + 137).clone());
    rt::gset(n::G__about_a_thing_the_person_has, rt::def(&SIG__about_a_thing_the_person_has, vec![], self::_about_a_thing_the_person_has));
    rt::gset(n::G__a_day_out_is_the_question, rt::def(&SIG__a_day_out_is_the_question, vec![], self::_a_day_out_is_the_question));
    rt::gset(n::G__ASKS, rt::k(K + 138).clone());
    rt::gset(n::G__SHORT_RUN, rt::pattern(rt::k(K + 139), &V::Int(0))?);
    rt::gset(n::G__PURPOSE_AFTER_RUN, rt::pattern(rt::k(K + 140), &V::Int(0))?);
    rt::gset(n::G__short_run, rt::def(&SIG__short_run, vec![], self::_short_run));
    rt::gset(n::G__REQUESTING_TIME, rt::k(K + 141).clone());
    rt::gset(n::G__FREE_BLOCK_WORDS, rt::b(B::frozenset, &[rt::k(K + 142).clone()], &[])?);
    rt::gset(n::G__ASK_WORDS, rt::b(B::frozenset, &[rt::k(K + 143).clone()], &[])?);
    rt::gset(n::G__JOB_WORDS, rt::b(B::frozenset, &[rt::k(K + 144).clone()], &[])?);
    rt::gset(n::G__COUNT_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 145))?], &[])?);
    rt::gset(n::G__NOT_THE_THING, rt::b(B::frozenset, &[rt::k(K + 146).clone()], &[])?);
    rt::gset(n::G__BLOCK_QUALIFIERS, rt::b(B::frozenset, &[rt::k(K + 147).clone()], &[])?);
    rt::gset(n::G__AT_HOME, rt::k(K + 148).clone());
    rt::gset(n::G__AT_THE_PLACE_WORDS, rt::k(K + 149).clone());
    rt::gset(n::G__FOR_THE_PLACE_WORDS, rt::k(K + 150).clone());
    rt::gset(n::G__THE_OWNER, rt::k(K + 151).clone());
    rt::gset(n::G__the_place_the_block_is_at, rt::def(&SIG__the_place_the_block_is_at, vec![V::Undef, V::Bool(false)], self::_the_place_the_block_is_at));
    rt::gset(n::G__names_the_free_block, rt::def(&SIG__names_the_free_block, vec![], self::_names_the_free_block));
    rt::gset(n::G__covered_words, rt::def(&SIG__covered_words, vec![], self::_covered_words));
    rt::gset(n::G__MUSING, rt::pattern(rt::k(K + 152), &V::Int(0))?);
    rt::gset(n::G__names_a_thing_of_its_own, rt::def(&SIG__names_a_thing_of_its_own, vec![], self::_names_a_thing_of_its_own));
    rt::gset(n::G__said_as_the_thing_it_does_not_want, rt::def(&SIG__said_as_the_thing_it_does_not_want, vec![], self::_said_as_the_thing_it_does_not_want));
    rt::gset(n::G__free_time, rt::def(&SIG__free_time, vec![], self::_free_time));
    rt::gset(n::G__BABY_GEAR, rt::k(K + 153).clone());
    rt::gset(n::G__BABY_GEAR_FAULT, rt::k(K + 154).clone());
    rt::gset(n::G__BABY_GEAR_MEND, rt::k(K + 155).clone());
    rt::gset(n::G__gear_named, rt::def(&SIG__gear_named, vec![], self::_gear_named));
    rt::gset(n::G__has_word, rt::def(&SIG__has_word, vec![], self::_has_word));
    rt::gset(n::G__a_piece_of_baby_gear, rt::def(&SIG__a_piece_of_baby_gear, vec![], self::_a_piece_of_baby_gear));
    rt::gset(n::G__words_of, rt::def(&SIG__words_of, vec![], self::_words_of));
    rt::gset(n::G__dish_for_tonight, rt::def(&SIG__dish_for_tonight, vec![], self::_dish_for_tonight));
    rt::gset(n::G__ADULT_PARTY, rt::k(K + 156).clone());
    rt::gset(n::G__KIDS_PARTY, rt::k(K + 157).clone());
    rt::gset(n::G__CHILD_AT_PARTY, rt::k(K + 158).clone());
    rt::gset(n::G__AGE_AT_PARTY, rt::pattern(rt::k(K + 159 /* \\b(\\d{1,2})(?:st|nd|rd|th)?\\b */), &V::Int(0))?);
    rt::gset(n::G__A_MILESTONE_PERSON, rt::pattern(rt::k(K + 160), &V::Int(0))?);
    rt::gset(n::G__A_CHILD_AT_A_MILESTONE, rt::pattern(rt::k(K + 161), &V::Int(0))?);
    rt::gset(n::G__A_MILESTONE_AGE, rt::pattern(rt::k(K + 162), &V::Int(0))?);
    rt::gset(n::G__A_MILESTONE_SOON, rt::pattern(rt::k(K + 163), &V::Int(0))?);
    rt::gset(n::G__A_PRESENT_ASKED, rt::pattern(rt::k(K + 164), &V::Int(0))?);
    rt::gset(n::G__MILESTONE_AGES, rt::b(B::tuple, &[rt::b(B::range, &[V::Int(1), V::Int(100)], &[])?], &[])?);
    rt::gset(n::G__MILESTONE_SAID, V::tuple({ let mut l251: Vec<V> = Vec::new();
    for x252 in rt::iter(&rt::g_checked(n::G__MILESTONE_AGES, "_MILESTONE_AGES")?)? {
    let v_years = x252;
    for x253 in rt::iter(rt::k(K + 165))? {
    let v_verb = x253;
    l251.push(rt::rem(rt::k(K + 166 /* %s %d */), &V::tuple(vec![v_verb.clone(), v_years.clone()]))?);
    }
    }
l251 }));
    rt::gset(n::G__a_milestone_said_as_an_age, rt::def(&SIG__a_milestone_said_as_an_age, vec![], self::_a_milestone_said_as_an_age));
    rt::gset(n::G__party_plan, rt::def(&SIG__party_plan, vec![], self::_party_plan));
    rt::gset(n::G__not_a_gift_ask, rt::def(&SIG__not_a_gift_ask, vec![], self::_not_a_gift_ask));
    rt::gset(n::G__not_a_gift_or_a_date, rt::def(&SIG__not_a_gift_or_a_date, vec![], self::_not_a_gift_or_a_date));
    rt::gset(n::G__KITCHEN_PLAN, rt::k(K + 167).clone());
    rt::gset(n::G__BATHROOM_PLAN, rt::k(K + 168).clone());
    rt::gset(n::G__UTILITY_PLAN, rt::k(K + 169).clone());
    rt::gset(n::G__A_PLANNED_ROOM, rt::k(K + 170).clone());
    rt::gset(n::G__a_room_plan, rt::def(&SIG__a_room_plan, vec![], self::_a_room_plan));
    Ok(())
}

fn init_2() -> R<()> {
    rt::gset(n::G_ENTRIES, V::list({ let mut i254: Vec<V> = Vec::new();
i254.push(crate::knowledge::lookup::entry(&[rt::k(K + 171 /* free-time-plan */).clone(), V::tuple(vec![rt::g_checked(n::G_FREE_TIME, "FREE_TIME")?, rt::k(K + 172).clone()]), rt::g(n::G__free_time), rt::add(rt::k(K + 173), &rt::g_checked(n::G_A_HOURS_ASK, "A_HOURS_ASK")?)?, V::Int(2), rt::g_checked(n::G_FREE_TIME_ASK, "FREE_TIME_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_stretch_of_time_to_fill), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i254.push(crate::knowledge::lookup::entry(&[rt::k(K + 174 /* move-house-plan */).clone(), rt::k(K + 175).clone(), rt::k(K + 176).clone(), rt::k(K + 177).clone(), V::Int(0), rt::g_checked(n::G_PLAN_ASK, "PLAN_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_household_move_or_a_named_move), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i254.push(crate::knowledge::lookup::entry(&[rt::k(K + 178 /* birthday-date */).clone(), rt::k(K + 179).clone(), rt::k(K + 180).clone(), rt::k(K + 181).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i254.push(crate::knowledge::lookup::entry(&[rt::k(K + 182 /* party-milestone */).clone(), V::tuple(vec![rt::g_checked(n::G__MILESTONE_SAID, "_MILESTONE_SAID")?, rt::k(K + 183).clone()]), rt::g(n::G__party_plan), rt::k(K + 184).clone(), V::Int(1), rt::g_checked(n::G_PLAN_ASK, "PLAN_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_milestone_said_as_an_age), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i254.push(crate::knowledge::lookup::entry(&[rt::k(K + 185 /* party-grownup */).clone(), rt::k(K + 186).clone(), rt::g(n::G__party_plan), V::tuple({ let mut i255: Vec<V> = Vec::new();
i255.push(rt::k(K + 187 /* annual leave */).clone());
i255.push(rt::k(K + 188 /* days leave */).clone());
i255.push(rt::k(K + 189 /* day leave */).clone());
i255.push(rt::k(K + 190 /* much leave */).clone());
i255.push(rt::k(K + 191 /* leave days */).clone());
i255.push(rt::k(K + 192 /* leave left */).clone());
i255.push(rt::k(K + 193 /* leave balance */).clone());
i255.push(rt::k(K + 194 /* leave allowance */).clone());
i255.push(rt::k(K + 195 /* leave entitlement */).clone());
i255.push(rt::k(K + 196 /* holiday entitlement */).clone());
i255.push(rt::k(K + 197 /* days off */).clone());
i255.push(rt::k(K + 198 /* annual leave entitlement */).clone());
i255.push(rt::k(K + 199 /* end a chat */).clone());
i255.push(rt::k(K + 200 /* end the chat */).clone());
i255.push(rt::k(K + 201 /* end a conversation */).clone());
i255.push(rt::k(K + 202 /* end the conversation */).clone());
i255.push(rt::k(K + 203 /* chat at a party */).clone());
i255.push(rt::k(K + 204 /* conversation at a party */).clone());
i255.push(rt::k(K + 205 /* small talk */).clone());
i255.push(rt::k(K + 206 /* stop talking */).clone());
i255.push(rt::k(K + 207 /* get out of a conversation */).clone());
i255.push(rt::k(K + 208 /* nattering */).clone());
i255.push(rt::k(K + 209 /* get out of */).clone());
i255.push(rt::k(K + 210 /* dont want to go */).clone());
i255.push(rt::k(K + 211 /* don't want to go */).clone());
i255.push(rt::k(K + 212 /* do i have to go */).clone());
i255.push(rt::k(K + 213 /* cant come */).clone());
i255.push(rt::k(K + 214 /* can't come */).clone());
i255.push(rt::k(K + 215 /* make my excuses */).clone());
i255.push(rt::k(K + 216 /* would rather not go */).clone());
i255.push(rt::k(K + 217 /* decline */).clone());
i255.push(rt::k(K + 218 /* turn down */).clone());
i255.push(rt::k(K + 219 /* say no */).clone());
i255.push(rt::k(K + 220 /* back out of */).clone());
i255.push(rt::k(K + 221 /* not going */).clone());
i255.push(rt::k(K + 222 /* kids party */).clone());
i255.push(rt::k(K + 223 /* children's party */).clone());
i255.push(rt::k(K + 224 /* childs party */).clone());
i255.push(rt::k(K + 225 /* toddler party */).clone());
i255.push(rt::k(K + 226 /* soft play */).clone());
i255.push(rt::k(K + 227 /* conversation */).clone());
i255.push(rt::k(K + 228 /* conversations */).clone());
i255.push(rt::k(K + 229 /* chat */).clone());
i255.push(rt::k(K + 230 /* excuse myself */).clone());
i255.push(rt::k(K + 231 /* cornered */).clone());
i255.push(rt::k(K + 232 /* mingle */).clone());
i255.push(rt::k(K + 233 /* mingling */).clone());
i255.push(rt::k(K + 234 /* remember */).clone());
i255.push(rt::k(K + 235 /* remembering */).clone());
i255.push(rt::k(K + 236 /* forget */).clone());
i255.push(rt::k(K + 237 /* forgetting */).clone());
i255.push(rt::k(K + 238 /* forgot */).clone());
i255.push(rt::k(K + 239 /* keep track */).clone());
i255.push(rt::k(K + 240 /* track of */).clone());
i255.push(rt::k(K + 241 /* reminder */).clone());
i255.push(rt::k(K + 242 /* reminders */).clone());
i255.push(rt::k(K + 243 /* calendar */).clone());
i255.push(rt::k(K + 244 /* diary */).clone());
i255.push(rt::k(K + 245 /* list of birthdays */).clone());
i255.push(rt::k(K + 246 /* playcentre */).clone());
i255.push(rt::k(K + 247 /* kids */).clone());
i255.push(rt::k(K + 248 /* kid */).clone());
i255.push(rt::k(K + 249 /* child */).clone());
i255.push(rt::k(K + 250 /* children */).clone());
i255.push(rt::k(K + 251 /* year old */).clone());
i255.push(rt::k(K + 252 /* years old */).clone());
i255.push(rt::k(K + 253 /* 5th */).clone());
i255.push(rt::k(K + 254 /* 6th */).clone());
i255.push(rt::k(K + 255 /* 7th */).clone());
i255.push(rt::k(K + 256 /* 8th */).clone());
i255.push(rt::k(K + 257 /* 9th */).clone());
i255.push(rt::k(K + 258 /* 10th */).clone());
i255.push(rt::k(K + 259 /* 11th */).clone());
i255.push(rt::k(K + 260 /* 12th */).clone());
i255.push(rt::k(K + 261 /* toddler */).clone());
i255.push(rt::k(K + 262 /* toddlers */).clone());
i255.push(rt::k(K + 263 /* nursery */).clone());
i255.push(rt::k(K + 264 /* school */).clone());
i255.push(rt::k(K + 265 /* dinner party */).clone());
i255.push(rt::k(K + 266 /* buffet for */).clone());
i255.push(rt::k(K + 267 /* people coming over */).clone());
i255.push(rt::k(K + 268 /* christmas party */).clone());
i255.push(rt::k(K + 269 /* office party */).clone());
i255.push(rt::k(K + 270 /* political */).clone());
i255.push(rt::k(K + 271 /* party wall */).clone());
i255.push(rt::k(K + 272 /* hen do */).clone());
i255.push(rt::k(K + 273 /* stag do */).clone());
i255.push(rt::k(K + 274 /* wedding */).clone());
i255.push(rt::k(K + 275 /* baby shower */).clone());
i255.push(rt::k(K + 276 /* christening */).clone());
i255.push(rt::k(K + 277 /* present */).clone());
i255.push(rt::k(K + 278 /* presents */).clone());
i255.push(rt::k(K + 279 /* gift */).clone());
i255.push(rt::k(K + 280 /* gifts */).clone());
i255.push(rt::k(K + 281 /* buy */).clone());
i255.push(rt::k(K + 282 /* buying */).clone());
i255.push(rt::k(K + 283 /* bought */).clone());
i255.push(rt::k(K + 284 /* get her */).clone());
i255.push(rt::k(K + 285 /* get him */).clone());
i255.push(rt::k(K + 286 /* get my */).clone());
i255.push(rt::k(K + 287 /* get our */).clone());
i255.push(rt::k(K + 288 /* card */).clone());
i255.push(rt::k(K + 289 /* cards */).clone());
i255.push(rt::k(K + 290 /* what to write */).clone());
i255.push(rt::k(K + 291 /* wear */).clone());
i255.push(rt::k(K + 292 /* wearing */).clone());
i255.push(rt::k(K + 293 /* put on */).clone());
i255.push(rt::k(K + 294 /* putting on */).clone());
i255.push(rt::k(K + 295 /* dress */).clone());
i255.push(rt::k(K + 296 /* dress code */).clone());
i255.push(rt::k(K + 297 /* outfit */).clone());
i255.push(rt::k(K + 298 /* outfits */).clone());
i255.push(rt::k(K + 299 /* shoes */).clone());
i255.push(rt::k(K + 300 /* what to get */).clone());
i255.push(rt::g_checked(n::G__A_PRESENT_FOR, "_A_PRESENT_FOR")?);
i255.push(rt::k(K + 301 /* what should i write */).clone());
i255.push(rt::k(K + 302 /* what do i write */).clone());
i255.push(rt::k(K + 303 /* write in */).clone());
i255.push(rt::k(K + 304 /* writing in */).clone());
i255.push(rt::k(K + 305 /* message */).clone());
i255.push(rt::k(K + 306 /* messages */).clone());
i255.push(rt::k(K + 307 /* verse */).clone());
i255.push(rt::k(K + 308 /* verses */).clone());
i255.push(rt::k(K + 309 /* poem */).clone());
i255.push(rt::k(K + 310 /* poems */).clone());
i255.push(rt::k(K + 311 /* wishes */).clone());
i255.push(rt::k(K + 312 /* what to say */).clone());
i255.push(rt::k(K + 313 /* what do i say */).clone());
i255.push(rt::k(K + 314 /* say goodbye */).clone());
i255.push(rt::k(K + 315 /* say goodbyes */).clone());
i255.push(rt::k(K + 316 /* goodbye */).clone());
i255.push(rt::k(K + 317 /* goodbyes */).clone());
i255.push(rt::k(K + 318 /* say bye */).clone());
i255.push(rt::k(K + 319 /* leave the party */).clone());
i255.push(rt::k(K + 320 /* leave a party */).clone());
i255.push(rt::k(K + 321 /* leaving the party */).clone());
i255.push(rt::k(K + 322 /* leaving a party */).clone());
i255.push(rt::k(K + 323 /* leave early */).clone());
i255.push(rt::k(K + 324 /* leaving early */).clone());
i255.push(rt::k(K + 325 /* slip away */).clone());
i255.push(rt::k(K + 326 /* say my goodbyes */).clone());
i255.push(rt::k(K + 327 /* head off */).clone());
i255.push(rt::k(K + 215 /* make my excuses */).clone());
i255.push(rt::k(K + 328 /* when to leave */).clone());
i255.push(rt::k(K + 329 /* how do i leave */).clone());
i255.push(rt::k(K + 330 /* what should i cook */).clone());
i255.push(rt::k(K + 331 /* what to cook */).clone());
i255.push(rt::k(K + 332 /* what should i make */).clone());
i255.push(rt::k(K + 333 /* what food should i */).clone());
i255.push(rt::k(K + 334 /* what can i cook */).clone());
i255.push(rt::k(K + 335 /* what can i make */).clone());
i255.push(rt::k(K + 336 /* what should i serve */).clone());
i255.push(rt::k(K + 337 /* what to make */).clone());
i255.push(rt::k(K + 338 /* what shall i cook */).clone());
i255.push(rt::k(K + 339 /* what do i cook */).clone());
i255.push(rt::k(K + 288 /* card */).clone());
i255.push(rt::k(K + 289 /* cards */).clone());
i255.push(rt::k(K + 303 /* write in */).clone());
i255.push(rt::k(K + 340 /* write on */).clone());
i255.push(rt::k(K + 290 /* what to write */).clone());
i255.push(rt::k(K + 301 /* what should i write */).clone());
i255.push(rt::k(K + 341 /* message in */).clone());
i255.push(rt::k(K + 342 /* note in */).clone());
i255.push(rt::k(K + 343 /* sign the */).clone());
i255.push(rt::k(K + 344 /* buy my */).clone());
i255.push(rt::k(K + 345 /* get a */).clone());
i255.push(rt::k(K + 346 /* buy a */).clone());
i255.push(rt::k(K + 347 /* get for */).clone());
i255.push(rt::k(K + 348 /* buy for */).clone());
i255.push(rt::k(K + 349 /* what should i get */).clone());
i255.push(rt::k(K + 350 /* what do i get */).clone());
i255.push(rt::k(K + 351 /* what can i get */).clone());
i255.push(rt::k(K + 352 /* what shall i get */).clone());
i255.push(rt::k(K + 353 /* what could i get */).clone());
i255.push(rt::k(K + 354 /* what would i get */).clone());
i255.push(rt::k(K + 355 /* get them */).clone());
i255.push(rt::k(K + 356 /* give them */).clone());
i255.push(rt::k(K + 357 /* something for */).clone());
i255.push(rt::k(K + 358 /* present for */).clone());
i255.push(rt::k(K + 359 /* gift for */).clone());
i255.push(rt::k(K + 360 /* game */).clone());
i255.push(rt::k(K + 361 /* games */).clone());
i255.push(rt::k(K + 362 /* board game */).clone());
i255.push(rt::k(K + 363 /* board games */).clone());
i255.push(rt::k(K + 364 /* party game */).clone());
i255.push(rt::k(K + 365 /* party games */).clone());
i255.push(rt::k(K + 366 /* what should we play */).clone());
i255.push(rt::k(K + 367 /* something to play */).clone());
i255.push(rt::k(K + 368 /* quiz */).clone());
i255.push(rt::k(K + 369 /* games night */).clone()); i255 }), V::Int(1), rt::g_checked(n::G_PLAN_ASK, "PLAN_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["u"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_u = a[0].clone();
    Ok({ let o256 = self::_not_a_gift_or_a_date(&[v_u.clone()])?; if !rt::truthy(&o256) { o256 } else { self::_not_a_deed_of_their_own(&[v_u.clone()])? } })
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i254.push(crate::knowledge::lookup::entry(&[rt::k(K + 370 /* party-kids */).clone(), rt::k(K + 371).clone(), rt::g_checked(n::G__KIDS_PARTY, "_KIDS_PARTY")?, rt::k(K + 372).clone(), V::Int(0), rt::g_checked(n::G_PLAN_ASK, "PLAN_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_a_count_of_their_own), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i254.push(crate::knowledge::lookup::entry(&[rt::k(K + 373 /* wedding-plan */).clone(), rt::k(K + 374).clone(), rt::g(n::G__wedding_plan), rt::k(K + 375).clone(), V::Int(1), rt::add(&rt::add(&rt::g_checked(n::G_PLAN_ASK, "PLAN_ASK")?, &rt::g_checked(n::G__WEDDING_ASK, "_WEDDING_ASK")?)?, rt::k(K + 376))?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i254.push(crate::knowledge::lookup::entry(&[rt::k(K + 377 /* wedding-food */).clone(), rt::k(K + 378).clone(), rt::k(K + 379).clone(), rt::k(K + 380).clone(), V::Int(2), rt::add(&rt::g_checked(n::G_PLAN_ASK, "PLAN_ASK")?, rt::k(K + 381))?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i254.push(crate::knowledge::lookup::entry(&[rt::k(K + 382 /* wedding-timings */).clone(), rt::k(K + 383).clone(), rt::k(K + 384).clone(), rt::k(K + 385).clone(), V::Int(1), rt::add(&rt::g_checked(n::G_PLAN_ASK, "PLAN_ASK")?, rt::k(K + 386))?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i254.push(crate::knowledge::lookup::entry(&[rt::k(K + 387 /* renovation-plan */).clone(), rt::k(K + 388).clone(), rt::k(K + 389).clone(), rt::k(K + 390).clone(), V::Int(0), rt::g_checked(n::G_PLAN_ASK, "PLAN_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i254.push(crate::knowledge::lookup::entry(&[rt::k(K + 391 /* room-plan */).clone(), rt::k(K + 392).clone(), rt::g(n::G__a_room_plan), rt::k(K + 393).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i254.push(crate::knowledge::lookup::entry(&[rt::k(K + 394 /* baby-plan */).clone(), rt::k(K + 395).clone(), rt::k(K + 396).clone(), rt::k(K + 397).clone(), V::Int(0), rt::g_checked(n::G_PLAN_ASK, "PLAN_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i254.push(crate::knowledge::lookup::entry(&[rt::k(K + 398 /* baby-gear */).clone(), rt::k(K + 399).clone(), rt::g(n::G__a_piece_of_baby_gear), rt::k(K + 400).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i254.push(crate::knowledge::lookup::entry(&[rt::k(K + 401 /* pram-buy */).clone(), rt::k(K + 402).clone(), rt::k(K + 403).clone(), rt::k(K + 404).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i254.push(crate::knowledge::lookup::entry(&[rt::k(K + 405 /* holiday-countdown */).clone(), rt::k(K + 406).clone(), rt::k(K + 407).clone(), rt::k(K + 408).clone(), V::Int(0), rt::g_checked(n::G_PLAN_ASK, "PLAN_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i254.push(crate::knowledge::lookup::entry(&[rt::k(K + 409 /* declutter-plan */).clone(), rt::k(K + 410).clone(), rt::k(K + 411).clone(), rt::k(K + 412).clone(), V::Int(0), rt::add(&rt::g_checked(n::G_PLAN_ASK, "PLAN_ASK")?, &rt::g_checked(n::G__DECLUTTER_ASK, "_DECLUTTER_ASK")?)?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__declutter_fits), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i254.push(crate::knowledge::lookup::entry(&[rt::k(K + 413 /* weekend-ideas */).clone(), rt::k(K + 414).clone(), rt::g(n::G__a_free_weekend), rt::add(&rt::add(rt::k(K + 415), &rt::g_checked(n::G_A_WEATHER_ASK, "A_WEATHER_ASK")?)?, &rt::g_checked(n::G_A_HOURS_ASK, "A_HOURS_ASK")?)?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["reading"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    Ok({ let o257 = self::_the_free_weekend_fits_and_is_asked(&[v_reading.clone()])?; if !rt::truthy(&o257) { o257 } else { self::_a_stretch_of_time_to_fill(&[v_reading.clone()])? } })
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i254.push(crate::knowledge::lookup::entry(&[rt::k(K + 416 /* hosting-food */).clone(), rt::k(K + 417).clone(), rt::k(K + 418).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::g_checked(n::G_PLAN_ASK, "PLAN_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i254.push(crate::knowledge::lookup::entry(&[rt::k(K + 419 /* late-guests */).clone(), rt::k(K + 420).clone(), rt::k(K + 421).clone(), rt::k(K + 422).clone(), V::Int(10), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i254.push(crate::knowledge::lookup::entry(&[rt::k(K + 423 /* christmas-plan */).clone(), rt::k(K + 424).clone(), rt::k(K + 425).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::g_checked(n::G_PLAN_ASK, "PLAN_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i254.push(crate::knowledge::lookup::entry(&[rt::k(K + 426 /* road-trip-plan */).clone(), rt::k(K + 427).clone(), rt::k(K + 428).clone(), rt::k(K + 429).clone(), V::Int(0), rt::g_checked(n::G_PLAN_ASK, "PLAN_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i254.push(crate::knowledge::lookup::entry(&[rt::k(K + 430 /* week-plan */).clone(), rt::k(K + 431).clone(), rt::k(K + 432).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::g_checked(n::G_PLAN_ASK, "PLAN_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i254.push(crate::knowledge::lookup::entry(&[rt::k(K + 433 /* food-shop-waste */).clone(), rt::k(K + 434).clone(), rt::k(K + 435).clone(), rt::k(K + 436).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i254.push(crate::knowledge::lookup::entry(&[rt::k(K + 437 /* saving-plan */).clone(), rt::k(K + 438).clone(), rt::k(K + 439).clone(), rt::k(K + 440).clone(), V::Int(0), rt::k(K + 441).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_rainy_day_is_money), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i254.push(crate::knowledge::lookup::entry(&[rt::k(K + 442 /* out-of-a-rut */).clone(), rt::k(K + 443).clone(), rt::k(K + 444).clone(), rt::k(K + 445).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i254.push(crate::knowledge::lookup::entry(&[rt::k(K + 446 /* new-year-resolution */).clone(), rt::k(K + 447).clone(), rt::k(K + 448).clone(), rt::k(K + 449).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i254.push(crate::knowledge::lookup::entry(&[rt::k(K + 450 /* how-to-set-a-goal */).clone(), rt::k(K + 451).clone(), rt::k(K + 452).clone(), rt::k(K + 453).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i254.push(crate::knowledge::lookup::entry(&[rt::k(K + 454 /* what-to-do-with-my-life */).clone(), rt::k(K + 455).clone(), rt::k(K + 456).clone(), rt::k(K + 457).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i254.push(crate::knowledge::lookup::entry(&[rt::k(K + 458 /* free-day-out */).clone(), rt::k(K + 459).clone(), rt::k(K + 460).clone(), rt::k(K + 461).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i254.push(crate::knowledge::lookup::entry(&[rt::k(K + 462 /* cheap-things-to-do */).clone(), rt::k(K + 463).clone(), rt::k(K + 464).clone(), rt::k(K + 465).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["reading"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    Ok({ let o258 = self::_a_day_out_is_the_question(&[v_reading.clone()])?; if !rt::truthy(&o258) { o258 } else { self::_a_stretch_of_time_to_fill(&[v_reading.clone()])? } })
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i254.push(crate::knowledge::lookup::entry(&[rt::k(K + 466 /* dish-for-tonight */).clone(), V::tuple(vec![V::tuple({ let mut l259: Vec<V> = Vec::new();
    for x260 in rt::iter(&rt::g_checked(n::G_RECIPES, "RECIPES")?)? {
    let u261 = rt::unpack(&x260, 4)?;
    let v_aliases = u261[0].clone();
    let v__keys = u261[1].clone();
    let v__body = u261[2].clone();
    let v__avoid = u261[3].clone();
    for x262 in rt::iter(&v_aliases)? {
    let v_alias = x262;
    l259.push(v_alias.clone());
    }
    }
l259 }), rt::k(K + 467).clone(), rt::k(K + 468).clone()]), rt::g(n::G__dish_for_tonight), rt::add(rt::k(K + 469), &rt::g_checked(n::G_ANNOUNCED_DISH, "ANNOUNCED_DISH")?)?, V::Int(-3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i254.push(crate::knowledge::lookup::entry(&[rt::k(K + 470 /* try-once */).clone(), V::tuple(vec![rt::k(K + 471).clone(), rt::g_checked(n::G_TRY_ONCE_ASK, "TRY_ONCE_ASK")?]), rt::g(n::G__try_once), rt::k(K + 472).clone(), V::Int(6), rt::k(K + 473).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i254.push(crate::knowledge::lookup::entry(&[rt::k(K + 474 /* try-once-more */).clone(), rt::g_checked(n::G_TRY_ONCE_MORE, "TRY_ONCE_MORE")?, rt::g(n::G__try_once_more), rt::k(K + 475).clone(), V::Int(4), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?); i254 }));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    init_1()?;
    init_2()?;
    Ok(())
}
