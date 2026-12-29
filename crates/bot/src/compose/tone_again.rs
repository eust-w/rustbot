//! Generated from `bot/compose/tone_again.py` by tools/py2rs.py.
//!
//! The draft the bot has just written, said again in the tone that was asked for.
//!
//!     i need to write to my landlord
//!       "Happy to write it for you. Tell me what you want them to know or do, and roughly what
//!        tone, and I'll put a version together you can edit."
//!     the boiler has been broken for 2 weeks
//!       'Something like this works: "Hi, the boiler has been broken for 2 weeks. Thanks."'
//!     make it firm but polite
//!       "That's beyond what I know well, sorry. Searching for it will turn up better sources than I
//!        can offer; tell me what you find and I'll help you weigh it up."
//!
//! Nothing in that last reply is true: the ask is not a fact about the world and there is nothing to
//! search for. It is an edit of words the bot itself printed a turn ago, and the person is not asking
//! the internet to make their message firmer - they are asking the bot. So the bot does it: the draft
//! comes back with the hedges out and the ask in, or one word shorter, or with the courtesy put in.
//!
//! What this reads, and what it keeps off, because a wrong draft is worse than the shrug it replaces:
//!
//! - the line has to be **tone only**. "make it firm but polite" names no subject; "make the boiler
//!   message firm" does, and that is a drafting question for `draft.py`;
//! - the reply just given has to **hold the draft**, in quotes. "make it firmer" three turns after a
//!   recipe has no words to edit, and inventing a message is not an improvement;
//! - a draft about a person still gets its tone changed: the edit is the tone, not the content.
//!
//! It is consulted from `fallback_chain.py` before the pools, in place of the search hedge.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 112;
const K: u32 = 8737;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 9793;
    pub const G_FIRM: u32 = 9794;
    pub const G_POLITE: u32 = 9795;
    pub const G_SHORT: u32 = 9796;
    pub const G_FORMAL: u32 = 9797;
    pub const G_CASUAL: u32 = 9798;
    pub const G_FRAME: u32 = 9799;
    pub const G_SOFT: u32 = 9800;
    pub const G_SOFT_WORDS: u32 = 9801;
    pub const G_THE_ASK: u32 = 9802;
    pub const G_DATE_ASKED: u32 = 9803;
    pub const G_THANKED: u32 = 9804;
    pub const G_CONTRACTIONS: u32 = 9805;
    pub const G_HELLO: u32 = 9806;
    pub const G_SIGN_OFF: u32 = 9807;
    pub const G__clean: u32 = 9808;
    pub const G_LESS: u32 = 9809;
    pub const G_TURNED_OVER: u32 = 9810;
    pub const G_TONE_EXTRA: u32 = 9811;
    pub const G__tones: u32 = 9812;
    pub const G__is_tone_only: u32 = 9813;
    pub const G__the_draft: u32 = 9814;
    pub const G__the_draft_near: u32 = 9815;
    pub const G__firm: u32 = 9816;
    pub const G__polite: u32 = 9817;
    pub const G__short: u32 = 9818;
    pub const G__formal: u32 = 9819;
    pub const G__casual: u32 = 9820;
    pub const G_FIRM_LINES: u32 = 9821;
    pub const G_POLITE_LINES: u32 = 9822;
    pub const G_SHORT_LINES: u32 = 9823;
    pub const G_FORMAL_LINES: u32 = 9824;
    pub const G_CASUAL_LINES: u32 = 9825;
    pub const G_BOTH_LINES: u32 = 9826;
    pub const G_ALREADY: u32 = 9827;
    pub const G_retone: u32 = 9828;
}


