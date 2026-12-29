//! Generated from `bot/memory/filler.py` by tools/py2rs.py.
//!
//! The chat-speak people hang off the end of a line, and the line without it.
//!
//! It is not part of what they told you: the fact is "my sister is called meg", and "you said your
//! sister is called meg to be honest" says the fact back with a shrug on it. The reply that notes a
//! line, the summary that quotes it, and the plan the store keeps all read this, so the words that
//! are only a shrug are dropped in one place rather than three.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 318;
const K: u32 = 58403;

/// Where this module keeps its names.
pub mod n {
    pub const G_TAIL_OFF: u32 = 26181;
    pub const G_TAIL_PHRASES: u32 = 26182;
    pub const G_IN_THE_WAY: u32 = 26183;
    pub const G_without_filler: u32 = 26184;
    pub const G_ASK_TAIL: u32 = 26185;
    pub const G_without_the_end_shrug: u32 = 26186;
    pub const G_without_the_shrug: u32 = 26187;
}


/// `said` without the chat-speak hanging off the end: "im veggie tho" -> "im veggie".
pub fn without_filler(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_text = V::Undef;
    let mut v_changed = V::Undef;
    let mut v_stripped = V::Undef;
    let mut v_low = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_cut = V::Undef;
    v_words = rt::split(&rt::str(&{ let o1 = v_said.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } }))?;
    'l2: loop {
        if !(rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))? && rt::contains(&rt::g(n::G_TAIL_OFF), &rt::method(&rt::lower(&rt::index(&v_words, &V::Int(-1))?)?, "strip", &[rt::k(K + 1 /* .,;:!? */).clone()], &[])?)?) { break 'l2; }
        let _ = rt::method(&v_words, "pop", &[], &[])?;
    }
    v_text = rt::method(rt::k(K + 2 /*   */), "join", &[v_words.clone()], &[])?;
    v_changed = V::Bool(true);
    'l3: loop {
        if !(rt::truthy(&v_changed) && rt::truthy(&v_text)) { break 'l3; }
        v_changed = V::Bool(false);
        v_stripped = rt::method(&v_text, "rstrip", &[rt::k(K + 3 /*  .,;:!? */).clone()], &[])?;
        v_low = rt::lower(&v_stripped)?;
        'l5: for x4 in rt::iter(&rt::g(n::G_TAIL_PHRASES))? {
            v_phrase = x4;
            if (rt::truthy(&rt::method(&v_low, "endswith", &[rt::add(rt::k(K + 2 /*   */), &v_phrase)?], &[])?) || rt::eq(&v_low, &v_phrase)) {
                v_cut = rt::method(&rt::slice(&v_stripped, &V::None, &rt::sub(&V::int(rt::len(&v_stripped)?), &V::int(rt::len(&v_phrase)?))?, &V::None)?, "rstrip", &[rt::k(K + 4 /*  ,;:- */).clone()], &[])?;
                if rt::truthy(&v_cut) {
                    v_text = rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&v_cut)?], &[])?;
                    v_changed = V::Bool(true);
                }
                break 'l5;
            }
        }
    }
    return Ok(v_text.clone());
}
static SIG_without_filler: rt::Sig = rt::Sig { name: "without_filler", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// `said` without the shrug hung on the end of an ask: "how old is my son by the way".
pub fn without_the_end_shrug(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_changed = V::Undef;
    let mut v_stripped = V::Undef;
    let mut v_low = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_cut = V::Undef;
    v_text = rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::str(&{ let o6 = v_said.clone(); if rt::truthy(&o6) { o6 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    v_changed = V::Bool(true);
    'l7: loop {
        if !(rt::truthy(&v_changed) && rt::truthy(&v_text)) { break 'l7; }
        v_changed = V::Bool(false);
        v_stripped = rt::method(&v_text, "rstrip", &[rt::k(K + 3 /*  .,;:!? */).clone()], &[])?;
        v_low = rt::lower(&v_stripped)?;
        'l9: for x8 in rt::iter(&rt::b(B::sorted, &[rt::g(n::G_ASK_TAIL)], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
            v_phrase = x8;
            if (rt::truthy(&rt::method(&v_low, "endswith", &[rt::add(rt::k(K + 2 /*   */), &v_phrase)?], &[])?) || rt::eq(&v_low, &v_phrase)) {
                v_cut = rt::method(&rt::slice(&v_stripped, &V::None, &rt::sub(&V::int(rt::len(&v_stripped)?), &V::int(rt::len(&v_phrase)?))?, &V::None)?, "rstrip", &[rt::k(K + 4 /*  ,;:- */).clone()], &[])?;
                if rt::truthy(&v_cut) {
                    v_text = rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&v_cut)?], &[])?;
                    v_changed = V::Bool(true);
                }
                break 'l9;
            }
        }
    }
    return Ok(v_text.clone());
}
static SIG_without_the_end_shrug: rt::Sig = rt::Sig { name: "without_the_end_shrug", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// `said` without the fillers in the middle of it: "what can i actually do" -> "what can i do".
///
/// One word is always left, so a line that was nothing but a shrug comes back as it was.
pub fn without_the_shrug(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_kept = V::Undef;
    v_words = rt::split(&rt::str(&{ let o10 = v_said.clone(); if rt::truthy(&o10) { o10 } else { rt::k(K + 0 /*  */).clone() } }))?;
    v_kept = V::list({ let mut l11: Vec<V> = Vec::new();
    for x12 in rt::iter(&v_words)? {
    let v_word = x12;
    if !!rt::contains(&rt::g(n::G_IN_THE_WAY), &rt::method(&rt::lower(&v_word)?, "strip", &[rt::k(K + 1 /* .,;:!? */).clone()], &[])?)? { continue; }
    l11.push(v_word.clone());
    }
l11 });
    return Ok(if rt::truthy(&v_kept) { rt::method(rt::k(K + 2 /*   */), "join", &[v_kept.clone()], &[])? } else { rt::method(rt::k(K + 2 /*   */), "join", &[v_words.clone()], &[])? });
}
static SIG_without_the_shrug: rt::Sig = rt::Sig { name: "without_the_shrug", params: &["said"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_TAIL_OFF, rt::b(B::frozenset, &[rt::split(rt::k(K + 5))?], &[])?);
    rt::gset(n::G_TAIL_PHRASES, rt::k(K + 6).clone());
    rt::gset(n::G_IN_THE_WAY, rt::b(B::frozenset, &[rt::split(rt::k(K + 7 /* actually really honestly literally genuinely basically */))?], &[])?);
    rt::gset(n::G_without_filler, rt::def(&SIG_without_filler, vec![], self::without_filler));
    rt::gset(n::G_ASK_TAIL, rt::k(K + 8).clone());
    rt::gset(n::G_without_the_end_shrug, rt::def(&SIG_without_the_end_shrug, vec![], self::without_the_end_shrug));
    rt::gset(n::G_without_the_shrug, rt::def(&SIG_without_the_shrug, vec![], self::without_the_shrug));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
