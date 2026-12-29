//! Generated from `bot/memory/counts.py` by tools/py2rs.py.
//!
//! How many of a thing the person has, kept as a number and given back when they ask.
//!
//! "i have three brothers" was filed only as one person ("people": ["brother"]) with the number
//! dropped, so "how many brothers do i have" answered "I don't know enough to answer that honestly"
//! one turn after being told. Animals and children have readers of their own; this is every other
//! thing a person counts - brothers, sisters, cars, grandkids, cats they are about to get - and the
//! noun is whatever they said, not a list, so a count nobody has thought about yet is kept too.
//!
//! Nothing is answered unless the ask names a count the store holds, so a "how many" about the
//! world ("how many hours should i study") is left to the modules that know about it.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 307;
const K: u32 = 56619;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 24769;
    pub const G_string: u32 = 24770;
    pub const G_facts: u32 = 24771;
    pub const G_NUMBER_AHEAD: u32 = 24772;
    pub const G_THEY_HAVE: u32 = 24773;
    pub const G_MY_THREE: u32 = 24774;
    pub const G_CORRECTED: u32 = 24775;
    pub const G__SUBJECT_AFTER: u32 = 24776;
    pub const G_ASKING: u32 = 24777;
    pub const G_IRREGULAR: u32 = 24778;
    pub const G_THEIRS: u32 = 24779;
    pub const G_NOT_A_THING: u32 = 24780;
    pub const G_GROUP_NUMBER: u32 = 24781;
    pub const G__GROUP_TAIL: u32 = 24782;
    pub const G_GROUP_OF_US: u32 = 24783;
    pub const G_GROUP_CORRECTED: u32 = 24784;
    pub const G_GROUP_OF_FOUR: u32 = 24785;
    pub const G__GROUP_ASK_WORDS: u32 = 24786;
    pub const G__GROUP_POINTER: u32 = 24787;
    pub const G_GROUP_ASK: u32 = 24788;
    pub const G_GROUP_ASK_YOU: u32 = 24789;
    pub const G_BARE_GROUP_ASK: u32 = 24790;
    pub const G_BARE_COUNT_ASK: u32 = 24791;
    pub const G_GROUP: u32 = 24792;
    pub const G_TABLE_MEAL: u32 = 24793;
    pub const G__A_DAY: u32 = 24794;
    pub const G_BARE_NUMBER: u32 = 24795;
    pub const G_PARTY: u32 = 24796;
    pub const G_PARTY_ASK: u32 = 24797;
    pub const G_CHANGED: u32 = 24798;
    pub const G_CHANGED_BARE: u32 = 24799;
    pub const G_NOW_THE_NUMBER: u32 = 24800;
    pub const G_ONE_MORE: u32 = 24801;
    pub const G_ONE_LESS: u32 = 24802;
    pub const G_ABOUT_THE_HOUSE: u32 = 24803;
    pub const G_POINTS_AT_A_NUMBER: u32 = 24804;
    pub const G_PARTY_THING: u32 = 24805;
    pub const G_LOOK_BACK_FOR_A_MEAL: u32 = 24806;
    pub const G_BARE_PEOPLE: u32 = 24807;
    pub const G_A_MEAL_IN_THE_CHAT: u32 = 24808;
    pub const G_PHRASE_ENDS: u32 = 24809;
    pub const G_CHAT_JOINERS: u32 = 24810;
    pub const G_MAX_PHRASE: u32 = 24811;
    pub const G_VERB_IN_PHRASE: u32 = 24812;
    pub const G__many: u32 = 24813;
    pub const G__head: u32 = 24814;
    pub const G_RELATION_AHEAD: u32 = 24815;
    pub const G_A_PERSON_TAIL: u32 = 24816;
    pub const G__the_relation: u32 = 24817;
    pub const G__thing_of: u32 = 24818;
    pub const G__thing: u32 = 24819;
    pub const G__beds: u32 = 24820;
    pub const G_BEDS: u32 = 24821;
    pub const G_A_KIND_OF_PLACE: u32 = 24822;
    pub const G_A_MEASURE_WORD: u32 = 24823;
    pub const G__NUM_WORD: u32 = 24824;
    pub const G_NOT_A_COUNT: u32 = 24825;
    pub const G_A_RANGE_AROUND: u32 = 24826;
    pub const G__counted: u32 = 24827;
    pub const G__BIGGER_NUMBERS: u32 = 24828;
    pub const G__said_number: u32 = 24829;
    pub const G__the_group: u32 = 24830;
    pub const G__the_party: u32 = 24831;
    pub const G_A_TABLE_BOOKED: u32 = 24832;
    pub const G__the_chat_lines: u32 = 24833;
    pub const G__the_chat_feeds_people: u32 = 24834;
    pub const G_A_TABLE_CUE: u32 = 24835;
    pub const G__the_chat_sets_a_table: u32 = 24836;
    pub const G__the_bare_people: u32 = 24837;
    pub const G__the_number_put_right: u32 = 24838;
    pub const G_A_FIGURE: u32 = 24839;
    pub const G_SAID_AS_A_CHANGE: u32 = 24840;
    pub const G_POINTS_AT_THE_THING: u32 = 24841;
    pub const G_A_LABEL_IN_FRONT: u32 = 24842;
    pub const G_COUNTS_THE_THING_AFTER: u32 = 24843;
    pub const G_A_DUMMY_SUBJECT: u32 = 24844;
    pub const G_A_COPULA: u32 = 24845;
    pub const G__forms_of: u32 = 24846;
    pub const G__the_figure_counts_the_thing: u32 = 24847;
    pub const G__the_lines: u32 = 24848;
    pub const G__the_thing_in_hand: u32 = 24849;
    pub const G_WRONG_NUMBER_AFTER: u32 = 24850;
    pub const G__the_figure_that_stands: u32 = 24851;
    pub const G__a_figure_for_a_thing_the_chat_counts: u32 = 24852;
    pub const G_observe: u32 = 24853;
    pub const G_HOW_MANY: u32 = 24854;
    pub const G_NOT_THE_COUNT: u32 = 24855;
    pub const G_answer: u32 = 24856;
    pub const G__the_chat_books: u32 = 24857;
    pub const G__the_party_said_back: u32 = 24858;
    pub const G__the_group_said_back: u32 = 24859;
}


/// The number as a word up to twelve, as digits after that.
pub fn _many(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_n = a[0].clone();
    let mut v_word = V::Undef;
    let mut v_value = V::Undef;
    'l2: for x1 in rt::iter(&rt::method(&rt::g(crate::memory::facts::n::G_PET_COUNT_WORDS), "items", &[], &[])?)? {
        let w3 = x1;
        let u3 = rt::unpack(&w3, 2)?;
        v_word = u3[0].clone();
        v_value = u3[1].clone();
        if (rt::eq(&v_value, &v_n) && !rt::contains(&v_word, rt::k(K + 0 /*   */))?) {
            return Ok(v_word.clone());
        }
    }
    return Ok(rt::str(&v_n));
}
static SIG__many: rt::Sig = rt::Sig { name: "_many", params: &["n"], positional: 1, vararg: false, kwarg: false };

/// The thing a count is about: the last word of the phrase before it stops.
///
/// "two flat tyres" -> "tyres", "two spare bedrooms" -> "bedrooms", "5 missed calls" -> "calls",
/// but "two cats called milo and tom" -> "cats" and "three jars of jam" -> "jars". An adjective
/// nobody listed ("spare", "missed", "flat") used to become the thing counted, so "i have two
/// flat tyres" filed a count of flats and "how many flats do i have" answered "You've got two
/// flats." Reading the head of the phrase fixes that without a longer list of adjectives.
pub fn _head(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_after = a[0].clone();
    let mut v_phrase = V::Undef;
    let mut v_word = V::Undef;
    v_phrase = V::list(vec![]);
    'l6: for x4 in rt::iter(&rt::slice(&rt::split(&rt::lower(&rt::str(&{ let o5 = v_after.clone(); if rt::truthy(&o5) { o5 } else { rt::k(K + 1 /*  */).clone() } }))?)?, &V::None, &rt::g(n::G_MAX_PHRASE), &V::None)?)? {
        v_word = x4;
        v_word = rt::method(&v_word, "strip", &[rt::add(&rt::k(K + 2 /* !\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~ */).clone(), rt::k(K + 3 /* ’ */))?], &[])?;
        if (!rt::truthy(&rt::method(&v_word, "isalpha", &[], &[])?) || rt::contains(&rt::g(n::G_PHRASE_ENDS), &v_word)? || rt::contains(&rt::g(n::G_CHAT_JOINERS), &v_word)?) {
            break 'l6;
        }
        if rt::contains(&rt::g(crate::memory::facts::n::G_PET_COUNT_WORDS), &v_word)? {
            break 'l6;
        }
        if (rt::contains(&rt::g(n::G_VERB_IN_PHRASE), &v_word)? || rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 4).clone()], &[])?)) {
            break 'l6;
        }
        let _ = rt::method(&v_phrase, "append", &[v_word.clone()], &[])?;
    }
    return Ok(v_phrase.clone());
}
static SIG__head: rt::Sig = rt::Sig { name: "_head", params: &["after"], positional: 1, vararg: false, kwarg: false };

