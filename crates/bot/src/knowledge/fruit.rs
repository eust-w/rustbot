//! Generated from `bot/knowledge/fruit.py` by tools/py2rs.py.
//!
//! Fruit: getting one out of its skin, one method per fruit.
//!
//! The answers lane owns this domain. Getting the flesh out of a kiwi, the seeds out of a
//! pomegranate and the stone out of a peach are three different jobs, so the entries are keyed by
//! the fruit the line names rather than by the verb: "how do i deseed a pomegranate", "how do i cut a
//! pomegranate" and "how do i get the seeds out of a pomegranate" are one question.
//!
//! Why its own domain: these are neither dishes nor cooking methods, and on main they had no home at
//! all. Nine of them were shrugs, and the two that found an entry found the wrong one - "how do i cut
//! a pineapple" got the pineapple-on-pizza opinion and "how do i cut an avocado" got the
//! keeping-a-cut-avocado card. cuisine's table is already at the size ceiling, so this is a file of
//! its own rather than another append there.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 184;
const K: u32 = 26239;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 15698;
    pub const G_entry: u32 = 15699;
    pub const G_ANSWERS: u32 = 15700;
    pub const G_FRUIT_METHODS: u32 = 15701;
    pub const G_JUICE_WORDS: u32 = 15702;
    pub const G_JUICE_ASKS: u32 = 15703;
    pub const G_CITRUS: u32 = 15704;
    pub const G_JUICING: u32 = 15705;
    pub const G_PREP_WORDS: u32 = 15706;
    pub const G__said: u32 = 15707;
    pub const G__holds: u32 = 15708;
    pub const G__fruit_prep: u32 = 15709;
    pub const G_NEED_TO_PEEL: u32 = 15710;
    pub const G_SKIN_IN_A_DISH: u32 = 15711;
    pub const G__skin_reply: u32 = 15712;
    pub const G__bruise_reply: u32 = 15713;
    pub const G_PIPS_AND_STONES: u32 = 15714;
    pub const G_GROWN_FROM_A_PIP: u32 = 15715;
    pub const G_SHOP_SEED_VEG: u32 = 15716;
    pub const G_STONE_FRUIT_PIPS: u32 = 15717;
    pub const G_SEED_SOURCE: u32 = 15718;
    pub const G_PLANT_WORDS: u32 = 15719;
    pub const G_EAT_WORDS: u32 = 15720;
    pub const G_TENDER_FRUIT: u32 = 15721;
    pub const G_CITRUS_NAMES: u32 = 15722;
    pub const G__the_fruit: u32 = 15723;
    pub const G__growing_from_a_pip: u32 = 15724;
    pub const G_KERNEL_FRUIT: u32 = 15725;
    pub const G__a_pip_to_eat: u32 = 15726;
    pub const G_ENTRIES: u32 = 15727;
}


