//! Generated from `bot/compose/toknow.py` by tools/py2rs.py.
//!
//! What to look out for before agreeing to something, or before going somewhere.
//!
//! `_WAITING` in `fallback_chain.py` reads the person's own knowing as the thing they are waiting for
//! - "i should know by friday", "we should know next week", "i should know in a few days" - and it is
//! right about those. The same four words sit inside an ordinary question, and the wait reading took
//! them:
//!
//!     i got a job offer from the garden centre
//!     anything i should know about the job
//!       before  So it is out of your hands for now. When do you hear back?
//!
//!     we are looking at a flat to rent on saturday
//!     anything i should know about the flat
//!       before  Fingers crossed then. When will you know?
//!
//! Neither is news in the post. What separates them is the frame the words sit in, so the frame is
//! what is read here: `anything / something / everything / nothing / what ... (i|we|you) should know`
//! is a question *about a thing*, and the wait reading stands down for it.
//!
//! The ask then keeps a real answer, because a pointer on its own is not one (`STYLE.md`, "Not
//! knowing, honestly" - lead with what the bot does know, then say where the rest is):
//!
//! - a thing the knowledge base holds gets its card: "about lisbon" gets the Lisbon card, "about a
//!   heat pump" the heat pump one, "about pregnancy" the card about telling an employer;
//! - something a person *agrees to* - a job, a flat, an offer, a mortgage, a tenancy, a loan - gets
//!   the three things worth checking and the fact that all three are written down before they sign;
//! - anything else is named back with the honest shape: what decides it, where the details live, and
//!   one question. No fact is invented, and no absence is claimed that the bot cannot back;
//! - a pronoun ("anything i should know about it") names nothing, so nothing fires.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 111;
const K: u32 = 8724;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 9780;
    pub const G_pick: u32 = 9781;
    pub const G_A_WHAT_TO_KNOW_ASKED: u32 = 9782;
    pub const G_A_THING_YOU_AGREE_TO: u32 = 9783;
    pub const G_BEFORE_YOU_AGREE: u32 = 9784;
    pub const G_WHAT_TO_KNOW_FIRST: u32 = 9785;
    pub const G_WHAT_THE_BOT_CAN_SAY_ABOUT_IT: u32 = 9786;
    pub const G_A_PRONOUN_NOT_A_THING: u32 = 9787;
    pub const G_THE_WORDS_THAT_END_THE_THING: u32 = 9788;
    pub const G_A_FEW_WORDS_OF_THING: u32 = 9789;
    pub const G__the_thing_asked_about: u32 = 9790;
    pub const G__a_card_about: u32 = 9791;
    pub const G_ask_about_what_to_look_out_for: u32 = 9792;
}


/// "Anything I should know about the job" -> "the job", for the reply to name it back.
pub fn _the_thing_asked_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_cut = V::Undef;
    v_match = rt::b(B::re_search, &[rt::k(K + 0 /* \\bknow\\b[^?.!]{0,10}?\\babout\\b\\s*([^?.!]{1,60}) */).clone(), v_clean.clone(), V::Int(2)], &[])?;
    if !rt::truthy(&v_match) {
        v_match = rt::b(B::re_search, &[rt::k(K + 1 /* \\babout\\b\\s*([^?.!]{1,60})\\b(?:before|first)\\b */).clone(), v_clean.clone(), V::Int(2)], &[])?;
    }
    if !rt::truthy(&v_match) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    v_thing = rt::method(&rt::method(&v_match, "group", &[V::Int(1)], &[])?, "strip", &[rt::k(K + 3 /*  ?.!, */).clone()], &[])?;
    v_cut = rt::method(&rt::g(n::G_THE_WORDS_THAT_END_THE_THING), "search", &[v_thing.clone()], &[])?;
    if rt::truthy(&v_cut) {
        v_thing = rt::method(&rt::slice(&v_thing, &V::None, &rt::method(&v_cut, "start", &[], &[])?, &V::None)?, "strip", &[rt::k(K + 3 /*  ?.!, */).clone()], &[])?;
    }
    if (!rt::truthy(&v_thing) || rt::truthy(&rt::method(&rt::g(n::G_A_PRONOUN_NOT_A_THING), "match", &[v_thing.clone()], &[])?)) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    if rt::gt(&V::int(rt::len(&rt::split(&v_thing)?)?), &rt::g(n::G_A_FEW_WORDS_OF_THING))? {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    return Ok(v_thing.clone());
}
static SIG__the_thing_asked_about: rt::Sig = rt::Sig { name: "_the_thing_asked_about", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The knowledge base's own answer about a named thing, if it has one.
pub fn _a_card_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_frame = V::Undef;
    let mut v_said = V::Undef;
    let r1: Result<(), rt::Exc> = 't1: {
        let _ = rt::tr!('t1, rt::import_from(crate::modules::ID, "answers"));
        Ok(())
    };
    if let Err(e1) = r1 {
        {
            return Ok(rt::k(K + 2 /*  */).clone());
        }
    }
    'l3: for x2 in rt::iter(&rt::g(n::G_WHAT_THE_BOT_CAN_SAY_ABOUT_IT))? {
        v_frame = x2;
        let r4: Result<(), rt::Exc> = 't4: {
            v_said = rt::tr!('t4, rt::call(&rt::g(crate::modules::answers::n::G_respond), &[rt::tr!('t4, rt::method(&v_frame, "format", &[v_thing.clone()], &[])), V::dict(rt::Dict::default())], &[]));
            Ok(())
        };
        if let Err(e4) = r4 {
            {
                v_said = V::None;
            }
        }
        if rt::truthy(&v_said) {
            return Ok(v_said.clone());
        }
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG__a_card_about: rt::Sig = rt::Sig { name: "_a_card_about", params: &["thing"], positional: 1, vararg: false, kwarg: false };

