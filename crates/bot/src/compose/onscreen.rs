//! Generated from `bot/compose/onscreen.py` by tools/py2rs.py.
//!
//! A follow-up about the answer the bot has just given is answered out of that answer.
//!
//!     how do i get rid of the smell in the washing machine
//!       "The black lives in the fold of the door seal: pull it open, wipe the fold with a cloth and
//!        a little white vinegar or a mould spray, and dry it. Leaving the door and the drawer open
//!        between washes is what stops the smell coming back."
//!     what should i do about the smell
//!       "That's beyond what I know well, sorry. Searching for it will turn up better sources than I
//!        can offer; tell me what you find and I'll help you make sense of it."
//!
//! No entry claims the second line and no module does either, so it reached the search hedge - and
//! the hedge is not true there, because the answer is on the person's screen already. The same on
//! "should i cut the leaves off" after the powdery mildew answer ("Not mine to decide, sorry") and on
//! "does that mean i should stop watering" after the white mould one. What the person wants is the
//! part of that answer their line is about, so the reply hands back the sentence of it that carries
//! the words they asked with - the sentence, not the whole answer, because the answer is a paragraph
//! and they have read it.
//!
//! Three things have to hold, and each is a way of not taking a turn that has a better answer: the
//! last turn was a knowledge answer (`_the_answer_to_hand_back` - not a hedge, and not one of the
//! composer's own notes, which add no fact), the line names no thing of its own (`what about a
//! helmet` wants a helmet, and no sentence of the bike answer gives one), and there is a sentence of
//! the answer worth handing back.
//!
//! It is asked from `bot/modules/greeting.py`, last, and only in place of a hedge: the composer's
//! repeat card ("that is all of what I know on it") is a real answer to the same question asked
//! twice, and the arbiter has rules for it (`bot/modules/arbiter.py`).

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 67;
const K: u32 = 6308;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 7947;
    pub const G_a_stop_ask: u32 = 7948;
    pub const G_fallback: u32 = 7949;
    pub const G_verdict: u32 = 7950;
    pub const G_ON_SCREEN_LINES: u32 = 7951;
    pub const G_STANDS_BY_LINES: u32 = 7952;
    pub const G_ON_SCREEN_ASK: u32 = 7953;
    pub const G_A_THING_NAMED_IN_FRONT: u32 = 7954;
    pub const G_A_STEP_IN_IT: u32 = 7955;
    pub const G_NOT_TO_HAND_BACK: u32 = 7956;
    pub const G_ASKS_WHAT_TO_DO: u32 = 7957;
    pub const G_POINTS_BACK: u32 = 7958;
    pub const G_NAMES_NOTHING_OF_ITS_OWN: u32 = 7959;
    pub const G_ASKS_RATHER_THAN_NAMES: u32 = 7960;
    pub const G_THE_THINGS_IT_COULD_BE_ABOUT: u32 = 7961;
    pub const G_WHO_TO_TALK_TO: u32 = 7962;
    pub const G_A_HELP_IN_IT: u32 = 7963;
    pub const G_A_BUY_ASK: u32 = 7964;
    pub const G_A_PURCHASE_IN_IT: u32 = 7965;
    pub const G_A_LEAD_IN: u32 = 7966;
    pub const G_QUOTED: u32 = 7967;
    pub const G_A_DECISION_ASK: u32 = 7968;
    pub const G_LONG_SENTENCE: u32 = 7969;
    pub const G_A_WORD_THAT_ONLY_JOINS: u32 = 7970;
    pub const G__DOUBLED: u32 = 7971;
    pub const G__stem: u32 = 7972;
    pub const G__the_same_word: u32 = 7973;
    pub const G__stems: u32 = 7974;
    pub const G_EFFORT_WORDS: u32 = 7975;
    pub const G__names_something_new: u32 = 7976;
    pub const G__the_words_in_the_chat: u32 = 7977;
    pub const G__the_answer_to_hand_back: u32 = 7978;
    pub const G__the_answer_is_a_card: u32 = 7979;
    pub const G_CLAUSE_AFTER_A_COLON: u32 = 7980;
    pub const G_A_LONG_SENTENCE_SPLIT: u32 = 7981;
    pub const G__the_parts: u32 = 7982;
    pub const G__the_sentence_to_hand_back: u32 = 7983;
    pub const G_A_GO_ON_ASK: u32 = 7984;
    pub const G_A_LIMIT_IN_IT: u32 = 7985;
    pub const G_ASKS_WHAT_DECIDES: u32 = 7986;
    pub const G_the_answer_on_screen: u32 = 7987;
    pub const G__ABOUT_THE_CONVERSATION: u32 = 7988;
    pub const G_earlier_turn: u32 = 7989;
    pub const G_talks_about_the_conversation: u32 = 7990;
}


