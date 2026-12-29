//! Generated from `bot/compose/safetyask.py` by tools/py2rs.py.
//!
//! The reply to a safety question about a thing of theirs.
//!
//! The second turn of a thread about something in the house: "boiler dripping water" / "is it safe
//! to keep it on tonight", "the plug socket is cracked" / "can i still use it", "my heater smells of
//! burning" / "can i leave it on overnight", "my laptop charger is frayed" / "is it safe to keep
//! using it", "is the kettle safe to leave on". Before this reading those reached the repeat frame
//! ("That was the whole of my answer on it. Tell me which part to take further and I will"), the
//! search shrug ("That's beyond what I know well, sorry") and "I'm not sure about that one, sorry -
//! I'd rather not guess". None of the three is a reply to somebody standing next to a dripping
//! boiler asking whether to leave it on overnight.
//!
//! The person is asking one thing - do I stop using it tonight - and its answer does not depend on
//! the make: what makes a thing a stop is a burning smell, sparks, or a plug or socket hot to the
//! touch, with water near the electrics as the same kind of tell; failing those it can wait for the
//! morning. Every line says both halves, because "is it safe" is a yes or no.
//!
//! Two things keep this reading narrow. The thing has to be one with a plug, a flame or water in it,
//! named in this line or in the line before, so a knee, a child with a temperature and a question
//! about what to cook are left alone. And the knowledge module is asked first: where its card names
//! the same thing ("a charger that is warm is normal", "what makes a boiler unsafe is..."), the card
//! keeps the turn and this reading says nothing. That is the same rule as #6308's bare doubt - an
//! entry takes the turn on a word of the subject, not on a word of the line.
//!
//! When the bot's own last reply has already ruled ("don't use it again until it has been checked"),
//! the answer is that ruling said once, not a fresh test and not a shrug.
//!
//! This lives in its own file because `bot/compose/fallback.py` is within 3.4 kB of the 1 MiB the
//! world will upload, and a reading of this size cannot go in it. The caller owns everything wider:
//! `fallback._reply_for` decides when the composer is allowed to speak at all, and picks the line.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 91;
const K: u32 = 7980;

/// Where this module keeps its names.
pub mod n {
    pub const G_copy: u32 = 9189;
    pub const G_re: u32 = 9190;
    pub const G_last_bot: u32 = 9191;
    pub const G_last_user: u32 = 9192;
    pub const G_ASK_IF_A_THING_IS_SAFE: u32 = 9193;
    pub const G_A_THING_THAT_PLUGS_IN: u32 = 9194;
    pub const G_A_SAFETY_WORD: u32 = 9195;
    pub const G_A_FAULT_DESCRIBED: u32 = 9196;
    pub const G_A_SAFETY_TEST_LINES: u32 = 9197;
    pub const G_A_RULING_ALREADY: u32 = 9198;
    pub const G_A_SAFETY_ALREADY_RULED: u32 = 9199;
    pub const G_reply_for: u32 = 9200;
    pub const G__a_safety_word: u32 = 9201;
    pub const G__the_thing_is_described_faulty: u32 = 9202;
    pub const G__a_shrug: u32 = 9203;
    pub const G__the_thing_on_the_table: u32 = 9204;
    pub const G_A_DANGER_SAID: u32 = 9205;
    pub const G_the_bot_already_ruled: u32 = 9206;
    pub const G__the_answers_have_this: u32 = 9207;
}


