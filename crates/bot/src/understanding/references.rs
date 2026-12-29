//! Generated from `bot/understanding/references.py` by tools/py2rs.py.
//!
//! What "it", "that", "they" and "there" point at, and whether this line follows the last one.
//!
//! People answer in fragments and lean on the last turn: "How long will it take?", "And if I
//! stuff it?", "Anything cheaper there?". This module reads the previous user line and says what
//! a pronoun most likely means, so a module can answer about the right thing.
//!
//! `resolve()` never guesses when there is nothing to point at: on the first turn every referent
//! is None and `followup` is False.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 523;
const K: u32 = 75511;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 40823;
    pub const G_string: u32 = 40824;
    pub const G_topics: u32 = 40825;
    pub const G_PRONOUNS: u32 = 40826;
    pub const G_FOLLOWUP_STARTS: u32 = 40827;
    pub const G_POINTING_BACK: u32 = 40828;
    pub const G_ASK_OPENERS: u32 = 40829;
    pub const G_WHERE_WORDS: u32 = 40830;
    pub const G_CLAUSE_SUBJECTS: u32 = 40831;
    pub const G_TIME_RE: u32 = 40832;
    pub const G__target: u32 = 40833;
    pub const G__person: u32 = 40834;
    pub const G__place: u32 = 40835;
    pub const G_OWN_THINGS: u32 = 40836;
    pub const G_OWN_PERSONS: u32 = 40837;
    pub const G__moved: u32 = 40838;
    pub const G__has_moved: u32 = 40839;
    pub const G_DETERMINERS: u32 = 40840;
    pub const G_COORDINATORS: u32 = 40841;
    pub const G_POSSESSIVE_PRONOUNS: u32 = 40842;
    pub const G_PRONOUN_WORDS: u32 = 40843;
    pub const G_CLAUSE_STOPS: u32 = 40844;
    pub const G__a_thing_of_its_own: u32 = 40845;
    pub const G__last_noun_phrase: u32 = 40846;
    pub const G__named_before: u32 = 40847;
    pub const G__asks_about: u32 = 40848;
    pub const G_ONE_PERSON: u32 = 40849;
    pub const G_person_is_new: u32 = 40850;
    pub const G__only_the_purpose: u32 = 40851;
    pub const G_PLACEHOLDER_IT: u32 = 40852;
    pub const G_NAMES_A_THING: u32 = 40853;
    pub const G_STANDS_FOR_SOMETHING: u32 = 40854;
    pub const G_LEAVES_SOMETHING_OUT: u32 = 40855;
    pub const G__a_placeholder_it: u32 = 40856;
    pub const G_ANIMALS_IN_HAND: u32 = 40857;
    pub const G_OWN_SUBJECT: u32 = 40858;
    pub const G_WITHOUT_THE_APOSTROPHE: u32 = 40859;
    pub const G_ANIMAL_NAMES: u32 = 40860;
    pub const G__the_breed_in: u32 = 40861;
    pub const G__the_pronouns: u32 = 40862;
    pub const G_THIRD_PERSON: u32 = 40863;
    pub const G_MINE: u32 = 40864;
    pub const G_the_animal_the_chat_is_on: u32 = 40865;
    pub const G_the_animal_in_hand: u32 = 40866;
    pub const G_resolve: u32 = 40867;
}


/// The thing the last user line was about: its short phrase, and what kind of thing it is.
///
/// A pronoun stands for what the line was *about*, not for the last noun in it: after "I'm
/// baking a birthday cake for my son", "it" is the cake, not the son. So things come first,
/// anchored on the first thing the line names, with the thing words next to it joined,
/// because "birthday cake" and "beef stew" are one thing. When the line names nothing, the
/// last resort is the topic it was read as, and `kind` says so: a topic label ("school and
/// study") is not a thing a sentence can be about, so a caller that needs a noun can tell the
/// two apart.
pub fn _target(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_prev_line = a[0].clone();
    let mut v_prev_entities = a[1].clone();
    let mut v_prev_topic = a[2].clone();
    let mut v_things = V::Undef;
    let mut v_words = V::Undef;
    let mut v_at = V::Undef;
    let mut v_later = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_entity = V::Undef;
    v_things = V::list({ let mut l1: Vec<V> = Vec::new();
    for x2 in rt::iter(&v_prev_entities)? {
    let v_entity = x2;
    if !rt::eq_str(&rt::index(&v_entity, rt::k(K + 1 /* type */))?, "thing") { continue; }
    l1.push(v_entity.clone());
    }
l1 });
    if rt::truthy(&v_things) {
        let p3_0 = V::list(vec![rt::index(&rt::index(&v_things, &V::Int(0))?, rt::k(K + 2 /* text */))?]);
        let p3_1 = rt::index(&rt::index(&v_things, &V::Int(0))?, rt::k(K + 3 /* at */))?;
        v_words = p3_0;
        v_at = p3_1;
        'l5: for x4 in rt::iter(&rt::slice(&v_things, &V::Int(1), &V::None, &V::None)?)? {
            v_later = x4;
            if rt::eq(&rt::index(&v_later, rt::k(K + 3 /* at */))?, &rt::add(&v_at, &V::Int(1))?) {
                let _ = rt::method(&v_words, "append", &[rt::index(&v_later, rt::k(K + 2 /* text */))?], &[])?;
                v_at = rt::index(&v_later, rt::k(K + 3 /* at */))?;
            }
        }
        return Ok(V::tuple(vec![rt::lower(&rt::method(rt::k(K + 4 /*   */), "join", &[v_words.clone()], &[])?)?, rt::k(K + 0 /* thing */).clone()]));
    }
    'l7: for x6 in rt::iter(rt::k(K + 5))? {
        v_kind = x6;
        'l9: for x8 in rt::iter(&v_prev_entities)? {
            v_entity = x8;
            if rt::eq(&rt::index(&v_entity, rt::k(K + 1 /* type */))?, &v_kind) {
                return Ok(V::tuple(vec![rt::lower(&rt::index(&v_entity, rt::k(K + 2 /* text */))?)?, v_kind.clone()]));
            }
        }
    }
    if rt::truthy(&v_prev_topic) {
        return Ok(V::tuple(vec![rt::method(&v_prev_topic, "replace", &[rt::k(K + 6 /* - */).clone(), rt::k(K + 4 /*   */).clone()], &[])?, rt::k(K + 7 /* topic */).clone()]));
    }
    return Ok(rt::k(K + 8).clone());
}
static SIG__target: rt::Sig = rt::Sig { name: "_target", params: &["prev_line", "prev_entities", "prev_topic"], positional: 3, vararg: false, kwarg: false };

