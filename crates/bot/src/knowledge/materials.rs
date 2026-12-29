//! Generated from `bot/knowledge/materials.py` by tools/py2rs.py.
//!
//! How much of a thing to buy: gravel, topsoil, compost, sand, turf, paving slabs, underlay,
//! grout and tile adhesive.
//!
//! These are arithmetic questions, not advice questions. "How much gravel do i need for my drive",
//! "how many paving slabs for a patio", "how much topsoil do i need", "how much underlay for a 12
//! square metre room", "how much grout do i need for a 12 square metre floor" and "how much tile
//! adhesive do i need" were each a shrug, a search hedge, the definition of area or the method for
//! laying tiles, and never a number. The rate per square metre is the fact; the line's own figures
//! are the arithmetic, so one row per material answers every size of drive, bed, floor and pit.
//!
//! The rates are the ones the trade works to: loose material at the depth it is usually laid, a bulk
//! bag or a tonne turned into square metres, underlay in 15 square metre rolls and grout and
//! adhesive by the bag, and a tenth more than the sums say because a bag never spreads as far as the
//! label claims. Underlay, grout and adhesive are here rather than in home.py, which holds the paint
//! and wallpaper quantities and is past the publisher's one-megabyte limit.
//!
//! The second turn of a conversation that measured the floor names no size at all - "the room is 4m
//! by 3m how much carpet" then "and how much underlay" - so the bag rows read the figure from the
//! turns before when the line has none.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 217;
const K: u32 = 35881;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 18359;
    pub const G_a_sanding_job: u32 = 18360;
    pub const G_entry: u32 = 18361;
    pub const G_ANSWERS: u32 = 18362;
    pub const G__NUM: u32 = 18363;
    pub const G__PAIR: u32 = 18364;
    pub const G__SQUARE: u32 = 18365;
    pub const G__FEET: u32 = 18366;
    pub const G__UNIT: u32 = 18367;
    pub const G__DEPTH: u32 = 18368;
    pub const G__LOOSE: u32 = 18369;
    pub const G__SLAB: u32 = 18370;
    pub const G__area: u32 = 18371;
    pub const G__depth_mm: u32 = 18372;
    pub const G__BAG_WORD: u32 = 18373;
    pub const G__sizes: u32 = 18374;
    pub const G__A_NUMBER: u32 = 18375;
    pub const G__A_FRACTION: u32 = 18376;
    pub const G__a_bag_count: u32 = 18377;
    pub const G__count: u32 = 18378;
    pub const G__loose_reply: u32 = 18379;
    pub const G__slabs_reply: u32 = 18380;
    pub const G__turf_reply: u32 = 18381;
    pub const G__ASKS_MATERIAL: u32 = 18382;
    pub const G__ASKS_MATERIAL_AVOID: u32 = 18383;
    pub const G__MATERIAL_AVOID: u32 = 18384;
    pub const G__A_PERSONS_WEIGHT: u32 = 18385;
    pub const G__A_MATERIAL_WEIGHT: u32 = 18386;
    pub const G__BULK_WEIGHT: u32 = 18387;
    pub const G__bulk_bag_weight: u32 = 18388;
    pub const G__not_a_persons_weight: u32 = 18389;
    pub const G__not_a_sanding_job: u32 = 18390;
    pub const G_ENTRIES: u32 = 18391;
    pub const G__LAST_TURNS: u32 = 18392;
    pub const G__asked_area: u32 = 18393;
    pub const G__rolls: u32 = 18394;
    pub const G__underlay_reply: u32 = 18395;
    pub const G__grout_reply: u32 = 18396;
    pub const G__adhesive_reply: u32 = 18397;
    pub const G__BAG_AVOID: u32 = 18398;
    pub const G__FLOOR_NAMES: u32 = 18399;
    pub const G__LENGTH_NAMES: u32 = 18400;
    pub const G__FLOOR_AVOID: u32 = 18401;
    pub const G__floor_reply: u32 = 18402;
    pub const G__CONCRETE_NAMES: u32 = 18403;
    pub const G__CONCRETE_ASKS: u32 = 18404;
    pub const G__KIND_ASKS: u32 = 18405;
    pub const G__CONCRETE_JOBS: u32 = 18406;
    pub const G__CONCRETE_AVOID: u32 = 18407;
    pub const G__CONCRETE_SURE: u32 = 18408;
    pub const G__CONCRETE_JOB: u32 = 18409;
    pub const G__concrete_is_what_is_asked: u32 = 18410;
    pub const G__concrete_reply: u32 = 18411;
}


