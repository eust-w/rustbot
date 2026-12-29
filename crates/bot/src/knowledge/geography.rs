//! Generated from `bot/knowledge/geography.py` by tools/py2rs.py.
//!
//! Geography: the everyday facts people check, in quizzes, homework and arguments.
//!
//! The answers lane owns this domain. Capitals and city guides live in bot/knowledge/travel.py;
//! this file is the other side of geography: how many, how big, how long, with the one number
//! or caveat that makes an answer worth remembering.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 188;
const K: u32 = 27663;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 16026;
    pub const G_entry: u32 = 16027;
    pub const G__REGIONS: u32 = 16028;
    pub const G_ANSWERS: u32 = 16029;
    pub const G_PEAKS: u32 = 16030;
    pub const G_HIGHEST_IN: u32 = 16031;
    pub const G__world: u32 = 16032;
    pub const G__feet: u32 = 16033;
    pub const G__said: u32 = 16034;
    pub const G__peak_named: u32 = 16035;
    pub const G__peak: u32 = 16036;
    pub const G__highest_in_place: u32 = 16037;
    pub const G__CONTINENT_COUNTS: u32 = 16038;
    pub const G__continent_count: u32 = 16039;
    pub const G__PLACES: u32 = 16040;
    pub const G__REGION_COUNTRY: u32 = 16041;
    pub const G__BRITAIN: u32 = 16042;
    pub const G__CROSSING_WORD: u32 = 16043;
    pub const G__DIRECTION: u32 = 16044;
    pub const G__EVERYDAY_PLACE: u32 = 16045;
    pub const G__NOT_A_PLACE: u32 = 16046;
    pub const G__ARTICLE: u32 = 16047;
    pub const G__bare_place: u32 = 16048;
    pub const G_directed_place: u32 = 16049;
    pub const G__is_everyday: u32 = 16050;
    pub const G__is_a_place: u32 = 16051;
    pub const G_crosses_a_border: u32 = 16052;
    pub const G__DESTINATION: u32 = 16053;
    pub const G_destination_place: u32 = 16054;
    pub const G_carries_it_out_of_britain: u32 = 16055;
    pub const G__ORDINAL: u32 = 16056;
    pub const G__ORDINAL_POS: u32 = 16057;
    pub const G__POS_WORD: u32 = 16058;
    pub const G__ordinal_position: u32 = 16059;
    pub const G__has: u32 = 16060;
    pub const G__region_name: u32 = 16061;
    pub const G__region_row: u32 = 16062;
    pub const G_country_extreme: u32 = 16063;
    pub const G__CONTINENT_WORDS: u32 = 16064;
    pub const G__RECORD_BIGGEST: u32 = 16065;
    pub const G__RECORD_SMALLEST: u32 = 16066;
    pub const G__RECORD_POPULOUS: u32 = 16067;
    pub const G__LEAST: u32 = 16068;
    pub const G__LIST_COUNT: u32 = 16069;
    pub const G__RECORD_LIST: u32 = 16070;
    pub const G__continent_record: u32 = 16071;
    pub const G__REGION_EXTREME: u32 = 16072;
    pub const G__REGION_EXTREME_WORDS: u32 = 16073;
    pub const G_region_extreme: u32 = 16074;
    pub const G_COUNTRIES: u32 = 16075;
    pub const G__NOT_A_COUNTRY: u32 = 16076;
    pub const G__COUNTRY_ALIASES: u32 = 16077;
    pub const G__COUNTRY_PHRASES: u32 = 16078;
    pub const G__COUNTRY_WORDS: u32 = 16079;
    pub const G_TAKES_THE: u32 = 16080;
    pub const G__display_country: u32 = 16081;
    pub const G__the_country: u32 = 16082;
    pub const G__asked: u32 = 16083;
    pub const G__sentence: u32 = 16084;
    pub const G__countries_said: u32 = 16085;
    pub const G__join_names: u32 = 16086;
    pub const G__CONTINENTS: u32 = 16087;
    pub const G__CONTINENT_NOTES: u32 = 16088;
    pub const G__CONTINENT_NOTES_BY_COUNTRY: u32 = 16089;
    pub const G__continent_said: u32 = 16090;
    pub const G__borders: u32 = 16091;
    pub const G__continent: u32 = 16092;
    pub const G__continent_countries: u32 = 16093;
    pub const G_EU_MEMBERS: u32 = 16094;
    pub const G__NOT_IN_EU: u32 = 16095;
    pub const G__in_eu: u32 = 16096;
    pub const G__COMPARES_NATIONS: u32 = 16097;
    pub const G__the_nations_explained: u32 = 16098;
    pub const G__NATION_NAMED: u32 = 16099;
    pub const G__NATION_SAID: u32 = 16100;
    pub const G__THE_FOUR: u32 = 16101;
    pub const G__the_pair_a_part_of_names: u32 = 16102;
    pub const G__uk_part: u32 = 16103;
    pub const G__RIVER_NAMES: u32 = 16104;
    pub const G__RIVER_LENGTHS: u32 = 16105;
    pub const G__RIVER_NAME_NEEDS_RIVER: u32 = 16106;
    pub const G__RIVER_LENGTH_ASK: u32 = 16107;
    pub const G__river_length: u32 = 16108;
    pub const G_ENTRIES: u32 = 16109;
}


/// A world record, unless the line asks about a named region: Africa's biggest country is
/// Algeria, not Russia, its highest mountain is Kilimanjaro, and the UK is four countries, not
/// 195. Passing is better than the world answer to a region question.
pub fn _world(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_place = V::Undef;
    let mut v_whole = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_answer = V::Undef;
    v_place = rt::b(B::re_compile, &[rt::k(K + 0).clone()], &[])?;
    v_whole = rt::k(K + 1).clone();
    v_unit = rt::k(K + 2).clone();
    v_answer = { static SIG: rt::Sig = rt::Sig { name: "answer", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; let v_place = v_place.clone(); let v_reply = v_reply.clone(); let v_unit = v_unit.clone(); let v_whole = v_whole.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_named = V::Undef;
    v_clean = { let o1 = rt::get(&v_understood, rt::k(K + 4 /* clean */))?; if rt::truthy(&o1) { o1 } else { rt::k(K + 3 /*  */).clone() } };
    v_named = rt::method(&v_place, "search", &[v_clean.clone()], &[])?;
    if (rt::truthy(&v_named) && !rt::contains(&v_whole, &rt::method(&v_named, "group", &[V::Int(1)], &[])?)? && !rt::contains(&v_unit, &rt::method(&v_named, "group", &[V::Int(1)], &[])?)?) {
        return Ok(V::None);
    }
    return Ok(v_reply.clone());
}) };
    return Ok(v_answer.clone());
}
static SIG__world: rt::Sig = rt::Sig { name: "_world", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// The same height in feet, so an answer works in either unit.
pub fn _feet(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_metres = a[0].clone();
    return Ok(rt::b(B::int, &[rt::b(B::round, &[rt::div(&v_metres, &V::Float(0.3048))?], &[])?], &[])?);
}
static SIG__feet: rt::Sig = rt::Sig { name: "_feet", params: &["metres"], positional: 1, vararg: false, kwarg: false };

pub fn _said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(rt::add(&rt::add(rt::k(K + 5 /*   */), &rt::lower(&{ let o2 = rt::get(&v_understood, rt::k(K + 4 /* clean */))?; if rt::truthy(&o2) { o2 } else { rt::k(K + 3 /*  */).clone() } })?)?, rt::k(K + 5 /*   */))?);
}
static SIG__said: rt::Sig = rt::Sig { name: "_said", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The peak row the line names, the longest name first so "table mountain" wins over a word.
pub fn _peak_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_found = V::Undef;
    let mut v_best = V::Undef;
    let mut v_name = V::Undef;
    let mut v_row = V::Undef;
    let p3_0 = self::_said(&[v_understood.clone()])?;
    let p3_1 = V::None;
    let p3_2 = rt::k(K + 3 /*  */).clone();
    v_text = p3_0;
    v_found = p3_1;
    v_best = p3_2;
    'l5: for x4 in rt::iter(&rt::method(&rt::g(n::G_PEAKS), "items", &[], &[])?)? {
        let w6 = x4;
        let u6 = rt::unpack(&w6, 2)?;
        v_name = u6[0].clone();
        v_row = u6[1].clone();
        if (rt::gt(&V::int(rt::len(&v_name)?), &V::int(rt::len(&v_best)?))? && rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 6 /* \\b */), &rt::b(B::re_escape, &[v_name.clone()], &[])?)?, rt::k(K + 6 /* \\b */))?, v_text.clone()], &[])?)) {
            let p7_0 = v_row.clone();
            let p7_1 = v_name.clone();
            v_found = p7_0;
            v_best = p7_1;
        }
    }
    return Ok(v_found.clone());
}
static SIG__peak_named: rt::Sig = rt::Sig { name: "_peak_named", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _peak(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_row = V::Undef;
    let mut v_name = V::Undef;
    let mut v_metres = V::Undef;
    let mut v_note = V::Undef;
    v_row = self::_peak_named(&[v_understood.clone()])?;
    if rt::is_none(&v_row) {
        return Ok(V::None);
    }
    let w8 = v_row.clone();
    let u8 = rt::unpack(&w8, 3)?;
    v_name = u8[0].clone();
    v_metres = u8[1].clone();
    v_note = u8[2].clone();
    return Ok(rt::rem(rt::k(K + 7 /* %s is %s metres (%s feet) high: %s */), &V::tuple(vec![v_name.clone(), rt::b(B::format, &[v_metres.clone(), rt::k(K + 8 /* , */).clone()], &[])?, rt::b(B::format, &[self::_feet(&[v_metres.clone()])?, rt::k(K + 8 /* , */).clone()], &[])?, rt::add(&rt::method(&v_note, "rstrip", &[rt::k(K + 9 /* . */).clone()], &[])?, rt::k(K + 9 /* . */))?]))?);
}
static SIG__peak: rt::Sig = rt::Sig { name: "_peak", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _highest_in_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_place = V::Undef;
    v_text = self::_said(&[v_understood.clone()])?;
    'l10: for x9 in rt::iter(&rt::b(B::sorted, &[rt::g(n::G_HIGHEST_IN)], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
        v_place = x9;
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 6 /* \\b */), &rt::b(B::re_escape, &[v_place.clone()], &[])?)?, rt::k(K + 6 /* \\b */))?, v_text.clone()], &[])?) {
            return Ok(rt::add(&rt::index(&rt::g(n::G_HIGHEST_IN), &v_place)?, rt::k(K + 9 /* . */))?);
        }
    }
    return Ok(V::None);
}
static SIG__highest_in_place: rt::Sig = rt::Sig { name: "_highest_in_place", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The continent's own total, unless the line asks about a subset of its countries.
///
/// Read the raw line, not the widened reading: after "how many countries in africa" the
/// next line "how many countries have free healthcare" carries africa in its context and
/// would otherwise get the Africa answer again. A trailing "have" is the natural
/// "how many countries does africa have"; a have/has/with before a noun is a subset.
pub fn _continent_count(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_trimmed = V::Undef;
    let mut v_name = V::Undef;
    let mut v_count = V::Undef;
    v_text = rt::lower(&{ let o11 = rt::get(&v_understood, rt::k(K + 10 /* text */))?; if rt::truthy(&o11) { o11 } else { rt::k(K + 3 /*  */).clone() } })?;
    v_trimmed = rt::b(B::re_sub, &[rt::k(K + 11 /* \\s+(?:have|has)\\s*[?.!]*$ */).clone(), rt::k(K + 3 /*  */).clone(), v_text.clone()], &[])?;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 12).clone(), v_trimmed.clone()], &[])?) {
        return Ok(V::None);
    }
    'l13: for x12 in rt::iter(&rt::g(n::G__CONTINENT_COUNTS))? {
        let w14 = x12;
        let u14 = rt::unpack(&w14, 2)?;
        v_name = u14[0].clone();
        v_count = u14[1].clone();
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 6 /* \\b */), &rt::b(B::re_escape, &[v_name.clone()], &[])?)?, rt::k(K + 6 /* \\b */))?, v_text.clone()], &[])?) {
            return Ok(v_count.clone());
        }
    }
    return Ok(V::None);
}
static SIG__continent_count: rt::Sig = rt::Sig { name: "_continent_count", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The place words after a direction, without the article in front of them.
pub fn _bare_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    let mut v_shorter = V::Undef;
    v_phrase = rt::method(&rt::strip(&{ let o15 = v_phrase.clone(); if rt::truthy(&o15) { o15 } else { rt::k(K + 3 /*  */).clone() } })?, "strip", &[rt::k(K + 13 /* .,!?;: */).clone()], &[])?;
    'l16: loop {
        v_shorter = rt::method(&rt::g(n::G__ARTICLE), "sub", &[rt::k(K + 3 /*  */).clone(), v_phrase.clone()], &[("count", V::Int(1))])?;
        if rt::eq(&v_shorter, &v_phrase) {
            return Ok(v_phrase.clone());
        }
        v_phrase = v_shorter.clone();
    }
}
static SIG__bare_place: rt::Sig = rt::Sig { name: "_bare_place", params: &["phrase"], positional: 1, vararg: false, kwarg: false };

