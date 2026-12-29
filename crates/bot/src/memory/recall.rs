//! Generated from `bot/memory/recall.py` by tools/py2rs.py.
//!
//! Reading the ask in a question about what the user told you.
//!
//! The memory store answered a fixed list of phrasings ("what's my name", "what did I say my
//! budget was"), so the same ask in other words fell through to the composer's "I don't know":
//! "what was my name", "do you remember my budget?", "where do I live", "you know my name?".
//!
//! A recall question has one shape whatever its words: it asks about something of the user's and
//! names nothing else. So ask() strips the asking frame - the question word, the verb of saying or
//! knowing, the politeness and the lead-in - and then reads what is left:
//!
//! * what remains is the user themselves ("my", "I") and one thing they told you ("name", "budget",
//!   "live") -> that is the ask, and the store answers it.
//! * anything else is left over ("what should I cook with my dog?") -> the line is a real request
//!   and this passes.
//!
//! It only reads; the store owns the answers (bot/modules/memory_store.py) and the facts
//! (bot/memory/facts.py). Keys are the store's own fact keys.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 361;
const K: u32 = 60519;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 27751;
    pub const G_breed_words: u32 = 27752;
    pub const G_words: u32 = 27753;
    pub const G_SCAFFOLD: u32 = 27754;
    pub const G_REMEMBERING: u32 = 27755;
    pub const G_KNOWING: u32 = 27756;
    pub const G_LEAD: u32 = 27757;
    pub const G_RETURNING: u32 = 27758;
    pub const G_SUBJECTS: u32 = 27759;
    pub const G_LIMIT_WORDS: u32 = 27760;
    pub const G_LIMIT: u32 = 27761;
    pub const G_PEOPLE: u32 = 27762;
    pub const G_RECALL_MODIFIERS: u32 = 27763;
    pub const G_HOW_OLD: u32 = 27764;
    pub const G_ME: u32 = 27765;
    pub const G_HOW_KNOW: u32 = 27766;
    pub const G_WHY: u32 = 27767;
    pub const G_ADVICE: u32 = 27768;
    pub const G_KEEPING_TRACK: u32 = 27769;
    pub const G_SAY_NOW: u32 = 27770;
    pub const G__ACTION: u32 = 27771;
    pub const G_ACTION_ASK: u32 = 27772;
    pub const G_RECALLING: u32 = 27773;
    pub const G_WORLD_SUBJECT: u32 = 27774;
    pub const G_DECIDING: u32 = 27775;
    pub const G_DECIDED_ABOUT: u32 = 27776;
    pub const G_PERSONAL: u32 = 27777;
    pub const G_USER: u32 = 27778;
    pub const G_KNOWN_OBJECT: u32 = 27779;
    pub const G_CALL_NAME: u32 = 27780;
    pub const G_CALL_A_THING: u32 = 27781;
    pub const G_A_PERSON_BY_WHAT_THEY_DO: u32 = 27782;
    pub const G_A_PERSON: u32 = 27783;
    pub const G_asks_for_a_word: u32 = 27784;
    pub const G_DRIVE_ASK: u32 = 27785;
    pub const G_AVOID: u32 = 27786;
    pub const G_HOW_TO_TELL: u32 = 27787;
    pub const G_TELLS_APART: u32 = 27788;
    pub const G_SPENT_ON_A_THING: u32 = 27789;
    pub const G_SPENDING: u32 = 27790;
    pub const G_LIVING: u32 = 27791;
    pub const G_EMPLOYER_WORDS: u32 = 27792;
    pub const G_WANTS_THE_FACT: u32 = 27793;
    pub const G_TIME_WORDS: u32 = 27794;
    pub const G_QUESTION_START: u32 = 27795;
    pub const G__key: u32 = 27796;
    pub const G_OPENS_WITH: u32 = 27797;
    pub const G_SUBJECT_CONTRACTION: u32 = 27798;
    pub const G__a_contraction_opens: u32 = 27799;
    pub const G__asked: u32 = 27800;
    pub const G__asked_them: u32 = 27801;
    pub const G__the_slot: u32 = 27802;
    pub const G__without_the_lead: u32 = 27803;
    pub const G_ask: u32 = 27804;
    pub const G___all__: u32 = 27805;
    pub const G_LOOKS_BACK: u32 = 27806;
    pub const G__ASKING_FRAME: u32 = 27807;
    pub const G_looks_back: u32 = 27808;
    pub const G__stems: u32 = 27809;
    pub const G_the_earlier_turn: u32 = 27810;
}


