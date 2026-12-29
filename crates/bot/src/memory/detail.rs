//! Generated from `bot/memory/detail.py` by tools/py2rs.py.
//!
//! A line that adds a detail to the thing the last answer was about.
//!
//! "how do i stop condensation on my windows" gets the paragraph, and the next line is "its on the
//! bedroom ones mainly". That line is not an ask and not small talk: it says which of the things the
//! advice was about is the one they mean. The store already keeps it - the word "bedroom" goes into
//! `memory["topic"]` and `memory["entry_answer"]` holds the paragraph - but nothing answered it, so
//! the composer echoed the person's own words back ("Got it - it's on the bedroom ones mainly"),
//! which adds nothing and reads like a form being filled in. A search hedge is the other answer it
//! got ("what about the bathroom" after advice about the bathroom's own window).
//!
//! So this finds that turn and answers it with the one thing to do out of the answer just given,
//! with the detail named in front: "On the bedroom ones mainly - use the extractor fan, and open a
//! window for ten minutes a day." That is the step they were already given, so it is honest without
//! any new knowledge, and it is about the thing they just narrowed to.
//!
//! The rule is narrow on purpose:
//! * the line has to open on a back-reference - a copula or a preposition in front of the thing
//!   ("its on the ...", "they are in the ...", "with two kids", "what about the bathroom") - so a
//!   new subject ("its my birthday") is not a detail of anything;
//! * it has to have no verb of its own: "we already open a window" and "they ate my lettuce" are
//!   reports about the thing, and a report is the composer's to answer;
//! * the reply just given has to be a knowledge answer with a step in it, so there is something to
//!   hand back;
//! * a detail the same shape has already been handed back in the last few turns is not repeated.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 310;
const K: u32 = 56869;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 24924;
    pub const G_kinds: u32 = 24925;
    pub const G_again: u32 = 24926;
    pub const G_condition: u32 = 24927;
    pub const G_repeat: u32 = 24928;
    pub const G_JOIN_OPEN: u32 = 24929;
    pub const G_COPULA_OPEN: u32 = 24930;
    pub const G_ABOUT_OPEN: u32 = 24931;
    pub const G_PRONOUN_OPEN: u32 = 24932;
    pub const G_PREPOSITION_OPEN: u32 = 24933;
    pub const G_LIKE_OPEN: u32 = 24934;
    pub const G_TIME_WORDS: u32 = 24935;
    pub const G_A_PERSON_BODY: u32 = 24936;
    pub const G_AND_A_CLAUSE: u32 = 24937;
    pub const G_DETAIL_BODY: u32 = 24938;
    pub const G_COUNT: u32 = 24939;
    pub const G_QUANTITY_BODY: u32 = 24940;
    pub const G_MEASURE_BODY: u32 = 24941;
    pub const G_HAVE_COUNT: u32 = 24942;
    pub const G_VAGUE: u32 = 24943;
    pub const G_STATE: u32 = 24944;
    pub const G_MOST_WORDS: u32 = 24945;
    pub const G_STEP_WORDS: u32 = 24946;
    pub const G_SHORT_STEP: u32 = 24947;
    pub const G_JOIN_LEAD: u32 = 24948;
    pub const G_LEADS_LEAD: u32 = 24949;
    pub const G_LEADS_FOR: u32 = 24950;
    pub const G_PREPOSITION: u32 = 24951;
    pub const G_A_SUBJECT_OF_ITS_OWN: u32 = 24952;
    pub const G_NAMES_NOTHING: u32 = 24953;
    pub const G_A_WHEN: u32 = 24954;
    pub const G_A_PLACE: u32 = 24955;
    pub const G_SHOWS_OUT: u32 = 24956;
    pub const G_SHOWS_FROM: u32 = 24957;
    pub const G_FALTER: u32 = 24958;
    pub const G_DETERMINER: u32 = 24959;
    pub const G__a_verb: u32 = 24960;
    pub const G__flat: u32 = 24961;
    pub const G__the_same_answer_as_the_one_it_narrows: u32 = 24962;
    pub const G__words: u32 = 24963;
    pub const G_SPAN_ONLY: u32 = 24964;
    pub const G_the_detail: u32 = 24965;
    pub const G_A_FIGURE: u32 = 24966;
    pub const G_THE_PERSON: u32 = 24967;
    pub const G_ASKING_ME: u32 = 24968;
    pub const G_FACT_SENTENCE_WORDS: u32 = 24969;
    pub const G__a_figure: u32 = 24970;
    pub const G_the_fact_the_answer_has: u32 = 24971;
    pub const G_the_step_for: u32 = 24972;
    pub const G_TIME_OF_DAY: u32 = 24973;
    pub const G_FREQUENCY: u32 = 24974;
    pub const G_A_QUALIFIER: u32 = 24975;
    pub const G_A_GREETING: u32 = 24976;
    pub const G_A_DANGLING: u32 = 24977;
    pub const G_A_COUNT_WORD: u32 = 24978;
    pub const G_A_TIME_IDIOM: u32 = 24979;
    pub const G_A_SMALL_WORD: u32 = 24980;
    pub const G_LEADS_FOR_A_TIME: u32 = 24981;
    pub const G_the_time_in_the_line: u32 = 24982;
    pub const G__a_time_step: u32 = 24983;
    pub const G__the_answer_before: u32 = 24984;
    pub const G_the_step_for_a_time: u32 = 24985;
    pub const G_COUNTED_DETAIL: u32 = 24986;
    pub const G_FIGURED: u32 = 24987;
    pub const G__a_count: u32 = 24988;
    pub const G__the_figure: u32 = 24989;
    pub const G_ASKS_A_PART: u32 = 24990;
    pub const G_ASKING: u32 = 24991;
    pub const G_A_PART_WORDS: u32 = 24992;
    pub const G__the_carrying_words: u32 = 24993;
    pub const G__the_clause_that_holds: u32 = 24994;
    pub const G_the_part_of_the_answer: u32 = 24995;
    pub const G_answers_the_line: u32 = 24996;
    pub const G_answer_for: u32 = 24997;
    pub const G_PLAIN_ASK: u32 = 24998;
    pub const G_ASK_ONLY: u32 = 24999;
    pub const G_A_QUANTITY_ASK: u32 = 25000;
    pub const G_PLAIN_LEADS: u32 = 25001;
    pub const G_STEP_ANSWERS: u32 = 25002;
    pub const G_A_STEP_ANSWER: u32 = 25003;
    pub const G__the_answer_just_given: u32 = 25004;
    pub const G__bare_step: u32 = 25005;
    pub const G_the_plain_ask: u32 = 25006;
    pub const G_CLAUSE: u32 = 25007;
    pub const G__clauses: u32 = 25008;
    pub const G__first_clause: u32 = 25009;
    pub const G_NAME_ONLY: u32 = 25010;
    pub const G_NOT_A_THING: u32 = 25011;
    pub const G__one_of_a_list: u32 = 25012;
    pub const G__head_word: u32 = 25013;
    pub const G__subject_words: u32 = 25014;
    pub const G__the_entry_reply: u32 = 25015;
    pub const G__another_thing: u32 = 25016;
    pub const G__what_it_is_worth: u32 = 25017;
    pub const G__says_about: u32 = 25018;
    pub const G__the_thing_itself: u32 = 25019;
    pub const G__asks_about_a_new_thing: u32 = 25020;
    pub const G__step_about: u32 = 25021;
    pub const G__a_branch: u32 = 25022;
    pub const G__without_branches: u32 = 25023;
    pub const G__the_move_itself: u32 = 25024;
    pub const G_SPAN_WORDS: u32 = 25025;
    pub const G_SPAN_WORDS_ABOUT: u32 = 25026;
    pub const G_NUMBER_WORDS: u32 = 25027;
    pub const G_LEAD_AND: u32 = 25028;
    pub const G_HEADING: u32 = 25029;
    pub const G_HEADING_WORDS: u32 = 25030;
    pub const G_CLAUSE_WORDS: u32 = 25031;
    pub const G__the_heading: u32 = 25032;
    pub const G__is_the_label_itself: u32 = 25033;
    pub const G__without_the_heading: u32 = 25034;
    pub const G_A_DURATION: u32 = 25035;
    pub const G__first_instruction: u32 = 25036;
    pub const G__opening_said: u32 = 25037;
    pub const G__is_a_span: u32 = 25038;
    pub const G__a_span_step: u32 = 25039;
    pub const G__opening_of: u32 = 25040;
    pub const G__names_nothing: u32 = 25041;
    pub const G__says_where: u32 = 25042;
    pub const G__a_step: u32 = 25043;
    pub const G__capital: u32 = 25044;
    pub const G_REPORT_SENTENCE: u32 = 25045;
    pub const G_REPORT_OPENS_ON_THE_THING: u32 = 25046;
    pub const G_REPORT_ASKS: u32 = 25047;
    pub const G_REPORT_BEHAVIOUR: u32 = 25048;
    pub const G_REPORT_NEGATES: u32 = 25049;
    pub const G_A_REFERRAL: u32 = 25050;
    pub const G_REPORT_WORDS: u32 = 25051;
    pub const G_REPORT_FILLER: u32 = 25052;
    pub const G_NOT_AN_ANSWER: u32 = 25053;
    pub const G_OPENS_MID_THOUGHT: u32 = 25054;
    pub const G_stands_alone: u32 = 25055;
    pub const G__report_stem: u32 = 25056;
    pub const G__report_content: u32 = 25057;
    pub const G_a_report_about_the_thing: u32 = 25058;
}


/// True for a word that makes the line a report rather than a detail.
///
/// The verb forms the reading already keeps are reused, so "ate", "open" and "tried" are caught
/// the same way they are in a question. A verb form behind a determiner is the thing's adjective
/// and not a verb, which is how "a rented flat" stays a detail and "they ate my lettuce" does
/// not.
pub fn _a_verb(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_before = a[1].clone();
    if rt::contains(&rt::g(n::G_DETERMINER), &v_before)? {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::contains(&rt::g(crate::understanding::kinds::n::G_VERBISH), &v_word)? || rt::contains(&rt::g(crate::understanding::kinds::n::G_VERB_FORMS), &v_word)?)));
}
static SIG__a_verb: rt::Sig = rt::Sig { name: "_a_verb", params: &["word", "before"], positional: 2, vararg: false, kwarg: false };

