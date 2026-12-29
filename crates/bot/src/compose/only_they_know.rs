//! Generated from `bot/compose/only_they_know.py` by tools/py2rs.py.
//!
//! What only the person in front of it can know or judge.
//!
//! Three shapes of line reached the search hedge or a placeholder when nothing else knew, and none
//! is a look-up:
//!
//! - a judgement put to the bot - "do you think shes too old for a day out", "was i out of order",
//!   "do you think i handled it badly", "am i too old for a festival". "A quick search online will
//!   get you a solid answer" sends somebody off to read about their own mother;
//! - a yes/no about one of their own people - "does my mum like golf", "does she drive", "do they
//!   get on at that age". No page anywhere knows their mother's taste in golf;
//! - how somebody else feels about the asker, or why they did a thing to them - "is he avoiding me",
//!   "is my dad proud of me", "why did she not invite me", "am i annoying her". The answer is in
//!   another person's head, and a guess is worse than saying so.
//!
//! All three are answered here instead: the reply hands back what only they can say, and asks a question
//! so the turn keeps going. A judgement is not a fact gap, so the honest hedge is the wrong shape for
//! it, and a fact about somebody the bot has never met is not on any page.
//!
//! This lives beside the composer rather than inside `fallback.py`, which the world caps at 1 MiB and
//! was over it when this was written (772 KB today), and `bot/modules/greeting.py` calls it the way it
//! calls `repeat` and `too_late`: only when the reply in hand is the composer's own "I cannot answer
//! that" note, so a line with an answer of its own keeps it. `should` (advice), permissions ("is it ok to text an ex") and "what do you think about my
//! sister" (talking about a person, not judging one) all stand down, as does the bare "am i too old",
//! which is the too-late reading's turn.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 65;
const K: u32 = 6205;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 7859;
    pub const G_fallback: u32 = 7860;
    pub const G_JUDGEMENT_WORDS: u32 = 7861;
    pub const G_PERMISSION_ASKED: u32 = 7862;
    pub const G_ASKS_MY_VIEW: u32 = 7863;
    pub const G_A_VERDICT_ASKED_FOR: u32 = 7864;
    pub const G_A_MILD_GRADE: u32 = 7865;
    pub const G__RELATION: u32 = 7866;
    pub const G_SOMEONE_ELSE_JUDGED: u32 = 7867;
    pub const G__THE_TWO_OF_US: u32 = 7868;
    pub const G__THING_OF_THEIRS: u32 = 7869;
    pub const G__ABOUT_THE_ASKER: u32 = 7870;
    pub const G_AM_I_TOO_OLD: u32 = 7871;
    pub const G_A_THING_IT_IS_TOO_OLD_FOR: u32 = 7872;
    pub const G_AGE_IS_THE_RULE: u32 = 7873;
    pub const G_TOO_OLD_FOR_IT: u32 = 7874;
    pub const G_JUDGE_SOMEONE_ELSE: u32 = 7875;
    pub const G_JUDGE_SOMEONE_AT_AN_AGE: u32 = 7876;
    pub const G_A_NUMBER_IN_THE_LINE: u32 = 7877;
    pub const G_A_GIFT_OR_TASTE_ASKED: u32 = 7878;
    pub const G_JUDGE_THEIR_TASTE: u32 = 7879;
    pub const G_A_ROW_IN_THE_LINE: u32 = 7880;
    pub const G_JUDGE_MYSELF: u32 = 7881;
    pub const G_JUDGE_MYSELF_NO_ROW: u32 = 7882;
    pub const G_JUDGE_THE_TWO_OF_US: u32 = 7883;
    pub const G__a_judgement_i_am_asked_for: u32 = 7884;
    pub const G_NOT_A_FACT_ASK: u32 = 7885;
    pub const G_A_BODY_OR_ILLNESS: u32 = 7886;
    pub const G_EVERYDAY_VERBS: u32 = 7887;
    pub const G__ANY_PERSON: u32 = 7888;
    pub const G_A_FACT_ABOUT_THEIR_PERSON: u32 = 7889;
    pub const G_A_WH_ABOUT_THEIR_PERSON: u32 = 7890;
    pub const G_A_STATE_ABOUT_THEIR_PERSON: u32 = 7891;
    pub const G_A_PLACE_ABOUT_THEIR_PERSON: u32 = 7892;
    pub const G_A_FIGURE_ABOUT_THEIR_PERSON: u32 = 7893;
    pub const G_THEIR_PERSON_WORD: u32 = 7894;
    pub const G_THEIR_PERSON_THROUGH_ANOTHER: u32 = 7895;
    pub const G_THEIR_PERSON_WH_LINES: u32 = 7896;
    pub const G_THEIR_PERSON_FIGURE_LINES: u32 = 7897;
    pub const G_THEIR_PERSON_LINES: u32 = 7898;
    pub const G_THEIR_FEELINGS_LINES: u32 = 7899;
    pub const G_ABOUT_ME_ASKED: u32 = 7900;
    pub const G__PERSON_SUBJECT: u32 = 7901;
    pub const G__PERSON_OBJECT: u32 = 7902;
    pub const G__PERSON_FORMS: u32 = 7903;
    pub const G_THEIR_FEELING_TOWARD_ME: u32 = 7904;
    pub const G_WHY_TOWARD_ME: u32 = 7905;
    pub const G_WHY_WITHDRAWN: u32 = 7906;
    pub const G_SOMEBODY_ELSES_PERSON: u32 = 7907;
    pub const G_AM_I_TOO_MUCH: u32 = 7908;
    pub const G_A_SUSPICION: u32 = 7909;
    pub const G_NOT_A_FEELING_ASK: u32 = 7910;
    pub const G_THEY_FEEL_ABOUT_ME: u32 = 7911;
    pub const G_WHY_THEY_DID_THAT: u32 = 7912;
    pub const G_A_SUSPICION_LINES: u32 = 7913;
    pub const G__said_person: u32 = 7914;
    pub const G__a_feeling_toward_me: u32 = 7915;
    pub const G__feeling_subject: u32 = 7916;
    pub const G__a_fact_about_their_person: u32 = 7917;
    pub const G_answer_for: u32 = 7918;
}


