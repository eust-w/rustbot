//! Generated from `bot/knowledge/cakes.py` by tools/py2rs.py.
//!
//! How many people a party cake feeds, and the tin that covers the number asked for.
//!
//! This holds the sizing ladder for the `cake-size` row in dishes.py: the shapes a party cake comes
//! in, how many each one feeds, and the arithmetic that picks the fewest tins for the number in the
//! line. It lives here rather than in cooking.py because that file is at the repository's 1 MB
//! limit, and a number is the part of a cake question that will keep growing.
//!
//! It also owns the row's key and avoid list, and the reply function that reads them.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 139;
const K: u32 = 11398;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 11380;
    pub const G_ANSWERS: u32 = 11381;
    pub const G__CAKE_SHAPES: u32 = 11382;
    pub const G__CAKE_COUNTS: u32 = 11383;
    pub const G__CAKE_CLOCK: u32 = 11384;
    pub const G__CAKE_DAY_BEFORE: u32 = 11385;
    pub const G__CAKE_SIZE: u32 = 11386;
    pub const G__CAKE_DOUBLE: u32 = 11387;
    pub const G__CAKE_DECOR: u32 = 11388;
    pub const G__CAKE_BASE: u32 = 11389;
    pub const G__CAKE_SIZE_WORDS: u32 = 11390;
    pub const G__CUPCAKE_WORDS: u32 = 11391;
    pub const G__CUPCAKE_KEEP: u32 = 11392;
    pub const G__cake_count: u32 = 11393;
    pub const G__CAKE_DOUBLE_WORDS: u32 = 11394;
    pub const G__CAKE_DECOR_WORDS: u32 = 11395;
    pub const G__cake_asks: u32 = 11396;
    pub const G__cake_tin_size: u32 = 11397;
    pub const G__cake_tins: u32 = 11398;
    pub const G__CAKE_NUMBERS: u32 = 11399;
    pub const G_cake_plan: u32 = 11400;
    pub const G_CAKE_KEY: u32 = 11401;
    pub const G_CAKE_AVOID: u32 = 11402;
    pub const G__EGG_BATTER: u32 = 11403;
    pub const G__EGG_PANCAKE: u32 = 11404;
    pub const G__EGG_MERINGUE: u32 = 11405;
    pub const G__EGG_SPONGE: u32 = 11406;
    pub const G__EGG_SKIP: u32 = 11407;
    pub const G_cake_eggs: u32 = 11408;
    pub const G_CAKE_EGGS_AVOID: u32 = 11409;
    pub const G_CAKE_EGGS_KEY: u32 = 11410;
}


/// How many people the cake in this line is for, or 0 when the line names no number.
pub fn _cake_count(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_match = V::Undef;
    let mut v_after = V::Undef;
    let mut v_words = V::Undef;
    let mut v_value = V::Undef;
    v_text = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?)?, rt::k(K + 0 /*   */))?;
    v_found = V::list(vec![]);
    'l3: for x2 in rt::iter(rt::k(K + 2))? {
        v_pattern = x2;
        'l5: for x4 in rt::iter(&rt::b(B::re_finditer, &[v_pattern.clone(), v_text.clone()], &[])?)? {
            v_match = x4;
            v_after = rt::method(&rt::strip(&rt::slice(&v_text, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?)?, "split", &[rt::k(K + 0 /*   */).clone()], &[])?;
            if (rt::truthy(&v_after) && rt::contains(&rt::g(n::G__CAKE_CLOCK), &rt::method(&rt::index(&v_after, &V::Int(0))?, "strip", &[rt::k(K + 3 /* ,. */).clone()], &[])?)?) {
                continue 'l5;
            }
            let _ = rt::method(&v_found, "append", &[rt::b(B::int, &[rt::method(&v_match, "group", &[V::Int(1)], &[])?], &[])?], &[])?;
        }
    }
    'l7: for x6 in rt::iter(&rt::method(&rt::g(n::G__CAKE_COUNTS), "items", &[], &[])?)? {
        let w8 = x6;
        let u8 = rt::unpack(&w8, 2)?;
        v_words = u8[0].clone();
        v_value = u8[1].clone();
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 4 /* \\b */), &v_words)?, rt::k(K + 4 /* \\b */))?, v_text.clone()], &[])?) {
            let _ = rt::method(&v_found, "append", &[v_value.clone()], &[])?;
        }
    }
    return Ok(if rt::truthy(&v_found) { rt::b(B::max, &[v_found.clone()], &[])? } else { V::Int(0) });
}
static SIG__cake_count: rt::Sig = rt::Sig { name: "_cake_count", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether the line is one of these kinds of ask - by whole words, so "iced" is not "ice".
pub fn _cake_asks(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_word = V::Undef;
    v_text = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&rt::str(&{ let o9 = v_text.clone(); if rt::truthy(&o9) { o9 } else { rt::k(K + 1 /*  */).clone() } }))?)?, rt::k(K + 0 /*   */))?;
    'l11: for x10 in rt::iter(&v_words)? {
        v_word = x10;
        if rt::contains(&v_word, rt::k(K + 0 /*   */))? {
            if rt::contains(&v_text, &v_word)? {
                return Ok(V::Bool(true));
            }
        } else {
            if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 4 /* \\b */), &v_word)?, rt::k(K + 4 /* \\b */))?, v_text.clone()], &[])?) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__cake_asks: rt::Sig = rt::Sig { name: "_cake_asks", params: &["text", "words"], positional: 2, vararg: false, kwarg: false };