/// The person the last line was about, for he/she: a proper name first, then the
/// relation ("my daughter"), so "her" points at Mia rather than at the phrase.
pub fn _person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_prev_entities = a[0].clone();
    let mut v_fallback = a[1].clone();
    let mut v_kind = V::Undef;
    let mut v_entity = V::Undef;
    'l11: for x10 in rt::iter(rt::k(K + 9))? {
        v_kind = x10;
        'l13: for x12 in rt::iter(&v_prev_entities)? {
            v_entity = x12;
            if rt::eq(&rt::index(&v_entity, rt::k(K + 1 /* type */))?, &v_kind) {
                return Ok(rt::lower(&rt::index(&v_entity, rt::k(K + 2 /* text */))?)?);
            }
        }
    }
    return Ok(v_fallback.clone());
}
static SIG__person: rt::Sig = rt::Sig { name: "_person", params: &["prev_entities", "fallback"], positional: 2, vararg: false, kwarg: false };

pub fn _place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_prev_entities = a[0].clone();
    let mut v_prev_topic = a[1].clone();
    let mut v_entity = V::Undef;
    'l15: for x14 in rt::iter(&v_prev_entities)? {
        v_entity = x14;
        if rt::eq_str(&rt::index(&v_entity, rt::k(K + 1 /* type */))?, "place") {
            return Ok(rt::lower(&rt::index(&v_entity, rt::k(K + 2 /* text */))?)?);
        }
    }
    return Ok(if rt::eq_str(&v_prev_topic, "geography-and-travel") { rt::method(&v_prev_topic, "replace", &[rt::k(K + 6 /* - */).clone(), rt::k(K + 4 /*   */).clone()], &[])? } else { V::None });
}
static SIG__place: rt::Sig = rt::Sig { name: "_place", params: &["prev_entities", "prev_topic"], positional: 2, vararg: false, kwarg: false };

/// True when this line has left the topic the last turn was about.
pub fn _moved(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_read = a[0].clone();
    let mut v_prev_topic = a[1].clone();
    let mut v_topic = V::Undef;
    v_topic = rt::get(&v_read, rt::k(K + 7 /* topic */))?;
    if (!rt::truthy(&v_topic) || !rt::truthy(&v_prev_topic)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::eq(&v_topic, &v_prev_topic)));
}
static SIG__moved: rt::Sig = rt::Sig { name: "_moved", params: &["read", "prev_topic"], positional: 2, vararg: false, kwarg: false };

/// True when the line's own topic is not the last turn's.
///
/// `resolve()` is called with the line's first reading (`kinds.classify`), which has no
/// `topic` in it, so `_moved(read, prev_topic)` is always False on that path and a thing the
/// line names in front of its pronoun never takes the pronoun back: after "my cat keeps
/// scratching the sofa", "im 3 weeks into a new job and hate it already" read as a follow-up
/// about the sofa and answered with the return-goods card. Reading the line's own topic here
/// (nothing inherited) is what says whether it has left the last turn behind, so `a new job`,
/// `a bike` and `my shed door` can be the subject of their own `it`.
pub fn _has_moved(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_prev_topic = a[1].clone();
    let mut v_own = V::Undef;
    let mut v__ = V::Undef;
    if !rt::truthy(&v_prev_topic) {
        return Ok(V::Bool(false));
    }
    let w16 = crate::understanding::topics::detect_topic(&[v_line.clone(), V::None, crate::understanding::topics::detect_entities(&[v_line.clone(), V::None])?, V::None])?;
    let u16 = rt::unpack(&w16, 2)?;
    v_own = u16[0].clone();
    v__ = u16[1].clone();
    return Ok(V::Bool((rt::truthy(&v_own) && !rt::eq(&v_own, &v_prev_topic))));
}
static SIG__has_moved: rt::Sig = rt::Sig { name: "_has_moved", params: &["line", "prev_topic"], positional: 2, vararg: false, kwarg: false };

/// True when a noun phrase the line opens itself is what the pronoun's clause is about.
///
/// "a bike", "my shed door" and "a new job" start a thing; a bare noun is an argument of
/// the sentence ("will vinegar fix it", "will lime turn it pink"), so it starts nothing. The
/// phrase also has to be joined to the pronoun's clause by a coordinator ("bought a bike and
/// i love it") or be the thing whose own part a possessive names ("my car failed its mot").
pub fn _a_thing_of_its_own(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_at = a[1].clone();
    let mut v_word = a[2].clone();
    let mut v_opened = V::Undef;
    v_opened = self::_last_noun_phrase(&[v_norm.clone(), v_at.clone()])?;
    if rt::is_none(&v_opened) {
        return Ok(V::Bool(false));
    }
    if rt::contains(&rt::g(n::G_POSSESSIVE_PRONOUNS), &v_word)? {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r17 = false;
    'g17: for x18 in rt::iter(&rt::slice(&v_norm, &v_opened, &v_at, &V::None)?)? {
    let v_other = x18;
    if rt::contains(&rt::g(n::G_COORDINATORS), &v_other)? { r17 = true; break 'g17; }
    }
r17 }));
}
static SIG__a_thing_of_its_own: rt::Sig = rt::Sig { name: "_a_thing_of_its_own", params: &["norm", "at", "word"], positional: 3, vararg: false, kwarg: false };

