//! Generated from `bot/memory/narrow.py` by tools/py2rs.py.
//!
//! The part of an answer that a follow-up asks for.
//!
//! A follow-up often asks about the answer the bot has just given: after "How do I roast a
//! chicken?", "what temperature should the oven be?" wants the oven temperature, not the whole
//! method again. STYLE.md says never answer the same way twice in a row, and the full answer is
//! already on screen, so this returns the sentence, clause or number that answers the property
//! asked for ("190C (170C fan).", "40 to 45 minutes.", "20 minutes per 500g.").
//!
//! It is deliberately conservative. It only acts when the line asks for a property it knows how
//! to find (time, heat, amount, money, distance, order), and it returns None rather than guess:
//! a sentence with several different times is handed back whole unless the question or the
//! sentence says which one is meant. The caller decides whether the entry is the right one; this
//! module only reads the answer.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 338;
const K: u32 = 59420;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 26947;
    pub const G_PLACE: u32 = 26948;
    pub const G_COOKS: u32 = 26949;
    pub const G_URGENT: u32 = 26950;
    pub const G_ASKS: u32 = 26951;
    pub const G_DONENESS: u32 = 26952;
    pub const G_ASKS_THE_DATE_ITSELF: u32 = 26953;
    pub const G_A_LENGTH: u32 = 26954;
    pub const G_LENGTH_FILLER: u32 = 26955;
    pub const G_LENGTH_NAMED_DAYS: u32 = 26956;
    pub const G_only_a_length: u32 = 26957;
    pub const G_NOT_RELATIVE: u32 = 26958;
    pub const G_SPAN_FILLER: u32 = 26959;
    pub const G_CLOCK: u32 = 26960;
    pub const G_CAUSE: u32 = 26961;
    pub const G_REMEDY: u32 = 26962;
    pub const G_SYMPTOM: u32 = 26963;
    pub const G_REMEDY_CUT: u32 = 26964;
    pub const G_REMEDY_JOINER: u32 = 26965;
    pub const G__the_remedy_in: u32 = 26966;
    pub const G_carries: u32 = 26967;
    pub const G_MONTHS_LONG: u32 = 26968;
    pub const G_WEEKDAY_OR_CLOCK: u32 = 26969;
    pub const G_DAY_OR_YEAR: u32 = 26970;
    pub const G_DATED_STRONG: u32 = 26971;
    pub const G_has_a_date: u32 = 26972;
    pub const G_FULL_LENGTH: u32 = 26973;
    pub const G_AMOUNT_UNIT: u32 = 26974;
    pub const G_SIGNALS: u32 = 26975;
    pub const G_SPANS: u32 = 26976;
    pub const G_RATE: u32 = 26977;
    pub const G_FREQUENCY_AFTER: u32 = 26978;
    pub const G_FREQUENCY_AFTER_TIMES: u32 = 26979;
    pub const G_FREQUENCY_BEFORE: u32 = 26980;
    pub const G_FREQUENCY_AFTER_AT_A_TIME: u32 = 26981;
    pub const G_LENGTH_OF_THE_JOB: u32 = 26982;
    pub const G__NoLength: u32 = 26983;
    pub const G_NO_LENGTH: u32 = 26984;
    pub const G_A_COUNTDOWN: u32 = 26985;
    pub const G_A_MOMENT: u32 = 26986;
    pub const G_RATE_LEAD: u32 = 26987;
    pub const G_A_SET_OF_STEPS: u32 = 26988;
    pub const G_SEQUENCE: u32 = 26989;
    pub const G_WAIT: u32 = 26990;
    pub const G_STEP: u32 = 26991;
    pub const G_AFTER: u32 = 26992;
    pub const G_OVEN: u32 = 26993;
    pub const G_WHERE: u32 = 26994;
    pub const G_BEFORE: u32 = 26995;
    pub const G_RESULT: u32 = 26996;
    pub const G_BARE_UNIT: u32 = 26997;
    pub const G_KEEPS: u32 = 26998;
    pub const G_QUALIFIER_WORDS: u32 = 26999;
    pub const G_QUALIFIER: u32 = 27000;
    pub const G_QUALIFIER_FILLER: u32 = 27001;
    pub const G_SENTENCE: u32 = 27002;
    pub const G_NUM_RANGE: u32 = 27003;
    pub const G_RANGE_JOIN: u32 = 27004;
    pub const G_THOUSANDS: u32 = 27005;
    pub const G_THOUSANDS_JOIN: u32 = 27006;
    pub const G_pieces_of: u32 = 27007;
    pub const G_WORD: u32 = 27008;
    pub const G_EMPTY: u32 = 27009;
    pub const G_SAME: u32 = 27010;
    pub const G__same: u32 = 27011;
    pub const G_OPTION: u32 = 27012;
    pub const G_NOT_OPTION: u32 = 27013;
    pub const G_FOLLOW_UP: u32 = 27014;
    pub const G_UNIT: u32 = 27015;
    pub const G_NAMING_IGNORE: u32 = 27016;
    pub const G_BARE_RANGE: u32 = 27017;
    pub const G_ASKS_ABOUT_IT: u32 = 27018;
    pub const G_ASKING_ONLY: u32 = 27019;
    pub const G_YES_NO: u32 = 27020;
    pub const G_STEP_VERB: u32 = 27021;
    pub const G_step_word: u32 = 27022;
    pub const G_kind_of: u32 = 27023;
    pub const G_asks_a_part: u32 = 27024;
    pub const G__named_follow_up: u32 = 27025;
    pub const G__COUNTED_UNIT: u32 = 27026;
    pub const G__gives_a_figure_in: u32 = 27027;
    pub const G_CLAUSE_BREAK: u32 = 27028;
    pub const G__the_clause_in_the_unit: u32 = 27029;
    pub const G__the_sentence_in_the_unit: u32 = 27030;
    pub const G_part_in_the_unit: u32 = 27031;
    pub const G_PAPERWORK: u32 = 27032;
    pub const G_A_VALIDITY_ASK: u32 = 27033;
    pub const G_asked_unit: u32 = 27034;
    pub const G__states_a_length: u32 = 27035;
    pub const G_OUTCOME_ASKS: u32 = 27036;
    pub const G_the_outcome_asked: u32 = 27037;
    pub const G_the_part_asked: u32 = 27038;
    pub const G_A_RATE_ON_A_FIGURE: u32 = 27039;
    pub const G_A_PERIOD_IN_A_LINE: u32 = 27040;
    pub const G__a_rate_cut_from_its_figure: u32 = 27041;
    pub const G_narrow: u32 = 27042;
    pub const G_JOINS: u32 = 27043;
    pub const G__STATE_LENGTH_ASKS: u32 = 27044;
    pub const G__A_DOING: u32 = 27045;
    pub const G__a_length_of_a_doing: u32 = 27046;
    pub const G__A_CUT_OFF_BEFORE: u32 = 27047;
    pub const G__A_CUT_OFF_AFTER: u32 = 27048;
    pub const G__A_DURATION_VERB: u32 = 27049;
    pub const G__IN_MONTHS_OR_YEARS: u32 = 27050;
    pub const G__A_RANGE: u32 = 27051;
    pub const G__A_BARE_FIGURE: u32 = 27052;
    pub const G__a_cut_off_not_a_length: u32 = 27053;
    pub const G__a_clause_before: u32 = 27054;
    pub const G_the_doings_length: u32 = 27055;
    pub const G__the_clause_around: u32 = 27056;
    pub const G__at_another_place: u32 = 27057;
    pub const G__gives_another_places_figure: u32 = 27058;
    pub const G__narrow: u32 = 27059;
    pub const G_NO_SET_TIME: u32 = 27060;
    pub const G_A_STAGE: u32 = 27061;
    pub const G_A_START_LEAD: u32 = 27062;
    pub const G__the_start_age: u32 = 27063;
    pub const G__the_time_it_does_keep: u32 = 27064;
    pub const G__A_PERIOD_OF_EXTENT: u32 = 27065;
    pub const G__a_period_of_extent: u32 = 27066;
    pub const G__says_a_time: u32 = 27067;
    pub const G__only_a_cut_off: u32 = 27068;
    pub const G__the_answer_said_again: u32 = 27069;
    pub const G_A_WHEN_WORD: u32 = 27070;
    pub const G__the_sentence_a_figure_hangs_on: u32 = 27071;
    pub const G_ASKS_FREQUENCY: u32 = 27072;
    pub const G_FREQUENCY: u32 = 27073;
    pub const G_FREQUENCY_IGNORE: u32 = 27074;
    pub const G_ASKED_UNIT: u32 = 27075;
    pub const G__UNITS: u32 = 27076;
    pub const G__unit_stem: u32 = 27077;
    pub const G_RATE_FREQ: u32 = 27078;
    pub const G_FREQ_CLAUSE: u32 = 27079;
    pub const G__same_word: u32 = 27080;
    pub const G__names_one_of: u32 = 27081;
    pub const G_TRIGGER_PATTERN: u32 = 27082;
    pub const G_TRIGGER: u32 = 27083;
    pub const G_RATE_INTERVAL: u32 = 27084;
    pub const G_A_BARE_COUNT: u32 = 27085;
    pub const G__only_a_count: u32 = 27086;
    pub const G_ONLY_THE_INTERVAL_ASK: u32 = 27087;
    pub const G_NO_INTERVAL_SAID: u32 = 27088;
    pub const G_A_HOW_OFTEN_THE_DOING: u32 = 27089;
    pub const G__how_often: u32 = 27090;
    pub const G_FREQ_LIMIT: u32 = 27091;
    pub const G_FREQ_PORTION: u32 = 27092;
    pub const G__counts_on_the_answer: u32 = 27093;
    pub const G__freq_clause: u32 = 27094;
    pub const G__dated: u32 = 27095;
    pub const G_ASKS_FOR_A_HAND: u32 = 27096;
    pub const G_NAMES_A_PART: u32 = 27097;
    pub const G__the_part_they_named: u32 = 27098;
    pub const G__not_a_figure: u32 = 27099;
    pub const G__named_clause: u32 = 27100;
    pub const G__root: u32 = 27101;
    pub const G__says: u32 = 27102;
    pub const G__informative: u32 = 27103;
    pub const G__cuts_a_list: u32 = 27104;
    pub const G__with_unit: u32 = 27105;
    pub const G__property_ask: u32 = 27106;
    pub const G_OWN_SAVING: u32 = 27107;
    pub const G__option_ask: u32 = 27108;
    pub const G__stands_alone: u32 = 27109;
    pub const G__by_option: u32 = 27110;
    pub const G__only_a_qualifier: u32 = 27111;
    pub const G_SAYS_SOMETHING: u32 = 27112;
    pub const G_BAREST_VERDICT: u32 = 27113;
    pub const G__by_step: u32 = 27114;
    pub const G__with_the_script: u32 = 27115;
    pub const G_QUOTED_WORDS: u32 = 27116;
    pub const G_QUOTED_WORDS_SINGLE: u32 = 27117;
    pub const G__the_quotation: u32 = 27118;
    pub const G__to_the_end_of_the_script: u32 = 27119;
    pub const G__by_words: u32 = 27120;
    pub const G_DURATION_ADJECTIVE: u32 = 27121;
    pub const G__as_a_length: u32 = 27122;
    pub const G_POINTS_BACK: u32 = 27123;
    pub const G__names_a_thing: u32 = 27124;
    pub const G_CARRIES_ON: u32 = 27125;
    pub const G_EITHER_OR: u32 = 27126;
    pub const G_FIGURE_MEASURE: u32 = 27127;
    pub const G__measure: u32 = 27128;
    pub const G__figure: u32 = 27129;
    pub const G__a_figure_each: u32 = 27130;
    pub const G_A_UNIT_WORD: u32 = 27131;
    pub const G_A_BARE_RANGE: u32 = 27132;
    pub const G_A_FOR_A_THING: u32 = 27133;
    pub const G__the_item_they_named: u32 = 27134;
    pub const G__the_half_they_named: u32 = 27135;
    pub const G_IN_A_RELATIVE: u32 = 27136;
    pub const G_A_WEATHER_WINDOW: u32 = 27137;
    pub const G_AT_A_TIME: u32 = 27138;
    pub const G_IN_A_CONDITION: u32 = 27139;
    pub const G_A_BOUNDED: u32 = 27140;
    pub const G_A_STATE_FOR: u32 = 27141;
    pub const G_A_RELATIVE_AFTER: u32 = 27142;
    pub const G__a_condition: u32 = 27143;
    pub const G__part: u32 = 27144;
    pub const G__canonical: u32 = 27145;
    pub const G__a_frequency: u32 = 27146;
    pub const G__same_step: u32 = 27147;
    pub const G__step_time: u32 = 27148;
    pub const G_ASIDE: u32 = 27149;
    pub const G_ASIDE_ON: u32 = 27150;
    pub const G_HELD: u32 = 27151;
    pub const G__aside_held: u32 = 27152;
    pub const G__aside_back: u32 = 27153;
    pub const G_clauses: u32 = 27154;
    pub const G_clauses_bare: u32 = 27155;
    pub const G_NAMED_BREAK: u32 = 27156;
    pub const G_LEANING: u32 = 27157;
    pub const G_CLAUSE_BREAK_COLON: u32 = 27158;
    pub const G__clause: u32 = 27159;
    pub const G__clause_with: u32 = 27160;
    pub const G__clause_holding: u32 = 27161;
    pub const G_words_of: u32 = 27162;
    pub const G_flat: u32 = 27163;
    pub const G_tidy: u32 = 27164;
}


/// Whether the line says nothing but how long the thing has been going.
///
/// "its been like that for a week" after an answer is the person telling that answer how long
/// it has had, and it is not a new ask: the episode it belongs to is the answer, and the reply
/// that fits is the question a length asks. Read here rather than in one module, because both
/// the store's own reply and the knowledge base's repeat handling need the same reading, and
/// neither may answer such a line twice.
pub fn only_a_length(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_rest = V::Undef;
    if (!rt::isa(&v_text, &[B::str]) || rt::contains(&v_text, rt::k(K + 0 /* ? */))?) {
        return Ok(V::Bool(false));
    }
    v_found = rt::method(&rt::g(n::G_A_LENGTH), "search", &[v_text.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::Bool(false));
    }
    v_rest = rt::split(&rt::method(&rt::add(&rt::add(&rt::slice(&v_text, &V::None, &rt::method(&v_found, "start", &[], &[])?, &V::None)?, rt::k(K + 1 /*   */))?, &rt::slice(&v_text, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?)?, "replace", &[rt::k(K + 2 /* , */).clone(), rt::k(K + 1 /*   */).clone()], &[])?)?;
    if rt::gt(&V::int(rt::len(&v_rest)?), &V::Int(6))? {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r1 = true;
    'g1: for x2 in rt::iter(&v_rest)? {
    let v_word = x2;
    if !rt::contains(&rt::g(n::G_LENGTH_FILLER), &rt::lower(&v_word)?)? { r1 = false; break 'g1; }
    }
r1 }));
}
static SIG_only_a_length: rt::Sig = rt::Sig { name: "only_a_length", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The clause of a symptom answer that says what to take, or None when there is none.
///
/// The remedy is rarely the answer's opening. "Most back pain is muscular and settles in two to
/// six weeks ... and take paracetamol or ibuprofen if you can" gives what to take at the end of
/// its longest sentence, and that clause - not the paragraph it sits in - is the answer to
/// "what can i take". A sentence that names a remedy in three words takes the clause after it,
/// because "Paracetamol or ibuprofen" on its own says the medicine and nothing about it.
pub fn _the_remedy_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_sentence = V::Undef;
    let mut v_pieces = V::Undef;
    let mut v_at = V::Undef;
    let mut v_piece = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_part = V::Undef;
    v_said = rt::str(&{ let o3 = v_said.clone(); if rt::truthy(&o3) { o3 } else { rt::k(K + 3 /*  */).clone() } });
    if (!rt::truthy(&rt::method(&rt::g(n::G_REMEDY), "search", &[v_said.clone()], &[])?) || !rt::truthy(&rt::method(&rt::g(n::G_SYMPTOM), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    'l7: for x4 in rt::iter(&V::list({ let mut l5: Vec<V> = Vec::new();
    for x6 in rt::iter(&rt::method(&rt::g(n::G_SENTENCE), "split", &[v_said.clone()], &[])?)? {
    let v_s = x6;
    if !rt::truthy(&rt::strip(&v_s)?) { continue; }
    l5.push(rt::strip(&v_s)?);
    }
l5 }))? {
        v_sentence = x4;
        v_pieces = V::list({ let mut l8: Vec<V> = Vec::new();
        for x9 in rt::iter(&rt::method(&rt::g(n::G_REMEDY_CUT), "split", &[v_sentence.clone()], &[])?)? {
        let v_piece = x9;
        if !rt::truthy(&rt::strip(&v_piece)?) { continue; }
        l8.push(rt::strip(&v_piece)?);
        }
l8 });
        'l11: for x10 in rt::iter(&rt::b(B::enumerate, &[v_pieces.clone()], &[])?)? {
            let w12 = x10;
            let u12 = rt::unpack(&w12, 2)?;
            v_at = u12[0].clone();
            v_piece = u12[1].clone();
            if !rt::truthy(&rt::method(&rt::g(n::G_REMEDY), "search", &[v_piece.clone()], &[])?) {
                continue 'l11;
            }
            v_kept = V::list(vec![v_piece.clone()]);
            'l13: loop {
                if !(rt::lt(&rt::add(&v_at, &V::int(rt::len(&v_kept)?))?, &V::int(rt::len(&v_pieces)?))? && rt::lt(&V::int(rt::len(&rt::split(&rt::method(rt::k(K + 1 /*   */), "join", &[v_kept.clone()], &[])?)?)?), &V::Int(6))?) { break 'l13; }
                let _ = rt::method(&v_kept, "append", &[rt::index(&v_pieces, &rt::add(&v_at, &V::int(rt::len(&v_kept)?))?)?], &[])?;
            }
            v_part = self::tidy(&[rt::method(&rt::g(n::G_REMEDY_JOINER), "sub", &[rt::k(K + 3 /*  */).clone(), rt::method(&rt::method(rt::k(K + 4 /* ,  */), "join", &[v_kept.clone()], &[])?, "strip", &[rt::k(K + 5 /*  ,;: */).clone()], &[])?], &[])?])?;
            if (rt::truthy(&v_part) && rt::eq(&rt::method(&v_part, "count", &[rt::k(K + 7 /* ( */).clone()], &[])?, &rt::method(&v_part, "count", &[rt::k(K + 6 /* ) */).clone()], &[])?)) {
                return Ok(v_part.clone());
            }
        }
    }
    return Ok(V::None);
}
static SIG__the_remedy_in: rt::Sig = rt::Sig { name: "_the_remedy_in", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// Whether an answer holds the part a line of this kind asks for.
///
/// A figure is the part for money, a time or a date; a remedy is a sentence that names one, so
/// it is read by its own words rather than by a number. A caller that only needs to know
/// whether handing this answer back would answer the line uses this, and the answer itself is
/// still given in full or under a lead-in.
pub fn carries(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_kind = a[1].clone();
    let mut v_span = V::Undef;
    if rt::eq_str(&v_kind, "remedy") {
        return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_REMEDY), "search", &[rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o14 = v_reply.clone(); if rt::truthy(&o14) { o14 } else { rt::k(K + 3 /*  */).clone() } }))?)?], &[])?], &[])?)));
    }
    v_span = rt::get(&rt::g(n::G_SPANS), &rt::str(&{ let o15 = v_kind.clone(); if rt::truthy(&o15) { o15 } else { rt::k(K + 3 /*  */).clone() } }))?;
    return Ok(V::Bool((rt::truthy(&v_span) && rt::truthy(&rt::method(&v_span, "search", &[rt::str(&{ let o16 = v_reply.clone(); if rt::truthy(&o16) { o16 } else { rt::k(K + 3 /*  */).clone() } })], &[])?))));
}
static SIG_carries: rt::Sig = rt::Sig { name: "carries", params: &["reply", "kind"], positional: 2, vararg: false, kwarg: false };

/// Whether a sentence gives a date, counting a bare number only when it is not money.
pub fn has_a_date(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    if rt::truthy(&rt::method(&rt::g(n::G_DATED_STRONG), "search", &[v_sentence.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::index(&rt::g(n::G_SPANS), rt::k(K + 9 /* date */))?, "search", &[rt::method(&rt::index(&rt::g(n::G_SPANS), rt::k(K + 10 /* money */))?, "sub", &[rt::k(K + 1 /*   */).clone(), v_sentence.clone()], &[])?], &[])?)));
}
static SIG_has_a_date: rt::Sig = rt::Sig { name: "has_a_date", params: &["sentence"], positional: 1, vararg: false, kwarg: false };

pub fn _NoLength___bool__(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_self = a[0].clone();
    return Ok(V::Bool(false));
}
static SIG__NoLength___bool__: rt::Sig = rt::Sig { name: "__bool__", params: &["self"], positional: 1, vararg: false, kwarg: false };
fn _NoLength___bool___defaults() -> R<Vec<V>> { Ok(vec![]) }

pub fn _NoLength___repr__(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_self = a[0].clone();
    return Ok(rt::k(K + 11 /* NO_LENGTH */).clone());
}
static SIG__NoLength___repr__: rt::Sig = rt::Sig { name: "__repr__", params: &["self"], positional: 1, vararg: false, kwarg: false };
fn _NoLength___repr___defaults() -> R<Vec<V>> { Ok(vec![]) }
static CLASS__NoLength: rt::Class = rt::Class { name: "_NoLength", methods: &[("__bool__", &SIG__NoLength___bool__, _NoLength___bool__, _NoLength___bool___defaults), ("__repr__", &SIG__NoLength___repr__, _NoLength___repr__, _NoLength___repr___defaults)] };

/// `text` cut into pieces on `pattern`, with a numeric range and a thousands comma kept whole.
pub fn pieces_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_pattern = a[1].clone();
    let mut v_guarded = V::Undef;
    v_guarded = rt::method(&rt::g(n::G_NUM_RANGE), "sub", &[{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["found"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_found = a[0].clone();
    Ok(rt::method(&rt::method(&v_found, "group", &[V::Int(0)], &[])?, "replace", &[rt::k(K + 12 /*  and  */).clone(), rt::g(n::G_RANGE_JOIN)], &[])?)
}) }, rt::str(&{ let o17 = v_text.clone(); if rt::truthy(&o17) { o17 } else { rt::k(K + 3 /*  */).clone() } })], &[])?;
    v_guarded = rt::method(&rt::g(n::G_THOUSANDS), "sub", &[rt::g(n::G_THOUSANDS_JOIN), v_guarded.clone()], &[])?;
    return Ok(V::list({ let mut l18: Vec<V> = Vec::new();
    for x19 in rt::iter(&rt::b(B::re_split, &[v_pattern.clone(), v_guarded.clone()], &[])?)? {
    let v_piece = x19;
    l18.push(rt::method(&rt::method(&v_piece, "replace", &[rt::g(n::G_RANGE_JOIN), rt::k(K + 12 /*  and  */).clone()], &[])?, "replace", &[rt::g(n::G_THOUSANDS_JOIN), rt::k(K + 2 /* , */).clone()], &[])?);
    }
l18 }));
}
static SIG_pieces_of: rt::Sig = rt::Sig { name: "pieces_of", params: &["text", "pattern"], positional: 2, vararg: false, kwarg: false };

pub fn _same(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_group = V::Undef;
    let mut v_word = V::Undef;
    v_group = rt::b(B::frozenset, &[rt::split(&rt::str(&v_words))?], &[])?;
    'l21: for x20 in rt::iter(&v_group)? {
        v_word = x20;
        let w22 = v_group.clone();
        rt::set_index(&rt::g(n::G_SAME), &v_word, w22)?;
    }
    Ok(V::None)
}
static SIG__same: rt::Sig = rt::Sig { name: "_same", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// The verb a yes/no question names as its step, or None when it names none.
pub fn step_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_question = a[0].clone();
    let mut v_found = V::Undef;
    v_found = rt::method(&rt::g(n::G_STEP_VERB), "search", &[self::flat(&[v_question.clone()])?], &[])?;
    return Ok(if rt::truthy(&v_found) { rt::lower(&rt::method(&v_found, "group", &[V::Int(1)], &[])?)? } else { V::None });
}
static SIG_step_word: rt::Sig = rt::Sig { name: "step_word", params: &["question"], positional: 1, vararg: false, kwarg: false };

/// The property the line asks for: money, distance, time, heat, amount, order or None.
pub fn kind_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_question = a[0].clone();
    let mut v_clean = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_pattern = V::Undef;
    v_clean = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o23 = v_question.clone(); if rt::truthy(&o23) { o23 } else { rt::k(K + 3 /*  */).clone() } }))?)?], &[])?;
    'l25: for x24 in rt::iter(&rt::g(n::G_ASKS))? {
        let w26 = x24;
        let u26 = rt::unpack(&w26, 2)?;
        v_kind = u26[0].clone();
        v_pattern = u26[1].clone();
        if rt::truthy(&rt::method(&v_pattern, "search", &[v_clean.clone()], &[])?) {
            if (rt::eq_str(&v_kind, "date") && rt::truthy(&rt::method(&rt::g(n::G_DONENESS), "search", &[v_clean.clone()], &[])?)) {
                return Ok(V::None);
            }
            return Ok(v_kind.clone());
        }
    }
    return Ok(V::None);
}
static SIG_kind_of: rt::Sig = rt::Sig { name: "kind_of", params: &["question"], positional: 1, vararg: false, kwarg: false };

/// Whether a follow-up asks for a part of the answer: a figure, a step or a property.
pub fn asks_a_part(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_question = a[0].clone();
    return Ok({ let o32 = V::Bool(!rt::is_none(&self::kind_of(&[v_question.clone()])?)); if rt::truthy(&o32) { o32 } else { { let o31 = self::_property_ask(&[v_question.clone()])?; if rt::truthy(&o31) { o31 } else { { let o30 = self::_option_ask(&[v_question.clone()])?; if rt::truthy(&o30) { o30 } else { { let o29 = self::_named_follow_up(&[v_question.clone()])?; if rt::truthy(&o29) { o29 } else { { let o28 = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_YES_NO), "search", &[self::flat(&[v_question.clone()])?], &[])?)); if rt::truthy(&o28) { o28 } else { { let o27 = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_ASKS_FREQUENCY), "search", &[self::flat(&[v_question.clone()])?], &[])?)); if rt::truthy(&o27) { o27 } else { V::Bool(rt::truthy(&rt::method(&rt::g(n::G_ASKS_FOR_A_HAND), "search", &[self::flat(&[v_question.clone()])?], &[])?)) } } } } } } } } } } } });
}
static SIG_asks_a_part: rt::Sig = rt::Sig { name: "asks_a_part", params: &["question"], positional: 1, vararg: false, kwarg: false };

/// Whether the line follows up on a thing it names ("and if I use a loaf tin?").
pub fn _named_follow_up(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_question = a[0].clone();
    let mut v_clean = V::Undef;
    let mut v_named = V::Undef;
    v_clean = self::flat(&[v_question.clone()])?;
    if !rt::truthy(&rt::method(&rt::g(n::G_FOLLOW_UP), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_named = V::list({ let mut l33: Vec<V> = Vec::new();
    for x34 in rt::iter(&self::words_of(&[v_clean.clone()])?)? {
    let v_word = x34;
    if !(!rt::contains(&rt::g(n::G_NAMING_IGNORE), &v_word)? && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))?) { continue; }
    l33.push(v_word.clone());
    }
l33 });
    return Ok(V::Bool({ let c35_0 = V::Int(1); let c35_1 = V::int(rt::len(&v_named)?); rt::le(&c35_0, &c35_1)? && { let c35_2 = V::Int(4); rt::le(&c35_1, &c35_2)? } }));
}
static SIG__named_follow_up: rt::Sig = rt::Sig { name: "_named_follow_up", params: &["question"], positional: 1, vararg: false, kwarg: false };

