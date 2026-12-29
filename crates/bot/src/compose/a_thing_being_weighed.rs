//! Generated from `bot/compose/a_thing_being_weighed.py` by tools/py2rs.py.
//!
//! A statement that names something the person is weighing deserves more than a receipt.
//!
//! People do not always arrive with a question. Half of the turns that reach the bot are somebody
//! thinking out loud about a thing they are about to decide:
//!
//!     im looking at an electric blanket for the winter
//!     we are looking at a venue for the wedding
//!     im going for an interview at a bank
//!     its for a warehouse supervisor role
//!
//! Every one of those named a real thing, and the bot answered with the same three words each time:
//!
//!     Got it. Is there anything you'd like a hand with?
//!     Thanks for telling me - I'm here if you want to dig into any of that.
//!     I'm listening - say more if it helps.
//!
//! The three receipts in `fallback_data.NEUTRAL` are the right answer to "the dog did a funny thing
//! today". They are the wrong answer to somebody standing in front of a decision, because the person
//! has said which decision and the bot has said nothing about it. STYLE.md's "Not knowing, honestly"
//! gives the shape that works: the part the bot does know, said plainly, then one question.
//!
//! The part it knows here is not a fact about the thing - it has never seen the blanket, the venue or
//! the job - it is what that *kind* of decision turns on, which is true of every one of them: what
//! happens after you pay, which round of interviews, how many people are coming. So this file reads
//! the kind off the words the person used, names their thing back to them, gives the two or three
//! things that settle that kind of decision, and asks the one question a friend would ask next. It
//! names no price, no model and no date, because those are the facts it does not have.
//!
//! Two rules kept it honest while it was written. Nothing is answered unless the line names a thing:
//! "its a diesel" and "its a supermarket" are left alone, because the kind cannot be read off them and
//! a frame for the wrong kind is worse than the receipt. And the kind has to be one of the three the
//! file knows (`bought`, `job`, `event`); anything else - a symptom, a move, a person - belongs to a
//! module that reads it properly, so the receipt stands rather than a guess.
//!
//! It is a last resort: `bot/modules/greeting.py` calls it only where the reply it already has is one
//! of the three receipts, so any card, any entry and any real answer all keep the turn.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 8;
const K: u32 = 277;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 223;
    pub const G_pick: u32 = 224;
    pub const G_RECEIPTS: u32 = 225;
    pub const G__WEIGHING: u32 = 226;
    pub const G__WEIGH: u32 = 227;
    pub const G__DECIDING: u32 = 228;
    pub const G__LOOKING_FOR: u32 = 229;
    pub const G__ITS_FOR: u32 = 230;
    pub const G_KINDS: u32 = 231;
    pub const G__KIND_OF: u32 = 232;
    pub const G__kind: u32 = 233;
    pub const G__words: u32 = 234;
    pub const G__word: u32 = 235;
    pub const G_NOT_A_DECISION: u32 = 236;
    pub const G_ASKS: u32 = 237;
    pub const G__OPENERS: u32 = 238;
    pub const G__VOWELS: u32 = 239;
    pub const G__plain: u32 = 240;
    pub const G__bare: u32 = 241;
    pub const G__A_NOT_AN: u32 = 242;
    pub const G__as_said: u32 = 243;
    pub const G__with_article: u32 = 244;
    pub const G__CUTS_HEAD: u32 = 245;
    pub const G__CUTS_NAME: u32 = 246;
    pub const G__ALREADY_HAVE: u32 = 247;
    pub const G__POSSESSIVE: u32 = 248;
    pub const G__ARTICLES: u32 = 249;
    pub const G__is_plural: u32 = 250;
    pub const G__cut_at: u32 = 251;
    pub const G__head_and_name: u32 = 252;
    pub const G__read: u32 = 253;
    pub const G__BOUGHT: u32 = 254;
    pub const G__JOB: u32 = 255;
    pub const G__EVENT: u32 = 256;
    pub const G__POOLS: u32 = 257;
    pub const G_pool: u32 = 258;
    pub const G_reads_as_a_receipt: u32 = 259;
    pub const G_answer_for: u32 = 260;
}