/// The singular thing a phrase counts, with the word that says which relation it is.
pub fn _the_relation(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    let mut v_thing = V::Undef;
    let mut v_before = V::Undef;
    if !rt::truthy(&v_phrase) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_thing = self::_thing(&[rt::index(&v_phrase, &V::Int(-1))?])?;
    if (!rt::truthy(&v_thing) || rt::lt(&V::int(rt::len(&v_phrase)?), &V::Int(2))?) {
        return Ok(v_thing.clone());
    }
    v_before = rt::index(&v_phrase, &V::Int(-2))?;
    if rt::contains(&rt::g(n::G_RELATION_AHEAD), &v_before)? {
        return Ok(rt::add(&rt::add(&v_before, rt::k(K + 0 /*   */))?, &v_thing)?);
    }
    if (rt::eq_str(&v_before, "great") && rt::truthy(&rt::method(&v_thing, "endswith", &[rt::g(n::G_A_PERSON_TAIL)], &[])?)) {
        return Ok(rt::add(rt::k(K + 6 /* great  */), &v_thing)?);
    }
    return Ok(v_thing.clone());
}
static SIG__the_relation: rt::Sig = rt::Sig { name: "_the_relation", params: &["phrase"], positional: 1, vararg: false, kwarg: false };

/// The singular of the thing the phrase asks about: its head, read the way it is filed.
pub fn _thing_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    return Ok(self::_the_relation(&[self::_head(&[v_phrase.clone()])?])?);
}
static SIG__thing_of: rt::Sig = rt::Sig { name: "_thing_of", params: &["phrase"], positional: 1, vararg: false, kwarg: false };

/// The singular of a counted noun, or "" when the word cannot be a count of things.
pub fn _thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    v_word = rt::method(&rt::lower(&rt::str(&{ let o7 = v_word.clone(); if rt::truthy(&o7) { o7 } else { rt::k(K + 1 /*  */).clone() } }))?, "strip", &[rt::k(K + 7 /* - */).clone()], &[])?;
    if (!rt::truthy(&v_word) || rt::contains(&rt::g(n::G_NOT_A_THING), &v_word)? || rt::lt(&V::int(rt::len(&v_word)?), &V::Int(3))?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if rt::contains(&rt::g(n::G_IRREGULAR), &v_word)? {
        return Ok(rt::index(&rt::g(n::G_IRREGULAR), &v_word)?);
    }
    if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 8 /* ies */).clone()], &[])?) && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(4))?) {
        return Ok(rt::add(&rt::slice(&v_word, &V::None, &V::Int(-3), &V::None)?, rt::k(K + 9 /* y */))?);
    }
    if rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 10).clone()], &[])?) {
        return Ok(rt::slice(&v_word, &V::None, &V::Int(-2), &V::None)?);
    }
    if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 11 /* s */).clone()], &[])?) && !rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 12).clone()], &[])?)) {
        return Ok(rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?);
    }
    return Ok(v_word.clone());
}
static SIG__thing: rt::Sig = rt::Sig { name: "_thing", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// How many bedrooms a phrase says the place has: "a 3 bed house" -> 3, or 0.
///
/// "3 bed", "three-bed" and "3 bedroom" all say how many bedrooms the place has. A line that
/// only says the number of bedrooms ("we have three bedrooms") is a count of bedrooms already,
/// so filing it here as well changes nothing.
pub fn _beds(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_rest = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_words = V::Undef;
    let mut v_match = V::Undef;
    let mut v_said = V::Undef;
    let mut v_number = V::Undef;
    let mut v_after = V::Undef;
    v_line = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o8 = v_rest.clone(); if rt::truthy(&o8) { o8 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    v_words = rt::split(&rt::lower(&v_line)?)?;
    'l10: for x9 in rt::iter(&rt::method(&rt::g(n::G_BEDS), "finditer", &[v_line.clone()], &[])?)? {
        v_match = x9;
        v_said = rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 13 /* n */).clone()], &[])?)?;
        v_number = if rt::truthy(&rt::method(&v_said, "isdigit", &[], &[])?) { rt::b(B::int, &[v_said.clone()], &[])? } else { rt::method(&rt::g(crate::memory::facts::n::G_PET_COUNT_WORDS), "get", &[v_said.clone(), V::Int(0)], &[])? };
        if !{ let c11_0 = V::Int(0); let c11_1 = v_number.clone(); rt::lt(&c11_0, &c11_1)? && { let c11_2 = V::Int(20); rt::le(&c11_1, &c11_2)? } } {
            continue 'l10;
        }
        v_after = rt::split(&rt::method(&rt::slice(&v_line, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?, "strip", &[rt::k(K + 2 /* !\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~ */).clone()], &[])?)?;
        if (rt::eq_str(&rt::strip(&rt::method(&v_match, "group", &[rt::k(K + 14 /* join */).clone()], &[])?)?, "-") || rt::truthy(&v_after) || { let mut r12 = false;
        'g12: for x13 in rt::iter(&v_words)? {
        let v_word = x13;
        if rt::contains(&rt::g(n::G_A_KIND_OF_PLACE), &v_word)? { r12 = true; break 'g12; }
        }
r12 }) {
            return Ok(v_number.clone());
        }
    }
    return Ok(V::Int(0));
}
static SIG__beds: rt::Sig = rt::Sig { name: "_beds", params: &["rest"], positional: 1, vararg: false, kwarg: false };

/// {thing: number} for the counts in one possession phrase.
pub fn _counted(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_rest = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_match = V::Undef;
    let mut v_window = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_said = V::Undef;
    let mut v_number = V::Undef;
    v_found = V::dict(rt::Dict::default());
    v_rest = rt::str(&{ let o15 = v_rest.clone(); if rt::truthy(&o15) { o15 } else { rt::k(K + 1 /*  */).clone() } });
    'l17: for x16 in rt::iter(&rt::method(&rt::g(n::G_NUMBER_AHEAD), "finditer", &[rt::add(rt::k(K + 0 /*   */), &v_rest)?], &[])?)? {
        v_match = x16;
        v_window = rt::slice(&v_rest, &rt::b(B::max, &[V::Int(0), rt::sub(&rt::method(&v_match, "start", &[rt::k(K + 13 /* n */).clone()], &[])?, &V::Int(16))?], &[])?, &rt::add(&rt::method(&v_match, "end", &[rt::k(K + 15 /* who */).clone()], &[])?, &V::Int(12))?, &V::None)?;
        if rt::truthy(&rt::method(&rt::g(n::G_A_RANGE_AROUND), "search", &[v_window.clone()], &[])?) {
            continue 'l17;
        }
        v_tail = rt::slice(&v_rest, &rt::sub(&rt::method(&v_match, "start", &[rt::k(K + 15 /* who */).clone()], &[])?, &V::Int(1))?, &V::None, &V::None)?;
        if rt::contains(&v_tail, rt::k(K + 16 /* , */))? {
            v_tail = rt::index(&rt::method(&v_tail, "split", &[rt::k(K + 16 /* , */).clone(), V::Int(1)], &[])?, &V::Int(0))?;
        }
        v_phrase = self::_head(&[v_tail.clone()])?;
        if { let mut r18 = false;
        'g18: for x19 in rt::iter(&v_phrase)? {
        let v_word = x19;
        if rt::contains(&rt::g(n::G_NOT_A_THING), &v_word)? { r18 = true; break 'g18; }
        }
r18 } {
            continue 'l17;
        }
        v_thing = self::_the_relation(&[v_phrase.clone()])?;
        if (!rt::truthy(&v_thing) || rt::contains(&rt::g(n::G_THEIRS), &v_thing)? || rt::contains(&rt::g(n::G_THEIRS), &rt::index(&rt::split(&v_thing)?, &V::Int(-1))?)?) {
            continue 'l17;
        }
        if (rt::gt(&V::int(rt::len(&v_phrase)?), &V::Int(1))? && rt::contains(&rt::g(n::G_A_MEASURE_WORD), &rt::index(&v_phrase, &V::Int(0))?)?) {
            continue 'l17;
        }
        v_said = rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 13 /* n */).clone()], &[])?)?;
        v_number = if rt::truthy(&rt::method(&v_said, "isdigit", &[], &[])?) { rt::b(B::int, &[v_said.clone()], &[])? } else { rt::method(&rt::g(crate::memory::facts::n::G_PET_COUNT_WORDS), "get", &[v_said.clone(), V::Int(0)], &[])? };
        if rt::gt(&v_number, &V::Int(0))? {
            let w20 = v_number.clone();
            rt::set_index(&v_found, &v_thing, w20)?;
        }
    }
    return Ok(v_found.clone());
}
static SIG__counted: rt::Sig = rt::Sig { name: "_counted", params: &["rest"], positional: 1, vararg: false, kwarg: false };

