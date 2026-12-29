//! Generated from `bot/understanding/lexicon.py` by tools/py2rs.py.
//!
//! Word data for the understanding engine: common words, chat-speak, misspellings.
//!
//! The understanding lane owns this file. Data lives here, mechanisms live in the sibling
//! modules (`normalize.py`, `kinds.py`, `topics.py`, `references.py`). Keep it plain data so other
//! lanes can extend a vocabulary without touching logic.
//!
//! Nothing here is keyed by a whole sentence: these are words and short phrases, so the same
//! entry helps every line that uses it.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 521;
const K: u32 = 74773;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 40197;
    pub const G_COMMON: u32 = 40198;
    pub const G_US_SPELLINGS: u32 = 40199;
    pub const G_CORE: u32 = 40200;
    pub const G__words: u32 = 40201;
    pub const G_FEELINGS: u32 = 40202;
    pub const G_A_BODY_STATE: u32 = 40203;
    pub const G_A_STATE: u32 = 40204;
    pub const G_STATES_SAID_ONTO_IM: u32 = 40205;
    pub const G_STATES_WITHOUT_G: u32 = 40206;
    pub const G_COMMON_NAMES: u32 = 40207;
    pub const G_SOUNDS_LIKE_A_FEELING: u32 = 40208;
    pub const G_CORE_WORDS: u32 = 40209;
    pub const G_CHAT: u32 = 40210;
    pub const G_TYPED_CONTRACTIONS: u32 = 40211;
    pub const G_CONTRACTIONS: u32 = 40212;
    pub const G_MISSPELLINGS: u32 = 40213;
    pub const G_URGENT_MISSPELLINGS: u32 = 40214;
    pub const G_JOINED_WORDS: u32 = 40215;
    pub const G_DIALECT_STATES: u32 = 40216;
    pub const G_EXPAND: u32 = 40217;
    pub const G_NEGATIONS: u32 = 40218;
    pub const G_BACKGROUND_STARTS: u32 = 40219;
    pub const G_START_VERBS: u32 = 40220;
    pub const G_PLACE_PREPS: u32 = 40221;
    pub const G_CLAUSE_BREAKS: u32 = 40222;
    pub const G_OPENERS: u32 = 40223;
    pub const G__DOUBLED_NOT_A_SLIP: u32 = 40224;
    pub const G_NOT_A_FEELING: u32 = 40225;
    pub const G_REAL_WORDS: u32 = 40226;
    pub const G_TYPED_WORDS: u32 = 40227;
    pub const G_REAL_IN: u32 = 40228;
    pub const G_LAUGHTER: u32 = 40229;
    pub const G_TRAITS: u32 = 40230;
    pub const G_A_DESCRIBING: u32 = 40231;
    pub const G_is_a_laugh: u32 = 40232;
    pub const G_NOT_A_LAUGH: u32 = 40233;
    pub const G__LAUGH_RUN: u32 = 40234;
    pub const G__H_RUN: u32 = 40235;
    pub const G_PLAIN_EXPANDS: u32 = 40236;
    pub const G_PLAIN_ONE_WORD: u32 = 40237;
    pub const G_SAID_SHORT: u32 = 40238;
    pub const G_HANDOFF_LEADS: u32 = 40239;
    pub const G_HANDOFF_BRIDGES: u32 = 40240;
    pub const G_BODY_PARTS: u32 = 40241;
    pub const G_PAIN_WORDS: u32 = 40242;
    pub const G_CONFUSIONS: u32 = 40243;
    pub const G_CONFUSIONS_AFTER: u32 = 40244;
    pub const G_CONFUSIONS_BEFORE: u32 = 40245;
    pub const G_CONFUSIONS_IN_A_FEELING: u32 = 40246;
    pub const G_FEELING_FILLER: u32 = 40247;
    pub const G_FEELING_LEAD: u32 = 40248;
    pub const G_CONFUSIONS_BEFORE_A_QUESTION: u32 = 40249;
    pub const G_QUESTION_WORDS: u32 = 40250;
    pub const G__ENGINE_WORDS: u32 = 40251;
    pub const G_every_word: u32 = 40252;
}