/// Whether this part of an answer gives a figure in that unit ("about eight weeks").
///
/// The unit word has to be counting a figure, and the figure has to be the word right before it:
/// "three times a week" says how often and "each week add a minute" says what to add, and
/// neither is the answer to "how many weeks".
pub fn _gives_a_figure_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_part = a[0].clone();
    let mut v_unit = a[1].clone();
    return Ok(V::Bool({ let mut r36 = false;
    'g36: for x37 in rt::iter(&rt::method(&rt::g(n::G__COUNTED_UNIT), "finditer", &[rt::str(&{ let o38 = v_part.clone(); if rt::truthy(&o38) { o38 } else { rt::k(K + 3 /*  */).clone() } })], &[])?)? {
    let v_hit = x37;
    if rt::eq(&self::_unit_stem(&[rt::method(&v_hit, "group", &[V::Int(1)], &[])?])?, &v_unit) { r36 = true; break 'g36; }
    }
r36 }));
}
static SIG__gives_a_figure_in: rt::Sig = rt::Sig { name: "_gives_a_figure_in", params: &["part", "unit"], positional: 2, vararg: false, kwarg: false };

/// The clause of that sentence that gives the figure, said on its own, or None.
///
/// "Each week add a minute to the jog and take one off the walk, and in about eight weeks you
/// will run 20 minutes without stopping" holds the figure in its second half, and that half is
/// what answers "how many weeks".
pub fn _the_clause_in_the_unit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_unit = a[1].clone();
    let mut v_clause = V::Undef;
    let mut v_part = V::Undef;
    'l41: for x39 in rt::iter(&rt::method(&rt::g(n::G_CLAUSE_BREAK), "split", &[rt::str(&{ let o40 = v_sentence.clone(); if rt::truthy(&o40) { o40 } else { rt::k(K + 3 /*  */).clone() } })], &[])?)? {
        v_clause = x39;
        v_part = rt::strip(&v_clause)?;
        if (!rt::truthy(&v_part) || !rt::truthy(&self::_gives_a_figure_in(&[v_part.clone(), v_unit.clone()])?)) {
            continue 'l41;
        }
        v_part = rt::b(B::re_sub, &[rt::k(K + 13 /* ^(?:and|but|so|then|also)\\s+ */).clone(), rt::k(K + 3 /*  */).clone(), v_part.clone()], &[("flags", V::Int(2))])?;
        if rt::ge(&V::int(rt::len(&rt::split(&v_part)?)?), &V::Int(3))? {
            return Ok(rt::add(&rt::method(&rt::slice(&v_part, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_part, &V::Int(1), &V::None, &V::None)?)?);
        }
    }
    return Ok(V::None);
}
static SIG__the_clause_in_the_unit: rt::Sig = rt::Sig { name: "_the_clause_in_the_unit", params: &["sentence", "unit"], positional: 2, vararg: false, kwarg: false };

/// The answer's own sentence that gives a figure in that unit, or None.
///
/// The plain narrowing hands back the first length in the answer, and an answer to a plan names
/// several: "one minute of easy jogging, two minutes of walking, repeated for 20 minutes, three
/// times a week ... and in about eight weeks you will run 20 minutes without stopping". Asked
/// "how many weeks", the 20 minutes answers a question nobody asked, so the sentence whose
/// figure is written in the unit asked is the one to hand back.
pub fn _the_sentence_in_the_unit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_unit = a[1].clone();
    let mut v_sentence = V::Undef;
    let mut v_part = V::Undef;
    'l44: for x42 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 14 /* (?<=[.!?])\\s+ */).clone(), rt::str(&{ let o43 = v_reply.clone(); if rt::truthy(&o43) { o43 } else { rt::k(K + 3 /*  */).clone() } })], &[])?)? {
        v_sentence = x42;
        v_part = rt::strip(&v_sentence)?;
        if (rt::truthy(&v_part) && rt::truthy(&self::_gives_a_figure_in(&[v_part.clone(), v_unit.clone()])?)) {
            return Ok({ let o45 = self::_the_clause_in_the_unit(&[v_part.clone(), v_unit.clone()])?; if rt::truthy(&o45) { o45 } else { v_part.clone() } });
        }
    }
    return Ok(V::None);
}
static SIG__the_sentence_in_the_unit: rt::Sig = rt::Sig { name: "_the_sentence_in_the_unit", params: &["reply", "unit"], positional: 2, vararg: false, kwarg: false };

/// The part of an answer that gives a figure in the unit the line asks for, or None.
///
/// "How many weeks should I train" after a plan that says sixteen weeks and three runs a week
/// wants the sixteen weeks, and this is the one caller that insists on it: a line about another
/// unit ("how many days a week" after an answer of 20 minutes) gets nothing here and is left to
/// whoever reads the sentence.
pub fn part_in_the_unit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_question = a[1].clone();
    let mut v_asked = V::Undef;
    let mut v_part = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_said = V::Undef;
    v_asked = rt::method(&rt::g(n::G_ASKED_UNIT), "search", &[rt::str(&{ let o46 = v_question.clone(); if rt::truthy(&o46) { o46 } else { rt::k(K + 3 /*  */).clone() } })], &[])?;
    if rt::is_none(&v_asked) {
        return Ok(V::None);
    }
    v_part = self::narrow(&[v_reply.clone(), v_question.clone(), rt::default(n::G_narrow, 2)])?;
    if (!rt::isa(&v_part, &[B::str]) || !rt::truthy(&rt::strip(&v_part)?)) {
        return Ok(V::None);
    }
    v_unit = self::_unit_stem(&[rt::method(&v_asked, "group", &[V::Int(1)], &[])?])?;
    v_said = V::list({ let mut l47: Vec<V> = Vec::new();
    for x48 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 15 /* [A-Za-z]+ */).clone(), v_part.clone()], &[])?)? {
    let v_word = x48;
    if !(rt::eq(&self::_unit_stem(&[v_word.clone()])?, &v_unit) && rt::contains(&rt::g(n::G__UNITS), &rt::method(&rt::lower(&v_word)?, "rstrip", &[rt::k(K + 16 /* s */).clone()], &[])?)?) { continue; }
    l47.push(v_word.clone());
    }
l47 });
    return Ok(if rt::truthy(&v_said) { v_part.clone() } else { V::None });
}
static SIG_part_in_the_unit: rt::Sig = rt::Sig { name: "part_in_the_unit", params: &["reply", "question"], positional: 2, vararg: false, kwarg: false };

/// The unit a "how many weeks" line asks for, as a stem, or None when it names none.
pub fn asked_unit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_question = a[0].clone();
    let mut v_asked = V::Undef;
    v_asked = rt::method(&rt::g(n::G_ASKED_UNIT), "search", &[rt::str(&{ let o49 = v_question.clone(); if rt::truthy(&o49) { o49 } else { rt::k(K + 3 /*  */).clone() } })], &[])?;
    return Ok(if rt::truthy(&v_asked) { self::_unit_stem(&[rt::method(&v_asked, "group", &[V::Int(1)], &[])?])? } else { V::None });
}
static SIG_asked_unit: rt::Sig = rt::Sig { name: "asked_unit", params: &["question"], positional: 1, vararg: false, kwarg: false };

/// Whether this part of an answer gives a figure in any unit at all ("20 minutes").
pub fn _states_a_length(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_part = a[0].clone();
    return Ok(V::Bool({ let mut r50 = false;
    'g50: for x51 in rt::iter(&rt::method(&rt::g(n::G__COUNTED_UNIT), "finditer", &[rt::str(&{ let o52 = v_part.clone(); if rt::truthy(&o52) { o52 } else { rt::k(K + 3 /*  */).clone() } })], &[])?)? {
    let v__ = x51;
    if true { r50 = true; break 'g50; }
    }
r50 }));
}
static SIG__states_a_length: rt::Sig = rt::Sig { name: "_states_a_length", params: &["part"], positional: 1, vararg: false, kwarg: false };

/// Which of the outcome asks the line makes, or "" when it makes none.
pub fn the_outcome_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_question = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_which = V::Undef;
    let mut v_pattern = V::Undef;
    v_said = self::flat(&[v_question.clone()])?;
    'l54: for x53 in rt::iter(&rt::g(n::G_OUTCOME_ASKS))? {
        let w55 = x53;
        let u55 = rt::unpack(&w55, 2)?;
        v_which = u55[0].clone();
        v_pattern = u55[1].clone();
        if rt::truthy(&rt::method(&v_pattern, "search", &[v_said.clone()], &[])?) {
            return Ok(v_which.clone());
        }
    }
    return Ok(rt::k(K + 3 /*  */).clone());
}
static SIG_the_outcome_asked: rt::Sig = rt::Sig { name: "the_outcome_asked", params: &["question"], positional: 1, vararg: false, kwarg: false };

/// The part of the answer the line asks for, with the unit it names respected.
///
/// "how many weeks" after a training plan was answered "20 minutes." - the narrowing takes the
/// first length in the answer, and that length is written in another unit than the one asked
/// for. A line that names its unit is answered by the figure the answer writes in that unit,
/// when the answer has one. A part that states no length at all ("9 to 10 for hard boiled") is
/// the answer's own shape for the figure asked, so it stands, and so does a line that names no
/// unit ("how long"), which is the narrowing's business.
pub fn the_part_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_question = a[1].clone();
    let mut v_about = a[2].clone();
    let mut v_part = V::Undef;
    let mut v_unit = V::Undef;
    v_part = self::narrow(&[v_reply.clone(), v_question.clone(), v_about.clone()])?;
    v_unit = self::asked_unit(&[v_question.clone()])?;
    if (rt::is_none(&v_unit) || rt::truthy(&self::_gives_a_figure_in(&[v_part.clone(), v_unit.clone()])?) || !rt::truthy(&self::_states_a_length(&[v_part.clone()])?)) {
        return Ok(v_part.clone());
    }
    return Ok({ let o56 = self::_the_sentence_in_the_unit(&[v_reply.clone(), v_unit.clone()])?; if rt::truthy(&o56) { o56 } else { v_part.clone() } });
}
static SIG_the_part_asked: rt::Sig = rt::Sig { name: "the_part_asked", params: &["reply", "question", "about"], positional: 3, vararg: false, kwarg: false };

/// Whether `part` is a figure that left the period making it a rate behind.
///
/// "and how much does one cost" after a dog's "budget about £1,500 to £2,000 a year" was
/// handed "£1,500 to £2,000.", the yearly cost of keeping a dog said as if it were the price
/// of one. A rate the line did not ask about is not the price it asked for; a line that asks
/// "a year" keeps it. Only a period written directly on the figure counts: "a service is £60
/// to £120 once a year" prices the service, not the year.
pub fn _a_rate_cut_from_its_figure(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_part = a[1].clone();
    let mut v_question = a[2].clone();
    let mut v_whole = V::Undef;
    let mut v_piece = V::Undef;
    let mut v_figure = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_periods = V::Undef;
    let mut v_hit = V::Undef;
    let mut v_found = V::Undef;
    v_whole = self::flat(&[v_reply.clone()])?;
    v_piece = self::flat(&[v_part.clone()])?;
    v_figure = rt::b(B::next, &[rt::method(&rt::index(&rt::g(n::G_SPANS), rt::k(K + 10 /* money */))?, "finditer", &[v_piece.clone()], &[])?, V::None], &[])?;
    if rt::is_none(&v_figure) {
        return Ok(V::Bool(false));
    }
    v_asked = rt::method(&rt::g(n::G_A_PERIOD_IN_A_LINE), "search", &[self::flat(&[v_question.clone()])?], &[])?;
    v_periods = V::list(vec![]);
    'l58: for x57 in rt::iter(&rt::method(&rt::index(&rt::g(n::G_SPANS), rt::k(K + 10 /* money */))?, "finditer", &[v_whole.clone()], &[])?)? {
        v_hit = x57;
        if !rt::eq(&rt::lower(&rt::method(&v_hit, "group", &[V::Int(0)], &[])?)?, &rt::lower(&rt::method(&v_figure, "group", &[V::Int(0)], &[])?)?) {
            continue 'l58;
        }
        v_found = rt::method(&rt::g(n::G_A_RATE_ON_A_FIGURE), "match", &[rt::slice(&v_whole, &rt::method(&v_hit, "end", &[], &[])?, &rt::add(&rt::method(&v_hit, "end", &[], &[])?, &V::Int(14))?, &V::None)?], &[])?;
        if !rt::truthy(&v_found) {
            return Ok(V::Bool(false));
        }
        let _ = rt::method(&v_periods, "append", &[rt::lower(&rt::method(&v_found, "group", &[V::Int(1)], &[])?)?], &[])?;
    }
    if !rt::truthy(&v_periods) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((!rt::truthy(&v_asked) || !rt::contains(&v_periods, &rt::lower(&rt::method(&v_asked, "group", &[V::Int(1)], &[])?)?)?)));
}
static SIG__a_rate_cut_from_its_figure: rt::Sig = rt::Sig { name: "_a_rate_cut_from_its_figure", params: &["reply", "part", "question"], positional: 3, vararg: false, kwarg: false };

/// The part of `reply` that answers `question`, or None when it cannot say safely.
///
/// None also means the part would be the whole reply: the caller must not repeat it.
/// about is what the last answer was about, for a question too short to say its own subject
/// ("when does it expire" after the passport): it decides whether the line is asking about a
/// document, and only a document's life is a validity question.
pub fn narrow(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_question = a[1].clone();
    let mut v_about = a[2].clone();
    let mut v_said = V::Undef;
    let mut v_part = V::Undef;
    v_said = self::flat(&[v_question.clone()])?;
    if (rt::truthy(&rt::method(&rt::g(n::G_A_VALIDITY_ASK), "search", &[v_said.clone()], &[])?) && (rt::truthy(&rt::method(&rt::g(n::G_PAPERWORK), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_PAPERWORK), "search", &[self::flat(&[v_about.clone()])?], &[])?))) {
        return Ok(V::None);
    }
    v_part = self::_narrow(&[v_reply.clone(), v_question.clone()])?;
    if rt::is_none(&v_part) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_JOINS), "match", &[self::flat(&[v_part.clone()])?], &[])?) {
        return Ok(V::None);
    }
    if (rt::eq_str(&self::kind_of(&[v_question.clone()])?, "money") && rt::truthy(&self::_a_rate_cut_from_its_figure(&[v_reply.clone(), v_part.clone(), v_question.clone()])?)) {
        return Ok(V::None);
    }
    return Ok(v_part.clone());
}
static SIG_narrow: rt::Sig = rt::Sig { name: "narrow", params: &["reply", "question", "about"], positional: 3, vararg: false, kwarg: false };

/// True when `part` is how long something the advice tells them to do goes on for.
///
/// "my knee hurts" then "how long will it last" was answered "Two days.", cut out of "ice it for
/// 20 minutes at a time with a cloth round it for the first two days": the two days are how long
/// to keep icing it, not how long the sore knee lasts, and "Two days." to somebody worried about
/// their knee is a promise nobody made. A line that names the doing keeps its figure ("how long
/// should i ice it"), and a length with no doing in front of it is the thing's own ("most coughs
/// after a cold last two to three weeks").
pub fn _a_length_of_a_doing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_part = a[1].clone();
    let mut v_question = a[2].clone();
    let mut v_said = V::Undef;
    let mut v_cut = V::Undef;
    let mut v_at = V::Undef;
    let mut v_doing = V::Undef;
    if !rt::truthy(&rt::method(&rt::g(n::G__STATE_LENGTH_ASKS), "search", &[self::flat(&[v_question.clone()])?], &[])?) {
        return Ok(V::Bool(false));
    }
    v_said = self::flat(&[v_sentence.clone()])?;
    v_cut = self::flat(&[v_part.clone()])?;
    v_at = if rt::truthy(&v_cut) { rt::method(&v_said, "find", &[v_cut.clone()], &[])? } else { V::Int(-1) };
    if rt::lt(&v_at, &V::Int(0))? {
        return Ok(V::Bool(false));
    }
    v_doing = rt::b(B::set, &[rt::method(&rt::g(n::G__A_DOING), "findall", &[v_said.clone()], &[])?], &[])?;
    if (!rt::truthy(&v_doing) || rt::meets(&v_doing, &rt::b(B::set, &[rt::method(&rt::g(n::G__A_DOING), "findall", &[self::flat(&[v_question.clone()])?], &[])?], &[])?)?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__A_DOING), "search", &[self::_a_clause_before(&[v_said.clone(), v_at.clone()])?], &[])?)));
}
static SIG__a_length_of_a_doing: rt::Sig = rt::Sig { name: "_a_length_of_a_doing", params: &["sentence", "part", "question"], positional: 3, vararg: false, kwarg: false };

/// True when the figure `part` is the cut-off a rule starts at, not a length of anything.
///
/// Only the words around the figure decide it. A figure with over/under/aged/around in front of
/// it, whose own clause has no verb of duration, is a condition on the person or thing it
/// describes ("a baby over six months", "children under five"), so cutting it out answers "how
/// long will this last" with an age nobody said was a length. The same words with a duration verb
/// in front of them ("most back pain lasts over two weeks") are the thing's own length and stand.
pub fn _a_cut_off_not_a_length(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_part = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_cut = V::Undef;
    let mut v_at = V::Undef;
    let mut v_before = V::Undef;
    let mut v_after = V::Undef;
    let mut v_clause = V::Undef;
    v_said = self::flat(&[v_sentence.clone()])?;
    v_cut = rt::method(&self::flat(&[v_part.clone()])?, "rstrip", &[rt::k(K + 17 /* .  */).clone()], &[])?;
    if !rt::truthy(&v_cut) {
        return Ok(V::Bool(false));
    }
    v_at = rt::method(&v_said, "find", &[v_cut.clone()], &[])?;
    if rt::lt(&v_at, &V::Int(0))? {
        return Ok(V::Bool(false));
    }
    v_before = rt::slice(&v_said, &V::None, &v_at, &V::None)?;
    v_after = rt::slice(&v_said, &rt::add(&v_at, &V::int(rt::len(&v_cut)?))?, &V::None, &V::None)?;
    if !(rt::truthy(&rt::method(&rt::g(n::G__A_CUT_OFF_BEFORE), "search", &[v_before.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_CUT_OFF_AFTER), "match", &[v_after.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G__IN_MONTHS_OR_YEARS), "search", &[v_cut.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_BARE_FIGURE), "fullmatch", &[v_cut.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_RANGE), "search", &[v_cut.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_clause = self::_a_clause_before(&[v_said.clone(), v_at.clone()])?;
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__A_DURATION_VERB), "search", &[v_clause.clone()], &[])?)));
}
static SIG__a_cut_off_not_a_length: rt::Sig = rt::Sig { name: "_a_cut_off_not_a_length", params: &["sentence", "part"], positional: 2, vararg: false, kwarg: false };

/// The clause `at` sits in: back to the nearest comma, colon or semicolon.
///
/// The nearest mark, whatever it is: taking the first kind of mark that turns up reads across a
/// semicolon into the clause before it, and "most coughs after a cold settle in two to three
/// weeks" then looked like an instruction to keep doing something, because the half-sentence
/// before it in the same sentence says "keep the room from getting dry".
pub fn _a_clause_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_at = a[1].clone();
    let mut v_start = V::Undef;
    let mut v_mark = V::Undef;
    let mut v_cut = V::Undef;
    v_start = V::Int(0);
    'l60: for x59 in rt::iter(rt::k(K + 18))? {
        v_mark = x59;
        v_cut = rt::method(&v_said, "rfind", &[v_mark.clone(), V::Int(0), v_at.clone()], &[])?;
        if rt::ge(&v_cut, &V::Int(0))? {
            v_start = rt::b(B::max, &[v_start.clone(), rt::add(&v_cut, &V::Int(1))?], &[])?;
        }
    }
    return Ok(rt::slice(&v_said, &v_start, &v_at, &V::None)?);
}
static SIG__a_clause_before: rt::Sig = rt::Sig { name: "_a_clause_before", params: &["said", "at"], positional: 2, vararg: false, kwarg: false };

/// The clause of `reply` that gives a time for something to keep doing, or "".
///
/// `_narrow` skips such a part, which leaves a length ask with nothing - and nothing is not an
/// improvement on the wrong figure. "my knee hurts" then "how long will it last" was answered
/// "Two days.", then left the card below it to guess at bones; what the card does hold is a real
/// instruction with a clock on it ("ice it for 20 minutes at a time with a cloth round it for the
/// first two days"), and a caller can say honestly that it holds no length of its own and give
/// that instruction instead.
///
/// Nothing is handed back when the answer states a length of the thing itself ("most coughs
/// after a cold last two to three weeks"), because then there is a length to answer with, and
/// nothing when the line names the doing ("how long should i ice it"), because that figure is
/// the answer.
pub fn the_doings_length(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_question = a[1].clone();
    let mut v_whole = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_clauses = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_part = V::Undef;
    let mut v_said = V::Undef;
    let mut v_clause = V::Undef;
    v_whole = self::flat(&[v_reply.clone()])?;
    if (!rt::truthy(&v_whole) || !rt::truthy(&rt::method(&rt::g(n::G__STATE_LENGTH_ASKS), "search", &[self::flat(&[v_question.clone()])?], &[])?)) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_kind = self::kind_of(&[v_question.clone()])?;
    if !rt::contains(rt::k(K + 19), &v_kind)? {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_clauses = V::list(vec![]);
    'l63: for x61 in rt::iter(&rt::method(&rt::g(n::G_SENTENCE), "split", &[rt::str(&{ let o62 = v_reply.clone(); if rt::truthy(&o62) { o62 } else { rt::k(K + 3 /*  */).clone() } })], &[])?)? {
        v_sentence = x61;
        if (!rt::truthy(&rt::strip(&v_sentence)?) || !rt::truthy(&rt::method(&rt::index(&rt::g(n::G_SIGNALS), &v_kind)?, "search", &[v_sentence.clone()], &[])?)) {
            continue 'l63;
        }
        v_part = self::_part(&[v_sentence.clone(), v_kind.clone(), v_question.clone()])?;
        if (!rt::truthy(&v_part) || rt::is(&v_part, &rt::g(n::G_NO_LENGTH))) {
            continue 'l63;
        }
        if !rt::truthy(&self::_a_length_of_a_doing(&[v_sentence.clone(), v_part.clone(), v_question.clone()])?) {
            return Ok(rt::k(K + 3 /*  */).clone());
        }
        v_said = self::flat(&[v_sentence.clone()])?;
        v_clause = self::_the_clause_around(&[v_said.clone(), rt::method(&v_said, "find", &[self::flat(&[v_part.clone()])?], &[])?])?;
        if (rt::truthy(&v_clause) && !rt::eq(&self::flat(&[v_clause.clone()])?, &v_whole)) {
            let _ = rt::method(&v_clauses, "append", &[v_clause.clone()], &[])?;
        }
    }
    return Ok(if rt::truthy(&v_clauses) { rt::index(&v_clauses, &V::Int(0))? } else { rt::k(K + 3 /*  */).clone() });
}
static SIG_the_doings_length: rt::Sig = rt::Sig { name: "the_doings_length", params: &["reply", "question"], positional: 2, vararg: false, kwarg: false };

/// The clause `at` sits in, back to the mark before it and up to the mark after it.
pub fn _the_clause_around(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_at = a[1].clone();
    let mut v_start = V::Undef;
    let mut v_mark = V::Undef;
    let mut v_cut = V::Undef;
    let mut v_end = V::Undef;
    if rt::lt(&v_at, &V::Int(0))? {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_start = V::Int(0);
    'l65: for x64 in rt::iter(rt::k(K + 18))? {
        v_mark = x64;
        v_cut = rt::method(&v_said, "rfind", &[v_mark.clone(), V::Int(0), v_at.clone()], &[])?;
        if rt::ge(&v_cut, &V::Int(0))? {
            v_start = rt::b(B::max, &[v_start.clone(), rt::add(&v_cut, &V::Int(1))?], &[])?;
        }
    }
    v_end = V::int(rt::len(&v_said)?);
    'l67: for x66 in rt::iter(rt::k(K + 18))? {
        v_mark = x66;
        v_cut = rt::method(&v_said, "find", &[v_mark.clone(), v_at.clone()], &[])?;
        if rt::ge(&v_cut, &V::Int(0))? {
            v_end = rt::b(B::min, &[v_end.clone(), v_cut.clone()], &[])?;
        }
    }
    return Ok(rt::method(&rt::slice(&v_said, &v_start, &v_end, &V::None)?, "strip", &[rt::k(K + 20 /*  . */).clone()], &[])?);
}
static SIG__the_clause_around: rt::Sig = rt::Sig { name: "_the_clause_around", params: &["said", "at"], positional: 2, vararg: false, kwarg: false };

/// Whether this part gives the figure of a place other than the one the line asks about.
///
/// "8 minutes in the microwave first cuts the oven time to 25" holds the microwave's figure, and
/// asked "how long in the oven" the part cut out of that sentence was "8 minutes": the words just
/// after a figure say whose figure it is, and the oven's own time is in the sentence around it
/// ("bake at 200C for about an hour"). A figure followed by the place asked for ("45 minutes in
/// the oven") is that place's own, and so is a figure no place follows.
pub fn _at_another_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_part = a[1].clone();
    let mut v_question = a[2].clone();
    let mut v_asked = V::Undef;
    let mut v_said = V::Undef;
    let mut v_cut = V::Undef;
    let mut v_at = V::Undef;
    let mut v_found = V::Undef;
    v_asked = V::set({ let mut t68 = rt::Set::default();
    for x69 in rt::iter(&rt::method(&rt::g(n::G_PLACE), "findall", &[self::flat(&[v_question.clone()])?], &[])?)? {
    let v_word = x69;
    let y68 = rt::lower(&v_word)?;
    rt::set_put(&mut t68, y68)?;
    }
t68 });
    if !rt::truthy(&v_asked) {
        return Ok(V::Bool(false));
    }
    v_said = self::flat(&[v_sentence.clone()])?;
    v_cut = self::flat(&[v_part.clone()])?;
    v_at = if rt::truthy(&v_cut) { rt::method(&v_said, "find", &[v_cut.clone()], &[])? } else { V::Int(-1) };
    if rt::lt(&v_at, &V::Int(0))? {
        return Ok(V::Bool(false));
    }
    v_found = rt::method(&rt::g(n::G_PLACE), "search", &[rt::slice(&v_said, &rt::add(&v_at, &V::int(rt::len(&v_cut)?))?, &V::None, &V::None)?], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::contains(&v_asked, &rt::lower(&rt::method(&v_found, "group", &[V::Int(0)], &[])?)?)?));
}
static SIG__at_another_place: rt::Sig = rt::Sig { name: "_at_another_place", params: &["sentence", "part", "question"], positional: 3, vararg: false, kwarg: false };

/// Whether the sentence's own figure for this ask is written at another place.
pub fn _gives_another_places_figure(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_kind = a[1].clone();
    let mut v_question = a[2].clone();
    let mut v_part = V::Undef;
    if !rt::contains(&rt::g(n::G_SPANS), &v_kind)? {
        return Ok(V::Bool(false));
    }
    v_part = self::_part(&[v_sentence.clone(), v_kind.clone(), v_question.clone()])?;
    if (!rt::truthy(&v_part) || rt::is(&v_part, &rt::g(n::G_NO_LENGTH))) {
        return Ok(V::Bool(false));
    }
    return Ok(self::_at_another_place(&[v_sentence.clone(), v_part.clone(), v_question.clone()])?);
}
static SIG__gives_another_places_figure: rt::Sig = rt::Sig { name: "_gives_another_places_figure", params: &["sentence", "kind", "question"], positional: 3, vararg: false, kwarg: false };