pub fn _flat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?);
}
static SIG__flat: rt::Sig = rt::Sig { name: "_flat", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the whole reply found for the detail is the answer it narrows, word for word.
///
/// The first 60 characters are enough: an entry is one paragraph, and two entries that open with
/// the same sixty characters are the same paragraph to the person reading it.
pub fn _the_same_answer_as_the_one_it_narrows(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_step = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_here = V::Undef;
    let mut v_there = V::Undef;
    let p2_0 = rt::slice(&rt::lower(&self::_flat(&[v_step.clone()])?)?, &V::None, &V::Int(60), &V::None)?;
    let p2_1 = rt::slice(&rt::lower(&self::_flat(&[v_said.clone()])?)?, &V::None, &V::Int(60), &V::None)?;
    v_here = p2_0;
    v_there = p2_1;
    return Ok(V::Bool((rt::truthy(&v_here) && rt::eq(&v_here, &v_there))));
}
static SIG__the_same_answer_as_the_one_it_narrows: rt::Sig = rt::Sig { name: "_the_same_answer_as_the_one_it_narrows", params: &["step", "said"], positional: 2, vararg: false, kwarg: false };

pub fn _words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::b(B::re_findall, &[rt::k(K + 2 /* [a-z']+ */).clone(), rt::lower(&self::_flat(&[v_text.clone()])?)?], &[])?);
}
static SIG__words: rt::Sig = rt::Sig { name: "_words", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The detail as a phrase to put in front of the step ("on the bedroom ones mainly"), or None.
///
/// None means the line is not a detail of the thing the answer was about: a question with a
/// thing of its own, a new subject, or a report with a verb in it.
pub fn the_detail(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_joined = V::Undef;
    let mut v_words = V::Undef;
    let mut v_span = V::Undef;
    let mut v_counted = V::Undef;
    let mut v_counted_rest = V::Undef;
    let mut v_falter = V::Undef;
    let mut v_body_words = V::Undef;
    let mut v_like_head = V::Undef;
    let mut v_opener = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_stripped = V::Undef;
    let mut v_content = V::Undef;
    v_said = self::_flat(&[v_text.clone()])?;
    if (!rt::truthy(&v_said) || rt::contains(&v_said, rt::k(K + 3 /* ? */))?) {
        return Ok(V::None);
    }
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::method(&rt::g(n::G_SHOWS_OUT), "sub", &[rt::k(K + 4 /* from  */).clone(), rt::method(&rt::g(n::G_SHOWS_FROM), "sub", &[rt::k(K + 1 /*  */).clone(), v_said.clone()], &[])?], &[])?)?], &[])?;
    v_joined = rt::strip(&rt::method(&rt::g(n::G_JOIN_OPEN), "sub", &[rt::k(K + 1 /*  */).clone(), v_said.clone()], &[])?)?;
    if (rt::truthy(&v_joined) && !rt::eq(&v_joined, &v_said) && rt::truthy(&rt::method(&rt::g(n::G_PREPOSITION), "match", &[v_joined.clone()], &[])?)) {
        v_said = v_joined.clone();
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_PREPOSITION), "match", &[v_said.clone()], &[])?) && (rt::truthy(&self::_names_nothing(&[v_said.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G_A_SUBJECT_OF_ITS_OWN), "search", &[v_said.clone()], &[])?))) {
        return Ok(V::None);
    }
    v_words = rt::split(&v_said)?;
    if rt::gt(&V::int(rt::len(&v_words)?), &rt::g(n::G_MOST_WORDS))? {
        return Ok(V::None);
    }
    v_span = rt::method(&rt::g(n::G_SPAN_ONLY), "match", &[v_said.clone()], &[])?;
    if rt::truthy(&v_span) {
        return Ok(rt::add(rt::k(K + 5 /* for  */), &rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::method(&v_span, "group", &[rt::k(K + 6 /* span */).clone()], &[])?)?], &[])?)?);
    }
    v_counted = rt::method(&rt::g(n::G_HAVE_COUNT), "match", &[v_said.clone()], &[])?;
    v_counted_rest = V::None;
    if (rt::truthy(&v_counted) && rt::truthy(&rt::method(&rt::g(n::G_QUANTITY_BODY), "match", &[rt::method(&v_counted, "group", &[rt::k(K + 7 /* count */).clone()], &[])?], &[])?)) {
        v_counted_rest = rt::strip(&rt::method(&v_counted, "group", &[rt::k(K + 7 /* count */).clone()], &[])?)?;
    }
    v_falter = rt::method(&rt::g(n::G_FALTER), "match", &[v_said.clone()], &[])?;
    if rt::truthy(&v_falter) {
        return Ok(rt::strip(&rt::method(&v_falter, "group", &[rt::k(K + 8 /* place */).clone()], &[])?)?);
    }
    v_body_words = V::list({ let mut l3: Vec<V> = Vec::new();
    for x4 in rt::iter(&self::_words(&[v_said.clone()])?)? {
    let v_w = x4;
    if !!rt::contains(rt::k(K + 9), &v_w)? { continue; }
    l3.push(v_w.clone());
    }
l3 });
    v_like_head = rt::method(&rt::g(n::G_LIKE_OPEN), "match", &[v_said.clone()], &[])?;
    if rt::truthy(&v_like_head) {
        v_body_words = V::list({ let mut l5: Vec<V> = Vec::new();
        for x6 in rt::iter(&self::_words(&[rt::slice(&v_said, &rt::method(&v_like_head, "end", &[], &[])?, &V::None, &V::None)?])?)? {
        let v_w = x6;
        if !!rt::contains(rt::k(K + 9), &v_w)? { continue; }
        l5.push(v_w.clone());
        }
l5 });
    }
    if (rt::is_none(&v_counted_rest) && { let mut r7 = false;
    'g7: for x8 in rt::iter(&rt::b(B::zip, &[rt::add(&V::list(vec![rt::k(K + 1 /*  */).clone()]), &v_body_words)?, v_body_words.clone()], &[])?)? {
    let u9 = rt::unpack(&x8, 2)?;
    let v_before = u9[0].clone();
    let v_w = u9[1].clone();
    if rt::truthy(&self::_a_verb(&[v_w.clone(), v_before.clone()])?) { r7 = true; break 'g7; }
    }
r7 }) {
        return Ok(V::None);
    }
    v_opener = V::None;
    v_rest = V::None;
    'l11: for x10 in rt::iter(&V::tuple(vec![rt::g(n::G_ABOUT_OPEN), rt::g(n::G_LIKE_OPEN), rt::g(n::G_COPULA_OPEN), rt::g(n::G_PRONOUN_OPEN)]))? {
        v_opener = x10;
        v_stripped = rt::strip(&rt::method(&v_opener, "sub", &[rt::k(K + 1 /*  */).clone(), v_said.clone()], &[])?)?;
        if (!rt::truthy(&v_stripped) || rt::eq(&v_stripped, &v_said)) {
            continue 'l11;
        }
        if (!rt::is(&v_opener, &rt::g(n::G_PRONOUN_OPEN)) && !rt::is(&v_opener, &rt::g(n::G_LIKE_OPEN)) && !(rt::truthy(&rt::method(&rt::g(n::G_DETAIL_BODY), "match", &[v_stripped.clone()], &[])?) || (rt::is(&v_opener, &rt::g(n::G_COPULA_OPEN)) && (rt::truthy(&rt::method(&rt::g(n::G_QUANTITY_BODY), "match", &[v_stripped.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_MEASURE_BODY), "match", &[v_stripped.clone()], &[])?))))) {
            return Ok(V::None);
        }
        v_rest = v_stripped.clone();
        break 'l11;
    }
    if rt::is_none(&v_rest) {
        if !rt::is_none(&v_counted_rest) {
            v_opener = rt::g(n::G_HAVE_COUNT);
            v_rest = v_counted_rest.clone();
        } else {
            if !rt::truthy(&rt::method(&rt::g(n::G_PREPOSITION_OPEN), "match", &[v_said.clone()], &[])?) {
                return Ok(V::None);
            } else {
                v_rest = v_said.clone();
                if rt::truthy(&rt::method(&rt::g(n::G_LIKE_OPEN), "match", &[v_rest.clone()], &[])?) {
                    v_rest = rt::method(&rt::method(&rt::g(n::G_LIKE_OPEN), "sub", &[rt::k(K + 1 /*  */).clone(), v_rest.clone()], &[])?, "strip", &[rt::k(K + 10 /*  .,;: */).clone()], &[])?;
                    if !rt::truthy(&v_rest) {
                        return Ok(V::None);
                    }
                }
            }
        }
    }
    if (rt::is(&v_opener, &rt::g(n::G_PRONOUN_OPEN)) && !rt::truthy(&rt::method(&rt::g(n::G_PREPOSITION), "match", &[v_rest.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_rest = rt::method(&v_rest, "strip", &[rt::k(K + 11 /*  .,!;: */).clone()], &[])?;
    if (!rt::truthy(&v_rest) || rt::truthy(&rt::method(&rt::g(n::G_AND_A_CLAUSE), "search", &[v_rest.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_content = V::list({ let mut l12: Vec<V> = Vec::new();
    for x13 in rt::iter(&self::_words(&[rt::method(&rt::g(n::G_PREPOSITION), "sub", &[rt::k(K + 1 /*  */).clone(), v_rest.clone()], &[])?])?)? {
    let v_w = x13;
    if !!rt::contains(&rt::g(n::G_VAGUE), &v_w)? { continue; }
    l12.push(v_w.clone());
    }
l12 });
    if !rt::truthy(&v_content) {
        return Ok(V::None);
    }
    if { let mut r14 = true;
    'g14: for x15 in rt::iter(&v_content)? {
    let v_word = x15;
    if !rt::contains(&rt::g(n::G_TIME_WORDS), &v_word)? { r14 = false; break 'g14; }
    }
r14 } {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_PERSON_BODY), "match", &[v_rest.clone()], &[])?) {
        return Ok(V::None);
    }
    if { let mut r16 = true;
    'g16: for x17 in rt::iter(&v_content)? {
    let v_word = x17;
    if !rt::contains(&rt::g(n::G_STATE), &v_word)? { r16 = false; break 'g16; }
    }
r16 } {
        return Ok(V::None);
    }
    return Ok(v_rest.clone());
}
static SIG_the_detail: rt::Sig = rt::Sig { name: "the_detail", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The figure as it can be compared: the number and the unit without the space ("5k").
pub fn _a_figure(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    return Ok(rt::method(&rt::b(B::re_sub, &[rt::k(K + 12 /* \\s+ */).clone(), rt::k(K + 1 /*  */).clone(), rt::lower(&v_word)?], &[])?, "rstrip", &[rt::k(K + 13 /* ., */).clone()], &[])?);
}
static SIG__a_figure: rt::Sig = rt::Sig { name: "_a_figure", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The sentence of the answer just given that speaks of a figure the person names, or None.
///
/// "im 34 and i want to run a 10k" then "i can do 5k now" was answered "I'm listening — say more
/// if it helps", although the answer on the screen already says what to do about exactly that:
/// "If you can run 5k comfortably now, eight to ten weeks is a realistic build." Nothing new is
/// known here - the sentence is the answer's own - so it can be handed over honestly, and the
/// whole paragraph is not given again.
///
/// The reading is narrow on purpose: the line has to be the person's own ("i can", "we've got"),
/// has to name a figure with a unit, and the answer has to have more than one sentence with that
/// same figure in one of them. A bare number ("im 34") is an age or a time and nothing here.
pub fn the_fact_the_answer_has(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_wanted = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_back = V::Undef;
    let mut v__asked = V::Undef;
    let mut v_answer = V::Undef;
    let mut v_sentences = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_there = V::Undef;
    let mut v_said_back = V::Undef;
    if !rt::truthy(&v_memory) {
        return Ok(V::None);
    }
    v_said = self::_flat(&[v_text.clone()])?;
    if (!rt::truthy(&v_said) || rt::contains(&v_said, rt::k(K + 3 /* ? */))? || rt::gt(&V::int(rt::len(&rt::split(&v_said)?)?), &rt::g(n::G_MOST_WORDS))?) {
        return Ok(V::None);
    }
    if (!rt::truthy(&rt::method(&rt::g(n::G_THE_PERSON), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_ASKING_ME), "match", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_wanted = V::set({ let mut t18 = rt::Set::default();
    for x19 in rt::iter(&rt::method(&rt::g(n::G_A_FIGURE), "finditer", &[v_said.clone()], &[])?)? {
    let v_found = x19;
    let y18 = self::_a_figure(&[rt::method(&v_found, "group", &[V::Int(0)], &[])?])?;
    rt::set_put(&mut t18, y18)?;
    }
t18 });
    if !rt::truthy(&v_wanted) {
        return Ok(V::None);
    }
    v_reply = rt::k(K + 1 /*  */).clone();
    'l21: for x20 in rt::iter(&crate::memory::repeat::_recent_answers(&[v_memory.clone()])?)? {
        let w22 = x20;
        let u22 = rt::unpack(&w22, 3)?;
        v_back = u22[0].clone();
        v__asked = u22[1].clone();
        v_answer = u22[2].clone();
        if rt::gt(&v_back, &V::Int(1))? {
            break 'l21;
        }
        if rt::truthy(&v_answer) {
            v_reply = rt::str(&v_answer);
            break 'l21;
        }
    }
    if !rt::truthy(&v_reply) {
        return Ok(V::None);
    }
    v_sentences = V::list({ let mut l23: Vec<V> = Vec::new();
    for x24 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 14 /* (?<=[.!?])\\s+ */).clone(), v_reply.clone()], &[])?)? {
    let v_part = x24;
    if !rt::truthy(&rt::strip(&v_part)?) { continue; }
    l23.push(rt::strip(&v_part)?);
    }
l23 });
    if rt::lt(&V::int(rt::len(&v_sentences)?), &V::Int(2))? {
        return Ok(V::None);
    }
    'l26: for x25 in rt::iter(&v_sentences)? {
        v_sentence = x25;
        if rt::lt(&V::int(rt::len(&rt::split(&v_sentence)?)?), &rt::g(n::G_FACT_SENTENCE_WORDS))? {
            continue 'l26;
        }
        v_there = V::set({ let mut t27 = rt::Set::default();
        for x28 in rt::iter(&rt::method(&rt::g(n::G_A_FIGURE), "finditer", &[v_sentence.clone()], &[])?)? {
        let v_found = x28;
        let y27 = self::_a_figure(&[rt::method(&v_found, "group", &[V::Int(0)], &[])?])?;
        rt::set_put(&mut t27, y27)?;
        }
t27 });
        if rt::meets(&v_there, &v_wanted)? {
            v_said_back = if rt::truthy(&rt::method(&v_sentence, "endswith", &[rt::k(K + 15).clone()], &[])?) { v_sentence.clone() } else { rt::add(&v_sentence, rt::k(K + 16 /* . */))? };
            return Ok(rt::add(&rt::method(&rt::slice(&v_said_back, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_said_back, &V::Int(1), &V::None, &V::None)?)?);
        }
    }
    return Ok(V::None);
}
static SIG_the_fact_the_answer_has: rt::Sig = rt::Sig { name: "the_fact_the_answer_has", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The detail, the answer it narrows and the step to hand back, or None.
///
/// The whole of the reading `answer_for` answers from, kept on its own so that another part of
/// the bot can ask whether this line belongs to the answer just given before it answers it
/// itself: a follow-up that the last answer already has a step for is that answer's, and a
/// reading written twice would let the two disagree. Nothing is picked and nothing is written
/// here, so asking costs the conversation nothing.
///
/// The fourth item is true when what came back is a whole reply rather than a step: a thing
/// named beside the chat's subject has an answer of its own in the knowledge base, and that
/// answer beats the answer's step handed over under its name. It is already worded, so it is
/// handed back as it stands.
pub fn the_step_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_detail = V::Undef;
    let mut v_own = V::Undef;
    let mut v_own_read = V::Undef;
    let mut v_back = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_said = V::Undef;
    let mut v_plain = V::Undef;
    let mut v_worth = V::Undef;
    let mut v_step = V::Undef;
    if !rt::truthy(&v_memory) {
        return Ok(V::None);
    }
    v_detail = self::the_detail(&[v_text.clone()])?;
    if !rt::truthy(&v_detail) {
        return Ok(V::None);
    }
    let _ = rt::import_from(crate::compose::ID, "trouble")?;
    if rt::truthy(&crate::compose::trouble::reads_as_trouble(&[self::_flat(&[v_text.clone()])?, V::None, rt::default(crate::compose::trouble::n::G_reads_as_trouble, 2)])?) {
        return Ok(V::None);
    }
    v_own = V::None;
    v_own_read = V::Bool(false);
    'l30: for x29 in rt::iter(&crate::memory::repeat::_recent_answers(&[v_memory.clone()])?)? {
        let w31 = x29;
        let u31 = rt::unpack(&w31, 3)?;
        v_back = u31[0].clone();
        v_asked = u31[1].clone();
        v_said = u31[2].clone();
        if rt::gt(&v_back, &V::Int(2))? {
            continue 'l30;
        }
        if (rt::gt(&v_back, &V::Int(1))? && !rt::truthy(&crate::memory::repeat::_about_the_same_thing(&[v_asked.clone(), v_said.clone(), v_memory.clone()])?)) {
            continue 'l30;
        }
        v_plain = self::_without_branches(&[v_said.clone()])?;
        if !rt::truthy(&v_plain) {
            if !rt::truthy(&v_own_read) {
                v_own = self::_the_thing_itself(&[v_detail.clone(), v_memory.clone()])?;
                v_own_read = V::Bool(true);
            }
            if rt::truthy(&v_own) {
                return Ok(V::tuple(vec![v_detail.clone(), v_said.clone(), v_own.clone(), V::Bool(true)]));
            }
            if rt::truthy(&self::_another_thing(&[v_detail.clone(), v_said.clone()])?) {
                v_worth = self::_what_it_is_worth(&[v_detail.clone(), v_memory.clone()])?;
                if rt::truthy(&v_worth) {
                    return Ok(V::tuple(vec![v_detail.clone(), v_said.clone(), v_worth.clone(), V::Bool(true)]));
                }
            }
            continue 'l30;
        }
        v_step = self::_step_about(&[v_plain.clone(), v_detail.clone()])?;
        if rt::truthy(&self::_a_count(&[v_detail.clone()])?) {
            v_step = { let o32 = self::_the_figure(&[v_plain.clone()])?; if rt::truthy(&o32) { o32 } else { v_step.clone() } };
        }
        if !rt::truthy(&v_step) {
            if !rt::truthy(&v_own_read) {
                v_own = self::_the_thing_itself(&[v_detail.clone(), v_memory.clone()])?;
                v_own_read = V::Bool(true);
            }
            if rt::truthy(&v_own) {
                return Ok(V::tuple(vec![v_detail.clone(), v_said.clone(), v_own.clone(), V::Bool(true)]));
            }
            if rt::truthy(&self::_another_thing(&[v_detail.clone(), v_said.clone()])?) {
                v_worth = self::_what_it_is_worth(&[v_detail.clone(), v_memory.clone()])?;
                if rt::truthy(&v_worth) {
                    return Ok(V::tuple(vec![v_detail.clone(), v_said.clone(), v_worth.clone(), V::Bool(true)]));
                }
            }
            if rt::truthy(&self::_asks_about_a_new_thing(&[v_text.clone(), v_detail.clone(), v_said.clone()])?) {
                continue 'l30;
            }
            if rt::truthy(&self::_is_a_span(&[v_detail.clone()])?) {
                v_step = { let o34 = self::_a_span_step(&[v_plain.clone(), v_detail.clone()])?; if rt::truthy(&o34) { o34 } else { { let o33 = self::_first_instruction(&[v_plain.clone()])?; if rt::truthy(&o33) { o33 } else { self::_opening_said(&[v_plain.clone()])? } } } };
            } else {
                v_step = self::_a_step(&[v_plain.clone(), V::Bool(false)])?;
                if (!rt::truthy(&v_step) && rt::truthy(&self::_says_where(&[v_detail.clone()])?)) {
                    v_step = { let o35 = self::_first_instruction(&[v_plain.clone()])?; if rt::truthy(&o35) { o35 } else { self::_opening_said(&[v_plain.clone()])? } };
                }
            }
        }
        if !rt::truthy(&v_step) {
            continue 'l30;
        }
        if rt::truthy(&crate::memory::repeat::_already_repeated(&[v_step.clone(), v_memory.clone()])?) {
            v_step = self::_first_clause(&[v_step.clone()])?;
            if (!rt::truthy(&v_step) || rt::truthy(&crate::memory::repeat::_already_repeated(&[v_step.clone(), v_memory.clone()])?)) {
                return Ok(V::None);
            }
        }
        return Ok(V::tuple(vec![v_detail.clone(), v_said.clone(), v_step.clone(), V::Bool(false)]));
    }
    return Ok(V::None);
}
static SIG_the_step_for: rt::Sig = rt::Sig { name: "the_step_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The time or frequency the line names and no thing, or None.
///
/// "mostly in the morning", "worse at night", "its most evenings", "like every couple of
/// months", "a couple of times a week": the whole line is when the thing happens. A line that
/// names a thing as well is that thing's question and not this one.
pub fn the_time_in_the_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_body = V::Undef;
    let mut v_opener = V::Undef;
    let mut v_stripped = V::Undef;
    let mut v_words = V::Undef;
    let mut v_idiom = V::Undef;
    let mut v_content = V::Undef;
    v_said = self::_flat(&[v_text.clone()])?;
    if (!rt::truthy(&v_said) || rt::contains(&v_said, rt::k(K + 3 /* ? */))? || rt::gt(&V::int(rt::len(&rt::split(&v_said)?)?), &rt::g(n::G_MOST_WORDS))?) {
        return Ok(V::None);
    }
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::method(&rt::g(n::G_SHOWS_OUT), "sub", &[rt::k(K + 4 /* from  */).clone(), rt::method(&rt::g(n::G_SHOWS_FROM), "sub", &[rt::k(K + 1 /*  */).clone(), v_said.clone()], &[])?], &[])?)?], &[])?;
    v_body = v_said.clone();
    'l37: for x36 in rt::iter(&V::tuple(vec![rt::g(n::G_ABOUT_OPEN), rt::g(n::G_LIKE_OPEN), rt::g(n::G_COPULA_OPEN), rt::g(n::G_PRONOUN_OPEN)]))? {
        v_opener = x36;
        v_stripped = rt::strip(&rt::method(&v_opener, "sub", &[rt::k(K + 1 /*  */).clone(), v_body.clone()], &[])?)?;
        if (rt::truthy(&v_stripped) && !rt::eq(&v_stripped, &v_body)) {
            v_body = v_stripped.clone();
            break 'l37;
        }
    }
    v_body = rt::strip(&rt::b(B::re_sub, &[rt::k(K + 17).clone(), rt::k(K + 1 /*  */).clone(), v_body.clone()], &[("flags", V::Int(2))])?)?;
    v_words = self::_words(&[v_body.clone()])?;
    if (!rt::truthy(&v_words) || rt::gt(&V::int(rt::len(&v_words)?), &rt::g(n::G_MOST_WORDS))?) {
        return Ok(V::None);
    }
    if { let mut r38 = false;
    'g38: for x39 in rt::iter(&rt::b(B::zip, &[rt::add(&V::list(vec![rt::k(K + 1 /*  */).clone()]), &v_words)?, v_words.clone()], &[])?)? {
    let u40 = rt::unpack(&x39, 2)?;
    let v_before = u40[0].clone();
    let v_word = u40[1].clone();
    if rt::truthy(&self::_a_verb(&[v_word.clone(), v_before.clone()])?) { r38 = true; break 'g38; }
    }
r38 } {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_GREETING), "match", &[rt::method(&v_body, "strip", &[rt::k(K + 11 /*  .,!;: */).clone()], &[])?], &[])?) {
        return Ok(V::None);
    }
    if rt::contains(&rt::g(n::G_A_DANGLING), &rt::index(&v_words, &V::Int(-1))?)? {
        return Ok(V::None);
    }
    if { let mut r41 = false;
    'g41: for x42 in rt::iter(&v_words)? {
    let v_word = x42;
    if (rt::contains(&rt::g(n::G_A_COUNT_WORD), &v_word)? || rt::truthy(&rt::method(&v_word, "isdigit", &[], &[])?)) { r41 = true; break 'g41; }
    }
r41 } {
        return Ok(V::None);
    }
    'l44: for x43 in rt::iter(&rt::g(n::G_A_TIME_IDIOM))? {
        v_idiom = x43;
        if rt::eq(&rt::lower(&rt::strip(&v_body)?)?, &v_idiom) {
            return Ok(rt::method(&v_body, "strip", &[rt::k(K + 11 /*  .,!;: */).clone()], &[])?);
        }
    }
    v_content = V::list({ let mut l45: Vec<V> = Vec::new();
    for x46 in rt::iter(&v_words)? {
    let v_word = x46;
    if !(!rt::contains(&rt::g(n::G_VAGUE), &v_word)? && !rt::contains(&rt::g(n::G_STATE), &v_word)? && !rt::contains(&rt::g(n::G_A_QUALIFIER), &v_word)? && !rt::contains(&rt::g(n::G_A_SMALL_WORD), &v_word)?) { continue; }
    l45.push(v_word.clone());
    }
l45 });
    if (!rt::truthy(&v_content) || !{ let mut r47 = true;
    'g47: for x48 in rt::iter(&v_content)? {
    let v_word = x48;
    if !rt::contains(&rt::g(n::G_TIME_WORDS), &v_word)? { r47 = false; break 'g47; }
    }
r47 }) {
        return Ok(V::None);
    }
    if !{ let mut r49 = false;
    'g49: for x50 in rt::iter(&v_content)? {
    let v_word = x50;
    if (rt::contains(&rt::g(n::G_TIME_OF_DAY), &v_word)? || rt::contains(&rt::g(n::G_FREQUENCY), &v_word)?) { r49 = true; break 'g49; }
    }
r49 } {
        return Ok(V::None);
    }
    return Ok(rt::method(&v_body, "strip", &[rt::k(K + 11 /*  .,!;: */).clone()], &[])?);
}
static SIG_the_time_in_the_line: rt::Sig = rt::Sig { name: "the_time_in_the_line", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The sentence of the answer that speaks of the same time, or None.
///
/// It is the better reply when there is one ("a cough that is worse at night ... that wakes you
/// at night"), because it answers the time with something about the time rather than with the
/// step that would have been given anyway.
pub fn _a_time_step(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_detail = a[1].clone();
    let mut v_named = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_here = V::Undef;
    v_named = V::list({ let mut l51: Vec<V> = Vec::new();
    for x52 in rt::iter(&self::_words(&[v_detail.clone()])?)? {
    let v_word = x52;
    if !rt::contains(&rt::g(n::G_TIME_WORDS), &v_word)? { continue; }
    l51.push(v_word.clone());
    }
l51 });
    if !rt::truthy(&v_named) {
        return Ok(V::None);
    }
    'l54: for x53 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 14 /* (?<=[.!?])\\s+ */).clone(), self::_flat(&[v_said.clone()])?], &[])?)? {
        v_sentence = x53;
        v_here = self::_words(&[v_sentence.clone()])?;
        if { let mut r55 = false;
        'g55: for x56 in rt::iter(&v_named)? {
        let v_word = x56;
        if rt::contains(&v_here, &v_word)? { r55 = true; break 'g55; }
        }
r55 } {
            v_sentence = rt::strip(&v_sentence)?;
            if (rt::truthy(&v_sentence) && rt::ge(&V::int(rt::len(&rt::split(&v_sentence)?)?), &V::Int(3))?) {
                return Ok(v_sentence.clone());
            }
        }
    }
    return Ok(V::None);
}
static SIG__a_time_step: rt::Sig = rt::Sig { name: "_a_time_step", params: &["said", "detail"], positional: 2, vararg: false, kwarg: false };

