//! Generated from `bot/memory/__init__.py` by tools/py2rs.py.
//!
//! The memory store: what the user and the bot have said. The conversation lane owns it.
//!
//! Shared keys of the conversation's memory dict (list new ones in README.md):
//! - memory["turns"]: every earlier turn as {"user", "bot", "module"}; the runtime writes it.
//! - memory["understood"]: this turn's reading of the user's line (bot/understanding).
//! - memory["user"]: facts about the user, e.g. {"name": "Sam", "city": "Leeds", "allergies":
//!   ["nuts"], "pets": [{"animal": "dog", "name": "Biscuit"}], "budget": "6,000 pounds",
//!   "diet": "vegetarian" or "no dairy", "condition": ["coeliac"], "age": 34,
//!   "birthday": "3rd of may", "weight": "90 kilos", "plans": ["..."]}.
//!   Write it through remember().
//! - memory["asked"]: the fact the last recall question was about, {"slot", "turn"}, so an
//!   elided ask ("what did I say it was again?", "and what did I call him?") is answered about
//!   the same fact.
//! - memory["facts_log"]: every fact the user stated, in order: {"key", "value", "turn", "text"}.
//! - memory["others"]: facts about other people the user mentioned, [{"who": "son", "allergies":
//!   ["nuts"]}], with who "" for "he's" when no noun is named. A fact belongs to the person it is
//!   about, so "my son is allergic to nuts" goes here and never into memory["user"].
//! - memory["topic"]: what the conversation is about now, {"turn", "text", "words"}; see
//!   bot/memory/topics.py.
//! - memory["night_out"]: the place they said they went ("we went to the pub last night"),
//!   {"place", "turn"}, so the next line can be answered about it ("it was lovely"). It only
//!   counts for the turn right after the one that asked.
//! - memory["topics"]: every topic so far, oldest first.
//! - memory["return_to"], memory["returned"]: set when the user goes back to an earlier topic ("ok
//!   back to the boiler", "anyway, the laptop"); returned is {"text", "asked", "asks", "turn"} for
//!   the turn it happened, so an answer module can greet the return or answer on that topic.
//!
//! Helpers every lane can use:
//! - user(memory) -> the user's facts (a dict), created on first use
//! - others(memory) -> facts about other people they mentioned (a list, created on first use)
//! - remember(memory, key, value, text="") -> keep a fact and log when it was said
//! - current(memory), expand(text, memory), is_follow_up(text, memory), keywords(text)
//! - resumed(memory) -> the earlier topic the user went back to on this turn, or None
//! - return_target(text) -> the thing a return line names ("the boiler"), or ""
//! - subject(memory) -> the noun phrase the conversation is about now ("birthday cake"), for
//!   modules that answer a follow-up; gist(text) -> that phrase for one line
//! - followup_reading(understood, memory): the reading with the current topic's subject put back in,
//!   for a follow-up ('and if I stuff it?') or a correction ('sorry, I meant Florence')
//! - the_thing_a_detail_belongs_to(understood, memory): an ask that names only a detail of the animal
//!   the store holds, read with that animal's kind beside it ('how do I stop the chewing' after a
//!   puppy is the puppy's chewing, not a pen at a desk); None when it lands on no entry
//! - a_detail_of_the_thing_we_hold(understood, memory): the same reading without the entry, True when
//!   the line names a detail of the animal and leaves the animal itself out
//! - key_subject(text, memory), same_as_before(understood, memory), already_said(memory, text)
//! - forms(word), content(text): a word with its verb endings on or off, and the words a line is
//!   about, so "saving" finds "save" and a grammar word with an ending is still grammar
//! - when_answer(text, memory): the date of the thing a "when ..." line asks about, from the line
//!   that stated it (bot/memory/when.py); None when no earlier line dates it
//! - remember_answer(memory, reply, keys), entry_answer(memory, topic_text): the whole answer an
//!   entry gave, kept so a later follow-up can still reach a sentence a trimmed answer left out
//! - recent(memory, n), last_user(memory), last_bot(memory),
//!   answer_in_hand(memory): the bot turn that answered the subject the chat is on, read back over
//!   an acknowledgement or two ("ok thanks" does not end what was being talked about, so the
//!   follow-up after it is still about the answer before the thanks)
//! - choice.reply_for(text, memory): when they hand the choice back ("you pick", "your call"),
//!   one of the options the bot offered a turn ago, read out of its own last reply
//!   (bot/memory/choice.py)
//! - reject.reply_for(text, memory): the other side of that - they turn the offer down ("nah not
//!   that one", "ive seen it"), and get another of the options the bot itself named
//!   (bot/memory/reject.py)

use pyrt::rt::{self, B, R, V};

pub mod a_year_of_birth;
pub mod aboutthem;
pub mod ack;
pub mod again;
pub mod already;
pub mod amounts;
pub mod another;
pub mod asked_about;
pub mod asleep;
pub mod back_again;
pub mod baking;
pub mod callback;
pub mod carried_on;
pub mod carry;
pub mod cause;
pub mod change;
pub mod choice;
pub mod company;
pub mod condition;
pub mod corrected;
pub mod counts;
pub mod deadline;
pub mod decided;
pub mod detail;
pub mod doing_it;
pub mod doubt;
pub mod dream;
pub mod earlier;
pub mod enough;
pub mod facts;
pub mod favourite;
pub mod filler;
pub mod goals;
pub mod groupages;
pub mod guest;
pub mod healing;
pub mod history;
pub mod holds;
pub mod hope;
pub mod hours;
pub mod household;
pub mod kidcount;
pub mod kinds;
pub mod limit;
pub mod limits;
pub mod lineback;
pub mod matters;
pub mod meant;
pub mod measure;
pub mod more;
pub mod named;
pub mod narrow;
pub mod newborn;
pub mod not_a_trip;
pub mod not_this;
pub mod obstacle;
pub mod onset;
pub mod opening;
pub mod outfit;
pub mod outgoings;
pub mod paragraph;
pub mod passing_the_time;
pub mod pending;
pub mod people;
pub mod pile;
pub mod places;
pub mod plan;
pub mod plans;
pub mod portions;
pub mod prefer;
pub mod price;
pub mod purse;
pub mod quotes;
pub mod rates;
pub mod recall;
pub mod reject;
pub mod relations;
pub mod remedy;
pub mod reminded;
pub mod rename;
pub mod repair;
pub mod repeat;
pub mod resize;
pub mod returned;
pub mod returns;
pub mod saving;
pub mod setback;
pub mod size;
pub mod spent;
pub mod spoken;
pub mod stands;
pub mod store_lines;
pub mod store_replies;
pub mod stuck;
pub mod surname;
pub mod swap;
pub mod taking;
pub mod taste;
pub mod the_verdict;
pub mod the_years;
pub mod their_feeling;
pub mod thread;
pub mod times;
pub mod told;
pub mod too_late;
pub mod topics;
pub mod tried;
pub mod trips;
pub mod warmth;
pub mod whathurts;
pub mod when;
pub mod whereabout;
pub mod whose_body;
pub mod will_it_work;
pub mod workplace;
pub mod years_in;

pub const ID: u16 = 286;
const K: u32 = 54743;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 23224;
    pub const G_VERB_FORMS: u32 = 23225;
    pub const G_VERBISH: u32 = 23226;
    pub const G_TIME_WORDS: u32 = 23227;
    pub const G_possessive_me: u32 = 23228;
    pub const G_facts: u32 = 23229;
    pub const G_resize: u32 = 23230;
    pub const G_topics: u32 = 23231;
    pub const G_without_filler: u32 = 23232;
    pub const G_COUNTRIES: u32 = 23233;
    pub const G_DETERMINERS: u32 = 23234;
    pub const G_NOT_PLACES: u32 = 23235;
    pub const G_MONTHS: u32 = 23236;
    pub const G_PREPOSITIONS: u32 = 23237;
    pub const G_PERSON_TROUBLE: u32 = 23238;
    pub const G_trouble: u32 = 23239;
    pub const G_KIND_ASK: u32 = 23240;
    pub const G_WHO_SAID: u32 = 23241;
    pub const G_a_detail_of_the_thing_we_hold: u32 = 23242;
    pub const G_about: u32 = 23243;
    pub const G_action: u32 = 23244;
    pub const G_already_said: u32 = 23245;
    pub const G_answer_in_hand: u32 = 23246;
    pub const G_asks_only: u32 = 23247;
    pub const G_bare_question: u32 = 23248;
    pub const G_content: u32 = 23249;
    pub const G_context: u32 = 23250;
    pub const G_current: u32 = 23251;
    pub const G_entry_answer: u32 = 23252;
    pub const G_expand: u32 = 23253;
    pub const G_forms: u32 = 23254;
    pub const G_followup_reading: u32 = 23255;
    pub const G_gist: u32 = 23256;
    pub const G_has_time: u32 = 23257;
    pub const G_introduction_question: u32 = 23258;
    pub const G_is_follow_up: u32 = 23259;
    pub const G_key_subject: u32 = 23260;
    pub const G_keywords: u32 = 23261;
    pub const G_left_for_a_blank: u32 = 23262;
    pub const G_meal_follow_up: u32 = 23263;
    pub const G_note: u32 = 23264;
    pub const G_person: u32 = 23265;
    pub const G_person_named: u32 = 23266;
    pub const G_remember_answer: u32 = 23267;
    pub const G_resumed: u32 = 23268;
    pub const G_return_target: u32 = 23269;
    pub const G_said_again: u32 = 23270;
    pub const G_answer_about: u32 = 23271;
    pub const G_answers_about_another_creature: u32 = 23272;
    pub const G_same_as_before: u32 = 23273;
    pub const G_sized_reply: u32 = 23274;
    pub const G_stem: u32 = 23275;
    pub const G_subject: u32 = 23276;
    pub const G_the_animal_the_subject_is: u32 = 23277;
    pub const G_the_ask_about_the_thing_it_points_at: u32 = 23278;
    pub const G_the_thing_a_detail_belongs_to: u32 = 23279;
    pub const G_the_step_back_takes_its_words_back: u32 = 23280;
    pub const G_the_thing_it_is: u32 = 23281;
    pub const G_topic_text: u32 = 23282;
    pub const G_written_out: u32 = 23283;
    pub const G_LIST_FACTS: u32 = 23284;
    pub const G_PETS_KEPT: u32 = 23285;
    pub const G_user: u32 = 23286;
    pub const G_log: u32 = 23287;
    pub const G_others: u32 = 23288;
    pub const G_ANOTHER_ONE: u32 = 23289;
    pub const G__said_another: u32 = 23290;
    pub const G__another_of_them: u32 = 23291;
    pub const G_remember_other: u32 = 23292;
    pub const G__fold_into: u32 = 23293;
    pub const G_COUNT_HEAD: u32 = 23294;
    pub const G_QUESTION_OPEN: u32 = 23295;
    pub const G_reads_as_a_plan: u32 = 23296;
    pub const G_WHEN_WORDS: u32 = 23297;
    pub const G__the_thing_the_plan_is: u32 = 23298;
    pub const G_remember: u32 = 23299;
    pub const G_forget: u32 = 23300;
    pub const G_there_is_a_chat: u32 = 23301;
    pub const G_recent: u32 = 23302;
    pub const G_last_user: u32 = 23303;
    pub const G_last_bot: u32 = 23304;
    pub const G_last_module: u32 = 23305;
    pub const G_name: u32 = 23306;
    pub const G_PLAN_OPENS: u32 = 23307;
    pub const G_JOINED_SUBJECT: u32 = 23308;
    pub const G_PLAN_VERBS: u32 = 23309;
    pub const G_APPOINTMENT_PLAN: u32 = 23310;
    pub const G_APPOINTMENT_DOING: u32 = 23311;
    pub const G_APPOINTMENT_A_DETERMINER: u32 = 23312;
    pub const G_APPOINTMENT_A_PERSON_VERB: u32 = 23313;
    pub const G_APPOINTMENT_A_QUANTITY: u32 = 23314;
    pub const G_APPOINTMENT_A_PLURAL: u32 = 23315;
    pub const G_APPOINTMENT_NOT_A_PLURAL: u32 = 23316;
    pub const G__takes_a_thing: u32 = 23317;
    pub const G__a_doing: u32 = 23318;
    pub const G__WEEKDAY_NAMES: u32 = 23319;
    pub const G__DATE_LEADS: u32 = 23320;
    pub const G__A_DAY_NUMBER: u32 = 23321;
    pub const G_named_days: u32 = 23322;
    pub const G__a_name_at_the_front: u32 = 23323;
    pub const G_WHOSE_IT_IS: u32 = 23324;
    pub const G_A_THING_DOES_BARE: u32 = 23325;
    pub const G_A_THING_DOES_S: u32 = 23326;
    pub const G__a_plural: u32 = 23327;
    pub const G__has_its_own_verb: u32 = 23328;
    pub const G_appointment_sentence: u32 = 23329;
    pub const G_JOURNEY_LINE: u32 = 23330;
    pub const G__a_journey_line: u32 = 23331;
    pub const G_plan_sentence: u32 = 23332;
    pub const G__the_plan_said_back: u32 = 23333;
    pub const G__mid: u32 = 23334;
    pub const G_SAYS_TO_A_PERSON: u32 = 23335;
    pub const G_DONE_TO_A_PERSON: u32 = 23336;
    pub const G_SUBJECT_HEADS: u32 = 23337;
    pub const G_FIRST_PERSON_HEADS: u32 = 23338;
    pub const G__BOT_ME: u32 = 23339;
    pub const G__BOT_MY: u32 = 23340;
    pub const G__to_the_bot: u32 = 23341;
    pub const G__from_the_bot: u32 = 23342;
    pub const G__places: u32 = 23343;
    pub const G__not_places: u32 = 23344;
    pub const G_APOSTROPHE: u32 = 23345;
    pub const G_APOSTROPHE_WORD: u32 = 23346;
    pub const G_QUOTED: u32 = 23347;
    pub const G__outside_quotes: u32 = 23348;
    pub const G_without_the_apostrophe: u32 = 23349;
    pub const G_NOT_OWNED: u32 = 23350;
    pub const G_WITH_SOMEBODY: u32 = 23351;
    pub const G_WHEN_OR_WHERE: u32 = 23352;
    pub const G__the_relation_possessive: u32 = 23353;
    pub const G__the_possessive_a_relation_means: u32 = 23354;
    pub const G__with_somebody: u32 = 23355;
    pub const G_you: u32 = 23356;
    pub const G__flip_to_the_second_person: u32 = 23357;
    pub const G_ASK_WORDS: u32 = 23358;
    pub const G_ASK_TAIL: u32 = 23359;
    pub const G_WERE_DOING: u32 = 23360;
    pub const G__statement: u32 = 23361;
    pub const G_plan_line: u32 = 23362;
    pub const G_said: u32 = 23363;
    pub const G___all__: u32 = 23364;
}