/// The lines for a safety question about a thing of theirs, or None.
///
/// None wherever somebody else has the better answer: a knowledge card that names the thing the
/// question is about, and a thing that is not one of the above (a body, a person, a food).
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_card = V::Undef;
    v_text = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1 = v_clean.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_text) || !rt::truthy(&rt::method(&rt::g(n::G_ASK_IF_A_THING_IS_SAFE), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_thing = self::_the_thing_on_the_table(&[v_text.clone(), v_memory.clone()])?;
    if !rt::truthy(&v_thing) {
        return Ok(V::None);
    }
    if !(rt::truthy(&self::_a_safety_word(&[v_text.clone()])?) || rt::truthy(&self::_the_thing_is_described_faulty(&[v_memory.clone(), v_thing.clone()])?)) {
        return Ok(V::None);
    }
    v_card = self::_the_answers_have_this(&[v_text.clone(), v_memory.clone()])?;
    if (rt::truthy(&v_card) && (rt::contains(&rt::lower(&v_card)?, &v_thing)? || !rt::truthy(&self::_a_shrug(&[v_card.clone()])?))) {
        return Ok(V::None);
    }
    if rt::truthy(&self::the_bot_already_ruled(&[v_memory.clone()])?) {
        return Ok(rt::g(n::G_A_SAFETY_ALREADY_RULED));
    }
    return Ok(V::tuple({ let mut l2: Vec<V> = Vec::new();
    for x3 in rt::iter(&rt::g(n::G_A_SAFETY_TEST_LINES))? {
    let v_line = x3;
    l2.push(rt::method(&v_line, "format", &[], &[("thing", rt::add(rt::k(K + 2 /* the  */), &v_thing)?)])?);
    }
l2 }));
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the line itself asks about safety rather than only about using a thing.
pub fn _a_safety_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_SAFETY_WORD), "search", &[rt::lower(&rt::str(&{ let o4 = v_clean.clone(); if rt::truthy(&o4) { o4 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)));
}
static SIG__a_safety_word: rt::Sig = rt::Sig { name: "_a_safety_word", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the line before describes the thing as faulty in a way that could bite.
///
/// The fault has to be beside the thing: "my heater smells of burning" is, "my laptop is slow"
/// is not, and a fault word from an unrelated line further back is not either.
pub fn _the_thing_is_described_faulty(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_thing = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o5 = crate::memory::last_user(&[v_memory.clone(), V::Int(1)])?; if rt::truthy(&o5) { o5 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_said) || !rt::truthy(&v_thing) || !rt::contains(&v_said, &v_thing)?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_FAULT_DESCRIBED), "search", &[v_said.clone()], &[])?)));
}
static SIG__the_thing_is_described_faulty: rt::Sig = rt::Sig { name: "_the_thing_is_described_faulty", params: &["memory", "thing"], positional: 2, vararg: false, kwarg: false };