/// The number a phrase names: "8", "eight", "twenty", "a couple of". 0 when it names none.
pub fn _said_number(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_found = V::Undef;
    v_said = rt::strip(&rt::lower(&rt::str(&{ let o21 = v_said.clone(); if rt::truthy(&o21) { o21 } else { rt::k(K + 1 /*  */).clone() } }))?)?;
    if rt::truthy(&rt::method(&v_said, "isdigit", &[], &[])?) {
        return Ok(rt::b(B::int, &[v_said.clone()], &[])?);
    }
    v_found = rt::get(&rt::g(crate::memory::facts::n::G_PET_COUNT_WORDS), &v_said)?;
    if rt::isa(&v_found, &[B::int]) {
        return Ok(v_found.clone());
    }
    return Ok(rt::method(&rt::g(n::G__BIGGER_NUMBERS), "get", &[v_said.clone(), V::Int(0)], &[])?);
}
static SIG__said_number: rt::Sig = rt::Sig { name: "_said_number", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// How many people the line says are in their group, or 0 when it says nothing of the sort.
pub fn _the_group(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_pattern = V::Undef;
    let mut v_match = V::Undef;
    let mut v_number = V::Undef;
    'l23: for x22 in rt::iter(&V::tuple(vec![rt::g(n::G_GROUP_OF_US), rt::g(n::G_GROUP_OF_FOUR), rt::g(n::G_GROUP_CORRECTED)]))? {
        v_pattern = x22;
        'l25: for x24 in rt::iter(&rt::method(&v_pattern, "finditer", &[v_said.clone()], &[])?)? {
            v_match = x24;
            v_number = self::_said_number(&[{ let o27 = rt::method(&v_match, "group", &[rt::k(K + 13 /* n */).clone()], &[])?; if rt::truthy(&o27) { o27 } else { { let o26 = rt::method(&v_match, "group", &[rt::k(K + 18 /* n2 */).clone()], &[])?; if rt::truthy(&o26) { o26 } else { rt::method(&v_match, "group", &[rt::k(K + 17 /* n3 */).clone()], &[])? } } } }])?;
            if rt::gt(&v_number, &V::Int(0))? {
                return Ok(v_number.clone());
            }
        }
    }
    return Ok(V::Int(0));
}
static SIG__the_group: rt::Sig = rt::Sig { name: "_the_group", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// How many people the line says are coming, or 0 when it says nothing of the sort.
pub fn _the_party(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_number = V::Undef;
    'l29: for x28 in rt::iter(&rt::method(&rt::g(n::G_PARTY), "finditer", &[v_said.clone()], &[])?)? {
        v_match = x28;
        v_number = self::_said_number(&[{ let o35 = rt::method(&v_match, "group", &[rt::k(K + 13 /* n */).clone()], &[])?; if rt::truthy(&o35) { o35 } else { { let o34 = rt::method(&v_match, "group", &[rt::k(K + 18 /* n2 */).clone()], &[])?; if rt::truthy(&o34) { o34 } else { { let o33 = rt::method(&v_match, "group", &[rt::k(K + 17 /* n3 */).clone()], &[])?; if rt::truthy(&o33) { o33 } else { { let o32 = rt::method(&v_match, "group", &[rt::k(K + 22 /* n4 */).clone()], &[])?; if rt::truthy(&o32) { o32 } else { { let o31 = rt::method(&v_match, "group", &[rt::k(K + 21 /* n5 */).clone()], &[])?; if rt::truthy(&o31) { o31 } else { { let o30 = rt::method(&v_match, "group", &[rt::k(K + 20 /* n6 */).clone()], &[])?; if rt::truthy(&o30) { o30 } else { rt::method(&v_match, "group", &[rt::k(K + 19 /* n7 */).clone()], &[])? } } } } } } } } } } } }])?;
        if rt::gt(&v_number, &V::Int(0))? {
            return Ok(v_number.clone());
        }
    }
    return Ok(V::Int(0));
}
static SIG__the_party: rt::Sig = rt::Sig { name: "_the_party", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The lines of this chat a count is read from: the plan it holds and its last turns.
pub fn _the_chat_lines(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_lines = V::Undef;
    v_lines = V::list(vec![rt::str(&{ let o36 = rt::get(&{ let o38 = rt::get(&{ let o40 = v_memory.clone(); if rt::truthy(&o40) { o40 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 23 /* user */))?; if rt::truthy(&o38) { o38 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 24 /* plan */))?; if rt::truthy(&o36) { o36 } else { rt::k(K + 1 /*  */).clone() } })]);
    let z41 = rt::slice(&V::list({ let mut l42: Vec<V> = Vec::new();
    for x43 in rt::iter(&{ let o44 = rt::get(&{ let o46 = v_memory.clone(); if rt::truthy(&o46) { o46 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 25 /* turns */))?; if rt::truthy(&o44) { o44 } else { V::list(vec![]) } })? {
    let v_turn = x43;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l42.push(rt::str(&{ let o47 = rt::get(&v_turn, rt::k(K + 23 /* user */))?; if rt::truthy(&o47) { o47 } else { rt::k(K + 1 /*  */).clone() } }));
    }
l42 }), &rt::neg(&rt::g(n::G_LOOK_BACK_FOR_A_MEAL))?, &V::None, &V::None)?;
    rt::iadd(&mut v_lines, &z41)?;
    return Ok(v_lines.clone());
}
static SIG__the_chat_lines: rt::Sig = rt::Sig { name: "_the_chat_lines", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Whether this chat has said what the people are for: a meal, a cake, a party being given.
pub fn _the_chat_feeds_people(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    return Ok(V::Bool({ let mut r48 = false;
    'g48: for x49 in rt::iter(&self::_the_chat_lines(&[v_memory.clone()])?)? {
    let v_line = x49;
    if rt::truthy(&rt::method(&rt::g(n::G_A_MEAL_IN_THE_CHAT), "search", &[v_line.clone()], &[])?) { r48 = true; break 'g48; }
    }
r48 }));
}
static SIG__the_chat_feeds_people: rt::Sig = rt::Sig { name: "_the_chat_feeds_people", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Whether this chat has a table for people at all: a meal said, a booking, or people coming.
pub fn _the_chat_sets_a_table(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_lines = V::Undef;
    v_lines = self::_the_chat_lines(&[v_memory.clone()])?;
    return Ok(V::Bool({ let mut r50 = false;
    'g50: for x51 in rt::iter(&v_lines)? {
    let v_line = x51;
    if (rt::truthy(&rt::method(&rt::g(n::G_A_MEAL_IN_THE_CHAT), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_TABLE_BOOKED), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_TABLE_CUE), "search", &[v_line.clone()], &[])?)) { r50 = true; break 'g50; }
    }
r50 }));
}
static SIG__the_chat_sets_a_table: rt::Sig = rt::Sig { name: "_the_chat_sets_a_table", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// How many people a line says with no word for what they are for, or 0.
pub fn _the_bare_people(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_number = V::Undef;
    'l53: for x52 in rt::iter(&rt::method(&rt::g(n::G_BARE_PEOPLE), "finditer", &[v_said.clone()], &[])?)? {
        v_match = x52;
        v_number = self::_said_number(&[rt::method(&v_match, "group", &[rt::k(K + 13 /* n */).clone()], &[])?])?;
        if rt::gt(&v_number, &V::Int(0))? {
            return Ok(v_number.clone());
        }
    }
    return Ok(V::Int(0));
}
static SIG__the_bare_people: rt::Sig = rt::Sig { name: "_the_bare_people", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The number a line puts right, when the chat already holds the number at the table.
///
/// "we booked a table for 6 on friday" then "make it 8": the second line has no noun for the
/// count to hang on, so it is only a correction because the chat already has a number to
/// correct. Nothing is read when the chat holds none - "make it 8" on its own is not a
/// headcount - and nothing is read for the house they live in, which is a different number.
pub fn _the_number_put_right(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_held = V::Undef;
    let mut v_held_party = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_match = V::Undef;
    let mut v_number = V::Undef;
    v_held = rt::get(&{ let o55 = rt::get(&{ let o57 = v_memory.clone(); if rt::truthy(&o57) { o57 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 23 /* user */))?; if rt::truthy(&o55) { o55 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 26 /* how_many */))?;
    v_held_party = if rt::isa(&v_held, &[B::dict]) { rt::get(&v_held, &rt::g(n::G_PARTY_THING))? } else { V::None };
    if (!rt::isa(&v_held_party, &[B::int]) || rt::le(&v_held_party, &V::Int(0))?) {
        return Ok(V::Int(0));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_ABOUT_THE_HOUSE), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Int(0));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_ONE_MORE), "match", &[v_said.clone()], &[])?) {
        return Ok(rt::add(&v_held_party, &V::Int(1))?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_ONE_LESS), "match", &[v_said.clone()], &[])?) {
        return Ok(if rt::gt(&v_held_party, &V::Int(1))? { rt::sub(&v_held_party, &V::Int(1))? } else { V::Int(0) });
    }
    'l59: for x58 in rt::iter(&V::tuple(vec![rt::g(n::G_CHANGED_BARE), rt::g(n::G_NOW_THE_NUMBER)]))? {
        v_pattern = x58;
        'l61: for x60 in rt::iter(&rt::method(&v_pattern, "finditer", &[v_said.clone()], &[])?)? {
            v_match = x60;
            v_number = self::_said_number(&[rt::method(&v_match, "group", &[rt::k(K + 13 /* n */).clone()], &[])?])?;
            if rt::gt(&v_number, &V::Int(0))? {
                return Ok(v_number.clone());
            }
        }
    }
    return Ok(V::Int(0));
}
static SIG__the_number_put_right: rt::Sig = rt::Sig { name: "_the_number_put_right", params: &["said", "memory"], positional: 2, vararg: false, kwarg: false };

/// The words the person may say the thing with: its singular and its plural.
pub fn _forms_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_forms = V::Undef;
    let mut v_plural = V::Undef;
    let mut v_single = V::Undef;
    v_thing = rt::str(&{ let o62 = v_thing.clone(); if rt::truthy(&o62) { o62 } else { rt::k(K + 1 /*  */).clone() } });
    if !rt::truthy(&v_thing) {
        return Ok(rt::b(B::frozenset, &[], &[])?);
    }
    v_forms = rt::set(vec![v_thing.clone(), rt::add(&v_thing, rt::k(K + 11 /* s */))?, rt::add(&v_thing, rt::k(K + 27 /* es */))?])?;
    'l64: for x63 in rt::iter(&rt::method(&rt::g(n::G_IRREGULAR), "items", &[], &[])?)? {
        let w65 = x63;
        let u65 = rt::unpack(&w65, 2)?;
        v_plural = u65[0].clone();
        v_single = u65[1].clone();
        if rt::eq(&v_single, &v_thing) {
            let _ = rt::method(&v_forms, "add", &[v_plural.clone()], &[])?;
        }
    }
    return Ok(rt::b(B::frozenset, &[v_forms.clone()], &[])?);
}
static SIG__forms_of: rt::Sig = rt::Sig { name: "_forms_of", params: &["thing"], positional: 1, vararg: false, kwarg: false };