pub fn _narrow(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_question = a[1].clone();
    let mut v_kind = V::Undef;
    let mut v_part = V::Undef;
    let mut v_whole = V::Undef;
    let mut v_sentences = V::Undef;
    let mut v_when_ask = V::Undef;
    let mut v_dated = V::Undef;
    let mut v_wanted = V::Undef;
    let mut v_naming = V::Undef;
    let mut v_only = V::Undef;
    let mut v_named = V::Undef;
    let mut v_openings = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_found = V::Undef;
    let mut v_piece = V::Undef;
    let mut v_often = V::Undef;
    let mut v_guess = V::Undef;
    let mut v_one = V::Undef;
    let mut v_said = V::Undef;
    let mut v_holder = V::Undef;
    let mut v_longer = V::Undef;
    let mut v_wait = V::Undef;
    let mut v_skipped_a_cut_off = V::Undef;
    let mut v_both = V::Undef;
    if (!rt::isa(&v_reply, &[B::str]) || !rt::truthy(&rt::strip(&v_reply)?)) {
        return Ok(V::None);
    }
    v_kind = self::kind_of(&[v_question.clone()])?;
    if rt::eq_str(&v_kind, "remedy") {
        v_part = self::_the_remedy_in(&[v_reply.clone()])?;
        return Ok(if (rt::truthy(&v_part) && !rt::eq(&self::flat(&[v_part.clone()])?, &self::flat(&[v_reply.clone()])?)) { v_part.clone() } else { V::None });
    }
    if (!rt::is_none(&v_kind) && !rt::contains(&rt::g(n::G_SPANS), &v_kind)?) {
        return Ok(V::None);
    }
    v_whole = self::flat(&[v_reply.clone()])?;
    if rt::truthy(&rt::method(&rt::g(n::G_URGENT), "search", &[v_whole.clone()], &[])?) {
        return Ok(V::None);
    }
    v_sentences = V::list({ let mut l70: Vec<V> = Vec::new();
    for x71 in rt::iter(&rt::method(&rt::g(n::G_SENTENCE), "split", &[rt::strip(&v_reply)?], &[])?)? {
    let v_s = x71;
    if !rt::truthy(&rt::strip(&v_s)?) { continue; }
    l70.push(rt::strip(&v_s)?);
    }
l70 });
    v_when_ask = V::Bool(false);
    if rt::eq_str(&v_kind, "date") {
        v_dated = self::_dated(&[v_sentences.clone(), v_question.clone(), v_whole.clone()])?;
        if rt::truthy(&v_dated) {
            return Ok(v_dated.clone());
        }
        if rt::truthy(&rt::method(&rt::g(n::G_ASKS_THE_DATE_ITSELF), "search", &[self::flat(&[v_question.clone()])?], &[])?) {
            return Ok(V::None);
        }
        v_when_ask = V::Bool(true);
        v_kind = if rt::truthy(&rt::method(&rt::index(&rt::g(n::G_SIGNALS), rt::k(K + 21 /* time */))?, "search", &[v_reply.clone()], &[])?) { rt::k(K + 21 /* time */).clone() } else { V::None };
        if rt::is_none(&v_kind) {
            return Ok(self::_the_answer_said_again(&[v_sentences.clone(), v_whole.clone()])?);
        }
    }
    v_wanted = V::set({ let mut t72 = rt::Set::default();
    for x73 in rt::iter(&self::words_of(&[v_question.clone()])?)? {
    let v_word = x73;
    if !!rt::contains(&rt::g(n::G_POINTS_BACK), &v_word)? { continue; }
    let y72 = v_word.clone();
    rt::set_put(&mut t72, y72)?;
    }
t72 });
    if rt::truthy(&v_wanted) {
        v_naming = V::list({ let mut l74: Vec<V> = Vec::new();
        for x75 in rt::iter(&v_sentences)? {
        let v_one = x75;
        if !rt::meets(&v_wanted, &rt::b(B::set, &[self::words_of(&[v_one.clone()])?], &[])?)? { continue; }
        l74.push(v_one.clone());
        }
l74 });
        if rt::truthy(&v_naming) {
            v_sentences = { let o76 = V::list({ let mut l77: Vec<V> = Vec::new();
            for x78 in rt::iter(&v_naming)? {
            let v_one = x78;
            if !!rt::truthy(&self::_gives_another_places_figure(&[v_one.clone(), v_kind.clone(), v_question.clone()])?) { continue; }
            l77.push(v_one.clone());
            }
l77 }); if rt::truthy(&o76) { o76 } else { v_sentences.clone() } };
        }
    }
    if rt::eq_str(&v_kind, "cause") {
        v_only = V::set({ let mut t79 = rt::Set::default();
        for x80 in rt::iter(&v_wanted)? {
        let v_word = x80;
        if !rt::eq(&rt::b(B::sum, &[rt::generator({ let mut l81: Vec<V> = Vec::new();
        for x82 in rt::iter(&v_sentences)? {
        let v_one = x82;
        l81.push(V::Bool(rt::contains(&rt::b(B::set, &[self::words_of(&[v_one.clone()])?], &[])?, &v_word)?));
        }
l81 })], &[])?, &V::Int(1)) { continue; }
        let y79 = v_word.clone();
        rt::set_put(&mut t79, y79)?;
        }
t79 });
        if rt::truthy(&v_only) {
            v_named = V::list({ let mut l83: Vec<V> = Vec::new();
            for x84 in rt::iter(&v_sentences)? {
            let v_one = x84;
            if !rt::meets(&v_only, &rt::b(B::set, &[self::words_of(&[v_one.clone()])?], &[])?)? { continue; }
            l83.push(v_one.clone());
            }
l83 });
            if rt::truthy(&v_named) {
                v_sentences = v_named.clone();
            }
        }
        v_openings = if rt::eq_str(&rt::method(&self::flat(&[v_question.clone()])?, "strip", &[rt::k(K + 24 /*  ?!. */).clone()], &[])?, "why") { rt::slice(&v_sentences, &V::None, &V::Int(1), &V::None)? } else { v_sentences.clone() };
        'l86: for x85 in rt::iter(&v_openings)? {
            v_sentence = x85;
            if rt::truthy(&rt::method(&rt::g(n::G_CAUSE), "search", &[v_sentence.clone()], &[])?) {
                return Ok(if !rt::eq(&self::flat(&[v_sentence.clone()])?, &v_whole) { self::tidy(&[v_sentence.clone()])? } else { V::None });
            }
        }
        return Ok(V::None);
    }
    if (rt::eq_str(&v_kind, "time") && rt::truthy(&rt::method(&rt::g(n::G_PLACE), "search", &[v_question.clone()], &[])?)) {
        v_sentences = V::list({ let mut l87: Vec<V> = Vec::new();
        for x88 in rt::iter(&v_sentences)? {
        let v_one = x88;
        if !(rt::truthy(&rt::method(&rt::g(n::G_PLACE), "search", &[v_one.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_COOKS), "search", &[v_one.clone()], &[])?)) { continue; }
        l87.push(v_one.clone());
        }
l87 });
    }
    if (rt::eq_str(&v_kind, "time") && rt::truthy(&rt::method(&rt::g(n::G_BEFORE), "search", &[v_question.clone()], &[])?)) {
        'l92: for x89 in rt::iter(&V::list({ let mut l90: Vec<V> = Vec::new();
        for x91 in rt::iter(&v_sentences)? {
        let v_one = x91;
        if !rt::truthy(&rt::method(&rt::g(n::G_RESULT), "search", &[v_one.clone()], &[])?) { continue; }
        l90.push(v_one.clone());
        }
l90 }))? {
            v_sentence = x89;
            v_found = V::list({ let mut l93: Vec<V> = Vec::new();
            for x94 in rt::iter(&rt::method(&rt::g(n::G_RESULT), "finditer", &[v_sentence.clone()], &[])?)? {
            let v_match = x94;
            l93.push(self::_figure(&[v_match.clone(), v_sentence.clone()])?);
            }
l93 });
            v_part = if rt::truthy(&v_found) { self::tidy(&[rt::index(&v_found, &V::Int(-1))?])? } else { V::None };
            if (rt::truthy(&v_part) && !rt::eq(&self::flat(&[v_part.clone()])?, &v_whole)) {
                return Ok(v_part.clone());
            }
        }
    }
    v_piece = self::_named_clause(&[v_reply.clone(), v_question.clone()])?;
    if rt::truthy(&v_piece) {
        v_piece = self::_with_unit(&[v_piece.clone(), v_reply.clone()])?;
        if (!rt::is_none(&v_kind) && rt::contains(&rt::g(n::G_SPANS), &v_kind)? && rt::truthy(&rt::method(&rt::index(&rt::g(n::G_SIGNALS), &v_kind)?, "search", &[v_piece.clone()], &[])?)) {
            v_part = self::_part(&[v_piece.clone(), v_kind.clone(), v_question.clone()])?;
            if rt::is(&v_part, &rt::g(n::G_NO_LENGTH)) {
                v_part = V::None;
            }
            if (rt::truthy(&v_part) && rt::truthy(&self::_at_another_place(&[v_piece.clone(), v_part.clone(), v_question.clone()])?)) {
                v_part = V::None;
            }
            if rt::truthy(&v_part) {
                v_part = self::tidy(&[v_part.clone()])?;
                if (rt::truthy(&v_part) && !rt::eq(&self::flat(&[v_part.clone()])?, &v_whole)) {
                    return Ok(v_part.clone());
                }
            }
        }
    }
    if rt::is_none(&v_kind) {
        v_often = self::_how_often(&[v_sentences.clone(), v_question.clone(), v_whole.clone()])?;
        if rt::truthy(&v_often) {
            return Ok(v_often.clone());
        }
        v_found = self::_not_a_figure(&[v_sentences.clone(), v_question.clone(), v_whole.clone(), v_reply.clone()])?;
        if rt::truthy(&v_found) {
            return Ok(v_found.clone());
        }
        v_named = self::_the_part_they_named(&[v_sentences.clone(), v_question.clone(), v_whole.clone()])?;
        if rt::truthy(&v_named) {
            return Ok(v_named.clone());
        }
        'l96: for x95 in rt::iter(rt::k(K + 25))? {
            v_guess = x95;
            v_one = self::_the_item_they_named(&[{ let o97 = v_piece.clone(); if rt::truthy(&o97) { o97 } else { v_reply.clone() } }, v_guess.clone(), v_question.clone()])?;
            if rt::truthy(&v_one) {
                v_part = self::tidy(&[v_one.clone()])?;
                if (rt::truthy(&v_part) && !rt::eq(&self::flat(&[v_part.clone()])?, &v_whole)) {
                    return Ok(v_part.clone());
                }
            }
        }
        if (rt::truthy(&v_piece) && (rt::truthy(&rt::method(&rt::g(n::G_FOLLOW_UP), "search", &[self::flat(&[v_question.clone()])?], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_YES_NO), "search", &[self::flat(&[v_question.clone()])?], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_ASKS_ABOUT_IT), "search", &[self::flat(&[v_question.clone()])?], &[])?))) {
            v_said = self::tidy(&[v_piece.clone()])?;
            if (!rt::truthy(&self::_informative(&[v_piece.clone()])?) || rt::truthy(&self::_cuts_a_list(&[v_piece.clone(), v_reply.clone()])?)) {
                v_holder = V::list({ let mut l98: Vec<V> = Vec::new();
                for x99 in rt::iter(&v_sentences)? {
                let v_one = x99;
                if !rt::contains(&self::flat(&[v_one.clone()])?, &self::flat(&[v_piece.clone()])?)? { continue; }
                l98.push(v_one.clone());
                }
l98 });
                v_longer = if rt::truthy(&v_holder) { self::tidy(&[rt::index(&v_holder, &V::Int(0))?])? } else { V::None };
                if (rt::truthy(&v_longer) && rt::gt(&V::int(rt::len(&rt::split(&v_longer)?)?), &V::int(rt::len(&rt::split(&v_said)?)?))? && !rt::eq(&self::flat(&[v_longer.clone()])?, &v_whole)) {
                    return Ok(v_longer.clone());
                }
            }
            if (rt::truthy(&v_said) && !rt::eq(&self::flat(&[v_said.clone()])?, &v_whole)) {
                return Ok(v_said.clone());
            }
        }
        return Ok(V::None);
    }
    v_wait = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_WAIT), "search", &[v_question.clone()], &[])?));
    v_skipped_a_cut_off = V::Bool(false);
    'l101: for x100 in rt::iter(&v_sentences)? {
        v_sentence = x100;
        if !rt::truthy(&rt::method(&rt::index(&rt::g(n::G_SIGNALS), &v_kind)?, "search", &[v_sentence.clone()], &[])?) {
            continue 'l101;
        }
        v_both = self::_a_figure_each(&[v_sentence.clone(), v_kind.clone()])?;
        if rt::truthy(&v_both) {
            v_one = self::_the_half_they_named(&[v_both.clone(), v_question.clone()])?;
            if rt::truthy(&v_one) {
                v_part = self::tidy(&[v_one.clone()])?;
                if (rt::truthy(&v_part) && !rt::eq(&self::flat(&[v_part.clone()])?, &v_whole)) {
                    return Ok(v_part.clone());
                }
            }
        }
        if (rt::truthy(&v_wait) && rt::eq_str(&v_kind, "time") && !rt::truthy(&rt::method(&rt::g(n::G_WAIT), "search", &[v_sentence.clone()], &[])?)) {
            continue 'l101;
        }
        v_part = self::_part(&[v_sentence.clone(), v_kind.clone(), v_question.clone()])?;
        if rt::is(&v_part, &rt::g(n::G_NO_LENGTH)) {
            continue 'l101;
        }
        if (rt::truthy(&v_part) && rt::truthy(&self::_at_another_place(&[v_sentence.clone(), v_part.clone(), v_question.clone()])?)) {
            continue 'l101;
        }
        if (rt::truthy(&v_part) && !rt::is(&v_part, &rt::g(n::G_NO_LENGTH)) && rt::truthy(&self::_a_length_of_a_doing(&[v_sentence.clone(), v_part.clone(), v_question.clone()])?)) {
            continue 'l101;
        }
        if (rt::truthy(&v_part) && !rt::is(&v_part, &rt::g(n::G_NO_LENGTH)) && rt::truthy(&self::_a_cut_off_not_a_length(&[v_sentence.clone(), v_part.clone()])?)) {
            v_skipped_a_cut_off = V::Bool(true);
            continue 'l101;
        }
        if rt::truthy(&v_part) {
            v_part = self::tidy(&[self::_as_a_length(&[v_part.clone()])?])?;
            if (rt::truthy(&v_part) && !rt::eq(&self::flat(&[v_part.clone()])?, &v_whole)) {
                v_holder = self::_the_sentence_a_figure_hangs_on(&[v_part.clone(), v_sentence.clone(), v_whole.clone(), v_when_ask.clone()])?;
                if rt::truthy(&v_holder) {
                    return Ok(v_holder.clone());
                }
                return Ok(v_part.clone());
            }
        }
        if rt::truthy(&v_when_ask) {
            return Ok(self::_the_answer_said_again(&[v_sentences.clone(), v_whole.clone()])?);
        }
        if rt::truthy(&v_skipped_a_cut_off) {
            continue 'l101;
        }
        return Ok(V::None);
    }
    if (rt::eq_str(&v_kind, "time") && (rt::truthy(&rt::method(&rt::g(n::G_LENGTH_OF_THE_JOB), "search", &[self::flat(&[v_question.clone()])?], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__STATE_LENGTH_ASKS), "search", &[self::flat(&[v_question.clone()])?], &[])?))) {
        v_said = self::_the_time_it_does_keep(&[v_sentences.clone(), v_whole.clone()])?;
        if rt::truthy(&v_said) {
            return Ok(v_said.clone());
        }
    }
    return Ok(V::None);
}
static SIG__narrow: rt::Sig = rt::Sig { name: "_narrow", params: &["reply", "question"], positional: 2, vararg: false, kwarg: false };

/// The figure as a start age ("around six months"), or None if it is not read as one.
pub fn _the_start_age(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_figure = a[1].clone();
    let mut v_at = a[2].clone();
    let mut v_flat_sentence = V::Undef;
    let mut v_before = V::Undef;
    let mut v_lead = V::Undef;
    v_flat_sentence = if rt::truthy(&rt::b(B::hasattr, &[v_sentence.clone(), rt::k(K + 26 /* split */).clone()], &[])?) { self::flat(&[v_sentence.clone()])? } else { rt::str(&v_sentence) };
    let r102: Result<(), rt::Exc> = 't102: {
        v_before = rt::tr!('t102, rt::slice(&v_flat_sentence, &rt::tr!('t102, rt::b(B::max, &[V::Int(0), rt::tr!('t102, rt::sub(&v_at, &V::Int(24)))], &[])), &v_at, &V::None));
        Ok(())
    };
    if let Err(e102) = r102 {
        {
            return Ok(V::None);
        }
    }
    v_lead = rt::method(&rt::g(n::G_A_START_LEAD), "search", &[v_before.clone()], &[])?;
    if rt::truthy(&v_lead) {
        return Ok(rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::add(&rt::add(&rt::strip(&rt::method(&v_lead, "group", &[V::Int(0)], &[])?)?, rt::k(K + 1 /*   */))?, &v_figure)?)?], &[])?);
    }
    return Ok(rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&v_figure)?], &[])?);
}
static SIG__the_start_age: rt::Sig = rt::Sig { name: "_the_start_age", params: &["sentence", "figure", "at"], positional: 3, vararg: false, kwarg: false };

/// The sentence of the answer that talks about time, said as the help it is.
pub fn _the_time_it_does_keep(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentences = a[0].clone();
    let mut v_whole = a[1].clone();
    let mut v_start_age = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_timed = V::Undef;
    let mut v_last_end = V::Undef;
    let mut v_match = V::Undef;
    let mut v_one = V::Undef;
    let mut v_clause = V::Undef;
    v_start_age = V::None;
    'l104: for x103 in rt::iter(&v_sentences)? {
        v_sentence = x103;
        if !rt::truthy(&rt::method(&rt::index(&rt::g(n::G_SIGNALS), rt::k(K + 21 /* time */))?, "search", &[v_sentence.clone()], &[])?) {
            continue 'l104;
        }
        let p105_0 = V::list(vec![]);
        let p105_1 = V::Int(-1);
        v_timed = p105_0;
        v_last_end = p105_1;
        'l107: for x106 in rt::iter(&rt::method(&rt::index(&rt::g(n::G_SIGNALS), rt::k(K + 21 /* time */))?, "finditer", &[v_sentence.clone()], &[])?)? {
            v_match = x106;
            if rt::lt(&rt::method(&v_match, "start", &[], &[])?, &v_last_end)? {
                continue 'l107;
            }
            v_last_end = rt::method(&v_match, "end", &[], &[])?;
            if rt::truthy(&rt::method(&rt::g(n::G_IN_A_RELATIVE), "search", &[rt::slice(&v_sentence, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?], &[])?) {
                continue 'l107;
            }
            if (rt::truthy(&rt::method(&rt::g(n::G_FREQUENCY_AFTER), "match", &[rt::method(&v_match, "group", &[V::Int(0)], &[])?], &[])?) && !rt::truthy(&self::_a_period_of_extent(&[v_sentence.clone(), rt::method(&v_match, "start", &[], &[])?])?)) {
                continue 'l107;
            }
            if rt::truthy(&rt::method(&rt::g(n::G_FREQUENCY_AFTER), "match", &[rt::slice(&v_sentence, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?], &[])?) {
                continue 'l107;
            }
            let _ = rt::method(&v_timed, "append", &[v_match.clone()], &[])?;
        }
        if !rt::truthy(&v_timed) {
            continue 'l104;
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_LENGTH_OF_THE_JOB), "search", &[v_sentence.clone()], &[])?) || rt::truthy(&rt::b(B::re_search, &[rt::k(K + 27 /* \\bdepends\\b */).clone(), v_sentence.clone(), V::Int(2)], &[])?)) {
            continue 'l104;
        }
        if (rt::is_none(&v_start_age) && { let mut r108 = true;
        'g108: for x109 in rt::iter(&v_timed)? {
        let v_match = x109;
        if !rt::truthy(&self::_a_cut_off_not_a_length(&[v_sentence.clone(), rt::method(&v_match, "group", &[V::Int(0)], &[])?])?) { r108 = false; break 'g108; }
        }
r108 }) {
            v_one = rt::index(&v_timed, &V::Int(0))?;
            v_start_age = self::_the_start_age(&[self::flat(&[v_sentence.clone()])?, rt::method(&v_one, "group", &[V::Int(0)], &[])?, rt::method(&v_one, "start", &[], &[])?])?;
        }
        v_clause = V::None;
        'l111: for x110 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 28 /* \\s*(?:;|,\\s*(?:and|but|so)\\b) */).clone(), rt::strip(&v_sentence)?], &[])?)? {
            v_one = x110;
            v_one = rt::method(&v_one, "strip", &[rt::k(K + 29 /*  ., */).clone()], &[])?;
            if (rt::truthy(&self::_only_a_cut_off(&[v_one.clone()])?) || !rt::truthy(&self::_says_a_time(&[v_one.clone()])?)) {
                continue 'l111;
            }
            v_clause = v_one.clone();
            break 'l111;
        }
        if rt::is_none(&v_clause) {
            continue 'l104;
        }
        if (rt::lt(&V::int(rt::len(&rt::split(&v_clause)?)?), &V::Int(3))? || rt::gt(&V::int(rt::len(&rt::split(&v_clause)?)?), &V::Int(24))?) {
            continue 'l104;
        }
        if rt::eq(&self::flat(&[v_clause.clone()])?, &v_whole) {
            continue 'l104;
        }
        return Ok(rt::add(&rt::add(&rt::add(&rt::g(n::G_NO_SET_TIME), &rt::lower(&rt::index(&v_clause, &V::Int(0))?)?)?, &rt::slice(&v_clause, &V::Int(1), &V::None, &V::None)?)?, rt::k(K + 30 /* . */))?);
    }
    if rt::truthy(&v_start_age) {
        return Ok(rt::method(&rt::index(&rt::g(n::G_A_STAGE), &V::Int(0))?, "format", &[], &[("when", v_start_age.clone())])?);
    }
    return Ok(V::None);
}
static SIG__the_time_it_does_keep: rt::Sig = rt::Sig { name: "_the_time_it_does_keep", params: &["sentences", "whole"], positional: 2, vararg: false, kwarg: false };

/// Whether the time ending at `at` is introduced by a word of extent ("for a month").
pub fn _a_period_of_extent(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_at = a[1].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__A_PERIOD_OF_EXTENT), "search", &[rt::slice(&self::flat(&[v_sentence.clone()])?, &V::None, &v_at, &V::None)?], &[])?)));
}
static SIG__a_period_of_extent: rt::Sig = rt::Sig { name: "_a_period_of_extent", params: &["sentence", "at"], positional: 2, vararg: false, kwarg: false };

/// Whether this clause says anything about time at all.
///
/// The fallback hands the person the half of the sentence about the time, so a half that only
/// lists signs ("three signs, all at once") is not it - that answered "how long will that go on
/// for" with a list of what to look for.
pub fn _says_a_time(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::index(&rt::g(n::G_SIGNALS), rt::k(K + 21 /* time */))?, "search", &[v_clause.clone()], &[])?) || rt::truthy(&rt::b(B::re_search, &[rt::k(K + 31).clone(), v_clause.clone(), V::Int(2)], &[])?))));
}
static SIG__says_a_time: rt::Sig = rt::Sig { name: "_says_a_time", params: &["clause"], positional: 1, vararg: false, kwarg: false };

/// Whether every figure in this clause is the age a rule starts at, and none is a length.
///
/// "For a baby over six months" is a clause about when the advice begins; "feedings at night are
/// normal for much longer" is a clause about the time. Only the second answers "how long will
/// this last", so the first is passed over rather than said as if it gave the length.
pub fn _only_a_cut_off(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    let mut v_figures = V::Undef;
    v_figures = V::list({ let mut l112: Vec<V> = Vec::new();
    for x113 in rt::iter(&rt::method(&rt::index(&rt::g(n::G_SIGNALS), rt::k(K + 21 /* time */))?, "finditer", &[v_clause.clone()], &[])?)? {
    let v_match = x113;
    l112.push(rt::method(&v_match, "group", &[V::Int(0)], &[])?);
    }
l112 });
    if !rt::truthy(&v_figures) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r114 = true;
    'g114: for x115 in rt::iter(&v_figures)? {
    let v_figure = x115;
    if !rt::truthy(&self::_a_cut_off_not_a_length(&[v_clause.clone(), v_figure.clone()])?) { r114 = false; break 'g114; }
    }
r114 }));
}
static SIG__only_a_cut_off: rt::Sig = rt::Sig { name: "_only_a_cut_off", params: &["clause"], positional: 1, vararg: false, kwarg: false };

/// The sentence an answer opens with, when the answer has more to it than that.
///
/// Only for a when ask the answer says no when about: the hedge that would take the turn instead
/// reads as the bot forgetting what it just said.
pub fn _the_answer_said_again(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentences = a[0].clone();
    let mut v_whole = a[1].clone();
    let mut v_opening = V::Undef;
    if rt::lt(&V::int(rt::len(&v_sentences)?), &V::Int(2))? {
        return Ok(V::None);
    }
    v_opening = self::tidy(&[rt::index(&v_sentences, &V::Int(0))?])?;
    if (!rt::truthy(&v_opening) || rt::eq(&self::flat(&[v_opening.clone()])?, &v_whole) || rt::gt(&V::int(rt::len(&rt::split(&v_opening)?)?), &V::Int(30))?) {
        return Ok(V::None);
    }
    return Ok(v_opening.clone());
}
static SIG__the_answer_said_again: rt::Sig = rt::Sig { name: "_the_answer_said_again", params: &["sentences", "whole"], positional: 2, vararg: false, kwarg: false };

pub fn _the_sentence_a_figure_hangs_on(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_part = a[0].clone();
    let mut v_sentence = a[1].clone();
    let mut v_whole = a[2].clone();
    let mut v_when_ask = a[3].clone();
    let mut v_holder = V::Undef;
    if !rt::truthy(&v_when_ask) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_WHEN_WORD), "search", &[v_part.clone()], &[])?) || rt::gt(&V::int(rt::len(&rt::split(&v_part)?)?), &V::Int(4))?) {
        return Ok(V::None);
    }
    v_holder = self::tidy(&[v_sentence.clone()])?;
    if (!rt::truthy(&v_holder) || rt::eq(&self::flat(&[v_holder.clone()])?, &v_whole) || rt::gt(&V::int(rt::len(&rt::split(&v_holder)?)?), &V::Int(25))?) {
        return Ok(V::None);
    }
    if !rt::contains(&self::flat(&[v_holder.clone()])?, &rt::method(&self::flat(&[v_part.clone()])?, "strip", &[rt::k(K + 32 /*  .,;:!? */).clone()], &[])?)? {
        return Ok(V::None);
    }
    return Ok(v_holder.clone());
}
static SIG__the_sentence_a_figure_hangs_on: rt::Sig = rt::Sig { name: "_the_sentence_a_figure_hangs_on", params: &["part", "sentence", "whole", "when_ask"], positional: 4, vararg: false, kwarg: false };

/// The thing a unit word counts: "mins", "minute" and "minutes" are all a minute.
pub fn _unit_stem(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_bare = V::Undef;
    v_bare = rt::method(&rt::lower(&rt::method(&rt::str(&{ let o116 = v_word.clone(); if rt::truthy(&o116) { o116 } else { rt::k(K + 3 /*  */).clone() } }), "strip", &[rt::k(K + 33 /* .,;:!? */).clone()], &[])?)?, "rstrip", &[rt::k(K + 16 /* s */).clone()], &[])?;
    return Ok(rt::method(&rt::g(n::G__UNITS), "get", &[v_bare.clone(), v_bare.clone()], &[])?);
}
static SIG__unit_stem: rt::Sig = rt::Sig { name: "_unit_stem", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// Whether two words are the same word or one is the other with an ending on it.
pub fn _same_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_one = a[0].clone();
    let mut v_other = a[1].clone();
    let mut v_short = V::Undef;
    if rt::eq(&v_one, &v_other) {
        return Ok(V::Bool(true));
    }
    v_short = if rt::ge(&rt::b(B::min, &[V::int(rt::len(&v_one)?), V::int(rt::len(&v_other)?)], &[])?, &V::Int(4))? { V::Int(4) } else { V::Int(3) };
    return Ok(V::Bool(rt::eq(&rt::slice(&v_one, &V::None, &v_short, &V::None)?, &rt::slice(&v_other, &V::None, &v_short, &V::None)?)));
}
static SIG__same_word: rt::Sig = rt::Sig { name: "_same_word", params: &["one", "other"], positional: 2, vararg: false, kwarg: false };