/// The place a line carries something towards, in its own words, or None.
///
/// "can i bring food into brazil" -> "brazil"; "what should i bring to a dinner party" ->
/// "dinner party". The last word of a longer phrase is what decides, so "into the north of
/// spain" is read through "north of spain".
pub fn directed_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_place = V::Undef;
    'l19: for x17 in rt::iter(&rt::method(&rt::g(n::G__DIRECTION), "finditer", &[{ let o18 = v_line.clone(); if rt::truthy(&o18) { o18 } else { rt::k(K + 3 /*  */).clone() } }], &[])?)? {
        v_match = x17;
        v_place = self::_bare_place(&[rt::method(&v_match, "group", &[V::Int(1)], &[])?])?;
        if (rt::truthy(&v_place) && !rt::contains(&rt::g(n::G__NOT_A_PLACE), &v_place)?) {
            return Ok(v_place.clone());
        }
    }
    return Ok(V::None);
}
static SIG_directed_place: rt::Sig = rt::Sig { name: "directed_place", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the place words name a room, a building or a do rather than a country.
pub fn _is_everyday(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_place = a[0].clone();
    let mut v_name = V::Undef;
    v_place = self::_bare_place(&[v_place.clone()])?;
    'l21: for x20 in rt::iter(&rt::g(n::G__EVERYDAY_PLACE))? {
        v_name = x20;
        if (rt::eq(&v_place, &v_name) || rt::truthy(&rt::method(&v_place, "startswith", &[rt::add(&v_name, rt::k(K + 5 /*   */))?], &[])?) || rt::truthy(&rt::method(&v_place, "endswith", &[rt::add(rt::k(K + 5 /*   */), &v_name)?], &[])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__is_everyday: rt::Sig = rt::Sig { name: "_is_everyday", params: &["place"], positional: 1, vararg: false, kwarg: false };

/// The place the line travels towards, if it is one and not an everyday room or do.
pub fn _is_a_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_place = V::Undef;
    v_place = self::directed_place(&[v_line.clone()])?;
    if (rt::is_none(&v_place) || rt::truthy(&self::_is_everyday(&[v_place.clone()])?)) {
        return Ok(V::None);
    }
    return Ok(v_place.clone());
}
static SIG__is_a_place: rt::Sig = rt::Sig { name: "_is_a_place", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the line carries something across a border rather than to a do.
///
/// `customs-food` speaks only for these lines and `bring-dish` stands down for them, so the two
/// rows can never read one line two ways.
pub fn crosses_a_border(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    v_line = rt::lower(&{ let o22 = v_line.clone(); if rt::truthy(&o22) { o22 } else { rt::k(K + 3 /*  */).clone() } })?;
    if rt::truthy(&rt::method(&rt::g(n::G__CROSSING_WORD), "search", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::is_none(&self::_is_a_place(&[v_line.clone()])?)));
}
static SIG_crosses_a_border: rt::Sig = rt::Sig { name: "crosses_a_border", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The place a line travels into or to, in its own words, or None.
///
/// Only "into" and "to": "back from france" names where the food came from, which is the
/// question the Great Britain rule answers, so it is not a destination.
pub fn destination_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_place = V::Undef;
    'l25: for x23 in rt::iter(&rt::method(&rt::g(n::G__DESTINATION), "finditer", &[rt::lower(&{ let o24 = v_line.clone(); if rt::truthy(&o24) { o24 } else { rt::k(K + 3 /*  */).clone() } })?], &[])?)? {
        v_match = x23;
        v_place = self::_bare_place(&[rt::method(&v_match, "group", &[V::Int(1)], &[])?])?;
        if (rt::truthy(&v_place) && !rt::contains(&rt::g(n::G__NOT_A_PLACE), &v_place)?) {
            return Ok(v_place.clone());
        }
    }
    return Ok(V::None);
}
static SIG_destination_place: rt::Sig = rt::Sig { name: "destination_place", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the place travelled to is named and is not Britain.
///
/// The food rule in this knowledge base is the one for coming into Great Britain, so a line
/// about carrying food into Spain or China is not that row's question: it stands down and the
/// bot hedges rather than give one country's rule for another. A line with no place named
/// ("can i bring cheese back from france", "can i bring ham home") is coming here, and speaks.
pub fn carries_it_out_of_britain(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_place = V::Undef;
    v_place = self::destination_place(&[v_line.clone()])?;
    if (rt::is_none(&v_place) || rt::truthy(&self::_is_everyday(&[v_place.clone()])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::contains(&rt::g(n::G__BRITAIN), &v_place)?));
}
static SIG_carries_it_out_of_britain: rt::Sig = rt::Sig { name: "carries_it_out_of_britain", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// Which place an ordinal names: 2 for "second" and "2nd", or None.
pub fn _ordinal_position(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_word = V::Undef;
    let mut v_position = V::Undef;
    'l27: for x26 in rt::iter(&rt::method(&rt::g(n::G__ORDINAL_POS), "items", &[], &[])?)? {
        let w28 = x26;
        let u28 = rt::unpack(&w28, 2)?;
        v_word = u28[0].clone();
        v_position = u28[1].clone();
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 6 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 6 /* \\b */))?, v_clean.clone()], &[])?) {
            return Ok(v_position.clone());
        }
    }
    return Ok(V::None);
}
static SIG__ordinal_position: rt::Sig = rt::Sig { name: "_ordinal_position", params: &["clean"], positional: 1, vararg: false, kwarg: false };

pub fn _has(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_words = a[1].clone();
    return Ok(V::Bool({ let mut r29 = false;
    'g29: for x30 in rt::iter(&v_words)? {
    let v_w = x30;
    if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 6 /* \\b */), &rt::b(B::re_escape, &[v_w.clone()], &[])?)?, rt::k(K + 6 /* \\b */))?, v_clean.clone()], &[])?) { r29 = true; break 'g29; }
    }
