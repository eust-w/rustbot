//! Generated from `bot/compose/__init__.py` by tools/py2rs.py.
//!
//! Phrasing helpers for the response composer. The routing lane owns the composer: what to do
//! this turn (bot/modules/arbiter.py chooses among the modules' replies) and how it is phrased.

use pyrt::rt::{self, B, R, V};

pub mod a_count_of_packets;
pub mod a_detail_dropped;
pub mod a_document_lives_with_an_office;
pub mod a_first_time;
pub mod a_number_the_bot_knows;
pub mod a_place_nobody_can_see;
pub mod a_thing_being_weighed;
pub mod a_thing_wants_doing;
pub mod a_trouble;
pub mod a_wait_about_a_body;
pub mod aboutness;
pub mod badnews;
pub mod breakup;
pub mod check_with_you;
pub mod checking;
pub mod childwords;
pub mod circumstance;
pub mod clause;
pub mod colour_on_the_body;
pub mod doubt;
pub mod draft;
pub mod facts;
pub mod fallback;
pub mod fallback_chain;
pub mod fallback_data;
pub mod fallback_pools;
pub mod fallback_words;
pub mod find_a_place;
pub mod finding_out;
pub mod findout;
pub mod fit;
pub mod for_the_day;
pub mod gap;
pub mod goodnews;
pub mod griefplea;
pub mod habit;
pub mod handoff;
pub mod hands;
pub mod harm;
pub mod hedge;
pub mod how_it_went;
pub mod invitation;
pub mod is_it_worth_it;
pub mod judgement;
pub mod kept_nearby;
pub mod lead;
pub mod lead_in;
pub mod leaving;
pub mod limit;
pub mod liveask;
pub mod loss;
pub mod missing_half;
pub mod morning_after;
pub mod moving;
pub mod nearby_one;
pub mod news_ask;
pub mod no_advice;
pub mod no_eyes;
pub mod no_page;
pub mod not_knowing;
pub mod nottheirbest;
pub mod occasionplan;
pub mod onething;
pub mod only_they_know;
pub mod onmybehalf;
pub mod onscreen;
pub mod onsubject;
pub mod outlook;
pub mod own_ask;
pub mod own_facts;
pub mod pace;
pub mod place_facts;
pub mod plan_ask;
pub mod plans;
pub mod pleased;
pub mod postcode;
pub mod prices;
pub mod quantity;
pub mod reaction;
pub mod reading;
pub mod recall;
pub mod receiving_end;
pub mod remark;
pub mod repair;
pub mod rotten_luck;
pub mod routes;
pub mod rule;
pub mod ruledout;
pub mod safety_doubt;
pub mod safetyask;
pub mod said_about_me;
pub mod saidby;
pub mod setting_off;
pub mod stepwords;
pub mod still;
pub mod stretches;
pub mod talktime;
pub mod talkto;
pub mod taste;
pub mod the_course_of_it;
pub mod the_rule_for_it;
pub mod the_shape_without_the_fact;
pub mod the_trouble_named;
pub mod the_turn_after;
pub mod their_day;
pub mod their_detail;
pub mod their_life;
pub mod theirperson;
pub mod thread_detail;
pub mod toknow;
pub mod tone_again;
pub mod trouble;
pub mod unseen;
pub mod urgent;
pub mod verdict;
pub mod waited_for;
pub mod ward;
pub mod what_decides_it;
pub mod what_i_do_know;
pub mod what_it_asks;
pub mod who;
pub mod who_to_see;
pub mod whole;
pub mod why;
pub mod worn;

pub const ID: u16 = 1;
const K: u32 = 0;

/// Where this module keeps its names.
pub mod n {
    pub const G_random: u32 = 0;
    pub const G_re: u32 = 1;
    pub const G_history: u32 = 2;
    pub const G_NEGATORS: u32 = 3;
    pub const G_NEARLY: u32 = 4;
    pub const G_SAYS_IT_HAS_LINGERED: u32 = 5;
    pub const G_STILL_AT_IT: u32 = 6;
    pub const G__SHORT_RUN: u32 = 7;
    pub const G_says_it_has_lingered: u32 = 8;
    pub const G_LINGERED_LINE: u32 = 9;
    pub const G_AUX: u32 = 10;
    pub const G_CONTRACTED_AUX: u32 = 11;
    pub const G_negator: u32 = 12;
    pub const G_turned: u32 = 13;
    pub const G_DOUBT: u32 = 14;
    pub const G_CANNOT: u32 = 15;
    pub const G_turns_round: u32 = 16;
    pub const G_negated: u32 = 17;
    pub const G_nearly: u32 = 18;
    pub const G_SURE: u32 = 19;
    pub const G_DOUBTED: u32 = 20;
    pub const G_BELIEVE_IT: u32 = 21;
    pub const G_doubted: u32 = 22;
    pub const G__PERSON_WORD: u32 = 23;
    pub const G_said_again: u32 = 24;
    pub const G__CAPITAL_I: u32 = 25;
    pub const G__HELLO_OPENS: u32 = 26;
    pub const G__ONE_WORD_THEN_A_BREAK: u32 = 27;
    pub const G__OPENS_A_SENTENCE: u32 = 28;
    pub const G__opens_with_a_name: u32 = 29;
    pub const G_greet_with: u32 = 30;
    pub const G_OPENS_ON_A_FRAGMENT_QUESTION: u32 = 31;
    pub const G__NOT_A_FRAGMENT: u32 = 32;
    pub const G__asks_about_a_thing_nobody_said: u32 = 33;
    pub const G_pick: u32 = 34;
    pub const G__name_just_given: u32 = 35;
    pub const G_with_name: u32 = 36;
    pub const G_STEP_WHEN_LOW: u32 = 37;
    pub const G_A_STEP_ASK: u32 = 38;
    pub const G__says_one_of: u32 = 39;
    pub const G_step_when_low: u32 = 40;
}


