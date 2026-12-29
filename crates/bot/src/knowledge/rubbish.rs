//! Generated from `bot/knowledge/rubbish.py` by tools/py2rs.py.
//!
//! Getting rid of things: the bin, the tip, the shop, and the council collection.
//!
//! The answers lane owns this domain. Every house holds things that cannot simply go out with the
//! rubbish - a battery, a bulb, half a tin of medicine, a mattress, a fridge - and the question is
//! always the same shape: this thing, where does it go? Nobody else in the tree answers it: the one
//! entry that did, `home.paint-tins`, exists because liquid paint is legally not household waste, and
//! it is the pattern these entries follow.
//!
//! So the fact here is the *route*, one per item, keyed by the item and one of the words that asks
//! what to do with it ("get rid of", "throw away", "in the bin", "recycle", "the tip"). The route
//! words are shared by every entry on purpose: they say what is being asked, and the item says what
//! about, so one row answers "can i put batteries in the bin", "how do i get rid of old batteries"
//! and "where do i recycle batteries" without three keys. Each entry carries an `avoid` list for the
//! neighbouring question about the same item - a mattress to *buy* or *clean*, a fridge that is not
//! *cold*, a phone *contract* - because those are other entries' lines and this one is only for the
//! thing on its way out.
//!
//! What to do with an item nobody here knows is its own entry: rather than a shrug, it says the
//! three routes a thing usually takes and asks which item it is.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 256;
const K: u32 = 43554;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 20736;
    pub const G_cook_ask: u32 = 20737;
    pub const G_A_HOURS_ASK: u32 = 20738;
    pub const G_entry: u32 = 20739;
    pub const G_ANSWERS: u32 = 20740;
    pub const G_RID: u32 = 20741;
    pub const G_BIN_WORDS: u32 = 20742;
    pub const G_BIN_ASK: u32 = 20743;
    pub const G_CURING_ASIDE: u32 = 20744;
    pub const G_MEDICINE_DISPOSAL: u32 = 20745;
    pub const G_NOT_RUBBISH: u32 = 20746;
    pub const G_ITEMS: u32 = 20747;
    pub const G_BIN_DAY: u32 = 20748;
    pub const G_BIN_DAY_KEY: u32 = 20749;
    pub const G_BIN_DAY_AVOID: u32 = 20750;
    pub const G_WHICH_BIN: u32 = 20751;
    pub const G_ITEM_ROUTES: u32 = 20752;
    pub const G__the_item_named: u32 = 20753;
    pub const G__a_bin_for_the_item: u32 = 20754;
    pub const G_WHICH_BIN_AVOID: u32 = 20755;
    pub const G_RECYCLE: u32 = 20756;
    pub const G_RECYCLE_AVOID: u32 = 20757;
    pub const G_TIP: u32 = 20758;
    pub const G_TIP_AVOID: u32 = 20759;
    pub const G__not_a_cook_ask: u32 = 20760;
    pub const G__CONTAINERS: u32 = 20761;
    pub const G_PUT_INTO: u32 = 20762;
    pub const G__said: u32 = 20763;
    pub const G__not_a_container: u32 = 20764;
    pub const G_PLACEMENT: u32 = 20765;
    pub const G_ONLY_A_MACHINE: u32 = 20766;
    pub const G_A_MACHINE: u32 = 20767;
    pub const G_CONSUMABLE: u32 = 20768;
    pub const G__a_consumable_is_placed: u32 = 20769;
    pub const G__disposal_guard: u32 = 20770;
    pub const G_ENTRIES: u32 = 20771;
}


