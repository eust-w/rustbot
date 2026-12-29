//! Generated from `bot/memory/hours.py` by tools/py2rs.py.
//!
//! The turn after the hours: does that get easier, how do I stop, how do I plan.
//!
//! The bot has just answered a line about the week somebody works - "i start at six so im up at
//! five", "i work from home now" - and the next line asks the thing that follows from it:
//!
//! ```
//! i start at six so im up at five / does that get easier
//!   before: That's beyond what I know well, sorry. Searching for it will turn up better sources
//!
//! i work from home now / i never know when to stop
//!   before: Got it. Is there anything you'd like a hand with?
//! ```
//!
//! Both are the same failure: the bot forgets the week it was just talking about and answers the
//! follow-up as if the line before had never been said. So the family the hours line named is kept
//! for one turn in `memory["hours"]`, and the follow-up is answered from it - an early start is
//! answered about the going to bed, working from home about the day having no end.
//!
//! The rule is narrow on purpose:
//! * the hours have to be the turn before this one, so a "does that get easier" three turns later,
//!   after something else entirely, is not this conversation's question;
//! * the line has to be one of the three things people actually ask after saying their hours - will
//!   it get easier, how do I switch off, how do I plan around it - and nothing else;
//! * a death in the last few turns, a body that hurts, bad news or a feeling all keep their own
//!   answers, whatever was said about the hours before them;
//! * it never fires on the same line twice, and the pools are chosen off the line, so two people who
//!   both say "i work nights" do not get the same sentence back.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 326;
const K: u32 = 58630;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 26364;
    pub const G_pick: u32 = 26365;
    pub const G_HOURS_KEY: u32 = 26366;
    pub const G_FAMILY_NAMES: u32 = 26367;
    pub const G_EASIER_ASK: u32 = 26368;
    pub const G_STOP_ASK: u32 = 26369;
    pub const G_PLAN_ASK: u32 = 26370;
    pub const G_EASIER_TAIL: u32 = 26371;
    pub const G_STOP_TAIL: u32 = 26372;
    pub const G_PLAN_TAIL: u32 = 26373;
    pub const G_KINDS: u32 = 26374;
    pub const G_AWAY: u32 = 26375;
    pub const G_FEELING: u32 = 26376;
    pub const G_MOST: u32 = 26377;
    pub const G_LOOK_BACK: u32 = 26378;
    pub const G_note: u32 = 26379;
    pub const G_remembered: u32 = 26380;
    pub const G_answer_for: u32 = 26381;
}


/// Keep the family of week the hours line named, for the turn after it.
pub fn note(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_family = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    if (!rt::isa(&v_memory, &[B::dict]) || !rt::truthy(&v_family)) {
        return Ok(V::None);
    }
    v_turns = rt::get(&v_memory, rt::k(K + 0 /* turns */))?;
    v_turn = if rt::isa(&v_turns, &[B::list]) { V::int(rt::len(&v_turns)?) } else { V::Int(0) };
    let w2 = { let mut d1 = rt::Dict::default();
rt::dict_put(&mut d1, rt::k(K + 1 /* family */).clone(), rt::str(&v_family))?;
rt::dict_put(&mut d1, rt::k(K + 2 /* turn */).clone(), v_turn.clone())?;
V::dict(d1) };
    rt::set_index(&v_memory, &rt::g(n::G_HOURS_KEY), w2)?;
    Ok(V::None)
}
static SIG_note: rt::Sig = rt::Sig { name: "note", params: &["memory", "family"], positional: 2, vararg: false, kwarg: false };

