//! Generated from `bot/modules/dreams.py` by tools/py2rs.py.
//!
//! A dream is a scene, and the line about it is answered as one.
//!
//!     i dreamt my dad died           ->  not a condolence: a dream about someone dying is common
//!     i had a dream my house was on
//!       fire                         ->  not "ugh, that's a lot to carry"
//!     i dreamed i was drowning       ->  not "then something has to come off the list"
//!     i keep dreaming my teeth fall
//!       out                          ->  not the answer for a six year old's milk teeth
//!
//! Every one of those was answered on main by a reader that took the scene for an event: the loss
//! composer offered sympathy for a death that had not happened, the teeth entry explained a child's
//! milk teeth, and the overwhelm reply told a dreamer to shorten their to-do list. The words are the
//! same either way, so the only thing that separates them is the frame: `dreamt`, `dreamed`, `i had
//! a dream`, `i keep dreaming`.
//!
//! The frame is what this module reads, and it reads it the way the sentence is built - the dream
//! verb has to come *before* the scene it is about. "my dad died and i dreamt about him last night"
//! is a real death with a dream after it and belongs to `bot/compose/loss.py`; "i dreamt my dad
//! died" is the dream and belongs here. A line with no first person in the frame ("why do we
//! dream", "what do dreams mean") is not this module's question either: those are the science and
//! sleep entries, and they answer them well.
//!
//! Above the knowledge base (0) and above `loss` (2000) and `grief` (2100), because those two read
//! the scene as an event and offer sympathy for it, and below the memory store (7000) and the safety
//! band (9000), whose turns these are not.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 445;
const K: u32 = 69340;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 34967;
    pub const G__dream: u32 = 34968;
    pub const G_PRIORITY: u32 = 34969;
    pub const G_SOMEONE_DIED: u32 = 34970;
    pub const G_A_FIRE: u32 = 34971;
    pub const G_A_BREAK_IN: u32 = 34972;
    pub const G_CHASED_OR_FALLING: u32 = 34973;
    pub const G_ILL_IN_THE_DREAM: u32 = 34974;
    pub const G_A_GOOD_ONE: u32 = 34975;
    pub const G_DIED_MYSELF: u32 = 34976;
    pub const G_ATTACKED: u32 = 34977;
    pub const G_TEETH: u32 = 34978;
    pub const G_AN_EX: u32 = 34979;
    pub const G_A_BABY: u32 = 34980;
    pub const G_PEOPLE_HURT: u32 = 34981;
    pub const G_DEATH_LINES: u32 = 34982;
    pub const G_BREAK_IN_LINES: u32 = 34983;
    pub const G_FIRE_LINES: u32 = 34984;
    pub const G_CHASE_LINES: u32 = 34985;
    pub const G_TEETH_LINES: u32 = 34986;
    pub const G_EX_LINES: u32 = 34987;
    pub const G_BABY_LINES: u32 = 34988;
    pub const G_GOOD_LINES: u32 = 34989;
    pub const G_OWN_DEATH_LINES: u32 = 34990;
    pub const G_ATTACK_LINES: u32 = 34991;
    pub const G_A_VISIT: u32 = 34992;
    pub const G_VISIT_LINES: u32 = 34993;
    pub const G_PEOPLE_HURT_LINES: u32 = 34994;
    pub const G_ILL_LINES: u32 = 34995;
    pub const G_PLAIN_LINES: u32 = 34996;
    pub const G_SETTLED_LINES: u32 = 34997;
    pub const G__settled: u32 = 34998;
    pub const G_respond: u32 = 34999;
    pub const G_CLAIMS_INSTEAD: u32 = 35000;
}


/// One of the lines, picked by the words so the same dream gets the same answer.
pub fn _settled(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_choices = a[1].clone();
    return Ok(rt::index(&v_choices, &rt::rem(&rt::b(B::sum, &[rt::generator({ let mut l1: Vec<V> = Vec::new();
    for x2 in rt::iter(&v_line)? {
    let v_c = x2;
    l1.push(rt::b(B::ord, &[v_c.clone()], &[])?);
    }
l1 })], &[])?, &V::int(rt::len(&v_choices)?))?)?);
}
static SIG__settled: rt::Sig = rt::Sig { name: "_settled", params: &["line", "choices"], positional: 2, vararg: false, kwarg: false };