/// True when the line says the thing has been going long enough to be a different question.
///
/// A bare "still" is not that: it says "not gone yet", and how long that is the line never says.
/// Reading it as "long enough" answered "im still full of cold" with "that is long enough to be
/// worth a proper look rather than another stretch of waiting", which is a different claim from
/// the one the person made, and "im still full of cold, day two" with the same sentence about a
/// bug two days old. So the duration has to be in the words: a run of days, weeks or months, a
/// thing that will not shift, or a thing that has been dragging on. `illness` is kept for the
/// callers that already know they read a cold or a bug, and it no longer decides on its own.
pub fn says_it_has_lingered(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_illness = a[1].clone();
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_SAYS_IT_HAS_LINGERED), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__SHORT_RUN), "search", &[v_clean.clone()], &[])?))));
}
static SIG_says_it_has_lingered: rt::Sig = rt::Sig { name: "says_it_has_lingered", params: &["clean", "illness"], positional: 2, vararg: false, kwarg: false };

/// True when the word turns the next one round: "not", "didn't", "can't".
pub fn negator(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_plain = V::Undef;
    v_plain = rt::method(&rt::method(&v_word, "replace", &[rt::k(K + 0 /* ' */).clone(), rt::k(K + 1 /*  */).clone()], &[])?, "replace", &[rt::k(K + 2 /* ’ */).clone(), rt::k(K + 1 /*  */).clone()], &[])?;
    if rt::contains(&rt::g(n::G_NEGATORS), &v_plain)? {
        return Ok(V::Bool(true));
    }
    return Ok({ let o2 = V::Bool(rt::gt(&V::int(rt::len(&v_plain)?), &V::Int(3))?); if !rt::truthy(&o2) { o2 } else { { let o1 = rt::method(&v_plain, "endswith", &[rt::k(K + 3 /* nt */).clone()], &[])?; if !rt::truthy(&o1) { o1 } else { V::Bool(rt::contains(&rt::g(n::G_CONTRACTED_AUX), &rt::slice(&v_plain, &V::None, &V::Int(-2), &V::None)?)?) } } } });
}
static SIG_negator: rt::Sig = rt::Sig { name: "negator", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// True when these words turn the next one round: "not", "didn't", and also "can t",
/// which is how a line that lost its apostrophe splits into two tokens.
pub fn turned(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_i = V::Undef;
    let mut v_word = V::Undef;
    'l4: for x3 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w5 = x3;
        let u5 = rt::unpack(&w5, 2)?;
        v_i = u5[0].clone();
        v_word = u5[1].clone();
        if rt::truthy(&self::negator(&[v_word.clone()])?) {
            return Ok(V::Bool(true));
        }
        if (rt::eq_str(&v_word, "t") && rt::truthy(&v_i) && rt::contains(&rt::g(n::G_AUX), &rt::index(&v_words, &rt::sub(&v_i, &V::Int(1))?)?)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG_turned: rt::Sig = rt::Sig { name: "turned", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// True when these words (the ones just before a cue) turn it round.
///
/// A doubt word after can't/couldn't/never/always is an intensifier, not a negation: "I can't
/// believe I finished it" and "I never thought I'd be so happy" are delight. A plain "not"/"don't"
/// before "think" stays a real negation ("I don't think I'm happy" is not a happy line), so
/// "think" only counts after those four.
pub fn turns_round(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_plain = V::Undef;
    if !rt::truthy(&self::turned(&[v_words.clone()])?) {
        return Ok(V::Bool(false));
    }
    v_plain = V::list({ let mut l6: Vec<V> = Vec::new();
    for x7 in rt::iter(&v_words)? {
    let v_word = x7;
    l6.push(rt::method(&rt::method(&v_word, "replace", &[rt::k(K + 0 /* ' */).clone(), rt::k(K + 1 /*  */).clone()], &[])?, "replace", &[rt::k(K + 2 /* ’ */).clone(), rt::k(K + 1 /*  */).clone()], &[])?);
    }
l6 });
    if ({ let mut r8 = false;
    'g8: for x9 in rt::iter(&v_plain)? {
    let v_word = x9;
    if rt::contains(&rt::g(n::G_DOUBT), &v_word)? { r8 = true; break 'g8; }
    }
r8 } && { let mut r10 = false;
    'g10: for x11 in rt::iter(&v_plain)? {
    let v_word = x11;
    if rt::contains(&rt::g(n::G_CANNOT), &v_word)? { r10 = true; break 'g10; }
    }
r10 }) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG_turns_round: rt::Sig = rt::Sig { name: "turns_round", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// True when a negator stands just before the phrase: "im not feeling great".
///
/// A phrase that opens with a negator is a shape of its own ("not ok" is a feeling), so it is
/// left alone.
pub fn negated(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_phrase = a[1].clone();
    let mut v_window = a[2].clone();
    let mut v_parts = V::Undef;
    let mut v_match = V::Undef;
    v_parts = rt::split(&v_phrase)?;
    if (rt::truthy(&v_parts) && rt::truthy(&self::negator(&[rt::index(&v_parts, &V::Int(0))?])?)) {
        return Ok(V::Bool(false));
    }
    'l13: for x12 in rt::iter(&rt::b(B::re_finditer, &[rt::add(&rt::add(rt::k(K + 5 /* \\b */), &rt::b(B::re_escape, &[v_phrase.clone()], &[])?)?, rt::k(K + 5 /* \\b */))?, v_clean.clone()], &[])?)? {
        v_match = x12;
        if rt::truthy(&self::turns_round(&[rt::slice(&rt::split(&rt::slice(&v_clean, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?)?, &rt::neg(&v_window)?, &V::None, &V::None)?])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG_negated: rt::Sig = rt::Sig { name: "negated", params: &["clean", "phrase", "window"], positional: 3, vararg: false, kwarg: false };

/// True when "nearly" or "almost" stands just before the phrase: "im almost happy".
///
/// A thing nearly done is not done: "i nearly finished it" is not a result to congratulate, and
/// "im almost happy" is not a claim to a happy line. It is left out rather than counted the
/// other way, because "i almost won" is not bad news either.
pub fn nearly(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_phrase = a[1].clone();
    let mut v_window = a[2].clone();
    let mut v_parts = V::Undef;
    let mut v_match = V::Undef;
    v_parts = rt::split(&v_phrase)?;
    if (rt::truthy(&v_parts) && rt::contains(&rt::g(n::G_NEARLY), &rt::index(&v_parts, &V::Int(0))?)?) {
        return Ok(V::Bool(false));
    }
    'l15: for x14 in rt::iter(&rt::b(B::re_finditer, &[rt::add(&rt::add(rt::k(K + 5 /* \\b */), &rt::b(B::re_escape, &[v_phrase.clone()], &[])?)?, rt::k(K + 5 /* \\b */))?, v_clean.clone()], &[])?)? {
        v_match = x14;
        if rt::meets(&rt::b(B::set, &[rt::slice(&rt::split(&rt::slice(&v_clean, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?)?, &rt::neg(&v_window)?, &V::None, &V::None)?], &[])?, &rt::g(n::G_NEARLY))? {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG_nearly: rt::Sig = rt::Sig { name: "nearly", params: &["clean", "phrase", "window"], positional: 3, vararg: false, kwarg: false };

/// True when the line only thinks, hopes or doubts what it says afterwards.
///
/// Read before a result is congratulated, never after: "i dont think i passed", "i doubt i
/// passed", "i dont think it went well". A doubt word alone is enough; a plain negator needs
/// one of the asking words after it, so "i dont think i passed" is a doubt and "i cant believe
/// i passed" stays a win.
pub fn doubted(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_window = a[1].clone();
    let mut v_plain = V::Undef;
    let mut v_i = V::Undef;
    let mut v_word = V::Undef;
    v_plain = V::list({ let mut l16: Vec<V> = Vec::new();
    for x17 in rt::iter(&rt::split(&rt::str(&v_clean))?)? {
    let v_word = x17;
    l16.push(rt::method(&rt::method(&v_word, "strip", &[rt::k(K + 6 /* .,!?;:\"' */).clone()], &[])?, "replace", &[rt::k(K + 2 /* ’ */).clone(), rt::k(K + 1 /*  */).clone()], &[])?);
    }
l16 });
    if { let mut r18 = false;
    'g18: for x19 in rt::iter(&v_plain)? {
    let v_word = x19;
    if rt::contains(&rt::g(n::G_DOUBTED), &v_word)? { r18 = true; break 'g18; }
    }
r18 } {
        return Ok(V::Bool(true));
    }
    'l21: for x20 in rt::iter(&rt::b(B::enumerate, &[v_plain.clone()], &[])?)? {
        let w22 = x20;
        let u22 = rt::unpack(&w22, 2)?;
        v_i = u22[0].clone();
        v_word = u22[1].clone();
        if (!rt::contains(&rt::g(n::G_SURE), &v_word)? || !rt::truthy(&self::turns_round(&[rt::slice(&v_plain, &rt::b(B::max, &[V::Int(0), rt::sub(&v_i, &v_window)?], &[])?, &v_i, &V::None)?])?)) {
            continue 'l21;
        }
        if (rt::contains(&rt::g(n::G_DOUBT), &rt::index(&v_plain, &v_i)?)? && { let mut r23 = false;
        'g23: for x24 in rt::iter(&rt::slice(&v_plain, &rt::b(B::max, &[V::Int(0), rt::sub(&v_i, &v_window)?], &[])?, &v_i, &V::None)?)? {
        let v_word = x24;
        if rt::contains(&rt::g(n::G_CANNOT), &v_word)? { r23 = true; break 'g23; }
        }
r23 }) {
            continue 'l21;
        }
        if (rt::contains(&rt::g(n::G_BELIEVE_IT), &rt::index(&v_plain, &v_i)?)? && rt::lt(&rt::add(&v_i, &V::Int(1))?, &V::int(rt::len(&v_plain)?))? && rt::eq_str(&rt::index(&v_plain, &rt::add(&v_i, &V::Int(1))?)?, "it")) {
            continue 'l21;
        }
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG_doubted: rt::Sig = rt::Sig { name: "doubted", params: &["clean", "window"], positional: 2, vararg: false, kwarg: false };

/// The sentence with whoever it is about blanked, so two sayings of it compare equal.
pub fn said_again(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::method(&rt::g(n::G__PERSON_WORD), "sub", &[rt::k(K + 8 /* @ */).clone(), rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o25 = v_text.clone(); if rt::truthy(&o25) { o25 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?], &[])?);
}
static SIG_said_again: rt::Sig = rt::Sig { name: "said_again", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the reply opens with a name or a place rather than a word that starts a sentence.
///
/// Only the shape of a one-word opening followed by a break ("Bristol — nice", "Leeds? Good to
/// know", "Biscuit — good name for a dog") is read this way. A reply that opens with an ordinary
/// word keeps the hello's own dash and is lowered as before ("Hi Jess — most people who cannot
/// sleep", "Hi Jim — the things that work").
pub fn _opens_with_a_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_body = a[0].clone();
    let mut v_match = V::Undef;
    v_match = rt::method(&rt::g(n::G__ONE_WORD_THEN_A_BREAK), "match", &[rt::strip(&rt::str(&{ let o26 = v_body.clone(); if rt::truthy(&o26) { o26 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::contains(&rt::g(n::G__OPENS_A_SENTENCE), &rt::method(&rt::lower(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?, "strip", &[rt::k(K + 10 /* '’ */).clone()], &[])?)?));
}
static SIG__opens_with_a_name: rt::Sig = rt::Sig { name: "_opens_with_a_name", params: &["body"], positional: 1, vararg: false, kwarg: false };

/// The answer to a line that introduced someone, with the hello in front of it.
///
/// "hi im jess, i cant sleep" says two things: who they are and what they need. The welcome on
/// its own answers neither ("Nice to meet you, Jess. What can I help with?"), and the answer on
/// its own loses the name, so the answer is what is said, with the hello in front of it: "Hi
/// Jess — most people who cannot sleep at this hour are still wound up from the evening." A
/// reply that already opens with a hello is left alone, and so is an empty one.
pub fn greet_with(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_name = a[0].clone();
    let mut v_reply = a[1].clone();
    let mut v_body = V::Undef;
    let mut v_plain = V::Undef;
    if (!rt::truthy(&v_name) || !rt::isa(&v_reply, &[B::str]) || !rt::truthy(&rt::strip(&v_reply)?)) {
        return Ok(v_reply.clone());
    }
    v_body = rt::strip(&v_reply)?;
    v_plain = rt::lower(&v_body)?;
    if (rt::truthy(&rt::method(&v_plain, "startswith", &[rt::g(n::G__HELLO_OPENS)], &[])?) || rt::truthy(&rt::method(&v_plain, "startswith", &[rt::add(rt::k(K + 11 /* i'm  */), &rt::lower(&rt::str(&v_name))?)?], &[])?)) {
        return Ok(v_body.clone());
    }
    v_name = rt::strip(&rt::str(&v_name))?;
    if rt::truthy(&rt::method(&rt::g(n::G__CAPITAL_I), "match", &[v_body.clone()], &[])?) {
        return Ok(rt::add(&rt::add(&rt::add(rt::k(K + 12 /* Hi  */), &v_name)?, rt::k(K + 13 /*  —  */))?, &v_body)?);
    }
    if rt::truthy(&self::_opens_with_a_name(&[v_body.clone()])?) {
        return Ok(rt::add(&rt::add(&rt::add(rt::k(K + 12 /* Hi  */), &v_name)?, rt::k(K + 14 /* .  */))?, &v_body)?);
    }
    return Ok(rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 12 /* Hi  */), &v_name)?, rt::k(K + 13 /*  —  */))?, &rt::lower(&rt::index(&v_body, &V::Int(0))?)?)?, &rt::slice(&v_body, &V::Int(1), &V::None, &V::None)?)?);
}
static SIG_greet_with: rt::Sig = rt::Sig { name: "greet_with", params: &["name", "reply"], positional: 2, vararg: false, kwarg: false };

/// True when a pool line opens on a fragment question about a thing neither side has named.
///
/// A fragment is a question with no verb and no asking word in it ("Long one?", "Again?", "Been
/// one of those?"), so it points at something already on the table. If the bot asked nothing and
/// the person's line does not hold the words, there is nothing on the table and the line cannot
/// be the reply - the pool has others that can open a conversation.
pub fn _asks_about_a_thing_nobody_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_option = a[0].clone();
    let mut v_last = a[1].clone();
    let mut v_said = a[2].clone();
    let mut v_match = V::Undef;
    let mut v_fragment = V::Undef;
    let mut v_words = V::Undef;
    let mut v_heard = V::Undef;
    if (rt::truthy(&v_last) && rt::truthy(&rt::method(&rt::strip(&rt::str(&v_last))?, "endswith", &[rt::k(K + 15 /* ? */).clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    v_match = rt::method(&rt::g(n::G_OPENS_ON_A_FRAGMENT_QUESTION), "match", &[rt::str(&{ let o27 = v_option.clone(); if rt::truthy(&o27) { o27 } else { rt::k(K + 1 /*  */).clone() } })], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::Bool(false));
    }
    v_fragment = rt::method(&v_match, "group", &[V::Int(1)], &[])?;
    v_words = V::set({ let mut t28 = rt::Set::default();
    for x29 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 16 /* [a-z']+ */).clone(), rt::lower(&v_fragment)?], &[])?)? {
    let v_w = x29;
    if !rt::gt(&V::int(rt::len(&v_w)?), &V::Int(2))? { continue; }
    let y28 = v_w.clone();
    rt::set_put(&mut t28, y28)?;
    }
t28 });
    if (!rt::truthy(&v_words) || rt::meets(&v_words, &rt::g(n::G__NOT_A_FRAGMENT))?) {
        return Ok(V::Bool(false));
    }
    v_heard = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 16 /* [a-z']+ */).clone(), rt::lower(&{ let mut s30 = String::new(); rt::push_str(&mut s30, &{ let o31 = v_last.clone(); if rt::truthy(&o31) { o31 } else { rt::k(K + 1 /*  */).clone() } }); s30.push_str(" "); rt::push_str(&mut s30, &{ let o32 = v_said.clone(); if rt::truthy(&o32) { o32 } else { rt::k(K + 1 /*  */).clone() } }); V::from(s30) })?], &[])?], &[])?;
    return Ok(V::Bool(!rt::meets(&v_words, &v_heard)?));
}
static SIG__asks_about_a_thing_nobody_said: rt::Sig = rt::Sig { name: "_asks_about_a_thing_nobody_said", params: &["option", "last", "said"], positional: 3, vararg: false, kwarg: false };

/// One of options, never the reply just given, preferring one the bot has not said lately.
///
/// `seed_text` is the user's line when the caller has it: two different lines answered from
/// the same pool should not get the same sentence just because they are turn one of their
/// conversation. Same line, same turn, same reply, so a run can be compared.
pub fn pick(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_options = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_seed_text = a[2].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_standing = V::Undef;
    let mut v_backed = V::Undef;
    let mut v_fresh = V::Undef;
    let mut v_said = V::Undef;
    let mut v_position = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_unsaid = V::Undef;
    let mut v_oldest = V::Undef;
    let mut v_seed = V::Undef;
    v_turns = { let o33 = rt::get(&v_memory, rt::k(K + 17 /* turns */))?; if rt::truthy(&o33) { o33 } else { V::list(vec![]) } };
    v_last = if (rt::truthy(&v_turns) && rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict])) { rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 18 /* bot */))? } else { V::None };
    v_standing = V::list({ let mut l34: Vec<V> = Vec::new();
    for x35 in rt::iter(&v_options)? {
    let v_o = x35;
    if !!rt::truthy(&self::_asks_about_a_thing_nobody_said(&[v_o.clone(), v_last.clone(), v_seed_text.clone()])?) { continue; }
    l34.push(v_o.clone());
    }
l34 });
    if (rt::truthy(&v_standing) && rt::lt(&V::int(rt::len(&v_standing)?), &V::int(rt::len(&v_options)?))?) {
        v_options = v_standing.clone();
    }
    if !rt::truthy(&crate::memory::history::an_earlier_turn(&[v_memory.clone(), rt::default(crate::memory::history::n::G_an_earlier_turn, 1)])?) {
        v_backed = V::list({ let mut l36: Vec<V> = Vec::new();
        for x37 in rt::iter(&v_options)? {
        let v_o = x37;
        if !!rt::truthy(&crate::memory::history::a_past_that_is_not_there(&[v_o.clone(), v_memory.clone(), V::None])?) { continue; }
        l36.push(v_o.clone());
        }
l36 });
        if rt::truthy(&v_backed) {
            v_options = v_backed.clone();
        }
    }
    v_fresh = { let o38 = V::list({ let mut l39: Vec<V> = Vec::new();
    for x40 in rt::iter(&v_options)? {
    let v_o = x40;
    if !!rt::eq(&v_o, &v_last) { continue; }
    l39.push(v_o.clone());
    }
l39 }); if rt::truthy(&o38) { o38 } else { rt::b(B::list, &[v_options.clone()], &[])? } };
    v_said = V::dict(rt::Dict::default());
    'l43: for x42 in rt::iter(&rt::b(B::enumerate, &[v_turns.clone()], &[])?)? {
        let w44 = x42;
        let u44 = rt::unpack(&w44, 2)?;
        v_position = u44[0].clone();
        v_turn = u44[1].clone();
        if rt::isa(&v_turn, &[B::dict]) {
            let _ = rt::method(&v_said, "setdefault", &[self::said_again(&[rt::get(&v_turn, rt::k(K + 18 /* bot */))?])?, v_position.clone()], &[])?;
        }
    }
    v_unsaid = V::list({ let mut l45: Vec<V> = Vec::new();
    for x46 in rt::iter(&v_fresh)? {
    let v_o = x46;
    if !!rt::contains(&v_said, &self::said_again(&[v_o.clone()])?)? { continue; }
    l45.push(v_o.clone());
    }
l45 });
    if rt::truthy(&v_unsaid) {
        v_fresh = v_unsaid.clone();
    } else {
        v_oldest = rt::b(B::min, &[rt::generator({ let mut l47: Vec<V> = Vec::new();
        for x48 in rt::iter(&v_fresh)? {
        let v_o = x48;
        l47.push(rt::method(&v_said, "get", &[self::said_again(&[v_o.clone()])?, V::Int(-1)], &[])?);
        }
l47 })], &[])?;
        v_fresh = V::list({ let mut l49: Vec<V> = Vec::new();
        for x50 in rt::iter(&v_fresh)? {
        let v_o = x50;
        if !rt::eq(&rt::method(&v_said, "get", &[self::said_again(&[v_o.clone()])?, V::Int(-1)], &[])?, &v_oldest) { continue; }
        l49.push(v_o.clone());
        }
l49 });
    }
    if rt::truthy(&v_seed_text) {
        v_seed = rt::add(&rt::mul(&V::int(rt::len(&v_turns)?), &V::Int(7919))?, &rt::b(B::sum, &[rt::generator({ let mut l51: Vec<V> = Vec::new();
        for x52 in rt::iter(&rt::str(&v_seed_text))? {
        let v_c = x52;
        l51.push(rt::b(B::ord, &[v_c.clone()], &[])?);
        }
l51 })], &[])?)?;
    } else {
        v_seed = V::int(rt::len(&v_turns)?);
    }
    return Ok(rt::method(&rt::b(B::random_Random, &[v_seed.clone()], &[])?, "choice", &[v_fresh.clone()], &[])?);
}
static SIG_pick: rt::Sig = rt::Sig { name: "pick", params: &["options", "memory", "seed_text"], positional: 3, vararg: false, kwarg: false };

/// The name the person gave in this very turn, plain, or "".
///
/// The memory lane records every fact with the turn it was learned on, so an entry whose turn
/// is this one is something the person has just said. This reads the store, not the words, so a
/// name mentioned in passing ("my brother jess") is not a person introducing themselves.
pub fn _name_just_given(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_log = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_now = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_value = V::Undef;
    if rt::truthy(&rt::get(&v_memory, rt::k(K + 19 /* aside */))?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_log = rt::get(&v_memory, rt::k(K + 20 /* facts_log */))?;
    if !rt::isa(&v_log, &[B::list]) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_turns = rt::get(&v_memory, rt::k(K + 17 /* turns */))?;
    v_now = if rt::isa(&v_turns, &[B::list]) { V::int(rt::len(&v_turns)?) } else { V::Int(0) };
    'l54: for x53 in rt::iter(&rt::b(B::reversed, &[v_log.clone()], &[])?)? {
        v_entry = x53;
        if (!rt::isa(&v_entry, &[B::dict]) || !rt::eq(&rt::get(&v_entry, rt::k(K + 21 /* turn */))?, &v_now)) {
            continue 'l54;
        }
        if !rt::eq_str(&rt::get(&v_entry, rt::k(K + 23 /* key */))?, "name") {
            continue 'l54;
        }
        v_value = rt::get(&v_entry, rt::k(K + 24 /* value */))?;
        if (rt::isa(&v_value, &[B::str]) && rt::truthy(&rt::strip(&v_value)?)) {
            return Ok(rt::strip(&v_value)?);
        }
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__name_just_given: rt::Sig = rt::Sig { name: "_name_just_given", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The answer the person is owed, with the name they just gave in front of it.
///
/// "hi im sam, how do i bleed a radiator" has two halves and the two are answered by different
/// things: the entry has the substance and the welcome has the person. Handing the turn to the
/// welcome trades a real answer for "nice to meet you, Sam. What can I help with?", which fits
/// any message and tells nobody anything (STYLE.md). So the name goes in front of the answer
/// that won instead - "Hi Sam — radiators that are hot at the bottom ...".
///
/// The hello and the name are `greet_with`'s, not this function's own wording: the same
/// introduction reaches an answer by two roads (this one from an entry, and `chat.respond` from
/// a line that greets and says something the chat module can answer), and two roads must not give
/// a person two different greetings. "Jess — the things that work" and "Hi Jess — sorry to hear
/// that" were both live, so the same introduction was answered in two shapes.
///
/// This is called only where an entry has answered the line, so a reply coming back already
/// means there was something to answer: a name said on its own ("hi im sam") never gets here,
/// because the welcome takes that turn. Nothing is added either for a reply that already says
/// the name, or on a turn where no name was given.
pub fn with_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_name = V::Undef;
    let mut v_plain = V::Undef;
    if (!rt::isa(&v_reply, &[B::str]) || !rt::truthy(&rt::strip(&v_reply)?)) {
        return Ok(v_reply.clone());
    }
    v_name = self::_name_just_given(&[v_memory.clone()])?;
    if !rt::truthy(&v_name) {
        return Ok(v_reply.clone());
    }
    v_plain = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&v_name)?], &[])?;
    if (!rt::truthy(&rt::method(&v_plain, "isalpha", &[], &[])?) || rt::gt(&V::int(rt::len(&v_plain)?), &V::Int(20))?) {
        return Ok(v_reply.clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 5 /* \\b */), &rt::b(B::re_escape, &[rt::lower(&v_plain)?], &[])?)?, rt::k(K + 25 /* '?s?\\b */))?, rt::lower(&v_reply)?], &[])?) {
        return Ok(v_reply.clone());
    }
    return Ok(self::greet_with(&[rt::method(&v_plain, "capitalize", &[], &[])?, v_reply.clone()])?);
}
static SIG_with_name: rt::Sig = rt::Sig { name: "with_name", params: &["reply", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the bot's last line says one of `said`, dressed up or not.
///
/// A pool line rarely comes back bare: the greeting module puts the person's name in front
/// ("Hi Eve — sorry to hear that. A walk and someone to talk to usually help more than
/// sitting with it.") and `with_name` puts it there for an entry. Exact equality missed every
/// one of those, so `hi im eve, im feeling really low` followed by `what should i do` still got
/// the search hedge while the same pair without the name got a step. The line said is the
/// thing that matters, not whether a name was said with it, so the pool line is looked for
/// inside the reply - and case-folded, because the greeting in front of it drops the capital
/// ("Hi Eve — sorry to hear that. A walk...").
pub fn _says_one_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_flat = V::Undef;
    v_flat = rt::lower(&v_text)?;
    return Ok(V::Bool({ let mut r55 = false;
    'g55: for x56 in rt::iter(&v_said)? {
    let v_line = x56;
    if (rt::truthy(&v_line) && rt::contains(&v_flat, &rt::lower(&v_line)?)?) { r55 = true; break 'g55; }
    }
r55 }));
}
static SIG__says_one_of: rt::Sig = rt::Sig { name: "_says_one_of", params: &["text", "said"], positional: 2, vararg: false, kwarg: false };

/// A next step for a bare "what should i do" after one of the bot's own comfort lines.
///
/// `comfort_said` is the set of lines the calling composer can say as comfort, so each
/// composer decides which of its own threads count. A step asked for anywhere else - after a
/// recipe, a verdict, a safety line - is that thread's and this returns None.
pub fn step_when_low(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_comfort_said = a[2].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_last = V::Undef;
    let mut v_said = V::Undef;
    if !rt::truthy(&rt::method(&rt::g(n::G_A_STEP_ASK), "match", &[rt::strip(&rt::str(&{ let o57 = v_clean.clone(); if rt::truthy(&o57) { o57 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?) {
        return Ok(V::None);
    }
    v_turns = { let o58 = rt::get(&v_memory, rt::k(K + 17 /* turns */))?; if rt::truthy(&o58) { o58 } else { V::list(vec![]) } };
    v_turn = if (rt::truthy(&v_turns) && rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict])) { rt::index(&v_turns, &V::Int(-1))? } else { V::dict(rt::Dict::default()) };
    v_last = rt::strip(&{ let o60 = rt::get(&v_turn, rt::k(K + 18 /* bot */))?; if rt::truthy(&o60) { o60 } else { rt::k(K + 1 /*  */).clone() } })?;
    if (!rt::truthy(&v_last) || !rt::truthy(&self::_says_one_of(&[v_last.clone(), v_comfort_said.clone()])?)) {
        return Ok(V::None);
    }
    let r61: Result<(), rt::Exc> = 't61: {
        let _ = rt::tr!('t61, rt::import_from(crate::compose::badnews::ID, "reads_as_a_leaving_already_gone"));
        let _ = rt::tr!('t61, rt::import_from(crate::compose::badnews::ID, "reads_as_a_reported_leaving"));
        let _ = rt::tr!('t61, rt::import_from(crate::compose::badnews::ID, "reads_as_a_sacking"));
        let _ = rt::tr!('t61, rt::import_from(crate::compose::badnews::ID, "reads_as_bad_news"));
        let _ = rt::tr!('t61, rt::import_from(crate::compose::badnews::ID, "reads_as_the_leaving"));
        v_said = rt::tr!('t61, rt::method(rt::k(K + 9 /*   */), "join", &[rt::tr!('t61, rt::split(&rt::tr!('t61, rt::lower(&rt::str(&{ let o62 = rt::tr!('t61, rt::get(&v_turn, rt::k(K + 26 /* user */))); if rt::truthy(&o62) { o62 } else { rt::k(K + 1 /*  */).clone() } })))))], &[]));
        if rt::truthy(&rt::tr!('t61, crate::compose::badnews::reads_as_a_reported_leaving(&[v_said.clone()]))) {
            return Ok(V::None);
        }
        if (rt::truthy(&rt::tr!('t61, crate::compose::badnews::reads_as_bad_news(&[v_said.clone()]))) && !rt::truthy(&rt::tr!('t61, crate::compose::badnews::reads_as_the_leaving(&[v_said.clone()]))) && !rt::truthy(&rt::tr!('t61, crate::compose::badnews::reads_as_a_leaving_already_gone(&[v_said.clone()]))) && !rt::truthy(&rt::tr!('t61, crate::compose::badnews::reads_as_a_sacking(&[v_said.clone()])))) {
            return Ok(V::None);
        }
        Ok(())
    };
    if let Err(e61) = r61 {
        {
        }
    }
    return Ok(self::pick(&[rt::b(B::list, &[rt::g(n::G_STEP_WHEN_LOW)], &[])?, v_memory.clone(), v_clean.clone()])?);
}
static SIG_step_when_low: rt::Sig = rt::Sig { name: "step_when_low", params: &["clean", "memory", "comfort_said"], positional: 3, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_history, rt::import_from(crate::memory::ID, "history")?);
    rt::gset(n::G_NEGATORS, rt::b(B::frozenset, &[rt::k(K + 27).clone()], &[])?);
    rt::gset(n::G_NEARLY, rt::b(B::frozenset, &[rt::k(K + 28).clone()], &[])?);
    rt::gset(n::G_SAYS_IT_HAS_LINGERED, rt::pattern(rt::k(K + 29), &V::Int(2))?);
    rt::gset(n::G_STILL_AT_IT, rt::pattern(rt::k(K + 30 /* \\bstill\\b */), &V::Int(2))?);
    rt::gset(n::G__SHORT_RUN, rt::pattern(rt::k(K + 31), &V::Int(2))?);
    rt::gset(n::G_says_it_has_lingered, rt::def(&SIG_says_it_has_lingered, vec![V::Undef, V::Bool(false)], self::says_it_has_lingered));
    rt::gset(n::G_LINGERED_LINE, rt::k(K + 32).clone());
    rt::gset(n::G_AUX, rt::b(B::frozenset, &[rt::k(K + 33).clone()], &[])?);
    rt::gset(n::G_CONTRACTED_AUX, rt::b(B::frozenset, &[rt::k(K + 34).clone()], &[])?);
    rt::gset(n::G_negator, rt::def(&SIG_negator, vec![], self::negator));
    rt::gset(n::G_turned, rt::def(&SIG_turned, vec![], self::turned));
    rt::gset(n::G_DOUBT, rt::b(B::frozenset, &[rt::k(K + 35).clone()], &[])?);
    rt::gset(n::G_CANNOT, rt::b(B::frozenset, &[rt::k(K + 36).clone()], &[])?);
    rt::gset(n::G_turns_round, rt::def(&SIG_turns_round, vec![], self::turns_round));
    rt::gset(n::G_negated, rt::def(&SIG_negated, vec![V::Undef, V::Undef, V::Int(3)], self::negated));
    rt::gset(n::G_nearly, rt::def(&SIG_nearly, vec![V::Undef, V::Undef, V::Int(2)], self::nearly));
    rt::gset(n::G_SURE, rt::b(B::frozenset, &[rt::k(K + 37).clone()], &[])?);
    rt::gset(n::G_DOUBTED, rt::b(B::frozenset, &[rt::k(K + 38).clone()], &[])?);
    rt::gset(n::G_BELIEVE_IT, rt::b(B::frozenset, &[rt::k(K + 39).clone()], &[])?);
    rt::gset(n::G_doubted, rt::def(&SIG_doubted, vec![V::Undef, V::Int(4)], self::doubted));
    rt::gset(n::G__PERSON_WORD, rt::pattern(rt::k(K + 40), &V::Int(2))?);
    rt::gset(n::G_said_again, rt::def(&SIG_said_again, vec![], self::said_again));
    rt::gset(n::G__CAPITAL_I, rt::pattern(rt::k(K + 41 /* I(?:'|’|\\b) */), &V::Int(0))?);
    rt::gset(n::G__HELLO_OPENS, rt::k(K + 42).clone());
    rt::gset(n::G__ONE_WORD_THEN_A_BREAK, rt::pattern(rt::k(K + 43 /* ^([A-Za-z'\\u2019-]{1,20})\\s*(?:\\u2014|--|-|\\?|!|:|,) */), &V::Int(0))?);
    rt::gset(n::G__OPENS_A_SENTENCE, rt::b(B::frozenset, &[rt::split(rt::k(K + 44))?], &[])?);
    rt::gset(n::G__opens_with_a_name, rt::def(&SIG__opens_with_a_name, vec![], self::_opens_with_a_name));
    rt::gset(n::G_greet_with, rt::def(&SIG_greet_with, vec![], self::greet_with));
    rt::gset(n::G_OPENS_ON_A_FRAGMENT_QUESTION, rt::pattern(rt::k(K + 45 /* ^\\s*([A-Z][\\w'\\u2019]*(?:\\s+[\\w'\\u2019]+){0,3})\\?\\s */), &V::Int(0))?);
    rt::gset(n::G__NOT_A_FRAGMENT, rt::b(B::frozenset, &[rt::split(rt::k(K + 46))?], &[])?);
    rt::gset(n::G__asks_about_a_thing_nobody_said, rt::def(&SIG__asks_about_a_thing_nobody_said, vec![], self::_asks_about_a_thing_nobody_said));
    rt::gset(n::G_pick, rt::def(&SIG_pick, vec![V::Undef, V::Undef, rt::k(K + 1 /*  */).clone()], self::pick));
    rt::gset(n::G__name_just_given, rt::def(&SIG__name_just_given, vec![], self::_name_just_given));
    rt::gset(n::G_with_name, rt::def(&SIG_with_name, vec![], self::with_name));
    rt::gset(n::G_STEP_WHEN_LOW, rt::k(K + 47).clone());
    rt::gset(n::G_A_STEP_ASK, rt::pattern(rt::k(K + 48), &V::Int(2))?);
    rt::gset(n::G__says_one_of, rt::def(&SIG__says_one_of, vec![], self::_says_one_of));
    rt::gset(n::G_step_when_low, rt::def(&SIG_step_when_low, vec![], self::step_when_low));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