/// What the bot said to the turn before this one, or "" when it has said nothing yet.
///
/// The line being answered is skipped by its own words, because the store writes the turn down
/// as it goes and a reader asking about the chat runs while that turn is in progress. A turn with
/// no line of the person's in it is not an exchange, so it is skipped too.
pub fn _the_answer_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_here = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_reply = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&{ let o58 = v_memory.clone(); if rt::truthy(&o58) { o58 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 18 /* turns */))? } else { V::None };
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_here = rt::method(&rt::lower(&self::_flat(&[v_text.clone()])?)?, "rstrip", &[rt::k(K + 19 /* .!?,  */).clone()], &[])?;
    'l60: for x59 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_turn = x59;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l60;
        }
        v_said = rt::method(&rt::lower(&self::_flat(&[rt::get(&v_turn, rt::k(K + 20 /* user */))?])?)?, "rstrip", &[rt::k(K + 19 /* .!?,  */).clone()], &[])?;
        if (!rt::truthy(&v_said) || (rt::truthy(&v_here) && rt::eq(&v_said, &v_here))) {
            continue 'l60;
        }
        v_reply = self::_flat(&[rt::get(&v_turn, rt::k(K + 21 /* bot */))?])?;
        if rt::truthy(&v_reply) {
            return Ok(v_reply.clone());
        }
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__the_answer_before: rt::Sig = rt::Sig { name: "_the_answer_before", params: &["memory", "text"], positional: 2, vararg: false, kwarg: false };

/// The time named, the answer it belongs to and the step to hand back, or None.
///
/// Only the answer one turn back counts, for the same reason as `the_step_for`: an older answer
/// is a different thing they may have moved on from. An answer with nothing to do in it hands
/// nothing back, and the line is left to the composer rather than answered with the paragraph
/// it already had.
pub fn the_step_for_a_time(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_detail = V::Undef;
    let mut v_said = V::Undef;
    let mut v_plain = V::Undef;
    let mut v_step = V::Undef;
    if !rt::truthy(&v_memory) {
        return Ok(V::None);
    }
    v_detail = self::the_time_in_the_line(&[v_text.clone()])?;
    if !rt::truthy(&v_detail) {
        return Ok(V::None);
    }
    let _ = rt::import_from(crate::compose::ID, "trouble")?;
    if rt::truthy(&crate::compose::trouble::reads_as_trouble(&[self::_flat(&[v_text.clone()])?, V::None, rt::default(crate::compose::trouble::n::G_reads_as_trouble, 2)])?) {
        return Ok(V::None);
    }
    v_said = self::_the_answer_before(&[v_memory.clone(), v_text.clone()])?;
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(crate::memory::repeat::n::G_NEXT_STEP_EMERGENCY), "search", &[v_said.clone()], &[])?) {
        return Ok(V::None);
    }
    v_plain = { let o61 = self::_without_branches(&[v_said.clone()])?; if rt::truthy(&o61) { o61 } else { self::_flat(&[v_said.clone()])? } };
    v_step = { let o63 = self::_a_time_step(&[v_plain.clone(), v_detail.clone()])?; if rt::truthy(&o63) { o63 } else { { let o62 = self::_first_instruction(&[v_plain.clone()])?; if rt::truthy(&o62) { o62 } else { self::_a_step(&[v_plain.clone(), V::Bool(false)])? } } } };
    if !rt::truthy(&v_step) {
        return Ok(V::None);
    }
    if rt::truthy(&crate::memory::repeat::_already_repeated(&[v_step.clone(), v_memory.clone()])?) {
        v_step = self::_first_clause(&[v_step.clone()])?;
        if (!rt::truthy(&v_step) || rt::truthy(&crate::memory::repeat::_already_repeated(&[v_step.clone(), v_memory.clone()])?)) {
            return Ok(V::None);
        }
    }
    return Ok(V::tuple(vec![v_detail.clone(), v_said.clone(), v_step.clone(), V::Bool(false)]));
}
static SIG_the_step_for_a_time: rt::Sig = rt::Sig { name: "the_step_for_a_time", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether the detail is a number of people or portions, not a part of the thing.
pub fn _a_count(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_detail = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_COUNTED_DETAIL), "match", &[self::_flat(&[v_detail.clone()])?], &[])?)));
}
static SIG__a_count: rt::Sig = rt::Sig { name: "_a_count", params: &["detail"], positional: 1, vararg: false, kwarg: false };

