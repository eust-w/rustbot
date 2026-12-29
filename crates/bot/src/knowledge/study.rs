//! Generated from `bot/knowledge/study.py` by tools/py2rs.py.
//!
//! School and study: revising, remembering, essays, notes, and learning a language.
//!
//! Everything here is data on the merged `lookup.entry` contract: one entry per thing people
//! ask about, keyed by the words that identify it (revising, an essay, a words-in-Spanish
//! question) with a reply phrased the way a helpful older student would say it. The matcher
//! in lookup.py picks the entry; bot/modules/answers.py turns it into a reply.
//!
//! Two general mechanisms live here:
//! - START / ONE THING style advice is always concrete (do this today, for ten minutes),
//!   because "make a timetable" on its own is what the person has already failed at.
//! - PHRASES is a small table of everyday phrases in four languages, read by a callable
//!   reply, so one entry answers every "how do you say X in Y" question instead of one
//!   entry per phrase.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 269;
const K: u32 = 48218;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 21577;
    pub const G_unicodedata: u32 = 21578;
    pub const G_quantity: u32 = 21579;
    pub const G_A_WHAT_TO_WEAR: u32 = 21580;
    pub const G_entry: u32 = 21581;
    pub const G_ENGLISH_WORDS: u32 = 21582;
    pub const G_NERVES_BODY: u32 = 21583;
    pub const G_nerves_opening: u32 = 21584;
    pub const G_ANSWERS: u32 = 21585;
    pub const G_FRACTIONS_DIVIDE: u32 = 21586;
    pub const G_FRACTIONS_MULTIPLY: u32 = 21587;
    pub const G_FRACTIONS_ADD: u32 = 21588;
    pub const G_FRACTIONS_SIMPLIFY: u32 = 21589;
    pub const G_FRACTIONS_FIRST: u32 = 21590;
    pub const G__PAST_PAPERS: u32 = 21591;
    pub const G__PAST_PAPERS_WHEN: u32 = 21592;
    pub const G__PAST_PAPERS_ASK_WHEN: u32 = 21593;
    pub const G__past_papers_reply: u32 = 21594;
    pub const G__fractions_reply: u32 = 21595;
    pub const G_PHRASES: u32 = 21596;
    pub const G_WELSH_AND_IRISH: u32 = 21597;
    pub const G__concept: u32 = 21598;
    pub const G__by_language: u32 = 21599;
    pub const G_LANGUAGES: u32 = 21600;
    pub const G_CONCEPTS: u32 = 21601;
    pub const G_CONCEPT_WORDS: u32 = 21602;
    pub const G_NATIVE: u32 = 21603;
    pub const G__concept_name: u32 = 21604;
    pub const G__said_in: u32 = 21605;
    pub const G__language: u32 = 21606;
    pub const G__phrase: u32 = 21607;
    pub const G__say: u32 = 21608;
    pub const G__word: u32 = 21609;
    pub const G__plain: u32 = 21610;
    pub const G__A_MEANING_IS_ASKED: u32 = 21611;
    pub const G_LANGUAGE_NAMES: u32 = 21612;
    pub const G__ENGLISH_FURNITURE: u32 = 21613;
    pub const G__SOMETHING_WRITTEN: u32 = 21614;
    pub const G__A_CONCLUSION_SAID: u32 = 21615;
    pub const G__the_ending_is_written: u32 = 21616;
    pub const G__a_translation_is_asked: u32 = 21617;
    pub const G__what_does_it_mean: u32 = 21618;
    pub const G__MEANING_FRAME: u32 = 21619;
    pub const G__ASKED_OUTRIGHT: u32 = 21620;
    pub const G__ENGLISH_TOO: u32 = 21621;
    pub const G__a_word_is_being_asked_about: u32 = 21622;
    pub const G__find: u32 = 21623;
    pub const G__ABOUT_THE_PLATE: u32 = 21624;
    pub const G__SAY_OR_TRANSLATE: u32 = 21625;
    pub const G__PHRASE_ASK: u32 = 21626;
    pub const G__CORRECTION_WORDS: u32 = 21627;
    pub const G__CORRECTION_FURNITURE: u32 = 21628;
    pub const G__a_language_alone: u32 = 21629;
    pub const G__a_phrase_is_asked: u32 = 21630;
    pub const G__say_in_language: u32 = 21631;
    pub const G__A_DEGREE_OF_HEAT: u32 = 21632;
    pub const G__TEMPERATURE_DEGREES: u32 = 21633;
    pub const G__NUMBER_WORDS: u32 = 21634;
    pub const G__a_number_word: u32 = 21635;
    pub const G__the_degrees_are_heat: u32 = 21636;
    pub const G__FAILING: u32 = 21637;
    pub const G__EXAM_IN_THE_WORDS: u32 = 21638;
    pub const G__a_failure_of_something_else: u32 = 21639;
    pub const G_NOT_AN_EXAM: u32 = 21640;
    pub const G_NOT_A_PERSONS_NOTE: u32 = 21641;
    pub const G_LOSING_TRACK_OF_MONEY: u32 = 21642;
    pub const G_TEST_AS_A_VERB: u32 = 21643;
    pub const G_TIME_AFTER_TEST: u32 = 21644;
    pub const G_LEARNING_OBJECTS: u32 = 21645;
    pub const G__a_test_of_a_thing: u32 = 21646;
    pub const G__unless_testing_a_thing: u32 = 21647;
    pub const G_ASLEEP: u32 = 21648;
    pub const G__OTHER_PEOPLE: u32 = 21649;
    pub const G__FORGETTING: u32 = 21650;
    pub const G_EXAM_NERVES: u32 = 21651;
    pub const G__exam_nerves: u32 = 21652;
    pub const G__somebody_else_forgets: u32 = 21653;
    pub const G_REST_ASK: u32 = 21654;
    pub const G_NOT_A_START_OF_EXAMS: u32 = 21655;
    pub const G_NOT_REVISION: u32 = 21656;
    pub const G_LANGUAGE_LEARNING: u32 = 21657;
    pub const G_MOCK: u32 = 21658;
    pub const G_HOW_ASK: u32 = 21659;
    pub const G_A_SUBJECT: u32 = 21660;
    pub const G_A_MARK_NOT_A_GRADE: u32 = 21661;
    pub const G_COUNTED_AFTER: u32 = 21662;
    pub const G_GRADE_NAME: u32 = 21663;
    pub const G_LETTER_GRADES: u32 = 21664;
    pub const G_TOP_GRADES: u32 = 21665;
    pub const G__grade_in: u32 = 21666;
    pub const G__grade_sentence: u32 = 21667;
    pub const G_SCORE: u32 = 21668;
    pub const G__score_out_of: u32 = 21669;
    pub const G__score_sentence: u32 = 21670;
    pub const G__grade_answer: u32 = 21671;
    pub const G__mock_answer: u32 = 21672;
    pub const G__FEELS_WRONGED: u32 = 21673;
    pub const G__IS_CHILD: u32 = 21674;
    pub const G__SCHOOL_THINGS: u32 = 21675;
    pub const G__a_school_line: u32 = 21676;
    pub const G__strict_teacher: u32 = 21677;
    pub const G_LANGUAGE_HOURS: u32 = 21678;
    pub const G__names_a_language: u32 = 21679;
    pub const G__the_language_the_chat_named: u32 = 21680;
    pub const G__language_hours: u32 = 21681;
    pub const G__FORGET_TO_DO: u32 = 21682;
    pub const G__THE_PAGE: u32 = 21683;
    pub const G__LAST_TIME: u32 = 21684;
    pub const G__HOW_TO_REMEMBER: u32 = 21685;
    pub const G__the_page_is_what_was_forgotten: u32 = 21686;
    pub const G_CLASS_BAND: u32 = 21687;
    pub const G_CLASS_SAYS: u32 = 21688;
    pub const G_CLASS_NAMES: u32 = 21689;
    pub const G_CLASS_ALONE: u32 = 21690;
    pub const G_NOT_THE_CLASS: u32 = 21691;
    pub const G__classes_named: u32 = 21692;
    pub const G_HALF_OF_CLASS: u32 = 21693;
    pub const G__half_of_class_said: u32 = 21694;
    pub const G_PASS_MARK: u32 = 21695;
    pub const G__university_pass_mark: u32 = 21696;
    pub const G_ENTRIES: u32 = 21697;
    pub const G__REMEMBERS: u32 = 21698;
    pub const G__MEMORISE: u32 = 21699;
    pub const G__memorise: u32 = 21700;
    pub const G__LATER_STUDY: u32 = 21701;
    pub const G__CAREER_CHANGE: u32 = 21702;
    pub const G__NOT_AGE_STUDY: u32 = 21703;
    pub const G__AGE_ASK: u32 = 21704;
    pub const G__AGE_NUMBER: u32 = 21705;
    pub const G__study_later: u32 = 21706;
    pub const G__COURSE_TIME: u32 = 21707;
    pub const G__course_hours: u32 = 21708;
    pub const G_COURSE_HOURS: u32 = 21709;
    pub const G__GRADES_ROUTE: u32 = 21710;
    pub const G__job_grades: u32 = 21711;
    pub const G_EXAM_WHEN: u32 = 21712;
    pub const G__exam_when: u32 = 21713;
    pub const G_CAREER_SUBJECTS: u32 = 21714;
    pub const G_THE_GENERAL_CAREER: u32 = 21715;
    pub const G_JOB_LENGTHS: u32 = 21716;
    pub const G__ASKS_THE_LENGTH: u32 = 21717;
    pub const G__DONE_IT_BEFORE: u32 = 21718;
    pub const G__the_job_row: u32 = 21719;
    pub const G__the_length_answer: u32 = 21720;
    pub const G__career_subjects: u32 = 21721;
    pub const G_EXTENSION_ASK: u32 = 21722;
    pub const G_ESSAY_WORDS: u32 = 21723;
    pub const G__CHILD: u32 = 21724;
    pub const G__AGE_SAID: u32 = 21725;
    pub const G__the_age_of_a_child: u32 = 21726;
    pub const G__WRITING_HAND: u32 = 21727;
    pub const G_the_writing_card: u32 = 21728;
    pub const G__ASKED_TO_MOVE: u32 = 21729;
    pub const G__THE_ANNOUNCEMENT: u32 = 21730;
    pub const G__LEAD_IN: u32 = 21731;
    pub const G__asks_to_move: u32 = 21732;
    pub const G_CATCHING_UP: u32 = 21733;
}


/// The past-papers answer, opening with the timing when the line asks when to start.
pub fn _past_papers_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_words = V::Undef;
    v_line = rt::lower(&rt::str(&{ let o4 = rt::get(&{ let o6 = v_reading.clone(); if rt::truthy(&o6) { o6 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o4) { o4 } else { { let o1 = rt::get(&{ let o3 = v_reading.clone(); if rt::truthy(&o3) { o3 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* norm */))?; if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    v_words = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 3 /* [a-z']+ */).clone(), v_line.clone()], &[])?], &[])?;
    if ({ let mut r7 = false;
    'g7: for x8 in rt::iter(&rt::g(n::G__PAST_PAPERS_ASK_WHEN))? {
    let v_word = x8;
    if rt::contains(&v_words, &v_word)? { r7 = true; break 'g7; }
    }
r7 } && (rt::contains(&v_words, rt::k(K + 4 /* when */))? || rt::contains(&v_words, rt::k(K + 5 /* should */))? || rt::contains(&v_words, rt::k(K + 6 /* start */))? || rt::contains(&v_words, rt::k(K + 7 /* begin */))? || rt::contains(&v_line, rt::k(K + 8 /* how long */))? || rt::contains(&v_line, rt::k(K + 9 /* how many */))? || rt::contains(&v_words, rt::k(K + 10 /* soon */))?)) {
        return Ok(rt::g(n::G__PAST_PAPERS_WHEN));
    }
    return Ok(rt::g(n::G__PAST_PAPERS));
}
static SIG__past_papers_reply: rt::Sig = rt::Sig { name: "_past_papers_reply", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// The fractions answer, opening with the operation the line asks about.
pub fn _fractions_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_words = V::Undef;
    let mut v_asking = V::Undef;
    let mut v_said = V::Undef;
    v_line = rt::lower(&rt::str(&{ let o12 = rt::get(&{ let o14 = v_reading.clone(); if rt::truthy(&o14) { o14 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o12) { o12 } else { { let o9 = rt::get(&{ let o11 = v_reading.clone(); if rt::truthy(&o11) { o11 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* norm */))?; if rt::truthy(&o9) { o9 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    v_words = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 3 /* [a-z']+ */).clone(), v_line.clone()], &[])?], &[])?;
    'l16: for x15 in rt::iter(&rt::g(n::G_FRACTIONS_FIRST))? {
        let w17 = x15;
        let u17 = rt::unpack(&w17, 2)?;
        v_asking = u17[0].clone();
        v_said = u17[1].clone();
        if { let mut r18 = false;
        'g18: for x19 in rt::iter(&v_asking)? {
        let v_word = x19;
        if rt::contains(&v_words, &v_word)? { r18 = true; break 'g18; }
        }
r18 } {
            return Ok(v_said.clone());
        }
    }
    return Ok(rt::g(n::G_FRACTIONS_MULTIPLY));
}
static SIG__fractions_reply: rt::Sig = rt::Sig { name: "_fractions_reply", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// True when the line is about the end of something written, not the end of anything.
pub fn _the_ending_is_written(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_clean = V::Undef;
    let mut v_word = V::Undef;
    v_clean = rt::lower(&rt::method(rt::k(K + 11 /*   */), "join", &[rt::split(&rt::str(&{ let o21 = rt::get(&v_understood, rt::k(K + 12 /* clean */))?; if rt::truthy(&o21) { o21 } else { { let o20 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o20) { o20 } else { rt::k(K + 0 /*  */).clone() } } } }))?], &[])?)?;
    if !rt::truthy(&v_clean) {
        return Ok(V::Bool(false));
    }
    'l23: for x22 in rt::iter(&rt::add(&rt::g(n::G__A_CONCLUSION_SAID), &rt::g(n::G__SOMETHING_WRITTEN))?)? {
        v_word = x22;
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 13 /* (?<![a-z0-9]) */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 14 /* (?![a-z0-9]) */))?, v_clean.clone()], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__the_ending_is_written: rt::Sig = rt::Sig { name: "_the_ending_is_written", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks for the meaning of a foreign word, not when it uses an English one.
pub fn _a_translation_is_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_clean = V::Undef;
    let mut v_words = V::Undef;
    let mut v_content = V::Undef;
    let mut v_named = V::Undef;
    v_clean = rt::lower(&rt::str(&{ let o25 = rt::get(&v_understood, rt::k(K + 12 /* clean */))?; if rt::truthy(&o25) { o25 } else { { let o24 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o24) { o24 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    if rt::truthy(&rt::method(&rt::g(n::G__A_MEANING_IS_ASKED), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    v_words = V::list({ let mut l26: Vec<V> = Vec::new();
    for x27 in rt::iter(&{ let o28 = rt::get(&v_understood, rt::k(K + 16 /* words */))?; if rt::truthy(&o28) { o28 } else { rt::k(K + 15).clone() } })? {
    let v_word = x27;
    l26.push(rt::lower(&rt::str(&v_word))?);
    }
l26 });
    v_content = V::list({ let mut l29: Vec<V> = Vec::new();
    for x30 in rt::iter(&v_words)? {
    let v_word = x30;
    if !!rt::contains(&rt::g(n::G__ENGLISH_FURNITURE), &v_word)? { continue; }
    l29.push(v_word.clone());
    }
l29 });
    v_named = V::Bool({ let mut r31 = false;
    'g31: for x32 in rt::iter(&rt::g(n::G_LANGUAGE_NAMES))? {
    let v_name = x32;
    if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 17 /* (?<![a-z]) */), &v_name)?, rt::k(K + 18 /* (?![a-z]) */))?, v_clean.clone()], &[])?) { r31 = true; break 'g31; }
    }
r31 });
    if (rt::truthy(&v_named) && ({ let mut r33 = false;
    'g33: for x34 in rt::iter(&v_content)? {
    let v_word = x34;
    if rt::contains(&rt::g(n::G_NATIVE), &v_word)? { r33 = true; break 'g33; }
    }
r33 } || rt::truthy(&rt::method(&rt::g(n::G__A_MEANING_IS_ASKED), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::b(B::re_search, &[rt::k(K + 19 /* \\bsay\\b|\\bhow do you\\b|\\bhow do i\\b */).clone(), v_clean.clone()], &[])?))) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::truthy(&v_content) && { let mut r37 = true;
    'g37: for x38 in rt::iter(&v_content)? {
    let v_word = x38;
    if !rt::contains(&rt::g(n::G_NATIVE), &v_word)? { r37 = false; break 'g37; }
    }
r37 })));
}
static SIG__a_translation_is_asked: rt::Sig = rt::Sig { name: "_a_translation_is_asked", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Answer "what does <foreign word> mean" from the phrases table, backwards.
pub fn _what_does_it_mean(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_word = V::Undef;
    let mut v_language = V::Undef;
    let mut v_concept = V::Undef;
    let mut v_english = V::Undef;
    if !rt::truthy(&self::_a_translation_is_asked(&[v_understood.clone()])?) {
        return Ok(V::None);
    }
    v_clean = rt::lower(&{ let o39 = rt::get(&v_understood, rt::k(K + 12 /* clean */))?; if rt::truthy(&o39) { o39 } else { rt::k(K + 0 /*  */).clone() } })?;
    'l41: for x40 in rt::iter(&rt::b(B::sorted, &[rt::g(n::G_NATIVE)], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
        v_word = x40;
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 17 /* (?<![a-z]) */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 18 /* (?![a-z]) */))?, v_clean.clone()], &[])?) {
            let w42 = rt::index(&rt::g(n::G_NATIVE), &v_word)?;
            let u42 = rt::unpack(&w42, 2)?;
            v_language = u42[0].clone();
            v_concept = u42[1].clone();
            v_english = if rt::eq_str(&v_concept, "i don't understand") { rt::k(K + 21 /* I don't understand */).clone() } else { v_concept.clone() };
            return Ok({ let mut s43 = String::new(); s43.push_str("That is "); rt::push_str(&mut s43, &rt::index(&rt::g(n::G_LANGUAGES), &v_language)?); s43.push_str(" for '"); rt::push_str(&mut s43, &v_english); s43.push_str("'. It is a phrase people say a lot, so learn it whole and out loud rather than word by word, and the reply you get back will tell you whether it landed."); V::from(s43) });
        }
    }
    return Ok(V::None);
}
static SIG__what_does_it_mean: rt::Sig = rt::Sig { name: "_what_does_it_mean", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line asks what a word means, and the word in it is the thing asked about.
pub fn _a_word_is_being_asked_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_named = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o47 = rt::get(&{ let o49 = v_understood.clone(); if rt::truthy(&o49) { o49 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 12 /* clean */))?; if rt::truthy(&o47) { o47 } else { { let o44 = rt::get(&{ let o46 = v_understood.clone(); if rt::truthy(&o46) { o46 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o44) { o44 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    if !rt::truthy(&rt::method(&rt::g(n::G__MEANING_FRAME), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_named = V::list({ let mut l50: Vec<V> = Vec::new();
    for x51 in rt::iter(&rt::g(n::G_NATIVE))? {
    let v_word = x51;
    if !rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 17 /* (?<![a-z]) */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 18 /* (?![a-z]) */))?, v_said.clone()], &[])?) { continue; }
    l50.push(v_word.clone());
    }
l50 });
    if !rt::truthy(&v_named) {
        return Ok(V::Bool(false));
    }
    if { let mut r52 = false;
    'g52: for x53 in rt::iter(&v_named)? {
    let v_word = x53;
    if !rt::contains(&rt::g(n::G__ENGLISH_TOO), &v_word)? { r52 = true; break 'g52; }
    }
r52 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::truthy(&self::_find(&[v_said.clone(), rt::g(n::G_LANGUAGES)])?) || rt::contains(&v_said, rt::k(K + 23 /* \" */))? || rt::contains(&v_said, rt::k(K + 22 /* “ */))?)));
}
static SIG__a_word_is_being_asked_about: rt::Sig = rt::Sig { name: "_a_word_is_being_asked_about", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _find(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_table = a[1].clone();
    let mut v_name = V::Undef;
    'l55: for x54 in rt::iter(&rt::b(B::sorted, &[v_table.clone()], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
        v_name = x54;
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 24 /* \\b */), &rt::b(B::re_escape, &[v_name.clone()], &[])?)?, rt::k(K + 24 /* \\b */))?, v_text.clone()], &[])?) {
            return Ok(v_name.clone());
        }
    }
    return Ok(V::None);
}
static SIG__find: rt::Sig = rt::Sig { name: "_find", params: &["text", "table"], positional: 2, vararg: false, kwarg: false };