/// Whether this is the word for a thing rather than a name the chat was given.
///
/// The article is what tells the two apart: a recall points at what was said ("call it", "call
/// him", "what am i called", "what did i call my cats"), and a thing is named with "a" or "an".
/// A word for a person is not a fact the store or the entries hold, so it is neither.
pub fn asks_for_a_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    v_line = { let o1 = v_line.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } };
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_CALL_A_THING), "search", &[v_line.clone()], &[])?) && !(rt::truthy(&rt::method(&rt::g(n::G_A_PERSON), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_PERSON_BY_WHAT_THEY_DO), "search", &[v_line.clone()], &[])?)))));
}
static SIG_asks_for_a_word: rt::Sig = rt::Sig { name: "asks_for_a_word", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The fact key a content word asks about, or None.
pub fn _key(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_key = V::Undef;
    let mut v_names = V::Undef;
    if rt::truthy(&crate::understanding::breeds::the_kind_of(&[v_word.clone()])?) {
        return Ok(rt::k(K + 1 /* pet */).clone());
    }
    'l3: for x2 in rt::iter(&rt::g(n::G_SUBJECTS))? {
        let w4 = x2;
        let u4 = rt::unpack(&w4, 2)?;
        v_key = u4[0].clone();
        v_names = u4[1].clone();
        if rt::contains(&v_names, &v_word)? {
            return Ok(v_key.clone());
        }
        if (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(4))? && { let mut r5 = false;
        'g5: for x6 in rt::iter(&v_names)? {
        let v_name = x6;
        if (rt::truthy(&rt::method(&v_word, "startswith", &[rt::slice(&v_name, &V::None, &V::Int(4), &V::None)?], &[])?) && rt::contains(rt::k(K + 2), &rt::slice(&v_name, &V::None, &V::Int(4), &V::None)?)?) { r5 = true; break 'g5; }
        }
r5 }) {
            return Ok(v_key.clone());
        }
    }
    return Ok(V::None);
}
static SIG__key: rt::Sig = rt::Sig { name: "_key", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// Whether the line opens with a subject folded into a verb: "we're", "i've", "that's".
pub fn _a_contraction_opens(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    v_found = rt::method(&rt::g(n::G_OPENS_WITH), "match", &[{ let o7 = v_text.clone(); if rt::truthy(&o7) { o7 } else { rt::k(K + 0 /*  */).clone() } }], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::contains(&rt::g(n::G_SUBJECT_CONTRACTION), &rt::index(&rt::method(&rt::method(&rt::lower(&rt::method(&v_found, "group", &[V::Int(1)], &[])?)?, "replace", &[rt::k(K + 3 /* ’ */).clone(), rt::k(K + 4 /* ' */).clone()], &[])?, "split", &[rt::k(K + 4 /* ' */).clone()], &[])?, &V::Int(0))?)?));
}
static SIG__a_contraction_opens: rt::Sig = rt::Sig { name: "_a_contraction_opens", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether the line asks something at all: a statement never is a recall question.
pub fn _asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_low = a[1].clone();
    if rt::contains(&v_text, rt::k(K + 5 /* ? */))? {
        return Ok(V::Bool(true));
    }
    if !rt::truthy(&v_low) {
        return Ok(V::Bool(false));
    }
    if (rt::contains(&rt::g(n::G_QUESTION_START), &rt::index(&v_low, &V::Int(0))?)? && rt::truthy(&self::_a_contraction_opens(&[v_text.clone()])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_REMEMBERING), "match", &[rt::index(&v_low, &V::Int(0))?], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::contains(rt::k(K + 6), &rt::method(rt::k(K + 7 /*   */), "join", &[rt::slice(&v_low, &V::None, &V::Int(2), &V::None)?], &[])?)? {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::contains(&rt::g(n::G_QUESTION_START), &rt::index(&v_low, &V::Int(0))?)?));
}
static SIG__asked: rt::Sig = rt::Sig { name: "_asked", params: &["text", "low"], positional: 2, vararg: false, kwarg: false };

