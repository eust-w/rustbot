//! Generated from `bot/compose/onsubject.py` by tools/py2rs.py.
//!
//! A short follow-up with the subject left in the chat gets the subject named, not a search.
//!
//! The decks are full of lines like "can he do that", "do i need an adapter there", "how long will
//! that take to clear", and every one of them reached the same honest hedge: "That's beyond what I
//! know well, sorry. Searching for it will turn up better sources than I can offer". The sentence is
//! true and it is the worst reply in the bot here, because the person has just told the bot what they
//! are talking about and the bot answers as if it had not been listening. A friend says the thing
//! back - "The rent, then" - and then says who does know: the tenancy team, the vet, the garage, the
//! operator's own site.
//!
//! So this reads a follow-up that names nothing itself (short, no wh-word of its own subject, a
//! pronoun or a "that" for the thing), finds the word the chat is on from what the person said on the
//! earlier turns, and answers with that word and the one place that settles it. It is a hedge still -
//! the bot does not know the answer and says so - but it is a hedge that shows it followed the chat
//! and tells the person where to go, which is what STYLE.md asks for when the bot cannot know.
//!
//! Nothing here is a fact about the world: the routes are places and people that exist for that kind
//! of question (a pharmacist, ACAS, the DVLA's own page), never a number, an hour or a rule.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 68;
const K: u32 = 6346;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 7991;
    pub const G_A_ASK_OPENER: u32 = 7992;
    pub const G_A_BACK_REFERENCE: u32 = 7993;
    pub const G_A_SUBJECT_WORD_LIMIT: u32 = 7994;
    pub const G_A_EMPTY_ASK_WORDS: u32 = 7995;
    pub const G_A_EMPTY_ASK_LENGTH: u32 = 7996;
    pub const G_A_EMPTY_ASK_OPENER: u32 = 7997;
    pub const G_A_POINTER_ASK: u32 = 7998;
    pub const G_A_HELP_ASK: u32 = 7999;
    pub const G_A_RECALL_ASK: u32 = 8000;
    pub const G_A_COMPARISON_ASK: u32 = 8001;
    pub const G_A_COOKING_TIME_ASK: u32 = 8002;
    pub const G_A_FOOD_PRONOUN: u32 = 8003;
    pub const G_A_ROASTING_WORD: u32 = 8004;
    pub const G_A_BOILING_WORD: u32 = 8005;
    pub const G_A_OTHER_METHOD: u32 = 8006;
    pub const G_A_NAMED_FOOD: u32 = 8007;
    pub const G_COOKING_TIME_SHAPES: u32 = 8008;
    pub const G_A_COOKING_ASK: u32 = 8009;
    pub const G_A_LOST_THING: u32 = 8010;
    pub const G_A_MACHINE_CUE: u32 = 8011;
    pub const G_A_A_QUESTION_ASK: u32 = 8012;
    pub const G_A_JUDGEMENT_ASK: u32 = 8013;
    pub const G_A_JUDGEMENT_OF_AMOUNT: u32 = 8014;
    pub const G_AMOUNT_KINDS: u32 = 8015;
    pub const G_MACHINE_BEFORE_MACHINE_KINDS: u32 = 8016;
    pub const G_A_WORDS_ASK: u32 = 8017;
    pub const G_A_NAMING_ASK: u32 = 8018;
    pub const G_A_PLACE_WORD: u32 = 8019;
    pub const G_A_DETERMINER: u32 = 8020;
    pub const G_A_PLACE_PREP: u32 = 8021;
    pub const G_A_EXPLANATION: u32 = 8022;
    pub const G_A_NEEDS_A_NEIGHBOUR: u32 = 8023;
    pub const G_A_SHOWN_AS: u32 = 8024;
    pub const G_A_ITS_OWN_SUBJECT: u32 = 8025;
    pub const G_A_DVLA_WORD: u32 = 8026;
    pub const G_WHO_CAR_GARAGE: u32 = 8027;
    pub const G_A_LIGHT_KEY: u32 = 8028;
    pub const G_STOP: u32 = 8029;
    pub const G_KINDS: u32 = 8030;
    pub const G_PLACES: u32 = 8031;
    pub const G_A_PASSPORT_WORD: u32 = 8032;
    pub const G_WHO_PASSPORT: u32 = 8033;
    pub const G_A_THING_VERB_ASK: u32 = 8034;
    pub const G_WHO: u32 = 8035;
    pub const G_SHAPES: u32 = 8036;
    pub const G_A_OPEN_ASK: u32 = 8037;
    pub const G_A_KNOWS_IT: u32 = 8038;
    pub const G_A_WORD: u32 = 8039;
    pub const G_A_TURNS_ON: u32 = 8040;
    pub const G__words: u32 = 8041;
    pub const G__bare_follow_up: u32 = 8042;
    pub const G__stem: u32 = 8043;
    pub const G__only_a_place: u32 = 8044;
    pub const G__beside: u32 = 8045;
    pub const G__named: u32 = 8046;
    pub const G__the_subject: u32 = 8047;
    pub const G__already_the_who: u32 = 8048;
    pub const G__beside_the_who: u32 = 8049;
    pub const G__shape: u32 = 8050;
    pub const G__content: u32 = 8051;
    pub const G__already_said: u32 = 8052;
    pub const G__one_sentence: u32 = 8053;
    pub const G__cap: u32 = 8054;
    pub const G_A_THERE: u32 = 8055;
    pub const G_A_NOT_A_PLACE: u32 = 8056;
    pub const G_A_NAMED_PLACE: u32 = 8057;
    pub const G_A_REPEAT_LEAD: u32 = 8058;
    pub const G_A_EXISTENTIAL_THERE: u32 = 8059;
    pub const G__the_place: u32 = 8060;
    pub const G__the_answer_about_the_place: u32 = 8061;
    pub const G__what_it_knows: u32 = 8062;
    pub const G__the_line_before: u32 = 8063;
    pub const G_place_pool: u32 = 8064;
    pub const G__food_above: u32 = 8065;
    pub const G_pool: u32 = 8066;
}


