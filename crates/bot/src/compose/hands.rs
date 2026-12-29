//! Generated from `bot/compose/hands.py` by tools/py2rs.py.
//!
//! A line that asks the bot to do something with its hands, or with what is on the person's screen.
//!
//! The composer already has the limit for a job in the world: "take the rubbish out", "put the kettle
//! on", "book me a table for two" are read by `fallback._acts_for_me` and answered with the plain
//! truth - no hands, no phone, nothing outside the chat - plus the half of the job the bot can do.
//! Its openers and its objects are the house's and the errand's, so the jobs that need a screen
//! rather than a pair of legs fell straight through:
//!
//!     set a timer for 20 mins      -> I'm listening - say more if it helps.
//!     add it to my calendar        -> I'm listening - say more if it helps.
//!     print it off for me          -> Got it. Is there anything you'd like a hand with?
//!     can you read my emails       -> I don't know enough to answer that honestly. A search should
//!                                     sort you out quickly.
//!     can you google it for me     -> I'm not sure about that one, sorry - I'd rather not guess.
//!
//! Every one of those is wrong in the same way. A search cannot read a person's post or set their
//! timer, so the pointer is not merely useless, it promises that somebody else can do what nobody
//! else can; and the stock nod leaves the person believing the thing was heard, which for a job said
//! to a machine reads as done. What a friend says is the limit in a few words and then the part that
//! can happen here: the words. "Can you email my boss" is a real ask with a real half - the message
//! can be written in the chat and sent from the person's phone.
//!
//! Three readings keep this off the lines that are not the ask:
//!
//!   - who it is said to. "can you send this to my boss" is an ask, "i need to send this to my boss"
//!     is the person's own next five minutes, and answering the second with a refusal is refusing a
//!     job nobody gave;
//!   - what is being done. "write a note to my mate", "draft an email to my boss" and "write a text
//!     to my mum" are the words themselves, which the bot can write, so they belong to the composer
//!     that drafts (`bot/compose/draft.py`) and not to this limit - while "write it up" and "type it
//!     up" are the same words going onto somebody's screen, which the bot cannot touch;
//!   - whether the ask points at something here. "print it off", "send this", "add it to my
//!     calendar" point back at the chat; "text him or call" points at a person and is the person's
//!     own choice, so it keeps whatever the composer says.
//!
//! It only ever speaks where the composer's own line was a place: the honest hedge pools (`UNKNOWN`
//! and its family) or the stock nod (`NEUTRAL`), and the "job in the world" pool for the asks whose
//! real half is the writing. A line the composer answers keeps its answer, and the one ask it already
//! answers well - "can you search the internet" is read as about-the-bot and told that nothing is
//! live on this end - is not said twice in different words.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 39;
const K: u32 = 4896;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 6628;
    pub const G_pick: u32 = 6629;
    pub const G__bare: u32 = 6630;
    pub const G_THROAT: u32 = 6631;
    pub const G_ASKED: u32 = 6632;
    pub const G_FOR_ME: u32 = 6633;
    pub const G_FLAT: u32 = 6634;
    pub const G_POINTS_HERE: u32 = 6635;
    pub const G_COMPOSE: u32 = 6636;
    pub const G_JOBS: u32 = 6637;
    pub const G_TO_ME: u32 = 6638;
    pub const G_LOOKUP: u32 = 6639;
    pub const G_A_HOW_TO_TAIL: u32 = 6640;
    pub const G_NOT_FOR_HELP: u32 = 6641;
    pub const G_OWN_PLAN: u32 = 6642;
    pub const G_NOT_A_JOB: u32 = 6643;
    pub const G_JOBS_UNAVAILABLE: u32 = 6644;
    pub const G_reads: u32 = 6645;
    pub const G_writes_the_words: u32 = 6646;
    pub const G_MAIL: u32 = 6647;
    pub const G_reply_for: u32 = 6648;
}


