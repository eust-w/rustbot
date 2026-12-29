//! Generated from `bot/knowledge/animals.py` by tools/py2rs.py.
//!
//! Animals and wildlife: the questions people ask about the creatures around them.
//!
//! The answers lane owns this domain. People ask these while watching something, reading to a
//! child, or answering homework: how long an animal lives, how big or fast it is, which one is the
//! fastest, and why an animal does the strange thing it does. The facts are school level, the
//! answer names the number first, and a fact stays out of the reply when the animal has no row for
//! that question, so a line this table cannot answer passes to another domain instead of guessing.
//!
//! Kept as data: one row per animal (the words people call it, and the facts it has), and one row
//! per curiosity (the animal, the words that ask it, the answer). The entries are built from those
//! tables, so adding a row is all it takes to answer another animal, and no entry holds a phrasing.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 130;
const K: u32 = 9938;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 10851;
    pub const G_entry: u32 = 10852;
    pub const G_ANSWERS: u32 = 10853;
    pub const G_ANIMALS: u32 = 10854;
    pub const G_RECORDS: u32 = 10855;
    pub const G_DIET_CUES: u32 = 10856;
    pub const G_EATS: u32 = 10857;
    pub const G_EATS_ITSELF: u32 = 10858;
    pub const G_EAT_CUES: u32 = 10859;
    pub const G_EAT_ASK: u32 = 10860;
    pub const G_DIET_ASK: u32 = 10861;
    pub const G_DIET_AVOID: u32 = 10862;
    pub const G_EAT_AVOID: u32 = 10863;
    pub const G_DIETS: u32 = 10864;
    pub const G_FARM_DIETS: u32 = 10865;
    pub const G_CURIOSITIES: u32 = 10866;
    pub const G_WORD_ROWS: u32 = 10867;
    pub const G__WORD_CUES: u32 = 10868;
    pub const G__WORD_ASK: u32 = 10869;
    pub const G__WORD_AVOID: u32 = 10870;
    pub const G__WORD_SENTENCE: u32 = 10871;
    pub const G__article: u32 = 10872;
    pub const G__line: u32 = 10873;
    pub const G__named: u32 = 10874;
    pub const G__names_with: u32 = 10875;
    pub const G__the_word: u32 = 10876;
    pub const G__fact: u32 = 10877;
    pub const G__eats: u32 = 10878;
    pub const G__record: u32 = 10879;
    pub const G__curiosity: u32 = 10880;
    pub const G_ENTRIES: u32 = 10881;
}


/// A or an, from the letter the word starts with: "an unkindness", "a murder".
pub fn _article(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    return Ok(if rt::contains(rt::k(K + 0 /* aeiou */), &rt::lower(&rt::slice(&rt::str(&v_word), &V::None, &V::Int(1), &V::None)?)?)? { rt::k(K + 1 /* an */).clone() } else { rt::k(K + 2 /* a */).clone() });
}
static SIG__article: rt::Sig = rt::Sig { name: "_article", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The repaired line, lower case, with a space at each end, for a whole-word search.
pub fn _line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = { let o2 = rt::get(&v_understood, rt::k(K + 5 /* plain */))?; if rt::truthy(&o2) { o2 } else { { let o1 = rt::get(&v_understood, rt::k(K + 4 /* clean */))?; if rt::truthy(&o1) { o1 } else { rt::k(K + 3 /*  */).clone() } } } };
    return Ok(rt::add(&rt::add(rt::k(K + 6 /*   */), &rt::lower(&rt::str(&v_text))?)?, rt::k(K + 6 /*   */))?);
}
static SIG__line: rt::Sig = rt::Sig { name: "_line", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The animal row the line names, or None.
///
/// The longest matching name wins, so "blue whale" is read as the blue whale and not as the
/// whale row, and "african elephant" as the elephant.
pub fn _named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_rows = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_found = V::Undef;
    let mut v_best = V::Undef;
    let mut v_row = V::Undef;
    let mut v_name = V::Undef;
    v_text = self::_line(&[v_understood.clone()])?;
    let p3_0 = V::None;
    let p3_1 = rt::k(K + 3 /*  */).clone();
    v_found = p3_0;
    v_best = p3_1;
    'l5: for x4 in rt::iter(&v_rows)? {
        v_row = x4;
        'l7: for x6 in rt::iter(&rt::index(&v_row, rt::k(K + 7 /* names */))?)? {
            v_name = x6;
            if (rt::gt(&V::int(rt::len(&v_name)?), &V::int(rt::len(&v_best)?))? && rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 8 /* \\b */), &rt::b(B::re_escape, &[v_name.clone()], &[])?)?, rt::k(K + 8 /* \\b */))?, v_text.clone()], &[])?)) {
                let p8_0 = v_row.clone();
                let p8_1 = v_name.clone();
                v_found = p8_0;
                v_best = p8_1;
            }
        }
    }
    return Ok(v_found.clone());
}
static SIG__named: rt::Sig = rt::Sig { name: "_named", params: &["understood", "rows"], positional: 2, vararg: false, kwarg: false };

