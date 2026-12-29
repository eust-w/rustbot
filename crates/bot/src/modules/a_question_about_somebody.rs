//! Generated from `bot/modules/a_question_about_somebody.py` by tools/py2rs.py.
//!
//! A question about somebody the chat has never named asks who they mean.
//!
//! The first line of a chat has nobody in it. Every way of asking a fact about a person was answered
//! as if the chat held one, and each in its own wrong way:
//!
//!     how old are they       -> You haven't told me how old they are.
//!     how old is he          -> I'm not sure about that one, sorry - I'd rather not guess. ...
//!     what do they do        -> I don't know enough to answer that honestly. ...
//!     where does she work    -> You would have to ask her - that is not a thing I can look up.
//!     whats their name       -> I don't know it yet.
//!
//! None of those is an answer to the line. A denial about something the person "hasn't told" us is a
//! claim about a conversation that has not happened; the hedge is the bot shrugging at a question it
//! understood perfectly; "you would have to ask her" hands the answer to a her the chat has never been
//! told about. What is missing is the person, so the reply asks for them, in the words the receipt
//! reader already uses when a figure arrives with nobody attached ("hes 9" -> "Who's 9?").
//!
//! The rule is one question, asked once: is there a chat behind this line? `bot/memory.there_is_a_chat`
//! is the chat's own answer to that, the same one every reader that leans on the past asks. With a
//! chat behind it the pronoun points at somebody real and this module says nothing - "my son is 14"
//! then "how old is he" is still answered "Your son is 14." by the store.
//!
//! With nobody behind it, the line still has to be asking about a person: a third party named only by
//! a pronoun, in a line that asks something, with nobody in the line to be about. "how do you know if
//! they like you" is about the pair of them and the person asking, "what should i do if they dont text
//! back" is about people in general, and "how old is the dog" names the dog - all three keep whatever
//! the bot would have said, because asking "who do you mean?" there is asking the person to repeat
//! themselves.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 421;
const K: u32 = 66214;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 32343;
    pub const G_pick: u32 = 32344;
    pub const G_WHO_IS_IT: u32 = 32345;
    pub const G_PRIORITY: u32 = 32346;
    pub const G_A_THIRD_PARTY: u32 = 32347;
    pub const G_SOMEBODY_IN_THE_LINE: u32 = 32348;
    pub const G_NAMES_THEM: u32 = 32349;
    pub const G_A_FACT_ABOUT_THEM: u32 = 32350;
    pub const G_AN_ASK: u32 = 32351;
    pub const G__there_is_a_chat: u32 = 32352;
    pub const G__flat: u32 = 32353;
    pub const G_about_somebody_unnamed: u32 = 32354;
    pub const G_respond: u32 = 32355;
}


/// Whether the person said anything before this line.
///
/// The rule the reply leans on is the chat's: a reply about a past line needs a past line, and on
/// a first message there is none. Every reader that leans on the chat asks this one question, so
/// it is asked once, here, off the key the runtime writes.
pub fn _there_is_a_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 0 /* turns */))? } else { V::None };
    'l3: for x1 in rt::iter(&{ let o2 = v_turns.clone(); if rt::truthy(&o2) { o2 } else { rt::k(K + 1).clone() } })? {
        v_turn = x1;
        if (rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::strip(&rt::str(&{ let o4 = rt::get(&v_turn, rt::k(K + 3 /* user */))?; if rt::truthy(&o4) { o4 } else { rt::k(K + 2 /*  */).clone() } }))?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__there_is_a_chat: rt::Sig = rt::Sig { name: "_there_is_a_chat", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The line with its case, spacing and end punctuation taken off.
pub fn _flat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::str(&{ let o5 = v_text.clone(); if rt::truthy(&o5) { o5 } else { rt::k(K + 2 /*  */).clone() } }))?, "replace", &[rt::k(K + 5 /* ’ */).clone(), rt::k(K + 6 /* ' */).clone()], &[])?)?], &[])?);
}
static SIG__flat: rt::Sig = rt::Sig { name: "_flat", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Is this an ask about a third party the chat has never been told about?
pub fn about_somebody_unnamed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    if rt::truthy(&self::_there_is_a_chat(&[v_memory.clone()])?) {
        return Ok(V::Bool(false));
    }
    v_said = self::_flat(&[v_text.clone()])?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    if (!rt::truthy(&rt::method(&rt::g(n::G_AN_ASK), "search", &[v_said.clone()], &[])?) && !rt::contains(&v_said, rt::k(K + 7 /* ? */))?) {
        return Ok(V::Bool(false));
    }
    if (!rt::truthy(&rt::method(&rt::g(n::G_A_THIRD_PARTY), "search", &[v_said.clone()], &[])?) || !rt::truthy(&rt::method(&rt::g(n::G_A_FACT_ABOUT_THEM), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((!rt::truthy(&rt::method(&rt::g(n::G_SOMEBODY_IN_THE_LINE), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_NAMES_THEM), "search", &[v_said.clone()], &[])?))));
}
static SIG_about_somebody_unnamed: rt::Sig = rt::Sig { name: "about_somebody_unnamed", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Asking who they mean, or None for every other line.
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::about_somebody_unnamed(&[v_text.clone(), v_memory.clone()])?) {
        return Ok(V::None);
    }
    if !rt::is_none(&rt::g(n::G_pick)) {
        let r6: Result<(), rt::Exc> = 't6: {
            return Ok(rt::tr!('t6, rt::call(&rt::g(n::G_pick), &[rt::g(n::G_WHO_IS_IT), v_memory.clone(), rt::tr!('t6, self::_flat(&[v_text.clone()]))], &[])));
            Ok(())
        };
        if let Err(e6) = r6 {
            {
            }
        }
    }
    return Ok(rt::index(&rt::g(n::G_WHO_IS_IT), &V::Int(0))?);
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    let r7: Result<(), rt::Exc> = 't7: {
        rt::gset(n::G_pick, rt::tr!('t7, rt::import_from(crate::compose::ID, "pick")));
        Ok(())
    };
    if let Err(e7) = r7 {
        {
            rt::gset(n::G_pick, V::None);
        }
    }
    rt::gset(n::G_WHO_IS_IT, rt::k(K + 8).clone());
    rt::gset(n::G_PRIORITY, V::Int(7300));
    rt::gset(n::G_A_THIRD_PARTY, rt::pattern(rt::k(K + 9 /* \\b(?:he|she|him|her|his|hers|they|them|their|theirs)\\b */), &V::Int(2))?);
    rt::gset(n::G_SOMEBODY_IN_THE_LINE, rt::pattern(rt::k(K + 10), &V::Int(2))?);
    rt::gset(n::G_NAMES_THEM, rt::pattern(rt::k(K + 11 /* \\b(?:my|our|the|this|that|these|those)\\s+[a-z][a-z'-]{1,} */), &V::Int(2))?);
    rt::gset(n::G_A_FACT_ABOUT_THEM, rt::pattern(rt::k(K + 12), &V::Int(2))?);
    rt::gset(n::G_AN_ASK, rt::pattern(rt::k(K + 13), &V::Int(2))?);
    rt::gset(n::G__there_is_a_chat, rt::def(&SIG__there_is_a_chat, vec![], self::_there_is_a_chat));
    rt::gset(n::G__flat, rt::def(&SIG__flat, vec![], self::_flat));
    rt::gset(n::G_about_somebody_unnamed, rt::def(&SIG_about_somebody_unnamed, vec![], self::about_somebody_unnamed));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