/// The word without the ending that makes it a plural, a past tense or a participle.
///
/// The doubled last letter of "running", "stopped" and "getting" comes off too, so a question in
/// the plain form ("can i still run") meets the answer's "-ing" word ("drop the running mileage")
/// instead of looking like a thing the answer has never heard of.
pub fn _stem(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_ending = V::Undef;
    'l2: for x1 in rt::iter(rt::k(K + 0))? {
        v_ending = x1;
        if (rt::ge(&rt::sub(&V::int(rt::len(&v_word)?), &V::int(rt::len(&v_ending)?))?, &V::Int(4))? && rt::truthy(&rt::method(&v_word, "endswith", &[v_ending.clone()], &[])?)) {
            v_word = rt::slice(&v_word, &V::None, &rt::neg(&V::int(rt::len(&v_ending)?))?, &V::None)?;
            break 'l2;
        }
    }
    if (rt::ge(&V::int(rt::len(&v_word)?), &V::Int(4))? && rt::eq(&rt::index(&v_word, &V::Int(-1))?, &rt::index(&v_word, &V::Int(-2))?) && rt::contains(&rt::g(n::G__DOUBLED), &rt::index(&v_word, &V::Int(-1))?)?) {
        v_word = rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?;
    }
    return Ok(v_word.clone());
}
static SIG__stem: rt::Sig = rt::Sig { name: "_stem", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// True when `word` is in `said`, plurals and the -ing form counting as the same word.
pub fn _the_same_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_said = a[1].clone();
    if (rt::contains(&v_said, &v_word)? || rt::contains(&v_said, &rt::method(&v_word, "rstrip", &[rt::k(K + 1 /* s */).clone()], &[])?)? || rt::contains(&v_said, &rt::add(&v_word, rt::k(K + 1 /* s */))?)?) {
        return Ok(V::Bool(true));
    }
    if rt::contains(&self::_stems(&[v_said.clone()])?, &self::_stem(&[v_word.clone()])?)? {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::ge(&V::int(rt::len(&v_word)?), &V::Int(5))? && { let mut r3 = false;
    'g3: for x4 in rt::iter(&v_said)? {
    let v_other = x4;
    if (rt::ge(&V::int(rt::len(&v_other)?), &V::Int(5))? && rt::eq(&rt::slice(&v_word, &V::None, &V::Int(5), &V::None)?, &rt::slice(&v_other, &V::None, &V::Int(5), &V::None)?)) { r3 = true; break 'g3; }
    }
r3 })));
}
static SIG__the_same_word: rt::Sig = rt::Sig { name: "_the_same_word", params: &["word", "said"], positional: 2, vararg: false, kwarg: false };

pub fn _stems(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    return Ok(V::set({ let mut t5 = rt::Set::default();
    for x6 in rt::iter(&v_words)? {
    let v_word = x6;
    let y5 = self::_stem(&[v_word.clone()])?;
    rt::set_put(&mut t5, y5)?;
    }
t5 }));
}
static SIG__stems: rt::Sig = rt::Sig { name: "_stems", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// True when the line carries a word the answer has not got and that names a thing.
///
/// A word the answer shares is the same subject, a word that asks (`is that enough`, `how long`)
/// adds no subject at all, and a word that describes the thing the answer is about (`the smell`,
/// `the leak`) adds none either - but only when the chat has already named it, which is what
/// `in_the_chat` is. A verb in front of the thing is an action rather than a subject (`should i
/// cut the leaves off`); a verb at the end of the line is where a thing would be (`the school
/// run`) and counts like any other word. Anything else is something the answer does not have, and
/// it stands the reading down.
pub fn _names_something_new(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_mine = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_in_the_chat = a[2].clone();
    let mut v_last = V::Undef;
    let mut v_word = V::Undef;
    v_last = if rt::truthy(&v_mine) { rt::index(&v_mine, &V::Int(-1))? } else { rt::k(K + 2 /*  */).clone() };
    'l8: for x7 in rt::iter(&v_mine)? {
        v_word = x7;
        if rt::truthy(&self::_the_same_word(&[v_word.clone(), v_said.clone()])?) {
            continue 'l8;
        }
        if (rt::contains(&rt::g(n::G_ASKS_RATHER_THAN_NAMES), &v_word)? || rt::contains(&rt::g(n::G_EFFORT_WORDS), &v_word)?) {
            continue 'l8;
        }
        if (rt::contains(&rt::g(n::G_THE_THINGS_IT_COULD_BE_ABOUT), &v_word)? && rt::truthy(&self::_the_same_word(&[v_word.clone(), v_in_the_chat.clone()])?)) {
            continue 'l8;
        }
        if (!rt::eq(&v_word, &v_last) && rt::truthy(&rt::method(&rt::g(n::G_A_STEP_IN_IT), "search", &[v_word.clone()], &[])?)) {
            continue 'l8;
        }
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG__names_something_new: rt::Sig = rt::Sig { name: "_names_something_new", params: &["mine", "said", "in_the_chat"], positional: 3, vararg: false, kwarg: false };

/// Every word said in the exchange the answer belongs to: the line before it, and the answer.
pub fn _the_words_in_the_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_answer = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    v_words = rt::b(B::set, &[crate::compose::fallback::_flat_words(&[v_answer.clone()])?], &[])?;
    v_turns = V::list({ let mut l9: Vec<V> = Vec::new();
    for x10 in rt::iter(&{ let o11 = rt::get(&v_memory, rt::k(K + 3 /* turns */))?; if rt::truthy(&o11) { o11 } else { V::list(vec![]) } })? {
    let v_t = x10;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l9.push(v_t.clone());
    }
l9 });
    'l13: for x12 in rt::iter(&rt::slice(&v_turns, &V::Int(-2), &V::None, &V::None)?)? {
        v_turn = x12;
        let z14 = rt::b(B::set, &[crate::compose::fallback::_flat_words(&[rt::str(&{ let o15 = rt::get(&v_turn, rt::k(K + 4 /* user */))?; if rt::truthy(&o15) { o15 } else { rt::k(K + 2 /*  */).clone() } })])?], &[])?;
        rt::ior(&mut v_words, &z14)?;
    }
    return Ok(v_words.clone());
}
static SIG__the_words_in_the_chat: rt::Sig = rt::Sig { name: "_the_words_in_the_chat", params: &["memory", "answer"], positional: 2, vararg: false, kwarg: false };