/// Every animal name whose row has this fact, for an entry's key.
pub fn _names_with(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_fact = a[0].clone();
    let mut v_rows = a[1].clone();
    return Ok(V::tuple({ let mut l9: Vec<V> = Vec::new();
    for x10 in rt::iter(&v_rows)? {
    let v_row = x10;
    if !rt::truthy(&rt::get(&v_row, &v_fact)?) { continue; }
    for x11 in rt::iter(&rt::index(&v_row, rt::k(K + 7 /* names */))?)? {
    let v_name = x11;
    l9.push(v_name.clone());
    }
    }
l9 }));
}
static SIG__names_with: rt::Sig = rt::Sig { name: "_names_with", params: &["fact", "rows"], positional: 2, vararg: false, kwarg: false };

/// The word for this kind of name, from the row the line names, or None.
///
/// The reply is the row's value in one sentence, so no phrasing is written twice and a row that
/// lacks the fact ("a hare has no word for a male here") passes the line on rather than guessing.
pub fn _the_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_kind = a[0].clone();
    let mut v_reply = V::Undef;
    v_reply = { static SIG: rt::Sig = rt::Sig { name: "reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; let v_kind = v_kind.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_row = V::Undef;
    let mut v_word = V::Undef;
    let mut v_names = V::Undef;
    let mut v_many = V::Undef;
    v_row = self::_named(&[v_understood.clone(), rt::g(n::G_WORD_ROWS)])?;
    v_word = if rt::truthy(&v_row) { rt::get(&v_row, &v_kind)? } else { V::None };
    if !rt::truthy(&v_word) {
        return Ok(V::None);
    }
    v_names = rt::index(&v_row, rt::k(K + 7 /* names */))?;
    v_many = if rt::gt(&V::int(rt::len(&v_names)?), &V::Int(1))? { rt::index(&v_names, &V::Int(1))? } else { rt::add(&rt::index(&v_names, &V::Int(0))?, rt::k(K + 9 /* s */))? };
    return Ok(rt::method(&rt::index(&rt::g(n::G__WORD_SENTENCE), &v_kind)?, "format", &[], &[("one", rt::index(&v_names, &V::Int(0))?), ("many", v_many.clone()), ("word", v_word.clone()), ("article", self::_article(&[v_word.clone()])?)])?);
}) };
    return Ok(v_reply.clone());
}
static SIG__the_word: rt::Sig = rt::Sig { name: "_the_word", params: &["kind"], positional: 1, vararg: false, kwarg: false };

/// A reply from the animal row the line names, or None when the row does not have it.
pub fn _fact(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_fact = a[0].clone();
    let mut v_reply = V::Undef;
    v_reply = { static SIG: rt::Sig = rt::Sig { name: "reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; let v_fact = v_fact.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_row = V::Undef;
    v_row = self::_named(&[v_understood.clone(), rt::default(n::G__named, 1)])?;
    return Ok(if rt::truthy(&v_row) { rt::get(&v_row, &v_fact)? } else { V::None });
}) };
    return Ok(v_reply.clone());
}
static SIG__fact: rt::Sig = rt::Sig { name: "_fact", params: &["fact"], positional: 1, vararg: false, kwarg: false };

