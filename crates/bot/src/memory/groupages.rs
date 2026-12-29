//! Generated from `bot/memory/groupages.py` by tools/py2rs.py.
//!
//! The ages of a group of people, kept as the list the person said.
//!
//!     my parents are 66 and 70
//!     how old are they            ->  Your parents are 66 and 70.
//!
//!     my two kids theyre 4 and 7
//!     how old are they again      ->  Your kids are 4 and 7.
//!     how old is my youngest      ->  Your youngest is 4.
//!
//! The store keeps one age for the person in the chat (`memory["their_age"]`), which is right for
//! "how old is she" and wrong the moment a line gives two: `my two kids theyre 4 and 7` kept the 4
//! and dropped the 7, `how old are they again` answered "They are 4.", and `how old are my kids`
//! answered "You haven't told me how old they are." - a list of two is not one number, and it is not
//! nothing either. Every plural group fails the same way, not just children, so the reading here is
//! the group word and the list beside it rather than another branch about kids.
//!
//! The list is kept under `memory["group_ages"]`:
//!
//!     {"word": "kids", "ages": [4, 7], "line": "my two kids theyre 4 and 7"}
//!
//! The last line that gives a list for a word wins, so a correction ("my kids are 5 and 8" after
//! "my kids are 4 and 7") is the list the answers are written from. What the reply may claim is only
//! what was said: the plural ask is answered from the list, the singular ask about the store's one
//! person is left alone, and a chat with no list in it gets nothing at all from here.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 320;
const K: u32 = 58433;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 26203;
    pub const G_GROUP_WORDS: u32 = 26204;
    pub const G__THE_SAME_GROUP: u32 = 26205;
    pub const G__GROUPS: u32 = 26206;
    pub const G__AGE: u32 = 26207;
    pub const G__A_LIST_OF_AGES: u32 = 26208;
    pub const G__NOT_A_UNIT: u32 = 26209;
    pub const G_GIVES_A_LIST: u32 = 26210;
    pub const G_GIVES_A_LIST_BARE: u32 = 26211;
    pub const G_THEYRE_A_LIST: u32 = 26212;
    pub const G_ASKS_THE_LIST: u32 = 26213;
    pub const G_ASKS_THE_END_ONE: u32 = 26214;
    pub const G__the_word: u32 = 26215;
    pub const G__ages_in: u32 = 26216;
    pub const G_the_list_given: u32 = 26217;
    pub const G_watch: u32 = 26218;
    pub const G__the_kept: u32 = 26219;
    pub const G__a_list: u32 = 26220;
    pub const G__THE_SINGULARS: u32 = 26221;
    pub const G__the_singulars: u32 = 26222;
    pub const G__the_end_one_is_the_group: u32 = 26223;
    pub const G__the_group_asked: u32 = 26224;
    pub const G_reply_for: u32 = 26225;
    pub const G_asks_for_the_list: u32 = 26226;
}