/// The PHRASES key the line is asking about, with word edges respected either side.
pub fn _concept(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_alternatives = V::Undef;
    let mut v_name = V::Undef;
    let mut v_alternative = V::Undef;
    'l57: for x56 in rt::iter(&rt::g(n::G_CONCEPTS))? {
        let w58 = x56;
        let u58 = rt::unpack(&w58, 2)?;
        v_alternatives = u58[0].clone();
        v_name = u58[1].clone();
        'l60: for x59 in rt::iter(&v_alternatives)? {
            v_alternative = x59;
            if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 17 /* (?<![a-z]) */), &rt::b(B::re_escape, &[v_alternative.clone()], &[])?)?, rt::k(K + 18 /* (?![a-z]) */))?, v_text.clone()], &[])?) {
                return Ok(v_name.clone());
            }
        }
    }
    return Ok(V::None);
}
static SIG__concept: rt::Sig = rt::Sig { name: "_concept", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line is a language and nothing else: `actually french`, `what about spanish`.
///
/// A correction that swaps one language for another is a language line, and the phrasebook is
/// the answer it wants. #11118's fence on "what was the french revolution" stood the phrasebook
/// down for every line that named a language without a say or translate in it, so `actually
/// french` after "im learning spanish" lost the French phrases and got "I'm listening - say more
/// if it helps." The history question it was written for names a language among other words;
/// this one has nothing else in it.
pub fn _a_language_alone(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = V::Undef;
    v_words = V::list({ let mut l61: Vec<V> = Vec::new();
    for x62 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 3 /* [a-z']+ */).clone(), v_text.clone()], &[])?)? {
    let v_word = x62;
    if !!rt::contains(&rt::g(n::G__CORRECTION_FURNITURE), &v_word)? { continue; }
    l61.push(v_word.clone());
    }
