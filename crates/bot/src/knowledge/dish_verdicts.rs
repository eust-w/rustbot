//! Generated from `bot/knowledge/dish_verdicts.py` by tools/py2rs.py.
//!
//! Whether a whole dish is good for you: "is lasagne healthy", "is pizza bad for you".
//!
//! The nutrition domain answers a food ("is pasta fattening", "how much sugar is in coke") one
//! ingredient at a time, and it does that well. A dish is a different question: lasagne, pizza, a
//! kebab and a roast dinner are several foods on one plate, so the row that answers them has to say
//! what the plate is made of and which part of it is the part to watch. Nothing owned that, so:
//!
//!     is chilli con carne good for you   -> "beyond what I know well, sorry"
//!     is lasagne healthy                 -> "I'm not sure about that one, sorry"
//!     is pizza bad for you               -> the same
//!     is cottage pie healthy             -> the same
//!     is a burger good for you           -> the same
//!     is curry good for you              -> the same
//!     is soup healthy                    -> the same
//!
//! and the ones that did answer answered a food rather than the dish: "is fish and chips healthy"
//! was the oily-fish card, "is pasta bake healthy" the method ("cook the pasta 2 minutes short of
//! the packet"), "is a kebab bad for you" the frying card, "is cheese on toast healthy" the bread
//! card, and "is chilli healthy" told the person that spices are not bad for you.
//!
//! So this is one row keyed on the dish's own name plus a health word, with the verdict as data:
//! what the dish is made of, the one part that adds up, and the swap that keeps it. It stands down
//! where the question is really about a food on the plate ("is chicken good for you" is
//! nutrition's), a portion ("how many calories in a lasagne" is measures'), a method ("how do i
//! make lasagne") or a child, a pet or a pregnancy, which nutrition's own entry wrapper already
//! keeps out.
//!
//! Every dish here is one people ask about in these words; a dish not in the table passes, so the
//! honest hedge is still there for anything this file does not know.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 168;
const K: u32 = 20600;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 14098;
    pub const G_entry: u32 = 14099;
    pub const G__A_STATEMENT_ABOUT_ME: u32 = 14100;
    pub const G__NOT_A_PERSON_OR_PET: u32 = 14101;
    pub const G__PACK_DATE: u32 = 14102;
    pub const G_ANSWERS: u32 = 14103;
    pub const G__HEALTH_ASK: u32 = 14104;
    pub const G_VERDICTS: u32 = 14105;
    pub const G__by_name: u32 = 14106;
    pub const G__dish: u32 = 14107;
    pub const G__names_for_dish: u32 = 14108;
    pub const G__text: u32 = 14109;
    pub const G__name: u32 = 14110;
    pub const G__NAMES: u32 = 14111;
    pub const G__FENCE: u32 = 14112;
    pub const G__fenced: u32 = 14113;
    pub const G__the_dish: u32 = 14114;
    pub const G_ENTRIES: u32 = 14115;
}