/// The words in one of the lists below, and not the notes written beside them.
///
/// Each list sits next to the reason for its words - "the plain words for a low day", "the words
/// the vocabulary held only as near-synonyms" - and the note is inside the same string so that a
/// word and its reason stay together. Read as vocabulary, the notes are words too: the feeling
/// list held "the", "reply" and "plain" because a comment said them, and when this round's note
/// used the word "letter" the one-edit repair turned every "litter tray" in the deck into a
/// letter. A note is what follows a "#", so it stops there, and only a word is kept.
pub fn _words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_line = V::Undef;
    let mut v_word = V::Undef;
    let mut v_bare = V::Undef;
    v_words = V::list(vec![]);
    'l3: for x1 in rt::iter(&rt::method(&rt::str(&{ let o2 = v_text.clone(); if rt::truthy(&o2) { o2 } else { rt::k(K + 0 /*  */).clone() } }), "splitlines", &[], &[])?)? {
        v_line = x1;
        v_line = rt::index(&rt::method(&v_line, "split", &[rt::k(K + 1 /* # */).clone(), V::Int(1)], &[])?, &V::Int(0))?;
        'l5: for x4 in rt::iter(&rt::split(&v_line)?)? {
            v_word = x4;
            v_bare = rt::method(&rt::method(&v_word, "replace", &[rt::k(K + 2 /* - */).clone(), rt::k(K + 0 /*  */).clone()], &[])?, "replace", &[rt::k(K + 3 /* ' */).clone(), rt::k(K + 0 /*  */).clone()], &[])?;
            if rt::truthy(&rt::method(&v_bare, "isalpha", &[], &[])?) {
                let _ = rt::method(&v_words, "append", &[rt::lower(&v_word)?], &[])?;
            }
        }
    }
    return Ok(rt::b(B::frozenset, &[v_words.clone()], &[])?);
}
static SIG__words: rt::Sig = rt::Sig { name: "_words", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the word is a laugh as people type it, not only one of the table's forms.
///
/// "hahahahaha", "heheheh" and "lololol" are the same laugh with the letters held down, and no
/// table can hold every run length. The reading uses this for the laugh signal and the chat
/// module for a line that is a laugh and nothing else, so both hear the same laugh.
///
/// The syllables are whole ones, so no ordinary word is bent into a laugh: a bare "h" syllable
/// also builds "huh", "halo", "helo" and "hilo", and a "lo" syllable builds "lolo", which is a
/// name. A run of h's is still a laugh, and that is matched on its own.
pub fn is_a_laugh(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    if rt::contains(&rt::g(n::G_NOT_A_LAUGH), &v_word)? {
        return Ok(V::Bool(false));
    }
    if rt::contains(&rt::g(n::G_LAUGHTER), &v_word)? {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(((rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))? && rt::truthy(&rt::method(&rt::g(n::G__LAUGH_RUN), "fullmatch", &[v_word.clone()], &[])?)) || rt::truthy(&rt::method(&rt::g(n::G__H_RUN), "fullmatch", &[v_word.clone()], &[])?))));
}
static SIG_is_a_laugh: rt::Sig = rt::Sig { name: "is_a_laugh", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// Every word this package has a meaning for, as one set: the closing fence on a typo.
///
/// The reading is built from tables - the base words, the chat forms, the personal names, the
/// topic and kind words, the parts of the body - and any word in any of them is a word a person
/// typed. The knowledge base asks this before it bends a line word into a key word, because a
/// real word bent into another real word is a confident answer to a question nobody asked: it
/// read "my fella keeps taking credit for my ideas" as "my fell ..." and answered with the
/// falls card for an elderly parent, "my friend enid" as "my friend end" and answered a
/// friendship with what to do after a breakup.
///
/// The tables are gathered by name rather than listed again, so a word added to any of them is
/// fenced in the same turn it is added: the list of real words this replaces was rebuilt by
/// hand each time one was found bending a line ("kate" was "kale", "preston" was "presto").
pub fn every_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_tables = V::Undef;
    let mut v_words = V::Undef;
    let mut v_table = V::Undef;
    let mut v_name = V::Undef;
    let mut v_value = V::Undef;
    let mut v_items = V::Undef;
    let mut v_item = V::Undef;
    let mut v_word = V::Undef;
    if !rt::is_none(&rt::g(n::G__ENGINE_WORDS)) {
        return Ok(rt::g(n::G__ENGINE_WORDS));
    }
    let _ = rt::import_from(crate::understanding::ID, "body")?;
    let _ = rt::import_from(crate::understanding::ID, "kinds")?;
    let _ = rt::import_from(crate::understanding::ID, "topics")?;
    v_tables = V::tuple(vec![rt::namespace(ID)?, rt::namespace(crate::understanding::topics::ID)?, rt::namespace(crate::understanding::kinds::ID)?, rt::namespace(crate::understanding::body::ID)?]);
    v_words = rt::b(B::set, &[], &[])?;
    'l7: for x6 in rt::iter(&v_tables)? {
        v_table = x6;
        'l9: for x8 in rt::iter(&rt::method(&v_table, "items", &[], &[])?)? {
            let w10 = x8;
            let u10 = rt::unpack(&w10, 2)?;
            v_name = u10[0].clone();
            v_value = u10[1].clone();
            if (rt::truthy(&rt::method(&v_name, "startswith", &[rt::k(K + 4 /* _ */).clone()], &[])?) || rt::contains(&v_name, rt::k(K + 5 /* MISSPELLING */))?) {
                continue 'l9;
            }
            if rt::isa(&v_value, &[B::frozenset, B::set, B::tuple, B::list]) {
                v_items = v_value.clone();
            } else {
                if rt::isa(&v_value, &[B::dict]) {
                    v_items = rt::b(B::list, &[v_value.clone()], &[])?;
                } else {
                    continue 'l9;
                }
            }
            'l12: for x11 in rt::iter(&v_items)? {
                v_item = x11;
                if !rt::isa(&v_item, &[B::str]) {
                    continue 'l12;
                }
                'l14: for x13 in rt::iter(&rt::split(&rt::method(&rt::lower(&v_item)?, "replace", &[rt::k(K + 6 /* , */).clone(), rt::k(K + 7 /*   */).clone()], &[])?)?)? {
                    v_word = x13;
                    if rt::truthy(&rt::method(&v_word, "isalpha", &[], &[])?) {
                        let _ = rt::method(&v_words, "add", &[v_word.clone()], &[])?;
                    }
                }
            }
        }
    }
    rt::gset(n::G__ENGINE_WORDS, rt::b(B::frozenset, &[v_words.clone()], &[])?);
    return Ok(rt::g(n::G__ENGINE_WORDS));
}
static SIG_every_word: rt::Sig = rt::Sig { name: "every_word", params: &[], positional: 0, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_COMMON, rt::k(K + 8).clone());
    rt::gset(n::G_US_SPELLINGS, rt::k(K + 9).clone());
    let mut y15 = rt::g_checked(n::G_COMMON, "COMMON")?;
    let z15 = rt::k(K + 10).clone();
    rt::iadd(&mut y15, &z15)?;
    rt::gset(n::G_COMMON, y15);
    let mut y16 = rt::g_checked(n::G_COMMON, "COMMON")?;
    let z16 = rt::k(K + 11).clone();
    rt::iadd(&mut y16, &z16)?;
    rt::gset(n::G_COMMON, y16);
    let mut y17 = rt::g_checked(n::G_COMMON, "COMMON")?;
    let z17 = rt::k(K + 12).clone();
    rt::iadd(&mut y17, &z17)?;
    rt::gset(n::G_COMMON, y17);
    rt::gset(n::G_CORE, rt::k(K + 13).clone());
    rt::gset(n::G__words, rt::def(&SIG__words, vec![], self::_words));
    rt::gset(n::G_FEELINGS, self::_words(&[rt::k(K + 14).clone()])?);
    rt::gset(n::G_A_BODY_STATE, rt::b(B::frozenset, &[rt::split(rt::k(K + 15))?], &[])?);
    rt::gset(n::G_A_STATE, rt::bit_or(&rt::b(B::frozenset, &[rt::split(rt::k(K + 16))?], &[])?, &rt::g_checked(n::G_A_BODY_STATE, "A_BODY_STATE")?)?);
    rt::gset(n::G_STATES_SAID_ONTO_IM, rt::bit_or(&rt::bit_or(&rt::g_checked(n::G_FEELINGS, "FEELINGS")?, &rt::g_checked(n::G_A_STATE, "A_STATE")?)?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 17))?], &[])?)?);
    rt::gset(n::G_STATES_WITHOUT_G, rt::freeze({ let mut t18 = rt::Set::default();
    for x19 in rt::iter(&rt::bit_or(&rt::g_checked(n::G_FEELINGS, "FEELINGS")?, &rt::g_checked(n::G_A_STATE, "A_STATE")?)?)? {
    let v_word = x19;
    if !rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 18 /* g */).clone()], &[])?) { continue; }
    let y18 = rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?;
    rt::set_put(&mut t18, y18)?;
    }