l61 });
    return Ok(V::Bool((rt::truthy(&v_words) && { let mut r65 = true;
    'g65: for x66 in rt::iter(&v_words)? {
    let v_word = x66;
    if !rt::contains(&rt::g(n::G_LANGUAGE_NAMES), &v_word)? { r65 = false; break 'g65; }
    }
r65 })));
}
static SIG__a_language_alone: rt::Sig = rt::Sig { name: "_a_language_alone", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks for a phrase in another language rather than mentioning one.
pub fn _a_phrase_is_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::method(rt::k(K + 11 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o70 = rt::get(&{ let o72 = v_understood.clone(); if rt::truthy(&o72) { o72 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 12 /* clean */))?; if rt::truthy(&o70) { o70 } else { { let o67 = rt::get(&{ let o69 = v_understood.clone(); if rt::truthy(&o69) { o69 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o67) { o67 } else { rt::k(K + 0 /*  */).clone() } } } }))?)?], &[])?;
    if rt::truthy(&rt::method(&rt::g(n::G__PHRASE_ASK), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::call(&rt::g(n::G__concept), &[v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(self::_a_language_alone(&[v_text.clone()])?);
}
static SIG__a_phrase_is_asked: rt::Sig = rt::Sig { name: "_a_phrase_is_asked", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Answer "how do you say <phrase> in <language>" from the PHRASES table.
pub fn _say_in_language(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_language = V::Undef;
    let mut v_concept = V::Undef;
    let mut v_pair = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_say = V::Undef;
    let mut v_question = V::Undef;
    v_clean = rt::lower(&{ let o73 = rt::get(&v_understood, rt::k(K + 12 /* clean */))?; if rt::truthy(&o73) { o73 } else { rt::k(K + 0 /*  */).clone() } })?;
    if (rt::truthy(&rt::method(&rt::g(n::G__ABOUT_THE_PLATE), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__SAY_OR_TRANSLATE), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_language = self::_find(&[v_clean.clone(), rt::g(n::G_LANGUAGES)])?;
    if !rt::truthy(&v_language) {
        return Ok(V::None);
    }
    v_concept = rt::call(&rt::g(n::G__concept), &[v_clean.clone()], &[])?;
    if !rt::truthy(&v_concept) {
        return Ok({ let mut s74 = String::new(); s74.push_str("Learn "); rt::push_str(&mut s74, &rt::index(&rt::g(n::G_LANGUAGES), &v_language)?); s74.push_str(" as a set of whole phrases rather than word by word, and learn them out loud: 'hello', 'please', 'thank you', 'sorry, I don't understand', 'do you speak English?' and 'how much is that?' cover most of a short trip. Ask me any of those in one language and I will give you the phrase and how to say it."); V::from(s74) });
    }
    v_pair = rt::get(&rt::method(&rt::g(n::G_PHRASES), "get", &[v_concept.clone(), V::dict(rt::Dict::default())], &[])?, &v_language)?;
    if !rt::truthy(&v_pair) {
        return Ok({ let mut s76 = String::new(); s76.push_str("Learn "); rt::push_str(&mut s76, &rt::index(&rt::g(n::G_LANGUAGES), &v_language)?); s76.push_str(" as a set of whole phrases rather than word by word, and learn them out loud: 'hello', 'please', 'thank you', 'sorry, I don't understand', 'do you speak English?' and 'how much is that?' cover most of a short trip. Ask me any of those in one language and I will give you the phrase and how to say it."); V::from(s76) });
    }
    let w77 = v_pair.clone();
    let u77 = rt::unpack(&w77, 2)?;
    v_phrase = u77[0].clone();
    v_say = u77[1].clone();
    v_question = if !rt::eq_str(&v_concept, "i don't understand") { v_concept.clone() } else { rt::k(K + 21 /* I don't understand */).clone() };
    return Ok({ let mut s78 = String::new(); s78.push_str("'"); rt::push_str(&mut s78, &rt::method(&v_question, "capitalize", &[], &[])?); s78.push_str("' in "); rt::push_str(&mut s78, &rt::index(&rt::g(n::G_LANGUAGES), &v_language)?); s78.push_str(" is "); rt::push_str(&mut s78, &v_phrase); s78.push_str(" — say it roughly \""); rt::push_str(&mut s78, &v_say); s78.push_str("\". Learn it out loud a few times rather than reading it, and people will understand you even if the pronunciation is not perfect."); V::from(s78) });
}
static SIG__say_in_language: rt::Sig = rt::Sig { name: "_say_in_language", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _a_number_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_word = V::Undef;
    let mut v_part = V::Undef;
    'l80: for x79 in rt::iter(&v_words)? {
        v_word = x79;
        'l82: for x81 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 25 /* [-\\s] */).clone(), v_word.clone()], &[])?)? {
            v_part = x81;
            if rt::contains(&rt::g(n::G__NUMBER_WORDS), &v_part)? {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_number_word: rt::Sig = rt::Sig { name: "_a_number_word", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// False when "N degrees" is a temperature rather than a qualification.
///
/// A number before "degrees" is a temperature unless the line says something else about
/// studying: "35 degrees in my exam" is a mark, "wedding in italy and 35 degrees" is the
/// weather. The word "degree" itself cannot count as the study word, because the phrase
/// carries it.
pub fn _the_degrees_are_heat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_words = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o84 = rt::get(&v_understood, rt::k(K + 12 /* clean */))?; if rt::truthy(&o84) { o84 } else { { let o83 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o83) { o83 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    v_words = rt::b(B::set, &[{ let o85 = rt::get(&v_understood, rt::k(K + 16 /* words */))?; if rt::truthy(&o85) { o85 } else { rt::k(K + 15).clone() } }], &[])?;
    if !rt::meets(&rt::const_set(rt::k(K + 26), false), &v_words)? {
        return Ok(V::Bool(true));
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G__TEMPERATURE_DEGREES), "search", &[v_text.clone()], &[])?) || rt::truthy(&self::_a_number_word(&[v_words.clone()])?)) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::sub(&v_words, &rt::const_set(rt::k(K + 26), false))?, "intersection", &[rt::g(n::G__EXAM_IN_THE_WORDS)], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 27).clone(), v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG__the_degrees_are_heat: rt::Sig = rt::Sig { name: "_the_degrees_are_heat", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line fails at something that is not named as an exam.
///
/// "i failed" is a key of the exam-resit answer, and with the "i" and "my" of its second key
/// list it was enough on its own: "im learning to drive at 40" / "i failed my test twice" was
/// told to speak to the school or college on results day about a resit in maths and English,
/// and a swim badge went the same way. The exam words above are what makes a bare failure an
/// exam question; without one, the thing they failed at is the chat's own subject.
pub fn _a_failure_of_something_else(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    v_words = V::list({ let mut l86: Vec<V> = Vec::new();
    for x87 in rt::iter(&{ let o88 = rt::get(&{ let o90 = v_understood.clone(); if rt::truthy(&o90) { o90 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 16 /* words */))?; if rt::truthy(&o88) { o88 } else { V::list(vec![]) } })? {
    let v_word = x87;
    l86.push(rt::lower(&rt::str(&v_word))?);
    }
l86 });
    if !{ let mut r91 = false;
    'g91: for x92 in rt::iter(&v_words)? {
    let v_word = x92;
    if rt::contains(&rt::g(n::G__FAILING), &v_word)? { r91 = true; break 'g91; }
    }
r91 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!{ let mut r93 = false;
    'g93: for x94 in rt::iter(&v_words)? {
    let v_word = x94;
    if rt::contains(&rt::g(n::G__EXAM_IN_THE_WORDS), &v_word)? { r93 = true; break 'g93; }
    }
r93 }));
}
static SIG__a_failure_of_something_else: rt::Sig = rt::Sig { name: "_a_failure_of_something_else", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when "test" in this line is the verb and the thing after it is the subject.
pub fn _a_test_of_a_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_words = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_text = { let o96 = rt::get(&v_understood, rt::k(K + 28 /* norm_text */))?; if rt::truthy(&o96) { o96 } else { { let o95 = rt::get(&v_understood, rt::k(K + 12 /* clean */))?; if rt::truthy(&o95) { o95 } else { rt::k(K + 0 /*  */).clone() } } } };
    if (!rt::truthy(&v_text) || !rt::truthy(&rt::method(&rt::g(n::G_TEST_AS_A_VERB), "search", &[rt::str(&v_text)], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_TIME_AFTER_TEST), "search", &[rt::str(&v_text)], &[])?) {
        return Ok(V::Bool(false));
    }
    v_words = V::set({ let mut t97 = rt::Set::default();
    for x98 in rt::iter(&{ let o99 = rt::get(&v_understood, rt::k(K + 16 /* words */))?; if rt::truthy(&o99) { o99 } else { V::list(vec![]) } })? {
    let v_word = x98;
    let y97 = rt::lower(&rt::str(&v_word))?;
    rt::set_put(&mut t97, y97)?;
    }
t97 });
    return Ok(V::Bool(!rt::meets(&v_words, &rt::g(n::G_LEARNING_OBJECTS))?));
}
static SIG__a_test_of_a_thing: rt::Sig = rt::Sig { name: "_a_test_of_a_thing", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The reply, unless the line is testing a thing rather than revising for a test.
pub fn _unless_testing_a_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_answer = V::Undef;
    v_answer = { static SIG: rt::Sig = rt::Sig { name: "answer", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; let v_reply = v_reply.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    if rt::truthy(&self::_a_test_of_a_thing(&[v_understood.clone()])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(v_reply.clone());
}) };
    return Ok(v_answer.clone());
}
static SIG__unless_testing_a_thing: rt::Sig = rt::Sig { name: "_unless_testing_a_thing", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// The exam nerves answer, with the body named first when the line is a symptom.
pub fn _exam_nerves(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o101 = rt::get(&v_understood, rt::k(K + 12 /* clean */))?; if rt::truthy(&o101) { o101 } else { { let o100 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o100) { o100 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    if { let mut r102 = false;
    'g102: for x103 in rt::iter(&rt::g(n::G_NERVES_BODY))? {
    let v_phrase = x103;
    if rt::contains(&v_said, &v_phrase)? { r102 = true; break 'g102; }
    }
r102 } {
        return Ok(rt::add(&rt::add(&crate::knowledge::wording::nerves_opening(&[v_said.clone(), rt::k(K + 29 /* before an exam */).clone(), rt::k(K + 30 /* adrenaline, not a bug */).clone()])?, rt::k(K + 31))?, &rt::g(n::G_EXAM_NERVES))?);
    }
    return Ok(rt::g(n::G_EXAM_NERVES));
}
static SIG__exam_nerves: rt::Sig = rt::Sig { name: "_exam_nerves", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the forgetting in the line belongs to another person, not the speaker.
pub fn _somebody_else_forgets(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    v_words = V::list({ let mut l104: Vec<V> = Vec::new();
    for x105 in rt::iter(&{ let o106 = rt::get(&{ let o108 = v_understood.clone(); if rt::truthy(&o108) { o108 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 16 /* words */))?; if rt::truthy(&o106) { o106 } else { V::list(vec![]) } })? {
    let v_word = x105;
    l104.push(rt::lower(&rt::str(&v_word))?);
    }
l104 });
    if !{ let mut r109 = false;
    'g109: for x110 in rt::iter(&v_words)? {
    let v_word = x110;
    if rt::contains(&rt::g(n::G__FORGETTING), &v_word)? { r109 = true; break 'g109; }
    }
r109 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r111 = false;
    'g111: for x112 in rt::iter(&v_words)? {
    let v_word = x112;
    if rt::contains(&rt::g(n::G__OTHER_PEOPLE), &v_word)? { r111 = true; break 'g111; }
    }
r111 }));
}
static SIG__somebody_else_forgets: rt::Sig = rt::Sig { name: "_somebody_else_forgets", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The grade number the line is about, or None when the number is a count.
///
/// A grade is a number on its own ("a grade 4", "got a 5 in maths"). A score is a number
/// with something either side of it ("5 marks ... out of 10", "4 out of 9 in my mock"),
/// and reading that as a GCSE grade tells a person their 4 out of 9 is a standard pass.
pub fn _grade_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_n = V::Undef;
    let mut v_word = V::Undef;
    let mut v_match = V::Undef;
    let mut v_before = V::Undef;
    let mut v_after = V::Undef;
    let mut v_next_two = V::Undef;
    v_words = rt::split(&rt::method(&v_clean, "replace", &[rt::k(K + 32 /* , */).clone(), rt::k(K + 11 /*   */).clone()], &[])?)?;
    'l114: for x113 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w115 = x113;
        let u115 = rt::unpack(&w115, 2)?;
        v_n = u115[0].clone();
        v_word = u115[1].clone();
        v_match = rt::b(B::re_fullmatch, &[rt::k(K + 33 /* ([1-9])%? */).clone(), v_word.clone()], &[])?;
        if !rt::truthy(&v_match) {
            continue 'l114;
        }
        v_before = if rt::truthy(&v_n) { rt::index(&v_words, &rt::sub(&v_n, &V::Int(1))?)? } else { rt::k(K + 0 /*  */).clone() };
        v_after = if rt::lt(&rt::add(&v_n, &V::Int(1))?, &V::int(rt::len(&v_words)?))? { rt::index(&v_words, &rt::add(&v_n, &V::Int(1))?)? } else { rt::k(K + 0 /*  */).clone() };
        v_next_two = rt::method(rt::k(K + 11 /*   */), "join", &[rt::slice(&v_words, &rt::add(&v_n, &V::Int(1))?, &rt::add(&v_n, &V::Int(3))?, &V::None)?], &[])?;
        if (rt::contains(&rt::g(n::G_A_MARK_NOT_A_GRADE), &v_before)? || rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 34 /* % */).clone()], &[])?)) {
            continue 'l114;
        }
        if (rt::contains(&rt::g(n::G_COUNTED_AFTER), &v_after)? || rt::truthy(&rt::method(&v_next_two, "startswith", &[rt::k(K + 35 /* a level */).clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_GRADE_NAME), "match", &[v_next_two.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_LETTER_GRADES), "match", &[v_next_two.clone()], &[])?)) {
            continue 'l114;
        }
        return Ok(rt::method(&v_match, "group", &[V::Int(1)], &[])?);
    }
    return Ok(V::None);
}
static SIG__grade_in: rt::Sig = rt::Sig { name: "_grade_in", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// What one GCSE grade is worth, in the words a person wants to hear.
pub fn _grade_sentence(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_grade = a[0].clone();
    let mut v_a = V::Undef;
    if rt::eq_str(&v_grade, "9") {
        return Ok(rt::k(K + 37 /* A 9 is the top grade, above the old A*. */).clone());
    }
    if rt::contains(rt::k(K + 38), &v_grade)? {
        v_a = if rt::eq_str(&v_grade, "8") { rt::k(K + 40 /* An */).clone() } else { rt::k(K + 41 /* A */).clone() };
        return Ok({ let mut s116 = String::new(); rt::push_str(&mut s116, &v_a); s116.push_str(" "); rt::push_str(&mut s116, &v_grade); s116.push_str(" is a top grade, the old A and above."); V::from(s116) });
    }
    if rt::eq_str(&v_grade, "6") {
        return Ok(rt::k(K + 43 /* A 6 is a good pass, about the old B. */).clone());
    }
    if rt::eq_str(&v_grade, "5") {
        return Ok(rt::k(K + 45).clone());
    }
    if rt::eq_str(&v_grade, "4") {
        return Ok(rt::k(K + 47).clone());
    }
    return Ok({ let mut s117 = String::new(); s117.push_str("A "); rt::push_str(&mut s117, &v_grade); s117.push_str(" is below a pass at GCSE. Most sixth forms and colleges take you on other subjects and have you retake English or maths alongside, and that retake is free until you are 18, so it does not close anything on its own."); V::from(s117) });
}
static SIG__grade_sentence: rt::Sig = rt::Sig { name: "_grade_sentence", params: &["grade"], positional: 1, vararg: false, kwarg: false };

/// A score and the total it is out of ("4 out of 9", "5 marks out of 10"), or None.
///
/// Half marks on a piece of work is a proportion, not a grade: the useful thing to say is how
/// much of the paper that is and which questions lost the rest, because one homework score
/// says nothing about where a person stands in the subject overall.
pub fn _score_out_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_got = V::Undef;
    let mut v_total = V::Undef;
    v_match = rt::method(&rt::g(n::G_SCORE), "search", &[v_clean.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    let p118_0 = rt::b(B::int, &[rt::method(&v_match, "group", &[V::Int(1)], &[])?], &[])?;
    let p118_1 = rt::b(B::int, &[rt::method(&v_match, "group", &[V::Int(2)], &[])?], &[])?;
    v_got = p118_0;
    v_total = p118_1;
    if (!{ let c119_0 = V::Int(1); let c119_1 = v_got.clone(); rt::le(&c119_0, &c119_1)? && { let c119_2 = v_total.clone(); rt::le(&c119_1, &c119_2)? && { let c119_3 = V::Int(200); rt::le(&c119_2, &c119_3)? } } } || rt::lt(&v_total, &V::Int(5))?) {
        return Ok(V::None);
    }
    return Ok(V::tuple(vec![v_got.clone(), v_total.clone(), rt::b(B::round, &[rt::div(&rt::mul(&V::Int(100), &v_got)?, &v_total)?], &[])?]));
}
static SIG__score_out_of: rt::Sig = rt::Sig { name: "_score_out_of", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// How much of the paper that is, in the words a person uses about their own work.
pub fn _score_sentence(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_score = a[0].clone();
    let mut v_got = V::Undef;
    let mut v_total = V::Undef;
    let mut v_percent = V::Undef;
    let mut v_part = V::Undef;
    let w120 = v_score.clone();
    let u120 = rt::unpack(&w120, 3)?;
    v_got = u120[0].clone();
    v_total = u120[1].clone();
    v_percent = u120[2].clone();
    v_part = if { let c121_0 = V::Int(40); let c121_1 = v_percent.clone(); rt::le(&c121_0, &c121_1)? && { let c121_2 = V::Int(60); rt::le(&c121_1, &c121_2)? } } { rt::k(K + 48 /* about half */).clone() } else { if rt::gt(&v_percent, &V::Int(60))? { rt::k(K + 49 /* most */).clone() } else { rt::k(K + 50 /* under half */).clone() } };
    return Ok({ let mut s122 = String::new(); s122.push_str("That is "); rt::push_str(&mut s122, &v_got); s122.push_str(" out of "); rt::push_str(&mut s122, &v_total); s122.push_str(", "); rt::push_str(&mut s122, &v_part); s122.push_str(" the marks."); V::from(s122) });
}
static SIG__score_sentence: rt::Sig = rt::Sig { name: "_score_sentence", params: &["score"], positional: 1, vararg: false, kwarg: false };

/// "Is a grade 4 bad?": what the number is worth, and what it opens up.
pub fn _grade_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_score = V::Undef;
    let mut v_grade = V::Undef;
    v_clean = rt::lower(&{ let o123 = rt::get(&v_understood, rt::k(K + 12 /* clean */))?; if rt::truthy(&o123) { o123 } else { rt::k(K + 0 /*  */).clone() } })?;
    if rt::truthy(&rt::method(&rt::g(n::G_TOP_GRADES), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    v_score = self::_score_out_of(&[v_clean.clone()])?;
    if !rt::is_none(&v_score) {
        return Ok(rt::add(&self::_score_sentence(&[v_score.clone()])?, rt::k(K + 51))?);
    }
    v_grade = self::_grade_in(&[v_clean.clone()])?;
    if rt::is_none(&v_grade) {
        if !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 52).clone(), v_clean.clone()], &[])?) {
            return Ok(V::None);
        }
        return Ok(rt::k(K + 53).clone());
    }
    if rt::ge(&v_grade, rt::k(K + 46 /* 4 */))? {
        return Ok({ let mut s124 = String::new(); rt::push_str(&mut s124, &self::_grade_sentence(&[v_grade.clone()])?); s124.push_str(" English and maths are the two that colleges and employers look at first, whatever else you take."); V::from(s124) });
    }
    return Ok(self::_grade_sentence(&[v_grade.clone()])?);
}
static SIG__grade_answer: rt::Sig = rt::Sig { name: "_grade_answer", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A mock grade is a map of what to fix, not a verdict on the real exam.
pub fn _mock_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_grade = V::Undef;
    let mut v_score = V::Undef;
    let mut v_answer = V::Undef;
    v_clean = rt::lower(&{ let o125 = rt::get(&v_understood, rt::k(K + 12 /* clean */))?; if rt::truthy(&o125) { o125 } else { rt::k(K + 0 /*  */).clone() } })?;
    v_grade = self::_grade_in(&[v_clean.clone()])?;
    v_score = self::_score_out_of(&[v_clean.clone()])?;
    v_answer = rt::add(&if rt::is_none(&v_score) { rt::k(K + 0 /*  */).clone() } else { rt::add(&self::_score_sentence(&[v_score.clone()])?, rt::k(K + 11 /*   */))? }, rt::k(K + 54))?;
    if !rt::is_none(&v_grade) {
        v_answer = { let mut s126 = String::new(); rt::push_str(&mut s126, &self::_grade_sentence(&[v_grade.clone()])?); s126.push_str(" "); rt::push_str(&mut s126, &v_answer); V::from(s126) };
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 55 /* \\buni\\b|\\buniversit(y|ies)\\b|\\bcollege\\b|sixth form */).clone(), v_clean.clone()], &[])?) {
        let z127 = rt::k(K + 56).clone();
        rt::iadd(&mut v_answer, &z127)?;
    }
    return Ok(v_answer.clone());
}
static SIG__mock_answer: rt::Sig = rt::Sig { name: "_mock_answer", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// False when nothing in the line is about school, so the bare hate is somebody else's.
pub fn _a_school_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_read = V::Undef;
    let mut v_said = V::Undef;
    v_read = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_said = rt::method(rt::k(K + 11 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o130 = rt::get(&v_read, rt::k(K + 12 /* clean */))?; if rt::truthy(&o130) { o130 } else { { let o129 = rt::get(&v_read, rt::k(K + 2 /* text */))?; if rt::truthy(&o129) { o129 } else { rt::k(K + 0 /*  */).clone() } } } }))?)?], &[])?;
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__SCHOOL_THINGS), "search", &[v_said.clone()], &[])?)));
}
static SIG__a_school_line: rt::Sig = rt::Sig { name: "_a_school_line", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The strict-teacher advice, with a first sentence that takes the feeling when there is one.
pub fn _strict_teacher(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_plan = V::Undef;
    v_text = rt::k(K + 0 /*  */).clone();
    if rt::isa(&v_understood, &[B::dict]) {
        v_text = { let o132 = rt::get(&v_understood, rt::k(K + 28 /* norm_text */))?; if rt::truthy(&o132) { o132 } else { { let o131 = rt::get(&v_understood, rt::k(K + 12 /* clean */))?; if rt::truthy(&o131) { o131 } else { rt::k(K + 0 /*  */).clone() } } } };
    }
    v_plan = rt::k(K + 57).clone();
    if !rt::truthy(&rt::method(&rt::g(n::G__FEELS_WRONGED), "search", &[rt::lower(&v_text)?], &[])?) {
        return Ok(v_plan.clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__IS_CHILD), "search", &[rt::lower(&v_text)?], &[])?) {
        return Ok(rt::k(K + 58).clone());
    }
    return Ok(rt::add(rt::k(K + 59), &v_plan)?);
}
static SIG__strict_teacher: rt::Sig = rt::Sig { name: "_strict_teacher", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line names a language, or says what it is about without naming one.
///
/// The hours figure is only honest about a language it can name, and the row is reached by the
/// verb "learn" as well as by the language words: "im learning to play the guitar" then "how
/// long will it take" is read as an ask about learning a guitar, and the row answered it with
/// the one figure it has - "Spanish, French or Italian", because the line had given it no
/// language to say. A line about a guitar, a cook or a book says none of these words, so the
/// row stands down and the answer about the guitar gets the turn.
///
/// A line that says "language", "fluent" or "hold a conversation" asks about a language
/// without naming one, and the generic figure is its answer.
pub fn _names_a_language(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_clean = V::Undef;
    let mut v_leaned = V::Undef;
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_clean = rt::lower(&{ let o134 = rt::get(&v_understood, rt::k(K + 12 /* clean */))?; if rt::truthy(&o134) { o134 } else { { let o133 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o133) { o133 } else { rt::k(K + 0 /*  */).clone() } } } })?;
    v_leaned = if rt::isa(&rt::get(&v_understood, rt::k(K + 60 /* leans_on */))?, &[B::dict]) { rt::get(&v_understood, rt::k(K + 60 /* leans_on */))? } else { V::dict(rt::Dict::default()) };
    v_said = rt::lower(&rt::method(rt::k(K + 11 /*   */), "join", &[V::list(vec![v_clean.clone(), rt::method(rt::k(K + 11 /*   */), "join", &[{ let o136 = rt::get(&v_understood, rt::k(K + 16 /* words */))?; if rt::truthy(&o136) { o136 } else { rt::k(K + 15).clone() } }], &[])?, rt::str(&{ let o137 = rt::get(&v_leaned, rt::k(K + 2 /* text */))?; if rt::truthy(&o137) { o137 } else { rt::k(K + 0 /*  */).clone() } }), rt::method(rt::k(K + 11 /*   */), "join", &[{ let o138 = rt::get(&v_leaned, rt::k(K + 16 /* words */))?; if rt::truthy(&o138) { o138 } else { rt::k(K + 15).clone() } }], &[])?])], &[])?)?;
    if rt::truthy(&self::_find(&[v_said.clone(), rt::g(n::G_LANGUAGE_HOURS)])?) {
        return Ok(V::Bool(true));
    }
    v_words = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 3 /* [a-z']+ */).clone(), v_said.clone()], &[])?], &[])?;
    return Ok(V::Bool(rt::meets(&v_words, &rt::const_set(rt::k(K + 61), true))?));
}
static SIG__names_a_language: rt::Sig = rt::Sig { name: "_names_a_language", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The language the person has already named in this chat, or "".
///
/// A follow-up says the language once and then leans on it: "im learning spanish", "to speak to
/// my wifes family", "how long until i can hold a conversation" is three lines about Spanish and
/// only the first one names it. The figure said back as "Spanish, French or Italian" tells
/// somebody who has already chosen a language nothing about their choice; the same figure for
/// Spanish answers what they asked.
pub fn _the_language_the_chat_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_named = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    'l141: for x139 in rt::iter(&rt::b(B::reversed, &[rt::slice(&{ let o140 = rt::get(&v_memory, rt::k(K + 62 /* turns */))?; if rt::truthy(&o140) { o140 } else { V::list(vec![]) } }, &V::Int(-6), &V::None, &V::None)?], &[])?)? {
        v_turn = x139;
        v_said = if rt::isa(&v_turn, &[B::dict]) { rt::lower(&rt::str(&{ let o142 = rt::get(&v_turn, rt::k(K + 63 /* user */))?; if rt::truthy(&o142) { o142 } else { rt::k(K + 0 /*  */).clone() } }))? } else { rt::k(K + 0 /*  */).clone() };
        v_named = if rt::truthy(&v_said) { self::_find(&[v_said.clone(), rt::g(n::G_LANGUAGE_HOURS)])? } else { rt::k(K + 0 /*  */).clone() };
        if rt::truthy(&v_named) {
            return Ok(v_named.clone());
        }
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__the_language_the_chat_named: rt::Sig = rt::Sig { name: "_the_language_the_chat_named", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// How many hours a language takes, said in the language the person named.
pub fn _language_hours(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_named = V::Undef;
    let mut v_hours = V::Undef;
    let mut v_where = V::Undef;
    let mut v_years = V::Undef;
    v_clean = rt::lower(&{ let o143 = rt::get(&v_understood, rt::k(K + 12 /* clean */))?; if rt::truthy(&o143) { o143 } else { rt::k(K + 0 /*  */).clone() } })?;
    v_named = { let o144 = self::_find(&[v_clean.clone(), rt::g(n::G_LANGUAGE_HOURS)])?; if rt::truthy(&o144) { o144 } else { self::_the_language_the_chat_named(&[v_memory.clone()])? } };
    v_hours = rt::method(&rt::g(n::G_LANGUAGE_HOURS), "get", &[{ let o145 = v_named.clone(); if rt::truthy(&o145) { o145 } else { rt::k(K + 0 /*  */).clone() } }, V::Int(600)], &[])?;
    v_where = if rt::truthy(&v_named) { rt::method(&v_named, "capitalize", &[], &[])? } else { rt::k(K + 64 /* Spanish, French or Italian */).clone() };
    v_years = rt::b(B::max, &[V::Int(2), rt::b(B::round, &[rt::div(&v_hours, &V::Int(365))?], &[])?], &[])?;
    return Ok({ let mut s146 = String::new(); s146.push_str("About "); rt::push_str(&mut s146, &v_hours); s146.push_str(" hours of real study to hold a proper conversation in "); rt::push_str(&mut s146, &v_where); s146.push_str(" - around "); rt::push_str(&mut s146, &v_years); s146.push_str(" years at an hour a day, or three times that at twenty minutes a day, which is why a little every day beats a long weekend. A holiday and small talk come far sooner: about 100 hours, which a twice-weekly evening class reaches in a year."); V::from(s146) });
}
static SIG__language_hours: rt::Sig = rt::Sig { name: "_language_hours", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True only when the line is about a page: a thing to do, or a life, is not a page.
///
/// Every key in the row carries the bare "cant remember", so the row reached lines that name no
/// page at all. "i cant remember the last time i went out" was told to close the book and say its
/// three points out loud, and so were "...i laughed", "...i slept well", "i cant remember what i
/// went upstairs for" and "i cant remember being this happy" - each one a line about a person's
/// week, answered with revision technique. What is forgotten is named by the line, so the page
/// has to be in it: "i cant remember what i read" keeps this answer, and a question asking how to
/// remember keeps it too, because the key is the whole of that question.
pub fn _the_page_is_what_was_forgotten(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_reading = V::Undef;
    let mut v_text = V::Undef;
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_text = rt::method(rt::k(K + 11 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o149 = rt::get(&v_reading, rt::k(K + 12 /* clean */))?; if rt::truthy(&o149) { o149 } else { { let o148 = rt::get(&v_reading, rt::k(K + 2 /* text */))?; if rt::truthy(&o148) { o148 } else { rt::k(K + 0 /*  */).clone() } } } }))?)?], &[])?;
    if { let mut r150 = false;
    'g150: for x151 in rt::iter(&rt::g(n::G__THE_PAGE))? {
    let v_word = x151;
    if rt::contains(&rt::split(&v_text)?, &v_word)? { r150 = true; break 'g150; }
    }
r150 } {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__HOW_TO_REMEMBER), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__LAST_TIME), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__FORGET_TO_DO), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(false));
}
static SIG__the_page_is_what_was_forgotten: rt::Sig = rt::Sig { name: "_the_page_is_what_was_forgotten", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The classes the line names, in the order they are written.
pub fn _classes_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_name = V::Undef;
    let mut v_patterns = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_match = V::Undef;
    v_found = V::list(vec![]);
    'l153: for x152 in rt::iter(&rt::g(n::G_CLASS_NAMES))? {
        let w154 = x152;
        let u154 = rt::unpack(&w154, 2)?;
        v_name = u154[0].clone();
        v_patterns = u154[1].clone();
        'l156: for x155 in rt::iter(&v_patterns)? {
            v_pattern = x155;
            v_match = rt::b(B::re_search, &[v_pattern.clone(), v_clean.clone()], &[])?;
            if (rt::truthy(&v_match) && !rt::contains(&v_found, &v_name)?) {
                let _ = rt::method(&v_found, "append", &[V::tuple(vec![rt::method(&v_match, "start", &[], &[])?, v_name.clone()])], &[])?;
            }
        }
    }
    if (!rt::truthy(&v_found) && !{ let mut r157 = false;
    'g157: for x158 in rt::iter(&rt::g(n::G_NOT_THE_CLASS))? {
    let v_phrase = x158;
    if rt::contains(&v_clean, &v_phrase)? { r157 = true; break 'g157; }
    }
r157 }) {
        'l160: for x159 in rt::iter(&rt::g(n::G_CLASS_ALONE))? {
            let w161 = x159;
            let u161 = rt::unpack(&w161, 2)?;
            v_name = u161[0].clone();
            v_pattern = u161[1].clone();
            v_match = rt::method(&v_pattern, "search", &[v_clean.clone()], &[])?;
            if (rt::truthy(&v_match) && !rt::contains(&v_found, &v_name)?) {
                let _ = rt::method(&v_found, "append", &[V::tuple(vec![rt::method(&v_match, "start", &[], &[])?, v_name.clone()])], &[])?;
            }
        }
    }
    return Ok(V::list({ let mut l162: Vec<V> = Vec::new();
    for x163 in rt::iter(&rt::b(B::sorted, &[v_found.clone()], &[])?)? {
    let u164 = rt::unpack(&x163, 2)?;
    let v__ = u164[0].clone();
    let v_name = u164[1].clone();
    l162.push(v_name.clone());
    }
l162 }));
}
static SIG__classes_named: rt::Sig = rt::Sig { name: "_classes_named", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The bottom or top half of a band, when the line asks for it by name.
pub fn _half_of_class_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_word = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_name = V::Undef;
    let mut v_low = V::Undef;
    let mut v_high = V::Undef;
    let mut v_side = V::Undef;
    'l166: for x165 in rt::iter(&rt::g(n::G_HALF_OF_CLASS))? {
        let w167 = x165;
        let u167 = rt::unpack(&w167, 5)?;
        v_word = u167[0].clone();
        v_pattern = u167[1].clone();
        v_name = u167[2].clone();
        v_low = u167[3].clone();
        v_high = u167[4].clone();
        if rt::truthy(&rt::b(B::re_search, &[v_pattern.clone(), v_clean.clone()], &[])?) {
            v_side = if rt::eq_str(&v_word, "low") { rt::k(K + 66 /* bottom */).clone() } else { rt::k(K + 67 /* top */).clone() };
            return Ok({ let mut s168 = String::new(); s168.push_str("A "); rt::push_str(&mut s168, &v_word); s168.push_str(" "); rt::push_str(&mut s168, &v_name); s168.push_str(" is the "); rt::push_str(&mut s168, &v_side); s168.push_str(" of that band: a weighted average of "); rt::push_str(&mut s168, &v_low); s168.push_str(" to "); rt::push_str(&mut s168, &v_high); s168.push_str("%, and it counts as a "); rt::push_str(&mut s168, &v_name); s168.push_str(" on a certificate."); V::from(s168) });
        }
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__half_of_class_said: rt::Sig = rt::Sig { name: "_half_of_class_said", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// What the class the line names is, or what a degree passes at when it names none.
///
/// "How do i get a 2:1" is not this: it asks for a method, and the method is the study rows'
/// answer, so a how-question keeps the pass-mark paragraph it had rather than being told what
/// the class is worth.
pub fn _university_pass_mark(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_understanding = V::Undef;
    let mut v_clean = V::Undef;
    let mut v_asks = V::Undef;
    let mut v_classes = V::Undef;
    let mut v_defines = V::Undef;
    let mut v_half = V::Undef;
    let mut v_said = V::Undef;
    let mut v_first = V::Undef;
    let mut v_second = V::Undef;
    let mut v_gap = V::Undef;
    let mut v_bands = V::Undef;
    v_understanding = { let o170 = v_understood.clone(); if rt::truthy(&o170) { o170 } else { V::dict(rt::Dict::default()) } };
    v_clean = rt::lower(&rt::str(&{ let o171 = rt::get(&v_understanding, rt::k(K + 12 /* clean */))?; if rt::truthy(&o171) { o171 } else { rt::k(K + 0 /*  */).clone() } }))?;
    v_asks = rt::b(B::tuple, &[{ let o172 = rt::get(&v_understanding, rt::k(K + 68 /* asks */))?; if rt::truthy(&o172) { o172 } else { rt::k(K + 15).clone() } }], &[])?;
    v_classes = self::_classes_named(&[v_clean.clone()])?;
    if !rt::truthy(&v_classes) {
        return Ok(rt::g(n::G_PASS_MARK));
    }
    if (rt::contains(&v_asks, rt::k(K + 69 /* how */))? || rt::contains(&v_asks, rt::k(K + 70 /* steps */))?) {
        return Ok(rt::g(n::G_PASS_MARK));
    }
    v_defines = V::Bool((rt::contains(&v_asks, rt::k(K + 72 /* definition */))? || rt::contains(&v_asks, rt::k(K + 73 /* compare */))? || { let mut r175 = false;
    'g175: for x176 in rt::iter(rt::k(K + 74))? {
    let v_word = x176;
    if rt::contains(&v_clean, &v_word)? { r175 = true; break 'g175; }
    }
r175 } || { let mut r177 = false;
    'g177: for x178 in rt::iter(rt::k(K + 71))? {
    let v_word = x178;
    if rt::contains(&v_clean, &v_word)? { r177 = true; break 'g177; }
    }
r177 }));
    if !rt::truthy(&v_defines) {
        return Ok(rt::g(n::G_PASS_MARK));
    }
    v_half = self::_half_of_class_said(&[v_clean.clone()])?;
    if rt::truthy(&v_half) {
        return Ok(rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 75 /* In UK universities,  */), &rt::lower(&rt::index(&v_half, &V::Int(0))?)?)?, &rt::slice(&v_half, &V::Int(1), &V::None, &V::None)?)?, rt::k(K + 11 /*   */))?, rt::k(K + 76 /* In full,  */))?, &rt::index(&rt::g(n::G_CLASS_SAYS), &rt::index(&v_classes, &V::Int(0))?)?)?);
    }
    v_said = rt::add(rt::k(K + 75 /* In UK universities,  */), &rt::index(&rt::g(n::G_CLASS_SAYS), &rt::index(&v_classes, &V::Int(0))?)?)?;
    if rt::gt(&V::int(rt::len(&v_classes)?), &V::Int(1))? {
        let z179 = rt::add(&rt::add(rt::k(K + 11 /*   */), &rt::method(&rt::index(&rt::index(&rt::g(n::G_CLASS_SAYS), &rt::index(&v_classes, &V::Int(1))?)?, &V::Int(0))?, "upper", &[], &[])?)?, &rt::slice(&rt::index(&rt::g(n::G_CLASS_SAYS), &rt::index(&v_classes, &V::Int(1))?)?, &V::Int(1), &V::None, &V::None)?)?;
        rt::iadd(&mut v_said, &z179)?;
        let p180_0 = rt::index(&v_classes, &V::Int(0))?;
        let p180_1 = rt::index(&v_classes, &V::Int(1))?;
        v_first = p180_0;
        v_second = p180_1;
        if (rt::contains(&rt::g(n::G_CLASS_BAND), &v_first)? && rt::contains(&rt::g(n::G_CLASS_BAND), &v_second)?) {
            v_gap = rt::b(B::abs, &[rt::sub(&rt::index(&rt::g(n::G_CLASS_BAND), &v_first)?, &rt::index(&rt::g(n::G_CLASS_BAND), &v_second)?)?], &[])?;
            v_bands = if rt::eq(&v_gap, &V::Int(10)) { rt::k(K + 77 /* one band */).clone() } else { { let mut s181 = String::new(); rt::push_str(&mut s181, &rt::floor_div(&v_gap, &V::Int(10))?); s181.push_str(" bands"); V::from(s181) } };
            let z182 = { let mut s183 = String::new(); s183.push_str(" So the line between them is "); rt::push_str(&mut s183, &v_gap); s183.push_str(" points of average, "); rt::push_str(&mut s183, &v_bands); s183.push_str(", and the higher one is the class a course or a job asks for by name."); V::from(s183) };
            rt::iadd(&mut v_said, &z182)?;
        }
    }
    return Ok(v_said.clone());
}
static SIG__university_pass_mark: rt::Sig = rt::Sig { name: "_university_pass_mark", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The recall method, for a line that is about remembering and not about another subject.
pub fn _memorise(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    v_line = rt::add(&rt::add(rt::k(K + 11 /*   */), &rt::lower(&rt::join(rt::k(K + 11 /*   */), { let mut l184: Vec<V> = Vec::new();
    for x185 in rt::iter(&{ let o189 = rt::get(&{ let o191 = v_understood.clone(); if rt::truthy(&o191) { o191 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* norm */))?; if rt::truthy(&o189) { o189 } else { { let o186 = rt::get(&{ let o188 = v_understood.clone(); if rt::truthy(&o188) { o188 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 78 /* plain */))?; if rt::truthy(&o186) { o186 } else { rt::k(K + 0 /*  */).clone() } } } })? {
    let v_w = x185;
    l184.push(rt::str(&v_w));
    }
l184 })?)?)?, rt::k(K + 11 /*   */))?;
    if !{ let mut r192 = false;
    'g192: for x193 in rt::iter(&rt::g(n::G__REMEMBERS))? {
    let v_word = x193;
    if rt::contains(&v_line, &v_word)? { r192 = true; break 'g192; }
    }
r192 } {
        return Ok(V::None);
    }
    return Ok(rt::g(n::G__MEMORISE));
}
static SIG__memorise: rt::Sig = rt::Sig { name: "_memorise", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The age question about a course, which may name the course only in the turn before.
pub fn _study_later(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_career = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_seen = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_match = V::Undef;
    let mut v_age = V::Undef;
    let mut v_opener = V::Undef;
    v_clean = rt::b(B::re_sub, &[rt::k(K + 79 /* [^a-z0-9' ]+ */).clone(), rt::k(K + 11 /*   */).clone(), rt::add(&rt::add(rt::k(K + 11 /*   */), &rt::lower(&rt::str(&{ let o195 = rt::get(&v_understood, rt::k(K + 12 /* clean */))?; if rt::truthy(&o195) { o195 } else { { let o194 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o194) { o194 } else { rt::k(K + 0 /*  */).clone() } } } }))?)?, rt::k(K + 11 /*   */))?], &[])?;
    if rt::truthy(&rt::method(&rt::g(n::G__NOT_AGE_STUDY), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    v_career = V::Bool(rt::truthy(&rt::method(&rt::g(n::G__CAREER_CHANGE), "search", &[v_clean.clone()], &[])?));
    if !(rt::truthy(&rt::method(&rt::g(n::G__AGE_ASK), "search", &[v_clean.clone()], &[])?) || rt::truthy(&v_career)) {
        return Ok(V::None);
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G__LATER_STUDY), "search", &[v_clean.clone()], &[])?) || rt::truthy(&v_career)) {
        v_turns = rt::get(&v_memory, rt::k(K + 62 /* turns */))?;
        v_seen = V::Bool(false);
        if rt::isa(&v_turns, &[B::list]) {
            'l197: for x196 in rt::iter(&rt::slice(&v_turns, &V::Int(-2), &V::None, &V::None)?)? {
                v_turn = x196;
                if (rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::method(&rt::g(n::G__LATER_STUDY), "search", &[rt::lower(&rt::str(&{ let o198 = rt::get(&v_turn, rt::k(K + 63 /* user */))?; if rt::truthy(&o198) { o198 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?)) {
                    v_seen = V::Bool(true);
                }
            }
        }
        if !rt::truthy(&v_seen) {
            return Ok(V::None);
        }
    }
    v_match = rt::method(&rt::g(n::G__AGE_NUMBER), "search", &[v_clean.clone()], &[])?;
    v_age = if rt::truthy(&v_match) { rt::b(B::int, &[rt::method(&v_match, "group", &[V::Int(1)], &[])?], &[])? } else { V::Int(0) };
    if { let c199_0 = V::Int(18); let c199_1 = v_age.clone(); rt::le(&c199_0, &c199_1)? && { let c199_2 = V::Int(90); rt::le(&c199_1, &c199_2)? } } {
        if rt::gt(&v_age, &V::Int(60))? {
            return Ok({ let mut s200 = String::new(); s200.push_str("At "); rt::push_str(&mut s200, &v_age); s200.push_str(" you would be older than most of the class, and that is normal on these courses: what decides it is not the age but the routine - one fixed evening in class and one more for reading, kept for the length of the course - and a subject you will still open on a bad week. Ask the college what share of last year's class finished, and whether any of it can be done in the daytime or online, because that is what makes it stick."); V::from(s200) });
        }
        v_opener = { let mut s201 = String::new(); s201.push_str("At "); rt::push_str(&mut s201, &v_age); s201.push_str(" you would not be late: "); V::from(s201) };
    } else {
        v_opener = rt::k(K + 80 /* You would not be late:  */).clone();
    }
    return Ok(rt::add(&v_opener, rt::k(K + 81))?);
}
static SIG__study_later: rt::Sig = rt::Sig { name: "_study_later", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _course_hours(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_before = V::Undef;
    v_clean = rt::lower(&rt::str(&{ let o203 = rt::get(&v_understood, rt::k(K + 12 /* clean */))?; if rt::truthy(&o203) { o203 } else { { let o202 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o202) { o202 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    if rt::truthy(&rt::method(&rt::g(n::G__LATER_STUDY), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    v_turns = rt::get(&v_memory, rt::k(K + 62 /* turns */))?;
    if rt::isa(&v_turns, &[B::list]) {
        'l205: for x204 in rt::iter(&rt::slice(&v_turns, &V::Int(-2), &V::None, &V::None)?)? {
            v_turn = x204;
            if !rt::isa(&v_turn, &[B::dict]) {
                continue 'l205;
            }
            v_before = rt::lower(&rt::str(&{ let o206 = rt::get(&v_turn, rt::k(K + 63 /* user */))?; if rt::truthy(&o206) { o206 } else { rt::k(K + 0 /*  */).clone() } }))?;
            if (rt::truthy(&rt::method(&rt::g(n::G__LATER_STUDY), "search", &[v_before.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__CAREER_CHANGE), "search", &[v_before.clone()], &[])?)) {
                return Ok(rt::g(n::G_COURSE_HOURS));
            }
        }
    }
    return Ok(V::None);
}
static SIG__course_hours: rt::Sig = rt::Sig { name: "_course_hours", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The job the line names sets the first sentence; the advice after it is the same for all.
///
/// A line that asks how long is answered with the years instead, from `JOB_LENGTHS`: "how long
/// does it take to become a doctor" was five years of medical school answered with grades.
pub fn _job_grades(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_length = V::Undef;
    let mut v_text = V::Undef;
    let mut v_first = V::Undef;
    let mut v_words = V::Undef;
    let mut v_sentence = V::Undef;
    v_length = self::_the_length_answer(&[{ let o207 = rt::get(&{ let o209 = v_understood.clone(); if rt::truthy(&o209) { o209 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 12 /* clean */))?; if rt::truthy(&o207) { o207 } else { rt::k(K + 0 /*  */).clone() } }, v_memory.clone()])?;
    if rt::truthy(&v_length) {
        return Ok(v_length.clone());
    }
    v_text = rt::add(&rt::add(rt::k(K + 11 /*   */), &rt::method(rt::k(K + 11 /*   */), "join", &[{ let o210 = rt::get(&v_understood, rt::k(K + 16 /* words */))?; if rt::truthy(&o210) { o210 } else { V::list(vec![]) } }], &[])?)?, rt::k(K + 11 /*   */))?;
    v_first = rt::k(K + 0 /*  */).clone();
    'l212: for x211 in rt::iter(&rt::g(n::G__GRADES_ROUTE))? {
        let w213 = x211;
        let u213 = rt::unpack(&w213, 2)?;
        v_words = u213[0].clone();
        v_sentence = u213[1].clone();
        if { let mut r214 = false;
        'g214: for x215 in rt::iter(&v_words)? {
        let v_word = x215;
        if rt::contains(&v_text, &rt::rem(rt::k(K + 82 /*  %s  */), &v_word)?)? { r214 = true; break 'g214; }
        }
r214 } {
            v_first = v_sentence.clone();
            break 'l212;
        }
    }
    if !rt::truthy(&v_first) {
        v_first = rt::k(K + 83).clone();
    }
    return Ok(rt::add(&v_first, rt::k(K + 84))?);
}
static SIG__job_grades: rt::Sig = rt::Sig { name: "_job_grades", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The date of the summer exams, and of the mocks, which the school sets itself.
pub fn _exam_when(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    v_clean = rt::lower(&{ let o216 = rt::get(&{ let o218 = v_understood.clone(); if rt::truthy(&o218) { o218 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 12 /* clean */))?; if rt::truthy(&o216) { o216 } else { rt::k(K + 0 /*  */).clone() } })?;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 85 /* (?<![a-z])mocks?(?![a-z]) */).clone(), v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 86).clone());
    }
    return Ok(rt::g(n::G_EXAM_WHEN));
}
static SIG__exam_when: rt::Sig = rt::Sig { name: "_exam_when", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The JOB_LENGTHS row a text names, or None.
pub fn _the_job_row(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_names = V::Undef;
    let mut v_length = V::Undef;
    let mut v_returning = V::Undef;
    let mut v_name = V::Undef;
    v_words = rt::add(&rt::add(rt::k(K + 11 /*   */), &rt::lower(&rt::str(&{ let o219 = v_text.clone(); if rt::truthy(&o219) { o219 } else { rt::k(K + 0 /*  */).clone() } }))?)?, rt::k(K + 11 /*   */))?;
    'l221: for x220 in rt::iter(&rt::g(n::G_JOB_LENGTHS))? {
        let w222 = x220;
        let u222 = rt::unpack(&w222, 3)?;
        v_names = u222[0].clone();
        v_length = u222[1].clone();
        v_returning = u222[2].clone();
        'l224: for x223 in rt::iter(&v_names)? {
            v_name = x223;
            if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 17 /* (?<![a-z]) */), &rt::b(B::re_escape, &[v_name.clone()], &[])?)?, rt::k(K + 18 /* (?![a-z]) */))?, v_words.clone()], &[])?) {
                return Ok(V::tuple(vec![v_names.clone(), v_length.clone(), v_returning.clone()]));
            }
        }
    }
    return Ok(V::None);
}
static SIG__the_job_row: rt::Sig = rt::Sig { name: "_the_job_row", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The years a job takes, when the line asks how long and names one, or None.
///
/// The job is remembered in `memory["career"]` so a follow-up two turns later, which names no
/// job of its own, is still answered as the first line was: "i was a nurse years ago", "do i
/// need to retrain", "how long would it take" is one question about nursing.
pub fn _the_length_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_row = V::Undef;
    let mut v__ = V::Undef;
    let mut v_length = V::Undef;
    let mut v_returning = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o225 = v_clean.clone(); if rt::truthy(&o225) { o225 } else { rt::k(K + 0 /*  */).clone() } }))?;
    v_row = self::_the_job_row(&[v_said.clone()])?;
    if (!rt::is_none(&v_row) && rt::isa(&v_memory, &[B::dict])) {
        let w226 = rt::index(&rt::index(&v_row, &V::Int(0))?, &V::Int(0))?;
        rt::set_index(&v_memory, rt::k(K + 87 /* career */), w226)?;
    } else {
        if (rt::is_none(&v_row) && rt::isa(&v_memory, &[B::dict]) && rt::isa(&rt::get(&v_memory, rt::k(K + 87 /* career */))?, &[B::str])) {
            v_row = self::_the_job_row(&[rt::index(&v_memory, rt::k(K + 87 /* career */))?])?;
        }
    }
    if (rt::is_none(&v_row) || !rt::truthy(&rt::method(&rt::g(n::G__ASKS_THE_LENGTH), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    let w227 = v_row.clone();
    let u227 = rt::unpack(&w227, 3)?;
    v__ = u227[0].clone();
    v_length = u227[1].clone();
    v_returning = u227[2].clone();
    if (rt::truthy(&v_returning) && rt::truthy(&rt::method(&rt::g(n::G__DONE_IT_BEFORE), "search", &[v_said.clone()], &[])?)) {
        return Ok(v_returning.clone());
    }
    return Ok(v_length.clone());
}
static SIG__the_length_answer: rt::Sig = rt::Sig { name: "_the_length_answer", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// The subjects a named job asks for, from the one table, or the general advice.
///
/// A line that asks how long gets the years first, because the length and the requirements are
/// two different questions and this row was answering both with the requirements.
pub fn _career_subjects(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_length = V::Undef;
    let mut v_row = V::Undef;
    let mut v_names = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_name = V::Undef;
    v_clean = rt::lower(&{ let o228 = rt::get(&{ let o230 = v_understood.clone(); if rt::truthy(&o230) { o230 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 12 /* clean */))?; if rt::truthy(&o228) { o228 } else { rt::k(K + 0 /*  */).clone() } })?;
    v_length = self::_the_length_answer(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_length) {
        return Ok(v_length.clone());
    }
    v_row = self::_the_job_row(&[v_clean.clone()])?;
    if (!rt::is_none(&v_row) && rt::isa(&v_memory, &[B::dict])) {
        let w231 = rt::index(&rt::index(&v_row, &V::Int(0))?, &V::Int(0))?;
        rt::set_index(&v_memory, rt::k(K + 87 /* career */), w231)?;
    }
    'l233: for x232 in rt::iter(&rt::g(n::G_CAREER_SUBJECTS))? {
        let w234 = x232;
        let u234 = rt::unpack(&w234, 2)?;
        v_names = u234[0].clone();
        v_reply = u234[1].clone();
        'l236: for x235 in rt::iter(&v_names)? {
            v_name = x235;
            if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 17 /* (?<![a-z]) */), &rt::b(B::re_escape, &[v_name.clone()], &[])?)?, rt::k(K + 18 /* (?![a-z]) */))?, v_clean.clone()], &[])?) {
                return Ok(v_reply.clone());
            }
        }
    }
    return Ok(rt::g(n::G_THE_GENERAL_CAREER));
}
static SIG__career_subjects: rt::Sig = rt::Sig { name: "_career_subjects", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The age the line gives, or None. Three is three in "my son is 3" and "my 3 year old".
pub fn _the_age_of_a_child(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_found = V::Undef;
    let mut v_age = V::Undef;
    v_said = rt::method(rt::k(K + 11 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o237 = rt::get(&{ let o239 = v_reading.clone(); if rt::truthy(&o239) { o239 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 12 /* clean */))?; if rt::truthy(&o237) { o237 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    'l241: for x240 in rt::iter(&rt::g(n::G__AGE_SAID))? {
        v_pattern = x240;
        v_found = rt::method(&v_pattern, "search", &[v_said.clone()], &[])?;
        if rt::truthy(&v_found) {
            let r242: Result<(), rt::Exc> = 't242: {
                v_age = rt::tr!('t242, rt::b(B::int, &[rt::tr!('t242, rt::method(&v_found, "group", &[V::Int(1)], &[]))], &[]));
                Ok(())
            };
            if let Err(e242) = r242 {
                if e242.is(&[rt::Kind::TypeError, rt::Kind::ValueError]) {
                    continue 'l241;
                } else
                {
                return Err(e242);
                }
            }
            if { let c243_0 = V::Int(0); let c243_1 = v_age.clone(); rt::lt(&c243_0, &c243_1)? && { let c243_2 = V::Int(18); rt::le(&c243_1, &c243_2)? } } {
                return Ok(v_age.clone());
            }
        }
    }
    return Ok(V::None);
}
static SIG__the_age_of_a_child: rt::Sig = rt::Sig { name: "_the_age_of_a_child", params: &["reading"], positional: 1, vararg: false, kwarg: false };

