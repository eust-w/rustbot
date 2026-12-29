//! Generated from `bot/knowledge/friends.py` by tools/py2rs.py.
//!
//! Friends and relationships: money between friends, a friend gone quiet, saying a plain no.
//!
//! The replies give the actual sentence to say, because that is the part people are stuck on.
//! Birthdays and making friends are in bot/knowledge/family.py; a message to cancel dinner is
//! bot/knowledge/wording.py's, so neither is repeated here.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 183;
const K: u32 = 26107;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 15677;
    pub const G_owns_the_deed: u32 = 15678;
    pub const G_KEEP_QUALITY_WORDS: u32 = 15679;
    pub const G_entry: u32 = 15680;
    pub const G_TALKING_IS_NOT_A_CHAT: u32 = 15681;
    pub const G__COOKING_FOR_THEM: u32 = 15682;
    pub const G__not_cooking_for_them: u32 = 15683;
    pub const G_ANSWERS: u32 = 15684;
    pub const G__GESTURE: u32 = 15685;
    pub const G__LOW_MOOD: u32 = 15686;
    pub const G__not_a_plain_gesture: u32 = 15687;
    pub const G__THE_PERSON: u32 = 15688;
    pub const G__THE_TALK: u32 = 15689;
    pub const G__names_a_person_and_is_not_a_deed: u32 = 15690;
    pub const G__names_a_person_or_the_talk: u32 = 15691;
    pub const G_HELPING_ASK: u32 = 15692;
    pub const G_HELPING_PERSON: u32 = 15693;
    pub const G_HELPING_TROUBLE: u32 = 15694;
    pub const G__SAID_IN_A_LANGUAGE: u32 = 15695;
    pub const G_said_in_a_language: u32 = 15696;
    pub const G_ENTRIES: u32 = 15697;
}