/// The food for the animal the line names, or None when its row has no line about food.
pub fn _eats(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_row = V::Undef;
    let mut v_text = V::Undef;
    let mut v_name = V::Undef;
    let mut v_fence = V::Undef;
    v_row = self::_named(&[v_understood.clone(), rt::default(n::G__named, 1)])?;
    if !rt::truthy(&v_row) {
        return Ok(V::None);
    }
    v_text = self::_line(&[v_understood.clone()])?;
    'l13: for x12 in rt::iter(&rt::index(&v_row, rt::k(K + 7 /* names */))?)? {
        v_name = x12;
        v_fence = rt::get(&rt::g(n::G_EATS_ITSELF), &v_name)?;
        if (rt::truthy(&v_fence) && { let mut r14 = false;
        'g14: for x15 in rt::iter(&v_fence)? {
        let v_word = x15;
        if rt::contains(&v_text, &v_word)? { r14 = true; break 'g14; }
        }
r14 }) {
            return Ok(V::None);
        }
        if rt::contains(&rt::g(n::G_EATS), &v_name)? {
            return Ok(rt::index(&rt::g(n::G_EATS), &v_name)?);
        }
    }
    return Ok(V::None);
}
static SIG__eats: rt::Sig = rt::Sig { name: "_eats", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The record the line asks about: what it is the most of, and where.
pub fn _record(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_where = V::Undef;
    let mut v_what = V::Undef;
    v_text = self::_line(&[v_understood.clone()])?;
    v_where = rt::k(K + 10 /* any */).clone();
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 11 /* \\bbird|birds\\b */).clone(), v_text.clone()], &[])?) {
        v_where = rt::k(K + 12 /* bird */).clone();
    } else {
        if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 13 /* \\b(fish|sea|ocean|water)\\b */).clone(), v_text.clone()], &[])?) {
            v_where = rt::k(K + 14 /* sea */).clone();
        } else {
            if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 15 /* \\b(land|on land)\\b */).clone(), v_text.clone()], &[])?) {
                v_where = rt::k(K + 16 /* land */).clone();
            }
        }
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 17).clone(), v_text.clone()], &[])?) {
        v_what = rt::k(K + 18 /* life */).clone();
    } else {
        if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 19 /* \\b(fastest|quickest|speed)\\b */).clone(), v_text.clone()], &[])?) {
            v_what = rt::k(K + 20 /* speed */).clone();
        } else {
            if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 21 /* \\btall\\b|\\btallest\\b */).clone(), v_text.clone()], &[])?) {
                v_what = rt::k(K + 22 /* tall */).clone();
            } else {
                if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 23 /* \\b(strongest|weakest)\\b */).clone(), v_text.clone()], &[])?) {
                    v_what = if rt::contains(&v_text, rt::k(K + 24 /* strong */))? { rt::k(K + 24 /* strong */).clone() } else { rt::k(K + 25 /* weak */).clone() };
                } else {
                    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 26 /* \\b(dangerous|deadliest|kill)\\b */).clone(), v_text.clone()], &[])?) {
                        v_what = rt::k(K + 27 /* danger */).clone();
                    } else {
                        v_what = rt::k(K + 28 /* big */).clone();
                    }
                }
            }
        }
    }
    return Ok({ let o16 = rt::get(&rt::g(n::G_RECORDS), &V::tuple(vec![v_what.clone(), v_where.clone()]))?; if rt::truthy(&o16) { o16 } else { rt::get(&rt::g(n::G_RECORDS), &V::tuple(vec![v_what.clone(), rt::k(K + 10 /* any */).clone()]))? } });
}
static SIG__record: rt::Sig = rt::Sig { name: "_record", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// One Entry per curiosity row, keyed by the animal and the words that ask it.
pub fn _curiosity(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_animal = a[0].clone();
    let mut v_cue = a[1].clone();
    let mut v_reply = a[2].clone();
    let mut v_avoid = a[3].clone();
    let mut v_bias = a[4].clone();
    let mut v_ask = a[5].clone();
    return Ok(crate::knowledge::lookup::entry(&[rt::add(rt::k(K + 29 /* animal- */), &rt::b(B::re_sub, &[rt::k(K + 30 /* [^a-z0-9]+ */).clone(), rt::k(K + 31 /* - */).clone(), rt::add(&rt::add(&rt::index(&v_animal, &V::Int(0))?, rt::k(K + 31 /* - */))?, &rt::index(&v_cue, &V::Int(0))?)?], &[])?)?, V::tuple(vec![v_animal.clone(), v_cue.clone()]), v_reply.clone(), v_avoid.clone(), v_bias.clone(), v_ask.clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
}
static SIG__curiosity: rt::Sig = rt::Sig { name: "_curiosity", params: &["animal", "cue", "reply", "avoid", "bias", "ask"], positional: 6, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 32).clone());
    rt::gset(n::G_ANIMALS, rt::k(K + 33).clone());
    rt::gset(n::G_RECORDS, rt::k(K + 34).clone());
    rt::gset(n::G_DIET_CUES, rt::k(K + 35).clone());
    rt::gset(n::G_EATS, rt::k(K + 36).clone());
    rt::gset(n::G_EATS_ITSELF, rt::k(K + 37).clone());
    rt::gset(n::G_EAT_CUES, rt::k(K + 38).clone());
    rt::gset(n::G_EAT_ASK, rt::k(K + 39).clone());
    rt::gset(n::G_DIET_ASK, rt::k(K + 40).clone());
    rt::gset(n::G_DIET_AVOID, rt::k(K + 41).clone());
    rt::gset(n::G_EAT_AVOID, rt::add(&rt::g_checked(n::G_DIET_AVOID, "DIET_AVOID")?, rt::k(K + 42))?);
    rt::gset(n::G_DIETS, V::tuple(vec![V::tuple(vec![rt::k(K + 43).clone(), rt::g_checked(n::G_DIET_CUES, "DIET_CUES")?, rt::k(K + 44).clone()]), V::tuple(vec![rt::k(K + 45).clone(), rt::g_checked(n::G_DIET_CUES, "DIET_CUES")?, rt::k(K + 46).clone()]), V::tuple(vec![rt::k(K + 47).clone(), rt::g_checked(n::G_DIET_CUES, "DIET_CUES")?, rt::k(K + 48).clone()]), V::tuple(vec![rt::k(K + 49).clone(), rt::g_checked(n::G_DIET_CUES, "DIET_CUES")?, rt::k(K + 50).clone()]), V::tuple(vec![rt::k(K + 51).clone(), rt::g_checked(n::G_DIET_CUES, "DIET_CUES")?, rt::k(K + 52).clone()]), V::tuple(vec![rt::k(K + 53).clone(), rt::g_checked(n::G_DIET_CUES, "DIET_CUES")?, rt::k(K + 54).clone()]), V::tuple(vec![rt::k(K + 55).clone(), rt::g_checked(n::G_DIET_CUES, "DIET_CUES")?, rt::k(K + 56).clone()]), V::tuple(vec![rt::k(K + 57).clone(), rt::g_checked(n::G_DIET_CUES, "DIET_CUES")?, rt::k(K + 58).clone()]), V::tuple(vec![rt::k(K + 59).clone(), rt::g_checked(n::G_DIET_CUES, "DIET_CUES")?, rt::k(K + 60).clone()]), V::tuple(vec![rt::k(K + 61).clone(), rt::g_checked(n::G_DIET_CUES, "DIET_CUES")?, rt::k(K + 62).clone()]), V::tuple(vec![rt::k(K + 63).clone(), rt::g_checked(n::G_DIET_CUES, "DIET_CUES")?, rt::k(K + 64).clone()]), V::tuple(vec![rt::k(K + 65).clone(), rt::g_checked(n::G_DIET_CUES, "DIET_CUES")?, rt::k(K + 66).clone()]), V::tuple(vec![rt::k(K + 67).clone(), rt::g_checked(n::G_DIET_CUES, "DIET_CUES")?, rt::k(K + 68).clone()]), V::tuple(vec![rt::k(K + 69).clone(), rt::g_checked(n::G_DIET_CUES, "DIET_CUES")?, rt::k(K + 70).clone()]), V::tuple(vec![rt::k(K + 71).clone(), rt::g_checked(n::G_DIET_CUES, "DIET_CUES")?, rt::k(K + 72).clone()]), V::tuple(vec![rt::k(K + 73).clone(), rt::g_checked(n::G_DIET_CUES, "DIET_CUES")?, rt::k(K + 74).clone()]), V::tuple(vec![rt::k(K + 75).clone(), rt::g_checked(n::G_DIET_CUES, "DIET_CUES")?, rt::k(K + 76).clone()]), V::tuple(vec![rt::k(K + 77).clone(), rt::g_checked(n::G_DIET_CUES, "DIET_CUES")?, rt::k(K + 78).clone()]), V::tuple(vec![rt::k(K + 79).clone(), rt::g_checked(n::G_DIET_CUES, "DIET_CUES")?, rt::k(K + 80).clone()])]));
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_FARM_DIETS, V::tuple(vec![V::tuple(vec![rt::k(K + 81).clone(), rt::g_checked(n::G_DIET_CUES, "DIET_CUES")?, rt::k(K + 82).clone(), rt::k(K + 83).clone()]), V::tuple(vec![rt::k(K + 84).clone(), rt::g_checked(n::G_DIET_CUES, "DIET_CUES")?, rt::k(K + 85).clone(), rt::k(K + 86).clone()]), V::tuple(vec![rt::k(K + 87).clone(), rt::g_checked(n::G_DIET_CUES, "DIET_CUES")?, rt::k(K + 88).clone(), rt::k(K + 89).clone()]), V::tuple(vec![rt::k(K + 90).clone(), rt::g_checked(n::G_DIET_CUES, "DIET_CUES")?, rt::k(K + 91).clone(), rt::k(K + 92).clone()]), V::tuple(vec![rt::k(K + 93).clone(), rt::g_checked(n::G_DIET_CUES, "DIET_CUES")?, rt::k(K + 94).clone(), rt::k(K + 95).clone()]), V::tuple(vec![rt::k(K + 96).clone(), rt::g_checked(n::G_DIET_CUES, "DIET_CUES")?, rt::k(K + 97).clone(), rt::k(K + 98).clone()]), V::tuple(vec![rt::k(K + 99).clone(), rt::g_checked(n::G_DIET_CUES, "DIET_CUES")?, rt::k(K + 100).clone(), rt::k(K + 101).clone()]), V::tuple(vec![rt::k(K + 102).clone(), rt::g_checked(n::G_DIET_CUES, "DIET_CUES")?, rt::k(K + 103).clone(), rt::k(K + 104).clone()]), V::tuple(vec![rt::k(K + 105).clone(), rt::g_checked(n::G_DIET_CUES, "DIET_CUES")?, rt::k(K + 106).clone(), rt::k(K + 107).clone()])]));
    rt::gset(n::G_CURIOSITIES, rt::k(K + 108).clone());
    rt::gset(n::G_WORD_ROWS, rt::k(K + 109).clone());
    rt::gset(n::G__WORD_CUES, rt::k(K + 110).clone());
    rt::gset(n::G__WORD_ASK, rt::k(K + 111).clone());
    rt::gset(n::G__WORD_AVOID, rt::k(K + 112).clone());
    rt::gset(n::G__WORD_SENTENCE, rt::k(K + 113).clone());
    rt::gset(n::G__article, rt::def(&SIG__article, vec![], self::_article));
    rt::gset(n::G__line, rt::def(&SIG__line, vec![], self::_line));
    rt::gset(n::G__named, rt::def(&SIG__named, vec![V::Undef, rt::g_checked(n::G_ANIMALS, "ANIMALS")?], self::_named));
    rt::gset(n::G__names_with, rt::def(&SIG__names_with, vec![V::Undef, rt::g_checked(n::G_ANIMALS, "ANIMALS")?], self::_names_with));
    rt::gset(n::G__the_word, rt::def(&SIG__the_word, vec![], self::_the_word));
    rt::gset(n::G__fact, rt::def(&SIG__fact, vec![], self::_fact));
    rt::gset(n::G__eats, rt::def(&SIG__eats, vec![], self::_eats));
    rt::gset(n::G__record, rt::def(&SIG__record, vec![], self::_record));
    rt::gset(n::G__curiosity, rt::def(&SIG__curiosity, vec![V::Undef, V::Undef, V::Undef, rt::k(K + 114).clone(), V::Int(0), rt::k(K + 114).clone()], self::_curiosity));
    Ok(())
}

fn init_2() -> R<()> {
    rt::gset(n::G_ENTRIES, rt::add(&rt::add(&rt::add(&rt::add(&V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 115 /* animal-lifespan */).clone(), V::tuple(vec![self::_names_with(&[rt::k(K + 18 /* life */).clone(), rt::default(n::G__names_with, 1)])?, rt::k(K + 116).clone()]), self::_fact(&[rt::k(K + 18 /* life */).clone()])?, rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 117 /* animal-gestation */).clone(), V::tuple(vec![self::_names_with(&[rt::k(K + 118 /* gestation */).clone(), rt::default(n::G__names_with, 1)])?, rt::k(K + 119).clone()]), self::_fact(&[rt::k(K + 118 /* gestation */).clone()])?, rt::k(K + 120).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 121 /* animal-size */).clone(), V::tuple(vec![self::_names_with(&[rt::k(K + 122 /* size */).clone(), rt::default(n::G__names_with, 1)])?, rt::k(K + 123).clone()]), self::_fact(&[rt::k(K + 122 /* size */).clone()])?, rt::k(K + 124).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 125 /* animal-speed */).clone(), V::tuple(vec![self::_names_with(&[rt::k(K + 20 /* speed */).clone(), rt::default(n::G__names_with, 1)])?, rt::k(K + 126).clone()]), self::_fact(&[rt::k(K + 20 /* speed */).clone()])?, rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 127 /* animal-record */).clone(), rt::k(K + 128).clone(), rt::g(n::G__record), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 129 /* animal-eats */).clone(), V::tuple(vec![V::tuple({ let mut l17: Vec<V> = Vec::new();
    for x18 in rt::iter(&rt::g_checked(n::G_ANIMALS, "ANIMALS")?)? {
    let v_row = x18;
    for x19 in rt::iter(&rt::index(&v_row, rt::k(K + 7 /* names */))?)? {
    let v_name = x19;
    if !{ let mut r20 = false;
    'g20: for x21 in rt::iter(&rt::index(&v_row, rt::k(K + 7 /* names */))?)? {
    let v_n = x21;
    if rt::contains(&rt::g_checked(n::G_EATS, "EATS")?, &v_n)? { r20 = true; break 'g20; }
    }
r20 } { continue; }
    l17.push(v_name.clone());
    }
    }
l17 }), rt::g_checked(n::G_EAT_CUES, "EAT_CUES")?]), rt::g(n::G__eats), rt::g_checked(n::G_EAT_AVOID, "EAT_AVOID")?, V::Int(1), rt::g_checked(n::G_EAT_ASK, "EAT_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 130 /* animal-record-bird */).clone(), rt::k(K + 131).clone(), rt::g(n::G__record), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 132 /* animal-record-fish */).clone(), rt::k(K + 133).clone(), rt::g(n::G__record), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]), &V::list({ let mut l22: Vec<V> = Vec::new();
    for x23 in rt::iter(&rt::g_checked(n::G_CURIOSITIES, "CURIOSITIES")?)? {
    let u24 = rt::unpack(&x23, 3)?;
    let v_animal = u24[0].clone();
    let v_cue = u24[1].clone();
    let v_reply = u24[2].clone();
    l22.push(self::_curiosity(&[v_animal.clone(), v_cue.clone(), v_reply.clone(), rt::default(n::G__curiosity, 3), V::Int(0), rt::default(n::G__curiosity, 5)])?);
    }
l22 }))?, &V::list({ let mut l25: Vec<V> = Vec::new();
    for x26 in rt::iter(&rt::g_checked(n::G_DIETS, "DIETS")?)? {
    let u27 = rt::unpack(&x26, 3)?;
    let v_animal = u27[0].clone();
    let v_cue = u27[1].clone();
    let v_reply = u27[2].clone();
    l25.push(self::_curiosity(&[v_animal.clone(), v_cue.clone(), v_reply.clone(), rt::g_checked(n::G_DIET_AVOID, "DIET_AVOID")?, V::Int(1), rt::g_checked(n::G_DIET_ASK, "DIET_ASK")?])?);
    }
l25 }))?, &V::list({ let mut l28: Vec<V> = Vec::new();
    for x29 in rt::iter(&rt::g_checked(n::G_FARM_DIETS, "FARM_DIETS")?)? {
    let u30 = rt::unpack(&x29, 4)?;
    let v_animal = u30[0].clone();
    let v_cue = u30[1].clone();
    let v_reply = u30[2].clone();
    let v_own = u30[3].clone();
    l28.push(self::_curiosity(&[v_animal.clone(), v_cue.clone(), v_reply.clone(), rt::add(&rt::g_checked(n::G_DIET_AVOID, "DIET_AVOID")?, &v_own)?, V::Int(1), rt::g_checked(n::G_DIET_ASK, "DIET_ASK")?])?);
    }
l28 }))?, &V::list({ let mut l31: Vec<V> = Vec::new();
    for x32 in rt::iter(rt::k(K + 134))? {
    let v_kind = x32;
    l31.push(crate::knowledge::lookup::entry(&[rt::add(rt::k(K + 135 /* animal-word- */), &v_kind)?, V::tuple(vec![self::_names_with(&[v_kind.clone(), rt::g_checked(n::G_WORD_ROWS, "WORD_ROWS")?])?, rt::index(&rt::g_checked(n::G__WORD_CUES, "_WORD_CUES")?, &v_kind)?]), self::_the_word(&[v_kind.clone()])?, rt::g_checked(n::G__WORD_AVOID, "_WORD_AVOID")?, V::Int(1), rt::g_checked(n::G__WORD_ASK, "_WORD_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
    }
l31 }))?);
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    init_1()?;
    init_2()?;
    Ok(())
}
