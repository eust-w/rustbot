//! Generated from `bot/understanding/attempts.py` by tools/py2rs.py.
//!
//! The things a line says the person has already tried, so nothing takes one for what they want.
//!
//! "we tried a bath n a story", "ive tried the plunger", "i tried the cream" - the thing is named
//! as done with. Every reader that looks for what a line is about finds the tried thing first,
//! because it is a plain noun in the middle of a sentence, and it is the one word in the line the
//! person has just said is behind them:
//!
//! * "we tried a bath n a story" after advice about a toddler who will not sleep was answered with
//!   a story made up on the spot, which is the thing they had already done at bedtime;
//! * "ive tried the cream" after advice about a skin problem was answered with macaroni cheese, on
//!   the word "cream";
//! * "i tried to bleed the rad but no water came out" was answered with how to bleed a radiator.
//!
//! So this reads the words of the attempt and publishes them as `tried`: the words are what the
//! line says is finished, not what it is asking about. A reader that offers a thing on purpose asks
//! this reading first (`bot/knowledge/entertainment.py`, where the fixed forms - a story, a poem, a
//! rap, a song - stand down for the form the line says it has already had). Nothing else consults
//! it yet: the knowledge lookup still reads the line exactly as it did, so the three lines above are
//! answered as before, and this is the reading to hang those fixes on.
//!
//! Only a report is read, never a question: "have you tried turning it off and on" is the bot being
//! asked, and "what should i try" asks for an idea, so neither has anything behind it. And only the
//! past tense, because "i try to walk every day" is a habit, not a step behind them.
//!
//! The same line is often a report and an ask at once - "i tried a haiku but it was rubbish can you
//! do one" - so `asks_for_one_more` says whether the words after the attempt hand the making over
//! and ask for one more, which is the reading a reader needs before it stands down for a try.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 514;
const K: u32 = 73679;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 39334;
    pub const G_ENDS_THE_ATTEMPT: u32 = 39335;
    pub const G_STARTS_A_CLAUSE: u32 = 39336;
    pub const G_NOT_A_CLAUSE_AFTER_AND: u32 = 39337;
    pub const G_NOT_A_THING: u32 = 39338;
    pub const G_REPORT_SUBJECTS: u32 = 39339;
    pub const G_LOOK_BACK: u32 = 39340;
    pub const G__tokens: u32 = 39341;
    pub const G__a_report: u32 = 39342;
    pub const G_ONE_MORE: u32 = 39343;
    pub const G_HANDS_OVER: u32 = 39344;
    pub const G_STARTS_A_QUESTION: u32 = 39345;
    pub const G__where_the_attempt_ends: u32 = 39346;
    pub const G_the_things_they_tried: u32 = 39347;
    pub const G_the_rest_after_the_try: u32 = 39348;
    pub const G_asks_for_one_more: u32 = 39349;
    pub const G_MOST_WORDS: u32 = 39350;
    pub const G_things_tried: u32 = 39351;
}


pub fn _tokens(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_word = V::Undef;
    v_out = V::list(vec![]);
    'l3: for x1 in rt::iter(&{ let o2 = v_norm.clone(); if rt::truthy(&o2) { o2 } else { rt::k(K + 0).clone() } })? {
        v_word = x1;
        if !rt::isa(&v_word, &[B::str]) {
            continue 'l3;
        }
        v_word = rt::lower(&rt::strip(&v_word)?)?;
        if rt::truthy(&v_word) {
            let _ = rt::method(&v_out, "append", &[v_word.clone()], &[])?;
        }
    }
    return Ok(v_out.clone());
}
static SIG__tokens: rt::Sig = rt::Sig { name: "_tokens", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// True when the "tried" at `at` is the person's own report of what they did.
pub fn _a_report(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_at = a[1].clone();
    if rt::eq(&v_at, &V::Int(0)) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r4 = false;
    'g4: for x5 in rt::iter(&rt::slice(&v_words, &rt::b(B::max, &[V::Int(0), rt::sub(&v_at, &rt::g(n::G_LOOK_BACK))?], &[])?, &v_at, &V::None)?)? {
    let v_word = x5;
    if rt::contains(&rt::g(n::G_REPORT_SUBJECTS), &v_word)? { r4 = true; break 'g4; }
    }
r4 }));
}
static SIG__a_report: rt::Sig = rt::Sig { name: "_a_report", params: &["words", "at"], positional: 2, vararg: false, kwarg: false };