/// Where the last determiner in the words before `at` opens a noun phrase, or None.
pub fn _last_noun_phrase(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_at = a[1].clone();
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    'l20: for x19 in rt::iter(&rt::b(B::range, &[rt::sub(&v_at, &V::Int(2))?, rt::b(B::max, &[V::Int(-1), rt::sub(&v_at, &V::Int(12))?], &[])?, V::Int(-1)], &[])?)? {
        v_index = x19;
        v_word = rt::index(&v_norm, &v_index)?;
        if (rt::contains(&rt::g(n::G_DETERMINERS), &v_word)? && rt::lt(&rt::add(&v_index, &V::Int(1))?, &v_at)?) {
            return Ok(v_index.clone());
        }
        if rt::contains(&rt::g(n::G_PRONOUN_WORDS), &v_word)? {
            return Ok(V::None);
        }
    }
    return Ok(V::None);
}
static SIG__last_noun_phrase: rt::Sig = rt::Sig { name: "_last_noun_phrase", params: &["norm", "at"], positional: 2, vararg: false, kwarg: false };

/// The pronouns of `names` that come after a thing the line names itself.
///
/// "my mum keeps asking when we're having kids and it's doing my head in" names the mum and the
/// kids before its "it", so that "it" is about the mum's nagging, not the chicken cooked a turn
/// earlier. In "how do i stop it chewing the furniture?" the "it" comes first, so it still
/// points back at the puppy.
///
/// `moved` says whether the line has left the topic of the last turn. A thing named in the
/// same conversation is usually an argument of the sentence rather than a new subject -
/// "will vinegar fix it" and "50 pounds to spend on it" name a tool and a price, and their
/// "it" is still the pan and the thing being bought. A person named in front of the pronoun
/// takes it away on its own; a thing has to be a noun phrase of its own ("a new job", "my
/// shed door") in a clause joined to the pronoun's ("and i hate it"), or be the thing whose
/// own part the possessive pronoun names ("my car failed its mot").
pub fn _named_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_names = a[1].clone();
    let mut v_moved = a[2].clone();
    let mut v_norm = V::Undef;
    let mut v_people = V::Undef;
    let mut v_found = V::Undef;
    let mut v_name = V::Undef;
    let mut v_at = V::Undef;
    let mut v_named = V::Undef;
    v_norm = rt::index(&v_line, rt::k(K + 12 /* norm */))?;
    v_people = V::list({ let mut l21: Vec<V> = Vec::new();
    for x22 in rt::iter(&crate::understanding::topics::detect_entities(&[v_line.clone(), V::None])?)? {
    let v_entity = x22;
    if !rt::contains(&rt::g(n::G_OWN_PERSONS), &rt::get(&v_entity, rt::k(K + 1 /* type */))?)? { continue; }
    l21.push(rt::method(&v_entity, "get", &[rt::k(K + 3 /* at */).clone(), V::Int(0)], &[])?);
    }
l21 });
    v_found = V::list(vec![]);
    'l24: for x23 in rt::iter(&v_names)? {
        v_name = x23;
        v_at = 'n25: {         for x26 in rt::iter(&rt::b(B::enumerate, &[v_norm.clone()], &[])?)? {
        let u27 = rt::unpack(&x26, 2)?;
        let v_i = u27[0].clone();
        let v_word = u27[1].clone();
        if !rt::contains(&rt::index(&rt::g(n::G_PRONOUNS), &v_name)?, &v_word)? { continue; }
        break 'n25 v_i.clone();
        }
V::None };
        if rt::is_none(&v_at) {
            continue 'l24;
        }
        if (rt::truthy(&v_at) && rt::contains(&rt::g(n::G_POINTING_BACK), &rt::index(&v_norm, &rt::sub(&v_at, &V::Int(1))?)?)?) {
            continue 'l24;
        }
        if rt::truthy(&self::_asks_about(&[v_line.clone(), V::tuple(vec![v_name.clone()])])?) {
            continue 'l24;
        }
        v_named = V::Bool({ let mut r28 = false;
        'g28: for x29 in rt::iter(&v_people)? {
        let v_spot = x29;
        if rt::lt(&v_spot, &v_at)? { r28 = true; break 'g28; }
        }
r28 });
        if (!rt::truthy(&v_named) && rt::truthy(&v_moved)) {
            v_named = self::_a_thing_of_its_own(&[v_norm.clone(), v_at.clone(), rt::index(&v_norm, &v_at)?])?;
        }
        if !rt::truthy(&v_named) {
            continue 'l24;
        }
        let _ = rt::method(&v_found, "append", &[v_name.clone()], &[])?;
    }
    return Ok(v_found.clone());
}
static SIG__named_before: rt::Sig = rt::Sig { name: "_named_before", params: &["line", "names", "moved"], positional: 3, vararg: false, kwarg: false };

