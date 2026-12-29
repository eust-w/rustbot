//! Generated from `bot/compose/aboutness.py` by tools/py2rs.py.
//!
//! Is a reply about the thing the line is about? One reading, used by the router and the arbiter.
//!
//! STYLE.md asks for a reply that answers what the person asked, and the whole routing lane rests on
//! one test of that: **the reply says something the line is about**. A stock line ("I'm listening —
//! say more if it helps.", "Nice one. How did the rest of it go?") says nothing about the line at all,
//! so it reads as a reply only while the person happens to be talking about themselves in general.
//!
//! Two things are deliberately *not* counted as saying something about the line:
//!
//! * a **restatement**, where the reply is the line given back (60% of its words or more). STYLE.md
//!   calls that a restatement, and it names the subject without answering it.
//! * a **hedge** ("That's beyond what I know well, sorry", "I don't know enough to answer that
//!   honestly"), which is about the bot's knowledge, not about the line.
//!
//! The words a line is about are its content words with the frame taken out, so "i went shopping and
//! hated every minute" is about shopping and minutes. Two words are the same word when the first
//! five letters agree, so `plumber`/`plumbers` and `move`/`moving` count as one.
//!
//! This is a reading, not a verdict: `unlike_the_line` says the reply names none of the line's words.
//! A caller decides what to do with that, and the one-word answer is never enough on its own — see
//! `the_better_answer`, which needs two.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 12;
const K: u32 = 387;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 331;
    pub const G_FRAME: u32 = 332;
    pub const G_HEDGE: u32 = 333;
    pub const G_STEM: u32 = 334;
    pub const G_RESTATEMENT: u32 = 335;
    pub const G__WORDS: u32 = 336;
    pub const G_CHANGES_THE_SUBJECT: u32 = 337;
    pub const G_after_a_change_of_subject: u32 = 338;
    pub const G_subject_words: u32 = 339;
    pub const G_names_the_subject: u32 = 340;
    pub const G_restates_the_line: u32 = 341;
    pub const G_is_a_hedge: u32 = 342;
    pub const G_unlike_the_line: u32 = 343;
    pub const G_the_better_answer: u32 = 344;
}