/// The user's facts (a dict), created on first use.
pub fn user(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_facts_ = V::Undef;
    v_facts_ = rt::get(&v_memory, rt::k(K + 0 /* user */))?;
    if !rt::isa(&v_facts_, &[B::dict]) {
        let q1 = V::dict(rt::Dict::default());
        v_facts_ = q1.clone();
        let w3 = q1.clone();
        rt::set_index(&v_memory, rt::k(K + 0 /* user */), w3)?;
    }
    return Ok(v_facts_.clone());
}
static SIG_user: rt::Sig = rt::Sig { name: "user", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Every fact the user stated, in the order they said it.
pub fn log(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_entries = V::Undef;
    v_entries = rt::get(&v_memory, rt::k(K + 1 /* facts_log */))?;
    if !rt::isa(&v_entries, &[B::list]) {
        let q4 = V::list(vec![]);
        v_entries = q4.clone();
        let w5 = q4.clone();
        rt::set_index(&v_memory, rt::k(K + 1 /* facts_log */), w5)?;
    }
    return Ok(v_entries.clone());
}
static SIG_log: rt::Sig = rt::Sig { name: "log", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Facts about other people the user mentioned: [{"who": "son", "allergies": ["nuts"]}].
///
/// A fact belongs to the person it is about: "my son is allergic to nuts" is the son's, and
/// only what the user says about themselves can be recalled as their own (bot/memory/facts.py
/// decides with facts.subject()).
pub fn others(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_seen = V::Undef;
    v_seen = rt::get(&v_memory, rt::k(K + 2 /* others */))?;
    if !rt::isa(&v_seen, &[B::list]) {
        let q6 = V::list(vec![]);
        v_seen = q6.clone();
        let w7 = q6.clone();
        rt::set_index(&v_memory, rt::k(K + 2 /* others */), w7)?;
    }
    return Ok(v_seen.clone());
}
static SIG_others: rt::Sig = rt::Sig { name: "others", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Whether the line put one of those words in front of this person's word.
///
/// The window is two words, so "my other little girl" and "the second of my sons" are read and a
/// word from earlier in the sentence is not: "he turns 8 the second week of june" is one boy.
pub fn _said_another(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_who = a[1].clone();
    let mut v_word = V::Undef;
    let mut v_words = V::Undef;
    let mut v_index = V::Undef;
    let mut v_one = V::Undef;
    v_word = rt::lower(&rt::strip(&rt::str(&{ let o8 = v_who.clone(); if rt::truthy(&o8) { o8 } else { rt::k(K + 3 /*  */).clone() } }))?)?;
    v_words = rt::b(B::re_findall, &[rt::k(K + 4 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o9 = v_text.clone(); if rt::truthy(&o9) { o9 } else { rt::k(K + 3 /*  */).clone() } }))?], &[])?;
    if (!rt::truthy(&v_word) || !rt::truthy(&v_words)) {
        return Ok(V::Bool(false));
    }
    'l11: for x10 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w12 = x10;
        let u12 = rt::unpack(&w12, 2)?;
        v_index = u12[0].clone();
        v_one = u12[1].clone();
        if (!rt::eq(&v_one, &v_word) && !rt::eq(&rt::method(&v_one, "rstrip", &[rt::k(K + 5 /* s */).clone()], &[])?, &rt::method(&v_word, "rstrip", &[rt::k(K + 5 /* s */).clone()], &[])?)) {
            continue 'l11;
        }
        if { let mut r13 = false;
        'g13: for x14 in rt::iter(&rt::slice(&v_words, &rt::b(B::max, &[V::Int(0), rt::sub(&v_index, &V::Int(2))?], &[])?, &v_index, &V::None)?)? {
        let v_earlier = x14;
        if rt::contains(&rt::g(n::G_ANOTHER_ONE), &v_earlier)? { r13 = true; break 'g13; }
        }
r13 } {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__said_another: rt::Sig = rt::Sig { name: "_said_another", params: &["text", "who"], positional: 2, vararg: false, kwarg: false };

/// Whether this fact is about a second person of the same kind, not the one already held.
///
/// Two people with the same word for them are told apart by a name when the chat gives one, and
/// by nothing else there is: the age is all a person gives ("my daughter is 4" / "my other
/// daughter is 2"), so a different age is what a second one looks like. Two ages for one word
/// with no telling-apart word is the ordinary correction - "my son is 7" / "my son is 8" is one
/// son of 8 - which is why the word in front of the person is what the reading turns on.
pub fn _another_of_them(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_entry = a[0].clone();
    let mut v_known = a[1].clone();
    let mut v_text = a[2].clone();
    let mut v_age = V::Undef;
    let mut v_held = V::Undef;
    if (rt::truthy(&rt::get(&v_entry, rt::k(K + 6 /* name */))?) || rt::truthy(&rt::get(&v_known, rt::k(K + 6 /* name */))?)) {
        return Ok(V::Bool(false));
    }
    let p15_0 = rt::get(&v_entry, rt::k(K + 7 /* age */))?;
    let p15_1 = rt::get(&v_known, rt::k(K + 7 /* age */))?;
    v_age = p15_0;
    v_held = p15_1;
    if (!rt::isa(&v_age, &[B::int]) || !rt::isa(&v_held, &[B::int]) || rt::eq(&v_age, &v_held)) {
        return Ok(V::Bool(false));
    }
    return Ok(self::_said_another(&[v_text.clone(), { let o16 = rt::get(&v_known, rt::k(K + 8 /* who */))?; if rt::truthy(&o16) { o16 } else { rt::get(&v_entry, rt::k(K + 8 /* who */))? } }])?);
}
static SIG__another_of_them: rt::Sig = rt::Sig { name: "_another_of_them", params: &["entry", "known", "text"], positional: 3, vararg: false, kwarg: false };

/// Keep a fact about someone else the user mentioned, merged into that person.
pub fn remember_other(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_entry = a[1].clone();
    let mut v_text = a[2].clone();
    let mut v_who = V::Undef;
    let mut v_named = V::Undef;
    let mut v_same = V::Undef;
    let mut v_known = V::Undef;
    let mut v_kept = V::Undef;
    if (!rt::isa(&v_entry, &[B::dict]) || !rt::truthy(&rt::b(B::any, &[rt::method(&v_entry, "values", &[], &[])?], &[])?)) {
        return Ok(V::None);
    }
    v_who = { let o17 = rt::get(&v_entry, rt::k(K + 8 /* who */))?; if rt::truthy(&o17) { o17 } else { rt::k(K + 3 /*  */).clone() } };
    v_named = rt::lower(&rt::strip(&rt::str(&{ let o18 = rt::get(&v_entry, rt::k(K + 6 /* name */))?; if rt::truthy(&o18) { o18 } else { rt::k(K + 3 /*  */).clone() } }))?)?;
    if (!rt::truthy(&v_who) && rt::truthy(&v_named)) {
        v_same = V::list({ let mut l19: Vec<V> = Vec::new();
        for x20 in rt::iter(&self::others(&[v_memory.clone()])?)? {
        let v_one = x20;
        if !rt::eq(&rt::lower(&rt::strip(&rt::str(&{ let o21 = rt::get(&v_one, rt::k(K + 6 /* name */))?; if rt::truthy(&o21) { o21 } else { rt::k(K + 3 /*  */).clone() } }))?)?, &v_named) { continue; }
        l19.push(v_one.clone());
        }
l19 });
        if !rt::eq(&V::int(rt::len(&v_same)?), &V::Int(1)) {
            return Ok(V::None);
        }
        return Ok(self::_fold_into(&[v_memory.clone(), rt::index(&v_same, &V::Int(0))?, v_entry.clone(), v_text.clone()])?);
    }
    'l23: for x22 in rt::iter(&self::others(&[v_memory.clone()])?)? {
        v_known = x22;
        if !rt::eq(&rt::get(&v_known, rt::k(K + 8 /* who */))?, &v_who) {
            continue 'l23;
        }
        if (rt::truthy(&rt::get(&v_entry, rt::k(K + 6 /* name */))?) && rt::truthy(&rt::get(&v_known, rt::k(K + 6 /* name */))?) && !rt::eq(&rt::lower(&rt::str(&rt::index(&v_entry, rt::k(K + 6 /* name */))?))?, &rt::lower(&rt::str(&rt::index(&v_known, rt::k(K + 6 /* name */))?))?)) {
            continue 'l23;
        }
        if rt::truthy(&self::_another_of_them(&[v_entry.clone(), v_known.clone(), v_text.clone()])?) {
            continue 'l23;
        }
        return Ok(self::_fold_into(&[v_memory.clone(), v_known.clone(), v_entry.clone(), v_text.clone()])?);
    }
    v_kept = { let mut d24 = rt::Dict::default();
    for x25 in rt::iter(&rt::method(&v_entry, "items", &[], &[])?)? {
    let u26 = rt::unpack(&x25, 2)?;
    let v_key = u26[0].clone();
    let v_value = u26[1].clone();
    let (a24, b24) = (v_key.clone(), if rt::isa(&v_value, &[B::list, B::tuple]) { rt::b(B::list, &[v_value.clone()], &[])? } else { v_value.clone() });
    rt::dict_put(&mut d24, a24, b24)?;
    }
V::dict(d24) };
    let _ = rt::method(&self::others(&[v_memory.clone()])?, "append", &[v_kept.clone()], &[])?;
    let _ = rt::method(&self::log(&[v_memory.clone()])?, "append", &[{ let mut d27 = rt::Dict::default();
rt::dict_put(&mut d27, rt::k(K + 9 /* key */).clone(), rt::k(K + 10 /* other */).clone())?;
rt::dict_put(&mut d27, rt::k(K + 11 /* value */).clone(), v_kept.clone())?;
rt::dict_put(&mut d27, rt::k(K + 12 /* turn */).clone(), V::int(rt::len(&{ let o28 = rt::get(&v_memory, rt::k(K + 13 /* turns */))?; if rt::truthy(&o28) { o28 } else { V::list(vec![]) } })?))?;
rt::dict_put(&mut d27, rt::k(K + 14 /* text */).clone(), v_text.clone())?;
V::dict(d27) }], &[])?;
    Ok(V::None)
}
static SIG_remember_other: rt::Sig = rt::Sig { name: "remember_other", params: &["memory", "entry", "text"], positional: 3, vararg: false, kwarg: false };

/// Put one fact the line stated about a person onto the person the store already holds.
pub fn _fold_into(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_known = a[1].clone();
    let mut v_entry = a[2].clone();
    let mut v_text = a[3].clone();
    let mut v_key = V::Undef;
    let mut v_value = V::Undef;
    let mut v_ahead = V::Undef;
    let mut v_knew = V::Undef;
    let mut v_have = V::Undef;
    'l30: for x29 in rt::iter(&rt::method(&v_entry, "items", &[], &[])?)? {
        let w31 = x29;
        let u31 = rt::unpack(&w31, 2)?;
        v_key = u31[0].clone();
        v_value = u31[1].clone();
        if rt::contains(rt::k(K + 15), &v_key)? {
            continue 'l30;
        }
        if rt::eq_str(&v_key, "ages") {
            let w32 = rt::b(B::list, &[v_value.clone()], &[])?;
            rt::set_index(&v_known, rt::k(K + 16 /* ages */), w32)?;
            let _ = rt::method(&v_known, "pop", &[rt::k(K + 7 /* age */).clone(), V::None], &[])?;
            let _ = rt::method(&v_known, "pop", &[rt::k(K + 17 /* to_come */).clone(), V::None], &[])?;
            let _ = rt::method(&v_known, "pop", &[rt::k(K + 13 /* turns */).clone(), V::None], &[])?;
            continue 'l30;
        }
        if (rt::eq_str(&v_key, "age") && rt::truthy(&rt::get(&v_known, rt::k(K + 16 /* ages */))?)) {
            let _ = rt::method(&v_known, "pop", &[rt::k(K + 16 /* ages */).clone(), V::None], &[])?;
            let w33 = v_value.clone();
            rt::set_index(&v_known, rt::k(K + 7 /* age */), w33)?;
            let _ = rt::method(&v_known, "pop", &[rt::k(K + 18 /* months */).clone(), V::None], &[])?;
            let _ = rt::method(&v_known, "pop", &[rt::k(K + 17 /* to_come */).clone(), V::None], &[])?;
            let _ = rt::method(&v_known, "pop", &[rt::k(K + 13 /* turns */).clone(), V::None], &[])?;
            continue 'l30;
        }
        if (rt::eq_str(&v_key, "age") && rt::isa(&v_value, &[B::int]) && rt::isa(&rt::get(&v_known, rt::k(K + 7 /* age */))?, &[B::int])) {
            v_ahead = { let o34 = rt::get(&v_entry, rt::k(K + 13 /* turns */))?; if rt::truthy(&o34) { o34 } else { rt::k(K + 3 /*  */).clone() } };
            v_knew = { let o35 = rt::get(&v_known, rt::k(K + 13 /* turns */))?; if rt::truthy(&o35) { o35 } else { rt::k(K + 3 /*  */).clone() } };
            if (rt::truthy(&v_ahead) && !rt::truthy(&v_knew)) {
                let p36_0 = v_value.clone();
                let p36_1 = v_ahead.clone();
                let w37 = p36_0;
                rt::set_index(&v_known, rt::k(K + 17 /* to_come */), w37)?;
                let w38 = p36_1;
                rt::set_index(&v_known, rt::k(K + 13 /* turns */), w38)?;
                continue 'l30;
            }
            if (rt::truthy(&v_knew) && !rt::truthy(&v_ahead)) {
                if (!rt::isa(&rt::get(&v_known, rt::k(K + 17 /* to_come */))?, &[B::int]) && !rt::eq(&rt::get(&v_known, rt::k(K + 7 /* age */))?, &v_value)) {
                    let w39 = rt::index(&v_known, rt::k(K + 7 /* age */))?;
                    rt::set_index(&v_known, rt::k(K + 17 /* to_come */), w39)?;
                }
                let w40 = v_value.clone();
                rt::set_index(&v_known, rt::k(K + 7 /* age */), w40)?;
                if (rt::isa(&rt::get(&v_known, rt::k(K + 17 /* to_come */))?, &[B::int]) && rt::le(&rt::index(&v_known, rt::k(K + 17 /* to_come */))?, &v_value)?) {
                    let _ = rt::method(&v_known, "pop", &[rt::k(K + 17 /* to_come */).clone(), V::None], &[])?;
                    let _ = rt::method(&v_known, "pop", &[rt::k(K + 13 /* turns */).clone(), V::None], &[])?;
                }
                continue 'l30;
            }
            if (rt::truthy(&v_ahead) && rt::truthy(&v_knew) && !rt::eq(&v_value, &rt::index(&v_known, rt::k(K + 7 /* age */))?)) {
                let p41_0 = v_value.clone();
                let p41_1 = v_ahead.clone();
                let w42 = p41_0;
                rt::set_index(&v_known, rt::k(K + 17 /* to_come */), w42)?;
                let w43 = p41_1;
                rt::set_index(&v_known, rt::k(K + 13 /* turns */), w43)?;
                continue 'l30;
            }
        }
        if !rt::isa(&v_value, &[B::list, B::tuple]) {
            let w44 = v_value.clone();
            rt::set_index(&v_known, &v_key, w44)?;
            continue 'l30;
        }
        v_have = rt::method(&v_known, "setdefault", &[v_key.clone(), V::list(vec![])], &[])?;
        if rt::isa(&v_have, &[B::list]) {
            let _ = rt::method(&v_have, "extend", &[rt::generator({ let mut l45: Vec<V> = Vec::new();
            for x46 in rt::iter(&v_value)? {
            let v_item = x46;
            if !!rt::contains(&v_have, &v_item)? { continue; }
            l45.push(v_item.clone());
            }
l45 })], &[])?;
        }
    }
    return Ok(v_known.clone());
}
static SIG__fold_into: rt::Sig = rt::Sig { name: "_fold_into", params: &["memory", "known", "entry", "text"], positional: 4, vararg: false, kwarg: false };

/// Whether a plan kept from a line reads well back in the summary of the chat.
///
/// "We are going to spain in july" is a plan. "i've got two kids" comes out of the same slot as
/// "Two kids", which is a count of what they have and not something they are going to do, and
/// "what do i need to know" leaves the verb of the ask ("Know") behind, which is not a plan
/// either - and neither is the rest of that ask, so a line that asks a question keeps nothing.
pub fn reads_as_a_plan(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_said = V::Undef;
    v_value = rt::method(rt::k(K + 19 /*   */), "join", &[rt::split(&rt::str(&v_value))?], &[])?;
    if rt::lt(&V::int(rt::len(&rt::split(&v_value)?)?), &V::Int(2))? {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_COUNT_HEAD), "match", &[v_value.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_said = rt::method(rt::k(K + 19 /*   */), "join", &[rt::split(&rt::str(&{ let o47 = v_text.clone(); if rt::truthy(&o47) { o47 } else { rt::k(K + 3 /*  */).clone() } }))?], &[])?;
    if (rt::truthy(&v_said) && (rt::truthy(&rt::method(&v_said, "endswith", &[rt::k(K + 20 /* ? */).clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_QUESTION_OPEN), "match", &[v_said.clone()], &[])?))) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG_reads_as_a_plan: rt::Sig = rt::Sig { name: "reads_as_a_plan", params: &["value", "text"], positional: 2, vararg: false, kwarg: false };

/// The plan without the words that say when it happens: "my brother is coming" for both
/// "my brother is coming in june" and "my brother is coming in july".
pub fn _the_thing_the_plan_is(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_plan = a[0].clone();
    let mut v_words = V::Undef;
    v_words = V::list({ let mut l48: Vec<V> = Vec::new();
    for x49 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 4 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o50 = v_plan.clone(); if rt::truthy(&o50) { o50 } else { rt::k(K + 3 /*  */).clone() } }))?], &[])?)? {
    let v_word = x49;
    if !!rt::contains(&rt::g(n::G_WHEN_WORDS), &v_word)? { continue; }
    l48.push(v_word.clone());
    }
l48 });
    return Ok(if rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))? { rt::method(rt::k(K + 19 /*   */), "join", &[v_words.clone()], &[])? } else { rt::k(K + 3 /*  */).clone() });
}
static SIG__the_thing_the_plan_is: rt::Sig = rt::Sig { name: "_the_thing_the_plan_is", params: &["plan"], positional: 1, vararg: false, kwarg: false };

