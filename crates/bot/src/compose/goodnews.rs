//! Generated from `bot/compose/goodnews.py` by tools/py2rs.py.
//!
//! Good news said as an event, not as a feeling.
//!
//! `POSITIVE_CUES` is a list of words, and it catches "i passed", "we won", "we're pregnant". What it
//! misses is the way people actually tell you about a good thing: the event is in a phrase and every
//! word of it is plain. "my sister had her baby yesterday", "we got the keys on friday", "he got into
//! his first choice" are all good news with nothing in `POSITIVE_CUES` to notice it, so the line fell
//! through to the neutral pool - and, since the acknowledgement landed, to the fact read back:
//! "Noted: your sister had her baby yesterday" is a filing cabinet, not a friend.
//!
//! This module notices those events. It only says "this is good news"; the words of the reply belong
//! to the composer, so the congrats line can change without touching this file. Run it alone:
//!
//!     python -m bot.compose.goodnews "my sister had her baby yesterday"

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 35;
const K: u32 = 4513;

/// Where this module keeps its names.
pub mod n {
    pub const G_datetime: u32 = 6356;
    pub const G_re: u32 = 6357;
    pub const G_NEARLY: u32 = 6358;
    pub const G_doubted: u32 = 6359;
    pub const G_reads_as_someones_death: u32 = 6360;
    pub const G__MONTH: u32 = 6361;
    pub const G__WEEKDAY: u32 = 6362;
    pub const G__A_DATE: u32 = 6363;
    pub const G__DUE: u32 = 6364;
    pub const G__WHEN_DUE: u32 = 6365;
    pub const G__WHO_DUE: u32 = 6366;
    pub const G__PERSON_DUE: u32 = 6367;
    pub const G_BABY: u32 = 6368;
    pub const G__A_CLASS: u32 = 6369;
    pub const G__MY_OWN: u32 = 6370;
    pub const G__A_COUNT: u32 = 6371;
    pub const G__A_COURSE: u32 = 6372;
    pub const G_PASSED: u32 = 6373;
    pub const G_WIN: u32 = 6374;
    pub const G__SAID: u32 = 6375;
    pub const G__PRAISING: u32 = 6376;
    pub const G__AWARD: u32 = 6377;
    pub const G__I_PRAISED: u32 = 6378;
    pub const G_PRAISED: u32 = 6379;
    pub const G_GOOD: u32 = 6380;
    pub const G_ARRIVED: u32 = 6381;
    pub const G_HAVE_GOT: u32 = 6382;
    pub const G_NEWS_OF_IT: u32 = 6383;
    pub const G_MOVED_IN: u32 = 6384;
    pub const G_ANIMAL_THING: u32 = 6385;
    pub const G_HOME_WORK: u32 = 6386;
    pub const G_HOME_THING: u32 = 6387;
    pub const G_OBJECT_THING: u32 = 6388;
    pub const G_NOT_AN_ARRIVAL: u32 = 6389;
    pub const G_THING_STOPS: u32 = 6390;
    pub const G_FAULT: u32 = 6391;
    pub const G_NEW_ANIMAL: u32 = 6392;
    pub const G_NEW_HOME: u32 = 6393;
    pub const G_NEW_PLACE: u32 = 6394;
    pub const G_NEW_THING: u32 = 6395;
    pub const G_A_POINTER_IN_FRONT: u32 = 6396;
    pub const G__bare: u32 = 6397;
    pub const G__thing_words: u32 = 6398;
    pub const G_new_thing: u32 = 6399;
    pub const G_new_thing_replies: u32 = 6400;
    pub const G_ORDINAL_DAY: u32 = 6401;
    pub const G_OCCASION: u32 = 6402;
    pub const G_NOT_AN_OCCASION: u32 = 6403;
    pub const G_SOMEONE_LEFT: u32 = 6404;
    pub const G_LET_DOWN: u32 = 6405;
    pub const G_RELATION_BEFORE_DAY: u32 = 6406;
    pub const G_FAMILY: u32 = 6407;
    pub const G__the_person_word: u32 = 6408;
    pub const G_someone_elses_occasion: u32 = 6409;
    pub const G_reads_as_an_occasion: u32 = 6410;
    pub const G_NOT_NEWS: u32 = 6411;
    pub const G_NOT_QUITE: u32 = 6412;
    pub const G_A_TURN_IN_THE_TALE: u32 = 6413;
    pub const G_A_SETBACK_AFTER_THE_WIN: u32 = 6414;
    pub const G_A_GOOD_ENDING: u32 = 6415;
    pub const G_BAD: u32 = 6416;
    pub const G_A_GAP_WITHOUT_A_NO: u32 = 6417;
    pub const G_RECOVERY: u32 = 6418;
    pub const G_ABOUT_THEM: u32 = 6419;
    pub const G_CONDITIONAL: u32 = 6420;
    pub const G_PASS_PARTICLE: u32 = 6421;
    pub const G_PASS_TAKEN: u32 = 6422;
    pub const G__a_hand_over: u32 = 6423;
    pub const G_reads_as_a_pass: u32 = 6424;
    pub const G_NEWS_ASK: u32 = 6425;
    pub const G_NEWS_WORD: u32 = 6426;
    pub const G_WORLD_NEWS: u32 = 6427;
    pub const G__STANDIN: u32 = 6428;
    pub const G_NEWS_FRAME: u32 = 6429;
    pub const G_HANDED_OVER: u32 = 6430;
    pub const G_NEWS_IDIOM: u32 = 6431;
    pub const G_NEWS_IDIOM_TAIL: u32 = 6432;
    pub const G__an_idiom_standing_alone: u32 = 6433;
    pub const G_WHAT_HAPPENED_ASK: u32 = 6434;
    pub const G_asks_for_news: u32 = 6435;
    pub const G__AHEAD: u32 = 6436;
    pub const G__COUNTED_UP: u32 = 6437;
    pub const G__A_PERSON: u32 = 6438;
    pub const G__AN_AGE_SAID: u32 = 6439;
    pub const G__COMING_UP: u32 = 6440;
    pub const G__SOON_ITSELF: u32 = 6441;
    pub const G__ALREADY: u32 = 6442;
    pub const G__DREAD: u32 = 6443;
    pub const G__NOT_HAPPENING: u32 = 6444;
    pub const G__BARELY_ASKED: u32 = 6445;
    pub const G__MONEY: u32 = 6446;
    pub const G__CLAUSE_BREAK: u32 = 6447;
    pub const G__a_money_clause: u32 = 6448;
    pub const G__AHEAD_SPAN: u32 = 6449;
    pub const G__DONE_ALREADY: u32 = 6450;
    pub const G_ahead_of_now: u32 = 6451;
    pub const G_reads_as_news_to_come: u32 = 6452;
    pub const G__the_number_counts_a_life: u32 = 6453;
    pub const G__A_WIN: u32 = 6454;
    pub const G__A_MEDIUM: u32 = 6455;
    pub const G__ENTERED_IT: u32 = 6456;
    pub const G__A_MESSAGE_THAT_CLAIMS_A_WIN: u32 = 6457;
    pub const G__A_WIN_THEN_A_MESSAGE: u32 = 6458;
    pub const G__ASKS_FOR_SOMETHING_BACK: u32 = 6459;
    pub const G__NEVER_ENTERED: u32 = 6460;
    pub const G__ABOUT_THE_WIN: u32 = 6461;
    pub const G__A_RELATIVE_TOLD_ME: u32 = 6462;
    pub const G_reads_as_a_prize_in_a_message: u32 = 6463;
    pub const G_A_YEAR_AFTER: u32 = 6464;
    pub const G_JUST_HAPPENED: u32 = 6465;
    pub const G_a_year_behind: u32 = 6466;
    pub const G_YEARS_BACK_LINES: u32 = 6467;
    pub const G_SAYS_IT_IN_THE_PRESENT: u32 = 6468;
    pub const G_reply_for_a_year_ago: u32 = 6469;
    pub const G_reply_for_a_win_from_a_past_year: u32 = 6470;
    pub const G_the_cheer_was_this_pool: u32 = 6471;
    pub const G__A_CHEER: u32 = 6472;
    pub const G_reads_as_a_congratulation: u32 = 6473;
    pub const G__AN_ATTEMPT: u32 = 6474;
    pub const G__A_NUMBER: u32 = 6475;
    pub const G__A_SCORE: u32 = 6476;
    pub const G__OR_A_SCORE: u32 = 6477;
    pub const G__A_CLOCK_MINUTES: u32 = 6478;
    pub const G__AN_HOUR: u32 = 6479;
    pub const G__A_CLOCK: u32 = 6480;
    pub const G__A_WEIGHT: u32 = 6481;
    pub const G__AROUND_THE_FIGURES: u32 = 6482;
    pub const G__A_FIGURE_IN_THE_LINE: u32 = 6483;
    pub const G__only_the_arrivals_figures: u32 = 6484;
    pub const G__ASKS_OR_THANKS: u32 = 6485;
    pub const G_MORE_OF_THE_NEWS: u32 = 6486;
    pub const G_MORE_OF_THE_NEWS_SCORE: u32 = 6487;
    pub const G_MORE_OF_THE_NEWS_ARRIVAL: u32 = 6488;
    pub const G__MORE_OF_THE_NEWS_MARKS: u32 = 6489;
    pub const G_reads_as_the_detail_line: u32 = 6490;
    pub const G_the_reply_just_cheered: u32 = 6491;
    pub const G_a_detail_of_the_news: u32 = 6492;
    pub const G_a_birth_just_announced: u32 = 6493;
    pub const G_reads_as_a_detail_of_the_news: u32 = 6494;
    pub const G_reads_as_good_news: u32 = 6495;
    pub const G_NOBODY: u32 = 6496;
    pub const G__TOLD: u32 = 6497;
    pub const G_NOBODY_SAID_ANYTHING: u32 = 6498;
    pub const G_CLAUSE: u32 = 6499;
    pub const G_SPEAKER: u32 = 6500;
    pub const G__the_speaker_is_the_quiet_one: u32 = 6501;
    pub const G_TAKES_A_CLAUSE: u32 = 6502;
    pub const G_SILENCE_WORDS: u32 = 6503;
    pub const G_CLAUSE_STOPS: u32 = 6504;
    pub const G__the_silence_is_the_whole_of_it: u32 = 6505;
    pub const G_reads_as_a_win_a_cost_came_with: u32 = 6506;
    pub const G_reads_as_a_win_nobody_noticed: u32 = 6507;
    pub const G_NEGATED: u32 = 6508;
    pub const G_DENIED: u32 = 6509;
    pub const G__denied: u32 = 6510;
    pub const G_reads_as_recovery: u32 = 6511;
    pub const G_SETTLED: u32 = 6512;
    pub const G_WORRY_WORDS: u32 = 6513;
    pub const G_worry_on_the_table: u32 = 6514;
    pub const G_ASK_OPEN: u32 = 6515;
    pub const G_BARE_GONE: u32 = 6516;
    pub const G_BODY_GAVE_WAY: u32 = 6517;
    pub const G_the_tail_adds_nothing: u32 = 6518;
    pub const G__a_bare_gone_is_not_the_news: u32 = 6519;
    pub const G_SETTLED_TAIL: u32 = 6520;
    pub const G_the_news_is_the_whole_of_it: u32 = 6521;
    pub const G_CLEAR_RESULT: u32 = 6522;
    pub const G_CLEAR_TAIL: u32 = 6523;
    pub const G_NOT_CLEAR: u32 = 6524;
    pub const G_reads_as_a_clear_result: u32 = 6525;
    pub const G_reads_as_settled: u32 = 6526;
    pub const G_sys: u32 = 6527;
    pub const G_line: u32 = 6528;
    pub const G_low: u32 = 6529;
}