/// The route for the item this line names, or None when it names none of them.
pub fn _the_item_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_name = V::Undef;
    let mut v_spellings = V::Undef;
    let mut v_said = V::Undef;
    v_words = rt::rem(rt::k(K + 0 /*  %s  */), &rt::method(&rt::lower(&rt::str(&{ let o1 = v_line.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?, "replace", &[rt::k(K + 2 /* ’ */).clone(), rt::k(K + 3 /* ' */).clone()], &[])?)?;
    'l3: for x2 in rt::iter(&rt::g(n::G_ITEM_ROUTES))? {
        let w4 = x2;
        let u4 = rt::unpack(&w4, 3)?;
        v_name = u4[0].clone();
        v_spellings = u4[1].clone();
        v_said = u4[2].clone();
        if { let mut r5 = false;
        'g5: for x6 in rt::iter(&v_spellings)? {
        let v_spelling = x6;
        if rt::contains(&v_words, &rt::rem(rt::k(K + 0 /*  %s  */), &v_spelling)?)? { r5 = true; break 'g5; }
        }
r5 } {
            return Ok(v_said.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_item_named: rt::Sig = rt::Sig { name: "_the_item_named", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The route for the item in the line, or the depends-on-the-item question when there is none.
pub fn _a_bin_for_the_item(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    if rt::isa(&v_understood, &[B::dict]) {
        v_said = self::_the_item_named(&[{ let o8 = rt::get(&v_understood, rt::k(K + 5 /* text */))?; if rt::truthy(&o8) { o8 } else { { let o7 = rt::get(&v_understood, rt::k(K + 4 /* clean */))?; if rt::truthy(&o7) { o7 } else { rt::k(K + 1 /*  */).clone() } } } }])?;
        if rt::truthy(&v_said) {
            return Ok(v_said.clone());
        }
    }
    return Ok(rt::g(n::G_WHICH_BIN));
}
static SIG__a_bin_for_the_item: rt::Sig = rt::Sig { name: "_a_bin_for_the_item", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// False when the line is asking what to cook, so no item row answers.
pub fn _not_a_cook_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(V::Bool(!rt::truthy(&crate::knowledge::dishes::cook_ask(&[v_understood.clone()])?)));
}
static SIG__not_a_cook_ask: rt::Sig = rt::Sig { name: "_not_a_cook_ask", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The line as typed, then the reading's own text - what a word match here looks at.
pub fn _said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    return Ok(rt::str(&{ let o11 = rt::get(&v_understood, rt::k(K + 7 /* plain */))?; if rt::truthy(&o11) { o11 } else { { let o10 = rt::get(&v_understood, rt::k(K + 4 /* clean */))?; if rt::truthy(&o10) { o10 } else { { let o9 = rt::get(&v_understood, rt::k(K + 6 /* norm_text */))?; if rt::truthy(&o9) { o9 } else { rt::k(K + 1 /*  */).clone() } } } } } }));
}
static SIG__said: rt::Sig = rt::Sig { name: "_said", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the item named holds what the line is putting into it.
pub fn _not_a_container(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_PUT_INTO), "search", &[rt::lower(&self::_said(&[v_understood.clone()])?)?], &[])?)));
}
static SIG__not_a_container: rt::Sig = rt::Sig { name: "_not_a_container", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True only when the line asks where to put something that goes in a machine.
pub fn _a_consumable_is_placed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&self::_said(&[v_understood.clone()])?)?;
    if !rt::truthy(&rt::method(&rt::g(n::G_PLACEMENT), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if { let mut r12 = false;
    'g12: for x13 in rt::iter(&rt::g(n::G_ONLY_A_MACHINE))? {
    let v_word = x13;
    if rt::contains(&v_said, &v_word)? { r12 = true; break 'g12; }
    }
r12 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_A_MACHINE), "search", &[v_said.clone()], &[])?) && { let mut r16 = false;
    'g16: for x17 in rt::iter(&rt::g(n::G_CONSUMABLE))? {
    let v_word = x17;
    if rt::contains(&v_said, &v_word)? { r16 = true; break 'g16; }
    }
r16 })));
}
static SIG__a_consumable_is_placed: rt::Sig = rt::Sig { name: "_a_consumable_is_placed", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when this line is another row's question: a cook ask, a container or a placement.
pub fn _disposal_guard(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok({ let o19 = self::_not_a_cook_ask(&[v_understood.clone()])?; if !rt::truthy(&o19) { o19 } else { { let o18 = self::_not_a_container(&[v_understood.clone()])?; if !rt::truthy(&o18) { o18 } else { V::Bool(!rt::truthy(&self::_a_consumable_is_placed(&[v_understood.clone()])?)) } } } });
}
static SIG__disposal_guard: rt::Sig = rt::Sig { name: "_disposal_guard", params: &["understood"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_cook_ask, rt::import_from(crate::knowledge::dishes::ID, "cook_ask")?);
    rt::gset(n::G_A_HOURS_ASK, rt::import_from(crate::knowledge::lookup::ID, "A_HOURS_ASK")?);
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 8).clone());
    rt::gset(n::G_RID, rt::k(K + 9).clone());
    rt::gset(n::G_BIN_WORDS, rt::k(K + 10).clone());
    rt::gset(n::G_BIN_ASK, rt::k(K + 11).clone());
    rt::gset(n::G_CURING_ASIDE, rt::k(K + 12).clone());
    rt::gset(n::G_MEDICINE_DISPOSAL, rt::k(K + 13).clone());
    rt::gset(n::G_NOT_RUBBISH, rt::k(K + 14).clone());
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_ITEMS, rt::k(K + 15).clone());
    rt::gset(n::G_BIN_DAY, rt::k(K + 16).clone());
    rt::gset(n::G_BIN_DAY_KEY, rt::k(K + 17).clone());
    rt::gset(n::G_BIN_DAY_AVOID, rt::k(K + 18).clone());
    rt::gset(n::G_WHICH_BIN, rt::k(K + 19).clone());
    Ok(())
}

