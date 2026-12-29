//! Generated from `bot/knowledge/cook_kit.py` by tools/py2rs.py.
//!
//! Kitchen kit: how much water in the kettle, and a pan or a tin with burnt food on it.
//!
//! Two subjects that are about the thing rather than the food, and that share a fault: both were
//! answered badly by a neighbour. "how much water in a kettle" had no owner at all - the running-cost
//! table answers what a boil costs, not how full to fill it, and the brewing entry answers the leaves
//! - so it was the honest shrug. A cake tin or a baking tray with burnt food on it was read as a burn
//! on a person ("twenty minutes under cool running water") or as a pan on the hob ("simmer it for ten
//! minutes"), and neither is a job a tin can do.
//!
//! Both answers are one fact each, used with what the line already says: a mug is about 300 ml, so
//! the count on the line sets the water, and a full 1.7-litre kettle is five or six mugs the other way
//! round. Burnt-on food lifts in a soak, and the sentence is said for the thing that burnt on - a tin
//! is told why not to scour it, a tray gets baking paper, a shelf gets the bath.
//!
//! The same file holds what to do about a pan that is burnt on, or whose fat has smoked: the pan's
//! soak, the burnt dish's rescue and the reason a pan of oil smokes are all about the pan and what is
//! in it, and the oil entry's key takes a bare "burnt" beside "pan", which is how a pan to clean was
//! answered with a lecture on smoke points. `_burnt_on_the_pan` is the line between the two.
//!
//! A domain of its own rather than a part of bot/knowledge/cooking.py, which is at the world's 1 MB
//! file cap: a domain is one file with ENTRIES (bot/knowledge/__init__.py), and the helpers below are
//! the ones `cooking` already uses (`_says`, `_words_and_text`, `_FOOD`, the pan and bake word lists
//! and the vessel phrases), imported rather than copied.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 152;
const K: u32 = 15164;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 12156;
    pub const G__BURNT_EATING_REPLY: u32 = 12157;
    pub const G__BURNT_ON_A_PAN: u32 = 12158;
    pub const G__FOOD: u32 = 12159;
    pub const G__PAN_DISH: u32 = 12160;
    pub const G__REMOVAL_FROM_A_PAN: u32 = 12161;
    pub const G__VESSEL_PHRASES: u32 = 12162;
    pub const G__burnt_on_the_pan: u32 = 12163;
    pub const G__says: u32 = 12164;
    pub const G__words_and_text: u32 = 12165;
    pub const G_entry: u32 = 12166;
    pub const G_ANSWERS: u32 = 12167;
    pub const G_ML_PER_MUG: u32 = 12168;
    pub const G__POT_SPLASH: u32 = 12169;
    pub const G__ml: u32 = 12170;
    pub const G__COUNT_WORDS: u32 = 12171;
    pub const G__CUPS_SAID: u32 = 12172;
    pub const G__cups_said: u32 = 12173;
    pub const G__FULL_KETTLE_ASK: u32 = 12174;
    pub const G__FULL_KETTLE: u32 = 12175;
    pub const G__tea_water: u32 = 12176;
    pub const G__BLANK_STUFF: u32 = 12177;
    pub const G__burnt_tin: u32 = 12178;
    pub const G__BURNT_PAN_REPLY: u32 = 12179;
    pub const G__PAN_CLEAN: u32 = 12180;
    pub const G__NOT_A_PAN: u32 = 12181;
    pub const G__A_PAN: u32 = 12182;
    pub const G__PAN_STUCK: u32 = 12183;
    pub const G__PAN_SOMETHING: u32 = 12184;
    pub const G__PAN_BURNT: u32 = 12185;
    pub const G__BURNT_EATING_SAFETY: u32 = 12186;
    pub const G__burnt_pan: u32 = 12187;
    pub const G__KIT_DAMAGE: u32 = 12188;
    pub const G__KIT_THING: u32 = 12189;
    pub const G__kit_damaged: u32 = 12190;
    pub const G_WHAT_IS_ASK: u32 = 12191;
    pub const G_NOT_A_WHAT_IS: u32 = 12192;
    pub const G_KIT_WORDS: u32 = 12193;
    pub const G_ENTRIES: u32 = 12194;
    pub const G__slug: u32 = 12195;
    pub const G__names: u32 = 12196;
    pub const G__what: u32 = 12197;
}