pub fn _names_one_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_wanted = a[0].clone();
    let mut v_words = a[1].clone();
    return Ok(V::Bool({ let mut r117 = false;
    'g117: for x118 in rt::iter(&v_wanted)? {
    let v_word = x118;
    for x119 in rt::iter(&v_words)? {
    let v_said = x119;
    if rt::truthy(&self::_same_word(&[v_word.clone(), v_said.clone()])?) { r117 = true; break 'g117; }
    }
    }
r117 }));
}
static SIG__names_one_of: rt::Sig = rt::Sig { name: "_names_one_of", params: &["wanted", "words"], positional: 2, vararg: false, kwarg: false };

/// True when the only rate words in the piece are counts with no period beside them.
pub fn _only_a_count(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_piece = a[0].clone();
    let mut v_found = V::Undef;
    v_found = rt::b(B::list, &[rt::method(&rt::g(n::G_FREQUENCY), "finditer", &[v_piece.clone()], &[])?], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(({ let mut r120 = true;
    'g120: for x121 in rt::iter(&v_found)? {
    let v_match = x121;
    if !(rt::truthy(&rt::method(&rt::g(n::G_A_BARE_COUNT), "match", &[rt::method(&v_match, "group", &[V::Int(0)], &[])?], &[])?) || rt::contains(rt::k(K + 34), &rt::strip(&rt::lower(&rt::method(&v_match, "group", &[V::Int(0)], &[])?)?)?)?) { r120 = false; break 'g120; }
    }
r120 } && !rt::truthy(&rt::method(&rt::g(n::G_RATE_INTERVAL), "search", &[v_piece.clone()], &[])?))));
}
static SIG__only_a_count: rt::Sig = rt::Sig { name: "_only_a_count", params: &["piece"], positional: 1, vararg: false, kwarg: false };

/// The clause of the answer that says how often, when the line asks that.
///
/// "i started going to the gym" is answered with the movements and then "two or three sessions
/// a week", and "how often should i go" wants that clause. The clause has to be about the same
/// thing the line asks about: "how often should i mow it" after a lawn answer that only says
/// how often to water is left to the caller rather than answered with the watering.
pub fn _how_often(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentences = a[0].clone();
    let mut v_question = a[1].clone();
    let mut v_whole = a[2].clone();
    let mut v_wanted = V::Undef;
    let mut v_rates = V::Undef;
    let mut v_counted = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_about = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_said = V::Undef;
    let mut v_opening = V::Undef;
    let mut v_first_word = V::Undef;
    let mut v_the_doing = V::Undef;
    if !rt::truthy(&rt::method(&rt::g(n::G_ASKS_FREQUENCY), "search", &[self::flat(&[v_question.clone()])?], &[])?) {
        return Ok(V::None);
    }
    v_wanted = V::set({ let mut t122 = rt::Set::default();
    for x123 in rt::iter(&self::words_of(&[v_question.clone()])?)? {
    let v_word = x123;
    if !(!rt::contains(&rt::g(n::G_NAMING_IGNORE), &v_word)? && !rt::contains(&rt::g(n::G_FREQUENCY_IGNORE), &v_word)? && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))?) { continue; }
    let y122 = v_word.clone();
    rt::set_put(&mut t122, y122)?;
    }
t122 });
    v_rates = V::list(vec![]);
    v_counted = V::None;
    'l125: for x124 in rt::iter(&v_sentences)? {
        v_sentence = x124;
        v_about = { let o126 = V::Bool(rt::truthy(&v_wanted)); if !rt::truthy(&o126) { o126 } else { self::_names_one_of(&[v_wanted.clone(), self::words_of(&[v_sentence.clone()])?])? } };
        v_clause = self::_freq_clause(&[v_sentence.clone(), { let o127 = v_about.clone(); if rt::truthy(&o127) { o127 } else { V::Bool(!rt::truthy(&v_wanted)) } }, if rt::truthy(&v_about) { v_wanted.clone() } else { rt::b(B::frozenset, &[], &[])? }])?;
        if !rt::truthy(&v_clause) {
            continue 'l125;
        }
        if (rt::truthy(&v_wanted) && !rt::truthy(&v_about)) {
            continue 'l125;
        }
        v_said = self::tidy(&[v_clause.clone()])?;
        if (!rt::truthy(&v_said) || rt::eq(&self::flat(&[v_said.clone()])?, &v_whole)) {
            continue 'l125;
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_FREQUENCY), "search", &[self::flat(&[v_said.clone()])?], &[])?) && !rt::truthy(&self::_only_a_count(&[v_said.clone()])?)) {
            return Ok(v_said.clone());
        }
        if rt::truthy(&self::_only_a_count(&[v_said.clone()])?) {
            v_counted = { let o128 = v_counted.clone(); if rt::truthy(&o128) { o128 } else { v_said.clone() } };
            continue 'l125;
        }
        let _ = rt::method(&v_rates, "append", &[v_said.clone()], &[])?;
    }
    'l130: for x129 in rt::iter(&v_rates)? {
        v_said = x129;
        if rt::truthy(&self::_only_a_count(&[v_said.clone()])?) {
            v_counted = { let o131 = v_counted.clone(); if rt::truthy(&o131) { o131 } else { v_said.clone() } };
            continue 'l130;
        }
        if !(rt::truthy(&rt::method(&rt::g(n::G_FREQ_LIMIT), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_FREQ_PORTION), "search", &[v_said.clone()], &[])?)) {
            return Ok(v_said.clone());
        }
    }
    if rt::truthy(&v_counted) {
        return Ok(v_counted.clone());
    }
    if rt::truthy(&v_rates) {
        return Ok(rt::index(&v_rates, &V::Int(0))?);
    }
    'l133: for x132 in rt::iter(&v_sentences)? {
        v_sentence = x132;
        if (rt::truthy(&rt::method(&rt::g(n::G_TRIGGER), "search", &[v_sentence.clone()], &[])?) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 35 /* \\bagain\\b */).clone(), v_sentence.clone(), V::Int(2)], &[])?)) {
            v_said = self::tidy(&[v_sentence.clone()])?;
            if (rt::truthy(&v_said) && !rt::eq(&self::flat(&[v_said.clone()])?, &v_whole)) {
                return Ok(v_said.clone());
            }
        }
    }
    v_opening = if rt::truthy(&v_sentences) { rt::strip(&rt::index(&v_sentences, &V::Int(0))?)? } else { rt::k(K + 3 /*  */).clone() };
    v_first_word = if rt::truthy(&rt::split(&v_opening)?) { rt::lower(&rt::method(&rt::index(&rt::split(&v_opening)?, &V::Int(0))?, "strip", &[rt::k(K + 36 /* ,.;: */).clone()], &[])?)? } else { rt::k(K + 3 /*  */).clone() };
    v_the_doing = V::Bool((rt::truthy(&rt::method(&rt::g(n::G_A_HOW_OFTEN_THE_DOING), "search", &[self::flat(&[v_question.clone()])?], &[])?) && rt::truthy(&v_wanted) && rt::truthy(&v_first_word) && rt::truthy(&self::_names_one_of(&[v_wanted.clone(), V::list(vec![v_first_word.clone()])])?)));
    if ((rt::truthy(&rt::method(&rt::g(n::G_ONLY_THE_INTERVAL_ASK), "match", &[v_question.clone()], &[])?) || rt::truthy(&v_the_doing)) && !rt::truthy(&rt::method(&rt::g(n::G_RATE_INTERVAL), "search", &[v_whole.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_A_SET_OF_STEPS), "search", &[v_whole.clone()], &[])?)) {
        return Ok(rt::g(n::G_NO_INTERVAL_SAID));
    }
    return Ok(if rt::truthy(&v_rates) { rt::index(&v_rates, &V::Int(0))? } else { V::None });
}
static SIG__how_often: rt::Sig = rt::Sig { name: "_how_often", params: &["sentences", "question", "whole"], positional: 3, vararg: false, kwarg: false };

/// Whether the clause counts something the answer already said rather than naming its rate.
pub fn _counts_on_the_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_piece = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 37 /* \\b(?:the same|same count|that count|as above|as before)\\b */).clone(), v_piece.clone(), V::Int(2)], &[])?)));
}
static SIG__counts_on_the_answer: rt::Sig = rt::Sig { name: "_counts_on_the_answer", params: &["piece"], positional: 1, vararg: false, kwarg: false };

/// The clause of one sentence that carries the frequency, or None.
pub fn _freq_clause(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_weak = a[1].clone();
    let mut v_wanted = a[2].clone();
    let mut v_pieces = V::Undef;
    let mut v_found = V::Undef;
    let mut v_plain = V::Undef;
    let mut v_piece = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_at = V::Undef;
    let mut v_last = V::Undef;
    v_pieces = V::list({ let mut l134: Vec<V> = Vec::new();
    for x135 in rt::iter(&rt::method(&rt::g(n::G_FREQ_CLAUSE), "split", &[v_sentence.clone()], &[])?)? {
    let v_piece = x135;
    if !rt::truthy(&rt::method(&v_piece, "strip", &[rt::k(K + 5 /*  ,;: */).clone()], &[])?) { continue; }
    l134.push(rt::method(&v_piece, "strip", &[rt::k(K + 5 /*  ,;: */).clone()], &[])?);
    }
l134 });
    v_found = V::list({ let mut l136: Vec<V> = Vec::new();
    for x137 in rt::iter(&v_pieces)? {
    let v_piece = x137;
    if !(rt::truthy(&rt::method(&rt::g(n::G_FREQUENCY), "search", &[v_piece.clone()], &[])?) || (rt::truthy(&v_weak) && rt::truthy(&rt::method(&rt::g(n::G_RATE_FREQ), "search", &[v_piece.clone()], &[])?))) { continue; }
    l136.push(v_piece.clone());
    }
l136 });
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    if rt::le(&V::int(rt::len(&rt::split(&v_sentence)?)?), &V::Int(30))? {
        return Ok(v_sentence.clone());
    }
    if rt::truthy(&v_wanted) {
        v_found = V::list({ let mut l138: Vec<V> = Vec::new();
        for x139 in rt::iter(&v_found)? {
        let v_piece = x139;
        if !rt::truthy(&self::_names_one_of(&[v_wanted.clone(), self::words_of(&[v_piece.clone()])?])?) { continue; }
        l138.push(v_piece.clone());
        }
l138 });
        if !rt::truthy(&v_found) {
            return Ok(V::None);
        }
    }
    v_plain = { let o140 = V::list({ let mut l141: Vec<V> = Vec::new();
    for x142 in rt::iter(&v_found)? {
    let v_piece = x142;
    if !!rt::truthy(&self::_counts_on_the_answer(&[v_piece.clone()])?) { continue; }
    l141.push(v_piece.clone());
    }
l141 }); if rt::truthy(&o140) { o140 } else { v_found.clone() } };
    v_piece = rt::index(&v_plain, &V::Int(0))?;
    if (rt::gt(&V::int(rt::len(&v_plain)?), &V::Int(1))? && rt::truthy(&rt::b(B::re_match, &[rt::k(K + 38 /* (?:then|and|also|plus|after that|afterwards)\\b */).clone(), v_piece.clone(), V::Int(2)], &[])?)) {
        v_piece = rt::index(&v_plain, &V::Int(1))?;
    }
    if (rt::le(&V::int(rt::len(&rt::split(&v_piece)?)?), &V::Int(3))? && rt::gt(&V::int(rt::len(&v_found)?), &V::Int(1))?) {
        v_piece = rt::method(rt::k(K + 1 /*   */), "join", &[rt::slice(&v_found, &V::Int(-2), &V::None, &V::None)?], &[])?;
    }
    if rt::gt(&V::int(rt::len(&rt::split(&v_piece)?)?), &V::Int(14))? {
        v_parts = V::list({ let mut l143: Vec<V> = Vec::new();
        for x144 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 39 /* ,\\s* */).clone(), v_piece.clone()], &[])?)? {
        let v_part = x144;
        if !rt::truthy(&rt::method(&v_part, "strip", &[rt::k(K + 5 /*  ,;: */).clone()], &[])?) { continue; }
        l143.push(rt::method(&v_part, "strip", &[rt::k(K + 5 /*  ,;: */).clone()], &[])?);
        }
l143 });
        v_at = V::list({ let mut l145: Vec<V> = Vec::new();
        for x146 in rt::iter(&rt::b(B::enumerate, &[v_parts.clone()], &[])?)? {
        let u147 = rt::unpack(&x146, 2)?;
        let v_index = u147[0].clone();
        let v_part = u147[1].clone();
        if !rt::truthy(&rt::method(&rt::g(n::G_FREQUENCY), "search", &[v_part.clone()], &[])?) { continue; }
        l145.push(v_index.clone());
        }
l145 });
        if rt::truthy(&v_at) {
            v_last = rt::index(&v_at, &V::Int(-1))?;
            v_piece = rt::index(&v_parts, &v_last)?;
            if (rt::le(&V::int(rt::len(&rt::split(&v_piece)?)?), &V::Int(5))? && rt::truthy(&v_last)) {
                v_piece = rt::add(&rt::add(&rt::index(&v_parts, &rt::sub(&v_last, &V::Int(1))?)?, rt::k(K + 4 /* ,  */))?, &v_piece)?;
            }
        }
    }
    return Ok(if rt::ge(&V::int(rt::len(&rt::split(&v_piece)?)?), &V::Int(2))? { v_piece.clone() } else { V::None });
}
static SIG__freq_clause: rt::Sig = rt::Sig { name: "_freq_clause", params: &["sentence", "weak", "wanted"], positional: 3, vararg: false, kwarg: false };

/// The sentence of the answer that says when, picking between dates by the words used.
///
/// After an answer that holds both 43 AD and 410 AD, "when did they leave" is about the
/// second one, and the word the question uses ("leave") is the word that sentence uses.
pub fn _dated(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentences = a[0].clone();
    let mut v_question = a[1].clone();
    let mut v_whole = a[2].clone();
    let mut v_wanted = V::Undef;
    let mut v_word = V::Undef;
    let mut v_best = V::Undef;
    let mut v_best_score = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_score = V::Undef;
    v_wanted = rt::b(B::set, &[self::words_of(&[v_question.clone()])?], &[])?;
    'l149: for x148 in rt::iter(&rt::b(B::list, &[v_wanted.clone()], &[])?)? {
        v_word = x148;
        let _ = rt::method(&v_wanted, "update", &[rt::method(&rt::g(n::G_SAME), "get", &[v_word.clone(), rt::k(K + 40).clone()], &[])?], &[])?;
    }
    let p150_0 = V::None;
    let p150_1 = rt::k(K + 41).clone();
    v_best = p150_0;
    v_best_score = p150_1;
    'l152: for x151 in rt::iter(&v_sentences)? {
        v_sentence = x151;
        if !rt::truthy(&self::has_a_date(&[v_sentence.clone()])?) {
            continue 'l152;
        }
        v_score = V::tuple(vec![if rt::truthy(&rt::method(&rt::g(n::G_DATED_STRONG), "search", &[v_sentence.clone()], &[])?) { V::Int(1) } else { V::Int(0) }, V::int(rt::len(&rt::method(&v_wanted, "intersection", &[self::words_of(&[v_sentence.clone()])?], &[])?)?)]);
        if rt::gt(&v_score, &v_best_score)? {
            let p153_0 = v_sentence.clone();
            let p153_1 = v_score.clone();
            v_best = p153_0;
            v_best_score = p153_1;
        }
    }
    if (rt::is_none(&v_best) || rt::eq(&self::flat(&[v_best.clone()])?, &v_whole)) {
        return Ok(V::None);
    }
    return Ok(self::tidy(&[v_best.clone()])?);
}
static SIG__dated: rt::Sig = rt::Sig { name: "_dated", params: &["sentences", "question", "whole"], positional: 3, vararg: false, kwarg: false };

/// The sentence of the answer about the thing this advice ask names, or None.
pub fn _the_part_they_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentences = a[0].clone();
    let mut v_question = a[1].clone();
    let mut v_whole = a[2].clone();
    let mut v_sentence = V::Undef;
    let mut v_shared = V::Undef;
    let mut v_said = V::Undef;
    if !rt::truthy(&rt::method(&rt::g(n::G_ASKS_FOR_A_HAND), "search", &[self::flat(&[v_question.clone()])?], &[])?) {
        return Ok(V::None);
    }
    v_sentence = self::_by_words(&[v_sentences.clone(), v_question.clone()])?;
    if !rt::truthy(&v_sentence) {
        return Ok(V::None);
    }
    v_shared = rt::bit_and(&rt::b(B::set, &[self::words_of(&[v_question.clone()])?], &[])?, &rt::b(B::set, &[self::words_of(&[v_sentence.clone()])?], &[])?)?;
    if rt::lt(&V::int(rt::len(&v_shared)?), &rt::g(n::G_NAMES_A_PART))? {
        return Ok(V::None);
    }
    v_said = self::tidy(&[v_sentence.clone()])?;
    if (rt::truthy(&v_said) && !rt::eq(&self::flat(&[v_said.clone()])?, &v_whole)) {
        return Ok(v_said.clone());
    }
    return Ok(V::None);
}
static SIG__the_part_they_named: rt::Sig = rt::Sig { name: "_the_part_they_named", params: &["sentences", "question", "whole"], positional: 3, vararg: false, kwarg: false };

/// The sentence that answers a step or a property question, when it is not a figure.
///
/// A yes/no about one step ("do I need to parboil them first?") is answered by the sentence
/// that starts with that step. A question about a property ("how do I get them crisp?") is
/// answered by the sentence that says the same thing in other words ("...they go crunchy").
/// Both return None when no sentence speaks to the line, so the caller passes instead of
/// repeating the whole answer.
///
/// `reply` is the answer before the caller kept only the sentences that name the thing asked
/// about, because a script quoted in the answer can be split across two of the original
/// sentences (see `_with_the_script`).
pub fn _not_a_figure(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentences = a[0].clone();
    let mut v_question = a[1].clone();
    let mut v_whole = a[2].clone();
    let mut v_reply = a[3].clone();
    let mut v_option = V::Undef;
    let mut v_step = V::Undef;
    let mut v_sentence = V::Undef;
    v_option = self::_by_option(&[v_sentences.clone(), v_question.clone()])?;
    if (rt::truthy(&v_option) && !rt::eq(&self::flat(&[v_option.clone()])?, &v_whole)) {
        return Ok({ let o154 = self::_with_the_script(&[v_option.clone(), v_sentences.clone(), v_reply.clone()])?; if rt::truthy(&o154) { o154 } else { self::tidy(&[v_option.clone()])? } });
    }
    v_step = self::_by_step(&[v_sentences.clone(), v_question.clone()])?;
    if (rt::truthy(&v_step) && !rt::eq(&self::flat(&[v_step.clone()])?, &v_whole)) {
        return Ok({ let o155 = self::_with_the_script(&[v_step.clone(), v_sentences.clone(), v_reply.clone()])?; if rt::truthy(&o155) { o155 } else { self::tidy(&[v_step.clone()])? } });
    }
    if rt::truthy(&self::_property_ask(&[v_question.clone()])?) {
        v_sentence = self::_by_words(&[v_sentences.clone(), v_question.clone()])?;
        if (rt::truthy(&v_sentence) && !rt::eq(&self::flat(&[v_sentence.clone()])?, &v_whole)) {
            return Ok(self::tidy(&[v_sentence.clone()])?);
        }
    }
    return Ok(V::None);
}
static SIG__not_a_figure: rt::Sig = rt::Sig { name: "_not_a_figure", params: &["sentences", "question", "whole", "reply"], positional: 4, vararg: false, kwarg: false };

/// The clause of the answer about a thing the line names, or None.
///
/// Only a thing that the answer says in exactly one clause counts: the loaf tin is named in
/// one, so the question about it has one place to look. A word that runs through every clause
/// ("the oven" in an oven method) names no one part, and is left to the readers below.
///
/// Two words that belong together name that thing and nothing else: a bundt tin is not the
/// loaf tin the answer talks about, however many tins both of them mention.
pub fn _named_clause(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_question = a[1].clone();
    let mut v_named = V::Undef;
    let mut v_pairs = V::Undef;
    let mut v_pieces = V::Undef;
    let mut v_roots = V::Undef;
    let mut v_best = V::Undef;
    let mut v_best_score = V::Undef;
    let mut v_best_count = V::Undef;
    let mut v_piece = V::Undef;
    let mut v_said = V::Undef;
    let mut v_score = V::Undef;
    v_named = V::list({ let mut l156: Vec<V> = Vec::new();
    for x157 in rt::iter(&self::words_of(&[v_question.clone()])?)? {
    let v_word = x157;
    if !(!rt::contains(&rt::g(n::G_NAMING_IGNORE), &v_word)? && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))?) { continue; }
    l156.push(v_word.clone());
    }
l156 });
    if !rt::truthy(&v_named) {
        return Ok(V::None);
    }
    v_pairs = V::list({ let mut l158: Vec<V> = Vec::new();
    for x159 in rt::iter(&rt::b(B::range, &[rt::sub(&V::int(rt::len(&v_named)?), &V::Int(1))?], &[])?)? {
    let v_i = x159;
    l158.push(V::tuple(vec![rt::index(&v_named, &v_i)?, rt::index(&v_named, &rt::add(&v_i, &V::Int(1))?)?]));
    }
l158 });
    v_pieces = V::list({ let mut l160: Vec<V> = Vec::new();
    for x161 in rt::iter(&self::pieces_of(&[rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::str(&{ let o162 = v_answer.clone(); if rt::truthy(&o162) { o162 } else { rt::k(K + 3 /*  */).clone() } }))?], &[])?, rt::k(K + 42).clone()])?)? {
    let v_piece = x161;
    if !rt::truthy(&rt::strip(&v_piece)?) { continue; }
    l160.push(rt::strip(&v_piece)?);
    }
l160 });
    v_roots = V::set({ let mut t163 = rt::Set::default();
    for x164 in rt::iter(&v_named)? {
    let v_word = x164;
    let y163 = self::_root(&[v_word.clone()])?;
    rt::set_put(&mut t163, y163)?;
    }
t163 });
    v_pieces = self::clauses(&[rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::str(&{ let o165 = v_answer.clone(); if rt::truthy(&o165) { o165 } else { rt::k(K + 3 /*  */).clone() } }))?], &[])?, rt::g(n::G_NAMED_BREAK)])?;
    let p166_0 = V::None;
    let p166_1 = V::Int(0);
    let p166_2 = V::Int(0);
    v_best = p166_0;
    v_best_score = p166_1;
    v_best_count = p166_2;
    'l168: for x167 in rt::iter(&v_pieces)? {
        v_piece = x167;
        v_said = self::flat(&[v_piece.clone()])?;
        v_score = if rt::truthy(&v_pairs) { V::int(rt::len(&V::list({ let mut l169: Vec<V> = Vec::new();
        for x170 in rt::iter(&v_pairs)? {
        let v_pair = x170;
        if !rt::truthy(&self::_says(&[v_said.clone(), rt::method(rt::k(K + 1 /*   */), "join", &[v_pair.clone()], &[])?])?) { continue; }
        l169.push(v_pair.clone());
        }
l169 }))?) } else { V::Int(0) };
        if !rt::truthy(&v_score) {
            v_score = V::int(rt::len(&rt::method(&V::set({ let mut t171 = rt::Set::default();
            for x172 in rt::iter(&self::words_of(&[v_piece.clone()])?)? {
            let v_word = x172;
            let y171 = self::_root(&[v_word.clone()])?;
            rt::set_put(&mut t171, y171)?;
            }
t171 }), "intersection", &[v_roots.clone()], &[])?)?);
        }
        if rt::gt(&v_score, &v_best_score)? {
            let p173_0 = v_piece.clone();
            let p173_1 = v_score.clone();
            let p173_2 = V::Int(1);
            v_best = p173_0;
            v_best_score = p173_1;
            v_best_count = p173_2;
        } else {
            if (rt::eq(&v_score, &v_best_score) && rt::truthy(&v_score)) {
                let z174 = V::Int(1);
                rt::iadd(&mut v_best_count, &z174)?;
            }
        }
    }
    if (!rt::truthy(&v_best) || !rt::eq(&v_best_count, &V::Int(1))) {
        return Ok(V::None);
    }
    if !rt::le(&v_roots, &V::set({ let mut t175 = rt::Set::default();
    for x176 in rt::iter(&self::words_of(&[v_answer.clone()])?)? {
    let v_word = x176;
    let y175 = self::_root(&[v_word.clone()])?;
    rt::set_put(&mut t175, y175)?;
    }
t175 }))? {
        return Ok(V::None);
    }
    return Ok(rt::method(&v_best, "rstrip", &[rt::k(K + 43 /* .!?,;:  */).clone()], &[])?);
}
static SIG__named_clause: rt::Sig = rt::Sig { name: "_named_clause", params: &["answer", "question"], positional: 2, vararg: false, kwarg: false };

/// The stem a word shares with its other endings ("cleaning", "cleaned" -> "clean").
pub fn _root(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_ending = V::Undef;
    'l178: for x177 in rt::iter(rt::k(K + 44))? {
        v_ending = x177;
        if (rt::gt(&V::int(rt::len(&v_word)?), &rt::add(&V::int(rt::len(&v_ending)?), &V::Int(2))?)? && rt::truthy(&rt::method(&v_word, "endswith", &[v_ending.clone()], &[])?)) {
            v_word = rt::slice(&v_word, &V::None, &rt::neg(&V::int(rt::len(&v_ending)?))?, &V::None)?;
            break 'l178;
        }
    }
    return Ok(if (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(3))? && rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 45 /* e */).clone()], &[])?)) { rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)? } else { v_word.clone() });
}
static SIG__root: rt::Sig = rt::Sig { name: "_root", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// Whether `text` says `phrase`, plurals included ("loaf tin" in "loaf tins").
pub fn _says(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_phrase = a[1].clone();
    let mut v_pattern = V::Undef;
    v_pattern = rt::add(&rt::add(rt::k(K + 46 /* \\b */), &rt::join(rt::k(K + 47 /* [a-z]*\\s+ */), { let mut l179: Vec<V> = Vec::new();
    for x180 in rt::iter(&rt::split(&v_phrase)?)? {
    let v_word = x180;
    l179.push(rt::b(B::re_escape, &[v_word.clone()], &[])?);
    }
l179 })?)?, rt::k(K + 48 /* [a-z]*\\b */))?;
    return Ok(V::Bool(!rt::is_none(&rt::b(B::re_search, &[v_pattern.clone(), self::flat(&[v_text.clone()])?], &[])?)));
}
static SIG__says: rt::Sig = rt::Sig { name: "_says", params: &["text", "phrase"], positional: 2, vararg: false, kwarg: false };

/// Whether this clause answers on its own: a figure in it, or a step to take.
pub fn _informative(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_piece = a[0].clone();
    return Ok(V::Bool((rt::truthy(&rt::b(B::re_search, &[rt::k(K + 49 /* \\d */).clone(), v_piece.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_COOKS), "search", &[v_piece.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_WAIT), "search", &[v_piece.clone()], &[])?))));
}
static SIG__informative: rt::Sig = rt::Sig { name: "_informative", params: &["piece"], positional: 1, vararg: false, kwarg: false };

/// Whether this clause is one item of a list the answer carries on with.
///
/// "For a warm week: light cotton tops" is the first item of "light cotton tops and shorts, one
/// long-sleeved layer and a light waterproof ... shoes you can walk in", and said alone it reads
/// like an answer that stopped halfway. A clause the comma or the "and" in front of it belongs
/// to is not a piece of its own, so the sentence that holds it is the answer.
pub fn _cuts_a_list(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_piece = a[0].clone();
    let mut v_answer = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_whole = V::Undef;
    let mut v_rest = V::Undef;
    v_said = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::str(&{ let o181 = v_piece.clone(); if rt::truthy(&o181) { o181 } else { rt::k(K + 3 /*  */).clone() } }))?], &[])?;
    v_whole = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::str(&{ let o182 = v_answer.clone(); if rt::truthy(&o182) { o182 } else { rt::k(K + 3 /*  */).clone() } }))?], &[])?;
    if (!rt::truthy(&v_said) || !rt::contains(&v_whole, &v_said)?) {
        return Ok(V::Bool(false));
    }
    v_rest = rt::slice(&v_whole, &rt::add(&rt::method(&v_whole, "index", &[v_said.clone()], &[])?, &V::int(rt::len(&v_said)?))?, &V::None, &V::None)?;
    return Ok(V::Bool(rt::truthy(&rt::b(B::re_match, &[rt::k(K + 50 /* \\s*(?:[,;]|\\band\\b) */).clone(), v_rest.clone()], &[])?)));
}
static SIG__cuts_a_list: rt::Sig = rt::Sig { name: "_cuts_a_list", params: &["piece", "answer"], positional: 2, vararg: false, kwarg: false };

