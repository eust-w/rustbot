//! Generated from `bot/modules/thing_i_did_with.py` by tools/py2rs.py.
//!
//! A thing the person did with, asked back in their own words.
//!
//!     i ordered a coat in a medium last tuesday
//!     its too big across the shoulders
//!     ...
//!     which coat was it i ordered    -> the shop's coat-buying guide, the card the chat had
//!                                       already been given at the top, word for word again
//!     what coat did i order          -> the same card behind "Same as before:"
//!     what size coat did i order     -> the clothes size chart
//!
//! The ask names a thing they told the chat about and asks what they did with it. Nothing in it is a
//! word the store reads as a question about the conversation ("say", "told", "remember", "again"), so
//! no reader of what was said claimed the line, and the answers entry that owns the word "coat" - or
//! "size" - took the turn and printed a card. Their own line is the answer.
//!
//! The reading is narrow on purpose, and every part of it is needed:
//!
//! * the shape is the thing **in front of** what they did - `what|which <thing> did i <verb>`, and
//!   `which <thing> was it i <verb>`. A `say`, `tell` or `mention` in the verb place is the ask for
//!   their own words, which has its own reader;
//! * a word in front of the thing that names which part of it is asked about ("what size coat") is
//!   dropped: no line of theirs says "size", theirs says "in a medium". With only the attribute and
//!   no thing ("and what size did i say") there is nothing to look a line up by, and the turn is
//!   left alone;
//! * **and the thing has to be in one of their own lines.** That is what makes this a recall rather
//!   than a question about the world: `what car did i buy` with no car said is still the motoring
//!   card, and it is left to the knowledge base.
//!
//! The answer is the store's own idiom for their line ("You said: ..."), which is what the store
//! answers a recall with, and it is the whole line rather than a rewording: what they want back is
//! the detail they typed - the size, the day, the name - and a rewrite is where a detail goes
//! missing.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 502;
const K: u32 = 73327;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 39040;
    pub const G_PRIORITY: u32 = 39041;
    pub const G_LEAD: u32 = 39042;
    pub const G_DID_WITH: u32 = 39043;
    pub const G_WAS_IT_I: u32 = 39044;
    pub const G_ATTRIBUTE: u32 = 39045;
    pub const G_NOT_A_THING: u32 = 39046;
    pub const G__thing: u32 = 39047;
    pub const G__did: u32 = 39048;
    pub const G__stem: u32 = 39049;
    pub const G__says_it: u32 = 39050;
    pub const G__the_line: u32 = 39051;
    pub const G__times_said: u32 = 39052;
    pub const G__the_recall: u32 = 39053;
    pub const G_takes_as_it_comes: u32 = 39054;
    pub const G_TAKES_AS_IT_COMES: u32 = 39055;
    pub const G_respond: u32 = 39056;
}


/// The thing the ask is about, or "" when the line is not this shape.
pub fn _thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_low = a[0].clone();
    let mut v_pattern = V::Undef;
    let mut v_match = V::Undef;
    let mut v_words = V::Undef;
    let mut v_thing = V::Undef;
    'l2: for x1 in rt::iter(&V::tuple(vec![rt::g(n::G_WAS_IT_I), rt::g(n::G_DID_WITH)]))? {
        v_pattern = x1;
        v_match = rt::method(&v_pattern, "match", &[v_low.clone()], &[])?;
        if !rt::truthy(&v_match) {
            continue 'l2;
        }
        v_words = V::list({ let mut l3: Vec<V> = Vec::new();
        for x4 in rt::iter(&rt::split(&rt::method(&v_match, "group", &[rt::k(K + 0 /* thing */).clone()], &[])?)?)? {
        let v_word = x4;
        if !rt::truthy(&v_word) { continue; }
        l3.push(v_word.clone());
        }
l3 });
        'l5: loop {
            if !(rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))? && rt::contains(&rt::g(n::G_ATTRIBUTE), &rt::index(&v_words, &V::Int(0))?)?) { break 'l5; }
            v_words = rt::slice(&v_words, &V::Int(1), &V::None, &V::None)?;
        }
        v_thing = rt::strip(&rt::method(rt::k(K + 1 /*   */), "join", &[v_words.clone()], &[])?)?;
        if (!rt::truthy(&v_thing) || rt::contains(&rt::g(n::G_ATTRIBUTE), &v_thing)? || rt::contains(&rt::g(n::G_NOT_A_THING), &v_thing)?) {
            return Ok(rt::k(K + 2 /*  */).clone());
        }
        return Ok(v_thing.clone());
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG__thing: rt::Sig = rt::Sig { name: "_thing", params: &["low"], positional: 1, vararg: false, kwarg: false };