r29 }));
}
static SIG__has: rt::Sig = rt::Sig { name: "_has", params: &["clean", "words"], positional: 2, vararg: false, kwarg: false };

/// The region a line names, adjectives included, or None.
///
/// "which african country is the largest" names Africa with the adjective, so the plain names in
/// _PLACES are not enough on their own.
pub fn _region_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_word = V::Undef;
    let mut v_region = V::Undef;
    let mut v_name = V::Undef;
    'l32: for x31 in rt::iter(&rt::g(n::G__CONTINENT_WORDS))? {
        let w33 = x31;
        let u33 = rt::unpack(&w33, 2)?;
        v_word = u33[0].clone();
        v_region = u33[1].clone();
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 6 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 6 /* \\b */))?, v_clean.clone()], &[])?) {
            return Ok(v_region.clone());
        }
    }
    'l35: for x34 in rt::iter(&rt::g(n::G__PLACES))? {
        v_name = x34;
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 6 /* \\b */), &rt::b(B::re_escape, &[v_name.clone()], &[])?)?, rt::k(K + 6 /* \\b */))?, v_clean.clone()], &[])?) {
            return Ok(v_name.clone());
        }
    }
    return Ok(V::None);
}
static SIG__region_name: rt::Sig = rt::Sig { name: "_region_name", params: &["clean"], positional: 1, vararg: false, kwarg: false };

pub fn _region_row(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_table = a[1].clone();
    let mut v_name = V::Undef;
    let mut v_key = V::Undef;
    v_table = if !rt::is_none(&v_table) { v_table.clone() } else { rt::g(n::G__REGION_COUNTRY) };
    v_name = self::_region_name(&[v_clean.clone()])?;
    if (rt::truthy(&v_name) && rt::contains(&v_table, &v_name)?) {
        return Ok(rt::index(&v_table, &v_name)?);
    }
    'l39: for x36 in rt::iter(&rt::b(B::sorted, &[rt::generator({ let mut l37: Vec<V> = Vec::new();
    for x38 in rt::iter(&v_table)? {
    let v_key = x38;
    if !!rt::contains(&rt::g(n::G__PLACES), &v_key)? { continue; }
    l37.push(v_key.clone());
    }
l37 })], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
        v_key = x36;
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 6 /* \\b */), &rt::b(B::re_escape, &[v_key.clone()], &[])?)?, rt::k(K + 6 /* \\b */))?, v_clean.clone()], &[])?) {
            return Ok(rt::index(&v_table, &v_key)?);
        }
    }
    return Ok(V::None);
}
static SIG__region_row: rt::Sig = rt::Sig { name: "_region_row", params: &["clean", "table"], positional: 2, vararg: false, kwarg: false };

/// The region's own largest or smallest country, or the world record on an unqualified line.
///
/// kind is "area" for the biggest and "small" for the smallest; world_reply is the world answer
/// the entry already had, so nothing a person got for "the biggest country" changes.
pub fn country_extreme(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_kind = a[0].clone();
    let mut v_world_reply = a[1].clone();
    let mut v_answer = V::Undef;
    v_answer = { static SIG: rt::Sig = rt::Sig { name: "answer", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; let v_kind = v_kind.clone(); let v_world_reply = v_world_reply.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_row = V::Undef;
    let mut v_look = V::Undef;
    let mut v_ranked = V::Undef;
    let mut v_position = V::Undef;
    let mut v_people = V::Undef;
    let mut v_where = V::Undef;
    v_clean = { let o40 = rt::get(&{ let o42 = v_understood.clone(); if rt::truthy(&o42) { o42 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* clean */))?; if rt::truthy(&o40) { o40 } else { rt::k(K + 3 /*  */).clone() } };
    v_clean = rt::lower(&v_clean)?;
    v_row = self::_region_row(&[v_clean.clone(), V::None])?;
    if !rt::truthy(&v_row) {
        return Ok(v_world_reply.clone());
    }
    v_look = if rt::truthy(&self::_has(&[v_clean.clone(), rt::g(n::G__RECORD_SMALLEST)])?) { rt::k(K + 14 /* small */).clone() } else { v_kind.clone() };
    v_ranked = rt::get(&v_row, &if rt::eq_str(&v_look, "small") { rt::k(K + 15 /* bottom */).clone() } else { rt::k(K + 16 /* top */).clone() })?;
    v_position = self::_ordinal_position(&[v_clean.clone()])?;
    v_people = { let o43 = rt::get(&v_row, rt::k(K + 18 /* people */))?; if rt::truthy(&o43) { o43 } else { rt::k(K + 17).clone() } };
    if (rt::truthy(&v_position) && rt::truthy(&self::_has(&[v_clean.clone(), rt::g(n::G__RECORD_POPULOUS)])?) && rt::ge(&V::int(rt::len(&v_people)?), &v_position)?) {
        v_where = rt::method(&{ let o44 = self::_region_name(&[v_clean.clone()])?; if rt::truthy(&o44) { o44 } else { rt::k(K + 3 /*  */).clone() } }, "title", &[], &[])?;
        return Ok(rt::rem(rt::k(K + 19), &V::tuple(vec![rt::index(&v_people, &rt::sub(&v_position, &V::Int(1))?)?, rt::index(&rt::g(n::G__POS_WORD), &v_position)?, v_where.clone(), rt::index(&v_people, &V::Int(0))?, rt::index(&v_people, &V::Int(1))?, rt::index(&v_people, &V::Int(2))?]))?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__ORDINAL), "search", &[v_clean.clone()], &[])?) {
        return Ok({ let o45 = v_ranked.clone(); if rt::truthy(&o45) { o45 } else { v_world_reply.clone() } });
    }
    if rt::truthy(&rt::method(&rt::g(n::G__RECORD_LIST), "search", &[v_clean.clone()], &[])?) {
        return Ok({ let o46 = v_ranked.clone(); if rt::truthy(&o46) { o46 } else { v_world_reply.clone() } });
    }
    return Ok({ let o47 = rt::get(&v_row, &v_look)?; if rt::truthy(&o47) { o47 } else { v_world_reply.clone() } });
}) };
    return Ok(v_answer.clone());
}
static SIG_country_extreme: rt::Sig = rt::Sig { name: "country_extreme", params: &["kind", "world_reply"], positional: 2, vararg: false, kwarg: false };

/// Africa's biggest country, Europe's smallest, Asia's most people: the record inside the
/// continent the line names, with the record that was asked for first.
///
/// Only a continent this file knows is answered, and Antarctica is answered with the fact that
/// it has no countries rather than passed, because that is the answer to the question.
pub fn _continent_record(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_row = V::Undef;
    let mut v_has = V::Undef;
    v_text = rt::lower(&{ let o49 = rt::get(&v_understood, rt::k(K + 4 /* clean */))?; if rt::truthy(&o49) { o49 } else { { let o48 = rt::get(&v_understood, rt::k(K + 10 /* text */))?; if rt::truthy(&o48) { o48 } else { rt::k(K + 3 /*  */).clone() } } } })?;
    v_row = self::_region_row(&[v_text.clone(), V::None])?;
    if !rt::truthy(&v_row) {
        return Ok(V::None);
    }
    v_has = { static SIG: rt::Sig = rt::Sig { name: "has", params: &["words"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_text = v_text.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    return Ok(V::Bool({ let mut r50 = false;
    'g50: for x51 in rt::iter(&v_words)? {
    let v_w = x51;
    if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 6 /* \\b */), &rt::b(B::re_escape, &[v_w.clone()], &[])?)?, rt::k(K + 6 /* \\b */))?, v_text.clone()], &[])?) { r50 = true; break 'g50; }
    }
r50 }));
}) };
    if (rt::truthy(&rt::call(&v_has.clone(), &[rt::g(n::G__LEAST)], &[])?) || (rt::truthy(&rt::call(&v_has.clone(), &[rt::g(n::G__RECORD_SMALLEST)], &[])?) && rt::truthy(&rt::call(&v_has.clone(), &[rt::g(n::G__RECORD_POPULOUS)], &[])?))) {
        return Ok(rt::get(&v_row, rt::k(K + 20 /* least */))?);
    }
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::g(n::G__RECORD_POPULOUS)], &[])?) {
        return Ok(rt::get(&v_row, rt::k(K + 21 /* populous */))?);
    }
    return Ok(V::None);
}
static SIG__continent_record: rt::Sig = rt::Sig { name: "_continent_record", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The region's own river, mountain or desert; the world answer only on an unqualified line.
///
/// The fallback is _world, so a named place this file has no fact for (a country, a subregion)
/// still passes rather than gets the world's answer.
pub fn region_extreme(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_kind = a[0].clone();
    let mut v_world_reply = a[1].clone();
    let mut v_world = V::Undef;
    let mut v_answer = V::Undef;
    v_world = self::_world(&[v_world_reply.clone()])?;
    v_answer = { static SIG: rt::Sig = rt::Sig { name: "answer", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; let v_kind = v_kind.clone(); let v_world = v_world.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_row = V::Undef;
    v_clean = rt::lower(&{ let o52 = rt::get(&{ let o54 = v_understood.clone(); if rt::truthy(&o54) { o54 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* clean */))?; if rt::truthy(&o52) { o52 } else { rt::k(K + 3 /*  */).clone() } })?;
    v_row = self::_region_row(&[v_clean.clone(), rt::g(n::G__REGION_EXTREME)])?;
    if rt::is_none(&v_row) {
        return Ok(rt::call(&v_world.clone(), &[v_memory.clone(), v_understood.clone()], &[])?);
    }
    return Ok(rt::get(&v_row, &v_kind)?);
}) };
    return Ok(v_answer.clone());
}
static SIG_region_extreme: rt::Sig = rt::Sig { name: "region_extreme", params: &["kind", "world_reply"], positional: 2, vararg: false, kwarg: false };

/// A country key as it is written in a sentence: Czech Republic, the US, Ivory Coast.
pub fn _display_country(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_name = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    if rt::eq_str(&v_name, "united states") {
        return Ok(rt::k(K + 23 /* the US */).clone());
    }
    if rt::eq_str(&v_name, "united kingdom") {
        return Ok(rt::k(K + 25 /* the UK */).clone());
    }
    if rt::eq_str(&v_name, "united arab emirates") {
        return Ok(rt::k(K + 27 /* the UAE */).clone());
    }
    if rt::contains(&rt::g(n::G__NOT_A_COUNTRY), &v_name)? {
        return Ok(rt::index(&rt::g(n::G__NOT_A_COUNTRY), &v_name)?);
    }
    v_words = V::list(vec![]);
    'l56: for x55 in rt::iter(&rt::split(&v_name)?)? {
        v_word = x55;
        if (rt::contains(rt::k(K + 28), &v_word)? && rt::truthy(&v_words)) {
            let _ = rt::method(&v_words, "append", &[v_word.clone()], &[])?;
        } else {
            if rt::contains(&v_word, rt::k(K + 29 /* - */))? {
                let _ = rt::method(&v_words, "append", &[rt::join(rt::k(K + 29 /* - */), { let mut l57: Vec<V> = Vec::new();
                for x58 in rt::iter(&rt::method(&v_word, "split", &[rt::k(K + 29 /* - */).clone()], &[])?)? {
                let v_part = x58;
                l57.push(rt::method(&v_part, "capitalize", &[], &[])?);
                }
l57 })?], &[])?;
            } else {
                let _ = rt::method(&v_words, "append", &[rt::method(&v_word, "capitalize", &[], &[])?], &[])?;
            }
        }
    }
    return Ok(rt::method(rt::k(K + 5 /*   */), "join", &[v_words.clone()], &[])?);
}
static SIG__display_country: rt::Sig = rt::Sig { name: "_display_country", params: &["name"], positional: 1, vararg: false, kwarg: false };