/// Keep a fact about the user, logging when they said it.
pub fn remember(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_key = a[1].clone();
    let mut v_value = a[2].clone();
    let mut v_text = a[3].clone();
    let mut v_known = V::Undef;
    let mut v_one = V::Undef;
    let mut v_plans = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_pets = V::Undef;
    let mut v_one_animal = V::Undef;
    let mut v_pet = V::Undef;
    let mut v_already_named = V::Undef;
    let mut v_rename = V::Undef;
    let mut v_renamed = V::Undef;
    let mut v_counted = V::Undef;
    let mut v_same = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_tastes = V::Undef;
    let mut v_taste = V::Undef;
    let mut v_held = V::Undef;
    let mut v_name = V::Undef;
    let mut v_seen = V::Undef;
    let mut v_item = V::Undef;
    if rt::contains(&V::tuple(vec![V::None, rt::k(K + 3 /*  */).clone(), V::list(vec![]), V::dict(rt::Dict::default())]), &v_value)? {
        return Ok(V::None);
    }
    v_known = self::user(&[v_memory.clone()])?;
    if rt::isa(&v_value, &[B::list]) {
        v_value = V::list({ let mut l52: Vec<V> = Vec::new();
        for x53 in rt::iter(&v_value)? {
        let v_one = x53;
        l52.push(if rt::isa(&v_one, &[B::str]) { crate::memory::filler::without_filler(&[v_one.clone()])? } else { v_one.clone() });
        }
l52 });
    }
    if rt::contains(rt::k(K + 21), &v_key)? {
        if !rt::isa(&v_value, &[B::list]) {
            v_value = crate::memory::filler::without_filler(&[v_value.clone()])?;
        }
    }
    if rt::eq_str(&v_key, "plans") {
        'l55: for x54 in rt::iter(&if rt::isa(&v_value, &[B::list]) { v_value.clone() } else { V::list(vec![v_value.clone()]) })? {
            v_one = x54;
            if !rt::truthy(&self::reads_as_a_plan(&[v_one.clone(), v_text.clone()])?) {
                continue 'l55;
            }
            v_plans = rt::get(&v_known, rt::k(K + 22 /* plans */))?;
            if !rt::isa(&v_plans, &[B::list]) {
                v_plans = V::list(vec![]);
            }
            if rt::contains(&v_plans, &v_one)? {
                continue 'l55;
            }
            v_thing = self::_the_thing_the_plan_is(&[v_one.clone()])?;
            if rt::truthy(&v_thing) {
                v_plans = V::list({ let mut l56: Vec<V> = Vec::new();
                for x57 in rt::iter(&v_plans)? {
                let v_kept = x57;
                if !!rt::eq(&self::_the_thing_the_plan_is(&[v_kept.clone()])?, &v_thing) { continue; }
                l56.push(v_kept.clone());
                }
l56 });
            }
            let _ = rt::method(&v_plans, "append", &[v_one.clone()], &[])?;
            let w58 = rt::slice(&v_plans, &V::Int(-6), &V::None, &V::None)?;
            rt::set_index(&v_known, rt::k(K + 22 /* plans */), w58)?;
        }
        let _ = rt::method(&self::log(&[v_memory.clone()])?, "append", &[{ let mut d59 = rt::Dict::default();
rt::dict_put(&mut d59, rt::k(K + 9 /* key */).clone(), v_key.clone())?;
rt::dict_put(&mut d59, rt::k(K + 11 /* value */).clone(), v_value.clone())?;
rt::dict_put(&mut d59, rt::k(K + 12 /* turn */).clone(), V::int(rt::len(&{ let o60 = rt::get(&v_memory, rt::k(K + 13 /* turns */))?; if rt::truthy(&o60) { o60 } else { V::list(vec![]) } })?))?;
rt::dict_put(&mut d59, rt::k(K + 14 /* text */).clone(), v_text.clone())?;
V::dict(d59) }], &[])?;
        return Ok(V::None);
    }
    if rt::eq_str(&v_key, "pets") {
        v_pets = rt::get(&v_known, rt::k(K + 23 /* pets */))?;
        if !rt::isa(&v_pets, &[B::list]) {
            v_pets = V::list(vec![]);
        }
        v_value = V::list({ let mut l61: Vec<V> = Vec::new();
        for x62 in rt::iter(&v_value)? {
        let v_pet = x62;
        if !!(rt::isa(&v_pet, &[B::dict]) && rt::truthy(&rt::get(&v_pet, rt::k(K + 24 /* not_theirs */))?)) { continue; }
        l61.push(v_pet.clone());
        }
l61 });
        if !rt::truthy(&v_value) {
            return Ok(V::None);
        }
        v_one_animal = V::Bool(rt::eq(&V::int(rt::len(&v_value)?), &V::Int(1)));
        'l64: for x63 in rt::iter(&v_value)? {
            v_pet = x63;
            if !rt::isa(&v_pet, &[B::dict]) {
                continue 'l64;
            }
            v_already_named = V::list({ let mut l65: Vec<V> = Vec::new();
            for x66 in rt::iter(&v_pets)? {
            let v_p = x66;
            if !(rt::eq(&rt::get(&v_p, rt::k(K + 25 /* animal */))?, &rt::get(&v_pet, rt::k(K + 25 /* animal */))?) && rt::eq(&rt::get(&v_p, rt::k(K + 6 /* name */))?, &rt::get(&v_pet, rt::k(K + 6 /* name */))?)) { continue; }
            l65.push(v_p.clone());
            }
l65 });
            v_rename = { let o75 = v_one_animal.clone(); if !rt::truthy(&o75) { o75 } else { { let o74 = rt::get(&v_pet, rt::k(K + 6 /* name */))?; if !rt::truthy(&o74) { o74 } else { { let o73 = V::Bool(!rt::truthy(&rt::get(&v_pet, rt::k(K + 27 /* another */))?)); if !rt::truthy(&o73) { o73 } else { { let o72 = V::Bool(!rt::truthy(&v_already_named)); if !rt::truthy(&o72) { o72 } else { { let o70 = V::Bool(rt::le(&{ let o71 = rt::get(&v_pet, rt::k(K + 26 /* count */))?; if rt::truthy(&o71) { o71 } else { V::Int(0) } }, &V::Int(1))?); if !rt::truthy(&o70) { o70 } else { V::list({ let mut l67: Vec<V> = Vec::new();
            for x68 in rt::iter(&v_pets)? {
            let v_p = x68;
            if !(rt::eq(&rt::get(&v_p, rt::k(K + 25 /* animal */))?, &rt::get(&v_pet, rt::k(K + 25 /* animal */))?) && rt::truthy(&rt::get(&v_p, rt::k(K + 6 /* name */))?) && !rt::eq(&rt::get(&v_p, rt::k(K + 6 /* name */))?, &rt::get(&v_pet, rt::k(K + 6 /* name */))?) && !rt::gt(&{ let o69 = rt::get(&v_p, rt::k(K + 26 /* count */))?; if rt::truthy(&o69) { o69 } else { V::Int(0) } }, &V::Int(1))?) { continue; }
            l67.push(v_p.clone());
            }
l67 }) } } } } } } } } } };
            if (rt::truthy(&v_rename) && rt::eq(&V::int(rt::len(&v_rename)?), &V::Int(1))) {
                v_renamed = rt::index(&v_rename, &V::Int(0))?;
                let _ = rt::method(&self::log(&[v_memory.clone()])?, "append", &[{ let mut d76 = rt::Dict::default();
rt::dict_put(&mut d76, rt::k(K + 9 /* key */).clone(), rt::k(K + 28 /* pet */).clone())?;
rt::dict_put(&mut d76, rt::k(K + 11 /* value */).clone(), v_pet.clone())?;
rt::dict_put(&mut d76, rt::k(K + 12 /* turn */).clone(), V::int(rt::len(&{ let o77 = rt::get(&v_memory, rt::k(K + 13 /* turns */))?; if rt::truthy(&o77) { o77 } else { V::list(vec![]) } })?))?;
rt::dict_put(&mut d76, rt::k(K + 14 /* text */).clone(), v_text.clone())?;
V::dict(d76) }], &[])?;
                let w78 = rt::index(&v_pet, rt::k(K + 6 /* name */))?;
                rt::set_index(&v_renamed, rt::k(K + 6 /* name */), w78)?;
                if (rt::truthy(&rt::get(&v_pet, rt::k(K + 7 /* age */))?) && !rt::eq(&rt::get(&v_pet, rt::k(K + 7 /* age */))?, &rt::get(&v_renamed, rt::k(K + 7 /* age */))?)) {
                    let w79 = rt::index(&v_pet, rt::k(K + 7 /* age */))?;
                    rt::set_index(&v_renamed, rt::k(K + 7 /* age */), w79)?;
                    let _ = rt::method(&v_renamed, "pop", &[rt::k(K + 29 /* unit */).clone(), V::None], &[])?;
                    if rt::truthy(&rt::get(&v_pet, rt::k(K + 29 /* unit */))?) {
                        let w80 = rt::index(&v_pet, rt::k(K + 29 /* unit */))?;
                        rt::set_index(&v_renamed, rt::k(K + 29 /* unit */), w80)?;
                    }
                }
                continue 'l64;
            }
            v_counted = 'n81: {             for x82 in rt::iter(&v_pets)? {
            let v_p = x82;
            if !(rt::eq(&rt::get(&v_p, rt::k(K + 25 /* animal */))?, &rt::get(&v_pet, rt::k(K + 25 /* animal */))?) && rt::gt(&{ let o83 = rt::get(&v_p, rt::k(K + 26 /* count */))?; if rt::truthy(&o83) { o83 } else { V::Int(0) } }, &V::Int(1))? && !rt::truthy(&rt::get(&v_p, rt::k(K + 6 /* name */))?)) { continue; }
            break 'n81 v_p.clone();
            }
V::None };
            v_same = 'n84: {             for x85 in rt::iter(&v_pets)? {
            let v_p = x85;
            if !(rt::eq(&rt::get(&v_p, rt::k(K + 25 /* animal */))?, &rt::get(&v_pet, rt::k(K + 25 /* animal */))?) && (rt::eq(&rt::get(&v_p, rt::k(K + 6 /* name */))?, &rt::get(&v_pet, rt::k(K + 6 /* name */))?) || (!rt::truthy(&rt::get(&v_pet, rt::k(K + 27 /* another */))?) && (!rt::truthy(&rt::get(&v_p, rt::k(K + 6 /* name */))?) || !rt::truthy(&rt::get(&v_pet, rt::k(K + 6 /* name */))?))) || (!rt::is_none(&v_counted) && rt::is(&v_p, &v_counted)))) { continue; }
            break 'n84 v_p.clone();
            }
V::None };
            if (rt::is_none(&v_same) && !rt::truthy(&rt::get(&v_pet, rt::k(K + 27 /* another */))?) && rt::le(&{ let o86 = rt::get(&v_pet, rt::k(K + 26 /* count */))?; if rt::truthy(&o86) { o86 } else { V::Int(0) } }, &V::Int(1))?) {
                v_kind = rt::method(&rt::g(crate::memory::facts::n::G_ANIMAL_KINDS), "get", &[rt::lower(&rt::str(&{ let o87 = rt::get(&v_pet, rt::k(K + 25 /* animal */))?; if rt::truthy(&o87) { o87 } else { rt::k(K + 3 /*  */).clone() } }))?, rt::k(K + 3 /*  */).clone()], &[])?;
                if (rt::truthy(&rt::get(&v_pet, rt::k(K + 30 /* breed */))?) && !rt::truthy(&rt::get(&v_pet, rt::k(K + 6 /* name */))?)) {
                    v_same = 'n88: {                     for x89 in rt::iter(&v_pets)? {
                    let v_p = x89;
                    if !(rt::truthy(&rt::get(&v_p, rt::k(K + 31 /* coming */))?) && rt::truthy(&v_kind) && rt::eq(&rt::method(&rt::g(crate::memory::facts::n::G_ANIMAL_KINDS), "get", &[rt::lower(&rt::str(&{ let o90 = rt::get(&v_p, rt::k(K + 25 /* animal */))?; if rt::truthy(&o90) { o90 } else { rt::k(K + 3 /*  */).clone() } }))?, rt::k(K + 3 /*  */).clone()], &[])?, &v_kind)) { continue; }
                    break 'n88 v_p.clone();
                    }
V::None };
                }
            }
            if !rt::is_none(&v_same) {
                if (rt::truthy(&rt::get(&v_pet, rt::k(K + 6 /* name */))?) && !rt::truthy(&rt::get(&v_same, rt::k(K + 6 /* name */))?)) {
                    let w91 = rt::index(&v_pet, rt::k(K + 6 /* name */))?;
                    rt::set_index(&v_same, rt::k(K + 6 /* name */), w91)?;
                    let _ = rt::method(&self::log(&[v_memory.clone()])?, "append", &[{ let mut d92 = rt::Dict::default();
rt::dict_put(&mut d92, rt::k(K + 9 /* key */).clone(), rt::k(K + 28 /* pet */).clone())?;
rt::dict_put(&mut d92, rt::k(K + 11 /* value */).clone(), v_pet.clone())?;
rt::dict_put(&mut d92, rt::k(K + 12 /* turn */).clone(), V::int(rt::len(&{ let o93 = rt::get(&v_memory, rt::k(K + 13 /* turns */))?; if rt::truthy(&o93) { o93 } else { V::list(vec![]) } })?))?;
rt::dict_put(&mut d92, rt::k(K + 14 /* text */).clone(), v_text.clone())?;
V::dict(d92) }], &[])?;
                }
                if (rt::truthy(&rt::get(&v_pet, rt::k(K + 30 /* breed */))?) && !rt::truthy(&rt::get(&v_same, rt::k(K + 30 /* breed */))?)) {
                    let w94 = rt::index(&v_pet, rt::k(K + 30 /* breed */))?;
                    rt::set_index(&v_same, rt::k(K + 30 /* breed */), w94)?;
                    let _ = rt::method(&self::log(&[v_memory.clone()])?, "append", &[{ let mut d95 = rt::Dict::default();
rt::dict_put(&mut d95, rt::k(K + 9 /* key */).clone(), rt::k(K + 28 /* pet */).clone())?;
rt::dict_put(&mut d95, rt::k(K + 11 /* value */).clone(), v_pet.clone())?;
rt::dict_put(&mut d95, rt::k(K + 12 /* turn */).clone(), V::int(rt::len(&{ let o96 = rt::get(&v_memory, rt::k(K + 13 /* turns */))?; if rt::truthy(&o96) { o96 } else { V::list(vec![]) } })?))?;
rt::dict_put(&mut d95, rt::k(K + 14 /* text */).clone(), v_text.clone())?;
V::dict(d95) }], &[])?;
                } else {
                    if (rt::truthy(&rt::get(&v_pet, rt::k(K + 26 /* count */))?) && !rt::eq(&rt::get(&v_pet, rt::k(K + 26 /* count */))?, &rt::get(&v_same, rt::k(K + 26 /* count */))?)) {
                        let w97 = rt::index(&v_pet, rt::k(K + 26 /* count */))?;
                        rt::set_index(&v_same, rt::k(K + 26 /* count */), w97)?;
                        let _ = rt::method(&self::log(&[v_memory.clone()])?, "append", &[{ let mut d98 = rt::Dict::default();
rt::dict_put(&mut d98, rt::k(K + 9 /* key */).clone(), rt::k(K + 28 /* pet */).clone())?;
rt::dict_put(&mut d98, rt::k(K + 11 /* value */).clone(), v_pet.clone())?;
rt::dict_put(&mut d98, rt::k(K + 12 /* turn */).clone(), V::int(rt::len(&{ let o99 = rt::get(&v_memory, rt::k(K + 13 /* turns */))?; if rt::truthy(&o99) { o99 } else { V::list(vec![]) } })?))?;
rt::dict_put(&mut d98, rt::k(K + 14 /* text */).clone(), v_text.clone())?;
V::dict(d98) }], &[])?;
                    }
                }
                if (rt::truthy(&rt::get(&v_pet, rt::k(K + 7 /* age */))?) && !rt::eq(&rt::get(&v_pet, rt::k(K + 7 /* age */))?, &rt::get(&v_same, rt::k(K + 7 /* age */))?)) {
                    let w100 = rt::index(&v_pet, rt::k(K + 7 /* age */))?;
                    rt::set_index(&v_same, rt::k(K + 7 /* age */), w100)?;
                    let _ = rt::method(&v_same, "pop", &[rt::k(K + 29 /* unit */).clone(), V::None], &[])?;
                    if rt::truthy(&rt::get(&v_pet, rt::k(K + 29 /* unit */))?) {
                        let w101 = rt::index(&v_pet, rt::k(K + 29 /* unit */))?;
                        rt::set_index(&v_same, rt::k(K + 29 /* unit */), w101)?;
                    }
                    let _ = rt::method(&self::log(&[v_memory.clone()])?, "append", &[{ let mut d102 = rt::Dict::default();
rt::dict_put(&mut d102, rt::k(K + 9 /* key */).clone(), rt::k(K + 28 /* pet */).clone())?;
rt::dict_put(&mut d102, rt::k(K + 11 /* value */).clone(), v_pet.clone())?;
rt::dict_put(&mut d102, rt::k(K + 12 /* turn */).clone(), V::int(rt::len(&{ let o103 = rt::get(&v_memory, rt::k(K + 13 /* turns */))?; if rt::truthy(&o103) { o103 } else { V::list(vec![]) } })?))?;
rt::dict_put(&mut d102, rt::k(K + 14 /* text */).clone(), v_text.clone())?;
V::dict(d102) }], &[])?;
                }
                if (rt::truthy(&rt::get(&v_pet, rt::k(K + 30 /* breed */))?) && !rt::eq(&rt::get(&v_pet, rt::k(K + 30 /* breed */))?, &rt::get(&v_same, rt::k(K + 30 /* breed */))?)) {
                    let w104 = rt::index(&v_pet, rt::k(K + 30 /* breed */))?;
                    rt::set_index(&v_same, rt::k(K + 30 /* breed */), w104)?;
                    let _ = rt::method(&self::log(&[v_memory.clone()])?, "append", &[{ let mut d105 = rt::Dict::default();
rt::dict_put(&mut d105, rt::k(K + 9 /* key */).clone(), rt::k(K + 28 /* pet */).clone())?;
rt::dict_put(&mut d105, rt::k(K + 11 /* value */).clone(), v_pet.clone())?;
rt::dict_put(&mut d105, rt::k(K + 12 /* turn */).clone(), V::int(rt::len(&{ let o106 = rt::get(&v_memory, rt::k(K + 13 /* turns */))?; if rt::truthy(&o106) { o106 } else { V::list(vec![]) } })?))?;
rt::dict_put(&mut d105, rt::k(K + 14 /* text */).clone(), v_text.clone())?;
V::dict(d105) }], &[])?;
                }
                continue 'l64;
            }
            let _ = rt::method(&v_pets, "append", &[v_pet.clone()], &[])?;
            let _ = rt::method(&self::log(&[v_memory.clone()])?, "append", &[{ let mut d107 = rt::Dict::default();
rt::dict_put(&mut d107, rt::k(K + 9 /* key */).clone(), rt::k(K + 28 /* pet */).clone())?;
rt::dict_put(&mut d107, rt::k(K + 11 /* value */).clone(), v_pet.clone())?;
rt::dict_put(&mut d107, rt::k(K + 12 /* turn */).clone(), V::int(rt::len(&{ let o108 = rt::get(&v_memory, rt::k(K + 13 /* turns */))?; if rt::truthy(&o108) { o108 } else { V::list(vec![]) } })?))?;
rt::dict_put(&mut d107, rt::k(K + 14 /* text */).clone(), v_text.clone())?;
V::dict(d107) }], &[])?;
        }
        let w109 = rt::slice(&v_pets, &rt::neg(&rt::b(B::max, &[rt::g(n::G_PETS_KEPT), V::int(rt::len(&v_value)?)], &[])?)?, &V::None, &V::None)?;
        rt::set_index(&v_known, rt::k(K + 23 /* pets */), w109)?;
        return Ok(V::None);
    }
    if rt::eq_str(&v_key, "tastes") {
        v_tastes = rt::get(&v_known, rt::k(K + 32 /* tastes */))?;
        if !rt::isa(&v_tastes, &[B::list]) {
            v_tastes = V::list(vec![]);
        }
        'l111: for x110 in rt::iter(&if rt::isa(&v_value, &[B::list, B::tuple]) { v_value.clone() } else { V::list(vec![v_value.clone()]) })? {
            v_taste = x110;
            if (!rt::isa(&v_taste, &[B::dict]) || !rt::truthy(&rt::get(&v_taste, rt::k(K + 33 /* thing */))?)) {
                continue 'l111;
            }
            v_thing = rt::method(rt::k(K + 19 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o112 = rt::get(&v_taste, rt::k(K + 33 /* thing */))?; if rt::truthy(&o112) { o112 } else { rt::k(K + 3 /*  */).clone() } }))?)?], &[])?;
            v_same = 'n113: {             for x114 in rt::iter(&v_tastes)? {
            let v_t = x114;
            if !rt::eq(&rt::method(rt::k(K + 19 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o115 = rt::get(&v_t, rt::k(K + 33 /* thing */))?; if rt::truthy(&o115) { o115 } else { rt::k(K + 3 /*  */).clone() } }))?)?], &[])?, &v_thing) { continue; }
            break 'n113 v_t.clone();
            }