pub fn _plain(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::strip(&rt::b(B::re_sub, &[rt::k(K + 0 /* \\s+ */).clone(), rt::k(K + 1 /*   */).clone(), rt::method(&rt::lower(&rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 2 /*  */).clone() } }))?, "replace", &[rt::k(K + 3 /* ’ */).clone(), rt::k(K + 4 /* ' */).clone()], &[])?], &[])?)?);
}
static SIG__plain: rt::Sig = rt::Sig { name: "_plain", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn _bare(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_opener = V::Undef;
    v_said = rt::method(&self::_plain(&[v_phrase.clone()])?, "strip", &[rt::k(K + 5 /*  .,!?- */).clone()], &[])?;
    'l3: for x2 in rt::iter(&rt::b(B::sorted, &[rt::g(n::G__OPENERS)], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
        v_opener = x2;
        if rt::truthy(&rt::method(&v_said, "startswith", &[rt::add(&v_opener, rt::k(K + 1 /*   */))?], &[])?) {
            v_said = rt::slice(&v_said, &rt::add(&V::int(rt::len(&v_opener)?), &V::Int(1))?, &V::None, &V::None)?;
            break 'l3;
        }
    }
    return Ok(rt::method(&v_said, "strip", &[rt::k(K + 6 /*  .,!- */).clone()], &[])?);
}
static SIG__bare: rt::Sig = rt::Sig { name: "_bare", params: &["phrase"], positional: 1, vararg: false, kwarg: false };

/// The thing in the person's own words, with an article only if they gave none.
pub fn _as_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_name = a[0].clone();
    let mut v_head = a[1].clone();
    let mut v_first = V::Undef;
    v_first = if rt::truthy(&rt::split(&v_name)?) { rt::index(&rt::split(&v_name)?, &V::Int(0))? } else { rt::k(K + 2 /*  */).clone() };
    if (rt::contains(rt::k(K + 7), &v_first)? || rt::truthy(&rt::method(&v_first, "isdigit", &[], &[])?) || rt::contains(&rt::g(n::G__POSSESSIVE), &v_first)?) {
        return Ok(v_name.clone());
    }
    if rt::contains(rt::k(K + 8), &v_first)? {
        v_name = rt::method(rt::k(K + 1 /*   */), "join", &[rt::slice(&rt::split(&v_name)?, &V::Int(1), &V::None, &V::None)?], &[])?;
        v_first = if rt::truthy(&rt::split(&v_name)?) { rt::index(&rt::split(&v_name)?, &V::Int(0))? } else { rt::k(K + 2 /*  */).clone() };
        if !rt::truthy(&v_name) {
            return Ok(rt::k(K + 2 /*  */).clone());
        }
    }
    if (rt::truthy(&rt::method(&v_first, "isdigit", &[], &[])?) || rt::contains(&rt::g(n::G__POSSESSIVE), &v_first)? || rt::truthy(&self::_is_plural(&[v_head.clone()])?)) {
        return Ok(v_name.clone());
    }
    return Ok(self::_with_article(&[v_name.clone()])?);
}
static SIG__as_said: rt::Sig = rt::Sig { name: "_as_said", params: &["name", "head"], positional: 2, vararg: false, kwarg: false };

