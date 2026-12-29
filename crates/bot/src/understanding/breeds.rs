//! Generated from `bot/understanding/breeds.py` by tools/py2rs.py.
//!
//! A breed is the animal it is.
//!
//! "my greyhound is not eating" names no animal any knowledge entry is keyed on: the entry for a
//! dog that stops eating is keyed on "dog", "puppy" and "pup", and the breed word reaches none of
//! them, so the line fell all the way through to the composer and the person got "I'm here if you
//! want to dig into any of that" while "my dog is not eating" gets the vet-first answer. The same
//! hole ran through every breed: a labrador, a whippet, a poodle and a jack russell all got a
//! disclosure line, and a spaniel whose food was refused got the answer about changing food over,
//! because "spaniel" matched nothing and the card was chosen on the rest of the line.
//!
//! So the reading carries the animal's own word beside the breed's: `words` gets "dog" after
//! "greyhound", which is what the line means, and every module that reads the animal it is - the
//! knowledge base most of all - sees a dog line. `clean` is untouched, so an echo or a
//! confirmation still says the person's own word back.
//!
//! Two things keep this off lines that are not about an animal: a breed that is the first half of
//! some other name ("the greyhound bus is late", "greyhound racing" - the coach-delay entry was the
//! right answer to that one), and the ambiguous names ("boxer", "pointer", "setter", "springer",
//! "persian" the rug, "bengal" the tiger), which are left out of the table rather than guessed at.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 516;
const K: u32 = 73778;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 39419;
    pub const G_BREED_KIND: u32 = 39420;
    pub const G_MONEY: u32 = 39421;
    pub const G_LOOSE_FRAME: u32 = 39422;
    pub const G_NOT_A_CREATURE_NEXT: u32 = 39423;
    pub const G_FRAME_BEFORE: u32 = 39424;
    pub const G_FRAME_REACH: u32 = 39425;
    pub const G_BY_WORD: u32 = 39426;
    pub const G__singular: u32 = 39427;
    pub const G_the_animal_a_breed_is: u32 = 39428;
    pub const G_a_frame_before: u32 = 39429;
    pub const G_the_breed_named: u32 = 39430;
    pub const G_the_kind_of: u32 = 39431;
    pub const G__alternation: u32 = 39432;
    pub const G_BREED_RE: u32 = 39433;
}


