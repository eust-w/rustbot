//! Generated from `bot/compose/kept_nearby.py` by tools/py2rs.py.
//!
//! The place an answer is kept, read from the line above when the follow-up names no kind of its own.
//!
//! `fallback_data.the_place_the_answer_is_kept` turns a line into the place its answer is kept -
//! their own account, a shop's stock, an official rule, a timetable, an airline's baggage terms -
//! from the words on that line. It is read inside the composer only for a line that is about to get
//! the plain hedge, and it asks the line to name its own kind, because a wrong place is worse than
//! no place.
//!
//! A follow-up does not name its kind. "im on benefits" then "can i save anything", "one bag is 23
//! kilos" then "and the kids, do they get one each", "is a backpack ok as hand luggage" - the noun
//! is one line up, where the person already said it, and the bot had just answered that line. Those
//! turns came out as "I'm not sure about that one, sorry - I'd rather not guess. A quick search
//! online will get you a solid answer": a pointer with nothing in front of it, to a person whose own
//! words name the place.
//!
//! So the kind is read from the conversation as well as from the line: a short follow-up that names
//! no kind of its own takes the kind from the person's own last line, and the reply is that kind's
//! own line - the limit in a few words, then where the answer lives, then what the bot can do with
//! it. Only the person's own lines are read for it: the bot's answer to the turn above names half
//! the kinds in the table on its way past ("a pharmacist will answer that one" is a shop as well as
//! a medicine), and inheriting a warranty from it put "the maker's page has the cover" in front of
//! "will it be alright" about a phone dropped in the sink.
//!
//! This runs at the end of the hedge gate, after every reader that can answer a line of its own, so
//! a line with an answer of its own - a rule, a timetable, a medicine, a person to ring - never
//! reaches it. It returns None when the thread names no kind either, and the composer's own hedge
//! stands.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 46;
const K: u32 = 5115;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 6800;
    pub const G_THE_PLACE_ASK: u32 = 6801;
    pub const G_UNKNOWN: u32 = 6802;
    pub const G_the_place_the_answer_is_kept: u32 = 6803;
    pub const G_PLAIN_HEADS: u32 = 6804;
    pub const G_LEANING: u32 = 6805;
    pub const G_SHORT: u32 = 6806;
    pub const G_ASKING: u32 = 6807;
    pub const G_A_METHOD: u32 = 6808;
    pub const G_BAGGAGE: u32 = 6809;
    pub const G_BAGGAGE_POOL: u32 = 6810;
    pub const G__turns: u32 = 6811;
    pub const G__clean: u32 = 6812;
    pub const G__without_plurals: u32 = 6813;
    pub const G_is_the_plain_hedge: u32 = 6814;
    pub const G__inheritable: u32 = 6815;
    pub const G__the_kind: u32 = 6816;
    pub const G_answer_for: u32 = 6817;
}