/// The word without a plural ending, so "two puppies" names a puppy.
///
/// The thing lists are all written in the singular, and a line about two of something says the
/// plural - "we got two crates", "one of those baby monitors" - so a plural was never read as a
/// thing that arrived, and the news got a receipt instead of a question about it.
pub fn _bare(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    if (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(3))? && rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 0 /* ies */).clone()], &[])?)) {
        return Ok(rt::add(&rt::slice(&v_word, &V::None, &V::Int(-3), &V::None)?, rt::k(K + 1 /* y */))?);
    }
    if (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(3))? && rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 2 /* es */).clone()], &[])?) && rt::contains(rt::k(K + 3 /* sxz */), &rt::index(&v_word, &V::Int(-3))?)?) {
        return Ok(rt::slice(&v_word, &V::None, &V::Int(-2), &V::None)?);
    }
    if (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(3))? && rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 4 /* s */).clone()], &[])?) && !rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 5 /* ss */).clone()], &[])?)) {
        return Ok(rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?);
    }
    return Ok(v_word.clone());
}
static SIG__bare: rt::Sig = rt::Sig { name: "_bare", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The thing that arrived, cut at the first word that is not part of its name.
pub fn _thing_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_match = a[0].clone();
    let mut v_kept = V::Undef;
    let mut v_said = V::Undef;
    let mut v_word = V::Undef;
    let mut v_bare = V::Undef;
    v_kept = V::list(vec![]);
    v_said = rt::method(&rt::g(n::G_A_POINTER_IN_FRONT), "sub", &[rt::k(K + 6 /*  */).clone(), { let o1 = rt::method(&v_match, "group", &[rt::k(K + 7 /* thing */).clone()], &[])?; if rt::truthy(&o1) { o1 } else { rt::k(K + 6 /*  */).clone() } }], &[])?;
    'l3: for x2 in rt::iter(&rt::split(&v_said)?)? {
        v_word = x2;
        v_bare = rt::method(&v_word, "strip", &[rt::k(K + 8 /* .,!?;:\"' */).clone()], &[])?;
        if (!rt::truthy(&v_bare) || rt::contains(&rt::g(n::G_THING_STOPS), &v_bare)? || rt::contains(&rt::g(n::G_NOT_AN_ARRIVAL), &v_bare)? || rt::eq(&V::int(rt::len(&v_kept)?), &V::Int(3))) {
            break 'l3;
        }
        let _ = rt::method(&v_kept, "append", &[v_bare.clone()], &[])?;
    }
    return Ok(rt::method(rt::k(K + 9 /*   */), "join", &[v_kept.clone()], &[])?);
}
static SIG__thing_words: rt::Sig = rt::Sig { name: "_thing_words", params: &["match"], positional: 1, vararg: false, kwarg: false };

