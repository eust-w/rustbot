//! Generated from `bot/compose/a_count_of_packets.py` by tools/py2rs.py.
//!
//! A count of packets is a dose, not a shopping list.
//!
//! `i swallowed two packets of pills` was answered with how to take one tablet - "Take a mouthful of
//! water first, put the tablet further back on your tongue than feels natural and swallow with a
//! drink" - which is the worst reply there is to somebody who has just taken two packets. The poisons
//! case in `bot/modules/safety.py` reads an amount (`PILLS_OVERDOSE`, `DOSE_WHOLE_PACK`), and every
//! arm of it wants the word whole, full or entire before the packet, or a number the size of a
//! handful of tablets. A number and a plural packet is how people word it when they are frightened,
//! so the shape was answered by whoever else had a card for the words: the tablet-taking card for
//! `swallowed`, and a nod for the rest.
//!
//! This reader is the container count only, and it says nothing else: it does not read a drug, an
//! intent or a time, and it never fires on a packet that is being bought, carried or kept. The card
//! itself is safety's (`REPLIES["poison"]`), so the wording stays in one place.
//!
//! Three readings keep the emergency where it belongs:
//!
//! * **An animal is not a person.** `my dog swallowed two packets of pills` is the vet's card, and
//!   999 for a dog is worse than the shrug it replaced, so a line whose subject is an animal is
//!   stood down here and left to the pet reader.
//! * **Stock has to be said on the packet, not somewhere in the sentence.** `we are away this week
//!   and i took two packets of pills` is somebody telling you what they did, and `i took two packets
//!   of pills and left the house` is the same; only a frame that sits on the packet ("for the trip",
//!   "on holiday with me", "in my bag", "from the pharmacy") makes a count stock.
//! * **A hand-over is a dose.** `i gave my child two packets of pills` is the count as much as
//!   `i swallowed` is.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 2;
const K: u32 = 49;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 41;
    pub const G_COUNT: u32 = 42;
    pub const G_CONTAINER: u32 = 43;
    pub const G_DRUG: u32 = 44;
    pub const G_VERB: u32 = 45;
    pub const G_PACKETS: u32 = 46;
    pub const G_TAKEN: u32 = 47;
    pub const G_NO_VERB: u32 = 48;
    pub const G_AN_ANIMAL: u32 = 49;
    pub const G_AN_ANIMAL_TOOK: u32 = 50;
    pub const G_PACKET_WORDS_BEFORE: u32 = 51;
    pub const G_PACKET_WORDS_ON: u32 = 52;
    pub const G_STOCK_PLACE: u32 = 53;
    pub const G_is_a_dose: u32 = 54;
}


/// True when the line says an amount of medicine as a count of packets somebody has taken.
pub fn is_a_dose(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    v_line = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } })?)?], &[])?;
    if !rt::truthy(&v_line) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_AN_ANIMAL_TOOK), "search", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_PACKET_WORDS_BEFORE), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_PACKET_WORDS_ON), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_STOCK_PLACE), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_TAKEN), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NO_VERB), "search", &[v_line.clone()], &[])?))));
}
static SIG_is_a_dose: rt::Sig = rt::Sig { name: "is_a_dose", params: &["text"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_COUNT, rt::k(K + 2).clone());
    rt::gset(n::G_CONTAINER, rt::k(K + 3).clone());
    rt::gset(n::G_DRUG, rt::k(K + 4).clone());
    rt::gset(n::G_VERB, rt::k(K + 5).clone());
    rt::gset(n::G_PACKETS, rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_COUNT, "COUNT")?, rt::k(K + 6 /* \\s+ */))?, &rt::g_checked(n::G_CONTAINER, "CONTAINER")?)?, rt::k(K + 7 /* \\s+of\\s+[^.?!]{0,15}\\b */))?, &rt::g_checked(n::G_DRUG, "DRUG")?)?, rt::k(K + 8 /* \\b */))?);
    rt::gset(n::G_TAKEN, rt::pattern(&rt::add(&rt::add(&rt::add(rt::k(K + 8 /* \\b */), &rt::g_checked(n::G_VERB, "VERB")?)?, rt::k(K + 9 /* \\b[^.?!]{0,25}\\b */))?, &rt::g_checked(n::G_PACKETS, "PACKETS")?)?, &V::Int(0))?);
    rt::gset(n::G_NO_VERB, rt::pattern(&rt::add(&rt::add(rt::k(K + 8 /* \\b */), &rt::g_checked(n::G_PACKETS, "PACKETS")?)?, rt::k(K + 10))?, &V::Int(0))?);
    rt::gset(n::G_AN_ANIMAL, rt::k(K + 11).clone());
    rt::gset(n::G_AN_ANIMAL_TOOK, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 8 /* \\b */), &rt::g_checked(n::G_AN_ANIMAL, "AN_ANIMAL")?)?, rt::k(K + 9 /* \\b[^.?!]{0,25}\\b */))?, &rt::g_checked(n::G_VERB, "VERB")?)?, rt::k(K + 8 /* \\b */))?, &V::Int(0))?);
    rt::gset(n::G_PACKET_WORDS_BEFORE, rt::pattern(&rt::add(rt::k(K + 12), &rt::g_checked(n::G_PACKETS, "PACKETS")?)?, &V::Int(0))?);
    rt::gset(n::G_PACKET_WORDS_ON, rt::pattern(&rt::add(&rt::add(rt::k(K + 8 /* \\b */), &rt::g_checked(n::G_PACKETS, "PACKETS")?)?, rt::k(K + 13))?, &V::Int(0))?);
    rt::gset(n::G_STOCK_PLACE, rt::pattern(rt::k(K + 14), &V::Int(0))?);
    rt::gset(n::G_is_a_dose, rt::def(&SIG_is_a_dose, vec![], self::is_a_dose));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
