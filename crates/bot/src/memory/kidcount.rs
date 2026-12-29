//! Generated from `bot/memory/kidcount.py` by tools/py2rs.py.
//!
//! The number of children, counted from the children the chat already holds.
//!
//! No single line has to state a number for the count to be known. `my son is 6` and `and my
//! daughter is 9` are two children with their ages, and the ask after them, `how many children do i
//! have`, was answered "You've mentioned your son - how many have you got altogether?": the store
//! reads a count off one line, and a line about one child gives one child.
//!
//! So the count is read off what the store holds: each child relation the person named is one child,
//! a child named on their own is one however they came in (`my son jack is 6` and `my son sam is 9`
//! are two), and the same child said twice is still one. A child who belongs to somebody else is not
//! counted, and one child keeps the honest ask for a number.
//!
//! Only the ask is answered: `reply_for` returns None on every other line, and on a chat that
//! already has a number, because the store answers that one.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 328;
const K: u32 = 58703;

/// Where this module keeps its names.
pub mod n {
    pub const G_random: u32 = 26417;
    pub const G_re: u32 = 26418;
    pub const G_CHILD_RELATIONS: u32 = 26419;
    pub const G_THE_ASK: u32 = 26420;
    pub const G_THEIR_OWN: u32 = 26421;
    pub const G_SOMEONE_ELSE: u32 = 26422;
    pub const G_A_CHILD: u32 = 26423;
    pub const G_NOT_THEIR_OWN: u32 = 26424;
    pub const G__asks: u32 = 26425;
    pub const G__named_children: u32 = 26426;
    pub const G__relations: u32 = 26427;
    pub const G_count: u32 = 26428;
    pub const G_WORDS: u32 = 26429;
    pub const G__vary: u32 = 26430;
    pub const G_reply_for: u32 = 26431;
}


