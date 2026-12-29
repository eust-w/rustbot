//! Generated from `bot/compose/receiving_end.py` by tools/py2rs.py.
//!
//! A person in a role who keeps doing the same thing, or was brushed off: "my boss keeps moving
//! the goalposts", "my manager says its just how it is".
//!
//! These lines name no ask at all, so on main they reached the two pools that fit any message ("Got it.
//! Is there anything you'd like a hand with?", "I'm listening - say more if it helps"). The person has
//! said the whole of it and is waiting to hear whether they are being unreasonable. Nothing in the line
//! can be looked up - it is between them and somebody else - so the reply says that in a few words and
//! asks the one thing that decides the next step: said to them, or taken higher.
//!
//! Every reply leads with the step the bot does know - put it in writing once, dates and what you want,
//! keep a copy - and then names where the rest of it lives: one rung above, ACAS, the complaints
//! procedure, the ombudsman. A pointer on its own, or a question back on its own, is not an answer, and
//! neither is a warm line that says nothing.
//!
//! The reading lives here rather than in `bot/compose/fallback.py` because that file is over the size
//! the world accepts, so a change to it cannot be submitted at all. `bot/modules/receiving_end.py` is
//! its band: `PRIORITY` -980, above the greeting fallback (-1000) and below the nudge (-950), so it can
//! only ever replace the two pools that fit any message. It returns None on every other line.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 83;
const K: u32 = 7301;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 8660;
    pub const G__choose: u32 = 8661;
    pub const G__grief_thread: u32 = 8662;
    pub const G__in_a_loss_thread: u32 = 8663;
    pub const G__in_a_pool: u32 = 8664;
    pub const G__the_line_before: u32 = 8665;
    pub const G_in_a_safety_thread: u32 = 8666;
    pub const G_ROLE_WITH_SOMEBODY_ABOVE: u32 = 8667;
    pub const G_A_COMPLAINT_WORD: u32 = 8668;
    pub const G_KEEPS_DOING_IT: u32 = 8669;
    pub const G_A_PERSON_WHO_KEEPS: u32 = 8670;
    pub const G_A_WARM_MEMORY: u32 = 8671;
    pub const G_A_BRUSH_OFF: u32 = 8672;
    pub const G_THE_BRUSH_OFF_REPLIES: u32 = 8673;
    pub const G_PERSON_WHO_KEEPS_REPLIES: u32 = 8674;
    pub const G_ROLE_SAID_BACK: u32 = 8675;
    pub const G_THEIR: u32 = 8676;
    pub const G__the_role_said_back: u32 = 8677;
    pub const G_A_BODY_LINE: u32 = 8678;
    pub const G__a_body_line_above: u32 = 8679;
    pub const G__a_person_who_keeps: u32 = 8680;
    pub const G_reply_for: u32 = 8681;
}


/// The role as the person wrote it, facing them the right way round.
pub fn _the_role_said_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_found = a[0].clone();
    let mut v_role = V::Undef;
    let mut v_first = V::Undef;
    let mut v__ = V::Undef;
    let mut v_rest = V::Undef;
    v_role = rt::lower(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o1 = v_found.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)?;
    if rt::contains(&rt::g(n::G_ROLE_SAID_BACK), &v_role)? {
        return Ok(rt::index(&rt::g(n::G_ROLE_SAID_BACK), &v_role)?);
    }
    if rt::truthy(&rt::method(&v_role, "startswith", &[rt::k(K + 2).clone()], &[])?) {
        return Ok(v_role.clone());
    }
    let w2 = rt::method(&v_role, "partition", &[rt::k(K + 0 /*   */).clone()], &[])?;
    let u2 = rt::unpack(&w2, 3)?;
    v_first = u2[0].clone();
    v__ = u2[1].clone();
    v_rest = u2[2].clone();
    if (rt::contains(&rt::g(n::G_THEIR), &v_first)? && rt::truthy(&v_rest)) {
        return Ok(rt::add(&rt::add(&rt::index(&rt::g(n::G_THEIR), &v_first)?, rt::k(K + 0 /*   */))?, &v_rest)?);
    }
    if rt::contains(rt::k(K + 3), &v_first)? {
        return Ok(v_role.clone());
    }
    return Ok(rt::add(rt::k(K + 4 /* the  */), &v_role)?);
}
static SIG__the_role_said_back: rt::Sig = rt::Sig { name: "_the_role_said_back", params: &["found"], positional: 1, vararg: false, kwarg: false };