pub fn _words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    return Ok(rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o1 = v_line.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?);
}
static SIG__words: rt::Sig = rt::Sig { name: "_words", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The line when it is a short ask about something said earlier, else None.
pub fn _bare_follow_up(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_subject = V::Undef;
    v_text = rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o2 = v_clean.clone(); if rt::truthy(&o2) { o2 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_text) || rt::gt(&V::int(rt::len(&self::_words(&[v_text.clone()])?)?), &V::Int(8))?) {
        return Ok(V::None);
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G_A_ASK_OPENER), "match", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::method(&v_text, "rstrip", &[], &[])?, "endswith", &[rt::k(K + 3 /* ? */).clone()], &[])?)) {
        return Ok(V::None);
    }
    v_subject = V::list({ let mut l3: Vec<V> = Vec::new();
    for x4 in rt::iter(&self::_words(&[v_text.clone()])?)? {
    let v_w = x4;
    if !(!rt::contains(&rt::g(n::G_STOP), &v_w)? && rt::gt(&V::int(rt::len(&v_w)?), &V::Int(2))?) { continue; }
    l3.push(v_w.clone());
    }
l3 });
    if rt::gt(&V::int(rt::len(&v_subject)?), &rt::g(n::G_A_SUBJECT_WORD_LIMIT))? {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_A_BACK_REFERENCE), "search", &[v_text.clone()], &[])?) {
        if (rt::gt(&V::int(rt::len(&v_subject)?), &rt::g(n::G_A_EMPTY_ASK_WORDS))? || rt::gt(&V::int(rt::len(&self::_words(&[v_text.clone()])?)?), &rt::g(n::G_A_EMPTY_ASK_LENGTH))? || !rt::truthy(&rt::method(&rt::g(n::G_A_EMPTY_ASK_OPENER), "match", &[v_text.clone()], &[])?)) {
            return Ok(V::None);
        }
    }
    return Ok(v_text.clone());
}
static SIG__bare_follow_up: rt::Sig = rt::Sig { name: "_bare_follow_up", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The part of a word that stays the same when it is inflected.
///
/// A KINDS key and a word in the line have to meet by stem or "sack" misses "sacked", which is
/// the shape that sent a person to a garage: "the car passed its mot" / "can they sack me now"
/// answered "The mot, then ... the DVLA's own page has the rule". So the key "sacked" and the
/// word "sack" are the same word here, and so are "tyre"/"tyres", "bug"/"bugs".
pub fn _stem(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_suffix = V::Undef;
    v_word = rt::method(&rt::lower(&rt::str(&{ let o5 = v_word.clone(); if rt::truthy(&o5) { o5 } else { rt::k(K + 1 /*  */).clone() } }))?, "strip", &[rt::k(K + 4 /* ' */).clone()], &[])?;
    'l7: for x6 in rt::iter(rt::k(K + 5))? {
        v_suffix = x6;
        if (rt::gt(&V::int(rt::len(&v_word)?), &rt::add(&V::int(rt::len(&v_suffix)?), &V::Int(2))?)? && rt::truthy(&rt::method(&v_word, "endswith", &[v_suffix.clone()], &[])?)) {
            v_word = rt::slice(&v_word, &V::None, &rt::neg(&V::int(rt::len(&v_suffix)?))?, &V::None)?;
            break 'l7;
        }
    }
    if (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(3))? && rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 6 /* e */).clone()], &[])?)) {
        v_word = rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?;
    }
    return Ok(v_word.clone());
}
static SIG__stem: rt::Sig = rt::Sig { name: "_stem", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// True when the word at index only ever appears as the place: "at work", "in a flat".
pub fn _only_a_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_index = a[1].clone();
    let mut v_before = V::Undef;
    v_before = if rt::gt(&v_index, &V::Int(0))? { rt::index(&v_words, &rt::sub(&v_index, &V::Int(1))?)? } else { rt::k(K + 1 /*  */).clone() };
    if rt::contains(&rt::g(n::G_A_PLACE_PREP), &v_before)? {
        return Ok(V::Bool(true));
    }
    if (rt::contains(&rt::g(n::G_A_DETERMINER), &v_before)? && rt::gt(&v_index, &V::Int(1))? && rt::contains(&rt::g(n::G_A_PLACE_PREP), &rt::index(&v_words, &rt::sub(&v_index, &V::Int(2))?)?)?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG__only_a_place: rt::Sig = rt::Sig { name: "_only_a_place", params: &["words", "index"], positional: 2, vararg: false, kwarg: false };

/// True when the word either side of this one is in allowed: "washing machine", "a drum wash".
pub fn _beside(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_index = a[1].clone();
    let mut v_allowed = a[2].clone();
    if (rt::gt(&v_index, &V::Int(0))? && rt::contains(&v_allowed, &rt::index(&v_words, &rt::sub(&v_index, &V::Int(1))?)?)?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::lt(&rt::add(&v_index, &V::Int(1))?, &V::int(rt::len(&v_words)?))? && rt::contains(&v_allowed, &rt::index(&v_words, &rt::add(&v_index, &V::Int(1))?)?)?)));
}
static SIG__beside: rt::Sig = rt::Sig { name: "_beside", params: &["words", "index", "allowed"], positional: 3, vararg: false, kwarg: false };

/// [(the word from KINDS that the line says, the kind)] for one line, in KINDS order.
pub fn _named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_skip_place_words = a[1].clone();
    let mut v_light = a[2].clone();
    let mut v_words = V::Undef;
    let mut v_said = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_found = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_keys = V::Undef;
    let mut v_key = V::Undef;
    let mut v_places = V::Undef;
    let mut v_neighbour = V::Undef;
    v_words = self::_words(&[v_line.clone()])?;
    v_said = V::dict(rt::Dict::default());
    'l10: for x9 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w11 = x9;
        let u11 = rt::unpack(&w11, 2)?;
        v_index = u11[0].clone();
        v_word = u11[1].clone();
        let _ = rt::method(&rt::method(&v_said, "setdefault", &[self::_stem(&[v_word.clone()])?, V::list(vec![])], &[])?, "append", &[v_index.clone()], &[])?;
    }
    v_found = V::list(vec![]);
    'l13: for x12 in rt::iter(&rt::g(n::G_KINDS))? {
        let w14 = x12;
        let u14 = rt::unpack(&w14, 2)?;
        v_kind = u14[0].clone();
        v_keys = u14[1].clone();
        'l16: for x15 in rt::iter(&v_keys)? {
            v_key = x15;
            v_places = rt::get(&v_said, &self::_stem(&[v_key.clone()])?)?;
            if !rt::truthy(&v_places) {
                continue 'l16;
            }
            if (rt::truthy(&v_light) && rt::contains(&rt::g(n::G_A_LIGHT_KEY), &v_key)?) {
                continue 'l16;
            }
            v_neighbour = rt::get(&rt::g(n::G_A_NEEDS_A_NEIGHBOUR), &v_key)?;
            if (rt::truthy(&v_neighbour) && !{ let mut r17 = false;
            'g17: for x18 in rt::iter(&v_places)? {
            let v_index = x18;
            if rt::truthy(&self::_beside(&[v_words.clone(), v_index.clone(), v_neighbour.clone()])?) { r17 = true; break 'g17; }
            }
r17 }) {
                continue 'l16;
            }
            if (rt::truthy(&v_skip_place_words) && rt::contains(&rt::g(n::G_A_PLACE_WORD), &v_key)? && { let mut r19 = true;
            'g19: for x20 in rt::iter(&v_places)? {
            let v_index = x20;
            if !rt::truthy(&self::_only_a_place(&[v_words.clone(), v_index.clone()])?) { r19 = false; break 'g19; }
            }
r19 }) {
                continue 'l16;
            }
            let _ = rt::method(&v_found, "append", &[V::tuple(vec![v_key.clone(), v_kind.clone()])], &[])?;
            break 'l16;
        }
    }
    return Ok(v_found.clone());
}
static SIG__named: rt::Sig = rt::Sig { name: "_named", params: &["line", "skip_place_words", "light"], positional: 3, vararg: false, kwarg: false };