/// A millilitre figure as a person would say it: 600 ml, then 1.2 litres.
pub fn _ml(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_litres = V::Undef;
    if rt::ge(&v_value, &V::Int(1000))? {
        v_litres = rt::method(&rt::method(&{ let mut s1 = String::new(); rt::push_format(&mut s1, &rt::div(&v_value, &V::Float(1000.0))?, &{ let mut s2 = String::new(); s2.push_str(".1f"); V::from(s2) })?; V::from(s1) }, "rstrip", &[rt::k(K + 0 /* 0 */).clone()], &[])?, "rstrip", &[rt::k(K + 1 /* . */).clone()], &[])?;
        return Ok({ let mut s3 = String::new(); rt::push_str(&mut s3, &v_litres); s3.push_str(" litres"); V::from(s3) });
    }
    return Ok({ let mut s4 = String::new(); rt::push_str(&mut s4, &v_value); s4.push_str(" ml"); V::from(s4) });
}
static SIG__ml: rt::Sig = rt::Sig { name: "_ml", params: &["value"], positional: 1, vararg: false, kwarg: false };

/// (count, "cups" or "people") from the line itself, or (0, "cups").
pub fn _cups_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_said = V::Undef;
    let mut v_count = V::Undef;
    let mut v_unit = V::Undef;
    v_match = rt::method(&rt::g(n::G__CUPS_SAID), "search", &[rt::lower(&{ let o5 = v_text.clone(); if rt::truthy(&o5) { o5 } else { rt::k(K + 2 /*  */).clone() } })?], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(rt::k(K + 3).clone());
    }
    v_said = rt::method(&v_match, "group", &[V::Int(1)], &[])?;
    let r6: Result<(), rt::Exc> = 't6: {
        v_count = rt::tr!('t6, rt::b(B::int, &[v_said.clone()], &[]));
        Ok(())
    };
    if let Err(e6) = r6 {
        if e6.is(&[rt::Kind::ValueError]) {
            v_count = rt::method(&rt::g(n::G__COUNT_WORDS), "get", &[v_said.clone(), V::Int(0)], &[])?;
        } else
        {
        return Err(e6);
        }
    }
    v_unit = if rt::truthy(&rt::method(&rt::method(&v_match, "group", &[V::Int(2)], &[])?, "startswith", &[rt::k(K + 4).clone()], &[])?) { rt::k(K + 5 /* people */).clone() } else { rt::k(K + 6 /* cups */).clone() };
    return Ok(V::tuple(vec![if rt::gt(&v_count, &V::Int(0))? { v_count.clone() } else { V::Int(0) }, v_unit.clone()]));
}
static SIG__cups_said: rt::Sig = rt::Sig { name: "_cups_said", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// How much water to boil, and how long it takes, from the line.
pub fn _tea_water(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_count = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_number = V::Undef;
    let mut v_said = V::Undef;
    let mut v_value = V::Undef;
    let mut v_amount = V::Undef;
    let mut v_what = V::Undef;
    let p7_0 = V::Int(0);
    let p7_1 = rt::k(K + 6 /* cups */).clone();
    v_count = p7_0;
    v_unit = p7_1;
    'l12: for x8 in rt::iter(&{ let o9 = rt::get(&{ let o11 = v_understood.clone(); if rt::truthy(&o11) { o11 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* numbers */))?; if rt::truthy(&o9) { o9 } else { V::list(vec![]) } })? {
        v_number = x8;
        if !rt::isa(&v_number, &[B::dict]) {
            continue 'l12;
        }
        v_said = rt::str(&{ let o13 = rt::get(&v_number, rt::k(K + 8 /* unit */))?; if rt::truthy(&o13) { o13 } else { rt::k(K + 2 /*  */).clone() } });
        let r14: Result<(), rt::Exc> = 't14: {
            v_value = rt::tr!('t14, rt::b(B::int, &[rt::tr!('t14, rt::get(&v_number, rt::k(K + 9 /* value */)))], &[]));
            Ok(())
        };
        if let Err(e14) = r14 {
            if e14.is(&[rt::Kind::TypeError, rt::Kind::ValueError]) {
                continue 'l12;
            } else
            {
            return Err(e14);
            }
        }
        if rt::lt(&v_value, &V::Int(1))? {
            continue 'l12;
        }
        if rt::contains(rt::k(K + 10), &v_said)? {
            let p15_0 = v_value.clone();
            let p15_1 = rt::k(K + 6 /* cups */).clone();
            v_count = p15_0;
            v_unit = p15_1;
            break 'l12;
        }
        if rt::contains(rt::k(K + 11), &v_said)? {
            let p16_0 = v_value.clone();
            let p16_1 = rt::k(K + 5 /* people */).clone();
            v_count = p16_0;
            v_unit = p16_1;
            break 'l12;
        }
    }
    if !rt::truthy(&v_count) {
        let w23 = self::_cups_said(&[rt::str(&{ let o20 = rt::get(&{ let o22 = v_understood.clone(); if rt::truthy(&o22) { o22 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 13 /* clean */))?; if rt::truthy(&o20) { o20 } else { { let o17 = rt::get(&{ let o19 = v_understood.clone(); if rt::truthy(&o19) { o19 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 12 /* text */))?; if rt::truthy(&o17) { o17 } else { rt::k(K + 2 /*  */).clone() } } } })])?;
        let u23 = rt::unpack(&w23, 2)?;
        v_count = u23[0].clone();
        v_unit = u23[1].clone();
    }
    v_said = rt::lower(&rt::str(&{ let o27 = rt::get(&{ let o29 = v_understood.clone(); if rt::truthy(&o29) { o29 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 13 /* clean */))?; if rt::truthy(&o27) { o27 } else { { let o24 = rt::get(&{ let o26 = v_understood.clone(); if rt::truthy(&o26) { o26 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 12 /* text */))?; if rt::truthy(&o24) { o24 } else { rt::k(K + 2 /*  */).clone() } } } }))?;
    if (!rt::truthy(&v_count) && rt::truthy(&rt::method(&rt::g(n::G__FULL_KETTLE_ASK), "search", &[v_said.clone()], &[])?)) {
        return Ok(rt::g(n::G__FULL_KETTLE));
    }
    if !rt::truthy(&v_count) {
        return Ok(rt::k(K + 14).clone());
    }
    v_amount = self::_ml(&[rt::mul(&v_count, &rt::g(n::G_ML_PER_MUG))?])?;
    if rt::eq_str(&v_unit, "people") {
        v_what = { let mut s30 = String::new(); rt::push_str(&mut s30, &v_count); s30.push_str(" people, a mug each"); V::from(s30) };
    } else {
        if rt::eq(&v_count, &V::Int(1)) {
            v_what = rt::k(K + 15 /* one cup */).clone();
        } else {
            v_what = { let mut s31 = String::new(); rt::push_str(&mut s31, &v_count); s31.push_str(" cups"); V::from(s31) };
        }
    }
    return Ok({ let mut s32 = String::new(); s32.push_str("About "); rt::push_str(&mut s32, &v_amount); s32.push_str(" for "); rt::push_str(&mut s32, &v_what); s32.push_str(", since a mug holds roughly 300 ml and a splash more covers the element. Boiling only what you drink is the cheapest habit in the kitchen."); V::from(s32) });
}
static SIG__tea_water: rt::Sig = rt::Sig { name: "_tea_water", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The soak, said for the thing that burnt on.
///
/// A tin, a mould and a springform are scoured at their peril, so the answer says why not. A
/// tray or a shelf is flat and takes a scourer, and it lies in the sink instead of being filled;
/// the shelf is the one that may not fit, and what stops it coming back is foil under the tin
/// rather than baking paper inside it.
pub fn _burnt_tin(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    let mut v_baked = V::Undef;
    v_said = crate::knowledge::cooking::_words_and_text(&[v_reading.clone()])?;
    v_words = rt::b(B::set, &[], &[])?;
    'l37: for x33 in rt::iter(&{ let o34 = rt::get(&{ let o36 = v_reading.clone(); if rt::truthy(&o36) { o36 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 17 /* words */))?; if rt::truthy(&o34) { o34 } else { rt::k(K + 16).clone() } })? {
        v_word = x33;
        if rt::isa(&v_word, &[B::str]) {
            let _ = rt::method(&v_words, "add", &[rt::lower(&v_word)?], &[])?;
        }
    }
    v_baked = rt::method(&rt::g(n::G__BLANK_STUFF), "sub", &[rt::k(K + 18 /*   */).clone(), rt::method(&rt::g(n::G__VESSEL_PHRASES), "sub", &[rt::k(K + 18 /*   */).clone(), v_said.clone()], &[])?], &[])?;
    if (rt::truthy(&crate::knowledge::cooking::_says(&[v_baked.clone(), rt::g(n::G__FOOD)])?) && !rt::truthy(&crate::knowledge::cooking::_says(&[v_said.clone(), rt::add(&rt::g(n::G__PAN_CLEAN), rt::k(K + 19))?])?)) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    if rt::meets(&v_words, &rt::const_set(rt::k(K + 20), true))? {
        return Ok(rt::k(K + 21).clone());
    }
    if rt::meets(&v_words, &rt::const_set(rt::k(K + 22), true))? {
        return Ok(rt::k(K + 23).clone());
    }
    if rt::meets(&v_words, &rt::const_set(rt::k(K + 24), true))? {
        return Ok(rt::k(K + 25).clone());
    }
    return Ok(rt::k(K + 26).clone());
}
static SIG__burnt_tin: rt::Sig = rt::Sig { name: "_burnt_tin", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// The pan's answer for a pan line, and nothing for a line whose dish is what burnt.
pub fn _burnt_pan(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::join(rt::k(K + 18 /*   */), { let mut l38: Vec<V> = Vec::new();
    for x39 in rt::iter(rt::k(K + 27))? {
    let v_key = x39;
    l38.push(rt::str(&{ let o40 = rt::get(&{ let o42 = v_understood.clone(); if rt::truthy(&o42) { o42 } else { V::dict(rt::Dict::default()) } }, &v_key)?; if rt::truthy(&o40) { o40 } else { rt::k(K + 2 /*  */).clone() } }));
    }
l38 })?)?;
    if rt::truthy(&crate::knowledge::cooking::_says(&[v_said.clone(), rt::g(n::G__BURNT_EATING_SAFETY)])?) {
        return Ok(rt::g(n::G__BURNT_EATING_REPLY));
    }
    if (rt::truthy(&crate::knowledge::cooking::_says(&[v_said.clone(), rt::g(n::G__NOT_A_PAN)])?) && !rt::truthy(&crate::knowledge::cooking::_says(&[v_said.clone(), rt::g(n::G__A_PAN)])?)) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    if (rt::truthy(&crate::knowledge::cooking::_says(&[v_said.clone(), rt::g(n::G__PAN_STUCK)])?) && !rt::truthy(&crate::knowledge::cooking::_says(&[v_said.clone(), rt::g(n::G__PAN_BURNT)])?) && !rt::truthy(&crate::knowledge::cooking::_says(&[v_said.clone(), rt::g(n::G__PAN_SOMETHING)])?)) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    if rt::truthy(&crate::knowledge::cooking::_says(&[v_said.clone(), rt::g(n::G__PAN_CLEAN)])?) {
        return Ok(rt::g(n::G__BURNT_PAN_REPLY));
    }
    if rt::truthy(&crate::knowledge::cooking::_says(&[v_said.clone(), rt::g(n::G__PAN_DISH)])?) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    return Ok(rt::g(n::G__BURNT_PAN_REPLY));
}
static SIG__burnt_pan: rt::Sig = rt::Sig { name: "_burnt_pan", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A cracked, warped or worn-out piece of kitchen kit: whether it can be used, fixed or binned.
///
/// The answer follows the material, because that is what decides it: glass and ceramic cannot be
/// used with a crack in them, a wooden board can be sanded unless the split goes through, and a
/// warped pan is only a problem on a hob that needs a flat base.
pub fn _kit_damaged(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_has = V::Undef;
    v_understood = { let o44 = v_understood.clone(); if rt::truthy(&o44) { o44 } else { V::dict(rt::Dict::default()) } };
    v_text = rt::add(&rt::add(rt::k(K + 18 /*   */), &rt::join(rt::k(K + 18 /*   */), { let mut l45: Vec<V> = Vec::new();
    for x46 in rt::iter(rt::k(K + 28))? {
    let v_key = x46;
    l45.push(rt::lower(&rt::str(&{ let o47 = rt::get(&v_understood, &v_key)?; if rt::truthy(&o47) { o47 } else { rt::k(K + 2 /*  */).clone() } }))?);
    }
l45 })?)?, rt::k(K + 18 /*   */))?;
    v_has = { static SIG: rt::Sig = rt::Sig { name: "has", params: &[], positional: 0, vararg: true, kwarg: false }; let defaults = vec![]; let v_text = v_text.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_phrases = a[0].clone();
    return Ok(V::Bool({ let mut r48 = false;
    'g48: for x49 in rt::iter(&v_phrases)? {
    let v_phrase = x49;
    if rt::contains(&v_text, &rt::rem(rt::k(K + 29 /*  %s */), &v_phrase)?)? { r48 = true; break 'g48; }
    }
r48 }));
}) };
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 30 /* microwave plate */).clone(), rt::k(K + 31 /* turntable */).clone(), rt::k(K + 32 /* glass plate */).clone(), rt::k(K + 33 /* plate in the microwave */).clone()], &[])?) {
        return Ok(rt::k(K + 34).clone());
    }
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 35 /* jug */).clone(), rt::k(K + 36 /* blender */).clone(), rt::k(K + 37 /* carafe */).clone(), rt::k(K + 38 /* glass lid */).clone(), rt::k(K + 39 /* lid */).clone()], &[])?) {
        return Ok(rt::k(K + 40).clone());
    }
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 41 /* board */).clone(), rt::k(K + 42 /* chopping board */).clone(), rt::k(K + 43 /* cutting board */).clone(), rt::k(K + 44 /* wooden board */).clone()], &[])?) {
        return Ok(rt::k(K + 45).clone());
    }
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 46 /* enamel */).clone(), rt::k(K + 47 /* enamelled */).clone(), rt::k(K + 48 /* chipped */).clone(), rt::k(K + 49 /* chipping */).clone()], &[])?) {
        return Ok(rt::k(K + 50).clone());
    }
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 51 /* coating */).clone(), rt::k(K + 52 /* non stick */).clone(), rt::k(K + 53 /* non-stick */).clone(), rt::k(K + 54 /* teflon */).clone(), rt::k(K + 55 /* flaking */).clone(), rt::k(K + 56 /* peeling */).clone()], &[])?) {
        return Ok(rt::k(K + 57).clone());
    }
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 58 /* warped */).clone(), rt::k(K + 59 /* warping */).clone(), rt::k(K + 60 /* buckled */).clone(), rt::k(K + 61 /* buckling */).clone(), rt::k(K + 62 /* dented */).clone(), rt::k(K + 63 /* bent */).clone(), rt::k(K + 64 /* wobbles */).clone(), rt::k(K + 65 /* wobbling */).clone(), rt::k(K + 66 /* rocks */).clone(), rt::k(K + 67 /* rocking */).clone(), rt::k(K + 68 /* spins */).clone(), rt::k(K + 69 /* doesnt sit flat */).clone(), rt::k(K + 70 /* doesn't sit flat */).clone(), rt::k(K + 71 /* wont sit flat */).clone(), rt::k(K + 72 /* won't sit flat */).clone(), rt::k(K + 73 /* not flat */).clone(), rt::k(K + 74 /* bowed */).clone(), rt::k(K + 75 /* dished */).clone(), rt::k(K + 76 /* domed */).clone(), rt::k(K + 77 /* bulging */).clone(), rt::k(K + 78 /* bulged */).clone()], &[])?) {
        if rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 79 /* tin */).clone(), rt::k(K + 80 /* tins */).clone(), rt::k(K + 81 /* tray */).clone(), rt::k(K + 82 /* trays */).clone(), rt::k(K + 83 /* sheet */).clone(), rt::k(K + 84 /* springform */).clone(), rt::k(K + 85 /* mould */).clone(), rt::k(K + 86 /* muffin */).clone()], &[])?) {
            return Ok(rt::k(K + 87).clone());
        }
        return Ok(rt::k(K + 88).clone());
    }
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 89 /* kettle */).clone()], &[])?) {
        return Ok(rt::k(K + 90).clone());
    }
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 91 /* slow cooker */).clone(), rt::k(K + 92 /* casserole */).clone(), rt::k(K + 93 /* stoneware */).clone(), rt::k(K + 94 /* ceramic */).clone(), rt::k(K + 95 /* pot */).clone(), rt::k(K + 96 /* pots */).clone(), rt::k(K + 97 /* dish */).clone(), rt::k(K + 97 /* dish */).clone(), rt::k(K + 98 /* baking dish */).clone(), rt::k(K + 99 /* oven dish */).clone()], &[])?) {
        return Ok(rt::k(K + 100).clone());
    }
    return Ok(rt::k(K + 101).clone());
}
static SIG__kit_damaged: rt::Sig = rt::Sig { name: "_kit_damaged", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G__BURNT_EATING_REPLY, rt::import_from(crate::knowledge::cooking::ID, "_BURNT_EATING_REPLY")?);
    rt::gset(n::G__BURNT_ON_A_PAN, rt::import_from(crate::knowledge::cooking::ID, "_BURNT_ON_A_PAN")?);
    rt::gset(n::G__FOOD, rt::import_from(crate::knowledge::cooking::ID, "_FOOD")?);
    rt::gset(n::G__PAN_DISH, rt::import_from(crate::knowledge::cooking::ID, "_PAN_DISH")?);
    rt::gset(n::G__REMOVAL_FROM_A_PAN, rt::import_from(crate::knowledge::cooking::ID, "_REMOVAL_FROM_A_PAN")?);
    rt::gset(n::G__VESSEL_PHRASES, rt::import_from(crate::knowledge::cooking::ID, "_VESSEL_PHRASES")?);
    rt::gset(n::G__burnt_on_the_pan, rt::import_from(crate::knowledge::cooking::ID, "_burnt_on_the_pan")?);
    rt::gset(n::G__says, rt::import_from(crate::knowledge::cooking::ID, "_says")?);
    rt::gset(n::G__words_and_text, rt::import_from(crate::knowledge::cooking::ID, "_words_and_text")?);
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 102).clone());
    rt::gset(n::G_ML_PER_MUG, V::Int(300));
    rt::gset(n::G__POT_SPLASH, V::Int(100));
    rt::gset(n::G__ml, rt::def(&SIG__ml, vec![], self::_ml));
    rt::gset(n::G__COUNT_WORDS, rt::k(K + 103).clone());
    rt::gset(n::G__CUPS_SAID, rt::pattern(rt::k(K + 104), &V::Int(0))?);
    rt::gset(n::G__cups_said, rt::def(&SIG__cups_said, vec![], self::_cups_said));
    rt::gset(n::G__FULL_KETTLE_ASK, rt::pattern(rt::k(K + 105), &V::Int(0))?);
    rt::gset(n::G__FULL_KETTLE, rt::k(K + 106).clone());
    rt::gset(n::G__tea_water, rt::def(&SIG__tea_water, vec![], self::_tea_water));
    rt::gset(n::G__BLANK_STUFF, rt::pattern(rt::k(K + 107), &V::Int(0))?);
    rt::gset(n::G__burnt_tin, rt::def(&SIG__burnt_tin, vec![], self::_burnt_tin));
    rt::gset(n::G__BURNT_PAN_REPLY, rt::k(K + 108).clone());
    rt::gset(n::G__PAN_CLEAN, rt::add(rt::k(K + 109), &rt::g_checked(n::G__REMOVAL_FROM_A_PAN, "_REMOVAL_FROM_A_PAN")?)?);
    rt::gset(n::G__NOT_A_PAN, rt::k(K + 110).clone());
    rt::gset(n::G__A_PAN, rt::k(K + 111).clone());
    rt::gset(n::G__PAN_STUCK, rt::k(K + 112).clone());
    rt::gset(n::G__PAN_SOMETHING, rt::k(K + 113).clone());
    rt::gset(n::G__PAN_BURNT, rt::add(rt::k(K + 114), &rt::g_checked(n::G__PAN_CLEAN, "_PAN_CLEAN")?)?);
    rt::gset(n::G__BURNT_EATING_SAFETY, rt::k(K + 115).clone());
    rt::gset(n::G__burnt_pan, rt::def(&SIG__burnt_pan, vec![], self::_burnt_pan));
    rt::gset(n::G__KIT_DAMAGE, rt::k(K + 116).clone());
    rt::gset(n::G__KIT_THING, rt::k(K + 117).clone());
    rt::gset(n::G__kit_damaged, rt::def(&SIG__kit_damaged, vec![], self::_kit_damaged));
    rt::gset(n::G_WHAT_IS_ASK, rt::k(K + 118).clone());
    rt::gset(n::G_NOT_A_WHAT_IS, rt::k(K + 119).clone());
    rt::gset(n::G_KIT_WORDS, rt::k(K + 120).clone());
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 121 /* tea-water */).clone(), rt::k(K + 122).clone(), rt::g(n::G__tea_water), rt::k(K + 123).clone(), V::Int(1), rt::k(K + 124).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 125 /* burnt-tin */).clone(), rt::k(K + 126).clone(), rt::g(n::G__burnt_tin), rt::k(K + 127).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 128 /* burnt-pan */).clone(), rt::k(K + 129).clone(), rt::g(n::G__burnt_pan), rt::k(K + 130).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 131 /* kit-damaged */).clone(), V::tuple(vec![rt::g_checked(n::G__KIT_DAMAGE, "_KIT_DAMAGE")?, rt::g_checked(n::G__KIT_THING, "_KIT_THING")?]), rt::g(n::G__kit_damaged), rt::k(K + 132).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    'l54: for x50 in { let mut l51: Vec<V> = Vec::new();
    for x52 in rt::iter(&rt::g_checked(n::G_KIT_WORDS, "KIT_WORDS")?)? {
    let u53 = rt::unpack(&x52, 2)?;
    let v_name = u53[0].clone();
    let v_what = u53[1].clone();
    l51.push(V::tuple(vec![rt::method(&rt::index(&v_name, &V::Int(0))?, "replace", &[rt::k(K + 18 /*   */).clone(), rt::k(K + 133 /* - */).clone()], &[])?, v_name.clone(), v_what.clone()]));
    }
l51 }.into_iter() {
        let w55 = x50;
        let u55 = rt::unpack(&w55, 3)?;
        rt::gset(n::G__slug, u55[0].clone());
        rt::gset(n::G__names, u55[1].clone());
        rt::gset(n::G__what, u55[2].clone());
        let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::add(rt::k(K + 134 /* kit-what-is- */), &rt::g_checked(n::G__slug, "_slug")?)?, V::tuple(vec![rt::g_checked(n::G__names, "_names")?, rt::g_checked(n::G_WHAT_IS_ASK, "WHAT_IS_ASK")?]), rt::g_checked(n::G__what, "_what")?, rt::g_checked(n::G_NOT_A_WHAT_IS, "NOT_A_WHAT_IS")?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    }
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