/// The index of the first word after the thing the "tried" at `at` was done to.
///
/// A hand-over of the making ends it as surely as a new clause does: "we tried a bath n a story
/// write me another" is a report and then an ask, and "write" is not a thing that was tried.
pub fn _where_the_attempt_ends(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_at = a[1].clone();
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_before = V::Undef;
    'l7: for x6 in rt::iter(&rt::b(B::range, &[rt::add(&v_at, &V::Int(1))?, V::int(rt::len(&v_words)?)], &[])?)? {
        v_index = x6;
        v_word = rt::index(&v_words, &v_index)?;
        if (rt::contains(&rt::g(n::G_ENDS_THE_ATTEMPT), &v_word)? || rt::contains(&rt::g(n::G_STARTS_A_CLAUSE), &v_word)?) {
            return Ok(v_index.clone());
        }
        if (rt::eq_str(&v_word, "and") && (rt::eq(&rt::add(&v_index, &V::Int(1))?, &V::int(rt::len(&v_words)?)) || rt::contains(&rt::g(n::G_NOT_A_CLAUSE_AFTER_AND), &rt::index(&v_words, &rt::add(&v_index, &V::Int(1))?)?)?)) {
            return Ok(v_index.clone());
        }
        if rt::contains(&rt::g(n::G_STARTS_A_QUESTION), &v_word)? {
            v_before = if rt::truthy(&v_index) { rt::index(&v_words, &rt::sub(&v_index, &V::Int(1))?)? } else { rt::k(K + 2 /*  */).clone() };
            if (rt::eq(&v_index, &rt::add(&v_at, &V::Int(1))?) || rt::contains(rt::k(K + 3), &v_before)? || { let mut r8 = false;
            'g8: for x9 in rt::iter(&rt::slice(&v_words, &rt::add(&v_index, &V::Int(1))?, &rt::add(&v_index, &V::Int(5))?, &V::None)?)? {
            let v_other = x9;
            if rt::contains(&rt::g(n::G_ONE_MORE), &v_other)? { r8 = true; break 'g8; }
            }
r8 }) {
                return Ok(v_index.clone());
            }
        }
        if (rt::contains(&rt::g(n::G_HANDS_OVER), &v_word)? && { let mut r10 = false;
        'g10: for x11 in rt::iter(&rt::slice(&v_words, &rt::add(&v_index, &V::Int(1))?, &rt::add(&v_index, &V::Int(5))?, &V::None)?)? {
        let v_other = x11;
        if rt::contains(&rt::g(n::G_ONE_MORE), &v_other)? { r10 = true; break 'g10; }
        }
r10 }) {
            return Ok(v_index.clone());
        }
    }
    return Ok(V::int(rt::len(&v_words)?));
}
static SIG__where_the_attempt_ends: rt::Sig = rt::Sig { name: "_where_the_attempt_ends", params: &["words", "at"], positional: 2, vararg: false, kwarg: false };