/// (the word the chat is on, the kind of thing it is, the line it came from) or blanks.
pub fn _the_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_clean = a[1].clone();
    let mut v_now = V::Undef;
    let mut v_lines = V::Undef;
    let mut v_topic = V::Undef;
    let mut v_said = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said_things = V::Undef;
    let mut v_newest = V::Undef;
    let mut v_word = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_line = V::Undef;
    let mut v_named = V::Undef;
    v_now = rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o21 = v_clean.clone(); if rt::truthy(&o21) { o21 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    v_lines = V::list(vec![]);
    v_topic = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 7 /* topic */))? } else { V::None };
    if (rt::isa(&v_topic, &[B::dict]) && rt::truthy(&rt::get(&v_topic, rt::k(K + 8 /* text */))?)) {
        v_said = rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&rt::index(&v_topic, rt::k(K + 8 /* text */))?))?)?], &[])?;
        if (rt::truthy(&v_said) && !rt::eq(&v_said, &v_now)) {
            let _ = rt::method(&v_lines, "append", &[rt::str(&rt::index(&v_topic, rt::k(K + 8 /* text */))?)], &[])?;
        }
    }
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::b(B::list, &[{ let o22 = rt::get(&v_memory, rt::k(K + 9 /* turns */))?; if rt::truthy(&o22) { o22 } else { V::list(vec![]) } }], &[])? } else { V::list(vec![]) };
    'l24: for x23 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_turns, &V::Int(-5), &V::None, &V::None)?], &[])?)? {
        v_turn = x23;
        if (!rt::isa(&v_turn, &[B::dict]) || !rt::truthy(&rt::get(&v_turn, rt::k(K + 10 /* user */))?)) {
            continue 'l24;
        }
        v_said = rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&rt::index(&v_turn, rt::k(K + 10 /* user */))?))?)?], &[])?;
        if (rt::truthy(&v_said) && !rt::eq(&v_said, &v_now)) {
            let _ = rt::method(&v_lines, "append", &[rt::str(&rt::index(&v_turn, rt::k(K + 10 /* user */))?)], &[])?;
        }
    }
    v_said_things = V::list(vec![]);
    'l26: for x25 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_turn = x25;
        if (!rt::isa(&v_turn, &[B::dict]) || !rt::truthy(&rt::get(&v_turn, rt::k(K + 10 /* user */))?)) {
            continue 'l26;
        }
        v_said = rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&rt::index(&v_turn, rt::k(K + 10 /* user */))?))?)?], &[])?;
        if (!rt::truthy(&v_said) || rt::eq(&v_said, &v_now) || rt::truthy(&rt::method(&rt::g(n::G_A_A_QUESTION_ASK), "match", &[v_said.clone()], &[])?)) {
            continue 'l26;
        }
        if rt::truthy(&rt::method(&rt::g(n::G_A_EXPLANATION), "search", &[v_said.clone()], &[])?) {
            continue 'l26;
        }
        let _ = rt::method(&v_said_things, "append", &[rt::str(&rt::index(&v_turn, rt::k(K + 10 /* user */))?)], &[])?;
        if rt::eq(&V::int(rt::len(&v_said_things)?), &V::Int(2)) {
            break 'l26;
        }
    }
    if !rt::truthy(&v_said_things) {
        return Ok(rt::k(K + 11).clone());
    }
    v_newest = self::_named(&[rt::index(&v_said_things, &V::Int(0))?, V::Bool(true), V::Bool(true)])?;
    if rt::gt(&V::int(rt::len(&V::set({ let mut t27 = rt::Set::default();
    for x28 in rt::iter(&v_newest)? {
    let u29 = rt::unpack(&x28, 2)?;
    let v__word = u29[0].clone();
    let v_kind = u29[1].clone();
    let y27 = v_kind.clone();
    rt::set_put(&mut t27, y27)?;
    }
t27 }))?), &V::Int(1))? {
        'l31: for x30 in rt::iter(&self::_named(&[v_now.clone(), V::Bool(true), V::Bool(true)])?)? {
            let w32 = x30;
            let u32 = rt::unpack(&w32, 2)?;
            v_word = u32[0].clone();
            v_kind = u32[1].clone();
            if rt::contains(&V::set({ let mut t33 = rt::Set::default();
            for x34 in rt::iter(&v_newest)? {
            let u35 = rt::unpack(&x34, 2)?;
            let v__word = u35[0].clone();
            let v_named_kind = u35[1].clone();
            let y33 = v_named_kind.clone();
            rt::set_put(&mut t33, y33)?;
            }
t33 }), &v_kind)? {
                return Ok(V::tuple(vec![v_word.clone(), v_kind.clone(), v_now.clone()]));
            }
        }
    }
    'l37: for x36 in rt::iter(&v_said_things)? {
        v_line = x36;
        v_named = self::_named(&[v_line.clone(), V::Bool(true), V::Bool(true)])?;
        if rt::truthy(&v_named) {
            let w38 = rt::index(&v_named, &V::Int(0))?;
            let u38 = rt::unpack(&w38, 2)?;
            v_word = u38[0].clone();
            v_kind = u38[1].clone();
            return Ok(V::tuple(vec![v_word.clone(), v_kind.clone(), v_line.clone()]));
        }
    }
    return Ok(rt::k(K + 11).clone());
}
static SIG__the_subject: rt::Sig = rt::Sig { name: "_the_subject", params: &["memory", "clean"], positional: 2, vararg: false, kwarg: false };

/// True when the reply's own place is this word, so saying it back would repeat it.
///
/// "the pharmacist gave me tablets for the rash" / "how often do i take them" said back as "The
/// pharmacist, then ... a pharmacist will settle it across the counter" repeats the place inside
/// one breath. The thing beside it in the same line is the better subject.
pub fn _already_the_who(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_kind = a[1].clone();
    let mut v_stem = V::Undef;
    v_stem = self::_stem(&[v_word.clone()])?;
    return Ok(V::Bool({ let mut r39 = false;
    'g39: for x40 in rt::iter(&self::_words(&[{ let o41 = rt::get(&rt::g(n::G_WHO), &v_kind)?; if rt::truthy(&o41) { o41 } else { rt::k(K + 1 /*  */).clone() } }])?)? {
    let v_each = x40;
    if rt::eq(&self::_stem(&[v_each.clone()])?, &v_stem) { r39 = true; break 'g39; }
    }
r39 }));
}
static SIG__already_the_who: rt::Sig = rt::Sig { name: "_already_the_who", params: &["word", "kind"], positional: 2, vararg: false, kwarg: false };

/// Another word of the same kind in the line, when the subject is already the reply's place.
///
/// Only a thing will do: a place name is the other half of the sentence ("we booked a hotel in
/// rome" is not a figure for Rome), and a light key is a word the line says in passing.
pub fn _beside_the_who(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_kind = a[1].clone();
    let mut v_subject = a[2].clone();
    let mut v_keys = V::Undef;
    let mut v_by_stem = V::Undef;
    let mut v_key = V::Undef;
    let mut v_word = V::Undef;
    v_keys = { let o42 = rt::get(&rt::b(B::dict, &[rt::g(n::G_KINDS)], &[])?, &v_kind)?; if rt::truthy(&o42) { o42 } else { rt::k(K + 12).clone() } };
    v_by_stem = V::dict(rt::Dict::default());
    'l45: for x44 in rt::iter(&v_keys)? {
        v_key = x44;
        let _ = rt::method(&v_by_stem, "setdefault", &[self::_stem(&[v_key.clone()])?, v_key.clone()], &[])?;
    }
    'l47: for x46 in rt::iter(&self::_words(&[v_line.clone()])?)? {
        v_word = x46;
        v_key = rt::get(&v_by_stem, &self::_stem(&[v_word.clone()])?)?;
        if (!rt::truthy(&v_key) || rt::eq(&v_key, &v_subject) || rt::contains(&rt::g(n::G_A_LIGHT_KEY), &v_key)? || rt::contains(&rt::g(n::G_PLACES), &v_key)?) {
            continue 'l47;
        }
        if rt::truthy(&self::_already_the_who(&[v_key.clone(), v_kind.clone()])?) {
            continue 'l47;
        }
        return Ok(v_key.clone());
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__beside_the_who: rt::Sig = rt::Sig { name: "_beside_the_who", params: &["line", "kind", "subject"], positional: 3, vararg: false, kwarg: false };

