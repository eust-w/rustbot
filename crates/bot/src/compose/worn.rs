//! Generated from `bot/compose/worn.py` by tools/py2rs.py.
//!
//! A thing, or a pile of them, that is wearing the person down.
//!
//! "This spreadsheet is killing me", "my inbox is a nightmare", "i have so much marking to do":
//! nothing is broken, no body hurts and nobody else is in the line, so nothing claimed them and
//! they all got one of the three stock lines ("I'm listening - say more if it helps"). That is the
//! example STYLE.md opens with, so the composer answers the wear itself: name it briefly, then ask
//! the one question that gets the job moving.
//!
//! Two shapes, because a pile and a single job want different questions:
//!
//! * a pile of things to do - "i have so much marking to do", "my inbox is a nightmare",
//!   "the washing is piling up"
//! * one job that fights back - "this spreadsheet is killing me", "this essay is killing me",
//!   "painting the hallway is taking forever"
//!
//! Every rule here is a guard against taking a turn that is not that, and each one is paid for by a
//! line it must not take:
//!
//! * never a body: "my back is killing me" and "me knees are killing me" are an ache, and
//!   bot/compose/trouble.py asks the right question about them. Its reading settles this one;
//! * never a broken thing: "my boiler is on the blink" is a fault with a next step in it, and that
//!   is trouble's reply, not a question about how the job is going;
//! * **never another person**: "my mate at work is a nightmare" and "my kids are driving me mad"
//!   are about somebody, so they belong to bot/modules/chat.py and to safety, whatever else the
//!   line says;
//! * never the weather: "this heat is killing me" is a line about the day, and a question about
//!   where you are up to with the job is the wrong thing to say to it;
//! * never a stretch of time: "this week has been a nightmare" and "last night was a nightmare" are
//!   a rough week or a bad night, not a task, and the week has its own warm reply;
//! * never a question, and never a plea for tips ("what should i do about my inbox") - those ask
//!   something back and are answered as questions.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 126;
const K: u32 = 9879;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 10805;
    pub const G_trouble: u32 = 10806;
    pub const G_WEAR: u32 = 10807;
    pub const G_PILE: u32 = 10808;
    pub const G_MONEY: u32 = 10809;
    pub const G_WEATHER: u32 = 10810;
    pub const G_A_STRETCH: u32 = 10811;
    pub const G_EXTRA_BODY: u32 = 10812;
    pub const G_NOT_A_JOB: u32 = 10813;
    pub const G_POINTING: u32 = 10814;
    pub const G_ROLE: u32 = 10815;
    pub const G_PILE_REPLIES: u32 = 10816;
    pub const G_JOB_REPLIES: u32 = 10817;
    pub const G_ROLE_REPLIES: u32 = 10818;
    pub const G_CONTENT: u32 = 10819;
    pub const G_pool: u32 = 10820;
    pub const G_reads_as_worn: u32 = 10821;
    pub const G__shape: u32 = 10822;
    pub const G__content_words: u32 = 10823;
    pub const G__is_a_role: u32 = 10824;
    pub const G__names_a_job: u32 = 10825;
}


/// The replies for a shape: a pile of things to do, one job that fights back, or the work
/// itself.
pub fn pool(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_shape = a[0].clone();
    if rt::eq_str(&v_shape, "pile") {
        return Ok(rt::g(n::G_PILE_REPLIES));
    }
    if rt::eq_str(&v_shape, "role") {
        return Ok(rt::g(n::G_ROLE_REPLIES));
    }
    return Ok(rt::g(n::G_JOB_REPLIES));
}
static SIG_pool: rt::Sig = rt::Sig { name: "pool", params: &["shape"], positional: 1, vararg: false, kwarg: false };