pub fn _clean(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_low = V::Undef;
    v_low = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::str(&{ let o1 = v_line.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?, "replace", &[rt::k(K + 2 /* ’ */).clone(), rt::k(K + 3 /* ' */).clone()], &[])?)?], &[])?;
    return Ok(rt::b(B::re_sub, &[rt::k(K + 4 /* [^a-z' -] */).clone(), rt::k(K + 0 /*   */).clone(), v_low.clone()], &[])?);
}
static SIG__clean: rt::Sig = rt::Sig { name: "_clean", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The tones the line names, in the order they are read.
pub fn _tones(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_low = a[0].clone();
    let mut v_turned = V::Undef;
    let mut v_word = V::Undef;
    let mut v_found = V::Undef;
    let mut v_name = V::Undef;
    let mut v_group = V::Undef;
    v_turned = rt::b(B::set, &[], &[])?;
    'l3: for x2 in rt::iter(&rt::method(&rt::g(n::G_LESS), "findall", &[v_low.clone()], &[])?)? {
        v_word = x2;
        if rt::contains(&rt::g(n::G_TURNED_OVER), &v_word)? {
            let _ = rt::method(&v_turned, "add", &[rt::index(&rt::g(n::G_TURNED_OVER), &v_word)?], &[])?;
        }
    }
    v_found = V::list({ let mut l4: Vec<V> = Vec::new();
    for x5 in rt::iter(rt::k(K + 5))? {
    let v_name = x5;
    if !rt::contains(&v_turned, &v_name)? { continue; }
    l4.push(v_name.clone());
    }
l4 });
    'l7: for x6 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 6 /* [a-z']+ */).clone(), v_low.clone()], &[])?)? {
        v_word = x6;
        'l9: for x8 in rt::iter(&V::tuple(vec![V::tuple(vec![rt::k(K + 7 /* firm */).clone(), rt::g(n::G_FIRM)]), V::tuple(vec![rt::k(K + 8 /* polite */).clone(), rt::g(n::G_POLITE)]), V::tuple(vec![rt::k(K + 9 /* short */).clone(), rt::g(n::G_SHORT)]), V::tuple(vec![rt::k(K + 10 /* formal */).clone(), rt::g(n::G_FORMAL)]), V::tuple(vec![rt::k(K + 11 /* casual */).clone(), rt::g(n::G_CASUAL)])]))? {
            let w10 = x8;
            let u10 = rt::unpack(&w10, 2)?;
            v_name = u10[0].clone();
            v_group = u10[1].clone();
            if (rt::contains(&v_group, &v_word)? && !rt::contains(&v_found, &v_name)?) {
                let _ = rt::method(&v_found, "append", &[v_name.clone()], &[])?;
            }
        }
    }
    return Ok(v_found.clone());
}
static SIG__tones: rt::Sig = rt::Sig { name: "_tones", params: &["low"], positional: 1, vararg: false, kwarg: false };

/// True when nothing but a tone is named: no subject for anybody to look up.
pub fn _is_tone_only(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_low = a[0].clone();
    let mut v_left = V::Undef;
    v_left = V::list({ let mut l11: Vec<V> = Vec::new();
    for x12 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 6 /* [a-z']+ */).clone(), v_low.clone()], &[])?)? {
    let v_w = x12;
    if !(!rt::contains(&rt::g(n::G_FIRM), &v_w)? && !rt::contains(&rt::g(n::G_POLITE), &v_w)? && !rt::contains(&rt::g(n::G_SHORT), &v_w)? && !rt::contains(&rt::g(n::G_FORMAL), &v_w)? && !rt::contains(&rt::g(n::G_CASUAL), &v_w)? && !rt::contains(&rt::g(n::G_TONE_EXTRA), &v_w)? && !rt::truthy(&rt::method(&rt::g(n::G_FRAME), "fullmatch", &[v_w.clone()], &[])?)) { continue; }
    l11.push(v_w.clone());
    }
l11 });
    return Ok(V::Bool(!rt::truthy(&v_left)));
}
static SIG__is_tone_only: rt::Sig = rt::Sig { name: "_is_tone_only", params: &["low"], positional: 1, vararg: false, kwarg: false };