pub fn _shape(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    if rt::truthy(&rt::method(&rt::g(n::G_A_WORDS_ASK), "match", &[v_text.clone()], &[])?) {
        return Ok(rt::k(K + 13 /* words */).clone());
    }
    if (rt::truthy(&rt::b(B::re_search, &[rt::k(K + 14 /* \\bhow long\\b */).clone(), v_text.clone()], &[])?) || rt::truthy(&rt::b(B::re_search, &[rt::k(K + 15 /* \\bhow soon\\b */).clone(), v_text.clone()], &[])?)) {
        return Ok(rt::k(K + 16 /* howlong */).clone());
    }
    if (rt::truthy(&rt::b(B::re_search, &[rt::k(K + 17 /* \\bhow much\\b */).clone(), v_text.clone()], &[])?) || rt::truthy(&rt::b(B::re_search, &[rt::k(K + 18 /* \\bhow many\\b */).clone(), v_text.clone()], &[])?)) {
        return Ok(rt::k(K + 19 /* howmuch */).clone());
    }
    if rt::truthy(&rt::b(B::re_match, &[rt::k(K + 20 /* ^\\s*how\\b */).clone(), v_text.clone()], &[])?) {
        return Ok(rt::k(K + 21 /* how */).clone());
    }
    if rt::truthy(&rt::b(B::re_match, &[rt::k(K + 22 /* ^\\s*(?:what|which|who|when|where)\\b */).clone(), v_text.clone()], &[])?) {
        return Ok(rt::k(K + 23 /* what */).clone());
    }
    return Ok(rt::k(K + 24 /* yesno */).clone());
}
static SIG__shape: rt::Sig = rt::Sig { name: "_shape", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The words of a sentence that carry its meaning, for telling it from one already said.
pub fn _content(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::list({ let mut l48: Vec<V> = Vec::new();
    for x49 in rt::iter(&rt::method(&rt::g(n::G_A_WORD), "findall", &[rt::lower(&rt::str(&{ let o50 = v_text.clone(); if rt::truthy(&o50) { o50 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)? {
    let v_word = x49;
    if !rt::gt(&V::int(rt::len(&v_word)?), &V::Int(3))? { continue; }
    l48.push(v_word.clone());
    }
l48 }));
}
static SIG__content: rt::Sig = rt::Sig { name: "_content", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the bot has said most of this sentence already, in its last few replies.
pub fn _already_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_mine = V::Undef;
    let mut v_seen = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    v_mine = self::_content(&[v_sentence.clone()])?;
    if !rt::truthy(&v_mine) {
        return Ok(V::Bool(true));
    }
    v_seen = rt::b(B::set, &[], &[])?;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 9 /* turns */))? } else { V::None };
    'l53: for x51 in rt::iter(&rt::slice(&rt::b(B::list, &[{ let o52 = v_turns.clone(); if rt::truthy(&o52) { o52 } else { V::list(vec![]) } }], &[])?, &V::Int(-3), &V::None, &V::None)?)? {
        v_turn = x51;
        if rt::isa(&v_turn, &[B::dict]) {
            let _ = rt::method(&v_seen, "update", &[self::_content(&[rt::get(&v_turn, rt::k(K + 25 /* bot */))?])?], &[])?;
        }
    }
    if !rt::truthy(&v_seen) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::ge(&rt::b(B::sum, &[rt::generator({ let mut l54: Vec<V> = Vec::new();
    for x55 in rt::iter(&v_mine)? {
    let v_word = x55;
    if !rt::contains(&v_seen, &v_word)? { continue; }
    l54.push(V::Int(1));
    }
l54 })], &[])?, &rt::mul(&rt::g(n::G_A_KNOWS_IT), &V::int(rt::len(&v_mine)?))?)?));
}
static SIG__already_said: rt::Sig = rt::Sig { name: "_already_said", params: &["sentence", "memory"], positional: 2, vararg: false, kwarg: false };

