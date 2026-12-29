//! Generated from `bot/knowledge/drinks.py` by tools/py2rs.py.
//!
//! Drink: which bottle goes with the food that is named.
//!
//! The answers lane owns this domain. A pairing is a fact about a food, not a sentence about a
//! person, so the key is the word for wine crossed with the words that ask the pairing question,
//! and the reply is chosen from the food the line names. The cooking domain already holds a
//! `wine-with-food` row that answers every pairing question with one paragraph on weight ("a light
//! white with fish or chicken, a fuller red with red meat"); that rule is right when the line names
//! no food and useless when it names one, because "what wine goes with pizza" wants a bottle. This
//! domain therefore answers only the lines that name a food or a meal, and returns None otherwise,
//! so the cooking row keeps the rest.
//!
//! Nothing here is ageing or priced: the wine is named by grape or region, which does not go out of
//! date the way a bottle and a price on a shelf does.
//!
//! The second half is the drink itself. "What does prosecco taste like", "what is a flat white", "is
//! gin strong" and "what does prosecco go with" are four questions about one thing, so they are one
//! table keyed by the drink and four rows that read their answer off it. A drink named in a line is
//! answered about that drink however the line is worded; a line about the machine, the price, the
//! shelf, the brewing or the shop keeps its own answer.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 170;
const K: u32 = 21075;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 14456;
    pub const G_entry: u32 = 14457;
    pub const G_ANSWERS: u32 = 14458;
    pub const G__PAIRS: u32 = 14459;
    pub const G__MEALS: u32 = 14460;
    pub const G__WEIGHT: u32 = 14461;
    pub const G__named: u32 = 14462;
    pub const G__wine_pair: u32 = 14463;
    pub const G_ENTRIES: u32 = 14464;
    pub const G__DRINKS: u32 = 14465;
    pub const G__STRENGTH: u32 = 14466;
    pub const G__ITS_STRENGTH: u32 = 14467;
    pub const G__how_strong: u32 = 14468;
    pub const G__ITS_TASTE: u32 = 14469;
    pub const G__ITSELF: u32 = 14470;
    pub const G__GOES_WITH: u32 = 14471;
    pub const G__NOT_A_TASTE: u32 = 14472;
    pub const G__DRINK_NAMES: u32 = 14473;
    pub const G__MY_OWN_CUP: u32 = 14474;
    pub const G__a_drink: u32 = 14475;
    pub const G__the_drink_taste: u32 = 14476;
    pub const G__the_drink_itself: u32 = 14477;
    pub const G__what_it_goes_with: u32 = 14478;
    pub const G__DIFFERENCES: u32 = 14479;
    pub const G__the_difference: u32 = 14480;
}


