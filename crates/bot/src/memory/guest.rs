//! Generated from `bot/memory/guest.py` by tools/py2rs.py.
//!
//! What a guest will not eat, and the answer it changes.
//!
//! A line such as "and she hates mushrooms" is not a new subject: it is one more constraint
//! on the dinner we were already planning. The memory store keeps it against the person, and
//! this module revises the suggestion the bot has just given so the reply is concrete rather
//! than a nod. The same shape serves "he can't stand olives" and "she isn't keen on fish".
//!
//! The knowledge base is still the authority on food; this module only needs to tell a food
//! apart from the other things a person might hate ("she hates her job"). The words come from
//! the understanding lane's cooking vocabulary and from the pantry table, so a new ingredient
//! there is recognised here without a second list to maintain.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 321;
const K: u32 = 58476;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 26227;
    pub const G_WORD: u32 = 26228;
    pub const G_STOP: u32 = 26229;
    pub const G_DISLIKE: u32 = 26230;
    pub const G_NOT_MY_THING: u32 = 26231;
    pub const G_NO_FOR_ME: u32 = 26232;
    pub const G_NO_FOOD_ALONE: u32 = 26233;
    pub const G_GENERIC: u32 = 26234;
    pub const G_PRONOUN: u32 = 26235;
    pub const G_EXTRA: u32 = 26236;
    pub const G__KNOWN: u32 = 26237;
    pub const G__fold: u32 = 26238;
    pub const G__known: u32 = 26239;
    pub const G__WHEN: u32 = 26240;
    pub const G__clean: u32 = 26241;
    pub const G_DRINK_PAIR: u32 = 26242;
    pub const G__one_half: u32 = 26243;
    pub const G__is_food: u32 = 26244;
    pub const G_plain: u32 = 26245;
    pub const G_found: u32 = 26246;
    pub const G_NO_X_ALONE: u32 = 26247;
    pub const G_turned_down_alone: u32 = 26248;
    pub const G__contains: u32 = 26249;
    pub const G__without_article: u32 = 26250;
    pub const G__split_list: u32 = 26251;
    pub const G__kept_phrase: u32 = 26252;
    pub const G_revise: u32 = 26253;
    pub const G_left_out: u32 = 26254;
}