V::None };
            if !rt::is_none(&v_same) {
                if !rt::eq(&rt::get(&v_same, rt::k(K + 34 /* how */))?, &rt::get(&v_taste, rt::k(K + 34 /* how */))?) {
                    let w116 = rt::get(&v_taste, rt::k(K + 34 /* how */))?;
                    rt::set_index(&v_same, rt::k(K + 34 /* how */), w116)?;
                    let _ = rt::method(&self::log(&[v_memory.clone()])?, "append", &[{ let mut d117 = rt::Dict::default();
rt::dict_put(&mut d117, rt::k(K + 9 /* key */).clone(), rt::k(K + 35 /* taste */).clone())?;
rt::dict_put(&mut d117, rt::k(K + 11 /* value */).clone(), v_taste.clone())?;
rt::dict_put(&mut d117, rt::k(K + 12 /* turn */).clone(), V::int(rt::len(&{ let o118 = rt::get(&v_memory, rt::k(K + 13 /* turns */))?; if rt::truthy(&o118) { o118 } else { V::list(vec![]) } })?))?;
rt::dict_put(&mut d117, rt::k(K + 14 /* text */).clone(), v_text.clone())?;
V::dict(d117) }], &[])?;
                }
                continue 'l111;
            }
            let _ = rt::method(&v_tastes, "append", &[v_taste.clone()], &[])?;
            let _ = rt::method(&self::log(&[v_memory.clone()])?, "append", &[{ let mut d119 = rt::Dict::default();
rt::dict_put(&mut d119, rt::k(K + 9 /* key */).clone(), rt::k(K + 35 /* taste */).clone())?;
rt::dict_put(&mut d119, rt::k(K + 11 /* value */).clone(), v_taste.clone())?;
rt::dict_put(&mut d119, rt::k(K + 12 /* turn */).clone(), V::int(rt::len(&{ let o120 = rt::get(&v_memory, rt::k(K + 13 /* turns */))?; if rt::truthy(&o120) { o120 } else { V::list(vec![]) } })?))?;
rt::dict_put(&mut d119, rt::k(K + 14 /* text */).clone(), v_text.clone())?;
V::dict(d119) }], &[])?;
        }
        let w121 = rt::slice(&v_tastes, &V::Int(-6), &V::None, &V::None)?;
        rt::set_index(&v_known, rt::k(K + 32 /* tastes */), w121)?;
        return Ok(V::None);
    }
    if rt::eq_str(&v_key, "owns") {
        v_held = rt::get(&v_known, rt::k(K + 36 /* owns */))?;
        if !rt::isa(&v_held, &[B::dict]) {
            v_held = V::dict(rt::Dict::default());
        }
        'l126: for x123 in rt::iter(&if rt::isa(&v_value, &[B::dict]) { rt::method(&{ let o125 = v_value.clone(); if rt::truthy(&o125) { o125 } else { V::dict(rt::Dict::default()) } }, "items", &[], &[])? } else { V::list(vec![]) })? {
            let w127 = x123;
            let u127 = rt::unpack(&w127, 2)?;
            v_thing = u127[0].clone();
            v_name = u127[1].clone();
            if (!rt::truthy(&v_thing) || !rt::truthy(&v_name)) {
                continue 'l126;
            }
            if rt::eq(&rt::get(&v_held, &v_thing)?, &v_name) {
                continue 'l126;
            }
            let w128 = v_name.clone();
            rt::set_index(&v_held, &v_thing, w128)?;
            let _ = rt::method(&self::log(&[v_memory.clone()])?, "append", &[{ let mut d129 = rt::Dict::default();
rt::dict_put(&mut d129, rt::k(K + 9 /* key */).clone(), rt::k(K + 36 /* owns */).clone())?;
rt::dict_put(&mut d129, rt::k(K + 11 /* value */).clone(), { let mut d130 = rt::Dict::default();
rt::dict_put(&mut d130, v_thing.clone(), v_name.clone())?;
V::dict(d130) })?;
rt::dict_put(&mut d129, rt::k(K + 12 /* turn */).clone(), V::int(rt::len(&{ let o131 = rt::get(&v_memory, rt::k(K + 13 /* turns */))?; if rt::truthy(&o131) { o131 } else { V::list(vec![]) } })?))?;
rt::dict_put(&mut d129, rt::k(K + 14 /* text */).clone(), v_text.clone())?;
V::dict(d129) }], &[])?;
        }
        let w132 = v_held.clone();
        rt::set_index(&v_known, rt::k(K + 36 /* owns */), w132)?;
        return Ok(V::None);
    }
    if rt::contains(&rt::g(n::G_LIST_FACTS), &v_key)? {
        v_seen = rt::get(&v_known, &v_key)?;
        if !rt::isa(&v_seen, &[B::list]) {
            v_seen = V::list(vec![]);
        }
        'l134: for x133 in rt::iter(&if rt::isa(&v_value, &[B::list, B::tuple]) { v_value.clone() } else { V::list(vec![v_value.clone()]) })? {
            v_item = x133;
            if (rt::truthy(&v_item) && !rt::contains(&v_seen, &v_item)?) {
                let _ = rt::method(&v_seen, "append", &[v_item.clone()], &[])?;
                let _ = rt::method(&self::log(&[v_memory.clone()])?, "append", &[{ let mut d135 = rt::Dict::default();
rt::dict_put(&mut d135, rt::k(K + 9 /* key */).clone(), v_key.clone())?;
rt::dict_put(&mut d135, rt::k(K + 11 /* value */).clone(), v_item.clone())?;
rt::dict_put(&mut d135, rt::k(K + 12 /* turn */).clone(), V::int(rt::len(&{ let o136 = rt::get(&v_memory, rt::k(K + 13 /* turns */))?; if rt::truthy(&o136) { o136 } else { V::list(vec![]) } })?))?;
rt::dict_put(&mut d135, rt::k(K + 14 /* text */).clone(), v_text.clone())?;
V::dict(d135) }], &[])?;
            }
        }
        let w137 = rt::slice(&v_seen, &V::Int(-8), &V::None, &V::None)?;
        rt::set_index(&v_known, &v_key, w137)?;
        return Ok(V::None);
    }
    if rt::eq(&rt::get(&v_known, &v_key)?, &v_value) {
        return Ok(V::None);
    }
    let w138 = v_value.clone();
    rt::set_index(&v_known, &v_key, w138)?;
    let _ = rt::method(&self::log(&[v_memory.clone()])?, "append", &[{ let mut d139 = rt::Dict::default();
rt::dict_put(&mut d139, rt::k(K + 9 /* key */).clone(), v_key.clone())?;
rt::dict_put(&mut d139, rt::k(K + 11 /* value */).clone(), v_value.clone())?;
rt::dict_put(&mut d139, rt::k(K + 12 /* turn */).clone(), V::int(rt::len(&{ let o140 = rt::get(&v_memory, rt::k(K + 13 /* turns */))?; if rt::truthy(&o140) { o140 } else { V::list(vec![]) } })?))?;
rt::dict_put(&mut d139, rt::k(K + 14 /* text */).clone(), v_text.clone())?;
V::dict(d139) }], &[])?;
    Ok(V::None)
}
static SIG_remember: rt::Sig = rt::Sig { name: "remember", params: &["memory", "key", "value", "text"], positional: 4, vararg: false, kwarg: false };

/// Take values back out of a fact: "im not coeliac" after "im coeliac".
///
/// Returns the values that actually went, so the caller can say it out loud instead of leaving
/// the person to wonder whether the store heard them. The log keeps what was said earlier: a
/// fact that was true ten turns ago is still part of the conversation.
pub fn forget(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_key = a[1].clone();
    let mut v_values = a[2].clone();
    let mut v_why = a[3].clone();
    let mut v_known = V::Undef;
    let mut v_wanted = V::Undef;
    let mut v_doomed = V::Undef;
    let mut v_had = V::Undef;
    let mut v_everything = V::Undef;
    let mut v_records = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_gone = V::Undef;
    let mut v_pet = V::Undef;
    let mut v_worded = V::Undef;
    let mut v_named = V::Undef;
    let mut v_past = V::Undef;
    let mut v_left = V::Undef;
    v_known = self::user(&[v_memory.clone()])?;
    v_wanted = if rt::isa(&v_values, &[B::list, B::tuple, B::set]) { v_values.clone() } else { V::list(vec![v_values.clone()]) };
    v_doomed = V::set({ let mut t141 = rt::Set::default();
    for x142 in rt::iter(&v_wanted)? {
    let v_value = x142;
    if !rt::truthy(&rt::strip(&rt::str(&v_value))?) { continue; }
    let y141 = rt::lower(&rt::strip(&rt::str(&v_value))?)?;
    rt::set_put(&mut t141, y141)?;
    }
t141 });
    v_had = rt::get(&v_known, &v_key)?;
    if rt::eq_str(&v_key, "pets") {
        if (!rt::isa(&v_had, &[B::list]) || !rt::truthy(&v_doomed)) {
            return Ok(V::list(vec![]));
        }
        v_everything = V::Bool(rt::contains(&v_doomed, rt::k(K + 37 /* * */))?);
        v_records = V::list({ let mut l143: Vec<V> = Vec::new();
        for x144 in rt::iter(&v_wanted)? {
        let v_value = x144;
        if !rt::isa(&v_value, &[B::dict]) { continue; }
        l143.push(v_value.clone());
        }
l143 });
        let p145_0 = V::list(vec![]);
        let p145_1 = V::list(vec![]);
        v_kept = p145_0;
        v_gone = p145_1;
        'l147: for x146 in rt::iter(&v_had)? {
            v_pet = x146;
            if !rt::isa(&v_pet, &[B::dict]) {
                continue 'l147;
            }
            v_worded = V::Bool((rt::contains(&v_doomed, &rt::lower(&rt::strip(&rt::str(&{ let o149 = rt::get(&v_pet, rt::k(K + 25 /* animal */))?; if rt::truthy(&o149) { o149 } else { rt::k(K + 3 /*  */).clone() } }))?)?)? || rt::contains(&v_doomed, &rt::lower(&rt::strip(&rt::str(&{ let o150 = rt::get(&v_pet, rt::k(K + 6 /* name */))?; if rt::truthy(&o150) { o150 } else { rt::k(K + 3 /*  */).clone() } }))?)?)?));
            v_named = V::Bool(rt::contains(&v_records, &v_pet)?);
            if !(rt::truthy(&v_everything) || rt::truthy(&v_worded) || rt::truthy(&v_named)) {
                let _ = rt::method(&v_kept, "append", &[v_pet.clone()], &[])?;
                continue 'l147;
            }
            if (rt::truthy(&v_named) && !rt::truthy(&v_everything) && !rt::truthy(&v_worded) && rt::gt(&{ let o151 = rt::get(&v_pet, rt::k(K + 26 /* count */))?; if rt::truthy(&o151) { o151 } else { V::Int(1) } }, &V::Int(1))?) {
                let w152 = rt::sub(&rt::b(B::int, &[rt::index(&v_pet, rt::k(K + 26 /* count */))?], &[])?, &V::Int(1))?;
                rt::set_index(&v_pet, rt::k(K + 26 /* count */), w152)?;
                if rt::le(&rt::index(&v_pet, rt::k(K + 26 /* count */))?, &V::Int(1))? {
                    let _ = rt::method(&v_pet, "pop", &[rt::k(K + 26 /* count */).clone(), V::None], &[])?;
                }
                let _ = rt::method(&v_kept, "append", &[v_pet.clone()], &[])?;
                continue 'l147;
            }
            let _ = rt::method(&v_gone, "append", &[v_pet.clone()], &[])?;
        }
        let w153 = v_kept.clone();
        rt::set_index(&v_known, &v_key, w153)?;
        if !rt::truthy(&v_kept) {
            let _ = rt::method(&v_known, "pop", &[v_key.clone(), V::None], &[])?;
        }
        if rt::truthy(&v_gone) {
            v_past = V::list({ let mut l154: Vec<V> = Vec::new();
            for x155 in rt::iter(&{ let o156 = rt::get(&v_known, rt::k(K + 38 /* pets_gone */))?; if rt::truthy(&o156) { o156 } else { V::list(vec![]) } })? {
            let v_pet = x155;
            if !rt::isa(&v_pet, &[B::dict]) { continue; }
            l154.push(v_pet.clone());
            }
l154 });
            'l158: for x157 in rt::iter(&v_gone)? {
                v_pet = x157;
                if !rt::isa(&v_pet, &[B::dict]) {
                    continue 'l158;
                }
                if !rt::contains(&v_past, &v_pet)? {
                    let _ = rt::method(&v_past, "append", &[rt::b(B::dict, &[v_pet.clone()], &[("gone", { let o159 = v_why.clone(); if rt::truthy(&o159) { o159 } else { rt::k(K + 39 /* gone */).clone() } })])?], &[])?;
                }
            }
            let w160 = v_past.clone();
            rt::set_index(&v_known, rt::k(K + 38 /* pets_gone */), w160)?;
        }
        return Ok(v_gone.clone());
    }
    if rt::contains(&rt::g(n::G_LIST_FACTS), &v_key)? {
        if (!rt::isa(&v_had, &[B::list]) || !rt::truthy(&v_doomed)) {
            return Ok(V::list(vec![]));
        }
        v_left = V::list({ let mut l161: Vec<V> = Vec::new();
        for x162 in rt::iter(&v_had)? {
        let v_value = x162;
        if !!rt::contains(&v_doomed, &rt::lower(&rt::strip(&rt::str(&v_value))?)?)? { continue; }
        l161.push(v_value.clone());
        }
l161 });
        let w163 = v_left.clone();
        rt::set_index(&v_known, &v_key, w163)?;
        return Ok(V::list({ let mut l164: Vec<V> = Vec::new();
        for x165 in rt::iter(&v_had)? {
        let v_value = x165;
        if !rt::contains(&v_doomed, &rt::lower(&rt::strip(&rt::str(&v_value))?)?)? { continue; }
        l164.push(v_value.clone());
        }
l164 }));
    }
    if (rt::is_none(&v_had) || !rt::truthy(&v_doomed)) {
        return Ok(V::list(vec![]));
    }
    if rt::contains(&v_doomed, &rt::lower(&rt::strip(&rt::str(&v_had))?)?)? {
        rt::del_index(&v_known, &v_key)?;
        return Ok(V::list(vec![v_had.clone()]));
    }
    return Ok(V::list(vec![]));
}
static SIG_forget: rt::Sig = rt::Sig { name: "forget", params: &["memory", "key", "values", "why"], positional: 4, vararg: false, kwarg: false };