/// The line as these readings see it: lowercase, no punctuation, no apostrophes.
pub fn _bare(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(&rt::method(&rt::lower(&rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } }))?, "replace", &[rt::k(K + 1 /* ’ */).clone(), rt::k(K + 2 /* ' */).clone()], &[])?, "replace", &[rt::k(K + 2 /* ' */).clone(), rt::k(K + 0 /*  */).clone()], &[])?;
    return Ok(rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::b(B::re_sub, &[rt::k(K + 4 /* [^a-z0-9 ]+ */).clone(), rt::k(K + 3 /*   */).clone(), v_said.clone()], &[])?)?], &[])?);
}
static SIG__bare: rt::Sig = rt::Sig { name: "_bare", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The job this line asks the bot to do, or None.
///
/// One of "timer", "diary", "note", "send", "play", "read" or "lookup", and only for a line that asks
/// the bot itself. A how-to, the person's own errand, a report of a job already done, an ask for
/// the words rather than for the sending of them, and anything the bot can answer from what it
/// knows are all left to the part that knows about them.
pub fn reads(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_flat = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_shape = V::Undef;
    v_line = self::_bare(&[v_text.clone()])?;
    if (!rt::truthy(&v_line) || rt::gt(&V::int(rt::len(&rt::split(&v_line)?)?), &V::Int(18))?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_TO_ME), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_COMPOSE), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NOT_FOR_HELP), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_asked = V::Bool((rt::truthy(&rt::method(&rt::g(n::G_ASKED), "match", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_FOR_ME), "search", &[v_line.clone()], &[])?)));
    if (rt::truthy(&v_asked) && rt::truthy(&rt::method(&rt::g(n::G_LOOKUP), "search", &[v_line.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_HOW_TO_TAIL), "search", &[v_line.clone()], &[])?)) {
        return Ok(rt::k(K + 5 /* lookup */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_NOT_A_JOB), "match", &[v_line.clone()], &[])?) {
        return Ok(V::None);
    }
    v_flat = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_FLAT), "match", &[v_line.clone()], &[])?));
    if (!rt::truthy(&v_asked) && !rt::truthy(&v_flat)) {
        return Ok(V::None);
    }
    'l3: for x2 in rt::iter(&rt::g(n::G_JOBS))? {
        let w4 = x2;
        let u4 = rt::unpack(&w4, 2)?;
        v_kind = u4[0].clone();
        v_shape = u4[1].clone();
        if !rt::truthy(&rt::method(&v_shape, "search", &[v_line.clone()], &[])?) {
            continue 'l3;
        }
        if (rt::truthy(&v_flat) && !rt::truthy(&v_asked) && (rt::contains(rt::k(K + 6), &v_kind)? || rt::truthy(&rt::method(&rt::g(n::G_OWN_PLAN), "search", &[v_line.clone()], &[])?))) {
            if (!rt::truthy(&rt::method(&rt::g(n::G_POINTS_HERE), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_OWN_PLAN), "search", &[v_line.clone()], &[])?)) {
                return Ok(V::None);
            }
        }
        return Ok(v_kind.clone());
    }
    return Ok(V::None);
}
static SIG_reads: rt::Sig = rt::Sig { name: "reads", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True for the asks whose half the bot can do is the writing: a message, a note, a page.
///
/// `_acts_for_me` in the composer answers a job in the world with "what to say when you ring",
/// which is the right half of a phone call and the wrong one of an email: the thing asked for
/// there is the words themselves.
pub fn writes_the_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::Bool(rt::contains(rt::k(K + 7), &self::reads(&[v_text.clone()])?)?));
}
static SIG_writes_the_words: rt::Sig = rt::Sig { name: "writes_the_words", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The reply for an ask the bot has no hands for, or None when the line is not one.
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_kind = V::Undef;
    let mut v_pool = V::Undef;
    v_kind = self::reads(&[v_text.clone()])?;
    if !rt::truthy(&v_kind) {
        return Ok(V::None);
    }
    if rt::eq_str(&v_kind, "lookup") {
        let _ = rt::import_from(crate::compose::ID, "fallback")?;
        return Ok(crate::compose::pick(&[rt::index(&rt::g(crate::compose::fallback::n::G_ABOUT_SELF), rt::k(K + 8 /* online */))?, v_memory.clone(), self::_bare(&[v_text.clone()])?])?);
    }
    v_pool = rt::index(&rt::g(n::G_JOBS_UNAVAILABLE), &v_kind)?;
    if rt::eq_str(&v_kind, "read") {
        v_pool = if rt::truthy(&rt::method(&rt::g(n::G_MAIL), "search", &[self::_bare(&[v_text.clone()])?], &[])?) { V::tuple(vec![rt::index(&v_pool, &V::Int(2))?]) } else { rt::slice(&v_pool, &V::None, &V::Int(2), &V::None)? };
    }
    return Ok(crate::compose::pick(&[v_pool.clone(), v_memory.clone(), self::_bare(&[v_text.clone()])?])?);
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G__bare, rt::def(&SIG__bare, vec![], self::_bare));
    rt::gset(n::G_THROAT, rt::k(K + 10).clone());
    rt::gset(n::G_ASKED, rt::pattern(&rt::add(&rt::add(rt::k(K + 11 /* ^ */), &rt::g_checked(n::G_THROAT, "THROAT")?)?, rt::k(K + 12))?, &V::Int(0))?);
    rt::gset(n::G_FOR_ME, rt::pattern(rt::k(K + 13 /* \\b(?:for me|for us|on my behalf)\\b */), &V::Int(0))?);
    rt::gset(n::G_FLAT, rt::pattern(&rt::add(&rt::add(rt::k(K + 11 /* ^ */), &rt::g_checked(n::G_THROAT, "THROAT")?)?, rt::k(K + 14))?, &V::Int(0))?);
    rt::gset(n::G_POINTS_HERE, rt::pattern(rt::k(K + 15), &V::Int(0))?);
    rt::gset(n::G_COMPOSE, rt::pattern(rt::k(K + 16), &V::Int(0))?);
    rt::gset(n::G_JOBS, V::tuple(vec![V::tuple(vec![rt::k(K + 17 /* timer */).clone(), rt::pattern(rt::k(K + 18 /* \\b(?:timer|countdown|stopwatch|alarm)\\b */), &V::Int(0))?]), V::tuple(vec![rt::k(K + 19 /* diary */).clone(), rt::pattern(rt::k(K + 20 /* \\b(?:calendar|diary|planner)\\b */), &V::Int(0))?]), V::tuple(vec![rt::k(K + 21 /* note */).clone(), rt::pattern(rt::k(K + 22), &V::Int(0))?]), V::tuple(vec![rt::k(K + 23 /* send */).clone(), rt::pattern(rt::k(K + 24), &V::Int(0))?]), V::tuple(vec![rt::k(K + 25 /* play */).clone(), rt::pattern(rt::k(K + 26), &V::Int(0))?]), V::tuple(vec![rt::k(K + 9 /* read */).clone(), rt::pattern(rt::k(K + 27), &V::Int(0))?])]));
    rt::gset(n::G_TO_ME, rt::pattern(rt::k(K + 28), &V::Int(0))?);
    rt::gset(n::G_LOOKUP, rt::pattern(rt::k(K + 29), &V::Int(0))?);
    rt::gset(n::G_A_HOW_TO_TAIL, rt::pattern(rt::k(K + 30), &V::Int(0))?);
    rt::gset(n::G_NOT_FOR_HELP, rt::pattern(rt::k(K + 31), &V::Int(0))?);
    rt::gset(n::G_OWN_PLAN, rt::pattern(rt::k(K + 32), &V::Int(0))?);
    rt::gset(n::G_NOT_A_JOB, rt::pattern(rt::k(K + 33), &V::Int(0))?);
    rt::gset(n::G_JOBS_UNAVAILABLE, rt::k(K + 34).clone());
    rt::gset(n::G_reads, rt::def(&SIG_reads, vec![], self::reads));
    rt::gset(n::G_writes_the_words, rt::def(&SIG_writes_the_words, vec![], self::writes_the_words));
    rt::gset(n::G_MAIL, rt::pattern(rt::k(K + 35 /* \\b(?:e-?mails?|inbox|mailbox|mail|messages?)\\b */), &V::Int(0))?);
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![], self::reply_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
