//! Generated from `bot/knowledge/bikes.py` by tools/py2rs.py.
//!
//! Bicycles: the everyday jobs and noises people ask about.
//!
//! The answers lane owns this domain. Entries are keyed by the part and the problem (the
//! puncture, the chain skipping, the brakes rubbing) rather than by wording, so the same fact
//! answers "my bike tyre keeps going flat" and "how do I fix a puncture".
//!
//! Why its own domain: a bicycle is not a car. A car tyre has a tread minimum and a bike tyre
//! has not, a car chain is a cam belt, and the pressure numbers are ten times apart, so
//! cars.py keeps two wheels out with NOT_BIKE and this table answers them. Motorbikes are left
//! alone: a motorbike is a motor vehicle with a battery, a chain drive and a licence, and the
//! car answers are closer to it than these are.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 134;
const K: u32 = 10489;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 11033;
    pub const G__entry: u32 = 11034;
    pub const G_ANSWERS: u32 = 11035;
    pub const G__IS_A_BIKE: u32 = 11036;
    pub const G__NOT_A_TYRE: u32 = 11037;
    pub const G__NOT_A_TYRE_PRICE: u32 = 11038;
    pub const G__A_HURT_PART: u32 = 11039;
    pub const G__NOT_A_BIKE: u32 = 11040;
    pub const G__IS_AN_EBIKE: u32 = 11041;
    pub const G__NOT_AN_EBIKE: u32 = 11042;
    pub const G__CARRYING: u32 = 11043;
    pub const G__bike: u32 = 11044;
    pub const G__BIKE_PACK_FAULT: u32 = 11045;
    pub const G__BIKE_PACK_PRICE: u32 = 11046;
    pub const G__BIKE_PACK_RANGE: u32 = 11047;
    pub const G__BIKE_PACK_LIFE: u32 = 11048;
    pub const G__BIKE_PACK_CARE: u32 = 11049;
    pub const G__PRICE_ASK: u32 = 11050;
    pub const G__RANGE_ASK: u32 = 11051;
    pub const G__LIFE_ASK: u32 = 11052;
    pub const G__bike_battery: u32 = 11053;
    pub const G__bike_battery_earlier: u32 = 11054;
    pub const G__BIKE_WEAR_ANY: u32 = 11055;
    pub const G__BIKE_WEAR_HOT: u32 = 11056;
    pub const G__HOT_WEATHER: u32 = 11057;
    pub const G__HOT_WEATHER_RE: u32 = 11058;
    pub const G__bike_wear: u32 = 11059;
    pub const G_BIKE_SERVICE: u32 = 11060;
    pub const G_BIKE_SERVICE_WHEN: u32 = 11061;
    pub const G__BIKE_SERVICE_SAID: u32 = 11062;
    pub const G__BIKE_SERVICE_WHEN_SAID: u32 = 11063;
    pub const G__BIKE_SERVICE_PRICE_SAID: u32 = 11064;
    pub const G__BIKE_SERVICE_WHEN_BIAS: u32 = 11065;
    pub const G__BIKE_SERVICE_AVOID: u32 = 11066;
    pub const G__BAR_WORDS: u32 = 11067;
    pub const G__SEAT_WORDS: u32 = 11068;
    pub const G__A_BAR_NAMED: u32 = 11069;
    pub const G__BAR_CHOICE: u32 = 11070;
    pub const G__BAR_MOVE: u32 = 11071;
    pub const G_WHICH_BARS: u32 = 11072;
    pub const G_MOVING_BARS: u32 = 11073;
    pub const G__bike_fit: u32 = 11074;
    pub const G_SADDLE_FIRST: u32 = 11075;
    pub const G_ENTRIES: u32 = 11076;
}


/// The problem's own words. The bicycle itself is the entry's `ask`, which is a hard yes/no.
pub fn _bike(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_needs = a[0].clone();
    return Ok(rt::b(B::tuple, &[v_needs.clone()], &[])?);
}
static SIG__bike: rt::Sig = rt::Sig { name: "_bike", params: &["needs"], positional: 1, vararg: false, kwarg: false };