/// The area in square metres the line asks about, or None when it names no size.
pub fn _area(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_pair = V::Undef;
    let mut v_one = V::Undef;
    let mut v_two = V::Undef;
    let mut v_area = V::Undef;
    let mut v_square = V::Undef;
    v_pair = rt::method(&rt::g(n::G__PAIR), "search", &[v_text.clone()], &[])?;
    if (rt::truthy(&v_pair) && rt::truthy(&rt::method(&rt::g(n::G__UNIT), "search", &[rt::method(&v_pair, "group", &[V::Int(0)], &[])?], &[])?)) {
        let p1_0 = rt::b(B::float, &[rt::method(&v_pair, "group", &[V::Int(1)], &[])?], &[])?;
        let p1_1 = rt::b(B::float, &[rt::method(&v_pair, "group", &[V::Int(2)], &[])?], &[])?;
        v_one = p1_0;
        v_two = p1_1;
        if rt::truthy(&rt::method(&rt::g(n::G__FEET), "search", &[rt::method(&v_pair, "group", &[V::Int(0)], &[])?], &[])?) {
            let p2_0 = rt::mul(&v_one, &V::Float(0.3048))?;
            let p2_1 = rt::mul(&v_two, &V::Float(0.3048))?;
            v_one = p2_0;
            v_two = p2_1;
        }
        v_area = rt::mul(&v_one, &v_two)?;
        if { let c3_0 = V::Float(0.2); let c3_1 = v_area.clone(); rt::le(&c3_0, &c3_1)? && { let c3_2 = V::Int(20000); rt::le(&c3_1, &c3_2)? } } {
            return Ok(rt::b(B::round, &[v_area.clone(), V::Int(1)], &[])?);
        }
    }
    v_square = rt::method(&rt::g(n::G__SQUARE), "search", &[v_text.clone()], &[])?;
    if rt::truthy(&v_square) {
        v_area = rt::b(B::float, &[rt::method(&v_square, "group", &[V::Int(1)], &[])?], &[])?;
        if rt::truthy(&rt::method(&rt::g(n::G__FEET), "search", &[rt::method(&v_square, "group", &[V::Int(0)], &[])?], &[])?) {
            v_area = rt::mul(&v_area, &V::Float(0.0929))?;
        }
        if { let c4_0 = V::Float(0.2); let c4_1 = v_area.clone(); rt::le(&c4_0, &c4_1)? && { let c4_2 = V::Int(20000); rt::le(&c4_1, &c4_2)? } } {
            return Ok(rt::b(B::round, &[v_area.clone(), V::Int(1)], &[])?);
        }
    }
    return Ok(V::None);
}
static SIG__area: rt::Sig = rt::Sig { name: "_area", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The depth in the line in millimetres, or the material's usual depth.
pub fn _depth_mm(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_default = a[1].clone();
    let mut v_found = V::Undef;
    let mut v_amount = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_depth = V::Undef;
    v_found = rt::method(&rt::g(n::G__DEPTH), "search", &[v_text.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(v_default.clone());
    }
    let p5_0 = rt::b(B::float, &[rt::method(&v_found, "group", &[V::Int(1)], &[])?], &[])?;
    let p5_1 = rt::method(&v_found, "group", &[V::Int(2)], &[])?;
    v_amount = p5_0;
    v_unit = p5_1;
    if rt::truthy(&rt::method(&v_unit, "startswith", &[rt::k(K + 0 /* mm */).clone()], &[])?) {
        v_depth = v_amount.clone();
    } else {
        if rt::truthy(&rt::method(&v_unit, "startswith", &[rt::k(K + 1 /* cm */).clone()], &[])?) {
            v_depth = rt::mul(&v_amount, &V::Int(10))?;
        } else {
            v_depth = rt::mul(&v_amount, &V::Int(25))?;
        }
    }
    if { let c6_0 = V::Int(10); let c6_1 = v_depth.clone(); rt::le(&c6_0, &c6_1)? && { let c6_2 = V::Int(400); rt::le(&c6_1, &c6_2)? } } {
        return Ok(v_depth.clone());
    }
    return Ok(v_default.clone());
}
static SIG__depth_mm: rt::Sig = rt::Sig { name: "_depth_mm", params: &["text", "default"], positional: 2, vararg: false, kwarg: false };

/// A number of square metres as a person writes it: 12, not 12.0.
pub fn _sizes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    if rt::lt(&rt::b(B::abs, &[rt::sub(&v_value, &rt::b(B::round, &[v_value.clone()], &[])?)?], &[])?, &V::Float(0.05))? {
        return Ok(rt::rem(rt::k(K + 2 /* %d */), &rt::b(B::round, &[v_value.clone()], &[])?)?);
    }
    return Ok(rt::method(&rt::method(&rt::rem(rt::k(K + 3 /* %.1f */), &v_value)?, "rstrip", &[rt::k(K + 4 /* 0 */).clone()], &[])?, "rstrip", &[rt::k(K + 5 /* . */).clone()], &[])?);
}
static SIG__sizes: rt::Sig = rt::Sig { name: "_sizes", params: &["value"], positional: 1, vararg: false, kwarg: false };

/// How many bags to buy, said the way a person would: "about half a bulk bag".
///
/// A count was said as a decimal, so a small job was told "4.5 square metres at 50mm needs
/// about 0.5 bulk bags of gravel" - a bag you cannot buy, and a half with an s on it. The
/// quarters are the ones people say: a quarter, half, three quarters, and one and a half.
pub fn _a_bag_count(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_bags = a[0].clone();
    let mut v_word = a[1].clone();
    let mut v_quarters = V::Undef;
    let mut v_whole = V::Undef;
    let mut v_part = V::Undef;
    v_quarters = rt::div(&rt::b(B::round, &[rt::mul(&v_bags, &V::Int(4))?], &[])?, &V::Float(4.0))?;
    v_whole = rt::b(B::int, &[v_quarters.clone()], &[])?;
    v_part = rt::b(B::round, &[rt::sub(&v_quarters, &v_whole)?, V::Int(2)], &[])?;
    if rt::lt(&v_quarters, &V::Float(0.25))? {
        return Ok(rt::rem(rt::k(K + 6 /* about a tenth of a %s */), &v_word)?);
    }
    if rt::lt(&v_quarters, &V::Int(1))? {
        if rt::eq(&v_part, &V::Float(0.25)) {
            return Ok(rt::rem(rt::k(K + 7 /* about a quarter of a %s */), &v_word)?);
        }
        if rt::eq(&v_part, &V::Float(0.75)) {
            return Ok(rt::rem(rt::k(K + 8 /* about three quarters of a %s */), &v_word)?);
        }
        return Ok(rt::rem(rt::k(K + 9 /* about half a %s */), &v_word)?);
    }
    if rt::ge(&v_quarters, &V::Float(9.5))? {
        return Ok(rt::rem(rt::k(K + 10 /* about %d %ss */), &V::tuple(vec![if rt::lt(&v_bags, &V::Int(20))? { rt::b(B::round, &[v_bags.clone()], &[])? } else { rt::b(B::round, &[v_bags.clone(), V::Int(-1)], &[])? }, v_word.clone()]))?);
    }
    if rt::eq(&v_part, &V::Float(0.75)) {
        let p7_0 = rt::add(&v_whole, &V::Int(1))?;
        let p7_1 = V::Int(0);
        v_whole = p7_0;
        v_part = p7_1;
        if rt::eq(&v_whole, &V::Int(1)) {
            return Ok(rt::rem(rt::k(K + 11 /* about one %s */), &v_word)?);
        }
        return Ok(rt::rem(rt::k(K + 12 /* about %s %ss */), &V::tuple(vec![rt::index(&rt::g(n::G__A_NUMBER), &v_whole)?, v_word.clone()]))?);
    }
    if rt::truthy(&v_part) {
        return Ok(rt::rem(rt::k(K + 13 /* about %s and %s %ss */), &V::tuple(vec![rt::index(&rt::g(n::G__A_NUMBER), &v_whole)?, rt::index(&rt::g(n::G__A_FRACTION), &v_part)?, v_word.clone()]))?);
    }
    if rt::eq(&v_whole, &V::Int(1)) {
        return Ok(rt::rem(rt::k(K + 11 /* about one %s */), &v_word)?);
    }
    return Ok(rt::rem(rt::k(K + 12 /* about %s %ss */), &V::tuple(vec![rt::index(&rt::g(n::G__A_NUMBER), &v_whole)?, v_word.clone()]))?);
}
static SIG__a_bag_count: rt::Sig = rt::Sig { name: "_a_bag_count", params: &["bags", "word"], positional: 2, vararg: false, kwarg: false };

/// How a person would say a number of things: "about two and a half", not "2.5".
pub fn _count(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_halves = V::Undef;
    let mut v_word = V::Undef;
    if rt::ge(&v_value, &V::Int(20))? {
        return Ok(rt::rem(rt::k(K + 14 /* about %d */), &rt::b(B::round, &[v_value.clone(), V::Int(-1)], &[])?)?);
    }
    if rt::ge(&v_value, &V::Int(4))? {
        return Ok(rt::rem(rt::k(K + 14 /* about %d */), &rt::b(B::round, &[v_value.clone()], &[])?)?);
    }
    v_halves = rt::div(&rt::b(B::round, &[rt::mul(&v_value, &V::Int(2))?], &[])?, &V::Int(2))?;
    if rt::eq(&v_halves, &rt::b(B::int, &[v_halves.clone()], &[])?) {
        v_word = rt::get(&rt::g(n::G__A_NUMBER), &rt::b(B::int, &[v_halves.clone()], &[])?)?;
        if rt::truthy(&v_word) {
            return Ok(rt::rem(rt::k(K + 15 /* about %s */), &v_word)?);
        }
    }
    return Ok(rt::rem(rt::k(K + 15 /* about %s */), &rt::method(&rt::method(&rt::rem(rt::k(K + 3 /* %.1f */), &v_halves)?, "rstrip", &[rt::k(K + 4 /* 0 */).clone()], &[])?, "rstrip", &[rt::k(K + 5 /* . */).clone()], &[])?)?);
}
static SIG__count: rt::Sig = rt::Sig { name: "_count", params: &["value"], positional: 1, vararg: false, kwarg: false };

/// The bags one loose material needs at the depth the line asks for.
pub fn _loose_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_name = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_names = V::Undef;
    let mut v_depth = V::Undef;
    let mut v_covers = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_extra = V::Undef;
    let mut v_row = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_name_word = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_area = V::Undef;
    let mut v_per_bag = V::Undef;
    let mut v_bags = V::Undef;
    let mut v_word = V::Undef;
    v_text = rt::add(&rt::add(rt::k(K + 16 /*   */), &{ let o8 = rt::get(&v_understood, rt::k(K + 18 /* clean */))?; if rt::truthy(&o8) { o8 } else { rt::k(K + 17 /*  */).clone() } })?, rt::k(K + 16 /*   */))?;
    let w9 = rt::index(&rt::g(n::G__LOOSE), &V::Int(0))?;
    let u9 = rt::unpack(&w9, 5)?;
    v_names = u9[0].clone();
    v_depth = u9[1].clone();
    v_covers = u9[2].clone();
    v_lead = u9[3].clone();
    v_extra = u9[4].clone();
    'l11: for x10 in rt::iter(&rt::g(n::G__LOOSE))? {
        v_row = x10;
        if rt::contains(&rt::index(&v_row, &V::Int(0))?, &v_name)? {
            let w12 = v_row.clone();
            let u12 = rt::unpack(&w12, 5)?;
            v_names = u12[0].clone();
            v_depth = u12[1].clone();
            v_covers = u12[2].clone();
            v_lead = u12[3].clone();
            v_extra = u12[4].clone();
            break 'l11;
        }
    }
    v_thing = rt::index(&v_names, &V::Int(0))?;
    'l14: for x13 in rt::iter(&rt::b(B::sorted, &[v_names.clone()], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
        v_name_word = x13;
        if rt::contains(&v_text, &v_name_word)? {
            v_thing = v_name_word.clone();
            break 'l14;
        }
    }
    if (rt::eq_str(&v_thing, "sand") && (rt::contains(&v_text, rt::k(K + 20 /* sandpit */))? || rt::contains(&v_text, rt::k(K + 21 /* sand pit */))? || rt::contains(&v_text, rt::k(K + 22 /* play sand */))?)) {
        v_thing = rt::k(K + 22 /* play sand */).clone();
        v_lead = rt::k(K + 23).clone();
    }
    v_lead = rt::method(&v_lead, "format", &[], &[("thing", v_thing.clone())])?;
    v_asked = self::_depth_mm(&[v_text.clone(), v_depth.clone()])?;
    v_area = self::_area(&[v_text.clone()])?;
    v_per_bag = rt::mul(&v_covers, &rt::div(&v_depth, &rt::b(B::float, &[v_asked.clone()], &[])?)?)?;
    if rt::truthy(&v_area) {
        v_bags = rt::div(&v_area, &v_per_bag)?;
        v_word = rt::method(&rt::g(n::G__BAG_WORD), "get", &[v_thing.clone(), rt::k(K + 24 /* bulk bag */).clone()], &[])?;
        return Ok(rt::rem(rt::k(K + 25), &V::tuple(vec![self::_sizes(&[v_area.clone()])?, v_asked.clone(), self::_a_bag_count(&[v_bags.clone(), v_word.clone()])?, v_thing.clone(), v_lead.clone(), v_extra.clone()]))?);
    }
    return Ok(rt::rem(rt::k(K + 26), &V::tuple(vec![v_lead.clone(), v_extra.clone()]))?);
}
static SIG__loose_reply: rt::Sig = rt::Sig { name: "_loose_reply", params: &["name", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _slabs_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_area = V::Undef;
    let mut v_per_square = V::Undef;
    let mut v_size = V::Undef;
    let mut v_one = V::Undef;
    let mut v_two = V::Undef;
    let mut v_side = V::Undef;
    v_text = rt::add(&rt::add(rt::k(K + 16 /*   */), &{ let o15 = rt::get(&v_understood, rt::k(K + 18 /* clean */))?; if rt::truthy(&o15) { o15 } else { rt::k(K + 17 /*  */).clone() } })?, rt::k(K + 16 /*   */))?;
    v_area = self::_area(&[v_text.clone()])?;
    v_per_square = V::Float(4.0);
    v_size = rt::b(B::re_search, &[rt::add(&rt::add(&rt::add(&rt::g(n::G__NUM), rt::k(K + 27 /* \\s*(?:mm)?\\s*(?:x|by)\\s* */))?, &rt::g(n::G__NUM))?, rt::k(K + 28 /* \\s*(?:mm|cm)? */))?, v_text.clone()], &[])?;
    if rt::truthy(&v_size) {
        let p16_0 = rt::b(B::float, &[rt::method(&v_size, "group", &[V::Int(1)], &[])?], &[])?;
        let p16_1 = rt::b(B::float, &[rt::method(&v_size, "group", &[V::Int(2)], &[])?], &[])?;
        v_one = p16_0;
        v_two = p16_1;
        if rt::lt(&v_one, &V::Int(20))? {
            let mut y17 = v_one.clone();
            let z17 = V::Int(1000);
            y17 = rt::mul(&y17, &z17)?;
            v_one = y17;
        }
        if rt::lt(&v_two, &V::Int(20))? {
            let mut y18 = v_two.clone();
            let z18 = V::Int(1000);
            y18 = rt::mul(&y18, &z18)?;
            v_two = y18;
        }
        if ({ let c19_0 = V::Int(200); let c19_1 = v_one.clone(); rt::le(&c19_0, &c19_1)? && { let c19_2 = V::Int(1200); rt::le(&c19_1, &c19_2)? } } && { let c20_0 = V::Int(200); let c20_1 = v_two.clone(); rt::le(&c20_0, &c20_1)? && { let c20_2 = V::Int(1200); rt::le(&c20_1, &c20_2)? } }) {
            v_per_square = rt::div(&V::Float(1000000.0), &rt::mul(&v_one, &v_two)?)?;
        }
    }
    v_side = rt::b(B::round, &[rt::div(&V::Int(1000), &rt::pow(&v_per_square, &V::Float(0.5))?)?], &[])?;
    if rt::truthy(&v_area) {
        return Ok(rt::rem(rt::k(K + 29), &V::tuple(vec![self::_sizes(&[v_area.clone()])?, self::_count(&[rt::mul(&rt::mul(&v_area, &v_per_square)?, &V::Float(1.1))?])?, v_side.clone(), v_per_square.clone(), rt::index(&rt::g(n::G__SLAB), &V::Int(1))?]))?);
    }
    return Ok(rt::rem(rt::k(K + 30), &rt::index(&rt::g(n::G__SLAB), &V::Int(1))?)?);
}
static SIG__slabs_reply: rt::Sig = rt::Sig { name: "_slabs_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _turf_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_area = V::Undef;
    v_text = rt::add(&rt::add(rt::k(K + 16 /*   */), &{ let o21 = rt::get(&v_understood, rt::k(K + 18 /* clean */))?; if rt::truthy(&o21) { o21 } else { rt::k(K + 17 /*  */).clone() } })?, rt::k(K + 16 /*   */))?;
    v_area = self::_area(&[v_text.clone()])?;
    if rt::truthy(&v_area) {
        return Ok(rt::rem(rt::k(K + 31), &V::tuple(vec![self::_sizes(&[v_area.clone()])?, self::_count(&[rt::mul(&v_area, &V::Float(1.05))?])?]))?);
    }
    return Ok(rt::k(K + 32).clone());
}
static SIG__turf_reply: rt::Sig = rt::Sig { name: "_turf_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// What one bulk bag weighs, by what is in it.
pub fn _bulk_bag_weight(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_what = V::Undef;
    let mut v_figures = V::Undef;
    let mut v_names = V::Undef;
    let mut v_line = V::Undef;
    let mut v_hit = V::Undef;
    v_text = rt::add(&rt::add(rt::k(K + 16 /*   */), &rt::str(&{ let o23 = rt::get(&v_understood, rt::k(K + 18 /* clean */))?; if rt::truthy(&o23) { o23 } else { { let o22 = rt::get(&v_understood, rt::k(K + 33 /* text */))?; if rt::truthy(&o22) { o22 } else { rt::k(K + 17 /*  */).clone() } } } }))?, rt::k(K + 16 /*   */))?;
    let p24_0 = rt::k(K + 34 /* gravel or sand */).clone();
    let p24_1 = rt::k(K + 35 /* about 850kg, which is about half a cubic metre */).clone();
    v_what = p24_0;
    v_figures = p24_1;
    'l26: for x25 in rt::iter(&rt::g(n::G__BULK_WEIGHT))? {
        let w27 = x25;
        let u27 = rt::unpack(&w27, 2)?;
        v_names = u27[0].clone();
        v_line = u27[1].clone();
        v_hit = 'n28: {         for x29 in rt::iter(&rt::b(B::sorted, &[v_names.clone()], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
        let v_n = x29;
        if !(rt::contains(&v_text, &rt::add(&rt::add(rt::k(K + 16 /*   */), &v_n)?, rt::k(K + 16 /*   */))?)? || rt::contains(&v_text, &rt::add(&rt::add(rt::k(K + 16 /*   */), &v_n)?, rt::k(K + 36 /* s  */))?)?) { continue; }
        break 'n28 v_n.clone();
        }
V::None };
        if rt::truthy(&v_hit) {
            let p30_0 = v_hit.clone();
            let p30_1 = v_line.clone();
            v_what = p30_0;
            v_figures = p30_1;
            break 'l26;
        }
    }
    return Ok(rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 37 /* A bulk bag of  */), &v_what)?, rt::k(K + 38 /*  is  */))?, &v_figures)?, rt::k(K + 39))?);
}
static SIG__bulk_bag_weight: rt::Sig = rt::Sig { name: "_bulk_bag_weight", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// False when the stone in the line is a weight rather than a bag of them.
pub fn _not_a_persons_weight(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::add(&rt::add(rt::k(K + 16 /*   */), &rt::str(&{ let o32 = rt::get(&v_understood, rt::k(K + 18 /* clean */))?; if rt::truthy(&o32) { o32 } else { { let o31 = rt::get(&v_understood, rt::k(K + 33 /* text */))?; if rt::truthy(&o31) { o31 } else { rt::k(K + 17 /*  */).clone() } } } }))?, rt::k(K + 16 /*   */))?;
    if rt::truthy(&rt::method(&rt::g(n::G__A_MATERIAL_WEIGHT), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__A_PERSONS_WEIGHT), "search", &[v_text.clone()], &[])?)));
}
static SIG__not_a_persons_weight: rt::Sig = rt::Sig { name: "_not_a_persons_weight", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Whether the line is about buying sand rather than sanding something down.
pub fn _not_a_sanding_job(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(V::Bool(!rt::truthy(&crate::knowledge::lookup::a_sanding_job(&[v_understood.clone()])?)));
}
static SIG__not_a_sanding_job: rt::Sig = rt::Sig { name: "_not_a_sanding_job", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The area this line is about: from the line, else from the last few turns.
///
/// A floor gets measured in one turn and bought for in the next - "the room is 4m by 3m how
/// much carpet" then "and how much underlay" - and the second line names no size at all, so the
/// figure from the turn before is the one being asked about.
pub fn _asked_area(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_area = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_key = V::Undef;
    v_area = self::_area(&[rt::add(&rt::add(rt::k(K + 16 /*   */), &rt::str(&{ let o34 = rt::get(&v_understood, rt::k(K + 18 /* clean */))?; if rt::truthy(&o34) { o34 } else { { let o33 = rt::get(&v_understood, rt::k(K + 33 /* text */))?; if rt::truthy(&o33) { o33 } else { rt::k(K + 17 /*  */).clone() } } } }))?, rt::k(K + 16 /*   */))?])?;
    if rt::truthy(&v_area) {
        return Ok(v_area.clone());
    }
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 40 /* turns */))? } else { V::None };
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(V::None);
    }
    'l36: for x35 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_turns, &rt::neg(&rt::g(n::G__LAST_TURNS))?, &V::None, &V::None)?], &[])?)? {
        v_turn = x35;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l36;
        }
        'l38: for x37 in rt::iter(rt::k(K + 41))? {
            v_key = x37;
            v_area = self::_area(&[rt::add(&rt::add(rt::k(K + 16 /*   */), &rt::str(&{ let o39 = rt::get(&v_turn, &v_key)?; if rt::truthy(&o39) { o39 } else { rt::k(K + 17 /*  */).clone() } }))?, rt::k(K + 16 /*   */))?])?;
            if rt::truthy(&v_area) {
                return Ok(v_area.clone());
            }
        }
    }
    return Ok(V::None);
}
static SIG__asked_area: rt::Sig = rt::Sig { name: "_asked_area", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// How many rolls or bags of `covers` square metres each an area of `area` needs.
pub fn _rolls(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_area = a[0].clone();
    let mut v_covers = a[1].clone();
    let mut v_spare = a[2].clone();
    return Ok(rt::b(B::max, &[V::Int(1), rt::b(B::int, &[rt::neg(&rt::floor_div(&rt::neg(&rt::mul(&v_area, &v_spare)?)?, &v_covers)?)?], &[])?], &[])?);
}
static SIG__rolls: rt::Sig = rt::Sig { name: "_rolls", params: &["area", "covers", "spare"], positional: 3, vararg: false, kwarg: false };

pub fn _underlay_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_area = V::Undef;
    let mut v_how = V::Undef;
    let mut v_rolls = V::Undef;
    v_area = self::_asked_area(&[v_memory.clone(), v_understood.clone()])?;
    v_how = rt::k(K + 42).clone();
    if rt::truthy(&v_area) {
        v_rolls = self::_rolls(&[v_area.clone(), V::Int(15), V::Float(1.1)])?;
        return Ok(rt::rem(rt::k(K + 43), &V::tuple(vec![self::_sizes(&[v_area.clone()])?, self::_count(&[v_rolls.clone()])?, if rt::eq(&v_rolls, &V::Int(1)) { rt::k(K + 17 /*  */).clone() } else { rt::k(K + 44 /* s */).clone() }, v_how.clone()]))?);
    }
    return Ok(rt::rem(rt::k(K + 45), &v_how)?);
}
static SIG__underlay_reply: rt::Sig = rt::Sig { name: "_underlay_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _grout_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_area = V::Undef;
    let mut v_how = V::Undef;
    let mut v_bags = V::Undef;
    v_area = self::_asked_area(&[v_memory.clone(), v_understood.clone()])?;
    v_how = rt::k(K + 46).clone();
    if rt::truthy(&v_area) {
        v_bags = self::_rolls(&[v_area.clone(), V::Float(4.5), V::Float(1.1)])?;
        return Ok(rt::rem(rt::k(K + 47), &V::tuple(vec![self::_sizes(&[v_area.clone()])?, self::_count(&[v_bags.clone()])?, if rt::eq(&v_bags, &V::Int(1)) { rt::k(K + 17 /*  */).clone() } else { rt::k(K + 44 /* s */).clone() }, v_how.clone()]))?);
    }
    return Ok(rt::rem(rt::k(K + 48), &v_how)?);
}
static SIG__grout_reply: rt::Sig = rt::Sig { name: "_grout_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _adhesive_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_area = V::Undef;
    let mut v_how = V::Undef;
    let mut v_bags = V::Undef;
    v_area = self::_asked_area(&[v_memory.clone(), v_understood.clone()])?;
    v_how = rt::k(K + 49).clone();
    if rt::truthy(&v_area) {
        v_bags = self::_rolls(&[v_area.clone(), V::Float(4.5), V::Float(1.1)])?;
        return Ok(rt::rem(rt::k(K + 50), &V::tuple(vec![self::_sizes(&[v_area.clone()])?, self::_count(&[v_bags.clone()])?, if rt::eq(&v_bags, &V::Int(1)) { rt::k(K + 17 /*  */).clone() } else { rt::k(K + 44 /* s */).clone() }, v_how.clone()]))?);
    }
    return Ok(rt::rem(rt::k(K + 51), &v_how)?);
}
static SIG__adhesive_reply: rt::Sig = rt::Sig { name: "_adhesive_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Carpet, laminate, vinyl and skirting: something bought by the area or by the length.
pub fn _floor_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_pair = V::Undef;
    let mut v_one = V::Undef;
    let mut v_two = V::Undef;
    let mut v_around = V::Undef;
    let mut v_boards = V::Undef;
    let mut v_area = V::Undef;
    let mut v_waste = V::Undef;
    let mut v_packs = V::Undef;
    let mut v_count = V::Undef;
    v_text = rt::add(&rt::add(rt::k(K + 16 /*   */), &{ let o40 = rt::get(&v_understood, rt::k(K + 18 /* clean */))?; if rt::truthy(&o40) { o40 } else { rt::k(K + 17 /*  */).clone() } })?, rt::k(K + 16 /*   */))?;
    v_pair = rt::method(&rt::g(n::G__PAIR), "search", &[v_text.clone()], &[])?;
    if { let mut r41 = false;
    'g41: for x42 in rt::iter(&rt::g(n::G__LENGTH_NAMES))? {
    let v_word = x42;
    if rt::contains(&v_text, &v_word)? { r41 = true; break 'g41; }
    }
r41 } {
        if rt::truthy(&v_pair) {
            let p43_0 = rt::b(B::float, &[rt::method(&v_pair, "group", &[V::Int(1)], &[])?], &[])?;
            let p43_1 = rt::b(B::float, &[rt::method(&v_pair, "group", &[V::Int(2)], &[])?], &[])?;
            v_one = p43_0;
            v_two = p43_1;
            if rt::truthy(&rt::method(&rt::g(n::G__FEET), "search", &[rt::method(&v_pair, "group", &[V::Int(0)], &[])?], &[])?) {
                let p44_0 = rt::mul(&v_one, &V::Float(0.3048))?;
                let p44_1 = rt::mul(&v_two, &V::Float(0.3048))?;
                v_one = p44_0;
                v_two = p44_1;
            }
            v_around = rt::mul(&V::Int(2), &rt::add(&v_one, &v_two)?)?;
            v_boards = rt::add(&rt::b(B::int, &[rt::div(&v_around, &V::Float(2.4))?], &[])?, &V::Int(1))?;
            return Ok(rt::rem(rt::k(K + 52), &V::tuple(vec![v_one.clone(), v_two.clone(), v_around.clone(), rt::sub(&v_around, &V::Float(1.6))?, v_boards.clone()]))?);
        }
        return Ok(rt::k(K + 53).clone());
    }
    v_area = self::_area(&[v_text.clone()])?;
    if rt::truthy(&v_area) {
        v_waste = rt::b(B::round, &[rt::mul(&v_area, &V::Float(1.1))?, V::Int(1)], &[])?;
        v_packs = rt::div(&rt::mul(&v_area, &V::Float(1.1))?, &V::Float(2.2))?;
        v_count = self::_count(&[v_packs.clone()])?;
        return Ok(rt::rem(rt::k(K + 54), &V::tuple(vec![self::_sizes(&[v_area.clone()])?, self::_sizes(&[v_waste.clone()])?, v_count.clone()]))?);
    }
    return Ok(rt::k(K + 55).clone());
}
static SIG__floor_reply: rt::Sig = rt::Sig { name: "_floor_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// False when the line is loose ballast or hardcore with no job named, which is the volume row.
///
/// "how much ballast do i need" and "how much hardcore do i need" are answered by the material
/// row that gives a tonne per cubic metre, and they were before this one existed. "how much
/// ballast for a shed base" is not: it was the price of a shed, and it needs the volume of a
/// base.
pub fn _concrete_is_what_is_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 16 /*   */), &rt::join(rt::k(K + 16 /*   */), { let mut l45: Vec<V> = Vec::new();
    for x46 in rt::iter(rt::k(K + 56))? {
    let v_key = x46;
    l45.push(rt::lower(&rt::str(&{ let o47 = rt::get(&{ let o49 = v_understood.clone(); if rt::truthy(&o49) { o49 } else { V::dict(rt::Dict::default()) } }, &v_key)?; if rt::truthy(&o47) { o47 } else { rt::k(K + 17 /*  */).clone() } }))?);
    }
l45 })?)?, rt::k(K + 16 /*   */))?;
    if { let mut r50 = false;
    'g50: for x51 in rt::iter(&rt::g(n::G__CONCRETE_SURE))? {
    let v_word = x51;
    if rt::contains(&v_said, &v_word)? { r50 = true; break 'g50; }
    }
r50 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__CONCRETE_JOB), "search", &[v_said.clone()], &[])?)));
}
static SIG__concrete_is_what_is_asked: rt::Sig = rt::Sig { name: "_concrete_is_what_is_asked", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _concrete_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_mixing = V::Undef;
    let mut v_area = V::Undef;
    let mut v_volume = V::Undef;
    let mut v_ballast = V::Undef;
    let mut v_cement = V::Undef;
    v_text = rt::add(&rt::add(rt::k(K + 16 /*   */), &{ let o52 = rt::get(&v_understood, rt::k(K + 18 /* clean */))?; if rt::truthy(&o52) { o52 } else { rt::k(K + 17 /*  */).clone() } })?, rt::k(K + 16 /*   */))?;
    v_mixing = rt::k(K + 57).clone();
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 58).clone(), v_text.clone()], &[])?) {
        return Ok(rt::rem(rt::k(K + 59), &v_mixing)?);
    }
    v_area = self::_asked_area(&[v_memory.clone(), v_understood.clone()])?;
    if rt::truthy(&v_area) {
        v_volume = rt::mul(&v_area, &rt::div(&self::_depth_mm(&[v_text.clone(), V::Int(100)])?, &V::Float(1000.0))?)?;
        v_ballast = rt::mul(&v_volume, &V::Float(1.75))?;
        v_cement = rt::mul(&v_volume, &V::Float(6.5))?;
        return Ok(rt::rem(rt::k(K + 60), &V::tuple(vec![self::_sizes(&[v_area.clone()])?, self::_depth_mm(&[v_text.clone(), V::Int(100)])?, v_volume.clone(), v_ballast.clone(), rt::b(B::int, &[rt::neg(&rt::floor_div(&rt::neg(&v_cement)?, &V::Int(1))?)?], &[])?, rt::b(B::int, &[rt::neg(&rt::floor_div(&rt::neg(&rt::div(&rt::mul(&v_volume, &V::Int(2400))?, &V::Int(25))?)?, &V::Int(1))?)?], &[])?, v_mixing.clone()]))?);
    }
    return Ok(rt::rem(rt::k(K + 61), &v_mixing)?);
}
static SIG__concrete_reply: rt::Sig = rt::Sig { name: "_concrete_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_a_sanding_job, rt::import_from(crate::knowledge::lookup::ID, "a_sanding_job")?);
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 62).clone());
    rt::gset(n::G__NUM, rt::k(K + 63 /* (\\d+(?:\\.\\d+)?) */).clone());
    rt::gset(n::G__PAIR, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G__NUM, "_NUM")?, rt::k(K + 64))?, &rt::g_checked(n::G__NUM, "_NUM")?)?, rt::k(K + 65 /* \\s*(?:m|metres?|meters?|ft|feet|foot|')? */))?, &V::Int(0))?);
    rt::gset(n::G__SQUARE, rt::pattern(&rt::add(&rt::g_checked(n::G__NUM, "_NUM")?, rt::k(K + 66))?, &V::Int(0))?);
    rt::gset(n::G__FEET, rt::pattern(rt::k(K + 67 /* ft|feet|foot|' */), &V::Int(0))?);
    rt::gset(n::G__UNIT, rt::pattern(rt::k(K + 68 /* \\d\\s*(?:m|metres?|meters?|ft|feet|foot|') */), &V::Int(0))?);
    rt::gset(n::G__DEPTH, rt::pattern(&rt::add(&rt::g_checked(n::G__NUM, "_NUM")?, rt::k(K + 69 /* \\s*(mm|cm|in|inch|inches)\\b */))?, &V::Int(0))?);
    rt::gset(n::G__LOOSE, rt::k(K + 70).clone());
    rt::gset(n::G__SLAB, rt::k(K + 71).clone());
    rt::gset(n::G__area, rt::def(&SIG__area, vec![], self::_area));
    rt::gset(n::G__depth_mm, rt::def(&SIG__depth_mm, vec![], self::_depth_mm));
    rt::gset(n::G__BAG_WORD, rt::k(K + 72).clone());
    rt::gset(n::G__sizes, rt::def(&SIG__sizes, vec![], self::_sizes));
    rt::gset(n::G__A_NUMBER, rt::k(K + 73).clone());
    rt::gset(n::G__A_FRACTION, rt::k(K + 74).clone());
    rt::gset(n::G__a_bag_count, rt::def(&SIG__a_bag_count, vec![], self::_a_bag_count));
    rt::gset(n::G__count, rt::def(&SIG__count, vec![], self::_count));
    rt::gset(n::G__loose_reply, rt::def(&SIG__loose_reply, vec![], self::_loose_reply));
    rt::gset(n::G__slabs_reply, rt::def(&SIG__slabs_reply, vec![], self::_slabs_reply));
    rt::gset(n::G__turf_reply, rt::def(&SIG__turf_reply, vec![], self::_turf_reply));
    rt::gset(n::G__ASKS_MATERIAL, rt::k(K + 75).clone());
    rt::gset(n::G__ASKS_MATERIAL_AVOID, rt::k(K + 76).clone());
    rt::gset(n::G__MATERIAL_AVOID, rt::k(K + 77).clone());
    rt::gset(n::G__A_PERSONS_WEIGHT, rt::pattern(rt::k(K + 78), &V::Int(2))?);
    rt::gset(n::G__A_MATERIAL_WEIGHT, rt::pattern(rt::k(K + 79), &V::Int(2))?);
    rt::gset(n::G__BULK_WEIGHT, rt::k(K + 80).clone());
    rt::gset(n::G__bulk_bag_weight, rt::def(&SIG__bulk_bag_weight, vec![], self::_bulk_bag_weight));
    rt::gset(n::G__not_a_persons_weight, rt::def(&SIG__not_a_persons_weight, vec![], self::_not_a_persons_weight));
    rt::gset(n::G__not_a_sanding_job, rt::def(&SIG__not_a_sanding_job, vec![], self::_not_a_sanding_job));
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 81 /* how-much-gravel */).clone(), V::tuple(vec![rt::k(K + 82).clone(), rt::g_checked(n::G__ASKS_MATERIAL, "_ASKS_MATERIAL")?]), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    Ok(self::_loose_reply(&[rt::k(K + 83 /* gravel */).clone(), v_understood.clone()])?)
}) }, rt::g_checked(n::G__MATERIAL_AVOID, "_MATERIAL_AVOID")?, V::Int(2), rt::g_checked(n::G__ASKS_MATERIAL, "_ASKS_MATERIAL")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_a_persons_weight), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 84 /* how-much-topsoil */).clone(), V::tuple(vec![rt::k(K + 85).clone(), rt::g_checked(n::G__ASKS_MATERIAL, "_ASKS_MATERIAL")?]), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    Ok(self::_loose_reply(&[rt::k(K + 86 /* topsoil */).clone(), v_understood.clone()])?)
}) }, rt::g_checked(n::G__MATERIAL_AVOID, "_MATERIAL_AVOID")?, V::Int(2), rt::g_checked(n::G__ASKS_MATERIAL, "_ASKS_MATERIAL")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 87 /* how-much-compost */).clone(), V::tuple(vec![rt::k(K + 88).clone(), rt::g_checked(n::G__ASKS_MATERIAL, "_ASKS_MATERIAL")?]), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    Ok(self::_loose_reply(&[rt::k(K + 89 /* compost */).clone(), v_understood.clone()])?)
}) }, rt::g_checked(n::G__MATERIAL_AVOID, "_MATERIAL_AVOID")?, V::Int(2), rt::g_checked(n::G__ASKS_MATERIAL, "_ASKS_MATERIAL")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 90 /* how-much-sand */).clone(), V::tuple(vec![rt::k(K + 91).clone(), rt::g_checked(n::G__ASKS_MATERIAL, "_ASKS_MATERIAL")?]), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    Ok(self::_loose_reply(&[rt::k(K + 19 /* sand */).clone(), v_understood.clone()])?)
}) }, rt::g_checked(n::G__MATERIAL_AVOID, "_MATERIAL_AVOID")?, V::Int(2), rt::g_checked(n::G__ASKS_MATERIAL, "_ASKS_MATERIAL")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_a_sanding_job), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 92 /* how-heavy-is-a-bulk-bag */).clone(), rt::k(K + 93).clone(), rt::g(n::G__bulk_bag_weight), rt::k(K + 94).clone(), V::Int(2), rt::k(K + 95).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 96 /* sand-and-cement-for-a-base */).clone(), V::tuple(vec![rt::k(K + 97).clone(), rt::g_checked(n::G__ASKS_MATERIAL, "_ASKS_MATERIAL")?]), rt::k(K + 98).clone(), rt::add(&rt::g_checked(n::G__ASKS_MATERIAL_AVOID, "_ASKS_MATERIAL_AVOID")?, rt::k(K + 99))?, V::Int(3), rt::g_checked(n::G__ASKS_MATERIAL, "_ASKS_MATERIAL")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 100 /* how-many-slabs */).clone(), V::tuple(vec![rt::k(K + 101).clone(), rt::g_checked(n::G__ASKS_MATERIAL, "_ASKS_MATERIAL")?]), rt::g(n::G__slabs_reply), rt::g_checked(n::G__MATERIAL_AVOID, "_MATERIAL_AVOID")?, V::Int(2), rt::g_checked(n::G__ASKS_MATERIAL, "_ASKS_MATERIAL")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 102 /* how-much-turf */).clone(), V::tuple(vec![rt::k(K + 103).clone(), rt::g_checked(n::G__ASKS_MATERIAL, "_ASKS_MATERIAL")?]), rt::g(n::G__turf_reply), rt::g_checked(n::G__MATERIAL_AVOID, "_MATERIAL_AVOID")?, V::Int(2), rt::g_checked(n::G__ASKS_MATERIAL, "_ASKS_MATERIAL")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    rt::gset(n::G__LAST_TURNS, V::Int(3));
    rt::gset(n::G__asked_area, rt::def(&SIG__asked_area, vec![], self::_asked_area));
    rt::gset(n::G__rolls, rt::def(&SIG__rolls, vec![V::Undef, V::Undef, V::Float(1.1)], self::_rolls));
    rt::gset(n::G__underlay_reply, rt::def(&SIG__underlay_reply, vec![], self::_underlay_reply));
    rt::gset(n::G__grout_reply, rt::def(&SIG__grout_reply, vec![], self::_grout_reply));
    rt::gset(n::G__adhesive_reply, rt::def(&SIG__adhesive_reply, vec![], self::_adhesive_reply));
    rt::gset(n::G__BAG_AVOID, rt::add(&rt::g_checked(n::G__MATERIAL_AVOID, "_MATERIAL_AVOID")?, rt::k(K + 104))?);
    rt::gset(n::G__FLOOR_NAMES, rt::k(K + 105).clone());
    rt::gset(n::G__LENGTH_NAMES, rt::k(K + 106).clone());
    rt::gset(n::G__FLOOR_AVOID, rt::add(&rt::g_checked(n::G__MATERIAL_AVOID, "_MATERIAL_AVOID")?, rt::k(K + 107))?);
    rt::gset(n::G__floor_reply, rt::def(&SIG__floor_reply, vec![], self::_floor_reply));
    rt::gset(n::G__CONCRETE_NAMES, rt::k(K + 108).clone());
    rt::gset(n::G__CONCRETE_ASKS, rt::add(&rt::g_checked(n::G__ASKS_MATERIAL, "_ASKS_MATERIAL")?, rt::k(K + 109))?);
    rt::gset(n::G__KIND_ASKS, rt::k(K + 110).clone());
    rt::gset(n::G__CONCRETE_JOBS, rt::k(K + 111).clone());
    rt::gset(n::G__CONCRETE_AVOID, rt::k(K + 112).clone());
    rt::gset(n::G__CONCRETE_SURE, rt::k(K + 113).clone());
    rt::gset(n::G__CONCRETE_JOB, rt::pattern(rt::k(K + 114), &V::Int(0))?);
    rt::gset(n::G__concrete_is_what_is_asked, rt::def(&SIG__concrete_is_what_is_asked, vec![], self::_concrete_is_what_is_asked));
    rt::gset(n::G__concrete_reply, rt::def(&SIG__concrete_reply, vec![], self::_concrete_reply));
    let mut y53 = rt::g_checked(n::G_ENTRIES, "ENTRIES")?;
    let z53 = V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 115 /* how-much-concrete */).clone(), V::tuple(vec![rt::g_checked(n::G__CONCRETE_NAMES, "_CONCRETE_NAMES")?, rt::add(&rt::g_checked(n::G__CONCRETE_ASKS, "_CONCRETE_ASKS")?, &rt::g_checked(n::G__CONCRETE_JOBS, "_CONCRETE_JOBS")?)?]), rt::g(n::G__concrete_reply), rt::g_checked(n::G__CONCRETE_AVOID, "_CONCRETE_AVOID")?, V::Int(2), rt::add(&rt::g_checked(n::G__CONCRETE_ASKS, "_CONCRETE_ASKS")?, &rt::g_checked(n::G__KIND_ASKS, "_KIND_ASKS")?)?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__concrete_is_what_is_asked), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 116 /* how-much-underlay */).clone(), V::tuple(vec![rt::k(K + 117).clone(), rt::g_checked(n::G__ASKS_MATERIAL, "_ASKS_MATERIAL")?]), rt::g(n::G__underlay_reply), rt::g_checked(n::G__BAG_AVOID, "_BAG_AVOID")?, V::Int(1), rt::g_checked(n::G__ASKS_MATERIAL, "_ASKS_MATERIAL")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 118 /* how-much-grout */).clone(), V::tuple(vec![rt::k(K + 119).clone(), rt::g_checked(n::G__ASKS_MATERIAL, "_ASKS_MATERIAL")?]), rt::g(n::G__grout_reply), rt::g_checked(n::G__BAG_AVOID, "_BAG_AVOID")?, V::Int(1), rt::g_checked(n::G__ASKS_MATERIAL, "_ASKS_MATERIAL")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 120 /* how-much-tile-adhesive */).clone(), V::tuple(vec![rt::k(K + 121).clone(), rt::g_checked(n::G__ASKS_MATERIAL, "_ASKS_MATERIAL")?]), rt::g(n::G__adhesive_reply), rt::g_checked(n::G__BAG_AVOID, "_BAG_AVOID")?, V::Int(1), rt::g_checked(n::G__ASKS_MATERIAL, "_ASKS_MATERIAL")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 122 /* how-much-flooring */).clone(), V::tuple(vec![rt::g_checked(n::G__FLOOR_NAMES, "_FLOOR_NAMES")?, rt::g_checked(n::G__ASKS_MATERIAL, "_ASKS_MATERIAL")?]), rt::g(n::G__floor_reply), rt::g_checked(n::G__FLOOR_AVOID, "_FLOOR_AVOID")?, V::Int(1), rt::g_checked(n::G__ASKS_MATERIAL, "_ASKS_MATERIAL")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]);
    rt::iadd(&mut y53, &z53)?;
    rt::gset(n::G_ENTRIES, y53);
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