/// The handwriting answer at the age the line names (see `_AGE_SAID`).
pub fn the_writing_card(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_age = V::Undef;
    v_age = self::_the_age_of_a_child(&[v_reading.clone()])?;
    if (!rt::is_none(&v_age) && rt::le(&v_age, &V::Int(4))?) {
        return Ok(rt::add(&rt::add(rt::k(K + 88), &rt::g(n::G__WRITING_HAND))?, rt::k(K + 89))?);
    }
    if (!rt::is_none(&v_age) && rt::ge(&v_age, &V::Int(7))?) {
        return Ok(rt::k(K + 90).clone());
    }
    if !rt::is_none(&v_age) {
        return Ok(rt::add(&rt::add(rt::k(K + 91), &rt::g(n::G__WRITING_HAND))?, rt::k(K + 92))?);
    }
    return Ok(rt::add(&rt::add(rt::k(K + 93), &rt::method(&rt::g(n::G__WRITING_HAND), "replace", &[rt::k(K + 94 /* Give the hand */).clone(), rt::k(K + 94 /* Give the hand */).clone()], &[])?)?, rt::k(K + 95))?);
}
static SIG_the_writing_card: rt::Sig = rt::Sig { name: "the_writing_card", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// True when the line itself asks something.
///
/// "changing subject" on its own is somebody moving the conversation on, and the answers module
/// reads that line with the turn before it put back in, which is how it reached this row: the
/// line has the two words and the earlier turn has the "what". The row keys "changing subject"
/// because that is how the question is typed ("changing subject at-a-level, is it too late"),
/// so the difference between the two has to be read from the shape of the line, not from its
/// neighbours - and not by fencing the phrase, because that fence also stood the row down for
/// the question that starts with it.
pub fn _asks_to_move(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_changed = V::Undef;
    let mut v_lead = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 11 /*   */), &rt::method(rt::k(K + 11 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o247 = rt::get(&{ let o249 = v_understood.clone(); if rt::truthy(&o249) { o249 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 78 /* plain */))?; if rt::truthy(&o247) { o247 } else { { let o244 = rt::get(&{ let o246 = v_understood.clone(); if rt::truthy(&o246) { o246 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o244) { o244 } else { rt::k(K + 0 /*  */).clone() } } } }))?)?], &[])?)?, rt::k(K + 11 /*   */))?;
    v_bare = rt::method(&v_said, "strip", &[rt::k(K + 96 /*  .,!?;:-… */).clone()], &[])?;
    v_changed = V::Bool(true);
    'l250: loop {
        if !rt::truthy(&v_changed) { break 'l250; }
        v_changed = V::Bool(false);
        'l252: for x251 in rt::iter(&rt::g(n::G__LEAD_IN))? {
            v_lead = x251;
            if (rt::eq(&v_bare, &v_lead) || rt::truthy(&rt::method(&v_bare, "startswith", &[rt::add(&v_lead, rt::k(K + 11 /*   */))?], &[])?)) {
                v_bare = rt::method(&rt::slice(&v_bare, &V::int(rt::len(&v_lead)?), &V::None, &V::None)?, "strip", &[rt::k(K + 97 /*  , */).clone()], &[])?;
                v_changed = V::Bool(true);
            }
        }
    }
    if rt::contains(&rt::g(n::G__THE_ANNOUNCEMENT), &v_bare)? {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r253 = false;
    'g253: for x254 in rt::iter(&rt::g(n::G__ASKED_TO_MOVE))? {
    let v_word = x254;
    if (rt::contains(&v_said, &rt::add(&rt::add(rt::k(K + 11 /*   */), &v_word)?, rt::k(K + 11 /*   */))?)? || rt::truthy(&rt::method(&v_said, "startswith", &[rt::add(&rt::add(rt::k(K + 11 /*   */), &v_word)?, rt::k(K + 11 /*   */))?], &[])?) || rt::truthy(&rt::method(&rt::method(&v_said, "rstrip", &[], &[])?, "endswith", &[rt::add(rt::k(K + 11 /*   */), &v_word)?], &[])?)) { r253 = true; break 'g253; }
    }
r253 }));
}
static SIG__asks_to_move: rt::Sig = rt::Sig { name: "_asks_to_move", params: &["understood"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_quantity, rt::import_from(crate::knowledge::ID, "quantity")?);
    rt::gset(n::G_A_WHAT_TO_WEAR, rt::import_from(crate::knowledge::lookup::ID, "A_WHAT_TO_WEAR")?);
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ENGLISH_WORDS, rt::import_from(crate::understanding::normalize::ID, "BASE")?);
    rt::gset(n::G_NERVES_BODY, rt::import_from(crate::knowledge::wording::ID, "NERVES_BODY")?);
    rt::gset(n::G_nerves_opening, rt::import_from(crate::knowledge::wording::ID, "nerves_opening")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 98).clone());
    rt::gset(n::G_FRACTIONS_DIVIDE, rt::k(K + 99).clone());
    rt::gset(n::G_FRACTIONS_MULTIPLY, rt::k(K + 100).clone());
    rt::gset(n::G_FRACTIONS_ADD, rt::k(K + 101).clone());
    rt::gset(n::G_FRACTIONS_SIMPLIFY, rt::k(K + 102).clone());
    rt::gset(n::G_FRACTIONS_FIRST, V::tuple(vec![V::tuple(vec![rt::k(K + 103).clone(), rt::g_checked(n::G_FRACTIONS_DIVIDE, "FRACTIONS_DIVIDE")?]), V::tuple(vec![rt::k(K + 104).clone(), rt::g_checked(n::G_FRACTIONS_MULTIPLY, "FRACTIONS_MULTIPLY")?]), V::tuple(vec![rt::k(K + 105).clone(), rt::g_checked(n::G_FRACTIONS_ADD, "FRACTIONS_ADD")?]), V::tuple(vec![rt::k(K + 106).clone(), rt::g_checked(n::G_FRACTIONS_SIMPLIFY, "FRACTIONS_SIMPLIFY")?])]));
    rt::gset(n::G__PAST_PAPERS, rt::k(K + 107).clone());
    rt::gset(n::G__PAST_PAPERS_WHEN, rt::k(K + 108).clone());
    rt::gset(n::G__PAST_PAPERS_ASK_WHEN, rt::b(B::frozenset, &[rt::k(K + 109).clone()], &[])?);
    rt::gset(n::G__past_papers_reply, rt::def(&SIG__past_papers_reply, vec![], self::_past_papers_reply));
    rt::gset(n::G__fractions_reply, rt::def(&SIG__fractions_reply, vec![], self::_fractions_reply));
    rt::gset(n::G_PHRASES, rt::k(K + 110).clone());
    rt::gset(n::G_WELSH_AND_IRISH, rt::k(K + 111).clone());
    'l256: for x255 in rt::iter(&rt::method(&rt::g_checked(n::G_WELSH_AND_IRISH, "WELSH_AND_IRISH")?, "items", &[], &[])?)? {
        let w257 = x255;
        let u257 = rt::unpack(&w257, 2)?;
        rt::gset(n::G__concept, u257[0].clone());
        rt::gset(n::G__by_language, u257[1].clone());
        let _ = rt::method(&rt::method(&rt::g_checked(n::G_PHRASES, "PHRASES")?, "setdefault", &[rt::g_checked(n::G__concept, "_concept")?, V::dict(rt::Dict::default())], &[])?, "update", &[rt::g_checked(n::G__by_language, "_by_language")?], &[])?;
    }
    rt::gset(n::G_LANGUAGES, rt::k(K + 112).clone());
    rt::gset(n::G_CONCEPTS, rt::k(K + 113).clone());
    rt::gset(n::G_CONCEPT_WORDS, rt::k(K + 114).clone());
    rt::gset(n::G_NATIVE, V::dict(rt::Dict::default()));
    'l261: for x260 in rt::iter(&rt::method(&rt::g_checked(n::G_PHRASES, "PHRASES")?, "items", &[], &[])?)? {
        let w262 = x260;
        let u262 = rt::unpack(&w262, 2)?;
        rt::gset(n::G__concept_name, u262[0].clone());
        rt::gset(n::G__said_in, u262[1].clone());
        'l264: for x263 in rt::iter(&rt::method(&rt::g_checked(n::G__said_in, "_said_in")?, "items", &[], &[])?)? {
            let w265 = x263;
            let u265 = rt::unpack(&w265, 2)?;
            rt::gset(n::G__language, u265[0].clone());
            let w266 = u265[1].clone();
            let u266 = rt::unpack(&w266, 2)?;
            rt::gset(n::G__phrase, u266[0].clone());
            rt::gset(n::G__say, u266[1].clone());
            'l268: for x267 in rt::iter(&V::tuple(vec![rt::g_checked(n::G__phrase, "_phrase")?, rt::method(&rt::g_checked(n::G__phrase, "_phrase")?, "strip", &[rt::k(K + 115 /* !?¿ */).clone()], &[])?]))? {
                rt::gset(n::G__word, x267);
                rt::gset(n::G__word, rt::lower(&rt::method(&rt::g_checked(n::G__word, "_word")?, "strip", &[rt::k(K + 116 /* !?¿., */).clone()], &[])?)?);
                if (rt::gt(&V::int(rt::len(&rt::g_checked(n::G__word, "_word")?)?), &V::Int(2))? && rt::truthy(&rt::method(&rt::g_checked(n::G__word, "_word")?, "isalpha", &[], &[])?) && !rt::contains(&rt::split(&rt::g_checked(n::G__concept_name, "_concept_name")?)?, &rt::g_checked(n::G__word, "_word")?)? && !rt::contains(&rt::g_checked(n::G_ENGLISH_WORDS, "ENGLISH_WORDS")?, &rt::g_checked(n::G__word, "_word")?)?) {
                    let _ = rt::method(&rt::g_checked(n::G_NATIVE, "NATIVE")?, "setdefault", &[rt::g_checked(n::G__word, "_word")?, V::tuple(vec![rt::g_checked(n::G__language, "_language")?, rt::g_checked(n::G__concept_name, "_concept_name")?])], &[])?;
                    rt::gset(n::G__plain, rt::join(rt::k(K + 0 /*  */), { let mut l269: Vec<V> = Vec::new();
                    for x270 in rt::iter(&rt::b(B::unicodedata_normalize, &[rt::k(K + 117 /* NFKD */).clone(), rt::g_checked(n::G__word, "_word")?], &[])?)? {
                    let v_c = x270;
                    if !!rt::truthy(&rt::b(B::unicodedata_combining, &[v_c.clone()], &[])?) { continue; }
                    l269.push(v_c.clone());
                    }
l269 })?);
                    if (!rt::eq(&rt::g_checked(n::G__plain, "_plain")?, &rt::g_checked(n::G__word, "_word")?) && !rt::contains(&rt::g_checked(n::G_ENGLISH_WORDS, "ENGLISH_WORDS")?, &rt::g_checked(n::G__plain, "_plain")?)?) {
                        let _ = rt::method(&rt::g_checked(n::G_NATIVE, "NATIVE")?, "setdefault", &[rt::g_checked(n::G__plain, "_plain")?, V::tuple(vec![rt::g_checked(n::G__language, "_language")?, rt::g_checked(n::G__concept_name, "_concept_name")?])], &[])?;
                    }
                }
            }
        }
    }
    rt::gset(n::G__concept_name, V::Undef);
    rt::gset(n::G__said_in, V::Undef);
    rt::gset(n::G__language, V::Undef);
    rt::gset(n::G__phrase, V::Undef);
    rt::gset(n::G__say, V::Undef);
    rt::gset(n::G__word, V::Undef);
    rt::gset(n::G__plain, V::Undef);
    rt::gset(n::G__A_MEANING_IS_ASKED, rt::pattern(rt::k(K + 118), &V::Int(2))?);
    rt::gset(n::G_LANGUAGE_NAMES, rt::k(K + 119).clone());
    rt::gset(n::G__ENGLISH_FURNITURE, rt::b(B::frozenset, &[rt::k(K + 120).clone()], &[])?);
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G__SOMETHING_WRITTEN, rt::k(K + 121).clone());
    rt::gset(n::G__A_CONCLUSION_SAID, rt::k(K + 122).clone());
    rt::gset(n::G__the_ending_is_written, rt::def(&SIG__the_ending_is_written, vec![], self::_the_ending_is_written));
    rt::gset(n::G__a_translation_is_asked, rt::def(&SIG__a_translation_is_asked, vec![], self::_a_translation_is_asked));
    rt::gset(n::G__what_does_it_mean, rt::def(&SIG__what_does_it_mean, vec![], self::_what_does_it_mean));
    rt::gset(n::G__MEANING_FRAME, rt::pattern(rt::k(K + 123), &V::Int(0))?);
    rt::gset(n::G__ASKED_OUTRIGHT, rt::pattern(rt::k(K + 124), &V::Int(0))?);
    rt::gset(n::G__ENGLISH_TOO, rt::b(B::frozenset, &[rt::k(K + 125).clone()], &[])?);
    rt::gset(n::G__a_word_is_being_asked_about, rt::def(&SIG__a_word_is_being_asked_about, vec![], self::_a_word_is_being_asked_about));
    rt::gset(n::G__find, rt::def(&SIG__find, vec![], self::_find));
    rt::gset(n::G__concept, rt::def(&SIG__concept, vec![], self::_concept));
    rt::gset(n::G__ABOUT_THE_PLATE, rt::pattern(rt::k(K + 126), &V::Int(2))?);
    rt::gset(n::G__SAY_OR_TRANSLATE, rt::pattern(rt::k(K + 127), &V::Int(2))?);
    rt::gset(n::G__PHRASE_ASK, rt::pattern(&rt::rem(rt::k(K + 128), &rt::method(rt::k(K + 129 /* | */), "join", &[rt::g_checked(n::G_LANGUAGE_NAMES, "LANGUAGE_NAMES")?], &[])?)?, &V::Int(2))?);
    rt::gset(n::G__CORRECTION_WORDS, rt::b(B::frozenset, &[rt::k(K + 130).clone()], &[])?);
    rt::gset(n::G__CORRECTION_FURNITURE, rt::bit_or(&rt::g_checked(n::G__ENGLISH_FURNITURE, "_ENGLISH_FURNITURE")?, &rt::g_checked(n::G__CORRECTION_WORDS, "_CORRECTION_WORDS")?)?);
    rt::gset(n::G__a_language_alone, rt::def(&SIG__a_language_alone, vec![], self::_a_language_alone));
    rt::gset(n::G__a_phrase_is_asked, rt::def(&SIG__a_phrase_is_asked, vec![], self::_a_phrase_is_asked));
    rt::gset(n::G__say_in_language, rt::def(&SIG__say_in_language, vec![], self::_say_in_language));
    rt::gset(n::G__A_DEGREE_OF_HEAT, rt::k(K + 131).clone());
    rt::gset(n::G__TEMPERATURE_DEGREES, rt::pattern(rt::k(K + 132), &V::Int(0))?);
    rt::gset(n::G__NUMBER_WORDS, rt::b(B::frozenset, &[rt::k(K + 133).clone()], &[])?);
    rt::gset(n::G__a_number_word, rt::def(&SIG__a_number_word, vec![], self::_a_number_word));
    rt::gset(n::G__the_degrees_are_heat, rt::def(&SIG__the_degrees_are_heat, vec![], self::_the_degrees_are_heat));
    rt::gset(n::G__FAILING, rt::b(B::frozenset, &[rt::k(K + 134).clone()], &[])?);
    rt::gset(n::G__EXAM_IN_THE_WORDS, rt::b(B::frozenset, &[rt::k(K + 135).clone()], &[])?);
    rt::gset(n::G__a_failure_of_something_else, rt::def(&SIG__a_failure_of_something_else, vec![], self::_a_failure_of_something_else));
    rt::gset(n::G_NOT_AN_EXAM, rt::k(K + 136).clone());
    rt::gset(n::G_NOT_A_PERSONS_NOTE, rt::k(K + 137).clone());
    rt::gset(n::G_LOSING_TRACK_OF_MONEY, rt::k(K + 138).clone());
    rt::gset(n::G_TEST_AS_A_VERB, rt::pattern(rt::k(K + 139), &V::Int(2))?);
    rt::gset(n::G_TIME_AFTER_TEST, rt::pattern(rt::k(K + 140), &V::Int(2))?);
    rt::gset(n::G_LEARNING_OBJECTS, rt::b(B::frozenset, &[rt::split(rt::k(K + 141))?], &[])?);
    rt::gset(n::G__a_test_of_a_thing, rt::def(&SIG__a_test_of_a_thing, vec![], self::_a_test_of_a_thing));
    rt::gset(n::G__unless_testing_a_thing, rt::def(&SIG__unless_testing_a_thing, vec![], self::_unless_testing_a_thing));
    rt::gset(n::G_ASLEEP, rt::k(K + 142).clone());
    rt::gset(n::G__OTHER_PEOPLE, rt::b(B::frozenset, &[rt::k(K + 143).clone()], &[])?);
    rt::gset(n::G__FORGETTING, rt::b(B::frozenset, &[rt::k(K + 144).clone()], &[])?);
    rt::gset(n::G_EXAM_NERVES, rt::k(K + 145).clone());
    rt::gset(n::G__exam_nerves, rt::def(&SIG__exam_nerves, vec![], self::_exam_nerves));
    rt::gset(n::G__somebody_else_forgets, rt::def(&SIG__somebody_else_forgets, vec![], self::_somebody_else_forgets));
    rt::gset(n::G_REST_ASK, rt::k(K + 146).clone());
    rt::gset(n::G_NOT_A_START_OF_EXAMS, rt::k(K + 147).clone());
    rt::gset(n::G_NOT_REVISION, rt::k(K + 148).clone());
    rt::gset(n::G_LANGUAGE_LEARNING, rt::k(K + 149).clone());
    rt::gset(n::G_MOCK, rt::k(K + 150).clone());
    rt::gset(n::G_HOW_ASK, rt::k(K + 151).clone());
    rt::gset(n::G_A_SUBJECT, rt::k(K + 152).clone());
    rt::gset(n::G_A_MARK_NOT_A_GRADE, rt::k(K + 153).clone());
    rt::gset(n::G_COUNTED_AFTER, rt::k(K + 154).clone());
    rt::gset(n::G_GRADE_NAME, rt::pattern(rt::k(K + 155), &V::Int(0))?);
    rt::gset(n::G_LETTER_GRADES, rt::pattern(rt::k(K + 156 /* ^(?:as|bs|cs|ds|es|fs|us)(?:$|\\s+(?:and|in)\\b) */), &V::Int(0))?);
    rt::gset(n::G_TOP_GRADES, rt::pattern(rt::k(K + 157), &V::Int(2))?);
    rt::gset(n::G__grade_in, rt::def(&SIG__grade_in, vec![], self::_grade_in));
    rt::gset(n::G__grade_sentence, rt::def(&SIG__grade_sentence, vec![], self::_grade_sentence));
    rt::gset(n::G_SCORE, rt::pattern(rt::k(K + 158 /* \\b(\\d{1,3})\\b[^0-9,]{0,30}?\\b(?:out of|/)\\s*(\\d{1,3})\\b */), &V::Int(0))?);
    rt::gset(n::G__score_out_of, rt::def(&SIG__score_out_of, vec![], self::_score_out_of));
    rt::gset(n::G__score_sentence, rt::def(&SIG__score_sentence, vec![], self::_score_sentence));
    rt::gset(n::G__grade_answer, rt::def(&SIG__grade_answer, vec![], self::_grade_answer));
    rt::gset(n::G__mock_answer, rt::def(&SIG__mock_answer, vec![], self::_mock_answer));
    rt::gset(n::G__FEELS_WRONGED, rt::pattern(rt::k(K + 159), &V::Int(0))?);
    rt::gset(n::G__IS_CHILD, rt::pattern(rt::k(K + 160), &V::Int(0))?);
    rt::gset(n::G__SCHOOL_THINGS, rt::pattern(rt::k(K + 161), &V::Int(0))?);
    rt::gset(n::G__a_school_line, rt::def(&SIG__a_school_line, vec![], self::_a_school_line));
    rt::gset(n::G__strict_teacher, rt::def(&SIG__strict_teacher, vec![], self::_strict_teacher));
    rt::gset(n::G_LANGUAGE_HOURS, rt::k(K + 162).clone());
    rt::gset(n::G__names_a_language, rt::def(&SIG__names_a_language, vec![], self::_names_a_language));
    rt::gset(n::G__the_language_the_chat_named, rt::def(&SIG__the_language_the_chat_named, vec![], self::_the_language_the_chat_named));
    rt::gset(n::G__language_hours, rt::def(&SIG__language_hours, vec![], self::_language_hours));
    rt::gset(n::G__FORGET_TO_DO, rt::pattern(rt::k(K + 163), &V::Int(0))?);
    rt::gset(n::G__THE_PAGE, rt::k(K + 164).clone());
    rt::gset(n::G__LAST_TIME, rt::pattern(rt::k(K + 165), &V::Int(0))?);
    rt::gset(n::G__HOW_TO_REMEMBER, rt::pattern(rt::k(K + 166), &V::Int(0))?);
    rt::gset(n::G__the_page_is_what_was_forgotten, rt::def(&SIG__the_page_is_what_was_forgotten, vec![], self::_the_page_is_what_was_forgotten));
    rt::gset(n::G_CLASS_BAND, rt::k(K + 167).clone());
    rt::gset(n::G_CLASS_SAYS, rt::k(K + 168).clone());
    rt::gset(n::G_CLASS_NAMES, rt::k(K + 169).clone());
    rt::gset(n::G_CLASS_ALONE, V::tuple(vec![V::tuple(vec![rt::k(K + 170 /* first */).clone(), rt::pattern(rt::k(K + 171 /* \\b(?:a|the|my|get|got|need|want)\\s+first\\b */), &V::Int(0))?]), V::tuple(vec![rt::k(K + 172 /* third */).clone(), rt::pattern(rt::k(K + 173 /* \\b(?:a|the|my|get|got|need|want)\\s+third\\b */), &V::Int(0))?])]));
    rt::gset(n::G_NOT_THE_CLASS, rt::k(K + 174).clone());
    rt::gset(n::G__classes_named, rt::def(&SIG__classes_named, vec![], self::_classes_named));
    rt::gset(n::G_HALF_OF_CLASS, rt::k(K + 175).clone());
    rt::gset(n::G__half_of_class_said, rt::def(&SIG__half_of_class_said, vec![], self::_half_of_class_said));
    rt::gset(n::G_PASS_MARK, rt::k(K + 176).clone());
    rt::gset(n::G__university_pass_mark, rt::def(&SIG__university_pass_mark, vec![], self::_university_pass_mark));
    Ok(())
}