fn init_2() -> R<()> {
    rt::gset(n::G_ITEM_ROUTES, rt::k(K + 20).clone());
    rt::gset(n::G__the_item_named, rt::def(&SIG__the_item_named, vec![], self::_the_item_named));
    rt::gset(n::G__a_bin_for_the_item, rt::def(&SIG__a_bin_for_the_item, vec![], self::_a_bin_for_the_item));
    rt::gset(n::G_WHICH_BIN_AVOID, rt::k(K + 21).clone());
    rt::gset(n::G_RECYCLE, rt::k(K + 22).clone());
    rt::gset(n::G_RECYCLE_AVOID, rt::add(rt::k(K + 23), &rt::g_checked(n::G_A_HOURS_ASK, "A_HOURS_ASK")?)?);
    rt::gset(n::G_TIP, rt::k(K + 24).clone());
    rt::gset(n::G_TIP_AVOID, rt::k(K + 25).clone());
    rt::gset(n::G__not_a_cook_ask, rt::def(&SIG__not_a_cook_ask, vec![], self::_not_a_cook_ask));
    rt::gset(n::G__CONTAINERS, rt::b(B::sorted, &[V::set({ let mut t20 = rt::Set::default();
    for x21 in rt::iter(&rt::g_checked(n::G_ITEMS, "ITEMS")?)? {
    let v_item = x21;
    for x22 in rt::iter(&rt::index(&v_item, &V::Int(1))?)? {
    let v_name = x22;
    let y20 = v_name.clone();
    rt::set_put(&mut t20, y20)?;
    }
    }
t20 })], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?);
    rt::gset(n::G_PUT_INTO, rt::pattern(&rt::rem(rt::k(K + 26), &rt::join(rt::k(K + 27 /* | */), { let mut l23: Vec<V> = Vec::new();
    for x24 in rt::iter(&rt::g_checked(n::G__CONTAINERS, "_CONTAINERS")?)? {
    let v_name = x24;
    l23.push(rt::b(B::re_escape, &[v_name.clone()], &[])?);
    }
l23 })?)?, &V::Int(0))?);
    rt::gset(n::G__said, rt::def(&SIG__said, vec![], self::_said));
    rt::gset(n::G__not_a_container, rt::def(&SIG__not_a_container, vec![], self::_not_a_container));
    rt::gset(n::G_PLACEMENT, rt::pattern(rt::k(K + 28), &V::Int(0))?);
    rt::gset(n::G_ONLY_A_MACHINE, rt::k(K + 29).clone());
    rt::gset(n::G_A_MACHINE, rt::pattern(rt::k(K + 30), &V::Int(0))?);
    rt::gset(n::G_CONSUMABLE, rt::k(K + 31).clone());
    rt::gset(n::G__a_consumable_is_placed, rt::def(&SIG__a_consumable_is_placed, vec![], self::_a_consumable_is_placed));
    rt::gset(n::G__disposal_guard, rt::def(&SIG__disposal_guard, vec![], self::_disposal_guard));
    rt::gset(n::G_ENTRIES, rt::add(&V::list({ let mut l25: Vec<V> = Vec::new();
    for x26 in rt::iter(&rt::g_checked(n::G_ITEMS, "ITEMS")?)? {
    let v_item = x26;
    l25.push(crate::knowledge::lookup::entry(&[rt::add(rt::k(K + 32 /* dispose- */), &rt::index(&v_item, &V::Int(0))?)?, V::tuple(vec![rt::index(&v_item, &V::Int(1))?, rt::g_checked(n::G_RID, "RID")?]), rt::index(&v_item, &V::Int(2))?, rt::add(&rt::add(&rt::index(&v_item, &V::Int(3))?, &rt::g_checked(n::G_CURING_ASIDE, "CURING_ASIDE")?)?, &rt::g_checked(n::G_NOT_RUBBISH, "NOT_RUBBISH")?)?, if rt::gt(&V::int(rt::len(&v_item)?), &V::Int(4))? { rt::index(&v_item, &V::Int(4))? } else { V::Int(1) }, if rt::gt(&V::int(rt::len(&v_item)?), &V::Int(5))? { rt::index(&v_item, &V::Int(5))? } else { rt::k(K + 33).clone() }, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__disposal_guard), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
    }
l25 }), &V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 34 /* dispose-which-bin */).clone(), V::tuple(vec![rt::g_checked(n::G_BIN_WORDS, "BIN_WORDS")?, rt::g_checked(n::G_BIN_ASK, "BIN_ASK")?]), rt::g(n::G__a_bin_for_the_item), rt::g_checked(n::G_WHICH_BIN_AVOID, "WHICH_BIN_AVOID")?, V::Int(-1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 35 /* recycle-what-goes-where */).clone(), rt::k(K + 36).clone(), rt::g_checked(n::G_RECYCLE, "RECYCLE")?, rt::g_checked(n::G_RECYCLE_AVOID, "RECYCLE_AVOID")?, V::Int(-1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 37 /* bin-day */).clone(), rt::g_checked(n::G_BIN_DAY_KEY, "BIN_DAY_KEY")?, rt::g_checked(n::G_BIN_DAY, "BIN_DAY")?, rt::g_checked(n::G_BIN_DAY_AVOID, "BIN_DAY_AVOID")?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 38 /* dispose-tip-visit */).clone(), rt::k(K + 39).clone(), rt::g_checked(n::G_TIP, "TIP")?, rt::g_checked(n::G_TIP_AVOID, "TIP_AVOID")?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 40 /* find-your-tip */).clone(), rt::k(K + 41).clone(), rt::k(K + 42).clone(), rt::k(K + 43).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 44 /* tip-charges */).clone(), rt::k(K + 45).clone(), rt::k(K + 46).clone(), rt::k(K + 47).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]))?);
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    init_1()?;
    init_2()?;
    Ok(())
}
