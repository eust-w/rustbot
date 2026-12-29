//! Generated from `bot/memory/whathurts.py` by tools/py2rs.py.
//!
//! The part of them that hurts, and which one it is.
//!
//! The store keeps one complaint of the person's in ``user["hurts"]`` (the part, the side, the place
//! on it, and the part a put-right came from). These readers answer the lines about it. They live
//! here rather than in ``bot/modules/memory_store.py`` because that file is at the 1 MiB cap the
//! world enforces and a reader added to it cannot be submitted.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 396;
const K: u32 = 65503;

/// Where this module keeps its names.
pub mod n {
    pub const G_random: u32 = 31877;
    pub const G_re: u32 = 31878;
    pub const G_extract: u32 = 31879;
    pub const G_last_user: u32 = 31880;
    pub const G_quote_said: u32 = 31881;
    pub const G_BODY_PARTS: u32 = 31882;
    pub const G_BODY_PART: u32 = 31883;
    pub const G_WHICH_PART: u32 = 31884;
    pub const G_AFTER_WHICH_ONE: u32 = 31885;
    pub const G_A_SIDE_TAIL: u32 = 31886;
    pub const G_HURTING_ASK: u32 = 31887;
    pub const G__vary: u32 = 31888;
    pub const G_which_one_is_a_side: u32 = 31889;
    pub const G_before: u32 = 31890;
    pub const G_after: u32 = 31891;
    pub const G_ASKED_ABOUT_A_PART: u32 = 31892;
    pub const G__a_question_about_a_part: u32 = 31893;
    pub const G_what_is_hurting_reply: u32 = 31894;
    pub const G_the_part_asked: u32 = 31895;
}


/// pick(), but over the whole reply: a lead-in and a body put together can repeat a line
/// the bot said, even when the pieces on their own do not.
pub fn _vary(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_options = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_recent = V::Undef;
    let mut v_fresh = V::Undef;
    v_turns = { let o1 = rt::get(&v_memory, rt::k(K + 0 /* turns */))?; if rt::truthy(&o1) { o1 } else { V::list(vec![]) } };
    v_recent = V::set({ let mut t2 = rt::Set::default();
    for x3 in rt::iter(&rt::slice(&v_turns, &V::Int(-5), &V::None, &V::None)?)? {
    let v_t = x3;
    let y2 = rt::get(&v_t, rt::k(K + 1 /* bot */))?;
    rt::set_put(&mut t2, y2)?;
    }
t2 });
    v_fresh = { let o4 = V::list({ let mut l5: Vec<V> = Vec::new();
    for x6 in rt::iter(&v_options)? {
    let v_o = x6;
    if !!rt::contains(&v_recent, &v_o)? { continue; }
    l5.push(v_o.clone());
    }
l5 }); if rt::truthy(&o4) { o4 } else { rt::b(B::list, &[v_options.clone()], &[])? } };
    return Ok(rt::method(&rt::b(B::random_Random, &[V::int(rt::len(&v_turns)?)], &[])?, "choice", &[v_fresh.clone()], &[])?);
}
static SIG__vary: rt::Sig = rt::Sig { name: "_vary", params: &["options", "memory"], positional: 2, vararg: false, kwarg: false };

/// False when "which one" is the whole of a question about choosing, not about a side.
pub fn which_one_is_a_side(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_low = a[0].clone();
    let mut v_found = V::Undef;
    v_found = rt::method(&rt::g(n::G_AFTER_WHICH_ONE), "search", &[v_low.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::truthy(&V::list({ let mut l7: Vec<V> = Vec::new();
    for x8 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 2 /* [a-z']+ */).clone(), rt::lower(&rt::method(&v_found, "group", &[V::Int(1)], &[])?)?], &[])?)? {
    let v_word = x8;
    if !!rt::contains(&rt::g(n::G_A_SIDE_TAIL), &v_word)? { continue; }
    l7.push(v_word.clone());
    }
l7 }))));
}
static SIG_which_one_is_a_side: rt::Sig = rt::Sig { name: "which_one_is_a_side", params: &["low"], positional: 1, vararg: false, kwarg: false };