/// The family named on the last turn, or None when the hours are older than that.
pub fn remembered(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_held = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_family = V::Undef;
    v_held = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, &rt::g(n::G_HOURS_KEY))? } else { V::None };
    if !rt::isa(&v_held, &[B::dict]) {
        return Ok(V::None);
    }
    v_turns = rt::get(&v_memory, rt::k(K + 0 /* turns */))?;
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(V::None);
    }
    if !rt::eq(&rt::get(&v_held, rt::k(K + 2 /* turn */))?, &rt::sub(&V::int(rt::len(&v_turns)?), &rt::g(n::G_LOOK_BACK))?) {
        return Ok(V::None);
    }
    v_family = rt::str(&{ let o3 = rt::get(&v_held, rt::k(K + 1 /* family */))?; if rt::truthy(&o3) { o3 } else { rt::k(K + 3 /*  */).clone() } });
    return Ok(if rt::contains(&rt::g(n::G_FAMILY_NAMES), &v_family)? { v_family.clone() } else { V::None });
}
static SIG_remembered: rt::Sig = rt::Sig { name: "remembered", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// A reply to the follow-up about the hours just said, or None when this is not one.
pub fn answer_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_family = V::Undef;
    let mut v__kind = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_pool = V::Undef;
    if !rt::isa(&v_text, &[B::str]) {
        return Ok(V::None);
    }
    v_clean = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&v_text)?], &[])?;
    if (!rt::truthy(&v_clean) || rt::gt(&V::int(rt::len(&rt::split(&v_clean)?)?), &rt::g(n::G_MOST))?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_AWAY), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_FEELING), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_family = self::remembered(&[v_memory.clone()])?;
    if !rt::truthy(&v_family) {
        return Ok(V::None);
    }
    'l5: for x4 in rt::iter(&rt::g(n::G_KINDS))? {
        let w6 = x4;
        let u6 = rt::unpack(&w6, 3)?;
        v__kind = u6[0].clone();
        v_pattern = u6[1].clone();
        v_pool = u6[2].clone();
        if !rt::truthy(&rt::method(&v_pattern, "search", &[v_clean.clone()], &[])?) {
            continue 'l5;
        }
        return Ok(rt::method(&crate::compose::pick(&[v_pool.clone(), v_memory.clone(), v_clean.clone()])?, "format", &[], &[("hours", rt::index(&rt::g(n::G_FAMILY_NAMES), &v_family)?)])?);
    }
    return Ok(V::None);
}
static SIG_answer_for: rt::Sig = rt::Sig { name: "answer_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_HOURS_KEY, rt::k(K + 5 /* hours */).clone());
    rt::gset(n::G_FAMILY_NAMES, rt::k(K + 6).clone());
    rt::gset(n::G_EASIER_ASK, rt::pattern(rt::k(K + 7), &V::Int(2))?);
    rt::gset(n::G_STOP_ASK, rt::pattern(rt::k(K + 8), &V::Int(2))?);
    rt::gset(n::G_PLAN_ASK, rt::pattern(rt::k(K + 9), &V::Int(2))?);
    rt::gset(n::G_EASIER_TAIL, rt::k(K + 10).clone());
    rt::gset(n::G_STOP_TAIL, rt::k(K + 11).clone());
    rt::gset(n::G_PLAN_TAIL, rt::k(K + 12).clone());
    rt::gset(n::G_KINDS, V::tuple(vec![V::tuple(vec![rt::k(K + 13 /* easier */).clone(), rt::g_checked(n::G_EASIER_ASK, "EASIER_ASK")?, rt::g_checked(n::G_EASIER_TAIL, "EASIER_TAIL")?]), V::tuple(vec![rt::k(K + 14 /* stop */).clone(), rt::g_checked(n::G_STOP_ASK, "STOP_ASK")?, rt::g_checked(n::G_STOP_TAIL, "STOP_TAIL")?]), V::tuple(vec![rt::k(K + 15 /* plan */).clone(), rt::g_checked(n::G_PLAN_ASK, "PLAN_ASK")?, rt::g_checked(n::G_PLAN_TAIL, "PLAN_TAIL")?])]));
    rt::gset(n::G_AWAY, rt::pattern(rt::k(K + 16), &V::Int(2))?);
    rt::gset(n::G_FEELING, rt::pattern(rt::k(K + 17), &V::Int(2))?);
    rt::gset(n::G_MOST, V::Int(12));
    rt::gset(n::G_LOOK_BACK, V::Int(1));
    rt::gset(n::G_note, rt::def(&SIG_note, vec![], self::note));
    rt::gset(n::G_remembered, rt::def(&SIG_remembered, vec![], self::remembered));
    rt::gset(n::G_answer_for, rt::def(&SIG_answer_for, vec![], self::answer_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