/// The doing in the ask: "what coat did i order" -> "order".
pub fn _did(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_low = a[0].clone();
    let mut v_pattern = V::Undef;
    let mut v_match = V::Undef;
    'l7: for x6 in rt::iter(&V::tuple(vec![rt::g(n::G_WAS_IT_I), rt::g(n::G_DID_WITH)]))? {
        v_pattern = x6;
        v_match = rt::method(&v_pattern, "match", &[v_low.clone()], &[])?;
        if rt::truthy(&v_match) {
            return Ok(rt::method(&v_match, "group", &[rt::k(K + 3 /* did */).clone()], &[])?);
        }
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG__did: rt::Sig = rt::Sig { name: "_did", params: &["low"], positional: 1, vararg: false, kwarg: false };

/// The word with a plural or a participle taken off, so "coat" finds "coats".
pub fn _stem(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_suffix = V::Undef;
    v_word = rt::method(&rt::lower(&rt::str(&{ let o8 = v_word.clone(); if rt::truthy(&o8) { o8 } else { rt::k(K + 2 /*  */).clone() } }))?, "strip", &[rt::k(K + 4 /* ' */).clone()], &[])?;
    'l10: for x9 in rt::iter(rt::k(K + 5))? {
        v_suffix = x9;
        if (rt::gt(&V::int(rt::len(&v_word)?), &rt::add(&V::int(rt::len(&v_suffix)?), &V::Int(3))?)? && rt::truthy(&rt::method(&v_word, "endswith", &[v_suffix.clone()], &[])?)) {
            return Ok(rt::slice(&v_word, &V::None, &rt::neg(&V::int(rt::len(&v_suffix)?))?, &V::None)?);
        }
    }
    return Ok(v_word.clone());
}
static SIG__stem: rt::Sig = rt::Sig { name: "_stem", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// True when every word of the thing is one of these tokens, in any of its forms.
pub fn _says_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_tokens = a[0].clone();
    let mut v_thing = a[1].clone();
    let mut v_stems = V::Undef;
    v_stems = V::set({ let mut t11 = rt::Set::default();
    for x12 in rt::iter(&v_tokens)? {
    let v_token = x12;
    let y11 = self::_stem(&[v_token.clone()])?;
    rt::set_put(&mut t11, y11)?;
    }
t11 });
    return Ok(V::Bool({ let mut r13 = true;
    'g13: for x14 in rt::iter(&rt::split(&v_thing)?)? {
    let v_word = x14;
    if !rt::contains(&v_stems, &self::_stem(&[v_word.clone()])?)? { r13 = false; break 'g13; }
    }
r13 }));
}
static SIG__says_it: rt::Sig = rt::Sig { name: "_says_it", params: &["tokens", "thing"], positional: 2, vararg: false, kwarg: false };