/// Whether the line asks the user a question about themselves, rather than about the bot.
///
/// "what else have i said" is the person; "do you remember me" is about the bot's memory of
/// them, and the store has a warmer answer for it than a list of facts.
pub fn _asked_them(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_low = V::Undef;
    v_low = crate::memory::topics::words(&[v_line.clone()])?;
    if !rt::truthy(&v_low) {
        return Ok(V::Bool(false));
    }
    if (rt::contains(rt::k(K + 8), &rt::index(&v_low, &V::Int(0))?)? && rt::contains(&rt::slice(&v_low, &V::None, &V::Int(2), &V::None)?, rt::k(K + 9 /* you */))?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__asked_them: rt::Sig = rt::Sig { name: "_asked_them", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// Whether the line names one of the store's own slots behind "the" rather than "my".
///
/// People say the thing back to the bot the way they would to someone who was listening: "what
/// was the budget", "what was the name", "and the dog, whats he called". The rule above wants
/// "my" or "i" in the line, so all of those were refused as questions about the world and the
/// answer was a hedge or a card about budgeting. Only the definite article in front of a slot
/// counts, so "what is the budget for a wedding" names a budget of nobody's and is still left
/// alone by the frame it is asked in (`ask` reads "the" only with a recalling word).
pub fn _the_slot(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_i = V::Undef;
    let mut v_word = V::Undef;
    v_low = crate::memory::topics::words(&[v_line.clone()])?;
    'l9: for x8 in rt::iter(&rt::b(B::enumerate, &[v_low.clone()], &[])?)? {
        let w10 = x8;
        let u10 = rt::unpack(&w10, 2)?;
        v_i = u10[0].clone();
        v_word = u10[1].clone();
        if (rt::eq_str(&v_word, "the") && rt::lt(&rt::add(&v_i, &V::Int(1))?, &V::int(rt::len(&v_low)?))? && rt::truthy(&self::_key(&[rt::index(&v_low, &rt::add(&v_i, &V::Int(1))?)?])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__the_slot: rt::Sig = rt::Sig { name: "_the_slot", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The line with its pleasantries and its return-to-topic clause taken off the front, and
/// the slot that clause named, if it named one.
///
/// Both are in front of the question rather than part of it: "thanks! what was my name" and
/// "back to the job, what was my job again" ask the same thing, and reading the lead-in as if
/// it were the question made the second one ask nothing at all. The clause often names the
/// thing and then the question calls it "it" ("about the budget, what was it again"), so the
/// slot it named is handed back to be the answer when the question itself names none.
pub fn _without_the_lead(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_named = V::Undef;
    let mut v__ = V::Undef;
    let mut v_cut = V::Undef;
    let mut v_said = V::Undef;
    v_line = rt::method(&rt::method(&rt::g(n::G_LEAD), "sub", &[rt::k(K + 0 /*  */).clone(), v_text.clone()], &[])?, "strip", &[rt::k(K + 11 /*  ,.!?;:- */).clone()], &[])?;
    v_named = V::None;
    'l12: for x11 in rt::iter(&rt::b(B::range, &[V::Int(3)], &[])?)? {
        v__ = x11;
        v_cut = rt::method(&rt::g(n::G_RETURNING), "match", &[v_line.clone()], &[])?;
        if !rt::truthy(&v_cut) {
            break 'l12;
        }
        v_said = crate::memory::topics::words(&[rt::method(&v_cut, "group", &[V::Int(0)], &[])?])?;
        if rt::truthy(&v_said) {
            v_named = { let o13 = self::_key(&[rt::index(&v_said, &V::Int(-1))?])?; if rt::truthy(&o13) { o13 } else { v_named.clone() } };
        }
        v_line = rt::method(&rt::slice(&v_line, &rt::method(&v_cut, "end", &[], &[])?, &V::None, &V::None)?, "strip", &[rt::k(K + 11 /*  ,.!?;:- */).clone()], &[])?;
    }
    return Ok(V::tuple(vec![v_line.clone(), v_named.clone()]));
}
static SIG__without_the_lead: rt::Sig = rt::Sig { name: "_without_the_lead", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// What the user wants to be reminded of: a fact key ("name", "job", "city", "pet",
/// "allergy", "budget"), or None when the line is not a question about their own facts.
///
/// A why-line is not one of those questions: the cause it wants is in the world, and the store
/// only keeps what they said. `why=True` is for the caller that has their facts in hand and
/// only wants the subject named ("why do we have pets" after "my dog is called rex"), which is
/// where the store does have something to say.
pub fn ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_why = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_returning = V::Undef;
    let mut v_limit = V::Undef;
    let mut v_how_to = V::Undef;
    let mut v_spend_tail = V::Undef;
    let mut v_low = V::Undef;
    let mut v_content = V::Undef;
    let mut v_modifierless = V::Undef;
    let mut v_at = V::Undef;
    let mut v_word = V::Undef;
    let mut v_after = V::Undef;
    let mut v_keys = V::Undef;
    let mut v_key = V::Undef;
    let mut v__ = V::Undef;
    if !rt::isa(&v_text, &[B::str]) {
        return Ok(V::None);
    }
    let w14 = self::_without_the_lead(&[rt::method(rt::k(K + 7 /*   */), "join", &[rt::split(&v_text)?], &[])?])?;
    let u14 = rt::unpack(&w14, 2)?;
    v_line = u14[0].clone();
    v_returning = u14[1].clone();
    if (!rt::truthy(&v_line) || rt::gt(&V::int(rt::len(&rt::split(&v_line)?)?), &V::Int(12))?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_WHY), "search", &[v_line.clone()], &[])?) && !rt::truthy(&v_why)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_KEEPING_TRACK), "search", &[v_line.clone()], &[])?) {
        return Ok(V::None);
    }
    v_limit = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_LIMIT), "search", &[v_line.clone()], &[])?));
    if ((rt::truthy(&rt::method(&rt::g(n::G_ADVICE), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_SAY_NOW), "search", &[v_line.clone()], &[])?)) && !rt::truthy(&rt::method(&rt::g(n::G_RECALLING), "search", &[v_line.clone()], &[])?) && !rt::truthy(&v_limit)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_ACTION_ASK), "search", &[v_line.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_RECALLING), "search", &[v_line.clone()], &[])?) && !rt::truthy(&v_limit) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 12 /* \\bhow (?:much|many)\\b|\\bfor a living\\b */).clone(), v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_how_to = rt::method(&rt::g(n::G_HOW_TO_TELL), "search", &[v_line.clone()], &[])?;
    if (rt::truthy(&v_how_to) && rt::truthy(&rt::method(&rt::g(n::G_TELLS_APART), "search", &[rt::slice(&v_line, &rt::method(&v_how_to, "end", &[], &[])?, &V::None, &V::None)?], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_DRIVE_ASK), "search", &[v_line.clone()], &[])?) {
        return Ok(rt::k(K + 13 /* car */).clone());
    }
    v_spend_tail = if rt::truthy(&rt::method(&rt::g(n::G_SPENDING), "search", &[v_line.clone()], &[])?) { rt::method(&rt::g(n::G_SPENT_ON_A_THING), "search", &[v_line.clone()], &[])? } else { V::None };
    if (rt::truthy(&v_spend_tail) && rt::truthy(&rt::method(&rt::slice(&v_line, &V::None, &rt::method(&v_spend_tail, "start", &[], &[])?, &V::None)?, "strip", &[rt::k(K + 14 /*  ,. */).clone()], &[])?)) {
        v_line = rt::method(&rt::slice(&v_line, &V::None, &rt::method(&v_spend_tail, "start", &[], &[])?, &V::None)?, "strip", &[rt::k(K + 14 /*  ,. */).clone()], &[])?;
    }
    v_low = crate::memory::topics::words(&[v_line.clone()])?;
    if (!rt::truthy(&v_low) || !rt::truthy(&self::_asked(&[v_line.clone(), v_low.clone()])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_CALL_NAME), "search", &[v_line.clone()], &[])?) && !rt::truthy(&self::asks_for_a_word(&[v_line.clone()])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_PERSON_BY_WHAT_THEY_DO), "search", &[v_line.clone()], &[])?)) {
        return Ok(rt::k(K + 15 /* name */).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_AVOID), "search", &[v_line.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_USER), "search", &[v_line.clone()], &[])?)) {
        return Ok(rt::k(K + 16 /* allergy */).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 17 /* \\bdate of birth\\b|\\bbirth date\\b */).clone(), v_line.clone(), V::Int(2)], &[])?) {
        return Ok(rt::k(K + 18 /* birthday */).clone());
    }
    v_content = V::list({ let mut l15: Vec<V> = Vec::new();
    for x16 in rt::iter(&v_low)? {
    let v_word = x16;
    if !(!rt::contains(&rt::g(n::G_SCAFFOLD), &v_word)? && !rt::contains(&rt::g(n::G_TIME_WORDS), &v_word)? && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(1))? && !rt::truthy(&rt::method(&rt::g(n::G_REMEMBERING), "match", &[v_word.clone()], &[])?)) { continue; }
    l15.push(v_word.clone());
    }
l15 });
    if (rt::truthy(&v_content) && !rt::truthy(&rt::method(&rt::g(n::G_WANTS_THE_FACT), "search", &[v_line.clone()], &[])?) && { let mut r17 = true;
    'g17: for x18 in rt::iter(&v_content)? {
    let v_word = x18;
    if !rt::contains(&rt::g(n::G_EMPLOYER_WORDS), &v_word)? { r17 = false; break 'g17; }
    }
r17 }) {
        return Ok(V::None);
    }
    if !rt::truthy(&v_content) {
        if rt::truthy(&v_returning) {
            return Ok(v_returning.clone());
        }
        if rt::truthy(&v_limit) {
            return Ok(rt::k(K + 19 /* limit */).clone());
        }
        if rt::truthy(&rt::method(&rt::g(n::G_HOW_KNOW), "search", &[v_line.clone()], &[])?) {
            return Ok(V::None);
        }
        if rt::truthy(&rt::method(&rt::g(n::G_ME), "search", &[v_line.clone()], &[])?) {
            return Ok(rt::k(K + 20 /* me */).clone());
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_USER), "search", &[v_line.clone()], &[])?) && rt::truthy(&self::_asked_them(&[v_line.clone()])?) && rt::truthy(&rt::method(&rt::g(n::G_KNOWING), "search", &[v_line.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_KNOWN_OBJECT), "search", &[v_line.clone()], &[])?)) {
            return Ok(rt::k(K + 20 /* me */).clone());
        }
        return Ok(V::None);
    }
    if (!rt::truthy(&rt::method(&rt::g(n::G_USER), "search", &[v_line.clone()], &[])?) && !(rt::truthy(&rt::method(&rt::g(n::G_RECALLING), "search", &[v_line.clone()], &[])?) && rt::truthy(&self::_the_slot(&[v_line.clone()])?))) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_LIVING), "search", &[v_line.clone()], &[])?) {
        return Ok(rt::k(K + 21 /* job */).clone());
    }
    if { let mut r19 = false;
    'g19: for x20 in rt::iter(&v_content)? {
    let v_word = x20;
    if rt::contains(&rt::g(n::G_PEOPLE), &v_word)? { r19 = true; break 'g19; }
    }
r19 } {
        return Ok(V::None);
    }
    if (rt::truthy(&v_limit) && !rt::truthy(&V::list({ let mut l21: Vec<V> = Vec::new();
    for x22 in rt::iter(&v_content)? {
    let v_word = x22;
    if !!rt::contains(&rt::g(n::G_LIMIT_WORDS), &v_word)? { continue; }
    l21.push(v_word.clone());
    }
l21 }))) {
        return Ok(rt::k(K + 19 /* limit */).clone());
    }
    v_modifierless = V::list(vec![]);
    'l24: for x23 in rt::iter(&rt::b(B::enumerate, &[v_content.clone()], &[])?)? {
        let w25 = x23;
        let u25 = rt::unpack(&w25, 2)?;
        v_at = u25[0].clone();
        v_word = u25[1].clone();
        v_after = if rt::lt(&rt::add(&v_at, &V::Int(1))?, &V::int(rt::len(&v_content)?))? { rt::index(&v_content, &rt::add(&v_at, &V::Int(1))?)? } else { rt::k(K + 0 /*  */).clone() };
        if (rt::contains(&rt::g(n::G_RECALL_MODIFIERS), &v_word)? && rt::truthy(&v_after) && rt::truthy(&self::_key(&[v_after.clone()])?) && !(rt::contains(rt::k(K + 22), &v_word)? && rt::truthy(&rt::method(&rt::g(n::G_HOW_OLD), "search", &[v_line.clone()], &[])?))) {
            continue 'l24;
        }
        let _ = rt::method(&v_modifierless, "append", &[v_word.clone()], &[])?;
    }
    v_content = v_modifierless.clone();
    v_keys = V::list(vec![]);
    'l27: for x26 in rt::iter(&v_content)? {
        v_word = x26;
        v_key = self::_key(&[v_word.clone()])?;
        if !rt::truthy(&v_key) {
            return Ok(V::None);
        }
        let _ = rt::method(&v_keys, "append", &[v_key.clone()], &[])?;
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_DECIDING), "search", &[v_line.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_RECALLING), "search", &[v_line.clone()], &[])?) && { let mut r28 = false;
    'g28: for x29 in rt::iter(&rt::g(n::G_DECIDED_ABOUT))? {
    let v_key = x29;
    if rt::contains(&v_keys, &v_key)? { r28 = true; break 'g28; }
    }
r28 }) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_WORLD_SUBJECT), "match", &[v_line.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_RECALLING), "search", &[v_line.clone()], &[])?) && { let mut r30 = false;
    'g30: for x31 in rt::iter(&v_keys)? {
    let v_key = x31;
    if !rt::contains(&rt::g(n::G_PERSONAL), &v_key)? { r30 = true; break 'g30; }
    }
r30 }) {
        return Ok(V::None);
    }
    'l33: for x32 in rt::iter(&rt::g(n::G_SUBJECTS))? {
        let w34 = x32;
        let u34 = rt::unpack(&w34, 2)?;
        v_key = u34[0].clone();
        v__ = u34[1].clone();
        if rt::contains(&v_keys, &v_key)? {
            return Ok(v_key.clone());
        }
    }
    return Ok(V::None);
}
static SIG_ask: rt::Sig = rt::Sig { name: "ask", params: &["text", "why"], positional: 2, vararg: false, kwarg: false };