/// Whether the person said anything before this line.
///
/// A reply that leans on what was said earlier needs something said earlier, and on a first
/// message there is nothing. Every reader that leans on the chat asks this one question, so a
/// new one does not have to remember which key holds the turns or how the memory is shaped.
pub fn there_is_a_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 13 /* turns */))? } else { V::None };
    'l168: for x166 in rt::iter(&{ let o167 = v_turns.clone(); if rt::truthy(&o167) { o167 } else { rt::k(K + 40).clone() } })? {
        v_turn = x166;
        if (rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::strip(&rt::str(&{ let o169 = rt::get(&v_turn, rt::k(K + 0 /* user */))?; if rt::truthy(&o169) { o169 } else { rt::k(K + 3 /*  */).clone() } }))?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG_there_is_a_chat: rt::Sig = rt::Sig { name: "there_is_a_chat", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The last n turns, oldest first.
///
/// A reader asking about a past line with no memory to hand has no turns to look at. That
/// happens in `_about_this_chat` (`_recall_reply` and the summary readers call it with the line
/// alone, only to tell whether the line is itself a question about the chat), and the which-ask
/// rule inside it read the thing back out of the memory: `recent(None, 8)` raised
/// `AttributeError: 'NoneType' object has no attribute 'get'`, so from the first which-ask
/// onwards every recall proposed nothing and the person got the search hedge about a line they
/// had said three turns earlier. No turns is the honest answer here, not a crash.
pub fn recent(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_n = a[1].clone();
    let mut v_turns = V::Undef;
    if !rt::truthy(&v_memory) {
        return Ok(V::list(vec![]));
    }
    v_turns = rt::get(&v_memory, rt::k(K + 13 /* turns */))?;
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(V::list(vec![]));
    }
    return Ok(rt::slice(&v_turns, &rt::neg(&v_n)?, &V::None, &V::None)?);
}
static SIG_recent: rt::Sig = rt::Sig { name: "recent", params: &["memory", "n"], positional: 2, vararg: false, kwarg: false };

/// The last n things the user said (before this turn), oldest first.
pub fn last_user(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_n = a[1].clone();
    let mut v_lines = V::Undef;
    v_lines = V::list({ let mut l170: Vec<V> = Vec::new();
    for x171 in rt::iter(&self::recent(&[v_memory.clone(), v_n.clone()])?)? {
    let v_turn = x171;
    l170.push(rt::method(&v_turn, "get", &[rt::k(K + 0 /* user */).clone(), rt::k(K + 3 /*  */).clone()], &[])?);
    }
l170 });
    return Ok(if rt::gt(&v_n, &V::Int(1))? { v_lines.clone() } else { if rt::truthy(&v_lines) { rt::index(&v_lines, &V::Int(-1))? } else { rt::k(K + 3 /*  */).clone() } });
}
static SIG_last_user: rt::Sig = rt::Sig { name: "last_user", params: &["memory", "n"], positional: 2, vararg: false, kwarg: false };

/// The bot's last reply.
pub fn last_bot(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    v_turns = self::recent(&[v_memory.clone(), V::Int(1)])?;
    return Ok(if rt::truthy(&v_turns) { rt::method(&rt::index(&v_turns, &V::Int(-1))?, "get", &[rt::k(K + 41 /* bot */).clone(), rt::k(K + 3 /*  */).clone()], &[])? } else { rt::k(K + 3 /*  */).clone() });
}
static SIG_last_bot: rt::Sig = rt::Sig { name: "last_bot", params: &["memory"], positional: 1, vararg: false, kwarg: false };

pub fn last_module(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    v_turns = self::recent(&[v_memory.clone(), V::Int(1)])?;
    return Ok(if rt::truthy(&v_turns) { rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 42 /* module */))? } else { V::None });
}
static SIG_last_module: rt::Sig = rt::Sig { name: "last_module", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The user's name, or ''.
pub fn name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_facts_ = V::Undef;
    let mut v_value = V::Undef;
    v_facts_ = self::user(&[v_memory.clone()])?;
    v_value = rt::get(&v_facts_, rt::k(K + 6 /* name */))?;
    return Ok(if rt::isa(&v_value, &[B::str]) { v_value.clone() } else { rt::k(K + 3 /*  */).clone() });
}
static SIG_name: rt::Sig = rt::Sig { name: "name", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the word after the verb marks what follows as a thing, not a compound's half.
pub fn _takes_a_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    if rt::contains(&rt::g(n::G_APPOINTMENT_A_QUANTITY), &v_word)? {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_APPOINTMENT_A_PLURAL), "match", &[v_word.clone()], &[])?) && !rt::truthy(&rt::method(&v_word, "endswith", &[rt::g(n::G_APPOINTMENT_NOT_A_PLURAL)], &[])?))));
}
static SIG__takes_a_thing: rt::Sig = rt::Sig { name: "_takes_a_thing", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// True when the plan's thing is something they are doing, not something they have on.
pub fn _a_doing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_words = V::Undef;
    v_words = V::list({ let mut l172: Vec<V> = Vec::new();
    for x173 in rt::iter(&rt::split(&rt::lower(&v_thing)?)?)? {
    let v_word = x173;
    l172.push(rt::method(&v_word, "strip", &[rt::k(K + 43 /* ,.;: */).clone()], &[])?);
    }
l172 });
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::index(&v_words, &V::Int(0))?, "endswith", &[rt::k(K + 44 /* ing */).clone()], &[])?) && rt::gt(&V::int(rt::len(&rt::index(&v_words, &V::Int(0))?)?), &V::Int(4))?) {
        return Ok(V::Bool(false));
    }
    if rt::contains(&rt::g(n::G_APPOINTMENT_A_PERSON_VERB), &rt::index(&v_words, &V::Int(0))?)? {
        return Ok(V::Bool(true));
    }
    if { let mut r174 = false;
    'g174: for x175 in rt::iter(&rt::slice(&v_words, &V::Int(1), &V::None, &V::None)?)? {
    let v_word = x175;
    if rt::contains(&rt::g(n::G_APPOINTMENT_A_DETERMINER), &v_word)? { r174 = true; break 'g174; }
    }
r174 } {
        return Ok(V::Bool(true));
    }
    return Ok({ let o177 = V::Bool(rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))?); if !rt::truthy(&o177) { o177 } else { { let o176 = V::Bool(rt::contains(&rt::g(n::G_APPOINTMENT_DOING), &rt::index(&v_words, &V::Int(0))?)?); if !rt::truthy(&o176) { o176 } else { self::_takes_a_thing(&[rt::index(&v_words, &V::Int(1))?])? } } } });
}
static SIG__a_doing: rt::Sig = rt::Sig { name: "_a_doing", params: &["thing"], positional: 1, vararg: false, kwarg: false };

/// "on tuesday in june" -> "on Tuesday in June"; "we may go to york" is left alone.
pub fn named_days(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_out = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_before = V::Undef;
    let mut v_after = V::Undef;
    v_words = rt::split(&rt::str(&{ let o178 = v_said.clone(); if rt::truthy(&o178) { o178 } else { rt::k(K + 3 /*  */).clone() } }))?;
    v_out = V::list(vec![]);
    'l180: for x179 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w181 = x179;
        let u181 = rt::unpack(&w181, 2)?;
        v_index = u181[0].clone();
        v_word = u181[1].clone();
        v_bare = rt::method(&rt::lower(&v_word)?, "strip", &[rt::k(K + 45 /* ,.;:!? */).clone()], &[])?;
        v_before = if rt::truthy(&v_index) { rt::method(&rt::lower(&rt::index(&v_words, &rt::sub(&v_index, &V::Int(1))?)?)?, "strip", &[rt::k(K + 45 /* ,.;:!? */).clone()], &[])? } else { rt::k(K + 3 /*  */).clone() };
        v_after = if rt::lt(&rt::add(&v_index, &V::Int(1))?, &V::int(rt::len(&v_words)?))? { rt::method(&rt::lower(&rt::index(&v_words, &rt::add(&v_index, &V::Int(1))?)?)?, "strip", &[rt::k(K + 45 /* ,.;:!? */).clone()], &[])? } else { rt::k(K + 3 /*  */).clone() };
        if (rt::contains(&rt::g(n::G__WEEKDAY_NAMES), &v_bare)? || (rt::contains(&rt::g(n::G_MONTHS), &v_bare)? && (rt::contains(&rt::g(n::G__DATE_LEADS), &v_before)? || rt::truthy(&rt::method(&rt::g(n::G__A_DAY_NUMBER), "match", &[v_before.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_DAY_NUMBER), "match", &[v_after.clone()], &[])?)))) {
            v_word = rt::method(&v_word, "replace", &[v_bare.clone(), rt::add(&rt::method(&rt::slice(&v_bare, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_bare, &V::Int(1), &V::None, &V::None)?)?, V::Int(1)], &[])?;
        }
        let _ = rt::method(&v_out, "append", &[v_word.clone()], &[])?;
    }
    return Ok(rt::method(rt::k(K + 19 /*   */), "join", &[v_out.clone()], &[])?);
}
static SIG_named_days: rt::Sig = rt::Sig { name: "named_days", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// Whether a kept plan opens with a capital that is not the article of a thing.
///
/// "Portugal on the 12th of june" and "Moving to leeds on 3 june" open on a capital the store
/// did not write for a thing: the first is a place it recognised, the second is the person's own
/// sentence. "A cake on friday" opens on a capital too, and that one is a thing they have.
pub fn _a_name_at_the_front(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::split(&rt::str(&{ let o182 = v_text.clone(); if rt::truthy(&o182) { o182 } else { rt::k(K + 3 /*  */).clone() } }))?;
    if (!rt::truthy(&v_words) || !rt::truthy(&rt::method(&rt::slice(&rt::index(&v_words, &V::Int(0))?, &V::None, &V::Int(1), &V::None)?, "isupper", &[], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::contains(rt::k(K + 46), &rt::method(&rt::lower(&rt::index(&v_words, &V::Int(0))?)?, "strip", &[rt::k(K + 47 /* ,.!? */).clone()], &[])?)?));
}
static SIG__a_name_at_the_front: rt::Sig = rt::Sig { name: "_a_name_at_the_front", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True for the subject of a sentence said in the plural: "clocks", "school holidays".
pub fn _a_plural(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    v_word = rt::lower(&rt::str(&{ let o183 = v_word.clone(); if rt::truthy(&o183) { o183 } else { rt::k(K + 3 /*  */).clone() } }))?;
    return Ok({ let o184 = rt::method(&v_word, "endswith", &[rt::k(K + 5 /* s */).clone()], &[])?; if !rt::truthy(&o184) { o184 } else { V::Bool(!rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 48).clone()], &[])?)) } });
}
static SIG__a_plural: rt::Sig = rt::Sig { name: "_a_plural", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// True when the thing kept for a day already says what it does: "clocks go back".
pub fn _has_its_own_verb(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    v_words = V::list({ let mut l185: Vec<V> = Vec::new();
    for x186 in rt::iter(&rt::split(&rt::lower(&rt::str(&{ let o187 = v_thing.clone(); if rt::truthy(&o187) { o187 } else { rt::k(K + 3 /*  */).clone() } }))?)?)? {
    let v_word = x186;
    l185.push(rt::method(&v_word, "strip", &[rt::k(K + 45 /* ,.;:!? */).clone()], &[])?);
    }
l185 });
    if rt::lt(&V::int(rt::len(&v_words)?), &V::Int(2))? {
        return Ok(V::Bool(false));
    }
    'l189: for x188 in rt::iter(&rt::b(B::enumerate, &[rt::slice(&v_words, &V::Int(1), &V::None, &V::None)?, V::Int(1)], &[])?)? {
        let w190 = x188;
        let u190 = rt::unpack(&w190, 2)?;
        v_index = u190[0].clone();
        v_word = u190[1].clone();
        if rt::contains(&rt::g(n::G_A_THING_DOES_S), &v_word)? {
            return Ok(V::Bool(true));
        }
        if (rt::truthy(&self::_a_plural(&[rt::index(&v_words, &rt::sub(&v_index, &V::Int(1))?)?])?) && rt::contains(&rt::g(n::G_A_THING_DOES_BARE), &v_word)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__has_its_own_verb: rt::Sig = rt::Sig { name: "_has_its_own_verb", params: &["thing"], positional: 1, vararg: false, kwarg: false };

/// "dentist at 3 on tuesday" -> "Your dentist is at 3 on tuesday", or "" when it is not one.
pub fn appointment_sentence(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_when = V::Undef;
    let mut v_said = V::Undef;
    v_found = rt::method(&rt::g(n::G_APPOINTMENT_PLAN), "match", &[rt::method(&rt::method(rt::k(K + 19 /*   */), "join", &[rt::split(&rt::str(&{ let o191 = v_text.clone(); if rt::truthy(&o191) { o191 } else { rt::k(K + 3 /*  */).clone() } }))?], &[])?, "strip", &[rt::k(K + 49 /*  .!?, */).clone()], &[])?], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_thing = self::_the_possessive_a_relation_means(&[rt::strip(&rt::method(&v_found, "group", &[rt::k(K + 33 /* thing */).clone()], &[])?)?])?;
    v_when = rt::strip(&rt::method(&v_found, "group", &[rt::k(K + 50 /* when */).clone()], &[])?)?;
    if (!rt::truthy(&v_thing) || rt::contains(rt::k(K + 51), &rt::lower(&rt::index(&rt::split(&v_thing)?, &V::Int(0))?)?)?) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_when = self::named_days(&[v_when.clone()])?;
    if rt::truthy(&self::_a_doing(&[v_thing.clone()])?) {
        v_said = rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 52 /* You're planning to  */), &rt::lower(&rt::slice(&v_thing, &V::None, &V::Int(1), &V::None)?)?)?, &rt::slice(&v_thing, &V::Int(1), &V::None, &V::None)?)?, rt::k(K + 19 /*   */))?, &v_when)?;
        return Ok(rt::add(&rt::method(&rt::slice(&v_said, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?);
    }
    if rt::contains(rt::k(K + 53), &rt::lower(&rt::index(&rt::split(&v_thing)?, &V::Int(0))?)?)? {
        v_said = rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 54 /* You've got  */), &rt::lower(&rt::slice(&v_thing, &V::None, &V::Int(1), &V::None)?)?)?, &rt::slice(&v_thing, &V::Int(1), &V::None, &V::None)?)?, rt::k(K + 19 /*   */))?, &v_when)?;
        return Ok(rt::add(&rt::method(&rt::slice(&v_said, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?);
    }
    if rt::contains(&rt::g(n::G_WHOSE_IT_IS), &rt::lower(&rt::index(&rt::split(&v_thing)?, &V::Int(0))?)?)? {
        v_said = rt::add(&rt::add(&rt::add(&v_thing, &if rt::truthy(&self::_has_its_own_verb(&[v_thing.clone()])?) { rt::k(K + 3 /*  */).clone() } else { rt::k(K + 55 /*  is */).clone() })?, rt::k(K + 19 /*   */))?, &v_when)?;
        return Ok(rt::add(&rt::method(&rt::slice(&v_said, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?);
    }
    v_said = rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 56 /* Your  */), &v_thing)?, &if rt::truthy(&self::_has_its_own_verb(&[v_thing.clone()])?) { rt::k(K + 3 /*  */).clone() } else { rt::k(K + 55 /*  is */).clone() })?, rt::k(K + 19 /*   */))?, &v_when)?;
    return Ok(rt::add(&rt::method(&rt::slice(&v_said, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?);
}
static SIG_appointment_sentence: rt::Sig = rt::Sig { name: "appointment_sentence", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line the plan came from puts the person on their way somewhere.
///
/// The journey word has to be what they are doing ("im going to spain on 3 june", "we fly to rome
/// on 3 june"), not the name of the thing ("my driving test is on 14 march"), so it has to come
/// straight after the person.
pub fn _a_journey_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said_line = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_JOURNEY_LINE), "search", &[rt::str(&{ let o192 = v_said_line.clone(); if rt::truthy(&o192) { o192 } else { rt::k(K + 3 /*  */).clone() } })], &[])?)));
}
static SIG__a_journey_line: rt::Sig = rt::Sig { name: "_a_journey_line", params: &["said_line"], positional: 1, vararg: false, kwarg: false };

/// A plan said back, with the day a name: "in june" -> "in June".
pub fn plan_sentence(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_plan = a[0].clone();
    let mut v_said_line = a[1].clone();
    return Ok(self::named_days(&[self::_the_plan_said_back(&[v_plan.clone(), v_said_line.clone()])?])?);
}
static SIG_plan_sentence: rt::Sig = rt::Sig { name: "plan_sentence", params: &["plan", "said_line"], positional: 2, vararg: false, kwarg: false };