/// Whether the line names one of these foods, as whole words.
pub fn _named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_word = V::Undef;
    let mut v_pattern = V::Undef;
    'l2: for x1 in rt::iter(&v_words)? {
        v_word = x1;
        v_pattern = rt::add(&rt::add(rt::k(K + 0 /* (?<![a-z0-9]) */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 1 /* (?:s|es)?(?![a-z0-9]) */))?;
        if rt::truthy(&rt::b(B::re_search, &[v_pattern.clone(), v_text.clone()], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__named: rt::Sig = rt::Sig { name: "_named", params: &["text", "words"], positional: 2, vararg: false, kwarg: false };

/// The bottle that goes with the food named, or the weight rule for a meal with no food.
///
/// Returns None when the line names neither, so a bottle to buy, a gift, a unit count and a
/// wine stain all stay with the rows that answer them.
pub fn _wine_pair(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_foods = V::Undef;
    let mut v_answer = V::Undef;
    v_text = { let o6 = rt::get(&{ let o8 = v_understood.clone(); if rt::truthy(&o8) { o8 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* clean */))?; if rt::truthy(&o6) { o6 } else { { let o3 = rt::get(&{ let o5 = v_understood.clone(); if rt::truthy(&o5) { o5 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* text */))?; if rt::truthy(&o3) { o3 } else { rt::k(K + 2 /*  */).clone() } } } };
    v_text = rt::lower(&rt::str(&v_text))?;
    if !rt::truthy(&v_text) {
        return Ok(V::None);
    }
    'l10: for x9 in rt::iter(&rt::g(n::G__PAIRS))? {
        let w11 = x9;
        let u11 = rt::unpack(&w11, 2)?;
        v_foods = u11[0].clone();
        v_answer = u11[1].clone();
        if rt::truthy(&self::_named(&[v_text.clone(), v_foods.clone()])?) {
            return Ok(v_answer.clone());
        }
    }
    if rt::truthy(&self::_named(&[v_text.clone(), rt::g(n::G__MEALS)])?) {
        return Ok(rt::g(n::G__WEIGHT));
    }
    return Ok(V::None);
}
static SIG__wine_pair: rt::Sig = rt::Sig { name: "_wine_pair", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// How strong the drink named in the line is, when the line asks that rather than the taste.
pub fn _how_strong(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_row = V::Undef;
    let mut v_said = V::Undef;
    let mut v_name = V::Undef;
    v_row = self::_a_drink(&[v_reading.clone()])?;
    if rt::is_none(&v_row) {
        return Ok(V::None);
    }
    v_said = rt::lower(&rt::str(&{ let o13 = rt::get(&v_reading, rt::k(K + 4 /* clean */))?; if rt::truthy(&o13) { o13 } else { { let o12 = rt::get(&v_reading, rt::k(K + 3 /* text */))?; if rt::truthy(&o12) { o12 } else { rt::k(K + 2 /*  */).clone() } } } }))?;
    'l15: for x14 in rt::iter(&rt::index(&v_row, &V::Int(0))?)? {
        v_name = x14;
        if rt::contains(&v_said, &v_name)? {
            return Ok({ let o16 = rt::get(&rt::g(n::G__STRENGTH), &v_name)?; if rt::truthy(&o16) { o16 } else { rt::get(&rt::g(n::G__STRENGTH), &rt::index(&rt::index(&v_row, &V::Int(0))?, &V::Int(0))?)? } });
        }
    }
    return Ok(V::None);
}
static SIG__how_strong: rt::Sig = rt::Sig { name: "_how_strong", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// The drink named in the line, as its row, or None.
pub fn _a_drink(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_best = V::Undef;
    let mut v_row = V::Undef;
    let mut v_names = V::Undef;
    let mut v_name = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 5 /*   */), &rt::lower(&rt::str(&{ let o18 = rt::get(&v_reading, rt::k(K + 4 /* clean */))?; if rt::truthy(&o18) { o18 } else { { let o17 = rt::get(&v_reading, rt::k(K + 3 /* text */))?; if rt::truthy(&o17) { o17 } else { rt::k(K + 2 /*  */).clone() } } } }))?)?, rt::k(K + 5 /*   */))?;
    v_said = rt::b(B::re_sub, &[rt::k(K + 6 /* [^a-z0-9' ]+ */).clone(), rt::k(K + 5 /*   */).clone(), v_said.clone()], &[])?;
    if { let mut r19 = false;
    'g19: for x20 in rt::iter(&rt::g(n::G__NOT_A_TASTE))? {
    let v_phrase = x20;
    if rt::contains(&v_said, &rt::add(&rt::add(rt::k(K + 5 /*   */), &v_phrase)?, rt::k(K + 5 /*   */))?)? { r19 = true; break 'g19; }
    }
r19 } {
        return Ok(V::None);
    }
    if { let mut r21 = false;
    'g21: for x22 in rt::iter(&rt::g(n::G__MY_OWN_CUP))? {
    let v_phrase = x22;
    if rt::contains(&v_said, &rt::add(&rt::add(rt::k(K + 5 /*   */), &v_phrase)?, rt::k(K + 5 /*   */))?)? { r21 = true; break 'g21; }
    }
r21 } {
        return Ok(V::None);
    }
    v_best = V::None;
    'l24: for x23 in rt::iter(&rt::g(n::G__DRINKS))? {
        v_row = x23;
        v_names = rt::index(&v_row, &V::Int(0))?;
        'l26: for x25 in rt::iter(&v_names)? {
            v_name = x25;
            if rt::contains(&v_said, &rt::add(&rt::add(rt::k(K + 5 /*   */), &v_name)?, rt::k(K + 5 /*   */))?)? {
                if (rt::is_none(&v_best) || rt::gt(&V::int(rt::len(&v_name)?), &rt::index(&v_best, &V::Int(0))?)?) {
                    v_best = V::tuple(vec![V::int(rt::len(&v_name)?), v_row.clone()]);
                }
            }
        }
    }
    return Ok(if rt::truthy(&v_best) { rt::index(&v_best, &V::Int(1))? } else { V::None });
}
static SIG__a_drink: rt::Sig = rt::Sig { name: "_a_drink", params: &["reading"], positional: 1, vararg: false, kwarg: false };