/// The line, with the punctuation taken out, so a word can be looked for on its own.
///
/// A substring is not a word: "plum" sits inside "plumber", "lime" inside "limestone" and "cherry"
/// inside "cherry red", and a plumber asking how to cut a pipe should not get a peach.
pub fn _said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o2 = rt::get(&v_understood, rt::k(K + 2 /* clean */))?; if rt::truthy(&o2) { o2 } else { { let o1 = rt::get(&v_understood, rt::k(K + 1 /* text */))?; if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    return Ok(rt::add(&rt::add(rt::k(K + 3 /*   */), &rt::b(B::re_sub, &[rt::k(K + 4 /* [^a-z0-9' ]+ */).clone(), rt::k(K + 3 /*   */).clone(), v_text.clone()], &[])?)?, rt::k(K + 3 /*   */))?);
}
static SIG__said: rt::Sig = rt::Sig { name: "_said", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _holds(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_word = a[1].clone();
    return Ok(V::Bool(rt::contains(&v_line, &rt::add(&rt::add(rt::k(K + 3 /*   */), &v_word)?, rt::k(K + 3 /*   */))?)?));
}
static SIG__holds: rt::Sig = rt::Sig { name: "_holds", params: &["line", "word"], positional: 2, vararg: false, kwarg: false };

/// The way to cut, peel, juice or stone the fruit the line names, one method per fruit.
///
/// A juicing line is not a knife line: the citrus rows have a way to get the juice out, and the
/// rest stand down, because "quarter it round the core" is not how a pineapple is juiced.
pub fn _fruit_prep(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_words = V::Undef;
    let mut v_method = V::Undef;
    v_line = self::_said(&[{ let o4 = v_understood.clone(); if rt::truthy(&o4) { o4 } else { V::dict(rt::Dict::default()) } }])?;
    if { let mut r5 = false;
    'g5: for x6 in rt::iter(&rt::g(n::G_JUICE_WORDS))? {
    let v_word = x6;
    if rt::truthy(&self::_holds(&[v_line.clone(), v_word.clone()])?) { r5 = true; break 'g5; }
    }
r5 } {
        if !{ let mut r7 = false;
        'g7: for x8 in rt::iter(&rt::g(n::G_JUICE_ASKS))? {
        let v_word = x8;
        if rt::truthy(&self::_holds(&[v_line.clone(), v_word.clone()])?) { r7 = true; break 'g7; }
        }
r7 } {
            return Ok(V::None);
        }
        return Ok(if { let mut r9 = false;
        'g9: for x10 in rt::iter(&rt::g(n::G_CITRUS))? {
        let v_word = x10;
        if rt::truthy(&self::_holds(&[v_line.clone(), v_word.clone()])?) { r9 = true; break 'g9; }
        }
r9 } { rt::g(n::G_JUICING) } else { V::None });
    }
    if !{ let mut r11 = false;
    'g11: for x12 in rt::iter(&rt::g(n::G_PREP_WORDS))? {
    let v_word = x12;
    if rt::truthy(&self::_holds(&[v_line.clone(), v_word.clone()])?) { r11 = true; break 'g11; }
    }
r11 } {
        return Ok(V::None);
    }
    'l14: for x13 in rt::iter(&rt::g(n::G_FRUIT_METHODS))? {
        let w15 = x13;
        let u15 = rt::unpack(&w15, 2)?;
        v_words = u15[0].clone();
        v_method = u15[1].clone();
        if { let mut r16 = false;
        'g16: for x17 in rt::iter(&v_words)? {
        let v_word = x17;
        if rt::truthy(&self::_holds(&[v_line.clone(), v_word.clone()])?) { r16 = true; break 'g16; }
        }
r16 } {
            return Ok(v_method.clone());
        }
    }
    return Ok(V::None);
}
static SIG__fruit_prep: rt::Sig = rt::Sig { name: "_fruit_prep", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The skin is food, and the answer names the fruit the line names.
///
/// A kiwi is the one people ask about and the one that needs the scrubbing, because of the fuzz
/// and because the skin holds more fibre and vitamin C than the flesh does. Peach, plum, apple,
/// pear and grape need only washing.
pub fn _skin_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_in_a_dish = V::Undef;
    let mut v_dish = V::Undef;
    let mut v_body = V::Undef;
    v_said = rt::lower(&{ let o19 = rt::get(&v_reading, rt::k(K + 2 /* clean */))?; if rt::truthy(&o19) { o19 } else { { let o18 = rt::get(&v_reading, rt::k(K + 1 /* text */))?; if rt::truthy(&o18) { o18 } else { rt::k(K + 0 /*  */).clone() } } } })?;
    v_lead = if rt::truthy(&rt::method(&rt::g(n::G_NEED_TO_PEEL), "search", &[v_said.clone()], &[])?) { rt::k(K + 5 /* No need to peel -  */).clone() } else { rt::k(K + 6 /* Yes -  */).clone() };
    v_in_a_dish = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_SKIN_IN_A_DISH), "search", &[v_said.clone()], &[])?));
    v_dish = if rt::truthy(&v_in_a_dish) { rt::k(K + 7).clone() } else { rt::k(K + 0 /*  */).clone() };
    if (rt::contains(&v_said, rt::k(K + 8 /* kiwi */))? || rt::contains(&v_said, rt::k(K + 9 /* kiwifruit */))?) {
        v_body = rt::k(K + 10).clone();
        if rt::truthy(&rt::method(&v_lead, "startswith", &[rt::k(K + 11 /* No need */).clone()], &[])?) {
            return Ok(rt::add(&v_lead, &v_body)?);
        }
        return Ok(rt::add(rt::k(K + 6 /* Yes -  */), &v_body)?);
    }
    if { let mut r20 = false;
    'g20: for x21 in rt::iter(rt::k(K + 12))? {
    let v_word = x21;
    if rt::contains(&v_said, &v_word)? { r20 = true; break 'g20; }
    }
r20 } {
        return Ok(rt::add(&v_lead, rt::k(K + 13))?);
    }
    if { let mut r22 = false;
    'g22: for x23 in rt::iter(rt::k(K + 14))? {
    let v_word = x23;
    if rt::contains(&v_said, &v_word)? { r22 = true; break 'g22; }
    }
r22 } {
        return Ok(rt::add(&rt::add(&v_lead, rt::k(K + 15))?, &v_dish)?);
    }
    return Ok(rt::add(&rt::add(&rt::add(&v_lead, rt::k(K + 16))?, &v_dish)?, rt::k(K + 17))?);
}
static SIG__skin_reply: rt::Sig = rt::Sig { name: "_skin_reply", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// A bruise on fruit is a knock, not a germ, and the fruit is still food.
///
/// The banana is the one people ask about and the one where the bruise makes it sweeter, so it
/// gets its own sentence; the rest share the oxidation explanation and the mould line.
pub fn _bruise_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&{ let o24 = rt::get(&v_reading, rt::k(K + 2 /* clean */))?; if rt::truthy(&o24) { o24 } else { rt::k(K + 0 /*  */).clone() } })?;
    if rt::contains(&v_said, rt::k(K + 18 /* banana */))? {
        return Ok(rt::k(K + 19).clone());
    }
    return Ok(rt::k(K + 20).clone());
}
static SIG__bruise_reply: rt::Sig = rt::Sig { name: "_bruise_reply", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// The first fruit word in the line, as one bare noun: "a grapefruit", "a fig".
pub fn _the_fruit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_word = V::Undef;
    'l26: for x25 in rt::iter(&v_words)? {
        v_word = x25;
        if rt::truthy(&self::_holds(&[v_line.clone(), v_word.clone()])?) {
            return Ok(if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 21 /* s */).clone()], &[])?) && !rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 22 /* ss */).clone()], &[])?)) { rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)? } else { v_word.clone() });
        }
    }
    return Ok(rt::k(K + 23 /* citrus */).clone());
}
static SIG__the_fruit: rt::Sig = rt::Sig { name: "_the_fruit", params: &["line", "words"], positional: 2, vararg: false, kwarg: false };

