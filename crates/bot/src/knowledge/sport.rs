//! Generated from `bot/knowledge/sport.py` by tools/py2rs.py.
//!
//! Sport: the rules people look up, coaching a kids' team, and getting started again.
//!
//! Data only, on the merged `lookup.entry` contract: one entry per thing people ask, keyed by
//! the words that identify it (offside, a cricket wicket, coaching under-8s) and phrased the
//! way someone who plays would explain it — plainly, with the detail that actually confuses
//! people, and no rule-book quoting.
//!
//! Rules entries answer the question asked and then give the one exception that people trip
//! over ("not offside from a throw-in"), because that is the bit the person is really stuck on.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 267;
const K: u32 = 47187;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 21389;
    pub const G_A_HOUSE_WARMING_UP: u32 = 21390;
    pub const G_A_WEATHER_ASK: u32 = 21391;
    pub const G_PRESENT_ASK: u32 = 21392;
    pub const G_entry: u32 = 21393;
    pub const G_ANSWERS: u32 = 21394;
    pub const G__not_a_line_about_a_box: u32 = 21395;
    pub const G__not_a_timetable_that_runs: u32 = 21396;
    pub const G_WORLD_CUP: u32 = 21397;
    pub const G__PLAN_5K: u32 = 21398;
    pub const G__PLAN_10K: u32 = 21399;
    pub const G__TIME_MARATHON: u32 = 21400;
    pub const G__PLAN_HALF: u32 = 21401;
    pub const G__TIME_5K: u32 = 21402;
    pub const G__TIME_10K: u32 = 21403;
    pub const G__TIME_HALF: u32 = 21404;
    pub const G__RACES: u32 = 21405;
    pub const G__PLAN_WORDS: u32 = 21406;
    pub const G__PLAN_ASK: u32 = 21407;
    pub const G__PLAN_AVOID: u32 = 21408;
    pub const G__TIME_WORDS: u32 = 21409;
    pub const G__TIME_AVOID: u32 = 21410;
    pub const G__RACE_MODE_AVOID: u32 = 21411;
    pub const G__HALF_AVOID: u32 = 21412;
    pub const G__CLOCK_HALF: u32 = 21413;
    pub const G__SAID: u32 = 21414;
    pub const G__GOLF_SAID: u32 = 21415;
    pub const G__GOGGLES_FIX: u32 = 21416;
    pub const G__GOGGLES_REASON: u32 = 21417;
    pub const G__SWIMMING_WORDS: u32 = 21418;
    pub const G_the_goggles_are_for_swimming: u32 = 21419;
    pub const G__goggles_fog: u32 = 21420;
    pub const G__a_put_is_not_a_putt: u32 = 21421;
    pub const G__a_clock_half_is_not_the_race: u32 = 21422;
    pub const G__HALF_DISTANCE: u32 = 21423;
    pub const G__LONGER_AVOID: u32 = 21424;
    pub const G__RACE_ENTRIES: u32 = 21425;
    pub const G__NOISY: u32 = 21426;
    pub const G__HURTS: u32 = 21427;
    pub const G__KNEE_PAIN: u32 = 21428;
    pub const G__KNEE_NOISY: u32 = 21429;
    pub const G__win_years: u32 = 21430;
    pub const G_WIN_YEARS: u32 = 21431;
    pub const G__listed: u32 = 21432;
    pub const G__world_cup: u32 = 21433;
    pub const G__NOT: u32 = 21434;
    pub const G__noisy_knee: u32 = 21435;
    pub const G__PROTEIN_TRAINING: u32 = 21436;
    pub const G__protein: u32 = 21437;
    pub const G__CALF_STRETCH: u32 = 21438;
    pub const G__HAMSTRING_STRETCH: u32 = 21439;
    pub const G__QUAD_STRETCH: u32 = 21440;
    pub const G__WHOLE_LEG_STRETCH: u32 = 21441;
    pub const G__stretch: u32 = 21442;
    pub const G__REPORTED: u32 = 21443;
    pub const G__RESULTS_REPLY: u32 = 21444;
    pub const G__YEAR: u32 = 21445;
    pub const G__CUPS: u32 = 21446;
    pub const G__LEAGUES: u32 = 21447;
    pub const G__LEAGUE_AND_CUP: u32 = 21448;
    pub const G__league_and_cup: u32 = 21449;
    pub const G__cant_see_the_score: u32 = 21450;
    pub const G__BATTING_WORDS: u32 = 21451;
    pub const G__BOWLING_WORDS: u32 = 21452;
    pub const G__BASKETBALL_DRIBBLE_WORDS: u32 = 21453;
    pub const G__basketball_better: u32 = 21454;
    pub const G__A_BAT_WORD: u32 = 21455;
    pub const G__ABOUT_THE_GAME: u32 = 21456;
    pub const G__not_the_coach_of_a_team: u32 = 21457;
    pub const G__a_bat_that_is_not_the_game: u32 = 21458;
    pub const G__the_game_and_not_another: u32 = 21459;
    pub const G__not_another_bowl_game: u32 = 21460;
    pub const G__BOWL_WORDS: u32 = 21461;
    pub const G__CRICKET_WORDS: u32 = 21462;
    pub const G__cricket_better: u32 = 21463;
    pub const G__STUDY_WORDS: u32 = 21464;
    pub const G__not_a_study_line: u32 = 21465;
    pub const G__football_boots: u32 = 21466;
    pub const G__ASKED_AFTER: u32 = 21467;
    pub const G_GROUNDS: u32 = 21468;
    pub const G__ground_size: u32 = 21469;
    pub const G__WOUND_WORDS: u32 = 21470;
    pub const G__not_a_stitch_in_a_wound: u32 = 21471;
    pub const G__A_SHORTER_RACE: u32 = 21472;
    pub const G__THE_FULL_RACE: u32 = 21473;
    pub const G__COMPARED: u32 = 21474;
    pub const G__a_shorter_race_is_the_question: u32 = 21475;
    pub const G__half_is_not_the_question: u32 = 21476;
    pub const G__MARATHON_COMPARED: u32 = 21477;
    pub const G__the_half_is_named: u32 = 21478;
    pub const G__RACE_COMPARED_CARD: u32 = 21479;
    pub const G__A_SHORTER_RACE_CARD: u32 = 21480;
    pub const G__RECOVERY_BY_DISTANCE: u32 = 21481;
    pub const G__RECOVERY_LOOKBACK: u32 = 21482;
    pub const G__a_distance_is_named: u32 = 21483;
    pub const G__recovery_time: u32 = 21484;
    pub const G__a_circle_throw: u32 = 21485;
    pub const G__A_CARD_WORDS: u32 = 21486;
    pub const G__a_card_is_named: u32 = 21487;
    pub const G__A_BLOCK_IN_THE_WATER: u32 = 21488;
    pub const G__a_block_in_the_water: u32 = 21489;
    pub const G__A_GAME_WORD: u32 = 21490;
    pub const G__A_GOLF_WORD: u32 = 21491;
    pub const G__SHORT_GAME_JARGON: u32 = 21492;
    pub const G__A_PLAY_ASK: u32 = 21493;
    pub const G__a_short_game_to_play: u32 = 21494;
    pub const G__says: u32 = 21495;
    pub const G__WET_MATCH_PLAYING: u32 = 21496;
    pub const G__WET_MATCH_WATCHING: u32 = 21497;
    pub const G__WET_MATCH_WEATHER: u32 = 21498;
    pub const G__WET_MATCH_WEAR: u32 = 21499;
    pub const G__WET_MATCH_SPORT: u32 = 21500;
    pub const G__WET_MATCH_WATCHING_WORDS: u32 = 21501;
    pub const G__WET_MATCH_I_PLAY: u32 = 21502;
    pub const G__WET_MATCH_PLAYS: u32 = 21503;
    pub const G__WET_MATCH_NOT: u32 = 21504;
    pub const G__a_wet_match: u32 = 21505;
    pub const G__kit_for_a_wet_match: u32 = 21506;
    pub const G__GYM_KIT_WORDS: u32 = 21507;
    pub const G__GYM_INDUCTION_KIT: u32 = 21508;
    pub const G__GYM_INDUCTION: u32 = 21509;
    pub const G__the_gym_induction: u32 = 21510;
    pub const G_ENTRIES: u32 = 21511;
    pub const G__RACE_WORDS: u32 = 21512;
    pub const G__MATCH_WORDS: u32 = 21513;
    pub const G__GIG_WORDS: u32 = 21514;
    pub const G__FIREWORK_WORDS: u32 = 21515;
    pub const G__EVENT_START: u32 = 21516;
    pub const G__EVENT_START_GENERIC: u32 = 21517;
    pub const G__event_start: u32 = 21518;
    pub const G__BALL_ASK: u32 = 21519;
}