/// The message the bot handed over, or "" when the last reply held none.
pub fn _the_draft(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_pattern = V::Undef;
    let mut v_found = V::Undef;
    v_text = rt::str(&{ let o13 = v_text.clone(); if rt::truthy(&o13) { o13 } else { rt::k(K + 1 /*  */).clone() } });
    'l15: for x14 in rt::iter(rt::k(K + 12))? {
        v_pattern = x14;
        v_found = rt::b(B::re_search, &[v_pattern.clone(), v_text.clone()], &[])?;
        if rt::truthy(&v_found) {
            return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::method(&v_found, "group", &[V::Int(1)], &[])?)?], &[])?);
        }
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__the_draft: rt::Sig = rt::Sig { name: "_the_draft", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The draft in the last reply, or in the one before it.
///
/// A person says thank you between the draft and the change of tone ("cheers - can you make it
/// shorter"), and the words to edit are still exactly as the bot wrote them. Older than that and
/// the chat has moved on, so nothing is picked up.
pub fn _the_draft_near(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_draft = V::Undef;
    v_turns = rt::slice(&rt::b(B::list, &[{ let o16 = rt::get(&v_memory, rt::k(K + 13 /* turns */))?; if rt::truthy(&o16) { o16 } else { V::list(vec![]) } }], &[])?, &V::Int(-2), &V::None, &V::None)?;
    'l18: for x17 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_turn = x17;
        v_draft = self::_the_draft(&[rt::get(&{ let o20 = v_turn.clone(); if rt::truthy(&o20) { o20 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 14 /* bot */))?])?;
        if rt::truthy(&v_draft) {
            return Ok(v_draft.clone());
        }
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__the_draft_near: rt::Sig = rt::Sig { name: "_the_draft_near", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The same message with the apology, the hedge and the "whenever" taken out.
pub fn _firm(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_draft = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_instead = V::Undef;
    v_said = v_draft.clone();
    'l22: for x21 in rt::iter(&rt::g(n::G_SOFT))? {
        let w23 = x21;
        let u23 = rt::unpack(&w23, 2)?;
        v_pattern = u23[0].clone();
        v_instead = u23[1].clone();
        v_said = rt::b(B::re_sub, &[v_pattern.clone(), v_instead.clone(), v_said.clone()], &[("flags", V::Int(2))])?;
    }
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&v_said)?], &[])?;
    v_said = rt::strip(&rt::method(&rt::g(n::G_SIGN_OFF), "sub", &[rt::k(K + 1 /*  */).clone(), v_said.clone()], &[])?)?;
    if !rt::truthy(&rt::method(&rt::g(n::G_THE_ASK), "search", &[v_said.clone()], &[])?) {
        v_said = rt::add(&rt::method(&v_said, "rstrip", &[rt::k(K + 15 /*  .;, */).clone()], &[])?, rt::k(K + 16 /* . Please confirm when it will be done */))?;
    }
    v_said = rt::method(&v_said, "rstrip", &[rt::k(K + 15 /*  .;, */).clone()], &[])?;
    return Ok(if rt::truthy(&rt::method(&v_said, "endswith", &[rt::k(K + 17).clone()], &[])?) { v_said.clone() } else { rt::add(&v_said, rt::k(K + 18 /* . */))? });
}
static SIG__firm: rt::Sig = rt::Sig { name: "_firm", params: &["draft"], positional: 1, vararg: false, kwarg: false };

/// The same message with one courtesy on it: the ask is already there, the thanks are not.
pub fn _polite(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_draft = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::strip(&rt::method(&rt::g(n::G_SIGN_OFF), "sub", &[rt::k(K + 1 /*  */).clone(), rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&v_draft)?], &[])?], &[])?)?;
    if (!rt::truthy(&rt::b(B::re_search, &[rt::k(K + 19 /* \\bplease\\b */).clone(), v_said.clone(), V::Int(2)], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_THE_ASK), "search", &[v_said.clone()], &[])?)) {
        v_said = rt::method(&v_said, "rstrip", &[rt::k(K + 15 /*  .;, */).clone()], &[])?;
        if rt::truthy(&rt::method(&v_said, "endswith", &[rt::k(K + 20 /* ? */).clone()], &[])?) {
            v_said = rt::add(&rt::method(&rt::slice(&v_said, &V::None, &V::Int(-1), &V::None)?, "rstrip", &[], &[])?, rt::k(K + 21 /* , please? */))?;
        } else {
            v_said = rt::add(&v_said, rt::k(K + 22 /* , please */))?;
        }
    } else {
        if !rt::truthy(&rt::method(&rt::g(n::G_THE_ASK), "search", &[v_said.clone()], &[])?) {
            v_said = rt::add(&rt::method(&v_said, "rstrip", &[rt::k(K + 15 /*  .;, */).clone()], &[])?, rt::k(K + 23 /* . Please let me know what happens next */))?;
        }
    }
    v_said = rt::method(&v_said, "rstrip", &[rt::k(K + 15 /*  .;, */).clone()], &[])?;
    if !rt::truthy(&rt::method(&rt::g(n::G_THANKED), "search", &[v_said.clone()], &[])?) {
        v_said = rt::add(&v_said, &if rt::truthy(&rt::method(&v_said, "endswith", &[rt::k(K + 24).clone()], &[])?) { rt::k(K + 25 /*  Thank you. */).clone() } else { rt::k(K + 26 /* . Thank you */).clone() })?;
    }
    return Ok(if rt::truthy(&rt::method(&v_said, "endswith", &[rt::k(K + 17).clone()], &[])?) { v_said.clone() } else { rt::add(&v_said, rt::k(K + 18 /* . */))? });
}
static SIG__polite: rt::Sig = rt::Sig { name: "_polite", params: &["draft"], positional: 1, vararg: false, kwarg: false };

