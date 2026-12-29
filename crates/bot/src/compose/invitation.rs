//! Generated from `bot/compose/invitation.py` by tools/py2rs.py.
//!
//! An invitation to the bot is a person asking for company, and nothing in the composer heard it.
//!
//! "do you fancy a walk" is not a question about anything in the world: it is one person asking
//! another along. Every reading in `bot/compose/fallback.py` hears it as a question anyway, so it
//! reached the search hedge ("that's beyond what I know well, sorry") or, said the other way, the
//! intake form ("Got it. Is there anything you'd like a hand with?"). Neither is what a person hears
//! when they invite someone out, and neither is what a friend says back.
//!
//! A friend who cannot come does not do either. They say no to the coming - plainly, without
//! apologising for existing and without pretending they could - and they say yes to the thing: where
//! would you go, what is on, who is going. So the refusal comes first and the next question is about
//! the thing invited to, which is what `TOGETHER_AT` picks the pool by.
//!
//! Only a line spoken to the bot is an invitation. "i want to go for a pint" is their own plan and
//! "we went for a walk" is their news, so the shape has to be addressed ("do you fancy", "shall we")
//! or start at the verb with nothing in front of it ("fancy a brew", "want to grab a coffee").
//!
//! `bot/modules/invitation.py` is the turn: it asks this reading and proposes the line, at a
//! PRIORITY below the knowledge base, so a thing the answers do know keeps its answer ("shall we get
//! a takeaway" still gets the fish and chips, "you up for a curry on friday" the quick curry).

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 43;
const K: u32 = 5039;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 6730;
    pub const G_compose_pick: u32 = 6731;
    pub const G_INVITED: u32 = 6732;
    pub const G_INVITED_AT_THE_START: u32 = 6733;
    pub const G_NOT_THEIRS: u32 = 6734;
    pub const G_NOT_WANTED: u32 = 6735;
    pub const G_NOT_AN_INVITE: u32 = 6736;
    pub const G_PRESENCE: u32 = 6737;
    pub const G_NOT_PRESENCE: u32 = 6738;
    pub const G_ASKING_IF_IM_HERE: u32 = 6739;
    pub const G_TOGETHER_AT: u32 = 6740;
    pub const G_TOGETHER_REPLIES: u32 = 6741;
    pub const G_PRESENCE_REPLIES: u32 = 6742;
    pub const G__the_invitation: u32 = 6743;
    pub const G_reply_for: u32 = 6744;
}


/// Which pool answers an invitation to the bot, or None when the line is not one.
pub fn _the_invitation(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_present = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_pattern = V::Undef;
    v_text = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1 = v_clean.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_text) || rt::truthy(&rt::method(&rt::g(n::G_ASKING_IF_IM_HERE), "match", &[v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_present = V::Bool((rt::truthy(&rt::method(&rt::g(n::G_PRESENCE), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_NOT_PRESENCE), "search", &[v_text.clone()], &[])?)));
    if (!rt::truthy(&v_present) && !rt::truthy(&rt::method(&rt::g(n::G_INVITED), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (!rt::truthy(&rt::method(&rt::g(n::G_INVITED_AT_THE_START), "match", &[v_text.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_NOT_THEIRS), "match", &[v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (!rt::truthy(&v_present) && (rt::truthy(&rt::method(&rt::g(n::G_NOT_WANTED), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NOT_AN_INVITE), "search", &[v_text.clone()], &[])?))) {
        return Ok(V::None);
    }
    if (rt::truthy(&v_present) && rt::truthy(&rt::method(&rt::g(n::G_NOT_AN_INVITE), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    'l3: for x2 in rt::iter(&rt::g(n::G_TOGETHER_AT))? {
        let w4 = x2;
        let u4 = rt::unpack(&w4, 2)?;
        v_kind = u4[0].clone();
        v_pattern = u4[1].clone();
        if rt::truthy(&rt::method(&v_pattern, "search", &[v_text.clone()], &[])?) {
            return Ok(rt::index(&rt::g(n::G_TOGETHER_REPLIES), &v_kind)?);
        }
    }
    if rt::truthy(&v_present) {
        return Ok(rt::g(n::G_PRESENCE_REPLIES));
    }
    return Ok(V::None);
}
static SIG__the_invitation: rt::Sig = rt::Sig { name: "_the_invitation", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The line an invitation to the bot gets, or None when the line is not one.
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_pool = V::Undef;
    v_clean = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o5 = v_text.clone(); if rt::truthy(&o5) { o5 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    v_pool = self::_the_invitation(&[v_clean.clone()])?;
    if !rt::truthy(&v_pool) {
        return Ok(V::None);
    }
    return Ok(crate::compose::pick(&[v_pool.clone(), v_memory.clone(), v_clean.clone()])?);
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_compose_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_INVITED, rt::pattern(rt::k(K + 2), &V::Int(0))?);
    rt::gset(n::G_INVITED_AT_THE_START, rt::pattern(rt::k(K + 3 /* ^(?:fancy|wanna|up\\s+for|shall\\s+we|we\\s+could|want\\s+to)\\b */), &V::Int(0))?);
    rt::gset(n::G_NOT_THEIRS, rt::pattern(rt::k(K + 4 /* ^(?:i|we|he|she|they|my|our|her|his|their)\\b */), &V::Int(0))?);
    rt::gset(n::G_NOT_WANTED, rt::pattern(rt::k(K + 5), &V::Int(0))?);
    rt::gset(n::G_NOT_AN_INVITE, rt::pattern(rt::k(K + 6), &V::Int(0))?);
    rt::gset(n::G_PRESENCE, rt::pattern(rt::k(K + 7), &V::Int(0))?);
    rt::gset(n::G_NOT_PRESENCE, rt::pattern(rt::k(K + 8), &V::Int(0))?);
    rt::gset(n::G_ASKING_IF_IM_HERE, rt::pattern(rt::k(K + 9), &V::Int(0))?);
    rt::gset(n::G_TOGETHER_AT, V::tuple(vec![V::tuple(vec![rt::k(K + 10 /* drink */).clone(), rt::pattern(rt::k(K + 11), &V::Int(0))?]), V::tuple(vec![rt::k(K + 12 /* meal */).clone(), rt::pattern(rt::k(K + 13), &V::Int(0))?]), V::tuple(vec![rt::k(K + 14 /* walk */).clone(), rt::pattern(rt::k(K + 15), &V::Int(0))?]), V::tuple(vec![rt::k(K + 16 /* screen */).clone(), rt::pattern(rt::k(K + 17), &V::Int(0))?]), V::tuple(vec![rt::k(K + 18 /* shopping */).clone(), rt::pattern(rt::k(K + 19), &V::Int(0))?]), V::tuple(vec![rt::k(K + 20 /* out */).clone(), rt::pattern(rt::k(K + 21), &V::Int(0))?]), V::tuple(vec![rt::k(K + 22 /* do */).clone(), rt::pattern(rt::k(K + 23), &V::Int(0))?])]));
    rt::gset(n::G_TOGETHER_REPLIES, rt::k(K + 24).clone());
    rt::gset(n::G_PRESENCE_REPLIES, rt::k(K + 25).clone());
    rt::gset(n::G__the_invitation, rt::def(&SIG__the_invitation, vec![], self::_the_invitation));
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![], self::reply_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
