//! Generated from `bot/knowledge/left_on.py` by tools/py2rs.py.
//!
//! What happens if it is left on: the boiler, the things that heat, and the ones that run.
//!
//! "Is it safe to leave the boiler on all night" was answered with "Use the habits that work in any
//! city after dark: stay on the busy, lit streets...". The word `safe` was doing the routing and the
//! subject underneath it was dropped, so a line about a boiler went to the personal-safety-at-night
//! card. The same thing happened the other way: "is it safe to leave the washing machine on
//! overnight" got the dark-marks-in-the-drum answer, because `overnight` and `washing machine` are
//! that row's own words too.
//!
//! Two rows live here rather than in home.py or travel.py, for the reason house_odds.py gives: a new
//! row beside the competing ones is where the question is decided, and this file costs one discovery
//! pass and nothing on a line it does not know.
//!
//! The answers are split by what actually goes wrong. Cooking and candles are where most house fires
//! start; a tumble dryer is the fluff in its own filter; a boiler is built to run overnight and what
//! it wants is a flue that is checked and an alarm that works; a fridge left shut for a fortnight
//! grows mould.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 213;
const K: u32 = 34669;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 17681;
    pub const G_entry: u32 = 17682;
    pub const G_ANSWERS: u32 = 17683;
    pub const G_FIRE_TEXT: u32 = 17684;
    pub const G_LAUNDRY_TEXT: u32 = 17685;
    pub const G_DISHWASHER_TEXT: u32 = 17686;
    pub const G_CHARGE_TEXT: u32 = 17687;
    pub const G_LIGHTS_TEXT: u32 = 17688;
    pub const G_COLD_TEXT: u32 = 17689;
    pub const G_BOILER_TEXT: u32 = 17690;
    pub const G__GROUPS: u32 = 17691;
    pub const G__FIRE_WORDS: u32 = 17692;
    pub const G__IN_THE_THING: u32 = 17693;
    pub const G__AWAY: u32 = 17694;
    pub const G__LEAVES_AN_OBJECT: u32 = 17695;
    pub const G__left_on_answers_this: u32 = 17696;
    pub const G__RISK: u32 = 17697;
    pub const G__ONLY_HEATING: u32 = 17698;
    pub const G__a_heating_habit_is_not_a_risk: u32 = 17699;
    pub const G__left_on_reply: u32 = 17700;
    pub const G_ENTRIES: u32 = 17701;
}