/// True when the clause that holds one of `names` is a question: "will that work".
///
/// A clause that asks is leaning on the last turn whatever it names: "my neighbour uses
/// vinegar, will that work" asks whether the vinegar works *for the ants*, so the answer is
/// still the ants.
pub fn _asks_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_names = a[1].clone();
    let mut v_aliases = V::Undef;
    let mut v_name = V::Undef;
    let mut v_clause = V::Undef;
    v_aliases = rt::b(B::set, &[], &[])?;
    'l31: for x30 in rt::iter(&v_names)? {
        v_name = x30;
        let _ = rt::method(&v_aliases, "update", &[rt::index(&rt::g(n::G_PRONOUNS), &v_name)?], &[])?;
    }
    'l34: for x32 in rt::iter(&{ let o33 = rt::get(&v_line, rt::k(K + 14 /* clauses */))?; if rt::truthy(&o33) { o33 } else { rt::k(K + 13).clone() } })? {
        v_clause = x32;
        if (rt::truthy(&v_clause) && rt::contains(&rt::g(n::G_ASK_OPENERS), &rt::index(&v_clause, &V::Int(0))?)? && rt::meets(&v_aliases, &rt::b(B::set, &[rt::slice(&v_clause, &V::None, &V::Int(3), &V::None)?], &[])?)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__asks_about: rt::Sig = rt::Sig { name: "_asks_about", params: &["line", "names"], positional: 2, vararg: false, kwarg: false };

/// True when the line is about a person no line in the chat has introduced yet.
///
/// "should i text him back" is a question about a person, and after an answer about a knee
/// there is no him anywhere in the chat: nobody has been named, so the person is new. Read as
/// a follow-up ("should i text him back" with "my knee clicks when i climb stairs" in front of
/// it) the knee entry answers it again and the person gets their own question back. The same
/// line after "my landlord wont fix the boiler" is about the landlord the last line named, so
/// it is a follow-up and keeps leaning.
///
/// Kept as a plain question about the words and the last line's people, so a caller can use it
/// as a fence: a line that brings somebody new is a line of its own.
pub fn person_is_new(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_prev_entities = a[1].clone();
    let mut v_people_here = V::Undef;
    v_people_here = V::Bool((rt::truthy(&crate::understanding::topics::person_names(&[v_line.clone()])?) || { let mut r37 = false;
    'g37: for x38 in rt::iter(&crate::understanding::topics::detect_entities(&[v_line.clone(), V::None])?)? {
    let v_entity = x38;
    if rt::eq_str(&rt::get(&v_entity, rt::k(K + 1 /* type */))?, "person") { r37 = true; break 'g37; }
    }
r37 }));
    if (!rt::truthy(&v_people_here) && !rt::meets(&rt::b(B::set, &[{ let o39 = rt::get(&v_line, rt::k(K + 12 /* norm */))?; if rt::truthy(&o39) { o39 } else { rt::k(K + 13).clone() } }], &[])?, &rt::b(B::set, &[rt::g(n::G_ONE_PERSON)], &[])?)?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!{ let mut r40 = false;
    'g40: for x41 in rt::iter(&{ let o42 = v_prev_entities.clone(); if rt::truthy(&o42) { o42 } else { rt::k(K + 13).clone() } })? {
    let v_entity = x41;
    if rt::eq_str(&rt::get(&v_entity, rt::k(K + 1 /* type */))?, "person") { r40 = true; break 'g40; }
    }
r40 }));
}
static SIG_person_is_new: rt::Sig = rt::Sig { name: "person_is_new", params: &["line", "prev_entities"], positional: 2, vararg: false, kwarg: false };