/// The pack answer the line asked for: a price, a range, a life, or what to do about a fault.
pub fn _bike_battery(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    v_clean = rt::lower(&{ let o1 = rt::get(&v_understood, rt::k(K + 1 /* clean */))?; if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } })?;
    if { let mut r2 = false;
    'g2: for x3 in rt::iter(&rt::g(n::G__PRICE_ASK))? {
    let v_word = x3;
    if rt::contains(&v_clean, &v_word)? { r2 = true; break 'g2; }
    }
r2 } {
        return Ok(rt::method(rt::k(K + 2 /*   */), "join", &[V::tuple(vec![rt::g(n::G__BIKE_PACK_PRICE), rt::g(n::G__BIKE_PACK_RANGE), rt::g(n::G__BIKE_PACK_CARE)])], &[])?);
    }
    if { let mut r4 = false;
    'g4: for x5 in rt::iter(&rt::g(n::G__RANGE_ASK))? {
    let v_word = x5;
    if rt::contains(&v_clean, &v_word)? { r4 = true; break 'g4; }
    }
r4 } {
        return Ok(rt::method(rt::k(K + 2 /*   */), "join", &[V::tuple(vec![rt::g(n::G__BIKE_PACK_RANGE), rt::g(n::G__BIKE_PACK_LIFE), rt::g(n::G__BIKE_PACK_PRICE)])], &[])?);
    }
    if { let mut r6 = false;
    'g6: for x7 in rt::iter(&rt::g(n::G__LIFE_ASK))? {
    let v_word = x7;
    if rt::contains(&v_clean, &v_word)? { r6 = true; break 'g6; }
    }
r6 } {
        return Ok(rt::method(rt::k(K + 2 /*   */), "join", &[V::tuple(vec![rt::g(n::G__BIKE_PACK_LIFE), rt::g(n::G__BIKE_PACK_PRICE), rt::g(n::G__BIKE_PACK_CARE)])], &[])?);
    }
    return Ok(rt::g(n::G__BIKE_PACK_FAULT));
}
static SIG__bike_battery: rt::Sig = rt::Sig { name: "_bike_battery", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The same answers for a follow-up, only while the chat is still about a bicycle.
///
/// The line may name the bike itself ("how long does an ebike battery last") or leave it to the
/// turn before ("and how much is a new battery"); either way the bike is the subject. A line
/// with no bicycle in it or before it stands the entry down, and the phone keeps its own card.
pub fn _bike_battery_earlier(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_one = V::Undef;
    v_said = V::list(vec![rt::str(&{ let o8 = rt::get(&{ let o10 = v_understood.clone(); if rt::truthy(&o10) { o10 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* clean */))?; if rt::truthy(&o8) { o8 } else { rt::k(K + 0 /*  */).clone() } })]);
    'l15: for x11 in rt::iter(&{ let o12 = rt::get(&{ let o14 = v_memory.clone(); if rt::truthy(&o14) { o14 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* turns */))?; if rt::truthy(&o12) { o12 } else { V::list(vec![]) } })? {
        v_one = x11;
        if rt::isa(&v_one, &[B::dict]) {
            let _ = rt::method(&v_said, "append", &[rt::str(&{ let o16 = rt::get(&v_one, rt::k(K + 4 /* user */))?; if rt::truthy(&o16) { o16 } else { rt::k(K + 0 /*  */).clone() } })], &[])?;
        }
    }
    v_said = rt::lower(&rt::method(rt::k(K + 2 /*   */), "join", &[v_said.clone()], &[])?)?;
    if !{ let mut r17 = false;
    'g17: for x18 in rt::iter(&rt::g(n::G__IS_A_BIKE))? {
    let v_word = x18;
    if rt::contains(&v_said, &v_word)? { r17 = true; break 'g17; }
    }
r17 } {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(self::_bike_battery(&[v_memory.clone(), v_understood.clone()])?);
}
static SIG__bike_battery_earlier: rt::Sig = rt::Sig { name: "_bike_battery_earlier", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The clothes for the day: the same answer, with the hot one when the line names one.
pub fn _bike_wear(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    v_clean = rt::lower(&{ let o19 = rt::get(&v_understood, rt::k(K + 1 /* clean */))?; if rt::truthy(&o19) { o19 } else { rt::k(K + 0 /*  */).clone() } })?;
    if rt::truthy(&rt::method(&rt::g(n::G__HOT_WEATHER_RE), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::g(n::G__BIKE_WEAR_HOT));
    }
    return Ok(rt::g(n::G__BIKE_WEAR_ANY));
}
static SIG__bike_wear: rt::Sig = rt::Sig { name: "_bike_wear", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Which bars to get, how to move the bars you have, or the saddle first.
pub fn _bike_fit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_reading = V::Undef;
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    let mut v_names_bars = V::Undef;
    let mut v_names_seat = V::Undef;
    v_reading = { let o21 = v_understood.clone(); if rt::truthy(&o21) { o21 } else { V::dict(rt::Dict::default()) } };
    v_said = rt::lower(&rt::str(&{ let o23 = rt::get(&v_reading, rt::k(K + 1 /* clean */))?; if rt::truthy(&o23) { o23 } else { { let o22 = rt::get(&v_reading, rt::k(K + 5 /* text */))?; if rt::truthy(&o22) { o22 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    if !rt::truthy(&v_said) {
        v_said = rt::lower(&rt::join(rt::k(K + 2 /*   */), { let mut l24: Vec<V> = Vec::new();
        for x25 in rt::iter(&{ let o26 = rt::get(&v_reading, rt::k(K + 7 /* words */))?; if rt::truthy(&o26) { o26 } else { rt::k(K + 6).clone() } })? {
        let v_one = x25;
        l24.push(rt::str(&v_one));
        }
l24 })?)?;
    }
    v_words = V::set({ let mut t27 = rt::Set::default();
    for x28 in rt::iter(&{ let o29 = rt::get(&v_reading, rt::k(K + 7 /* words */))?; if rt::truthy(&o29) { o29 } else { rt::k(K + 6).clone() } })? {
    let v_one = x28;
    let y27 = rt::lower(&rt::str(&v_one))?;
    rt::set_put(&mut t27, y27)?;
    }
t27 });
    v_names_bars = V::Bool((rt::meets(&v_words, &rt::g(n::G__BAR_WORDS))? || rt::truthy(&rt::method(&rt::g(n::G__A_BAR_NAMED), "search", &[v_said.clone()], &[])?)));
    v_names_seat = V::Bool(rt::meets(&v_words, &rt::g(n::G__SEAT_WORDS))?);
    if (rt::truthy(&v_names_bars) && !rt::truthy(&v_names_seat)) {
        if (rt::truthy(&rt::method(&rt::g(n::G__BAR_MOVE), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__BAR_CHOICE), "search", &[v_said.clone()], &[])?)) {
            return Ok(rt::g(n::G_MOVING_BARS));
        }
        return Ok(rt::g(n::G_WHICH_BARS));
    }
    return Ok(rt::g(n::G_SADDLE_FIRST));
}
static SIG__bike_fit: rt::Sig = rt::Sig { name: "_bike_fit", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G__entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 8).clone());
    rt::gset(n::G__IS_A_BIKE, rt::k(K + 9).clone());
    rt::gset(n::G__NOT_A_TYRE, rt::k(K + 10).clone());
    rt::gset(n::G__NOT_A_TYRE_PRICE, V::tuple({ let mut l30: Vec<V> = Vec::new();
    for x31 in rt::iter(&rt::g_checked(n::G__NOT_A_TYRE, "_NOT_A_TYRE")?)? {
    let v_word = x31;
    if !!rt::contains(rt::k(K + 11), &v_word)? { continue; }
    l30.push(v_word.clone());
    }
l30 }));
    rt::gset(n::G__A_HURT_PART, rt::k(K + 12).clone());
    rt::gset(n::G__NOT_A_BIKE, rt::k(K + 13).clone());
    rt::gset(n::G__IS_AN_EBIKE, rt::k(K + 14).clone());
    rt::gset(n::G__NOT_AN_EBIKE, rt::k(K + 15).clone());
    rt::gset(n::G__CARRYING, rt::k(K + 16).clone());
    rt::gset(n::G__bike, rt::def(&SIG__bike, vec![], self::_bike));
    rt::gset(n::G__BIKE_PACK_FAULT, rt::k(K + 17).clone());
    rt::gset(n::G__BIKE_PACK_PRICE, rt::k(K + 18).clone());
    rt::gset(n::G__BIKE_PACK_RANGE, rt::k(K + 19).clone());
    rt::gset(n::G__BIKE_PACK_LIFE, rt::k(K + 20).clone());
    rt::gset(n::G__BIKE_PACK_CARE, rt::k(K + 21).clone());
    rt::gset(n::G__PRICE_ASK, rt::k(K + 22).clone());
    rt::gset(n::G__RANGE_ASK, rt::k(K + 23).clone());
    rt::gset(n::G__LIFE_ASK, rt::k(K + 24).clone());
    rt::gset(n::G__bike_battery, rt::def(&SIG__bike_battery, vec![], self::_bike_battery));
    rt::gset(n::G__bike_battery_earlier, rt::def(&SIG__bike_battery_earlier, vec![], self::_bike_battery_earlier));
    rt::gset(n::G__BIKE_WEAR_ANY, rt::k(K + 25).clone());
    rt::gset(n::G__BIKE_WEAR_HOT, rt::k(K + 26).clone());
    rt::gset(n::G__HOT_WEATHER, rt::k(K + 27).clone());
    rt::gset(n::G__HOT_WEATHER_RE, rt::pattern(&rt::add(&rt::add(rt::k(K + 28 /* \\b(?: */), &rt::method(rt::k(K + 29 /* | */), "join", &[rt::g_checked(n::G__HOT_WEATHER, "_HOT_WEATHER")?], &[])?)?, rt::k(K + 30 /* )\\b */))?, &V::Int(0))?);
    rt::gset(n::G__bike_wear, rt::def(&SIG__bike_wear, vec![], self::_bike_wear));
    rt::gset(n::G_BIKE_SERVICE, rt::k(K + 31).clone());
    rt::gset(n::G_BIKE_SERVICE_WHEN, rt::k(K + 32).clone());
    rt::gset(n::G__BIKE_SERVICE_SAID, rt::k(K + 33).clone());
    rt::gset(n::G__BIKE_SERVICE_WHEN_SAID, rt::k(K + 34).clone());
    rt::gset(n::G__BIKE_SERVICE_PRICE_SAID, rt::k(K + 35).clone());
    rt::gset(n::G__BIKE_SERVICE_WHEN_BIAS, V::Int(4));
    rt::gset(n::G__BIKE_SERVICE_AVOID, rt::k(K + 36).clone());
    rt::gset(n::G__BAR_WORDS, rt::b(B::frozenset, &[rt::k(K + 37).clone()], &[])?);
    rt::gset(n::G__SEAT_WORDS, rt::b(B::frozenset, &[rt::k(K + 38).clone()], &[])?);
    rt::gset(n::G__A_BAR_NAMED, rt::pattern(rt::k(K + 39 /* \\bbars?\\b|\\bhandlebars?\\b */), &V::Int(2))?);
    rt::gset(n::G__BAR_CHOICE, rt::pattern(rt::k(K + 40), &V::Int(0))?);
    rt::gset(n::G__BAR_MOVE, rt::pattern(rt::k(K + 41), &V::Int(0))?);
    rt::gset(n::G_WHICH_BARS, rt::k(K + 42).clone());
    rt::gset(n::G_MOVING_BARS, rt::k(K + 43).clone());
    rt::gset(n::G__bike_fit, rt::def(&SIG__bike_fit, vec![], self::_bike_fit));
    rt::gset(n::G_SADDLE_FIRST, rt::k(K + 44).clone());
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_ENTRIES, V::list({ let mut i32: Vec<V> = Vec::new();
i32.push(crate::knowledge::lookup::entry(&[rt::k(K + 45 /* bike-puncture */).clone(), V::tuple(vec![rt::k(K + 46).clone(), self::_bike(&[rt::k(K + 47).clone()])?]), rt::k(K + 48).clone(), rt::add(&rt::g_checked(n::G__NOT_A_BIKE, "_NOT_A_BIKE")?, &rt::g_checked(n::G__NOT_A_TYRE, "_NOT_A_TYRE")?)?, V::Int(2), rt::g_checked(n::G__IS_A_BIKE, "_IS_A_BIKE")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i32.push(crate::knowledge::lookup::entry(&[rt::k(K + 49 /* bike-puncture-price */).clone(), V::tuple(vec![rt::k(K + 50).clone(), self::_bike(&[rt::k(K + 51).clone()])?]), rt::k(K + 52).clone(), rt::add(&rt::g_checked(n::G__NOT_A_BIKE, "_NOT_A_BIKE")?, &rt::g_checked(n::G__NOT_A_TYRE_PRICE, "_NOT_A_TYRE_PRICE")?)?, V::Int(2), rt::g_checked(n::G__IS_A_BIKE, "_IS_A_BIKE")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i32.push(crate::knowledge::lookup::entry(&[rt::k(K + 53 /* bike-tyre-price */).clone(), V::tuple(vec![rt::k(K + 54).clone(), self::_bike(&[rt::k(K + 55).clone()])?]), rt::k(K + 56).clone(), rt::add(&rt::g_checked(n::G__NOT_A_BIKE, "_NOT_A_BIKE")?, &rt::g_checked(n::G__NOT_A_TYRE, "_NOT_A_TYRE")?)?, V::Int(2), rt::g_checked(n::G__IS_A_BIKE, "_IS_A_BIKE")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i32.push(crate::knowledge::lookup::entry(&[rt::k(K + 57 /* bike-tyre-pressure */).clone(), V::tuple(vec![rt::k(K + 58).clone(), self::_bike(&[rt::k(K + 59).clone()])?]), rt::k(K + 60).clone(), rt::g_checked(n::G__NOT_A_BIKE, "_NOT_A_BIKE")?, V::Int(2), rt::g_checked(n::G__IS_A_BIKE, "_IS_A_BIKE")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i32.push(crate::knowledge::lookup::entry(&[rt::k(K + 61 /* bike-battery */).clone(), V::tuple(vec![rt::k(K + 62).clone(), self::_bike(&[rt::k(K + 63).clone()])?]), rt::g(n::G__bike_battery), rt::add(&rt::g_checked(n::G__NOT_A_BIKE, "_NOT_A_BIKE")?, rt::k(K + 64))?, V::Int(2), rt::g_checked(n::G__IS_A_BIKE, "_IS_A_BIKE")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i32.push(crate::knowledge::lookup::entry(&[rt::k(K + 65 /* bike-battery-follow-up */).clone(), rt::k(K + 66).clone(), rt::g(n::G__bike_battery_earlier), rt::g_checked(n::G__NOT_A_BIKE, "_NOT_A_BIKE")?, V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i32.push(crate::knowledge::lookup::entry(&[rt::k(K + 67 /* bike-chain-slip */).clone(), V::tuple(vec![rt::k(K + 68).clone(), self::_bike(&[rt::k(K + 69).clone()])?]), rt::k(K + 70).clone(), rt::add(&rt::g_checked(n::G__NOT_A_BIKE, "_NOT_A_BIKE")?, rt::k(K + 71))?, V::Int(2), rt::g_checked(n::G__IS_A_BIKE, "_IS_A_BIKE")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i32.push(crate::knowledge::lookup::entry(&[rt::k(K + 72 /* bike-chain-clean */).clone(), V::tuple(vec![rt::k(K + 73).clone(), self::_bike(&[rt::k(K + 74).clone()])?]), rt::k(K + 75).clone(), rt::g_checked(n::G__NOT_A_BIKE, "_NOT_A_BIKE")?, V::Int(2), rt::g_checked(n::G__IS_A_BIKE, "_IS_A_BIKE")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i32.push(crate::knowledge::lookup::entry(&[rt::k(K + 76 /* bike-gears */).clone(), V::tuple(vec![rt::k(K + 77).clone(), self::_bike(&[rt::k(K + 78).clone()])?]), rt::k(K + 79).clone(), rt::g_checked(n::G__NOT_A_BIKE, "_NOT_A_BIKE")?, V::Int(2), rt::g_checked(n::G__IS_A_BIKE, "_IS_A_BIKE")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i32.push(crate::knowledge::lookup::entry(&[rt::k(K + 80 /* bike-brakes-rub */).clone(), V::tuple(vec![rt::k(K + 81).clone(), self::_bike(&[rt::k(K + 82).clone()])?]), rt::k(K + 83).clone(), rt::g_checked(n::G__NOT_A_BIKE, "_NOT_A_BIKE")?, V::Int(2), rt::g_checked(n::G__IS_A_BIKE, "_IS_A_BIKE")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i32.push(crate::knowledge::lookup::entry(&[rt::k(K + 84 /* bike-brake-cable */).clone(), V::tuple(vec![rt::k(K + 85).clone(), self::_bike(&[rt::k(K + 86).clone()])?]), rt::k(K + 87).clone(), rt::add(&rt::g_checked(n::G__NOT_A_BIKE, "_NOT_A_BIKE")?, rt::k(K + 88))?, V::Int(3), rt::g_checked(n::G__IS_A_BIKE, "_IS_A_BIKE")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i32.push(crate::knowledge::lookup::entry(&[rt::k(K + 89 /* bike-helmet */).clone(), V::tuple(vec![rt::k(K + 90).clone(), self::_bike(&[rt::k(K + 91).clone()])?]), rt::k(K + 92).clone(), rt::g_checked(n::G__NOT_A_BIKE, "_NOT_A_BIKE")?, V::Int(2), rt::g_checked(n::G__IS_A_BIKE, "_IS_A_BIKE")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i32.push(crate::knowledge::lookup::entry(&[rt::k(K + 93 /* bike-helmet-wear */).clone(), V::tuple(vec![rt::k(K + 94).clone(), self::_bike(&[rt::k(K + 95).clone()])?]), rt::k(K + 96).clone(), rt::add(&rt::g_checked(n::G__NOT_A_BIKE, "_NOT_A_BIKE")?, rt::k(K + 97))?, V::Int(2), rt::g_checked(n::G__IS_A_BIKE, "_IS_A_BIKE")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i32.push(crate::knowledge::lookup::entry(&[rt::k(K + 98 /* bike-carry-a-child */).clone(), V::tuple(vec![rt::g_checked(n::G__CARRYING, "_CARRYING")?, self::_bike(&[rt::k(K + 99).clone()])?]), rt::k(K + 100).clone(), rt::add(&rt::g_checked(n::G__NOT_A_BIKE, "_NOT_A_BIKE")?, rt::k(K + 101))?, V::Int(3), rt::g_checked(n::G__IS_A_BIKE, "_IS_A_BIKE")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i32.push(crate::knowledge::lookup::entry(&[rt::k(K + 102 /* bike-child-seat */).clone(), V::tuple(vec![rt::k(K + 103).clone(), self::_bike(&[rt::k(K + 104).clone()])?]), rt::k(K + 105).clone(), rt::add(&rt::add(&rt::add(&rt::g_checked(n::G__NOT_A_BIKE, "_NOT_A_BIKE")?, &rt::g_checked(n::G__CARRYING, "_CARRYING")?)?, rt::k(K + 106))?, &rt::g_checked(n::G__A_HURT_PART, "_A_HURT_PART")?)?, V::Int(2), rt::g_checked(n::G__IS_A_BIKE, "_IS_A_BIKE")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i32.push(crate::knowledge::lookup::entry(&[rt::k(K + 107 /* bike-lock */).clone(), V::tuple(vec![rt::k(K + 108).clone(), self::_bike(&[rt::k(K + 109).clone()])?]), rt::k(K + 110).clone(), rt::add(&rt::g_checked(n::G__NOT_A_BIKE, "_NOT_A_BIKE")?, rt::k(K + 111))?, V::Int(2), rt::g_checked(n::G__IS_A_BIKE, "_IS_A_BIKE")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i32.push(crate::knowledge::lookup::entry(&[rt::k(K + 112 /* bike-clicking */).clone(), V::tuple(vec![rt::k(K + 113).clone(), self::_bike(&[rt::k(K + 114).clone()])?]), rt::k(K + 115).clone(), rt::g_checked(n::G__NOT_A_BIKE, "_NOT_A_BIKE")?, V::Int(2), rt::g_checked(n::G__IS_A_BIKE, "_IS_A_BIKE")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i32.push(crate::knowledge::lookup::entry(&[rt::k(K + 116 /* bike-setup */).clone(), V::tuple(vec![rt::k(K + 117).clone(), self::_bike(&[rt::k(K + 118).clone()])?]), rt::g(n::G__bike_fit), rt::add(&rt::g_checked(n::G__NOT_A_BIKE, "_NOT_A_BIKE")?, rt::k(K + 119))?, V::Int(2), rt::g_checked(n::G__IS_A_BIKE, "_IS_A_BIKE")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i32.push(crate::knowledge::lookup::entry(&[rt::k(K + 120 /* bike-service */).clone(), V::tuple(vec![rt::g_checked(n::G__BIKE_SERVICE_SAID, "_BIKE_SERVICE_SAID")?, self::_bike(&[rt::g_checked(n::G__BIKE_SERVICE_PRICE_SAID, "_BIKE_SERVICE_PRICE_SAID")?])?]), rt::g_checked(n::G_BIKE_SERVICE, "BIKE_SERVICE")?, rt::add(&rt::g_checked(n::G__NOT_A_BIKE, "_NOT_A_BIKE")?, &rt::g_checked(n::G__BIKE_SERVICE_AVOID, "_BIKE_SERVICE_AVOID")?)?, V::Int(2), rt::g_checked(n::G__IS_A_BIKE, "_IS_A_BIKE")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i32.push(crate::knowledge::lookup::entry(&[rt::k(K + 121 /* bike-service-when */).clone(), V::tuple(vec![rt::g_checked(n::G__BIKE_SERVICE_SAID, "_BIKE_SERVICE_SAID")?, self::_bike(&[rt::g_checked(n::G__BIKE_SERVICE_WHEN_SAID, "_BIKE_SERVICE_WHEN_SAID")?])?]), rt::g_checked(n::G_BIKE_SERVICE_WHEN, "BIKE_SERVICE_WHEN")?, rt::add(&rt::g_checked(n::G__NOT_A_BIKE, "_NOT_A_BIKE")?, &rt::g_checked(n::G__BIKE_SERVICE_AVOID, "_BIKE_SERVICE_AVOID")?)?, rt::g_checked(n::G__BIKE_SERVICE_WHEN_BIAS, "_BIKE_SERVICE_WHEN_BIAS")?, rt::g_checked(n::G__IS_A_BIKE, "_IS_A_BIKE")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i32.push(crate::knowledge::lookup::entry(&[rt::k(K + 122 /* bike-exercise */).clone(), V::tuple(vec![rt::k(K + 123).clone(), self::_bike(&[rt::k(K + 124).clone()])?]), rt::k(K + 125).clone(), rt::g_checked(n::G__NOT_A_BIKE, "_NOT_A_BIKE")?, V::Int(2), rt::g_checked(n::G__IS_A_BIKE, "_IS_A_BIKE")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i32.push(crate::knowledge::lookup::entry(&[rt::k(K + 126 /* ebike-worth-it */).clone(), V::tuple(vec![rt::g_checked(n::G__IS_AN_EBIKE, "_IS_AN_EBIKE")?, rt::k(K + 127).clone()]), rt::k(K + 128).clone(), rt::add(&rt::g_checked(n::G__NOT_AN_EBIKE, "_NOT_AN_EBIKE")?, rt::k(K + 129))?, V::Int(3), rt::g_checked(n::G__IS_AN_EBIKE, "_IS_AN_EBIKE")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i32.push(crate::knowledge::lookup::entry(&[rt::k(K + 130 /* ebike-rules */).clone(), V::tuple(vec![rt::g_checked(n::G__IS_AN_EBIKE, "_IS_AN_EBIKE")?, rt::k(K + 131).clone()]), rt::k(K + 132).clone(), rt::add(&rt::g_checked(n::G__NOT_AN_EBIKE, "_NOT_AN_EBIKE")?, rt::k(K + 133))?, V::Int(4), rt::g_checked(n::G__IS_AN_EBIKE, "_IS_AN_EBIKE")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i32.push(crate::knowledge::lookup::entry(&[rt::k(K + 134 /* ebike-exercise */).clone(), V::tuple(vec![rt::g_checked(n::G__IS_AN_EBIKE, "_IS_AN_EBIKE")?, rt::k(K + 135).clone()]), rt::k(K + 136).clone(), rt::g_checked(n::G__NOT_AN_EBIKE, "_NOT_AN_EBIKE")?, V::Int(4), rt::g_checked(n::G__IS_AN_EBIKE, "_IS_AN_EBIKE")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i32.push(crate::knowledge::lookup::entry(&[rt::k(K + 137 /* ebike-charge-cost */).clone(), V::tuple(vec![rt::g_checked(n::G__IS_AN_EBIKE, "_IS_AN_EBIKE")?, rt::k(K + 138).clone()]), rt::k(K + 139).clone(), rt::add(&rt::g_checked(n::G__NOT_AN_EBIKE, "_NOT_AN_EBIKE")?, rt::k(K + 140))?, V::Int(4), rt::g_checked(n::G__IS_AN_EBIKE, "_IS_AN_EBIKE")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i32.push(crate::knowledge::lookup::entry(&[rt::k(K + 141 /* ebike-price */).clone(), V::tuple(vec![rt::g_checked(n::G__IS_AN_EBIKE, "_IS_AN_EBIKE")?, rt::k(K + 142).clone()]), rt::k(K + 143).clone(), rt::add(&rt::g_checked(n::G__NOT_AN_EBIKE, "_NOT_AN_EBIKE")?, rt::k(K + 144))?, V::Int(4), rt::g_checked(n::G__IS_AN_EBIKE, "_IS_AN_EBIKE")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i32.push(crate::knowledge::lookup::entry(&[rt::k(K + 145 /* ebike-charge-time */).clone(), V::tuple(vec![rt::g_checked(n::G__IS_AN_EBIKE, "_IS_AN_EBIKE")?, rt::k(K + 146).clone()]), rt::k(K + 147).clone(), rt::add(&rt::g_checked(n::G__NOT_AN_EBIKE, "_NOT_AN_EBIKE")?, rt::k(K + 148))?, V::Int(4), rt::g_checked(n::G__IS_AN_EBIKE, "_IS_AN_EBIKE")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i32.push(crate::knowledge::lookup::entry(&[rt::k(K + 149 /* ebike-conversion */).clone(), V::tuple(vec![rt::k(K + 150).clone(), self::_bike(&[rt::k(K + 151).clone()])?]), rt::k(K + 152).clone(), rt::g_checked(n::G__NOT_A_BIKE, "_NOT_A_BIKE")?, V::Int(2), rt::g_checked(n::G__IS_A_BIKE, "_IS_A_BIKE")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i32.push(crate::knowledge::lookup::entry(&[rt::k(K + 153 /* bike-insurance */).clone(), V::tuple(vec![rt::k(K + 154).clone(), self::_bike(&[rt::k(K + 155).clone()])?]), rt::k(K + 156).clone(), rt::g_checked(n::G__NOT_A_BIKE, "_NOT_A_BIKE")?, V::Int(3), rt::g_checked(n::G__IS_A_BIKE, "_IS_A_BIKE")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i32.push(crate::knowledge::lookup::entry(&[rt::k(K + 157 /* folding-bike-worth-it */).clone(), rt::k(K + 158).clone(), rt::k(K + 159).clone(), rt::k(K + 160).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i32.push(crate::knowledge::lookup::entry(&[rt::k(K + 161 /* bike-price */).clone(), V::tuple(vec![rt::g_checked(n::G__IS_A_BIKE, "_IS_A_BIKE")?, rt::k(K + 162).clone()]), rt::k(K + 163).clone(), rt::add(&rt::g_checked(n::G__NOT_A_BIKE, "_NOT_A_BIKE")?, rt::k(K + 164))?, V::Int(3), rt::g_checked(n::G__IS_A_BIKE, "_IS_A_BIKE")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i32.push(crate::knowledge::lookup::entry(&[rt::k(K + 165 /* bike-start */).clone(), V::tuple(vec![rt::k(K + 166).clone(), self::_bike(&[rt::k(K + 167).clone()])?]), rt::k(K + 168).clone(), rt::add(&rt::g_checked(n::G__NOT_A_BIKE, "_NOT_A_BIKE")?, rt::k(K + 169))?, V::Int(2), rt::g_checked(n::G__IS_A_BIKE, "_IS_A_BIKE")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i32.push(crate::knowledge::lookup::entry(&[rt::k(K + 170 /* bike-pump */).clone(), V::tuple(vec![rt::k(K + 171).clone(), self::_bike(&[rt::k(K + 172).clone()])?]), rt::k(K + 173).clone(), rt::add(&rt::g_checked(n::G__NOT_A_BIKE, "_NOT_A_BIKE")?, rt::k(K + 174))?, V::Int(2), rt::g_checked(n::G__IS_A_BIKE, "_IS_A_BIKE")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i32.push(crate::knowledge::lookup::entry(&[rt::k(K + 175 /* bike-hills */).clone(), V::tuple(vec![rt::k(K + 176).clone(), self::_bike(&[rt::k(K + 177).clone()])?]), rt::k(K + 178).clone(), rt::add(&rt::g_checked(n::G__NOT_A_BIKE, "_NOT_A_BIKE")?, rt::k(K + 179))?, V::Int(2), rt::add(&rt::g_checked(n::G__IS_A_BIKE, "_IS_A_BIKE")?, rt::k(K + 180))?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i32.push(crate::knowledge::lookup::entry(&[rt::k(K + 181 /* bike-lights */).clone(), V::tuple(vec![rt::k(K + 182).clone(), self::_bike(&[rt::k(K + 183).clone()])?]), rt::k(K + 184).clone(), rt::add(&rt::g_checked(n::G__NOT_A_BIKE, "_NOT_A_BIKE")?, rt::k(K + 185))?, V::Int(2), rt::g_checked(n::G__IS_A_BIKE, "_IS_A_BIKE")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i32.push(crate::knowledge::lookup::entry(&[rt::k(K + 186 /* bike-light-fault */).clone(), V::tuple(vec![rt::k(K + 187).clone(), self::_bike(&[rt::k(K + 188).clone()])?]), rt::k(K + 189).clone(), rt::add(&rt::g_checked(n::G__NOT_A_BIKE, "_NOT_A_BIKE")?, rt::k(K + 190))?, V::Int(2), rt::g_checked(n::G__IS_A_BIKE, "_IS_A_BIKE")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i32.push(crate::knowledge::lookup::entry(&[rt::k(K + 191 /* bike-confidence */).clone(), V::tuple(vec![rt::k(K + 192).clone(), self::_bike(&[rt::k(K + 193).clone()])?]), rt::k(K + 194).clone(), rt::g_checked(n::G__NOT_A_BIKE, "_NOT_A_BIKE")?, V::Int(2), rt::g_checked(n::G__IS_A_BIKE, "_IS_A_BIKE")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i32.push(crate::knowledge::lookup::entry(&[rt::k(K + 195 /* cycle-to-work */).clone(), V::tuple(vec![rt::k(K + 196).clone(), self::_bike(&[rt::k(K + 197).clone()])?]), rt::k(K + 198).clone(), rt::add(&rt::g_checked(n::G__NOT_A_BIKE, "_NOT_A_BIKE")?, rt::k(K + 199))?, V::Int(2), rt::g_checked(n::G__IS_A_BIKE, "_IS_A_BIKE")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i32.push(crate::knowledge::lookup::entry(&[rt::k(K + 200 /* cycling-knees */).clone(), V::tuple(vec![rt::k(K + 201).clone(), self::_bike(&[rt::k(K + 202).clone()])?]), rt::k(K + 203).clone(), rt::add(&rt::g_checked(n::G__NOT_A_BIKE, "_NOT_A_BIKE")?, rt::k(K + 204))?, V::Int(2), rt::g_checked(n::G__IS_A_BIKE, "_IS_A_BIKE")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i32.push(crate::knowledge::lookup::entry(&[rt::k(K + 205 /* bike-what-to-wear */).clone(), V::tuple(vec![rt::k(K + 206).clone(), self::_bike(&[rt::k(K + 207).clone()])?]), rt::g(n::G__bike_wear), rt::add(&rt::g_checked(n::G__NOT_A_BIKE, "_NOT_A_BIKE")?, rt::k(K + 208))?, V::Int(2), rt::g_checked(n::G__IS_A_BIKE, "_IS_A_BIKE")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i32.push(crate::knowledge::lookup::entry(&[rt::k(K + 209 /* commute-bike-choice */).clone(), V::tuple(vec![rt::k(K + 210).clone(), self::_bike(&[rt::k(K + 211).clone()])?]), rt::k(K + 212).clone(), rt::add(&rt::g_checked(n::G__NOT_A_BIKE, "_NOT_A_BIKE")?, rt::k(K + 213))?, V::Int(2), rt::g_checked(n::G__IS_A_BIKE, "_IS_A_BIKE")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i32.push(crate::knowledge::lookup::entry(&[rt::k(K + 214 /* commute-bike-kit */).clone(), V::tuple(vec![rt::k(K + 215).clone(), self::_bike(&[rt::k(K + 216).clone()])?]), rt::k(K + 217).clone(), rt::add(&rt::g_checked(n::G__NOT_A_BIKE, "_NOT_A_BIKE")?, rt::k(K + 218))?, V::Int(2), rt::g_checked(n::G__IS_A_BIKE, "_IS_A_BIKE")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?); i32 }));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    init_1()?;
    Ok(())
}