/// The kind and name of a thing that has just arrived, or None.
///
/// Returns `{"kind": "animal"|"home"|"place"|"thing", "thing": "rescue greyhound"}`, so the
/// caller can ask a question about the thing without reading the line again.
pub fn new_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_match = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_words = V::Undef;
    if !rt::truthy(&v_clean) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_NOT_NEWS), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_BAD), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_FAULT), "search", &[v_clean.clone()], &[])?) || rt::truthy(&crate::compose::doubted(&[v_clean.clone(), V::Int(4)])?)) {
        return Ok(V::None);
    }
    v_said = v_clean.clone();
    if (rt::truthy(&rt::method(&rt::g(n::G_HAVE_GOT), "search", &[v_said.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_NEWS_OF_IT), "search", &[v_said.clone()], &[])?)) {
        v_said = rt::method(&rt::g(n::G_HAVE_GOT), "sub", &[rt::k(K + 10 /* \\g<who> got */).clone(), v_said.clone()], &[])?;
    }
    if rt::truthy(&rt::method(&rt::g(n::G_MOVED_IN), "search", &[v_said.clone()], &[])?) {
        return Ok({ let mut d4 = rt::Dict::default();
rt::dict_put(&mut d4, rt::k(K + 11 /* kind */).clone(), rt::k(K + 12 /* place */).clone())?;
rt::dict_put(&mut d4, rt::k(K + 7 /* thing */).clone(), rt::k(K + 6 /*  */).clone())?;
V::dict(d4) });
    }
    'l6: for x5 in rt::iter(&rt::g(n::G_ARRIVED))? {
        v_pattern = x5;
        v_match = rt::method(&v_pattern, "search", &[v_said.clone()], &[])?;
        if !rt::truthy(&v_match) {
            continue 'l6;
        }
        v_thing = self::_thing_words(&[v_match.clone()])?;
        if (!rt::truthy(&v_thing) || rt::contains(rt::k(K + 13), &v_thing)?) {
            continue 'l6;
        }
        v_words = rt::b(B::set, &[rt::split(&v_thing)?], &[])?;
        let z7 = V::set({ let mut t8 = rt::Set::default();
        for x9 in rt::iter(&v_words)? {
        let v_word = x9;
        let y8 = self::_bare(&[v_word.clone()])?;
        rt::set_put(&mut t8, y8)?;
        }
t8 });
        rt::ior(&mut v_words, &z7)?;
        if rt::meets(&v_words, &rt::g(n::G_NOT_AN_ARRIVAL))? {
            continue 'l6;
        }
        if !rt::meets(&v_words, &rt::bit_or(&rt::bit_or(&rt::g(n::G_ANIMAL_THING), &rt::g(n::G_HOME_THING))?, &rt::g(n::G_OBJECT_THING))?)? {
            continue 'l6;
        }
        if rt::meets(&v_words, &rt::g(n::G_ANIMAL_THING))? {
            return Ok({ let mut d10 = rt::Dict::default();
rt::dict_put(&mut d10, rt::k(K + 11 /* kind */).clone(), rt::k(K + 14 /* animal */).clone())?;
rt::dict_put(&mut d10, rt::k(K + 7 /* thing */).clone(), v_thing.clone())?;
V::dict(d10) });
        }
        if rt::meets(&v_words, &rt::g(n::G_HOME_WORK))? {
            return Ok({ let mut d11 = rt::Dict::default();
rt::dict_put(&mut d11, rt::k(K + 11 /* kind */).clone(), rt::k(K + 15 /* home */).clone())?;
rt::dict_put(&mut d11, rt::k(K + 7 /* thing */).clone(), v_thing.clone())?;
V::dict(d11) });
        }
        if rt::meets(&v_words, &rt::g(n::G_HOME_THING))? {
            return Ok({ let mut d12 = rt::Dict::default();
rt::dict_put(&mut d12, rt::k(K + 11 /* kind */).clone(), rt::k(K + 7 /* thing */).clone())?;
rt::dict_put(&mut d12, rt::k(K + 7 /* thing */).clone(), v_thing.clone())?;
V::dict(d12) });
        }
        return Ok({ let mut d13 = rt::Dict::default();
rt::dict_put(&mut d13, rt::k(K + 11 /* kind */).clone(), rt::k(K + 7 /* thing */).clone())?;
rt::dict_put(&mut d13, rt::k(K + 7 /* thing */).clone(), v_thing.clone())?;
V::dict(d13) });
    }
    return Ok(V::None);
}
static SIG_new_thing: rt::Sig = rt::Sig { name: "new_thing", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The lines an arrival is answered with, the thing's name said back once.
pub fn new_thing_replies(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_arrived = a[0].clone();
    let mut v_kind = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_pool = V::Undef;
    v_kind = rt::get(&v_arrived, rt::k(K + 11 /* kind */))?;
    v_thing = { let o14 = rt::get(&v_arrived, rt::k(K + 7 /* thing */))?; if rt::truthy(&o14) { o14 } else { rt::k(K + 6 /*  */).clone() } };
    if rt::eq_str(&v_kind, "place") {
        return Ok(rt::g(n::G_NEW_PLACE));
    }
    v_pool = rt::method(&{ let mut d15 = rt::Dict::default();
rt::dict_put(&mut d15, rt::k(K + 14 /* animal */).clone(), rt::g(n::G_NEW_ANIMAL))?;
rt::dict_put(&mut d15, rt::k(K + 15 /* home */).clone(), rt::g(n::G_NEW_HOME))?;
V::dict(d15) }, "get", &[v_kind.clone(), rt::g(n::G_NEW_THING)], &[])?;
    return Ok(V::tuple({ let mut l16: Vec<V> = Vec::new();
    for x17 in rt::iter(&v_pool)? {
    let v_line = x17;
    l16.push(rt::method(&v_line, "format", &[], &[("thing", v_thing.clone())])?);
    }
l16 }));
}
static SIG_new_thing_replies: rt::Sig = rt::Sig { name: "new_thing_replies", params: &["arrived"], positional: 1, vararg: false, kwarg: false };

/// The relation word inside a possessive - "mums", "wifes", "son's" - or "".
pub fn _the_person_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    v_word = rt::lower(&rt::method(&rt::strip(&rt::str(&{ let o18 = v_word.clone(); if rt::truthy(&o18) { o18 } else { rt::k(K + 6 /*  */).clone() } }))?, "strip", &[rt::k(K + 16 /* ' */).clone()], &[])?)?;
    if rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 4 /* s */).clone()], &[])?) {
        v_word = rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?;
    }
    return Ok(v_word.clone());
}
static SIG__the_person_word: rt::Sig = rt::Sig { name: "_the_person_word", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// True when the day named belongs to somebody other than the person writing.
///
/// Only a relation in front of the day makes it somebody else's: "my sons birthday", "my best
/// friends anniversary". A day with nothing in front of it is theirs, and so is one described
/// rather than owned - "my 30th birthday", "my big birthday".
pub fn someone_elses_occasion(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_found = V::Undef;
    let mut v_words = V::Undef;
    v_text = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o19 = v_clean.clone(); if rt::truthy(&o19) { o19 } else { rt::k(K + 6 /*  */).clone() } }))?)?], &[])?;
    'l21: for x20 in rt::iter(&rt::method(&rt::g(n::G_RELATION_BEFORE_DAY), "finditer", &[v_text.clone()], &[])?)? {
        v_found = x20;
        v_words = rt::split(&{ let o22 = rt::method(&v_found, "group", &[rt::k(K + 17 /* whose */).clone()], &[])?; if rt::truthy(&o22) { o22 } else { rt::k(K + 6 /*  */).clone() } })?;
        if { let mut r23 = false;
        'g23: for x24 in rt::iter(&v_words)? {
        let v_word = x24;
        if rt::contains(&rt::g(n::G_FAMILY), &self::_the_person_word(&[v_word.clone()])?)? { r23 = true; break 'g23; }
        }
r23 } {
            return Ok(V::Bool(true));
        }
    }
    'l26: for x25 in rt::iter(&rt::method(&rt::g(n::G_ORDINAL_DAY), "finditer", &[v_text.clone()], &[])?)? {
        v_found = x25;
        if rt::contains(&rt::g(n::G_FAMILY), &self::_the_person_word(&[{ let o27 = rt::method(&v_found, "group", &[rt::k(K + 17 /* whose */).clone()], &[])?; if rt::truthy(&o27) { o27 } else { rt::k(K + 6 /*  */).clone() } }])?)? {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG_someone_elses_occasion: rt::Sig = rt::Sig { name: "someone_elses_occasion", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The occasion a line says is coming up - "birthday", "anniversary", "wedding" - or None.
///
/// The name is for the composer to pick the greeting with; this reader only says which occasion
/// the line is about, so the wording can change without touching this file.
pub fn reads_as_an_occasion(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_name = V::Undef;
    let mut v_pattern = V::Undef;
    v_text = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o28 = v_clean.clone(); if rt::truthy(&o28) { o28 } else { rt::k(K + 6 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_text) || rt::contains(&v_text, rt::k(K + 18 /* ? */))?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_NOT_AN_OCCASION), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_LET_DOWN), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_SOMEONE_LEFT), "search", &[v_text.clone()], &[])?) || rt::truthy(&crate::compose::doubted(&[v_text.clone(), V::Int(4)])?) || rt::truthy(&rt::method(&rt::g(n::G_BAD), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    'l30: for x29 in rt::iter(&rt::g(n::G_OCCASION))? {
        let w31 = x29;
        let u31 = rt::unpack(&w31, 2)?;
        v_name = u31[0].clone();
        v_pattern = u31[1].clone();
        if rt::truthy(&rt::method(&v_pattern, "search", &[v_text.clone()], &[])?) {
            return Ok(v_name.clone());
        }
    }
    if rt::truthy(&rt::method(&rt::g(n::G_ORDINAL_DAY), "search", &[v_text.clone()], &[])?) {
        return Ok(rt::k(K + 19 /* birthday */).clone());
    }
    return Ok(V::None);
}
static SIG_reads_as_an_occasion: rt::Sig = rt::Sig { name: "reads_as_an_occasion", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when a "passed" in these words hands something over rather than reports a result.
pub fn _a_hand_over(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_i = V::Undef;
    let mut v_word = V::Undef;
    let mut v_after = V::Undef;
    let mut v_thing = V::Undef;
    'l33: for x32 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w34 = x32;
        let u34 = rt::unpack(&w34, 2)?;
        v_i = u34[0].clone();
        v_word = u34[1].clone();
        if !rt::contains(rt::k(K + 20), &v_word)? {
            continue 'l33;
        }
        v_after = rt::slice(&v_words, &rt::add(&v_i, &V::Int(1))?, &rt::add(&v_i, &V::Int(4))?, &V::None)?;
        if !rt::truthy(&v_after) {
            continue 'l33;
        }
        if rt::contains(&rt::g(n::G_PASS_PARTICLE), &rt::index(&v_after, &V::Int(0))?)? {
            return Ok(V::Bool(true));
        }
        v_thing = if (rt::contains(rt::k(K + 21), &rt::index(&v_after, &V::Int(0))?)? && rt::gt(&V::int(rt::len(&v_after)?), &V::Int(1))?) { rt::index(&v_after, &V::Int(1))? } else { rt::index(&v_after, &V::Int(0))? };
        if rt::contains(&rt::g(n::G_PASS_TAKEN), &v_thing)? {
            return Ok(V::Bool(true));
        }
        if (rt::eq_str(&rt::index(&v_after, &V::Int(0))?, "it") && rt::gt(&V::int(rt::len(&v_after)?), &V::Int(1))? && rt::contains(&rt::g(n::G_PASS_PARTICLE), &rt::index(&v_after, &V::Int(1))?)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_hand_over: rt::Sig = rt::Sig { name: "_a_hand_over", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// Whether the line reports a pass: "i passed my driving test", "i passed".
///
/// A bare "passed" with a thing after it is a hand-over, not a result, and a question is a
/// question ("did you pass"), so neither is one.
pub fn reads_as_a_pass(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_words = V::Undef;
    if !rt::truthy(&v_clean) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_NOT_NEWS), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NOT_QUITE), "search", &[v_clean.clone()], &[])?) || rt::truthy(&crate::compose::doubted(&[v_clean.clone(), V::Int(4)])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::reads_as_a_win_nobody_noticed(&[v_clean.clone()])?) {
        return Ok(V::Bool(false));
    }
    v_words = V::list({ let mut l35: Vec<V> = Vec::new();
    for x36 in rt::iter(&rt::split(&v_clean)?)? {
    let v_w = x36;
    l35.push(rt::method(&v_w, "strip", &[rt::k(K + 8 /* .,!?;:\"' */).clone()], &[])?);
    }
l35 });
    if rt::truthy(&self::_a_hand_over(&[v_words.clone()])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r37 = false;
    'g37: for x38 in rt::iter(&rt::g(n::G_PASSED))? {
    let v_pattern = x38;
    if rt::truthy(&rt::method(&v_pattern, "search", &[v_clean.clone()], &[])?) { r37 = true; break 'g37; }
    }
r37 }));
}
static SIG_reads_as_a_pass: rt::Sig = rt::Sig { name: "reads_as_a_pass", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when nothing after the idiom names a thing of its own.
pub fn _an_idiom_standing_alone(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_low = a[0].clone();
    let mut v_end = a[1].clone();
    let mut v_tail = V::Undef;
    v_tail = V::list({ let mut l39: Vec<V> = Vec::new();
    for x40 in rt::iter(&rt::split(&rt::slice(&v_low, &v_end, &V::None, &V::None)?)?)? {
    let v_w = x40;
    l39.push(rt::method(&v_w, "strip", &[rt::k(K + 8 /* .,!?;:\"' */).clone()], &[])?);
    }
l39 });
    return Ok(V::Bool({ let mut r41 = true;
    'g41: for x42 in rt::iter(&v_tail)? {
    let v_w = x42;
    if !rt::truthy(&v_w) { continue; }
    if !rt::contains(&rt::g(n::G_NEWS_IDIOM_TAIL), &v_w)? { r41 = false; break 'g41; }
    }
r41 }));
}
static SIG__an_idiom_standing_alone: rt::Sig = rt::Sig { name: "_an_idiom_standing_alone", params: &["low", "end"], positional: 2, vararg: false, kwarg: false };

/// Whether the line asks for the news rather than telling it.
pub fn asks_for_news(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_idiom = V::Undef;
    let mut v_words = V::Undef;
    if !rt::truthy(&v_clean) {
        return Ok(V::Bool(false));
    }
    v_low = rt::lower(&rt::method(&rt::strip(&v_clean)?, "rstrip", &[rt::k(K + 23 /* ?!. */).clone()], &[])?)?;
    v_idiom = rt::method(&rt::g(n::G_NEWS_IDIOM), "match", &[v_low.clone()], &[])?;
    if (rt::truthy(&v_idiom) && rt::truthy(&self::_an_idiom_standing_alone(&[v_low.clone(), rt::method(&v_idiom, "end", &[], &[])?])?)) {
        return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_HANDED_OVER), "search", &[v_low.clone()], &[])?)));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_WHAT_HAPPENED_ASK), "match", &[v_low.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G_NEWS_ASK), "match", &[v_low.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_NEWS_WORD), "search", &[v_low.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::contains(&v_low, rt::k(K + 24 /* news */))? {
        if rt::truthy(&rt::method(&rt::g(n::G_WORLD_NEWS), "search", &[v_low.clone()], &[])?) {
            return Ok(V::Bool(false));
        }
    } else {
        if !rt::truthy(&rt::method(&rt::g(n::G__STANDIN), "search", &[v_low.clone()], &[])?) {
            return Ok(V::Bool(false));
        }
    }
    if rt::truthy(&rt::method(&rt::g(n::G_HANDED_OVER), "search", &[v_low.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_words = V::list({ let mut l43: Vec<V> = Vec::new();
    for x44 in { let mut l45: Vec<V> = Vec::new();
    for x46 in rt::iter(&rt::split(&v_low)?)? {
    let v_w = x46;
    l45.push(rt::method(&v_w, "strip", &[rt::k(K + 8 /* .,!?;:\"' */).clone()], &[])?);
    }
l45 }.into_iter() {
    let v_word = x44;
    if !rt::truthy(&v_word) { continue; }
    l43.push(v_word.clone());
    }
l43 });
    if { let mut r47 = true;
    'g47: for x48 in rt::iter(&v_words)? {
    let v_word = x48;
    if !rt::contains(&rt::g(n::G_NEWS_FRAME), &v_word)? { r47 = false; break 'g47; }
    }
r47 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::contains(rt::k(K + 25), &rt::index(&v_words, &V::Int(0))?)?));
}
static SIG_asks_for_news: rt::Sig = rt::Sig { name: "asks_for_news", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when a clause of the line counts something in money rather than in years.
pub fn _a_money_clause(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_clause = V::Undef;
    'l51: for x49 in rt::iter(&rt::method(&rt::g(n::G__CLAUSE_BREAK), "split", &[{ let o50 = v_clean.clone(); if rt::truthy(&o50) { o50 } else { rt::k(K + 6 /*  */).clone() } }], &[])?)? {
        v_clause = x49;
        if (rt::truthy(&rt::method(&rt::g(n::G__MONEY), "search", &[v_clause.clone()], &[])?) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 26 /* \\d */).clone(), v_clause.clone()], &[])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_money_clause: rt::Sig = rt::Sig { name: "_a_money_clause", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// Whether the line puts its thing ahead of now, by a date or by a span of time.
///
/// Only the date half of `reads_as_news_to_come`: no view on whether the thing is good news, and
/// no view on whether it has already happened - every caller asks its own second question.
pub fn ahead_of_now(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_clean = V::Undef;
    v_clean = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o52 = v_text.clone(); if rt::truthy(&o52) { o52 } else { rt::k(K + 6 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_clean) || rt::contains(&v_clean, rt::k(K + 18 /* ? */))?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__DONE_ALREADY), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__AHEAD), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__AHEAD_SPAN), "search", &[v_clean.clone()], &[])?))));
}
static SIG_ahead_of_now: rt::Sig = rt::Sig { name: "ahead_of_now", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether the line puts a happy event ahead of now: a date and a thing still to happen.
pub fn reads_as_news_to_come(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_hits = V::Undef;
    if (!rt::truthy(&v_clean) || rt::contains(&v_clean, rt::k(K + 18 /* ? */))?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_BAD), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NOT_NEWS), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NOT_QUITE), "search", &[v_clean.clone()], &[])?) || rt::truthy(&crate::compose::doubted(&[v_clean.clone(), V::Int(4)])?) || rt::truthy(&crate::compose::badnews::reads_as_someones_death(&[v_clean.clone()])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__ALREADY), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__DREAD), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__NOT_HAPPENING), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__BARELY_ASKED), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (!rt::truthy(&rt::method(&rt::g(n::G__AHEAD), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__SOON_ITSELF), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 27 /* \\b(?:i|we|my|our|im|i'm|we're|were)\\b|\\bthe\\s+baby\\b */).clone(), v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_hits = V::list({ let mut l53: Vec<V> = Vec::new();
    for x54 in rt::iter(&rt::g(n::G__COMING_UP))? {
    let v_pattern = x54;
    if !rt::truthy(&rt::method(&v_pattern, "search", &[v_clean.clone()], &[])?) { continue; }
    l53.push(v_pattern.clone());
    }
l53 });
    if !rt::truthy(&v_hits) {
        return Ok(V::Bool(false));
    }
    if { let mut r55 = true;
    'g55: for x56 in rt::iter(&v_hits)? {
    let v_pattern = x56;
    if !rt::is(&v_pattern, &rt::g(n::G__COUNTED_UP)) { r55 = false; break 'g55; }
    }
r55 } {
        if (rt::truthy(&self::_a_money_clause(&[v_clean.clone()])?) || !rt::truthy(&self::_the_number_counts_a_life(&[v_clean.clone(), v_hits.clone()])?)) {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool(true));
}
static SIG_reads_as_news_to_come: rt::Sig = rt::Sig { name: "reads_as_news_to_come", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the counted number is somebody's age, not a rota or a timetable.
///
/// Read on the clause that carries the number, so an age beside another event still reads
/// ("my son is 5 next week and we are moving house"), and then on the whole line for a line that
/// says it is an age without a person in the same clause ("84 years old next tuesday").
pub fn _the_number_counts_a_life(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_hits = a[1].clone();
    let mut v_clause = V::Undef;
    if rt::truthy(&rt::method(&rt::g(n::G__AN_AGE_SAID), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    'l59: for x57 in rt::iter(&rt::method(&rt::g(n::G__CLAUSE_BREAK), "split", &[{ let o58 = v_clean.clone(); if rt::truthy(&o58) { o58 } else { rt::k(K + 6 /*  */).clone() } }], &[])?)? {
        v_clause = x57;
        if (rt::truthy(&rt::method(&rt::g(n::G__COUNTED_UP), "search", &[v_clause.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__A_PERSON), "search", &[v_clause.clone()], &[])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__the_number_counts_a_life: rt::Sig = rt::Sig { name: "_the_number_counts_a_life", params: &["clean", "hits"], positional: 2, vararg: false, kwarg: false };

/// True when the win in the line came to the person in a message they did not ask for.
pub fn reads_as_a_prize_in_a_message(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    if (!rt::truthy(&v_clean) || rt::truthy(&rt::method(&rt::g(n::G__ENTERED_IT), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__ABOUT_THE_WIN), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_RELATIVE_TOLD_ME), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__NEVER_ENTERED), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_MESSAGE_THAT_CLAIMS_A_WIN), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__A_WIN_THEN_A_MESSAGE), "search", &[v_clean.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__ASKS_FOR_SOMETHING_BACK), "search", &[v_clean.clone()], &[])?))));
}
static SIG_reads_as_a_prize_in_a_message: rt::Sig = rt::Sig { name: "reads_as_a_prize_in_a_message", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// Whether the line puts the thing in a year that has gone: "answered in 1998", "the class of 2015".
pub fn a_year_behind(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_today = a[1].clone();
    let mut v_when = V::Undef;
    let mut v_match = V::Undef;
    v_when = { let o60 = v_today.clone(); if rt::truthy(&o60) { o60 } else { rt::b(B::datetime_today, &[], &[])? } };
    'l63: for x61 in rt::iter(&rt::method(&rt::g(n::G_A_YEAR_AFTER), "finditer", &[rt::str(&{ let o62 = v_text.clone(); if rt::truthy(&o62) { o62 } else { rt::k(K + 6 /*  */).clone() } })], &[])?)? {
        v_match = x61;
        let r64: Result<(), rt::Exc> = 't64: {
            if rt::tr!('t64, rt::lt(&rt::tr!('t64, rt::b(B::int, &[rt::tr!('t64, rt::method(&v_match, "group", &[V::Int(1)], &[]))], &[])), &rt::tr!('t64, rt::getattr(&v_when, "year")))) {
                return Ok(V::Bool(true));
            }
            Ok(())
        };
        if let Err(e64) = r64 {
            if e64.is(&[rt::Kind::TypeError, rt::Kind::ValueError]) {
                continue 'l63;
            } else
            {
            return Err(e64);
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG_a_year_behind: rt::Sig = rt::Sig { name: "a_year_behind", params: &["text", "today"], positional: 2, vararg: false, kwarg: false };

/// The line for a win the person puts in a year that has gone, or None for another turn.
pub fn reply_for_a_year_ago(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_reply = a[1].clone();
    let mut v_memory = a[2].clone();
    if !(rt::truthy(&self::reads_as_a_congratulation(&[v_reply.clone()])?) || rt::truthy(&self::the_cheer_was_this_pool(&[v_memory.clone()])?)) {
        return Ok(V::None);
    }
    return Ok(self::reply_for_a_win_from_a_past_year(&[v_text.clone()])?);
}
static SIG_reply_for_a_year_ago: rt::Sig = rt::Sig { name: "reply_for_a_year_ago", params: &["text", "reply", "memory"], positional: 3, vararg: false, kwarg: false };

/// The line for a win the person puts in a year that has gone, or None for another line.
///
/// Whether the reply it would have got is a cheer is the caller's question, and the two callers
/// know it differently: `chat.py` has just picked the congratulations pool, and `greeting.py` has
/// the composer's reply in front of it. So this reads the line and nothing else.
pub fn reply_for_a_win_from_a_past_year(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    v_line = rt::str(&{ let o65 = v_text.clone(); if rt::truthy(&o65) { o65 } else { rt::k(K + 6 /*  */).clone() } });
    if !rt::truthy(&self::a_year_behind(&[v_line.clone(), V::None])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_JUST_HAPPENED), "search", &[rt::lower(&v_line)?], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_SAYS_IT_IN_THE_PRESENT), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    return Ok(rt::index(&rt::g(n::G_YEARS_BACK_LINES), &rt::rem(&rt::b(B::sum, &[rt::b(B::map, &[V::Builtin(B::ord), rt::lower(&rt::strip(&v_line)?)?], &[])?], &[])?, &V::int(rt::len(&rt::g(n::G_YEARS_BACK_LINES))?))?)?);
}
static SIG_reply_for_a_win_from_a_past_year: rt::Sig = rt::Sig { name: "reply_for_a_win_from_a_past_year", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether the reply the person just got came from the good-news pool, whatever it said.
///
/// A wording list over the composer's prose is always a month behind the prose, and the pool has
/// lines that no congratulations pattern reads ("Love that - well done. How are you celebrating?",
/// "Good stuff. That must be a weight off."). `chat._say` notes the pool where the reply is
/// chosen, and the arbiter keeps the notes of the module whose reply the person got, so the note
/// cannot be there for a reply another module gave.
pub fn the_cheer_was_this_pool(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_note = V::Undef;
    let mut v_turns = V::Undef;
    v_note = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 28 /* said_kind */))? } else { V::None };
    if (!rt::isa(&v_note, &[B::dict]) || !rt::eq_str(&rt::get(&v_note, rt::k(K + 11 /* kind */))?, "good_news")) {
        return Ok(V::Bool(false));
    }
    v_turns = rt::get(&v_memory, rt::k(K + 30 /* turns */))?;
    return Ok(V::Bool(rt::eq(&rt::get(&v_note, rt::k(K + 31 /* turn */))?, &if rt::isa(&v_turns, &[B::list]) { V::int(rt::len(&v_turns)?) } else { V::Int(0) })));
}
static SIG_the_cheer_was_this_pool: rt::Sig = rt::Sig { name: "the_cheer_was_this_pool", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Whether the composer's line is a cheer for something that has just happened.
pub fn reads_as_a_congratulation(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::str(&{ let o66 = v_reply.clone(); if rt::truthy(&o66) { o66 } else { rt::k(K + 6 /*  */).clone() } }))?], &[])?;
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__A_CHEER), "match", &[v_said.clone()], &[])?)));
}
static SIG_reads_as_a_congratulation: rt::Sig = rt::Sig { name: "reads_as_a_congratulation", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// Whether every word of the line is the sex, a figure, or the words that join them.
pub fn _only_the_arrivals_figures(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_word = V::Undef;
    let mut v_bare = V::Undef;
    'l69: for x67 in rt::iter(&rt::split(&rt::method(&rt::lower(&rt::str(&{ let o68 = v_said.clone(); if rt::truthy(&o68) { o68 } else { rt::k(K + 6 /*  */).clone() } }))?, "replace", &[rt::k(K + 32 /* ’ */).clone(), rt::k(K + 16 /* ' */).clone()], &[])?)?)? {
        v_word = x67;
        v_bare = rt::method(&v_word, "strip", &[rt::k(K + 33 /* .,!;:\"' */).clone()], &[])?;
        if (!rt::truthy(&v_bare) || rt::contains(&rt::g(n::G__AROUND_THE_FIGURES), &v_bare)?) {
            continue 'l69;
        }
        if rt::truthy(&rt::method(&rt::g(n::G__A_FIGURE_IN_THE_LINE), "fullmatch", &[v_bare.clone()], &[])?) {
            continue 'l69;
        }
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__only_the_arrivals_figures: rt::Sig = rt::Sig { name: "_only_the_arrivals_figures", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// Whether a reply is this module's own wording for a detail added to the news.
pub fn reads_as_the_detail_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::str(&{ let o70 = v_reply.clone(); if rt::truthy(&o70) { o70 } else { rt::k(K + 6 /*  */).clone() } }))?, "replace", &[rt::k(K + 32 /* ’ */).clone(), rt::k(K + 16 /* ' */).clone()], &[])?)?], &[])?;
    return Ok(V::Bool({ let mut r71 = false;
    'g71: for x72 in rt::iter(&rt::g(n::G__MORE_OF_THE_NEWS_MARKS))? {
    let v_mark = x72;
    if rt::contains(&v_said, &v_mark)? { r71 = true; break 'g71; }
    }
r71 }));
}
static SIG_reads_as_the_detail_line: rt::Sig = rt::Sig { name: "reads_as_the_detail_line", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// Whether the reply the person just got came from the good-news pool.
///
/// `the_cheer_was_this_pool` compares the note the composer makes with the number of turns, and a
/// note made while the reply is being chosen counts the turns before it, so on the turn after the
/// cheer it is one short. This reads the note the way the next turn finds it: one back from the
/// turn just finished, and from this module, so a note left by an older cheer cannot answer for
/// the reply in between.
pub fn the_reply_just_cheered(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_note = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_note = rt::get(&v_memory, rt::k(K + 28 /* said_kind */))?;
    v_turns = rt::get(&v_memory, rt::k(K + 30 /* turns */))?;
    if (!rt::isa(&v_note, &[B::dict]) || !rt::eq_str(&rt::get(&v_note, rt::k(K + 11 /* kind */))?, "good_news")) {
        return Ok(V::Bool(false));
    }
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(V::Bool(false));
    }
    v_last = rt::index(&v_turns, &V::Int(-1))?;
    if (!rt::isa(&v_last, &[B::dict]) || !rt::eq_str(&rt::str(&{ let o73 = rt::get(&v_last, rt::k(K + 35 /* module */))?; if rt::truthy(&o73) { o73 } else { rt::k(K + 6 /*  */).clone() } }), "chat")) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::eq(&rt::get(&v_note, rt::k(K + 31 /* turn */))?, &rt::sub(&V::int(rt::len(&v_turns)?), &V::Int(1))?)));
}
static SIG_the_reply_just_cheered: rt::Sig = rt::Sig { name: "the_reply_just_cheered", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The shape of a detail added to good news, or "" for another line.
///
/// "attempt" for which go it was ("first time", "third go"), "score" for the result of the win
/// ("2-0", "three nil"), "arrival" for a new baby's figures ("a boy, 8 pounds", "7lb 2oz"). It
/// reads the line and the turn before it, nothing else: whether the cheer is the bot's own is
/// `the_cheer_was_this_pool`, which the caller knows.
pub fn a_detail_of_the_news(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::str(&{ let o74 = v_clean.clone(); if rt::truthy(&o74) { o74 } else { rt::k(K + 6 /*  */).clone() } }))?], &[])?;
    if (!rt::truthy(&v_said) || rt::gt(&V::int(rt::len(&rt::split(&v_said)?)?), &V::Int(6))?) {
        return Ok(rt::k(K + 6 /*  */).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__A_WEIGHT), "search", &[v_said.clone()], &[])?) && !rt::contains(&v_said, rt::k(K + 18 /* ? */))? && rt::truthy(&self::_only_the_arrivals_figures(&[v_said.clone()])?) && rt::truthy(&self::a_birth_just_announced(&[v_memory.clone()])?)) {
        return Ok(rt::k(K + 36 /* arrival */).clone());
    }
    if (!rt::is_none(&v_memory) && !(rt::truthy(&self::the_cheer_was_this_pool(&[v_memory.clone()])?) || rt::truthy(&self::the_reply_just_cheered(&[v_memory.clone()])?))) {
        return Ok(rt::k(K + 6 /*  */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__AN_ATTEMPT), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::k(K + 37 /* attempt */).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__OR_A_SCORE), "match", &[v_said.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__A_SCORE), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__A_CLOCK), "match", &[v_said.clone()], &[])?)) {
        return Ok(rt::k(K + 38 /* score */).clone());
    }
    return Ok(rt::k(K + 6 /*  */).clone());
}
static SIG_a_detail_of_the_news: rt::Sig = rt::Sig { name: "a_detail_of_the_news", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether the person announced a birth in one of the two lines before this one.
///
/// The weight is what makes a birth detail a birth detail, and a weight on its own says nothing:
/// "its 8 pounds" is a wage or a parcel. The chat is what says which - the birth was the news, and
/// the figures are the detail of it.
pub fn a_birth_just_announced(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_said = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 30 /* turns */))? } else { V::None };
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(V::Bool(false));
    }
    v_said = V::list({ let mut l75: Vec<V> = Vec::new();
    for x76 in rt::iter(&rt::slice(&v_turns, &V::Int(-2), &V::None, &V::None)?)? {
    let v_one = x76;
    if !rt::isa(&v_one, &[B::dict]) { continue; }
    l75.push(rt::str(&{ let o77 = rt::get(&v_one, rt::k(K + 39 /* user */))?; if rt::truthy(&o77) { o77 } else { rt::k(K + 6 /*  */).clone() } }));
    }
l75 });
    return Ok(V::Bool({ let mut r78 = false;
    'g78: for x79 in rt::iter(&v_said)? {
    let v_line = x79;
    if !rt::truthy(&v_line) { continue; }
    if { let mut r80 = false;
    'g80: for x81 in rt::iter(&rt::g(n::G_BABY))? {
    let v_pattern = x81;
    if rt::truthy(&rt::method(&v_pattern, "search", &[v_line.clone()], &[])?) { r80 = true; break 'g80; }
    }
r80 } { r78 = true; break 'g78; }
    }
r78 }));
}
static SIG_a_birth_just_announced: rt::Sig = rt::Sig { name: "a_birth_just_announced", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Whether the line adds a detail to news the bot has just cheered, with nothing asked in it.
pub fn reads_as_a_detail_of_the_news(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    if rt::truthy(&rt::method(&rt::g(n::G__ASKS_OR_THANKS), "search", &[rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::str(&{ let o82 = v_clean.clone(); if rt::truthy(&o82) { o82 } else { rt::k(K + 6 /*  */).clone() } }))?], &[])?], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&self::a_detail_of_the_news(&[v_clean.clone(), v_memory.clone()])?)));
}
static SIG_reads_as_a_detail_of_the_news: rt::Sig = rt::Sig { name: "reads_as_a_detail_of_the_news", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether a cleaned, lowercased line reports a happy event as a plain phrase.
pub fn reads_as_good_news(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    if rt::truthy(&self::reads_as_news_to_come(&[v_clean.clone()])?) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&v_clean) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_BAD), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NOT_NEWS), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NOT_QUITE), "search", &[v_clean.clone()], &[])?) || rt::truthy(&crate::compose::doubted(&[v_clean.clone(), V::Int(4)])?) || rt::truthy(&crate::compose::badnews::reads_as_someones_death(&[v_clean.clone()])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::asks_for_news(&[v_clean.clone()])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::reads_as_a_win_nobody_noticed(&[v_clean.clone()])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::reads_as_a_prize_in_a_message(&[v_clean.clone()])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_TURN_IN_THE_TALE), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_SETBACK_AFTER_THE_WIN), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_a_hand_over(&[V::list({ let mut l83: Vec<V> = Vec::new();
    for x84 in rt::iter(&rt::split(&v_clean)?)? {
    let v_w = x84;
    l83.push(rt::method(&v_w, "strip", &[rt::k(K + 8 /* .,!?;:\"' */).clone()], &[])?);
    }
l83 })])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__I_PRAISED), "search", &[v_clean.clone()], &[])?) && !{ let mut r85 = false;
    'g85: for x86 in rt::iter(&rt::add(&rt::add(&rt::g(n::G_BABY), &rt::g(n::G_PASSED))?, &rt::g(n::G_WIN))?)? {
    let v_pattern = x86;
    if rt::truthy(&rt::method(&v_pattern, "search", &[v_clean.clone()], &[])?) { r85 = true; break 'g85; }
    }
r85 }) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r87 = false;
    'g87: for x88 in rt::iter(&rt::g(n::G_GOOD))? {
    let v_pattern = x88;
    if rt::truthy(&rt::method(&v_pattern, "search", &[v_clean.clone()], &[])?) { r87 = true; break 'g87; }
    }
