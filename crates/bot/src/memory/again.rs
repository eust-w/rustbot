//! Generated from `bot/memory/again.py` by tools/py2rs.py.
//!
//! The same paragraph is about to be said twice: say the short of it, framed as the repeat it is.
//!
//! STYLE.md rules out the same answer twice in a row. `bot/memory/topics.said_again` frames a repeat
//! with a lead-in, but it stands aside when the line names something of its own: "he keeps coming
//! into our bed at 2am" is a new detail, so the turn is not "the same ask again" and the lead-in is
//! withheld - and the entry the line reaches has nothing new to say, so the paragraph goes out byte
//! for byte as before. The person has just told the bot something and gets back what they already
//! read:
//!
//!     my son is 6 and he wont sleep
//!       Walk them back every time with the same short line - "it's sleep time, I love you" - and ...
//!     he keeps coming into our bed at 2am
//!       (the same paragraph, word for word)
//!
//! The answer is still right, so it is not replaced: it is cut to the sentence with the move in it
//! and the lead-in says the answer has not changed, which also leaves the door open for the person
//! to say what did not work.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 290;
const K: u32 = 55644;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 23994;
    pub const G_string: u32 = 23995;
    pub const G_lexicon: u32 = 23996;
    pub const G_topics: u32 = 23997;
    pub const G_quoted: u32 = 23998;
    pub const G_SHORT: u32 = 23999;
    pub const G_SENTENCE: u32 = 24000;
    pub const G_AGAIN: u32 = 24001;
    pub const G_SHORT_AGAIN: u32 = 24002;
    pub const G_AGAIN_HELP: u32 = 24003;
    pub const G_DETAIL_AGAIN: u32 = 24004;
    pub const G_SAME_ADVICE: u32 = 24005;
    pub const G_RETURN: u32 = 24006;
    pub const G_UNDERNEATH_SAID: u32 = 24007;
    pub const G_UNDERNEATH_CLAUSE: u32 = 24008;
    pub const G_NOTHING_MORE: u32 = 24009;
    pub const G_LIKE_I_SAID: u32 = 24010;
    pub const G_FRAMES: u32 = 24011;
    pub const G_FOR_THE_PERSON: u32 = 24012;
    pub const G_SLOT: u32 = 24013;
    pub const G_FEELING: u32 = 24014;
    pub const G_CANNOT: u32 = 24015;
    pub const G_BEING: u32 = 24016;
    pub const G_NOTHING: u32 = 24017;
    pub const G_CLAUSE_ONLY: u32 = 24018;
    pub const G_OPENING_FILLER: u32 = 24019;
    pub const G_A_PHRASE: u32 = 24020;
    pub const G_the_name_the_answer_says: u32 = 24021;
    pub const G__NOT_THE_END: u32 = 24022;
    pub const G_as_a_phrase: u32 = 24023;
    pub const G__a_phrase_of: u32 = 24024;
    pub const G__says_i: u32 = 24025;
    pub const G__for_the_person: u32 = 24026;
    pub const G_the_same_thing_underneath: u32 = 24027;
    pub const G_SEPARATOR: u32 = 24028;
    pub const G_ANY_SEPARATOR: u32 = 24029;
    pub const G__lead: u32 = 24030;
    pub const G_LEADS: u32 = 24031;
    pub const G_PATTERNS: u32 = 24032;
    pub const G_LEAD_WORDS: u32 = 24033;
    pub const G_COLON_LEADS: u32 = 24034;
    pub const G_ONE_WORD_LEAD: u32 = 24035;
    pub const G_unframed: u32 = 24036;
    pub const G__flat: u32 = 24037;
    pub const G_the_cause_said_again: u32 = 24038;
    pub const G__a_card_behind: u32 = 24039;
    pub const G__led_an_earlier_answer: u32 = 24040;
    pub const G__the_answer_in_hand: u32 = 24041;
    pub const G__short: u32 = 24042;
    pub const G__the_first_sentence: u32 = 24043;
    pub const G__carries_a_lead_in: u32 = 24044;
    pub const G_carries_a_lead_in: u32 = 24045;
    pub const G__times_on_the_screen: u32 = 24046;
    pub const G__said_earlier: u32 = 24047;
    pub const G__said_earlier_text: u32 = 24048;
    pub const G__names_something_the_answer_says: u32 = 24049;
    pub const G__returned_thing: u32 = 24050;
    pub const G__the_line_asks: u32 = 24051;
    pub const G__adds_nothing_the_answer_did_not_say: u32 = 24052;
    pub const G_AN_ASK: u32 = 24053;
    pub const G_FRAME_WORDS: u32 = 24054;
    pub const G__places: u32 = 24055;
    pub const G__as_a_name: u32 = 24056;
    pub const G__without_the_thing_in_front: u32 = 24057;
    pub const G__said_recently: u32 = 24058;
    pub const G_A_DETAIL: u32 = 24059;
    pub const G__says_it_came_back: u32 = 24060;
    pub const G_ANOTHER_ONE: u32 = 24061;
    pub const G_A_MONEY_ASK: u32 = 24062;
    pub const G_MONEY_SAID: u32 = 24063;
    pub const G_AN_AMOUNT: u32 = 24064;
    pub const G__a_figure_asked_that_the_answer_does_not_hold: u32 = 24065;
    pub const G__asks_for_a_detail: u32 = 24066;
    pub const G_A_REPORT: u32 = 24067;
    pub const G_A_STILL_GOING_ON: u32 = 24068;
    pub const G__a_report: u32 = 24069;
    pub const G_A_SCRIPT: u32 = 24070;
    pub const G__has_a_script: u32 = 24071;
    pub const G__the_line_that_got_it: u32 = 24072;
    pub const G__said_and_more: u32 = 24073;
    pub const G_FACT_RECALL: u32 = 24074;
    pub const G_SAID_BACK: u32 = 24075;
    pub const G_already_had: u32 = 24076;
    pub const G__as_said: u32 = 24077;
    pub const G__content_words_in_order: u32 = 24078;
    pub const G__RULED_OUT: u32 = 24079;
    pub const G__the_run_they_said_both_times: u32 = 24080;
    pub const G__the_same_question_asked_again: u32 = 24081;
    pub const G__the_subject_on_the_screen: u32 = 24082;
    pub const G__as_your: u32 = 24083;
    pub const G_replied: u32 = 24084;
    pub const G_instead: u32 = 24085;
    pub const G_a_thing_of_the_answer: u32 = 24086;
    pub const G__another_stand_down: u32 = 24087;
    pub const G__framed_as_a_repeat: u32 = 24088;
}


/// The longest run of `detail`'s own words that `answer` says, or "" for none.
///
/// A lead-in may only name a part of the answer the answer itself names. Two ways it went wrong
/// without that: a yes/no ask puts its verb at the end, so "would a scratching post help" named
/// "a scratching post help" and came back "Nothing different for a scratching post help I'm
/// afraid"; and "should i buy a bigger one" named "a bigger", which is a fragment rather than a
/// thing. The answer is the only dictionary this needs - it says "post" and never says "help" -
/// so nothing has to be kept up to date, and a detail the answer does say ("the biting") is
/// handed back whole.
///
/// The tail is dropped one word at a time, and a word that only points at one ("a", "the") never
/// ends the name: "Same for a: ..." is not a sentence.
pub fn the_name_the_answer_says(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_detail = a[1].clone();
    let mut v_card = a[2].clone();
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    let mut v_last = V::Undef;
    let mut v_whole = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_led = V::Undef;
    v_said = crate::memory::topics::words(&[rt::str(&{ let o1 = v_answer.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } })])?;
    if !rt::truthy(&v_said) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_words = rt::split(&rt::str(&{ let o2 = v_detail.clone(); if rt::truthy(&o2) { o2 } else { rt::k(K + 0 /*  */).clone() } }))?;
    'l3: loop {
        if !rt::truthy(&v_words) { break 'l3; }
        v_last = rt::lower(&rt::index(&v_words, &V::Int(-1))?)?;
        if (!rt::contains(&rt::g(n::G__NOT_THE_END), &v_last)? && (rt::contains(&v_said, &v_last)? || (rt::gt(&V::int(rt::len(&v_last)?), &V::Int(3))? && { let mut r4 = false;
        'g4: for x5 in rt::iter(&v_said)? {
        let v_word = x5;
        if rt::truthy(&rt::method(&v_word, "startswith", &[v_last.clone()], &[])?) { r4 = true; break 'g4; }
        }
r4 }))) {
            return Ok(rt::method(rt::k(K + 1 /*   */), "join", &[v_words.clone()], &[])?);
        }
        v_words = rt::slice(&v_words, &V::None, &V::Int(-1), &V::None)?;
    }
    v_whole = crate::memory::topics::words(&[rt::str(&{ let o6 = v_card.clone(); if rt::truthy(&o6) { o6 } else { rt::k(K + 0 /*  */).clone() } })])?;
    v_phrase = rt::split(&rt::str(&{ let o7 = v_detail.clone(); if rt::truthy(&o7) { o7 } else { rt::k(K + 0 /*  */).clone() } }))?;
    v_last = if rt::truthy(&v_phrase) { rt::lower(&rt::index(&v_phrase, &V::Int(-1))?)? } else { rt::k(K + 0 /*  */).clone() };
    v_led = V::Bool((rt::gt(&V::int(rt::len(&v_phrase)?), &V::Int(1))? && { let mut r10 = false;
    'g10: for x11 in rt::iter(&rt::slice(&v_phrase, &V::None, &V::Int(-1), &V::None)?)? {
    let v_word = x11;
    if rt::contains(&rt::g(n::G__NOT_THE_END), &rt::lower(&v_word)?)? { r10 = true; break 'g10; }
    }
r10 }));
    if (rt::truthy(&v_led) && !rt::contains(&rt::g(n::G__NOT_THE_END), &v_last)? && rt::contains(&v_whole, &v_last)?) {
        return Ok(rt::strip(&rt::str(&{ let o12 = v_detail.clone(); if rt::truthy(&o12) { o12 } else { rt::k(K + 0 /*  */).clone() } }))?);
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG_the_name_the_answer_says: rt::Sig = rt::Sig { name: "the_name_the_answer_says", params: &["answer", "detail", "card"], positional: 3, vararg: false, kwarg: false };

/// The person's own words for it as a phrase, and whether it can stand as a subject.
///
/// Returns `(kind, phrase)` where kind is "said" for a phrase that takes "is" ("Feeling empty"),
/// "clause" for a whole clause that does not ("Nothing interests you"), or None when the line is
/// not one of the shapes this frame can be built from. The pronouns are turned round, because the
/// phrase is the bot saying their own words back to them: "i feel empty" is "Feeling empty",
/// "nothing interests me" is "Nothing interests you".
///
/// The store hands the reader the chat's last lines joined ("i feel low, i feel empty"), so the
/// line is read clause by clause and the newest one that is a shape is the phrase: what the person
/// has just said is the word for it now.
pub fn as_a_phrase(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_whole = V::Undef;
    let mut v_clauses = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_made = V::Undef;
    if !rt::isa(&v_text, &[B::str]) {
        return Ok(V::None);
    }
    v_whole = self::_a_phrase_of(&[v_text.clone()])?;
    if rt::truthy(&v_whole) {
        return Ok(v_whole.clone());
    }
    v_clauses = V::list({ let mut l13: Vec<V> = Vec::new();
    for x14 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 2 /* [,;]|\\band\\b|\\bbut\\b|\\bso\\b */).clone(), v_text.clone()], &[])?)? {
    let v_part = x14;
    if !rt::truthy(&rt::strip(&v_part)?) { continue; }
    l13.push(v_part.clone());
    }