/// Whether the line says the figure is the count of `thing`, and not of something else.
///
/// A figure in a line is the count of the thing in hand only when the line puts the two
/// together. Everything else is a figure of its own: a name ("number 9"), a measurement ("20
/// degrees"), a time ("its 2 now", "half 5"), a price. One rule, read here, because every
/// shape of it was moving the count: the nights of a Rome trip became 9, then 5, then 2, and the
/// ask that follows ("how many nights was it") gave back the bus number.
pub fn _the_figure_counts_the_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_match = a[1].clone();
    let mut v_after_word = a[2].clone();
    let mut v_thing = a[3].clone();
    let mut v_before = V::Undef;
    let mut v_front = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_first = V::Undef;
    v_before = rt::method(&rt::slice(&v_said, &V::None, &rt::method(&v_match, "start", &[rt::k(K + 13 /* n */).clone()], &[])?, &V::None)?, "strip", &[rt::add(&rt::k(K + 2 /* !\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~ */).clone(), rt::k(K + 0 /*   */))?], &[])?;
    v_front = if rt::truthy(&v_before) { rt::method(&rt::lower(&rt::index(&rt::split(&v_before)?, &V::Int(-1))?)?, "strip", &[rt::k(K + 2 /* !\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~ */).clone()], &[])? } else { rt::k(K + 1 /*  */).clone() };
    if rt::contains(&rt::g(n::G_A_LABEL_IN_FRONT), &v_front)? {
        return Ok(V::Bool(false));
    }
    v_subject = rt::method(&rt::g(n::G_A_COPULA), "search", &[v_before.clone()], &[])?;
    if (rt::truthy(&v_subject) && !rt::contains(&self::_forms_of(&[v_thing.clone()])?, &rt::lower(&rt::method(&v_subject, "group", &[rt::k(K + 28 /* subj */).clone()], &[])?)?)? && !rt::contains(rt::k(K + 29), &rt::lower(&rt::method(&v_subject, "group", &[rt::k(K + 28 /* subj */).clone()], &[])?)?)?) {
        return Ok(V::Bool(false));
    }
    if !rt::contains(&self::_forms_of(&[v_thing.clone()])?, &v_after_word)? {
        v_first = if rt::truthy(&rt::split(&v_said)?) { rt::method(&rt::lower(&rt::index(&rt::split(&v_said)?, &V::Int(0))?)?, "strip", &[rt::k(K + 2 /* !\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~ */).clone()], &[])? } else { rt::k(K + 1 /*  */).clone() };
        if rt::contains(&rt::g(n::G_A_DUMMY_SUBJECT), &v_first)? {
            return Ok(V::Bool(false));
        }
    }
    if (rt::contains(&rt::g(n::G_COUNTS_THE_THING_AFTER), &v_after_word)? || !rt::truthy(&v_after_word)) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::contains(&self::_forms_of(&[v_thing.clone()])?, &v_after_word)?));
}
static SIG__the_figure_counts_the_thing: rt::Sig = rt::Sig { name: "_the_figure_counts_the_thing", params: &["said", "match", "after_word", "thing"], positional: 4, vararg: false, kwarg: false };