/// A word with its plural undone, so mushrooms/mushroom are one food.
pub fn _fold(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    v_word = rt::method(&rt::lower(&rt::str(&v_word))?, "strip", &[rt::k(K + 0 /* .,!?;:'\" */).clone()], &[])?;
    if (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(4))? && rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 1 /* ies */).clone()], &[])?)) {
        return Ok(rt::add(&rt::slice(&v_word, &V::None, &V::Int(-3), &V::None)?, rt::k(K + 2 /* y */))?);
    }
    if (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(4))? && rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 3 /* oes */).clone()], &[])?)) {
        return Ok(rt::slice(&v_word, &V::None, &V::Int(-2), &V::None)?);
    }
    if (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(3))? && rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 4 /* es */).clone()], &[])?) && rt::contains(rt::k(K + 5 /* sxzh */), &rt::index(&v_word, &V::Int(-3))?)?) {
        return Ok(rt::slice(&v_word, &V::None, &V::Int(-2), &V::None)?);
    }
    if (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(3))? && rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 6 /* s */).clone()], &[])?) && !rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 7 /* ss */).clone()], &[])?)) {
        return Ok(rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?);
    }
    return Ok(v_word.clone());
}
static SIG__fold: rt::Sig = rt::Sig { name: "_fold", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// Every food word the rest of the bot already knows, built once.
pub fn _known(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = V::Undef;
    let mut v_topic = V::Undef;
    let mut v_name = V::Undef;
    let mut v_aliases = V::Undef;
    let mut v__reply = V::Undef;
    if !rt::is_none(&rt::g(n::G__KNOWN)) {
        return Ok(rt::g(n::G__KNOWN));
    }
    v_words = rt::b(B::set, &[rt::g(n::G_EXTRA)], &[])?;
    let r1: Result<(), rt::Exc> = 't1: {
        let _ = rt::tr!('t1, rt::import_from(crate::understanding::topics::ID, "STRONG"));
        'l3: for x2 in rt::tr!('t1, rt::iter(rt::k(K + 8))) {
            v_topic = x2;
            let _ = rt::tr!('t1, rt::method(&v_words, "update", &[rt::tr!('t1, rt::split(&rt::tr!('t1, rt::method(&rt::g(crate::understanding::topics::n::G_STRONG), "get", &[v_topic.clone(), rt::k(K + 9 /*  */).clone()], &[]))))], &[]));
        }
        Ok(())
    };
    if let Err(e1) = r1 {
        {
        }
    }
    let r4: Result<(), rt::Exc> = 't4: {
        let _ = rt::tr!('t4, rt::import_from(crate::knowledge::ID, "cooking"));
        'l6: for x5 in rt::tr!('t4, rt::iter(&rt::tr!('t4, rt::method(&rt::g(crate::knowledge::cooking::n::G_PANTRY), "items", &[], &[])))) {
            let w7 = x5;
            let u7 = rt::tr!('t4, rt::unpack(&w7, 2));
            v_name = u7[0].clone();
            let w8 = u7[1].clone();
            let u8 = rt::tr!('t4, rt::unpack(&w8, 2));
            v_aliases = u8[0].clone();
            v__reply = u8[1].clone();
            let _ = rt::tr!('t4, rt::method(&v_words, "add", &[v_name.clone()], &[]));
            let _ = rt::tr!('t4, rt::method(&v_words, "update", &[v_aliases.clone()], &[]));
        }
        Ok(())
    };
    if let Err(e4) = r4 {
        {
        }
    }
    rt::gset(n::G__KNOWN, V::set({ let mut t9 = rt::Set::default();
    for x10 in rt::iter(&v_words)? {
    let v_word = x10;
    if !rt::truthy(&v_word) { continue; }
    let y9 = self::_fold(&[v_word.clone()])?;
    rt::set_put(&mut t9, y9)?;
    }
t9 }));
    return Ok(rt::g(n::G__KNOWN));
}
static SIG__known: rt::Sig = rt::Sig { name: "_known", params: &[], positional: 0, vararg: false, kwarg: false };

pub fn _clean(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    v_item = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&rt::method(&rt::str(&{ let o11 = v_item.clone(); if rt::truthy(&o11) { o11 } else { rt::k(K + 9 /*  */).clone() } }), "strip", &[rt::k(K + 11 /*  .,!?;:'\" */).clone()], &[])?)?)?], &[])?;
    v_item = rt::strip(&rt::b(B::re_sub, &[rt::k(K + 12 /* ^(?:the|any|some|more|all|a|an)\\s+ */).clone(), rt::k(K + 9 /*  */).clone(), v_item.clone()], &[])?)?;
    v_item = rt::strip(&rt::b(B::re_sub, &[rt::k(K + 13).clone(), rt::k(K + 9 /*  */).clone(), v_item.clone()], &[])?)?;
    v_item = rt::method(&rt::method(&rt::g(n::G__WHEN), "sub", &[rt::k(K + 9 /*  */).clone(), v_item.clone()], &[])?, "strip", &[rt::k(K + 14 /*  , */).clone()], &[])?;
    return Ok(v_item.clone());
}
static SIG__clean: rt::Sig = rt::Sig { name: "_clean", params: &["item"], positional: 1, vararg: false, kwarg: false };

/// One half of a pair that was turned down: a food, or a drink named as one.
pub fn _one_half(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_piece = a[0].clone();
    let mut v_words = V::Undef;
    if rt::truthy(&self::_is_food(&[v_piece.clone()])?) {
        return Ok(V::Bool(true));
    }
    v_words = rt::method(&rt::g(n::G_WORD), "findall", &[v_piece.clone()], &[])?;
    return Ok(V::Bool((rt::truthy(&v_words) && { let mut r14 = true;
    'g14: for x15 in rt::iter(&v_words)? {
    let v_word = x15;
    if !rt::contains(&rt::g(n::G_DRINK_PAIR), &self::_fold(&[v_word.clone()])?)? { r14 = false; break 'g14; }
    }
r14 })));
}
static SIG__one_half: rt::Sig = rt::Sig { name: "_one_half", params: &["piece"], positional: 1, vararg: false, kwarg: false };

pub fn _is_food(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_known = V::Undef;
    if (!rt::truthy(&v_item) || rt::contains(&rt::g(n::G_GENERIC), &v_item)?) {
        return Ok(V::Bool(false));
    }
    v_words = rt::method(&rt::g(n::G_WORD), "findall", &[v_item.clone()], &[])?;
    if (!rt::truthy(&v_words) || rt::contains(&rt::g(n::G_PRONOUN), &rt::index(&v_words, &V::Int(0))?)?) {
        return Ok(V::Bool(false));
    }
    v_known = self::_known(&[])?;
    return Ok(V::Bool({ let mut r16 = false;
    'g16: for x17 in rt::iter(&v_words)? {
    let v_word = x17;
    if rt::contains(&v_known, &self::_fold(&[v_word.clone()])?)? { r16 = true; break 'g16; }
    }
r16 }));
}
static SIG__is_food: rt::Sig = rt::Sig { name: "_is_food", params: &["item"], positional: 1, vararg: false, kwarg: false };

/// The food itself for a dislike of the user's own, or None when the phrase only contains one.
///
/// `_is_food` is right for editing a suggestion that mentions the food ("mushrooms" in a
/// mushroom lasagne) and too loose for a promise about everything the bot suggests: "no noisy
/// restaurants", "no cheap wine" and "no mushrooms on pizza" are not foods. A plain phrase has
/// only known food words in it; "the texture of tofu" is read as the tofu.
pub fn plain(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_a_pair = a[1].clone();
    let mut v_known = V::Undef;
    v_item = self::_clean(&[v_item.clone()])?;
    v_item = rt::strip(&rt::b(B::re_sub, &[rt::k(K + 15).clone(), rt::k(K + 9 /*  */).clone(), v_item.clone()], &[("flags", V::Int(2))])?)?;
    if (!(rt::truthy(&self::_is_food(&[v_item.clone()])?) || (rt::truthy(&v_a_pair) && rt::truthy(&self::_one_half(&[v_item.clone()])?))) || rt::truthy(&rt::b(B::re_search, &[rt::k(K + 16 /* \\b(?:on|with|of|in|at)\\b */).clone(), v_item.clone(), V::Int(2)], &[])?)) {
        return Ok(V::None);
    }
    v_known = self::_known(&[])?;
    if !{ let mut r18 = true;
    'g18: for x19 in rt::iter(&rt::method(&rt::g(n::G_WORD), "findall", &[v_item.clone()], &[])?)? {
    let v_word = x19;
    if !rt::contains(&v_known, &self::_fold(&[v_word.clone()])?)? { r18 = false; break 'g18; }
    }
r18 } {
        return Ok(V::None);
    }
    return Ok(v_item.clone());
}
static SIG_plain: rt::Sig = rt::Sig { name: "plain", params: &["item", "a_pair"], positional: 2, vararg: false, kwarg: false };

/// [(food, where)] in the line: [("mushrooms", 15)] for "and she hates mushrooms".
pub fn found(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_match = V::Undef;
    let mut v_chunk = V::Undef;
    let mut v_pieces = V::Undef;
    let mut v_a_pair = V::Undef;
    let mut v_item = V::Undef;
    if !rt::isa(&v_text, &[B::str]) {
        return Ok(V::list(vec![]));
    }
    v_out = V::list(vec![]);
    'l21: for x20 in rt::iter(&V::tuple(vec![rt::g(n::G_DISLIKE), rt::g(n::G_NOT_MY_THING), rt::g(n::G_NO_FOR_ME), rt::g(n::G_NO_FOOD_ALONE)]))? {
        v_pattern = x20;
        'l23: for x22 in rt::iter(&rt::method(&v_pattern, "finditer", &[v_text.clone()], &[])?)? {
            v_match = x22;
            v_chunk = rt::index(&rt::method(&rt::g(n::G_STOP), "split", &[rt::method(&v_match, "group", &[rt::k(K + 17 /* food */).clone()], &[])?], &[])?, &V::Int(0))?;
            v_pieces = V::list({ let mut l24: Vec<V> = Vec::new();
            for x25 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 18 /* ,|\\band\\b|\\bor\\b */).clone(), v_chunk.clone()], &[])?)? {
            let v_piece = x25;
            l24.push(self::_clean(&[rt::b(B::re_sub, &[rt::k(K + 19 /* ^(?:no|not)\\s+ */).clone(), rt::k(K + 9 /*  */).clone(), rt::strip(&v_piece)?], &[("flags", V::Int(2))])?])?);
            }
l24 });
            v_pieces = V::list({ let mut l26: Vec<V> = Vec::new();
            for x27 in rt::iter(&v_pieces)? {
            let v_piece = x27;
            if !rt::truthy(&v_piece) { continue; }
            l26.push(v_piece.clone());
            }
l26 });
            v_a_pair = V::Bool((rt::ge(&V::int(rt::len(&v_pieces)?), &V::Int(2))? && { let mut r30 = true;
            'g30: for x31 in rt::iter(&v_pieces)? {
            let v_piece = x31;
            if !rt::truthy(&self::_one_half(&[v_piece.clone()])?) { r30 = false; break 'g30; }
            }
r30 }));
            if (rt::is(&v_pattern, &rt::g(n::G_NO_FOOD_ALONE)) && !rt::truthy(&v_a_pair)) {
                continue 'l23;
            }
            'l33: for x32 in rt::iter(&v_pieces)? {
                v_item = x32;
                if ((rt::truthy(&self::_is_food(&[v_item.clone()])?) || rt::truthy(&v_a_pair)) && !rt::contains(&V::list({ let mut l34: Vec<V> = Vec::new();
                for x35 in rt::iter(&v_out)? {
                let u36 = rt::unpack(&x35, 2)?;
                let v_food = u36[0].clone();
                let v__at = u36[1].clone();
                l34.push(v_food.clone());
                }
l34 }), &v_item)?) {
                    let _ = rt::method(&v_out, "append", &[V::tuple(vec![v_item.clone(), rt::method(&v_match, "start", &[rt::k(K + 17 /* food */).clone()], &[])?])], &[])?;
                }
            }
        }
    }
    return Ok(v_out.clone());
}
static SIG_found: rt::Sig = rt::Sig { name: "found", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The foods a bare "no mushrooms" names, or [] when the line says anything more.
pub fn turned_down_alone(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_item = V::Undef;
    v_match = rt::method(&rt::g(n::G_NO_X_ALONE), "match", &[rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::str(&{ let o37 = v_text.clone(); if rt::truthy(&o37) { o37 } else { rt::k(K + 9 /*  */).clone() } }))?], &[])?], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::list(vec![]));
    }
    v_item = self::_clean(&[rt::method(&v_match, "group", &[rt::k(K + 17 /* food */).clone()], &[])?])?;
    if (!rt::truthy(&v_item) || rt::truthy(&rt::b(B::re_search, &[rt::k(K + 20 /* \\b(?:or|and)\\b */).clone(), v_item.clone()], &[])?)) {
        return Ok(V::list(vec![]));
    }
    return Ok(if rt::truthy(&self::_is_food(&[v_item.clone()])?) { V::list(vec![v_item.clone()]) } else { V::list(vec![]) });
}
static SIG_turned_down_alone: rt::Sig = rt::Sig { name: "turned_down_alone", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn _contains(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_food = a[1].clone();
    let mut v_root = V::Undef;
    v_root = self::_fold(&[v_food.clone()])?;
    return Ok(V::Bool({ let mut r38 = false;
    'g38: for x39 in rt::iter(&rt::method(&rt::g(n::G_WORD), "findall", &[rt::str(&{ let o40 = v_text.clone(); if rt::truthy(&o40) { o40 } else { rt::k(K + 9 /*  */).clone() } })], &[])?)? {
    let v_word = x39;
    if rt::eq(&self::_fold(&[v_word.clone()])?, &v_root) { r38 = true; break 'g38; }
    }
r38 }));
}
static SIG__contains: rt::Sig = rt::Sig { name: "_contains", params: &["text", "food"], positional: 2, vararg: false, kwarg: false };

pub fn _without_article(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    return Ok(rt::b(B::re_sub, &[rt::k(K + 21 /* ^(?:a|an|the)\\s+ */).clone(), rt::k(K + 9 /*  */).clone(), rt::strip(&v_item)?], &[("flags", V::Int(2))])?);
}
static SIG__without_article: rt::Sig = rt::Sig { name: "_without_article", params: &["item"], positional: 1, vararg: false, kwarg: false };

/// The options in "a curry, a lasagne, or a traybake".
pub fn _split_list(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_rest = a[0].clone();
    let mut v_parts = V::Undef;
    let mut v_items = V::Undef;
    v_parts = rt::b(B::re_split, &[rt::k(K + 22 /* ,\\s*|\\s+or\\s+ */).clone(), v_rest.clone()], &[])?;
    v_items = V::list({ let mut l41: Vec<V> = Vec::new();
    for x42 in rt::iter(&v_parts)? {
    let v_part = x42;
    if !rt::truthy(&rt::method(&v_part, "strip", &[rt::k(K + 23 /*  . */).clone()], &[])?) { continue; }
    l41.push(rt::b(B::re_sub, &[rt::k(K + 24 /* ^(?:or|and)\\s+ */).clone(), rt::k(K + 9 /*  */).clone(), rt::method(&v_part, "strip", &[rt::k(K + 23 /*  . */).clone()], &[])?], &[])?);
    }
l41 });
    if { let mut r43 = false;
    'g43: for x44 in rt::iter(&v_items)? {
    let v_item = x44;
    if rt::gt(&V::int(rt::len(&rt::method(&rt::g(n::G_WORD), "findall", &[v_item.clone()], &[])?)?), &V::Int(5))? { r43 = true; break 'g43; }
    }
r43 } {
        return Ok(V::None);
    }
    return Ok(v_items.clone());
}
static SIG__split_list: rt::Sig = rt::Sig { name: "_split_list", params: &["rest"], positional: 1, vararg: false, kwarg: false };

pub fn _kept_phrase(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_items = a[0].clone();
    if rt::eq(&V::int(rt::len(&v_items)?), &V::Int(1)) {
        return Ok(rt::add(&rt::index(&v_items, &V::Int(0))?, rt::k(K + 25 /*  still works */))?);
    }
    if rt::eq(&V::int(rt::len(&v_items)?), &V::Int(2)) {
        return Ok(rt::add(&rt::add(&rt::add(&rt::index(&v_items, &V::Int(0))?, rt::k(K + 26 /*  or  */))?, &rt::index(&v_items, &V::Int(1))?)?, rt::k(K + 27 /*  both still work */))?);
    }
    return Ok(rt::add(&rt::add(&rt::add(&rt::method(rt::k(K + 28 /* ,  */), "join", &[rt::slice(&v_items, &V::None, &V::Int(-1), &V::None)?], &[])?, rt::k(K + 26 /*  or  */))?, &rt::index(&v_items, &V::Int(-1))?)?, rt::k(K + 29 /*  all still work */))?);
}
static SIG__kept_phrase: rt::Sig = rt::Sig { name: "_kept_phrase", params: &["items"], positional: 1, vararg: false, kwarg: false };

/// The last answer with the disliked food taken out, or None when it does not mention it.
///
/// The reply is edited only where the food is one option in a list ("a curry, a lasagne, or a
/// traybake"), because that is where a friend would say "then leave that one out". A single
/// recipe that needs it has no alternative to keep, so the caller lets another module answer.
pub fn revise(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_foods = a[1].clone();
    let mut v_sentence = V::Undef;
    let mut v_hit = V::Undef;
    let mut v_head = V::Undef;
    let mut v_sep = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_items = V::Undef;
    let mut v_removed = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_gone = V::Undef;
    if (!rt::isa(&v_reply, &[B::str]) || !rt::truthy(&v_foods)) {
        return Ok(V::None);
    }
    'l46: for x45 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 30 /* (?<=[.!?])\\s+ */).clone(), rt::strip(&v_reply)?], &[])?)? {
        v_sentence = x45;
        v_hit = V::list({ let mut l47: Vec<V> = Vec::new();
        for x48 in rt::iter(&v_foods)? {
        let v_food = x48;
        if !rt::truthy(&self::_contains(&[v_sentence.clone(), v_food.clone()])?) { continue; }
        l47.push(v_food.clone());
        }
l47 });
        if !rt::truthy(&v_hit) {
            continue 'l46;
        }
        let w49 = rt::method(&v_sentence, "partition", &[rt::k(K + 31 /* :  */).clone()], &[])?;
        let u49 = rt::unpack(&w49, 3)?;
        v_head = u49[0].clone();
        v_sep = u49[1].clone();
        v_rest = u49[2].clone();
        if !rt::truthy(&v_sep) {
            continue 'l46;
        }
        v_items = self::_split_list(&[v_rest.clone()])?;
        if !rt::truthy(&v_items) {
            continue 'l46;
        }
        v_removed = V::list({ let mut l50: Vec<V> = Vec::new();
        for x51 in rt::iter(&v_items)? {
        let v_item = x51;
        if !{ let mut r52 = false;
        'g52: for x53 in rt::iter(&v_hit)? {
        let v_food = x53;
        if rt::truthy(&self::_contains(&[v_item.clone(), v_food.clone()])?) { r52 = true; break 'g52; }
        }
r52 } { continue; }
        l50.push(v_item.clone());
        }
l50 });
        v_kept = V::list({ let mut l54: Vec<V> = Vec::new();
        for x55 in rt::iter(&v_items)? {
        let v_item = x55;
        if !!rt::contains(&v_removed, &v_item)? { continue; }
        l54.push(v_item.clone());
        }
l54 });
        if (!rt::truthy(&v_removed) || !rt::truthy(&v_kept)) {
            continue 'l46;
        }
        v_gone = rt::add(rt::k(K + 32 /* the  */), &rt::join(rt::k(K + 33 /*  and the  */), { let mut l56: Vec<V> = Vec::new();
        for x57 in rt::iter(&v_removed)? {
        let v_item = x57;
        l56.push(self::_without_article(&[v_item.clone()])?);
        }
l56 })?)?;
        let z58 = if rt::eq(&V::int(rt::len(&v_removed)?), &V::Int(1)) { rt::k(K + 34 /*  is out */).clone() } else { rt::k(K + 35 /*  are out */).clone() };
        rt::iadd(&mut v_gone, &z58)?;
        return Ok(rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 36 /* Then  */), &v_gone)?, rt::k(K + 37 /*  —  */))?, &self::_kept_phrase(&[v_kept.clone()])?)?, rt::k(K + 38 /* . */))?);
    }
    return Ok(V::None);
}
static SIG_revise: rt::Sig = rt::Sig { name: "revise", params: &["reply", "foods"], positional: 2, vararg: false, kwarg: false };

