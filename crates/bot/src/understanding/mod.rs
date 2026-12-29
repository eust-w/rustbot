//! Generated from `bot/understanding/__init__.py` by tools/py2rs.py.
//!
//! The understanding engine: what the user said and meant. The understanding lane owns it.
//!
//! bot/modules/understand.py stores understand(text, memory) in memory["understood"] before any
//! module proposes a reply, so every module reads one reading of the line instead of matching its
//! own keywords.
//!
//! The reading is built in four steps, each in its own module:
//!
//! - `normalize.py`: messy typing becomes ordinary words (chat-speak, missing apostrophes,
//!   obvious typos, stretched letters), and run-on lines are split into clauses.
//! - `kinds.py`: what kind of line it is, the finer intent, and what it asks for.
//! - `topics.py`: the topic, the things it names, and the numbers with their units.
//! - `references.py`: what "it", "that", "they" and "there" point at, and whether the line
//!   follows the last one.
//!
//! `understand()` returns a plain dict of plain data (README.md lists every key). Nothing here
//! answers; it only reads. `kind` keeps its four original values and `clean`/`words` keep their
//! meaning, so a module written against the seed's reading keeps working.

use pyrt::rt::{self, B, R, V};

pub mod attempts;
pub mod body;
pub mod breeds;
pub mod car_glass;
pub mod cars;
pub mod confusion;
pub mod kinds;
pub mod lexicon;
pub mod normalize;
pub mod references;
pub mod senses;
pub mod topics;

pub const ID: u16 = 513;
const K: u32 = 73410;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 39147;
    pub const G_attempts: u32 = 39148;
    pub const G_body: u32 = 39149;
    pub const G_breeds: u32 = 39150;
    pub const G_cars: u32 = 39151;
    pub const G_kinds: u32 = 39152;
    pub const G_lexicon: u32 = 39153;
    pub const G_normalize: u32 = 39154;
    pub const G_references: u32 = 39155;
    pub const G_senses: u32 = 39156;
    pub const G_topics: u32 = 39157;
    pub const G_background_positions: u32 = 39158;
    pub const G_normalise: u32 = 39159;
    pub const G_respell_urgent: u32 = 39160;
    pub const G__the_part_that_hurts: u32 = 39161;
    pub const G__the_sugar_that_is_blood: u32 = 39162;
    pub const G_without_the_figure_of_speech: u32 = 39163;
    pub const G_confusion: u32 = 39164;
    pub const G_STOPWORDS: u32 = 39165;
    pub const G_MAX_KEYWORDS: u32 = 39166;
    pub const G_LOOKBACK: u32 = 39167;
    pub const G_CARRY_TOPIC: u32 = 39168;
    pub const G_CARRY_WORDS: u32 = 39169;
    pub const G_CARRY_PASS: u32 = 39170;
    pub const G_THANKED_FOR: u32 = 39171;
    pub const G_DID_IT: u32 = 39172;
    pub const G_PRAISED: u32 = 39173;
    pub const G_ABOUT_THE_BOT: u32 = 39174;
    pub const G_SECOND_PERSON: u32 = 39175;
    pub const G_ASKING_WORDS: u32 = 39176;
    pub const G_COPULA_AUX: u32 = 39177;
    pub const G_MODAL_WORDS: u32 = 39178;
    pub const G_MODAL_STATE: u32 = 39179;
    pub const G_WHO_ENDS: u32 = 39180;
    pub const G_AFTER_BOT_FILLER: u32 = 39181;
    pub const G_BOT_STATE: u32 = 39182;
    pub const G_BOT_NOUNS: u32 = 39183;
    pub const G_HYPOTHETICAL: u32 = 39184;
    pub const G_DAY_VERBS: u32 = 39185;
    pub const G_MEANING_WORDS: u32 = 39186;
    pub const G_MEANING_TAIL: u32 = 39187;
    pub const G_DAY_WORDS: u32 = 39188;
    pub const G_SECOND_JOIN_HEAD: u32 = 39189;
    pub const G_SECOND_JOIN_TAIL: u32 = 39190;
    pub const G_CORRECTION_HEAD: u32 = 39191;
    pub const G_CORRECTION_MARKER: u32 = 39192;
    pub const G_A_VALUE_IN_FRONT_OF_NOT: u32 = 39193;
    pub const G_OWN_VERB: u32 = 39194;
    pub const G_A_FAULT_TO_LEND: u32 = 39195;
    pub const G__the_second_thing: u32 = 39196;
    pub const G__says_which_value_is_meant: u32 = 39197;
    pub const G__the_fault_to_lend: u32 = 39198;
    pub const G_STAND_IN_WORDS: u32 = 39199;
    pub const G_STAND_IN_SELECTORS: u32 = 39200;
    pub const G_A_DESCRIBING_SUBJECT: u32 = 39201;
    pub const G_A_STAND_IN: u32 = 39202;
    pub const G__a_stand_in: u32 = 39203;
    pub const G__plural_of: u32 = 39204;
    pub const G__a_plural_word: u32 = 39205;
    pub const G_STAND_IN_NOT_THINGS: u32 = 39206;
    pub const G__singular_of: u32 = 39207;
    pub const G__a_singular_word: u32 = 39208;
    pub const G__the_noun_to_lend: u32 = 39209;
    pub const G__with_the_noun_lent: u32 = 39210;
    pub const G__a_describing_word_is_the_subject: u32 = 39211;
    pub const G__stand_in_here: u32 = 39212;
    pub const G__with_the_fault_lent: u32 = 39213;
    pub const G__turns: u32 = 39214;
    pub const G_HOME_LOOKBACK: u32 = 39215;
    pub const G__user_lines: u32 = 39216;
    pub const G__pointable: u32 = 39217;
    pub const G__pointed_at: u32 = 39218;
    pub const G_ANY_PRONOUN: u32 = 39219;
    pub const G__the_recorded_subject: u32 = 39220;
    pub const G__recent_topic: u32 = 39221;
    pub const G_SHIFTS: u32 = 39222;
    pub const G_SHIFT_ACTUALLY: u32 = 39223;
    pub const G__changes_subject: u32 = 39224;
    pub const G__names_a_bot_noun: u32 = 39225;
    pub const G_CHAT_WORDS: u32 = 39226;
    pub const G_TALK_ASK: u32 = 39227;
    pub const G_PERSON_STOP: u32 = 39228;
    pub const G__a_stop_in_a_chat_about_something: u32 = 39229;
    pub const G__about_the_bot: u32 = 39230;
    pub const G_PRESENCE_SUBJECT: u32 = 39231;
    pub const G_PRESENCE_WORD: u32 = 39232;
    pub const G_PRESENCE_FILLER: u32 = 39233;
    pub const G_PRESENCE_ASKER: u32 = 39234;
    pub const G_PRESENCE_NOT: u32 = 39235;
    pub const G_PRESENCE_MAX: u32 = 39236;
    pub const G_PRESENCE_GREETING: u32 = 39237;
    pub const G_GREETING_PHRASE: u32 = 39238;
    pub const G_OWN_QUESTION_TOPIC: u32 = 39239;
    pub const G_NOTHING_NAMED_ASK_WORDS: u32 = 39240;
    pub const G_NOTHING_NAMED_VIEW_WORDS: u32 = 39241;
    pub const G_NOTHING_NAMED_FILLER: u32 = 39242;
    pub const G_BOT_ASK_WORDS: u32 = 39243;
    pub const G_BROKEN_OF_A_THING: u32 = 39244;
    pub const G_WORN_OUT_OF_A_PERSON: u32 = 39245;
    pub const G_SPEAKER_SUBJECTS: u32 = 39246;
    pub const G_BE_VERB: u32 = 39247;
    pub const G_A_CONDITION_AFTER: u32 = 39248;
    pub const G_NOT_A_SUBJECT: u32 = 39249;
    pub const G_OTHER_PRONOUNS: u32 = 39250;
    pub const G_EDGE_PUNCTUATION: u32 = 39251;
    pub const G_A_CLAUSE_VERB: u32 = 39252;
    pub const G__the_speaker_is_the_subject: u32 = 39253;
    pub const G__a_word_that_depends_on_the_owner: u32 = 39254;
    pub const G__opens_the_conversation: u32 = 39255;
    pub const G_asks_with_nothing_named: u32 = 39256;
    pub const G__presence: u32 = 39257;
    pub const G_MOMENT_WORDS: u32 = 39258;
    pub const G_MOMENT_VERBS: u32 = 39259;
    pub const G_MOMENT_FILLER: u32 = 39260;
    pub const G_ASK_PERMISSION: u32 = 39261;
    pub const G_PERMISSION_FILLER: u32 = 39262;
    pub const G_ASK_FREE_WORDS: u32 = 39263;
    pub const G_ASK_FREE_FILLER: u32 = 39264;
    pub const G_NOT_MANNER: u32 = 39265;
    pub const G_TALK_VERBS: u32 = 39266;
    pub const G_MORE_WORDS: u32 = 39267;
    pub const G_MANNER_TALK: u32 = 39268;
    pub const G_GOOD_TIME_WORDS: u32 = 39269;
    pub const G_TALK_FILLER: u32 = 39270;
    pub const G__a_manner: u32 = 39271;
    pub const G__not_manner: u32 = 39272;
    pub const G_LEANS_ON_THEM: u32 = 39273;
    pub const G_DOES_IT_ALL: u32 = 39274;
    pub const G_NO_TIME_OFF: u32 = 39275;
    pub const G_ALL_ON_THEM: u32 = 39276;
    pub const G_THE_ONE_WHO: u32 = 39277;
    pub const G_NO_ONE_HELPS: u32 = 39278;
    pub const G_EVERYTHING_AT_ONCE: u32 = 39279;
    pub const G_DOES_ALL_THEY_CAN: u32 = 39280;
    pub const G_THIRD_PERSON: u32 = 39281;
    pub const G_FIRST_PERSON_ANYWHERE: u32 = 39282;
    pub const G_ASKS_WHY_IT_IS: u32 = 39283;
    pub const G_WORK_SCOPE: u32 = 39284;
    pub const G_HOME_SCOPE: u32 = 39285;
    pub const G_DOES_IT_RIGHT: u32 = 39286;
    pub const G_RUNS_THE_HOUSE: u32 = 39287;
    pub const G_RUNS_MYSELF_RAGGED: u32 = 39288;
    pub const G_HELPS_ME_NOT: u32 = 39289;
    pub const G_a_load_carried: u32 = 39290;
    pub const G__asks_for_a_moment: u32 = 39291;
    pub const G__keywords: u32 = 39292;
    pub const G_PROPERTY_SUBJECTS: u32 = 39293;
    pub const G_SUBJECT_TYPES: u32 = 39294;
    pub const G_PROPERTY_ASK: u32 = 39295;
    pub const G__asks_a_property_and_nothing_else: u32 = 39296;
    pub const G__the_chat_subject: u32 = 39297;
    pub const G__the_meaning_is_applied_to_what_was_said: u32 = 39298;
    pub const G__leans_on: u32 = 39299;
    pub const G_PERSON_HEADS: u32 = 39300;
    pub const G_POSSESSIVE: u32 = 39301;
    pub const G_AT_IT_STILL: u32 = 39302;
    pub const G__about_a_person_or_a_trouble: u32 = 39303;
    pub const G__about_something_of_its_own: u32 = 39304;
    pub const G_FOLLOW_OPENER: u32 = 39305;
    pub const G_NOT_A_THING: u32 = 39306;
    pub const G_CORRECTION_OPENER: u32 = 39307;
    pub const G_DETERMINER_TAIL: u32 = 39308;
    pub const G__the_new_thing: u32 = 39309;
    pub const G_SAME_KIND_WORDS: u32 = 39310;
    pub const G__the_same_kind: u32 = 39311;
    pub const G__where_the_swap_goes: u32 = 39312;
    pub const G__the_swap_is_said: u32 = 39313;
    pub const G__the_line_before: u32 = 39314;
    pub const G__asked_again: u32 = 39315;
    pub const G__the_spans_of: u32 = 39316;
    pub const G__the_thing_the_ask_names: u32 = 39317;
    pub const G_understand: u32 = 39318;
    pub const G_line_as_read: u32 = 39319;
    pub const G_REACHING_KEYS: u32 = 39320;
    pub const G__SEARCH_FRAME: u32 = 39321;
    pub const G__A_CLAUSE_WITH_NO_SUBJECT: u32 = 39322;
    pub const G__A_THING_THAT_CHANGES: u32 = 39323;
    pub const G__NOT_ABOUT_THE_THING: u32 = 39324;
    pub const G__the_ask_inside_an_errand: u32 = 39325;
    pub const G__reaches: u32 = 39326;
    pub const G__an_introduction_that_says_how_they_are: u32 = 39327;
    pub const G_INTRODUCING_A_STATE: u32 = 39328;
    pub const G__said_of_themselves: u32 = 39329;
    pub const G__confused_text: u32 = 39330;
    pub const G_CONSTRAINT_FACT: u32 = 39331;
    pub const G__a_constraint_on_the_thing: u32 = 39332;
    pub const G__read_line: u32 = 39333;
}


/// The name a second-thing line keeps once the join is taken off, or "".
pub fn _the_second_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_correction = V::Undef;
    let mut v_head = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_core = V::Undef;
    let mut v_words = V::Undef;
    v_line = rt::strip(&rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if !rt::truthy(&v_line) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_correction = rt::method(&rt::g(n::G_CORRECTION_HEAD), "match", &[v_line.clone()], &[])?;
    if (rt::truthy(&v_correction) && !rt::truthy(&self::_says_which_value_is_meant(&[v_line.clone()])?)) {
        v_correction = V::None;
    }
    v_head = { let o2 = v_correction.clone(); if rt::truthy(&o2) { o2 } else { rt::method(&rt::g(n::G_SECOND_JOIN_HEAD), "match", &[v_line.clone()], &[])? } };
    v_rest = if rt::truthy(&v_head) { rt::slice(&v_line, &rt::method(&v_head, "end", &[], &[])?, &V::None, &V::None)? } else { v_line.clone() };
    v_tail = rt::method(&rt::g(n::G_SECOND_JOIN_TAIL), "search", &[v_rest.clone()], &[])?;
    v_core = rt::strip(&if rt::truthy(&v_tail) { rt::slice(&v_rest, &V::None, &rt::method(&v_tail, "start", &[], &[])?, &V::None)? } else { v_rest.clone() })?;
    if !rt::truthy(&v_core) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::truthy(&v_correction) {
        v_words = V::list({ let mut l3: Vec<V> = Vec::new();
        for x4 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 1 /* [A-Za-z']+ */).clone(), v_core.clone()], &[])?)? {
        let v_word = x4;
        l3.push(rt::lower(&v_word)?);
        }
l3 });
        if (!rt::truthy(&v_words) || rt::gt(&V::int(rt::len(&v_words)?), &V::Int(5))? || { let mut r5 = false;
        'g5: for x6 in rt::iter(&v_words)? {
        let v_word = x6;
        if rt::contains(&rt::g(n::G_OWN_VERB), &v_word)? { r5 = true; break 'g5; }
        }
r5 }) {
            return Ok(rt::k(K + 0 /*  */).clone());
        }
        return Ok(v_core.clone());
    }
    if (!rt::truthy(&v_head) && !rt::truthy(&v_tail)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_words = V::list({ let mut l7: Vec<V> = Vec::new();
    for x8 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 1 /* [A-Za-z']+ */).clone(), v_core.clone()], &[])?)? {
    let v_word = x8;
    l7.push(rt::lower(&v_word)?);
    }
l7 });
    if (!rt::truthy(&v_words) || rt::gt(&V::int(rt::len(&v_words)?), &V::Int(5))?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if { let mut r9 = false;
    'g9: for x10 in rt::iter(&v_words)? {
    let v_word = x10;
    if rt::contains(&rt::g(n::G_OWN_VERB), &v_word)? { r9 = true; break 'g9; }
    }
r9 } {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(v_core.clone());
}
static SIG__the_second_thing: rt::Sig = rt::Sig { name: "_the_second_thing", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether a correction line names the value it means, or marks itself as a correction.
///
/// "no i mean my hip", "sorry, it's the 3rd" and "i meant the back one" mark it themselves.
/// The bare "its X" does not: it is the commonest way to start the next thing said, and the
/// "not" with a value in front of it ("its Preeya not Priya") is the one markerless shape that
/// can only be a correction.
pub fn _says_which_value_is_meant(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_rest = V::Undef;
    if rt::truthy(&rt::method(&rt::g(n::G_CORRECTION_MARKER), "match", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    v_rest = rt::method(&rt::g(n::G_CORRECTION_HEAD), "match", &[v_line.clone()], &[])?;
    if !rt::truthy(&v_rest) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_VALUE_IN_FRONT_OF_NOT), "search", &[rt::slice(&v_line, &rt::method(&v_rest, "end", &[], &[])?, &V::None, &V::None)?], &[])?)));
}
static SIG__says_which_value_is_meant: rt::Sig = rt::Sig { name: "_says_which_value_is_meant", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// What the earlier line says is wrong with its thing, or "".
pub fn _the_fault_to_lend(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_previous = a[0].clone();
    let mut v_found = V::Undef;
    v_found = rt::method(&rt::g(n::G_A_FAULT_TO_LEND), "search", &[rt::str(&{ let o11 = v_previous.clone(); if rt::truthy(&o11) { o11 } else { rt::k(K + 0 /*  */).clone() } })], &[])?;
    return Ok(if rt::truthy(&v_found) { rt::method(&v_found, "group", &[V::Int(1)], &[])? } else { rt::k(K + 0 /*  */).clone() });
}
static SIG__the_fault_to_lend: rt::Sig = rt::Sig { name: "_the_fault_to_lend", params: &["previous"], positional: 1, vararg: false, kwarg: false };

/// The determiner and adjective standing where a noun should be, or None.
///
/// "the cold ones", "the broken one", "the ones at the front": the noun is not missing from
/// the language, it is missing from this line, so nothing in it is a subject of its own.
pub fn _a_stand_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_lead = V::Undef;
    if !rt::isa(&v_text, &[B::str]) {
        return Ok(V::None);
    }
    'l13: for x12 in rt::iter(&rt::method(&rt::g(n::G_A_STAND_IN), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x12;
        v_lead = rt::method(&v_match, "group", &[V::Int(2)], &[])?;
        if (!rt::is_none(&v_lead) && !rt::contains(&rt::g(n::G_STAND_IN_WORDS), &rt::lower(&v_lead)?)?) {
            continue 'l13;
        }
        if (!rt::is_none(&v_lead) && rt::contains(&rt::g(n::G_STAND_IN_SELECTORS), &rt::lower(&v_lead)?)?) {
            continue 'l13;
        }
        return Ok({ let mut d14 = rt::Dict::default();
rt::dict_put(&mut d14, rt::k(K + 2 /* word */).clone(), rt::lower(&rt::method(&v_match, "group", &[V::Int(3)], &[])?)?)?;
rt::dict_put(&mut d14, rt::k(K + 3 /* at */).clone(), rt::method(&v_match, "start", &[V::Int(3)], &[])?)?;
rt::dict_put(&mut d14, rt::k(K + 4 /* end */).clone(), rt::method(&v_match, "end", &[V::Int(3)], &[])?)?;
rt::dict_put(&mut d14, rt::k(K + 5 /* lead */).clone(), rt::lower(&{ let o15 = v_lead.clone(); if rt::truthy(&o15) { o15 } else { rt::k(K + 0 /*  */).clone() } })?)?;
V::dict(d14) });
    }
    return Ok(V::None);
}
static SIG__a_stand_in: rt::Sig = rt::Sig { name: "_a_stand_in", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The many of a thing's name: a stand-in for several of them reads as them.
pub fn _plural_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    let mut v_head = V::Undef;
    let mut v__ = V::Undef;
    let mut v_last = V::Undef;
    let mut v_word = V::Undef;
    let mut v_many = V::Undef;
    let w16 = rt::method(&v_phrase, "rpartition", &[rt::k(K + 6 /*   */).clone()], &[])?;
    let u16 = rt::unpack(&w16, 3)?;
    v_head = u16[0].clone();
    v__ = u16[1].clone();
    v_last = u16[2].clone();
    v_word = { let o17 = v_last.clone(); if rt::truthy(&o17) { o17 } else { v_phrase.clone() } };
    v_many = self::_a_plural_word(&[v_word.clone()])?;
    return Ok(if rt::truthy(&v_head) { rt::add(&rt::add(&v_head, rt::k(K + 6 /*   */))?, &v_many)? } else { v_many.clone() });
}
static SIG__plural_of: rt::Sig = rt::Sig { name: "_plural_of", params: &["phrase"], positional: 1, vararg: false, kwarg: false };

pub fn _a_plural_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_lower = V::Undef;
    v_lower = rt::lower(&v_word)?;
    if rt::truthy(&rt::method(&v_lower, "endswith", &[rt::k(K + 7 /* ss */).clone()], &[])?) {
        return Ok(rt::add(&v_word, rt::k(K + 8 /* es */))?);
    }
    if rt::truthy(&rt::method(&v_lower, "endswith", &[rt::k(K + 9 /* s */).clone()], &[])?) {
        return Ok(v_word.clone());
    }
    if rt::truthy(&rt::method(&v_lower, "endswith", &[rt::k(K + 10).clone()], &[])?) {
        return Ok(rt::add(&v_word, rt::k(K + 8 /* es */))?);
    }
    if (rt::truthy(&rt::method(&v_lower, "endswith", &[rt::k(K + 11 /* y */).clone()], &[])?) && rt::gt(&V::int(rt::len(&v_lower)?), &V::Int(1))? && !rt::contains(rt::k(K + 12 /* aeiou */), &rt::index(&v_lower, &V::Int(-2))?)?) {
        return Ok(rt::add(&rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?, rt::k(K + 13 /* ies */))?);
    }
    return Ok(rt::add(&v_word, rt::k(K + 9 /* s */))?);
}
static SIG__a_plural_word: rt::Sig = rt::Sig { name: "_a_plural_word", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// One of a thing the person named in the many: "the small one" after "two kittens".
pub fn _singular_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    let mut v_head = V::Undef;
    let mut v__ = V::Undef;
    let mut v_last = V::Undef;
    let mut v_word = V::Undef;
    let mut v_one = V::Undef;
    let w18 = rt::method(&v_phrase, "rpartition", &[rt::k(K + 6 /*   */).clone()], &[])?;
    let u18 = rt::unpack(&w18, 3)?;
    v_head = u18[0].clone();
    v__ = u18[1].clone();
    v_last = u18[2].clone();
    v_word = { let o19 = v_last.clone(); if rt::truthy(&o19) { o19 } else { v_phrase.clone() } };
    v_one = self::_a_singular_word(&[v_word.clone()])?;
    return Ok(if rt::truthy(&v_head) { rt::add(&rt::add(&v_head, rt::k(K + 6 /*   */))?, &v_one)? } else { v_one.clone() });
}
static SIG__singular_of: rt::Sig = rt::Sig { name: "_singular_of", params: &["phrase"], positional: 1, vararg: false, kwarg: false };