pub fn _turns(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    return Ok(V::list({ let mut l1: Vec<V> = Vec::new();
    for x2 in rt::iter(&{ let o3 = rt::get(&{ let o5 = v_memory.clone(); if rt::truthy(&o5) { o5 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 0 /* turns */))?; if rt::truthy(&o3) { o3 } else { V::list(vec![]) } })? {
    let v_t = x2;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l1.push(v_t.clone());
    }
l1 }));
}
static SIG__turns: rt::Sig = rt::Sig { name: "_turns", params: &["memory"], positional: 1, vararg: false, kwarg: false };

pub fn _clean(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o6 = v_text.clone(); if rt::truthy(&o6) { o6 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?);
}
static SIG__clean: rt::Sig = rt::Sig { name: "_clean", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The line with the s taken off every word, so a table written in the singular reads it.
///
/// The table's own words are singular where people are not - `\bbenefit\b` is "on benefit" and
/// the person says "im on benefits", `\border\b` is one order and they say "my orders" - and a
/// kind missed by a letter is a hedge for the whole turn. Whole words only, so "orders" becomes
/// "order" and "passport" stays "passport".
pub fn _without_plurals(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    v_words = V::list(vec![]);
    'l8: for x7 in rt::iter(&rt::split(&v_line)?)? {
        v_word = x7;
        if (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(3))? && rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 3 /* s */).clone()], &[])?) && !rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 4).clone()], &[])?)) {
            let _ = rt::method(&v_words, "append", &[rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?], &[])?;
        } else {
            let _ = rt::method(&v_words, "append", &[v_word.clone()], &[])?;
        }
    }
    return Ok(rt::method(rt::k(K + 1 /*   */), "join", &[v_words.clone()], &[])?);
}
static SIG__without_plurals: rt::Sig = rt::Sig { name: "_without_plurals", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the reply is the plain pointer and not one of the hedges that already say more.
pub fn is_the_plain_hedge(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    return Ok(V::Bool(rt::contains(&rt::g(n::G_PLAIN_HEADS), &rt::slice(&rt::str(&{ let o9 = v_said.clone(); if rt::truthy(&o9) { o9 } else { rt::k(K + 2 /*  */).clone() } }), &V::None, &V::Int(40), &V::None)?)?));
}
static SIG_is_the_plain_hedge: rt::Sig = rt::Sig { name: "is_the_plain_hedge", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// Whether this kind's own line can stand on a kind borrowed from the turn above.
///
/// The officials' pool is written for a council's page ("the council's own page, or the number on
/// the letter"), which is the right place only where the person said council: borrowed for a
/// passport renewal it sent them to the wrong office. The rest name a place that belongs to the
/// kind itself - their own account, the operator's app, a pharmacist, a free advice service - so
/// borrowing them is safe.
pub fn _inheritable(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_pool = a[0].clone();
    return Ok(V::Bool(!{ let mut r10 = false;
    'g10: for x11 in rt::iter(&v_pool)? {
    let v_line = x11;
    if rt::contains(&rt::lower(&v_line)?, rt::k(K + 5 /* council */))? { r10 = true; break 'g10; }
    }
r10 }));
}
static SIG__inheritable: rt::Sig = rt::Sig { name: "_inheritable", params: &["pool"], positional: 1, vararg: false, kwarg: false };

/// The kind a line names itself, as the table or this file knows it.
pub fn _the_kind(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_borrowable = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_pool = V::Undef;
    'l13: for x12 in rt::iter(&V::tuple(vec![v_line.clone(), self::_without_plurals(&[v_line.clone()])?]))? {
        v_said = x12;
        v_pool = crate::compose::fallback_data::the_place_the_answer_is_kept(&[v_said.clone()])?;
        if rt::truthy(&v_pool) {
            if (rt::truthy(&v_borrowable) && !rt::truthy(&self::_inheritable(&[v_pool.clone()])?)) {
                continue 'l13;
            }
            return Ok(v_pool.clone());
        }
        if rt::truthy(&rt::method(&rt::g(n::G_BAGGAGE), "search", &[v_said.clone()], &[])?) {
            return Ok(rt::g(n::G_BAGGAGE_POOL));
        }
    }
    return Ok(V::None);
}
static SIG__the_kind: rt::Sig = rt::Sig { name: "_the_kind", params: &["line", "borrowable"], positional: 2, vararg: false, kwarg: false };

/// The place this follow-up's answer is kept, or None when the thread names no kind.
pub fn answer_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_said = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_near = V::Undef;
    let mut v_pool = V::Undef;
    v_line = self::_clean(&[v_text.clone()])?;
    if !rt::truthy(&v_line) {
        return Ok(V::None);
    }
    if rt::truthy(&crate::compose::fallback_data::the_place_the_answer_is_kept(&[v_line.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_BAGGAGE), "search", &[v_line.clone()], &[])?) {
        return Ok(rt::g(n::G_BAGGAGE_POOL));
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_LEANING), "search", &[v_line.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_METHOD), "search", &[v_line.clone()], &[])?) {
        return Ok(V::None);
    }
    v_said = V::list({ let mut l14: Vec<V> = Vec::new();
    for x15 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 6 /* [^a-z']+ */).clone(), v_line.clone()], &[])?)? {
    let v_w = x15;
    if !rt::truthy(&v_w) { continue; }
    l14.push(v_w.clone());
    }
