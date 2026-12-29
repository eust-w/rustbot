//! Generated from `bot/compose/lead.py` by tools/py2rs.py.
//!
//! The answer in the first sentence, for every answer module at once.
//!
//! Two rules live here, both about the same thing: STYLE.md's "the answer in the first sentence",
//! read from `memory["understood"]["wants"]`. The first turns a method round when a card written for
//! "how long" is asked "how"; the second puts a row's own declared opening (`entry(..., lead=...)`)
//! in front of a card that is written for the harder question and has the plain one to answer too
//! (`entry(..., lead=("yesno", "Usually, yes"))`: the shape of line, then the sentence owed to it).
//! Both are read by the one place every knowledge row is rendered (`bot/modules/answers.py`), so a
//! row in any domain gets them without a module changing.
//!
//! STYLE.md asks for the answer in the first sentence. A row that holds a dish holds one answer for
//! every way the dish is asked about, so it is written the way the clock asks for it: "About 40
//! minutes start to finish. Fry 500g mince hard ...". That is the answer to "how long does chilli
//! take" and it is not the answer to "how do i make chilli", which is the method the person came
//! for: read out, the first thing they get is a duration they did not ask for, and the paragraph
//! that tells them what to do starts in the second sentence.
//!
//! So when the line asks for the method (`memory["understood"]["wants"]` is `steps`), a reply whose
//! opening sentence is only the total time of the job is turned round: the method leads and the
//! total time closes the answer, where it is still useful and no longer in the way of it. Nothing is
//! added, cut or reworded - the same sentence moves to the end - and every other ask is left exactly
//! as it is, because "how long" wants the clock first and a limit or a fault is not this file's.
//!
//! The move is safe because the sentence it moves says only how long the whole thing takes: it
//! carries "start to finish", "from start to finish", "in total", "altogether" or "all in", so it is
//! a summary of the job and not one step's own time ("simmer 30 minutes" stays where it is, inside
//! the method it belongs to).

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 47;
const K: u32 = 5128;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 6818;
    pub const G_fit: u32 = 6819;
    pub const G__TOTAL: u32 = 6820;
    pub const G__OPENING: u32 = 6821;
    pub const G__METHOD: u32 = 6822;
    pub const G__SIGNPOST: u32 = 6823;
    pub const G__sentences: u32 = 6824;
    pub const G__SENTENCE_END: u32 = 6825;
    pub const G__ABBREVIATION_END: u32 = 6826;
    pub const G__wants_the_method: u32 = 6827;
    pub const G__ASKS_HOW_OFTEN: u32 = 6828;
    pub const G__A_RATE: u32 = 6829;
    pub const G_rate_first: u32 = 6830;
    pub const G_answer_first: u32 = 6831;
    pub const G__VERDICT_OPENS: u32 = 6832;
    pub const G__THINKING_IT_OVER: u32 = 6833;
    pub const G_verdict_first: u32 = 6834;
    pub const G_method_first: u32 = 6835;
    pub const G__CAUSE_SENTENCE: u32 = 6836;
    pub const G__wants_the_cause: u32 = 6837;
    pub const G_cause_first: u32 = 6838;
    pub const G__HARD: u32 = 6839;
    pub const G__SAID_WORD: u32 = 6840;
    pub const G__the_want: u32 = 6841;
    pub const G__the_opening: u32 = 6842;
    pub const G__already_said: u32 = 6843;
    pub const G__the_own_sentence_holding: u32 = 6844;
    pub const G_the_sentence_owed: u32 = 6845;
    pub const G__LIFTABLE: u32 = 6846;
    pub const G__POINTS_BACKWARDS: u32 = 6847;
    pub const G__OPENS_WITH_SYMPATHY: u32 = 6848;
    pub const G__OPENS_WITH_A_WARNING: u32 = 6849;
    pub const G__SHARED_WORDS: u32 = 6850;
    pub const G__words: u32 = 6851;
    pub const G__names_the_line: u32 = 6852;
    pub const G__sentence_stands_alone: u32 = 6853;
    pub const G_shape: u32 = 6854;
}


/// The reply's sentences, in order, with their own punctuation kept.
pub fn _sentences(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_out = V::Undef;
    let mut v_start = V::Undef;
    let mut v_end = V::Undef;
    let mut v_before = V::Undef;
    v_text = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o1 = v_reply.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&v_text) {
        return Ok(V::list(vec![]));
    }
    let p2_0 = V::list(vec![]);
    let p2_1 = V::Int(0);
    v_out = p2_0;
    v_start = p2_1;
    'l4: for x3 in rt::iter(&rt::method(&rt::g(n::G__SENTENCE_END), "finditer", &[v_text.clone()], &[])?)? {
        v_end = x3;
        v_before = rt::slice(&v_text, &v_start, &rt::method(&v_end, "start", &[], &[])?, &V::None)?;
        if rt::truthy(&rt::method(&rt::g(n::G__ABBREVIATION_END), "search", &[v_before.clone()], &[])?) {
            continue 'l4;
        }
        let _ = rt::method(&v_out, "append", &[rt::strip(&rt::slice(&v_text, &v_start, &rt::method(&v_end, "start", &[], &[])?, &V::None)?)?], &[])?;
        v_start = rt::method(&v_end, "end", &[], &[])?;
    }
    if rt::truthy(&rt::strip(&rt::slice(&v_text, &v_start, &V::None, &V::None)?)?) {
        let _ = rt::method(&v_out, "append", &[rt::strip(&rt::slice(&v_text, &v_start, &V::None, &V::None)?)?], &[])?;
    }
    return Ok(V::list({ let mut l5: Vec<V> = Vec::new();
    for x6 in rt::iter(&v_out)? {
    let v_sentence = x6;
    if !rt::truthy(&v_sentence) { continue; }
    l5.push(v_sentence.clone());
    }
l5 }));
}
static SIG__sentences: rt::Sig = rt::Sig { name: "_sentences", params: &["reply"], positional: 1, vararg: false, kwarg: false };