/// None when the line is not this ask, "" when it is and there is nothing to say, else a reply.
///
/// The empty string keeps the two apart: a question about a thing is not news in the post even
/// when the bot has nothing to add, so the caller lets the line go on to whatever it was before
/// this reading existed rather than answer it as a wait.
pub fn ask_about_what_to_look_out_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_asked_about = V::Undef;
    let mut v_card = V::Undef;
    let mut v_shaped = V::Undef;
    v_said = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&{ let o6 = v_clean.clone(); if rt::truthy(&o6) { o6 } else { rt::k(K + 2 /*  */).clone() } })?)?], &[])?;
    if (!rt::truthy(&v_said) || !rt::truthy(&rt::method(&rt::g(n::G_A_WHAT_TO_KNOW_ASKED), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_THING_YOU_AGREE_TO), "search", &[v_said.clone()], &[])?) {
        return Ok({ let o7 = crate::compose::pick(&[rt::g(n::G_BEFORE_YOU_AGREE), v_memory.clone(), v_said.clone()])?; if rt::truthy(&o7) { o7 } else { rt::k(K + 2 /*  */).clone() } });
    }
    v_asked_about = self::_the_thing_asked_about(&[v_said.clone()])?;
    if !rt::truthy(&v_asked_about) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    v_card = self::_a_card_about(&[v_asked_about.clone()])?;
    if rt::truthy(&v_card) {
        return Ok(v_card.clone());
    }
    v_shaped = crate::compose::pick(&[rt::g(n::G_WHAT_TO_KNOW_FIRST), v_memory.clone(), v_said.clone()])?;
    if rt::truthy(&v_shaped) {
        return Ok(rt::method(&v_shaped, "replace", &[rt::k(K + 5 /* {thing} */).clone(), v_asked_about.clone()], &[])?);
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG_ask_about_what_to_look_out_for: rt::Sig = rt::Sig { name: "ask_about_what_to_look_out_for", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_A_WHAT_TO_KNOW_ASKED, rt::pattern(rt::k(K + 6), &V::Int(2))?);
    rt::gset(n::G_A_THING_YOU_AGREE_TO, rt::pattern(rt::k(K + 7), &V::Int(2))?);
    rt::gset(n::G_BEFORE_YOU_AGREE, rt::k(K + 8).clone());
    rt::gset(n::G_WHAT_TO_KNOW_FIRST, rt::k(K + 9).clone());
    rt::gset(n::G_WHAT_THE_BOT_CAN_SAY_ABOUT_IT, rt::k(K + 10).clone());
    rt::gset(n::G_A_PRONOUN_NOT_A_THING, rt::pattern(rt::k(K + 11), &V::Int(2))?);
    rt::gset(n::G_THE_WORDS_THAT_END_THE_THING, rt::pattern(rt::k(K + 12), &V::Int(2))?);
    rt::gset(n::G_A_FEW_WORDS_OF_THING, V::Int(5));
    rt::gset(n::G__the_thing_asked_about, rt::def(&SIG__the_thing_asked_about, vec![], self::_the_thing_asked_about));
    rt::gset(n::G__a_card_about, rt::def(&SIG__a_card_about, vec![], self::_a_card_about));
    rt::gset(n::G_ask_about_what_to_look_out_for, rt::def(&SIG_ask_about_what_to_look_out_for, vec![V::Undef, V::None], self::ask_about_what_to_look_out_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