/// What the drink named in the line tastes like.
pub fn _the_drink_taste(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_row = V::Undef;
    v_row = self::_a_drink(&[v_reading.clone()])?;
    if rt::is_none(&v_row) {
        return Ok(V::None);
    }
    return Ok(rt::index(&v_row, &V::Int(2))?);
}
static SIG__the_drink_taste: rt::Sig = rt::Sig { name: "_the_drink_taste", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// What the drink is, for the line that asks what it is rather than what it tastes like.
pub fn _the_drink_itself(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_row = V::Undef;
    let mut v_said = V::Undef;
    v_row = self::_a_drink(&[v_reading.clone()])?;
    if rt::is_none(&v_row) {
        return Ok(V::None);
    }
    v_said = rt::add(&rt::add(rt::k(K + 5 /*   */), &rt::lower(&rt::str(&{ let o28 = rt::get(&v_reading, rt::k(K + 4 /* clean */))?; if rt::truthy(&o28) { o28 } else { { let o27 = rt::get(&v_reading, rt::k(K + 3 /* text */))?; if rt::truthy(&o27) { o27 } else { rt::k(K + 2 /*  */).clone() } } } }))?)?, rt::k(K + 5 /*   */))?;
    if (rt::contains(&v_said, rt::k(K + 7 /*  like  */))? || rt::truthy(&rt::method(&rt::method(&v_said, "rstrip", &[], &[])?, "endswith", &[rt::k(K + 8 /*  like */).clone()], &[])?)) {
        return Ok(rt::index(&v_row, &V::Int(2))?);
    }
    return Ok(rt::index(&v_row, &V::Int(1))?);
}
static SIG__the_drink_itself: rt::Sig = rt::Sig { name: "_the_drink_itself", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// What to eat with it.
pub fn _what_it_goes_with(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_row = V::Undef;
    v_row = self::_a_drink(&[v_reading.clone()])?;
    if rt::is_none(&v_row) {
        return Ok(V::None);
    }
    return Ok(rt::index(&v_row, &V::Int(3))?);
}
static SIG__what_it_goes_with: rt::Sig = rt::Sig { name: "_what_it_goes_with", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// Two drinks named in one line: what the difference is.
pub fn _the_difference(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    let mut v_row = V::Undef;
    let mut v_name = V::Undef;
    let mut v_pair = V::Undef;
    let mut v_names = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_rows = V::Undef;
    let mut v_first = V::Undef;
    let mut v_second = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 5 /*   */), &rt::lower(&rt::str(&{ let o30 = rt::get(&v_reading, rt::k(K + 4 /* clean */))?; if rt::truthy(&o30) { o30 } else { { let o29 = rt::get(&v_reading, rt::k(K + 3 /* text */))?; if rt::truthy(&o29) { o29 } else { rt::k(K + 2 /*  */).clone() } } } }))?)?, rt::k(K + 5 /*   */))?;
    v_said = rt::b(B::re_sub, &[rt::k(K + 6 /* [^a-z0-9' ]+ */).clone(), rt::k(K + 5 /*   */).clone(), v_said.clone()], &[])?;
    v_found = V::list(vec![]);
    'l32: for x31 in rt::iter(&rt::g(n::G__DRINKS))? {
        v_row = x31;
        'l34: for x33 in rt::iter(&rt::index(&v_row, &V::Int(0))?)? {
            v_name = x33;
            if rt::contains(&v_said, &rt::add(&rt::add(rt::k(K + 5 /*   */), &v_name)?, rt::k(K + 5 /*   */))?)? {
                let _ = rt::method(&v_found, "append", &[V::tuple(vec![rt::method(&v_said, "index", &[rt::add(&rt::add(rt::k(K + 5 /*   */), &v_name)?, rt::k(K + 5 /*   */))?], &[])?, rt::index(&rt::index(&v_row, &V::Int(0))?, &V::Int(0))?])], &[])?;
                break 'l34;
            }
        }
    }
    let _ = rt::method(&v_found, "sort", &[], &[])?;
    if rt::lt(&V::int(rt::len(&v_found)?), &V::Int(2))? {
        return Ok(V::None);
    }
    v_pair = rt::set(vec![rt::index(&rt::index(&v_found, &V::Int(0))?, &V::Int(1))?, rt::index(&rt::index(&v_found, &V::Int(1))?, &V::Int(1))?])?;
    'l36: for x35 in rt::iter(&rt::method(&rt::g(n::G__DIFFERENCES), "items", &[], &[])?)? {
        let w37 = x35;
        let u37 = rt::unpack(&w37, 2)?;
        v_names = u37[0].clone();
        v_reply = u37[1].clone();
        if rt::le(&v_pair, &rt::b(B::set, &[v_names.clone()], &[])?)? {
            return Ok(v_reply.clone());
        }
    }
    v_rows = { let mut d38 = rt::Dict::default();
    for x39 in rt::iter(&rt::g(n::G__DRINKS))? {
    let v_row = x39;
    let (a38, b38) = (rt::index(&rt::index(&v_row, &V::Int(0))?, &V::Int(0))?, v_row.clone());
    rt::dict_put(&mut d38, a38, b38)?;
    }
V::dict(d38) };
    let p40_0 = rt::get(&v_rows, &rt::index(&rt::index(&v_found, &V::Int(0))?, &V::Int(1))?)?;
    let p40_1 = rt::get(&v_rows, &rt::index(&rt::index(&v_found, &V::Int(1))?, &V::Int(1))?)?;
    v_first = p40_0;
    v_second = p40_1;
    if (rt::is_none(&v_first) || rt::is_none(&v_second)) {
        return Ok(V::None);
    }
    return Ok(rt::add(&rt::add(&rt::index(&v_first, &V::Int(1))?, rt::k(K + 5 /*   */))?, &rt::index(&v_second, &V::Int(1))?)?);
}
static SIG__the_difference: rt::Sig = rt::Sig { name: "_the_difference", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 9).clone());
    rt::gset(n::G__PAIRS, rt::k(K + 10).clone());
    rt::gset(n::G__MEALS, rt::k(K + 11).clone());
    rt::gset(n::G__WEIGHT, rt::k(K + 12).clone());
    rt::gset(n::G__named, rt::def(&SIG__named, vec![], self::_named));
    rt::gset(n::G__wine_pair, rt::def(&SIG__wine_pair, vec![], self::_wine_pair));
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 13 /* wine-with-the-food */).clone(), rt::k(K + 14).clone(), rt::g(n::G__wine_pair), rt::k(K + 15).clone(), V::Int(4), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 16 /* lemonade-and-iced-tea */).clone(), rt::k(K + 17).clone(), rt::k(K + 18).clone(), rt::k(K + 19).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 20 /* mulled-wine */).clone(), rt::k(K + 21).clone(), rt::k(K + 22).clone(), rt::k(K + 23).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 24 /* hot-chocolate */).clone(), rt::k(K + 25).clone(), rt::k(K + 26).clone(), rt::k(K + 27).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 28 /* hard-water */).clone(), rt::k(K + 29).clone(), rt::k(K + 30).clone(), rt::k(K + 31).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 32 /* milk-in-a-coffee */).clone(), rt::k(K + 33).clone(), rt::k(K + 34).clone(), rt::k(K + 35).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 36 /* froth-milk */).clone(), rt::k(K + 37).clone(), rt::k(K + 38).clone(), rt::k(K + 39).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 40 /* tea-types */).clone(), rt::k(K + 41).clone(), rt::k(K + 42).clone(), rt::k(K + 43).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    rt::gset(n::G__DRINKS, rt::k(K + 44).clone());
    rt::gset(n::G__STRENGTH, rt::k(K + 45).clone());
    rt::gset(n::G__ITS_STRENGTH, rt::k(K + 46).clone());
    rt::gset(n::G__how_strong, rt::def(&SIG__how_strong, vec![], self::_how_strong));
    rt::gset(n::G__ITS_TASTE, rt::k(K + 47).clone());
    rt::gset(n::G__ITSELF, rt::k(K + 48).clone());
    rt::gset(n::G__GOES_WITH, rt::k(K + 49).clone());
    rt::gset(n::G__NOT_A_TASTE, rt::k(K + 50).clone());
    rt::gset(n::G__DRINK_NAMES, V::tuple({ let mut l41: Vec<V> = Vec::new();
    for x42 in rt::iter(&rt::g_checked(n::G__DRINKS, "_DRINKS")?)? {
    let v_row = x42;
    for x43 in rt::iter(&rt::index(&v_row, &V::Int(0))?)? {
    let v_name = x43;
    l41.push(v_name.clone());
    }
    }
l41 }));
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G__MY_OWN_CUP, rt::k(K + 51).clone());
    rt::gset(n::G__a_drink, rt::def(&SIG__a_drink, vec![], self::_a_drink));
    rt::gset(n::G__the_drink_taste, rt::def(&SIG__the_drink_taste, vec![], self::_the_drink_taste));
    rt::gset(n::G__the_drink_itself, rt::def(&SIG__the_drink_itself, vec![], self::_the_drink_itself));
    rt::gset(n::G__what_it_goes_with, rt::def(&SIG__what_it_goes_with, vec![], self::_what_it_goes_with));
    rt::gset(n::G__DIFFERENCES, rt::k(K + 52).clone());
    rt::gset(n::G__the_difference, rt::def(&SIG__the_difference, vec![], self::_the_difference));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 53 /* drink-taste */).clone(), V::tuple(vec![rt::g_checked(n::G__DRINK_NAMES, "_DRINK_NAMES")?, rt::g_checked(n::G__ITS_TASTE, "_ITS_TASTE")?]), rt::g(n::G__the_drink_taste), rt::g_checked(n::G__NOT_A_TASTE, "_NOT_A_TASTE")?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 54 /* drink-strength */).clone(), V::tuple(vec![rt::g_checked(n::G__DRINK_NAMES, "_DRINK_NAMES")?, rt::g_checked(n::G__ITS_STRENGTH, "_ITS_STRENGTH")?]), rt::g(n::G__how_strong), rt::g_checked(n::G__NOT_A_TASTE, "_NOT_A_TASTE")?, V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 55 /* drink-what-it-is */).clone(), V::tuple(vec![rt::g_checked(n::G__DRINK_NAMES, "_DRINK_NAMES")?, rt::g_checked(n::G__ITSELF, "_ITSELF")?]), rt::g(n::G__the_drink_itself), rt::g_checked(n::G__NOT_A_TASTE, "_NOT_A_TASTE")?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 56 /* drink-goes-with */).clone(), V::tuple(vec![rt::g_checked(n::G__DRINK_NAMES, "_DRINK_NAMES")?, rt::g_checked(n::G__GOES_WITH, "_GOES_WITH")?]), rt::g(n::G__what_it_goes_with), rt::g_checked(n::G__NOT_A_TASTE, "_NOT_A_TASTE")?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 57 /* drink-difference */).clone(), V::tuple(vec![rt::g_checked(n::G__DRINK_NAMES, "_DRINK_NAMES")?, rt::k(K + 58).clone()]), rt::g(n::G__the_difference), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    init_1()?;
    Ok(())
}