/// False for the keeping questions that name an appliance but are not about it.
pub fn _left_on_answers_this(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_line = V::Undef;
    v_line = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o4 = rt::get(&{ let o6 = v_understood.clone(); if rt::truthy(&o6) { o6 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o4) { o4 } else { { let o1 = rt::get(&{ let o3 = v_understood.clone(); if rt::truthy(&o3) { o3 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } } } }))?)?], &[])?;
    if { let mut r7 = false;
    'g7: for x8 in rt::iter(&rt::g(n::G__IN_THE_THING))? {
    let v_phrase = x8;
    if rt::contains(&v_line, &v_phrase)? { r7 = true; break 'g7; }
    }
r7 } {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__LEAVES_AN_OBJECT), "search", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if ((rt::contains(&v_line, rt::k(K + 4 /* fridge */))? || rt::contains(&v_line, rt::k(K + 5 /* freezer */))?) && !{ let mut r9 = false;
    'g9: for x10 in rt::iter(&rt::g(n::G__AWAY))? {
    let v_w = x10;
    if rt::contains(&v_line, &v_w)? { r9 = true; break 'g9; }
    }
r9 }) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__left_on_answers_this: rt::Sig = rt::Sig { name: "_left_on_answers_this", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False for "should i leave the heating on overnight", which is the timer's question.
///
/// The boiler card is the answer to a risk question about a boiler. `heating` and `hot water`
/// are in the subject list because "is it safe to leave the heating on all night" is a real
/// line, but they are also how people ask what the timer should do - and that question has the
/// cost answer, which says the timer wins. So when `heating` is the only subject in the line
/// and nothing in it is a risk word, this row stands down.
pub fn _a_heating_habit_is_not_a_risk(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_line = V::Undef;
    v_line = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o14 = rt::get(&{ let o16 = v_understood.clone(); if rt::truthy(&o16) { o16 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o14) { o14 } else { { let o11 = rt::get(&{ let o13 = v_understood.clone(); if rt::truthy(&o13) { o13 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o11) { o11 } else { rt::k(K + 1 /*  */).clone() } } } }))?)?], &[])?;
    if { let mut r17 = false;
    'g17: for x18 in rt::iter(&rt::g(n::G__RISK))? {
    let v_word = x18;
    if rt::contains(&v_line, &v_word)? { r17 = true; break 'g17; }
    }
r17 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!{ let mut r19 = false;
    'g19: for x20 in rt::iter(&rt::g(n::G__ONLY_HEATING))? {
    let v_word = x20;
    if rt::contains(&v_line, &v_word)? { r19 = true; break 'g19; }
    }
r19 }));
}
static SIG__a_heating_habit_is_not_a_risk: rt::Sig = rt::Sig { name: "_a_heating_habit_is_not_a_risk", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The answer for the thing that is on, and the fire answer when it is anything that heats.
pub fn _left_on_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_words = V::Undef;
    let mut v_group = V::Undef;
    let mut v_text = V::Undef;
    v_line = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o24 = rt::get(&{ let o26 = v_understood.clone(); if rt::truthy(&o26) { o26 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o24) { o24 } else { { let o21 = rt::get(&{ let o23 = v_understood.clone(); if rt::truthy(&o23) { o23 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o21) { o21 } else { rt::k(K + 1 /*  */).clone() } } } }))?)?], &[])?;
    v_words = rt::b(B::set, &[{ let o27 = rt::get(&{ let o29 = v_understood.clone(); if rt::truthy(&o29) { o29 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* words */))?; if rt::truthy(&o27) { o27 } else { rt::k(K + 6).clone() } }], &[])?;
    'l31: for x30 in rt::iter(&rt::g(n::G__GROUPS))? {
        let w32 = x30;
        let u32 = rt::unpack(&w32, 2)?;
        v_group = u32[0].clone();
        v_text = u32[1].clone();
        if { let mut r33 = false;
        'g33: for x34 in rt::iter(&v_group)? {
        let v_word = x34;
        if rt::contains(&v_line, &v_word)? { r33 = true; break 'g33; }
        }
r33 } {
            if (rt::meets(&v_words, &rt::g(n::G__FIRE_WORDS))? && !rt::contains(&v_group, rt::k(K + 8 /* lights */))?) {
                return Ok(rt::g(n::G_FIRE_TEXT));
            }
            return Ok(v_text.clone());
        }
    }
    return Ok(rt::g(n::G_FIRE_TEXT));
}
static SIG__left_on_reply: rt::Sig = rt::Sig { name: "_left_on_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 9).clone());
    rt::gset(n::G_FIRE_TEXT, rt::k(K + 10).clone());
    rt::gset(n::G_LAUNDRY_TEXT, rt::k(K + 11).clone());
    rt::gset(n::G_DISHWASHER_TEXT, rt::k(K + 12).clone());
    rt::gset(n::G_CHARGE_TEXT, rt::k(K + 13).clone());
    rt::gset(n::G_LIGHTS_TEXT, rt::k(K + 14).clone());
    rt::gset(n::G_COLD_TEXT, rt::k(K + 15).clone());
    rt::gset(n::G_BOILER_TEXT, rt::k(K + 16).clone());
    rt::gset(n::G__GROUPS, V::tuple(vec![V::tuple(vec![rt::k(K + 17).clone(), rt::g_checked(n::G_COLD_TEXT, "COLD_TEXT")?]), V::tuple(vec![rt::k(K + 18).clone(), rt::g_checked(n::G_LAUNDRY_TEXT, "LAUNDRY_TEXT")?]), V::tuple(vec![rt::k(K + 19).clone(), rt::g_checked(n::G_DISHWASHER_TEXT, "DISHWASHER_TEXT")?]), V::tuple(vec![rt::k(K + 20).clone(), rt::g_checked(n::G_CHARGE_TEXT, "CHARGE_TEXT")?]), V::tuple(vec![rt::k(K + 21).clone(), rt::g_checked(n::G_LIGHTS_TEXT, "LIGHTS_TEXT")?])]));
    rt::gset(n::G__FIRE_WORDS, rt::b(B::frozenset, &[rt::k(K + 22).clone()], &[])?);
    rt::gset(n::G__IN_THE_THING, rt::k(K + 23).clone());
    rt::gset(n::G__AWAY, rt::k(K + 24).clone());
    rt::gset(n::G__LEAVES_AN_OBJECT, rt::pattern(rt::k(K + 25), &V::Int(0))?);
    rt::gset(n::G__left_on_answers_this, rt::def(&SIG__left_on_answers_this, vec![], self::_left_on_answers_this));
    rt::gset(n::G__RISK, rt::k(K + 26).clone());
    rt::gset(n::G__ONLY_HEATING, rt::k(K + 27).clone());
    rt::gset(n::G__a_heating_habit_is_not_a_risk, rt::def(&SIG__a_heating_habit_is_not_a_risk, vec![], self::_a_heating_habit_is_not_a_risk));
    rt::gset(n::G__left_on_reply, rt::def(&SIG__left_on_reply, vec![], self::_left_on_reply));
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 28 /* boiler-left-on-overnight */).clone(), rt::k(K + 29).clone(), rt::g_checked(n::G_BOILER_TEXT, "BOILER_TEXT")?, rt::k(K + 30).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_heating_habit_is_not_a_risk), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 31 /* left-on-unattended */).clone(), rt::k(K + 32).clone(), rt::g(n::G__left_on_reply), rt::k(K + 33).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__left_on_answers_this), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
