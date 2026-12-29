//! Generated from `bot/compose/doubt.py` by tools/py2rs.py.
//!
//! A doubt on top of "get it looked at" is "was that an overreaction", and it was not.
//!
//! `bot/compose/verdict` answers "is that bad" over an answer from the knowledge base, and it does
//! that well. Where it stands aside, chat's acknowledgement pool closes the conversation instead:
//! after "Get it checked by a GP within two weeks" the person asked "is that bad" and got "Alright
//! then - good luck with it.", and the same pool answered "is that ok" and "is that enough" with the
//! same sign-off. The acknowledgement pool is for the end of a topic, and this is not the end of one.
//!
//! Only the shape this file can answer is here. A doubt on top of an answer that named somebody to
//! see or somewhere to go ("get it checked", "see your GP", "ring 111", "go to A&E") is asking
//! whether the call was fussing, and the answer is that it was not: the call is the point of the
//! answer above. Every other doubt is left to the composer and to chat, because what it is about is
//! in the answer above and guessing at it from here is how a sentence lands about the wrong thing.
//!
//! Nothing here names a symptom, a body part, a person or a pronoun, so it cannot say whose it is.
//! A safety, urgent, grief or loss answer is never read back: after one of those the person has
//! already been told what to do now, and a line about the call being right is not the next thing.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 21;
const K: u32 = 785;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 656;
    pub const G_pick: u32 = 657;
    pub const G_BARE_DOUBT: u32 = 658;
    pub const G_QUANTITY_ASK: u32 = 659;
    pub const G_CALL_MADE: u32 = 660;
    pub const G_CARE_NAMED: u32 = 661;
    pub const G_SOMEBODY_TOLD_THEM: u32 = 662;
    pub const G_TOLD: u32 = 663;
    pub const G_CARE_LINES: u32 = 664;
    pub const G_NOT_READ_BACK: u32 = 665;
    pub const G__last_bot: u32 = 666;
    pub const G_reads_as_a_doubt: u32 = 667;
    pub const G__the_line_behind: u32 = 668;
    pub const G_reply_for: u32 = 669;
}