/// The part the store holds before this line is read, carried across ``observe``.
pub fn before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_held = V::Undef;
    v_held = { let o10 = rt::get(&{ let o12 = rt::get(&v_memory, rt::k(K + 3 /* user */))?; if rt::truthy(&o12) { o12 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* hurts */))?; if rt::truthy(&o10) { o10 } else { V::dict(rt::Dict::default()) } };
    return Ok(if rt::isa(&v_held, &[B::dict]) { rt::str(&{ let o13 = rt::get(&v_held, rt::k(K + 6 /* part */))?; if rt::truthy(&o13) { o13 } else { rt::k(K + 5 /*  */).clone() } }) } else { rt::k(K + 5 /*  */).clone() });
}
static SIG_before: rt::Sig = rt::Sig { name: "before", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// A part named where another was held is a put-right, not a second ache.
pub fn after(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_held_before = a[1].clone();
    let mut v_held = V::Undef;
    v_held = rt::get(&{ let o15 = rt::get(&v_memory, rt::k(K + 3 /* user */))?; if rt::truthy(&o15) { o15 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* hurts */))?;
    if (rt::isa(&v_held, &[B::dict]) && rt::truthy(&v_held_before) && !rt::eq(&rt::str(&{ let o16 = rt::get(&v_held, rt::k(K + 6 /* part */))?; if rt::truthy(&o16) { o16 } else { rt::k(K + 5 /*  */).clone() } }), &v_held_before)) {
        let w17 = v_held_before.clone();
        rt::set_index(&v_held, rt::k(K + 7 /* was */), w17)?;
    }
    Ok(V::None)
}
static SIG_after: rt::Sig = rt::Sig { name: "after", params: &["memory", "held_before"], positional: 2, vararg: false, kwarg: false };

pub fn _a_question_about_a_part(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_ASKED_ABOUT_A_PART), "search", &[rt::str(&{ let o18 = v_line.clone(); if rt::truthy(&o18) { o18 } else { rt::k(K + 5 /*  */).clone() } })], &[])?)));
}
static SIG__a_question_about_a_part: rt::Sig = rt::Sig { name: "_a_question_about_a_part", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// "what did i say was hurting": the part the store holds now, not an older line quoted.
pub fn what_is_hurting_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_low = a[1].clone();
    let mut v_held = V::Undef;
    let mut v_previous = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_what = V::Undef;
    let mut v_part = V::Undef;
    let mut v_was = V::Undef;
    let mut v_side = V::Undef;
    let mut v_one = V::Undef;
    let mut v_verb = V::Undef;
    if (!rt::truthy(&rt::method(&rt::g(n::G_HURTING_ASK), "search", &[v_low.clone()], &[])?) || !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 8 /* \\bsa(?:y|id)\\b|\\bwhat .*\\b(?:hurt|sore|pain)\\b */).clone(), v_low.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_held = rt::get(&{ let o20 = rt::get(&v_memory, rt::k(K + 3 /* user */))?; if rt::truthy(&o20) { o20 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* hurts */))?;
    if (!rt::isa(&v_held, &[B::dict]) || !rt::truthy(&rt::get(&v_held, rt::k(K + 6 /* part */))?)) {
        v_previous = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::str(&{ let o21 = crate::memory::last_user(&[v_memory.clone(), V::Int(1)])?; if rt::truthy(&o21) { o21 } else { rt::k(K + 5 /*  */).clone() } }))?], &[])?;
        if rt::truthy(&self::_a_question_about_a_part(&[v_previous.clone()])?) {
            v_asked = rt::method(&rt::g(crate::memory::facts::n::G_BODY_PART), "search", &[rt::lower(&v_previous)?], &[])?;
            v_what = if rt::truthy(&v_asked) { rt::lower(&rt::method(&v_asked, "group", &[V::Int(1)], &[])?)? } else { rt::k(K + 10 /* it */).clone() };
            return Ok(self::_vary(&[V::list(vec![rt::add(&rt::add(rt::k(K + 11 /* You asked about a sore  */), &v_what)?, rt::k(K + 12 /*  - you haven't told me about anything of your own hurting. */))?, rt::add(&rt::add(rt::k(K + 13 /* Nothing of yours - you were asking about a sore  */), &v_what)?, rt::k(K + 14 /* . */))?]), v_memory.clone()])?);
        }
        if (rt::truthy(&rt::method(&rt::g(crate::memory::facts::n::G_BODY_PART), "search", &[rt::lower(&v_previous)?], &[])?) && rt::truthy(&rt::method(&rt::g(crate::memory::facts::n::G_BODY_HURTS), "search", &[rt::lower(&v_previous)?], &[])?)) {
            return Ok(crate::memory::told::_quote(&[v_previous.clone(), v_memory.clone()])?);
        }
        return Ok(self::_vary(&[V::list(vec![rt::k(K + 15 /* You haven't told me about anything hurting. */).clone(), rt::k(K + 16 /* Nothing of yours is hurting as far as I know. */).clone(), rt::k(K + 17 /* You haven't said that anything is hurting. */).clone()]), v_memory.clone()])?);
    }
    v_part = rt::str(&{ let o22 = rt::get(&v_held, rt::k(K + 6 /* part */))?; if rt::truthy(&o22) { o22 } else { rt::k(K + 5 /*  */).clone() } });
    v_was = rt::str(&{ let o23 = rt::get(&v_held, rt::k(K + 7 /* was */))?; if rt::truthy(&o23) { o23 } else { rt::k(K + 5 /*  */).clone() } });
    v_side = rt::str(&{ let o24 = rt::get(&v_held, rt::k(K + 18 /* side */))?; if rt::truthy(&o24) { o24 } else { rt::k(K + 5 /*  */).clone() } });
    v_one = rt::add(&rt::add(rt::k(K + 19 /* your  */), &if rt::truthy(&v_side) { rt::add(&v_side, rt::k(K + 9 /*   */))? } else { rt::k(K + 5 /*  */).clone() })?, &v_part)?;
    v_verb = if rt::truthy(&rt::method(&v_part, "endswith", &[rt::k(K + 20 /* s */).clone()], &[])?) { rt::k(K + 21 /* were */).clone() } else { rt::k(K + 7 /* was */).clone() };
    if rt::truthy(&v_was) {
        return Ok(self::_vary(&[V::list(vec![rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 22 /* It is  */), &v_one)?, rt::k(K + 23 /*  - you put the  */))?, &v_was)?, rt::k(K + 24 /*  right. */))?, rt::add(&rt::add(&rt::add(&rt::add(&rt::method(&rt::slice(&v_one, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_one, &V::Int(1), &V::None, &V::None)?)?, rt::k(K + 25 /* , since you put the  */))?, &v_was)?, rt::k(K + 24 /*  right. */))?, rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 26 /* You said  */), &v_one)?, rt::k(K + 27 /*  in the end, not the  */))?, &v_was)?, rt::k(K + 14 /* . */))?]), v_memory.clone()])?);
    }
    return Ok(self::_vary(&[V::list(vec![rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 22 /* It is  */), &v_one)?, rt::k(K + 28 /*  that you said  */))?, &v_verb)?, rt::k(K + 29 /*  hurting. */))?, rt::add(&rt::add(&rt::method(&rt::slice(&v_one, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_one, &V::Int(1), &V::None, &V::None)?)?, rt::k(K + 30 /*  - that is the one. */))?, rt::add(&rt::add(rt::k(K + 26 /* You said  */), &v_one)?, rt::k(K + 14 /* . */))?]), v_memory.clone()])?);
}
static SIG_what_is_hurting_reply: rt::Sig = rt::Sig { name: "what_is_hurting_reply", params: &["memory", "low"], positional: 2, vararg: false, kwarg: false };