pub fn _wants_the_method(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_want = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_want = rt::get(&v_understood, rt::k(K + 2 /* wants */))?;
    if rt::isa(&v_want, &[B::str]) {
        v_want = rt::lower(&rt::strip(&v_want)?)?;
    }
    return Ok(V::Bool(rt::contains(&rt::g(n::G__METHOD), &v_want)?));
}
static SIG__wants_the_method: rt::Sig = rt::Sig { name: "_wants_the_method", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The rate sentence leads when the line asked how often and the row puts it second.
///
/// A row holds one answer for every way its subject is asked about, and a row written for the job
/// answers the frequency later: "Cut them straight across rather than down the sides, leave a
/// millimetre or two of white ... Once a fortnight is plenty". Read out to someone who asked
/// "how often should i trim my toenails", that answers a different question for a sentence and
/// reaches the rate last.
///
/// Only a sentence that opens on the rate is moved - "Once a fortnight is plenty", "Every six
/// months", "Two or three times a week" - because a rate named inside a sentence about something
/// else ("most freezers need this once or twice a year") is that other sentence's fact, not the
/// rate on its own. Nothing is added, cut or reworded: the same sentence moves, and the sentence
/// it passes keeps its place behind it.
pub fn rate_first(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = a[2].clone();
    let mut v_parts = V::Undef;
    let mut v_at = V::Undef;
    let mut v_sentence = V::Undef;
    if (!rt::isa(&v_reply, &[B::str]) || !rt::truthy(&rt::strip(&v_reply)?)) {
        return Ok(v_reply.clone());
    }
    if (!rt::isa(&v_line, &[B::str]) || !rt::truthy(&rt::method(&rt::g(n::G__ASKS_HOW_OFTEN), "search", &[v_line.clone()], &[])?)) {
        return Ok(v_reply.clone());
    }
    v_parts = self::_sentences(&[v_reply.clone()])?;
    if rt::lt(&V::int(rt::len(&v_parts)?), &V::Int(2))? {
        return Ok(v_reply.clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_RATE), "search", &[rt::index(&v_parts, &V::Int(0))?], &[])?) {
        return Ok(v_reply.clone());
    }
    'l8: for x7 in rt::iter(&rt::b(B::enumerate, &[rt::slice(&v_parts, &V::Int(1), &V::None, &V::None)?, V::Int(1)], &[])?)? {
        let w9 = x7;
        let u9 = rt::unpack(&w9, 2)?;
        v_at = u9[0].clone();
        v_sentence = u9[1].clone();
        if (rt::truthy(&rt::method(&rt::g(n::G__A_RATE), "match", &[v_sentence.clone()], &[])?) && rt::le(&V::int(rt::len(&rt::split(&v_sentence)?)?), &V::Int(22))?) {
            return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[rt::add(&rt::add(&V::list(vec![v_sentence.clone()]), &rt::slice(&v_parts, &V::None, &v_at, &V::None)?)?, &rt::slice(&v_parts, &rt::add(&v_at, &V::Int(1))?, &V::None, &V::None)?)?], &[])?);
        }
    }
    return Ok(v_reply.clone());
}
static SIG_rate_first: rt::Sig = rt::Sig { name: "rate_first", params: &["reply", "understood", "line"], positional: 3, vararg: false, kwarg: false };

/// The answer leads: a sentence that only announces the answer is not the answer.
///
/// A row, a card or a composer line is often written to be read on a screen, where a signpost
/// helps: "Three tests, in this order.", "Two things to know.", "Here's the short version.",
/// "Good question.", "You asked how long rice takes." Read out as the first thing the person
/// gets, it answers nothing. STYLE.md puts the answer in the first sentence, so that sentence is
/// dropped and the sentence it was announcing leads.
///
/// The same reading is used for every shape of answer: a signpost is not a time, a figure, a
/// list, a comparison, a verdict or a method, so no table of labels is kept here. The sentence is
/// dropped only when there is another sentence to lead, and nothing else is reordered, added or
/// reworded. A count in a signpost ("three tests") is still carried by the tests that follow.
pub fn answer_first(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = a[2].clone();
    let mut v_parts = V::Undef;
    let mut v_first = V::Undef;
    if (!rt::isa(&v_reply, &[B::str]) || !rt::truthy(&rt::strip(&v_reply)?)) {
        return Ok(v_reply.clone());
    }
    v_reply = self::rate_first(&[v_reply.clone(), v_understood.clone(), v_line.clone()])?;
    v_parts = self::_sentences(&[v_reply.clone()])?;
    if rt::gt(&V::int(rt::len(&v_parts)?), &V::Int(1))? {
        v_first = rt::strip(&rt::method(&rt::index(&v_parts, &V::Int(0))?, "rstrip", &[rt::k(K + 3 /* .!?  */).clone()], &[])?)?;
        if (rt::truthy(&v_first) && rt::truthy(&rt::method(&rt::g(n::G__SIGNPOST), "match", &[v_first.clone()], &[])?)) {
            v_reply = rt::method(rt::k(K + 0 /*   */), "join", &[rt::slice(&v_parts, &V::Int(1), &V::None, &V::None)?], &[])?;
        }
    }
    v_reply = self::verdict_first(&[v_reply.clone(), v_understood.clone(), v_line.clone()])?;
    if rt::truthy(&self::_wants_the_method(&[v_understood.clone()])?) {
        return Ok(self::method_first(&[v_reply.clone(), v_understood.clone()])?);
    }
    return Ok(self::cause_first(&[v_reply.clone(), v_understood.clone()])?);
}
static SIG_answer_first: rt::Sig = rt::Sig { name: "answer_first", params: &["reply", "understood", "line"], positional: 3, vararg: false, kwarg: false };