/// A clause that ends on a bare range gets the unit the answer used before it.
///
/// "A loaf tin needs 45 to 55" is right in the middle of the answer and thin on its own; the
/// minutes are a word earlier, so they come along.
pub fn _with_unit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_piece = a[0].clone();
    let mut v_reply = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_before = V::Undef;
    let mut v_at = V::Undef;
    let mut v_units = V::Undef;
    v_text = rt::strip(&v_piece)?;
    if (!rt::truthy(&rt::method(&rt::g(n::G_BARE_RANGE), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_UNIT), "search", &[rt::slice(&v_text, &V::Int(-12), &V::None, &V::None)?], &[])?)) {
        return Ok(v_text.clone());
    }
    v_before = self::flat(&[v_reply.clone()])?;
    v_at = rt::method(&v_before, "find", &[self::flat(&[v_text.clone()])?], &[])?;
    v_units = rt::b(B::list, &[rt::method(&rt::g(n::G_UNIT), "finditer", &[if rt::lt(&v_at, &V::Int(0))? { v_before.clone() } else { rt::slice(&v_before, &V::None, &v_at, &V::None)? }], &[])?], &[])?;
    if !rt::truthy(&v_units) {
        return Ok(v_text.clone());
    }
    return Ok(rt::add(&rt::add(&v_text, rt::k(K + 1 /*   */))?, &rt::method(&rt::index(&v_units, &V::Int(-1))?, "group", &[V::Int(0)], &[])?)?);
}
static SIG__with_unit: rt::Sig = rt::Sig { name: "_with_unit", params: &["piece", "reply"], positional: 2, vararg: false, kwarg: false };

/// Whether the line asks how the thing turns out, in words the answer may say differently.
///
/// Only a "how do I get it crisp?" shape counts. A statement that happens to hold one of
/// those words ("a big project slipped") is not a question about the answer. "Saving" is a
/// cheapness word only as a property of the thing ("how do I get it for less"); the person's
/// own saving ("how do I start saving money", "how do I save up for a car") is a plan they
/// are asking about, not a part of the answer we just gave.
pub fn _property_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_question = a[0].clone();
    if !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 51 /* \\bhow (?:do|can|should|would|could) (?:i|we|you)\\b */).clone(), self::flat(&[v_question.clone()])?], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_OWN_SAVING), "search", &[self::flat(&[v_question.clone()])?], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r183 = false;
    'g183: for x184 in rt::iter(&self::words_of(&[v_question.clone()])?)? {
    let v_word = x184;
    if rt::contains(&rt::g(n::G_SAME), &v_word)? { r183 = true; break 'g183; }
    }
r183 }));
}
static SIG__property_ask: rt::Sig = rt::Sig { name: "_property_ask", params: &["question"], positional: 1, vararg: false, kwarg: false };

/// Whether the line is an elliptical ask about one named option ("and for a hard one?").
pub fn _option_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_question = a[0].clone();
    let mut v_clean = V::Undef;
    v_clean = self::flat(&[v_question.clone()])?;
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_OPTION), "search", &[v_clean.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_QUALIFIER), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_NOT_OPTION), "search", &[v_clean.clone()], &[])?) && rt::le(&V::int(rt::len(&self::words_of(&[v_clean.clone()])?)?), &V::Int(8))?)));
}
static SIG__option_ask: rt::Sig = rt::Sig { name: "_option_ask", params: &["question"], positional: 1, vararg: false, kwarg: false };

/// Whether a clause cut out of an answer is an answer on its own, not half a sentence.
///
/// A qualifier word can sit in a fragment: "A hard" out of "A hard, fixed lump under the skin
/// is worth showing to a GP", "Gas." out of a sentence about magma. Said alone the fragment is
/// not a reply, but the sentence it was cut from says the same thing with what to do about it,
/// so that sentence is the answer. A figure stands on its own ("200C."), and so does any
/// clause of two content words ("Under the skin", "Not the top").
pub fn _stands_alone(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_piece = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::strip(&rt::str(&{ let o185 = v_piece.clone(); if rt::truthy(&o185) { o185 } else { rt::k(K + 3 /*  */).clone() } }))?;
    if !rt::truthy(&v_text) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 49 /* \\d */).clone(), v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::ge(&V::int(rt::len(&self::words_of(&[v_text.clone()])?)?), &V::Int(2))?));
}
static SIG__stands_alone: rt::Sig = rt::Sig { name: "_stands_alone", params: &["piece"], positional: 1, vararg: false, kwarg: false };

/// The clause of the sentence that names the option the line asks about.
pub fn _by_option(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentences = a[0].clone();
    let mut v_question = a[1].clone();
    let mut v_qualifier = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_clause = V::Undef;
    v_qualifier = rt::method(&rt::g(n::G_QUALIFIER), "search", &[v_question.clone()], &[])?;
    if !rt::truthy(&v_qualifier) {
        return Ok(V::None);
    }
    'l187: for x186 in rt::iter(&v_sentences)? {
        v_sentence = x186;
        v_clause = self::_clause_with(&[v_sentence.clone(), rt::method(&v_qualifier, "group", &[V::Int(0)], &[])?])?;
        if (rt::truthy(&v_clause) && !rt::eq(&self::flat(&[v_clause.clone()])?, &self::flat(&[v_sentence.clone()])?)) {
            if rt::truthy(&self::_only_a_qualifier(&[v_clause.clone()])?) {
                return Ok(v_sentence.clone());
            }
            return Ok(if rt::truthy(&self::_stands_alone(&[v_clause.clone()])?) { v_clause.clone() } else { v_sentence.clone() });
        }
    }
    return Ok(V::None);
}
static SIG__by_option: rt::Sig = rt::Sig { name: "_by_option", params: &["sentences", "question"], positional: 2, vararg: false, kwarg: false };

/// Whether a clause cut out of an answer names nothing but the qualifier the line asked for.
pub fn _only_a_qualifier(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    let mut v_words = V::Undef;
    v_words = V::list({ let mut l188: Vec<V> = Vec::new();
    for x189 in rt::iter(&self::words_of(&[v_clause.clone()])?)? {
    let v_word = x189;
    if !!rt::contains(&rt::g(n::G_QUALIFIER_FILLER), &v_word)? { continue; }
    l188.push(v_word.clone());
    }
l188 });
    return Ok(V::Bool((rt::truthy(&v_words) && { let mut r192 = true;
    'g192: for x193 in rt::iter(&v_words)? {
    let v_word = x193;
    if !rt::contains(&rt::g(n::G_QUALIFIER_WORDS), &v_word)? { r192 = false; break 'g192; }
    }
r192 })));
}
static SIG__only_a_qualifier: rt::Sig = rt::Sig { name: "_only_a_qualifier", params: &["clause"], positional: 1, vararg: false, kwarg: false };

/// The clause that starts with the step a yes/no question names, or None.
pub fn _by_step(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentences = a[0].clone();
    let mut v_question = a[1].clone();
    let mut v_wanted = V::Undef;
    let mut v_step = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_raw = V::Undef;
    let mut v_first = V::Undef;
    let mut v_cut = V::Undef;
    if !rt::truthy(&rt::method(&rt::g(n::G_YES_NO), "search", &[self::flat(&[v_question.clone()])?], &[])?) {
        return Ok(V::None);
    }
    v_wanted = rt::b(B::set, &[self::words_of(&[v_question.clone()])?], &[])?;
    v_step = self::step_word(&[v_question.clone()])?;
    if rt::truthy(&v_step) {
        v_wanted = rt::bit_or(&rt::set(vec![v_step.clone()])?, &rt::b(B::set, &[rt::method(&rt::g(n::G_SAME), "get", &[v_step.clone(), rt::k(K + 40).clone()], &[])?], &[])?)?;
    }
    'l195: for x194 in rt::iter(&v_sentences)? {
        v_sentence = x194;
        v_raw = rt::method(&rt::g(n::G_WORD), "findall", &[self::flat(&[v_sentence.clone()])?], &[])?;
        if !rt::truthy(&v_raw) {
            continue 'l195;
        }
        v_first = rt::index(&v_raw, &V::Int(0))?;
        if (rt::gt(&V::int(rt::len(&v_first)?), &V::Int(3))? && rt::truthy(&rt::method(&v_first, "endswith", &[rt::k(K + 16 /* s */).clone()], &[])?) && !rt::truthy(&rt::method(&v_first, "endswith", &[rt::k(K + 52 /* ss */).clone()], &[])?)) {
            v_first = rt::slice(&v_first, &V::None, &V::Int(-1), &V::None)?;
        }
        if rt::contains(&v_wanted, &v_first)? {
            v_cut = { let o196 = rt::strip(&rt::index(&rt::b(B::re_split, &[rt::k(K + 53 /* [:,]\\s+ */).clone(), rt::strip(&v_sentence)?], &[])?, &V::Int(0))?)?; if rt::truthy(&o196) { o196 } else { v_sentence.clone() } };
            return Ok(if rt::truthy(&self::_stands_alone(&[v_cut.clone()])?) { v_cut.clone() } else { rt::strip(&v_sentence)? });
        }
    }
    return Ok(V::None);
}
static SIG__by_step: rt::Sig = rt::Sig { name: "_by_step", params: &["sentences", "question"], positional: 2, vararg: false, kwarg: false };

/// A bare verdict on the saying, with the words the person would use, and nothing else.
///
/// The readers above cut a sentence at its comma or its colon, which is right for a step whose
/// tail is the reason it works ("Turn the boiler off: the pump..."). It is wrong for a verdict
/// on the saying, because the tail there is a script quoted in the answer, and a person cannot
/// write that themselves: asked "should i say something" after the cancelling answer, the turn
/// was "Say it once." on its own.
///
/// What is handed back is the verdict *and the quotation*, not the whole sentence: the rest of
/// that sentence is why the script works, which the previous turn already said, and a reply that
/// reads the last answer out again is passed over as a repeat. So a sentence with no quotation
/// in it returns nothing here and keeps its plain cut. Only a *bare* verdict is treated this
/// way: "Say the good news once and let theirs be theirs" is an instruction a person can act on
/// already, and keeps its cut too.
pub fn _with_the_script(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_part = a[0].clone();
    let mut v_sentences = a[1].clone();
    let mut v_reply = a[2].clone();
    let mut v_head = V::Undef;
    let mut v_said = V::Undef;
    let mut v_whole_answer = V::Undef;
    let mut v_at = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_words = V::Undef;
    v_head = rt::method(&rt::strip(&rt::str(&{ let o197 = v_part.clone(); if rt::truthy(&o197) { o197 } else { rt::k(K + 3 /*  */).clone() } }))?, "strip", &[rt::k(K + 54 /* .?!  */).clone()], &[])?;
    v_said = self::flat(&[v_head.clone()])?;
    if (!rt::truthy(&v_said) || rt::gt(&V::int(rt::len(&v_said)?), &rt::g(n::G_BAREST_VERDICT))? || !rt::contains(&v_said, rt::k(K + 1 /*   */))?) {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_SAYS_SOMETHING), "match", &[v_said.clone()], &[])?) {
        return Ok(V::None);
    }
    v_whole_answer = V::list({ let mut l198: Vec<V> = Vec::new();
    for x199 in rt::iter(&rt::method(&rt::g(n::G_SENTENCE), "split", &[rt::strip(&rt::str(&{ let o200 = v_reply.clone(); if rt::truthy(&o200) { o200 } else { rt::k(K + 3 /*  */).clone() } }))?], &[])?)? {
    let v_one = x199;
    if !rt::truthy(&rt::strip(&v_one)?) { continue; }
    l198.push(rt::strip(&v_one)?);
    }
l198 });
    if !rt::truthy(&v_whole_answer) {
        v_whole_answer = v_sentences.clone();
    }
    'l202: for x201 in rt::iter(&rt::b(B::enumerate, &[v_whole_answer.clone()], &[])?)? {
        let w203 = x201;
        let u203 = rt::unpack(&w203, 2)?;
        v_at = u203[0].clone();
        v_sentence = u203[1].clone();
        if rt::truthy(&rt::method(&self::flat(&[v_sentence.clone()])?, "startswith", &[v_said.clone()], &[])?) {
            v_words = self::_the_quotation(&[self::_to_the_end_of_the_script(&[v_whole_answer.clone(), v_at.clone()])?])?;
            if !rt::truthy(&v_words) {
                return Ok(V::None);
            }
            return Ok(rt::rem(rt::k(K + 55 /* %s, like this: %s */), &V::tuple(vec![v_head.clone(), v_words.clone()]))?);
        }
    }
    return Ok(V::None);
}
static SIG__with_the_script: rt::Sig = rt::Sig { name: "_with_the_script", params: &["part", "sentences", "reply"], positional: 3, vararg: false, kwarg: false };

/// The words quoted in the sentence, marks and all, when it quotes any.
pub fn _the_quotation(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_found = V::Undef;
    v_text = rt::str(&{ let o204 = v_sentence.clone(); if rt::truthy(&o204) { o204 } else { rt::k(K + 3 /*  */).clone() } });
    v_found = rt::method(&rt::g(n::G_QUOTED_WORDS), "search", &[v_text.clone()], &[])?;
    if rt::truthy(&v_found) {
        return Ok(rt::strip(&rt::method(&v_found, "group", &[V::Int(0)], &[])?)?);
    }
    v_found = rt::method(&rt::g(n::G_QUOTED_WORDS_SINGLE), "search", &[v_text.clone()], &[])?;
    if rt::truthy(&v_found) {
        return Ok(rt::rem(rt::k(K + 56 /* '%s' */), &rt::strip(&rt::method(&v_found, "group", &[V::Int(1)], &[])?)?)?);
    }
    return Ok(V::None);
}
static SIG__the_quotation: rt::Sig = rt::Sig { name: "_the_quotation", params: &["sentence"], positional: 1, vararg: false, kwarg: false };

/// The sentence, plus what the splitter took for the next one when it broke inside a quote.
///
/// The answer's script is a quotation, and a full stop inside it ends a sentence for the
/// splitter: handed back on its own, "Say it once, about the pattern rather than the last time:
/// "We've cancelled three times now and honestly it's starting to feel like I'm an afterthought"
/// is the words cut off in the middle, which is worse than the verdict alone. So the quote is
/// counted and the following sentences are added until it closes.
pub fn _to_the_end_of_the_script(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentences = a[0].clone();
    let mut v_at = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_index = V::Undef;
    v_text = rt::strip(&rt::index(&v_sentences, &v_at)?)?;
    v_index = v_at.clone();
    'l205: loop {
        if !(rt::lt(&rt::add(&v_index, &V::Int(1))?, &V::int(rt::len(&v_sentences)?))? && rt::truthy(&rt::rem(&rt::method(&v_text, "count", &[rt::k(K + 57 /* \" */).clone()], &[])?, &V::Int(2))?)) { break 'l205; }
        let z206 = V::Int(1);
        rt::iadd(&mut v_index, &z206)?;
        v_text = rt::add(&rt::add(&v_text, rt::k(K + 1 /*   */))?, &rt::strip(&rt::index(&v_sentences, &v_index)?)?)?;
    }
    return Ok(v_text.clone());
}
static SIG__to_the_end_of_the_script: rt::Sig = rt::Sig { name: "_to_the_end_of_the_script", params: &["sentences", "at"], positional: 2, vararg: false, kwarg: false };

/// The sentence that shares the most words with the question, when it shares any.
pub fn _by_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentences = a[0].clone();
    let mut v_question = a[1].clone();
    let mut v_wanted = V::Undef;
    let mut v_word = V::Undef;
    let mut v_best = V::Undef;
    let mut v_best_score = V::Undef;
    let mut v_best_length = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_score = V::Undef;
    let mut v_length = V::Undef;
    v_wanted = rt::b(B::set, &[self::words_of(&[v_question.clone()])?], &[])?;
    'l208: for x207 in rt::iter(&rt::b(B::list, &[v_wanted.clone()], &[])?)? {
        v_word = x207;
        let _ = rt::method(&v_wanted, "update", &[rt::method(&rt::g(n::G_SAME), "get", &[v_word.clone(), rt::k(K + 40).clone()], &[])?], &[])?;
    }
    if !rt::truthy(&v_wanted) {
        return Ok(V::None);
    }
    let p209_0 = V::None;
    let p209_1 = V::Int(0);
    let p209_2 = V::Int(0);
    v_best = p209_0;
    v_best_score = p209_1;
    v_best_length = p209_2;
    'l211: for x210 in rt::iter(&v_sentences)? {
        v_sentence = x210;
        v_score = V::int(rt::len(&rt::method(&v_wanted, "intersection", &[self::words_of(&[v_sentence.clone()])?], &[])?)?);
        v_length = V::int(rt::len(&self::words_of(&[v_sentence.clone()])?)?);
        if (rt::truthy(&v_score) && (rt::gt(&v_score, &v_best_score)? || (rt::eq(&v_score, &v_best_score) && rt::lt(&v_length, &v_best_length)?))) {
            let p212_0 = v_sentence.clone();
            let p212_1 = v_score.clone();
            let p212_2 = v_length.clone();
            v_best = p212_0;
            v_best_score = p212_1;
            v_best_length = p212_2;
        }
    }
    return Ok(v_best.clone());
}
static SIG__by_words: rt::Sig = rt::Sig { name: "_by_words", params: &["sentences", "question"], positional: 2, vararg: false, kwarg: false };

/// `a 20-minute job` read as `20 minutes`: the answer to how long is the time itself.
pub fn _as_a_length(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_say = V::Undef;
    v_say = { static SIG: rt::Sig = rt::Sig { name: "say", params: &["match"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_match = a[0].clone();
    let mut v_number = V::Undef;
    let mut v_unit = V::Undef;
    let p213_0 = rt::method(&v_match, "group", &[V::Int(1)], &[])?;
    let p213_1 = rt::lower(&rt::method(&v_match, "group", &[V::Int(2)], &[])?)?;
    v_number = p213_0;
    v_unit = p213_1;
    if (!rt::contains(rt::k(K + 58), &v_number)? && !rt::truthy(&rt::method(&v_unit, "endswith", &[rt::k(K + 16 /* s */).clone()], &[])?)) {
        let z214 = rt::k(K + 16 /* s */).clone();
        rt::iadd(&mut v_unit, &z214)?;
    }
    return Ok(rt::add(&rt::add(&v_number, rt::k(K + 1 /*   */))?, &v_unit)?);
}) };
    return Ok(rt::method(&rt::g(n::G_DURATION_ADJECTIVE), "sub", &[v_say.clone(), rt::str(&v_text)], &[])?);
}
static SIG__as_a_length: rt::Sig = rt::Sig { name: "_as_a_length", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether the line names something of its own beyond the property it asks for.
pub fn _names_a_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_question = a[0].clone();
    return Ok(V::Bool({ let mut r215 = false;
    'g215: for x216 in rt::iter(&self::words_of(&[self::flat(&[v_question.clone()])?])?)? {
    let v_word = x216;
    if (!rt::contains(&rt::g(n::G_ASKING_ONLY), &v_word)? && !rt::contains(&rt::g(n::G_POINTS_BACK), &v_word)?) { r215 = true; break 'g215; }
    }
r215 }));
}
static SIG__names_a_thing: rt::Sig = rt::Sig { name: "_names_a_thing", params: &["question"], positional: 1, vararg: false, kwarg: false };

/// The unit a figure is given in, or "" when it names none.
pub fn _measure(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_span = a[0].clone();
    let mut v_found = V::Undef;
    v_found = rt::method(&rt::g(n::G_FIGURE_MEASURE), "search", &[rt::str(&{ let o217 = v_span.clone(); if rt::truthy(&o217) { o217 } else { rt::k(K + 3 /*  */).clone() } })], &[])?;
    return Ok(if rt::truthy(&v_found) { rt::lower(&rt::method(&v_found, "group", &[V::Int(1)], &[])?)? } else { rt::k(K + 3 /*  */).clone() });
}
static SIG__measure: rt::Sig = rt::Sig { name: "_measure", params: &["span"], positional: 1, vararg: false, kwarg: false };

/// The whole figure a span found, thousands separator and all.
///
/// The span patterns read a figure by its unit ("475 km", "500C"), and a number written with
/// thousands separators starts a new word at every comma, so 3,475 km was read as 475 km and
/// 5,500C as 500C. Asked again, the answer came back as the wrong figure by a factor of seven:
/// `how far is the moon from earth`, after the moon's size was answered, gave "400 km." from
/// "384,400 km", and "how many miles is that" after a tyre's life gave "000 miles." from
/// "20,000 to 40,000 miles". The span is widened back over the digits and commas in front of it
/// here, rather than in every pattern, so a figure comes out whole whatever its unit.
pub fn _figure(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_match = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_start = V::Undef;
    let mut v_left = V::Undef;
    v_text = rt::str(&{ let o218 = v_text.clone(); if rt::truthy(&o218) { o218 } else { rt::k(K + 3 /*  */).clone() } });
    v_start = rt::method(&v_match, "start", &[], &[])?;
    v_left = v_start.clone();
    'l219: loop {
        if !(rt::gt(&v_left, &V::Int(0))? && (rt::truthy(&rt::method(&rt::index(&v_text, &rt::sub(&v_left, &V::Int(1))?)?, "isdigit", &[], &[])?) || rt::contains(rt::k(K + 59 /* ,. */), &rt::index(&v_text, &rt::sub(&v_left, &V::Int(1))?)?)?)) { break 'l219; }
        let z220 = V::Int(1);
        rt::isub(&mut v_left, &z220)?;
    }
    if rt::eq(&v_left, &v_start) {
        return Ok(rt::method(&v_match, "group", &[V::Int(0)], &[])?);
    }
    return Ok(rt::method(&rt::slice(&v_text, &v_left, &rt::method(&v_match, "end", &[], &[])?, &V::None)?, "lstrip", &[rt::k(K + 60 /* ., */).clone()], &[])?);
}
static SIG__figure: rt::Sig = rt::Sig { name: "_figure", params: &["match", "text"], positional: 2, vararg: false, kwarg: false };

/// The halves of a sentence that each state a figure for a thing, or None.
///
/// One sentence can hold two answers: "Green tea wants water at about 80C for 2 to 3 minutes;
/// black tea wants it just off the boil for 3 to 5." Each half names a thing and gives the
/// figure that belongs to it, so the first figure on its own is not the answer - it is the time
/// for the first of the two with nothing saying which. Only a semicolon joins two answers like
/// that, and only when both halves carry a figure; a sentence of one answer that happens to use
/// a semicolon is left to the clause reader as before.
pub fn _a_figure_each(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_kind = a[1].clone();
    let mut v_figure = V::Undef;
    let mut v_halves = V::Undef;
    let mut v_stated = V::Undef;
    v_figure = rt::get(&rt::g(n::G_SPANS), &v_kind)?;
    if (!rt::truthy(&v_figure) || !rt::contains(&rt::str(&{ let o221 = v_sentence.clone(); if rt::truthy(&o221) { o221 } else { rt::k(K + 3 /*  */).clone() } }), rt::k(K + 61 /* ; */))?) {
        return Ok(V::None);
    }
    v_halves = V::list({ let mut l222: Vec<V> = Vec::new();
    for x223 in rt::iter(&rt::method(&v_sentence, "split", &[rt::k(K + 61 /* ; */).clone()], &[])?)? {
    let v_one = x223;
    if !rt::truthy(&rt::strip(&v_one)?) { continue; }
    l222.push(rt::strip(&v_one)?);
    }
l222 });
    if rt::lt(&V::int(rt::len(&v_halves)?), &V::Int(2))? {
        return Ok(V::None);
    }
    v_stated = V::Bool({ let mut r224 = false;
    'g224: for x225 in rt::iter(&v_halves)? {
    let v_one = x225;
    if rt::truthy(&rt::method(&v_figure, "search", &[v_one.clone()], &[])?) { r224 = true; break 'g224; }
    }
r224 });
    if !rt::truthy(&v_stated) {
        return Ok(V::None);
    }
    if { let mut r226 = false;
    'g226: for x227 in rt::iter(&v_halves)? {
    let v_one = x227;
    if !(rt::truthy(&rt::method(&v_figure, "search", &[v_one.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_BARE_RANGE), "search", &[rt::method(&v_one, "rstrip", &[rt::k(K + 62 /* .!? */).clone()], &[])?], &[])?)) { r226 = true; break 'g226; }
    }
r226 } {
        return Ok(V::None);
    }
    return Ok(v_halves.clone());
}
static SIG__a_figure_each: rt::Sig = rt::Sig { name: "_a_figure_each", params: &["sentence", "kind"], positional: 2, vararg: false, kwarg: false };