/// The group word as the answer says it, or "" for a word that is not a group.
pub fn _the_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_found = V::Undef;
    v_found = rt::strip(&rt::lower(&rt::str(&{ let o1 = v_word.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } }))?)?;
    v_found = rt::method(&rt::g(n::G__THE_SAME_GROUP), "get", &[v_found.clone(), v_found.clone()], &[])?;
    return Ok(if rt::contains(&rt::g(n::G_GROUP_WORDS), &v_found)? { v_found.clone() } else { rt::k(K + 0 /*  */).clone() });
}
static SIG__the_word: rt::Sig = rt::Sig { name: "_the_word", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The ages a match holds, as integers, in the order they were said.
pub fn _ages_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    return Ok(V::list({ let mut l2: Vec<V> = Vec::new();
    for x3 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 1 /* \\d{1,3} */).clone(), rt::str(&{ let o4 = v_value.clone(); if rt::truthy(&o4) { o4 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)? {
    let v_number = x3;
    l2.push(rt::b(B::int, &[v_number.clone()], &[])?);
    }
l2 }));
}
static SIG__ages_in: rt::Sig = rt::Sig { name: "_ages_in", params: &["value"], positional: 1, vararg: false, kwarg: false };

/// The group word and the ages the line gives, or None.
///
/// Two ages at least: a line with one age is a single person and belongs to the store's own
/// reading, which is what `memory["their_age"]` already is.
pub fn the_list_given(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_found = V::Undef;
    let mut v_word = V::Undef;
    let mut v_ages = V::Undef;
    v_line = rt::str(&{ let o5 = v_text.clone(); if rt::truthy(&o5) { o5 } else { rt::k(K + 0 /*  */).clone() } });
    'l7: for x6 in rt::iter(&V::tuple(vec![rt::g(n::G_GIVES_A_LIST), rt::g(n::G_GIVES_A_LIST_BARE), rt::g(n::G_THEYRE_A_LIST)]))? {
        v_pattern = x6;
        v_found = rt::method(&v_pattern, "search", &[v_line.clone()], &[])?;
        if rt::is_none(&v_found) {
            continue 'l7;
        }
        v_word = self::_the_word(&[rt::method(&v_found, "group", &[rt::k(K + 2 /* word */).clone()], &[])?])?;
        v_ages = self::_ages_in(&[rt::method(&v_found, "group", &[rt::k(K + 3 /* ages */).clone()], &[])?])?;
        if (rt::truthy(&v_word) && rt::ge(&V::int(rt::len(&v_ages)?), &V::Int(2))?) {
            return Ok(V::tuple(vec![v_word.clone(), v_ages.clone()]));
        }
    }
    return Ok(V::None);
}
static SIG_the_list_given: rt::Sig = rt::Sig { name: "the_list_given", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Keep the list a line gives, so the ask a turn later is answered from it.
pub fn watch(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_given = V::Undef;
    let mut v_word = V::Undef;
    let mut v_ages = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    v_given = self::the_list_given(&[v_text.clone()])?;
    if !rt::truthy(&v_given) {
        return Ok(V::None);
    }
    let w8 = v_given.clone();
    let u8 = rt::unpack(&w8, 2)?;
    v_word = u8[0].clone();
    v_ages = u8[1].clone();
    let w10 = { let mut d9 = rt::Dict::default();
rt::dict_put(&mut d9, rt::k(K + 2 /* word */).clone(), v_word.clone())?;
rt::dict_put(&mut d9, rt::k(K + 3 /* ages */).clone(), v_ages.clone())?;
rt::dict_put(&mut d9, rt::k(K + 4 /* line */).clone(), rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::str(&v_text))?], &[])?)?;
V::dict(d9) };
    rt::set_index(&v_memory, rt::k(K + 6 /* group_ages */), w10)?;
    Ok(V::None)
}
static SIG_watch: rt::Sig = rt::Sig { name: "watch", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The group and the ages the chat holds, or ("" , []) when it holds none.
pub fn _the_kept(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_kept = V::Undef;
    let mut v_word = V::Undef;
    let mut v_ages = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::tuple(vec![rt::k(K + 0 /*  */).clone(), V::list(vec![])]));
    }
    v_kept = rt::get(&v_memory, rt::k(K + 6 /* group_ages */))?;
    if !rt::isa(&v_kept, &[B::dict]) {
        return Ok(V::tuple(vec![rt::k(K + 0 /*  */).clone(), V::list(vec![])]));
    }
    v_word = self::_the_word(&[rt::get(&v_kept, rt::k(K + 2 /* word */))?])?;
    v_ages = V::list({ let mut l11: Vec<V> = Vec::new();
    for x12 in rt::iter(&{ let o13 = rt::get(&v_kept, rt::k(K + 3 /* ages */))?; if rt::truthy(&o13) { o13 } else { V::list(vec![]) } })? {
    let v_age = x12;
    if !rt::isa(&v_age, &[B::int]) { continue; }
    l11.push(v_age.clone());
    }
l11 });
    if (!rt::truthy(&v_word) || rt::lt(&V::int(rt::len(&v_ages)?), &V::Int(2))?) {
        return Ok(V::tuple(vec![rt::k(K + 0 /*  */).clone(), V::list(vec![])]));
    }
    return Ok(V::tuple(vec![v_word.clone(), v_ages.clone()]));
}
static SIG__the_kept: rt::Sig = rt::Sig { name: "_the_kept", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The ages as a person says them: "4 and 7", "4, 7 and 9".
pub fn _a_list(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_ages = a[0].clone();
    let mut v_said = V::Undef;
    v_said = V::list({ let mut l14: Vec<V> = Vec::new();
    for x15 in rt::iter(&v_ages)? {
    let v_age = x15;
    l14.push(rt::str(&v_age));
    }
l14 });
    if rt::eq(&V::int(rt::len(&v_said)?), &V::Int(1)) {
        return Ok(rt::index(&v_said, &V::Int(0))?);
    }
    return Ok(rt::rem(rt::k(K + 7 /* %s and %s */), &V::tuple(vec![rt::method(rt::k(K + 8 /* ,  */), "join", &[rt::slice(&v_said, &V::None, &V::Int(-1), &V::None)?], &[])?, rt::index(&v_said, &V::Int(-1))?]))?);
}
static SIG__a_list: rt::Sig = rt::Sig { name: "_a_list", params: &["ages"], positional: 1, vararg: false, kwarg: false };

/// The singular of the group word the chat holds, in the words a ask may put after it.
pub fn _the_singulars(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_out = V::Undef;
    v_word = rt::str(&{ let o16 = v_word.clone(); if rt::truthy(&o16) { o16 } else { rt::k(K + 0 /*  */).clone() } });
    v_out = rt::b(B::set, &[rt::method(&rt::g(n::G__THE_SINGULARS), "get", &[v_word.clone(), rt::k(K + 9).clone()], &[])?], &[])?;
    if rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 10 /* s */).clone()], &[])?) {
        let _ = rt::method(&v_out, "add", &[rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?], &[])?;
    }
    return Ok(V::set({ let mut t17 = rt::Set::default();
    for x18 in rt::iter(&v_out)? {
    let v_one = x18;
    if !rt::truthy(&v_one) { continue; }
    let y17 = v_one.clone();
    rt::set_put(&mut t17, y17)?;
    }
t17 }));
}
static SIG__the_singulars: rt::Sig = rt::Sig { name: "_the_singulars", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// Whether the end-of-the-list ask is about the group the chat holds.
///
/// "how old is my oldest", "how old is my oldest one" and "how old is my oldest kid" leave the
/// group to the chat or name it; "how old is my oldest cat" names a cat, and a list of the
/// kids' ages is not a cat's. A noun after the end-one word that is not the group's own
/// singular is not this reader's line.
pub fn _the_end_one_is_the_group(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_end_one = a[1].clone();
    let mut v_word = a[2].clone();
    let mut v_after = V::Undef;
    let mut v_words = V::Undef;
    let mut v_first = V::Undef;
    v_after = rt::slice(&rt::str(&{ let o19 = v_text.clone(); if rt::truthy(&o19) { o19 } else { rt::k(K + 0 /*  */).clone() } }), &rt::method(&v_end_one, "end", &[], &[])?, &V::None, &V::None)?;
    v_words = V::list({ let mut l20: Vec<V> = Vec::new();
    for x21 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 11 /* [^a-z']+ */).clone(), rt::lower(&v_after)?], &[])?)? {
    let v_said = x21;
    if !rt::truthy(&v_said) { continue; }
    l20.push(v_said.clone());
    }