t18 }));
    rt::gset(n::G_COMMON_NAMES, rt::b(B::frozenset, &[rt::split(rt::k(K + 19))?], &[])?);
    rt::gset(n::G_SOUNDS_LIKE_A_FEELING, rt::k(K + 20).clone());
    rt::gset(n::G_CORE_WORDS, rt::b(B::frozenset, &[rt::split(&rt::g_checked(n::G_CORE, "CORE")?)?], &[])?);
    rt::gset(n::G_CHAT, rt::k(K + 21).clone());
    let _ = rt::method(&rt::g_checked(n::G_CHAT, "CHAT")?, "update", &[rt::k(K + 22).clone()], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_CHAT, "CHAT")?, "update", &[rt::k(K + 23).clone()], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_CHAT, "CHAT")?, "update", &[rt::k(K + 24).clone()], &[])?;
    rt::gset(n::G_TYPED_CONTRACTIONS, rt::k(K + 25).clone());
    rt::gset(n::G_CONTRACTIONS, rt::k(K + 26).clone());
    let _ = rt::method(&rt::g_checked(n::G_CHAT, "CHAT")?, "update", &[rt::k(K + 27).clone()], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_CHAT, "CHAT")?, "update", &[rt::k(K + 28).clone()], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_CHAT, "CHAT")?, "update", &[rt::k(K + 29).clone()], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_CHAT, "CHAT")?, "update", &[rt::k(K + 30).clone()], &[])?;
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_MISSPELLINGS, rt::k(K + 31).clone());
    let _ = rt::method(&rt::g_checked(n::G_MISSPELLINGS, "MISSPELLINGS")?, "update", &[rt::k(K + 32).clone()], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_MISSPELLINGS, "MISSPELLINGS")?, "update", &[rt::k(K + 33).clone()], &[])?;
    Ok(())
}