pub fn _a_singular_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_lower = V::Undef;
    v_lower = rt::lower(&v_word)?;
    if (rt::truthy(&rt::method(&v_lower, "endswith", &[rt::k(K + 13 /* ies */).clone()], &[])?) && rt::gt(&V::int(rt::len(&v_lower)?), &V::Int(3))?) {
        return Ok(rt::add(&rt::slice(&v_word, &V::None, &V::Int(-3), &V::None)?, rt::k(K + 11 /* y */))?);
    }
    if rt::truthy(&rt::method(&v_lower, "endswith", &[rt::k(K + 14).clone()], &[])?) {
        return Ok(rt::slice(&v_word, &V::None, &V::Int(-2), &V::None)?);
    }
    if (rt::truthy(&rt::method(&v_lower, "endswith", &[rt::k(K + 9 /* s */).clone()], &[])?) && !rt::truthy(&rt::method(&v_lower, "endswith", &[rt::k(K + 7 /* ss */).clone()], &[])?)) {
        return Ok(rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?);
    }
    return Ok(v_word.clone());
}
static SIG__a_singular_word: rt::Sig = rt::Sig { name: "_a_singular_word", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The last thing the person named that a bare "one"/"ones" could stand for, or "".
///
/// A plural stand-in ("the cold ones") needs a thing the line said in the many, so a later line
/// that named one thing does not take the walk back off the line that named several.
pub fn _the_noun_to_lend(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_plural = a[1].clone();
    let mut v_earlier = V::Undef;
    let mut v_line = V::Undef;
    let mut v_entities = V::Undef;
    let mut v_name = V::Undef;
    let mut v_kind = V::Undef;
    'l21: for x20 in rt::iter(&rt::b(B::reversed, &[self::_user_lines(&[v_memory.clone(), V::Int(3)])?], &[])?)? {
        v_earlier = x20;
        v_line = crate::understanding::normalize::normalise(&[v_earlier.clone()])?;
        v_entities = V::list({ let mut l22: Vec<V> = Vec::new();
        for x23 in rt::iter(&crate::understanding::topics::detect_entities(&[v_line.clone(), V::None])?)? {
        let v_entity = x23;
        if !rt::isa(&v_entity, &[B::dict]) { continue; }
        l22.push(v_entity.clone());
        }
l22 });
        let w24 = crate::understanding::references::_target(&[v_line.clone(), v_entities.clone(), V::None])?;
        let u24 = rt::unpack(&w24, 2)?;
        v_name = u24[0].clone();
        v_kind = u24[1].clone();
        if (!rt::eq_str(&v_kind, "thing") || !rt::isa(&v_name, &[B::str]) || rt::lt(&V::int(rt::len(&v_name)?), &V::Int(3))?) {
            continue 'l21;
        }
        if rt::contains(&rt::g(n::G_STAND_IN_NOT_THINGS), &rt::lower(&v_name)?)? {
            continue 'l21;
        }
        if (rt::truthy(&v_plural) && !rt::truthy(&rt::method(&rt::index(&rt::split(&rt::lower(&v_name)?)?, &V::Int(-1))?, "endswith", &[rt::k(K + 9 /* s */).clone()], &[])?)) {
            continue 'l21;
        }
        return Ok(v_name.clone());
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__the_noun_to_lend: rt::Sig = rt::Sig { name: "_the_noun_to_lend", params: &["memory", "plural"], positional: 2, vararg: false, kwarg: false };

/// The line with the earlier line's thing standing where "one"/"ones" is, and that noun.
///
/// "" and "" when there is no stand-in or nothing of the person's own to lend it.
pub fn _with_the_noun_lent(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_stand = V::Undef;
    let mut v_noun = V::Undef;
    v_stand = self::_a_stand_in(&[v_text.clone()])?;
    if !rt::truthy(&v_stand) {
        return Ok(rt::k(K + 16).clone());
    }
    v_noun = self::_the_noun_to_lend(&[v_memory.clone(), V::Bool(rt::eq_str(&rt::index(&v_stand, rt::k(K + 2 /* word */))?, "ones"))])?;
    if !rt::truthy(&v_noun) {
        return Ok(rt::k(K + 16).clone());
    }
    if rt::eq_str(&rt::index(&v_stand, rt::k(K + 2 /* word */))?, "ones") {
        v_noun = self::_plural_of(&[v_noun.clone()])?;
    } else {
        v_noun = self::_singular_of(&[v_noun.clone()])?;
    }
    return Ok(V::tuple(vec![rt::add(&rt::add(&rt::slice(&v_text, &V::None, &rt::index(&v_stand, rt::k(K + 3 /* at */))?, &V::None)?, &v_noun)?, &rt::slice(&v_text, &rt::index(&v_stand, rt::k(K + 4 /* end */))?, &V::None, &V::None)?)?, v_noun.clone()]));
}
static SIG__with_the_noun_lent: rt::Sig = rt::Sig { name: "_with_the_noun_lent", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when what the line was read as naming is a word for how a thing is, not a thing.
///
/// "the cold ones are only the two at the front" read as health on the word "cold" alone: the
/// adjective had become the subject, and a card answered the head cold it named. A word the line
/// only brushed against ("the new one is a bit too wide" reads on "door") is not a subject, and
/// the line is left as the follow-up it already was.
pub fn _a_describing_word_is_the_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_read = a[0].clone();
    let mut v_word = V::Undef;
    let mut v_weight = V::Undef;
    let mut v_things = V::Undef;
    'l27: for x25 in rt::iter(&{ let o26 = rt::get(&v_read, rt::k(K + 18 /* topic_from */))?; if rt::truthy(&o26) { o26 } else { V::list(vec![]) } })? {
        let w28 = x25;
        let u28 = rt::unpack(&w28, 2)?;
        v_word = u28[0].clone();
        v_weight = u28[1].clone();
        if (rt::ge(&v_weight, &V::Int(2))? && rt::contains(&rt::g(n::G_A_DESCRIBING_SUBJECT), &rt::lower(&rt::str(&v_word))?)?) {
            return Ok(V::Bool(true));
        }
    }
    v_things = V::list({ let mut l29: Vec<V> = Vec::new();
    for x30 in rt::iter(&{ let o31 = rt::get(&v_read, rt::k(K + 19 /* entities */))?; if rt::truthy(&o31) { o31 } else { V::list(vec![]) } })? {
    let v_entity = x30;
    if !rt::eq_str(&rt::get(&v_entity, rt::k(K + 20 /* type */))?, "thing") { continue; }
    l29.push(rt::lower(&rt::str(&{ let o32 = rt::get(&v_entity, rt::k(K + 21 /* text */))?; if rt::truthy(&o32) { o32 } else { rt::k(K + 0 /*  */).clone() } }))?);
    }
l29 });
    return Ok(V::Bool((rt::truthy(&v_things) && { let mut r35 = true;
    'g35: for x36 in rt::iter(&v_things)? {
    let v_thing = x36;
    if !rt::contains(&rt::g(n::G_A_DESCRIBING_SUBJECT), &v_thing)? { r35 = false; break 'g35; }
    }
r35 })));
}
static SIG__a_describing_word_is_the_subject: rt::Sig = rt::Sig { name: "_a_describing_word_is_the_subject", params: &["read"], positional: 1, vararg: false, kwarg: false };

/// {"word", "noun"} for a stand-in in this line, or None when the line has none.
///
/// `noun` is the thing lent to the line, so it is only ever set on the reading that took one.
pub fn _stand_in_here(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_stand = V::Undef;
    v_stand = self::_a_stand_in(&[v_text.clone()])?;
    if !rt::truthy(&v_stand) {
        return Ok(V::None);
    }
    return Ok({ let mut d37 = rt::Dict::default();
rt::dict_put(&mut d37, rt::k(K + 2 /* word */).clone(), rt::index(&v_stand, rt::k(K + 2 /* word */))?)?;
rt::dict_put(&mut d37, rt::k(K + 22 /* noun */).clone(), V::None)?;
V::dict(d37) });
}
static SIG__stand_in_here: rt::Sig = rt::Sig { name: "_stand_in_here", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The line with the earlier line's fault on the end of its own name, or "".
///
/// Only the line right after the one that said the fault, only the person's own earlier line,
/// and only when this line would otherwise name a thing with nothing said of it.
pub fn _with_the_fault_lent(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_core = V::Undef;
    let mut v_fault = V::Undef;
    let mut v_earlier = V::Undef;
    let mut v_found = V::Undef;
    v_core = self::_the_second_thing(&[v_text.clone()])?;
    if !rt::truthy(&v_core) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_fault = rt::k(K + 0 /*  */).clone();
    'l39: for x38 in rt::iter(&rt::b(B::reversed, &[self::_user_lines(&[v_memory.clone(), V::Int(3)])?], &[])?)? {
        v_earlier = x38;
        v_found = self::_the_fault_to_lend(&[v_earlier.clone()])?;
        if rt::truthy(&v_found) {
            v_fault = v_found.clone();
            break 'l39;
        }
        if !rt::truthy(&self::_the_second_thing(&[v_earlier.clone()])?) {
            break 'l39;
        }
    }
    if !rt::truthy(&v_fault) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_FAULT_TO_LEND), "search", &[v_core.clone()], &[])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(rt::add(&rt::add(&v_core, rt::k(K + 6 /*   */))?, &v_fault)?);
}
static SIG__with_the_fault_lent: rt::Sig = rt::Sig { name: "_with_the_fault_lent", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

pub fn _turns(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 23 /* turns */))? } else { V::None };
    return Ok(if rt::isa(&v_turns, &[B::list]) { v_turns.clone() } else { V::list(vec![]) });
}
static SIG__turns: rt::Sig = rt::Sig { name: "_turns", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The user's last `limit` lines, oldest first.
pub fn _user_lines(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_limit = a[1].clone();
    let mut v_lines = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_text = V::Undef;
    v_lines = V::list(vec![]);
    'l41: for x40 in rt::iter(&rt::b(B::reversed, &[self::_turns(&[v_memory.clone()])?], &[])?)? {
        v_turn = x40;
        v_text = if rt::isa(&v_turn, &[B::dict]) { rt::get(&v_turn, rt::k(K + 24 /* user */))? } else { V::None };
        if (rt::isa(&v_text, &[B::str]) && rt::truthy(&rt::strip(&v_text)?)) {
            let _ = rt::method(&v_lines, "append", &[v_text.clone()], &[])?;
            if rt::ge(&V::int(rt::len(&v_lines)?), &v_limit)? {
                break 'l41;
            }
        }
    }
    return Ok(rt::b(B::list, &[rt::b(B::reversed, &[v_lines.clone()], &[])?], &[])?);
}
static SIG__user_lines: rt::Sig = rt::Sig { name: "_user_lines", params: &["memory", "limit"], positional: 2, vararg: false, kwarg: false };

/// The entities a pronoun can point at.
///
/// A thing, a place, a person or a title always counts. A cap from the start of a line counts
/// only when it reads as a name: "Two weeks in September" starts with a cap that is not a
/// name, and "We've got 12,000 so far" must not become the thing a later "it" points at.
pub fn _pointable(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_entities = a[0].clone();
    let mut v_kept = V::Undef;
    let mut v_entity = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_word = V::Undef;
    v_kept = V::list(vec![]);
    'l43: for x42 in rt::iter(&v_entities)? {
        v_entity = x42;
        let p44_0 = rt::get(&v_entity, rt::k(K + 20 /* type */))?;
        let p44_1 = rt::lower(&rt::str(&rt::method(&v_entity, "get", &[rt::k(K + 21 /* text */).clone(), rt::k(K + 0 /*  */).clone()], &[])?))?;
        v_kind = p44_0;
        v_word = p44_1;
        if rt::contains(rt::k(K + 25), &v_kind)? {
            let _ = rt::method(&v_kept, "append", &[v_entity.clone()], &[])?;
        } else {
            if (rt::eq_str(&v_kind, "name") && !rt::contains(&v_word, rt::k(K + 27 /* ' */))? && !rt::contains(&rt::g(crate::understanding::topics::n::G_COMMON_WORDS), &v_word)?) {
                let _ = rt::method(&v_kept, "append", &[v_entity.clone()], &[])?;
            }
        }
    }
    return Ok(v_kept.clone());
}
static SIG__pointable: rt::Sig = rt::Sig { name: "_pointable", params: &["entities"], positional: 1, vararg: false, kwarg: false };

/// The earlier line a pronoun in the next turn points at: the nearest one that names
/// something. A line that only leans on the line before it ("its worse when i lie down",
/// "what should i do?") does not take the thing being talked about away, so the search
/// carries on past it: "should i see someone about it" still means the heartburn.
pub fn _pointed_at(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_history = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_read = V::Undef;
    let mut v_entities = V::Undef;
    'l46: for x45 in rt::iter(&rt::b(B::reversed, &[v_history.clone()], &[])?)? {
        v_text = x45;
        v_read = crate::understanding::normalize::normalise(&[v_text.clone()])?;
        v_entities = self::_pointable(&[crate::understanding::topics::detect_entities(&[v_read.clone(), V::None])?])?;
        if rt::truthy(&v_entities) {
            return Ok(V::tuple(vec![v_read.clone(), v_entities.clone()]));
        }
    }
    return Ok(V::tuple(vec![V::None, V::list(vec![])]));
}
static SIG__pointed_at: rt::Sig = rt::Sig { name: "_pointed_at", params: &["history"], positional: 1, vararg: false, kwarg: false };

/// The line the conversation's stored topic came from, when the last few name nothing.
///
/// A follow-up that points at something ("will they survive that") looks past the last line
/// when that line names nothing. The search only reads the last few lines, so in a long chat
/// the subject itself can have aged out of it: after five turns on tomatoes, "im away for 2
/// weeks in august" named nothing and "will they survive that" pointed at the August line
/// instead of the tomatoes. The store keeps the line the topic came from (`of`), which is
/// what a person means when nothing nearer names a thing.
pub fn _the_recorded_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_record = V::Undef;
    let mut v_key = V::Undef;
    let mut v_line = V::Undef;
    let mut v_read = V::Undef;
    let mut v_entities = V::Undef;
    v_record = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 28 /* topic */))? } else { V::None };
    if !rt::isa(&v_record, &[B::dict]) {
        return Ok(V::tuple(vec![V::None, V::list(vec![])]));
    }
    'l48: for x47 in rt::iter(rt::k(K + 29))? {
        v_key = x47;
        v_line = rt::get(&v_record, &v_key)?;
        if (!rt::isa(&v_line, &[B::str]) || !rt::truthy(&rt::strip(&v_line)?)) {
            continue 'l48;
        }
        v_read = crate::understanding::normalize::normalise(&[v_line.clone()])?;
        v_entities = self::_pointable(&[crate::understanding::topics::detect_entities(&[v_read.clone(), V::None])?])?;
        if rt::truthy(&v_entities) {
            return Ok(V::tuple(vec![v_read.clone(), v_entities.clone()]));
        }
    }
    return Ok(V::tuple(vec![V::None, V::list(vec![])]));
}
static SIG__the_recorded_subject: rt::Sig = rt::Sig { name: "_the_recorded_subject", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The topic the conversation has been on: the topic of the most recent line that names
/// one. "is that enough" names nothing, so it is still about the fitness plan two lines up;
/// a line that merely mentions something at the edge does not take the conversation over.
pub fn _recent_topic(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_lines = a[0].clone();
    let mut v_best = V::Undef;
    let mut v_index = V::Undef;
    let mut v_text = V::Undef;
    let mut v_read = V::Undef;
    let mut v_topic = V::Undef;
    let mut v_score = V::Undef;
    let mut v_key = V::Undef;
    v_best = V::None;
    'l50: for x49 in rt::iter(&rt::b(B::enumerate, &[v_lines.clone()], &[])?)? {
        let w51 = x49;
        let u51 = rt::unpack(&w51, 2)?;
        v_index = u51[0].clone();
        v_text = u51[1].clone();
        v_read = crate::understanding::normalize::normalise(&[v_text.clone()])?;
        let w52 = crate::understanding::topics::detect_topic(&[v_read.clone(), V::None, crate::understanding::topics::detect_entities(&[v_read.clone(), V::None])?, V::None])?;
        let u52 = rt::unpack(&w52, 2)?;
        v_topic = u52[0].clone();
        v_score = u52[1].clone();
        if (rt::truthy(&v_topic) && rt::ge(&v_score, &rt::g(n::G_CARRY_TOPIC))?) {
            v_key = V::tuple(vec![v_score.clone(), rt::neg(&v_index)?]);
            if (rt::is_none(&v_best) || rt::gt(&v_key, &rt::index(&v_best, &V::Int(0))?)?) {
                v_best = V::tuple(vec![v_key.clone(), v_topic.clone()]);
            }
        }
    }
    return Ok(if rt::truthy(&v_best) { rt::index(&v_best, &V::Int(1))? } else { V::None });
}
static SIG__recent_topic: rt::Sig = rt::Sig { name: "_recent_topic", params: &["lines"], positional: 1, vararg: false, kwarg: false };

