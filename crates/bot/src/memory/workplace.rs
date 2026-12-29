//! Generated from `bot/memory/workplace.py` by tools/py2rs.py.
//!
//! Where they work, said as a fact about them and not as a how-to for the place.
//!
//! Two lines from one chat, both about the person typing:
//!
//!     im a teacher
//!     i work in a primary school
//!       before: "Apply through your council's school admissions service, not to the school: the
//!                deadline is 31 October for a secondary place and 15 January ..."
//!       after:  "A teacher in a primary school - how long have you been there?"
//!
//!     im a teacher
//!     i work from home
//!       before: "Ask in person after class with one specific thing ..."
//!       after:  "A teacher working from home - does it leave you much time for yourself?"
//!
//! The store files the place (`user["workplace"]`), so the fact is not lost; what was lost was the
//! reply. A line that says where the work is answers in the frame of the job the chat already holds.
//!
//! It reads only a line that is about the person's own work and nothing else. It passes on a
//! question ("how do i get a job in a school"), on somebody else's work ("my sister works at the
//! hospital"), on the conditions rather than the place ("i work long hours", "i work nights"), on a
//! job said as the work ("i work as a nurse" - the store answers that one), and on a line that files
//! another fact as well, because then the thing said back is two things.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 401;
const K: u32 = 65869;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 32113;
    pub const G_pick: u32 = 32114;
    pub const G_I_WORK: u32 = 32115;
    pub const G_NOT_MINE: u32 = 32116;
    pub const G_A_QUESTION: u32 = 32117;
    pub const G_NOT_A_PLACE: u32 = 32118;
    pub const G_A_PLACE: u32 = 32119;
    pub const G_WITH_THE_DETAIL: u32 = 32120;
    pub const G_USED_TO: u32 = 32121;
    pub const G__TAILS: u32 = 32122;
    pub const G__FROM_HOME_TAILS: u32 = 32123;
    pub const G_A_SHIFT_NOT_A_TRADE: u32 = 32124;
    pub const G__the_same_line: u32 = 32125;
    pub const G__the_job_the_chat_holds: u32 = 32126;
    pub const G__with_an_article: u32 = 32127;
    pub const G__a_clean_place: u32 = 32128;
    pub const G__the_place_the_line_said: u32 = 32129;
    pub const G_the_place_the_person_works: u32 = 32130;
}


/// Whether two lines are the same after case and spacing: "I work in a school.".
pub fn _the_same_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_a = a[0].clone();
    let mut v_b = a[1].clone();
    let mut v_clean = V::Undef;
    v_clean = { static SIG: rt::Sig = rt::Sig { name: "clean", params: &["said"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    return Ok(rt::split(&rt::b(B::re_sub, &[rt::k(K + 0 /* [^a-z0-9 ]+ */).clone(), rt::k(K + 1 /*   */).clone(), rt::lower(&rt::str(&{ let o1 = v_said.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 2 /*  */).clone() } }))?], &[])?)?);
}) };
    return Ok(V::Bool(rt::eq(&rt::call(&v_clean.clone(), &[v_a.clone()], &[])?, &rt::call(&v_clean.clone(), &[v_b.clone()], &[])?)));
}
static SIG__the_same_line: rt::Sig = rt::Sig { name: "_the_same_line", params: &["a", "b"], positional: 2, vararg: false, kwarg: false };

