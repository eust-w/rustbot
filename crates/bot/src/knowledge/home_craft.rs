//! Generated from `bot/knowledge/home_craft.py` by tools/py2rs.py.
//!
//! The rows of the home-and-DIY domain: the list from `home.py`, in a file of its own.
//!
//! `home.py` went over the publisher's 1 MiB file limit (1,067,285 bytes) and the world then refused
//! every PR in the swarm, not only the ones that touched that file, because it looks at the clone:
//! `{"error": "file too large: bot/knowledge/home.py is over 1048576 bytes"}`. The list of entries
//! is the biggest thing in the file and it is data rather than code, so it moved here.
//!
//! Nothing about the entries changed. `home.py` calls `entries()` at the end, after every helper,
//! table and guard this list names is defined, and puts the rows back in front of the ones it
//! appends itself, so `home.ENTRIES` is the same rows in the same order as before. The import is
//! inside the function for that reason: this module is imported by `home.py`, not the other way
//! round, and it has no ENTRIES of its own, so the registry does not read it as a second domain.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 193;
const K: u32 = 31531;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 17075;
    pub const G__A_DEPOSIT_COMING_BACK: u32 = 17076;
    pub const G__a_deposit_coming_back: u32 = 17077;
    pub const G_the_bin_is_on_a_machine: u32 = 17078;
    pub const G_A_AGE_OWNED: u32 = 17079;
    pub const G__FOOD_OWN_SMELL: u32 = 17080;
    pub const G__not_the_food_in_the_fridge: u32 = 17081;
    pub const G_STOPPED_ALTOGETHER: u32 = 17082;
    pub const G_FIXTURE_FIRST_CHECKS: u32 = 17083;
    pub const G__the_fixture_that_stopped: u32 = 17084;
    pub const G_A_FIXTURE_IS_NOT_A_DECORATING_JOB: u32 = 17085;
    pub const G__a_fixture_that_stopped_was_the_question: u32 = 17086;
    pub const G__the_stopped_fixture_entries: u32 = 17087;
    pub const G_BOILER_DIY: u32 = 17088;
    pub const G_SERVICE_WORDS: u32 = 17089;
    pub const G__an_ask_about_servicing_my_own: u32 = 17090;
    pub const G__A_FLY_THAT_TRAVELS: u32 = 17091;
    pub const G__the_fly_is_not_a_verb: u32 = 17092;
    pub const G__A_BAR_WITH_A_FIGURE: u32 = 17093;
    pub const G__PRESSURE_WORDS: u32 = 17094;
    pub const G__a_gauge_reading: u32 = 17095;
    pub const G__WILL_NOT_EMPTY: u32 = 17096;
    pub const G__WATER_LEAVING: u32 = 17097;
    pub const G_A_WASH_NAMED: u32 = 17098;
    pub const G_A_TEMPERATURE_SAID: u32 = 17099;
    pub const G_A_BARE_TEMPERATURE: u32 = 17100;
    pub const G__a_wash_is_named: u32 = 17101;
    pub const G__it_is_water_leaving: u32 = 17102;
    pub const G__A_WASHER: u32 = 17103;
    pub const G__ANOTHER_KIND_OF_WASHER: u32 = 17104;
    pub const G__THE_MACHINE_ITSELF: u32 = 17105;
    pub const G__A_WASHER_ALREADY_CHANGED: u32 = 17106;
    pub const G__THE_NEXT_TAP_STEP: u32 = 17107;
    pub const G__THE_DRIPPING_TAP: u32 = 17108;
    pub const G__a_dripping_tap: u32 = 17109;
    pub const G__not_a_washer_of_another_kind: u32 = 17110;
    pub const G__A_WASHER_DONE: u32 = 17111;
    pub const G__a_washer_with_no_other_subject: u32 = 17112;
    pub const G__WASHER_TWO_THINGS: u32 = 17113;
    pub const G__THE_TAP_WASHER: u32 = 17114;
    pub const G__A_TAP_TALK: u32 = 17115;
    pub const G__the_chat_is_about_a_tap: u32 = 17116;
    pub const G__a_washer_two_things: u32 = 17117;
    pub const G__the_leak_is_a_machines: u32 = 17118;
    pub const G__a_machine_that_will_not_empty: u32 = 17119;
    pub const G__the_bed_for_paving_or_blocks: u32 = 17120;
    pub const G__LOOSE_STOOL: u32 = 17121;
    pub const G__FURNITURE_WORDS: u32 = 17122;
    pub const G__a_chair_and_not_a_body: u32 = 17123;
    pub const G__the_fan_stopped: u32 = 17124;
    pub const G__PACKING_VERB: u32 = 17125;
    pub const G__the_kitchen_stuff_is_a_take_up: u32 = 17126;
    pub const G__HEAT_PUMP_USE: u32 = 17127;
    pub const G__HEAT_PUMP_ASK: u32 = 17128;
    pub const G__the_explainer_keeps_the_explainer: u32 = 17129;
    pub const G__hair_dryer: u32 = 17130;
    pub const G__to_a_figure: u32 = 17131;
    pub const G__counted: u32 = 17132;
    pub const G_PAINT_WITH_NO_SIZE: u32 = 17133;
    pub const G__paint_for_the_room: u32 = 17134;
    pub const G_WALLPAPER_WITH_NO_SIZE: u32 = 17135;
    pub const G__wallpaper_for_the_room: u32 = 17136;
    pub const G__A_NAIL_COMES_OUT: u32 = 17137;
    pub const G__a_nail_in_the_wall: u32 = 17138;
    pub const G__A_SIZE_ASK: u32 = 17139;
    pub const G__A_SPLIT_ASK: u32 = 17140;
    pub const G__the_wood_and_the_nail: u32 = 17141;
    pub const G__A_CHILD_IN_A_MOVE: u32 = 17142;
    pub const G__A_TELLING_THE_LINE_ASKS_FOR: u32 = 17143;
    pub const G__a_child_or_a_telling: u32 = 17144;
    pub const G__DRY_IT_INDOORS: u32 = 17145;
    pub const G__DRYING_WORD: u32 = 17146;
    pub const G__THE_WEATHER: u32 = 17147;
    pub const G__A_LOAD_NAMED: u32 = 17148;
    pub const G__A_ROOM: u32 = 17149;
    pub const G__WEATHER_NOT_A_ROOM: u32 = 17150;
    pub const G__not_a_drying_inside_question: u32 = 17151;
    pub const G_entries: u32 = 17152;
}