/// The tin a line names on its own - "how many will a 25cm cake serve" - or None.
///
/// Where a line names a tin and no headcount, the number that tin feeds is the answer, so it
/// leads the reply instead of the reader being told to read a table for four shapes.
pub fn _cake_tin_size(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_shape = V::Undef;
    let mut v_size = V::Undef;
    v_text = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::method(&rt::lower(&rt::str(&{ let o12 = v_text.clone(); if rt::truthy(&o12) { o12 } else { rt::k(K + 1 /*  */).clone() } }))?, "replace", &[rt::k(K + 5 /*  cm */).clone(), rt::k(K + 6 /* cm */).clone()], &[])?)?, rt::k(K + 0 /*   */))?;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 7 /* \\b30\\s*x\\s*20\\s*cm\\b */).clone(), v_text.clone()], &[])?) {
        return Ok(rt::index(&rt::g(n::G__CAKE_SHAPES), &V::Int(3))?);
    }
    'l14: for x13 in rt::iter(&rt::slice(&rt::g(n::G__CAKE_SHAPES), &V::None, &V::Int(3), &V::None)?)? {
        v_shape = x13;
        v_size = rt::index(&rt::method(&rt::index(&v_shape, &V::Int(0))?, "split", &[rt::k(K + 6 /* cm */).clone()], &[])?, &V::Int(0))?;
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 4 /* \\b */), &v_size)?, rt::k(K + 8 /* \\s*cm\\b */))?, v_text.clone()], &[])?) {
            return Ok(v_shape.clone());
        }
    }
    return Ok(V::None);
}
static SIG__cake_tin_size: rt::Sig = rt::Sig { name: "_cake_tin_size", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The fewest tins that still feed this many people, and what they feed between them.
///
/// Fewest tins first, then fewest kinds of tin, because three of the same tin is a plan someone
/// can shop for and two tins and a traybake is not. A cake has to cover the number at the
/// smallest serve it gives (18cm serves 18 to 20), never at the top of the range.
pub fn _cake_tins(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_count = a[0].clone();
    let mut v_best = V::Undef;
    let mut v_n20 = V::Undef;
    let mut v_n23 = V::Undef;
    let mut v_n25 = V::Undef;
    let mut v_ntr = V::Undef;
    let mut v_counts = V::Undef;
    let mut v_tins = V::Undef;
    let mut v_low = V::Undef;
    let mut v_high = V::Undef;
    let mut v_kinds = V::Undef;
    let mut v_score = V::Undef;
    v_best = V::None;
    'l16: for x15 in rt::iter(&rt::b(B::range, &[V::Int(0), V::Int(9)], &[])?)? {
        v_n20 = x15;
        'l18: for x17 in rt::iter(&rt::b(B::range, &[V::Int(0), V::Int(9)], &[])?)? {
            v_n23 = x17;
            'l20: for x19 in rt::iter(&rt::b(B::range, &[V::Int(0), V::Int(9)], &[])?)? {
                v_n25 = x19;
                'l22: for x21 in rt::iter(&rt::b(B::range, &[V::Int(0), V::Int(9)], &[])?)? {
                    v_ntr = x21;
                    v_counts = V::tuple(vec![v_n20.clone(), v_n23.clone(), v_n25.clone(), v_ntr.clone()]);
                    v_tins = rt::b(B::sum, &[v_counts.clone()], &[])?;
                    if (!rt::truthy(&v_tins) || rt::gt(&v_tins, &V::Int(12))?) {
                        continue 'l22;
                    }
                    v_low = rt::b(B::sum, &[rt::generator({ let mut l23: Vec<V> = Vec::new();
                    for x24 in rt::iter(&rt::b(B::zip, &[v_counts.clone(), rt::g(n::G__CAKE_SHAPES)], &[])?)? {
                    let u25 = rt::unpack(&x24, 2)?;
                    let v_n = u25[0].clone();
                    let v_shape = u25[1].clone();
                    l23.push(rt::mul(&v_n, &rt::index(&v_shape, &V::Int(2))?)?);
                    }
l23 })], &[])?;
                    v_high = rt::b(B::sum, &[rt::generator({ let mut l26: Vec<V> = Vec::new();
                    for x27 in rt::iter(&rt::b(B::zip, &[v_counts.clone(), rt::g(n::G__CAKE_SHAPES)], &[])?)? {
                    let u28 = rt::unpack(&x27, 2)?;
                    let v_n = u28[0].clone();
                    let v_shape = u28[1].clone();
                    l26.push(rt::mul(&v_n, &rt::index(&v_shape, &V::Int(3))?)?);
                    }
l26 })], &[])?;
                    if rt::lt(&v_high, &v_count)? {
                        continue 'l22;
                    }
                    v_kinds = V::int(rt::len(&V::list({ let mut l29: Vec<V> = Vec::new();
                    for x30 in rt::iter(&v_counts)? {
                    let v_n = x30;
                    if !rt::truthy(&v_n) { continue; }
                    l29.push(v_n.clone());
                    }
l29 }))?);
                    v_score = V::tuple(vec![v_tins.clone(), v_kinds.clone(), rt::sub(&v_high, &v_count)?]);
                    if (rt::is_none(&v_best) || rt::lt(&v_score, &rt::index(&v_best, &V::Int(0))?)?) {
                        v_best = V::tuple(vec![v_score.clone(), v_counts.clone(), v_low.clone(), v_high.clone()]);
                    }
                }
            }
        }
    }
    return Ok(v_best.clone());
}
static SIG__cake_tins: rt::Sig = rt::Sig { name: "_cake_tins", params: &["count"], positional: 1, vararg: false, kwarg: false };

