//! Generated from `bot/knowledge/warm_food.py` by tools/py2rs.py.
//!
//! Bread and pastry warmed up: two answers a kitchen asks for in exactly the same words as a gym.
//!
//! "how do i warm up naan", "how do i warm up a pitta", "how do i warm up garlic bread" and "how do
//! i warm up a wrap" all got the five-minute exercise warm-up, because "warm up" is the phrase that
//! row keys on and nothing in the line said the thing being warmed was food. "how do i reheat a
//! sausage roll" got the rough puff recipe, "how do i reheat a croissant", a pasty, a samosa and a
//! quiche were a shrug, and "how do i reheat a pie" got the answer for reheating a sauce - a splash
//! of water, a lid on, a stir halfway.
//!
//! Two rows, kept apart by the thing being heated: a bread wants three minutes and a splash of
//! water, a filled pastry wants eight to ten and a bare shelf. Both name the food, so the exercise
//! row's "warm up" cannot reach them, and both avoid the exercise words anyway, for the line that
//! says "warm up my pitta after a run".
//!
//! Not in cooking.py, which is past the 1 MB file wall.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 280;
const K: u32 = 52974;

/// Where this module keeps its names.
pub mod n {
    pub const G_entry: u32 = 22786;
    pub const G_ANSWERS: u32 = 22787;
    pub const G__EXERCISE: u32 = 22788;
    pub const G__BREADS: u32 = 22789;
    pub const G__WARM_WORDS: u32 = 22790;
    pub const G__NOT_WARMING: u32 = 22791;
    pub const G__BREAD_REPLY: u32 = 22792;
    pub const G__TOASTING: u32 = 22793;
    pub const G__OVEN_WORDS: u32 = 22794;
    pub const G__TOAST_REPLY: u32 = 22795;
    pub const G__bread_reply: u32 = 22796;
    pub const G__PASTRY: u32 = 22797;
    pub const G__REHEAT_WORDS: u32 = 22798;
    pub const G__NOT_REHEATING: u32 = 22799;
    pub const G__PASTRY_REPLY: u32 = 22800;
    pub const G__FROM_FROZEN: u32 = 22801;
    pub const G__THAWING: u32 = 22802;
    pub const G__HEATING: u32 = 22803;
    pub const G__FROZEN_CLAUSE: u32 = 22804;
    pub const G__DEFROST_REPLY: u32 = 22805;
    pub const G__pastry_reply: u32 = 22806;
    pub const G_ENTRIES: u32 = 22807;
}