/// The pool for a person asking the bot's judgement, or None when it is another question.
///
/// Asked last, on the lines nothing else answered, so a question with an answer of its own - how
/// to do the thing, who can settle it, whether it is worth the money - keeps its own reply.
pub fn _a_judgement_i_am_asked_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_subject = V::Undef;
    let mut v_them = V::Undef;
    let mut v_possessive = V::Undef;
    if !(rt::truthy(&rt::method(&rt::g(n::G_ASKS_MY_VIEW), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_VERDICT_ASKED_FOR), "match", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_MILD_GRADE), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_AM_I_TOO_OLD), "match", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::b(B::re_search, &[rt::k(K + 0 /* \\bshould\\b */).clone(), v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_PERMISSION_ASKED), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G_JUDGEMENT_WORDS), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_AM_I_TOO_OLD), "match", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_AM_I_TOO_OLD), "match", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_SOMEONE_ELSE_JUDGED), "search", &[v_clean.clone()], &[])?)) {
        if (rt::truthy(&rt::method(&rt::g(n::G_A_THING_IT_IS_TOO_OLD_FOR), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_AGE_IS_THE_RULE), "search", &[v_clean.clone()], &[])?)) {
            return Ok(rt::g(n::G_TOO_OLD_FOR_IT));
        }
        return Ok(V::None);
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 1 /* \\bwhat\\s+i\\s+(?:said|did|wrote|sent|texted|told)\\b */).clone(), v_clean.clone()], &[])?) {
        return Ok(rt::g(n::G_JUDGE_MYSELF));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_GIFT_OR_TASTE_ASKED), "search", &[v_clean.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_SOMEONE_ELSE_JUDGED), "search", &[v_clean.clone()], &[])?)) {
        let w1 = self::_said_person(&[v_clean.clone()])?;
        let u1 = rt::unpack(&w1, 3)?;
        v_subject = u1[0].clone();
        v_them = u1[1].clone();
        v_possessive = u1[2].clone();
        return Ok(V::tuple({ let mut l2: Vec<V> = Vec::new();
        for x3 in rt::iter(&rt::g(n::G_JUDGE_THEIR_TASTE))? {
        let v_line = x3;
        l2.push(rt::method(&rt::method(&rt::method(&v_line, "replace", &[rt::k(K + 2 /* {who} */).clone(), v_subject.clone()], &[])?, "replace", &[rt::k(K + 3 /* {them} */).clone(), v_them.clone()], &[])?, "replace", &[rt::k(K + 4 /* {poss} */).clone(), v_possessive.clone()], &[])?);
        }
l2 }));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__THE_TWO_OF_US), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_SOMEONE_ELSE_JUDGED), "search", &[v_clean.clone()], &[])?)) {
        return Ok(rt::g(n::G_JUDGE_THE_TWO_OF_US));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_SOMEONE_ELSE_JUDGED), "search", &[v_clean.clone()], &[])?) {
        return Ok(if rt::truthy(&rt::method(&rt::g(n::G_A_NUMBER_IN_THE_LINE), "search", &[v_clean.clone()], &[])?) { rt::g(n::G_JUDGE_SOMEONE_AT_AN_AGE) } else { rt::g(n::G_JUDGE_SOMEONE_ELSE) });
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__THING_OF_THEIRS), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__ABOUT_THE_ASKER), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    return Ok(if rt::truthy(&rt::method(&rt::g(n::G_A_ROW_IN_THE_LINE), "search", &[v_clean.clone()], &[])?) { rt::g(n::G_JUDGE_MYSELF) } else { rt::g(n::G_JUDGE_MYSELF_NO_ROW) });
}
static SIG__a_judgement_i_am_asked_for: rt::Sig = rt::Sig { name: "_a_judgement_i_am_asked_for", params: &["clean", "words"], positional: 2, vararg: false, kwarg: false };