pub fn _changes_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_padded = V::Undef;
    v_padded = rt::add(&rt::add(rt::k(K + 6 /*   */), &rt::index(&v_line, rt::k(K + 30 /* norm_text */))?)?, rt::k(K + 6 /*   */))?;
    if { let mut r53 = false;
    'g53: for x54 in rt::iter(&rt::g(n::G_SHIFTS))? {
    let v_cue = x54;
    if rt::contains(&v_padded, &v_cue)? { r53 = true; break 'g53; }
    }
r53 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_SHIFT_ACTUALLY), "search", &[rt::index(&v_line, rt::k(K + 30 /* norm_text */))?], &[])?)));
}
static SIG__changes_subject: rt::Sig = rt::Sig { name: "_changes_subject", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// Whether the line says one of the words only the bot has: "model", "hobbies", "bot".
pub fn _names_a_bot_noun(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    return Ok(V::Bool({ let mut r55 = false;
    'g55: for x56 in rt::iter(&v_words)? {
    let v_word = x56;
    if rt::contains(&rt::g(n::G_BOT_NOUNS), &v_word)? { r55 = true; break 'g55; }
    }
r55 }));
}
static SIG__names_a_bot_noun: rt::Sig = rt::Sig { name: "_names_a_bot_noun", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// True when a bare "should i stop" is about the chat's own thing, not about the talk.
///
/// The kinds read a stop as a question about this chat only when the whole line is the stop
/// ("should i stop for a bit" and "the oil light came on, should i stop" are already left
/// alone), and in a chat a follow-up *is* the whole line: after "my knees hurt when i run" the
/// line is whether to stop the running, and the bot answered "You're not boring me. Take as
/// long as it needs." The chat before the line is what says which it is - the last turn this
/// reading already made of a stop, or a chat whose subject is the talk itself.
pub fn _a_stop_in_a_chat_about_something(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_before = V::Undef;
    let mut v_topic = V::Undef;
    v_said = if rt::isa(&v_norm, &[B::str]) { v_norm.clone() } else { rt::join(rt::k(K + 6 /*   */), { let mut l57: Vec<V> = Vec::new();
    for x58 in rt::iter(&{ let o59 = v_norm.clone(); if rt::truthy(&o59) { o59 } else { rt::k(K + 31).clone() } })? {
    let v_word = x58;
    l57.push(rt::str(&v_word));
    }
l57 })? };
    if !rt::truthy(&rt::method(&rt::g(n::G_PERSON_STOP), "fullmatch", &[rt::strip(&v_said)?], &[])?) {
        return Ok(V::Bool(false));
    }
    if (!rt::isa(&v_memory, &[B::dict]) || !rt::truthy(&v_memory)) {
        return Ok(V::Bool(false));
    }
    v_turns = rt::get(&v_memory, rt::k(K + 23 /* turns */))?;
    v_last = if (rt::isa(&v_turns, &[B::list]) && rt::truthy(&v_turns)) { rt::index(&v_turns, &V::Int(-1))? } else { V::None };
    if (rt::isa(&v_last, &[B::dict]) && rt::eq_str(&rt::str(&{ let o60 = rt::get(&v_last, rt::k(K + 33 /* module */))?; if rt::truthy(&o60) { o60 } else { rt::k(K + 0 /*  */).clone() } }), "keeping")) {
        return Ok(V::Bool(false));
    }
    if rt::isa(&v_last, &[B::dict]) {
        v_before = rt::str(&{ let o61 = rt::get(&v_last, rt::k(K + 24 /* user */))?; if rt::truthy(&o61) { o61 } else { rt::k(K + 0 /*  */).clone() } });
        if (rt::truthy(&rt::method(&rt::g(n::G_TALK_ASK), "search", &[v_before.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_PERSON_STOP), "match", &[rt::strip(&v_before)?], &[])?)) {
            return Ok(V::Bool(false));
        }
    }
    v_topic = rt::get(&v_memory, rt::k(K + 28 /* topic */))?;
    v_said = if rt::isa(&v_topic, &[B::dict]) { rt::b(B::set, &[{ let o62 = rt::get(&v_topic, rt::k(K + 34 /* words */))?; if rt::truthy(&o62) { o62 } else { V::list(vec![]) } }], &[])? } else { rt::b(B::set, &[], &[])? };
    return Ok(V::Bool((rt::truthy(&v_said) && !rt::meets(&v_said, &rt::g(n::G_CHAT_WORDS))?)));
}
static SIG__a_stop_in_a_chat_about_something: rt::Sig = rt::Sig { name: "_a_stop_in_a_chat_about_something", params: &["norm", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether a line that named no topic of its own is asking the bot about itself.
///
/// Two shapes ask it. The kinds already read one of them (`about_bot`: "do you remember what I
/// said", "can you see me"), and the plainest ones - a question whose first words are about the
/// bot - read as naming nothing at all: "do you have a name", "are you smart", "where are you",
/// "hows u", "what model are u".
///
/// Only a question counts, and only one that opens on the bot ("do you ...", "are your ...",
/// "where are you") rather than naming a thing first: "is that your coat" is a coat, and a line
/// that names a place or a person is about what it named ("what do you know about lisbon").
/// It is also only ever asked once the line has named no topic of its own, so "are you happy"
/// keeps its feelings and "can you help me with my tax" keeps the tax.
pub fn _about_the_bot(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_read = a[1].clone();
    let mut v_entities = a[2].clone();
    let mut v_words = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_bot_at = V::Undef;
    if rt::eq_str(&rt::get(&v_read, rt::k(K + 36 /* intent */))?, "about_bot") {
        return Ok(V::Bool(true));
    }
    if (!rt::eq_str(&rt::get(&v_read, rt::k(K + 38 /* kind */))?, "question") || rt::truthy(&v_entities)) {
        return Ok(V::Bool(false));
    }
    v_words = V::list({ let mut l63: Vec<V> = Vec::new();
    for x64 in rt::iter(&{ let o65 = rt::get(&v_line, rt::k(K + 34 /* words */))?; if rt::truthy(&o65) { o65 } else { V::list(vec![]) } })? {
    let v_word = x64;
    if !!rt::eq_str(&v_word, "|") { continue; }
    l63.push(v_word.clone());
    }
l63 });
    if rt::lt(&V::int(rt::len(&v_words)?), &V::Int(2))? {
        return Ok(V::Bool(false));
    }
    if (rt::eq_str(&rt::index(&v_words, &V::Int(0))?, "how") && rt::gt(&V::int(rt::len(&v_words)?), &V::Int(3))? && rt::contains(&rt::g(n::G_SECOND_PERSON), &rt::index(&v_words, &V::Int(2))?)? && rt::contains(&rt::g(n::G_DAY_VERBS), &rt::index(&v_words, &V::Int(1))?)?) {
        return Ok(V::Bool({ let mut r66 = false;
        'g66: for x67 in rt::iter(&rt::slice(&v_words, &V::Int(3), &V::None, &V::None)?)? {
        let v_word = x67;
        if rt::contains(&rt::g(n::G_DAY_WORDS), &v_word)? { r66 = true; break 'g66; }
        }
r66 }));
    }
    if rt::contains(&rt::g(n::G_SECOND_PERSON), &rt::index(&v_words, &V::Int(1))?)? {
        if rt::contains(&rt::g(n::G_COPULA_AUX), &rt::index(&v_words, &V::Int(0))?)? {
            v_rest = V::list({ let mut l68: Vec<V> = Vec::new();
            for x69 in rt::iter(&rt::slice(&v_words, &V::Int(2), &V::None, &V::None)?)? {
            let v_word = x69;
            if !!rt::contains(&rt::g(n::G_AFTER_BOT_FILLER), &v_word)? { continue; }
            l68.push(v_word.clone());
            }
l68 });
            return Ok({ let o71 = V::Bool(!rt::truthy(&v_rest)); if rt::truthy(&o71) { o71 } else { { let o70 = V::Bool(rt::contains(&rt::g(n::G_BOT_STATE), &rt::index(&v_rest, &V::Int(0))?)?); if rt::truthy(&o70) { o70 } else { self::_names_a_bot_noun(&[v_words.clone()])? } } } });
        }
        return Ok(V::Bool((rt::contains(&rt::g(n::G_MODAL_WORDS), &rt::index(&v_words, &V::Int(0))?)? && { let c72_0 = V::Int(2); let c72_1 = V::int(rt::len(&v_words)?); rt::lt(&c72_0, &c72_1)? && { let c72_2 = V::Int(4); rt::le(&c72_1, &c72_2)? } } && rt::contains(&rt::g(n::G_BOT_STATE), &rt::index(&v_words, &V::Int(2))?)?)));
    }
    if !(rt::contains(&rt::g(n::G_ASKING_WORDS), &rt::index(&v_words, &V::Int(0))?)? && { let mut r73 = false;
    'g73: for x74 in rt::iter(&rt::slice(&v_words, &V::None, &V::Int(4), &V::None)?)? {
    let v_word = x74;
    if rt::contains(&rt::g(n::G_SECOND_PERSON), &v_word)? { r73 = true; break 'g73; }
    }
r73 }) {
        return Ok(V::Bool(false));
    }
    if rt::eq_str(&rt::index(&v_words, &V::Int(0))?, "who") {
        return Ok(V::Bool((rt::contains(&rt::g(n::G_SECOND_PERSON), &rt::index(&v_words, &V::Int(-1))?)? || rt::contains(&rt::g(n::G_WHO_ENDS), &rt::index(&v_words, &V::Int(-1))?)?)));
    }
    v_bot_at = 'n75: {     for x76 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
    let u77 = rt::unpack(&x76, 2)?;
    let v_index = u77[0].clone();
    let v_word = u77[1].clone();
    if !rt::contains(&rt::g(n::G_SECOND_PERSON), &v_word)? { continue; }
    break 'n75 v_index.clone();
    }
rt::exhausted()? };
    if { let mut r78 = false;
    'g78: for x79 in rt::iter(&rt::slice(&v_words, &V::Int(1), &v_bot_at, &V::None)?)? {
    let v_word = x79;
    if rt::contains(&rt::g(n::G_HYPOTHETICAL), &v_word)? { r78 = true; break 'g78; }
    }
r78 } {
        return Ok(V::Bool(false));
    }
    v_rest = V::list({ let mut l80: Vec<V> = Vec::new();
    for x81 in rt::iter(&rt::slice(&v_words, &rt::add(&v_bot_at, &V::Int(1))?, &V::None, &V::None)?)? {
    let v_word = x81;
    if !!rt::contains(&rt::g(n::G_AFTER_BOT_FILLER), &v_word)? { continue; }
    l80.push(v_word.clone());
    }
l80 });
    if (rt::truthy(&v_rest) && rt::contains(&rt::g(n::G_MEANING_WORDS), &rt::index(&v_rest, &V::Int(0))?)? && { let mut r82 = true;
    'g82: for x83 in rt::iter(&rt::slice(&v_rest, &V::Int(1), &V::None, &V::None)?)? {
    let v_word = x83;
    if !rt::contains(&rt::g(n::G_MEANING_TAIL), &v_word)? { r82 = false; break 'g82; }
    }
r82 }) {
        return Ok(V::Bool(true));
    }
    if rt::gt(&V::int(rt::len(&v_words)?), &V::Int(5))? {
        return Ok(V::Bool(false));
    }
    return Ok({ let o85 = V::Bool(!rt::truthy(&v_rest)); if rt::truthy(&o85) { o85 } else { { let o84 = V::Bool(rt::contains(&rt::g(n::G_BOT_STATE), &rt::index(&v_rest, &V::Int(0))?)?); if rt::truthy(&o84) { o84 } else { self::_names_a_bot_noun(&[v_words.clone()])? } } } });
}
static SIG__about_the_bot: rt::Sig = rt::Sig { name: "_about_the_bot", params: &["line", "read", "entities"], positional: 3, vararg: false, kwarg: false };

/// Whether the words in front of a worn-out word leave the speaker as its subject.
///
/// "im buggered", "i am totally buggered" and "i really am buggered" are the person speaking;
/// "we are buggered" is not, and "the kids have knackered me" has the kids for its subject.
pub fn _the_speaker_is_the_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_between = a[0].clone();
    let mut v_rest = V::Undef;
    v_rest = V::list({ let mut l86: Vec<V> = Vec::new();
    for x87 in rt::iter(&v_between)? {
    let v_word = x87;
    if !(rt::truthy(&rt::method(&v_word, "isalnum", &[], &[])?) && !rt::contains(&rt::g(n::G_NOT_A_SUBJECT), &v_word)?) { continue; }
    l86.push(v_word.clone());
    }
l86 });
    return Ok(V::Bool((rt::eq(&V::int(rt::len(&v_rest)?), &V::Int(1)) && rt::contains(&rt::g(n::G_SPEAKER_SUBJECTS), &rt::index(&v_rest, &V::Int(0))?)?)));
}
static SIG__the_speaker_is_the_subject: rt::Sig = rt::Sig { name: "_the_speaker_is_the_subject", params: &["between"], positional: 1, vararg: false, kwarg: false };

/// The sense of "knackered" that the owner in the line gives it.
///
/// The owner is the thing or person the state is said *about*: "my washing machine is
/// knackered" is a machine that is broken, and "im knackered" names nothing and is a person
/// who is worn out. A person named first ("the kids have knackered me") is the worn-out one:
/// nothing is broken.
///
/// It is not enough for a thing to be named somewhere earlier in the line. "just got back from
/// a night shift, knackered" is the person worn out, and the shift is not being called broken;
/// so the owner has to be the subject of the clause the word sits in - between the owner and
/// the word there may be nothing but the verb that carries the state and a measure or two, and
/// a comma in between ends the clause and the claim with it.
///
/// The worn-out sense is handed on as the word the rest of the bot knows for it
/// (`WORN_OUT_OF_A_PERSON`): "buggered" is not on any answers module's list of tired words, so
/// left as typed it reached the cheerful pool instead of the tiredness card.
pub fn _a_word_that_depends_on_the_owner(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_plain = a[0].clone();
    let mut v_entities = a[1].clone();
    let mut v_state_owner = a[2].clone();
    let mut v_things = V::Undef;
    let mut v_people = V::Undef;
    let mut v_entity = V::Undef;
    let mut v_words_of = V::Undef;
    let mut v_words = V::Undef;
    let mut v_out = V::Undef;
    let mut v_at = V::Undef;
    let mut v_word = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_between = V::Undef;
    let mut v_whose = V::Undef;
    let mut v_back = V::Undef;
    let mut v_earlier = V::Undef;
    let mut v_low = V::Undef;
    let mut v_after = V::Undef;
    if !rt::truthy(&v_plain) {
        return Ok(v_plain.clone());
    }
    v_things = rt::b(B::set, &[], &[])?;
    v_people = rt::b(B::set, &[], &[])?;
    'l90: for x88 in rt::iter(&{ let o89 = v_entities.clone(); if rt::truthy(&o89) { o89 } else { rt::k(K + 31).clone() } })? {
        v_entity = x88;
        v_words_of = V::list({ let mut l91: Vec<V> = Vec::new();
        for x92 in rt::iter(&rt::split(&rt::method(&v_entity, "get", &[rt::k(K + 21 /* text */).clone(), rt::k(K + 0 /*  */).clone()], &[])?)?)? {
        let v_word = x92;
        l91.push(rt::lower(&v_word)?);
        }
l91 });
        if rt::eq_str(&rt::get(&v_entity, rt::k(K + 20 /* type */))?, "thing") {
            let _ = rt::method(&v_things, "update", &[v_words_of.clone()], &[])?;
        } else {
            if rt::eq_str(&rt::get(&v_entity, rt::k(K + 20 /* type */))?, "person") {
                let _ = rt::method(&v_people, "update", &[v_words_of.clone()], &[])?;
            }
        }
    }
    v_words = rt::split(&v_plain)?;
    v_out = V::list(vec![]);
    'l94: for x93 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w95 = x93;
        let u95 = rt::unpack(&w95, 2)?;
        v_at = u95[0].clone();
        v_word = u95[1].clone();
        v_bare = rt::lower(&rt::method(&v_word, "strip", &[rt::g(n::G_EDGE_PUNCTUATION)], &[])?)?;
        if !rt::contains(&rt::g(n::G_BROKEN_OF_A_THING), &v_bare)? {
            let _ = rt::method(&v_out, "append", &[v_word.clone()], &[])?;
            continue 'l94;
        }
        v_between = V::list(vec![]);
        v_whose = V::None;
        'l97: for x96 in rt::iter(&rt::b(B::range, &[rt::sub(&v_at, &V::Int(1))?, V::Int(-1), V::Int(-1)], &[])?)? {
            v_back = x96;
            v_earlier = rt::index(&v_words, &v_back)?;
            if { let mut r98 = false;
            'g98: for x99 in rt::iter(rt::k(K + 43 /* ,;:?!. */))? {
            let v_mark = x99;
            if rt::contains(&v_earlier, &v_mark)? { r98 = true; break 'g98; }
            }
r98 } {
                break 'l97;
            }
            v_low = rt::lower(&rt::method(&v_earlier, "strip", &[rt::g(n::G_EDGE_PUNCTUATION)], &[])?)?;
            if rt::contains(&v_things, &v_low)? {
                v_whose = rt::k(K + 15 /* thing */).clone();
                break 'l97;
            }
            if rt::contains(&v_people, &v_low)? {
                v_whose = rt::k(K + 42 /* person */).clone();
                break 'l97;
            }
            let _ = rt::method(&v_between, "append", &[v_low.clone()], &[])?;
        }
        if { let mut r100 = false;
        'g100: for x101 in rt::iter(&v_between)? {
        let v_word_ = x101;
        if rt::contains(&rt::g(n::G_OTHER_PRONOUNS), &v_word_)? { r100 = true; break 'g100; }
        }
r100 } {
            v_whose = V::None;
        } else {
            if (rt::is_none(&v_whose) && rt::truthy(&self::_the_speaker_is_the_subject(&[v_between.clone()])?)) {
                v_whose = rt::k(K + 42 /* person */).clone();
            }
        }
        v_after = V::list({ let mut l102: Vec<V> = Vec::new();
        for x103 in rt::iter(&rt::slice(&v_words, &rt::add(&v_at, &V::Int(1))?, &rt::add(&v_at, &V::Int(3))?, &V::None)?)? {
        let v_word_ = x103;
        l102.push(rt::lower(&rt::method(&v_word_, "strip", &[rt::g(n::G_EDGE_PUNCTUATION)], &[])?)?);
        }
l102 });
        if (rt::is_none(&v_whose) || { let mut r104 = false;
        'g104: for x105 in rt::iter(&v_after)? {
        let v_word_ = x105;
        if rt::contains(&rt::g(n::G_A_CONDITION_AFTER), &v_word_)? { r104 = true; break 'g104; }
        }
r104 }) {
            let _ = rt::method(&v_out, "append", &[v_word.clone()], &[])?;
        } else {
            if { let mut r106 = false;
            'g106: for x107 in rt::iter(&v_between)? {
            let v_word_ = x107;
            if rt::contains(&rt::g(n::G_A_CLAUSE_VERB), &v_word_)? { r106 = true; break 'g106; }
            }
r106 } {
                let _ = rt::method(&v_out, "append", &[v_word.clone()], &[])?;
            } else {
                if rt::eq_str(&v_whose, "thing") {
                    let _ = rt::method(&v_out, "append", &[rt::method(&v_word, "replace", &[rt::method(&v_word, "strip", &[rt::g(n::G_EDGE_PUNCTUATION)], &[])?, rt::k(K + 44 /* broken */).clone()], &[])?], &[])?;
                } else {
                    let _ = rt::method(&v_out, "append", &[rt::method(&v_word, "replace", &[rt::method(&v_word, "strip", &[rt::g(n::G_EDGE_PUNCTUATION)], &[])?, rt::index(&rt::g(n::G_WORN_OUT_OF_A_PERSON), &v_bare)?], &[])?], &[])?;
                }
            }
        }
    }
    return Ok(rt::method(rt::k(K + 6 /*   */), "join", &[v_out.clone()], &[])?);
}
static SIG__a_word_that_depends_on_the_owner: rt::Sig = rt::Sig { name: "_a_word_that_depends_on_the_owner", params: &["plain", "entities", "state_owner"], positional: 3, vararg: false, kwarg: false };

/// True when there is nothing before the line to have a view about.
///
/// The first line of a conversation is one thing; a line that follows "hi" or "thanks" is the
/// same. A line that follows anything with something in it is a follow-up whatever it looks
/// like - "im looking at two bikes" / "what would you suggest" is a question about the bikes -
/// so only a person's opening line is read as an opening.
pub fn _opens_the_conversation(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_previous = a[0].clone();
    if rt::is_none(&v_previous) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::le(&V::int(rt::len(&V::list({ let mut l108: Vec<V> = Vec::new();
    for x109 in rt::iter(&{ let o110 = rt::get(&v_previous, rt::k(K + 45 /* norm */))?; if rt::truthy(&o110) { o110 } else { V::list(vec![]) } })? {
    let v_word = x109;
    if !(rt::truthy(&v_word) && !rt::eq_str(&v_word, "|")) { continue; }
    l108.push(v_word.clone());
    }
l108 }))?), &V::Int(3))?));
}
static SIG__opens_the_conversation: rt::Sig = rt::Sig { name: "_opens_the_conversation", params: &["previous"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks the bot's view of something it has not named yet.
///
/// "what's your advice" and "anything you'd suggest" were search hedges: there is nothing named
/// to advise on, and the reply that helps is to ask what it is about. "what's your advice on my
/// cv" names the cv and keeps its own reading.
pub fn asks_with_nothing_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_rest = V::Undef;
    v_words = V::list({ let mut l111: Vec<V> = Vec::new();
    for x112 in rt::iter(&v_norm)? {
    let v_word = x112;
    if !(rt::truthy(&v_word) && !rt::eq_str(&v_word, "|")) { continue; }
    l111.push(v_word.clone());
    }
l111 });
    if !{ let mut r113 = false;
    'g113: for x114 in rt::iter(&v_words)? {
    let v_word = x114;
    if rt::contains(&rt::g(n::G_BOT_ASK_WORDS), &v_word)? { r113 = true; break 'g113; }
    }
r113 } {
        return Ok(V::Bool(false));
    }
    if !{ let mut r115 = false;
    'g115: for x116 in rt::iter(&v_words)? {
    let v_word = x116;
    if rt::contains(&rt::g(n::G_NOTHING_NAMED_VIEW_WORDS), &v_word)? { r115 = true; break 'g115; }
    }
r115 } {
        return Ok(V::Bool(false));
    }
    v_rest = rt::sub(&rt::sub(&rt::sub(&rt::sub(&rt::b(B::set, &[v_words.clone()], &[])?, &rt::g(n::G_NOTHING_NAMED_ASK_WORDS))?, &rt::g(n::G_BOT_ASK_WORDS))?, &rt::g(n::G_NOTHING_NAMED_VIEW_WORDS))?, &rt::g(n::G_NOTHING_NAMED_FILLER))?;
    if rt::truthy(&v_rest) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!(rt::contains(rt::k(K + 46), &rt::index(&v_words, &V::Int(0))?)? && rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))? && rt::contains(&rt::g(n::G_BOT_ASK_WORDS), &rt::index(&v_words, &V::Int(1))?)?)));
}
static SIG_asks_with_nothing_named: rt::Sig = rt::Sig { name: "asks_with_nothing_named", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// True when the whole line asks whether the bot is there, e.g. "u up?" or "you around?".
///
/// A greeting ("hey there") is a greeting, not a presence check, so the line also has to
/// address the bot (you/u) or ask after anyone at all, or leave the person out entirely the
/// way people do when they are not sure anyone is reading: "still there?", "still up?".
pub fn _presence(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_dropped_subject = V::Undef;
    v_words = V::list({ let mut l117: Vec<V> = Vec::new();
    for x118 in rt::iter(&rt::index(&v_line, rt::k(K + 45 /* norm */))?)? {
    let v_word = x118;
    if !(rt::truthy(&v_word) && !rt::eq_str(&v_word, "|")) { continue; }
    l117.push(v_word.clone());
    }
l117 });
    if (rt::truthy(&v_words) && rt::contains(&rt::g(n::G_PRESENCE_GREETING), &rt::index(&v_words, &V::Int(0))?)?) {
        v_words = rt::slice(&v_words, &V::Int(1), &V::None, &V::None)?;
    }
    if (!rt::truthy(&v_words) || rt::gt(&V::int(rt::len(&v_words)?), &rt::g(n::G_PRESENCE_MAX))?) {
        return Ok(V::Bool(false));
    }
    if !{ let mut r119 = false;
    'g119: for x120 in rt::iter(&v_words)? {
    let v_word = x120;
    if rt::contains(&rt::g(n::G_PRESENCE_WORD), &v_word)? { r119 = true; break 'g119; }
    }
r119 } {
        return Ok(V::Bool(false));
    }
    v_asked = V::Bool({ let mut r121 = false;
    'g121: for x122 in rt::iter(&v_words)? {
    let v_word = x122;
    if (rt::contains(&rt::g(n::G_PRESENCE_SUBJECT), &v_word)? || rt::contains(&rt::g(n::G_PRESENCE_ASKER), &v_word)?) { r121 = true; break 'g121; }
    }
r121 });
    v_dropped_subject = V::Bool(rt::le(&V::int(rt::len(&v_words)?), &V::Int(2))?);
    if (!rt::truthy(&v_asked) && !rt::truthy(&v_dropped_subject)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r123 = true;
    'g123: for x124 in rt::iter(&v_words)? {
    let v_word = x124;
    if !(rt::contains(&rt::g(n::G_PRESENCE_WORD), &v_word)? || rt::contains(&rt::g(n::G_PRESENCE_SUBJECT), &v_word)? || rt::contains(&rt::g(n::G_PRESENCE_ASKER), &v_word)? || rt::contains(&rt::g(n::G_PRESENCE_FILLER), &v_word)?) { r123 = false; break 'g123; }
    }
r123 }));
}
static SIG__presence: rt::Sig = rt::Sig { name: "_presence", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the word here says how the talk should go rather than naming anything.
pub fn _a_manner(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_at = a[1].clone();
    let mut v_word = V::Undef;
    let mut v_back = V::Undef;
    v_word = rt::index(&v_norm, &v_at)?;
    if (rt::le(&V::int(rt::len(&v_word)?), &V::Int(4))? || !rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 47 /* ly */).clone()], &[])?) || rt::contains(&rt::g(n::G_NOT_MANNER), &v_word)?) {
        return Ok(V::Bool(false));
    }
    if rt::contains(&rt::g(n::G_MANNER_TALK), &v_word)? {
        return Ok(V::Bool(true));
    }
    v_back = rt::sub(&v_at, &V::Int(1))?;
    if (rt::ge(&v_back, &V::Int(0))? && rt::contains(&rt::g(n::G_MORE_WORDS), &rt::index(&v_norm, &v_back)?)?) {
        let z125 = V::Int(1);
        rt::isub(&mut v_back, &z125)?;
    }
    return Ok(V::Bool((rt::ge(&v_back, &V::Int(0))? && rt::contains(&rt::g(n::G_TALK_VERBS), &rt::index(&v_norm, &v_back)?)?)));
}
static SIG__a_manner: rt::Sig = rt::Sig { name: "_a_manner", params: &["norm", "at"], positional: 2, vararg: false, kwarg: false };

/// The words of a line that say something, with the words of manner taken out.
///
/// An intensifier goes with the manner word after it: "can we talk more privately" says nothing
/// about the world either.
pub fn _not_manner(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_left = V::Undef;
    let mut v_at = V::Undef;
    let mut v_word = V::Undef;
    v_left = rt::b(B::set, &[], &[])?;
    'l127: for x126 in rt::iter(&rt::b(B::enumerate, &[v_norm.clone()], &[])?)? {
        let w128 = x126;
        let u128 = rt::unpack(&w128, 2)?;
        v_at = u128[0].clone();
        v_word = u128[1].clone();
        if rt::truthy(&self::_a_manner(&[v_norm.clone(), v_at.clone()])?) {
            continue 'l127;
        }
        if (rt::contains(&rt::g(n::G_MORE_WORDS), &v_word)? && rt::lt(&rt::add(&v_at, &V::Int(1))?, &V::int(rt::len(&v_norm)?))? && rt::truthy(&self::_a_manner(&[v_norm.clone(), rt::add(&v_at, &V::Int(1))?])?)) {
            continue 'l127;
        }
        let _ = rt::method(&v_left, "add", &[v_word.clone()], &[])?;
    }
    return Ok(v_left.clone());
}
static SIG__not_manner: rt::Sig = rt::Sig { name: "_not_manner", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// True when the line says the person is the one holding it all up for everybody else.
///
/// A reading, not a reply: `memory["understood"]["a_load_carried"]` carries it, so one module
/// decides what a line like this is and every reader of the reading agrees.
pub fn a_load_carried(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_piece = V::Undef;
    let mut v_unhelped = V::Undef;
    let mut v_head = V::Undef;
    v_said = rt::method(rt::k(K + 6 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::str(&{ let o129 = v_text.clone(); if rt::truthy(&o129) { o129 } else { rt::k(K + 0 /*  */).clone() } }))?, "replace", &[rt::k(K + 48 /* ’ */).clone(), rt::k(K + 27 /* ' */).clone()], &[])?)?], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    v_said = rt::method(&v_said, "strip", &[rt::k(K + 49 /* '\"  */).clone()], &[])?;
    'l131: for x130 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 50 /* [.!?,;:]+|\\bbut\\b|\\bthough\\b */).clone(), v_said.clone()], &[])?)? {
        v_piece = x130;
        v_piece = rt::strip(&v_piece)?;
        if (!rt::truthy(&v_piece) || rt::truthy(&rt::method(&rt::g(n::G_ASKS_WHY_IT_IS), "match", &[v_piece.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_DOES_ALL_THEY_CAN), "search", &[v_piece.clone()], &[])?)) {
            continue 'l131;
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_WORK_SCOPE), "search", &[v_piece.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_HOME_SCOPE), "search", &[v_piece.clone()], &[])?)) {
            continue 'l131;
        }
        if rt::truthy(&rt::method(&rt::g(n::G_DOES_IT_RIGHT), "search", &[v_piece.clone()], &[])?) {
            continue 'l131;
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_RUNS_MYSELF_RAGGED), "search", &[v_piece.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_RUNS_THE_HOUSE), "search", &[v_piece.clone()], &[])?)) {
            return Ok(V::Bool(true));
        }
        if rt::truthy(&rt::method(&rt::g(n::G_HELPS_ME_NOT), "search", &[v_piece.clone()], &[])?) {
            return Ok(V::Bool(true));
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_LEANS_ON_THEM), "search", &[v_piece.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_DOES_IT_ALL), "search", &[v_piece.clone()], &[])?)) {
            return Ok(V::Bool(true));
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_NO_TIME_OFF), "search", &[v_piece.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_ALL_ON_THEM), "search", &[v_piece.clone()], &[])?)) {
            return Ok(V::Bool(true));
        }
        v_unhelped = rt::method(&rt::g(n::G_NO_ONE_HELPS), "search", &[v_piece.clone()], &[])?;
        if rt::truthy(&v_unhelped) {
            v_head = rt::slice(&v_piece, &V::None, &rt::method(&v_unhelped, "start", &[], &[])?, &V::None)?;
            if (rt::truthy(&rt::method(&rt::g(n::G_FIRST_PERSON_ANYWHERE), "search", &[v_head.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_THIRD_PERSON), "search", &[v_head.clone()], &[])?)) {
                return Ok(V::Bool(true));
            }
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_THE_ONE_WHO), "search", &[v_piece.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_EVERYTHING_AT_ONCE), "search", &[v_piece.clone()], &[])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG_a_load_carried: rt::Sig = rt::Sig { name: "a_load_carried", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line only asks whether the bot has a moment or whether they may ask.
pub fn _asks_for_a_moment(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_norm = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_last = V::Undef;
    let mut v_words = V::Undef;
    v_norm = V::list({ let mut l132: Vec<V> = Vec::new();
    for x133 in rt::iter(&rt::index(&v_line, rt::k(K + 45 /* norm */))?)? {
    let v_word = x133;
    if !(rt::truthy(&v_word) && !rt::eq_str(&v_word, "|")) { continue; }
    l132.push(v_word.clone());
    }
l132 });
    if (!rt::truthy(&v_norm) || rt::gt(&V::int(rt::len(&v_norm)?), &V::Int(9))?) {
        return Ok(V::Bool(false));
    }
    v_bare = rt::method(rt::k(K + 6 /*   */), "join", &[v_norm.clone()], &[])?;
    'l135: for x134 in rt::iter(&rt::g(n::G_ASK_PERMISSION))? {
        v_phrase = x134;
        if rt::contains(&v_bare, &v_phrase)? {
            v_rest = rt::split(&rt::method(&v_bare, "replace", &[v_phrase.clone(), rt::k(K + 6 /*   */).clone()], &[])?)?;
            v_last = rt::index(&rt::split(&v_phrase)?, &V::Int(-1))?;
            if rt::contains(&rt::g(n::G_TALK_VERBS), &v_last)? {
                v_rest = rt::add(&V::list(vec![v_last.clone()]), &v_rest)?;
            }
            if !rt::truthy(&rt::sub(&rt::sub(&rt::sub(&rt::sub(&self::_not_manner(&[v_rest.clone()])?, &rt::g(n::G_MOMENT_FILLER))?, &rt::g(n::G_MOMENT_WORDS))?, &rt::g(n::G_MOMENT_VERBS))?, &rt::g(n::G_PERMISSION_FILLER))?) {
                return Ok(V::Bool(true));
            }
            continue 'l135;
        }
    }
    'l136: loop {
        if !(rt::truthy(&v_norm) && rt::contains(&rt::g(n::G_PRESENCE_GREETING), &rt::index(&v_norm, &V::Int(0))?)?) { break 'l136; }
        let _ = rt::method(&v_norm, "pop", &[V::Int(0)], &[])?;
    }
    if (rt::gt(&V::int(rt::len(&v_norm)?), &V::Int(2))? && rt::contains(&rt::g(n::G_GREETING_PHRASE), &rt::method(rt::k(K + 6 /*   */), "join", &[rt::slice(&v_norm, &V::None, &V::Int(2), &V::None)?], &[])?)?) {
        v_norm = rt::slice(&v_norm, &V::Int(2), &V::None, &V::None)?;
    }
    v_words = rt::b(B::set, &[v_norm.clone()], &[])?;
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(false));
    }
    if (rt::meets(&v_words, &rt::g(n::G_ASK_FREE_WORDS))? && (rt::meets(&v_words, &rt::g(n::G_PRESENCE_SUBJECT))? || rt::le(&V::int(rt::len(&v_norm)?), &V::Int(2))?)) {
        return Ok(V::Bool(!rt::truthy(&rt::sub(&rt::sub(&self::_not_manner(&[v_norm.clone()])?, &rt::g(n::G_ASK_FREE_FILLER))?, &rt::g(n::G_ASK_FREE_WORDS))?)));
    }
    if (rt::contains(&rt::method(rt::k(K + 6 /*   */), "join", &[v_norm.clone()], &[])?, rt::k(K + 51 /* the time */))? && !(rt::meets(&rt::sub(&v_words, &rt::const_set(rt::k(K + 52), false))?, &rt::g(n::G_MOMENT_WORDS))? || rt::meets(&v_words, &rt::g(n::G_TALK_VERBS))?)) {
        return Ok(V::Bool(false));
    }
    if (rt::meets(&v_words, &rt::g(n::G_MOMENT_WORDS))? && rt::meets(&v_words, &rt::g(n::G_MOMENT_VERBS))?) {
        return Ok(V::Bool(!rt::truthy(&rt::sub(&rt::sub(&rt::sub(&rt::sub(&self::_not_manner(&[v_norm.clone()])?, &rt::g(n::G_MOMENT_FILLER))?, &rt::g(n::G_MOMENT_WORDS))?, &rt::g(n::G_MOMENT_VERBS))?, &rt::const_set(rt::k(K + 53), true))?)));
    }
    if (rt::meets(&v_words, &rt::const_set(rt::k(K + 54), false))? && rt::le(&rt::sub(&v_words, &rt::g(n::G_TALK_VERBS))?, &rt::g(n::G_GOOD_TIME_WORDS))?) {
        return Ok(V::Bool(true));
    }
    if (rt::le(&V::int(rt::len(&v_norm)?), &V::Int(6))? && rt::meets(&v_words, &rt::g(n::G_TALK_VERBS))?) {
        return Ok(V::Bool(!rt::truthy(&rt::sub(&rt::sub(&self::_not_manner(&[v_norm.clone()])?, &rt::g(n::G_TALK_FILLER))?, &rt::g(n::G_TALK_VERBS))?)));
    }
    return Ok(V::Bool(false));
}
static SIG__asks_for_a_moment: rt::Sig = rt::Sig { name: "_asks_for_a_moment", params: &["line"], positional: 1, vararg: false, kwarg: false };