/// False when the line the person typed names a cardboard box, not the sport.
///
/// Used as the `start-boxing` guard. "boxing" and "boxes" share the loose form "box" in
/// lookup's word forms, so an `avoid` entry cannot tell them apart: "boxes" in the avoid list
/// reduces to the same "box" the key matched, and the row stood down on its own question
/// ("how do i start boxing" became a shrug). The words the person typed are what separate the
/// two senses, so the guard reads those: a box or a carton with no boxing word beside it is a
/// container, and the row has nothing to say about it.
///
///     how do i get rid of boxes     -> container (a moving answer)
///     how do i open boxes           -> container
///     how do i lift heavy boxes     -> container
///     how do i start boxing         -> the sport: answered here
///     how do i wrap my hands for boxing -> the sport
pub fn _not_a_line_about_a_box(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_text = V::Undef;
    v_said = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_text = rt::lower(&rt::str(&{ let o3 = rt::get(&v_said, rt::k(K + 2 /* text */))?; if rt::truthy(&o3) { o3 } else { { let o2 = rt::get(&v_said, rt::k(K + 1 /* clean */))?; if rt::truthy(&o2) { o2 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    if !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 3 /* \\bbox(es)?\\b|\\bcartons?\\b|\\bcardboard\\b */).clone(), v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 4).clone(), v_text.clone()], &[])?)));
}
static SIG__not_a_line_about_a_box: rt::Sig = rt::Sig { name: "_not_a_line_about_a_box", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the line is a bus or a train service, not the exercise.
///
/// `how-often-exercise` keys the word "run" and a "how often" tail, so a timetable question -
/// "how often does the bus run", "how often do the buses run", "how often does the train run" -
/// got "Three sessions a week is the number to aim for". No word list in the row can tell the two
/// apart, because the word is the same word: the reading can (bot/understanding/topics.py gives
/// "run" beside a service noun the travel topic), so the guard reads the topic instead.
///
///     how often does the bus run      -> a service: the row stands down
///     how often do the buses run      -> a service
///     how often should i run          -> fitness: answered here
///     how often should i run to lose weight -> fitness
pub fn _not_a_timetable_that_runs(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_text = V::Undef;
    v_said = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    if !rt::eq_str(&rt::str(&{ let o5 = rt::get(&v_said, rt::k(K + 6 /* topic */))?; if rt::truthy(&o5) { o5 } else { rt::k(K + 0 /*  */).clone() } }), "geography-and-travel") {
        return Ok(V::Bool(true));
    }
    v_text = rt::lower(&rt::str(&{ let o7 = rt::get(&v_said, rt::k(K + 2 /* text */))?; if rt::truthy(&o7) { o7 } else { { let o6 = rt::get(&v_said, rt::k(K + 1 /* clean */))?; if rt::truthy(&o6) { o6 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    return Ok(V::Bool(!rt::truthy(&rt::b(B::re_search, &[rt::k(K + 7 /* \\brun(s|ning)?\\b|\\bran\\b */).clone(), v_text.clone()], &[])?)));
}
static SIG__not_a_timetable_that_runs: rt::Sig = rt::Sig { name: "_not_a_timetable_that_runs", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the goggles in the line are the ones in a pool.
///
/// "my goggles keep fogging up" is pinned to the glasses card by a test, so a bare statement
/// about goggles stays where it is: this row takes a swimming word or an explicit how or why.
pub fn the_goggles_are_for_swimming(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_said = V::Undef;
    let mut v_word = V::Undef;
    let mut v_asks = V::Undef;
    v_words = rt::b(B::set, &[{ let o8 = rt::get(&{ let o10 = v_understood.clone(); if rt::truthy(&o10) { o10 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* words */))?; if rt::truthy(&o8) { o8 } else { rt::k(K + 8).clone() } }], &[])?;
    if rt::meets(&v_words, &rt::g(n::G__SWIMMING_WORDS))? {
        return Ok(V::Bool(true));
    }
    v_said = rt::lower(&rt::add(&rt::add(&rt::add(&rt::add(&rt::str(&{ let o11 = rt::get(&{ let o13 = v_understood.clone(); if rt::truthy(&o13) { o13 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* clean */))?; if rt::truthy(&o11) { o11 } else { rt::k(K + 0 /*  */).clone() } }), rt::k(K + 10 /*   */))?, &rt::str(&{ let o14 = rt::get(&{ let o16 = v_understood.clone(); if rt::truthy(&o16) { o16 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 11 /* plain */))?; if rt::truthy(&o14) { o14 } else { rt::k(K + 0 /*  */).clone() } }))?, rt::k(K + 10 /*   */))?, &rt::str(&{ let o17 = rt::get(&{ let o19 = v_understood.clone(); if rt::truthy(&o19) { o19 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o17) { o17 } else { rt::k(K + 0 /*  */).clone() } }))?)?;
    'l21: for x20 in rt::iter(&rt::g(n::G__SWIMMING_WORDS))? {
        v_word = x20;
        if rt::contains(&v_said, &v_word)? {
            return Ok(V::Bool(true));
        }
    }
    v_asks = rt::b(B::set, &[{ let o22 = rt::get(&{ let o24 = v_understood.clone(); if rt::truthy(&o24) { o24 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 12 /* asks */))?; if rt::truthy(&o22) { o22 } else { rt::k(K + 8).clone() } }], &[])?;
    return Ok(V::Bool(rt::meets(&v_asks, &rt::const_set(rt::k(K + 13), true))?));
}
static SIG_the_goggles_are_for_swimming: rt::Sig = rt::Sig { name: "the_goggles_are_for_swimming", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _goggles_fog(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_asks = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o25 = rt::get(&{ let o27 = v_understood.clone(); if rt::truthy(&o27) { o27 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o25) { o25 } else { rt::k(K + 0 /*  */).clone() } }))?;
    v_asks = rt::b(B::set, &[{ let o28 = rt::get(&{ let o30 = v_understood.clone(); if rt::truthy(&o30) { o30 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 12 /* asks */))?; if rt::truthy(&o28) { o28 } else { rt::k(K + 8).clone() } }], &[])?;
    if (rt::contains(&v_said, rt::k(K + 14 /* why */))? || rt::contains(&v_asks, rt::k(K + 14 /* why */))?) {
        return Ok(rt::add(&rt::add(&rt::g(n::G__GOGGLES_REASON), rt::k(K + 10 /*   */))?, &rt::g(n::G__GOGGLES_FIX))?);
    }
    return Ok(rt::g(n::G__GOGGLES_FIX));
}
static SIG__goggles_fog: rt::Sig = rt::Sig { name: "_goggles_fog", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// False when the line's "put" is the everyday verb and no golf word is beside it.
///
/// "putting" is one of the golf row's second signals, and the matcher reads "put" as a form of
/// it, so "what do i put in the bathroom to stop condensation" met the row's own "stop" and was
/// answered with the aim-and-tempo card. The two words are spelled the same, so this reads what
/// else is in the line instead of the word: a golf word keeps the row, and the verb stands it
/// down. "how do i improve my putting" and "my putting is awful" are still the row's lines,
/// because "putting" is in them and "put" is not.
pub fn _a_put_is_not_a_putt(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    v_said = rt::lower(&rt::join(rt::k(K + 10 /*   */), { let mut l31: Vec<V> = Vec::new();
    for x32 in rt::iter(&rt::g(n::G__SAID))? {
    let v_key = x32;
    l31.push(rt::str(&{ let o33 = rt::get(&{ let o35 = v_understood.clone(); if rt::truthy(&o35) { o35 } else { V::dict(rt::Dict::default()) } }, &v_key)?; if rt::truthy(&o33) { o33 } else { rt::k(K + 0 /*  */).clone() } }));
    }
l31 })?)?;
    v_words = rt::split(&rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::method(&v_said, "replace", &[rt::k(K + 15 /* - */).clone(), rt::k(K + 10 /*   */).clone()], &[])?)?], &[])?)?;
    if { let mut r36 = false;
    'g36: for x37 in rt::iter(&v_words)? {
    let v_word = x37;
    if rt::contains(&rt::g(n::G__GOLF_SAID), &v_word)? { r36 = true; break 'g36; }
    }
r36 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::contains(&v_words, rt::k(K + 16 /* put */))?));
}
static SIG__a_put_is_not_a_putt: rt::Sig = rt::Sig { name: "_a_put_is_not_a_putt", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when "half" in the line is a clock hour and the race is not named at all.
///
/// A clock hour is not 13.1 miles, and it cannot be fenced off with an avoid word: the avoid
/// works on the whole line, so "i start at half 5 and ive signed up for a half marathon" lost
/// its plan as well. Naming the race is the difference, so the guard reads both.
pub fn _a_clock_half_is_not_the_race(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::join(rt::k(K + 10 /*   */), { let mut l38: Vec<V> = Vec::new();
    for x39 in rt::iter(&rt::g(n::G__SAID))? {
    let v_key = x39;
    l38.push(rt::str(&{ let o40 = rt::get(&{ let o42 = v_understood.clone(); if rt::truthy(&o42) { o42 } else { V::dict(rt::Dict::default()) } }, &v_key)?; if rt::truthy(&o40) { o40 } else { rt::k(K + 0 /*  */).clone() } }));
    }
l38 })?)?;
    v_said = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::method(&v_said, "replace", &[rt::k(K + 15 /* - */).clone(), rt::k(K + 10 /*   */).clone()], &[])?)?], &[])?;
    if rt::contains(&v_said, rt::k(K + 17 /* half marathon */))? {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!{ let mut r43 = false;
    'g43: for x44 in rt::iter(&rt::g(n::G__CLOCK_HALF))? {
    let v_hour = x44;
    if rt::contains(&{ let mut s45 = String::new(); s45.push_str(" "); rt::push_str(&mut s45, &v_said); s45.push_str(" "); V::from(s45) }, &{ let mut s46 = String::new(); s46.push_str(" "); rt::push_str(&mut s46, &v_hour); s46.push_str(" "); V::from(s46) })? { r43 = true; break 'g43; }
    }
r43 }));
}
static SIG__a_clock_half_is_not_the_race: rt::Sig = rt::Sig { name: "_a_clock_half_is_not_the_race", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _win_years(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_found = V::Undef;
    let mut v_year = V::Undef;
    let mut v_winner = V::Undef;
    let mut v__note = V::Undef;
    v_found = V::dict(rt::Dict::default());
    'l49: for x48 in rt::iter(&rt::method(&rt::g(n::G_WORLD_CUP), "items", &[], &[])?)? {
        let w50 = x48;
        let u50 = rt::unpack(&w50, 2)?;
        v_year = u50[0].clone();
        let w51 = u50[1].clone();
        let u51 = rt::unpack(&w51, 2)?;
        v_winner = u51[0].clone();
        v__note = u51[1].clone();
        let _ = rt::method(&rt::method(&v_found, "setdefault", &[rt::method(&rt::lower(&v_winner)?, "replace", &[rt::k(K + 18 /* west  */).clone(), rt::k(K + 0 /*  */).clone()], &[])?, V::list(vec![])], &[])?, "append", &[v_year.clone()], &[])?;
    }
    return Ok({ let mut d52 = rt::Dict::default();
    for x53 in rt::iter(&rt::method(&v_found, "items", &[], &[])?)? {
    let u54 = rt::unpack(&x53, 2)?;
    let v_name = u54[0].clone();
    let v_years = u54[1].clone();
    let (a52, b52) = (v_name.clone(), rt::b(B::sorted, &[v_years.clone()], &[])?);
    rt::dict_put(&mut d52, a52, b52)?;
    }
V::dict(d52) });
}
static SIG__win_years: rt::Sig = rt::Sig { name: "_win_years", params: &[], positional: 0, vararg: false, kwarg: false };

/// 1966; 1958 and 1962; 1958, 1962 and 1970.
pub fn _listed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_years = a[0].clone();
    let mut v_said = V::Undef;
    v_said = V::list({ let mut l55: Vec<V> = Vec::new();
    for x56 in rt::iter(&v_years)? {
    let v_year = x56;
    l55.push(rt::str(&v_year));
    }
l55 });
    return Ok(if rt::eq(&V::int(rt::len(&v_said)?), &V::Int(1)) { rt::index(&v_said, &V::Int(0))? } else { rt::add(&rt::add(&rt::method(rt::k(K + 19 /* ,  */), "join", &[rt::slice(&v_said, &V::None, &V::Int(-1), &V::None)?], &[])?, rt::k(K + 20 /*  and  */))?, &rt::index(&v_said, &V::Int(-1))?)? });
}
static SIG__listed: rt::Sig = rt::Sig { name: "_listed", params: &["years"], positional: 1, vararg: false, kwarg: false };

/// The winner of the year the line names, the years one country won, or the record.
pub fn _world_cup(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_years = V::Undef;
    let mut v_year = V::Undef;
    let mut v_winner = V::Undef;
    let mut v_note = V::Undef;
    let mut v_lowered = V::Undef;
    let mut v_country = V::Undef;
    let mut v_won = V::Undef;
    let mut v_how_many = V::Undef;
    v_clean = { let o57 = rt::get(&v_understood, rt::k(K + 1 /* clean */))?; if rt::truthy(&o57) { o57 } else { rt::k(K + 0 /*  */).clone() } };
    v_years = V::list({ let mut l58: Vec<V> = Vec::new();
    for x59 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 21 /* \\b(19\\d\\d|20[0-2]\\d)\\b */).clone(), v_clean.clone()], &[])?)? {
    let v_year = x59;
    l58.push(rt::b(B::int, &[v_year.clone()], &[])?);
    }
l58 });
    'l61: for x60 in rt::iter(&v_years)? {
        v_year = x60;
        if rt::contains(&rt::g(n::G_WORLD_CUP), &v_year)? {
            let w62 = rt::index(&rt::g(n::G_WORLD_CUP), &v_year)?;
            let u62 = rt::unpack(&w62, 2)?;
            v_winner = u62[0].clone();
            v_note = u62[1].clone();
            return Ok(rt::rem(rt::k(K + 22 /* In %d it was %s, %s. */), &V::tuple(vec![v_year.clone(), v_winner.clone(), v_note.clone()]))?);
        }
    }
    if rt::truthy(&v_years) {
        return Ok(rt::rem(rt::k(K + 23), &rt::index(&v_years, &V::Int(0))?)?);
    }
    v_lowered = rt::lower(&v_clean)?;
    'l64: for x63 in rt::iter(&rt::b(B::sorted, &[rt::g(n::G_WIN_YEARS)], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
        v_country = x63;
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 24 /* \\b */), &rt::b(B::re_escape, &[v_country.clone()], &[])?)?, rt::k(K + 24 /* \\b */))?, v_lowered.clone()], &[])?) {
            v_won = rt::index(&rt::g(n::G_WIN_YEARS), &v_country)?;
            v_how_many = rt::method(&{ let mut d65 = rt::Dict::default();
rt::dict_put(&mut d65, V::Int(1), rt::k(K + 25 /* once */).clone())?;
rt::dict_put(&mut d65, V::Int(2), rt::k(K + 26 /* twice */).clone())?;
rt::dict_put(&mut d65, V::Int(3), rt::k(K + 27 /* three times */).clone())?;
rt::dict_put(&mut d65, V::Int(4), rt::k(K + 28 /* four times */).clone())?;
rt::dict_put(&mut d65, V::Int(5), rt::k(K + 29 /* five times */).clone())?;
V::dict(d65) }, "get", &[V::int(rt::len(&v_won)?), rt::rem(rt::k(K + 30 /* %d times */), &V::int(rt::len(&v_won)?))?], &[])?;
            return Ok(rt::rem(rt::k(K + 31 /* %s have won the men's World Cup %s: %s. */), &V::tuple(vec![rt::method(&v_country, "title", &[], &[])?, v_how_many.clone(), self::_listed(&[v_won.clone()])?]))?);
        }
    }
    return Ok(rt::k(K + 32).clone());
}
static SIG__world_cup: rt::Sig = rt::Sig { name: "_world_cup", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A noise on its own is nothing to fix; a noise that hurts is the pain question.
pub fn _noisy_knee(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_hurts = V::Undef;
    v_words = rt::b(B::set, &[{ let o66 = rt::get(&v_understood, rt::k(K + 9 /* words */))?; if rt::truthy(&o66) { o66 } else { V::list(vec![]) } }], &[])?;
    v_hurts = V::Bool((rt::meets(&v_words, &rt::b(B::set, &[rt::g(n::G__HURTS)], &[])?)? && !rt::meets(&v_words, &rt::b(B::set, &[rt::g(n::G__NOT)], &[])?)?));
    return Ok(if rt::truthy(&v_hurts) { rt::g(n::G__KNEE_PAIN) } else { rt::g(n::G__KNEE_NOISY) });
}
static SIG__noisy_knee: rt::Sig = rt::Sig { name: "_noisy_knee", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Two different numbers: the everyday target, and the one for building muscle.
///
/// "how much protein do i need" is the maintenance figure, about 0.75g a kilo, and 55g a day is
/// the honest answer for an ordinary person. "how much protein do i need to build muscle" is a
/// training question, and the maintenance number is too low for it, so the two are said
/// separately and the one the person asked for comes first.
pub fn _protein(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::add(&rt::add(&{ let o67 = rt::get(&v_understood, rt::k(K + 1 /* clean */))?; if rt::truthy(&o67) { o67 } else { rt::k(K + 0 /*  */).clone() } }, rt::k(K + 10 /*   */))?, &{ let o68 = rt::get(&v_understood, rt::k(K + 33 /* norm_text */))?; if rt::truthy(&o68) { o68 } else { rt::k(K + 0 /*  */).clone() } })?)?;
    if { let mut r69 = false;
    'g69: for x70 in rt::iter(&rt::g(n::G__PROTEIN_TRAINING))? {
    let v_word = x70;
    if rt::contains(&v_text, &v_word)? { r69 = true; break 'g69; }
    }
r69 } {
        return Ok(rt::k(K + 34).clone());
    }
    return Ok(rt::k(K + 35).clone());
}
static SIG__protein: rt::Sig = rt::Sig { name: "_protein", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The stretch for whichever muscle the line names, asked before or after when it is.
pub fn _stretch(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_body = V::Undef;
    v_words = rt::b(B::set, &[{ let o71 = rt::get(&v_understood, rt::k(K + 9 /* words */))?; if rt::truthy(&o71) { o71 } else { rt::k(K + 8).clone() } }], &[])?;
    if rt::meets(&v_words, &rt::const_set(rt::k(K + 36), false))? {
        v_body = rt::g(n::G__HAMSTRING_STRETCH);
    } else {
        if rt::meets(&v_words, &rt::const_set(rt::k(K + 37), true))? {
            v_body = rt::g(n::G__QUAD_STRETCH);
        } else {
            if rt::meets(&v_words, &rt::const_set(rt::k(K + 38), false))? {
                v_body = rt::g(n::G__WHOLE_LEG_STRETCH);
            } else {
                v_body = rt::g(n::G__CALF_STRETCH);
            }
        }
    }
    if (rt::contains(&v_words, rt::k(K + 39 /* before */))? && rt::contains(&v_words, rt::k(K + 40 /* after */))?) {
        return Ok(rt::add(rt::k(K + 41), &v_body)?);
    }
    return Ok(v_body.clone());
}
static SIG__stretch: rt::Sig = rt::Sig { name: "_stretch", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The format answer, or nothing when the line compares two competitions of the same kind.
pub fn _league_and_cup(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_cups = V::Undef;
    let mut v_leagues = V::Undef;
    v_said = rt::lower(&rt::add(&rt::add(&rt::str(&{ let o72 = rt::get(&v_understood, rt::k(K + 1 /* clean */))?; if rt::truthy(&o72) { o72 } else { rt::k(K + 0 /*  */).clone() } }), rt::k(K + 10 /*   */))?, &rt::join(rt::k(K + 10 /*   */), { let mut l73: Vec<V> = Vec::new();
    for x74 in rt::iter(&{ let o75 = rt::get(&v_understood, rt::k(K + 9 /* words */))?; if rt::truthy(&o75) { o75 } else { V::list(vec![]) } })? {
    let v_word = x74;
    l73.push(rt::str(&v_word));
    }
l73 })?)?)?;
    v_cups = V::list({ let mut l76: Vec<V> = Vec::new();
    for x77 in rt::iter(&rt::g(n::G__CUPS))? {
    let v_name = x77;
    if !rt::contains(&v_said, &v_name)? { continue; }
    l76.push(v_name.clone());
    }
l76 });
    v_leagues = V::list({ let mut l78: Vec<V> = Vec::new();
    for x79 in rt::iter(&rt::g(n::G__LEAGUES))? {
    let v_name = x79;
    if !rt::contains(&v_said, &v_name)? { continue; }
    l78.push(v_name.clone());
    }
l78 });
    if rt::gt(&rt::add(&V::int(rt::len(&v_cups)?), &V::int(rt::len(&v_leagues)?))?, &V::Int(1))? {
        return Ok(V::None);
    }
    if rt::truthy(&v_cups) {
        return Ok(V::None);
    }
    return Ok(rt::g(n::G__LEAGUE_AND_CUP));
}
static SIG__league_and_cup: rt::Sig = rt::Sig { name: "_league_and_cup", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The honest line about a score, or nothing when the line asks about another season.
pub fn _cant_see_the_score(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::join(rt::k(K + 10 /*   */), { let mut l80: Vec<V> = Vec::new();
    for x81 in rt::iter(&{ let o82 = rt::get(&v_understood, rt::k(K + 9 /* words */))?; if rt::truthy(&o82) { o82 } else { V::list(vec![]) } })? {
    let v_word = x81;
    l80.push(rt::str(&v_word));
    }
l80 })?;
    v_said = rt::add(&rt::add(&v_said, rt::k(K + 10 /*   */))?, &rt::str(&{ let o83 = rt::get(&{ let o85 = v_understood.clone(); if rt::truthy(&o85) { o85 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* clean */))?; if rt::truthy(&o83) { o83 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if rt::truthy(&rt::method(&rt::g(n::G__YEAR), "search", &[v_said.clone()], &[])?) {
        return Ok(V::None);
    }
    return Ok(rt::g(n::G__RESULTS_REPLY));
}
static SIG__cant_see_the_score: rt::Sig = rt::Sig { name: "_cant_see_the_score", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Getting better at basketball, opening with the part the line names.
///
/// "how do i get better at dribbling a basketball" was answered with three sentences about
/// shooting, because the row only knew shooting. A line that says dribble gets the dribble.
pub fn _basketball_better(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_flat = V::Undef;
    v_words = V::set({ let mut t86 = rt::Set::default();
    for x87 in rt::iter(&{ let o88 = rt::get(&v_understood, rt::k(K + 9 /* words */))?; if rt::truthy(&o88) { o88 } else { V::list(vec![]) } })? {
    let v_word = x87;
    let y86 = rt::lower(&rt::str(&v_word))?;
    rt::set_put(&mut t86, y86)?;
    }
t86 });
    let _ = rt::method(&v_words, "update", &[rt::split(&rt::lower(&rt::str(&{ let o89 = rt::get(&{ let o91 = v_understood.clone(); if rt::truthy(&o91) { o91 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* clean */))?; if rt::truthy(&o89) { o89 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    v_flat = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o92 = rt::get(&{ let o94 = v_understood.clone(); if rt::truthy(&o94) { o94 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* clean */))?; if rt::truthy(&o92) { o92 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if { let mut r95 = false;
    'g95: for x96 in rt::iter(&rt::g(n::G__BASKETBALL_DRIBBLE_WORDS))? {
    let v_word = x96;
    if (rt::contains(&v_words, &v_word)? || (rt::contains(&v_word, rt::k(K + 10 /*   */))? && rt::contains(&v_flat, &v_word)?)) { r95 = true; break 'g95; }
    }
r95 } {
        return Ok(rt::k(K + 42).clone());
    }
    return Ok(rt::k(K + 43).clone());
}
static SIG__basketball_better: rt::Sig = rt::Sig { name: "_basketball_better", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// False when the "coach" in the line is the person who takes the session.
///
/// "how do i coach a under 9s football team" matched this row on "football team" and was told
/// which team to support. A coach is a vehicle, a sofa and a person who runs the sessions, and
/// the rest of the line says which one (bot/understanding/senses.py).
pub fn _not_the_coach_of_a_team(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_sense = V::Undef;
    v_sense = { let o98 = rt::get(&{ let o100 = v_understood.clone(); if rt::truthy(&o100) { o100 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 44 /* sense */))?; if rt::truthy(&o98) { o98 } else { V::dict(rt::Dict::default()) } };
    return Ok(V::Bool(!rt::eq_str(&rt::get(&v_sense, rt::k(K + 46 /* coach */))?, "teacher")));
}
static SIG__not_the_coach_of_a_team: rt::Sig = rt::Sig { name: "_not_the_coach_of_a_team", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the "bat" in the line is not the game the row is about.
///
/// "my bat is broken" matched this row on the single word "bat" - which folds with "batting" in
/// the first group and "batsman" in the second - and was answered with a card of batting drills
/// for a bat that is in two pieces. Nothing in the line says the game: it says a thing and that
/// the thing is broken. The reading settles the word here rather than the row guessing
/// (bot/understanding/senses.py), and an animal in the loft is the other sense of it, so a line
/// about a bat that flew in is not the game either.
pub fn _a_bat_that_is_not_the_game(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_sense = V::Undef;
    let mut v_words = V::Undef;
    v_sense = { let o102 = rt::get(&{ let o104 = v_understood.clone(); if rt::truthy(&o104) { o104 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 44 /* sense */))?; if rt::truthy(&o102) { o102 } else { V::dict(rt::Dict::default()) } };
    if rt::eq_str(&rt::get(&v_sense, rt::k(K + 48 /* bat */))?, "animal") {
        return Ok(V::Bool(false));
    }
    if rt::eq_str(&rt::get(&v_sense, rt::k(K + 48 /* bat */))?, "sport") {
        return Ok(V::Bool(true));
    }
    v_words = V::set({ let mut t105 = rt::Set::default();
    for x106 in rt::iter(&{ let o107 = rt::get(&{ let o109 = v_understood.clone(); if rt::truthy(&o109) { o109 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* words */))?; if rt::truthy(&o107) { o107 } else { rt::k(K + 8).clone() } })? {
    let v_word = x106;
    let y105 = rt::lower(&rt::str(&v_word))?;
    rt::set_put(&mut t105, y105)?;
    }
t105 });
    let _ = rt::method(&v_words, "update", &[rt::split(&rt::lower(&rt::str(&{ let o110 = rt::get(&{ let o112 = v_understood.clone(); if rt::truthy(&o112) { o112 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* clean */))?; if rt::truthy(&o110) { o110 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if !rt::meets(&v_words, &rt::g(n::G__A_BAT_WORD))? {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::meets(&v_words, &rt::g(n::G__ABOUT_THE_GAME))?));
}
static SIG__a_bat_that_is_not_the_game: rt::Sig = rt::Sig { name: "_a_bat_that_is_not_the_game", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The row's one guard: not the other bowl game, and the word is the game or the line is.
pub fn _the_game_and_not_another(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok({ let o113 = self::_not_another_bowl_game(&[v_understood.clone()])?; if !rt::truthy(&o113) { o113 } else { self::_a_bat_that_is_not_the_game(&[v_understood.clone()])? } });
}
static SIG__the_game_and_not_another: rt::Sig = rt::Sig { name: "_the_game_and_not_another", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the line says bowl and nothing else about cricket.
///
/// A bowl is in three games and more than one of them gets asked about here. "bowls" is lawn
/// bowls, "tenpin bowling" and a cracked bowling ball are the alley, and "how do i get better
/// at bowling" names no game at all - only the word "bowling" separates those from the half of
/// cricket this row is for, and "bowling" is in this row's own key, so a line with no cricket
/// word in it matched and was given the cricket card. So: if the line says bowl and no cricket
/// word is beside it, the row stands down and another card (or the honest shrug) takes it.
pub fn _not_another_bowl_game(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_words = V::Undef;
    v_text = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o117 = rt::get(&{ let o119 = v_understood.clone(); if rt::truthy(&o119) { o119 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* clean */))?; if rt::truthy(&o117) { o117 } else { rt::method(rt::k(K + 10 /*   */), "join", &[{ let o114 = rt::get(&{ let o116 = v_understood.clone(); if rt::truthy(&o116) { o116 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* words */))?; if rt::truthy(&o114) { o114 } else { V::list(vec![]) } }], &[])? } }))?)?], &[])?;
    v_words = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 50 /* [a-z0-9']+ */).clone(), v_text.clone()], &[])?], &[])?;
    if !rt::meets(&v_words, &rt::g(n::G__BOWL_WORDS))? {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r120 = false;
    'g120: for x121 in rt::iter(&rt::g(n::G__CRICKET_WORDS))? {
    let v_word = x121;
    if (rt::contains(&v_words, &v_word)? || (rt::contains(&v_word, rt::k(K + 10 /*   */))? && rt::contains(&v_text, &v_word)?)) { r120 = true; break 'g120; }
    }
r120 }));
}
static SIG__not_another_bowl_game: rt::Sig = rt::Sig { name: "_not_another_bowl_game", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Getting better at cricket, opening with the half the line actually names.
///
/// "how do i get better at cricket" names no half of the game, and batting is the one most
/// club players mean, so that is the lead. A line that says bowling gets the bowling part
/// first: "how do i improve my bowling" was answered with three sentences about batting.
pub fn _cricket_better(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_batting = V::Undef;
    let mut v_bowling = V::Undef;
    v_words = V::set({ let mut t122 = rt::Set::default();
    for x123 in rt::iter(&{ let o124 = rt::get(&v_understood, rt::k(K + 9 /* words */))?; if rt::truthy(&o124) { o124 } else { V::list(vec![]) } })? {
    let v_word = x123;
    let y122 = rt::lower(&rt::str(&v_word))?;
    rt::set_put(&mut t122, y122)?;
    }
t122 });
    let _ = rt::method(&v_words, "update", &[rt::split(&rt::lower(&rt::str(&{ let o125 = rt::get(&{ let o127 = v_understood.clone(); if rt::truthy(&o127) { o127 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* clean */))?; if rt::truthy(&o125) { o125 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    v_batting = V::Bool({ let mut r128 = false;
    'g128: for x129 in rt::iter(&rt::g(n::G__BATTING_WORDS))? {
    let v_word = x129;
    if rt::contains(&v_words, &v_word)? { r128 = true; break 'g128; }
    }
r128 });
    v_bowling = V::Bool({ let mut r130 = false;
    'g130: for x131 in rt::iter(&rt::g(n::G__BOWLING_WORDS))? {
    let v_word = x131;
    if rt::contains(&v_words, &v_word)? { r130 = true; break 'g130; }
    }
r130 });
    if (rt::truthy(&v_bowling) && !rt::truthy(&v_batting)) {
        return Ok(rt::k(K + 51).clone());
    }
    if rt::truthy(&v_batting) {
        return Ok(rt::k(K + 52).clone());
    }
    return Ok(rt::k(K + 53).clone());
}
static SIG__cricket_better: rt::Sig = rt::Sig { name: "_cricket_better", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// False when the line is about revision: a pass on the words, not on their loose forms.
pub fn _not_a_study_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    v_words = V::set({ let mut t132 = rt::Set::default();
    for x133 in rt::iter(&{ let o134 = rt::get(&v_understood, rt::k(K + 9 /* words */))?; if rt::truthy(&o134) { o134 } else { rt::k(K + 8).clone() } })? {
    let v_word = x133;
    let y132 = rt::lower(&rt::str(&v_word))?;
    rt::set_put(&mut t132, y132)?;
    }
t132 });
    return Ok(V::Bool(!rt::meets(&v_words, &rt::g(n::G__STUDY_WORDS))?));
}
static SIG__not_a_study_line: rt::Sig = rt::Sig { name: "_not_a_study_line", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The surface picks the boot; a line about fit or a new pair opens with the fit instead.
pub fn _football_boots(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_surface = V::Undef;
    let mut v_grip = V::Undef;
    let mut v_fit = V::Undef;
    let mut v_new = V::Undef;
    let mut v_where = V::Undef;
    let mut v_cheap = V::Undef;
    let mut v_when = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o136 = rt::get(&v_understood, rt::k(K + 1 /* clean */))?; if rt::truthy(&o136) { o136 } else { rt::method(rt::k(K + 10 /*   */), "join", &[{ let o135 = rt::get(&v_understood, rt::k(K + 9 /* words */))?; if rt::truthy(&o135) { o135 } else { V::list(vec![]) } }], &[])? } }))?;
    v_surface = rt::k(K + 54).clone();
    v_grip = rt::k(K + 55).clone();
    v_fit = rt::k(K + 56).clone();
    v_new = rt::k(K + 57).clone();
    v_where = rt::k(K + 58).clone();
    v_cheap = rt::k(K + 59).clone();
    v_when = rt::k(K + 60).clone();
    if { let mut r137 = false;
    'g137: for x138 in rt::iter(rt::k(K + 61))? {
    let v_word = x138;
    if rt::contains(&v_text, &v_word)? { r137 = true; break 'g137; }
    }
r137 } {
        return Ok(rt::add(&v_when, &v_surface)?);
    }
    if { let mut r139 = false;
    'g139: for x140 in rt::iter(rt::k(K + 62))? {
    let v_word = x140;
    if rt::contains(&v_text, &v_word)? { r139 = true; break 'g139; }
    }
r139 } {
        return Ok(rt::add(&rt::add(&rt::add(&v_where, &v_cheap)?, &v_surface)?, &v_fit)?);
    }
    if { let mut r141 = false;
    'g141: for x142 in rt::iter(rt::k(K + 63))? {
    let v_word = x142;
    if rt::contains(&v_text, &v_word)? { r141 = true; break 'g141; }
    }
r141 } {
        return Ok(rt::add(&rt::add(&v_fit, &v_surface)?, &v_grip)?);
    }
    if { let mut r143 = false;
    'g143: for x144 in rt::iter(rt::k(K + 64))? {
    let v_word = x144;
    if rt::contains(&v_text, &v_word)? { r143 = true; break 'g143; }
    }
r143 } {
        return Ok(rt::add(&rt::add(&v_new, &v_surface)?, &v_grip)?);
    }
    return Ok(rt::add(&rt::add(&v_surface, &v_grip)?, rt::k(K + 65))?);
}
static SIG__football_boots: rt::Sig = rt::Sig { name: "_football_boots", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The size of the pitch or court this line names, or None when it names none of them.
pub fn _ground_size(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    let mut v_text = V::Undef;
    v_said = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::str(&{ let o145 = rt::get(&{ let o147 = v_reading.clone(); if rt::truthy(&o147) { o147 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* clean */))?; if rt::truthy(&o145) { o145 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(rt::index(&rt::index(&rt::g(n::G_GROUNDS), &V::Int(0))?, &V::Int(1))?);
    }
    'l149: for x148 in rt::iter(&rt::g(n::G_GROUNDS))? {
        let w150 = x148;
        let u150 = rt::unpack(&w150, 2)?;
        v_words = u150[0].clone();
        v_text = u150[1].clone();
        if { let mut r151 = false;
        'g151: for x152 in rt::iter(&v_words)? {
        let v_one = x152;
        if rt::contains(&v_said, &v_one)? { r151 = true; break 'g151; }
        }
r151 } {
            return Ok(v_text.clone());
        }
    }
    return Ok(V::None);
}
static SIG__ground_size: rt::Sig = rt::Sig { name: "_ground_size", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// False when the stitch the line is about is one holding a cut together.
pub fn _not_a_stitch_in_a_wound(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    v_words = V::list({ let mut l153: Vec<V> = Vec::new();
    for x154 in rt::iter(&{ let o155 = rt::get(&v_understood, rt::k(K + 9 /* words */))?; if rt::truthy(&o155) { o155 } else { rt::k(K + 8).clone() } })? {
    let v_word = x154;
    l153.push(rt::lower(&rt::str(&v_word))?);
    }
l153 });
    if !rt::truthy(&v_words) {
        v_words = rt::split(&{ let o156 = rt::get(&v_understood, rt::k(K + 1 /* clean */))?; if rt::truthy(&o156) { o156 } else { rt::k(K + 0 /*  */).clone() } })?;
    }
    'l158: for x157 in rt::iter(&v_words)? {
        v_word = x157;
        if rt::contains(&rt::g(n::G__WOUND_WORDS), &v_word)? {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool(true));
}
static SIG__not_a_stitch_in_a_wound: rt::Sig = rt::Sig { name: "_not_a_stitch_in_a_wound", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True for "is a half marathon longer than a 10k", and only for that shape.
pub fn _a_shorter_race_is_the_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_said = V::Undef;
    v_words = V::list({ let mut l159: Vec<V> = Vec::new();
    for x160 in rt::iter(&{ let o161 = rt::get(&{ let o163 = v_understood.clone(); if rt::truthy(&o163) { o163 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* words */))?; if rt::truthy(&o161) { o161 } else { rt::k(K + 8).clone() } })? {
    let v_w = x160;
    l159.push(rt::str(&v_w));
    }
l159 });
    v_said = rt::method(&rt::method(rt::k(K + 10 /*   */), "join", &[v_words.clone()], &[])?, "replace", &[rt::k(K + 15 /* - */).clone(), rt::k(K + 10 /*   */).clone()], &[])?;
    if !rt::truthy(&rt::method(&rt::g(n::G__A_SHORTER_RACE), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__THE_FULL_RACE), "search", &[v_said.clone()], &[])?)));
}
static SIG__a_shorter_race_is_the_question: rt::Sig = rt::Sig { name: "_a_shorter_race_is_the_question", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False for a line that names the half and is not comparing it with the full race.
pub fn _half_is_not_the_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_said = V::Undef;
    let mut v_half = V::Undef;
    let mut v_compares = V::Undef;
    v_words = V::list({ let mut l164: Vec<V> = Vec::new();
    for x165 in rt::iter(&{ let o166 = rt::get(&{ let o168 = v_understood.clone(); if rt::truthy(&o168) { o168 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* words */))?; if rt::truthy(&o166) { o166 } else { rt::k(K + 8).clone() } })? {
    let v_w = x165;
    l164.push(rt::str(&v_w));
    }
l164 });
    v_said = rt::method(&rt::method(rt::k(K + 10 /*   */), "join", &[v_words.clone()], &[])?, "replace", &[rt::k(K + 15 /* - */).clone(), rt::k(K + 10 /*   */).clone()], &[])?;
    v_half = V::Bool((rt::contains(&v_words, rt::k(K + 67 /* half */))? || rt::contains(&v_words, rt::k(K + 68 /* 13.1 */))? || rt::contains(&v_words, rt::k(K + 66 /* 21.1 */))?));
    v_compares = V::Bool((rt::contains(&v_words, rt::k(K + 69 /* longer */))? || { let mut r171 = false;
    'g171: for x172 in rt::iter(&rt::g(n::G__COMPARED))? {
    let v_phrase = x172;
    if rt::contains(&v_said, &v_phrase)? { r171 = true; break 'g171; }
    }
r171 }));
    if (rt::truthy(&v_half) && !rt::truthy(&rt::method(&rt::g(n::G__THE_FULL_RACE), "search", &[v_said.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__A_SHORTER_RACE), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok({ let o173 = v_compares.clone(); if rt::truthy(&o173) { o173 } else { V::Bool(!rt::truthy(&v_half)) } });
}
static SIG__half_is_not_the_question: rt::Sig = rt::Sig { name: "_half_is_not_the_question", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _the_half_is_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_said = V::Undef;
    v_words = V::list({ let mut l174: Vec<V> = Vec::new();
    for x175 in rt::iter(&{ let o176 = rt::get(&{ let o178 = v_understood.clone(); if rt::truthy(&o178) { o178 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* words */))?; if rt::truthy(&o176) { o176 } else { rt::k(K + 8).clone() } })? {
    let v_w = x175;
    l174.push(rt::str(&v_w));
    }
l174 });
    v_said = rt::method(&rt::method(rt::k(K + 10 /*   */), "join", &[v_words.clone()], &[])?, "replace", &[rt::k(K + 15 /* - */).clone(), rt::k(K + 10 /*   */).clone()], &[])?;
    if rt::truthy(&rt::method(&rt::g(n::G__A_SHORTER_RACE), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::contains(&v_words, rt::k(K + 67 /* half */))? || rt::contains(&v_words, rt::k(K + 68 /* 13.1 */))? || rt::contains(&v_words, rt::k(K + 66 /* 21.1 */))?)));
}
static SIG__the_half_is_named: rt::Sig = rt::Sig { name: "_the_half_is_named", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line names a race distance, so its "rest" is a runner's rest.
///
/// A guard rather than a word: "how long should i rest a leg of lamb", "how long should i rest
/// it" about a knee and "how long to rest between gym sessions" were all told to scale their
/// recovery to a 5k when the rest row keyed the naked verb. A distance in the line is what makes
/// the rest after it a session's.
pub fn _a_distance_is_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o180 = rt::get(&v_understood, rt::k(K + 11 /* plain */))?; if rt::truthy(&o180) { o180 } else { { let o179 = rt::get(&v_understood, rt::k(K + 1 /* clean */))?; if rt::truthy(&o179) { o179 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    return Ok(V::Bool({ let mut r181 = false;
    'g181: for x182 in rt::iter(&rt::g(n::G__RECOVERY_BY_DISTANCE))? {
    let u183 = rt::unpack(&x182, 2)?;
    let v_phrases = u183[0].clone();
    let v__line = u183[1].clone();
    for x184 in rt::iter(&v_phrases)? {
    let v_phrase = x184;
    if rt::contains(&v_text, &v_phrase)? { r181 = true; break 'g181; }
    }
    }
r181 }));
}
static SIG__a_distance_is_named: rt::Sig = rt::Sig { name: "_a_distance_is_named", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// How long the recovery takes, in the figure the session asks for.
///
/// "how long to recover after a run" was answered with the cold-and-flu rule and "how long to
/// recover after a marathon" with how many miles a marathon is: both are on the subject and
/// neither is a recovery time. A recovery depends on what was done, so the distance named - in
/// this line, or in one just before it - picks the figure, and a line that names none gets the
/// ladder.
pub fn _recovery_time(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_phrases = V::Undef;
    let mut v_line = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o186 = rt::get(&v_understood, rt::k(K + 11 /* plain */))?; if rt::truthy(&o186) { o186 } else { { let o185 = rt::get(&v_understood, rt::k(K + 1 /* clean */))?; if rt::truthy(&o185) { o185 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    'l188: for x187 in rt::iter(&rt::g(n::G__RECOVERY_BY_DISTANCE))? {
        let w189 = x187;
        let u189 = rt::unpack(&w189, 2)?;
        v_phrases = u189[0].clone();
        v_line = u189[1].clone();
        if { let mut r190 = false;
        'g190: for x191 in rt::iter(&v_phrases)? {
        let v_phrase = x191;
        if rt::contains(&v_text, &v_phrase)? { r190 = true; break 'g190; }
        }
r190 } {
            return Ok(v_line.clone());
        }
    }
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 70 /* turns */))? } else { V::None };
    'l193: for x192 in rt::iter(&rt::b(B::reversed, &[if rt::isa(&v_turns, &[B::list]) { rt::slice(&v_turns, &rt::neg(&rt::g(n::G__RECOVERY_LOOKBACK))?, &V::None, &V::None)? } else { V::list(vec![]) }], &[])?)? {
        v_turn = x192;
        v_said = if rt::isa(&v_turn, &[B::dict]) { rt::lower(&rt::str(&{ let o194 = rt::get(&v_turn, rt::k(K + 71 /* user */))?; if rt::truthy(&o194) { o194 } else { rt::k(K + 0 /*  */).clone() } }))? } else { rt::k(K + 0 /*  */).clone() };
        'l196: for x195 in rt::iter(&rt::g(n::G__RECOVERY_BY_DISTANCE))? {
            let w197 = x195;
            let u197 = rt::unpack(&w197, 2)?;
            v_phrases = u197[0].clone();
            v_line = u197[1].clone();
            if { let mut r198 = false;
            'g198: for x199 in rt::iter(&v_phrases)? {
            let v_phrase = x199;
            if rt::contains(&v_said, &v_phrase)? { r198 = true; break 'g198; }
            }
r198 } {
                return Ok(v_line.clone());
            }
        }
    }
    return Ok(rt::k(K + 72).clone());
}
static SIG__recovery_time: rt::Sig = rt::Sig { name: "_recovery_time", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _a_circle_throw(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o200 = rt::get(&{ let o202 = v_understood.clone(); if rt::truthy(&o202) { o202 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* clean */))?; if rt::truthy(&o200) { o200 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if rt::contains(&v_text, rt::k(K + 73 /* hammer */))? {
        return Ok(rt::k(K + 74).clone());
    }
    if rt::contains(&v_text, rt::k(K + 75 /* shot */))? {
        return Ok(rt::k(K + 76).clone());
    }
    return Ok(rt::k(K + 77).clone());
}
static SIG__a_circle_throw: rt::Sig = rt::Sig { name: "_a_circle_throw", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line names a card, a match or a sport, so the card row may answer it.
///
/// A `guard` and not an `ask`: a line that wants something ("what book should i read") is let
/// past the ask list by `score` (see `_wanting`), so the noun "book" still reached the card.
pub fn _a_card_is_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_reading = V::Undef;
    let mut v_line = V::Undef;
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_line = rt::add(&rt::add(rt::k(K + 10 /*   */), &rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o205 = rt::get(&v_reading, rt::k(K + 1 /* clean */))?; if rt::truthy(&o205) { o205 } else { { let o204 = rt::get(&v_reading, rt::k(K + 2 /* text */))?; if rt::truthy(&o204) { o204 } else { rt::k(K + 0 /*  */).clone() } } } }))?)?], &[])?)?, rt::k(K + 10 /*   */))?;
    return Ok(V::Bool({ let mut r206 = false;
    'g206: for x207 in rt::iter(&rt::g(n::G__A_CARD_WORDS))? {
    let v_word = x207;
    if (rt::contains(&v_line, &rt::add(&rt::add(rt::k(K + 10 /*   */), &v_word)?, rt::k(K + 10 /*   */))?)? || rt::eq(&rt::add(rt::k(K + 10 /*   */), &v_word)?, &rt::slice(&v_line, &rt::sub(&rt::neg(&V::int(rt::len(&v_word)?))?, &V::Int(1))?, &V::None, &V::None)?)) { r206 = true; break 'g206; }
    }
r206 }));
}
static SIG__a_card_is_named: rt::Sig = rt::Sig { name: "_a_card_is_named", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line is a fear, a refusal or an ask about going under, not an achievement.
///
/// "i can swim underwater" and "my son can swim underwater now" name no block, so the row stands
/// down and the line gets the swim card it had before; "i cant put my head under water",
/// "my son is frightened of going under water" and "help me get my head under water" keep it.
pub fn _a_block_in_the_water(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__A_BLOCK_IN_THE_WATER), "search", &[{ let o209 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o209) { o209 } else { { let o208 = rt::get(&v_understood, rt::k(K + 1 /* clean */))?; if rt::truthy(&o208) { o208 } else { rt::k(K + 0 /*  */).clone() } } } }], &[])?)));
}
static SIG__a_block_in_the_water: rt::Sig = rt::Sig { name: "_a_block_in_the_water", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the line is a game to play rather than golf's short game.
pub fn _a_short_game_to_play(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_reading = V::Undef;
    let mut v_line = V::Undef;
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_line = rt::str(&{ let o212 = rt::get(&v_reading, rt::k(K + 1 /* clean */))?; if rt::truthy(&o212) { o212 } else { { let o211 = rt::get(&v_reading, rt::k(K + 2 /* text */))?; if rt::truthy(&o211) { o211 } else { rt::k(K + 0 /*  */).clone() } } } });
    if rt::truthy(&rt::method(&rt::g(n::G__A_GOLF_WORD), "search", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__SHORT_GAME_JARGON), "search", &[v_line.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__A_PLAY_ASK), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__A_GAME_WORD), "search", &[v_line.clone()], &[])?)));
}
static SIG__a_short_game_to_play: rt::Sig = rt::Sig { name: "_a_short_game_to_play", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when one of these phrases is in the line as a word, not inside a longer word.
///
/// `phrase in clean` matches "take" inside "mistake" and "wear" inside "swear", which is how a
/// row ends up answering a line that never asked it. Every phrase is anchored at a word start.
pub fn _says(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_phrases = a[1].clone();
    return Ok(V::Bool(!rt::is_none(&rt::b(B::re_search, &[rt::rem(rt::k(K + 78 /* (?<!\\w)(?:%s) */), &rt::join(rt::k(K + 79 /* | */), { let mut l213: Vec<V> = Vec::new();
    for x214 in rt::iter(&v_phrases)? {
    let v_p = x214;
    l213.push(rt::b(B::re_escape, &[v_p.clone()], &[])?);
    }
l213 })?)?, v_clean.clone()], &[])?)));
}
static SIG__says: rt::Sig = rt::Sig { name: "_says", params: &["clean", "phrases"], positional: 2, vararg: false, kwarg: false };

/// True for a line that asks what to wear, bring or take to a match in bad weather.
///
/// A guard takes the reading, not the memory: it is asked whether this row may answer at all.
pub fn _a_wet_match(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let mut v_clean = V::Undef;
    v_clean = rt::add(&rt::add(rt::k(K + 10 /*   */), &rt::lower(&rt::str(&{ let o215 = rt::get(&{ let o217 = v_reading.clone(); if rt::truthy(&o217) { o217 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* clean */))?; if rt::truthy(&o215) { o215 } else { rt::k(K + 0 /*  */).clone() } }))?)?, rt::k(K + 10 /*   */))?;
    if !rt::truthy(&self::_says(&[v_clean.clone(), rt::g(n::G__WET_MATCH_SPORT)])?) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&self::_says(&[v_clean.clone(), rt::g(n::G__WET_MATCH_WEATHER)])?) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&self::_says(&[v_clean.clone(), rt::g(n::G__WET_MATCH_WEAR)])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&self::_says(&[v_clean.clone(), rt::g(n::G__WET_MATCH_NOT)])?)));
}
static SIG__a_wet_match: rt::Sig = rt::Sig { name: "_a_wet_match", params: &["reading"], positional: 1, vararg: false, kwarg: false };

/// What to wear for a match in the rain, led by the playing or the watching half.
pub fn _kit_for_a_wet_match(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    v_clean = rt::add(&rt::add(rt::k(K + 10 /*   */), &rt::lower(&rt::str(&{ let o218 = rt::get(&{ let o220 = v_understood.clone(); if rt::truthy(&o220) { o220 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* clean */))?; if rt::truthy(&o218) { o218 } else { rt::k(K + 0 /*  */).clone() } }))?)?, rt::k(K + 10 /*   */))?;
    if rt::truthy(&self::_says(&[v_clean.clone(), rt::g(n::G__WET_MATCH_I_PLAY)])?) {
        return Ok(rt::g(n::G__WET_MATCH_PLAYING));
    }
    if rt::truthy(&self::_says(&[v_clean.clone(), rt::g(n::G__WET_MATCH_WATCHING_WORDS)])?) {
        return Ok(rt::g(n::G__WET_MATCH_WATCHING));
    }
    if rt::truthy(&self::_says(&[v_clean.clone(), rt::g(n::G__WET_MATCH_PLAYS)])?) {
        return Ok(rt::g(n::G__WET_MATCH_PLAYING));
    }
    return Ok(rt::g(n::G__WET_MATCH_WATCHING));
}
static SIG__kit_for_a_wet_match: rt::Sig = rt::Sig { name: "_kit_for_a_wet_match", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// What to bring to the induction, or what to do with it, whichever the line asked.
pub fn _the_gym_induction(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    v_clean = rt::add(&rt::add(rt::k(K + 10 /*   */), &rt::lower(&rt::str(&{ let o221 = rt::get(&{ let o223 = v_understood.clone(); if rt::truthy(&o223) { o223 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* clean */))?; if rt::truthy(&o221) { o221 } else { rt::k(K + 0 /*  */).clone() } }))?)?, rt::k(K + 10 /*   */))?;
    if rt::truthy(&self::_says(&[v_clean.clone(), rt::g(n::G__GYM_KIT_WORDS)])?) {
        return Ok(rt::g(n::G__GYM_INDUCTION_KIT));
    }
    return Ok(rt::g(n::G__GYM_INDUCTION));
}
static SIG__the_gym_induction: rt::Sig = rt::Sig { name: "_the_gym_induction", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The window an event usually starts in, picked by the kind of event the line names.
pub fn _event_start(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_words = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o227 = rt::get(&{ let o229 = v_understood.clone(); if rt::truthy(&o229) { o229 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* clean */))?; if rt::truthy(&o227) { o227 } else { { let o224 = rt::get(&{ let o226 = v_understood.clone(); if rt::truthy(&o226) { o226 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o224) { o224 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    v_found = V::list(vec![]);
    'l231: for x230 in rt::iter(&V::tuple(vec![V::tuple(vec![rt::k(K + 80 /* race */).clone(), rt::g(n::G__RACE_WORDS)]), V::tuple(vec![rt::k(K + 81 /* match */).clone(), rt::g(n::G__MATCH_WORDS)]), V::tuple(vec![rt::k(K + 82 /* gig */).clone(), rt::g(n::G__GIG_WORDS)]), V::tuple(vec![rt::k(K + 83 /* fireworks */).clone(), rt::g(n::G__FIREWORK_WORDS)])]))? {
        let w232 = x230;
        let u232 = rt::unpack(&w232, 2)?;
        v_kind = u232[0].clone();
        v_words = u232[1].clone();
        if { let mut r233 = false;
        'g233: for x234 in rt::iter(&v_words)? {
        let v_word = x234;
        if rt::contains(&v_said, &v_word)? { r233 = true; break 'g233; }
        }
r233 } {
            let _ = rt::method(&v_found, "append", &[v_kind.clone()], &[])?;
        }
    }
    if rt::eq(&V::int(rt::len(&v_found)?), &V::Int(1)) {
        return Ok(rt::index(&rt::g(n::G__EVENT_START), &rt::index(&v_found, &V::Int(0))?)?);
    }
    if rt::truthy(&v_found) {
        return Ok(rt::g(n::G__EVENT_START_GENERIC));
    }
    return Ok(V::None);
}
static SIG__event_start: rt::Sig = rt::Sig { name: "_event_start", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_A_HOUSE_WARMING_UP, rt::import_from(crate::knowledge::lookup::ID, "A_HOUSE_WARMING_UP")?);
    rt::gset(n::G_A_WEATHER_ASK, rt::import_from(crate::knowledge::lookup::ID, "A_WEATHER_ASK")?);
    rt::gset(n::G_PRESENT_ASK, rt::import_from(crate::knowledge::lookup::ID, "PRESENT_ASK")?);
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 84).clone());
    rt::gset(n::G__not_a_line_about_a_box, rt::def(&SIG__not_a_line_about_a_box, vec![], self::_not_a_line_about_a_box));
    rt::gset(n::G__not_a_timetable_that_runs, rt::def(&SIG__not_a_timetable_that_runs, vec![], self::_not_a_timetable_that_runs));
    rt::gset(n::G_WORLD_CUP, rt::k(K + 85).clone());
    rt::gset(n::G__PLAN_5K, rt::k(K + 86).clone());
    rt::gset(n::G__PLAN_10K, rt::k(K + 87).clone());
    rt::gset(n::G__TIME_MARATHON, rt::k(K + 88).clone());
    rt::gset(n::G__PLAN_HALF, rt::k(K + 89).clone());
    rt::gset(n::G__TIME_5K, rt::k(K + 90).clone());
    rt::gset(n::G__TIME_10K, rt::k(K + 91).clone());
    rt::gset(n::G__TIME_HALF, rt::k(K + 92).clone());
    rt::gset(n::G__RACES, V::tuple(vec![V::tuple(vec![rt::k(K + 93 /* 5k */).clone(), rt::k(K + 94).clone(), rt::g_checked(n::G__PLAN_5K, "_PLAN_5K")?, rt::g_checked(n::G__TIME_5K, "_TIME_5K")?]), V::tuple(vec![rt::k(K + 95 /* 10k */).clone(), rt::k(K + 96).clone(), rt::g_checked(n::G__PLAN_10K, "_PLAN_10K")?, rt::g_checked(n::G__TIME_10K, "_TIME_10K")?]), V::tuple(vec![rt::k(K + 67 /* half */).clone(), rt::k(K + 97).clone(), rt::g_checked(n::G__PLAN_HALF, "_PLAN_HALF")?, rt::g_checked(n::G__TIME_HALF, "_TIME_HALF")?])]));
    rt::gset(n::G__PLAN_WORDS, rt::k(K + 98).clone());
    rt::gset(n::G__PLAN_ASK, rt::k(K + 99).clone());
    rt::gset(n::G__PLAN_AVOID, rt::k(K + 100).clone());
    rt::gset(n::G__TIME_WORDS, rt::k(K + 101).clone());
    rt::gset(n::G__TIME_AVOID, rt::k(K + 102).clone());
    rt::gset(n::G__RACE_MODE_AVOID, rt::k(K + 103).clone());
    rt::gset(n::G__HALF_AVOID, rt::k(K + 104).clone());
    rt::gset(n::G__CLOCK_HALF, V::tuple({ let mut l235: Vec<V> = Vec::new();
    for x236 in rt::iter(rt::k(K + 105))? {
    let v_hour = x236;
    l235.push({ let mut s237 = String::new(); s237.push_str("half "); rt::push_str(&mut s237, &v_hour); V::from(s237) });
    }
l235 }));
    rt::gset(n::G__SAID, rt::k(K + 106).clone());
    rt::gset(n::G__GOLF_SAID, rt::k(K + 107).clone());
    rt::gset(n::G__GOGGLES_FIX, rt::k(K + 108).clone());
    rt::gset(n::G__GOGGLES_REASON, rt::k(K + 109).clone());
    rt::gset(n::G__SWIMMING_WORDS, rt::b(B::frozenset, &[rt::k(K + 110).clone()], &[])?);
    rt::gset(n::G_the_goggles_are_for_swimming, rt::def(&SIG_the_goggles_are_for_swimming, vec![], self::the_goggles_are_for_swimming));
    rt::gset(n::G__goggles_fog, rt::def(&SIG__goggles_fog, vec![], self::_goggles_fog));
    rt::gset(n::G__a_put_is_not_a_putt, rt::def(&SIG__a_put_is_not_a_putt, vec![], self::_a_put_is_not_a_putt));
    rt::gset(n::G__a_clock_half_is_not_the_race, rt::def(&SIG__a_clock_half_is_not_the_race, vec![], self::_a_clock_half_is_not_the_race));
    rt::gset(n::G__HALF_DISTANCE, crate::knowledge::lookup::entry(&[rt::k(K + 111 /* race-distance-half */).clone(), rt::k(K + 112).clone(), rt::k(K + 113).clone(), rt::add(rt::k(K + 114), &rt::g_checked(n::G__HALF_AVOID, "_HALF_AVOID")?)?, V::Int(0), rt::k(K + 115).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
    rt::gset(n::G__LONGER_AVOID, rt::k(K + 116).clone());
    rt::gset(n::G__RACE_ENTRIES, rt::add(&V::tuple({ let mut l238: Vec<V> = Vec::new();
    for x239 in rt::iter(&rt::g_checked(n::G__RACES, "_RACES")?)? {
    let u240 = rt::unpack(&x239, 4)?;
    let v__name = u240[0].clone();
    let v__phrases = u240[1].clone();
    let v__plan = u240[2].clone();
    let v__time = u240[3].clone();
    for x241 in rt::iter(&V::tuple(vec![crate::knowledge::lookup::entry(&[rt::add(rt::k(K + 117 /* race-plan- */), &v__name)?, V::tuple(vec![v__phrases.clone(), rt::g_checked(n::G__PLAN_WORDS, "_PLAN_WORDS")?]), v__plan.clone(), rt::add(&rt::add(&rt::add(&rt::g_checked(n::G__PLAN_AVOID, "_PLAN_AVOID")?, &rt::g_checked(n::G__RACE_MODE_AVOID, "_RACE_MODE_AVOID")?)?, &rt::index(&rt::g_checked(n::G__LONGER_AVOID, "_LONGER_AVOID")?, &v__name)?)?, &if rt::eq_str(&v__name, "half") { rt::g_checked(n::G__HALF_AVOID, "_HALF_AVOID")? } else { rt::k(K + 8).clone() })?, V::Int(1), rt::g_checked(n::G__PLAN_ASK, "_PLAN_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), if rt::eq_str(&v__name, "half") { rt::g(n::G__a_clock_half_is_not_the_race) } else { V::None }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::add(rt::k(K + 118 /* race-time- */), &v__name)?, V::tuple(vec![v__phrases.clone(), rt::g_checked(n::G__TIME_WORDS, "_TIME_WORDS")?]), v__time.clone(), rt::add(&rt::add(&rt::add(&rt::g_checked(n::G__TIME_AVOID, "_TIME_AVOID")?, &rt::g_checked(n::G__RACE_MODE_AVOID, "_RACE_MODE_AVOID")?)?, &rt::index(&rt::g_checked(n::G__LONGER_AVOID, "_LONGER_AVOID")?, &v__name)?)?, &if rt::eq_str(&v__name, "half") { rt::g_checked(n::G__HALF_AVOID, "_HALF_AVOID")? } else { rt::k(K + 8).clone() })?, V::Int(10), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), if rt::eq_str(&v__name, "half") { rt::g(n::G__a_clock_half_is_not_the_race) } else { V::None }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]))? {
    let v_made = x241;
    l238.push(v_made.clone());
    }
    }
l238 }), &V::tuple(vec![crate::knowledge::lookup::entry(&[rt::k(K + 119 /* first-game-after-a-break */).clone(), rt::k(K + 120).clone(), rt::k(K + 121).clone(), rt::k(K + 122).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 123 /* race-day-kit */).clone(), rt::k(K + 124).clone(), rt::k(K + 125).clone(), rt::k(K + 126).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, rt::g_checked(n::G__HALF_DISTANCE, "_HALF_DISTANCE")?, crate::knowledge::lookup::entry(&[rt::k(K + 127 /* race-time-marathon */).clone(), V::tuple(vec![rt::k(K + 128).clone(), rt::g_checked(n::G__TIME_WORDS, "_TIME_WORDS")?]), rt::g_checked(n::G__TIME_MARATHON, "_TIME_MARATHON")?, rt::add(&rt::g_checked(n::G__TIME_AVOID, "_TIME_AVOID")?, &rt::g_checked(n::G__RACE_MODE_AVOID, "_RACE_MODE_AVOID")?)?, V::Int(10), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]))?);
    rt::gset(n::G__NOISY, rt::k(K + 129).clone());
    rt::gset(n::G__HURTS, rt::k(K + 130).clone());
    rt::gset(n::G__KNEE_PAIN, rt::k(K + 131).clone());
    rt::gset(n::G__KNEE_NOISY, rt::k(K + 132).clone());
    rt::gset(n::G__win_years, rt::def(&SIG__win_years, vec![], self::_win_years));
    rt::gset(n::G_WIN_YEARS, self::_win_years(&[])?);
    rt::gset(n::G__listed, rt::def(&SIG__listed, vec![], self::_listed));
    rt::gset(n::G__world_cup, rt::def(&SIG__world_cup, vec![], self::_world_cup));
    rt::gset(n::G__NOT, rt::k(K + 133).clone());
    rt::gset(n::G__noisy_knee, rt::def(&SIG__noisy_knee, vec![], self::_noisy_knee));
    rt::gset(n::G__PROTEIN_TRAINING, rt::k(K + 134).clone());
    rt::gset(n::G__protein, rt::def(&SIG__protein, vec![], self::_protein));
    rt::gset(n::G__CALF_STRETCH, rt::k(K + 135).clone());
    rt::gset(n::G__HAMSTRING_STRETCH, rt::k(K + 136).clone());
    rt::gset(n::G__QUAD_STRETCH, rt::k(K + 137).clone());
    rt::gset(n::G__WHOLE_LEG_STRETCH, rt::k(K + 138).clone());
    rt::gset(n::G__stretch, rt::def(&SIG__stretch, vec![], self::_stretch));
    rt::gset(n::G__REPORTED, rt::k(K + 139).clone());
    rt::gset(n::G__RESULTS_REPLY, rt::k(K + 140).clone());
    rt::gset(n::G__YEAR, rt::pattern(rt::k(K + 141 /* (19|20)\\d\\d */), &V::Int(0))?);
    rt::gset(n::G__CUPS, rt::k(K + 142).clone());
    rt::gset(n::G__LEAGUES, rt::k(K + 143).clone());
    rt::gset(n::G__LEAGUE_AND_CUP, rt::k(K + 144).clone());
    rt::gset(n::G__league_and_cup, rt::def(&SIG__league_and_cup, vec![], self::_league_and_cup));
    rt::gset(n::G__cant_see_the_score, rt::def(&SIG__cant_see_the_score, vec![], self::_cant_see_the_score));
    rt::gset(n::G__BATTING_WORDS, rt::k(K + 145).clone());
    rt::gset(n::G__BOWLING_WORDS, rt::k(K + 146).clone());
    rt::gset(n::G__BASKETBALL_DRIBBLE_WORDS, rt::k(K + 147).clone());
    rt::gset(n::G__basketball_better, rt::def(&SIG__basketball_better, vec![], self::_basketball_better));
    rt::gset(n::G__A_BAT_WORD, rt::b(B::frozenset, &[rt::split(rt::k(K + 148 /* bat bats batting batsman batsmen batter batters */))?], &[])?);
    rt::gset(n::G__ABOUT_THE_GAME, rt::b(B::frozenset, &[rt::split(rt::k(K + 149))?], &[])?);
    rt::gset(n::G__not_the_coach_of_a_team, rt::def(&SIG__not_the_coach_of_a_team, vec![], self::_not_the_coach_of_a_team));
    rt::gset(n::G__a_bat_that_is_not_the_game, rt::def(&SIG__a_bat_that_is_not_the_game, vec![], self::_a_bat_that_is_not_the_game));
    rt::gset(n::G__the_game_and_not_another, rt::def(&SIG__the_game_and_not_another, vec![], self::_the_game_and_not_another));
    rt::gset(n::G__not_another_bowl_game, rt::def(&SIG__not_another_bowl_game, vec![], self::_not_another_bowl_game));
    rt::gset(n::G__BOWL_WORDS, rt::b(B::frozenset, &[rt::k(K + 150).clone()], &[])?);
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G__CRICKET_WORDS, rt::sub(&rt::b(B::frozenset, &[rt::k(K + 151).clone()], &[])?, &rt::g_checked(n::G__BOWL_WORDS, "_BOWL_WORDS")?)?);
    rt::gset(n::G__cricket_better, rt::def(&SIG__cricket_better, vec![], self::_cricket_better));
    rt::gset(n::G__STUDY_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 152))?], &[])?);
    rt::gset(n::G__not_a_study_line, rt::def(&SIG__not_a_study_line, vec![], self::_not_a_study_line));
    rt::gset(n::G__football_boots, rt::def(&SIG__football_boots, vec![], self::_football_boots));
    rt::gset(n::G__ASKED_AFTER, rt::k(K + 153).clone());
    rt::gset(n::G_GROUNDS, rt::k(K + 154).clone());
    rt::gset(n::G__ground_size, rt::def(&SIG__ground_size, vec![], self::_ground_size));
    rt::gset(n::G__WOUND_WORDS, rt::b(B::frozenset, &[rt::k(K + 155).clone()], &[])?);
    rt::gset(n::G__not_a_stitch_in_a_wound, rt::def(&SIG__not_a_stitch_in_a_wound, vec![], self::_not_a_stitch_in_a_wound));
    rt::gset(n::G__A_SHORTER_RACE, rt::pattern(rt::k(K + 156 /* \\b(?:5\\s?k|5km|five k|10\\s?k|10km|ten k|parkrun)\\b */), &V::Int(2))?);
    rt::gset(n::G__THE_FULL_RACE, rt::pattern(rt::k(K + 157 /* \\b(?:full|marathon)\\b(?<!half marathon) */), &V::Int(2))?);
    rt::gset(n::G__COMPARED, rt::k(K + 158).clone());
    rt::gset(n::G__a_shorter_race_is_the_question, rt::def(&SIG__a_shorter_race_is_the_question, vec![], self::_a_shorter_race_is_the_question));
    rt::gset(n::G__half_is_not_the_question, rt::def(&SIG__half_is_not_the_question, vec![], self::_half_is_not_the_question));
    rt::gset(n::G__MARATHON_COMPARED, rt::k(K + 159).clone());
    rt::gset(n::G__the_half_is_named, rt::def(&SIG__the_half_is_named, vec![], self::_the_half_is_named));
    rt::gset(n::G__RACE_COMPARED_CARD, crate::knowledge::lookup::entry(&[rt::k(K + 160 /* race-compare-full */).clone(), rt::k(K + 161).clone(), rt::g_checked(n::G__MARATHON_COMPARED, "_MARATHON_COMPARED")?, rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(20), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_half_is_named), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
    rt::gset(n::G__A_SHORTER_RACE_CARD, crate::knowledge::lookup::entry(&[rt::k(K + 162 /* race-compare-shorter */).clone(), rt::k(K + 163).clone(), rt::k(K + 164).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_shorter_race_is_the_question), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
    rt::gset(n::G__RECOVERY_BY_DISTANCE, rt::k(K + 165).clone());
    rt::gset(n::G__RECOVERY_LOOKBACK, V::Int(6));
    rt::gset(n::G__a_distance_is_named, rt::def(&SIG__a_distance_is_named, vec![], self::_a_distance_is_named));
    rt::gset(n::G__recovery_time, rt::def(&SIG__recovery_time, vec![], self::_recovery_time));
    rt::gset(n::G__a_circle_throw, rt::def(&SIG__a_circle_throw, vec![], self::_a_circle_throw));
    rt::gset(n::G__A_CARD_WORDS, rt::k(K + 166).clone());
    rt::gset(n::G__a_card_is_named, rt::def(&SIG__a_card_is_named, vec![], self::_a_card_is_named));
    rt::gset(n::G__A_BLOCK_IN_THE_WATER, rt::pattern(rt::k(K + 167), &V::Int(2))?);
    rt::gset(n::G__a_block_in_the_water, rt::def(&SIG__a_block_in_the_water, vec![], self::_a_block_in_the_water));
    rt::gset(n::G__A_GAME_WORD, rt::pattern(rt::k(K + 168), &V::Int(2))?);
    rt::gset(n::G__A_GOLF_WORD, rt::pattern(rt::k(K + 169), &V::Int(2))?);
    rt::gset(n::G__SHORT_GAME_JARGON, rt::pattern(rt::k(K + 170 /* \\bshort game\\b */), &V::Int(2))?);
    rt::gset(n::G__A_PLAY_ASK, rt::pattern(rt::k(K + 171), &V::Int(2))?);
    rt::gset(n::G__a_short_game_to_play, rt::def(&SIG__a_short_game_to_play, vec![], self::_a_short_game_to_play));
    rt::gset(n::G__says, rt::def(&SIG__says, vec![], self::_says));
    rt::gset(n::G__WET_MATCH_PLAYING, rt::k(K + 172).clone());
    rt::gset(n::G__WET_MATCH_WATCHING, rt::k(K + 173).clone());
    rt::gset(n::G__WET_MATCH_WEATHER, rt::k(K + 174).clone());
    rt::gset(n::G__WET_MATCH_WEAR, rt::k(K + 175).clone());
    rt::gset(n::G__WET_MATCH_SPORT, rt::k(K + 176).clone());
    rt::gset(n::G__WET_MATCH_WATCHING_WORDS, rt::k(K + 177).clone());
    rt::gset(n::G__WET_MATCH_I_PLAY, rt::k(K + 178).clone());
    rt::gset(n::G__WET_MATCH_PLAYS, rt::k(K + 179).clone());
    rt::gset(n::G__WET_MATCH_NOT, rt::k(K + 180).clone());
    rt::gset(n::G__a_wet_match, rt::def(&SIG__a_wet_match, vec![], self::_a_wet_match));
    rt::gset(n::G__kit_for_a_wet_match, rt::def(&SIG__kit_for_a_wet_match, vec![], self::_kit_for_a_wet_match));
    rt::gset(n::G__GYM_KIT_WORDS, rt::k(K + 181).clone());
    rt::gset(n::G__GYM_INDUCTION_KIT, rt::k(K + 182).clone());
    rt::gset(n::G__GYM_INDUCTION, rt::k(K + 183).clone());
    rt::gset(n::G__the_gym_induction, rt::def(&SIG__the_gym_induction, vec![], self::_the_gym_induction));
    Ok(())
}

fn init_2() -> R<()> {
    rt::gset(n::G_ENTRIES, V::list({ let mut i242: Vec<V> = Vec::new();
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 184 /* water-on-a-run */).clone(), rt::k(K + 185).clone(), rt::k(K + 186).clone(), rt::k(K + 187).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 188 /* ground-size */).clone(), V::tuple(vec![V::tuple({ let mut l243: Vec<V> = Vec::new();
    for x244 in rt::iter(&rt::g_checked(n::G_GROUNDS, "GROUNDS")?)? {
    let u245 = rt::unpack(&x244, 2)?;
    let v_words = u245[0].clone();
    let v__text = u245[1].clone();
    for x246 in rt::iter(&v_words)? {
    let v_one = x246;
    l243.push(v_one.clone());
    }
    }
l243 }), rt::k(K + 189).clone()]), rt::g(n::G__ground_size), rt::k(K + 190).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.extend(rt::collect(&rt::g_checked(n::G__RACE_ENTRIES, "_RACE_ENTRIES")?)?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 191 /* running-and-knees */).clone(), rt::k(K + 192).clone(), rt::k(K + 193).clone(), rt::add(&rt::add(&rt::g_checked(n::G__HURTS, "_HURTS")?, &rt::g_checked(n::G__NOISY, "_NOISY")?)?, rt::k(K + 194))?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 195 /* offside */).clone(), rt::k(K + 196).clone(), rt::k(K + 197).clone(), rt::k(K + 198).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 199 /* football-basics */).clone(), rt::k(K + 200).clone(), rt::k(K + 201).clone(), rt::k(K + 202).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 203 /* tennis-scoring */).clone(), rt::k(K + 204).clone(), rt::k(K + 205).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 206 /* cricket-basics */).clone(), rt::k(K + 207).clone(), rt::k(K + 208).clone(), rt::k(K + 209).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 210 /* rugby-basics */).clone(), rt::k(K + 211).clone(), rt::k(K + 212).clone(), rt::k(K + 213).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 214 /* rugby-league */).clone(), rt::k(K + 215).clone(), rt::k(K + 216).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 217 /* scrum */).clone(), rt::k(K + 218).clone(), rt::k(K + 219).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 220 /* yellow-card */).clone(), rt::k(K + 221).clone(), rt::k(K + 222).clone(), rt::k(K + 223).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_card_is_named), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 224 /* world-cup-winners */).clone(), rt::k(K + 225).clone(), rt::g(n::G__world_cup), rt::k(K + 226).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 227 /* netball-basics */).clone(), rt::k(K + 228).clone(), rt::k(K + 229).clone(), rt::k(K + 230).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 231 /* netball-length */).clone(), rt::k(K + 232).clone(), rt::k(K + 233).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 234 /* darts-scoring */).clone(), rt::k(K + 235).clone(), rt::k(K + 236).clone(), rt::k(K + 237).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 238 /* darts-throw */).clone(), rt::k(K + 239).clone(), rt::k(K + 240).clone(), rt::k(K + 241).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 242 /* coach-kids-first-session */).clone(), rt::k(K + 243).clone(), rt::k(K + 244).clone(), rt::k(K + 245).clone(), V::Int(0), rt::k(K + 246).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 247 /* coach-kids-attention */).clone(), rt::k(K + 248).clone(), rt::k(K + 249).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::k(K + 250).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 251 /* adult-sport-start */).clone(), rt::k(K + 252).clone(), rt::k(K + 253).clone(), rt::k(K + 254).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 255 /* fit-timeline */).clone(), rt::k(K + 256).clone(), rt::k(K + 257).clone(), rt::k(K + 258).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 259 /* kids-sport-choose */).clone(), rt::k(K + 260).clone(), rt::k(K + 261).clone(), rt::k(K + 262).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 263 /* adult-swim-lessons */).clone(), rt::k(K + 264).clone(), rt::k(K + 265).clone(), rt::k(K + 266).clone(), V::Int(2), rt::k(K + 267).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 268 /* child-swimming */).clone(), rt::k(K + 269).clone(), rt::k(K + 270).clone(), rt::k(K + 271).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 272 /* head-under-water */).clone(), rt::k(K + 273).clone(), rt::k(K + 274).clone(), rt::k(K + 275).clone(), V::Int(4), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_block_in_the_water), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 276 /* carbo-loading */).clone(), rt::k(K + 277).clone(), rt::k(K + 278).clone(), rt::k(K + 279).clone(), V::Int(1), rt::k(K + 280).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 281 /* parkrun-first */).clone(), rt::k(K + 282).clone(), rt::k(K + 283).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 284 /* stadium-first-time */).clone(), rt::k(K + 285).clone(), rt::k(K + 286).clone(), rt::k(K + 287).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 288 /* wet-pitch */).clone(), rt::k(K + 289).clone(), rt::k(K + 290).clone(), rt::k(K + 291).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 292 /* wimbledon-titles */).clone(), rt::k(K + 293).clone(), rt::k(K + 294).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 295 /* rugby-offside */).clone(), rt::k(K + 296).clone(), rt::k(K + 297).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 298 /* handball */).clone(), rt::k(K + 299).clone(), rt::k(K + 300).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 301 /* penalty-shootout */).clone(), rt::k(K + 302).clone(), rt::k(K + 303).clone(), rt::k(K + 304).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 305 /* golf-scoring */).clone(), rt::k(K + 306).clone(), rt::k(K + 307).clone(), rt::k(K + 308).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 309 /* golf-score-names */).clone(), rt::k(K + 310).clone(), rt::k(K + 311).clone(), rt::k(K + 312).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 313 /* golf-round */).clone(), rt::k(K + 314).clone(), rt::k(K + 315).clone(), rt::k(K + 316).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 317 /* golf-chip */).clone(), rt::k(K + 318).clone(), rt::k(K + 319).clone(), rt::k(K + 320).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_short_game_to_play), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 321 /* knee-outside-pain */).clone(), rt::k(K + 322).clone(), rt::k(K + 323).clone(), rt::k(K + 324).clone(), V::Int(2), rt::k(K + 325).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 326 /* race-distances */).clone(), rt::k(K + 327).clone(), rt::k(K + 328).clone(), rt::k(K + 329).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 330 /* marathon-distance */).clone(), rt::k(K + 331).clone(), rt::k(K + 332).clone(), rt::k(K + 333).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__half_is_not_the_question), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 334 /* marathon-training */).clone(), rt::k(K + 335).clone(), rt::k(K + 336).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 337 /* cramp-running */).clone(), rt::k(K + 338).clone(), rt::k(K + 339).clone(), rt::k(K + 340).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 341 /* knee-noise */).clone(), V::tuple(vec![rt::g_checked(n::G__NOISY, "_NOISY")?, rt::k(K + 342).clone()]), rt::g(n::G__noisy_knee), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 343 /* knee-pain-stairs */).clone(), rt::k(K + 344).clone(), rt::k(K + 131).clone(), rt::add(&rt::g_checked(n::G__NOISY, "_NOISY")?, rt::k(K + 345))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 346 /* protein-how-much */).clone(), rt::k(K + 347).clone(), rt::g(n::G__protein), rt::k(K + 348).clone(), V::Int(0), rt::k(K + 349).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 350 /* how-often-to-run */).clone(), rt::k(K + 351).clone(), rt::k(K + 352).clone(), rt::k(K + 353).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 354 /* start-running */).clone(), rt::k(K + 355).clone(), rt::k(K + 356).clone(), rt::add(rt::k(K + 357), &rt::g_checked(n::G__REPORTED, "_REPORTED")?)?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 358 /* run-faster-easy-miles */).clone(), rt::k(K + 359).clone(), rt::k(K + 360).clone(), rt::add(&rt::add(rt::k(K + 361), &rt::g_checked(n::G__REPORTED, "_REPORTED")?)?, &rt::g_checked(n::G__ASKED_AFTER, "_ASKED_AFTER")?)?, V::Int(0), rt::k(K + 362).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 363 /* stitch */).clone(), rt::k(K + 364).clone(), rt::k(K + 365).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_a_stitch_in_a_wound), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 366 /* sore-after-exercise */).clone(), rt::k(K + 367).clone(), rt::k(K + 368).clone(), rt::k(K + 369).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 370 /* stretch-calf */).clone(), rt::k(K + 371).clone(), rt::g(n::G__stretch), rt::k(K + 372).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 373 /* rest-days */).clone(), rt::k(K + 374).clone(), rt::k(K + 375).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 376 /* rest-between-sessions */).clone(), rt::k(K + 377).clone(), rt::k(K + 378).clone(), rt::k(K + 379).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 380 /* how-often-exercise */).clone(), rt::k(K + 381).clone(), rt::k(K + 382).clone(), rt::k(K + 383).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_a_timetable_that_runs), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 384 /* recovery-time */).clone(), rt::k(K + 385).clone(), rt::g(n::G__recovery_time), rt::k(K + 386).clone(), V::Int(3), rt::k(K + 387).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 388 /* rest-after-a-distance */).clone(), rt::k(K + 389).clone(), rt::g(n::G__recovery_time), rt::k(K + 390).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_distance_is_named), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 391 /* badminton-basics */).clone(), rt::k(K + 392).clone(), rt::k(K + 393).clone(), rt::k(K + 394).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 395 /* hat-trick */).clone(), rt::k(K + 396).clone(), rt::k(K + 397).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 398 /* f1-points */).clone(), rt::k(K + 399).clone(), rt::k(K + 400).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 401 /* var */).clone(), rt::k(K + 402).clone(), rt::k(K + 403).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 404 /* keeping-kids-apart */).clone(), rt::k(K + 405).clone(), rt::k(K + 406).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 407 /* cricket-formats */).clone(), rt::k(K + 408).clone(), rt::k(K + 409).clone(), rt::k(K + 410).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 411 /* cricket-over */).clone(), rt::k(K + 412).clone(), rt::k(K + 413).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 414 /* cricket-lbw */).clone(), rt::k(K + 415).clone(), rt::k(K + 416).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 417 /* cricket-duck */).clone(), rt::k(K + 418).clone(), rt::k(K + 419).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 420 /* cricket-wicket */).clone(), rt::k(K + 421).clone(), rt::k(K + 422).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 423 /* cricket-no-ball */).clone(), rt::k(K + 424).clone(), rt::k(K + 425).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 426 /* tennis-sets */).clone(), rt::k(K + 427).clone(), rt::k(K + 428).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 429 /* tennis-grand-slam */).clone(), rt::k(K + 430).clone(), rt::k(K + 431).clone(), rt::k(K + 432).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 433 /* volleyball-basics */).clone(), rt::k(K + 434).clone(), rt::k(K + 435).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 436 /* snooker-basics */).clone(), rt::k(K + 437).clone(), rt::k(K + 438).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 439 /* basketball-basics */).clone(), rt::k(K + 440).clone(), rt::k(K + 441).clone(), rt::k(K + 442).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 443 /* basketball-length */).clone(), rt::k(K + 444).clone(), rt::k(K + 445).clone(), rt::k(K + 446).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 447 /* basketball-foul */).clone(), rt::k(K + 448).clone(), rt::k(K + 449).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 450 /* hockey-basics */).clone(), rt::k(K + 451).clone(), rt::k(K + 452).clone(), rt::k(K + 453).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 454 /* join-a-club */).clone(), rt::k(K + 455).clone(), rt::k(K + 456).clone(), rt::k(K + 457).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 458 /* swim-breathing */).clone(), rt::k(K + 459).clone(), rt::k(K + 460).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 461 /* pool-kit */).clone(), rt::k(K + 462).clone(), rt::k(K + 463).clone(), rt::k(K + 464).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 465 /* sport-kit */).clone(), rt::k(K + 466).clone(), rt::k(K + 467).clone(), rt::k(K + 468).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 469 /* protein-safety */).clone(), rt::k(K + 470).clone(), rt::k(K + 471).clone(), rt::k(K + 472).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 473 /* protein-child */).clone(), rt::k(K + 474).clone(), rt::k(K + 475).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 476 /* protein-shakes */).clone(), rt::k(K + 477).clone(), rt::k(K + 478).clone(), rt::k(K + 479).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 480 /* warm-up-match */).clone(), rt::k(K + 481).clone(), rt::k(K + 482).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 483 /* boxing-rounds */).clone(), rt::k(K + 484).clone(), rt::k(K + 485).clone(), rt::k(K + 486).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 487 /* american-football-rules */).clone(), rt::k(K + 488).clone(), rt::k(K + 489).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 490 /* american-football-scoring */).clone(), rt::k(K + 491).clone(), rt::k(K + 492).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 493 /* tour-de-france */).clone(), rt::k(K + 494).clone(), rt::k(K + 495).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 496 /* which-team-to-support */).clone(), rt::k(K + 497).clone(), rt::k(K + 498).clone(), rt::k(K + 499).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_the_coach_of_a_team), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 500 /* gym-first-session */).clone(), rt::k(K + 501).clone(), rt::g(n::G__the_gym_induction), rt::k(K + 502).clone(), V::Int(0), rt::k(K + 503).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 504 /* choosing-a-gym */).clone(), rt::k(K + 505).clone(), rt::k(K + 506).clone(), rt::k(K + 507).clone(), V::Int(1), rt::k(K + 508).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 509 /* strength-after-illness */).clone(), rt::k(K + 510).clone(), rt::k(K + 511).clone(), rt::k(K + 512).clone(), V::Int(0), rt::k(K + 513).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 514 /* gym-warm-up */).clone(), rt::k(K + 515).clone(), rt::k(K + 516).clone(), rt::add(rt::k(K + 517), &rt::g_checked(n::G_A_HOUSE_WARMING_UP, "A_HOUSE_WARMING_UP")?)?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 518 /* cardio-or-weights-first */).clone(), rt::k(K + 519).clone(), rt::k(K + 520).clone(), rt::k(K + 521).clone(), V::Int(1), rt::k(K + 522).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 523 /* run-every-day */).clone(), rt::k(K + 524).clone(), rt::k(K + 525).clone(), rt::k(K + 526).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 527 /* eat-before-run */).clone(), rt::k(K + 528).clone(), rt::k(K + 529).clone(), rt::k(K + 530).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 531 /* league-and-cup */).clone(), rt::k(K + 532).clone(), rt::g(n::G__league_and_cup), rt::k(K + 533).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 534 /* knee-gives-way */).clone(), rt::k(K + 535).clone(), rt::k(K + 536).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 537 /* exercise-when-ill */).clone(), rt::k(K + 538).clone(), rt::k(K + 539).clone(), rt::k(K + 540).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 541 /* run-in-the-cold */).clone(), rt::k(K + 542).clone(), rt::k(K + 543).clone(), rt::add(rt::k(K + 544), &rt::g_checked(n::G_A_WEATHER_ASK, "A_WEATHER_ASK")?)?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 545 /* treadmill-run */).clone(), rt::k(K + 546).clone(), rt::k(K + 547).clone(), rt::k(K + 548).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 549 /* run-in-the-heat */).clone(), rt::k(K + 550).clone(), rt::k(K + 551).clone(), rt::k(K + 552).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 553 /* run-in-the-rain */).clone(), rt::k(K + 554).clone(), rt::k(K + 555).clone(), rt::k(K + 556).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 557 /* exercise-on-period */).clone(), rt::k(K + 558).clone(), rt::k(K + 559).clone(), rt::k(K + 560).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 561 /* tennis-serve */).clone(), rt::k(K + 562).clone(), rt::k(K + 563).clone(), rt::k(K + 564).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 565 /* football-boots */).clone(), rt::k(K + 566).clone(), rt::g(n::G__football_boots), rt::k(K + 567).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_a_study_line), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 568 /* swim-in-the-sea */).clone(), rt::k(K + 569).clone(), rt::k(K + 570).clone(), rt::k(K + 571).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 572 /* swim-after-eating */).clone(), rt::k(K + 573).clone(), rt::k(K + 574).clone(), rt::k(K + 575).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 576 /* football-improve */).clone(), rt::k(K + 577).clone(), rt::k(K + 578).clone(), rt::k(K + 579).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 580 /* kick-a-football */).clone(), rt::k(K + 581).clone(), rt::k(K + 582).clone(), rt::k(K + 583).clone(), V::Int(1), rt::k(K + 584).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(crate::knowledge::lookup::entry(&[rt::k(K + 585 /* fishing-licence */).clone(), rt::k(K + 586).clone(), rt::k(K + 587).clone(), rt::add(rt::k(K + 588), &rt::g_checked(n::G_PRESENT_ASK, "PRESENT_ASK")?)?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i242.push(rt::g_checked(n::G__RACE_COMPARED_CARD, "_RACE_COMPARED_CARD")?);
i242.push(rt::g_checked(n::G__A_SHORTER_RACE_CARD, "_A_SHORTER_RACE_CARD")?); i242 }));
    Ok(())
}