/// The sentence of the answer that carries the figure, or None.
pub fn _the_figure(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_sentence = V::Undef;
    'l65: for x64 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 14 /* (?<=[.!?])\\s+ */).clone(), self::_flat(&[v_said.clone()])?], &[])?)? {
        v_sentence = x64;
        v_sentence = rt::strip(&v_sentence)?;
        if (rt::truthy(&v_sentence) && rt::truthy(&rt::method(&rt::g(n::G_FIGURED), "search", &[v_sentence.clone()], &[])?)) {
            return Ok(v_sentence.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_figure: rt::Sig = rt::Sig { name: "_the_figure", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The words of the line that name something, with a plural ending taken off.
///
/// A line made only of short words ("what should i put out") names no part of the answer: "put"
/// and "out" are how a thing is done, and the clause they land on is about one item of a list
/// rather than the part asked about - the bird answer came back "Put out water too", which
/// answers a question about water and not the one asked. So a word of four letters is needed
/// before any of this counts, and such a line is left to answer for itself.
pub fn _the_carrying_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    if !{ let mut r66 = false;
    'g66: for x67 in rt::iter(&self::_words(&[v_text.clone()])?)? {
    let v_word = x67;
    if !!rt::contains(&rt::g(n::G_ASKING), &v_word)? { continue; }
    if rt::gt(&V::int(rt::len(&v_word)?), &V::Int(3))? { r66 = true; break 'g66; }
    }
r66 } {
        return Ok(V::list(vec![]));
    }
    return Ok(V::list({ let mut l68: Vec<V> = Vec::new();
    for x69 in rt::iter(&self::_words(&[v_text.clone()])?)? {
    let v_word = x69;
    if !(!rt::contains(&rt::g(n::G_ASKING), &v_word)? && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))?) { continue; }
    l68.push(rt::method(&v_word, "rstrip", &[rt::k(K + 22 /* s */).clone()], &[])?);
    }
l68 }));
}
static SIG__the_carrying_words: rt::Sig = rt::Sig { name: "_the_carrying_words", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The sentence, or the clause of it, that holds the words asked about, or "".
pub fn _the_clause_that_holds(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_wanted = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_here = V::Undef;
    let mut v_clauses = V::Undef;
    let mut v_best = V::Undef;
    let mut v_held = V::Undef;
    v_wanted = rt::b(B::set, &[v_words.clone()], &[])?;
    'l71: for x70 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 14 /* (?<=[.!?])\\s+ */).clone(), self::_flat(&[v_said.clone()])?], &[])?)? {
        v_sentence = x70;
        v_here = V::set({ let mut t72 = rt::Set::default();
        for x73 in rt::iter(&self::_words(&[v_sentence.clone()])?)? {
        let v_word = x73;
        let y72 = rt::method(&v_word, "rstrip", &[rt::k(K + 22 /* s */).clone()], &[])?;
        rt::set_put(&mut t72, y72)?;
        }
t72 });
        if !rt::meets(&v_wanted, &v_here)? {
            continue 'l71;
        }
        v_clauses = V::list({ let mut l74: Vec<V> = Vec::new();
        for x75 in rt::iter(&self::_clauses(&[v_sentence.clone()])?)? {
        let v_piece = x75;
        if !rt::truthy(&rt::method(&v_piece, "strip", &[rt::k(K + 23 /*  ,;:- */).clone()], &[])?) { continue; }
        l74.push(rt::method(&v_piece, "strip", &[rt::k(K + 23 /*  ,;:- */).clone()], &[])?);
        }
l74 });
        v_best = rt::b(B::max, &[v_clauses.clone()], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["piece"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_wanted = v_wanted.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
        let _depth = rt::enter()?;
        let mut v_piece = a[0].clone();
        Ok(V::int(rt::len(&rt::bit_and(&v_wanted, &V::set({ let mut t76 = rt::Set::default();
        for x77 in rt::iter(&self::_words(&[v_piece.clone()])?)? {
        let v_w = x77;
        let y76 = rt::method(&v_w, "rstrip", &[rt::k(K + 22 /* s */).clone()], &[])?;
        rt::set_put(&mut t76, y76)?;
        }
t76 }))?)?))
}) }), ("default", rt::k(K + 1 /*  */).clone())])?;
        v_held = rt::bit_and(&v_wanted, &V::set({ let mut t78 = rt::Set::default();
        for x79 in rt::iter(&self::_words(&[v_best.clone()])?)? {
        let v_word = x79;
        let y78 = rt::method(&v_word, "rstrip", &[rt::k(K + 22 /* s */).clone()], &[])?;
        rt::set_put(&mut t78, y78)?;
        }
t78 }))?;
        if (!rt::truthy(&v_held) || !rt::truthy(&v_best)) {
            continue 'l71;
        }
        v_best = rt::strip(&rt::method(&rt::g(n::G_JOIN_LEAD), "sub", &[rt::k(K + 1 /*  */).clone(), v_best.clone()], &[])?)?;
        if rt::lt(&V::int(rt::len(&rt::split(&v_best)?)?), &V::Int(4))? {
            v_best = rt::method(&rt::method(&rt::g(n::G_JOIN_LEAD), "sub", &[rt::k(K + 1 /*  */).clone(), self::_flat(&[v_sentence.clone()])?], &[])?, "strip", &[rt::k(K + 23 /*  ,;:- */).clone()], &[])?;
        }
        if (!rt::truthy(&v_best) || rt::gt(&V::int(rt::len(&rt::split(&v_best)?)?), &rt::g(n::G_A_PART_WORDS))?) {
            continue 'l71;
        }
        return Ok(rt::add(&rt::method(&rt::slice(&v_best, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_best, &V::Int(1), &V::None, &V::None)?)?);
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__the_clause_that_holds: rt::Sig = rt::Sig { name: "_the_clause_that_holds", params: &["words", "said"], positional: 2, vararg: false, kwarg: false };

/// The reply when the line asks about a part of the answer one turn back, or "".
///
/// The line has to ask, has to name no thing of its own - every word of it that carries meaning
/// is a word of that answer - and the answer has to hold a sentence or a clause with those words
/// in it. Anything else is a new question, and this reader passes.
pub fn the_part_of_the_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_carrying = V::Undef;
    let mut v_answer = V::Undef;
    let mut v_back = V::Undef;
    let mut v__asked = V::Undef;
    let mut v_said_before = V::Undef;
    let mut v_there = V::Undef;
    let mut v_clause = V::Undef;
    v_said = self::_flat(&[v_text.clone()])?;
    if (!rt::truthy(&v_said) || rt::gt(&V::int(rt::len(&rt::split(&v_said)?)?), &rt::g(n::G_MOST_WORDS))? || !rt::truthy(&rt::method(&rt::g(n::G_ASKS_A_PART), "match", &[v_said.clone()], &[])?)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_carrying = self::_the_carrying_words(&[v_said.clone()])?;
    if !rt::truthy(&v_carrying) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    let _ = rt::import_from(crate::compose::ID, "trouble")?;
    if rt::truthy(&crate::compose::trouble::reads_as_trouble(&[v_said.clone(), V::None, rt::default(crate::compose::trouble::n::G_reads_as_trouble, 2)])?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_answer = rt::k(K + 1 /*  */).clone();
    'l81: for x80 in rt::iter(&crate::memory::repeat::_recent_answers(&[v_memory.clone()])?)? {
        let w82 = x80;
        let u82 = rt::unpack(&w82, 3)?;
        v_back = u82[0].clone();
        v__asked = u82[1].clone();
        v_said_before = u82[2].clone();
        if rt::gt(&v_back, &V::Int(1))? {
            break 'l81;
        }
        if rt::truthy(&v_said_before) {
            v_answer = rt::str(&v_said_before);
            break 'l81;
        }
    }
    if !rt::truthy(&v_answer) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_there = V::set({ let mut t83 = rt::Set::default();
    for x84 in rt::iter(&self::_words(&[v_answer.clone()])?)? {
    let v_word = x84;
    let y83 = rt::method(&v_word, "rstrip", &[rt::k(K + 22 /* s */).clone()], &[])?;
    rt::set_put(&mut t83, y83)?;
    }
t83 });
    if { let mut r85 = false;
    'g85: for x86 in rt::iter(&v_carrying)? {
    let v_word = x86;
    if !rt::contains(&v_there, &v_word)? { r85 = true; break 'g85; }
    }
r85 } {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_clause = self::_the_clause_that_holds(&[v_carrying.clone(), v_answer.clone()])?;
    if !rt::truthy(&v_clause) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if rt::truthy(&crate::memory::repeat::_already_repeated(&[v_clause.clone(), v_memory.clone()])?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    return Ok(if rt::truthy(&rt::method(&v_clause, "endswith", &[rt::k(K + 15).clone()], &[])?) { v_clause.clone() } else { rt::add(&v_clause, rt::k(K + 16 /* . */))? });
}
static SIG_the_part_of_the_answer: rt::Sig = rt::Sig { name: "the_part_of_the_answer", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when `answer_for` will answer this line: the answer just given has its step.
pub fn answers_the_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    return Ok(V::Bool((!rt::is_none(&self::the_step_for(&[v_text.clone(), v_memory.clone()])?) || !rt::is_none(&self::the_step_for_a_time(&[v_text.clone(), v_memory.clone()])?))));
}
static SIG_answers_the_line: rt::Sig = rt::Sig { name: "answers_the_line", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The reply for a detail added to the answer just given, or None.
///
/// Only the answer one turn back counts: an older answer is a different thing they may have
/// moved on from, which is `repeat`'s call, not this one's.
pub fn answer_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_found = V::Undef;
    let mut v_a_time = V::Undef;
    let mut v_a_part = V::Undef;
    let mut v_detail = V::Undef;
    let mut v_said = V::Undef;
    let mut v_step = V::Undef;
    let mut v_whole = V::Undef;
    let mut v_framed = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_leads = V::Undef;
    v_found = self::the_step_for(&[v_text.clone(), v_memory.clone()])?;
    v_a_time = V::Bool(false);
    if rt::is_none(&v_found) {
        v_found = self::the_step_for_a_time(&[v_text.clone(), v_memory.clone()])?;
        v_a_time = V::Bool(!rt::is_none(&v_found));
    }
    if rt::is_none(&v_found) {
        v_a_part = self::the_part_of_the_answer(&[v_text.clone(), v_memory.clone()])?;
        if rt::truthy(&v_a_part) {
            return Ok(crate::memory::repeat::_handed_back(&[v_memory.clone(), v_a_part.clone()])?);
        }
        return Ok(V::None);
    }
    let w87 = v_found.clone();
    let u87 = rt::unpack(&w87, 4)?;
    v_detail = u87[0].clone();
    v_said = u87[1].clone();
    v_step = u87[2].clone();
    v_whole = u87[3].clone();
    if (rt::truthy(&v_whole) && rt::truthy(&self::_the_same_answer_as_the_one_it_narrows(&[v_step.clone(), v_said.clone()])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&v_whole) {
        v_framed = crate::memory::again::a_thing_of_the_answer(&[v_step.clone(), v_text.clone(), v_memory.clone()])?;
        let _ = crate::memory::repeat::_handed_back(&[v_memory.clone(), v_step.clone()])?;
        return Ok({ let o88 = v_framed.clone(); if rt::truthy(&o88) { o88 } else { v_step.clone() } });
    }
    v_thing = { let o89 = rt::strip(&rt::method(&rt::g(n::G_PREPOSITION), "sub", &[rt::k(K + 1 /*  */).clone(), v_detail.clone()], &[])?)?; if rt::truthy(&o89) { o89 } else { v_detail.clone() } };
    if rt::truthy(&v_a_time) {
        v_reply = rt::method(&crate::compose::pick(&[rt::g(n::G_LEADS_FOR_A_TIME), v_memory.clone(), v_text.clone()])?, "format", &[], &[("detail_cap", self::_capital(&[v_detail.clone()])?), ("thing", v_thing.clone()), ("step", self::_capital(&[v_step.clone()])?), ("step_low", rt::add(&rt::lower(&rt::slice(&v_step, &V::None, &V::Int(1), &V::None)?)?, &rt::slice(&v_step, &V::Int(1), &V::None, &V::None)?)?)])?;
        return Ok(crate::memory::repeat::_handed_back(&[v_memory.clone(), v_reply.clone()])?);
    }
    v_leads = if !rt::eq(&v_thing, &v_detail) { rt::g(n::G_LEADS_LEAD) } else { rt::g(n::G_LEADS_FOR) };
    v_reply = rt::method(&crate::compose::pick(&[v_leads.clone(), v_memory.clone(), v_text.clone()])?, "format", &[], &[("detail_cap", self::_capital(&[v_detail.clone()])?), ("thing", v_thing.clone()), ("step", self::_capital(&[v_step.clone()])?)])?;
    return Ok(crate::memory::repeat::_handed_back(&[v_memory.clone(), v_reply.clone()])?);
}
static SIG_answer_for: rt::Sig = rt::Sig { name: "answer_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The bot's last reply when it was an answer with a step in it, or "".
pub fn _the_answer_just_given(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_said = V::Undef;
    v_turns = V::list({ let mut l90: Vec<V> = Vec::new();
    for x91 in rt::iter(&{ let o92 = rt::get(&v_memory, rt::k(K + 18 /* turns */))?; if rt::truthy(&o92) { o92 } else { V::list(vec![]) } })? {
    let v_turn = x91;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l90.push(v_turn.clone());
    }
l90 });
    if !rt::truthy(&v_turns) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_last = rt::index(&v_turns, &V::Int(-1))?;
    if !rt::contains(&rt::g(n::G_STEP_ANSWERS), &rt::get(&v_last, rt::k(K + 24 /* module */))?)? {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_said = rt::strip(&rt::str(&{ let o93 = rt::get(&v_last, rt::k(K + 21 /* bot */))?; if rt::truthy(&o93) { o93 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if (rt::lt(&V::int(rt::len(&v_said)?), &rt::g(n::G_A_STEP_ANSWER))? || rt::truthy(&rt::method(&rt::method(&v_said, "rstrip", &[], &[])?, "endswith", &[rt::k(K + 3 /* ? */).clone()], &[])?)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    return Ok(v_said.clone());
}
static SIG__the_answer_just_given: rt::Sig = rt::Sig { name: "_the_answer_just_given", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The step with its capital taken off where it carries on a sentence: "Start with ..." ->
/// "start with ...". An opening that is all capitals is a name and stays ("CO2", "RG"), so it is
/// only ever the first letter and only when the first two are not both capitals.
///
/// Every lead here continues into the step - "For that one, start with a plunger" - and a step
/// left with its capital in it reads as a new sentence inside the sentence: "For that one, Start
/// with a plunger over the plughole with a little water in the bowl."
pub fn _bare_step(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_step = a[0].clone();
    if (rt::gt(&V::int(rt::len(&v_step)?), &V::Int(1))? && rt::eq(&rt::slice(&v_step, &V::None, &V::Int(2), &V::None)?, &rt::method(&rt::slice(&v_step, &V::None, &V::Int(2), &V::None)?, "upper", &[], &[])?)) {
        return Ok(v_step.clone());
    }
    return Ok(rt::add(&rt::lower(&rt::slice(&v_step, &V::None, &V::Int(1), &V::None)?)?, &rt::slice(&v_step, &V::Int(1), &V::None, &V::None)?)?);
}
static SIG__bare_step: rt::Sig = rt::Sig { name: "_bare_step", params: &["step"], positional: 1, vararg: false, kwarg: false };

/// The step of the answer just given, when the line asks about it and names no thing, or None.
///
/// Returned framed rather than bare, so it reads as the answer it is and not as an answer given
/// twice: "For that, run a hot 60C or 90C service wash with a washing-machine cleaner."
pub fn the_plain_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    let mut v_answer = V::Undef;
    let mut v_step = V::Undef;
    let mut v_when = V::Undef;
    let mut v_reply = V::Undef;
    if !rt::truthy(&v_memory) {
        return Ok(V::None);
    }
    v_said = self::_flat(&[v_text.clone()])?;
    v_words = rt::split(&rt::lower(&v_said)?)?;
    if (!rt::truthy(&v_words) || rt::gt(&V::int(rt::len(&v_words)?), &rt::g(n::G_MOST_WORDS))? || !rt::truthy(&rt::method(&rt::g(n::G_PLAIN_ASK), "match", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_QUANTITY_ASK), "search", &[v_said.clone()], &[])?) {
        return Ok(V::None);
    }
    'l95: for x94 in rt::iter(&v_words)? {
        v_word = x94;
        if !rt::contains(&rt::g(n::G_ASK_ONLY), &rt::method(&v_word, "strip", &[rt::k(K + 25 /* ?,.!;: */).clone()], &[])?)? {
            return Ok(V::None);
        }
    }
    v_answer = self::_the_answer_just_given(&[v_memory.clone()])?;
    if !rt::truthy(&v_answer) {
        return Ok(V::None);
    }
    v_step = { let o96 = self::_a_step(&[v_answer.clone(), V::Bool(false)])?; if rt::truthy(&o96) { o96 } else { self::_first_instruction(&[v_answer.clone()])? } };
    if (!rt::truthy(&v_step) || rt::lt(&V::int(rt::len(&rt::split(&v_step)?)?), &V::Int(2))?) {
        return Ok(V::None);
    }
    if rt::truthy(&crate::memory::repeat::_handed_back_already(&[v_step.clone(), v_memory.clone()])?) {
        return Ok(V::None);
    }
    v_when = rt::method(&rt::g(n::G_A_WHEN), "search", &[v_said.clone()], &[])?;
    if rt::truthy(&v_when) {
        v_reply = rt::add(&rt::add(&self::_capital(&[rt::method(&v_when, "group", &[V::Int(1)], &[])?])?, rt::k(K + 26 /*  -  */))?, &self::_bare_step(&[v_step.clone()])?)?;
    } else {
        v_reply = rt::method(&crate::compose::pick(&[rt::g(n::G_PLAIN_LEADS), v_memory.clone(), v_text.clone()])?, "format", &[], &[("step", self::_bare_step(&[v_step.clone()])?)])?;
    }
    return Ok(crate::memory::repeat::_handed_back(&[v_memory.clone(), v_reply.clone()])?);
}
static SIG_the_plain_ask: rt::Sig = rt::Sig { name: "the_plain_ask", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The move cut where a clause ends, ignoring a comma inside brackets.
pub fn _clauses(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_move = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_piece = V::Undef;
    let mut v_depth = V::Undef;
    let mut v_chunk = V::Undef;
    let p97_0 = V::list(vec![]);
    let p97_1 = V::list(vec![]);
    let p97_2 = V::Int(0);
    v_out = p97_0;
    v_piece = p97_1;
    v_depth = p97_2;
    'l99: for x98 in rt::iter(&rt::method(&rt::g(n::G_CLAUSE), "split", &[v_move.clone()], &[])?)? {
        v_chunk = x98;
        let z100 = rt::sub(&rt::method(&v_chunk, "count", &[rt::k(K + 27 /* ( */).clone()], &[])?, &rt::method(&v_chunk, "count", &[rt::k(K + 28 /* ) */).clone()], &[])?)?;
        rt::iadd(&mut v_depth, &z100)?;
        if (rt::truthy(&v_piece) && rt::truthy(&v_depth)) {
            let _ = rt::method(&v_piece, "append", &[v_chunk.clone()], &[])?;
            continue 'l99;
        }
        if rt::truthy(&v_piece) {
            let _ = rt::method(&v_out, "append", &[rt::method(rt::k(K + 29 /* ,  */), "join", &[v_piece.clone()], &[])?], &[])?;
            v_piece = V::list(vec![]);
        }
        v_piece = V::list(vec![v_chunk.clone()]);
    }
    if rt::truthy(&v_piece) {
        let _ = rt::method(&v_out, "append", &[rt::method(rt::k(K + 29 /* ,  */), "join", &[v_piece.clone()], &[])?], &[])?;
    }
    return Ok(v_out.clone());
}
static SIG__clauses: rt::Sig = rt::Sig { name: "_clauses", params: &["move"], positional: 1, vararg: false, kwarg: false };

/// The shortest form of a step: its first clause, with a full stop.
pub fn _first_clause(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_step = a[0].clone();
    let mut v_pieces = V::Undef;
    v_pieces = V::list({ let mut l101: Vec<V> = Vec::new();
    for x102 in rt::iter(&self::_clauses(&[rt::method(&v_step, "rstrip", &[rt::k(K + 16 /* . */).clone()], &[])?])?)? {
    let v_p = x102;
    if !rt::truthy(&rt::method(&v_p, "strip", &[rt::k(K + 30 /*  ,;:-. */).clone()], &[])?) { continue; }
    l101.push(rt::method(&v_p, "strip", &[rt::k(K + 30 /*  ,;:-. */).clone()], &[])?);
    }
l101 });
    if !rt::truthy(&v_pieces) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    return Ok(rt::add(&rt::index(&v_pieces, &V::Int(0))?, rt::k(K + 16 /* . */))?);
}
static SIG__first_clause: rt::Sig = rt::Sig { name: "_first_clause", params: &["step"], positional: 1, vararg: false, kwarg: false };

/// Whether a clause is one item of a list of things, or a thing a dash-group qualifies.
///
/// The tent answer lists the kit ("Tent with its pegs and a mallet, a sleeping bag and a mat -
/// a foam or inflatable one"), so the clause that names the sleeping bag is one item of a list
/// and the qualifier after the dash is what to look for. The condensation answer names the
/// bedroom in a sentence of its own ("A dehumidifier helps in a bedroom that gets it badly"),
/// which says what helps, not what to do first - and a detail gets the move, not a description.
pub fn _one_of_a_list(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clauses = a[0].clone();
    let mut v_groups = a[1].clone();
    let mut v_at = a[2].clone();
    return Ok(V::Bool((rt::gt(&V::int(rt::len(&v_clauses)?), &V::Int(1))? || rt::lt(&rt::add(&v_at, &V::Int(1))?, &V::int(rt::len(&v_groups)?))?)));
}
static SIG__one_of_a_list: rt::Sig = rt::Sig { name: "_one_of_a_list", params: &["clauses", "groups", "at"], positional: 3, vararg: false, kwarg: false };

/// The word the detail names its thing with: "a helmet" -> "helmet", "in a rented flat" ->
/// "flat" (the last word that says something, since English puts the thing last).
pub fn _head_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_detail = a[0].clone();
    let mut v_words = V::Undef;
    v_words = V::list({ let mut l103: Vec<V> = Vec::new();
    for x104 in rt::iter(&self::_words(&[rt::method(&rt::g(n::G_PREPOSITION), "sub", &[rt::k(K + 1 /*  */).clone(), v_detail.clone()], &[])?])?)? {
    let v_w = x104;
    if !!rt::contains(&rt::g(n::G_VAGUE), &v_w)? { continue; }
    l103.push(v_w.clone());
    }
l103 });
    return Ok(if rt::truthy(&v_words) { rt::index(&v_words, &V::Int(-1))? } else { rt::k(K + 1 /*  */).clone() });
}
static SIG__head_word: rt::Sig = rt::Sig { name: "_head_word", params: &["detail"], positional: 1, vararg: false, kwarg: false };

/// The words the chat's thing can be named by, best first.
///
/// The subject the store keeps is the best of them ("used bike" -> bike), but it is not always a
/// thing: "what should i look for in a used bike" files the subject as "look", so the words of
/// the last ask and of the answer it got are read too, and a word in both of those is the thing
/// the chat is about before any other.
pub fn _subject_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_said = V::Undef;
    let mut v_out = V::Undef;
    let mut v_source = V::Undef;
    let mut v_word = V::Undef;
    let mut v_seen = V::Undef;
    let mut v_both = V::Undef;
    let mut v_rest = V::Undef;
    let _ = rt::import_from(crate::memory::ID, "topics")?;
    v_turns = V::list({ let mut l105: Vec<V> = Vec::new();
    for x106 in rt::iter(&{ let o107 = rt::get(&v_memory, rt::k(K + 18 /* turns */))?; if rt::truthy(&o107) { o107 } else { V::list(vec![]) } })? {
    let v_t = x106;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l105.push(v_t.clone());
    }
l105 });
    v_asked = if rt::truthy(&v_turns) { rt::str(&{ let o108 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 20 /* user */))?; if rt::truthy(&o108) { o108 } else { rt::k(K + 1 /*  */).clone() } }) } else { rt::k(K + 1 /*  */).clone() };
    v_said = if rt::truthy(&v_turns) { rt::str(&{ let o109 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 21 /* bot */))?; if rt::truthy(&o109) { o109 } else { rt::k(K + 1 /*  */).clone() } }) } else { rt::k(K + 1 /*  */).clone() };
    v_out = V::list(vec![]);
    'l112: for x110 in rt::iter(&V::tuple(vec![{ let o111 = crate::memory::topics::subject(&[v_memory.clone()])?; if rt::truthy(&o111) { o111 } else { rt::k(K + 1 /*  */).clone() } }, v_asked.clone()]))? {
        v_source = x110;
        'l114: for x113 in rt::iter(&rt::split(&v_source)?)? {
            v_word = x113;
            v_word = rt::b(B::re_sub, &[rt::k(K + 31 /* [^a-z] */).clone(), rt::k(K + 1 /*  */).clone(), rt::lower(&v_word)?], &[])?;
            if (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))? && !rt::contains(&rt::g(n::G_VAGUE), &v_word)? && !rt::contains(&rt::g(crate::memory::topics::n::G_STOPWORDS), &v_word)?) {
                let _ = rt::method(&v_out, "append", &[v_word.clone()], &[])?;
            }
        }
    }
    let p115_0 = rt::b(B::set, &[], &[])?;
    let p115_1 = V::list(vec![]);
    let p115_2 = V::list(vec![]);
    v_seen = p115_0;
    v_both = p115_1;
    v_rest = p115_2;
    'l117: for x116 in rt::iter(&v_out)? {
        v_word = x116;
        if rt::contains(&v_seen, &v_word)? {
            continue 'l117;
        }
        let _ = rt::method(&v_seen, "add", &[v_word.clone()], &[])?;
        let _ = rt::method(&if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 32 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 32 /* \\b */))?, rt::lower(&v_said)?], &[])?) { v_both.clone() } else { v_rest.clone() }, "append", &[v_word.clone()], &[])?;
    }
    return Ok(rt::slice(&rt::add(&v_both, &v_rest)?, &V::None, &V::Int(6), &V::None)?);
}
static SIG__subject_words: rt::Sig = rt::Sig { name: "_subject_words", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The text of an entry, or "" when there is none to say (a callable is not read here).
pub fn _the_entry_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_found = a[0].clone();
    let mut v_reply = V::Undef;
    v_reply = if !rt::is_none(&v_found) { rt::b(B::getattr_, &[v_found.clone(), rt::k(K + 33 /* reply */).clone(), rt::k(K + 1 /*  */).clone()], &[])? } else { rt::k(K + 1 /*  */).clone() };
    return Ok(if rt::isa(&v_reply, &[B::str]) { v_reply.clone() } else { rt::k(K + 1 /*  */).clone() });
}
static SIG__the_entry_reply: rt::Sig = rt::Sig { name: "_the_entry_reply", params: &["found"], positional: 1, vararg: false, kwarg: false };