/// Whether a pip, stone or seed will grow, which depends on which fruit it came from.
///
/// The honest answer for an apple or a peach is that it will grow but not come true: the pip is
/// a cross, so the fruit is a surprise and the wait is years. A lemon or an orange from a
/// supermarket seed is much better odds, and an avocado stone grows easily and never fruits on a
/// windowsill. The one sentence all of them share is the way to a named variety: buy a grafted
/// tree.
pub fn _growing_from_a_pip(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_words = V::Undef;
    let mut v_said = V::Undef;
    v_line = self::_said(&[{ let o28 = v_understood.clone(); if rt::truthy(&o28) { o28 } else { V::dict(rt::Dict::default()) } }])?;
    if { let mut r29 = false;
    'g29: for x30 in rt::iter(rt::k(K + 24))? {
    let v_word = x30;
    if rt::truthy(&self::_holds(&[v_line.clone(), v_word.clone()])?) { r29 = true; break 'g29; }
    }
r29 } {
        return Ok(rt::k(K + 25).clone());
    }
    if { let mut r31 = false;
    'g31: for x32 in rt::iter(&rt::g(n::G_SHOP_SEED_VEG))? {
    let v_word = x32;
    if rt::truthy(&self::_holds(&[v_line.clone(), v_word.clone()])?) { r31 = true; break 'g31; }
    }
r31 } {
        if !{ let mut r33 = false;
        'g33: for x34 in rt::iter(&rt::g(n::G_SEED_SOURCE))? {
        let v_word = x34;
        if rt::truthy(&self::_holds(&[v_line.clone(), v_word.clone()])?) { r33 = true; break 'g33; }
        }
r33 } {
            return Ok(V::None);
        }
        v_lead = if { let mut r35 = false;
        'g35: for x36 in rt::iter(rt::k(K + 26))? {
        let v_word = x36;
        if rt::truthy(&self::_holds(&[v_line.clone(), v_word.clone()])?) { r35 = true; break 'g35; }
        }
r35 } { rt::k(K + 27 /* Yes, and it is worth doing:  */).clone() } else { rt::k(K + 28 /* Save the seed first:  */).clone() };
        return Ok(rt::add(&v_lead, rt::k(K + 29))?);
    }
    if { let mut r37 = false;
    'g37: for x38 in rt::iter(&rt::g(n::G_CITRUS))? {
    let v_word = x38;
    if rt::truthy(&self::_holds(&[v_line.clone(), v_word.clone()])?) { r37 = true; break 'g37; }
    }
r37 } {
        return Ok({ let mut s39 = String::new(); s39.push_str("A "); rt::push_str(&mut s39, &self::_the_fruit(&[v_line.clone(), rt::g(n::G_CITRUS_NAMES)])?); s39.push_str(" seed from the fruit bowl does grow, and comes closer to the parent than an apple pip does, but it is slow: expect five to fifteen years before fruit, and a plant that wants a sunny windowsill in winter and a spot outside in summer. Sow it fresh, before the seed dries out, in moist seed compost at about 21C, and pot it on as it grows. A named variety comes as a grafted tree, which fruits in two or three years and is what most people want."); V::from(s39) });
    }
    'l41: for x40 in rt::iter(&rt::g(n::G_TENDER_FRUIT))? {
        let w42 = x40;
        let u42 = rt::unpack(&w42, 2)?;
        v_words = u42[0].clone();
        v_said = u42[1].clone();
        if { let mut r43 = false;
        'g43: for x44 in rt::iter(&v_words)? {
        let v_word = x44;
        if rt::truthy(&self::_holds(&[v_line.clone(), v_word.clone()])?) { r43 = true; break 'g43; }
        }
r43 } {
            return Ok(v_said.clone());
        }
    }
    if { let mut r45 = false;
    'g45: for x46 in rt::iter(rt::k(K + 30))? {
    let v_word = x46;
    if rt::truthy(&self::_holds(&[v_line.clone(), v_word.clone()])?) { r45 = true; break 'g45; }
    }
r45 } {
        return Ok(rt::k(K + 31).clone());
    }
    if !{ let mut r47 = false;
    'g47: for x48 in rt::iter(rt::k(K + 32))? {
    let v_word = x48;
    if rt::truthy(&self::_holds(&[v_line.clone(), v_word.clone()])?) { r47 = true; break 'g47; }
    }
r47 } {
        return Ok(V::None);
    }
    return Ok(rt::k(K + 33).clone());
}
static SIG__growing_from_a_pip: rt::Sig = rt::Sig { name: "_growing_from_a_pip", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Whether the pips in the fruit are dangerous, which is a dose question, not a yes or no.
pub fn _a_pip_to_eat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    v_line = self::_said(&[{ let o50 = v_understood.clone(); if rt::truthy(&o50) { o50 } else { V::dict(rt::Dict::default()) } }])?;
    if { let mut r51 = false;
    'g51: for x52 in rt::iter(&rt::g(n::G_KERNEL_FRUIT))? {
    let v_word = x52;
    if rt::truthy(&self::_holds(&[v_line.clone(), v_word.clone()])?) { r51 = true; break 'g51; }
    }
r51 } {
        return Ok(rt::k(K + 34).clone());
    }
    if (rt::truthy(&rt::b(B::re_search, &[rt::k(K + 35 /* \\bhow many\\b */).clone(), v_line.clone()], &[])?) && { let mut r53 = false;
    'g53: for x54 in rt::iter(rt::k(K + 36))? {
    let v_word = x54;
    if rt::truthy(&self::_holds(&[v_line.clone(), v_word.clone()])?) { r53 = true; break 'g53; }
    }
r53 } && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 37 /* \\b(?:in|inside|does|has|have|are there)\\b */).clone(), v_line.clone()], &[])?)) {
        if (rt::truthy(&self::_holds(&[v_line.clone(), rt::k(K + 38 /* apple */).clone()])?) || rt::truthy(&self::_holds(&[v_line.clone(), rt::k(K + 39 /* apples */).clone()])?)) {
            return Ok(rt::k(K + 40).clone());
        }
        if (rt::truthy(&self::_holds(&[v_line.clone(), rt::k(K + 41 /* lemon */).clone()])?) || rt::truthy(&self::_holds(&[v_line.clone(), rt::k(K + 42 /* lemons */).clone()])?) || rt::truthy(&self::_holds(&[v_line.clone(), rt::k(K + 43 /* lime */).clone()])?) || rt::truthy(&self::_holds(&[v_line.clone(), rt::k(K + 44 /* limes */).clone()])?) || rt::truthy(&self::_holds(&[v_line.clone(), rt::k(K + 45 /* orange */).clone()])?) || rt::truthy(&self::_holds(&[v_line.clone(), rt::k(K + 46 /* oranges */).clone()])?)) {
            return Ok(rt::k(K + 47).clone());
        }
    }
    if { let mut r55 = false;
    'g55: for x56 in rt::iter(rt::k(K + 48))? {
    let v_word = x56;
    if rt::truthy(&self::_holds(&[v_line.clone(), v_word.clone()])?) { r55 = true; break 'g55; }
    }
r55 } {
        return Ok(rt::k(K + 49).clone());
    }
    return Ok(rt::k(K + 50).clone());
}
static SIG__a_pip_to_eat: rt::Sig = rt::Sig { name: "_a_pip_to_eat", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 51).clone());
    rt::gset(n::G_FRUIT_METHODS, rt::k(K + 52).clone());
    rt::gset(n::G_JUICE_WORDS, rt::k(K + 53).clone());
    rt::gset(n::G_JUICE_ASKS, rt::k(K + 54).clone());
    rt::gset(n::G_CITRUS, rt::k(K + 55).clone());
    rt::gset(n::G_JUICING, rt::k(K + 56).clone());
    rt::gset(n::G_PREP_WORDS, rt::k(K + 57).clone());
    rt::gset(n::G__said, rt::def(&SIG__said, vec![], self::_said));
    rt::gset(n::G__holds, rt::def(&SIG__holds, vec![], self::_holds));
    rt::gset(n::G__fruit_prep, rt::def(&SIG__fruit_prep, vec![], self::_fruit_prep));
    rt::gset(n::G_NEED_TO_PEEL, rt::pattern(rt::k(K + 58), &V::Int(0))?);
    rt::gset(n::G_SKIN_IN_A_DISH, rt::pattern(rt::k(K + 59), &V::Int(0))?);
    rt::gset(n::G__skin_reply, rt::def(&SIG__skin_reply, vec![], self::_skin_reply));
    rt::gset(n::G__bruise_reply, rt::def(&SIG__bruise_reply, vec![], self::_bruise_reply));
    rt::gset(n::G_PIPS_AND_STONES, rt::k(K + 60).clone());
    rt::gset(n::G_GROWN_FROM_A_PIP, rt::k(K + 61).clone());
    rt::gset(n::G_SHOP_SEED_VEG, rt::k(K + 62).clone());
    rt::gset(n::G_STONE_FRUIT_PIPS, rt::k(K + 63).clone());
    rt::gset(n::G_SEED_SOURCE, rt::k(K + 64).clone());
    rt::gset(n::G_PLANT_WORDS, rt::k(K + 65).clone());
    rt::gset(n::G_EAT_WORDS, rt::k(K + 66).clone());
    rt::gset(n::G_TENDER_FRUIT, rt::k(K + 67).clone());
    rt::gset(n::G_CITRUS_NAMES, rt::k(K + 68).clone());
    rt::gset(n::G__the_fruit, rt::def(&SIG__the_fruit, vec![], self::_the_fruit));
    rt::gset(n::G__growing_from_a_pip, rt::def(&SIG__growing_from_a_pip, vec![], self::_growing_from_a_pip));
    rt::gset(n::G_KERNEL_FRUIT, rt::k(K + 69).clone());
    rt::gset(n::G__a_pip_to_eat, rt::def(&SIG__a_pip_to_eat, vec![], self::_a_pip_to_eat));
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 70 /* juice-yield */).clone(), V::tuple(vec![rt::k(K + 71).clone(), rt::add(&rt::g_checked(n::G_CITRUS, "CITRUS")?, rt::k(K + 72))?]), rt::k(K + 73).clone(), rt::k(K + 74).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 75 /* prepare-fruit */).clone(), V::tuple(vec![V::tuple({ let mut l57: Vec<V> = Vec::new();
    for x58 in rt::iter(&rt::g_checked(n::G_FRUIT_METHODS, "FRUIT_METHODS")?)? {
    let u59 = rt::unpack(&x58, 2)?;
    let v_words = u59[0].clone();
    let v__method = u59[1].clone();
    for x60 in rt::iter(&v_words)? {
    let v_word = x60;
    l57.push(v_word.clone());
    }
    }
l57 }), rt::add(&rt::g_checked(n::G_PREP_WORDS, "PREP_WORDS")?, &rt::g_checked(n::G_JUICE_WORDS, "JUICE_WORDS")?)?]), rt::g(n::G__fruit_prep), rt::k(K + 76).clone(), V::Int(1), rt::add(&rt::g_checked(n::G_PREP_WORDS, "PREP_WORDS")?, &rt::g_checked(n::G_JUICE_WORDS, "JUICE_WORDS")?)?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 77 /* fruit-skin-edible */).clone(), rt::k(K + 78).clone(), rt::g(n::G__skin_reply), rt::k(K + 79).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 80 /* bruised-fruit */).clone(), rt::k(K + 81).clone(), rt::g(n::G__bruise_reply), rt::k(K + 82).clone(), V::Int(4), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 83 /* grow-from-a-pip */).clone(), V::tuple(vec![rt::add(&rt::g_checked(n::G_GROWN_FROM_A_PIP, "GROWN_FROM_A_PIP")?, &rt::g_checked(n::G_SHOP_SEED_VEG, "SHOP_SEED_VEG")?)?, rt::g_checked(n::G_PIPS_AND_STONES, "PIPS_AND_STONES")?, rt::g_checked(n::G_PLANT_WORDS, "PLANT_WORDS")?]), rt::g(n::G__growing_from_a_pip), rt::k(K + 84).clone(), V::Int(0), rt::g_checked(n::G_PIPS_AND_STONES, "PIPS_AND_STONES")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 85 /* pips-to-eat */).clone(), V::tuple(vec![rt::g_checked(n::G_STONE_FRUIT_PIPS, "STONE_FRUIT_PIPS")?, rt::g_checked(n::G_PIPS_AND_STONES, "PIPS_AND_STONES")?, rt::g_checked(n::G_EAT_WORDS, "EAT_WORDS")?]), rt::g(n::G__a_pip_to_eat), rt::k(K + 86).clone(), V::Int(0), rt::add(&rt::g_checked(n::G_PIPS_AND_STONES, "PIPS_AND_STONES")?, &rt::g_checked(n::G_EAT_WORDS, "EAT_WORDS")?)?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
