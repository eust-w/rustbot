//! Generated from `bot/compose/said_about_me.py` by tools/py2rs.py.
//!
//! Someone's judgement of the person, reported: "my mum says im not trying hard enough".
//!
//! The store files the line as a fact and hands it back - "Noted: your mum says you're not trying
//! hard enough" - which is the one reply a person who has just been criticised at home does not
//! want. The other end of the same line is worse: "my sister says im a cow" came back as
//! "Cow - good to know. What do you like most about it?", a question about a farm animal.
//!
//! What they are telling you is not a fact about their mother. It is what it is like to be spoken to
//! that way, so the reply has to land on that: say the sting is real, and ask the one thing that
//! opens it up - what it was about, whether it is new, or what they make of it.
//!
//! Read here by shape, not by wording: a person who is close (a parent, a sibling, a teacher, a
//! boss - and the bare "he says"/"she says" that people type when the person is obvious from the
//! last turn), a verb of saying, and then a verdict on the person in the first person. Every way of
//! writing that is the same line, so every one of them gets the same kind of answer.
//!
//! Two things stand it down, both deliberate. A line with violence, fear or control in it keeps
//! whatever it had: "my husband says im worthless" is the domestic abuse card in `bot/modules/
//! safety.py`, and a composer reader taking it away would be a real loss. And the partner-ish
//! subject is left alone for the same reason - a partner who calls you useless is the case that card
//! is for, and whether a mother's "you're lazy" belongs there too is #safety's call, not this
//! module's.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 92;
const K: u32 = 7993;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 9208;
    pub const G_pick: u32 = 9209;
    pub const G__A_CLOSE_PERSON: u32 = 9210;
    pub const G_CLOSE_PERSON: u32 = 9211;
    pub const G__SUBJECT: u32 = 9212;
    pub const G__SAYING: u32 = 9213;
    pub const G__A_STATE: u32 = 9214;
    pub const G__GETTING: u32 = 9215;
    pub const G__VERDICT: u32 = 9216;
    pub const G__BEFORE_SAYING: u32 = 9217;
    pub const G__AFTER_SAYING: u32 = 9218;
    pub const G__ACT: u32 = 9219;
    pub const G_REPORTED_LABEL: u32 = 9220;
    pub const G_REPORTED_ACT: u32 = 9221;
    pub const G_REPORTED: u32 = 9222;
    pub const G__DANGER: u32 = 9223;
    pub const G__PARTNER: u32 = 9224;
    pub const G__GRANDPARENT: u32 = 9225;
    pub const G__PARENT: u32 = 9226;
    pub const G__SIBLING: u32 = 9227;
    pub const G__WORK: u32 = 9228;
    pub const G__SCHOOL: u32 = 9229;
    pub const G__PARENT_LINES: u32 = 9230;
    pub const G__GRANDPARENT_LINES: u32 = 9231;
    pub const G__SIBLING_LINES: u32 = 9232;
    pub const G__WORK_LINES: u32 = 9233;
    pub const G__SCHOOL_LINES: u32 = 9234;
    pub const G__ACCUSED_LINES: u32 = 9235;
    pub const G__GENERIC_LINES: u32 = 9236;
    pub const G__REPORTING: u32 = 9237;
    pub const G_reads_as_somebody_elses_words: u32 = 9238;
    pub const G__kind: u32 = 9239;
    pub const G_reads_as_reported_judgement: u32 = 9240;
    pub const G__A_HABIT: u32 = 9241;
    pub const G__HABIT_LINES: u32 = 9242;
    pub const G__user_lines: u32 = 9243;
    pub const G__on_the_thread: u32 = 9244;
    pub const G_answer_followup: u32 = 9245;
    pub const G__SELF_ADDRESSED: u32 = 9246;
    pub const G_speaks_to_a_self_judgement: u32 = 9247;
    pub const G_answer_for: u32 = 9248;
}