/// True when the detail names something the answer in hand never speaks of.
///
/// The answer given is asked as well as the thing named, because a detail about a part of the
/// answer can be said in another way ("the bedroom ones" after a paragraph about a cold bedroom)
/// and that is still the same answer's detail. What is left is a thing of its own.
pub fn _another_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_detail = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_want = V::Undef;
    let mut v_have = V::Undef;
    if (!rt::truthy(&self::_head_word(&[v_detail.clone()])?) || rt::contains(&rt::g(n::G_NOT_A_THING), &self::_head_word(&[v_detail.clone()])?)?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_PREPOSITION), "match", &[self::_flat(&[v_detail.clone()])?], &[])?) {
        return Ok(V::Bool(false));
    }
    v_want = V::set({ let mut t118 = rt::Set::default();
    for x119 in rt::iter(&self::_words(&[v_detail.clone()])?)? {
    let v_word = x119;
    if !!rt::contains(&rt::g(n::G_VAGUE), &v_word)? { continue; }
    let y118 = { let o120 = rt::method(&v_word, "rstrip", &[rt::k(K + 22 /* s */).clone()], &[])?; if rt::truthy(&o120) { o120 } else { v_word.clone() } };
    rt::set_put(&mut t118, y118)?;
    }
t118 });
    v_have = V::set({ let mut t121 = rt::Set::default();
    for x122 in rt::iter(&self::_words(&[v_said.clone()])?)? {
    let v_word = x122;
    let y121 = { let o123 = rt::method(&v_word, "rstrip", &[rt::k(K + 22 /* s */).clone()], &[])?; if rt::truthy(&o123) { o123 } else { v_word.clone() } };
    rt::set_put(&mut t121, y121)?;
    }
t121 });
    if (!rt::truthy(&v_want) || rt::meets(&v_want, &v_have)?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__another_thing: rt::Sig = rt::Sig { name: "_another_thing", params: &["detail", "said"], positional: 2, vararg: false, kwarg: false };

/// "What about a dehumidifier" is the question "is one worth it", when the base keeps a card so.
///
/// A thing named on its own is asked about the way people ask about a thing they might buy or
/// take up, and the base keeps those cards under that ask ("should i get a dehumidifier" reaches
/// the appliance card, "a dehumidifier" on its own reaches nothing). Only an answer that opens by
/// naming the thing is taken, so a card about something else cannot be handed over this way.
pub fn _what_it_is_worth(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_detail = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_head = V::Undef;
    let mut v_understood = V::Undef;
    let mut v_found = V::Undef;
    let mut v_reply = V::Undef;
    v_head = self::_head_word(&[v_detail.clone()])?;
    if !rt::truthy(&v_head) {
        return Ok(V::None);
    }
    let r124: Result<(), rt::Exc> = 't124: {
        let _ = rt::tr!('t124, rt::import_from(crate::understanding::ID, "understand"));
        let _ = rt::tr!('t124, rt::import_from(crate::knowledge::ID, "lookup"));
        let _ = rt::tr!('t124, rt::import_from(crate::modules::ID, "answers"));
        v_understood = { let o126 = rt::tr!('t124, crate::understanding::understand(&[rt::tr!('t124, rt::add(rt::k(K + 34 /* should i get  */), &v_detail)), V::dict(rt::Dict::default())])); if rt::truthy(&o126) { o126 } else { V::dict(rt::Dict::default()) } };
        v_found = rt::tr!('t124, crate::knowledge::lookup::find(&[v_understood.clone(), V::None, V::None, V::Bool(false)]));
        v_reply = rt::tr!('t124, crate::modules::answers::_payload(&[v_found.clone(), v_memory.clone(), v_understood.clone()]));
        Ok(())
    };
    if let Err(e124) = r124 {
        {
            return Ok(V::None);
        }
    }
    if !rt::truthy(&self::_says_about(&[v_reply.clone(), v_head.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&crate::memory::repeat::_already_repeated(&[v_reply.clone(), v_memory.clone()])?) {
        return Ok(V::None);
    }
    return Ok(v_reply.clone());
}
static SIG__what_it_is_worth: rt::Sig = rt::Sig { name: "_what_it_is_worth", params: &["detail", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when an entry's answer is about the thing itself, and says so as it opens.
pub fn _says_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_head = a[1].clone();
    let mut v_first = V::Undef;
    if (!rt::isa(&v_reply, &[B::str]) || rt::lt(&V::int(rt::len(&v_reply)?), &V::Int(40))?) {
        return Ok(V::Bool(false));
    }
    v_first = rt::index(&rt::b(B::re_split, &[rt::k(K + 14 /* (?<=[.!?])\\s+ */).clone(), rt::strip(&v_reply)?], &[])?, &V::Int(0))?;
    return Ok(V::Bool(rt::contains(&rt::lower(&v_first)?, &v_head)?));
}
static SIG__says_about: rt::Sig = rt::Sig { name: "_says_about", params: &["reply", "head"], positional: 2, vararg: false, kwarg: false };

/// The knowledge base's answer for the thing the detail names, asked beside the subject.
///
/// A follow-up can name a thing of its own rather than a part of the answer, and the answer's
/// step is then not its answer: "ive got about 400 pounds for a used bike" / "what should i look
/// for" / "and what about a helmet" was replied "Same answer for a helmet: Check the frame for
/// cracks and dents around the welds", which is the answer to a different purchase under the
/// helmet's name. A friend answers about the helmet. The knowledge base keeps an entry for the
/// two things together ("bike helmet"), so the thing is asked about with a word of the subject
/// joined to it, and only an answer that names the thing itself is taken: "puppy biting" reaches
/// the chewing entry, which never says "biting", and that is the answer already on the screen.
pub fn _the_thing_itself(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_detail = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_head = V::Undef;
    let mut v_word = V::Undef;
    let mut v_understood = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_first = V::Undef;
    v_head = self::_head_word(&[v_detail.clone()])?;
    if (!rt::truthy(&v_head) || rt::contains(&rt::g(n::G_NOT_A_THING), &v_head)?) {
        return Ok(V::None);
    }
    let r128: Result<(), rt::Exc> = 't128: {
        let _ = rt::tr!('t128, rt::import_from(crate::understanding::ID, "understand"));
        let _ = rt::tr!('t128, rt::import_from(crate::knowledge::ID, "lookup"));
        Ok(())
    };
    if let Err(e128) = r128 {
        {
            return Ok(V::None);
        }
    }
    'l130: for x129 in rt::iter(&self::_subject_words(&[v_memory.clone()])?)? {
        v_word = x129;
        if rt::eq(&v_word, &v_head) {
            continue 'l130;
        }
        let r131: Result<(), rt::Exc> = 't131: {
            v_understood = { let o133 = rt::tr!('t131, crate::understanding::understand(&[rt::tr!('t131, rt::add(&rt::tr!('t131, rt::add(&v_word, rt::k(K + 0 /*   */))), &v_head)), V::dict(rt::Dict::default())])); if rt::truthy(&o133) { o133 } else { V::dict(rt::Dict::default()) } };
            v_reply = rt::tr!('t131, self::_the_entry_reply(&[rt::tr!('t131, crate::knowledge::lookup::find(&[v_understood.clone(), V::None, V::None, V::Bool(false)]))]));
            Ok(())
        };
        if let Err(e131) = r131 {
            {
                continue 'l130;
            }
        }
        v_first = rt::index(&rt::b(B::re_split, &[rt::k(K + 14 /* (?<=[.!?])\\s+ */).clone(), rt::strip(&v_reply)?], &[])?, &V::Int(0))?;
        if (rt::lt(&V::int(rt::len(&v_reply)?), &V::Int(40))? || !rt::contains(&rt::lower(&v_first)?, &v_head)?) {
            continue 'l130;
        }
        if rt::truthy(&crate::memory::repeat::_already_repeated(&[v_reply.clone(), v_memory.clone()])?) {
            continue 'l130;
        }
        return Ok(v_reply.clone());
    }
    return Ok(V::None);
}
static SIG__the_thing_itself: rt::Sig = rt::Sig { name: "_the_thing_itself", params: &["detail", "memory"], positional: 2, vararg: false, kwarg: false };

/// True for "what about a case" whose thing the answer never speaks of.
///
/// "im buying a new laptop" is answered with what to look for in the laptop, and the next line,
/// "what about a case", was handed that same answer back - "Same answer for a case: Get 16GB of
/// RAM..." - which is not about a case at all. A thing named after "what about" is only a
/// narrowing of the answer when the answer speaks of it; when it does not, the line is a
/// question about that thing and the honest answer is no answer here, not the last one again.
pub fn _asks_about_a_new_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_detail = a[1].clone();
    let mut v_said = a[2].clone();
    let mut v_opened = V::Undef;
    let mut v_want = V::Undef;
    let mut v_have = V::Undef;
    v_opened = rt::method(&rt::g(n::G_ABOUT_OPEN), "match", &[self::_flat(&[v_text.clone()])?], &[])?;
    if !rt::truthy(&v_opened) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&rt::b(B::re_match, &[rt::k(K + 35 /* (?:a|an|some)\\b */).clone(), rt::slice(&self::_flat(&[v_text.clone()])?, &rt::method(&v_opened, "end", &[], &[])?, &V::None, &V::None)?, V::Int(2)], &[])?) {
        return Ok(V::Bool(false));
    }
    let _ = rt::import_from(crate::memory::topics::ID, "stem")?;
    v_want = V::set({ let mut t135 = rt::Set::default();
    for x136 in rt::iter(&self::_words(&[v_detail.clone()])?)? {
    let v_word = x136;
    if !(!rt::contains(&rt::g(n::G_VAGUE), &v_word)? && !rt::contains(&rt::g(n::G_NAME_ONLY), &v_word)?) { continue; }
    let y135 = crate::memory::topics::stem(&[v_word.clone()])?;
    rt::set_put(&mut t135, y135)?;
    }
t135 });
    if !rt::truthy(&v_want) {
        return Ok(V::Bool(true));
    }
    v_have = V::set({ let mut t137 = rt::Set::default();
    for x138 in rt::iter(&self::_words(&[v_said.clone()])?)? {
    let v_word = x138;
    let y137 = crate::memory::topics::stem(&[v_word.clone()])?;
    rt::set_put(&mut t137, y137)?;
    }
t137 });
    return Ok(V::Bool(!rt::meets(&v_want, &v_have)?));
}
static SIG__asks_about_a_new_thing: rt::Sig = rt::Sig { name: "_asks_about_a_new_thing", params: &["text", "detail", "said"], positional: 3, vararg: false, kwarg: false };

/// The part of the answer that is about the thing the detail names, or None.
///
/// "i need to buy a tent" / "what about a sleeping bag" was answered from the last instruction
/// in the answer - "Book the pitch ahead and check the site's rules on fires" - which is advice
/// about the pitch, not about a sleeping bag. When the answer names the thing the detail names,
/// that is where the answer is, however far down the paragraph it sits: the clause that names it,
/// and the qualifier the sentence puts after it ("a foam or inflatable one, not just the tent
/// floor").
pub fn _step_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_detail = a[1].clone();
    let mut v_want = V::Undef;
    let mut v_sentences = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_groups = V::Undef;
    let mut v_at = V::Undef;
    let mut v_group = V::Undef;
    let mut v_clauses = V::Undef;
    let mut v_pos = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_have = V::Undef;
    let mut v_met = V::Undef;
    let mut v_qualifier = V::Undef;
    v_want = V::set({ let mut t139 = rt::Set::default();
    for x140 in rt::iter(&self::_words(&[v_detail.clone()])?)? {
    let v_w = x140;
    if !(!rt::contains(&rt::g(n::G_VAGUE), &v_w)? && !rt::contains(&rt::g(n::G_NAME_ONLY), &v_w)?) { continue; }
    let y139 = v_w.clone();
    rt::set_put(&mut t139, y139)?;
    }
t139 });
    if !rt::truthy(&v_want) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_is_a_span(&[v_detail.clone()])?) {
        return Ok(V::None);
    }
    v_sentences = V::list({ let mut l141: Vec<V> = Vec::new();
    for x142 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 14 /* (?<=[.!?])\\s+ */).clone(), self::_flat(&[v_said.clone()])?], &[])?)? {
    let v_one = x142;
    if !rt::truthy(&rt::strip(&v_one)?) { continue; }
    l141.push(rt::strip(&v_one)?);
    }