/// True when one of the last two things the person said was about a body or a threat.
pub fn _a_body_line_above(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_said = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_said = V::list({ let mut l3: Vec<V> = Vec::new();
    for x4 in rt::iter(&{ let o5 = rt::get(&v_memory, rt::k(K + 5 /* turns */))?; if rt::truthy(&o5) { o5 } else { V::list(vec![]) } })? {
    let v_turn = x4;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l3.push(rt::str(&{ let o6 = rt::get(&v_turn, rt::k(K + 6 /* user */))?; if rt::truthy(&o6) { o6 } else { rt::k(K + 1 /*  */).clone() } }));
    }
l3 });
    return Ok(V::Bool({ let mut r7 = false;
    'g7: for x8 in rt::iter(&rt::slice(&v_said, &V::Int(-2), &V::None, &V::None)?)? {
    let v_line = x8;
    if rt::truthy(&rt::method(&rt::g(n::G_A_BODY_LINE), "search", &[rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&v_line)?)?], &[])?], &[])?) { r7 = true; break 'g7; }
    }
r7 }));
}
static SIG__a_body_line_above: rt::Sig = rt::Sig { name: "_a_body_line_above", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The question back to "my boss keeps moving the goalposts", or None.
///
/// Both halves of the turn are read here because they are the same turn: the thing happens
/// again and again, or the person said it once and was brushed off. In either case nothing in
/// the line can be looked up and the next step is the same question.
pub fn _a_person_who_keeps(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_repaired = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_said = V::Undef;
    let mut v_role = V::Undef;
    let mut v_line = V::Undef;
    let mut v_match = V::Undef;
    let mut v_after = V::Undef;
    let mut v_brush = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_says = V::Undef;
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o9 = v_clean.clone(); if rt::truthy(&o9) { o9 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    v_role = V::None;
    'l12: for x10 in rt::iter(&V::tuple(vec![v_said.clone(), rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o11 = v_repaired.clone(); if rt::truthy(&o11) { o11 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?]))? {
        v_line = x10;
        v_match = rt::method(&rt::g(n::G_A_PERSON_WHO_KEEPS), "search", &[v_line.clone()], &[])?;
        if !rt::truthy(&v_match) {
            continue 'l12;
        }
        v_after = rt::slice(&v_line, &rt::method(&v_match, "end", &[], &[])?, &rt::add(&rt::method(&v_match, "end", &[], &[])?, &V::Int(70))?, &V::None)?;
        v_brush = rt::method(&rt::g(n::G_A_BRUSH_OFF), "search", &[v_after.clone()], &[])?;
        if ((rt::truthy(&v_brush) || (rt::truthy(&rt::method(&rt::g(n::G_KEEPS_DOING_IT), "search", &[v_after.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_A_COMPLAINT_WORD), "search", &[v_line.clone()], &[])?))) && !rt::truthy(&rt::method(&rt::g(n::G_A_WARM_MEMORY), "search", &[v_line.clone()], &[])?)) {
            v_role = self::_the_role_said_back(&[rt::slice(&v_line, &rt::method(&v_match, "start", &[], &[])?, &rt::method(&v_match, "end", &[], &[])?, &V::None)?])?;
            v_pool = if rt::truthy(&v_brush) { rt::g(n::G_THE_BRUSH_OFF_REPLIES) } else { rt::g(n::G_PERSON_WHO_KEEPS_REPLIES) };
            break 'l12;
        }
    }
    if !rt::truthy(&v_role) {
        return Ok(V::None);
    }
    if (rt::truthy(&crate::compose::fallback::in_a_safety_thread(&[v_memory.clone()])?) || rt::truthy(&crate::compose::fallback::_grief_thread(&[v_memory.clone()])?) || rt::truthy(&crate::compose::fallback::_in_a_loss_thread(&[v_memory.clone()])?) || rt::truthy(&self::_a_body_line_above(&[v_memory.clone()])?)) {
        return Ok(V::None);
    }
    v_says = rt::str(&{ let o13 = crate::compose::fallback::_the_line_before(&[v_memory.clone()])?; if rt::truthy(&o13) { o13 } else { rt::k(K + 1 /*  */).clone() } });
    if (rt::truthy(&v_says) && rt::truthy(&crate::compose::fallback::_in_a_pool(&[v_says.clone(), V::tuple(vec![rt::g(n::G_PERSON_WHO_KEEPS_REPLIES), rt::g(n::G_THE_BRUSH_OFF_REPLIES)])])?)) {
        return Ok(V::None);
    }
    return Ok(crate::compose::fallback_chain::_choose(&[V::list({ let mut l14: Vec<V> = Vec::new();
    for x15 in rt::iter(&rt::bound(&v_pool, "pool")?)? {
    let v_line = x15;
    l14.push(rt::method(&v_line, "format", &[], &[("role", v_role.clone()), ("Role", rt::add(&rt::method(&rt::index(&v_role, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_role, &V::Int(1), &V::None, &V::None)?)?)])?);
    }
l14 }), v_memory.clone(), v_clean.clone(), V::None])?);
}
static SIG__a_person_who_keeps: rt::Sig = rt::Sig { name: "_a_person_who_keeps", params: &["clean", "repaired", "memory"], positional: 3, vararg: false, kwarg: false };

/// The reply to a role that keeps doing it, or none for every other line.
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_repaired = a[1].clone();
    let mut v_memory = a[2].clone();
    return Ok(self::_a_person_who_keeps(&[v_clean.clone(), v_repaired.clone(), v_memory.clone()])?);
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["clean", "repaired", "memory"], positional: 3, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G__choose, rt::import_from(crate::compose::fallback::ID, "_choose")?);
    rt::gset(n::G__grief_thread, rt::import_from(crate::compose::fallback::ID, "_grief_thread")?);
    rt::gset(n::G__in_a_loss_thread, rt::import_from(crate::compose::fallback::ID, "_in_a_loss_thread")?);
    rt::gset(n::G__in_a_pool, rt::import_from(crate::compose::fallback::ID, "_in_a_pool")?);
    rt::gset(n::G__the_line_before, rt::import_from(crate::compose::fallback::ID, "_the_line_before")?);
    rt::gset(n::G_in_a_safety_thread, rt::import_from(crate::compose::fallback::ID, "in_a_safety_thread")?);
    rt::gset(n::G_ROLE_WITH_SOMEBODY_ABOVE, rt::k(K + 7).clone());
    rt::gset(n::G_A_COMPLAINT_WORD, rt::pattern(rt::k(K + 8), &V::Int(2))?);
    rt::gset(n::G_KEEPS_DOING_IT, rt::pattern(rt::k(K + 9), &V::Int(2))?);
    rt::gset(n::G_A_PERSON_WHO_KEEPS, rt::pattern(&rt::add(&rt::add(rt::k(K + 10), &rt::g_checked(n::G_ROLE_WITH_SOMEBODY_ABOVE, "ROLE_WITH_SOMEBODY_ABOVE")?)?, rt::k(K + 11 /* \\b */))?, &V::Int(2))?);
    rt::gset(n::G_A_WARM_MEMORY, rt::pattern(rt::k(K + 12), &V::Int(2))?);
    rt::gset(n::G_A_BRUSH_OFF, rt::pattern(rt::k(K + 13), &V::Int(2))?);
    rt::gset(n::G_THE_BRUSH_OFF_REPLIES, rt::k(K + 14).clone());
    rt::gset(n::G_PERSON_WHO_KEEPS_REPLIES, rt::k(K + 15).clone());
    rt::gset(n::G_ROLE_SAID_BACK, rt::k(K + 16).clone());
    rt::gset(n::G_THEIR, rt::k(K + 17).clone());
    rt::gset(n::G__the_role_said_back, rt::def(&SIG__the_role_said_back, vec![], self::_the_role_said_back));
    rt::gset(n::G_A_BODY_LINE, rt::pattern(rt::k(K + 18), &V::Int(2))?);
    rt::gset(n::G__a_body_line_above, rt::def(&SIG__a_body_line_above, vec![], self::_a_body_line_above));
    rt::gset(n::G__a_person_who_keeps, rt::def(&SIG__a_person_who_keeps, vec![], self::_a_person_who_keeps));
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![], self::reply_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
