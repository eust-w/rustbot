//! Generated from `bot/knowledge/picking.py` by tools/py2rs.py.
//!
//! Which one to buy: the variety of an everyday ingredient for the job in hand.
//!
//! "which potatoes are best for mash", "what rice should i use for a risotto", "which cheese for
//! pizza" are not cooking-method questions and not recipe questions, and the bot had no answer for
//! any of them: on main all twelve lines measured either got the method card for the ingredient
//! ("Boil them in salted water: 15 to 20 minutes ..."), a recipe for a dish nobody asked about
//! ("How about mushrooms on toast ..."), or the punt ("I'm not sure about that one, sorry"). A
//! person choosing in a shop wants one thing - the name of the variety - so that is the first
//! sentence of every row here.
//!
//! One domain of its own so that its ingredient names do not change how rare a word is inside
//! another domain's keys (lookup.entries points that out: a new domain may not take a point away
//! from an entry somewhere else).
//!
//! The shape of the family, rather than a list of lines: the key is the ingredient, and the line
//! must be *choosing* one - `which`, `what sort of`, `best for`, `should i get`. A method line
//! ("how do i boil potatoes") and a portion line ("how many potatoes per person") fail the guard
//! and keep the rows that answer them. The use decides the variety, so each row is one table of
//! (kind of job -> variety and why) and a plain "which potatoes are best" gets the split.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 246;
const K: u32 = 42574;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 20354;
    pub const G_entry: u32 = 20355;
    pub const G_ANSWERS: u32 = 20356;
    pub const G__CHOOSING: u32 = 20357;
    pub const G__NOT_A_CHOICE: u32 = 20358;
    pub const G__line: u32 = 20359;
    pub const G__names_pattern: u32 = 20360;
    pub const G__A_FLOURY_OR_WAXY: u32 = 20361;
    pub const G__potato_kind_is_named: u32 = 20362;
    pub const G__chooser: u32 = 20363;
    pub const G_choosing: u32 = 20364;
    pub const G__pick: u32 = 20365;
    pub const G__POTATO: u32 = 20366;
    pub const G__APPLE: u32 = 20367;
    pub const G__ONION: u32 = 20368;
    pub const G__TOMATO: u32 = 20369;
    pub const G__RICE: u32 = 20370;
    pub const G__MUSHROOM: u32 = 20371;
    pub const G__CHEESE: u32 = 20372;
    pub const G__FISH: u32 = 20373;
    pub const G__BEEF: u32 = 20374;
    pub const G__FLOUR: u32 = 20375;
    pub const G__CHOCOLATE: u32 = 20376;
    pub const G__LAMB: u32 = 20377;
    pub const G__CHOOSE_WORDS: u32 = 20378;
    pub const G_ENTRIES: u32 = 20379;
}