r87 }));
}
static SIG_reads_as_good_news: rt::Sig = rt::Sig { name: "reads_as_good_news", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// Whether the words in front of the match name the person talking as the one who said nothing.
pub fn _the_speaker_is_the_quiet_one(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_match = a[1].clone();
    let mut v_words = V::Undef;
    v_words = V::list({ let mut l89: Vec<V> = Vec::new();
    for x90 in rt::iter(&rt::slice(&rt::split(&rt::index(&rt::method(&rt::g(n::G_CLAUSE), "split", &[rt::slice(&v_text, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?], &[])?, &V::Int(-1))?)?, &V::Int(-4), &V::None, &V::None)?)? {
    let v_w = x90;
    l89.push(rt::method(&v_w, "strip", &[rt::k(K + 8 /* .,!?;:\"' */).clone()], &[])?);
    }
l89 });
    return Ok(V::Bool({ let mut r91 = false;
    'g91: for x92 in rt::iter(&v_words)? {
    let v_word = x92;
    if rt::contains(&rt::g(n::G_SPEAKER), &v_word)? { r91 = true; break 'g91; }
    }
r91 }));
}
static SIG__the_speaker_is_the_quiet_one: rt::Sig = rt::Sig { name: "_the_speaker_is_the_quiet_one", params: &["text", "match"], positional: 2, vararg: false, kwarg: false };

/// Whether nothing but the silence follows the verb in a silence match.
///
/// It holds for both arms that end on a verb of speaking, not only the `nobody said ...` one:
/// "i got the job and they never asked me for id" and "i got the job but they never mentioned the
/// hours" wear the same words as a silence and are about people who said plenty. Only the arm
/// that puts `nothing` after the verb is the silence whatever follows it.
pub fn _the_silence_is_the_whole_of_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_match = a[1].clone();
    let mut v_verb = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_word = V::Undef;
    let mut v_bare = V::Undef;
    if !rt::is_none(&rt::method(&v_match, "group", &[rt::k(K + 40 /* object */).clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    v_verb = rt::method(rt::k(K + 9 /*   */), "join", &[rt::slice(&rt::split(&{ let o93 = rt::method(&v_match, "group", &[rt::k(K + 41 /* verb */).clone()], &[])?; if rt::truthy(&o93) { o93 } else { rt::k(K + 6 /*  */).clone() } })?, &V::Int(-1), &V::None, &V::None)?], &[])?;
    if rt::contains(&rt::g(n::G_TAKES_A_CLAUSE), &v_verb)? {
        return Ok(V::Bool(true));
    }
    v_rest = rt::index(&rt::b(B::re_split, &[rt::k(K + 42 /* [,.;!?] */).clone(), rt::slice(&v_text, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?, V::Int(1)], &[])?, &V::Int(0))?;
    v_kept = V::list(vec![]);
    'l95: for x94 in rt::iter(&rt::split(&v_rest)?)? {
        v_word = x94;
        v_bare = rt::method(&v_word, "strip", &[rt::k(K + 8 /* .,!?;:\"' */).clone()], &[])?;
        if rt::contains(&rt::g(n::G_CLAUSE_STOPS), &v_bare)? {
            break 'l95;
        }
        let _ = rt::method(&v_kept, "append", &[v_bare.clone()], &[])?;
    }
    return Ok(V::Bool({ let mut r96 = true;
    'g96: for x97 in rt::iter(&v_kept)? {
    let v_bare = x97;
    if !rt::contains(&rt::g(n::G_SILENCE_WORDS), &v_bare)? { r96 = false; break 'g96; }
    }
r96 }));
}
static SIG__the_silence_is_the_whole_of_it: rt::Sig = rt::Sig { name: "_the_silence_is_the_whole_of_it", params: &["text", "match"], positional: 2, vararg: false, kwarg: false };

/// Whether a line reports a win and the cost of it in the same breath: "we finally got the
/// keys and the place is a state".
///
/// The sibling of `reads_as_a_win_nobody_noticed` and read the same way: both halves are needed,
/// so a setback on its own is somebody's trouble and a win on its own is just good news. The
/// difference is what the second half says - a silence around the win, or the price of it.
pub fn reads_as_a_win_a_cost_came_with(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o98 = v_clean.clone(); if rt::truthy(&o98) { o98 } else { rt::k(K + 6 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_text) || rt::contains(&v_text, rt::k(K + 18 /* ? */))?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_NOT_NEWS), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NOT_QUITE), "search", &[v_text.clone()], &[])?) || rt::truthy(&crate::compose::doubted(&[v_text.clone(), V::Int(4)])?)) {
        return Ok(V::Bool(false));
    }
    if !{ let mut r99 = false;
    'g99: for x100 in rt::iter(&rt::g(n::G_GOOD))? {
    let v_pattern = x100;
    if rt::truthy(&rt::method(&v_pattern, "search", &[v_text.clone()], &[])?) { r99 = true; break 'g99; }
    }
r99 } {
        return Ok(V::Bool(false));
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G_A_TURN_IN_THE_TALE), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_SETBACK_AFTER_THE_WIN), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_A_GOOD_ENDING), "search", &[v_text.clone()], &[])?)));
}
static SIG_reads_as_a_win_a_cost_came_with: rt::Sig = rt::Sig { name: "reads_as_a_win_a_cost_came_with", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// Whether a line reports a win and a silence around it: "i got promoted and my mum said
/// nothing". Both halves are needed - a silence on its own is somebody letting them down, which
/// is answered elsewhere, and a win on its own is just good news - and the silence has to be
/// somebody else's, not the speaker's own.
pub fn reads_as_a_win_nobody_noticed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_match = V::Undef;
    v_text = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o101 = v_clean.clone(); if rt::truthy(&o101) { o101 } else { rt::k(K + 6 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_text) || rt::contains(&v_text, rt::k(K + 18 /* ? */))?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_NOT_NEWS), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NOT_QUITE), "search", &[v_text.clone()], &[])?) || rt::truthy(&crate::compose::doubted(&[v_text.clone(), V::Int(4)])?)) {
        return Ok(V::Bool(false));
    }
    if !{ let mut r102 = false;
    'g102: for x103 in rt::iter(&rt::g(n::G_GOOD))? {
    let v_pattern = x103;
    if rt::truthy(&rt::method(&v_pattern, "search", &[v_text.clone()], &[])?) { r102 = true; break 'g102; }
    }
r102 } {
        return Ok(V::Bool(false));
    }
    'l105: for x104 in rt::iter(&rt::method(&rt::g(n::G_NOBODY_SAID_ANYTHING), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x104;
        if rt::truthy(&self::_the_speaker_is_the_quiet_one(&[v_text.clone(), v_match.clone()])?) {
            continue 'l105;
        }
        if rt::truthy(&self::_the_silence_is_the_whole_of_it(&[v_text.clone(), v_match.clone()])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG_reads_as_a_win_nobody_noticed: rt::Sig = rt::Sig { name: "reads_as_a_win_nobody_noticed", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// Whether a negator sits in the phrase or just before it, which turns news to no news.
///
/// The whole match is searched and not only the run-up: "my knee doesnt feel better" starts its
/// match at "knee", so a check on the run-up alone would read it as the good news it denies.
pub fn _denied(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_start = a[1].clone();
    let mut v_end = a[2].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_DENIED), "search", &[rt::slice(&v_text, &rt::b(B::max, &[V::Int(0), rt::sub(&v_start, &V::Int(26))?], &[])?, &if !rt::is_none(&v_end) { v_end.clone() } else { v_start.clone() }, &V::None)?], &[])?)));
}
static SIG__denied: rt::Sig = rt::Sig { name: "_denied", params: &["text", "start", "end"], positional: 3, vararg: false, kwarg: false };