fn init_2() -> R<()> {
    rt::gset(n::G_ENTRIES, V::list({ let mut i271: Vec<V> = Vec::new();
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 177 /* homework-worth-it */).clone(), rt::k(K + 178).clone(), rt::k(K + 179).clone(), rt::k(K + 180).clone(), V::Int(1), rt::k(K + 181).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 182 /* past-papers */).clone(), rt::k(K + 183).clone(), rt::g(n::G__past_papers_reply), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 184 /* flashcards */).clone(), rt::k(K + 185).clone(), rt::k(K + 186).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 187 /* mnemonics */).clone(), rt::k(K + 188).clone(), rt::k(K + 189).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 190 /* remember-names */).clone(), rt::k(K + 191).clone(), rt::k(K + 192).clone(), rt::k(K + 193).clone(), V::Int(0), rt::k(K + 194).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok(V::Bool(!rt::truthy(&self::_somebody_else_forgets(&[v_understood.clone()])?)))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 195 /* memorise-dates */).clone(), rt::k(K + 196).clone(), rt::k(K + 197).clone(), rt::k(K + 198).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 199 /* fraction-meaning */).clone(), rt::k(K + 200).clone(), rt::k(K + 201).clone(), rt::k(K + 202).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 203 /* fractions-explain */).clone(), rt::k(K + 204).clone(), rt::k(K + 205).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 206 /* times-tables */).clone(), rt::k(K + 207).clone(), rt::k(K + 208).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 209 /* long-division */).clone(), rt::k(K + 210).clone(), rt::k(K + 211).clone(), rt::k(K + 212).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 213 /* fractions-sums */).clone(), rt::k(K + 214).clone(), rt::g(n::G__fractions_reply), rt::k(K + 215).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 216 /* maths-word-problems */).clone(), rt::k(K + 217).clone(), rt::k(K + 218).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 219 /* science-project-build */).clone(), rt::k(K + 220).clone(), rt::k(K + 221).clone(), rt::k(K + 222).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 223 /* spelling-test */).clone(), rt::k(K + 224).clone(), rt::k(K + 225).clone(), rt::k(K + 226).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 227 /* essay-plan */).clone(), V::tuple(vec![rt::k(K + 228).clone(), rt::add(rt::k(K + 229), &rt::g_checked(n::G_HOW_ASK, "HOW_ASK")?)?]), rt::k(K + 230).clone(), rt::k(K + 231).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 232 /* proofread-help */).clone(), rt::k(K + 233).clone(), rt::k(K + 234).clone(), rt::k(K + 235).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 236 /* reading-comprehension */).clone(), rt::k(K + 237).clone(), rt::k(K + 238).clone(), rt::k(K + 239).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 240 /* reading-with-a-child */).clone(), rt::k(K + 241).clone(), rt::k(K + 242).clone(), rt::k(K + 243).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 244 /* a-comic-counts-as-reading */).clone(), rt::k(K + 245).clone(), rt::k(K + 246).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 247 /* study-breaks */).clone(), rt::k(K + 248).clone(), rt::k(K + 249).clone(), rt::k(K + 250).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 251 /* study-with-adhd */).clone(), rt::k(K + 252).clone(), rt::k(K + 253).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 254 /* motivation-to-study */).clone(), rt::k(K + 255).clone(), rt::k(K + 256).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 257 /* learn-to-the-test */).clone(), rt::k(K + 258).clone(), rt::k(K + 259).clone(), rt::add(&rt::g_checked(n::G_LANGUAGE_LEARNING, "LANGUAGE_LEARNING")?, rt::k(K + 260))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 261 /* stop-cramming */).clone(), rt::k(K + 262).clone(), rt::k(K + 263).clone(), rt::k(K + 264).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 265 /* practise-a-talk */).clone(), rt::k(K + 266).clone(), rt::k(K + 267).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 268 /* group-project */).clone(), rt::k(K + 269).clone(), rt::k(K + 270).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 271 /* teach-someone */).clone(), rt::k(K + 272).clone(), rt::k(K + 273).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 274 /* grade-meaning */).clone(), rt::k(K + 275).clone(), rt::g(n::G__grade_answer), rt::add(&rt::add(&rt::g_checked(n::G_NOT_AN_EXAM, "NOT_AN_EXAM")?, &rt::g_checked(n::G_MOCK, "MOCK")?)?, rt::k(K + 276))?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 277 /* mock-grade */).clone(), V::tuple(vec![rt::g_checked(n::G_MOCK, "MOCK")?, rt::k(K + 278).clone()]), rt::g(n::G__mock_answer), rt::g_checked(n::G_NOT_AN_EXAM, "NOT_AN_EXAM")?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 279 /* revision-start */).clone(), rt::k(K + 280).clone(), self::_unless_testing_a_thing(&[rt::k(K + 281).clone()])?, rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_NOT_AN_EXAM, "NOT_AN_EXAM")?, &rt::g_checked(n::G_NOT_REVISION, "NOT_REVISION")?)?, &rt::g_checked(n::G_ASLEEP, "ASLEEP")?)?, &rt::g_checked(n::G_REST_ASK, "REST_ASK")?)?, rt::k(K + 282))?, &rt::g_checked(n::G_NOT_A_START_OF_EXAMS, "NOT_A_START_OF_EXAMS")?)?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 283 /* revision-active */).clone(), V::tuple(vec![rt::k(K + 284).clone(), rt::add(rt::k(K + 285), &rt::g_checked(n::G_HOW_ASK, "HOW_ASK")?)?]), rt::k(K + 286).clone(), rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_NOT_AN_EXAM, "NOT_AN_EXAM")?, &rt::g_checked(n::G_NOT_REVISION, "NOT_REVISION")?)?, &rt::g_checked(n::G_ASLEEP, "ASLEEP")?)?, &rt::g_checked(n::G_REST_ASK, "REST_ASK")?)?, &rt::g_checked(n::G_A_SUBJECT, "A_SUBJECT")?)?, rt::k(K + 287))?, &rt::g_checked(n::G_NOT_A_START_OF_EXAMS, "NOT_A_START_OF_EXAMS")?)?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 288 /* revision-method-names */).clone(), rt::k(K + 289).clone(), rt::k(K + 286).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 290 /* study-time-of-day */).clone(), rt::k(K + 291).clone(), rt::k(K + 292).clone(), rt::add(&rt::add(&rt::g_checked(n::G_NOT_AN_EXAM, "NOT_AN_EXAM")?, &rt::g_checked(n::G_ASLEEP, "ASLEEP")?)?, rt::k(K + 293))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 294 /* vocab-test */).clone(), rt::k(K + 295).clone(), rt::k(K + 296).clone(), rt::add(&rt::g_checked(n::G_NOT_AN_EXAM, "NOT_AN_EXAM")?, &rt::g_checked(n::G_ASLEEP, "ASLEEP")?)?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok(V::Bool(!rt::truthy(&self::_somebody_else_forgets(&[v_understood.clone()])?)))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 297 /* exam-night-before */).clone(), rt::k(K + 298).clone(), rt::k(K + 299).clone(), rt::g_checked(n::G_NOT_AN_EXAM, "NOT_AN_EXAM")?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 300 /* exam-nerves */).clone(), V::tuple(vec![rt::k(K + 301).clone(), V::tuple({ let mut i272: Vec<V> = Vec::new();
i272.push(rt::k(K + 302 /* nervous */).clone());
i272.push(rt::k(K + 303 /* nerves */).clone());
i272.push(rt::k(K + 304 /* nerve */).clone());
i272.push(rt::k(K + 305 /* panic */).clone());
i272.push(rt::k(K + 306 /* panicking */).clone());
i272.push(rt::k(K + 307 /* blank */).clone());
i272.push(rt::k(K + 308 /* anxious */).clone());
i272.push(rt::k(K + 309 /* freeze */).clone());
i272.push(rt::k(K + 310 /* freaking */).clone());
i272.push(rt::k(K + 311 /* scared */).clone());
i272.push(rt::k(K + 312 /* stress */).clone());
i272.push(rt::k(K + 313 /* stressed */).clone());
i272.push(rt::k(K + 314 /* dread */).clone());
i272.push(rt::k(K + 315 /* dreading */).clone());
i272.push(rt::k(K + 316 /* worried */).clone());
i272.extend(rt::collect(&rt::g_checked(n::G_NERVES_BODY, "NERVES_BODY")?)?); i272 })]), rt::g(n::G__exam_nerves), rt::g_checked(n::G_NOT_AN_EXAM, "NOT_AN_EXAM")?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 317 /* exam-day-food */).clone(), rt::k(K + 318).clone(), rt::k(K + 319).clone(), rt::add(&rt::g_checked(n::G_NOT_AN_EXAM, "NOT_AN_EXAM")?, rt::k(K + 320))?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 321 /* essay-opening */).clone(), rt::k(K + 322).clone(), rt::k(K + 323).clone(), rt::g_checked(n::G_NOT_AN_EXAM, "NOT_AN_EXAM")?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 324 /* essay-structure */).clone(), rt::k(K + 325).clone(), rt::k(K + 326).clone(), rt::g_checked(n::G_NOT_AN_EXAM, "NOT_AN_EXAM")?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 327 /* essay-check */).clone(), rt::k(K + 328).clone(), rt::k(K + 329).clone(), rt::g_checked(n::G_NOT_AN_EXAM, "NOT_AN_EXAM")?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 330 /* notes-lecture */).clone(), rt::k(K + 331).clone(), rt::k(K + 332).clone(), rt::add(&rt::g_checked(n::G_NOT_AN_EXAM, "NOT_AN_EXAM")?, &rt::g_checked(n::G_NOT_A_PERSONS_NOTE, "NOT_A_PERSONS_NOTE")?)?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 333 /* study-distracted */).clone(), rt::k(K + 334).clone(), rt::k(K + 335).clone(), rt::add(&rt::g_checked(n::G_NOT_AN_EXAM, "NOT_AN_EXAM")?, &rt::g_checked(n::G_LOSING_TRACK_OF_MONEY, "LOSING_TRACK_OF_MONEY")?)?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 336 /* concentration */).clone(), rt::k(K + 337).clone(), rt::k(K + 338).clone(), rt::k(K + 339).clone(), V::Int(-1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 340 /* learn-language-daily */).clone(), rt::k(K + 341).clone(), rt::k(K + 342).clone(), rt::g_checked(n::G_NOT_AN_EXAM, "NOT_AN_EXAM")?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 343 /* pick-a-language */).clone(), rt::k(K + 344).clone(), rt::k(K + 345).clone(), rt::add(&rt::g_checked(n::G_NOT_AN_EXAM, "NOT_AN_EXAM")?, rt::k(K + 346))?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 347 /* language-hours */).clone(), V::tuple(vec![rt::add(&rt::g_checked(n::G_LANGUAGE_LEARNING, "LANGUAGE_LEARNING")?, rt::k(K + 348))?, rt::k(K + 349).clone()]), rt::g(n::G__language_hours), rt::add(&rt::g_checked(n::G_NOT_AN_EXAM, "NOT_AN_EXAM")?, rt::k(K + 350))?, V::Int(2), rt::k(K + 351).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__names_a_language), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 352 /* trip-phrases */).clone(), rt::k(K + 353).clone(), rt::k(K + 354).clone(), rt::g_checked(n::G_NOT_AN_EXAM, "NOT_AN_EXAM")?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 355 /* say-language */).clone(), rt::k(K + 356).clone(), rt::g(n::G__say_in_language), rt::g_checked(n::G_NOT_AN_EXAM, "NOT_AN_EXAM")?, V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_phrase_is_asked), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 357 /* say-welsh-irish */).clone(), rt::k(K + 358).clone(), rt::g(n::G__say_in_language), rt::g_checked(n::G_NOT_AN_EXAM, "NOT_AN_EXAM")?, V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_phrase_is_asked), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 359 /* say-language-phrase */).clone(), V::tuple(vec![rt::k(K + 360).clone(), rt::g_checked(n::G_CONCEPT_WORDS, "CONCEPT_WORDS")?, rt::k(K + 361).clone()]), rt::g(n::G__say_in_language), rt::g_checked(n::G_NOT_AN_EXAM, "NOT_AN_EXAM")?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_phrase_is_asked), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 362 /* what-does-that-mean */).clone(), V::tuple(vec![rt::k(K + 363).clone(), rt::b(B::tuple, &[rt::b(B::sorted, &[rt::g_checked(n::G_NATIVE, "NATIVE")?], &[])?], &[])?]), rt::g(n::G__what_does_it_mean), rt::k(K + 364).clone(), V::Int(1), rt::k(K + 365).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_word_is_being_asked_about), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 366 /* subjects-choose */).clone(), rt::k(K + 367).clone(), rt::k(K + 368).clone(), rt::g_checked(n::G_NOT_AN_EXAM, "NOT_AN_EXAM")?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 369 /* university-worth */).clone(), rt::k(K + 370).clone(), rt::k(K + 371).clone(), rt::add(&rt::g_checked(n::G_NOT_AN_EXAM, "NOT_AN_EXAM")?, &rt::g_checked(n::G__A_DEGREE_OF_HEAT, "_A_DEGREE_OF_HEAT")?)?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 372 /* apprenticeship-worth */).clone(), rt::k(K + 373).clone(), rt::k(K + 374).clone(), rt::add(&rt::g_checked(n::G_NOT_AN_EXAM, "NOT_AN_EXAM")?, rt::k(K + 375))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 376 /* results-day */).clone(), rt::k(K + 377).clone(), rt::k(K + 378).clone(), rt::add(&rt::g_checked(n::G_NOT_AN_EXAM, "NOT_AN_EXAM")?, &rt::g_checked(n::G_MOCK, "MOCK")?)?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 379 /* study-procrastinate */).clone(), rt::k(K + 380).clone(), rt::k(K + 381).clone(), rt::add(&rt::g_checked(n::G_NOT_AN_EXAM, "NOT_AN_EXAM")?, rt::k(K + 382))?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 383 /* thesis-statement */).clone(), rt::k(K + 384).clone(), rt::k(K + 385).clone(), rt::k(K + 386).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 387 /* study-timetable */).clone(), rt::k(K + 388).clone(), rt::k(K + 389).clone(), rt::g_checked(n::G_NOT_AN_EXAM, "NOT_AN_EXAM")?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 390 /* study-how-long */).clone(), rt::k(K + 391).clone(), rt::k(K + 392).clone(), rt::add(&rt::add(&rt::g_checked(n::G_NOT_AN_EXAM, "NOT_AN_EXAM")?, &rt::g_checked(n::G_NOT_REVISION, "NOT_REVISION")?)?, rt::k(K + 393))?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 394 /* homework-amount */).clone(), rt::k(K + 395).clone(), rt::k(K + 396).clone(), rt::k(K + 397).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 398 /* study-forgetting */).clone(), rt::k(K + 399).clone(), rt::k(K + 400).clone(), rt::g_checked(n::G_NOT_AN_EXAM, "NOT_AN_EXAM")?, V::Int(0), rt::k(K + 401).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 402 /* revision-essay-subjects */).clone(), rt::k(K + 403).clone(), rt::k(K + 404).clone(), rt::k(K + 405).clone(), V::Int(0), rt::k(K + 406).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 407 /* revision-maths */).clone(), rt::k(K + 408).clone(), rt::k(K + 409).clone(), rt::g_checked(n::G_NOT_AN_EXAM, "NOT_AN_EXAM")?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 410 /* memorise-lines */).clone(), rt::k(K + 411).clone(), rt::k(K + 412).clone(), rt::add(&rt::g_checked(n::G_NOT_AN_EXAM, "NOT_AN_EXAM")?, rt::k(K + 413))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 414 /* study-mornings */).clone(), rt::k(K + 415).clone(), rt::k(K + 416).clone(), rt::k(K + 417).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 418 /* speech-opener */).clone(), rt::k(K + 419).clone(), rt::k(K + 420).clone(), rt::k(K + 421).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 422 /* study-awake */).clone(), rt::k(K + 423).clone(), rt::k(K + 424).clone(), rt::add(&rt::g_checked(n::G_NOT_AN_EXAM, "NOT_AN_EXAM")?, rt::k(K + 425))?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 426 /* homework-child */).clone(), rt::k(K + 427).clone(), rt::k(K + 428).clone(), rt::add(&rt::g_checked(n::G_NOT_AN_EXAM, "NOT_AN_EXAM")?, rt::k(K + 429))?, V::Int(0), rt::k(K + 430).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 431 /* essay-reference */).clone(), rt::k(K + 432).clone(), rt::k(K + 433).clone(), rt::add(&rt::g_checked(n::G_NOT_AN_EXAM, "NOT_AN_EXAM")?, rt::k(K + 434))?, V::Int(1), rt::k(K + 435).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 436 /* learn-an-instrument-as-an-adult */).clone(), rt::k(K + 437).clone(), rt::k(K + 438).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 439).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 440 /* evening-course */).clone(), rt::k(K + 441).clone(), rt::k(K + 442).clone(), rt::k(K + 443).clone(), V::Int(1), rt::k(K + 444).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 445 /* learn-guitar-first-steps */).clone(), rt::k(K + 446).clone(), rt::k(K + 447).clone(), rt::k(K + 448).clone(), V::Int(0), rt::k(K + 449).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 450 /* handwriting */).clone(), rt::k(K + 451).clone(), rt::k(K + 452).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 453 /* school-bag */).clone(), rt::k(K + 454).clone(), rt::k(K + 455).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 456 /* ask-teacher */).clone(), rt::k(K + 457).clone(), rt::k(K + 458).clone(), rt::k(K + 459).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 460 /* masters-cost */).clone(), rt::k(K + 461).clone(), rt::k(K + 462).clone(), rt::k(K + 463).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 464 /* university-apply */).clone(), rt::k(K + 465).clone(), rt::k(K + 466).clone(), rt::k(K + 467).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 468 /* what-is-ucas */).clone(), rt::k(K + 469).clone(), rt::k(K + 470).clone(), rt::k(K + 471).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 472 /* ucas-statement-length */).clone(), rt::k(K + 473).clone(), rt::k(K + 474).clone(), rt::k(K + 475).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 476 /* maths-homework */).clone(), rt::k(K + 477).clone(), rt::k(K + 478).clone(), rt::k(K + 479).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 480 /* spelling-improve */).clone(), rt::k(K + 481).clone(), rt::k(K + 482).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 483 /* school-presentation */).clone(), rt::k(K + 484).clone(), rt::k(K + 485).clone(), rt::k(K + 486).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 487 /* talkative-in-class */).clone(), rt::k(K + 488).clone(), rt::k(K + 489).clone(), rt::add(&rt::g_checked(n::G_NOT_AN_EXAM, "NOT_AN_EXAM")?, rt::k(K + 490))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 491 /* memorise-quotes */).clone(), rt::k(K + 492).clone(), rt::k(K + 493).clone(), rt::g_checked(n::G_NOT_AN_EXAM, "NOT_AN_EXAM")?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 494 /* exam-timing */).clone(), rt::k(K + 495).clone(), rt::k(K + 496).clone(), rt::g_checked(n::G_NOT_AN_EXAM, "NOT_AN_EXAM")?, V::Int(4), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 497 /* gap-year */).clone(), rt::k(K + 498).clone(), rt::k(K + 499).clone(), rt::g_checked(n::G_NOT_AN_EXAM, "NOT_AN_EXAM")?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 500 /* marks-question */).clone(), rt::k(K + 501).clone(), rt::k(K + 502).clone(), rt::add(&rt::g_checked(n::G_NOT_AN_EXAM, "NOT_AN_EXAM")?, rt::k(K + 503))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 504 /* uni-cost */).clone(), rt::k(K + 505).clone(), rt::k(K + 506).clone(), rt::g_checked(n::G_NOT_AN_EXAM, "NOT_AN_EXAM")?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 507 /* remember-reading */).clone(), rt::k(K + 508).clone(), rt::k(K + 509).clone(), rt::k(K + 510).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_page_is_what_was_forgotten), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 511 /* fail-exams */).clone(), rt::k(K + 512).clone(), rt::k(K + 513).clone(), rt::add(&rt::g_checked(n::G_NOT_AN_EXAM, "NOT_AN_EXAM")?, rt::k(K + 514))?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok(V::Bool(!rt::truthy(&self::_a_failure_of_something_else(&[v_understood.clone()])?)))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 515 /* college-or-university */).clone(), rt::k(K + 516).clone(), rt::k(K + 517).clone(), rt::k(K + 518).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 519 /* essay-conclusion */).clone(), rt::k(K + 520).clone(), rt::k(K + 521).clone(), rt::k(K + 522).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_ending_is_written), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 523 /* mature-student */).clone(), rt::k(K + 524).clone(), rt::k(K + 525).clone(), rt::k(K + 526).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 527 /* university-pass-mark */).clone(), rt::k(K + 528).clone(), rt::g(n::G__university_pass_mark), rt::add(&V::tuple({ let mut i273: Vec<V> = Vec::new();
i273.push(rt::k(K + 529 /* gcse */).clone());
i273.push(rt::k(K + 530 /* gcses */).clone());
i273.push(rt::k(K + 35 /* a level */).clone());
i273.push(rt::k(K + 531 /* a-level */).clone());
i273.push(rt::k(K + 532 /* alevel */).clone());
i273.push(rt::k(K + 533 /* alevels */).clone());
i273.push(rt::k(K + 534 /* sixth form */).clone());
i273.push(rt::k(K + 535 /* year 11 */).clone());
i273.push(rt::k(K + 536 /* year 10 */).clone());
i273.push(rt::k(K + 537 /* sats */).clone());
i273.push(rt::k(K + 538 /* 11+ */).clone());
i273.push(rt::k(K + 539 /* secondary school */).clone());
i273.push(rt::k(K + 540 /* high school */).clone());
i273.push(rt::k(K + 541 /* what should i study */).clone());
i273.push(rt::k(K + 542 /* should i study */).clone());
i273.push(rt::k(K + 543 /* what to study */).clone());
i273.push(rt::k(K + 544 /* what should i take */).clone());
i273.push(rt::k(K + 545 /* what should i do at uni */).clone());
i273.push(rt::k(K + 546 /* what should i do at university */).clone());
i273.push(rt::k(K + 547 /* tuition fee */).clone());
i273.push(rt::k(K + 548 /* fees */).clone());
i273.push(rt::k(K + 549 /* student loan */).clone());
i273.push(rt::k(K + 550 /* student finance */).clone());
i273.push(rt::k(K + 551 /* maintenance loan */).clone());
i273.push(rt::k(K + 552 /* how do i apply */).clone());
i273.push(rt::k(K + 553 /* ucas */).clone());
i273.push(rt::k(K + 554 /* personal statement */).clone());
i273.push(rt::k(K + 555 /* open day */).clone());
i273.push(rt::k(K + 556 /* is university */).clone());
i273.push(rt::k(K + 557 /* is uni */).clone());
i273.push(rt::k(K + 558 /* worth going */).clone());
i273.push(rt::k(K + 559 /* how much does */).clone());
i273.push(rt::k(K + 560 /* worth it */).clone());
i273.push(rt::k(K + 561 /* is it worth */).clone());
i273.push(rt::k(K + 562 /* worth doing */).clone());
i273.push(rt::k(K + 563 /* worth the money */).clone());
i273.push(rt::k(K + 564 /* worth the debt */).clone());
i273.push(rt::k(K + 565 /* at 40 */).clone());
i273.push(rt::k(K + 566 /* at 30 */).clone());
i273.push(rt::k(K + 567 /* at 50 */).clone());
i273.push(rt::k(K + 568 /* at 45 */).clone());
i273.push(rt::k(K + 569 /* in my 40s */).clone());
i273.push(rt::k(K + 570 /* in my 30s */).clone());
i273.push(rt::k(K + 571 /* in my 40's */).clone());
i273.push(rt::k(K + 572 /* go back to uni */).clone());
i273.push(rt::k(K + 573 /* back to uni */).clone());
i273.push(rt::k(K + 574 /* back to university */).clone());
i273.push(rt::k(K + 575 /* mature student */).clone());
i273.extend(rt::collect(&rt::g_checked(n::G__A_DEGREE_OF_HEAT, "_A_DEGREE_OF_HEAT")?)?);
i273.push(rt::k(K + 576 /* do i need a degree */).clone());
i273.push(rt::k(K + 577 /* need a degree to */).clone());
i273.push(rt::k(K + 578 /* degree to be */).clone());
i273.push(rt::k(K + 579 /* to be a */).clone());
i273.push(rt::k(K + 580 /* to be an */).clone());
i273.push(rt::k(K + 581 /* become a */).clone());
i273.push(rt::k(K + 582 /* become an */).clone());
i273.push(rt::k(K + 583 /* get into */).clone());
i273.push(rt::k(K + 584 /* qualify as */).clone());
i273.push(rt::k(K + 585 /* train as */).clone());
i273.push(rt::k(K + 586 /* stamp */).clone());
i273.push(rt::k(K + 587 /* stamps */).clone());
i273.push(rt::k(K + 588 /* postage */).clone());
i273.push(rt::k(K + 589 /* post office */).clone());
i273.push(rt::k(K + 590 /* postbox */).clone());
i273.push(rt::k(K + 591 /* post box */).clone());
i273.push(rt::k(K + 592 /* royal mail */).clone());
i273.push(rt::k(K + 593 /* envelope */).clone());
i273.push(rt::k(K + 594 /* envelopes */).clone());
i273.push(rt::k(K + 595 /* signed for */).clone());
i273.push(rt::k(K + 596 /* recorded delivery */).clone());
i273.push(rt::k(K + 597 /* first class stamp */).clone());
i273.push(rt::k(K + 598 /* second class stamp */).clone());
i273.push(rt::k(K + 599 /* first class post */).clone());
i273.push(rt::k(K + 600 /* second class post */).clone());
i273.push(rt::k(K + 601 /* train ticket */).clone());
i273.push(rt::k(K + 602 /* plane ticket */).clone());
i273.push(rt::k(K + 603 /* flight */).clone());
i273.push(rt::k(K + 604 /* seat */).clone());
i273.push(rt::k(K + 605 /* carriage */).clone());
i273.push(rt::k(K + 606 /* railcard */).clone()); i273 }), &rt::g_checked(n::G_A_WHAT_TO_WEAR, "A_WHAT_TO_WEAR")?)?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok({ let o274 = V::Bool(!rt::truthy(&crate::knowledge::quantity::a_figure_with_a_unit(&[v_understood.clone(), rt::default(crate::knowledge::quantity::n::G_a_figure_with_a_unit, 1)])?)); if !rt::truthy(&o274) { o274 } else { self::_the_degrees_are_heat(&[v_understood.clone()])? } })
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 607 /* course-choice */).clone(), rt::k(K + 608).clone(), rt::k(K + 609).clone(), rt::k(K + 610).clone(), V::Int(0), rt::k(K + 611).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 612 /* clearing */).clone(), rt::k(K + 613).clone(), rt::k(K + 614).clone(), rt::k(K + 615).clone(), V::Int(0), rt::k(K + 616).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 617 /* first-class */).clone(), rt::k(K + 618).clone(), rt::k(K + 619).clone(), rt::k(K + 620).clone(), V::Int(0), rt::k(K + 621).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 622 /* lab-report */).clone(), rt::k(K + 623).clone(), rt::k(K + 624).clone(), rt::k(K + 625).clone(), V::Int(0), rt::k(K + 626).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 627 /* sixth-form-grades */).clone(), rt::k(K + 628).clone(), rt::k(K + 629).clone(), rt::k(K + 630).clone(), V::Int(1), rt::k(K + 631).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 632 /* leaving-school-at-16 */).clone(), rt::k(K + 633).clone(), rt::k(K + 634).clone(), rt::k(K + 635).clone(), V::Int(0), rt::k(K + 636).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(true), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i271.push(crate::knowledge::lookup::entry(&[rt::k(K + 637 /* strict-teacher */).clone(), rt::k(K + 638).clone(), rt::g(n::G__strict_teacher), rt::k(K + 639).clone(), V::Int(1), rt::k(K + 640).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok(self::_a_school_line(&[v_understood.clone()])?)
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?); i271 }));
    Ok(())
}