/// The table's spelling of a plural breed: "greyhounds" is a greyhound, "collies" a collie.
pub fn _singular(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    if rt::contains(&rt::g(n::G_BREED_KIND), &v_word)? {
        return Ok(v_word.clone());
    }
    if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 0 /* ies */).clone()], &[])?) && rt::contains(&rt::g(n::G_BREED_KIND), &rt::add(&rt::slice(&v_word, &V::None, &V::Int(-3), &V::None)?, rt::k(K + 1 /* y */))?)?) {
        return Ok(rt::add(&rt::slice(&v_word, &V::None, &V::Int(-3), &V::None)?, rt::k(K + 1 /* y */))?);
    }
    if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 2 /* es */).clone()], &[])?) && rt::contains(&rt::g(n::G_BREED_KIND), &rt::slice(&v_word, &V::None, &V::Int(-2), &V::None)?)?) {
        return Ok(rt::slice(&v_word, &V::None, &V::Int(-2), &V::None)?);
    }
    if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 3 /* s */).clone()], &[])?) && rt::contains(&rt::g(n::G_BREED_KIND), &rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?)?) {
        return Ok(rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?);
    }
    return Ok(rt::k(K + 4 /*  */).clone());
}
static SIG__singular: rt::Sig = rt::Sig { name: "_singular", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The line's words with the animal's own word after each breed it names.
///
/// `words` is the reading's word list, which is the text in order. Every breed word keeps its
/// place and the animal goes straight after it, so a two-word key elsewhere in the line ("not
/// eating", "off her food") still reads as it did, and a phrase breed ("jack russell") is filled
/// once, after its last word. Nothing is added when the word after the breed makes it another
/// thing: "the greyhound bus is late" and "greyhound racing" stay as typed.
pub fn the_animal_a_breed_is(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_filled = V::Undef;
    let mut v_index = V::Undef;
    let mut v_found = V::Undef;
    let mut v_span = V::Undef;
    let mut v_length = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_after = V::Undef;
    let mut v_reachable = V::Undef;
    let mut v_frame_words = V::Undef;
    let mut v_framed = V::Undef;
    if (!rt::isa(&v_words, &[B::list]) || !rt::truthy(&v_words)) {
        return Ok(v_words.clone());
    }
    v_low = V::list({ let mut l1: Vec<V> = Vec::new();
    for x2 in rt::iter(&v_words)? {
    let v_word = x2;
    l1.push(if rt::isa(&v_word, &[B::str]) { rt::lower(&v_word)? } else { rt::k(K + 4 /*  */).clone() });
    }
l1 });
    v_filled = V::list(vec![]);
    v_index = V::Int(0);
    'l3: loop {
        if !rt::lt(&v_index, &V::int(rt::len(&v_low)?))? { break 'l3; }
        v_found = rt::k(K + 4 /*  */).clone();
        v_span = V::Int(1);
        'l5: for x4 in rt::iter(rt::k(K + 5))? {
            v_length = x4;
            v_phrase = rt::method(rt::k(K + 6 /*   */), "join", &[rt::slice(&v_low, &v_index, &rt::add(&v_index, &v_length)?, &V::None)?], &[])?;
            if (rt::eq(&V::int(rt::len(&rt::split(&v_phrase)?)?), &v_length) && rt::truthy(&rt::get(&rt::g(n::G_BREED_KIND), &self::_singular(&[v_phrase.clone()])?)?)) {
                let p6_0 = rt::index(&rt::g(n::G_BREED_KIND), &self::_singular(&[v_phrase.clone()])?)?;
                let p6_1 = v_length.clone();
                v_found = p6_0;
                v_span = p6_1;
                break 'l5;
            }
        }
        if !rt::truthy(&v_found) {
            v_found = rt::method(&rt::g(n::G_BREED_KIND), "get", &[self::_singular(&[rt::index(&v_low, &v_index)?])?, rt::k(K + 4 /*  */).clone()], &[])?;
        }
        v_after = if rt::lt(&rt::add(&v_index, &v_span)?, &V::int(rt::len(&v_low)?))? { rt::index(&v_low, &rt::add(&v_index, &v_span)?)? } else { rt::k(K + 4 /*  */).clone() };
        v_reachable = rt::slice(&v_low, &rt::b(B::max, &[V::Int(0), rt::sub(&v_index, &rt::g(n::G_FRAME_REACH))?], &[])?, &v_index, &V::None)?;
        v_frame_words = V::list({ let mut l7: Vec<V> = Vec::new();
        for x8 in rt::iter(&v_reachable)? {
        let v_word = x8;
        if !rt::contains(&rt::g(n::G_FRAME_BEFORE), &v_word)? { continue; }
        l7.push(v_word.clone());
        }
l7 });
        v_framed = V::Bool(rt::truthy(&v_frame_words));
        if (rt::truthy(&v_found) && rt::truthy(&v_framed)) {
            if rt::contains(&rt::g(n::G_NOT_A_CREATURE_NEXT), &v_after)? {
                v_framed = V::Bool(false);
            } else {
                if ({ let mut r9 = true;
                'g9: for x10 in rt::iter(&v_frame_words)? {
                let v_word = x10;
                if !rt::contains(&rt::g(n::G_LOOSE_FRAME), &v_word)? { r9 = false; break 'g9; }
                }
r9 } && { let mut r11 = false;
                'g11: for x12 in rt::iter(&v_low)? {
                let v_word = x12;
                if rt::contains(&rt::g(n::G_MONEY), &v_word)? { r11 = true; break 'g11; }
                }
r11 }) {
                    v_framed = V::Bool(false);
                }
            }
        }
        if (rt::truthy(&v_found) && rt::truthy(&v_framed)) {
            let _ = rt::method(&v_filled, "extend", &[rt::slice(&v_words, &v_index, &rt::add(&v_index, &v_span)?, &V::None)?], &[])?;
            let _ = rt::method(&v_filled, "append", &[v_found.clone()], &[])?;
            let z13 = v_span.clone();
            rt::iadd(&mut v_index, &z13)?;
            continue 'l3;
        }
        let _ = rt::method(&v_filled, "append", &[rt::index(&v_words, &v_index)?], &[])?;
        let z14 = V::Int(1);
        rt::iadd(&mut v_index, &z14)?;
    }
    if rt::eq(&V::int(rt::len(&v_filled)?), &V::int(rt::len(&v_words)?)) {
        return Ok(v_words.clone());
    }
    return Ok(v_filled.clone());
}
static SIG_the_animal_a_breed_is: rt::Sig = rt::Sig { name: "the_animal_a_breed_is", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// Whether a breed at `start` is said as an animal: a determiner or a verb of having first.
///
/// The words of a line say what a breed word is being used as, and the store reads the raw line
/// rather than the reading's word list, so this is the same test as `the_animal_a_breed_is` over
/// the text before the breed. "im husky" is a voice, not an animal.
pub fn a_frame_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_start = a[1].clone();
    let mut v_before = V::Undef;
    v_before = rt::slice(&rt::b(B::re_findall, &[rt::k(K + 7 /* [a-z']+ */).clone(), rt::lower(&rt::slice(&v_text, &V::None, &rt::b(B::max, &[V::Int(0), v_start.clone()], &[])?, &V::None)?)?], &[])?, &rt::neg(&rt::g(n::G_FRAME_REACH))?, &V::None, &V::None)?;
    return Ok(V::Bool({ let mut r15 = false;
    'g15: for x16 in rt::iter(&v_before)? {
    let v_word = x16;
    if rt::contains(&rt::g(n::G_FRAME_BEFORE), &v_word)? { r15 = true; break 'g15; }
    }
r15 }));
}
static SIG_a_frame_before: rt::Sig = rt::Sig { name: "a_frame_before", params: &["text", "start"], positional: 2, vararg: false, kwarg: false };

