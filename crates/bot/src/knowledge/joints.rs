//! Generated from `bot/knowledge/joints.py` by tools/py2rs.py.
//!
//! A joint that clicks, pops or grinds: the noise people notice and then ask about.
//!
//! "my knuckle clicks when i bend it", "my jaw clicks when i eat", "my wrist clicks when i move it"
//! are everyday lines, typed as a symptom rather than a question, so the key is the part plus the
//! word for the noise. The knee has had an answer of its own since the sport domain was written
//! (bot/knowledge/sport.py, knee-noise), and every other joint had none: the line came back as an
//! echo, which is the worst answer for a person who is quietly wondering whether it is serious.
//!
//! The reply is built from the part the line names, because a clicking jaw and a clicking knuckle
//! are not the same worry, and "a joint of yours clicks" reads as if nobody heard which one.
//!
//! A line that also says it hurts is not this entry at all: the body-part entries already answer
//! "my wrist clicks when i move it and it hurts" with what a wrist pain probably is and what to do
//! about it, and a general "have it looked at" would say less than the answer it replaced. So the
//! words for hurting are in AVOID, and this entry answers the noise on its own.
//!
//! The words of a machine and of a sense are held out in AVOID: cars, boilers, phones and doors
//! click all day, and an ear that clicks is a hearing question, not a joint.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 202;
const K: u32 = 33198;

/// Where this module keeps its names.
pub mod n {
    pub const G_entry: u32 = 17260;
    pub const G_re: u32 = 17261;
    pub const G_ANSWERS: u32 = 17262;
    pub const G_NOISY: u32 = 17263;
    pub const G_PARTS: u32 = 17264;
    pub const G_ONE: u32 = 17265;
    pub const G_HURTS: u32 = 17266;
    pub const G_AVOID: u32 = 17267;
    pub const G_SHOULDER_TIMELINE_CARD: u32 = 17268;
    pub const G_SHOULDER_IMPLANT_CARD: u32 = 17269;
    pub const G_SHOULDER_SORE_CARD: u32 = 17270;
    pub const G_SHOULDER_SLEEPING_CARD: u32 = 17271;
    pub const G__timeline: u32 = 17272;
    pub const G__implant_life: u32 = 17273;
    pub const G__soreness: u32 = 17274;
    pub const G__sleeping: u32 = 17275;
    pub const G__words: u32 = 17276;
    pub const G__a: u32 = 17277;
    pub const G__joint: u32 = 17278;
    pub const G_NEW_JOINT_NOISE: u32 = 17279;
    pub const G_NEW_JOINT_CARD: u32 = 17280;
    pub const G_ROAD_WORDS: u32 = 17281;
    pub const G__not_a_road: u32 = 17282;
    pub const G_A_REPLACING_A_THING: u32 = 17283;
    pub const G_THE_JOINT_WORDS: u32 = 17284;
    pub const G__not_something_else_replaced: u32 = 17285;
    pub const G__a_replacement: u32 = 17286;
    pub const G_REPLACED_JOINT: u32 = 17287;
    pub const G_SHOULDER: u32 = 17288;
    pub const G_HIP_KNEE: u32 = 17289;
    pub const G_TIMELINE: u32 = 17290;
    pub const G_TIMELINE_CARD: u32 = 17291;
    pub const G_SORE: u32 = 17292;
    pub const G_SORE_CARD: u32 = 17293;
    pub const G_KNEEL: u32 = 17294;
    pub const G_KNEEL_CARD: u32 = 17295;
    pub const G_IMPLANT_LIFE: u32 = 17296;
    pub const G_IMPLANT_CARD: u32 = 17297;
    pub const G_WASH: u32 = 17298;
    pub const G_WASH_CARD: u32 = 17299;
    pub const G_STAIRS: u32 = 17300;
    pub const G_STAIRS_CARD: u32 = 17301;
    pub const G_SLEEPING: u32 = 17302;
    pub const G_SLEEPING_CARD: u32 = 17303;
    pub const G_SCAR: u32 = 17304;
    pub const G_SCAR_CARD: u32 = 17305;
    pub const G_LOOSE: u32 = 17306;
    pub const G_SWOLLEN_LEG: u32 = 17307;
    pub const G_SWOLLEN_LEG_CARD: u32 = 17308;
    pub const G_LOOSE_CARD: u32 = 17309;
    pub const G__noisy_joint: u32 = 17310;
    pub const G_ENTRIES: u32 = 17311;
    pub const G_LOCKED: u32 = 17312;
    pub const G_LOCK_PARTS: u32 = 17313;
    pub const G_TRIGGER_FINGER_CARD: u32 = 17314;
    pub const G_LOCKED_CARD: u32 = 17315;
    pub const G__locked_joint: u32 = 17316;
}


