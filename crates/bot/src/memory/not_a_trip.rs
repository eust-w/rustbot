//! Generated from `bot/memory/not_a_trip.py` by tools/py2rs.py.
//!
//! Whether a "going to ..." line is going anywhere at all.
//!
//! Every "going to" line was read as a trip: the words after "to" became the place, and the person
//! was asked about it as if they were packing.
//!
//!     im thinking of going back to uni next year  ->  "Uni, lovely. When is it?"
//!     im going to start a small business          ->  "Start, lovely. When is it?"
//!
//! Nobody is going anywhere: one is a decision to weigh, and the other is a doing. The place is the
//! code that happens to follow "to", and both of these are what a noun phrase cannot be:
//!
//! - a determiner after the first word says that word is a verb - "start a small business" cannot be
//!   a place called Start, because a place does not put "a" after its own name ("the Lake District"
//!   keeps its "the" in front, which is where a determiner belongs);
//! - a particle after it says the same thing. "think about it" and "save up first" are a verb and its
//!   particle, and the words after "to" are read as a place word for word: "Think About It, lovely.
//!   When is it?". The particles here are the ones no place name uses - "upon", "on" and "of" are
//!   absent because Stratford upon Avon, Henley on Thames and the isle of wight are journeys, and
//!   "in" is absent for "Barton in the Clay";
//! - a verb of the body or the feelings after "to" is the doing itself, and nobody asks when a
//!   person is going to cry: "im going to cry", "im going to throw up", "im going to die of
//!   embarrassment" were answered "Cry, lovely. When is it?" and "Die of Embarrassment - nice.
//!   When are you going?". A place is never a bare verb, so one word is enough to know;
//! - a place of ordinary life is not a trip. School, work, the gym and the shops are already known
//!   here, and uni, college and the nursery are the same errand: going back to one of those is not a
//!   holiday and nobody wants their month asked about.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 340;
const K: u32 = 59701;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 27176;
    pub const G_DETERMINER: u32 = 27177;
    pub const G_BELONGS_TO_THE_PLACE: u32 = 27178;
    pub const G_PARTICLE: u32 = 27179;
    pub const G_DOING_AFTER_TO: u32 = 27180;
    pub const G_ORDINARY: u32 = 27181;
    pub const G_DOING: u32 = 27182;
    pub const G_a_doing_after_to: u32 = 27183;
    pub const G_a_place_of_ordinary_life: u32 = 27184;
    pub const G_not_a_destination: u32 = 27185;
    pub const G_A_PERSON: u32 = 27186;
    pub const G_VISIT_TO: u32 = 27187;
    pub const G_THEIR_PERSON: u32 = 27188;
    pub const G__the_person_in: u32 = 27189;
    pub const G_a_person: u32 = 27190;
    pub const G_GOING_BEFORE: u32 = 27191;
    pub const G_FILLER_BEFORE: u32 = 27192;
    pub const G_IN_A_CARING_PLACE: u32 = 27193;
    pub const G_the_visit: u32 = 27194;
}


/// True when the words after "to" are a verb and its object ("start a small business").
pub fn a_doing_after_to(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_going_words = a[0].clone();
    let mut v_kept = V::Undef;
    let mut v_first = V::Undef;
    let mut v_second = V::Undef;
    v_kept = V::list({ let mut l1: Vec<V> = Vec::new();
    for x2 in rt::iter(&v_going_words)? {
    let v_word = x2;
    if !!rt::contains(rt::k(K + 0), &rt::method(&rt::str(&v_word), "strip", &[rt::k(K + 1 /*  ,.;:!?'’ */).clone()], &[])?)? { continue; }
    l1.push(v_word.clone());
    }
l1 });
    if (rt::truthy(&v_kept) && rt::contains(&rt::g(n::G_BELONGS_TO_THE_PLACE), &rt::method(&rt::lower(&rt::index(&v_kept, &V::Int(0))?)?, "strip", &[rt::k(K + 2 /*  ,.;:!? */).clone()], &[])?)?) {
        v_kept = rt::slice(&v_kept, &V::Int(1), &V::None, &V::None)?;
    }
    if !rt::truthy(&v_kept) {
        return Ok(V::Bool(false));
    }
    v_first = rt::method(&rt::lower(&rt::index(&v_kept, &V::Int(0))?)?, "strip", &[rt::k(K + 1 /*  ,.;:!?'’ */).clone()], &[])?;
    if (rt::contains(&rt::g(n::G_DOING_AFTER_TO), &v_first)? || rt::contains(&rt::g(n::G_DOING), &v_first)?) {
        return Ok(V::Bool(true));
    }
    if rt::lt(&V::int(rt::len(&v_kept)?), &V::Int(2))? {
        return Ok(V::Bool(false));
    }
    v_second = rt::method(&rt::lower(&rt::index(&v_kept, &V::Int(1))?)?, "strip", &[rt::k(K + 1 /*  ,.;:!?'’ */).clone()], &[])?;
    return Ok(V::Bool((rt::contains(&rt::g(n::G_DETERMINER), &v_second)? || rt::contains(&rt::g(n::G_PARTICLE), &v_second)?)));
}
static SIG_a_doing_after_to: rt::Sig = rt::Sig { name: "a_doing_after_to", params: &["going_words"], positional: 1, vararg: false, kwarg: false };