/// Whether a cleaned, lowercased line reports that something has got better.
pub fn reads_as_recovery(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o106 = v_clean.clone(); if rt::truthy(&o106) { o106 } else { rt::k(K + 6 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_text) || rt::contains(&v_text, rt::k(K + 18 /* ? */))?) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_ABOUT_THEM), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_BAD), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NOT_NEWS), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_CONDITIONAL), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_NEGATED), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r107 = false;
    'g107: for x108 in rt::iter(&rt::g(n::G_RECOVERY))? {
    let v_pattern = x108;
    if rt::truthy(&rt::method(&v_pattern, "search", &[v_text.clone()], &[])?) { r107 = true; break 'g107; }
    }
r107 }));
}
static SIG_reads_as_recovery: rt::Sig = rt::Sig { name: "reads_as_recovery", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the last few things the person said named a body, an illness or a worry.
pub fn worry_on_the_table(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_look_back = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_seen = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    v_turns = V::list({ let mut l109: Vec<V> = Vec::new();
    for x110 in rt::iter(&{ let o111 = rt::get(&{ let o113 = v_memory.clone(); if rt::truthy(&o113) { o113 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 30 /* turns */))?; if rt::truthy(&o111) { o111 } else { V::list(vec![]) } })? {
    let v_t = x110;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l109.push(v_t.clone());
    }
l109 });
    v_seen = V::Int(0);
    'l115: for x114 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_turn = x114;
        v_said = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o116 = rt::get(&v_turn, rt::k(K + 39 /* user */))?; if rt::truthy(&o116) { o116 } else { rt::k(K + 6 /*  */).clone() } }))?)?], &[])?;
        if !rt::truthy(&v_said) {
            continue 'l115;
        }
        if rt::meets(&rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 43 /* [a-z']+ */).clone(), v_said.clone()], &[])?], &[])?, &rt::g(n::G_WORRY_WORDS))? {
            return Ok(V::Bool(true));
        }
        let z117 = V::Int(1);
        rt::iadd(&mut v_seen, &z117)?;
        if rt::ge(&v_seen, &v_look_back)? {
            break 'l115;
        }
    }
    return Ok(V::Bool(false));
}
static SIG_worry_on_the_table: rt::Sig = rt::Sig { name: "worry_on_the_table", params: &["memory", "look_back"], positional: 2, vararg: false, kwarg: false };

/// Whether what follows a settled phrase is only the words that add nothing (SETTLED_TAIL).
pub fn the_tail_adds_nothing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_end = a[1].clone();
    let mut v_tail = V::Undef;
    v_tail = rt::strip(&rt::b(B::re_sub, &[rt::k(K + 44 /* [,;:!?] */).clone(), rt::k(K + 9 /*   */).clone(), rt::slice(&rt::str(&{ let o118 = v_text.clone(); if rt::truthy(&o118) { o118 } else { rt::k(K + 6 /*  */).clone() } }), &v_end, &V::None, &V::None)?], &[])?)?;
    return Ok(V::Bool((!rt::truthy(&v_tail) || rt::truthy(&rt::method(&rt::g(n::G_SETTLED_TAIL), "match", &[rt::add(rt::k(K + 9 /*   */), &v_tail)?], &[])?))));
}
static SIG_the_tail_adds_nothing: rt::Sig = rt::Sig { name: "the_tail_adds_nothing", params: &["text", "end"], positional: 2, vararg: false, kwarg: false };

/// Whether a match that turns on "gone"/"went" is still the news, once the line is read.
pub fn _a_bare_gone_is_not_the_news(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_match = a[1].clone();
    if !rt::truthy(&rt::method(&rt::g(n::G_BARE_GONE), "search", &[rt::method(&v_match, "group", &[V::Int(0)], &[])?], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 45 /* \\bgone\\s+again\\b */).clone(), v_text.clone(), V::Int(2)], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_BODY_GAVE_WAY), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(self::the_tail_adds_nothing(&[v_text.clone(), rt::method(&v_match, "end", &[], &[])?])?);
}
static SIG__a_bare_gone_is_not_the_news: rt::Sig = rt::Sig { name: "_a_bare_gone_is_not_the_news", params: &["text", "match"], positional: 2, vararg: false, kwarg: false };