/// False when the line is about cooking for the people it names, not meeting them.
pub fn _not_cooking_for_them(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(true));
    }
    v_said = rt::str(&{ let o2 = rt::get(&v_understood, rt::k(K + 2 /* clean */))?; if rt::truthy(&o2) { o2 } else { { let o1 = rt::get(&v_understood, rt::k(K + 1 /* text */))?; if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } } } });
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__COOKING_FOR_THEM), "search", &[v_said.clone()], &[])?)));
}
static SIG__not_cooking_for_them: rt::Sig = rt::Sig { name: "_not_cooking_for_them", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the line asks for a treat for someone and says nothing about how they are.
pub fn _not_a_plain_gesture(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(true));
    }
    v_said = rt::str(&{ let o4 = rt::get(&v_understood, rt::k(K + 2 /* clean */))?; if rt::truthy(&o4) { o4 } else { { let o3 = rt::get(&v_understood, rt::k(K + 1 /* text */))?; if rt::truthy(&o3) { o3 } else { rt::k(K + 0 /*  */).clone() } } } });
    if !rt::truthy(&rt::method(&rt::g(n::G__GESTURE), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__LOW_MOOD), "search", &[v_said.clone()], &[])?)));
}
static SIG__not_a_plain_gesture: rt::Sig = rt::Sig { name: "_not_a_plain_gesture", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// `_names_a_person_or_the_talk`, and not a line where the hurt is the speaker's own to mend.
///
/// "i hurt my husbands feelings" names a person and the talk, so this row was reached - but the
/// script it gives is for raising a complaint of their own, and the answer they need is what to do
/// about the hurt (bot/compose/repair.py).
pub fn _names_a_person_and_is_not_a_deed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok({ let o5 = self::_names_a_person_or_the_talk(&[v_understood.clone()])?; if !rt::truthy(&o5) { o5 } else { V::Bool(!rt::truthy(&crate::compose::repair::owns_the_deed(&[v_understood.clone()])?)) } });
}
static SIG__names_a_person_and_is_not_a_deed: rt::Sig = rt::Sig { name: "_names_a_person_and_is_not_a_deed", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// A hard conversation is about someone, or about the talk; a body is neither.
pub fn _names_a_person_or_the_talk(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_whole = V::Undef;
    v_words = rt::join(rt::k(K + 3 /*   */), { let mut l6: Vec<V> = Vec::new();
    for x7 in rt::iter(&{ let o8 = rt::get(&v_understood, rt::k(K + 5 /* words */))?; if rt::truthy(&o8) { o8 } else { rt::k(K + 4).clone() } })? {
    let v_word = x7;
    l6.push(rt::lower(&rt::str(&v_word))?);
    }
l6 })?;
    v_whole = rt::rem(rt::k(K + 6 /*  %s  */), &rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&v_words)?], &[])?)?;
    return Ok(V::Bool({ let mut r9 = false;
    'g9: for x10 in rt::iter(&rt::add(&rt::g(n::G__THE_PERSON), &rt::g(n::G__THE_TALK))?)? {
    let v_part = x10;
    if rt::contains(&v_whole, &v_part)? { r9 = true; break 'g9; }
    }
r9 }));
}
static SIG__names_a_person_or_the_talk: rt::Sig = rt::Sig { name: "_names_a_person_or_the_talk", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks for the words in another language, which is study.py's question.
pub fn said_in_a_language(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&{ let o12 = rt::get(&v_understood, rt::k(K + 2 /* clean */))?; if rt::truthy(&o12) { o12 } else { { let o11 = rt::get(&v_understood, rt::k(K + 1 /* text */))?; if rt::truthy(&o11) { o11 } else { rt::k(K + 0 /*  */).clone() } } } })?;
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__SAID_IN_A_LANGUAGE), "search", &[v_text.clone()], &[])?)));
}
static SIG_said_in_a_language: rt::Sig = rt::Sig { name: "said_in_a_language", params: &["understood"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_owns_the_deed, rt::import_from(crate::compose::repair::ID, "owns_the_deed")?);
    rt::gset(n::G_KEEP_QUALITY_WORDS, rt::import_from(crate::knowledge::dishes::ID, "KEEP_QUALITY_WORDS")?);
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_TALKING_IS_NOT_A_CHAT, rt::import_from(crate::knowledge::wording::ID, "TALKING_IS_NOT_A_CHAT")?);
    rt::gset(n::G__COOKING_FOR_THEM, rt::pattern(rt::k(K + 7), &V::Int(2))?);
    rt::gset(n::G__not_cooking_for_them, rt::def(&SIG__not_cooking_for_them, vec![], self::_not_cooking_for_them));
    rt::gset(n::G_ANSWERS, rt::k(K + 8).clone());
    rt::gset(n::G__GESTURE, rt::pattern(rt::k(K + 9), &V::Int(2))?);
    rt::gset(n::G__LOW_MOOD, rt::pattern(rt::k(K + 10), &V::Int(2))?);
    rt::gset(n::G__not_a_plain_gesture, rt::def(&SIG__not_a_plain_gesture, vec![], self::_not_a_plain_gesture));
    rt::gset(n::G__THE_PERSON, rt::k(K + 11).clone());
    rt::gset(n::G__THE_TALK, rt::k(K + 12).clone());
    rt::gset(n::G__names_a_person_and_is_not_a_deed, rt::def(&SIG__names_a_person_and_is_not_a_deed, vec![], self::_names_a_person_and_is_not_a_deed));
    rt::gset(n::G__names_a_person_or_the_talk, rt::def(&SIG__names_a_person_or_the_talk, vec![], self::_names_a_person_or_the_talk));
    rt::gset(n::G_HELPING_ASK, rt::k(K + 13).clone());
    rt::gset(n::G_HELPING_PERSON, rt::k(K + 14).clone());
    rt::gset(n::G_HELPING_TROUBLE, rt::k(K + 15).clone());
    rt::gset(n::G__SAID_IN_A_LANGUAGE, rt::pattern(rt::k(K + 16), &V::Int(0))?);
    rt::gset(n::G_said_in_a_language, rt::def(&SIG_said_in_a_language, vec![], self::said_in_a_language));
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 17 /* passive-aggressive-backhanded */).clone(), rt::k(K + 18).clone(), rt::k(K + 19).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 20 /* off-with-me */).clone(), rt::k(K + 21).clone(), rt::k(K + 22).clone(), rt::k(K + 23).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["reading"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    Ok(V::Bool(!rt::truthy(&crate::compose::repair::owns_the_deed(&[v_reading.clone()])?)))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 24 /* cant-pay-back */).clone(), rt::k(K + 25).clone(), rt::k(K + 26).clone(), rt::k(K + 27).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 28 /* owe-friend-money */).clone(), rt::k(K + 29).clone(), rt::k(K + 30).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 31 /* forgive-someone */).clone(), rt::k(K + 32).clone(), rt::k(K + 33).clone(), rt::k(K + 34).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 35 /* forgive-yourself */).clone(), rt::k(K + 36).clone(), rt::k(K + 37).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 38 /* friend-quiet */).clone(), rt::k(K + 39).clone(), rt::k(K + 40).clone(), rt::k(K + 41).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["reading"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    Ok(V::Bool(!rt::truthy(&crate::compose::repair::owns_the_deed(&[v_reading.clone()])?)))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 42 /* ask-whats-wrong */).clone(), rt::k(K + 43).clone(), rt::k(K + 44).clone(), rt::k(K + 45).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["reading"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    Ok(V::Bool(!rt::truthy(&crate::compose::repair::owns_the_deed(&[v_reading.clone()])?)))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 46 /* introduce-friends */).clone(), rt::k(K + 47).clone(), rt::k(K + 48).clone(), rt::k(K + 49).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 50 /* better-listener */).clone(), rt::k(K + 51).clone(), rt::k(K + 52).clone(), rt::k(K + 53).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 54 /* text-after-date */).clone(), rt::k(K + 55).clone(), rt::k(K + 56).clone(), rt::k(K + 57).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 58 /* cheer-someone-up */).clone(), rt::k(K + 59).clone(), rt::k(K + 60).clone(), rt::k(K + 61).clone(), V::Int(0), rt::k(K + 62).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_a_plain_gesture), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 63 /* help-someone-through */).clone(), V::tuple(vec![rt::g_checked(n::G_HELPING_ASK, "HELPING_ASK")?, rt::g_checked(n::G_HELPING_PERSON, "HELPING_PERSON")?]), rt::k(K + 64).clone(), rt::k(K + 65).clone(), V::Int(1), rt::g_checked(n::G_HELPING_TROUBLE, "HELPING_TROUBLE")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 66 /* a-favour-i-said-yes-to */).clone(), rt::k(K + 67).clone(), rt::k(K + 68).clone(), rt::k(K + 69).clone(), V::Int(1), rt::k(K + 70).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 71 /* meet-parents */).clone(), rt::k(K + 72).clone(), rt::k(K + 73).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_cooking_for_them), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 74 /* ask-someone-out */).clone(), rt::k(K + 75).clone(), rt::k(K + 76).clone(), rt::add(rt::k(K + 77), &rt::g_checked(n::G_KEEP_QUALITY_WORDS, "KEEP_QUALITY_WORDS")?)?, V::Int(0), rt::k(K + 78).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 79 /* friend-busy */).clone(), rt::k(K + 80).clone(), rt::k(K + 81).clone(), rt::k(K + 82).clone(), V::Int(0), rt::k(K + 83).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 84 /* keep-a-conversation-going */).clone(), rt::k(K + 85).clone(), rt::k(K + 86).clone(), rt::k(K + 87).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 88 /* end-a-conversation-leave */).clone(), rt::k(K + 89).clone(), rt::k(K + 90).clone(), rt::add(&rt::g_checked(n::G_TALKING_IS_NOT_A_CHAT, "TALKING_IS_NOT_A_CHAT")?, rt::k(K + 91))?, V::Int(1), rt::k(K + 92).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok(V::Bool(!rt::truthy(&self::said_in_a_language(&[v_understood.clone()])?)))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 93 /* make-my-excuses */).clone(), rt::k(K + 94).clone(), rt::k(K + 95).clone(), rt::k(K + 96).clone(), V::Int(0), rt::k(K + 97).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 98 /* hard-conversation */).clone(), rt::k(K + 99).clone(), rt::k(K + 100).clone(), rt::k(K + 101).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__names_a_person_and_is_not_a_deed), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 102 /* say-where-the-line-is */).clone(), rt::k(K + 103).clone(), rt::k(K + 104).clone(), rt::k(K + 105).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 106 /* turn-down-a-drink */).clone(), rt::k(K + 107).clone(), rt::k(K + 108).clone(), rt::k(K + 109).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

fn init_2() -> R<()> {
    let mut y13 = rt::g_checked(n::G_ENTRIES, "ENTRIES")?;
    let z13 = V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 110 /* polite-distance */).clone(), rt::k(K + 111).clone(), rt::k(K + 112).clone(), rt::k(K + 113).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 114 /* decline-a-date-kindly */).clone(), rt::k(K + 115).clone(), rt::k(K + 116).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 117).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]);
    rt::iadd(&mut y13, &z13)?;
    rt::gset(n::G_ENTRIES, y13);
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 118 /* bot-can-i-trust-you */).clone(), rt::k(K + 119).clone(), rt::k(K + 120).clone(), rt::k(K + 121).clone(), V::Int(0), rt::k(K + 122).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 123 /* bot-keeps-a-secret */).clone(), rt::k(K + 124).clone(), rt::k(K + 125).clone(), rt::k(K + 126).clone(), V::Int(0), rt::k(K + 127).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 128 /* midlife-crisis */).clone(), rt::k(K + 129).clone(), rt::k(K + 130).clone(), rt::k(K + 131).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    init_1()?;
    init_2()?;
    Ok(())
}