/// The verdict leads when the line asked yes or no and the card gave it later.
///
/// A row holds one answer for every way its subject is asked about, and the worth-it cards are
/// written to be read whole: what the thing is, who it suits, what to pay. Asked "is it worth
/// it", the first thing the person gets is a description, and the sentence that answers them is
/// the second one. STYLE.md puts the answer in the first sentence, so the sentence that opens
/// with a verdict is moved to the front and the rest follows in the order it was written.
///
/// Nothing is added or reworded, and the move is only made when the shape check can see that the
/// opening sentence is *not* a yes or no: `fit.gives(opening, "yesno", line) is False`. So a card
/// that already answers first is left alone, a card whose opening the check cannot read is left
/// alone, and a line that did not ask yes or no never comes here.
pub fn verdict_first(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = a[2].clone();
    let mut v_parts = V::Undef;
    let mut v_bare_opening = V::Undef;
    let mut v_place = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_rest = V::Undef;
    if (!rt::isa(&v_reply, &[B::str]) || !rt::truthy(&rt::strip(&v_reply)?)) {
        return Ok(v_reply.clone());
    }
    if !rt::eq(&self::_the_want(&[v_understood.clone()])?, &rt::g(crate::compose::fit::n::G_YESNO)) {
        return Ok(v_reply.clone());
    }
    v_parts = self::_sentences(&[v_reply.clone()])?;
    if rt::lt(&V::int(rt::len(&v_parts)?), &V::Int(2))? {
        return Ok(v_reply.clone());
    }
    v_bare_opening = rt::strip(&rt::method(&rt::index(&v_parts, &V::Int(0))?, "rstrip", &[rt::k(K + 3 /* .!?  */).clone()], &[])?)?;
    if rt::truthy(&rt::method(&rt::g(n::G__VERDICT_OPENS), "match", &[v_bare_opening.clone()], &[])?) {
        return Ok(v_reply.clone());
    }
    'l11: for x10 in rt::iter(&rt::b(B::enumerate, &[rt::slice(&v_parts, &V::Int(1), &V::None, &V::None)?, V::Int(1)], &[])?)? {
        let w12 = x10;
        let u12 = rt::unpack(&w12, 2)?;
        v_place = u12[0].clone();
        v_sentence = u12[1].clone();
        v_bare = rt::strip(&rt::method(&v_sentence, "rstrip", &[rt::k(K + 3 /* .!?  */).clone()], &[])?)?;
        if (!rt::truthy(&v_bare) || !rt::truthy(&rt::method(&rt::g(n::G__VERDICT_OPENS), "match", &[v_bare.clone()], &[])?)) {
            continue 'l11;
        }
        if rt::truthy(&rt::method(&rt::g(n::G__THINKING_IT_OVER), "search", &[v_bare.clone()], &[])?) {
            continue 'l11;
        }
        let r13: Result<(), rt::Exc> = 't13: {
            if rt::is(&rt::tr!('t13, rt::call(&rt::g(crate::compose::fit::n::G_gives), &[v_bare.clone(), rt::g(crate::compose::fit::n::G_YESNO), v_line.clone()], &[])), &V::Bool(false)) {
                continue 'l11;
            }
            Ok(())
        };
        if let Err(e13) = r13 {
            {
                continue 'l11;
            }
        }
        v_rest = rt::method(rt::k(K + 0 /*   */), "join", &[rt::add(&rt::slice(&v_parts, &V::None, &v_place, &V::None)?, &rt::slice(&v_parts, &rt::add(&v_place, &V::Int(1))?, &V::None, &V::None)?)?], &[])?;
        return Ok(rt::rem(rt::k(K + 4 /* %s %s */), &V::tuple(vec![v_sentence.clone(), v_rest.clone()]))?);
    }
    return Ok(v_reply.clone());
}
static SIG_verdict_first: rt::Sig = rt::Sig { name: "verdict_first", params: &["reply", "understood", "line"], positional: 3, vararg: false, kwarg: false };

