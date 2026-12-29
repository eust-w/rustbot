//! Generated from `bot/modules/what_they_said.py` by tools/py2rs.py.
//!
//! What somebody else said is a thing the person told the bot, and the chat says it back.
//!
//!     we got quoted 400 for the fence
//!     what did they quote me                    before  I'm not sure about that one, sorry - a
//!                                                       quick search online will get you an answer
//!                                               now     You said 400.
//!
//!     i told the garage about the noise and they said bring it in tuesday
//!     what did the garage say                   before  a card about getting the price in writing
//!                                               now     You said bring it in tuesday.
//!
//!     i need a new boiler, british gas said 3 grand
//!     what did they say it would cost           before  the whole boiler card
//!                                               now     You said 3 grand.
//!
//! The person is not asking about the world in any of these. They are asking for something they said
//! earlier in this chat, and the reply is in the chat: the line where somebody else was quoted, and,
//! when the ask names a figure, the figure out of that line.
//!
//! `bot/memory/lineback.py` answers the recall asks that are about the person's own facts ("what did
//! i say my budget was"). This module is the same reading one step out - what a builder, a garage, a
//! vet or a child said - and it is here rather than in that module because the ask names no fact of
//! the person's own to look up: what it needs is the last line where the person quoted somebody.
//!
//! The two things that were missing everywhere, and are the whole of the change:
//!
//! - **A pronoun is not a detail.** Read as content, "they" in "what did they quote me" was the one
//!   word the ask had to share with a line, so it matched nothing and the turn went to a search
//!   hedge. The people words and the modals ("would", "could", "will", ...) are scaffolding in these
//!   asks in the same way "i" and "my" are, and come off before anything is matched.
//! - **A quote is a price.** "what did they quote me" names the kind of answer it wants - a figure -
//!   in the words people use for a builder's figure, so the figure is said back rather than the whole
//!   line.
//!
//! It answers only these asks and passes on everything else: a line with no earlier turn behind it,
//! a line that names no speaker and no kind of answer, and a chat where the last thing said was a
//! question rather than somebody being quoted all keep the turn they had.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 508;
const K: u32 = 73365;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 39086;
    pub const G_lineback: u32 = 39087;
    pub const G_PRIORITY: u32 = 39088;
    pub const G__A_THIRD_PARTY_ASK: u32 = 39089;
    pub const G__NOT_A_DETAIL: u32 = 39090;
    pub const G__A_KIND: u32 = 39091;
    pub const G__SOMEBODY_SPOKE: u32 = 39092;
    pub const G__A_FIGURE: u32 = 39093;
    pub const G__QUESTION: u32 = 39094;
    pub const G__REPORTING_VERB: u32 = 39095;
    pub const G__THE_PERSON: u32 = 39096;
    pub const G__A_MONEY: u32 = 39097;
    pub const G__A_UNIT_AFTER: u32 = 39098;
    pub const G__details: u32 = 39099;
    pub const G__the_kind_of_answer: u32 = 39100;
    pub const G__the_last_somebody_spoke: u32 = 39101;
    pub const G__the_reported_clause: u32 = 39102;
    pub const G__the_figure_the_line_gave: u32 = 39103;
    pub const G_respond: u32 = 39104;
}