/// The table's spelling of the breed in `text`, or "" - "greyhounds" is "greyhound".
pub fn the_breed_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_word = V::Undef;
    v_word = rt::method(rt::k(K + 6 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o17 = v_text.clone(); if rt::truthy(&o17) { o17 } else { rt::k(K + 4 /*  */).clone() } }))?)?], &[])?;
    return Ok(self::_singular(&[v_word.clone()])?);
}
static SIG_the_breed_named: rt::Sig = rt::Sig { name: "the_breed_named", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The animal a breed word names - "dog", "cat" - or "" for anything else.
pub fn the_kind_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    return Ok(rt::method(&rt::g(n::G_BREED_KIND), "get", &[self::the_breed_named(&[v_word.clone()])?, rt::k(K + 4 /*  */).clone()], &[])?);
}
static SIG_the_kind_of: rt::Sig = rt::Sig { name: "the_kind_of", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// Every breed as one pattern, the longest phrase first so "golden retriever" wins.
pub fn _alternation(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_names = V::Undef;
    v_names = rt::b(B::sorted, &[rt::g(n::G_BREED_KIND)], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["name"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_name = a[0].clone();
    Ok(V::tuple(vec![rt::neg(&V::int(rt::len(&rt::split(&v_name)?)?))?, rt::neg(&V::int(rt::len(&v_name)?))?]))
}) })])?;
    return Ok(rt::join(rt::k(K + 8 /* | */), { let mut l18: Vec<V> = Vec::new();
    for x19 in rt::iter(&v_names)? {
    let v_name = x19;
    l18.push(rt::method(&v_name, "replace", &[rt::k(K + 6 /*   */).clone(), rt::k(K + 9 /* \\s+ */).clone()], &[])?);
    }
l18 })?);
}
static SIG__alternation: rt::Sig = rt::Sig { name: "_alternation", params: &[], positional: 0, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_BREED_KIND, rt::k(K + 10).clone());
    rt::gset(n::G_MONEY, rt::b(B::frozenset, &[rt::split(rt::k(K + 11))?], &[])?);
    rt::gset(n::G_LOOSE_FRAME, rt::b(B::frozenset, &[rt::split(rt::k(K + 12 /* the a an that these those this */))?], &[])?);
    rt::gset(n::G_NOT_A_CREATURE_NEXT, rt::b(B::frozenset, &[rt::split(rt::k(K + 13))?], &[])?);
    rt::gset(n::G_FRAME_BEFORE, rt::b(B::frozenset, &[rt::split(rt::k(K + 14))?], &[])?);
    rt::gset(n::G_FRAME_REACH, V::Int(4));
    rt::gset(n::G_BY_WORD, rt::pattern(rt::k(K + 15 /* ^[a-z][a-z'-]*$ */), &V::Int(0))?);
    rt::gset(n::G__singular, rt::def(&SIG__singular, vec![], self::_singular));
    rt::gset(n::G_the_animal_a_breed_is, rt::def(&SIG_the_animal_a_breed_is, vec![], self::the_animal_a_breed_is));
    rt::gset(n::G_a_frame_before, rt::def(&SIG_a_frame_before, vec![], self::a_frame_before));
    rt::gset(n::G_the_breed_named, rt::def(&SIG_the_breed_named, vec![], self::the_breed_named));
    rt::gset(n::G_the_kind_of, rt::def(&SIG_the_kind_of, vec![], self::the_kind_of));
    rt::gset(n::G__alternation, rt::def(&SIG__alternation, vec![], self::_alternation));
    rt::gset(n::G_BREED_RE, rt::pattern(&rt::add(&rt::add(rt::k(K + 16 /* \\b(?: */), &self::_alternation(&[])?)?, rt::k(K + 17 /* )(?:s|es)?\\b */))?, &V::Int(2))?);
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
