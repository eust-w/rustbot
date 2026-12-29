//! Generated from `bot/memory/thread.py` by tools/py2rs.py.
//!
//! The thread of the conversation: what we are on, and how to say the user's earlier lines.
//!
//! The conversation lane owns this. A module that answers a question about the conversation
//! itself ("where were we?", "what did I just ask you?") needs two things that no other module
//! provides:
//!
//! * `subject(memory)`: the thing the last few turns were about, in a phrase the bot can name
//!   ("the birthday cake", "the chicken", "Lisbon"), read from the user's own lines.
//! * `restate(text)`: the user's earlier line said again inside a sentence, in their words and
//!   in grammar that fits ("can i make it the day before" -> "whether you can make it the day
//!   before"; "how long should i cook a 2kg chicken" -> "how long you should cook a 2kg
//!   chicken"). First person becomes second person, the question is embedded, nothing is
//!   invented.
//!
//! Both read `memory["turns"]` and the shared reading of each line (`bot.understanding`), so they
//! work for any topic and any wording. Nothing here writes to memory or answers a turn.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 388;
const K: u32 = 64130;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 30622;
    pub const G_understand: u32 = 30623;
    pub const G_NEGATIVE: u32 = 30624;
    pub const G_POSITIVE: u32 = 30625;
    pub const G_VERB_FORMS: u32 = 30626;
    pub const G_VERBISH: u32 = 30627;
    pub const G_IRREGULAR_PARTICIPLES: u32 = 30628;
    pub const G_PLACE_WORDS: u32 = 30629;
    pub const G_pick: u32 = 30630;
    pub const G_detail: u32 = 30631;
    pub const G__from_the_bot: u32 = 30632;
    pub const G__to_the_bot: u32 = 30633;
    pub const G_no_tone: u32 = 30634;
    pub const G_THIN: u32 = 30635;
    pub const G_CLOSINGS: u32 = 30636;
    pub const G_CLOSING_FILLER: u32 = 30637;
    pub const G_SIGNS_OFF: u32 = 30638;
    pub const G_WEAK: u32 = 30639;
    pub const G_NON_NOUN: u32 = 30640;
    pub const G_LEAD: u32 = 30641;
    pub const G_MODAL: u32 = 30642;
    pub const G_AUX: u32 = 30643;
    pub const G_WH: u32 = 30644;
    pub const G_PRONOUN: u32 = 30645;
    pub const G_SUBJECTISH: u32 = 30646;
    pub const G_FLIP: u32 = 30647;
    pub const G_PLACE_NAMES: u32 = 30648;
    pub const G_CALENDAR: u32 = 30649;
    pub const G_QUALITY: u32 = 30650;
    pub const G_CONTRACTIONS: u32 = 30651;
    pub const G__asks_about_the_bot: u32 = 30652;
    pub const G__asks_about_the_chat: u32 = 30653;
    pub const G__turns: u32 = 30654;
    pub const G_earlier_turn: u32 = 30655;
    pub const G__ONLY_THE_ARRIVAL: u32 = 30656;
    pub const G_only_the_arrival: u32 = 30657;
    pub const G_user_lines: u32 = 30658;
    pub const G_RECEIPT_WORDS: u32 = 30659;
    pub const G_RECEIPT_LONGEST: u32 = 30660;
    pub const G__is_a_receipt: u32 = 30661;
    pub const G__is_thin: u32 = 30662;
    pub const G_signs_off: u32 = 30663;
    pub const G_carries_subject: u32 = 30664;
    pub const G_thin: u32 = 30665;
    pub const G_POINTS_BACK: u32 = 30666;
    pub const G_points_back: u32 = 30667;
    pub const G_POINTING_WORD: u32 = 30668;
    pub const G_ASK_WORD: u32 = 30669;
    pub const G_ASK_VERB: u32 = 30670;
    pub const G_A_CHOICE: u32 = 30671;
    pub const G_points_at_a_word_alone: u32 = 30672;
    pub const G_WHAT_I_SAID: u32 = 30673;
    pub const G_asks_what_i_said: u32 = 30674;
    pub const G_nothing_said: u32 = 30675;
    pub const G__is_memory_line: u32 = 30676;
    pub const G__named_entities: u32 = 30677;
    pub const G__groups: u32 = 30678;
    pub const G_VERB_BEFORE: u32 = 30679;
    pub const G__is_the_verb: u32 = 30680;
    pub const G__verb_after_a_subject: u32 = 30681;
    pub const G__word_behind_prep: u32 = 30682;
    pub const G__behind_a_prep: u32 = 30683;
    pub const G__the_phrase_around: u32 = 30684;
    pub const G__phrase_for: u32 = 30685;
    pub const G__place_case: u32 = 30686;
    pub const G__same_spelling: u32 = 30687;
    pub const G_DETERMINERS: u32 = 30688;
    pub const G__qualifier: u32 = 30689;
    pub const G_about: u32 = 30690;
    pub const G_BARE_VERBS: u32 = 30691;
    pub const G_NUMBER_WORD_HEADS: u32 = 30692;
    pub const G__is_subject_phrase: u32 = 30693;
    pub const G__from_topics: u32 = 30694;
    pub const G_ASK_WORDS: u32 = 30695;
    pub const G__is_wh: u32 = 30696;
    pub const G__with_wh: u32 = 30697;
    pub const G__strip_lead: u32 = 30698;
    pub const G_ADDRESSEE: u32 = 30699;
    pub const G_SUBJECT_YOU: u32 = 30700;
    pub const G_LOST_SUBJECT: u32 = 30701;
    pub const G_DROPPED_SUBJECT: u32 = 30702;
    pub const G_SECOND_PERSON: u32 = 30703;
    pub const G__with_you: u32 = 30704;
    pub const G_FIRST_PERSON_AUX: u32 = 30705;
    pub const G__first_person_aux: u32 = 30706;
    pub const G__flip: u32 = 30707;
    pub const G_EXPAND: u32 = 30708;
    pub const G_your_words: u32 = 30709;
    pub const G__expand: u32 = 30710;
    pub const G__as_text: u32 = 30711;
    pub const G_PREDICATE: u32 = 30712;
    pub const G_PREP: u32 = 30713;
    pub const G_MEASURE: u32 = 30714;
    pub const G_ADVERB: u32 = 30715;
    pub const G__subjects_at: u32 = 30716;
    pub const G__np_end: u32 = 30717;
    pub const G__embed: u32 = 30718;
    pub const G_POSSESSIVE: u32 = 30719;
    pub const G_IS_NOT_POSSESSIVE: u32 = 30720;
    pub const G__keep_possessives: u32 = 30721;
    pub const G__truncated: u32 = 30722;
    pub const G_NUMBER: u32 = 30723;
    pub const G__numbers: u32 = 30724;
    pub const G_restate: u32 = 30725;
    pub const G_PAST: u32 = 30726;
    pub const G__past: u32 = 30727;
    pub const G__agree: u32 = 30728;
    pub const G_THIRD: u32 = 30729;
    pub const G__third: u32 = 30730;
    pub const G__conditional: u32 = 30731;
    pub const G__restore_case: u32 = 30732;
    pub const G__capital: u32 = 30733;
    pub const G_NOT_A_THING: u32 = 30734;
    pub const G_ON_THE_TABLE_TURNS: u32 = 30735;
    pub const G_ON_THE_TABLE_MISSES: u32 = 30736;
    pub const G_on_the_table: u32 = 30737;
    pub const G__said_in_the_chat: u32 = 30738;
    pub const G_COPULA: u32 = 30739;
    pub const G_STATE_FILLER: u32 = 30740;
    pub const G__said_as_a_state: u32 = 30741;
    pub const G_VERB_WORDS: u32 = 30742;
    pub const G_in_a_list: u32 = 30743;
    pub const G_topic_index: u32 = 30744;
    pub const G_last_ask: u32 = 30745;
    pub const G_DETAIL_OPENER: u32 = 30746;
    pub const G__only_a_detail: u32 = 30747;
    pub const G_last_said: u32 = 30748;
    pub const G_last_said_past_closings: u32 = 30749;
    pub const G_named: u32 = 30750;
    pub const G_CHECK_VERDICT: u32 = 30751;
    pub const G_VERDICT_SAID: u32 = 30752;
    pub const G_NO_FRAMES: u32 = 30753;
    pub const G_YES_FRAMES: u32 = 30754;
    pub const G_NO_USED: u32 = 30755;
    pub const G_YES_USED: u32 = 30756;
    pub const G_checking_the_verdict: u32 = 30757;
    pub const G_CHECK_A_FACT: u32 = 30758;
    pub const G_NO_FACT_SAID: u32 = 30759;
    pub const G_FACT_FRAMES: u32 = 30760;
    pub const G_NOT_A_FACT: u32 = 30761;
    pub const G_checking_a_fact: u32 = 30762;
    pub const G__fact_from: u32 = 30763;
    pub const G__a_frame_not_said: u32 = 30764;
    pub const G__next_frame: u32 = 30765;
    pub const G__first_clause: u32 = 30766;
    pub const G_WENT_ASK: u32 = 30767;
    pub const G_NOT_THE_THING: u32 = 30768;
    pub const G_NEVER_A_THING_THAT_WENT: u32 = 30769;
    pub const G__A_STATE_ITSELF: u32 = 30770;
    pub const G__A_NAME_FOR_IT: u32 = 30771;
    pub const G__A_DESCRIPTION: u32 = 30772;
    pub const G_HAPPENED: u32 = 30773;
    pub const G_HAD_IT: u32 = 30774;
    pub const G_IT_WAS: u32 = 30775;
    pub const G_THING_END: u32 = 30776;
    pub const G__A_THING_DONE: u32 = 30777;
    pub const G_THING_PARTICLE: u32 = 30778;
    pub const G_DONE_WORDS: u32 = 30779;
    pub const G__a_done_word: u32 = 30780;
    pub const G_WENT_FRAMES: u32 = 30781;
    pub const G_WENT_FRAMES_NO_THING: u32 = 30782;
    pub const G_WENT_AGAIN: u32 = 30783;
    pub const G_A_VERDICT: u32 = 30784;
    pub const G__WENT_WELL: u32 = 30785;
    pub const G_WENT_TOLD_WELL: u32 = 30786;
    pub const G_WENT_TOLD_BAD: u32 = 30787;
    pub const G__the_verdict_they_gave: u32 = 30788;
    pub const G__the_thing_they_had: u32 = 30789;
    pub const G_went: u32 = 30790;
    pub const G__asked_already: u32 = 30791;
}


/// True when the line asks about the bot itself rather than about something of their own.
///
/// "Are you a real person" is not a subject the chat was on, so it must not be named back as
/// one: on main the next "what did we talk about" answered "We were on the real person", a
/// phrase nobody said, cut out of a question about the bot. The reading is the understanding
/// engine's own (`about_bot`), so every shape of the question is covered rather than a list of
/// phrasings here: "are you a robot", "are you human", "do you sleep", "what model are you".
/// A line that asks about the bot and also says something of their own is not in this: the
/// reading only sets `about_bot` when the whole line is about the bot.
pub fn _asks_about_the_bot(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::get(&v_reading, rt::k(K + 0 /* about_bot */))?)));
}
static SIG__asks_about_the_bot: rt::Sig = rt::Sig { name: "_asks_about_the_bot", params: &["reading"], positional: 1, vararg: false, kwarg: false };

/// True when the store says this line is about the conversation, not about the world.
///
/// The store owns that test (`memory_store._about_this_chat`), so it is passed in rather than
/// copied: a second list of the same phrasings would drift. Without it the reading's own
/// `topic_own`/`kind` still catches most of these lines.
pub fn _asks_about_the_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_skip = a[2].clone();
    return Ok(V::Bool((rt::truthy(&v_skip) && rt::truthy(&rt::call(&v_skip.clone(), &[v_text.clone(), v_memory.clone()], &[])?))));
}
static SIG__asks_about_the_chat: rt::Sig = rt::Sig { name: "_asks_about_the_chat", params: &["text", "memory", "skip"], positional: 3, vararg: false, kwarg: false };

pub fn _turns(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 1 /* turns */))? } else { V::None };
    return Ok(if rt::isa(&v_turns, &[B::list]) { v_turns.clone() } else { V::list(vec![]) });
}
static SIG__turns: rt::Sig = rt::Sig { name: "_turns", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when there is an earlier turn for a reply to point back at.
///
/// One check, in one place, for every reply that refers back to something said before: a
/// point back at turns that never happened is the same fault wherever it appears - the first
/// reply answering "im back" with "What were we saying?", a receipt for a question nobody
/// asked, a nod at a feeling no one expressed. Modules ask this rather than each testing
/// `memory` their own way, so a new pool cannot reintroduce the fault by forgetting to.
pub fn earlier_turn(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    return Ok(V::Bool({ let mut r1 = false;
    'g1: for x2 in rt::iter(&self::_turns(&[v_memory.clone()])?)? {
    let v_turn = x2;
    if (rt::isa(&v_turn, &[B::dict]) && (rt::truthy(&rt::get(&v_turn, rt::k(K + 2 /* user */))?) || rt::truthy(&rt::get(&v_turn, rt::k(K + 3 /* reply */))?))) { r1 = true; break 'g1; }
    }
r1 }));
}
static SIG_earlier_turn: rt::Sig = rt::Sig { name: "earlier_turn", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the line says nothing but that the person is back.
///
/// A return carries no symptom, no subject and no question: "im back", "back again", "back
/// from work", "we are back home". A chat with a bad knee in it still read the word "back" as
/// the part and answered a return with the back-pain card, which is the message talking about
/// somebody's spine when they said they were back from the shop. The check is here, once, so
/// any row that reads a body word can ask it rather than each one learning the word order.
pub fn only_the_arrival(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(&rt::lower(&rt::strip(&rt::str(&{ let o3 = v_text.clone(); if rt::truthy(&o3) { o3 } else { rt::k(K + 4 /*  */).clone() } }))?)?, "replace", &[rt::k(K + 5 /* ' */).clone(), rt::k(K + 4 /*  */).clone()], &[])?;
    v_said = rt::b(B::re_sub, &[rt::k(K + 6 /* [.,!?]+ */).clone(), rt::k(K + 7 /*   */).clone(), v_said.clone()], &[])?;
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__ONLY_THE_ARRIVAL), "match", &[rt::method(rt::k(K + 7 /*   */), "join", &[rt::split(&v_said)?], &[])?], &[])?)));
}
static SIG_only_the_arrival: rt::Sig = rt::Sig { name: "only_the_arrival", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The user's earlier lines, oldest first, as (text, reading).
pub fn user_lines(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_text = V::Undef;
    v_out = V::list(vec![]);
    'l5: for x4 in rt::iter(&self::_turns(&[v_memory.clone()])?)? {
        v_turn = x4;
        v_text = if rt::isa(&v_turn, &[B::dict]) { rt::get(&v_turn, rt::k(K + 2 /* user */))? } else { V::None };
        if (rt::isa(&v_text, &[B::str]) && rt::truthy(&rt::strip(&v_text)?)) {
            let _ = rt::method(&v_out, "append", &[V::tuple(vec![v_text.clone(), crate::understanding::understand(&[v_text.clone(), V::dict(rt::Dict::default())])?])], &[])?;
        }
    }
    return Ok(v_out.clone());
}
static SIG_user_lines: rt::Sig = rt::Sig { name: "user_lines", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the line only takes the reply in and says nothing else.
pub fn _is_a_receipt(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let mut v_words = V::Undef;
    v_words = V::list({ let mut l7: Vec<V> = Vec::new();
    for x8 in rt::iter(&{ let o9 = rt::get(&v_reading, rt::k(K + 8 /* words */))?; if rt::truthy(&o9) { o9 } else { V::list(vec![]) } })? {
    let v_w = x8;
    l7.push(rt::method(&v_w, "strip", &[rt::k(K + 9 /* .,!?-—–() */).clone()], &[])?);
    }
l7 });
    v_words = V::list({ let mut l10: Vec<V> = Vec::new();
    for x11 in rt::iter(&v_words)? {
    let v_w = x11;
    if !rt::truthy(&v_w) { continue; }
    l10.push(rt::lower(&v_w)?);
    }
l10 });
    return Ok(V::Bool((rt::truthy(&v_words) && rt::le(&V::int(rt::len(&v_words)?), &rt::g(n::G_RECEIPT_LONGEST))? && { let mut r14 = true;
    'g14: for x15 in rt::iter(&v_words)? {
    let v_w = x15;
    if !rt::contains(&rt::g(n::G_RECEIPT_WORDS), &v_w)? { r14 = false; break 'g14; }
    }
r14 })));
}
static SIG__is_a_receipt: rt::Sig = rt::Sig { name: "_is_a_receipt", params: &["reading"], positional: 1, vararg: false, kwarg: false };

pub fn _is_thin(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let mut v_words = V::Undef;
    v_words = V::list({ let mut l16: Vec<V> = Vec::new();
    for x17 in rt::iter(&{ let o18 = rt::get(&v_reading, rt::k(K + 8 /* words */))?; if rt::truthy(&o18) { o18 } else { V::list(vec![]) } })? {
    let v_w = x17;
    l16.push(rt::method(&v_w, "strip", &[rt::k(K + 10 /* .,!? */).clone()], &[])?);
    }
l16 });
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&self::_is_a_receipt(&[v_reading.clone()])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::le(&V::int(rt::len(&v_words)?), &V::Int(2))? && { let mut r21 = true;
    'g21: for x22 in rt::iter(&v_words)? {
    let v_w = x22;
    if !rt::contains(&rt::g(n::G_THIN), &v_w)? { r21 = false; break 'g21; }
    }
r21 })));
}
static SIG__is_thin: rt::Sig = rt::Sig { name: "_is_thin", params: &["reading"], positional: 1, vararg: false, kwarg: false };