/// Whether the recovery or settled phrase in the line closes the clause.
///
/// "the rash has cleared up" and "its stopped now" are the end of the trouble; "my cough has gone
/// green", "the pain has gone down my leg" and "hes gone off his food" carry the same words and
/// report something else. `reads_as_recovery` reads the words, so the reader that *stands an
/// answer down* has to check what follows them: a cough that has gone green wants the
/// chesty-cough card, and "That's a relief" at it is the wrong reply at a symptom that changed.
/// The tail is only the words that add nothing (see `SETTLED_TAIL`), so a line with anything else
/// after the phrase is a report of its own and keeps its own answer.
pub fn the_news_is_the_whole_of_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_end = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_match = V::Undef;
    v_text = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o119 = v_clean.clone(); if rt::truthy(&o119) { o119 } else { rt::k(K + 6 /*  */).clone() } }))?)?], &[])?;
    v_end = V::Int(0);
    'l121: for x120 in rt::iter(&rt::add(&rt::g(n::G_RECOVERY), &rt::g(n::G_SETTLED))?)? {
        v_pattern = x120;
        'l123: for x122 in rt::iter(&rt::method(&v_pattern, "finditer", &[v_text.clone()], &[])?)? {
            v_match = x122;
            v_end = rt::b(B::max, &[v_end.clone(), rt::method(&v_match, "end", &[], &[])?], &[])?;
        }
    }
    return Ok(V::Bool((rt::truthy(&v_end) && rt::truthy(&rt::method(&rt::g(n::G_SETTLED_TAIL), "match", &[rt::slice(&v_text, &v_end, &V::None, &V::None)?], &[])?))));
}
static SIG_the_news_is_the_whole_of_it: rt::Sig = rt::Sig { name: "the_news_is_the_whole_of_it", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// Whether a cleaned, lowercased line says a test or a treatment came back well.
///
/// Said about anyone: "my mums cancer is in remission", "the biopsy was benign", "his treatment
/// worked". The speaker is not the subject in half of these, so this does not use `ABOUT_THEM`,
/// which is the guard for the person's own body ("i feel better").
pub fn reads_as_a_clear_result(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_match = V::Undef;
    v_text = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o124 = v_clean.clone(); if rt::truthy(&o124) { o124 } else { rt::k(K + 6 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_text) || rt::contains(&v_text, rt::k(K + 18 /* ? */))?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_ASK_OPEN), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NOT_CLEAR), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NEGATED), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_CONDITIONAL), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NOT_NEWS), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NOT_QUITE), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    'l126: for x125 in rt::iter(&rt::g(n::G_CLEAR_RESULT))? {
        v_pattern = x125;
        'l128: for x127 in rt::iter(&rt::method(&v_pattern, "finditer", &[v_text.clone()], &[])?)? {
            v_match = x127;
            if rt::truthy(&rt::method(&rt::g(n::G_CLEAR_TAIL), "match", &[rt::slice(&v_text, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?], &[])?) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG_reads_as_a_clear_result: rt::Sig = rt::Sig { name: "reads_as_a_clear_result", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// Whether a line says the thing they were worried about has passed, about anyone.
pub fn reads_as_settled(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o129 = v_clean.clone(); if rt::truthy(&o129) { o129 } else { rt::k(K + 6 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_text) || rt::contains(&v_text, rt::k(K + 18 /* ? */))?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_ASK_OPEN), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_CONDITIONAL), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r130 = false;
    'g130: for x131 in { let mut l132: Vec<V> = Vec::new();
    for x133 in rt::iter(&rt::g(n::G_SETTLED))? {
    let v_pattern = x133;
    l132.push(rt::method(&v_pattern, "search", &[v_text.clone()], &[])?);
    }
l132 }.into_iter() {
    let v_match = x131;
    if (rt::truthy(&v_match) && !rt::truthy(&self::_denied(&[v_text.clone(), rt::method(&v_match, "start", &[], &[])?, rt::method(&v_match, "end", &[], &[])?])?) && rt::truthy(&self::_a_bare_gone_is_not_the_news(&[v_text.clone(), v_match.clone()])?)) { r130 = true; break 'g130; }
    }
r130 }));
}
static SIG_reads_as_settled: rt::Sig = rt::Sig { name: "reads_as_settled", params: &["clean"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_NEARLY, rt::import_from(crate::compose::ID, "NEARLY")?);
    rt::gset(n::G_doubted, rt::import_from(crate::compose::ID, "doubted")?);
    rt::gset(n::G_reads_as_someones_death, rt::import_from(crate::compose::badnews::ID, "reads_as_someones_death")?);
    rt::gset(n::G__MONTH, rt::k(K + 46).clone());
    rt::gset(n::G__WEEKDAY, rt::k(K + 47).clone());
    rt::gset(n::G__A_DATE, rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 48 /* \\s+(?:the\\s+)?(?:early\\s+|late\\s+|mid-?)?(?:\\d| */), &rt::g_checked(n::G__MONTH, "_MONTH")?)?, rt::k(K + 49 /* | */))?, &rt::g_checked(n::G__WEEKDAY, "_WEEKDAY")?)?, rt::k(K + 50))?);
    rt::gset(n::G__DUE, rt::k(K + 51 /* \\s+due\\b */).clone());
    rt::gset(n::G__WHEN_DUE, rt::k(K + 52 /* \\s+(?:in|on|next|by|at|early|late|mid)\\b */).clone());
    rt::gset(n::G__WHO_DUE, rt::add(&rt::add(rt::k(K + 53), &rt::g_checked(n::G__DUE, "_DUE")?)?, &rt::g_checked(n::G__WHEN_DUE, "_WHEN_DUE")?)?);
    rt::gset(n::G__PERSON_DUE, rt::k(K + 54).clone());
    rt::gset(n::G_BABY, V::tuple(vec![rt::pattern(rt::k(K + 55), &V::Int(2))?, rt::pattern(rt::k(K + 56), &V::Int(2))?, rt::pattern(rt::k(K + 57 /* \\bgave birth\\b */), &V::Int(2))?, rt::pattern(rt::k(K + 58), &V::Int(2))?, rt::pattern(rt::k(K + 59 /* \\bexpecting\\s+(?:a|our|twins)\\b */), &V::Int(2))?, rt::pattern(rt::k(K + 60), &V::Int(2))?, rt::pattern(rt::k(K + 61), &V::Int(2))?, rt::pattern(rt::k(K + 62), &V::Int(2))?, rt::pattern(rt::k(K + 63), &V::Int(2))?, rt::pattern(rt::k(K + 64), &V::Int(2))?, rt::pattern(&rt::add(&rt::g_checked(n::G__WHO_DUE, "_WHO_DUE")?, &rt::g_checked(n::G__A_DATE, "_A_DATE")?)?, &V::Int(2))?, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G__PERSON_DUE, "_PERSON_DUE")?, rt::k(K + 65 /* (?:'s|s'|s)?\\s+(?:is\\s+|are\\s+)?due\\b */))?, &rt::g_checked(n::G__WHEN_DUE, "_WHEN_DUE")?)?, &rt::g_checked(n::G__A_DATE, "_A_DATE")?)?, &V::Int(2))?, rt::pattern(&rt::add(&rt::add(rt::k(K + 66 /* \\b(?:my|her|his|their|the)\\s+due date\\b(?:\\s+(?:is|was))? */), &rt::g_checked(n::G__WHEN_DUE, "_WHEN_DUE")?)?, &rt::g_checked(n::G__A_DATE, "_A_DATE")?)?, &V::Int(2))?]));
    rt::gset(n::G__A_CLASS, rt::k(K + 67).clone());
    rt::gset(n::G__MY_OWN, rt::k(K + 68 /* \\b(?:i|we)\\b[^.!?]{0,30}? */).clone());
    rt::gset(n::G__A_COUNT, rt::k(K + 69).clone());
    rt::gset(n::G__A_COURSE, rt::k(K + 70).clone());
    rt::gset(n::G_PASSED, V::tuple(vec![rt::pattern(rt::k(K + 71), &V::Int(2))?, rt::pattern(rt::k(K + 72), &V::Int(2))?, rt::pattern(rt::k(K + 73), &V::Int(2))?, rt::pattern(rt::k(K + 74 /* \\bwe passed (?:the |an? )?\\w+ */), &V::Int(2))?]));
    rt::gset(n::G_WIN, V::tuple({ let mut i134: Vec<V> = Vec::new();
i134.push(rt::pattern(rt::k(K + 75), &V::Int(2))?);
i134.push(rt::pattern(rt::k(K + 76), &V::Int(2))?);
i134.push(rt::pattern(rt::k(K + 77), &V::Int(2))?);
i134.push(rt::pattern(rt::k(K + 78 /* \\bpromoted\\b */), &V::Int(2))?);
i134.push(rt::pattern(rt::k(K + 79), &V::Int(2))?);
i134.push(rt::pattern(rt::k(K + 80), &V::Int(2))?);
i134.push(rt::pattern(rt::k(K + 81), &V::Int(2))?);
i134.push(rt::pattern(rt::k(K + 82 /* \\bcame\\s+(?:first|top|second)\\b */), &V::Int(2))?);
i134.push(rt::pattern(rt::k(K + 83), &V::Int(2))?);
i134.push(rt::pattern(rt::k(K + 84), &V::Int(2))?);
i134.push(rt::pattern(rt::k(K + 85), &V::Int(2))?);
i134.push(rt::pattern(rt::k(K + 86 /* \\bgraduated\\b */), &V::Int(2))?);
i134.push(rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G__MY_OWN, "_MY_OWN")?, rt::k(K + 87))?, &rt::g_checked(n::G__A_CLASS, "_A_CLASS")?)?, rt::k(K + 88 /* (?!\\s+of\\b)(?=[^.!?]{0,60}?\\b */))?, &rt::g_checked(n::G__A_COURSE, "_A_COURSE")?)?, rt::k(K + 89 /* \\b) */))?, &V::Int(2))?);
i134.push(rt::pattern(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G__MY_OWN, "_MY_OWN")?, rt::k(K + 90 /* (?:got|gotten|achieved)\\s+(?:a|an)\\s+ */))?, &rt::g_checked(n::G__A_CLASS, "_A_CLASS")?)?, rt::k(K + 91))?, &V::Int(2))?);
i134.push(rt::pattern(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G__MY_OWN, "_MY_OWN")?, rt::k(K + 92))?, &rt::g_checked(n::G__A_COUNT, "_A_COUNT")?)?, rt::k(K + 93))?, &V::Int(2))?);
i134.push(rt::pattern(rt::k(K + 94), &V::Int(2))?);
i134.push(rt::pattern(rt::k(K + 95), &V::Int(2))?);
i134.push(rt::pattern(rt::k(K + 96 /* \\b(?:moving|moved|move)\\s+in\\s+together\\b */), &V::Int(2))?);
i134.push(rt::pattern(rt::k(K + 97), &V::Int(2))?);
i134.push(rt::pattern(rt::k(K + 98), &V::Int(2))?);
i134.push(rt::pattern(rt::k(K + 99), &V::Int(2))?);
i134.push(rt::pattern(rt::k(K + 100), &V::Int(2))?);
i134.push(rt::pattern(rt::k(K + 101), &V::Int(2))?);
i134.push(rt::pattern(rt::k(K + 102), &V::Int(2))?);
i134.push(rt::pattern(rt::k(K + 103), &V::Int(2))?);
i134.push(rt::pattern(rt::k(K + 104), &V::Int(2))?);
i134.push(rt::pattern(rt::k(K + 105), &V::Int(2))?);
i134.push(rt::pattern(rt::k(K + 106), &V::Int(2))?);
i134.push(rt::pattern(rt::k(K + 107), &V::Int(2))?); i134 }));
    rt::gset(n::G__SAID, rt::k(K + 108).clone());
    rt::gset(n::G__PRAISING, rt::k(K + 109).clone());
    rt::gset(n::G__AWARD, rt::k(K + 110).clone());
    rt::gset(n::G__I_PRAISED, rt::pattern(rt::k(K + 111), &V::Int(2))?);
    rt::gset(n::G_PRAISED, V::tuple(vec![rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 112 /* \\b */), &rt::g_checked(n::G__SAID, "_SAID")?)?, rt::k(K + 113 /* \\b(?:\\s+\\w+){0,5}?\\s+ */))?, &rt::g_checked(n::G__PRAISING, "_PRAISING")?)?, rt::k(K + 112 /* \\b */))?, &V::Int(2))?, rt::pattern(&rt::add(&rt::add(rt::k(K + 114), &rt::g_checked(n::G__AWARD, "_AWARD")?)?, rt::k(K + 112 /* \\b */))?, &V::Int(2))?]));
    rt::gset(n::G_GOOD, rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_BABY, "BABY")?, &rt::g_checked(n::G_PASSED, "PASSED")?)?, &rt::g_checked(n::G_WIN, "WIN")?)?, &rt::g_checked(n::G_PRAISED, "PRAISED")?)?);
    rt::gset(n::G_ARRIVED, V::tuple(vec![rt::pattern(rt::k(K + 115), &V::Int(2))?, rt::pattern(rt::k(K + 116), &V::Int(2))?, rt::pattern(rt::k(K + 117), &V::Int(2))?]));
    rt::gset(n::G_HAVE_GOT, rt::pattern(rt::k(K + 118 /* \\b(?P<who>we|i)(?:\\s+(?:have|has|had)|'ve|ve)\\s+got\\b */), &V::Int(2))?);
    rt::gset(n::G_NEWS_OF_IT, rt::pattern(rt::k(K + 119 /* \\b(?:new|brand[- ]new|another|just|finally|only|now)\\b */), &V::Int(2))?);
    rt::gset(n::G_MOVED_IN, rt::pattern(rt::k(K + 120), &V::Int(2))?);
    rt::gset(n::G_ANIMAL_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 121))?], &[])?);
    rt::gset(n::G_HOME_WORK, rt::b(B::frozenset, &[rt::split(rt::k(K + 122))?], &[])?);
    rt::gset(n::G_HOME_THING, rt::bit_or(&rt::g_checked(n::G_HOME_WORK, "HOME_WORK")?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 123))?], &[])?)?);
    rt::gset(n::G_OBJECT_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 124))?], &[])?);
    rt::gset(n::G_NOT_AN_ARRIVAL, rt::b(B::frozenset, &[rt::split(rt::k(K + 125))?], &[])?);
    rt::gset(n::G_THING_STOPS, rt::b(B::frozenset, &[rt::split(rt::k(K + 126))?], &[])?);
    rt::gset(n::G_FAULT, rt::pattern(rt::k(K + 127), &V::Int(2))?);
    rt::gset(n::G_NEW_ANIMAL, rt::k(K + 128).clone());
    rt::gset(n::G_NEW_HOME, rt::k(K + 129).clone());
    rt::gset(n::G_NEW_PLACE, rt::k(K + 130).clone());
    rt::gset(n::G_NEW_THING, rt::k(K + 131).clone());
    rt::gset(n::G_A_POINTER_IN_FRONT, rt::pattern(rt::k(K + 132 /* ^of\\s+(?:those|these|them|the|my|our|his|her|their)\\s+ */), &V::Int(2))?);
    rt::gset(n::G__bare, rt::def(&SIG__bare, vec![], self::_bare));
    rt::gset(n::G__thing_words, rt::def(&SIG__thing_words, vec![], self::_thing_words));
    rt::gset(n::G_new_thing, rt::def(&SIG_new_thing, vec![], self::new_thing));
    rt::gset(n::G_new_thing_replies, rt::def(&SIG_new_thing_replies, vec![], self::new_thing_replies));
    rt::gset(n::G_ORDINAL_DAY, rt::pattern(rt::k(K + 133), &V::Int(2))?);
    rt::gset(n::G_OCCASION, V::tuple(vec![V::tuple(vec![rt::k(K + 19 /* birthday */).clone(), rt::pattern(rt::k(K + 134), &V::Int(2))?]), V::tuple(vec![rt::k(K + 135 /* anniversary */).clone(), rt::pattern(rt::k(K + 136), &V::Int(2))?]), V::tuple(vec![rt::k(K + 137 /* wedding */).clone(), rt::pattern(rt::k(K + 138), &V::Int(2))?]), V::tuple(vec![rt::k(K + 139 /* wish */).clone(), rt::pattern(rt::k(K + 140), &V::Int(2))?])]));
    rt::gset(n::G_NOT_AN_OCCASION, rt::pattern(rt::k(K + 141), &V::Int(2))?);
    rt::gset(n::G_SOMEONE_LEFT, rt::pattern(rt::k(K + 142), &V::Int(2))?);
    rt::gset(n::G_LET_DOWN, rt::pattern(rt::k(K + 143), &V::Int(2))?);
    rt::gset(n::G_RELATION_BEFORE_DAY, rt::pattern(rt::k(K + 144), &V::Int(2))?);
    rt::gset(n::G_FAMILY, rt::b(B::frozenset, &[rt::k(K + 145).clone()], &[])?);
    rt::gset(n::G__the_person_word, rt::def(&SIG__the_person_word, vec![], self::_the_person_word));
    rt::gset(n::G_someone_elses_occasion, rt::def(&SIG_someone_elses_occasion, vec![], self::someone_elses_occasion));
    rt::gset(n::G_reads_as_an_occasion, rt::def(&SIG_reads_as_an_occasion, vec![], self::reads_as_an_occasion));
    rt::gset(n::G_NOT_NEWS, rt::pattern(rt::k(K + 146), &V::Int(2))?);
    rt::gset(n::G_NOT_QUITE, rt::pattern(&rt::add(&rt::add(rt::k(K + 147 /* \\b(?: */), &rt::method(rt::k(K + 49 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_NEARLY, "NEARLY")?], &[])?], &[])?)?, rt::k(K + 148 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G_A_TURN_IN_THE_TALE, rt::pattern(rt::k(K + 149), &V::Int(2))?);
    rt::gset(n::G_A_SETBACK_AFTER_THE_WIN, rt::pattern(rt::k(K + 150), &V::Int(2))?);
    rt::gset(n::G_A_GOOD_ENDING, rt::pattern(rt::k(K + 151), &V::Int(2))?);
    rt::gset(n::G_BAD, rt::pattern(rt::k(K + 152), &V::Int(2))?);
    rt::gset(n::G_A_GAP_WITHOUT_A_NO, rt::k(K + 153).clone());
    rt::gset(n::G_RECOVERY, V::tuple(vec![rt::pattern(rt::k(K + 154), &V::Int(2))?, rt::pattern(rt::k(K + 155), &V::Int(2))?, rt::pattern(&rt::add(&rt::add(rt::k(K + 156), &rt::g_checked(n::G_A_GAP_WITHOUT_A_NO, "A_GAP_WITHOUT_A_NO")?)?, rt::k(K + 157))?, &V::Int(2))?, rt::pattern(rt::k(K + 158), &V::Int(2))?, rt::pattern(&rt::add(&rt::add(rt::k(K + 159), &rt::g_checked(n::G_A_GAP_WITHOUT_A_NO, "A_GAP_WITHOUT_A_NO")?)?, rt::k(K + 160))?, &V::Int(2))?, rt::pattern(rt::k(K + 161), &V::Int(2))?, rt::pattern(rt::k(K + 162), &V::Int(2))?, rt::pattern(rt::k(K + 163), &V::Int(2))?, rt::pattern(rt::k(K + 164), &V::Int(2))?]));
    rt::gset(n::G_ABOUT_THEM, rt::pattern(rt::k(K + 165), &V::Int(2))?);
    rt::gset(n::G_CONDITIONAL, rt::pattern(rt::k(K + 166), &V::Int(2))?);
    rt::gset(n::G_PASS_PARTICLE, rt::b(B::frozenset, &[rt::k(K + 167).clone()], &[])?);
    rt::gset(n::G_PASS_TAKEN, rt::b(B::frozenset, &[rt::k(K + 168).clone()], &[])?);
    rt::gset(n::G__a_hand_over, rt::def(&SIG__a_hand_over, vec![], self::_a_hand_over));
    rt::gset(n::G_reads_as_a_pass, rt::def(&SIG_reads_as_a_pass, vec![], self::reads_as_a_pass));
    rt::gset(n::G_NEWS_ASK, rt::pattern(rt::k(K + 169), &V::Int(2))?);
    rt::gset(n::G_NEWS_WORD, rt::pattern(rt::k(K + 170 /* \\b(?:news|anything|something)\\b */), &V::Int(2))?);
    rt::gset(n::G_WORLD_NEWS, rt::pattern(rt::k(K + 171), &V::Int(2))?);
    rt::gset(n::G__STANDIN, rt::pattern(rt::k(K + 172), &V::Int(2))?);
    rt::gset(n::G_NEWS_FRAME, rt::b(B::frozenset, &[rt::split(rt::k(K + 173))?], &[])?);
    rt::gset(n::G_HANDED_OVER, rt::pattern(rt::k(K + 174), &V::Int(0))?);
    rt::gset(n::G_NEWS_IDIOM, rt::pattern(rt::k(K + 175), &V::Int(2))?);
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_NEWS_IDIOM_TAIL, rt::b(B::frozenset, &[rt::split(rt::k(K + 176))?], &[])?);
    rt::gset(n::G__an_idiom_standing_alone, rt::def(&SIG__an_idiom_standing_alone, vec![], self::_an_idiom_standing_alone));
    rt::gset(n::G_WHAT_HAPPENED_ASK, rt::pattern(rt::k(K + 177), &V::Int(2))?);
    rt::gset(n::G_asks_for_news, rt::def(&SIG_asks_for_news, vec![], self::asks_for_news));
    rt::gset(n::G__AHEAD, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 178), &rt::g_checked(n::G__MONTH, "_MONTH")?)?, rt::k(K + 179))?, &rt::g_checked(n::G__WEEKDAY, "_WEEKDAY")?)?, rt::k(K + 180 /* )|on\\s+ */))?, &rt::g_checked(n::G__WEEKDAY, "_WEEKDAY")?)?, rt::k(K + 181 /* |starting\\s+(?:on\\s+)? */))?, &rt::g_checked(n::G__WEEKDAY, "_WEEKDAY")?)?, rt::k(K + 182))?, &V::Int(2))?);
    rt::gset(n::G__COUNTED_UP, rt::pattern(rt::k(K + 183), &V::Int(2))?);
    rt::gset(n::G__A_PERSON, rt::pattern(rt::k(K + 184), &V::Int(2))?);
    rt::gset(n::G__AN_AGE_SAID, rt::pattern(rt::k(K + 185), &V::Int(2))?);
    rt::gset(n::G__COMING_UP, V::tuple(vec![rt::pattern(rt::k(K + 186), &V::Int(2))?, rt::pattern(rt::k(K + 187), &V::Int(2))?, rt::pattern(rt::k(K + 188), &V::Int(2))?, rt::pattern(rt::k(K + 189), &V::Int(2))?, rt::pattern(rt::k(K + 190), &V::Int(2))?, rt::pattern(rt::k(K + 191), &V::Int(2))?, rt::g_checked(n::G__COUNTED_UP, "_COUNTED_UP")?, rt::pattern(rt::k(K + 192 /* \\bretir(?:e|es|ing)\\b */), &V::Int(2))?, rt::pattern(rt::k(K + 193 /* \\b(?:half\\s+)?marathon\\b|\\b10k\\b|\\btriathlon\\b */), &V::Int(2))?]));
    rt::gset(n::G__SOON_ITSELF, rt::pattern(rt::k(K + 194), &V::Int(2))?);
    rt::gset(n::G__ALREADY, rt::pattern(rt::k(K + 195), &V::Int(2))?);
    rt::gset(n::G__DREAD, rt::pattern(rt::k(K + 196), &V::Int(2))?);
    rt::gset(n::G__NOT_HAPPENING, rt::pattern(rt::k(K + 197), &V::Int(2))?);
    rt::gset(n::G__BARELY_ASKED, rt::pattern(rt::k(K + 198), &V::Int(2))?);
    rt::gset(n::G__MONEY, rt::pattern(rt::k(K + 199), &V::Int(2))?);
    rt::gset(n::G__CLAUSE_BREAK, rt::pattern(rt::k(K + 200 /* [,;]|\\b(?:but|and|so|because|though|although)\\b */), &V::Int(2))?);
    rt::gset(n::G__a_money_clause, rt::def(&SIG__a_money_clause, vec![], self::_a_money_clause));
    rt::gset(n::G__AHEAD_SPAN, rt::pattern(&rt::add(&rt::add(rt::k(K + 201), &rt::g_checked(n::G__MONTH, "_MONTH")?)?, rt::k(K + 148 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G__DONE_ALREADY, rt::pattern(rt::k(K + 202), &V::Int(2))?);
    rt::gset(n::G_ahead_of_now, rt::def(&SIG_ahead_of_now, vec![], self::ahead_of_now));
    rt::gset(n::G_reads_as_news_to_come, rt::def(&SIG_reads_as_news_to_come, vec![], self::reads_as_news_to_come));
    rt::gset(n::G__the_number_counts_a_life, rt::def(&SIG__the_number_counts_a_life, vec![], self::_the_number_counts_a_life));
    rt::gset(n::G__A_WIN, rt::k(K + 203).clone());
    rt::gset(n::G__A_MEDIUM, rt::k(K + 204).clone());
    rt::gset(n::G__ENTERED_IT, rt::pattern(rt::k(K + 205), &V::Int(2))?);
    rt::gset(n::G__A_MESSAGE_THAT_CLAIMS_A_WIN, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 112 /* \\b */), &rt::g_checked(n::G__A_MEDIUM, "_A_MEDIUM")?)?, rt::k(K + 206 /* \\b(?:(?! */))?, &rt::g_checked(n::G__A_WIN, "_A_WIN")?)?, rt::k(K + 207 /* ).){0,60}?\\b */))?, &rt::g_checked(n::G__A_WIN, "_A_WIN")?)?, rt::k(K + 112 /* \\b */))?, &rt::bit_or(&V::Int(2), &V::Int(16))?)?);
    rt::gset(n::G__A_WIN_THEN_A_MESSAGE, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 112 /* \\b */), &rt::g_checked(n::G__A_WIN, "_A_WIN")?)?, rt::k(K + 206 /* \\b(?:(?! */))?, &rt::g_checked(n::G__A_MEDIUM, "_A_MEDIUM")?)?, rt::k(K + 207 /* ).){0,60}?\\b */))?, &rt::g_checked(n::G__A_MEDIUM, "_A_MEDIUM")?)?, rt::k(K + 112 /* \\b */))?, &rt::bit_or(&V::Int(2), &V::Int(16))?)?);
    rt::gset(n::G__ASKS_FOR_SOMETHING_BACK, rt::pattern(rt::k(K + 208), &V::Int(2))?);
    rt::gset(n::G__NEVER_ENTERED, rt::pattern(rt::k(K + 209), &V::Int(2))?);
    rt::gset(n::G__ABOUT_THE_WIN, rt::pattern(rt::k(K + 210), &V::Int(2))?);
    rt::gset(n::G__A_RELATIVE_TOLD_ME, rt::pattern(rt::k(K + 211), &rt::bit_or(&V::Int(2), &V::Int(16))?)?);
    rt::gset(n::G_reads_as_a_prize_in_a_message, rt::def(&SIG_reads_as_a_prize_in_a_message, vec![], self::reads_as_a_prize_in_a_message));
    rt::gset(n::G_A_YEAR_AFTER, rt::pattern(rt::k(K + 212 /* \\b(?:in|since|back\\s+in|during|of|from)\\s+((?:19|20)\\d\\d)\\b */), &V::Int(2))?);
    rt::gset(n::G_JUST_HAPPENED, rt::pattern(rt::k(K + 213), &V::Int(2))?);
    rt::gset(n::G_a_year_behind, rt::def(&SIG_a_year_behind, vec![V::Undef, V::None], self::a_year_behind));
    rt::gset(n::G_YEARS_BACK_LINES, rt::k(K + 214).clone());
    rt::gset(n::G_SAYS_IT_IN_THE_PRESENT, rt::pattern(rt::k(K + 215 /* \\b(?:im|i'm|i\\s+am|we\\s+are|we're)\\b */), &V::Int(2))?);
    rt::gset(n::G_reply_for_a_year_ago, rt::def(&SIG_reply_for_a_year_ago, vec![V::Undef, V::Undef, V::None], self::reply_for_a_year_ago));
    rt::gset(n::G_reply_for_a_win_from_a_past_year, rt::def(&SIG_reply_for_a_win_from_a_past_year, vec![], self::reply_for_a_win_from_a_past_year));
    rt::gset(n::G_the_cheer_was_this_pool, rt::def(&SIG_the_cheer_was_this_pool, vec![], self::the_cheer_was_this_pool));
    rt::gset(n::G__A_CHEER, rt::pattern(rt::k(K + 216), &V::Int(2))?);
    rt::gset(n::G_reads_as_a_congratulation, rt::def(&SIG_reads_as_a_congratulation, vec![], self::reads_as_a_congratulation));
    rt::gset(n::G__AN_ATTEMPT, rt::pattern(rt::k(K + 217), &V::Int(0))?);
    rt::gset(n::G__A_NUMBER, rt::k(K + 218 /* (?:\\d+|one|two|three|four|five|six|seven|eight|nine|ten) */).clone());
    rt::gset(n::G__A_SCORE, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G__A_NUMBER, "_A_NUMBER")?, rt::k(K + 219 /* \\s*(?:-|to)\\s* */))?, &rt::g_checked(n::G__A_NUMBER, "_A_NUMBER")?)?, rt::k(K + 49 /* | */))?, &rt::g_checked(n::G__A_NUMBER, "_A_NUMBER")?)?, rt::k(K + 220 /* \\s*nil */))?, &V::Int(0))?);
    rt::gset(n::G__OR_A_SCORE, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 221 /* ^\\s* */), &rt::g_checked(n::G__A_NUMBER, "_A_NUMBER")?)?, rt::k(K + 222 /* \\s*(?:-|to)?\\s*(?: */))?, &rt::g_checked(n::G__A_NUMBER, "_A_NUMBER")?)?, rt::k(K + 223 /* |nil)\\s*$ */))?, &V::Int(0))?);
    rt::gset(n::G__A_CLOCK_MINUTES, rt::k(K + 224).clone());
    rt::gset(n::G__AN_HOUR, rt::k(K + 225).clone());
    rt::gset(n::G__A_CLOCK, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 221 /* ^\\s* */), &rt::g_checked(n::G__A_CLOCK_MINUTES, "_A_CLOCK_MINUTES")?)?, rt::k(K + 226 /* \\s*(?:past|to)\\s* */))?, &rt::g_checked(n::G__AN_HOUR, "_AN_HOUR")?)?, rt::k(K + 227 /* \\s*$ */))?, &V::Int(0))?);
    rt::gset(n::G__A_WEIGHT, rt::pattern(rt::k(K + 228 /* \\b\\d+(?:\\.\\d+)?\\s*(?:lb|lbs|pounds?|kg|kilos?|oz|ounces?)\\b */), &V::Int(2))?);
    rt::gset(n::G__AROUND_THE_FIGURES, rt::b(B::frozenset, &[rt::split(rt::k(K + 229))?], &[])?);
    rt::gset(n::G__A_FIGURE_IN_THE_LINE, rt::pattern(rt::k(K + 230), &V::Int(2))?);
    rt::gset(n::G__only_the_arrivals_figures, rt::def(&SIG__only_the_arrivals_figures, vec![], self::_only_the_arrivals_figures));
    rt::gset(n::G__ASKS_OR_THANKS, rt::pattern(rt::k(K + 231), &V::Int(0))?);
    rt::gset(n::G_MORE_OF_THE_NEWS, rt::k(K + 232).clone());
    rt::gset(n::G_MORE_OF_THE_NEWS_SCORE, rt::k(K + 233).clone());
    rt::gset(n::G_MORE_OF_THE_NEWS_ARRIVAL, rt::k(K + 234).clone());
    rt::gset(n::G__MORE_OF_THE_NEWS_MARKS, rt::k(K + 235).clone());
    rt::gset(n::G_reads_as_the_detail_line, rt::def(&SIG_reads_as_the_detail_line, vec![], self::reads_as_the_detail_line));
    rt::gset(n::G_the_reply_just_cheered, rt::def(&SIG_the_reply_just_cheered, vec![], self::the_reply_just_cheered));
    rt::gset(n::G_a_detail_of_the_news, rt::def(&SIG_a_detail_of_the_news, vec![V::Undef, V::None], self::a_detail_of_the_news));
    rt::gset(n::G_a_birth_just_announced, rt::def(&SIG_a_birth_just_announced, vec![], self::a_birth_just_announced));
    rt::gset(n::G_reads_as_a_detail_of_the_news, rt::def(&SIG_reads_as_a_detail_of_the_news, vec![V::Undef, V::None], self::reads_as_a_detail_of_the_news));
    rt::gset(n::G_reads_as_good_news, rt::def(&SIG_reads_as_good_news, vec![], self::reads_as_good_news));
    rt::gset(n::G_NOBODY, rt::k(K + 236).clone());
    rt::gset(n::G__TOLD, rt::k(K + 237).clone());
    rt::gset(n::G_NOBODY_SAID_ANYTHING, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 238 /* (?P<first>\\b */), &rt::g_checked(n::G_NOBODY, "NOBODY")?)?, rt::k(K + 239 /* \\s+(?:even\\s+|ever\\s+|actually\\s+|\\w+\\s+){0,2}?(?P<verb> */))?, &rt::g_checked(n::G__TOLD, "_TOLD")?)?, rt::k(K + 240 /* )\\b)|(?P<object>\\b */))?, &rt::g_checked(n::G__TOLD, "_TOLD")?)?, rt::k(K + 241))?, &V::Int(2))?);
    rt::gset(n::G_CLAUSE, rt::pattern(rt::k(K + 242), &V::Int(0))?);
    rt::gset(n::G_SPEAKER, rt::b(B::frozenset, &[rt::k(K + 243).clone()], &[])?);
    rt::gset(n::G__the_speaker_is_the_quiet_one, rt::def(&SIG__the_speaker_is_the_quiet_one, vec![], self::_the_speaker_is_the_quiet_one));
    rt::gset(n::G_TAKES_A_CLAUSE, rt::b(B::frozenset, &[rt::k(K + 244).clone()], &[])?);
    rt::gset(n::G_SILENCE_WORDS, rt::b(B::frozenset, &[rt::k(K + 245).clone()], &[])?);
    rt::gset(n::G_CLAUSE_STOPS, rt::b(B::frozenset, &[rt::k(K + 246).clone()], &[])?);
    rt::gset(n::G__the_silence_is_the_whole_of_it, rt::def(&SIG__the_silence_is_the_whole_of_it, vec![], self::_the_silence_is_the_whole_of_it));
    rt::gset(n::G_reads_as_a_win_a_cost_came_with, rt::def(&SIG_reads_as_a_win_a_cost_came_with, vec![], self::reads_as_a_win_a_cost_came_with));
    rt::gset(n::G_reads_as_a_win_nobody_noticed, rt::def(&SIG_reads_as_a_win_nobody_noticed, vec![], self::reads_as_a_win_nobody_noticed));
    rt::gset(n::G_NEGATED, rt::pattern(rt::k(K + 247), &V::Int(2))?);
    rt::gset(n::G_DENIED, rt::pattern(rt::k(K + 248), &V::Int(2))?);
    rt::gset(n::G__denied, rt::def(&SIG__denied, vec![V::Undef, V::Undef, V::None], self::_denied));
    rt::gset(n::G_reads_as_recovery, rt::def(&SIG_reads_as_recovery, vec![], self::reads_as_recovery));
    rt::gset(n::G_SETTLED, V::tuple(vec![rt::pattern(rt::k(K + 249), &V::Int(2))?, rt::pattern(rt::k(K + 250 /* \\b(?:ok|okay|alright|fine)\\s+now\\b */), &V::Int(2))?, rt::pattern(rt::k(K + 251), &V::Int(2))?, rt::pattern(rt::k(K + 252), &V::Int(2))?, rt::pattern(rt::k(K + 253 /* \\b(?:went|goes)\\s+(?:away|down)\\b */), &V::Int(2))?, rt::pattern(rt::k(K + 254), &V::Int(2))?, rt::pattern(rt::k(K + 255 /* \\b(?:gone|come|went)\\s+(?:down|away|off)\\b */), &V::Int(2))?, rt::pattern(rt::k(K + 256 /* \\b(?:eased|calmed|settled|cleared)\\s+(?:off|down|up)\\b */), &V::Int(2))?, rt::pattern(rt::k(K + 257), &V::Int(2))?, rt::pattern(rt::k(K + 258), &V::Int(2))?, rt::pattern(rt::k(K + 259 /* \\bit'?s\\s+(?:all\\s+)?gone\\b */), &V::Int(2))?, rt::pattern(rt::k(K + 260), &V::Int(2))?, rt::pattern(rt::k(K + 261), &V::Int(2))?, rt::pattern(rt::k(K + 262), &V::Int(2))?, rt::pattern(rt::k(K + 263), &V::Int(2))?, rt::pattern(rt::k(K + 264 /* \\bhealed\\s+(?:up|over|now|nicely|well)\\b */), &V::Int(2))?, rt::pattern(rt::k(K + 265), &V::Int(2))?, rt::pattern(rt::k(K + 266), &V::Int(2))?]));
    rt::gset(n::G_WORRY_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 267))?], &[])?);
    rt::gset(n::G_worry_on_the_table, rt::def(&SIG_worry_on_the_table, vec![V::Undef, V::Int(4)], self::worry_on_the_table));
    rt::gset(n::G_ASK_OPEN, rt::pattern(rt::k(K + 268), &V::Int(2))?);
    rt::gset(n::G_BARE_GONE, rt::pattern(rt::k(K + 269 /* \\b(?:gone|went)\\b(?!\\s*(?:down|away|off|all)) */), &V::Int(2))?);
    rt::gset(n::G_BODY_GAVE_WAY, rt::pattern(rt::k(K + 270), &V::Int(2))?);
    rt::gset(n::G_the_tail_adds_nothing, rt::def(&SIG_the_tail_adds_nothing, vec![], self::the_tail_adds_nothing));
    rt::gset(n::G__a_bare_gone_is_not_the_news, rt::def(&SIG__a_bare_gone_is_not_the_news, vec![], self::_a_bare_gone_is_not_the_news));
    rt::gset(n::G_SETTLED_TAIL, rt::pattern(rt::k(K + 271), &V::Int(2))?);
    rt::gset(n::G_the_news_is_the_whole_of_it, rt::def(&SIG_the_news_is_the_whole_of_it, vec![], self::the_news_is_the_whole_of_it));
    rt::gset(n::G_CLEAR_RESULT, V::tuple(vec![rt::pattern(rt::k(K + 272 /* \\b(?:in|out\\s+of)\\s+(?:full\\s+)?remission\\b */), &V::Int(2))?, rt::pattern(rt::k(K + 273), &V::Int(2))?, rt::pattern(rt::k(K + 274), &V::Int(2))?, rt::pattern(rt::k(K + 275), &V::Int(2))?, rt::pattern(rt::k(K + 276), &V::Int(2))?, rt::pattern(rt::k(K + 277), &V::Int(2))?, rt::pattern(rt::k(K + 278), &V::Int(2))?, rt::pattern(rt::k(K + 279), &V::Int(2))?]));
    rt::gset(n::G_CLEAR_TAIL, rt::pattern(rt::k(K + 280), &V::Int(2))?);
    rt::gset(n::G_NOT_CLEAR, rt::pattern(rt::k(K + 281), &V::Int(2))?);
    rt::gset(n::G_reads_as_a_clear_result, rt::def(&SIG_reads_as_a_clear_result, vec![], self::reads_as_a_clear_result));
    rt::gset(n::G_reads_as_settled, rt::def(&SIG_reads_as_settled, vec![], self::reads_as_settled));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    init_1()?;
    Ok(())
}