/// The three forms of the person the line is about: subject, object, possessive.
pub fn _said_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_through = V::Undef;
    let mut v_who = V::Undef;
    let mut v_named = V::Undef;
    let mut v_said = V::Undef;
    v_through = rt::method(&rt::g(n::G_THEIR_PERSON_THROUGH_ANOTHER), "search", &[v_clean.clone()], &[])?;
    if rt::truthy(&v_through) {
        v_who = rt::method(&v_through, "group", &[V::Int(0)], &[])?;
        return Ok(V::tuple(vec![v_who.clone(), v_who.clone(), rt::add(&v_who, rt::k(K + 5 /* 's */))?]));
    }
    v_named = rt::method(&rt::g(n::G_THEIR_PERSON_WORD), "search", &[v_clean.clone()], &[])?;
    if rt::truthy(&v_named) {
        v_who = rt::add(rt::k(K + 6 /* your  */), &rt::method(&v_named, "group", &[V::Int(1)], &[])?)?;
        return Ok(V::tuple(vec![v_who.clone(), v_who.clone(), rt::add(&v_who, rt::k(K + 5 /* 's */))?]));
    }
    v_said = self::_feeling_subject(&[v_clean.clone()])?;
    return Ok(rt::method(&rt::g(n::G__PERSON_FORMS), "get", &[v_said.clone(), rt::k(K + 7).clone()], &[])?);
}
static SIG__said_person: rt::Sig = rt::Sig { name: "_said_person", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The pool for how one of their people feels about them, or why they did that; or None.
pub fn _a_feeling_toward_me(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_withdrawn = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_them = V::Undef;
    let mut v_possessive = V::Undef;
    let mut v_fill = V::Undef;
    if (rt::truthy(&rt::method(&rt::g(n::G_NOT_A_FEELING_ASK), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_SOMEBODY_ELSES_PERSON), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_withdrawn = { let o5 = rt::method(&rt::g(n::G_WHY_WITHDRAWN), "search", &[v_clean.clone()], &[])?; if !rt::truthy(&o5) { o5 } else { { let o4 = rt::method(&rt::g(n::G_THEIR_PERSON_WORD), "search", &[v_clean.clone()], &[])?; if rt::truthy(&o4) { o4 } else { rt::b(B::re_search, &[rt::k(K + 8 /* \\b(?:he|she|they|him|her)\\b */).clone(), v_clean.clone()], &[])? } } } };
    let w6 = self::_said_person(&[v_clean.clone()])?;
    let u6 = rt::unpack(&w6, 3)?;
    v_subject = u6[0].clone();
    v_them = u6[1].clone();
    v_possessive = u6[2].clone();
    v_fill = { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["pool"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_possessive = v_possessive.clone(); let v_subject = v_subject.clone(); let v_them = v_them.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_pool = a[0].clone();
    Ok(V::tuple({ let mut l7: Vec<V> = Vec::new();
    for x8 in rt::iter(&v_pool)? {
    let v_line = x8;
    l7.push(rt::method(&rt::method(&rt::method(&v_line, "replace", &[rt::k(K + 2 /* {who} */).clone(), v_subject.clone()], &[])?, "replace", &[rt::k(K + 3 /* {them} */).clone(), v_them.clone()], &[])?, "replace", &[rt::k(K + 4 /* {poss} */).clone(), v_possessive.clone()], &[])?);
    }
l7 }))
}) };
    if rt::truthy(&rt::method(&rt::g(n::G_A_SUSPICION), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::g(n::G_A_SUSPICION_LINES));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_WHY_TOWARD_ME), "search", &[v_clean.clone()], &[])?) || rt::truthy(&v_withdrawn)) {
        return Ok(rt::call(&v_fill.clone(), &[rt::g(n::G_WHY_THEY_DID_THAT)], &[])?);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_AM_I_TOO_MUCH), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_THEIR_FEELING_TOWARD_ME), "search", &[v_clean.clone()], &[])?)) {
        return Ok(rt::call(&v_fill.clone(), &[rt::g(n::G_THEY_FEEL_ABOUT_ME)], &[])?);
    }
    return Ok(V::None);
}
static SIG__a_feeling_toward_me: rt::Sig = rt::Sig { name: "_a_feeling_toward_me", params: &["clean"], positional: 1, vararg: false, kwarg: false };