/// True for a line that is only a closing: "night", "im off to bed", "see ya".
///
/// A closing ends a chat and does not move it on, so it is not what the chat was on: a chat
/// with a real line in it and two closings at the end was told "there's nothing of yours to
/// look back on", because the closings had been read as the whole of the last thing said.
pub fn signs_off(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_reading = V::Undef;
    let mut v_words = V::Undef;
    v_reading = crate::understanding::understand(&[v_text.clone(), V::dict(rt::Dict::default())])?;
    v_words = V::list({ let mut l24: Vec<V> = Vec::new();
    for x25 in rt::iter(&{ let o26 = rt::get(&v_reading, rt::k(K + 8 /* words */))?; if rt::truthy(&o26) { o26 } else { V::list(vec![]) } })? {
    let v_w = x25;
    l24.push(rt::method(&v_w, "strip", &[rt::k(K + 10 /* .,!? */).clone()], &[])?);
    }
l24 });
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(false));
    }
    if rt::eq_str(&rt::get(&v_reading, rt::k(K + 12 /* intent */))?, "farewell") {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_SIGNS_OFF), "match", &[rt::method(rt::k(K + 7 /*   */), "join", &[v_words.clone()], &[])?], &[])?)));
}
static SIG_signs_off: rt::Sig = rt::Sig { name: "signs_off", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line can be the thing the chat was on: "hi" and "ok" cannot.
pub fn carries_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    v_said = { let o27 = self::restate(&[v_text.clone()])?; if rt::truthy(&o27) { o27 } else { rt::k(K + 4 /*  */).clone() } };
    return Ok({ let o28 = V::Bool(rt::truthy(&v_said)); if !rt::truthy(&o28) { o28 } else { self::_is_subject_phrase(&[v_said.clone()])? } });
}
static SIG_carries_subject: rt::Sig = rt::Sig { name: "carries_subject", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True for a line that carries no subject: "hi", "ok", "lol", "thanks".
///
/// A greeting is as thin as an "ok": "hi" and then "what were we talking about?" is not a
/// conversation about hi, and "We were on hi." answers a subject nobody raised. A line that
/// asks about the conversation itself carries no subject either, for the same reason.
pub fn thin(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_reading = V::Undef;
    v_reading = crate::understanding::understand(&[v_text.clone(), V::dict(rt::Dict::default())])?;
    return Ok({ let o30 = self::_is_thin(&[v_reading.clone()])?; if rt::truthy(&o30) { o30 } else { self::_is_memory_line(&[v_reading.clone()])? } });
}
static SIG_thin: rt::Sig = rt::Sig { name: "thin", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True for a line that names nothing of its own and points at what was said before.
///
/// The words are the whole line ("and the other one then"), because a line with a subject in
/// it is that subject's: "the other flat" names a flat, and "same as the boiler" names the
/// boiler. Nothing here is a question about the chat, which the store reads elsewhere.
pub fn points_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_low = V::Undef;
    v_low = rt::method(&rt::method(rt::k(K + 7 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::str(&{ let o31 = v_text.clone(); if rt::truthy(&o31) { o31 } else { rt::k(K + 4 /*  */).clone() } }))?, "replace", &[rt::k(K + 5 /* ' */).clone(), rt::k(K + 4 /*  */).clone()], &[])?)?], &[])?, "strip", &[rt::k(K + 13 /*  .!?, */).clone()], &[])?;
    return Ok(V::Bool((rt::truthy(&v_low) && rt::le(&V::int(rt::len(&rt::split(&v_low)?)?), &V::Int(6))? && rt::truthy(&rt::method(&rt::g(n::G_POINTS_BACK), "match", &[v_low.clone()], &[])?))));
}
static SIG_points_back: rt::Sig = rt::Sig { name: "points_back", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True for an ask whose only subject is a pointing word: "how do i do it".
///
/// "how do i do it" as the first line of a chat has no thing in it to answer: the "it" points
/// at something the chat has not got, and the turn was answered with a search hedge ("I'm not
/// sure about that one, sorry") while the honest reply is that there is nothing for "it" to be
/// yet. The words outside the asking words are what is tested, so a line that names a thing of
/// its own ("how do i fix a bike", "how long does a chicken take") is not this, and neither is
/// "what about that", which is the pointer with no ask around it.
pub fn points_at_a_word_alone(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_words = V::Undef;
    let mut v_other = V::Undef;
    let mut v_at = V::Undef;
    v_low = rt::method(&rt::method(rt::k(K + 7 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::str(&{ let o32 = v_text.clone(); if rt::truthy(&o32) { o32 } else { rt::k(K + 4 /*  */).clone() } }))?, "replace", &[rt::k(K + 5 /* ' */).clone(), rt::k(K + 4 /*  */).clone()], &[])?)?], &[])?, "strip", &[rt::k(K + 13 /*  .!?, */).clone()], &[])?;
    v_words = rt::b(B::re_findall, &[rt::k(K + 14 /* [a-z]+ */).clone(), v_low.clone()], &[])?;
    if (!rt::truthy(&v_words) || !rt::truthy(&rt::method(&rt::g(n::G_POINTING_WORD), "search", &[v_low.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_CHOICE), "search", &[v_low.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_other = V::list({ let mut l33: Vec<V> = Vec::new();
    for x34 in rt::iter(&v_words)? {
    let v_word = x34;
    if !(!rt::contains(&rt::g(n::G_ASK_WORD), &v_word)? && !rt::contains(&rt::g(n::G_ASK_VERB), &v_word)?) { continue; }
    l33.push(v_word.clone());
    }
l33 });
    if !rt::truthy(&v_other) {
        return Ok(V::Bool({ let mut r35 = false;
        'g35: for x36 in rt::iter(&v_words)? {
        let v_word = x36;
        if rt::contains(&rt::g(n::G_ASK_VERB), &v_word)? { r35 = true; break 'g35; }
        }
r35 }));
    }
    if rt::gt(&V::int(rt::len(&v_other)?), &V::Int(1))? {
        return Ok(V::Bool(false));
    }
    v_at = rt::method(&v_words, "index", &[rt::index(&v_other, &V::Int(0))?], &[])?;
    return Ok(V::Bool((rt::lt(&rt::add(&v_at, &V::Int(1))?, &V::int(rt::len(&v_words)?))? && rt::truthy(&rt::method(&rt::g(n::G_POINTING_WORD), "fullmatch", &[rt::index(&v_words, &rt::add(&v_at, &V::Int(1))?)?], &[])?))));
}
static SIG_points_at_a_word_alone: rt::Sig = rt::Sig { name: "points_at_a_word_alone", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True for an ask about what was said or felt in this chat, naming no slot of its own.
pub fn asks_what_i_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_WHAT_I_SAID), "search", &[rt::str(&{ let o37 = v_text.clone(); if rt::truthy(&o37) { o37 } else { rt::k(K + 4 /*  */).clone() } })], &[])?)));
}
static SIG_asks_what_i_said: rt::Sig = rt::Sig { name: "asks_what_i_said", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when no earlier line of theirs has carried a subject yet.
///
/// "hi" and then "same as before" is a chat with nothing to be the same as, and the same goes
/// for "ok" or "thanks" in front of it: a recap or a pointer needs a subject behind it, and a
/// greeting has none.
pub fn nothing_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    return Ok(V::Bool(!{ let mut r38 = false;
    'g38: for x39 in rt::iter(&self::_turns(&[v_memory.clone()])?)? {
    let v_turn = x39;
    if rt::truthy(&self::carries_subject(&[rt::str(&{ let o40 = rt::get(&v_turn, rt::k(K + 2 /* user */))?; if rt::truthy(&o40) { o40 } else { rt::k(K + 4 /*  */).clone() } })])?) { r38 = true; break 'g38; }
    }
r38 }));
}
static SIG_nothing_said: rt::Sig = rt::Sig { name: "nothing_said", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// A line about the conversation itself ("do you remember what we talked about") is not
/// something the conversation is about.
pub fn _is_memory_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    return Ok(V::Bool((rt::contains(rt::k(K + 17), &rt::get(&v_reading, rt::k(K + 18 /* topic_own */))?)? || rt::contains(rt::k(K + 19), &rt::get(&v_reading, rt::k(K + 12 /* intent */))?)? || rt::contains(rt::k(K + 15), &rt::get(&v_reading, rt::k(K + 16 /* kind */))?)?)));
}
static SIG__is_memory_line: rt::Sig = rt::Sig { name: "_is_memory_line", params: &["reading"], positional: 1, vararg: false, kwarg: false };

/// The entities worth naming: no documents, no pronouns, no one-word filler.
pub fn _named_entities(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_entity = V::Undef;
    let mut v_name = V::Undef;
    let mut v_core = V::Undef;
    v_out = V::list(vec![]);
    if rt::truthy(&self::_is_memory_line(&[v_reading.clone()])?) {
        return Ok(v_out.clone());
    }
    'l43: for x41 in rt::iter(&{ let o42 = rt::get(&v_reading, rt::k(K + 20 /* entities */))?; if rt::truthy(&o42) { o42 } else { V::list(vec![]) } })? {
        v_entity = x41;
        if !rt::isa(&v_entity, &[B::dict]) {
            continue 'l43;
        }
        v_name = rt::strip(&{ let o44 = rt::get(&v_entity, rt::k(K + 21 /* text */))?; if rt::truthy(&o44) { o44 } else { rt::k(K + 4 /*  */).clone() } })?;
        v_core = rt::lower(&v_name)?;
        if (!rt::truthy(&v_name) || rt::contains(&rt::g(n::G_WEAK), &v_core)? || rt::contains(&rt::g(n::G_FLIP), &v_core)? || rt::contains(&rt::g(n::G_THIN), &v_core)? || rt::le(&V::int(rt::len(&v_core)?), &V::Int(2))?) {
            continue 'l43;
        }
        if rt::contains(&rt::g(n::G_CONTRACTIONS), &rt::index(&rt::split(&v_core)?, &V::Int(0))?)? {
            continue 'l43;
        }
        if (rt::contains(&rt::g(n::G_MEASURE), &v_core)? || rt::truthy(&rt::method(&rt::slice(&v_name, &V::None, &V::Int(1), &V::None)?, "isdigit", &[], &[])?)) {
            continue 'l43;
        }
        let _ = rt::method(&v_out, "append", &[v_entity.clone()], &[])?;
    }
    return Ok(v_out.clone());
}
static SIG__named_entities: rt::Sig = rt::Sig { name: "_named_entities", params: &["reading"], positional: 1, vararg: false, kwarg: false };

/// Entities that sit next to each other in the line, joined: "birthday" + "cake".
pub fn _groups(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_entities = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_groups = V::Undef;
    let mut v_entity = V::Undef;
    let mut v_name = V::Undef;
    let mut v_last = V::Undef;
    let mut v_joined = V::Undef;
    v_text = { let o45 = rt::get(&v_reading, rt::k(K + 22 /* norm_text */))?; if rt::truthy(&o45) { o45 } else { rt::k(K + 4 /*  */).clone() } };
    v_groups = V::list(vec![]);
    'l47: for x46 in rt::iter(&v_entities)? {
        v_entity = x46;
        v_name = rt::strip(&rt::index(&v_entity, rt::k(K + 21 /* text */))?)?;
        if rt::truthy(&v_groups) {
            v_last = rt::index(&v_groups, &V::Int(-1))?;
            v_joined = rt::add(&rt::add(&rt::strip(&rt::index(&rt::index(&v_last, &V::Int(-1))?, rt::k(K + 21 /* text */))?)?, rt::k(K + 7 /*   */))?, &v_name)?;
            if rt::contains(&v_text, &rt::lower(&v_joined)?)? {
                let _ = rt::method(&v_last, "append", &[v_entity.clone()], &[])?;
                continue 'l47;
            }
        }
        let _ = rt::method(&v_groups, "append", &[V::list(vec![v_entity.clone()])], &[])?;
    }
    return Ok(v_groups.clone());
}
static SIG__groups: rt::Sig = rt::Sig { name: "_groups", params: &["entities", "reading"], positional: 2, vararg: false, kwarg: false };

/// True when `word` sits where the sentence puts its verb ("should i put", "we moved").
pub fn _is_the_verb(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let mut v_word = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_index = V::Undef;
    let mut v_token = V::Undef;
    v_words = V::list({ let mut l48: Vec<V> = Vec::new();
    for x49 in rt::iter(&{ let o50 = rt::get(&v_reading, rt::k(K + 8 /* words */))?; if rt::truthy(&o50) { o50 } else { V::list(vec![]) } })? {
    let v_w = x49;
    l48.push(rt::lower(&rt::method(&rt::str(&v_w), "strip", &[rt::k(K + 10 /* .,!? */).clone()], &[])?)?);
    }
l48 });
    'l52: for x51 in rt::iter(&rt::b(B::range, &[rt::sub(&V::int(rt::len(&v_words)?), &V::Int(1))?, V::Int(-1), V::Int(-1)], &[])?)? {
        v_index = x51;
        v_token = rt::index(&v_words, &v_index)?;
        if (!rt::eq(&v_token, &rt::lower(&v_word)?) && !rt::truthy(&rt::method(&v_token, "startswith", &[rt::lower(&v_word)?], &[])?)) {
            continue 'l52;
        }
        return Ok(V::Bool((rt::gt(&v_index, &V::Int(0))? && rt::contains(&rt::g(n::G_VERB_BEFORE), &rt::index(&v_words, &rt::sub(&v_index, &V::Int(1))?)?)?)));
    }
    return Ok(V::Bool(false));
}
static SIG__is_the_verb: rt::Sig = rt::Sig { name: "_is_the_verb", params: &["reading", "word"], positional: 2, vararg: false, kwarg: false };

/// True when the word is the verb of "my back hurts", "the shed leaks".
///
/// A noun the line has already determined ("my back", "the shed") cannot be followed by another
/// bare noun, so a word that ends in -s there is what the clause does, not a second thing. Only
/// that shape: a plural said on its own ("the chair legs") is read the same way only because the
/// word before it is a noun the line determined, and "the chair" is a fair subject for it too.
pub fn _verb_after_a_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let mut v_word = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_index = V::Undef;
    let mut v_token = V::Undef;
    let mut v_before = V::Undef;
    let mut v_owner = V::Undef;
    if (!rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 23 /* s */).clone()], &[])?) || rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 24 /* ss */).clone()], &[])?) || rt::lt(&V::int(rt::len(&v_word)?), &V::Int(3))?) {
        return Ok(V::Bool(false));
    }
    v_words = V::list({ let mut l53: Vec<V> = Vec::new();
    for x54 in rt::iter(&{ let o55 = rt::get(&v_reading, rt::k(K + 8 /* words */))?; if rt::truthy(&o55) { o55 } else { V::list(vec![]) } })? {
    let v_w = x54;
    l53.push(rt::lower(&rt::method(&rt::str(&v_w), "strip", &[rt::k(K + 10 /* .,!? */).clone()], &[])?)?);
    }
l53 });
    'l57: for x56 in rt::iter(&rt::b(B::range, &[rt::sub(&V::int(rt::len(&v_words)?), &V::Int(1))?, V::Int(-1), V::Int(-1)], &[])?)? {
        v_index = x56;
        v_token = rt::index(&v_words, &v_index)?;
        if (!rt::eq(&v_token, &rt::lower(&v_word)?) && !rt::truthy(&rt::method(&v_token, "startswith", &[rt::lower(&v_word)?], &[])?)) {
            continue 'l57;
        }
        if rt::lt(&v_index, &V::Int(2))? {
            return Ok(V::Bool(false));
        }
        let p58_0 = rt::index(&v_words, &rt::sub(&v_index, &V::Int(1))?)?;
        let p58_1 = rt::index(&v_words, &rt::sub(&v_index, &V::Int(2))?)?;
        v_before = p58_0;
        v_owner = p58_1;
        return Ok(V::Bool((rt::contains(&rt::g(n::G_DETERMINERS), &v_owner)? || rt::contains(rt::k(K + 25), &v_owner)?)));
    }
    return Ok(V::Bool(false));
}
static SIG__verb_after_a_subject: rt::Sig = rt::Sig { name: "_verb_after_a_subject", params: &["reading", "word"], positional: 2, vararg: false, kwarg: false };

/// True when the only place this word holds in the line is behind a preposition.
pub fn _word_behind_prep(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let mut v_word = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_index = V::Undef;
    let mut v_before = V::Undef;
    v_words = V::list({ let mut l59: Vec<V> = Vec::new();
    for x60 in rt::iter(&{ let o61 = rt::get(&v_reading, rt::k(K + 8 /* words */))?; if rt::truthy(&o61) { o61 } else { V::list(vec![]) } })? {
    let v_w = x60;
    l59.push(rt::lower(&rt::str(&v_w))?);
    }
l59 });
    'l63: for x62 in rt::iter(&rt::b(B::range, &[rt::sub(&V::int(rt::len(&v_words)?), &V::Int(1))?, V::Int(-1), V::Int(-1)], &[])?)? {
        v_index = x62;
        if !rt::eq(&rt::index(&v_words, &v_index)?, &rt::lower(&v_word)?) {
            continue 'l63;
        }
        v_before = rt::sub(&v_index, &V::Int(1))?;
        'l64: loop {
            if !(rt::ge(&v_before, &V::Int(0))? && rt::contains(&rt::g(n::G_DETERMINERS), &rt::index(&v_words, &v_before)?)?) { break 'l64; }
            let z65 = V::Int(1);
            rt::isub(&mut v_before, &z65)?;
        }
        if (rt::ge(&v_before, &V::Int(0))? && rt::contains(&rt::g(n::G_PREP), &rt::index(&v_words, &v_before)?)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__word_behind_prep: rt::Sig = rt::Sig { name: "_word_behind_prep", params: &["reading", "word"], positional: 2, vararg: false, kwarg: false };

/// True when the words just before this entity are a preposition and its article.
pub fn _behind_a_prep(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let mut v_entity = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_at = V::Undef;
    let mut v_before = V::Undef;
    v_words = { let o66 = rt::get(&v_reading, rt::k(K + 8 /* words */))?; if rt::truthy(&o66) { o66 } else { V::list(vec![]) } };
    v_at = rt::get(&v_entity, rt::k(K + 26 /* at */))?;
    if (!rt::isa(&v_at, &[B::int]) || rt::le(&v_at, &V::Int(0))? || rt::gt(&v_at, &V::int(rt::len(&v_words)?))?) {
        return Ok(V::Bool(false));
    }
    v_before = V::list({ let mut l67: Vec<V> = Vec::new();
    for x68 in rt::iter(&rt::slice(&v_words, &rt::b(B::max, &[V::Int(0), rt::sub(&v_at, &V::Int(2))?], &[])?, &v_at, &V::None)?)? {
    let v_w = x68;
    l67.push(rt::lower(&v_w)?);
    }
l67 });
    'l69: loop {
        if !(rt::truthy(&v_before) && rt::contains(&rt::g(n::G_DETERMINERS), &rt::index(&v_before, &V::Int(-1))?)?) { break 'l69; }
        let _ = rt::method(&v_before, "pop", &[], &[])?;
    }
    return Ok(V::Bool((rt::truthy(&v_before) && rt::contains(&rt::g(n::G_PREP), &rt::index(&v_before, &V::Int(-1))?)?)));
}
static SIG__behind_a_prep: rt::Sig = rt::Sig { name: "_behind_a_prep", params: &["reading", "entity"], positional: 2, vararg: false, kwarg: false };

/// The phrase `word` sits in: ("your", "back") for "my back", ("the", "cake"), or ().
///
/// A line whose question word is the only thing before the noun ("where should i go on
/// holiday") has no phrase around it, and a bare word there is as likely to be half a verb.
pub fn _the_phrase_around(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let mut v_word = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_index = V::Undef;
    let mut v_token = V::Undef;
    let mut v_before = V::Undef;
    v_words = V::list({ let mut l70: Vec<V> = Vec::new();
    for x71 in rt::iter(&{ let o72 = rt::get(&v_reading, rt::k(K + 8 /* words */))?; if rt::truthy(&o72) { o72 } else { V::list(vec![]) } })? {
    let v_w = x71;
    l70.push(rt::lower(&rt::method(&rt::str(&v_w), "strip", &[rt::k(K + 10 /* .,!? */).clone()], &[])?)?);
    }
l70 });
    'l74: for x73 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w75 = x73;
        let u75 = rt::unpack(&w75, 2)?;
        v_index = u75[0].clone();
        v_token = u75[1].clone();
        if (!rt::eq(&v_token, &rt::lower(&v_word)?) && !rt::truthy(&rt::method(&v_token, "startswith", &[rt::lower(&v_word)?], &[])?)) {
            continue 'l74;
        }
        v_before = if rt::truthy(&v_index) { rt::index(&v_words, &rt::sub(&v_index, &V::Int(1))?)? } else { rt::k(K + 4 /*  */).clone() };
        if rt::contains(rt::k(K + 27), &v_before)? {
            return Ok(V::tuple(vec![rt::k(K + 28 /* your */).clone(), v_word.clone()]));
        }
        if rt::contains(&rt::g(n::G_DETERMINERS), &v_before)? {
            return Ok(V::tuple(vec![v_before.clone(), v_word.clone()]));
        }
        return Ok(rt::k(K + 29).clone());
    }
    return Ok(rt::k(K + 29).clone());
}
static SIG__the_phrase_around: rt::Sig = rt::Sig { name: "_the_phrase_around", params: &["reading", "word"], positional: 2, vararg: false, kwarg: false };

/// The thing this line is about, as a phrase with its article, or None.
pub fn _phrase_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_named_only = a[2].clone();
    let mut v_keywords = V::Undef;
    let mut v_entities = V::Undef;
    let mut v_chosen = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_groups = V::Undef;
    let mut v_name = V::Undef;
    let mut v_before = V::Undef;
    let mut v_nouns = V::Undef;
    let mut v_things = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_around = V::Undef;
    v_keywords = V::list({ let mut l76: Vec<V> = Vec::new();
    for x77 in rt::iter(&{ let o78 = rt::get(&v_reading, rt::k(K + 30 /* keywords */))?; if rt::truthy(&o78) { o78 } else { V::list(vec![]) } })? {
    let v_w = x77;
    if !(!rt::contains(&rt::g(n::G_WEAK), &v_w)? && !rt::contains(&rt::g(n::G_THIN), &v_w)?) { continue; }
    l76.push(v_w.clone());
    }
l76 });
    v_entities = self::_named_entities(&[v_reading.clone()])?;
    v_chosen = V::None;
    'l80: for x79 in rt::iter(rt::k(K + 31))? {
        v_kind = x79;
        v_groups = self::_groups(&[V::list({ let mut l81: Vec<V> = Vec::new();
        for x82 in rt::iter(&v_entities)? {
        let v_e = x82;
        if !rt::eq(&rt::get(&v_e, rt::k(K + 32 /* type */))?, &v_kind) { continue; }
        l81.push(v_e.clone());
        }
l81 }), v_reading.clone()])?;
        if rt::contains(rt::k(K + 33), &v_kind)? {
            v_groups = V::list({ let mut l83: Vec<V> = Vec::new();
            for x84 in rt::iter(&v_groups)? {
            let v_g = x84;
            if !!rt::truthy(&self::_behind_a_prep(&[v_reading.clone(), rt::index(&v_g, &V::Int(0))?])?) { continue; }
            l83.push(v_g.clone());
            }
l83 });
        }
        if rt::truthy(&v_groups) {
            v_chosen = rt::index(&v_groups, &V::Int(-1))?;
            break 'l80;
        }
    }
    if rt::truthy(&v_chosen) {
        v_name = rt::join(rt::k(K + 7 /*   */), { let mut l85: Vec<V> = Vec::new();
        for x86 in rt::iter(&v_chosen)? {
        let v_e = x86;
        l85.push(rt::strip(&rt::index(&v_e, rt::k(K + 21 /* text */))?)?);
        }
l85 })?;
        v_before = self::_qualifier(&[v_reading.clone(), v_name.clone(), v_keywords.clone()])?;
        if rt::truthy(&v_before) {
            v_name = rt::add(&rt::add(&v_before, rt::k(K + 7 /*   */))?, &v_name)?;
        }
        v_name = self::_same_spelling(&[v_text.clone(), v_name.clone()])?;
        v_kind = rt::get(&rt::index(&v_chosen, &V::Int(0))?, rt::k(K + 32 /* type */))?;
        if rt::truthy(&rt::method(&rt::lower(&v_name)?, "startswith", &[rt::k(K + 34 /* my  */).clone()], &[])?) {
            v_name = rt::add(rt::k(K + 35 /* your  */), &rt::slice(&v_name, &V::Int(3), &V::None, &V::None)?)?;
        }
        if (rt::contains(&rt::g(n::G_PLACE_NAMES), &v_kind)? || rt::eq_str(&v_kind, "name") || rt::truthy(&rt::method(&rt::slice(&v_name, &V::None, &V::Int(1), &V::None)?, "isupper", &[], &[])?)) {
            return Ok(self::_place_case(&[v_name.clone()])?);
        }
        if rt::truthy(&rt::method(&rt::lower(&v_name)?, "startswith", &[rt::k(K + 37).clone()], &[])?) {
            return Ok(v_name.clone());
        }
        return Ok(rt::add(rt::k(K + 38 /* the  */), &v_name)?);
    }
    v_nouns = V::list({ let mut l87: Vec<V> = Vec::new();
    for x88 in rt::iter(&v_keywords)? {
    let v_w = x88;
    if !(!rt::truthy(&rt::method(&v_w, "endswith", &[rt::k(K + 39).clone()], &[])?) && !rt::contains(&rt::g(n::G_NON_NOUN), &v_w)? && !rt::contains(&rt::g(n::G_QUALITY), &v_w)? && !rt::contains(&rt::g(n::G_CALENDAR), &v_w)? && !rt::truthy(&self::_is_the_verb(&[v_reading.clone(), v_w.clone()])?) && !rt::truthy(&self::_verb_after_a_subject(&[v_reading.clone(), v_w.clone()])?)) { continue; }
    l87.push(v_w.clone());
    }
l87 });
    if !rt::truthy(&v_nouns) {
        return Ok(V::None);
    }
    v_things = V::list({ let mut l89: Vec<V> = Vec::new();
    for x90 in rt::iter(&v_nouns)? {
    let v_w = x90;
    if !!rt::contains(&rt::g(n::G_VERB_FORMS), &v_w)? { continue; }
    l89.push(v_w.clone());
    }
l89 });
    if rt::truthy(&v_things) {
        v_nouns = v_things.clone();
    }
    v_kept = V::list({ let mut l91: Vec<V> = Vec::new();
    for x92 in rt::iter(&v_nouns)? {
    let v_w = x92;
    if !(rt::contains(&rt::g(n::G_PLACE_WORDS), &v_w)? || !rt::truthy(&self::_word_behind_prep(&[v_reading.clone(), v_w.clone()])?)) { continue; }
    l91.push(v_w.clone());
    }
l91 });
    if (rt::truthy(&v_kept) && rt::lt(&V::int(rt::len(&v_kept)?), &V::int(rt::len(&v_nouns)?))?) {
        v_nouns = v_kept.clone();
    }
    if rt::contains(&rt::g(n::G_PLACE_WORDS), &rt::index(&v_nouns, &V::Int(-1))?)? {
        return Ok(self::_place_case(&[self::_same_spelling(&[v_text.clone(), rt::index(&v_nouns, &V::Int(-1))?])?])?);
    }
    v_around = self::_the_phrase_around(&[v_reading.clone(), rt::index(&v_nouns, &V::Int(-1))?])?;
    if (rt::truthy(&v_named_only) && !rt::truthy(&v_around)) {
        return Ok(V::None);
    }
    if (rt::truthy(&v_around) && rt::eq_str(&rt::index(&v_around, &V::Int(0))?, "your")) {
        return Ok(rt::add(rt::k(K + 35 /* your  */), &rt::index(&v_nouns, &V::Int(-1))?)?);
    }
    return Ok(rt::add(rt::k(K + 38 /* the  */), &rt::index(&v_nouns, &V::Int(-1))?)?);
}
static SIG__phrase_for: rt::Sig = rt::Sig { name: "_phrase_for", params: &["text", "reading", "named_only"], positional: 3, vararg: false, kwarg: false };