/// 'pile' for a stack of things to do, 'job' for one thing that wears, None for anything else.
///
/// `repaired` is the same line with its wrong words put right (the reading's `plain`), and it is
/// only consulted when the line as typed is not a job: "this spreadsheat is killing me" is the
/// same complaint as the spelled-out line and only the repair knows it.
pub fn reads_as_worn(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_repaired = a[2].clone();
    let mut v_text = V::Undef;
    let mut v_shape = V::Undef;
    v_text = rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1 = v_clean.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 3 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_text) || rt::contains(&v_text, rt::k(K + 4 /* ? */))?) {
        return Ok(V::None);
    }
    v_shape = self::_shape(&[v_text.clone(), v_words.clone()])?;
    if (rt::is_none(&v_shape) && rt::truthy(&v_repaired) && !rt::eq(&v_repaired, &v_text)) {
        v_shape = self::_shape(&[v_repaired.clone(), V::None])?;
    }
    return Ok(v_shape.clone());
}
static SIG_reads_as_worn: rt::Sig = rt::Sig { name: "reads_as_worn", params: &["clean", "words", "repaired"], positional: 3, vararg: false, kwarg: false };

/// The shape of the wear in this one text, or None.
pub fn _shape(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_match = V::Undef;
    let mut v_subject = V::Undef;
    v_words = if rt::truthy(&v_words) { rt::b(B::set, &[v_words.clone()], &[])? } else { rt::b(B::set, &[rt::method(&rt::g(n::G_CONTENT), "findall", &[v_text.clone()], &[])?], &[])? };
    if !rt::truthy(&v_words) {
        return Ok(V::None);
    }
    if rt::truthy(&crate::compose::trouble::someone_elses(&[v_words.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&crate::compose::trouble::reads_as_trouble(&[v_text.clone(), v_words.clone(), rt::default(crate::compose::trouble::n::G_reads_as_trouble, 2)])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(crate::compose::trouble::n::G_PLEA), "search", &[v_text.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::meets(&v_words, &rt::g(n::G_WEATHER))? {
        return Ok(V::None);
    }
    if rt::meets(&v_words, &rt::g(n::G_MONEY))? {
        return Ok(V::None);
    }
    'l3: for x2 in rt::iter(&rt::method(&rt::g(n::G_PILE), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x2;
        if rt::truthy(&self::_names_a_job(&[v_text.clone()])?) {
            return Ok(rt::k(K + 0 /* pile */).clone());
        }
    }
    'l5: for x4 in rt::iter(&rt::method(&rt::g(n::G_WEAR), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x4;
        v_subject = rt::slice(&v_text, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?;
        if rt::meets(&rt::b(B::set, &[rt::method(&rt::g(n::G_CONTENT), "findall", &[v_subject.clone()], &[])?], &[])?, &rt::bit_or(&rt::g(crate::compose::trouble::n::G_BODY_PART), &rt::g(n::G_EXTRA_BODY))?)? {
            continue 'l5;
        }
        if rt::truthy(&self::_is_a_role(&[v_subject.clone()])?) {
            return Ok(rt::k(K + 1 /* role */).clone());
        }
        if rt::truthy(&self::_names_a_job(&[v_subject.clone()])?) {
            return Ok(rt::k(K + 5 /* job */).clone());
        }
    }
    return Ok(V::None);
}
static SIG__shape: rt::Sig = rt::Sig { name: "_shape", params: &["text", "words"], positional: 2, vararg: false, kwarg: false };

/// The words of a clause that name something, without the ones that only point at it.
pub fn _content_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    return Ok(V::list({ let mut l6: Vec<V> = Vec::new();
    for x7 in rt::iter(&rt::method(&rt::g(n::G_CONTENT), "findall", &[v_clause.clone()], &[])?)? {
    let v_word = x7;
    if !(!rt::contains(&rt::g(n::G_POINTING), &v_word)? && !rt::contains(&rt::g(n::G_A_STRETCH), &v_word)?) { continue; }
    l6.push(v_word.clone());
    }
l6 }));
}
static SIG__content_words: rt::Sig = rt::Sig { name: "_content_words", params: &["clause"], positional: 1, vararg: false, kwarg: false };

/// True when the wear is about their work or their course, and nothing else.
///
/// "work is killing me" and "my job is a pain" are the job itself; "this spreadsheet is killing
/// me" is one task inside it, which wants a question about the task.
pub fn _is_a_role(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    let mut v_content = V::Undef;
    v_content = self::_content_words(&[v_clause.clone()])?;
    return Ok(V::Bool((rt::truthy(&v_content) && { let mut r10 = true;
    'g10: for x11 in rt::iter(&v_content)? {
    let v_word = x11;
    if !rt::contains(&rt::g(n::G_ROLE), &v_word)? { r10 = false; break 'g10; }
    }
r10 })));
}
static SIG__is_a_role: rt::Sig = rt::Sig { name: "_is_a_role", params: &["clause"], positional: 1, vararg: false, kwarg: false };

/// True when the clause names something to be done, not just a stretch of time.
///
/// "this week has been a nightmare" and "the last few days have been a slog" name a week and
/// days, and a question about where they are up to with the job is nonsense for both.
pub fn _names_a_job(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    let mut v_content = V::Undef;
    v_content = self::_content_words(&[v_clause.clone()])?;
    return Ok(V::Bool((rt::truthy(&v_content) && !{ let mut r14 = true;
    'g14: for x15 in rt::iter(&v_content)? {
    let v_word = x15;
    if !rt::contains(&rt::g(n::G_NOT_A_JOB), &v_word)? { r14 = false; break 'g14; }
    }
r14 })));
}
static SIG__names_a_job: rt::Sig = rt::Sig { name: "_names_a_job", params: &["clause"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_trouble, rt::import_from(crate::compose::ID, "trouble")?);
    rt::gset(n::G_WEAR, rt::pattern(rt::k(K + 6), &V::Int(64))?);
    rt::gset(n::G_PILE, rt::pattern(rt::k(K + 7), &V::Int(64))?);
    rt::gset(n::G_MONEY, rt::b(B::frozenset, &[rt::k(K + 8).clone()], &[])?);
    rt::gset(n::G_WEATHER, rt::b(B::frozenset, &[rt::k(K + 9).clone()], &[])?);
    rt::gset(n::G_A_STRETCH, rt::b(B::frozenset, &[rt::k(K + 10).clone()], &[])?);
    rt::gset(n::G_EXTRA_BODY, rt::b(B::frozenset, &[rt::k(K + 11).clone()], &[])?);
    rt::gset(n::G_NOT_A_JOB, rt::b(B::frozenset, &[rt::k(K + 12).clone()], &[])?);
    rt::gset(n::G_POINTING, rt::b(B::frozenset, &[rt::k(K + 13).clone()], &[])?);
    rt::gset(n::G_ROLE, rt::b(B::frozenset, &[rt::k(K + 14).clone()], &[])?);
    rt::gset(n::G_PILE_REPLIES, rt::k(K + 15).clone());
    rt::gset(n::G_JOB_REPLIES, rt::k(K + 16).clone());
    rt::gset(n::G_ROLE_REPLIES, rt::k(K + 17).clone());
    rt::gset(n::G_CONTENT, rt::pattern(rt::k(K + 18 /* [a-z0-9']+ */), &V::Int(0))?);
    rt::gset(n::G_pool, rt::def(&SIG_pool, vec![], self::pool));
    rt::gset(n::G_reads_as_worn, rt::def(&SIG_reads_as_worn, vec![V::Undef, V::None, rt::k(K + 3 /*  */).clone()], self::reads_as_worn));
    rt::gset(n::G__shape, rt::def(&SIG__shape, vec![V::Undef, V::None], self::_shape));
    rt::gset(n::G__content_words, rt::def(&SIG__content_words, vec![], self::_content_words));
    rt::gset(n::G__is_a_role, rt::def(&SIG__is_a_role, vec![], self::_is_a_role));
    rt::gset(n::G__names_a_job, rt::def(&SIG__names_a_job, vec![], self::_names_a_job));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