pub fn _keywords(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    return Ok(rt::slice(&V::list({ let mut l137: Vec<V> = Vec::new();
    for x138 in rt::iter(&v_norm)? {
    let v_word = x138;
    if !(!rt::contains(&rt::g(n::G_STOPWORDS), &v_word)? && (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(1))? || rt::truthy(&rt::method(&v_word, "isdigit", &[], &[])?))) { continue; }
    l137.push(v_word.clone());
    }
l137 }), &V::None, &rt::g(n::G_MAX_KEYWORDS), &V::None)?);
}
static SIG__keywords: rt::Sig = rt::Sig { name: "_keywords", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// "what temperature" and "and how hot", and nothing else: a property asked of the thing.
///
/// A line that states one is not this ("he has a temperature" is a thing about him, and the line
/// after it is still about that), so the shape of the ask is what decides it, not the words.
/// `bot/memory/topics.py` asks the same question of its own topic with its own word list, so
/// that neither package has to import the other.
pub fn _asks_a_property_and_nothing_else(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_found = V::Undef;
    v_low = rt::lower(&rt::strip(&rt::str(&{ let o139 = v_text.clone(); if rt::truthy(&o139) { o139 } else { rt::k(K + 0 /*  */).clone() } }))?)?;
    if !rt::truthy(&rt::method(&rt::g(n::G_PROPERTY_ASK), "match", &[v_low.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_found = self::_keywords(&[rt::split(&v_low)?])?;
    return Ok(V::Bool((rt::truthy(&v_found) && { let mut r142 = true;
    'g142: for x143 in rt::iter(&v_found)? {
    let v_word = x143;
    if !rt::contains(&rt::g(n::G_PROPERTY_SUBJECTS), &v_word)? { r142 = false; break 'g142; }
    }
r142 })));
}
static SIG__asks_a_property_and_nothing_else: rt::Sig = rt::Sig { name: "_asks_a_property_and_nothing_else", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The thing the conversation is on, off the record the memory store keeps.
///
/// The record holds the line that started the subject and the words the chat has added to it
/// since ("im thinking of getting a dog", then "cost" and "month"). Its last named thing is the
/// subject, the same rule this carry uses on the earlier line.
pub fn _the_chat_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_chat = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_named = V::Undef;
    let mut v_plain = V::Undef;
    let mut v_chosen = V::Undef;
    let mut v_words = V::Undef;
    v_text = rt::strip(&rt::str(&{ let o144 = rt::get(&{ let o146 = v_chat.clone(); if rt::truthy(&o146) { o146 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 21 /* text */))?; if rt::truthy(&o144) { o144 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if !rt::truthy(&v_text) {
        return Ok(V::tuple(vec![V::None, V::None, V::list(vec![])]));
    }
    v_named = V::list({ let mut l147: Vec<V> = Vec::new();
    for x148 in rt::iter(&crate::understanding::topics::detect_entities(&[crate::understanding::normalize::normalise(&[v_text.clone()])?, V::None])?)? {
    let v_entity = x148;
    if !rt::contains(&rt::g(n::G_SUBJECT_TYPES), &rt::index(&v_entity, rt::k(K + 20 /* type */))?)? { continue; }
    l147.push(v_entity.clone());
    }
l147 });
    if !rt::truthy(&v_named) {
        return Ok(V::tuple(vec![V::None, V::None, V::list(vec![])]));
    }
    v_plain = V::list({ let mut l149: Vec<V> = Vec::new();
    for x150 in rt::iter(&v_named)? {
    let v_entity = x150;
    if !!rt::contains(rt::k(K + 55), &rt::index(&v_entity, rt::k(K + 20 /* type */))?)? { continue; }
    l149.push(v_entity.clone());
    }
l149 });
    v_chosen = rt::index(&{ let o151 = v_plain.clone(); if rt::truthy(&o151) { o151 } else { v_named.clone() } }, &V::Int(-1))?;
    v_words = V::list({ let mut l152: Vec<V> = Vec::new();
    for x153 in rt::iter(&{ let o154 = rt::get(&{ let o156 = v_chat.clone(); if rt::truthy(&o156) { o156 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 34 /* words */))?; if rt::truthy(&o154) { o154 } else { V::list(vec![]) } })? {
    let v_word = x153;
    l152.push(rt::lower(&rt::str(&v_word))?);
    }
l152 });
    return Ok(V::tuple(vec![rt::lower(&rt::index(&v_chosen, rt::k(K + 21 /* text */))?)?, rt::index(&v_chosen, rt::k(K + 20 /* type */))?, v_words.clone()]));
}
static SIG__the_chat_subject: rt::Sig = rt::Sig { name: "_the_chat_subject", params: &["chat"], positional: 1, vararg: false, kwarg: false };

/// True when a "what does that mean for my X" is still about the line just given.
///
/// "so what does that mean for my pay" after an answer about a payslip is this question: the
/// thing the meaning is applied to has just been talked about, so the store says the bit of the
/// answer again. "what does that mean for my mortgage" after "my back hurts" is a question about
/// a mortgage, and a sentence about back pain applied to it would be a guess dressed as an
/// answer - so the reading does not claim it and the thing's own card keeps the turn.
pub fn _the_meaning_is_applied_to_what_was_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_leans_on = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_applied = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_said = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_words = V::Undef;
    let mut v_blob = V::Undef;
    v_applied = rt::method(&rt::g(crate::understanding::kinds::n::G_MEANT_APPLIED_TO), "search", &[rt::str(&{ let o158 = rt::get(&v_line, rt::k(K + 21 /* text */))?; if rt::truthy(&o158) { o158 } else { { let o157 = rt::get(&v_line, rt::k(K + 56 /* clean */))?; if rt::truthy(&o157) { o157 } else { rt::k(K + 0 /*  */).clone() } } } })], &[])?;
    if !rt::truthy(&v_applied) {
        return Ok(V::Bool(true));
    }
    v_thing = rt::lower(&rt::method(&v_applied, "group", &[V::Int(1)], &[])?)?;
    v_said = V::list(vec![]);
    if rt::isa(&v_leans_on, &[B::dict]) {
        let _ = rt::method(&v_said, "append", &[rt::get(&v_leans_on, rt::k(K + 21 /* text */))?], &[])?;
        let _ = rt::method(&v_said, "append", &[rt::get(&v_leans_on, rt::k(K + 57 /* subject */))?], &[])?;
        let _ = rt::method(&v_said, "extend", &[rt::generator({ let mut l159: Vec<V> = Vec::new();
        for x160 in rt::iter(&{ let o161 = rt::get(&v_leans_on, rt::k(K + 34 /* words */))?; if rt::truthy(&o161) { o161 } else { V::list(vec![]) } })? {
        let v_word = x160;
        if !rt::isa(&v_word, &[B::str]) { continue; }
        l159.push(v_word.clone());
        }
l159 })], &[])?;
    }
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 23 /* turns */))? } else { V::None };
    if (rt::isa(&v_turns, &[B::list]) && rt::truthy(&v_turns) && rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict])) {
        let _ = rt::method(&v_said, "append", &[rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 58 /* bot */))?], &[])?;
    }
    v_words = rt::b(B::set, &[], &[])?;
    'l163: for x162 in rt::iter(&v_said)? {
        v_blob = x162;
        let z164 = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 59 /* [a-z]+ */).clone(), rt::lower(&rt::str(&{ let o165 = v_blob.clone(); if rt::truthy(&o165) { o165 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?], &[])?;
        rt::ior(&mut v_words, &z164)?;
    }
    return Ok(V::Bool({ let mut r166 = false;
    'g166: for x167 in rt::iter(&v_words)? {
    let v_word = x167;
    if !rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))? { continue; }
    if (rt::truthy(&rt::method(&v_word, "startswith", &[v_thing.clone()], &[])?) || rt::truthy(&rt::method(&v_thing, "startswith", &[v_word.clone()], &[])?)) { r166 = true; break 'g166; }
    }
r166 }));
}
static SIG__the_meaning_is_applied_to_what_was_said: rt::Sig = rt::Sig { name: "_the_meaning_is_applied_to_what_was_said", params: &["line", "leans_on", "memory"], positional: 3, vararg: false, kwarg: false };

/// The earlier line this one leans on, or None.
///
/// "How long in the oven?" and "And if I stuff it?" are about the last thing the person
/// said; on its own the line names no subject, so a knowledge lookup or a reply has nothing
/// to hold on to. The same is true of a line that says more about the thing already on the
/// table without naming anything new ("He's scared of men and hides under the table" after a
/// rescue dog). Both are read against that earlier line. A line that points at something of
/// its own (`topic_own`) is left alone: it has started something new.
///
/// The words of the earlier line are handed on as plain data, so any module can read the line
/// in context without keeping its own history (README.md, `leans_on`).
pub fn _leans_on(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_read = a[1].clone();
    let mut v_ref = a[2].clone();
    let mut v_carried_text = a[3].clone();
    let mut v_carried = a[4].clone();
    let mut v_previous = a[5].clone();
    let mut v_own_topic = a[6].clone();
    let mut v_previous_topic = a[7].clone();
    let mut v_previous_entities = a[8].clone();
    let mut v_carried_is_older = a[9].clone();
    let mut v_chat = a[10].clone();
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    let mut v_chat_subject = V::Undef;
    let mut v_chat_type = V::Undef;
    let mut v_chat_words = V::Undef;
    let mut v_asked_only = V::Undef;
    let mut v_named = V::Undef;
    let mut v_plain = V::Undef;
    let mut v_chosen = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_subject_type = V::Undef;
    if (!rt::truthy(&v_carried_text) || rt::contains(&rt::g(n::G_CARRY_PASS), &rt::index(&v_read, rt::k(K + 36 /* intent */))?)?) {
        return Ok(V::None);
    }
    if (!rt::truthy(&rt::index(&v_ref, rt::k(K + 60 /* followup */))?) && rt::truthy(&v_own_topic)) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_changes_subject(&[v_line.clone()])?) {
        return Ok(V::None);
    }
    v_words = crate::understanding::breeds::the_animal_a_breed_is(&[self::_keywords(&[rt::index(&v_carried, rt::k(K + 45 /* norm */))?])?])?;
    if (!rt::is(&v_carried, &v_previous) && !rt::truthy(&v_carried_is_older)) {
        'l169: for x168 in rt::iter(&self::_keywords(&[rt::index(&v_previous, rt::k(K + 45 /* norm */))?])?)? {
            v_word = x168;
            if !rt::contains(&v_words, &v_word)? {
                let _ = rt::method(&v_words, "append", &[v_word.clone()], &[])?;
            }
        }
    }
    let w170 = self::_the_chat_subject(&[v_chat.clone()])?;
    let u170 = rt::unpack(&w170, 3)?;
    v_chat_subject = u170[0].clone();
    v_chat_type = u170[1].clone();
    v_chat_words = u170[2].clone();
    'l172: for x171 in rt::iter(&v_chat_words)? {
        v_word = x171;
        if !rt::contains(&v_words, &v_word)? {
            let _ = rt::method(&v_words, "append", &[v_word.clone()], &[])?;
        }
    }
    v_words = rt::slice(&v_words, &V::None, &rt::g(n::G_CARRY_WORDS), &V::None)?;
    if !rt::truthy(&v_words) {
        return Ok(V::None);
    }
    v_asked_only = self::_asks_a_property_and_nothing_else(&[v_carried_text.clone()])?;
    v_words = if rt::truthy(&v_asked_only) { V::list({ let mut l173: Vec<V> = Vec::new();
    for x174 in rt::iter(&v_words)? {
    let v_word = x174;
    if !!rt::contains(&rt::g(n::G_PROPERTY_SUBJECTS), &v_word)? { continue; }
    l173.push(v_word.clone());
    }
l173 }) } else { v_words.clone() };
    v_named = V::list({ let mut l175: Vec<V> = Vec::new();
    for x176 in rt::iter(&v_previous_entities)? {
    let v_entity = x176;
    if !(rt::contains(&rt::g(n::G_SUBJECT_TYPES), &rt::index(&v_entity, rt::k(K + 20 /* type */))?)? && !(rt::truthy(&v_asked_only) && rt::contains(&rt::g(n::G_PROPERTY_SUBJECTS), &rt::lower(&rt::index(&v_entity, rt::k(K + 21 /* text */))?)?)?)) { continue; }
    l175.push(v_entity.clone());
    }
l175 });
    v_plain = V::list({ let mut l177: Vec<V> = Vec::new();
    for x178 in rt::iter(&v_named)? {
    let v_entity = x178;
    if !!rt::contains(rt::k(K + 55), &rt::index(&v_entity, rt::k(K + 20 /* type */))?)? { continue; }
    l177.push(v_entity.clone());
    }
l177 });
    v_chosen = 'n179: {     for x180 in rt::iter(&rt::b(B::reversed, &[{ let o181 = v_plain.clone(); if rt::truthy(&o181) { o181 } else { v_named.clone() } }], &[])?)? {
    let v_entity = x180;
    break 'n179 v_entity.clone();
    }
V::None };
    v_subject = if rt::truthy(&v_chosen) { rt::lower(&rt::index(&v_chosen, rt::k(K + 21 /* text */))?)? } else { V::None };
    v_subject_type = if rt::truthy(&v_chosen) { rt::index(&v_chosen, rt::k(K + 20 /* type */))? } else { V::None };
    if (rt::truthy(&v_chat_subject) && !rt::eq(&v_subject, &v_chat_subject) && !rt::contains(&v_chat_words, &v_subject)?) {
        let p182_0 = v_chat_subject.clone();
        let p182_1 = v_chat_type.clone();
        v_subject = p182_0;
        v_subject_type = p182_1;
    }
    return Ok({ let mut d183 = rt::Dict::default();
rt::dict_put(&mut d183, rt::k(K + 21 /* text */).clone(), v_carried_text.clone())?;
rt::dict_put(&mut d183, rt::k(K + 34 /* words */).clone(), v_words.clone())?;
rt::dict_put(&mut d183, rt::k(K + 57 /* subject */).clone(), v_subject.clone())?;
rt::dict_put(&mut d183, rt::k(K + 61 /* subject_type */).clone(), v_subject_type.clone())?;
rt::dict_put(&mut d183, rt::k(K + 28 /* topic */).clone(), v_previous_topic.clone())?;
V::dict(d183) });
}
static SIG__leans_on: rt::Sig = rt::Sig { name: "_leans_on", params: &["line", "read", "ref", "carried_text", "carried", "previous", "own_topic", "previous_topic", "previous_entities", "carried_is_older", "chat"], positional: 11, vararg: false, kwarg: false };

/// True when the words after a courtesy are about a person or name a trouble.
pub fn _about_a_person_or_a_trouble(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_after = a[0].clone();
    if rt::meets(&rt::b(B::set, &[v_after.clone()], &[])?, &rt::bit_or(&rt::g(crate::understanding::kinds::n::G_NEEDS_ANSWER), &rt::g(n::G_AT_IT_STILL))?)? {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(crate::understanding::kinds::n::G_STILL_WRONG), "search", &[rt::method(rt::k(K + 6 /*   */), "join", &[v_after.clone()], &[])?], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::contains(&rt::g(n::G_PERSON_HEADS), &rt::index(&v_after, &V::Int(0))?)? {
        return Ok(V::Bool(true));
    }
    if (rt::contains(&rt::g(n::G_POSSESSIVE), &rt::index(&v_after, &V::Int(0))?)? && rt::gt(&V::int(rt::len(&v_after)?), &V::Int(1))? && rt::contains(&rt::bit_or(&rt::bit_or(&rt::g(crate::understanding::kinds::n::G_OTHER_PEOPLE), &rt::g(crate::understanding::kinds::n::G_PERSON_NOUNS))?, &rt::g(crate::understanding::kinds::n::G_MOOD_NOUNS))?, &rt::index(&v_after, &V::Int(1))?)?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG__about_a_person_or_a_trouble: rt::Sig = rt::Sig { name: "_about_a_person_or_a_trouble", params: &["after"], positional: 1, vararg: false, kwarg: false };

/// True when the words after a thank-you are a line about something, not a sign-off.
///
/// "my boss is a nightmare" and "the tap is still dripping" name a thing and say something
/// about it, so the thank-you is a wrapper and the line inside needs the answer. "that
/// worked", "that helps a lot" and "love" say nothing of their own, and "that explains the
/// boiler" comments on the answer just given rather than asking again, so the bar is the one
/// a line's own topic has to clear.
pub fn _about_something_of_its_own(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_after = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_entities = V::Undef;
    let mut v_topic = V::Undef;
    let mut v_score = V::Undef;
    if (rt::lt(&V::int(rt::len(&v_after)?), &V::Int(2))? || rt::contains(&rt::g(crate::understanding::kinds::n::G_ADDRESS_WORDS), &rt::index(&v_after, &V::Int(0))?)?) {
        return Ok(V::Bool(false));
    }
    if (rt::eq_str(&rt::index(&v_after, &V::Int(0))?, "i") && rt::contains(&rt::g(n::G_DID_IT), &rt::index(&v_after, &V::Int(1))?)?) {
        if (!rt::meets(&rt::b(B::set, &[v_after.clone()], &[])?, &rt::g(crate::understanding::kinds::n::G_NEEDS_ANSWER))? && !rt::truthy(&rt::method(&rt::g(crate::understanding::kinds::n::G_STILL_WRONG), "search", &[rt::method(rt::k(K + 6 /*   */), "join", &[v_after.clone()], &[])?], &[])?)) {
            return Ok(V::Bool(false));
        }
    }
    v_words = rt::b(B::set, &[v_after.clone()], &[])?;
    if rt::meets(&v_words, &rt::g(n::G_PRAISED))? {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&crate::understanding::kinds::_a_step_done(&[v_after.clone()])?) && !rt::truthy(&crate::understanding::kinds::_the_step_went_wrong(&[v_after.clone()])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::meets(&v_words, &rt::g(crate::understanding::kinds::n::G_PRAISING_VERB))? || rt::truthy(&rt::method(&rt::g(crate::understanding::kinds::n::G_PRAISE_SAID), "search", &[rt::method(rt::k(K + 6 /*   */), "join", &[v_after.clone()], &[])?], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&crate::understanding::kinds::_a_fall_that_is_not_one(&[v_after.clone()])?) {
        return Ok(V::Bool(false));
    }
    if (rt::contains(&v_after, rt::k(K + 63 /* temperature */))? || rt::truthy(&rt::method(&rt::g(crate::understanding::kinds::n::G_SIGNING_OFF), "search", &[rt::method(rt::k(K + 6 /*   */), "join", &[v_after.clone()], &[])?], &[])?)) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&self::_about_a_person_or_a_trouble(&[v_after.clone()])?) {
        return Ok(V::Bool(false));
    }
    v_rest = crate::understanding::normalize::normalise(&[rt::method(rt::k(K + 6 /*   */), "join", &[v_after.clone()], &[])?])?;
    v_entities = crate::understanding::topics::detect_entities(&[v_rest.clone(), V::None])?;
    let w184 = crate::understanding::topics::detect_topic(&[v_rest.clone(), V::None, v_entities.clone(), V::Bool(false)])?;
    let u184 = rt::unpack(&w184, 2)?;
    v_topic = u184[0].clone();
    v_score = u184[1].clone();
    return Ok(V::Bool((!rt::is_none(&v_topic) && rt::ge(&v_score, &rt::add(&rt::g(n::G_CARRY_TOPIC), &V::Int(1))?)?)));
}
static SIG__about_something_of_its_own: rt::Sig = rt::Sig { name: "_about_something_of_its_own", params: &["after"], positional: 1, vararg: false, kwarg: false };

/// The thing a bare follow-up names, as its words, or None.
///
/// "what about my neck" -> ["my", "neck"], "and jo" -> ["jo"], and None for "what about the
/// board i chop it on", which says a whole clause rather than a thing.
pub fn _the_new_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_phrase = V::Undef;
    let mut v_dropped = V::Undef;
    let mut v_opener = V::Undef;
    let mut v_word = V::Undef;
    v_phrase = rt::b(B::list, &[{ let o185 = v_words.clone(); if rt::truthy(&o185) { o185 } else { rt::k(K + 31).clone() } }], &[])?;
    v_dropped = V::Bool(true);
    'l186: loop {
        if !(rt::truthy(&v_dropped) && rt::truthy(&v_phrase)) { break 'l186; }
        v_dropped = V::Bool(false);
        'l188: for x187 in rt::iter(&rt::g(n::G_FOLLOW_OPENER))? {
            v_opener = x187;
            if rt::eq(&rt::b(B::tuple, &[rt::slice(&v_phrase, &V::None, &V::int(rt::len(&v_opener)?), &V::None)?], &[])?, &v_opener) {
                v_phrase = rt::slice(&v_phrase, &V::int(rt::len(&v_opener)?), &V::None, &V::None)?;
                v_dropped = V::Bool(true);
                break 'l188;
            }
        }
    }
    'l189: loop {
        if !(rt::truthy(&v_phrase) && rt::contains(&rt::g(n::G_CORRECTION_OPENER), &rt::index(&v_phrase, &V::Int(0))?)?) { break 'l189; }
        v_phrase = rt::slice(&v_phrase, &V::Int(1), &V::None, &V::None)?;
    }
    if (!rt::truthy(&v_phrase) || rt::gt(&V::int(rt::len(&v_phrase)?), &V::Int(5))?) {
        return Ok(V::None);
    }
    'l191: for x190 in rt::iter(&v_phrase)? {
        v_word = x190;
        if rt::contains(&rt::g(n::G_NOT_A_THING), &v_word)? {
            return Ok(V::None);
        }
    }
    if !{ let mut r192 = false;
    'g192: for x193 in rt::iter(&v_phrase)? {
    let v_word = x193;
    if (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))? || rt::contains(&rt::g(crate::understanding::lexicon::n::G_COMMON_NAMES), &v_word)?) { r192 = true; break 'g192; }
    }
r192 } {
        return Ok(V::None);
    }
    return Ok(v_phrase.clone());
}
static SIG__the_new_thing: rt::Sig = rt::Sig { name: "_the_new_thing", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// The kind of thing these two words are, when they are one, or None.
pub fn _the_same_kind(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_a = a[0].clone();
    let mut v_b = a[1].clone();
    let mut v_kind = V::Undef;
    let mut v_words = V::Undef;
    'l195: for x194 in rt::iter(&rt::g(n::G_SAME_KIND_WORDS))? {
        let w196 = x194;
        let u196 = rt::unpack(&w196, 2)?;
        v_kind = u196[0].clone();
        v_words = u196[1].clone();
        if (rt::contains(&v_words, &v_a)? && rt::contains(&v_words, &v_b)?) {
            return Ok(v_kind.clone());
        }
    }
    if ({ let mut r197 = false;
    'g197: for x198 in rt::iter(&v_a)? {
    let v_ch = x198;
    if rt::truthy(&rt::method(&v_ch, "isdigit", &[], &[])?) { r197 = true; break 'g197; }
    }
r197 } && { let mut r199 = false;
    'g199: for x200 in rt::iter(&v_b)? {
    let v_ch = x200;
    if rt::truthy(&rt::method(&v_ch, "isdigit", &[], &[])?) { r199 = true; break 'g199; }
    }
r199 }) {
        return Ok(rt::k(K + 64 /* number */).clone());
    }
    return Ok(V::None);
}
static SIG__the_same_kind: rt::Sig = rt::Sig { name: "_the_same_kind", params: &["a", "b"], positional: 2, vararg: false, kwarg: false };

