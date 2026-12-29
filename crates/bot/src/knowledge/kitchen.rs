//! Generated from `bot/knowledge/kitchen.py` by tools/py2rs.py.
//!
//! Kitchen faults that come back as a mirror of what the person said, or as another food's answer.
//!
//! "Got it - your marmalade is cloudy" is not an answer, and three of these lines get one that is
//! about a different thing: "my pickle is fizzy, is that ok" was told how long an opened jar keeps,
//! and "my haricot beans are still hard" was told to pull the string down the seam of runners, which
//! is advice about a green bean. Each fault has a cause worth knowing, so each one gets the cause and
//! the fix rather than a set of steps.
//!
//! Nothing here is a keeping, cooking or storing question: `avoid` sends those back to the entries
//! that already answer them, and a line this module does not recognise passes, so another entry keeps
//! its turn. A smoking pan, a shrunk pastry and a lumpy custard already have their answers, and their
//! words are not keys here.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 207;
const K: u32 = 33630;

/// Where this module keeps its names.
pub mod n {
    pub const G_entry: u32 = 17477;
    pub const G_ANSWERS: u32 = 17478;
    pub const G__KITCHEN_THING: u32 = 17479;
    pub const G__KITCHEN_FAULT: u32 = 17480;
    pub const G__kitchen_fault: u32 = 17481;
    pub const G_ENTRIES: u32 = 17482;
}