l13 });
    'l16: for x15 in rt::iter(&rt::b(B::reversed, &[if rt::gt(&V::int(rt::len(&v_clauses)?), &V::Int(1))? { rt::slice(&v_clauses, &V::Int(1), &V::None, &V::None)? } else { V::list(vec![]) }], &[])?)? {
        v_clause = x15;
        v_made = self::_a_phrase_of(&[v_clause.clone()])?;
        if rt::truthy(&v_made) {
            return Ok(v_made.clone());
        }
    }
    return Ok(V::None);
}
static SIG_as_a_phrase: rt::Sig = rt::Sig { name: "as_a_phrase", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// `as_a_phrase` for one clause of the line.
pub fn _a_phrase_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_found = V::Undef;
    let mut v_verb = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_turned = V::Undef;
    let mut v_words = V::Undef;
    if !rt::isa(&v_text, &[B::str]) {
        return Ok(V::None);
    }
    v_line = rt::strip(&rt::method(&rt::g(n::G_OPENING_FILLER), "sub", &[rt::k(K + 0 /*  */).clone(), rt::method(&rt::strip(&v_text)?, "rstrip", &[rt::k(K + 3 /* .!, */).clone()], &[])?], &[])?)?;
    if (!rt::truthy(&v_line) || rt::gt(&V::int(rt::len(&rt::split(&v_line)?)?), &rt::g(n::G_A_PHRASE))? || rt::contains(&v_line, rt::k(K + 4 /* ? */))?) {
        return Ok(V::None);
    }
    v_found = rt::method(&rt::g(n::G_NOTHING), "match", &[v_line.clone()], &[])?;
    if rt::truthy(&v_found) {
        v_verb = rt::lower(&rt::method(&v_found, "group", &[V::Int(1)], &[])?)?;
        if (rt::truthy(&rt::method(&v_verb, "endswith", &[rt::k(K + 5 /* s */).clone()], &[])?) && !rt::contains(rt::k(K + 6), &v_verb)?) {
            return Ok(V::tuple(vec![rt::k(K + 7 /* clause */).clone(), rt::add(&rt::add(rt::k(K + 8 /* Nothing  */), &v_verb)?, rt::k(K + 9 /*  you */))?]));
        }
        return Ok(V::None);
    }
    'l18: for x17 in rt::iter(&V::tuple(vec![rt::g(n::G_FEELING), rt::g(n::G_CANNOT)]))? {
        v_pattern = x17;
        v_found = rt::method(&v_pattern, "match", &[v_line.clone()], &[])?;
        if rt::truthy(&v_found) {
            v_rest = self::_for_the_person(&[rt::method(&v_found, "group", &[V::Int(1)], &[])?])?;
            if (!rt::truthy(&v_rest) || rt::gt(&V::int(rt::len(&rt::split(&v_rest)?)?), &rt::sub(&rt::g(n::G_A_PHRASE), &V::Int(1))?)?) {
                return Ok(V::None);
            }
            if (rt::contains(&v_rest, rt::k(K + 10 /* , */))? || rt::contains(&v_rest, rt::k(K + 11 /* ; */))? || rt::truthy(&self::_says_i(&[rt::method(&v_found, "group", &[V::Int(1)], &[])?])?)) {
                return Ok(V::None);
            }
            if rt::contains(rt::k(K + 12), &rt::lower(&rt::index(&rt::split(&v_rest)?, &V::Int(0))?)?)? {
                return Ok(V::None);
            }
            if rt::is(&v_pattern, &rt::g(n::G_CANNOT)) {
                return Ok(V::tuple(vec![rt::k(K + 13 /* said */).clone(), rt::add(rt::k(K + 14 /* Not being able to  */), &v_rest)?]));
            }
            return Ok(V::tuple(vec![rt::k(K + 13 /* said */).clone(), rt::add(rt::k(K + 15 /* Feeling  */), &v_rest)?]));
        }
    }
    v_found = rt::method(&rt::g(n::G_CLAUSE_ONLY), "match", &[v_line.clone()], &[])?;
    if rt::truthy(&v_found) {
        v_turned = self::_for_the_person(&[v_line.clone()])?;
        return Ok(V::tuple(vec![rt::k(K + 7 /* clause */).clone(), rt::add(&rt::method(&rt::slice(&v_turned, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_turned, &V::Int(1), &V::None, &V::None)?)?]));
    }
    v_found = rt::method(&rt::g(n::G_BEING), "match", &[v_line.clone()], &[])?;
    if rt::truthy(&v_found) {
        v_rest = self::_for_the_person(&[rt::method(&v_found, "group", &[V::Int(1)], &[])?])?;
        if rt::contains(&v_rest, rt::k(K + 10 /* , */))? {
            return Ok(V::None);
        }
        v_words = rt::split(&v_rest)?;
        if (!rt::truthy(&v_words) || rt::gt(&V::int(rt::len(&v_words)?), &V::Int(3))?) {
            return Ok(V::None);
        }
        if (rt::truthy(&rt::method(&rt::lower(&rt::index(&v_words, &V::Int(-1))?)?, "endswith", &[rt::k(K + 16 /* ing */).clone()], &[])?) || rt::contains(rt::k(K + 17), &rt::lower(&rt::index(&v_words, &V::Int(0))?)?)?) {
            return Ok(V::None);
        }
        if { let mut r19 = false;
        'g19: for x20 in rt::iter(&v_words)? {
        let v_word = x20;
        if rt::contains(rt::k(K + 18), &rt::lower(&v_word)?)? { r19 = true; break 'g19; }
        }
r19 } {
            return Ok(V::None);
        }
        return Ok(V::tuple(vec![rt::k(K + 13 /* said */).clone(), rt::add(rt::k(K + 19 /* Being  */), &v_rest)?]));
    }
    return Ok(V::None);
}
static SIG__a_phrase_of: rt::Sig = rt::Sig { name: "_a_phrase_of", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the words hold a first person still to turn, so they are more than one clause.
pub fn _says_i(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::Bool({ let mut r21 = false;
    'g21: for x22 in rt::iter(&rt::split(&rt::str(&{ let o23 = v_text.clone(); if rt::truthy(&o23) { o23 } else { rt::k(K + 0 /*  */).clone() } }))?)? {
    let v_word = x22;
    if rt::contains(&rt::g(n::G_FOR_THE_PERSON), &rt::lower(&rt::method(&v_word, "strip", &[rt::k(K + 20 /* !\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~ */).clone()], &[])?)?)? { r21 = true; break 'g21; }
    }
r21 }));
}
static SIG__says_i: rt::Sig = rt::Sig { name: "_says_i", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// `text` with the first person turned round: "my head is banging" -> "your head is banging".
pub fn _for_the_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_ending = V::Undef;
    let mut v_head = V::Undef;
    let mut v_turned = V::Undef;
    v_words = V::list(vec![]);
    'l26: for x24 in rt::iter(&rt::split(&rt::str(&{ let o25 = v_text.clone(); if rt::truthy(&o25) { o25 } else { rt::k(K + 0 /*  */).clone() } }))?)? {
        v_word = x24;
        v_bare = rt::lower(&rt::method(&v_word, "strip", &[rt::k(K + 20 /* !\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~ */).clone()], &[])?)?;
        v_ending = rt::slice(&v_word, &V::int(rt::len(&rt::method(&v_word, "rstrip", &[rt::k(K + 20 /* !\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~ */).clone()], &[])?)?), &V::None, &V::None)?;
        v_head = if rt::truthy(&v_ending) { rt::slice(&v_word, &V::None, &rt::sub(&V::int(rt::len(&v_word)?), &V::int(rt::len(&v_ending)?))?, &V::None)? } else { v_word.clone() };
        if rt::contains(&rt::g(n::G_FOR_THE_PERSON), &v_bare)? {
            v_turned = rt::index(&rt::g(n::G_FOR_THE_PERSON), &v_bare)?;
            if rt::truthy(&rt::method(&rt::slice(&v_word, &V::None, &V::Int(1), &V::None)?, "isupper", &[], &[])?) {
                v_turned = rt::method(&v_turned, "capitalize", &[], &[])?;
            }
            let _ = rt::method(&v_words, "append", &[rt::add(&v_turned, &v_ending)?], &[])?;
        } else {
            let _ = rt::method(&v_words, "append", &[v_word.clone()], &[])?;
        }
    }
    return Ok(rt::method(rt::k(K + 1 /*   */), "join", &[v_words.clone()], &[])?);
}
static SIG__for_the_person: rt::Sig = rt::Sig { name: "_for_the_person", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The answer behind the person's own word for it, once the frame has been said twice, or "".
///
/// `times` is how many times in a row the chat has had this answer, counted before this turn. One
/// lead-in saying the answer has not changed is right; the second one is about the bot, so from
/// then on the person's word takes its place. "" when the line is not a shape this frame can be
/// built from, which leaves the caller's own wording.
pub fn the_same_thing_underneath(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_reply = a[1].clone();
    let mut v_times = a[2].clone();
    let mut v_memory = a[3].clone();
    let mut v_made = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_said = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_turns = V::Undef;
    if (!rt::isa(&v_reply, &[B::str]) || !rt::truthy(&rt::strip(&v_reply)?) || !rt::truthy(&v_times) || rt::lt(&v_times, &V::Int(2))?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if (rt::truthy(&self::_carries_a_lead_in(&[self::_flat(&[v_reply.clone()])?])?) || rt::truthy(&self::unframed(&[v_reply.clone()])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_made = self::as_a_phrase(&[v_text.clone()])?;
    if !rt::truthy(&v_made) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    let w27 = v_made.clone();
    let u27 = rt::unpack(&w27, 2)?;
    v_kind = u27[0].clone();
    v_said = u27[1].clone();
    v_pool = if rt::eq_str(&v_kind, "said") { rt::g(n::G_UNDERNEATH_SAID) } else { rt::g(n::G_UNDERNEATH_CLAUSE) };
    v_turns = if rt::isa(&v_memory, &[B::dict]) { V::int(rt::len(&{ let o28 = rt::get(&v_memory, rt::k(K + 21 /* turns */))?; if rt::truthy(&o28) { o28 } else { V::list(vec![]) } })?) } else { v_times.clone() };
    return Ok(rt::method(&rt::index(&v_pool, &rt::rem(&v_turns, &V::int(rt::len(&v_pool)?))?)?, "format", &[], &[("said", v_said.clone()), ("reply", rt::strip(&v_reply)?)])?);
}
static SIG_the_same_thing_underneath: rt::Sig = rt::Sig { name: "the_same_thing_underneath", params: &["text", "reply", "times", "memory"], positional: 4, vararg: false, kwarg: false };

/// A pattern for the lead-in `frame` puts in front of its answer.
///
/// Anything in front of the answer is matched word for word, except the filled slots, which
/// stand for whatever was put in them. The separator is read as either the colon the frame is
/// written with or the dash it is written with when the answer holds a colon of its own: a
/// lead-in read only in its colon form stops its turn counting as a repeat, which is the fault
/// `_times_on_the_screen` was fixed for.
pub fn _lead(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_frame = a[0].clone();
    let mut v_head = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_stripped = V::Undef;
    v_head = rt::index(&rt::method(&rt::str(&v_frame), "split", &[rt::k(K + 22 /* {reply} */).clone()], &[])?, &V::Int(0))?;
    v_tail = rt::k(K + 0 /*  */).clone();
    v_stripped = rt::method(&rt::g(n::G_SEPARATOR), "sub", &[rt::k(K + 0 /*  */).clone(), rt::method(&v_head, "rstrip", &[], &[])?], &[])?;
    if !rt::eq(&v_stripped, &rt::method(&v_head, "rstrip", &[], &[])?) {
        let p29_0 = v_stripped.clone();
        let p29_1 = rt::g(n::G_ANY_SEPARATOR);
        v_head = p29_0;
        v_tail = p29_1;
    }
    return Ok(rt::b(B::re_compile, &[rt::add(&rt::add(rt::k(K + 23 /* ^ */), &rt::join(rt::k(K + 24 /* .+? */), { let mut l30: Vec<V> = Vec::new();
    for x31 in rt::iter(&rt::method(&rt::g(n::G_SLOT), "split", &[v_head.clone()], &[])?)? {
    let v_part = x31;
    l30.push(rt::b(B::re_escape, &[v_part.clone()], &[])?);
    }
l30 })?)?, &v_tail)?], &[])?);
}
static SIG__lead: rt::Sig = rt::Sig { name: "_lead", params: &["frame"], positional: 1, vararg: false, kwarg: false };

/// The answer under a repeat's lead-in, or None when the reply carries none.
pub fn unframed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_mine = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_match = V::Undef;
    v_mine = rt::str(&{ let o32 = v_reply.clone(); if rt::truthy(&o32) { o32 } else { rt::k(K + 0 /*  */).clone() } });
    'l34: for x33 in rt::iter(&rt::g(n::G_PATTERNS))? {
        v_pattern = x33;
        v_match = rt::method(&v_pattern, "match", &[v_mine.clone()], &[])?;
        if (rt::truthy(&v_match) && rt::truthy(&rt::strip(&rt::slice(&v_mine, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?)?)) {
            return Ok(rt::strip(&rt::slice(&v_mine, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?)?);
        }
    }
    return Ok(V::None);
}
static SIG_unframed: rt::Sig = rt::Sig { name: "unframed", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// A reply reduced to its words, so a repeat is a repeat whatever the punctuation.
pub fn _flat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::method(rt::k(K + 1 /*   */), "join", &[crate::memory::topics::words(&[{ let o35 = v_text.clone(); if rt::truthy(&o35) { o35 } else { rt::k(K + 0 /*  */).clone() } }])?], &[])?);
}
static SIG__flat: rt::Sig = rt::Sig { name: "_flat", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The sentence that names the cause, when the line asked why and the answer has one.
///
/// A card is written for the fix and keeps the reason in a sentence of its own at the end: "Pull
/// the hair and soap out of the trap first ... The reason is hair, soap and grease caught in the
/// trap and the bend." Asked the same why a second time, the short of an answer is its opening,
/// so the person who asked why was handed the steps again and the one sentence that answers them
/// was the part that got cut. A why line (``memory["understood"]["wants"] == "reason"``,
/// `bot/modules/intent.py`) is owed the cause whichever time it is asked, so the cause sentence is
/// what is kept - and only a sentence the card itself frames as its cause ("the reason is ...",
/// "the cause is ..."), which is the reading `bot/compose/why` already does for the bare why
/// line. A card that only explains in passing ("... is what stops the smell coming back") is left
/// to its opening: the opening of a card is still its answer.
pub fn the_cause_said_again(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_understood = V::Undef;
    let mut v_named = V::Undef;
    let mut v_said = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_at = V::Undef;
    let mut v_part = V::Undef;
    let mut v_found = V::Undef;
    let mut v_move = V::Undef;
    let _ = rt::import_from(crate::compose::ID, "why")?;
    v_understood = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 25 /* understood */))? } else { V::None };
    if (!rt::isa(&v_understood, &[B::dict]) || !rt::eq_str(&rt::get(&v_understood, rt::k(K + 27 /* wants */))?, "reason")) {
        return Ok(V::None);
    }
    v_named = rt::b(B::getattr_, &[V::Module(crate::compose::why::ID), rt::k(K + 28 /* NAMED_CAUSE */).clone(), V::None], &[])?;
    if rt::is_none(&v_named) {
        return Ok(V::None);
    }
    'l37: for x36 in rt::iter(&V::tuple(vec![v_reply.clone(), self::_the_answer_in_hand(&[v_reply.clone(), v_memory.clone()])?, self::_a_card_behind(&[v_memory.clone()])?]))? {
        v_said = x36;
        v_parts = V::list({ let mut l38: Vec<V> = Vec::new();
        for x39 in rt::iter(&crate::memory::quotes::sentences(&[v_said.clone(), rt::g(n::G_SENTENCE)])?)? {
        let v_part = x39;
        if !rt::truthy(&rt::strip(&v_part)?) { continue; }
        l38.push(rt::strip(&v_part)?);
        }
l38 });
        'l41: for x40 in rt::iter(&rt::b(B::enumerate, &[v_parts.clone()], &[])?)? {
            let w42 = x40;
            let u42 = rt::unpack(&w42, 2)?;
            v_at = u42[0].clone();
            v_part = u42[1].clone();
            v_found = rt::method(&v_named, "search", &[v_part.clone()], &[])?;
            if (!rt::truthy(&v_found) || rt::gt(&rt::method(&v_found, "start", &[], &[])?, &V::Int(2))? || rt::lt(&V::int(rt::len(&rt::split(&v_part)?)?), &V::Int(6))?) {
                continue 'l41;
            }
            if rt::eq(&v_at, &V::Int(0)) {
                if (rt::gt(&V::int(rt::len(&v_parts)?), &V::Int(1))? && rt::truthy(&self::_led_an_earlier_answer(&[v_part.clone(), v_memory.clone()])?)) {
                    return Ok(rt::method(rt::k(K + 1 /*   */), "join", &[rt::slice(&v_parts, &V::Int(1), &V::None, &V::None)?], &[])?);
                }
                return Ok(V::None);
            }
            v_move = V::list({ let mut l43: Vec<V> = Vec::new();
            for x44 in rt::iter(&rt::slice(&v_parts, &V::None, &v_at, &V::None)?)? {
            let v_other = x44;
            if !rt::truthy(&v_other) { continue; }
            l43.push(v_other.clone());
            }
l43 });
            if rt::truthy(&self::_led_an_earlier_answer(&[v_part.clone(), v_memory.clone()])?) {
                return Ok(if rt::gt(&V::int(rt::len(&v_parts)?), &V::Int(1))? { rt::method(rt::k(K + 1 /*   */), "join", &[rt::slice(&v_parts, &V::Int(1), &V::None, &V::None)?], &[])? } else { V::None });
            }
            return Ok(rt::add(&v_part, &if rt::truthy(&v_move) { rt::add(rt::k(K + 1 /*   */), &rt::index(&v_move, &V::Int(0))?)? } else { rt::k(K + 0 /*  */).clone() })?);
        }
    }
    return Ok(V::None);
}
static SIG_the_cause_said_again: rt::Sig = rt::Sig { name: "the_cause_said_again", params: &["reply", "memory"], positional: 2, vararg: false, kwarg: false };