/// True for a line that is only a purpose clause: "to cycle to work".
///
/// Nobody opens a conversation with "to cycle to work". It is the rest of the last turn's plan
/// ("i want to get fit"), so the line goes on with what was being talked about - and read as a
/// greeting it was answered as if the person had just said hello ("Got it - to cycle to work").
/// The infinitive is the whole line: a clause with its own subject after it ("to be honest it
/// hurts") is the speaker's own sentence, and only what "it" is comes from the last turn.
pub fn _only_the_purpose(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_norm = V::Undef;
    v_norm = rt::index(&v_line, rt::k(K + 12 /* norm */))?;
    if (rt::lt(&V::int(rt::len(&v_norm)?), &V::Int(2))? || !rt::eq_str(&rt::index(&v_norm, &V::Int(0))?, "to")) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::meets(&rt::b(B::set, &[rt::slice(&v_norm, &V::Int(1), &V::None, &V::None)?], &[])?, &rt::g(n::G_CLAUSE_SUBJECTS))?));
}
static SIG__only_the_purpose: rt::Sig = rt::Sig { name: "_only_the_purpose", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True for "is it <test> to <verb> ..." where the clause names nothing of its own.
///
/// The whole line is the test, so a caller can use it as a fence: a line that brings a
/// placeholder is a line of its own and the last turn's thing is not what it is about.
pub fn _a_placeholder_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_frame = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_tail = V::Undef;
    v_said = rt::method(rt::k(K + 4 /*   */), "join", &[rt::index(&v_line, rt::k(K + 12 /* norm */))?], &[])?;
    v_frame = rt::method(&rt::g(n::G_PLACEHOLDER_IT), "match", &[v_said.clone()], &[])?;
    if !rt::truthy(&v_frame) {
        return Ok(V::Bool(false));
    }
    v_rest = rt::slice(&v_said, &rt::method(&v_frame, "end", &[], &[])?, &V::None, &V::None)?;
    if rt::truthy(&rt::method(&rt::g(n::G_NAMES_A_THING), "search", &[v_rest.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::meets(&rt::b(B::set, &[rt::split(&v_rest)?], &[])?, &rt::g(n::G_STANDS_FOR_SOMETHING))? {
        return Ok(V::Bool(false));
    }
    v_tail = rt::slice(&rt::split(&v_rest)?, &V::Int(-1), &V::None, &V::None)?;
    return Ok(V::Bool(!(rt::truthy(&v_tail) && rt::contains(&rt::g(n::G_LEAVES_SOMETHING_OUT), &rt::index(&v_tail, &V::Int(0))?)?)));
}
static SIG__a_placeholder_it: rt::Sig = rt::Sig { name: "_a_placeholder_it", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The animal a breed word in the line names, or "" when the line names none.
///
/// "we got a rescue greyhound on saturday" and then "she wont eat in the day" is a question
/// about the dog: the breed is the only animal word in the thread, and the pronouns a person
/// uses for a dog are the same ones they use for a cat. The table of breeds and the frames that
/// make one an animal (not a bus, not a race) is `breeds.py`'s, so this asks it rather than
/// keeping a second list of dog names here.
pub fn _the_breed_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_whole = V::Undef;
    let mut v_said = V::Undef;
    let mut v_filled = V::Undef;
    let mut v_index = V::Undef;
    let mut v_piece = V::Undef;
    let _ = rt::import_from(crate::understanding::breeds::ID, "BREED_KIND")?;
    let _ = rt::import_from(crate::understanding::breeds::ID, "the_animal_a_breed_is")?;
    v_whole = rt::lower(&rt::strip(&rt::str(&{ let o43 = v_text.clone(); if rt::truthy(&o43) { o43 } else { rt::k(K + 17 /*  */).clone() } }))?)?;
    if rt::truthy(&rt::get(&rt::g(crate::understanding::breeds::n::G_BREED_KIND), &v_whole)?) {
        return Ok(rt::index(&rt::g(crate::understanding::breeds::n::G_BREED_KIND), &v_whole)?);
    }
    v_said = rt::b(B::re_findall, &[rt::k(K + 18 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o44 = v_text.clone(); if rt::truthy(&o44) { o44 } else { rt::k(K + 17 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(rt::k(K + 17 /*  */).clone());
    }
    v_filled = crate::understanding::breeds::the_animal_a_breed_is(&[rt::b(B::list, &[v_said.clone()], &[])?])?;
    if (!rt::isa(&v_filled, &[B::list]) || rt::le(&V::int(rt::len(&v_filled)?), &V::int(rt::len(&v_said)?))?) {
        return Ok(rt::k(K + 17 /*  */).clone());
    }
    v_index = V::Int(0);
    'l46: for x45 in rt::iter(&v_filled)? {
        v_piece = x45;
        if (rt::lt(&v_index, &V::int(rt::len(&v_said)?))? && rt::eq(&v_piece, &rt::index(&v_said, &v_index)?)) {
            let z47 = V::Int(1);
            rt::iadd(&mut v_index, &z47)?;
            continue 'l46;
        }
        return Ok(rt::lower(&rt::str(&v_piece))?);
    }
    return Ok(rt::k(K + 17 /*  */).clone());
}
static SIG__the_breed_in: rt::Sig = rt::Sig { name: "_the_breed_in", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn _the_pronouns(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_name = a[0].clone();
    return Ok(rt::bit_or(&rt::b(B::frozenset, &[rt::index(&rt::g(n::G_PRONOUNS), &v_name)?], &[])?, &rt::b(B::frozenset, &[rt::method(&rt::g(n::G_WITHOUT_THE_APOSTROPHE), "get", &[v_name.clone(), rt::k(K + 13).clone()], &[])?], &[])?)?);
}
static SIG__the_pronouns: rt::Sig = rt::Sig { name: "_the_pronouns", params: &["name"], positional: 1, vararg: false, kwarg: false };

/// The animal the line before had in hand, when this line only points at it.
///
/// A pronoun in this line has to point at something, and a line that names no animal of its own
/// is pointing at the one the chat has been about. A line that makes the speaker its subject
/// ("i've got a headache too") or that names another animal keeps what it says.
pub fn the_animal_the_chat_is_on(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_last_read = a[1].clone();
    let mut v_animal = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_word = V::Undef;
    if !rt::isa(&v_last_read, &[B::dict]) {
        return Ok(rt::k(K + 17 /*  */).clone());
    }
    v_animal = rt::lower(&rt::str(&{ let o48 = rt::get(&v_last_read, rt::k(K + 19 /* animal_in_hand */))?; if rt::truthy(&o48) { o48 } else { rt::k(K + 17 /*  */).clone() } }))?;
    if !rt::truthy(&v_animal) {
        return Ok(rt::k(K + 17 /*  */).clone());
    }
    v_bare = rt::b(B::set, &[], &[])?;
    'l51: for x49 in rt::iter(&{ let o50 = v_words.clone(); if rt::truthy(&o50) { o50 } else { rt::k(K + 13).clone() } })? {
        v_word = x49;
        let _ = rt::method(&v_bare, "add", &[rt::index(&rt::method(&rt::method(&rt::lower(&rt::str(&v_word))?, "strip", &[rt::add(&rt::k(K + 20 /* !\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~ */).clone(), rt::k(K + 21 /* ’ */))?], &[])?, "split", &[rt::k(K + 22 /* ' */).clone()], &[])?, &V::Int(0))?], &[])?;
    }
    if (rt::meets(&v_bare, &rt::g(n::G_ANIMAL_NAMES))? || rt::meets(&v_bare, &rt::g(n::G_MINE))?) {
        return Ok(rt::k(K + 17 /*  */).clone());
    }
    if !rt::meets(&v_bare, &rt::g(n::G_THIRD_PERSON))? {
        return Ok(rt::k(K + 17 /*  */).clone());
    }
    return Ok(v_animal.clone());
}
static SIG_the_animal_the_chat_is_on: rt::Sig = rt::Sig { name: "the_animal_the_chat_is_on", params: &["words", "last_read"], positional: 2, vararg: false, kwarg: false };

/// The animal a follow-up only points at, or "" when the line is about something else.
///
/// Only for a line whose subject is the pronoun: a line that says nothing of its own about which
/// animal ("she's been drinking a lot more water") cannot be answered by any entry keyed on a cat
/// or a dog. A line with a subject of its own keeps it, and so does one that already names an
/// animal.
pub fn the_animal_in_hand(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_ref = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_bare = V::Undef;
    let mut v_word = V::Undef;
    let mut v_name = V::Undef;
    let mut v_said = V::Undef;
    let mut v_animal = V::Undef;
    let mut v_breed = V::Undef;
    if (!rt::isa(&v_ref, &[B::dict]) || !rt::truthy(&rt::get(&v_ref, rt::k(K + 23 /* followup */))?)) {
        return Ok(rt::k(K + 17 /*  */).clone());
    }
    v_bare = rt::b(B::set, &[], &[])?;
    'l54: for x52 in rt::iter(&{ let o53 = v_words.clone(); if rt::truthy(&o53) { o53 } else { rt::k(K + 13).clone() } })? {
        v_word = x52;
        let _ = rt::method(&v_bare, "add", &[rt::index(&rt::method(&rt::method(&rt::lower(&rt::str(&v_word))?, "strip", &[rt::add(&rt::k(K + 20 /* !\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~ */).clone(), rt::k(K + 21 /* ’ */))?], &[])?, "split", &[rt::k(K + 22 /* ' */).clone()], &[])?, &V::Int(0))?], &[])?;
    }
    if (rt::meets(&v_bare, &rt::g(n::G_OWN_SUBJECT))? || rt::meets(&v_bare, &rt::g(n::G_ANIMAL_NAMES))?) {
        return Ok(rt::k(K + 17 /*  */).clone());
    }
    'l56: for x55 in rt::iter(&rt::g(n::G_PRONOUNS))? {
        v_name = x55;
        if !rt::meets(&v_bare, &self::_the_pronouns(&[v_name.clone()])?)? {
            continue 'l56;
        }
        v_said = rt::str(&{ let o57 = rt::get(&v_ref, &v_name)?; if rt::truthy(&o57) { o57 } else { rt::k(K + 17 /*  */).clone() } });
        v_animal = rt::method(&rt::g(n::G_ANIMALS_IN_HAND), "search", &[v_said.clone()], &[])?;
        if rt::truthy(&v_animal) {
            return Ok(rt::lower(&rt::method(&v_animal, "group", &[V::Int(0)], &[])?)?);
        }
        v_breed = self::_the_breed_in(&[v_said.clone()])?;
        if rt::truthy(&v_breed) {
            return Ok(v_breed.clone());
        }
    }
    return Ok(rt::k(K + 17 /*  */).clone());
}
static SIG_the_animal_in_hand: rt::Sig = rt::Sig { name: "the_animal_in_hand", params: &["ref", "words"], positional: 2, vararg: false, kwarg: false };

/// {"it", "that", "they", "there", "followup"} for the current line.
pub fn resolve(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_read = a[1].clone();
    let mut v_prev_line = a[2].clone();
    let mut v_prev_entities = a[3].clone();
    let mut v_prev_topic = a[4].clone();
    let mut v_words = V::Undef;
    let mut v_used = V::Undef;
    let mut v_ref = V::Undef;
    let mut v_target = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_person = V::Undef;
    let mut v_reference = V::Undef;
    let mut v_placeholder = V::Undef;
    let mut v_starts = V::Undef;
    let mut v_opens_like_followup = V::Undef;
    let mut v_asks_without_topic = V::Undef;
    let mut v_short = V::Undef;
    let mut v_adds_topic = V::Undef;
    let mut v_named_first = V::Undef;
    let mut v_name = V::Undef;
    let mut v_pointed_back = V::Undef;
    v_prev_entities = { let o58 = v_prev_entities.clone(); if rt::truthy(&o58) { o58 } else { V::list(vec![]) } };
    v_words = rt::b(B::set, &[rt::index(&v_line, rt::k(K + 12 /* norm */))?], &[])?;
    v_used = { let mut d59 = rt::Dict::default();
    for x60 in rt::iter(&rt::method(&rt::g(n::G_PRONOUNS), "items", &[], &[])?)? {
    let u61 = rt::unpack(&x60, 2)?;
    let v_name = u61[0].clone();
    let v_aliases = u61[1].clone();
    let (a59, b59) = (v_name.clone(), 'n62: {     for x63 in rt::iter(&v_aliases)? {
    let v_p = x63;
    if !rt::contains(&v_words, &v_p)? { continue; }
    break 'n62 v_p.clone();
    }
V::None });
    rt::dict_put(&mut d59, a59, b59)?;
    }
V::dict(d59) };
    v_ref = { let mut d64 = rt::Dict::default();
rt::dict_put(&mut d64, rt::k(K + 24 /* it */).clone(), V::None)?;
rt::dict_put(&mut d64, rt::k(K + 25 /* that */).clone(), V::None)?;
rt::dict_put(&mut d64, rt::k(K + 26 /* they */).clone(), V::None)?;
rt::dict_put(&mut d64, rt::k(K + 27 /* there */).clone(), V::None)?;
rt::dict_put(&mut d64, rt::k(K + 28 /* he */).clone(), V::None)?;
rt::dict_put(&mut d64, rt::k(K + 29 /* she */).clone(), V::None)?;
rt::dict_put(&mut d64, rt::k(K + 30 /* kind */).clone(), V::None)?;
rt::dict_put(&mut d64, rt::k(K + 23 /* followup */).clone(), V::Bool(false))?;
V::dict(d64) };
    if rt::is_none(&v_prev_line) {
        return Ok(v_ref.clone());
    }
    let w65 = self::_target(&[v_prev_line.clone(), v_prev_entities.clone(), v_prev_topic.clone()])?;
    let u65 = rt::unpack(&w65, 2)?;
    v_target = u65[0].clone();
    v_kind = u65[1].clone();
    v_person = self::_person(&[v_prev_entities.clone(), v_target.clone()])?;
    v_reference = V::Bool((rt::truthy(&rt::index(&v_used, rt::k(K + 24 /* it */))?) || rt::truthy(&rt::index(&v_used, rt::k(K + 25 /* that */))?) || rt::truthy(&rt::index(&v_used, rt::k(K + 26 /* they */))?) || rt::truthy(&rt::index(&v_used, rt::k(K + 27 /* there */))?) || rt::truthy(&rt::index(&v_used, rt::k(K + 28 /* he */))?) || rt::truthy(&rt::index(&v_used, rt::k(K + 29 /* she */))?)));
    v_placeholder = self::_a_placeholder_it(&[v_line.clone()])?;
    v_starts = rt::method(rt::k(K + 4 /*   */), "join", &[rt::slice(&rt::index(&v_line, rt::k(K + 12 /* norm */))?, &V::None, &V::Int(4), &V::None)?], &[])?;
    v_opens_like_followup = { let o66 = V::Bool({ let mut r67 = false;
    'g67: for x68 in rt::iter(&rt::g(n::G_FOLLOWUP_STARTS))? {
    let v_phrase = x68;
    if (rt::eq(&v_starts, &v_phrase) || rt::truthy(&rt::method(&v_starts, "startswith", &[rt::add(&v_phrase, rt::k(K + 4 /*   */))?], &[])?)) { r67 = true; break 'g67; }
    }
r67 }); if rt::truthy(&o66) { o66 } else { self::_only_the_purpose(&[v_line.clone()])? } };
    if (rt::truthy(&v_placeholder) && !(rt::truthy(&rt::index(&v_used, rt::k(K + 25 /* that */))?) || rt::truthy(&rt::index(&v_used, rt::k(K + 26 /* they */))?) || rt::truthy(&rt::index(&v_used, rt::k(K + 27 /* there */))?) || rt::truthy(&rt::index(&v_used, rt::k(K + 28 /* he */))?) || rt::truthy(&rt::index(&v_used, rt::k(K + 29 /* she */))?))) {
        v_opens_like_followup = V::Bool(false);
        v_asks_without_topic = V::Bool(false);
    }
    v_short = V::Bool((rt::le(&V::int(rt::len(&rt::index(&v_line, rt::k(K + 12 /* norm */))?)?), &V::Int(3))? && !rt::contains(rt::k(K + 31), &rt::index(&v_read, rt::k(K + 30 /* kind */))?)?));
    v_adds_topic = V::Bool(!rt::is_none(&crate::understanding::topics::subject_topic(&[v_line.clone(), crate::understanding::topics::detect_entities(&[v_line.clone(), V::None])?])?));
    v_asks_without_topic = V::Bool((rt::eq_str(&rt::index(&v_read, rt::k(K + 30 /* kind */))?, "question") && !rt::truthy(&v_adds_topic)));
    let w69 = v_kind.clone();
    rt::set_index(&v_ref, rt::k(K + 30 /* kind */), w69)?;
    if (rt::truthy(&v_reference) && rt::truthy(&v_placeholder) && !(rt::truthy(&rt::index(&v_used, rt::k(K + 25 /* that */))?) || rt::truthy(&rt::index(&v_used, rt::k(K + 26 /* they */))?) || rt::truthy(&rt::index(&v_used, rt::k(K + 27 /* there */))?) || rt::truthy(&rt::index(&v_used, rt::k(K + 28 /* he */))?) || rt::truthy(&rt::index(&v_used, rt::k(K + 29 /* she */))?))) {
        v_reference = V::Bool(false);
    }
    if rt::truthy(&v_reference) {
        let w70 = v_target.clone();
        rt::set_index(&v_ref, rt::k(K + 24 /* it */), w70)?;
        let w71 = v_target.clone();
        rt::set_index(&v_ref, rt::k(K + 25 /* that */), w71)?;
        let w72 = v_target.clone();
        rt::set_index(&v_ref, rt::k(K + 26 /* they */), w72)?;
        let w73 = v_person.clone();
        rt::set_index(&v_ref, rt::k(K + 28 /* he */), w73)?;
        let w74 = v_person.clone();
        rt::set_index(&v_ref, rt::k(K + 29 /* she */), w74)?;
    }
    let w75 = self::_place(&[v_prev_entities.clone(), v_prev_topic.clone()])?;
    rt::set_index(&v_ref, rt::k(K + 27 /* there */), w75)?;
    let w76 = V::Bool((rt::truthy(&v_reference) || rt::truthy(&v_opens_like_followup) || rt::truthy(&v_short) || rt::truthy(&v_asks_without_topic)));
    rt::set_index(&v_ref, rt::k(K + 23 /* followup */), w76)?;
    v_named_first = self::_named_before(&[v_line.clone(), rt::k(K + 33).clone(), { let o77 = self::_moved(&[v_read.clone(), v_prev_topic.clone()])?; if rt::truthy(&o77) { o77 } else { self::_has_moved(&[v_line.clone(), v_prev_topic.clone()])? } }])?;
    'l79: for x78 in rt::iter(&v_named_first)? {
        v_name = x78;
        let w80 = V::None;
        rt::set_index(&v_ref, &v_name, w80)?;
        if rt::contains(rt::k(K + 34), &v_name)? {
            let q81 = V::None;
            let w82 = q81.clone();
            rt::set_index(&v_ref, rt::k(K + 28 /* he */), w82)?;
            let w83 = q81.clone();
            rt::set_index(&v_ref, rt::k(K + 29 /* she */), w83)?;
        }
    }
    v_pointed_back = V::list({ let mut l84: Vec<V> = Vec::new();
    for x85 in rt::iter(rt::k(K + 33))? {
    let v_name = x85;
    if !rt::truthy(&rt::index(&v_used, &v_name)?) { continue; }
    l84.push(v_name.clone());
    }
l84 });
    if (rt::truthy(&v_pointed_back) && rt::eq(&rt::b(B::set, &[v_pointed_back.clone()], &[])?, &rt::b(B::set, &[v_named_first.clone()], &[])?) && !(rt::truthy(&rt::index(&v_used, rt::k(K + 28 /* he */))?) || rt::truthy(&rt::index(&v_used, rt::k(K + 29 /* she */))?))) {
        let w86 = V::Bool((rt::truthy(&v_opens_like_followup) || rt::truthy(&v_short) || rt::truthy(&v_asks_without_topic)));
        rt::set_index(&v_ref, rt::k(K + 23 /* followup */), w86)?;
    }
    return Ok(v_ref.clone());
}
static SIG_resolve: rt::Sig = rt::Sig { name: "resolve", params: &["line", "read", "prev_line", "prev_entities", "prev_topic"], positional: 5, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_topics, rt::import_from(crate::understanding::ID, "topics")?);
    rt::gset(n::G_PRONOUNS, rt::k(K + 35).clone());
    rt::gset(n::G_FOLLOWUP_STARTS, rt::k(K + 36).clone());
    rt::gset(n::G_POINTING_BACK, rt::b(B::frozenset, &[rt::split(rt::k(K + 37))?], &[])?);
    rt::gset(n::G_ASK_OPENERS, rt::b(B::frozenset, &[rt::split(rt::k(K + 38 /* will would shall should can could do does did may might must */))?], &[])?);
    rt::gset(n::G_WHERE_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 39 /* there where place city area town country */))?], &[])?);
    rt::gset(n::G_CLAUSE_SUBJECTS, rt::b(B::frozenset, &[rt::split(rt::k(K + 40 /* i you we they he she it there its im ive dont cant thats */))?], &[])?);
    rt::gset(n::G_TIME_RE, rt::pattern(rt::k(K + 41 /* ^(and|also|but|so)\\b */), &V::Int(0))?);
    rt::gset(n::G__target, rt::def(&SIG__target, vec![], self::_target));
    rt::gset(n::G__person, rt::def(&SIG__person, vec![], self::_person));
    rt::gset(n::G__place, rt::def(&SIG__place, vec![], self::_place));
    rt::gset(n::G_OWN_THINGS, rt::k(K + 42).clone());
    rt::gset(n::G_OWN_PERSONS, rt::k(K + 43).clone());
    rt::gset(n::G__moved, rt::def(&SIG__moved, vec![], self::_moved));
    rt::gset(n::G__has_moved, rt::def(&SIG__has_moved, vec![], self::_has_moved));
    rt::gset(n::G_DETERMINERS, rt::b(B::frozenset, &[rt::split(rt::k(K + 44))?], &[])?);
    rt::gset(n::G_COORDINATORS, rt::b(B::frozenset, &[rt::split(rt::k(K + 45 /* and but so then */))?], &[])?);
    rt::gset(n::G_POSSESSIVE_PRONOUNS, rt::b(B::frozenset, &[rt::split(rt::k(K + 46 /* its their */))?], &[])?);
    rt::gset(n::G_PRONOUN_WORDS, rt::freeze({ let mut t87 = rt::Set::default();
    for x88 in rt::iter(&rt::method(&rt::g_checked(n::G_PRONOUNS, "PRONOUNS")?, "values", &[], &[])?)? {
    let v_forms = x88;
    for x89 in rt::iter(&v_forms)? {
    let v_word = x89;
    let y87 = v_word.clone();
    rt::set_put(&mut t87, y87)?;
    }
    }
t87 }));
    rt::gset(n::G_CLAUSE_STOPS, rt::b(B::frozenset, &[rt::split(rt::k(K + 47))?], &[])?);
    rt::gset(n::G__a_thing_of_its_own, rt::def(&SIG__a_thing_of_its_own, vec![], self::_a_thing_of_its_own));
    rt::gset(n::G__last_noun_phrase, rt::def(&SIG__last_noun_phrase, vec![], self::_last_noun_phrase));
    rt::gset(n::G__named_before, rt::def(&SIG__named_before, vec![V::Undef, V::Undef, V::Bool(true)], self::_named_before));
    rt::gset(n::G__asks_about, rt::def(&SIG__asks_about, vec![], self::_asks_about));
    rt::gset(n::G_ONE_PERSON, rt::k(K + 48).clone());
    rt::gset(n::G_person_is_new, rt::def(&SIG_person_is_new, vec![], self::person_is_new));
    rt::gset(n::G__only_the_purpose, rt::def(&SIG__only_the_purpose, vec![], self::_only_the_purpose));
    rt::gset(n::G_PLACEHOLDER_IT, rt::pattern(rt::k(K + 49), &V::Int(0))?);
    rt::gset(n::G_NAMES_A_THING, rt::pattern(rt::k(K + 50), &V::Int(2))?);
    rt::gset(n::G_STANDS_FOR_SOMETHING, rt::b(B::frozenset, &[rt::split(rt::k(K + 51))?], &[])?);
    rt::gset(n::G_LEAVES_SOMETHING_OUT, rt::b(B::frozenset, &[rt::split(rt::k(K + 52))?], &[])?);
    rt::gset(n::G__a_placeholder_it, rt::def(&SIG__a_placeholder_it, vec![], self::_a_placeholder_it));
    rt::gset(n::G_ANIMALS_IN_HAND, rt::pattern(rt::k(K + 53), &V::Int(2))?);
    rt::gset(n::G_OWN_SUBJECT, rt::b(B::frozenset, &[rt::split(rt::k(K + 54 /* i im ive id ill we weve wed */))?], &[])?);
    rt::gset(n::G_WITHOUT_THE_APOSTROPHE, rt::k(K + 55).clone());
    rt::gset(n::G_ANIMAL_NAMES, rt::b(B::frozenset, &[rt::split(rt::k(K + 56 /* dog dogs puppy puppies cat cats kitten kittens */))?], &[])?);
    rt::gset(n::G__the_breed_in, rt::def(&SIG__the_breed_in, vec![], self::_the_breed_in));
    rt::gset(n::G__the_pronouns, rt::def(&SIG__the_pronouns, vec![], self::_the_pronouns));
    rt::gset(n::G_THIRD_PERSON, rt::freeze({ let mut t90 = rt::Set::default();
    for x91 in rt::iter(&rt::g_checked(n::G_PRONOUNS, "PRONOUNS")?)? {
    let v_name = x91;
    for x92 in rt::iter(&rt::index(&rt::g_checked(n::G_PRONOUNS, "PRONOUNS")?, &v_name)?)? {
    let v_word = x92;
    let y90 = v_word.clone();
    rt::set_put(&mut t90, y90)?;
    }
    }
t90 }));
    rt::gset(n::G_MINE, rt::b(B::frozenset, &[rt::split(rt::k(K + 57 /* my mine our ours */))?], &[])?);
    rt::gset(n::G_the_animal_the_chat_is_on, rt::def(&SIG_the_animal_the_chat_is_on, vec![], self::the_animal_the_chat_is_on));
    rt::gset(n::G_the_animal_in_hand, rt::def(&SIG_the_animal_in_hand, vec![], self::the_animal_in_hand));
    rt::gset(n::G_resolve, rt::def(&SIG_resolve, vec![V::Undef, V::Undef, V::None, V::None, V::None], self::resolve));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