/// True when the place is where the person already goes, not somewhere they are going.
pub fn a_place_of_ordinary_life(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_place = a[0].clone();
    let mut v_words = V::Undef;
    v_words = V::list({ let mut l3: Vec<V> = Vec::new();
    for x4 in rt::iter(&rt::method(&rt::str(&{ let o5 = v_place.clone(); if rt::truthy(&o5) { o5 } else { rt::k(K + 3 /*  */).clone() } }), "split", &[rt::k(K + 4 /*   */).clone()], &[])?)? {
    let v_word = x4;
    l3.push(rt::method(&rt::lower(&v_word)?, "strip", &[rt::k(K + 1 /*  ,.;:!?'’ */).clone()], &[])?);
    }
l3 });
    v_words = V::list({ let mut l6: Vec<V> = Vec::new();
    for x7 in rt::iter(&v_words)? {
    let v_word = x7;
    if !rt::truthy(&v_word) { continue; }
    l6.push(v_word.clone());
    }
l6 });
    if (rt::truthy(&v_words) && rt::contains(&rt::g(n::G_BELONGS_TO_THE_PLACE), &rt::index(&v_words, &V::Int(0))?)?) {
        v_words = rt::slice(&v_words, &V::Int(1), &V::None, &V::None)?;
    }
    return Ok(V::Bool((rt::truthy(&v_words) && rt::contains(&rt::g(n::G_ORDINARY), &rt::index(&v_words, &V::Int(0))?)?)));
}
static SIG_a_place_of_ordinary_life: rt::Sig = rt::Sig { name: "a_place_of_ordinary_life", params: &["place"], positional: 1, vararg: false, kwarg: false };

/// True when a "going to ..." line names a doing or an everyday place, not a trip.
pub fn not_a_destination(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_going_words = a[0].clone();
    let mut v_place = a[1].clone();
    return Ok({ let o8 = self::a_doing_after_to(&[v_going_words.clone()])?; if rt::truthy(&o8) { o8 } else { self::a_place_of_ordinary_life(&[v_place.clone()])? } });
}
static SIG_not_a_destination: rt::Sig = rt::Sig { name: "not_a_destination", params: &["going_words", "place"], positional: 2, vararg: false, kwarg: false };

/// Who a match names, said the way the trip reader stores a place: "my brothers", "my in laws",
/// "my parents house". The possessive in front is what makes it a person ("my kids school"), and
/// the answer says it back as theirs.
pub fn _the_person_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_found = a[0].clone();
    let mut v_who = V::Undef;
    let mut v_said = V::Undef;
    let mut v_thing = V::Undef;
    v_who = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::method(&v_found, "group", &[rt::k(K + 5 /* person */).clone()], &[])?)?)?], &[])?;
    if rt::truthy(&rt::method(&v_who, "startswith", &[rt::k(K + 6 /* in */).clone()], &[])?) {
        v_who = rt::k(K + 7 /* in-laws */).clone();
    }
    v_said = rt::add(&rt::add(&rt::lower(&rt::method(&v_found, "group", &[rt::k(K + 8 /* own */).clone()], &[])?)?, rt::k(K + 4 /*   */))?, &v_who)?;
    v_thing = rt::lower(&{ let o9 = rt::get(&rt::method(&v_found, "groupdict", &[], &[])?, rt::k(K + 9 /* thing */))?; if rt::truthy(&o9) { o9 } else { rt::k(K + 3 /*  */).clone() } })?;
    return Ok(if rt::truthy(&v_thing) { rt::add(&rt::add(&v_said, rt::k(K + 4 /*   */))?, &v_thing)? } else { v_said.clone() });
}
static SIG__the_person_in: rt::Sig = rt::Sig { name: "_the_person_in", params: &["found"], positional: 1, vararg: false, kwarg: false };