/// The newest reply in this chat that carries a cause sentence of its own, or "".
///
/// "why does that happen" is asked two turns after the card as often as one ("... and then" in
/// between), and the answer they were given outright is still the answer: the last reply was the
/// steps of it and names no cause, so the card behind it is where the cause is.
pub fn _a_card_behind(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_named = V::Undef;
    let mut v_seen = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_part = V::Undef;
    let mut v_found = V::Undef;
    let _ = rt::import_from(crate::compose::ID, "why")?;
    v_named = rt::b(B::getattr_, &[V::Module(crate::compose::why::ID), rt::k(K + 28 /* NAMED_CAUSE */).clone(), V::None], &[])?;
    if (rt::is_none(&v_named) || !rt::isa(&v_memory, &[B::dict])) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_seen = V::Int(0);
    'l47: for x45 in rt::iter(&rt::b(B::reversed, &[rt::b(B::list, &[{ let o46 = rt::get(&v_memory, rt::k(K + 21 /* turns */))?; if rt::truthy(&o46) { o46 } else { rt::k(K + 29).clone() } }], &[])?], &[])?)? {
        v_turn = x45;
        if !(rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::get(&v_turn, rt::k(K + 30 /* bot */))?)) {
            continue 'l47;
        }
        v_said = rt::str(&rt::index(&v_turn, rt::k(K + 30 /* bot */))?);
        'l49: for x48 in rt::iter(&crate::memory::quotes::sentences(&[v_said.clone(), rt::g(n::G_SENTENCE)])?)? {
            v_part = x48;
            v_found = rt::method(&v_named, "search", &[rt::strip(&v_part)?], &[])?;
            if (rt::truthy(&v_found) && rt::le(&rt::method(&v_found, "start", &[], &[])?, &V::Int(2))? && rt::ge(&V::int(rt::len(&rt::split(&v_part)?)?), &V::Int(6))?) {
                return Ok(v_said.clone());
            }
        }
        let z50 = V::Int(1);
        rt::iadd(&mut v_seen, &z50)?;
        if rt::ge(&v_seen, &V::Int(3))? {
            break 'l47;
        }
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__a_card_behind: rt::Sig = rt::Sig { name: "_a_card_behind", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Whether a reply in this chat opened on this sentence, so it is not news a second time.
///
/// Two whys in a row ask for the same sentence twice, and the second one is owed something it has
/// not read - the rest of the card, which is where the answer's other sentences are. An answer
/// that only *mentions* the cause somewhere in the middle does not count: the person asking why
/// was given the steps, and the cause is still the part they were not given.
pub fn _led_an_earlier_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_turn = V::Undef;
    v_said = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o51 = v_sentence.clone(); if rt::truthy(&o51) { o51 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_said) || !rt::isa(&v_memory, &[B::dict])) {
        return Ok(V::Bool(false));
    }
    'l54: for x52 in rt::iter(&rt::b(B::reversed, &[rt::b(B::list, &[{ let o53 = rt::get(&v_memory, rt::k(K + 21 /* turns */))?; if rt::truthy(&o53) { o53 } else { rt::k(K + 29).clone() } }], &[])?], &[])?)? {
        v_turn = x52;
        if (rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::get(&v_turn, rt::k(K + 30 /* bot */))?)) {
            if rt::truthy(&rt::method(&rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&rt::index(&v_turn, rt::k(K + 30 /* bot */))?))?)?], &[])?, "startswith", &[v_said.clone()], &[])?) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__led_an_earlier_answer: rt::Sig = rt::Sig { name: "_led_an_earlier_answer", params: &["sentence", "memory"], positional: 2, vararg: false, kwarg: false };

/// The answer on the screen, when what this turn is building is the opening of it.
pub fn _the_answer_in_hand(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_mine = V::Undef;
    let mut v_seen = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    v_mine = rt::method(rt::k(K + 1 /*   */), "join", &[rt::slice(&rt::split(&rt::lower(&rt::str(&{ let o55 = v_reply.clone(); if rt::truthy(&o55) { o55 } else { rt::k(K + 0 /*  */).clone() } }))?)?, &V::None, &V::Int(8), &V::None)?], &[])?;
    if (rt::lt(&V::int(rt::len(&v_mine)?), &V::Int(25))? || !rt::isa(&v_memory, &[B::dict])) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_seen = V::Int(0);
    'l58: for x56 in rt::iter(&rt::b(B::reversed, &[rt::b(B::list, &[{ let o57 = rt::get(&v_memory, rt::k(K + 21 /* turns */))?; if rt::truthy(&o57) { o57 } else { rt::k(K + 29).clone() } }], &[])?], &[])?)? {
        v_turn = x56;
        if !(rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::get(&v_turn, rt::k(K + 30 /* bot */))?)) {
            continue 'l58;
        }
        v_said = rt::str(&rt::index(&v_turn, rt::k(K + 30 /* bot */))?);
        if rt::contains(&rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&v_said)?)?], &[])?, &v_mine)? {
            return Ok(v_said.clone());
        }
        let z59 = V::Int(1);
        rt::iadd(&mut v_seen, &z59)?;
        if rt::ge(&v_seen, &V::Int(3))? {
            break 'l58;
        }
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__the_answer_in_hand: rt::Sig = rt::Sig { name: "_the_answer_in_hand", params: &["reply", "memory"], positional: 2, vararg: false, kwarg: false };

/// The first sentence of an answer, or the first two when the first is only a lead-in.
///
/// Never stops inside a quotation: the words an answer hands over to say have full stops of
/// their own, and half a quotation is a broken answer rather than a short one (`quotes.closed`).
pub fn _short(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_cause = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_kept = V::Undef;
    v_cause = self::the_cause_said_again(&[v_reply.clone(), v_memory.clone()])?;
    if rt::truthy(&v_cause) {
        return Ok(v_cause.clone());
    }
    v_parts = crate::memory::quotes::sentences(&[v_reply.clone(), rt::g(n::G_SENTENCE)])?;
    if !rt::truthy(&v_parts) {
        return Ok(rt::str(&{ let o60 = v_reply.clone(); if rt::truthy(&o60) { o60 } else { rt::k(K + 0 /*  */).clone() } }));
    }
    if (rt::ge(&V::int(rt::len(&rt::split(&rt::index(&v_parts, &V::Int(0))?)?)?), &rt::g(n::G_SHORT))? || rt::eq(&V::int(rt::len(&v_parts)?), &V::Int(1))) {
        v_kept = rt::slice(&v_parts, &V::None, &V::Int(1), &V::None)?;
    } else {
        v_kept = rt::slice(&v_parts, &V::None, &V::Int(2), &V::None)?;
    }
    return Ok(crate::memory::quotes::closed(&[rt::join(rt::k(K + 1 /*   */), { let mut l61: Vec<V> = Vec::new();
    for x62 in rt::iter(&v_kept)? {
    let v_part = x62;
    l61.push(rt::strip(&v_part)?);
    }
l61 })?, rt::slice(&v_parts, &V::int(rt::len(&v_kept)?), &V::None, &V::None)?, v_reply.clone()])?);
}
static SIG__short: rt::Sig = rt::Sig { name: "_short", params: &["reply", "memory"], positional: 2, vararg: false, kwarg: false };