l141 });
    'l144: for x143 in rt::iter(&v_sentences)? {
        v_sentence = x143;
        v_groups = V::list({ let mut l145: Vec<V> = Vec::new();
        for x146 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 36 /* \\s+-\\s+|\\s+\\u2014\\s+ */).clone(), v_sentence.clone()], &[])?)? {
        let v_one = x146;
        l145.push(rt::strip(&v_one)?);
        }
l145 });
        'l148: for x147 in rt::iter(&rt::b(B::enumerate, &[v_groups.clone()], &[])?)? {
            let w149 = x147;
            let u149 = rt::unpack(&w149, 2)?;
            v_at = u149[0].clone();
            v_group = u149[1].clone();
            v_clauses = V::list({ let mut l150: Vec<V> = Vec::new();
            for x151 in rt::iter(&rt::method(&v_group, "split", &[rt::k(K + 37 /* , */).clone()], &[])?)? {
            let v_one = x151;
            if !rt::truthy(&rt::strip(&v_one)?) { continue; }
            l150.push(rt::strip(&v_one)?);
            }
l150 });
            'l153: for x152 in rt::iter(&rt::b(B::enumerate, &[v_clauses.clone()], &[])?)? {
                let w154 = x152;
                let u154 = rt::unpack(&w154, 2)?;
                v_pos = u154[0].clone();
                v_clause = u154[1].clone();
                v_have = rt::b(B::set, &[self::_words(&[v_clause.clone()])?], &[])?;
                v_met = rt::bit_and(&v_have, &v_want)?;
                if !(rt::le(&v_want, &v_have)? || rt::gt(&rt::mul(&V::int(rt::len(&v_met)?), &V::Int(2))?, &V::int(rt::len(&v_want)?))?) {
                    continue 'l153;
                }
                if !rt::truthy(&self::_one_of_a_list(&[v_clauses.clone(), v_groups.clone(), v_at.clone()])?) {
                    continue 'l153;
                }
                if (rt::eq(&v_pos, &rt::sub(&V::int(rt::len(&v_clauses)?), &V::Int(1))?) && rt::lt(&rt::add(&v_at, &V::Int(1))?, &V::int(rt::len(&v_groups)?))?) {
                    v_qualifier = rt::method(&rt::index(&v_groups, &rt::add(&v_at, &V::Int(1))?)?, "strip", &[rt::k(K + 38 /*  .,;:- */).clone()], &[])?;
                    if { let c155_0 = V::Int(2); let c155_1 = V::int(rt::len(&rt::split(&v_qualifier)?)?); rt::le(&c155_0, &c155_1)? && { let c155_2 = rt::g(n::G_STEP_WORDS); rt::le(&c155_1, &c155_2)? } } {
                        return Ok(rt::add(&v_qualifier, rt::k(K + 16 /* . */))?);
                    }
                }
                if (rt::le(&v_have, &rt::bit_or(&v_want, &rt::g(n::G_NAME_ONLY))?)? && rt::lt(&rt::add(&v_pos, &V::Int(1))?, &V::int(rt::len(&v_clauses)?))?) {
                    v_clause = rt::add(&rt::add(&rt::index(&v_clauses, &v_pos)?, rt::k(K + 29 /* ,  */))?, &rt::index(&v_clauses, &rt::add(&v_pos, &V::Int(1))?)?)?;
                }
                v_clause = rt::method(&rt::g(n::G_JOIN_LEAD), "sub", &[rt::k(K + 1 /*  */).clone(), rt::method(&v_clause, "strip", &[rt::k(K + 38 /*  .,;:- */).clone()], &[])?], &[])?;
                if (!rt::truthy(&v_clause) || rt::gt(&V::int(rt::len(&rt::split(&v_clause)?)?), &rt::g(n::G_STEP_WORDS))?) {
                    return Ok(V::None);
                }
                return Ok(rt::add(&v_clause, rt::k(K + 16 /* . */))?);
            }
        }
    }
    return Ok(V::None);
}
static SIG__step_about: rt::Sig = rt::Sig { name: "_step_about", params: &["said", "detail"], positional: 2, vararg: false, kwarg: false };

/// Whether the sentence is a case and what happens in it, rather than a move.
///
/// "A cat is the kinder choice if you're out all day" is a branch of the answer: it says what
/// to do in a particular case. Handed over as a step it answers the person's detail with a
/// condition, and to whoever just said the other case it is not even theirs: "im at home all
/// day" came back as "At home all day: A cat is the kinder choice if you're out all day".
pub fn _a_branch(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    return Ok(V::Bool(rt::truthy(&crate::memory::condition::conditions(&[v_sentence.clone()])?)));
}
static SIG__a_branch: rt::Sig = rt::Sig { name: "_a_branch", params: &["sentence"], positional: 1, vararg: false, kwarg: false };

/// The answer with the sentences that are cases of it taken out.
pub fn _without_branches(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_sentences = V::Undef;
    v_sentences = V::list({ let mut l156: Vec<V> = Vec::new();
    for x157 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 14 /* (?<=[.!?])\\s+ */).clone(), self::_flat(&[v_said.clone()])?], &[])?)? {
    let v_one = x157;
    if !rt::truthy(&rt::strip(&v_one)?) { continue; }
    l156.push(rt::strip(&v_one)?);
    }
l156 });
    return Ok(rt::join(rt::k(K + 0 /*   */), { let mut l158: Vec<V> = Vec::new();
    for x159 in rt::iter(&v_sentences)? {
    let v_one = x159;
    if !!rt::truthy(&self::_a_branch(&[v_one.clone()])?) { continue; }
    l158.push(v_one.clone());
    }
l158 })?);
}
static SIG__without_branches: rt::Sig = rt::Sig { name: "_without_branches", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The move without the half a colon puts after it.
///
/// A colon says the clause in front of it is complete: what follows is a list or a second
/// sentence, not the rest of the same one. Cut at a comma like any other clause boundary and the
/// two halves were joined straight back together, so "ask early and in writing: unused holiday
/// can usually be taken inside the notice" came back as "Ask early and in writing, unused
/// holiday can usually be taken inside the notice" - a run-on that is not a sentence, handed to
/// somebody who asked about the holiday they are owed. The half after the colon is never part of
/// the step: they have had the answer once.
pub fn _the_move_itself(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_move = a[0].clone();
    let mut v_head = V::Undef;
    v_head = rt::method(&rt::index(&rt::method(&v_move, "split", &[rt::k(K + 39 /* : */).clone(), V::Int(1)], &[])?, &V::Int(0))?, "strip", &[rt::k(K + 40 /*  ,;.- */).clone()], &[])?;
    return Ok(if rt::ge(&V::int(rt::len(&rt::split(&v_head)?)?), &V::Int(2))? { v_head.clone() } else { v_move.clone() });
}
static SIG__the_move_itself: rt::Sig = rt::Sig { name: "_the_move_itself", params: &["move"], positional: 1, vararg: false, kwarg: false };

/// The label a card opens with ("Air fryer:", "Slow cooker:"), or "" when it has none.
pub fn _the_heading(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_found = V::Undef;
    let mut v_label = V::Undef;
    let mut v_words = V::Undef;
    v_text = rt::strip(&rt::str(&{ let o160 = v_said.clone(); if rt::truthy(&o160) { o160 } else { rt::k(K + 1 /*  */).clone() } }))?;
    v_found = rt::method(&rt::g(n::G_HEADING), "match", &[v_text.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_label = rt::method(&rt::method(&rt::method(&v_found, "group", &[V::Int(0)], &[])?, "rstrip", &[], &[])?, "rstrip", &[rt::k(K + 39 /* : */).clone()], &[])?;
    v_words = rt::split(&v_label)?;
    if (!rt::truthy(&v_words) || rt::gt(&V::int(rt::len(&v_words)?), &rt::g(n::G_HEADING_WORDS))?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if { let mut r161 = false;
    'g161: for x162 in rt::iter(&v_words)? {
    let v_word = x162;
    if rt::contains(&rt::g(n::G_CLAUSE_WORDS), &rt::method(&rt::lower(&v_word)?, "strip", &[rt::k(K + 41 /* *_\"', */).clone()], &[])?)? { r161 = true; break 'g161; }
    }
r161 } {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    return Ok(v_label.clone());
}
static SIG__the_heading: rt::Sig = rt::Sig { name: "_the_heading", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// True when the words are the label and nothing else, whatever the punctuation.
pub fn _is_the_label_itself(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_label = a[1].clone();
    return Ok(V::Bool(rt::eq(&rt::method(&self::_flat(&[v_text.clone()])?, "strip", &[rt::k(K + 10 /*  .,;: */).clone()], &[])?, &rt::method(&self::_flat(&[v_label.clone()])?, "strip", &[rt::k(K + 10 /*  .,;: */).clone()], &[])?)));
}
static SIG__is_the_label_itself: rt::Sig = rt::Sig { name: "_is_the_label_itself", params: &["text", "label"], positional: 2, vararg: false, kwarg: false };

/// The answer without the label in front of it, or the answer itself when it has none.
pub fn _without_the_heading(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_label = V::Undef;
    v_label = self::_the_heading(&[v_said.clone()])?;
    if !rt::truthy(&v_label) {
        return Ok(rt::str(&{ let o163 = v_said.clone(); if rt::truthy(&o163) { o163 } else { rt::k(K + 1 /*  */).clone() } }));
    }
    return Ok(rt::method(&rt::method(&rt::method(&rt::slice(&rt::strip(&rt::str(&v_said))?, &V::int(rt::len(&v_label)?), &V::None, &V::None)?, "lstrip", &[], &[])?, "lstrip", &[rt::k(K + 39 /* : */).clone()], &[])?, "lstrip", &[], &[])?);
}
static SIG__without_the_heading: rt::Sig = rt::Sig { name: "_without_the_heading", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The answer's first sentence that opens on something to do, cut to its first clause, or "".
///
/// The instruction is often not the opening sentence ("Waking in the night is normal" comes
/// first, "Keep the wake-up time the same" comes later), and the person who has just said how
/// long it has been going wants the instruction.
pub fn _first_instruction(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_sentence = V::Undef;
    let mut v_clauses = V::Undef;
    let mut v_first = V::Undef;
    let mut v_bare = V::Undef;
    let _ = rt::import_from(crate::compose::verdict::ID, "IMPERATIVES")?;
    'l165: for x164 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 14 /* (?<=[.!?])\\s+ */).clone(), self::_flat(&[v_said.clone()])?], &[])?)? {
        v_sentence = x164;
        v_clauses = V::list({ let mut l166: Vec<V> = Vec::new();
        for x167 in rt::iter(&self::_clauses(&[v_sentence.clone()])?)? {
        let v_one = x167;
        l166.push(rt::method(&v_one, "strip", &[rt::k(K + 42 /*  ,;:.- */).clone()], &[])?);
        }
l166 });
        v_first = 'n168: {         for x169 in rt::iter(&v_clauses)? {
        let v_one = x169;
        if !rt::truthy(&v_one) { continue; }
        break 'n168 v_one.clone();
        }
rt::k(K + 1 /*  */).clone() };
        if (!rt::truthy(&v_first) || !rt::contains(&rt::g(crate::compose::verdict::n::G_IMPERATIVES), &rt::lower(&rt::index(&rt::split(&v_first)?, &V::Int(0))?)?)?) {
            continue 'l165;
        }
        if rt::gt(&V::int(rt::len(&rt::split(&v_first)?)?), &rt::g(n::G_STEP_WORDS))? {
            v_bare = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::b(B::re_sub, &[rt::k(K + 43 /* \\s*\\([^)]*\\) */).clone(), rt::k(K + 1 /*  */).clone(), v_first.clone()], &[])?)?], &[])?;
            v_first = { let o170 = v_bare.clone(); if rt::truthy(&o170) { o170 } else { v_first.clone() } };
        }
        if { let c171_0 = V::Int(2); let c171_1 = V::int(rt::len(&rt::split(&v_first)?)?); rt::le(&c171_0, &c171_1)? && { let c171_2 = rt::g(n::G_STEP_WORDS); rt::le(&c171_1, &c171_2)? } } {
            return Ok(rt::add(&v_first, rt::k(K + 16 /* . */))?);
        }
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__first_instruction: rt::Sig = rt::Sig { name: "_first_instruction", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The answer's first sentence, or its first clause when that is long.
pub fn _opening_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_first = V::Undef;
    v_first = rt::strip(&rt::index(&rt::b(B::re_split, &[rt::k(K + 14 /* (?<=[.!?])\\s+ */).clone(), self::_flat(&[v_said.clone()])?], &[])?, &V::Int(0))?)?;
    if !rt::truthy(&v_first) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if rt::le(&V::int(rt::len(&rt::split(&v_first)?)?), &rt::g(n::G_STEP_WORDS))? {
        return Ok(if rt::truthy(&rt::method(&v_first, "endswith", &[rt::k(K + 15).clone()], &[])?) { v_first.clone() } else { rt::add(&v_first, rt::k(K + 16 /* . */))? });
    }
    return Ok(self::_first_clause(&[v_first.clone()])?);
}
static SIG__opening_said: rt::Sig = rt::Sig { name: "_opening_said", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// True when the detail is only how long a thing has been going on, with no name in it.
pub fn _is_a_span(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_detail = a[0].clone();
    let mut v_want = V::Undef;
    v_want = V::set({ let mut t172 = rt::Set::default();
    for x173 in rt::iter(&self::_words(&[v_detail.clone()])?)? {
    let v_w = x173;
    if !(!rt::contains(&rt::g(n::G_VAGUE), &v_w)? && !rt::contains(&rt::g(n::G_NAME_ONLY), &v_w)?) { continue; }
    let y172 = v_w.clone();
    rt::set_put(&mut t172, y172)?;
    }
t172 });
    return Ok(V::Bool((rt::truthy(&v_want) && !rt::truthy(&rt::sub(&rt::sub(&rt::sub(&v_want, &rt::g(n::G_SPAN_WORDS))?, &rt::g(n::G_NUMBER_WORDS))?, &rt::g(n::G_SPAN_WORDS_ABOUT))?))));
}
static SIG__is_a_span: rt::Sig = rt::Sig { name: "_is_a_span", params: &["detail"], positional: 1, vararg: false, kwarg: false };

/// The move in the answer that speaks of a span, when the detail is a span, or "".
///
/// "i want to start running" / "its been about two weeks now" is somebody two weeks into it, so
/// the sentence of the answer that speaks of a length of time is the one for them ("Each week add
/// a minute to the jog") rather than the opening sentence they have already read. The last such
/// sentence wins, because an answer gives the first step and then how it goes from there.
pub fn _a_span_step(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_detail = a[1].clone();
    let mut v_sentence = V::Undef;
    let mut v_piece = V::Undef;
    if !rt::meets(&rt::b(B::set, &[self::_words(&[v_detail.clone()])?], &[])?, &rt::g(n::G_SPAN_WORDS))? {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    'l175: for x174 in rt::iter(&rt::b(B::reversed, &[rt::b(B::re_split, &[rt::k(K + 14 /* (?<=[.!?])\\s+ */).clone(), self::_flat(&[v_said.clone()])?], &[])?], &[])?)? {
        v_sentence = x174;
        if !rt::truthy(&rt::method(&rt::g(n::G_A_DURATION), "search", &[v_sentence.clone()], &[])?) {
            continue 'l175;
        }
        'l177: for x176 in rt::iter(&self::_clauses(&[v_sentence.clone()])?)? {
            v_piece = x176;
            v_piece = rt::method(&rt::method(&rt::g(n::G_LEAD_AND), "sub", &[rt::k(K + 1 /*  */).clone(), rt::method(&v_piece, "strip", &[rt::k(K + 42 /*  ,;:.- */).clone()], &[])?], &[])?, "strip", &[rt::k(K + 42 /*  ,;:.- */).clone()], &[])?;
            if { let c178_0 = V::Int(2); let c178_1 = V::int(rt::len(&rt::split(&v_piece)?)?); rt::le(&c178_0, &c178_1)? && { let c178_2 = rt::g(n::G_STEP_WORDS); rt::le(&c178_1, &c178_2)? } } {
                return Ok(rt::add(&v_piece, rt::k(K + 16 /* . */))?);
            }
        }
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__a_span_step: rt::Sig = rt::Sig { name: "_a_span_step", params: &["said", "detail"], positional: 2, vararg: false, kwarg: false };

/// The first clause of the answer's opening sentence, when that sentence says what to do.
pub fn _opening_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_parts = V::Undef;
    let mut v_clauses = V::Undef;
    let mut v_first = V::Undef;
    let mut v_bare = V::Undef;
    v_parts = V::list({ let mut l179: Vec<V> = Vec::new();
    for x180 in rt::iter(&rt::method(&rt::g(crate::memory::repeat::n::G_SENTENCE), "split", &[rt::strip(&rt::str(&v_said))?], &[])?)? {
    let v_p = x180;
    if !rt::truthy(&rt::strip(&v_p)?) { continue; }
    l179.push(rt::strip(&v_p)?);
    }
l179 });
    if rt::lt(&V::int(rt::len(&v_parts)?), &V::Int(2))? {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_clauses = V::list({ let mut l181: Vec<V> = Vec::new();
    for x182 in rt::iter(&self::_clauses(&[rt::index(&v_parts, &V::Int(0))?])?)? {
    let v_one = x182;
    l181.push(rt::method(&v_one, "strip", &[rt::k(K + 42 /*  ,;:.- */).clone()], &[])?);
    }
l181 });
    v_first = 'n183: {     for x184 in rt::iter(&v_clauses)? {
    let v_one = x184;
    if !rt::truthy(&v_one) { continue; }
    break 'n183 v_one.clone();
    }
rt::k(K + 1 /*  */).clone() };
    if (rt::truthy(&v_first) && rt::gt(&V::int(rt::len(&rt::split(&v_first)?)?), &rt::g(n::G_STEP_WORDS))?) {
        v_bare = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::b(B::re_sub, &[rt::k(K + 43 /* \\s*\\([^)]*\\) */).clone(), rt::k(K + 1 /*  */).clone(), v_first.clone()], &[])?)?], &[])?;
        if rt::truthy(&v_bare) {
            v_first = v_bare.clone();
        }
    }
    if (!rt::truthy(&v_first) || rt::lt(&V::int(rt::len(&rt::split(&v_first)?)?), &V::Int(2))? || rt::gt(&V::int(rt::len(&rt::split(&v_first)?)?), &rt::g(n::G_STEP_WORDS))?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    let _ = rt::import_from(crate::compose::verdict::ID, "IMPERATIVES")?;
    if !rt::contains(&rt::g(crate::compose::verdict::n::G_IMPERATIVES), &rt::lower(&rt::index(&rt::split(&v_first)?, &V::Int(0))?)?)? {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    return Ok(if !rt::truthy(&rt::method(&v_first, "endswith", &[rt::k(K + 15).clone()], &[])?) { rt::add(&v_first, rt::k(K + 16 /* . */))? } else { v_first.clone() });
}
static SIG__opening_of: rt::Sig = rt::Sig { name: "_opening_of", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// True when the phrase opens on a preposition and names no place and no use.
///
/// "in the end", "at first", "in my case", "for now" all open on a preposition and none of them
/// says where the thing is or what it is for, so they are a remark rather than a narrowing of the
/// answer. One answer to "is this a place?" is shared by the join cut and by `_says_where`, which
/// is what decides whether a detail gets the answer's own step: a phrase that names nothing gets
/// neither.
pub fn _names_nothing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_detail = a[0].clone();
    let mut v_flat = V::Undef;
    let mut v_opening = V::Undef;
    v_flat = self::_flat(&[v_detail.clone()])?;
    v_opening = rt::method(&rt::g(n::G_PREPOSITION), "match", &[v_flat.clone()], &[])?;
    if !rt::truthy(&v_opening) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_NAMES_NOTHING), "match", &[rt::strip(&rt::slice(&v_flat, &rt::method(&v_opening, "end", &[], &[])?, &V::None, &V::None)?)?], &[])?)));
}
static SIG__names_nothing: rt::Sig = rt::Sig { name: "_names_nothing", params: &["detail"], positional: 1, vararg: false, kwarg: false };