l20 });
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(true));
    }
    v_first = rt::index(&v_words, &V::Int(0))?;
    if rt::contains(rt::k(K + 12), &v_first)? {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::contains(&self::_the_singulars(&[v_word.clone()])?, &v_first)?));
}
static SIG__the_end_one_is_the_group: rt::Sig = rt::Sig { name: "_the_end_one_is_the_group", params: &["text", "end_one", "word"], positional: 3, vararg: false, kwarg: false };

/// The group word the ask names, "" when it names no group, or None when it names another.
///
/// A line that names a group the chat has no list for gets nothing: "how old are the girls"
/// after a line about the parents is a question about people nobody has described.
pub fn _the_group_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_word = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_named = V::Undef;
    v_line = rt::lower(&rt::str(&{ let o22 = v_text.clone(); if rt::truthy(&o22) { o22 } else { rt::k(K + 0 /*  */).clone() } }))?;
    v_named = V::list({ let mut l23: Vec<V> = Vec::new();
    for x24 in rt::iter(&rt::g(n::G_GROUP_WORDS))? {
    let v_found = x24;
    if !rt::truthy(&rt::b(B::re_search, &[rt::rem(rt::k(K + 13 /* \\b%s\\b */), &rt::b(B::re_escape, &[v_found.clone()], &[])?)?, v_line.clone()], &[])?) { continue; }
    l23.push(v_found.clone());
    }
l23 });
    v_named = V::list({ let mut l25: Vec<V> = Vec::new();
    for x26 in rt::iter(&v_named)? {
    let v_found = x26;
    l25.push(self::_the_word(&[v_found.clone()])?);
    }
l25 });
    if !rt::truthy(&v_named) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(if rt::contains(&v_named, &v_word)? { v_word.clone() } else { V::None });
}
static SIG__the_group_asked: rt::Sig = rt::Sig { name: "_the_group_asked", params: &["text", "word"], positional: 2, vararg: false, kwarg: false };

