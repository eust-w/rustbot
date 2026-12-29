//! Generated from `bot/memory/lineback.py` by tools/py2rs.py.
//!
//! A detail the person gave earlier, found again from the words of the ask that wants it back.
//!
//! Late in a chat people ask for a thing they said themselves:
//!
//!     its on the outside of the knee, just under the bone      (turn 2)
//!     ...
//!     and which knee was it                                   -> "You said: it's on the outside
//!                                                                of the knee, just under the bone"
//!
//! `bot/memory/recall.py` reads the asks whose subject is a fact the store keeps (a name, a job, a
//! budget), and the store says that fact back. Every other detail - which side a knee is on, what
//! subject they are revising, the shift pattern they work - is in no fact key, so those asks were
//! left to the entries and answered with a card about something else or with a search hedge.
//!
//! This reads them instead, without filing anything: the person's own lines are in
//! `memory["turns"]`, so the ask's content words are matched against what they typed, and the line
//! that carries them is said back. It is deliberately narrow:
//!
//! * the line has to be a recall ask as people phrase it ("what subject did i say i was revising",
//!   "which knee was it", "what was my deposit target again", "remind me what i was going to ask
//!   for"), so a knowledge question ("which knee supports the body") is never this module's;
//! * a line that is itself a recall ask is never the answer - "what did i say about the days we
//!   have" is answered from the days, not from an earlier "remind me how many days we have";
//! * one content word of three letters or more has to be shared, and the words the ask is made of
//!   ("what", "did", "say", "again") are not content, so "what did i say" on its own finds nothing
//!   and the line goes to whoever answered it before.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 332;
const K: u32 = 58924;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 26563;
    pub const G_kinds: u32 = 26564;
    pub const G__KIND_WORDS: u32 = 26565;
    pub const G__A_KIND: u32 = 26566;
    pub const G__A_KIND_FOR_WORD: u32 = 26567;
    pub const G_ASKS_BACK: u32 = 26568;
    pub const G__AN_ATTRIBUTE: u32 = 26569;
    pub const G__THE_ASK: u32 = 26570;
    pub const G__VAGUE: u32 = 26571;
    pub const G__NOT_A_DETAIL: u32 = 26572;
    pub const G__SHORT_WORD: u32 = 26573;
    pub const G__QUESTION: u32 = 26574;
    pub const G__INTENTION: u32 = 26575;
    pub const G_flat: u32 = 26576;
    pub const G__words: u32 = 26577;
    pub const G__stem: u32 = 26578;
    pub const G_about: u32 = 26579;
    pub const G_ASKS_BACK_A_KIND: u32 = 26580;
    pub const G__A_TELLING: u32 = 26581;
    pub const G__A_PAST_ACT: u32 = 26582;
    pub const G__a_kind_named: u32 = 26583;
    pub const G_is_a_recall_ask: u32 = 26584;
    pub const G__the_last_reply: u32 = 26585;
    pub const G_the_lines: u32 = 26586;
    pub const G__the_best_line: u32 = 26587;
    pub const G_about_any: u32 = 26588;
    pub const G__A_MY_VALUE: u32 = 26589;
    pub const G__A_VALUE_START: u32 = 26590;
    pub const G__A_VALUE_VERB: u32 = 26591;
    pub const G__A_THE_CALENDAR: u32 = 26592;
    pub const G__A_SAID_AGAIN: u32 = 26593;
    pub const G__the_kind_asked: u32 = 26594;
    pub const G__a_value_of_the_kind: u32 = 26595;
    pub const G__the_value: u32 = 26596;
    pub const G__carried: u32 = 26597;
    pub const G__the_value_of_the_kind: u32 = 26598;
    pub const G__A_FIGURE: u32 = 26599;
    pub const G__AN_AMOUNT_ASKED: u32 = 26600;
    pub const G__the_figure_for_a_thing: u32 = 26601;
    pub const G__the_line_itself: u32 = 26602;
    pub const G__MEMORY_READERS: u32 = 26603;
    pub const G__the_kind_they_gave: u32 = 26604;
    pub const G_the_kind_they_gave: u32 = 26605;
    pub const G_an_earlier_turn: u32 = 26606;
    pub const G_reply_for: u32 = 26607;
}


/// The line as typed, with the spacing evened out.
pub fn flat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?);
}
static SIG_flat: rt::Sig = rt::Sig { name: "flat", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn _words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::list({ let mut l2: Vec<V> = Vec::new();
    for x3 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 2 /* [a-z']+ */).clone(), rt::lower(&self::flat(&[v_text.clone()])?)?], &[])?)? {
    let v_word = x3;
    l2.push(rt::method(&v_word, "strip", &[rt::k(K + 3 /* ' */).clone()], &[])?);
    }