/// The words of the things the line says were tried, in the order said: `["bath", "story"]`.
///
/// Only words that name something are kept: "i tried that" and "ive tried everything" name no
/// thing, and a line with nothing to drop hands back an empty list.
pub fn the_things_they_tried(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_tried = V::Undef;
    let mut v_at = V::Undef;
    let mut v_word = V::Undef;
    let mut v_index = V::Undef;
    v_words = self::_tokens(&[v_norm.clone()])?;
    v_tried = V::list(vec![]);
    'l13: for x12 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w14 = x12;
        let u14 = rt::unpack(&w14, 2)?;
        v_at = u14[0].clone();
        v_word = u14[1].clone();
        if (!rt::eq_str(&v_word, "tried") || !rt::truthy(&self::_a_report(&[v_words.clone(), v_at.clone()])?)) {
            continue 'l13;
        }
        'l16: for x15 in rt::iter(&rt::b(B::range, &[rt::add(&v_at, &V::Int(1))?, self::_where_the_attempt_ends(&[v_words.clone(), v_at.clone()])?], &[])?)? {
            v_index = x15;
            v_word = rt::index(&v_words, &v_index)?;
            if (rt::contains(&rt::g(n::G_NOT_A_THING), &v_word)? || rt::lt(&V::int(rt::len(&v_word)?), &V::Int(3))? || !rt::truthy(&rt::method(&v_word, "isalpha", &[], &[])?)) {
                continue 'l16;
            }
            if !rt::contains(&v_tried, &v_word)? {
                let _ = rt::method(&v_tried, "append", &[v_word.clone()], &[])?;
            }
        }
    }
    return Ok(v_tried.clone());
}
static SIG_the_things_they_tried: rt::Sig = rt::Sig { name: "the_things_they_tried", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// The words left in the line once the thing it says was tried is behind it.
///
/// "i tried a rap but it was rubbish write me another" is a report and an ask in one line, and
/// only the report is finished with. This hands back the ask - the words after the attempt -
/// so a reader that stood down for the try can see the person asking for one anyway.
pub fn the_rest_after_the_try(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_at = V::Undef;
    let mut v_word = V::Undef;
    v_words = self::_tokens(&[v_norm.clone()])?;
    'l18: for x17 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w19 = x17;
        let u19 = rt::unpack(&w19, 2)?;
        v_at = u19[0].clone();
        v_word = u19[1].clone();
        if (!rt::eq_str(&v_word, "tried") || !rt::truthy(&self::_a_report(&[v_words.clone(), v_at.clone()])?)) {
            continue 'l18;
        }
        return Ok(rt::slice(&v_words, &self::_where_the_attempt_ends(&[v_words.clone(), v_at.clone()])?, &V::None, &V::None)?);
    }
    return Ok(V::list(vec![]));
}
static SIG_the_rest_after_the_try: rt::Sig = rt::Sig { name: "the_rest_after_the_try", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// True when the line, past whatever was tried, asks for one more of it.
///
/// Needs both halves: handing the making over ("write", "do", "can you") and the word for one
/// more ("another", "one more", "again", "instead"). A line that only asks what to do about the
/// try ("i tried the cream and it stung, what now") asks for nothing more, so the reader that
/// offered the tried thing still stands down for it.
pub fn asks_for_one_more(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_rest = V::Undef;
    let mut v_joined = V::Undef;
    v_rest = self::the_rest_after_the_try(&[v_norm.clone()])?;
    if !rt::truthy(&v_rest) {
        return Ok(V::Bool(false));
    }
    if !{ let mut r20 = false;
    'g20: for x21 in rt::iter(&v_rest)? {
    let v_word = x21;
    if rt::contains(&rt::g(n::G_ONE_MORE), &v_word)? { r20 = true; break 'g20; }
    }
r20 } {
        return Ok(V::Bool(false));
    }
    if { let mut r22 = false;
    'g22: for x23 in rt::iter(&v_rest)? {
    let v_word = x23;
    if rt::contains(&rt::g(n::G_HANDS_OVER), &v_word)? { r22 = true; break 'g22; }
    }
r22 } {
        return Ok(V::Bool(true));
    }
    v_joined = rt::method(rt::k(K + 5 /*   */), "join", &[v_rest.clone()], &[])?;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 6 /* \\b(?:can|could|would|will)\\s+(?:you|u)\\b */).clone(), v_joined.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if { let mut r24 = false;
    'g24: for x25 in rt::iter(&v_rest)? {
    let v_word = x25;
    if rt::contains(&rt::g(n::G_STARTS_A_QUESTION), &v_word)? { r24 = true; break 'g24; }
    }
r24 } {
        return Ok(V::Bool(true));
    }
    if ({ let mut r26 = false;
    'g26: for x27 in rt::iter(&v_rest)? {
    let v_word = x27;
    if rt::contains(&rt::g(n::G_HANDS_OVER), &v_word)? { r26 = true; break 'g26; }
    }
r26 } && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 7 /* \\bfor (?:me|us)\\b|\\bplease\\b */).clone(), v_joined.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG_asks_for_one_more: rt::Sig = rt::Sig { name: "asks_for_one_more", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// `the_things_they_tried` for a typed line, or [] when the line is too long to be a report.
pub fn things_tried(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_norm = a[1].clone();
    let mut v_words = V::Undef;
    v_words = if !rt::is_none(&v_norm) { self::_tokens(&[v_norm.clone()])? } else { self::_tokens(&[rt::b(B::re_findall, &[rt::k(K + 8 /* [a-z']+ */).clone(), rt::method(&rt::lower(&rt::str(&{ let o28 = v_text.clone(); if rt::truthy(&o28) { o28 } else { rt::k(K + 2 /*  */).clone() } }))?, "replace", &[rt::k(K + 9 /* ’ */).clone(), rt::k(K + 10 /* ' */).clone()], &[])?], &[])?])? };
    if (!rt::truthy(&v_words) || rt::gt(&V::int(rt::len(&v_words)?), &rt::g(n::G_MOST_WORDS))? || !rt::contains(&v_words, rt::k(K + 4 /* tried */))?) {
        return Ok(V::list(vec![]));
    }
    return Ok(self::the_things_they_tried(&[v_words.clone()])?);
}
static SIG_things_tried: rt::Sig = rt::Sig { name: "things_tried", params: &["text", "norm"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_ENDS_THE_ATTEMPT, rt::b(B::frozenset, &[rt::split(rt::k(K + 11))?], &[])?);
    rt::gset(n::G_STARTS_A_CLAUSE, rt::b(B::frozenset, &[rt::split(rt::k(K + 12))?], &[])?);
    rt::gset(n::G_NOT_A_CLAUSE_AFTER_AND, rt::b(B::frozenset, &[rt::split(rt::k(K + 13))?], &[])?);
    rt::gset(n::G_NOT_A_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 14))?], &[])?);
    rt::gset(n::G_REPORT_SUBJECTS, rt::b(B::frozenset, &[rt::split(rt::k(K + 15 /* i we ive i've weve we've id wed */))?], &[])?);
    rt::gset(n::G_LOOK_BACK, V::Int(4));
    rt::gset(n::G__tokens, rt::def(&SIG__tokens, vec![], self::_tokens));
    rt::gset(n::G__a_report, rt::def(&SIG__a_report, vec![], self::_a_report));
    rt::gset(n::G_ONE_MORE, rt::b(B::frozenset, &[rt::split(rt::k(K + 16 /* \nanother one more again instead\n */))?], &[])?);
    rt::gset(n::G_HANDS_OVER, rt::b(B::frozenset, &[rt::split(rt::k(K + 17))?], &[])?);
    rt::gset(n::G_STARTS_A_QUESTION, rt::b(B::frozenset, &[rt::split(rt::k(K + 18))?], &[])?);
    rt::gset(n::G__where_the_attempt_ends, rt::def(&SIG__where_the_attempt_ends, vec![], self::_where_the_attempt_ends));
    rt::gset(n::G_the_things_they_tried, rt::def(&SIG_the_things_they_tried, vec![], self::the_things_they_tried));
    rt::gset(n::G_the_rest_after_the_try, rt::def(&SIG_the_rest_after_the_try, vec![], self::the_rest_after_the_try));
    rt::gset(n::G_asks_for_one_more, rt::def(&SIG_asks_for_one_more, vec![], self::asks_for_one_more));
    rt::gset(n::G_MOST_WORDS, V::Int(24));
    rt::gset(n::G_things_tried, rt::def(&SIG_things_tried, vec![V::Undef, V::None], self::things_tried));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