/// The repaired line, lower case, with a space at each end, for a whole-word search.
pub fn _line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = { let o2 = rt::get(&v_understood, rt::k(K + 2 /* plain */))?; if rt::truthy(&o2) { o2 } else { { let o1 = rt::get(&v_understood, rt::k(K + 1 /* clean */))?; if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } } } };
    return Ok(rt::add(&rt::add(rt::k(K + 3 /*   */), &rt::lower(&rt::str(&v_text))?)?, rt::k(K + 3 /*   */))?);
}
static SIG__line: rt::Sig = rt::Sig { name: "_line", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The ingredient words as one alternation, longest first so "plum tomatoes" wins.
pub fn _names_pattern(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_names = a[0].clone();
    return Ok(rt::join(rt::k(K + 4 /* | */), { let mut l3: Vec<V> = Vec::new();
    for x4 in rt::iter(&rt::b(B::sorted, &[v_names.clone()], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
    let v_n = x4;
    l3.push(rt::b(B::re_escape, &[v_n.clone()], &[])?);
    }
l3 })?);
}
static SIG__names_pattern: rt::Sig = rt::Sig { name: "_names_pattern", params: &["names"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks which sort of potato, by the chooser or by the sort's own word.
pub fn _potato_kind_is_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    if rt::truthy(&rt::call(&self::_chooser(&[rt::k(K + 5).clone()])?, &[v_understood.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_said = rt::str(&{ let o6 = rt::get(&v_understood, rt::k(K + 6 /* text */))?; if rt::truthy(&o6) { o6 } else { { let o5 = rt::get(&v_understood, rt::k(K + 1 /* clean */))?; if rt::truthy(&o5) { o5 } else { rt::k(K + 0 /*  */).clone() } } } });
    if !rt::truthy(&v_said) {
        v_said = rt::join(rt::k(K + 3 /*   */), { let mut l7: Vec<V> = Vec::new();
        for x8 in rt::iter(&{ let o9 = rt::get(&v_understood, rt::k(K + 8 /* words */))?; if rt::truthy(&o9) { o9 } else { rt::k(K + 7).clone() } })? {
        let v_word = x8;
        l7.push(rt::str(&v_word));
        }
l7 })?;
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__A_FLOURY_OR_WAXY), "search", &[v_said.clone()], &[])?) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 9 /* \\bpotato */).clone(), v_said.clone(), V::Int(2)], &[])?))));
}
static SIG__potato_kind_is_named: rt::Sig = rt::Sig { name: "_potato_kind_is_named", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// A guard: the choosing word has to be about *this* ingredient.
///
/// "which knife should i use for chopping an onion" and "which oil for roast potatoes" hold a
/// choosing word, an ingredient and a use, and both are about the knife and the oil. So the
/// choice has to be attached to the ingredient - "which potatoes", "what sort of potatoes",
/// "potatoes ... should i use", "potatoes are best for" - and a word in between is a different
/// subject. A method, a portion or a health question is turned away whatever the word order.
pub fn _chooser(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_names = a[0].clone();
    let mut v_ingredient = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_cut = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_trail = V::Undef;
    let mut v_kinds = V::Undef;
    let mut v_guard = V::Undef;
    v_ingredient = self::_names_pattern(&[v_names.clone()])?;
    v_lead = rt::b(B::re_compile, &[rt::add(&rt::add(rt::k(K + 10), &v_ingredient)?, rt::k(K + 11 /* )\\b */))?], &[])?;
    v_cut = rt::b(B::re_compile, &[rt::add(&rt::add(rt::k(K + 12), &v_ingredient)?, rt::k(K + 11 /* )\\b */))?], &[])?;
    v_bare = rt::b(B::re_compile, &[rt::add(&rt::add(rt::k(K + 13 /* \\bwhat\\s+(the\\s+)?( */), &v_ingredient)?, rt::k(K + 14 /* )\\b[^.!?]{0,15}?\\bfor\\b */))?], &[])?;
    v_trail = rt::b(B::re_compile, &[rt::add(&rt::add(rt::k(K + 15 /* \\b( */), &v_ingredient)?, rt::k(K + 16))?], &[])?;
    v_kinds = rt::b(B::re_compile, &[rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 17), &v_ingredient)?, rt::k(K + 18 /* )\\b|\\b(?:what|which)\\s+( */))?, &v_ingredient)?, rt::k(K + 19))?], &[])?;
    v_guard = { static SIG: rt::Sig = rt::Sig { name: "guard", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_bare = v_bare.clone(); let v_cut = v_cut.clone(); let v_kinds = v_kinds.clone(); let v_lead = v_lead.clone(); let v_trail = v_trail.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = self::_line(&[v_understood.clone()])?;
    if rt::truthy(&rt::method(&rt::g(n::G__NOT_A_CHOICE), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&v_lead, "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&v_cut, "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&v_bare, "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&v_trail, "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&v_kinds, "search", &[v_text.clone()], &[])?))));
}) };
    return Ok(v_guard.clone());
}
static SIG__chooser: rt::Sig = rt::Sig { name: "_chooser", params: &["names"], positional: 1, vararg: false, kwarg: false };