/// The first sentence and the ask, which is what a shorter version keeps.
pub fn _short(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_draft = a[0].clone();
    let mut v_parts = V::Undef;
    let mut v_asked = V::Undef;
    v_parts = V::list({ let mut l24: Vec<V> = Vec::new();
    for x25 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 27 /* (?<=[.?!])\\s+ */).clone(), rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&v_draft)?], &[])?], &[])?)? {
    let v_p = x25;
    if !rt::truthy(&rt::strip(&v_p)?) { continue; }
    l24.push(rt::strip(&v_p)?);
    }
l24 });
    if !rt::truthy(&v_parts) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if rt::eq(&V::int(rt::len(&v_parts)?), &V::Int(1)) {
        return Ok(rt::index(&v_parts, &V::Int(0))?);
    }
    v_asked = V::list({ let mut l26: Vec<V> = Vec::new();
    for x27 in rt::iter(&rt::slice(&v_parts, &V::Int(1), &V::None, &V::None)?)? {
    let v_p = x27;
    if !rt::truthy(&rt::method(&rt::g(n::G_THE_ASK), "search", &[v_p.clone()], &[])?) { continue; }
    l26.push(v_p.clone());
    }
l26 });
    return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[rt::add(&V::list(vec![rt::index(&v_parts, &V::Int(0))?]), &rt::slice(&v_asked, &V::None, &V::Int(1), &V::None)?)?], &[])?);
}
static SIG__short: rt::Sig = rt::Sig { name: "_short", params: &["draft"], positional: 1, vararg: false, kwarg: false };

pub fn _formal(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_draft = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_instead = V::Undef;
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&v_draft)?], &[])?;
    'l29: for x28 in rt::iter(&rt::g(n::G_CONTRACTIONS))? {
        let w30 = x28;
        let u30 = rt::unpack(&w30, 2)?;
        v_pattern = u30[0].clone();
        v_instead = u30[1].clone();
        v_said = rt::b(B::re_sub, &[v_pattern.clone(), v_instead.clone(), v_said.clone()], &[("flags", V::Int(2))])?;
    }
    v_said = rt::method(&rt::g(n::G_HELLO), "sub", &[rt::k(K + 28 /* Dear Sir or Madam,  */).clone(), v_said.clone()], &[])?;
    if !rt::truthy(&rt::method(&v_said, "startswith", &[rt::k(K + 29 /* Dear */).clone()], &[])?) {
        v_said = rt::add(rt::k(K + 28 /* Dear Sir or Madam,  */), &v_said)?;
    }
    v_said = rt::method(&rt::g(n::G_SIGN_OFF), "sub", &[rt::k(K + 30 /* Yours faithfully. */).clone(), v_said.clone()], &[])?;
    return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&v_said)?], &[])?);
}
static SIG__formal: rt::Sig = rt::Sig { name: "_formal", params: &["draft"], positional: 1, vararg: false, kwarg: false };

pub fn _casual(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_draft = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(&rt::g(n::G_HELLO), "sub", &[rt::k(K + 31 /* Hi,  */).clone(), rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&v_draft)?], &[])?], &[])?;
    v_said = rt::method(&rt::g(n::G_SIGN_OFF), "sub", &[rt::k(K + 32 /* Cheers. */).clone(), v_said.clone()], &[])?;
    return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&v_said)?], &[])?);
}
static SIG__casual: rt::Sig = rt::Sig { name: "_casual", params: &["draft"], positional: 1, vararg: false, kwarg: false };