/// An answer for a dream somebody is telling, or None for every other line.
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_scene = V::Undef;
    v_line = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o3 = v_text.clone(); if rt::truthy(&o3) { o3 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    v_scene = crate::memory::dream::the_scene(&[v_line.clone()])?;
    if (rt::truthy(&v_scene) && !rt::truthy(&crate::memory::dream::a_dream_is_not_happening(&[v_line.clone()])?)) {
        return Ok(V::None);
    }
    if !rt::truthy(&v_scene) {
        if (rt::truthy(&rt::method(&rt::g(crate::memory::dream::n::G_SETTLED_IT), "search", &[v_line.clone()], &[])?) && rt::truthy(&crate::memory::dream::told_in_the_turn_before(&[v_memory.clone()])?)) {
            return Ok(self::_settled(&[v_line.clone(), rt::g(n::G_SETTLED_LINES)])?);
        }
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_SOMEONE_DIED), "search", &[rt::slice(&v_line, &V::None, &rt::method(&v_line, "find", &[v_scene.clone()], &[])?, &V::None)?], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_FIRE), "search", &[rt::slice(&v_line, &V::None, &rt::method(&v_line, "find", &[v_scene.clone()], &[])?, &V::None)?], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_DIED_MYSELF), "search", &[v_scene.clone()], &[])?) {
        return Ok(self::_settled(&[v_line.clone(), rt::g(n::G_OWN_DEATH_LINES)])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_ATTACKED), "search", &[v_scene.clone()], &[])?) {
        return Ok(self::_settled(&[v_line.clone(), rt::g(n::G_ATTACK_LINES)])?);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_ILL_IN_THE_DREAM), "search", &[v_scene.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_PEOPLE_HURT), "search", &[v_scene.clone()], &[])?)) {
        return Ok(self::_settled(&[v_line.clone(), rt::g(n::G_ILL_LINES)])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_SOMEONE_DIED), "search", &[v_scene.clone()], &[])?) {
        return Ok(self::_settled(&[v_line.clone(), rt::g(n::G_DEATH_LINES)])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_TEETH), "search", &[v_scene.clone()], &[])?) {
        return Ok(self::_settled(&[v_line.clone(), rt::g(n::G_TEETH_LINES)])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_FIRE), "search", &[v_scene.clone()], &[])?) {
        return Ok(self::_settled(&[v_line.clone(), rt::g(n::G_FIRE_LINES)])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_BREAK_IN), "search", &[v_scene.clone()], &[])?) {
        return Ok(self::_settled(&[v_line.clone(), rt::g(n::G_BREAK_IN_LINES)])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_BABY), "search", &[v_scene.clone()], &[])?) {
        return Ok(self::_settled(&[v_line.clone(), rt::g(n::G_BABY_LINES)])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_AN_EX), "search", &[v_scene.clone()], &[])?) {
        return Ok(self::_settled(&[v_line.clone(), rt::g(n::G_EX_LINES)])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_VISIT), "search", &[v_scene.clone()], &[])?) {
        return Ok(self::_settled(&[v_line.clone(), rt::g(n::G_VISIT_LINES)])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_PEOPLE_HURT), "search", &[v_scene.clone()], &[])?) {
        return Ok(self::_settled(&[v_line.clone(), rt::g(n::G_PEOPLE_HURT_LINES)])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_CHASED_OR_FALLING), "search", &[v_scene.clone()], &[])?) {
        return Ok(self::_settled(&[v_line.clone(), rt::g(n::G_CHASE_LINES)])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_GOOD_ONE), "search", &[v_scene.clone()], &[])?) {
        return Ok(self::_settled(&[v_line.clone(), rt::g(n::G_GOOD_LINES)])?);
    }
    return Ok(self::_settled(&[v_line.clone(), rt::g(n::G_PLAIN_LINES)])?);
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True on the dream lines another reader claims as it comes, where this module has the answer.
///
/// The death, the fire and the lost tooth are claims: a line with the word "died" in it is met
/// with a condolence before anything else is read, which is right for a death and wrong for
/// "i dreamt my dad died". Declaring the claim here is what lets the dream answer take that turn.
pub fn CLAIMS_INSTEAD(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let r4: Result<(), rt::Exc> = 't4: {
        return Ok(V::Bool(rt::truthy(&rt::tr!('t4, self::respond(&[v_text.clone(), v_memory.clone()])))));
        Ok(())
    };
    if let Err(e4) = r4 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG_CLAIMS_INSTEAD: rt::Sig = rt::Sig { name: "CLAIMS_INSTEAD", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G__dream, rt::import_from(crate::memory::ID, "dream")?);
    rt::gset(n::G_PRIORITY, V::Int(3000));
    rt::gset(n::G_SOMEONE_DIED, rt::pattern(rt::k(K + 2), &V::Int(0))?);
    rt::gset(n::G_A_FIRE, rt::pattern(rt::k(K + 3), &V::Int(0))?);
    rt::gset(n::G_A_BREAK_IN, rt::pattern(rt::k(K + 4), &V::Int(0))?);
    rt::gset(n::G_CHASED_OR_FALLING, rt::pattern(rt::k(K + 5), &V::Int(0))?);
    rt::gset(n::G_ILL_IN_THE_DREAM, rt::pattern(rt::k(K + 6), &V::Int(0))?);
    rt::gset(n::G_A_GOOD_ONE, rt::pattern(rt::k(K + 7), &V::Int(0))?);
    rt::gset(n::G_DIED_MYSELF, rt::pattern(rt::k(K + 8), &V::Int(0))?);
    rt::gset(n::G_ATTACKED, rt::pattern(rt::k(K + 9), &V::Int(0))?);
    rt::gset(n::G_TEETH, rt::pattern(rt::k(K + 10 /* \\b(?:teeth|tooth|molar|gums)\\b */), &V::Int(0))?);
    rt::gset(n::G_AN_EX, rt::pattern(rt::k(K + 11), &V::Int(0))?);
    rt::gset(n::G_A_BABY, rt::pattern(rt::k(K + 12 /* \\b(?:baby|babies|newborn|toddler|pregnant|infant)\\b */), &V::Int(0))?);
    rt::gset(n::G_PEOPLE_HURT, rt::pattern(rt::k(K + 13), &V::Int(0))?);
    rt::gset(n::G_DEATH_LINES, rt::k(K + 14).clone());
    rt::gset(n::G_BREAK_IN_LINES, rt::k(K + 15).clone());
    rt::gset(n::G_FIRE_LINES, rt::k(K + 16).clone());
    rt::gset(n::G_CHASE_LINES, rt::k(K + 17).clone());
    rt::gset(n::G_TEETH_LINES, rt::k(K + 18).clone());
    rt::gset(n::G_EX_LINES, rt::k(K + 19).clone());
    rt::gset(n::G_BABY_LINES, rt::k(K + 20).clone());
    rt::gset(n::G_GOOD_LINES, rt::k(K + 21).clone());
    rt::gset(n::G_OWN_DEATH_LINES, rt::k(K + 22).clone());
    rt::gset(n::G_ATTACK_LINES, rt::k(K + 23).clone());
    rt::gset(n::G_A_VISIT, rt::pattern(rt::k(K + 24), &V::Int(0))?);
    rt::gset(n::G_VISIT_LINES, rt::k(K + 25).clone());
    rt::gset(n::G_PEOPLE_HURT_LINES, rt::k(K + 26).clone());
    rt::gset(n::G_ILL_LINES, rt::k(K + 27).clone());
    rt::gset(n::G_PLAIN_LINES, rt::k(K + 28).clone());
    rt::gset(n::G_SETTLED_LINES, rt::k(K + 29).clone());
    rt::gset(n::G__settled, rt::def(&SIG__settled, vec![], self::_settled));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    rt::gset(n::G_CLAIMS_INSTEAD, rt::def(&SIG_CLAIMS_INSTEAD, vec![], self::CLAIMS_INSTEAD));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