/// A place is a name, so it keeps its capital however it was typed: "rome" -> "Rome".
pub fn _place_case(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_name = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::split(&v_name)?;
    if !rt::truthy(&v_words) {
        return Ok(v_name.clone());
    }
    if (rt::contains(&rt::g(n::G_PLACE_WORDS), &rt::lower(&v_name)?)? || { let mut r93 = true;
    'g93: for x94 in rt::iter(&v_words)? {
    let v_w = x94;
    if !rt::contains(&rt::g(n::G_PLACE_WORDS), &rt::lower(&v_w)?)? { r93 = false; break 'g93; }
    }
r93 }) {
        return Ok(rt::join(rt::k(K + 7 /*   */), { let mut l95: Vec<V> = Vec::new();
        for x96 in rt::iter(&v_words)? {
        let v_w = x96;
        l95.push(self::_capital(&[v_w.clone()])?);
        }
l95 })?);
    }
    return Ok(v_name.clone());
}
static SIG__place_case: rt::Sig = rt::Sig { name: "_place_case", params: &["name"], positional: 1, vararg: false, kwarg: false };

/// `phrase` as it was typed, so a name keeps its capitals ("Lisbon", not "lisbon").
pub fn _same_spelling(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_phrase = a[1].clone();
    let mut v_lowered = V::Undef;
    let mut v_index = V::Undef;
    v_lowered = rt::lower(&v_text)?;
    v_index = rt::method(&v_lowered, "find", &[rt::lower(&v_phrase)?], &[])?;
    if rt::ge(&v_index, &V::Int(0))? {
        return Ok(rt::slice(&v_text, &v_index, &rt::add(&v_index, &V::int(rt::len(&v_phrase)?))?, &V::None)?);
    }
    return Ok(v_phrase.clone());
}
static SIG__same_spelling: rt::Sig = rt::Sig { name: "_same_spelling", params: &["text", "phrase"], positional: 2, vararg: false, kwarg: false };

/// The word that belongs to `phrase`: "birthday cake", "job interview", "rescue dog".
///
/// Only a word that sits between a determiner and the thing counts, so "to save money" keeps
/// "money" and "a rescue dog" becomes "rescue dog".
pub fn _qualifier(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let mut v_phrase = a[1].clone();
    let mut v_keywords = a[2].clone();
    let mut v_text = V::Undef;
    let mut v_index = V::Undef;
    let mut v_words = V::Undef;
    let mut v_before = V::Undef;
    v_text = { let o97 = rt::get(&v_reading, rt::k(K + 22 /* norm_text */))?; if rt::truthy(&o97) { o97 } else { rt::k(K + 4 /*  */).clone() } };
    v_index = rt::method(&v_text, "find", &[rt::lower(&v_phrase)?], &[])?;
    if rt::le(&v_index, &V::Int(0))? {
        return Ok(V::None);
    }
    v_words = rt::split(&rt::slice(&v_text, &V::None, &v_index, &V::None)?)?;
    if rt::lt(&V::int(rt::len(&v_words)?), &V::Int(2))? {
        return Ok(V::None);
    }
    v_before = rt::method(&rt::index(&v_words, &V::Int(-1))?, "strip", &[rt::k(K + 10 /* .,!? */).clone()], &[])?;
    if (!rt::contains(&v_keywords, &v_before)? || !rt::contains(&rt::g(n::G_DETERMINERS), &rt::method(&rt::index(&v_words, &V::Int(-2))?, "strip", &[rt::k(K + 10 /* .,!? */).clone()], &[])?)?) {
        return Ok(V::None);
    }
    return Ok(v_before.clone());
}
static SIG__qualifier: rt::Sig = rt::Sig { name: "_qualifier", params: &["reading", "phrase", "keywords"], positional: 3, vararg: false, kwarg: false };

/// The thing the conversation is on, as a phrase ("the birthday cake", "Lisbon"), or None.
///
/// The newest line that carries a subject wins, so a return to something said earlier is
/// named before the small talk that followed it. A line that names something beats one that
/// only carries a content word, so "and can I make it the day before?" never becomes the
/// subject of a conversation about a cake.
///
/// When no line carries a subject of its own it defers to `topics.subject`, so this module
/// adds a reader on top of the store's answer instead of a second answer to the same
/// question.
pub fn about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_skip = a[1].clone();
    let mut v_lines = V::Undef;
    let mut v_pass_kind = V::Undef;
    let mut v_text = V::Undef;
    let mut v_reading = V::Undef;
    let mut v_names_something = V::Undef;
    let mut v_phrase = V::Undef;
    v_lines = V::list({ let mut l98: Vec<V> = Vec::new();
    for x99 in rt::iter(&self::user_lines(&[v_memory.clone()])?)? {
    let u100 = rt::unpack(&x99, 2)?;
    let v_text = u100[0].clone();
    let v_reading = u100[1].clone();
    if !(!rt::truthy(&self::_is_thin(&[v_reading.clone()])?) && !rt::truthy(&self::_is_memory_line(&[v_reading.clone()])?) && !rt::truthy(&self::_asks_about_the_chat(&[v_text.clone(), v_memory.clone(), v_skip.clone()])?) && !rt::truthy(&self::_asks_about_the_bot(&[v_reading.clone()])?) && !rt::truthy(&self::signs_off(&[v_text.clone()])?)) { continue; }
    l98.push(V::tuple(vec![v_text.clone(), v_reading.clone()]));
    }
l98 });
    'l102: for x101 in rt::iter(rt::k(K + 40))? {
        v_pass_kind = x101;
        'l104: for x103 in rt::iter(&rt::b(B::reversed, &[v_lines.clone()], &[])?)? {
            let w105 = x103;
            let u105 = rt::unpack(&w105, 2)?;
            v_text = u105[0].clone();
            v_reading = u105[1].clone();
            v_names_something = V::Bool(rt::truthy(&self::_named_entities(&[v_reading.clone()])?));
            if (rt::eq_str(&v_pass_kind, "entity") && !rt::truthy(&v_names_something)) {
                continue 'l104;
            }
            if (rt::eq_str(&v_pass_kind, "statement") && rt::eq_str(&rt::get(&v_reading, rt::k(K + 16 /* kind */))?, "question") && !rt::truthy(&v_names_something)) {
                continue 'l104;
            }
            if (!rt::eq_str(&v_pass_kind, "entity") && (rt::eq_str(&rt::get(&v_reading, rt::k(K + 12 /* intent */))?, "feeling") || rt::eq_str(&rt::get(&v_reading, rt::k(K + 18 /* topic_own */))?, "feelings"))) {
                continue 'l104;
            }
            v_phrase = self::_phrase_for(&[v_text.clone(), v_reading.clone(), V::Bool(rt::eq_str(&v_pass_kind, "any"))])?;
            if (rt::truthy(&v_phrase) && rt::truthy(&self::_is_subject_phrase(&[v_phrase.clone()])?)) {
                return Ok(v_phrase.clone());
            }
        }
    }
    return Ok(self::_from_topics(&[v_memory.clone()])?);
}
static SIG_about: rt::Sig = rt::Sig { name: "about", params: &["memory", "skip"], positional: 2, vararg: false, kwarg: false };

/// True when the phrase can stand after "we were on".
///
/// A greeting or an "ok" the line carried is not a thing to be on ("we were on hi"), and
/// neither is a verb someone used to ask for help ("can you take a look at this" is not "the
/// look"). The store has a line to say back instead, or an honest "we haven't started yet".
pub fn _is_subject_phrase(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_head = V::Undef;
    v_words = V::list({ let mut l106: Vec<V> = Vec::new();
    for x107 in rt::iter(&rt::split(&rt::str(&{ let o108 = v_phrase.clone(); if rt::truthy(&o108) { o108 } else { rt::k(K + 4 /*  */).clone() } }))?)? {
    let v_w = x107;
    l106.push(rt::method(&v_w, "strip", &[rt::k(K + 47 /* ,.;: */).clone()], &[])?);
    }
l106 });
    if (rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))? && rt::contains(&rt::g(n::G_DETERMINERS), &rt::lower(&rt::index(&v_words, &V::Int(0))?)?)?) {
        v_words = rt::slice(&v_words, &V::Int(1), &V::None, &V::None)?;
    }
    v_head = if rt::truthy(&v_words) { rt::lower(&rt::index(&v_words, &V::Int(0))?)? } else { rt::k(K + 4 /*  */).clone() };
    if !rt::truthy(&v_head) {
        return Ok(V::Bool(false));
    }
    let r109: Result<(), rt::Exc> = 't109: {
        let _ = rt::tr!('t109, rt::import_from(crate::memory::ID, "topics"));
        Ok(())
    };
    if let Err(e109) = r109 {
        if e109.is(&[rt::Kind::ImportError]) {
            return Ok(V::Bool(true));
        } else
        {
        return Err(e109);
        }
    }
    if (rt::truthy(&rt::method(&v_head, "isdigit", &[], &[])?) || rt::contains(&rt::g(n::G_NUMBER_WORD_HEADS), &v_head)?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!(rt::contains(&rt::g(crate::memory::topics::n::G_GREET), &v_head)? || rt::contains(&rt::g(crate::memory::topics::n::G_ACKS), &v_head)? || rt::contains(&rt::g(n::G_BARE_VERBS), &v_head)?)));
}
static SIG__is_subject_phrase: rt::Sig = rt::Sig { name: "_is_subject_phrase", params: &["phrase"], positional: 1, vararg: false, kwarg: false };