l2 }));
}
static SIG__words: rt::Sig = rt::Sig { name: "_words", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// A crude shared stem, so "revising" answers "revise" and "shifts" answers "shift".
pub fn _stem(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_suffix = V::Undef;
    'l5: for x4 in rt::iter(rt::k(K + 4))? {
        v_suffix = x4;
        if (rt::gt(&V::int(rt::len(&v_word)?), &rt::add(&V::int(rt::len(&v_suffix)?), &rt::g(n::G__SHORT_WORD))?)? && rt::truthy(&rt::method(&v_word, "endswith", &[v_suffix.clone()], &[])?)) {
            return Ok(rt::slice(&v_word, &V::None, &rt::neg(&V::int(rt::len(&v_suffix)?))?, &V::None)?);
        }
    }
    return Ok(v_word.clone());
}
static SIG__stem: rt::Sig = rt::Sig { name: "_stem", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The content words of a recall ask, as stems: what the line wants said back.
pub fn about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::set({ let mut t6 = rt::Set::default();
    for x7 in rt::iter(&self::_words(&[v_text.clone()])?)? {
    let v_word = x7;
    if !(!rt::contains(&rt::g(n::G__THE_ASK), &v_word)? && !rt::contains(&rt::g(n::G__VAGUE), &v_word)?) { continue; }
    let y6 = self::_stem(&[v_word.clone()])?;
    rt::set_put(&mut t6, y6)?;
    }
t6 }));
}
static SIG_about: rt::Sig = rt::Sig { name: "about", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The first attribute word the line names, or None.
pub fn _a_kind_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_word = V::Undef;
    'l9: for x8 in rt::iter(&self::_words(&[v_text.clone()])?)? {
        v_word = x8;
        if rt::contains(&rt::g(n::G__A_KIND_FOR_WORD), &v_word)? {
            return Ok(v_word.clone());
        }
    }
    return Ok(V::None);
}
static SIG__a_kind_named: rt::Sig = rt::Sig { name: "_a_kind_named", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether the line asks for something said earlier in this chat.
///
/// One check for every memory-based reply. The shapes that name what they want said back
/// (`what did i say about the boiler`), the shapes that name the attribute and say `again`
/// (`what size again`, `the size i said`), and the attribute named with the person's own past act
/// (`what size did i get`, `how much did i pay`) are all this one question.
pub fn is_a_recall_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_flat_text = V::Undef;
    let mut v_named = V::Undef;
    v_flat_text = self::flat(&[v_text.clone()])?;
    if rt::truthy(&rt::method(&rt::g(n::G_ASKS_BACK), "search", &[v_flat_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    v_named = rt::method(&rt::g(n::G_ASKS_BACK_A_KIND), "search", &[v_flat_text.clone()], &[])?;
    if (rt::truthy(&v_named) && !rt::truthy(&rt::method(&rt::g(n::G__A_TELLING), "match", &[rt::slice(&v_flat_text, &rt::method(&v_named, "end", &[], &[])?, &V::None, &V::None)?], &[])?)) {
        return Ok(V::Bool(true));
    }
    if !rt::truthy(&rt::method(&rt::g(n::G__A_PAST_ACT), "search", &[v_flat_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&self::_a_kind_named(&[v_flat_text.clone()])?) || rt::truthy(&rt::b(B::re_search, &[rt::k(K + 5 /* \\bhow\\s+much\\b */).clone(), v_flat_text.clone()], &[])?))));
}
static SIG_is_a_recall_ask: rt::Sig = rt::Sig { name: "is_a_recall_ask", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The bot's own last line, in the same shape as the person's lines.
pub fn _the_last_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 6 /* turns */))? } else { V::None };
    'l11: for x10 in rt::iter(&rt::b(B::reversed, &[if rt::isa(&v_turns, &[B::list]) { v_turns.clone() } else { rt::k(K + 7).clone() }], &[])?)? {
        v_turn = x10;
        if (rt::isa(&v_turn, &[B::dict]) && rt::truthy(&self::flat(&[rt::get(&v_turn, rt::k(K + 8 /* bot */))?])?)) {
            return Ok(self::flat(&[rt::get(&v_turn, rt::k(K + 8 /* bot */))?])?);
        }
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__the_last_reply: rt::Sig = rt::Sig { name: "_the_last_reply", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The person's own lines this chat, oldest first, without the line being answered.
pub fn the_lines(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    v_said = V::list(vec![]);
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 6 /* turns */))? } else { V::None };
    'l13: for x12 in rt::iter(&if rt::isa(&v_turns, &[B::list]) { v_turns.clone() } else { rt::k(K + 7).clone() })? {
        v_turn = x12;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l13;
        }
        v_line = self::flat(&[rt::get(&v_turn, rt::k(K + 9 /* user */))?])?;
        if rt::truthy(&v_line) {
            let _ = rt::method(&v_said, "append", &[v_line.clone()], &[])?;
        }
    }
    return Ok(v_said.clone());
}
static SIG_the_lines: rt::Sig = rt::Sig { name: "the_lines", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The earlier line that carries most of what the ask is about, or None.
pub fn _the_best_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_wanted = a[0].clone();
    let mut v_lines = a[1].clone();
    let mut v_questions = a[2].clone();
    let mut v_best = V::Undef;
    let mut v_place = V::Undef;
    let mut v_line = V::Undef;
    let mut v_shared = V::Undef;
    let mut v_longest = V::Undef;
    let mut v_score = V::Undef;
    v_best = V::None;
    'l15: for x14 in rt::iter(&rt::b(B::enumerate, &[v_lines.clone()], &[])?)? {
        let w16 = x14;
        let u16 = rt::unpack(&w16, 2)?;
        v_place = u16[0].clone();
        v_line = u16[1].clone();
        if rt::truthy(&self::is_a_recall_ask(&[v_line.clone()])?) {
            continue 'l15;
        }
        if (rt::truthy(&rt::method(&rt::g(n::G__QUESTION), "search", &[v_line.clone()], &[])?) && !rt::truthy(&v_questions)) {
            continue 'l15;
        }
        v_shared = rt::bit_and(&v_wanted, &self::about_any(&[v_line.clone()])?)?;
        if !rt::truthy(&v_shared) {
            continue 'l15;
        }
        v_longest = rt::b(B::max, &[rt::generator({ let mut l17: Vec<V> = Vec::new();
        for x18 in rt::iter(&v_shared)? {
        let v_word = x18;
        l17.push(V::int(rt::len(&v_word)?));
        }
l17 })], &[])?;
        if rt::lt(&v_longest, &rt::g(n::G__SHORT_WORD))? {
            continue 'l15;
        }
        v_score = V::tuple(vec![V::int(rt::len(&v_shared)?), v_longest.clone(), v_place.clone()]);
        if (rt::is_none(&v_best) || rt::gt(&v_score, &rt::index(&v_best, &V::Int(0))?)?) {
            v_best = V::tuple(vec![v_score.clone(), v_line.clone()]);
        }
    }
    return Ok(if rt::truthy(&v_best) { rt::index(&v_best, &V::Int(1))? } else { V::None });
}
static SIG__the_best_line: rt::Sig = rt::Sig { name: "_the_best_line", params: &["wanted", "lines", "questions"], positional: 3, vararg: false, kwarg: false };