/// "electric blanket" -> "an electric blanket"; "two laptops" stays as it is.
///
/// Every template puts the phrase after a word rather than in the subject of a verb, so a plural
/// only has to keep its own shape instead of agreeing with anything.
pub fn _with_article(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    let mut v_said = V::Undef;
    v_said = self::_bare(&[v_phrase.clone()])?;
    if (!rt::truthy(&v_said) || rt::truthy(&rt::method(&rt::index(&v_said, &V::Int(0))?, "isdigit", &[], &[])?) || rt::truthy(&self::_is_plural(&[rt::index(&rt::split(&v_said)?, &V::Int(-1))?])?)) {
        return Ok(v_said.clone());
    }
    if rt::contains(&rt::g(n::G__A_NOT_AN), &rt::index(&rt::split(&v_said)?, &V::Int(0))?)? {
        return Ok(rt::add(rt::k(K + 9 /* a  */), &v_said)?);
    }
    if (rt::truthy(&self::_is_plural(&[rt::index(&rt::split(&v_said)?, &V::Int(0))?])?) && rt::eq(&V::int(rt::len(&rt::split(&v_said)?)?), &V::Int(1))) {
        return Ok(v_said.clone());
    }
    return Ok(rt::add(&if rt::contains(&rt::g(n::G__VOWELS), &rt::index(&v_said, &V::Int(0))?)? { rt::k(K + 10 /* an  */).clone() } else { rt::k(K + 9 /* a  */).clone() }, &v_said)?);
}
static SIG__with_article: rt::Sig = rt::Sig { name: "_with_article", params: &["phrase"], positional: 1, vararg: false, kwarg: false };

pub fn _is_plural(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    return Ok({ let o4 = rt::method(&v_word, "endswith", &[rt::k(K + 12 /* s */).clone()], &[])?; if !rt::truthy(&o4) { o4 } else { V::Bool(!rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 11 /* ss */).clone()], &[])?)) } });
}
static SIG__is_plural: rt::Sig = rt::Sig { name: "_is_plural", params: &["word"], positional: 1, vararg: false, kwarg: false };

pub fn _cut_at(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_cuts = a[1].clone();
    let mut v_low = V::Undef;
    let mut v_at = V::Undef;
    let mut v_word = V::Undef;
    let mut v_found = V::Undef;
    v_low = rt::add(&rt::add(rt::k(K + 1 /*   */), &v_said)?, rt::k(K + 1 /*   */))?;
    v_at = V::int(rt::len(&v_said)?);
    'l6: for x5 in rt::iter(&v_cuts)? {
        v_word = x5;
        v_found = rt::method(&v_low, "find", &[rt::add(&rt::add(rt::k(K + 1 /*   */), &v_word)?, rt::k(K + 1 /*   */))?], &[])?;
        if { let c7_0 = V::Int(-1); let c7_1 = v_found.clone(); rt::lt(&c7_0, &c7_1)? && { let c7_2 = v_at.clone(); rt::lt(&c7_1, &c7_2)? } } {
            v_at = v_found.clone();
        }
    }
    return Ok(if rt::ge(&v_at, &V::int(rt::len(&v_said)?))? { v_said.clone() } else { rt::strip(&rt::slice(&v_said, &V::None, &v_at, &V::None)?)? });
}
static SIG__cut_at: rt::Sig = rt::Sig { name: "_cut_at", params: &["said", "cuts"], positional: 2, vararg: false, kwarg: false };

/// "a second hand bike for commuting" -> ("bike", "a second hand bike").
pub fn _head_and_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_raw = V::Undef;
    let mut v_said = V::Undef;
    let mut v_head_part = V::Undef;
    let mut v_head = V::Undef;
    v_raw = rt::method(&self::_plain(&[v_thing.clone()])?, "strip", &[rt::k(K + 5 /*  .,!?- */).clone()], &[])?;
    v_said = self::_bare(&[v_raw.clone()])?;
    if !rt::truthy(&v_said) {
        return Ok(rt::k(K + 13).clone());
    }
    v_head_part = self::_cut_at(&[v_said.clone(), rt::g(n::G__CUTS_HEAD)])?;
    v_head = if rt::truthy(&rt::split(&v_head_part)?) { rt::lower(&rt::method(&rt::index(&rt::split(&v_head_part)?, &V::Int(-1))?, "strip", &[rt::k(K + 14 /* .,!?- */).clone()], &[])?)? } else { rt::k(K + 2 /*  */).clone() };
    return Ok(V::tuple(vec![v_head.clone(), self::_cut_at(&[v_raw.clone(), rt::g(n::G__CUTS_NAME)])?, v_head_part.clone()]));
}
static SIG__head_and_name: rt::Sig = rt::Sig { name: "_head_and_name", params: &["thing"], positional: 1, vararg: false, kwarg: false };