/// The draft just given, said again in the tone this line asks for, or None.
pub fn retone(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_draft = V::Undef;
    let mut v_low = V::Undef;
    let mut v_tones = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_seed = V::Undef;
    v_draft = self::_the_draft_near(&[v_memory.clone()])?;
    if !rt::truthy(&v_draft) {
        return Ok(V::None);
    }
    v_low = self::_clean(&[v_line.clone()])?;
    if (!rt::truthy(&v_low) || !rt::truthy(&self::_is_tone_only(&[v_low.clone()])?)) {
        return Ok(V::None);
    }
    v_tones = self::_tones(&[v_low.clone()])?;
    if !rt::truthy(&v_tones) {
        return Ok(V::None);
    }
    if (rt::contains(&v_tones, rt::k(K + 7 /* firm */))? && rt::contains(&v_tones, rt::k(K + 8 /* polite */))?) {
        let p31_0 = rt::g(n::G_BOTH_LINES);
        let p31_1 = self::_polite(&[self::_firm(&[v_draft.clone()])?])?;
        v_pool = p31_0;
        v_draft = p31_1;
    } else {
        if rt::contains(&v_tones, rt::k(K + 7 /* firm */))? {
            let p32_0 = rt::g(n::G_FIRM_LINES);
            let p32_1 = self::_firm(&[v_draft.clone()])?;
            v_pool = p32_0;
            v_draft = p32_1;
        } else {
            if rt::contains(&v_tones, rt::k(K + 9 /* short */))? {
                let p33_0 = rt::g(n::G_SHORT_LINES);
                let p33_1 = self::_short(&[v_draft.clone()])?;
                v_pool = p33_0;
                v_draft = p33_1;
            } else {
                if rt::contains(&v_tones, rt::k(K + 10 /* formal */))? {
                    let p34_0 = rt::g(n::G_FORMAL_LINES);
                    let p34_1 = self::_formal(&[v_draft.clone()])?;
                    v_pool = p34_0;
                    v_draft = p34_1;
                } else {
                    if rt::contains(&v_tones, rt::k(K + 11 /* casual */))? {
                        let p35_0 = rt::g(n::G_CASUAL_LINES);
                        let p35_1 = self::_casual(&[v_draft.clone()])?;
                        v_pool = p35_0;
                        v_draft = p35_1;
                    } else {
                        let p36_0 = rt::g(n::G_POLITE_LINES);
                        let p36_1 = self::_polite(&[v_draft.clone()])?;
                        v_pool = p36_0;
                        v_draft = p36_1;
                    }
                }
            }
        }
    }
    v_draft = rt::strip(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&v_draft)?], &[])?)?;
    if !rt::truthy(&v_draft) {
        return Ok(V::None);
    }
    if rt::eq(&rt::lower(&rt::method(&v_draft, "strip", &[rt::k(K + 15 /*  .;, */).clone()], &[])?)?, &rt::lower(&rt::method(&self::_the_draft_near(&[v_memory.clone()])?, "strip", &[rt::k(K + 15 /*  .;, */).clone()], &[])?)?) {
        return Ok(rt::method(&rt::method(&rt::g(n::G_ALREADY), "get", &[rt::index(&v_tones, &V::Int(0))?, rt::index(&rt::g(n::G_ALREADY), rt::k(K + 8 /* polite */))?], &[])?, "format", &[], &[("draft", v_draft.clone())])?);
    }
    v_turns = { let o37 = rt::get(&v_memory, rt::k(K + 13 /* turns */))?; if rt::truthy(&o37) { o37 } else { V::list(vec![]) } };
    v_seed = rt::add(&rt::mul(&V::int(rt::len(&v_turns)?), &V::Int(7919))?, &rt::b(B::sum, &[rt::generator({ let mut l38: Vec<V> = Vec::new();
    for x39 in rt::iter(&v_low)? {
    let v_c = x39;
    l38.push(rt::b(B::ord, &[v_c.clone()], &[])?);
    }
l38 })], &[])?)?;
    return Ok(rt::method(&rt::method(&rt::b(B::random_Random, &[v_seed.clone()], &[])?, "choice", &[v_pool.clone()], &[])?, "format", &[], &[("draft", v_draft.clone())])?);
}
static SIG_retone: rt::Sig = rt::Sig { name: "retone", params: &["memory", "line"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_FIRM, rt::b(B::frozenset, &[rt::split(rt::k(K + 33))?], &[])?);
    rt::gset(n::G_POLITE, rt::b(B::frozenset, &[rt::split(rt::k(K + 34))?], &[])?);
    rt::gset(n::G_SHORT, rt::b(B::frozenset, &[rt::split(rt::k(K + 35 /* \nshorter short brief briefer concise tighter trim condensed\n */))?], &[])?);
    rt::gset(n::G_FORMAL, rt::b(B::frozenset, &[rt::split(rt::k(K + 36 /* \nformal officially\n */))?], &[])?);
    rt::gset(n::G_CASUAL, rt::b(B::frozenset, &[rt::split(rt::k(K + 37 /* \ncasual chatty relaxed informal\n */))?], &[])?);
    rt::gset(n::G_FRAME, rt::pattern(rt::k(K + 38), &V::Int(0))?);
    rt::gset(n::G_SOFT, rt::k(K + 39).clone());
    rt::gset(n::G_SOFT_WORDS, rt::pattern(&rt::join(rt::k(K + 40 /* | */), { let mut l40: Vec<V> = Vec::new();
    for x41 in rt::iter(&rt::g_checked(n::G_SOFT, "SOFT")?)? {
    let u42 = rt::unpack(&x41, 2)?;
    let v_one = u42[0].clone();
    let v__ = u42[1].clone();
    l40.push(v_one.clone());
    }
l40 })?, &V::Int(0))?);
    rt::gset(n::G_THE_ASK, rt::pattern(rt::k(K + 41), &V::Int(2))?);
    rt::gset(n::G_DATE_ASKED, rt::pattern(rt::k(K + 42), &V::Int(0))?);
    rt::gset(n::G_THANKED, rt::pattern(rt::k(K + 43 /* \\b(?:thank(?:s|\\s+you)|cheers|much\\s+appreciated|grateful)\\b */), &V::Int(0))?);
    rt::gset(n::G_CONTRACTIONS, rt::k(K + 44).clone());
    rt::gset(n::G_HELLO, rt::pattern(rt::k(K + 45 /* ^(?:hi|hey|hello|dear)\\b[ ,]* */), &V::Int(2))?);
    rt::gset(n::G_SIGN_OFF, rt::pattern(rt::k(K + 46), &V::Int(2))?);
    rt::gset(n::G__clean, rt::def(&SIG__clean, vec![], self::_clean));
    rt::gset(n::G_LESS, rt::pattern(rt::k(K + 47 /* \\bless\\s+([a-z']+)\\b */), &V::Int(0))?);
    rt::gset(n::G_TURNED_OVER, rt::k(K + 48).clone());
    rt::gset(n::G_TONE_EXTRA, rt::b(B::frozenset, &[rt::bit_or(&rt::b(B::set, &[rt::g_checked(n::G_TURNED_OVER, "TURNED_OVER")?], &[])?, &rt::b(B::set, &[rt::method(&rt::g_checked(n::G_TURNED_OVER, "TURNED_OVER")?, "values", &[], &[])?], &[])?)?], &[])?);
    rt::gset(n::G__tones, rt::def(&SIG__tones, vec![], self::_tones));
    rt::gset(n::G__is_tone_only, rt::def(&SIG__is_tone_only, vec![], self::_is_tone_only));
    rt::gset(n::G__the_draft, rt::def(&SIG__the_draft, vec![], self::_the_draft));
    rt::gset(n::G__the_draft_near, rt::def(&SIG__the_draft_near, vec![], self::_the_draft_near));
    rt::gset(n::G__firm, rt::def(&SIG__firm, vec![], self::_firm));
    rt::gset(n::G__polite, rt::def(&SIG__polite, vec![], self::_polite));
    rt::gset(n::G__short, rt::def(&SIG__short, vec![], self::_short));
    rt::gset(n::G__formal, rt::def(&SIG__formal, vec![], self::_formal));
    rt::gset(n::G__casual, rt::def(&SIG__casual, vec![], self::_casual));
    rt::gset(n::G_FIRM_LINES, rt::k(K + 49).clone());
    rt::gset(n::G_POLITE_LINES, rt::k(K + 50).clone());
    rt::gset(n::G_SHORT_LINES, rt::k(K + 51).clone());
    rt::gset(n::G_FORMAL_LINES, rt::k(K + 52).clone());
    rt::gset(n::G_CASUAL_LINES, rt::k(K + 53).clone());
    rt::gset(n::G_BOTH_LINES, rt::k(K + 54).clone());
    rt::gset(n::G_ALREADY, rt::k(K + 55).clone());
    rt::gset(n::G_retone, rt::def(&SIG_retone, vec![], self::retone));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