/// Every stem the line carries, content word or not: what it can be found by.
pub fn about_any(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::set({ let mut t19 = rt::Set::default();
    for x20 in rt::iter(&self::_words(&[v_text.clone()])?)? {
    let v_word = x20;
    if !(!rt::contains(&rt::g(n::G__THE_ASK), &v_word)? && rt::ge(&V::int(rt::len(&v_word)?), &rt::g(n::G__SHORT_WORD))?) { continue; }
    let y19 = self::_stem(&[v_word.clone()])?;
    rt::set_put(&mut t19, y19)?;
    }
t19 }));
}
static SIG_about_any: rt::Sig = rt::Sig { name: "about_any", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The kind of value the ask is about, when the ask is about the attribute and nothing else.
pub fn _the_kind_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_words = V::Undef;
    if (rt::truthy(&rt::method(&rt::g(n::G__A_THE_CALENDAR), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__A_SAID_AGAIN), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_words = V::set({ let mut t21 = rt::Set::default();
    for x22 in rt::iter(&self::_words(&[v_said.clone()])?)? {
    let v_word = x22;
    if !rt::contains(&rt::g(n::G__A_KIND_FOR_WORD), &v_word)? { continue; }
    let y21 = v_word.clone();
    rt::set_put(&mut t21, y21)?;
    }
t21 });
    if !rt::truthy(&v_words) {
        if (!rt::truthy(&rt::b(B::re_search, &[rt::k(K + 5 /* \\bhow\\s+much\\b */).clone(), v_said.clone()], &[])?) || rt::truthy(&self::about(&[v_said.clone()])?)) {
            return Ok(V::None);
        }
        return Ok(rt::k(K + 10 /* price */).clone());
    }
    if rt::truthy(&rt::sub(&self::about(&[v_said.clone()])?, &V::set({ let mut t23 = rt::Set::default();
    for x24 in rt::iter(&v_words)? {
    let v_word = x24;
    let y23 = self::_stem(&[v_word.clone()])?;
    rt::set_put(&mut t23, y23)?;
    }
t23 }))?) {
        return Ok(V::None);
    }
    return Ok(rt::index(&rt::g(n::G__A_KIND_FOR_WORD), &rt::index(&rt::b(B::sorted, &[v_words.clone()], &[])?, &V::Int(0))?)?);
}
static SIG__the_kind_asked: rt::Sig = rt::Sig { name: "_the_kind_asked", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The last value of that kind the person gave, said back, or None when they gave none.
pub fn _a_value_of_the_kind(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_kind = a[0].clone();
    let mut v_lines = a[1].clone();
    let mut v_pattern = V::Undef;
    let mut v_line = V::Undef;
    let mut v_match = V::Undef;
    let mut v_groups = V::Undef;
    let mut v_value = V::Undef;
    v_pattern = rt::get(&rt::g(n::G__A_KIND), &v_kind)?;
    if !rt::truthy(&v_pattern) {
        return Ok(V::None);
    }
    'l26: for x25 in rt::iter(&rt::b(B::reversed, &[v_lines.clone()], &[])?)? {
        v_line = x25;
        v_match = rt::method(&v_pattern, "search", &[self::flat(&[v_line.clone()])?], &[])?;
        if !rt::truthy(&v_match) {
            continue 'l26;
        }
        v_groups = V::list({ let mut l27: Vec<V> = Vec::new();
        for x28 in rt::iter(&rt::method(&v_match, "groups", &[], &[])?)? {
        let v_group = x28;
        if !rt::truthy(&v_group) { continue; }
        l27.push(v_group.clone());
        }
l27 });
        v_value = rt::method(&if rt::truthy(&v_groups) { rt::index(&v_groups, &V::Int(0))? } else { rt::method(&v_match, "group", &[V::Int(0)], &[])? }, "strip", &[rt::k(K + 11 /*  .,; */).clone()], &[])?;
        v_value = rt::method(&rt::method(&rt::g(n::G__A_VALUE_VERB), "sub", &[rt::k(K + 1 /*  */).clone(), v_value.clone()], &[])?, "strip", &[rt::k(K + 11 /*  .,; */).clone()], &[])?;
        if (rt::truthy(&rt::b(B::re_search, &[rt::k(K + 12 /* [a-z0-9] */).clone(), v_value.clone()], &[])?) && rt::le(&V::int(rt::len(&rt::split(&v_value)?)?), &V::Int(4))?) {
            return Ok(v_value.clone());
        }
    }
    return Ok(V::None);
}
static SIG__a_value_of_the_kind: rt::Sig = rt::Sig { name: "_a_value_of_the_kind", params: &["kind", "lines"], positional: 2, vararg: false, kwarg: false };

/// The value of a "my <thing> is <value>" line, or None when the line is not that shape.
pub fn _the_value(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_value = V::Undef;
    v_match = rt::method(&rt::g(n::G__A_MY_VALUE), "search", &[self::flat(&[v_line.clone()])?], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_value = rt::strip(&rt::method(&v_match, "group", &[rt::k(K + 13 /* value */).clone()], &[])?)?;
    if (!rt::truthy(&rt::b(B::re_search, &[rt::k(K + 12 /* [a-z0-9] */).clone(), v_value.clone()], &[])?) || rt::gt(&V::int(rt::len(&rt::split(&v_value)?)?), &V::Int(6))?) {
        return Ok(V::None);
    }
    return Ok(if rt::truthy(&rt::method(&rt::g(n::G__A_VALUE_START), "match", &[v_value.clone()], &[])?) { v_value.clone() } else { V::None });
}
static SIG__the_value: rt::Sig = rt::Sig { name: "_the_value", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The sentence of the line that carries what the ask is about, for a long line.
pub fn _carried(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_wanted = a[1].clone();
    let mut v_parts = V::Undef;
    let mut v_holding = V::Undef;
    if rt::le(&V::int(rt::len(&v_line)?), &V::Int(120))? {
        return Ok(v_line.clone());
    }
    v_parts = rt::b(B::re_split, &[rt::k(K + 14 /* (?<=[.!?;])\\s+|,\\s+(?=and\\b|but\\b) */).clone(), v_line.clone()], &[])?;
    v_holding = V::list({ let mut l29: Vec<V> = Vec::new();
    for x30 in rt::iter(&v_parts)? {
    let v_part = x30;
    if !rt::meets(&v_wanted, &self::about_any(&[v_part.clone()])?)? { continue; }
    l29.push(v_part.clone());
    }
l29 });
    return Ok(if rt::truthy(&v_holding) { rt::method(&rt::index(&v_holding, &V::Int(0))?, "strip", &[rt::k(K + 15 /*  ,.; */).clone()], &[])? } else { v_line.clone() });
}
static SIG__carried: rt::Sig = rt::Sig { name: "_carried", params: &["line", "wanted"], positional: 2, vararg: false, kwarg: false };

/// The value of the attribute the ask names, when the ask names the attribute and nothing else.
///
/// This is the reader that needs no word in common with the line: "what size did i say" and the
/// earlier "my coat came in a medium" share nothing, and the answer is still medium.
pub fn _the_value_of_the_kind(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_lines = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_kind = V::Undef;
    let mut v_value = V::Undef;
    v_kind = self::_the_kind_asked(&[v_said.clone()])?;
    if !rt::truthy(&v_kind) {
        return Ok(V::None);
    }
    v_value = self::_a_value_of_the_kind(&[v_kind.clone(), v_lines.clone()])?;
    return Ok(if rt::truthy(&v_value) { rt::add(&rt::add(rt::k(K + 16 /* You said  */), &v_value)?, rt::k(K + 17 /* . */))? } else { V::None });
}
static SIG__the_value_of_the_kind: rt::Sig = rt::Sig { name: "_the_value_of_the_kind", params: &["said", "lines", "memory"], positional: 3, vararg: false, kwarg: false };

/// The figure they gave for the thing the ask names, when the ask is "how much <thing>".
///
/// "how much mince did i say i needed" has no kind of its own - mince is not a size or a time -
/// so the kind table cannot answer it, and the line itself is the wrong answer because the figure
/// is buried in it. The last line that carries the thing and a figure is the one they mean.
pub fn _the_figure_for_a_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_lines = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_wanted = V::Undef;
    let mut v_line = V::Undef;
    let mut v_found = V::Undef;
    if !rt::truthy(&rt::method(&rt::g(n::G__AN_AMOUNT_ASKED), "search", &[v_said.clone()], &[])?) {
        return Ok(V::None);
    }
    v_wanted = rt::sub(&self::about(&[v_said.clone()])?, &rt::g(n::G__VAGUE))?;
    if !rt::truthy(&v_wanted) {
        return Ok(V::None);
    }
    'l32: for x31 in rt::iter(&rt::b(B::reversed, &[v_lines.clone()], &[])?)? {
        v_line = x31;
        if !rt::meets(&v_wanted, &self::about_any(&[v_line.clone()])?)? {
            continue 'l32;
        }
        v_found = rt::method(&rt::g(n::G__A_FIGURE), "search", &[v_line.clone()], &[])?;
        if rt::truthy(&v_found) {
            return Ok(rt::add(&rt::add(rt::k(K + 16 /* You said  */), &rt::method(&rt::strip(&rt::method(&v_found, "group", &[V::Int(0)], &[])?)?, "rstrip", &[rt::k(K + 18 /*  ., */).clone()], &[])?)?, rt::k(K + 17 /* . */))?);
        }
    }
    return Ok(V::None);
}
static SIG__the_figure_for_a_thing: rt::Sig = rt::Sig { name: "_the_figure_for_a_thing", params: &["said", "lines", "memory"], positional: 3, vararg: false, kwarg: false };

/// The earlier line that carries what the ask is about, quoted back or said as its value.
///
/// A figure or a date is not a detail said back by quoting a line: "how old did i say she was"
/// would quote whichever line shared a word with it, so a kind of value with no reader of its own
/// is left to whoever answers for it.
pub fn _the_line_itself(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_lines = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_figure = V::Undef;
    let mut v_wanted = V::Undef;
    let mut v_line = V::Undef;
    let mut v_named = V::Undef;
    let mut v_answered = V::Undef;
    let mut v_value = V::Undef;
    v_figure = V::Bool(rt::truthy(&rt::method(&rt::g(n::G__NOT_A_DETAIL), "search", &[v_said.clone()], &[])?));
    if (rt::truthy(&v_figure) && !rt::truthy(&self::_the_kind_asked(&[v_said.clone()])?)) {
        return Ok(V::None);
    }
    v_wanted = self::about(&[v_said.clone()])?;
    if !rt::truthy(&v_wanted) {
        return Ok(V::None);
    }
    v_line = if rt::truthy(&v_figure) { V::None } else { self::_the_best_line(&[v_wanted.clone(), v_lines.clone(), V::Bool(rt::truthy(&rt::method(&rt::g(n::G__INTENTION), "search", &[v_said.clone()], &[])?))])? };
    if (rt::truthy(&v_figure) || !rt::truthy(&v_line)) {
        return Ok(V::None);
    }
    v_named = V::set({ let mut t33 = rt::Set::default();
    for x34 in rt::iter(&self::_words(&[v_said.clone()])?)? {
    let v_word = x34;
    if !rt::truthy(&rt::method(&rt::g(n::G__AN_ATTRIBUTE), "fullmatch", &[v_word.clone()], &[])?) { continue; }
    let y33 = self::_stem(&[v_word.clone()])?;
    rt::set_put(&mut t33, y33)?;
    }
t33 });
    if (rt::truthy(&v_named) && !rt::meets(&v_named, &self::about_any(&[v_line.clone()])?)?) {
        return Ok(V::None);
    }
    v_answered = self::about_any(&[self::_the_last_reply(&[v_memory.clone()])?])?;
    if rt::meets(&rt::bit_and(&v_wanted, &self::about_any(&[v_line.clone()])?)?, &v_answered)? {
        return Ok(V::None);
    }
    v_value = self::_the_value(&[v_line.clone()])?;
    if rt::truthy(&v_value) {
        return Ok(rt::add(&rt::add(rt::k(K + 16 /* You said  */), &rt::method(&v_value, "rstrip", &[rt::k(K + 19 /*  . */).clone()], &[])?)?, rt::k(K + 17 /* . */))?);
    }
    return Ok(rt::add(&rt::add(rt::k(K + 20 /* You said: \" */), &self::_carried(&[v_line.clone(), v_wanted.clone()])?)?, rt::k(K + 21 /* \" */))?);
}
static SIG__the_line_itself: rt::Sig = rt::Sig { name: "_the_line_itself", params: &["said", "lines", "memory"], positional: 3, vararg: false, kwarg: false };

/// The earlier line that holds the kind of detail this line asks for, said back.
///
/// The readers above are matched on the words an ask shares with their lines, and a whole family
/// of asks shares none: "and what make is the boiler" against "its a worcester bosch", "what
/// colour was it" against "its a dulux one, the blue tin". The ask names the kind of detail it
/// wants and the line gives it without the word. The table for that is `bot/memory/kinds.py`; the
/// line it finds is quoted in the voice the other readers use.
pub fn _the_kind_they_gave(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_lines = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_found = V::Undef;
    v_found = crate::memory::kinds::the_line_that_gives(&[v_said.clone(), v_lines.clone()])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    return Ok(rt::add(&rt::add(rt::k(K + 20 /* You said: \" */), &rt::index(&v_found, rt::k(K + 22 /* line */))?)?, rt::k(K + 21 /* \" */))?);
}
static SIG__the_kind_they_gave: rt::Sig = rt::Sig { name: "_the_kind_they_gave", params: &["said", "lines", "memory"], positional: 3, vararg: false, kwarg: false };

/// The earlier line of theirs that gives the kind of detail this line asks for, or None.
///
/// The reading behind `said_back`'s reply, for a caller that has to know whether the chat answers
/// the line before it lets something else answer it.
pub fn the_kind_they_gave(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    v_said = self::flat(&[v_text.clone()])?;
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__A_THE_CALENDAR), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__A_SAID_AGAIN), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    return Ok(crate::memory::kinds::the_line_that_gives(&[v_said.clone(), self::the_lines(&[v_memory.clone()])?])?);
}
static SIG_the_kind_they_gave: rt::Sig = rt::Sig { name: "the_kind_they_gave", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Is this line asking for something said earlier, and what was said?
///
/// Returns the reply that says it back, or None when the line is not asking that. Every
/// memory-based reply in the bot is meant to come through here, so "is there an earlier turn?"
/// is one check with one answer rather than a rule in each module.
pub fn an_earlier_turn(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_lines = V::Undef;
    let mut v_reader = V::Undef;
    let mut v_answer = V::Undef;
    v_said = self::flat(&[v_text.clone()])?;
    v_lines = self::the_lines(&[v_memory.clone()])?;
    if (rt::gt(&V::int(rt::len(&v_lines)?), &V::Int(1))? && rt::eq(&rt::index(&v_lines, &V::Int(-1))?, &v_said)) {
        v_lines = rt::slice(&v_lines, &V::None, &V::Int(-1), &V::None)?;
    }
    if !rt::truthy(&self::is_a_recall_ask(&[v_said.clone()])?) {
        return Ok(self::_the_kind_they_gave(&[v_said.clone(), v_lines.clone(), v_memory.clone()])?);
    }
    'l36: for x35 in rt::iter(&rt::g(n::G__MEMORY_READERS))? {
        v_reader = x35;
        v_answer = rt::call(&v_reader.clone(), &[v_said.clone(), v_lines.clone(), v_memory.clone()], &[])?;
        if rt::truthy(&v_answer) {
            return Ok(v_answer.clone());
        }
    }
    return Ok(self::_the_kind_they_gave(&[v_said.clone(), v_lines.clone(), v_memory.clone()])?);
}
static SIG_an_earlier_turn: rt::Sig = rt::Sig { name: "an_earlier_turn", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// What to say when the line asks again for something the person gave earlier, or None.
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    return Ok(self::an_earlier_turn(&[v_text.clone(), v_memory.clone()])?);
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_kinds, rt::import_from(crate::memory::ID, "kinds")?);
    rt::gset(n::G__KIND_WORDS, rt::k(K + 23).clone());
    rt::gset(n::G__A_KIND, { let mut d37 = rt::Dict::default();
rt::dict_put(&mut d37, rt::k(K + 24 /* size */).clone(), rt::pattern(rt::k(K + 25), &V::Int(2))?)?;
rt::dict_put(&mut d37, rt::k(K + 26 /* time */).clone(), rt::pattern(rt::k(K + 27), &V::Int(2))?)?;
rt::dict_put(&mut d37, rt::k(K + 28 /* day */).clone(), rt::pattern(&rt::rem(rt::k(K + 29 /* \\b(?:%s)\\b */), &rt::method(rt::k(K + 30 /* | */), "join", &[rt::k(K + 31).clone()], &[])?)?, &V::Int(2))?)?;
rt::dict_put(&mut d37, rt::k(K + 32 /* date */).clone(), rt::pattern(rt::k(K + 33), &V::Int(2))?)?;
rt::dict_put(&mut d37, rt::k(K + 10 /* price */).clone(), rt::pattern(rt::k(K + 34), &V::Int(2))?)?;
rt::dict_put(&mut d37, rt::k(K + 35 /* weight */).clone(), rt::pattern(rt::k(K + 36 /* \\b\\d+(?:\\.\\d+)?\\s?(?:kg|kilos?|stone|st|lbs?|pounds?)\\b */), &V::Int(2))?)?;
rt::dict_put(&mut d37, rt::k(K + 37 /* height */).clone(), rt::pattern(rt::k(K + 38 /* \\b\\d+(?:\\.\\d+)?\\s?(?:cm|ft|feet|foot|inches|in)\\b */), &V::Int(2))?)?;
rt::dict_put(&mut d37, rt::k(K + 39 /* dose */).clone(), rt::pattern(rt::k(K + 40 /* \\b\\d+(?:\\.\\d+)?\\s?(?:mg|ml|mcg|micrograms?|g)\\b */), &V::Int(2))?)?;
V::dict(d37) });
    rt::gset(n::G__A_KIND_FOR_WORD, rt::k(K + 41).clone());
    rt::gset(n::G_ASKS_BACK, rt::pattern(rt::k(K + 42), &V::Int(2))?);
    rt::gset(n::G__AN_ATTRIBUTE, rt::pattern(rt::k(K + 43), &V::Int(2))?);
    rt::gset(n::G__THE_ASK, rt::b(B::frozenset, &[rt::split(rt::k(K + 44))?], &[])?);
    rt::gset(n::G__VAGUE, rt::b(B::frozenset, &[rt::split(rt::k(K + 45))?], &[])?);
    rt::gset(n::G__NOT_A_DETAIL, rt::pattern(rt::k(K + 46), &V::Int(2))?);
    rt::gset(n::G__SHORT_WORD, V::Int(3));
    rt::gset(n::G__QUESTION, rt::pattern(rt::k(K + 47), &V::Int(2))?);
    rt::gset(n::G__INTENTION, rt::pattern(rt::k(K + 48), &V::Int(2))?);
    rt::gset(n::G_flat, rt::def(&SIG_flat, vec![], self::flat));
    rt::gset(n::G__words, rt::def(&SIG__words, vec![], self::_words));
    rt::gset(n::G__stem, rt::def(&SIG__stem, vec![], self::_stem));
    rt::gset(n::G_about, rt::def(&SIG_about, vec![], self::about));
    rt::gset(n::G_ASKS_BACK_A_KIND, rt::pattern(&rt::rem(rt::k(K + 49), &{ let mut d38 = rt::Dict::default();
rt::dict_put(&mut d38, rt::k(K + 50 /* kind */).clone(), rt::method(rt::k(K + 30 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G__A_KIND_FOR_WORD, "_A_KIND_FOR_WORD")?], &[])?], &[])?)?;
V::dict(d38) })?, &V::Int(2))?);
    rt::gset(n::G__A_TELLING, rt::pattern(rt::k(K + 51), &V::Int(2))?);
    rt::gset(n::G__A_PAST_ACT, rt::pattern(rt::k(K + 52 /* \\b(?:did|have)\\s+(?:i|we)\\b */), &V::Int(2))?);
    rt::gset(n::G__a_kind_named, rt::def(&SIG__a_kind_named, vec![], self::_a_kind_named));
    rt::gset(n::G_is_a_recall_ask, rt::def(&SIG_is_a_recall_ask, vec![], self::is_a_recall_ask));
    rt::gset(n::G__the_last_reply, rt::def(&SIG__the_last_reply, vec![], self::_the_last_reply));
    rt::gset(n::G_the_lines, rt::def(&SIG_the_lines, vec![], self::the_lines));
    rt::gset(n::G__the_best_line, rt::def(&SIG__the_best_line, vec![V::Undef, V::Undef, V::Bool(false)], self::_the_best_line));
    rt::gset(n::G_about_any, rt::def(&SIG_about_any, vec![], self::about_any));
    rt::gset(n::G__A_MY_VALUE, rt::pattern(rt::k(K + 53), &V::Int(2))?);
    rt::gset(n::G__A_VALUE_START, rt::pattern(rt::k(K + 54 /* ^(?:[0-9]|a\\b|an\\b|the\\b|on\\b|in\\b|at\\b|for\\b|about\\b) */), &V::Int(2))?);
    rt::gset(n::G__A_VALUE_VERB, rt::pattern(rt::k(K + 55), &V::Int(2))?);
    rt::gset(n::G__A_THE_CALENDAR, rt::pattern(rt::k(K + 56 /* ^\\W*(?:what|which)\\s+(?:day|date|time)\\s+is\\s+it\\s*\\??$ */), &V::Int(2))?);
    rt::gset(n::G__A_SAID_AGAIN, rt::pattern(rt::k(K + 57), &V::Int(2))?);
    rt::gset(n::G__the_kind_asked, rt::def(&SIG__the_kind_asked, vec![], self::_the_kind_asked));
    rt::gset(n::G__a_value_of_the_kind, rt::def(&SIG__a_value_of_the_kind, vec![], self::_a_value_of_the_kind));
    rt::gset(n::G__the_value, rt::def(&SIG__the_value, vec![], self::_the_value));
    rt::gset(n::G__carried, rt::def(&SIG__carried, vec![], self::_carried));
    rt::gset(n::G__the_value_of_the_kind, rt::def(&SIG__the_value_of_the_kind, vec![], self::_the_value_of_the_kind));
    rt::gset(n::G__A_FIGURE, rt::pattern(rt::k(K + 58), &V::Int(2))?);
    rt::gset(n::G__AN_AMOUNT_ASKED, rt::pattern(rt::k(K + 59 /* \\bhow\\s+(?:much|many)\\b */), &V::Int(2))?);
    rt::gset(n::G__the_figure_for_a_thing, rt::def(&SIG__the_figure_for_a_thing, vec![], self::_the_figure_for_a_thing));
    rt::gset(n::G__the_line_itself, rt::def(&SIG__the_line_itself, vec![], self::_the_line_itself));
    rt::gset(n::G__MEMORY_READERS, V::tuple(vec![rt::g(n::G__the_value_of_the_kind), rt::g(n::G__the_figure_for_a_thing), rt::g(n::G__the_line_itself)]));
    rt::gset(n::G__the_kind_they_gave, rt::def(&SIG__the_kind_they_gave, vec![], self::_the_kind_they_gave));
    rt::gset(n::G_the_kind_they_gave, rt::def(&SIG_the_kind_they_gave, vec![], self::the_kind_they_gave));
    rt::gset(n::G_an_earlier_turn, rt::def(&SIG_an_earlier_turn, vec![], self::an_earlier_turn));
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![], self::reply_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