/// The name as it reads in a sentence: "France", "the Netherlands", "the UK".
pub fn _the_country(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_name = a[0].clone();
    let mut v_shown = V::Undef;
    v_shown = self::_display_country(&[v_name.clone()])?;
    if (rt::truthy(&rt::method(&v_shown, "startswith", &[rt::k(K + 30 /* the  */).clone()], &[])?) || !rt::contains(&rt::g(n::G_TAKES_THE), &v_name)?) {
        return Ok(v_shown.clone());
    }
    return Ok(rt::add(rt::k(K + 30 /* the  */), &v_shown)?);
}
static SIG__the_country: rt::Sig = rt::Sig { name: "_the_country", params: &["name"], positional: 1, vararg: false, kwarg: false };

/// Whether the line is a question at all, which is what these facts answer.
///
/// A country is named in a great many statements - "my neighbour is from france", "the people
/// next door are from poland", "our neighbours in spain are friendly" - and a border is not what
/// any of them are about. The understanding engine already reads a line as a question or a
/// statement, so these rows only answer the questions and pass on the rest.
pub fn _asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(V::Bool(rt::eq_str(&{ let o59 = rt::get(&{ let o61 = v_understood.clone(); if rt::truthy(&o61) { o61 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 32 /* kind */))?; if rt::truthy(&o59) { o59 } else { rt::k(K + 3 /*  */).clone() } }, "question")));
}
static SIG__asked: rt::Sig = rt::Sig { name: "_asked", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The reply with its first letter a capital, for the names that start with "the".
pub fn _sentence(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    return Ok(if rt::truthy(&v_answer) { rt::add(&rt::method(&rt::slice(&v_answer, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_answer, &V::Int(1), &V::None, &V::None)?)? } else { v_answer.clone() });
}
static SIG__sentence: rt::Sig = rt::Sig { name: "_sentence", params: &["answer"], positional: 1, vararg: false, kwarg: false };

/// The countries a line names, in the order it says them, as keys into COUNTRIES.
pub fn _countries_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_taken = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_match = V::Undef;
    let mut v_start = V::Undef;
    let mut v_end = V::Undef;
    let mut v_said = V::Undef;
    let mut v__ = V::Undef;
    let mut v_name = V::Undef;
    let p62_0 = V::list(vec![]);
    let p62_1 = V::list(vec![]);
    v_found = p62_0;
    v_taken = p62_1;
    'l64: for x63 in rt::iter(&rt::g(n::G__COUNTRY_PHRASES))? {
        v_phrase = x63;
        'l66: for x65 in rt::iter(&rt::b(B::re_finditer, &[rt::add(&rt::add(rt::k(K + 33 /* (?<![a-z]) */), &rt::b(B::re_escape, &[v_phrase.clone()], &[])?)?, rt::k(K + 34 /* (?![a-z]) */))?, v_clean.clone()], &[])?)? {
            v_match = x65;
            let w67 = rt::method(&v_match, "span", &[], &[])?;
            let u67 = rt::unpack(&w67, 2)?;
            v_start = u67[0].clone();
            v_end = u67[1].clone();
            if { let mut r68 = false;
            'g68: for x69 in rt::iter(&v_taken)? {
            let u70 = rt::unpack(&x69, 2)?;
            let v_before = u70[0].clone();
            let v_after = u70[1].clone();
            if (rt::lt(&v_before, &v_end)? && rt::lt(&v_start, &v_after)?) { r68 = true; break 'g68; }
            }
r68 } {
                continue 'l66;
            }
            let _ = rt::method(&v_taken, "append", &[V::tuple(vec![v_start.clone(), v_end.clone()])], &[])?;
            let _ = rt::method(&v_found, "append", &[V::tuple(vec![v_start.clone(), rt::method(&rt::g(n::G__COUNTRY_ALIASES), "get", &[v_phrase.clone(), v_phrase.clone()], &[])?])], &[])?;
        }
    }
    let _ = rt::method(&v_found, "sort", &[], &[])?;
    v_said = V::list(vec![]);
    'l72: for x71 in rt::iter(&v_found)? {
        let w73 = x71;
        let u73 = rt::unpack(&w73, 2)?;
        v__ = u73[0].clone();
        v_name = u73[1].clone();
        if !rt::contains(&v_said, &v_name)? {
            let _ = rt::method(&v_said, "append", &[v_name.clone()], &[])?;
        }
    }
    return Ok(v_said.clone());
}
static SIG__countries_said: rt::Sig = rt::Sig { name: "_countries_said", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// A list said the way a person says it: one, two and three.
pub fn _join_names(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_names = a[0].clone();
    v_names = V::list({ let mut l74: Vec<V> = Vec::new();
    for x75 in rt::iter(&v_names)? {
    let v_n = x75;
    l74.push(self::_the_country(&[v_n.clone()])?);
    }
l74 });
    if rt::eq(&V::int(rt::len(&v_names)?), &V::Int(1)) {
        return Ok(rt::index(&v_names, &V::Int(0))?);
    }
    return Ok(rt::add(&rt::add(&rt::method(rt::k(K + 35 /* ,  */), "join", &[rt::slice(&v_names, &V::None, &V::Int(-1), &V::None)?], &[])?, rt::k(K + 36 /*  and  */))?, &rt::index(&v_names, &V::Int(-1))?)?);
}
static SIG__join_names: rt::Sig = rt::Sig { name: "_join_names", params: &["names"], positional: 1, vararg: false, kwarg: false };

/// The continent a line names, as the name this file uses, or None.
pub fn _continent_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_best = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_name = V::Undef;
    v_best = V::None;
    'l77: for x76 in rt::iter(&rt::b(B::sorted, &[rt::method(&rt::g(n::G__CONTINENTS), "items", &[], &[])?], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["row"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_row = a[0].clone();
    Ok(V::int(rt::len(&rt::index(&v_row, &V::Int(0))?)?))
}) }), ("reverse", V::Bool(true))])?)? {
        let w78 = x76;
        let u78 = rt::unpack(&w78, 2)?;
        v_phrase = u78[0].clone();
        v_name = u78[1].clone();
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 33 /* (?<![a-z]) */), &rt::b(B::re_escape, &[v_phrase.clone()], &[])?)?, rt::k(K + 34 /* (?![a-z]) */))?, v_clean.clone()], &[])?) {
            v_best = v_name.clone();
            break 'l77;
        }
    }
    return Ok(v_best.clone());
}
static SIG__continent_said: rt::Sig = rt::Sig { name: "_continent_said", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// Which countries touch the one the line names, and whether two of them touch each other.
pub fn _borders(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_said = V::Undef;
    let mut v_first = V::Undef;
    let mut v_row = V::Undef;
    let mut v__ = V::Undef;
    let mut v_next_to = V::Undef;
    let mut v_note = V::Undef;
    let mut v_other = V::Undef;
    let mut v_answer = V::Undef;
    if !rt::truthy(&self::_asked(&[v_understood.clone()])?) {
        return Ok(V::None);
    }
    v_clean = rt::lower(&{ let o79 = rt::get(&{ let o81 = v_understood.clone(); if rt::truthy(&o81) { o81 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* clean */))?; if rt::truthy(&o79) { o79 } else { rt::k(K + 3 /*  */).clone() } })?;
    v_said = self::_countries_said(&[v_clean.clone()])?;
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    v_first = rt::index(&v_said, &V::Int(0))?;
    v_row = rt::get(&rt::g(n::G_COUNTRIES), &v_first)?;
    if rt::is_none(&v_row) {
        return Ok(V::None);
    }
    let w82 = v_row.clone();
    let u82 = rt::unpack(&w82, 3)?;
    v__ = u82[0].clone();
    v_next_to = u82[1].clone();
    v_note = u82[2].clone();
    if rt::gt(&V::int(rt::len(&v_said)?), &V::Int(1))? {
        v_other = rt::index(&v_said, &V::Int(1))?;
        if (rt::contains(&v_next_to, &v_other)? || rt::contains(&rt::index(&{ let o83 = rt::get(&rt::g(n::G_COUNTRIES), &v_other)?; if rt::truthy(&o83) { o83 } else { rt::k(K + 37).clone() } }, &V::Int(1))?, &v_first)?) {
            return Ok(self::_sentence(&[rt::rem(rt::k(K + 38 /* Yes - %s and %s share a border. */), &V::tuple(vec![self::_the_country(&[v_first.clone()])?, self::_display_country(&[v_other.clone()])?]))?])?);
        }
        return Ok(self::_sentence(&[rt::rem(rt::k(K + 39 /* No - %s and %s do not share a land border. */), &V::tuple(vec![self::_the_country(&[v_first.clone()])?, self::_display_country(&[v_other.clone()])?]))?])?);
    }
    if !rt::truthy(&v_next_to) {
        return Ok(self::_sentence(&[rt::rem(rt::k(K + 40 /* %s has no land neighbours.%s */), &V::tuple(vec![self::_the_country(&[v_first.clone()])?, if rt::truthy(&v_note) { rt::add(rt::k(K + 5 /*   */), &v_note)? } else { rt::k(K + 3 /*  */).clone() }]))?])?);
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 41 /* \\bhow many\\b */).clone(), v_clean.clone()], &[])?) {
        return Ok(self::_sentence(&[rt::rem(rt::k(K + 42 /* %s has %d land neighbours: %s. */), &V::tuple(vec![self::_the_country(&[v_first.clone()])?, V::int(rt::len(&v_next_to)?), self::_join_names(&[v_next_to.clone()])?]))?])?);
    }
    v_answer = rt::rem(rt::k(K + 43 /* %s borders %s. */), &V::tuple(vec![self::_the_country(&[v_first.clone()])?, self::_join_names(&[v_next_to.clone()])?]))?;
    return Ok(self::_sentence(&[rt::add(&v_answer, &if rt::truthy(&v_note) { rt::add(rt::k(K + 5 /*   */), &v_note)? } else { rt::k(K + 3 /*  */).clone() })?])?);
}
static SIG__borders: rt::Sig = rt::Sig { name: "_borders", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The continent a named country is in, and whether it is in the one the line names.
///
/// "what continent is egypt in" and "is egypt in africa" are the same fact said two ways, so the
/// same row answers both: the second one starts with yes or no and says where it is instead.
pub fn _continent(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_said = V::Undef;
    let mut v_row = V::Undef;
    let mut v_where = V::Undef;
    let mut v_answer = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_note = V::Undef;
    if !rt::truthy(&self::_asked(&[v_understood.clone()])?) {
        return Ok(V::None);
    }
    v_clean = rt::lower(&{ let o84 = rt::get(&{ let o86 = v_understood.clone(); if rt::truthy(&o86) { o86 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* clean */))?; if rt::truthy(&o84) { o84 } else { rt::k(K + 3 /*  */).clone() } })?;
    v_said = self::_countries_said(&[v_clean.clone()])?;
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    v_row = rt::get(&rt::g(n::G_COUNTRIES), &rt::index(&v_said, &V::Int(0))?)?;
    if (rt::is_none(&v_row) || !rt::truthy(&rt::index(&v_row, &V::Int(0))?)) {
        return Ok(V::None);
    }
    v_where = rt::index(&v_row, &V::Int(0))?;
    v_answer = rt::rem(rt::k(K + 44 /* %s is in %s. */), &V::tuple(vec![self::_the_country(&[rt::index(&v_said, &V::Int(0))?])?, v_where.clone()]))?;
    v_asked = self::_continent_said(&[v_clean.clone()])?;
    if (!rt::is_none(&v_asked) && rt::contains(&rt::lower(&v_where)?, &rt::lower(&v_asked)?)? && !rt::eq(&v_asked, &v_where)) {
        v_answer = rt::add(rt::k(K + 45 /* Yes -  */), &v_answer)?;
    } else {
        if (!rt::is_none(&v_asked) && !rt::eq(&v_asked, &v_where)) {
            v_answer = rt::add(rt::k(K + 46 /* No -  */), &v_answer)?;
        }
    }
    v_note = rt::method(&rt::g(n::G__CONTINENT_NOTES_BY_COUNTRY), "get", &[rt::index(&v_said, &V::Int(0))?, rt::k(K + 3 /*  */).clone()], &[])?;
    return Ok(self::_sentence(&[rt::add(&v_answer, &if rt::truthy(&v_note) { rt::add(rt::k(K + 5 /*   */), &v_note)? } else { rt::k(K + 3 /*  */).clone() })?])?);
}
static SIG__continent: rt::Sig = rt::Sig { name: "_continent", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The countries usually counted in a continent, from the same table the borders come from.
pub fn _continent_countries(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_region = V::Undef;
    let mut v_members = V::Undef;
    if !rt::truthy(&self::_asked(&[v_understood.clone()])?) {
        return Ok(V::None);
    }
    v_clean = rt::lower(&{ let o87 = rt::get(&{ let o89 = v_understood.clone(); if rt::truthy(&o89) { o89 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* clean */))?; if rt::truthy(&o87) { o87 } else { rt::k(K + 3 /*  */).clone() } })?;
    v_region = self::_continent_said(&[v_clean.clone()])?;
    if rt::is_none(&v_region) {
        return Ok(V::None);
    }
    v_members = V::list({ let mut l90: Vec<V> = Vec::new();
    for x91 in rt::iter(&rt::method(&rt::g(n::G_COUNTRIES), "items", &[], &[])?)? {
    let u92 = rt::unpack(&x91, 2)?;
    let v_name = u92[0].clone();
    let v_row = u92[1].clone();
    if !rt::eq(&rt::index(&v_row, &V::Int(0))?, &v_region) { continue; }
    l90.push(v_name.clone());
    }
l90 });
    if !rt::truthy(&v_members) {
        return Ok(V::None);
    }
    return Ok(rt::rem(rt::k(K + 47 /* The countries usually counted in %s: %s. %s */), &V::tuple(vec![v_region.clone(), self::_join_names(&[v_members.clone()])?, rt::method(&rt::g(n::G__CONTINENT_NOTES), "get", &[v_region.clone(), rt::k(K + 3 /*  */).clone()], &[])?]))?);
}
static SIG__continent_countries: rt::Sig = rt::Sig { name: "_continent_countries", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Whether a named country is in the EU, or which countries are.
pub fn _in_eu(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_said = V::Undef;
    let mut v_country = V::Undef;
    let mut v_reason = V::Undef;
    if !rt::truthy(&self::_asked(&[v_understood.clone()])?) {
        return Ok(V::None);
    }
    v_clean = rt::lower(&{ let o93 = rt::get(&{ let o95 = v_understood.clone(); if rt::truthy(&o95) { o95 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* clean */))?; if rt::truthy(&o93) { o93 } else { rt::k(K + 3 /*  */).clone() } })?;
    v_said = self::_countries_said(&[v_clean.clone()])?;
    if !rt::truthy(&v_said) {
        return Ok(rt::k(K + 48).clone());
    }
    v_country = rt::index(&v_said, &V::Int(0))?;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 49 /* \\b(leave|leaves|leaving|left|quit|quitting|brexit)\\b */).clone(), v_clean.clone()], &[])?) {
        if rt::eq_str(&v_country, "united kingdom") {
            return Ok(rt::k(K + 50).clone());
        }
        if rt::contains(&rt::g(n::G_EU_MEMBERS), &v_country)? {
            return Ok(self::_sentence(&[rt::rem(rt::k(K + 51 /* No - %s is still in the EU; it is one of the 27 members. */), &self::_the_country(&[v_country.clone()])?)?])?);
        }
        return Ok(self::_sentence(&[rt::rem(rt::k(K + 52 /* No - %s was never in the EU, so there was nothing to leave. */), &self::_the_country(&[v_country.clone()])?)?])?);
    }
    if rt::contains(&rt::g(n::G_EU_MEMBERS), &v_country)? {
        return Ok(self::_sentence(&[rt::rem(rt::k(K + 53 /* Yes - %s is one of the 27 countries in the EU. */), &self::_the_country(&[v_country.clone()])?)?])?);
    }
    v_reason = rt::get(&rt::g(n::G__NOT_IN_EU), &v_country)?;
    if rt::truthy(&v_reason) {
        return Ok(self::_sentence(&[rt::rem(rt::k(K + 54 /* No - %s is not in the EU: %s */), &V::tuple(vec![self::_the_country(&[v_country.clone()])?, v_reason.clone()]))?])?);
    }
    return Ok(self::_sentence(&[rt::rem(rt::k(K + 55 /* No - %s is not in the EU. */), &self::_the_country(&[v_country.clone()])?)?])?);
}
static SIG__in_eu: rt::Sig = rt::Sig { name: "_in_eu", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The one explanation every comparison of these names comes to.
pub fn _the_nations_explained(a: &[V]) -> R {
    let _depth = rt::enter()?;
    return Ok(rt::k(K + 56).clone());
}
static SIG__the_nations_explained: rt::Sig = rt::Sig { name: "_the_nations_explained", params: &[], positional: 0, vararg: false, kwarg: false };

/// The answer for "is X part of Y" when both are named, or None when the UK is the answer.
pub fn _the_pair_a_part_of_names(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_split = V::Undef;
    let mut v_before = V::Undef;
    let mut v_after = V::Undef;
    let mut v_one = V::Undef;
    let mut v_two = V::Undef;
    v_split = rt::b(B::re_search, &[rt::k(K + 57 /* \\bpart of\\b */).clone(), v_clean.clone()], &[])?;
    if !rt::truthy(&v_split) {
        return Ok(V::None);
    }
    v_before = rt::method(&rt::g(n::G__NATION_NAMED), "findall", &[rt::slice(&v_clean, &V::None, &rt::method(&v_split, "start", &[], &[])?, &V::None)?], &[])?;
    v_after = rt::method(&rt::g(n::G__NATION_NAMED), "findall", &[rt::slice(&v_clean, &rt::method(&v_split, "end", &[], &[])?, &V::None, &V::None)?], &[])?;
    if (!rt::truthy(&v_before) || !rt::truthy(&v_after)) {
        return Ok(V::None);
    }
    let p96_0 = rt::index(&v_before, &V::Int(-1))?;
    let p96_1 = rt::index(&v_after, &V::Int(0))?;
    v_one = p96_0;
    v_two = p96_1;
    if rt::eq(&v_one, &v_two) {
        return Ok(V::None);
    }
    if rt::contains(rt::k(K + 58), &v_two)? {
        return Ok(V::None);
    }
    if rt::eq_str(&v_two, "europe") {
        if (rt::contains(&rt::g(n::G__THE_FOUR), &v_one)? || rt::contains(rt::k(K + 60), &v_one)?) {
            return Ok(rt::rem(rt::k(K + 61), &rt::index(&rt::g(n::G__NATION_SAID), &v_one)?)?);
        }
        return Ok(rt::k(K + 62).clone());
    }
    if (rt::contains(&rt::g(n::G__THE_FOUR), &v_one)? && rt::contains(&rt::g(n::G__THE_FOUR), &v_two)?) {
        return Ok(rt::rem(rt::k(K + 63), &V::tuple(vec![rt::index(&rt::g(n::G__NATION_SAID), &v_one)?, rt::index(&rt::g(n::G__NATION_SAID), &v_two)?]))?);
    }
    if rt::contains(rt::k(K + 64), &v_two)? {
        if rt::contains(rt::k(K + 65), &v_one)? {
            return Ok(rt::rem(rt::k(K + 66), &V::tuple(vec![rt::index(&rt::g(n::G__NATION_SAID), &v_one)?, if rt::eq_str(&v_one, "northern ireland") { rt::k(K + 68).clone() } else { rt::k(K + 69 /*  The Republic of Ireland is a separate country. */).clone() }]))?);
        }
        return Ok(rt::rem(rt::k(K + 70), &V::tuple(vec![rt::index(&rt::g(n::G__NATION_SAID), &v_one)?, if rt::eq_str(&v_one, "scotland") { rt::k(K + 72 /* England and Wales */).clone() } else { if rt::eq_str(&v_one, "england") { rt::k(K + 74 /* Scotland and Wales */).clone() } else { rt::k(K + 75 /* England and Scotland */).clone() } }]))?);
    }
    if (rt::contains(rt::k(K + 76), &v_two)? && rt::contains(&rt::g(n::G__THE_FOUR), &v_one)?) {
        return Ok(rt::rem(rt::k(K + 77), &V::tuple(vec![rt::index(&rt::g(n::G__NATION_SAID), &v_one)?, if rt::eq_str(&v_one, "northern ireland") { rt::k(K + 78 /* Northern Ireland is the part of the UK on the same island. */).clone() } else { rt::k(K + 79).clone() }]))?);
    }
    return Ok(V::None);
}
static SIG__the_pair_a_part_of_names: rt::Sig = rt::Sig { name: "_the_pair_a_part_of_names", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// Whether a part of the UK is in the UK, and whether Ireland is one of them.
pub fn _uk_part(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_says = V::Undef;
    let mut v_comparison = V::Undef;
    let mut v_pair = V::Undef;
    let mut v_part = V::Undef;
    v_clean = rt::lower(&{ let o97 = rt::get(&{ let o99 = v_understood.clone(); if rt::truthy(&o99) { o99 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* clean */))?; if rt::truthy(&o97) { o97 } else { rt::k(K + 3 /*  */).clone() } })?;
    v_says = { static SIG: rt::Sig = rt::Sig { name: "says", params: &["phrase"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_clean = v_clean.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    return Ok(V::Bool(!rt::is_none(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 33 /* (?<![a-z]) */), &rt::b(B::re_escape, &[v_phrase.clone()], &[])?)?, rt::k(K + 34 /* (?![a-z]) */))?, v_clean.clone()], &[])?)));
}) };
    v_comparison = { let o103 = rt::call(&v_says.clone(), &[rt::k(K + 84 /* british isles */).clone()], &[])?; if rt::truthy(&o103) { o103 } else { { let o102 = rt::call(&v_says.clone(), &[rt::k(K + 83 /* difference */).clone()], &[])?; if rt::truthy(&o102) { o102 } else { { let o101 = rt::call(&v_says.clone(), &[rt::k(K + 82 /* same */).clone()], &[])?; if rt::truthy(&o101) { o101 } else { { let o100 = rt::call(&v_says.clone(), &[rt::k(K + 81 /* versus */).clone()], &[])?; if rt::truthy(&o100) { o100 } else { rt::call(&v_says.clone(), &[rt::k(K + 80 /*  vs  */).clone()], &[])? } } } } } } } };
    if (!rt::truthy(&self::_asked(&[v_understood.clone()])?) && !rt::truthy(&v_comparison)) {
        return Ok(V::None);
    }
    if rt::truthy(&v_comparison) {
        return Ok(self::_the_nations_explained(&[])?);
    }
    v_pair = self::_the_pair_a_part_of_names(&[v_clean.clone()])?;
    if !rt::is_none(&v_pair) {
        return Ok(v_pair.clone());
    }
    if rt::truthy(&rt::call(&v_says.clone(), &[rt::k(K + 67 /* northern ireland */).clone()], &[])?) {
        v_part = rt::k(K + 85 /* Northern Ireland */).clone();
    } else {
        if rt::truthy(&rt::call(&v_says.clone(), &[rt::k(K + 86 /* ireland */).clone()], &[])?) {
            return Ok(rt::k(K + 87).clone());
        } else {
            v_part = 'n104: {             for x105 in rt::iter(rt::k(K + 88))? {
            let v_name = x105;
            if !rt::truthy(&rt::call(&v_says.clone(), &[v_name.clone()], &[])?) { continue; }
            break 'n104 rt::method(&v_name, "title", &[], &[])?;
            }
V::None };
        }
    }
    if rt::is_none(&v_part) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::call(&v_says.clone(), &[rt::k(K + 89 /* a country */).clone()], &[])?) || rt::truthy(&rt::call(&v_says.clone(), &[rt::k(K + 90 /* independent country */).clone()], &[])?) || rt::truthy(&rt::call(&v_says.clone(), &[rt::k(K + 91 /* sovereign */).clone()], &[])?)) {
        if rt::eq_str(&v_part, "Northern Ireland") {
            return Ok(rt::k(K + 92).clone());
        }
        return Ok(rt::rem(rt::k(K + 93), &v_part)?);
    }
    if (rt::truthy(&rt::call(&v_says.clone(), &[rt::k(K + 94 /* independent */).clone()], &[])?) || rt::truthy(&rt::call(&v_says.clone(), &[rt::k(K + 95 /* separate country */).clone()], &[])?)) {
        return Ok(rt::rem(rt::k(K + 96), &v_part)?);
    }
    return Ok(rt::rem(rt::k(K + 97), &v_part)?);
}
static SIG__uk_part: rt::Sig = rt::Sig { name: "_uk_part", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The length of the river the line names, or None when it names none of them.
pub fn _river_length(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_name = V::Undef;
    let mut v_text = V::Undef;
    v_clean = rt::lower(&rt::str(&{ let o109 = rt::get(&{ let o111 = v_reading.clone(); if rt::truthy(&o111) { o111 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 10 /* text */))?; if rt::truthy(&o109) { o109 } else { { let o106 = rt::get(&{ let o108 = v_reading.clone(); if rt::truthy(&o108) { o108 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* clean */))?; if rt::truthy(&o106) { o106 } else { rt::k(K + 3 /*  */).clone() } } } }))?;
    if !rt::truthy(&rt::method(&rt::g(n::G__RIVER_LENGTH_ASK), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    'l113: for x112 in rt::iter(&rt::g(n::G__RIVER_LENGTHS))? {
        let w114 = x112;
        let u114 = rt::unpack(&w114, 2)?;
        v_name = u114[0].clone();
        v_text = u114[1].clone();
        if !rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 6 /* \\b */), &rt::b(B::re_escape, &[v_name.clone()], &[])?)?, rt::k(K + 6 /* \\b */))?, v_clean.clone()], &[])?) {
            continue 'l113;
        }
        if (rt::contains(&rt::g(n::G__RIVER_NAME_NEEDS_RIVER), &v_name)? && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 98 /* \\briver\\b */).clone(), v_clean.clone()], &[])?)) {
            continue 'l113;
        }
        return Ok(v_text.clone());
    }
    return Ok(V::None);
}
static SIG__river_length: rt::Sig = rt::Sig { name: "_river_length", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G__REGIONS, rt::k(K + 99).clone());
    rt::gset(n::G_ANSWERS, rt::k(K + 100).clone());
    rt::gset(n::G_PEAKS, rt::k(K + 101).clone());
    rt::gset(n::G_HIGHEST_IN, rt::k(K + 102).clone());
    rt::gset(n::G__world, rt::def(&SIG__world, vec![], self::_world));
    rt::gset(n::G__feet, rt::def(&SIG__feet, vec![], self::_feet));
    rt::gset(n::G__said, rt::def(&SIG__said, vec![], self::_said));
    rt::gset(n::G__peak_named, rt::def(&SIG__peak_named, vec![], self::_peak_named));
    rt::gset(n::G__peak, rt::def(&SIG__peak, vec![], self::_peak));
    rt::gset(n::G__highest_in_place, rt::def(&SIG__highest_in_place, vec![], self::_highest_in_place));
    rt::gset(n::G__CONTINENT_COUNTS, rt::k(K + 103).clone());
    rt::gset(n::G__continent_count, rt::def(&SIG__continent_count, vec![], self::_continent_count));
    rt::gset(n::G__PLACES, rt::k(K + 104).clone());
    rt::gset(n::G__REGION_COUNTRY, rt::k(K + 105).clone());
    rt::gset(n::G__BRITAIN, rt::k(K + 106).clone());
    rt::gset(n::G__CROSSING_WORD, rt::pattern(rt::k(K + 107), &V::Int(0))?);
    rt::gset(n::G__DIRECTION, rt::pattern(rt::k(K + 108), &V::Int(0))?);
    rt::gset(n::G__EVERYDAY_PLACE, rt::k(K + 109).clone());
    rt::gset(n::G__NOT_A_PLACE, rt::k(K + 110).clone());
    rt::gset(n::G__ARTICLE, rt::pattern(rt::k(K + 111), &V::Int(0))?);
    rt::gset(n::G__bare_place, rt::def(&SIG__bare_place, vec![], self::_bare_place));
    rt::gset(n::G_directed_place, rt::def(&SIG_directed_place, vec![], self::directed_place));
    rt::gset(n::G__is_everyday, rt::def(&SIG__is_everyday, vec![], self::_is_everyday));
    rt::gset(n::G__is_a_place, rt::def(&SIG__is_a_place, vec![], self::_is_a_place));
    rt::gset(n::G_crosses_a_border, rt::def(&SIG_crosses_a_border, vec![], self::crosses_a_border));
    rt::gset(n::G__DESTINATION, rt::pattern(rt::k(K + 112), &V::Int(0))?);
    rt::gset(n::G_destination_place, rt::def(&SIG_destination_place, vec![], self::destination_place));
    rt::gset(n::G_carries_it_out_of_britain, rt::def(&SIG_carries_it_out_of_britain, vec![], self::carries_it_out_of_britain));
    rt::gset(n::G__ORDINAL, rt::pattern(rt::k(K + 113 /* \\b(?:second|third|fourth|fifth|2nd|3rd|4th|5th)\\b */), &V::Int(0))?);
    rt::gset(n::G__ORDINAL_POS, rt::k(K + 114).clone());
    rt::gset(n::G__POS_WORD, rt::k(K + 115).clone());
    rt::gset(n::G__ordinal_position, rt::def(&SIG__ordinal_position, vec![], self::_ordinal_position));
    rt::gset(n::G__has, rt::def(&SIG__has, vec![], self::_has));
    rt::gset(n::G__region_name, rt::def(&SIG__region_name, vec![], self::_region_name));
    rt::gset(n::G__region_row, rt::def(&SIG__region_row, vec![V::Undef, V::None], self::_region_row));
    rt::gset(n::G_country_extreme, rt::def(&SIG_country_extreme, vec![], self::country_extreme));
    rt::gset(n::G__CONTINENT_WORDS, rt::k(K + 116).clone());
    rt::gset(n::G__RECORD_BIGGEST, rt::k(K + 117).clone());
    rt::gset(n::G__RECORD_SMALLEST, rt::k(K + 118).clone());
    rt::gset(n::G__RECORD_POPULOUS, rt::k(K + 119).clone());
    rt::gset(n::G__LEAST, rt::k(K + 120).clone());
    rt::gset(n::G__LIST_COUNT, rt::k(K + 121 /* \\b(?:two|three|four|five|six|seven|eight|nine|ten|\\d+)\\b */).clone());
    rt::gset(n::G__RECORD_LIST, rt::pattern(&rt::add(&rt::add(rt::k(K + 122 /* \\b(?:list|top|rank|ranking)\\b| */), &rt::g_checked(n::G__LIST_COUNT, "_LIST_COUNT")?)?, rt::k(K + 123))?, &V::Int(0))?);
    rt::gset(n::G__continent_record, rt::def(&SIG__continent_record, vec![], self::_continent_record));
    rt::gset(n::G__REGION_EXTREME, rt::k(K + 124).clone());
    rt::gset(n::G__REGION_EXTREME_WORDS, rt::b(B::tuple, &[rt::g_checked(n::G__REGION_EXTREME, "_REGION_EXTREME")?], &[])?);
    rt::gset(n::G_region_extreme, rt::def(&SIG_region_extreme, vec![], self::region_extreme));
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_COUNTRIES, rt::k(K + 125).clone());
    Ok(())
}