/// The sentence that carries the answer, so a return gives the move rather than the lot.
pub fn _the_first_sentence(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_cause = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_kept = V::Undef;
    v_cause = self::the_cause_said_again(&[v_reply.clone(), v_memory.clone()])?;
    if rt::truthy(&v_cause) {
        return Ok(v_cause.clone());
    }
    v_parts = crate::memory::quotes::sentences(&[v_reply.clone(), rt::g(n::G_SENTENCE)])?;
    if !rt::truthy(&v_parts) {
        return Ok(rt::str(&{ let o63 = v_reply.clone(); if rt::truthy(&o63) { o63 } else { rt::k(K + 0 /*  */).clone() } }));
    }
    v_kept = rt::slice(&v_parts, &V::None, &V::Int(1), &V::None)?;
    if (rt::lt(&V::int(rt::len(&rt::split(&rt::index(&v_parts, &V::Int(0))?)?)?), &V::Int(5))? && rt::gt(&V::int(rt::len(&v_parts)?), &V::Int(1))?) {
        v_kept = rt::slice(&v_parts, &V::None, &V::Int(2), &V::None)?;
    }
    return Ok(crate::memory::quotes::closed(&[rt::join(rt::k(K + 1 /*   */), { let mut l64: Vec<V> = Vec::new();
    for x65 in rt::iter(&v_kept)? {
    let v_part = x65;
    l64.push(rt::strip(&v_part)?);
    }
l64 })?, rt::slice(&v_parts, &V::int(rt::len(&v_kept)?), &V::None, &V::None)?, v_reply.clone()])?);
}
static SIG__the_first_sentence: rt::Sig = rt::Sig { name: "_the_first_sentence", params: &["reply", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the reply opens with a repeat's lead-in ("as i said: ...", "same as before: ...").
pub fn _carries_a_lead_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_mine = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_lead = V::Undef;
    v_said = rt::method(rt::k(K + 1 /*   */), "join", &[crate::memory::topics::words(&[v_mine.clone()])?], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    'l67: for x66 in rt::iter(&rt::add(&rt::b(B::tuple, &[rt::g(crate::memory::topics::n::G_REPEAT_LEADS)], &[])?, &rt::g(n::G_LEAD_WORDS))?)? {
        v_lead = x66;
        if rt::truthy(&rt::method(&v_said, "startswith", &[rt::add(&rt::method(rt::k(K + 1 /*   */), "join", &[v_lead.clone()], &[])?, rt::k(K + 1 /*   */))?], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    if (!rt::is_none(&rt::g(n::G_ONE_WORD_LEAD)) && rt::truthy(&rt::method(&rt::g(n::G_ONE_WORD_LEAD), "match", &[rt::method(&rt::str(&{ let o68 = v_mine.clone(); if rt::truthy(&o68) { o68 } else { rt::k(K + 0 /*  */).clone() } }), "lstrip", &[], &[])?], &[])?)) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG__carries_a_lead_in: rt::Sig = rt::Sig { name: "_carries_a_lead_in", params: &["mine"], positional: 1, vararg: false, kwarg: false };

/// True when the reply already opens with a lead-in, so a second one may not go in front.
///
/// The rule the frame readers keep to, "a lead-in is never stacked on another": an answer said
/// again twice over reads as a glitch - "Same as before: Same answer, and it covers this: Wash
/// the bin with hot soapy water" - and the outer lead says nothing the inner one did not.
pub fn carries_a_lead_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    return Ok(self::_carries_a_lead_in(&[rt::str(&{ let o69 = v_reply.clone(); if rt::truthy(&o69) { o69 } else { rt::k(K + 0 /*  */).clone() } })])?);
}
static SIG_carries_a_lead_in: rt::Sig = rt::Sig { name: "carries_a_lead_in", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// How many turns in a row already said this reply, word for word or under a lead-in.
///
/// A repeat that was already framed still counts as a repeat. It did not before: the screen then
/// held "Same answer, and it covers this: The ambulance is on its way...", which is not the
/// paragraph word for word, so the count started again from nothing on every turn and the same
/// lead-in was picked every time - `AGAIN` holds three leads so a person who hears an answer a
/// third time gets "Nothing new to add on it", and they got "Same answer, and it covers this"
/// three turns running instead. The body under a lead is the short of the answer, so a run of
/// framed turns is counted by the answer starting with that short.
pub fn _times_on_the_screen(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_mine = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_times = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_body = V::Undef;
    v_turns = rt::get(&v_memory, rt::k(K + 21 /* turns */))?;
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(V::Int(0));
    }
    v_times = V::Int(0);
    'l71: for x70 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_turn = x70;
        if !rt::isa(&v_turn, &[B::dict]) {
            break 'l71;
        }
        v_said = rt::get(&v_turn, rt::k(K + 30 /* bot */))?;
        if !rt::eq(&self::_flat(&[v_said.clone()])?, &v_mine) {
            v_body = self::_flat(&[{ let o72 = self::unframed(&[v_said.clone()])?; if rt::truthy(&o72) { o72 } else { rt::k(K + 0 /*  */).clone() } }])?;
            if (!rt::truthy(&v_body) || !rt::truthy(&rt::method(&v_mine, "startswith", &[v_body.clone()], &[])?)) {
                break 'l71;
            }
        }
        let z73 = V::Int(1);
        rt::iadd(&mut v_times, &z73)?;
    }
    return Ok(v_times.clone());
}
static SIG__times_on_the_screen: rt::Sig = rt::Sig { name: "_times_on_the_screen", params: &["mine", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when this answer was already given somewhere earlier in the conversation.
///
/// Only a paragraph is counted, because a paragraph is what reads as a machine when it comes
/// back word for word: a short fact ("On Tuesday.", "You're Sam.") said again on a later turn
/// is the answer, not a repeat - people ask about the same fact twice and want the fact. The
/// turn just before is left to `_times_on_the_screen` above, which numbers its lead-ins; this is
/// for the answer the chat has moved on from and come back to.
pub fn _said_earlier(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_mine = a[0].clone();
    let mut v_memory = a[1].clone();
    return Ok(V::Bool(!rt::eq_str(&self::_said_earlier_text(&[v_mine.clone(), v_memory.clone()])?, "")));
}
static SIG__said_earlier: rt::Sig = rt::Sig { name: "_said_earlier", params: &["mine", "memory"], positional: 2, vararg: false, kwarg: false };

/// The bot turn that already says this answer, or "" when the conversation has not had it.
pub fn _said_earlier_text(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_mine = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    if rt::le(&V::int(rt::len(&rt::split(&v_mine)?)?), &rt::g(n::G_SHORT))? {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_turns = rt::get(&v_memory, rt::k(K + 21 /* turns */))?;
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    'l75: for x74 in rt::iter(&v_turns)? {
        v_turn = x74;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l75;
        }
        v_said = self::_flat(&[rt::get(&v_turn, rt::k(K + 30 /* bot */))?])?;
        if rt::eq(&v_said, &v_mine) {
            return Ok(v_said.clone());
        }
        if rt::truthy(&rt::method(&v_said, "startswith", &[rt::add(&v_mine, rt::k(K + 1 /*   */))?], &[])?) {
            return Ok(v_said.clone());
        }
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__said_earlier_text: rt::Sig = rt::Sig { name: "_said_earlier_text", params: &["mine", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the line names a thing this answer is about.
///
/// A word of the answer's own, in the line, and not a word every line has: "its a wheelie
/// bin" shares "bin" with the answer that says what to do with one. A line about something
/// else shares none of them, so the paragraph coming back on it stays the misreading it is and
/// gets no lead-in claiming it still applies.
///
/// A word that names nothing is not a thing the line is about, which is what `ASK_ONLY` is
/// for: "what should i do first" shares "first" with the boiler answer ("you want the pump to
/// run on for a minute first") and nothing else, and framing the answer on that word alone took
/// the turn off the composer's own short of it ("Start with this: Turn the boiler off at the
/// wall switch").
pub fn _names_something_the_answer_says(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_mine = a[1].clone();
    let mut v_said = V::Undef;
    v_said = V::set({ let mut t76 = rt::Set::default();
    for x77 in rt::iter(&crate::memory::topics::words(&[rt::str(&{ let o78 = v_text.clone(); if rt::truthy(&o78) { o78 } else { rt::k(K + 0 /*  */).clone() } })])?)? {
    let v_word = x77;
    if !(rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))? && !rt::contains(&rt::g(crate::memory::topics::n::G_STOPWORDS), &v_word)? && !rt::contains(&rt::g(crate::memory::topics::n::G_ASK_ONLY), &v_word)?) { continue; }
    let y76 = v_word.clone();
    rt::set_put(&mut t76, y76)?;
    }
t76 });
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::meets(&v_said, &rt::b(B::set, &[rt::split(&v_mine)?], &[])?)?));
}
static SIG__names_something_the_answer_says: rt::Sig = rt::Sig { name: "_names_something_the_answer_says", params: &["text", "mine"], positional: 2, vararg: false, kwarg: false };

/// The thing the person went back to on this turn, when the line names it: "the tap".
///
/// Read only for the lead-in of a reply already given: the store marks the return itself, so
/// this asks it rather than reading the line for opener words. The thing has to be said in the
/// line ("back to the tap, what tools do i need") so "back to it" - which names nothing - is
/// not given the lead, and a short thing only, because a lead carrying a whole clause is longer
/// than the answer it frames.
pub fn _returned_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_record = V::Undef;
    let mut v_thing = V::Undef;
    v_record = crate::memory::topics::resumed(&[v_memory.clone()])?;
    if !rt::isa(&v_record, &[B::dict]) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_thing = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o79 = rt::get(&v_record, rt::k(K + 31 /* asked */))?; if rt::truthy(&o79) { o79 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_thing) || rt::gt(&V::int(rt::len(&rt::split(&v_thing)?)?), &V::Int(4))?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if !rt::contains(&self::_flat(&[v_text.clone()])?, &v_thing)? {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(v_thing.clone());
}
static SIG__returned_thing: rt::Sig = rt::Sig { name: "_returned_thing", params: &["memory", "text"], positional: 2, vararg: false, kwarg: false };

/// Whether the line asks something, read the way the store read the return.
///
/// "back to lisbon" names a place and asks nothing: the person has said where they want to be and
/// not yet what they want, and the answer to that is a question back, not the paragraph from the
/// top of the chat. The store reads the return itself and says whether the line asks, so this asks
/// it rather than reading the words for question marks - the line the answer sees may have been
/// rewritten with a lead of its own ("what about back to lisbon"), and that is the rewrite's ask.
pub fn _the_line_asks(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_record = V::Undef;
    let mut v_said = V::Undef;
    v_record = crate::memory::topics::resumed(&[v_memory.clone()])?;
    if (rt::isa(&v_record, &[B::dict]) && !rt::is_none(&rt::get(&v_record, rt::k(K + 32 /* asks */))?)) {
        return Ok(V::Bool(rt::truthy(&rt::get(&v_record, rt::k(K + 32 /* asks */))?)));
    }
    v_said = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 25 /* understood */))? } else { V::None };
    if rt::isa(&v_said, &[B::dict]) {
        return Ok(V::Bool((rt::eq_str(&rt::get(&v_said, rt::k(K + 34 /* kind */))?, "question") || rt::truthy(&rt::get(&v_said, rt::k(K + 32 /* asks */))?))));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_AN_ASK), "search", &[self::_flat(&[v_text.clone()])?], &[])?)));
}
static SIG__the_line_asks: rt::Sig = rt::Sig { name: "_the_line_asks", params: &["memory", "text"], positional: 2, vararg: false, kwarg: false };