fn init_3() -> R<()> {
    rt::gset(n::G__REMEMBERS, rt::k(K + 641).clone());
    rt::gset(n::G__MEMORISE, rt::k(K + 642).clone());
    rt::gset(n::G__memorise, rt::def(&SIG__memorise, vec![], self::_memorise));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 643 /* memorise-faster */).clone(), rt::k(K + 644).clone(), rt::g(n::G__memorise), rt::k(K + 645).clone(), V::Int(0), rt::k(K + 646).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 647 /* learn-touch-typing */).clone(), rt::k(K + 648).clone(), rt::k(K + 649).clone(), rt::k(K + 650).clone(), V::Int(1), rt::k(K + 651).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__LATER_STUDY, rt::pattern(rt::k(K + 652), &V::Int(0))?);
    rt::gset(n::G__CAREER_CHANGE, rt::pattern(rt::k(K + 653), &V::Int(0))?);
    rt::gset(n::G__NOT_AGE_STUDY, rt::pattern(rt::k(K + 654), &V::Int(0))?);
    rt::gset(n::G__AGE_ASK, rt::pattern(rt::k(K + 655), &V::Int(0))?);
    rt::gset(n::G__AGE_NUMBER, rt::pattern(rt::k(K + 656 /* \\b(\\d{2})\\b */), &V::Int(0))?);
    rt::gset(n::G__study_later, rt::def(&SIG__study_later, vec![], self::_study_later));
    rt::gset(n::G__COURSE_TIME, rt::k(K + 657).clone());
    rt::gset(n::G__course_hours, rt::def(&SIG__course_hours, vec![], self::_course_hours));
    rt::gset(n::G_COURSE_HOURS, rt::k(K + 658).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 659 /* study-age */).clone(), rt::k(K + 660).clone(), rt::g(n::G__study_later), rt::k(K + 661).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 662 /* course-hours */).clone(), V::tuple(vec![rt::g_checked(n::G__COURSE_TIME, "_COURSE_TIME")?, rt::k(K + 663).clone()]), rt::g(n::G__course_hours), rt::k(K + 664).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 665 /* improve-english */).clone(), rt::k(K + 666).clone(), rt::k(K + 667).clone(), rt::k(K + 668).clone(), V::Int(0), rt::k(K + 669).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 670 /* gcse-points */).clone(), rt::k(K + 671).clone(), rt::k(K + 672).clone(), rt::k(K + 673).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 674 /* ucas-points */).clone(), rt::k(K + 675).clone(), rt::k(K + 676).clone(), rt::k(K + 677).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 678 /* a-levels-count */).clone(), rt::k(K + 679).clone(), rt::k(K + 680).clone(), rt::k(K + 681).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__GRADES_ROUTE, rt::k(K + 682).clone());
    rt::gset(n::G__job_grades, rt::def(&SIG__job_grades, vec![], self::_job_grades));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 683 /* job-grades */).clone(), rt::k(K + 684).clone(), rt::g(n::G__job_grades), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 685 /* job-route */).clone(), rt::k(K + 686).clone(), rt::g(n::G__job_grades), rt::k(K + 687).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 688 /* sixth-form-application */).clone(), rt::k(K + 689).clone(), rt::k(K + 690).clone(), rt::k(K + 691).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 692 /* apprenticeship-how */).clone(), rt::k(K + 693).clone(), rt::k(K + 694).clone(), rt::k(K + 695).clone(), V::Int(0), rt::k(K + 696).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_EXAM_WHEN, rt::k(K + 697).clone());
    rt::gset(n::G__exam_when, rt::def(&SIG__exam_when, vec![], self::_exam_when));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 698 /* exam-dates */).clone(), rt::k(K + 699).clone(), rt::g(n::G__exam_when), rt::add(&rt::g_checked(n::G_NOT_AN_EXAM, "NOT_AN_EXAM")?, rt::k(K + 700))?, V::Int(1), rt::k(K + 701).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_CAREER_SUBJECTS, rt::k(K + 702).clone());
    rt::gset(n::G_THE_GENERAL_CAREER, rt::k(K + 703).clone());
    rt::gset(n::G_JOB_LENGTHS, rt::k(K + 704).clone());
    rt::gset(n::G__ASKS_THE_LENGTH, rt::pattern(rt::k(K + 705), &V::Int(0))?);
    rt::gset(n::G__DONE_IT_BEFORE, rt::pattern(rt::k(K + 706), &V::Int(0))?);
    Ok(())
}