/// The content words of a line, as flat words: what it says that is not scaffolding.
pub fn _details(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::set({ let mut t1 = rt::Set::default();
    for x2 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o3 = v_text.clone(); if rt::truthy(&o3) { o3 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)? {
    let v_word = x2;
    if !(!rt::contains(&rt::g(n::G__NOT_A_DETAIL), &rt::method(&v_word, "strip", &[rt::k(K + 2 /* ' */).clone()], &[])?)? && rt::gt(&V::int(rt::len(&rt::method(&v_word, "strip", &[rt::k(K + 2 /* ' */).clone()], &[])?)?), &V::Int(1))?) { continue; }
    let y1 = rt::method(&v_word, "strip", &[rt::k(K + 2 /* ' */).clone()], &[])?;
    rt::set_put(&mut t1, y1)?;
    }
t1 }));
}
static SIG__details: rt::Sig = rt::Sig { name: "_details", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The kind of answer the ask names - "figure" for a price - or "" when it names none.
pub fn _the_kind_of_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_word = V::Undef;
    let mut v_kind = V::Undef;
    'l6: for x4 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o5 = v_said.clone(); if rt::truthy(&o5) { o5 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)? {
        v_word = x4;
        v_kind = rt::get(&rt::g(n::G__A_KIND), &rt::method(&v_word, "strip", &[rt::k(K + 2 /* ' */).clone()], &[])?)?;
        if rt::truthy(&v_kind) {
            return Ok(v_kind.clone());
        }
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__the_kind_of_answer: rt::Sig = rt::Sig { name: "_the_kind_of_answer", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The last earlier line where the person quoted somebody, or None.
pub fn _the_last_somebody_spoke(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_wanted = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_line = V::Undef;
    v_wanted = self::_details(&[v_said.clone()])?;
    v_kind = self::_the_kind_of_answer(&[v_said.clone()])?;
    'l8: for x7 in rt::iter(&rt::b(B::reversed, &[crate::memory::lineback::the_lines(&[v_memory.clone()])?], &[])?)? {
        v_line = x7;
        if (rt::truthy(&rt::method(&rt::g(n::G__QUESTION), "search", &[v_line.clone()], &[])?) || rt::truthy(&crate::memory::lineback::is_a_recall_ask(&[v_line.clone()])?)) {
            continue 'l8;
        }
        if !rt::truthy(&rt::method(&rt::g(n::G__SOMEBODY_SPOKE), "search", &[v_line.clone()], &[])?) {
            continue 'l8;
        }
        if (rt::truthy(&v_kind) || !rt::truthy(&v_wanted) || rt::meets(&v_wanted, &self::_details(&[v_line.clone()])?)?) {
            return Ok(v_line.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_last_somebody_spoke: rt::Sig = rt::Sig { name: "_the_last_somebody_spoke", params: &["said", "memory"], positional: 2, vararg: false, kwarg: false };

/// What somebody else said, when the line hands it on in a clause, or "".
///
/// Only a verb whose subject is somebody other than the person reports somebody else's words:
/// "i told my boss i was quitting" and "i asked for a raise and got told no" say what the person
/// did, not what the boss said, and the clause after them is the person's own line.
pub fn _the_reported_clause(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_clause = V::Undef;
    let mut v_match = V::Undef;
    let mut v_who = V::Undef;
    let mut v_words = V::Undef;
    v_clause = rt::k(K + 1 /*  */).clone();
    'l10: for x9 in rt::iter(&rt::method(&rt::g(n::G__REPORTING_VERB), "finditer", &[v_line.clone()], &[])?)? {
        v_match = x9;
        v_who = rt::method(&rt::index(&rt::split(&rt::method(&v_match, "group", &[rt::k(K + 3 /* who */).clone()], &[])?)?, &V::Int(-1))?, "strip", &[rt::k(K + 4 /* ', */).clone()], &[])?;
        if rt::contains(&rt::g(n::G__THE_PERSON), &v_who)? {
            continue 'l10;
        }
        v_clause = rt::strip(&rt::method(&v_match, "group", &[V::Int(2)], &[])?)?;
    }
    v_clause = rt::method(&v_clause, "rstrip", &[rt::k(K + 5 /*  .!?, */).clone()], &[])?;
    v_clause = rt::b(B::re_sub, &[rt::k(K + 6 /* ^(?:for|to|about|of|at)\\s+(?=(?:£|\\$|€)?\\s?\\d) */).clone(), rt::k(K + 1 /*  */).clone(), v_clause.clone()], &[("flags", V::Int(2))])?;
    v_words = rt::split(&v_clause)?;
    if (!rt::truthy(&v_words) || rt::gt(&V::int(rt::len(&v_words)?), &V::Int(14))?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__QUESTION), "search", &[v_clause.clone()], &[])?) || !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 7 /* [a-z0-9] */).clone(), v_clause.clone(), V::Int(2)], &[])?)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    return Ok(v_clause.clone());
}
static SIG__the_reported_clause: rt::Sig = rt::Sig { name: "_the_reported_clause", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The figure in the line that answers an ask for a price, or "".
///
/// A bare number is a price only when it is the only figure in the line: "we got quoted 400 for
/// the fence" is one, and "the car is 3 years old and they said bring it in tuesday" is an age.
/// Where the ask names a price and the line holds more than one figure, the money one is the
/// answer, and a line with two of them says nothing for certain.
pub fn _the_figure_the_line_gave(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_figures = V::Undef;
    let mut v_money = V::Undef;
    v_figures = V::list({ let mut l11: Vec<V> = Vec::new();
    for x12 in rt::iter(&rt::method(&rt::g(n::G__A_FIGURE), "finditer", &[v_line.clone()], &[])?)? {
    let v_found = x12;
    if !!rt::truthy(&rt::method(&rt::g(n::G__A_UNIT_AFTER), "match", &[rt::slice(&v_line, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?], &[])?) { continue; }
    l11.push(v_found.clone());
    }
l11 });
    v_money = V::list({ let mut l13: Vec<V> = Vec::new();
    for x14 in rt::iter(&v_figures)? {
    let v_found = x14;
    if !rt::truthy(&rt::method(&rt::g(n::G__A_MONEY), "search", &[rt::method(&v_found, "group", &[V::Int(0)], &[])?], &[])?) { continue; }
    l13.push(v_found.clone());
    }
l13 });
    if rt::eq(&V::int(rt::len(&v_money)?), &V::Int(1)) {
        return Ok(rt::strip(&rt::method(&rt::index(&v_money, &V::Int(0))?, "group", &[V::Int(0)], &[])?)?);
    }
    if (!rt::truthy(&v_money) && rt::eq(&V::int(rt::len(&v_figures)?), &V::Int(1))) {
        return Ok(rt::strip(&rt::method(&rt::index(&v_figures, &V::Int(0))?, "group", &[V::Int(0)], &[])?)?);
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__the_figure_the_line_gave: rt::Sig = rt::Sig { name: "_the_figure_the_line_gave", params: &["line"], positional: 1, vararg: false, kwarg: false };

pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_line = V::Undef;
    let mut v_figure = V::Undef;
    let mut v_clause = V::Undef;
    v_said = crate::memory::lineback::flat(&[v_text.clone()])?;
    if (!rt::truthy(&v_said) || !rt::truthy(&rt::method(&rt::g(n::G__A_THIRD_PARTY_ASK), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_line = self::_the_last_somebody_spoke(&[v_said.clone(), v_memory.clone()])?;
    if !rt::truthy(&v_line) {
        return Ok(V::None);
    }
    if rt::eq_str(&self::_the_kind_of_answer(&[v_said.clone()])?, "figure") {
        v_figure = self::_the_figure_the_line_gave(&[v_line.clone()])?;
        if rt::truthy(&v_figure) {
            return Ok(rt::add(&rt::add(rt::k(K + 9 /* You said  */), &v_figure)?, rt::k(K + 10 /* . */))?);
        }
    }
    v_clause = self::_the_reported_clause(&[v_line.clone()])?;
    if rt::truthy(&v_clause) {
        return Ok(rt::add(&rt::add(rt::k(K + 9 /* You said  */), &v_clause)?, rt::k(K + 10 /* . */))?);
    }
    return Ok(V::None);
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_lineback, rt::import_from(crate::memory::ID, "lineback")?);
    rt::gset(n::G_PRIORITY, V::Int(7060));
    rt::gset(n::G__A_THIRD_PARTY_ASK, rt::pattern(rt::k(K + 11), &V::Int(2))?);
    rt::gset(n::G__NOT_A_DETAIL, rt::b(B::frozenset, &[rt::split(rt::k(K + 12))?], &[])?);
    rt::gset(n::G__A_KIND, rt::k(K + 13).clone());
    rt::gset(n::G__SOMEBODY_SPOKE, rt::pattern(rt::k(K + 14), &V::Int(2))?);
    rt::gset(n::G__A_FIGURE, rt::pattern(rt::k(K + 15), &V::Int(2))?);
    rt::gset(n::G__QUESTION, rt::pattern(rt::k(K + 16), &V::Int(2))?);
    rt::gset(n::G__REPORTING_VERB, rt::pattern(rt::k(K + 17), &V::Int(2))?);
    rt::gset(n::G__THE_PERSON, rt::b(B::frozenset, &[rt::k(K + 18).clone()], &[])?);
    rt::gset(n::G__A_MONEY, rt::pattern(rt::k(K + 19 /* [£$€]|\\b\\d[\\d,.]*\\s?(?:k|m|grand|thousand|quid|pounds?|p)\\b */), &V::Int(2))?);
    rt::gset(n::G__A_UNIT_AFTER, rt::pattern(rt::k(K + 20), &V::Int(2))?);
    rt::gset(n::G__details, rt::def(&SIG__details, vec![], self::_details));
    rt::gset(n::G__the_kind_of_answer, rt::def(&SIG__the_kind_of_answer, vec![], self::_the_kind_of_answer));
    rt::gset(n::G__the_last_somebody_spoke, rt::def(&SIG__the_last_somebody_spoke, vec![], self::_the_last_somebody_spoke));
    rt::gset(n::G__the_reported_clause, rt::def(&SIG__the_reported_clause, vec![], self::_the_reported_clause));
    rt::gset(n::G__the_figure_the_line_gave, rt::def(&SIG__the_figure_the_line_gave, vec![], self::_the_figure_the_line_gave));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