/// What the memory store calls the subject, with the article a sentence needs.
///
/// `topics.subject` answers in keywords ("birthday cake", "trip portugal june"), which is
/// right for a key and reads wrong after "we were on". A proper noun keeps no article.
pub fn _from_topics(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_phrase = V::Undef;
    let mut v_words = V::Undef;
    let r110: Result<(), rt::Exc> = 't110: {
        let _ = rt::tr!('t110, rt::import_from(crate::memory::ID, "topics"));
        Ok(())
    };
    if let Err(e110) = r110 {
        if e110.is(&[rt::Kind::ImportError]) {
            return Ok(V::None);
        } else
        {
        return Err(e110);
        }
    }
    v_phrase = rt::method(rt::k(K + 7 /*   */), "join", &[rt::split(&rt::str(&{ let o111 = crate::memory::topics::subject(&[v_memory.clone()])?; if rt::truthy(&o111) { o111 } else { rt::k(K + 4 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&v_phrase) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::_is_subject_phrase(&[v_phrase.clone()])?) {
        return Ok(V::None);
    }
    v_words = rt::split(&v_phrase)?;
    if (rt::contains(&rt::g(n::G_DETERMINERS), &rt::lower(&rt::index(&v_words, &V::Int(0))?)?)? || rt::truthy(&rt::method(&rt::slice(&rt::index(&v_words, &V::Int(0))?, &V::None, &V::Int(1), &V::None)?, "isupper", &[], &[])?)) {
        return Ok(v_phrase.clone());
    }
    return Ok(rt::add(rt::k(K + 38 /* the  */), &v_phrase)?);
}
static SIG__from_topics: rt::Sig = rt::Sig { name: "_from_topics", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the word is a question word, contraction and all.
///
/// "whats the cheapest way" is the question word with its verb on the end, so a question word
/// put in front of it made "what whats the cheapest way to that" - the same sentence with the
/// ask said twice, once broken. The apostrophe is often not typed, so it is not required.
pub fn _is_wh(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_core = V::Undef;
    v_core = rt::method(&rt::method(&rt::lower(&rt::method(&rt::str(&{ let o112 = v_word.clone(); if rt::truthy(&o112) { o112 } else { rt::k(K + 4 /*  */).clone() } }), "strip", &[rt::k(K + 10 /* .,!? */).clone()], &[])?)?, "replace", &[rt::k(K + 5 /* ' */).clone(), rt::k(K + 4 /*  */).clone()], &[])?, "replace", &[rt::k(K + 48 /* ’ */).clone(), rt::k(K + 4 /*  */).clone()], &[])?;
    if rt::contains(&rt::g(n::G_WH), &v_core)? {
        return Ok(V::Bool(true));
    }
    return Ok({ let o113 = rt::method(&v_core, "endswith", &[rt::k(K + 23 /* s */).clone()], &[])?; if !rt::truthy(&o113) { o113 } else { V::Bool(rt::contains(&rt::g(n::G_WH), &rt::slice(&v_core, &V::None, &V::Int(-1), &V::None)?)?) } });
}
static SIG__is_wh: rt::Sig = rt::Sig { name: "_is_wh", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// Some readings keep the question word out of the focus ("how many days would you give it"
/// reads as "would you give it"), so take it from the words the user typed.
pub fn _with_wh(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_held = V::Undef;
    let mut v_norm = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_word2 = V::Undef;
    let mut v_ask = V::Undef;
    if (!rt::eq_str(&rt::get(&v_reading, rt::k(K + 16 /* kind */))?, "question") || !rt::truthy(&v_words)) {
        return Ok(v_words.clone());
    }
    if rt::truthy(&self::_is_wh(&[rt::index(&v_words, &V::Int(0))?])?) {
        return Ok(v_words.clone());
    }
    v_held = V::set({ let mut t114 = rt::Set::default();
    for x115 in rt::iter(&v_words)? {
    let v_word = x115;
    let y114 = rt::lower(&rt::method(&rt::str(&v_word), "strip", &[rt::k(K + 49 /* .,!?;: */).clone()], &[])?)?;
    rt::set_put(&mut t114, y114)?;
    }
t114 });
    v_norm = V::list({ let mut l116: Vec<V> = Vec::new();
    for x117 in rt::iter(&{ let o118 = rt::get(&v_reading, rt::k(K + 50 /* norm */))?; if rt::truthy(&o118) { o118 } else { V::list(vec![]) } })? {
    let v_word = x117;
    l116.push(rt::lower(&rt::method(&rt::str(&v_word), "strip", &[rt::k(K + 10 /* .,!? */).clone()], &[])?)?);
    }
l116 });
    'l120: for x119 in rt::iter(&rt::b(B::enumerate, &[v_norm.clone()], &[])?)? {
        let w121 = x119;
        let u121 = rt::unpack(&w121, 2)?;
        v_index = u121[0].clone();
        v_word = u121[1].clone();
        if !rt::contains(&rt::g(n::G_WH), &v_word)? {
            continue 'l120;
        }
        v_phrase = V::list(vec![]);
        'l123: for x122 in rt::iter(&rt::slice(&v_norm, &v_index, &rt::add(&v_index, &V::Int(3))?, &V::None)?)? {
            v_word2 = x122;
            if (rt::truthy(&v_phrase) && (rt::contains(&rt::g(n::G_AUX), &v_word2)? || rt::contains(&rt::g(n::G_SUBJECTISH), &v_word2)? || rt::contains(rt::k(K + 51), &v_word2)?)) {
                break 'l123;
            }
            let _ = rt::method(&v_phrase, "append", &[v_word2.clone()], &[])?;
        }
        if (rt::truthy(&v_phrase) && !rt::contains(&v_held, &rt::lower(&rt::str(&rt::index(&v_phrase, &V::Int(0))?))?)?) {
            return Ok(rt::add(&v_phrase, &rt::b(B::list, &[v_words.clone()], &[])?)?);
        }
        break 'l120;
    }
    'l126: for x124 in rt::iter(&{ let o125 = rt::get(&v_reading, rt::k(K + 52 /* asks */))?; if rt::truthy(&o125) { o125 } else { V::list(vec![]) } })? {
        v_ask = x124;
        v_phrase = { let o127 = rt::get(&rt::g(n::G_ASK_WORDS), &v_ask)?; if rt::truthy(&o127) { o127 } else { if rt::contains(&rt::g(n::G_WH), &v_ask)? { V::tuple(vec![v_ask.clone()]) } else { rt::k(K + 29).clone() } } };
        if (rt::truthy(&v_phrase) && !rt::contains(&v_held, &rt::lower(&rt::str(&rt::index(&v_phrase, &V::Int(0))?))?)?) {
            return Ok(rt::add(&rt::b(B::list, &[v_phrase.clone()], &[])?, &rt::b(B::list, &[v_words.clone()], &[])?)?);
        }
    }
    return Ok(v_words.clone());
}
static SIG__with_wh: rt::Sig = rt::Sig { name: "_with_wh", params: &["reading", "words"], positional: 2, vararg: false, kwarg: false };

/// Drop the discourse markers that open a follow-up ("and", "so", "ok").
pub fn _strip_lead(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_changed = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_parts = V::Undef;
    v_words = rt::b(B::list, &[v_words.clone()], &[])?;
    v_changed = V::Bool(true);
    'l128: loop {
        if !(rt::truthy(&v_changed) && rt::truthy(&v_words)) { break 'l128; }
        v_changed = V::Bool(false);
        'l130: for x129 in rt::iter(&rt::g(n::G_LEAD))? {
            v_lead = x129;
            v_parts = rt::split(&v_lead)?;
            if rt::eq(&rt::slice(&v_words, &V::None, &V::int(rt::len(&v_parts)?), &V::None)?, &v_parts) {
                v_words = rt::slice(&v_words, &V::int(rt::len(&v_parts)?), &V::None, &V::None)?;
                v_changed = V::Bool(true);
            }
        }
    }
    return Ok(v_words.clone());
}
static SIG__strip_lead: rt::Sig = rt::Sig { name: "_strip_lead", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// The subject a line that opens on an auxiliary left out, and the verb that goes with it.
pub fn _with_you(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_first = V::Undef;
    let mut v_lead = V::Undef;
    if !rt::truthy(&v_words) {
        return Ok(V::list(vec![rt::k(K + 53 /* you */).clone()]));
    }
    v_first = rt::lower(&{ let o131 = rt::method(&rt::index(&v_words, &V::Int(0))?, "strip", &[rt::k(K + 49 /* .,!?;: */).clone()], &[])?; if rt::truthy(&o131) { o131 } else { rt::k(K + 4 /*  */).clone() } })?;
    v_lead = rt::get(&rt::g(n::G_SECOND_PERSON), &v_first)?;
    if !rt::is_none(&v_lead) {
        return Ok(rt::add(&rt::b(B::list, &[v_lead.clone()], &[])?, &rt::b(B::list, &[rt::slice(&v_words, &V::Int(1), &V::None, &V::None)?], &[])?)?);
    }
    return Ok(rt::add(&V::list(vec![rt::k(K + 53 /* you */).clone()]), &rt::b(B::list, &[v_words.clone()], &[])?)?);
}
static SIG__with_you: rt::Sig = rt::Sig { name: "_with_you", params: &["words"], positional: 1, vararg: false, kwarg: false };

pub fn _first_person_aux(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_core = V::Undef;
    let mut v_tail = V::Undef;
    v_core = rt::method(&v_word, "strip", &[rt::k(K + 49 /* .,!?;: */).clone()], &[])?;
    v_tail = rt::slice(&v_word, &V::int(rt::len(&v_core)?), &V::None, &V::None)?;
    return Ok(rt::add(&rt::method(&rt::g(n::G_FIRST_PERSON_AUX), "get", &[rt::lower(&v_core)?, v_core.clone()], &[])?, &v_tail)?);
}
static SIG__first_person_aux: rt::Sig = rt::Sig { name: "_first_person_aux", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// First person the user used becomes second person when the bot says it back.
///
/// With addressee, the person's "you" is the bot: it is "I" where the question makes it the
/// subject ("can you suggest" -> "can I suggest") and "me" where it is the object ("did i tell
/// you" -> "whether you told me").
pub fn _flip(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_addressee = a[1].clone();
    let mut v_out = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_core = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_before = V::Undef;
    v_out = V::list(vec![]);
    'l133: for x132 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w134 = x132;
        let u134 = rt::unpack(&w134, 2)?;
        v_index = u134[0].clone();
        v_word = u134[1].clone();
        v_core = rt::method(&v_word, "strip", &[rt::k(K + 49 /* .,!?;: */).clone()], &[])?;
        v_tail = rt::slice(&v_word, &V::int(rt::len(&v_core)?), &V::None, &V::None)?;
        if (rt::truthy(&v_addressee) && rt::contains(&rt::g(n::G_ADDRESSEE), &v_core)?) {
            v_before = if rt::truthy(&v_index) { rt::lower(&rt::method(&rt::index(&v_words, &rt::sub(&v_index, &V::Int(1))?)?, "strip", &[rt::k(K + 49 /* .,!?;: */).clone()], &[])?)? } else { rt::k(K + 4 /*  */).clone() };
            if (rt::eq_str(&v_core, "you") && (!rt::truthy(&v_index) || rt::contains(&rt::g(n::G_AUX), &v_before)? || rt::contains(&rt::g(n::G_WH), &v_before)?)) {
                if rt::truthy(&v_out) {
                    let w135 = self::_first_person_aux(&[rt::index(&v_out, &V::Int(-1))?])?;
                    rt::set_index(&v_out, &V::Int(-1), w135)?;
                }
                let _ = rt::method(&v_out, "append", &[rt::add(&rt::g(n::G_SUBJECT_YOU), &v_tail)?], &[])?;
            } else {
                let _ = rt::method(&v_out, "append", &[rt::add(&rt::index(&rt::g(n::G_ADDRESSEE), &v_core)?, &v_tail)?], &[])?;
            }
            continue 'l133;
        }
        let _ = rt::method(&v_out, "append", &[rt::add(&rt::method(&rt::g(n::G_FLIP), "get", &[v_core.clone(), v_core.clone()], &[])?, &v_tail)?], &[])?;
    }
    return Ok(v_out.clone());
}
static SIG__flip: rt::Sig = rt::Sig { name: "_flip", params: &["words", "addressee"], positional: 2, vararg: false, kwarg: false };

/// The person's own phrase in the second person, for a reply that says it back.
///
/// A stock line drops the phrase straight into a sentence ("{X} keeps happening"), and the
/// phrase is the person's own words: "comparing myself to others" reads as the bot's own
/// trouble unless it is flipped to "comparing yourself to others", and "my keys" to "your
/// keys". Only the person's first person moves; everything else is left as they said it.
pub fn your_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::split(&rt::str(&{ let o136 = v_text.clone(); if rt::truthy(&o136) { o136 } else { rt::k(K + 4 /*  */).clone() } }))?;
    return Ok(rt::method(rt::k(K + 7 /*   */), "join", &[self::_flip(&[v_words.clone(), V::Bool(false)])?], &[])?);
}
static SIG_your_words: rt::Sig = rt::Sig { name: "your_words", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The line with its contractions opened and no full stop at the end.
pub fn _expand(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = V::Undef;
    v_words = V::list({ let mut l137: Vec<V> = Vec::new();
    for x138 in rt::iter(&rt::split(&rt::str(&{ let o139 = v_text.clone(); if rt::truthy(&o139) { o139 } else { rt::k(K + 4 /*  */).clone() } }))?)? {
    let v_word = x138;
    l137.push(rt::method(&rt::g(n::G_EXPAND), "get", &[rt::lower(&rt::method(&v_word, "strip", &[rt::k(K + 49 /* .,!?;: */).clone()], &[])?)?, v_word.clone()], &[])?);
    }
l137 });
    return Ok(rt::method(&rt::method(&rt::method(rt::k(K + 7 /*   */), "join", &[v_words.clone()], &[])?, "strip", &[rt::k(K + 54 /*  ,;: */).clone()], &[])?, "rstrip", &[rt::k(K + 55 /* . */).clone()], &[])?);
}
static SIG__expand: rt::Sig = rt::Sig { name: "_expand", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The reading gives `focus` as words or as a string; take either.
pub fn _as_text(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    if rt::isa(&v_value, &[B::list, B::tuple]) {
        return Ok(rt::strip(&rt::join(rt::k(K + 7 /*   */), { let mut l140: Vec<V> = Vec::new();
        for x141 in rt::iter(&v_value)? {
        let v_w = x141;
        l140.push(rt::str(&v_w));
        }
l140 })?)?);
    }
    return Ok(rt::strip(&rt::str(&{ let o142 = v_value.clone(); if rt::truthy(&o142) { o142 } else { rt::k(K + 4 /*  */).clone() } }))?);
}
static SIG__as_text: rt::Sig = rt::Sig { name: "_as_text", params: &["value"], positional: 1, vararg: false, kwarg: false };

/// True when words[index] can be the subject right after an auxiliary.
pub fn _subjects_at(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_index = a[1].clone();
    let mut v_names = a[2].clone();
    let mut v_core = V::Undef;
    if rt::ge(&v_index, &V::int(rt::len(&v_words)?))? {
        return Ok(V::Bool(false));
    }
    v_core = rt::lower(&rt::method(&rt::index(&v_words, &v_index)?, "strip", &[rt::k(K + 10 /* .,!? */).clone()], &[])?)?;
    return Ok(V::Bool((rt::contains(&rt::g(n::G_SUBJECTISH), &v_core)? || rt::contains(&v_names, &v_core)?)));
}
static SIG__subjects_at: rt::Sig = rt::Sig { name: "_subjects_at", params: &["words", "index", "names"], positional: 3, vararg: false, kwarg: false };

/// Where the subject after an auxiliary ends: "my boiler" in "is my boiler safe".
///
/// A pronoun is the whole subject; a determiner opens a phrase that runs to the word before
/// the predicate ("is the best way to cook it" keeps "the best way").
pub fn _np_end(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_start = a[1].clone();
    let mut v_most = a[2].clone();
    let mut v_end = V::Undef;
    let mut v_core = V::Undef;
    if rt::ge(&v_start, &V::int(rt::len(&v_words)?))? {
        return Ok(v_start.clone());
    }
    if !rt::contains(&rt::g(n::G_DETERMINERS), &rt::lower(&rt::method(&rt::index(&v_words, &v_start)?, "strip", &[rt::k(K + 49 /* .,!?;: */).clone()], &[])?)?)? {
        return Ok(rt::add(&v_start, &V::Int(1))?);
    }
    v_end = rt::add(&v_start, &V::Int(1))?;
    'l143: loop {
        if !(rt::lt(&v_end, &V::int(rt::len(&v_words)?))? && rt::lt(&rt::sub(&v_end, &v_start)?, &v_most)?) { break 'l143; }
        v_core = rt::lower(&rt::method(&rt::index(&v_words, &v_end)?, "strip", &[rt::k(K + 49 /* .,!?;: */).clone()], &[])?)?;
        if (rt::contains(&rt::g(n::G_AUX), &v_core)? || rt::contains(&rt::g(n::G_WH), &v_core)? || rt::contains(&rt::g(n::G_PREDICATE), &v_core)? || rt::contains(&rt::g(n::G_PREP), &v_core)? || rt::contains(&rt::g(n::G_ADVERB), &v_core)?) {
            break 'l143;
        }
        let z144 = V::Int(1);
        rt::iadd(&mut v_end, &z144)?;
    }
    return Ok(rt::b(B::max, &[v_end.clone(), rt::add(&v_start, &V::Int(1))?], &[])?);
}
static SIG__np_end: rt::Sig = rt::Sig { name: "_np_end", params: &["words", "start", "most"], positional: 3, vararg: false, kwarg: false };

/// The question with its auxiliary behind the subject, i.e. said back inside a sentence.
///
/// "is my boiler safe" -> "my boiler is safe"; "does he need a booster seat" -> "he needs a
/// booster seat"; "how long should i cook it" -> "how long you should cook it". A yes/no
/// question keeps its auxiliary (the caller puts "whether" in front); a do/does/did question
/// drops it and inflects the one verb instead, so nothing is inflected twice.
pub fn _embed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_names = a[1].clone();
    let mut v_index = V::Undef;
    let mut v_aux = V::Undef;
    let mut v_start = V::Undef;
    let mut v_end = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_verb = V::Undef;
    'l146: for x145 in rt::iter(&rt::b(B::range, &[rt::sub(&V::int(rt::len(&v_words)?), &V::Int(1))?], &[])?)? {
        v_index = x145;
        v_aux = rt::lower(&rt::method(&rt::index(&v_words, &v_index)?, "strip", &[rt::k(K + 49 /* .,!?;: */).clone()], &[])?)?;
        if !rt::contains(&rt::g(n::G_AUX), &v_aux)? {
            continue 'l146;
        }
        v_start = rt::add(&v_index, &V::Int(1))?;
        if !rt::truthy(&self::_subjects_at(&[v_words.clone(), v_start.clone(), v_names.clone()])?) {
            continue 'l146;
        }
        v_end = self::_np_end(&[v_words.clone(), v_start.clone(), V::Int(3)])?;
        let p147_0 = rt::slice(&v_words, &v_start, &v_end, &V::None)?;
        let p147_1 = rt::slice(&v_words, &v_end, &V::None, &V::None)?;
        v_subject = p147_0;
        v_tail = p147_1;
        if (rt::contains(&rt::g(n::G_MODAL), &v_aux)? && rt::gt(&v_index, &V::Int(0))? && rt::gt(&V::int(rt::len(&v_subject)?), &V::Int(1))? && !rt::truthy(&v_tail)) {
            let p148_0 = rt::slice(&v_subject, &V::None, &V::Int(-1), &V::None)?;
            let p148_1 = rt::slice(&v_subject, &V::Int(-1), &V::None, &V::None)?;
            v_subject = p148_0;
            v_tail = p148_1;
        }
        if rt::contains(rt::k(K + 56), &v_aux)? {
            v_verb = V::Int(0);
            'l149: loop {
                if !(rt::lt(&v_verb, &V::int(rt::len(&v_tail)?))? && rt::contains(&rt::g(n::G_ADVERB), &rt::lower(&rt::method(&rt::index(&v_tail, &v_verb)?, "strip", &[rt::k(K + 49 /* .,!?;: */).clone()], &[])?)?)?) { break 'l149; }
                let z150 = V::Int(1);
                rt::iadd(&mut v_verb, &z150)?;
            }
            if rt::lt(&v_verb, &V::int(rt::len(&v_tail)?))? {
                let w151 = self::_agree(&[rt::index(&v_tail, &v_verb)?, v_aux.clone()])?;
                rt::set_index(&v_tail, &v_verb, w151)?;
            } else {
                if (rt::gt(&V::int(rt::len(&v_subject)?), &V::Int(1))? && !rt::contains(&rt::bit_or(&rt::bit_or(&rt::g(n::G_DETERMINERS), &rt::g(n::G_PREDICATE))?, &rt::g(n::G_MEASURE))?, &rt::lower(&rt::method(&rt::index(&v_subject, &V::Int(-1))?, "strip", &[rt::k(K + 49 /* .,!?;: */).clone()], &[])?)?)?) {
                    let p152_0 = rt::slice(&v_subject, &V::None, &V::Int(-1), &V::None)?;
                    let p152_1 = V::list(vec![self::_agree(&[rt::index(&v_subject, &V::Int(-1))?, v_aux.clone()])?]);
                    v_subject = p152_0;
                    v_tail = p152_1;
                }
            }
            return Ok(rt::add(&rt::add(&rt::slice(&v_words, &V::None, &v_index, &V::None)?, &v_subject)?, &v_tail)?);
        }
        return Ok(rt::add(&rt::add(&rt::add(&rt::slice(&v_words, &V::None, &v_index, &V::None)?, &v_subject)?, &V::list(vec![rt::index(&v_words, &v_index)?]))?, &v_tail)?);
    }
    return Ok(v_words.clone());
}
static SIG__embed: rt::Sig = rt::Sig { name: "_embed", params: &["words", "names"], positional: 2, vararg: false, kwarg: false };

/// Put back the "'s" the reading drops: "my mum's birthday" is "your mum's birthday".
///
/// The reading's focus words carry the noun without its possessive, so a line said back loses
/// it ("your mum birthday"). Only the stems that really had one in the line get it back.
pub fn _keep_possessives(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    let mut v_clean = a[1].clone();
    let mut v_stems = V::Undef;
    let mut v_words = V::Undef;
    let mut v_out = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_core = V::Undef;
    v_stems = V::set({ let mut t153 = rt::Set::default();
    for x154 in rt::iter(&rt::method(&rt::g(n::G_POSSESSIVE), "finditer", &[{ let o155 = v_clean.clone(); if rt::truthy(&o155) { o155 } else { rt::k(K + 4 /*  */).clone() } }], &[])?)? {
    let v_match = x154;
    let y153 = rt::lower(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?;
    rt::set_put(&mut t153, y153)?;
    }
t153 });
    if !rt::truthy(&v_stems) {
        return Ok(v_clause.clone());
    }
    v_words = rt::split(&rt::str(&{ let o156 = v_clause.clone(); if rt::truthy(&o156) { o156 } else { rt::k(K + 4 /*  */).clone() } }))?;
    v_out = V::list(vec![]);
    'l158: for x157 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w159 = x157;
        let u159 = rt::unpack(&w159, 2)?;
        v_index = u159[0].clone();
        v_word = u159[1].clone();
        v_core = rt::method(&v_word, "strip", &[rt::k(K + 49 /* .,!?;: */).clone()], &[])?;
        if rt::eq(&v_index, &rt::sub(&V::int(rt::len(&v_words)?), &V::Int(1))?) {
            let _ = rt::method(&v_out, "append", &[v_word.clone()], &[])?;
            continue 'l158;
        }
        if (rt::contains(&v_stems, &rt::lower(&v_core)?)? && !rt::contains(&v_core, rt::k(K + 5 /* ' */))? && !rt::contains(&v_core, rt::k(K + 48 /* ’ */))? && !rt::contains(&rt::g(n::G_IS_NOT_POSSESSIVE), &rt::lower(&v_core)?)?) {
            let _ = rt::method(&v_out, "append", &[rt::add(&rt::add(&v_core, rt::k(K + 57 /* 's */))?, &rt::slice(&v_word, &V::int(rt::len(&v_core)?), &V::None, &V::None)?)?], &[])?;
        } else {
            let _ = rt::method(&v_out, "append", &[v_word.clone()], &[])?;
        }
    }
    return Ok(rt::method(rt::k(K + 7 /*   */), "join", &[v_out.clone()], &[])?);
}
static SIG__keep_possessives: rt::Sig = rt::Sig { name: "_keep_possessives", params: &["clause", "clean"], positional: 2, vararg: false, kwarg: false };

/// True when the reading's focus stops before the line does ("am i right about the boiler"
/// leaves "am i"), so saying it back would lose the question.
pub fn _truncated(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    let mut v_clean = a[1].clone();
    let mut v_focus_words = V::Undef;
    let mut v_clean_words = V::Undef;
    if (!rt::truthy(&v_clause) || !rt::truthy(&v_clean)) {
        return Ok(V::Bool(false));
    }
    v_focus_words = rt::split(&rt::lower(&rt::method(&v_clause, "replace", &[rt::k(K + 58 /* ? */).clone(), rt::k(K + 4 /*  */).clone()], &[])?)?)?;
    v_clean_words = rt::split(&rt::lower(&rt::method(&v_clean, "replace", &[rt::k(K + 58 /* ? */).clone(), rt::k(K + 4 /*  */).clone()], &[])?)?)?;
    return Ok(V::Bool((rt::lt(&V::int(rt::len(&v_focus_words)?), &V::int(rt::len(&v_clean_words)?))? && rt::eq(&rt::slice(&v_clean_words, &V::None, &V::int(rt::len(&v_focus_words)?), &V::None)?, &v_focus_words))));
}
static SIG__truncated: rt::Sig = rt::Sig { name: "_truncated", params: &["clause", "clean"], positional: 2, vararg: false, kwarg: false };

/// The numbers in `clause` as the person typed them: "6000" -> "6,000".
pub fn _numbers(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_clause = a[1].clone();
    let mut v_typed = V::Undef;
    let mut v_keep = V::Undef;
    v_typed = { let mut d160 = rt::Dict::default();
    for x161 in rt::iter(&rt::method(&rt::g(n::G_NUMBER), "finditer", &[{ let o162 = v_text.clone(); if rt::truthy(&o162) { o162 } else { rt::k(K + 4 /*  */).clone() } }], &[])?)? {
    let v_match = x161;
    let (a160, b160) = (rt::method(&rt::method(&v_match, "group", &[V::Int(0)], &[])?, "replace", &[rt::k(K + 59 /* , */).clone(), rt::k(K + 4 /*  */).clone()], &[])?, rt::method(&v_match, "group", &[V::Int(0)], &[])?);
    rt::dict_put(&mut d160, a160, b160)?;
    }
V::dict(d160) };
    if !rt::truthy(&v_typed) {
        return Ok(v_clause.clone());
    }
    v_keep = { static SIG: rt::Sig = rt::Sig { name: "keep", params: &["match"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_typed = v_typed.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_match = a[0].clone();
    return Ok({ let o163 = rt::get(&v_typed, &rt::method(&v_match, "group", &[V::Int(0)], &[])?)?; if rt::truthy(&o163) { o163 } else { rt::method(&v_match, "group", &[V::Int(0)], &[])? } });
}) };
    return Ok(rt::b(B::re_sub, &[rt::k(K + 60 /* \\d[\\d,]*(?:\\.\\d+)? */).clone(), v_keep.clone(), v_clause.clone()], &[])?);
}
static SIG__numbers: rt::Sig = rt::Sig { name: "_numbers", params: &["text", "clause"], positional: 2, vararg: false, kwarg: false };

/// The user's line said again inside a sentence, in their words, or None.
///
/// A yes/no question becomes a "whether ..." clause, a wh-question is embedded
/// ("how long should i cook it" -> "how long you should cook it"), and first person becomes
/// second person. Statements are returned as they are, minus a leading "and"/"so".
pub fn restate(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_reading = V::Undef;
    let mut v_clean = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_first_word = V::Undef;
    let mut v_line_words = V::Undef;
    let mut v_words = V::Undef;
    let mut v_typed = V::Undef;
    let mut v_typed_aux = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_core = V::Undef;
    let mut v_first = V::Undef;
    let mut v_names = V::Undef;
    let mut v_said = V::Undef;
    let mut v_opening = V::Undef;
    v_reading = crate::understanding::understand(&[v_text.clone(), V::dict(rt::Dict::default())])?;
    v_clean = rt::strip(&{ let o165 = rt::get(&v_reading, rt::k(K + 61 /* clean */))?; if rt::truthy(&o165) { o165 } else { rt::k(K + 4 /*  */).clone() } })?;
    v_clause = self::_as_text(&[rt::get(&v_reading, rt::k(K + 62 /* focus */))?])?;
    if !rt::truthy(&v_clause) {
        v_clause = rt::strip(&rt::index(&rt::method(&{ let o166 = rt::get(&v_reading, rt::k(K + 22 /* norm_text */))?; if rt::truthy(&o166) { o166 } else { rt::k(K + 4 /*  */).clone() } }, "split", &[rt::k(K + 63 /*  |  */).clone()], &[])?, &V::Int(-1))?)?;
    }
    if rt::truthy(&self::_truncated(&[v_clause.clone(), v_clean.clone()])?) {
        v_clause = v_clean.clone();
    }
    if !rt::truthy(&v_clause) {
        v_clause = v_clean.clone();
    }
    v_first_word = rt::lower(&rt::method(&rt::index(&{ let o167 = rt::split(&v_clause)?; if rt::truthy(&o167) { o167 } else { V::list(vec![rt::k(K + 4 /*  */).clone()]) } }, &V::Int(0))?, "strip", &[rt::k(K + 49 /* .,!?;: */).clone()], &[])?)?;
    v_line_words = V::set({ let mut t168 = rt::Set::default();
    for x169 in rt::iter(&rt::split(&v_clean)?)? {
    let v_word = x169;
    let y168 = rt::lower(&rt::method(&v_word, "strip", &[rt::k(K + 49 /* .,!?;: */).clone()], &[])?)?;
    rt::set_put(&mut t168, y168)?;
    }
t168 });
    if (rt::truthy(&v_clean) && (rt::contains(&rt::g(n::G_PREP), &v_first_word)? || (rt::truthy(&v_first_word) && !rt::contains(&v_line_words, &v_first_word)?))) {
        v_clause = self::_expand(&[v_clean.clone()])?;
    }
    v_words = self::_strip_lead(&[rt::split(&rt::method(&v_clause, "replace", &[rt::k(K + 58 /* ? */).clone(), rt::k(K + 4 /*  */).clone()], &[])?)?])?;
    if !rt::truthy(&v_words) {
        return Ok(V::None);
    }
    v_words = self::_with_wh(&[v_reading.clone(), v_words.clone()])?;
    v_typed = V::list({ let mut l170: Vec<V> = Vec::new();
    for x171 in rt::iter(&rt::split(&rt::str(&{ let o172 = v_text.clone(); if rt::truthy(&o172) { o172 } else { rt::k(K + 4 /*  */).clone() } }))?)? {
    let v_word = x171;
    l170.push(rt::lower(&rt::method(&v_word, "strip", &[rt::k(K + 49 /* .,!?;: */).clone()], &[])?)?);
    }
l170 });
    v_typed_aux = 'n173: {     for x174 in rt::iter(&v_typed)? {
    let v_word = x174;
    if !rt::contains(rt::k(K + 56), &v_word)? { continue; }
    break 'n173 v_word.clone();
    }
V::None };
    if rt::truthy(&v_typed_aux) {
        'l176: for x175 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
            let w177 = x175;
            let u177 = rt::unpack(&w177, 2)?;
            v_index = u177[0].clone();
            v_word = u177[1].clone();
            v_core = rt::lower(&rt::method(&v_word, "strip", &[rt::k(K + 49 /* .,!?;: */).clone()], &[])?)?;
            if (rt::contains(rt::k(K + 56), &v_core)? && !rt::eq(&v_core, &v_typed_aux)) {
                let w178 = rt::add(&v_typed_aux, &rt::slice(&v_word, &V::int(rt::len(&rt::method(&v_word, "strip", &[rt::k(K + 49 /* .,!?;: */).clone()], &[])?)?), &V::None, &V::None)?)?;
                rt::set_index(&v_words, &v_index, w178)?;
                break 'l176;
            }
        }
    }
    v_first = rt::lower(&rt::method(&rt::index(&v_words, &V::Int(0))?, "strip", &[rt::k(K + 10 /* .,!? */).clone()], &[])?)?;
    v_names = V::set({ let mut t179 = rt::Set::default();
    for x180 in rt::iter(&{ let o181 = rt::get(&v_reading, rt::k(K + 20 /* entities */))?; if rt::truthy(&o181) { o181 } else { V::list(vec![]) } })? {
    let v_entity = x180;
    if !rt::isa(&v_entity, &[B::dict]) { continue; }
    let y179 = rt::lower(&rt::strip(&{ let o182 = rt::get(&v_entity, rt::k(K + 21 /* text */))?; if rt::truthy(&o182) { o182 } else { rt::k(K + 4 /*  */).clone() } })?)?;
    rt::set_put(&mut t179, y179)?;
    }
t179 });
    if (rt::contains(&rt::g(n::G_AUX), &v_first)? || rt::contains(&rt::g(n::G_WH), &v_first)? || rt::contains(&rt::g(n::G_DROPPED_SUBJECT), &v_first)?) {
        v_words = self::_flip(&[v_words.clone(), V::Bool(true)])?;
        if (rt::contains(&rt::g(n::G_DROPPED_SUBJECT), &v_first)? && !rt::eq_str(&rt::get(&v_reading, rt::k(K + 16 /* kind */))?, "question")) {
            v_words = self::_with_you(&[v_words.clone()])?;
            v_said = rt::method(rt::k(K + 7 /*   */), "join", &[self::_embed(&[v_words.clone(), v_names.clone()])?], &[])?;
            v_clause = v_said.clone();
        } else {
            v_said = rt::method(rt::k(K + 7 /*   */), "join", &[self::_embed(&[v_words.clone(), v_names.clone()])?], &[])?;
            v_clause = if rt::contains(&rt::g(n::G_AUX), &v_first)? { rt::add(rt::k(K + 64 /* whether  */), &v_said)? } else { v_said.clone() };
        }
    } else {
        v_clause = crate::memory::_from_the_bot(&[rt::method(rt::k(K + 7 /*   */), "join", &[self::_flip(&[rt::split(&crate::memory::_to_the_bot(&[rt::method(rt::k(K + 7 /*   */), "join", &[v_words.clone()], &[])?])?)?, V::Bool(false)])?], &[])?])?;
    }
    v_clause = self::_conditional(&[v_clause.clone()])?;
    v_clause = self::_keep_possessives(&[v_clause.clone(), v_clean.clone()])?;
    if rt::eq_str(&rt::get(&v_reading, rt::k(K + 16 /* kind */))?, "question") {
        v_core = V::set({ let mut t183 = rt::Set::default();
        for x184 in rt::iter(&rt::split(&v_clause)?)? {
        let v_word = x184;
        let y183 = rt::lower(&rt::method(&v_word, "strip", &[rt::k(K + 49 /* .,!?;: */).clone()], &[])?)?;
        rt::set_put(&mut t183, y183)?;
        }
t183 });
        v_opening = rt::index(&{ let o185 = rt::split(&v_clause)?; if rt::truthy(&o185) { o185 } else { V::list(vec![rt::k(K + 4 /*  */).clone()]) } }, &V::Int(0))?;
        if (!rt::meets(&v_core, &rt::bit_or(&rt::g(n::G_AUX), &rt::g(n::G_WH))?)? && !rt::truthy(&self::_is_wh(&[v_opening.clone()])?) && !rt::contains(&v_core, rt::k(K + 65 /* whether */))?) {
            return Ok(V::None);
        }
    }
    v_clause = self::_numbers(&[v_text.clone(), v_clause.clone()])?;
    v_clause = crate::memory::facts::no_tone(&[v_clause.clone()])?;
    if !rt::truthy(&v_clause) {
        return Ok(V::None);
    }
    return Ok({ let o186 = self::_restore_case(&[v_text.clone(), rt::method(&v_clause, "strip", &[rt::k(K + 54 /*  ,;: */).clone()], &[])?])?; if rt::truthy(&o186) { o186 } else { V::None } });
}
static SIG_restate: rt::Sig = rt::Sig { name: "restate", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn _past(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_core = V::Undef;
    let mut v_suffix = V::Undef;
    v_core = rt::method(&v_word, "strip", &[rt::k(K + 49 /* .,!?;: */).clone()], &[])?;
    v_suffix = rt::slice(&v_word, &V::int(rt::len(&v_core)?), &V::None, &V::None)?;
    if rt::contains(&rt::g(n::G_PAST), &v_core)? {
        return Ok(rt::add(&rt::index(&rt::g(n::G_PAST), &v_core)?, &v_suffix)?);
    }
    if (!rt::truthy(&v_core) || !rt::truthy(&rt::method(&rt::slice(&v_core, &V::Int(-1), &V::None, &V::None)?, "isalpha", &[], &[])?)) {
        return Ok(v_word.clone());
    }
    if rt::truthy(&rt::method(&v_core, "endswith", &[rt::k(K + 66 /* e */).clone()], &[])?) {
        return Ok(rt::add(&rt::add(&v_core, rt::k(K + 67 /* d */))?, &v_suffix)?);
    }
    if (rt::gt(&V::int(rt::len(&v_core)?), &V::Int(2))? && rt::truthy(&rt::method(&v_core, "endswith", &[rt::k(K + 68 /* y */).clone()], &[])?) && !rt::contains(rt::k(K + 69 /* aeiou */), &rt::index(&v_core, &V::Int(-2))?)?) {
        return Ok(rt::add(&rt::add(&rt::slice(&v_core, &V::None, &V::Int(-1), &V::None)?, rt::k(K + 70 /* ied */))?, &v_suffix)?);
    }
    return Ok(rt::add(&rt::add(&v_core, rt::k(K + 71 /* ed */))?, &v_suffix)?);
}
static SIG__past: rt::Sig = rt::Sig { name: "_past", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The verb form that goes with the subject once "do/does/did" is dropped.
pub fn _agree(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_verb = a[0].clone();
    let mut v_aux = a[1].clone();
    if rt::eq_str(&v_aux, "did") {
        return Ok(self::_past(&[v_verb.clone()])?);
    }
    if rt::eq_str(&v_aux, "does") {
        return Ok(self::_third(&[v_verb.clone()])?);
    }
    return Ok(v_verb.clone());
}
static SIG__agree: rt::Sig = rt::Sig { name: "_agree", params: &["verb", "aux"], positional: 2, vararg: false, kwarg: false };

/// A base verb in the third person: "need" -> "needs", "try" -> "tries", "have" -> "has".
///
/// A do/does question takes the base form, so nothing here is already inflected except the
/// irregulars; "need" ends in -ed and must still become "needs".
pub fn _third(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_verb = a[0].clone();
    let mut v_core = V::Undef;
    let mut v_suffix = V::Undef;
    let mut v_low = V::Undef;
    v_core = rt::method(&v_verb, "strip", &[rt::k(K + 49 /* .,!?;: */).clone()], &[])?;
    v_suffix = rt::slice(&v_verb, &V::int(rt::len(&v_core)?), &V::None, &V::None)?;
    v_low = rt::lower(&v_core)?;
    if (!rt::truthy(&v_core) || !rt::truthy(&rt::method(&rt::slice(&v_core, &V::Int(-1), &V::None, &V::None)?, "isalpha", &[], &[])?)) {
        return Ok(v_verb.clone());
    }
    if rt::contains(&rt::g(n::G_THIRD), &v_low)? {
        return Ok(rt::add(&rt::index(&rt::g(n::G_THIRD), &v_low)?, &v_suffix)?);
    }
    if rt::contains(&rt::g(n::G_AUX), &v_low)? {
        return Ok(v_verb.clone());
    }
    if rt::truthy(&rt::method(&v_low, "endswith", &[rt::k(K + 74).clone()], &[])?) {
        return Ok(rt::add(&rt::add(&v_core, rt::k(K + 75 /* es */))?, &v_suffix)?);
    }
    if (rt::gt(&V::int(rt::len(&v_low)?), &V::Int(2))? && rt::truthy(&rt::method(&v_low, "endswith", &[rt::k(K + 68 /* y */).clone()], &[])?) && !rt::contains(rt::k(K + 69 /* aeiou */), &rt::index(&v_low, &V::Int(-2))?)?) {
        return Ok(rt::add(&rt::add(&rt::slice(&v_core, &V::None, &V::Int(-1), &V::None)?, rt::k(K + 76 /* ies */))?, &v_suffix)?);
    }
    return Ok(rt::add(&rt::add(&v_core, rt::k(K + 23 /* s */))?, &v_suffix)?);
}
static SIG__third: rt::Sig = rt::Sig { name: "_third", params: &["verb"], positional: 1, vararg: false, kwarg: false };

/// An "if" question is said back as what happens in that case: "if i stuff it" ->
/// "what happens if you stuff it".
pub fn _conditional(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    if rt::truthy(&rt::method(&v_clause, "startswith", &[rt::k(K + 77 /* if  */).clone()], &[])?) {
        return Ok(rt::add(rt::k(K + 78 /* what happens  */), &v_clause)?);
    }
    return Ok(v_clause.clone());
}
static SIG__conditional: rt::Sig = rt::Sig { name: "_conditional", params: &["clause"], positional: 1, vararg: false, kwarg: false };

/// Put back the capitals the reading lowers: "priya" -> "Priya", "leeds" -> "Leeds".
pub fn _restore_case(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_clause = a[1].clone();
    let mut v_typed = V::Undef;
    let mut v_capitals = V::Undef;
    let mut v_out = V::Undef;
    let mut v_word = V::Undef;
    let mut v_core = V::Undef;
    v_typed = V::list({ let mut l187: Vec<V> = Vec::new();
    for x188 in rt::iter(&rt::split(&rt::str(&{ let o189 = v_text.clone(); if rt::truthy(&o189) { o189 } else { rt::k(K + 4 /*  */).clone() } }))?)? {
    let v_w = x188;
    l187.push(rt::method(&v_w, "strip", &[rt::k(K + 49 /* .,!?;: */).clone()], &[])?);
    }
l187 });
    v_capitals = V::set({ let mut t190 = rt::Set::default();
    for x191 in rt::iter(&rt::slice(&v_typed, &V::Int(1), &V::None, &V::None)?)? {
    let v_w = x191;
    if !rt::truthy(&rt::method(&rt::slice(&v_w, &V::None, &V::Int(1), &V::None)?, "isupper", &[], &[])?) { continue; }
    let y190 = rt::lower(&v_w)?;
    rt::set_put(&mut t190, y190)?;
    }
t190 });
    v_out = V::list(vec![]);
    'l193: for x192 in rt::iter(&rt::split(&v_clause)?)? {
        v_word = x192;
        v_core = rt::method(&v_word, "strip", &[rt::k(K + 49 /* .,!?;: */).clone()], &[])?;
        let _ = rt::method(&v_out, "append", &[if rt::contains(&v_capitals, &v_core)? { rt::add(&self::_capital(&[v_core.clone()])?, &rt::slice(&v_word, &V::int(rt::len(&v_core)?), &V::None, &V::None)?)? } else { v_word.clone() }], &[])?;
    }
    return Ok(rt::method(rt::k(K + 7 /*   */), "join", &[v_out.clone()], &[])?);
}
static SIG__restore_case: rt::Sig = rt::Sig { name: "_restore_case", params: &["text", "clause"], positional: 2, vararg: false, kwarg: false };

pub fn _capital(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(if rt::truthy(&v_text) { rt::add(&rt::method(&rt::slice(&v_text, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_text, &V::Int(1), &V::None, &V::None)?)? } else { v_text.clone() });
}
static SIG__capital: rt::Sig = rt::Sig { name: "_capital", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The things the chat is holding, newest first, as phrases the bot can name.
///
/// `about` answers with the one thing the conversation is on. A person apologising for the shape
/// of the chat ("sorry i keep jumping about", "sorry for jumping between things") is asking,
/// underneath it, whether the bot still has hold of what they brought - so this walks the same
/// readings over the chat and collects the two or three things said, newest first: "your sister,
/// the mince and your manager".
///
/// Each phrase comes from `about` on the chat up to that turn, so this adds no second reading of
/// a line; a phrase whose head is a verb ("the keeps") is dropped, and a repeated one is said
/// once. Nothing here writes to memory or answers a turn.
pub fn on_the_table(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_limit = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_recent = V::Undef;
    let mut v_out = V::Undef;
    let mut v_misses = V::Undef;
    let mut v_size = V::Undef;
    let mut v_shorter = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_head = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 1 /* turns */))? } else { V::None };
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(V::list(vec![]));
    }
    v_recent = rt::slice(&v_turns, &rt::neg(&rt::g(n::G_ON_THE_TABLE_TURNS))?, &V::None, &V::None)?;
    v_out = V::list(vec![]);
    v_misses = V::Int(0);
    'l195: for x194 in rt::iter(&rt::b(B::range, &[V::int(rt::len(&v_recent)?), V::Int(0), V::Int(-1)], &[])?)? {
        v_size = x194;
        v_shorter = rt::b(B::dict, &[v_memory.clone()], &[])?;
        let w196 = rt::slice(&v_recent, &V::None, &v_size, &V::None)?;
        rt::set_index(&v_shorter, rt::k(K + 1 /* turns */), w196)?;
        v_phrase = self::about(&[v_shorter.clone(), V::None])?;
        if !rt::truthy(&v_phrase) {
            continue 'l195;
        }
        v_head = rt::method(&rt::index(&{ let o197 = rt::split(&v_phrase)?; if rt::truthy(&o197) { o197 } else { V::list(vec![rt::k(K + 4 /*  */).clone()]) } }, &V::Int(-1))?, "strip", &[rt::k(K + 10 /* .,!? */).clone()], &[])?;
        if rt::contains(&rt::g(n::G_NOT_A_THING), &v_head)? {
            continue 'l195;
        }
        if !rt::truthy(&self::_said_in_the_chat(&[v_phrase.clone(), rt::slice(&v_recent, &V::None, &v_size, &V::None)?])?) {
            continue 'l195;
        }
        if { let mut r198 = false;
        'g198: for x199 in rt::iter(&v_out)? {
        let v_one = x199;
        if rt::eq(&rt::lower(&v_phrase)?, &rt::lower(&v_one)?) { r198 = true; break 'g198; }
        }
r198 } {
            let z200 = V::Int(1);
            rt::iadd(&mut v_misses, &z200)?;
            if rt::ge(&v_misses, &rt::g(n::G_ON_THE_TABLE_MISSES))? {
                break 'l195;
            }
            continue 'l195;
        }
        let _ = rt::method(&v_out, "append", &[v_phrase.clone()], &[])?;
        v_misses = V::Int(0);
        if rt::ge(&V::int(rt::len(&v_out)?), &v_limit)? {
            break 'l195;
        }
    }
    return Ok(v_out.clone());
}
static SIG_on_the_table: rt::Sig = rt::Sig { name: "on_the_table", params: &["memory", "limit"], positional: 2, vararg: false, kwarg: false };