/// The bread times, or the toaster ones when the line says toast.
pub fn _bread_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_words = V::Undef;
    v_words = V::set({ let mut t1 = rt::Set::default();
    for x2 in rt::iter(&{ let o3 = rt::get(&v_reading, rt::k(K + 1 /* words */))?; if rt::truthy(&o3) { o3 } else { rt::k(K + 0).clone() } })? {
    let v_word = x2;
    let y1 = rt::lower(&rt::str(&v_word))?;
    rt::set_put(&mut t1, y1)?;
    }
t1 });
    if (rt::meets(&v_words, &rt::g(n::G__TOASTING))? && !rt::meets(&v_words, &rt::g(n::G__OVEN_WORDS))?) {
        return Ok(rt::g(n::G__TOAST_REPLY));
    }
    return Ok(rt::g(n::G__BREAD_REPLY));
}
static SIG__bread_reply: rt::Sig = rt::Sig { name: "_bread_reply", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// The pastry times, leading with the defrost when that is what the line asked for.
pub fn _pastry_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_text = V::Undef;
    let mut v_cold = V::Undef;
    v_words = V::set({ let mut t4 = rt::Set::default();
    for x5 in rt::iter(&{ let o6 = rt::get(&v_reading, rt::k(K + 1 /* words */))?; if rt::truthy(&o6) { o6 } else { rt::k(K + 0).clone() } })? {
    let v_word = x5;
    let y4 = rt::lower(&rt::str(&v_word))?;
    rt::set_put(&mut t4, y4)?;
    }
t4 });
    v_text = rt::lower(&{ let o7 = rt::get(&v_reading, rt::k(K + 3 /* clean */))?; if rt::truthy(&o7) { o7 } else { rt::k(K + 2 /*  */).clone() } })?;
    v_cold = V::Bool((rt::meets(&v_words, &rt::g(n::G__FROM_FROZEN))? || rt::contains(&v_text, rt::k(K + 4 /* frozen */))?));
    if (rt::meets(&v_words, &rt::g(n::G__THAWING))? && !rt::meets(&v_words, &rt::g(n::G__HEATING))?) {
        return Ok(rt::g(n::G__DEFROST_REPLY));
    }
    if rt::truthy(&v_cold) {
        return Ok(rt::add(&rt::g(n::G__PASTRY_REPLY), &rt::g(n::G__FROZEN_CLAUSE))?);
    }
    return Ok(rt::g(n::G__PASTRY_REPLY));
}
static SIG__pastry_reply: rt::Sig = rt::Sig { name: "_pastry_reply", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 5).clone());
    rt::gset(n::G__EXERCISE, rt::k(K + 6).clone());
    rt::gset(n::G__BREADS, rt::k(K + 7).clone());
    rt::gset(n::G__WARM_WORDS, rt::k(K + 8).clone());
    rt::gset(n::G__NOT_WARMING, rt::add(&rt::g_checked(n::G__EXERCISE, "_EXERCISE")?, rt::k(K + 9))?);
    rt::gset(n::G__BREAD_REPLY, rt::k(K + 10).clone());
    rt::gset(n::G__TOASTING, rt::b(B::frozenset, &[rt::k(K + 11).clone()], &[])?);
    rt::gset(n::G__OVEN_WORDS, rt::b(B::frozenset, &[rt::k(K + 12).clone()], &[])?);
    rt::gset(n::G__TOAST_REPLY, rt::k(K + 13).clone());
    rt::gset(n::G__bread_reply, rt::def(&SIG__bread_reply, vec![], self::_bread_reply));
    rt::gset(n::G__PASTRY, rt::k(K + 14).clone());
    rt::gset(n::G__REHEAT_WORDS, rt::k(K + 15).clone());
    rt::gset(n::G__NOT_REHEATING, rt::k(K + 16).clone());
    rt::gset(n::G__PASTRY_REPLY, rt::k(K + 17).clone());
    rt::gset(n::G__FROM_FROZEN, rt::b(B::frozenset, &[rt::k(K + 18).clone()], &[])?);
    rt::gset(n::G__THAWING, rt::b(B::frozenset, &[rt::k(K + 19).clone()], &[])?);
    rt::gset(n::G__HEATING, rt::b(B::frozenset, &[rt::k(K + 20).clone()], &[])?);
    rt::gset(n::G__FROZEN_CLAUSE, rt::k(K + 21).clone());
    rt::gset(n::G__DEFROST_REPLY, rt::k(K + 22).clone());
    rt::gset(n::G__pastry_reply, rt::def(&SIG__pastry_reply, vec![], self::_pastry_reply));
    rt::gset(n::G_ENTRIES, V::tuple(vec![crate::knowledge::lookup::entry(&[rt::k(K + 23 /* warm-bread */).clone(), V::tuple(vec![rt::g_checked(n::G__BREADS, "_BREADS")?, rt::g_checked(n::G__WARM_WORDS, "_WARM_WORDS")?]), rt::g(n::G__bread_reply), rt::g_checked(n::G__NOT_WARMING, "_NOT_WARMING")?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 24 /* reheat-pastry */).clone(), V::tuple(vec![rt::g_checked(n::G__PASTRY, "_PASTRY")?, rt::g_checked(n::G__REHEAT_WORDS, "_REHEAT_WORDS")?]), rt::g(n::G__pastry_reply), rt::g_checked(n::G__NOT_REHEATING, "_NOT_REHEATING")?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