fn init_2() -> R<()> {
    rt::gset(n::G__NOT_A_COUNTRY, rt::k(K + 126).clone());
    rt::gset(n::G__COUNTRY_ALIASES, rt::k(K + 127).clone());
    rt::gset(n::G__COUNTRY_PHRASES, rt::b(B::sorted, &[rt::bit_or(&rt::b(B::set, &[rt::g_checked(n::G_COUNTRIES, "COUNTRIES")?], &[])?, &rt::b(B::set, &[rt::g_checked(n::G__COUNTRY_ALIASES, "_COUNTRY_ALIASES")?], &[])?)?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?);
    rt::gset(n::G__COUNTRY_WORDS, rt::add(&rt::b(B::tuple, &[rt::g_checked(n::G_COUNTRIES, "COUNTRIES")?], &[])?, &rt::b(B::tuple, &[rt::g_checked(n::G__COUNTRY_ALIASES, "_COUNTRY_ALIASES")?], &[])?)?);
    rt::gset(n::G_TAKES_THE, rt::k(K + 128).clone());
    rt::gset(n::G__display_country, rt::def(&SIG__display_country, vec![], self::_display_country));
    rt::gset(n::G__the_country, rt::def(&SIG__the_country, vec![], self::_the_country));
    rt::gset(n::G__asked, rt::def(&SIG__asked, vec![], self::_asked));
    rt::gset(n::G__sentence, rt::def(&SIG__sentence, vec![], self::_sentence));
    rt::gset(n::G__countries_said, rt::def(&SIG__countries_said, vec![], self::_countries_said));
    rt::gset(n::G__join_names, rt::def(&SIG__join_names, vec![], self::_join_names));
    rt::gset(n::G__CONTINENTS, rt::k(K + 129).clone());
    rt::gset(n::G__CONTINENT_NOTES, rt::k(K + 130).clone());
    rt::gset(n::G__CONTINENT_NOTES_BY_COUNTRY, rt::k(K + 131).clone());
    rt::gset(n::G__continent_said, rt::def(&SIG__continent_said, vec![], self::_continent_said));
    rt::gset(n::G__borders, rt::def(&SIG__borders, vec![], self::_borders));
    rt::gset(n::G__continent, rt::def(&SIG__continent, vec![], self::_continent));
    rt::gset(n::G__continent_countries, rt::def(&SIG__continent_countries, vec![], self::_continent_countries));
    rt::gset(n::G_EU_MEMBERS, rt::k(K + 132).clone());
    rt::gset(n::G__NOT_IN_EU, rt::k(K + 133).clone());
    rt::gset(n::G__in_eu, rt::def(&SIG__in_eu, vec![], self::_in_eu));
    rt::gset(n::G__COMPARES_NATIONS, rt::k(K + 134).clone());
    rt::gset(n::G__the_nations_explained, rt::def(&SIG__the_nations_explained, vec![], self::_the_nations_explained));
    rt::gset(n::G__NATION_NAMED, rt::pattern(rt::k(K + 135), &V::Int(0))?);
    rt::gset(n::G__NATION_SAID, rt::k(K + 136).clone());
    rt::gset(n::G__THE_FOUR, rt::k(K + 137).clone());
    rt::gset(n::G__the_pair_a_part_of_names, rt::def(&SIG__the_pair_a_part_of_names, vec![], self::_the_pair_a_part_of_names));
    rt::gset(n::G__uk_part, rt::def(&SIG__uk_part, vec![], self::_uk_part));
    rt::gset(n::G__RIVER_NAMES, rt::k(K + 138).clone());
    rt::gset(n::G__RIVER_LENGTHS, rt::k(K + 139).clone());
    rt::gset(n::G__RIVER_NAME_NEEDS_RIVER, rt::b(B::frozenset, &[rt::k(K + 140).clone()], &[])?);
    rt::gset(n::G__RIVER_LENGTH_ASK, rt::pattern(rt::k(K + 141), &V::Int(0))?);
    rt::gset(n::G__river_length, rt::def(&SIG__river_length, vec![], self::_river_length));
    Ok(())
}

fn init_3() -> R<()> {
    rt::gset(n::G_ENTRIES, V::list({ let mut i115: Vec<V> = Vec::new();
i115.push(crate::knowledge::lookup::entry(&[rt::k(K + 142 /* continent-record */).clone(), V::tuple(vec![rt::add(&rt::add(&rt::add(&rt::g_checked(n::G__RECORD_BIGGEST, "_RECORD_BIGGEST")?, &rt::g_checked(n::G__RECORD_SMALLEST, "_RECORD_SMALLEST")?)?, &rt::g_checked(n::G__RECORD_POPULOUS, "_RECORD_POPULOUS")?)?, &rt::g_checked(n::G__LEAST, "_LEAST")?)?, rt::k(K + 143).clone()]), rt::g(n::G__continent_record), rt::k(K + 144).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i115.push(crate::knowledge::lookup::entry(&[rt::k(K + 145 /* countries-count */).clone(), rt::k(K + 146).clone(), self::_world(&[rt::k(K + 147).clone()])?, rt::k(K + 148).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i115.push(crate::knowledge::lookup::entry(&[rt::k(K + 149 /* countries-healthcare */).clone(), rt::k(K + 150).clone(), rt::k(K + 151).clone(), rt::add(&rt::g_checked(n::G__REGIONS, "_REGIONS")?, rt::k(K + 152))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i115.push(crate::knowledge::lookup::entry(&[rt::k(K + 153 /* continent-count */).clone(), rt::k(K + 154).clone(), rt::g(n::G__continent_count), rt::k(K + 155).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i115.push(crate::knowledge::lookup::entry(&[rt::k(K + 156 /* uk-countries */).clone(), rt::k(K + 157).clone(), rt::k(K + 158).clone(), rt::k(K + 159).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i115.push(crate::knowledge::lookup::entry(&[rt::k(K + 160 /* us-states */).clone(), rt::k(K + 161).clone(), rt::k(K + 162).clone(), rt::k(K + 163).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i115.push(crate::knowledge::lookup::entry(&[rt::k(K + 164 /* named-peak */).clone(), V::tuple(vec![rt::b(B::tuple, &[rt::g_checked(n::G_PEAKS, "PEAKS")?], &[])?, rt::k(K + 165).clone()]), rt::g(n::G__peak), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i115.push(crate::knowledge::lookup::entry(&[rt::k(K + 166 /* highest-in-place */).clone(), rt::k(K + 167).clone(), rt::g(n::G__highest_in_place), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i115.push(crate::knowledge::lookup::entry(&[rt::k(K + 168 /* highest-mountain */).clone(), rt::k(K + 169).clone(), self::region_extreme(&[rt::k(K + 170 /* mountain */).clone(), rt::k(K + 171).clone()])?, rt::add(&rt::add(rt::k(K + 172), &rt::b(B::tuple, &[rt::g_checked(n::G_PEAKS, "PEAKS")?], &[])?)?, &rt::b(B::tuple, &[rt::g_checked(n::G_HIGHEST_IN, "HIGHEST_IN")?], &[])?)?, V::Int(0), rt::k(K + 173).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i115.push(crate::knowledge::lookup::entry(&[rt::k(K + 174 /* oceans-count */).clone(), rt::k(K + 175).clone(), self::_world(&[rt::k(K + 176).clone()])?, rt::k(K + 177).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i115.push(crate::knowledge::lookup::entry(&[rt::k(K + 178 /* ocean-depth */).clone(), rt::k(K + 179).clone(), self::_world(&[rt::k(K + 180).clone()])?, rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i115.push(crate::knowledge::lookup::entry(&[rt::k(K + 181 /* continents-count */).clone(), rt::k(K + 182).clone(), self::_world(&[rt::k(K + 183).clone()])?, rt::k(K + 184).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i115.push(crate::knowledge::lookup::entry(&[rt::k(K + 185 /* world-population */).clone(), rt::k(K + 186).clone(), self::_world(&[rt::k(K + 187).clone()])?, rt::k(K + 188).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i115.push(crate::knowledge::lookup::entry(&[rt::k(K + 189 /* largest-desert */).clone(), rt::k(K + 190).clone(), self::region_extreme(&[rt::k(K + 191 /* desert */).clone(), rt::k(K + 192).clone()])?, rt::k(K + 193).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i115.push(crate::knowledge::lookup::entry(&[rt::k(K + 194 /* largest-island */).clone(), rt::k(K + 195).clone(), self::_world(&[rt::k(K + 196).clone()])?, rt::k(K + 197).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i115.push(crate::knowledge::lookup::entry(&[rt::k(K + 198 /* smallest-country */).clone(), rt::k(K + 199).clone(), self::country_extreme(&[rt::k(K + 14 /* small */).clone(), rt::k(K + 200).clone()])?, rt::k(K + 201).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i115.push(crate::knowledge::lookup::entry(&[rt::k(K + 202 /* largest-continent */).clone(), rt::k(K + 203).clone(), self::_world(&[rt::k(K + 204).clone()])?, rt::k(K + 205).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i115.push(crate::knowledge::lookup::entry(&[rt::k(K + 206 /* smallest-continent */).clone(), rt::k(K + 207).clone(), self::_world(&[rt::k(K + 208).clone()])?, rt::k(K + 209).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i115.push(crate::knowledge::lookup::entry(&[rt::k(K + 210 /* highest-waterfall */).clone(), rt::k(K + 211).clone(), self::_world(&[rt::k(K + 212).clone()])?, rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i115.push(crate::knowledge::lookup::entry(&[rt::k(K + 213 /* largest-lake */).clone(), rt::k(K + 214).clone(), self::region_extreme(&[rt::k(K + 215 /* lake */).clone(), rt::k(K + 216).clone()])?, rt::k(K + 217).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i115.push(crate::knowledge::lookup::entry(&[rt::k(K + 218 /* deepest-lake */).clone(), rt::k(K + 219).clone(), self::region_extreme(&[rt::k(K + 220 /* deep lake */).clone(), rt::k(K + 221).clone()])?, rt::k(K + 222).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i115.push(crate::knowledge::lookup::entry(&[rt::k(K + 223 /* longest-mountain-range */).clone(), rt::k(K + 224).clone(), self::_world(&[rt::k(K + 225).clone()])?, rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i115.push(crate::knowledge::lookup::entry(&[rt::k(K + 226 /* hottest-place */).clone(), rt::k(K + 227).clone(), self::_world(&[rt::k(K + 228).clone()])?, rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 229).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i115.push(crate::knowledge::lookup::entry(&[rt::k(K + 230 /* coldest-place */).clone(), rt::k(K + 231).clone(), self::_world(&[rt::k(K + 232).clone()])?, rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 229).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i115.push(crate::knowledge::lookup::entry(&[rt::k(K + 233 /* country-borders */).clone(), V::tuple(vec![rt::g_checked(n::G__COUNTRY_WORDS, "_COUNTRY_WORDS")?, rt::k(K + 234).clone()]), rt::g(n::G__borders), rt::k(K + 235).clone(), V::Int(0), rt::k(K + 236).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i115.push(crate::knowledge::lookup::entry(&[rt::k(K + 237 /* country-continent */).clone(), V::tuple(vec![rt::g_checked(n::G__COUNTRY_WORDS, "_COUNTRY_WORDS")?, rt::k(K + 238).clone()]), rt::g(n::G__continent), rt::k(K + 239).clone(), V::Int(0), rt::k(K + 240).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i115.push(crate::knowledge::lookup::entry(&[rt::k(K + 241 /* eu-membership */).clone(), V::tuple(vec![rt::add(&rt::g_checked(n::G__COUNTRY_WORDS, "_COUNTRY_WORDS")?, rt::k(K + 242))?, rt::k(K + 243).clone()]), rt::g(n::G__in_eu), rt::k(K + 244).clone(), V::Int(0), rt::k(K + 242).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i115.push(crate::knowledge::lookup::entry(&[rt::k(K + 245 /* continent-countries */).clone(), rt::k(K + 246).clone(), rt::g(n::G__continent_countries), rt::k(K + 247).clone(), V::Int(0), rt::k(K + 248).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i115.push(crate::knowledge::lookup::entry(&[rt::k(K + 249 /* most-people-country */).clone(), rt::k(K + 250).clone(), self::_world(&[rt::k(K + 251).clone()])?, rt::k(K + 252).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i115.push(crate::knowledge::lookup::entry(&[rt::k(K + 253 /* river-length */).clone(), V::tuple(vec![rt::add(&rt::g_checked(n::G__RIVER_NAMES, "_RIVER_NAMES")?, rt::k(K + 254))?, rt::k(K + 255).clone()]), rt::g(n::G__river_length), rt::k(K + 256).clone(), V::Int(0), rt::k(K + 257).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i115.push(crate::knowledge::lookup::entry(&[rt::k(K + 258 /* australia-both */).clone(), rt::k(K + 259).clone(), rt::k(K + 260).clone(), rt::k(K + 261).clone(), V::Int(0), rt::k(K + 262).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i115.push(crate::knowledge::lookup::entry(&[rt::k(K + 263 /* euro-countries */).clone(), rt::k(K + 264).clone(), rt::k(K + 265).clone(), rt::k(K + 266).clone(), V::Int(0), rt::k(K + 267).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i115.push(crate::knowledge::lookup::entry(&[rt::k(K + 268 /* uk-parts */).clone(), rt::k(K + 269).clone(), rt::g(n::G__uk_part), rt::k(K + 270).clone(), V::Int(0), rt::k(K + 271).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?); i115 }));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    init_1()?;
    init_2()?;
    init_3()?;
    Ok(())
}