/// True when the detail narrows the answer by where or by what for, and not by when.
///
/// One answer to "is this a place?" for both readers: a phrase that opens on a preposition narrows
/// the answer, unless it is a fixed phrase that names nothing ("in the end", "at least") or a
/// clause of the person's own with a subject in it ("at home he refuses"). Those are remarks, and
/// the answer's step is not the reply to one.
pub fn _says_where(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_detail = a[0].clone();
    let mut v_flat = V::Undef;
    v_flat = self::_flat(&[v_detail.clone()])?;
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_PREPOSITION), "match", &[v_flat.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_WHEN), "match", &[v_flat.clone()], &[])?) && !rt::truthy(&self::_names_nothing(&[v_flat.clone()])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_SUBJECT_OF_ITS_OWN), "search", &[v_flat.clone()], &[])?))));
}
static SIG__says_where: rt::Sig = rt::Sig { name: "_says_where", params: &["detail"], positional: 1, vararg: false, kwarg: false };

/// The one move out of the answer, cut at a clause boundary so it is not the answer again.
///
/// A knowledge answer's move is often three instructions in one sentence ("use the extractor
/// fan, open a window for ten minutes a day, dry clothes outside"): the detail of the thing is
/// answered with the first of them, not with all three, because they have already had the
/// paragraph once.
pub fn _a_step(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_questions_are_steps = a[1].clone();
    let mut v_move = V::Undef;
    let mut v_label = V::Undef;
    let mut v_opening = V::Undef;
    let mut v_pieces = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_piece = V::Undef;
    let mut v_trial = V::Undef;
    let mut v_body = V::Undef;
    v_move = rt::method(&{ let o185 = crate::memory::repeat::_a_move(&[v_said.clone(), v_questions_are_steps.clone()])?; if rt::truthy(&o185) { o185 } else { rt::k(K + 1 /*  */).clone() } }, "strip", &[rt::k(K + 42 /*  ,;:.- */).clone()], &[])?;
    if !rt::truthy(&v_move) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_label = self::_the_heading(&[v_said.clone()])?;
    v_opening = self::_opening_of(&[v_said.clone()])?;
    if (rt::truthy(&v_opening) && !(rt::truthy(&v_label) && rt::truthy(&self::_is_the_label_itself(&[v_opening.clone(), v_label.clone()])?))) {
        v_move = v_opening.clone();
    }
    if rt::truthy(&v_label) {
        v_move = { let o186 = self::_without_the_heading(&[v_move.clone()])?; if rt::truthy(&o186) { o186 } else { v_move.clone() } };
        if rt::truthy(&self::_is_the_label_itself(&[v_move.clone(), v_label.clone()])?) {
            v_move = { let o187 = self::_the_move_itself(&[self::_without_the_heading(&[v_said.clone()])?])?; if rt::truthy(&o187) { o187 } else { v_move.clone() } };
        }
    }
    v_pieces = V::list({ let mut l188: Vec<V> = Vec::new();
    for x189 in rt::iter(&self::_clauses(&[self::_the_move_itself(&[v_move.clone()])?])?)? {
    let v_p = x189;
    if !rt::truthy(&rt::strip(&v_p)?) { continue; }
    l188.push(rt::strip(&v_p)?);
    }
l188 });
    v_kept = if rt::truthy(&v_pieces) { rt::index(&v_pieces, &V::Int(0))? } else { v_move.clone() };
    'l191: for x190 in rt::iter(&rt::slice(&v_pieces, &V::Int(1), &V::None, &V::None)?)? {
        v_piece = x190;
        if rt::ge(&V::int(rt::len(&rt::split(&v_kept)?)?), &rt::g(n::G_SHORT_STEP))? {
            break 'l191;
        }
        v_trial = rt::add(&rt::add(&v_kept, rt::k(K + 29 /* ,  */))?, &v_piece)?;
        if rt::gt(&V::int(rt::len(&rt::split(&v_trial)?)?), &rt::g(n::G_STEP_WORDS))? {
            break 'l191;
        }
        v_kept = v_trial.clone();
    }
    v_kept = rt::method(&v_kept, "strip", &[rt::k(K + 30 /*  ,;:-. */).clone()], &[])?;
    v_label = self::_the_heading(&[v_said.clone()])?;
    if (rt::truthy(&v_kept) && rt::truthy(&v_label) && rt::truthy(&self::_is_the_label_itself(&[v_kept.clone(), v_label.clone()])?)) {
        v_body = self::_without_the_heading(&[v_said.clone()])?;
        if (rt::truthy(&v_body) && !rt::eq(&v_body, &v_said)) {
            return Ok(self::_a_step(&[v_body.clone(), v_questions_are_steps.clone()])?);
        }
    }
    return Ok(if rt::truthy(&v_kept) { rt::add(&v_kept, rt::k(K + 16 /* . */))? } else { rt::k(K + 1 /*  */).clone() });
}
static SIG__a_step: rt::Sig = rt::Sig { name: "_a_step", params: &["said", "questions_are_steps"], positional: 2, vararg: false, kwarg: false };

