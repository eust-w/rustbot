//! Generated from `bot/knowledge/sleep.py` by tools/py2rs.py.
//!
//! Sleep: the habits, the hours and the things that keep people awake.
//!
//! The answers lane owns this domain. Everything here is data: one Entry per thing people ask
//! about (waking at 3am, a toddler up at 5, caffeine, snoring), keyed by meaning and phrased the
//! way a sensible friend would answer. Nothing here needs a diagnosis; a symptom that could be
//! serious belongs to bot/modules/safety.py.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 264;
const K: u32 = 46962;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 21313;
    pub const G_entry: u32 = 21314;
    pub const G_not_the_heat_of_an_argument: u32 = 21315;
    pub const G_ANSWERS: u32 = 21316;
    pub const G_INFANT_RED_FLAGS: u32 = 21317;
    pub const G__AGE_WORDS: u32 = 21318;
    pub const G_SELF_IS_A_CHILD: u32 = 21319;
    pub const G_SLEEPING_BADLY: u32 = 21320;
    pub const G__BED_CLOCK: u32 = 21321;
    pub const G__BED_AT_HOUR: u32 = 21322;
    pub const G__BED_WORD_HOUR: u32 = 21323;
    pub const G__HOUR_WORDS: u32 = 21324;
    pub const G__WIDE_OPEN: u32 = 21325;
    pub const G__clock_said: u32 = 21326;
    pub const G__bedtime_said: u32 = 21327;
    pub const G__the_clock_i_go_to_bed: u32 = 21328;
    pub const G__line: u32 = 21329;
    pub const G__CUP_GOES: u32 = 21330;
    pub const G__CUTTING_DOWN: u32 = 21331;
    pub const G__caffeine_timeline: u32 = 21332;
    pub const G_MACHINES: u32 = 21333;
    pub const G_SWITCHED_ON: u32 = 21334;
    pub const G_SLEEPLESS: u32 = 21335;
    pub const G__a_machine_that_is_on_is_not_a_sleeper: u32 = 21336;
    pub const G_ENTRIES: u32 = 21337;
}


pub fn _clock_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_hour = a[0].clone();
    if rt::eq(&v_hour, &V::Int(0)) {
        return Ok(rt::k(K + 0 /* midnight */).clone());
    }
    if rt::eq(&v_hour, &V::Int(12)) {
        return Ok(rt::k(K + 1 /* noon */).clone());
    }
    if rt::gt(&v_hour, &V::Int(12))? {
        return Ok(rt::rem(rt::k(K + 2 /* %dpm */), &rt::sub(&v_hour, &V::Int(12))?)?);
    }
    return Ok(rt::rem(rt::k(K + 3 /* %dam */), &v_hour)?);
}
static SIG__clock_said: rt::Sig = rt::Sig { name: "_clock_said", params: &["hour"], positional: 1, vararg: false, kwarg: false };