/// The reply to an ask about the ages the chat holds, or "" for every other line.
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_word = V::Undef;
    let mut v_ages = V::Undef;
    let mut v_line = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_end_one = V::Undef;
    let mut v_which = V::Undef;
    let w27 = self::_the_kept(&[v_memory.clone()])?;
    let u27 = rt::unpack(&w27, 2)?;
    v_word = u27[0].clone();
    v_ages = u27[1].clone();
    if (!rt::truthy(&v_word) || !rt::truthy(&v_ages)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_line = rt::str(&{ let o28 = v_text.clone(); if rt::truthy(&o28) { o28 } else { rt::k(K + 0 /*  */).clone() } });
    v_asked = self::_the_group_asked(&[v_line.clone(), v_word.clone()])?;
    if rt::is_none(&v_asked) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_end_one = rt::method(&rt::g(n::G_ASKS_THE_END_ONE), "search", &[v_line.clone()], &[])?;
    if (!rt::is_none(&v_end_one) && !rt::truthy(&self::_the_end_one_is_the_group(&[v_line.clone(), v_end_one.clone(), v_word.clone()])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if (!rt::is_none(&v_end_one) && rt::eq_str(&v_asked, "")) {
        v_which = rt::lower(&rt::method(&v_end_one, "group", &[rt::k(K + 14 /* which */).clone()], &[])?)?;
        if rt::contains(rt::k(K + 15), &v_which)? {
            return Ok(rt::rem(rt::k(K + 16 /* Your youngest is %d. */), &rt::b(B::min, &[v_ages.clone()], &[])?)?);
        }
        return Ok(rt::rem(rt::k(K + 17 /* Your oldest is %d. */), &rt::b(B::max, &[v_ages.clone()], &[])?)?);
    }
    if !rt::is_none(&v_end_one) {
        v_which = rt::lower(&rt::method(&v_end_one, "group", &[rt::k(K + 14 /* which */).clone()], &[])?)?;
        if rt::contains(rt::k(K + 15), &v_which)? {
            return Ok(rt::rem(rt::k(K + 18 /* Your youngest %s is %d. */), &V::tuple(vec![if rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 10 /* s */).clone()], &[])?) { rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)? } else { v_word.clone() }, rt::b(B::min, &[v_ages.clone()], &[])?]))?);
        }
        return Ok(rt::rem(rt::k(K + 19 /* Your oldest %s is %d. */), &V::tuple(vec![if rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 10 /* s */).clone()], &[])?) { rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)? } else { v_word.clone() }, rt::b(B::max, &[v_ages.clone()], &[])?]))?);
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_ASKS_THE_LIST), "search", &[v_line.clone()], &[])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(rt::rem(rt::k(K + 20 /* Your %s are %s. */), &V::tuple(vec![v_word.clone(), self::_a_list(&[v_ages.clone()])?]))?);
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the line asks for the ages of the group the chat holds.
pub fn asks_for_the_list(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    return Ok(V::Bool(rt::truthy(&self::reply_for(&[v_text.clone(), v_memory.clone()])?)));
}
static SIG_asks_for_the_list: rt::Sig = rt::Sig { name: "asks_for_the_list", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_GROUP_WORDS, rt::k(K + 21).clone());
    rt::gset(n::G__THE_SAME_GROUP, rt::k(K + 22).clone());
    rt::gset(n::G__GROUPS, rt::method(rt::k(K + 23 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_GROUP_WORDS, "GROUP_WORDS")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?);
    rt::gset(n::G__AGE, rt::k(K + 24 /* \\d{1,3}(?![\\d.]) */).clone());
    rt::gset(n::G__A_LIST_OF_AGES, rt::add(&rt::add(&rt::add(&rt::g_checked(n::G__AGE, "_AGE")?, rt::k(K + 25 /* (?:\\s*(?:,|and|&)\\s* */))?, &rt::g_checked(n::G__AGE, "_AGE")?)?, rt::k(K + 26 /* ){1,3} */))?);
    rt::gset(n::G__NOT_A_UNIT, rt::k(K + 27).clone());
    rt::gset(n::G_GIVES_A_LIST, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 28 /* \\b(?:my|our|the|his|her)\\s+(?:\\w+\\s+){0,2}?(?P<word> */), &rt::g_checked(n::G__GROUPS, "_GROUPS")?)?, rt::k(K + 29 /* )\\b(?:\\s+(?:are|were|is|was|aged|both))?[,\\s]+(?P<ages> */))?, &rt::g_checked(n::G__A_LIST_OF_AGES, "_A_LIST_OF_AGES")?)?, rt::k(K + 30 /* )(?![\\d,.]) */))?, &rt::g_checked(n::G__NOT_A_UNIT, "_NOT_A_UNIT")?)?, &V::Int(2))?);
    rt::gset(n::G_GIVES_A_LIST_BARE, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 31 /* \\b(?P<word> */), &rt::g_checked(n::G__GROUPS, "_GROUPS")?)?, rt::k(K + 32 /* )\\s+(?:are|were|aged|both\\s+aged)\\s+(?P<ages> */))?, &rt::g_checked(n::G__A_LIST_OF_AGES, "_A_LIST_OF_AGES")?)?, rt::k(K + 30 /* )(?![\\d,.]) */))?, &rt::g_checked(n::G__NOT_A_UNIT, "_NOT_A_UNIT")?)?, &V::Int(2))?);
    rt::gset(n::G_THEYRE_A_LIST, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 33 /* \\b(?:my|our|the)?\\s*(?:\\w+\\s+){0,2}?(?P<word> */), &rt::g_checked(n::G__GROUPS, "_GROUPS")?)?, rt::k(K + 34))?, &rt::g_checked(n::G__A_LIST_OF_AGES, "_A_LIST_OF_AGES")?)?, rt::k(K + 35 /* ) */))?, &rt::g_checked(n::G__NOT_A_UNIT, "_NOT_A_UNIT")?)?, &V::Int(2))?);
    rt::gset(n::G_ASKS_THE_LIST, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 36), &rt::g_checked(n::G__GROUPS, "_GROUPS")?)?, rt::k(K + 37))?, &rt::g_checked(n::G__GROUPS, "_GROUPS")?)?, rt::k(K + 38))?, &rt::g_checked(n::G__GROUPS, "_GROUPS")?)?, rt::k(K + 39))?, &rt::g_checked(n::G__GROUPS, "_GROUPS")?)?, rt::k(K + 40 /* )\\s+ages\\b */))?, &V::Int(2))?);
    rt::gset(n::G_ASKS_THE_END_ONE, rt::pattern(rt::k(K + 41), &V::Int(2))?);
    rt::gset(n::G__the_word, rt::def(&SIG__the_word, vec![], self::_the_word));
    rt::gset(n::G__ages_in, rt::def(&SIG__ages_in, vec![], self::_ages_in));
    rt::gset(n::G_the_list_given, rt::def(&SIG_the_list_given, vec![], self::the_list_given));
    rt::gset(n::G_watch, rt::def(&SIG_watch, vec![], self::watch));
    rt::gset(n::G__the_kept, rt::def(&SIG__the_kept, vec![], self::_the_kept));
    rt::gset(n::G__a_list, rt::def(&SIG__a_list, vec![], self::_a_list));
    rt::gset(n::G__THE_SINGULARS, rt::k(K + 42).clone());
    rt::gset(n::G__the_singulars, rt::def(&SIG__the_singulars, vec![], self::_the_singulars));
    rt::gset(n::G__the_end_one_is_the_group, rt::def(&SIG__the_end_one_is_the_group, vec![], self::_the_end_one_is_the_group));
    rt::gset(n::G__the_group_asked, rt::def(&SIG__the_group_asked, vec![], self::_the_group_asked));
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![], self::reply_for));
    rt::gset(n::G_asks_for_the_list, rt::def(&SIG_asks_for_the_list, vec![], self::asks_for_the_list));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
