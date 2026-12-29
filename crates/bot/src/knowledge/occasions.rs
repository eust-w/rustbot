//! Generated from `bot/knowledge/occasions.py` by tools/py2rs.py.
//!
//! Occasions: what to take when the food is for someone else's do.
//!
//! A bring-a-dish question is not a cook-a-dinner question. "What can I bring to a picnic" names no
//! food and no meal, so nothing reached it and it got the shrug; "what can i make for a bake sale"
//! reached the ten-minute dinners; "what can i bring to a christening" reached what-to-wear; and
//! "what can i bring to a friends house for dinner" reached the friend who still owes you money. The
//! occasion is what the ask is about, so the occasion is the key and the hint is what travels, what
//! can sit out and what to leave at home.
//!
//! A line that mentions an occasion without asking what to bring or make is not this entry's line:
//! "i always take a bottle to a picnic" is a statement, and "what should i take to a job interview"
//! is not food, so both are left to whatever answers them now.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 232;
const K: u32 = 40155;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 19557;
    pub const G_crosses_a_border: u32 = 19558;
    pub const G_entry: u32 = 19559;
    pub const G_ANSWERS: u32 = 19560;
    pub const G_BRING_WORDS: u32 = 19561;
    pub const G_BRING_ASKS: u32 = 19562;
    pub const G_BRING_DISH: u32 = 19563;
    pub const G_BRING_HOST_NAMES: u32 = 19564;
    pub const G_BRING_CARRY_WORDS: u32 = 19565;
    pub const G_BRING_GUESTS: u32 = 19566;
    pub const G__TRIP: u32 = 19567;
    pub const G_BRING_NOT_FOOD: u32 = 19568;
    pub const G__NOT_A_DISH: u32 = 19569;
    pub const G__HOST_OWN: u32 = 19570;
    pub const G__MAKE_ASKS: u32 = 19571;
    pub const G__COOKING_ASKS: u32 = 19572;
    pub const G__SPREAD_WORDS: u32 = 19573;
    pub const G__same: u32 = 19574;
    pub const G__words_of: u32 = 19575;
    pub const G_what_to_bring: u32 = 19576;
    pub const G_GENERIC_FOOD: u32 = 19577;
    pub const G__NOT_A_DISH_TO_CARRY: u32 = 19578;
    pub const G__ANY_DISH: u32 = 19579;
    pub const G_OCCASION_NAMES: u32 = 19580;
    pub const G_ENTRIES: u32 = 19581;
}


/// One word equals another, allowing a plural: "picnics" is "picnic".
pub fn _same(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_wanted = a[1].clone();
    v_word = rt::method(&rt::lower(&rt::str(&v_word))?, "strip", &[rt::k(K + 0 /* ' */).clone()], &[])?;
    v_wanted = rt::lower(&rt::str(&v_wanted))?;
    if rt::eq(&v_word, &v_wanted) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::contains(&V::tuple(vec![rt::add(&v_wanted, rt::k(K + 1 /* s */))?, rt::add(&v_wanted, rt::k(K + 2 /* es */))?]), &v_word)? || rt::contains(&V::tuple(vec![rt::add(&v_word, rt::k(K + 1 /* s */))?, rt::add(&v_word, rt::k(K + 2 /* es */))?]), &v_wanted)?)));
}
static SIG__same: rt::Sig = rt::Sig { name: "_same", params: &["word", "wanted"], positional: 2, vararg: false, kwarg: false };