/// The item of a one-figure-per-thing list that the line names, or None.
///
/// Each item runs from one figure to the next, so the list is cut at its figures rather than at
/// its commas: in "10 to 20 for a joint of beef, lamb or pork, 5 to 10 for a steak" the "lamb or
/// pork" belongs to the beef, and cutting at a comma would leave it with no figure and drop it.
/// Only a list of two or more items is read this way, and only when the line names one of them
/// and no other: a bare "and how long" matches none of them and is left to the readers below,
/// which is what it said before.
pub fn _the_item_they_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_kind = a[1].clone();
    let mut v_question = a[2].clone();
    let mut v_figure = V::Undef;
    let mut v_said = V::Undef;
    let mut v_body = V::Undef;
    let mut v_starts = V::Undef;
    let mut v_found = V::Undef;
    let mut v_items = V::Undef;
    let mut v_index = V::Undef;
    let mut v_match = V::Undef;
    let mut v_stop = V::Undef;
    let mut v_scored = V::Undef;
    let mut v_best = V::Undef;
    let mut v_winners = V::Undef;
    let mut v_item = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_head = V::Undef;
    let mut v_split = V::Undef;
    v_figure = rt::get(&rt::g(n::G_SPANS), &v_kind)?;
    if !rt::truthy(&v_figure) {
        return Ok(V::None);
    }
    v_said = rt::b(B::set, &[self::words_of(&[self::flat(&[v_question.clone()])?])?], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    v_body = if rt::contains(&v_sentence, rt::k(K + 63 /* : */))? { rt::index(&rt::method(&v_sentence, "split", &[rt::k(K + 63 /* : */).clone(), V::Int(1)], &[])?, &V::Int(1))? } else { v_sentence.clone() };
    v_starts = rt::b(B::re_compile, &[rt::add(&rt::add(&rt::getattr(&v_figure, "pattern")?, rt::k(K + 64 /* | */))?, &rt::getattr(&rt::g(n::G_A_BARE_RANGE), "pattern")?)?, V::Int(2)], &[])?;
    v_found = V::list({ let mut l228: Vec<V> = Vec::new();
    for x229 in rt::iter(&rt::method(&v_starts, "finditer", &[v_body.clone()], &[])?)? {
    let v_match = x229;
    if !!rt::truthy(&self::_a_frequency(&[v_body.clone(), rt::method(&v_match, "end", &[], &[])?, V::None])?) { continue; }
    l228.push(v_match.clone());
    }
l228 });
    if rt::lt(&V::int(rt::len(&v_found)?), &V::Int(2))? {
        return Ok(V::None);
    }
    v_items = V::list(vec![]);
    'l231: for x230 in rt::iter(&rt::b(B::enumerate, &[v_found.clone()], &[])?)? {
        let w232 = x230;
        let u232 = rt::unpack(&w232, 2)?;
        v_index = u232[0].clone();
        v_match = u232[1].clone();
        v_stop = if rt::lt(&rt::add(&v_index, &V::Int(1))?, &V::int(rt::len(&v_found)?))? { rt::method(&rt::index(&v_found, &rt::add(&v_index, &V::Int(1))?)?, "start", &[], &[])? } else { V::int(rt::len(&v_body)?) };
        let _ = rt::method(&v_items, "append", &[V::tuple(vec![rt::method(&v_match, "group", &[V::Int(0)], &[])?, rt::slice(&v_body, &rt::method(&v_match, "start", &[], &[])?, &v_stop, &V::None)?])], &[])?;
    }
    if { let mut r233 = false;
    'g233: for x234 in rt::iter(&v_items)? {
    let u235 = rt::unpack(&x234, 2)?;
    let v_span = u235[0].clone();
    let v_piece = u235[1].clone();
    if !rt::truthy(&rt::method(&rt::g(n::G_A_FOR_A_THING), "match", &[v_piece.clone(), V::int(rt::len(&v_span)?)], &[])?) { r233 = true; break 'g233; }
    }
r233 } {
        return Ok(V::None);
    }
    v_scored = V::list({ let mut l236: Vec<V> = Vec::new();
    for x237 in rt::iter(&v_items)? {
    let u238 = rt::unpack(&x237, 2)?;
    let v__ = u238[0].clone();
    let v_piece = u238[1].clone();
    l236.push(V::tuple(vec![V::int(rt::len(&rt::bit_and(&v_said, &rt::b(B::set, &[self::words_of(&[v_piece.clone()])?], &[])?)?)?), v_piece.clone()]));
    }
l236 });
    v_best = rt::b(B::max, &[rt::generator({ let mut l239: Vec<V> = Vec::new();
    for x240 in rt::iter(&v_scored)? {
    let u241 = rt::unpack(&x240, 2)?;
    let v_score = u241[0].clone();
    let v__ = u241[1].clone();
    l239.push(v_score.clone());
    }
l239 })], &[])?;
    v_winners = V::list({ let mut l242: Vec<V> = Vec::new();
    for x243 in rt::iter(&v_scored)? {
    let u244 = rt::unpack(&x243, 2)?;
    let v_score = u244[0].clone();
    let v_piece = u244[1].clone();
    if !rt::eq(&v_score, &v_best) { continue; }
    l242.push(v_piece.clone());
    }
l242 });
    if (rt::eq(&v_best, &V::Int(0)) || !rt::eq(&V::int(rt::len(&v_winners)?), &V::Int(1))) {
        return Ok(V::None);
    }
    v_item = rt::b(B::re_sub, &[rt::k(K + 65 /* [\\s,]*(?:and|or)?[\\s,]*$ */).clone(), rt::k(K + 3 /*  */).clone(), rt::strip(&rt::index(&v_winners, &V::Int(0))?)?], &[])?;
    if !rt::truthy(&rt::method(&rt::g(n::G_A_UNIT_WORD), "search", &[v_item.clone()], &[])?) {
        v_unit = 'n245: {         for x246 in rt::iter(&v_items)? {
        let u247 = rt::unpack(&x246, 2)?;
        let v__ = u247[0].clone();
        let v_one = u247[1].clone();
        if !rt::truthy(&rt::method(&rt::g(n::G_A_UNIT_WORD), "search", &[v_one.clone()], &[])?) { continue; }
        break 'n245 rt::method(&rt::g(n::G_A_UNIT_WORD), "search", &[v_one.clone()], &[])?;
        }
V::None };
        if !rt::truthy(&v_unit) {
            return Ok(V::None);
        }
        v_head = rt::method(&rt::g(n::G_A_BARE_RANGE), "search", &[v_item.clone()], &[])?;
        v_split = if rt::truthy(&v_head) { rt::method(&v_head, "end", &[], &[])? } else { V::int(rt::len(&v_item)?) };
        v_item = rt::add(&rt::add(&rt::add(&rt::slice(&v_item, &V::None, &v_split, &V::None)?, rt::k(K + 1 /*   */))?, &rt::lower(&rt::method(&v_unit, "group", &[V::Int(0)], &[])?)?)?, &rt::slice(&v_item, &v_split, &V::None, &V::None)?)?;
    }
    return Ok(v_item.clone());
}
static SIG__the_item_they_named: rt::Sig = rt::Sig { name: "_the_item_they_named", params: &["sentence", "kind", "question"], positional: 3, vararg: false, kwarg: false };

/// The half of a two-answer sentence the line names, or None when it names neither.
///
/// "how long for black tea" names the black tea half and not the green one, so the words the
/// line shares with each half decide it. A line that names both halves equally ("and how
/// long") gets None, because then both figures are the answer and neither works alone.
pub fn _the_half_they_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_halves = a[0].clone();
    let mut v_question = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_scored = V::Undef;
    let mut v_best = V::Undef;
    let mut v_winners = V::Undef;
    v_said = rt::b(B::set, &[self::words_of(&[self::flat(&[v_question.clone()])?])?], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    v_scored = V::list({ let mut l248: Vec<V> = Vec::new();
    for x249 in rt::iter(&v_halves)? {
    let v_one = x249;
    l248.push(V::tuple(vec![V::int(rt::len(&rt::bit_and(&v_said, &rt::b(B::set, &[self::words_of(&[v_one.clone()])?], &[])?)?)?), v_one.clone()]));
    }
l248 });
    v_best = rt::b(B::max, &[rt::generator({ let mut l250: Vec<V> = Vec::new();
    for x251 in rt::iter(&v_scored)? {
    let u252 = rt::unpack(&x251, 2)?;
    let v_score = u252[0].clone();
    let v__ = u252[1].clone();
    l250.push(v_score.clone());
    }
l250 })], &[])?;
    v_winners = V::list({ let mut l253: Vec<V> = Vec::new();
    for x254 in rt::iter(&v_scored)? {
    let u255 = rt::unpack(&x254, 2)?;
    let v_score = u255[0].clone();
    let v_one = u255[1].clone();
    if !rt::eq(&v_score, &v_best) { continue; }
    l253.push(v_one.clone());
    }
l253 });
    if (rt::eq(&v_best, &V::Int(0)) || !rt::eq(&V::int(rt::len(&v_winners)?), &V::Int(1))) {
        return Ok(V::None);
    }
    return Ok(rt::index(&v_winners, &V::Int(0))?);
}
static SIG__the_half_they_named: rt::Sig = rt::Sig { name: "_the_half_they_named", params: &["halves", "question"], positional: 2, vararg: false, kwarg: false };

/// True when the figure counts something other than the length of the whole job.
pub fn _a_condition(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_match = a[1].clone();
    let mut v_before = V::Undef;
    if rt::truthy(&rt::method(&rt::g(n::G_AT_A_TIME), "match", &[rt::slice(&v_sentence, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_RELATIVE_AFTER), "match", &[rt::slice(&v_sentence, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?], &[])?) {
        return Ok(V::Bool(true));
    }
    v_before = rt::slice(&v_sentence, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?;
    if (rt::truthy(&rt::method(&rt::g(n::G_IN_A_CONDITION), "search", &[v_before.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_A_BOUNDED), "search", &[v_before.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_STATE_FOR), "search", &[v_before.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_WEATHER_WINDOW), "search", &[v_before.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_IN_A_RELATIVE), "search", &[v_before.clone()], &[])?)));
}
static SIG__a_condition: rt::Sig = rt::Sig { name: "_a_condition", params: &["sentence", "match"], positional: 2, vararg: false, kwarg: false };

/// The tightest safe answer inside one sentence.
pub fn _part(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_kind = a[1].clone();
    let mut v_question = a[2].clone();
    let mut v_figure = V::Undef;
    let mut v_qualifier = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_found = V::Undef;
    let mut v_spans = V::Undef;
    let mut v_lengths = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_cut = V::Undef;
    let mut v_rates = V::Undef;
    let mut v_wanted_unit = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_same = V::Undef;
    let mut v_wanted = V::Undef;
    let mut v_options = V::Undef;
    let mut v_result = V::Undef;
    let mut v_lead_spans = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_stepped = V::Undef;
    v_figure = rt::get(&rt::g(n::G_SPANS), &v_kind)?;
    v_qualifier = rt::method(&rt::g(n::G_QUALIFIER), "search", &[v_question.clone()], &[])?;
    if rt::truthy(&v_qualifier) {
        v_clause = self::_clause_with(&[v_sentence.clone(), rt::method(&v_qualifier, "group", &[V::Int(0)], &[])?])?;
        if rt::truthy(&v_clause) {
            v_found = if rt::truthy(&v_figure) { V::list({ let mut l256: Vec<V> = Vec::new();
            for x257 in rt::iter(&rt::method(&v_figure, "finditer", &[v_clause.clone()], &[])?)? {
            let v_match = x257;
            l256.push(self::_figure(&[v_match.clone(), v_clause.clone()])?);
            }
l256 }) } else { V::list(vec![]) };
            if rt::truthy(&v_found) {
                return Ok(rt::index(&v_found, &V::Int(-1))?);
            }
            if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 49 /* \\d */).clone(), v_clause.clone()], &[])?) {
                return Ok(v_clause.clone());
            }
        }
    }
    v_spans = if rt::truthy(&v_figure) { V::list({ let mut l258: Vec<V> = Vec::new();
    for x259 in rt::iter(&rt::method(&v_figure, "finditer", &[v_sentence.clone()], &[])?)? {
    let v_match = x259;
    l258.push(self::_figure(&[v_match.clone(), v_sentence.clone()])?);
    }
l258 }) } else { V::list(vec![]) };
    if (rt::eq_str(&v_kind, "time") && rt::truthy(&v_spans) && rt::truthy(&rt::method(&rt::g(n::G_LENGTH_OF_THE_JOB), "search", &[self::flat(&[v_question.clone()])?], &[])?)) {
        v_lengths = V::list({ let mut l260: Vec<V> = Vec::new();
        for x261 in rt::iter(&rt::method(&v_figure, "finditer", &[v_sentence.clone()], &[])?)? {
        let v_match = x261;
        if !(!rt::truthy(&self::_a_frequency(&[v_sentence.clone(), rt::method(&v_match, "end", &[], &[])?, rt::method(&v_match, "start", &[], &[])?])?) && !(rt::truthy(&rt::method(&rt::g(n::G_A_MOMENT), "fullmatch", &[rt::strip(&rt::method(&v_match, "group", &[V::Int(0)], &[])?)?], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_COUNTDOWN), "search", &[self::flat(&[v_question.clone()])?], &[])?)) && !rt::truthy(&self::_a_condition(&[v_sentence.clone(), v_match.clone()])?)) { continue; }
        l260.push(self::_figure(&[v_match.clone(), v_sentence.clone()])?);
        }
l260 });
        if !rt::truthy(&v_lengths) {
            return Ok(rt::g(n::G_NO_LENGTH));
        }
        v_lead = rt::method(&rt::g(n::G_RATE_LEAD), "match", &[v_sentence.clone()], &[])?;
        if (rt::truthy(&v_lead) && rt::truthy(&rt::method(&v_figure, "search", &[rt::method(&v_lead, "group", &[V::Int(0)], &[])?], &[])?)) {
            v_cut = rt::strip(&rt::slice(&v_sentence, &rt::method(&v_lead, "end", &[], &[])?, &V::None, &V::None)?)?;
            if (rt::truthy(&v_cut) && rt::truthy(&rt::method(&v_figure, "search", &[v_cut.clone()], &[])?)) {
                v_sentence = v_cut.clone();
                v_lengths = V::list({ let mut l262: Vec<V> = Vec::new();
                for x263 in rt::iter(&rt::method(&v_figure, "finditer", &[v_sentence.clone()], &[])?)? {
                let v_match = x263;
                if !!rt::truthy(&self::_a_frequency(&[v_sentence.clone(), rt::method(&v_match, "end", &[], &[])?, rt::method(&v_match, "start", &[], &[])?])?) { continue; }
                l262.push(self::_figure(&[v_match.clone(), v_sentence.clone()])?);
                }
l262 });
            }
        }
        v_spans = v_lengths.clone();
    }
    if (rt::eq_str(&v_kind, "time") && rt::truthy(&v_spans) && !rt::truthy(&rt::method(&rt::g(n::G_LENGTH_OF_THE_JOB), "search", &[self::flat(&[v_question.clone()])?], &[])?)) {
        v_rates = V::list({ let mut l264: Vec<V> = Vec::new();
        for x265 in rt::iter(&rt::method(&v_figure, "finditer", &[v_sentence.clone()], &[])?)? {
        let v_match = x265;
        if !rt::truthy(&self::_a_frequency(&[v_sentence.clone(), rt::method(&v_match, "end", &[], &[])?, rt::method(&v_match, "start", &[], &[])?])?) { continue; }
        l264.push(self::_figure(&[v_match.clone(), v_sentence.clone()])?);
        }
l264 });
        v_lengths = V::list({ let mut l266: Vec<V> = Vec::new();
        for x267 in rt::iter(&rt::method(&v_figure, "finditer", &[v_sentence.clone()], &[])?)? {
        let v_match = x267;
        if !!rt::truthy(&self::_a_frequency(&[v_sentence.clone(), rt::method(&v_match, "end", &[], &[])?, rt::method(&v_match, "start", &[], &[])?])?) { continue; }
        l266.push(self::_figure(&[v_match.clone(), v_sentence.clone()])?);
        }
l266 });
        if (rt::truthy(&v_rates) && rt::truthy(&v_lengths)) {
            return Ok(rt::index(&v_rates, &V::Int(0))?);
        }
    }
    if !rt::truthy(&v_spans) {
        if rt::eq_str(&v_kind, "clock") {
            return Ok(V::None);
        }
        return Ok(if rt::le(&V::int(rt::len(&rt::split(&v_sentence)?)?), &V::Int(28))? { v_sentence.clone() } else { V::None });
    }
    v_wanted_unit = rt::method(&rt::g(n::G_ASKED_UNIT), "search", &[{ let o268 = v_question.clone(); if rt::truthy(&o268) { o268 } else { rt::k(K + 3 /*  */).clone() } }], &[])?;
    if (rt::eq_str(&v_kind, "time") && rt::truthy(&v_wanted_unit) && rt::gt(&V::int(rt::len(&v_spans)?), &V::Int(1))?) {
        v_unit = self::_unit_stem(&[rt::method(&v_wanted_unit, "group", &[V::Int(1)], &[])?])?;
        v_same = V::list({ let mut l269: Vec<V> = Vec::new();
        for x270 in rt::iter(&v_spans)? {
        let v_span = x270;
        if !rt::eq(&self::_unit_stem(&[rt::index(&rt::split(&v_span)?, &V::Int(-1))?])?, &v_unit) { continue; }
        l269.push(v_span.clone());
        }
l269 });
        if rt::eq(&V::int(rt::len(&v_same)?), &V::Int(1)) {
            return Ok(rt::index(&v_same, &V::Int(0))?);
        }
    }
    if rt::eq_str(&v_kind, "amount") {
        return Ok({ let o271 = self::_clause(&[v_sentence.clone(), v_question.clone()])?; if rt::truthy(&o271) { o271 } else { v_sentence.clone() } });
    }
    if rt::contains(rt::k(K + 68), &v_kind)? {
        return Ok(rt::index(&v_spans, &V::Int(0))?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_RATE), "search", &[v_question.clone()], &[])?) {
        v_wanted = V::list({ let mut l272: Vec<V> = Vec::new();
        for x273 in rt::iter(&v_spans)? {
        let v_span = x273;
        if !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 69 /* \\bper\\b|\\ba\\b */).clone(), v_span.clone(), V::Int(2)], &[])?) { continue; }
        l272.push(v_span.clone());
        }
l272 });
        if !rt::truthy(&v_wanted) {
            return Ok(V::None);
        }
        if (rt::gt(&V::int(rt::len(&v_spans)?), &V::Int(1))? && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 70 /* \\b(?:takes|so)\\b */).clone(), v_sentence.clone(), V::Int(2)], &[])?)) {
            return Ok(v_sentence.clone());
        }
        return Ok(rt::index(&v_wanted, &V::Int(0))?);
    }
    v_options = rt::b(B::re_findall, &[rt::k(K + 71 /* \\b\\d+(?:[^,.;:]{0,18}?)\\bfor\\b */).clone(), v_sentence.clone(), V::Int(2)], &[])?;
    if rt::ge(&V::int(rt::len(&v_options)?), &V::Int(2))? {
        return Ok(V::None);
    }
    if (rt::eq_str(&v_kind, "time") && rt::truthy(&rt::method(&rt::g(n::G_BEFORE), "search", &[v_question.clone()], &[])?)) {
        v_result = V::list({ let mut l274: Vec<V> = Vec::new();
        for x275 in rt::iter(&rt::method(&rt::g(n::G_RESULT), "finditer", &[v_sentence.clone()], &[])?)? {
        let v_match = x275;
        l274.push(self::_figure(&[v_match.clone(), v_sentence.clone()])?);
        }
l274 });
        if rt::truthy(&v_result) {
            return Ok(rt::index(&v_result, &V::Int(-1))?);
        }
    }
    if (rt::gt(&V::int(rt::len(&v_spans)?), &V::Int(1))? && !rt::truthy(&rt::method(&rt::g(n::G_SEQUENCE), "search", &[v_sentence.clone()], &[])?)) {
        v_lead = rt::index(&rt::b(B::re_split, &[rt::k(K + 72 /* [:,;]\\s+|\\s+-\\s+ */).clone(), rt::strip(&v_sentence)?], &[])?, &V::Int(0))?;
        v_lead_spans = V::list({ let mut l276: Vec<V> = Vec::new();
        for x277 in rt::iter(&rt::method(&rt::method(&rt::g(n::G_SPANS), "get", &[v_kind.clone(), rt::k(K + 40).clone()], &[])?, "finditer", &[v_lead.clone()], &[])?)? {
        let v_match = x277;
        l276.push(rt::method(&v_match, "group", &[V::Int(0)], &[])?);
        }
l276 });
        v_rest = V::list({ let mut l278: Vec<V> = Vec::new();
        for x279 in rt::iter(&v_spans)? {
        let v_span = x279;
        if !!rt::contains(&v_lead_spans, &v_span)? { continue; }
        l278.push(v_span.clone());
        }
l278 });
        if (rt::eq(&V::int(rt::len(&v_lead_spans)?), &V::Int(1)) && { let mut r280 = false;
        'g280: for x281 in rt::iter(&v_rest)? {
        let v_span = x281;
        if !rt::eq(&self::_measure(&[v_span.clone()])?, &self::_measure(&[rt::index(&v_lead_spans, &V::Int(0))?])?) { r280 = true; break 'g280; }
        }
r280 }) {
            return Ok(rt::index(&v_lead_spans, &V::Int(0))?);
        }
    }
    if rt::eq(&V::int(rt::len(&v_spans)?), &V::Int(1)) {
        return Ok(rt::index(&v_spans, &V::Int(0))?);
    }
    v_stepped = self::_step_time(&[v_sentence.clone(), v_question.clone(), v_figure.clone()])?;
    if rt::truthy(&v_stepped) {
        return Ok(v_stepped.clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_SEQUENCE), "search", &[v_sentence.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_WAIT), "search", &[v_question.clone()], &[])?)) {
        return Ok(rt::index(&v_spans, &V::Int(-1))?);
    }
    if (!rt::truthy(&self::_names_a_thing(&[v_question.clone()])?) && rt::truthy(&rt::method(&rt::g(n::G_CARRIES_ON), "search", &[v_question.clone()], &[])?) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 73 /* \\bper\\b */).clone(), rt::index(&v_spans, &V::Int(0))?, V::Int(2)], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_EITHER_OR), "search", &[v_sentence.clone()], &[])?)) {
        return Ok({ let o282 = self::_clause_holding(&[v_sentence.clone(), rt::index(&v_spans, &V::Int(0))?])?; if rt::truthy(&o282) { o282 } else { rt::index(&v_spans, &V::Int(0))? } });
    }
    return Ok({ let o283 = self::_clause(&[v_sentence.clone(), v_question.clone()])?; if rt::truthy(&o283) { o283 } else { v_sentence.clone() } });
}
static SIG__part: rt::Sig = rt::Sig { name: "_part", params: &["sentence", "kind", "question"], positional: 3, vararg: false, kwarg: false };

/// The step a kitchen word names, so the oven is the oven however the person says it.
pub fn _canonical(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    return Ok(if rt::contains(&rt::g(n::G_OVEN), &v_word)? { rt::k(K + 74 /* oven */).clone() } else { v_word.clone() });
}
static SIG__canonical: rt::Sig = rt::Sig { name: "_canonical", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// Whether the time that ends at `end` is how often to do something, not how long it takes.
/// "Twenty minutes a day", "5 days a week" and "three times a week" are all rates: asked how
/// long the job takes, the figure to hand back is the length in the sentence ("two or three
/// months"), and a rate handed back is a wrong answer a person plans around.
pub fn _a_frequency(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_end = a[1].clone();
    let mut v_start = a[2].clone();
    let mut v_after = V::Undef;
    v_after = rt::slice(&v_sentence, &v_end, &V::None, &V::None)?;
    if (!rt::is_none(&v_start) && rt::truthy(&rt::method(&rt::g(n::G_FREQUENCY_BEFORE), "search", &[rt::slice(&v_sentence, &V::None, &v_start, &V::None)?], &[])?)) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_FREQUENCY_AFTER), "match", &[v_after.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_FREQUENCY_AFTER_TIMES), "match", &[v_after.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_FREQUENCY_AFTER_AT_A_TIME), "match", &[v_after.clone()], &[])?))));
}
static SIG__a_frequency: rt::Sig = rt::Sig { name: "_a_frequency", params: &["sentence", "end", "start"], positional: 3, vararg: false, kwarg: false };

/// True when the question and the clause name the same step.
///
/// "parboil" is the "boil" the clause is about: the person's word has the answer's word in it,
/// so a prefix or a suffix of at least two letters is the same step ("parboil" is "boil",
/// "roasting" is "roast"), and one extra letter is a different word ("rice" is not "price",
/// "ice" is not "slice"). Two words for one step count as one word: "bake" and "in the oven"
/// are the same step, and so are "roast" and "in the oven", which is how a question about
/// baking picks the oven time out of a sentence that also gives the hob time.
pub fn _same_step(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_asked = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_mine = V::Undef;
    let mut v_theirs = V::Undef;
    let mut v_short = V::Undef;
    let mut v_long_ = V::Undef;
    if rt::meets(&V::set({ let mut t284 = rt::Set::default();
    for x285 in rt::iter(&v_asked)? {
    let v_word = x285;
    let y284 = self::_canonical(&[v_word.clone()])?;
    rt::set_put(&mut t284, y284)?;
    }
t284 }), &V::set({ let mut t286 = rt::Set::default();
    for x287 in rt::iter(&v_words)? {
    let v_word = x287;
    let y286 = self::_canonical(&[v_word.clone()])?;
    rt::set_put(&mut t286, y286)?;
    }
t286 }))? {
        return Ok(V::Bool(true));
    }
    'l289: for x288 in rt::iter(&v_asked)? {
        v_mine = x288;
        'l291: for x290 in rt::iter(&v_words)? {
            v_theirs = x290;
            let w292 = if rt::le(&V::int(rt::len(&v_mine)?), &V::int(rt::len(&v_theirs)?))? { V::tuple(vec![v_mine.clone(), v_theirs.clone()]) } else { V::tuple(vec![v_theirs.clone(), v_mine.clone()]) };
            let u292 = rt::unpack(&w292, 2)?;
            v_short = u292[0].clone();
            v_long_ = u292[1].clone();
            if (rt::ge(&V::int(rt::len(&v_short)?), &V::Int(4))? && rt::ge(&rt::sub(&V::int(rt::len(&v_long_)?), &V::int(rt::len(&v_short)?))?, &V::Int(2))? && rt::contains(&v_long_, &v_short)?) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__same_step: rt::Sig = rt::Sig { name: "_same_step", params: &["asked", "words"], positional: 2, vararg: false, kwarg: false };

/// The time in the clause about the step the question names, or None.
///
/// "12 minutes on a low simmer, then 10 minutes off the heat" gives the time for cooking and
/// the time for standing, and asking how long to cook it must not come back with the standing
/// time. The verb the question uses picks the clause. A question that names no step still never
/// wants the standing time: what it asked is how long the job takes, and waiting afterwards is
/// not the job.
pub fn _step_time(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_question = a[1].clone();
    let mut v_figure = a[2].clone();
    let mut v_asked = V::Undef;
    let mut v_pieces = V::Undef;
    let mut v_piece = V::Undef;
    let mut v_places = V::Undef;
    let mut v_named = V::Undef;
    let mut v_cooking = V::Undef;
    let mut v_waiting = V::Undef;
    let mut v_found = V::Undef;
    let mut v_words = V::Undef;
    let mut v_waiting_here = V::Undef;
    v_asked = V::set({ let mut t293 = rt::Set::default();
    for x294 in rt::iter(&self::words_of(&[v_question.clone()])?)? {
    let v_word = x294;
    if !rt::gt(&V::int(rt::len(&v_word)?), &V::Int(3))? { continue; }
    let y293 = rt::method(&v_word, "rstrip", &[rt::k(K + 16 /* s */).clone()], &[])?;
    rt::set_put(&mut t293, y293)?;
    }
t293 });
    v_pieces = V::list(vec![]);
    'l298: for x295 in { let mut l296: Vec<V> = Vec::new();
    for x297 in rt::iter(&rt::method(&rt::g(n::G_STEP), "split", &[v_sentence.clone()], &[])?)? {
    let v_one = x297;
    if !rt::truthy(&rt::strip(&v_one)?) { continue; }
    l296.push(rt::strip(&v_one)?);
    }
l296 }.into_iter() {
        v_piece = x295;
        if (rt::truthy(&v_pieces) && rt::truthy(&rt::method(&rt::g(n::G_BARE_UNIT), "match", &[v_piece.clone()], &[])?)) {
            let w299 = rt::add(&rt::add(&rt::index(&v_pieces, &V::Int(-1))?, rt::k(K + 12 /*  and  */))?, &v_piece)?;
            rt::set_index(&v_pieces, &V::Int(-1), w299)?;
        } else {
            let _ = rt::method(&v_pieces, "append", &[v_piece.clone()], &[])?;
        }
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G_SEQUENCE), "search", &[v_sentence.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_AFTER), "search", &[v_sentence.clone()], &[])?)) {
        v_places = V::set({ let mut t300 = rt::Set::default();
        for x301 in rt::iter(&v_pieces)? {
        let v_piece = x301;
        for x302 in rt::iter(&self::words_of(&[v_piece.clone()])?)? {
        let v_word = x302;
        if !rt::contains(&rt::g(n::G_WHERE), &v_word)? { continue; }
        let y300 = v_word.clone();
        rt::set_put(&mut t300, y300)?;
        }
        }
t300 });
        if rt::lt(&V::int(rt::len(&v_places)?), &V::Int(2))? {
            return Ok(V::None);
        }
    }
    if rt::lt(&V::int(rt::len(&v_pieces)?), &V::Int(2))? {
        return Ok(V::None);
    }
    let p303_0 = V::list(vec![]);
    let p303_1 = V::list(vec![]);
    let p303_2 = V::list(vec![]);
    v_named = p303_0;
    v_cooking = p303_1;
    v_waiting = p303_2;
    'l305: for x304 in rt::iter(&v_pieces)? {
        v_piece = x304;
        v_found = if rt::truthy(&v_figure) { V::list({ let mut l306: Vec<V> = Vec::new();
        for x307 in rt::iter(&rt::method(&v_figure, "finditer", &[v_piece.clone()], &[])?)? {
        let v_match = x307;
        l306.push(self::_figure(&[v_match.clone(), v_piece.clone()])?);
        }
l306 }) } else { V::list(vec![]) };
        if !rt::truthy(&v_found) {
            continue 'l305;
        }
        if rt::truthy(&rt::method(&rt::g(n::G_KEEPS), "search", &[v_piece.clone()], &[])?) {
            continue 'l305;
        }
        v_words = V::set({ let mut t308 = rt::Set::default();
        for x309 in rt::iter(&self::words_of(&[v_piece.clone()])?)? {
        let v_word = x309;
        if !rt::gt(&V::int(rt::len(&v_word)?), &V::Int(3))? { continue; }
        let y308 = rt::method(&v_word, "rstrip", &[rt::k(K + 16 /* s */).clone()], &[])?;
        rt::set_put(&mut t308, y308)?;
        }
t308 });
        v_waiting_here = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_AFTER), "search", &[v_piece.clone()], &[])?));
        let _ = rt::method(&if rt::truthy(&v_waiting_here) { v_waiting.clone() } else { v_cooking.clone() }, "append", &[rt::index(&v_found, &V::Int(-1))?], &[])?;
        if (rt::truthy(&self::_same_step(&[v_asked.clone(), v_words.clone()])?) && !(rt::truthy(&v_waiting_here) && !rt::truthy(&rt::method(&rt::g(n::G_WAIT), "search", &[v_question.clone()], &[])?))) {
            let _ = rt::method(&v_named, "append", &[rt::index(&v_found, &V::Int(-1))?], &[])?;
        }
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G_SEQUENCE), "search", &[v_sentence.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_AFTER), "search", &[v_sentence.clone()], &[])?) || rt::truthy(&v_named)) {
        return Ok(V::None);
    }
    if rt::truthy(&v_asked) {
        if rt::eq(&V::int(rt::len(&v_named)?), &V::Int(1)) {
            return Ok(rt::index(&v_named, &V::Int(0))?);
        }
        if rt::truthy(&v_named) {
            return Ok(V::None);
        }
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_WAIT), "search", &[v_question.clone()], &[])?) && rt::truthy(&v_waiting)) {
        return Ok(rt::index(&v_waiting, &V::Int(-1))?);
    }
    if rt::gt(&V::int(rt::len(&rt::b(B::set, &[v_cooking.clone()], &[])?)?), &V::Int(1))? {
        return Ok(V::None);
    }
    if rt::truthy(&v_cooking) {
        return Ok(rt::index(&v_cooking, &V::Int(-1))?);
    }
    return Ok(if rt::truthy(&v_waiting) { rt::index(&v_waiting, &V::Int(-1))? } else { V::None });
}
static SIG__step_time: rt::Sig = rt::Sig { name: "_step_time", params: &["sentence", "question", "figure"], positional: 3, vararg: false, kwarg: false };