/// A short reply to a food the user themselves will not eat, with no suggestion to edit.
pub fn left_out(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_foods = a[0].clone();
    let mut v_items = V::Undef;
    let mut v_said = V::Undef;
    v_items = rt::b(B::list, &[rt::b(B::dict_fromkeys, &[rt::generator({ let mut l59: Vec<V> = Vec::new();
    for x60 in rt::iter(&v_foods)? {
    let v_food = x60;
    if !rt::truthy(&rt::strip(&rt::str(&v_food))?) { continue; }
    l59.push(rt::strip(&rt::str(&v_food))?);
    }
l59 })], &[])?], &[])?;
    v_said = if rt::eq(&V::int(rt::len(&v_items)?), &V::Int(2)) { rt::method(rt::k(K + 26 /*  or  */), "join", &[v_items.clone()], &[])? } else { rt::method(rt::k(K + 28 /* ,  */), "join", &[v_items.clone()], &[])? };
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    return Ok(rt::add(&rt::add(rt::k(K + 39 /* Fair enough — no  */), &v_said)?, rt::k(K + 40 /*  in anything I suggest. */))?);
}
static SIG_left_out: rt::Sig = rt::Sig { name: "left_out", params: &["foods"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_WORD, rt::pattern(rt::k(K + 41 /* [a-z0-9']+ */), &V::Int(0))?);
    rt::gset(n::G_STOP, rt::pattern(rt::k(K + 42), &V::Int(0))?);
    rt::gset(n::G_DISLIKE, rt::pattern(rt::k(K + 43), &V::Int(2))?);
    rt::gset(n::G_NOT_MY_THING, rt::pattern(rt::k(K + 44), &V::Int(2))?);
    rt::gset(n::G_NO_FOR_ME, rt::pattern(rt::k(K + 45), &V::Int(2))?);
    rt::gset(n::G_NO_FOOD_ALONE, rt::pattern(rt::k(K + 46), &V::Int(2))?);
    rt::gset(n::G_GENERIC, rt::b(B::frozenset, &[rt::split(rt::k(K + 47))?], &[])?);
    rt::gset(n::G_PRONOUN, rt::b(B::frozenset, &[rt::split(rt::k(K + 48))?], &[])?);
    rt::gset(n::G_EXTRA, rt::b(B::frozenset, &[rt::split(rt::k(K + 49))?], &[])?);
    rt::gset(n::G__KNOWN, V::None);
    rt::gset(n::G__fold, rt::def(&SIG__fold, vec![], self::_fold));
    rt::gset(n::G__known, rt::def(&SIG__known, vec![], self::_known));
    rt::gset(n::G__WHEN, rt::pattern(rt::k(K + 50), &V::Int(2))?);
    rt::gset(n::G__clean, rt::def(&SIG__clean, vec![], self::_clean));
    rt::gset(n::G_DRINK_PAIR, rt::b(B::frozenset, &[rt::split(rt::k(K + 51))?], &[])?);
    rt::gset(n::G__one_half, rt::def(&SIG__one_half, vec![], self::_one_half));
    rt::gset(n::G__is_food, rt::def(&SIG__is_food, vec![], self::_is_food));
    rt::gset(n::G_plain, rt::def(&SIG_plain, vec![V::Undef, V::Bool(false)], self::plain));
    rt::gset(n::G_found, rt::def(&SIG_found, vec![], self::found));
    rt::gset(n::G_NO_X_ALONE, rt::pattern(rt::k(K + 52), &V::Int(2))?);
    rt::gset(n::G_turned_down_alone, rt::def(&SIG_turned_down_alone, vec![], self::turned_down_alone));
    rt::gset(n::G__contains, rt::def(&SIG__contains, vec![], self::_contains));
    rt::gset(n::G__without_article, rt::def(&SIG__without_article, vec![], self::_without_article));
    rt::gset(n::G__split_list, rt::def(&SIG__split_list, vec![], self::_split_list));
    rt::gset(n::G__kept_phrase, rt::def(&SIG__kept_phrase, vec![], self::_kept_phrase));
    rt::gset(n::G_revise, rt::def(&SIG_revise, vec![], self::revise));
    rt::gset(n::G_left_out, rt::def(&SIG_left_out, vec![], self::left_out));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