fn init_2() -> R<()> {
    rt::gset(n::G_URGENT_MISSPELLINGS, rt::k(K + 34).clone());
    let _ = rt::method(&rt::g_checked(n::G_CHAT, "CHAT")?, "update", &[rt::k(K + 35).clone()], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_MISSPELLINGS, "MISSPELLINGS")?, "update", &[rt::k(K + 36).clone()], &[])?;
    rt::gset(n::G_JOINED_WORDS, rt::k(K + 37).clone());
    let _ = rt::method(&rt::g_checked(n::G_CHAT, "CHAT")?, "update", &[rt::k(K + 38).clone()], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_CHAT, "CHAT")?, "update", &[rt::k(K + 39).clone()], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_CHAT, "CHAT")?, "update", &[rt::k(K + 40).clone()], &[])?;
    rt::gset(n::G_DIALECT_STATES, rt::k(K + 41).clone());
    let _ = rt::method(&rt::g_checked(n::G_CHAT, "CHAT")?, "update", &[rt::g_checked(n::G_DIALECT_STATES, "DIALECT_STATES")?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_CHAT, "CHAT")?, "update", &[rt::k(K + 42).clone()], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_CHAT, "CHAT")?, "update", &[rt::k(K + 43).clone()], &[])?;
    rt::gset(n::G_EXPAND, rt::k(K + 44).clone());
    rt::gset(n::G_NEGATIONS, rt::b(B::frozenset, &[rt::split(rt::k(K + 45 /* not no never none nothing nobody neither nor cannot */))?], &[])?);
    rt::gset(n::G_BACKGROUND_STARTS, rt::b(B::frozenset, &[rt::split(rt::k(K + 46))?], &[])?);
    rt::gset(n::G_START_VERBS, rt::b(B::frozenset, &[rt::split(rt::k(K + 47))?], &[])?);
    rt::gset(n::G_PLACE_PREPS, rt::b(B::frozenset, &[rt::split(rt::k(K + 48 /* in at on near inside outside around from */))?], &[])?);
    rt::gset(n::G_CLAUSE_BREAKS, rt::b(B::frozenset, &[rt::split(rt::k(K + 49))?], &[])?);
    rt::gset(n::G_OPENERS, rt::k(K + 50).clone());
    let mut y20 = rt::g_checked(n::G_COMMON, "COMMON")?;
    let z20 = rt::k(K + 51).clone();
    rt::iadd(&mut y20, &z20)?;
    rt::gset(n::G_COMMON, y20);
    let mut y21 = rt::g_checked(n::G_COMMON, "COMMON")?;
    let z21 = rt::k(K + 52 /* \nbasin shin\n */).clone();
    rt::iadd(&mut y21, &z21)?;
    rt::gset(n::G_COMMON, y21);
    let mut y22 = rt::g_checked(n::G_COMMON, "COMMON")?;
    let z22 = rt::k(K + 53).clone();
    rt::iadd(&mut y22, &z22)?;
    rt::gset(n::G_COMMON, y22);
    let mut y23 = rt::g_checked(n::G_COMMON, "COMMON")?;
    let z23 = rt::k(K + 54 /* \ndesert deserts deserted deserting\n */).clone();
    rt::iadd(&mut y23, &z23)?;
    rt::gset(n::G_COMMON, y23);
    let mut y24 = rt::g_checked(n::G_COMMON, "COMMON")?;
    let z24 = rt::k(K + 55 /* \nhiya satay jerry kate preston unfit manic silly\n */).clone();
    rt::iadd(&mut y24, &z24)?;
    rt::gset(n::G_COMMON, y24);
    let mut y25 = rt::g_checked(n::G_COMMON, "COMMON")?;
    let z25 = rt::k(K + 56 /* \nhope sting freak shit crap cack brick puke barf throw\n */).clone();
    rt::iadd(&mut y25, &z25)?;
    rt::gset(n::G_COMMON, y25);
    let mut y26 = rt::g_checked(n::G_COMMON, "COMMON")?;
    let z26 = rt::k(K + 57 /* \nshitting crapping cacking\n */).clone();
    rt::iadd(&mut y26, &z26)?;
    rt::gset(n::G_COMMON, y26);
    let mut y27 = rt::g_checked(n::G_COMMON, "COMMON")?;
    let z27 = rt::k(K + 58).clone();
    rt::iadd(&mut y27, &z27)?;
    rt::gset(n::G_COMMON, y27);
    let mut y28 = rt::g_checked(n::G_COMMON, "COMMON")?;
    let z28 = rt::k(K + 59).clone();
    rt::iadd(&mut y28, &z28)?;
    rt::gset(n::G_COMMON, y28);
    rt::gset(n::G__DOUBLED_NOT_A_SLIP, rt::k(K + 60).clone());
    rt::gset(n::G_NOT_A_FEELING, rt::b(B::frozenset, &[rt::split(rt::k(K + 61))?], &[])?);
    rt::gset(n::G_REAL_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 62))?], &[])?);
    rt::gset(n::G_TYPED_WORDS, rt::b(B::frozenset, &[rt::split(&rt::g_checked(n::G__DOUBLED_NOT_A_SLIP, "_DOUBLED_NOT_A_SLIP")?)?], &[])?);
    rt::gset(n::G_REAL_IN, rt::b(B::frozenset, &[rt::split(rt::k(K + 63))?], &[])?);
    rt::gset(n::G_LAUGHTER, rt::b(B::frozenset, &[rt::split(rt::k(K + 64))?], &[])?);
    rt::gset(n::G_TRAITS, rt::b(B::frozenset, &[rt::split(rt::k(K + 65))?], &[])?);
    rt::gset(n::G_A_DESCRIBING, rt::b(B::frozenset, &[rt::split(rt::k(K + 66))?], &[])?);
    rt::gset(n::G_is_a_laugh, rt::def(&SIG_is_a_laugh, vec![], self::is_a_laugh));
    rt::gset(n::G_NOT_A_LAUGH, rt::b(B::frozenset, &[rt::split(rt::k(K + 67 /* huh halo helo hilo hola lolo lulu */))?], &[])?);
    rt::gset(n::G__LAUGH_RUN, rt::pattern(rt::k(K + 68 /* (?:ha|he|hi|ho|hu|l(?:ol)+)+ */), &V::Int(0))?);
    rt::gset(n::G__H_RUN, rt::pattern(rt::k(K + 69 /* h{2,} */), &V::Int(0))?);
    rt::gset(n::G_PLAIN_EXPANDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 70))?], &[])?);
    rt::gset(n::G_PLAIN_ONE_WORD, rt::b(B::frozenset, &[rt::split(rt::k(K + 71))?], &[])?);
    rt::gset(n::G_SAID_SHORT, rt::k(K + 72).clone());
    rt::gset(n::G_HANDOFF_LEADS, rt::k(K + 73).clone());
    rt::gset(n::G_HANDOFF_BRIDGES, rt::k(K + 74).clone());
    rt::gset(n::G_BODY_PARTS, rt::b(B::frozenset, &[rt::split(rt::k(K + 75))?], &[])?);
    rt::gset(n::G_PAIN_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 76))?], &[])?);
    rt::gset(n::G_CONFUSIONS, rt::k(K + 77).clone());
    rt::gset(n::G_CONFUSIONS_AFTER, { let mut d29 = rt::Dict::default();
rt::dict_put(&mut d29, rt::k(K + 78 /* loose */).clone(), V::tuple(vec![rt::k(K + 79 /* lose */).clone(), rt::b(B::frozenset, &[rt::split(rt::k(K + 80))?], &[])?]))?;
rt::dict_put(&mut d29, rt::k(K + 81 /* breath */).clone(), V::tuple(vec![rt::k(K + 82 /* breathe */).clone(), rt::b(B::frozenset, &[rt::split(rt::k(K + 83))?], &[])?]))?;
rt::dict_put(&mut d29, rt::k(K + 84 /* dos */).clone(), V::tuple(vec![rt::k(K + 85 /* does */).clone(), rt::b(B::frozenset, &[rt::split(rt::k(K + 86 /* what how why when where who which */))?], &[])?]))?;
V::dict(d29) });
    rt::gset(n::G_CONFUSIONS_BEFORE, { let mut d30 = rt::Dict::default();
rt::dict_put(&mut d30, rt::k(K + 87 /* quite */).clone(), V::tuple(vec![rt::k(K + 88 /* quiet */).clone(), rt::b(B::frozenset, &[rt::split(rt::k(K + 89 /* in at on for tonight today now please here there inside */))?], &[])?]))?;
V::dict(d30) });
    rt::gset(n::G_CONFUSIONS_IN_A_FEELING, { let mut d31 = rt::Dict::default();
rt::dict_put(&mut d31, rt::k(K + 90 /* board */).clone(), V::tuple(vec![rt::k(K + 91 /* bored */).clone(), rt::b(B::frozenset, &[rt::split(rt::k(K + 92))?], &[])?]))?;
V::dict(d31) });
    rt::gset(n::G_FEELING_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 93))?], &[])?);
    rt::gset(n::G_FEELING_LEAD, rt::b(B::frozenset, &[rt::split(rt::k(K + 94 /* im i'm iam am feel feels feeling felt getting being */))?], &[])?);
    rt::gset(n::G_CONFUSIONS_BEFORE_A_QUESTION, rt::k(K + 95).clone());
    rt::gset(n::G_QUESTION_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 96 /* when how why what if whether where who which */))?], &[])?);
    rt::gset(n::G__ENGINE_WORDS, V::None);
    rt::gset(n::G_every_word, rt::def(&SIG_every_word, vec![], self::every_word));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    init_1()?;
    init_2()?;
    Ok(())
}
