//! Generated from `bot/modules/a_count_of_packets.py` by tools/py2rs.py.
//!
//! A count of packets is the poisons card, not a nod and not the tablet card.
//!
//! The reading is in `bot/compose/a_count_of_packets.py`; this module is here so the shape has a band
//! of its own. It asks for nothing safety already answers: `is_a_dose` reads only a count of
//! containers, which no arm of the poisons case in `safety.py` reads, and the card it hands back is
//! safety's own pool and safety's own note, so a follow-up ("is he going to be alright") lands in the
//! same conversation.
//!
//! The band is the safety one (9000), because this is an emergency card and nothing below that band
//! survives the arbiter's passing-over rules - at 8900 the tablet-taking card still won the turn. A
//! card safety already has is never displaced: `safety.respond` is asked first, and a line it answers
//! is left to it.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 406;
const K: u32 = 65976;

/// Where this module keeps its names.
pub mod n {
    pub const G_pick: u32 = 32177;
    pub const G_is_a_dose: u32 = 32178;
    pub const G_REPLIES: u32 = 32179;
    pub const G_safety: u32 = 32180;
    pub const G_urgent: u32 = 32181;
    pub const G_PRIORITY: u32 = 32182;
    pub const G_respond: u32 = 32183;
}


/// The poisons card for a count of packets, or None for every other line.
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    if !rt::truthy(&crate::compose::a_count_of_packets::is_a_dose(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::call(&rt::g(crate::modules::safety::n::G_respond), &[v_text.clone(), v_memory.clone()], &[])?) || rt::truthy(&crate::modules::urgent::respond(&[v_text.clone(), v_memory.clone()])?)) {
        return Ok(V::None);
    }
    if rt::isa(&v_memory, &[B::dict]) {
        let w1 = rt::k(K + 0 /* poison */).clone();
        rt::set_index(&v_memory, rt::k(K + 1 /* safety_case */), w1)?;
        let w2 = V::Bool(false);
        rt::set_index(&v_memory, rt::k(K + 2 /* safety_safe */), w2)?;
    }
    return Ok(crate::modules::safety::_fit(&[crate::compose::pick(&[rt::index(&rt::g(n::G_REPLIES), rt::k(K + 0 /* poison */))?, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, v_text.clone(), rt::k(K + 0 /* poison */).clone()])?);
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_is_a_dose, rt::import_from(crate::compose::a_count_of_packets::ID, "is_a_dose")?);
    rt::gset(n::G_REPLIES, rt::import_from(crate::knowledge::crisis_replies::ID, "REPLIES")?);
    rt::gset(n::G_safety, rt::import_from(crate::modules::ID, "safety")?);
    rt::gset(n::G_urgent, rt::import_from(crate::modules::ID, "urgent")?);
    rt::gset(n::G_PRIORITY, V::Int(9000));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