/// The reply with its total time moved to the end when the line asked for the method.
///
/// Returns the reply unchanged for every other line, for a reply that is one sentence (there is
/// nothing to lead with), and for a reply whose opening sentence is about more than its total
/// time.
pub fn method_first(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_found = V::Undef;
    let mut v_opening = V::Undef;
    let mut v_rest = V::Undef;
    if (!rt::isa(&v_reply, &[B::str]) || !rt::truthy(&rt::strip(&v_reply)?)) {
        return Ok(v_reply.clone());
    }
    if !rt::truthy(&self::_wants_the_method(&[v_understood.clone()])?) {
        return Ok(v_reply.clone());
    }
    v_found = rt::method(&rt::g(n::G__OPENING), "match", &[v_reply.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(v_reply.clone());
    }
    let p14_0 = rt::strip(&rt::method(&v_found, "group", &[V::Int(1)], &[])?)?;
    let p14_1 = rt::strip(&rt::method(&v_found, "group", &[V::Int(2)], &[])?)?;
    v_opening = p14_0;
    v_rest = p14_1;
    if !rt::truthy(&rt::method(&rt::g(n::G__TOTAL), "match", &[v_opening.clone()], &[])?) {
        return Ok(v_reply.clone());
    }
    if !rt::truthy(&v_rest) {
        return Ok(v_reply.clone());
    }
    return Ok(rt::rem(rt::k(K + 4 /* %s %s */), &V::tuple(vec![v_rest.clone(), v_opening.clone()]))?);
}
static SIG_method_first: rt::Sig = rt::Sig { name: "method_first", params: &["reply", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _wants_the_cause(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_want = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_want = rt::get(&v_understood, rt::k(K + 2 /* wants */))?;
    if rt::isa(&v_want, &[B::str]) {
        v_want = rt::lower(&rt::strip(&v_want)?)?;
    }
    return Ok(V::Bool(rt::eq(&v_want, &rt::g(crate::compose::fit::n::G_REASON))));
}
static SIG__wants_the_cause: rt::Sig = rt::Sig { name: "_wants_the_cause", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The cause sentence leads when the line asked why and the card puts it last.
///
/// A card is written for the screen and for every way its subject is asked about, so the fix
/// comes first and the cause closes the paragraph: "Pull the hair and soap out of the trap first
/// ... The reason is hair, soap and grease caught in the trap and the bend." Read out to someone
/// who asked "why is my drain slow", that answers a different question for two sentences and
/// reaches their answer last.
///
/// So when `memory["understood"]["wants"]` is `reason`, a sentence that names itself as the cause
/// is moved to the front. Nothing is added, cut or reworded - the same sentence moves - and a
/// reply whose first sentence is already a cause is left exactly as it is. Every other shape of
/// line is left alone: "how do i unblock my drain" wants the fix first whatever the card says
/// later, and `method_first` above owns the `steps` case.
pub fn cause_first(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_parts = V::Undef;
    let mut v_index = V::Undef;
    let mut v_moved = V::Undef;
    let mut v_rest = V::Undef;
    if (!rt::isa(&v_reply, &[B::str]) || !rt::truthy(&rt::strip(&v_reply)?)) {
        return Ok(v_reply.clone());
    }
    if !rt::truthy(&self::_wants_the_cause(&[v_understood.clone()])?) {
        return Ok(v_reply.clone());
    }
    v_parts = self::_sentences(&[v_reply.clone()])?;
    if rt::lt(&V::int(rt::len(&v_parts)?), &V::Int(2))? {
        return Ok(v_reply.clone());
    }
    'l16: for x15 in rt::iter(&rt::b(B::range, &[V::Int(1), V::int(rt::len(&v_parts)?)], &[])?)? {
        v_index = x15;
        if rt::truthy(&rt::method(&rt::g(n::G__CAUSE_SENTENCE), "match", &[rt::index(&v_parts, &v_index)?], &[])?) {
            v_moved = rt::index(&v_parts, &v_index)?;
            v_rest = rt::add(&rt::slice(&v_parts, &V::None, &v_index, &V::None)?, &rt::slice(&v_parts, &rt::add(&v_index, &V::Int(1))?, &V::None, &V::None)?)?;
            return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[rt::add(&V::list(vec![v_moved.clone()]), &v_rest)?], &[])?);
        }
    }
    return Ok(v_reply.clone());
}
static SIG_cause_first: rt::Sig = rt::Sig { name: "cause_first", params: &["reply", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _the_want(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_want = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_want = rt::get(&v_understood, rt::k(K + 2 /* wants */))?;
    if !rt::isa(&v_want, &[B::str]) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    return Ok(rt::lower(&rt::strip(&v_want)?)?);
}
static SIG__the_want: rt::Sig = rt::Sig { name: "_the_want", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _the_opening(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    return Ok(crate::compose::fit::first_sentence(&[v_reply.clone()])?);
}
static SIG__the_opening: rt::Sig = rt::Sig { name: "_the_opening", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// True when the opening sentence already says the declared one, in its own words.
pub fn _already_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_lead_said = a[0].clone();
    let mut v_opening = a[1].clone();
    let mut v_mine = V::Undef;
    let mut v_there = V::Undef;
    v_mine = V::list({ let mut l17: Vec<V> = Vec::new();
    for x18 in rt::iter(&rt::method(&rt::g(n::G__SAID_WORD), "findall", &[rt::lower(&v_lead_said)?], &[])?)? {
    let v_w = x18;
    if !rt::gt(&V::int(rt::len(&v_w)?), &V::Int(2))? { continue; }
    l17.push(v_w.clone());
    }
l17 });
    if !rt::truthy(&v_mine) {
        return Ok(V::Bool(rt::eq(&rt::method(&rt::lower(&v_lead_said)?, "strip", &[rt::k(K + 5 /*  .,!? */).clone()], &[])?, &rt::method(rt::k(K + 0 /*   */), "join", &[rt::method(&rt::g(n::G__SAID_WORD), "findall", &[rt::lower(&v_opening)?], &[])?], &[])?)));
    }
    v_there = rt::b(B::set, &[rt::method(&rt::g(n::G__SAID_WORD), "findall", &[rt::lower(&v_opening)?], &[])?], &[])?;
    return Ok(V::Bool({ let mut r19 = true;
    'g19: for x20 in rt::iter(&v_mine)? {
    let v_word = x20;
    if !rt::contains(&v_there, &v_word)? { r19 = false; break 'g19; }
    }
r19 }));
}
static SIG__already_said: rt::Sig = rt::Sig { name: "_already_said", params: &["lead_said", "opening"], positional: 2, vararg: false, kwarg: false };

/// The place of the reply's own sentence that says the declared words, or None.
///
/// A row written for the harder question puts the plain answer in its second or third sentence
/// ("... and it booms loudest when you accelerate. It is not an emergency, but fumes can get
/// into the cabin ..."). `bare` is usually the opening of that sentence rather than all of it,
/// so the test is whether every word they share is in it - the sentence's own trailing detail
/// ("but fumes can get into the cabin") is carried along with it.
pub fn _the_own_sentence_holding(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_parts = a[0].clone();
    let mut v_bare = a[1].clone();
    let mut v_mine = V::Undef;
    let mut v_at = V::Undef;
    let mut v_part = V::Undef;
    let mut v_there = V::Undef;
    v_mine = V::list({ let mut l21: Vec<V> = Vec::new();
    for x22 in rt::iter(&rt::method(&rt::g(n::G__SAID_WORD), "findall", &[rt::lower(&v_bare)?], &[])?)? {
    let v_w = x22;
    if !rt::gt(&V::int(rt::len(&v_w)?), &V::Int(2))? { continue; }
    l21.push(v_w.clone());
    }
l21 });
    if !rt::truthy(&v_mine) {
        return Ok(V::None);
    }
    'l24: for x23 in rt::iter(&rt::b(B::enumerate, &[v_parts.clone()], &[])?)? {
        let w25 = x23;
        let u25 = rt::unpack(&w25, 2)?;
        v_at = u25[0].clone();
        v_part = u25[1].clone();
        v_there = rt::b(B::set, &[rt::method(&rt::g(n::G__SAID_WORD), "findall", &[rt::lower(&v_part)?], &[])?], &[])?;
        if { let mut r26 = true;
        'g26: for x27 in rt::iter(&v_mine)? {
        let v_word = x27;
        if !rt::contains(&v_there, &v_word)? { r26 = false; break 'g26; }
        }
r26 } {
            return Ok(v_at.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_own_sentence_holding: rt::Sig = rt::Sig { name: "_the_own_sentence_holding", params: &["parts", "bare"], positional: 2, vararg: false, kwarg: false };

/// The sentence the line asked for, put in front, when the row declares one for its shape.
///
/// A row holds one answer for every way its subject is asked about, and it is written for the
/// harder question: the side-effects card was written for "my medication is making me feel odd"
/// and answers "are these side effects normal" with a paragraph about the leaflet that reaches
/// the verdict only in its third clause. STYLE.md asks for the answer in the first sentence, so
/// a row declares the sentence it owes and the shape of line it owes it to -
/// `entry(..., lead=("yesno", "Usually, yes"))`, or a callable in place of the sentence for a row
/// whose key is asked from both sides ("No" for "is a cold the same as the flu", "" for "can i
/// get flu twice") - and this puts it in front.
///
/// What decides is the line, not a reading of the card: the line's `wants` has to be the shape
/// the row declared, and only then does the sentence go in front. So a line that wants a time is
/// left alone by a row whose sentence is a verdict, a card that already opens on the same words
/// is left exactly as it was, and a sentence the shape check can read as another shape is never
/// used. Nothing is reworded: the sentence is the row's own words.
pub fn the_sentence_owed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_declared = a[2].clone();
    let mut v_shape = V::Undef;
    let mut v_said = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_opening = V::Undef;
    let mut v_line = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_at = V::Undef;
    if (!rt::isa(&v_reply, &[B::str]) || !rt::truthy(&rt::strip(&v_reply)?)) {
        return Ok(v_reply.clone());
    }
    if (!rt::isa(&v_declared, &[B::tuple, B::list]) || !rt::eq(&V::int(rt::len(&v_declared)?), &V::Int(2))) {
        return Ok(v_reply.clone());
    }
    let w28 = v_declared.clone();
    let u28 = rt::unpack(&w28, 2)?;
    v_shape = u28[0].clone();
    v_said = u28[1].clone();
    v_shape = if rt::isa(&v_shape, &[B::str]) { rt::lower(&rt::strip(&v_shape)?)? } else { rt::k(K + 1 /*  */).clone() };
    if (!rt::contains(&rt::g(n::G__HARD), &v_shape)? || !rt::eq(&self::_the_want(&[v_understood.clone()])?, &v_shape)) {
        return Ok(v_reply.clone());
    }
    if rt::truthy(&rt::b(B::callable, &[v_said.clone()], &[])?) {
        let r29: Result<(), rt::Exc> = 't29: {
            v_said = rt::tr!('t29, rt::call(&v_said.clone(), &[v_understood.clone()], &[]));
            Ok(())
        };
        if let Err(e29) = r29 {
            {
                return Ok(v_reply.clone());
            }
        }
    }
    if (!rt::isa(&v_said, &[B::str]) || !rt::truthy(&rt::strip(&v_said)?)) {
        return Ok(v_reply.clone());
    }
    v_bare = rt::method(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&v_said)?], &[])?, "rstrip", &[rt::k(K + 6 /*  .!? */).clone()], &[])?;
    if !rt::truthy(&v_bare) {
        return Ok(v_reply.clone());
    }
    v_opening = self::_the_opening(&[v_reply.clone()])?;
    if rt::truthy(&rt::method(&rt::lower(&rt::method(&v_reply, "lstrip", &[], &[])?)?, "startswith", &[rt::lower(&v_bare)?], &[])?) {
        return Ok(v_reply.clone());
    }
    if rt::truthy(&self::_already_said(&[v_bare.clone(), v_opening.clone()])?) {
        return Ok(v_reply.clone());
    }
    v_line = if rt::isa(&v_understood, &[B::dict]) { rt::get(&v_understood, rt::k(K + 7 /* text */))? } else { V::None };
    if !rt::isa(&v_line, &[B::str]) {
        v_line = { let o30 = if rt::isa(&v_understood, &[B::dict]) { rt::get(&v_understood, rt::k(K + 8 /* clean */))? } else { rt::k(K + 1 /*  */).clone() }; if rt::truthy(&o30) { o30 } else { rt::k(K + 1 /*  */).clone() } };
    }
    let r31: Result<(), rt::Exc> = 't31: {
        if rt::is(&rt::tr!('t31, rt::call(&rt::g(crate::compose::fit::n::G_gives), &[v_bare.clone(), v_shape.clone(), v_line.clone()], &[])), &V::Bool(false)) {
            return Ok(v_reply.clone());
        }
        Ok(())
    };
    if let Err(e31) = r31 {
        {
            return Ok(v_reply.clone());
        }
    }
    v_parts = self::_sentences(&[v_reply.clone()])?;
    v_at = self::_the_own_sentence_holding(&[v_parts.clone(), v_bare.clone()])?;
    if (!rt::is_none(&v_at) && rt::gt(&v_at, &V::Int(0))?) {
        return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[rt::add(&rt::slice(&v_parts, &v_at, &V::None, &V::None)?, &rt::slice(&v_parts, &V::None, &v_at, &V::None)?)?], &[])?);
    }
    return Ok(rt::rem(rt::k(K + 9 /* %s. %s */), &V::tuple(vec![v_bare.clone(), rt::method(&v_reply, "lstrip", &[], &[])?]))?);
}
static SIG_the_sentence_owed: rt::Sig = rt::Sig { name: "the_sentence_owed", params: &["reply", "understood", "declared"], positional: 3, vararg: false, kwarg: false };

pub fn _words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::set({ let mut t32 = rt::Set::default();
    for x33 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 10 /* [a-z]{4,} */).clone(), rt::lower(&rt::str(&{ let o34 = v_text.clone(); if rt::truthy(&o34) { o34 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)? {
    let v_word = x33;
    if !!rt::contains(&rt::g(n::G__SHARED_WORDS), &v_word)? { continue; }
    let y32 = v_word.clone();
    rt::set_put(&mut t32, y32)?;
    }
t32 }));
}
static SIG__words: rt::Sig = rt::Sig { name: "_words", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the sentence shares a word with the line that asked.
pub fn _names_the_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_asked = V::Undef;
    if !rt::truthy(&v_line) {
        return Ok(V::Bool(true));
    }
    v_asked = self::_words(&[v_line.clone()])?;
    return Ok(V::Bool(rt::meets(&v_asked, &self::_words(&[v_sentence.clone()])?)?));
}
static SIG__names_the_line: rt::Sig = rt::Sig { name: "_names_the_line", params: &["sentence", "line"], positional: 2, vararg: false, kwarg: false };

/// True when a sentence reads as an answer with nothing before it.
pub fn _sentence_stands_alone(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o35 = v_sentence.clone(); if rt::truthy(&o35) { o35 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    if rt::lt(&V::int(rt::len(&rt::split(&v_text)?)?), &V::Int(4))? {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__POINTS_BACKWARDS), "match", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&v_text, "endswith", &[rt::k(K + 11 /* ? */).clone()], &[])?)));
}
static SIG__sentence_stands_alone: rt::Sig = rt::Sig { name: "_sentence_stands_alone", params: &["sentence"], positional: 1, vararg: false, kwarg: false };

