//! Generated from `bot/memory/baking.py` by tools/py2rs.py.
//!
//! A line that names a kind of cake is a question about that cake, not about its vegetable.
//!
//! "im thinking of baking a cake" then "what about a carrot cake" was answered with green
//! vegetables, because the word the entries key on is "carrot" and the entry for carrots is a
//! side dish. The same line about a coffee cake fell to the search hedge, and "what about lemon
//! drizzle" reached the entry about drizzling a sauce over a joint. The person is still in the
//! cake they named three words ago: written out as "how do i make a carrot cake" the line
//! reaches the cake entries, which answer it.
//!
//! Only an ask takes this route - a report ("i baked a carrot cake") or a taste ("i love carrot
//! cake") is not a how-to question, and the turn stays with whatever answers a report. Anything
//! that is not a compound name of a bake has no line here and passes to the entries untouched.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 297;
const K: u32 = 56013;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 24326;
    pub const G_NAMED_BAKES: u32 = 24327;
    pub const G_BAKE: u32 = 24328;
    pub const G_ASK: u32 = 24329;
    pub const G_TAIL: u32 = 24330;
    pub const G_LONGEST: u32 = 24331;
    pub const G_NAME_WORD: u32 = 24332;
    pub const G__the_name: u32 = 24333;
    pub const G_APPLIANCES: u32 = 24334;
    pub const G_LACKS: u32 = 24335;
    pub const G_written_out: u32 = 24336;
}


/// The name of the bake in the line without the ask around it, or "" when it is not one.
///
/// "a carrot cake" is kept as it stands so the written-out ask reads as English. Words that
/// cannot be part of a bake's name - a verb, a place, a clause - take the whole thing out,
/// because "how do i make bake it for an hour" is not a question any entry answers.
pub fn _the_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_noun = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_named = V::Undef;
    let mut v_word = V::Undef;
    v_words = V::list({ let mut l1: Vec<V> = Vec::new();
    for x2 in rt::iter(&rt::split(&v_noun)?)? {
    let v_word = x2;
    if !rt::truthy(&v_word) { continue; }
    l1.push(v_word.clone());
    }
l1 });
    'l3: loop {
        if !(rt::truthy(&v_words) && rt::truthy(&rt::method(&rt::g(n::G_TAIL), "match", &[rt::add(rt::k(K + 0 /*   */), &rt::index(&v_words, &V::Int(-1))?)?], &[])?)) { break 'l3; }
        let _ = rt::method(&v_words, "pop", &[], &[])?;
    }
    if !rt::truthy(&v_words) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_named = rt::b(B::list, &[v_words.clone()], &[])?;
    'l4: loop {
        if !(rt::truthy(&v_named) && rt::contains(rt::k(K + 2), &rt::lower(&rt::index(&v_named, &V::Int(0))?)?)?) { break 'l4; }
        let _ = rt::method(&v_named, "pop", &[V::Int(0)], &[])?;
    }
    if (!rt::truthy(&v_named) || rt::gt(&V::int(rt::len(&v_named)?), &rt::g(n::G_LONGEST))?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    'l6: for x5 in rt::iter(&v_named)? {
        v_word = x5;
        if !rt::truthy(&rt::method(&rt::g(n::G_NAME_WORD), "match", &[rt::method(&v_word, "strip", &[rt::k(K + 3 /* .,!?; */).clone()], &[])?], &[])?) {
            return Ok(rt::k(K + 1 /*  */).clone());
        }
    }
    return Ok(rt::lower(&rt::method(&rt::method(rt::k(K + 0 /*   */), "join", &[v_words.clone()], &[])?, "strip", &[rt::k(K + 4 /* .,!?;: */).clone()], &[])?)?);
}
static SIG__the_name: rt::Sig = rt::Sig { name: "_the_name", params: &["noun"], positional: 1, vararg: false, kwarg: false };

/// The line written out as a how-to about the bake it names, or None to leave it alone.
pub fn written_out(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_noun = V::Undef;
    if !rt::isa(&v_text, &[B::str]) {
        return Ok(V::None);
    }
    v_line = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::strip(&v_text)?)?], &[])?;
    if (!rt::truthy(&v_line) || rt::gt(&V::int(rt::len(&rt::split(&v_line)?)?), &V::Int(12))?) {
        return Ok(V::None);
    }
    v_asked = rt::method(&rt::g(n::G_ASK), "match", &[v_line.clone()], &[])?;
    if !rt::truthy(&v_asked) {
        return Ok(V::None);
    }
    v_rest = rt::slice(&v_line, &rt::method(&v_asked, "end", &[], &[])?, &V::None, &V::None)?;
    if !(rt::truthy(&rt::method(&rt::g(n::G_BAKE), "search", &[v_rest.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NAMED_BAKES), "search", &[v_rest.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_noun = self::_the_name(&[v_rest.clone()])?;
    if !rt::truthy(&v_noun) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_LACKS), "search", &[v_noun.clone()], &[])?) {
        return Ok(V::None);
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G_BAKE), "search", &[v_noun.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NAMED_BAKES), "search", &[v_noun.clone()], &[])?)) {
        return Ok(V::None);
    }
    return Ok(rt::add(rt::k(K + 5 /* how do i make  */), &v_noun)?);
}
static SIG_written_out: rt::Sig = rt::Sig { name: "written_out", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_NAMED_BAKES, rt::pattern(rt::k(K + 6 /* \\b(?:lemon|orange)\\s+drizzle\\b */), &V::Int(2))?);
    rt::gset(n::G_BAKE, rt::pattern(rt::k(K + 7), &V::Int(2))?);
    rt::gset(n::G_ASK, rt::pattern(rt::k(K + 8), &V::Int(2))?);
    rt::gset(n::G_TAIL, rt::pattern(rt::k(K + 9 /* \\s+(?:instead|too|as well|then|please|later|tonight|now)$ */), &V::Int(2))?);
    rt::gset(n::G_LONGEST, V::Int(4));
    rt::gset(n::G_NAME_WORD, rt::pattern(rt::k(K + 10 /* ^[a-z][a-z'-]*$ */), &V::Int(2))?);
    rt::gset(n::G__the_name, rt::def(&SIG__the_name, vec![], self::_the_name));
    rt::gset(n::G_APPLIANCES, rt::k(K + 11).clone());
    rt::gset(n::G_LACKS, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 12), &rt::g_checked(n::G_APPLIANCES, "APPLIANCES")?)?, rt::k(K + 13 /* )\\b|\\b(?: */))?, &rt::g_checked(n::G_APPLIANCES, "APPLIANCES")?)?, rt::k(K + 14))?, &V::Int(2))?);
    rt::gset(n::G_written_out, rt::def(&SIG_written_out, vec![V::Undef, V::None], self::written_out));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