/// The party cake answer: the tin for the number in the line, or the table when it names none.
///
/// Most of the lines that find this row are a birthday cake with no number in them, and those
/// keep the advice and the table. A line that does name a number gets the tin named back, which
/// is the answer to the question it asked.
pub fn cake_plan(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_count = V::Undef;
    let mut v_shape = V::Undef;
    let mut v_said = V::Undef;
    let mut v_trays = V::Undef;
    let mut v_counts = V::Undef;
    let mut v_low = V::Undef;
    let mut v_high = V::Undef;
    let mut v_index = V::Undef;
    let mut v_fit = V::Undef;
    let mut v__score = V::Undef;
    let mut v_tins = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_kinds = V::Undef;
    v_line = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::str(&{ let o31 = rt::get(&{ let o33 = v_understood.clone(); if rt::truthy(&o33) { o33 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* clean */))?; if rt::truthy(&o31) { o31 } else { rt::k(K + 1 /*  */).clone() } }))?, rt::k(K + 0 /*   */))?;
    v_count = self::_cake_count(&[v_line.clone()])?;
    if !rt::truthy(&v_count) {
        v_shape = self::_cake_tin_size(&[v_line.clone()])?;
        if !rt::is_none(&v_shape) {
            if rt::contains(&rt::index(&v_shape, &V::Int(0))?, rt::k(K + 10 /* traybake */))? {
                v_said = { let mut s34 = String::new(); s34.push_str("A "); rt::push_str(&mut s34, &rt::index(&v_shape, &V::Int(0))?); s34.push_str(" cut into squares feeds "); rt::push_str(&mut s34, &rt::index(&v_shape, &V::Int(2))?); s34.push_str(" to "); rt::push_str(&mut s34, &rt::index(&v_shape, &V::Int(3))?); s34.push_str(". "); V::from(s34) };
            } else {
                v_said = { let mut s35 = String::new(); s35.push_str("A "); rt::push_str(&mut s35, &rt::method(&rt::index(&v_shape, &V::Int(0))?, "replace", &[rt::k(K + 11 /*  tin */).clone(), rt::k(K + 1 /*  */).clone()], &[])?); s35.push_str(" two-layer sponge feeds "); rt::push_str(&mut s35, &rt::index(&v_shape, &V::Int(2))?); s35.push_str(" to "); rt::push_str(&mut s35, &rt::index(&v_shape, &V::Int(3))?); s35.push_str("."); V::from(s35) };
            }
            return Ok(rt::strip(&rt::method(rt::k(K + 0 /*   */), "join", &[V::tuple(vec![v_said.clone(), rt::g(n::G__CAKE_DAY_BEFORE), rt::g(n::G__CAKE_DOUBLE)])], &[])?)?);
        }
        if rt::truthy(&self::_cake_asks(&[v_line.clone(), rt::g(n::G__CAKE_DOUBLE_WORDS)])?) {
            return Ok(rt::strip(&rt::g(n::G__CAKE_DOUBLE))?);
        }
        if rt::truthy(&self::_cake_asks(&[v_line.clone(), rt::g(n::G__CAKE_DECOR_WORDS)])?) {
            return Ok(rt::strip(&rt::g(n::G__CAKE_DECOR))?);
        }
        if rt::truthy(&self::_cake_asks(&[v_line.clone(), rt::g(n::G__CUPCAKE_WORDS)])?) {
            return Ok(rt::g(n::G__CUPCAKE_KEEP));
        }
        if rt::truthy(&self::_cake_asks(&[v_line.clone(), rt::g(n::G__CAKE_SIZE_WORDS)])?) {
            return Ok(rt::strip(&rt::method(rt::k(K + 0 /*   */), "join", &[V::tuple(vec![rt::g(n::G__CAKE_SIZE), rt::g(n::G__CAKE_DAY_BEFORE), rt::g(n::G__CAKE_DOUBLE)])], &[])?)?);
        }
        return Ok(rt::g(n::G__CAKE_BASE));
    }
    if rt::truthy(&self::_cake_asks(&[v_line.clone(), rt::g(n::G__CUPCAKE_WORDS)])?) {
        v_trays = rt::neg(&rt::floor_div(&rt::mul(&rt::neg(&v_count)?, &V::Int(2))?, &V::Int(24))?)?;
        v_said = { let mut s36 = String::new(); rt::push_str(&mut s36, &rt::mul(&v_count, &V::Int(2))?); s36.push_str(" cupcakes for "); rt::push_str(&mut s36, &v_count); s36.push_str(" people: two a head, baked at 180C for 12 to 18 minutes and iced on the day."); V::from(s36) };
        if rt::gt(&v_trays, &V::Int(1))? {
            let z37 = { let mut s38 = String::new(); s38.push_str(" That is "); rt::push_str(&mut s38, &v_trays); s38.push_str(" trays of 24, and a muffin tray takes 12 at a time."); V::from(s38) };
            rt::iadd(&mut v_said, &z37)?;
        }
        return Ok(v_said.clone());
    }
    let q39 = V::None;
    v_counts = q39.clone();
    v_low = q39.clone();
    v_high = q39.clone();
    'l41: for x40 in rt::iter(&rt::b(B::enumerate, &[if rt::le(&v_count, &V::Int(20))? { rt::slice(&rt::g(n::G__CAKE_SHAPES), &V::None, &V::Int(3), &V::None)? } else { rt::k(K + 12).clone() }], &[])?)? {
        let w42 = x40;
        let u42 = rt::unpack(&w42, 2)?;
        v_index = u42[0].clone();
        v_shape = u42[1].clone();
        if rt::le(&v_count, &rt::index(&v_shape, &V::Int(3))?)? {
            v_counts = V::tuple({ let mut l43: Vec<V> = Vec::new();
            for x44 in rt::iter(&rt::b(B::range, &[V::Int(4)], &[])?)? {
            let v_i = x44;
            l43.push(if rt::eq(&v_i, &v_index) { V::Int(1) } else { V::Int(0) });
            }
l43 });
            let p45_0 = rt::index(&v_shape, &V::Int(2))?;
            let p45_1 = rt::index(&v_shape, &V::Int(3))?;
            v_low = p45_0;
            v_high = p45_1;
            break 'l41;
        }
    }
    if rt::is_none(&v_counts) {
        v_fit = self::_cake_tins(&[v_count.clone()])?;
        if !rt::truthy(&v_fit) {
            return Ok(V::None);
        }
        let w46 = v_fit.clone();
        let u46 = rt::unpack(&w46, 4)?;
        v__score = u46[0].clone();
        v_counts = u46[1].clone();
        v_low = u46[2].clone();
        v_high = u46[3].clone();
    }
    v_tins = rt::b(B::sum, &[v_counts.clone()], &[])?;
    v_parts = V::list({ let mut l47: Vec<V> = Vec::new();
    for x48 in rt::iter(&rt::b(B::enumerate, &[v_counts.clone()], &[])?)? {
    let u49 = rt::unpack(&x48, 2)?;
    let v_i = u49[0].clone();
    let v_n = u49[1].clone();
    if !rt::truthy(&v_n) { continue; }
    l47.push({ let mut s50 = String::new(); rt::push_str(&mut s50, &rt::index(&rt::g(n::G__CAKE_NUMBERS), &v_n)?); s50.push_str(" "); rt::push_str(&mut s50, &if rt::eq(&v_n, &V::Int(1)) { rt::index(&rt::index(&rt::g(n::G__CAKE_SHAPES), &v_i)?, &V::Int(0))? } else { rt::index(&rt::index(&rt::g(n::G__CAKE_SHAPES), &v_i)?, &V::Int(1))? }); V::from(s50) });
    }
l47 });
    if rt::eq(&v_tins, &V::Int(1)) {
        v_shape = rt::index(&rt::method(&rt::index(&v_parts, &V::Int(0))?, "split", &[rt::k(K + 0 /*   */).clone(), V::Int(1)], &[])?, &V::Int(1))?;
        if rt::contains(&v_shape, rt::k(K + 10 /* traybake */))? {
            v_said = { let mut s51 = String::new(); s51.push_str("One "); rt::push_str(&mut s51, &v_shape); s51.push_str(" cut into squares feeds "); rt::push_str(&mut s51, &v_low); s51.push_str(" to "); rt::push_str(&mut s51, &v_high); s51.push_str(", which covers "); rt::push_str(&mut s51, &v_count); s51.push_str("."); V::from(s51) };
        } else {
            v_said = { let mut s52 = String::new(); s52.push_str("A "); rt::push_str(&mut s52, &rt::method(&v_shape, "replace", &[rt::k(K + 11 /*  tin */).clone(), rt::k(K + 1 /*  */).clone()], &[])?); s52.push_str(" two-layer sponge feeds "); rt::push_str(&mut s52, &v_low); s52.push_str(" to "); rt::push_str(&mut s52, &v_high); s52.push_str(", so one tin covers "); rt::push_str(&mut s52, &v_count); s52.push_str("."); V::from(s52) };
        }
    } else {
        v_kinds = V::int(rt::len(&v_parts)?);
        v_said = if rt::gt(&v_kinds, &V::Int(1))? { { let mut s53 = String::new(); rt::push_str(&mut s53, &rt::method(rt::k(K + 13 /* ,  */), "join", &[rt::slice(&v_parts, &V::None, &V::Int(-1), &V::None)?], &[])?); s53.push_str(" and "); rt::push_str(&mut s53, &rt::index(&v_parts, &V::Int(-1))?); V::from(s53) } } else { rt::index(&v_parts, &V::Int(0))? };
        v_said = { let mut s54 = String::new(); rt::push_str(&mut s54, &rt::method(&rt::index(&v_said, &V::Int(0))?, "upper", &[], &[])?); rt::push_str(&mut s54, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?); s54.push_str(" "); rt::push_str(&mut s54, &if rt::gt(&v_tins, &V::Int(1))? { rt::k(K + 14 /* feed */).clone() } else { rt::k(K + 15 /* feeds */).clone() }); s54.push_str(" "); rt::push_str(&mut s54, &v_low); s54.push_str(" to "); rt::push_str(&mut s54, &v_high); s54.push_str(" between them, which covers "); rt::push_str(&mut s54, &v_count); s54.push_str("."); V::from(s54) };
    }
    return Ok(rt::strip(&rt::method(rt::k(K + 0 /*   */), "join", &[V::tuple(vec![v_said.clone(), rt::g(n::G__CAKE_DAY_BEFORE), rt::k(K + 16).clone()])], &[])?)?);
}
static SIG_cake_plan: rt::Sig = rt::Sig { name: "cake_plan", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// How many eggs go in a bake: the count is the weight of everything else.
pub fn cake_eggs(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    v_line = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::str(&{ let o55 = rt::get(&{ let o57 = v_understood.clone(); if rt::truthy(&o57) { o57 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* clean */))?; if rt::truthy(&o55) { o55 } else { rt::k(K + 1 /*  */).clone() } }))?, rt::k(K + 0 /*   */))?;
    if rt::truthy(&self::_cake_asks(&[v_line.clone(), rt::k(K + 17).clone()])?) {
        return Ok(rt::g(n::G__EGG_SKIP));
    }
    if rt::truthy(&self::_cake_asks(&[v_line.clone(), rt::k(K + 18).clone()])?) {
        return Ok(rt::g(n::G__EGG_BATTER));
    }
    if rt::truthy(&self::_cake_asks(&[v_line.clone(), rt::k(K + 19).clone()])?) {
        return Ok(rt::g(n::G__EGG_PANCAKE));
    }
    if rt::truthy(&self::_cake_asks(&[v_line.clone(), rt::k(K + 20).clone()])?) {
        return Ok(rt::g(n::G__EGG_MERINGUE));
    }
    return Ok(rt::g(n::G__EGG_SPONGE));
}
static SIG_cake_eggs: rt::Sig = rt::Sig { name: "cake_eggs", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_ANSWERS, rt::k(K + 21).clone());
    rt::gset(n::G__CAKE_SHAPES, rt::k(K + 22).clone());
    rt::gset(n::G__CAKE_COUNTS, rt::k(K + 23).clone());
    rt::gset(n::G__CAKE_CLOCK, rt::k(K + 24).clone());
    rt::gset(n::G__CAKE_DAY_BEFORE, rt::k(K + 25).clone());
    rt::gset(n::G__CAKE_SIZE, rt::k(K + 26).clone());
    rt::gset(n::G__CAKE_DOUBLE, rt::k(K + 27).clone());
    rt::gset(n::G__CAKE_DECOR, rt::k(K + 28).clone());
    rt::gset(n::G__CAKE_BASE, rt::k(K + 29).clone());
    rt::gset(n::G__CAKE_SIZE_WORDS, rt::k(K + 30).clone());
    rt::gset(n::G__CUPCAKE_WORDS, rt::k(K + 31).clone());
    rt::gset(n::G__CUPCAKE_KEEP, rt::k(K + 32).clone());
    rt::gset(n::G__cake_count, rt::def(&SIG__cake_count, vec![], self::_cake_count));
    rt::gset(n::G__CAKE_DOUBLE_WORDS, rt::k(K + 33).clone());
    rt::gset(n::G__CAKE_DECOR_WORDS, rt::k(K + 34).clone());
    rt::gset(n::G__cake_asks, rt::def(&SIG__cake_asks, vec![], self::_cake_asks));
    rt::gset(n::G__cake_tin_size, rt::def(&SIG__cake_tin_size, vec![], self::_cake_tin_size));
    rt::gset(n::G__cake_tins, rt::def(&SIG__cake_tins, vec![], self::_cake_tins));
    rt::gset(n::G__CAKE_NUMBERS, rt::k(K + 35).clone());
    rt::gset(n::G_cake_plan, rt::def(&SIG_cake_plan, vec![], self::cake_plan));
    rt::gset(n::G_CAKE_KEY, rt::k(K + 36).clone());
    rt::gset(n::G_CAKE_AVOID, rt::k(K + 37).clone());
    rt::gset(n::G__EGG_BATTER, rt::k(K + 38).clone());
    rt::gset(n::G__EGG_PANCAKE, rt::k(K + 39).clone());
    rt::gset(n::G__EGG_MERINGUE, rt::k(K + 40).clone());
    rt::gset(n::G__EGG_SPONGE, rt::k(K + 41).clone());
    rt::gset(n::G__EGG_SKIP, rt::k(K + 42).clone());
    rt::gset(n::G_cake_eggs, rt::def(&SIG_cake_eggs, vec![], self::cake_eggs));
    rt::gset(n::G_CAKE_EGGS_AVOID, rt::k(K + 43).clone());
    rt::gset(n::G_CAKE_EGGS_KEY, rt::k(K + 44).clone());
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
