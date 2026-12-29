//! Generated from `bot/memory/hope.py` by tools/py2rs.py.
//!
//! A hopeful aside after the advice: "fingers crossed", "with luck", "hope it works".
//!
//! People end a turn about a job in hand with a wish, not a question. The bot answered them badly
//! in three different ways, all of them because the line names nothing to look up:
//!
//! * "fingers crossed" after the condensation answer reached the health entry about fingers going
//!   white, and the person who had just been told to open a window was told about Raynaud's;
//! * "with luck" came back as "The same goes for the luck: use the extractor fan ..." - the detail
//!   reader took the word as a part of the answer;
//! * "hope it works" was filed away as a receipt: "Got it - hope it works."
//!
//! None of those is what a friend says. A friend says the wish back, briefly, warmly, and leaves the
//! door open: "Fingers crossed. Tell me how it goes." That is the whole reply, so this module has one
//! pool and no knowledge in it.
//!
//! The reading is strict, because a line with something of its own in it belongs to whatever answers
//! that thing:
//!
//! * the whole line has to be the wish and the fillers around it ("ok fingers crossed", "fingers
//!   crossed for me", "with any luck", "touch wood", "hope so", "i hope it does the trick"): a line
//!   that says anything else ("im going to rome, fingers crossed") is left alone;
//! * a hope about somebody or something named ("hope you feel better", "hope the scan goes well") is
//!   a wish for a person, not an aside about the plan, so it is left to the greeting, which knows how
//!   to answer a good wish;
//! * asking is not hoping: a line with a question mark is a question ("any luck?"), and the answer is
//!   what they found, not a wish back.
//!
//! The wish people make most of all is "good luck", and it was the one shape missing: after an answer
//! it fell past this module to whatever had just answered, which printed the answer again - the
//! marathon programme came back word for word under "alright then, good luck", "good luck!" and
//! "right, best of luck". No line of that shape names anything to look up, so it belongs here with
//! the rest.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 325;
const K: u32 = 58613;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 26352;
    pub const G_FILLER: u32 = 26353;
    pub const G_WISH: u32 = 26354;
    pub const G_GROUPS: u32 = 26355;
    pub const G__FINGERS: u32 = 26356;
    pub const G__WOOD: u32 = 26357;
    pub const G__LUCK: u32 = 26358;
    pub const G__GOOD_LUCK: u32 = 26359;
    pub const G__group: u32 = 26360;
    pub const G_FOR_SOMEONE: u32 = 26361;
    pub const G_reading: u32 = 26362;
    pub const G_answer_for: u32 = 26363;
}


pub fn _group(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    if rt::truthy(&rt::method(&rt::g(n::G__GOOD_LUCK), "search", &[v_line.clone()], &[])?) {
        return Ok(rt::k(K + 0 /* goodluck */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__FINGERS), "search", &[v_line.clone()], &[])?) {
        return Ok(rt::k(K + 1 /* fingers */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__WOOD), "search", &[v_line.clone()], &[])?) {
        return Ok(rt::k(K + 2 /* wood */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__LUCK), "search", &[v_line.clone()], &[])?) {
        return Ok(rt::k(K + 3 /* luck */).clone());
    }
    return Ok(rt::k(K + 4 /* hope */).clone());
}
static SIG__group: rt::Sig = rt::Sig { name: "_group", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// Whether the whole line is a hopeful aside about the thing in hand.
pub fn reading(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    v_line = rt::strip(&rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 5 /*  */).clone() } }))?;
    if (!rt::truthy(&v_line) || rt::contains(&v_line, rt::k(K + 6 /* ? */))?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_FOR_SOMEONE), "search", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_WISH), "match", &[v_line.clone()], &[])?)));
}
static SIG_reading: rt::Sig = rt::Sig { name: "reading", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The brief reply to a hopeful aside, or None when the line is not one.
pub fn answer_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_pool = V::Undef;
    let mut v_count = V::Undef;
    if !rt::truthy(&self::reading(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    v_pool = rt::index(&rt::g(n::G_GROUPS), &self::_group(&[rt::str(&{ let o2 = v_text.clone(); if rt::truthy(&o2) { o2 } else { rt::k(K + 5 /*  */).clone() } })])?)?;
    if rt::isa(&v_memory, &[B::dict]) {
        v_count = rt::get(&v_memory, rt::k(K + 7 /* hope_said */))?;
        v_count = if rt::isa(&v_count, &[B::int]) { rt::add(&v_count, &V::Int(1))? } else { V::Int(1) };
        let w3 = v_count.clone();
        rt::set_index(&v_memory, rt::k(K + 7 /* hope_said */), w3)?;
        return Ok(rt::index(&v_pool, &rt::rem(&rt::sub(&v_count, &V::Int(1))?, &V::int(rt::len(&v_pool)?))?)?);
    }
    return Ok(rt::index(&v_pool, &V::Int(0))?);
}
static SIG_answer_for: rt::Sig = rt::Sig { name: "answer_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_FILLER, rt::k(K + 8).clone());
    rt::gset(n::G_WISH, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_FILLER, "FILLER")?, rt::k(K + 9))?, &rt::g_checked(n::G_FILLER, "FILLER")?)?, rt::k(K + 10 /* [!. ]*$ */))?, &V::Int(2))?);
    rt::gset(n::G_GROUPS, rt::k(K + 11).clone());
    rt::gset(n::G__FINGERS, rt::pattern(rt::k(K + 12 /* \\b(?:fingers|thumbs)\\b */), &V::Int(2))?);
    rt::gset(n::G__WOOD, rt::pattern(rt::k(K + 13 /* touch\\s+wood */), &V::Int(2))?);
    rt::gset(n::G__LUCK, rt::pattern(rt::k(K + 14 /* \\bluck\\b */), &V::Int(2))?);
    rt::gset(n::G__GOOD_LUCK, rt::pattern(rt::k(K + 15 /* \\b(?:good|best\\s+of|all\\s+the)\\s+luck\\b|\\ball\\s+the\\s+best\\b */), &V::Int(2))?);
    rt::gset(n::G__group, rt::def(&SIG__group, vec![], self::_group));
    rt::gset(n::G_FOR_SOMEONE, rt::pattern(rt::k(K + 16 /* \\bhope\\s+(?:you|your|he|she|they|it\\s+goes|the|everything)\\b */), &V::Int(2))?);
    rt::gset(n::G_reading, rt::def(&SIG_reading, vec![], self::reading));
    rt::gset(n::G_answer_for, rt::def(&SIG_answer_for, vec![], self::answer_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