/// The line of theirs that names the thing, or "".
///
/// A line that asks something is skipped: it names the thing and states nothing, and reading it
/// back would answer the question with a question ("what coat should i get" a turn earlier).
///
/// The line that says what they did is the answer, so a line with the doing in it wins over a
/// later line that only names the thing: "i ordered a coat in a medium" over "the coat arrived
/// scratched", when the ask is which coat they ordered. The newest line is the fallback - people
/// say what they did, then talk about the thing.
pub fn _the_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_did = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_turns = V::Undef;
    let mut v_lines = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    let mut v_doing = V::Undef;
    let mut v_tokens = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&{ let o16 = v_memory.clone(); if rt::truthy(&o16) { o16 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* turns */))? } else { V::None };
    v_lines = V::list(vec![]);
    'l19: for x17 in rt::iter(&rt::b(B::reversed, &[{ let o18 = v_turns.clone(); if rt::truthy(&o18) { o18 } else { V::list(vec![]) } }], &[])?)? {
        v_turn = x17;
        v_line = rt::strip(&rt::str(&{ let o20 = rt::get(&{ let o22 = v_turn.clone(); if rt::truthy(&o22) { o22 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* user */))?; if rt::truthy(&o20) { o20 } else { rt::k(K + 2 /*  */).clone() } }))?;
        if !rt::truthy(&v_line) {
            continue 'l19;
        }
        if !rt::truthy(&self::_says_it(&[rt::b(B::re_findall, &[rt::k(K + 8 /* [a-z']+ */).clone(), rt::lower(&v_line)?], &[])?, v_thing.clone()])?) {
            continue 'l19;
        }
        if (rt::truthy(&rt::method(&v_line, "endswith", &[rt::k(K + 9 /* ? */).clone()], &[])?) || rt::truthy(&self::_thing(&[rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&v_line)?)?], &[])?])?)) {
            continue 'l19;
        }
        let _ = rt::method(&v_lines, "append", &[v_line.clone()], &[])?;
    }
    if !rt::truthy(&v_lines) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    v_doing = self::_stem(&[v_did.clone()])?;
    'l24: for x23 in rt::iter(&v_lines)? {
        v_line = x23;
        v_tokens = V::set({ let mut t25 = rt::Set::default();
        for x26 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 8 /* [a-z']+ */).clone(), rt::lower(&v_line)?], &[])?)? {
        let v_token = x26;
        let y25 = self::_stem(&[v_token.clone()])?;
        rt::set_put(&mut t25, y25)?;
        }
t25 });
        if rt::contains(&v_tokens, &v_doing)? {
            return Ok(v_line.clone());
        }
    }
    return Ok(rt::index(&v_lines, &V::Int(0))?);
}
static SIG__the_line: rt::Sig = rt::Sig { name: "_the_line", params: &["thing", "did", "memory"], positional: 3, vararg: false, kwarg: false };

/// How many of the last few replies already carry this line.
pub fn _times_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_said = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&{ let o28 = v_memory.clone(); if rt::truthy(&o28) { o28 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* turns */))? } else { V::None };
    v_said = rt::lower(&v_line)?;
    return Ok(rt::b(B::sum, &[rt::generator({ let mut l29: Vec<V> = Vec::new();
    for x30 in rt::iter(&rt::slice(&{ let o31 = v_turns.clone(); if rt::truthy(&o31) { o31 } else { V::list(vec![]) } }, &V::Int(-4), &V::None, &V::None)?)? {
    let v_turn = x30;
    if !rt::contains(&rt::lower(&rt::str(&{ let o32 = rt::get(&{ let o34 = v_turn.clone(); if rt::truthy(&o34) { o34 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 10 /* bot */))?; if rt::truthy(&o32) { o32 } else { rt::k(K + 2 /*  */).clone() } }))?, &v_said)? { continue; }
    l29.push(V::Int(1));
    }
l29 })], &[])?);
}
static SIG__times_said: rt::Sig = rt::Sig { name: "_times_said", params: &["line", "memory"], positional: 2, vararg: false, kwarg: false };