l14 });
    if rt::gt(&V::int(rt::len(&v_said)?), &rt::g(n::G_SHORT))? {
        return Ok(V::None);
    }
    if { let mut r16 = false;
    'g16: for x17 in rt::iter(&v_said)? {
    let v_word = x17;
    if !rt::contains(&rt::g(n::G_ASKING), &v_word)? { r16 = true; break 'g16; }
    }
r16 } {
        return Ok(V::None);
    }
    v_turns = self::_turns(&[v_memory.clone()])?;
    if !rt::truthy(&v_turns) {
        return Ok(V::None);
    }
    v_near = V::list(vec![rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 7 /* user */))?]);
    if (rt::gt(&V::int(rt::len(&v_turns)?), &V::Int(1))? && rt::truthy(&rt::method(&rt::g(n::G_LEANING), "search", &[self::_clean(&[rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 7 /* user */))?])?], &[])?)) {
        let _ = rt::method(&v_near, "append", &[rt::get(&rt::index(&v_turns, &V::Int(-2))?, rt::k(K + 7 /* user */))?], &[])?;
    }
    'l19: for x18 in rt::iter(&v_near)? {
        v_said = x18;
        v_said = self::_clean(&[v_said.clone()])?;
        if (!rt::truthy(&v_said) || rt::eq(&v_said, &v_line)) {
            continue 'l19;
        }
        v_pool = self::_the_kind(&[v_said.clone(), V::Bool(true)])?;
        if rt::truthy(&v_pool) {
            return Ok(v_pool.clone());
        }
    }
    return Ok(V::None);
}
static SIG_answer_for: rt::Sig = rt::Sig { name: "answer_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_THE_PLACE_ASK, rt::import_from(crate::compose::fallback_data::ID, "THE_PLACE_ASK")?);
    rt::gset(n::G_UNKNOWN, rt::import_from(crate::compose::fallback_data::ID, "UNKNOWN")?);
    rt::gset(n::G_the_place_the_answer_is_kept, rt::import_from(crate::compose::fallback_data::ID, "the_place_the_answer_is_kept")?);
    rt::gset(n::G_PLAIN_HEADS, V::tuple({ let mut l20: Vec<V> = Vec::new();
    for x21 in rt::iter(&rt::g_checked(n::G_UNKNOWN, "UNKNOWN")?)? {
    let v_line = x21;
    l20.push(rt::slice(&v_line, &V::None, &V::Int(40), &V::None)?);
    }
l20 }));
    rt::gset(n::G_LEANING, rt::pattern(rt::k(K + 8), &V::Int(2))?);
    rt::gset(n::G_SHORT, V::Int(11));
    rt::gset(n::G_ASKING, rt::b(B::frozenset, &[rt::split(rt::k(K + 9))?], &[])?);
    rt::gset(n::G_A_METHOD, rt::pattern(rt::k(K + 10), &V::Int(2))?);
    rt::gset(n::G_BAGGAGE, rt::pattern(rt::k(K + 11), &V::Int(2))?);
    rt::gset(n::G_BAGGAGE_POOL, rt::k(K + 12).clone());
    rt::gset(n::G__turns, rt::def(&SIG__turns, vec![], self::_turns));
    rt::gset(n::G__clean, rt::def(&SIG__clean, vec![], self::_clean));
    rt::gset(n::G__without_plurals, rt::def(&SIG__without_plurals, vec![], self::_without_plurals));
    rt::gset(n::G_is_the_plain_hedge, rt::def(&SIG_is_the_plain_hedge, vec![], self::is_the_plain_hedge));
    rt::gset(n::G__inheritable, rt::def(&SIG__inheritable, vec![], self::_inheritable));
    rt::gset(n::G__the_kind, rt::def(&SIG__the_kind, vec![V::Undef, V::Bool(false)], self::_the_kind));
    rt::gset(n::G_answer_for, rt::def(&SIG_answer_for, vec![V::Undef, V::None], self::answer_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