pub fn _words_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_clean = V::Undef;
    v_said = { let o1 = rt::get(&v_understood, rt::k(K + 3 /* words */))?; if rt::truthy(&o1) { o1 } else { V::list(vec![]) } };
    if !rt::isa(&v_said, &[B::list]) {
        v_said = rt::split(&rt::str(&v_said))?;
    }
    v_clean = rt::str(&{ let o2 = rt::get(&v_understood, rt::k(K + 5 /* clean */))?; if rt::truthy(&o2) { o2 } else { rt::k(K + 4 /*  */).clone() } });
    return Ok(rt::b(B::re_findall, &[rt::k(K + 6 /* [a-z0-9']+ */).clone(), rt::add(&rt::add(&rt::join(rt::k(K + 7 /*   */), { let mut l3: Vec<V> = Vec::new();
    for x4 in rt::iter(&v_said)? {
    let v_word = x4;
    l3.push(rt::lower(&rt::str(&v_word))?);
    }
l3 })?, rt::k(K + 7 /*   */))?, &rt::lower(&v_clean)?)?], &[])?);
}
static SIG__words_of: rt::Sig = rt::Sig { name: "_words_of", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The occasion the line names decides what travels.
pub fn what_to_bring(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_words = V::Undef;
    let mut v_carry = V::Undef;
    let mut v_asker = V::Undef;
    let mut v_names = V::Undef;
    let mut v_hint = V::Undef;
    let mut v_name = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_start = V::Undef;
    v_clean = rt::lower(&rt::str(&{ let o5 = rt::get(&v_understood, rt::k(K + 5 /* clean */))?; if rt::truthy(&o5) { o5 } else { rt::k(K + 4 /*  */).clone() } }))?;
    if { let mut r6 = false;
    'g6: for x7 in rt::iter(&rt::g(n::G__NOT_A_DISH))? {
    let v_phrase = x7;
    if rt::contains(&v_clean, &v_phrase)? { r6 = true; break 'g6; }
    }
r6 } {
        return Ok(V::None);
    }
    v_words = self::_words_of(&[v_understood.clone()])?;
    if { let mut r8 = false;
    'g8: for x9 in rt::iter(&rt::g(n::G__HOST_OWN))? {
    let v_phrase = x9;
    if rt::contains(&v_clean, &v_phrase)? { r8 = true; break 'g8; }
    }
r8 } {
        return Ok(V::None);
    }
    if ({ let mut r10 = false;
    'g10: for x11 in rt::iter(&rt::g(n::G__MAKE_ASKS))? {
    let v_phrase = x11;
    if rt::contains(&v_clean, &v_phrase)? { r10 = true; break 'g10; }
    }
r10 } && { let mut r12 = false;
    'g12: for x13 in rt::iter(&rt::g(n::G__SPREAD_WORDS))? {
    let v_phrase = x13;
    if rt::contains(&rt::split(&v_clean)?, &v_phrase)? { r12 = true; break 'g12; }
    }
r12 } && !{ let mut r14 = false;
    'g14: for x15 in rt::iter(&v_words)? {
    let v_word = x15;
    for x16 in rt::iter(rt::k(K + 8))? {
    let v_carry_word = x16;
    if rt::truthy(&self::_same(&[v_word.clone(), v_carry_word.clone()])?) { r14 = true; break 'g14; }
    }
    }
r14 }) {
        return Ok(V::None);
    }
    v_carry = V::Bool({ let mut r17 = false;
    'g17: for x18 in rt::iter(&v_words)? {
    let v_word = x18;
    for x19 in rt::iter(&rt::g(n::G_BRING_CARRY_WORDS))? {
    let v_carry_word = x19;
    if rt::truthy(&self::_same(&[v_word.clone(), v_carry_word.clone()])?) { r17 = true; break 'g17; }
    }
    }
r17 });
    if rt::eq_str(&rt::str(&{ let o20 = rt::get(&v_understood, rt::k(K + 10 /* wants */))?; if rt::truthy(&o20) { o20 } else { rt::k(K + 4 /*  */).clone() } }), "place") {
        return Ok(V::None);
    }
    v_asker = V::Bool({ let mut r21 = false;
    'g21: for x22 in rt::iter(&rt::g(n::G_BRING_ASKS))? {
    let v_phrase = x22;
    if rt::contains(&v_clean, &v_phrase)? { r21 = true; break 'g21; }
    }
r21 });
    if ({ let mut r23 = false;
    'g23: for x24 in rt::iter(&rt::g(n::G__COOKING_ASKS))? {
    let v_phrase = x24;
    if rt::contains(&v_clean, &v_phrase)? { r23 = true; break 'g23; }
    }
r23 } && !rt::truthy(&v_carry)) {
        return Ok(V::None);
    }
    'l26: for x25 in rt::iter(&rt::g(n::G_BRING_DISH))? {
        let w27 = x25;
        let u27 = rt::unpack(&w27, 2)?;
        v_names = u27[0].clone();
        v_hint = u27[1].clone();
        'l29: for x28 in rt::iter(&v_names)? {
            v_name = x28;
            if (rt::contains(&rt::g(n::G_BRING_HOST_NAMES), &v_name)? && !rt::truthy(&v_carry)) {
                continue 'l29;
            }
            v_parts = rt::split(&v_name)?;
            'l31: for x30 in rt::iter(&rt::b(B::range, &[rt::add(&rt::sub(&V::int(rt::len(&v_words)?), &V::int(rt::len(&v_parts)?))?, &V::Int(1))?], &[])?)? {
                v_start = x30;
                if { let mut r32 = true;
                'g32: for x33 in rt::iter(&rt::b(B::range, &[V::int(rt::len(&v_parts)?)], &[])?)? {
                let v_offset = x33;
                if !rt::truthy(&self::_same(&[rt::index(&v_words, &rt::add(&v_start, &v_offset)?)?, rt::index(&v_parts, &v_offset)?])?) { r32 = false; break 'g32; }
                }
r32 } {
                    return Ok(v_hint.clone());
                }
            }
        }
    }
    if (rt::truthy(&v_asker) && !rt::truthy(&crate::knowledge::geography::crosses_a_border(&[v_clean.clone()])?) && !{ let mut r34 = false;
    'g34: for x35 in rt::iter(&rt::add(&rt::g(n::G__NOT_A_DISH_TO_CARRY), &rt::g(n::G__TRIP))?)? {
    let v_phrase = x35;
    if rt::contains(&v_clean, &v_phrase)? { r34 = true; break 'g34; }
    }
r34 }) {
        if { let mut r36 = false;
        'g36: for x37 in rt::iter(&v_words)? {
        let v_word = x37;
        for x38 in rt::iter(&rt::g(n::G_GENERIC_FOOD))? {
        let v_food = x38;
        if rt::truthy(&self::_same(&[v_word.clone(), v_food.clone()])?) { r36 = true; break 'g36; }
        }
        }
r36 } {
            return Ok(rt::g(n::G__ANY_DISH));
        }
    }
    return Ok(V::None);
}
static SIG_what_to_bring: rt::Sig = rt::Sig { name: "what_to_bring", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_crosses_a_border, rt::import_from(crate::knowledge::geography::ID, "crosses_a_border")?);
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 11).clone());
    rt::gset(n::G_BRING_WORDS, rt::k(K + 12).clone());
    rt::gset(n::G_BRING_ASKS, rt::k(K + 13).clone());
    rt::gset(n::G_BRING_DISH, rt::k(K + 14).clone());
    rt::gset(n::G_BRING_HOST_NAMES, rt::k(K + 15).clone());
    rt::gset(n::G_BRING_CARRY_WORDS, rt::k(K + 16).clone());
    rt::gset(n::G_BRING_GUESTS, rt::k(K + 17).clone());
    rt::gset(n::G__TRIP, rt::k(K + 18).clone());
    rt::gset(n::G_BRING_NOT_FOOD, rt::add(&rt::add(rt::k(K + 19), &rt::g_checked(n::G_BRING_GUESTS, "BRING_GUESTS")?)?, &rt::g_checked(n::G__TRIP, "_TRIP")?)?);
    rt::gset(n::G__NOT_A_DISH, rt::k(K + 20).clone());
    rt::gset(n::G__HOST_OWN, rt::k(K + 21).clone());
    rt::gset(n::G__MAKE_ASKS, rt::k(K + 22).clone());
    rt::gset(n::G__COOKING_ASKS, rt::add(&rt::g_checked(n::G__MAKE_ASKS, "_MAKE_ASKS")?, rt::k(K + 23))?);
    rt::gset(n::G__SPREAD_WORDS, rt::k(K + 24).clone());
    rt::gset(n::G__same, rt::def(&SIG__same, vec![], self::_same));
    rt::gset(n::G__words_of, rt::def(&SIG__words_of, vec![], self::_words_of));
    rt::gset(n::G_what_to_bring, rt::def(&SIG_what_to_bring, vec![], self::what_to_bring));
    rt::gset(n::G_GENERIC_FOOD, rt::k(K + 25).clone());
    rt::gset(n::G__NOT_A_DISH_TO_CARRY, rt::k(K + 26).clone());
    rt::gset(n::G__ANY_DISH, rt::k(K + 27).clone());
    rt::gset(n::G_OCCASION_NAMES, rt::add(&V::tuple({ let mut l39: Vec<V> = Vec::new();
    for x40 in rt::iter(&rt::g_checked(n::G_BRING_DISH, "BRING_DISH")?)? {
    let u41 = rt::unpack(&x40, 2)?;
    let v_names = u41[0].clone();
    let v__hint = u41[1].clone();
    for x42 in rt::iter(&v_names)? {
    let v_name = x42;
    l39.push(v_name.clone());
    }
    }
l39 }), &rt::g_checked(n::G_GENERIC_FOOD, "GENERIC_FOOD")?)?);
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 28 /* bring-dish */).clone(), V::tuple(vec![rt::g_checked(n::G_BRING_WORDS, "BRING_WORDS")?, rt::g_checked(n::G_OCCASION_NAMES, "OCCASION_NAMES")?]), rt::g(n::G_what_to_bring), rt::g_checked(n::G_BRING_NOT_FOOD, "BRING_NOT_FOOD")?, V::Int(1), rt::g_checked(n::G_BRING_ASKS, "BRING_ASKS")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