/// The reply for a line that asks after what they did with a thing, or None.
pub fn _the_recall(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_low = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_line = V::Undef;
    let mut v_quoted = V::Undef;
    let mut v_times = V::Undef;
    v_low = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o35 = v_text.clone(); if rt::truthy(&o35) { o35 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_low) {
        return Ok(V::None);
    }
    v_thing = self::_thing(&[v_low.clone()])?;
    if !rt::truthy(&v_thing) {
        return Ok(V::None);
    }
    v_line = self::_the_line(&[v_thing.clone(), self::_did(&[v_low.clone()])?, v_memory.clone()])?;
    if !rt::truthy(&v_line) {
        return Ok(V::None);
    }
    v_quoted = rt::add(&rt::add(rt::k(K + 11 /* \" */), &v_line)?, rt::k(K + 11 /* \" */))?;
    v_times = self::_times_said(&[v_line.clone(), v_memory.clone()])?;
    if rt::truthy(&v_times) {
        return Ok(rt::add(&rt::index(rt::k(K + 12), &rt::rem(&v_times, &V::Int(2))?)?, &v_quoted)?);
    }
    return Ok(rt::add(rt::k(K + 13 /* You said:  */), &v_quoted)?);
}
static SIG__the_recall: rt::Sig = rt::Sig { name: "_the_recall", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True on exactly the lines `respond` answers, and nowhere else.
///
/// The coat guide declares the topic a coat chat is read as, and a card that declares the line
/// takes it off a module underneath it whatever the bands say (`arbiter._as_it_comes`). On these
/// lines the ask is about what the person did, so nothing about the world can answer it: the
/// module says so rather than raising `PRIORITY` over every other line it reads.
pub fn takes_as_it_comes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    return Ok(V::Bool(!rt::is_none(&self::_the_recall(&[v_text.clone(), v_memory.clone()])?)));
}
static SIG_takes_as_it_comes: rt::Sig = rt::Sig { name: "takes_as_it_comes", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The thing they did with, when they told the chat about it, else None.
///
/// Never a line the store can already answer. `what phone have i got` after "my phone is a
/// pixel" is a recall the store reads better than this does - it says the thing back in the
/// chat's own words ("Your phone is a Pixel.") where this hands back the line it was said in
/// ("You said: "my phone is a pixel""). The ask is the same shape as the coat one that this
/// module exists for, so the only difference between them is which reader has the line, and the
/// reader that already has it wins.
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_low = V::Undef;
    let _ = rt::import_from(crate::modules::ID, "memory_store")?;
    v_low = rt::method(&rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o36 = v_text.clone(); if rt::truthy(&o36) { o36 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?, "strip", &[rt::k(K + 14 /*  ,.;:!? */).clone()], &[])?;
    if rt::truthy(&crate::modules::memory_store::respond(&[v_low.clone(), v_memory.clone()])?) {
        return Ok(V::None);
    }
    return Ok(self::_the_recall(&[v_text.clone(), v_memory.clone()])?);
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_PRIORITY, V::Int(6900));
    rt::gset(n::G_LEAD, rt::k(K + 15 /* ^(?:and |so |but |also |oh |ok |okay )? */).clone());
    rt::gset(n::G_DID_WITH, rt::pattern(&rt::add(&rt::g_checked(n::G_LEAD, "LEAD")?, rt::k(K + 16))?, &V::Int(0))?);
    rt::gset(n::G_WAS_IT_I, rt::pattern(&rt::add(&rt::g_checked(n::G_LEAD, "LEAD")?, rt::k(K + 17))?, &V::Int(0))?);
    rt::gset(n::G_ATTRIBUTE, rt::b(B::frozenset, &[rt::split(rt::k(K + 18))?], &[])?);
    rt::gset(n::G_NOT_A_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 19))?], &[])?);
    rt::gset(n::G__thing, rt::def(&SIG__thing, vec![], self::_thing));
    rt::gset(n::G__did, rt::def(&SIG__did, vec![], self::_did));
    rt::gset(n::G__stem, rt::def(&SIG__stem, vec![], self::_stem));
    rt::gset(n::G__says_it, rt::def(&SIG__says_it, vec![], self::_says_it));
    rt::gset(n::G__the_line, rt::def(&SIG__the_line, vec![], self::_the_line));
    rt::gset(n::G__times_said, rt::def(&SIG__times_said, vec![], self::_times_said));
    rt::gset(n::G__the_recall, rt::def(&SIG__the_recall, vec![], self::_the_recall));
    rt::gset(n::G_takes_as_it_comes, rt::def(&SIG_takes_as_it_comes, vec![], self::takes_as_it_comes));
    rt::gset(n::G_TAKES_AS_IT_COMES, rt::g(n::G_takes_as_it_comes));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