/// The person's own lines, oldest first, as the store keeps them.
pub fn _the_lines(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_said = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 25 /* turns */))? } else { V::None };
    v_said = V::list(vec![]);
    'l67: for x66 in rt::iter(&if rt::isa(&v_turns, &[B::list]) { v_turns.clone() } else { rt::k(K + 30).clone() })? {
        v_turn = x66;
        v_line = if rt::isa(&v_turn, &[B::dict]) { rt::str(&{ let o68 = rt::get(&{ let o70 = v_turn.clone(); if rt::truthy(&o70) { o70 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 23 /* user */))?; if rt::truthy(&o68) { o68 } else { rt::k(K + 1 /*  */).clone() } }) } else { rt::k(K + 1 /*  */).clone() };
        if rt::truthy(&rt::strip(&v_line)?) {
            let _ = rt::method(&v_said, "append", &[v_line.clone()], &[])?;
        }
    }
    return Ok(v_said.clone());
}
static SIG__the_lines: rt::Sig = rt::Sig { name: "_the_lines", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The thing the last numbered line named, when the chat keeps a count of it.
pub fn _the_thing_in_hand(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_held = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_thing = V::Undef;
    'l72: for x71 in rt::iter(&rt::b(B::reversed, &[self::_the_lines(&[v_memory.clone()])?], &[])?)? {
        v_line = x71;
        'l74: for x73 in rt::iter(&self::_counted(&[v_line.clone()])?)? {
            v_thing = x73;
            if rt::isa(&rt::get(&v_held, &v_thing)?, &[B::int]) {
                return Ok(v_thing.clone());
            }
        }
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__the_thing_in_hand: rt::Sig = rt::Sig { name: "_the_thing_in_hand", params: &["memory", "held"], positional: 2, vararg: false, kwarg: false };

/// The line up to the word that pushes a number aside, so the number that stands is read.
pub fn _the_figure_that_stands(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_kept = V::Undef;
    v_match = rt::method(&rt::g(n::G_WRONG_NUMBER_AFTER), "search", &[v_said.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(v_said.clone());
    }
    v_kept = rt::strip(&rt::slice(&v_said, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?)?;
    return Ok(if rt::truthy(&rt::method(&rt::g(n::G_A_FIGURE), "search", &[v_kept.clone()], &[])?) { v_kept.clone() } else { v_said.clone() });
}
static SIG__the_figure_that_stands: rt::Sig = rt::Sig { name: "_the_figure_that_stands", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// {thing: number} for a figure said again, with the thing this chat already counts.
///
/// `already` is the counts the readers above found in this line. When they found one, the bare
/// figure is not read again: "no, the 5 of us" is a group of five, and reading its figure a second
/// time by way of the thing in hand filed it over the nights the chat was planning.
pub fn _a_figure_for_a_thing_the_chat_counts(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_already = a[2].clone();
    let mut v_held = V::Undef;
    let mut v_figures = V::Undef;
    let mut v_number = V::Undef;
    let mut v_named = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_match = V::Undef;
    let mut v_after = V::Undef;
    let mut v_word = V::Undef;
    v_held = rt::get(&{ let o76 = rt::get(&{ let o78 = v_memory.clone(); if rt::truthy(&o78) { o78 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 23 /* user */))?; if rt::truthy(&o76) { o76 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 26 /* how_many */))?;
    if (!rt::isa(&v_held, &[B::dict]) || !rt::truthy(&v_held)) {
        return Ok(V::dict(rt::Dict::default()));
    }
    if (rt::contains(&v_said, rt::k(K + 31 /* ? */))? || rt::truthy(&rt::method(&rt::g(n::G_ASKING), "match", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NOT_THE_COUNT), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::dict(rt::Dict::default()));
    }
    v_said = self::_the_figure_that_stands(&[v_said.clone()])?;
    v_figures = V::list({ let mut l81: Vec<V> = Vec::new();
    for x82 in rt::iter(&rt::method(&rt::g(n::G_A_FIGURE), "finditer", &[v_said.clone()], &[])?)? {
    let v_match = x82;
    l81.push(rt::method(&v_match, "group", &[rt::k(K + 13 /* n */).clone()], &[])?);
    }
l81 });
    if !rt::eq(&V::int(rt::len(&v_figures)?), &V::Int(1)) {
        return Ok(V::dict(rt::Dict::default()));
    }
    v_number = self::_said_number(&[rt::index(&v_figures, &V::Int(0))?])?;
    if rt::le(&v_number, &V::Int(0))? {
        return Ok(V::dict(rt::Dict::default()));
    }
    v_named = V::list({ let mut l85: Vec<V> = Vec::new();
    for x86 in rt::iter(&self::_counted(&[v_said.clone()])?)? {
    let v_thing = x86;
    if !rt::contains(&v_held, &v_thing)? { continue; }
    l85.push(v_thing.clone());
    }
l85 });
    if rt::truthy(&v_named) {
        v_thing = rt::index(&v_named, &V::Int(0))?;
    } else {
        if (rt::truthy(&rt::method(&rt::g(n::G_POINTS_AT_THE_THING), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_SAID_AS_A_CHANGE), "search", &[v_said.clone()], &[])?)) {
            v_match = rt::method(&rt::g(n::G_A_FIGURE), "search", &[v_said.clone()], &[])?;
            v_after = rt::method(&rt::slice(&v_said, &rt::method(&v_match, "end", &[rt::k(K + 13 /* n */).clone()], &[])?, &V::None, &V::None)?, "strip", &[rt::add(&rt::k(K + 2 /* !\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~ */).clone(), rt::k(K + 0 /*   */))?], &[])?;
            v_word = if rt::truthy(&v_after) { rt::lower(&rt::index(&rt::split(&v_after)?, &V::Int(0))?)? } else { rt::k(K + 1 /*  */).clone() };
            v_word = rt::method(&v_word, "strip", &[rt::k(K + 2 /* !\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~ */).clone()], &[])?;
            if rt::truthy(&v_already) {
                return Ok(V::dict(rt::Dict::default()));
            }
            if (rt::contains(&rt::g(n::G_NOT_A_THING), &v_word)? || rt::contains(&rt::g(n::G_NOT_A_COUNT), &v_word)?) {
                return Ok(V::dict(rt::Dict::default()));
            }
            v_thing = self::_the_thing_in_hand(&[v_memory.clone(), v_held.clone()])?;
            if !rt::truthy(&self::_the_figure_counts_the_thing(&[v_said.clone(), v_match.clone(), v_word.clone(), v_thing.clone()])?) {
                return Ok(V::dict(rt::Dict::default()));
            }
        } else {
            return Ok(V::dict(rt::Dict::default()));
        }
    }
    if (!rt::truthy(&v_thing) || rt::eq(&rt::get(&v_held, &v_thing)?, &v_number)) {
        return Ok(V::dict(rt::Dict::default()));
    }
    return Ok({ let mut d92 = rt::Dict::default();
rt::dict_put(&mut d92, v_thing.clone(), v_number.clone())?;
V::dict(d92) });
}
static SIG__a_figure_for_a_thing_the_chat_counts: rt::Sig = rt::Sig { name: "_a_figure_for_a_thing_the_chat_counts", params: &["said", "memory", "already"], positional: 3, vararg: false, kwarg: false };

/// Keep how many of a thing the line says they have.
///
/// "i have three brothers" -> memory["user"]["how_many"]["brother"] = 3. A count is a fact like
/// any other, so it is filed where the store files facts, and it is the number that is new: a
/// later line that changes it ("no, four brothers") files the new one.
pub fn observe(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_counts = V::Undef;
    let mut v_beds = V::Undef;
    let mut v_group = V::Undef;
    let mut v_party = V::Undef;
    let mut v_held_party = V::Undef;
    let mut v_put_right = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_match = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_number = V::Undef;
    let mut v_user = V::Undef;
    let mut v_held = V::Undef;
    if (!rt::isa(&v_text, &[B::str]) || !rt::isa(&v_memory, &[B::dict])) {
        return Ok(V::None);
    }
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&v_text)?], &[])?;
    if (!rt::truthy(&v_said) || rt::truthy(&rt::method(&rt::g(n::G_ASKING), "match", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_counts = V::dict(rt::Dict::default());
    v_beds = self::_beds(&[v_said.clone()])?;
    if rt::truthy(&v_beds) {
        let w94 = v_beds.clone();
        rt::set_index(&v_counts, rt::k(K + 32 /* bedroom */), w94)?;
    }
    v_group = self::_the_group(&[v_said.clone()])?;
    if rt::truthy(&v_group) {
        let w95 = v_group.clone();
        rt::set_index(&v_counts, &rt::g(n::G_GROUP), w95)?;
    }
    v_party = self::_the_party(&[v_said.clone()])?;
    if rt::truthy(&v_party) {
        let w96 = v_party.clone();
        rt::set_index(&v_counts, &rt::g(n::G_PARTY_THING), w96)?;
    } else {
        if rt::truthy(&self::_the_number_put_right(&[v_said.clone(), v_memory.clone()])?) {
            let w97 = self::_the_number_put_right(&[v_said.clone(), v_memory.clone()])?;
            rt::set_index(&v_counts, &rt::g(n::G_PARTY_THING), w97)?;
        } else {
            if (rt::truthy(&self::_the_chat_feeds_people(&[v_memory.clone()])?) && rt::truthy(&self::_the_bare_people(&[v_said.clone()])?)) {
                let w98 = self::_the_bare_people(&[v_said.clone()])?;
                rt::set_index(&v_counts, &rt::g(n::G_PARTY_THING), w98)?;
            } else {
                if (rt::truthy(&v_group) && rt::truthy(&rt::method(&rt::g(n::G_CHANGED), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_ABOUT_THE_HOUSE), "search", &[v_said.clone()], &[])?)) {
                    v_held_party = rt::get(&{ let o100 = rt::get(&{ let o102 = rt::get(&v_memory, rt::k(K + 23 /* user */))?; if rt::truthy(&o102) { o102 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 26 /* how_many */))?; if rt::truthy(&o100) { o100 } else { V::dict(rt::Dict::default()) } }, &rt::g(n::G_PARTY_THING))?;
                    if rt::isa(&v_held_party, &[B::int]) {
                        let w103 = v_group.clone();
                        rt::set_index(&v_counts, &rt::g(n::G_PARTY_THING), w103)?;
                    }
                }
            }
        }
    }
    v_put_right = rt::method(&rt::g(n::G_CORRECTED), "match", &[v_said.clone()], &[])?;
    if rt::truthy(&v_put_right) {
        let _ = rt::method(&v_counts, "update", &[self::_counted(&[rt::method(&v_put_right, "group", &[V::Int(1)], &[])?])?], &[])?;
    }
    'l105: for x104 in rt::iter(&V::tuple(vec![rt::g(n::G_THEY_HAVE), rt::g(n::G_MY_THREE)]))? {
        v_pattern = x104;
        'l107: for x106 in rt::iter(&rt::method(&v_pattern, "finditer", &[v_said.clone()], &[])?)? {
            v_match = x106;
            v_rest = rt::method(&v_match, "group", &[rt::k(K + 33 /* rest */).clone()], &[])?;
            'l109: for x108 in rt::iter(&rt::method(&self::_counted(&[v_rest.clone()])?, "items", &[], &[])?)? {
                let w110 = x108;
                let u110 = rt::unpack(&w110, 2)?;
                v_thing = u110[0].clone();
                v_number = u110[1].clone();
                let _ = rt::method(&v_counts, "setdefault", &[v_thing.clone(), v_number.clone()], &[])?;
            }
        }
    }
    'l112: for x111 in rt::iter(&rt::method(&self::_a_figure_for_a_thing_the_chat_counts(&[v_said.clone(), v_memory.clone(), v_counts.clone()])?, "items", &[], &[])?)? {
        let w113 = x111;
        let u113 = rt::unpack(&w113, 2)?;
        v_thing = u113[0].clone();
        v_number = u113[1].clone();
        let _ = rt::method(&v_counts, "setdefault", &[v_thing.clone(), v_number.clone()], &[])?;
    }
    if !rt::truthy(&v_counts) {
        return Ok(V::None);
    }
    v_user = rt::get(&v_memory, rt::k(K + 23 /* user */))?;
    if !rt::isa(&v_user, &[B::dict]) {
        let q114 = V::dict(rt::Dict::default());
        v_user = q114.clone();
        let w116 = q114.clone();
        rt::set_index(&v_memory, rt::k(K + 23 /* user */), w116)?;
    }
    v_held = rt::get(&v_user, rt::k(K + 26 /* how_many */))?;
    if !rt::isa(&v_held, &[B::dict]) {
        v_held = V::dict(rt::Dict::default());
    }
    'l119: for x118 in rt::iter(&rt::method(&v_counts, "items", &[], &[])?)? {
        let w120 = x118;
        let u120 = rt::unpack(&w120, 2)?;
        v_thing = u120[0].clone();
        v_number = u120[1].clone();
        if !rt::eq(&rt::get(&v_held, &v_thing)?, &v_number) {
            let w121 = v_number.clone();
            rt::set_index(&v_held, &v_thing, w121)?;
        }
    }
    let w122 = v_held.clone();
    rt::set_index(&v_user, rt::k(K + 26 /* how_many */), w122)?;
    Ok(V::None)
}
static SIG_observe: rt::Sig = rt::Sig { name: "observe", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The number of a thing they asked the count of, or None when the store holds no count.
pub fn answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_held = V::Undef;
    let mut v_low = V::Undef;
    let mut v_of_you = V::Undef;
    let mut v_number = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_of_the_group = V::Undef;
    let mut v_match = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_counted = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_many = V::Undef;
    let mut v_said = V::Undef;
    let mut v_missing = V::Undef;
    if (!rt::isa(&v_text, &[B::str]) || !rt::truthy(&rt::get(&v_memory, rt::k(K + 23 /* user */))?)) {
        return Ok(V::None);
    }
    v_held = rt::get(&rt::index(&v_memory, rt::k(K + 23 /* user */))?, rt::k(K + 26 /* how_many */))?;
    if (!rt::isa(&v_held, &[B::dict]) || !rt::truthy(&v_held)) {
        return Ok(V::None);
    }
    v_low = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&v_text))?)?], &[])?;
    if rt::truthy(&rt::method(&rt::g(n::G_NOT_THE_COUNT), "search", &[v_low.clone()], &[])?) {
        return Ok(V::None);
    }
    v_of_you = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_GROUP_ASK_YOU), "search", &[v_low.clone()], &[])?));
    if (rt::truthy(&rt::method(&rt::g(n::G_GROUP_ASK), "search", &[v_low.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_BARE_GROUP_ASK), "search", &[v_low.clone()], &[])?) || rt::truthy(&v_of_you)) {
        v_number = rt::get(&v_held, &rt::g(n::G_GROUP))?;
        if (rt::isa(&v_number, &[B::int]) && rt::gt(&v_number, &V::Int(0))?) {
            return Ok(self::_the_group_said_back(&[v_number.clone()])?);
        }
        if rt::truthy(&v_of_you) {
            return Ok(V::None);
        }
        v_number = rt::get(&v_held, &rt::g(n::G_PARTY_THING))?;
        if (rt::isa(&v_number, &[B::int]) && rt::gt(&v_number, &V::Int(0))?) {
            return Ok(self::_the_party_said_back(&[v_number.clone(), v_low.clone(), v_memory.clone(), V::Bool(rt::contains(&v_low, rt::k(K + 34 /* of us */))?)])?);
        }
    }
    if rt::truthy(&rt::method(&rt::g(n::G_PARTY_ASK), "search", &[v_low.clone()], &[])?) {
        v_number = rt::get(&v_held, &rt::g(n::G_PARTY_THING))?;
        if (rt::isa(&v_number, &[B::int]) && rt::gt(&v_number, &V::Int(0))? && rt::truthy(&self::_the_chat_sets_a_table(&[v_memory.clone()])?)) {
            return Ok(self::_the_party_said_back(&[v_number.clone(), v_low.clone(), v_memory.clone(), V::Bool(false)])?);
        }
        v_number = rt::get(&v_held, &rt::g(n::G_GROUP))?;
        if (rt::isa(&v_number, &[B::int]) && rt::gt(&v_number, &V::Int(0))? && rt::truthy(&rt::method(&rt::g(n::G_POINTS_AT_A_NUMBER), "search", &[v_low.clone()], &[])?)) {
            return Ok(self::_the_party_said_back(&[v_number.clone(), v_low.clone(), v_memory.clone(), V::Bool(true)])?);
        }
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_BARE_COUNT_ASK), "search", &[v_low.clone()], &[])?) {
        'l124: for x123 in rt::iter(&V::tuple(vec![V::tuple(vec![rt::g(n::G_PARTY_THING), V::Bool(false)]), V::tuple(vec![rt::g(n::G_GROUP), V::Bool(true)])]))? {
            let w125 = x123;
            let u125 = rt::unpack(&w125, 2)?;
            v_thing = u125[0].clone();
            v_of_the_group = u125[1].clone();
            v_number = rt::get(&v_held, &v_thing)?;
            if (rt::isa(&v_number, &[B::int]) && rt::gt(&v_number, &V::Int(0))?) {
                return Ok(self::_the_party_said_back(&[v_number.clone(), v_low.clone(), v_memory.clone(), v_of_the_group.clone()])?);
            }
        }
        return Ok(V::None);
    }
    v_match = rt::method(&rt::g(n::G_HOW_MANY), "search", &[rt::add(rt::k(K + 0 /*   */), &v_low)?], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_asked = V::list(vec![self::_thing_of(&[rt::method(&v_match, "group", &[rt::k(K + 35 /* what */).clone()], &[])?])?]);
    if rt::truthy(&rt::method(&v_match, "group", &[rt::k(K + 36 /* also */).clone()], &[])?) {
        let _ = rt::method(&v_asked, "append", &[self::_thing_of(&[rt::method(&v_match, "group", &[rt::k(K + 36 /* also */).clone()], &[])?])?], &[])?;
    }
    v_asked = V::list({ let mut l126: Vec<V> = Vec::new();
    for x127 in rt::iter(&v_asked)? {
    let v_thing = x127;
    if !rt::truthy(&v_thing) { continue; }
    l126.push(v_thing.clone());
    }
l126 });
    if !rt::truthy(&v_asked) {
        return Ok(V::None);
    }
    v_counted = V::list({ let mut l128: Vec<V> = Vec::new();
    for x129 in rt::iter(&v_asked)? {
    let v_thing = x129;
    if !rt::isa(&rt::get(&v_held, &v_thing)?, &[B::int]) { continue; }
    l128.push(V::tuple(vec![v_thing.clone(), rt::index(&v_held, &v_thing)?]));
    }
l128 });
    if !rt::truthy(&v_counted) {
        return Ok(V::None);
    }
    v_parts = V::list(vec![]);
    'l131: for x130 in rt::iter(&v_counted)? {
        let w132 = x130;
        let u132 = rt::unpack(&w132, 2)?;
        v_thing = u132[0].clone();
        v_number = u132[1].clone();
        v_many = if rt::eq(&v_number, &V::Int(1)) { v_thing.clone() } else { rt::add(&v_thing, rt::k(K + 11 /* s */))? };
        if (rt::contains(&rt::method(&rt::g(n::G_IRREGULAR), "values", &[], &[])?, &v_thing)? && !rt::eq(&v_number, &V::Int(1))) {
            v_many = rt::index(&V::list({ let mut l133: Vec<V> = Vec::new();
            for x134 in rt::iter(&rt::method(&rt::g(n::G_IRREGULAR), "items", &[], &[])?)? {
            let u135 = rt::unpack(&x134, 2)?;
            let v_plural = u135[0].clone();
            let v_one = u135[1].clone();
            if !rt::eq(&v_one, &v_thing) { continue; }
            l133.push(v_plural.clone());
            }
l133 }), &V::Int(0))?;
        }
        let _ = rt::method(&v_parts, "append", &[rt::add(&rt::add(&self::_many(&[v_number.clone()])?, rt::k(K + 0 /*   */))?, &v_many)?], &[])?;
    }
    v_said = if rt::eq(&V::int(rt::len(&v_parts)?), &V::Int(1)) { rt::index(&v_parts, &V::Int(0))? } else { rt::add(&rt::add(&rt::method(rt::k(K + 37 /*  and  */), "join", &[rt::slice(&v_parts, &V::None, &V::Int(-1), &V::None)?], &[])?, rt::k(K + 37 /*  and  */))?, &rt::index(&v_parts, &V::Int(-1))?)? };
    if rt::lt(&V::int(rt::len(&v_counted)?), &V::int(rt::len(&v_asked)?))? {
        v_missing = V::list({ let mut l136: Vec<V> = Vec::new();
        for x137 in rt::iter(&v_asked)? {
        let v_thing = x137;
        if !!rt::isa(&rt::get(&v_held, &v_thing)?, &[B::int]) { continue; }
        l136.push(v_thing.clone());
        }
l136 });
        return Ok(rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 38 /* You've got  */), &v_said)?, rt::k(K + 39 /*  - I've not been told how many  */))?, &rt::index(&v_missing, &V::Int(0))?)?, rt::k(K + 40 /* s you have. */))?);
    }
    return Ok(rt::add(&rt::add(rt::k(K + 38 /* You've got  */), &v_said)?, rt::k(K + 41 /* . */))?);
}
static SIG_answer: rt::Sig = rt::Sig { name: "answer", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether the plan the chat is on is a booking, so a table is the thing to say back.
pub fn _the_chat_books(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_user = V::Undef;
    let mut v_plans = V::Undef;
    v_user = { let o139 = rt::get(&{ let o141 = v_memory.clone(); if rt::truthy(&o141) { o141 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 23 /* user */))?; if rt::truthy(&o139) { o139 } else { V::dict(rt::Dict::default()) } };
    v_plans = rt::b(B::list, &[{ let o142 = rt::get(&v_user, rt::k(K + 42 /* plans */))?; if rt::truthy(&o142) { o142 } else { V::list(vec![]) } }], &[])?;
    if rt::truthy(&rt::get(&v_user, rt::k(K + 24 /* plan */))?) {
        let _ = rt::method(&v_plans, "append", &[rt::get(&v_user, rt::k(K + 24 /* plan */))?], &[])?;
    }
    return Ok(V::Bool({ let mut r143 = false;
    'g143: for x144 in rt::iter(&v_plans)? {
    let v_plan = x144;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 43 /* \\b(?:book|booked|booking|reserv\\w*|table)\\b */).clone(), rt::lower(&rt::str(&v_plan))?], &[])?) { r143 = true; break 'g143; }
    }
r143 }));
}
static SIG__the_chat_books: rt::Sig = rt::Sig { name: "_the_chat_books", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The number of people they are cooking for, said back in their own terms.
///
/// "and how many people" eight turns into a roast is answered "Eight people, you said." - the
/// number belongs to the plan the chat is on, so nothing is asked for again. The noun follows the
/// ask ("how many guests" gets "Eight guests"), and a chat that asks twice gets a second wording
/// rather than the same sentence twice.
pub fn _the_party_said_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_number = a[0].clone();
    let mut v_low = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_of_the_group = a[3].clone();
    let mut v_many = V::Undef;
    let mut v_plain = V::Undef;
    let mut v_said = V::Undef;
    let mut v_noun = V::Undef;
    v_many = self::_many(&[v_number.clone()])?;
    if rt::truthy(&v_of_the_group) {
        v_plain = rt::add(&rt::add(rt::k(K + 44 /* You said  */), &v_many)?, rt::k(K + 45 /*  of you. */))?;
        v_said = V::set({ let mut t145 = rt::Set::default();
        for x146 in rt::iter(&{ let o147 = rt::get(&{ let o149 = v_memory.clone(); if rt::truthy(&o149) { o149 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 25 /* turns */))?; if rt::truthy(&o147) { o147 } else { V::list(vec![]) } })? {
        let v_turn = x146;
        if !rt::isa(&v_turn, &[B::dict]) { continue; }
        let y145 = rt::str(&{ let o150 = rt::get(&v_turn, rt::k(K + 46 /* bot */))?; if rt::truthy(&o150) { o150 } else { rt::k(K + 1 /*  */).clone() } });
        rt::set_put(&mut t145, y145)?;
        }
t145 });
        return Ok(if rt::contains(&v_said, &v_plain)? { rt::add(&rt::add(rt::k(K + 47 /* Still  */), &v_many)?, rt::k(K + 45 /*  of you. */))? } else { v_plain.clone() });
    }
    if rt::contains(&v_low, rt::k(K + 48 /* guest */))? {
        v_noun = if rt::eq(&v_number, &V::Int(1)) { rt::k(K + 48 /* guest */).clone() } else { rt::k(K + 49 /* guests */).clone() };
    } else {
        if rt::contains(&v_low, rt::k(K + 50 /* adult */))? {
            v_noun = if rt::eq(&v_number, &V::Int(1)) { rt::k(K + 50 /* adult */).clone() } else { rt::k(K + 51 /* adults */).clone() };
        } else {
            if ((rt::contains(&v_low, rt::k(K + 52 /* book */))? || rt::contains(&v_low, rt::k(K + 53 /* table */))? || rt::contains(&v_low, rt::k(K + 54 /* reserv */))?) && rt::truthy(&self::_the_chat_books(&[v_memory.clone()])?)) {
                return Ok(rt::add(&rt::add(rt::k(K + 55 /* The table is for  */), &v_many)?, rt::k(K + 41 /* . */))?);
            } else {
                v_noun = if rt::eq(&v_number, &V::Int(1)) { rt::k(K + 56 /* person */).clone() } else { rt::k(K + 57 /* people */).clone() };
            }
        }
    }
    v_plain = rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 44 /* You said  */), &v_many)?, rt::k(K + 0 /*   */))?, &v_noun)?, rt::k(K + 41 /* . */))?;
    v_said = V::set({ let mut t151 = rt::Set::default();
    for x152 in rt::iter(&{ let o153 = rt::get(&{ let o155 = v_memory.clone(); if rt::truthy(&o155) { o155 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 25 /* turns */))?; if rt::truthy(&o153) { o153 } else { V::list(vec![]) } })? {
    let v_turn = x152;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    let y151 = rt::str(&{ let o156 = rt::get(&v_turn, rt::k(K + 46 /* bot */))?; if rt::truthy(&o156) { o156 } else { rt::k(K + 1 /*  */).clone() } });
    rt::set_put(&mut t151, y151)?;
    }
t151 });
    if rt::contains(&v_said, &v_plain)? {
        return Ok(rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 47 /* Still  */), &v_many)?, rt::k(K + 0 /*   */))?, &v_noun)?, rt::k(K + 41 /* . */))?);
    }
    return Ok(v_plain.clone());
}
static SIG__the_party_said_back: rt::Sig = rt::Sig { name: "_the_party_said_back", params: &["number", "low", "memory", "of_the_group"], positional: 4, vararg: false, kwarg: false };