/// Whether the person is quoting what somebody close calls them, in their own words.
pub fn reads_as_somebody_elses_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    return Ok(V::Bool((rt::truthy(&v_said) && rt::truthy(&rt::method(&rt::g(n::G__REPORTING), "search", &[v_said.clone()], &[])?))));
}
static SIG_reads_as_somebody_elses_words: rt::Sig = rt::Sig { name: "reads_as_somebody_elses_words", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Which of the two the line is: "label" for a name they were called, "act" for a charge
/// about what they do, and "" for neither.
pub fn _kind(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o2 = v_text.clone(); if rt::truthy(&o2) { o2 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    if (!rt::truthy(&v_said) || rt::contains(&v_said, rt::k(K + 2 /* ? */))?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__DANGER), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__PARTNER), "search", &[v_said.clone()], &[])?)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_REPORTED_LABEL), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::k(K + 3 /* label */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_REPORTED_ACT), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::k(K + 4 /* act */).clone());
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__kind: rt::Sig = rt::Sig { name: "_kind", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether the line is somebody close handing the person a verdict about themselves.
pub fn reads_as_reported_judgement(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::Bool(rt::truthy(&self::_kind(&[v_text.clone()])?)));
}
static SIG_reads_as_reported_judgement: rt::Sig = rt::Sig { name: "reads_as_reported_judgement", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn _user_lines(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_how_many = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_out = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&{ let o4 = v_memory.clone(); if rt::truthy(&o4) { o4 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* turns */))? } else { V::None };
    if !rt::truthy(&v_turns) {
        return Ok(V::list(vec![]));
    }
    v_out = V::list(vec![]);
    'l6: for x5 in rt::iter(&rt::slice(&v_turns, &rt::mul(&rt::neg(&v_how_many)?, &V::Int(2))?, &V::None, &V::None)?)? {
        v_turn = x5;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l6;
        }
        v_line = rt::str(&{ let o7 = rt::get(&v_turn, rt::k(K + 6 /* user */))?; if rt::truthy(&o7) { o7 } else { rt::k(K + 1 /*  */).clone() } });
        if (!rt::truthy(&v_out) || !rt::eq(&rt::index(&v_out, &V::Int(-1))?, &v_line)) {
            let _ = rt::method(&v_out, "append", &[v_line.clone()], &[])?;
        }
    }
    return Ok(rt::slice(&v_out, &rt::neg(&v_how_many)?, &V::None, &V::None)?);
}
static SIG__user_lines: rt::Sig = rt::Sig { name: "_user_lines", params: &["memory", "how_many"], positional: 2, vararg: false, kwarg: false };