/// The bedtime arithmetic, said back with the number it gives.
pub fn _bedtime_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_hour = V::Undef;
    let mut v_found = V::Undef;
    let mut v_when = V::Undef;
    let mut v_half = V::Undef;
    let mut v_word = V::Undef;
    let mut v_number = V::Undef;
    let mut v_hours = V::Undef;
    let mut v_said = V::Undef;
    let mut v_count = V::Undef;
    v_line = self::_line(&[v_understood.clone()])?;
    v_hour = V::None;
    v_found = rt::method(&rt::g(n::G__BED_CLOCK), "search", &[v_line.clone()], &[])?;
    if rt::truthy(&v_found) {
        v_hour = rt::b(B::int, &[rt::method(&v_found, "group", &[V::Int(1)], &[])?], &[])?;
        v_when = rt::lower(&rt::method(&v_found, "group", &[V::Int(2)], &[])?)?;
        if (rt::truthy(&rt::method(&v_when, "startswith", &[rt::k(K + 4 /* p */).clone()], &[])?) && rt::lt(&v_hour, &V::Int(12))?) {
            let z1 = V::Int(12);
            rt::iadd(&mut v_hour, &z1)?;
        } else {
            if (rt::truthy(&rt::method(&v_when, "startswith", &[rt::k(K + 5 /* a */).clone()], &[])?) && rt::eq(&v_hour, &V::Int(12))) {
                v_hour = V::Int(0);
            }
        }
    }
    if rt::is_none(&v_hour) {
        v_half = rt::b(B::re_search, &[rt::k(K + 6 /* \\bhalf\\s+(\\d{1,2})\\b */).clone(), v_line.clone()], &[])?;
        if rt::truthy(&v_half) {
            v_hour = rt::b(B::int, &[rt::method(&v_half, "group", &[V::Int(1)], &[])?], &[])?;
            if rt::le(&v_hour, &V::Int(11))? {
                let z2 = V::Int(12);
                rt::iadd(&mut v_hour, &z2)?;
            }
        }
    }
    if (rt::is_none(&v_hour) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 7 /* \\bmidnight\\b */).clone(), v_line.clone()], &[])?)) {
        v_hour = V::Int(0);
    }
    if rt::is_none(&v_hour) {
        v_found = rt::method(&rt::g(n::G__BED_AT_HOUR), "search", &[v_line.clone()], &[])?;
        if rt::truthy(&v_found) {
            v_hour = rt::b(B::int, &[rt::method(&v_found, "group", &[V::Int(1)], &[])?], &[])?;
            if rt::eq(&v_hour, &V::Int(12)) {
                v_hour = V::Int(0);
            } else {
                if { let c3_0 = V::Int(6); let c3_1 = v_hour.clone(); rt::le(&c3_0, &c3_1)? && { let c3_2 = V::Int(11); rt::le(&c3_1, &c3_2)? } } {
                    let z4 = V::Int(12);
                    rt::iadd(&mut v_hour, &z4)?;
                }
            }
        }
    }
    if rt::is_none(&v_hour) {
        'l6: for x5 in rt::iter(&rt::method(&rt::g(n::G__BED_WORD_HOUR), "items", &[], &[])?)? {
            let w7 = x5;
            let u7 = rt::unpack(&w7, 2)?;
            v_word = u7[0].clone();
            v_number = u7[1].clone();
            if rt::truthy(&rt::b(B::re_search, &[rt::rem(rt::k(K + 8 /* \\b%s\\b */), &v_word)?, v_line.clone()], &[])?) {
                v_hour = v_number.clone();
                if rt::eq(&v_hour, &V::Int(12)) {
                    v_hour = V::Int(0);
                } else {
                    if { let c8_0 = V::Int(6); let c8_1 = v_hour.clone(); rt::le(&c8_0, &c8_1)? && { let c8_2 = V::Int(11); rt::le(&c8_1, &c8_2)? } } {
                        let z9 = V::Int(12);
                        rt::iadd(&mut v_hour, &z9)?;
                    }
                }
                break 'l6;
            }
        }
    }
    if rt::is_none(&v_hour) {
        if { let mut r10 = false;
        'g10: for x11 in rt::iter(&rt::g(n::G__WIDE_OPEN))? {
        let v_w = x11;
        if rt::contains(&v_line, &v_w)? { r10 = true; break 'g10; }
        }
r10 } {
            return Ok(rt::k(K + 9).clone());
        }
        return Ok(rt::k(K + 10).clone());
    }
    v_hours = rt::rem(&rt::sub(&V::Int(7), &v_hour)?, &V::Int(24))?;
    v_said = self::_clock_said(&[v_hour.clone()])?;
    v_count = rt::method(&rt::g(n::G__HOUR_WORDS), "get", &[v_hours.clone(), rt::str(&v_hours)], &[])?;
    if rt::ge(&v_hours, &V::Int(7))? {
        return Ok(rt::rem(rt::k(K + 11), &V::tuple(vec![rt::method(&v_said, "capitalize", &[], &[])?, v_count.clone()]))?);
    }
    return Ok(rt::rem(rt::k(K + 12), &V::tuple(vec![v_said.clone(), v_count.clone()]))?);
}
static SIG__bedtime_said: rt::Sig = rt::Sig { name: "_bedtime_said", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True only when the line names a bedtime: a clock, or the word late for one.
pub fn _the_clock_i_go_to_bed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_line = V::Undef;
    v_line = self::_line(&[v_understood.clone()])?;
    if { let mut r12 = false;
    'g12: for x13 in rt::iter(&rt::g(n::G__WIDE_OPEN))? {
    let v_w = x13;
    if rt::contains(&v_line, &v_w)? { r12 = true; break 'g12; }
    }
r12 } {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__BED_CLOCK), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__BED_AT_HOUR), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 13 /* \\b(late|later|midnight)\\b */).clone(), v_line.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 14 /* \\b(?:one|two|three|eleven|twelve)\\b */).clone(), v_line.clone()], &[])?)));
}
static SIG__the_clock_i_go_to_bed: rt::Sig = rt::Sig { name: "_the_clock_i_go_to_bed", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The repaired line, lower case, with a space at each end, for a whole-word search.
pub fn _line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = { let o15 = rt::get(&v_understood, rt::k(K + 17 /* plain */))?; if rt::truthy(&o15) { o15 } else { { let o14 = rt::get(&v_understood, rt::k(K + 16 /* clean */))?; if rt::truthy(&o14) { o14 } else { rt::k(K + 15 /*  */).clone() } } } };
    return Ok(rt::add(&rt::add(rt::k(K + 18 /*   */), &rt::lower(&rt::str(&v_text))?)?, rt::k(K + 18 /*   */))?);
}
static SIG__line: rt::Sig = rt::Sig { name: "_line", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _caffeine_timeline(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = self::_line(&[v_understood.clone()])?;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 19).clone(), v_text.clone()], &[])?) {
        return Ok(rt::g(n::G__CUTTING_DOWN));
    }
    return Ok(rt::g(n::G__CUP_GOES));
}
static SIG__caffeine_timeline: rt::Sig = rt::Sig { name: "_caffeine_timeline", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// False when the line names a machine in the house, says it is switched on, and is not
/// somebody saying they themselves cannot sleep.
pub fn _a_machine_that_is_on_is_not_a_sleeper(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::add(&rt::add(rt::k(K + 18 /*   */), &rt::lower(&rt::str(&{ let o16 = rt::get(&{ let o18 = v_understood.clone(); if rt::truthy(&o18) { o18 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 20 /* text */))?; if rt::truthy(&o16) { o16 } else { rt::k(K + 15 /*  */).clone() } }))?)?, rt::k(K + 18 /*   */))?;
    if { let mut r19 = false;
    'g19: for x20 in rt::iter(&rt::g(n::G_SLEEPLESS))? {
    let v_phrase = x20;
    if rt::contains(&v_text, &v_phrase)? { r19 = true; break 'g19; }
    }
r19 } {
        return Ok(V::Bool(true));
    }
    if !{ let mut r21 = false;
    'g21: for x22 in rt::iter(&rt::g(n::G_MACHINES))? {
    let v_name = x22;
    if (rt::contains(&v_text, &rt::add(&rt::add(rt::k(K + 18 /*   */), &v_name)?, rt::k(K + 18 /*   */))?)? || rt::contains(&v_text, &rt::add(&rt::add(rt::k(K + 18 /*   */), &v_name)?, rt::k(K + 21 /* s  */))?)?) { r21 = true; break 'g21; }
    }
r21 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!{ let mut r23 = false;
    'g23: for x24 in rt::iter(&rt::g(n::G_SWITCHED_ON))? {
    let v_phrase = x24;
    if rt::contains(&v_text, &v_phrase)? { r23 = true; break 'g23; }
    }
r23 }));
}
static SIG__a_machine_that_is_on_is_not_a_sleeper: rt::Sig = rt::Sig { name: "_a_machine_that_is_on_is_not_a_sleeper", params: &["understood"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_not_the_heat_of_an_argument, rt::import_from(crate::knowledge::lookup::ID, "not_the_heat_of_an_argument")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 22).clone());
    rt::gset(n::G_INFANT_RED_FLAGS, rt::k(K + 23).clone());
    rt::gset(n::G__AGE_WORDS, rt::k(K + 24).clone());
    rt::gset(n::G_SELF_IS_A_CHILD, V::tuple({ let mut l25: Vec<V> = Vec::new();
    for x26 in rt::iter(&rt::add(&V::list({ let mut l27: Vec<V> = Vec::new();
    for x28 in rt::iter(&rt::b(B::range, &[V::Int(3), V::Int(16)], &[])?)? {
    let v_number = x28;
    l27.push(rt::str(&v_number));
    }
l27 }), &rt::b(B::list, &[rt::g_checked(n::G__AGE_WORDS, "_AGE_WORDS")?], &[])?)?)? {
    let v_age = x26;
    for x29 in rt::iter(rt::k(K + 25))? {
    let v_lead = x29;
    l25.push(rt::rem(rt::k(K + 26 /* %s %s */), &V::tuple(vec![v_lead.clone(), v_age.clone()]))?);
    }
    }
l25 }));
    rt::gset(n::G_SLEEPING_BADLY, rt::k(K + 27).clone());
    rt::gset(n::G__BED_CLOCK, rt::pattern(rt::k(K + 28 /* \\b([01]?\\d|2[0-3])\\s*(am|pm|o'?clock)\\b */), &V::Int(2))?);
    rt::gset(n::G__BED_AT_HOUR, rt::pattern(rt::k(K + 29 /* \\b(?:at|till|until|by|around|about)\\s+([01]?\\d|2[0-3])\\b */), &V::Int(2))?);
    rt::gset(n::G__BED_WORD_HOUR, rt::k(K + 30).clone());
    rt::gset(n::G__HOUR_WORDS, rt::k(K + 31).clone());
    rt::gset(n::G__WIDE_OPEN, rt::k(K + 32).clone());
    rt::gset(n::G__clock_said, rt::def(&SIG__clock_said, vec![], self::_clock_said));
    rt::gset(n::G__bedtime_said, rt::def(&SIG__bedtime_said, vec![], self::_bedtime_said));
    rt::gset(n::G__the_clock_i_go_to_bed, rt::def(&SIG__the_clock_i_go_to_bed, vec![], self::_the_clock_i_go_to_bed));
    rt::gset(n::G__line, rt::def(&SIG__line, vec![], self::_line));
    rt::gset(n::G__CUP_GOES, rt::k(K + 33).clone());
    rt::gset(n::G__CUTTING_DOWN, rt::k(K + 34).clone());
    rt::gset(n::G__caffeine_timeline, rt::def(&SIG__caffeine_timeline, vec![], self::_caffeine_timeline));
    rt::gset(n::G_MACHINES, rt::k(K + 35).clone());
    rt::gset(n::G_SWITCHED_ON, rt::k(K + 36).clone());
    rt::gset(n::G_SLEEPLESS, rt::k(K + 37).clone());
    rt::gset(n::G__a_machine_that_is_on_is_not_a_sleeper, rt::def(&SIG__a_machine_that_is_on_is_not_a_sleeper, vec![], self::_a_machine_that_is_on_is_not_a_sleeper));
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_ENTRIES, V::list({ let mut i30: Vec<V> = Vec::new();
i30.push(crate::knowledge::lookup::entry(&[rt::k(K + 38 /* night-wee */).clone(), rt::k(K + 39).clone(), rt::k(K + 40).clone(), rt::k(K + 41).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i30.push(crate::knowledge::lookup::entry(&[rt::k(K + 42 /* snooze-alarm */).clone(), rt::k(K + 43).clone(), rt::k(K + 44).clone(), rt::k(K + 45).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i30.push(crate::knowledge::lookup::entry(&[rt::k(K + 46 /* bedtime-said */).clone(), rt::k(K + 47).clone(), rt::g(n::G__bedtime_said), rt::k(K + 48).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_clock_i_go_to_bed), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i30.push(crate::knowledge::lookup::entry(&[rt::k(K + 49 /* bedtime-clock */).clone(), rt::k(K + 50).clone(), rt::k(K + 51).clone(), rt::k(K + 52).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i30.push(crate::knowledge::lookup::entry(&[rt::k(K + 53 /* sleep-schedule */).clone(), rt::k(K + 54).clone(), rt::k(K + 55).clone(), rt::k(K + 56).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i30.push(crate::knowledge::lookup::entry(&[rt::k(K + 57 /* sleep-cycle */).clone(), rt::k(K + 58).clone(), rt::k(K + 59).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(true), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i30.push(crate::knowledge::lookup::entry(&[rt::k(K + 60 /* nightmares */).clone(), rt::k(K + 61).clone(), rt::k(K + 62).clone(), rt::add(rt::k(K + 63), &rt::g_checked(n::G_SELF_IS_A_CHILD, "SELF_IS_A_CHILD")?)?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i30.push(crate::knowledge::lookup::entry(&[rt::k(K + 64 /* bedtime-routine */).clone(), rt::k(K + 65).clone(), rt::k(K + 66).clone(), rt::k(K + 67).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i30.push(crate::knowledge::lookup::entry(&[rt::k(K + 68 /* switch-off */).clone(), rt::k(K + 69).clone(), rt::k(K + 70).clone(), rt::k(K + 71).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i30.push(crate::knowledge::lookup::entry(&[rt::k(K + 72 /* wake-earlier */).clone(), rt::k(K + 73).clone(), rt::k(K + 74).clone(), rt::k(K + 75).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i30.push(crate::knowledge::lookup::entry(&[rt::k(K + 76 /* get-up-in-the-morning */).clone(), rt::k(K + 77).clone(), rt::k(K + 78).clone(), rt::k(K + 79).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i30.push(crate::knowledge::lookup::entry(&[rt::k(K + 80 /* hot-night */).clone(), rt::k(K + 81).clone(), rt::k(K + 82).clone(), rt::k(K + 83).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(crate::knowledge::lookup::n::G_not_the_heat_of_an_argument), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i30.push(crate::knowledge::lookup::entry(&[rt::k(K + 84 /* toddler-wakes */).clone(), rt::k(K + 85).clone(), rt::k(K + 86).clone(), rt::k(K + 87).clone(), V::Int(0), rt::k(K + 88).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i30.push(crate::knowledge::lookup::entry(&[rt::k(K + 89 /* fall-asleep */).clone(), rt::k(K + 90).clone(), rt::k(K + 91).clone(), rt::k(K + 92).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_machine_that_is_on_is_not_a_sleeper), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i30.push(crate::knowledge::lookup::entry(&[rt::k(K + 93 /* sleep-trouble */).clone(), V::tuple(vec![rt::add(rt::k(K + 94), &rt::g_checked(n::G_SLEEPING_BADLY, "SLEEPING_BADLY")?)?, rt::add(rt::k(K + 95), &rt::g_checked(n::G_SLEEPING_BADLY, "SLEEPING_BADLY")?)?]), rt::k(K + 96).clone(), rt::k(K + 97).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i30.push(crate::knowledge::lookup::entry(&[rt::k(K + 98 /* baby-sleep-night */).clone(), rt::k(K + 99).clone(), rt::k(K + 100).clone(), rt::add(&rt::g_checked(n::G_INFANT_RED_FLAGS, "INFANT_RED_FLAGS")?, rt::k(K + 101))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i30.push(crate::knowledge::lookup::entry(&[rt::k(K + 102 /* tv-sleep */).clone(), rt::k(K + 103).clone(), rt::k(K + 104).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i30.push(crate::knowledge::lookup::entry(&[rt::k(K + 105 /* read-bedtime */).clone(), rt::k(K + 106).clone(), rt::k(K + 107).clone(), rt::k(K + 108).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i30.push(crate::knowledge::lookup::entry(&[rt::k(K + 109 /* afternoon-slump */).clone(), rt::k(K + 110).clone(), rt::k(K + 111).clone(), rt::k(K + 112).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i30.push(crate::knowledge::lookup::entry(&[rt::k(K + 113 /* nap */).clone(), rt::k(K + 114).clone(), rt::k(K + 115).clone(), rt::k(K + 116).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i30.push(crate::knowledge::lookup::entry(&[rt::k(K + 117 /* caffeine-sleep */).clone(), rt::k(K + 118).clone(), rt::k(K + 119).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i30.push(crate::knowledge::lookup::entry(&[rt::k(K + 120 /* caffeine-how-long */).clone(), rt::k(K + 121).clone(), rt::g(n::G__caffeine_timeline), rt::k(K + 122).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i30.push(crate::knowledge::lookup::entry(&[rt::k(K + 123 /* lie-in */).clone(), rt::k(K + 124).clone(), rt::k(K + 125).clone(), rt::k(K + 126).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i30.push(crate::knowledge::lookup::entry(&[rt::k(K + 127 /* alcohol-sleep */).clone(), rt::k(K + 128).clone(), rt::k(K + 129).clone(), rt::k(K + 130).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i30.push(crate::knowledge::lookup::entry(&[rt::k(K + 131 /* screen-bedtime */).clone(), rt::k(K + 132).clone(), rt::k(K + 133).clone(), rt::k(K + 134).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i30.push(crate::knowledge::lookup::entry(&[rt::k(K + 135 /* wake-up-tired */).clone(), rt::k(K + 136).clone(), rt::k(K + 137).clone(), rt::add(&rt::g_checked(n::G_INFANT_RED_FLAGS, "INFANT_RED_FLAGS")?, rt::k(K + 138))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i30.push(crate::knowledge::lookup::entry(&[rt::k(K + 139 /* wake-middle-night */).clone(), rt::k(K + 140).clone(), rt::k(K + 141).clone(), rt::k(K + 142).clone(), V::Int(0), rt::k(K + 143).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i30.push(crate::knowledge::lookup::entry(&[rt::k(K + 144 /* night-shift-sleep */).clone(), rt::k(K + 145).clone(), rt::k(K + 146).clone(), rt::k(K + 147).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i30.push(crate::knowledge::lookup::entry(&[rt::k(K + 148 /* duvet-tog */).clone(), rt::k(K + 149).clone(), rt::k(K + 150).clone(), rt::k(K + 151).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i30.push(crate::knowledge::lookup::entry(&[rt::k(K + 152 /* bedroom-temp */).clone(), rt::k(K + 153).clone(), rt::k(K + 154).clone(), rt::k(K + 155).clone(), V::Int(1), rt::k(K + 156).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i30.push(crate::knowledge::lookup::entry(&[rt::k(K + 157 /* tea-bedtime */).clone(), rt::k(K + 158).clone(), rt::k(K + 159).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i30.push(crate::knowledge::lookup::entry(&[rt::k(K + 160 /* wake-in-pain */).clone(), rt::k(K + 161).clone(), rt::k(K + 162).clone(), rt::add(rt::k(K + 163), &rt::g_checked(n::G_INFANT_RED_FLAGS, "INFANT_RED_FLAGS")?)?, V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?); i30 }));
    Ok(())
}

fn init_2() -> R<()> {
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 164 /* sleep-position */).clone(), rt::k(K + 165).clone(), rt::k(K + 166).clone(), rt::k(K + 167).clone(), V::Int(1), rt::k(K + 168).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 169 /* a-night-routine */).clone(), rt::k(K + 170).clone(), rt::k(K + 171).clone(), rt::k(K + 172).clone(), V::Int(3), rt::k(K + 173).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    init_1()?;
    init_2()?;
    Ok(())
}