/// What the line is about after the marker that puts the earlier subject down, or ''.
///
/// "im fine really, anyway whats a good way to sell her furniture" is a furniture question: the
/// first half is the thread they are leaving. Returned only when the tail carries words of its
/// own, because a person who says "anyway" and nothing else has changed no subject yet.
pub fn after_a_change_of_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_found = V::Undef;
    v_line = rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } });
    v_tail = rt::k(K + 0 /*  */).clone();
    'l3: for x2 in rt::iter(&rt::method(&rt::g(n::G_CHANGES_THE_SUBJECT), "finditer", &[v_line.clone()], &[])?)? {
        v_found = x2;
        v_tail = rt::slice(&v_line, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?;
    }
    v_tail = rt::method(&v_tail, "strip", &[rt::k(K + 1 /*  \t,.;:!-—- */).clone()], &[])?;
    if rt::lt(&V::int(rt::len(&rt::split(&v_tail)?)?), &V::Int(2))? {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(v_tail.clone());
}
static SIG_after_a_change_of_subject: rt::Sig = rt::Sig { name: "after_a_change_of_subject", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The words the line is about, as a set: content words minus the frame and the light verbs.
pub fn subject_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::set({ let mut t4 = rt::Set::default();
    for x5 in rt::iter(&rt::method(&rt::g(n::G__WORDS), "findall", &[rt::lower(&rt::str(&{ let o6 = v_text.clone(); if rt::truthy(&o6) { o6 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?)? {
    let v_word = x5;
    if !(rt::ge(&V::int(rt::len(&v_word)?), &V::Int(4))? && !rt::contains(&rt::g(n::G_FRAME), &v_word)?) { continue; }
    let y4 = v_word.clone();
    rt::set_put(&mut t4, y4)?;
    }
t4 }));
}
static SIG_subject_words: rt::Sig = rt::Sig { name: "subject_words", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Which of `about` the reply actually says, by shared stem.
pub fn names_the_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_about = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    let mut v_word = V::Undef;
    let mut v_other = V::Undef;
    v_said = rt::method(&rt::g(n::G__WORDS), "findall", &[rt::lower(&rt::str(&{ let o7 = v_reply.clone(); if rt::truthy(&o7) { o7 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    v_found = rt::b(B::set, &[], &[])?;
    'l9: for x8 in rt::iter(&v_about)? {
        v_word = x8;
        'l11: for x10 in rt::iter(&v_said)? {
            v_other = x10;
            if (rt::ge(&V::int(rt::len(&v_other)?), &V::Int(4))? && rt::eq(&rt::slice(&v_other, &V::None, &rt::g(n::G_STEM), &V::None)?, &rt::slice(&v_word, &V::None, &rt::g(n::G_STEM), &V::None)?)) {
                let _ = rt::method(&v_found, "add", &[v_word.clone()], &[])?;
                break 'l11;
            }
        }
    }
    return Ok(v_found.clone());
}
static SIG_names_the_subject: rt::Sig = rt::Sig { name: "names_the_subject", params: &["reply", "about"], positional: 2, vararg: false, kwarg: false };

/// True when the reply is only the line given back, which names nothing by answering nothing.
pub fn restates_the_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_mine = V::Undef;
    v_said = rt::b(B::set, &[rt::method(&rt::g(n::G__WORDS), "findall", &[rt::lower(&rt::str(&{ let o12 = v_reply.clone(); if rt::truthy(&o12) { o12 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?], &[])?;
    v_mine = rt::b(B::set, &[rt::method(&rt::g(n::G__WORDS), "findall", &[rt::lower(&rt::str(&{ let o13 = v_text.clone(); if rt::truthy(&o13) { o13 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?], &[])?;
    return Ok(V::Bool((rt::truthy(&v_mine) && rt::ge(&rt::div(&V::int(rt::len(&rt::bit_and(&v_said, &v_mine)?)?), &V::int(rt::len(&v_mine)?))?, &rt::g(n::G_RESTATEMENT))?)));
}
static SIG_restates_the_line: rt::Sig = rt::Sig { name: "restates_the_line", params: &["reply", "text"], positional: 2, vararg: false, kwarg: false };

/// True when the reply is about the bot's knowledge rather than the line.
pub fn is_a_hedge(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_HEDGE), "search", &[rt::str(&{ let o14 = v_reply.clone(); if rt::truthy(&o14) { o14 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)));
}
static SIG_is_a_hedge: rt::Sig = rt::Sig { name: "is_a_hedge", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// `(about, said)`: the words the line is about, and the ones the reply says.
///
/// An empty `about` (a line with nothing but frame words) has no subject to be unlike, and a
/// restatement or a hedge names nothing that counts, so both come back with an empty `said`.
pub fn unlike_the_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_about = V::Undef;
    v_about = self::subject_words(&[v_text.clone()])?;
    if !rt::truthy(&v_about) {
        return Ok(V::tuple(vec![v_about.clone(), rt::b(B::set, &[], &[])?]));
    }
    if (rt::truthy(&self::restates_the_line(&[v_reply.clone(), v_text.clone()])?) || rt::truthy(&self::is_a_hedge(&[v_reply.clone()])?)) {
        return Ok(V::tuple(vec![v_about.clone(), rt::b(B::set, &[], &[])?]));
    }
    return Ok(V::tuple(vec![v_about.clone(), self::names_the_subject(&[v_reply.clone(), v_about.clone()])?]));
}
static SIG_unlike_the_line: rt::Sig = rt::Sig { name: "unlike_the_line", params: &["reply", "text"], positional: 2, vararg: false, kwarg: false };

/// The candidate that names two or more of the line's words, when `reply` names none.
///
/// `candidates` is the arbiter's list of proposals (`{"module", "priority", "reply"}`), `skip`
/// the index of `reply`'s own candidate. Returns the index of the closer answer, or None. Two
/// words, not one: a single shared word is how a stock line lands on a line about something else
/// in the first place, so one word is not evidence that a reply is about the subject.
///
/// `need` is the count the other reply has to reach. It is 2 for a general comparison, where one
/// shared word is what a coincidence looks like, and 1 for a module that overrides the entries
/// (`ANSWERS_INSTEAD`): that override rests on having read the whole line, so a reply that names
/// nothing the line is about has not shown the reading the claim was made for.
pub fn the_better_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_candidates = a[1].clone();
    let mut v_text = a[2].clone();
    let mut v_skip = a[3].clone();
    let mut v_need = a[4].clone();
    let mut v_about = V::Undef;
    let mut v_said = V::Undef;
    let mut v_best = V::Undef;
    let mut v_best_named = V::Undef;
    let mut v_index = V::Undef;
    let mut v_candidate = V::Undef;
    let mut v_other = V::Undef;
    let mut v_count = V::Undef;
    let w15 = self::unlike_the_line(&[v_reply.clone(), v_text.clone()])?;
    let u15 = rt::unpack(&w15, 2)?;
    v_about = u15[0].clone();
    v_said = u15[1].clone();
    if (!rt::truthy(&v_about) || rt::truthy(&v_said)) {
        return Ok(V::None);
    }
    v_best = V::None;
    v_best_named = rt::sub(&v_need, &V::Int(1))?;
    'l18: for x16 in rt::iter(&rt::b(B::enumerate, &[{ let o17 = v_candidates.clone(); if rt::truthy(&o17) { o17 } else { rt::k(K + 2).clone() } }], &[])?)? {
        let w19 = x16;
        let u19 = rt::unpack(&w19, 2)?;
        v_index = u19[0].clone();
        v_candidate = u19[1].clone();
        if rt::eq(&v_index, &v_skip) {
            continue 'l18;
        }
        v_other = rt::str(&{ let o20 = rt::get(&v_candidate, rt::k(K + 3 /* reply */))?; if rt::truthy(&o20) { o20 } else { rt::k(K + 0 /*  */).clone() } });
        if rt::lt(&rt::b(B::int, &[{ let o21 = rt::get(&v_candidate, rt::k(K + 4 /* priority */))?; if rt::truthy(&o21) { o21 } else { V::Int(0) } }], &[])?, &V::Int(0))? {
            continue 'l18;
        }
        if (rt::truthy(&self::restates_the_line(&[v_other.clone(), v_text.clone()])?) || rt::truthy(&self::is_a_hedge(&[v_other.clone()])?)) {
            continue 'l18;
        }
        v_count = V::int(rt::len(&self::names_the_subject(&[v_other.clone(), v_about.clone()])?)?);
        if rt::gt(&v_count, &v_best_named)? {
            let p22_0 = v_index.clone();
            let p22_1 = v_count.clone();
            v_best = p22_0;
            v_best_named = p22_1;
        }
    }
    return Ok(v_best.clone());
}
static SIG_the_better_answer: rt::Sig = rt::Sig { name: "the_better_answer", params: &["reply", "candidates", "text", "skip", "need"], positional: 5, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_FRAME, rt::b(B::frozenset, &[rt::split(rt::k(K + 5))?], &[])?);
    rt::gset(n::G_HEDGE, rt::pattern(rt::k(K + 6), &V::Int(2))?);
    rt::gset(n::G_STEM, V::Int(5));
    rt::gset(n::G_RESTATEMENT, V::Float(0.6));
    rt::gset(n::G__WORDS, rt::pattern(rt::k(K + 7 /* [a-z0-9']+ */), &V::Int(0))?);
    rt::gset(n::G_CHANGES_THE_SUBJECT, rt::pattern(rt::k(K + 8), &V::Int(2))?);
    rt::gset(n::G_after_a_change_of_subject, rt::def(&SIG_after_a_change_of_subject, vec![], self::after_a_change_of_subject));
    rt::gset(n::G_subject_words, rt::def(&SIG_subject_words, vec![], self::subject_words));
    rt::gset(n::G_names_the_subject, rt::def(&SIG_names_the_subject, vec![], self::names_the_subject));
    rt::gset(n::G_restates_the_line, rt::def(&SIG_restates_the_line, vec![], self::restates_the_line));
    rt::gset(n::G_is_a_hedge, rt::def(&SIG_is_a_hedge, vec![], self::is_a_hedge));
    rt::gset(n::G_unlike_the_line, rt::def(&SIG_unlike_the_line, vec![], self::unlike_the_line));
    rt::gset(n::G_the_better_answer, rt::def(&SIG_the_better_answer, vec![V::Undef, V::Undef, V::Undef, V::None, V::Int(2)], self::the_better_answer));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