fn init_4() -> R<()> {
    rt::gset(n::G__the_job_row, rt::def(&SIG__the_job_row, vec![], self::_the_job_row));
    rt::gset(n::G__the_length_answer, rt::def(&SIG__the_length_answer, vec![V::Undef, V::None], self::_the_length_answer));
    rt::gset(n::G__career_subjects, rt::def(&SIG__career_subjects, vec![], self::_career_subjects));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 707 /* career-subjects */).clone(), rt::k(K + 708).clone(), rt::g(n::G__career_subjects), rt::add(&rt::add(&rt::g_checked(n::G_NOT_AN_EXAM, "NOT_AN_EXAM")?, &rt::g_checked(n::G_MOCK, "MOCK")?)?, rt::k(K + 709))?, V::Int(1), rt::k(K + 710).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 711 /* dissertation */).clone(), rt::k(K + 712).clone(), rt::k(K + 713).clone(), rt::add(&rt::g_checked(n::G_NOT_REVISION, "NOT_REVISION")?, rt::k(K + 714))?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 715 /* phd */).clone(), rt::k(K + 716).clone(), rt::k(K + 717).clone(), rt::add(&rt::g_checked(n::G_NOT_REVISION, "NOT_REVISION")?, rt::k(K + 718))?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 719 /* dyslexia-reading */).clone(), rt::k(K + 720).clone(), rt::k(K + 721).clone(), rt::k(K + 722).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_EXTENSION_ASK, rt::k(K + 723).clone());
    rt::gset(n::G_ESSAY_WORDS, rt::k(K + 724).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 725 /* essay-extension */).clone(), V::tuple(vec![rt::add(&rt::g_checked(n::G_EXTENSION_ASK, "EXTENSION_ASK")?, rt::k(K + 726))?, rt::add(&rt::g_checked(n::G_ESSAY_WORDS, "ESSAY_WORDS")?, rt::k(K + 727))?]), rt::k(K + 728).clone(), rt::k(K + 729).clone(), V::Int(1), rt::add(&rt::g_checked(n::G_ESSAY_WORDS, "ESSAY_WORDS")?, rt::k(K + 730))?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 731 /* missed-essay-deadline */).clone(), V::tuple(vec![rt::k(K + 732).clone(), rt::add(&rt::g_checked(n::G_ESSAY_WORDS, "ESSAY_WORDS")?, rt::k(K + 733))?]), rt::k(K + 734).clone(), rt::k(K + 735).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 736 /* apprentice-hours */).clone(), rt::k(K + 737).clone(), rt::k(K + 738).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 739 /* a-deadline-and-nothing-written */).clone(), rt::k(K + 740).clone(), rt::k(K + 741).clone(), rt::k(K + 742).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__CHILD, rt::k(K + 743).clone());
    rt::gset(n::G__AGE_SAID, V::tuple(vec![rt::pattern(rt::k(K + 744 /* \\b(\\d{1,2})\\s*(?:year|yr)s?[\\s-]*(?:old|young)\\b */), &V::Int(0))?, rt::pattern(rt::k(K + 745 /* \\b(?:is|at|aged|age|turned|nearly)\\s+(\\d{1,2})\\b */), &V::Int(0))?, rt::pattern(rt::k(K + 746), &V::Int(0))?]));
    rt::gset(n::G__the_age_of_a_child, rt::def(&SIG__the_age_of_a_child, vec![], self::_the_age_of_a_child));
    rt::gset(n::G__WRITING_HAND, rt::k(K + 747).clone());
    rt::gset(n::G_the_writing_card, rt::def(&SIG_the_writing_card, vec![], self::the_writing_card));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 748 /* child-cant-write-his-name */).clone(), V::tuple(vec![rt::g_checked(n::G__CHILD, "_CHILD")?, rt::k(K + 749).clone()]), rt::g(n::G_the_writing_card), rt::k(K + 750).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 751 /* child-exam-nerves */).clone(), V::tuple(vec![rt::k(K + 752).clone(), rt::add(&rt::g_checked(n::G__CHILD, "_CHILD")?, rt::k(K + 753))?, rt::k(K + 754).clone()]), rt::k(K + 755).clone(), rt::k(K + 756).clone(), V::Int(1), rt::k(K + 757).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__ASKED_TO_MOVE, rt::k(K + 758).clone());
    rt::gset(n::G__THE_ANNOUNCEMENT, rt::k(K + 759).clone());
    rt::gset(n::G__LEAD_IN, rt::k(K + 760).clone());
    rt::gset(n::G__asks_to_move, rt::def(&SIG__asks_to_move, vec![], self::_asks_to_move));
    Ok(())
}

fn init_5() -> R<()> {
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 761 /* change-subject-or-course */).clone(), rt::k(K + 762).clone(), rt::k(K + 763).clone(), rt::k(K + 764).clone(), V::Int(2), rt::g_checked(n::G__ASKED_TO_MOVE, "_ASKED_TO_MOVE")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__asks_to_move), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_CATCHING_UP, rt::k(K + 765).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 766 /* catching-up-at-school */).clone(), rt::k(K + 767).clone(), rt::g_checked(n::G_CATCHING_UP, "CATCHING_UP")?, rt::k(K + 768).clone(), V::Int(1), rt::k(K + 769).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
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
    Ok(())
}