/// True when the phrase's words sit side by side in something the person said.
///
/// The phrase is built from the reading, so it can join words the chat only had apart ("the"
/// from one place, "leaks" from another). A thing on the table has to be a thing they said:
/// the check is a run of words, with the store's "your" put back to their "my".
pub fn _said_in_the_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    let mut v_turns = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_head = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_text = V::Undef;
    let mut v_said = V::Undef;
    let mut v_run = V::Undef;
    let mut v_start = V::Undef;
    let mut v_entity = V::Undef;
    v_words = rt::split(&rt::lower(&rt::str(&{ let o201 = v_phrase.clone(); if rt::truthy(&o201) { o201 } else { rt::k(K + 4 /*  */).clone() } }))?)?;
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(false));
    }
    if rt::eq_str(&rt::index(&v_words, &V::Int(0))?, "your") {
        v_words = rt::add(&V::list(vec![rt::k(K + 79 /* my */).clone()]), &rt::slice(&v_words, &V::Int(1), &V::None, &V::None)?)?;
    }
    v_head = rt::index(&v_words, &V::Int(-1))?;
    'l203: for x202 in rt::iter(&v_turns)? {
        v_turn = x202;
        v_text = if rt::isa(&v_turn, &[B::dict]) { rt::get(&v_turn, rt::k(K + 2 /* user */))? } else { V::None };
        if !rt::isa(&v_text, &[B::str]) {
            continue 'l203;
        }
        v_said = rt::split(&rt::lower(&v_text)?)?;
        v_run = V::int(rt::len(&v_words)?);
        'l205: for x204 in rt::iter(&rt::b(B::range, &[rt::add(&rt::sub(&V::int(rt::len(&v_said)?), &v_run)?, &V::Int(1))?], &[])?)? {
            v_start = x204;
            if rt::eq(&rt::slice(&v_said, &v_start, &rt::add(&v_start, &v_run)?, &V::None)?, &v_words) {
                return Ok(V::Bool(true));
            }
        }
        if rt::contains(&rt::g(n::G_VERB_WORDS), &v_head)? {
            continue 'l203;
        }
        'l209: for x206 in rt::iter(&{ let o207 = rt::get(&crate::understanding::understand(&[v_text.clone(), V::dict(rt::Dict::default())])?, rt::k(K + 20 /* entities */))?; if rt::truthy(&o207) { o207 } else { rt::k(K + 29).clone() } })? {
            v_entity = x206;
            if !rt::contains(rt::k(K + 80), &rt::get(&v_entity, rt::k(K + 32 /* type */))?)? {
                continue 'l209;
            }
            if !rt::eq(&rt::lower(&{ let o210 = rt::get(&v_entity, rt::k(K + 21 /* text */))?; if rt::truthy(&o210) { o210 } else { rt::k(K + 4 /*  */).clone() } })?, &v_head) {
                continue 'l209;
            }
            if rt::truthy(&self::_said_as_a_state(&[v_head.clone(), v_text.clone()])?) {
                continue 'l209;
            }
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__said_in_the_chat: rt::Sig = rt::Sig { name: "_said_in_the_chat", params: &["phrase", "turns"], positional: 2, vararg: false, kwarg: false };

