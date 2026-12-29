//! Generated from `bot/knowledge/nature.py` by tools/py2rs.py.
//!
//! Nature and weather: what happens outside, and what to do about it.
//!
//! The answers lane owns this domain. One Entry per everyday phenomenon or outdoors problem,
//! keyed by the words that identify it ("leaves", "autumn", "colour" rather than one sentence),
//! so the same fact answers "why do leaves change colour", "why do the leaves go brown in
//! autumn" and "when do leaves turn". Facts stay at school level and explain the cause in one
//! line, then add the practical part when there is one.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 226;
const K: u32 = 39286;

/// Where this module keeps its names.
pub mod n {
    pub const G__dt: u32 = 19365;
    pub const G_re: u32 = 19366;
    pub const G_A_WHAT_TO_WEAR: u32 = 19367;
    pub const G_entry: u32 = 19368;
    pub const G_ANSWERS: u32 = 19369;
    pub const G_WHAT_MAKES: u32 = 19370;
    pub const G_A_BAD_NIGHT: u32 = 19371;
    pub const G_NEW_MOON: u32 = 19372;
    pub const G_SYNODIC_MONTH: u32 = 19373;
    pub const G__next_full_moon: u32 = 19374;
    pub const G_NAMED_PLANTS: u32 = 19375;
    pub const G_TREES: u32 = 19376;
    pub const G_BOTANICAL_FRUITS: u32 = 19377;
    pub const G_TRUE_BERRIES: u32 = 19378;
    pub const G_AGGREGATE_BERRIES: u32 = 19379;
    pub const G_KITCHEN_FRUITS: u32 = 19380;
    pub const G_PLANT_PARTS: u32 = 19381;
    pub const G_PRODUCE: u32 = 19382;
    pub const G__SETTING_CROPS: u32 = 19383;
    pub const G__PLANT_TROUBLE: u32 = 19384;
    pub const G__not_the_definition: u32 = 19385;
    pub const G_THE_HARVEST_ASK: u32 = 19386;
    pub const G__fruiting_of_a_crop: u32 = 19387;
    pub const G__fruit_or_berry: u32 = 19388;
    pub const G__the_wet_day: u32 = 19389;
    pub const G__PLANTS_IN_HAND: u32 = 19390;
    pub const G__the_older_turns: u32 = 19391;
    pub const G__a_plant_they_own_is_the_subject: u32 = 19392;
    pub const G__the_autumn_leaves: u32 = 19393;
    pub const G__the_tide: u32 = 19394;
    pub const G__DAYLIGHT_SHORT_WORDS: u32 = 19395;
    pub const G__DAYLIGHT_LONG_WORDS: u32 = 19396;
    pub const G__DAYLIGHT_WINTER: u32 = 19397;
    pub const G__DAYLIGHT_SUMMER: u32 = 19398;
    pub const G__DAYLIGHT_SCOTLAND: u32 = 19399;
    pub const G__DAYLIGHT_BY_MONTH: u32 = 19400;
    pub const G__month_daylight: u32 = 19401;
    pub const G__daylight: u32 = 19402;
    pub const G_ENTRIES: u32 = 19403;
}


