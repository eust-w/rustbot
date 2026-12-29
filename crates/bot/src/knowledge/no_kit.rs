//! Generated from `bot/knowledge/no_kit.py` by tools/py2rs.py.
//!
//! The kit you haven't got: what to use instead of the thing that is not in the drawer.
//!
//! The answers lane owns this domain. A cook or a householder who has started a job and found the
//! tool missing asks one thing in a dozen shapes - "i dont have a colander", "what if i only have
//! plain flour", "no sieve what can i do", "what can i use instead of a tin opener", "can i make do
//! without a whisk" - so the shape of the ask is one shared tuple (NO_KIT_ASK below) and the thing
//! that is missing is the row's own key.
//!
//! Why the rows are keyed on the thing and not on the job: the answer to "no colander" is the same
//! answer while the pasta, the potatoes or the berries are in the water, so the words in the reply
//! speak about the tool's job rather than about one dish. That also keeps the table small: one line
//! per tool answers every dish it is used for.
//!
//! What must not reach the table, and is in NOT_A_SHORTAGE:
//!
//! * a tool that is broken rather than missing - "my hoover has stopped working" is a repair
//!   question, and telling somebody to sweep instead is not the answer they asked for;
//! * a tool that is being cleaned, stored, bought or chosen - "which hoover should i buy", "how do
//!   i clean a mop";
//! * a question about the thing itself - "how long do you boil an egg in a colander" is not a
//!   thing, but "what is a colander for" is, and the explanation is a different answer.
//!
//! None of the rows is a bodge that trades a small risk for a real one: the ladder row says to
//! borrow a ladder rather than stand on a chair, because a fall is not an everyday inconvenience.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 228;
const K: u32 = 39561;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 19425;
    pub const G_entry: u32 = 19426;
    pub const G_SWAP_ASK: u32 = 19427;
    pub const G_ANSWERS: u32 = 19428;
    pub const G_NO_KIT_ASK: u32 = 19429;
    pub const G_NOT_A_SHORTAGE: u32 = 19430;
    pub const G_STAND_IN: u32 = 19431;
    pub const G__words: u32 = 19432;
    pub const G__the_word_for: u32 = 19433;
    pub const G__no_kit: u32 = 19434;
    pub const G__WITHOUT_A_MANNER: u32 = 19435;
    pub const G__A_TOOL_IS_STILL_MISSING: u32 = 19436;
    pub const G__is_a_shortage: u32 = 19437;
    pub const G_ENTRIES: u32 = 19438;
}