/// The text with each aside replaced by a placeholder, and the asides, to put back.
pub fn _aside_held(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_kept = V::Undef;
    let mut v_hide = V::Undef;
    v_kept = V::list(vec![]);
    v_hide = { static SIG: rt::Sig = rt::Sig { name: "hide", params: &["match"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_kept = v_kept.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_match = a[0].clone();
    let _ = rt::method(&v_kept, "append", &[rt::strip(&rt::method(&v_match, "group", &[V::Int(0)], &[])?)?], &[])?;
    return Ok(rt::rem(rt::k(K + 75 /*  \u{1}%d\u{1}  */), &rt::sub(&V::int(rt::len(&v_kept)?), &V::Int(1))?)?);
}) };
    return Ok(V::tuple(vec![rt::method(&rt::g(n::G_ASIDE_ON), "sub", &[v_hide.clone(), rt::str(&{ let o310 = v_text.clone(); if rt::truthy(&o310) { o310 } else { rt::k(K + 3 /*  */).clone() } })], &[])?, v_kept.clone()]));
}
static SIG__aside_held: rt::Sig = rt::Sig { name: "_aside_held", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn _aside_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_piece = a[0].clone();
    let mut v_kept = a[1].clone();
    return Ok(rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::method(&rt::g(n::G_HELD), "sub", &[{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["match"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_kept = v_kept.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_match = a[0].clone();
    Ok(rt::index(&v_kept, &rt::b(B::int, &[rt::method(&v_match, "group", &[V::Int(1)], &[])?], &[])?)?)
}) }, v_piece.clone()], &[])?)?], &[])?);
}
static SIG__aside_back: rt::Sig = rt::Sig { name: "_aside_back", params: &["piece", "kept"], positional: 2, vararg: false, kwarg: false };

/// The pieces of `text` cut at the separators in `pattern` that are not inside an aside.
///
/// Every reader that narrows an answer to one of its clauses cuts the sentence at a comma, a
/// semicolon or a conjunction, and they all took a dash aside apart the same way. The cut is
/// shared so the aside is kept whole by all of them, in the words it was written in.
pub fn clauses(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_pattern = a[1].clone();
    return Ok(rt::index(&self::clauses_bare(&[v_text.clone(), v_pattern.clone()])?, &V::Int(0))?);
}
static SIG_clauses: rt::Sig = rt::Sig { name: "clauses", params: &["text", "pattern"], positional: 2, vararg: false, kwarg: false };

/// The pieces of `clauses()`, and the same pieces with their asides left out.
///
/// The bare form is what a piece is *about*: a remark between two dashes says something about
/// the clause, it is not what the clause is about ("a complete cat food - wet, or wet with a
/// little dry - and weigh the day's portion" is about feeding wet, and the aside mentions dry
/// without giving an amount for it). Reading the words of a piece without its asides keeps a
/// question about the aside's own word ("how much dry food?") from settling on the piece that
/// only mentions it, and the answer falls back to the whole sentence instead.
pub fn clauses_bare(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_pattern = a[1].clone();
    let mut v_held = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_pieces = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_piece = V::Undef;
    let mut v_dressed = V::Undef;
    let w311 = self::_aside_held(&[v_text.clone()])?;
    let u311 = rt::unpack(&w311, 2)?;
    v_held = u311[0].clone();
    v_kept = u311[1].clone();
    let p312_0 = V::list(vec![]);
    let p312_1 = V::list(vec![]);
    v_pieces = p312_0;
    v_bare = p312_1;
    'l314: for x313 in rt::iter(&self::pieces_of(&[v_held.clone(), v_pattern.clone()])?)? {
        v_piece = x313;
        v_dressed = rt::method(&self::_aside_back(&[v_piece.clone(), v_kept.clone()])?, "strip", &[rt::k(K + 5 /*  ,;: */).clone()], &[])?;
        if !rt::truthy(&v_dressed) {
            continue 'l314;
        }
        let _ = rt::method(&v_pieces, "append", &[v_dressed.clone()], &[])?;
        let _ = rt::method(&v_bare, "append", &[rt::method(&rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::method(&rt::g(n::G_HELD), "sub", &[rt::k(K + 1 /*   */).clone(), v_piece.clone()], &[])?)?], &[])?, "strip", &[rt::k(K + 5 /*  ,;: */).clone()], &[])?], &[])?;
    }
    return Ok(V::tuple(vec![v_pieces.clone(), v_bare.clone()]));
}
static SIG_clauses_bare: rt::Sig = rt::Sig { name: "clauses_bare", params: &["text", "pattern"], positional: 2, vararg: false, kwarg: false };

/// The clause that shares the most words with the question, when that is a real narrowing.
pub fn _clause(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_question = a[1].clone();
    let mut v_wanted = V::Undef;
    let mut v_pieces = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_scores = V::Undef;
    let mut v_best = V::Undef;
    let mut v_piece = V::Undef;
    v_wanted = rt::b(B::set, &[self::words_of(&[v_question.clone()])?], &[])?;
    if !rt::truthy(&v_wanted) {
        return Ok(V::None);
    }
    let w315 = self::clauses_bare(&[v_text.clone(), rt::g(n::G_CLAUSE_BREAK)])?;
    let u315 = rt::unpack(&w315, 2)?;
    v_pieces = u315[0].clone();
    v_bare = u315[1].clone();
    if rt::lt(&V::int(rt::len(&v_pieces)?), &V::Int(2))? {
        return Ok(V::None);
    }
    v_scores = V::list({ let mut l316: Vec<V> = Vec::new();
    for x317 in rt::iter(&v_bare)? {
    let v_piece = x317;
    l316.push(V::int(rt::len(&rt::method(&v_wanted, "intersection", &[self::words_of(&[v_piece.clone()])?], &[])?)?));
    }
l316 });
    v_best = rt::b(B::max, &[v_scores.clone()], &[])?;
    if (rt::truthy(&v_best) && rt::eq(&rt::method(&v_scores, "count", &[v_best.clone()], &[])?, &V::Int(1))) {
        v_piece = rt::index(&v_pieces, &rt::method(&v_scores, "index", &[v_best.clone()], &[])?)?;
        return Ok(if rt::truthy(&rt::method(&rt::g(n::G_LEANING), "match", &[v_piece.clone()], &[])?) { V::None } else { v_piece.clone() });
    }
    return Ok(V::None);
}
static SIG__clause: rt::Sig = rt::Sig { name: "_clause", params: &["text", "question"], positional: 2, vararg: false, kwarg: false };

/// The clause of `text` that says `word`, when it says it in exactly one.
pub fn _clause_with(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_word = a[1].clone();
    let mut v_pieces = V::Undef;
    let mut v_hits = V::Undef;
    v_pieces = self::clauses(&[v_text.clone(), rt::g(n::G_CLAUSE_BREAK_COLON)])?;
    v_hits = V::list({ let mut l318: Vec<V> = Vec::new();
    for x319 in rt::iter(&v_pieces)? {
    let v_piece = x319;
    if !rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 46 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 46 /* \\b */))?, v_piece.clone(), V::Int(2)], &[])?) { continue; }
    l318.push(v_piece.clone());
    }
l318 });
    return Ok(if rt::eq(&V::int(rt::len(&v_hits)?), &V::Int(1)) { rt::index(&v_hits, &V::Int(0))? } else { V::None });
}
static SIG__clause_with: rt::Sig = rt::Sig { name: "_clause_with", params: &["text", "word"], positional: 2, vararg: false, kwarg: false };

/// The one clause of the sentence that carries this figure, when one clause carries it alone.
///
/// "Raw chicken keeps 1 to 2 days in the fridge, on the bottom shelf, and cooked chicken 3 days"
/// gives a figure per food, so the figure on its own - "1 to 2 days." - is read as the answer for
/// whichever food the person has. The clause keeps the subject with the number: "Raw chicken
/// keeps 1 to 2 days in the fridge."
pub fn _clause_holding(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_span = a[1].clone();
    let mut v_pieces = V::Undef;
    let mut v_hits = V::Undef;
    v_pieces = V::list({ let mut l320: Vec<V> = Vec::new();
    for x321 in rt::iter(&self::pieces_of(&[v_text.clone(), rt::g(n::G_CLAUSE_BREAK_COLON)])?)? {
    let v_piece = x321;
    if !(rt::truthy(&v_piece) && rt::truthy(&rt::strip(&v_piece)?)) { continue; }
    l320.push(rt::strip(&v_piece)?);
    }
l320 });
    v_hits = V::list({ let mut l322: Vec<V> = Vec::new();
    for x323 in rt::iter(&v_pieces)? {
    let v_piece = x323;
    if !rt::contains(&v_piece, &v_span)? { continue; }
    l322.push(v_piece.clone());
    }
l322 });
    return Ok(if rt::eq(&V::int(rt::len(&v_hits)?), &V::Int(1)) { rt::index(&v_hits, &V::Int(0))? } else { V::None });
}
static SIG__clause_holding: rt::Sig = rt::Sig { name: "_clause_holding", params: &["text", "span"], positional: 2, vararg: false, kwarg: false };