/// True when an answer to this line says the bot cannot answer it.
///
/// A card that names the thing keeps the turn, and so does any answer of its own: the only reply
/// this reading takes the turn from is one that sends the person off to search.
pub fn _a_shrug(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o6 = v_reply.clone(); if rt::truthy(&o6) { o6 } else { rt::k(K + 1 /*  */).clone() } }))?;
    return Ok(V::Bool({ let mut r7 = false;
    'g7: for x8 in rt::iter(rt::k(K + 3))? {
    let v_phrase = x8;
    if rt::contains(&v_said, &v_phrase)? { r7 = true; break 'g7; }
    }
r7 }));
}
static SIG__a_shrug: rt::Sig = rt::Sig { name: "_a_shrug", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// The appliance a follow-up safety question is about, or "" when there is not one.
///
/// Read from the line itself ("is the boiler safe to leave on") and, failing that, from the
/// thing the person named in the line before ("boiler dripping water" / "is it safe to keep it
/// on tonight"). The last one found is the thing the question is about: "the plug socket is
/// cracked" is about the socket, and the words before it are how it is being described.
pub fn _the_thing_on_the_table(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_found = V::Undef;
    'l10: for x9 in rt::iter(&V::tuple(vec![v_clean.clone(), crate::memory::last_user(&[v_memory.clone(), V::Int(1)])?]))? {
        v_text = x9;
        v_found = V::list({ let mut l11: Vec<V> = Vec::new();
        for x12 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 4 /* [a-z']{3,20} */).clone(), rt::lower(&rt::str(&{ let o13 = v_text.clone(); if rt::truthy(&o13) { o13 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)? {
        let v_word = x12;
        if !rt::contains(&rt::g(n::G_A_THING_THAT_PLUGS_IN), &v_word)? { continue; }
        l11.push(v_word.clone());
        }
l11 });
        if rt::truthy(&v_found) {
            return Ok(rt::index(&v_found, &V::Int(-1))?);
        }
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__the_thing_on_the_table: rt::Sig = rt::Sig { name: "_the_thing_on_the_table", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether the bot's own last reply told the person to stop using the thing, and why not to.
///
/// Read by the verdict reading too, so an answer that ruled a thing unsafe is not followed by an
/// all-clear ("Ordinary on its own, yes") about the same thing. The harm has to be in the same
/// answer: a how-to says "unplug it first" of everything in the house.
pub fn the_bot_already_ruled(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o14 = crate::memory::last_bot(&[v_memory.clone()])?; if rt::truthy(&o14) { o14 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if !{ let mut r15 = false;
    'g15: for x16 in rt::iter(&rt::g(n::G_A_RULING_ALREADY))? {
    let v_phrase = x16;
    if rt::contains(&v_said, &v_phrase)? { r15 = true; break 'g15; }
    }
r15 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_DANGER_SAID), "search", &[v_said.clone()], &[])?)));
}
static SIG_the_bot_already_ruled: rt::Sig = rt::Sig { name: "the_bot_already_ruled", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The knowledge module's own answer to this line, or None.
///
/// Asked with the conversation behind it, because the card for "is it safe to leave it plugged
/// in" is built from the charger the line before named. A card that does not mention the thing
/// on the table is not an answer to this question: the freezer in the garage reached the card
/// about a car's brakes.
pub fn _the_answers_have_this(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let r17: Result<(), rt::Exc> = 't17: {
        let _ = rt::tr!('t17, rt::import_from(crate::modules::ID, "answers"));
        v_said = rt::tr!('t17, rt::call(&rt::g(crate::modules::answers::n::G_respond), &[v_clean.clone(), rt::tr!('t17, rt::b(B::copy_deepcopy, &[if rt::isa(&v_memory, &[B::dict]) { v_memory.clone() } else { V::dict(rt::Dict::default()) }], &[]))], &[]));
        Ok(())
    };
    if let Err(e17) = r17 {
        {
            return Ok(V::None);
        }
    }
    return Ok(if (rt::isa(&v_said, &[B::str]) && rt::truthy(&rt::strip(&v_said)?)) { v_said.clone() } else { V::None });
}
static SIG__the_answers_have_this: rt::Sig = rt::Sig { name: "_the_answers_have_this", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_last_bot, rt::import_from(crate::memory::ID, "last_bot")?);
    rt::gset(n::G_last_user, rt::import_from(crate::memory::ID, "last_user")?);
    rt::gset(n::G_ASK_IF_A_THING_IS_SAFE, rt::pattern(rt::k(K + 5), &V::Int(2))?);
    rt::gset(n::G_A_THING_THAT_PLUGS_IN, rt::b(B::frozenset, &[rt::split(rt::k(K + 6))?], &[])?);
    rt::gset(n::G_A_SAFETY_WORD, rt::pattern(rt::k(K + 7), &V::Int(0))?);
    rt::gset(n::G_A_FAULT_DESCRIBED, rt::pattern(rt::k(K + 8), &V::Int(0))?);
    rt::gset(n::G_A_SAFETY_TEST_LINES, rt::k(K + 9).clone());
    rt::gset(n::G_A_RULING_ALREADY, rt::k(K + 10).clone());
    rt::gset(n::G_A_SAFETY_ALREADY_RULED, rt::k(K + 11).clone());
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![], self::reply_for));
    rt::gset(n::G__a_safety_word, rt::def(&SIG__a_safety_word, vec![], self::_a_safety_word));
    rt::gset(n::G__the_thing_is_described_faulty, rt::def(&SIG__the_thing_is_described_faulty, vec![], self::_the_thing_is_described_faulty));
    rt::gset(n::G__a_shrug, rt::def(&SIG__a_shrug, vec![], self::_a_shrug));
    rt::gset(n::G__the_thing_on_the_table, rt::def(&SIG__the_thing_on_the_table, vec![], self::_the_thing_on_the_table));
    rt::gset(n::G_A_DANGER_SAID, rt::pattern(rt::k(K + 12), &V::Int(0))?);
    rt::gset(n::G_the_bot_already_ruled, rt::def(&SIG_the_bot_already_ruled, vec![], self::the_bot_already_ruled));
    rt::gset(n::G__the_answers_have_this, rt::def(&SIG__the_answers_have_this, vec![], self::_the_answers_have_this));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