pub fn _capital(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    v_said = rt::strip(&v_said)?;
    if !rt::truthy(&v_said) {
        return Ok(v_said.clone());
    }
    return Ok(rt::add(&rt::method(&rt::slice(&v_said, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?);
}
static SIG__capital: rt::Sig = rt::Sig { name: "_capital", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// Whether a sentence can be read as the reply, with nothing before it on the screen.
pub fn stands_alone(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::strip(&rt::str(&{ let o192 = v_sentence.clone(); if rt::truthy(&o192) { o192 } else { rt::k(K + 1 /*  */).clone() } }))?;
    return Ok(V::Bool((rt::truthy(&v_said) && !rt::truthy(&rt::method(&rt::g(n::G_OPENS_MID_THOUGHT), "match", &[v_said.clone()], &[])?))));
}
static SIG_stands_alone: rt::Sig = rt::Sig { name: "stands_alone", params: &["sentence"], positional: 1, vararg: false, kwarg: false };

/// The word without the ending a verb or a plural wears, so "drops" meets "dropping".
pub fn _report_stem(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_ending = V::Undef;
    'l194: for x193 in rt::iter(rt::k(K + 44))? {
        v_ending = x193;
        if (rt::truthy(&rt::method(&v_word, "endswith", &[v_ending.clone()], &[])?) && rt::gt(&V::int(rt::len(&v_word)?), &rt::add(&V::int(rt::len(&v_ending)?), &V::Int(2))?)?) {
            v_word = rt::slice(&v_word, &V::None, &rt::neg(&V::int(rt::len(&v_ending)?))?, &V::None)?;
            break 'l194;
        }
    }
    if (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(3))? && rt::eq(&rt::index(&v_word, &V::Int(-1))?, &rt::index(&v_word, &V::Int(-2))?) && !rt::contains(rt::k(K + 45 /* aeiou */), &rt::index(&v_word, &V::Int(-1))?)?) {
        v_word = rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?;
    }
    return Ok(v_word.clone());
}
static SIG__report_stem: rt::Sig = rt::Sig { name: "_report_stem", params: &["word"], positional: 1, vararg: false, kwarg: false };

pub fn _report_content(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::list({ let mut l195: Vec<V> = Vec::new();
    for x196 in rt::iter(&self::_words(&[v_text.clone()])?)? {
    let v_w = x196;
    if !(!rt::contains(&rt::g(n::G_REPORT_FILLER), &v_w)? && rt::gt(&V::int(rt::len(&v_w)?), &V::Int(2))?) { continue; }
    l195.push(self::_report_stem(&[v_w.clone()])?);
    }
l195 }));
}
static SIG__report_content: rt::Sig = rt::Sig { name: "_report_content", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The sentence of the last answer that speaks to this report about its thing, or "".
pub fn a_report_about_the_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_answer = V::Undef;
    let mut v_lowered = V::Undef;
    let mut v_about = V::Undef;
    let mut v_best = V::Undef;
    let mut v_best_shared = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_shared = V::Undef;
    v_said = rt::lower(&self::_flat(&[v_text.clone()])?)?;
    if (!rt::truthy(&v_said) || rt::gt(&V::int(rt::len(&rt::split(&v_said)?)?), &rt::g(n::G_REPORT_WORDS))?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_REPORT_ASKS), "search", &[v_said.clone()], &[])?) || !rt::truthy(&rt::method(&rt::g(n::G_REPORT_OPENS_ON_THE_THING), "match", &[v_said.clone()], &[])?)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_REPORT_NEGATES), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_turns = V::list({ let mut l197: Vec<V> = Vec::new();
    for x198 in rt::iter(&{ let o199 = rt::get(&v_memory, rt::k(K + 18 /* turns */))?; if rt::truthy(&o199) { o199 } else { V::list(vec![]) } })? {
    let v_t = x198;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l197.push(v_t.clone());
    }
l197 });
    if !rt::truthy(&v_turns) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_answer = rt::str(&{ let o200 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 21 /* bot */))?; if rt::truthy(&o200) { o200 } else { rt::k(K + 1 /*  */).clone() } });
    if rt::lt(&V::int(rt::len(&v_answer)?), &V::Int(60))? {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_lowered = rt::lower(&v_answer)?;
    if { let mut r201 = false;
    'g201: for x202 in rt::iter(&rt::g(n::G_NOT_AN_ANSWER))? {
    let v_hedge = x202;
    if rt::contains(&v_lowered, &v_hedge)? { r201 = true; break 'g201; }
    }
r201 } {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_about = V::set({ let mut t203 = rt::Set::default();
    for x204 in rt::iter(&self::_report_content(&[v_said.clone()])?)? {
    let v_w = x204;
    if !rt::gt(&V::int(rt::len(&v_w)?), &V::Int(3))? { continue; }
    let y203 = v_w.clone();
    rt::set_put(&mut t203, y203)?;
    }
t203 });
    if !rt::truthy(&v_about) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_best = rt::k(K + 1 /*  */).clone();
    v_best_shared = V::Int(0);
    'l206: for x205 in rt::iter(&rt::method(&rt::g(n::G_REPORT_SENTENCE), "split", &[v_answer.clone()], &[])?)? {
        v_sentence = x205;
        v_sentence = rt::strip(&v_sentence)?;
        if rt::lt(&V::int(rt::len(&rt::split(&v_sentence)?)?), &V::Int(5))? {
            continue 'l206;
        }
        if (rt::truthy(&rt::method(&v_sentence, "endswith", &[rt::k(K + 3 /* ? */).clone()], &[])?) || !rt::truthy(&rt::method(&rt::g(n::G_REPORT_BEHAVIOUR), "search", &[v_sentence.clone()], &[])?)) {
            continue 'l206;
        }
        if !rt::truthy(&self::stands_alone(&[v_sentence.clone()])?) {
            continue 'l206;
        }
        if rt::truthy(&rt::method(&rt::g(n::G_A_REFERRAL), "search", &[v_sentence.clone()], &[])?) {
            continue 'l206;
        }
        v_shared = V::int(rt::len(&rt::bit_and(&v_about, &rt::b(B::set, &[self::_report_content(&[v_sentence.clone()])?], &[])?)?)?);
        if rt::gt(&v_shared, &v_best_shared)? {
            let p207_0 = v_sentence.clone();
            let p207_1 = v_shared.clone();
            v_best = p207_0;
            v_best_shared = p207_1;
        }
    }
    if (!rt::truthy(&v_best) || rt::lt(&v_best_shared, &V::Int(1))?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if rt::contains(&V::set({ let mut t208 = rt::Set::default();
    for x209 in rt::iter(&rt::slice(&v_turns, &V::Int(-2), &V::None, &V::None)?)? {
    let v_t = x209;
    let y208 = rt::lower(&self::_flat(&[rt::get(&v_t, rt::k(K + 21 /* bot */))?])?)?;
    rt::set_put(&mut t208, y208)?;
    }
t208 }), &rt::lower(&self::_flat(&[v_best.clone()])?)?)? {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    return Ok(self::_capital(&[v_best.clone()])?);
}
static SIG_a_report_about_the_thing: rt::Sig = rt::Sig { name: "a_report_about_the_thing", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_kinds, rt::import_from(crate::understanding::ID, "kinds")?);
    rt::gset(n::G_again, rt::import_from(crate::memory::ID, "again")?);
    rt::gset(n::G_condition, rt::import_from(crate::memory::ID, "condition")?);
    rt::gset(n::G_repeat, rt::import_from(crate::memory::ID, "repeat")?);
    rt::gset(n::G_JOIN_OPEN, rt::pattern(rt::k(K + 46), &V::Int(2))?);
    rt::gset(n::G_COPULA_OPEN, rt::pattern(rt::k(K + 47), &V::Int(2))?);
    rt::gset(n::G_ABOUT_OPEN, rt::pattern(rt::k(K + 48), &V::Int(2))?);
    rt::gset(n::G_PRONOUN_OPEN, rt::pattern(rt::k(K + 49), &V::Int(2))?);
    rt::gset(n::G_PREPOSITION_OPEN, rt::pattern(rt::k(K + 50), &V::Int(2))?);
    rt::gset(n::G_LIKE_OPEN, rt::pattern(rt::k(K + 51), &V::Int(2))?);
    rt::gset(n::G_TIME_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 52))?], &[])?);
    rt::gset(n::G_A_PERSON_BODY, rt::pattern(rt::k(K + 53), &V::Int(2))?);
    rt::gset(n::G_AND_A_CLAUSE, rt::pattern(rt::k(K + 54 /* \\band\\s+(?:i|we|he|she|they|it|you|there)\\s+\\w */), &V::Int(2))?);
    rt::gset(n::G_DETAIL_BODY, rt::pattern(rt::k(K + 55), &V::Int(2))?);
    rt::gset(n::G_COUNT, rt::k(K + 56).clone());
    rt::gset(n::G_QUANTITY_BODY, rt::pattern(&rt::add(&rt::add(rt::k(K + 57 /* ^(?: */), &rt::g_checked(n::G_COUNT, "COUNT")?)?, rt::k(K + 58))?, &V::Int(2))?);
    rt::gset(n::G_MEASURE_BODY, rt::pattern(&rt::add(&rt::add(rt::k(K + 57 /* ^(?: */), &rt::g_checked(n::G_COUNT, "COUNT")?)?, rt::k(K + 59))?, &V::Int(2))?);
    rt::gset(n::G_HAVE_COUNT, rt::pattern(rt::k(K + 60), &V::Int(2))?);
    rt::gset(n::G_VAGUE, rt::b(B::frozenset, &[rt::split(rt::k(K + 61))?], &[])?);
    rt::gset(n::G_STATE, rt::b(B::frozenset, &[rt::split(rt::k(K + 62))?], &[])?);
    rt::gset(n::G_MOST_WORDS, V::Int(9));
    rt::gset(n::G_STEP_WORDS, V::Int(14));
    rt::gset(n::G_SHORT_STEP, V::Int(8));
    rt::gset(n::G_JOIN_LEAD, rt::pattern(rt::k(K + 63 /* ^(?:so|and|but|then|also|or|plus|because)\\b[\\s,]+ */), &V::Int(2))?);
    rt::gset(n::G_LEADS_LEAD, rt::k(K + 64).clone());
    rt::gset(n::G_LEADS_FOR, rt::k(K + 65).clone());
    rt::gset(n::G_PREPOSITION, rt::pattern(rt::k(K + 66), &V::Int(2))?);
    rt::gset(n::G_A_SUBJECT_OF_ITS_OWN, rt::pattern(rt::k(K + 67), &V::Int(2))?);
    rt::gset(n::G_NAMES_NOTHING, rt::pattern(rt::k(K + 68), &V::Int(2))?);
    rt::gset(n::G_A_WHEN, rt::pattern(rt::k(K + 69), &V::Int(2))?);
    rt::gset(n::G_A_PLACE, rt::k(K + 70).clone());
    rt::gset(n::G_SHOWS_OUT, rt::pattern(&rt::add(&rt::add(rt::k(K + 71), &rt::g_checked(n::G_A_PLACE, "A_PLACE")?)?, rt::k(K + 72 /* \\b) */))?, &V::Int(2))?);
    rt::gset(n::G_SHOWS_FROM, rt::pattern(&rt::add(&rt::add(rt::k(K + 73), &rt::g_checked(n::G_A_PLACE, "A_PLACE")?)?, rt::k(K + 72 /* \\b) */))?, &V::Int(2))?);
    rt::gset(n::G_FALTER, rt::pattern(&rt::add(&rt::add(rt::k(K + 74), &rt::g_checked(n::G_A_PLACE, "A_PLACE")?)?, rt::k(K + 75 /* \\b)) */))?, &V::Int(2))?);
    rt::gset(n::G_DETERMINER, rt::b(B::frozenset, &[rt::split(rt::k(K + 76))?], &[])?);
    rt::gset(n::G__a_verb, rt::def(&SIG__a_verb, vec![V::Undef, rt::k(K + 1 /*  */).clone()], self::_a_verb));
    rt::gset(n::G__flat, rt::def(&SIG__flat, vec![], self::_flat));
    rt::gset(n::G__the_same_answer_as_the_one_it_narrows, rt::def(&SIG__the_same_answer_as_the_one_it_narrows, vec![], self::_the_same_answer_as_the_one_it_narrows));
    rt::gset(n::G__words, rt::def(&SIG__words, vec![], self::_words));
    rt::gset(n::G_SPAN_ONLY, rt::pattern(rt::k(K + 77), &V::Int(2))?);
    rt::gset(n::G_the_detail, rt::def(&SIG_the_detail, vec![], self::the_detail));
    rt::gset(n::G_A_FIGURE, rt::pattern(rt::k(K + 78), &V::Int(2))?);
    rt::gset(n::G_THE_PERSON, rt::pattern(rt::k(K + 79 /* \\b(?:i|im|i'm|ive|i've|we|we're|we've|my|our)\\b */), &V::Int(2))?);
    rt::gset(n::G_ASKING_ME, rt::pattern(rt::k(K + 80), &V::Int(2))?);
    rt::gset(n::G_FACT_SENTENCE_WORDS, V::Int(5));
    rt::gset(n::G__a_figure, rt::def(&SIG__a_figure, vec![], self::_a_figure));
    rt::gset(n::G_the_fact_the_answer_has, rt::def(&SIG_the_fact_the_answer_has, vec![], self::the_fact_the_answer_has));
    rt::gset(n::G_the_step_for, rt::def(&SIG_the_step_for, vec![], self::the_step_for));
    rt::gset(n::G_TIME_OF_DAY, rt::b(B::frozenset, &[rt::split(rt::k(K + 81))?], &[])?);
    rt::gset(n::G_FREQUENCY, rt::b(B::frozenset, &[rt::split(rt::k(K + 82))?], &[])?);
    rt::gset(n::G_A_QUALIFIER, rt::b(B::frozenset, &[rt::split(rt::k(K + 83))?], &[])?);
    rt::gset(n::G_A_GREETING, rt::pattern(rt::k(K + 84), &V::Int(2))?);
    rt::gset(n::G_A_DANGLING, rt::b(B::frozenset, &[rt::split(rt::k(K + 85))?], &[])?);
    rt::gset(n::G_A_COUNT_WORD, rt::b(B::frozenset, &[rt::split(rt::k(K + 86))?], &[])?);
    rt::gset(n::G_A_TIME_IDIOM, rt::k(K + 87).clone());
    rt::gset(n::G_A_SMALL_WORD, rt::b(B::frozenset, &[rt::split(rt::k(K + 88))?], &[])?);
    rt::gset(n::G_LEADS_FOR_A_TIME, rt::k(K + 89).clone());
    rt::gset(n::G_the_time_in_the_line, rt::def(&SIG_the_time_in_the_line, vec![], self::the_time_in_the_line));
    rt::gset(n::G__a_time_step, rt::def(&SIG__a_time_step, vec![], self::_a_time_step));
    rt::gset(n::G__the_answer_before, rt::def(&SIG__the_answer_before, vec![], self::_the_answer_before));
    rt::gset(n::G_the_step_for_a_time, rt::def(&SIG_the_step_for_a_time, vec![], self::the_step_for_a_time));
    rt::gset(n::G_COUNTED_DETAIL, rt::pattern(&rt::add(&rt::add(&rt::add(rt::k(K + 57 /* ^(?: */), &rt::g_checked(n::G_COUNT, "COUNT")?)?, rt::k(K + 28 /* ) */))?, rt::k(K + 90))?, &V::Int(2))?);
    rt::gset(n::G_FIGURED, rt::pattern(rt::k(K + 91 /* \\d */), &V::Int(0))?);
    rt::gset(n::G__a_count, rt::def(&SIG__a_count, vec![], self::_a_count));
    rt::gset(n::G__the_figure, rt::def(&SIG__the_figure, vec![], self::_the_figure));
    rt::gset(n::G_ASKS_A_PART, rt::pattern(rt::k(K + 92), &V::Int(2))?);
    rt::gset(n::G_ASKING, rt::b(B::frozenset, &[rt::split(rt::k(K + 93))?], &[])?);
    rt::gset(n::G_A_PART_WORDS, V::Int(26));
    rt::gset(n::G__the_carrying_words, rt::def(&SIG__the_carrying_words, vec![], self::_the_carrying_words));
    rt::gset(n::G__the_clause_that_holds, rt::def(&SIG__the_clause_that_holds, vec![], self::_the_clause_that_holds));
    rt::gset(n::G_the_part_of_the_answer, rt::def(&SIG_the_part_of_the_answer, vec![], self::the_part_of_the_answer));
    rt::gset(n::G_answers_the_line, rt::def(&SIG_answers_the_line, vec![], self::answers_the_line));
    rt::gset(n::G_answer_for, rt::def(&SIG_answer_for, vec![], self::answer_for));
    rt::gset(n::G_PLAIN_ASK, rt::pattern(rt::k(K + 94), &V::Int(2))?);
    rt::gset(n::G_ASK_ONLY, rt::b(B::frozenset, &[rt::split(rt::k(K + 95))?], &[])?);
    rt::gset(n::G_A_QUANTITY_ASK, rt::pattern(rt::k(K + 96 /* \\b(?:how\\s+(?:much|many|long|often)|much|many|long|often)\\b */), &V::Int(2))?);
    rt::gset(n::G_A_WHEN, rt::pattern(rt::k(K + 97), &V::Int(2))?);
    rt::gset(n::G_PLAIN_LEADS, rt::k(K + 98).clone());
    rt::gset(n::G_STEP_ANSWERS, rt::k(K + 99).clone());
    rt::gset(n::G_A_STEP_ANSWER, V::Int(50));
    rt::gset(n::G__the_answer_just_given, rt::def(&SIG__the_answer_just_given, vec![], self::_the_answer_just_given));
    rt::gset(n::G__bare_step, rt::def(&SIG__bare_step, vec![], self::_bare_step));
    rt::gset(n::G_the_plain_ask, rt::def(&SIG_the_plain_ask, vec![], self::the_plain_ask));
    rt::gset(n::G_CLAUSE, rt::pattern(rt::k(K + 100 /* [,;:]\\s+|\\s+-\\s+ */), &V::Int(0))?);
    rt::gset(n::G__clauses, rt::def(&SIG__clauses, vec![], self::_clauses));
    rt::gset(n::G__first_clause, rt::def(&SIG__first_clause, vec![], self::_first_clause));
    rt::gset(n::G_NAME_ONLY, rt::b(B::frozenset, &[rt::split(rt::k(K + 101))?], &[])?);
    rt::gset(n::G_NOT_A_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 102))?], &[])?);
    rt::gset(n::G__one_of_a_list, rt::def(&SIG__one_of_a_list, vec![], self::_one_of_a_list));
    rt::gset(n::G__head_word, rt::def(&SIG__head_word, vec![], self::_head_word));
    rt::gset(n::G__subject_words, rt::def(&SIG__subject_words, vec![], self::_subject_words));
    rt::gset(n::G__the_entry_reply, rt::def(&SIG__the_entry_reply, vec![], self::_the_entry_reply));
    rt::gset(n::G__another_thing, rt::def(&SIG__another_thing, vec![], self::_another_thing));
    rt::gset(n::G__what_it_is_worth, rt::def(&SIG__what_it_is_worth, vec![], self::_what_it_is_worth));
    rt::gset(n::G__says_about, rt::def(&SIG__says_about, vec![], self::_says_about));
    rt::gset(n::G__the_thing_itself, rt::def(&SIG__the_thing_itself, vec![], self::_the_thing_itself));
    rt::gset(n::G__asks_about_a_new_thing, rt::def(&SIG__asks_about_a_new_thing, vec![], self::_asks_about_a_new_thing));
    rt::gset(n::G__step_about, rt::def(&SIG__step_about, vec![], self::_step_about));
    rt::gset(n::G__a_branch, rt::def(&SIG__a_branch, vec![], self::_a_branch));
    rt::gset(n::G__without_branches, rt::def(&SIG__without_branches, vec![], self::_without_branches));
    rt::gset(n::G__the_move_itself, rt::def(&SIG__the_move_itself, vec![], self::_the_move_itself));
    rt::gset(n::G_SPAN_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 103))?], &[])?);
    rt::gset(n::G_SPAN_WORDS_ABOUT, rt::b(B::frozenset, &[rt::split(rt::k(K + 104))?], &[])?);
    rt::gset(n::G_NUMBER_WORDS, rt::bit_or(&rt::b(B::frozenset, &[rt::split(rt::k(K + 105))?], &[])?, &rt::freeze({ let mut t210 = rt::Set::default();
    for x211 in rt::iter(&rt::b(B::range, &[V::Int(0), V::Int(100)], &[])?)? {
    let v_digit = x211;
    let y210 = rt::str(&v_digit);
    rt::set_put(&mut t210, y210)?;
    }
t210 }))?);
    rt::gset(n::G_LEAD_AND, rt::pattern(rt::k(K + 106 /* ^(?:and|then|but|or|also|so|plus)\\s+ */), &V::Int(2))?);
    rt::gset(n::G_HEADING, rt::pattern(rt::k(K + 107), &V::Int(2))?);
    rt::gset(n::G_HEADING_WORDS, V::Int(2));
    rt::gset(n::G_CLAUSE_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 108))?], &[])?);
    rt::gset(n::G__the_heading, rt::def(&SIG__the_heading, vec![], self::_the_heading));
    rt::gset(n::G__is_the_label_itself, rt::def(&SIG__is_the_label_itself, vec![], self::_is_the_label_itself));
    rt::gset(n::G__without_the_heading, rt::def(&SIG__without_the_heading, vec![], self::_without_the_heading));
    rt::gset(n::G_A_DURATION, rt::pattern(rt::k(K + 109), &V::Int(2))?);
    rt::gset(n::G__first_instruction, rt::def(&SIG__first_instruction, vec![], self::_first_instruction));
    rt::gset(n::G__opening_said, rt::def(&SIG__opening_said, vec![], self::_opening_said));
    rt::gset(n::G__is_a_span, rt::def(&SIG__is_a_span, vec![], self::_is_a_span));
    rt::gset(n::G__a_span_step, rt::def(&SIG__a_span_step, vec![], self::_a_span_step));
    rt::gset(n::G__opening_of, rt::def(&SIG__opening_of, vec![], self::_opening_of));
    rt::gset(n::G__names_nothing, rt::def(&SIG__names_nothing, vec![], self::_names_nothing));
    rt::gset(n::G__says_where, rt::def(&SIG__says_where, vec![], self::_says_where));
    rt::gset(n::G__a_step, rt::def(&SIG__a_step, vec![V::Undef, V::Bool(false)], self::_a_step));
    rt::gset(n::G__capital, rt::def(&SIG__capital, vec![], self::_capital));
    rt::gset(n::G_REPORT_SENTENCE, rt::pattern(rt::k(K + 14 /* (?<=[.!?])\\s+ */), &V::Int(0))?);
    rt::gset(n::G_REPORT_OPENS_ON_THE_THING, rt::pattern(rt::k(K + 110), &V::Int(2))?);
    rt::gset(n::G_REPORT_ASKS, rt::pattern(rt::k(K + 111), &V::Int(2))?);
    rt::gset(n::G_REPORT_BEHAVIOUR, rt::pattern(rt::k(K + 112), &V::Int(2))?);
    rt::gset(n::G_REPORT_NEGATES, rt::pattern(rt::k(K + 113), &V::Int(2))?);
    rt::gset(n::G_A_REFERRAL, rt::pattern(rt::k(K + 114), &V::Int(2))?);
    rt::gset(n::G_REPORT_WORDS, V::Int(14));
    rt::gset(n::G_REPORT_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 115))?], &[])?);
    rt::gset(n::G_NOT_AN_ANSWER, rt::k(K + 116).clone());
    rt::gset(n::G_OPENS_MID_THOUGHT, rt::pattern(rt::k(K + 117), &V::Int(2))?);
    rt::gset(n::G_stands_alone, rt::def(&SIG_stands_alone, vec![], self::stands_alone));
    rt::gset(n::G__report_stem, rt::def(&SIG__report_stem, vec![], self::_report_stem));
    rt::gset(n::G__report_content, rt::def(&SIG__report_content, vec![], self::_report_content));
    rt::gset(n::G_a_report_about_the_thing, rt::def(&SIG_a_report_about_the_thing, vec![], self::a_report_about_the_thing));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