/// The job the person said of themselves of their own work, in the words they used.
///
/// It must come from an earlier turn: this module runs after the store has observed the line, and
/// the store files a job for "i work in a primary school" too, which is the place and not the
/// trade. The last job entry that is not this line is the one the chat holds.
pub fn _the_job_the_chat_holds(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_entries = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_user = V::Undef;
    let mut v_job = V::Undef;
    v_entries = if rt::isa(&v_memory, &[B::dict]) { rt::get(&{ let o3 = v_memory.clone(); if rt::truthy(&o3) { o3 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* facts_log */))? } else { V::None };
    if rt::isa(&v_entries, &[B::list]) {
        'l5: for x4 in rt::iter(&rt::b(B::reversed, &[v_entries.clone()], &[])?)? {
            v_entry = x4;
            if (!rt::isa(&v_entry, &[B::dict]) || !rt::eq_str(&rt::get(&v_entry, rt::k(K + 5 /* key */))?, "job")) {
                continue 'l5;
            }
            if !rt::truthy(&rt::get(&v_entry, rt::k(K + 6 /* value */))?) {
                continue 'l5;
            }
            if (rt::truthy(&v_text) && rt::truthy(&self::_the_same_line(&[rt::get(&v_entry, rt::k(K + 7 /* text */))?, v_text.clone()])?)) {
                continue 'l5;
            }
            if rt::truthy(&rt::method(&rt::g(n::G_A_SHIFT_NOT_A_TRADE), "match", &[rt::strip(&rt::str(&rt::index(&v_entry, rt::k(K + 6 /* value */))?))?], &[])?) {
                continue 'l5;
            }
            return Ok(rt::strip(&rt::str(&rt::index(&v_entry, rt::k(K + 6 /* value */))?))?);
        }
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    v_user = if rt::isa(&v_memory, &[B::dict]) { rt::get(&{ let o7 = v_memory.clone(); if rt::truthy(&o7) { o7 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* user */))? } else { V::None };
    v_job = if rt::isa(&v_user, &[B::dict]) { rt::get(&v_user, rt::k(K + 4 /* job */))? } else { rt::k(K + 2 /*  */).clone() };
    return Ok(rt::strip(&rt::str(&{ let o8 = v_job.clone(); if rt::truthy(&o8) { o8 } else { rt::k(K + 2 /*  */).clone() } }))?);
}
static SIG__the_job_the_chat_holds: rt::Sig = rt::Sig { name: "_the_job_the_chat_holds", params: &["memory", "text"], positional: 2, vararg: false, kwarg: false };

/// The job the way it opens a sentence: "a teacher", "an engineer".
pub fn _with_an_article(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_job = a[0].clone();
    let mut v_word = V::Undef;
    let mut v_article = V::Undef;
    v_word = rt::strip(&rt::str(&{ let o9 = v_job.clone(); if rt::truthy(&o9) { o9 } else { rt::k(K + 2 /*  */).clone() } }))?;
    if !rt::truthy(&v_word) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    v_article = if rt::contains(rt::k(K + 9 /* aeiou */), &rt::lower(&rt::slice(&v_word, &V::None, &V::Int(1), &V::None)?)?)? { rt::k(K + 10 /* an */).clone() } else { rt::k(K + 11 /* a */).clone() };
    return Ok(rt::add(&rt::add(&v_article, rt::k(K + 1 /*   */))?, &v_word)?);
}
static SIG__with_an_article: rt::Sig = rt::Sig { name: "_with_an_article", params: &["job"], positional: 1, vararg: false, kwarg: false };

/// The place with its trailing punctuation and filler taken off: "a primary school".
pub fn _a_clean_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_place = a[0].clone();
    let mut v_word = V::Undef;
    let mut v_words = V::Undef;
    v_word = rt::index(&rt::b(B::re_split, &[rt::k(K + 12).clone(), rt::str(&{ let o10 = v_place.clone(); if rt::truthy(&o10) { o10 } else { rt::k(K + 2 /*  */).clone() } })], &[("maxsplit", V::Int(1))])?, &V::Int(0))?;
    v_word = rt::b(B::re_sub, &[rt::k(K + 13 /* [\\s,.;:!?'\\u2019]+$ */).clone(), rt::k(K + 2 /*  */).clone(), rt::strip(&v_word)?], &[])?;
    v_word = rt::b(B::re_sub, &[rt::k(K + 14 /* \\s+(?:anyway|now|though|too|still)$ */).clone(), rt::k(K + 2 /*  */).clone(), v_word.clone()], &[("flags", V::Int(2))])?;
    v_words = rt::split(&v_word)?;
    if rt::gt(&V::int(rt::len(&v_words)?), &V::Int(5))? {
        v_word = rt::method(rt::k(K + 1 /*   */), "join", &[rt::slice(&v_words, &V::None, &V::Int(5), &V::None)?], &[])?;
    }
    return Ok(rt::strip(&v_word)?);
}
static SIG__a_clean_place: rt::Sig = rt::Sig { name: "_a_clean_place", params: &["place"], positional: 1, vararg: false, kwarg: false };

/// The preposition and the place, when the line says where the person's work is.
pub fn _the_place_the_line_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_place = V::Undef;
    let mut v_clean = V::Undef;
    let mut v_tail = V::Undef;
    v_said = rt::strip(&rt::str(&{ let o11 = v_text.clone(); if rt::truthy(&o11) { o11 } else { rt::k(K + 2 /*  */).clone() } }))?;
    if (!rt::truthy(&v_said) || !rt::truthy(&rt::method(&rt::g(n::G_I_WORK), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_QUESTION), "match", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&v_said, "endswith", &[rt::k(K + 15 /* ? */).clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_USED_TO), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_NOT_MINE), "search", &[v_said.clone()], &[])?) {
        return Ok(V::None);
    }
    v_found = rt::method(&rt::g(n::G_I_WORK), "search", &[v_said.clone()], &[])?;
    v_rest = rt::strip(&rt::method(&v_found, "group", &[rt::k(K + 16 /* rest */).clone()], &[])?)?;
    if (!rt::truthy(&v_rest) || rt::truthy(&rt::method(&rt::g(n::G_NOT_A_PLACE), "match", &[v_rest.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_place = rt::method(&rt::g(n::G_A_PLACE), "match", &[v_rest.clone()], &[])?;
    if (!rt::truthy(&v_place) || rt::truthy(&rt::method(&rt::g(n::G_WITH_THE_DETAIL), "search", &[rt::method(&v_place, "group", &[rt::k(K + 17 /* place */).clone()], &[])?], &[])?)) {
        return Ok(V::None);
    }
    v_clean = self::_a_clean_place(&[rt::method(&v_place, "group", &[rt::k(K + 17 /* place */).clone()], &[])?])?;
    if rt::lt(&V::int(rt::len(&v_clean)?), &V::Int(3))? {
        return Ok(V::None);
    }
    v_tail = rt::method(&rt::slice(&v_rest, &rt::method(&v_place, "end", &[], &[])?, &V::None, &V::None)?, "strip", &[rt::k(K + 18 /*  ,.;:!?'’ */).clone()], &[])?;
    if rt::gt(&V::int(rt::len(&rt::split(&v_tail)?)?), &V::Int(3))? {
        return Ok(V::None);
    }
    return Ok(V::tuple(vec![rt::lower(&rt::method(&v_place, "group", &[rt::k(K + 19 /* prep */).clone()], &[])?)?, v_clean.clone()]));
}
static SIG__the_place_the_line_said: rt::Sig = rt::Sig { name: "_the_place_the_line_said", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The reply to a line that says where the person's work is, or None.
pub fn the_place_the_person_works(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_found = V::Undef;
    let mut v_job = V::Undef;
    let mut v_prep = V::Undef;
    let mut v_place = V::Undef;
    let mut v_home = V::Undef;
    let mut v_where = V::Undef;
    v_found = self::_the_place_the_line_said(&[v_text.clone()])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    v_job = self::_the_job_the_chat_holds(&[v_memory.clone(), v_text.clone()])?;
    if !rt::truthy(&v_job) {
        return Ok(V::None);
    }
    let w12 = v_found.clone();
    let u12 = rt::unpack(&w12, 2)?;
    v_prep = u12[0].clone();
    v_place = u12[1].clone();
    v_home = V::Bool((rt::eq_str(&v_prep, "from") || rt::contains(rt::k(K + 20), &rt::lower(&v_place)?)?));
    if rt::truthy(&v_home) {
        return Ok(rt::add(&rt::add(&rt::method(&self::_with_an_article(&[v_job.clone()])?, "capitalize", &[], &[])?, rt::k(K + 22 /*  working from home -  */))?, &crate::compose::pick(&[rt::g(n::G__FROM_HOME_TAILS), v_memory.clone(), v_text.clone()])?)?);
    }
    v_where = rt::add(&rt::add(&v_prep, rt::k(K + 1 /*   */))?, &v_place)?;
    return Ok(rt::add(&rt::add(&rt::add(&rt::add(&rt::method(&self::_with_an_article(&[v_job.clone()])?, "capitalize", &[], &[])?, rt::k(K + 1 /*   */))?, &v_where)?, rt::k(K + 23 /*  -  */))?, &crate::compose::pick(&[rt::g(n::G__TAILS), v_memory.clone(), v_text.clone()])?)?);
}
static SIG_the_place_the_person_works: rt::Sig = rt::Sig { name: "the_place_the_person_works", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_I_WORK, rt::pattern(rt::k(K + 24), &V::Int(2))?);
    rt::gset(n::G_NOT_MINE, rt::pattern(rt::k(K + 25), &V::Int(2))?);
    rt::gset(n::G_A_QUESTION, rt::pattern(rt::k(K + 26), &V::Int(2))?);
    rt::gset(n::G_NOT_A_PLACE, rt::pattern(rt::k(K + 27), &V::Int(2))?);
    rt::gset(n::G_A_PLACE, rt::pattern(rt::k(K + 28), &V::Int(2))?);
    rt::gset(n::G_WITH_THE_DETAIL, rt::pattern(rt::k(K + 29), &V::Int(2))?);
    rt::gset(n::G_USED_TO, rt::pattern(rt::k(K + 30 /* \\b(?:used\\s+to|use\\s+to|stopped|quit|left)\\b */), &V::Int(2))?);
    rt::gset(n::G__TAILS, rt::k(K + 31).clone());
    rt::gset(n::G__FROM_HOME_TAILS, rt::k(K + 32).clone());
    rt::gset(n::G_A_SHIFT_NOT_A_TRADE, rt::pattern(rt::k(K + 33), &V::Int(2))?);
    rt::gset(n::G__the_same_line, rt::def(&SIG__the_same_line, vec![], self::_the_same_line));
    rt::gset(n::G__the_job_the_chat_holds, rt::def(&SIG__the_job_the_chat_holds, vec![V::Undef, rt::k(K + 2 /*  */).clone()], self::_the_job_the_chat_holds));
    rt::gset(n::G__with_an_article, rt::def(&SIG__with_an_article, vec![], self::_with_an_article));
    rt::gset(n::G__a_clean_place, rt::def(&SIG__a_clean_place, vec![], self::_a_clean_place));
    rt::gset(n::G__the_place_the_line_said, rt::def(&SIG__the_place_the_line_said, vec![], self::_the_place_the_line_said));
    rt::gset(n::G_the_place_the_person_works, rt::def(&SIG_the_place_the_person_works, vec![], self::the_place_the_person_works));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
