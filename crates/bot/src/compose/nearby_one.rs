//! Generated from `bot/compose/nearby_one.py` by tools/py2rs.py.
//!
//! A near-me ask with the thing left out: "is there one close by".
//!
//! The named form of this question - "is there a launderette near me" - has a pool of its own, and it
//! answers well: it says there is no local list here, that a map app shows what is close, and that a
//! phone call settles the rest. The same question asked with the thing left out was not read at all:
//!
//!     im looking for a launderette
//!     is there one close by
//!     -> "I'm not sure about that one, sorry - I'd rather not guess. A quick search online will get
//!         you a solid answer, and I can help you make sense of what you find."
//!
//! The person has just said what they are looking for. "One" is that thing. So the second line is the
//! named ask, and the answer is the named answer with the words put back in: "a map app search for
//! launderette near you". Nothing here is invented - the thing named is the person's own word from
//! their own line, and the advice is the advice the named ask already gets.
//!
//! Two things are read and one is refused:
//!
//! - the shape: "is there one near me / near here / nearby / close by / round here / in my area",
//!   "is there any near me", "where is the nearest one", "where can i find one", "can you find one".
//! - the thing: the last thing the person said they were looking for, with the frame dropped
//!   ("im looking for a launderette" -> "launderette", "i need a cash machine for the car park" ->
//!   "cash machine").
//! - a state is not a thing to find. "im exhausted" then "is there one near me" is not a search for
//!   an exhausted, and the module stands down.
//! - a pronoun ask whose thread this cannot read. Main has pools for the near-me ask as well, and a
//!   question back ("which thing is it?") is not an improvement on them: with no thing found, the
//!   line is left exactly as it was.
//!
//! Everything else returns None, and the fallback keeps the line it has.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 56;
const K: u32 = 5781;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 7527;
    pub const G_THE_PRONOUN_ASK: u32 = 7528;
    pub const G_THE_FRAME: u32 = 7529;
    pub const G_THE_END: u32 = 7530;
    pub const G_THE_ARTICLE: u32 = 7531;
    pub const G_THE_ADJECTIVE: u32 = 7532;
    pub const G_A_VERB: u32 = 7533;
    pub const G_NOT_A_THING: u32 = 7534;
    pub const G_NEARBY_ONE_POOL: u32 = 7535;
    pub const G_NOT_A_PLACE: u32 = 7536;
    pub const G_PLACE_HEADS: u32 = 7537;
    pub const G_A_CHORE: u32 = 7538;
    pub const G_A_TRADE: u32 = 7539;
    pub const G_PLACE_TAILS: u32 = 7540;
    pub const G_PLACE_STEMS: u32 = 7541;
    pub const G_CASH_POINT: u32 = 7542;
    pub const G_NEAR_ME_PAIR: u32 = 7543;
    pub const G__the_thing: u32 = 7544;
    pub const G__a_place: u32 = 7545;
    pub const G__the_thread_thing: u32 = 7546;
    pub const G__pick: u32 = 7547;
    pub const G_reply_for: u32 = 7548;
}