/// The part of them that is sore, said back to a question about which one it is.
pub fn the_part_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_low = a[1].clone();
    let mut v_held = V::Undef;
    let mut v_part = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_previous = V::Undef;
    let mut v_side = V::Undef;
    let mut v_place = V::Undef;
    let mut v_said = V::Undef;
    if !rt::truthy(&rt::method(&rt::g(n::G_WHICH_PART), "search", &[v_low.clone()], &[])?) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::which_one_is_a_side(&[v_low.clone()])?) {
        return Ok(V::None);
    }
    v_held = rt::get(&{ let o26 = rt::get(&v_memory, rt::k(K + 3 /* user */))?; if rt::truthy(&o26) { o26 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* hurts */))?;
    if (!rt::isa(&v_held, &[B::dict]) || !rt::truthy(&rt::get(&v_held, rt::k(K + 6 /* part */))?)) {
        return Ok(V::None);
    }
    v_part = rt::lower(&rt::strip(&rt::str(&{ let o27 = rt::get(&v_held, rt::k(K + 6 /* part */))?; if rt::truthy(&o27) { o27 } else { rt::k(K + 5 /*  */).clone() } }))?)?;
    v_asked = rt::method(&rt::g(n::G_BODY_PART), "search", &[v_low.clone()], &[])?;
    if (rt::truthy(&v_asked) && !rt::contains(&V::tuple(vec![v_part.clone(), rt::method(&v_part, "rstrip", &[rt::k(K + 20 /* s */).clone()], &[])?, rt::add(&v_part, rt::k(K + 20 /* s */))?]), &rt::lower(&rt::method(&v_asked, "group", &[V::Int(1)], &[])?)?)?) {
        return Ok(V::None);
    }
    if !rt::truthy(&v_asked) {
        v_previous = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o28 = crate::memory::last_user(&[v_memory.clone(), V::Int(1)])?; if rt::truthy(&o28) { o28 } else { rt::k(K + 5 /*  */).clone() } }))?)?], &[])?;
        if (!rt::contains(&v_previous, &v_part)? && !rt::contains(&v_previous, &rt::method(&v_part, "rstrip", &[rt::k(K + 20 /* s */).clone()], &[])?)?) {
            return Ok(V::None);
        }
    }
    v_side = rt::strip(&rt::str(&{ let o29 = rt::get(&v_held, rt::k(K + 18 /* side */))?; if rt::truthy(&o29) { o29 } else { rt::k(K + 5 /*  */).clone() } }))?;
    v_place = rt::strip(&rt::str(&{ let o30 = rt::get(&v_held, rt::k(K + 31 /* place */))?; if rt::truthy(&o30) { o30 } else { rt::k(K + 5 /*  */).clone() } }))?;
    if rt::truthy(&v_side) {
        v_said = self::_vary(&[V::list(vec![rt::add(&rt::add(&rt::add(&rt::add(&rt::method(&rt::slice(&v_side, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_side, &V::Int(1), &V::None, &V::None)?)?, rt::k(K + 9 /*   */))?, &v_part)?, rt::k(K + 14 /* . */))?, rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 32 /* Your  */), &v_side)?, rt::k(K + 9 /*   */))?, &v_part)?, rt::k(K + 33 /*  - that is what you said. */))?, rt::add(&rt::add(rt::k(K + 34 /* The  */), &v_side)?, rt::k(K + 35 /*  one. */))?]), v_memory.clone()])?;
        if rt::truthy(&v_place) {
            v_said = self::_vary(&[V::list(vec![rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::method(&rt::slice(&v_side, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_side, &V::Int(1), &V::None, &V::None)?)?, rt::k(K + 9 /*   */))?, &v_part)?, rt::k(K + 36 /* ,  */))?, &v_place)?, rt::k(K + 37 /*  side. */))?, rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 32 /* Your  */), &v_side)?, rt::k(K + 9 /*   */))?, &v_part)?, rt::k(K + 38 /* , the  */))?, &v_place)?, rt::k(K + 39 /*  of it. */))?]), v_memory.clone()])?;
        }
        return Ok(v_said.clone());
    }
    if rt::truthy(&v_place) {
        return Ok(self::_vary(&[V::list(vec![rt::add(&rt::add(rt::k(K + 34 /* The  */), &v_place)?, rt::k(K + 40 /*  of it - you did not say which side. */))?, rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 34 /* The  */), &v_place)?, rt::k(K + 41 /*  of your  */))?, &v_part)?, rt::k(K + 42 /* , you said. Left or right you did not say. */))?, rt::add(&rt::add(rt::k(K + 43 /* You said the  */), &v_place)?, rt::k(K + 44 /*  of it. Not which side. */))?]), v_memory.clone()])?);
    }
    return Ok(self::_vary(&[V::list(vec![rt::add(&rt::add(rt::k(K + 45 /* You said your  */), &v_part)?, rt::k(K + 46 /* , without saying which side. */))?, rt::add(&rt::add(rt::k(K + 47 /* Just your  */), &v_part)?, rt::k(K + 48 /*  - you did not say left or right. */))?]), v_memory.clone()])?);
}
static SIG_the_part_asked: rt::Sig = rt::Sig { name: "the_part_asked", params: &["memory", "low"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_extract, rt::import_from(crate::memory::ID, "facts")?);
    rt::gset(n::G_last_user, rt::import_from(crate::memory::ID, "last_user")?);
    rt::gset(n::G_quote_said, rt::import_from(crate::memory::told::ID, "_quote")?);
    rt::gset(n::G_BODY_PARTS, rt::g_checked(crate::memory::facts::n::G_BODY_PARTS, "BODY_PARTS")?);
    rt::gset(n::G_BODY_PART, rt::g_checked(crate::memory::facts::n::G_BODY_PART, "BODY_PART")?);
    rt::gset(n::G_WHICH_PART, rt::pattern(&rt::add(&rt::add(rt::k(K + 49 /* \\bwhich (?:one|side|part| */), &rt::method(rt::k(K + 50 /* | */), "join", &[rt::g_checked(n::G_BODY_PARTS, "BODY_PARTS")?], &[])?)?, rt::k(K + 51 /* )\\b|\\bwhat side\\b|\\bleft or right\\b */))?, &V::Int(2))?);
    rt::gset(n::G_AFTER_WHICH_ONE, rt::pattern(rt::k(K + 52 /* \\bwhich one\\b(.*)$ */), &V::Int(2))?);
    rt::gset(n::G_A_SIDE_TAIL, rt::b(B::frozenset, &[rt::k(K + 53).clone()], &[])?);
    rt::gset(n::G_HURTING_ASK, rt::pattern(rt::k(K + 54 /* \\b(?:hurt|hurts|hurting|sore|ache|aching|pain|painful)\\b */), &V::Int(2))?);
    rt::gset(n::G__vary, rt::def(&SIG__vary, vec![], self::_vary));
    rt::gset(n::G_which_one_is_a_side, rt::def(&SIG_which_one_is_a_side, vec![], self::which_one_is_a_side));
    rt::gset(n::G_before, rt::def(&SIG_before, vec![], self::before));
    rt::gset(n::G_after, rt::def(&SIG_after, vec![], self::after));
    rt::gset(n::G_ASKED_ABOUT_A_PART, rt::pattern(rt::k(K + 55), &V::Int(2))?);
    rt::gset(n::G__a_question_about_a_part, rt::def(&SIG__a_question_about_a_part, vec![], self::_a_question_about_a_part));
    rt::gset(n::G_what_is_hurting_reply, rt::def(&SIG_what_is_hurting_reply, vec![], self::what_is_hurting_reply));
    rt::gset(n::G_the_part_asked, rt::def(&SIG_the_part_asked, vec![], self::the_part_asked));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