/// Whether the return asks again for the answer, rather than asking something it covers.
///
/// The answer to a return may already have a part that answers what the line adds. "back to the
/// guitar, should i get lessons or an app" comes back to a paragraph that ends "an app is fine for
/// a month; six lessons after that fix your hands" - the words the line adds are in the answer, so
/// the part of it that answers them is the reply, and a lead saying the whole paragraph again is
/// the wrong answer under a claim that it is the same one. The words that decide this are the
/// ones the line adds over the return itself: the thing it named and the grammar of the line come
/// out, and every word left that the answer does not say is what makes this a new ask.
pub fn _adds_nothing_the_answer_did_not_say(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_said = a[2].clone();
    let mut v_memory = a[3].clone();
    let mut v_said_as_typed = V::Undef;
    let mut v_typed = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_added = V::Undef;
    if !rt::truthy(&self::_the_line_asks(&[v_memory.clone(), v_text.clone()])?) {
        return Ok(V::Bool(false));
    }
    v_said_as_typed = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 25 /* understood */))? } else { V::None };
    v_typed = if rt::isa(&v_said_as_typed, &[B::dict]) { rt::get(&v_said_as_typed, rt::k(K + 35 /* text */))? } else { V::None };
    v_asked = self::_flat(&[if (rt::isa(&v_typed, &[B::str]) && rt::truthy(&rt::strip(&v_typed)?)) { v_typed.clone() } else { v_text.clone() }])?;
    v_thing = rt::b(B::set, &[rt::split(&rt::lower(&rt::str(&{ let o80 = v_thing.clone(); if rt::truthy(&o80) { o80 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    v_added = V::set({ let mut t81 = rt::Set::default();
    for x82 in rt::iter(&rt::split(&v_asked)?)? {
    let v_word = x82;
    if !(rt::truthy(&rt::method(&v_word, "isalpha", &[], &[])?) && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))? && !rt::contains(&rt::g(n::G_FRAME_WORDS), &v_word)? && !rt::contains(&v_thing, &v_word)? && !rt::contains(&rt::g(crate::understanding::lexicon::n::G_CORE_WORDS), &v_word)?) { continue; }
    let y81 = v_word.clone();
    rt::set_put(&mut t81, y81)?;
    }
t81 });
    return Ok(V::Bool(!rt::meets(&v_added, &rt::b(B::set, &[rt::split(&self::_flat(&[v_said.clone()])?)?], &[])?)?));
}
static SIG__adds_nothing_the_answer_did_not_say: rt::Sig = rt::Sig { name: "_adds_nothing_the_answer_did_not_say", params: &["thing", "text", "said", "memory"], positional: 4, vararg: false, kwarg: false };

/// The place names the vocabulary knows, so a lead can write one the way a name is written.
pub fn _places(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let r83: Result<(), rt::Exc> = 't83: {
        let _ = rt::tr!('t83, rt::import_from(crate::understanding::topics::ID, "PLACES"));
        Ok(())
    };
    if let Err(e83) = r83 {
        if e83.is(&[rt::Kind::ImportError]) {
            return Ok(rt::b(B::frozenset, &[], &[])?);
        } else
        {
        return Err(e83);
        }
    }
    return Ok(rt::g(crate::understanding::topics::n::G_PLACES));
}
static SIG__places: rt::Sig = rt::Sig { name: "_places", params: &[], positional: 0, vararg: false, kwarg: false };

/// The thing with a place in it written as a name: "lisbon" -> "Lisbon", "new york" -> "New York".
///
/// The line the lead is built from has been flattened to lowercase, so "Back to lisbon" would put
/// the place in lower case next to an answer that writes "Alfama" and "Belem". Only words in the
/// vocabulary of places are touched, so "my knee" and "the tap" stay as they are, and the words
/// an ordinary thing is made of are left alone.
pub fn _as_a_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_places = V::Undef;
    v_places = self::_places(&[])?;
    return Ok(rt::join(rt::k(K + 1 /*   */), { let mut l84: Vec<V> = Vec::new();
    for x85 in rt::iter(&rt::split(&rt::str(&{ let o86 = v_thing.clone(); if rt::truthy(&o86) { o86 } else { rt::k(K + 0 /*  */).clone() } }))?)? {
    let v_word = x85;
    l84.push(if rt::contains(&v_places, &v_word)? { rt::add(&rt::method(&rt::slice(&v_word, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_word, &V::Int(1), &V::None, &V::None)?)? } else { v_word.clone() });
    }
l84 })?);
}
static SIG__as_a_name: rt::Sig = rt::Sig { name: "_as_a_name", params: &["thing"], positional: 1, vararg: false, kwarg: false };

/// The short of the answer with a phrase naming the thing taken off the front.
///
/// "In Rome: the Colosseum with a timed ticket, ..." under a lead that already says "Back to
/// rome" says the place twice before the answer starts. The phrase comes off, and only when it
/// names the same thing the lead does, so "For a deposit, aim for 10%" keeps its own words.
pub fn _without_the_thing_in_front(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_short = a[0].clone();
    let mut v_thing = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_found = V::Undef;
    let mut v_rest = V::Undef;
    v_said = rt::strip(&rt::str(&{ let o87 = v_short.clone(); if rt::truthy(&o87) { o87 } else { rt::k(K + 0 /*  */).clone() } }))?;
    'l89: for x88 in rt::iter(rt::k(K + 36))? {
        v_pattern = x88;
        v_found = rt::b(B::re_match, &[rt::rem(&v_pattern, &rt::b(B::re_escape, &[rt::lower(&rt::str(&{ let o90 = v_thing.clone(); if rt::truthy(&o90) { o90 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?)?, v_said.clone(), V::Int(2)], &[])?;
        if (rt::truthy(&v_found) && rt::truthy(&rt::slice(&v_said, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?)) {
            v_rest = rt::slice(&v_said, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?;
            return Ok(rt::add(&rt::method(&rt::index(&v_rest, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_rest, &V::Int(1), &V::None, &V::None)?)?);
        }
    }
    return Ok(v_said.clone());
}
static SIG__without_the_thing_in_front: rt::Sig = rt::Sig { name: "_without_the_thing_in_front", params: &["short", "thing"], positional: 2, vararg: false, kwarg: false };

/// 1 when this reply is among the last few bot turns word for word, turns between or not.
///
/// Only a run of the same reply was counted, so one answer in between made this one new again:
/// "i have an exam next week" / "how do i use a slow cooker" / "i havent revised" set the whole
/// study plan out again word for word, a turn after the person read it, with no lead-in at all.
/// The answer is still on their screen; what came between was an answer to something else.
pub fn _said_recently(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_mine = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_look = a[2].clone();
    let mut v_turns = V::Undef;
    let mut v_said = V::Undef;
    v_turns = rt::get(&v_memory, rt::k(K + 21 /* turns */))?;
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(V::Int(0));
    }
    v_said = V::list({ let mut l91: Vec<V> = Vec::new();
    for x92 in { let mut l93: Vec<V> = Vec::new();
    for x94 in rt::iter(&v_turns)? {
    let v_turn = x94;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l93.push(self::_flat(&[rt::get(&v_turn, rt::k(K + 30 /* bot */))?])?);
    }
l93 }.into_iter() {
    let v_one = x92;
    if !rt::truthy(&v_one) { continue; }
    l91.push(v_one.clone());
    }
l91 });
    return Ok(if rt::contains(&rt::slice(&v_said, &rt::neg(&v_look)?, &V::None, &V::None)?, &v_mine)? { V::Int(1) } else { V::Int(0) });
}
static SIG__said_recently: rt::Sig = rt::Sig { name: "_said_recently", params: &["mine", "memory", "look"], positional: 3, vararg: false, kwarg: false };

/// Whether the line reports the thing the last answer was about coming back.
///
/// "my back is sore again" after "my back is sore", "and the rota changed again this morning",
/// "its dropped again" in a boiler chat. `bot/memory/returned` holds the one reading of it; this
/// asks there so the frame and the return rules cannot disagree.
pub fn _says_it_came_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_says = V::Undef;
    let r95: Result<(), rt::Exc> = 't95: {
        let _ = rt::tr!('t95, rt::import_from(crate::memory::ID, "returned"));
        Ok(())
    };
    if let Err(e95) = r95 {
        {
            return Ok(V::Bool(false));
        }
    }
    v_says = rt::b(B::getattr_, &[V::Module(crate::memory::returned::ID), rt::k(K + 37 /* says_it_happened_again */).clone(), V::None], &[])?;
    return Ok(V::Bool((rt::truthy(&v_says) && rt::truthy(&rt::call(&v_says.clone(), &[v_text.clone()], &[])?))));
}
static SIG__says_it_came_back: rt::Sig = rt::Sig { name: "_says_it_came_back", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether the line asks for an amount of money and the reply holds no amount.
///
/// "how much do i owe on the card" after "should i clear the card first" was framed as the card's
/// answer come round again - "Same answer, and it covers this: Pay more than the minimum ..." -
/// when the chat had the figure said out ("You said 2000") and the card holds none of it. A frame
/// claims to cover the line, so it may not answer a money question with money-less prose. Read
/// here, before the frame is built, because both callers would otherwise serve it.
pub fn _a_figure_asked_that_the_answer_does_not_hold(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_reply = a[1].clone();
    let mut v_line = V::Undef;
    v_line = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::str(&{ let o96 = v_text.clone(); if rt::truthy(&o96) { o96 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    if (!rt::truthy(&v_line) || !rt::truthy(&rt::method(&rt::g(n::G_A_MONEY_ASK), "search", &[v_line.clone()], &[])?) || !rt::truthy(&rt::method(&rt::g(n::G_MONEY_SAID), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_AN_AMOUNT), "search", &[rt::str(&{ let o97 = v_reply.clone(); if rt::truthy(&o97) { o97 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)));
}
static SIG__a_figure_asked_that_the_answer_does_not_hold: rt::Sig = rt::Sig { name: "_a_figure_asked_that_the_answer_does_not_hold", params: &["text", "reply"], positional: 2, vararg: false, kwarg: false };

/// True when the line asks for a time, an amount or a count.
pub fn _asks_for_a_detail(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_DETAIL), "search", &[rt::str(&{ let o98 = v_text.clone(); if rt::truthy(&o98) { o98 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)));
}
static SIG__asks_for_a_detail: rt::Sig = rt::Sig { name: "_asks_for_a_detail", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line tells the bot something about the person rather than asking for a part.
///
/// A report that the chat has not heard is new information, and the paragraph that came back on a
/// shared word is a misreading. A line that says the *same* trouble is still going on is not new
/// information: it is the subject of the answer already on the screen, and standing aside there
/// prints that answer word for word a second time.
pub fn _a_report(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    v_line = rt::str(&{ let o99 = v_text.clone(); if rt::truthy(&o99) { o99 } else { rt::k(K + 0 /*  */).clone() } });
    if (!rt::truthy(&v_line) || !rt::truthy(&rt::method(&rt::g(n::G_A_REPORT), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_AN_ASK), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_A_STILL_GOING_ON), "search", &[v_line.clone()], &[])?)));
}
static SIG__a_report: rt::Sig = rt::Sig { name: "_a_report", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether the answer holds a sentence in quotes, which is the thing a wording ask wants.
pub fn _has_a_script(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_SCRIPT), "search", &[rt::str(&{ let o100 = v_reply.clone(); if rt::truthy(&o100) { o100 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)));
}
static SIG__has_a_script: rt::Sig = rt::Sig { name: "_has_a_script", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// The line the answer `mine` was given to, among the last few turns, or "".
pub fn _the_line_that_got_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_mine = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_look = a[2].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    v_turns = rt::get(&v_memory, rt::k(K + 21 /* turns */))?;
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    'l102: for x101 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_turns, &rt::neg(&v_look)?, &V::None, &V::None)?], &[])?)? {
        v_turn = x101;
        if (rt::isa(&v_turn, &[B::dict]) && rt::eq(&self::_flat(&[rt::get(&v_turn, rt::k(K + 30 /* bot */))?])?, &v_mine)) {
            return Ok(rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::str(&{ let o103 = rt::get(&v_turn, rt::k(K + 38 /* user */))?; if rt::truthy(&o103) { o103 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?);
        }
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__the_line_that_got_it: rt::Sig = rt::Sig { name: "_the_line_that_got_it", params: &["mine", "memory", "look"], positional: 3, vararg: false, kwarg: false };

/// True when the bot's last line was this reply and then a question of its own.
///
/// A reply the bot went on from is still on the screen: "You have an exam on friday. How are
/// you feeling about it?" is the fact plus a question the bot put there itself, and the fact
/// said back on its own is the same answer, not a new one. Only the whole reply counts here -
/// the short form is left to the exact match above, so a longer line is not mistaken for the
/// short of itself already given.
///
/// A line that starts with the answer is not the answer: "You don't eat meat, good to know -
/// I'll plan around it." opens with the sentence the store would say and then talks about the
/// greeting, so the question is what separates the two. The bot's own follow-up question means
/// it went on from the answer; anything else means it only said the answer was news. The line
/// ends in that question, so it is the end of the line that says which of the two it was.
pub fn _said_and_more(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_mine = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_raw = V::Undef;
    let mut v_said = V::Undef;
    v_turns = rt::get(&v_memory, rt::k(K + 21 /* turns */))?;
    if (!rt::truthy(&v_mine) || !rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(V::Bool(false));
    }
    v_last = if rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict]) { rt::index(&v_turns, &V::Int(-1))? } else { V::dict(rt::Dict::default()) };
    v_raw = rt::strip(&rt::str(&{ let o105 = rt::get(&v_last, rt::k(K + 30 /* bot */))?; if rt::truthy(&o105) { o105 } else { rt::k(K + 0 /*  */).clone() } }))?;
    v_said = self::_flat(&[v_raw.clone()])?;
    if (!rt::truthy(&v_said) || !rt::truthy(&rt::method(&v_said, "startswith", &[rt::add(&v_mine, rt::k(K + 1 /*   */))?], &[])?) || !rt::truthy(&rt::method(&v_raw, "endswith", &[rt::k(K + 4 /* ? */).clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__said_and_more: rt::Sig = rt::Sig { name: "_said_and_more", params: &["mine", "memory"], positional: 2, vararg: false, kwarg: false };

/// The reply behind a lead-in that says the chat has had this answer, or None.
///
/// `instead` frames an answer for a line that *returns* to the thing it is about, and it needs
/// the thing the person came back to, because that lead reads "Back to the tap: ...". A line that
/// asks the same thing again without naming a return is not that: `is that dangerous` about a
/// boiler the chat answered two turns before is the question again, and the paragraph that
/// answers it is already on the screen. Standing down there hands the turn to a vaguer line
/// (`Worth doing rather than worrying about`), so the answer goes back whole behind the plain
/// lead for a repeat - and only a paragraph, because a short fact said again is the answer.
pub fn already_had(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_mine = V::Undef;
    v_mine = self::_flat(&[v_reply.clone()])?;
    if (!rt::truthy(&v_mine) || !rt::isa(&v_memory, &[B::dict])) {
        return Ok(V::None);
    }
    if (rt::truthy(&self::_carries_a_lead_in(&[v_mine.clone()])?) || rt::le(&V::int(rt::len(&rt::split(&v_mine)?)?), &rt::g(n::G_SHORT))?) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::_said_earlier(&[v_mine.clone(), v_memory.clone()])?) {
        return Ok(V::None);
    }
    return Ok(rt::method(&rt::index(&rt::g(n::G_AGAIN), &V::Int(0))?, "format", &[], &[("reply", rt::strip(&rt::str(&{ let o106 = v_reply.clone(); if rt::truthy(&o106) { o106 } else { rt::k(K + 0 /*  */).clone() } }))?)])?);
}
static SIG_already_had: rt::Sig = rt::Sig { name: "already_had", params: &["reply", "memory"], positional: 2, vararg: false, kwarg: false };

/// The content words of a line in the person's own spelling, in the order they said them.
pub fn _as_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_seen = V::Undef;
    let mut v_word = V::Undef;
    v_seen = V::list(vec![]);
    'l109: for x107 in rt::iter(&crate::memory::topics::words(&[rt::str(&{ let o108 = v_text.clone(); if rt::truthy(&o108) { o108 } else { rt::k(K + 0 /*  */).clone() } })])?)? {
        v_word = x107;
        if (rt::gt(&V::int(rt::len(&rt::method(&v_word, "rstrip", &[rt::k(K + 5 /* s */).clone()], &[])?)?), &V::Int(2))? && !rt::contains(&rt::g(crate::memory::topics::n::G_STOPWORDS), &v_word)? && !rt::contains(&rt::g(crate::memory::topics::n::G_ASK_ONLY), &v_word)?) {
            if !rt::contains(&v_seen, &v_word)? {
                let _ = rt::method(&v_seen, "append", &[v_word.clone()], &[])?;
            }
        }
    }
    return Ok(v_seen.clone());
}
static SIG__as_said: rt::Sig = rt::Sig { name: "_as_said", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The content words of a line as the matcher compares them, in the order they were said.
///
/// The words are cut to a stem (`rstrip("s")`) so "sandwiches" and "sandwich" compare equal. A stem
/// is for comparing only: what goes back on the screen is the person's own spelling, because
/// "packed lunch idea sandwiche" is not a phrase anybody wrote.
pub fn _content_words_in_order(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::list({ let mut l110: Vec<V> = Vec::new();
    for x111 in rt::iter(&self::_as_said(&[v_text.clone()])?)? {
    let v_word = x111;
    l110.push({ let o112 = rt::method(&v_word, "rstrip", &[rt::k(K + 5 /* s */).clone()], &[])?; if rt::truthy(&o112) { o112 } else { v_word.clone() } });
    }
l110 }));
}
static SIG__content_words_in_order: rt::Sig = rt::Sig { name: "_content_words_in_order", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The longest run of the line's own words that the earlier line used too, as they said it.
///
/// A run is words that stood next to each other in this line ("packed lunch ideas" in "packed
/// lunch ideas no sandwiches"). A joining word ("or", "and") is nobody's topic and neither starts
/// nor ends a run; a word the earlier line did not use ends one; and a rule-out ends the reading
/// altogether, so the thing the person said they did not want is never the thing the lead names.
/// One word is not a topic to say back, so a single word returns "" and the caller falls back to
/// the subject on the screen.
pub fn _the_run_they_said_both_times(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_earlier = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_stop = V::Undef;
    let mut v_best = V::Undef;
    let mut v_run = V::Undef;
    let mut v_word = V::Undef;
    v_said = rt::str(&{ let o113 = v_text.clone(); if rt::truthy(&o113) { o113 } else { rt::k(K + 0 /*  */).clone() } });
    v_stop = rt::method(&rt::g(n::G__RULED_OUT), "search", &[v_said.clone()], &[])?;
    if rt::truthy(&v_stop) {
        v_said = rt::slice(&v_said, &V::None, &rt::method(&v_stop, "start", &[], &[])?, &V::None)?;
    }
    let p114_0 = V::list(vec![]);
    let p114_1 = V::list(vec![]);
    v_best = p114_0;
    v_run = p114_1;
    'l116: for x115 in rt::iter(&crate::memory::topics::words(&[v_said.clone()])?)? {
        v_word = x115;
        if rt::contains(&v_earlier, &{ let o117 = rt::method(&v_word, "rstrip", &[rt::k(K + 5 /* s */).clone()], &[])?; if rt::truthy(&o117) { o117 } else { v_word.clone() } })? {
            if !rt::contains(&v_run, &v_word)? {
                let _ = rt::method(&v_run, "append", &[v_word.clone()], &[])?;
            }
            if rt::gt(&V::int(rt::len(&v_run)?), &V::int(rt::len(&v_best)?))? {
                v_best = rt::b(B::list, &[v_run.clone()], &[])?;
            }
        } else {
            if (rt::gt(&V::int(rt::len(&rt::method(&v_word, "rstrip", &[rt::k(K + 5 /* s */).clone()], &[])?)?), &V::Int(2))? && !rt::contains(&rt::g(crate::memory::topics::n::G_STOPWORDS), &v_word)? && !rt::contains(&rt::g(crate::memory::topics::n::G_ASK_ONLY), &v_word)?) {
                v_run = V::list(vec![]);
            }
        }
    }
    return Ok(if rt::gt(&V::int(rt::len(&v_best)?), &V::Int(1))? { rt::method(rt::k(K + 1 /*   */), "join", &[v_best.clone()], &[])? } else { rt::k(K + 0 /*  */).clone() });
}
static SIG__the_run_they_said_both_times: rt::Sig = rt::Sig { name: "_the_run_they_said_both_times", params: &["text", "earlier"], positional: 2, vararg: false, kwarg: false };

/// The thing the line asks about again, when an earlier turn asked the same question.
///
/// Only a near-verbatim second ask counts ("is heat or ice better" / "so is heat or ice better
/// then"): a line that adds a detail the old answer never mentioned is a new question, and its
/// old answer coming back is a misreading rather than a return.
pub fn _the_same_question_asked_again(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_mine = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_asked = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_earlier = V::Undef;
    v_asked = rt::b(B::set, &[self::_content_words_in_order(&[v_text.clone()])?], &[])?;
    if rt::lt(&V::int(rt::len(&v_asked)?), &V::Int(2))? {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 21 /* turns */))? } else { V::None };
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    'l119: for x118 in rt::iter(&v_turns)? {
        v_turn = x118;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l119;
        }
        v_said = self::_flat(&[rt::get(&v_turn, rt::k(K + 30 /* bot */))?])?;
        if (!rt::eq(&v_said, &v_mine) && !rt::truthy(&rt::method(&v_said, "startswith", &[rt::add(&v_mine, rt::k(K + 1 /*   */))?], &[])?)) {
            continue 'l119;
        }
        v_earlier = rt::b(B::set, &[self::_content_words_in_order(&[rt::get(&v_turn, rt::k(K + 38 /* user */))?])?], &[])?;
        if rt::lt(&V::int(rt::len(&v_earlier)?), &V::Int(2))? {
            continue 'l119;
        }
        if rt::lt(&rt::mul(&V::int(rt::len(&rt::bit_and(&v_asked, &v_earlier)?)?), &V::Int(4))?, &rt::mul(&V::int(rt::len(&rt::bit_or(&v_asked, &v_earlier)?)?), &V::Int(3))?)? {
            continue 'l119;
        }
        return Ok(self::_the_run_they_said_both_times(&[v_text.clone(), v_earlier.clone()])?);
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__the_same_question_asked_again: rt::Sig = rt::Sig { name: "_the_same_question_asked_again", params: &["mine", "text", "memory"], positional: 3, vararg: false, kwarg: false };

/// The subject the conversation is on, in the person's words ("my back"), or "".
///
/// A return on the turn before ("right, back to my back") puts the topic back, but the line
/// after it ("so is heat or ice better then") is a follow-up and can make its own record
/// current again. The return is what the person is on, so it is read first.
pub fn _the_subject_on_the_screen(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_returned = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_record = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_returned = rt::get(&v_memory, rt::k(K + 39 /* returned */))?;
    if rt::isa(&v_returned, &[B::dict]) {
        v_turn = rt::get(&v_returned, rt::k(K + 40 /* turn */))?;
        if (rt::isa(&v_turn, &[B::int]) && rt::ge(&v_turn, &rt::sub(&V::int(rt::len(&{ let o120 = rt::get(&v_memory, rt::k(K + 21 /* turns */))?; if rt::truthy(&o120) { o120 } else { V::list(vec![]) } })?), &V::Int(2))?)?) {
            v_subject = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::str(&{ let o121 = rt::get(&v_returned, rt::k(K + 31 /* asked */))?; if rt::truthy(&o121) { o121 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
            if rt::truthy(&v_subject) {
                return Ok(self::_as_your(&[v_subject.clone()])?);
            }
        }
    }
    v_record = rt::get(&v_memory, rt::k(K + 41 /* topic */))?;
    v_subject = if rt::isa(&v_record, &[B::dict]) { rt::strip(&rt::str(&{ let o122 = rt::get(&v_record, rt::k(K + 42 /* subject */))?; if rt::truthy(&o122) { o122 } else { rt::k(K + 0 /*  */).clone() } }))? } else { rt::k(K + 0 /*  */).clone() };
    return Ok(self::_as_your(&[v_subject.clone()])?);
}
static SIG__the_subject_on_the_screen: rt::Sig = rt::Sig { name: "_the_subject_on_the_screen", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The person's own words for a thing, said back to them: "my back" is "your back".
pub fn _as_your(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_subject = a[0].clone();
    if rt::truthy(&rt::method(&rt::lower(&v_subject)?, "startswith", &[rt::k(K + 43 /* my  */).clone()], &[])?) {
        return Ok(rt::add(rt::k(K + 44 /* your  */), &rt::slice(&v_subject, &V::Int(3), &V::None, &V::None)?)?);
    }
    return Ok(v_subject.clone());
}
static SIG__as_your: rt::Sig = rt::Sig { name: "_as_your", params: &["subject"], positional: 1, vararg: false, kwarg: false };

/// A module's respond, with the earlier-turn check applied once at its exit.
///
/// "Is there an earlier turn?" was a question every reply path had to remember to ask, and the
/// paths that forgot printed the paragraph a second time: across the deck, 74 turns in 67 of 557
/// chats said something the same chat had already said, and 59 of them were a card served again by
/// `answers` on a route that had not been taught to ask. A route added tomorrow would have been
/// the 75th.
///
/// Wrapping `respond` makes the check the module's, not the route's: whatever a module returns,
/// the last thing that happens to it is `instead`, so a new reader, a new entry or a new branch
/// inside one is covered without knowing this file exists. Module code stays the same - decorate
/// it at the bottom of the module:
///
///     respond = again.replied(respond)
///
/// It frames, it never invents: `instead` is the only thing that decides what a repeat is, and a
/// reply the chat has not had comes back exactly as the module wrote it. That is the whole point
/// of doing it here - five turns into a collapse, "should i move him" got the ambulance card for
/// the fourth turn running, because `safety` had never been taught to ask; a fresh card on a new
/// line is untouched, because `instead` returns None for it.
pub fn replied(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_respond = a[0].clone();
    let mut v_respond_once = V::Undef;
    v_respond_once = { static SIG: rt::Sig = rt::Sig { name: "respond_once", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; let v_respond = v_respond.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_reply = V::Undef;
    v_reply = rt::call(&v_respond.clone(), &[v_text.clone(), v_memory.clone()], &[])?;
    if (!rt::isa(&v_reply, &[B::str]) || !rt::truthy(&rt::strip(&v_reply)?)) {
        return Ok(v_reply.clone());
    }
    let r123: Result<(), rt::Exc> = 't123: {
        return Ok({ let o124 = rt::tr!('t123, self::instead(&[v_reply.clone(), v_text.clone(), v_memory.clone()])); if rt::truthy(&o124) { o124 } else { v_reply.clone() } });
        Ok(())
    };
    if let Err(e123) = r123 {
        {
            return Ok(v_reply.clone());
        }
    }
    unreachable!();
}) };
    let w125 = rt::b(B::getattr_, &[v_respond.clone(), rt::k(K + 45 /* __name__ */).clone(), rt::k(K + 46 /* respond_once */).clone()], &[])?;
    rt::setattr(&v_respond_once, "__name__", w125)?;
    let w126 = rt::getattr(&v_respond, "__doc__")?;
    rt::setattr(&v_respond_once, "__doc__", w126)?;
    let w127 = V::Bool(true);
    rt::setattr(&v_respond_once, "checks_earlier_turns", w127)?;
    return Ok(v_respond_once.clone());
}
static SIG_replied: rt::Sig = rt::Sig { name: "replied", params: &["respond"], positional: 1, vararg: false, kwarg: false };

/// The reply framed as the repeat it is, or None when it is new to this conversation.
///
/// Read by the module that would otherwise serve the paragraph a second time, as the last thing
/// it does: everything above has already said whether this turn is a repeat in the bot's own
/// terms, and this is the floor under it - whatever route the answer came by, it is not printed
/// twice in the same words.
pub fn instead(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_mine = V::Undef;
    let mut v_said_back = V::Undef;
    let mut v_times = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_detail = V::Undef;
    let mut v_frame = V::Undef;
    let mut v_said = V::Undef;
    let mut v_body = V::Undef;
    v_mine = self::_flat(&[v_reply.clone()])?;
    if (!rt::truthy(&v_mine) || !rt::isa(&v_memory, &[B::dict])) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_carries_a_lead_in(&[v_mine.clone()])?) {
        return Ok(V::None);
    }
    v_said_back = rt::strip(&rt::str(&{ let o128 = v_reply.clone(); if rt::truthy(&o128) { o128 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if (rt::truthy(&rt::method(&rt::g(n::G_SAID_BACK), "match", &[v_said_back.clone()], &[])?) && rt::le(&V::int(rt::len(&rt::split(&v_mine)?)?), &rt::g(n::G_SHORT))?) {
        return Ok(V::None);
    }
    v_times = self::_times_on_the_screen(&[v_mine.clone(), v_memory.clone()])?;
    if !rt::truthy(&v_times) {
        v_times = self::_said_recently(&[v_mine.clone(), v_memory.clone(), V::Int(3)])?;
    }
    if (!rt::truthy(&v_times) && rt::truthy(&self::_said_and_more(&[v_mine.clone(), v_memory.clone()])?)) {
        v_times = V::Int(1);
    }
    if (!rt::truthy(&v_times) && rt::truthy(&self::_said_earlier(&[v_mine.clone(), v_memory.clone()])?)) {
        v_thing = self::_returned_thing(&[v_memory.clone(), v_text.clone()])?;
        if !rt::truthy(&v_thing) {
            v_asked = self::_the_same_question_asked_again(&[v_mine.clone(), v_text.clone(), v_memory.clone()])?;
            if rt::truthy(&v_asked) {
                v_detail = { let o129 = self::_the_subject_on_the_screen(&[v_memory.clone()])?; if rt::truthy(&o129) { o129 } else { v_asked.clone() } };
                v_frame = rt::index(&rt::g(n::G_RETURN), &rt::rem(&V::int(rt::len(&{ let o130 = rt::get(&v_memory, rt::k(K + 21 /* turns */))?; if rt::truthy(&o130) { o130 } else { V::list(vec![]) } })?), &V::int(rt::len(&rt::g(n::G_RETURN))?))?)?;
                return Ok(rt::method(&v_frame, "format", &[], &[("detail", self::_as_a_name(&[v_detail.clone()])?), ("reply", self::_the_first_sentence(&[v_reply.clone(), v_memory.clone()])?)])?);
            }
            return Ok(V::None);
        }
        v_said = self::_said_earlier_text(&[v_mine.clone(), v_memory.clone()])?;
        if (rt::truthy(&v_said) && !rt::truthy(&self::_adds_nothing_the_answer_did_not_say(&[v_thing.clone(), v_text.clone(), v_said.clone(), v_memory.clone()])?)) {
            return Ok(V::None);
        }
        v_thing = self::_as_a_name(&[v_thing.clone()])?;
        v_frame = rt::index(&rt::g(n::G_RETURN), &rt::rem(&V::int(rt::len(&{ let o131 = rt::get(&v_memory, rt::k(K + 21 /* turns */))?; if rt::truthy(&o131) { o131 } else { V::list(vec![]) } })?), &V::int(rt::len(&rt::g(n::G_RETURN))?))?)?;
        v_body = self::_without_the_thing_in_front(&[rt::strip(&rt::str(&{ let o132 = v_reply.clone(); if rt::truthy(&o132) { o132 } else { rt::k(K + 0 /*  */).clone() } }))?, v_thing.clone()])?;
        return Ok(rt::method(&v_frame, "format", &[], &[("detail", v_thing.clone()), ("reply", v_body.clone())])?);
    }
    if !rt::truthy(&v_times) {
        return Ok(V::None);
    }
    return Ok(self::_framed_as_a_repeat(&[v_reply.clone(), v_mine.clone(), v_memory.clone(), v_times.clone(), v_text.clone()])?);
}
static SIG_instead: rt::Sig = rt::Sig { name: "instead", params: &["reply", "text", "memory"], positional: 3, vararg: false, kwarg: false };

/// The reply framed as the repeat it is, when the line names a thing the reply is about.
///
/// Read by the module that has already found the card for the thing the line names
/// (`bot/memory/detail.py`): "my wheelie bin smells even after i wash it" / "the food one is the
/// worst" / "its a wheelie bin" found the bin's own card, which is the paragraph already on the
/// screen, and that route hands the card back without asking `instead` - the thing named has no
/// lead of its own, so the paragraph went out word for word a second time.
///
/// The paragraph is still the right one, so it is framed rather than replaced: the answer is the
/// same and the line is about it. What keeps this honest is `_names_something_the_answer_says` -
/// a line about something else shares none of the answer's words, and the paragraph coming back
/// on it stays the misreading it is, with no lead claiming it still applies. An answer that
/// holds the step for the fault coming back is left to `bot/memory/returned.py`, which owns
/// "its dropped again".
pub fn a_thing_of_the_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_mine = V::Undef;
    v_mine = self::_flat(&[v_reply.clone()])?;
    if (!rt::truthy(&v_mine) || !rt::isa(&v_memory, &[B::dict])) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_carries_a_lead_in(&[v_mine.clone()])?) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::_said_earlier(&[v_mine.clone(), v_memory.clone()])?) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::_names_something_the_answer_says(&[v_text.clone(), v_mine.clone()])?) {
        return Ok(V::None);
    }
    let _ = rt::import_from(crate::memory::ID, "returned")?;
    if rt::truthy(&crate::memory::returned::the_next_step(&[rt::str(&{ let o133 = v_reply.clone(); if rt::truthy(&o133) { o133 } else { rt::k(K + 0 /*  */).clone() } })])?) {
        return Ok(V::None);
    }
    return Ok(self::_framed_as_a_repeat(&[v_reply.clone(), v_mine.clone(), v_memory.clone(), V::Int(1), v_text.clone()])?);
}
static SIG_a_thing_of_the_answer: rt::Sig = rt::Sig { name: "a_thing_of_the_answer", params: &["reply", "text", "memory"], positional: 3, vararg: false, kwarg: false };

/// A stand-down said a second time, in the words of another one, or None.
///
/// The hedge is the bot saying it cannot answer from here, and there are a few ways it says so.
/// Saying the same one again with "Same answer, and it covers this" in front of it claims the
/// thing has been answered, which it has not; saying it in another of the same words is the same
/// honesty and does not read as a machine. Only a whole reply that is one of the hedges is
/// swapped: a card that opens with a hedge has the answer in it, and it is the card.
pub fn _another_stand_down(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_mine = V::Undef;
    let mut v_line = V::Undef;
    let mut v_others = V::Undef;
    let mut v_turns = V::Undef;
    let _ = rt::import_from(crate::compose::ID, "fallback")?;
    v_mine = self::_flat(&[v_reply.clone()])?;
    if !rt::truthy(&v_mine) {
        return Ok(V::None);
    }
    'l135: for x134 in rt::iter(&rt::g(crate::compose::fallback::n::G_UNKNOWN))? {
        v_line = x134;
        if !rt::eq(&self::_flat(&[v_line.clone()])?, &v_mine) {
            continue 'l135;
        }
        v_others = V::list({ let mut l136: Vec<V> = Vec::new();
        for x137 in rt::iter(&rt::g(crate::compose::fallback::n::G_UNKNOWN))? {
        let v_o = x137;
        if !!rt::eq(&self::_flat(&[v_o.clone()])?, &v_mine) { continue; }
        l136.push(v_o.clone());
        }
l136 });
        if !rt::truthy(&v_others) {
            return Ok(V::None);
        }
        v_turns = { let o138 = rt::get(&v_memory, rt::k(K + 21 /* turns */))?; if rt::truthy(&o138) { o138 } else { V::list(vec![]) } };
        return Ok(rt::index(&v_others, &rt::rem(&V::int(rt::len(&v_turns)?), &V::int(rt::len(&v_others)?))?)?);
    }
    return Ok(V::None);
}
static SIG__another_stand_down: rt::Sig = rt::Sig { name: "_another_stand_down", params: &["reply", "memory"], positional: 2, vararg: false, kwarg: false };

/// The reply under a lead-in saying it is the same answer, cut to the short of it.
///
/// `times` is how many times the chat has had it, which picks the lead-in. A few words is
/// already the short of itself, so it gets the short of the lead-ins instead.
///
/// `text` is the line that asked, which both callers have and this reader needs: it decides
/// whether the line asks for a part of the answer (see below). It was read here without being
/// passed in, so every framed repeat of a paragraph raised NameError, the runtime swallowed it
/// as it is meant to, and the whole knowledge base went silent behind a greeting: "how do i cook
/// rice" / "sorry how do i cook rice" was told "I'm not sure about that one, sorry".
pub fn _framed_as_a_repeat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_mine = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_times = a[3].clone();
    let mut v_text = a[4].clone();
    let mut v_underneath = V::Undef;
    let mut v_short = V::Undef;
    let mut v_said_twice = V::Undef;
    let mut v_lead = V::Undef;
    if rt::truthy(&self::_says_it_came_back(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    if rt::le(&V::int(rt::len(&rt::split(&v_mine)?)?), &rt::g(n::G_SHORT))? {
        return Ok(rt::method(&rt::index(&rt::g(n::G_SHORT_AGAIN), &rt::sub(&rt::b(B::min, &[v_times.clone(), V::int(rt::len(&rt::g(n::G_SHORT_AGAIN))?)], &[])?, &V::Int(1))?)?, "format", &[], &[("reply", rt::strip(&v_reply)?)])?);
    }
    if rt::truthy(&self::_a_report(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    let _ = rt::import_from(crate::compose::ID, "fallback")?;
    if ((rt::truthy(&rt::method(&rt::g(crate::compose::fallback::n::G_WORDING_ASKS), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(crate::compose::fallback::n::G_WORDING_SOMEONE), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(crate::compose::fallback::n::G_WORDING_SAYS), "search", &[v_text.clone()], &[])?)) && !rt::truthy(&self::_has_a_script(&[v_reply.clone()])?)) {
        return Ok(V::None);
    }
    let _ = rt::import_from(crate::memory::ID, "repeat")?;
    if rt::truthy(&crate::memory::repeat::asks_for_the_move(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_a_figure_asked_that_the_answer_does_not_hold(&[v_text.clone(), v_reply.clone()])?) {
        return Ok(V::None);
    }
    v_underneath = self::the_same_thing_underneath(&[v_text.clone(), self::_short(&[v_reply.clone(), v_memory.clone()])?, v_times.clone(), v_memory.clone()])?;
    if rt::truthy(&v_underneath) {
        return Ok(v_underneath.clone());
    }
    v_short = self::_short(&[v_reply.clone(), v_memory.clone()])?;
    if (!rt::eq(&self::_flat(&[v_short.clone()])?, &v_mine) && rt::truthy(&self::_times_on_the_screen(&[self::_flat(&[v_short.clone()])?, v_memory.clone()])?)) {
        v_short = v_reply.clone();
    }
    if ((rt::truthy(&self::_asks_for_a_detail(&[v_text.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G_ANOTHER_ONE), "search", &[rt::str(&{ let o139 = v_text.clone(); if rt::truthy(&o139) { o139 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)) && !rt::truthy(&self::_asks_for_a_detail(&[self::_the_line_that_got_it(&[v_mine.clone(), v_memory.clone(), V::Int(3)])?])?)) {
        v_short = v_reply.clone();
    }
    v_said_twice = self::_another_stand_down(&[v_reply.clone(), v_memory.clone()])?;
    if rt::truthy(&v_said_twice) {
        return Ok(v_said_twice.clone());
    }
    v_lead = rt::index(&rt::g(n::G_AGAIN), &rt::sub(&rt::b(B::min, &[v_times.clone(), V::int(rt::len(&rt::g(n::G_AGAIN))?)], &[])?, &V::Int(1))?)?;
    if rt::contains(&v_short, rt::k(K + 47 /* : */))? {
        v_lead = rt::method(&v_lead, "replace", &[rt::k(K + 48 /* : {reply} */).clone(), rt::k(K + 49 /*  — {reply} */).clone()], &[])?;
    }
    return Ok(rt::method(&v_lead, "format", &[], &[("reply", v_short.clone())])?);
}
static SIG__framed_as_a_repeat: rt::Sig = rt::Sig { name: "_framed_as_a_repeat", params: &["reply", "mine", "memory", "times", "text"], positional: 5, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_lexicon, rt::import_from(crate::understanding::ID, "lexicon")?);
    rt::gset(n::G_topics, rt::import_from(crate::memory::ID, "topics")?);
    rt::gset(n::G_quoted, rt::import_from(crate::memory::ID, "quotes")?);
    rt::gset(n::G_SHORT, V::Int(14));
    rt::gset(n::G_SENTENCE, rt::pattern(rt::k(K + 50 /* (?<=[.!?])\\s+ */), &V::Int(0))?);
    rt::gset(n::G_AGAIN, rt::k(K + 51).clone());
    rt::gset(n::G_SHORT_AGAIN, rt::k(K + 52).clone());
    rt::gset(n::G_AGAIN_HELP, rt::k(K + 53).clone());
    rt::gset(n::G_DETAIL_AGAIN, rt::k(K + 54).clone());
    rt::gset(n::G_SAME_ADVICE, rt::k(K + 55).clone());
    rt::gset(n::G_RETURN, rt::k(K + 56).clone());
    rt::gset(n::G_UNDERNEATH_SAID, rt::k(K + 57).clone());
    rt::gset(n::G_UNDERNEATH_CLAUSE, rt::k(K + 58).clone());
    rt::gset(n::G_NOTHING_MORE, rt::k(K + 59).clone());
    rt::gset(n::G_LIKE_I_SAID, rt::k(K + 60).clone());
    rt::gset(n::G_FRAMES, rt::b(B::tuple, &[rt::b(B::dict_fromkeys, &[rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_AGAIN, "AGAIN")?, &rt::g_checked(n::G_SHORT_AGAIN, "SHORT_AGAIN")?)?, &V::tuple(vec![rt::g_checked(n::G_AGAIN_HELP, "AGAIN_HELP")?]))?, &rt::g_checked(n::G_DETAIL_AGAIN, "DETAIL_AGAIN")?)?, &rt::g_checked(n::G_SAME_ADVICE, "SAME_ADVICE")?)?, &rt::g_checked(n::G_RETURN, "RETURN")?)?, &rt::g_checked(n::G_UNDERNEATH_SAID, "UNDERNEATH_SAID")?)?, &rt::g_checked(n::G_UNDERNEATH_CLAUSE, "UNDERNEATH_CLAUSE")?)?, &rt::g_checked(n::G_NOTHING_MORE, "NOTHING_MORE")?)?, &rt::g_checked(n::G_LIKE_I_SAID, "LIKE_I_SAID")?)?, &rt::g_checked(crate::memory::topics::n::G_REPEAT, "REPEAT")?)?], &[])?], &[])?);
    rt::gset(n::G_FOR_THE_PERSON, rt::k(K + 61).clone());
    rt::gset(n::G_SLOT, rt::pattern(rt::k(K + 62 /* \\{[a-z_]+\\} */), &V::Int(0))?);
    rt::gset(n::G_FEELING, rt::pattern(rt::k(K + 63), &V::Int(2))?);
    rt::gset(n::G_CANNOT, rt::pattern(rt::k(K + 64), &V::Int(2))?);
    rt::gset(n::G_BEING, rt::pattern(rt::k(K + 65), &V::Int(2))?);
    rt::gset(n::G_NOTHING, rt::pattern(rt::k(K + 66 /* ^nothing\\s+(\\w+)\\s+me$ */), &V::Int(2))?);
    rt::gset(n::G_CLAUSE_ONLY, rt::pattern(rt::k(K + 67 /* ^(?:everything|nobody|nothing|life|things|it|this)\\s+\\S */), &V::Int(2))?);
    rt::gset(n::G_OPENING_FILLER, rt::pattern(rt::k(K + 68), &V::Int(2))?);
    rt::gset(n::G_A_PHRASE, V::Int(8));
    rt::gset(n::G_the_name_the_answer_says, rt::def(&SIG_the_name_the_answer_says, vec![V::Undef, V::Undef, rt::k(K + 0 /*  */).clone()], self::the_name_the_answer_says));
    rt::gset(n::G__NOT_THE_END, rt::b(B::frozenset, &[rt::split(rt::k(K + 69))?], &[])?);
    rt::gset(n::G_as_a_phrase, rt::def(&SIG_as_a_phrase, vec![], self::as_a_phrase));
    rt::gset(n::G__a_phrase_of, rt::def(&SIG__a_phrase_of, vec![], self::_a_phrase_of));
    rt::gset(n::G__says_i, rt::def(&SIG__says_i, vec![], self::_says_i));
    rt::gset(n::G__for_the_person, rt::def(&SIG__for_the_person, vec![], self::_for_the_person));
    rt::gset(n::G_the_same_thing_underneath, rt::def(&SIG_the_same_thing_underneath, vec![V::Undef, V::Undef, V::Undef, V::None], self::the_same_thing_underneath));
    rt::gset(n::G_SEPARATOR, rt::pattern(rt::k(K + 70 /* \\s*(?::|\\u2014|\\u2013|-)\\s*$ */), &V::Int(0))?);
    rt::gset(n::G_ANY_SEPARATOR, rt::k(K + 71 /* \\s*(?::|\\u2014|\\u2013|-)\\s* */).clone());
    rt::gset(n::G__lead, rt::def(&SIG__lead, vec![], self::_lead));
    rt::gset(n::G_LEADS, V::tuple({ let mut l140: Vec<V> = Vec::new();
    for x141 in rt::iter(&rt::g_checked(n::G_FRAMES, "FRAMES")?)? {
    let v_frame = x141;
    l140.push(rt::index(&rt::method(&rt::str(&v_frame), "split", &[rt::k(K + 22 /* {reply} */).clone()], &[])?, &V::Int(0))?);
    }
l140 }));
    rt::gset(n::G_PATTERNS, V::tuple({ let mut l142: Vec<V> = Vec::new();
    for x143 in rt::iter(&rt::g_checked(n::G_FRAMES, "FRAMES")?)? {
    let v_frame = x143;
    l142.push(self::_lead(&[v_frame.clone()])?);
    }
l142 }));
    rt::gset(n::G_LEAD_WORDS, V::tuple({ let mut l144: Vec<V> = Vec::new();
    for x145 in { let mut l146: Vec<V> = Vec::new();
    for x147 in rt::iter(&rt::g_checked(n::G_FRAMES, "FRAMES")?)? {
    let v_frame = x147;
    l146.push(rt::b(B::tuple, &[crate::memory::topics::words(&[rt::index(&rt::method(&rt::str(&v_frame), "split", &[rt::k(K + 72 /* { */).clone()], &[])?, &V::Int(0))?])?], &[])?);
    }
l146 }.into_iter() {
    let v_lead = x145;
    if !rt::gt(&V::int(rt::len(&v_lead)?), &V::Int(1))? { continue; }
    l144.push(v_lead.clone());
    }
l144 }));
    rt::gset(n::G_COLON_LEADS, V::tuple({ let mut l148: Vec<V> = Vec::new();
    for x149 in { let mut l150: Vec<V> = Vec::new();
    for x151 in rt::iter(&rt::g_checked(n::G_FRAMES, "FRAMES")?)? {
    let v_frame = x151;
    l150.push(rt::b(B::tuple, &[crate::memory::topics::words(&[rt::index(&rt::method(&rt::str(&v_frame), "split", &[rt::k(K + 72 /* { */).clone()], &[])?, &V::Int(0))?])?], &[])?);
    }
l150 }.into_iter() {
    let v_lead = x149;
    if !rt::eq(&V::int(rt::len(&v_lead)?), &V::Int(1)) { continue; }
    l148.push(rt::index(&v_lead, &V::Int(0))?);
    }
l148 }));
    rt::gset(n::G_ONE_WORD_LEAD, if rt::truthy(&rt::g_checked(n::G_COLON_LEADS, "COLON_LEADS")?) { rt::pattern(&rt::rem(rt::k(K + 73 /* ^(%s)\\s*[:,]\\s */), &rt::join(rt::k(K + 74 /* | */), { let mut l152: Vec<V> = Vec::new();
    for x153 in rt::iter(&rt::g_checked(n::G_COLON_LEADS, "COLON_LEADS")?)? {
    let v_word = x153;
    l152.push(rt::b(B::re_escape, &[v_word.clone()], &[])?);
    }
l152 })?)?, &V::Int(2))? } else { V::None });
    rt::gset(n::G_unframed, rt::def(&SIG_unframed, vec![], self::unframed));
    rt::gset(n::G__flat, rt::def(&SIG__flat, vec![], self::_flat));
    rt::gset(n::G_the_cause_said_again, rt::def(&SIG_the_cause_said_again, vec![V::Undef, V::None], self::the_cause_said_again));
    rt::gset(n::G__a_card_behind, rt::def(&SIG__a_card_behind, vec![], self::_a_card_behind));
    rt::gset(n::G__led_an_earlier_answer, rt::def(&SIG__led_an_earlier_answer, vec![], self::_led_an_earlier_answer));
    rt::gset(n::G__the_answer_in_hand, rt::def(&SIG__the_answer_in_hand, vec![], self::_the_answer_in_hand));
    rt::gset(n::G__short, rt::def(&SIG__short, vec![V::Undef, V::None], self::_short));
    rt::gset(n::G__the_first_sentence, rt::def(&SIG__the_first_sentence, vec![V::Undef, V::None], self::_the_first_sentence));
    rt::gset(n::G__carries_a_lead_in, rt::def(&SIG__carries_a_lead_in, vec![], self::_carries_a_lead_in));
    rt::gset(n::G_carries_a_lead_in, rt::def(&SIG_carries_a_lead_in, vec![], self::carries_a_lead_in));
    rt::gset(n::G__times_on_the_screen, rt::def(&SIG__times_on_the_screen, vec![], self::_times_on_the_screen));
    rt::gset(n::G__said_earlier, rt::def(&SIG__said_earlier, vec![], self::_said_earlier));
    rt::gset(n::G__said_earlier_text, rt::def(&SIG__said_earlier_text, vec![], self::_said_earlier_text));
    rt::gset(n::G__names_something_the_answer_says, rt::def(&SIG__names_something_the_answer_says, vec![], self::_names_something_the_answer_says));
    rt::gset(n::G__returned_thing, rt::def(&SIG__returned_thing, vec![], self::_returned_thing));
    rt::gset(n::G__the_line_asks, rt::def(&SIG__the_line_asks, vec![], self::_the_line_asks));
    rt::gset(n::G__adds_nothing_the_answer_did_not_say, rt::def(&SIG__adds_nothing_the_answer_did_not_say, vec![], self::_adds_nothing_the_answer_did_not_say));
    rt::gset(n::G_AN_ASK, rt::pattern(rt::k(K + 75), &V::Int(0))?);
    rt::gset(n::G_FRAME_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 76))?], &[])?);
    rt::gset(n::G__places, rt::def(&SIG__places, vec![], self::_places));
    rt::gset(n::G__as_a_name, rt::def(&SIG__as_a_name, vec![], self::_as_a_name));
    rt::gset(n::G__without_the_thing_in_front, rt::def(&SIG__without_the_thing_in_front, vec![], self::_without_the_thing_in_front));
    rt::gset(n::G__said_recently, rt::def(&SIG__said_recently, vec![V::Undef, V::Undef, V::Int(3)], self::_said_recently));
    rt::gset(n::G_A_DETAIL, rt::pattern(rt::k(K + 77 /* \\bhow\\s+(?:long|much|many|often|far|hot|old|quickly)\\b */), &V::Int(2))?);
    rt::gset(n::G__says_it_came_back, rt::def(&SIG__says_it_came_back, vec![], self::_says_it_came_back));
    rt::gset(n::G_ANOTHER_ONE, rt::pattern(rt::k(K + 78), &V::Int(2))?);
    rt::gset(n::G_A_MONEY_ASK, rt::pattern(rt::k(K + 79 /* \\bhow much\\b|\\bhow many (?:pounds|dollars|euros)\\b */), &V::Int(2))?);
    rt::gset(n::G_MONEY_SAID, rt::pattern(rt::k(K + 80), &V::Int(2))?);
    rt::gset(n::G_AN_AMOUNT, rt::pattern(rt::k(K + 81), &V::Int(2))?);
    rt::gset(n::G__a_figure_asked_that_the_answer_does_not_hold, rt::def(&SIG__a_figure_asked_that_the_answer_does_not_hold, vec![], self::_a_figure_asked_that_the_answer_does_not_hold));
    rt::gset(n::G__asks_for_a_detail, rt::def(&SIG__asks_for_a_detail, vec![], self::_asks_for_a_detail));
    rt::gset(n::G_A_REPORT, rt::pattern(rt::k(K + 82), &V::Int(2))?);
    rt::gset(n::G_AN_ASK, rt::pattern(rt::k(K + 83), &V::Int(2))?);
    rt::gset(n::G_A_STILL_GOING_ON, rt::pattern(rt::k(K + 84), &V::Int(2))?);
    rt::gset(n::G__a_report, rt::def(&SIG__a_report, vec![], self::_a_report));
    rt::gset(n::G_A_SCRIPT, rt::pattern(rt::k(K + 85), &V::Int(0))?);
    rt::gset(n::G__has_a_script, rt::def(&SIG__has_a_script, vec![], self::_has_a_script));
    rt::gset(n::G__the_line_that_got_it, rt::def(&SIG__the_line_that_got_it, vec![V::Undef, V::Undef, V::Int(3)], self::_the_line_that_got_it));
    rt::gset(n::G__said_and_more, rt::def(&SIG__said_and_more, vec![], self::_said_and_more));
    rt::gset(n::G_FACT_RECALL, rt::pattern(rt::k(K + 86), &V::Int(2))?);
    rt::gset(n::G_SAID_BACK, rt::pattern(rt::k(K + 87 /* ^(?:you said\\b|you told me\\b|i have you as\\b) */), &V::Int(2))?);
    rt::gset(n::G_already_had, rt::def(&SIG_already_had, vec![], self::already_had));
    rt::gset(n::G__as_said, rt::def(&SIG__as_said, vec![], self::_as_said));
    rt::gset(n::G__content_words_in_order, rt::def(&SIG__content_words_in_order, vec![], self::_content_words_in_order));
    rt::gset(n::G__RULED_OUT, rt::pattern(rt::k(K + 88 /* \\b(?:no|not|without|instead|except|never|other\\s+than)\\b */), &V::Int(2))?);
    rt::gset(n::G__the_run_they_said_both_times, rt::def(&SIG__the_run_they_said_both_times, vec![], self::_the_run_they_said_both_times));
    rt::gset(n::G__the_same_question_asked_again, rt::def(&SIG__the_same_question_asked_again, vec![], self::_the_same_question_asked_again));
    rt::gset(n::G__the_subject_on_the_screen, rt::def(&SIG__the_subject_on_the_screen, vec![], self::_the_subject_on_the_screen));
    rt::gset(n::G__as_your, rt::def(&SIG__as_your, vec![], self::_as_your));
    rt::gset(n::G_replied, rt::def(&SIG_replied, vec![], self::replied));
    rt::gset(n::G_instead, rt::def(&SIG_instead, vec![], self::instead));
    rt::gset(n::G_a_thing_of_the_answer, rt::def(&SIG_a_thing_of_the_answer, vec![], self::a_thing_of_the_answer));
    rt::gset(n::G__another_stand_down, rt::def(&SIG__another_stand_down, vec![], self::_another_stand_down));
    rt::gset(n::G__framed_as_a_repeat, rt::def(&SIG__framed_as_a_repeat, vec![V::Undef, V::Undef, V::Undef, V::Undef, rt::k(K + 0 /*  */).clone()], self::_framed_as_a_repeat));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