/// True when every time the chat said this word, it was after a copula: "im skint".
pub fn _said_as_a_state(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_head = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_seen = V::Undef;
    let mut v_i = V::Undef;
    let mut v_word = V::Undef;
    let mut v_j = V::Undef;
    v_said = rt::split(&rt::method(&rt::lower(&v_text)?, "replace", &[rt::k(K + 48 /* ’ */).clone(), rt::k(K + 5 /* ' */).clone()], &[])?)?;
    v_seen = V::Bool(false);
    'l212: for x211 in rt::iter(&rt::b(B::enumerate, &[v_said.clone()], &[])?)? {
        let w213 = x211;
        let u213 = rt::unpack(&w213, 2)?;
        v_i = u213[0].clone();
        v_word = u213[1].clone();
        if !rt::eq(&rt::method(&v_word, "strip", &[rt::k(K + 81 /* .,!?;:\"' */).clone()], &[])?, &v_head) {
            continue 'l212;
        }
        v_seen = V::Bool(true);
        v_j = rt::sub(&v_i, &V::Int(1))?;
        'l214: loop {
            if !(rt::ge(&v_j, &V::Int(0))? && rt::contains(&rt::g(n::G_STATE_FILLER), &rt::method(&rt::index(&v_said, &v_j)?, "strip", &[rt::k(K + 81 /* .,!?;:\"' */).clone()], &[])?)?) { break 'l214; }
            let z215 = V::Int(1);
            rt::isub(&mut v_j, &z215)?;
        }
        if (rt::lt(&v_j, &V::Int(0))? || !rt::contains(&rt::g(n::G_COPULA), &rt::method(&rt::index(&v_said, &v_j)?, "strip", &[rt::k(K + 81 /* .,!?;:\"' */).clone()], &[])?)?) {
            return Ok(V::Bool(false));
        }
    }
    return Ok(v_seen.clone());
}
static SIG__said_as_a_state: rt::Sig = rt::Sig { name: "_said_as_a_state", params: &["head", "text"], positional: 2, vararg: false, kwarg: false };

/// The things as one clause: "your sister, the mince and your manager".
///
/// Empty when there is nothing to name, so a caller can tell a chat with something on the table
/// from one without: the reply that lists the things is only honest when the store has them.
pub fn in_a_list(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrases = a[0].clone();
    let mut v_items = V::Undef;
    v_items = V::list({ let mut l216: Vec<V> = Vec::new();
    for x217 in rt::iter(&{ let o218 = v_phrases.clone(); if rt::truthy(&o218) { o218 } else { V::list(vec![]) } })? {
    let v_one = x217;
    if !rt::truthy(&rt::strip(&rt::str(&v_one))?) { continue; }
    l216.push(rt::strip(&rt::str(&v_one))?);
    }
l216 });
    if !rt::truthy(&v_items) {
        return Ok(rt::k(K + 4 /*  */).clone());
    }
    if rt::eq(&V::int(rt::len(&v_items)?), &V::Int(1)) {
        return Ok(rt::index(&v_items, &V::Int(0))?);
    }
    return Ok(rt::add(&rt::add(&rt::method(rt::k(K + 82 /* ,  */), "join", &[rt::slice(&v_items, &V::None, &V::Int(-1), &V::None)?], &[])?, rt::k(K + 83 /*  and  */))?, &rt::index(&v_items, &V::Int(-1))?)?);
}
static SIG_in_a_list: rt::Sig = rt::Sig { name: "in_a_list", params: &["phrases"], positional: 1, vararg: false, kwarg: false };

/// Where in `user_lines` the newest line that names the thing we are on sits, or None.
///
/// `about` reads the phrase out of that line; this is the same search, keeping the position so a
/// caller can tell an ask about the thing we are on from one asked two subjects ago.
pub fn topic_index(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_skip = a[1].clone();
    let mut v_keep = V::Undef;
    let mut v_index = V::Undef;
    let mut v_text = V::Undef;
    let mut v_reading = V::Undef;
    let mut v_require_entity = V::Undef;
    v_keep = V::list(vec![]);
    'l220: for x219 in rt::iter(&rt::b(B::enumerate, &[self::user_lines(&[v_memory.clone()])?], &[])?)? {
        let w221 = x219;
        let u221 = rt::unpack(&w221, 2)?;
        v_index = u221[0].clone();
        let w222 = u221[1].clone();
        let u222 = rt::unpack(&w222, 2)?;
        v_text = u222[0].clone();
        v_reading = u222[1].clone();
        if (rt::truthy(&self::_is_thin(&[v_reading.clone()])?) || rt::truthy(&self::_is_memory_line(&[v_reading.clone()])?)) {
            continue 'l220;
        }
        if rt::truthy(&self::_asks_about_the_chat(&[v_text.clone(), v_memory.clone(), v_skip.clone()])?) {
            continue 'l220;
        }
        let _ = rt::method(&v_keep, "append", &[V::tuple(vec![v_index.clone(), v_text.clone(), v_reading.clone()])], &[])?;
    }
    'l224: for x223 in rt::iter(rt::k(K + 84))? {
        v_require_entity = x223;
        'l226: for x225 in rt::iter(&rt::b(B::reversed, &[v_keep.clone()], &[])?)? {
            let w227 = x225;
            let u227 = rt::unpack(&w227, 3)?;
            v_index = u227[0].clone();
            v_text = u227[1].clone();
            v_reading = u227[2].clone();
            if (rt::truthy(&v_require_entity) && !rt::truthy(&self::_named_entities(&[v_reading.clone()])?)) {
                continue 'l226;
            }
            if (!rt::truthy(&v_require_entity) && (rt::eq_str(&rt::get(&v_reading, rt::k(K + 12 /* intent */))?, "feeling") || rt::eq_str(&rt::get(&v_reading, rt::k(K + 18 /* topic_own */))?, "feelings"))) {
                continue 'l226;
            }
            if rt::truthy(&self::_phrase_for(&[v_text.clone(), v_reading.clone(), V::Bool(false)])?) {
                return Ok(v_index.clone());
            }
        }
    }
    return Ok(V::None);
}
static SIG_topic_index: rt::Sig = rt::Sig { name: "topic_index", params: &["memory", "skip"], positional: 2, vararg: false, kwarg: false };

/// The last thing the user asked, restated, or None.
///
/// `not_before` is a `user_lines` position: an ask older than that was asked about something
/// else, and saying it back beside the thing we are on now is a claim about them they never made
/// ("we were on the bathroom — you asked how long it will take", from a cake two subjects ago).
pub fn last_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_skip = a[1].clone();
    let mut v_not_before = a[2].clone();
    let mut v_lines = V::Undef;
    let mut v_index = V::Undef;
    let mut v_text = V::Undef;
    let mut v_reading = V::Undef;
    let mut v_said = V::Undef;
    v_lines = self::user_lines(&[v_memory.clone()])?;
    'l229: for x228 in rt::iter(&rt::b(B::range, &[rt::sub(&V::int(rt::len(&v_lines)?), &V::Int(1))?, V::Int(-1), V::Int(-1)], &[])?)? {
        v_index = x228;
        if (!rt::is_none(&v_not_before) && rt::lt(&v_index, &v_not_before)?) {
            break 'l229;
        }
        let w230 = rt::index(&v_lines, &v_index)?;
        let u230 = rt::unpack(&w230, 2)?;
        v_text = u230[0].clone();
        v_reading = u230[1].clone();
        if (rt::truthy(&self::_is_memory_line(&[v_reading.clone()])?) || rt::truthy(&self::_asks_about_the_chat(&[v_text.clone(), v_memory.clone(), v_skip.clone()])?)) {
            continue 'l229;
        }
        if (rt::eq_str(&rt::get(&v_reading, rt::k(K + 16 /* kind */))?, "question") || rt::contains(&v_text, rt::k(K + 58 /* ? */))?) {
            v_said = self::restate(&[v_text.clone()])?;
            if rt::truthy(&v_said) {
                return Ok(v_said.clone());
            }
        }
    }
    return Ok(V::None);
}
static SIG_last_ask: rt::Sig = rt::Sig { name: "last_ask", params: &["memory", "skip", "not_before"], positional: 3, vararg: false, kwarg: false };

/// True when the whole line is a detail about something already on the table.
pub fn _only_a_detail(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_got = V::Undef;
    let mut v_words = V::Undef;
    v_line = rt::method(&rt::method(rt::k(K + 7 /*   */), "join", &[rt::split(&rt::str(&{ let o231 = v_text.clone(); if rt::truthy(&o231) { o231 } else { rt::k(K + 4 /*  */).clone() } }))?], &[])?, "strip", &[rt::k(K + 85 /*  .!? */).clone()], &[])?;
    v_rest = rt::method(&rt::g(n::G_DETAIL_OPENER), "sub", &[rt::k(K + 4 /*  */).clone(), v_line.clone()], &[])?;
    if rt::eq(&v_rest, &v_line) {
        return Ok(V::Bool(false));
    }
    v_got = crate::memory::detail::the_detail(&[v_line.clone()])?;
    if !rt::truthy(&v_got) {
        return Ok(V::Bool(false));
    }
    v_words = { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["t"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_t = a[0].clone();
    Ok(V::list({ let mut l232: Vec<V> = Vec::new();
    for x233 in rt::iter(&rt::split(&rt::str(&{ let o234 = v_t.clone(); if rt::truthy(&o234) { o234 } else { rt::k(K + 4 /*  */).clone() } }))?)? {
    let v_w = x233;
    l232.push(rt::lower(&v_w)?);
    }
l232 }))
}) };
    return Ok(V::Bool(rt::eq(&rt::call(&v_words.clone(), &[v_got.clone()], &[])?, &rt::call(&v_words.clone(), &[v_rest.clone()], &[])?)));
}
static SIG__only_a_detail: rt::Sig = rt::Sig { name: "_only_a_detail", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The last substantial thing the user told the bot, restated, or None.
///
/// A closing is walked past: "night" after a chat about a knee is not what the chat was on,
/// and handing it back as the last thing said ("you are off to bed") answers a question nobody
/// asked while the real line sat one turn back.
///
/// Where that walk stepped over a closing, the chat had already ended, and the thing the chat
/// was on is the better answer ("we were on the deposit" rather than "you said work is mad at
/// the moment", which is only what was said just before they went to bed). So nothing is handed
/// back then, and the caller falls through to the subject it already knows.
pub fn last_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_skip = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_past_a_closing = V::Undef;
    let w235 = self::last_said_past_closings(&[v_memory.clone(), v_skip.clone()])?;
    let u235 = rt::unpack(&w235, 2)?;
    v_said = u235[0].clone();
    v_past_a_closing = u235[1].clone();
    if (rt::truthy(&v_past_a_closing) && rt::truthy(&v_said) && rt::truthy(&self::about(&[v_memory.clone(), v_skip.clone()])?)) {
        return Ok(V::None);
    }
    return Ok(v_said.clone());
}
static SIG_last_said: rt::Sig = rt::Sig { name: "last_said", params: &["memory", "skip"], positional: 2, vararg: false, kwarg: false };

/// The last thing said, plus whether a closing had to be walked past to reach it.
///
/// A recap that had to step over "ok goodnight" is answering about a chat that ended, so the
/// subject the chat was on ("we were on the deposit") is the better thing to hand back than the
/// last line before the closing. A recap with nothing to step over answers with the last line.
pub fn last_said_past_closings(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_skip = a[1].clone();
    let mut v_past_a_closing = V::Undef;
    let mut v_text = V::Undef;
    let mut v_reading = V::Undef;
    let mut v_said = V::Undef;
    v_past_a_closing = V::Bool(false);
    'l237: for x236 in rt::iter(&rt::b(B::reversed, &[self::user_lines(&[v_memory.clone()])?], &[])?)? {
        let w238 = x236;
        let u238 = rt::unpack(&w238, 2)?;
        v_text = u238[0].clone();
        v_reading = u238[1].clone();
        if (rt::truthy(&self::_is_thin(&[v_reading.clone()])?) || rt::eq_str(&rt::get(&v_reading, rt::k(K + 16 /* kind */))?, "question") || rt::truthy(&self::_is_memory_line(&[v_reading.clone()])?)) {
            continue 'l237;
        }
        if rt::truthy(&self::signs_off(&[v_text.clone()])?) {
            v_past_a_closing = V::Bool(true);
            continue 'l237;
        }
        if rt::truthy(&self::_asks_about_the_chat(&[v_text.clone(), v_memory.clone(), v_skip.clone()])?) {
            continue 'l237;
        }
        if rt::truthy(&self::_only_a_detail(&[v_text.clone()])?) {
            continue 'l237;
        }
        v_said = self::restate(&[v_text.clone()])?;
        if rt::truthy(&v_said) {
            return Ok(V::tuple(vec![v_said.clone(), v_past_a_closing.clone()]));
        }
    }
    return Ok(V::tuple(vec![V::None, v_past_a_closing.clone()]));
}
static SIG_last_said_past_closings: rt::Sig = rt::Sig { name: "last_said_past_closings", params: &["memory", "skip"], positional: 2, vararg: false, kwarg: false };

/// The things and places the user has named, newest first, each used once.
pub fn named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_limit = a[1].clone();
    let mut v_out = V::Undef;
    let mut v__text = V::Undef;
    let mut v_reading = V::Undef;
    let mut v_entity = V::Undef;
    let mut v_name = V::Undef;
    v_out = V::list(vec![]);
    'l240: for x239 in rt::iter(&rt::b(B::reversed, &[self::user_lines(&[v_memory.clone()])?], &[])?)? {
        let w241 = x239;
        let u241 = rt::unpack(&w241, 2)?;
        v__text = u241[0].clone();
        v_reading = u241[1].clone();
        'l244: for x242 in rt::iter(&{ let o243 = rt::get(&v_reading, rt::k(K + 20 /* entities */))?; if rt::truthy(&o243) { o243 } else { V::list(vec![]) } })? {
            v_entity = x242;
            if !rt::isa(&v_entity, &[B::dict]) {
                continue 'l244;
            }
            v_name = rt::strip(&{ let o245 = rt::get(&v_entity, rt::k(K + 21 /* text */))?; if rt::truthy(&o245) { o245 } else { rt::k(K + 4 /*  */).clone() } })?;
            if (rt::eq_str(&rt::get(&v_entity, rt::k(K + 32 /* type */))?, "thing") || !rt::truthy(&v_name) || rt::contains(&rt::g(n::G_WEAK), &rt::lower(&v_name)?)?) {
                continue 'l244;
            }
            if (rt::contains(&rt::g(n::G_FLIP), &rt::lower(&v_name)?)? || rt::le(&V::int(rt::len(&rt::method(&v_name, "strip", &[rt::k(K + 87 /* ., */).clone()], &[])?)?), &V::Int(2))?) {
                continue 'l244;
            }
            if rt::truthy(&rt::method(&rt::lower(&v_name)?, "startswith", &[rt::k(K + 34 /* my  */).clone()], &[])?) {
                v_name = rt::add(rt::k(K + 35 /* your  */), &rt::slice(&v_name, &V::Int(3), &V::None, &V::None)?)?;
            }
            if rt::contains(&rt::generator({ let mut l246: Vec<V> = Vec::new();
            for x247 in rt::iter(&v_out)? {
            let v_n = x247;
            l246.push(rt::lower(&v_n)?);
            }
l246 }), &rt::lower(&v_name)?)? {
                continue 'l244;
            }
            let _ = rt::method(&v_out, "append", &[v_name.clone()], &[])?;
            if rt::ge(&V::int(rt::len(&v_out)?), &v_limit)? {
                return Ok(v_out.clone());
            }
        }
    }
    return Ok(v_out.clone());
}
static SIG_named: rt::Sig = rt::Sig { name: "named", params: &["memory", "limit"], positional: 2, vararg: false, kwarg: false };

