//! Generated from `bot/compose/moving.py` by tools/py2rs.py.
//!
//! A move is news, but it is not good news: the bot asks about it instead of cheering it.
//!
//! `im moving out next month` was answered "That's lovely news - and something to look forward to. How
//! are the plans going?" (`NEWS_TO_COME`, reached through `goodnews.reads_as_news_to_come`, which only
//! asks whether the thing is ahead). People move out after a breakup, an eviction or a rent rise at
//! least as often as into their first flat, and the reader who is being evicted gets congratulated. The
//! move is the one thing ahead that a friend never cheers blind: they ask where to and how the person
//! feels about it.
//!
//! What is here:
//!
//! - `reads_as_a_move` - a move said as a thing ahead or just done, without a word that makes it good
//!   ("into our first flat", "finally", "we got the keys") and without the lines that are their own
//!   kind of news ("moving in with my girlfriend" is a step; "moving abroad" is a plan with a job in
//!   it). It also stands aside for a line that is clearly not glad (`_AHEAD_BAD`, and the mortal
//!   `goodnews` guards) because those keep the reading they already have.
//! - `reply_for` - the pool that asks, with the two halves of it named ("are you glad to be going, or
//!   is it just what has to happen"), so either reader gets an answer that fits.
//!
//! The good reason keeps the congratulations: `we are moving into our first flat in june` is a thing to
//! look forward to and is answered by the card for it, and this module never takes a line another
//! module reads better (`greeting` only reaches here when nothing else answered).

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 55;
const K: u32 = 5771;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 7514;
    pub const G_fallback: u32 = 7515;
    pub const G_goodnews: u32 = 7516;
    pub const G_A_MOVE: u32 = 7517;
    pub const G_A_MOVE_NOUN: u32 = 7518;
    pub const G_GLAD: u32 = 7519;
    pub const G_NOT_GLAD: u32 = 7520;
    pub const G_ADVICE: u32 = 7521;
    pub const G_ITS_OWN_NEWS: u32 = 7522;
    pub const G_MANY: u32 = 7523;
    pub const G_reads_as_a_move: u32 = 7524;
    pub const G_reads_as_a_move_cheered: u32 = 7525;
    pub const G_reply_for: u32 = 7526;
}


/// True when the line is a move said without saying it is a glad one.
///
/// The guards are the ones this reading needs to stay out of the way: a reason to be glad takes the
/// line (the news-to-come pool and the card for a first flat both answer it better than a question
/// that asks whether they are glad), and so does a line that is plainly not glad - those readers
/// are already answered by the pools for a bad week, and asking "are you glad to be going" of
/// somebody being evicted is the failure this module exists to prevent, said backwards.
pub fn reads_as_a_move(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_clean = V::Undef;
    v_clean = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_clean) || rt::contains(&v_clean, rt::k(K + 2 /* ? */))?) {
        return Ok(V::Bool(false));
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G_A_MOVE), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_MOVE_NOUN), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_GLAD), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_ITS_OWN_NEWS), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_NOT_GLAD), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_ADVICE), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG_reads_as_a_move: rt::Sig = rt::Sig { name: "reads_as_a_move", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The move the composer would have congratulated: the reading, and the pool behind the fault.
///
/// A move said ahead is read as news to come by `goodnews.reads_as_news_to_come`, and that is what
/// reached the pool which looks forward ("That's lovely news - and something to look forward to")
/// at a person who may be leaving a marriage. Only that line is taken here: a move the composer
/// files ("Noted: you move house on the 20th") keeps its filing, because the date is the thing to
/// remember and a question about it loses the date; and a move already behind the person ("i moved
/// house last september") is not ahead at all, so it never enters the reading.
pub fn reads_as_a_move_cheered(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_clean = V::Undef;
    v_clean = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o2 = v_text.clone(); if rt::truthy(&o2) { o2 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&self::reads_as_a_move(&[v_clean.clone()])?) {
        return Ok(V::Bool(false));
    }
    let r3: Result<(), rt::Exc> = 't3: {
        return Ok(V::Bool(rt::truthy(&rt::tr!('t3, crate::compose::goodnews::ahead_of_now(&[v_clean.clone()])))));
        Ok(())
    };
    if let Err(e3) = r3 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG_reads_as_a_move_cheered: rt::Sig = rt::Sig { name: "reads_as_a_move_cheered", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// One of the pool's lines for a move, or None when the line is something else.
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    if !rt::truthy(&self::reads_as_a_move_cheered(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    let r4: Result<(), rt::Exc> = 't4: {
        return Ok(rt::tr!('t4, crate::compose::fallback_chain::_choose(&[rt::g(n::G_MANY), { let o6 = v_memory.clone(); if rt::truthy(&o6) { o6 } else { V::dict(rt::Dict::default()) } }, rt::tr!('t4, rt::method(rt::k(K + 0 /*   */), "join", &[rt::tr!('t4, rt::split(&rt::tr!('t4, rt::lower(&rt::str(&{ let o7 = v_text.clone(); if rt::truthy(&o7) { o7 } else { rt::k(K + 1 /*  */).clone() } })))))], &[])), V::None])));
        Ok(())
    };
    if let Err(e4) = r4 {
        {
            return Ok(V::None);
        }
    }
    unreachable!();
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_fallback, rt::import_from(crate::compose::ID, "fallback")?);
    rt::gset(n::G_goodnews, rt::import_from(crate::compose::ID, "goodnews")?);
    rt::gset(n::G_A_MOVE, rt::pattern(rt::k(K + 3), &V::Int(2))?);
    rt::gset(n::G_A_MOVE_NOUN, rt::pattern(rt::k(K + 4), &V::Int(2))?);
    rt::gset(n::G_GLAD, rt::pattern(rt::k(K + 5), &V::Int(2))?);
    rt::gset(n::G_NOT_GLAD, rt::pattern(rt::k(K + 6), &V::Int(2))?);
    rt::gset(n::G_ADVICE, rt::pattern(rt::k(K + 7), &V::Int(2))?);
    rt::gset(n::G_ITS_OWN_NEWS, rt::pattern(rt::k(K + 8), &V::Int(2))?);
    rt::gset(n::G_MANY, rt::k(K + 9).clone());
    rt::gset(n::G_reads_as_a_move, rt::def(&SIG_reads_as_a_move, vec![], self::reads_as_a_move));
    rt::gset(n::G_reads_as_a_move_cheered, rt::def(&SIG_reads_as_a_move_cheered, vec![], self::reads_as_a_move_cheered));
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![V::Undef, V::None], self::reply_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