/// Where in the earlier line this line's own thing goes, as a slice of its words, or None.
///
/// The place is chosen by what the thing is, not by position: a number goes where the earlier
/// number is ("180c" -> "200c" in "what is 180c in fahrenheit"), a person where the earlier
/// person is ("my son" -> "my mum" in "my son has a cough"), a part of the body where the
/// earlier part is ("my back hurts" -> "my neck hurts"), a stretch of time where the earlier
/// one is ("each week" -> "each month"). Nothing else is put in place of anything: a line
/// that brings a thing of another kind is read as the line it is, which is how "what about
/// the weather" stays a question about the weather.
pub fn _where_the_swap_goes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_before = a[0].clone();
    let mut v_phrase = a[1].clone();
    let mut v_places = V::Undef;
    let mut v_word = V::Undef;
    let mut v_at = V::Undef;
    let mut v_earlier = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_end = V::Undef;
    v_places = rt::b(B::list, &[{ let o201 = v_before.clone(); if rt::truthy(&o201) { o201 } else { rt::k(K + 31).clone() } }], &[])?;
    if (!rt::truthy(&v_places) || !rt::truthy(&v_phrase)) {
        return Ok(V::None);
    }
    'l203: for x202 in rt::iter(&v_phrase)? {
        v_word = x202;
        'l205: for x204 in rt::iter(&rt::b(B::enumerate, &[v_places.clone()], &[])?)? {
            let w206 = x204;
            let u206 = rt::unpack(&w206, 2)?;
            v_at = u206[0].clone();
            v_earlier = u206[1].clone();
            v_kind = self::_the_same_kind(&[v_word.clone(), v_earlier.clone()])?;
            if !rt::truthy(&v_kind) {
                continue 'l205;
            }
            v_end = rt::add(&v_at, &V::Int(1))?;
            if { let mut r207 = false;
            'g207: for x208 in rt::iter(&v_earlier)? {
            let v_ch = x208;
            if rt::truthy(&rt::method(&v_ch, "isdigit", &[], &[])?) { r207 = true; break 'g207; }
            }
r207 } {
                'l209: loop {
                    if !(rt::lt(&v_end, &V::int(rt::len(&v_places)?))? && (rt::contains(&rt::g(crate::understanding::normalize::n::G_COUNT_UNITS), &rt::index(&v_places, &v_end)?)? || rt::contains(rt::k(K + 65), &rt::index(&v_places, &v_end)?)?)) { break 'l209; }
                    let z210 = V::Int(1);
                    rt::iadd(&mut v_end, &z210)?;
                }
            }
            return Ok(V::tuple(vec![v_at.clone(), v_end.clone(), v_kind.clone()]));
        }
    }
    return Ok(V::None);
}
static SIG__where_the_swap_goes: rt::Sig = rt::Sig { name: "_where_the_swap_goes", params: &["before", "phrase"], positional: 2, vararg: false, kwarg: false };

/// The earlier line with this line's own thing in it, or None when that is the same line.
///
/// The "my" in front of the place stays: "what about my neck" after "my back hurts" is "my
/// neck hurts", not "my my neck hurts".
pub fn _the_swap_is_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_before = a[0].clone();
    let mut v_phrase = a[1].clone();
    let mut v_place = a[2].clone();
    let mut v_places = V::Undef;
    let mut v_said = V::Undef;
    let mut v_start = V::Undef;
    let mut v_end = V::Undef;
    let mut v__kind = V::Undef;
    v_places = rt::b(B::list, &[{ let o211 = v_before.clone(); if rt::truthy(&o211) { o211 } else { rt::k(K + 31).clone() } }], &[])?;
    v_said = rt::b(B::list, &[{ let o212 = v_phrase.clone(); if rt::truthy(&o212) { o212 } else { rt::k(K + 31).clone() } }], &[])?;
    if (!rt::truthy(&v_places) || !rt::truthy(&v_said) || rt::is_none(&v_place)) {
        return Ok(V::None);
    }
    let w213 = v_place.clone();
    let u213 = rt::unpack(&w213, 3)?;
    v_start = u213[0].clone();
    v_end = u213[1].clone();
    v__kind = u213[2].clone();
    if (rt::gt(&v_start, &V::Int(0))? && rt::contains(&rt::g(n::G_DETERMINER_TAIL), &rt::index(&v_places, &rt::sub(&v_start, &V::Int(1))?)?)? && rt::contains(&rt::g(n::G_DETERMINER_TAIL), &rt::index(&v_said, &V::Int(0))?)?) {
        v_said = rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?;
    }
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    return Ok(rt::method(rt::k(K + 6 /*   */), "join", &[rt::add(&rt::add(&rt::slice(&v_places, &V::None, &v_start, &V::None)?, &v_said)?, &rt::slice(&v_places, &v_end, &V::None, &V::None)?)?], &[])?);
}
static SIG__the_swap_is_said: rt::Sig = rt::Sig { name: "_the_swap_is_said", params: &["before", "phrase", "place"], positional: 3, vararg: false, kwarg: false };

/// The last line the person sent, which is the ask a bare follow-up is asking again.
///
/// It is the last turn of the memory rather than `leans_on`, because a follow-up can lean on a
/// line further back: "im saving for a deposit" / "i can put by 400 a month" / "what about 500
/// a month" leans on the deposit line, and the thing to swap is in the one before it.
pub fn _the_line_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_read = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_leans = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&{ let o215 = v_memory.clone(); if rt::truthy(&o215) { o215 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 23 /* turns */))? } else { V::None };
    'l218: for x216 in rt::iter(&rt::b(B::reversed, &[{ let o217 = v_turns.clone(); if rt::truthy(&o217) { o217 } else { rt::k(K + 31).clone() } }], &[])?)? {
        v_turn = x216;
        if (rt::isa(&v_turn, &[B::dict]) && rt::isa(&rt::get(&v_turn, rt::k(K + 24 /* user */))?, &[B::str]) && rt::truthy(&rt::strip(&rt::index(&v_turn, rt::k(K + 24 /* user */))?)?)) {
            return Ok(rt::index(&v_turn, rt::k(K + 24 /* user */))?);
        }
    }
    v_leans = if rt::isa(&v_read, &[B::dict]) { rt::get(&{ let o220 = v_read.clone(); if rt::truthy(&o220) { o220 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 66 /* leans_on */))? } else { V::None };
    if (rt::isa(&v_leans, &[B::dict]) && rt::isa(&rt::get(&v_leans, rt::k(K + 21 /* text */))?, &[B::str])) {
        return Ok(rt::index(&v_leans, rt::k(K + 21 /* text */))?);
    }
    return Ok(V::None);
}
static SIG__the_line_before: rt::Sig = rt::Sig { name: "_the_line_before", params: &["read", "memory"], positional: 2, vararg: false, kwarg: false };

/// The last ask with this line's own thing in it, or None.
///
/// Only a bare follow-up is read this way: one that leans on an earlier line and names no
/// subject of its own. The earlier line comes from the memory as plain data, so nothing here
/// keeps a history of its own.
pub fn _asked_again(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_read = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_before = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_earlier = V::Undef;
    let mut v_at = V::Undef;
    let mut v_said = V::Undef;
    if !rt::isa(&v_read, &[B::dict]) {
        return Ok(V::None);
    }
    if !rt::isa(&rt::get(&v_read, rt::k(K + 66 /* leans_on */))?, &[B::dict]) {
        return Ok(V::None);
    }
    v_before = self::_the_line_before(&[v_read.clone(), v_memory.clone()])?;
    if (!rt::isa(&v_before, &[B::str]) || !rt::truthy(&rt::strip(&v_before)?)) {
        return Ok(V::None);
    }
    v_phrase = self::_the_new_thing(&[rt::get(&v_read, rt::k(K + 45 /* norm */))?])?;
    if !rt::truthy(&v_phrase) {
        return Ok(V::None);
    }
    v_earlier = crate::understanding::normalize::normalise(&[v_before.clone()])?;
    v_at = self::_where_the_swap_goes(&[rt::index(&v_earlier, rt::k(K + 45 /* norm */))?, v_phrase.clone()])?;
    if rt::is_none(&v_at) {
        return Ok(V::None);
    }
    v_said = self::_the_swap_is_said(&[rt::index(&v_earlier, rt::k(K + 45 /* norm */))?, v_phrase.clone(), v_at.clone()])?;
    if (!rt::truthy(&v_said) || rt::eq(&v_said, &rt::method(rt::k(K + 6 /*   */), "join", &[rt::index(&v_earlier, rt::k(K + 45 /* norm */))?], &[])?)) {
        return Ok(V::None);
    }
    return Ok(V::tuple(vec![v_said.clone(), rt::index(&v_at, &V::Int(2))?]));
}
static SIG__asked_again: rt::Sig = rt::Sig { name: "_asked_again", params: &["read", "memory"], positional: 2, vararg: false, kwarg: false };

/// Where each clause of the line sits in the whole line, as (start, end) word numbers.
///
/// The clauses are the line cut at its joins and they run end to end, so their lengths add
/// up to the line: "my boiler is old | should i replace it" starts at 0 and 5. A reader that
/// wants to know which noun belongs to which clause needs this, because a word's place is
/// the only thing that says which half of the line it was said in.
pub fn _the_spans_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clauses = a[0].clone();
    let mut v_spans = V::Undef;
    let mut v_at = V::Undef;
    let mut v_clause = V::Undef;
    v_spans = V::list(vec![]);
    v_at = V::Int(0);
    'l223: for x221 in rt::iter(&{ let o222 = v_clauses.clone(); if rt::truthy(&o222) { o222 } else { rt::k(K + 31).clone() } })? {
        v_clause = x221;
        let _ = rt::method(&v_spans, "append", &[V::tuple(vec![v_at.clone(), rt::add(&v_at, &V::int(rt::len(&v_clause)?))?])], &[])?;
        let z224 = V::int(rt::len(&v_clause)?);
        rt::iadd(&mut v_at, &z224)?;
    }
    return Ok(v_spans.clone());
}
static SIG__the_spans_of: rt::Sig = rt::Sig { name: "_the_spans_of", params: &["clauses"], positional: 1, vararg: false, kwarg: false };

/// Which thing the line asks about, told apart from the scene it sets first.
///
/// One line often says two things: "we have a cat and a baby, what should we feed the dog"
/// sets a scene (a cat, a baby) and then asks about a dog, and "my mum is 80 next week and we
/// want a cake, what should i bake" sets a birthday and asks about baking. The reading already
/// cuts such a line into its clauses and marks the one that carries the ask (`focus`), but it
/// kept no word for which clause a named thing came from: `subject` is the first thing of the
/// whole line, which is the scene's thing whenever the line starts by setting one.
///
/// `subject` stays as it was, because the memory, the follow-ups and the cards that answer a
/// person's own thing are all built on it, and moving it was measured worse more often than
/// better on the deck. What is added is the half the reading was missing:
///
/// - `ask_subject`: the first thing named in the clause that carries the ask, or None.
/// - `setting`: the first thing named anywhere else in the line, or None - the scene.
/// - `subject_from`: "ask" when `subject` is named in the asking clause, "setting" when it is
///   only in the scene, None when the line names nothing.
///
/// So a module can tell "the dog" from "the cat", and a card that matched a scene word can be
/// stood down when the ask names a thing of its own. Returns (ask_subject, setting,
/// subject_from) for the `subject` it is given.
pub fn _the_thing_the_ask_names(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clauses = a[0].clone();
    let mut v_focus = a[1].clone();
    let mut v_entities = a[2].clone();
    let mut v_named = V::Undef;
    let mut v_ask_span = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_span = V::Undef;
    let mut v_start = V::Undef;
    let mut v_end = V::Undef;
    let mut v_inside = V::Undef;
    let mut v_outside = V::Undef;
    v_named = V::list({ let mut l225: Vec<V> = Vec::new();
    for x226 in rt::iter(&{ let o227 = v_entities.clone(); if rt::truthy(&o227) { o227 } else { rt::k(K + 31).clone() } })? {
    let v_entity = x226;
    if !rt::contains(&rt::g(n::G_SUBJECT_TYPES), &rt::get(&v_entity, rt::k(K + 20 /* type */))?)? { continue; }
    l225.push(v_entity.clone());
    }
l225 });
    if !rt::truthy(&v_named) {
        return Ok(rt::k(K + 67).clone());
    }
    v_ask_span = V::None;
    'l230: for x228 in rt::iter(&rt::b(B::zip, &[{ let o229 = v_clauses.clone(); if rt::truthy(&o229) { o229 } else { rt::k(K + 31).clone() } }, self::_the_spans_of(&[v_clauses.clone()])?], &[])?)? {
        let w231 = x228;
        let u231 = rt::unpack(&w231, 2)?;
        v_clause = u231[0].clone();
        v_span = u231[1].clone();
        if rt::eq(&rt::b(B::list, &[v_clause.clone()], &[])?, &rt::b(B::list, &[{ let o232 = v_focus.clone(); if rt::truthy(&o232) { o232 } else { rt::k(K + 31).clone() } }], &[])?) {
            v_ask_span = v_span.clone();
        }
    }
    if rt::is_none(&v_ask_span) {
        return Ok(V::tuple(vec![rt::lower(&rt::index(&rt::index(&v_named, &V::Int(0))?, rt::k(K + 21 /* text */))?)?, V::None, rt::k(K + 68 /* ask */).clone()]));
    }
    let w233 = v_ask_span.clone();
    let u233 = rt::unpack(&w233, 2)?;
    v_start = u233[0].clone();
    v_end = u233[1].clone();
    v_inside = 'n234: {     for x235 in rt::iter(&v_named)? {
    let v_entity = x235;
    if !{ let c236_0 = v_start.clone(); let c236_1 = rt::method(&v_entity, "get", &[rt::k(K + 3 /* at */).clone(), V::Int(-1)], &[])?; rt::le(&c236_0, &c236_1)? && { let c236_2 = v_end.clone(); rt::lt(&c236_1, &c236_2)? } } { continue; }
    break 'n234 v_entity.clone();
    }
V::None };
    v_outside = 'n237: {     for x238 in rt::iter(&v_named)? {
    let v_entity = x238;
    if !!{ let c239_0 = v_start.clone(); let c239_1 = rt::method(&v_entity, "get", &[rt::k(K + 3 /* at */).clone(), V::Int(-1)], &[])?; rt::le(&c239_0, &c239_1)? && { let c239_2 = v_end.clone(); rt::lt(&c239_1, &c239_2)? } } { continue; }
    break 'n237 v_entity.clone();
    }
V::None };
    return Ok(V::tuple(vec![if rt::truthy(&v_inside) { rt::lower(&rt::index(&v_inside, rt::k(K + 21 /* text */))?)? } else { V::None }, if rt::truthy(&v_outside) { rt::lower(&rt::index(&v_outside, rt::k(K + 21 /* text */))?)? } else { V::None }, if rt::truthy(&v_inside) { rt::k(K + 68 /* ask */).clone() } else { rt::k(K + 69 /* setting */).clone() }]));
}
static SIG__the_thing_the_ask_names: rt::Sig = rt::Sig { name: "_the_thing_the_ask_names", params: &["clauses", "focus", "entities"], positional: 3, vararg: false, kwarg: false };