/// The words that make this a look-back line, or "" when the line stands on its own.
pub fn looks_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    if !rt::isa(&v_text, &[B::str]) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_found = rt::method(&rt::g(n::G_LOOKS_BACK), "search", &[rt::method(rt::k(K + 7 /*   */), "join", &[rt::split(&rt::lower(&v_text)?)?], &[])?], &[])?;
    return Ok(if rt::truthy(&v_found) { rt::strip(&rt::method(&v_found, "group", &[V::Int(0)], &[])?)? } else { rt::k(K + 0 /*  */).clone() });
}
static SIG_looks_back: rt::Sig = rt::Sig { name: "looks_back", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn _stems(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let _ = rt::import_from(crate::memory::topics::ID, "stem")?;
    return Ok(V::set({ let mut t35 = rt::Set::default();
    for x36 in rt::iter(&crate::memory::topics::words(&[v_said.clone()])?)? {
    let v_word = x36;
    if !rt::truthy(&v_word) { continue; }
    let y35 = crate::memory::topics::stem(&[v_word.clone()])?;
    rt::set_put(&mut t35, y35)?;
    }
t35 }));
}
static SIG__stems: rt::Sig = rt::Sig { name: "_stems", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The earlier turn a look-back line points at: {"cue", "thing", "said"} or None.
///
/// This is the check every reply from memory goes through, and it answers the question the way it
/// should be asked: *is there an earlier turn carrying the thing this line names?* There is no
/// look-back when there is nothing behind it, so None is returned both for a line that stands on
/// its own and for one that points at something never said ("remind me how many nights in
/// portugal" when no night in portugal was ever mentioned).
///
/// The thing is the line's own content words with the asking frame stripped - "remind me how many
/// nights" points at the nights, "what was my deposit again" at the deposit - and a turn counts
/// when it carries every one of them, so a line that adds a word never said is not pointed at the
/// turn that lacks it. `said` is the person's own earlier lines that carry the thing, newest
/// first, at most three.
pub fn the_earlier_turn(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_cue = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_want = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_said = V::Undef;
    let mut v_everywhere = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_unsaid = V::Undef;
    let mut v_line = V::Undef;
    let mut v_have = V::Undef;
    v_cue = self::looks_back(&[v_text.clone()])?;
    if !rt::truthy(&v_cue) {
        return Ok(V::None);
    }
    v_thing = rt::join(rt::k(K + 7 /*   */), { let mut l37: Vec<V> = Vec::new();
    for x38 in rt::iter(&crate::memory::topics::words(&[v_text.clone()])?)? {
    let v_word = x38;
    if !!rt::contains(&rt::g(n::G__ASKING_FRAME), &v_word)? { continue; }
    l37.push(v_word.clone());
    }
l37 })?;
    v_want = self::_stems(&[v_thing.clone()])?;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 23 /* turns */))? } else { V::None };
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(V::None);
    }
    if !rt::truthy(&v_want) {
        v_said = V::list({ let mut l39: Vec<V> = Vec::new();
        for x40 in rt::iter(&rt::slice(&v_turns, &V::None, &V::None, &V::Int(-1))?)? {
        let v_turn = x40;
        if !(rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::get(&{ let o42 = v_turn.clone(); if rt::truthy(&o42) { o42 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 24 /* user */))?)) { continue; }
        l39.push(rt::str(&{ let o43 = rt::get(&{ let o45 = v_turn.clone(); if rt::truthy(&o45) { o45 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 24 /* user */))?; if rt::truthy(&o43) { o43 } else { rt::k(K + 0 /*  */).clone() } }));
        }
l39 });
        v_said = rt::slice(&v_said, &V::None, &V::Int(3), &V::None)?;
        return Ok(if rt::truthy(&v_said) { { let mut d46 = rt::Dict::default();
rt::dict_put(&mut d46, rt::k(K + 25 /* cue */).clone(), v_cue.clone())?;
rt::dict_put(&mut d46, rt::k(K + 26 /* thing */).clone(), { let o47 = self::ask(&[v_text.clone(), V::Bool(false)])?; if rt::truthy(&o47) { o47 } else { rt::k(K + 0 /*  */).clone() } })?;
rt::dict_put(&mut d46, rt::k(K + 27 /* said */).clone(), v_said.clone())?;
V::dict(d46) } } else { V::None });
    }
    v_everywhere = rt::b(B::set, &[], &[])?;
    'l49: for x48 in rt::iter(&v_turns)? {
        v_turn = x48;
        if rt::isa(&v_turn, &[B::dict]) {
            let z50 = self::_stems(&[rt::str(&{ let o51 = rt::get(&v_turn, rt::k(K + 24 /* user */))?; if rt::truthy(&o51) { o51 } else { rt::k(K + 0 /*  */).clone() } })])?;
            rt::ior(&mut v_everywhere, &z50)?;
        }
    }
    v_unsaid = rt::sub(&v_want, &v_everywhere)?;
    v_said = V::list(vec![]);
    'l53: for x52 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_turn = x52;
        v_line = if rt::isa(&v_turn, &[B::dict]) { rt::str(&{ let o54 = rt::get(&{ let o56 = v_turn.clone(); if rt::truthy(&o56) { o56 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 24 /* user */))?; if rt::truthy(&o54) { o54 } else { rt::k(K + 0 /*  */).clone() } }) } else { rt::k(K + 0 /*  */).clone() };
        v_have = if rt::truthy(&v_line) { self::_stems(&[v_line.clone()])? } else { rt::b(B::set, &[], &[])? };
        if (rt::ge(&V::int(rt::len(&rt::bit_and(&v_want, &v_have)?)?), &V::Int(2))? && rt::le(&rt::sub(&v_want, &v_have)?, &v_unsaid)?) {
            let _ = rt::method(&v_said, "append", &[v_line.clone()], &[])?;
        } else {
            if (rt::truthy(&v_line) && rt::le(&v_want, &v_have)?) {
                let _ = rt::method(&v_said, "append", &[v_line.clone()], &[])?;
            }
        }
        if rt::eq(&V::int(rt::len(&v_said)?), &V::Int(3)) {
            break 'l53;
        }
    }
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    return Ok({ let mut d57 = rt::Dict::default();
rt::dict_put(&mut d57, rt::k(K + 25 /* cue */).clone(), v_cue.clone())?;
rt::dict_put(&mut d57, rt::k(K + 26 /* thing */).clone(), v_thing.clone())?;
rt::dict_put(&mut d57, rt::k(K + 27 /* said */).clone(), v_said.clone())?;
V::dict(d57) });
}
static SIG_the_earlier_turn: rt::Sig = rt::Sig { name: "the_earlier_turn", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_breed_words, rt::import_from(crate::understanding::ID, "breeds")?);
    rt::gset(n::G_words, rt::import_from(crate::memory::topics::ID, "words")?);
    rt::gset(n::G_SCAFFOLD, rt::b(B::frozenset, &[rt::split(rt::k(K + 28))?], &[])?);
    rt::gset(n::G_REMEMBERING, rt::pattern(rt::k(K + 29), &V::Int(2))?);
    rt::gset(n::G_KNOWING, rt::pattern(rt::k(K + 30), &V::Int(2))?);
    rt::gset(n::G_LEAD, rt::pattern(rt::k(K + 31), &V::Int(2))?);
    rt::gset(n::G_RETURNING, rt::pattern(rt::k(K + 32), &V::Int(2))?);
    rt::gset(n::G_SUBJECTS, rt::k(K + 33).clone());
    rt::gset(n::G_LIMIT_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 34))?], &[])?);
    rt::gset(n::G_LIMIT, rt::pattern(rt::k(K + 35), &V::Int(2))?);
    rt::gset(n::G_PEOPLE, rt::b(B::frozenset, &[rt::split(rt::k(K + 36))?], &[])?);
    rt::gset(n::G_RECALL_MODIFIERS, rt::b(B::frozenset, &[rt::k(K + 37).clone()], &[])?);
    rt::gset(n::G_HOW_OLD, rt::pattern(rt::k(K + 38 /* \\bhow old\\b */), &V::Int(2))?);
    rt::gset(n::G_ME, rt::pattern(rt::k(K + 39), &V::Int(2))?);
    rt::gset(n::G_HOW_KNOW, rt::pattern(rt::k(K + 40), &V::Int(2))?);
    rt::gset(n::G_WHY, rt::pattern(rt::k(K + 41 /* \\bwhy\\b */), &V::Int(2))?);
    rt::gset(n::G_ADVICE, rt::pattern(rt::k(K + 42 /* \\bshould\\b|\\bshall\\b */), &V::Int(2))?);
    rt::gset(n::G_KEEPING_TRACK, rt::pattern(rt::k(K + 43), &V::Int(2))?);
    rt::gset(n::G_SAY_NOW, rt::pattern(rt::k(K + 44 /* \\bwhat (?:do|can|could|would|will) (?:i|we) (?:say|tell)\\b */), &V::Int(2))?);
    rt::gset(n::G__ACTION, rt::k(K + 45).clone());
    rt::gset(n::G_ACTION_ASK, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 46), &rt::g_checked(n::G__ACTION, "_ACTION")?)?, rt::k(K + 47))?, &rt::g_checked(n::G__ACTION, "_ACTION")?)?, rt::k(K + 48 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G_RECALLING, rt::pattern(rt::k(K + 49), &V::Int(2))?);
    rt::gset(n::G_WORLD_SUBJECT, rt::pattern(rt::k(K + 50), &V::Int(2))?);
    rt::gset(n::G_DECIDING, rt::pattern(rt::k(K + 51), &V::Int(2))?);
    rt::gset(n::G_DECIDED_ABOUT, rt::k(K + 52).clone());
    rt::gset(n::G_PERSONAL, rt::k(K + 53).clone());
    rt::gset(n::G_USER, rt::pattern(rt::k(K + 54), &V::Int(2))?);
    rt::gset(n::G_KNOWN_OBJECT, rt::pattern(rt::k(K + 55 /* \\b(?:me|my|mine|myself)\\b */), &V::Int(2))?);
    rt::gset(n::G_CALL_NAME, rt::pattern(rt::k(K + 56), &V::Int(2))?);
    rt::gset(n::G_CALL_A_THING, rt::pattern(rt::k(K + 57 /* \\bcall(?:ed)?\\s+(?:a|an)\\s+[a-z] */), &V::Int(2))?);
    rt::gset(n::G_A_PERSON_BY_WHAT_THEY_DO, rt::pattern(rt::k(K + 58), &V::Int(2))?);
    rt::gset(n::G_A_PERSON, rt::pattern(rt::k(K + 59), &V::Int(2))?);
    rt::gset(n::G_asks_for_a_word, rt::def(&SIG_asks_for_a_word, vec![], self::asks_for_a_word));
    rt::gset(n::G_DRIVE_ASK, rt::pattern(rt::k(K + 60), &V::Int(2))?);
    rt::gset(n::G_AVOID, rt::pattern(rt::k(K + 61 /* \\b(?:have|has|had|need|needs|needed|got|ought) to avoid\\b */), &V::Int(2))?);
    rt::gset(n::G_HOW_TO_TELL, rt::pattern(rt::k(K + 62), &V::Int(2))?);
    rt::gset(n::G_TELLS_APART, rt::pattern(rt::k(K + 63), &V::Int(2))?);
    rt::gset(n::G_SPENT_ON_A_THING, rt::pattern(rt::k(K + 64 /* \\b(?:on|for)\\s+\\S.*$ */), &V::Int(2))?);
    rt::gset(n::G_SPENDING, rt::pattern(rt::k(K + 65), &V::Int(2))?);
    rt::gset(n::G_LIVING, rt::pattern(rt::k(K + 66 /* \\bfor a living\\b|\\bdo(?:es)? for a job\\b */), &V::Int(2))?);
    rt::gset(n::G_EMPLOYER_WORDS, rt::b(B::frozenset, &[rt::k(K + 67).clone()], &[])?);
    rt::gset(n::G_WANTS_THE_FACT, rt::pattern(rt::k(K + 68), &V::Int(2))?);
    rt::gset(n::G_TIME_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 69))?], &[])?);
    rt::gset(n::G_QUESTION_START, rt::b(B::frozenset, &[rt::split(rt::k(K + 70))?], &[])?);
    rt::gset(n::G__key, rt::def(&SIG__key, vec![], self::_key));
    rt::gset(n::G_OPENS_WITH, rt::pattern(rt::k(K + 71 /* \\s*([A-Za-z]+['\\u2019][A-Za-z]+) */), &V::Int(0))?);
    rt::gset(n::G_SUBJECT_CONTRACTION, rt::b(B::frozenset, &[rt::split(rt::k(K + 72 /* we i they you he she it that there this these those */))?], &[])?);
    rt::gset(n::G__a_contraction_opens, rt::def(&SIG__a_contraction_opens, vec![], self::_a_contraction_opens));
    rt::gset(n::G__asked, rt::def(&SIG__asked, vec![], self::_asked));
    rt::gset(n::G__asked_them, rt::def(&SIG__asked_them, vec![], self::_asked_them));
    rt::gset(n::G__the_slot, rt::def(&SIG__the_slot, vec![], self::_the_slot));
    rt::gset(n::G__without_the_lead, rt::def(&SIG__without_the_lead, vec![], self::_without_the_lead));
    rt::gset(n::G_ask, rt::def(&SIG_ask, vec![V::Undef, V::Bool(false)], self::ask));
    rt::gset(n::G___all__, rt::k(K + 73).clone());
    rt::gset(n::G_LOOKS_BACK, rt::pattern(rt::k(K + 74), &V::Int(2))?);
    rt::gset(n::G__ASKING_FRAME, rt::b(B::frozenset, &[rt::split(rt::k(K + 75))?], &[])?);
    rt::gset(n::G_looks_back, rt::def(&SIG_looks_back, vec![], self::looks_back));
    rt::gset(n::G__stems, rt::def(&SIG__stems, vec![], self::_stems));
    rt::gset(n::G_the_earlier_turn, rt::def(&SIG_the_earlier_turn, vec![V::Undef, V::None], self::the_earlier_turn));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