/// Three kitchen faults, each with its own cause.
///
/// The jam is scum, the pickle is three answers in one jar - mould, a flat white film and a
/// fizz - and the pulses are about how old they are.
pub fn _kitchen_fault(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_said = V::Undef;
    let mut v_has = V::Undef;
    let mut v_says = V::Undef;
    v_words = V::list({ let mut l1: Vec<V> = Vec::new();
    for x2 in rt::iter(&{ let o3 = rt::get(&v_understood, rt::k(K + 0 /* words */))?; if rt::truthy(&o3) { o3 } else { V::list(vec![]) } })? {
    let v_word = x2;
    l1.push(rt::lower(&rt::str(&v_word))?);
    }
l1 });
    v_said = rt::method(rt::k(K + 1 /*   */), "join", &[v_words.clone()], &[])?;
    v_has = { static SIG: rt::Sig = rt::Sig { name: "has", params: &[], positional: 0, vararg: true, kwarg: false }; let defaults = vec![]; let v_words = v_words.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_wanted = a[0].clone();
    return Ok(V::Bool({ let mut r4 = false;
    'g4: for x5 in rt::iter(&v_words)? {
    let v_word = x5;
    for x6 in rt::iter(&v_wanted)? {
    let v_want = x6;
    if (rt::eq(&v_word, &v_want) || rt::truthy(&rt::method(&v_word, "startswith", &[v_want.clone()], &[])?)) { r4 = true; break 'g4; }
    }
    }
r4 }));
}) };
    v_says = { static SIG: rt::Sig = rt::Sig { name: "says", params: &[], positional: 0, vararg: true, kwarg: false }; let defaults = vec![]; let v_said = v_said.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_phrases = a[0].clone();
    return Ok(V::Bool({ let mut r7 = false;
    'g7: for x8 in rt::iter(&v_phrases)? {
    let v_phrase = x8;
    if rt::contains(&v_said, &v_phrase)? { r7 = true; break 'g7; }
    }
r7 }));
}) };
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 2 /* jam */).clone(), rt::k(K + 3 /* marmalade */).clone(), rt::k(K + 4 /* chutney */).clone()], &[])?) {
        if (rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 5 /* cloudy */).clone()], &[])?) || rt::truthy(&rt::call(&v_says.clone(), &[rt::k(K + 6 /* is cloudy */).clone(), rt::k(K + 7 /* looks cloudy */).clone(), rt::k(K + 8 /* went cloudy */).clone()], &[])?)) {
            return Ok(rt::k(K + 9).clone());
        }
    }
    if (rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 10 /* pickle */).clone(), rt::k(K + 11 /* pickles */).clone(), rt::k(K + 4 /* chutney */).clone()], &[])?) || rt::truthy(&rt::call(&v_says.clone(), &[rt::k(K + 12 /* white stuff */).clone(), rt::k(K + 13 /* white bits */).clone(), rt::k(K + 14 /* white film */).clone()], &[])?)) {
        if (rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 15 /* fizzy */).clone(), rt::k(K + 16 /* bubbling */).clone(), rt::k(K + 17 /* bubbles */).clone()], &[])?) || rt::truthy(&rt::call(&v_says.clone(), &[rt::k(K + 18 /* is fizzy */).clone(), rt::k(K + 19 /* went fizzy */).clone(), rt::k(K + 16 /* bubbling */).clone()], &[])?)) {
            return Ok(rt::k(K + 20).clone());
        }
        if (rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 12 /* white stuff */).clone(), rt::k(K + 13 /* white bits */).clone(), rt::k(K + 21 /* white specks */).clone(), rt::k(K + 22 /* bloom */).clone()], &[])?) || rt::truthy(&rt::call(&v_says.clone(), &[rt::k(K + 12 /* white stuff */).clone(), rt::k(K + 13 /* white bits */).clone(), rt::k(K + 21 /* white specks */).clone(), rt::k(K + 14 /* white film */).clone(), rt::k(K + 23 /* white bloom */).clone(), rt::k(K + 24 /* cloudy brine */).clone()], &[])?)) {
            return Ok(rt::k(K + 25).clone());
        }
        if (rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 26 /* mouldy */).clone(), rt::k(K + 27 /* mould */).clone(), rt::k(K + 28 /* moldy */).clone(), rt::k(K + 29 /* mold */).clone(), rt::k(K + 30 /* furry */).clone(), rt::k(K + 31 /* fuzz */).clone(), rt::k(K + 32 /* green */).clone(), rt::k(K + 33 /* blue */).clone(), rt::k(K + 34 /* black */).clone(), rt::k(K + 35 /* hairy */).clone()], &[])?) || rt::truthy(&rt::call(&v_says.clone(), &[rt::k(K + 36 /* mould on */).clone(), rt::k(K + 26 /* mouldy */).clone(), rt::k(K + 37 /* gone mouldy */).clone(), rt::k(K + 38 /* went mouldy */).clone()], &[])?)) {
            return Ok(rt::k(K + 39).clone());
        }
    }
    if (rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 40 /* lentils */).clone(), rt::k(K + 41 /* lentil */).clone(), rt::k(K + 42 /* chickpeas */).clone(), rt::k(K + 43 /* chickpea */).clone(), rt::k(K + 44 /* beans */).clone(), rt::k(K + 45 /* haricot */).clone(), rt::k(K + 46 /* butter beans */).clone(), rt::k(K + 47 /* split peas */).clone()], &[])?) || rt::truthy(&rt::call(&v_says.clone(), &[rt::k(K + 47 /* split peas */).clone(), rt::k(K + 48 /* haricot beans */).clone(), rt::k(K + 46 /* butter beans */).clone(), rt::k(K + 49 /* cannellini */).clone()], &[])?)) {
        if (rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 50 /* still hard */).clone(), rt::k(K + 51 /* went hard */).clone(), rt::k(K + 52 /* stay hard */).clone(), rt::k(K + 53 /* stayed hard */).clone(), rt::k(K + 54 /* wont soften */).clone(), rt::k(K + 55 /* won't soften */).clone(), rt::k(K + 56 /* didnt soften */).clone(), rt::k(K + 57 /* didn't soften */).clone(), rt::k(K + 58 /* not softening */).clone(), rt::k(K + 59 /* rock hard */).clone(), rt::k(K + 60 /* too hard */).clone()], &[])?) || rt::truthy(&rt::call(&v_says.clone(), &[rt::k(K + 50 /* still hard */).clone(), rt::k(K + 54 /* wont soften */).clone(), rt::k(K + 55 /* won't soften */).clone(), rt::k(K + 52 /* stay hard */).clone()], &[])?)) {
            return Ok(rt::k(K + 61).clone());
        }
    }
    return Ok(V::None);
}
static SIG__kitchen_fault: rt::Sig = rt::Sig { name: "_kitchen_fault", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 62).clone());
    rt::gset(n::G__KITCHEN_THING, rt::k(K + 63).clone());
    rt::gset(n::G__KITCHEN_FAULT, rt::k(K + 64).clone());
    rt::gset(n::G__kitchen_fault, rt::def(&SIG__kitchen_fault, vec![], self::_kitchen_fault));
    rt::gset(n::G_ENTRIES, V::tuple(vec![crate::knowledge::lookup::entry(&[rt::k(K + 65 /* wash-produce */).clone(), rt::k(K + 66).clone(), rt::k(K + 67).clone(), rt::k(K + 68).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 69 /* kitchen-fault */).clone(), V::tuple(vec![rt::g_checked(n::G__KITCHEN_THING, "_KITCHEN_THING")?, rt::g_checked(n::G__KITCHEN_FAULT, "_KITCHEN_FAULT")?]), rt::g(n::G__kitchen_fault), rt::k(K + 70).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