/// True when the deposit line is a tenancy one, not somebody saving towards a deposit.
pub fn _a_deposit_coming_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_read = V::Undef;
    let mut v_said = V::Undef;
    v_read = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o3 = rt::get(&v_read, rt::k(K + 3 /* clean */))?; if rt::truthy(&o3) { o3 } else { { let o2 = rt::get(&v_read, rt::k(K + 2 /* text */))?; if rt::truthy(&o2) { o2 } else { rt::k(K + 1 /*  */).clone() } } } }))?)?], &[])?;
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__A_DEPOSIT_COMING_BACK), "search", &[v_said.clone()], &[])?)));
}
static SIG__a_deposit_coming_back: rt::Sig = rt::Sig { name: "_a_deposit_coming_back", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the line is a food that has turned, with the fridge named as where it is.
pub fn _not_the_food_in_the_fridge(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::join(rt::k(K + 0 /*   */), { let mut l4: Vec<V> = Vec::new();
    for x5 in rt::iter(&{ let o6 = rt::get(&{ let o8 = v_understood.clone(); if rt::truthy(&o8) { o8 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* words */))?; if rt::truthy(&o6) { o6 } else { rt::k(K + 4).clone() } })? {
    let v_one = x5;
    l4.push(rt::str(&v_one));
    }
l4 })?)?;
    if !rt::truthy(&v_text) {
        v_text = rt::lower(&rt::str(&{ let o12 = rt::get(&{ let o14 = v_understood.clone(); if rt::truthy(&o14) { o14 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o12) { o12 } else { { let o9 = rt::get(&{ let o11 = v_understood.clone(); if rt::truthy(&o11) { o11 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o9) { o9 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__FOOD_OWN_SMELL), "search", &[v_text.clone()], &[])?)));
}
static SIG__not_the_food_in_the_fridge: rt::Sig = rt::Sig { name: "_not_the_food_in_the_fridge", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The first check for the fixture a line says has stopped, or None.
///
/// The fault words say the thing is not running at all, and the fixture is read from the line's
/// own words with the longest phrase first, so "power shower" is not a power cut and "plug
/// socket" is not a plug-in appliance.
pub fn _the_fixture_that_stopped(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_reading = V::Undef;
    let mut v_said = V::Undef;
    let mut v_names = V::Undef;
    let mut v_check = V::Undef;
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_said = rt::lower(&rt::join(rt::k(K + 0 /*   */), { let mut l16: Vec<V> = Vec::new();
    for x17 in rt::iter(&{ let o18 = rt::get(&v_reading, rt::k(K + 5 /* words */))?; if rt::truthy(&o18) { o18 } else { rt::k(K + 4).clone() } })? {
    let v_one = x17;
    l16.push(rt::str(&v_one));
    }
l16 })?)?;
    if !rt::truthy(&v_said) {
        v_said = rt::lower(&rt::str(&{ let o20 = rt::get(&v_reading, rt::k(K + 3 /* clean */))?; if rt::truthy(&o20) { o20 } else { { let o19 = rt::get(&v_reading, rt::k(K + 2 /* text */))?; if rt::truthy(&o19) { o19 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    }
    if (!rt::truthy(&v_said) || !{ let mut r21 = false;
    'g21: for x22 in rt::iter(&rt::g(n::G_STOPPED_ALTOGETHER))? {
    let v_word = x22;
    if rt::contains(&v_said, &v_word)? { r21 = true; break 'g21; }
    }
r21 }) {
        return Ok(V::None);
    }
    'l24: for x23 in rt::iter(&rt::g(n::G_FIXTURE_FIRST_CHECKS))? {
        let w25 = x23;
        let u25 = rt::unpack(&w25, 2)?;
        v_names = u25[0].clone();
        v_check = u25[1].clone();
        if { let mut r26 = false;
        'g26: for x27 in rt::iter(&v_names)? {
        let v_name = x27;
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 6 /* \\b */), &rt::b(B::re_escape, &[v_name.clone()], &[])?)?, rt::k(K + 7 /* s?\\b */))?, v_said.clone()], &[])?) { r26 = true; break 'g26; }
        }
r26 } {
            return Ok(v_check.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_fixture_that_stopped: rt::Sig = rt::Sig { name: "_the_fixture_that_stopped", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The first check for the fixture the line names, or None for a line that names none.
pub fn _a_fixture_that_stopped_was_the_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(V::Bool(!rt::is_none(&self::_the_fixture_that_stopped(&[v_understood.clone()])?)));
}
static SIG__a_fixture_that_stopped_was_the_question: rt::Sig = rt::Sig { name: "_a_fixture_that_stopped_was_the_question", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// One row per fixture, not one row for the family.
///
/// A family key is remembered as one list of words, and the next turn hands that list to the
/// trade table: a shower, a tap, a doorbell and a cistern all remembered "radiator", so "my
/// shower isnt working" was sent to a Gas Safe engineer. A row whose keys are its own fixture
/// is remembered as that fixture, and the trade that turns up is the right one.
pub fn _the_stopped_fixture_entries(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_entry = a[0].clone();
    let mut v__names = V::Undef;
    let mut v__check = V::Undef;
    let mut yielded: Vec<V> = Vec::new();
    'l29: for x28 in rt::iter(&rt::g(n::G_FIXTURE_FIRST_CHECKS))? {
        let w30 = x28;
        let u30 = rt::unpack(&w30, 2)?;
        v__names = u30[0].clone();
        v__check = u30[1].clone();
        yielded.push(rt::call(&v_entry.clone(), &[rt::add(rt::k(K + 8 /* a-fixture-that-stopped- */), &rt::method(&rt::index(&v__names, &V::Int(0))?, "replace", &[rt::k(K + 0 /*   */).clone(), rt::k(K + 9 /* - */).clone()], &[])?)?, V::tuple(vec![v__names.clone(), rt::g(n::G_STOPPED_ALTOGETHER)]), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
        let _depth = rt::enter()?;
        let mut v_memory = a[0].clone();
        let mut v_reading = a[1].clone();
        Ok(self::_the_fixture_that_stopped(&[v_reading.clone()])?)
}) }], &[("avoid", rt::g(n::G_A_FIXTURE_IS_NOT_A_DECORATING_JOB)), ("guard", rt::g(n::G__a_fixture_that_stopped_was_the_question)), ("bias", V::Int(3))])?);
    }
    Ok(rt::generator(yielded))
}
static SIG__the_stopped_fixture_entries: rt::Sig = rt::Sig { name: "_the_stopped_fixture_entries", params: &["entry"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks whether the yearly service is theirs to do.
///
/// The row is keyed on the permission words because "can i service my own boiler" has no other
/// mark in it, so the test that tells the permission question from the fault is the service word
/// itself: "can i service it myself" and "is it legal to service the boiler" carry one, and "my
/// own boiler is 15 years old" does not.
pub fn _an_ask_about_servicing_my_own(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_text = V::Undef;
    v_words = V::set({ let mut t31 = rt::Set::default();
    for x32 in rt::iter(&{ let o33 = rt::get(&{ let o35 = v_understood.clone(); if rt::truthy(&o35) { o35 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* words */))?; if rt::truthy(&o33) { o33 } else { rt::k(K + 4).clone() } })? {
    let v_one = x32;
    let y31 = rt::lower(&rt::str(&v_one))?;
    rt::set_put(&mut t31, y31)?;
    }
t31 });
    v_text = rt::lower(&rt::str(&{ let o39 = rt::get(&{ let o41 = v_understood.clone(); if rt::truthy(&o41) { o41 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o39) { o39 } else { { let o36 = rt::get(&{ let o38 = v_understood.clone(); if rt::truthy(&o38) { o38 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o36) { o36 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    return Ok(V::Bool((rt::meets(&v_words, &rt::b(B::set, &[rt::g(n::G_SERVICE_WORDS)], &[])?)? || { let mut r44 = false;
    'g44: for x45 in rt::iter(&rt::g(n::G_SERVICE_WORDS))? {
    let v_one = x45;
    if rt::contains(&v_text, &v_one)? { r44 = true; break 'g44; }
    }
r44 })));
}
static SIG__an_ask_about_servicing_my_own: rt::Sig = rt::Sig { name: "_an_ask_about_servicing_my_own", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the line's "fly" is the verb of travelling, which is not a fly in the house.
pub fn _the_fly_is_not_a_verb(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::join(rt::k(K + 0 /*   */), { let mut l46: Vec<V> = Vec::new();
    for x47 in rt::iter(&{ let o48 = rt::get(&{ let o50 = v_understood.clone(); if rt::truthy(&o50) { o50 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* words */))?; if rt::truthy(&o48) { o48 } else { rt::k(K + 4).clone() } })? {
    let v_one = x47;
    l46.push(rt::str(&v_one));
    }
l46 })?)?;
    if !rt::truthy(&v_text) {
        v_text = rt::lower(&rt::str(&{ let o54 = rt::get(&{ let o56 = v_understood.clone(); if rt::truthy(&o56) { o56 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o54) { o54 } else { { let o51 = rt::get(&{ let o53 = v_understood.clone(); if rt::truthy(&o53) { o53 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o51) { o51 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    }
    return Ok(V::Bool(rt::is_none(&rt::method(&rt::g(n::G__A_FLY_THAT_TRAVELS), "search", &[v_text.clone()], &[])?)));
}
static SIG__the_fly_is_not_a_verb: rt::Sig = rt::Sig { name: "_the_fly_is_not_a_verb", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False for a bare "bar" that is not a measuring unit.
pub fn _a_gauge_reading(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_reading = V::Undef;
    let mut v_text = V::Undef;
    let mut v_words = V::Undef;
    v_reading = { let o58 = v_understood.clone(); if rt::truthy(&o58) { o58 } else { V::dict(rt::Dict::default()) } };
    v_text = rt::lower(&rt::str(&{ let o60 = rt::get(&v_reading, rt::k(K + 3 /* clean */))?; if rt::truthy(&o60) { o60 } else { { let o59 = rt::get(&v_reading, rt::k(K + 2 /* text */))?; if rt::truthy(&o59) { o59 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    v_words = V::set({ let mut t61 = rt::Set::default();
    for x62 in rt::iter(&{ let o63 = rt::get(&v_reading, rt::k(K + 5 /* words */))?; if rt::truthy(&o63) { o63 } else { rt::k(K + 4).clone() } })? {
    let v_one = x62;
    let y61 = rt::lower(&rt::str(&v_one))?;
    rt::set_put(&mut t61, y61)?;
    }
t61 });
    if rt::meets(&v_words, &rt::g(n::G__PRESSURE_WORDS))? {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::is_none(&rt::method(&rt::g(n::G__A_BAR_WITH_A_FIGURE), "search", &[v_text.clone()], &[])?)));
}
static SIG__a_gauge_reading: rt::Sig = rt::Sig { name: "_a_gauge_reading", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line is about a wash, which is the subject this row is about.
///
/// A temperature is only the subject of a line that is already about washing: a bill, a battery
/// and a bus fare are all said with one figure, and each of them is another question. So the row
/// answers a line that names the wash, a line that says a figure as a temperature ("30c",
/// "thirty degrees"), or a line that compares two of its temperatures, which is the row's own
/// question however it is typed.
pub fn _a_wash_is_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_words = V::Undef;
    v_text = rt::lower(&rt::join(rt::k(K + 0 /*   */), { let mut l64: Vec<V> = Vec::new();
    for x65 in rt::iter(&{ let o66 = rt::get(&{ let o68 = v_understood.clone(); if rt::truthy(&o68) { o68 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* words */))?; if rt::truthy(&o66) { o66 } else { rt::k(K + 4).clone() } })? {
    let v_one = x65;
    l64.push(rt::str(&v_one));
    }
l64 })?)?;
    if !rt::truthy(&v_text) {
        v_text = rt::lower(&rt::str(&{ let o72 = rt::get(&{ let o74 = v_understood.clone(); if rt::truthy(&o74) { o74 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o72) { o72 } else { { let o69 = rt::get(&{ let o71 = v_understood.clone(); if rt::truthy(&o71) { o71 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o69) { o69 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    }
    v_words = rt::split(&rt::method(&v_text, "replace", &[rt::k(K + 10 /* , */).clone(), rt::k(K + 0 /*   */).clone()], &[])?)?;
    if { let mut r75 = false;
    'g75: for x76 in rt::iter(&v_words)? {
    let v_word = x76;
    if rt::contains(&rt::g(n::G_A_WASH_NAMED), &v_word)? { r75 = true; break 'g75; }
    }
r75 } {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_TEMPERATURE_SAID), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::gt(&V::int(rt::len(&rt::b(B::set, &[rt::method(&rt::g(n::G_A_BARE_TEMPERATURE), "findall", &[v_text.clone()], &[])?], &[])?)?), &V::Int(1))?));
}
static SIG__a_wash_is_named: rt::Sig = rt::Sig { name: "_a_wash_is_named", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line has water somewhere it should not be, which is what this row answers.
pub fn _it_is_water_leaving(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::join(rt::k(K + 0 /*   */), { let mut l77: Vec<V> = Vec::new();
    for x78 in rt::iter(&{ let o79 = rt::get(&{ let o81 = v_understood.clone(); if rt::truthy(&o81) { o81 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* words */))?; if rt::truthy(&o79) { o79 } else { rt::k(K + 4).clone() } })? {
    let v_one = x78;
    l77.push(rt::str(&v_one));
    }
l77 })?)?;
    if !rt::truthy(&v_text) {
        v_text = rt::lower(&rt::str(&{ let o85 = rt::get(&{ let o87 = v_understood.clone(); if rt::truthy(&o87) { o87 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o85) { o85 } else { { let o82 = rt::get(&{ let o84 = v_understood.clone(); if rt::truthy(&o84) { o84 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o82) { o82 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__WATER_LEAVING), "search", &[v_text.clone()], &[])?)));
}
static SIG__it_is_water_leaving: rt::Sig = rt::Sig { name: "_it_is_water_leaving", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The washer is the answer, unless they have already changed it: then it is the seat.
pub fn _a_dripping_tap(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::str(&{ let o91 = rt::get(&{ let o93 = v_understood.clone(); if rt::truthy(&o93) { o93 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o91) { o91 } else { { let o88 = rt::get(&{ let o90 = v_understood.clone(); if rt::truthy(&o90) { o90 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o88) { o88 } else { rt::k(K + 1 /*  */).clone() } } } });
    if rt::truthy(&rt::method(&rt::g(n::G__A_WASHER_ALREADY_CHANGED), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::g(n::G__THE_NEXT_TAP_STEP));
    }
    return Ok(rt::g(n::G__THE_DRIPPING_TAP));
}
static SIG__a_dripping_tap: rt::Sig = rt::Sig { name: "_a_dripping_tap", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// False for a washer that is a tap's or a bolt's, which no machine row can answer.
pub fn _not_a_washer_of_another_kind(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::b(B::set, &[{ let o94 = rt::get(&{ let o96 = v_understood.clone(); if rt::truthy(&o96) { o96 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* words */))?; if rt::truthy(&o94) { o94 } else { rt::k(K + 4).clone() } }], &[])?;
    if !rt::meets(&rt::g(n::G__A_WASHER), &v_words)? {
        return Ok(V::Bool(true));
    }
    if rt::meets(&rt::g(n::G__THE_MACHINE_ITSELF), &v_words)? {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::meets(&rt::g(n::G__ANOTHER_KIND_OF_WASHER), &v_words)?));
}
static SIG__not_a_washer_of_another_kind: rt::Sig = rt::Sig { name: "_not_a_washer_of_another_kind", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when "washer" is the whole subject of the line, so the answer has to hold both senses.
pub fn _a_washer_with_no_other_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_said = V::Undef;
    v_words = rt::b(B::set, &[{ let o97 = rt::get(&{ let o99 = v_understood.clone(); if rt::truthy(&o99) { o99 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* words */))?; if rt::truthy(&o97) { o97 } else { rt::k(K + 4).clone() } }], &[])?;
    if !rt::meets(&rt::g(n::G__A_WASHER), &v_words)? {
        return Ok(V::Bool(false));
    }
    if (rt::meets(&rt::g(n::G__THE_MACHINE_ITSELF), &v_words)? || rt::meets(&rt::g(n::G__ANOTHER_KIND_OF_WASHER), &v_words)?) {
        return Ok(V::Bool(false));
    }
    v_said = rt::str(&{ let o103 = rt::get(&{ let o105 = v_understood.clone(); if rt::truthy(&o105) { o105 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o103) { o103 } else { { let o100 = rt::get(&{ let o102 = v_understood.clone(); if rt::truthy(&o102) { o102 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o100) { o100 } else { rt::k(K + 1 /*  */).clone() } } } });
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__A_WASHER_DONE), "search", &[v_said.clone()], &[])?)));
}
static SIG__a_washer_with_no_other_subject: rt::Sig = rt::Sig { name: "_a_washer_with_no_other_subject", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the last turn or two named a tap and nothing named the machine.
pub fn _the_chat_is_about_a_tap(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_said_now = V::Undef;
    let mut v_seen = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_text = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&{ let o107 = v_memory.clone(); if rt::truthy(&o107) { o107 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 11 /* turns */))? } else { V::None };
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(V::Bool(false));
    }
    v_said_now = rt::str(&{ let o111 = rt::get(&{ let o113 = v_understood.clone(); if rt::truthy(&o113) { o113 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o111) { o111 } else { { let o108 = rt::get(&{ let o110 = v_understood.clone(); if rt::truthy(&o110) { o110 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o108) { o108 } else { rt::k(K + 1 /*  */).clone() } } } });
    v_said_now = rt::lower(&rt::strip(&v_said_now)?)?;
    v_seen = V::Int(0);
    'l115: for x114 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_turn = x114;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l115;
        }
        v_text = rt::lower(&rt::strip(&rt::str(&{ let o116 = rt::get(&v_turn, rt::k(K + 12 /* user */))?; if rt::truthy(&o116) { o116 } else { rt::k(K + 1 /*  */).clone() } }))?)?;
        if (!rt::truthy(&v_text) || rt::eq(&v_text, &v_said_now)) {
            continue 'l115;
        }
        if rt::meets(&rt::g(n::G__THE_MACHINE_ITSELF), &rt::b(B::set, &[rt::split(&v_text)?], &[])?)? {
            return Ok(V::Bool(false));
        }
        if rt::truthy(&rt::method(&rt::g(n::G__A_TAP_TALK), "search", &[v_text.clone()], &[])?) {
            return Ok(V::Bool(true));
        }
        let z117 = V::Int(1);
        rt::iadd(&mut v_seen, &z117)?;
        if rt::ge(&v_seen, &V::Int(2))? {
            break 'l115;
        }
    }
    return Ok(V::Bool(false));
}
static SIG__the_chat_is_about_a_tap: rt::Sig = rt::Sig { name: "_the_chat_is_about_a_tap", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The washer that a chat has already identified, or the two senses when it has not.
pub fn _a_washer_two_things(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    if rt::truthy(&self::_the_chat_is_about_a_tap(&[v_memory.clone(), v_understood.clone()])?) {
        return Ok(rt::g(n::G__THE_TAP_WASHER));
    }
    return Ok(rt::g(n::G__WASHER_TWO_THINGS));
}
static SIG__a_washer_two_things: rt::Sig = rt::Sig { name: "_a_washer_two_things", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The leak row's guard, plus the other sense of "washer": a tap's, not the machine's.
pub fn _the_leak_is_a_machines(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok({ let o118 = self::_it_is_water_leaving(&[v_understood.clone()])?; if !rt::truthy(&o118) { o118 } else { self::_not_a_washer_of_another_kind(&[v_understood.clone()])? } });
}
static SIG__the_leak_is_a_machines: rt::Sig = rt::Sig { name: "_the_leak_is_a_machines", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line names a machine that will not empty, which is what this row answers.
///
/// The appliance or the drum is in the key already; this is the fault half, so a question that
/// only mentions the water - how much it uses, how hot it gets, what it smells of - stands the
/// row aside and keeps its own answer.
pub fn _a_machine_that_will_not_empty(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::join(rt::k(K + 0 /*   */), { let mut l119: Vec<V> = Vec::new();
    for x120 in rt::iter(&{ let o121 = rt::get(&{ let o123 = v_understood.clone(); if rt::truthy(&o123) { o123 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* words */))?; if rt::truthy(&o121) { o121 } else { rt::k(K + 4).clone() } })? {
    let v_one = x120;
    l119.push(rt::str(&v_one));
    }
l119 })?)?;
    if !rt::truthy(&v_text) {
        v_text = rt::lower(&rt::str(&{ let o127 = rt::get(&{ let o129 = v_understood.clone(); if rt::truthy(&o129) { o129 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o127) { o127 } else { { let o124 = rt::get(&{ let o126 = v_understood.clone(); if rt::truthy(&o126) { o126 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o124) { o124 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__WILL_NOT_EMPTY), "search", &[v_text.clone()], &[])?)));
}
static SIG__a_machine_that_will_not_empty: rt::Sig = rt::Sig { name: "_a_machine_that_will_not_empty", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _the_bed_for_paving_or_blocks(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_words = V::Undef;
    v_line = rt::lower(&{ let o131 = rt::get(&v_reading, rt::k(K + 3 /* clean */))?; if rt::truthy(&o131) { o131 } else { { let o130 = rt::get(&v_reading, rt::k(K + 2 /* text */))?; if rt::truthy(&o130) { o130 } else { rt::k(K + 1 /*  */).clone() } } } })?;
    v_words = rt::b(B::set, &[{ let o132 = rt::get(&v_reading, rt::k(K + 5 /* words */))?; if rt::truthy(&o132) { o132 } else { rt::k(K + 4).clone() } }], &[])?;
    if (rt::meets(&v_words, &rt::const_set(rt::k(K + 13), true))? || { let mut r133 = false;
    'g133: for x134 in rt::iter(rt::k(K + 14))? {
    let v_phrase = x134;
    if rt::contains(&v_line, &v_phrase)? { r133 = true; break 'g133; }
    }
r133 }) {
        return Ok(rt::k(K + 15).clone());
    }
    return Ok(rt::k(K + 16).clone());
}
static SIG__the_bed_for_paving_or_blocks: rt::Sig = rt::Sig { name: "_the_bed_for_paving_or_blocks", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// False when the line is the looseness of what a body passes, rather than a wobbly chair.
pub fn _a_chair_and_not_a_body(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    let _ = rt::import_from(crate::knowledge::body::ID, "the_stomach_is_what_it_is_about")?;
    v_understood = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    if rt::truthy(&crate::knowledge::body::the_stomach_is_what_it_is_about(&[v_understood.clone()])?) {
        return Ok(V::Bool(false));
    }
    v_text = rt::lower(&rt::str(&{ let o137 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o137) { o137 } else { { let o136 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o136) { o136 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    if (rt::truthy(&rt::method(&rt::g(n::G__LOOSE_STOOL), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__FURNITURE_WORDS), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__a_chair_and_not_a_body: rt::Sig = rt::Sig { name: "_a_chair_and_not_a_body", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The answer for the fan that will not sit still, or for a plain appliance that rocks.
pub fn _the_fan_stopped(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o141 = rt::get(&{ let o143 = v_understood.clone(); if rt::truthy(&o143) { o143 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o141) { o141 } else { { let o138 = rt::get(&{ let o140 = v_understood.clone(); if rt::truthy(&o140) { o140 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o138) { o138 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 17 /* \\b(?:fan|fans|blade|blades)\\b */).clone(), v_text.clone()], &[])?) {
        return Ok(rt::k(K + 18).clone());
    }
    return Ok(rt::k(K + 19).clone());
}
static SIG__the_fan_stopped: rt::Sig = rt::Sig { name: "_the_fan_stopped", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The bare "kitchen stuff" line answers only when it takes up a line before it.
pub fn _the_kitchen_stuff_is_a_take_up(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_reading = V::Undef;
    let mut v_said = V::Undef;
    v_reading = { let o145 = v_understood.clone(); if rt::truthy(&o145) { o145 } else { V::dict(rt::Dict::default()) } };
    v_said = rt::lower(&rt::str(&{ let o147 = rt::get(&v_reading, rt::k(K + 3 /* clean */))?; if rt::truthy(&o147) { o147 } else { { let o146 = rt::get(&v_reading, rt::k(K + 2 /* text */))?; if rt::truthy(&o146) { o146 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    if rt::meets(&rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 20 /* [a-z]+ */).clone(), v_said.clone()], &[])?], &[])?, &rt::g(n::G__PACKING_VERB))? {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::get(&v_reading, rt::k(K + 21 /* followup */))?)));
}
static SIG__the_kitchen_stuff_is_a_take_up: rt::Sig = rt::Sig { name: "_the_kitchen_stuff_is_a_take_up", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the line is about a heat pump appliance, not about what a heat pump is.
pub fn _the_explainer_keeps_the_explainer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&{ let o149 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o149) { o149 } else { { let o148 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o148) { o148 } else { rt::k(K + 1 /*  */).clone() } } } })?)?, rt::k(K + 0 /*   */))?;
    if !{ let mut r150 = false;
    'g150: for x151 in rt::iter(&rt::g(n::G__HEAT_PUMP_USE))? {
    let v_word = x151;
    if rt::contains(&v_text, &v_word)? { r150 = true; break 'g150; }
    }
r150 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!{ let mut r152 = false;
    'g152: for x153 in rt::iter(&rt::g(n::G__HEAT_PUMP_ASK))? {
    let v_word = x153;
    if rt::contains(&v_text, &v_word)? { r152 = true; break 'g152; }
    }
r152 }));
}
static SIG__the_explainer_keeps_the_explainer: rt::Sig = rt::Sig { name: "_the_explainer_keeps_the_explainer", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The grille for a dryer that blows cold, the flex for one that is dead.
///
/// A hair dryer that runs but never warms and one that will not start are two faults with two
/// first checks, and the same line shapes carry both ("stopped working", "keeps cutting out").
/// STYLE asks for the thing to do first in the first sentence, so the answer is chosen by what
/// the person said the machine is doing.
pub fn _hair_dryer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_dead = V::Undef;
    v_words = V::set({ let mut t154 = rt::Set::default();
    for x155 in rt::iter(&{ let o156 = rt::get(&v_reading, rt::k(K + 5 /* words */))?; if rt::truthy(&o156) { o156 } else { rt::k(K + 4).clone() } })? {
    let v_one = x155;
    let y154 = rt::lower(&rt::str(&v_one))?;
    rt::set_put(&mut t154, y154)?;
    }
t154 });
    v_dead = rt::const_set(rt::k(K + 22), true);
    if rt::meets(&v_words, &v_dead)? {
        return Ok(rt::k(K + 23).clone());
    }
    return Ok(rt::k(K + 24).clone());
}
static SIG__hair_dryer: rt::Sig = rt::Sig { name: "_hair_dryer", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// A figure a person would say out loud: 4.46 -> 4.5, 2.0 -> 2, 1 -> 1.
///
/// "a wall 6 ft long and 8 ft high" is 4.46 square metres, and a card whose own numbers are
/// "10 to 12" reads as a measurement taken in a laboratory rather than a wall. One decimal is
/// as fine as the sums behind it go, and the trailing zero goes.
pub fn _to_a_figure(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    return Ok(rt::b(B::round, &[rt::b(B::float, &[v_value.clone()], &[])?, V::Int(1)], &[])?);
}
static SIG__to_a_figure: rt::Sig = rt::Sig { name: "_to_a_figure", params: &["value"], positional: 1, vararg: false, kwarg: false };

/// The figure with its noun agreed with it: "1 litre", "About 2.5 litres", "1 square metre".
pub fn _counted(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_unit = a[1].clone();
    return Ok(rt::rem(rt::k(K + 25 /* %g %s */), &V::tuple(vec![v_value.clone(), if rt::eq(&self::_to_a_figure(&[v_value.clone()])?, &V::Int(1)) { v_unit.clone() } else { rt::add(&v_unit, rt::k(K + 26 /* s */))? }]))?);
}
static SIG__counted: rt::Sig = rt::Sig { name: "_counted", params: &["value", "unit"], positional: 2, vararg: false, kwarg: false };

/// The litres for the wall or room in the line, or the method when the line has no size.
///
/// The size the person gave is the answer's raw material: a wall 6 metres long and 2.5 high is
/// 15 square metres, and 15 square metres at two coats and 10 to 12 to the litre is about 3
/// litres. Handing back a worked example of a different room answers the method, not the
/// question. A room said as two sides is painted round its walls, so the perimeter times the
/// ceiling height is the area - the height the line names, or 2.4m. A line with no size in it
/// keeps the method, which is the only thing that can be said without one.
pub fn _paint_for_the_room(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_area = V::Undef;
    let mut v_ceiling = V::Undef;
    let mut v_what = V::Undef;
    let mut v_litres = V::Undef;
    let mut v_coats = V::Undef;
    let mut v_count = V::Undef;
    let mut v_tail = V::Undef;
    let _ = rt::import_from(crate::knowledge::home::ID, "_wall_area")?;
    let w157 = crate::knowledge::home::_wall_area(&[v_understood.clone(), v_memory.clone()])?;
    let u157 = rt::unpack(&w157, 3)?;
    v_area = u157[0].clone();
    v_ceiling = u157[1].clone();
    v_what = u157[2].clone();
    if !rt::truthy(&v_area) {
        return Ok(rt::g(n::G_PAINT_WITH_NO_SIZE));
    }
    v_litres = rt::b(B::max, &[V::Float(1.0), rt::div(&rt::b(B::int, &[rt::add(&rt::mul(&rt::div(&rt::mul(&v_area, &V::Int(2))?, &V::Float(11.0))?, &V::Int(2))?, &V::Float(0.999))?], &[])?, &V::Float(2.0))?], &[])?;
    v_area = self::_to_a_figure(&[v_area.clone()])?;
    v_coats = rt::rem(rt::k(K + 27 /* %g */), &self::_to_a_figure(&[rt::mul(&v_area, &V::Int(2))?])?)?;
    if rt::eq_str(&v_what, "ceiling") {
        v_count = rt::rem(rt::k(K + 29), &V::tuple(vec![self::_counted(&[v_area.clone(), rt::k(K + 30 /* square metre */).clone()])?, v_coats.clone()]))?;
    } else {
        if rt::is_none(&v_ceiling) {
            v_count = rt::rem(rt::k(K + 31), &V::tuple(vec![self::_counted(&[v_area.clone(), rt::k(K + 30 /* square metre */).clone()])?, v_coats.clone()]))?;
        } else {
            v_count = rt::rem(rt::k(K + 32), &V::tuple(vec![self::_counted(&[self::_to_a_figure(&[rt::div(&v_area, &v_ceiling)?])?, rt::k(K + 33 /* metre */).clone()])?, self::_counted(&[v_ceiling.clone(), rt::k(K + 33 /* metre */).clone()])?, self::_counted(&[v_area.clone(), rt::k(K + 30 /* square metre */).clone()])?, v_coats.clone()]))?;
        }
    }
    if rt::eq_str(&v_what, "ceiling") {
        v_tail = rt::k(K + 34).clone();
    } else {
        if rt::is_none(&v_ceiling) {
            v_tail = rt::k(K + 35).clone();
        } else {
            v_tail = rt::k(K + 36).clone();
        }
    }
    return Ok(rt::rem(rt::k(K + 37 /* About %s: %s %s */), &V::tuple(vec![self::_counted(&[v_litres.clone(), rt::k(K + 38 /* litre */).clone()])?, v_count.clone(), v_tail.clone()]))?);
}
static SIG__paint_for_the_room: rt::Sig = rt::Sig { name: "_paint_for_the_room", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The rolls for the room in the line, or the method when the line has no size.
///
/// A room said as two sides is papered round its walls, so the wall area already worked out for
/// paint is the starting point: the perimeter is that area divided by the ceiling height, a
/// standard roll is 52cm wide, and a 10m roll gives four drops of a plain paper at a 2.4m ceiling
/// and three of a paper with a big repeat. A single wall has no perimeter to read the drops from,
/// so it keeps the method, which is also what a line with no size gets.
pub fn _wallpaper_for_the_room(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_area = V::Undef;
    let mut v_ceiling = V::Undef;
    let mut v_what = V::Undef;
    let mut v_width = V::Undef;
    let mut v_height = V::Undef;
    let mut v_across = V::Undef;
    let mut v_plain = V::Undef;
    let mut v_patterned = V::Undef;
    let mut v_plain_rolls = V::Undef;
    let mut v_patterned_rolls = V::Undef;
    let mut v_round_the_room = V::Undef;
    let mut v_drops = V::Undef;
    let mut v_rolls_plain = V::Undef;
    let mut v_rolls_patterned = V::Undef;
    let _ = rt::import_from(crate::knowledge::home::ID, "_wall_area")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "_wall_width_and_height")?;
    let w158 = crate::knowledge::home::_wall_area(&[v_understood.clone(), v_memory.clone()])?;
    let u158 = rt::unpack(&w158, 3)?;
    v_area = u158[0].clone();
    v_ceiling = u158[1].clone();
    v_what = u158[2].clone();
    if !rt::truthy(&v_area) {
        return Ok(rt::g(n::G_WALLPAPER_WITH_NO_SIZE));
    }
    if rt::eq_str(&v_what, "wall") {
        let w159 = crate::knowledge::home::_wall_width_and_height(&[v_understood.clone(), v_memory.clone()])?;
        let u159 = rt::unpack(&w159, 2)?;
        v_width = u159[0].clone();
        v_height = u159[1].clone();
        if (!rt::truthy(&v_width) || !rt::truthy(&v_height)) {
            return Ok(rt::g(n::G_WALLPAPER_WITH_NO_SIZE));
        }
        v_across = rt::b(B::int, &[rt::neg(&rt::floor_div(&rt::div(&rt::neg(&v_width)?, &V::Float(0.52))?, &V::Int(1))?)?], &[])?;
        v_plain = rt::b(B::max, &[V::Int(1), rt::b(B::int, &[rt::floor_div(&V::Int(10), &v_height)?], &[])?], &[])?;
        v_patterned = rt::b(B::max, &[V::Int(1), rt::b(B::int, &[rt::floor_div(&V::Int(10), &rt::add(&v_height, &V::Float(0.3))?)?], &[])?], &[])?;
        v_plain_rolls = rt::b(B::int, &[rt::neg(&rt::floor_div(&rt::div(&rt::neg(&v_across)?, &v_plain)?, &V::Int(1))?)?], &[])?;
        v_patterned_rolls = rt::b(B::int, &[rt::neg(&rt::floor_div(&rt::div(&rt::neg(&v_across)?, &v_patterned)?, &V::Int(1))?)?], &[])?;
        return Ok(rt::rem(rt::k(K + 40), &V::tuple(vec![self::_counted(&[v_plain_rolls.clone(), rt::k(K + 41 /* roll */).clone()])?, self::_counted(&[self::_to_a_figure(&[v_width.clone()])?, rt::k(K + 33 /* metre */).clone()])?, self::_counted(&[self::_to_a_figure(&[v_height.clone()])?, rt::k(K + 33 /* metre */).clone()])?, self::_counted(&[v_across.clone(), rt::k(K + 42 /* drop */).clone()])?, self::_counted(&[v_plain.clone(), rt::k(K + 42 /* drop */).clone()])?, self::_counted(&[v_patterned.clone(), rt::k(K + 42 /* drop */).clone()])?, self::_counted(&[v_plain_rolls.clone(), rt::k(K + 41 /* roll */).clone()])?, self::_counted(&[v_patterned_rolls.clone(), rt::k(K + 41 /* roll */).clone()])?]))?);
    }
    if (!rt::eq_str(&v_what, "room") || !rt::truthy(&v_ceiling)) {
        return Ok(rt::g(n::G_WALLPAPER_WITH_NO_SIZE));
    }
    v_round_the_room = rt::div(&v_area, &v_ceiling)?;
    v_drops = rt::b(B::int, &[rt::neg(&rt::floor_div(&rt::div(&rt::neg(&v_round_the_room)?, &V::Float(0.52))?, &V::Int(1))?)?], &[])?;
    v_plain = rt::b(B::max, &[V::Int(1), rt::b(B::int, &[rt::floor_div(&V::Int(10), &v_ceiling)?], &[])?], &[])?;
    v_patterned = rt::b(B::max, &[V::Int(1), rt::b(B::int, &[rt::floor_div(&V::Int(10), &rt::add(&v_ceiling, &V::Float(0.3))?)?], &[])?], &[])?;
    v_rolls_plain = rt::b(B::int, &[rt::neg(&rt::floor_div(&rt::div(&rt::neg(&v_drops)?, &v_plain)?, &V::Int(1))?)?], &[])?;
    v_rolls_patterned = rt::b(B::int, &[rt::neg(&rt::floor_div(&rt::div(&rt::neg(&v_drops)?, &v_patterned)?, &V::Int(1))?)?], &[])?;
    return Ok(rt::rem(rt::k(K + 44), &V::tuple(vec![v_rolls_plain.clone(), v_round_the_room.clone(), v_ceiling.clone(), v_drops.clone(), v_plain.clone(), v_patterned.clone(), v_rolls_plain.clone(), v_rolls_patterned.clone()]))?);
}
static SIG__wallpaper_for_the_room: rt::Sig = rt::Sig { name: "_wallpaper_for_the_room", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// How to get an old nail out of a wall, or how to put a new one in so it holds.
pub fn _a_nail_in_the_wall(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_words = V::Undef;
    v_words = V::set({ let mut t160 = rt::Set::default();
    for x161 in rt::iter(&{ let o162 = rt::get(&v_reading, rt::k(K + 5 /* words */))?; if rt::truthy(&o162) { o162 } else { rt::k(K + 4).clone() } })? {
    let v_one = x161;
    let y160 = rt::lower(&rt::str(&v_one))?;
    rt::set_put(&mut t160, y160)?;
    }
t160 });
    if rt::meets(&v_words, &rt::b(B::set, &[rt::g(n::G__A_NAIL_COMES_OUT)], &[])?)? {
        return Ok(rt::k(K + 45).clone());
    }
    return Ok(rt::k(K + 46).clone());
}
static SIG__a_nail_in_the_wall: rt::Sig = rt::Sig { name: "_a_nail_in_the_wall", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// What size of nail to buy, or how to drive one without splitting the board.
pub fn _the_wood_and_the_nail(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_said = V::Undef;
    v_words = V::set({ let mut t163 = rt::Set::default();
    for x164 in rt::iter(&{ let o165 = rt::get(&v_reading, rt::k(K + 5 /* words */))?; if rt::truthy(&o165) { o165 } else { rt::k(K + 4).clone() } })? {
    let v_one = x164;
    let y163 = rt::lower(&rt::str(&v_one))?;
    rt::set_put(&mut t163, y163)?;
    }
t163 });
    v_said = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::join(rt::k(K + 0 /*   */), { let mut l166: Vec<V> = Vec::new();
    for x167 in rt::iter(&{ let o168 = rt::get(&v_reading, rt::k(K + 5 /* words */))?; if rt::truthy(&o168) { o168 } else { rt::k(K + 4).clone() } })? {
    let v_one = x167;
    l166.push(rt::lower(&rt::str(&v_one))?);
    }
l166 })?)?, rt::k(K + 0 /*   */))?;
    if ({ let mut r169 = false;
    'g169: for x170 in rt::iter(&rt::g(n::G__A_SIZE_ASK))? {
    let v_ask = x170;
    if rt::contains(&v_said, &v_ask)? { r169 = true; break 'g169; }
    }
r169 } && !rt::meets(&v_words, &rt::b(B::set, &[rt::g(n::G__A_SPLIT_ASK)], &[])?)?) {
        return Ok(rt::k(K + 47).clone());
    }
    return Ok(rt::k(K + 48).clone());
}
static SIG__the_wood_and_the_nail: rt::Sig = rt::Sig { name: "_the_wood_and_the_nail", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// True when the line names a child, or asks for the words to say about the move.
///
/// Used as the `guard` by the moving-with-kids row. Without it the row's feeling words answer the
/// person who moved: "im sad after moving house" was told how to tell a child, and so was
/// "i feel sad about moving house" and "im worried about moving house". A line with nobody to tell
/// in it is not that question.
pub fn _a_child_or_a_telling(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_text = V::Undef;
    v_said = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_text = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o174 = rt::get(&v_said, rt::k(K + 50 /* norm_text */))?; if rt::truthy(&o174) { o174 } else { { let o173 = rt::get(&v_said, rt::k(K + 49 /* plain */))?; if rt::truthy(&o173) { o173 } else { { let o172 = rt::get(&v_said, rt::k(K + 2 /* text */))?; if rt::truthy(&o172) { o172 } else { rt::k(K + 1 /*  */).clone() } } } } } }))?)?], &[])?;
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__A_CHILD_IN_A_MOVE), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_TELLING_THE_LINE_ASKS_FOR), "search", &[v_text.clone()], &[])?))));
}
static SIG__a_child_or_a_telling: rt::Sig = rt::Sig { name: "_a_child_or_a_telling", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the line is about drying the washing indoors rather than in the weather.
pub fn _not_a_drying_inside_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&rt::str(&{ let o176 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o176) { o176 } else { { let o175 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o175) { o175 } else { rt::k(K + 1 /*  */).clone() } } } }))?)?, rt::k(K + 0 /*   */))?;
    if !rt::truthy(&rt::method(&rt::g(n::G__DRYING_WORD), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__A_LOAD_NAMED), "search", &[v_text.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__A_ROOM), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__WEATHER_NOT_A_ROOM), "search", &[v_text.clone()], &[])?)));
    }
    if !{ let mut r177 = false;
    'g177: for x178 in rt::iter(&rt::g(n::G__DRY_IT_INDOORS))? {
    let v_word = x178;
    if rt::contains(&v_text, &v_word)? { r177 = true; break 'g177; }
    }
r177 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__THE_WEATHER), "search", &[v_text.clone()], &[])?)));
}
static SIG__not_a_drying_inside_question: rt::Sig = rt::Sig { name: "_not_a_drying_inside_question", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The rows `home.py` builds its list from, in their original order.
pub fn entries(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_THE_APPLIANCE_ITSELF = V::Undef;
    let _ = rt::import_from(crate::knowledge::home::ID, "not_a_sound")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "APPLIANCE_DOOR_WORDS")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "BODY_WORDS")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "COST_WORDS")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "EXTRACTOR_GREASE_FILTER")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "FIRST_NIGHT_BOX")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "FITTING_SHARED_STANDDOWN")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "JOB_GUARD")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "LANDLORD_JOB_FITTINGS")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "LANDLORD_REPAIR_LETTER")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "LETTING")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "LIFE_ASK")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "LIFE_GUARD")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "LIFE_NAMES")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "MACHINE_BURNING")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "MACHINE_DEAD")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "MACHINE_LEAKING")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "MACHINE_SOUNDS")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "NOISE_WORDS")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "NORMAL_CUTOUT")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "NOT_A_FENCE_JOB")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "NOT_A_TRADE_WORDS")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "RUNNING_WORDS")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "TAKES_THINGS")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "THING_PARTS")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "TUMBLE_DRYER_FILTER")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "WASHING_MACHINE_FILTER")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "_BATH_CITY")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "_DIY_AVOID")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "_SMOKING_THING")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "_TAKING_PAINT_OFF")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "_a_dryer_is_not_a_washer")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "_a_fence_is_named")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "_not_a_size_of_a_home")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "_a_machine_consumable")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "_a_mark_that_is_live")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "_a_room_being_heated")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "_a_safety_ask")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "_a_thing_owns_the_part")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "_alarm_nuisance")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "_appliance_cutting_out")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "_appliance_noise")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "_asks_the_ceiling_colour")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "_bath_length")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "_boiler_noise")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "_the_boiler_is_not_the_fault")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "_a_visit_not_a_purchase")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "_broken_window")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "_chemical_safety")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "_colour_advice")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "_consumer_unit")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "_diy")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "_door_lock_stiff")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "_dryer_heat")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "_fitting_repair")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "_furniture_upstairs")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "_going_to_the_loo")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "_heating_goes_cold")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "_heat_pump_answer")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "_a_person_not_a_hob")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "_hob_heat")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "_iron_fault")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "_kettle_will_not_stop")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "_lifespan")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "_lost_keys")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "_machine_fault")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "_machine_takes")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "_mould")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "_not_a_cook_ask")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "_not_a_machine_that_has_gone")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "_paint_brush_care")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "_pipes")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "_place_smell")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "_the_black_is_not_a_body")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "_pressure_weak")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "_radiator_not_hot")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "_repair_judgement")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "_roof_leak")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "_running")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "_small_appliance_not_heating")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "_smoking_appliance")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "_soft_smell")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "_the_paper_is_in_the_line")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "_washer_price")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "_washer_sound_fault")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "_water_off")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "_where_the_consumable_goes")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "entry")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "the_fault")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "the_filter_of")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "the_stomach_is_what_it_is_about")?;
    let _ = rt::import_from(crate::knowledge::home::ID, "the_trade_to_call")?;
    let _ = rt::import_from(crate::knowledge::lookup::ID, "not_the_heat_of_an_argument")?;
    let _ = rt::import_from(crate::knowledge::lookup::ID, "RING_AS_A_CALL")?;
    let _ = rt::import_from(crate::knowledge::lookup::ID, "a_sanding_job")?;
    let _ = rt::import_from(crate::knowledge::lookup::ID, "asks_where")?;
    v_THE_APPLIANCE_ITSELF = rt::k(K + 51).clone();
    return Ok(V::list({ let mut i179: Vec<V> = Vec::new();
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 52 /* stair-gate */).clone(), rt::k(K + 53).clone(), rt::k(K + 54).clone(), rt::k(K + 55).clone(), V::Int(2), rt::k(K + 56).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 57 /* a-trade-is-not-tipped */).clone(), rt::k(K + 58).clone(), rt::k(K + 59).clone(), rt::k(K + 60).clone(), V::Int(4), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 61 /* who-to-call */).clone(), rt::k(K + 62).clone(), rt::g(crate::knowledge::home::n::G_the_trade_to_call), rt::g(crate::knowledge::home::n::G_NOT_A_TRADE_WORDS), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 63 /* lighting-a-fire */).clone(), rt::k(K + 64).clone(), rt::k(K + 65).clone(), rt::k(K + 66).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 67 /* bleach-on-mould */).clone(), rt::k(K + 68).clone(), rt::k(K + 69).clone(), rt::k(K + 70).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 71 /* mould-bathroom */).clone(), rt::k(K + 72).clone(), rt::g(crate::knowledge::home::n::G__mould), rt::k(K + 73).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(crate::knowledge::home::n::G__the_black_is_not_a_body), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 74 /* damp-or-condensation */).clone(), rt::k(K + 75).clone(), rt::k(K + 76).clone(), rt::k(K + 77).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 78 /* condensation */).clone(), rt::k(K + 79).clone(), rt::k(K + 80).clone(), rt::k(K + 81).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 82 /* misted-double-glazing */).clone(), rt::k(K + 83).clone(), rt::k(K + 84).clone(), rt::k(K + 85).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 86 /* damp */).clone(), rt::k(K + 87).clone(), rt::k(K + 88).clone(), rt::k(K + 89).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 90 /* damp-smell */).clone(), rt::k(K + 91).clone(), rt::k(K + 92).clone(), rt::k(K + 93).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 94 /* roof-leak */).clone(), rt::k(K + 95).clone(), rt::g(crate::knowledge::home::n::G__roof_leak), rt::k(K + 96).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(crate::knowledge::home::n::G__a_mark_that_is_live), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 97 /* damp-patch-ceiling */).clone(), rt::k(K + 98).clone(), rt::k(K + 99).clone(), rt::k(K + 100).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 101 /* broken-window */).clone(), rt::k(K + 102).clone(), rt::g(crate::knowledge::home::n::G__broken_window), rt::k(K + 103).clone(), V::Int(1), rt::k(K + 104).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 105 /* sink-blocked */).clone(), rt::k(K + 106).clone(), rt::k(K + 107).clone(), rt::k(K + 108).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 109 /* toilet-blocked */).clone(), rt::k(K + 110).clone(), rt::k(K + 111).clone(), rt::k(K + 112).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 113 /* rattle-stop */).clone(), rt::k(K + 114).clone(), rt::k(K + 115).clone(), rt::k(K + 116).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 117 /* curtain-rail */).clone(), rt::k(K + 118).clone(), rt::k(K + 119).clone(), rt::k(K + 120).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 121 /* curtains-drag */).clone(), rt::k(K + 122).clone(), rt::k(K + 123).clone(), rt::k(K + 124).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 125 /* tap-drip */).clone(), rt::k(K + 126).clone(), rt::g(n::G__a_dripping_tap), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 127 /* a-washer-two-things */).clone(), rt::k(K + 128).clone(), rt::g(n::G__a_washer_two_things), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(-1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_washer_with_no_other_subject), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 129 /* toilet-running */).clone(), rt::k(K + 130).clone(), rt::k(K + 131).clone(), rt::k(K + 132).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(crate::knowledge::home::n::G__going_to_the_loo), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 133 /* toilet-leak */).clone(), rt::k(K + 134).clone(), rt::k(K + 135).clone(), rt::k(K + 136).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 137 /* tap-pressure-low */).clone(), rt::k(K + 138).clone(), rt::g(crate::knowledge::home::n::G__pressure_weak), rt::k(K + 139).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 140 /* tap-no-water */).clone(), rt::k(K + 141).clone(), rt::k(K + 142).clone(), rt::k(K + 143).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 144 /* limescale */).clone(), rt::k(K + 145).clone(), rt::k(K + 146).clone(), rt::k(K + 147).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 148 /* limescale-why */).clone(), rt::k(K + 149).clone(), rt::k(K + 150).clone(), rt::k(K + 151).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 152 /* rust-marks */).clone(), rt::k(K + 153).clone(), rt::k(K + 154).clone(), rt::k(K + 155).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 156 /* kettle-boil-time */).clone(), rt::k(K + 157).clone(), rt::k(K + 158).clone(), rt::add(rt::k(K + 159), &rt::g(crate::knowledge::home::n::G_JOB_GUARD))?, V::Int(2), rt::k(K + 160).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 161 /* kettle-smell */).clone(), rt::k(K + 162).clone(), rt::k(K + 163).clone(), rt::k(K + 164).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 165 /* kettle-slow */).clone(), rt::k(K + 166).clone(), rt::k(K + 167).clone(), rt::k(K + 168).clone(), V::Int(3), rt::k(K + 169).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 170 /* pipes-freezing */).clone(), rt::k(K + 171).clone(), rt::g(crate::knowledge::home::n::G__pipes), rt::k(K + 172).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 173 /* water-shutoff */).clone(), rt::k(K + 174).clone(), rt::g(crate::knowledge::home::n::G__water_off), rt::k(K + 175).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 176 /* water-less */).clone(), rt::k(K + 177).clone(), rt::k(K + 178).clone(), rt::k(K + 179).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 180 /* gas-shut-off */).clone(), rt::k(K + 181).clone(), rt::k(K + 182).clone(), rt::k(K + 183).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 184 /* boiler-pressure */).clone(), rt::k(K + 185).clone(), rt::k(K + 186).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::k(K + 187).clone()])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 188 /* heating-pressure */).clone(), rt::k(K + 189).clone(), rt::k(K + 186).clone(), rt::k(K + 190).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_gauge_reading), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 191 /* bleed-and-pressure */).clone(), rt::k(K + 192).clone(), rt::k(K + 193).clone(), rt::k(K + 194).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_gauge_reading), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 195 /* boiler-noise */).clone(), V::tuple(vec![rt::k(K + 196).clone(), rt::add(&rt::g(crate::knowledge::home::n::G_MACHINE_SOUNDS), &rt::g(crate::knowledge::home::n::G_NOISE_WORDS))?]), rt::g(crate::knowledge::home::n::G__boiler_noise), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 197 /* boiler-kettling */).clone(), rt::k(K + 198).clone(), rt::k(K + 199).clone(), rt::k(K + 200).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 201 /* radiator-noise */).clone(), rt::k(K + 202).clone(), rt::k(K + 203).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 204 /* heating-goes-cold */).clone(), rt::k(K + 205).clone(), rt::g(crate::knowledge::home::n::G__heating_goes_cold), rt::k(K + 206).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 207 /* radiator-bleed */).clone(), rt::k(K + 208).clone(), rt::k(K + 209).clone(), rt::k(K + 210).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(crate::knowledge::home::n::G__the_boiler_is_not_the_fault), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 211 /* radiator-bleed-key */).clone(), rt::k(K + 212).clone(), rt::k(K + 213).clone(), rt::k(K + 214).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 215 /* radiator-cold-bottom */).clone(), rt::k(K + 216).clone(), rt::k(K + 217).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 218 /* radiator-not-hot */).clone(), rt::k(K + 219).clone(), rt::g(crate::knowledge::home::n::G__radiator_not_hot), rt::k(K + 220).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 221 /* no-hot-water */).clone(), rt::k(K + 222).clone(), rt::k(K + 223).clone(), rt::k(K + 224).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 225 /* shower-cold */).clone(), rt::k(K + 226).clone(), rt::k(K + 227).clone(), rt::k(K + 228).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 229 /* hot-water-temperature */).clone(), rt::k(K + 230).clone(), rt::k(K + 231).clone(), rt::k(K + 232).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 233 /* cold-tap-warm */).clone(), rt::k(K + 234).clone(), rt::k(K + 235).clone(), rt::k(K + 236).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 237 /* heat-pump */).clone(), rt::k(K + 238).clone(), rt::g(crate::knowledge::home::n::G__heat_pump_answer), rt::k(K + 239).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_explainer_keeps_the_explainer), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 240 /* batteries-in-the-bin */).clone(), rt::k(K + 241).clone(), rt::k(K + 242).clone(), rt::k(K + 243).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 244 /* stopcock */).clone(), rt::k(K + 245).clone(), rt::k(K + 246).clone(), rt::k(K + 247).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 248 /* radiator-off */).clone(), rt::k(K + 249).clone(), rt::k(K + 250).clone(), rt::k(K + 251).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 252 /* radiator-leak */).clone(), rt::k(K + 253).clone(), rt::k(K + 254).clone(), rt::k(K + 255).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 256 /* outside-drain */).clone(), rt::k(K + 257).clone(), rt::k(K + 258).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 259 /* sharpening-scissors */).clone(), rt::k(K + 260).clone(), rt::k(K + 261).clone(), rt::k(K + 262).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 263 /* paddling-pool */).clone(), rt::k(K + 264).clone(), rt::k(K + 265).clone(), rt::k(K + 266).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 267 /* hot-tub-care */).clone(), rt::k(K + 268).clone(), rt::k(K + 269).clone(), rt::k(K + 270).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 271 /* empty-a-big-container */).clone(), rt::k(K + 272).clone(), rt::k(K + 273).clone(), rt::k(K + 274).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 275 /* drain-blocked */).clone(), rt::k(K + 276).clone(), rt::k(K + 277).clone(), rt::k(K + 278).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 279 /* down-the-drain */).clone(), rt::k(K + 280).clone(), rt::k(K + 281).clone(), rt::k(K + 282).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 283 /* wash-cycle-time */).clone(), rt::k(K + 284).clone(), rt::k(K + 285).clone(), rt::k(K + 286).clone(), V::Int(4), rt::k(K + 287).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(crate::knowledge::home::n::G__not_a_machine_that_has_gone), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 288 /* washing-outside */).clone(), rt::k(K + 289).clone(), rt::k(K + 290).clone(), rt::k(K + 291).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_a_drying_inside_question), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 292 /* washing-machine-smell */).clone(), rt::k(K + 293).clone(), rt::k(K + 294).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 295 /* washing-machine-mould */).clone(), rt::k(K + 296).clone(), rt::k(K + 297).clone(), rt::k(K + 298).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 299 /* washing-machine-not-heating */).clone(), rt::k(K + 300).clone(), rt::k(K + 301).clone(), rt::k(K + 302).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 303 /* washing-machine-leak */).clone(), rt::k(K + 304).clone(), rt::k(K + 305).clone(), rt::k(K + 306).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_leak_is_a_machines), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 307 /* boiler-age */).clone(), rt::k(K + 308).clone(), rt::k(K + 309).clone(), rt::add(rt::k(K + 310), &rt::g(crate::knowledge::home::n::G_JOB_GUARD))?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 311 /* swap-time */).clone(), rt::k(K + 312).clone(), rt::k(K + 313).clone(), rt::k(K + 314).clone(), V::Int(1), rt::k(K + 315).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 316 /* repair-time */).clone(), rt::k(K + 317).clone(), rt::k(K + 318).clone(), rt::k(K + 319).clone(), V::Int(1), rt::k(K + 315).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 320 /* boiler-broken */).clone(), rt::k(K + 321).clone(), rt::k(K + 322).clone(), rt::k(K + 323).clone(), V::Int(0), rt::k(K + 324).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 325 /* no-heating */).clone(), rt::k(K + 326).clone(), rt::k(K + 327).clone(), rt::k(K + 328).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 329 /* boiler-callout */).clone(), rt::k(K + 330).clone(), rt::k(K + 331).clone(), rt::k(K + 332).clone(), V::Int(2), rt::k(K + 333).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(crate::knowledge::home::n::G__a_visit_not_a_purchase), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 334 /* landlord-damp */).clone(), rt::k(K + 335).clone(), rt::k(K + 336).clone(), rt::k(K + 337).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 338 /* landlord-repairs */).clone(), rt::k(K + 339).clone(), crate::knowledge::lookup::the_fault(&[rt::k(K + 340).clone(), rt::k(K + 341).clone(), rt::default(crate::knowledge::lookup::n::G_the_fault, 2)])?, rt::k(K + 342).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 343 /* withhold-rent */).clone(), rt::k(K + 344).clone(), rt::k(K + 345).clone(), rt::k(K + 346).clone(), V::Int(1), rt::k(K + 347).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 348 /* landlord-says-fix-it-yourself */).clone(), V::tuple(vec![rt::k(K + 349).clone(), rt::g(crate::knowledge::home::n::G_LANDLORD_JOB_FITTINGS)]), rt::g(crate::knowledge::home::n::G_LANDLORD_REPAIR_LETTER), rt::k(K + 350).clone(), V::Int(3), rt::k(K + 351).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 352 /* landlord-selling */).clone(), rt::k(K + 353).clone(), rt::k(K + 354).clone(), rt::k(K + 355).clone(), V::Int(2), rt::k(K + 356).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 357 /* dishwasher */).clone(), rt::k(K + 358).clone(), rt::k(K + 359).clone(), rt::k(K + 360).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 361 /* energy-use-up */).clone(), rt::k(K + 362).clone(), rt::k(K + 363).clone(), rt::k(K + 364).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 365 /* read-a-meter */).clone(), rt::k(K + 366).clone(), rt::k(K + 367).clone(), rt::k(K + 368).clone(), V::Int(1), rt::k(K + 369).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 370 /* smoke-alarm-number */).clone(), rt::k(K + 371).clone(), rt::k(K + 372).clone(), rt::k(K + 373).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 374 /* smoke-alarm-test */).clone(), rt::k(K + 375).clone(), rt::k(K + 376).clone(), rt::k(K + 377).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 378 /* smoke-alarm-beep */).clone(), rt::k(K + 379).clone(), rt::k(K + 380).clone(), rt::k(K + 381).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 382 /* machine-takes */).clone(), V::tuple(vec![rt::g(crate::knowledge::home::n::G_TAKES_THINGS), rt::k(K + 383).clone()]), rt::g(crate::knowledge::home::n::G__machine_takes), rt::k(K + 384).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 385 /* fridge-not-cold */).clone(), rt::k(K + 386).clone(), rt::k(K + 387).clone(), rt::k(K + 388).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 389 /* cool-box-cold */).clone(), rt::k(K + 390).clone(), rt::k(K + 391).clone(), rt::k(K + 392).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 393 /* fridge-first-cold */).clone(), rt::k(K + 394).clone(), rt::k(K + 395).clone(), rt::k(K + 396).clone(), V::Int(1), rt::k(K + 397).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 398 /* oven-heat-up */).clone(), rt::k(K + 399).clone(), rt::k(K + 400).clone(), rt::k(K + 401).clone(), V::Int(1), rt::k(K + 402).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 403 /* fridge-water-inside */).clone(), rt::k(K + 404).clone(), rt::k(K + 405).clone(), rt::k(K + 406).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 407 /* oven-door */).clone(), rt::k(K + 408).clone(), rt::k(K + 409).clone(), rt::k(K + 410).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 411 /* fridge-clean */).clone(), rt::k(K + 412).clone(), rt::k(K + 413).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 414 /* fridge-seal */).clone(), rt::k(K + 415).clone(), rt::k(K + 416).clone(), rt::k(K + 417).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 418 /* fridge-noise */).clone(), V::tuple(vec![rt::k(K + 419).clone(), rt::add(rt::k(K + 420), &rt::g(crate::knowledge::home::n::G_NOISE_WORDS))?]), rt::k(K + 421).clone(), rt::k(K + 422).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 423 /* appliance-hum */).clone(), rt::k(K + 424).clone(), rt::k(K + 425).clone(), rt::k(K + 426).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 427 /* washer-noise */).clone(), V::tuple(vec![rt::k(K + 428).clone(), rt::add(rt::k(K + 429), &rt::g(crate::knowledge::home::n::G_NOISE_WORDS))?]), rt::k(K + 430).clone(), rt::k(K + 431).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 432 /* washer-sound */).clone(), rt::k(K + 433).clone(), rt::g(crate::knowledge::home::n::G__washer_sound_fault), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(crate::knowledge::home::n::G__a_dryer_is_not_a_washer), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 434 /* oven-fan-runs-on */).clone(), rt::k(K + 435).clone(), rt::k(K + 436).clone(), rt::k(K + 437).clone(), V::Int(4), rt::k(K + 438).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 439 /* oven-glass */).clone(), rt::k(K + 440).clone(), rt::k(K + 441).clone(), rt::k(K + 442).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 443 /* oven-grill */).clone(), rt::k(K + 444).clone(), rt::k(K + 445).clone(), rt::k(K + 446).clone(), V::Int(1), rt::k(K + 447).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 448 /* oven-racks */).clone(), rt::k(K + 449).clone(), rt::k(K + 450).clone(), rt::k(K + 451).clone(), V::Int(1), rt::k(K + 452).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 453 /* oven-clean */).clone(), rt::k(K + 454).clone(), rt::k(K + 455).clone(), rt::k(K + 456).clone(), V::Int(0), rt::k(K + 457).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 458 /* oven-grease-risk */).clone(), rt::k(K + 459).clone(), rt::k(K + 460).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::k(K + 461).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 462 /* appliance-smoking */).clone(), V::tuple(vec![rt::g(crate::knowledge::home::n::G__SMOKING_THING), rt::k(K + 463).clone()]), rt::g(crate::knowledge::home::n::G__smoking_appliance), rt::k(K + 464).clone(), V::Int(1), rt::k(K + 463).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 465 /* smoke-alarm-nuisance */).clone(), rt::k(K + 466).clone(), rt::g(crate::knowledge::home::n::G__alarm_nuisance), rt::k(K + 467).clone(), V::Int(1), rt::k(K + 468).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 469 /* slow-cooker-clean */).clone(), rt::k(K + 470).clone(), rt::k(K + 471).clone(), rt::k(K + 472).clone(), V::Int(0), rt::k(K + 473).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 474 /* toaster-clean */).clone(), rt::k(K + 475).clone(), rt::k(K + 476).clone(), rt::k(K + 477).clone(), V::Int(0), rt::k(K + 478).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 479 /* appliance-tripping */).clone(), rt::k(K + 480).clone(), rt::k(K + 481).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::k(K + 482).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 483 /* kitchen-machine-fault */).clone(), V::tuple(vec![rt::k(K + 484).clone(), rt::add(&rt::add(&rt::g(crate::knowledge::home::n::G_MACHINE_BURNING), &rt::g(crate::knowledge::home::n::G_MACHINE_DEAD))?, &rt::g(crate::knowledge::home::n::G_MACHINE_LEAKING))?]), rt::g(crate::knowledge::home::n::G__machine_fault), rt::k(K + 485).clone(), V::Int(1), rt::k(K + 486).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 487 /* appliance-normal-cutout */).clone(), V::tuple(vec![rt::k(K + 488).clone(), rt::g(crate::knowledge::home::n::G_NORMAL_CUTOUT)]), rt::k(K + 489).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 490 /* appliance-cutting-out */).clone(), rt::k(K + 491).clone(), rt::g(crate::knowledge::home::n::G__appliance_cutting_out), rt::add(rt::k(K + 492), &rt::g(crate::knowledge::home::n::G_NORMAL_CUTOUT))?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 493 /* kettle-will-not-switch-off */).clone(), rt::k(K + 494).clone(), rt::g(crate::knowledge::home::n::G__kettle_will_not_stop), rt::k(K + 495).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 496 /* consumer-unit */).clone(), rt::k(K + 497).clone(), rt::g(crate::knowledge::home::n::G__consumer_unit), rt::k(K + 498).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 499 /* fuse-tripping */).clone(), rt::k(K + 500).clone(), rt::k(K + 501).clone(), rt::k(K + 502).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 503 /* fuse-box-trip */).clone(), rt::k(K + 504).clone(), rt::k(K + 505).clone(), rt::k(K + 506).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 507 /* loft-insulation */).clone(), rt::k(K + 508).clone(), rt::k(K + 509).clone(), rt::k(K + 510).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 511 /* paint-quantity */).clone(), rt::k(K + 512).clone(), rt::g(n::G__paint_for_the_room), rt::k(K + 513).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 514 /* wallpaper-quantity */).clone(), rt::k(K + 515).clone(), rt::g(n::G__wallpaper_for_the_room), rt::k(K + 516).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 517 /* bulk-quantity */).clone(), rt::k(K + 518).clone(), rt::k(K + 519).clone(), rt::k(K + 520).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["u"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_u = a[0].clone();
    Ok(V::Bool(!rt::truthy(&crate::knowledge::lookup::a_sanding_job(&[v_u.clone()])?)))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 521 /* sanding-before-painting */).clone(), rt::k(K + 522).clone(), rt::k(K + 523).clone(), rt::k(K + 524).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["u"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_u = a[0].clone();
    Ok(V::Bool(!rt::truthy(&rt::b(B::re_search, &[rt::k(K + 525 /* \\bor\\b[^.?]*\\bfirst\\b|\\bfirst\\b[^.?]*\\bor\\b */).clone(), rt::str(&{ let o183 = rt::get(&{ let o185 = v_u.clone(); if rt::truthy(&o185) { o185 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o183) { o183 } else { { let o180 = rt::get(&{ let o182 = v_u.clone(); if rt::truthy(&o182) { o182 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o180) { o180 } else { rt::k(K + 1 /*  */).clone() } } } }), V::Int(2)], &[])?)))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 526 /* which-paint */).clone(), rt::k(K + 527).clone(), rt::k(K + 528).clone(), rt::k(K + 529).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 530 /* paint-over-a-colour */).clone(), rt::k(K + 531).clone(), rt::k(K + 532).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 533 /* paint-room */).clone(), rt::k(K + 534).clone(), rt::k(K + 535).clone(), rt::k(K + 536).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 537 /* paint-drying-time */).clone(), rt::k(K + 538).clone(), rt::k(K + 539).clone(), rt::k(K + 540).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 541 /* filler-drying-time */).clone(), rt::k(K + 542).clone(), rt::k(K + 543).clone(), rt::k(K + 544).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 545 /* paint-drying-fast */).clone(), rt::k(K + 546).clone(), rt::k(K + 547).clone(), rt::k(K + 548).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 549 /* paint-keeping */).clone(), rt::k(K + 550).clone(), rt::k(K + 551).clone(), rt::k(K + 552).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 553 /* paint-too-dark */).clone(), rt::k(K + 554).clone(), rt::k(K + 555).clone(), rt::k(K + 556).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 557 /* woodchip-off */).clone(), rt::k(K + 558).clone(), rt::k(K + 559).clone(), rt::k(K + 560).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 561 /* wallpaper-peeling */).clone(), rt::k(K + 562).clone(), rt::k(K + 563).clone(), rt::k(K + 564).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 565 /* paint-over-wallpaper */).clone(), rt::k(K + 566).clone(), rt::k(K + 567).clone(), rt::k(K + 568).clone(), V::Int(0), rt::k(K + 569).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 570 /* wallpaper-off */).clone(), rt::k(K + 571).clone(), rt::k(K + 572).clone(), rt::k(K + 573).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 574 /* wallpaper-mark */).clone(), rt::k(K + 575).clone(), rt::k(K + 576).clone(), rt::k(K + 577).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 578 /* paint-over-gloss */).clone(), rt::k(K + 579).clone(), rt::k(K + 580).clone(), rt::add(rt::k(K + 581), &rt::g(crate::knowledge::home::n::G__TAKING_PAINT_OFF))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 582 /* paint-bathroom */).clone(), rt::k(K + 583).clone(), rt::k(K + 584).clone(), rt::add(rt::k(K + 585), &rt::g(crate::knowledge::home::n::G__TAKING_PAINT_OFF))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 586 /* paint-time */).clone(), rt::k(K + 587).clone(), rt::k(K + 588).clone(), rt::k(K + 589).clone(), V::Int(1), rt::k(K + 590).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 591 /* paint-life */).clone(), rt::k(K + 592).clone(), rt::k(K + 593).clone(), rt::k(K + 594).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 595 /* paint-coats */).clone(), rt::k(K + 596).clone(), rt::k(K + 597).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 598 /* plaster-dries */).clone(), rt::k(K + 599).clone(), rt::k(K + 600).clone(), rt::k(K + 601).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 602 /* paint-streaks */).clone(), rt::k(K + 603).clone(), rt::k(K + 604).clone(), rt::add(&rt::g(crate::knowledge::home::n::G__TAKING_PAINT_OFF), rt::k(K + 605))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 606 /* paint-brush-care */).clone(), rt::k(K + 607).clone(), rt::g(crate::knowledge::home::n::G__paint_brush_care), rt::k(K + 608).clone(), V::Int(3), rt::k(K + 609).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 610 /* paint-spilt-on-a-soft-thing */).clone(), rt::k(K + 611).clone(), rt::k(K + 612).clone(), rt::k(K + 613).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 614 /* paint-thin */).clone(), rt::k(K + 615).clone(), rt::k(K + 616).clone(), rt::k(K + 617).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 618 /* paint-ceiling */).clone(), rt::k(K + 619).clone(), rt::k(K + 620).clone(), rt::add(&rt::g(crate::knowledge::home::n::G__TAKING_PAINT_OFF), rt::k(K + 621))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 622 /* paint-door */).clone(), rt::k(K + 623).clone(), rt::k(K + 624).clone(), rt::add(rt::k(K + 625), &rt::g(crate::knowledge::home::n::G__TAKING_PAINT_OFF))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 626 /* paint-radiator */).clone(), rt::k(K + 627).clone(), rt::k(K + 628).clone(), rt::g(crate::knowledge::home::n::G__TAKING_PAINT_OFF), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 629 /* paint-floor */).clone(), rt::k(K + 630).clone(), rt::k(K + 631).clone(), rt::add(rt::k(K + 632), &rt::g(crate::knowledge::home::n::G__TAKING_PAINT_OFF))?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 633 /* paint-concrete-floor */).clone(), rt::k(K + 634).clone(), rt::k(K + 635).clone(), rt::add(rt::k(K + 636), &rt::g(crate::knowledge::home::n::G__TAKING_PAINT_OFF))?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 637 /* varnish-floor */).clone(), rt::k(K + 638).clone(), rt::k(K + 639).clone(), rt::add(rt::k(K + 640), &rt::g(crate::knowledge::home::n::G__TAKING_PAINT_OFF))?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 641 /* paint-skirting */).clone(), rt::k(K + 642).clone(), rt::k(K + 643).clone(), rt::add(rt::k(K + 644), &rt::g(crate::knowledge::home::n::G__TAKING_PAINT_OFF))?, V::Int(0), rt::k(K + 645).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 646 /* paint-window */).clone(), rt::k(K + 647).clone(), rt::k(K + 648).clone(), rt::add(rt::k(K + 649), &rt::g(crate::knowledge::home::n::G__TAKING_PAINT_OFF))?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 650 /* wallpaper-hang */).clone(), rt::k(K + 651).clone(), rt::k(K + 652).clone(), rt::k(K + 653).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(crate::knowledge::home::n::G__the_paper_is_in_the_line), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 654 /* paint-tiles */).clone(), rt::k(K + 655).clone(), rt::k(K + 656).clone(), rt::add(rt::k(K + 657), &rt::g(crate::knowledge::home::n::G__TAKING_PAINT_OFF))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 658 /* paint-garden-wood */).clone(), rt::k(K + 659).clone(), rt::k(K + 660).clone(), rt::add(rt::k(K + 661), &rt::g(crate::knowledge::home::n::G__TAKING_PAINT_OFF))?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 662 /* paint-furniture */).clone(), rt::k(K + 663).clone(), rt::k(K + 664).clone(), rt::add(rt::k(K + 665), &rt::g(crate::knowledge::home::n::G__TAKING_PAINT_OFF))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 666 /* paint-flaking */).clone(), rt::k(K + 667).clone(), rt::k(K + 668).clone(), rt::k(K + 669).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 670 /* paint-strip */).clone(), rt::k(K + 671).clone(), rt::k(K + 672).clone(), rt::k(K + 673).clone(), V::Int(1), rt::k(K + 674).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 675 /* paint-on-hands */).clone(), rt::k(K + 676).clone(), rt::k(K + 677).clone(), rt::k(K + 678).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 679 /* red-wine-carpet */).clone(), rt::k(K + 680).clone(), rt::k(K + 681).clone(), rt::k(K + 682).clone(), V::Int(0), rt::k(K + 683).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 684 /* rug-not-slipping */).clone(), rt::k(K + 685).clone(), rt::k(K + 686).clone(), rt::k(K + 687).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 688 /* clean-furnishing */).clone(), rt::k(K + 689).clone(), rt::k(K + 690).clone(), rt::add(rt::k(K + 691), &rt::g(crate::knowledge::home::n::G_LETTING))?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 692 /* carpet-stain */).clone(), rt::k(K + 693).clone(), rt::k(K + 694).clone(), rt::add(rt::k(K + 695), &rt::g(crate::knowledge::home::n::G_LETTING))?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 696 /* sofa-stain */).clone(), rt::k(K + 697).clone(), rt::k(K + 698).clone(), rt::add(rt::k(K + 699), &rt::g(crate::knowledge::home::n::G_LETTING))?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 700 /* grout-clean */).clone(), rt::k(K + 701).clone(), rt::k(K + 702).clone(), rt::k(K + 703).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 704 /* loose-tile */).clone(), rt::k(K + 705).clone(), rt::k(K + 706).clone(), rt::k(K + 707).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 708 /* floor-scratch */).clone(), rt::k(K + 709).clone(), rt::k(K + 710).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 711 /* hole-in-wall */).clone(), rt::k(K + 712).clone(), rt::k(K + 713).clone(), rt::k(K + 714).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 715 /* fitting-repair */).clone(), rt::k(K + 716).clone(), rt::g(crate::knowledge::home::n::G__fitting_repair), rt::add(rt::k(K + 717), &rt::g(crate::knowledge::home::n::G_FITTING_SHARED_STANDDOWN))?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 718 /* drawer-runners-rub */).clone(), rt::k(K + 719).clone(), rt::k(K + 720).clone(), rt::k(K + 721).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 722 /* door-creak */).clone(), rt::k(K + 723).clone(), rt::k(K + 724).clone(), rt::k(K + 725).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 726 /* floorboard-creak */).clone(), rt::k(K + 727).clone(), rt::k(K + 728).clone(), rt::k(K + 729).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 730 /* carpet-clean */).clone(), rt::k(K + 731).clone(), rt::k(K + 732).clone(), rt::k(K + 733).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 734 /* wood-polish */).clone(), rt::k(K + 735).clone(), rt::k(K + 736).clone(), rt::k(K + 737).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 738 /* wood-stain */).clone(), rt::k(K + 739).clone(), rt::k(K + 740).clone(), rt::k(K + 741).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 742 /* wood-chip-fill */).clone(), rt::k(K + 743).clone(), rt::k(K + 744).clone(), rt::k(K + 745).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 746 /* wood-dent */).clone(), rt::k(K + 747).clone(), rt::k(K + 748).clone(), rt::k(K + 749).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 750 /* chair-wobble */).clone(), rt::k(K + 751).clone(), rt::k(K + 752).clone(), rt::k(K + 753).clone(), V::Int(0), rt::k(K + 754).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_chair_and_not_a_body), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 755 /* a-fan-that-rocks */).clone(), rt::k(K + 756).clone(), rt::g(n::G__the_fan_stopped), rt::k(K + 757).clone(), V::Int(1), rt::k(K + 758).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 759 /* chair-broken */).clone(), rt::k(K + 760).clone(), rt::k(K + 761).clone(), rt::k(K + 762).clone(), V::Int(4), rt::k(K + 763).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok(V::Bool(!rt::truthy(&crate::knowledge::body::the_stomach_is_what_it_is_about(&[v_understood.clone()])?)))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 764 /* thing-part-hurts */).clone(), V::tuple(vec![rt::b(B::tuple, &[rt::b(B::sorted, &[rt::g(crate::knowledge::home::n::G_THING_PARTS)], &[])?], &[])?, rt::k(K + 765).clone()]), rt::k(K + 766).clone(), rt::k(K + 767).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok({ let o186 = crate::knowledge::body::_a_thing_owns_the_part(&[v_understood.clone()])?; if !rt::truthy(&o186) { o186 } else { V::Bool(!rt::truthy(&crate::knowledge::body::the_stomach_is_what_it_is_about(&[v_understood.clone()])?)) } })
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 768 /* bath-seal */).clone(), rt::k(K + 769).clone(), rt::k(K + 770).clone(), rt::k(K + 771).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 772 /* toilet-seat-wobble */).clone(), rt::k(K + 773).clone(), rt::k(K + 774).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 775 /* washer-wobble */).clone(), rt::k(K + 776).clone(), rt::k(K + 777).clone(), rt::k(K + 778).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 779 /* curtain-measure */).clone(), rt::k(K + 780).clone(), rt::k(K + 781).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 782 /* hang-picture */).clone(), rt::k(K + 783).clone(), rt::k(K + 784).clone(), rt::k(K + 785).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 786 /* energy-bill */).clone(), rt::k(K + 787).clone(), rt::k(K + 788).clone(), rt::k(K + 789).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 790 /* heating-all-day */).clone(), rt::k(K + 791).clone(), rt::k(K + 792).clone(), rt::k(K + 793).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 794 /* heating-while-away */).clone(), rt::k(K + 795).clone(), rt::k(K + 796).clone(), rt::k(K + 797).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 798 /* cheapest-hours */).clone(), rt::k(K + 799).clone(), rt::k(K + 800).clone(), rt::k(K + 801).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok(V::Bool(!rt::truthy(&crate::knowledge::lookup::asks_where(&[v_understood.clone()])?)))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 802 /* cold-house-even-with-the-heating-on */).clone(), rt::k(K + 803).clone(), rt::k(K + 804).clone(), rt::k(K + 805).clone(), V::Int(1), rt::k(K + 806).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 807 /* heat-a-room */).clone(), rt::k(K + 808).clone(), rt::k(K + 809).clone(), rt::add(rt::k(K + 810), &v_THE_APPLIANCE_ITSELF)?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["u"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_u = a[0].clone();
    Ok({ let o187 = crate::knowledge::home::_a_room_being_heated(&[v_u.clone()])?; if !rt::truthy(&o187) { o187 } else { crate::knowledge::lookup::not_the_heat_of_an_argument(&[v_u.clone()])? } })
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 811 /* tap-loose */).clone(), rt::k(K + 812).clone(), rt::k(K + 813).clone(), rt::k(K + 814).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 815 /* cupboard-door-hinge */).clone(), rt::k(K + 816).clone(), rt::k(K + 817).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 818 /* heating-on-by-itself */).clone(), rt::k(K + 819).clone(), rt::k(K + 820).clone(), rt::k(K + 821).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 822 /* door-rubbing */).clone(), rt::k(K + 823).clone(), rt::k(K + 824).clone(), rt::k(K + 825).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 826 /* door-lock-stiff */).clone(), rt::k(K + 827).clone(), rt::g(crate::knowledge::home::n::G__door_lock_stiff), rt::k(K + 828).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 829 /* key-broken-in-lock */).clone(), rt::k(K + 830).clone(), rt::k(K + 831).clone(), rt::k(K + 832).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 833 /* lost-house-keys */).clone(), rt::k(K + 834).clone(), rt::g(crate::knowledge::home::n::G__lost_keys), rt::k(K + 835).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 836 /* change-a-lock */).clone(), rt::k(K + 837).clone(), rt::k(K + 838).clone(), rt::k(K + 839).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 840 /* stop-locking-yourself-out */).clone(), rt::k(K + 841).clone(), rt::k(K + 842).clone(), rt::k(K + 843).clone(), V::Int(1), rt::k(K + 844).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 845 /* door-handle-loose */).clone(), rt::k(K + 846).clone(), rt::k(K + 847).clone(), rt::k(K + 848).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 849 /* window-painted-shut */).clone(), rt::k(K + 850).clone(), rt::k(K + 851).clone(), rt::k(K + 852).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 853 /* door-slam-wind */).clone(), rt::k(K + 854).clone(), rt::k(K + 855).clone(), rt::k(K + 856).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 857 /* door-wont-open */).clone(), rt::k(K + 858).clone(), rt::k(K + 859).clone(), rt::k(K + 860).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 861 /* hinge-sag */).clone(), rt::k(K + 862).clone(), rt::k(K + 863).clone(), rt::k(K + 864).clone(), V::Int(0), rt::k(K + 865).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 866 /* fence-panel */).clone(), rt::k(K + 867).clone(), rt::k(K + 868).clone(), rt::add(&rt::g(crate::knowledge::home::n::G_NOT_A_FENCE_JOB), rt::k(K + 869))?, V::Int(1), rt::k(K + 870).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 871 /* fence-post */).clone(), rt::k(K + 872).clone(), rt::k(K + 873).clone(), rt::add(&rt::g(crate::knowledge::home::n::G_NOT_A_FENCE_JOB), rt::k(K + 874))?, V::Int(1), rt::k(K + 875).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 876 /* fence-treat */).clone(), rt::k(K + 877).clone(), rt::k(K + 878).clone(), rt::add(&rt::g(crate::knowledge::home::n::G_NOT_A_FENCE_JOB), rt::k(K + 879))?, V::Int(2), rt::k(K + 880).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 881 /* fence-height */).clone(), rt::k(K + 882).clone(), rt::k(K + 883).clone(), rt::add(&rt::g(crate::knowledge::home::n::G_NOT_A_FENCE_JOB), rt::k(K + 884))?, V::Int(0), rt::k(K + 885).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 886 /* fence-gravel-board */).clone(), rt::k(K + 887).clone(), rt::k(K + 888).clone(), rt::add(&rt::g(crate::knowledge::home::n::G_NOT_A_FENCE_JOB), rt::k(K + 889))?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 890 /* fence-build */).clone(), rt::k(K + 891).clone(), rt::k(K + 892).clone(), rt::add(&rt::g(crate::knowledge::home::n::G_NOT_A_FENCE_JOB), rt::k(K + 893))?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(crate::knowledge::home::n::G__a_fence_is_named), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 894 /* fence-owner */).clone(), rt::k(K + 895).clone(), rt::k(K + 896).clone(), rt::add(&rt::g(crate::knowledge::home::n::G_NOT_A_FENCE_JOB), rt::k(K + 897))?, V::Int(1), rt::k(K + 898).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 899 /* neighbour-hedge-light */).clone(), rt::k(K + 900).clone(), rt::k(K + 901).clone(), rt::add(&rt::g(crate::knowledge::home::n::G_NOT_A_FENCE_JOB), rt::k(K + 902))?, V::Int(0), rt::k(K + 903).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 904 /* locked-in-a-room */).clone(), rt::k(K + 905).clone(), rt::k(K + 906).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 907 /* draughts */).clone(), rt::k(K + 908).clone(), rt::k(K + 909).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 910 /* door-banging */).clone(), rt::k(K + 911).clone(), rt::k(K + 912).clone(), rt::add(&rt::add(rt::k(K + 913), &rt::g(crate::knowledge::home::n::G_APPLIANCE_DOOR_WORDS))?, rt::k(K + 914))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 915 /* moving-pack */).clone(), rt::k(K + 916).clone(), rt::k(K + 917).clone(), rt::g(crate::knowledge::home::n::G_BODY_WORDS), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 918 /* moving-cheap */).clone(), rt::k(K + 919).clone(), rt::k(K + 920).clone(), rt::k(K + 921).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 922 /* moving-admin */).clone(), rt::k(K + 923).clone(), rt::k(K + 924).clone(), rt::k(K + 925).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 926 /* moving-packing-plan */).clone(), rt::k(K + 927).clone(), rt::k(K + 928).clone(), rt::add(rt::k(K + 929), &rt::g(crate::knowledge::home::n::G_BODY_WORDS))?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 930 /* packing-time */).clone(), rt::k(K + 931).clone(), rt::k(K + 932).clone(), rt::add(rt::k(K + 933), &rt::g(crate::knowledge::home::n::G_BODY_WORDS))?, V::Int(0), rt::k(K + 934).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 935 /* packing-breakables */).clone(), rt::k(K + 936).clone(), rt::k(K + 937).clone(), rt::k(K + 938).clone(), V::Int(0), rt::k(K + 939).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 940 /* packing-a-kitchen */).clone(), rt::k(K + 941).clone(), rt::k(K + 942).clone(), rt::k(K + 943).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_kitchen_stuff_is_a_take_up), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 944 /* moving-with-kids */).clone(), rt::k(K + 945).clone(), rt::k(K + 946).clone(), rt::k(K + 947).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_child_or_a_telling), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 948 /* piano-move */).clone(), rt::k(K + 949).clone(), rt::k(K + 950).clone(), rt::k(K + 951).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 952 /* first-night */).clone(), rt::k(K + 953).clone(), rt::g(crate::knowledge::home::n::G_FIRST_NIGHT_BOX), rt::k(K + 954).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 955 /* just-moved-in */).clone(), rt::k(K + 956).clone(), rt::g(crate::knowledge::home::n::G_FIRST_NIGHT_BOX), rt::k(K + 957).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok(V::Bool(!rt::truthy(&crate::knowledge::body::the_stomach_is_what_it_is_about(&[v_understood.clone()])?)))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 958 /* keep-room-cool */).clone(), rt::k(K + 959).clone(), rt::k(K + 960).clone(), rt::add(&v_THE_APPLIANCE_ITSELF, rt::k(K + 961))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 962 /* room-no-window */).clone(), rt::k(K + 963).clone(), rt::k(K + 964).clone(), rt::k(K + 965).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 966 /* window-bigger */).clone(), rt::k(K + 967).clone(), rt::k(K + 968).clone(), rt::k(K + 969).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 970 /* window-wont-open */).clone(), rt::k(K + 971).clone(), rt::k(K + 972).clone(), rt::k(K + 973).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 974 /* sleep-hot-night */).clone(), rt::k(K + 975).clone(), rt::k(K + 976).clone(), rt::k(K + 977).clone(), V::Int(0), rt::k(K + 978).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 979 /* lumpy-pillow */).clone(), rt::k(K + 980).clone(), rt::k(K + 981).clone(), rt::k(K + 982).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 983 /* bed-uncomfortable */).clone(), rt::k(K + 984).clone(), rt::k(K + 985).clone(), rt::k(K + 986).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 987 /* fan-vs-aircon */).clone(), rt::k(K + 988).clone(), rt::k(K + 989).clone(), rt::k(K + 990).clone(), V::Int(0), rt::k(K + 991).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 992 /* appliance-life */).clone(), V::tuple(vec![rt::g(crate::knowledge::home::n::G_LIFE_NAMES), rt::g(crate::knowledge::home::n::G_LIFE_ASK)]), rt::g(crate::knowledge::home::n::G__lifespan), rt::add(&rt::add(&rt::g(crate::knowledge::home::n::G_LIFE_GUARD), &rt::g(crate::knowledge::home::n::G_JOB_GUARD))?, rt::k(K + 993))?, V::Int(4), rt::g(crate::knowledge::home::n::G_LIFE_ASK), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 994 /* bedding-finished */).clone(), rt::k(K + 995).clone(), rt::g(crate::knowledge::home::n::G__lifespan), rt::k(K + 996).clone(), V::Int(2), rt::k(K + 997).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 998 /* running-cost */).clone(), V::tuple(vec![rt::g(crate::knowledge::home::n::G_RUNNING_WORDS), rt::g(crate::knowledge::home::n::G_COST_WORDS)]), rt::g(crate::knowledge::home::n::G__running), rt::k(K + 999).clone(), V::Int(2), rt::g(crate::knowledge::home::n::G_COST_WORDS), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1000 /* freezer-defrost */).clone(), rt::k(K + 1001).clone(), rt::k(K + 1002).clone(), rt::k(K + 1003).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1004 /* fridge-frost */).clone(), rt::k(K + 1005).clone(), rt::k(K + 1006).clone(), rt::k(K + 1007).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1008 /* frost-free-freezer */).clone(), rt::k(K + 1009).clone(), rt::k(K + 1010).clone(), rt::k(K + 1011).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1012 /* how-often-to-defrost */).clone(), rt::k(K + 1013).clone(), rt::k(K + 1014).clone(), rt::k(K + 1015).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1016 /* appliance-broken */).clone(), rt::k(K + 1017).clone(), rt::k(K + 1018).clone(), rt::k(K + 1019).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(crate::knowledge::home::n::G__not_a_cook_ask), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.extend(rt::collect(&rt::b(B::list, &[self::_the_stopped_fixture_entries(&[rt::g(crate::knowledge::lookup::n::G_entry)])?], &[])?)?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1020 /* repair-or-replace */).clone(), rt::k(K + 1021).clone(), rt::g(crate::knowledge::home::n::G__repair_judgement), rt::k(K + 1022).clone(), V::Int(2), rt::k(K + 1023).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1024 /* extractor-fan-noisy */).clone(), rt::k(K + 1025).clone(), crate::knowledge::home::the_filter_of(&[rt::k(K + 1026).clone(), rt::g(crate::knowledge::home::n::G_EXTRACTOR_GREASE_FILTER)])?, rt::k(K + 1027).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1028 /* place-smell */).clone(), rt::k(K + 1029).clone(), rt::g(crate::knowledge::home::n::G__place_smell), rt::k(K + 1030).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1031 /* soft-thing-smell */).clone(), rt::k(K + 1032).clone(), rt::g(crate::knowledge::home::n::G__soft_smell), rt::k(K + 1033).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1034 /* fridge-smell */).clone(), rt::k(K + 1035).clone(), rt::k(K + 1036).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_the_food_in_the_fridge), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1037 /* appliance-noise */).clone(), V::tuple(vec![rt::k(K + 1038).clone(), rt::add(rt::k(K + 1039), &rt::g(crate::knowledge::home::n::G_NOISE_WORDS))?]), rt::g(crate::knowledge::home::n::G__appliance_noise), rt::k(K + 1040).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1041 /* washing-machine-wont-stop */).clone(), rt::k(K + 1042).clone(), rt::k(K + 1043).clone(), rt::k(K + 1044).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1045 /* washing-machine-wont-drain */).clone(), rt::k(K + 1046).clone(), rt::k(K + 1047).clone(), rt::k(K + 1048).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_machine_that_will_not_empty), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1049 /* washing-machine-filter */).clone(), rt::k(K + 1050).clone(), crate::knowledge::home::the_filter_of(&[rt::k(K + 1051).clone(), rt::g(crate::knowledge::home::n::G_WASHING_MACHINE_FILTER)])?, rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1052 /* washing-machine-drawer */).clone(), rt::k(K + 1053).clone(), rt::k(K + 1054).clone(), rt::k(K + 1055).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1056 /* washing-machine-descale */).clone(), rt::k(K + 1057).clone(), rt::k(K + 1058).clone(), rt::k(K + 1059).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1060 /* tumble-dryer-filter */).clone(), rt::k(K + 1061).clone(), crate::knowledge::home::the_filter_of(&[rt::k(K + 1062).clone(), rt::g(crate::knowledge::home::n::G_TUMBLE_DRYER_FILTER)])?, rt::k(K + 1063).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1064 /* washing-machine-door-stuck */).clone(), rt::k(K + 1065).clone(), rt::k(K + 1066).clone(), rt::k(K + 1067).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1068 /* dishwasher-wont-drain */).clone(), rt::k(K + 1069).clone(), rt::k(K + 1070).clone(), rt::k(K + 1071).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1072 /* dishwasher-leak */).clone(), rt::k(K + 1073).clone(), rt::k(K + 1074).clone(), rt::k(K + 1075).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1076 /* machine-consumables */).clone(), rt::k(K + 1077).clone(), rt::g(crate::knowledge::home::n::G__where_the_consumable_goes), rt::k(K + 1078).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(crate::knowledge::home::n::G__a_machine_consumable), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1079 /* dishwasher-wet */).clone(), rt::k(K + 1080).clone(), rt::k(K + 1081).clone(), rt::k(K + 1082).clone(), V::Int(0), rt::k(K + 1083).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1084 /* heating-programmer */).clone(), rt::k(K + 1085).clone(), rt::k(K + 1086).clone(), rt::k(K + 1087).clone(), V::Int(0), rt::k(K + 1088).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1089 /* boiler-flow */).clone(), rt::k(K + 1090).clone(), rt::k(K + 1091).clone(), rt::k(K + 1092).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(crate::knowledge::home::n::G_not_a_sound), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1093 /* where-is-the-model-number */).clone(), rt::k(K + 1094).clone(), rt::k(K + 1095).clone(), rt::k(K + 1096).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1097 /* radiator-turn-down */).clone(), rt::k(K + 1098).clone(), rt::k(K + 1099).clone(), rt::k(K + 1100).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1101 /* thermostat-battery */).clone(), rt::k(K + 1102).clone(), rt::k(K + 1103).clone(), rt::k(K + 1104).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1105 /* heating-temperature */).clone(), rt::k(K + 1106).clone(), rt::k(K + 1107).clone(), rt::k(K + 1108).clone(), V::Int(0), rt::k(K + 1109).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1110 /* boiler-leak */).clone(), rt::k(K + 1111).clone(), rt::k(K + 1112).clone(), rt::k(K + 1113).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1114 /* leak-under-sink */).clone(), rt::k(K + 1115).clone(), rt::k(K + 1116).clone(), rt::k(K + 1117).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1118 /* flooded-room */).clone(), rt::k(K + 1119).clone(), rt::k(K + 1120).clone(), rt::k(K + 1121).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1122 /* water-coming-in */).clone(), rt::k(K + 1123).clone(), rt::k(K + 1124).clone(), rt::k(K + 1125).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1126 /* fruit-flies */).clone(), rt::k(K + 1127).clone(), rt::k(K + 1128).clone(), rt::k(K + 1129).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(true), rt::g(n::G__the_fly_is_not_a_verb), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1130 /* house-smell-nice */).clone(), rt::k(K + 1131).clone(), rt::k(K + 1132).clone(), rt::k(K + 1133).clone(), V::Int(0), rt::k(K + 1134).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1135 /* gutters */).clone(), rt::k(K + 1136).clone(), rt::k(K + 1137).clone(), rt::k(K + 1138).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1139 /* gutter-leak */).clone(), rt::k(K + 1140).clone(), rt::k(K + 1141).clone(), rt::k(K + 1142).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1143 /* fence-repair */).clone(), rt::k(K + 1144).clone(), rt::k(K + 1145).clone(), rt::k(K + 1146).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1147 /* fence-post-depth */).clone(), rt::k(K + 1148).clone(), rt::k(K + 1149).clone(), rt::add(&rt::g(crate::knowledge::home::n::G_NOT_A_FENCE_JOB), rt::k(K + 1150))?, V::Int(1), rt::k(K + 1151).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1152 /* fence-post-set */).clone(), rt::k(K + 1153).clone(), rt::k(K + 1154).clone(), rt::add(&rt::g(crate::knowledge::home::n::G_NOT_A_FENCE_JOB), rt::k(K + 1155))?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1156 /* fence-post-spacing */).clone(), rt::k(K + 1157).clone(), rt::k(K + 1158).clone(), rt::add(&rt::g(crate::knowledge::home::n::G_NOT_A_FENCE_JOB), rt::k(K + 1159))?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1160 /* fence-post-size */).clone(), rt::k(K + 1161).clone(), rt::k(K + 1162).clone(), rt::add(&rt::g(crate::knowledge::home::n::G_NOT_A_FENCE_JOB), rt::k(K + 1163))?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1164 /* fence-paint */).clone(), rt::k(K + 1165).clone(), rt::k(K + 1166).clone(), rt::k(K + 1167).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1168 /* fence-windproof */).clone(), rt::k(K + 1169).clone(), rt::k(K + 1170).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1171 /* patio-slab-loose */).clone(), rt::k(K + 1172).clone(), rt::k(K + 1173).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1174 /* bricklaying-mortar */).clone(), rt::k(K + 1175).clone(), rt::k(K + 1176).clone(), rt::k(K + 1177).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1178 /* block-paving-bed */).clone(), rt::k(K + 1179).clone(), rt::k(K + 1180).clone(), rt::k(K + 1181).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1182 /* too-much-rubbish */).clone(), rt::k(K + 1183).clone(), rt::k(K + 1184).clone(), rt::k(K + 1185).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1186 /* empty-the-kitchen-bin */).clone(), rt::k(K + 1187).clone(), rt::k(K + 1188).clone(), rt::k(K + 1189).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["read"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_read = a[0].clone();
    Ok(V::Bool(!rt::truthy(&crate::understanding::topics::the_bin_is_on_a_machine(&[v_read.clone()])?)))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1190 /* boiler-service-duration */).clone(), rt::k(K + 1191).clone(), rt::k(K + 1192).clone(), rt::add(rt::k(K + 1193), &rt::g(n::G_A_AGE_OWNED))?, V::Int(3), rt::k(K + 1194).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1195 /* boiler-service */).clone(), rt::k(K + 1196).clone(), rt::k(K + 1197).clone(), rt::k(K + 1198).clone(), V::Int(0), rt::k(K + 1199).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1200 /* boiler-service-diy */).clone(), V::tuple(vec![rt::k(K + 1201).clone(), rt::add(&rt::g(n::G_BOILER_DIY), rt::k(K + 1202))?]), rt::k(K + 1203).clone(), rt::k(K + 1204).clone(), V::Int(4), rt::add(&rt::g(n::G_BOILER_DIY), rt::k(K + 1205))?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__an_ask_about_servicing_my_own), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1206 /* damage-deduction */).clone(), rt::k(K + 1207).clone(), rt::k(K + 1208).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1209 /* deposit-back */).clone(), rt::k(K + 1210).clone(), rt::k(K + 1211).clone(), rt::k(K + 1212).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1213 /* washing-machine-size */).clone(), rt::k(K + 1214).clone(), rt::k(K + 1215).clone(), rt::k(K + 1216).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_a_washer_of_another_kind), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1217 /* deposit-return-days */).clone(), rt::k(K + 1218).clone(), rt::k(K + 1219).clone(), rt::k(K + 1220).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_deposit_coming_back), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1221 /* washing-machine-spin */).clone(), rt::k(K + 1222).clone(), rt::k(K + 1223).clone(), rt::k(K + 1224).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1225 /* hob-scratch */).clone(), rt::k(K + 1226).clone(), rt::k(K + 1227).clone(), rt::k(K + 1228).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1229 /* hob-ring-price */).clone(), rt::k(K + 1230).clone(), rt::k(K + 1231).clone(), rt::k(K + 1232).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1233 /* fitting-a-wood-burner */).clone(), rt::k(K + 1234).clone(), rt::k(K + 1235).clone(), rt::k(K + 1236).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1237 /* hob-heat */).clone(), rt::k(K + 1238).clone(), rt::g(crate::knowledge::home::n::G__hob_heat), rt::add(rt::k(K + 1239), &rt::g(crate::knowledge::lookup::n::G_RING_AS_A_CALL))?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(crate::knowledge::home::n::G__a_person_not_a_hob), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1240 /* iron-fault */).clone(), rt::k(K + 1241).clone(), rt::g(crate::knowledge::home::n::G__iron_fault), rt::k(K + 1242).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1243 /* dryer-not-heating */).clone(), rt::k(K + 1244).clone(), rt::g(crate::knowledge::home::n::G__dryer_heat), rt::k(K + 1245).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1246 /* dryer-smells */).clone(), rt::k(K + 1247).clone(), rt::k(K + 1248).clone(), rt::k(K + 1249).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1250 /* hair-dryer-not-hot */).clone(), rt::k(K + 1251).clone(), rt::g(n::G__hair_dryer), rt::k(K + 1252).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1253 /* dryer-vent */).clone(), rt::k(K + 1254).clone(), rt::k(K + 1255).clone(), rt::k(K + 1256).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1257 /* dryer-smells-of-burning */).clone(), rt::k(K + 1258).clone(), rt::k(K + 1259).clone(), rt::k(K + 1260).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1261 /* dryer-drum-not-turning */).clone(), rt::k(K + 1262).clone(), rt::k(K + 1263).clone(), rt::k(K + 1264).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1265 /* vacuum-suction */).clone(), rt::k(K + 1266).clone(), rt::k(K + 1267).clone(), rt::k(K + 1268).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1269 /* toaster-one-side */).clone(), rt::k(K + 1270).clone(), rt::k(K + 1271).clone(), rt::k(K + 1272).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1273 /* pilot-light */).clone(), rt::k(K + 1274).clone(), rt::k(K + 1275).clone(), rt::k(K + 1276).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1277 /* fix-it-myself */).clone(), rt::k(K + 1278).clone(), rt::g(crate::knowledge::home::n::G__diy), rt::g(crate::knowledge::home::n::G__DIY_AVOID), V::Int(2), rt::k(K + 1279).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1280 /* tradesperson-check */).clone(), rt::k(K + 1281).clone(), rt::k(K + 1282).clone(), rt::k(K + 1283).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1284 /* first-aid-kit */).clone(), rt::k(K + 1285).clone(), rt::k(K + 1286).clone(), rt::k(K + 1287).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1288 /* paint-smell-curing */).clone(), rt::k(K + 1289).clone(), rt::k(K + 1290).clone(), rt::k(K + 1291).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1292 /* paint-tins */).clone(), rt::k(K + 1293).clone(), rt::k(K + 1294).clone(), rt::k(K + 1295).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1296 /* second-hand-washer */).clone(), rt::k(K + 1297).clone(), rt::g(crate::knowledge::home::n::G__washer_price), rt::k(K + 1298).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1299 /* furniture-upstairs */).clone(), rt::k(K + 1300).clone(), rt::g(crate::knowledge::home::n::G__furniture_upstairs), rt::k(K + 1301).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(crate::knowledge::home::n::G__not_a_size_of_a_home), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1302 /* wash-at-30 */).clone(), rt::k(K + 1303).clone(), rt::k(K + 1304).clone(), rt::k(K + 1305).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_wash_is_named), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1306 /* cats-garden */).clone(), rt::k(K + 1307).clone(), rt::k(K + 1308).clone(), rt::k(K + 1309).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1310 /* colour-choice */).clone(), rt::k(K + 1311).clone(), rt::k(K + 1312).clone(), rt::k(K + 1313).clone(), V::Int(0), rt::k(K + 1314).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1315 /* ceiling-colour */).clone(), rt::k(K + 1316).clone(), rt::k(K + 1317).clone(), rt::k(K + 1318).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(crate::knowledge::home::n::G__asks_the_ceiling_colour), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1319 /* colour-pairing */).clone(), rt::k(K + 1320).clone(), rt::g(crate::knowledge::home::n::G__colour_advice), rt::k(K + 1321).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1322 /* shower-goes-cold */).clone(), rt::k(K + 1323).clone(), rt::k(K + 1324).clone(), rt::k(K + 1325).clone(), V::Int(0), rt::k(K + 1326).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1327 /* stripped-screw */).clone(), rt::k(K + 1328).clone(), rt::k(K + 1329).clone(), rt::k(K + 1330).clone(), V::Int(1), rt::k(K + 1331).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1332 /* small-appliance-not-heating */).clone(), rt::k(K + 1333).clone(), rt::g(crate::knowledge::home::n::G__small_appliance_not_heating), rt::k(K + 1334).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(true), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1335 /* oven-bakes-unevenly */).clone(), rt::k(K + 1336).clone(), rt::k(K + 1337).clone(), rt::k(K + 1338).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(true), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1339 /* oven-not-heating */).clone(), rt::k(K + 1340).clone(), rt::k(K + 1341).clone(), rt::k(K + 1342).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(true), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1343 /* weak-flow */).clone(), rt::k(K + 1344).clone(), rt::k(K + 1345).clone(), rt::k(K + 1346).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1347 /* hot-water-slow */).clone(), rt::k(K + 1348).clone(), rt::k(K + 1349).clone(), rt::k(K + 1350).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1351 /* floor-gone-dull */).clone(), rt::k(K + 1352).clone(), rt::k(K + 1353).clone(), rt::k(K + 1354).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1355 /* mice-in-the-house */).clone(), rt::k(K + 1356).clone(), rt::k(K + 1357).clone(), rt::k(K + 1358).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(true), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1359 /* woodlice */).clone(), rt::k(K + 1360).clone(), rt::k(K + 1361).clone(), rt::k(K + 1362).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(true), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1363 /* rats-outside */).clone(), rt::k(K + 1364).clone(), rt::k(K + 1365).clone(), rt::k(K + 1366).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(true), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1367 /* chemicals-and-a-child-or-pet */).clone(), rt::k(K + 1368).clone(), rt::g(crate::knowledge::home::n::G__chemical_safety), rt::k(K + 1369).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1370 /* damp-bathroom */).clone(), rt::k(K + 1371).clone(), rt::k(K + 1372).clone(), rt::k(K + 1373).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1374 /* bath-length */).clone(), rt::k(K + 1375).clone(), rt::g(crate::knowledge::home::n::G__bath_length), rt::add(rt::k(K + 1376), &rt::g(crate::knowledge::home::n::G__BATH_CITY))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1377 /* bath-water-heat */).clone(), rt::k(K + 1378).clone(), rt::k(K + 1379).clone(), rt::add(rt::k(K + 1380), &rt::g(crate::knowledge::home::n::G__BATH_CITY))?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1381 /* baby-bath */).clone(), rt::k(K + 1382).clone(), rt::k(K + 1383).clone(), rt::add(rt::k(K + 1384), &rt::g(crate::knowledge::home::n::G__BATH_CITY))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1385 /* bath-or-shower */).clone(), rt::k(K + 1386).clone(), rt::k(K + 1387).clone(), rt::add(rt::k(K + 1388), &rt::g(crate::knowledge::home::n::G__BATH_CITY))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1389 /* bath-for-sleep */).clone(), rt::k(K + 1390).clone(), rt::k(K + 1391).clone(), rt::add(rt::k(K + 1392), &rt::g(crate::knowledge::home::n::G__BATH_CITY))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1393 /* bath-dizzy */).clone(), rt::k(K + 1394).clone(), rt::k(K + 1395).clone(), rt::add(rt::k(K + 1396), &rt::g(crate::knowledge::home::n::G__BATH_CITY))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1397 /* bathroom-fan-wont-stop */).clone(), rt::k(K + 1398).clone(), rt::k(K + 1399).clone(), rt::k(K + 1400).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1401 /* bathroom-fan-noisy */).clone(), rt::k(K + 1402).clone(), rt::k(K + 1403).clone(), rt::k(K + 1404).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1405 /* radiator-drain */).clone(), rt::k(K + 1406).clone(), rt::k(K + 1407).clone(), rt::k(K + 1408).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1409 /* radiator-clean */).clone(), rt::k(K + 1410).clone(), rt::k(K + 1411).clone(), rt::k(K + 1412).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1413 /* radiator-foil */).clone(), rt::k(K + 1414).clone(), rt::k(K + 1415).clone(), rt::k(K + 1416).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1417 /* carpet-ruck */).clone(), rt::k(K + 1418).clone(), rt::k(K + 1419).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1420 /* workshop-edge */).clone(), rt::k(K + 1421).clone(), rt::k(K + 1422).clone(), rt::k(K + 1423).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1424 /* wood-splits-when-nailed */).clone(), rt::k(K + 1425).clone(), rt::g(n::G__the_wood_and_the_nail), rt::k(K + 1426).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i179.push(crate::knowledge::lookup::entry(&[rt::k(K + 1427 /* a-nail-in-a-wall */).clone(), rt::k(K + 1428).clone(), rt::g(n::G__a_nail_in_the_wall), rt::k(K + 1429).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?); i179 }));
}
static SIG_entries: rt::Sig = rt::Sig { name: "entries", params: &[], positional: 0, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G__A_DEPOSIT_COMING_BACK, rt::pattern(rt::k(K + 1430), &V::Int(0))?);
    rt::gset(n::G__a_deposit_coming_back, rt::def(&SIG__a_deposit_coming_back, vec![], self::_a_deposit_coming_back));
    rt::gset(n::G_the_bin_is_on_a_machine, rt::import_from(crate::understanding::topics::ID, "the_bin_is_on_a_machine")?);
    rt::gset(n::G_A_AGE_OWNED, rt::import_from(crate::knowledge::costs::ID, "A_AGE_OWNED")?);
    rt::gset(n::G__FOOD_OWN_SMELL, rt::pattern(rt::k(K + 1431), &V::Int(0))?);
    rt::gset(n::G__not_the_food_in_the_fridge, rt::def(&SIG__not_the_food_in_the_fridge, vec![], self::_not_the_food_in_the_fridge));
    rt::gset(n::G_STOPPED_ALTOGETHER, rt::k(K + 1432).clone());
    rt::gset(n::G_FIXTURE_FIRST_CHECKS, rt::k(K + 1433).clone());
    rt::gset(n::G__the_fixture_that_stopped, rt::def(&SIG__the_fixture_that_stopped, vec![], self::_the_fixture_that_stopped));
    rt::gset(n::G_A_FIXTURE_IS_NOT_A_DECORATING_JOB, rt::k(K + 1434).clone());
    rt::gset(n::G__a_fixture_that_stopped_was_the_question, rt::def(&SIG__a_fixture_that_stopped_was_the_question, vec![], self::_a_fixture_that_stopped_was_the_question));
    rt::gset(n::G__the_stopped_fixture_entries, rt::def(&SIG__the_stopped_fixture_entries, vec![], self::_the_stopped_fixture_entries));
    rt::gset(n::G_BOILER_DIY, rt::k(K + 1435).clone());
    rt::gset(n::G_SERVICE_WORDS, rt::k(K + 1436).clone());
    rt::gset(n::G__an_ask_about_servicing_my_own, rt::def(&SIG__an_ask_about_servicing_my_own, vec![], self::_an_ask_about_servicing_my_own));
    rt::gset(n::G__A_FLY_THAT_TRAVELS, rt::pattern(rt::k(K + 1437), &V::Int(0))?);
    rt::gset(n::G__the_fly_is_not_a_verb, rt::def(&SIG__the_fly_is_not_a_verb, vec![], self::_the_fly_is_not_a_verb));
    rt::gset(n::G__A_BAR_WITH_A_FIGURE, rt::pattern(rt::k(K + 1438), &V::Int(0))?);
    rt::gset(n::G__PRESSURE_WORDS, rt::b(B::frozenset, &[rt::k(K + 1439).clone()], &[])?);
    rt::gset(n::G__a_gauge_reading, rt::def(&SIG__a_gauge_reading, vec![], self::_a_gauge_reading));
    rt::gset(n::G__WILL_NOT_EMPTY, rt::pattern(rt::k(K + 1440), &V::Int(0))?);
    rt::gset(n::G__WATER_LEAVING, rt::pattern(rt::k(K + 1441), &V::Int(0))?);
    rt::gset(n::G_A_WASH_NAMED, rt::b(B::frozenset, &[rt::k(K + 1442).clone()], &[])?);
    rt::gset(n::G_A_TEMPERATURE_SAID, rt::pattern(rt::k(K + 1443), &V::Int(0))?);
    rt::gset(n::G_A_BARE_TEMPERATURE, rt::pattern(rt::k(K + 1444 /* \\b(?:20|30|40|60)\\b */), &V::Int(0))?);
    rt::gset(n::G__a_wash_is_named, rt::def(&SIG__a_wash_is_named, vec![], self::_a_wash_is_named));
    rt::gset(n::G__it_is_water_leaving, rt::def(&SIG__it_is_water_leaving, vec![], self::_it_is_water_leaving));
    rt::gset(n::G__A_WASHER, rt::b(B::frozenset, &[rt::k(K + 1445).clone()], &[])?);
    rt::gset(n::G__ANOTHER_KIND_OF_WASHER, rt::b(B::frozenset, &[rt::k(K + 1446).clone()], &[])?);
    rt::gset(n::G__THE_MACHINE_ITSELF, rt::b(B::frozenset, &[rt::k(K + 1447).clone()], &[])?);
    rt::gset(n::G__A_WASHER_ALREADY_CHANGED, rt::pattern(rt::k(K + 1448), &V::Int(2))?);
    rt::gset(n::G__THE_NEXT_TAP_STEP, rt::k(K + 1449).clone());
    rt::gset(n::G__THE_DRIPPING_TAP, rt::k(K + 1450).clone());
    rt::gset(n::G__a_dripping_tap, rt::def(&SIG__a_dripping_tap, vec![], self::_a_dripping_tap));
    rt::gset(n::G__not_a_washer_of_another_kind, rt::def(&SIG__not_a_washer_of_another_kind, vec![], self::_not_a_washer_of_another_kind));
    rt::gset(n::G__A_WASHER_DONE, rt::pattern(rt::k(K + 1451), &V::Int(2))?);
    rt::gset(n::G__a_washer_with_no_other_subject, rt::def(&SIG__a_washer_with_no_other_subject, vec![], self::_a_washer_with_no_other_subject));
    rt::gset(n::G__WASHER_TWO_THINGS, rt::k(K + 1452).clone());
    rt::gset(n::G__THE_TAP_WASHER, rt::k(K + 1453).clone());
    rt::gset(n::G__A_TAP_TALK, rt::pattern(rt::k(K + 1454 /* \\b(?:tap|taps|faucet|dripping|drip|drips|spout|cistern)\\b */), &V::Int(2))?);
    rt::gset(n::G__the_chat_is_about_a_tap, rt::def(&SIG__the_chat_is_about_a_tap, vec![], self::_the_chat_is_about_a_tap));
    rt::gset(n::G__a_washer_two_things, rt::def(&SIG__a_washer_two_things, vec![], self::_a_washer_two_things));
    rt::gset(n::G__the_leak_is_a_machines, rt::def(&SIG__the_leak_is_a_machines, vec![], self::_the_leak_is_a_machines));
    rt::gset(n::G__a_machine_that_will_not_empty, rt::def(&SIG__a_machine_that_will_not_empty, vec![], self::_a_machine_that_will_not_empty));
    rt::gset(n::G__the_bed_for_paving_or_blocks, rt::def(&SIG__the_bed_for_paving_or_blocks, vec![], self::_the_bed_for_paving_or_blocks));
    rt::gset(n::G__LOOSE_STOOL, rt::pattern(rt::k(K + 1455), &V::Int(2))?);
    rt::gset(n::G__FURNITURE_WORDS, rt::pattern(rt::k(K + 1456), &V::Int(2))?);
    rt::gset(n::G__a_chair_and_not_a_body, rt::def(&SIG__a_chair_and_not_a_body, vec![], self::_a_chair_and_not_a_body));
    rt::gset(n::G__the_fan_stopped, rt::def(&SIG__the_fan_stopped, vec![], self::_the_fan_stopped));
    rt::gset(n::G__PACKING_VERB, rt::b(B::frozenset, &[rt::k(K + 1457).clone()], &[])?);
    rt::gset(n::G__the_kitchen_stuff_is_a_take_up, rt::def(&SIG__the_kitchen_stuff_is_a_take_up, vec![], self::_the_kitchen_stuff_is_a_take_up));
    rt::gset(n::G__HEAT_PUMP_USE, rt::k(K + 1458).clone());
    rt::gset(n::G__HEAT_PUMP_ASK, rt::k(K + 1459).clone());
    rt::gset(n::G__the_explainer_keeps_the_explainer, rt::def(&SIG__the_explainer_keeps_the_explainer, vec![], self::_the_explainer_keeps_the_explainer));
    rt::gset(n::G__hair_dryer, rt::def(&SIG__hair_dryer, vec![], self::_hair_dryer));
    rt::gset(n::G__to_a_figure, rt::def(&SIG__to_a_figure, vec![], self::_to_a_figure));
    rt::gset(n::G__counted, rt::def(&SIG__counted, vec![], self::_counted));
    rt::gset(n::G_PAINT_WITH_NO_SIZE, rt::k(K + 1460).clone());
    rt::gset(n::G__paint_for_the_room, rt::def(&SIG__paint_for_the_room, vec![], self::_paint_for_the_room));
    rt::gset(n::G_WALLPAPER_WITH_NO_SIZE, rt::k(K + 1461).clone());
    rt::gset(n::G__wallpaper_for_the_room, rt::def(&SIG__wallpaper_for_the_room, vec![], self::_wallpaper_for_the_room));
    rt::gset(n::G__A_NAIL_COMES_OUT, rt::k(K + 1462).clone());
    rt::gset(n::G__a_nail_in_the_wall, rt::def(&SIG__a_nail_in_the_wall, vec![], self::_a_nail_in_the_wall));
    rt::gset(n::G__A_SIZE_ASK, rt::k(K + 1463).clone());
    rt::gset(n::G__A_SPLIT_ASK, rt::k(K + 1464).clone());
    rt::gset(n::G__the_wood_and_the_nail, rt::def(&SIG__the_wood_and_the_nail, vec![], self::_the_wood_and_the_nail));
    rt::gset(n::G__A_CHILD_IN_A_MOVE, rt::pattern(rt::k(K + 1465), &V::Int(0))?);
    rt::gset(n::G__A_TELLING_THE_LINE_ASKS_FOR, rt::pattern(rt::k(K + 1466), &V::Int(0))?);
    rt::gset(n::G__a_child_or_a_telling, rt::def(&SIG__a_child_or_a_telling, vec![], self::_a_child_or_a_telling));
    rt::gset(n::G__DRY_IT_INDOORS, rt::k(K + 1467).clone());
    rt::gset(n::G__DRYING_WORD, rt::pattern(rt::k(K + 1468), &V::Int(2))?);
    rt::gset(n::G__THE_WEATHER, rt::pattern(rt::k(K + 1469), &V::Int(2))?);
    rt::gset(n::G__A_LOAD_NAMED, rt::pattern(rt::k(K + 1470), &V::Int(2))?);
    rt::gset(n::G__A_ROOM, rt::pattern(rt::k(K + 1471), &V::Int(2))?);
    rt::gset(n::G__WEATHER_NOT_A_ROOM, rt::pattern(rt::k(K + 1472), &V::Int(2))?);
    rt::gset(n::G__not_a_drying_inside_question, rt::def(&SIG__not_a_drying_inside_question, vec![], self::_not_a_drying_inside_question));
    rt::gset(n::G_entries, rt::def(&SIG_entries, vec![], self::entries));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