/// The line's words, in whatever shape the understanding engine handed them over.
pub fn _words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_text = V::Undef;
    v_words = rt::get(&{ let o2 = v_reading.clone(); if rt::truthy(&o2) { o2 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 0 /* words */))?;
    if rt::isa(&v_words, &[B::list, B::tuple]) {
        return Ok(V::list({ let mut l3: Vec<V> = Vec::new();
        for x4 in rt::iter(&v_words)? {
        let v_word = x4;
        l3.push(rt::lower(&rt::str(&v_word))?);
        }
l3 }));
    }
    v_text = rt::lower(&rt::str(&{ let o5 = rt::get(&{ let o7 = v_reading.clone(); if rt::truthy(&o7) { o7 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o5) { o5 } else { rt::k(K + 1 /*  */).clone() } }))?;
    return Ok(rt::split(&v_text)?);
}
static SIG__words: rt::Sig = rt::Sig { name: "_words", params: &["reading"], positional: 1, vararg: false, kwarg: false };

/// The name to say in the reply: the person's own word when they used a variant of it.
pub fn _the_word_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_row = a[0].clone();
    return Ok(rt::index(&v_row, &V::Int(0))?);
}
static SIG__the_word_for: rt::Sig = rt::Sig { name: "_the_word_for", params: &["row"], positional: 1, vararg: false, kwarg: false };

/// What stands in for the tool the line is missing, or "" when it names none.
///
/// The longest name wins, the way a cook would read it: "potato masher" is the masher and not
/// a potato, and a "loaf tin" is the tin and not the bread. The reply names the tool back to the
/// person only when it is a one-word tool, because "a clean tea towel, or the pan's own lid" is
/// the answer to "no colander" without repeating the word.
pub fn _no_kit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_words = V::Undef;
    let mut v_best = V::Undef;
    let mut v_row = V::Undef;
    let mut v_name = V::Undef;
    v_text = rt::add(&rt::add(rt::k(K + 3 /*   */), &rt::lower(&rt::str(&{ let o8 = rt::get(&{ let o10 = v_reading.clone(); if rt::truthy(&o10) { o10 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o8) { o8 } else { rt::k(K + 1 /*  */).clone() } }))?)?, rt::k(K + 3 /*   */))?;
    v_words = rt::b(B::set, &[self::_words(&[v_reading.clone()])?], &[])?;
    v_best = V::None;
    'l12: for x11 in rt::iter(&rt::g(n::G_STAND_IN))? {
        v_row = x11;
        'l14: for x13 in rt::iter(&rt::add(&V::tuple(vec![rt::index(&v_row, &V::Int(0))?]), &rt::index(&v_row, &V::Int(1))?)?)? {
            v_name = x13;
            if rt::contains(&v_name, rt::k(K + 3 /*   */))? {
                if (rt::contains(&v_text, &v_name)? && (rt::is_none(&v_best) || rt::gt(&V::int(rt::len(&v_name)?), &rt::index(&v_best, &V::Int(0))?)?)) {
                    v_best = V::tuple(vec![V::int(rt::len(&v_name)?), v_row.clone()]);
                }
            } else {
                if (rt::contains(&v_words, &v_name)? && (rt::is_none(&v_best) || rt::gt(&V::int(rt::len(&v_name)?), &rt::index(&v_best, &V::Int(0))?)?)) {
                    v_best = V::tuple(vec![V::int(rt::len(&v_name)?), v_row.clone()]);
                }
            }
        }
    }
    if rt::is_none(&v_best) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    return Ok(rt::index(&rt::index(&v_best, &V::Int(1))?, &V::Int(2))?);
}
static SIG__no_kit: rt::Sig = rt::Sig { name: "_no_kit", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// True when the line is about a tool that is not there, so the table may answer it.
pub fn _is_a_shortage(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_manners = V::Undef;
    v_text = rt::add(&rt::add(rt::k(K + 3 /*   */), &rt::lower(&rt::str(&{ let o15 = rt::get(&{ let o17 = v_reading.clone(); if rt::truthy(&o17) { o17 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o15) { o15 } else { rt::k(K + 1 /*  */).clone() } }))?)?, rt::k(K + 3 /*   */))?;
    v_manners = V::list({ let mut l18: Vec<V> = Vec::new();
    for x19 in rt::iter(&rt::method(&rt::g(n::G__WITHOUT_A_MANNER), "finditer", &[v_text.clone()], &[])?)? {
    let v_match = x19;
    l18.push(rt::method(&v_match, "group", &[V::Int(1)], &[])?);
    }
l18 });
    if !rt::truthy(&v_manners) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!{ let mut r20 = true;
    'g20: for x21 in rt::iter(&v_manners)? {
    let v_word = x21;
    if !!rt::contains(&rt::g(n::G__A_TOOL_IS_STILL_MISSING), &v_word)? { r20 = false; break 'g20; }
    }
r20 }));
}
static SIG__is_a_shortage: rt::Sig = rt::Sig { name: "_is_a_shortage", params: &["reading"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_SWAP_ASK, rt::import_from(crate::knowledge::swaps::ID, "SWAP_ASK")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 4).clone());
    rt::gset(n::G_NO_KIT_ASK, rt::add(&rt::g_checked(n::G_SWAP_ASK, "SWAP_ASK")?, rt::k(K + 5))?);
    rt::gset(n::G_NOT_A_SHORTAGE, rt::k(K + 6).clone());
    rt::gset(n::G_STAND_IN, rt::k(K + 7).clone());
    rt::gset(n::G__words, rt::def(&SIG__words, vec![], self::_words));
    rt::gset(n::G__the_word_for, rt::def(&SIG__the_word_for, vec![], self::_the_word_for));
    rt::gset(n::G__no_kit, rt::def(&SIG__no_kit, vec![], self::_no_kit));
    rt::gset(n::G__WITHOUT_A_MANNER, rt::pattern(rt::k(K + 8 /* \\bwithout\\s+(?:\\w+ly\\s+)?([a-z]+ing)\\b */), &V::Int(0))?);
    rt::gset(n::G__A_TOOL_IS_STILL_MISSING, rt::b(B::frozenset, &[rt::k(K + 9).clone()], &[])?);
    rt::gset(n::G__is_a_shortage, rt::def(&SIG__is_a_shortage, vec![], self::_is_a_shortage));
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 10 /* no-kit */).clone(), V::tuple(vec![V::tuple({ let mut l22: Vec<V> = Vec::new();
    for x23 in rt::iter(&rt::g_checked(n::G_STAND_IN, "STAND_IN")?)? {
    let v_row = x23;
    for x24 in rt::iter(&rt::index(&v_row, &V::Int(1))?)? {
    let v_name = x24;
    l22.push(v_name.clone());
    }
    }
l22 }), rt::g_checked(n::G_NO_KIT_ASK, "NO_KIT_ASK")?]), rt::g(n::G__no_kit), rt::g_checked(n::G_NOT_A_SHORTAGE, "NOT_A_SHORTAGE")?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__is_a_shortage), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