/// The date of the next full moon, worked out from a known new moon.
///
/// The phases repeat every 29.53 days, so one reference date plus the date today is
/// enough; no table and no network. The answer rounds to the day, which is all that is
/// useful for "when is the next full moon".
pub fn _next_full_moon(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_now = V::Undef;
    let mut v_cycles = V::Undef;
    let mut v_full = V::Undef;
    let mut v_when = V::Undef;
    let mut v_days = V::Undef;
    let mut v_when_text = V::Undef;
    let mut v_lead = V::Undef;
    v_now = rt::b(B::datetime_now, &[], &[])?;
    v_cycles = rt::div(&rt::div(&rt::method(&rt::sub(&v_now, &rt::g(n::G_NEW_MOON))?, "total_seconds", &[], &[])?, &V::Float(86400.0))?, &rt::g(n::G_SYNODIC_MONTH))?;
    v_full = rt::add(&rt::b(B::int, &[rt::sub(&v_cycles, &V::Float(0.5))?], &[])?, &V::Int(1))?;
    v_when = rt::add(&rt::g(n::G_NEW_MOON), &rt::b(B::datetime_timedelta, &[], &[("days", rt::mul(&rt::add(&v_full, &V::Float(0.5))?, &rt::g(n::G_SYNODIC_MONTH))?)])?)?;
    v_days = rt::getattr(&rt::sub(&rt::method(&v_when, "date", &[], &[])?, &rt::method(&v_now, "date", &[], &[])?)?, "days")?;
    v_when_text = { let mut s1 = String::new(); rt::push_str(&mut s1, &rt::method(&v_when, "strftime", &[rt::k(K + 0 /* %A */).clone()], &[])?); s1.push_str(" "); rt::push_str(&mut s1, &rt::getattr(&v_when, "day")?); s1.push_str(" "); rt::push_str(&mut s1, &rt::method(&v_when, "strftime", &[rt::k(K + 1 /* %B */).clone()], &[])?); V::from(s1) };
    if rt::eq(&v_days, &V::Int(0)) {
        v_lead = rt::k(K + 2 /* Tonight is a full moon */).clone();
    } else {
        if rt::eq(&v_days, &V::Int(1)) {
            v_lead = { let mut s2 = String::new(); s2.push_str("The next full moon is tomorrow, "); rt::push_str(&mut s2, &v_when_text); V::from(s2) };
        } else {
            v_lead = { let mut s3 = String::new(); s3.push_str("The next full moon is on "); rt::push_str(&mut s3, &v_when_text); s3.push_str(", in "); rt::push_str(&mut s3, &v_days); s3.push_str(" days"); V::from(s3) };
        }
    }
    return Ok(rt::add(&v_lead, rt::k(K + 3))?);
}
static SIG__next_full_moon: rt::Sig = rt::Sig { name: "_next_full_moon", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True while the line asks what the produce is, not what its plant is doing.
pub fn _not_the_definition(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_words = V::Undef;
    v_line = rt::lower(&{ let o7 = rt::get(&{ let o9 = v_understood.clone(); if rt::truthy(&o9) { o9 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* text */))?; if rt::truthy(&o7) { o7 } else { { let o4 = rt::get(&{ let o6 = v_understood.clone(); if rt::truthy(&o6) { o6 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o4) { o4 } else { rt::k(K + 4 /*  */).clone() } } } })?;
    v_words = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 7 /* [a-z']+ */).clone(), v_line.clone()], &[])?], &[])?;
    return Ok(V::Bool(!(rt::meets(&v_words, &rt::g(n::G__SETTING_CROPS))? && rt::truthy(&rt::method(&rt::g(n::G__PLANT_TROUBLE), "search", &[v_line.clone()], &[])?))));
}
static SIG__not_the_definition: rt::Sig = rt::Sig { name: "_not_the_definition", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks whether a plant will crop, not what kind of thing the crop is.
pub fn _fruiting_of_a_crop(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    return Ok(V::Bool({ let mut r10 = false;
    'g10: for x11 in rt::iter(&rt::g(n::G_THE_HARVEST_ASK))? {
    let v_word = x11;
    if rt::contains(&v_line, &v_word)? { r10 = true; break 'g10; }
    }
r10 }));
}
static SIG__fruiting_of_a_crop: rt::Sig = rt::Sig { name: "_fruiting_of_a_crop", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// Whether the produce in the line is a fruit, a berry or a root, and why.
pub fn _fruit_or_berry(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_word = V::Undef;
    let mut v_name = V::Undef;
    let mut v_stem = V::Undef;
    let mut v_plural = V::Undef;
    let mut v_art = V::Undef;
    let mut v_asks_berry = V::Undef;
    let mut v_asks_vegetable = V::Undef;
    let mut v_part = V::Undef;
    v_line = rt::lower(&{ let o13 = rt::get(&v_understood, rt::k(K + 6 /* text */))?; if rt::truthy(&o13) { o13 } else { { let o12 = rt::get(&v_understood, rt::k(K + 5 /* clean */))?; if rt::truthy(&o12) { o12 } else { rt::k(K + 4 /*  */).clone() } } } })?;
    if rt::truthy(&self::_fruiting_of_a_crop(&[v_line.clone()])?) {
        return Ok(V::None);
    }
    v_word = rt::k(K + 4 /*  */).clone();
    'l15: for x14 in rt::iter(&rt::g(n::G_PRODUCE))? {
        v_name = x14;
        if rt::truthy(&rt::method(&v_name, "endswith", &[rt::k(K + 8 /* y */).clone()], &[])?) {
            let p16_0 = rt::slice(&v_name, &V::None, &V::Int(-1), &V::None)?;
            let p16_1 = rt::k(K + 9 /* (?:y|ies) */).clone();
            v_stem = p16_0;
            v_plural = p16_1;
        } else {
            if rt::truthy(&rt::method(&v_name, "endswith", &[rt::k(K + 10 /* o */).clone()], &[])?) {
                let p17_0 = rt::slice(&v_name, &V::None, &V::Int(-1), &V::None)?;
                let p17_1 = rt::k(K + 11 /* (?:o|os|oes) */).clone();
                v_stem = p17_0;
                v_plural = p17_1;
            } else {
                if rt::truthy(&rt::method(&v_name, "endswith", &[rt::k(K + 12).clone()], &[])?) {
                    let p18_0 = v_name.clone();
                    let p18_1 = rt::k(K + 13 /* (?:es)? */).clone();
                    v_stem = p18_0;
                    v_plural = p18_1;
                } else {
                    let p19_0 = v_name.clone();
                    let p19_1 = rt::k(K + 14 /* s? */).clone();
                    v_stem = p19_0;
                    v_plural = p19_1;
                }
            }
        }
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(&rt::add(rt::k(K + 15 /* \\b */), &rt::b(B::re_escape, &[v_stem.clone()], &[])?)?, &v_plural)?, rt::k(K + 15 /* \\b */))?, v_line.clone()], &[])?) {
            v_word = v_name.clone();
            break 'l15;
        }
    }
    if !rt::truthy(&v_word) {
        return Ok(rt::k(K + 16).clone());
    }
    v_art = if rt::contains(rt::k(K + 17 /* aeiou */), &rt::slice(&v_word, &V::None, &V::Int(1), &V::None)?)? { rt::k(K + 18 /* an */).clone() } else { rt::k(K + 19 /* a */).clone() };
    v_asks_berry = V::Bool(rt::contains(&v_line, rt::k(K + 20 /* berr */))?);
    v_asks_vegetable = V::Bool((rt::contains(&v_line, rt::k(K + 21 /* vegetable */))? && !rt::truthy(&v_asks_berry)));
    if rt::contains(&rt::g(n::G_PLANT_PARTS), &v_word)? {
        v_part = rt::index(&rt::g(n::G_PLANT_PARTS), &v_word)?;
        if rt::truthy(&v_asks_vegetable) {
            return Ok({ let mut s20 = String::new(); s20.push_str("Yes - in the kitchen "); rt::push_str(&mut s20, &v_art); s20.push_str(" "); rt::push_str(&mut s20, &v_word); s20.push_str(" is a vegetable, but botanically it is "); rt::push_str(&mut s20, &v_part); s20.push_str(", not a fruit: the fruit is the part that holds the seeds."); V::from(s20) });
        }
        return Ok({ let mut s21 = String::new(); s21.push_str("No - "); rt::push_str(&mut s21, &v_art); s21.push_str(" "); rt::push_str(&mut s21, &v_word); s21.push_str(" is "); rt::push_str(&mut s21, &v_part); s21.push_str(", not a fruit. The fruit is the part that holds the seeds, so "); rt::push_str(&mut s21, &v_art); s21.push_str(" "); rt::push_str(&mut s21, &v_word); s21.push_str(" is a vegetable in the kitchen and "); rt::push_str(&mut s21, &v_part); s21.push_str(" in the ground."); V::from(s21) });
    }
    if rt::truthy(&v_asks_berry) {
        if rt::contains(&rt::g(n::G_AGGREGATE_BERRIES), &v_word)? {
            return Ok({ let mut s22 = String::new(); s22.push_str("No - "); rt::push_str(&mut s22, &v_art); s22.push_str(" "); rt::push_str(&mut s22, &v_word); s22.push_str(" is not a true berry: its seeds are on the outside and each one is its own tiny fruit, so botanists call it an aggregate. A banana or a tomato really is a berry, which is where the rule surprises people."); V::from(s22) });
        }
        if rt::eq_str(&v_word, "cherry") {
            return Ok(rt::k(K + 23).clone());
        }
        return Ok({ let mut s23 = String::new(); s23.push_str("Yes - "); rt::push_str(&mut s23, &v_art); s23.push_str(" "); rt::push_str(&mut s23, &v_word); s23.push_str(" is a berry, botanically: it grows from one ovary and has its seeds inside the flesh. A strawberry is not, because its seeds sit on the outside."); V::from(s23) });
    }
    if rt::contains(&rt::g(n::G_BOTANICAL_FRUITS), &v_word)? {
        return Ok({ let mut s24 = String::new(); s24.push_str("Botanically "); rt::push_str(&mut s24, &v_art); s24.push_str(" "); rt::push_str(&mut s24, &v_word); s24.push_str(" is a "); rt::push_str(&mut s24, &rt::index(&rt::g(n::G_BOTANICAL_FRUITS), &v_word)?); s24.push_str(". Cooks call it a vegetable because it is savoury and goes in mains, but that is a kitchen word, not a plant one."); V::from(s24) });
    }
    if rt::contains(&rt::g(n::G_KITCHEN_FRUITS), &v_word)? {
        return Ok({ let mut s25 = String::new(); s25.push_str("Botanically "); rt::push_str(&mut s25, &v_art); s25.push_str(" "); rt::push_str(&mut s25, &v_word); s25.push_str(" is a fruit, and in the kitchen too: it grows from the flower and holds its seeds. A vegetable is a different part of the plant - a root, a leaf or a stem."); V::from(s25) });
    }
    return Ok({ let mut s26 = String::new(); s26.push_str("Botanically "); rt::push_str(&mut s26, &v_art); s26.push_str(" "); rt::push_str(&mut s26, &v_word); s26.push_str(" is a fruit, because it grows from the flower and holds its seeds. A vegetable is the other parts of the plant, such as roots, leaves and stems."); V::from(s26) });
}
static SIG__fruit_or_berry: rt::Sig = rt::Sig { name: "_fruit_or_berry", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// What the rain does to the plan, and what to do when it is set in for the week.
pub fn _the_wet_day(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_said = V::Undef;
    v_line = rt::lower(&rt::str(&{ let o30 = rt::get(&{ let o32 = v_reading.clone(); if rt::truthy(&o32) { o32 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o30) { o30 } else { { let o27 = rt::get(&{ let o29 = v_reading.clone(); if rt::truthy(&o29) { o29 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* text */))?; if rt::truthy(&o27) { o27 } else { rt::k(K + 4 /*  */).clone() } } } }))?;
    v_said = rt::k(K + 24).clone();
    if { let mut r33 = false;
    'g33: for x34 in rt::iter(rt::k(K + 25))? {
    let v_word = x34;
    if rt::contains(&v_line, &v_word)? { r33 = true; break 'g33; }
    }
r33 } {
        let z35 = rt::k(K + 26).clone();
        rt::iadd(&mut v_said, &z35)?;
    }
    return Ok(v_said.clone());
}
static SIG__the_wet_day: rt::Sig = rt::Sig { name: "_the_wet_day", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// What the last few turns said, for a follow-up that names only the part.
pub fn _the_older_turns(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_keep = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_said = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 27 /* turns */))? } else { V::None };
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(rt::k(K + 4 /*  */).clone());
    }
    v_said = rt::join(rt::k(K + 28 /*   */), { let mut l36: Vec<V> = Vec::new();
    for x37 in rt::iter(&rt::slice(&v_turns, &rt::neg(&v_keep)?, &V::None, &V::None)?)? {
    let v_turn = x37;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l36.push(rt::str(&{ let o38 = rt::get(&v_turn, rt::k(K + 29 /* user */))?; if rt::truthy(&o38) { o38 } else { rt::k(K + 4 /*  */).clone() } }));
    }
l36 })?;
    return Ok(rt::add(&rt::add(rt::k(K + 28 /*   */), &rt::b(B::re_sub, &[rt::k(K + 30 /* [^a-z0-9' ]+ */).clone(), rt::k(K + 28 /*   */).clone(), rt::lower(&v_said)?], &[])?)?, rt::k(K + 28 /*   */))?);
}
static SIG__the_older_turns: rt::Sig = rt::Sig { name: "_the_older_turns", params: &["memory", "keep"], positional: 2, vararg: false, kwarg: false };

/// True when the conversation is about a plant the person is looking after.
pub fn _a_plant_they_own_is_the_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_said = V::Undef;
    v_said = self::_the_older_turns(&[v_memory.clone(), V::Int(3)])?;
    return Ok(V::Bool({ let mut r39 = false;
    'g39: for x40 in rt::iter(&rt::g(n::G__PLANTS_IN_HAND))? {
    let v_word = x40;
    if (rt::contains(&v_said, &rt::rem(rt::k(K + 31 /*  %s  */), &v_word)?)? || rt::contains(&v_said, &rt::rem(rt::k(K + 32 /*  %ss  */), &v_word)?)?) { r39 = true; break 'g39; }
    }
r39 }));
}
static SIG__a_plant_they_own_is_the_subject: rt::Sig = rt::Sig { name: "_a_plant_they_own_is_the_subject", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Why leaves turn, unless the leaves are a plant of theirs going wrong.
pub fn _the_autumn_leaves(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    if rt::truthy(&self::_a_plant_they_own_is_the_subject(&[v_memory.clone()])?) {
        return Ok(V::None);
    }
    return Ok(rt::k(K + 33).clone());
}
static SIG__the_autumn_leaves: rt::Sig = rt::Sig { name: "_the_autumn_leaves", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// The tide at the place the person is going: a table for one port, not the sea's physics.
///
/// "what time is high tide", "how high is the tide" and "is the tide coming in" are one shape of
/// question - a number for one port on one day - and the answer a person acts on is that port's
/// own table. What the bot can add is how to read it, how much later it comes each day, and how
/// much water to leave behind on flat sand. The why of the bulge stays with the `tides` row.
pub fn _the_tide(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_line = V::Undef;
    v_line = rt::lower(&rt::str(&{ let o44 = rt::get(&{ let o46 = v_reading.clone(); if rt::truthy(&o46) { o46 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o44) { o44 } else { { let o41 = rt::get(&{ let o43 = v_reading.clone(); if rt::truthy(&o43) { o43 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* text */))?; if rt::truthy(&o41) { o41 } else { rt::k(K + 4 /*  */).clone() } } } }))?;
    if { let mut r47 = false;
    'g47: for x48 in rt::iter(rt::k(K + 34))? {
    let v_word = x48;
    if rt::contains(&v_line, &v_word)? { r47 = true; break 'g47; }
    }
r47 } {
        return Ok(rt::k(K + 35).clone());
    }
    if { let mut r49 = false;
    'g49: for x50 in rt::iter(rt::k(K + 36))? {
    let v_word = x50;
    if rt::contains(&v_line, &v_word)? { r49 = true; break 'g49; }
    }
r49 } {
        return Ok(rt::k(K + 37).clone());
    }
    if { let mut r51 = false;
    'g51: for x52 in rt::iter(rt::k(K + 38))? {
    let v_word = x52;
    if rt::contains(&v_line, &v_word)? { r51 = true; break 'g51; }
    }
r51 } {
        return Ok(rt::k(K + 39).clone());
    }
    return Ok(rt::k(K + 40).clone());
}
static SIG__the_tide: rt::Sig = rt::Sig { name: "_the_tide", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// The month's own figure, or None when the line named no month we answer for.
pub fn _month_daylight(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_name = V::Undef;
    let mut v_hours = V::Undef;
    let mut v_minutes = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 28 /*   */), &rt::strip(&rt::str(&{ let o53 = v_said.clone(); if rt::truthy(&o53) { o53 } else { rt::k(K + 4 /*  */).clone() } }))?)?, rt::k(K + 28 /*   */))?;
    'l55: for x54 in rt::iter(&rt::g(n::G__DAYLIGHT_BY_MONTH))? {
        let w56 = x54;
        let u56 = rt::unpack(&w56, 3)?;
        v_name = u56[0].clone();
        v_hours = u56[1].clone();
        v_minutes = u56[2].clone();
        if rt::eq_str(&v_name, "may") {
            if (rt::contains(&v_said, rt::k(K + 42 /*  in may  */))? || rt::contains(&v_said, rt::k(K + 43 /*  of may  */))? || rt::contains(&v_said, rt::k(K + 44 /*  during may  */))? || rt::truthy(&rt::method(&rt::method(&v_said, "rstrip", &[], &[])?, "endswith", &[rt::k(K + 45 /*  may */).clone()], &[])?)) {
                return Ok(V::tuple(vec![v_name.clone(), v_hours.clone(), v_minutes.clone()]));
            }
            continue 'l55;
        }
        if rt::contains(&v_said, &rt::add(&rt::add(rt::k(K + 28 /*   */), &v_name)?, rt::k(K + 28 /*   */))?)? {
            return Ok(V::tuple(vec![v_name.clone(), v_hours.clone(), v_minutes.clone()]));
        }
    }
    return Ok(V::None);
}
static SIG__month_daylight: rt::Sig = rt::Sig { name: "_month_daylight", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The long day or the short one, whichever the line is asking about.
pub fn _daylight(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_month = V::Undef;
    let mut v_name = V::Undef;
    let mut v_hours = V::Undef;
    let mut v_minutes = V::Undef;
    v_said = rt::lower(&rt::method(rt::k(K + 28 /*   */), "join", &[rt::split(&rt::str(&{ let o60 = rt::get(&{ let o62 = v_reading.clone(); if rt::truthy(&o62) { o62 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o60) { o60 } else { { let o57 = rt::get(&{ let o59 = v_reading.clone(); if rt::truthy(&o59) { o59 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* text */))?; if rt::truthy(&o57) { o57 } else { rt::k(K + 4 /*  */).clone() } } } }))?], &[])?)?;
    if { let mut r63 = false;
    'g63: for x64 in rt::iter(&rt::g(n::G__DAYLIGHT_SHORT_WORDS))? {
    let v_word = x64;
    if rt::contains(&v_said, &v_word)? { r63 = true; break 'g63; }
    }
r63 } {
        return Ok(rt::g(n::G__DAYLIGHT_WINTER));
    }
    if { let mut r65 = false;
    'g65: for x66 in rt::iter(&rt::g(n::G__DAYLIGHT_LONG_WORDS))? {
    let v_word = x66;
    if rt::contains(&v_said, &v_word)? { r65 = true; break 'g65; }
    }
r65 } {
        if (rt::contains(&v_said, rt::k(K + 46 /* scotland */))? || rt::contains(&v_said, rt::k(K + 47 /* scottish */))? || rt::contains(&v_said, rt::k(K + 48 /* shetland */))?) {
            return Ok(rt::add(&rt::g(n::G__DAYLIGHT_SUMMER), &rt::g(n::G__DAYLIGHT_SCOTLAND))?);
        }
        return Ok(rt::g(n::G__DAYLIGHT_SUMMER));
    }
    if !rt::contains(&v_said, rt::k(K + 49 /*  december  */))? {
        v_month = self::_month_daylight(&[v_said.clone()])?;
        if !rt::is_none(&v_month) {
            let w67 = v_month.clone();
            let u67 = rt::unpack(&w67, 3)?;
            v_name = u67[0].clone();
            v_hours = u67[1].clone();
            v_minutes = u67[2].clone();
            return Ok(rt::rem(rt::k(K + 50), &V::tuple(vec![v_name.clone(), v_hours.clone(), v_minutes.clone()]))?);
        }
    }
    return Ok(rt::g(n::G__DAYLIGHT_WINTER));
}
static SIG__daylight: rt::Sig = rt::Sig { name: "_daylight", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_A_WHAT_TO_WEAR, rt::import_from(crate::knowledge::lookup::ID, "A_WHAT_TO_WEAR")?);
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 51).clone());
    rt::gset(n::G_WHAT_MAKES, rt::k(K + 52).clone());
    rt::gset(n::G_A_BAD_NIGHT, rt::k(K + 53).clone());
    rt::gset(n::G_NEW_MOON, rt::b(B::datetime_datetime, &[V::Int(2000), V::Int(1), V::Int(6), V::Int(18), V::Int(14)], &[])?);
    rt::gset(n::G_SYNODIC_MONTH, V::Float(29.530588853));
    rt::gset(n::G__next_full_moon, rt::def(&SIG__next_full_moon, vec![], self::_next_full_moon));
    rt::gset(n::G_NAMED_PLANTS, rt::k(K + 54).clone());
    rt::gset(n::G_TREES, rt::k(K + 55).clone());
    rt::gset(n::G_BOTANICAL_FRUITS, rt::k(K + 56).clone());
    rt::gset(n::G_TRUE_BERRIES, rt::b(B::frozenset, &[rt::k(K + 57).clone()], &[])?);
    rt::gset(n::G_AGGREGATE_BERRIES, rt::b(B::frozenset, &[rt::k(K + 58).clone()], &[])?);
    rt::gset(n::G_KITCHEN_FRUITS, rt::b(B::frozenset, &[rt::k(K + 59).clone()], &[])?);
    rt::gset(n::G_PLANT_PARTS, rt::k(K + 60).clone());
    rt::gset(n::G_PRODUCE, rt::b(B::tuple, &[rt::b(B::sorted, &[rt::bit_or(&rt::bit_or(&rt::bit_or(&rt::bit_or(&rt::b(B::set, &[rt::g_checked(n::G_BOTANICAL_FRUITS, "BOTANICAL_FRUITS")?], &[])?, &rt::g_checked(n::G_TRUE_BERRIES, "TRUE_BERRIES")?)?, &rt::g_checked(n::G_AGGREGATE_BERRIES, "AGGREGATE_BERRIES")?)?, &rt::g_checked(n::G_KITCHEN_FRUITS, "KITCHEN_FRUITS")?)?, &rt::b(B::set, &[rt::g_checked(n::G_PLANT_PARTS, "PLANT_PARTS")?], &[])?)?], &[])?], &[])?);
    rt::gset(n::G__SETTING_CROPS, rt::b(B::frozenset, &[rt::k(K + 61).clone()], &[])?);
    rt::gset(n::G__PLANT_TROUBLE, rt::pattern(rt::k(K + 62), &V::Int(0))?);
    rt::gset(n::G__not_the_definition, rt::def(&SIG__not_the_definition, vec![], self::_not_the_definition));
    rt::gset(n::G_THE_HARVEST_ASK, rt::k(K + 63).clone());
    rt::gset(n::G__fruiting_of_a_crop, rt::def(&SIG__fruiting_of_a_crop, vec![], self::_fruiting_of_a_crop));
    rt::gset(n::G__fruit_or_berry, rt::def(&SIG__fruit_or_berry, vec![], self::_fruit_or_berry));
    rt::gset(n::G__the_wet_day, rt::def(&SIG__the_wet_day, vec![], self::_the_wet_day));
    rt::gset(n::G__PLANTS_IN_HAND, rt::k(K + 64).clone());
    rt::gset(n::G__the_older_turns, rt::def(&SIG__the_older_turns, vec![V::Undef, V::Int(3)], self::_the_older_turns));
    rt::gset(n::G__a_plant_they_own_is_the_subject, rt::def(&SIG__a_plant_they_own_is_the_subject, vec![], self::_a_plant_they_own_is_the_subject));
    rt::gset(n::G__the_autumn_leaves, rt::def(&SIG__the_autumn_leaves, vec![], self::_the_autumn_leaves));
    rt::gset(n::G__the_tide, rt::def(&SIG__the_tide, vec![], self::_the_tide));
    rt::gset(n::G__DAYLIGHT_SHORT_WORDS, rt::k(K + 65).clone());
    rt::gset(n::G__DAYLIGHT_LONG_WORDS, rt::k(K + 66).clone());
    rt::gset(n::G__DAYLIGHT_WINTER, rt::k(K + 67).clone());
    rt::gset(n::G__DAYLIGHT_SUMMER, rt::k(K + 68).clone());
    rt::gset(n::G__DAYLIGHT_SCOTLAND, rt::k(K + 69).clone());
    rt::gset(n::G__DAYLIGHT_BY_MONTH, rt::k(K + 70).clone());
    rt::gset(n::G__month_daylight, rt::def(&SIG__month_daylight, vec![], self::_month_daylight));
    rt::gset(n::G__daylight, rt::def(&SIG__daylight, vec![], self::_daylight));
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_ENTRIES, V::list({ let mut i68: Vec<V> = Vec::new();
i68.push(crate::knowledge::lookup::entry(&[rt::k(K + 71 /* weather-front-what */).clone(), rt::k(K + 72).clone(), rt::k(K + 73).clone(), rt::k(K + 74).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i68.push(crate::knowledge::lookup::entry(&[rt::k(K + 75 /* storm-distance */).clone(), rt::k(K + 76).clone(), rt::k(K + 77).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i68.push(crate::knowledge::lookup::entry(&[rt::k(K + 78 /* hurricane-or-tornado */).clone(), rt::k(K + 79).clone(), rt::k(K + 80).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i68.push(crate::knowledge::lookup::entry(&[rt::k(K + 81 /* thunderstorm-outside */).clone(), rt::k(K + 82).clone(), rt::k(K + 83).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i68.push(crate::knowledge::lookup::entry(&[rt::k(K + 84 /* flood-warning */).clone(), rt::k(K + 85).clone(), rt::k(K + 86).clone(), rt::k(K + 87).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i68.push(crate::knowledge::lookup::entry(&[rt::k(K + 88 /* heatwave */).clone(), rt::k(K + 89).clone(), rt::k(K + 90).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i68.push(crate::knowledge::lookup::entry(&[rt::k(K + 91 /* forecast-wrong */).clone(), rt::k(K + 92).clone(), rt::k(K + 93).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i68.push(crate::knowledge::lookup::entry(&[rt::k(K + 94 /* wet-day-on-a-plan */).clone(), rt::k(K + 95).clone(), rt::g(n::G__the_wet_day), rt::k(K + 96).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i68.push(crate::knowledge::lookup::entry(&[rt::k(K + 97 /* rain-why */).clone(), V::tuple(vec![rt::k(K + 98).clone(), rt::add(rt::k(K + 99), &rt::g_checked(n::G_WHAT_MAKES, "WHAT_MAKES")?)?]), rt::k(K + 100).clone(), rt::g_checked(n::G_A_WHAT_TO_WEAR, "A_WHAT_TO_WEAR")?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i68.push(crate::knowledge::lookup::entry(&[rt::k(K + 101 /* sunset-orange */).clone(), rt::k(K + 102).clone(), rt::k(K + 103).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i68.push(crate::knowledge::lookup::entry(&[rt::k(K + 104 /* rainbow */).clone(), rt::k(K + 105).clone(), rt::k(K + 106).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i68.push(crate::knowledge::lookup::entry(&[rt::k(K + 107 /* fog */).clone(), V::tuple(vec![rt::k(K + 108).clone(), rt::add(rt::k(K + 109), &rt::g_checked(n::G_WHAT_MAKES, "WHAT_MAKES")?)?]), rt::k(K + 110).clone(), rt::k(K + 111).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i68.push(crate::knowledge::lookup::entry(&[rt::k(K + 112 /* clouds */).clone(), V::tuple(vec![rt::k(K + 113 /* cloud */).clone(), rt::add(rt::k(K + 114), &rt::g_checked(n::G_WHAT_MAKES, "WHAT_MAKES")?)?]), rt::k(K + 115).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i68.push(crate::knowledge::lookup::entry(&[rt::k(K + 116 /* snow */).clone(), V::tuple(vec![rt::k(K + 117).clone(), rt::add(rt::k(K + 118), &rt::g_checked(n::G_WHAT_MAKES, "WHAT_MAKES")?)?]), rt::k(K + 119).clone(), rt::g_checked(n::G_A_WHAT_TO_WEAR, "A_WHAT_TO_WEAR")?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i68.push(crate::knowledge::lookup::entry(&[rt::k(K + 120 /* wind */).clone(), V::tuple(vec![rt::k(K + 121).clone(), rt::add(rt::k(K + 122), &rt::g_checked(n::G_WHAT_MAKES, "WHAT_MAKES")?)?]), rt::k(K + 123).clone(), rt::add(rt::k(K + 124), &rt::g_checked(n::G_A_WHAT_TO_WEAR, "A_WHAT_TO_WEAR")?)?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i68.push(crate::knowledge::lookup::entry(&[rt::k(K + 125 /* seasons */).clone(), rt::k(K + 126).clone(), rt::k(K + 127).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i68.push(crate::knowledge::lookup::entry(&[rt::k(K + 128 /* tide-times */).clone(), rt::k(K + 129).clone(), rt::g(n::G__the_tide), rt::k(K + 130).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i68.push(crate::knowledge::lookup::entry(&[rt::k(K + 131 /* winter-daylight */).clone(), rt::k(K + 132).clone(), rt::g(n::G__daylight), rt::k(K + 133).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i68.push(crate::knowledge::lookup::entry(&[rt::k(K + 134 /* length-of-a-day */).clone(), rt::k(K + 135).clone(), rt::k(K + 136).clone(), rt::k(K + 137).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i68.push(crate::knowledge::lookup::entry(&[rt::k(K + 138 /* winter-cold */).clone(), rt::k(K + 139).clone(), rt::k(K + 140).clone(), rt::k(K + 141).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i68.push(crate::knowledge::lookup::entry(&[rt::k(K + 142 /* tides */).clone(), rt::k(K + 143).clone(), rt::k(K + 144).clone(), rt::k(K + 145).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i68.push(crate::knowledge::lookup::entry(&[rt::k(K + 146 /* northern-lights */).clone(), rt::k(K + 147).clone(), rt::k(K + 148).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i68.push(crate::knowledge::lookup::entry(&[rt::k(K + 149 /* leaves-autumn */).clone(), rt::k(K + 150).clone(), rt::g(n::G__the_autumn_leaves), rt::add(rt::k(K + 151), &rt::g_checked(n::G_NAMED_PLANTS, "NAMED_PLANTS")?)?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i68.push(crate::knowledge::lookup::entry(&[rt::k(K + 152 /* pests-eating-plants */).clone(), rt::k(K + 153).clone(), rt::k(K + 154).clone(), rt::k(K + 155).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i68.push(crate::knowledge::lookup::entry(&[rt::k(K + 156 /* city-birds-winter */).clone(), rt::k(K + 157).clone(), rt::k(K + 158).clone(), rt::k(K + 159).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i68.push(crate::knowledge::lookup::entry(&[rt::k(K + 160 /* feed-birds-winter */).clone(), rt::k(K + 161).clone(), rt::k(K + 162).clone(), rt::k(K + 163).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i68.push(crate::knowledge::lookup::entry(&[rt::k(K + 164 /* squirrels-on-the-feeder */).clone(), rt::k(K + 165).clone(), rt::k(K + 166).clone(), rt::k(K + 167).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i68.push(crate::knowledge::lookup::entry(&[rt::k(K + 168 /* dogs-thunder */).clone(), rt::k(K + 169).clone(), rt::k(K + 170).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i68.push(crate::knowledge::lookup::entry(&[rt::k(K + 171 /* dogs-fireworks */).clone(), rt::k(K + 172).clone(), rt::k(K + 173).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i68.push(crate::knowledge::lookup::entry(&[rt::k(K + 174 /* bees-important */).clone(), rt::k(K + 175).clone(), rt::k(K + 176).clone(), rt::k(K + 177).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i68.push(crate::knowledge::lookup::entry(&[rt::k(K + 178 /* tick-bite */).clone(), rt::k(K + 179).clone(), rt::k(K + 180).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i68.push(crate::knowledge::lookup::entry(&[rt::k(K + 181 /* sting */).clone(), rt::k(K + 182).clone(), rt::k(K + 183).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i68.push(crate::knowledge::lookup::entry(&[rt::k(K + 184 /* dawn-chorus */).clone(), rt::k(K + 185).clone(), rt::k(K + 186).clone(), rt::k(K + 187).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i68.push(crate::knowledge::lookup::entry(&[rt::k(K + 188 /* swallows-migrate */).clone(), rt::k(K + 189).clone(), rt::k(K + 190).clone(), rt::k(K + 191).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i68.push(crate::knowledge::lookup::entry(&[rt::k(K + 192 /* wasps-autumn */).clone(), rt::k(K + 193).clone(), rt::k(K + 194).clone(), rt::k(K + 195).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i68.push(crate::knowledge::lookup::entry(&[rt::k(K + 196 /* wasp-in-the-room */).clone(), rt::k(K + 197).clone(), rt::k(K + 198).clone(), rt::k(K + 199).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i68.push(crate::knowledge::lookup::entry(&[rt::k(K + 200 /* spring-blossom */).clone(), rt::k(K + 201).clone(), rt::k(K + 202).clone(), rt::k(K + 203).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i68.push(crate::knowledge::lookup::entry(&[rt::k(K + 204 /* spiders-indoors */).clone(), rt::k(K + 205).clone(), rt::k(K + 206).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(true), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i68.push(crate::knowledge::lookup::entry(&[rt::k(K + 207 /* clocks-change */).clone(), rt::k(K + 208).clone(), rt::k(K + 209).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i68.push(crate::knowledge::lookup::entry(&[rt::k(K + 210 /* garden-birds-gone */).clone(), rt::k(K + 211).clone(), rt::k(K + 212).clone(), rt::k(K + 213).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i68.push(crate::knowledge::lookup::entry(&[rt::k(K + 214 /* butterflies-garden */).clone(), rt::k(K + 215).clone(), rt::k(K + 216).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i68.push(crate::knowledge::lookup::entry(&[rt::k(K + 217 /* hedgehog-food */).clone(), rt::k(K + 218).clone(), rt::k(K + 219).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i68.push(crate::knowledge::lookup::entry(&[rt::k(K + 220 /* plant-breathe */).clone(), rt::k(K + 221).clone(), rt::k(K + 222).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i68.push(crate::knowledge::lookup::entry(&[rt::k(K + 223 /* moon-distance */).clone(), rt::k(K + 224).clone(), rt::k(K + 225).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i68.push(crate::knowledge::lookup::entry(&[rt::k(K + 226 /* moon-daytime */).clone(), rt::k(K + 227).clone(), rt::k(K + 228).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i68.push(crate::knowledge::lookup::entry(&[rt::k(K + 229 /* full-moon-next */).clone(), rt::k(K + 230).clone(), rt::g(n::G__next_full_moon), rt::g_checked(n::G_A_BAD_NIGHT, "A_BAD_NIGHT")?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i68.push(crate::knowledge::lookup::entry(&[rt::k(K + 231 /* moon-phases */).clone(), rt::k(K + 232).clone(), rt::k(K + 233).clone(), rt::g_checked(n::G_A_BAD_NIGHT, "A_BAD_NIGHT")?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i68.push(crate::knowledge::lookup::entry(&[rt::k(K + 234 /* fruit-or-berry */).clone(), V::tuple(vec![rt::g_checked(n::G_PRODUCE, "PRODUCE")?, rt::k(K + 235).clone()]), rt::g(n::G__fruit_or_berry), rt::k(K + 236).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_the_definition), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?); i68 }));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    init_1()?;
    Ok(())
}