/// The content words of `text`, without fillers or plurals.
pub fn words_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_word = V::Undef;
    v_found = V::list(vec![]);
    'l325: for x324 in rt::iter(&rt::method(&rt::g(n::G_WORD), "findall", &[self::flat(&[v_text.clone()])?], &[])?)? {
        v_word = x324;
        v_word = rt::method(&v_word, "strip", &[rt::k(K + 76 /* ' */).clone()], &[])?;
        if (!rt::truthy(&v_word) || rt::contains(&rt::g(n::G_EMPTY), &v_word)?) {
            continue 'l325;
        }
        if (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(3))? && rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 16 /* s */).clone()], &[])?) && !rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 52 /* ss */).clone()], &[])?)) {
            v_word = rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?;
        }
        if !rt::contains(&v_found, &v_word)? {
            let _ = rt::method(&v_found, "append", &[v_word.clone()], &[])?;
        }
    }
    return Ok(v_found.clone());
}
static SIG_words_of: rt::Sig = rt::Sig { name: "words_of", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn flat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o326 = v_text.clone(); if rt::truthy(&o326) { o326 } else { rt::k(K + 3 /*  */).clone() } }))?)?], &[])?);
}
static SIG_flat: rt::Sig = rt::Sig { name: "flat", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// One clean line: no trailing comma, no lowercase start, no double spaces.
pub fn tidy(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    if !rt::isa(&v_text, &[B::str]) {
        return Ok(V::None);
    }
    v_text = rt::method(&rt::strip(&rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&v_text)?], &[])?)?, "rstrip", &[rt::k(K + 77 /* ,;: */).clone()], &[])?;
    if !rt::truthy(&v_text) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::index(&v_text, &V::Int(0))?, "islower", &[], &[])?) {
        v_text = rt::add(&rt::method(&rt::index(&v_text, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_text, &V::Int(1), &V::None, &V::None)?)?;
    }
    if !rt::truthy(&rt::method(&v_text, "endswith", &[rt::k(K + 78).clone()], &[])?) {
        let z327 = rt::k(K + 30 /* . */).clone();
        rt::iadd(&mut v_text, &z327)?;
    }
    return Ok(v_text.clone());
}
static SIG_tidy: rt::Sig = rt::Sig { name: "tidy", params: &["text"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_PLACE, rt::pattern(rt::k(K + 79), &V::Int(2))?);
    rt::gset(n::G_COOKS, rt::pattern(rt::k(K + 80), &V::Int(2))?);
    rt::gset(n::G_URGENT, rt::pattern(rt::k(K + 81), &V::Int(2))?);
    rt::gset(n::G_ASKS, V::tuple(vec![V::tuple(vec![rt::k(K + 10 /* money */).clone(), rt::pattern(rt::k(K + 82), &V::Int(0))?]), V::tuple(vec![rt::k(K + 10 /* money */).clone(), rt::pattern(rt::k(K + 83), &V::Int(0))?]), V::tuple(vec![rt::k(K + 84 /* pressure */).clone(), rt::pattern(rt::k(K + 85), &V::Int(0))?]), V::tuple(vec![rt::k(K + 86 /* distance */).clone(), rt::pattern(rt::k(K + 87 /* \\bhow far\\b|\\bhow many (?:miles|km|kilometres|kilometers)\\b */), &V::Int(0))?]), V::tuple(vec![rt::k(K + 66 /* clock */).clone(), rt::pattern(rt::k(K + 88 /* \\bwhat time\\b|\\bat what time\\b|\\bwhat(?:'s| is) the time\\b */), &V::Int(0))?]), V::tuple(vec![rt::k(K + 21 /* time */).clone(), rt::pattern(rt::k(K + 89), &V::Int(0))?]), V::tuple(vec![rt::k(K + 90 /* heat */).clone(), rt::pattern(rt::k(K + 91), &V::Int(0))?]), V::tuple(vec![rt::k(K + 67 /* amount */).clone(), rt::pattern(rt::k(K + 92), &V::Int(0))?]), V::tuple(vec![rt::k(K + 93 /* order */).clone(), rt::pattern(rt::k(K + 94), &V::Int(0))?]), V::tuple(vec![rt::k(K + 22 /* cause */).clone(), rt::pattern(rt::k(K + 95), &V::Int(0))?]), V::tuple(vec![rt::k(K + 8 /* remedy */).clone(), rt::pattern(rt::k(K + 96), &V::Int(0))?]), V::tuple(vec![rt::k(K + 9 /* date */).clone(), rt::pattern(rt::k(K + 97), &V::Int(0))?])]));
    rt::gset(n::G_DONENESS, rt::pattern(rt::k(K + 98), &V::Int(0))?);
    rt::gset(n::G_ASKS_THE_DATE_ITSELF, rt::pattern(rt::k(K + 99 /* \\b(?:what|which)\\s+(?:year|date)\\b|\\bhow long ago\\b */), &V::Int(0))?);
    rt::gset(n::G_A_LENGTH, rt::pattern(rt::k(K + 100), &V::Int(2))?);
    rt::gset(n::G_LENGTH_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 101))?], &[])?);
    rt::gset(n::G_LENGTH_NAMED_DAYS, rt::b(B::frozenset, &[rt::k(K + 102).clone()], &[])?);
    rt::gset(n::G_only_a_length, rt::def(&SIG_only_a_length, vec![], self::only_a_length));
    rt::gset(n::G_NOT_RELATIVE, rt::k(K + 103 /* (?!\\s+(?:less|more|earlier|later|longer|shorter)\\b) */).clone());
    rt::gset(n::G_SPAN_FILLER, rt::k(K + 104 /* \\s+(?:(?:full|whole|solid|clear)\\s+)? */).clone());
    rt::gset(n::G_CLOCK, rt::pattern(rt::k(K + 105), &V::Int(2))?);
    rt::gset(n::G_CAUSE, rt::pattern(rt::k(K + 106), &V::Int(2))?);
    rt::gset(n::G_REMEDY, rt::pattern(rt::k(K + 107), &V::Int(2))?);
    rt::gset(n::G_SYMPTOM, rt::pattern(rt::k(K + 108), &V::Int(2))?);
    rt::gset(n::G_REMEDY_CUT, rt::pattern(rt::k(K + 109 /* \\s*[,;:]\\s* */), &V::Int(0))?);
    rt::gset(n::G_REMEDY_JOINER, rt::pattern(rt::k(K + 110 /* ^(?:and|but|so|then|plus|also|or|instead)\\s+ */), &V::Int(2))?);
    rt::gset(n::G__the_remedy_in, rt::def(&SIG__the_remedy_in, vec![], self::_the_remedy_in));
    rt::gset(n::G_carries, rt::def(&SIG_carries, vec![], self::carries));
    rt::gset(n::G_MONTHS_LONG, rt::k(K + 111).clone());
    rt::gset(n::G_WEEKDAY_OR_CLOCK, rt::k(K + 112).clone());
    rt::gset(n::G_DAY_OR_YEAR, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 113), &rt::g_checked(n::G_MONTHS_LONG, "MONTHS_LONG")?)?, rt::k(K + 114 /* \\b|\\b */))?, &rt::g_checked(n::G_MONTHS_LONG, "MONTHS_LONG")?)?, rt::k(K + 115 /* \\s+\\d{1,2}(?:st|nd|rd|th)?\\b */))?, &rt::g_checked(n::G_WEEKDAY_OR_CLOCK, "WEEKDAY_OR_CLOCK")?)?, &V::Int(2))?);
    rt::gset(n::G_DATED_STRONG, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 116), &rt::g_checked(n::G_MONTHS_LONG, "MONTHS_LONG")?)?, rt::k(K + 114 /* \\b|\\b */))?, &rt::g_checked(n::G_MONTHS_LONG, "MONTHS_LONG")?)?, rt::k(K + 115 /* \\s+\\d{1,2}(?:st|nd|rd|th)?\\b */))?, &rt::g_checked(n::G_WEEKDAY_OR_CLOCK, "WEEKDAY_OR_CLOCK")?)?, &V::Int(2))?);
    rt::gset(n::G_has_a_date, rt::def(&SIG_has_a_date, vec![], self::has_a_date));
    rt::gset(n::G_FULL_LENGTH, rt::k(K + 117).clone());
    rt::gset(n::G_AMOUNT_UNIT, rt::k(K + 118).clone());
    rt::gset(n::G_SIGNALS, { let mut d328 = rt::Dict::default();
rt::dict_put(&mut d328, rt::k(K + 10 /* money */).clone(), rt::pattern(rt::k(K + 119 /* £\\s?\\d|\\b\\d[\\d,.]*\\s*(?:pounds?|quid|euros?|dollars?)\\b */), &V::Int(2))?)?;
rt::dict_put(&mut d328, rt::k(K + 86 /* distance */).clone(), rt::pattern(rt::k(K + 120 /* \\b\\d+(?:\\.\\d+)?\\s*(?:m|km|metres?|meters?|miles?|mi)\\b */), &V::Int(2))?)?;
rt::dict_put(&mut d328, rt::k(K + 84 /* pressure */).clone(), rt::pattern(rt::k(K + 121 /* \\b\\d+(?:\\.\\d+)?\\s*(?:bar|psi)\\b */), &V::Int(2))?)?;
rt::dict_put(&mut d328, rt::k(K + 66 /* clock */).clone(), rt::g_checked(n::G_CLOCK, "CLOCK")?)?;
rt::dict_put(&mut d328, rt::k(K + 21 /* time */).clone(), rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 122 /* \\b\\d+(?:\\.\\d+)?(?:\\s*(?:-|to|–|and)\\s*\\d+(?:\\.\\d+)?)? */), &rt::g_checked(n::G_SPAN_FILLER, "SPAN_FILLER")?)?, rt::k(K + 123))?, &rt::g_checked(n::G_NOT_RELATIVE, "NOT_RELATIVE")?)?, rt::k(K + 124))?, &rt::g_checked(n::G_SPAN_FILLER, "SPAN_FILLER")?)?, rt::k(K + 123))?, &rt::g_checked(n::G_NOT_RELATIVE, "NOT_RELATIVE")?)?, rt::k(K + 125))?, &rt::g_checked(n::G_NOT_RELATIVE, "NOT_RELATIVE")?)?, rt::k(K + 126))?, &rt::g_checked(n::G_NOT_RELATIVE, "NOT_RELATIVE")?)?, rt::k(K + 127 /* |\\bhalf\\s+an?\\s+(?:hour|minute|second)\\b */))?, &rt::g_checked(n::G_NOT_RELATIVE, "NOT_RELATIVE")?)?, rt::k(K + 128))?, &rt::g_checked(n::G_NOT_RELATIVE, "NOT_RELATIVE")?)?, rt::k(K + 129))?, &rt::g_checked(n::G_NOT_RELATIVE, "NOT_RELATIVE")?)?, rt::k(K + 130 /* |\\b\\d+\\s*hours?\\s*\\d+\\b */))?, &rt::g_checked(n::G_NOT_RELATIVE, "NOT_RELATIVE")?)?, rt::k(K + 131 /* |\\b */))?, &rt::g_checked(n::G_FULL_LENGTH, "FULL_LENGTH")?)?, &rt::g_checked(n::G_NOT_RELATIVE, "NOT_RELATIVE")?)?, &V::Int(2))?)?;
rt::dict_put(&mut d328, rt::k(K + 90 /* heat */).clone(), rt::pattern(rt::k(K + 132), &V::Int(2))?)?;
rt::dict_put(&mut d328, rt::k(K + 67 /* amount */).clone(), rt::pattern(&rt::add(&rt::add(rt::k(K + 133 /* \\b\\d+(?:\\.\\d+)?\\s*(?: */), &rt::g_checked(n::G_AMOUNT_UNIT, "AMOUNT_UNIT")?)?, rt::k(K + 134 /* )\\b */))?, &V::Int(2))?)?;
rt::dict_put(&mut d328, rt::k(K + 93 /* order */).clone(), rt::pattern(rt::k(K + 135 /* \\b(?:before|after|first|last|ahead|in advance)\\b */), &V::Int(2))?)?;
rt::dict_put(&mut d328, rt::k(K + 9 /* date */).clone(), rt::g_checked(n::G_DAY_OR_YEAR, "DAY_OR_YEAR")?)?;
V::dict(d328) });
    rt::gset(n::G_SPANS, { let mut d329 = rt::Dict::default();
rt::dict_put(&mut d329, rt::k(K + 10 /* money */).clone(), rt::pattern(rt::k(K + 136), &V::Int(2))?)?;
rt::dict_put(&mut d329, rt::k(K + 86 /* distance */).clone(), rt::pattern(rt::k(K + 120 /* \\b\\d+(?:\\.\\d+)?\\s*(?:m|km|metres?|meters?|miles?|mi)\\b */), &V::Int(2))?)?;
rt::dict_put(&mut d329, rt::k(K + 84 /* pressure */).clone(), rt::pattern(rt::k(K + 137), &V::Int(2))?)?;
rt::dict_put(&mut d329, rt::k(K + 66 /* clock */).clone(), rt::g_checked(n::G_CLOCK, "CLOCK")?)?;
rt::dict_put(&mut d329, rt::k(K + 21 /* time */).clone(), rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 138), &rt::g_checked(n::G_NOT_RELATIVE, "NOT_RELATIVE")?)?, rt::k(K + 139))?, &rt::g_checked(n::G_NOT_RELATIVE, "NOT_RELATIVE")?)?, rt::k(K + 140))?, &rt::g_checked(n::G_NOT_RELATIVE, "NOT_RELATIVE")?)?, rt::k(K + 141))?, &rt::g_checked(n::G_NOT_RELATIVE, "NOT_RELATIVE")?)?, rt::k(K + 127 /* |\\bhalf\\s+an?\\s+(?:hour|minute|second)\\b */))?, &rt::g_checked(n::G_NOT_RELATIVE, "NOT_RELATIVE")?)?, rt::k(K + 142 /* |\\b(?:an|one|half an) hour\\b */))?, &rt::g_checked(n::G_NOT_RELATIVE, "NOT_RELATIVE")?)?, rt::k(K + 143))?, &rt::g_checked(n::G_NOT_RELATIVE, "NOT_RELATIVE")?)?, rt::k(K + 144 /* |\\b(?:a couple of|a few)\\s+(?:weeks?|months?|years?)\\b */))?, &rt::g_checked(n::G_NOT_RELATIVE, "NOT_RELATIVE")?)?, rt::k(K + 145))?, &rt::g_checked(n::G_NOT_RELATIVE, "NOT_RELATIVE")?)?, rt::k(K + 129))?, &rt::g_checked(n::G_NOT_RELATIVE, "NOT_RELATIVE")?)?, rt::k(K + 131 /* |\\b */))?, &rt::g_checked(n::G_FULL_LENGTH, "FULL_LENGTH")?)?, &rt::g_checked(n::G_NOT_RELATIVE, "NOT_RELATIVE")?)?, &V::Int(2))?)?;
rt::dict_put(&mut d329, rt::k(K + 90 /* heat */).clone(), rt::pattern(rt::k(K + 146), &V::Int(2))?)?;
rt::dict_put(&mut d329, rt::k(K + 67 /* amount */).clone(), rt::pattern(&rt::add(&rt::add(rt::k(K + 133 /* \\b\\d+(?:\\.\\d+)?\\s*(?: */), &rt::g_checked(n::G_AMOUNT_UNIT, "AMOUNT_UNIT")?)?, rt::k(K + 134 /* )\\b */))?, &V::Int(2))?)?;
rt::dict_put(&mut d329, rt::k(K + 22 /* cause */).clone(), rt::g_checked(n::G_CAUSE, "CAUSE")?)?;
rt::dict_put(&mut d329, rt::k(K + 9 /* date */).clone(), rt::g_checked(n::G_DAY_OR_YEAR, "DAY_OR_YEAR")?)?;
V::dict(d329) });
    rt::gset(n::G_RATE, rt::pattern(rt::k(K + 147), &V::Int(2))?);
    rt::gset(n::G_FREQUENCY_AFTER, rt::pattern(rt::k(K + 148), &V::Int(2))?);
    rt::gset(n::G_FREQUENCY_AFTER_TIMES, rt::pattern(rt::k(K + 149 /* ^\\s*times\\b */), &V::Int(2))?);
    rt::gset(n::G_FREQUENCY_BEFORE, rt::pattern(rt::k(K + 150 /* \\b(?:every|each|once\\s+every|once\\s+in)\\s*$ */), &V::Int(2))?);
    rt::gset(n::G_FREQUENCY_AFTER_AT_A_TIME, rt::pattern(rt::k(K + 151 /* ^\\s*at\\s+a\\s+time\\b */), &V::Int(2))?);
    rt::gset(n::G_LENGTH_OF_THE_JOB, rt::pattern(rt::k(K + 152), &V::Int(2))?);
    rt::gset(n::G__NoLength, V::Class(&CLASS__NoLength));
    rt::gset(n::G_NO_LENGTH, rt::call(&rt::g_checked(n::G__NoLength, "_NoLength")?, &[], &[])?);
    rt::gset(n::G_A_COUNTDOWN, rt::pattern(rt::k(K + 153 /* \\bhow long (?:until|before|till|til)\\b */), &V::Int(2))?);
    rt::gset(n::G_A_MOMENT, rt::pattern(rt::k(K + 154), &V::Int(2))?);
    rt::gset(n::G_RATE_LEAD, rt::pattern(rt::k(K + 155 /* ^\\s*(?:with|at|on|after|using|in)\\b[^,;:]{0,60},\\s* */), &V::Int(2))?);
    rt::gset(n::G_A_SET_OF_STEPS, rt::pattern(rt::k(K + 156), &V::Int(2))?);
    rt::gset(n::G_SEQUENCE, rt::pattern(rt::k(K + 157 /* \\b(?:then|next|after that|finally|lastly|plus|followed by)\\b */), &V::Int(2))?);
    rt::gset(n::G_WAIT, rt::pattern(rt::k(K + 158), &V::Int(2))?);
    rt::gset(n::G_STEP, rt::pattern(rt::k(K + 159), &V::Int(2))?);
    rt::gset(n::G_AFTER, rt::pattern(rt::k(K + 160), &V::Int(2))?);
    rt::gset(n::G_OVEN, rt::b(B::frozenset, &[rt::k(K + 161).clone()], &[])?);
    rt::gset(n::G_WHERE, rt::b(B::frozenset, &[rt::split(rt::k(K + 162))?], &[])?);
    rt::gset(n::G_BEFORE, rt::pattern(rt::k(K + 163 /* \\b(?:before|until|till|til|by the time)\\b */), &V::Int(2))?);
    rt::gset(n::G_RESULT, rt::pattern(rt::k(K + 164), &V::Int(2))?);
    rt::gset(n::G_BARE_UNIT, rt::pattern(rt::k(K + 165), &V::Int(2))?);
    rt::gset(n::G_KEEPS, rt::pattern(rt::k(K + 166), &V::Int(2))?);
    rt::gset(n::G_QUALIFIER_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 167))?], &[])?);
    rt::gset(n::G_QUALIFIER, rt::pattern(&rt::add(&rt::add(rt::k(K + 168 /* \\b(?: */), &rt::method(rt::k(K + 64 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_QUALIFIER_WORDS, "QUALIFIER_WORDS")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?)?, rt::k(K + 134 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G_QUALIFIER_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 169))?], &[])?);
    rt::gset(n::G_SENTENCE, rt::pattern(rt::k(K + 14 /* (?<=[.!?])\\s+ */), &V::Int(0))?);
    rt::gset(n::G_NUM_RANGE, rt::pattern(rt::k(K + 170 /* \\b(?:between\\s+)?-?\\d+(?:\\.\\d+)?\\s+and\\s+-?\\d+(?:\\.\\d+)? */), &V::Int(2))?);
    rt::gset(n::G_RANGE_JOIN, rt::k(K + 171 /* \u{0} */).clone());
    rt::gset(n::G_THOUSANDS, rt::pattern(rt::k(K + 172 /* (?<=\\d),(?=\\d{3}(?:\\D|$)) */), &V::Int(0))?);
    rt::gset(n::G_THOUSANDS_JOIN, rt::k(K + 173 /* \u{2} */).clone());
    rt::gset(n::G_pieces_of, rt::def(&SIG_pieces_of, vec![], self::pieces_of));
    rt::gset(n::G_WORD, rt::pattern(rt::k(K + 174 /* [a-z0-9']+ */), &V::Int(0))?);
    rt::gset(n::G_EMPTY, rt::b(B::frozenset, &[rt::split(rt::k(K + 175))?], &[])?);
    rt::gset(n::G_SAME, V::dict(rt::Dict::default()));
    rt::gset(n::G__same, rt::def(&SIG__same, vec![], self::_same));
    let _ = self::_same(&[rt::k(K + 176 /* crisp crispy crunchy crackling */).clone()])?;
    let _ = self::_same(&[rt::k(K + 177 /* soft tender mushy soggy */).clone()])?;
    let _ = self::_same(&[rt::k(K + 178 /* juicy moist */).clone()])?;
    let _ = self::_same(&[rt::k(K + 179 /* hot warm */).clone()])?;
    let _ = self::_same(&[rt::k(K + 180 /* cold chilled cool */).clone()])?;
    let _ = self::_same(&[rt::k(K + 181 /* quick fast quickest speedy faster */).clone()])?;
    let _ = self::_same(&[rt::k(K + 182 /* cheap cheaper cheapest budget affordable saving */).clone()])?;
    let _ = self::_same(&[rt::k(K + 183 /* expensive pricey costly */).clone()])?;
    let _ = self::_same(&[rt::k(K + 184 /* big large huge bigger */).clone()])?;
    let _ = self::_same(&[rt::k(K + 185 /* small little tiny smaller */).clone()])?;
    let _ = self::_same(&[rt::k(K + 186 /* leave left leaving leaves */).clone()])?;
    rt::gset(n::G_OPTION, rt::pattern(rt::k(K + 187 /* ^\\s*(?:and|what about|for)\\b */), &V::Int(2))?);
    rt::gset(n::G_NOT_OPTION, rt::pattern(rt::k(K + 188), &V::Int(2))?);
    rt::gset(n::G_FOLLOW_UP, rt::pattern(rt::k(K + 189), &V::Int(0))?);
    rt::gset(n::G_UNIT, rt::pattern(rt::k(K + 190), &V::Int(2))?);
    rt::gset(n::G_NAMING_IGNORE, rt::b(B::frozenset, &[rt::split(rt::k(K + 191))?], &[])?);
    rt::gset(n::G_BARE_RANGE, rt::pattern(rt::k(K + 192 /* \\d(?:[\\d.,]*\\d)?\\s*(?:-|to|and|–)\\s*\\d(?:[\\d.,]*\\d)?\\s*$ */), &V::Int(0))?);
    rt::gset(n::G_ASKS_ABOUT_IT, rt::pattern(rt::k(K + 193), &V::Int(0))?);
    rt::gset(n::G_ASKING_ONLY, rt::b(B::frozenset, &[rt::split(rt::k(K + 194))?], &[])?);
    rt::gset(n::G_YES_NO, rt::pattern(rt::k(K + 195), &V::Int(0))?);
    rt::gset(n::G_STEP_VERB, rt::pattern(rt::k(K + 196), &V::Int(2))?);
    rt::gset(n::G_step_word, rt::def(&SIG_step_word, vec![], self::step_word));
    rt::gset(n::G_kind_of, rt::def(&SIG_kind_of, vec![], self::kind_of));
    rt::gset(n::G_asks_a_part, rt::def(&SIG_asks_a_part, vec![], self::asks_a_part));
    rt::gset(n::G__named_follow_up, rt::def(&SIG__named_follow_up, vec![], self::_named_follow_up));
    rt::gset(n::G__COUNTED_UNIT, rt::pattern(rt::k(K + 197), &V::Int(2))?);
    rt::gset(n::G__gives_a_figure_in, rt::def(&SIG__gives_a_figure_in, vec![], self::_gives_a_figure_in));
    rt::gset(n::G_CLAUSE_BREAK, rt::pattern(rt::k(K + 198 /* ;\\s+|,\\s+(?:and|but|so)\\s+|,\\s+ */), &V::Int(2))?);
    rt::gset(n::G__the_clause_in_the_unit, rt::def(&SIG__the_clause_in_the_unit, vec![], self::_the_clause_in_the_unit));
    rt::gset(n::G__the_sentence_in_the_unit, rt::def(&SIG__the_sentence_in_the_unit, vec![], self::_the_sentence_in_the_unit));
    rt::gset(n::G_part_in_the_unit, rt::def(&SIG_part_in_the_unit, vec![], self::part_in_the_unit));
    rt::gset(n::G_PAPERWORK, rt::pattern(rt::k(K + 199), &V::Int(0))?);
    rt::gset(n::G_A_VALIDITY_ASK, rt::pattern(rt::k(K + 200), &V::Int(0))?);
    rt::gset(n::G_asked_unit, rt::def(&SIG_asked_unit, vec![], self::asked_unit));
    rt::gset(n::G__states_a_length, rt::def(&SIG__states_a_length, vec![], self::_states_a_length));
    rt::gset(n::G_OUTCOME_ASKS, V::tuple(vec![V::tuple(vec![rt::k(K + 201 /* survives */).clone(), rt::pattern(rt::k(K + 202), &V::Int(2))?]), V::tuple(vec![rt::k(K + 203 /* serious */).clone(), rt::pattern(rt::k(K + 204), &V::Int(2))?]), V::tuple(vec![rt::k(K + 205 /* next */).clone(), rt::pattern(rt::k(K + 206), &V::Int(2))?]), V::tuple(vec![rt::k(K + 207 /* explain */).clone(), rt::pattern(rt::k(K + 208), &V::Int(2))?])]));
    rt::gset(n::G_the_outcome_asked, rt::def(&SIG_the_outcome_asked, vec![], self::the_outcome_asked));
    rt::gset(n::G_the_part_asked, rt::def(&SIG_the_part_asked, vec![V::Undef, V::Undef, rt::k(K + 3 /*  */).clone()], self::the_part_asked));
    rt::gset(n::G_A_RATE_ON_A_FIGURE, rt::pattern(rt::k(K + 209 /* \\s+(?:a|an|per|each)\\s+(year|month|week|day|hour)\\b */), &V::Int(2))?);
    rt::gset(n::G_A_PERIOD_IN_A_LINE, rt::pattern(rt::k(K + 210 /* \\b(?:a|an|per|each)\\s+(year|month|week|day|hour)\\b */), &V::Int(2))?);
    rt::gset(n::G__a_rate_cut_from_its_figure, rt::def(&SIG__a_rate_cut_from_its_figure, vec![], self::_a_rate_cut_from_its_figure));
    rt::gset(n::G_narrow, rt::def(&SIG_narrow, vec![V::Undef, V::Undef, rt::k(K + 3 /*  */).clone()], self::narrow));
    rt::gset(n::G_JOINS, rt::pattern(rt::k(K + 211), &V::Int(2))?);
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G__STATE_LENGTH_ASKS, rt::pattern(rt::k(K + 212), &V::Int(2))?);
    rt::gset(n::G__A_DOING, rt::pattern(rt::k(K + 213), &V::Int(0))?);
    rt::gset(n::G__a_length_of_a_doing, rt::def(&SIG__a_length_of_a_doing, vec![], self::_a_length_of_a_doing));
    rt::gset(n::G__A_CUT_OFF_BEFORE, rt::pattern(rt::k(K + 214), &V::Int(2))?);
    rt::gset(n::G__A_CUT_OFF_AFTER, rt::pattern(rt::k(K + 215), &V::Int(2))?);
    rt::gset(n::G__A_DURATION_VERB, rt::pattern(rt::k(K + 216), &V::Int(2))?);
    rt::gset(n::G__IN_MONTHS_OR_YEARS, rt::pattern(rt::k(K + 217 /* \\b(?:month|months|year|years)\\b */), &V::Int(2))?);
    rt::gset(n::G__A_RANGE, rt::pattern(rt::k(K + 218 /* \\b(?:to|or|-|and)\\b */), &V::Int(2))?);
    rt::gset(n::G__A_BARE_FIGURE, rt::pattern(rt::k(K + 219), &V::Int(2))?);
    rt::gset(n::G__a_cut_off_not_a_length, rt::def(&SIG__a_cut_off_not_a_length, vec![], self::_a_cut_off_not_a_length));
    rt::gset(n::G__a_clause_before, rt::def(&SIG__a_clause_before, vec![], self::_a_clause_before));
    rt::gset(n::G_the_doings_length, rt::def(&SIG_the_doings_length, vec![], self::the_doings_length));
    rt::gset(n::G__the_clause_around, rt::def(&SIG__the_clause_around, vec![], self::_the_clause_around));
    rt::gset(n::G__at_another_place, rt::def(&SIG__at_another_place, vec![], self::_at_another_place));
    rt::gset(n::G__gives_another_places_figure, rt::def(&SIG__gives_another_places_figure, vec![], self::_gives_another_places_figure));
    rt::gset(n::G__narrow, rt::def(&SIG__narrow, vec![], self::_narrow));
    rt::gset(n::G_NO_SET_TIME, rt::k(K + 220 /* No set time on that one -  */).clone());
    rt::gset(n::G_A_STAGE, rt::k(K + 221).clone());
    rt::gset(n::G_A_START_LEAD, rt::pattern(rt::k(K + 222 /* \\b(?:around|about|at|by|from|after|past)\\s+$ */), &V::Int(2))?);
    rt::gset(n::G__the_start_age, rt::def(&SIG__the_start_age, vec![], self::_the_start_age));
    rt::gset(n::G__the_time_it_does_keep, rt::def(&SIG__the_time_it_does_keep, vec![], self::_the_time_it_does_keep));
    rt::gset(n::G__A_PERIOD_OF_EXTENT, rt::pattern(rt::k(K + 223), &V::Int(2))?);
    rt::gset(n::G__a_period_of_extent, rt::def(&SIG__a_period_of_extent, vec![], self::_a_period_of_extent));
    rt::gset(n::G__says_a_time, rt::def(&SIG__says_a_time, vec![], self::_says_a_time));
    rt::gset(n::G__only_a_cut_off, rt::def(&SIG__only_a_cut_off, vec![], self::_only_a_cut_off));
    rt::gset(n::G__the_answer_said_again, rt::def(&SIG__the_answer_said_again, vec![], self::_the_answer_said_again));
    rt::gset(n::G_A_WHEN_WORD, rt::pattern(rt::k(K + 224), &V::Int(2))?);
    rt::gset(n::G__the_sentence_a_figure_hangs_on, rt::def(&SIG__the_sentence_a_figure_hangs_on, vec![V::Undef, V::Undef, V::Undef, V::Bool(false)], self::_the_sentence_a_figure_hangs_on));
    rt::gset(n::G_ASKS_FREQUENCY, rt::pattern(rt::k(K + 225 /* \\bhow (?:often|regularly|frequently)\\b|\\bhow many times\\b */), &V::Int(2))?);
    rt::gset(n::G_FREQUENCY, rt::pattern(rt::k(K + 226), &V::Int(2))?);
    rt::gset(n::G_FREQUENCY_IGNORE, rt::b(B::frozenset, &[rt::split(rt::k(K + 227))?], &[])?);
    rt::gset(n::G_ASKED_UNIT, rt::pattern(rt::k(K + 228), &V::Int(2))?);
    rt::gset(n::G__UNITS, rt::k(K + 229).clone());
    rt::gset(n::G__unit_stem, rt::def(&SIG__unit_stem, vec![], self::_unit_stem));
    rt::gset(n::G_RATE_FREQ, rt::pattern(rt::k(K + 230 /* \\b(?:a|an|per|each) (?:day|week|month|year)\\b */), &V::Int(2))?);
    rt::gset(n::G_FREQ_CLAUSE, rt::pattern(rt::k(K + 231 /* ;\\s*|(?<=[.!?])\\s+|,\\s+(?:and|but|so|then)\\s+ */), &V::Int(0))?);
    rt::gset(n::G__same_word, rt::def(&SIG__same_word, vec![], self::_same_word));
    rt::gset(n::G__names_one_of, rt::def(&SIG__names_one_of, vec![], self::_names_one_of));
    rt::gset(n::G_TRIGGER_PATTERN, rt::k(K + 232).clone());
    rt::gset(n::G_TRIGGER, rt::pattern(&rt::g_checked(n::G_TRIGGER_PATTERN, "TRIGGER_PATTERN")?, &V::Int(2))?);
    rt::gset(n::G_RATE_INTERVAL, rt::pattern(&rt::add(rt::k(K + 233), &rt::g_checked(n::G_TRIGGER_PATTERN, "TRIGGER_PATTERN")?)?, &V::Int(0))?);
    rt::gset(n::G_A_BARE_COUNT, rt::pattern(rt::k(K + 234), &V::Int(2))?);
    rt::gset(n::G__only_a_count, rt::def(&SIG__only_a_count, vec![], self::_only_a_count));
    rt::gset(n::G_ONLY_THE_INTERVAL_ASK, rt::pattern(rt::k(K + 235), &V::Int(2))?);
    rt::gset(n::G_NO_INTERVAL_SAID, rt::k(K + 236).clone());
    rt::gset(n::G_A_HOW_OFTEN_THE_DOING, rt::pattern(rt::k(K + 237), &V::Int(2))?);
    rt::gset(n::G__how_often, rt::def(&SIG__how_often, vec![], self::_how_often));
    rt::gset(n::G_FREQ_LIMIT, rt::pattern(rt::k(K + 238), &V::Int(2))?);
    rt::gset(n::G_FREQ_PORTION, rt::pattern(rt::k(K + 239), &V::Int(2))?);
    rt::gset(n::G__counts_on_the_answer, rt::def(&SIG__counts_on_the_answer, vec![], self::_counts_on_the_answer));
    rt::gset(n::G__freq_clause, rt::def(&SIG__freq_clause, vec![V::Undef, V::Bool(false), rt::b(B::frozenset, &[], &[])?], self::_freq_clause));
    rt::gset(n::G__dated, rt::def(&SIG__dated, vec![], self::_dated));
    rt::gset(n::G_ASKS_FOR_A_HAND, rt::pattern(rt::k(K + 240), &V::Int(2))?);
    rt::gset(n::G_NAMES_A_PART, V::Int(2));
    rt::gset(n::G__the_part_they_named, rt::def(&SIG__the_part_they_named, vec![], self::_the_part_they_named));
    rt::gset(n::G__not_a_figure, rt::def(&SIG__not_a_figure, vec![V::Undef, V::Undef, V::Undef, V::None], self::_not_a_figure));
    rt::gset(n::G__named_clause, rt::def(&SIG__named_clause, vec![], self::_named_clause));
    rt::gset(n::G__root, rt::def(&SIG__root, vec![], self::_root));
    rt::gset(n::G__says, rt::def(&SIG__says, vec![], self::_says));
    rt::gset(n::G__informative, rt::def(&SIG__informative, vec![], self::_informative));
    rt::gset(n::G__cuts_a_list, rt::def(&SIG__cuts_a_list, vec![], self::_cuts_a_list));
    rt::gset(n::G__with_unit, rt::def(&SIG__with_unit, vec![], self::_with_unit));
    rt::gset(n::G__property_ask, rt::def(&SIG__property_ask, vec![], self::_property_ask));
    rt::gset(n::G_OWN_SAVING, rt::pattern(rt::k(K + 241), &V::Int(2))?);
    rt::gset(n::G__option_ask, rt::def(&SIG__option_ask, vec![], self::_option_ask));
    rt::gset(n::G__stands_alone, rt::def(&SIG__stands_alone, vec![], self::_stands_alone));
    rt::gset(n::G__by_option, rt::def(&SIG__by_option, vec![], self::_by_option));
    rt::gset(n::G__only_a_qualifier, rt::def(&SIG__only_a_qualifier, vec![], self::_only_a_qualifier));
    rt::gset(n::G_SAYS_SOMETHING, rt::pattern(rt::k(K + 242), &V::Int(2))?);
    rt::gset(n::G_BAREST_VERDICT, V::Int(24));
    rt::gset(n::G__by_step, rt::def(&SIG__by_step, vec![], self::_by_step));
    rt::gset(n::G__with_the_script, rt::def(&SIG__with_the_script, vec![V::Undef, V::Undef, V::None], self::_with_the_script));
    rt::gset(n::G_QUOTED_WORDS, rt::pattern(rt::k(K + 243 /* \"[^\"]{10,}\" */), &V::Int(0))?);
    rt::gset(n::G_QUOTED_WORDS_SINGLE, rt::pattern(rt::k(K + 244 /* (?::\\s|,\\s)'(.{10,}?[.?!])'(?=\\s|$) */), &V::Int(0))?);
    rt::gset(n::G__the_quotation, rt::def(&SIG__the_quotation, vec![], self::_the_quotation));
    rt::gset(n::G__to_the_end_of_the_script, rt::def(&SIG__to_the_end_of_the_script, vec![], self::_to_the_end_of_the_script));
    rt::gset(n::G__by_words, rt::def(&SIG__by_words, vec![], self::_by_words));
    rt::gset(n::G_DURATION_ADJECTIVE, rt::pattern(rt::k(K + 245), &V::Int(2))?);
    rt::gset(n::G__as_a_length, rt::def(&SIG__as_a_length, vec![], self::_as_a_length));
    rt::gset(n::G_POINTS_BACK, rt::b(B::frozenset, &[rt::split(rt::k(K + 246 /* until till til whole thing things */))?], &[])?);
    rt::gset(n::G__names_a_thing, rt::def(&SIG__names_a_thing, vec![], self::_names_a_thing));
    rt::gset(n::G_CARRIES_ON, rt::pattern(rt::k(K + 247), &V::Int(2))?);
    rt::gset(n::G_EITHER_OR, rt::pattern(rt::k(K + 248 /* \\d[^.;]{0,40}\\bor\\b[^.;]{0,40}\\d */), &V::Int(2))?);
    rt::gset(n::G_FIGURE_MEASURE, rt::pattern(rt::k(K + 249), &V::Int(2))?);
    rt::gset(n::G__measure, rt::def(&SIG__measure, vec![], self::_measure));
    rt::gset(n::G__figure, rt::def(&SIG__figure, vec![], self::_figure));
    rt::gset(n::G__a_figure_each, rt::def(&SIG__a_figure_each, vec![], self::_a_figure_each));
    rt::gset(n::G_A_UNIT_WORD, rt::pattern(rt::k(K + 250), &V::Int(0))?);
    rt::gset(n::G_A_BARE_RANGE, rt::pattern(rt::k(K + 251 /* \\b\\d+(?:\\.\\d+)?\\s*(?:-|to|or|and|\\u2013)\\s*\\d+(?:\\.\\d+)?\\b */), &V::Int(0))?);
    rt::gset(n::G_A_FOR_A_THING, rt::pattern(rt::k(K + 252), &V::Int(2))?);
    rt::gset(n::G__the_item_they_named, rt::def(&SIG__the_item_they_named, vec![], self::_the_item_they_named));
    rt::gset(n::G__the_half_they_named, rt::def(&SIG__the_half_they_named, vec![], self::_the_half_they_named));
    rt::gset(n::G_IN_A_RELATIVE, rt::pattern(rt::k(K + 253 /* \\b(?:who|which|whose)\\b */), &V::Int(2))?);
    rt::gset(n::G_A_WEATHER_WINDOW, rt::pattern(rt::k(K + 254), &V::Int(2))?);
    rt::gset(n::G_AT_A_TIME, rt::pattern(rt::k(K + 255 /* ^\\s*(?:at a time|to warm up|to cool|of it)\\b */), &V::Int(2))?);
    rt::gset(n::G_IN_A_CONDITION, rt::pattern(rt::k(K + 256 /* \\b(?:if|unless|when|whenever|once)\\b */), &V::Int(2))?);
    rt::gset(n::G_A_BOUNDED, rt::pattern(rt::k(K + 257), &V::Int(2))?);
    rt::gset(n::G_A_STATE_FOR, rt::pattern(rt::k(K + 258), &V::Int(2))?);
    rt::gset(n::G_A_RELATIVE_AFTER, rt::pattern(rt::k(K + 259), &V::Int(2))?);
    rt::gset(n::G__a_condition, rt::def(&SIG__a_condition, vec![], self::_a_condition));
    rt::gset(n::G__part, rt::def(&SIG__part, vec![], self::_part));
    rt::gset(n::G__canonical, rt::def(&SIG__canonical, vec![], self::_canonical));
    rt::gset(n::G__a_frequency, rt::def(&SIG__a_frequency, vec![V::Undef, V::Undef, V::None], self::_a_frequency));
    rt::gset(n::G__same_step, rt::def(&SIG__same_step, vec![], self::_same_step));
    rt::gset(n::G__step_time, rt::def(&SIG__step_time, vec![], self::_step_time));
    rt::gset(n::G_ASIDE, rt::pattern(rt::k(K + 260), &V::Int(0))?);
    rt::gset(n::G_ASIDE_ON, rt::pattern(&rt::add(&rt::add(rt::k(K + 261 /* (?: */), &rt::getattr(&rt::g_checked(n::G_ASIDE, "ASIDE")?, "pattern")?)?, rt::k(K + 262 /* )(?:(?:and|but|so)\\s+|,\\s*|;\\s*)? */))?, &V::Int(0))?);
    rt::gset(n::G_HELD, rt::pattern(rt::k(K + 263 /* \\x01(\\d+)\\x01 */), &V::Int(0))?);
    rt::gset(n::G__aside_held, rt::def(&SIG__aside_held, vec![], self::_aside_held));
    rt::gset(n::G__aside_back, rt::def(&SIG__aside_back, vec![], self::_aside_back));
    rt::gset(n::G_clauses, rt::def(&SIG_clauses, vec![], self::clauses));
    rt::gset(n::G_clauses_bare, rt::def(&SIG_clauses_bare, vec![], self::clauses_bare));
    rt::gset(n::G_NAMED_BREAK, rt::pattern(rt::k(K + 42), &V::Int(0))?);
    rt::gset(n::G_LEANING, rt::pattern(rt::k(K + 264 /* ^(?:or|and|but|so|plus|also)\\b */), &V::Int(2))?);
    rt::gset(n::G_CLAUSE_BREAK, rt::pattern(rt::k(K + 265 /* (?:;\\s*|,(?!\\d)\\s*|\\s+(?:and|but|so)\\s+) */), &V::Int(0))?);
    rt::gset(n::G_CLAUSE_BREAK_COLON, rt::pattern(rt::k(K + 266 /* (?:;\\s*|,(?!\\d)\\s*|\\s+(?:and|but|so)\\s+|:\\s*) */), &V::Int(0))?);
    rt::gset(n::G__clause, rt::def(&SIG__clause, vec![], self::_clause));
    rt::gset(n::G__clause_with, rt::def(&SIG__clause_with, vec![], self::_clause_with));
    rt::gset(n::G__clause_holding, rt::def(&SIG__clause_holding, vec![], self::_clause_holding));
    rt::gset(n::G_words_of, rt::def(&SIG_words_of, vec![], self::words_of));
    rt::gset(n::G_flat, rt::def(&SIG_flat, vec![], self::flat));
    rt::gset(n::G_tidy, rt::def(&SIG_tidy, vec![], self::tidy));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    init_1()?;
    Ok(())
}