fn init_3() -> R<()> {
    let mut y247 = rt::g_checked(n::G_ENTRIES, "ENTRIES")?;
    let z247 = V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 589 /* cycle-duration */).clone(), rt::k(K + 590).clone(), rt::k(K + 591).clone(), rt::k(K + 592).clone(), V::Int(0), rt::k(K + 593).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 594 /* swim-mile */).clone(), rt::k(K + 595).clone(), rt::k(K + 596).clone(), rt::k(K + 597).clone(), V::Int(2), rt::k(K + 598).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 599 /* run-to-lose-weight */).clone(), rt::k(K + 600).clone(), rt::k(K + 601).clone(), rt::k(K + 602).clone(), V::Int(1), rt::k(K + 603).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 604 /* couch-to-5k */).clone(), rt::k(K + 605).clone(), rt::k(K + 606).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 607 /* five-a-side-kit */).clone(), rt::k(K + 608).clone(), rt::k(K + 609).clone(), rt::k(K + 610).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 611 /* detraining */).clone(), rt::k(K + 612).clone(), rt::k(K + 613).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 614 /* start-boxing */).clone(), rt::k(K + 615).clone(), rt::k(K + 616).clone(), rt::k(K + 617).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_a_line_about_a_box), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 618 /* sports-results */).clone(), rt::k(K + 619).clone(), rt::g(n::G__cant_see_the_score), rt::k(K + 620).clone(), V::Int(0), rt::k(K + 621).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]);
    rt::iadd(&mut y247, &z247)?;
    rt::gset(n::G_ENTRIES, y247);
    Ok(())
}