/// True when the line is about a child, a pet, a pregnancy, a diet or a pack date.
///
/// The dish name is taken out first, because one of them holds a fence word: "hot dog" said
/// `dog`, so "is a hot dog bad for you" was fenced out of this row and a pet-care row answered
/// it with how a dog cools down. `is that ok for my dog` still fences, because `hot dog` is not
/// in it and `my dog` is.
pub fn _fenced(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_rest = V::Undef;
    let mut v_name = V::Undef;
    v_rest = rt::add(&rt::add(rt::k(K + 0 /*   */), &v_said)?, rt::k(K + 0 /*   */))?;
    'l2: for x1 in rt::iter(&rt::g(n::G__NAMES))? {
        v_name = x1;
        v_rest = rt::method(&rt::method(&v_rest, "replace", &[{ let mut s3 = String::new(); s3.push_str(" "); rt::push_str(&mut s3, &v_name); s3.push_str(" "); V::from(s3) }, rt::k(K + 0 /*   */).clone()], &[])?, "replace", &[{ let mut s4 = String::new(); s4.push_str(" "); rt::push_str(&mut s4, &v_name); s4.push_str("s "); V::from(s4) }, rt::k(K + 0 /*   */).clone()], &[])?;
    }
    return Ok(V::Bool({ let mut r5 = false;
    'g5: for x6 in rt::iter(&rt::g(n::G__FENCE))? {
    let v_word = x6;
    if (rt::contains(&v_rest, &{ let mut s7 = String::new(); s7.push_str(" "); rt::push_str(&mut s7, &v_word); s7.push_str(" "); V::from(s7) })? || rt::contains(&v_rest, &{ let mut s8 = String::new(); s8.push_str(" "); rt::push_str(&mut s8, &v_word); s8.push_str("s "); V::from(s8) })?) { r5 = true; break 'g5; }
    }
r5 }));
}
static SIG__fenced: rt::Sig = rt::Sig { name: "_fenced", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The verdict for the dish the line names, or None when it names none of them.
///
/// The names are read here rather than kept in the key, because a key would have to hold every
/// alias of every dish to reach the row: this way one row answers "is lasagne healthy" and "is
/// a lasagne bad for me", and the reading decides which dish the answer is about.
pub fn _the_dish(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_name = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::b(B::re_sub, &[rt::k(K + 1 /* [^a-z0-9' ]+ */).clone(), rt::k(K + 0 /*   */).clone(), rt::lower(&rt::str(&{ let o9 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o9) { o9 } else { rt::k(K + 2 /*  */).clone() } }))?], &[])?)?, rt::k(K + 0 /*   */))?;
    v_said = rt::b(B::re_sub, &[rt::k(K + 4 /* \\s+ */).clone(), rt::k(K + 0 /*   */).clone(), v_said.clone()], &[])?;
    if rt::truthy(&self::_fenced(&[v_said.clone()])?) {
        return Ok(V::None);
    }
    'l11: for x10 in rt::iter(&rt::g(n::G__NAMES))? {
        v_name = x10;
        if (rt::contains(&v_said, &{ let mut s12 = String::new(); s12.push_str(" "); rt::push_str(&mut s12, &v_name); s12.push_str(" "); V::from(s12) })? || rt::contains(&v_said, &{ let mut s13 = String::new(); s13.push_str(" "); rt::push_str(&mut s13, &v_name); s13.push_str("s "); V::from(s13) })?) {
            return Ok(rt::index(&rt::index(&rt::g(n::G_VERDICTS), &rt::index(&rt::g(n::G__by_name), &v_name)?)?, &V::Int(1))?);
        }
    }
    return Ok(V::None);
}
static SIG__the_dish: rt::Sig = rt::Sig { name: "_the_dish", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G__A_STATEMENT_ABOUT_ME, rt::import_from(crate::knowledge::nutrition::ID, "_A_STATEMENT_ABOUT_ME")?);
    rt::gset(n::G__NOT_A_PERSON_OR_PET, rt::import_from(crate::knowledge::nutrition::ID, "_NOT_A_PERSON_OR_PET")?);
    rt::gset(n::G__PACK_DATE, rt::import_from(crate::knowledge::nutrition::ID, "_PACK_DATE")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 5).clone());
    rt::gset(n::G__HEALTH_ASK, rt::k(K + 6).clone());
    rt::gset(n::G_VERDICTS, rt::k(K + 7).clone());
    rt::gset(n::G__by_name, V::dict(rt::Dict::default()));
    'l16: for x15 in rt::iter(&rt::method(&rt::g_checked(n::G_VERDICTS, "VERDICTS")?, "items", &[], &[])?)? {
        let w17 = x15;
        let u17 = rt::unpack(&w17, 2)?;
        rt::gset(n::G__dish, u17[0].clone());
        let w18 = u17[1].clone();
        let u18 = rt::unpack(&w18, 2)?;
        rt::gset(n::G__names_for_dish, u18[0].clone());
        rt::gset(n::G__text, u18[1].clone());
        'l20: for x19 in rt::iter(&rt::g_checked(n::G__names_for_dish, "_names_for_dish")?)? {
            rt::gset(n::G__name, x19);
            let _ = rt::method(&rt::g_checked(n::G__by_name, "_by_name")?, "setdefault", &[rt::g_checked(n::G__name, "_name")?, rt::g_checked(n::G__dish, "_dish")?], &[])?;
        }
    }
    rt::gset(n::G__NAMES, rt::b(B::sorted, &[rt::g_checked(n::G__by_name, "_by_name")?], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["name"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_name = a[0].clone();
    Ok(V::tuple(vec![rt::neg(&V::int(rt::len(&rt::split(&v_name)?)?))?, rt::neg(&V::int(rt::len(&v_name)?))?]))
}) })])?);
    rt::gset(n::G__FENCE, rt::add(&rt::add(&rt::b(B::tuple, &[rt::g_checked(n::G__NOT_A_PERSON_OR_PET, "_NOT_A_PERSON_OR_PET")?], &[])?, &rt::b(B::tuple, &[rt::g_checked(n::G__A_STATEMENT_ABOUT_ME, "_A_STATEMENT_ABOUT_ME")?], &[])?)?, &rt::b(B::tuple, &[rt::g_checked(n::G__PACK_DATE, "_PACK_DATE")?], &[])?)?);
    rt::gset(n::G__fenced, rt::def(&SIG__fenced, vec![], self::_fenced));
    rt::gset(n::G__the_dish, rt::def(&SIG__the_dish, vec![], self::_the_dish));
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 8 /* dish-is-it-good-for-you */).clone(), V::tuple(vec![rt::b(B::tuple, &[rt::g_checked(n::G__NAMES, "_NAMES")?], &[])?, rt::g_checked(n::G__HEALTH_ASK, "_HEALTH_ASK")?]), rt::g(n::G__the_dish), rt::k(K + 9).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