/// The first sentence of an answer, cut at a clause if it runs long, for a short reply.
pub fn _one_sentence(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_limit = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_stop = V::Undef;
    let mut v_cut = V::Undef;
    let mut v_opener = V::Undef;
    let mut v_at = V::Undef;
    v_said = rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::str(&{ let o56 = v_text.clone(); if rt::truthy(&o56) { o56 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    v_stop = rt::method(&v_said, "find", &[rt::k(K + 26 /* .  */).clone()], &[])?;
    if { let c57_0 = V::Int(40); let c57_1 = v_stop.clone(); rt::lt(&c57_0, &c57_1)? && { let c57_2 = v_limit.clone(); rt::lt(&c57_1, &c57_2)? } } {
        v_said = rt::slice(&v_said, &V::None, &rt::add(&v_stop, &V::Int(1))?, &V::None)?;
    }
    if rt::gt(&V::int(rt::len(&v_said)?), &v_limit)? {
        v_cut = rt::method(&v_said, "rfind", &[rt::k(K + 27 /* ,  */).clone(), V::Int(0), rt::sub(&v_limit, &V::Int(3))?], &[])?;
        if rt::lt(&v_cut, &V::Int(100))? {
            v_cut = rt::method(&v_said, "rfind", &[rt::k(K + 2 /*   */).clone(), V::Int(0), rt::sub(&v_limit, &V::Int(3))?], &[])?;
        }
        v_said = rt::add(&rt::method(&rt::slice(&v_said, &V::None, &rt::b(B::max, &[v_cut.clone(), V::Int(100)], &[])?, &V::None)?, "rstrip", &[rt::k(K + 28 /*  ,;:- */).clone()], &[])?, rt::k(K + 29 /* , and */))?;
    }
    'l59: for x58 in rt::iter(rt::k(K + 30))? {
        v_opener = x58;
        if rt::truthy(&rt::rem(&rt::method(&v_said, "count", &[v_opener.clone()], &[])?, &V::Int(2))?) {
            v_at = rt::method(&v_said, "rfind", &[v_opener.clone()], &[])?;
            if rt::gt(&v_at, &V::Int(40))? {
                v_said = rt::method(&rt::slice(&v_said, &V::None, &v_at, &V::None)?, "rstrip", &[rt::k(K + 28 /*  ,;:- */).clone()], &[])?;
            }
        }
    }
    return Ok(v_said.clone());
}
static SIG__one_sentence: rt::Sig = rt::Sig { name: "_one_sentence", params: &["text", "limit"], positional: 2, vararg: false, kwarg: false };

/// A clause that starts a sentence gets a capital; one used mid-sentence does not.
pub fn _cap(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    v_clause = rt::str(&{ let o60 = v_clause.clone(); if rt::truthy(&o60) { o60 } else { rt::k(K + 1 /*  */).clone() } });
    return Ok(if rt::truthy(&v_clause) { rt::add(&rt::method(&rt::index(&v_clause, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_clause, &V::Int(1), &V::None, &V::None)?)? } else { v_clause.clone() });
}
static SIG__cap: rt::Sig = rt::Sig { name: "_cap", params: &["clause"], positional: 1, vararg: false, kwarg: false };

/// The place the subject's line names, when it names one: "we are in spain" -> "spain".
pub fn _the_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_word = V::Undef;
    'l63: for x61 in rt::iter(&rt::method(&rt::g(n::G_A_NAMED_PLACE), "finditer", &[rt::lower(&rt::str(&{ let o62 = v_line.clone(); if rt::truthy(&o62) { o62 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)? {
        v_match = x61;
        v_word = rt::method(&v_match, "group", &[V::Int(1)], &[])?;
        if (!rt::contains(&rt::g(n::G_A_NOT_A_PLACE), &v_word)? && !rt::contains(&rt::g(n::G_STOP), &v_word)? && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))?) {
            return Ok(v_word.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_place: rt::Sig = rt::Sig { name: "_the_place", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// What the bot knows about the ask with the place put back into it, or "".
///
/// "do i need an adapter there" is asked of the answers lane as "do i need an adapter in spain".
/// Only a real answer is taken: the search hedge back means no entry claims that question, and
/// the reply below is the better one after all.
pub fn _the_answer_about_the_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_place = V::Undef;
    let mut v_spliced = V::Undef;
    let mut v_chat = V::Undef;
    let mut v_clean = V::Undef;
    let mut v_answer = V::Undef;
    let mut v_first = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_second = V::Undef;
    let mut v_said = V::Undef;
    if !rt::truthy(&rt::method(&rt::g(n::G_A_THERE), "search", &[v_text.clone()], &[])?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_EXISTENTIAL_THERE), "search", &[v_text.clone()], &[])?) || rt::eq_str(&self::_shape(&[v_text.clone()])?, "howlong")) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_place = self::_the_place(&[v_line.clone()])?;
    if !rt::truthy(&v_place) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_spliced = rt::method(&rt::g(n::G_A_THERE), "sub", &[rt::add(rt::k(K + 31 /* in  */), &v_place)?, v_text.clone()], &[("count", V::Int(1))])?;
    v_chat = if rt::isa(&v_memory, &[B::dict]) { v_memory.clone() } else { V::dict(rt::Dict::default()) };
    v_clean = { let mut d65 = rt::Dict::default();
rt::dict_put(&mut d65, rt::k(K + 9 /* turns */).clone(), V::list({ let mut l66: Vec<V> = Vec::new();
    for x67 in rt::iter(&{ let o68 = rt::get(&v_chat, rt::k(K + 9 /* turns */))?; if rt::truthy(&o68) { o68 } else { V::list(vec![]) } })? {
    let v_turn = x67;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l66.push(v_turn.clone());
    }
l66 }))?;
V::dict(d65) };
    let r69: Result<(), rt::Exc> = 't69: {
        let _ = rt::tr!('t69, rt::import_from(crate::compose::ID, "fallback"));
        let _ = rt::tr!('t69, rt::import_from(crate::modules::ID, "answers"));
        v_answer = rt::tr!('t69, rt::call(&rt::g(crate::modules::answers::n::G_respond), &[v_spliced.clone(), v_clean.clone()], &[]));
        Ok(())
    };
    if let Err(e69) = r69 {
        {
            return Ok(rt::k(K + 1 /*  */).clone());
        }
    }
    if (!rt::truthy(&v_answer) || !rt::truthy(&rt::strip(&rt::str(&v_answer))?)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    let _ = rt::import_from(crate::compose::ID, "fallback")?;
    if rt::truthy(&crate::compose::fallback::_in_a_pool(&[rt::str(&v_answer), V::tuple(vec![rt::g(crate::compose::fallback::n::G_UNKNOWN)])])?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_first = self::_one_sentence(&[rt::str(&v_answer), V::Int(250)])?;
    v_rest = rt::strip(&rt::slice(&rt::str(&v_answer), &V::int(rt::len(&v_first)?), &V::None, &V::None)?)?;
    v_second = self::_one_sentence(&[v_rest.clone(), V::Int(250)])?;
    v_said = rt::strip(&rt::add(&v_first, &if rt::truthy(&v_second) { rt::add(rt::k(K + 2 /*   */), &v_second)? } else { rt::k(K + 1 /*  */).clone() })?)?;
    if rt::truthy(&rt::method(&rt::g(n::G_A_REPEAT_LEAD), "match", &[v_said.clone()], &[])?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if !rt::contains(&rt::lower(&v_said)?, &rt::lower(&v_place)?)? {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    return Ok(v_said.clone());
}
static SIG__the_answer_about_the_place: rt::Sig = rt::Sig { name: "_the_answer_about_the_place", params: &["text", "line", "memory"], positional: 3, vararg: false, kwarg: false };

/// One sentence the knowledge base has about the thing the chat is on, or "".
///
/// `line` is the line the subject came from, as the person said it. The entry is looked up by
/// that line's own reading, so the words stay in the knowledge base and nothing about the world
/// is written here. A sentence the bot has already said is no good to the person twice, so the
/// second one is used when the first is on their screen, and "" when the whole answer is.
pub fn _what_it_knows(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_reading = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_answer = V::Undef;
    let mut v_sentence = V::Undef;
    v_line = rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::str(&{ let o70 = v_line.clone(); if rt::truthy(&o70) { o70 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&v_line) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    let r71: Result<(), rt::Exc> = 't71: {
        let _ = rt::tr!('t71, rt::import_from(crate::knowledge::ID, "lookup"));
        let _ = rt::tr!('t71, rt::import_from(crate::understanding::ID, "understand"));
        let _ = rt::tr!('t71, rt::import_from(crate::compose::ID, "fallback"));
        v_reading = rt::tr!('t71, crate::understanding::understand(&[v_line.clone(), V::None]));
        v_entry = rt::tr!('t71, crate::knowledge::lookup::find(&[v_reading.clone(), V::None, V::None, V::Bool(false)]));
        if rt::is_none(&v_entry) {
            return Ok(rt::k(K + 1 /*  */).clone());
        }
        v_answer = rt::tr!('t71, rt::getattr(&v_entry, "reply"));
        if rt::truthy(&rt::tr!('t71, rt::b(B::callable, &[v_answer.clone()], &[]))) {
            v_answer = rt::tr!('t71, rt::call(&v_answer.clone(), &[V::dict(rt::Dict::default()), v_reading.clone()], &[]));
        }
        if (!rt::isa(&v_answer, &[B::str]) || !rt::truthy(&rt::tr!('t71, rt::strip(&v_answer)))) {
            return Ok(rt::k(K + 1 /*  */).clone());
        }
        if rt::truthy(&rt::tr!('t71, crate::compose::fallback::_in_a_pool(&[v_answer.clone(), V::tuple(vec![rt::g(crate::compose::fallback::n::G_UNKNOWN)])]))) {
            return Ok(rt::k(K + 1 /*  */).clone());
        }
        Ok(())
    };
    if let Err(e71) = r71 {
        {
            return Ok(rt::k(K + 1 /*  */).clone());
        }
    }
    'l74: for x73 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 32 /* (?<=[.!?])\\s+ */).clone(), rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&v_answer)?], &[])?], &[])?)? {
        v_sentence = x73;
        if (rt::lt(&V::int(rt::len(&v_sentence)?), &V::Int(40))? || rt::truthy(&self::_already_said(&[v_sentence.clone(), v_memory.clone()])?)) {
            continue 'l74;
        }
        return Ok(self::_one_sentence(&[v_sentence.clone(), V::Int(250)])?);
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__what_it_knows: rt::Sig = rt::Sig { name: "_what_it_knows", params: &["line", "memory"], positional: 2, vararg: false, kwarg: false };

/// The newest line the person said that names a place, and is not the ask itself.
pub fn _the_line_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_chat = a[0].clone();
    let mut v_now = a[1].clone();
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    'l77: for x75 in rt::iter(&rt::b(B::reversed, &[rt::slice(&rt::b(B::list, &[{ let o76 = rt::get(&v_chat, rt::k(K + 9 /* turns */))?; if rt::truthy(&o76) { o76 } else { V::list(vec![]) } }], &[])?, &V::Int(-3), &V::None, &V::None)?], &[])?)? {
        v_turn = x75;
        if (!rt::isa(&v_turn, &[B::dict]) || !rt::truthy(&rt::get(&v_turn, rt::k(K + 10 /* user */))?)) {
            continue 'l77;
        }
        v_said = rt::str(&rt::index(&v_turn, rt::k(K + 10 /* user */))?);
        if rt::eq(&rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::lower(&v_said)?)?], &[])?, &v_now) {
            continue 'l77;
        }
        if rt::truthy(&self::_the_place(&[v_said.clone()])?) {
            return Ok(v_said.clone());
        }
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__the_line_before: rt::Sig = rt::Sig { name: "_the_line_before", params: &["chat", "now"], positional: 2, vararg: false, kwarg: false };

/// A there-ask about the place the chat named, where the line names no subject at all.
///
/// "were off to orlando in october" / "do i need an adapter there" reaches no key: the reading
/// knows no subject word in Orlando, so `pool` passes and the seed fallback gives the search
/// hedge. The place is the whole of what that question needs, so the place goes back into the
/// ask and the answers lane answers it. It answers only where the seed would have hedged, so
/// this is still a last resort, and nothing is said that the knowledge base does not say.
pub fn place_pool(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_text = V::Undef;
    let mut v_chat = V::Undef;
    let mut v_line = V::Undef;
    let mut v_answer = V::Undef;
    let mut v_place = V::Undef;
    v_text = self::_bare_follow_up(&[v_clean.clone()])?;
    if (rt::is_none(&v_text) || !rt::truthy(&rt::method(&rt::g(n::G_A_THERE), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_EXISTENTIAL_THERE), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::eq_str(&self::_shape(&[v_text.clone()])?, "howlong") {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_POINTER_ASK), "match", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_HELP_ASK), "match", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_JUDGEMENT_ASK), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_RECALL_ASK), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_COMPARISON_ASK), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_COOKING_ASK), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_NAMING_ASK), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_ITS_OWN_SUBJECT), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_chat = if rt::isa(&v_memory, &[B::dict]) { v_memory.clone() } else { V::dict(rt::Dict::default()) };
    let r79: Result<(), rt::Exc> = 't79: {
        let _ = rt::tr!('t79, rt::import_from(crate::compose::ID, "fallback"));
        if !rt::truthy(&rt::tr!('t79, crate::compose::fallback::_in_a_pool(&[rt::tr!('t79, crate::compose::fallback_chain::reply_for(&[v_clean.clone(), v_chat.clone(), V::Bool(true)])), V::tuple(vec![rt::g(crate::compose::fallback::n::G_UNKNOWN)])]))) {
            return Ok(V::None);
        }
        Ok(())
    };
    if let Err(e79) = r79 {
        {
            return Ok(V::None);
        }
    }
    v_line = self::_the_line_before(&[v_chat.clone(), v_text.clone()])?;
    if !rt::truthy(&v_line) {
        return Ok(V::None);
    }
    v_answer = self::_the_answer_about_the_place(&[v_text.clone(), v_line.clone(), v_chat.clone()])?;
    v_place = self::_the_place(&[v_line.clone()])?;
    if (!rt::truthy(&v_answer) || !rt::truthy(&v_place)) {
        return Ok(V::None);
    }
    return Ok(rt::rem(rt::k(K + 33 /* %s, then. %s */), &V::tuple(vec![self::_cap(&[v_place.clone()])?, v_answer.clone()]))?);
}
static SIG_place_pool: rt::Sig = rt::Sig { name: "place_pool", params: &["clean", "understood", "memory"], positional: 3, vararg: false, kwarg: false };

/// True when a recent line is already about food, so the chat can answer this one.
pub fn _food_above(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 9 /* turns */))? } else { V::None };
    'l82: for x80 in rt::iter(&rt::slice(&{ let o81 = v_turns.clone(); if rt::truthy(&o81) { o81 } else { V::list(vec![]) } }, &V::Int(-6), &V::None, &V::None)?)? {
        v_turn = x80;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l82;
        }
        v_said = rt::str(&{ let o83 = rt::get(&v_turn, rt::k(K + 10 /* user */))?; if rt::truthy(&o83) { o83 } else { rt::k(K + 1 /*  */).clone() } });
        if (rt::truthy(&rt::method(&rt::g(n::G_A_COOKING_ASK), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_NAMED_FOOD), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_ROASTING_WORD), "search", &[v_said.clone()], &[])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__food_above: rt::Sig = rt::Sig { name: "_food_above", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The honest line for a follow-up whose subject is only in the chat, or None.
pub fn pool(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_text = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_line = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_who = V::Undef;
    let mut v_said = V::Undef;
    let mut v_shape_kind = V::Undef;
    let mut v_shape = V::Undef;
    let mut v_known = V::Undef;
    let mut v_whole = V::Undef;
    let mut v_ends = V::Undef;
    let mut v_join = V::Undef;
    let mut v_place = V::Undef;
    let mut v_turns_on = V::Undef;
    let mut v_on = V::Undef;
    let mut v_reply = V::Undef;
    v_text = self::_bare_follow_up(&[v_clean.clone()])?;
    if rt::is_none(&v_text) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_POINTER_ASK), "match", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_HELP_ASK), "match", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_JUDGEMENT_ASK), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_NAMING_ASK), "search", &[v_text.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_ITS_OWN_SUBJECT), "search", &[v_text.clone()], &[])?) {
        return Ok(V::None);
    }
    v_subject = rt::index(&self::_the_subject(&[{ let o85 = v_memory.clone(); if rt::truthy(&o85) { o85 } else { V::dict(rt::Dict::default()) } }, v_text.clone()])?, &V::Int(0))?;
    if (!rt::truthy(&v_subject) && rt::truthy(&rt::method(&rt::g(n::G_A_COOKING_TIME_ASK), "search", &[v_text.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_A_FOOD_PRONOUN), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_NAMED_FOOD), "search", &[v_text.clone()], &[])?) && !rt::truthy(&self::_food_above(&[{ let o87 = v_memory.clone(); if rt::truthy(&o87) { o87 } else { V::dict(rt::Dict::default()) } }])?)) {
        if rt::truthy(&rt::method(&rt::g(n::G_A_ROASTING_WORD), "search", &[v_text.clone()], &[])?) {
            return Ok(rt::index(&rt::g(n::G_COOKING_TIME_SHAPES), rt::k(K + 34 /* oven */))?);
        }
        if rt::truthy(&rt::method(&rt::g(n::G_A_BOILING_WORD), "search", &[v_text.clone()], &[])?) {
            return Ok(rt::index(&rt::g(n::G_COOKING_TIME_SHAPES), rt::k(K + 35 /* boil */))?);
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_A_COOKING_ASK), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_OTHER_METHOD), "search", &[v_text.clone()], &[])?)) {
            return Ok(rt::index(&rt::g(n::G_COOKING_TIME_SHAPES), rt::k(K + 36 /* either */))?);
        }
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_RECALL_ASK), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_COMPARISON_ASK), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_COOKING_ASK), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    let w90 = self::_the_subject(&[{ let o89 = v_memory.clone(); if rt::truthy(&o89) { o89 } else { V::dict(rt::Dict::default()) } }, v_text.clone()])?;
    let u90 = rt::unpack(&w90, 3)?;
    v_subject = u90[0].clone();
    v_kind = u90[1].clone();
    v_line = u90[2].clone();
    if !rt::truthy(&v_subject) {
        return Ok(V::None);
    }
    if !rt::eq(&v_line, &v_text) {
        v_mine = V::list({ let mut l91: Vec<V> = Vec::new();
        for x92 in rt::iter(&self::_named(&[v_text.clone(), V::Bool(true), V::Bool(true)])?)? {
        let u93 = rt::unpack(&x92, 2)?;
        let v__word = u93[0].clone();
        let v_named_kind = u93[1].clone();
        l91.push(v_named_kind.clone());
        }
l91 });
        if (rt::truthy(&v_mine) && !rt::contains(&v_mine, &v_kind)?) {
            return Ok(V::None);
        }
    }
    v_who = rt::get(&rt::g(n::G_WHO), &v_kind)?;
    if !rt::truthy(&v_who) {
        return Ok(V::None);
    }
    if (rt::contains(&rt::g(n::G_AMOUNT_KINDS), &v_kind)? && rt::truthy(&rt::method(&rt::g(n::G_A_JUDGEMENT_OF_AMOUNT), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::contains(&rt::g(n::G_MACHINE_BEFORE_MACHINE_KINDS), &v_kind)? && rt::truthy(&rt::method(&rt::g(n::G_A_MACHINE_CUE), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_LOST_THING), "search", &[rt::str(&{ let o94 = v_line.clone(); if rt::truthy(&o94) { o94 } else { rt::k(K + 1 /*  */).clone() } })], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_already_the_who(&[v_subject.clone(), v_kind.clone()])?) {
        v_subject = { let o95 = self::_beside_the_who(&[v_line.clone(), v_kind.clone(), v_subject.clone()])?; if rt::truthy(&o95) { o95 } else { v_subject.clone() } };
    }
    if (rt::contains(&rt::g(n::G_PLACES), &v_subject)? && rt::truthy(&rt::method(&rt::g(n::G_A_THING_VERB_ASK), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::contains(&rt::g(n::G_A_PASSPORT_WORD), &v_subject)? {
        v_who = rt::g(n::G_WHO_PASSPORT);
    }
    if (rt::eq_str(&v_kind, "car") && !(rt::truthy(&rt::method(&rt::g(n::G_A_DVLA_WORD), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_DVLA_WORD), "search", &[rt::str(&{ let o96 = v_line.clone(); if rt::truthy(&o96) { o96 } else { rt::k(K + 1 /*  */).clone() } })], &[])?))) {
        v_who = rt::g(n::G_WHO_CAR_GARAGE);
    }
    v_said = if rt::contains(&rt::g(n::G_PLACES), &v_subject)? { v_subject.clone() } else { rt::add(rt::k(K + 38 /* the  */), &rt::method(&rt::g(n::G_A_SHOWN_AS), "get", &[v_subject.clone(), v_subject.clone()], &[])?)? };
    v_shape_kind = self::_shape(&[v_text.clone()])?;
    v_shape = rt::index(&rt::g(n::G_SHAPES), &v_shape_kind)?;
    if rt::truthy(&rt::method(&v_shape, "startswith", &[rt::k(K + 39 /* {subject} */).clone()], &[])?) {
        v_said = rt::add(&rt::method(&rt::index(&v_said, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?;
    }
    v_known = rt::k(K + 1 /*  */).clone();
    if (rt::truthy(&rt::method(&rt::g(n::G_A_OPEN_ASK), "search", &[v_text.clone()], &[])?) && !rt::truthy(&self::_named(&[v_text.clone(), V::Bool(true), V::Bool(true)])?)) {
        v_known = self::_what_it_knows(&[v_line.clone(), { let o98 = v_memory.clone(); if rt::truthy(&o98) { o98 } else { V::dict(rt::Dict::default()) } }])?;
    }
    v_whole = rt::k(K + 1 /*  */).clone();
    if !rt::truthy(&v_known) {
        v_whole = self::_the_answer_about_the_place(&[v_text.clone(), v_line.clone(), { let o100 = v_memory.clone(); if rt::truthy(&o100) { o100 } else { V::dict(rt::Dict::default()) } }])?;
    }
    if rt::truthy(&v_whole) {
        return Ok({ let mut s101 = String::new(); rt::push_str(&mut s101, &v_said); s101.push_str(", then. "); rt::push_str(&mut s101, &v_whole); V::from(s101) });
    }
    if rt::truthy(&v_known) {
        v_ends = V::Bool(rt::contains(rt::k(K + 40 /* .!? */), &rt::slice(&v_known, &V::Int(-1), &V::None, &V::None)?)?);
        v_join = if rt::truthy(&v_ends) { rt::k(K + 2 /*   */).clone() } else { rt::k(K + 41 /* ;  */).clone() };
        v_place = if rt::truthy(&v_ends) { self::_cap(&[v_who.clone()])? } else { v_who.clone() };
        if rt::eq_str(&v_shape_kind, "howmuch") {
            return Ok({ let mut s102 = String::new(); s102.push_str("I haven't got a figure for "); rt::push_str(&mut s102, &v_said); s102.push_str(", and a guessed one is worse than none - "); rt::push_str(&mut s102, &v_known); rt::push_str(&mut s102, &v_join); rt::push_str(&mut s102, &v_place); s102.push_str("."); V::from(s102) });
        }
        return Ok({ let mut s103 = String::new(); rt::push_str(&mut s103, &v_said); s103.push_str(", then. "); rt::push_str(&mut s103, &v_known); rt::push_str(&mut s103, &v_join); rt::push_str(&mut s103, &v_place); s103.push_str("."); V::from(s103) });
    }
    v_turns_on = rt::get(&rt::g(n::G_A_TURNS_ON), &v_kind)?;
    v_on = rt::k(K + 1 /*  */).clone();
    if (rt::truthy(&v_turns_on) && !rt::eq_str(&v_shape_kind, "words")) {
        v_on = rt::add(&rt::add(&rt::method(&rt::index(&v_turns_on, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_turns_on, &V::Int(1), &V::None, &V::None)?)?, rt::k(K + 42 /* . */))?;
    }
    v_reply = rt::method(&v_shape, "format", &[], &[("subject", v_said.clone()), ("on", v_on.clone()), ("who", v_who.clone())])?;
    return Ok(rt::strip(&rt::method(&rt::b(B::re_sub, &[rt::k(K + 43 /* \\s+ */).clone(), rt::k(K + 2 /*   */).clone(), v_reply.clone()], &[])?, "replace", &[rt::k(K + 44 /*  . */).clone(), rt::k(K + 42 /* . */).clone()], &[])?)?);
}
static SIG_pool: rt::Sig = rt::Sig { name: "pool", params: &["clean", "understood", "memory"], positional: 3, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_A_ASK_OPENER, rt::pattern(rt::k(K + 45), &V::Int(2))?);
    rt::gset(n::G_A_BACK_REFERENCE, rt::pattern(rt::k(K + 46), &V::Int(2))?);
    rt::gset(n::G_A_SUBJECT_WORD_LIMIT, V::Int(2));
    rt::gset(n::G_A_EMPTY_ASK_WORDS, V::Int(2));
    rt::gset(n::G_A_EMPTY_ASK_LENGTH, V::Int(7));
    rt::gset(n::G_A_EMPTY_ASK_OPENER, rt::pattern(rt::k(K + 47 /* ^\\s*(?:how|when)\\b */), &V::Int(2))?);
    rt::gset(n::G_A_POINTER_ASK, rt::pattern(rt::k(K + 48 /* ^\\s*(?:which|who)\\b|^\\s*how\\s+come\\b */), &V::Int(2))?);
    rt::gset(n::G_A_HELP_ASK, rt::pattern(rt::k(K + 49), &V::Int(2))?);
    rt::gset(n::G_A_RECALL_ASK, rt::pattern(rt::k(K + 50), &V::Int(2))?);
    rt::gset(n::G_A_COMPARISON_ASK, rt::pattern(rt::k(K + 51), &V::Int(2))?);
    rt::gset(n::G_A_COOKING_TIME_ASK, rt::pattern(rt::k(K + 14 /* \\bhow long\\b */), &V::Int(2))?);
    rt::gset(n::G_A_FOOD_PRONOUN, rt::pattern(rt::k(K + 52 /* \\b(?:it|them|those|that)\\b */), &V::Int(2))?);
    rt::gset(n::G_A_ROASTING_WORD, rt::pattern(rt::k(K + 53 /* \\b(?:roast|roasting|roasted|bake|baking|baked|oven)\\b */), &V::Int(2))?);
    rt::gset(n::G_A_BOILING_WORD, rt::pattern(rt::k(K + 54 /* \\b(?:boil|boiling|boiled|simmer|simmering)\\b */), &V::Int(2))?);
    rt::gset(n::G_A_OTHER_METHOD, rt::pattern(rt::k(K + 55), &V::Int(2))?);
    rt::gset(n::G_A_NAMED_FOOD, rt::pattern(rt::k(K + 56), &V::Int(2))?);
    rt::gset(n::G_COOKING_TIME_SHAPES, rt::k(K + 57).clone());
    rt::gset(n::G_A_COOKING_ASK, rt::pattern(rt::k(K + 58), &V::Int(2))?);
    rt::gset(n::G_A_LOST_THING, rt::pattern(rt::k(K + 59), &V::Int(2))?);
    rt::gset(n::G_A_MACHINE_CUE, rt::pattern(rt::k(K + 60), &V::Int(2))?);
    rt::gset(n::G_A_A_QUESTION_ASK, rt::pattern(rt::k(K + 61), &V::Int(2))?);
    rt::gset(n::G_A_JUDGEMENT_ASK, rt::pattern(rt::k(K + 62), &V::Int(2))?);
    rt::gset(n::G_A_JUDGEMENT_OF_AMOUNT, rt::pattern(rt::k(K + 63), &V::Int(2))?);
    rt::gset(n::G_AMOUNT_KINDS, rt::k(K + 64).clone());
    rt::gset(n::G_MACHINE_BEFORE_MACHINE_KINDS, rt::k(K + 65).clone());
    rt::gset(n::G_A_WORDS_ASK, rt::pattern(rt::k(K + 66), &V::Int(2))?);
    rt::gset(n::G_A_NAMING_ASK, rt::pattern(rt::k(K + 67), &V::Int(2))?);
    rt::gset(n::G_A_PLACE_WORD, rt::b(B::frozenset, &[rt::k(K + 68).clone()], &[])?);
    rt::gset(n::G_A_DETERMINER, rt::b(B::frozenset, &[rt::k(K + 69).clone()], &[])?);
    rt::gset(n::G_A_PLACE_PREP, rt::b(B::frozenset, &[rt::k(K + 70).clone()], &[])?);
    rt::gset(n::G_A_EXPLANATION, rt::pattern(rt::k(K + 71 /* \\b(?:thats why|that is why|because|so that|the reason)\\b */), &V::Int(2))?);
    rt::gset(n::G_A_NEEDS_A_NEIGHBOUR, { let mut d104 = rt::Dict::default();
rt::dict_put(&mut d104, rt::k(K + 72 /* washing */).clone(), rt::b(B::frozenset, &[rt::k(K + 73).clone()], &[])?)?;
V::dict(d104) });
    rt::gset(n::G_A_SHOWN_AS, rt::k(K + 74).clone());
    rt::gset(n::G_A_ITS_OWN_SUBJECT, rt::pattern(rt::k(K + 75), &V::Int(2))?);
    rt::gset(n::G_A_DVLA_WORD, rt::pattern(rt::k(K + 76), &V::Int(2))?);
    rt::gset(n::G_WHO_CAR_GARAGE, rt::k(K + 77 /* a garage will tell you over the phone */).clone());
    rt::gset(n::G_A_LIGHT_KEY, rt::b(B::frozenset, &[rt::k(K + 78).clone()], &[])?);
    rt::gset(n::G_STOP, rt::b(B::frozenset, &[rt::split(rt::k(K + 79))?], &[])?);
    rt::gset(n::G_KINDS, rt::k(K + 80).clone());
    rt::gset(n::G_PLACES, rt::b(B::frozenset, &[rt::k(K + 81).clone()], &[])?);
    rt::gset(n::G_A_PASSPORT_WORD, rt::b(B::frozenset, &[rt::k(K + 82).clone()], &[])?);
    rt::gset(n::G_WHO_PASSPORT, rt::k(K + 83).clone());
    rt::gset(n::G_A_THING_VERB_ASK, rt::pattern(rt::k(K + 84), &V::Int(2))?);
    rt::gset(n::G_WHO, rt::k(K + 85).clone());
    rt::gset(n::G_SHAPES, rt::k(K + 86).clone());
    rt::gset(n::G_A_OPEN_ASK, rt::pattern(rt::k(K + 87), &V::Int(2))?);
    rt::gset(n::G_A_KNOWS_IT, V::Float(0.6));
    rt::gset(n::G_A_WORD, rt::pattern(rt::k(K + 88 /* [a-z0-9']+ */), &V::Int(0))?);
    rt::gset(n::G_A_TURNS_ON, rt::k(K + 89).clone());
    rt::gset(n::G__words, rt::def(&SIG__words, vec![], self::_words));
    rt::gset(n::G__bare_follow_up, rt::def(&SIG__bare_follow_up, vec![], self::_bare_follow_up));
    rt::gset(n::G__stem, rt::def(&SIG__stem, vec![], self::_stem));
    rt::gset(n::G__only_a_place, rt::def(&SIG__only_a_place, vec![], self::_only_a_place));
    rt::gset(n::G__beside, rt::def(&SIG__beside, vec![], self::_beside));
    rt::gset(n::G__named, rt::def(&SIG__named, vec![V::Undef, V::Bool(false), V::Bool(true)], self::_named));
    rt::gset(n::G__the_subject, rt::def(&SIG__the_subject, vec![V::Undef, rt::k(K + 1 /*  */).clone()], self::_the_subject));
    rt::gset(n::G__already_the_who, rt::def(&SIG__already_the_who, vec![], self::_already_the_who));
    rt::gset(n::G__beside_the_who, rt::def(&SIG__beside_the_who, vec![], self::_beside_the_who));
    rt::gset(n::G__shape, rt::def(&SIG__shape, vec![], self::_shape));
    rt::gset(n::G__content, rt::def(&SIG__content, vec![], self::_content));
    rt::gset(n::G__already_said, rt::def(&SIG__already_said, vec![], self::_already_said));
    rt::gset(n::G__one_sentence, rt::def(&SIG__one_sentence, vec![V::Undef, V::Int(250)], self::_one_sentence));
    rt::gset(n::G__cap, rt::def(&SIG__cap, vec![], self::_cap));
    rt::gset(n::G_A_THERE, rt::pattern(rt::k(K + 90 /* \\bthere\\b */), &V::Int(2))?);
    rt::gset(n::G_A_NOT_A_PLACE, rt::b(B::frozenset, &[rt::k(K + 91).clone()], &[])?);
    rt::gset(n::G_A_NAMED_PLACE, rt::pattern(rt::k(K + 92 /* \\b(?:in|to|at|from|visiting|visit)\\s+([a-z][\\w'-]*) */), &V::Int(2))?);
    rt::gset(n::G_A_REPEAT_LEAD, rt::pattern(rt::k(K + 93 /* ^same (?:as before|answer)\\b[^:]{0,40}: */), &V::Int(2))?);
    rt::gset(n::G_A_EXISTENTIAL_THERE, rt::pattern(rt::k(K + 94), &V::Int(2))?);
    rt::gset(n::G__the_place, rt::def(&SIG__the_place, vec![], self::_the_place));
    rt::gset(n::G__the_answer_about_the_place, rt::def(&SIG__the_answer_about_the_place, vec![], self::_the_answer_about_the_place));
    rt::gset(n::G__what_it_knows, rt::def(&SIG__what_it_knows, vec![], self::_what_it_knows));
    rt::gset(n::G__the_line_before, rt::def(&SIG__the_line_before, vec![], self::_the_line_before));
    rt::gset(n::G_place_pool, rt::def(&SIG_place_pool, vec![V::Undef, V::None, V::None], self::place_pool));
    rt::gset(n::G__food_above, rt::def(&SIG__food_above, vec![], self::_food_above));
    rt::gset(n::G_pool, rt::def(&SIG_pool, vec![V::Undef, V::None, V::None], self::pool));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