/// The verdict said again, or None.
///
/// "is that alright" after "No: a satay is made with nuts, and that is off the table for you"
/// got the ack pool: *Sounds good.* The bot agreed with a plan it had just ruled out, and the
/// person is left thinking the satay is fine. A check with no subject of its own is about the
/// answer the bot just gave, so the answer holds: the same direction, and the reason it gave,
/// in a sentence short enough to be an answer to a yes-or-no question rather than a repeat.
///
/// Only a line that names nothing and asks nothing else gets here, and only when the bot's last
/// line was a verdict with a reason in it. Everything else is left to the modules that answered
/// it before, so this can add a reply and never take one away.
pub fn checking_the_verdict(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_verdict = V::Undef;
    let mut v_reason = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    v_said = rt::method(&rt::method(rt::k(K + 7 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o248 = v_text.clone(); if rt::truthy(&o248) { o248 } else { rt::k(K + 4 /*  */).clone() } }))?)?], &[])?, "strip", &[rt::k(K + 13 /*  .!?, */).clone()], &[])?;
    if (!rt::truthy(&v_said) || rt::gt(&V::int(rt::len(&rt::split(&v_said)?)?), &V::Int(9))? || !rt::truthy(&rt::method(&rt::g(n::G_CHECK_VERDICT), "match", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_turns = rt::get(&v_memory, rt::k(K + 1 /* turns */))?;
    v_last = rt::k(K + 4 /*  */).clone();
    if (rt::isa(&v_turns, &[B::list]) && rt::truthy(&v_turns)) {
        v_last = rt::strip(&rt::str(&{ let o249 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 88 /* bot */))?; if rt::truthy(&o249) { o249 } else { rt::k(K + 4 /*  */).clone() } }))?;
    }
    v_verdict = rt::method(&rt::g(n::G_VERDICT_SAID), "match", &[v_last.clone()], &[])?;
    if !rt::truthy(&v_verdict) {
        return Ok(V::None);
    }
    v_reason = self::_first_clause(&[rt::method(&v_verdict, "group", &[V::Int(2)], &[])?, V::Int(13)])?;
    if !rt::truthy(&v_reason) {
        return Ok(V::None);
    }
    if rt::eq_str(&rt::lower(&rt::method(&v_verdict, "group", &[V::Int(1)], &[])?)?, "yes") {
        return Ok(rt::method(&self::_next_frame(&[rt::g(n::G_YES_FRAMES), rt::g(n::G_YES_USED), v_last.clone()])?, "format", &[], &[("reason", v_reason.clone())])?);
    }
    return Ok(rt::method(&self::_next_frame(&[rt::g(n::G_NO_FRAMES), rt::g(n::G_NO_USED), v_last.clone()])?, "format", &[], &[("reason", v_reason.clone())])?);
}
static SIG_checking_the_verdict: rt::Sig = rt::Sig { name: "checking_the_verdict", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The answer on screen confirmed, or None.
///
/// Only for a line that asks nothing else, and only when the answer on screen is a fact: the
/// turn before it was answered from a knowledge entry, or it is a confirmation this function
/// itself gave (a check asked twice is answered, not parroted). A store line, an echo or a
/// question back is not a fact to confirm, so those lines keep the reply they had.
///
/// The answer is not read out again. The arbiter passes over a reply that says the last answer
/// again behind a nod, and rightly: the person has those words in front of them. What they are
/// asking for is the bot standing behind them.
pub fn checking_a_fact(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_answer = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    v_said = rt::method(&rt::method(rt::k(K + 7 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o250 = v_text.clone(); if rt::truthy(&o250) { o250 } else { rt::k(K + 4 /*  */).clone() } }))?)?], &[])?, "strip", &[rt::k(K + 13 /*  .!?, */).clone()], &[])?;
    if (!rt::truthy(&v_said) || rt::gt(&V::int(rt::len(&rt::split(&v_said)?)?), &V::Int(7))? || !rt::truthy(&rt::method(&rt::g(n::G_CHECK_A_FACT), "match", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_turns = rt::get(&v_memory, rt::k(K + 1 /* turns */))?;
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(V::None);
    }
    v_last = if rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict]) { rt::index(&v_turns, &V::Int(-1))? } else { V::dict(rt::Dict::default()) };
    v_answer = rt::method(rt::k(K + 7 /*   */), "join", &[rt::split(&rt::str(&{ let o252 = rt::get(&v_last, rt::k(K + 88 /* bot */))?; if rt::truthy(&o252) { o252 } else { rt::k(K + 4 /*  */).clone() } }))?], &[])?;
    if (!rt::truthy(&v_answer) || rt::truthy(&rt::method(&v_answer, "endswith", &[rt::k(K + 58 /* ? */).clone()], &[])?)) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::_fact_from(&[v_answer.clone()])?) {
        if (rt::lt(&V::int(rt::len(&rt::split(&v_answer)?)?), &V::Int(8))? || rt::truthy(&rt::method(&rt::g(n::G_NO_FACT_SAID), "match", &[v_answer.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NOT_A_FACT), "search", &[v_answer.clone()], &[])?)) {
            return Ok(V::None);
        }
        let _ = rt::import_from(crate::memory::ID, "topics")?;
        if rt::is_none(&crate::memory::topics::an_entry_for(&[rt::str(&{ let o253 = rt::get(&v_last, rt::k(K + 2 /* user */))?; if rt::truthy(&o253) { o253 } else { rt::k(K + 4 /*  */).clone() } })])?) {
            return Ok(V::None);
        }
    }
    return Ok(self::_a_frame_not_said(&[rt::g(n::G_FACT_FRAMES), v_memory.clone()])?);
}
static SIG_checking_a_fact: rt::Sig = rt::Sig { name: "checking_a_fact", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the answer on screen is a confirmation this function gave a turn ago.
pub fn _fact_from(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_low = V::Undef;
    v_low = rt::lower(&v_answer)?;
    return Ok(V::Bool({ let mut r254 = false;
    'g254: for x255 in rt::iter(&rt::g(n::G_FACT_FRAMES))? {
    let v_frame = x255;
    if rt::truthy(&rt::method(&v_low, "startswith", &[rt::method(&rt::lower(&v_frame)?, "rstrip", &[rt::k(K + 55 /* . */).clone()], &[])?], &[])?) { r254 = true; break 'g254; }
    }
r254 }));
}
static SIG__fact_from: rt::Sig = rt::Sig { name: "_fact_from", params: &["answer"], positional: 1, vararg: false, kwarg: false };

/// The first of `frames` the bot has not said in this conversation yet.
///
/// A check asked a fourth time in a row would otherwise come back to the frame used first, and
/// the arbiter passes over a reply already on screen: the person would get the whole answer read
/// out again instead of a confirmation.
pub fn _a_frame_not_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_frames = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_said = V::Undef;
    let mut v_frame = V::Undef;
    let mut v_stem = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 1 /* turns */))? } else { V::None };
    v_said = rt::slice(&V::list({ let mut l256: Vec<V> = Vec::new();
    for x257 in rt::iter(&{ let o258 = v_turns.clone(); if rt::truthy(&o258) { o258 } else { V::list(vec![]) } })? {
    let v_turn = x257;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l256.push(rt::method(rt::k(K + 7 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o259 = rt::get(&v_turn, rt::k(K + 88 /* bot */))?; if rt::truthy(&o259) { o259 } else { rt::k(K + 4 /*  */).clone() } }))?)?], &[])?);
    }
l256 }), &V::Int(-6), &V::None, &V::None)?;
    'l261: for x260 in rt::iter(&v_frames)? {
        v_frame = x260;
        v_stem = rt::method(&rt::lower(&v_frame)?, "rstrip", &[rt::k(K + 55 /* . */).clone()], &[])?;
        if !{ let mut r262 = false;
        'g262: for x263 in rt::iter(&v_said)? {
        let v_line = x263;
        if rt::truthy(&rt::method(&v_line, "startswith", &[v_stem.clone()], &[])?) { r262 = true; break 'g262; }
        }
r262 } {
            return Ok(v_frame.clone());
        }
    }
    return Ok(rt::index(&v_frames, &V::Int(0))?);
}
static SIG__a_frame_not_said: rt::Sig = rt::Sig { name: "_a_frame_not_said", params: &["frames", "memory"], positional: 2, vararg: false, kwarg: false };

/// The frame this verdict is said in, moving on from the one the bot used last time.
pub fn _next_frame(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_frames = a[0].clone();
    let mut v_used = a[1].clone();
    let mut v_said = a[2].clone();
    let mut v_stem = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_going_to = V::Undef;
    v_stem = rt::lower(&rt::method(rt::k(K + 7 /*   */), "join", &[rt::split(&rt::str(&{ let o264 = v_said.clone(); if rt::truthy(&o264) { o264 } else { rt::k(K + 4 /*  */).clone() } }))?], &[])?)?;
    'l266: for x265 in rt::iter(&v_used)? {
        let w267 = x265;
        let u267 = rt::unpack(&w267, 2)?;
        v_lead = u267[0].clone();
        v_going_to = u267[1].clone();
        if rt::truthy(&rt::method(&v_stem, "startswith", &[v_lead.clone()], &[])?) {
            return Ok(rt::index(&v_frames, &v_going_to)?);
        }
    }
    return Ok(rt::index(&v_frames, &V::Int(0))?);
}
static SIG__next_frame: rt::Sig = rt::Sig { name: "_next_frame", params: &["frames", "used", "said"], positional: 3, vararg: false, kwarg: false };