fn init_4() -> R<()> {
    let mut y248 = rt::g_checked(n::G_ENTRIES, "ENTRIES")?;
    let z248 = V::list({ let mut i249: Vec<V> = Vec::new();
i249.push(crate::knowledge::lookup::entry(&[rt::k(K + 622 /* back-to-running */).clone(), rt::k(K + 623).clone(), rt::k(K + 624).clone(), rt::k(K + 625).clone(), V::Int(4), rt::k(K + 626).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i249.push(crate::knowledge::lookup::entry(&[rt::k(K + 627 /* stress-fracture */).clone(), rt::k(K + 628).clone(), rt::k(K + 629).clone(), rt::k(K + 630).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i249.push(crate::knowledge::lookup::entry(&[rt::k(K + 631 /* goggles-that-fog */).clone(), rt::k(K + 632).clone(), rt::g(n::G__goggles_fog), rt::k(K + 633).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G_the_goggles_are_for_swimming), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i249.push(crate::knowledge::lookup::entry(&[rt::k(K + 634 /* basketball-layup */).clone(), rt::k(K + 635).clone(), rt::k(K + 636).clone(), rt::k(K + 637).clone(), V::Int(0), rt::k(K + 638).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i249.push(crate::knowledge::lookup::entry(&[rt::k(K + 639 /* spin-a-cricket-ball */).clone(), rt::k(K + 640).clone(), rt::k(K + 641).clone(), rt::k(K + 642).clone(), V::Int(2), rt::k(K + 638).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i249.push(crate::knowledge::lookup::entry(&[rt::k(K + 643 /* tennis-backhand */).clone(), rt::k(K + 644).clone(), rt::k(K + 645).clone(), rt::k(K + 646).clone(), V::Int(2), rt::k(K + 638).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i249.push(crate::knowledge::lookup::entry(&[rt::k(K + 647 /* rugby-drop-goal */).clone(), rt::k(K + 648).clone(), rt::k(K + 649).clone(), rt::k(K + 650).clone(), V::Int(2), rt::k(K + 638).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i249.push(crate::knowledge::lookup::entry(&[rt::k(K + 651 /* football-throw-in */).clone(), rt::k(K + 652).clone(), rt::k(K + 653).clone(), rt::k(K + 654).clone(), V::Int(0), rt::k(K + 638).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i249.push(crate::knowledge::lookup::entry(&[rt::k(K + 655 /* learn-to-skateboard */).clone(), rt::k(K + 656).clone(), rt::k(K + 657).clone(), rt::k(K + 658).clone(), V::Int(0), rt::k(K + 659).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i249.push(crate::knowledge::lookup::entry(&[rt::k(K + 660 /* snooker-break-off */).clone(), rt::k(K + 661).clone(), rt::k(K + 662).clone(), rt::k(K + 663).clone(), V::Int(0), rt::k(K + 638).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i249.push(crate::knowledge::lookup::entry(&[rt::k(K + 664 /* golf-putting */).clone(), rt::k(K + 665).clone(), rt::k(K + 666).clone(), rt::k(K + 667).clone(), V::Int(0), rt::k(K + 668).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i249.push(crate::knowledge::lookup::entry(&[rt::k(K + 669 /* tennis-get-better */).clone(), rt::k(K + 670).clone(), rt::k(K + 671).clone(), rt::k(K + 672).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i249.push(crate::knowledge::lookup::entry(&[rt::k(K + 673 /* first-touch */).clone(), rt::k(K + 674).clone(), rt::k(K + 675).clone(), rt::k(K + 676).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i249.push(crate::knowledge::lookup::entry(&[rt::k(K + 677 /* dribbling */).clone(), rt::k(K + 678).clone(), rt::k(K + 679).clone(), rt::k(K + 680).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i249.push(crate::knowledge::lookup::entry(&[rt::k(K + 681 /* golf-swing */).clone(), rt::k(K + 682).clone(), rt::k(K + 683).clone(), rt::k(K + 684).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_put_is_not_a_putt), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i249.push(crate::knowledge::lookup::entry(&[rt::k(K + 685 /* cricket-get-better */).clone(), rt::k(K + 686).clone(), rt::g(n::G__cricket_better), rt::k(K + 687).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_game_and_not_another), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i249.push(crate::knowledge::lookup::entry(&[rt::k(K + 688 /* basketball-get-better */).clone(), rt::k(K + 689).clone(), rt::g(n::G__basketball_better), rt::k(K + 690).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i249.push(crate::knowledge::lookup::entry(&[rt::k(K + 691 /* darts-get-better */).clone(), rt::k(K + 692).clone(), rt::k(K + 693).clone(), rt::k(K + 694).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i249.push(crate::knowledge::lookup::entry(&[rt::k(K + 695 /* badminton-get-better */).clone(), rt::k(K + 696).clone(), rt::k(K + 697).clone(), rt::k(K + 698).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i249.push(crate::knowledge::lookup::entry(&[rt::k(K + 699 /* volleyball-serve */).clone(), rt::k(K + 700).clone(), rt::k(K + 701).clone(), rt::k(K + 702).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i249.push(crate::knowledge::lookup::entry(&[rt::k(K + 703 /* volleyball-get-better */).clone(), rt::k(K + 704).clone(), rt::k(K + 705).clone(), rt::k(K + 706).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i249.push(crate::knowledge::lookup::entry(&[rt::k(K + 707 /* rowing-technique */).clone(), rt::k(K + 708).clone(), rt::k(K + 709).clone(), rt::k(K + 710).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i249.push(crate::knowledge::lookup::entry(&[rt::k(K + 711 /* cycling-get-better */).clone(), rt::k(K + 712).clone(), rt::k(K + 713).clone(), rt::k(K + 714).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i249.push(crate::knowledge::lookup::entry(&[rt::k(K + 715 /* horse-riding */).clone(), rt::k(K + 716).clone(), rt::k(K + 717).clone(), rt::k(K + 718).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i249.push(crate::knowledge::lookup::entry(&[rt::k(K + 719 /* pool-table-get-better */).clone(), rt::k(K + 720).clone(), rt::k(K + 721).clone(), rt::k(K + 722).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i249.push(crate::knowledge::lookup::entry(&[rt::k(K + 723 /* run-form */).clone(), rt::k(K + 724).clone(), rt::k(K + 725).clone(), rt::k(K + 726).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?); i249 });
    rt::iadd(&mut y248, &z248)?;
    rt::gset(n::G_ENTRIES, y248);
    Ok(())
}

fn init_5() -> R<()> {
    let mut y250 = rt::g_checked(n::G_ENTRIES, "ENTRIES")?;
    let z250 = V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 727 /* tennis-love */).clone(), rt::k(K + 728).clone(), rt::k(K + 729).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 730 /* tennis-deuce */).clone(), rt::k(K + 731).clone(), rt::k(K + 732).clone(), rt::k(K + 733).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 734 /* snooker-frames */).clone(), rt::k(K + 735).clone(), rt::k(K + 736).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 737 /* football-subs */).clone(), rt::k(K + 738).clone(), rt::k(K + 739).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::k(K + 740).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 741 /* start-watching-football */).clone(), rt::k(K + 742).clone(), rt::k(K + 743).clone(), rt::k(K + 744).clone(), V::Int(0), rt::k(K + 745).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 746 /* transfer-window */).clone(), rt::k(K + 747).clone(), rt::k(K + 748).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 749 /* pit-stop */).clone(), rt::k(K + 750).clone(), rt::k(K + 751).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 752 /* rugby-knock-on */).clone(), rt::k(K + 753).clone(), rt::k(K + 754).clone(), rt::k(K + 755).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 756 /* rugby-lineout */).clone(), rt::k(K + 757).clone(), rt::k(K + 758).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 759 /* rugby-maul */).clone(), rt::k(K + 760).clone(), rt::k(K + 761).clone(), rt::k(K + 762).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]);
    rt::iadd(&mut y250, &z250)?;
    rt::gset(n::G_ENTRIES, y250);
    let mut y251 = rt::g_checked(n::G_ENTRIES, "ENTRIES")?;
    let z251 = V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 763 /* golf-grand-slam */).clone(), rt::k(K + 764).clone(), rt::k(K + 765).clone(), rt::k(K + 766).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 767 /* rugby-grand-slam */).clone(), rt::k(K + 768).clone(), rt::k(K + 769).clone(), rt::k(K + 770).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 771 /* nfl-length */).clone(), rt::k(K + 772).clone(), rt::k(K + 773).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]);
    rt::iadd(&mut y251, &z251)?;
    rt::gset(n::G_ENTRIES, y251);
    let mut y252 = rt::g_checked(n::G_ENTRIES, "ENTRIES")?;
    let z252 = V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 774 /* triple-crown */).clone(), rt::k(K + 775).clone(), rt::k(K + 776).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]);
    rt::iadd(&mut y252, &z252)?;
    rt::gset(n::G_ENTRIES, y252);
    let mut y253 = rt::g_checked(n::G_ENTRIES, "ENTRIES")?;
    let z253 = V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 777 /* squash-the-game */).clone(), rt::k(K + 778).clone(), rt::k(K + 779).clone(), rt::k(K + 780).clone(), V::Int(1), rt::k(K + 781).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 782 /* discus */).clone(), rt::k(K + 783).clone(), rt::g(n::G__a_circle_throw), rt::k(K + 784).clone(), V::Int(1), rt::k(K + 785).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 786 /* javelin */).clone(), rt::k(K + 787).clone(), rt::k(K + 788).clone(), rt::k(K + 789).clone(), V::Int(1), rt::k(K + 785).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 790 /* googly */).clone(), rt::k(K + 791).clone(), rt::k(K + 792).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::k(K + 793).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 794 /* running-injury */).clone(), rt::k(K + 795).clone(), rt::k(K + 796).clone(), rt::k(K + 797).clone(), V::Int(1), rt::k(K + 798).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 799 /* running-breathing */).clone(), rt::k(K + 800).clone(), rt::k(K + 801).clone(), rt::k(K + 802).clone(), V::Int(1), rt::k(K + 803).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 804 /* golf-handicap */).clone(), rt::k(K + 805).clone(), rt::k(K + 806).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::k(K + 807).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 808 /* triathlon-training */).clone(), rt::k(K + 809).clone(), rt::k(K + 810).clone(), rt::k(K + 811).clone(), V::Int(1), rt::k(K + 812).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 813 /* table-tennis */).clone(), rt::k(K + 814).clone(), rt::k(K + 815).clone(), rt::k(K + 816).clone(), V::Int(1), rt::k(K + 817).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]);
    rt::iadd(&mut y253, &z253)?;
    rt::gset(n::G_ENTRIES, y253);
    let mut y254 = rt::g_checked(n::G_ENTRIES, "ENTRIES")?;
    let z254 = V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 818 /* badminton-shots */).clone(), rt::k(K + 819).clone(), rt::k(K + 820).clone(), rt::k(K + 821).clone(), V::Int(1), rt::k(K + 822).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 823 /* netball-positions */).clone(), rt::k(K + 824).clone(), rt::k(K + 825).clone(), rt::k(K + 826).clone(), V::Int(2), rt::k(K + 827).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 828 /* golf-grip */).clone(), rt::k(K + 829).clone(), rt::k(K + 830).clone(), rt::k(K + 831).clone(), V::Int(2), rt::k(K + 832).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 833 /* watch-a-tournament */).clone(), rt::k(K + 834).clone(), rt::k(K + 835).clone(), rt::k(K + 836).clone(), V::Int(1), rt::k(K + 837).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]);
    rt::iadd(&mut y254, &z254)?;
    rt::gset(n::G_ENTRIES, y254);
    rt::gset(n::G__RACE_WORDS, rt::k(K + 838).clone());
    rt::gset(n::G__MATCH_WORDS, rt::k(K + 839).clone());
    rt::gset(n::G__GIG_WORDS, rt::k(K + 840).clone());
    rt::gset(n::G__FIREWORK_WORDS, rt::k(K + 841).clone());
    rt::gset(n::G__EVENT_START, rt::k(K + 842).clone());
    rt::gset(n::G__EVENT_START_GENERIC, rt::k(K + 843).clone());
    rt::gset(n::G__event_start, rt::def(&SIG__event_start, vec![], self::_event_start));
    let mut y255 = rt::g_checked(n::G_ENTRIES, "ENTRIES")?;
    let z255 = V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 844 /* event-start */).clone(), rt::k(K + 845).clone(), rt::g(n::G__event_start), rt::k(K + 846).clone(), V::Int(0), rt::k(K + 847).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]);
    rt::iadd(&mut y255, &z255)?;
    rt::gset(n::G_ENTRIES, y255);
    rt::gset(n::G__BALL_ASK, rt::k(K + 848).clone());
    Ok(())
}

fn init_6() -> R<()> {
    let mut y256 = rt::g_checked(n::G_ENTRIES, "ENTRIES")?;
    let z256 = V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 849 /* penalty-kick */).clone(), rt::k(K + 850).clone(), rt::k(K + 851).clone(), rt::k(K + 852).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 853 /* save-a-penalty */).clone(), rt::k(K + 854).clone(), rt::k(K + 855).clone(), rt::k(K + 856).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 857 /* corner-kick */).clone(), rt::k(K + 858).clone(), rt::k(K + 859).clone(), rt::k(K + 860).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 861 /* volley-a-football */).clone(), rt::k(K + 862).clone(), rt::k(K + 863).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 864 /* head-a-football */).clone(), rt::k(K + 865).clone(), rt::k(K + 866).clone(), rt::k(K + 867).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 868 /* juggle-a-football */).clone(), rt::k(K + 869).clone(), rt::k(K + 870).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 871 /* strike-a-ball-with-the-laces */).clone(), rt::k(K + 872).clone(), rt::k(K + 873).clone(), rt::k(K + 874).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 875 /* match-tickets */).clone(), rt::k(K + 876).clone(), rt::k(K + 877).clone(), rt::k(K + 878).clone(), V::Int(2), rt::k(K + 879).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 880 /* referee-a-football-match */).clone(), rt::k(K + 881).clone(), rt::k(K + 882).clone(), rt::k(K + 883).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 884 /* referee-pay */).clone(), rt::k(K + 885).clone(), rt::k(K + 886).clone(), rt::k(K + 887).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 888 /* kit-for-a-wet-match */).clone(), V::tuple(vec![rt::g_checked(n::G__WET_MATCH_SPORT, "_WET_MATCH_SPORT")?, rt::add(&rt::g_checked(n::G__WET_MATCH_WEAR, "_WET_MATCH_WEAR")?, &rt::g_checked(n::G__WET_MATCH_WEATHER, "_WET_MATCH_WEATHER")?)?]), rt::g(n::G__kit_for_a_wet_match), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(3), rt::g_checked(n::G__WET_MATCH_WEAR, "_WET_MATCH_WEAR")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_wet_match), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]);
    rt::iadd(&mut y256, &z256)?;
    rt::gset(n::G_ENTRIES, y256);
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    init_1()?;
    init_2()?;
    init_3()?;
    init_4()?;
    init_5()?;
    init_6()?;
    Ok(())
}