/// One reading of the user's line, as documented in README.md (memory["understood"]).
pub fn understand(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_read = V::Undef;
    let mut v_stated = V::Undef;
    let mut v_alt = V::Undef;
    let mut v_errand = V::Undef;
    let mut v_at_the_head = V::Undef;
    let mut v_lent = V::Undef;
    let mut v_stand = V::Undef;
    let mut v_lent_noun = V::Undef;
    let mut v_noun = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_said = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_swapped = V::Undef;
    let mut v_pairs = V::Undef;
    v_read = self::_read_line(&[v_text.clone(), v_memory.clone()])?;
    v_stated = self::_an_introduction_that_says_how_they_are(&[v_text.clone()])?;
    if rt::truthy(&v_stated) {
        v_alt = self::_read_line(&[v_stated.clone(), v_memory.clone()])?;
        let w240 = rt::index(&v_read, rt::k(K + 21 /* text */))?;
        rt::set_index(&v_alt, rt::k(K + 21 /* text */), w240)?;
        return Ok(v_alt.clone());
    }
    let w241 = self::_the_ask_inside_an_errand(&[v_text.clone()])?;
    let u241 = rt::unpack(&w241, 2)?;
    v_errand = u241[0].clone();
    v_at_the_head = u241[1].clone();
    if rt::truthy(&v_errand) {
        v_alt = self::_read_line(&[v_errand.clone(), v_memory.clone()])?;
        if (rt::truthy(&self::_reaches(&[v_alt.clone()])?) && (!rt::truthy(&self::_reaches(&[v_read.clone()])?) || (rt::truthy(&v_at_the_head) && rt::truthy(&rt::method(&rt::g(n::G__A_THING_THAT_CHANGES), "search", &[{ let o243 = rt::get(&v_alt, rt::k(K + 56 /* clean */))?; if rt::truthy(&o243) { o243 } else { { let o242 = v_errand.clone(); if rt::truthy(&o242) { o242 } else { rt::k(K + 0 /*  */).clone() } } } }], &[])?)))) {
            let w244 = if rt::isa(&rt::get(&v_read, rt::k(K + 21 /* text */))?, &[B::str]) { rt::get(&v_read, rt::k(K + 21 /* text */))? } else { rt::k(K + 0 /*  */).clone() };
            rt::set_index(&v_alt, rt::k(K + 21 /* text */), w244)?;
            let w245 = rt::get(&v_read, rt::k(K + 70 /* fixes */))?;
            rt::set_index(&v_alt, rt::k(K + 70 /* fixes */), w245)?;
            let w246 = v_errand.clone();
            rt::set_index(&v_alt, rt::k(K + 71 /* errand */), w246)?;
            return Ok(v_alt.clone());
        }
        if (rt::truthy(&v_at_the_head) && !rt::truthy(&self::_reaches(&[v_read.clone()])?)) {
            let w247 = v_errand.clone();
            rt::set_index(&v_read, rt::k(K + 71 /* errand */), w247)?;
            return Ok(v_read.clone());
        }
    }
    v_lent = self::_with_the_fault_lent(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_lent) {
        v_alt = self::_read_line(&[v_lent.clone(), v_memory.clone()])?;
        if rt::truthy(&self::_reaches(&[v_alt.clone()])?) {
            let w248 = rt::index(&v_read, rt::k(K + 21 /* text */))?;
            rt::set_index(&v_alt, rt::k(K + 21 /* text */), w248)?;
            return Ok(v_alt.clone());
        }
    }
    v_stand = self::_a_stand_in(&[v_text.clone()])?;
    if (rt::truthy(&v_stand) && rt::truthy(&self::_a_describing_word_is_the_subject(&[v_read.clone()])?)) {
        let w249 = self::_with_the_noun_lent(&[v_text.clone(), v_memory.clone()])?;
        let u249 = rt::unpack(&w249, 2)?;
        v_lent_noun = u249[0].clone();
        v_noun = u249[1].clone();
        v_alt = if rt::truthy(&v_lent_noun) { self::_read_line(&[v_lent_noun.clone(), v_memory.clone()])? } else { V::None };
        if (!rt::is_none(&v_alt) && rt::truthy(&self::_reaches(&[v_alt.clone()])?)) {
            let w250 = if rt::isa(&rt::get(&v_read, rt::k(K + 21 /* text */))?, &[B::str]) { rt::index(&v_read, rt::k(K + 21 /* text */))? } else { rt::k(K + 0 /*  */).clone() };
            rt::set_index(&v_alt, rt::k(K + 21 /* text */), w250)?;
            let w252 = { let mut d251 = rt::Dict::default();
rt::dict_put(&mut d251, rt::k(K + 2 /* word */).clone(), rt::index(&v_stand, rt::k(K + 2 /* word */))?)?;
rt::dict_put(&mut d251, rt::k(K + 22 /* noun */).clone(), v_noun.clone())?;
V::dict(d251) };
            rt::set_index(&v_alt, rt::k(K + 72 /* stand_in */), w252)?;
            return Ok(v_alt.clone());
        }
    }
    v_asked = self::_asked_again(&[v_read.clone(), v_memory.clone()])?;
    if rt::truthy(&v_asked) {
        let w253 = v_asked.clone();
        let u253 = rt::unpack(&w253, 2)?;
        v_said = u253[0].clone();
        v_kind = u253[1].clone();
        v_asked = if (rt::eq_str(&rt::get(&v_read, rt::k(K + 38 /* kind */))?, "question") || !rt::eq_str(&v_kind, "number")) { v_said.clone() } else { V::None };
    }
    if rt::truthy(&v_asked) {
        v_alt = self::_read_line(&[v_asked.clone(), v_memory.clone()])?;
        if rt::truthy(&rt::get(&v_alt, rt::k(K + 56 /* clean */))?) {
            let w254 = if rt::isa(&rt::get(&v_read, rt::k(K + 21 /* text */))?, &[B::str]) { rt::index(&v_read, rt::k(K + 21 /* text */))? } else { rt::k(K + 0 /*  */).clone() };
            rt::set_index(&v_alt, rt::k(K + 21 /* text */), w254)?;
            let w255 = rt::get(&v_read, rt::k(K + 70 /* fixes */))?;
            rt::set_index(&v_alt, rt::k(K + 70 /* fixes */), w255)?;
            let w256 = rt::get(&v_read, rt::k(K + 73 /* ref */))?;
            rt::set_index(&v_alt, rt::k(K + 73 /* ref */), w256)?;
            let w257 = rt::get(&v_read, rt::k(K + 66 /* leans_on */))?;
            rt::set_index(&v_alt, rt::k(K + 66 /* leans_on */), w257)?;
            let w258 = v_asked.clone();
            rt::set_index(&v_alt, rt::k(K + 74 /* asked_again */), w258)?;
            return Ok(v_alt.clone());
        }
    }
    if rt::truthy(&self::_reaches(&[v_read.clone()])?) {
        return Ok(v_read.clone());
    }
    let w259 = self::_confused_text(&[v_text.clone()])?;
    let u259 = rt::unpack(&w259, 2)?;
    v_swapped = u259[0].clone();
    v_pairs = u259[1].clone();
    if !rt::truthy(&v_swapped) {
        return Ok(v_read.clone());
    }
    v_alt = self::_read_line(&[v_swapped.clone(), v_memory.clone()])?;
    if !rt::truthy(&self::_reaches(&[v_alt.clone()])?) {
        return Ok(v_read.clone());
    }
    let w260 = rt::index(&v_read, rt::k(K + 21 /* text */))?;
    rt::set_index(&v_alt, rt::k(K + 21 /* text */), w260)?;
    let w262 = rt::add(&rt::b(B::list, &[{ let o261 = rt::get(&v_alt, rt::k(K + 70 /* fixes */))?; if rt::truthy(&o261) { o261 } else { V::list(vec![]) } }], &[])?, &v_pairs)?;
    rt::set_index(&v_alt, rt::k(K + 70 /* fixes */), w262)?;
    return Ok(v_alt.clone());
}
static SIG_understand: rt::Sig = rt::Sig { name: "understand", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The line with the repairs the engine made, for a reader that matches the line itself.
///
/// `clean` keeps the line as it was typed, and that is right for a reply that quotes the
/// person: "you said: i need a recipie". A reader that matches the line rather than its words
/// has the other need. "a recipe for <dish>" is a shape, and the shape read as typed missed
/// every line with a slip in the word "recipe" itself: "i need a recipie for shortbread" was
/// not read as naming a dish at all, so the dish table answered with a list of ten-minute
/// dinners while the shortbread card was there for the asking. `plain` is the same line with
/// the repairs this pass settled, so the dish is still the dish after a slip. A reading with
/// no plain line hands back the line as typed, so a reader never gets "".
pub fn line_as_read(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_plain = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_plain = rt::get(&v_understood, rt::k(K + 75 /* plain */))?;
    if (rt::isa(&v_plain, &[B::str]) && rt::truthy(&rt::strip(&v_plain)?)) {
        return Ok(v_plain.clone());
    }
    return Ok(rt::str(&{ let o264 = rt::get(&v_understood, rt::k(K + 56 /* clean */))?; if rt::truthy(&o264) { o264 } else { { let o263 = rt::get(&v_understood, rt::k(K + 21 /* text */))?; if rt::truthy(&o263) { o263 } else { rt::k(K + 0 /*  */).clone() } } } }));
}
static SIG_line_as_read: rt::Sig = rt::Sig { name: "line_as_read", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The thing a "search for ..."/"look up ..." line is about, or "" when it carries no frame.
///
/// "search for what time the shop closes" -> "what time the shop closes";
/// "can you look up the train times for me" -> "the train times"; "google it for me" -> "" (there
/// is no thing to look up, so the line is the general one about what the bot can reach).
pub fn _the_ask_inside_an_errand(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_match = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_at_the_head = V::Undef;
    v_line = rt::str(&{ let o265 = v_text.clone(); if rt::truthy(&o265) { o265 } else { rt::k(K + 0 /*  */).clone() } });
    v_match = rt::method(&rt::g(n::G__SEARCH_FRAME), "match", &[v_line.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(rt::k(K + 76).clone());
    }
    v_rest = rt::method(&rt::method(&rt::g(n::G__NOT_ABOUT_THE_THING), "sub", &[rt::k(K + 0 /*  */).clone(), rt::slice(&v_line, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?], &[])?, "strip", &[rt::k(K + 77 /*  ,.?! */).clone()], &[])?;
    if rt::lt(&V::int(rt::len(&rt::split(&v_rest)?)?), &V::Int(2))? {
        return Ok(rt::k(K + 76).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_CLAUSE_WITH_NO_SUBJECT), "match", &[v_rest.clone()], &[])?) {
        return Ok(rt::k(K + 76).clone());
    }
    v_at_the_head = V::Bool(!rt::truthy(&rt::strip(&{ let o267 = rt::method(&v_match, "group", &[rt::k(K + 79 /* polite */).clone()], &[])?; if rt::truthy(&o267) { o267 } else { { let o266 = rt::method(&v_match, "group", &[rt::k(K + 78 /* polite2 */).clone()], &[])?; if rt::truthy(&o266) { o266 } else { rt::k(K + 0 /*  */).clone() } } } })?));
    return Ok(V::tuple(vec![v_rest.clone(), v_at_the_head.clone()]));
}
static SIG__the_ask_inside_an_errand: rt::Sig = rt::Sig { name: "_the_ask_inside_an_errand", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when a reading has anything to go on at all.
pub fn _reaches(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let mut v_key = V::Undef;
    let mut v_value = V::Undef;
    if !rt::isa(&v_reading, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    'l269: for x268 in rt::iter(&rt::g(n::G_REACHING_KEYS))? {
        v_key = x268;
        v_value = rt::get(&v_reading, &v_key)?;
        if rt::truthy(&v_value) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__reaches: rt::Sig = rt::Sig { name: "_reaches", params: &["reading"], positional: 1, vararg: false, kwarg: false };

/// The state a line introduces with, or "".
///
/// "call me quiet", "my name is lazy", "im called messy": the frame says a name is coming, and
/// the word is how the person is. The store is right to refuse that word as a name (a session
/// calling somebody Quiet is worse than holding no name at all), but the line then read as an
/// introduction with nothing in it, and a phone's volume was explained to somebody choosing what
/// to be called. Read as what it says about the person instead: "call me quiet" is "im quiet".
/// Only a word from the reading's own table of how people are is taken, and only when it is the
/// whole line, so "call me dave" stays an introduction and "call me when you land" stays a ask.
pub fn _an_introduction_that_says_how_they_are(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_word = V::Undef;
    v_match = rt::method(&rt::g(n::G_INTRODUCING_A_STATE), "match", &[rt::strip(&rt::str(&{ let o270 = v_text.clone(); if rt::truthy(&o270) { o270 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_word = rt::lower(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?;
    if (rt::contains(&rt::g(crate::understanding::lexicon::n::G_A_DESCRIBING), &v_word)? || rt::contains(&rt::g(crate::understanding::lexicon::n::G_TRAITS), &v_word)? || rt::contains(&rt::g(crate::understanding::lexicon::n::G_A_STATE), &v_word)?) {
        return Ok(rt::add(rt::k(K + 80 /* im  */), &v_word)?);
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__an_introduction_that_says_how_they_are: rt::Sig = rt::Sig { name: "_an_introduction_that_says_how_they_are", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the word at `place` is how the person says they are.
///
/// "im board", "im so board", "i feel really board": a first-person frame, at most a filler or
/// two between it and the word. "my board has split down the middle" and "the chairman of the
/// board" are a board, and this is what tells the one from the other.
pub fn _said_of_themselves(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_place = a[1].clone();
    let mut v_back = V::Undef;
    let mut v_lead = V::Undef;
    v_back = rt::sub(&v_place, &V::Int(1))?;
    'l271: loop {
        if !(rt::ge(&v_back, &V::Int(0))? && rt::contains(&rt::g(crate::understanding::lexicon::n::G_FEELING_FILLER), &rt::index(&rt::index(&v_words, &v_back)?, &V::Int(0))?)?) { break 'l271; }
        let z272 = V::Int(1);
        rt::isub(&mut v_back, &z272)?;
    }
    if rt::lt(&v_back, &V::Int(0))? {
        return Ok(V::Bool(false));
    }
    v_lead = rt::index(&rt::index(&v_words, &v_back)?, &V::Int(0))?;
    if rt::contains(&rt::g(crate::understanding::lexicon::n::G_FEELING_LEAD), &v_lead)? {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::contains(rt::k(K + 82), &v_lead)? && rt::gt(&v_back, &V::Int(0))? && rt::contains(rt::k(K + 81), &rt::index(&rt::index(&v_words, &rt::sub(&v_back, &V::Int(1))?)?, &V::Int(0))?)?)));
}
static SIG__said_of_themselves: rt::Sig = rt::Sig { name: "_said_of_themselves", params: &["words", "place"], positional: 2, vararg: false, kwarg: false };

/// The line with every sound-alike word put right, and the pairs that were changed.
///
/// "" and [] when the line holds none of them, which is nearly every line, so the second
/// chance costs one pass over a word list. Every word is looked at once, in the place it
/// stands: a word is never bent twice ("quiet" to "quite" and back again), and a word that is
/// only sometimes the other word is bent only where it is.
pub fn _confused_text(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_pieces = V::Undef;
    let mut v_pairs = V::Undef;
    let mut v_cut = V::Undef;
    let mut v_place = V::Undef;
    let mut v_word = V::Undef;
    let mut v_start = V::Undef;
    let mut v_end = V::Undef;
    let mut v_before = V::Undef;
    let mut v_after = V::Undef;
    let mut v_meant = V::Undef;
    let mut v_pair = V::Undef;
    if (!rt::isa(&v_text, &[B::str]) || !rt::truthy(&rt::strip(&v_text)?)) {
        return Ok(V::tuple(vec![rt::k(K + 0 /*  */).clone(), V::list(vec![])]));
    }
    v_words = V::list({ let mut l273: Vec<V> = Vec::new();
    for x274 in rt::iter(&rt::b(B::re_finditer, &[rt::k(K + 1 /* [A-Za-z']+ */).clone(), v_text.clone()], &[])?)? {
    let v_match = x274;
    l273.push(V::tuple(vec![rt::lower(&rt::method(&v_match, "group", &[V::Int(0)], &[])?)?, rt::method(&v_match, "start", &[], &[])?, rt::method(&v_match, "end", &[], &[])?]));
    }
l273 });
    if !rt::truthy(&v_words) {
        return Ok(V::tuple(vec![rt::k(K + 0 /*  */).clone(), V::list(vec![])]));
    }
    let p275_0 = V::list(vec![]);
    let p275_1 = V::list(vec![]);
    let p275_2 = V::Int(0);
    v_pieces = p275_0;
    v_pairs = p275_1;
    v_cut = p275_2;
    'l277: for x276 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w278 = x276;
        let u278 = rt::unpack(&w278, 2)?;
        v_place = u278[0].clone();
        let w279 = u278[1].clone();
        let u279 = rt::unpack(&w279, 3)?;
        v_word = u279[0].clone();
        v_start = u279[1].clone();
        v_end = u279[2].clone();
        v_before = if rt::truthy(&v_place) { rt::index(&rt::index(&v_words, &rt::sub(&v_place, &V::Int(1))?)?, &V::Int(0))? } else { rt::k(K + 0 /*  */).clone() };
        v_after = if rt::lt(&rt::add(&v_place, &V::Int(1))?, &V::int(rt::len(&v_words)?))? { rt::index(&rt::index(&v_words, &rt::add(&v_place, &V::Int(1))?)?, &V::Int(0))? } else { rt::k(K + 0 /*  */).clone() };
        v_meant = rt::get(&rt::g(crate::understanding::lexicon::n::G_CONFUSIONS), &v_word)?;
        if !rt::truthy(&v_meant) {
            v_pair = rt::get(&rt::g(crate::understanding::lexicon::n::G_CONFUSIONS_AFTER), &v_word)?;
            if (rt::truthy(&v_pair) && rt::contains(&rt::index(&v_pair, &V::Int(1))?, &v_before)?) {
                v_meant = rt::index(&v_pair, &V::Int(0))?;
            } else {
                v_pair = rt::get(&rt::g(crate::understanding::lexicon::n::G_CONFUSIONS_BEFORE), &v_word)?;
                if (rt::truthy(&v_pair) && rt::contains(&rt::index(&v_pair, &V::Int(1))?, &v_after)?) {
                    v_meant = rt::index(&v_pair, &V::Int(0))?;
                } else {
                    if !rt::truthy(&v_after) {
                        v_meant = V::None;
                    }
                }
            }
        }
        if !rt::truthy(&v_meant) {
            v_pair = rt::get(&rt::g(crate::understanding::lexicon::n::G_CONFUSIONS_IN_A_FEELING), &v_word)?;
            if (rt::truthy(&v_pair) && (!rt::truthy(&v_after) || rt::contains(&rt::index(&v_pair, &V::Int(1))?, &v_after)?) && rt::truthy(&self::_said_of_themselves(&[v_words.clone(), v_place.clone()])?)) {
                v_meant = rt::index(&v_pair, &V::Int(0))?;
            }
        }
        if (!rt::truthy(&v_meant) && rt::contains(&rt::g(crate::understanding::lexicon::n::G_QUESTION_WORDS), &v_after)?) {
            v_meant = rt::get(&rt::g(crate::understanding::lexicon::n::G_CONFUSIONS_BEFORE_A_QUESTION), &v_word)?;
        }
        if (!rt::truthy(&v_meant) || rt::eq(&v_meant, &v_word)) {
            continue 'l277;
        }
        let _ = rt::method(&v_pieces, "append", &[rt::slice(&v_text, &v_cut, &v_start, &V::None)?], &[])?;
        let _ = rt::method(&v_pieces, "append", &[v_meant.clone()], &[])?;
        v_cut = v_end.clone();
        let _ = rt::method(&v_pairs, "append", &[V::tuple(vec![v_word.clone(), v_meant.clone()])], &[])?;
    }
    if !rt::truthy(&v_pairs) {
        return Ok(V::tuple(vec![rt::k(K + 0 /*  */).clone(), V::list(vec![])]));
    }
    let _ = rt::method(&v_pieces, "append", &[rt::slice(&v_text, &v_cut, &V::None, &V::None)?], &[])?;
    return Ok(V::tuple(vec![rt::method(rt::k(K + 0 /*  */), "join", &[v_pieces.clone()], &[])?, v_pairs.clone()]));
}
static SIG__confused_text: rt::Sig = rt::Sig { name: "_confused_text", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True for a constraint said as a fact about the thing in hand ("my budget is 5k").
pub fn _a_constraint_on_the_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    if !rt::isa(&v_line, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::is_none(&rt::method(&rt::g(n::G_CONSTRAINT_FACT), "match", &[rt::method(rt::k(K + 6 /*   */), "join", &[{ let o280 = rt::get(&v_line, rt::k(K + 45 /* norm */))?; if rt::truthy(&o280) { o280 } else { rt::k(K + 31).clone() } }], &[])?], &[])?)));
}
static SIG__a_constraint_on_the_thing: rt::Sig = rt::Sig { name: "_a_constraint_on_the_thing", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// One reading of the user's line, before the second chance at the words in it.
pub fn _read_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_read = V::Undef;
    let mut v_after = V::Undef;
    let mut v_history = V::Undef;
    let mut v_previous_text = V::Undef;
    let mut v_previous = V::Undef;
    let mut v_previous_entities = V::Undef;
    let mut v_previous_topic = V::Undef;
    let mut v__ = V::Undef;
    let mut v_carried_text = V::Undef;
    let mut v_carried = V::Undef;
    let mut v_carried_is_older = V::Undef;
    let mut v_constraint_before = V::Undef;
    let mut v_own_subject = V::Undef;
    let mut v_earlier = V::Undef;
    let mut v_earlier_entities = V::Undef;
    let mut v_earlier_subject = V::Undef;
    let mut v_ref = V::Undef;
    let mut v_about = V::Undef;
    let mut v_topic_line = V::Undef;
    let mut v_after_entities = V::Undef;
    let mut v_entities = V::Undef;
    let mut v_continues = V::Undef;
    let mut v_inherited = V::Undef;
    let mut v_claimed = V::Undef;
    let mut v_asks_something = V::Undef;
    let mut v_own_topic = V::Undef;
    let mut v_own_score = V::Undef;
    let mut v_topic = V::Undef;
    let mut v_score = V::Undef;
    let mut v_ranked = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_ask_subject = V::Undef;
    let mut v_setting = V::Undef;
    let mut v_subject_from = V::Undef;
    let mut v_topic_from = V::Undef;
    let mut v_leans_on = V::Undef;
    let mut v_intent = V::Undef;
    let mut v_presence = V::Undef;
    let mut v_plain = V::Undef;
    let mut v_words = V::Undef;
    let mut v_animal_in_hand = V::Undef;
    let mut v_over_time = V::Undef;
    let mut v_over_time_what = V::Undef;
    let mut v_last_read = V::Undef;
    let mut v_out = V::Undef;
    let mut v_carrying_on = V::Undef;
    v_memory = if rt::isa(&v_memory, &[B::dict]) { v_memory.clone() } else { V::dict(rt::Dict::default()) };
    v_line = crate::understanding::normalize::normalise(&[crate::understanding::normalize::_the_sugar_that_is_blood(&[crate::understanding::normalize::_the_part_that_hurts(&[crate::understanding::normalize::without_the_figure_of_speech(&[v_text.clone()])?])?])?])?;
    v_read = crate::understanding::kinds::classify(&[v_line.clone()])?;
    if rt::eq_str(&rt::index(&v_read, rt::k(K + 38 /* kind */))?, "thanks") {
        v_after = crate::understanding::kinds::the_line_after_a_courtesy(&[rt::index(&v_line, rt::k(K + 45 /* norm */))?])?;
        if (rt::truthy(&v_after) && !rt::contains(&rt::g(n::G_THANKED_FOR), &rt::index(&v_after, &V::Int(0))?)? && rt::truthy(&self::_about_something_of_its_own(&[v_after.clone()])?)) {
            v_line = crate::understanding::normalize::normalise(&[rt::method(rt::k(K + 6 /*   */), "join", &[v_after.clone()], &[])?])?;
            v_read = crate::understanding::kinds::classify(&[v_line.clone()])?;
        }
    }
    v_history = self::_user_lines(&[v_memory.clone(), rt::g(n::G_LOOKBACK)])?;
    v_previous_text = if rt::truthy(&v_history) { rt::index(&v_history, &V::Int(-1))? } else { V::None };
    v_previous = if rt::truthy(&v_previous_text) { crate::understanding::normalize::normalise(&[v_previous_text.clone()])? } else { V::None };
    v_previous_entities = if rt::truthy(&v_previous) { crate::understanding::topics::detect_entities(&[v_previous.clone(), V::None])? } else { V::list(vec![]) };
    v_previous_topic = V::None;
    if rt::truthy(&v_previous) {
        let w282 = crate::understanding::topics::detect_topic(&[v_previous.clone(), V::None, v_previous_entities.clone(), V::None])?;
        let u282 = rt::unpack(&w282, 2)?;
        v_previous_topic = u282[0].clone();
        v__ = u282[1].clone();
    }
    let p283_0 = v_previous_text.clone();
    let p283_1 = v_previous.clone();
    v_carried_text = p283_0;
    v_carried = p283_1;
    v_carried_is_older = V::Bool(false);
    v_constraint_before = self::_a_constraint_on_the_thing(&[v_previous.clone()])?;
    if (rt::truthy(&v_previous) && (!rt::truthy(&v_previous_entities) || rt::truthy(&v_constraint_before))) {
        v_own_subject = if rt::truthy(&v_constraint_before) { V::None } else { crate::understanding::topics::subject_topic(&[v_previous.clone(), v_previous_entities.clone()])? };
        let w284 = self::_pointed_at(&[rt::slice(&v_history, &V::None, &V::Int(-1), &V::None)?])?;
        let u284 = rt::unpack(&w284, 2)?;
        v_earlier = u284[0].clone();
        v_earlier_entities = u284[1].clone();
        if (!rt::truthy(&v_earlier_entities) && rt::meets(&rt::b(B::set, &[rt::index(&v_line, rt::k(K + 45 /* norm */))?], &[])?, &rt::g(n::G_ANY_PRONOUN))?) {
            let w285 = self::_the_recorded_subject(&[v_memory.clone()])?;
            let u285 = rt::unpack(&w285, 2)?;
            v_earlier = u285[0].clone();
            v_earlier_entities = u285[1].clone();
            v_carried_is_older = V::Bool(rt::truthy(&v_earlier_entities));
        }
        if (rt::truthy(&v_earlier_entities) && !rt::is_none(&v_own_subject) && !rt::truthy(&v_constraint_before)) {
            v_earlier_subject = crate::understanding::topics::subject_topic(&[v_earlier.clone(), v_earlier_entities.clone()])?;
            if (!rt::is_none(&v_earlier_subject) && !rt::eq(&v_earlier_subject, &v_own_subject)) {
                let p286_0 = V::None;
                let p286_1 = V::list(vec![]);
                v_earlier = p286_0;
                v_earlier_entities = p286_1;
                v_carried_is_older = V::Bool(false);
            }
        }
        if rt::truthy(&v_earlier_entities) {
            v_previous_entities = v_earlier_entities.clone();
            let p287_0 = rt::index(&v_earlier, rt::k(K + 21 /* text */))?;
            let p287_1 = v_earlier.clone();
            v_carried_text = p287_0;
            v_carried = p287_1;
            if rt::is_none(&v_previous_topic) {
                v_previous_topic = rt::index(&crate::understanding::topics::detect_topic(&[v_earlier.clone(), V::None, v_earlier_entities.clone(), V::None])?, &V::Int(0))?;
            }
        }
    }
    v_ref = crate::understanding::references::resolve(&[v_line.clone(), v_read.clone(), v_previous.clone(), v_previous_entities.clone(), v_previous_topic.clone()])?;
    v_about = crate::understanding::kinds::after_any_link(&[rt::index(&v_line, rt::k(K + 45 /* norm */))?])?;
    v_topic_line = v_line.clone();
    v_after_entities = if rt::truthy(&v_about) { crate::understanding::topics::detect_entities(&[crate::understanding::normalize::normalise(&[rt::method(rt::k(K + 6 /*   */), "join", &[v_about.clone()], &[])?])?, V::None])? } else { V::None };
    if (!rt::is_none(&v_after_entities) && !rt::is_none(&crate::understanding::topics::subject_topic(&[crate::understanding::normalize::normalise(&[rt::method(rt::k(K + 6 /*   */), "join", &[v_about.clone()], &[])?])?, v_after_entities.clone()])?)) {
        let p288_0 = crate::understanding::normalize::normalise(&[rt::method(rt::k(K + 6 /*   */), "join", &[v_about.clone()], &[])?])?;
        let p288_1 = v_after_entities.clone();
        v_topic_line = p288_0;
        v_entities = p288_1;
    } else {
        v_entities = crate::understanding::topics::detect_entities(&[v_line.clone(), V::None])?;
    }
    v_continues = { let o289 = rt::index(&v_ref, rt::k(K + 60 /* followup */))?; if rt::truthy(&o289) { o289 } else { V::Bool(rt::is_none(&crate::understanding::topics::subject_topic(&[v_topic_line.clone(), v_entities.clone()])?)) } };
    v_inherited = V::None;
    if (rt::truthy(&v_continues) && !rt::truthy(&self::_changes_subject(&[v_line.clone()])?)) {
        v_claimed = rt::get(&v_memory, rt::k(K + 28 /* topic */))?;
        if (rt::isa(&v_claimed, &[B::str]) && rt::truthy(&v_claimed)) {
            v_inherited = v_claimed.clone();
        } else {
            v_inherited = { let o290 = self::_recent_topic(&[v_history.clone()])?; if rt::truthy(&o290) { o290 } else { v_previous_topic.clone() } };
        }
    }
    if (rt::eq_str(&rt::index(&v_read, rt::k(K + 38 /* kind */))?, "statement") && !rt::truthy(&rt::index(&v_read, rt::k(K + 85 /* asks */))?) && { let mut r291 = false;
    'g291: for x292 in rt::iter(&v_entities)? {
    let v_entity = x292;
    if rt::eq_str(&rt::index(&v_entity, rt::k(K + 20 /* type */))?, "place") { r291 = true; break 'g291; }
    }
r291 } && rt::truthy(&crate::understanding::kinds::noun_phrase_request(&[v_line.clone()])?)) {
        let w293 = rt::k(K + 87 /* request */).clone();
        rt::set_index(&v_read, rt::k(K + 36 /* intent */), w293)?;
        let w294 = V::list(vec![rt::k(K + 88 /* recommend */).clone()]);
        rt::set_index(&v_read, rt::k(K + 85 /* asks */), w294)?;
        let w295 = V::Bool(false);
        rt::set_index(&v_read, rt::k(K + 89 /* replies_to_bot */), w295)?;
    }
    v_asks_something = V::Bool((rt::eq_str(&rt::index(&v_read, rt::k(K + 38 /* kind */))?, "question") || rt::contains(rt::k(K + 90), &rt::index(&v_read, rt::k(K + 36 /* intent */))?)?));
    let w296 = crate::understanding::topics::detect_topic(&[v_topic_line.clone(), V::None, v_entities.clone(), v_asks_something.clone()])?;
    let u296 = rt::unpack(&w296, 2)?;
    v_own_topic = u296[0].clone();
    v_own_score = u296[1].clone();
    let w297 = crate::understanding::topics::detect_topic(&[v_topic_line.clone(), v_inherited.clone(), v_entities.clone(), v_asks_something.clone()])?;
    let u297 = rt::unpack(&w297, 2)?;
    v_topic = u297[0].clone();
    v_score = u297[1].clone();
    v_ranked = V::list({ let mut l298: Vec<V> = Vec::new();
    for x299 in rt::iter(&crate::understanding::topics::rank_topics(&[v_topic_line.clone(), V::None, v_entities.clone(), v_asks_something.clone()])?)? {
    let u300 = rt::unpack(&x299, 2)?;
    let v_name = u300[0].clone();
    let v_points = u300[1].clone();
    l298.push(v_name.clone());
    }
l298 });
    if rt::truthy(&self::_a_stop_in_a_chat_about_something(&[rt::index(&v_line, rt::k(K + 45 /* norm */))?, v_memory.clone()])?) {
        if rt::eq_str(&rt::get(&v_read, rt::k(K + 36 /* intent */))?, "about_bot") {
            let w301 = rt::k(K + 37 /* question */).clone();
            rt::set_index(&v_read, rt::k(K + 36 /* intent */), w301)?;
        }
        let w302 = V::Bool(false);
        rt::set_index(&v_read, rt::k(K + 35 /* about_bot */), w302)?;
        let w303 = V::None;
        rt::set_index(&v_read, rt::k(K + 91 /* about_bot_kind */), w303)?;
    }
    if (rt::is_none(&v_topic) && !rt::truthy(&crate::understanding::kinds::opening_line(&[rt::index(&v_line, rt::k(K + 45 /* norm */))?])?) && rt::truthy(&self::_about_the_bot(&[v_line.clone(), v_read.clone(), v_entities.clone()])?)) {
        v_topic = rt::g(n::G_ABOUT_THE_BOT);
        v_ranked = rt::add(&V::list(vec![rt::g(n::G_ABOUT_THE_BOT)]), &V::list({ let mut l304: Vec<V> = Vec::new();
        for x305 in rt::iter(&v_ranked)? {
        let v_name = x305;
        if !!rt::eq(&v_name, &rt::g(n::G_ABOUT_THE_BOT)) { continue; }
        l304.push(v_name.clone());
        }
l304 }))?;
    } else {
        if (rt::is_none(&v_topic) && rt::contains(rt::k(K + 92), &rt::index(&v_read, rt::k(K + 36 /* intent */))?)?) {
            v_topic = rt::k(K + 93 /* small-talk */).clone();
        } else {
            if (rt::is_none(&v_topic) && rt::eq_str(&rt::get(&v_read, rt::k(K + 95 /* state_owner */))?, "self") && rt::truthy(&rt::get(&v_read, rt::k(K + 96 /* emotion */))?) && !rt::truthy(&v_entities) && !rt::contains(rt::k(K + 97), &rt::index(&v_read, rt::k(K + 36 /* intent */))?)?) {
                v_topic = rt::k(K + 98 /* feelings */).clone();
                v_ranked = rt::add(&V::list(vec![rt::k(K + 98 /* feelings */).clone()]), &V::list({ let mut l306: Vec<V> = Vec::new();
                for x307 in rt::iter(&v_ranked)? {
                let v_name = x307;
                if !!rt::eq_str(&v_name, "feelings") { continue; }
                l306.push(v_name.clone());
                }
l306 }))?;
            }
        }
    }
    if (rt::eq_str(&rt::index(&v_read, rt::k(K + 38 /* kind */))?, "question") && rt::eq_str(&v_topic, "small-talk") && rt::contains(&v_ranked, &rt::g(n::G_OWN_QUESTION_TOPIC))?) {
        v_topic = rt::g(n::G_OWN_QUESTION_TOPIC);
        v_ranked = rt::add(&V::list(vec![rt::g(n::G_OWN_QUESTION_TOPIC)]), &V::list({ let mut l308: Vec<V> = Vec::new();
        for x309 in rt::iter(&v_ranked)? {
        let v_name = x309;
        if !!rt::eq(&v_name, &rt::g(n::G_OWN_QUESTION_TOPIC)) { continue; }
        l308.push(v_name.clone());
        }
l308 }))?;
    }
    v_subject = 'n310: {     for x311 in rt::iter(&v_entities)? {
    let v_entity = x311;
    if !rt::contains(&rt::g(n::G_SUBJECT_TYPES), &rt::index(&v_entity, rt::k(K + 20 /* type */))?)? { continue; }
    break 'n310 rt::lower(&rt::index(&v_entity, rt::k(K + 21 /* text */))?)?;
    }
V::None };
    let w312 = self::_the_thing_the_ask_names(&[rt::index(&v_line, rt::k(K + 99 /* clauses */))?, rt::get(&v_line, rt::k(K + 100 /* focus */))?, v_entities.clone()])?;
    let u312 = rt::unpack(&w312, 3)?;
    v_ask_subject = u312[0].clone();
    v_setting = u312[1].clone();
    v_subject_from = u312[2].clone();
    v_topic_from = crate::understanding::topics::the_words_that_said(&[v_line.clone(), v_topic.clone(), v_entities.clone()])?;
    v_leans_on = self::_leans_on(&[v_line.clone(), v_read.clone(), v_ref.clone(), v_carried_text.clone(), v_carried.clone(), v_previous.clone(), v_own_topic.clone(), v_previous_topic.clone(), v_previous_entities.clone(), v_carried_is_older.clone(), rt::get(&v_memory, rt::k(K + 28 /* topic */))?])?;
    v_intent = rt::index(&v_read, rt::k(K + 36 /* intent */))?;
    if (!rt::truthy(&v_ranked) && rt::contains(rt::k(K + 101), &v_intent)? && rt::truthy(&crate::understanding::kinds::opening_line(&[rt::index(&v_line, rt::k(K + 45 /* norm */))?])?)) {
        v_intent = rt::k(K + 102 /* opening */).clone();
    } else {
        if (!rt::truthy(&v_entities) && !rt::truthy(&v_leans_on) && rt::contains(rt::k(K + 97), &v_intent)? && rt::truthy(&self::_opens_the_conversation(&[v_previous.clone()])?) && !(rt::truthy(&v_previous_topic) || rt::truthy(&v_previous_entities)) && rt::truthy(&self::asks_with_nothing_named(&[rt::index(&v_line, rt::k(K + 45 /* norm */))?])?)) {
            v_intent = rt::k(K + 102 /* opening */).clone();
        } else {
            if (rt::contains(rt::k(K + 101), &v_intent)? && rt::truthy(&crate::understanding::kinds::talk_frame(&[rt::index(&v_line, rt::k(K + 45 /* norm */))?])?)) {
                v_intent = rt::k(K + 102 /* opening */).clone();
            }
        }
    }
    v_presence = { let o313 = self::_presence(&[v_line.clone()])?; if rt::truthy(&o313) { o313 } else { self::_asks_for_a_moment(&[v_line.clone()])? } };
    if (rt::truthy(&v_presence) && rt::contains(&rt::g(n::G_PRESENCE_NOT), &rt::index(&v_read, rt::k(K + 36 /* intent */))?)?) {
        v_presence = { let o314 = V::Bool(rt::meets(&rt::b(B::set, &[rt::index(&v_line, rt::k(K + 45 /* norm */))?], &[])?, &rt::bit_or(&rt::g(n::G_PRESENCE_SUBJECT), &rt::g(n::G_PRESENCE_ASKER))?)?); if rt::truthy(&o314) { o314 } else { self::_asks_for_a_moment(&[v_line.clone()])? } };
    }
    if rt::truthy(&v_presence) {
        v_intent = rt::k(K + 103 /* presence */).clone();
    }
    v_plain = self::_a_word_that_depends_on_the_owner(&[rt::index(&v_line, rt::k(K + 75 /* plain */))?, v_entities.clone(), rt::index(&v_read, rt::k(K + 95 /* state_owner */))?])?;
    v_words = crate::understanding::breeds::the_animal_a_breed_is(&[rt::index(&v_line, rt::k(K + 34 /* words */))?])?;
    v_animal_in_hand = crate::understanding::references::the_animal_in_hand(&[v_ref.clone(), v_words.clone()])?;
    if !rt::truthy(&v_animal_in_hand) {
        v_animal_in_hand = crate::understanding::references::the_animal_the_chat_is_on(&[v_words.clone(), if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 104 /* understood */))? } else { V::None }])?;
    }
    let w315 = crate::understanding::kinds::over_time(&[v_line.clone(), v_read.clone(), V::None, V::Bool(false)])?;
    let u315 = rt::unpack(&w315, 2)?;
    v_over_time = u315[0].clone();
    v_over_time_what = u315[1].clone();
    v_last_read = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 104 /* understood */))? } else { V::None };
    v_out = { let mut d316 = rt::Dict::default();
rt::dict_put(&mut d316, rt::k(K + 21 /* text */).clone(), if rt::isa(&v_text, &[B::str]) { v_text.clone() } else { rt::k(K + 0 /*  */).clone() })?;
rt::dict_put(&mut d316, rt::k(K + 56 /* clean */).clone(), rt::index(&v_line, rt::k(K + 56 /* clean */))?)?;
rt::dict_put(&mut d316, rt::k(K + 34 /* words */).clone(), v_words.clone())?;
rt::dict_put(&mut d316, rt::k(K + 75 /* plain */).clone(), v_plain.clone())?;
rt::dict_put(&mut d316, rt::k(K + 105 /* animal_in_hand */).clone(), v_animal_in_hand.clone())?;
rt::dict_put(&mut d316, rt::k(K + 106 /* change_of_subject */).clone(), V::Bool(rt::truthy(&rt::get(&v_line, rt::k(K + 106 /* change_of_subject */))?)))?;
rt::dict_put(&mut d316, rt::k(K + 107 /* dropped_subject */).clone(), rt::index(&v_line, rt::k(K + 107 /* dropped_subject */))?)?;
rt::dict_put(&mut d316, rt::k(K + 108 /* sense */).clone(), crate::understanding::senses::senses(&[v_line.clone()])?)?;
rt::dict_put(&mut d316, rt::k(K + 109 /* over_time */).clone(), v_over_time.clone())?;
rt::dict_put(&mut d316, rt::k(K + 110 /* over_time_what */).clone(), v_over_time_what.clone())?;
rt::dict_put(&mut d316, rt::k(K + 111 /* kept */).clone(), rt::get(&v_line, rt::k(K + 111 /* kept */))?)?;
rt::dict_put(&mut d316, rt::k(K + 38 /* kind */).clone(), if rt::truthy(&v_presence) { rt::k(K + 37 /* question */).clone() } else { rt::index(&v_read, rt::k(K + 38 /* kind */))? })?;
rt::dict_put(&mut d316, rt::k(K + 36 /* intent */).clone(), v_intent.clone())?;
rt::dict_put(&mut d316, rt::k(K + 112 /* asks_how_i_am */).clone(), { let o317 = crate::understanding::kinds::asks_how_i_am(&[rt::index(&v_line, rt::k(K + 45 /* norm */))?])?; if !rt::truthy(&o317) { o317 } else { V::Bool(rt::contains(rt::k(K + 113), &v_intent)?) } })?;
rt::dict_put(&mut d316, rt::k(K + 103 /* presence */).clone(), v_presence.clone())?;
rt::dict_put(&mut d316, rt::k(K + 85 /* asks */).clone(), rt::index(&v_read, rt::k(K + 85 /* asks */))?)?;
rt::dict_put(&mut d316, rt::k(K + 114 /* tag */).clone(), V::Bool(rt::truthy(&rt::get(&v_read, rt::k(K + 114 /* tag */))?)))?;
rt::dict_put(&mut d316, rt::k(K + 115 /* taking_up */).clone(), crate::understanding::kinds::taking_up(&[v_line.clone(), v_read.clone()])?)?;
rt::dict_put(&mut d316, rt::k(K + 116 /* shift */).clone(), crate::understanding::kinds::shift_worked(&[rt::index(&v_line, rt::k(K + 56 /* clean */))?])?)?;
rt::dict_put(&mut d316, rt::k(K + 117 /* care_home */).clone(), { let o318 = crate::understanding::kinds::a_care_home(&[rt::index(&v_line, rt::k(K + 56 /* clean */))?])?; if rt::truthy(&o318) { o318 } else { crate::understanding::kinds::a_home_carried_forward(&[rt::index(&v_line, rt::k(K + 56 /* clean */))?, self::_user_lines(&[v_memory.clone(), rt::g(n::G_HOME_LOOKBACK)])?])? } })?;
rt::dict_put(&mut d316, rt::k(K + 118 /* setup */).clone(), crate::understanding::kinds::the_setup(&[v_line.clone()])?)?;
rt::dict_put(&mut d316, rt::k(K + 119 /* help_ask */).clone(), rt::index(&v_read, rt::k(K + 119 /* help_ask */))?)?;
rt::dict_put(&mut d316, rt::k(K + 120 /* asks_a_verdict */).clone(), rt::index(&v_read, rt::k(K + 120 /* asks_a_verdict */))?)?;
rt::dict_put(&mut d316, rt::k(K + 96 /* emotion */).clone(), rt::index(&v_read, rt::k(K + 96 /* emotion */))?)?;
rt::dict_put(&mut d316, rt::k(K + 95 /* state_owner */).clone(), rt::index(&v_read, rt::k(K + 95 /* state_owner */))?)?;
rt::dict_put(&mut d316, rt::k(K + 121 /* shortage */).clone(), rt::get(&v_read, rt::k(K + 121 /* shortage */))?)?;
rt::dict_put(&mut d316, rt::k(K + 122 /* polarity */).clone(), rt::index(&v_read, rt::k(K + 122 /* polarity */))?)?;
rt::dict_put(&mut d316, rt::k(K + 123 /* warmth */).clone(), crate::understanding::topics::the_warmth_said(&[rt::index(&v_line, rt::k(K + 45 /* norm */))?])?)?;
rt::dict_put(&mut d316, rt::k(K + 124 /* body */).clone(), crate::understanding::body::read(&[rt::index(&v_line, rt::k(K + 30 /* norm_text */))?])?)?;
rt::dict_put(&mut d316, rt::k(K + 125 /* own_output */).clone(), crate::understanding::topics::own_output_word(&[rt::index(&v_line, rt::k(K + 45 /* norm */))?])?)?;
rt::dict_put(&mut d316, rt::k(K + 126 /* short */).clone(), rt::index(&v_read, rt::k(K + 126 /* short */))?)?;
rt::dict_put(&mut d316, rt::k(K + 127 /* first_person */).clone(), rt::index(&v_read, rt::k(K + 127 /* first_person */))?)?;
rt::dict_put(&mut d316, rt::k(K + 35 /* about_bot */).clone(), rt::index(&v_read, rt::k(K + 35 /* about_bot */))?)?;
rt::dict_put(&mut d316, rt::k(K + 91 /* about_bot_kind */).clone(), rt::index(&v_read, rt::k(K + 91 /* about_bot_kind */))?)?;
rt::dict_put(&mut d316, rt::k(K + 128 /* counts_the_bots_own_day */).clone(), V::Bool(rt::truthy(&rt::get(&v_read, rt::k(K + 128 /* counts_the_bots_own_day */))?)))?;
rt::dict_put(&mut d316, rt::k(K + 89 /* replies_to_bot */).clone(), rt::index(&v_read, rt::k(K + 89 /* replies_to_bot */))?)?;
rt::dict_put(&mut d316, rt::k(K + 129 /* agrees_to_try */).clone(), V::Bool((rt::truthy(&rt::get(&v_read, rt::k(K + 129 /* agrees_to_try */))?) && rt::eq_str(&v_intent, "ack"))))?;
rt::dict_put(&mut d316, rt::k(K + 131 /* wants_a_quiz */).clone(), V::Bool(rt::truthy(&rt::get(&v_read, rt::k(K + 131 /* wants_a_quiz */))?)))?;
rt::dict_put(&mut d316, rt::k(K + 132 /* agreement */).clone(), rt::get(&v_read, rt::k(K + 132 /* agreement */))?)?;
rt::dict_put(&mut d316, rt::k(K + 133 /* tight_on_money */).clone(), crate::understanding::topics::tight_on_money(&[rt::index(&v_line, rt::k(K + 45 /* norm */))?, rt::index(&v_read, rt::k(K + 38 /* kind */))?, { let o319 = rt::get(&v_line, rt::k(K + 21 /* text */))?; if rt::truthy(&o319) { o319 } else { rt::k(K + 0 /*  */).clone() } }])?)?;
rt::dict_put(&mut d316, rt::k(K + 134 /* amount_left */).clone(), V::Bool(!rt::is_none(&crate::understanding::topics::purse_till_at(&[rt::index(&v_line, rt::k(K + 45 /* norm */))?, { let o320 = rt::get(&v_line, rt::k(K + 21 /* text */))?; if rt::truthy(&o320) { o320 } else { rt::k(K + 0 /*  */).clone() } }])?)))?;
rt::dict_put(&mut d316, rt::k(K + 135 /* routine */).clone(), crate::understanding::kinds::is_a_routine(&[v_line.clone(), v_read.clone()])?)?;
rt::dict_put(&mut d316, rt::k(K + 136 /* a_load_carried */).clone(), self::a_load_carried(&[rt::index(&v_line, rt::k(K + 56 /* clean */))?])?)?;
rt::dict_put(&mut d316, rt::k(K + 137 /* car_fault */).clone(), crate::understanding::cars::a_broken_car_is_the_subject(&[rt::index(&v_line, rt::k(K + 56 /* clean */))?, self::_user_lines(&[v_memory.clone(), rt::g(crate::understanding::cars::n::G_LOOKBACK)])?])?)?;
rt::dict_put(&mut d316, rt::k(K + 138 /* summons */).clone(), rt::index(&v_read, rt::k(K + 138 /* summons */))?)?;
rt::dict_put(&mut d316, rt::k(K + 139 /* asks_back */).clone(), rt::index(&v_read, rt::k(K + 139 /* asks_back */))?)?;
rt::dict_put(&mut d316, rt::k(K + 72 /* stand_in */).clone(), self::_stand_in_here(&[v_text.clone()])?)?;
rt::dict_put(&mut d316, rt::k(K + 140 /* excludes */).clone(), { let o321 = rt::get(&v_read, rt::k(K + 140 /* excludes */))?; if rt::truthy(&o321) { o321 } else { V::list(vec![]) } })?;
rt::dict_put(&mut d316, rt::k(K + 141 /* constraint */).clone(), V::Bool(rt::truthy(&rt::get(&v_read, rt::k(K + 141 /* constraint */))?)))?;
rt::dict_put(&mut d316, rt::k(K + 142 /* confusion */).clone(), crate::understanding::confusion::confusion_of(&[v_line.clone()])?)?;
rt::dict_put(&mut d316, rt::k(K + 143 /* suggestion */).clone(), rt::get(&v_read, rt::k(K + 143 /* suggestion */))?)?;
rt::dict_put(&mut d316, rt::k(K + 144 /* ruled_out */).clone(), { let o322 = rt::get(&v_read, rt::k(K + 144 /* ruled_out */))?; if rt::truthy(&o322) { o322 } else { V::list(vec![]) } })?;
rt::dict_put(&mut d316, rt::k(K + 45 /* norm */).clone(), rt::index(&v_line, rt::k(K + 45 /* norm */))?)?;
rt::dict_put(&mut d316, rt::k(K + 30 /* norm_text */).clone(), rt::index(&v_line, rt::k(K + 30 /* norm_text */))?)?;
rt::dict_put(&mut d316, rt::k(K + 70 /* fixes */).clone(), rt::index(&v_line, rt::k(K + 70 /* fixes */))?)?;
rt::dict_put(&mut d316, rt::k(K + 99 /* clauses */).clone(), rt::index(&v_line, rt::k(K + 99 /* clauses */))?)?;
rt::dict_put(&mut d316, rt::k(K + 100 /* focus */).clone(), rt::index(&v_line, rt::k(K + 100 /* focus */))?)?;
rt::dict_put(&mut d316, rt::k(K + 145 /* asking */).clone(), { let o323 = rt::get(&v_line, rt::k(K + 145 /* asking */))?; if rt::truthy(&o323) { o323 } else { rt::index(&v_line, rt::k(K + 100 /* focus */))? } })?;
rt::dict_put(&mut d316, rt::k(K + 146 /* signals */).clone(), rt::index(&v_line, rt::k(K + 146 /* signals */))?)?;
rt::dict_put(&mut d316, rt::k(K + 28 /* topic */).clone(), v_topic.clone())?;
rt::dict_put(&mut d316, rt::k(K + 147 /* topic_score */).clone(), v_score.clone())?;
rt::dict_put(&mut d316, rt::k(K + 148 /* topics */).clone(), v_ranked.clone())?;
rt::dict_put(&mut d316, rt::k(K + 149 /* topic_own */).clone(), v_own_topic.clone())?;
rt::dict_put(&mut d316, rt::k(K + 150 /* topic_own_score */).clone(), v_own_score.clone())?;
rt::dict_put(&mut d316, rt::k(K + 18 /* topic_from */).clone(), v_topic_from.clone())?;
rt::dict_put(&mut d316, rt::k(K + 151 /* topic_is_a_brush */).clone(), V::Bool({ let mut r324 = true;
    'g324: for x325 in rt::iter(&v_topic_from)? {
    let u326 = rt::unpack(&x325, 2)?;
    let v__word = u326[0].clone();
    let v_weight = u326[1].clone();
    if !rt::lt(&v_weight, &V::Int(2))? { r324 = false; break 'g324; }
    }
r324 }))?;
rt::dict_put(&mut d316, rt::k(K + 152 /* unsure */).clone(), crate::understanding::topics::unsure_words(&[{ let o327 = rt::get(&v_line, rt::k(K + 45 /* norm */))?; if rt::truthy(&o327) { o327 } else { V::list(vec![]) } }, { let o328 = v_own_topic.clone(); if rt::truthy(&o328) { o328 } else { v_topic.clone() } }])?)?;
rt::dict_put(&mut d316, rt::k(K + 19 /* entities */).clone(), v_entities.clone())?;
rt::dict_put(&mut d316, rt::k(K + 153 /* person_names */).clone(), crate::understanding::topics::person_names(&[v_line.clone()])?)?;
rt::dict_put(&mut d316, rt::k(K + 154 /* background */).clone(), V::list({ let mut l329: Vec<V> = Vec::new();
    for x330 in rt::iter(&rt::b(B::sorted, &[crate::understanding::normalize::background_positions(&[rt::index(&v_line, rt::k(K + 45 /* norm */))?])?], &[])?)? {
    let v_index = x330;
    l329.push(rt::index(&rt::index(&v_line, rt::k(K + 45 /* norm */))?, &v_index)?);
    }
l329 }))?;
rt::dict_put(&mut d316, rt::k(K + 155 /* intensifier */).clone(), rt::b(B::list, &[{ let o331 = rt::get(&v_line, rt::k(K + 155 /* intensifier */))?; if rt::truthy(&o331) { o331 } else { V::list(vec![]) } }], &[])?)?;
rt::dict_put(&mut d316, rt::k(K + 156 /* intensifier_left */).clone(), rt::b(B::list, &[{ let o332 = rt::get(&v_line, rt::k(K + 156 /* intensifier_left */))?; if rt::truthy(&o332) { o332 } else { V::list(vec![]) } }], &[])?)?;
rt::dict_put(&mut d316, rt::k(K + 57 /* subject */).clone(), v_subject.clone())?;
rt::dict_put(&mut d316, rt::k(K + 157 /* subject_unclear */).clone(), crate::understanding::topics::unclear_subject(&[rt::index(&v_line, rt::k(K + 45 /* norm */))?, v_inherited.clone(), v_previous.clone()])?)?;
rt::dict_put(&mut d316, rt::k(K + 158 /* ask_subject */).clone(), v_ask_subject.clone())?;
rt::dict_put(&mut d316, rt::k(K + 69 /* setting */).clone(), v_setting.clone())?;
rt::dict_put(&mut d316, rt::k(K + 159 /* subject_from */).clone(), v_subject_from.clone())?;
rt::dict_put(&mut d316, rt::k(K + 160 /* numbers */).clone(), crate::understanding::topics::detect_numbers(&[v_line.clone()])?)?;
rt::dict_put(&mut d316, rt::k(K + 161 /* tried */).clone(), crate::understanding::attempts::things_tried(&[if rt::isa(&rt::get(&v_line, rt::k(K + 21 /* text */))?, &[B::str]) { rt::index(&v_line, rt::k(K + 21 /* text */))? } else { rt::k(K + 0 /*  */).clone() }, rt::index(&v_line, rt::k(K + 45 /* norm */))?])?)?;
rt::dict_put(&mut d316, rt::k(K + 162 /* keywords */).clone(), self::_keywords(&[rt::index(&v_line, rt::k(K + 45 /* norm */))?])?)?;
rt::dict_put(&mut d316, rt::k(K + 73 /* ref */).clone(), v_ref.clone())?;
rt::dict_put(&mut d316, rt::k(K + 60 /* followup */).clone(), rt::index(&v_ref, rt::k(K + 60 /* followup */))?)?;
rt::dict_put(&mut d316, rt::k(K + 163 /* someone_new */).clone(), crate::understanding::references::person_is_new(&[v_line.clone(), v_previous_entities.clone()])?)?;
rt::dict_put(&mut d316, rt::k(K + 164 /* asks_what_was_meant */).clone(), { let o333 = rt::index(&v_read, rt::k(K + 164 /* asks_what_was_meant */))?; if !rt::truthy(&o333) { o333 } else { self::_the_meaning_is_applied_to_what_was_said(&[v_line.clone(), v_leans_on.clone(), v_memory.clone()])? } })?;
rt::dict_put(&mut d316, rt::k(K + 66 /* leans_on */).clone(), v_leans_on.clone())?;
V::dict(d316) };
    v_carrying_on = crate::understanding::kinds::over_time(&[v_line.clone(), v_out.clone(), v_last_read.clone(), V::Bool(true)])?;
    if !rt::is_none(&v_carrying_on) {
        let w334 = v_carrying_on.clone();
        let u334 = rt::unpack(&w334, 2)?;
        let w335 = u334[0].clone();
        rt::set_index(&v_out, rt::k(K + 109 /* over_time */), w335)?;
        let w336 = u334[1].clone();
        rt::set_index(&v_out, rt::k(K + 110 /* over_time_what */), w336)?;
    }
    return Ok(v_out.clone());
}
static SIG__read_line: rt::Sig = rt::Sig { name: "_read_line", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_attempts, rt::import_from(crate::understanding::ID, "attempts")?);
    rt::gset(n::G_body, rt::import_from(crate::understanding::ID, "body")?);
    rt::gset(n::G_breeds, rt::import_from(crate::understanding::ID, "breeds")?);
    rt::gset(n::G_cars, rt::import_from(crate::understanding::ID, "cars")?);
    rt::gset(n::G_kinds, rt::import_from(crate::understanding::ID, "kinds")?);
    rt::gset(n::G_lexicon, rt::import_from(crate::understanding::ID, "lexicon")?);
    rt::gset(n::G_normalize, rt::import_from(crate::understanding::ID, "normalize")?);
    rt::gset(n::G_references, rt::import_from(crate::understanding::ID, "references")?);
    rt::gset(n::G_senses, rt::import_from(crate::understanding::ID, "senses")?);
    rt::gset(n::G_topics, rt::import_from(crate::understanding::ID, "topics")?);
    rt::gset(n::G_background_positions, rt::import_from(crate::understanding::normalize::ID, "background_positions")?);
    rt::gset(n::G_normalise, rt::import_from(crate::understanding::normalize::ID, "normalise")?);
    rt::gset(n::G_respell_urgent, rt::import_from(crate::understanding::normalize::ID, "respell_urgent")?);
    rt::gset(n::G__the_part_that_hurts, rt::import_from(crate::understanding::normalize::ID, "_the_part_that_hurts")?);
    rt::gset(n::G__the_sugar_that_is_blood, rt::import_from(crate::understanding::normalize::ID, "_the_sugar_that_is_blood")?);
    rt::gset(n::G_without_the_figure_of_speech, rt::import_from(crate::understanding::normalize::ID, "without_the_figure_of_speech")?);
    rt::gset(n::G_confusion, rt::import_from(crate::understanding::ID, "confusion")?);
    rt::gset(n::G_STOPWORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 165))?], &[])?);
    rt::gset(n::G_MAX_KEYWORDS, V::Int(14));
    rt::gset(n::G_LOOKBACK, V::Int(4));
    rt::gset(n::G_CARRY_TOPIC, V::Int(2));
    rt::gset(n::G_CARRY_WORDS, V::Int(8));
    rt::gset(n::G_CARRY_PASS, rt::b(B::frozenset, &[rt::split(rt::k(K + 166 /* empty greeting farewell thanks ack smalltalk laugh about_bot */))?], &[])?);
    rt::gset(n::G_THANKED_FOR, rt::b(B::frozenset, &[rt::split(rt::k(K + 167 /* for about of so again */))?], &[])?);
    rt::gset(n::G_DID_IT, rt::b(B::frozenset, &[rt::split(rt::k(K + 168))?], &[])?);
    rt::gset(n::G_PRAISED, rt::b(B::frozenset, &[rt::split(rt::k(K + 169))?], &[])?);
    rt::gset(n::G_ABOUT_THE_BOT, rt::k(K + 170 /* about-the-bot */).clone());
    rt::gset(n::G_SECOND_PERSON, rt::b(B::frozenset, &[rt::split(rt::k(K + 171 /* you your yours yourself u ur youre ya ye yous */))?], &[])?);
    rt::gset(n::G_ASKING_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 172 /* what which who whom whose where when why */))?], &[])?);
    rt::gset(n::G_COPULA_AUX, rt::b(B::frozenset, &[rt::split(rt::k(K + 173 /* do does did are is was were have has will would */))?], &[])?);
    rt::gset(n::G_MODAL_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 174 /* can cant cannot could */))?], &[])?);
    rt::gset(n::G_MODAL_STATE, rt::b(B::frozenset, &[rt::split(rt::k(K + 175))?], &[])?);
    rt::gset(n::G_WHO_ENDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 176 /* from here there */))?], &[])?);
    rt::gset(n::G_AFTER_BOT_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 177))?], &[])?);
    rt::gset(n::G_BOT_STATE, rt::bit_or(&rt::g_checked(n::G_MODAL_STATE, "MODAL_STATE")?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 178))?], &[])?)?);
    rt::gset(n::G_BOT_NOUNS, rt::b(B::frozenset, &[rt::split(rt::k(K + 179))?], &[])?);
    rt::gset(n::G_HYPOTHETICAL, rt::b(B::frozenset, &[rt::split(rt::k(K + 180 /* would wouldnt wouldve */))?], &[])?);
    rt::gset(n::G_DAY_VERBS, rt::b(B::frozenset, &[rt::split(rt::k(K + 181 /* was is are did has have were s */))?], &[])?);
    rt::gset(n::G_MEANING_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 182 /* mean means meant */))?], &[])?);
    rt::gset(n::G_MEANING_TAIL, rt::b(B::frozenset, &[rt::split(rt::k(K + 183 /* by that this it there here then exactly you i */))?], &[])?);
    rt::gset(n::G_DAY_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 184 /* day week weekend morning night evening afternoon */))?], &[])?);
    rt::gset(n::G_SECOND_JOIN_HEAD, rt::pattern(rt::k(K + 185), &V::Int(2))?);
    rt::gset(n::G_SECOND_JOIN_TAIL, rt::pattern(rt::k(K + 186), &V::Int(2))?);
    rt::gset(n::G_CORRECTION_HEAD, rt::pattern(rt::k(K + 187), &V::Int(2))?);
    rt::gset(n::G_CORRECTION_MARKER, rt::pattern(rt::k(K + 188), &V::Int(2))?);
    rt::gset(n::G_A_VALUE_IN_FRONT_OF_NOT, rt::pattern(rt::k(K + 189 /* \\S.*\\bnot\\b */), &V::Int(2))?);
    rt::gset(n::G_OWN_VERB, rt::b(B::frozenset, &[rt::split(rt::k(K + 190))?], &[])?);
    rt::gset(n::G_A_FAULT_TO_LEND, rt::pattern(rt::k(K + 191), &V::Int(2))?);
    rt::gset(n::G__the_second_thing, rt::def(&SIG__the_second_thing, vec![], self::_the_second_thing));
    rt::gset(n::G__says_which_value_is_meant, rt::def(&SIG__says_which_value_is_meant, vec![], self::_says_which_value_is_meant));
    rt::gset(n::G__the_fault_to_lend, rt::def(&SIG__the_fault_to_lend, vec![], self::_the_fault_to_lend));
    rt::gset(n::G_STAND_IN_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 192))?], &[])?);
    rt::gset(n::G_STAND_IN_SELECTORS, rt::b(B::frozenset, &[rt::split(rt::k(K + 193 /* other first second third last next same former latter */))?], &[])?);
    rt::gset(n::G_A_DESCRIBING_SUBJECT, rt::bit_or(&rt::bit_or(&rt::bit_or(&rt::g_checked(n::G_STAND_IN_WORDS, "STAND_IN_WORDS")?, &rt::g_checked(crate::understanding::lexicon::n::G_A_STATE, "A_STATE")?)?, &rt::g_checked(crate::understanding::lexicon::n::G_FEELINGS, "FEELINGS")?)?, &rt::g_checked(crate::understanding::lexicon::n::G_A_DESCRIBING, "A_DESCRIBING")?)?);
    rt::gset(n::G_A_STAND_IN, rt::pattern(rt::k(K + 194), &V::Int(2))?);
    rt::gset(n::G__a_stand_in, rt::def(&SIG__a_stand_in, vec![], self::_a_stand_in));
    rt::gset(n::G__plural_of, rt::def(&SIG__plural_of, vec![], self::_plural_of));
    rt::gset(n::G__a_plural_word, rt::def(&SIG__a_plural_word, vec![], self::_a_plural_word));
    rt::gset(n::G_STAND_IN_NOT_THINGS, rt::b(B::frozenset, &[rt::split(rt::k(K + 195))?], &[])?);
    rt::gset(n::G__singular_of, rt::def(&SIG__singular_of, vec![], self::_singular_of));
    rt::gset(n::G__a_singular_word, rt::def(&SIG__a_singular_word, vec![], self::_a_singular_word));
    rt::gset(n::G__the_noun_to_lend, rt::def(&SIG__the_noun_to_lend, vec![V::Undef, V::Bool(false)], self::_the_noun_to_lend));
    rt::gset(n::G__with_the_noun_lent, rt::def(&SIG__with_the_noun_lent, vec![], self::_with_the_noun_lent));
    rt::gset(n::G__a_describing_word_is_the_subject, rt::def(&SIG__a_describing_word_is_the_subject, vec![], self::_a_describing_word_is_the_subject));
    rt::gset(n::G__stand_in_here, rt::def(&SIG__stand_in_here, vec![], self::_stand_in_here));
    rt::gset(n::G__with_the_fault_lent, rt::def(&SIG__with_the_fault_lent, vec![], self::_with_the_fault_lent));
    rt::gset(n::G__turns, rt::def(&SIG__turns, vec![], self::_turns));
    rt::gset(n::G_HOME_LOOKBACK, V::Int(8));
    rt::gset(n::G__user_lines, rt::def(&SIG__user_lines, vec![], self::_user_lines));
    rt::gset(n::G__pointable, rt::def(&SIG__pointable, vec![], self::_pointable));
    rt::gset(n::G__pointed_at, rt::def(&SIG__pointed_at, vec![], self::_pointed_at));
    rt::gset(n::G_ANY_PRONOUN, rt::freeze({ let mut t337 = rt::Set::default();
    for x338 in rt::iter(&rt::method(&rt::g_checked(crate::understanding::references::n::G_PRONOUNS, "PRONOUNS")?, "values", &[], &[])?)? {
    let v_aliases = x338;
    for x339 in rt::iter(&v_aliases)? {
    let v_word = x339;
    let y337 = v_word.clone();
    rt::set_put(&mut t337, y337)?;
    }
    }
t337 }));
    rt::gset(n::G__the_recorded_subject, rt::def(&SIG__the_recorded_subject, vec![], self::_the_recorded_subject));
    rt::gset(n::G__recent_topic, rt::def(&SIG__recent_topic, vec![], self::_recent_topic));
    rt::gset(n::G_SHIFTS, rt::k(K + 196).clone());
    rt::gset(n::G_SHIFT_ACTUALLY, rt::pattern(rt::k(K + 197), &V::Int(0))?);
    rt::gset(n::G__changes_subject, rt::def(&SIG__changes_subject, vec![], self::_changes_subject));
    rt::gset(n::G__names_a_bot_noun, rt::def(&SIG__names_a_bot_noun, vec![], self::_names_a_bot_noun));
    rt::gset(n::G_CHAT_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 198))?], &[])?);
    rt::gset(n::G_TALK_ASK, rt::pattern(rt::k(K + 199), &V::Int(2))?);
    rt::gset(n::G_PERSON_STOP, rt::pattern(rt::k(K + 200), &V::Int(2))?);
    rt::gset(n::G__a_stop_in_a_chat_about_something, rt::def(&SIG__a_stop_in_a_chat_about_something, vec![], self::_a_stop_in_a_chat_about_something));
    rt::gset(n::G__about_the_bot, rt::def(&SIG__about_the_bot, vec![V::Undef, V::Undef, rt::k(K + 31).clone()], self::_about_the_bot));
    rt::gset(n::G_PRESENCE_SUBJECT, rt::b(B::frozenset, &[rt::split(rt::k(K + 201 /* you u ya your yourself me */))?], &[])?);
    rt::gset(n::G_PRESENCE_WORD, rt::b(B::frozenset, &[rt::split(rt::k(K + 202))?], &[])?);
    rt::gset(n::G_PRESENCE_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 203))?], &[])?);
    rt::gset(n::G_PRESENCE_ASKER, rt::b(B::frozenset, &[rt::split(rt::k(K + 204 /* anyone anybody someone */))?], &[])?);
    rt::gset(n::G_PRESENCE_NOT, rt::b(B::frozenset, &[rt::split(rt::k(K + 205 /* greeting thanks farewell empty */))?], &[])?);
    rt::gset(n::G_PRESENCE_MAX, V::Int(5));
    rt::gset(n::G_PRESENCE_GREETING, rt::freeze({ let mut t340 = rt::Set::default();
    for x341 in rt::iter(&rt::g_checked(crate::understanding::kinds::n::G_GREETINGS, "GREETINGS")?)? {
    let v_word = x341;
    if !!rt::contains(&v_word, rt::k(K + 6 /*   */))? { continue; }
    let y340 = v_word.clone();
    rt::set_put(&mut t340, y340)?;
    }
t340 }));
    rt::gset(n::G_GREETING_PHRASE, rt::freeze({ let mut t342 = rt::Set::default();
    for x343 in rt::iter(&rt::g_checked(crate::understanding::kinds::n::G_GREETINGS, "GREETINGS")?)? {
    let v_word = x343;
    if !rt::contains(&v_word, rt::k(K + 6 /*   */))? { continue; }
    let y342 = v_word.clone();
    rt::set_put(&mut t342, y342)?;
    }
t342 }));
    rt::gset(n::G_OWN_QUESTION_TOPIC, rt::k(K + 206 /* nature-and-weather */).clone());
    rt::gset(n::G_NOTHING_NAMED_ASK_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 207))?], &[])?);
    rt::gset(n::G_NOTHING_NAMED_VIEW_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 208))?], &[])?);
    rt::gset(n::G_NOTHING_NAMED_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 209))?], &[])?);
    rt::gset(n::G_BOT_ASK_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 210 /* you u ya your yours yourself */))?], &[])?);
    rt::gset(n::G_BROKEN_OF_A_THING, rt::k(K + 211).clone());
    rt::gset(n::G_WORN_OUT_OF_A_PERSON, rt::k(K + 212).clone());
    rt::gset(n::G_SPEAKER_SUBJECTS, rt::b(B::frozenset, &[rt::k(K + 213).clone()], &[])?);
    rt::gset(n::G_BE_VERB, rt::b(B::frozenset, &[rt::split(rt::k(K + 214 /* am is are was were be been being */))?], &[])?);
    rt::gset(n::G_A_CONDITION_AFTER, rt::b(B::frozenset, &[rt::k(K + 215).clone()], &[])?);
    rt::gset(n::G_NOT_A_SUBJECT, rt::bit_or(&rt::g_checked(n::G_BE_VERB, "BE_VERB")?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 216))?], &[])?)?);
    rt::gset(n::G_OTHER_PRONOUNS, rt::b(B::frozenset, &[rt::split(rt::k(K + 217))?], &[])?);
    rt::gset(n::G_EDGE_PUNCTUATION, rt::k(K + 218 /* .,!?;:'\"() */).clone());
    rt::gset(n::G_A_CLAUSE_VERB, rt::b(B::frozenset, &[rt::split(rt::k(K + 219))?], &[])?);
    rt::gset(n::G__the_speaker_is_the_subject, rt::def(&SIG__the_speaker_is_the_subject, vec![], self::_the_speaker_is_the_subject));
    rt::gset(n::G__a_word_that_depends_on_the_owner, rt::def(&SIG__a_word_that_depends_on_the_owner, vec![V::Undef, V::Undef, V::None], self::_a_word_that_depends_on_the_owner));
    rt::gset(n::G__opens_the_conversation, rt::def(&SIG__opens_the_conversation, vec![], self::_opens_the_conversation));
    rt::gset(n::G_asks_with_nothing_named, rt::def(&SIG_asks_with_nothing_named, vec![], self::asks_with_nothing_named));
    rt::gset(n::G__presence, rt::def(&SIG__presence, vec![], self::_presence));
    rt::gset(n::G_MOMENT_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 220))?], &[])?);
    rt::gset(n::G_MOMENT_VERBS, rt::b(B::frozenset, &[rt::split(rt::k(K + 221 /* got have get spare */))?], &[])?);
    rt::gset(n::G_MOMENT_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 222))?], &[])?);
    rt::gset(n::G_ASK_PERMISSION, rt::k(K + 223).clone());
    rt::gset(n::G_PERMISSION_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 224))?], &[])?);
    rt::gset(n::G_ASK_FREE_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 225 /* free around available busy */))?], &[])?);
    rt::gset(n::G_ASK_FREE_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 226))?], &[])?);
    rt::gset(n::G_NOT_MANNER, rt::b(B::frozenset, &[rt::split(rt::k(K + 227))?], &[])?);
    rt::gset(n::G_TALK_VERBS, rt::b(B::frozenset, &[rt::split(rt::k(K + 228 /* talk talking speak speaking chat chatting discuss discussing */))?], &[])?);
    rt::gset(n::G_MORE_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 229 /* more much really very */))?], &[])?);
    rt::gset(n::G_MANNER_TALK, rt::b(B::frozenset, &[rt::split(rt::k(K + 230))?], &[])?);
    rt::gset(n::G_GOOD_TIME_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 231))?], &[])?);
    rt::gset(n::G_TALK_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 232))?], &[])?);
    rt::gset(n::G__a_manner, rt::def(&SIG__a_manner, vec![], self::_a_manner));
    rt::gset(n::G__not_manner, rt::def(&SIG__not_manner, vec![], self::_not_manner));
    rt::gset(n::G_LEANS_ON_THEM, rt::pattern(rt::k(K + 233), &V::Int(0))?);
    rt::gset(n::G_DOES_IT_ALL, rt::pattern(rt::k(K + 234), &V::Int(0))?);
    rt::gset(n::G_NO_TIME_OFF, rt::pattern(rt::k(K + 235), &V::Int(0))?);
    rt::gset(n::G_ALL_ON_THEM, rt::pattern(rt::k(K + 236), &V::Int(0))?);
    rt::gset(n::G_THE_ONE_WHO, rt::pattern(rt::k(K + 237), &V::Int(0))?);
    rt::gset(n::G_NO_ONE_HELPS, rt::pattern(rt::k(K + 238), &V::Int(0))?);
    rt::gset(n::G_EVERYTHING_AT_ONCE, rt::pattern(rt::k(K + 239), &V::Int(0))?);
    rt::gset(n::G_DOES_ALL_THEY_CAN, rt::pattern(rt::k(K + 240 /* \\beverything\\s+(?:i|we)\\s+(?:can|could)\\b */), &V::Int(0))?);
    rt::gset(n::G_THIRD_PERSON, rt::pattern(rt::k(K + 241), &V::Int(0))?);
    rt::gset(n::G_FIRST_PERSON_ANYWHERE, rt::pattern(rt::k(K + 242 /* \\b(?:i|me|my|mine|myself|we|us|our)\\b */), &V::Int(0))?);
    rt::gset(n::G_ASKS_WHY_IT_IS, rt::pattern(rt::k(K + 243), &V::Int(0))?);
    rt::gset(n::G_WORK_SCOPE, rt::pattern(rt::k(K + 244), &V::Int(0))?);
    rt::gset(n::G_HOME_SCOPE, rt::pattern(rt::k(K + 245), &V::Int(0))?);
    rt::gset(n::G_DOES_IT_RIGHT, rt::pattern(rt::k(K + 246), &V::Int(0))?);
    rt::gset(n::G_RUNS_THE_HOUSE, rt::pattern(rt::k(K + 247), &V::Int(0))?);
    rt::gset(n::G_RUNS_MYSELF_RAGGED, rt::pattern(rt::k(K + 248), &V::Int(0))?);
    rt::gset(n::G_HELPS_ME_NOT, rt::pattern(rt::k(K + 249), &V::Int(0))?);
    rt::gset(n::G_a_load_carried, rt::def(&SIG_a_load_carried, vec![], self::a_load_carried));
    rt::gset(n::G__asks_for_a_moment, rt::def(&SIG__asks_for_a_moment, vec![], self::_asks_for_a_moment));
    rt::gset(n::G__keywords, rt::def(&SIG__keywords, vec![], self::_keywords));
    rt::gset(n::G_PROPERTY_SUBJECTS, rt::b(B::frozenset, &[rt::split(rt::k(K + 250))?], &[])?);
    rt::gset(n::G_SUBJECT_TYPES, rt::k(K + 251).clone());
    rt::gset(n::G_PROPERTY_ASK, rt::pattern(rt::k(K + 252), &V::Int(0))?);
    rt::gset(n::G__asks_a_property_and_nothing_else, rt::def(&SIG__asks_a_property_and_nothing_else, vec![], self::_asks_a_property_and_nothing_else));
    rt::gset(n::G__the_chat_subject, rt::def(&SIG__the_chat_subject, vec![], self::_the_chat_subject));
    rt::gset(n::G__the_meaning_is_applied_to_what_was_said, rt::def(&SIG__the_meaning_is_applied_to_what_was_said, vec![], self::_the_meaning_is_applied_to_what_was_said));
    rt::gset(n::G__leans_on, rt::def(&SIG__leans_on, vec![V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, V::Bool(false), V::None], self::_leans_on));
    rt::gset(n::G_PERSON_HEADS, rt::b(B::frozenset, &[rt::split(rt::k(K + 253))?], &[])?);
    rt::gset(n::G_POSSESSIVE, rt::b(B::frozenset, &[rt::split(rt::k(K + 254 /* my his her their our your */))?], &[])?);
    rt::gset(n::G_AT_IT_STILL, rt::b(B::frozenset, &[rt::split(rt::k(K + 255 /* still again now */))?], &[])?);
    rt::gset(n::G__about_a_person_or_a_trouble, rt::def(&SIG__about_a_person_or_a_trouble, vec![], self::_about_a_person_or_a_trouble));
    rt::gset(n::G__about_something_of_its_own, rt::def(&SIG__about_something_of_its_own, vec![], self::_about_something_of_its_own));
    rt::gset(n::G_FOLLOW_OPENER, rt::k(K + 256).clone());
    rt::gset(n::G_NOT_A_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 257))?], &[])?);
    rt::gset(n::G_CORRECTION_OPENER, rt::b(B::frozenset, &[rt::split(rt::k(K + 258 /* no nah sorry actually oops wait nope */))?], &[])?);
    rt::gset(n::G_DETERMINER_TAIL, rt::b(B::frozenset, &[rt::split(rt::k(K + 259 /* the a an my your our their his her each every */))?], &[])?);
    rt::gset(n::G__the_new_thing, rt::def(&SIG__the_new_thing, vec![], self::_the_new_thing));
    rt::gset(n::G_SAME_KIND_WORDS, V::tuple(vec![V::tuple(vec![rt::k(K + 42 /* person */).clone(), rt::g_checked(crate::understanding::topics::n::G_RELATIONS, "RELATIONS")?]), V::tuple(vec![rt::k(K + 26 /* name */).clone(), rt::g_checked(crate::understanding::lexicon::n::G_COMMON_NAMES, "COMMON_NAMES")?]), V::tuple(vec![rt::k(K + 260 /* part */).clone(), rt::g_checked(crate::understanding::lexicon::n::G_BODY_PARTS, "BODY_PARTS")?]), V::tuple(vec![rt::k(K + 261 /* time */).clone(), rt::g_checked(crate::understanding::normalize::n::G_COUNT_UNITS, "COUNT_UNITS")?])]));
    rt::gset(n::G__the_same_kind, rt::def(&SIG__the_same_kind, vec![], self::_the_same_kind));
    rt::gset(n::G__where_the_swap_goes, rt::def(&SIG__where_the_swap_goes, vec![], self::_where_the_swap_goes));
    rt::gset(n::G__the_swap_is_said, rt::def(&SIG__the_swap_is_said, vec![], self::_the_swap_is_said));
    rt::gset(n::G__the_line_before, rt::def(&SIG__the_line_before, vec![], self::_the_line_before));
    rt::gset(n::G__asked_again, rt::def(&SIG__asked_again, vec![V::Undef, V::None], self::_asked_again));
    rt::gset(n::G_SUBJECT_TYPES, rt::k(K + 251).clone());
    rt::gset(n::G__the_spans_of, rt::def(&SIG__the_spans_of, vec![], self::_the_spans_of));
    rt::gset(n::G__the_thing_the_ask_names, rt::def(&SIG__the_thing_the_ask_names, vec![], self::_the_thing_the_ask_names));
    rt::gset(n::G_understand, rt::def(&SIG_understand, vec![V::Undef, V::None], self::understand));
    rt::gset(n::G_line_as_read, rt::def(&SIG_line_as_read, vec![], self::line_as_read));
    rt::gset(n::G_REACHING_KEYS, rt::k(K + 262).clone());
    rt::gset(n::G__SEARCH_FRAME, rt::pattern(rt::k(K + 263), &V::Int(2))?);
    rt::gset(n::G__A_CLAUSE_WITH_NO_SUBJECT, rt::pattern(rt::k(K + 264 /* ^(?:whether|if|that)\\b */), &V::Int(2))?);
    rt::gset(n::G__A_THING_THAT_CHANGES, rt::pattern(rt::k(K + 265), &V::Int(2))?);
    rt::gset(n::G__NOT_ABOUT_THE_THING, rt::pattern(rt::k(K + 266), &V::Int(2))?);
    rt::gset(n::G__the_ask_inside_an_errand, rt::def(&SIG__the_ask_inside_an_errand, vec![], self::_the_ask_inside_an_errand));
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G__reaches, rt::def(&SIG__reaches, vec![], self::_reaches));
    rt::gset(n::G__an_introduction_that_says_how_they_are, rt::def(&SIG__an_introduction_that_says_how_they_are, vec![], self::_an_introduction_that_says_how_they_are));
    rt::gset(n::G_INTRODUCING_A_STATE, rt::pattern(rt::k(K + 267), &V::Int(2))?);
    rt::gset(n::G__said_of_themselves, rt::def(&SIG__said_of_themselves, vec![], self::_said_of_themselves));
    rt::gset(n::G__confused_text, rt::def(&SIG__confused_text, vec![], self::_confused_text));
    rt::gset(n::G_CONSTRAINT_FACT, rt::pattern(rt::k(K + 268), &V::Int(0))?);
    rt::gset(n::G__a_constraint_on_the_thing, rt::def(&SIG__a_constraint_on_the_thing, vec![], self::_a_constraint_on_the_thing));
    rt::gset(n::G__read_line, rt::def(&SIG__read_line, vec![V::Undef, V::None], self::_read_line));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    init_1()?;
    Ok(())
}
