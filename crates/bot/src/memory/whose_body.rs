//! Generated from `bot/memory/whose_body.py` by tools/py2rs.py.
//!
//! Whose body a line is about when it says "he", "she" or "they" and no name.
//!
//! "my dad is 70" then "hes got a bad hip" is one person's trouble told over two turns, and the
//! second turn names nobody: the "he" is the dad the chat has just named. Read as the speaker's own
//! body it got "Sorry to hear it - go easy on yourself today, and see someone if it's not shifting in
//! a few days", which is advice for a body that is not the one that hurts, and it tells the person
//! typing to see someone about their father's hip.
//!
//! So this answers one question only - is a body on this line somebody else's? - for the composer's
//! carer reading to use. It needs both halves: a third-person pronoun carrying the body, and somebody
//! named in the chat within the last few turns. "i told my dad about my back" says "my", so the body
//! is the speaker's and this says nothing.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 399;
const K: u32 = 65844;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 32088;
    pub const G_KIN: u32 = 32089;
    pub const G_NAMED_SOMEBODY: u32 = 32090;
    pub const G_PRONOUN_BODY: u32 = 32091;
    pub const G_OWN_BODY: u32 = 32092;
    pub const G_PET: u32 = 32093;
    pub const G_somebody_was_named: u32 = 32094;
    pub const G_a_body_of_a_pronoun: u32 = 32095;
    pub const G_somebody_elses_body: u32 = 32096;
}


/// True when the chat has named somebody the person looks after, in the last few turns.
pub fn somebody_was_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let r1: Result<(), rt::Exc> = 't1: {
        v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::tr!('t1, rt::get(&v_memory, rt::k(K + 0 /* turns */))) } else { V::None };
        Ok(())
    };
    if let Err(e1) = r1 {
        if e1.is(&[rt::Kind::AttributeError]) {
            return Ok(V::Bool(false));
        } else
        {
        return Err(e1);
        }
    }
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(V::Bool(false));
    }
    'l3: for x2 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_turns, &V::Int(-4), &V::None, &V::None)?], &[])?)? {
        v_turn = x2;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l3;
        }
        v_said = rt::str(&{ let o4 = rt::get(&v_turn, rt::k(K + 2 /* user */))?; if rt::truthy(&o4) { o4 } else { rt::k(K + 1 /*  */).clone() } });
        if rt::truthy(&rt::method(&rt::g(n::G_PET), "search", &[v_said.clone()], &[])?) {
            return Ok(V::Bool(false));
        }
        if rt::truthy(&rt::method(&rt::g(n::G_NAMED_SOMEBODY), "search", &[v_said.clone()], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG_somebody_was_named: rt::Sig = rt::Sig { name: "somebody_was_named", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the line hangs a body or a hurt on he/she/they rather than on "my".
pub fn a_body_of_a_pronoun(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::str(&{ let o5 = v_clean.clone(); if rt::truthy(&o5) { o5 } else { rt::k(K + 1 /*  */).clone() } });
    if rt::truthy(&rt::method(&rt::g(n::G_OWN_BODY), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_PRONOUN_BODY), "search", &[v_text.clone()], &[])?)));
}
static SIG_a_body_of_a_pronoun: rt::Sig = rt::Sig { name: "a_body_of_a_pronoun", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when this line is somebody else's body, named earlier in the chat.
pub fn somebody_elses_body(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    return Ok({ let o6 = self::a_body_of_a_pronoun(&[v_clean.clone()])?; if !rt::truthy(&o6) { o6 } else { self::somebody_was_named(&[v_memory.clone()])? } });
}
static SIG_somebody_elses_body: rt::Sig = rt::Sig { name: "somebody_elses_body", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_KIN, rt::k(K + 3).clone());
    rt::gset(n::G_NAMED_SOMEBODY, rt::pattern(&{ let mut s7 = String::new(); s7.push_str("\\b(?:my|our|his|her|their)\\s+(?:poor\\s+|little\\s+|eldest\\s+|youngest\\s+|old\\s+|older\\s+|elderly\\s+|grown\\s*up\\s+)?"); rt::push_str(&mut s7, &rt::g_checked(n::G_KIN, "KIN")?); s7.push_str("\\b"); V::from(s7) }, &V::Int(2))?);
    rt::gset(n::G_PRONOUN_BODY, rt::pattern(rt::k(K + 4), &V::Int(2))?);
    rt::gset(n::G_OWN_BODY, rt::pattern(rt::k(K + 5), &V::Int(2))?);
    rt::gset(n::G_PET, rt::pattern(rt::k(K + 6), &V::Int(2))?);
    rt::gset(n::G_somebody_was_named, rt::def(&SIG_somebody_was_named, vec![], self::somebody_was_named));
    rt::gset(n::G_a_body_of_a_pronoun, rt::def(&SIG_a_body_of_a_pronoun, vec![], self::a_body_of_a_pronoun));
    rt::gset(n::G_somebody_elses_body, rt::def(&SIG_somebody_elses_body, vec![], self::somebody_elses_body));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