/// The bot's last knowledge answer, skipping notes and repeats of it.
///
/// "what should i do about the smell" comes two turns after the answer, because the line
/// between them ("how do i clean it") was itself answered with the composer's "that was the
/// whole of my answer on it": the answer is still the one on the person's screen, so it is the
/// one to hand back. A turn of the composer's own is not an answer to come back with - the note
/// it wrote adds no fact - and a hedge is not either.
///
/// A safety card counts as a knowledge answer: "i was abused growing up" is answered with the
/// card that says flinching is what an old injury does, and "is that why i flinch" one line later
/// got "Searching for it will turn up better sources than I can offer". The card's own sentence is
/// the answer to that, and handing it back cannot take the card away - it was the turn before.
///
/// The reach itself is one check, in `bot/memory/history.py`, so that every module that reads a
/// follow-up out of an earlier turn steps back over the same turns (`the_answer_on_screen`).
pub fn _the_answer_to_hand_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let _ = rt::import_from(crate::memory::ID, "history")?;
    return Ok(crate::memory::history::the_answer_on_screen(&[v_memory.clone(), V::Int(3), rt::default(crate::memory::history::n::G_the_answer_on_screen, 2)])?);
}
static SIG__the_answer_to_hand_back: rt::Sig = rt::Sig { name: "_the_answer_to_hand_back", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Whether the answer above is a safety card rather than a knowledge entry.
pub fn _the_answer_is_a_card(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let _ = rt::import_from(crate::memory::ID, "history")?;
    return Ok(crate::memory::history::the_answer_is_a_card(&[v_memory.clone(), V::Int(3)])?);
}
static SIG__the_answer_is_a_card: rt::Sig = rt::Sig { name: "_the_answer_is_a_card", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The sentence, or its parts at a colon or a semicolon when it is too long to say on its own.
pub fn _the_parts(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_parts = V::Undef;
    if rt::le(&V::int(rt::len(&rt::split(&v_sentence)?)?), &rt::g(n::G_LONG_SENTENCE))? {
        return Ok(V::list(vec![v_sentence.clone()]));
    }
    v_parts = V::list({ let mut l16: Vec<V> = Vec::new();
    for x17 in rt::iter(&rt::method(&rt::g(n::G_A_LONG_SENTENCE_SPLIT), "split", &[v_sentence.clone()], &[])?)? {
    let v_one = x17;
    if !rt::truthy(&rt::strip(&v_one)?) { continue; }
    l16.push(rt::strip(&v_one)?);
    }
l16 });
    if rt::lt(&V::int(rt::len(&v_parts)?), &V::Int(2))? {
        return Ok(V::list(vec![v_sentence.clone()]));
    }
    return Ok(rt::add(&V::list(vec![rt::index(&v_parts, &V::Int(0))?]), &V::list({ let mut l18: Vec<V> = Vec::new();
    for x19 in rt::iter(&rt::slice(&v_parts, &V::Int(1), &V::None, &V::None)?)? {
    let v_one = x19;
    l18.push(rt::add(&rt::method(&rt::index(&v_one, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_one, &V::Int(1), &V::None, &V::None)?)?);
    }
l18 }))?);
}
static SIG__the_parts: rt::Sig = rt::Sig { name: "_the_parts", params: &["sentence"], positional: 1, vararg: false, kwarg: false };

/// `sentence`, or its clause after a colon when that is the part the line asks about.
pub fn _the_sentence_to_hand_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_mine = a[1].clone();
    let mut v_said = a[2].clone();
    let mut v_tail = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_in_the_clause = V::Undef;
    v_tail = rt::method(&rt::g(n::G_CLAUSE_AFTER_A_COLON), "search", &[v_sentence.clone()], &[])?;
    if rt::truthy(&v_tail) {
        v_clause = rt::strip(&rt::method(&v_tail, "group", &[V::Int(1)], &[])?)?;
        v_in_the_clause = V::Bool({ let mut r20 = false;
        'g20: for x21 in rt::iter(&v_mine)? {
        let v_word = x21;
        if rt::truthy(&self::_the_same_word(&[v_word.clone(), rt::b(B::set, &[crate::compose::fallback::_flat_words(&[v_clause.clone()])?], &[])?])?) { r20 = true; break 'g20; }
        }
r20 });
        if (rt::ge(&V::int(rt::len(&rt::split(&v_clause)?)?), &V::Int(6))? && (rt::truthy(&v_in_the_clause) || rt::eq(&rt::b(B::sum, &[rt::generator({ let mut l22: Vec<V> = Vec::new();
        for x23 in rt::iter(&v_mine)? {
        let v_word = x23;
        if !rt::truthy(&self::_the_same_word(&[v_word.clone(), v_said.clone()])?) { continue; }
        l22.push(V::Int(1));
        }
l22 })], &[])?, &V::Int(0)))) {
            v_sentence = rt::add(&rt::method(&rt::index(&v_clause, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_clause, &V::Int(1), &V::None, &V::None)?)?;
        }
    }
    return Ok(v_sentence.clone());
}
static SIG__the_sentence_to_hand_back: rt::Sig = rt::Sig { name: "_the_sentence_to_hand_back", params: &["sentence", "mine", "said"], positional: 3, vararg: false, kwarg: false };

/// The sentence of the last answer that answers this line, framed, or "" for none.
///
/// Only a knowledge answer or a safety card counts (`_the_answer_to_hand_back`), because a card's
/// answer is the thing worth handing back: the composer's own line has no entry behind it to come
/// back with, and a reply that is already an acknowledgement hands back nothing.
pub fn the_answer_on_screen(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_answer = V::Undef;
    let mut v_sentences = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_said = V::Undef;
    let mut v_asks_who_to_talk_to = V::Undef;
    let mut v_best = V::Undef;
    let mut v_best_score = V::Undef;
    let mut v_first_step = V::Undef;
    let mut v_opening = V::Undef;
    let mut v_steps = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_step = V::Undef;
    let mut v_piece = V::Undef;
    let mut v_words = V::Undef;
    let mut v_score = V::Undef;
    let mut v_says_it_again = V::Undef;
    let mut v_already = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_source = V::Undef;
    let mut v_place = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_first_said = V::Undef;
    let mut v_given = V::Undef;
    let mut v_frames = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_flat = V::Undef;
    let mut v_recent = V::Undef;
    let r24: Result<(), rt::Exc> = 't24: {
        v_clean = rt::tr!('t24, rt::method(rt::k(K + 5 /*   */), "join", &[rt::tr!('t24, rt::split(&rt::tr!('t24, rt::lower(&rt::str(&{ let o25 = v_text.clone(); if rt::truthy(&o25) { o25 } else { rt::k(K + 2 /*  */).clone() } })))))], &[]));
        if (!rt::truthy(&v_clean) || !rt::truthy(&rt::tr!('t24, rt::method(&rt::g(n::G_ON_SCREEN_ASK), "match", &[v_clean.clone()], &[])))) {
            return Ok(rt::k(K + 2 /*  */).clone());
        }
        if rt::truthy(&rt::tr!('t24, rt::method(&rt::g(n::G_A_THING_NAMED_IN_FRONT), "match", &[v_clean.clone()], &[]))) {
            return Ok(rt::k(K + 2 /*  */).clone());
        }
        if rt::tr!('t24, rt::gt(&V::int(rt::tr!('t24, rt::len(&rt::tr!('t24, rt::split(&v_clean))))), &V::Int(8))) {
            return Ok(rt::k(K + 2 /*  */).clone());
        }
        if rt::truthy(&rt::tr!('t24, crate::compose::fallback::_hedged_recently(&[v_memory.clone(), V::Int(3)]))) {
            return Ok(rt::k(K + 2 /*  */).clone());
        }
        v_answer = rt::tr!('t24, rt::method(rt::k(K + 5 /*   */), "join", &[rt::tr!('t24, rt::split(&rt::str(&{ let o26 = rt::tr!('t24, self::_the_answer_to_hand_back(&[v_memory.clone()])); if rt::truthy(&o26) { o26 } else { rt::k(K + 2 /*  */).clone() } })))], &[]));
        if !rt::truthy(&v_answer) {
            return Ok(rt::k(K + 2 /*  */).clone());
        }
        v_sentences = V::list({ let mut l27: Vec<V> = Vec::new();
        for x28 in rt::tr!('t24, rt::iter(&rt::tr!('t24, rt::b(B::re_split, &[rt::k(K + 6 /* (?<=[.!?])\\s+ */).clone(), v_answer.clone()], &[])))) {
        let v_one = x28;
        if !rt::truthy(&rt::tr!('t24, rt::strip(&v_one))) { continue; }
        l27.push(rt::tr!('t24, rt::strip(&v_one)));
        }
l27 });
        v_mine = V::list({ let mut l29: Vec<V> = Vec::new();
        for x30 in rt::tr!('t24, rt::iter(&rt::tr!('t24, crate::compose::fallback::content_words(&[v_clean.clone()])))) {
        let v_word = x30;
        if !!rt::tr!('t24, rt::contains(&rt::g(n::G_A_WORD_THAT_ONLY_JOINS), &v_word)) { continue; }
        l29.push(v_word.clone());
        }
l29 });
        v_said = rt::tr!('t24, rt::b(B::set, &[rt::tr!('t24, crate::compose::fallback::_flat_words(&[v_answer.clone()]))], &[]));
        v_asks_who_to_talk_to = { let o31 = V::Bool(rt::truthy(&rt::tr!('t24, rt::method(&rt::g(n::G_WHO_TO_TALK_TO), "search", &[v_clean.clone()], &[])))); if !rt::truthy(&o31) { o31 } else { rt::tr!('t24, self::_the_answer_is_a_card(&[v_memory.clone()])) } };
        if (!rt::truthy(&v_asks_who_to_talk_to) && !{ let mut r32 = true;
        'g32: for x33 in rt::tr!('t24, rt::iter(&v_mine)) {
        let v_word = x33;
        if !rt::tr!('t24, rt::contains(&rt::g(n::G_NAMES_NOTHING_OF_ITS_OWN), &v_word)) { r32 = false; break 'g32; }
        }
r32 } && rt::truthy(&rt::tr!('t24, self::_names_something_new(&[v_mine.clone(), v_said.clone(), rt::tr!('t24, self::_the_words_in_the_chat(&[v_memory.clone(), v_answer.clone()]))])))) {
            return Ok(rt::k(K + 2 /*  */).clone());
        }
        let p34_0 = rt::k(K + 2 /*  */).clone();
        let p34_1 = V::Int(0);
        let p34_2 = rt::k(K + 2 /*  */).clone();
        let p34_3 = rt::k(K + 2 /*  */).clone();
        v_best = p34_0;
        v_best_score = p34_1;
        v_first_step = p34_2;
        v_opening = p34_3;
        v_steps = V::list(vec![]);
        'l36: for x35 in rt::tr!('t24, rt::iter(&v_sentences)) {
            v_sentence = x35;
            if (rt::tr!('t24, rt::lt(&V::int(rt::tr!('t24, rt::len(&rt::tr!('t24, rt::split(&v_sentence))))), &V::Int(5))) || rt::truthy(&rt::tr!('t24, rt::method(&v_sentence, "endswith", &[rt::k(K + 7 /* ? */).clone()], &[])))) {
                continue 'l36;
            }
            if rt::truthy(&rt::tr!('t24, rt::method(&rt::g(n::G_NOT_TO_HAND_BACK), "match", &[v_sentence.clone()], &[]))) {
                continue 'l36;
            }
            if rt::truthy(&rt::tr!('t24, rt::method(&rt::g(n::G_QUOTED), "search", &[v_sentence.clone()], &[]))) {
                continue 'l36;
            }
            if { let mut r37 = false;
            'g37: for x38 in rt::tr!('t24, rt::iter(&rt::g(crate::compose::fallback::n::G_PUNT))) {
            let v_punt = x38;
            if rt::tr!('t24, rt::contains(&rt::tr!('t24, rt::lower(&v_sentence)), &v_punt)) { r37 = true; break 'g37; }
            }
r37 } {
                continue 'l36;
            }
            v_step = V::Bool(rt::truthy(&rt::tr!('t24, rt::method(&rt::g(n::G_A_STEP_IN_IT), "search", &[v_sentence.clone()], &[]))));
            if rt::truthy(&v_step) {
                let _ = rt::tr!('t24, rt::method(&v_steps, "append", &[v_sentence.clone()], &[]));
                if !rt::truthy(&v_first_step) {
                    v_first_step = v_sentence.clone();
                }
            }
            if !rt::truthy(&v_opening) {
                v_opening = v_sentence.clone();
            }
            'l40: for x39 in rt::tr!('t24, rt::iter(&rt::tr!('t24, self::_the_parts(&[v_sentence.clone()])))) {
                v_piece = x39;
                if rt::tr!('t24, rt::gt(&V::int(rt::tr!('t24, rt::len(&rt::tr!('t24, rt::split(&v_piece))))), &rt::g(n::G_LONG_SENTENCE))) {
                    continue 'l40;
                }
                v_words = rt::tr!('t24, rt::b(B::set, &[rt::tr!('t24, crate::compose::fallback::_flat_words(&[v_piece.clone()]))], &[]));
                v_score = rt::tr!('t24, rt::b(B::sum, &[rt::generator({ let mut l41: Vec<V> = Vec::new();
                for x42 in rt::tr!('t24, rt::iter(&v_mine)) {
                let v_word = x42;
                if !rt::truthy(&rt::tr!('t24, self::_the_same_word(&[v_word.clone(), v_words.clone()]))) { continue; }
                l41.push(V::Int(1));
                }
l41 })], &[]));
                if (rt::truthy(&v_score) && rt::tr!('t24, rt::gt(&v_score, &v_best_score))) {
                    let p43_0 = v_piece.clone();
                    let p43_1 = v_score.clone();
                    v_best = p43_0;
                    v_best_score = p43_1;
                }
            }
        }
        if (!rt::truthy(&v_best) && rt::truthy(&v_first_step) && rt::truthy(&rt::tr!('t24, rt::method(&rt::g(n::G_ASKS_WHAT_TO_DO), "search", &[v_clean.clone()], &[]))) && rt::truthy(&rt::tr!('t24, rt::method(&rt::g(n::G_POINTS_BACK), "search", &[v_clean.clone()], &[])))) {
            v_best = v_first_step.clone();
        }
        v_says_it_again = V::Bool(false);
        if (rt::truthy(&v_asks_who_to_talk_to) && !rt::truthy(&v_best)) {
            'l45: for x44 in rt::tr!('t24, rt::iter(&v_sentences)) {
                v_sentence = x44;
                if (rt::truthy(&rt::tr!('t24, rt::method(&rt::g(n::G_A_HELP_IN_IT), "search", &[v_sentence.clone()], &[]))) && !rt::truthy(&rt::tr!('t24, rt::method(&rt::g(n::G_NOT_TO_HAND_BACK), "match", &[v_sentence.clone()], &[])))) {
                    v_best = v_sentence.clone();
                    break 'l45;
                }
            }
        }
        if (!rt::truthy(&v_best) && rt::truthy(&v_opening) && rt::truthy(&v_asks_who_to_talk_to)) {
            let p46_0 = v_opening.clone();
            let p46_1 = V::Bool(true);
            v_best = p46_0;
            v_says_it_again = p46_1;
        }
        if (!rt::truthy(&v_best) && rt::truthy(&v_mine) && { let mut r47 = true;
        'g47: for x48 in rt::tr!('t24, rt::iter(&v_mine)) {
        let v_word = x48;
        if !rt::tr!('t24, rt::contains(&rt::g(n::G_NAMES_NOTHING_OF_ITS_OWN), &v_word)) { r47 = false; break 'g47; }
        }
r47 }) {
            let p49_0 = v_opening.clone();
            let p49_1 = V::Bool(true);
            v_best = p49_0;
            v_says_it_again = p49_1;
        }
        if (!rt::truthy(&v_best) && rt::truthy(&rt::tr!('t24, rt::method(&rt::g(n::G_A_GO_ON_ASK), "search", &[v_clean.clone()], &[])))) {
            v_best = 'n50: {             for x51 in rt::tr!('t24, rt::iter(&v_steps)) {
            let v_one = x51;
            if !(rt::truthy(&rt::tr!('t24, rt::method(&rt::g(n::G_A_LIMIT_IN_IT), "search", &[v_one.clone()], &[]))) || rt::truthy(&rt::tr!('t24, rt::method(&rt::g(n::G_ASKS_WHAT_DECIDES), "search", &[v_one.clone()], &[])))) { continue; }
            break 'n50 v_one.clone();
            }
rt::k(K + 2 /*  */).clone() };
        }
        if !rt::truthy(&v_best) {
            return Ok(rt::k(K + 2 /*  */).clone());
        }
        if (rt::truthy(&rt::tr!('t24, rt::method(&rt::g(n::G_A_DECISION_ASK), "search", &[v_clean.clone()], &[]))) && !rt::truthy(&rt::tr!('t24, rt::method(&rt::g(n::G_A_STEP_IN_IT), "search", &[v_best.clone()], &[])))) {
            return Ok(rt::k(K + 2 /*  */).clone());
        }
        if (rt::truthy(&rt::tr!('t24, rt::method(&rt::g(n::G_A_BUY_ASK), "search", &[v_clean.clone()], &[]))) && !rt::truthy(&rt::tr!('t24, rt::method(&rt::g(n::G_A_PURCHASE_IN_IT), "search", &[v_best.clone()], &[])))) {
            return Ok(rt::k(K + 2 /*  */).clone());
        }
        v_already = rt::tr!('t24, rt::method(rt::k(K + 5 /*   */), "join", &[rt::tr!('t24, crate::compose::fallback::_flat_words(&[v_best.clone()]))], &[]));
        v_turns = V::list({ let mut l52: Vec<V> = Vec::new();
        for x53 in rt::tr!('t24, rt::iter(&{ let o54 = rt::tr!('t24, rt::get(&v_memory, rt::k(K + 3 /* turns */))); if rt::truthy(&o54) { o54 } else { V::list(vec![]) } })) {
        let v_t = x53;
        if !rt::isa(&v_t, &[B::dict]) { continue; }
        l52.push(v_t.clone());
        }
l52 });
        v_source = V::Int(-1);
        'l56: for x55 in rt::tr!('t24, rt::iter(&rt::tr!('t24, rt::b(B::enumerate, &[v_turns.clone()], &[])))) {
            let w57 = x55;
            let u57 = rt::tr!('t24, rt::unpack(&w57, 2));
            v_place = u57[0].clone();
            v_turn = u57[1].clone();
            if rt::eq(&rt::str(&{ let o58 = rt::tr!('t24, rt::get(&v_turn, rt::k(K + 8 /* bot */))); if rt::truthy(&o58) { o58 } else { rt::k(K + 2 /*  */).clone() } }), &v_answer) {
                v_source = v_place.clone();
            }
        }
        'l60: for x59 in rt::tr!('t24, rt::iter(&rt::tr!('t24, rt::slice(&v_turns, &rt::tr!('t24, rt::add(&v_source, &V::Int(1))), &V::None, &V::None)))) {
            v_turn = x59;
            if (rt::truthy(&v_already) && rt::tr!('t24, rt::contains(&rt::tr!('t24, rt::method(rt::k(K + 5 /*   */), "join", &[rt::tr!('t24, crate::compose::fallback::_flat_words(&[rt::str(&{ let o61 = rt::tr!('t24, rt::get(&v_turn, rt::k(K + 8 /* bot */))); if rt::truthy(&o61) { o61 } else { rt::k(K + 2 /*  */).clone() } })]))], &[])), &v_already))) {
                return Ok(rt::k(K + 2 /*  */).clone());
            }
        }
        if !rt::truthy(&v_says_it_again) {
            v_best = rt::tr!('t24, self::_the_sentence_to_hand_back(&[v_best.clone(), v_mine.clone(), v_said.clone()]));
        }
        v_first_said = rt::tr!('t24, rt::method(rt::k(K + 5 /*   */), "join", &[rt::tr!('t24, crate::compose::fallback::_flat_words(&[v_answer.clone()]))], &[]));
        if (!rt::truthy(&v_says_it_again) && rt::truthy(&rt::tr!('t24, rt::method(&v_first_said, "startswith", &[rt::tr!('t24, rt::slice(&rt::tr!('t24, rt::method(rt::k(K + 5 /*   */), "join", &[rt::tr!('t24, crate::compose::fallback::_flat_words(&[v_best.clone()]))], &[])), &V::None, &V::Int(60), &V::None))], &[])))) {
            return Ok(rt::k(K + 2 /*  */).clone());
        }
        v_given = rt::tr!('t24, rt::method(&rt::g(n::G_A_LEAD_IN), "sub", &[rt::k(K + 2 /*  */).clone(), v_best.clone()], &[]));
        if (rt::truthy(&v_given) && !rt::eq(&v_given, &v_best)) {
            v_best = rt::tr!('t24, rt::add(&rt::tr!('t24, rt::method(&rt::tr!('t24, rt::index(&v_given, &V::Int(0))), "upper", &[], &[])), &rt::tr!('t24, rt::slice(&v_given, &V::Int(1), &V::None, &V::None))));
        }
        if rt::truthy(&rt::tr!('t24, crate::understanding::kinds::a_stop_ask(&[v_clean.clone()]))) {
            v_frames = rt::g(n::G_STANDS_BY_LINES);
        } else {
            v_frames = if rt::truthy(&v_says_it_again) { rt::tr!('t24, rt::slice(&rt::g(n::G_ON_SCREEN_LINES), &V::None, &V::Int(1), &V::None)) } else { rt::g(n::G_ON_SCREEN_LINES) };
        }
        v_reply = rt::tr!('t24, rt::method(&rt::tr!('t24, crate::compose::fallback_chain::_choose(&[v_frames.clone(), v_memory.clone(), v_clean.clone(), V::None])), "replace", &[rt::k(K + 9 /* {said} */).clone(), v_best.clone()], &[]));
        v_flat = rt::tr!('t24, rt::method(rt::k(K + 5 /*   */), "join", &[rt::tr!('t24, crate::compose::fallback::_flat_words(&[v_reply.clone()]))], &[]));
        v_recent = V::set({ let mut t62 = rt::Set::default();
        for x63 in rt::tr!('t24, rt::iter(&rt::tr!('t24, rt::slice(&{ let o64 = rt::tr!('t24, rt::get(&v_memory, rt::k(K + 3 /* turns */))); if rt::truthy(&o64) { o64 } else { V::list(vec![]) } }, &V::Int(-3), &V::None, &V::None)))) {
        let v_t = x63;
        if !rt::isa(&v_t, &[B::dict]) { continue; }
        let y62 = rt::tr!('t24, rt::method(rt::k(K + 5 /*   */), "join", &[rt::tr!('t24, crate::compose::fallback::_flat_words(&[rt::str(&{ let o65 = rt::tr!('t24, rt::get(&v_t, rt::k(K + 8 /* bot */))); if rt::truthy(&o65) { o65 } else { rt::k(K + 2 /*  */).clone() } })]))], &[]));
        rt::tr!('t24, rt::set_put(&mut t62, y62));
        }
t62 });
        if rt::tr!('t24, rt::contains(&v_recent, &v_flat)) {
            return Ok(rt::k(K + 2 /*  */).clone());
        }
        return Ok(v_reply.clone());
        Ok(())
    };
    if let Err(e24) = r24 {
        {
            return Ok(rt::k(K + 2 /*  */).clone());
        }
    }
    unreachable!();
}
static SIG_the_answer_on_screen: rt::Sig = rt::Sig { name: "the_answer_on_screen", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether anything has been said before this line.
///
/// The runtime appends the turn after the modules have answered, so a memory with no turns in it
/// is the opening line of a chat and any turn at all means there is a conversation.
pub fn earlier_turn(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 3 /* turns */))? } else { V::None };
    return Ok(V::Bool((rt::isa(&v_turns, &[B::list]) && rt::truthy(&v_turns))));
}
static SIG_earlier_turn: rt::Sig = rt::Sig { name: "earlier_turn", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Whether a reply refers to something said before it in this conversation.
///
/// Only the reply's own words are read: a line that says "as I said" or "you said earlier" is
/// standing on an earlier turn whether or not one happened, and that is the whole test. What the
/// person's own life refers to is not this: "welcome back from Leeds" answers someone who has
/// just come back from Leeds on the first line, so the pools whose lines are about a real return
/// (`trip`, `back_from`) are left alone, and the pools that are only about returning to a chat
/// are answered as a greeting instead (`FIRST_LINE_POOL` in `bot/modules/chat.py`).
pub fn talks_about_the_conversation(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_unquoted = V::Undef;
    v_unquoted = rt::b(B::re_sub, &[rt::k(K + 10 /* [\\\"“][^\\\"”]*[\\\"”] */).clone(), rt::k(K + 5 /*   */).clone(), rt::str(&{ let o66 = v_reply.clone(); if rt::truthy(&o66) { o66 } else { rt::k(K + 2 /*  */).clone() } })], &[])?;
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__ABOUT_THE_CONVERSATION), "search", &[v_unquoted.clone()], &[])?)));
}
static SIG_talks_about_the_conversation: rt::Sig = rt::Sig { name: "talks_about_the_conversation", params: &["reply"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_a_stop_ask, rt::import_from(crate::understanding::kinds::ID, "a_stop_ask")?);
    rt::gset(n::G_fallback, rt::import_from(crate::compose::ID, "fallback")?);
    rt::gset(n::G_verdict, rt::import_from(crate::compose::ID, "verdict")?);
    rt::gset(n::G_ON_SCREEN_LINES, rt::k(K + 11).clone());
    rt::gset(n::G_STANDS_BY_LINES, rt::k(K + 12).clone());
    rt::gset(n::G_ON_SCREEN_ASK, rt::pattern(rt::k(K + 13), &V::Int(2))?);
    rt::gset(n::G_A_THING_NAMED_IN_FRONT, rt::pattern(rt::k(K + 14 /* ^(?:so|and|but|ok|okay|then|also)?\\s*,?\\s*what about\\b */), &V::Int(2))?);
    rt::gset(n::G_A_STEP_IN_IT, rt::pattern(rt::k(K + 15), &V::Int(2))?);
    rt::gset(n::G_NOT_TO_HAND_BACK, rt::pattern(rt::k(K + 16), &V::Int(2))?);
    rt::gset(n::G_ASKS_WHAT_TO_DO, rt::pattern(rt::k(K + 17), &V::Int(2))?);
    rt::gset(n::G_POINTS_BACK, rt::pattern(rt::k(K + 18), &V::Int(2))?);
    rt::gset(n::G_NAMES_NOTHING_OF_ITS_OWN, rt::b(B::frozenset, &[rt::k(K + 19).clone()], &[])?);
    rt::gset(n::G_ASKS_RATHER_THAN_NAMES, rt::b(B::frozenset, &[rt::split(rt::k(K + 20))?], &[])?);
    rt::gset(n::G_THE_THINGS_IT_COULD_BE_ABOUT, rt::b(B::frozenset, &[rt::split(rt::k(K + 21))?], &[])?);
    rt::gset(n::G_WHO_TO_TALK_TO, rt::pattern(rt::k(K + 22), &V::Int(2))?);
    rt::gset(n::G_A_HELP_IN_IT, rt::pattern(rt::k(K + 23), &V::Int(2))?);
    rt::gset(n::G_A_BUY_ASK, rt::pattern(rt::k(K + 24), &V::Int(2))?);
    rt::gset(n::G_A_PURCHASE_IN_IT, rt::pattern(rt::k(K + 25), &V::Int(2))?);
    rt::gset(n::G_A_LEAD_IN, rt::pattern(rt::k(K + 26 /* ^(?:so|then|and|but|also|now|first|next),?\\s+ */), &V::Int(2))?);
    rt::gset(n::G_QUOTED, rt::pattern(rt::k(K + 27 /* [\\\"\\u201c\\u201d][^\\\"\\u201c\\u201d]{2,}[\\\"\\u201c\\u201d] */), &V::Int(0))?);
    rt::gset(n::G_A_DECISION_ASK, rt::pattern(rt::k(K + 28 /* \\b(?:should|shall|ought)\\s+i\\b|\\bis it worth\\b|\\bdo i need\\b */), &V::Int(2))?);
    rt::gset(n::G_LONG_SENTENCE, V::Int(52));
    rt::gset(n::G_A_WORD_THAT_ONLY_JOINS, rt::b(B::frozenset, &[rt::split(rt::k(K + 29))?], &[])?);
    rt::gset(n::G__DOUBLED, rt::k(K + 30 /* bdgmnprtl */).clone());
    rt::gset(n::G__stem, rt::def(&SIG__stem, vec![], self::_stem));
    rt::gset(n::G__the_same_word, rt::def(&SIG__the_same_word, vec![], self::_the_same_word));
    rt::gset(n::G__stems, rt::def(&SIG__stems, vec![], self::_stems));
    rt::gset(n::G_EFFORT_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 31))?], &[])?);
    rt::gset(n::G__names_something_new, rt::def(&SIG__names_something_new, vec![], self::_names_something_new));
    rt::gset(n::G__the_words_in_the_chat, rt::def(&SIG__the_words_in_the_chat, vec![], self::_the_words_in_the_chat));
    rt::gset(n::G__the_answer_to_hand_back, rt::def(&SIG__the_answer_to_hand_back, vec![], self::_the_answer_to_hand_back));
    rt::gset(n::G__the_answer_is_a_card, rt::def(&SIG__the_answer_is_a_card, vec![], self::_the_answer_is_a_card));
    rt::gset(n::G_CLAUSE_AFTER_A_COLON, rt::pattern(rt::k(K + 32 /* :\\s+(.+)$ */), &V::Int(0))?);
    rt::gset(n::G_A_LONG_SENTENCE_SPLIT, rt::pattern(rt::k(K + 33 /* :\\s+|;\\s+ */), &V::Int(0))?);
    rt::gset(n::G__the_parts, rt::def(&SIG__the_parts, vec![], self::_the_parts));
    rt::gset(n::G__the_sentence_to_hand_back, rt::def(&SIG__the_sentence_to_hand_back, vec![], self::_the_sentence_to_hand_back));
    rt::gset(n::G_A_GO_ON_ASK, rt::pattern(rt::k(K + 34), &V::Int(2))?);
    rt::gset(n::G_A_LIMIT_IN_IT, rt::pattern(rt::k(K + 35), &V::Int(2))?);
    rt::gset(n::G_ASKS_WHAT_DECIDES, rt::pattern(rt::k(K + 36), &V::Int(2))?);
    rt::gset(n::G_the_answer_on_screen, rt::def(&SIG_the_answer_on_screen, vec![], self::the_answer_on_screen));
    rt::gset(n::G__ABOUT_THE_CONVERSATION, rt::pattern(rt::k(K + 37), &V::Int(2))?);
    rt::gset(n::G_earlier_turn, rt::def(&SIG_earlier_turn, vec![], self::earlier_turn));
    rt::gset(n::G_talks_about_the_conversation, rt::def(&SIG_talks_about_the_conversation, vec![], self::talks_about_the_conversation));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