/// (kind, the thing as the person said it) or (None, None).
pub fn _read(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_thing = V::Undef;
    let mut v_match = V::Undef;
    let mut v_head = V::Undef;
    let mut v_name = V::Undef;
    let mut v_head_part = V::Undef;
    let mut v_kind = V::Undef;
    if (!rt::truthy(&v_said) || rt::truthy(&rt::method(&rt::g(n::G_ASKS), "match", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NOT_A_DECISION), "search", &[v_said.clone()], &[])?)) {
        return Ok(rt::k(K + 15).clone());
    }
    v_thing = V::None;
    v_match = { let o8 = rt::method(&rt::g(n::G__WEIGH), "search", &[v_said.clone()], &[])?; if rt::truthy(&o8) { o8 } else { rt::method(&rt::g(n::G__DECIDING), "search", &[v_said.clone()], &[])? } };
    if rt::truthy(&v_match) {
        v_thing = rt::method(&v_match, "group", &[rt::k(K + 16 /* thing */).clone()], &[])?;
    } else {
        v_match = rt::method(&rt::g(n::G__LOOKING_FOR), "search", &[v_said.clone()], &[])?;
        if rt::truthy(&v_match) {
            v_thing = rt::method(&v_match, "group", &[rt::k(K + 16 /* thing */).clone()], &[])?;
        } else {
            v_match = rt::method(&rt::g(n::G__ITS_FOR), "search", &[v_said.clone()], &[])?;
            if rt::truthy(&v_match) {
                v_thing = { let o9 = rt::method(&v_match, "group", &[rt::k(K + 16 /* thing */).clone()], &[])?; if rt::truthy(&o9) { o9 } else { rt::method(&v_match, "group", &[rt::k(K + 17 /* bare */).clone()], &[])? } };
            }
        }
    }
    if !rt::truthy(&v_thing) {
        return Ok(rt::k(K + 15).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 18 /* \\bthan\\b */).clone(), self::_plain(&[v_thing.clone()])?], &[])?) {
        return Ok(rt::k(K + 15).clone());
    }
    let w10 = self::_head_and_name(&[v_thing.clone()])?;
    let u10 = rt::unpack(&w10, 3)?;
    v_head = u10[0].clone();
    v_name = u10[1].clone();
    v_head_part = u10[2].clone();
    if (!rt::truthy(&v_head) || !rt::truthy(&v_name) || rt::gt(&V::int(rt::len(&rt::split(&v_name)?)?), &V::Int(6))?) {
        return Ok(rt::k(K + 15).clone());
    }
    if (rt::truthy(&rt::method(&rt::index(&rt::split(&v_head)?, &V::Int(-1))?, "endswith", &[rt::k(K + 19 /* ing */).clone()], &[])?) || rt::truthy(&rt::method(&rt::index(&rt::split(&v_name)?, &V::Int(0))?, "endswith", &[rt::k(K + 19 /* ing */).clone()], &[])?)) {
        return Ok(rt::k(K + 15).clone());
    }
    v_kind = rt::get(&rt::g(n::G__KIND_OF), &v_head)?;
    if (rt::contains(rt::k(K + 20), &v_kind)? && rt::truthy(&rt::method(&rt::g(n::G__ALREADY_HAVE), "search", &[v_head_part.clone()], &[])?)) {
        return Ok(rt::k(K + 15).clone());
    }
    if !rt::truthy(&v_kind) {
        return Ok(rt::k(K + 15).clone());
    }
    return Ok(V::tuple(vec![v_kind.clone(), v_name.clone()]));
}
static SIG__read: rt::Sig = rt::Sig { name: "_read", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// Every phrasing for the kind of decision the line names, or None.
pub fn pool(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_kind = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_head = V::Undef;
    let mut v_name = V::Undef;
    let mut v__ = V::Undef;
    let mut v_said = V::Undef;
    let w11 = self::_read(&[self::_plain(&[v_line.clone()])?])?;
    let u11 = rt::unpack(&w11, 2)?;
    v_kind = u11[0].clone();
    v_thing = u11[1].clone();
    if !rt::truthy(&v_kind) {
        return Ok(V::None);
    }
    let w12 = self::_head_and_name(&[v_thing.clone()])?;
    let u12 = rt::unpack(&w12, 3)?;
    v_head = u12[0].clone();
    v_name = u12[1].clone();
    v__ = u12[2].clone();
    v_said = self::_as_said(&[v_name.clone(), v_head.clone()])?;
    return Ok(V::tuple({ let mut l13: Vec<V> = Vec::new();
    for x14 in rt::iter(&rt::index(&rt::g(n::G__POOLS), &v_kind)?)? {
    let v_template = x14;
    l13.push(rt::method(&v_template, "format", &[], &[("thing", v_said.clone()), ("it", if rt::truthy(&self::_is_plural(&[v_head.clone()])?) { rt::k(K + 21 /* them */).clone() } else { rt::k(K + 22 /* it */).clone() })])?);
    }
l13 }));
}
static SIG_pool: rt::Sig = rt::Sig { name: "pool", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the reply is one of the three receipts, with or without a question after it.
pub fn reads_as_a_receipt(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_said = V::Undef;
    v_said = self::_plain(&[v_reply.clone()])?;
    return Ok(V::Bool((rt::truthy(&v_said) && { let mut r17 = false;
    'g17: for x18 in rt::iter(&rt::g(n::G_RECEIPTS))? {
    let v_receipt = x18;
    if rt::truthy(&rt::method(&v_said, "startswith", &[v_receipt.clone()], &[])?) { r17 = true; break 'g17; }
    }
r17 })));
}
static SIG_reads_as_a_receipt: rt::Sig = rt::Sig { name: "reads_as_a_receipt", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// A decision the person has just named, helped with, or None.
///
/// `reply` is what the bot was going to say. Only a receipt is replaced, so a card, an entry, a
/// module's own answer and the composer's own line all keep the turn.
pub fn answer_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_reply = a[2].clone();
    let mut v_options = V::Undef;
    if !rt::truthy(&self::reads_as_a_receipt(&[v_reply.clone()])?) {
        return Ok(V::None);
    }
    v_options = self::pool(&[v_text.clone()])?;
    if !rt::truthy(&v_options) {
        return Ok(V::None);
    }
    return Ok(crate::compose::pick(&[v_options.clone(), if rt::isa(&v_memory, &[B::dict]) { v_memory.clone() } else { V::dict(rt::Dict::default()) }, v_text.clone()])?);
}
static SIG_answer_for: rt::Sig = rt::Sig { name: "answer_for", params: &["text", "memory", "reply"], positional: 3, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_RECEIPTS, rt::k(K + 23).clone());
    rt::gset(n::G__WEIGHING, rt::k(K + 24).clone());
    rt::gset(n::G__WEIGH, rt::pattern(&rt::add(&rt::add(rt::k(K + 25), &rt::g_checked(n::G__WEIGHING, "_WEIGHING")?)?, rt::k(K + 26 /* \\s+(?P<thing>[a-z0-9' -]{3,45}?)\\s*$ */))?, &V::Int(0))?);
    rt::gset(n::G__DECIDING, rt::pattern(rt::k(K + 27), &V::Int(0))?);
    rt::gset(n::G__LOOKING_FOR, rt::pattern(rt::k(K + 28), &V::Int(0))?);
    rt::gset(n::G__ITS_FOR, rt::pattern(rt::k(K + 29), &V::Int(0))?);
    rt::gset(n::G_KINDS, rt::k(K + 30).clone());
    rt::gset(n::G__KIND_OF, V::dict(rt::Dict::default()));
    'l22: for x21 in rt::iter(&rt::method(&rt::g_checked(n::G_KINDS, "KINDS")?, "items", &[], &[])?)? {
        let w23 = x21;
        let u23 = rt::unpack(&w23, 2)?;
        rt::gset(n::G__kind, u23[0].clone());
        rt::gset(n::G__words, u23[1].clone());
        'l25: for x24 in rt::iter(&rt::g_checked(n::G__words, "_words")?)? {
            rt::gset(n::G__word, x24);
            let w26 = rt::g_checked(n::G__kind, "_kind")?;
            rt::set_index(&rt::g_checked(n::G__KIND_OF, "_KIND_OF")?, &rt::g_checked(n::G__word, "_word")?, w26)?;
            let w27 = rt::g_checked(n::G__kind, "_kind")?;
            rt::set_index(&rt::g_checked(n::G__KIND_OF, "_KIND_OF")?, &rt::add(&rt::g_checked(n::G__word, "_word")?, rt::k(K + 12 /* s */))?, w27)?;
        }
    }
    rt::gset(n::G_NOT_A_DECISION, rt::pattern(rt::k(K + 31), &V::Int(0))?);
    rt::gset(n::G_ASKS, rt::pattern(rt::k(K + 32), &V::Int(0))?);
    rt::gset(n::G__OPENERS, rt::k(K + 33).clone());
    rt::gset(n::G__VOWELS, rt::b(B::frozenset, &[rt::k(K + 34 /* aeiou */).clone()], &[])?);
    rt::gset(n::G__plain, rt::def(&SIG__plain, vec![], self::_plain));
    rt::gset(n::G__bare, rt::def(&SIG__bare, vec![], self::_bare));
    rt::gset(n::G__A_NOT_AN, rt::k(K + 35).clone());
    rt::gset(n::G__as_said, rt::def(&SIG__as_said, vec![], self::_as_said));
    rt::gset(n::G__with_article, rt::def(&SIG__with_article, vec![], self::_with_article));
    rt::gset(n::G__CUTS_HEAD, rt::k(K + 36).clone());
    rt::gset(n::G__CUTS_NAME, rt::k(K + 37).clone());
    rt::gset(n::G__ALREADY_HAVE, rt::pattern(rt::k(K + 38 /* \\b(?:my|our|mine|your|their)\\b */), &V::Int(0))?);
    rt::gset(n::G__POSSESSIVE, rt::k(K + 39).clone());
    rt::gset(n::G__ARTICLES, rt::k(K + 40).clone());
    rt::gset(n::G__is_plural, rt::def(&SIG__is_plural, vec![], self::_is_plural));
    rt::gset(n::G__cut_at, rt::def(&SIG__cut_at, vec![], self::_cut_at));
    rt::gset(n::G__head_and_name, rt::def(&SIG__head_and_name, vec![], self::_head_and_name));
    rt::gset(n::G__read, rt::def(&SIG__read, vec![], self::_read));
    rt::gset(n::G__BOUGHT, rt::k(K + 41).clone());
    rt::gset(n::G__JOB, rt::k(K + 42).clone());
    rt::gset(n::G__EVENT, rt::k(K + 43).clone());
    rt::gset(n::G__POOLS, { let mut d28 = rt::Dict::default();
rt::dict_put(&mut d28, rt::k(K + 44 /* bought */).clone(), rt::g_checked(n::G__BOUGHT, "_BOUGHT")?)?;
rt::dict_put(&mut d28, rt::k(K + 45 /* job */).clone(), rt::g_checked(n::G__JOB, "_JOB")?)?;
rt::dict_put(&mut d28, rt::k(K + 46 /* event */).clone(), rt::g_checked(n::G__EVENT, "_EVENT")?)?;
V::dict(d28) });
    rt::gset(n::G_pool, rt::def(&SIG_pool, vec![], self::pool));
    rt::gset(n::G_reads_as_a_receipt, rt::def(&SIG_reads_as_a_receipt, vec![], self::reads_as_a_receipt));
    rt::gset(n::G_answer_for, rt::def(&SIG_answer_for, vec![V::Undef, V::None, rt::k(K + 2 /*  */).clone()], self::answer_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