/// Whether the line asks the person's own number of children.
pub fn _asks(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_match = V::Undef;
    let mut v_rest = V::Undef;
    v_low = rt::lower(&rt::strip(&rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } }))?)?;
    v_match = rt::method(&rt::g(n::G_THE_ASK), "search", &[v_low.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::Bool(false));
    }
    v_rest = rt::method(&v_match, "group", &[rt::k(K + 1 /* rest */).clone()], &[])?;
    if !rt::truthy(&rt::method(&rt::g(n::G_A_CHILD), "search", &[v_rest.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_SOMEONE_ELSE), "search", &[v_low.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_NOT_THEIR_OWN), "search", &[v_low.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_THEIR_OWN), "search", &[v_low.clone()], &[])?) || rt::le(&V::int(rt::len(&rt::split(&v_rest)?)?), &V::Int(2))?)));
}
static SIG__asks: rt::Sig = rt::Sig { name: "_asks", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The children the store holds by name, each one once.
pub fn _named_children(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_held = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_name = V::Undef;
    let mut v_who = V::Undef;
    v_held = rt::b(B::set, &[], &[])?;
    'l4: for x2 in rt::iter(&{ let o3 = rt::get(&v_memory, rt::k(K + 2 /* others */))?; if rt::truthy(&o3) { o3 } else { V::list(vec![]) } })? {
        v_entry = x2;
        if !rt::isa(&v_entry, &[B::dict]) {
            continue 'l4;
        }
        v_name = rt::lower(&rt::strip(&rt::str(&{ let o5 = rt::get(&v_entry, rt::k(K + 3 /* name */))?; if rt::truthy(&o5) { o5 } else { rt::k(K + 0 /*  */).clone() } }))?)?;
        v_who = rt::lower(&rt::strip(&rt::str(&{ let o6 = rt::get(&v_entry, rt::k(K + 4 /* who */))?; if rt::truthy(&o6) { o6 } else { rt::k(K + 0 /*  */).clone() } }))?)?;
        if (!rt::truthy(&v_name) || rt::contains(&v_held, &v_name)?) {
            continue 'l4;
        }
        if rt::truthy(&rt::strip(&rt::str(&{ let o8 = rt::get(&v_entry, rt::k(K + 6 /* of */))?; if rt::truthy(&o8) { o8 } else { { let o7 = rt::get(&v_entry, rt::k(K + 5 /* whose */))?; if rt::truthy(&o7) { o7 } else { rt::k(K + 0 /*  */).clone() } } } }))?) {
            continue 'l4;
        }
        if (rt::contains(&rt::g(n::G_CHILD_RELATIONS), &v_who)? || !rt::truthy(&v_who)) {
            let _ = rt::method(&v_held, "add", &[v_name.clone()], &[])?;
        }
    }
    return Ok(v_held.clone());
}
static SIG__named_children: rt::Sig = rt::Sig { name: "_named_children", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The child relations the person named, each one once, in the order they said them.
pub fn _relations(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_held = V::Undef;
    let mut v_who = V::Undef;
    let mut v_word = V::Undef;
    let mut v_entry = V::Undef;
    v_held = V::list(vec![]);
    'l13: for x9 in rt::iter(&{ let o10 = rt::get(&{ let o12 = rt::get(&v_memory, rt::k(K + 7 /* user */))?; if rt::truthy(&o12) { o12 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* people */))?; if rt::truthy(&o10) { o10 } else { V::list(vec![]) } })? {
        v_who = x9;
        v_word = rt::lower(&rt::strip(&rt::str(&{ let o14 = v_who.clone(); if rt::truthy(&o14) { o14 } else { rt::k(K + 0 /*  */).clone() } }))?)?;
        if (rt::contains(&rt::g(n::G_CHILD_RELATIONS), &v_word)? && !rt::contains(&v_held, &v_word)?) {
            let _ = rt::method(&v_held, "append", &[v_word.clone()], &[])?;
        }
    }
    'l17: for x15 in rt::iter(&{ let o16 = rt::get(&v_memory, rt::k(K + 2 /* others */))?; if rt::truthy(&o16) { o16 } else { V::list(vec![]) } })? {
        v_entry = x15;
        if !rt::isa(&v_entry, &[B::dict]) {
            continue 'l17;
        }
        v_word = rt::lower(&rt::strip(&rt::str(&{ let o18 = rt::get(&v_entry, rt::k(K + 4 /* who */))?; if rt::truthy(&o18) { o18 } else { rt::k(K + 0 /*  */).clone() } }))?)?;
        if (rt::contains(&rt::g(n::G_CHILD_RELATIONS), &v_word)? && !rt::contains(&v_held, &v_word)?) {
            let _ = rt::method(&v_held, "append", &[v_word.clone()], &[])?;
        }
    }
    return Ok(v_held.clone());
}
static SIG__relations: rt::Sig = rt::Sig { name: "_relations", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// How many children the chat holds, or None when it holds no number worth saying.
pub fn count(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_user = V::Undef;
    let mut v_named = V::Undef;
    let mut v_relations = V::Undef;
    let mut v_held = V::Undef;
    v_user = { let o20 = rt::get(&v_memory, rt::k(K + 7 /* user */))?; if rt::truthy(&o20) { o20 } else { V::dict(rt::Dict::default()) } };
    if rt::truthy(&rt::get(&v_user, rt::k(K + 9 /* kids */))?) {
        return Ok(V::None);
    }
    v_named = self::_named_children(&[v_memory.clone()])?;
    v_relations = self::_relations(&[v_memory.clone()])?;
    v_held = rt::b(B::max, &[V::int(rt::len(&v_named)?), V::int(rt::len(&v_relations)?)], &[])?;
    if rt::lt(&v_held, &V::Int(2))? {
        return Ok(V::None);
    }
    return Ok(v_held.clone());
}
static SIG_count: rt::Sig = rt::Sig { name: "count", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// A choice that does not repeat the last thing the bot said.
pub fn _vary(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_options = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_recent = V::Undef;
    let mut v_fresh = V::Undef;
    v_turns = { let o21 = rt::get(&v_memory, rt::k(K + 10 /* turns */))?; if rt::truthy(&o21) { o21 } else { V::list(vec![]) } };
    v_recent = V::set({ let mut t22 = rt::Set::default();
    for x23 in rt::iter(&rt::slice(&v_turns, &V::Int(-5), &V::None, &V::None)?)? {
    let v_t = x23;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    let y22 = rt::get(&v_t, rt::k(K + 11 /* bot */))?;
    rt::set_put(&mut t22, y22)?;
    }
t22 });
    v_fresh = { let o24 = V::list({ let mut l25: Vec<V> = Vec::new();
    for x26 in rt::iter(&v_options)? {
    let v_o = x26;
    if !!rt::contains(&v_recent, &v_o)? { continue; }
    l25.push(v_o.clone());
    }
l25 }); if rt::truthy(&o24) { o24 } else { rt::b(B::list, &[v_options.clone()], &[])? } };
    return Ok(rt::method(&rt::b(B::random_Random, &[V::int(rt::len(&v_turns)?)], &[])?, "choice", &[v_fresh.clone()], &[])?);
}
static SIG__vary: rt::Sig = rt::Sig { name: "_vary", params: &["options", "memory"], positional: 2, vararg: false, kwarg: false };

/// The count said back, or None on every line that is not the ask for it.
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_held = V::Undef;
    let mut v_word = V::Undef;
    let mut v_noun = V::Undef;
    if (!rt::isa(&v_memory, &[B::dict]) || !rt::truthy(&self::_asks(&[v_text.clone()])?)) {
        return Ok(V::None);
    }
    v_held = self::count(&[v_memory.clone()])?;
    if !rt::truthy(&v_held) {
        return Ok(V::None);
    }
    v_word = rt::method(&rt::g(n::G_WORDS), "get", &[v_held.clone(), rt::str(&v_held)], &[])?;
    v_noun = rt::k(K + 12 /* children */).clone();
    return Ok(self::_vary(&[V::list(vec![rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 13 /* You've got  */), &v_word)?, rt::k(K + 14 /*   */))?, &v_noun)?, rt::k(K + 15 /* . */))?, rt::add(&rt::add(&rt::add(&rt::method(&v_word, "capitalize", &[], &[])?, rt::k(K + 14 /*   */))?, &v_noun)?, rt::k(K + 16 /*  — that's what you've told me. */))?, rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 17 /* That makes  */), &v_word)?, rt::k(K + 14 /*   */))?, &v_noun)?, rt::k(K + 18 /*  you've mentioned. */))?]), v_memory.clone()])?);
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_CHILD_RELATIONS, rt::k(K + 19).clone());
    rt::gset(n::G_THE_ASK, rt::pattern(rt::k(K + 20 /* \\bhow\\s+many\\b(?P<rest>[^.?!]*) */), &V::Int(2))?);
    rt::gset(n::G_THEIR_OWN, rt::pattern(rt::k(K + 21 /* \\b(?:i|we|my|our|us)\\b */), &V::Int(2))?);
    rt::gset(n::G_SOMEONE_ELSE, rt::pattern(rt::k(K + 22), &V::Int(2))?);
    rt::gset(n::G_A_CHILD, rt::pattern(&rt::add(&rt::add(rt::k(K + 23 /* \\b(?: */), &rt::method(rt::k(K + 24 /* | */), "join", &[rt::g_checked(n::G_CHILD_RELATIONS, "CHILD_RELATIONS")?], &[])?)?, rt::k(K + 25 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G_NOT_THEIR_OWN, rt::pattern(rt::k(K + 26), &V::Int(2))?);
    rt::gset(n::G__asks, rt::def(&SIG__asks, vec![], self::_asks));
    rt::gset(n::G__named_children, rt::def(&SIG__named_children, vec![], self::_named_children));
    rt::gset(n::G__relations, rt::def(&SIG__relations, vec![], self::_relations));
    rt::gset(n::G_count, rt::def(&SIG_count, vec![], self::count));
    rt::gset(n::G_WORDS, rt::k(K + 27).clone());
    rt::gset(n::G__vary, rt::def(&SIG__vary, vec![], self::_vary));
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![], self::reply_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