/// The size of the group, said the way a person would say it back.
pub fn _the_group_said_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_number = a[0].clone();
    if rt::eq(&v_number, &V::Int(1)) {
        return Ok(rt::k(K + 58 /* Just you, then. */).clone());
    }
    if rt::eq(&v_number, &V::Int(2)) {
        return Ok(rt::k(K + 59 /* The two of you, then. */).clone());
    }
    return Ok(rt::add(&rt::add(rt::k(K + 60 /* There are  */), &self::_many(&[v_number.clone()])?)?, rt::k(K + 45 /*  of you. */))?);
}
static SIG__the_group_said_back: rt::Sig = rt::Sig { name: "_the_group_said_back", params: &["number"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_facts, rt::import_from(crate::memory::ID, "facts")?);
    rt::gset(n::G_NUMBER_AHEAD, rt::pattern(rt::k(K + 61), &V::Int(2))?);
    rt::gset(n::G_THEY_HAVE, rt::pattern(rt::k(K + 62), &V::Int(2))?);
    rt::gset(n::G_MY_THREE, rt::pattern(rt::k(K + 63), &V::Int(2))?);
    rt::gset(n::G_CORRECTED, rt::pattern(rt::k(K + 64), &V::Int(2))?);
    rt::gset(n::G__SUBJECT_AFTER, rt::k(K + 65).clone());
    rt::gset(n::G_ASKING, rt::pattern(&rt::add(&rt::add(rt::k(K + 66), &rt::g_checked(n::G__SUBJECT_AFTER, "_SUBJECT_AFTER")?)?, rt::k(K + 67 /* |how|what|which|who|when|where|why)\\b */))?, &V::Int(2))?);
    rt::gset(n::G_IRREGULAR, rt::k(K + 68).clone());
    rt::gset(n::G_THEIRS, rt::b(B::frozenset, &[rt::split(rt::k(K + 69))?], &[])?);
    rt::gset(n::G_NOT_A_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 70))?], &[])?);
    rt::gset(n::G_GROUP_NUMBER, rt::k(K + 71).clone());
    rt::gset(n::G__GROUP_TAIL, rt::k(K + 72).clone());
    rt::gset(n::G_GROUP_OF_US, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 73), &rt::g_checked(n::G_GROUP_NUMBER, "GROUP_NUMBER")?)?, rt::k(K + 74 /* )\\s+of us\\b */))?, &rt::g_checked(n::G__GROUP_TAIL, "_GROUP_TAIL")?)?, rt::k(K + 75))?, &rt::g_checked(n::G_GROUP_NUMBER, "GROUP_NUMBER")?)?, rt::k(K + 76 /* )\\s+(?:people|persons?)\\b */))?, &rt::g_checked(n::G__GROUP_TAIL, "_GROUP_TAIL")?)?, rt::k(K + 77))?, &rt::g_checked(n::G_GROUP_NUMBER, "GROUP_NUMBER")?)?, rt::k(K + 74 /* )\\s+of us\\b */))?, &rt::g_checked(n::G__GROUP_TAIL, "_GROUP_TAIL")?)?, &V::Int(2))?);
    rt::gset(n::G_GROUP_CORRECTED, rt::pattern(&rt::add(&rt::add(rt::k(K + 78), &rt::g_checked(n::G_GROUP_NUMBER, "GROUP_NUMBER")?)?, rt::k(K + 74 /* )\\s+of us\\b */))?, &V::Int(2))?);
    rt::gset(n::G_GROUP_OF_FOUR, rt::pattern(&rt::add(&rt::add(rt::k(K + 79 /* \\b(?:family|household)\\s+of\\s+(?P<n> */), &rt::g_checked(n::G_GROUP_NUMBER, "GROUP_NUMBER")?)?, rt::k(K + 80 /* )\\b(?!\\s+[a-z]) */))?, &V::Int(2))?);
    rt::gset(n::G__GROUP_ASK_WORDS, rt::k(K + 81).clone());
    rt::gset(n::G__GROUP_POINTER, rt::k(K + 82).clone());
    rt::gset(n::G__GROUP_TAIL, rt::add(&rt::add(&rt::g_checked(n::G__GROUP_ASK_WORDS, "_GROUP_ASK_WORDS")?, rt::k(K + 83 /* | */))?, &rt::g_checked(n::G__GROUP_POINTER, "_GROUP_POINTER")?)?);
    rt::gset(n::G_GROUP_ASK, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 84 /* \\bhow many of us(?:\\s+(?: */), &rt::g_checked(n::G__GROUP_TAIL, "_GROUP_TAIL")?)?, rt::k(K + 85 /* ))*\\s*[?.!]*$|\\bhow many people(?:\\s+(?: */))?, &rt::g_checked(n::G__GROUP_TAIL, "_GROUP_TAIL")?)?, rt::k(K + 86))?, &V::Int(2))?);
    rt::gset(n::G_GROUP_ASK_YOU, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 87 /* \\bhow many of (?:you|u)(?:\\s+(?: */), &rt::g_checked(n::G__GROUP_ASK_WORDS, "_GROUP_ASK_WORDS")?)?, rt::k(K + 83 /* | */))?, &rt::g_checked(n::G__GROUP_POINTER, "_GROUP_POINTER")?)?, rt::k(K + 88))?, &V::Int(2))?);
    rt::gset(n::G_BARE_GROUP_ASK, rt::pattern(rt::k(K + 89), &V::Int(2))?);
    rt::gset(n::G_BARE_COUNT_ASK, rt::pattern(rt::k(K + 90), &V::Int(2))?);
    rt::gset(n::G_GROUP, rt::k(K + 91 /* us */).clone());
    rt::gset(n::G_TABLE_MEAL, rt::k(K + 92).clone());
    rt::gset(n::G__A_DAY, rt::k(K + 93).clone());
    rt::gset(n::G_BARE_NUMBER, rt::add(&rt::g_checked(n::G_GROUP_NUMBER, "GROUP_NUMBER")?, rt::k(K + 94))?);
    let mut y157 = rt::g_checked(n::G_BARE_NUMBER, "BARE_NUMBER")?;
    let z157 = rt::k(K + 95).clone();
    rt::iadd(&mut y157, &z157)?;
    rt::gset(n::G_BARE_NUMBER, y157);
    rt::gset(n::G_PARTY, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 96), &rt::g_checked(n::G_GROUP_NUMBER, "GROUP_NUMBER")?)?, rt::k(K + 97))?, &rt::g_checked(n::G_GROUP_NUMBER, "GROUP_NUMBER")?)?, rt::k(K + 98))?, &rt::g_checked(n::G_GROUP_NUMBER, "GROUP_NUMBER")?)?, rt::k(K + 99))?, &rt::g_checked(n::G_GROUP_NUMBER, "GROUP_NUMBER")?)?, rt::k(K + 100 /* )\\s+of us\\s+(?:on|this|next)\\s+(?:the\\s+)?(?: */))?, &rt::g_checked(n::G__A_DAY, "_A_DAY")?)?, rt::k(K + 101))?, &rt::g_checked(n::G_GROUP_NUMBER, "GROUP_NUMBER")?)?, rt::k(K + 102))?, &rt::g_checked(n::G_GROUP_NUMBER, "GROUP_NUMBER")?)?, rt::k(K + 103))?, &rt::g_checked(n::G_TABLE_MEAL, "TABLE_MEAL")?)?, rt::k(K + 104 /* )\\b[^.?!]{0,24}?\\bfor\\s+(?:the\\s+|just\\s+|only\\s+)?(?P<n5> */))?, &rt::g_checked(n::G_BARE_NUMBER, "BARE_NUMBER")?)?, rt::k(K + 105))?, &V::Int(2))?);
    rt::gset(n::G_PARTY_ASK, rt::pattern(rt::k(K + 106), &V::Int(2))?);
    rt::gset(n::G_CHANGED, rt::pattern(rt::k(K + 107), &V::Int(2))?);
    rt::gset(n::G_CHANGED_BARE, rt::pattern(&rt::add(&rt::add(rt::k(K + 108), &rt::g_checked(n::G_GROUP_NUMBER, "GROUP_NUMBER")?)?, rt::k(K + 109))?, &V::Int(2))?);
    rt::gset(n::G_NOW_THE_NUMBER, rt::pattern(&rt::add(&rt::add(rt::k(K + 110 /* \\b(?:we|there)\\s*(?:'s|'re|re|are|is|s)?\\s+(?:now\\s+)?(?P<n> */), &rt::g_checked(n::G_GROUP_NUMBER, "GROUP_NUMBER")?)?, rt::k(K + 111 /* )\\s+(?:of us\\s+)?now\\b */))?, &V::Int(2))?);
    rt::gset(n::G_ONE_MORE, rt::pattern(rt::k(K + 112), &V::Int(2))?);
    rt::gset(n::G_ONE_LESS, rt::pattern(rt::k(K + 113), &V::Int(2))?);
    rt::gset(n::G_ABOUT_THE_HOUSE, rt::pattern(rt::k(K + 114), &V::Int(2))?);
    rt::gset(n::G_POINTS_AT_A_NUMBER, rt::pattern(rt::k(K + 115), &V::Int(2))?);
    rt::gset(n::G_PARTY_THING, rt::k(K + 56 /* person */).clone());
    rt::gset(n::G_LOOK_BACK_FOR_A_MEAL, V::Int(6));
    rt::gset(n::G_BARE_PEOPLE, rt::pattern(&rt::add(&rt::add(rt::k(K + 116), &rt::g_checked(n::G_BARE_NUMBER, "BARE_NUMBER")?)?, rt::k(K + 117 /* )\\s+(?:people|persons?|guests?|adults?|heads?|folk)\\b */))?, &V::Int(2))?);
    rt::gset(n::G_A_MEAL_IN_THE_CHAT, rt::pattern(&rt::add(&rt::add(rt::k(K + 118 /* \\b(?: */), &rt::g_checked(n::G_TABLE_MEAL, "TABLE_MEAL")?)?, rt::k(K + 119))?, &V::Int(2))?);
    rt::gset(n::G_PHRASE_ENDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 120))?], &[])?);
    rt::gset(n::G_CHAT_JOINERS, rt::b(B::frozenset, &[rt::split(rt::k(K + 121 /* n nd */))?], &[])?);
    rt::gset(n::G_MAX_PHRASE, V::Int(3));
    rt::gset(n::G_VERB_IN_PHRASE, rt::b(B::frozenset, &[rt::split(rt::k(K + 122))?], &[])?);
    rt::gset(n::G__many, rt::def(&SIG__many, vec![], self::_many));
    rt::gset(n::G__head, rt::def(&SIG__head, vec![], self::_head));
    rt::gset(n::G_RELATION_AHEAD, rt::b(B::frozenset, &[rt::k(K + 123).clone()], &[])?);
    rt::gset(n::G_A_PERSON_TAIL, rt::k(K + 124).clone());
    rt::gset(n::G__the_relation, rt::def(&SIG__the_relation, vec![], self::_the_relation));
    rt::gset(n::G__thing_of, rt::def(&SIG__thing_of, vec![], self::_thing_of));
    rt::gset(n::G__thing, rt::def(&SIG__thing, vec![], self::_thing));
    rt::gset(n::G__beds, rt::def(&SIG__beds, vec![], self::_beds));
    rt::gset(n::G_BEDS, rt::pattern(&rt::add(&rt::add(rt::k(K + 125 /* \\b(?P<n> */), &rt::g_checked(n::G_GROUP_NUMBER, "GROUP_NUMBER")?)?, rt::k(K + 126 /* )\\s*(?P<join>-?)\\s*bed(?:room)?s?\\b */))?, &V::Int(2))?);
    rt::gset(n::G_A_KIND_OF_PLACE, rt::b(B::frozenset, &[rt::split(rt::k(K + 127))?], &[])?);
    rt::gset(n::G_A_MEASURE_WORD, rt::b(B::frozenset, &[rt::split(rt::k(K + 128 /* bed beds bedroom bedrooms */))?], &[])?);
    rt::gset(n::G__NUM_WORD, rt::k(K + 129).clone());
    rt::gset(n::G_NOT_A_COUNT, rt::b(B::frozenset, &[rt::split(rt::k(K + 130))?], &[])?);
    rt::gset(n::G_A_RANGE_AROUND, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 131 /* \\bbetween\\b[^.!?]{0,14}? */), &rt::g_checked(n::G__NUM_WORD, "_NUM_WORD")?)?, rt::k(K + 132 /* [^.!?]{0,10}?\\band\\b| */))?, &rt::g_checked(n::G__NUM_WORD, "_NUM_WORD")?)?, rt::k(K + 133 /* \\s*(?:-|\\u2013|to|or)\\s* */))?, &rt::g_checked(n::G__NUM_WORD, "_NUM_WORD")?)?, &V::Int(2))?);
    rt::gset(n::G__counted, rt::def(&SIG__counted, vec![], self::_counted));
    rt::gset(n::G__BIGGER_NUMBERS, rt::k(K + 134).clone());
    rt::gset(n::G__said_number, rt::def(&SIG__said_number, vec![], self::_said_number));
    rt::gset(n::G__the_group, rt::def(&SIG__the_group, vec![], self::_the_group));
    rt::gset(n::G__the_party, rt::def(&SIG__the_party, vec![], self::_the_party));
    rt::gset(n::G_A_TABLE_BOOKED, rt::pattern(rt::k(K + 135), &V::Int(2))?);
    rt::gset(n::G__the_chat_lines, rt::def(&SIG__the_chat_lines, vec![], self::_the_chat_lines));
    rt::gset(n::G__the_chat_feeds_people, rt::def(&SIG__the_chat_feeds_people, vec![], self::_the_chat_feeds_people));
    rt::gset(n::G_A_TABLE_CUE, rt::pattern(&rt::add(&rt::add(rt::k(K + 136), &rt::g_checked(n::G_GROUP_NUMBER, "GROUP_NUMBER")?)?, rt::k(K + 137 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G__the_chat_sets_a_table, rt::def(&SIG__the_chat_sets_a_table, vec![], self::_the_chat_sets_a_table));
    rt::gset(n::G__the_bare_people, rt::def(&SIG__the_bare_people, vec![], self::_the_bare_people));
    rt::gset(n::G__the_number_put_right, rt::def(&SIG__the_number_put_right, vec![], self::_the_number_put_right));
    rt::gset(n::G_A_FIGURE, rt::pattern(&rt::add(&rt::add(rt::k(K + 125 /* \\b(?P<n> */), &rt::g_checked(n::G_GROUP_NUMBER, "GROUP_NUMBER")?)?, rt::k(K + 137 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G_SAID_AS_A_CHANGE, rt::pattern(rt::k(K + 138), &V::Int(2))?);
    rt::gset(n::G_POINTS_AT_THE_THING, rt::pattern(rt::k(K + 139 /* \\bof (?:them|those|these|it)\\b */), &V::Int(2))?);
    rt::gset(n::G_A_LABEL_IN_FRONT, rt::b(B::frozenset, &[rt::split(rt::k(K + 140))?], &[])?);
    rt::gset(n::G_COUNTS_THE_THING_AFTER, rt::b(B::frozenset, &[rt::split(rt::k(K + 141))?], &[])?);
    rt::gset(n::G_A_DUMMY_SUBJECT, rt::b(B::frozenset, &[rt::split(rt::k(K + 142 /* its it's it thats that's theres there's */))?], &[])?);
    rt::gset(n::G_A_COPULA, rt::pattern(rt::k(K + 143 /* \\b(?P<subj>[a-z][a-z'-]*)\\s+(?:is|are|was|were|be|being)\\s*$ */), &V::Int(2))?);
    rt::gset(n::G__forms_of, rt::def(&SIG__forms_of, vec![], self::_forms_of));
    rt::gset(n::G__the_figure_counts_the_thing, rt::def(&SIG__the_figure_counts_the_thing, vec![], self::_the_figure_counts_the_thing));
    rt::gset(n::G__the_lines, rt::def(&SIG__the_lines, vec![], self::_the_lines));
    rt::gset(n::G__the_thing_in_hand, rt::def(&SIG__the_thing_in_hand, vec![], self::_the_thing_in_hand));
    rt::gset(n::G_WRONG_NUMBER_AFTER, rt::pattern(rt::k(K + 144), &V::Int(2))?);
    rt::gset(n::G__the_figure_that_stands, rt::def(&SIG__the_figure_that_stands, vec![], self::_the_figure_that_stands));
    rt::gset(n::G__a_figure_for_a_thing_the_chat_counts, rt::def(&SIG__a_figure_for_a_thing_the_chat_counts, vec![V::Undef, V::Undef, rt::k(K + 30).clone()], self::_a_figure_for_a_thing_the_chat_counts));
    rt::gset(n::G_observe, rt::def(&SIG_observe, vec![], self::observe));
    rt::gset(n::G_HOW_MANY, rt::pattern(rt::k(K + 145), &V::Int(2))?);
    rt::gset(n::G_NOT_THE_COUNT, rt::pattern(rt::k(K + 146 /* \\b(?:should|could|would|might|may|can|will)\\b */), &V::Int(2))?);
    rt::gset(n::G_answer, rt::def(&SIG_answer, vec![], self::answer));
    rt::gset(n::G__the_chat_books, rt::def(&SIG__the_chat_books, vec![], self::_the_chat_books));
    rt::gset(n::G__the_party_said_back, rt::def(&SIG__the_party_said_back, vec![V::Undef, V::Undef, V::None, V::Bool(false)], self::_the_party_said_back));
    rt::gset(n::G__the_group_said_back, rt::def(&SIG__the_group_said_back, vec![], self::_the_group_said_back));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
