//! Generated from `bot/knowledge/cooking_fats.py` by tools/py2rs.py.
//!
//! Which fat goes in the pan: butter, oil, or one then the other.
//!
//! "Butter or oil for onions" is a cooking question, and the bot answered it from the fridge: the
//! `butter-margarine` row in `nutrition.py` keys `butter` with `or` and is about a scraping on toast,
//! so every "butter or oil" line got the spread-versus-butter lesson. The other half of the fault was
//! worse - "should i cook onions in butter or oil" got two recipes, shortbread and onion soup, because
//! the line names two foods and two ingredients and the cooking domain answered with one dish each.
//!
//! So the choice of fat is its own question with its own answer, and the answer is a fact about heat:
//! butter burns, oil does not, and which one is better depends on how hot the pan is. A line that is
//! not about a pan passes: `avoid` holds the fridge-and-health words, so "is butter better than
//! margarine" and "how much saturated fat in butter" keep their own answers.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 155;
const K: u32 = 19360;

/// Where this module keeps its names.
pub mod n {
    pub const G_pick: u32 = 13569;
    pub const G_entry: u32 = 13570;
    pub const G_ANSWERS: u32 = 13571;
    pub const G__FAT_CHOICE: u32 = 13572;
    pub const G__ALT_FAT: u32 = 13573;
    pub const G__IN_THE_PAN: u32 = 13574;
    pub const G__NOT_A_PAN: u32 = 13575;
    pub const G__A_DISH_WITH_ITS_OWN_METHOD: u32 = 13576;
    pub const G__asks_between: u32 = 13577;
    pub const G__fold: u32 = 13578;
    pub const G_THE_CARD: u32 = 13579;
    pub const G_THE_DECIDER: u32 = 13580;
    pub const G__last_reply: u32 = 13581;
    pub const G__fat_for_the_pan: u32 = 13582;
    pub const G_ENTRIES: u32 = 13583;
}


/// True when the line is a choice between two fats for a pan, not a request for a dish.
///
/// "should i cook onions in butter or oil" names two foods and a cooking verb, so the meal
/// table answered it with one dish for each - shortbread for the butter and onion soup for the
/// onions - where the person had asked which fat to use. The dish table stands down on this
/// reading and the row below answers it.
pub fn _asks_between(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_low = V::Undef;
    v_low = rt::add(&rt::add(rt::k(K + 0 /*   */), &self::_fold(&[rt::str(&{ let o1 = v_line.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } })])?)?, rt::k(K + 0 /*   */))?;
    if !{ let mut r2 = false;
    'g2: for x3 in rt::iter(&rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::g(n::G__ALT_FAT))?, rt::k(K + 0 /*   */))?)? {
    let v_phrase = x3;
    if rt::contains(&v_low, &v_phrase)? { r2 = true; break 'g2; }
    }
r2 } {
        return Ok(V::Bool(false));
    }
    if !{ let mut r4 = false;
    'g4: for x5 in rt::iter(&rt::g(n::G__IN_THE_PAN))? {
    let v_word = x5;
    if rt::contains(&v_low, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_word)?, rt::k(K + 0 /*   */))?)? { r4 = true; break 'g4; }
    }
r4 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!{ let mut r6 = false;
    'g6: for x7 in rt::iter(&rt::g(n::G__NOT_A_PAN))? {
    let v_word = x7;
    if rt::contains(&v_low, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_word)?, rt::k(K + 0 /*   */))?)? { r6 = true; break 'g6; }
    }
r6 }));
}
static SIG__asks_between: rt::Sig = rt::Sig { name: "_asks_between", params: &["line"], positional: 1, vararg: false, kwarg: false };

pub fn _fold(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o8 = v_text.clone(); if rt::truthy(&o8) { o8 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?);
}
static SIG__fold: rt::Sig = rt::Sig { name: "_fold", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// What the bot said last, so the same answer is not given word for word twice.
pub fn _last_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    v_turns = { let o9 = rt::get(&{ let o11 = v_memory.clone(); if rt::truthy(&o11) { o11 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* turns */))?; if rt::truthy(&o9) { o9 } else { V::list(vec![]) } };
    if !rt::truthy(&v_turns) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    return Ok(rt::str(&{ let o12 = rt::get(&{ let o14 = rt::index(&v_turns, &V::Int(-1))?; if rt::truthy(&o14) { o14 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* bot */))?; if rt::truthy(&o12) { o12 } else { rt::k(K + 1 /*  */).clone() } }));
}
static SIG__last_reply: rt::Sig = rt::Sig { name: "_last_reply", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The card, or - when it is already on the screen - the sentence that decides the pan.
pub fn _fat_for_the_pan(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_said = V::Undef;
    v_said = self::_last_reply(&[v_memory.clone()])?;
    if (rt::truthy(&rt::method(&v_said, "startswith", &[rt::slice(&rt::index(&rt::g(n::G_THE_DECIDER), &V::Int(0))?, &V::None, &V::Int(40), &V::None)?], &[])?) || rt::truthy(&rt::method(&v_said, "startswith", &[rt::slice(&rt::index(&rt::g(n::G_THE_DECIDER), &V::Int(1))?, &V::None, &V::Int(40), &V::None)?], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&v_said, "startswith", &[rt::slice(&rt::g(n::G_THE_CARD), &V::None, &V::Int(40), &V::None)?], &[])?) {
        return Ok(crate::compose::pick(&[rt::g(n::G_THE_DECIDER), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    return Ok(rt::g(n::G_THE_CARD));
}
static SIG__fat_for_the_pan: rt::Sig = rt::Sig { name: "_fat_for_the_pan", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 4).clone());
    rt::gset(n::G__FAT_CHOICE, rt::k(K + 5).clone());
    rt::gset(n::G__ALT_FAT, rt::method(rt::k(K + 6 /* | */), "join", &[rt::g_checked(n::G__FAT_CHOICE, "_FAT_CHOICE")?], &[])?);
    rt::gset(n::G__IN_THE_PAN, rt::k(K + 7).clone());
    rt::gset(n::G__NOT_A_PAN, rt::k(K + 8).clone());
    rt::gset(n::G__A_DISH_WITH_ITS_OWN_METHOD, rt::k(K + 9).clone());
    rt::gset(n::G__asks_between, rt::def(&SIG__asks_between, vec![], self::_asks_between));
    rt::gset(n::G__fold, rt::def(&SIG__fold, vec![], self::_fold));
    rt::gset(n::G_THE_CARD, rt::k(K + 10).clone());
    rt::gset(n::G_THE_DECIDER, rt::k(K + 11).clone());
    rt::gset(n::G__last_reply, rt::def(&SIG__last_reply, vec![], self::_last_reply));
    rt::gset(n::G__fat_for_the_pan, rt::def(&SIG__fat_for_the_pan, vec![], self::_fat_for_the_pan));
    rt::gset(n::G_ENTRIES, V::tuple(vec![crate::knowledge::lookup::entry(&[rt::k(K + 12 /* fat-for-the-pan */).clone(), V::tuple(vec![rt::g_checked(n::G__FAT_CHOICE, "_FAT_CHOICE")?, rt::g_checked(n::G__IN_THE_PAN, "_IN_THE_PAN")?]), rt::g(n::G__fat_for_the_pan), rt::add(&rt::g_checked(n::G__NOT_A_PAN, "_NOT_A_PAN")?, &rt::g_checked(n::G__A_DISH_WITH_ITS_OWN_METHOD, "_A_DISH_WITH_ITS_OWN_METHOD")?)?, V::Int(-1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