pub fn _feeling_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_word = V::Undef;
    'l10: for x9 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 9 /* \\b[a-z']+\\b */).clone(), v_clean.clone()], &[])?)? {
        v_word = x9;
        if rt::contains(&rt::g(n::G__PERSON_FORMS), &v_word)? {
            return Ok(v_word.clone());
        }
    }
    return Ok(rt::k(K + 10 /* they */).clone());
}
static SIG__feeling_subject: rt::Sig = rt::Sig { name: "_feeling_subject", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The pool for a question only the asker can answer about their own people, or None.
pub fn _a_fact_about_their_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_place = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_wh = V::Undef;
    let mut v__who_said = V::Undef;
    let mut v__them_said = V::Undef;
    let mut v_possessive = V::Undef;
    let mut v_found = V::Undef;
    let mut v_said = V::Undef;
    let mut v_object_word = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_pool = V::Undef;
    v_place = rt::method(&rt::g(n::G_A_PLACE_ABOUT_THEIR_PERSON), "match", &[v_clean.clone()], &[])?;
    v_asked = { let o14 = v_place.clone(); if rt::truthy(&o14) { o14 } else { { let o13 = rt::method(&rt::g(n::G_A_FACT_ABOUT_THEIR_PERSON), "match", &[v_clean.clone()], &[])?; if rt::truthy(&o13) { o13 } else { { let o12 = rt::method(&rt::g(n::G_A_WH_ABOUT_THEIR_PERSON), "match", &[v_clean.clone()], &[])?; if rt::truthy(&o12) { o12 } else { { let o11 = rt::method(&rt::g(n::G_A_STATE_ABOUT_THEIR_PERSON), "match", &[v_clean.clone()], &[])?; if rt::truthy(&o11) { o11 } else { rt::method(&rt::g(n::G_A_FIGURE_ABOUT_THEIR_PERSON), "match", &[v_clean.clone()], &[])? } } } } } } } };
    if !rt::truthy(&v_asked) {
        return Ok(V::None);
    }
    if (!rt::truthy(&v_place) && (rt::truthy(&rt::method(&rt::g(n::G_NOT_A_FACT_ASK), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_BODY_OR_ILLNESS), "search", &[v_clean.clone()], &[])?))) {
        return Ok(V::None);
    }
    v_wh = V::Bool(!(rt::truthy(&rt::method(&rt::g(n::G_A_FACT_ABOUT_THEIR_PERSON), "match", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_STATE_ABOUT_THEIR_PERSON), "match", &[v_clean.clone()], &[])?)));
    let w15 = self::_said_person(&[v_clean.clone()])?;
    let u15 = rt::unpack(&w15, 3)?;
    v__who_said = u15[0].clone();
    v__them_said = u15[1].clone();
    v_possessive = u15[2].clone();
    v_found = { let o16 = rt::method(&rt::g(n::G_THEIR_PERSON_WORD), "search", &[v_clean.clone()], &[])?; if rt::truthy(&o16) { o16 } else { rt::method(&rt::g(n::G_THEIR_PERSON_THROUGH_ANOTHER), "search", &[v_clean.clone()], &[])? } };
    v_said = rt::method(&v_asked, "group", &[rt::k(K + 11 /* who */).clone()], &[])?;
    v_object_word = if (rt::truthy(&v_found) && rt::is(&rt::getattr(&v_found, "re")?, &rt::g(n::G_THEIR_PERSON_THROUGH_ANOTHER))) { rt::method(&v_found, "group", &[V::Int(0)], &[])? } else { if rt::truthy(&v_found) { rt::add(rt::k(K + 6 /* your  */), &rt::method(&v_found, "group", &[V::Int(1)], &[])?)? } else { rt::method(&rt::g(n::G__PERSON_OBJECT), "get", &[v_said.clone(), rt::k(K + 12 /* them */).clone()], &[])? } };
    v_subject = if rt::truthy(&v_found) { v_object_word.clone() } else { rt::method(&rt::g(n::G__PERSON_SUBJECT), "get", &[v_said.clone(), v_said.clone()], &[])? };
    if rt::truthy(&rt::method(&rt::g(n::G_ABOUT_ME_ASKED), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::tuple({ let mut l17: Vec<V> = Vec::new();
        for x18 in rt::iter(&rt::g(n::G_THEIR_FEELINGS_LINES))? {
        let v_line = x18;
        l17.push(rt::method(&rt::method(&v_line, "replace", &[rt::k(K + 13 /* {subject} */).clone(), v_subject.clone()], &[])?, "replace", &[rt::k(K + 14 /* {object} */).clone(), v_object_word.clone()], &[])?);
        }
l17 }));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_FIGURE_ABOUT_THEIR_PERSON), "match", &[v_clean.clone()], &[])?) {
        v_pool = rt::g(n::G_THEIR_PERSON_FIGURE_LINES);
    } else {
        if rt::truthy(&v_wh) {
            v_pool = rt::g(n::G_THEIR_PERSON_WH_LINES);
        } else {
            v_pool = rt::g(n::G_THEIR_PERSON_LINES);
        }
    }
    return Ok(V::tuple({ let mut l19: Vec<V> = Vec::new();
    for x20 in rt::iter(&v_pool)? {
    let v_line = x20;
    l19.push(rt::method(&rt::method(&rt::method(&rt::method(&v_line, "replace", &[rt::k(K + 15 /* {she} */).clone(), v_subject.clone()], &[])?, "replace", &[rt::k(K + 2 /* {who} */).clone(), v_object_word.clone()], &[])?, "replace", &[rt::k(K + 3 /* {them} */).clone(), v_object_word.clone()], &[])?, "replace", &[rt::k(K + 4 /* {poss} */).clone(), v_possessive.clone()], &[])?);
    }
l19 }));
}
static SIG__a_fact_about_their_person: rt::Sig = rt::Sig { name: "_a_fact_about_their_person", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// A reply for a judgement put to the bot, or a fact about one of their own people; or None.
///
/// Called with the composer's "I cannot answer that" reply already in hand, so anything this
/// returns is replacing a hedge rather than an answer. The reading is made on the clean line the
/// composer read - as typed, so a word the person put in caps still reads - and on the repaired
/// line after it, so "does my mum lyk golf" gets the same reply as the spelling right.
pub fn answer_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_understood = V::Undef;
    let mut v_clean = V::Undef;
    let mut v_words = V::Undef;
    let mut v_repaired = V::Undef;
    let mut v_line = V::Undef;
    let mut v_pool = V::Undef;
    v_understood = rt::get(&v_memory, rt::k(K + 16 /* understood */))?;
    if !rt::isa(&v_understood, &[B::dict]) {
        v_understood = V::dict(rt::Dict::default());
    }
    v_clean = { let o23 = rt::get(&v_understood, rt::k(K + 19 /* clean */))?; if rt::truthy(&o23) { o23 } else { rt::method(rt::k(K + 17 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o22 = v_text.clone(); if rt::truthy(&o22) { o22 } else { rt::k(K + 18 /*  */).clone() } }))?)?], &[])? } };
    v_words = { let o24 = rt::get(&v_understood, rt::k(K + 21 /* words */))?; if rt::truthy(&o24) { o24 } else { rt::split(&rt::method(&v_clean, "replace", &[rt::k(K + 20 /* ' */).clone(), rt::k(K + 18 /*  */).clone()], &[])?)? } };
    v_repaired = rt::join(rt::k(K + 17 /*   */), { let mut l25: Vec<V> = Vec::new();
    for x26 in rt::iter(&v_words)? {
    let v_word = x26;
    l25.push(rt::str(&v_word));
    }
l25 })?;
    'l28: for x27 in rt::iter(&V::tuple(vec![v_clean.clone(), v_repaired.clone()]))? {
        v_line = x27;
        if !rt::truthy(&v_line) {
            continue 'l28;
        }
        v_pool = { let o30 = self::_a_judgement_i_am_asked_for(&[v_line.clone(), v_words.clone()])?; if rt::truthy(&o30) { o30 } else { { let o29 = self::_a_fact_about_their_person(&[v_line.clone()])?; if rt::truthy(&o29) { o29 } else { self::_a_feeling_toward_me(&[v_line.clone()])? } } } };
        if rt::truthy(&v_pool) {
            return Ok(crate::compose::fallback_chain::_choose(&[v_pool.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
        }
    }
    return Ok(V::None);
}
static SIG_answer_for: rt::Sig = rt::Sig { name: "answer_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_fallback, rt::import_from(crate::compose::ID, "fallback")?);
    rt::gset(n::G_JUDGEMENT_WORDS, rt::pattern(rt::k(K + 22), &V::Int(0))?);
    rt::gset(n::G_PERMISSION_ASKED, rt::pattern(rt::k(K + 23), &V::Int(0))?);
    rt::gset(n::G_ASKS_MY_VIEW, rt::pattern(rt::k(K + 24), &V::Int(0))?);
    rt::gset(n::G_A_VERDICT_ASKED_FOR, rt::pattern(rt::k(K + 25), &V::Int(0))?);
    rt::gset(n::G_A_MILD_GRADE, rt::pattern(rt::k(K + 26), &V::Int(0))?);
    rt::gset(n::G__RELATION, rt::k(K + 27).clone());
    rt::gset(n::G_SOMEONE_ELSE_JUDGED, rt::pattern(&rt::add(&rt::add(rt::k(K + 28), &rt::g_checked(n::G__RELATION, "_RELATION")?)?, rt::k(K + 29 /* )\\b */))?, &V::Int(0))?);
    rt::gset(n::G__THE_TWO_OF_US, rt::pattern(rt::k(K + 30 /* \\b(?:we|us|our\\s+(?:relationship|marriage))\\b */), &V::Int(0))?);
    rt::gset(n::G__THING_OF_THEIRS, rt::pattern(&rt::add(&rt::add(rt::k(K + 31 /* \\b(?:my|our)\\s+(?! */), &rt::g_checked(n::G__RELATION, "_RELATION")?)?, rt::k(K + 32 /* )\\w+ */))?, &V::Int(0))?);
    rt::gset(n::G__ABOUT_THE_ASKER, rt::pattern(rt::k(K + 33 /* \\b(?:i|me|myself|ive|im)\\b */), &V::Int(0))?);
    rt::gset(n::G_AM_I_TOO_OLD, rt::pattern(rt::k(K + 34), &V::Int(0))?);
    rt::gset(n::G_A_THING_IT_IS_TOO_OLD_FOR, rt::pattern(rt::k(K + 35 /* \\b(?:too\\s+old|past\\s+it)\\s+(?:for|to)\\b */), &V::Int(0))?);
    rt::gset(n::G_AGE_IS_THE_RULE, rt::pattern(rt::k(K + 36), &V::Int(0))?);
    rt::gset(n::G_TOO_OLD_FOR_IT, rt::k(K + 37).clone());
    rt::gset(n::G_JUDGE_SOMEONE_ELSE, rt::k(K + 38).clone());
    rt::gset(n::G_JUDGE_SOMEONE_AT_AN_AGE, rt::k(K + 39).clone());
    rt::gset(n::G_A_NUMBER_IN_THE_LINE, rt::pattern(rt::k(K + 40), &V::Int(0))?);
    rt::gset(n::G_A_GIFT_OR_TASTE_ASKED, rt::pattern(rt::k(K + 41), &V::Int(0))?);
    rt::gset(n::G_JUDGE_THEIR_TASTE, rt::k(K + 42).clone());
    rt::gset(n::G_A_ROW_IN_THE_LINE, rt::pattern(rt::k(K + 43), &V::Int(0))?);
    rt::gset(n::G_JUDGE_MYSELF, rt::k(K + 44).clone());
    rt::gset(n::G_JUDGE_MYSELF_NO_ROW, rt::k(K + 45).clone());
    rt::gset(n::G_JUDGE_THE_TWO_OF_US, rt::k(K + 46).clone());
    rt::gset(n::G__a_judgement_i_am_asked_for, rt::def(&SIG__a_judgement_i_am_asked_for, vec![], self::_a_judgement_i_am_asked_for));
    rt::gset(n::G_NOT_A_FACT_ASK, rt::pattern(rt::k(K + 47), &V::Int(0))?);
    rt::gset(n::G_A_BODY_OR_ILLNESS, rt::pattern(rt::k(K + 48), &V::Int(0))?);
    rt::gset(n::G_EVERYDAY_VERBS, rt::k(K + 49).clone());
    rt::gset(n::G__ANY_PERSON, rt::add(&rt::add(rt::k(K + 50 /* (?:he|she|they|him|her|them|(?:my|our|his|her|their)\\s+(?: */), &rt::g_checked(n::G__RELATION, "_RELATION")?)?, rt::k(K + 51 /* )) */))?);
    rt::gset(n::G_A_FACT_ABOUT_THEIR_PERSON, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 52), &rt::g_checked(n::G__ANY_PERSON, "_ANY_PERSON")?)?, rt::k(K + 53 /* )\\s+(?:(?:still|actually|even|really|ever|now)\\s+)?(?: */))?, &rt::g_checked(n::G_EVERYDAY_VERBS, "EVERYDAY_VERBS")?)?, rt::k(K + 29 /* )\\b */))?, &V::Int(0))?);
    rt::gset(n::G_A_WH_ABOUT_THEIR_PERSON, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 54), &rt::g_checked(n::G__ANY_PERSON, "_ANY_PERSON")?)?, rt::k(K + 55))?, &rt::g_checked(n::G_EVERYDAY_VERBS, "EVERYDAY_VERBS")?)?, rt::k(K + 56 /* )(?:s|es|ed|d|ing)?\\b */))?, &V::Int(0))?);
    rt::gset(n::G_A_STATE_ABOUT_THEIR_PERSON, rt::pattern(&rt::add(&rt::add(rt::k(K + 57 /* ^\\s*(?:is|was|are|were)\\s+(?P<who> */), &rt::g_checked(n::G__ANY_PERSON, "_ANY_PERSON")?)?, rt::k(K + 58))?, &V::Int(0))?);
    rt::gset(n::G_A_PLACE_ABOUT_THEIR_PERSON, rt::pattern(&rt::add(&rt::add(rt::k(K + 57 /* ^\\s*(?:is|was|are|were)\\s+(?P<who> */), &rt::g_checked(n::G__ANY_PERSON, "_ANY_PERSON")?)?, rt::k(K + 59))?, &V::Int(0))?);
    rt::gset(n::G_A_FIGURE_ABOUT_THEIR_PERSON, rt::pattern(&rt::add(&rt::add(rt::k(K + 57 /* ^\\s*(?:is|was|are|were)\\s+(?P<who> */), &rt::g_checked(n::G__ANY_PERSON, "_ANY_PERSON")?)?, rt::k(K + 60))?, &V::Int(0))?);
    rt::gset(n::G_THEIR_PERSON_WORD, rt::pattern(&rt::add(&rt::add(rt::k(K + 61 /* \\b(?:my|our)\\s+( */), &rt::g_checked(n::G__RELATION, "_RELATION")?)?, rt::k(K + 29 /* )\\b */))?, &V::Int(0))?);
    rt::gset(n::G_THEIR_PERSON_THROUGH_ANOTHER, rt::pattern(&rt::add(&rt::add(rt::k(K + 62 /* \\b(?:his|her|their)\\s+( */), &rt::g_checked(n::G__RELATION, "_RELATION")?)?, rt::k(K + 29 /* )\\b */))?, &V::Int(0))?);
    rt::gset(n::G_THEIR_PERSON_WH_LINES, rt::k(K + 63).clone());
    rt::gset(n::G_THEIR_PERSON_FIGURE_LINES, rt::k(K + 64).clone());
    rt::gset(n::G_THEIR_PERSON_LINES, rt::k(K + 65).clone());
    rt::gset(n::G_THEIR_FEELINGS_LINES, rt::k(K + 66).clone());
    rt::gset(n::G_ABOUT_ME_ASKED, rt::pattern(rt::k(K + 67), &V::Int(0))?);
    rt::gset(n::G__PERSON_SUBJECT, rt::k(K + 68).clone());
    rt::gset(n::G__PERSON_OBJECT, rt::k(K + 69).clone());
    rt::gset(n::G__PERSON_FORMS, rt::k(K + 70).clone());
    rt::gset(n::G_THEIR_FEELING_TOWARD_ME, rt::pattern(rt::k(K + 71), &V::Int(0))?);
    rt::gset(n::G_WHY_TOWARD_ME, rt::pattern(rt::k(K + 72), &V::Int(0))?);
    rt::gset(n::G_WHY_WITHDRAWN, rt::pattern(rt::k(K + 73), &V::Int(0))?);
    rt::gset(n::G_SOMEBODY_ELSES_PERSON, rt::pattern(rt::k(K + 74 /* \\b(?:his|her|their)\\s+\\w+ */), &V::Int(0))?);
    rt::gset(n::G_AM_I_TOO_MUCH, rt::pattern(rt::k(K + 75), &V::Int(0))?);
    rt::gset(n::G_A_SUSPICION, rt::pattern(rt::k(K + 76), &V::Int(0))?);
    rt::gset(n::G_NOT_A_FEELING_ASK, rt::pattern(rt::k(K + 77), &V::Int(0))?);
    rt::gset(n::G_THEY_FEEL_ABOUT_ME, rt::k(K + 78).clone());
    rt::gset(n::G_WHY_THEY_DID_THAT, rt::k(K + 79).clone());
    rt::gset(n::G_A_SUSPICION_LINES, rt::k(K + 80).clone());
    rt::gset(n::G__said_person, rt::def(&SIG__said_person, vec![], self::_said_person));
    rt::gset(n::G__a_feeling_toward_me, rt::def(&SIG__a_feeling_toward_me, vec![], self::_a_feeling_toward_me));
    rt::gset(n::G__feeling_subject, rt::def(&SIG__feeling_subject, vec![], self::_feeling_subject));
    rt::gset(n::G__a_fact_about_their_person, rt::def(&SIG__a_fact_about_their_person, vec![], self::_a_fact_about_their_person));
    rt::gset(n::G_answer_for, rt::def(&SIG_answer_for, vec![], self::answer_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