/// The healing schedule, spoken about the joint the line named.
pub fn _timeline(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    if rt::eq_str(&self::_joint(&[v_understood.clone()])?, "shoulder") {
        return Ok(rt::g(n::G_SHOULDER_TIMELINE_CARD));
    }
    return Ok(rt::g(n::G_TIMELINE_CARD));
}
static SIG__timeline: rt::Sig = rt::Sig { name: "_timeline", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _implant_life(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    if rt::eq_str(&self::_joint(&[v_understood.clone()])?, "shoulder") {
        return Ok(rt::g(n::G_SHOULDER_IMPLANT_CARD));
    }
    return Ok(rt::g(n::G_IMPLANT_CARD));
}
static SIG__implant_life: rt::Sig = rt::Sig { name: "_implant_life", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _soreness(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    if rt::eq_str(&self::_joint(&[v_understood.clone()])?, "shoulder") {
        return Ok(rt::g(n::G_SHOULDER_SORE_CARD));
    }
    return Ok(rt::g(n::G_SORE_CARD));
}
static SIG__soreness: rt::Sig = rt::Sig { name: "_soreness", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _sleeping(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    if rt::eq_str(&self::_joint(&[v_understood.clone()])?, "shoulder") {
        return Ok(rt::g(n::G_SHOULDER_SLEEPING_CARD));
    }
    return Ok(rt::g(n::G_SLEEPING_CARD));
}
static SIG__sleeping: rt::Sig = rt::Sig { name: "_sleeping", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Every word of the line, and of the turn it leans on, as a set.
pub fn _words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_key = V::Undef;
    let mut v_word = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(rt::b(B::set, &[], &[])?);
    }
    v_found = rt::b(B::set, &[], &[])?;
    'l2: for x1 in rt::iter(rt::k(K + 1))? {
        v_key = x1;
        'l5: for x3 in rt::iter(&{ let o4 = rt::get(&v_understood, &v_key)?; if rt::truthy(&o4) { o4 } else { rt::k(K + 2).clone() } })? {
            v_word = x3;
            if rt::isa(&v_word, &[B::str]) {
                let _ = rt::method(&v_found, "add", &[rt::lower(&v_word)?], &[])?;
            }
        }
    }
    return Ok(v_found.clone());
}
static SIG__words: rt::Sig = rt::Sig { name: "_words", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The article for the word: "an ankle", "a knuckle". The sentence is spoken about the
/// part the person named, so it has to read like a sentence for every one of them.
pub fn _a(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    return Ok(rt::add(&if rt::contains(rt::k(K + 3 /* aeiou */), &rt::slice(&v_word, &V::None, &V::Int(1), &V::None)?)? { rt::k(K + 4 /* an  */).clone() } else { rt::k(K + 5 /* a  */).clone() }, &v_word)?);
}
static SIG__a: rt::Sig = rt::Sig { name: "_a", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// "shoulder" if the line named one, otherwise "replacement" for a hip or a knee.
///
/// The numbers in the cards below are a hip's and a knee's - sticks, driving an emergency stop,
/// kneeling, 15 to 25 years - and a shoulder shares none of them. Rather than fence the shoulder
/// out of the row entirely (which would send the person back to a shrug), the card speaks about
/// the joint they had.
pub fn _joint(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    v_words = self::_words(&[v_understood.clone()])?;
    return Ok(if { let mut r6 = false;
    'g6: for x7 in rt::iter(&rt::g(n::G_SHOULDER))? {
    let v_word = x7;
    if rt::contains(&v_words, &v_word)? { r6 = true; break 'g6; }
    }
r6 } { rt::k(K + 0 /* shoulder */).clone() } else { rt::k(K + 6 /* replacement */).clone() });
}
static SIG__joint: rt::Sig = rt::Sig { name: "_joint", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True unless the line is about a road that names no joint - then a roadworks line answers.
pub fn _not_a_road(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    v_words = self::_words(&[v_understood.clone()])?;
    if !{ let mut r8 = false;
    'g8: for x9 in rt::iter(&rt::g(n::G_ROAD_WORDS))? {
    let v_word = x9;
    if rt::contains(&v_words, &v_word)? { r8 = true; break 'g8; }
    }
r8 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(({ let mut r12 = false;
    'g12: for x13 in rt::iter(&rt::g(n::G_PARTS))? {
    let v_word = x13;
    if rt::contains(&v_words, &v_word)? { r12 = true; break 'g12; }
    }
r12 } || { let mut r14 = false;
    'g14: for x15 in rt::iter(rt::k(K + 7))? {
    let v_word = x15;
    if rt::contains(&v_words, &v_word)? { r14 = true; break 'g14; }
    }
r14 })));
}
static SIG__not_a_road: rt::Sig = rt::Sig { name: "_not_a_road", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True unless the line replaces a thing that is not a joint - a bath, a boiler, a road.
pub fn _not_something_else_replaced(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_things = V::Undef;
    v_said = if rt::isa(&v_understood, &[B::dict]) { rt::str(&{ let o16 = rt::get(&{ let o18 = v_understood.clone(); if rt::truthy(&o18) { o18 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* clean */))?; if rt::truthy(&o16) { o16 } else { rt::k(K + 8 /*  */).clone() } }) } else { rt::k(K + 8 /*  */).clone() };
    v_things = rt::method(&rt::g(n::G_A_REPLACING_A_THING), "findall", &[rt::lower(&v_said)?], &[])?;
    if !rt::truthy(&v_things) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r19 = false;
    'g19: for x20 in rt::iter(&v_things)? {
    let v_word = x20;
    if rt::contains(&rt::g(n::G_THE_JOINT_WORDS), &v_word)? { r19 = true; break 'g19; }
    }
r19 }));
}
static SIG__not_something_else_replaced: rt::Sig = rt::Sig { name: "_not_something_else_replaced", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// One of the cards about a joint that was replaced, which a road line must not reach.
pub fn _a_replacement(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_args = a[0].clone();
    let mut v_kwargs = a[1].clone();
    let mut v_asked = V::Undef;
    v_asked = rt::method(&v_kwargs, "pop", &[rt::k(K + 10 /* guard */).clone(), V::None], &[])?;
    if rt::is_none(&v_asked) {
        let w22 = { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
        let _depth = rt::enter()?;
        let mut v_understood = a[0].clone();
        Ok({ let o21 = self::_not_a_road(&[v_understood.clone()])?; if !rt::truthy(&o21) { o21 } else { self::_not_something_else_replaced(&[v_understood.clone()])? } })
}) };
        rt::set_index(&v_kwargs, rt::k(K + 10 /* guard */), w22)?;
    } else {
        let w25 = { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_asked = v_asked.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
        let _depth = rt::enter()?;
        let mut v_understood = a[0].clone();
        Ok({ let o24 = self::_not_a_road(&[v_understood.clone()])?; if !rt::truthy(&o24) { o24 } else { { let o23 = self::_not_something_else_replaced(&[v_understood.clone()])?; if !rt::truthy(&o23) { o23 } else { rt::call(&v_asked.clone(), &[v_understood.clone()], &[])? } } } })
}) };
        rt::set_index(&v_kwargs, rt::k(K + 10 /* guard */), w25)?;
    }
    return Ok(rt::call(&rt::g(crate::knowledge::lookup::n::G_entry), &{ let mut i26: Vec<V> = Vec::new();
i26.extend(rt::collect(&v_args)?); i26 }, &{ let mut w27: Vec<(&'static str, V)> = Vec::new(); w27.extend(rt::keywords(&v_kwargs)?); w27 })?);
}
static SIG__a_replacement: rt::Sig = rt::Sig { name: "_a_replacement", params: &[], positional: 0, vararg: true, kwarg: true };

/// The noise answer, about the part the line named: "A knuckle that clicks...".
///
/// A line with a word for hurting never reaches here: it is in AVOID, so the body-part entry
/// answers it with what the pain probably is.
pub fn _noisy_joint(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_part = V::Undef;
    v_words = self::_words(&[v_understood.clone()])?;
    v_part = 'n28: {     for x29 in rt::iter(&rt::g(n::G_PARTS))? {
    let v_word = x29;
    if !rt::contains(&v_words, &v_word)? { continue; }
    break 'n28 rt::method(&rt::g(n::G_ONE), "get", &[v_word.clone(), v_word.clone()], &[])?;
    }
rt::k(K + 11 /* joint */).clone() };
    return Ok(rt::add(&rt::method(&self::_a(&[v_part.clone()])?, "capitalize", &[], &[])?, rt::k(K + 12))?);
}
static SIG__noisy_joint: rt::Sig = rt::Sig { name: "_noisy_joint", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The lock answer, about the part the line named, with the finger's own self-care.
pub fn _locked_joint(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_part = V::Undef;
    v_words = self::_words(&[v_understood.clone()])?;
    v_part = 'n30: {     for x31 in rt::iter(&rt::g(n::G_LOCK_PARTS))? {
    let v_word = x31;
    if !rt::contains(&v_words, &v_word)? { continue; }
    break 'n30 rt::method(&rt::g(n::G_ONE), "get", &[v_word.clone(), v_word.clone()], &[])?;
    }
rt::k(K + 11 /* joint */).clone() };
    if rt::contains(rt::k(K + 13), &v_part)? {
        return Ok(rt::g(n::G_TRIGGER_FINGER_CARD));
    }
    return Ok(rt::method(&rt::g(n::G_LOCKED_CARD), "format", &[], &[("part", v_part.clone())])?);
}
static SIG__locked_joint: rt::Sig = rt::Sig { name: "_locked_joint", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 14).clone());
    rt::gset(n::G_NOISY, rt::k(K + 15).clone());
    rt::gset(n::G_PARTS, rt::k(K + 16).clone());
    rt::gset(n::G_ONE, rt::k(K + 17).clone());
    rt::gset(n::G_HURTS, rt::k(K + 18).clone());
    rt::gset(n::G_AVOID, rt::k(K + 19).clone());
    rt::gset(n::G_SHOULDER_TIMELINE_CARD, rt::k(K + 20).clone());
    rt::gset(n::G_SHOULDER_IMPLANT_CARD, rt::k(K + 21).clone());
    rt::gset(n::G_SHOULDER_SORE_CARD, rt::k(K + 22).clone());
    rt::gset(n::G_SHOULDER_SLEEPING_CARD, rt::k(K + 23).clone());
    rt::gset(n::G__timeline, rt::def(&SIG__timeline, vec![], self::_timeline));
    rt::gset(n::G__implant_life, rt::def(&SIG__implant_life, vec![], self::_implant_life));
    rt::gset(n::G__soreness, rt::def(&SIG__soreness, vec![], self::_soreness));
    rt::gset(n::G__sleeping, rt::def(&SIG__sleeping, vec![], self::_sleeping));
    rt::gset(n::G__words, rt::def(&SIG__words, vec![], self::_words));
    rt::gset(n::G__a, rt::def(&SIG__a, vec![], self::_a));
    rt::gset(n::G__joint, rt::def(&SIG__joint, vec![], self::_joint));
    rt::gset(n::G_NEW_JOINT_NOISE, rt::k(K + 24).clone());
    rt::gset(n::G_NEW_JOINT_CARD, rt::k(K + 25).clone());
    rt::gset(n::G_ROAD_WORDS, rt::k(K + 26).clone());
    rt::gset(n::G__not_a_road, rt::def(&SIG__not_a_road, vec![], self::_not_a_road));
    rt::gset(n::G_A_REPLACING_A_THING, rt::pattern(rt::k(K + 27), &V::Int(0))?);
    rt::gset(n::G_THE_JOINT_WORDS, rt::k(K + 28).clone());
    rt::gset(n::G__not_something_else_replaced, rt::def(&SIG__not_something_else_replaced, vec![], self::_not_something_else_replaced));
    rt::gset(n::G__a_replacement, rt::def(&SIG__a_replacement, vec![], self::_a_replacement));
    rt::gset(n::G_REPLACED_JOINT, rt::k(K + 29).clone());
    rt::gset(n::G_SHOULDER, rt::k(K + 30).clone());
    rt::gset(n::G_HIP_KNEE, rt::k(K + 31).clone());
    rt::gset(n::G_TIMELINE, rt::k(K + 32).clone());
    rt::gset(n::G_TIMELINE_CARD, rt::k(K + 33).clone());
    rt::gset(n::G_SORE, rt::k(K + 34).clone());
    rt::gset(n::G_SORE_CARD, rt::k(K + 35).clone());
    rt::gset(n::G_KNEEL, rt::k(K + 36).clone());
    rt::gset(n::G_KNEEL_CARD, rt::k(K + 37).clone());
    rt::gset(n::G_IMPLANT_LIFE, rt::k(K + 38).clone());
    rt::gset(n::G_IMPLANT_CARD, rt::k(K + 39).clone());
    rt::gset(n::G_WASH, rt::k(K + 40).clone());
    rt::gset(n::G_WASH_CARD, rt::k(K + 41).clone());
    rt::gset(n::G_STAIRS, rt::k(K + 42).clone());
    rt::gset(n::G_STAIRS_CARD, rt::k(K + 43).clone());
    rt::gset(n::G_SLEEPING, rt::k(K + 44).clone());
    rt::gset(n::G_SLEEPING_CARD, rt::k(K + 45).clone());
    rt::gset(n::G_SCAR, rt::k(K + 46).clone());
    rt::gset(n::G_SCAR_CARD, rt::k(K + 47).clone());
    rt::gset(n::G_LOOSE, rt::k(K + 48).clone());
    rt::gset(n::G_SWOLLEN_LEG, rt::k(K + 49).clone());
    rt::gset(n::G_SWOLLEN_LEG_CARD, rt::k(K + 50).clone());
    rt::gset(n::G_LOOSE_CARD, rt::k(K + 51).clone());
    rt::gset(n::G__noisy_joint, rt::def(&SIG__noisy_joint, vec![], self::_noisy_joint));
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 52 /* noisy-joint */).clone(), V::tuple(vec![rt::g_checked(n::G_NOISY, "NOISY")?, rt::g_checked(n::G_PARTS, "PARTS")?]), rt::g(n::G__noisy_joint), rt::add(&rt::g_checked(n::G_AVOID, "AVOID")?, &rt::g_checked(n::G_HURTS, "HURTS")?)?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, rt::call(&rt::g(n::G__a_replacement), &[rt::k(K + 53 /* replaced-joint-noise */).clone(), V::tuple(vec![rt::g_checked(n::G_REPLACED_JOINT, "REPLACED_JOINT")?, rt::g_checked(n::G_NEW_JOINT_NOISE, "NEW_JOINT_NOISE")?]), rt::g_checked(n::G_NEW_JOINT_CARD, "NEW_JOINT_CARD")?], &[("bias", V::Int(2)), ("avoid", rt::k(K + 54).clone())])?, rt::call(&rt::g(n::G__a_replacement), &[rt::k(K + 55 /* joint-implant-life */).clone(), V::tuple(vec![rt::g_checked(n::G_REPLACED_JOINT, "REPLACED_JOINT")?, rt::g_checked(n::G_IMPLANT_LIFE, "IMPLANT_LIFE")?]), rt::g(n::G__implant_life)], &[("bias", V::Int(2))])?, rt::call(&rt::g(n::G__a_replacement), &[rt::k(K + 56 /* joint-kneeling */).clone(), V::tuple(vec![rt::g_checked(n::G_REPLACED_JOINT, "REPLACED_JOINT")?, rt::g_checked(n::G_KNEEL, "KNEEL")?]), rt::g_checked(n::G_KNEEL_CARD, "KNEEL_CARD")?], &[("bias", V::Int(2)), ("avoid", rt::k(K + 57).clone())])?, rt::call(&rt::g(n::G__a_replacement), &[rt::k(K + 58 /* joint-replacement-timeline */).clone(), V::tuple(vec![rt::g_checked(n::G_REPLACED_JOINT, "REPLACED_JOINT")?, rt::g_checked(n::G_TIMELINE, "TIMELINE")?]), rt::g(n::G__timeline)], &[("bias", V::Int(1)), ("avoid", rt::k(K + 59).clone())])?, rt::call(&rt::g(n::G__a_replacement), &[rt::k(K + 60 /* joint-replacement-washing */).clone(), V::tuple(vec![rt::g_checked(n::G_REPLACED_JOINT, "REPLACED_JOINT")?, rt::g_checked(n::G_WASH, "WASH")?]), rt::g_checked(n::G_WASH_CARD, "WASH_CARD")?], &[("bias", V::Int(2)), ("avoid", rt::k(K + 61).clone())])?, rt::call(&rt::g(n::G__a_replacement), &[rt::k(K + 62 /* joint-replacement-scar */).clone(), V::tuple(vec![rt::g_checked(n::G_REPLACED_JOINT, "REPLACED_JOINT")?, rt::g_checked(n::G_SCAR, "SCAR")?]), rt::g_checked(n::G_SCAR_CARD, "SCAR_CARD")?], &[("bias", V::Int(2)), ("avoid", rt::k(K + 63).clone())])?, rt::call(&rt::g(n::G__a_replacement), &[rt::k(K + 64 /* joint-replacement-stairs */).clone(), V::tuple(vec![rt::g_checked(n::G_HIP_KNEE, "HIP_KNEE")?, rt::g_checked(n::G_STAIRS, "STAIRS")?]), rt::g_checked(n::G_STAIRS_CARD, "STAIRS_CARD")?], &[("bias", V::Int(2)), ("avoid", rt::k(K + 65).clone())])?, rt::call(&rt::g(n::G__a_replacement), &[rt::k(K + 66 /* joint-replacement-sleeping */).clone(), V::tuple(vec![rt::g_checked(n::G_REPLACED_JOINT, "REPLACED_JOINT")?, rt::g_checked(n::G_SLEEPING, "SLEEPING")?]), rt::g(n::G__sleeping)], &[("bias", V::Int(2))])?, rt::call(&rt::g(n::G__a_replacement), &[rt::k(K + 67 /* joint-replacement-loose */).clone(), V::tuple(vec![rt::g_checked(n::G_REPLACED_JOINT, "REPLACED_JOINT")?, rt::g_checked(n::G_LOOSE, "LOOSE")?]), rt::g_checked(n::G_LOOSE_CARD, "LOOSE_CARD")?], &[("bias", V::Int(2)), ("avoid", rt::k(K + 68).clone())])?, rt::call(&rt::g(n::G__a_replacement), &[rt::k(K + 69 /* joint-replacement-swollen-leg */).clone(), V::tuple(vec![rt::g_checked(n::G_HIP_KNEE, "HIP_KNEE")?, rt::g_checked(n::G_SWOLLEN_LEG, "SWOLLEN_LEG")?]), rt::g_checked(n::G_SWOLLEN_LEG_CARD, "SWOLLEN_LEG_CARD")?], &[("bias", V::Int(2))])?, rt::call(&rt::g(n::G__a_replacement), &[rt::k(K + 70 /* joint-replacement-soreness */).clone(), V::tuple(vec![rt::g_checked(n::G_REPLACED_JOINT, "REPLACED_JOINT")?, rt::g_checked(n::G_SORE, "SORE")?]), rt::g(n::G__soreness)], &[("avoid", rt::k(K + 71).clone())])?]));
    rt::gset(n::G_LOCKED, rt::k(K + 72).clone());
    rt::gset(n::G_LOCK_PARTS, rt::add(&rt::g_checked(n::G_PARTS, "PARTS")?, rt::k(K + 73))?);
    rt::gset(n::G_TRIGGER_FINGER_CARD, rt::k(K + 74).clone());
    rt::gset(n::G_LOCKED_CARD, rt::k(K + 75).clone());
    rt::gset(n::G__locked_joint, rt::def(&SIG__locked_joint, vec![], self::_locked_joint));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 76 /* locked-joint */).clone(), V::tuple(vec![rt::g_checked(n::G_LOCKED, "LOCKED")?, rt::g_checked(n::G_LOCK_PARTS, "LOCK_PARTS")?]), rt::g(n::G__locked_joint), rt::k(K + 77).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