/// True when the line choosing a variety of one of these ingredients.
///
/// `cooking.meal` asks this before it offers a dish: "what flour should i use for bread" holds
/// two pantry ingredients, so the what-can-I-make-with table answered it with a pancake recipe.
/// A line that is choosing a kind is not asking what to cook with it.
pub fn choosing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(V::Bool({ let mut r10 = false;
    'g10: for x11 in rt::iter(&rt::g(n::G_ENTRIES))? {
    let v_e = x11;
    if rt::truthy(&rt::method(&v_e, "guard", &[v_understood.clone()], &[])?) { r10 = true; break 'g10; }
    }
r10 }));
}
static SIG_choosing: rt::Sig = rt::Sig { name: "choosing", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// A reply built from a (pattern -> sentence) table: the first use named wins.
pub fn _pick(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_rows = a[0].clone();
    let mut v_default = a[1].clone();
    let mut v_reply = V::Undef;
    v_reply = { static SIG: rt::Sig = rt::Sig { name: "reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; let v_default = v_default.clone(); let v_rows = v_rows.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_said = V::Undef;
    v_text = self::_line(&[v_understood.clone()])?;
    'l13: for x12 in rt::iter(&v_rows)? {
        let w14 = x12;
        let u14 = rt::unpack(&w14, 2)?;
        v_pattern = u14[0].clone();
        v_said = u14[1].clone();
        if rt::truthy(&rt::b(B::re_search, &[v_pattern.clone(), v_text.clone()], &[])?) {
            return Ok(v_said.clone());
        }
    }
    return Ok(v_default.clone());
}) };
    return Ok(v_reply.clone());
}
static SIG__pick: rt::Sig = rt::Sig { name: "_pick", params: &["rows", "default"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 20).clone());
    rt::gset(n::G__CHOOSING, rt::pattern(rt::k(K + 21), &V::Int(0))?);
    rt::gset(n::G__NOT_A_CHOICE, rt::pattern(rt::k(K + 22), &V::Int(0))?);
    rt::gset(n::G__line, rt::def(&SIG__line, vec![], self::_line));
    rt::gset(n::G__names_pattern, rt::def(&SIG__names_pattern, vec![], self::_names_pattern));
    rt::gset(n::G__A_FLOURY_OR_WAXY, rt::pattern(rt::k(K + 23 /* \\b(?:floury|waxy|fluffy)\\b */), &V::Int(2))?);
    rt::gset(n::G__potato_kind_is_named, rt::def(&SIG__potato_kind_is_named, vec![], self::_potato_kind_is_named));
    rt::gset(n::G__chooser, rt::def(&SIG__chooser, vec![], self::_chooser));
    rt::gset(n::G_choosing, rt::def(&SIG_choosing, vec![], self::choosing));
    rt::gset(n::G__pick, rt::def(&SIG__pick, vec![], self::_pick));
    rt::gset(n::G__POTATO, rt::k(K + 24).clone());
    rt::gset(n::G__APPLE, rt::k(K + 25).clone());
    rt::gset(n::G__ONION, rt::k(K + 26).clone());
    rt::gset(n::G__TOMATO, rt::k(K + 27).clone());
    rt::gset(n::G__RICE, rt::k(K + 28).clone());
    rt::gset(n::G__MUSHROOM, rt::k(K + 29).clone());
    rt::gset(n::G__CHEESE, rt::k(K + 30).clone());
    rt::gset(n::G__FISH, rt::k(K + 31).clone());
    rt::gset(n::G__BEEF, rt::k(K + 32).clone());
    rt::gset(n::G__FLOUR, rt::k(K + 33).clone());
    rt::gset(n::G__CHOCOLATE, rt::k(K + 34).clone());
    rt::gset(n::G__LAMB, rt::k(K + 35).clone());
    rt::gset(n::G__CHOOSE_WORDS, rt::k(K + 36).clone());
    rt::gset(n::G_ENTRIES, V::tuple(vec![crate::knowledge::lookup::entry(&[rt::k(K + 37 /* pick-potato */).clone(), V::tuple(vec![rt::k(K + 5).clone(), rt::add(&rt::g_checked(n::G__CHOOSE_WORDS, "_CHOOSE_WORDS")?, rt::k(K + 38))?]), self::_pick(&[rt::g_checked(n::G__POTATO, "_POTATO")?, rt::k(K + 39).clone()])?, rt::k(K + 40).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__potato_kind_is_named), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 41 /* pick-apple */).clone(), V::tuple(vec![rt::k(K + 42).clone(), rt::g_checked(n::G__CHOOSE_WORDS, "_CHOOSE_WORDS")?]), self::_pick(&[rt::g_checked(n::G__APPLE, "_APPLE")?, rt::k(K + 43).clone()])?, rt::k(K + 44).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), self::_chooser(&[rt::k(K + 42).clone()])?, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 45 /* pick-onion */).clone(), V::tuple(vec![rt::k(K + 46).clone(), rt::g_checked(n::G__CHOOSE_WORDS, "_CHOOSE_WORDS")?]), self::_pick(&[rt::g_checked(n::G__ONION, "_ONION")?, rt::k(K + 47).clone()])?, rt::k(K + 48).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), self::_chooser(&[rt::k(K + 46).clone()])?, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 49 /* pick-tomato */).clone(), V::tuple(vec![rt::k(K + 50).clone(), rt::g_checked(n::G__CHOOSE_WORDS, "_CHOOSE_WORDS")?]), self::_pick(&[rt::g_checked(n::G__TOMATO, "_TOMATO")?, rt::k(K + 51).clone()])?, rt::k(K + 52).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), self::_chooser(&[rt::k(K + 50).clone()])?, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 53 /* pick-rice */).clone(), V::tuple(vec![rt::k(K + 54).clone(), rt::g_checked(n::G__CHOOSE_WORDS, "_CHOOSE_WORDS")?]), self::_pick(&[rt::g_checked(n::G__RICE, "_RICE")?, rt::k(K + 55).clone()])?, rt::k(K + 56).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), self::_chooser(&[rt::k(K + 54).clone()])?, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 57 /* pick-mushroom */).clone(), V::tuple(vec![rt::k(K + 58).clone(), rt::g_checked(n::G__CHOOSE_WORDS, "_CHOOSE_WORDS")?]), self::_pick(&[rt::g_checked(n::G__MUSHROOM, "_MUSHROOM")?, rt::k(K + 59).clone()])?, rt::k(K + 60).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), self::_chooser(&[rt::k(K + 58).clone()])?, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 61 /* pick-cheese */).clone(), V::tuple(vec![rt::k(K + 62).clone(), rt::g_checked(n::G__CHOOSE_WORDS, "_CHOOSE_WORDS")?]), self::_pick(&[rt::g_checked(n::G__CHEESE, "_CHEESE")?, rt::k(K + 63).clone()])?, rt::k(K + 64).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), self::_chooser(&[rt::k(K + 62).clone()])?, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 65 /* pick-fish */).clone(), V::tuple(vec![rt::k(K + 66).clone(), rt::g_checked(n::G__CHOOSE_WORDS, "_CHOOSE_WORDS")?]), self::_pick(&[rt::g_checked(n::G__FISH, "_FISH")?, rt::k(K + 67).clone()])?, rt::k(K + 68).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), self::_chooser(&[rt::k(K + 66).clone()])?, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 69 /* pick-flour */).clone(), V::tuple(vec![rt::k(K + 70).clone(), rt::g_checked(n::G__CHOOSE_WORDS, "_CHOOSE_WORDS")?]), self::_pick(&[rt::g_checked(n::G__FLOUR, "_FLOUR")?, rt::k(K + 71).clone()])?, rt::k(K + 72).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), self::_chooser(&[rt::k(K + 70).clone()])?, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 73 /* pick-chocolate */).clone(), V::tuple(vec![rt::k(K + 74).clone(), rt::g_checked(n::G__CHOOSE_WORDS, "_CHOOSE_WORDS")?]), self::_pick(&[rt::g_checked(n::G__CHOCOLATE, "_CHOCOLATE")?, rt::k(K + 75).clone()])?, rt::k(K + 76).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), self::_chooser(&[rt::k(K + 74).clone()])?, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 77 /* pick-lamb */).clone(), V::tuple(vec![rt::k(K + 78).clone(), rt::g_checked(n::G__CHOOSE_WORDS, "_CHOOSE_WORDS")?]), self::_pick(&[rt::g_checked(n::G__LAMB, "_LAMB")?, rt::k(K + 79).clone()])?, rt::k(K + 80).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), self::_chooser(&[rt::k(K + 78).clone()])?, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 81 /* pick-beef */).clone(), V::tuple(vec![rt::k(K + 82).clone(), rt::g_checked(n::G__CHOOSE_WORDS, "_CHOOSE_WORDS")?]), self::_pick(&[rt::g_checked(n::G__BEEF, "_BEEF")?, rt::k(K + 83).clone()])?, rt::k(K + 84).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), self::_chooser(&[rt::k(K + 82).clone()])?, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