/// The bot's last line before this turn, as (text, module).
pub fn _last_bot(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_text = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 0 /* turns */))? } else { V::None };
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(rt::k(K + 1).clone());
    }
    'l2: for x1 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_turn = x1;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l2;
        }
        v_text = rt::str(&{ let o3 = rt::get(&v_turn, rt::k(K + 3 /* bot */))?; if rt::truthy(&o3) { o3 } else { rt::k(K + 2 /*  */).clone() } });
        if rt::truthy(&v_text) {
            return Ok(V::tuple(vec![v_text.clone(), rt::str(&{ let o4 = rt::get(&v_turn, rt::k(K + 4 /* module */))?; if rt::truthy(&o4) { o4 } else { rt::k(K + 2 /*  */).clone() } })]));
        }
    }
    return Ok(rt::k(K + 1).clone());
}
static SIG__last_bot: rt::Sig = rt::Sig { name: "_last_bot", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the whole line is a doubt about the answer above and nothing else.
pub fn reads_as_a_doubt(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_flat = V::Undef;
    v_flat = rt::b(B::re_sub, &[rt::k(K + 5 /* [^a-z0-9 ]+ */).clone(), rt::k(K + 6 /*   */).clone(), rt::lower(&rt::str(&{ let o5 = v_clean.clone(); if rt::truthy(&o5) { o5 } else { rt::k(K + 2 /*  */).clone() } }))?], &[])?;
    v_flat = rt::strip(&rt::b(B::re_sub, &[rt::k(K + 7 /* \\s+ */).clone(), rt::k(K + 6 /*   */).clone(), v_flat.clone()], &[])?)?;
    return Ok(V::Bool((rt::truthy(&v_flat) && !rt::is_none(&rt::method(&rt::g(n::G_BARE_DOUBT), "match", &[v_flat.clone()], &[])?))));
}
static SIG_reads_as_a_doubt: rt::Sig = rt::Sig { name: "reads_as_a_doubt", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The person's own line that the answer above was answering, lowercased.
pub fn _the_line_behind(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 0 /* turns */))? } else { V::None };
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    'l7: for x6 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_turn = x6;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l7;
        }
        if rt::truthy(&rt::str(&{ let o8 = rt::get(&v_turn, rt::k(K + 3 /* bot */))?; if rt::truthy(&o8) { o8 } else { rt::k(K + 2 /*  */).clone() } })) {
            return Ok(rt::lower(&rt::str(&{ let o9 = rt::get(&v_turn, rt::k(K + 8 /* user */))?; if rt::truthy(&o9) { o9 } else { rt::k(K + 2 /*  */).clone() } }))?);
        }
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG__the_line_behind: rt::Sig = rt::Sig { name: "_the_line_behind", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The answer to a doubt on top of a call to get it seen, or None.
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_module = V::Undef;
    let mut v_behind = V::Undef;
    if !rt::truthy(&self::reads_as_a_doubt(&[v_clean.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_QUANTITY_ASK), "search", &[rt::lower(&rt::str(&{ let o10 = v_clean.clone(); if rt::truthy(&o10) { o10 } else { rt::k(K + 2 /*  */).clone() } }))?], &[])?) {
        return Ok(V::None);
    }
    let w11 = self::_last_bot(&[v_memory.clone()])?;
    let u11 = rt::unpack(&w11, 2)?;
    v_said = u11[0].clone();
    v_module = u11[1].clone();
    if (!rt::truthy(&v_said) || rt::contains(&rt::g(n::G_NOT_READ_BACK), &v_module)?) {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_CARE_NAMED), "search", &[v_said.clone()], &[])?) {
        return Ok(V::None);
    }
    v_behind = self::_the_line_behind(&[v_memory.clone()])?;
    if !(rt::truthy(&rt::method(&rt::g(n::G_SOMEBODY_TOLD_THEM), "search", &[v_behind.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_TOLD), "search", &[v_behind.clone()], &[])?)) {
        return Ok(V::None);
    }
    return Ok(crate::compose::pick(&[rt::g(n::G_CARE_LINES), v_memory.clone(), v_clean.clone()])?);
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_BARE_DOUBT, rt::pattern(rt::k(K + 9), &V::Int(0))?);
    rt::gset(n::G_QUANTITY_ASK, rt::pattern(rt::k(K + 10 /* \\b(?:enough|a lot|too much|too many|too often)\\b */), &V::Int(0))?);
    rt::gset(n::G_CALL_MADE, rt::k(K + 11).clone());
    rt::gset(n::G_CARE_NAMED, rt::pattern(&rt::add(rt::k(K + 12 /* (?:^|[.!?]\\s+)(?:then |also |first )? */), &rt::g_checked(n::G_CALL_MADE, "CALL_MADE")?)?, &V::Int(2))?);
    rt::gset(n::G_SOMEBODY_TOLD_THEM, rt::pattern(rt::k(K + 13), &V::Int(2))?);
    rt::gset(n::G_TOLD, rt::pattern(rt::k(K + 14), &V::Int(2))?);
    rt::gset(n::G_CARE_LINES, rt::k(K + 15).clone());
    rt::gset(n::G_NOT_READ_BACK, rt::b(B::frozenset, &[rt::k(K + 16).clone()], &[])?);
    rt::gset(n::G__last_bot, rt::def(&SIG__last_bot, vec![], self::_last_bot));
    rt::gset(n::G_reads_as_a_doubt, rt::def(&SIG_reads_as_a_doubt, vec![], self::reads_as_a_doubt));
    rt::gset(n::G__the_line_behind, rt::def(&SIG__the_line_behind, vec![], self::_the_line_behind));
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![], self::reply_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