/// The person when a destination is only a person ("my aunts"), or "" when it is a place.
pub fn a_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_place = a[0].clone();
    let mut v_found = V::Undef;
    v_found = rt::method(&rt::g(n::G_THEIR_PERSON), "match", &[rt::str(&{ let o10 = v_place.clone(); if rt::truthy(&o10) { o10 } else { rt::k(K + 3 /*  */).clone() } })], &[])?;
    return Ok(if rt::truthy(&v_found) { self::_the_person_in(&[v_found.clone()])? } else { rt::k(K + 3 /*  */).clone() });
}
static SIG_a_person: rt::Sig = rt::Sig { name: "a_person", params: &["place"], positional: 1, vararg: false, kwarg: false };

/// The person a line is going to see, or "" when the words after "to" name a place.
///
/// "im going to my sisters on saturday" goes nowhere called My Sisters, and "we are going to my in
/// laws" is not a trip to Laws. Only a destination that ends at the person counts: "im going to my
/// sisters in spain" is a journey to Spain, and the trip reader keeps it. The line has to be one
/// about going, too, or the same words in another sentence are a different thing.
pub fn the_visit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    let mut v_before = V::Undef;
    v_said = rt::str(&{ let o11 = v_line.clone(); if rt::truthy(&o11) { o11 } else { rt::k(K + 3 /*  */).clone() } });
    if rt::truthy(&rt::method(&rt::g(n::G_IN_A_CARING_PLACE), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_found = rt::method(&rt::g(n::G_VISIT_TO), "search", &[v_said.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_before = rt::slice(&v_said, &V::None, &rt::method(&v_found, "start", &[], &[])?, &V::None)?;
    if !(rt::truthy(&rt::method(&rt::g(n::G_GOING_BEFORE), "search", &[v_before.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_FILLER_BEFORE), "match", &[v_before.clone()], &[])?)) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    return Ok(self::_the_person_in(&[v_found.clone()])?);
}
static SIG_the_visit: rt::Sig = rt::Sig { name: "the_visit", params: &["line"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_DETERMINER, rt::b(B::frozenset, &[rt::split(rt::k(K + 10))?], &[])?);
    rt::gset(n::G_BELONGS_TO_THE_PLACE, rt::b(B::frozenset, &[rt::split(rt::k(K + 11 /* the a an */))?], &[])?);
    rt::gset(n::G_PARTICLE, rt::b(B::frozenset, &[rt::split(rt::k(K + 12))?], &[])?);
    rt::gset(n::G_DOING_AFTER_TO, rt::b(B::frozenset, &[rt::split(rt::k(K + 13))?], &[])?);
    rt::gset(n::G_ORDINARY, rt::b(B::frozenset, &[rt::split(rt::k(K + 14))?], &[])?);
    rt::gset(n::G_DOING, rt::b(B::frozenset, &[rt::split(rt::k(K + 15))?], &[])?);
    rt::gset(n::G_a_doing_after_to, rt::def(&SIG_a_doing_after_to, vec![], self::a_doing_after_to));
    rt::gset(n::G_a_place_of_ordinary_life, rt::def(&SIG_a_place_of_ordinary_life, vec![], self::a_place_of_ordinary_life));
    rt::gset(n::G_not_a_destination, rt::def(&SIG_not_a_destination, vec![], self::not_a_destination));
    rt::gset(n::G_A_PERSON, rt::k(K + 16).clone());
    rt::gset(n::G_VISIT_TO, rt::pattern(&rt::add(&rt::add(rt::k(K + 17), &rt::g_checked(n::G_A_PERSON, "A_PERSON")?)?, rt::k(K + 18))?, &V::Int(2))?);
    rt::gset(n::G_THEIR_PERSON, rt::pattern(&rt::add(&rt::add(rt::k(K + 19 /* ^\\s*(?P<own>my|our|his|her|their)\\s+(?:own\\s+)?(?P<person> */), &rt::g_checked(n::G_A_PERSON, "A_PERSON")?)?, rt::k(K + 20))?, &V::Int(2))?);
    rt::gset(n::G__the_person_in, rt::def(&SIG__the_person_in, vec![], self::_the_person_in));
    rt::gset(n::G_a_person, rt::def(&SIG_a_person, vec![], self::a_person));
    rt::gset(n::G_GOING_BEFORE, rt::pattern(rt::k(K + 21), &V::Int(2))?);
    rt::gset(n::G_FILLER_BEFORE, rt::pattern(rt::k(K + 22), &V::Int(2))?);
    rt::gset(n::G_IN_A_CARING_PLACE, rt::pattern(rt::k(K + 23), &V::Int(2))?);
    rt::gset(n::G_the_visit, rt::def(&SIG_the_visit, vec![], self::the_visit));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