/// Whether the person has just been talking about being spoken to that way.
///
/// The judgement itself, or the remark coming round again - "she says it every time i visit",
/// "and he does it all the time" - is the same thread, so a third turn stays on it too.
pub fn _on_the_thread(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_lines = V::Undef;
    v_lines = self::_user_lines(&[v_memory.clone(), V::Int(3)])?;
    if !rt::truthy(&v_lines) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::reads_as_reported_judgement(&[rt::index(&v_lines, &V::Int(-1))?])?) {
        return Ok(V::Bool(true));
    }
    return Ok({ let o9 = V::Bool(rt::gt(&V::int(rt::len(&v_lines)?), &V::Int(1))?); if !rt::truthy(&o9) { o9 } else { { let o8 = V::Bool(rt::truthy(&rt::method(&rt::g(n::G__A_HABIT), "search", &[rt::index(&v_lines, &V::Int(-1))?], &[])?)); if !rt::truthy(&o8) { o8 } else { self::reads_as_reported_judgement(&[rt::index(&v_lines, &V::Int(-2))?])? } } } });
}
static SIG__on_the_thread: rt::Sig = rt::Sig { name: "_on_the_thread", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// A reply when the judgement just described is said to happen again and again, or "".
pub fn answer_followup(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o10 = v_text.clone(); if rt::truthy(&o10) { o10 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    if (!rt::truthy(&v_said) || rt::contains(&v_said, rt::k(K + 2 /* ? */))? || rt::gt(&V::int(rt::len(&rt::split(&v_said)?)?), &V::Int(12))?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__DANGER), "search", &[v_said.clone()], &[])?) || !rt::truthy(&rt::method(&rt::g(n::G__A_HABIT), "search", &[v_said.clone()], &[])?)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if !rt::truthy(&self::_on_the_thread(&[v_memory.clone()])?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    return Ok(crate::compose::pick(&[rt::g(n::G__HABIT_LINES), if rt::isa(&v_memory, &[B::dict]) { v_memory.clone() } else { V::dict(rt::Dict::default()) }, v_said.clone()])?);
}
static SIG_answer_followup: rt::Sig = rt::Sig { name: "answer_followup", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether the reply answers the person as if they had judged themselves.
pub fn speaks_to_a_self_judgement(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o12 = v_reply.clone(); if rt::truthy(&o12) { o12 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    return Ok(V::Bool((rt::truthy(&v_said) && rt::truthy(&rt::method(&rt::g(n::G__SELF_ADDRESSED), "search", &[v_said.clone()], &[])?))));
}
static SIG_speaks_to_a_self_judgement: rt::Sig = rt::Sig { name: "speaks_to_a_self_judgement", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// A reply to a reported judgement, or "" when the line is not one.
pub fn answer_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_pool = V::Undef;
    if !rt::truthy(&self::reads_as_reported_judgement(&[v_text.clone()])?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o13 = v_text.clone(); if rt::truthy(&o13) { o13 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    if rt::eq_str(&self::_kind(&[v_said.clone()])?, "act") {
        return Ok(crate::compose::pick(&[rt::g(n::G__ACCUSED_LINES), if rt::isa(&v_memory, &[B::dict]) { v_memory.clone() } else { V::dict(rt::Dict::default()) }, v_said.clone()])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__SCHOOL), "search", &[v_said.clone()], &[])?) {
        v_pool = rt::g(n::G__SCHOOL_LINES);
    } else {
        if rt::truthy(&rt::method(&rt::g(n::G__WORK), "search", &[v_said.clone()], &[])?) {
            v_pool = rt::g(n::G__WORK_LINES);
        } else {
            if rt::truthy(&rt::method(&rt::g(n::G__SIBLING), "search", &[v_said.clone()], &[])?) {
                v_pool = rt::g(n::G__SIBLING_LINES);
            } else {
                if rt::truthy(&rt::method(&rt::g(n::G__GRANDPARENT), "search", &[v_said.clone()], &[])?) {
                    v_pool = rt::g(n::G__GRANDPARENT_LINES);
                } else {
                    if rt::truthy(&rt::method(&rt::g(n::G__PARENT), "search", &[v_said.clone()], &[])?) {
                        v_pool = rt::g(n::G__PARENT_LINES);
                    } else {
                        v_pool = rt::g(n::G__GENERIC_LINES);
                    }
                }
            }
        }
    }
    return Ok(crate::compose::pick(&[v_pool.clone(), if rt::isa(&v_memory, &[B::dict]) { v_memory.clone() } else { V::dict(rt::Dict::default()) }, v_said.clone()])?);
}
static SIG_answer_for: rt::Sig = rt::Sig { name: "answer_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G__A_CLOSE_PERSON, rt::k(K + 7).clone());
    rt::gset(n::G_CLOSE_PERSON, rt::add(&rt::g_checked(n::G__A_CLOSE_PERSON, "_A_CLOSE_PERSON")?, rt::k(K + 8 /* (?:s|es)? */))?);
    rt::gset(n::G__SUBJECT, rt::add(&rt::add(rt::k(K + 9 /* (?:(?:my|our)\\s+ */), &rt::g_checked(n::G_CLOSE_PERSON, "CLOSE_PERSON")?)?, rt::k(K + 10 /* |(?:he|she|they)) */))?);
    rt::gset(n::G__SAYING, rt::k(K + 11).clone());
    rt::gset(n::G__A_STATE, rt::k(K + 12).clone());
    rt::gset(n::G__GETTING, rt::k(K + 13).clone());
    rt::gset(n::G__VERDICT, rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 14 /* (?:i(?:'?m|\\s+am|\\s+aint|m)\\s+ */), &rt::g_checked(n::G__GETTING, "_GETTING")?)?, rt::k(K + 15))?, &rt::g_checked(n::G__A_STATE, "_A_STATE")?)?, rt::k(K + 16 /* [a-z']+) */))?);
    rt::gset(n::G__BEFORE_SAYING, rt::k(K + 17).clone());
    rt::gset(n::G__AFTER_SAYING, rt::k(K + 18).clone());
    rt::gset(n::G__ACT, rt::k(K + 19).clone());
    rt::gset(n::G_REPORTED_LABEL, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 20 /* \\b */), &rt::g_checked(n::G__SUBJECT, "_SUBJECT")?)?, rt::k(K + 20 /* \\b */))?, &rt::g_checked(n::G__BEFORE_SAYING, "_BEFORE_SAYING")?)?, rt::k(K + 20 /* \\b */))?, &rt::g_checked(n::G__SAYING, "_SAYING")?)?, &rt::g_checked(n::G__AFTER_SAYING, "_AFTER_SAYING")?)?, &rt::g_checked(n::G__VERDICT, "_VERDICT")?)?, rt::k(K + 21 /* [a-z']* */))?, &V::Int(2))?);
    rt::gset(n::G_REPORTED_ACT, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 20 /* \\b */), &rt::g_checked(n::G__SUBJECT, "_SUBJECT")?)?, rt::k(K + 20 /* \\b */))?, &rt::g_checked(n::G__BEFORE_SAYING, "_BEFORE_SAYING")?)?, rt::k(K + 20 /* \\b */))?, &rt::g_checked(n::G__SAYING, "_SAYING")?)?, &rt::g_checked(n::G__AFTER_SAYING, "_AFTER_SAYING")?)?, &rt::g_checked(n::G__ACT, "_ACT")?)?, &V::Int(2))?);
    rt::gset(n::G_REPORTED, rt::g_checked(n::G_REPORTED_LABEL, "REPORTED_LABEL")?);
    rt::gset(n::G__DANGER, rt::pattern(rt::k(K + 22), &V::Int(2))?);
    rt::gset(n::G__PARTNER, rt::pattern(rt::k(K + 23), &V::Int(2))?);
    rt::gset(n::G__GRANDPARENT, rt::pattern(rt::k(K + 24), &V::Int(2))?);
    rt::gset(n::G__PARENT, rt::pattern(rt::k(K + 25), &V::Int(2))?);
    rt::gset(n::G__SIBLING, rt::pattern(rt::k(K + 26 /* \\b(?:sister|brother|sis|bro)s?\\b */), &V::Int(2))?);
    rt::gset(n::G__WORK, rt::pattern(rt::k(K + 27 /* \\b(?:boss|manager|colleague)s?\\b */), &V::Int(2))?);
    rt::gset(n::G__SCHOOL, rt::pattern(rt::k(K + 28 /* \\b(?:teacher|tutor|head\\s+teacher|lecturer|form\\s+tutor)s?\\b */), &V::Int(2))?);
    rt::gset(n::G__PARENT_LINES, rt::k(K + 29).clone());
    rt::gset(n::G__GRANDPARENT_LINES, rt::k(K + 30).clone());
    rt::gset(n::G__SIBLING_LINES, rt::k(K + 31).clone());
    rt::gset(n::G__WORK_LINES, rt::k(K + 32).clone());
    rt::gset(n::G__SCHOOL_LINES, rt::k(K + 33).clone());
    rt::gset(n::G__ACCUSED_LINES, rt::k(K + 34).clone());
    rt::gset(n::G__GENERIC_LINES, rt::k(K + 35).clone());
    rt::gset(n::G__REPORTING, rt::pattern(&rt::add(&rt::add(rt::k(K + 36 /* \\b(?:he|she|they|him|her|them| */), &rt::method(&rt::g_checked(n::G_CLOSE_PERSON, "CLOSE_PERSON")?, "replace", &[rt::k(K + 37 /* (?: */).clone(), rt::k(K + 37 /* (?: */).clone(), V::Int(1)], &[])?)?, rt::k(K + 38))?, &V::Int(2))?);
    rt::gset(n::G_reads_as_somebody_elses_words, rt::def(&SIG_reads_as_somebody_elses_words, vec![], self::reads_as_somebody_elses_words));
    rt::gset(n::G__kind, rt::def(&SIG__kind, vec![], self::_kind));
    rt::gset(n::G_reads_as_reported_judgement, rt::def(&SIG_reads_as_reported_judgement, vec![], self::reads_as_reported_judgement));
    rt::gset(n::G__A_HABIT, rt::pattern(rt::k(K + 39), &V::Int(2))?);
    rt::gset(n::G__HABIT_LINES, rt::k(K + 40).clone());
    rt::gset(n::G__user_lines, rt::def(&SIG__user_lines, vec![V::Undef, V::Int(3)], self::_user_lines));
    rt::gset(n::G__on_the_thread, rt::def(&SIG__on_the_thread, vec![], self::_on_the_thread));
    rt::gset(n::G_answer_followup, rt::def(&SIG_answer_followup, vec![V::Undef, V::None], self::answer_followup));
    rt::gset(n::G__SELF_ADDRESSED, rt::pattern(rt::k(K + 41), &V::Int(2))?);
    rt::gset(n::G_speaks_to_a_self_judgement, rt::def(&SIG_speaks_to_a_self_judgement, vec![], self::speaks_to_a_self_judgement));
    rt::gset(n::G_answer_for, rt::def(&SIG_answer_for, vec![V::Undef, V::None], self::answer_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