/// The thing the person said they were looking for, in their own words, or "".
pub fn _the_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_words = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_word = V::Undef;
    let mut v_bare = V::Undef;
    v_found = rt::method(&rt::g(n::G_THE_FRAME), "search", &[v_line.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_words = rt::split(&rt::slice(&v_line, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?)?;
    if (rt::truthy(&v_words) && rt::eq_str(&rt::lower(&rt::method(&rt::index(&v_words, &V::Int(0))?, "strip", &[rt::k(K + 2 /* .,!?;:'\"() */).clone()], &[])?)?, "to")) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_kept = V::list(vec![]);
    'l2: for x1 in rt::iter(&v_words)? {
        v_word = x1;
        v_bare = rt::lower(&rt::method(&v_word, "strip", &[rt::k(K + 2 /* .,!?;:'\"() */).clone()], &[])?)?;
        if !rt::truthy(&v_bare) {
            continue 'l2;
        }
        if (rt::contains(&rt::g(n::G_THE_END), &v_bare)? || rt::contains(&rt::g(n::G_THE_ARTICLE), &v_bare)?) {
            if rt::truthy(&v_kept) {
                break 'l2;
            }
            continue 'l2;
        }
        if (rt::contains(&rt::g(n::G_THE_ADJECTIVE), &v_bare)? && !rt::truthy(&v_kept)) {
            continue 'l2;
        }
        if !rt::truthy(&rt::b(B::re_match, &[rt::k(K + 3 /* ^[a-z][a-z'&-]*$ */).clone(), v_bare.clone()], &[])?) {
            break 'l2;
        }
        let _ = rt::method(&v_kept, "append", &[v_bare.clone()], &[])?;
        if rt::eq(&V::int(rt::len(&v_kept)?), &V::Int(3)) {
            break 'l2;
        }
    }
    if !rt::truthy(&v_kept) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if (rt::contains(&rt::g(n::G_NOT_A_THING), &rt::index(&v_kept, &V::Int(0))?)? || rt::contains(&rt::g(n::G_NOT_A_THING), &rt::method(rt::k(K + 4 /*   */), "join", &[v_kept.clone()], &[])?)?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::contains(&rt::g(n::G_A_VERB), &rt::index(&v_kept, &V::Int(0))?)? {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if (rt::contains(&rt::g(n::G_CASH_POINT), &rt::method(rt::k(K + 4 /*   */), "join", &[v_kept.clone()], &[])?)? || rt::contains(&rt::g(n::G_NEAR_ME_PAIR), &rt::method(rt::k(K + 4 /*   */), "join", &[v_kept.clone()], &[])?)?) {
        return Ok(rt::method(rt::k(K + 4 /*   */), "join", &[v_kept.clone()], &[])?);
    }
    if rt::meets(&rt::b(B::set, &[v_kept.clone()], &[])?, &rt::g(n::G_NOT_A_PLACE))? {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::meets(&rt::b(B::set, &[v_kept.clone()], &[])?, &rt::g(n::G_NOT_A_THING))? {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if !rt::truthy(&self::_a_place(&[v_kept.clone()])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(rt::method(rt::k(K + 4 /*   */), "join", &[v_kept.clone()], &[])?);
}
static SIG__the_thing: rt::Sig = rt::Sig { name: "_the_thing", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the thing the person named is somewhere a map app could show them.
pub fn _a_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_kept = a[0].clone();
    let mut v_last = V::Undef;
    v_last = rt::index(&v_kept, &V::Int(-1))?;
    if (rt::eq(&V::int(rt::len(&v_kept)?), &V::Int(1)) && rt::contains(&rt::g(n::G_A_CHORE), &v_last)?) {
        return Ok(V::Bool(false));
    }
    if (rt::contains(&rt::g(n::G_PLACE_HEADS), &v_last)? || rt::contains(&rt::g(n::G_A_TRADE), &v_last)?) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&v_last, "endswith", &[rt::g(n::G_PLACE_STEMS)], &[])?) || rt::truthy(&rt::method(&v_last, "endswith", &[rt::g(n::G_PLACE_TAILS)], &[])?)) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG__a_place: rt::Sig = rt::Sig { name: "_a_place", params: &["kept"], positional: 1, vararg: false, kwarg: false };

/// The thing the person said they were looking for, newest first, or "" if that was not a place.
///
/// The last thing they asked for decides, because that is what "one" and "the nearest one" mean:
/// four turns back is a different part of the conversation. A turn that asks for no thing at all
/// ("its for a broken key") is a detail and does not decide anything, so the scan keeps going.
pub fn _the_thread_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_cleaned = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_seen = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    v_turns = { let o3 = rt::get(&{ let o5 = v_memory.clone(); if rt::truthy(&o5) { o5 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* turns */))?; if rt::truthy(&o3) { o3 } else { V::list(vec![]) } };
    v_seen = V::Int(0);
    'l7: for x6 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_turn = x6;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l7;
        }
        v_said = rt::lower(&rt::strip(&{ let o8 = rt::get(&v_turn, rt::k(K + 6 /* user */))?; if rt::truthy(&o8) { o8 } else { rt::k(K + 0 /*  */).clone() } })?)?;
        if (!rt::truthy(&v_said) || rt::eq(&v_said, &v_cleaned) || rt::truthy(&rt::method(&rt::g(n::G_THE_PRONOUN_ASK), "search", &[v_said.clone()], &[])?)) {
            continue 'l7;
        }
        let z9 = V::Int(1);
        rt::iadd(&mut v_seen, &z9)?;
        if rt::gt(&v_seen, &V::Int(4))? {
            break 'l7;
        }
        if !rt::truthy(&rt::method(&rt::g(n::G_THE_FRAME), "search", &[v_said.clone()], &[])?) {
            continue 'l7;
        }
        return Ok(self::_the_thing(&[v_said.clone()])?);
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__the_thread_thing: rt::Sig = rt::Sig { name: "_the_thread_thing", params: &["memory", "cleaned"], positional: 2, vararg: false, kwarg: false };

/// One of two wordings, the same one for the same line.
pub fn _pick(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_pool = a[0].clone();
    let mut v_line = a[1].clone();
    if !rt::truthy(&v_pool) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(rt::index(&v_pool, &rt::rem(&rt::b(B::sum, &[rt::generator({ let mut l10: Vec<V> = Vec::new();
    for x11 in rt::iter(&v_line)? {
    let v_letter = x11;
    l10.push(rt::b(B::ord, &[v_letter.clone()], &[])?);
    }
l10 })], &[])?, &V::int(rt::len(&v_pool)?))?)?);
}
static SIG__pick: rt::Sig = rt::Sig { name: "_pick", params: &["pool", "line"], positional: 2, vararg: false, kwarg: false };

/// The map-app answer to a pronoun near-me ask, or None.
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_cleaned = V::Undef;
    let mut v_thing = V::Undef;
    if !rt::truthy(&v_line) {
        return Ok(V::None);
    }
    v_cleaned = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&v_line)?)?], &[])?;
    if !rt::truthy(&rt::method(&rt::g(n::G_THE_PRONOUN_ASK), "search", &[v_cleaned.clone()], &[])?) {
        return Ok(V::None);
    }
    v_thing = self::_the_thread_thing(&[v_memory.clone(), v_cleaned.clone()])?;
    if !rt::truthy(&v_thing) {
        return Ok(V::None);
    }
    return Ok(rt::method(&self::_pick(&[rt::g(n::G_NEARBY_ONE_POOL), v_cleaned.clone()])?, "format", &[], &[("thing", v_thing.clone())])?);
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["line", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_THE_PRONOUN_ASK, rt::pattern(rt::k(K + 7), &V::Int(2))?);
    rt::gset(n::G_THE_FRAME, rt::pattern(rt::k(K + 8), &V::Int(2))?);
    rt::gset(n::G_THE_END, rt::b(B::frozenset, &[rt::split(rt::k(K + 9))?], &[])?);
    rt::gset(n::G_THE_ARTICLE, rt::b(B::frozenset, &[rt::split(rt::k(K + 10 /* a an the some another any other one two three couple few */))?], &[])?);
    rt::gset(n::G_THE_ADJECTIVE, rt::b(B::frozenset, &[rt::split(rt::k(K + 11))?], &[])?);
    rt::gset(n::G_A_VERB, rt::b(B::frozenset, &[rt::split(rt::k(K + 12))?], &[])?);
    rt::gset(n::G_NOT_A_THING, rt::bit_or(&rt::b(B::frozenset, &[rt::split(rt::k(K + 13))?], &[])?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 14))?], &[])?)?);
    rt::gset(n::G_NEARBY_ONE_POOL, rt::k(K + 15).clone());
    rt::gset(n::G_NOT_A_PLACE, rt::b(B::frozenset, &[rt::split(rt::k(K + 16))?], &[])?);
    rt::gset(n::G_PLACE_HEADS, rt::b(B::frozenset, &[rt::split(rt::k(K + 17))?], &[])?);
    rt::gset(n::G_A_CHORE, rt::b(B::frozenset, &[rt::split(rt::k(K + 18 /* shop shops store stores market markets */))?], &[])?);
    rt::gset(n::G_A_TRADE, rt::b(B::frozenset, &[rt::split(rt::k(K + 19))?], &[])?);
    rt::gset(n::G_PLACE_TAILS, rt::k(K + 20).clone());
    rt::gset(n::G_PLACE_STEMS, rt::k(K + 21).clone());
    rt::gset(n::G_CASH_POINT, rt::b(B::frozenset, &[rt::k(K + 22).clone()], &[])?);
    rt::gset(n::G_NEAR_ME_PAIR, rt::b(B::frozenset, &[rt::k(K + 23).clone()], &[])?);
    rt::gset(n::G__the_thing, rt::def(&SIG__the_thing, vec![], self::_the_thing));
    rt::gset(n::G__a_place, rt::def(&SIG__a_place, vec![], self::_a_place));
    rt::gset(n::G__the_thread_thing, rt::def(&SIG__the_thread_thing, vec![], self::_the_thread_thing));
    rt::gset(n::G__pick, rt::def(&SIG__pick, vec![], self::_pick));
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![V::Undef, V::None], self::reply_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