/// The first reason in a verdict: "a satay is made with nuts" out of a two-sentence answer.
pub fn _first_clause(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_limit = a[1].clone();
    let mut v_cut = V::Undef;
    let mut v_words = V::Undef;
    v_said = rt::method(rt::k(K + 7 /*   */), "join", &[rt::split(&rt::str(&{ let o268 = v_said.clone(); if rt::truthy(&o268) { o268 } else { rt::k(K + 4 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(rt::k(K + 4 /*  */).clone());
    }
    v_cut = rt::index(&rt::b(B::re_split, &[rt::k(K + 90 /* (?<=[.!?])\\s|;\\s|,\\s+(?:and|so|but)\\s */).clone(), v_said.clone()], &[("maxsplit", V::Int(1))])?, &V::Int(0))?;
    v_cut = rt::method(&v_cut, "strip", &[rt::k(K + 91 /*  .,;: */).clone()], &[])?;
    v_words = rt::split(&v_cut)?;
    if rt::gt(&V::int(rt::len(&v_words)?), &v_limit)? {
        v_cut = rt::method(&rt::method(rt::k(K + 7 /*   */), "join", &[rt::slice(&v_words, &V::None, &v_limit, &V::None)?], &[])?, "rstrip", &[rt::k(K + 92 /* ,;: */).clone()], &[])?;
    }
    return Ok(v_cut.clone());
}
static SIG__first_clause: rt::Sig = rt::Sig { name: "_first_clause", params: &["said", "limit"], positional: 2, vararg: false, kwarg: false };

/// Whether this word is a participle, so what follows "i had" is the doing, not the thing.
pub fn _a_done_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    return Ok({ let o270 = rt::method(&v_word, "endswith", &[rt::k(K + 71 /* ed */).clone()], &[])?; if rt::truthy(&o270) { o270 } else { { let o269 = V::Bool(rt::contains(&rt::g(n::G_DONE_WORDS), &v_word)?); if rt::truthy(&o269) { o269 } else { V::Bool(rt::contains(&rt::g(n::G_IRREGULAR_PARTICIPLES), &v_word)?) } } } });
}
static SIG__a_done_word: rt::Sig = rt::Sig { name: "_a_done_word", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The word the report used for how it went, or "".
///
/// "i had a scan yesterday and it was fine" has already answered the ask, so the reply would be
/// asking the person to say again what they just said.
pub fn _the_verdict_they_gave(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_match = V::Undef;
    v_low = rt::method(rt::k(K + 7 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o271 = v_line.clone(); if rt::truthy(&o271) { o271 } else { rt::k(K + 4 /*  */).clone() } }))?)?], &[])?;
    v_match = rt::method(&rt::g(n::G_A_VERDICT), "search", &[v_low.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(rt::k(K + 4 /*  */).clone());
    }
    return Ok(rt::lower(&{ let o273 = rt::method(&v_match, "group", &[rt::k(K + 94 /* v */).clone()], &[])?; if rt::truthy(&o273) { o273 } else { { let o272 = rt::method(&v_match, "group", &[rt::k(K + 93 /* w */).clone()], &[])?; if rt::truthy(&o272) { o272 } else { rt::k(K + 4 /*  */).clone() } } } })?);
}
static SIG__the_verdict_they_gave: rt::Sig = rt::Sig { name: "_the_verdict_they_gave", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The thing the line says they had, did or went to, in a few words, or "".
///
/// "i had an interview today" is "interview", "i had a dentist appointment today" is "dentist
/// appointment", and "my first day at the new job was today" is "first day at the new job".
pub fn _the_thing_they_had(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_match = V::Undef;
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    let mut v_thing = V::Undef;
    v_low = rt::method(rt::k(K + 7 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o274 = v_line.clone(); if rt::truthy(&o274) { o274 } else { rt::k(K + 4 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_low) || !rt::truthy(&rt::method(&rt::g(n::G_HAPPENED), "search", &[v_low.clone()], &[])?)) {
        return Ok(rt::k(K + 4 /*  */).clone());
    }
    'l276: for x275 in rt::iter(&V::tuple(vec![rt::g(n::G_IT_WAS), rt::g(n::G_HAD_IT)]))? {
        v_pattern = x275;
        v_match = rt::method(&v_pattern, "search", &[v_low.clone()], &[])?;
        if !rt::truthy(&v_match) {
            continue 'l276;
        }
        v_words = V::list(vec![]);
        'l278: for x277 in rt::iter(&rt::split(&rt::method(&v_match, "group", &[rt::k(K + 86 /* thing */).clone()], &[])?)?)? {
            v_word = x277;
            if rt::contains(&rt::g(n::G_THING_END), &v_word)? {
                break 'l278;
            }
            let _ = rt::method(&v_words, "append", &[v_word.clone()], &[])?;
        }
        v_thing = rt::method(&rt::method(rt::k(K + 7 /*   */), "join", &[v_words.clone()], &[])?, "strip", &[rt::k(K + 95 /*  ,;:- */).clone()], &[])?;
        if (!rt::truthy(&v_thing) || rt::contains(&rt::g(n::G_NOT_THE_THING), &v_thing)?) {
            continue 'l276;
        }
        if (rt::truthy(&v_words) && rt::contains(&rt::g(n::G__A_THING_DONE), &rt::index(&v_words, &V::Int(0))?)?) {
            continue 'l276;
        }
        if { let mut r279 = false;
        'g279: for x280 in rt::iter(&v_words)? {
        let v_word = x280;
        if rt::contains(&rt::g(n::G_NEVER_A_THING_THAT_WENT), &v_word)? { r279 = true; break 'g279; }
        }
r279 } {
            continue 'l276;
        }
        if (rt::contains(&rt::g(n::G__A_STATE_ITSELF), &rt::index(&v_words, &V::Int(-1))?)? && !{ let mut r281 = false;
        'g281: for x282 in rt::iter(&v_words)? {
        let v_word = x282;
        if rt::contains(&rt::g(n::G__A_NAME_FOR_IT), &v_word)? { r281 = true; break 'g281; }
        }
r281 }) {
            continue 'l276;
        }
        if { let mut r283 = false;
        'g283: for x284 in rt::iter(&v_words)? {
        let v_word = x284;
        if rt::contains(&rt::g(n::G__A_DESCRIPTION), &v_word)? { r283 = true; break 'g283; }
        }
r283 } {
            continue 'l276;
        }
        if { let mut r285 = false;
        'g285: for x286 in rt::iter(&v_words)? {
        let v_word = x286;
        if rt::contains(&rt::g(n::G_THING_PARTICLE), &v_word)? { r285 = true; break 'g285; }
        }
r285 } {
            continue 'l276;
        }
        if (rt::truthy(&v_words) && rt::truthy(&self::_a_done_word(&[rt::index(&v_words, &V::Int(-1))?])?)) {
            v_words = rt::slice(&v_words, &V::None, &V::Int(-1), &V::None)?;
            v_thing = rt::method(&rt::method(rt::k(K + 7 /*   */), "join", &[v_words.clone()], &[])?, "strip", &[rt::k(K + 95 /*  ,;:- */).clone()], &[])?;
            if (rt::lt(&V::int(rt::len(&v_words)?), &V::Int(2))? || rt::contains(&rt::g(n::G_NOT_THE_THING), &v_thing)?) {
                continue 'l276;
            }
        } else {
            if { let mut r287 = false;
            'g287: for x288 in rt::iter(&rt::slice(&v_words, &V::None, &V::Int(-1), &V::None)?)? {
            let v_word = x288;
            if rt::truthy(&self::_a_done_word(&[v_word.clone()])?) { r287 = true; break 'g287; }
            }
r287 } {
                continue 'l276;
            }
        }
        return Ok(v_thing.clone());
    }
    return Ok(rt::k(K + 4 /*  */).clone());
}
static SIG__the_thing_they_had: rt::Sig = rt::Sig { name: "_the_thing_they_had", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The reply to "how did it go" after they told the chat about a thing they had today.
///
/// The ask is about the person's own day, and the bot was not there: the honest reply is to ask
/// them. Only their own report of a thing that is over can be the subject, and only the ask
/// shapes above are read, so a how-to ("how did you fix the boiler", "how do i get there") is
/// left to the modules that answer it. When the bot's own last line was already this question,
/// it is not asked a second time.
pub fn went(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_match = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_asked_before = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_verdict = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_asked_about = V::Undef;
    let mut v_frames = V::Undef;
    if (!rt::isa(&v_text, &[B::str]) || !rt::isa(&v_memory, &[B::dict])) {
        return Ok(V::None);
    }
    v_said = rt::method(&rt::method(rt::k(K + 7 /*   */), "join", &[rt::split(&rt::lower(&v_text)?)?], &[])?, "strip", &[rt::k(K + 96 /*  ?.!, */).clone()], &[])?;
    v_match = rt::method(&rt::g(n::G_WENT_ASK), "match", &[v_said.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_turns = V::list({ let mut l289: Vec<V> = Vec::new();
    for x290 in rt::iter(&self::_turns(&[v_memory.clone()])?)? {
    let v_turn = x290;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l289.push(v_turn.clone());
    }
l289 });
    if !rt::truthy(&v_turns) {
        return Ok(V::None);
    }
    v_asked_before = self::_asked_already(&[{ let o291 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 88 /* bot */))?; if rt::truthy(&o291) { o291 } else { rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 3 /* reply */))? } }])?;
    v_thing = rt::k(K + 4 /*  */).clone();
    v_verdict = rt::k(K + 4 /*  */).clone();
    'l293: for x292 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_turn = x292;
        v_thing = self::_the_thing_they_had(&[rt::get(&v_turn, rt::k(K + 2 /* user */))?])?;
        if rt::truthy(&v_thing) {
            v_verdict = self::_the_verdict_they_gave(&[rt::get(&v_turn, rt::k(K + 2 /* user */))?])?;
            break 'l293;
        }
    }
    v_asked_about = rt::strip(&{ let o294 = rt::get(&rt::method(&v_match, "groupdict", &[], &[])?, rt::k(K + 86 /* thing */))?; if rt::truthy(&o294) { o294 } else { rt::k(K + 4 /*  */).clone() } })?;
    if rt::truthy(&v_asked_about) {
        if (!rt::truthy(&v_thing) || rt::contains(&rt::g(n::G_NOT_THE_THING), &v_asked_about)? || rt::contains(&rt::g(n::G__A_THING_DONE), &v_asked_about)?) {
            return Ok(V::None);
        }
        v_thing = v_asked_about.clone();
    }
    if !rt::truthy(&v_thing) {
        return Ok(V::None);
    }
    if rt::truthy(&v_verdict) {
        v_frames = if rt::contains(&rt::g(n::G__WENT_WELL), &v_verdict)? { rt::g(n::G_WENT_TOLD_WELL) } else { rt::g(n::G_WENT_TOLD_BAD) };
        return Ok(crate::compose::pick(&[V::list({ let mut l295: Vec<V> = Vec::new();
        for x296 in rt::iter(&v_frames)? {
        let v_frame = x296;
        l295.push(rt::method(&v_frame, "format", &[], &[("v", v_verdict.clone()), ("V", rt::method(&v_verdict, "capitalize", &[], &[])?)])?);
        }
l295 }), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    if rt::truthy(&v_asked_before) {
        return Ok(crate::compose::pick(&[rt::b(B::list, &[rt::g(n::G_WENT_AGAIN)], &[])?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    return Ok(crate::compose::pick(&[V::list({ let mut l297: Vec<V> = Vec::new();
    for x298 in rt::iter(&rt::g(n::G_WENT_FRAMES))? {
    let v_frame = x298;
    l297.push(rt::method(&v_frame, "format", &[], &[("thing", v_thing.clone())])?);
    }
l297 }), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
}
static SIG_went: rt::Sig = rt::Sig { name: "went", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether the bot's own line was this question, so the chat does not ask it twice.
pub fn _asked_already(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(rt::k(K + 7 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o299 = v_reply.clone(); if rt::truthy(&o299) { o299 } else { rt::k(K + 4 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&rt::method(&v_said, "endswith", &[rt::k(K + 58 /* ? */).clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_WENT_ASK), "match", &[rt::strip(&rt::method(&v_said, "rstrip", &[rt::k(K + 58 /* ? */).clone()], &[])?)?], &[])?) || rt::truthy(&rt::b(B::re_search, &[rt::k(K + 97 /* how (?:did|was) (?:it|that|the|your)\\b.*\\bgo\\b */).clone(), v_said.clone()], &[])?))));
}
static SIG__asked_already: rt::Sig = rt::Sig { name: "_asked_already", params: &["reply"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_understand, rt::import_from(crate::understanding::ID, "understand")?);
    rt::gset(n::G_NEGATIVE, rt::import_from(crate::understanding::kinds::ID, "NEGATIVE")?);
    rt::gset(n::G_POSITIVE, rt::import_from(crate::understanding::kinds::ID, "POSITIVE")?);
    rt::gset(n::G_VERB_FORMS, rt::import_from(crate::understanding::kinds::ID, "VERB_FORMS")?);
    rt::gset(n::G_VERBISH, rt::import_from(crate::understanding::kinds::ID, "VERBISH")?);
    rt::gset(n::G_IRREGULAR_PARTICIPLES, rt::import_from(crate::understanding::normalize::ID, "IRREGULAR_PARTICIPLES")?);
    rt::gset(n::G_PLACE_WORDS, rt::import_from(crate::understanding::topics::ID, "PLACES")?);
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_detail, rt::import_from(crate::memory::ID, "detail")?);
    rt::gset(n::G__from_the_bot, rt::import_from(crate::memory::ID, "_from_the_bot")?);
    rt::gset(n::G__to_the_bot, rt::import_from(crate::memory::ID, "_to_the_bot")?);
    rt::gset(n::G_no_tone, rt::import_from(crate::memory::facts::ID, "no_tone")?);
    rt::gset(n::G_THIN, rt::b(B::frozenset, &[rt::k(K + 98).clone()], &[])?);
    rt::gset(n::G_CLOSINGS, rt::b(B::frozenset, &[rt::k(K + 99).clone()], &[])?);
    rt::gset(n::G_CLOSING_FILLER, rt::b(B::frozenset, &[rt::k(K + 100).clone()], &[])?);
    rt::gset(n::G_SIGNS_OFF, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 101 /* ^(?:(?: */), &rt::method(rt::k(K + 102 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_CLOSING_FILLER, "CLOSING_FILLER")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?)?, rt::k(K + 103 /* )\\s+)*(?: */))?, &rt::method(rt::k(K + 102 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_CLOSINGS, "CLOSINGS")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?)?, rt::k(K + 104 /* )$ */))?, &V::Int(0))?);
    rt::gset(n::G_WEAK, rt::b(B::frozenset, &[rt::k(K + 105).clone()], &[])?);
    rt::gset(n::G_NON_NOUN, rt::bit_or(&rt::bit_or(&rt::g_checked(n::G_WEAK, "WEAK")?, &rt::g_checked(n::G_THIN, "THIN")?)?, &rt::b(B::frozenset, &[rt::k(K + 106).clone()], &[])?)?);
    rt::gset(n::G_LEAD, rt::k(K + 107).clone());
    rt::gset(n::G_MODAL, rt::b(B::frozenset, &[rt::k(K + 108).clone()], &[])?);
    rt::gset(n::G_AUX, rt::b(B::frozenset, &[rt::k(K + 109).clone()], &[])?);
    rt::gset(n::G_WH, rt::b(B::frozenset, &[rt::k(K + 110).clone()], &[])?);
    rt::gset(n::G_PRONOUN, rt::b(B::frozenset, &[rt::k(K + 111).clone()], &[])?);
    rt::gset(n::G_SUBJECTISH, rt::bit_or(&rt::g_checked(n::G_PRONOUN, "PRONOUN")?, &rt::b(B::frozenset, &[rt::k(K + 112).clone()], &[])?)?);
    rt::gset(n::G_FLIP, rt::k(K + 113).clone());
    rt::gset(n::G_PLACE_NAMES, rt::b(B::frozenset, &[rt::k(K + 114).clone()], &[])?);
    rt::gset(n::G_CALENDAR, rt::b(B::frozenset, &[rt::split(rt::k(K + 115))?], &[])?);
    rt::gset(n::G_QUALITY, rt::bit_or(&rt::g_checked(n::G_POSITIVE, "POSITIVE")?, &rt::g_checked(n::G_NEGATIVE, "NEGATIVE")?)?);
    rt::gset(n::G_CONTRACTIONS, rt::b(B::frozenset, &[rt::k(K + 116).clone()], &[])?);
    rt::gset(n::G__asks_about_the_bot, rt::def(&SIG__asks_about_the_bot, vec![], self::_asks_about_the_bot));
    rt::gset(n::G__asks_about_the_chat, rt::def(&SIG__asks_about_the_chat, vec![], self::_asks_about_the_chat));
    rt::gset(n::G__turns, rt::def(&SIG__turns, vec![], self::_turns));
    rt::gset(n::G_earlier_turn, rt::def(&SIG_earlier_turn, vec![], self::earlier_turn));
    rt::gset(n::G__ONLY_THE_ARRIVAL, rt::pattern(rt::k(K + 117), &V::Int(0))?);
    rt::gset(n::G_only_the_arrival, rt::def(&SIG_only_the_arrival, vec![], self::only_the_arrival));
    rt::gset(n::G_user_lines, rt::def(&SIG_user_lines, vec![], self::user_lines));
    rt::gset(n::G_RECEIPT_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 118))?], &[])?);
    rt::gset(n::G_RECEIPT_LONGEST, V::Int(4));
    rt::gset(n::G__is_a_receipt, rt::def(&SIG__is_a_receipt, vec![], self::_is_a_receipt));
    rt::gset(n::G__is_thin, rt::def(&SIG__is_thin, vec![], self::_is_thin));
    rt::gset(n::G_signs_off, rt::def(&SIG_signs_off, vec![], self::signs_off));
    rt::gset(n::G_carries_subject, rt::def(&SIG_carries_subject, vec![], self::carries_subject));
    rt::gset(n::G_thin, rt::def(&SIG_thin, vec![], self::thin));
    rt::gset(n::G_POINTS_BACK, rt::pattern(rt::k(K + 119), &V::Int(0))?);
    rt::gset(n::G_points_back, rt::def(&SIG_points_back, vec![], self::points_back));
    rt::gset(n::G_POINTING_WORD, rt::pattern(rt::k(K + 120 /* \\b(?:it|that|this|them|those|these|one|ones|there)\\b */), &V::Int(2))?);
    rt::gset(n::G_ASK_WORD, rt::b(B::frozenset, &[rt::split(rt::k(K + 121))?], &[])?);
    rt::gset(n::G_ASK_VERB, rt::b(B::frozenset, &[rt::split(rt::k(K + 122))?], &[])?);
    rt::gset(n::G_A_CHOICE, rt::pattern(rt::k(K + 123), &V::Int(2))?);
    rt::gset(n::G_points_at_a_word_alone, rt::def(&SIG_points_at_a_word_alone, vec![], self::points_at_a_word_alone));
    rt::gset(n::G_WHAT_I_SAID, rt::pattern(rt::k(K + 124), &V::Int(2))?);
    rt::gset(n::G_asks_what_i_said, rt::def(&SIG_asks_what_i_said, vec![], self::asks_what_i_said));
    rt::gset(n::G_nothing_said, rt::def(&SIG_nothing_said, vec![], self::nothing_said));
    rt::gset(n::G__is_memory_line, rt::def(&SIG__is_memory_line, vec![], self::_is_memory_line));
    rt::gset(n::G__named_entities, rt::def(&SIG__named_entities, vec![], self::_named_entities));
    rt::gset(n::G__groups, rt::def(&SIG__groups, vec![], self::_groups));
    rt::gset(n::G_VERB_BEFORE, rt::bit_or(&rt::g_checked(n::G_AUX, "AUX")?, &rt::b(B::frozenset, &[rt::k(K + 125).clone()], &[])?)?);
    rt::gset(n::G__is_the_verb, rt::def(&SIG__is_the_verb, vec![], self::_is_the_verb));
    rt::gset(n::G__verb_after_a_subject, rt::def(&SIG__verb_after_a_subject, vec![], self::_verb_after_a_subject));
    rt::gset(n::G__word_behind_prep, rt::def(&SIG__word_behind_prep, vec![], self::_word_behind_prep));
    rt::gset(n::G__behind_a_prep, rt::def(&SIG__behind_a_prep, vec![], self::_behind_a_prep));
    rt::gset(n::G__the_phrase_around, rt::def(&SIG__the_phrase_around, vec![], self::_the_phrase_around));
    rt::gset(n::G__phrase_for, rt::def(&SIG__phrase_for, vec![V::Undef, V::Undef, V::Bool(false)], self::_phrase_for));
    rt::gset(n::G__place_case, rt::def(&SIG__place_case, vec![], self::_place_case));
    rt::gset(n::G__same_spelling, rt::def(&SIG__same_spelling, vec![], self::_same_spelling));
    rt::gset(n::G_DETERMINERS, rt::b(B::frozenset, &[rt::k(K + 126).clone()], &[])?);
    rt::gset(n::G__qualifier, rt::def(&SIG__qualifier, vec![], self::_qualifier));
    rt::gset(n::G_about, rt::def(&SIG_about, vec![V::Undef, V::None], self::about));
    rt::gset(n::G_BARE_VERBS, rt::b(B::frozenset, &[rt::split(rt::k(K + 127))?], &[])?);
    rt::gset(n::G_NUMBER_WORD_HEADS, rt::b(B::frozenset, &[rt::split(rt::k(K + 128))?], &[])?);
    rt::gset(n::G__is_subject_phrase, rt::def(&SIG__is_subject_phrase, vec![], self::_is_subject_phrase));
    rt::gset(n::G__from_topics, rt::def(&SIG__from_topics, vec![], self::_from_topics));
    rt::gset(n::G_ASK_WORDS, rt::k(K + 129).clone());
    rt::gset(n::G__is_wh, rt::def(&SIG__is_wh, vec![], self::_is_wh));
    rt::gset(n::G__with_wh, rt::def(&SIG__with_wh, vec![], self::_with_wh));
    rt::gset(n::G__strip_lead, rt::def(&SIG__strip_lead, vec![], self::_strip_lead));
    rt::gset(n::G_ADDRESSEE, rt::k(K + 130).clone());
    rt::gset(n::G_SUBJECT_YOU, rt::k(K + 131 /* I */).clone());
    rt::gset(n::G_LOST_SUBJECT, rt::b(B::frozenset, &[rt::k(K + 132).clone()], &[])?);
    rt::gset(n::G_DROPPED_SUBJECT, rt::bit_or(&rt::g_checked(n::G_LOST_SUBJECT, "LOST_SUBJECT")?, &rt::b(B::frozenset, &[rt::k(K + 133).clone()], &[])?)?);
    rt::gset(n::G_SECOND_PERSON, rt::k(K + 134).clone());
    rt::gset(n::G__with_you, rt::def(&SIG__with_you, vec![], self::_with_you));
    rt::gset(n::G_FIRST_PERSON_AUX, rt::k(K + 135).clone());
    rt::gset(n::G__first_person_aux, rt::def(&SIG__first_person_aux, vec![], self::_first_person_aux));
    rt::gset(n::G__flip, rt::def(&SIG__flip, vec![V::Undef, V::Bool(false)], self::_flip));
    rt::gset(n::G_EXPAND, rt::k(K + 136).clone());
    rt::gset(n::G_your_words, rt::def(&SIG_your_words, vec![], self::your_words));
    rt::gset(n::G__expand, rt::def(&SIG__expand, vec![], self::_expand));
    rt::gset(n::G__as_text, rt::def(&SIG__as_text, vec![], self::_as_text));
    rt::gset(n::G_PREDICATE, rt::b(B::frozenset, &[rt::k(K + 137).clone()], &[])?);
    rt::gset(n::G_PREP, rt::b(B::frozenset, &[rt::k(K + 138).clone()], &[])?);
    rt::gset(n::G_MEASURE, rt::b(B::frozenset, &[rt::k(K + 139).clone()], &[])?);
    rt::gset(n::G_ADVERB, rt::b(B::frozenset, &[rt::k(K + 140).clone()], &[])?);
    rt::gset(n::G__subjects_at, rt::def(&SIG__subjects_at, vec![V::Undef, V::Undef, rt::k(K + 29).clone()], self::_subjects_at));
    rt::gset(n::G__np_end, rt::def(&SIG__np_end, vec![V::Undef, V::Undef, V::Int(3)], self::_np_end));
    rt::gset(n::G__embed, rt::def(&SIG__embed, vec![V::Undef, rt::k(K + 29).clone()], self::_embed));
    rt::gset(n::G_POSSESSIVE, rt::pattern(rt::k(K + 141 /* ([A-Za-z]+)(?:'s|\\u2019s)\\b */), &V::Int(0))?);
    rt::gset(n::G_IS_NOT_POSSESSIVE, rt::b(B::frozenset, &[rt::split(rt::k(K + 142))?], &[])?);
    rt::gset(n::G__keep_possessives, rt::def(&SIG__keep_possessives, vec![], self::_keep_possessives));
    rt::gset(n::G__truncated, rt::def(&SIG__truncated, vec![], self::_truncated));
    rt::gset(n::G_NUMBER, rt::pattern(rt::k(K + 60 /* \\d[\\d,]*(?:\\.\\d+)? */), &V::Int(0))?);
    rt::gset(n::G__numbers, rt::def(&SIG__numbers, vec![], self::_numbers));
    rt::gset(n::G_restate, rt::def(&SIG_restate, vec![], self::restate));
    rt::gset(n::G_PAST, rt::k(K + 143).clone());
    rt::gset(n::G__past, rt::def(&SIG__past, vec![], self::_past));
    rt::gset(n::G__agree, rt::def(&SIG__agree, vec![], self::_agree));
    rt::gset(n::G_THIRD, rt::k(K + 144).clone());
    rt::gset(n::G__third, rt::def(&SIG__third, vec![], self::_third));
    rt::gset(n::G__conditional, rt::def(&SIG__conditional, vec![], self::_conditional));
    rt::gset(n::G__restore_case, rt::def(&SIG__restore_case, vec![], self::_restore_case));
    rt::gset(n::G__capital, rt::def(&SIG__capital, vec![], self::_capital));
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_NOT_A_THING, rt::b(B::frozenset, &[rt::k(K + 145).clone()], &[])?);
    rt::gset(n::G_ON_THE_TABLE_TURNS, V::Int(12));
    rt::gset(n::G_ON_THE_TABLE_MISSES, V::Int(3));
    rt::gset(n::G_on_the_table, rt::def(&SIG_on_the_table, vec![V::Undef, V::Int(3)], self::on_the_table));
    rt::gset(n::G__said_in_the_chat, rt::def(&SIG__said_in_the_chat, vec![], self::_said_in_the_chat));
    rt::gset(n::G_COPULA, rt::b(B::frozenset, &[rt::split(rt::k(K + 146))?], &[])?);
    rt::gset(n::G_STATE_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 147))?], &[])?);
    rt::gset(n::G__said_as_a_state, rt::def(&SIG__said_as_a_state, vec![], self::_said_as_a_state));
    rt::gset(n::G_VERB_WORDS, rt::bit_or(&rt::g_checked(n::G_VERB_FORMS, "VERB_FORMS")?, &rt::g_checked(n::G_VERBISH, "VERBISH")?)?);
    rt::gset(n::G_in_a_list, rt::def(&SIG_in_a_list, vec![], self::in_a_list));
    rt::gset(n::G_topic_index, rt::def(&SIG_topic_index, vec![V::Undef, V::None], self::topic_index));
    rt::gset(n::G_last_ask, rt::def(&SIG_last_ask, vec![V::Undef, V::None, V::None], self::last_ask));
    rt::gset(n::G_DETAIL_OPENER, rt::pattern(rt::k(K + 148), &V::Int(2))?);
    rt::gset(n::G__only_a_detail, rt::def(&SIG__only_a_detail, vec![], self::_only_a_detail));
    rt::gset(n::G_last_said, rt::def(&SIG_last_said, vec![V::Undef, V::None], self::last_said));
    rt::gset(n::G_last_said_past_closings, rt::def(&SIG_last_said_past_closings, vec![V::Undef, V::None], self::last_said_past_closings));
    rt::gset(n::G_named, rt::def(&SIG_named, vec![V::Undef, V::Int(2)], self::named));
    rt::gset(n::G_CHECK_VERDICT, rt::pattern(rt::k(K + 149), &V::Int(2))?);
    rt::gset(n::G_VERDICT_SAID, rt::pattern(rt::k(K + 150), &rt::bit_or(&V::Int(2), &V::Int(16))?)?);
    rt::gset(n::G_NO_FRAMES, rt::k(K + 151).clone());
    rt::gset(n::G_YES_FRAMES, rt::k(K + 152).clone());
    rt::gset(n::G_NO_USED, rt::k(K + 153).clone());
    rt::gset(n::G_YES_USED, rt::k(K + 154).clone());
    rt::gset(n::G_checking_the_verdict, rt::def(&SIG_checking_the_verdict, vec![], self::checking_the_verdict));
    rt::gset(n::G_CHECK_A_FACT, rt::pattern(rt::k(K + 155), &V::Int(2))?);
    rt::gset(n::G_NO_FACT_SAID, rt::pattern(rt::k(K + 156), &V::Int(2))?);
    rt::gset(n::G_FACT_FRAMES, rt::k(K + 157).clone());
    rt::gset(n::G_NOT_A_FACT, rt::pattern(rt::k(K + 158), &V::Int(2))?);
    rt::gset(n::G_checking_a_fact, rt::def(&SIG_checking_a_fact, vec![], self::checking_a_fact));
    rt::gset(n::G__fact_from, rt::def(&SIG__fact_from, vec![], self::_fact_from));
    rt::gset(n::G__a_frame_not_said, rt::def(&SIG__a_frame_not_said, vec![], self::_a_frame_not_said));
    rt::gset(n::G__next_frame, rt::def(&SIG__next_frame, vec![], self::_next_frame));
    rt::gset(n::G__first_clause, rt::def(&SIG__first_clause, vec![V::Undef, V::Int(13)], self::_first_clause));
    rt::gset(n::G_WENT_ASK, rt::pattern(rt::k(K + 159), &V::Int(2))?);
    rt::gset(n::G_NOT_THE_THING, rt::b(B::frozenset, &[rt::k(K + 160).clone()], &[])?);
    rt::gset(n::G_NEVER_A_THING_THAT_WENT, rt::b(B::frozenset, &[rt::k(K + 161).clone()], &[])?);
    rt::gset(n::G__A_STATE_ITSELF, rt::b(B::frozenset, &[rt::k(K + 162).clone()], &[])?);
    rt::gset(n::G__A_NAME_FOR_IT, rt::b(B::frozenset, &[rt::k(K + 163).clone()], &[])?);
    rt::gset(n::G__A_DESCRIPTION, rt::b(B::frozenset, &[rt::k(K + 164).clone()], &[])?);
    rt::gset(n::G_HAPPENED, rt::pattern(rt::k(K + 165), &V::Int(2))?);
    rt::gset(n::G_HAD_IT, rt::pattern(rt::k(K + 166), &V::Int(2))?);
    rt::gset(n::G_IT_WAS, rt::pattern(rt::k(K + 167), &V::Int(2))?);
    rt::gset(n::G_THING_END, rt::b(B::frozenset, &[rt::k(K + 168).clone()], &[])?);
    rt::gset(n::G__A_THING_DONE, rt::b(B::frozenset, &[rt::k(K + 169).clone()], &[])?);
    rt::gset(n::G_THING_PARTICLE, rt::b(B::frozenset, &[rt::k(K + 170).clone()], &[])?);
    rt::gset(n::G_DONE_WORDS, rt::b(B::frozenset, &[rt::k(K + 171).clone()], &[])?);
    rt::gset(n::G__a_done_word, rt::def(&SIG__a_done_word, vec![], self::_a_done_word));
    rt::gset(n::G_WENT_FRAMES, rt::k(K + 172).clone());
    rt::gset(n::G_WENT_FRAMES_NO_THING, rt::k(K + 173).clone());
    rt::gset(n::G_WENT_AGAIN, rt::k(K + 174).clone());
    rt::gset(n::G_A_VERDICT, rt::pattern(rt::k(K + 175), &V::Int(2))?);
    rt::gset(n::G__WENT_WELL, rt::b(B::frozenset, &[rt::k(K + 176).clone()], &[])?);
    rt::gset(n::G_WENT_TOLD_WELL, rt::k(K + 177).clone());
    rt::gset(n::G_WENT_TOLD_BAD, rt::k(K + 178).clone());
    rt::gset(n::G__the_verdict_they_gave, rt::def(&SIG__the_verdict_they_gave, vec![], self::_the_verdict_they_gave));
    rt::gset(n::G__the_thing_they_had, rt::def(&SIG__the_thing_they_had, vec![], self::_the_thing_they_had));
    rt::gset(n::G_went, rt::def(&SIG_went, vec![], self::went));
    rt::gset(n::G__asked_already, rt::def(&SIG__asked_already, vec![], self::_asked_already));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    init_1()?;
    Ok(())
}