/// The reply with the sentence that answers the wanted kind of question moved to the front.
///
/// `understood` is the turn's reading, whose `wants` names the kind of answer the line asked for
/// (`bot/compose/fit.py`). A method asks for its own move (`method_first`); a time, an amount or a
/// place lifts the first sentence that gives that kind of answer, and only when the reply's
/// opening does not already give it. A yes or no and a pick are left alone: their checks cannot
/// be sure enough that a sentence is the answer rather than a remark that mentions one.
/// Everything else is returned unchanged, and a sentence is never reworded, only moved.
pub fn shape(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = a[2].clone();
    let mut v_want = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_when_asked = V::Undef;
    let mut v_index = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_moved = V::Undef;
    if (!rt::isa(&v_reply, &[B::str]) || !rt::truthy(&rt::strip(&v_reply)?)) {
        return Ok(v_reply.clone());
    }
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(v_reply.clone());
    }
    v_want = rt::get(&v_understood, rt::k(K + 2 /* wants */))?;
    if !rt::isa(&v_want, &[B::str]) {
        return Ok(v_reply.clone());
    }
    v_want = rt::lower(&rt::strip(&v_want)?)?;
    if rt::contains(&rt::g(n::G__METHOD), &v_want)? {
        return Ok(self::method_first(&[v_reply.clone(), v_understood.clone()])?);
    }
    if !rt::contains(&rt::g(n::G__LIFTABLE), &v_want)? {
        return Ok(v_reply.clone());
    }
    v_parts = self::_sentences(&[v_reply.clone()])?;
    if rt::lt(&V::int(rt::len(&v_parts)?), &V::Int(2))? {
        return Ok(v_reply.clone());
    }
    if (rt::is(&rt::call(&rt::g(crate::compose::fit::n::G_gives), &[rt::index(&v_parts, &V::Int(0))?, v_want.clone(), v_line.clone()], &[])?, &V::Bool(true)) || rt::truthy(&crate::compose::fit::is_a_punt(&[rt::index(&v_parts, &V::Int(0))?])?)) {
        return Ok(v_reply.clone());
    }
    if (rt::truthy(&rt::b(B::re_search, &[rt::k(K + 12 /* \\d */).clone(), rt::index(&v_parts, &V::Int(0))?], &[])?) && rt::truthy(&self::_names_the_line(&[rt::index(&v_parts, &V::Int(0))?, v_line.clone()])?)) {
        return Ok(v_reply.clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__OPENS_WITH_SYMPATHY), "search", &[rt::index(&v_parts, &V::Int(0))?], &[])?) {
        return Ok(v_reply.clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__OPENS_WITH_A_WARNING), "search", &[rt::index(&v_parts, &V::Int(0))?], &[])?) {
        return Ok(v_reply.clone());
    }
    v_when_asked = V::Bool((rt::truthy(&v_line) && !rt::is_none(&rt::b(B::re_search, &[rt::k(K + 13 /* \\bwhen\\b */).clone(), v_line.clone(), V::Int(2)], &[])?)));
    'l37: for x36 in rt::iter(&rt::b(B::range, &[V::Int(1), V::int(rt::len(&v_parts)?)], &[])?)? {
        v_index = x36;
        v_sentence = rt::index(&v_parts, &v_index)?;
        if (rt::truthy(&v_when_asked) && !rt::truthy(&rt::method(&rt::g(crate::compose::fit::n::G_CLOCK), "search", &[v_sentence.clone()], &[])?)) {
            continue 'l37;
        }
        if rt::truthy(&rt::method(&rt::g(n::G__OPENS_WITH_A_WARNING), "search", &[v_sentence.clone()], &[])?) {
            continue 'l37;
        }
        if !rt::truthy(&self::_sentence_stands_alone(&[v_sentence.clone()])?) {
            continue 'l37;
        }
        if (!rt::contains(&V::tuple(vec![rt::g(crate::compose::fit::n::G_TIME), rt::g(crate::compose::fit::n::G_AMOUNT)]), &v_want)? && (rt::truthy(&crate::compose::fit::_a_time(&[v_sentence.clone()])?) || rt::truthy(&crate::compose::fit::_an_amount(&[v_sentence.clone()])?))) {
            continue 'l37;
        }
        if !rt::is(&rt::call(&rt::g(crate::compose::fit::n::G_gives), &[v_sentence.clone(), v_want.clone(), v_line.clone()], &[])?, &V::Bool(true)) {
            continue 'l37;
        }
        if !rt::truthy(&self::_names_the_line(&[v_sentence.clone(), v_line.clone()])?) {
            continue 'l37;
        }
        v_moved = rt::add(&rt::add(&V::list(vec![v_sentence.clone()]), &rt::slice(&v_parts, &V::None, &v_index, &V::None)?)?, &rt::slice(&v_parts, &rt::add(&v_index, &V::Int(1))?, &V::None, &V::None)?)?;
        return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[v_moved.clone()], &[])?);
    }
    return Ok(v_reply.clone());
}
static SIG_shape: rt::Sig = rt::Sig { name: "shape", params: &["reply", "understood", "line"], positional: 3, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_fit, rt::import_from(crate::compose::ID, "fit")?);
    rt::gset(n::G__TOTAL, rt::pattern(rt::k(K + 14), &V::Int(2))?);
    rt::gset(n::G__OPENING, rt::pattern(rt::k(K + 15 /* ^\\s*(\\S.*?[.!?])\\s+(\\S.*)$ */), &V::Int(16))?);
    rt::gset(n::G__METHOD, rt::b(B::frozenset, &[rt::k(K + 16).clone()], &[])?);
    rt::gset(n::G__SIGNPOST, rt::pattern(rt::k(K + 17), &V::Int(2))?);
    rt::gset(n::G__sentences, rt::def(&SIG__sentences, vec![], self::_sentences));
    rt::gset(n::G__SENTENCE_END, rt::pattern(rt::k(K + 18 /* (?<=[.!?])\\s+ */), &V::Int(0))?);
    rt::gset(n::G__ABBREVIATION_END, rt::pattern(rt::k(K + 19), &V::Int(2))?);
    rt::gset(n::G__wants_the_method, rt::def(&SIG__wants_the_method, vec![], self::_wants_the_method));
    rt::gset(n::G__ASKS_HOW_OFTEN, rt::pattern(rt::k(K + 20), &V::Int(2))?);
    rt::gset(n::G__A_RATE, rt::pattern(rt::k(K + 21), &V::Int(2))?);
    rt::gset(n::G_rate_first, rt::def(&SIG_rate_first, vec![V::Undef, V::Undef, V::None], self::rate_first));
    rt::gset(n::G_answer_first, rt::def(&SIG_answer_first, vec![V::Undef, V::Undef, V::None], self::answer_first));
    rt::gset(n::G__VERDICT_OPENS, rt::pattern(rt::k(K + 22), &V::Int(2))?);
    rt::gset(n::G__THINKING_IT_OVER, rt::pattern(rt::k(K + 23), &V::Int(2))?);
    rt::gset(n::G_verdict_first, rt::def(&SIG_verdict_first, vec![V::Undef, V::Undef, V::None], self::verdict_first));
    rt::gset(n::G_method_first, rt::def(&SIG_method_first, vec![], self::method_first));
    rt::gset(n::G__CAUSE_SENTENCE, rt::pattern(rt::k(K + 24), &V::Int(2))?);
    rt::gset(n::G__wants_the_cause, rt::def(&SIG__wants_the_cause, vec![], self::_wants_the_cause));
    rt::gset(n::G_cause_first, rt::def(&SIG_cause_first, vec![], self::cause_first));
    rt::gset(n::G__HARD, rt::b(B::frozenset, &[V::tuple(vec![rt::g_checked(crate::compose::fit::n::G_TIME, "TIME")?, rt::g_checked(crate::compose::fit::n::G_AMOUNT, "AMOUNT")?, rt::g_checked(crate::compose::fit::n::G_PLACE, "PLACE")?, rt::g_checked(crate::compose::fit::n::G_PERSON, "PERSON")?, rt::g_checked(crate::compose::fit::n::G_MEANING, "MEANING")?, rt::g_checked(crate::compose::fit::n::G_YESNO, "YESNO")?, rt::g_checked(crate::compose::fit::n::G_PICK, "PICK")?, rt::g_checked(crate::compose::fit::n::G_STEPS, "STEPS")?, rt::g_checked(crate::compose::fit::n::G_OPTIONS, "OPTIONS")?, rt::g_checked(crate::compose::fit::n::G_REASON, "REASON")?])], &[])?);
    rt::gset(n::G__SAID_WORD, rt::pattern(rt::k(K + 25 /* [a-z0-9]+ */), &V::Int(0))?);
    rt::gset(n::G__the_want, rt::def(&SIG__the_want, vec![], self::_the_want));
    rt::gset(n::G__the_opening, rt::def(&SIG__the_opening, vec![], self::_the_opening));
    rt::gset(n::G__already_said, rt::def(&SIG__already_said, vec![], self::_already_said));
    rt::gset(n::G__the_own_sentence_holding, rt::def(&SIG__the_own_sentence_holding, vec![], self::_the_own_sentence_holding));
    rt::gset(n::G_the_sentence_owed, rt::def(&SIG_the_sentence_owed, vec![V::Undef, V::Undef, V::None], self::the_sentence_owed));
    rt::gset(n::G__LIFTABLE, rt::b(B::frozenset, &[V::tuple(vec![rt::g_checked(crate::compose::fit::n::G_TIME, "TIME")?, rt::g_checked(crate::compose::fit::n::G_AMOUNT, "AMOUNT")?, rt::g_checked(crate::compose::fit::n::G_PLACE, "PLACE")?])], &[])?);
    rt::gset(n::G__POINTS_BACKWARDS, rt::pattern(rt::k(K + 26), &V::Int(2))?);
    rt::gset(n::G__OPENS_WITH_SYMPATHY, rt::pattern(rt::k(K + 27), &V::Int(2))?);
    rt::gset(n::G__OPENS_WITH_A_WARNING, rt::pattern(rt::k(K + 28), &V::Int(2))?);
    rt::gset(n::G__SHARED_WORDS, rt::b(B::frozenset, &[rt::k(K + 29).clone()], &[])?);
    rt::gset(n::G__words, rt::def(&SIG__words, vec![], self::_words));
    rt::gset(n::G__names_the_line, rt::def(&SIG__names_the_line, vec![], self::_names_the_line));
    rt::gset(n::G__sentence_stands_alone, rt::def(&SIG__sentence_stands_alone, vec![], self::_sentence_stands_alone));
    rt::gset(n::G_shape, rt::def(&SIG_shape, vec![V::Undef, V::Undef, V::None], self::shape));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