/// A plan said back to the person.
///
/// A plan they said as a sentence comes back as one: "i start my new job on monday" -> "You
/// start your new job on monday". A plan that is only the thing itself keeps the phrase after
/// "you're planning": "The gym tomorrow" -> "You're planning the gym tomorrow".
///
/// A plan kept as the bare phrase is often only half of what they said - "we're going to spain
/// in july" keeps "Spain in july", and "You're planning spain in july" is a machine saying it
/// back. So when the phrase alone needs the "planning" lead-in and the line it came from is a
/// sentence of their own ("said_line"), that sentence is what is said back: "You're going to
/// spain in july".
pub fn _the_plan_said_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_plan = a[0].clone();
    let mut v_said_line = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_said_sentence = V::Undef;
    let mut v_theirs = V::Undef;
    let mut v_appointment = V::Undef;
    let mut v_out = V::Undef;
    let mut v_first = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_said = V::Undef;
    v_text = rt::method(&crate::memory::filler::without_filler(&[rt::method(rt::k(K + 19 /*   */), "join", &[rt::split(&rt::str(&{ let o193 = v_plan.clone(); if rt::truthy(&o193) { o193 } else { rt::k(K + 3 /*  */).clone() } }))?], &[])?])?, "strip", &[rt::k(K + 49 /*  .!?, */).clone()], &[])?;
    v_text = rt::method(&rt::b(B::re_sub, &[rt::k(K + 57).clone(), rt::k(K + 3 /*  */).clone(), v_text.clone()], &[("flags", V::Int(2))])?, "strip", &[rt::k(K + 49 /*  .!?, */).clone()], &[])?;
    v_text = rt::b(B::re_sub, &[rt::k(K + 58 /* ^to\\s+ */).clone(), rt::k(K + 3 /*  */).clone(), v_text.clone()], &[("flags", V::Int(2))])?;
    if !rt::truthy(&v_text) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_said_sentence = rt::method(&crate::memory::facts::no_tone(&[crate::memory::filler::without_filler(&[rt::method(rt::k(K + 19 /*   */), "join", &[rt::split(&rt::str(&{ let o194 = v_said_line.clone(); if rt::truthy(&o194) { o194 } else { rt::k(K + 3 /*  */).clone() } }))?], &[])?])?])?, "strip", &[rt::k(K + 49 /*  .!?, */).clone()], &[])?;
    v_theirs = { let o195 = V::Bool(rt::truthy(&v_said_sentence)); if !rt::truthy(&o195) { o195 } else { V::Bool((rt::contains(&rt::g(n::G_PLAN_OPENS), &rt::lower(&rt::index(&rt::split(&v_said_sentence)?, &V::Int(0))?)?)? || rt::truthy(&rt::method(&rt::g(n::G_JOINED_SUBJECT), "match", &[v_said_sentence.clone()], &[])?))) } };
    v_appointment = if (rt::truthy(&self::_a_journey_line(&[v_said_line.clone()])?) || rt::truthy(&self::_a_name_at_the_front(&[v_text.clone()])?)) { rt::k(K + 3 /*  */).clone() } else { self::appointment_sentence(&[v_text.clone()])? };
    if rt::truthy(&v_appointment) {
        if (rt::truthy(&v_theirs) && rt::contains(&rt::lower(&v_said_sentence)?, &rt::lower(&v_text)?)?) {
            v_out = rt::method(&self::_mid(&[self::you(&[v_said_sentence.clone()])?])?, "rstrip", &[rt::k(K + 59 /*  . */).clone()], &[])?;
            return Ok(rt::add(&rt::method(&rt::slice(&v_out, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_out, &V::Int(1), &V::None, &V::None)?)?);
        }
        return Ok(v_appointment.clone());
    }
    v_text = rt::b(B::re_sub, &[rt::k(K + 58 /* ^to\\s+ */).clone(), rt::k(K + 3 /*  */).clone(), v_text.clone()], &[("flags", V::Int(2))])?;
    v_text = rt::b(B::re_sub, &[rt::k(K + 60 /* ^plans?\\s+to\\s+ */).clone(), rt::k(K + 61 /* planning to  */).clone(), v_text.clone()], &[("flags", V::Int(2))])?;
    v_first = rt::method(&rt::lower(&rt::index(&rt::split(&v_text)?, &V::Int(0))?)?, "strip", &[rt::k(K + 43 /* ,.;: */).clone()], &[])?;
    if rt::contains(&rt::g(n::G_PLAN_VERBS), &v_first)? {
        v_phrase = self::_mid(&[self::you(&[v_text.clone()])?])?;
        return Ok(rt::method(&rt::add(&rt::add(rt::k(K + 62 /* You're  */), &rt::lower(&rt::slice(&v_phrase, &V::None, &V::Int(1), &V::None)?)?)?, &rt::slice(&v_phrase, &V::Int(1), &V::None, &V::None)?)?, "rstrip", &[rt::k(K + 59 /*  . */).clone()], &[])?);
    }
    if (rt::contains(&rt::g(n::G_PLAN_OPENS), &v_first)? || rt::truthy(&rt::method(&rt::g(n::G_JOINED_SUBJECT), "match", &[v_text.clone()], &[])?)) {
        v_said = rt::b(B::re_sub, &[rt::k(K + 63 /* \\b(?:im|ive|ill)\\b */).clone(), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["m"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
        let _depth = rt::enter()?;
        let mut v_m = a[0].clone();
        Ok(rt::add(rt::k(K + 64 /* i' */), &rt::slice(&rt::method(&v_m, "group", &[V::Int(0)], &[])?, &V::Int(1), &V::None, &V::None)?)?)
}) }, v_text.clone()], &[("flags", V::Int(2))])?;
        v_said = rt::b(B::re_sub, &[rt::k(K + 65 /* \\bwere\\b */).clone(), rt::k(K + 66 /* we're */).clone(), v_said.clone()], &[("flags", V::Int(2))])?;
        v_said = rt::b(B::re_sub, &[rt::k(K + 67 /* \\bweve\\b */).clone(), rt::k(K + 68 /* we've */).clone(), v_said.clone()], &[("flags", V::Int(2))])?;
        v_out = rt::method(&self::_mid(&[self::you(&[v_said.clone()])?])?, "rstrip", &[rt::k(K + 59 /*  . */).clone()], &[])?;
        return Ok(rt::add(&rt::method(&rt::slice(&v_out, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_out, &V::Int(1), &V::None, &V::None)?)?);
    }
    if (rt::truthy(&v_said_sentence) && rt::truthy(&v_theirs)) {
        return Ok(self::plan_sentence(&[v_said_sentence.clone(), V::None])?);
    }
    v_phrase = self::you(&[v_text.clone()])?;
    v_phrase = rt::add(&rt::lower(&rt::slice(&v_phrase, &V::None, &V::Int(1), &V::None)?)?, &rt::slice(&v_phrase, &V::Int(1), &V::None, &V::None)?)?;
    if (rt::truthy(&rt::method(&v_first, "endswith", &[rt::k(K + 44 /* ing */).clone()], &[])?) && rt::gt(&V::int(rt::len(&v_first)?), &V::Int(4))?) {
        return Ok(rt::method(&rt::add(rt::k(K + 62 /* You're  */), &v_phrase)?, "rstrip", &[rt::k(K + 59 /*  . */).clone()], &[])?);
    }
    if (rt::contains(&rt::g(n::G_DETERMINERS), &v_first)? || rt::contains(&rt::g(n::G_COUNTRIES), &v_first)? || rt::contains(&rt::g(n::G_NOT_PLACES), &v_first)? || (rt::contains(&self::_places(&[])?, &v_first)? && !rt::contains(&self::_not_places(&[])?, &v_first)?)) {
        return Ok(rt::method(&rt::add(rt::k(K + 69 /* You're planning  */), &v_phrase)?, "rstrip", &[rt::k(K + 59 /*  . */).clone()], &[])?);
    }
    if rt::truthy(&rt::method(&rt::lower(&v_phrase)?, "startswith", &[rt::k(K + 70 /* to  */).clone()], &[])?) {
        return Ok(rt::method(&rt::add(rt::k(K + 69 /* You're planning  */), &v_phrase)?, "rstrip", &[rt::k(K + 59 /*  . */).clone()], &[])?);
    }
    return Ok(rt::method(&rt::add(rt::k(K + 52 /* You're planning to  */), &v_phrase)?, "rstrip", &[rt::k(K + 59 /*  . */).clone()], &[])?);
}
static SIG__the_plan_said_back: rt::Sig = rt::Sig { name: "_the_plan_said_back", params: &["plan", "said_line"], positional: 2, vararg: false, kwarg: false };

/// A "You" that ends up in the middle of a sentence goes back to lower case: the only reason
/// it was capitalised is that it replaced an "I" ("how much should I put away").
pub fn _mid(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::b(B::re_sub, &[rt::k(K + 71 /* (?<=[\\s,])You\\b */).clone(), rt::k(K + 72 /* you */).clone(), v_text.clone()], &[])?);
}
static SIG__mid: rt::Sig = rt::Sig { name: "_mid", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Mark the "you" that is the bot in a line about the person's own doing.
pub fn _to_the_bot(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_head = V::Undef;
    let mut v_mark = V::Undef;
    v_words = rt::b(B::re_findall, &[rt::k(K + 4 /* [a-z']+ */).clone(), rt::lower(&v_text)?], &[])?;
    v_head = 'n196: {     for x197 in rt::iter(&v_words)? {
    let v_word = x197;
    if !rt::contains(&rt::g(n::G_SUBJECT_HEADS), &v_word)? { continue; }
    break 'n196 v_word.clone();
    }
rt::k(K + 3 /*  */).clone() };
    if !rt::contains(&rt::g(n::G_FIRST_PERSON_HEADS), &v_head)? {
        return Ok(v_text.clone());
    }
    v_mark = { static SIG: rt::Sig = rt::Sig { name: "mark", params: &["match"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_match = a[0].clone();
    let mut v_word = V::Undef;
    let mut v_after = V::Undef;
    let mut v_new = V::Undef;
    let mut v_marker = V::Undef;
    v_word = rt::method(&v_match, "group", &[V::Int(2)], &[])?;
    if !rt::contains(&rt::bit_or(&rt::g(n::G_SAYS_TO_A_PERSON), &rt::g(n::G_DONE_TO_A_PERSON))?, &rt::lower(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?)? {
        return Ok(rt::method(&v_match, "group", &[V::Int(0)], &[])?);
    }
    if rt::contains(rt::k(K + 73), &rt::lower(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?)? {
        v_after = rt::b(B::re_match, &[rt::k(K + 74 /* [\\s,]*([a-z']+) */).clone(), rt::slice(&rt::getattr(&v_match, "string")?, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?], &[])?;
        if (!rt::truthy(&v_after) || !rt::contains(rt::k(K + 75), &rt::lower(&rt::method(&v_after, "group", &[V::Int(1)], &[])?)?)?) {
            return Ok(rt::method(&v_match, "group", &[V::Int(0)], &[])?);
        }
    }
    v_new = if rt::eq_str(&rt::lower(&v_word)?, "your") { rt::k(K + 77 /* my */).clone() } else { rt::k(K + 78 /* me */).clone() };
    v_marker = if rt::eq_str(&v_new, "my") { rt::g(n::G__BOT_MY) } else { rt::g(n::G__BOT_ME) };
    return Ok(rt::add(&rt::add(&rt::method(&v_match, "group", &[V::Int(1)], &[])?, rt::k(K + 19 /*   */))?, &if rt::truthy(&rt::method(&rt::slice(&v_word, &V::None, &V::Int(1), &V::None)?, "isupper", &[], &[])?) { rt::method(&v_marker, "upper", &[], &[])? } else { v_marker.clone() })?);
}) };
    return Ok(rt::b(B::re_sub, &[rt::k(K + 79 /* \\b([a-z']+) +\\b(you|your)\\b */).clone(), v_mark.clone(), v_text.clone()], &[("flags", V::Int(2))])?);
}
static SIG__to_the_bot: rt::Sig = rt::Sig { name: "_to_the_bot", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The marked words go back to the bot's own person: "you will always be" -> "me".
pub fn _from_the_bot(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::method(&rt::method(&v_text, "replace", &[rt::g(n::G__BOT_ME), rt::k(K + 78 /* me */).clone()], &[])?, "replace", &[rt::g(n::G__BOT_MY), rt::k(K + 77 /* my */).clone()], &[])?);
}
static SIG__from_the_bot: rt::Sig = rt::Sig { name: "_from_the_bot", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn _places(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let r198: Result<(), rt::Exc> = 't198: {
        let _ = rt::tr!('t198, rt::import_from(crate::understanding::topics::ID, "PLACES"));
        Ok(())
    };
    if let Err(e198) = r198 {
        if e198.is(&[rt::Kind::ImportError]) {
            return Ok(rt::b(B::frozenset, &[], &[])?);
        } else
        {
        return Err(e198);
        }
    }
    return Ok(rt::g(crate::understanding::topics::n::G_PLACES));
}
static SIG__places: rt::Sig = rt::Sig { name: "_places", params: &[], positional: 0, vararg: false, kwarg: false };

pub fn _not_places(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let r199: Result<(), rt::Exc> = 't199: {
        let _ = rt::tr!('t199, rt::import_from(crate::understanding::topics::ID, "NOT_PLACES"));
        Ok(())
    };
    if let Err(e199) = r199 {
        if e199.is(&[rt::Kind::ImportError]) {
            return Ok(rt::b(B::frozenset, &[], &[])?);
        } else
        {
        return Err(e199);
        }
    }
    return Ok(rt::g(crate::understanding::topics::n::G_NOT_PLACES));
}
static SIG__not_places: rt::Sig = rt::Sig { name: "_not_places", params: &[], positional: 0, vararg: false, kwarg: false };

/// `repair` over the parts of the line that are the person's own words, quotes left alone.
pub fn _outside_quotes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_repair = a[1].clone();
    let mut v_out = V::Undef;
    let mut v_last = V::Undef;
    let mut v_found = V::Undef;
    if (!rt::truthy(&v_text) || !rt::truthy(&rt::method(&rt::g(n::G_QUOTED), "search", &[v_text.clone()], &[])?)) {
        return Ok(rt::call(&v_repair.clone(), &[v_text.clone()], &[])?);
    }
    let p200_0 = V::list(vec![]);
    let p200_1 = V::Int(0);
    v_out = p200_0;
    v_last = p200_1;
    'l202: for x201 in rt::iter(&rt::method(&rt::g(n::G_QUOTED), "finditer", &[v_text.clone()], &[])?)? {
        v_found = x201;
        let _ = rt::method(&v_out, "append", &[rt::call(&v_repair.clone(), &[rt::slice(&v_text, &v_last, &rt::method(&v_found, "start", &[], &[])?, &V::None)?], &[])?], &[])?;
        let _ = rt::method(&v_out, "append", &[rt::method(&v_found, "group", &[V::Int(0)], &[])?], &[])?;
        v_last = rt::method(&v_found, "end", &[], &[])?;
    }
    let _ = rt::method(&v_out, "append", &[rt::call(&v_repair.clone(), &[rt::slice(&v_text, &v_last, &V::None, &V::None)?], &[])?], &[])?;
    return Ok(rt::method(rt::k(K + 3 /*  */), "join", &[v_out.clone()], &[])?);
}
static SIG__outside_quotes: rt::Sig = rt::Sig { name: "_outside_quotes", params: &["text", "repair"], positional: 2, vararg: false, kwarg: false };

/// The person's words with the apostrophes they left out put back: "shes 72" -> "she's 72".
///
/// Only the store's own sentence is written this way; a line handed back in quotation marks is
/// their words as they typed them, and is left alone.
pub fn without_the_apostrophe(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let v_put_back = rt::cell(V::Undef);
    if !rt::truthy(&v_text) {
        return Ok(v_text.clone());
    }
    v_put_back.set({ static SIG: rt::Sig = rt::Sig { name: "put_back", params: &["match"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_match = a[0].clone();
    let mut v_word = V::Undef;
    let mut v_other = V::Undef;
    v_word = rt::method(&v_match, "group", &[V::Int(0)], &[])?;
    v_other = rt::method(&rt::g(n::G_APOSTROPHE), "get", &[rt::lower(&v_word)?, v_word.clone()], &[])?;
    return Ok(if rt::truthy(&rt::method(&rt::slice(&v_word, &V::None, &V::Int(1), &V::None)?, "isupper", &[], &[])?) { rt::add(&rt::method(&rt::slice(&v_other, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_other, &V::Int(1), &V::None, &V::None)?)? } else { v_other.clone() });
}) });
    return Ok(self::_outside_quotes(&[v_text.clone(), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["part"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_put_back = v_put_back.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_part = a[0].clone();
    Ok(rt::method(&rt::g(n::G_APOSTROPHE_WORD), "sub", &[rt::bound(&v_put_back.get(), "put_back")?, v_part.clone()], &[])?)
}) }])?);
}
static SIG_without_the_apostrophe: rt::Sig = rt::Sig { name: "without_the_apostrophe", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The "s" of a relation with something after it becomes the possessive it means: "my
/// mums birthday" -> "my mum's birthday", and "my daughters school" -> "my daughter's school".
///
/// Only a relation the store knows, and only when the word after it is a thing it could own:
/// "my sisters are coming" is two people, not a possessive, and neither is "seeing my sisters
/// tomorrow".
pub fn _the_relation_possessive(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_own = V::Undef;
    v_own = { static SIG: rt::Sig = rt::Sig { name: "own", params: &["match"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_text = v_text.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_match = a[0].clone();
    let mut v_whole = V::Undef;
    let mut v_relation = V::Undef;
    let mut v_thing = V::Undef;
    let p203_0 = rt::method(&v_match, "group", &[V::Int(0)], &[])?;
    let p203_1 = rt::method(&v_match, "group", &[V::Int(2)], &[])?;
    let p203_2 = rt::method(&v_match, "group", &[V::Int(3)], &[])?;
    v_whole = p203_0;
    v_relation = p203_1;
    v_thing = p203_2;
    if (!rt::contains(&rt::g(crate::memory::facts::n::G_RELATIONS), &rt::lower(&rt::slice(&v_relation, &V::None, &V::Int(-1), &V::None)?)?)? || rt::contains(&rt::g(n::G_NOT_OWNED), &rt::lower(&v_thing)?)?) {
        return Ok(v_whole.clone());
    }
    if (rt::contains(&rt::g(n::G_WHEN_OR_WHERE), &rt::lower(&v_thing)?)? && rt::truthy(&self::_with_somebody(&[v_text.clone(), rt::method(&v_match, "start", &[], &[])?])?)) {
        return Ok(v_whole.clone());
    }
    return Ok(rt::add(&rt::add(&rt::add(&rt::add(&rt::method(&v_match, "group", &[V::Int(1)], &[])?, rt::k(K + 19 /*   */))?, &rt::slice(&v_relation, &V::None, &V::Int(-1), &V::None)?)?, rt::k(K + 80 /* 's  */))?, &v_thing)?);
}) };
    return Ok(rt::b(B::re_sub, &[rt::k(K + 81 /* \\b((?:[Mm]y|[Oo]ur)) ([a-z]+s) ([A-Za-z0-9']+) */).clone(), v_own.clone(), v_text.clone()], &[])?);
}
static SIG__the_relation_possessive: rt::Sig = rt::Sig { name: "_the_relation_possessive", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The possessive a relation means when its determiner is not in the phrase: "sons parents
/// evening" -> "son's parents evening".
///
/// The store keeps a plan as the thing itself, and the "my" that said whose it is stays with
/// the line: "my sons parents evening is on thursday" is kept as "sons parents evening on
/// thursday". Said back whole it is the line that says it ("your son's parents evening is on
/// Thursday"), but a plan said back as a thing of theirs has only its own words to stand on,
/// and "your sons parents evening" reads as a typo.
///
/// The same guards as the determiner's version: a relation the store knows, a thing it could
/// own after it, so "sons are coming" and "sons tonight" keep their plural.
pub fn _the_possessive_a_relation_means(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_relation = V::Undef;
    let mut v_owned = V::Undef;
    v_match = rt::b(B::re_match, &[rt::k(K + 82 /* ([A-Za-z]+s)\\s+([A-Za-z0-9']+) */).clone(), rt::strip(&rt::str(&{ let o204 = v_phrase.clone(); if rt::truthy(&o204) { o204 } else { rt::k(K + 3 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(v_phrase.clone());
    }
    let p205_0 = rt::method(&v_match, "group", &[V::Int(1)], &[])?;
    let p205_1 = rt::method(&v_match, "group", &[V::Int(2)], &[])?;
    v_relation = p205_0;
    v_owned = p205_1;
    if (!rt::contains(&rt::g(crate::memory::facts::n::G_RELATIONS), &rt::lower(&rt::slice(&v_relation, &V::None, &V::Int(-1), &V::None)?)?)? || rt::contains(&rt::g(n::G_NOT_OWNED), &rt::lower(&v_owned)?)?) {
        return Ok(v_phrase.clone());
    }
    if rt::contains(&rt::g(n::G_WHEN_OR_WHERE), &rt::lower(&v_owned)?)? {
        return Ok(v_phrase.clone());
    }
    return Ok(rt::add(&rt::add(&rt::slice(&v_relation, &V::None, &V::Int(-1), &V::None)?, rt::k(K + 80 /* 's  */))?, &rt::method(&rt::slice(&rt::strip(&v_phrase)?, &V::int(rt::len(&v_relation)?), &V::None, &V::None)?, "lstrip", &[], &[])?)?);
}
static SIG__the_possessive_a_relation_means: rt::Sig = rt::Sig { name: "_the_possessive_a_relation_means", params: &["phrase"], positional: 1, vararg: false, kwarg: false };

/// True when the relation is somebody the line says they are with or going to see.
///
/// The verb of being with somebody has to stand next to the relation: "seeing my sisters
/// tomorrow", "text my sisters later". A "to" in between names the place they are going to, and
/// a place is somebody's ("off to my brother's tonight"), so the possessive is right there.
pub fn _with_somebody(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_start = a[1].clone();
    let mut v_before = V::Undef;
    v_before = rt::split(&rt::method(&rt::slice(&v_text, &V::None, &v_start, &V::None)?, "rstrip", &[], &[])?)?;
    return Ok(V::Bool((rt::truthy(&v_before) && rt::contains(&rt::g(n::G_WITH_SOMEBODY), &rt::lower(&rt::index(&v_before, &V::Int(-1))?)?)?)));
}
static SIG__with_somebody: rt::Sig = rt::Sig { name: "_with_somebody", params: &["text", "start"], positional: 2, vararg: false, kwarg: false };

/// A fact in the user's own words, reworded to say it back to them: "my daughter's
/// birthday" -> "your daughter's birthday". A quotation in the line is somebody else's words
/// and is left as it was said; outside one, the "s" a relation was typed with becomes the
/// possessive it means ("your mums birthday" -> "your mum's birthday").
pub fn you(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(self::_outside_quotes(&[v_text.clone(), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["part"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_part = a[0].clone();
    Ok(self::_flip_to_the_second_person(&[self::_the_relation_possessive(&[v_part.clone()])?])?)
}) }])?);
}
static SIG_you: rt::Sig = rt::Sig { name: "you", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// `you`'s reading, over one stretch of the line: the first person becomes the second.
pub fn _flip_to_the_second_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_swaps = V::Undef;
    let mut v_swap = V::Undef;
    let mut v_words = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_said_me = V::Undef;
    let v_owns = rt::cell(V::Undef);
    let mut v_seen = V::Undef;
    let mut v_yours = V::Undef;
    v_swaps = { let mut d206 = rt::Dict::default();
rt::dict_put(&mut d206, rt::k(K + 83 /* i'm */).clone(), rt::k(K + 84 /* you're */).clone())?;
rt::dict_put(&mut d206, rt::k(K + 85 /* i am */).clone(), rt::k(K + 86 /* you are */).clone())?;
rt::dict_put(&mut d206, rt::k(K + 87 /* i've */).clone(), rt::k(K + 88 /* you've */).clone())?;
rt::dict_put(&mut d206, rt::k(K + 89 /* i have */).clone(), rt::k(K + 90 /* you have */).clone())?;
rt::dict_put(&mut d206, rt::k(K + 91 /* i'll */).clone(), rt::k(K + 92 /* you'll */).clone())?;
rt::dict_put(&mut d206, rt::k(K + 93 /* we'll */).clone(), rt::k(K + 92 /* you'll */).clone())?;
rt::dict_put(&mut d206, rt::k(K + 94 /* im */).clone(), rt::k(K + 84 /* you're */).clone())?;
rt::dict_put(&mut d206, rt::k(K + 95 /* ive */).clone(), rt::k(K + 88 /* you've */).clone())?;
rt::dict_put(&mut d206, rt::k(K + 96 /* i was not */).clone(), rt::k(K + 97 /* you were not */).clone())?;
rt::dict_put(&mut d206, rt::k(K + 98 /* i wasn't */).clone(), rt::k(K + 99 /* you weren't */).clone())?;
rt::dict_put(&mut d206, rt::k(K + 100 /* i wasnt */).clone(), rt::k(K + 99 /* you weren't */).clone())?;
rt::dict_put(&mut d206, rt::k(K + 101 /* i was */).clone(), rt::k(K + 102 /* you were */).clone())?;
rt::dict_put(&mut d206, rt::k(K + 103 /* i were */).clone(), rt::k(K + 102 /* you were */).clone())?;
rt::dict_put(&mut d206, rt::k(K + 104 /* we was */).clone(), rt::k(K + 102 /* you were */).clone())?;
rt::dict_put(&mut d206, rt::k(K + 105 /* we wasnt */).clone(), rt::k(K + 99 /* you weren't */).clone())?;
rt::dict_put(&mut d206, rt::k(K + 77 /* my */).clone(), rt::k(K + 76 /* your */).clone())?;
rt::dict_put(&mut d206, rt::k(K + 106 /* mine */).clone(), rt::k(K + 107 /* yours */).clone())?;
rt::dict_put(&mut d206, rt::k(K + 108 /* myself */).clone(), rt::k(K + 109 /* yourself */).clone())?;
rt::dict_put(&mut d206, rt::k(K + 78 /* me */).clone(), rt::k(K + 72 /* you */).clone())?;
rt::dict_put(&mut d206, rt::k(K + 110 /* we */).clone(), rt::k(K + 72 /* you */).clone())?;
rt::dict_put(&mut d206, rt::k(K + 111 /* our */).clone(), rt::k(K + 76 /* your */).clone())?;
rt::dict_put(&mut d206, rt::k(K + 112 /* ourselves */).clone(), rt::k(K + 113 /* yourselves */).clone())?;
rt::dict_put(&mut d206, rt::k(K + 114 /* us */).clone(), rt::k(K + 72 /* you */).clone())?;
rt::dict_put(&mut d206, rt::k(K + 115 /* i */).clone(), rt::k(K + 72 /* you */).clone())?;
V::dict(d206) };
    v_swap = { static SIG: rt::Sig = rt::Sig { name: "swap", params: &["match"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_swaps = v_swaps.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_match = a[0].clone();
    let mut v_word = V::Undef;
    let mut v_other = V::Undef;
    v_word = rt::method(&v_match, "group", &[V::Int(0)], &[])?;
    v_other = rt::method(&v_swaps, "get", &[rt::lower(&v_word)?, v_word.clone()], &[])?;
    return Ok(if rt::truthy(&rt::method(&rt::slice(&v_word, &V::None, &V::Int(1), &V::None)?, "isupper", &[], &[])?) { rt::add(&rt::method(&rt::slice(&v_other, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_other, &V::Int(1), &V::None, &V::None)?)? } else { v_other.clone() });
}) };
    v_text = self::_the_relation_possessive(&[v_text.clone()])?;
    v_text = self::_to_the_bot(&[v_text.clone()])?;
    v_words = rt::b(B::re_findall, &[rt::k(K + 4 /* [a-z']+ */).clone(), rt::lower(&v_text)?], &[])?;
    v_mine = crate::understanding::normalize::possessive_me(&[v_words.clone()])?;
    v_said_me = V::list({ let mut l207: Vec<V> = Vec::new();
    for x208 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
    let u209 = rt::unpack(&x208, 2)?;
    let v_index = u209[0].clone();
    let v_word = u209[1].clone();
    if !rt::eq_str(&v_word, "me") { continue; }
    l207.push(v_index.clone());
    }
l207 });
    v_owns.set(V::set({ let mut t210 = rt::Set::default();
    for x211 in rt::iter(&rt::b(B::enumerate, &[v_said_me.clone()], &[])?)? {
    let u212 = rt::unpack(&x211, 2)?;
    let v_place = u212[0].clone();
    let v_index = u212[1].clone();
    if !(rt::lt(&v_index, &V::int(rt::len(&v_mine)?))? && rt::eq_str(&rt::index(&v_mine, &v_index)?, "my")) { continue; }
    let y210 = v_place.clone();
    rt::set_put(&mut t210, y210)?;
    }
t210 }));
    let mut y213 = v_owns.get();
    let z213 = V::set({ let mut t214 = rt::Set::default();
    for x215 in rt::iter(&rt::b(B::enumerate, &[rt::b(B::re_finditer, &[rt::k(K + 116 /* \\bme\\b */).clone(), v_text.clone(), V::Int(2)], &[])?], &[])?)? {
    let u216 = rt::unpack(&x215, 2)?;
    let v_place = u216[0].clone();
    let v_found = u216[1].clone();
    if !rt::truthy(&rt::b(B::re_match, &[rt::k(K + 117 /* \\s*, */).clone(), rt::slice(&v_text, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?], &[])?) { continue; }
    let y214 = v_place.clone();
    rt::set_put(&mut t214, y214)?;
    }
t214 });
    rt::isub(&mut y213, &z213)?;
    v_owns.set(y213);
    if rt::truthy(&v_owns.get()) {
        v_seen = V::list(vec![V::Int(-1)]);
        v_yours = { static SIG: rt::Sig = rt::Sig { name: "yours", params: &["match"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_owns = v_owns.clone(); let v_seen = v_seen.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
        let _depth = rt::enter()?;
        let mut v_match = a[0].clone();
        let mut v_word = V::Undef;
        let mut y217 = rt::index(&v_seen, &V::Int(0))?;
        let z217 = V::Int(1);
        rt::iadd(&mut y217, &z217)?;
        let w218 = y217;
        rt::set_index(&v_seen, &V::Int(0), w218)?;
        v_word = rt::method(&v_match, "group", &[V::Int(0)], &[])?;
        if rt::contains(&rt::bound(&v_owns.get(), "owns")?, &rt::index(&v_seen, &V::Int(0))?)? {
            return Ok(if rt::truthy(&rt::method(&rt::slice(&v_word, &V::None, &V::Int(1), &V::None)?, "isupper", &[], &[])?) { rt::k(K + 118 /* Your */).clone() } else { rt::k(K + 76 /* your */).clone() });
        }
        return Ok(v_word.clone());
}) };
        v_text = rt::b(B::re_sub, &[rt::k(K + 116 /* \\bme\\b */).clone(), v_yours.clone(), v_text.clone()], &[("flags", V::Int(2))])?;
    }
    v_text = rt::b(B::re_sub, &[rt::k(K + 119).clone(), v_swap.clone(), v_text.clone()], &[("flags", V::Int(2))])?;
    return Ok(self::without_the_apostrophe(&[self::_from_the_bot(&[v_text.clone()])?])?);
}
static SIG__flip_to_the_second_person: rt::Sig = rt::Sig { name: "_flip_to_the_second_person", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The statement half of a line, or "" when the line is a question.
pub fn _statement(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_words = V::Undef;
    let mut v_cut = V::Undef;
    v_line = rt::method(&rt::method(rt::k(K + 19 /*   */), "join", &[rt::split(&rt::str(&{ let o219 = v_text.clone(); if rt::truthy(&o219) { o219 } else { rt::k(K + 3 /*  */).clone() } }))?], &[])?, "strip", &[rt::k(K + 49 /*  .!?, */).clone()], &[])?;
    v_words = rt::split(&v_line)?;
    if (rt::truthy(&v_words) && rt::contains(&rt::g(n::G_ASK_WORDS), &rt::method(&rt::lower(&rt::index(&v_words, &V::Int(0))?)?, "strip", &[rt::k(K + 43 /* ,.;: */).clone()], &[])?)? && !rt::truthy(&rt::method(&rt::g(n::G_WERE_DOING), "match", &[v_line.clone()], &[])?)) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_cut = rt::method(&rt::g(n::G_ASK_TAIL), "search", &[v_line.clone()], &[])?;
    if rt::truthy(&v_cut) {
        v_line = rt::slice(&v_line, &V::None, &rt::method(&v_cut, "start", &[], &[])?, &V::None)?;
    }
    return Ok(rt::method(&v_line, "strip", &[rt::k(K + 120 /*  .,!? */).clone()], &[])?);
}
static SIG__statement: rt::Sig = rt::Sig { name: "_statement", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The line the person said that a plan came from, if it names that plan.
///
/// "we're going to spain in july" keeps the plan "Spain in july", and the phrase alone cannot
/// say who is going or that anybody is: the sentence it came from can. Only the statement part
/// of that line is a plan said back, so a question hanging off it is cut away.
pub fn plan_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_plan = a[1].clone();
    let mut v_wanted = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_said_line = V::Undef;
    v_wanted = rt::method(rt::k(K + 19 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o220 = v_plan.clone(); if rt::truthy(&o220) { o220 } else { rt::k(K + 3 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_wanted) {
        return Ok(V::None);
    }
    'l222: for x221 in rt::iter(&rt::b(B::reversed, &[self::log(&[v_memory.clone()])?], &[])?)? {
        v_entry = x221;
        if !rt::contains(rt::k(K + 21), &rt::get(&v_entry, rt::k(K + 9 /* key */))?)? {
            continue 'l222;
        }
        if !rt::eq(&rt::method(rt::k(K + 19 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o223 = rt::get(&v_entry, rt::k(K + 11 /* value */))?; if rt::truthy(&o223) { o223 } else { rt::k(K + 3 /*  */).clone() } }))?)?], &[])?, &v_wanted) {
            continue 'l222;
        }
        v_said_line = self::_statement(&[rt::get(&v_entry, rt::k(K + 14 /* text */))?])?;
        if rt::truthy(&v_said_line) {
            return Ok(v_said_line.clone());
        }
    }
    return Ok(V::None);
}
static SIG_plan_line: rt::Sig = rt::Sig { name: "plan_line", params: &["memory", "plan"], positional: 2, vararg: false, kwarg: false };

/// The first value the user gave for a fact key, as (value, turn) or (None, None).
pub fn said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_key = a[1].clone();
    let mut v_entry = V::Undef;
    'l225: for x224 in rt::iter(&self::log(&[v_memory.clone()])?)? {
        v_entry = x224;
        if rt::eq(&rt::get(&v_entry, rt::k(K + 9 /* key */))?, &v_key) {
            return Ok(V::tuple(vec![rt::get(&v_entry, rt::k(K + 11 /* value */))?, rt::get(&v_entry, rt::k(K + 12 /* turn */))?]));
        }
    }
    return Ok(rt::k(K + 121).clone());
}
static SIG_said: rt::Sig = rt::Sig { name: "said", params: &["memory", "key"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_VERB_FORMS, rt::import_from(crate::understanding::kinds::ID, "VERB_FORMS")?);
    rt::gset(n::G_VERBISH, rt::import_from(crate::understanding::kinds::ID, "VERBISH")?);
    rt::gset(n::G_TIME_WORDS, rt::import_from(crate::understanding::normalize::ID, "TIME_WORDS")?);
    rt::gset(n::G_possessive_me, rt::import_from(crate::understanding::normalize::ID, "possessive_me")?);
    rt::gset(n::G_facts, rt::import_from(crate::memory::ID, "facts")?);
    rt::gset(n::G_resize, rt::import_from(crate::memory::ID, "resize")?);
    rt::gset(n::G_topics, rt::import_from(crate::memory::ID, "topics")?);
    rt::gset(n::G_without_filler, rt::import_from(crate::memory::filler::ID, "without_filler")?);
    rt::gset(n::G_COUNTRIES, rt::import_from(crate::memory::facts::ID, "COUNTRIES")?);
    rt::gset(n::G_DETERMINERS, rt::import_from(crate::memory::facts::ID, "DETERMINERS")?);
    rt::gset(n::G_NOT_PLACES, rt::import_from(crate::memory::facts::ID, "NOT_PLACES")?);
    rt::gset(n::G_MONTHS, rt::import_from(crate::memory::facts::ID, "MONTHS")?);
    rt::gset(n::G_PREPOSITIONS, rt::import_from(crate::memory::facts::ID, "PREPOSITIONS")?);
    rt::gset(n::G_PERSON_TROUBLE, rt::import_from(crate::memory::topics::ID, "PERSON_TROUBLE")?);
    rt::gset(n::G_trouble, rt::import_from(crate::memory::topics::ID, "trouble")?);
    rt::gset(n::G_KIND_ASK, rt::import_from(crate::memory::topics::ID, "KIND_ASK")?);
    rt::gset(n::G_WHO_SAID, rt::import_from(crate::memory::topics::ID, "WHO_SAID")?);
    rt::gset(n::G_a_detail_of_the_thing_we_hold, rt::import_from(crate::memory::topics::ID, "a_detail_of_the_thing_we_hold")?);
    rt::gset(n::G_about, rt::import_from(crate::memory::topics::ID, "about")?);
    rt::gset(n::G_action, rt::import_from(crate::memory::topics::ID, "action")?);
    rt::gset(n::G_already_said, rt::import_from(crate::memory::topics::ID, "already_said")?);
    rt::gset(n::G_answer_in_hand, rt::import_from(crate::memory::topics::ID, "answer_in_hand")?);
    rt::gset(n::G_asks_only, rt::import_from(crate::memory::topics::ID, "asks_only")?);
    rt::gset(n::G_bare_question, rt::import_from(crate::memory::topics::ID, "bare_question")?);
    rt::gset(n::G_content, rt::import_from(crate::memory::topics::ID, "content")?);
    rt::gset(n::G_context, rt::import_from(crate::memory::topics::ID, "context")?);
    rt::gset(n::G_current, rt::import_from(crate::memory::topics::ID, "current")?);
    rt::gset(n::G_entry_answer, rt::import_from(crate::memory::topics::ID, "entry_answer")?);
    rt::gset(n::G_expand, rt::import_from(crate::memory::topics::ID, "expand")?);
    rt::gset(n::G_forms, rt::import_from(crate::memory::topics::ID, "forms")?);
    rt::gset(n::G_followup_reading, rt::import_from(crate::memory::topics::ID, "followup_reading")?);
    rt::gset(n::G_gist, rt::import_from(crate::memory::topics::ID, "gist")?);
    rt::gset(n::G_has_time, rt::import_from(crate::memory::topics::ID, "has_time")?);
    rt::gset(n::G_introduction_question, rt::import_from(crate::memory::topics::ID, "introduction_question")?);
    rt::gset(n::G_is_follow_up, rt::import_from(crate::memory::topics::ID, "is_follow_up")?);
    rt::gset(n::G_key_subject, rt::import_from(crate::memory::topics::ID, "key_subject")?);
    rt::gset(n::G_keywords, rt::import_from(crate::memory::topics::ID, "keywords")?);
    rt::gset(n::G_left_for_a_blank, rt::import_from(crate::memory::topics::ID, "left_for_a_blank")?);
    rt::gset(n::G_meal_follow_up, rt::import_from(crate::memory::topics::ID, "meal_follow_up")?);
    rt::gset(n::G_note, rt::import_from(crate::memory::topics::ID, "note")?);
    rt::gset(n::G_person, rt::import_from(crate::memory::topics::ID, "person")?);
    rt::gset(n::G_person_named, rt::import_from(crate::memory::topics::ID, "person_named")?);
    rt::gset(n::G_remember_answer, rt::import_from(crate::memory::topics::ID, "remember_answer")?);
    rt::gset(n::G_resumed, rt::import_from(crate::memory::topics::ID, "resumed")?);
    rt::gset(n::G_return_target, rt::import_from(crate::memory::topics::ID, "return_target")?);
    rt::gset(n::G_said_again, rt::import_from(crate::memory::topics::ID, "said_again")?);
    rt::gset(n::G_answer_about, rt::import_from(crate::memory::topics::ID, "answer_about")?);
    rt::gset(n::G_answers_about_another_creature, rt::import_from(crate::memory::topics::ID, "answers_about_another_creature")?);
    rt::gset(n::G_same_as_before, rt::import_from(crate::memory::topics::ID, "same_as_before")?);
    rt::gset(n::G_sized_reply, rt::import_from(crate::memory::topics::ID, "sized_reply")?);
    rt::gset(n::G_stem, rt::import_from(crate::memory::topics::ID, "stem")?);
    rt::gset(n::G_subject, rt::import_from(crate::memory::topics::ID, "subject")?);
    rt::gset(n::G_the_animal_the_subject_is, rt::import_from(crate::memory::topics::ID, "the_animal_the_subject_is")?);
    rt::gset(n::G_the_ask_about_the_thing_it_points_at, rt::import_from(crate::memory::topics::ID, "the_ask_about_the_thing_it_points_at")?);
    rt::gset(n::G_the_thing_a_detail_belongs_to, rt::import_from(crate::memory::topics::ID, "the_thing_a_detail_belongs_to")?);
    rt::gset(n::G_the_step_back_takes_its_words_back, rt::import_from(crate::memory::topics::ID, "the_step_back_takes_its_words_back")?);
    rt::gset(n::G_the_thing_it_is, rt::import_from(crate::memory::topics::ID, "the_thing_it_is")?);
    rt::gset(n::G_topic_text, rt::import_from(crate::memory::topics::ID, "topic_text")?);
    rt::gset(n::G_written_out, rt::import_from(crate::memory::topics::ID, "written_out")?);
    rt::gset(n::G_LIST_FACTS, rt::k(K + 122).clone());
    rt::gset(n::G_PETS_KEPT, V::Int(12));
    rt::gset(n::G_user, rt::def(&SIG_user, vec![], self::user));
    rt::gset(n::G_log, rt::def(&SIG_log, vec![], self::log));
    rt::gset(n::G_others, rt::def(&SIG_others, vec![], self::others));
    rt::gset(n::G_ANOTHER_ONE, rt::b(B::frozenset, &[rt::split(rt::k(K + 123))?], &[])?);
    rt::gset(n::G__said_another, rt::def(&SIG__said_another, vec![], self::_said_another));
    rt::gset(n::G__another_of_them, rt::def(&SIG__another_of_them, vec![], self::_another_of_them));
    rt::gset(n::G_remember_other, rt::def(&SIG_remember_other, vec![V::Undef, V::Undef, rt::k(K + 3 /*  */).clone()], self::remember_other));
    rt::gset(n::G__fold_into, rt::def(&SIG__fold_into, vec![V::Undef, V::Undef, V::Undef, rt::k(K + 3 /*  */).clone()], self::_fold_into));
    rt::gset(n::G_COUNT_HEAD, rt::pattern(rt::k(K + 124), &V::Int(2))?);
    rt::gset(n::G_QUESTION_OPEN, rt::pattern(rt::k(K + 125), &V::Int(2))?);
    rt::gset(n::G_reads_as_a_plan, rt::def(&SIG_reads_as_a_plan, vec![V::Undef, rt::k(K + 3 /*  */).clone()], self::reads_as_a_plan));
    rt::gset(n::G_WHEN_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 126))?], &[])?);
    rt::gset(n::G__the_thing_the_plan_is, rt::def(&SIG__the_thing_the_plan_is, vec![], self::_the_thing_the_plan_is));
    rt::gset(n::G_remember, rt::def(&SIG_remember, vec![V::Undef, V::Undef, V::Undef, rt::k(K + 3 /*  */).clone()], self::remember));
    rt::gset(n::G_forget, rt::def(&SIG_forget, vec![V::Undef, V::Undef, V::Undef, V::None], self::forget));
    rt::gset(n::G_there_is_a_chat, rt::def(&SIG_there_is_a_chat, vec![], self::there_is_a_chat));
    rt::gset(n::G_recent, rt::def(&SIG_recent, vec![V::Undef, V::Int(6)], self::recent));
    rt::gset(n::G_last_user, rt::def(&SIG_last_user, vec![V::Undef, V::Int(1)], self::last_user));
    rt::gset(n::G_last_bot, rt::def(&SIG_last_bot, vec![], self::last_bot));
    rt::gset(n::G_last_module, rt::def(&SIG_last_module, vec![], self::last_module));
    rt::gset(n::G_name, rt::def(&SIG_name, vec![], self::name));
    rt::gset(n::G_PLAN_OPENS, rt::b(B::frozenset, &[rt::split(rt::k(K + 127))?], &[])?);
    rt::gset(n::G_JOINED_SUBJECT, rt::pattern(rt::k(K + 128 /* ^(?:[a-z'\\u2019]+\\s+){0,3}and\\s+(?:i|me)\\b */), &V::Int(2))?);
    rt::gset(n::G_PLAN_VERBS, rt::b(B::frozenset, &[rt::split(rt::k(K + 129 /* planning going trying aiming hoping intending looking */))?], &[])?);
    rt::gset(n::G_APPOINTMENT_PLAN, rt::pattern(rt::k(K + 130), &V::Int(2))?);
    rt::gset(n::G_APPOINTMENT_DOING, rt::b(B::frozenset, &[rt::split(rt::k(K + 131))?], &[])?);
    rt::gset(n::G_APPOINTMENT_A_DETERMINER, rt::b(B::frozenset, &[rt::split(rt::k(K + 132))?], &[])?);
    rt::gset(n::G_APPOINTMENT_A_PERSON_VERB, rt::b(B::frozenset, &[rt::split(rt::k(K + 133))?], &[])?);
    rt::gset(n::G_APPOINTMENT_A_QUANTITY, rt::b(B::frozenset, &[rt::split(rt::k(K + 134))?], &[])?);
    rt::gset(n::G_APPOINTMENT_A_PLURAL, rt::pattern(rt::k(K + 135 /* ^[a-z]{3,}(?:s|es)$ */), &V::Int(0))?);
    rt::gset(n::G_APPOINTMENT_NOT_A_PLURAL, rt::k(K + 136).clone());
    rt::gset(n::G__takes_a_thing, rt::def(&SIG__takes_a_thing, vec![], self::_takes_a_thing));
    rt::gset(n::G__a_doing, rt::def(&SIG__a_doing, vec![], self::_a_doing));
    rt::gset(n::G__WEEKDAY_NAMES, rt::b(B::frozenset, &[rt::k(K + 137).clone()], &[])?);
    rt::gset(n::G__DATE_LEADS, rt::b(B::frozenset, &[rt::k(K + 138).clone()], &[])?);
    rt::gset(n::G__A_DAY_NUMBER, rt::pattern(rt::k(K + 139 /* ^\\d{1,2}(?:st|nd|rd|th)?$ */), &V::Int(0))?);
    rt::gset(n::G_named_days, rt::def(&SIG_named_days, vec![], self::named_days));
    rt::gset(n::G__a_name_at_the_front, rt::def(&SIG__a_name_at_the_front, vec![], self::_a_name_at_the_front));
    rt::gset(n::G_WHOSE_IT_IS, rt::b(B::frozenset, &[rt::k(K + 140).clone()], &[])?);
    rt::gset(n::G_A_THING_DOES_BARE, rt::b(B::frozenset, &[rt::split(rt::k(K + 141))?], &[])?);
    rt::gset(n::G_A_THING_DOES_S, rt::b(B::frozenset, &[rt::split(rt::k(K + 142))?], &[])?);
    rt::gset(n::G__a_plural, rt::def(&SIG__a_plural, vec![], self::_a_plural));
    rt::gset(n::G__has_its_own_verb, rt::def(&SIG__has_its_own_verb, vec![], self::_has_its_own_verb));
    rt::gset(n::G_appointment_sentence, rt::def(&SIG_appointment_sentence, vec![], self::appointment_sentence));
    rt::gset(n::G_JOURNEY_LINE, rt::pattern(rt::k(K + 143), &V::Int(2))?);
    rt::gset(n::G__a_journey_line, rt::def(&SIG__a_journey_line, vec![], self::_a_journey_line));
    rt::gset(n::G_plan_sentence, rt::def(&SIG_plan_sentence, vec![V::Undef, V::None], self::plan_sentence));
    rt::gset(n::G__the_plan_said_back, rt::def(&SIG__the_plan_said_back, vec![V::Undef, V::None], self::_the_plan_said_back));
    rt::gset(n::G__mid, rt::def(&SIG__mid, vec![], self::_mid));
    rt::gset(n::G_SAYS_TO_A_PERSON, rt::b(B::frozenset, &[rt::split(rt::k(K + 144))?], &[])?);
    rt::gset(n::G_DONE_TO_A_PERSON, rt::b(B::frozenset, &[rt::split(rt::k(K + 145))?], &[])?);
    rt::gset(n::G_SUBJECT_HEADS, rt::b(B::frozenset, &[rt::k(K + 146).clone()], &[])?);
    rt::gset(n::G_FIRST_PERSON_HEADS, rt::b(B::frozenset, &[rt::k(K + 147).clone()], &[])?);
    let p226_0 = rt::k(K + 148 /* \u{0}m */).clone();
    let p226_1 = rt::k(K + 149 /* \u{0}M */).clone();
    rt::gset(n::G__BOT_ME, p226_0);
    rt::gset(n::G__BOT_MY, p226_1);
    rt::gset(n::G__to_the_bot, rt::def(&SIG__to_the_bot, vec![], self::_to_the_bot));
    rt::gset(n::G__from_the_bot, rt::def(&SIG__from_the_bot, vec![], self::_from_the_bot));
    rt::gset(n::G__places, rt::def(&SIG__places, vec![], self::_places));
    rt::gset(n::G__not_places, rt::def(&SIG__not_places, vec![], self::_not_places));
    rt::gset(n::G_APOSTROPHE, rt::k(K + 150).clone());
    rt::gset(n::G_APOSTROPHE_WORD, rt::pattern(&rt::add(&rt::add(rt::k(K + 151 /* \\b( */), &rt::method(rt::k(K + 152 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_APOSTROPHE, "APOSTROPHE")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?)?, rt::k(K + 153 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G_QUOTED, rt::pattern(rt::k(K + 154 /* \"[^\"]*\"|\\u201c[^\\u201d]*\\u201d|(?<!\\w)'[^']*'(?!\\w) */), &V::Int(0))?);
    rt::gset(n::G__outside_quotes, rt::def(&SIG__outside_quotes, vec![], self::_outside_quotes));
    rt::gset(n::G_without_the_apostrophe, rt::def(&SIG_without_the_apostrophe, vec![], self::without_the_apostrophe));
    rt::gset(n::G_NOT_OWNED, rt::bit_or(&rt::bit_or(&rt::b(B::frozenset, &[rt::split(rt::k(K + 155 /* are were is was am and or but nor too either */))?], &[])?, &rt::g_checked(n::G_VERB_FORMS, "VERB_FORMS")?)?, &rt::g_checked(n::G_VERBISH, "VERBISH")?)?);
    rt::gset(n::G_WITH_SOMEBODY, rt::bit_or(&rt::b(B::frozenset, &[rt::split(rt::k(K + 156))?], &[])?, &rt::const_set(rt::k(K + 157), false))?);
    rt::gset(n::G_WHEN_OR_WHERE, rt::bit_or(&rt::bit_or(&rt::bit_or(&rt::g_checked(n::G_TIME_WORDS, "TIME_WORDS")?, &rt::g_checked(n::G_PREPOSITIONS, "PREPOSITIONS")?)?, &rt::g_checked(n::G_DETERMINERS, "DETERMINERS")?)?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 158))?], &[])?)?);
    rt::gset(n::G__the_relation_possessive, rt::def(&SIG__the_relation_possessive, vec![], self::_the_relation_possessive));
    rt::gset(n::G__the_possessive_a_relation_means, rt::def(&SIG__the_possessive_a_relation_means, vec![], self::_the_possessive_a_relation_means));
    rt::gset(n::G__with_somebody, rt::def(&SIG__with_somebody, vec![], self::_with_somebody));
    rt::gset(n::G_you, rt::def(&SIG_you, vec![], self::you));
    rt::gset(n::G__flip_to_the_second_person, rt::def(&SIG__flip_to_the_second_person, vec![], self::_flip_to_the_second_person));
    rt::gset(n::G_ASK_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 159))?], &[])?);
    rt::gset(n::G_ASK_TAIL, rt::pattern(&rt::add(&rt::add(rt::k(K + 160 /* ,\\s*(?:and\\s+)?(?: */), &rt::method(rt::k(K + 152 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_ASK_WORDS, "ASK_WORDS")?], &[])?], &[])?)?, rt::k(K + 153 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G_WERE_DOING, rt::pattern(rt::k(K + 161 /* we[r']?e?\\s+\\w+ing\\b|were\\s+\\w+ing\\b */), &V::Int(2))?);
    rt::gset(n::G__statement, rt::def(&SIG__statement, vec![], self::_statement));
    rt::gset(n::G_plan_line, rt::def(&SIG_plan_line, vec![], self::plan_line));
    rt::gset(n::G_said, rt::def(&SIG_said, vec![], self::said));
    rt::gset(n::G___all__, rt::k(K + 162).clone());
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
