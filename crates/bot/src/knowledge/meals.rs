//! Generated from `bot/knowledge/meals.py` by tools/py2rs.py.
//!
//! Meal ideas: what to cook tonight, and what to make from what is already in the kitchen.
//!
//! The answers lane owns this domain. bot/knowledge/cooking.py holds techniques and timings
//! (how long to roast a chicken, why rice goes sticky); this file holds dishes, keyed by the
//! ingredients they use and how long they take. One row therefore answers every way of asking
//! for it: "what should I cook tonight", "anything quick with eggs", "I have spinach and
//! potatoes, what can I make", "something without meat".
//!
//! The reply is composed rather than canned: the picker reads the ingredients the line names
//! (memory["understood"]), drops dishes that clash with a limit the person set (no meat, no
//! cheese, vegan, a time limit), prefers the dish that uses most of what they have, and does
//! not offer the dish it just offered. So a new ingredient or a new dish is one row of data,
//! not a new rule.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 219;
const K: u32 = 36842;

/// Where this module keeps its names.
pub mod n {
    pub const G_functools: u32 = 18776;
    pub const G_random: u32 = 18777;
    pub const G_re: u32 = 18778;
    pub const G_not_a_mark_on_a_thing: u32 = 18779;
    pub const G__not_an_argument: u32 = 18780;
    pub const G_KIDS_IDEA: u32 = 18781;
    pub const G_a_dish_is_already_the_plan: u32 = 18782;
    pub const G_BRING_NOT_FOOD: u32 = 18783;
    pub const G_fit: u32 = 18784;
    pub const G_line_as_read: u32 = 18785;
    pub const G_entry: u32 = 18786;
    pub const G_says_it_has_gone_off: u32 = 18787;
    pub const G_ANSWERS: u32 = 18788;
    pub const G_SAID_AS: u32 = 18789;
    pub const G_Dish: u32 = 18790;
    pub const G_FAVOURITES: u32 = 18791;
    pub const G_SHOW_OFF: u32 = 18792;
    pub const G_DISHES: u32 = 18793;
    pub const G_INGREDIENTS: u32 = 18794;
    pub const G_IN_A_DISH: u32 = 18795;
    pub const G_FISH_INGREDIENTS: u32 = 18796;
    pub const G_WORD: u32 = 18797;
    pub const G_DISH_STYLE: u32 = 18798;
    pub const G_STYLE_WANT: u32 = 18799;
    pub const G_STYLE_CUES: u32 = 18800;
    pub const G_CARRY_ASK: u32 = 18801;
    pub const G_CARRY_REPLIES: u32 = 18802;
    pub const G_CHEAP_ASK: u32 = 18803;
    pub const G_LIGHT_ASK: u32 = 18804;
    pub const G_LIGHT_SET: u32 = 18805;
    pub const G_SMALL_PEOPLE: u32 = 18806;
    pub const G_CHILD_AT_TABLE: u32 = 18807;
    pub const G_EVENT_WORDS: u32 = 18808;
    pub const G_BEFORE_EVENT: u32 = 18809;
    pub const G_MEAL_WORD: u32 = 18810;
    pub const G_CHEAP_SET: u32 = 18811;
    pub const G_CHEAP: u32 = 18812;
    pub const G_cheap: u32 = 18813;
    pub const G_FOOD_WORDS: u32 = 18814;
    pub const G_NO_MEAT: u32 = 18815;
    pub const G_NO_CHEESE: u32 = 18816;
    pub const G_NO_CUE: u32 = 18817;
    pub const G_NO_GAP: u32 = 18818;
    pub const G_GAME_WORDS: u32 = 18819;
    pub const G_TECHNIQUE: u32 = 18820;
    pub const G_USE_UP_TECHNIQUE: u32 = 18821;
    pub const G_USE_UP: u32 = 18822;
    pub const G_UP_GREENS: u32 = 18823;
    pub const G_UP_ALLIUMS: u32 = 18824;
    pub const G_UP_ROOTS: u32 = 18825;
    pub const G_UP_SOFT: u32 = 18826;
    pub const G_UP_GRAINS: u32 = 18827;
    pub const G_UP_FRUIT: u32 = 18828;
    pub const G_UP_MEAT: u32 = 18829;
    pub const G_UP_FISH: u32 = 18830;
    pub const G_UP_CLASSES: u32 = 18831;
    pub const G_UP_FOODS: u32 = 18832;
    pub const G__UP_FOOD_SET: u32 = 18833;
    pub const G_USE_DISH_WORDS: u32 = 18834;
    pub const G__up_food: u32 = 18835;
    pub const G_idea_is_a_dish: u32 = 18836;
    pub const G_named_food: u32 = 18837;
    pub const G_use_it_up: u32 = 18838;
    pub const G_QUICK: u32 = 18839;
    pub const G_BEDTIME: u32 = 18840;
    pub const G_HUNGRY: u32 = 18841;
    pub const G_IMPRESS: u32 = 18842;
    pub const G_IMPRESS_ASK: u32 = 18843;
    pub const G_IMPRESS_FOR: u32 = 18844;
    pub const G_IMPRESS_WORTH: u32 = 18845;
    pub const G_NOT_A_MEAL: u32 = 18846;
    pub const G_ANOTHER_MEAL: u32 = 18847;
    pub const G_NOT_FOR_ME: u32 = 18848;
    pub const G_HEALTH: u32 = 18849;
    pub const G_NO_DAIRY: u32 = 18850;
    pub const G_UNWELL: u32 = 18851;
    pub const G_SICK_OF: u32 = 18852;
    pub const G_CONDITION: u32 = 18853;
    pub const G_EMPTY: u32 = 18854;
    pub const G_NOT_AN_IDEA: u32 = 18855;
    pub const G_HOW_TO: u32 = 18856;
    pub const G_SOUP_NAMED: u32 = 18857;
    pub const G_OWN_MEAL: u32 = 18858;
    pub const G_OTHER_PEOPLE: u32 = 18859;
    pub const G_BROKEN: u32 = 18860;
    pub const G_WHAT_GOES: u32 = 18861;
    pub const G_NOT_MY_KITCHEN: u32 = 18862;
    pub const G_MEASURING: u32 = 18863;
    pub const G_SLEEP: u32 = 18864;
    pub const G_DRINK: u32 = 18865;
    pub const G_AILING_PLANT: u32 = 18866;
    pub const G_NOT_A_DISH: u32 = 18867;
    pub const G_REPAIR: u32 = 18868;
    pub const G_MONEY_MATTERS: u32 = 18869;
    pub const G_SAYING: u32 = 18870;
    pub const G_NOT_MINE: u32 = 18871;
    pub const G_NOT_MINE_ENTRY: u32 = 18872;
    pub const G_NOT_MINE_OUT: u32 = 18873;
    pub const G_NOT_MINE_ASK: u32 = 18874;
    pub const G_NOT_MINE_CHEAP: u32 = 18875;
    pub const G_OPENERS: u32 = 18876;
    pub const G_TIMES: u32 = 18877;
    pub const G_TOTAL_TIMES: u32 = 18878;
    pub const G_COOK_TIME: u32 = 18879;
    pub const G_FOLLOW_ON: u32 = 18880;
    pub const G_FOLLOW_ON_NO_CHEESE: u32 = 18881;
    pub const G__variant: u32 = 18882;
    pub const G_NOT_A_MEAL_SUBJECT: u32 = 18883;
    pub const G_DESSERT_ASK: u32 = 18884;
    pub const G_MAKING_AT_HOME: u32 = 18885;
    pub const G_TECHNIQUE_ASK: u32 = 18886;
    pub const G_USE_UP_ASK: u32 = 18887;
    pub const G_NO_HAVE: u32 = 18888;
    pub const G_NO_HAVE_GAP: u32 = 18889;
    pub const G__no_have: u32 = 18890;
    pub const G_DOUBLE_NO: u32 = 18891;
    pub const G__ruled_out: u32 = 18892;
    pub const G__the_fish_are_out: u32 = 18893;
    pub const G__is_the_ruled_out_food: u32 = 18894;
    pub const G__named: u32 = 18895;
    pub const G__clock: u32 = 18896;
    pub const G__NO_MEAT_BLOCKER: u32 = 18897;
    pub const G__no_meat: u32 = 18898;
    pub const G__later: u32 = 18899;
    pub const G_LUNCH_ASK: u32 = 18900;
    pub const G_IDEA_ASK: u32 = 18901;
    pub const G__limits: u32 = 18902;
    pub const G__fits: u32 = 18903;
    pub const G__rotate: u32 = 18904;
    pub const G_GRACE: u32 = 18905;
    pub const G_HARD_CLOCK: u32 = 18906;
    pub const G_STAPLE: u32 = 18907;
    pub const G__spread: u32 = 18908;
    pub const G_DISH_SHAPES: u32 = 18909;
    pub const G__shape: u32 = 18910;
    pub const G__best: u32 = 18911;
    pub const G_UNCOUNTABLE: u32 = 18912;
    pub const G__prose: u32 = 18913;
    pub const G__stick: u32 = 18914;
    pub const G_DAIRY_EXTRAS: u32 = 18915;
    pub const G__without_dairy: u32 = 18916;
    pub const G__times: u32 = 18917;
    pub const G__describe: u32 = 18918;
    pub const G_use_up: u32 = 18919;
    pub const G__plan: u32 = 18920;
    pub const G_ASK_WORDS: u32 = 18921;
    pub const G_DIET_SAID: u32 = 18922;
    pub const G_ACK_WORDS: u32 = 18923;
    pub const G_DIET_WORDS: u32 = 18924;
    pub const G_ASK_CUES: u32 = 18925;
    pub const G_ASK_IN_NEWS: u32 = 18926;
    pub const G_reads_as_news: u32 = 18927;
    pub const G_asks_for_a_meal: u32 = 18928;
    pub const G_says_a_diet: u32 = 18929;
    pub const G__carry: u32 = 18930;
    pub const G__kitchen_answer: u32 = 18931;
    pub const G_GLUTEN: u32 = 18932;
    pub const G__said_about: u32 = 18933;
    pub const G__diet_said: u32 = 18934;
    pub const G__fresh: u32 = 18935;
    pub const G_CROWD_SAID: u32 = 18936;
    pub const G_CROWD_ASK: u32 = 18937;
    pub const G__crowd_answer: u32 = 18938;
    pub const G_COUNT_WORDS: u32 = 18939;
    pub const G__count_word: u32 = 18940;
    pub const G__AGE_SHAPE: u32 = 18941;
    pub const G__for_a_table: u32 = 18942;
    pub const G_KITCHEN_WORDS: u32 = 18943;
    pub const G_WITH_ASK: u32 = 18944;
    pub const G_RECIPE_FOR: u32 = 18945;
    pub const G_NOT_A_DISH_NAME: u32 = 18946;
    pub const G_COMPANY: u32 = 18947;
    pub const G_NOT_AN_INGREDIENT: u32 = 18948;
    pub const G__company: u32 = 18949;
    pub const G__unknown_ingredient: u32 = 18950;
    pub const G__unknown_dish_recipe: u32 = 18951;
    pub const G_unknown_food: u32 = 18952;
    pub const G_NOT_FOOD_LIMITS: u32 = 18953;
    pub const G_WITHOUT_WORD: u32 = 18954;
    pub const G__something_it_has_not_got: u32 = 18955;
    pub const G_suggest: u32 = 18956;
    pub const G_TAKEOUT_PICKS: u32 = 18957;
    pub const G_TAKEOUT_PLACES: u32 = 18958;
    pub const G_TAKEOUT_ASK: u32 = 18959;
    pub const G__takeout_pick: u32 = 18960;
    pub const G__counters_named: u32 = 18961;
    pub const G_DEFINITION_SHAPE: u32 = 18962;
    pub const G_ASKING_WORDS: u32 = 18963;
    pub const G__one_counter: u32 = 18964;
    pub const G_SPOILT_FOOD: u32 = 18965;
    pub const G__not_a_mark_and_not_a_row: u32 = 18966;
    pub const G_ENTRIES: u32 = 18967;
    pub const G__row: u32 = 18968;
}


pub fn Dish___init__(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_self = a[0].clone();
    let mut v_name = a[1].clone();
    let mut v_uses = a[2].clone();
    let mut v_minutes = a[3].clone();
    let mut v_diet = a[4].clone();
    let mut v_how = a[5].clone();
    let w1 = v_name.clone();
    rt::setattr(&v_self, "name", w1)?;
    let w2 = rt::method(&rt::g(n::G_SAID_AS), "get", &[v_name.clone(), v_name.clone()], &[])?;
    rt::setattr(&v_self, "said", w2)?;
    let w3 = rt::b(B::tuple, &[v_uses.clone()], &[])?;
    rt::setattr(&v_self, "uses", w3)?;
    let w4 = v_minutes.clone();
    rt::setattr(&v_self, "minutes", w4)?;
    let w5 = v_diet.clone();
    rt::setattr(&v_self, "diet", w5)?;
    let w6 = v_how.clone();
    rt::setattr(&v_self, "how", w6)?;
    let w7 = V::Bool(rt::contains(&rt::g(n::G_FAVOURITES), &v_name)?);
    rt::setattr(&v_self, "favourite", w7)?;
    Ok(V::None)
}
static SIG_Dish___init__: rt::Sig = rt::Sig { name: "__init__", params: &["self", "name", "uses", "minutes", "diet", "how"], positional: 6, vararg: false, kwarg: false };
fn Dish___init___defaults() -> R<Vec<V>> { Ok(vec![]) }

pub fn Dish___repr__(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_self = a[0].clone();
    return Ok({ let mut s8 = String::new(); s8.push_str("<Dish "); rt::push_str(&mut s8, &rt::getattr(&v_self, "name")?); s8.push_str(">"); V::from(s8) });
}
static SIG_Dish___repr__: rt::Sig = rt::Sig { name: "__repr__", params: &["self"], positional: 1, vararg: false, kwarg: false };
fn Dish___repr___defaults() -> R<Vec<V>> { Ok(vec![]) }
static CLASS_Dish: rt::Class = rt::Class { name: "Dish", methods: &[("__init__", &SIG_Dish___init__, Dish___init__, Dish___init___defaults), ("__repr__", &SIG_Dish___repr__, Dish___repr__, Dish___repr___defaults)] };

/// A dish a tight month can carry: nothing bought fresh and skippable in it.
pub fn cheap(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    return Ok(V::Bool({ let mut r9 = true;
    'g9: for x10 in rt::iter(&rt::getattr(&v_item, "uses")?)? {
    let v_use = x10;
    if !rt::contains(&rt::g(n::G_CHEAP), &v_use)? { r9 = false; break 'g9; }
    }
r9 }));
}
static SIG_cheap: rt::Sig = rt::Sig { name: "cheap", params: &["item"], positional: 1, vararg: false, kwarg: false };

/// The first food in the line this table answers, as the line spells it.
pub fn _up_food(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    'l12: for x11 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w13 = x11;
        let u13 = rt::unpack(&w13, 2)?;
        v_index = u13[0].clone();
        v_word = u13[1].clone();
        if rt::contains(&rt::g(n::G__UP_FOOD_SET), &v_word)? {
            return Ok(v_word.clone());
        }
        if (rt::lt(&rt::add(&v_index, &V::Int(1))?, &V::int(rt::len(&v_words)?))? && rt::contains(&rt::g(n::G__UP_FOOD_SET), &rt::method(rt::k(K + 0 /*   */), "join", &[rt::slice(&v_words, &v_index, &rt::add(&v_index, &V::Int(2))?, &V::None)?], &[])?)?) {
            return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[rt::slice(&v_words, &v_index, &rt::add(&v_index, &V::Int(2))?, &V::None)?], &[])?);
        }
    }
    return Ok(V::None);
}
static SIG__up_food: rt::Sig = rt::Sig { name: "_up_food", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// True when a pantry idea is a way to use the food up rather than how to cook it raw.
pub fn idea_is_a_dish(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_idea = a[0].clone();
    return Ok(V::Bool({ let mut r14 = false;
    'g14: for x15 in rt::iter(&rt::g(n::G_USE_DISH_WORDS))? {
    let v_word = x15;
    if rt::contains(&rt::lower(&rt::str(&{ let o16 = v_idea.clone(); if rt::truthy(&o16) { o16 } else { rt::k(K + 1 /*  */).clone() } }))?, &v_word)? { r14 = true; break 'g14; }
    }
r14 }));
}
static SIG_idea_is_a_dish: rt::Sig = rt::Sig { name: "idea_is_a_dish", params: &["idea"], positional: 1, vararg: false, kwarg: false };

/// The food a line names, preferring the kind this table knows, or None.
pub fn named_food(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_named = V::Undef;
    v_named = { let o19 = self::_up_food(&[v_words.clone()])?; if rt::truthy(&o19) { o19 } else { self::_named(&[{ let o18 = v_understood.clone(); if rt::truthy(&o18) { o18 } else { V::dict(rt::Dict::default()) } }])? } };
    if rt::isa(&v_named, &[B::list, B::tuple]) {
        v_named = if rt::truthy(&v_named) { rt::index(&v_named, &V::Int(0))? } else { V::None };
    }
    return Ok({ let o20 = v_named.clone(); if rt::truthy(&o20) { o20 } else { V::None } });
}
static SIG_named_food: rt::Sig = rt::Sig { name: "named_food", params: &["words", "understood"], positional: 2, vararg: false, kwarg: false };

/// How to use up a spare or cooked food, told by the kind of food it is, naming it.
pub fn use_it_up(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_name = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_folded = V::Undef;
    let mut v_words = V::Undef;
    let mut v_move = V::Undef;
    v_said = rt::strip(&rt::str(&{ let o21 = v_name.clone(); if rt::truthy(&o21) { o21 } else { rt::k(K + 1 /*  */).clone() } }))?;
    v_folded = rt::lower(&v_said)?;
    'l23: for x22 in rt::iter(&rt::g(n::G_UP_CLASSES))? {
        let w24 = x22;
        let u24 = rt::unpack(&w24, 2)?;
        v_words = u24[0].clone();
        v_move = u24[1].clone();
        if rt::contains(&v_words, &v_folded)? {
            return Ok(rt::rem(rt::k(K + 2 /* Leftover %s: %s */), &V::tuple(vec![v_said.clone(), v_move.clone()]))?);
        }
    }
    'l26: for x25 in rt::iter(&rt::g(n::G_UP_CLASSES))? {
        let w27 = x25;
        let u27 = rt::unpack(&w27, 2)?;
        v_words = u27[0].clone();
        v_move = u27[1].clone();
        if { let mut r28 = false;
        'g28: for x29 in rt::iter(&v_words)? {
        let v_word = x29;
        if (rt::truthy(&rt::method(&v_folded, "endswith", &[rt::add(rt::k(K + 0 /*   */), &v_word)?], &[])?) || rt::truthy(&rt::method(&v_folded, "startswith", &[rt::add(&v_word, rt::k(K + 0 /*   */))?], &[])?)) { r28 = true; break 'g28; }
        }
r28 } {
            return Ok(rt::rem(rt::k(K + 2 /* Leftover %s: %s */), &V::tuple(vec![v_said.clone(), v_move.clone()]))?);
        }
    }
    return Ok(rt::rem(rt::k(K + 3), &v_said)?);
}
static SIG_use_it_up: rt::Sig = rt::Sig { name: "use_it_up", params: &["name"], positional: 1, vararg: false, kwarg: false };

/// One of options, varied by the line itself rather than by the turn count alone.
pub fn _variant(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_options = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_turns = V::Undef;
    let mut v_clean = V::Undef;
    let mut v_seed = V::Undef;
    v_turns = { let o30 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o30) { o30 } else { V::list(vec![]) } };
    v_clean = if rt::isa(&v_understood, &[B::dict]) { { let o31 = rt::get(&v_understood, rt::k(K + 5 /* clean */))?; if rt::truthy(&o31) { o31 } else { rt::k(K + 1 /*  */).clone() } } } else { rt::k(K + 1 /*  */).clone() };
    v_seed = rt::add(&rt::mul(&V::int(rt::len(&v_turns)?), &V::Int(7919))?, &rt::b(B::sum, &[rt::generator({ let mut l32: Vec<V> = Vec::new();
    for x33 in rt::iter(&v_clean)? {
    let v_c = x33;
    l32.push(rt::b(B::ord, &[v_c.clone()], &[])?);
    }
l32 })], &[])?)?;
    return Ok(rt::method(&rt::b(B::random_Random, &[v_seed.clone()], &[])?, "choice", &[rt::b(B::list, &[v_options.clone()], &[])?], &[])?);
}
static SIG__variant: rt::Sig = rt::Sig { name: "_variant", params: &["options", "understood", "memory"], positional: 3, vararg: false, kwarg: false };

/// The "no X" pattern for one cue and one ingredient, compiled once.
///
/// `_ruled_out` asks for one pattern per cue and per ingredient form - about 13k of them for a
/// single meal line - and `re` caches only 512 compiled patterns, so every one of those was
/// compiled again on every turn: 5-7 s of a reply that reads a line and picks a dish. The
/// pattern depends on nothing but these two words, so it is built once and kept.
pub fn _no_have(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_cue = a[0].clone();
    let mut v_shape = a[1].clone();
    return Ok(rt::b(B::re_compile, &[rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 6 /* (?<![a-z]) */), &rt::b(B::re_escape, &[v_cue.clone()], &[])?)?, &rt::g(n::G_NO_HAVE_GAP))?, rt::k(K + 0 /*   */))?, &rt::b(B::re_escape, &[v_shape.clone()], &[])?)?, rt::k(K + 7 /* (?![a-z]) */))?], &[])?);
}
static SIG__no_have: rt::Sig = rt::Sig { name: "_no_have", params: &["cue", "shape"], positional: 2, vararg: false, kwarg: false };

/// The ingredients the line rules out: "anything but pasta", "ive had enough rice".
pub fn _ruled_out(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_plain = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_out = V::Undef;
    let mut v_ingredient = V::Undef;
    let mut v_forms = V::Undef;
    let mut v_form = V::Undef;
    let mut v_shape = V::Undef;
    let mut v_cue = V::Undef;
    v_plain = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::method(rt::k(K + 0 /*   */), "join", &[rt::method(&rt::g(n::G_WORD), "findall", &[rt::method(&v_text, "replace", &[rt::k(K + 8 /* ' */).clone(), rt::k(K + 1 /*  */).clone()], &[])?], &[])?], &[])?)?, rt::k(K + 0 /*   */))?;
    'l35: for x34 in rt::iter(&rt::g(n::G_DOUBLE_NO))? {
        v_phrase = x34;
        if rt::contains(&v_plain, &{ let mut s36 = String::new(); s36.push_str(" "); rt::push_str(&mut s36, &v_phrase); s36.push_str(" "); V::from(s36) })? {
            v_plain = rt::method(&v_plain, "replace", &[{ let mut s37 = String::new(); s37.push_str(" "); rt::push_str(&mut s37, &v_phrase); s37.push_str(" "); V::from(s37) }, rt::k(K + 0 /*   */).clone()], &[])?;
        }
    }
    v_out = rt::b(B::set, &[], &[])?;
    'l39: for x38 in rt::iter(&rt::method(&rt::g(n::G_INGREDIENTS), "items", &[], &[])?)? {
        let w40 = x38;
        let u40 = rt::unpack(&w40, 2)?;
        v_ingredient = u40[0].clone();
        v_forms = u40[1].clone();
        'l42: for x41 in rt::iter(&v_forms)? {
            v_form = x41;
            if (!rt::truthy(&rt::method(&v_form, "isalpha", &[], &[])?) && !rt::contains(&v_form, rt::k(K + 0 /*   */))?) {
                continue 'l42;
            }
            if !rt::truthy(&rt::method(&v_form, "isalpha", &[], &[])?) {
                v_shape = rt::method(&v_form, "replace", &[rt::k(K + 8 /* ' */).clone(), rt::k(K + 1 /*  */).clone()], &[])?;
            } else {
                v_shape = v_form.clone();
            }
            if !rt::contains(&v_plain, &{ let mut s43 = String::new(); s43.push_str(" "); rt::push_str(&mut s43, &v_shape); s43.push_str(" "); V::from(s43) })? {
                continue 'l42;
            }
            let mut else45 = true;
            'l45: for x44 in rt::iter(&rt::g(n::G_NO_CUE))? {
                v_cue = x44;
                if { let mut r46 = false;
                'g46: for x47 in rt::iter(&rt::g(n::G_NO_GAP))? {
                let v_gap = x47;
                if rt::contains(&v_plain, &{ let mut s48 = String::new(); s48.push_str(" "); rt::push_str(&mut s48, &v_cue); rt::push_str(&mut s48, &v_gap); s48.push_str(" "); rt::push_str(&mut s48, &v_shape); s48.push_str(" "); V::from(s48) })? { r46 = true; break 'g46; }
                }
r46 } {
                    let _ = rt::method(&v_out, "add", &[v_ingredient.clone()], &[])?;
                    else45 = false;
                    break 'l45;
                }
            }
            if else45 {
                'l50: for x49 in rt::iter(&rt::g(n::G_NO_HAVE))? {
                    v_cue = x49;
                    if rt::truthy(&rt::method(&rt::call(&rt::g(n::G__no_have), &[v_cue.clone(), v_shape.clone()], &[])?, "search", &[v_plain.clone()], &[])?) {
                        let _ = rt::method(&v_out, "add", &[v_ingredient.clone()], &[])?;
                        break 'l50;
                    }
                }
            }
        }
    }
    return Ok(v_out.clone());
}
static SIG__ruled_out: rt::Sig = rt::Sig { name: "_ruled_out", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when it is fish itself that is out, not one fish named by itself.
///
/// "i dont eat fish", "no seafood" and "allergic to fish" are about the family, so every fish in
/// FISH_INGREDIENTS goes; "i dont eat salmon" is about the salmon, and the other fish stay.
pub fn _the_fish_are_out(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_diet = a[1].clone();
    let mut v_plain = V::Undef;
    let mut v_cue = V::Undef;
    let mut v_family = V::Undef;
    v_plain = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::method(rt::k(K + 0 /*   */), "join", &[rt::method(&rt::g(n::G_WORD), "findall", &[rt::method(&v_clean, "replace", &[rt::k(K + 8 /* ' */).clone(), rt::k(K + 1 /*  */).clone()], &[])?], &[])?], &[])?)?, rt::k(K + 0 /*   */))?;
    'l52: for x51 in rt::iter(&rt::g(n::G_NO_CUE))? {
        v_cue = x51;
        'l54: for x53 in rt::iter(rt::k(K + 9))? {
            v_family = x53;
            if rt::contains(&v_plain, &{ let mut s55 = String::new(); s55.push_str(" "); rt::push_str(&mut s55, &v_cue); s55.push_str(" "); rt::push_str(&mut s55, &v_family); s55.push_str(" "); V::from(s55) })? {
                return Ok(V::Bool(true));
            }
        }
    }
    v_diet = rt::lower(&{ let o56 = v_diet.clone(); if rt::truthy(&o56) { o56 } else { rt::k(K + 1 /*  */).clone() } })?;
    return Ok(V::Bool((rt::contains(&v_diet, rt::k(K + 11 /* fish */))? || rt::contains(&v_diet, rt::k(K + 10 /* seafood */))?)));
}
static SIG__the_fish_are_out: rt::Sig = rt::Sig { name: "_the_fish_are_out", params: &["clean", "diet"], positional: 2, vararg: false, kwarg: false };

/// Whether a food word in the line is one of the foods the line rules out.
///
/// `_ruled_out` answers with the pantry's name for the food, and a line says one of its forms:
/// "i cant stand fish what can i cook" rules out `white fish`, and "fish" is a form of it. The
/// caller has the word from the line and needs to know whether it is the same food, which is not
/// the same question as whether the two spellings match.
pub fn _is_the_ruled_out_food(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_ingredient = V::Undef;
    let mut v_form = V::Undef;
    v_word = rt::lower(&rt::strip(&v_word)?)?;
    if !rt::truthy(&v_word) {
        return Ok(V::Bool(false));
    }
    'l58: for x57 in rt::iter(&self::_ruled_out(&[v_text.clone()])?)? {
        v_ingredient = x57;
        'l60: for x59 in rt::iter(&rt::add(&rt::method(&rt::g(n::G_INGREDIENTS), "get", &[v_ingredient.clone(), rt::k(K + 12).clone()], &[])?, &V::tuple(vec![v_ingredient.clone()]))?)? {
            v_form = x59;
            v_form = rt::lower(&rt::strip(&v_form)?)?;
            if (rt::eq(&v_form, &v_word) || rt::truthy(&rt::method(&v_form, "startswith", &[v_word.clone()], &[])?) || rt::truthy(&rt::method(&v_word, "startswith", &[v_form.clone()], &[])?)) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__is_the_ruled_out_food: rt::Sig = rt::Sig { name: "_is_the_ruled_out_food", params: &["word", "text"], positional: 2, vararg: false, kwarg: false };

/// The canonical ingredients the line names, in the order they are mentioned.
///
/// It reads the words as typed and the tidied line the understanding engine keeps in
/// "norm", so a slip it has already fixed ("tomartoes", "potatos") still finds the thing.
pub fn _named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_tidied = V::Undef;
    let mut v_word = V::Undef;
    let mut v_text = V::Undef;
    let mut v_found = V::Undef;
    let mut v_ingredient = V::Undef;
    let mut v_forms = V::Undef;
    let mut v_phrases = V::Undef;
    let mut v_hit = V::Undef;
    let mut v_phrase = V::Undef;
    v_words = rt::b(B::list, &[{ let o61 = rt::get(&v_understood, rt::k(K + 13 /* words */))?; if rt::truthy(&o61) { o61 } else { V::list(vec![]) } }], &[])?;
    v_tidied = rt::get(&v_understood, rt::k(K + 14 /* norm_text */))?;
    if !rt::isa(&v_tidied, &[B::str]) {
        v_tidied = rt::method(rt::k(K + 0 /*   */), "join", &[{ let o62 = rt::get(&v_understood, rt::k(K + 15 /* norm */))?; if rt::truthy(&o62) { o62 } else { V::list(vec![]) } }], &[])?;
    }
    'l64: for x63 in rt::iter(&rt::method(&rt::g(n::G_WORD), "findall", &[v_tidied.clone()], &[])?)? {
        v_word = x63;
        if !rt::contains(&v_words, &v_word)? {
            let _ = rt::method(&v_words, "append", &[v_word.clone()], &[])?;
        }
    }
    v_text = rt::method(rt::k(K + 0 /*   */), "join", &[v_words.clone()], &[])?;
    v_found = V::list(vec![]);
    'l66: for x65 in rt::iter(&rt::method(&rt::g(n::G_INGREDIENTS), "items", &[], &[])?)? {
        let w67 = x65;
        let u67 = rt::unpack(&w67, 2)?;
        v_ingredient = u67[0].clone();
        v_forms = u67[1].clone();
        v_phrases = V::list({ let mut l68: Vec<V> = Vec::new();
        for x69 in rt::iter(&v_forms)? {
        let v_form = x69;
        if !!rt::truthy(&rt::method(&v_form, "isalpha", &[], &[])?) { continue; }
        l68.push(v_form.clone());
        }
l68 });
        v_hit = V::list({ let mut l70: Vec<V> = Vec::new();
        for x71 in rt::iter(&v_phrases)? {
        let v_phrase = x71;
        if !rt::contains(&v_text, &v_phrase)? { continue; }
        l70.push(v_phrase.clone());
        }
l70 });
        if rt::truthy(&v_hit) {
            let _ = rt::method(&v_found, "append", &[v_ingredient.clone()], &[])?;
            'l73: for x72 in rt::iter(&v_hit)? {
                v_phrase = x72;
                v_text = rt::method(&v_text, "replace", &[v_phrase.clone(), rt::k(K + 0 /*   */).clone()], &[])?;
                v_words = V::list({ let mut l74: Vec<V> = Vec::new();
                for x75 in rt::iter(&v_words)? {
                let v_w = x75;
                if !!rt::contains(&v_phrase, &v_w)? { continue; }
                l74.push(v_w.clone());
                }
l74 });
            }
        }
    }
    'l77: for x76 in rt::iter(&rt::method(&rt::g(n::G_INGREDIENTS), "items", &[], &[])?)? {
        let w78 = x76;
        let u78 = rt::unpack(&w78, 2)?;
        v_ingredient = u78[0].clone();
        v_forms = u78[1].clone();
        if rt::contains(&v_found, &v_ingredient)? {
            continue 'l77;
        }
        if { let mut r79 = false;
        'g79: for x80 in rt::iter(&v_forms)? {
        let v_form = x80;
        if !rt::truthy(&rt::method(&v_form, "isalpha", &[], &[])?) { continue; }
        if rt::contains(&v_words, &v_form)? { r79 = true; break 'g79; }
        }
r79 } {
            let _ = rt::method(&v_found, "append", &[v_ingredient.clone()], &[])?;
        }
    }
    return Ok(v_found.clone());
}
static SIG__named: rt::Sig = rt::Sig { name: "_named", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The minutes a line allows, from "20 minutes" or "half an hour", else None.
pub fn _clock(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_numbers = a[0].clone();
    let mut v_number = V::Undef;
    let mut v_value = V::Undef;
    'l83: for x81 in rt::iter(&{ let o82 = v_numbers.clone(); if rt::truthy(&o82) { o82 } else { rt::k(K + 12).clone() } })? {
        v_number = x81;
        if !rt::isa(&v_number, &[B::dict]) {
            continue 'l83;
        }
        if !rt::contains(rt::k(K + 16), &rt::get(&v_number, rt::k(K + 17 /* unit */))?)? {
            continue 'l83;
        }
        let r84: Result<(), rt::Exc> = 't84: {
            v_value = rt::tr!('t84, rt::b(B::int, &[rt::tr!('t84, rt::get(&v_number, rt::k(K + 18 /* value */)))], &[]));
            Ok(())
        };
        if let Err(e84) = r84 {
            if e84.is(&[rt::Kind::TypeError, rt::Kind::ValueError]) {
                continue 'l83;
            } else
            {
            return Err(e84);
            }
        }
        if rt::gt(&v_value, &V::Int(0))? {
            return Ok(v_value.clone());
        }
    }
    return Ok(V::None);
}
static SIG__clock: rt::Sig = rt::Sig { name: "_clock", params: &["numbers"], positional: 1, vararg: false, kwarg: false };

/// A line that rules meat out, in whatever order the words come.
///
/// "im vegetarian" and "no meat" are the plain forms. "she doesnt eat meat" puts the meat
/// after the negative, so the words just after a "no", "without" or "doesnt eat" are read
/// too. Only whole words count and only a few words of slack, so "i know meat is pricey" and
/// "i have no time to cook chicken" are not a diet.
pub fn _no_meat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_cue = V::Undef;
    let mut v_cue_words = V::Undef;
    let mut v_width = V::Undef;
    let mut v_start = V::Undef;
    let mut v_same = V::Undef;
    let mut v_after = V::Undef;
    if { let mut r85 = false;
    'g85: for x86 in rt::iter(&rt::g(n::G_NO_MEAT))? {
    let v_cue = x86;
    if rt::contains(&v_text, &v_cue)? { r85 = true; break 'g85; }
    }
r85 } {
        return Ok(V::Bool(true));
    }
    v_words = V::list({ let mut l87: Vec<V> = Vec::new();
    for x88 in rt::iter(&rt::split(&v_text)?)? {
    let v_word = x88;
    l87.push(rt::method(&v_word, "strip", &[rt::k(K + 19 /* ,.!?;: */).clone()], &[])?);
    }
l87 });
    'l90: for x89 in rt::iter(&rt::g(n::G_NO_CUE))? {
        v_cue = x89;
        v_cue_words = rt::split(&v_cue)?;
        v_width = V::int(rt::len(&v_cue_words)?);
        'l92: for x91 in rt::iter(&rt::b(B::range, &[rt::add(&rt::sub(&V::int(rt::len(&v_words)?), &v_width)?, &V::Int(1))?], &[])?)? {
            v_start = x91;
            v_same = V::Bool(rt::eq(&rt::slice(&v_words, &v_start, &rt::add(&v_start, &v_width)?, &V::None)?, &v_cue_words));
            if (!rt::truthy(&v_same) && rt::eq(&v_width, &V::Int(1)) && rt::contains(rt::k(K + 20), &rt::index(&v_words, &v_start)?)?) {
                v_same = V::Bool(true);
            }
            if !rt::truthy(&v_same) {
                continue 'l92;
            }
            v_after = rt::slice(&v_words, &rt::add(&v_start, &v_width)?, &rt::add(&rt::add(&v_start, &v_width)?, &V::Int(5))?, &V::None)?;
            if { let mut r93 = false;
            'g93: for x94 in rt::iter(&v_after)? {
            let v_word = x94;
            if rt::contains(&rt::g(n::G__NO_MEAT_BLOCKER), &v_word)? { r93 = true; break 'g93; }
            }
r93 } {
                continue 'l92;
            }
            if (rt::contains(&v_after, rt::k(K + 21 /* meat */))? || rt::contains(&v_after, rt::k(K + 22 /* chicken */))?) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__no_meat: rt::Sig = rt::Sig { name: "_no_meat", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// A limit said after an idea ("and quick", "and something vegetarian") means something
/// only when an idea is on the table or the line is about food at all.
///
/// Without this, "whats a quick and easy way to learn excel" reads as a request for a
/// quicker dinner, because "quick" and "and" are enough to match.
pub fn _later(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_plan = V::Undef;
    let mut v_text = V::Undef;
    v_plan = if rt::isa(&rt::get(&v_memory, rt::k(K + 23 /* meal_plan */))?, &[B::dict]) { rt::get(&v_memory, rt::k(K + 23 /* meal_plan */))? } else { V::dict(rt::Dict::default()) };
    if rt::truthy(&rt::get(&v_plan, rt::k(K + 24 /* offered */))?) {
        return Ok(self::suggest(&[v_memory.clone(), v_understood.clone()])?);
    }
    v_text = rt::method(rt::k(K + 0 /*   */), "join", &[{ let o96 = rt::get(&v_understood, rt::k(K + 13 /* words */))?; if rt::truthy(&o96) { o96 } else { V::list(vec![]) } }], &[])?;
    if ({ let mut r97 = false;
    'g97: for x98 in rt::iter(&rt::g(n::G_FOOD_WORDS))? {
    let v_word = x98;
    if rt::contains(&v_text, &v_word)? { r97 = true; break 'g97; }
    }
r97 } || { let mut r99 = false;
    'g99: for x100 in rt::iter(rt::k(K + 25))? {
    let v_cue = x100;
    if rt::contains(&v_text, &v_cue)? { r99 = true; break 'g99; }
    }
r99 }) {
        return Ok(self::suggest(&[v_memory.clone(), v_understood.clone()])?);
    }
    return Ok(V::None);
}
static SIG__later: rt::Sig = rt::Sig { name: "_later", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// What this line rules out: (allowed diets or None, ingredients to avoid, max minutes).
///
/// An earlier turn of the same request keeps its limits ("dinner?" -> "without meat" ->
/// "and quick"), for a few turns, and only while the line adds no ingredients of its own:
/// naming new food starts a fresh request.
pub fn _limits(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_text = V::Undef;
    let mut v_allowed = V::Undef;
    let mut v_without = V::Undef;
    let mut v_said_now = V::Undef;
    let mut v_minutes = V::Undef;
    let mut v_plan_now = V::Undef;
    let mut v_was = V::Undef;
    let mut v_order = V::Undef;
    let mut v_name = V::Undef;
    let mut v_item = V::Undef;
    let mut v_about = V::Undef;
    let mut v_diet = V::Undef;
    let mut v_allergy = V::Undef;
    let mut v_person = V::Undef;
    let mut v_theirs = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_gone = V::Undef;
    let mut v_plan = V::Undef;
    let mut v_wanted = V::Undef;
    v_clean = { let o101 = rt::get(&v_understood, rt::k(K + 5 /* clean */))?; if rt::truthy(&o101) { o101 } else { rt::k(K + 1 /*  */).clone() } };
    v_text = rt::method(rt::k(K + 0 /*   */), "join", &[{ let o102 = rt::get(&v_understood, rt::k(K + 13 /* words */))?; if rt::truthy(&o102) { o102 } else { V::list(vec![]) } }], &[])?;
    let p103_0 = V::None;
    let p103_1 = rt::b(B::set, &[], &[])?;
    v_allowed = p103_0;
    v_without = p103_1;
    v_said_now = rt::b(B::set, &[self::_named(&[v_understood.clone()])?], &[])?;
    if rt::truthy(&self::_no_meat(&[v_clean.clone()])?) {
        v_allowed = rt::const_set(rt::k(K + 26), false);
    }
    if (rt::contains(&v_text, rt::k(K + 27 /* vegan */))? || { let mut r104 = false;
    'g104: for x105 in rt::iter(&rt::g(n::G_NO_DAIRY))? {
    let v_cue = x105;
    if rt::contains(&v_clean, &v_cue)? { r104 = true; break 'g104; }
    }
r104 }) {
        v_allowed = rt::const_set(rt::k(K + 28), false);
    }
    if (rt::contains(&v_clean, rt::k(K + 29 /* no fish */))? || rt::contains(&v_clean, rt::k(K + 30 /* without fish */))? || rt::contains(&v_clean, rt::k(K + 31 /* no seafood */))?) {
        v_allowed = rt::sub(&rt::b(B::set, &[{ let o106 = v_allowed.clone(); if rt::truthy(&o106) { o106 } else { rt::const_set(rt::k(K + 32), true) } }], &[])?, &rt::const_set(rt::k(K + 33), false))?;
    }
    if { let mut r107 = false;
    'g107: for x108 in rt::iter(&rt::g(n::G_NO_CHEESE))? {
    let v_cue = x108;
    if rt::contains(&v_clean, &v_cue)? { r107 = true; break 'g107; }
    }
r107 } {
        let _ = rt::method(&v_without, "add", &[rt::k(K + 34 /* cheese */).clone()], &[])?;
    }
    let _ = rt::method(&v_without, "update", &[self::_ruled_out(&[v_clean.clone()])?], &[])?;
    v_minutes = self::_clock(&[rt::get(&v_understood, rt::k(K + 35 /* numbers */))?])?;
    if (rt::is_none(&v_minutes) && (rt::contains(&v_text, rt::k(K + 36 /* quicker */))? || rt::contains(&v_text, rt::k(K + 37 /* faster */))?)) {
        v_plan_now = rt::get(&v_memory, rt::k(K + 23 /* meal_plan */))?;
        v_was = if rt::isa(&v_plan_now, &[B::dict]) { rt::get(&{ let o110 = v_plan_now.clone(); if rt::truthy(&o110) { o110 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 38 /* pick */))? } else { rt::k(K + 1 /*  */).clone() };
        v_order = rt::add(&if rt::truthy(&v_was) { V::list(vec![v_was.clone()]) } else { V::list(vec![]) }, &rt::b(B::list, &[rt::b(B::reversed, &[if rt::isa(&v_plan_now, &[B::dict]) { { let o111 = rt::get(&{ let o113 = v_plan_now.clone(); if rt::truthy(&o113) { o113 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 24 /* offered */))?; if rt::truthy(&o111) { o111 } else { rt::k(K + 12).clone() } } } else { rt::k(K + 12).clone() }], &[])?], &[])?)?;
        'l115: for x114 in rt::iter(&v_order)? {
            v_name = x114;
            v_item = 'n116: {             for x117 in rt::iter(&rt::g(n::G_DISHES))? {
            let v_dish = x117;
            if !rt::eq(&rt::getattr(&v_dish, "name")?, &v_name) { continue; }
            break 'n116 v_dish.clone();
            }
V::None };
            if !rt::is_none(&v_item) {
                v_minutes = rt::sub(&rt::getattr(&v_item, "minutes")?, &V::Int(1))?;
                break 'l115;
            }
        }
    }
    if (rt::is_none(&v_minutes) && { let mut r118 = false;
    'g118: for x119 in rt::iter(&rt::g(n::G_QUICK))? {
    let v_word = x119;
    if rt::contains(&v_text, &v_word)? { r118 = true; break 'g118; }
    }
r118 } && (rt::truthy(&rt::get(&v_memory, rt::k(K + 23 /* meal_plan */))?) || { let mut r120 = false;
    'g120: for x121 in rt::iter(&rt::g(n::G_FOOD_WORDS))? {
    let v_word = x121;
    if rt::contains(&v_text, &v_word)? { r120 = true; break 'g120; }
    }
r120 } || { let mut r122 = false;
    'g122: for x123 in rt::iter(rt::k(K + 39))? {
    let v_cue = x123;
    if rt::contains(&v_text, &v_cue)? { r122 = true; break 'g122; }
    }
r122 })) {
        v_minutes = V::Int(20);
    }
    if (rt::is_none(&v_minutes) && (rt::contains(&v_clean, rt::k(K + 40 /* half an hour */))? || rt::contains(&v_clean, rt::k(K + 41 /* 30 minutes */))?)) {
        v_minutes = V::Int(30);
    }
    if { let mut r124 = false;
    'g124: for x125 in rt::iter(&rt::g(n::G_BEDTIME))? {
    let v_cue = x125;
    if rt::contains(&v_clean, &v_cue)? { r124 = true; break 'g124; }
    }
r124 } {
        v_minutes = rt::b(B::min, &[{ let o126 = v_minutes.clone(); if rt::truthy(&o126) { o126 } else { V::Int(15) } }, V::Int(15)], &[])?;
    }
    v_about = if rt::isa(&rt::get(&v_memory, rt::k(K + 42 /* user */))?, &[B::dict]) { rt::get(&v_memory, rt::k(K + 42 /* user */))? } else { V::dict(rt::Dict::default()) };
    v_diet = rt::lower(&rt::str(&{ let o128 = rt::get(&v_about, rt::k(K + 43 /* diet */))?; if rt::truthy(&o128) { o128 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if (rt::is_none(&v_allowed) && rt::truthy(&v_diet)) {
        if rt::contains(&v_diet, rt::k(K + 27 /* vegan */))? {
            v_allowed = rt::const_set(rt::k(K + 28), false);
        } else {
            if rt::contains(&v_diet, rt::k(K + 44 /* vegetarian */))? {
                v_allowed = rt::const_set(rt::k(K + 26), false);
            }
        }
    }
    if (rt::contains(&v_diet, rt::k(K + 45 /* dairy */))? || rt::contains(&v_diet, rt::k(K + 46 /* lactose */))? || rt::contains(&v_diet, rt::k(K + 34 /* cheese */))?) {
        let _ = rt::method(&v_without, "add", &[rt::k(K + 34 /* cheese */).clone()], &[])?;
    }
    if rt::truthy(&self::_the_fish_are_out(&[v_clean.clone(), v_diet.clone()])?) {
        let _ = rt::method(&v_without, "update", &[rt::g(n::G_FISH_INGREDIENTS)], &[])?;
    }
    'l131: for x129 in rt::iter(&{ let o130 = rt::get(&v_about, rt::k(K + 47 /* allergies */))?; if rt::truthy(&o130) { o130 } else { rt::k(K + 12).clone() } })? {
        v_allergy = x129;
        v_name = rt::method(&rt::lower(&rt::str(&v_allergy))?, "rstrip", &[rt::k(K + 48 /* s */).clone()], &[])?;
        if rt::contains(&rt::g(n::G_INGREDIENTS), &v_name)? {
            let _ = rt::method(&v_without, "add", &[v_name.clone()], &[])?;
        }
    }
    'l134: for x132 in rt::iter(&{ let o133 = rt::get(&v_memory, rt::k(K + 49 /* others */))?; if rt::truthy(&o133) { o133 } else { rt::k(K + 12).clone() } })? {
        v_person = x132;
        v_theirs = if rt::isa(&v_person, &[B::dict]) { rt::lower(&rt::str(&{ let o135 = rt::get(&{ let o137 = v_person.clone(); if rt::truthy(&o137) { o137 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 43 /* diet */))?; if rt::truthy(&o135) { o135 } else { rt::k(K + 1 /*  */).clone() } }))? } else { rt::k(K + 1 /*  */).clone() };
        if !rt::truthy(&v_theirs) {
            continue 'l134;
        }
        if (rt::contains(&v_theirs, rt::k(K + 27 /* vegan */))? || rt::contains(&v_theirs, rt::k(K + 50 /* plant */))?) {
            v_allowed = rt::const_set(rt::k(K + 28), false);
        } else {
            if (rt::contains(&v_theirs, rt::k(K + 44 /* vegetarian */))? || rt::truthy(&self::_no_meat(&[v_theirs.clone()])?)) {
                if rt::is_none(&v_allowed) {
                    v_allowed = rt::const_set(rt::k(K + 26), false);
                }
            }
        }
        if (rt::contains(&v_theirs, rt::k(K + 45 /* dairy */))? || rt::contains(&v_theirs, rt::k(K + 34 /* cheese */))?) {
            let _ = rt::method(&v_without, "add", &[rt::k(K + 34 /* cheese */).clone()], &[])?;
        }
        if (rt::contains(&v_theirs, rt::k(K + 11 /* fish */))? || rt::contains(&v_theirs, rt::k(K + 10 /* seafood */))?) {
            let _ = rt::method(&v_without, "update", &[rt::k(K + 51).clone()], &[])?;
        }
    }
    if (rt::is_none(&v_allowed) || !rt::truthy(&v_without)) {
        'l140: for x138 in rt::iter(&rt::b(B::reversed, &[rt::slice(&{ let o139 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o139) { o139 } else { V::list(vec![]) } }, &V::Int(-6), &V::None, &V::None)?], &[])?)? {
            v_turn = x138;
            v_said = if rt::isa(&v_turn, &[B::dict]) { rt::lower(&rt::str(&{ let o141 = rt::get(&{ let o143 = v_turn.clone(); if rt::truthy(&o143) { o143 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 42 /* user */))?; if rt::truthy(&o141) { o141 } else { rt::k(K + 1 /*  */).clone() } }))? } else { rt::k(K + 1 /*  */).clone() };
            if !rt::truthy(&v_said) {
                continue 'l140;
            }
            if (rt::truthy(&self::_no_meat(&[v_said.clone()])?) || rt::contains(&v_said, rt::k(K + 27 /* vegan */))?) {
                if !{ let mut r144 = false;
                'g144: for x145 in rt::iter(&rt::g(n::G_IDEA_ASK))? {
                let v_cue = x145;
                if rt::contains(&v_said, &v_cue)? { r144 = true; break 'g144; }
                }
r144 } {
                    if (rt::is_none(&v_allowed) && rt::truthy(&self::_no_meat(&[v_said.clone()])?)) {
                        v_allowed = rt::const_set(rt::k(K + 26), false);
                    }
                    if rt::contains(&v_said, rt::k(K + 27 /* vegan */))? {
                        v_allowed = rt::const_set(rt::k(K + 28), false);
                    }
                }
            }
            if ({ let mut r146 = false;
            'g146: for x147 in rt::iter(&rt::g(n::G_NO_CHEESE))? {
            let v_cue = x147;
            if rt::contains(&v_said, &v_cue)? { r146 = true; break 'g146; }
            }
r146 } || rt::contains(&v_said, rt::k(K + 52 /* no dairy */))?) {
                let _ = rt::method(&v_without, "add", &[rt::k(K + 34 /* cheese */).clone()], &[])?;
            }
            'l149: for x148 in rt::iter(&self::_ruled_out(&[v_said.clone()])?)? {
                v_gone = x148;
                if !rt::contains(&v_said_now, &v_gone)? {
                    let _ = rt::method(&v_without, "add", &[v_gone.clone()], &[])?;
                }
            }
        }
    }
    v_plan = rt::get(&v_memory, rt::k(K + 23 /* meal_plan */))?;
    v_wanted = V::list({ let mut l150: Vec<V> = Vec::new();
    for x151 in rt::iter(&self::_named(&[v_understood.clone()])?)? {
    let v_name = x151;
    if !!rt::contains(&v_without, &v_name)? { continue; }
    l150.push(v_name.clone());
    }
l150 });
    if (rt::isa(&v_plan, &[B::dict]) && !rt::truthy(&v_wanted) && rt::le(&rt::sub(&V::int(rt::len(&{ let o152 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o152) { o152 } else { V::list(vec![]) } })?), &rt::method(&v_plan, "get", &[rt::k(K + 53 /* turn */).clone(), V::Int(0)], &[])?)?, &V::Int(3))?) {
        if (rt::is_none(&v_allowed) && rt::truthy(&rt::get(&v_plan, rt::k(K + 54 /* allowed */))?)) {
            v_allowed = rt::b(B::set, &[rt::index(&v_plan, rt::k(K + 54 /* allowed */))?], &[])?;
        }
        let _ = rt::method(&v_without, "update", &[{ let o153 = rt::get(&v_plan, rt::k(K + 55 /* without */))?; if rt::truthy(&o153) { o153 } else { rt::k(K + 12).clone() } }], &[])?;
        v_minutes = if !rt::is_none(&v_minutes) { v_minutes.clone() } else { rt::get(&v_plan, rt::k(K + 56 /* minutes */))? };
    }
    return Ok(V::tuple(vec![v_allowed.clone(), v_without.clone(), v_minutes.clone()]));
}
static SIG__limits: rt::Sig = rt::Sig { name: "_limits", params: &["understood", "memory"], positional: 2, vararg: false, kwarg: false };

pub fn _fits(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_allowed = a[1].clone();
    let mut v_without = a[2].clone();
    let mut v_minutes = a[3].clone();
    let mut v_grace = a[4].clone();
    if (!rt::is_none(&v_allowed) && !rt::contains(&v_allowed, &rt::getattr(&v_item, "diet")?)?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&v_without) && rt::meets(&rt::b(B::set, &[rt::getattr(&v_item, "uses")?], &[])?, &v_without)?) {
        return Ok(V::Bool(false));
    }
    if (!rt::is_none(&v_minutes) && rt::gt(&rt::getattr(&v_item, "minutes")?, &rt::add(&v_minutes, &v_grace)?)?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__fits: rt::Sig = rt::Sig { name: "_fits", params: &["item", "allowed", "without", "minutes", "grace"], positional: 5, vararg: false, kwarg: false };

/// The list turned to start at a place that follows the line, so the same ask varies.
pub fn _rotate(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_items = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_seed = V::Undef;
    let mut v_start = V::Undef;
    if !rt::truthy(&v_items) {
        return Ok(v_items.clone());
    }
    v_seed = rt::add(&rt::mul(&V::int(rt::len(&{ let o154 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o154) { o154 } else { V::list(vec![]) } })?), &V::Int(7919))?, &rt::b(B::sum, &[rt::generator({ let mut l155: Vec<V> = Vec::new();
    for x156 in rt::iter(&rt::method(&v_understood, "get", &[rt::k(K + 5 /* clean */).clone(), rt::k(K + 1 /*  */).clone()], &[])?)? {
    let v_c = x156;
    l155.push(rt::b(B::ord, &[v_c.clone()], &[])?);
    }
l155 })], &[])?)?;
    v_start = rt::rem(&v_seed, &V::int(rt::len(&v_items)?))?;
    return Ok(rt::add(&rt::b(B::list, &[rt::slice(&v_items, &v_start, &V::None, &V::None)?], &[])?, &rt::b(B::list, &[rt::slice(&v_items, &V::None, &v_start, &V::None)?], &[])?)?);
}
static SIG__rotate: rt::Sig = rt::Sig { name: "_rotate", params: &["items", "understood", "memory"], positional: 3, vararg: false, kwarg: false };

/// Three dishes, quickest first: the ten-minute one, the twenty-minute one, the slower one.
///
/// Three is what a person says when a friend asks what to cook: enough to choose between,
/// short enough to read. Two of them are in the quick half of the table, so the list is not
/// three variations on the same slow supper.
pub fn _spread(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_ranked = a[0].clone();
    let mut v_picks = V::Undef;
    let mut v_shapes = V::Undef;
    let mut v_low = V::Undef;
    let mut v_high = V::Undef;
    let mut v_fits = V::Undef;
    let mut v_distinct = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_chosen = V::Undef;
    v_picks = V::list(vec![]);
    v_shapes = rt::b(B::set, &[], &[])?;
    'l158: for x157 in rt::iter(rt::k(K + 57))? {
        let w159 = x157;
        let u159 = rt::unpack(&w159, 2)?;
        v_low = u159[0].clone();
        v_high = u159[1].clone();
        v_fits = V::list({ let mut l160: Vec<V> = Vec::new();
        for x161 in rt::iter(&v_ranked)? {
        let v_item = x161;
        if !{ let c162_0 = v_low.clone(); let c162_1 = rt::getattr(&v_item, "minutes")?; rt::le(&c162_0, &c162_1)? && { let c162_2 = v_high.clone(); rt::le(&c162_1, &c162_2)? } } { continue; }
        l160.push(v_item.clone());
        }
l160 });
        v_distinct = V::list({ let mut l163: Vec<V> = Vec::new();
        for x164 in rt::iter(&v_fits)? {
        let v_item = x164;
        if !!rt::contains(&v_shapes, &self::_shape(&[v_item.clone()])?)? { continue; }
        l163.push(v_item.clone());
        }
l163 });
        'l166: for x165 in rt::iter(&V::tuple(vec![v_distinct.clone(), v_fits.clone()]))? {
            v_pool = x165;
            if rt::truthy(&v_pool) {
                v_chosen = { let o167 = V::list({ let mut l168: Vec<V> = Vec::new();
                for x169 in rt::iter(&v_pool)? {
                let v_item = x169;
                if !rt::truthy(&rt::getattr(&v_item, "favourite")?) { continue; }
                l168.push(v_item.clone());
                }
l168 }); if rt::truthy(&o167) { o167 } else { v_pool.clone() } };
                let _ = rt::method(&v_picks, "append", &[rt::index(&v_chosen, &V::Int(0))?], &[])?;
                let _ = rt::method(&v_shapes, "add", &[self::_shape(&[rt::index(&v_chosen, &V::Int(0))?])?], &[])?;
                break 'l166;
            }
        }
    }
    return Ok(v_picks.clone());
}
static SIG__spread: rt::Sig = rt::Sig { name: "_spread", params: &["ranked"], positional: 1, vararg: false, kwarg: false };

pub fn _shape(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_shape = V::Undef;
    v_words = rt::add(&rt::add(&rt::method(&rt::getattr(&v_item, "name")?, "replace", &[rt::k(K + 58 /* - */).clone(), rt::k(K + 0 /*   */).clone()], &[])?, rt::k(K + 0 /*   */))?, &rt::method(&rt::method(&rt::getattr(&v_item, "name")?, "replace", &[rt::k(K + 58 /* - */).clone(), rt::k(K + 0 /*   */).clone()], &[])?, "replace", &[rt::k(K + 0 /*   */).clone(), rt::k(K + 1 /*  */).clone()], &[])?)?;
    'l171: for x170 in rt::iter(&rt::g(n::G_DISH_SHAPES))? {
        v_shape = x170;
        if rt::contains(&rt::method(&rt::method(&rt::getattr(&v_item, "name")?, "replace", &[rt::k(K + 58 /* - */).clone(), rt::k(K + 0 /*   */).clone()], &[])?, "replace", &[rt::k(K + 0 /*   */).clone(), rt::k(K + 1 /*  */).clone()], &[])?, &rt::method(&v_shape, "replace", &[rt::k(K + 0 /*   */).clone(), rt::k(K + 1 /*  */).clone()], &[])?)? {
            return Ok(v_shape.clone());
        }
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__shape: rt::Sig = rt::Sig { name: "_shape", params: &["item"], positional: 1, vararg: false, kwarg: false };

/// The dish that uses most of what they named, fewest extra ingredients, then quickest.
///
/// With nothing named, a favourite first, in the order a friend would offer them; a dish
/// already offered in this request goes to the back.
pub fn _best(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_names = a[0].clone();
    let mut v_allowed = a[1].clone();
    let mut v_without = a[2].clone();
    let mut v_minutes = a[3].clone();
    let mut v_memory = a[4].clone();
    let mut v_understood = a[5].clone();
    let mut v_plan = V::Undef;
    let v_offered = rt::cell(V::Undef);
    let mut v_said = V::Undef;
    let mut v_style = V::Undef;
    let mut v_word = V::Undef;
    let mut v_shapes = V::Undef;
    let mut v_named = V::Undef;
    let mut v_words = V::Undef;
    let mut v_hard = V::Undef;
    let mut v_grace = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_across = V::Undef;
    let mut v_thrifty = V::Undef;
    let mut v_light = V::Undef;
    let mut v_named_shape = V::Undef;
    let mut v_styled = V::Undef;
    let mut v_using = V::Undef;
    let mut v_fresh = V::Undef;
    let mut v_still = V::Undef;
    let mut v_wider = V::Undef;
    let mut v_favourites = V::Undef;
    let mut v_others = V::Undef;
    let mut v_order = V::Undef;
    let mut v_rank = V::Undef;
    v_plan = rt::get(&v_memory, rt::k(K + 23 /* meal_plan */))?;
    v_offered.set(if rt::isa(&v_plan, &[B::dict]) { rt::b(B::set, &[{ let o172 = rt::get(&v_plan, rt::k(K + 24 /* offered */))?; if rt::truthy(&o172) { o172 } else { rt::k(K + 12).clone() } }], &[])? } else { rt::b(B::set, &[], &[])? });
    if (rt::isa(&v_plan, &[B::dict]) && rt::ge(&rt::method(&v_plan, "get", &[rt::k(K + 53 /* turn */).clone(), V::Int(-1)], &[])?, &V::int(rt::len(&{ let o173 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o173) { o173 } else { V::list(vec![]) } })?))?) {
        v_offered.set(rt::b(B::set, &[], &[])?);
    }
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[{ let o174 = rt::get(&{ let o176 = v_understood.clone(); if rt::truthy(&o176) { o176 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 13 /* words */))?; if rt::truthy(&o174) { o174 } else { rt::k(K + 12).clone() } }], &[])?;
    v_style = V::list({ let mut l177: Vec<V> = Vec::new();
    for x178 in rt::iter(&rt::g(n::G_DISH_STYLE))? {
    let v_cue = x178;
    if !rt::contains(&v_said, &v_cue)? { continue; }
    l177.push(v_cue.clone());
    }
l177 });
    'l180: for x179 in rt::iter(&rt::method(&rt::g(n::G_STYLE_CUES), "items", &[], &[])?)? {
        let w181 = x179;
        let u181 = rt::unpack(&w181, 2)?;
        v_word = u181[0].clone();
        v_shapes = u181[1].clone();
        if rt::contains(&v_said, &v_word)? {
            let z182 = V::list({ let mut l183: Vec<V> = Vec::new();
            for x184 in rt::iter(&v_shapes)? {
            let v_shape = x184;
            if !!rt::contains(&v_style, &v_shape)? { continue; }
            l183.push(v_shape.clone());
            }
l183 });
            rt::iadd(&mut v_style, &z182)?;
            v_style = V::list({ let mut l185: Vec<V> = Vec::new();
            for x186 in rt::iter(&v_style)? {
            let v_shape = x186;
            if !(rt::contains(&rt::g(n::G_DISH_STYLE), &v_shape)? || { let mut r187 = false;
            'g187: for x188 in rt::iter(&rt::g(n::G_DISHES))? {
            let v_item = x188;
            if rt::contains(&rt::getattr(&v_item, "name")?, &v_shape)? { r187 = true; break 'g187; }
            }
r187 }) { continue; }
            l185.push(v_shape.clone());
            }
l185 });
        }
    }
    v_named = rt::b(B::set, &[v_names.clone()], &[])?;
    v_words = rt::b(B::set, &[{ let o189 = rt::get(&{ let o191 = v_understood.clone(); if rt::truthy(&o191) { o191 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 13 /* words */))?; if rt::truthy(&o189) { o189 } else { rt::k(K + 12).clone() } }], &[])?;
    v_hard = V::Bool(rt::meets(&v_words, &rt::b(B::set, &[rt::g(n::G_HARD_CLOCK)], &[])?)?);
    v_grace = if (rt::truthy(&v_named) && !rt::truthy(&v_hard)) { rt::g(n::G_GRACE) } else { V::Int(0) };
    v_pool = V::list({ let mut l192: Vec<V> = Vec::new();
    for x193 in rt::iter(&rt::g(n::G_DISHES))? {
    let v_item = x193;
    if !rt::truthy(&self::_fits(&[v_item.clone(), v_allowed.clone(), v_without.clone(), v_minutes.clone(), v_grace.clone()])?) { continue; }
    l192.push(v_item.clone());
    }
l192 });
    if !rt::truthy(&v_pool) {
        v_pool = { let o194 = V::list({ let mut l195: Vec<V> = Vec::new();
        for x196 in rt::iter(&rt::g(n::G_DISHES))? {
        let v_item = x196;
        if !rt::truthy(&self::_fits(&[v_item.clone(), v_allowed.clone(), v_without.clone(), V::None, V::Int(0)])?) { continue; }
        l195.push(v_item.clone());
        }
l195 }); if rt::truthy(&o194) { o194 } else { rt::b(B::list, &[rt::g(n::G_DISHES)], &[])? } };
    }
    v_across = self::_said_about(&[v_memory.clone(), v_said.clone()])?;
    if { let mut r197 = false;
    'g197: for x198 in rt::iter(&rt::g(n::G_CHEAP_ASK))? {
    let v_cue = x198;
    if rt::contains(&v_across, &v_cue)? { r197 = true; break 'g197; }
    }
r197 } {
        v_thrifty = { let o201 = V::list({ let mut l202: Vec<V> = Vec::new();
        for x203 in rt::iter(&v_pool)? {
        let v_item = x203;
        if !rt::truthy(&self::cheap(&[v_item.clone()])?) { continue; }
        l202.push(v_item.clone());
        }
l202 }); if rt::truthy(&o201) { o201 } else { V::list({ let mut l199: Vec<V> = Vec::new();
        for x200 in rt::iter(&rt::g(n::G_DISHES))? {
        let v_item = x200;
        if !rt::truthy(&self::cheap(&[v_item.clone()])?) { continue; }
        l199.push(v_item.clone());
        }
l199 }) } };
        if rt::truthy(&v_thrifty) {
            v_pool = v_thrifty.clone();
        }
    }
    if { let mut r204 = false;
    'g204: for x205 in rt::iter(&rt::g(n::G_LIGHT_ASK))? {
    let v_cue = x205;
    if rt::contains(&v_across, &v_cue)? { r204 = true; break 'g204; }
    }
r204 } {
        v_light = V::list({ let mut l206: Vec<V> = Vec::new();
        for x207 in rt::iter(&v_pool)? {
        let v_item = x207;
        if !rt::contains(&rt::g(n::G_LIGHT_SET), &rt::getattr(&v_item, "name")?)? { continue; }
        l206.push(v_item.clone());
        }
l206 });
        if rt::truthy(&v_light) {
            v_pool = v_light.clone();
        }
    }
    if rt::truthy(&v_style) {
        v_named_shape = V::Bool({ let mut r208 = false;
        'g208: for x209 in rt::iter(&rt::g(n::G_DISH_STYLE))? {
        let v_cue = x209;
        if rt::contains(&v_said, &v_cue)? { r208 = true; break 'g208; }
        }
r208 });
        v_styled = V::list({ let mut l210: Vec<V> = Vec::new();
        for x211 in rt::iter(&rt::g(n::G_DISHES))? {
        let v_item = x211;
        if !({ let mut r212 = false;
        'g212: for x213 in rt::iter(&v_style)? {
        let v_cue = x213;
        if rt::contains(&rt::method(&rt::getattr(&v_item, "name")?, "replace", &[rt::k(K + 58 /* - */).clone(), rt::k(K + 0 /*   */).clone()], &[])?, &v_cue)? { r212 = true; break 'g212; }
        }
r212 } && rt::truthy(&self::_fits(&[v_item.clone(), v_allowed.clone(), v_without.clone(), if rt::truthy(&v_named_shape) { V::None } else { v_minutes.clone() }, v_grace.clone()])?)) { continue; }
        l210.push(v_item.clone());
        }
l210 });
        if rt::truthy(&v_styled) {
            v_pool = v_styled.clone();
        }
    }
    if rt::truthy(&v_named) {
        v_using = V::list({ let mut l214: Vec<V> = Vec::new();
        for x215 in rt::iter(&v_pool)? {
        let v_item = x215;
        if !rt::meets(&v_named, &rt::b(B::set, &[rt::getattr(&v_item, "uses")?], &[])?)? { continue; }
        l214.push(v_item.clone());
        }
l214 });
        if !rt::truthy(&v_using) {
            v_using = V::list({ let mut l216: Vec<V> = Vec::new();
            for x217 in rt::iter(&rt::g(n::G_DISHES))? {
            let v_item = x217;
            if !(rt::meets(&v_named, &rt::b(B::set, &[rt::getattr(&v_item, "uses")?], &[])?)? && rt::truthy(&self::_fits(&[v_item.clone(), v_allowed.clone(), v_without.clone(), V::None, V::Int(0)])?)) { continue; }
            l216.push(v_item.clone());
            }
l216 });
        }
        if rt::truthy(&v_using) {
            v_pool = v_using.clone();
        }
    }
    if (rt::truthy(&v_offered.get()) && { let mut r218 = true;
    'g218: for x219 in rt::iter(&v_pool)? {
    let v_item = x219;
    if !rt::contains(&v_offered.get(), &rt::getattr(&v_item, "name")?)? { r218 = false; break 'g218; }
    }
r218 }) {
        v_fresh = V::list({ let mut l220: Vec<V> = Vec::new();
        for x221 in rt::iter(&rt::g(n::G_DISHES))? {
        let v_item = x221;
        if !!rt::contains(&v_offered.get(), &rt::getattr(&v_item, "name")?)? { continue; }
        l220.push(v_item.clone());
        }
l220 });
        v_still = V::list({ let mut l222: Vec<V> = Vec::new();
        for x223 in rt::iter(&v_fresh)? {
        let v_item = x223;
        if !rt::meets(&v_named, &rt::b(B::set, &[rt::getattr(&v_item, "uses")?], &[])?)? { continue; }
        l222.push(v_item.clone());
        }
l222 });
        if (rt::truthy(&v_named) && rt::truthy(&v_fresh) && !rt::truthy(&v_still)) {
            v_pool = { let o224 = V::list({ let mut l225: Vec<V> = Vec::new();
            for x226 in rt::iter(&v_pool)? {
            let v_item = x226;
            if !rt::meets(&v_named, &rt::b(B::set, &[rt::getattr(&v_item, "uses")?], &[])?)? { continue; }
            l225.push(v_item.clone());
            }
l225 }); if rt::truthy(&o224) { o224 } else { v_pool.clone() } };
        } else {
            v_wider = { let o233 = V::list({ let mut l234: Vec<V> = Vec::new();
            for x235 in rt::iter(&v_fresh)? {
            let v_item = x235;
            if !(rt::meets(&v_named, &rt::b(B::set, &[rt::getattr(&v_item, "uses")?], &[])?)? && rt::truthy(&self::_fits(&[v_item.clone(), v_allowed.clone(), v_without.clone(), v_minutes.clone(), V::Int(0)])?)) { continue; }
            l234.push(v_item.clone());
            }
l234 }); if rt::truthy(&o233) { o233 } else { { let o230 = V::list({ let mut l231: Vec<V> = Vec::new();
            for x232 in rt::iter(&v_fresh)? {
            let v_item = x232;
            if !rt::meets(&v_named, &rt::b(B::set, &[rt::getattr(&v_item, "uses")?], &[])?)? { continue; }
            l231.push(v_item.clone());
            }
l231 }); if rt::truthy(&o230) { o230 } else { { let o227 = V::list({ let mut l228: Vec<V> = Vec::new();
            for x229 in rt::iter(&v_fresh)? {
            let v_item = x229;
            if !rt::truthy(&self::_fits(&[v_item.clone(), v_allowed.clone(), v_without.clone(), v_minutes.clone(), V::Int(0)])?) { continue; }
            l228.push(v_item.clone());
            }
l228 }); if rt::truthy(&o227) { o227 } else { v_fresh.clone() } } } } } };
            if rt::truthy(&v_wider) {
                v_pool = v_wider.clone();
            }
        }
    }
    if !rt::truthy(&v_named) {
        v_favourites = self::_rotate(&[V::list({ let mut l236: Vec<V> = Vec::new();
        for x237 in rt::iter(&v_pool)? {
        let v_item = x237;
        if !rt::truthy(&rt::getattr(&v_item, "favourite")?) { continue; }
        l236.push(v_item.clone());
        }
l236 }), v_understood.clone(), v_memory.clone()])?;
        v_others = self::_rotate(&[V::list({ let mut l238: Vec<V> = Vec::new();
        for x239 in rt::iter(&v_pool)? {
        let v_item = x239;
        if !!rt::truthy(&rt::getattr(&v_item, "favourite")?) { continue; }
        l238.push(v_item.clone());
        }
l238 }), v_understood.clone(), v_memory.clone()])?;
        v_order = rt::add(&v_favourites, &v_others)?;
        let _ = rt::method(&v_order, "sort", &[], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["item"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_offered = v_offered.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
        let _depth = rt::enter()?;
        let mut v_item = a[0].clone();
        Ok(V::Bool(rt::contains(&rt::bound(&v_offered.get(), "offered")?, &rt::getattr(&v_item, "name")?)?))
}) })])?;
        return Ok(v_order.clone());
    }
    v_rank = { static SIG: rt::Sig = rt::Sig { name: "rank", params: &["item"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_named = v_named.clone(); let v_names = v_names.clone(); let v_offered = v_offered.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_used = V::Undef;
    let mut v_extra = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_titled = V::Undef;
    v_used = V::int(rt::len(&rt::bit_and(&v_named, &rt::b(B::set, &[rt::getattr(&v_item, "uses")?], &[])?)?)?);
    v_extra = rt::sub(&rt::b(B::set, &[rt::getattr(&v_item, "uses")?], &[])?, &v_named)?;
    v_lead = V::Bool((rt::truthy(&v_names) && rt::contains(&rt::getattr(&v_item, "uses")?, &rt::index(&v_names, &V::Int(0))?)?));
    v_titled = V::Bool({ let mut r240 = false;
    'g240: for x241 in rt::iter(&v_names)? {
    let v_word = x241;
    if rt::contains(&rt::getattr(&v_item, "name")?, &v_word)? { r240 = true; break 'g240; }
    }
r240 });
    return Ok(V::tuple(vec![V::Bool(rt::contains(&rt::bound(&v_offered.get(), "offered")?, &rt::getattr(&v_item, "name")?)?), rt::neg(&v_used)?, V::Bool(!rt::truthy(&v_lead)), V::int(rt::len(&rt::sub(&v_extra, &rt::g(n::G_STAPLE))?)?), V::int(rt::len(&v_extra)?), V::Bool(!rt::truthy(&v_titled)), rt::getattr(&v_item, "minutes")?]));
}) };
    return Ok(rt::b(B::sorted, &[v_pool.clone()], &[("key", v_rank.clone())])?);
}
static SIG__best: rt::Sig = rt::Sig { name: "_best", params: &["names", "allowed", "without", "minutes", "memory", "understood"], positional: 6, vararg: false, kwarg: false };

/// The ingredients as a person would say them: "chickpeas and tomatoes", not "chickpea".
pub fn _prose(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_names = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_name = V::Undef;
    v_said = V::list(vec![]);
    'l243: for x242 in rt::iter(&rt::b(B::sorted, &[v_names.clone()], &[])?)? {
        v_name = x242;
        if rt::contains(&rt::g(n::G_UNCOUNTABLE), &v_name)? {
            let _ = rt::method(&v_said, "append", &[v_name.clone()], &[])?;
        } else {
            if rt::contains(rt::k(K + 59), &v_name)? {
                let _ = rt::method(&v_said, "append", &[rt::add(&v_name, rt::k(K + 60 /* es */))?], &[])?;
            } else {
                let _ = rt::method(&v_said, "append", &[rt::add(&v_name, rt::k(K + 48 /* s */))?], &[])?;
            }
        }
    }
    if rt::gt(&V::int(rt::len(&v_said)?), &V::Int(1))? {
        return Ok(rt::add(&rt::add(&rt::method(rt::k(K + 61 /* ,  */), "join", &[rt::slice(&v_said, &V::None, &V::Int(-1), &V::None)?], &[])?, rt::k(K + 62 /*  and  */))?, &rt::index(&v_said, &V::Int(-1))?)?);
    }
    return Ok(if rt::truthy(&v_said) { rt::index(&v_said, &V::Int(0))? } else { rt::k(K + 1 /*  */).clone() });
}
static SIG__prose: rt::Sig = rt::Sig { name: "_prose", params: &["names"], positional: 1, vararg: false, kwarg: false };

/// The dish just offered, if it is what uses the ingredient they still have.
pub fn _stick(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_names = a[1].clone();
    let mut v_allowed = a[2].clone();
    let mut v_without = a[3].clone();
    let mut v_plan = V::Undef;
    let mut v_name = V::Undef;
    let mut v_item = V::Undef;
    v_plan = if rt::isa(&rt::get(&v_memory, rt::k(K + 23 /* meal_plan */))?, &[B::dict]) { rt::get(&v_memory, rt::k(K + 23 /* meal_plan */))? } else { V::dict(rt::Dict::default()) };
    'l247: for x245 in rt::iter(&rt::b(B::reversed, &[{ let o246 = rt::get(&v_plan, rt::k(K + 24 /* offered */))?; if rt::truthy(&o246) { o246 } else { rt::k(K + 12).clone() } }], &[])?)? {
        v_name = x245;
        v_item = 'n248: {         for x249 in rt::iter(&rt::g(n::G_DISHES))? {
        let v_dish = x249;
        if !rt::eq(&rt::getattr(&v_dish, "name")?, &v_name) { continue; }
        break 'n248 v_dish.clone();
        }
V::None };
        if (!rt::is_none(&v_item) && rt::meets(&rt::b(B::set, &[v_names.clone()], &[])?, &rt::b(B::set, &[rt::getattr(&v_item, "uses")?], &[])?)? && rt::truthy(&self::_fits(&[v_item.clone(), v_allowed.clone(), v_without.clone(), V::None, V::Int(0)])?)) {
            return Ok(v_item.clone());
        }
    }
    return Ok(V::None);
}
static SIG__stick: rt::Sig = rt::Sig { name: "_stick", params: &["memory", "names", "allowed", "without"], positional: 4, vararg: false, kwarg: false };

pub fn _without_dairy(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_without = a[1].clone();
    let mut v_extra = V::Undef;
    if (!rt::contains(&v_without, rt::k(K + 34 /* cheese */))? && !rt::contains(&v_without, rt::k(K + 63 /* milk */))?) {
        return Ok(v_text.clone());
    }
    'l251: for x250 in rt::iter(&rt::g(n::G_DAIRY_EXTRAS))? {
        v_extra = x250;
        v_text = rt::method(&v_text, "replace", &[v_extra.clone(), rt::k(K + 1 /*  */).clone()], &[])?;
    }
    return Ok(v_text.clone());
}
static SIG__without_dairy: rt::Sig = rt::Sig { name: "_without_dairy", params: &["text", "without"], positional: 2, vararg: false, kwarg: false };

/// The tail that fits the method: a total when the method already named its own cook time.
pub fn _times(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_how = a[0].clone();
    return Ok(if rt::truthy(&rt::method(&rt::g(n::G_COOK_TIME), "search", &[{ let o252 = v_how.clone(); if rt::truthy(&o252) { o252 } else { rt::k(K + 1 /*  */).clone() } }], &[])?) { rt::g(n::G_TOTAL_TIMES) } else { rt::g(n::G_TIMES) });
}
static SIG__times: rt::Sig = rt::Sig { name: "_times", params: &["how"], positional: 1, vararg: false, kwarg: false };

pub fn _describe(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_without = a[3].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_openers = V::Undef;
    let mut v_opener = V::Undef;
    let mut v_when = V::Undef;
    let mut v_how = V::Undef;
    v_turns = { let o253 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o253) { o253 } else { V::list(vec![]) } };
    v_last = { let o254 = if rt::truthy(&v_turns) { rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 64 /* bot */))? } else { rt::k(K + 1 /*  */).clone() }; if rt::truthy(&o254) { o254 } else { rt::k(K + 1 /*  */).clone() } };
    v_openers = { let o255 = V::list({ let mut l256: Vec<V> = Vec::new();
    for x257 in rt::iter(&rt::g(n::G_OPENERS))? {
    let v_option = x257;
    if !!rt::truthy(&rt::method(&v_last, "startswith", &[v_option.clone()], &[])?) { continue; }
    l256.push(v_option.clone());
    }
l256 }); if rt::truthy(&o255) { o255 } else { rt::b(B::list, &[rt::g(n::G_OPENERS)], &[])? } };
    v_opener = self::_variant(&[v_openers.clone(), v_understood.clone(), v_memory.clone()])?;
    v_when = rt::method(&self::_variant(&[self::_times(&[rt::getattr(&v_item, "how")?])?, v_understood.clone(), v_memory.clone()])?, "format", &[], &[("n", rt::getattr(&v_item, "minutes")?)])?;
    v_how = self::_without_dairy(&[rt::getattr(&v_item, "how")?, v_without.clone()])?;
    v_how = rt::add(&rt::method(&rt::index(&v_how, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_how, &V::Int(1), &V::None, &V::None)?)?;
    return Ok({ let mut s258 = String::new(); rt::push_str(&mut s258, &v_opener); s258.push_str(" "); rt::push_str(&mut s258, &rt::getattr(&v_item, "said")?); s258.push_str(": "); rt::push_str(&mut s258, &v_how); s258.push_str(". "); rt::push_str(&mut s258, &v_when); V::from(s258) });
}
static SIG__describe: rt::Sig = rt::Sig { name: "_describe", params: &["item", "understood", "memory", "without"], positional: 4, vararg: false, kwarg: false };

/// What to do with an ingredient they already have cooked: "leftover roast chicken".
///
/// The written rows above say the most about the foods people ask about most; every other food
/// the kitchen knows is answered from its kind, with its own name in the first words, because a
/// use-up question that comes back as how to cook the thing from raw is the wrong question
/// answered well ("leftover beetroot" was an hour in the oven).
pub fn use_up(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_text = V::Undef;
    let mut v_said = V::Undef;
    let mut v_up = V::Undef;
    let mut v_forms = V::Undef;
    let mut v_how = V::Undef;
    let mut v_hit = V::Undef;
    let mut v_named = V::Undef;
    let mut v_idea = V::Undef;
    v_words = rt::b(B::list, &[{ let o259 = rt::get(&v_understood, rt::k(K + 13 /* words */))?; if rt::truthy(&o259) { o259 } else { V::list(vec![]) } }], &[])?;
    v_text = rt::method(rt::k(K + 0 /*   */), "join", &[v_words.clone()], &[])?;
    v_said = V::None;
    v_up = self::_up_food(&[v_words.clone()])?;
    'l261: for x260 in rt::iter(&rt::g(n::G_USE_UP))? {
        let w262 = x260;
        let u262 = rt::unpack(&w262, 2)?;
        v_forms = u262[0].clone();
        v_how = u262[1].clone();
        if (!rt::is_none(&v_up) && !rt::contains(&v_forms, &v_up)?) {
            continue 'l261;
        }
        v_hit = { let o265 = V::list({ let mut l266: Vec<V> = Vec::new();
        for x267 in rt::iter(&v_forms)? {
        let v_form = x267;
        if !rt::contains(&v_words, &v_form)? { continue; }
        l266.push(v_form.clone());
        }
l266 }); if rt::truthy(&o265) { o265 } else { V::list({ let mut l263: Vec<V> = Vec::new();
        for x264 in rt::iter(&v_forms)? {
        let v_form = x264;
        if !rt::contains(&v_text, &v_form)? { continue; }
        l263.push(v_form.clone());
        }
l263 }) } };
        if rt::truthy(&v_hit) {
            v_said = rt::index(&v_hit, &V::Int(0))?;
            let w270 = { let mut d268 = rt::Dict::default();
rt::dict_put(&mut d268, rt::k(K + 53 /* turn */).clone(), V::int(rt::len(&{ let o269 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o269) { o269 } else { V::list(vec![]) } })?))?;
rt::dict_put(&mut d268, rt::k(K + 65 /* ingredients */).clone(), V::list(vec![]))?;
rt::dict_put(&mut d268, rt::k(K + 54 /* allowed */).clone(), V::None)?;
rt::dict_put(&mut d268, rt::k(K + 55 /* without */).clone(), V::list(vec![]))?;
rt::dict_put(&mut d268, rt::k(K + 56 /* minutes */).clone(), V::None)?;
rt::dict_put(&mut d268, rt::k(K + 24 /* offered */).clone(), V::list(vec![v_said.clone()]))?;
V::dict(d268) };
            rt::set_index(&v_memory, rt::k(K + 23 /* meal_plan */), w270)?;
            return Ok({ let mut s271 = String::new(); s271.push_str("Leftover "); rt::push_str(&mut s271, &v_said); s271.push_str(": "); rt::push_str(&mut s271, &rt::lower(&rt::index(&v_how, &V::Int(0))?)?); rt::push_str(&mut s271, &rt::slice(&v_how, &V::Int(1), &V::None, &V::None)?); s271.push_str("."); V::from(s271) });
        }
    }
    v_named = { let o272 = v_up.clone(); if rt::truthy(&o272) { o272 } else { self::_named(&[v_understood.clone()])? } };
    if rt::truthy(&v_named) {
        v_said = if rt::isa(&v_named, &[B::list]) { rt::index(&v_named, &V::Int(0))? } else { v_named.clone() };
        let _ = rt::import_from(crate::knowledge::ID, "cooking")?;
        v_idea = { let o273 = crate::knowledge::cooking::pantry_idea(&[v_said.clone()])?; if rt::truthy(&o273) { o273 } else { rt::k(K + 1 /*  */).clone() } };
        if { let mut r274 = false;
        'g274: for x275 in rt::iter(&rt::g(n::G_USE_DISH_WORDS))? {
        let v_word = x275;
        if rt::contains(&rt::lower(&v_idea)?, &v_word)? { r274 = true; break 'g274; }
        }
r274 } {
            return Ok(V::None);
        }
        let w278 = { let mut d276 = rt::Dict::default();
rt::dict_put(&mut d276, rt::k(K + 53 /* turn */).clone(), V::int(rt::len(&{ let o277 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o277) { o277 } else { V::list(vec![]) } })?))?;
rt::dict_put(&mut d276, rt::k(K + 65 /* ingredients */).clone(), V::list(vec![]))?;
rt::dict_put(&mut d276, rt::k(K + 54 /* allowed */).clone(), V::None)?;
rt::dict_put(&mut d276, rt::k(K + 55 /* without */).clone(), V::list(vec![]))?;
rt::dict_put(&mut d276, rt::k(K + 56 /* minutes */).clone(), V::None)?;
rt::dict_put(&mut d276, rt::k(K + 24 /* offered */).clone(), V::list(vec![v_said.clone()]))?;
V::dict(d276) };
        rt::set_index(&v_memory, rt::k(K + 23 /* meal_plan */), w278)?;
        return Ok(self::use_it_up(&[v_said.clone()])?);
    }
    return Ok(V::None);
}
static SIG_use_up: rt::Sig = rt::Sig { name: "use_up", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Remember what was offered and the limits set, so the next turn can build on it.
pub fn _plan(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_names = a[1].clone();
    let mut v_allowed = a[2].clone();
    let mut v_without = a[3].clone();
    let mut v_minutes = a[4].clone();
    let mut v_offered = a[5].clone();
    let mut v_earlier = V::Undef;
    v_earlier = if rt::isa(&rt::get(&v_memory, rt::k(K + 23 /* meal_plan */))?, &[B::dict]) { rt::get(&v_memory, rt::k(K + 23 /* meal_plan */))? } else { V::dict(rt::Dict::default()) };
    let w287 = { let mut d280 = rt::Dict::default();
rt::dict_put(&mut d280, rt::k(K + 53 /* turn */).clone(), V::int(rt::len(&{ let o281 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o281) { o281 } else { V::list(vec![]) } })?))?;
rt::dict_put(&mut d280, rt::k(K + 65 /* ingredients */).clone(), { let o283 = rt::b(B::list, &[v_names.clone()], &[])?; if rt::truthy(&o283) { o283 } else { rt::b(B::list, &[{ let o282 = rt::get(&v_earlier, rt::k(K + 65 /* ingredients */))?; if rt::truthy(&o282) { o282 } else { rt::k(K + 12).clone() } }], &[])? } })?;
rt::dict_put(&mut d280, rt::k(K + 54 /* allowed */).clone(), if !rt::is_none(&v_allowed) { rt::b(B::sorted, &[v_allowed.clone()], &[])? } else { rt::get(&v_earlier, rt::k(K + 54 /* allowed */))? })?;
rt::dict_put(&mut d280, rt::k(K + 55 /* without */).clone(), rt::b(B::sorted, &[v_without.clone()], &[])?)?;
rt::dict_put(&mut d280, rt::k(K + 56 /* minutes */).clone(), v_minutes.clone())?;
rt::dict_put(&mut d280, rt::k(K + 24 /* offered */).clone(), rt::slice(&rt::add(&rt::b(B::list, &[{ let o284 = rt::get(&v_earlier, rt::k(K + 24 /* offered */))?; if rt::truthy(&o284) { o284 } else { rt::k(K + 12).clone() } }], &[])?, &rt::b(B::list, &[v_offered.clone()], &[])?)?, &V::Int(-4), &V::None, &V::None)?)?;
rt::dict_put(&mut d280, rt::k(K + 38 /* pick */).clone(), rt::index(&{ let o286 = rt::b(B::list, &[v_offered.clone()], &[])?; if rt::truthy(&o286) { o286 } else { V::list(vec![{ let o285 = rt::get(&v_earlier, rt::k(K + 38 /* pick */))?; if rt::truthy(&o285) { o285 } else { rt::k(K + 1 /*  */).clone() } }]) } }, &V::Int(0))?)?;
V::dict(d280) };
    rt::set_index(&v_memory, rt::k(K + 23 /* meal_plan */), w287)?;
    Ok(V::None)
}
static SIG__plan: rt::Sig = rt::Sig { name: "_plan", params: &["memory", "names", "allowed", "without", "minutes", "offered"], positional: 6, vararg: false, kwarg: false };

/// True when the line is news about a meal rather than a request for one.
///
/// "maybe i will cook her favourite thing", said about someone who has died, is news. A line
/// that asks what to cook is a request even when the reading files it as news, because the
/// asking words are in it ("im trying to work out what to cook for six people").
pub fn reads_as_news(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_clean = a[1].clone();
    let mut v_low = V::Undef;
    v_understood = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    if !rt::eq_str(&rt::str(&{ let o289 = rt::get(&v_understood, rt::k(K + 67 /* intent */))?; if rt::truthy(&o289) { o289 } else { rt::k(K + 1 /*  */).clone() } }), "news") {
        return Ok(V::Bool(false));
    }
    v_low = rt::lower(&rt::str(&{ let o291 = v_clean.clone(); if rt::truthy(&o291) { o291 } else { { let o290 = rt::get(&v_understood, rt::k(K + 5 /* clean */))?; if rt::truthy(&o290) { o290 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    return Ok(V::Bool(!{ let mut r292 = false;
    'g292: for x293 in rt::iter(&rt::g(n::G_ASK_IN_NEWS))? {
    let v_cue = x293;
    if rt::contains(&v_low, &v_cue)? { r292 = true; break 'g292; }
    }
r292 }));
}
static SIG_reads_as_news: rt::Sig = rt::Sig { name: "reads_as_news", params: &["understood", "clean"], positional: 2, vararg: false, kwarg: false };

/// True when this line is a request for a meal, not news about one.
pub fn asks_for_a_meal(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_clean = a[1].clone();
    let mut v_intent = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_low = V::Undef;
    v_understood = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_intent = rt::str(&{ let o295 = rt::get(&v_understood, rt::k(K + 67 /* intent */))?; if rt::truthy(&o295) { o295 } else { rt::k(K + 1 /*  */).clone() } });
    v_kind = rt::str(&{ let o296 = rt::get(&v_understood, rt::k(K + 68 /* kind */))?; if rt::truthy(&o296) { o296 } else { rt::k(K + 1 /*  */).clone() } });
    if rt::truthy(&self::reads_as_news(&[v_understood.clone(), v_clean.clone()])?) {
        return Ok(V::Bool(false));
    }
    if (rt::eq_str(&v_kind, "question") || rt::contains(rt::k(K + 70), &v_intent)?) {
        return Ok(V::Bool(true));
    }
    v_low = rt::lower(&rt::str(&{ let o298 = v_clean.clone(); if rt::truthy(&o298) { o298 } else { { let o297 = rt::get(&v_understood, rt::k(K + 5 /* clean */))?; if rt::truthy(&o297) { o297 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    return Ok(V::Bool({ let mut r299 = false;
    'g299: for x300 in rt::iter(&rt::g(n::G_ASK_CUES))? {
    let v_cue = x300;
    if rt::contains(&rt::split(&v_low)?, &v_cue)? { r299 = true; break 'g299; }
    }
r299 }));
}
static SIG_asks_for_a_meal: rt::Sig = rt::Sig { name: "asks_for_a_meal", params: &["understood", "clean"], positional: 2, vararg: false, kwarg: false };

/// True when the line itself names a diet or an allergy.
pub fn says_a_diet(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_low = V::Undef;
    v_low = rt::lower(&rt::str(&{ let o301 = v_text.clone(); if rt::truthy(&o301) { o301 } else { rt::k(K + 1 /*  */).clone() } }))?;
    return Ok(V::Bool({ let mut r302 = false;
    'g302: for x303 in rt::iter(&rt::g(n::G_DIET_WORDS))? {
    let v_cue = x303;
    if rt::contains(&v_low, &v_cue)? { r302 = true; break 'g302; }
    }
r302 }));
}
static SIG_says_a_diet: rt::Sig = rt::Sig { name: "says_a_diet", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// A picnic or a day out: what to pack, not what to cook.
pub fn _carry(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_reply = V::Undef;
    v_line = rt::lower(&rt::str(&{ let o304 = rt::get(&v_understood, rt::k(K + 5 /* clean */))?; if rt::truthy(&o304) { o304 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if !{ let mut r305 = false;
    'g305: for x306 in rt::iter(rt::k(K + 71))? {
    let v_word = x306;
    if rt::contains(&v_line, &v_word)? { r305 = true; break 'g305; }
    }
r305 } {
        return Ok(V::None);
    }
    if { let mut r307 = false;
    'g307: for x308 in rt::iter(rt::k(K + 72))? {
    let v_word = x308;
    if rt::contains(&v_line, &v_word)? { r307 = true; break 'g307; }
    }
r307 } {
        return Ok(V::None);
    }
    if { let mut r309 = false;
    'g309: for x310 in rt::iter(rt::k(K + 73))? {
    let v_word = x310;
    if rt::contains(&v_line, &v_word)? { r309 = true; break 'g309; }
    }
r309 } {
        if !{ let mut r311 = false;
        'g311: for x312 in rt::iter(rt::k(K + 74))? {
        let v_word = x312;
        if rt::contains(&v_line, &v_word)? { r311 = true; break 'g311; }
        }
r311 } {
            return Ok(V::None);
        }
    }
    if { let mut r313 = false;
    'g313: for x314 in rt::iter(rt::k(K + 75))? {
    let v_word = x314;
    if rt::contains(&v_line, &v_word)? { r313 = true; break 'g313; }
    }
r313 } {
        return Ok(V::None);
    }
    if ({ let mut r315 = false;
    'g315: for x316 in rt::iter(rt::k(K + 76))? {
    let v_word = x316;
    if rt::contains(&v_line, &v_word)? { r315 = true; break 'g315; }
    }
r315 } && { let mut r317 = false;
    'g317: for x318 in rt::iter(rt::k(K + 77))? {
    let v_word = x318;
    if rt::contains(&v_line, &v_word)? { r317 = true; break 'g317; }
    }
r317 }) {
        return Ok(V::None);
    }
    v_reply = self::_variant(&[rt::g(n::G_CARRY_REPLIES), v_understood.clone(), v_memory.clone()])?;
    if { let mut r319 = false;
    'g319: for x320 in rt::iter(rt::k(K + 78))? {
    let v_word = x320;
    if rt::contains(&v_line, &v_word)? { r319 = true; break 'g319; }
    }
r319 } {
        v_reply = rt::method(&rt::method(&v_reply, "replace", &[rt::k(K + 79 /* cold sausages or sausage rolls,  */).clone(), rt::k(K + 1 /*  */).clone()], &[])?, "replace", &[rt::k(K + 80 /* sausage rolls,  */).clone(), rt::k(K + 1 /*  */).clone()], &[])?;
    }
    if { let mut r321 = false;
    'g321: for x322 in rt::iter(rt::k(K + 81))? {
    let v_word = x322;
    if rt::contains(&v_line, &v_word)? { r321 = true; break 'g321; }
    }
r321 } {
        let z323 = rt::k(K + 82).clone();
        rt::iadd(&mut v_reply, &z323)?;
    }
    return Ok(v_reply.clone());
}
static SIG__carry: rt::Sig = rt::Sig { name: "_carry", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// cooking.py's answer for a kitchen with no oven, hob or microwave, or None.
pub fn _kitchen_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_answer = V::Undef;
    let _ = rt::import_from(crate::knowledge::ID, "cooking")?;
    v_answer = crate::knowledge::cooking::without(&[v_understood.clone()])?;
    return Ok(if (rt::isa(&v_answer, &[B::str]) && rt::truthy(&rt::strip(&v_answer)?)) { v_answer.clone() } else { V::None });
}
static SIG__kitchen_answer: rt::Sig = rt::Sig { name: "_kitchen_answer", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The line and the last few turns, lowercased, for cues that hold across turns.
pub fn _said_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_clean = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_turn = V::Undef;
    v_said = V::list(vec![rt::str(&{ let o324 = v_clean.clone(); if rt::truthy(&o324) { o324 } else { rt::k(K + 1 /*  */).clone() } })]);
    'l327: for x325 in rt::iter(&rt::slice(&{ let o326 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o326) { o326 } else { rt::k(K + 12).clone() } }, &V::Int(-4), &V::None, &V::None)?)? {
        v_turn = x325;
        if (rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::get(&v_turn, rt::k(K + 42 /* user */))?)) {
            let _ = rt::method(&v_said, "append", &[rt::lower(&rt::str(&rt::index(&v_turn, rt::k(K + 42 /* user */))?))?], &[])?;
        }
    }
    return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[v_said.clone()], &[])?);
}
static SIG__said_about: rt::Sig = rt::Sig { name: "_said_about", params: &["memory", "clean"], positional: 2, vararg: false, kwarg: false };

/// The diet word the person used about themselves, if they used one.
pub fn _diet_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_about = V::Undef;
    let mut v_cue = V::Undef;
    let mut v_reads = V::Undef;
    v_said = rt::join(rt::k(K + 0 /*   */), { let mut l328: Vec<V> = Vec::new();
    for x329 in rt::iter(&rt::slice(&{ let o330 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o330) { o330 } else { rt::k(K + 12).clone() } }, &V::Int(-6), &V::None, &V::None)?)? {
    let v_turn = x329;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l328.push(rt::lower(&rt::str(&{ let o331 = rt::get(&{ let o333 = v_turn.clone(); if rt::truthy(&o333) { o333 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 42 /* user */))?; if rt::truthy(&o331) { o331 } else { rt::k(K + 1 /*  */).clone() } }))?);
    }
l328 })?;
    if (rt::isa(&v_understood, &[B::dict]) && rt::truthy(&rt::get(&v_understood, rt::k(K + 5 /* clean */))?)) {
        let z334 = rt::add(rt::k(K + 0 /*   */), &rt::lower(&rt::str(&rt::index(&v_understood, rt::k(K + 5 /* clean */))?))?)?;
        rt::iadd(&mut v_said, &z334)?;
    }
    v_about = if rt::isa(&rt::get(&v_memory, rt::k(K + 42 /* user */))?, &[B::dict]) { rt::get(&v_memory, rt::k(K + 42 /* user */))? } else { V::dict(rt::Dict::default()) };
    v_said = rt::strip(&rt::add(&rt::add(&rt::lower(&rt::str(&{ let o336 = rt::get(&v_about, rt::k(K + 43 /* diet */))?; if rt::truthy(&o336) { o336 } else { rt::k(K + 1 /*  */).clone() } }))?, rt::k(K + 0 /*   */))?, &v_said)?)?;
    'l338: for x337 in rt::iter(&rt::g(n::G_DIET_SAID))? {
        let w339 = x337;
        let u339 = rt::unpack(&w339, 2)?;
        v_cue = u339[0].clone();
        v_reads = u339[1].clone();
        if rt::contains(&v_said, &v_cue)? {
            return Ok(v_reads.clone());
        }
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__diet_said: rt::Sig = rt::Sig { name: "_diet_said", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A sentence they were told a turn ago is not an answer.
///
/// A follow-up can land back on the idea just given ("and how long does that take?"), and
/// saying the same sentence again is no help; the clock is what is still unknown then.
pub fn _fresh(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_item = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_head = V::Undef;
    v_turns = { let o340 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o340) { o340 } else { V::list(vec![]) } };
    v_last = rt::k(K + 1 /*  */).clone();
    'l342: for x341 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_turn = x341;
        if (rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::get(&v_turn, rt::k(K + 64 /* bot */))?)) {
            v_last = rt::str(&rt::index(&v_turn, rt::k(K + 64 /* bot */))?);
            break 'l342;
        }
    }
    if !rt::truthy(&v_last) {
        return Ok(v_reply.clone());
    }
    v_head = rt::index(&rt::b(B::re_split, &[rt::k(K + 83 /* (?<=\\.)\\s+ */).clone(), v_reply.clone()], &[])?, &V::Int(0))?;
    if (rt::truthy(&v_head) && rt::contains(&v_last, &v_head)?) {
        return Ok({ let mut s343 = String::new(); rt::push_str(&mut s343, &rt::method(&rt::getattr(&v_item, "said")?, "capitalize", &[], &[])?); s343.push_str(" takes about "); rt::push_str(&mut s343, &rt::getattr(&v_item, "minutes")?); s343.push_str(" minutes."); V::from(s343) });
    }
    return Ok(v_reply.clone());
}
static SIG__fresh: rt::Sig = rt::Sig { name: "_fresh", params: &["reply", "item", "memory"], positional: 3, vararg: false, kwarg: false };

/// What cooking.py says for a meal for a table, or None when it has nothing.
pub fn _crowd_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_text = V::Undef;
    let mut v_answer = V::Undef;
    let _ = rt::import_from(crate::knowledge::ID, "cooking")?;
    v_said = V::list(vec![rt::str(&{ let o344 = rt::get(&v_understood, rt::k(K + 5 /* clean */))?; if rt::truthy(&o344) { o344 } else { rt::k(K + 1 /*  */).clone() } })]);
    'l347: for x345 in rt::iter(&rt::slice(&{ let o346 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o346) { o346 } else { rt::k(K + 12).clone() } }, &V::Int(-4), &V::None, &V::None)?)? {
        v_turn = x345;
        if (rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::get(&v_turn, rt::k(K + 42 /* user */))?)) {
            let _ = rt::method(&v_said, "append", &[rt::str(&rt::index(&v_turn, rt::k(K + 42 /* user */))?)], &[])?;
        }
    }
    v_text = rt::lower(&rt::method(rt::k(K + 0 /*   */), "join", &[v_said.clone()], &[])?)?;
    v_text = rt::b(B::re_sub, &[rt::k(K + 84).clone(), rt::k(K + 0 /*   */).clone(), v_text.clone()], &[])?;
    v_answer = rt::call(&rt::g(crate::knowledge::cooking::n::G__crowd_or_any), &[v_text.clone(), crate::knowledge::cooking::_excluded(&[v_text.clone()])?], &[])?;
    return Ok(if rt::isa(&v_answer, &[B::str]) { v_answer.clone() } else { V::None });
}
static SIG__crowd_answer: rt::Sig = rt::Sig { name: "_crowd_answer", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The word for how many are eating, so the reply says "four" the way the line did.
pub fn _count_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_number = a[0].clone();
    return Ok(rt::method(&rt::g(n::G_COUNT_WORDS), "get", &[rt::b(B::int, &[v_number.clone()], &[])?, rt::str(&rt::b(B::int, &[v_number.clone()], &[])?)], &[])?);
}
static SIG__count_word: rt::Sig = rt::Sig { name: "_count_word", params: &["number"], positional: 1, vararg: false, kwarg: false };

/// How many people are eating, when the line or the last few turns said so.
pub fn _for_a_table(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_joined = V::Undef;
    let mut v_kids_named = V::Undef;
    let mut v_text = V::Undef;
    let mut v_counts = V::Undef;
    let mut v_word = V::Undef;
    let mut v_value = V::Undef;
    let mut v_best = V::Undef;
    v_said = V::list(vec![rt::lower(&rt::str(&{ let o348 = rt::get(&v_understood, rt::k(K + 5 /* clean */))?; if rt::truthy(&o348) { o348 } else { rt::k(K + 1 /*  */).clone() } }))?]);
    'l351: for x349 in rt::iter(&rt::slice(&{ let o350 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o350) { o350 } else { rt::k(K + 12).clone() } }, &V::Int(-4), &V::None, &V::None)?)? {
        v_turn = x349;
        if (rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::get(&v_turn, rt::k(K + 42 /* user */))?)) {
            let _ = rt::method(&v_said, "append", &[rt::lower(&rt::str(&rt::index(&v_turn, rt::k(K + 42 /* user */))?))?], &[])?;
        }
    }
    v_joined = rt::method(rt::k(K + 0 /*   */), "join", &[v_said.clone()], &[])?;
    v_kids_named = V::Bool(rt::truthy(&rt::method(&rt::g(n::G__AGE_SHAPE), "search", &[v_joined.clone()], &[])?));
    v_text = rt::method(&rt::g(n::G__AGE_SHAPE), "sub", &[rt::k(K + 0 /*   */).clone(), v_joined.clone()], &[])?;
    v_counts = V::list({ let mut l352: Vec<V> = Vec::new();
    for x353 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 85).clone(), v_text.clone()], &[])?)? {
    let v_n = x353;
    l352.push(rt::b(B::int, &[v_n.clone()], &[])?);
    }
l352 });
    'l355: for x354 in rt::iter(&rt::method(&rt::g(n::G_CROWD_SAID), "items", &[], &[])?)? {
        let w356 = x354;
        let u356 = rt::unpack(&w356, 2)?;
        v_word = u356[0].clone();
        v_value = u356[1].clone();
        if (rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 86 /* \\bfor\\s+ */), &v_word)?, rt::k(K + 87 /* \\b(?!\\s*(?:min|minute|hour)) */))?, v_text.clone()], &[])?) || rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 88 /* \\b */), &v_word)?, rt::k(K + 89 /* \\s+(?:people|of us|adults|guests|coming)\\b */))?, v_text.clone()], &[])?)) {
            let _ = rt::method(&v_counts, "append", &[v_value.clone()], &[])?;
        }
    }
    if { let mut r357 = false;
    'g357: for x358 in rt::iter(&rt::g(n::G_CROWD_ASK))? {
    let v_phrase = x358;
    if rt::contains(&v_text, &v_phrase)? { r357 = true; break 'g357; }
    }
r357 } {
        let _ = rt::method(&v_counts, "append", &[V::Int(6)], &[])?;
    }
    if rt::truthy(&v_counts) {
        v_best = rt::b(B::max, &[v_counts.clone()], &[])?;
        if (rt::truthy(&v_kids_named) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 90 /* \\badults?\\b */).clone(), v_text.clone()], &[])?)) {
            return Ok(rt::add(&v_best, &V::int(rt::len(&rt::method(&rt::g(n::G__AGE_SHAPE), "findall", &[v_joined.clone()], &[])?)?))?);
        }
        return Ok(v_best.clone());
    }
    return Ok(if rt::truthy(&v_kids_named) { V::Int(0) } else { V::Int(0) });
}
static SIG__for_a_table: rt::Sig = rt::Sig { name: "_for_a_table", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the words after "with" name the people eating, not ingredients.
pub fn _company(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_tail = a[0].clone();
    return Ok(V::Bool({ let mut r359 = false;
    'g359: for x360 in rt::iter(&v_tail)? {
    let v_word = x360;
    if (rt::contains(&rt::g(n::G_COMPANY), &v_word)? || rt::contains(&rt::g(n::G_COMPANY), &rt::method(&v_word, "rstrip", &[rt::k(K + 48 /* s */).clone()], &[])?)?) { r359 = true; break 'g359; }
    }
r359 }));
}
static SIG__company: rt::Sig = rt::Sig { name: "_company", params: &["tail"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks what to make with a food the table has never heard of.
pub fn _unknown_ingredient(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_known = a[1].clone();
    let mut v_match = V::Undef;
    let mut v_rest = V::Undef;
    'l362: for x361 in rt::iter(&rt::method(&rt::g(n::G_WITH_ASK), "finditer", &[v_clean.clone()], &[])?)? {
        v_match = x361;
        v_rest = V::list({ let mut l363: Vec<V> = Vec::new();
        for x364 in rt::iter(&rt::method(&rt::g(n::G_WORD), "findall", &[rt::method(&v_match, "group", &[V::Int(1)], &[])?], &[])?)? {
        let v_word = x364;
        if !(!rt::contains(&rt::g(n::G_KITCHEN_WORDS), &v_word)? && !rt::contains(&rt::g(n::G_NOT_AN_INGREDIENT), &v_word)? && !rt::truthy(&rt::method(&v_word, "isdigit", &[], &[])?)) { continue; }
        l363.push(v_word.clone());
        }
l363 });
        if !rt::truthy(&v_rest) {
            return Ok(V::Bool(false));
        }
        if rt::truthy(&self::_company(&[v_rest.clone()])?) {
            continue 'l362;
        }
        if !{ let mut r365 = false;
        'g365: for x366 in rt::iter(&v_rest)? {
        let v_word = x366;
        if (rt::contains(&v_known, &v_word)? || rt::contains(&v_known, &rt::method(&v_word, "rstrip", &[rt::k(K + 48 /* s */).clone()], &[])?)? || rt::contains(&v_known, &rt::method(&v_word, "rstrip", &[rt::k(K + 60 /* es */).clone()], &[])?)?) { r365 = true; break 'g365; }
        }
r365 } {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__unknown_ingredient: rt::Sig = rt::Sig { name: "_unknown_ingredient", params: &["clean", "known"], positional: 2, vararg: false, kwarg: false };

/// True for "a recipe for <dish>" where the dish is not food the tables know.
pub fn _unknown_dish_recipe(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_known = a[1].clone();
    let mut v_match = V::Undef;
    let mut v_tail = V::Undef;
    v_match = rt::method(&rt::g(n::G_RECIPE_FOR), "search", &[v_clean.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::Bool(false));
    }
    v_tail = V::list({ let mut l367: Vec<V> = Vec::new();
    for x368 in rt::iter(&rt::method(&rt::g(n::G_WORD), "findall", &[rt::method(&v_match, "group", &[V::Int(1)], &[])?], &[])?)? {
    let v_word = x368;
    if !(!rt::contains(&rt::g(n::G_KITCHEN_WORDS), &v_word)? && !rt::contains(&rt::g(n::G_NOT_A_DISH_NAME), &v_word)? && !rt::truthy(&rt::method(&v_word, "isdigit", &[], &[])?)) { continue; }
    l367.push(v_word.clone());
    }
l367 });
    if !rt::truthy(&v_tail) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!{ let mut r369 = false;
    'g369: for x370 in rt::iter(&v_tail)? {
    let v_word = x370;
    if (rt::contains(&v_known, &v_word)? || rt::contains(&v_known, &rt::method(&v_word, "rstrip", &[rt::k(K + 48 /* s */).clone()], &[])?)? || rt::contains(&v_known, &rt::method(&v_word, "rstrip", &[rt::k(K + 60 /* es */).clone()], &[])?)?) { r369 = true; break 'g369; }
    }
r369 }));
}
static SIG__unknown_dish_recipe: rt::Sig = rt::Sig { name: "_unknown_dish_recipe", params: &["clean", "known"], positional: 2, vararg: false, kwarg: false };

/// True when the line names food the dish table has no row for.
///
/// The line is read as the understanding engine read it, repairs and all. Both readers below
/// match the line rather than its words ("a recipe for <dish>"), and read as typed the shape
/// slipped past every line with the slip inside the word "recipe" itself: "i need a recipie for
/// shortbread" was answered with ten-minute dinners while the shortbread card was waiting.
pub fn unknown_food(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_clean = V::Undef;
    let mut v_known_food = V::Undef;
    let mut v_words = V::Undef;
    v_clean = rt::lower(&crate::understanding::line_as_read(&[v_understood.clone()])?)?;
    v_known_food = rt::bit_or(&rt::b(B::set, &[rt::g(n::G_FOOD_WORDS)], &[])?, &rt::b(B::set, &[rt::g(n::G_INGREDIENTS)], &[])?)?;
    'l372: for x371 in rt::iter(&rt::method(&rt::g(n::G_INGREDIENTS), "values", &[], &[])?)? {
        v_words = x371;
        let _ = rt::method(&v_known_food, "update", &[v_words.clone()], &[])?;
    }
    if rt::truthy(&self::_unknown_ingredient(&[v_clean.clone(), v_known_food.clone()])?) {
        return Ok(V::Bool(true));
    }
    return Ok(self::_unknown_dish_recipe(&[v_clean.clone(), v_known_food.clone()])?);
}
static SIG_unknown_food: rt::Sig = rt::Sig { name: "unknown_food", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line's "without X" is a thing this table cannot read as a food or a diet.
///
/// The dishes know foods and diets. Anything else is the rest of the bot's business, and this
/// table answering it is how "i dont have any money" came back with a curry.
pub fn _something_it_has_not_got(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_allowed = a[1].clone();
    let mut v_without = a[2].clone();
    let mut v_clean = V::Undef;
    let mut v_match = V::Undef;
    let mut v_word = V::Undef;
    if (!rt::is_none(&v_allowed) || rt::truthy(&v_without)) {
        return Ok(V::Bool(false));
    }
    v_clean = rt::lower(&rt::str(&{ let o373 = rt::get(&{ let o375 = v_understood.clone(); if rt::truthy(&o375) { o375 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o373) { o373 } else { rt::k(K + 1 /*  */).clone() } }))?;
    v_match = rt::method(&rt::g(n::G_WITHOUT_WORD), "search", &[v_clean.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::Bool(false));
    }
    v_word = rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 91 /* food */).clone()], &[])?)?;
    return Ok(V::Bool((!rt::contains(&rt::g(n::G_NOT_FOOD_LIMITS), &v_word)? && !rt::contains(&rt::g(n::G_FOOD_WORDS), &v_word)? && !rt::contains(&rt::g(n::G_FOOD_WORDS), &rt::method(&v_word, "rstrip", &[rt::k(K + 48 /* s */).clone()], &[])?)?)));
}
static SIG__something_it_has_not_got: rt::Sig = rt::Sig { name: "_something_it_has_not_got", params: &["understood", "allowed", "without"], positional: 3, vararg: false, kwarg: false };

/// A dinner idea for this line: from what they named, within the limits they set.
pub fn suggest(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_plan = V::Undef;
    let mut v_allowed = V::Undef;
    let mut v_without = V::Undef;
    let mut v_minutes = V::Undef;
    let mut v_names = V::Undef;
    let mut v_clean = V::Undef;
    let mut v_kitchen = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_impress = V::Undef;
    let mut v_impress_ask = V::Undef;
    let mut v_news = V::Undef;
    let mut v_hungry = V::Undef;
    let mut v_fancying_a_shape = V::Undef;
    let mut v_wanting = V::Undef;
    let mut v_out_of = V::Undef;
    let mut v_limit_follow = V::Undef;
    let mut v_crowd = V::Undef;
    let mut v_asked_for = V::Undef;
    let mut v_known_here = V::Undef;
    let mut v_carried = V::Undef;
    let mut v_ruled_now = V::Undef;
    let mut v_off_limits = V::Undef;
    let mut v_pick = V::Undef;
    let mut v_reason = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_ranked = V::Undef;
    let mut v_offered = V::Undef;
    let mut v_fresh = V::Undef;
    let mut v_best = V::Undef;
    let mut v_slower = V::Undef;
    let mut v_shown = V::Undef;
    let mut v_first = V::Undef;
    let mut v_stick = V::Undef;
    let mut v_how = V::Undef;
    let mut v_when = V::Undef;
    let mut v_second = V::Undef;
    let mut v_picks = V::Undef;
    let mut v_names_offered = V::Undef;
    let mut v_said = V::Undef;
    let mut v_last = V::Undef;
    let mut v_said_words = V::Undef;
    let mut v_thrifty = V::Undef;
    let mut v_eaters = V::Undef;
    let mut v_opener = V::Undef;
    let mut v_one = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_others = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_shared = V::Undef;
    let mut v_options = V::Undef;
    let mut v_alt = V::Undef;
    if rt::truthy(&crate::knowledge::lookup::says_it_has_gone_off(&[rt::get(&v_understood, rt::k(K + 5 /* clean */))?])?) {
        return Ok(V::None);
    }
    if rt::truthy(&crate::knowledge::dishes::a_dish_is_already_the_plan(&[rt::str(&{ let o379 = rt::get(&{ let o381 = v_understood.clone(); if rt::truthy(&o381) { o381 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 14 /* norm_text */))?; if rt::truthy(&o379) { o379 } else { { let o376 = rt::get(&{ let o378 = v_understood.clone(); if rt::truthy(&o378) { o378 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o376) { o376 } else { rt::k(K + 1 /*  */).clone() } } } })])?) {
        return Ok(V::None);
    }
    v_plan = if rt::isa(&rt::get(&v_memory, rt::k(K + 23 /* meal_plan */))?, &[B::dict]) { rt::get(&v_memory, rt::k(K + 23 /* meal_plan */))? } else { V::dict(rt::Dict::default()) };
    let w383 = self::_limits(&[v_understood.clone(), v_memory.clone()])?;
    let u383 = rt::unpack(&w383, 3)?;
    v_allowed = u383[0].clone();
    v_without = u383[1].clone();
    v_minutes = u383[2].clone();
    v_names = V::list({ let mut l384: Vec<V> = Vec::new();
    for x385 in rt::iter(&self::_named(&[v_understood.clone()])?)? {
    let v_name = x385;
    if !!rt::contains(&v_without, &v_name)? { continue; }
    l384.push(v_name.clone());
    }
l384 });
    if rt::truthy(&self::_something_it_has_not_got(&[v_understood.clone(), v_allowed.clone(), v_without.clone()])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&v_names) && !{ let mut r386 = false;
    'g386: for x387 in rt::iter(&v_names)? {
    let v_name = x387;
    if rt::contains(&rt::g(n::G_IN_A_DISH), &v_name)? { r386 = true; break 'g386; }
    }
r386 }) {
        return Ok(V::None);
    }
    v_clean = rt::lower(&rt::str(&{ let o388 = rt::get(&v_understood, rt::k(K + 5 /* clean */))?; if rt::truthy(&o388) { o388 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if (!rt::truthy(&v_names) && !rt::truthy(&self::_for_a_table(&[v_memory.clone(), v_understood.clone()])?) && { let mut r389 = false;
    'g389: for x390 in rt::iter(&rt::g(n::G_MEAL_WORD))? {
    let v_cue = x390;
    if rt::contains(&v_clean, &v_cue)? { r389 = true; break 'g389; }
    }
r389 } && { let mut r391 = false;
    'g391: for x392 in rt::iter(&rt::g(n::G_CHILD_AT_TABLE))? {
    let v_cue = x392;
    if rt::contains(&v_clean, &v_cue)? { r391 = true; break 'g391; }
    }
r391 }) {
        return Ok(rt::g(n::G_KIDS_IDEA));
    }
    v_kitchen = self::_kitchen_answer(&[v_understood.clone()])?;
    if rt::truthy(&v_kitchen) {
        return Ok(v_kitchen.clone());
    }
    if ({ let mut r393 = false;
    'g393: for x394 in rt::iter(&rt::g(n::G_BEFORE_EVENT))? {
    let v_cue = x394;
    if rt::contains(&v_clean, &v_cue)? { r393 = true; break 'g393; }
    }
r393 } && { let mut r395 = false;
    'g395: for x396 in rt::iter(&rt::g(n::G_EVENT_WORDS))? {
    let v_word = x396;
    if rt::contains(&v_clean, &v_word)? { r395 = true; break 'g395; }
    }
r395 }) {
        return Ok(V::None);
    }
    if ({ let mut r397 = false;
    'g397: for x398 in rt::iter(&rt::g(n::G_SMALL_PEOPLE))? {
    let v_cue = x398;
    if rt::contains(&v_clean, &v_cue)? { r397 = true; break 'g397; }
    }
r397 } && !{ let mut r399 = false;
    'g399: for x400 in rt::iter(&rt::g(n::G_MEAL_WORD))? {
    let v_cue = x400;
    if rt::contains(&v_clean, &v_cue)? { r399 = true; break 'g399; }
    }
r399 }) {
        return Ok(V::None);
    }
    if { let mut r401 = false;
    'g401: for x402 in rt::iter(&rt::g(n::G_NOT_A_MEAL_SUBJECT))? {
    let v_cue = x402;
    if rt::contains(&v_clean, &v_cue)? { r401 = true; break 'g401; }
    }
r401 } {
        return Ok(V::None);
    }
    if { let mut r403 = false;
    'g403: for x404 in rt::iter(&rt::g(n::G_DESSERT_ASK))? {
    let v_cue = x404;
    if rt::contains(&v_clean, &v_cue)? { r403 = true; break 'g403; }
    }
r403 } {
        return Ok(V::None);
    }
    if ({ let mut r405 = false;
    'g405: for x406 in rt::iter(&rt::g(n::G_TECHNIQUE_ASK))? {
    let v_cue = x406;
    if rt::contains(&v_clean, &v_cue)? { r405 = true; break 'g405; }
    }
r405 } && !{ let mut r407 = false;
    'g407: for x408 in rt::iter(&rt::g(n::G_USE_UP_ASK))? {
    let v_cue = x408;
    if rt::contains(&v_clean, &v_cue)? { r407 = true; break 'g407; }
    }
r407 }) {
        return Ok(V::None);
    }
    if { let mut r409 = false;
    'g409: for x410 in rt::iter(&rt::g(n::G_REPAIR))? {
    let v_cue = x410;
    if rt::contains(&v_clean, &v_cue)? { r409 = true; break 'g409; }
    }
r409 } {
        return Ok(V::None);
    }
    if { let mut r411 = false;
    'g411: for x412 in rt::iter(&rt::g(n::G_MAKING_AT_HOME))? {
    let v_cue = x412;
    if rt::contains(&v_clean, &v_cue)? { r411 = true; break 'g411; }
    }
r411 } {
        return Ok(V::None);
    }
    if { let mut r413 = false;
    'g413: for x414 in rt::iter(&rt::g(n::G_OTHER_PEOPLE))? {
    let v_cue = x414;
    if rt::contains(&v_clean, &v_cue)? { r413 = true; break 'g413; }
    }
r413 } {
        return Ok(V::None);
    }
    if ({ let mut r415 = false;
    'g415: for x416 in rt::iter(&rt::g(n::G_UNWELL))? {
    let v_cue = x416;
    if rt::contains(&v_clean, &v_cue)? { r415 = true; break 'g415; }
    }
r415 } && !{ let mut r417 = false;
    'g417: for x418 in rt::iter(&rt::g(n::G_SICK_OF))? {
    let v_cue = x418;
    if rt::contains(&v_clean, &v_cue)? { r417 = true; break 'g417; }
    }
r417 }) {
        return Ok(V::None);
    }
    if rt::truthy(&self::unknown_food(&[v_understood.clone()])?) {
        return Ok(V::None);
    }
    if { let mut r419 = false;
    'g419: for x420 in rt::iter(&rt::add(&rt::g(n::G_GLUTEN), &rt::g(n::G_CONDITION))?)? {
    let v_cue = x420;
    if rt::contains(&self::_said_about(&[v_memory.clone(), v_clean.clone()])?, &v_cue)? { r419 = true; break 'g419; }
    }
r419 } {
        return Ok(V::None);
    }
    v_asked = V::Bool({ let mut r421 = false;
    'g421: for x422 in rt::iter(&rt::g(n::G_ASK_WORDS))? {
    let v_word = x422;
    if rt::contains(&v_clean, &v_word)? { r421 = true; break 'g421; }
    }
r421 });
    v_impress = V::Bool({ let mut r423 = false;
    'g423: for x424 in rt::iter(&rt::g(n::G_IMPRESS))? {
    let v_cue = x424;
    if rt::contains(&v_clean, &v_cue)? { r423 = true; break 'g423; }
    }
r423 });
    v_impress_ask = { let o431 = V::Bool({ let mut r432 = false;
    'g432: for x433 in rt::iter(&rt::g(n::G_IMPRESS_ASK))? {
    let v_cue = x433;
    if rt::contains(&v_clean, &v_cue)? { r432 = true; break 'g432; }
    }
r432 }); if rt::truthy(&o431) { o431 } else { V::Bool(({ let mut r427 = false;
    'g427: for x428 in rt::iter(&rt::g(n::G_IMPRESS_FOR))? {
    let v_cue = x428;
    if rt::contains(&v_clean, &v_cue)? { r427 = true; break 'g427; }
    }
r427 } && { let mut r429 = false;
    'g429: for x430 in rt::iter(&rt::g(n::G_IMPRESS_WORTH))? {
    let v_cue = x430;
    if rt::contains(&v_clean, &v_cue)? { r429 = true; break 'g429; }
    }
r429 })) } };
    v_news = self::reads_as_news(&[v_understood.clone(), v_clean.clone()])?;
    v_hungry = V::Bool({ let mut r434 = false;
    'g434: for x435 in rt::iter(&rt::g(n::G_HUNGRY))? {
    let v_cue = x435;
    if rt::contains(&v_clean, &v_cue)? { r434 = true; break 'g434; }
    }
r434 });
    v_fancying_a_shape = V::Bool(({ let mut r438 = false;
    'g438: for x439 in rt::iter(&rt::g(n::G_DISH_STYLE))? {
    let v_cue = x439;
    if rt::contains(&v_clean, &v_cue)? { r438 = true; break 'g438; }
    }
r438 } || { let mut r440 = false;
    'g440: for x441 in rt::iter(&rt::g(n::G_STYLE_CUES))? {
    let v_cue = x441;
    if rt::contains(&v_clean, &v_cue)? { r440 = true; break 'g440; }
    }
r440 }));
    v_wanting = { let o442 = V::Bool({ let mut r443 = false;
    'g443: for x444 in rt::iter(&rt::g(n::G_STYLE_WANT))? {
    let v_cue = x444;
    if rt::contains(&v_clean, &v_cue)? { r443 = true; break 'g443; }
    }
r443 }); if !rt::truthy(&o442) { o442 } else { v_fancying_a_shape.clone() } };
    v_out_of = V::Bool((rt::truthy(&self::_ruled_out(&[v_clean.clone()])?) && rt::truthy(&rt::get(&v_plan, rt::k(K + 24 /* offered */))?)));
    if (rt::truthy(&v_news) && rt::is_none(&v_minutes) && !rt::truthy(&v_names) && !rt::truthy(&rt::get(&v_plan, rt::k(K + 65 /* ingredients */))?) && !rt::truthy(&v_hungry) && !rt::truthy(&v_wanting) && !rt::truthy(&v_out_of) && !rt::truthy(&v_impress_ask)) {
        return Ok(V::None);
    }
    v_limit_follow = V::Bool((!rt::is_none(&v_allowed) && rt::truthy(&rt::get(&v_plan, rt::k(K + 24 /* offered */))?)));
    if !(rt::truthy(&v_names) || rt::truthy(&rt::get(&v_plan, rt::k(K + 65 /* ingredients */))?) || !rt::is_none(&v_minutes) || rt::truthy(&v_asked) || rt::truthy(&v_limit_follow) || rt::truthy(&v_wanting) || rt::truthy(&v_out_of) || rt::truthy(&v_impress_ask)) {
        return Ok(V::None);
    }
    if (!rt::truthy(&v_names) && rt::eq_str(&rt::str(&{ let o445 = rt::get(&v_understood, rt::k(K + 68 /* kind */))?; if rt::truthy(&o445) { o445 } else { rt::k(K + 1 /*  */).clone() } }), "thanks")) {
        return Ok(V::None);
    }
    if (rt::ge(&self::_for_a_table(&[v_memory.clone(), v_understood.clone()])?, &V::Int(6))? && rt::truthy(&self::asks_for_a_meal(&[v_understood.clone(), v_clean.clone()])?) && !rt::truthy(&self::says_a_diet(&[v_clean.clone()])?)) {
        v_crowd = self::_crowd_answer(&[v_memory.clone(), v_understood.clone()])?;
        if rt::truthy(&v_crowd) {
            return Ok(v_crowd.clone());
        }
    }
    if { let mut r446 = false;
    'g446: for x447 in rt::iter(&rt::g(n::G_LUNCH_ASK))? {
    let v_cue = x447;
    if rt::contains(&v_clean, &v_cue)? { r446 = true; break 'g446; }
    }
r446 } {
        return Ok(V::None);
    }
    if (!rt::truthy(&v_names) && rt::truthy(&rt::method(&rt::g(n::G_WITH_ASK), "search", &[v_clean.clone()], &[])?)) {
        v_asked_for = V::list({ let mut l448: Vec<V> = Vec::new();
        for x449 in rt::iter(&rt::method(&rt::g(n::G_WORD), "findall", &[rt::method(&rt::method(&rt::g(n::G_WITH_ASK), "search", &[v_clean.clone()], &[])?, "group", &[V::Int(1)], &[])?], &[])?)? {
        let v_word = x449;
        if !(!rt::contains(&rt::g(n::G_KITCHEN_WORDS), &v_word)? && !rt::contains(&rt::g(n::G_NOT_AN_INGREDIENT), &v_word)? && !rt::truthy(&rt::method(&v_word, "isdigit", &[], &[])?)) { continue; }
        l448.push(v_word.clone());
        }
l448 });
        v_known_here = V::set({ let mut t450 = rt::Set::default();
        for x451 in rt::iter(&rt::method(&rt::g(n::G_INGREDIENTS), "values", &[], &[])?)? {
        let v_forms = x451;
        for x452 in rt::iter(&v_forms)? {
        let v_form = x452;
        let y450 = v_form.clone();
        rt::set_put(&mut t450, y450)?;
        }
        }
t450 });
        if (rt::truthy(&v_asked_for) && !rt::truthy(&self::_company(&[v_asked_for.clone()])?) && !{ let mut r453 = false;
        'g453: for x454 in rt::iter(&v_asked_for)? {
        let v_word = x454;
        if (rt::contains(&v_known_here, &v_word)? || rt::contains(&v_known_here, &rt::method(&v_word, "rstrip", &[rt::k(K + 48 /* s */).clone()], &[])?)?) { r453 = true; break 'g453; }
        }
r453 }) {
            return Ok(V::None);
        }
    }
    v_carried = V::Bool(!rt::truthy(&v_names));
    v_names = { let o458 = v_names.clone(); if rt::truthy(&o458) { o458 } else { V::list({ let mut l455: Vec<V> = Vec::new();
    for x456 in rt::iter(&{ let o457 = rt::get(&v_plan, rt::k(K + 65 /* ingredients */))?; if rt::truthy(&o457) { o457 } else { rt::k(K + 12).clone() } })? {
    let v_name = x456;
    if !!rt::contains(&v_without, &v_name)? { continue; }
    l455.push(v_name.clone());
    }
l455 }) } };
    if (rt::truthy(&v_carried) && rt::truthy(&v_names) && ({ let mut r459 = false;
    'g459: for x460 in rt::iter(&rt::g(n::G_DISH_STYLE))? {
    let v_cue = x460;
    if rt::contains(&v_clean, &v_cue)? { r459 = true; break 'g459; }
    }
r459 } || { let mut r461 = false;
    'g461: for x462 in rt::iter(&rt::g(n::G_STYLE_CUES))? {
    let v_cue = x462;
    if rt::contains(&v_clean, &v_cue)? { r461 = true; break 'g461; }
    }
r461 })) {
        v_names = V::list(vec![]);
    }
    v_ruled_now = self::_ruled_out(&[rt::str(&{ let o463 = rt::get(&v_understood, rt::k(K + 5 /* clean */))?; if rt::truthy(&o463) { o463 } else { rt::k(K + 1 /*  */).clone() } })])?;
    v_off_limits = V::list({ let mut l464: Vec<V> = Vec::new();
    for x465 in rt::iter(&self::_named(&[v_understood.clone()])?)? {
    let v_name = x465;
    if !(!rt::contains(&v_ruled_now, &v_name)? && (rt::contains(&v_without, &v_name)? || (!rt::is_none(&v_allowed) && !{ let mut r466 = false;
    'g466: for x467 in rt::iter(&rt::g(n::G_DISHES))? {
    let v_dish = x467;
    if (rt::contains(&rt::getattr(&v_dish, "uses")?, &v_name)? && rt::contains(&v_allowed, &rt::getattr(&v_dish, "diet")?)?) { r466 = true; break 'g466; }
    }
r466 }))) { continue; }
    l464.push(v_name.clone());
    }
l464 });
    v_names = V::list({ let mut l468: Vec<V> = Vec::new();
    for x469 in rt::iter(&v_names)? {
    let v_name = x469;
    if !!rt::contains(&v_off_limits, &v_name)? { continue; }
    l468.push(v_name.clone());
    }
l468 });
    if (rt::truthy(&v_off_limits) && !rt::truthy(&v_names)) {
        v_pick = rt::index(&self::_best(&[V::list(vec![]), v_allowed.clone(), v_without.clone(), v_minutes.clone(), v_memory.clone(), v_understood.clone()])?, &V::Int(0))?;
        let _ = self::_plan(&[v_memory.clone(), V::list(vec![]), v_allowed.clone(), v_without.clone(), v_minutes.clone(), V::list(vec![rt::getattr(&v_pick, "name")?])])?;
        v_reason = self::_diet_said(&[v_memory.clone(), V::None])?;
        v_lead = if rt::truthy(&v_reason) { { let mut s470 = String::new(); s470.push_str("Since you are "); rt::push_str(&mut s470, &v_reason); s470.push_str(", I'd leave that out"); V::from(s470) } } else { rt::k(K + 93 /* I'd leave that out */).clone() };
        return Ok({ let mut s471 = String::new(); rt::push_str(&mut s471, &v_lead); s471.push_str(" and do "); rt::push_str(&mut s471, &rt::getattr(&v_pick, "said")?); s471.push_str(" ("); rt::push_str(&mut s471, &rt::getattr(&v_pick, "minutes")?); s471.push_str(" minutes): "); rt::push_str(&mut s471, &rt::getattr(&v_pick, "how")?); s471.push_str("."); V::from(s471) });
    }
    v_ranked = self::_best(&[v_names.clone(), v_allowed.clone(), v_without.clone(), v_minutes.clone(), v_memory.clone(), v_understood.clone()])?;
    v_offered = rt::b(B::list, &[{ let o472 = rt::get(&v_plan, rt::k(K + 24 /* offered */))?; if rt::truthy(&o472) { o472 } else { rt::k(K + 12).clone() } }], &[])?;
    v_fresh = V::list({ let mut l473: Vec<V> = Vec::new();
    for x474 in rt::iter(&v_ranked)? {
    let v_dish = x474;
    if !!rt::contains(&v_offered, &rt::getattr(&v_dish, "name")?)? { continue; }
    l473.push(v_dish.clone());
    }
l473 });
    if (!rt::truthy(&v_fresh) && rt::truthy(&v_names) && !rt::is_none(&v_minutes)) {
        v_best = rt::index(&v_ranked, &V::Int(0))?;
        let _ = self::_plan(&[v_memory.clone(), v_names.clone(), v_allowed.clone(), v_without.clone(), v_minutes.clone(), V::list(vec![rt::getattr(&v_best, "name")?])])?;
        return Ok({ let mut s475 = String::new(); rt::push_str(&mut s475, &rt::method(&rt::getattr(&v_best, "said")?, "capitalize", &[], &[])?); s475.push_str(" is the quickest I know with "); rt::push_str(&mut s475, &self::_prose(&[v_names.clone()])?); s475.push_str(", at "); rt::push_str(&mut s475, &rt::getattr(&v_best, "minutes")?); s475.push_str(" minutes; that is every dish I have for them."); V::from(s475) });
    }
    v_ranked = { let o476 = v_fresh.clone(); if rt::truthy(&o476) { o476 } else { v_ranked.clone() } };
    if (rt::truthy(&v_impress) && !rt::truthy(&v_names)) {
        v_slower = V::list({ let mut l477: Vec<V> = Vec::new();
        for x478 in rt::iter(&v_ranked)? {
        let v_dish = x478;
        if !rt::ge(&rt::getattr(&v_dish, "minutes")?, &V::Int(30))? { continue; }
        l477.push(v_dish.clone());
        }
l477 });
        v_ranked = { let o479 = v_slower.clone(); if rt::truthy(&o479) { o479 } else { v_ranked.clone() } };
        v_shown = V::list({ let mut l480: Vec<V> = Vec::new();
        for x481 in rt::iter(&v_ranked)? {
        let v_dish = x481;
        if !rt::contains(&rt::g(n::G_SHOW_OFF), &rt::getattr(&v_dish, "name")?)? { continue; }
        l480.push(v_dish.clone());
        }
l480 });
        v_ranked = { let o482 = v_shown.clone(); if rt::truthy(&o482) { o482 } else { v_ranked.clone() } };
    }
    v_first = rt::index(&v_ranked, &V::Int(0))?;
    if (rt::truthy(&v_names) && !rt::is_none(&v_minutes) && (!rt::meets(&rt::b(B::set, &[rt::getattr(&v_first, "uses")?], &[])?, &rt::b(B::set, &[v_names.clone()], &[])?)? || rt::gt(&rt::getattr(&v_first, "minutes")?, &rt::add(&v_minutes, &rt::g(n::G_GRACE))?)?)) {
        v_stick = self::_stick(&[v_memory.clone(), v_names.clone(), v_allowed.clone(), v_without.clone()])?;
        if !rt::is_none(&v_stick) {
            v_how = rt::add(&rt::method(&rt::index(&rt::getattr(&v_stick, "how")?, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&rt::getattr(&v_stick, "how")?, &V::Int(1), &V::None, &V::None)?)?;
            v_when = rt::method(&self::_variant(&[self::_times(&[rt::getattr(&v_stick, "how")?])?, v_understood.clone(), v_memory.clone()])?, "format", &[], &[("n", rt::getattr(&v_stick, "minutes")?)])?;
            let _ = self::_plan(&[v_memory.clone(), v_names.clone(), v_allowed.clone(), v_without.clone(), v_minutes.clone(), V::list(vec![rt::getattr(&v_stick, "name")?])])?;
            return Ok({ let mut s483 = String::new(); rt::push_str(&mut s483, &rt::method(&rt::getattr(&v_stick, "said")?, "capitalize", &[], &[])?); s483.push_str(" is still the quickest I know with "); rt::push_str(&mut s483, &self::_prose(&[v_names.clone()])?); s483.push_str(": "); rt::push_str(&mut s483, &rt::getattr(&v_stick, "how")?); s483.push_str(". "); rt::push_str(&mut s483, &v_when); V::from(s483) });
        }
    }
    v_second = if rt::gt(&V::int(rt::len(&v_ranked)?), &V::Int(1))? { rt::index(&v_ranked, &V::Int(1))? } else { V::None };
    if (!rt::truthy(&v_names) && !rt::truthy(&v_without) && rt::is_none(&v_allowed) && rt::is_none(&v_minutes) && !rt::truthy(&v_impress)) {
        v_picks = self::_spread(&[v_ranked.clone()])?;
        if rt::ge(&V::int(rt::len(&v_picks)?), &V::Int(2))? {
            v_names_offered = V::list({ let mut l484: Vec<V> = Vec::new();
            for x485 in rt::iter(&v_picks)? {
            let v_item = x485;
            l484.push(rt::getattr(&v_item, "name")?);
            }
l484 });
            let _ = self::_plan(&[v_memory.clone(), v_names.clone(), v_allowed.clone(), v_without.clone(), v_minutes.clone(), v_names_offered.clone()])?;
            v_said = rt::join(rt::k(K + 61 /* ,  */), { let mut l486: Vec<V> = Vec::new();
            for x487 in rt::iter(&rt::slice(&v_picks, &V::None, &V::Int(-1), &V::None)?)? {
            let v_item = x487;
            l486.push({ let mut s488 = String::new(); rt::push_str(&mut s488, &rt::getattr(&v_item, "said")?); s488.push_str(" in "); rt::push_str(&mut s488, &rt::getattr(&v_item, "minutes")?); V::from(s488) });
            }
l486 })?;
            v_last = rt::index(&v_picks, &V::Int(-1))?;
            v_said_words = rt::method(rt::k(K + 0 /*   */), "join", &[{ let o489 = rt::get(&v_understood, rt::k(K + 13 /* words */))?; if rt::truthy(&o489) { o489 } else { V::list(vec![]) } }], &[])?;
            v_thrifty = V::Bool({ let mut r490 = false;
            'g490: for x491 in rt::iter(&rt::g(n::G_CHEAP_ASK))? {
            let v_cue = x491;
            if rt::contains(&self::_said_about(&[v_memory.clone(), v_said_words.clone()])?, &v_cue)? { r490 = true; break 'g490; }
            }
r490 });
            v_eaters = self::_for_a_table(&[v_memory.clone(), v_understood.clone()])?;
            if (rt::truthy(&v_thrifty) && { let c492_0 = V::Int(2); let c492_1 = v_eaters.clone(); rt::le(&c492_0, &c492_1)? && { let c492_2 = V::Int(12); rt::le(&c492_1, &c492_2)? } }) {
                v_opener = { let mut s493 = String::new(); s493.push_str("Cheap, and enough for "); rt::push_str(&mut s493, &self::_count_word(&[v_eaters.clone()])?); s493.push_str(":"); V::from(s493) };
            } else {
                if rt::truthy(&v_thrifty) {
                    v_opener = rt::k(K + 94 /* Cheap: */).clone();
                } else {
                    v_opener = rt::k(K + 95 /* Quick: */).clone();
                }
            }
            if (rt::eq_str(&crate::compose::fit::wanted(&[v_memory.clone()])?, "pick") && !rt::truthy(&v_thrifty)) {
                let p494_0 = rt::index(&v_picks, &V::Int(0))?;
                let p494_1 = rt::slice(&v_picks, &V::Int(1), &V::None, &V::None)?;
                v_one = p494_0;
                v_rest = p494_1;
                v_others = rt::join(rt::k(K + 1 /*  */), { let mut l495: Vec<V> = Vec::new();
                for x496 in rt::iter(&v_rest)? {
                let v_item = x496;
                l495.push({ let mut s497 = String::new(); s497.push_str(", or "); rt::push_str(&mut s497, &rt::getattr(&v_item, "said")?); s497.push_str(" in "); rt::push_str(&mut s497, &rt::getattr(&v_item, "minutes")?); V::from(s497) });
                }
l495 })?;
                return Ok({ let mut s498 = String::new(); s498.push_str("Here's my pick: "); rt::push_str(&mut s498, &rt::getattr(&v_one, "said")?); s498.push_str(" in "); rt::push_str(&mut s498, &rt::getattr(&v_one, "minutes")?); s498.push_str(" minutes"); rt::push_str(&mut s498, &v_others); s498.push_str(". Tell me what is in the fridge and I will narrow it down."); V::from(s498) });
            }
            return Ok({ let mut s499 = String::new(); rt::push_str(&mut s499, &v_opener); s499.push_str(" "); rt::push_str(&mut s499, &v_said); s499.push_str(", or "); rt::push_str(&mut s499, &rt::getattr(&v_last, "said")?); s499.push_str(" if you have "); rt::push_str(&mut s499, &rt::getattr(&v_last, "minutes")?); s499.push_str(" minutes. Tell me what is in the fridge and I will pick properly."); V::from(s499) });
        }
    }
    if (!rt::truthy(&v_names) && !rt::is_none(&v_second)) {
        let _ = self::_plan(&[v_memory.clone(), v_names.clone(), v_allowed.clone(), v_without.clone(), v_minutes.clone(), V::list(vec![rt::getattr(&v_first, "name")?, rt::getattr(&v_second, "name")?])])?;
        if rt::lt(&rt::getattr(&v_second, "minutes")?, &rt::sub(&rt::getattr(&v_first, "minutes")?, &rt::g(n::G_GRACE))?)? {
            v_tail = { let mut s500 = String::new(); s500.push_str("If you want something quicker, "); rt::push_str(&mut s500, &rt::getattr(&v_second, "said")?); s500.push_str(" takes "); rt::push_str(&mut s500, &rt::getattr(&v_second, "minutes")?); s500.push_str(" minutes."); V::from(s500) };
        } else {
            if rt::le(&rt::b(B::abs, &[rt::sub(&rt::getattr(&v_second, "minutes")?, &rt::getattr(&v_first, "minutes")?)?], &[])?, &rt::g(n::G_GRACE))? {
                v_tail = { let mut s501 = String::new(); s501.push_str("Something else that works is "); rt::push_str(&mut s501, &rt::getattr(&v_second, "said")?); s501.push_str("."); V::from(s501) };
            } else {
                v_tail = { let mut s502 = String::new(); s502.push_str("Something else that works is "); rt::push_str(&mut s502, &rt::getattr(&v_second, "said")?); s502.push_str(", at "); rt::push_str(&mut s502, &rt::getattr(&v_second, "minutes")?); s502.push_str(" minutes."); V::from(s502) };
            }
        }
        return Ok(rt::add(&{ let mut s503 = String::new(); s503.push_str("I'd do "); rt::push_str(&mut s503, &rt::getattr(&v_first, "said")?); s503.push_str(" ("); rt::push_str(&mut s503, &rt::getattr(&v_first, "minutes")?); s503.push_str(" minutes): "); rt::push_str(&mut s503, &rt::getattr(&v_first, "how")?); s503.push_str(". "); V::from(s503) }, &v_tail)?);
    }
    v_reply = self::_describe(&[v_first.clone(), v_understood.clone(), v_memory.clone(), v_without.clone()])?;
    v_shared = if !rt::is_none(&v_second) { V::int(rt::len(&rt::bit_and(&rt::b(B::set, &[rt::getattr(&v_second, "uses")?], &[])?, &rt::b(B::set, &[v_names.clone()], &[])?)?)?) } else { V::Int(0) };
    if (!rt::is_none(&v_second) && rt::truthy(&v_names) && rt::ge(&v_shared, &rt::b(B::min, &[V::Int(2), V::int(rt::len(&v_names)?)], &[])?)? && rt::le(&rt::getattr(&v_second, "minutes")?, &rt::b(B::max, &[V::Int(25), rt::add(&rt::getattr(&v_first, "minutes")?, &V::Int(10))?], &[])?)?) {
        v_options = rt::g(n::G_FOLLOW_ON);
        if (rt::contains(&v_without, rt::k(K + 34 /* cheese */))? && !rt::contains(&rt::getattr(&v_second, "uses")?, rt::k(K + 34 /* cheese */))?) {
            v_options = rt::add(&rt::g(n::G_FOLLOW_ON), &V::tuple(vec![rt::g(n::G_FOLLOW_ON_NO_CHEESE)]))?;
        }
        if rt::le(&rt::b(B::abs, &[rt::sub(&rt::getattr(&v_second, "minutes")?, &rt::getattr(&v_first, "minutes")?)?], &[])?, &rt::g(n::G_GRACE))? {
            v_alt = self::_variant(&[rt::k(K + 96).clone(), v_understood.clone(), v_memory.clone()])?;
            v_alt = rt::method(&v_alt, "format", &[], &[("alt", rt::getattr(&v_second, "said")?)])?;
        } else {
            v_alt = rt::method(&self::_variant(&[v_options.clone(), v_understood.clone(), v_memory.clone()])?, "format", &[], &[("alt", rt::getattr(&v_second, "said")?), ("n", rt::getattr(&v_second, "minutes")?)])?;
        }
        v_reply = self::_fresh(&[{ let mut s504 = String::new(); rt::push_str(&mut s504, &v_reply); s504.push_str(" "); rt::push_str(&mut s504, &v_alt); V::from(s504) }, v_first.clone(), v_memory.clone()])?;
    }
    let _ = self::_plan(&[v_memory.clone(), v_names.clone(), v_allowed.clone(), v_without.clone(), v_minutes.clone(), rt::add(&V::list(vec![rt::getattr(&v_first, "name")?]), &if rt::truthy(&v_second) { V::list(vec![rt::getattr(&v_second, "name")?]) } else { V::list(vec![]) })?])?;
    return Ok(self::_fresh(&[v_reply.clone(), v_first.clone(), v_memory.clone()])?);
}
static SIG_suggest: rt::Sig = rt::Sig { name: "suggest", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// What to order at the counter the line names: the most specific name wins.
pub fn _takeout_pick(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_best = V::Undef;
    let mut v_longest = V::Undef;
    let mut v_names = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_name = V::Undef;
    v_clean = rt::lower(&rt::str(&{ let o505 = rt::get(&{ let o507 = v_understood.clone(); if rt::truthy(&o507) { o507 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o505) { o505 } else { rt::k(K + 1 /*  */).clone() } }))?;
    let p508_0 = V::None;
    let p508_1 = V::Int(-1);
    v_best = p508_0;
    v_longest = p508_1;
    'l510: for x509 in rt::iter(&rt::g(n::G_TAKEOUT_PICKS))? {
        let w511 = x509;
        let u511 = rt::unpack(&w511, 2)?;
        v_names = u511[0].clone();
        v_reply = u511[1].clone();
        'l513: for x512 in rt::iter(&v_names)? {
            v_name = x512;
            if (rt::gt(&V::int(rt::len(&v_name)?), &v_longest)? && rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 88 /* \\b */), &rt::b(B::re_escape, &[v_name.clone()], &[])?)?, rt::k(K + 88 /* \\b */))?, v_clean.clone()], &[])?)) {
                let p514_0 = v_reply.clone();
                let p514_1 = V::int(rt::len(&v_name)?);
                v_best = p514_0;
                v_longest = p514_1;
            }
        }
    }
    return Ok(v_best.clone());
}
static SIG__takeout_pick: rt::Sig = rt::Sig { name: "_takeout_pick", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Which rows of the table above the line names, by row: "bakery" and "baker" are one row.
pub fn _counters_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_rows = V::Undef;
    let mut v_index = V::Undef;
    let mut v_names = V::Undef;
    let mut v__ = V::Undef;
    let mut v_name = V::Undef;
    v_rows = rt::b(B::set, &[], &[])?;
    'l516: for x515 in rt::iter(&rt::b(B::enumerate, &[rt::g(n::G_TAKEOUT_PICKS)], &[])?)? {
        let w517 = x515;
        let u517 = rt::unpack(&w517, 2)?;
        v_index = u517[0].clone();
        let w518 = u517[1].clone();
        let u518 = rt::unpack(&w518, 2)?;
        v_names = u518[0].clone();
        v__ = u518[1].clone();
        'l520: for x519 in rt::iter(&v_names)? {
            v_name = x519;
            if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 88 /* \\b */), &rt::b(B::re_escape, &[v_name.clone()], &[])?)?, rt::k(K + 88 /* \\b */))?, v_clean.clone()], &[])?) {
                let _ = rt::method(&v_rows, "add", &[v_index.clone()], &[])?;
                break 'l520;
            }
        }
    }
    return Ok(v_rows.clone());
}
static SIG__counters_named: rt::Sig = rt::Sig { name: "_counters_named", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks what to order at one counter named in it.
pub fn _one_counter(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_clean = V::Undef;
    let mut v_shape = V::Undef;
    v_clean = rt::lower(&rt::str(&{ let o521 = rt::get(&{ let o523 = v_understood.clone(); if rt::truthy(&o523) { o523 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* clean */))?; if rt::truthy(&o521) { o521 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if rt::truthy(&rt::b(B::re_match, &[rt::k(K + 97 /* ^(?:is|are|was|were)\\b */).clone(), v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_shape = rt::method(&rt::g(n::G_DEFINITION_SHAPE), "search", &[v_clean.clone()], &[])?;
    if (rt::truthy(&v_shape) && !rt::contains(&rt::g(n::G_ASKING_WORDS), &rt::method(&v_shape, "group", &[V::Int(1)], &[])?)?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::le(&V::int(rt::len(&self::_counters_named(&[v_clean.clone()])?)?), &V::Int(1))?));
}
static SIG__one_counter: rt::Sig = rt::Sig { name: "_one_counter", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// A mark on something and a row that got heated are both not food in the kitchen.
///
/// "i got egg on my shirt" is not an ingredient (the guard below), and "things got heated at
/// dinner" is an argument, not a dinner: it was answered "Quick: tuna pasta in 15".
pub fn _not_a_mark_and_not_a_row(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok({ let o524 = crate::knowledge::cleaning::not_a_mark_on_a_thing(&[v_understood.clone()])?; if !rt::truthy(&o524) { o524 } else { crate::knowledge::lookup::not_the_heat_of_an_argument(&[v_understood.clone()])? } });
}
static SIG__not_a_mark_and_not_a_row: rt::Sig = rt::Sig { name: "_not_a_mark_and_not_a_row", params: &["understood"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_not_a_mark_on_a_thing, rt::import_from(crate::knowledge::cleaning::ID, "not_a_mark_on_a_thing")?);
    rt::gset(n::G__not_an_argument, rt::import_from(crate::knowledge::lookup::ID, "not_the_heat_of_an_argument")?);
    rt::gset(n::G_KIDS_IDEA, rt::import_from(crate::knowledge::dishes::ID, "KIDS_IDEA")?);
    rt::gset(n::G_a_dish_is_already_the_plan, rt::import_from(crate::knowledge::dishes::ID, "a_dish_is_already_the_plan")?);
    rt::gset(n::G_BRING_NOT_FOOD, rt::import_from(crate::knowledge::occasions::ID, "BRING_NOT_FOOD")?);
    rt::gset(n::G_fit, rt::import_from(crate::compose::ID, "fit")?);
    rt::gset(n::G_line_as_read, rt::import_from(crate::understanding::ID, "line_as_read")?);
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_says_it_has_gone_off, rt::import_from(crate::knowledge::lookup::ID, "says_it_has_gone_off")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 98).clone());
    rt::gset(n::G_SAID_AS, rt::k(K + 99).clone());
    rt::gset(n::G_Dish, V::Class(&CLASS_Dish));
    rt::gset(n::G_FAVOURITES, rt::k(K + 100).clone());
    rt::gset(n::G_SHOW_OFF, rt::k(K + 101).clone());
    rt::gset(n::G_DISHES, V::tuple({ let mut i525: Vec<V> = Vec::new();
i525.push(rt::call(&rt::g_checked(n::G_Dish, "Dish")?, &[rt::k(K + 102 /* a frittata */).clone(), rt::k(K + 103).clone(), V::Int(20), rt::k(K + 44 /* vegetarian */).clone(), rt::k(K + 104).clone()], &[])?);
i525.push(rt::call(&rt::g_checked(n::G_Dish, "Dish")?, &[rt::k(K + 105 /* shakshuka */).clone(), rt::k(K + 106).clone(), V::Int(25), rt::k(K + 44 /* vegetarian */).clone(), rt::k(K + 107).clone()], &[])?);
i525.push(rt::call(&rt::g_checked(n::G_Dish, "Dish")?, &[rt::k(K + 108 /* egg fried rice */).clone(), rt::k(K + 109).clone(), V::Int(15), rt::k(K + 44 /* vegetarian */).clone(), rt::k(K + 110).clone()], &[])?);
i525.push(rt::call(&rt::g_checked(n::G_Dish, "Dish")?, &[rt::k(K + 111 /* an omelette */).clone(), rt::k(K + 112).clone(), V::Int(10), rt::k(K + 44 /* vegetarian */).clone(), rt::k(K + 113).clone()], &[])?);
i525.push(rt::call(&rt::g_checked(n::G_Dish, "Dish")?, &[rt::k(K + 114 /* a Spanish tortilla */).clone(), rt::k(K + 115).clone(), V::Int(30), rt::k(K + 44 /* vegetarian */).clone(), rt::k(K + 116).clone()], &[])?);
i525.push(rt::call(&rt::g_checked(n::G_Dish, "Dish")?, &[rt::k(K + 117 /* carbonara */).clone(), rt::k(K + 118).clone(), V::Int(20), rt::k(K + 21 /* meat */).clone(), rt::k(K + 119).clone()], &[])?);
i525.push(rt::call(&rt::g_checked(n::G_Dish, "Dish")?, &[rt::k(K + 120 /* tomato pasta */).clone(), rt::k(K + 121).clone(), V::Int(20), rt::k(K + 27 /* vegan */).clone(), rt::k(K + 122).clone()], &[])?);
i525.push(rt::call(&rt::g_checked(n::G_Dish, "Dish")?, &[rt::k(K + 123 /* tuna pasta */).clone(), rt::k(K + 124).clone(), V::Int(15), rt::k(K + 11 /* fish */).clone(), rt::k(K + 125).clone()], &[])?);
i525.push(rt::call(&rt::g_checked(n::G_Dish, "Dish")?, &[rt::k(K + 126 /* pesto pasta */).clone(), rt::k(K + 127).clone(), V::Int(12), rt::k(K + 44 /* vegetarian */).clone(), rt::k(K + 128).clone()], &[])?);
i525.push(rt::call(&rt::g_checked(n::G_Dish, "Dish")?, &[rt::k(K + 129 /* macaroni cheese */).clone(), rt::k(K + 130).clone(), V::Int(25), rt::k(K + 44 /* vegetarian */).clone(), rt::k(K + 131).clone()], &[])?);
i525.push(rt::call(&rt::g_checked(n::G_Dish, "Dish")?, &[rt::k(K + 132 /* courgette pasta */).clone(), rt::k(K + 133).clone(), V::Int(20), rt::k(K + 27 /* vegan */).clone(), rt::k(K + 134).clone()], &[])?);
i525.push(rt::call(&rt::g_checked(n::G_Dish, "Dish")?, &[rt::k(K + 135 /* broccoli pasta */).clone(), rt::k(K + 136).clone(), V::Int(20), rt::k(K + 44 /* vegetarian */).clone(), rt::k(K + 137).clone()], &[])?);
i525.push(rt::call(&rt::g_checked(n::G_Dish, "Dish")?, &[rt::k(K + 138 /* mushroom risotto */).clone(), rt::k(K + 139).clone(), V::Int(30), rt::k(K + 44 /* vegetarian */).clone(), rt::k(K + 140).clone()], &[])?);
i525.push(rt::call(&rt::g_checked(n::G_Dish, "Dish")?, &[rt::k(K + 141 /* mushrooms on toast */).clone(), rt::k(K + 142).clone(), V::Int(15), rt::k(K + 44 /* vegetarian */).clone(), rt::k(K + 143).clone()], &[])?);
i525.push(rt::call(&rt::g_checked(n::G_Dish, "Dish")?, &[rt::k(K + 144 /* chickpea curry */).clone(), rt::k(K + 145).clone(), V::Int(25), rt::k(K + 27 /* vegan */).clone(), rt::k(K + 146).clone()], &[])?);
i525.push(rt::call(&rt::g_checked(n::G_Dish, "Dish")?, &[rt::k(K + 147 /* dhal */).clone(), rt::k(K + 148).clone(), V::Int(30), rt::k(K + 27 /* vegan */).clone(), rt::k(K + 149).clone()], &[])?);
i525.push(rt::call(&rt::g_checked(n::G_Dish, "Dish")?, &[rt::k(K + 150 /* a bean stew */).clone(), rt::k(K + 151).clone(), V::Int(25), rt::k(K + 27 /* vegan */).clone(), rt::k(K + 152).clone()], &[])?);
i525.push(rt::call(&rt::g_checked(n::G_Dish, "Dish")?, &[rt::k(K + 153 /* chilli */).clone(), rt::k(K + 154).clone(), V::Int(40), rt::k(K + 21 /* meat */).clone(), rt::k(K + 155).clone()], &[])?);
i525.push(rt::call(&rt::g_checked(n::G_Dish, "Dish")?, &[rt::k(K + 156 /* a veggie chilli */).clone(), rt::k(K + 157).clone(), V::Int(25), rt::k(K + 27 /* vegan */).clone(), rt::k(K + 158).clone()], &[])?);
i525.push(rt::call(&rt::g_checked(n::G_Dish, "Dish")?, &[rt::k(K + 159 /* a sausage traybake */).clone(), rt::k(K + 160).clone(), V::Int(45), rt::k(K + 21 /* meat */).clone(), rt::k(K + 161).clone()], &[])?);
i525.push(rt::call(&rt::g_checked(n::G_Dish, "Dish")?, &[rt::k(K + 162 /* a chicken traybake */).clone(), rt::k(K + 163).clone(), V::Int(40), rt::k(K + 21 /* meat */).clone(), rt::k(K + 164).clone()], &[])?);
i525.push(rt::call(&rt::g_checked(n::G_Dish, "Dish")?, &[rt::k(K + 165 /* a chicken stir-fry */).clone(), rt::k(K + 166).clone(), V::Int(20), rt::k(K + 21 /* meat */).clone(), rt::k(K + 167).clone()], &[])?);
i525.push(rt::call(&rt::g_checked(n::G_Dish, "Dish")?, &[rt::k(K + 168 /* chicken curry */).clone(), rt::k(K + 169).clone(), V::Int(35), rt::k(K + 21 /* meat */).clone(), rt::k(K + 170).clone()], &[])?);
i525.push(rt::call(&rt::g_checked(n::G_Dish, "Dish")?, &[rt::k(K + 171 /* a salmon traybake */).clone(), rt::k(K + 172).clone(), V::Int(30), rt::k(K + 11 /* fish */).clone(), rt::k(K + 173).clone()], &[])?);
i525.push(rt::call(&rt::g_checked(n::G_Dish, "Dish")?, &[rt::k(K + 174 /* a salmon rice bowl */).clone(), rt::k(K + 175).clone(), V::Int(25), rt::k(K + 11 /* fish */).clone(), rt::k(K + 176).clone()], &[])?);
i525.push(rt::call(&rt::g_checked(n::G_Dish, "Dish")?, &[rt::k(K + 177 /* a smoked haddock fish pie */).clone(), rt::k(K + 178).clone(), V::Int(40), rt::k(K + 11 /* fish */).clone(), rt::k(K + 179).clone()], &[])?);
i525.push(rt::call(&rt::g_checked(n::G_Dish, "Dish")?, &[rt::k(K + 180 /* a tuna salad */).clone(), rt::k(K + 181).clone(), V::Int(10), rt::k(K + 11 /* fish */).clone(), rt::k(K + 182).clone()], &[])?);
i525.push(rt::call(&rt::g_checked(n::G_Dish, "Dish")?, &[rt::k(K + 183 /* a chickpea salad */).clone(), rt::k(K + 184).clone(), V::Int(10), rt::k(K + 27 /* vegan */).clone(), rt::k(K + 185).clone()], &[])?);
i525.push(rt::call(&rt::g_checked(n::G_Dish, "Dish")?, &[rt::k(K + 186 /* a chicken salad */).clone(), rt::k(K + 187).clone(), V::Int(15), rt::k(K + 21 /* meat */).clone(), rt::k(K + 188).clone()], &[])?);
i525.push(rt::call(&rt::g_checked(n::G_Dish, "Dish")?, &[rt::k(K + 189 /* a prawn stir-fry */).clone(), rt::k(K + 190).clone(), V::Int(15), rt::k(K + 11 /* fish */).clone(), rt::k(K + 191).clone()], &[])?);
i525.push(rt::call(&rt::g_checked(n::G_Dish, "Dish")?, &[rt::k(K + 192 /* a tofu stir-fry */).clone(), rt::k(K + 193).clone(), V::Int(20), rt::k(K + 27 /* vegan */).clone(), rt::k(K + 194).clone()], &[])?);
i525.push(rt::call(&rt::g_checked(n::G_Dish, "Dish")?, &[rt::k(K + 195 /* a baked potato with beans */).clone(), rt::k(K + 196).clone(), V::Int(25), rt::k(K + 44 /* vegetarian */).clone(), rt::k(K + 197).clone()], &[])?);
i525.push(rt::call(&rt::g_checked(n::G_Dish, "Dish")?, &[rt::k(K + 198 /* a potato curry */).clone(), rt::k(K + 199).clone(), V::Int(30), rt::k(K + 27 /* vegan */).clone(), rt::k(K + 200).clone()], &[])?);
i525.push(rt::call(&rt::g_checked(n::G_Dish, "Dish")?, &[rt::k(K + 201 /* a bacon and egg hash */).clone(), rt::k(K + 202).clone(), V::Int(25), rt::k(K + 21 /* meat */).clone(), rt::k(K + 203).clone()], &[])?);
i525.push(rt::call(&rt::g_checked(n::G_Dish, "Dish")?, &[rt::k(K + 204 /* a cheese toastie */).clone(), rt::k(K + 205).clone(), V::Int(10), rt::k(K + 44 /* vegetarian */).clone(), rt::k(K + 206).clone()], &[])?);
i525.push(rt::call(&rt::g_checked(n::G_Dish, "Dish")?, &[rt::k(K + 207 /* beans on toast */).clone(), rt::k(K + 208).clone(), V::Int(8), rt::k(K + 27 /* vegan */).clone(), rt::k(K + 209).clone()], &[])?);
i525.push(rt::call(&rt::g_checked(n::G_Dish, "Dish")?, &[rt::k(K + 210 /* a quesadilla */).clone(), rt::k(K + 211).clone(), V::Int(10), rt::k(K + 44 /* vegetarian */).clone(), rt::k(K + 212).clone()], &[])?);
i525.push(rt::call(&rt::g_checked(n::G_Dish, "Dish")?, &[rt::k(K + 213 /* vegetable soup */).clone(), rt::k(K + 214).clone(), V::Int(30), rt::k(K + 27 /* vegan */).clone(), rt::k(K + 215).clone()], &[])?);
i525.push(rt::call(&rt::g_checked(n::G_Dish, "Dish")?, &[rt::k(K + 216 /* a leek and potato soup */).clone(), rt::k(K + 217).clone(), V::Int(30), rt::k(K + 44 /* vegetarian */).clone(), rt::k(K + 218).clone()], &[])?);
i525.push(rt::call(&rt::g_checked(n::G_Dish, "Dish")?, &[rt::k(K + 219 /* lentil soup */).clone(), rt::k(K + 220).clone(), V::Int(35), rt::k(K + 27 /* vegan */).clone(), rt::k(K + 221).clone()], &[])?);
i525.push(rt::call(&rt::g_checked(n::G_Dish, "Dish")?, &[rt::k(K + 222 /* pea and mint soup */).clone(), rt::k(K + 223).clone(), V::Int(15), rt::k(K + 27 /* vegan */).clone(), rt::k(K + 224).clone()], &[])?);
i525.push(rt::call(&rt::g_checked(n::G_Dish, "Dish")?, &[rt::k(K + 225 /* spinach and chickpea curry */).clone(), rt::k(K + 226).clone(), V::Int(25), rt::k(K + 27 /* vegan */).clone(), rt::k(K + 227).clone()], &[])?);
i525.push(rt::call(&rt::g_checked(n::G_Dish, "Dish")?, &[rt::k(K + 228 /* a halloumi traybake */).clone(), rt::k(K + 229).clone(), V::Int(35), rt::k(K + 44 /* vegetarian */).clone(), rt::k(K + 230).clone()], &[])?);
i525.push(rt::call(&rt::g_checked(n::G_Dish, "Dish")?, &[rt::k(K + 231 /* cabbage with bacon */).clone(), rt::k(K + 232).clone(), V::Int(20), rt::k(K + 21 /* meat */).clone(), rt::k(K + 233).clone()], &[])?);
i525.push(rt::call(&rt::g_checked(n::G_Dish, "Dish")?, &[rt::k(K + 234 /* spaghetti bolognese */).clone(), rt::k(K + 235).clone(), V::Int(30), rt::k(K + 21 /* meat */).clone(), rt::k(K + 236).clone()], &[])?);
i525.push(rt::call(&rt::g_checked(n::G_Dish, "Dish")?, &[rt::k(K + 237 /* a sausage and mash */).clone(), rt::k(K + 160).clone(), V::Int(30), rt::k(K + 21 /* meat */).clone(), rt::k(K + 238).clone()], &[])?);
i525.push(rt::call(&rt::g_checked(n::G_Dish, "Dish")?, &[rt::k(K + 239 /* a chicken and rice */).clone(), rt::k(K + 240).clone(), V::Int(30), rt::k(K + 21 /* meat */).clone(), rt::k(K + 241).clone()], &[])?);
i525.push(rt::call(&rt::g_checked(n::G_Dish, "Dish")?, &[rt::k(K + 242 /* roast veg pasta */).clone(), rt::k(K + 243).clone(), V::Int(30), rt::k(K + 27 /* vegan */).clone(), rt::k(K + 244).clone()], &[])?);
i525.push(rt::call(&rt::g_checked(n::G_Dish, "Dish")?, &[rt::k(K + 245 /* a bacon pasta */).clone(), rt::k(K + 246).clone(), V::Int(20), rt::k(K + 21 /* meat */).clone(), rt::k(K + 247).clone()], &[])?);
i525.push(rt::call(&rt::g_checked(n::G_Dish, "Dish")?, &[rt::k(K + 248 /* mince and cabbage */).clone(), rt::k(K + 249).clone(), V::Int(20), rt::k(K + 21 /* meat */).clone(), rt::k(K + 250).clone()], &[])?);
i525.push(rt::call(&rt::g_checked(n::G_Dish, "Dish")?, &[rt::k(K + 251 /* a cheesy potato hash */).clone(), rt::k(K + 252).clone(), V::Int(25), rt::k(K + 44 /* vegetarian */).clone(), rt::k(K + 253).clone()], &[])?);
i525.push(rt::call(&rt::g_checked(n::G_Dish, "Dish")?, &[rt::k(K + 254 /* a cod traybake */).clone(), rt::k(K + 255).clone(), V::Int(35), rt::k(K + 11 /* fish */).clone(), rt::k(K + 256).clone()], &[])?);
i525.push(rt::call(&rt::g_checked(n::G_Dish, "Dish")?, &[rt::k(K + 257 /* a turkey traybake */).clone(), rt::k(K + 258).clone(), V::Int(40), rt::k(K + 21 /* meat */).clone(), rt::k(K + 259).clone()], &[])?);
i525.push(rt::call(&rt::g_checked(n::G_Dish, "Dish")?, &[rt::k(K + 260 /* a sweet potato curry */).clone(), rt::k(K + 261).clone(), V::Int(30), rt::k(K + 27 /* vegan */).clone(), rt::k(K + 262).clone()], &[])?);
i525.push(rt::call(&rt::g_checked(n::G_Dish, "Dish")?, &[rt::k(K + 263 /* aubergine parmigiana */).clone(), rt::k(K + 264).clone(), V::Int(45), rt::k(K + 44 /* vegetarian */).clone(), rt::k(K + 265).clone()], &[])?);
i525.push(rt::call(&rt::g_checked(n::G_Dish, "Dish")?, &[rt::k(K + 266 /* a squash and chickpea traybake */).clone(), rt::k(K + 267).clone(), V::Int(35), rt::k(K + 27 /* vegan */).clone(), rt::k(K + 268).clone()], &[])?);
i525.push(rt::call(&rt::g_checked(n::G_Dish, "Dish")?, &[rt::k(K + 269 /* a ham and potato chowder */).clone(), rt::k(K + 270).clone(), V::Int(30), rt::k(K + 21 /* meat */).clone(), rt::k(K + 271).clone()], &[])?);
i525.push(rt::call(&rt::g_checked(n::G_Dish, "Dish")?, &[rt::k(K + 272 /* a baked feta pasta */).clone(), rt::k(K + 273).clone(), V::Int(25), rt::k(K + 44 /* vegetarian */).clone(), rt::k(K + 274).clone()], &[])?);
i525.push(rt::call(&rt::g_checked(n::G_Dish, "Dish")?, &[rt::k(K + 275 /* a fish foil bake */).clone(), rt::k(K + 276).clone(), V::Int(25), rt::k(K + 11 /* fish */).clone(), rt::k(K + 277).clone()], &[])?); i525 }));
    rt::gset(n::G_INGREDIENTS, rt::k(K + 278).clone());
    rt::gset(n::G_IN_A_DISH, rt::freeze({ let mut t526 = rt::Set::default();
    for x527 in rt::iter(&rt::g_checked(n::G_DISHES, "DISHES")?)? {
    let v__dish = x527;
    for x528 in rt::iter(&rt::getattr(&v__dish, "uses")?)? {
    let v_name = x528;
    let y526 = v_name.clone();
    rt::set_put(&mut t526, y526)?;
    }
    }
t526 }));
    rt::gset(n::G_FISH_INGREDIENTS, rt::b(B::frozenset, &[rt::k(K + 279).clone()], &[])?);
    rt::gset(n::G_WORD, rt::pattern(rt::k(K + 280 /* [a-z0-9]+(?:'[a-z]+)? */), &V::Int(0))?);
    rt::gset(n::G_DISH_STYLE, rt::k(K + 281).clone());
    rt::gset(n::G_STYLE_WANT, rt::k(K + 282).clone());
    rt::gset(n::G_STYLE_CUES, rt::k(K + 283).clone());
    rt::gset(n::G_CARRY_ASK, rt::k(K + 284).clone());
    rt::gset(n::G_CARRY_REPLIES, rt::k(K + 285).clone());
    rt::gset(n::G_CHEAP_ASK, rt::k(K + 286).clone());
    rt::gset(n::G_LIGHT_ASK, rt::k(K + 287).clone());
    rt::gset(n::G_LIGHT_SET, rt::k(K + 288).clone());
    rt::gset(n::G_SMALL_PEOPLE, rt::k(K + 289).clone());
    rt::gset(n::G_CHILD_AT_TABLE, rt::k(K + 290).clone());
    rt::gset(n::G_EVENT_WORDS, rt::k(K + 291).clone());
    rt::gset(n::G_BEFORE_EVENT, rt::k(K + 292).clone());
    rt::gset(n::G_MEAL_WORD, rt::k(K + 293).clone());
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_CHEAP_SET, rt::k(K + 294).clone());
    rt::gset(n::G_CHEAP, rt::b(B::set, &[rt::g_checked(n::G_CHEAP_SET, "CHEAP_SET")?], &[])?);
    rt::gset(n::G_cheap, rt::def(&SIG_cheap, vec![], self::cheap));
    rt::gset(n::G_FOOD_WORDS, V::tuple({ let mut l529: Vec<V> = Vec::new();
    for x530 in rt::iter(&rt::method(&rt::g_checked(n::G_INGREDIENTS, "INGREDIENTS")?, "values", &[], &[])?)? {
    let v_forms = x530;
    for x531 in rt::iter(&v_forms)? {
    let v_word = x531;
    l529.push(v_word.clone());
    }
    }
l529 }));
    let mut y532 = rt::g_checked(n::G_FOOD_WORDS, "FOOD_WORDS")?;
    let z532 = rt::k(K + 295).clone();
    rt::iadd(&mut y532, &z532)?;
    rt::gset(n::G_FOOD_WORDS, y532);
    let mut y533 = rt::g_checked(n::G_FOOD_WORDS, "FOOD_WORDS")?;
    let z533 = rt::add(&rt::b(B::tuple, &[rt::g_checked(n::G_DISH_STYLE, "DISH_STYLE")?], &[])?, &rt::b(B::tuple, &[rt::g_checked(n::G_STYLE_CUES, "STYLE_CUES")?], &[])?)?;
    rt::iadd(&mut y533, &z533)?;
    rt::gset(n::G_FOOD_WORDS, y533);
    rt::gset(n::G_NO_MEAT, rt::k(K + 296).clone());
    rt::gset(n::G_NO_CHEESE, rt::k(K + 297).clone());
    let mut y534 = rt::g_checked(n::G_FOOD_WORDS, "FOOD_WORDS")?;
    let z534 = rt::add(&rt::b(B::tuple, &[rt::g_checked(n::G_NO_MEAT, "NO_MEAT")?], &[])?, &rt::b(B::tuple, &[rt::g_checked(n::G_NO_CHEESE, "NO_CHEESE")?], &[])?)?;
    rt::iadd(&mut y534, &z534)?;
    rt::gset(n::G_FOOD_WORDS, y534);
    rt::gset(n::G_NO_CUE, rt::k(K + 298).clone());
    rt::gset(n::G_NO_GAP, rt::k(K + 299).clone());
    rt::gset(n::G_GAME_WORDS, rt::k(K + 300).clone());
    rt::gset(n::G_TECHNIQUE, rt::k(K + 301).clone());
    rt::gset(n::G_USE_UP_TECHNIQUE, rt::add(&V::tuple({ let mut l535: Vec<V> = Vec::new();
    for x536 in rt::iter(&rt::g_checked(n::G_TECHNIQUE, "TECHNIQUE")?)? {
    let v_word = x536;
    if !!rt::eq_str(&v_word, "how") { continue; }
    l535.push(v_word.clone());
    }
l535 }), rt::k(K + 303))?);
    rt::gset(n::G_USE_UP, rt::k(K + 304).clone());
    rt::gset(n::G_UP_GREENS, rt::k(K + 305).clone());
    rt::gset(n::G_UP_ALLIUMS, rt::k(K + 306).clone());
    rt::gset(n::G_UP_ROOTS, rt::k(K + 307).clone());
    rt::gset(n::G_UP_SOFT, rt::k(K + 308).clone());
    rt::gset(n::G_UP_GRAINS, rt::k(K + 309).clone());
    rt::gset(n::G_UP_FRUIT, rt::k(K + 310).clone());
    rt::gset(n::G_UP_MEAT, rt::k(K + 311).clone());
    rt::gset(n::G_UP_FISH, rt::k(K + 312).clone());
    rt::gset(n::G_UP_CLASSES, V::tuple(vec![V::tuple(vec![rt::g_checked(n::G_UP_GREENS, "UP_GREENS")?, rt::k(K + 313).clone()]), V::tuple(vec![rt::g_checked(n::G_UP_ALLIUMS, "UP_ALLIUMS")?, rt::k(K + 314).clone()]), V::tuple(vec![rt::g_checked(n::G_UP_ROOTS, "UP_ROOTS")?, rt::k(K + 315).clone()]), V::tuple(vec![rt::g_checked(n::G_UP_SOFT, "UP_SOFT")?, rt::k(K + 316).clone()]), V::tuple(vec![rt::g_checked(n::G_UP_GRAINS, "UP_GRAINS")?, rt::k(K + 317).clone()]), V::tuple(vec![rt::g_checked(n::G_UP_FRUIT, "UP_FRUIT")?, rt::k(K + 318).clone()]), V::tuple(vec![rt::g_checked(n::G_UP_MEAT, "UP_MEAT")?, rt::k(K + 319).clone()]), V::tuple(vec![rt::g_checked(n::G_UP_FISH, "UP_FISH")?, rt::k(K + 320).clone()])]));
    rt::gset(n::G_UP_FOODS, rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_UP_GREENS, "UP_GREENS")?, &rt::g_checked(n::G_UP_ALLIUMS, "UP_ALLIUMS")?)?, &rt::g_checked(n::G_UP_ROOTS, "UP_ROOTS")?)?, &rt::g_checked(n::G_UP_SOFT, "UP_SOFT")?)?, &rt::g_checked(n::G_UP_GRAINS, "UP_GRAINS")?)?, &rt::g_checked(n::G_UP_FRUIT, "UP_FRUIT")?)?, &rt::g_checked(n::G_UP_MEAT, "UP_MEAT")?)?, &rt::g_checked(n::G_UP_FISH, "UP_FISH")?)?);
    rt::gset(n::G__UP_FOOD_SET, rt::b(B::frozenset, &[rt::g_checked(n::G_UP_FOODS, "UP_FOODS")?], &[])?);
    rt::gset(n::G_USE_DISH_WORDS, rt::k(K + 321).clone());
    rt::gset(n::G__up_food, rt::def(&SIG__up_food, vec![], self::_up_food));
    rt::gset(n::G_idea_is_a_dish, rt::def(&SIG_idea_is_a_dish, vec![], self::idea_is_a_dish));
    rt::gset(n::G_named_food, rt::def(&SIG_named_food, vec![V::Undef, V::None], self::named_food));
    rt::gset(n::G_use_it_up, rt::def(&SIG_use_it_up, vec![], self::use_it_up));
    rt::gset(n::G_QUICK, rt::k(K + 322).clone());
    rt::gset(n::G_BEDTIME, rt::k(K + 323).clone());
    rt::gset(n::G_HUNGRY, rt::k(K + 324).clone());
    rt::gset(n::G_IMPRESS, rt::k(K + 325).clone());
    rt::gset(n::G_IMPRESS_ASK, rt::k(K + 326).clone());
    rt::gset(n::G_IMPRESS_FOR, rt::k(K + 327).clone());
    rt::gset(n::G_IMPRESS_WORTH, rt::k(K + 328).clone());
    rt::gset(n::G_NOT_A_MEAL, rt::k(K + 329).clone());
    rt::gset(n::G_ANOTHER_MEAL, rt::k(K + 330).clone());
    rt::gset(n::G_NOT_FOR_ME, rt::k(K + 331).clone());
    rt::gset(n::G_HEALTH, rt::k(K + 332).clone());
    rt::gset(n::G_NO_DAIRY, rt::k(K + 333).clone());
    rt::gset(n::G_UNWELL, rt::k(K + 334).clone());
    rt::gset(n::G_SICK_OF, rt::k(K + 335).clone());
    rt::gset(n::G_CONDITION, rt::k(K + 336).clone());
    rt::gset(n::G_EMPTY, rt::k(K + 337).clone());
    rt::gset(n::G_NOT_AN_IDEA, rt::k(K + 338).clone());
    rt::gset(n::G_HOW_TO, rt::k(K + 339).clone());
    rt::gset(n::G_SOUP_NAMED, rt::k(K + 340).clone());
    rt::gset(n::G_OWN_MEAL, rt::k(K + 341).clone());
    rt::gset(n::G_OTHER_PEOPLE, rt::k(K + 342).clone());
    rt::gset(n::G_BROKEN, rt::k(K + 343).clone());
    rt::gset(n::G_WHAT_GOES, rt::k(K + 344).clone());
    rt::gset(n::G_NOT_MY_KITCHEN, rt::k(K + 345).clone());
    rt::gset(n::G_MEASURING, rt::k(K + 346).clone());
    rt::gset(n::G_SLEEP, rt::k(K + 347).clone());
    rt::gset(n::G_DRINK, rt::add(rt::k(K + 348), &rt::g_checked(n::G_SLEEP, "SLEEP")?)?);
    rt::gset(n::G_AILING_PLANT, rt::k(K + 349).clone());
    rt::gset(n::G_NOT_A_DISH, rt::add(&rt::g_checked(n::G_NOT_A_MEAL, "NOT_A_MEAL")?, rt::k(K + 350))?);
    rt::gset(n::G_REPAIR, rt::k(K + 351).clone());
    rt::gset(n::G_MONEY_MATTERS, rt::k(K + 352).clone());
    rt::gset(n::G_SAYING, rt::k(K + 353).clone());
    rt::gset(n::G_NOT_MINE, rt::b(B::tuple, &[rt::b(B::dict_fromkeys, &[rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_NOT_A_DISH, "NOT_A_DISH")?, &rt::g_checked(n::G_NOT_AN_IDEA, "NOT_AN_IDEA")?)?, &rt::g_checked(n::G_OWN_MEAL, "OWN_MEAL")?)?, &rt::g_checked(n::G_OTHER_PEOPLE, "OTHER_PEOPLE")?)?, &rt::g_checked(n::G_HOW_TO, "HOW_TO")?)?, &rt::g_checked(n::G_WHAT_GOES, "WHAT_GOES")?)?, &rt::g_checked(n::G_BROKEN, "BROKEN")?)?, &rt::g_checked(n::G_HEALTH, "HEALTH")?)?, &rt::g_checked(n::G_EMPTY, "EMPTY")?)?, &rt::g_checked(n::G_MEASURING, "MEASURING")?)?, &rt::g_checked(n::G_REPAIR, "REPAIR")?)?, &rt::g_checked(n::G_UNWELL, "UNWELL")?)?, &rt::g_checked(n::G_SAYING, "SAYING")?)?], &[])?], &[])?);
    rt::gset(n::G_NOT_MINE_ENTRY, V::tuple({ let mut l537: Vec<V> = Vec::new();
    for x538 in rt::iter(&rt::g_checked(n::G_NOT_MINE, "NOT_MINE")?)? {
    let v_w = x538;
    if !!rt::contains(rt::k(K + 354), &v_w)? { continue; }
    l537.push(v_w.clone());
    }
l537 }));
    rt::gset(n::G_NOT_MINE_OUT, V::tuple({ let mut l539: Vec<V> = Vec::new();
    for x540 in rt::iter(&rt::g_checked(n::G_NOT_MINE, "NOT_MINE")?)? {
    let v_w = x540;
    if !!rt::contains(rt::k(K + 355), &v_w)? { continue; }
    l539.push(v_w.clone());
    }
l539 }));
    rt::gset(n::G_NOT_MINE_ASK, V::tuple({ let mut l541: Vec<V> = Vec::new();
    for x542 in rt::iter(&rt::g_checked(n::G_NOT_MINE, "NOT_MINE")?)? {
    let v_w = x542;
    if !!rt::contains(rt::k(K + 356), &v_w)? { continue; }
    l541.push(v_w.clone());
    }
l541 }));
    Ok(())
}

fn init_2() -> R<()> {
    rt::gset(n::G_NOT_MINE_CHEAP, V::tuple({ let mut l543: Vec<V> = Vec::new();
    for x544 in rt::iter(&rt::g_checked(n::G_NOT_MINE_ASK, "NOT_MINE_ASK")?)? {
    let v_w = x544;
    if !!rt::contains(rt::k(K + 357), &v_w)? { continue; }
    l543.push(v_w.clone());
    }
l543 }));
    rt::gset(n::G_OPENERS, rt::k(K + 358).clone());
    rt::gset(n::G_TIMES, rt::k(K + 359).clone());
    rt::gset(n::G_TOTAL_TIMES, rt::k(K + 360).clone());
    rt::gset(n::G_COOK_TIME, rt::pattern(rt::k(K + 361 /* \\d+\\s*(?:to\\s*\\d+\\s*)?(?:min|minute|hour|hr) */), &V::Int(0))?);
    rt::gset(n::G_FOLLOW_ON, rt::k(K + 362).clone());
    rt::gset(n::G_FOLLOW_ON_NO_CHEESE, rt::k(K + 363 /* Without the cheese, there is {alt}, at {n} minutes. */).clone());
    rt::gset(n::G__variant, rt::def(&SIG__variant, vec![], self::_variant));
    rt::gset(n::G_NOT_A_MEAL_SUBJECT, rt::k(K + 364).clone());
    rt::gset(n::G_DESSERT_ASK, rt::k(K + 365).clone());
    rt::gset(n::G_MAKING_AT_HOME, rt::k(K + 366).clone());
    rt::gset(n::G_TECHNIQUE_ASK, rt::k(K + 367).clone());
    rt::gset(n::G_USE_UP_ASK, rt::k(K + 368).clone());
    rt::gset(n::G_NO_HAVE, rt::k(K + 369).clone());
    rt::gset(n::G_NO_HAVE_GAP, rt::k(K + 370 /* (?: (?:any|a|an|the|some|more|of|that|this)){0,2} */).clone());
    rt::gset(n::G__no_have, rt::cached(rt::def(&SIG__no_have, vec![], self::_no_have)));
    rt::gset(n::G_DOUBLE_NO, rt::k(K + 371).clone());
    rt::gset(n::G__ruled_out, rt::def(&SIG__ruled_out, vec![], self::_ruled_out));
    rt::gset(n::G__the_fish_are_out, rt::def(&SIG__the_fish_are_out, vec![V::Undef, rt::k(K + 1 /*  */).clone()], self::_the_fish_are_out));
    rt::gset(n::G__is_the_ruled_out_food, rt::def(&SIG__is_the_ruled_out_food, vec![], self::_is_the_ruled_out_food));
    rt::gset(n::G__named, rt::def(&SIG__named, vec![], self::_named));
    rt::gset(n::G__clock, rt::def(&SIG__clock, vec![], self::_clock));
    rt::gset(n::G__NO_MEAT_BLOCKER, rt::k(K + 372).clone());
    rt::gset(n::G__no_meat, rt::def(&SIG__no_meat, vec![], self::_no_meat));
    rt::gset(n::G__later, rt::def(&SIG__later, vec![], self::_later));
    rt::gset(n::G_LUNCH_ASK, rt::k(K + 373).clone());
    rt::gset(n::G_IDEA_ASK, rt::k(K + 374).clone());
    rt::gset(n::G__limits, rt::def(&SIG__limits, vec![], self::_limits));
    rt::gset(n::G__fits, rt::def(&SIG__fits, vec![V::Undef, V::Undef, V::Undef, V::Undef, V::Int(0)], self::_fits));
    rt::gset(n::G__rotate, rt::def(&SIG__rotate, vec![], self::_rotate));
    rt::gset(n::G_GRACE, V::Int(10));
    rt::gset(n::G_HARD_CLOCK, rt::k(K + 375).clone());
    rt::gset(n::G_STAPLE, rt::b(B::frozenset, &[rt::split(rt::k(K + 376))?], &[])?);
    rt::gset(n::G__spread, rt::def(&SIG__spread, vec![], self::_spread));
    rt::gset(n::G_DISH_SHAPES, rt::k(K + 377).clone());
    rt::gset(n::G__shape, rt::def(&SIG__shape, vec![], self::_shape));
    rt::gset(n::G__best, rt::def(&SIG__best, vec![], self::_best));
    rt::gset(n::G_UNCOUNTABLE, rt::b(B::frozenset, &[rt::split(rt::k(K + 378))?], &[])?);
    rt::gset(n::G__prose, rt::def(&SIG__prose, vec![], self::_prose));
    rt::gset(n::G__stick, rt::def(&SIG__stick, vec![], self::_stick));
    rt::gset(n::G_DAIRY_EXTRAS, rt::k(K + 379).clone());
    rt::gset(n::G__without_dairy, rt::def(&SIG__without_dairy, vec![], self::_without_dairy));
    rt::gset(n::G__times, rt::def(&SIG__times, vec![], self::_times));
    rt::gset(n::G__describe, rt::def(&SIG__describe, vec![V::Undef, V::Undef, V::Undef, rt::k(K + 12).clone()], self::_describe));
    rt::gset(n::G_use_up, rt::def(&SIG_use_up, vec![], self::use_up));
    rt::gset(n::G__plan, rt::def(&SIG__plan, vec![], self::_plan));
    rt::gset(n::G_ASK_WORDS, rt::k(K + 380).clone());
    rt::gset(n::G_DIET_SAID, rt::k(K + 381).clone());
    rt::gset(n::G_ACK_WORDS, rt::k(K + 382).clone());
    rt::gset(n::G_DIET_WORDS, rt::k(K + 383).clone());
    rt::gset(n::G_ASK_CUES, rt::k(K + 384).clone());
    rt::gset(n::G_ASK_IN_NEWS, rt::k(K + 385).clone());
    rt::gset(n::G_reads_as_news, rt::def(&SIG_reads_as_news, vec![V::Undef, rt::k(K + 1 /*  */).clone()], self::reads_as_news));
    rt::gset(n::G_asks_for_a_meal, rt::def(&SIG_asks_for_a_meal, vec![V::Undef, rt::k(K + 1 /*  */).clone()], self::asks_for_a_meal));
    rt::gset(n::G_says_a_diet, rt::def(&SIG_says_a_diet, vec![], self::says_a_diet));
    rt::gset(n::G__carry, rt::def(&SIG__carry, vec![], self::_carry));
    rt::gset(n::G__kitchen_answer, rt::def(&SIG__kitchen_answer, vec![], self::_kitchen_answer));
    rt::gset(n::G_GLUTEN, rt::k(K + 386).clone());
    rt::gset(n::G__said_about, rt::def(&SIG__said_about, vec![V::Undef, rt::k(K + 1 /*  */).clone()], self::_said_about));
    rt::gset(n::G__diet_said, rt::def(&SIG__diet_said, vec![V::Undef, V::None], self::_diet_said));
    rt::gset(n::G__fresh, rt::def(&SIG__fresh, vec![], self::_fresh));
    rt::gset(n::G_CROWD_SAID, rt::k(K + 387).clone());
    rt::gset(n::G_CROWD_ASK, rt::k(K + 388).clone());
    rt::gset(n::G__crowd_answer, rt::def(&SIG__crowd_answer, vec![], self::_crowd_answer));
    rt::gset(n::G_COUNT_WORDS, rt::k(K + 389).clone());
    rt::gset(n::G__count_word, rt::def(&SIG__count_word, vec![], self::_count_word));
    rt::gset(n::G__AGE_SHAPE, rt::pattern(rt::k(K + 390), &V::Int(2))?);
    rt::gset(n::G__for_a_table, rt::def(&SIG__for_a_table, vec![], self::_for_a_table));
    rt::gset(n::G_KITCHEN_WORDS, rt::b(B::set, &[rt::k(K + 391).clone()], &[])?);
    rt::gset(n::G_WITH_ASK, rt::pattern(rt::k(K + 392 /* \\b(?:with|using|from)\\s+(.{2,60}) */), &V::Int(0))?);
    rt::gset(n::G_RECIPE_FOR, rt::pattern(rt::k(K + 393 /* \\b(?:recipe|recipes)\\b(?:\\s+(?:for|of|to make))?\\s+(.{2,60}) */), &V::Int(0))?);
    rt::gset(n::G_NOT_A_DISH_NAME, rt::k(K + 394).clone());
    rt::gset(n::G_COMPANY, rt::b(B::frozenset, &[rt::k(K + 395).clone()], &[])?);
    rt::gset(n::G_NOT_AN_INGREDIENT, rt::b(B::frozenset, &[rt::k(K + 396).clone()], &[])?);
    rt::gset(n::G__company, rt::def(&SIG__company, vec![], self::_company));
    rt::gset(n::G__unknown_ingredient, rt::def(&SIG__unknown_ingredient, vec![], self::_unknown_ingredient));
    rt::gset(n::G__unknown_dish_recipe, rt::def(&SIG__unknown_dish_recipe, vec![], self::_unknown_dish_recipe));
    rt::gset(n::G_unknown_food, rt::def(&SIG_unknown_food, vec![], self::unknown_food));
    rt::gset(n::G_NOT_FOOD_LIMITS, rt::k(K + 397).clone());
    rt::gset(n::G_WITHOUT_WORD, rt::pattern(rt::k(K + 398), &V::Int(2))?);
    rt::gset(n::G__something_it_has_not_got, rt::def(&SIG__something_it_has_not_got, vec![], self::_something_it_has_not_got));
    rt::gset(n::G_suggest, rt::def(&SIG_suggest, vec![], self::suggest));
    rt::gset(n::G_TAKEOUT_PICKS, rt::k(K + 399).clone());
    rt::gset(n::G_TAKEOUT_PLACES, V::tuple({ let mut l545: Vec<V> = Vec::new();
    for x546 in rt::iter(&rt::g_checked(n::G_TAKEOUT_PICKS, "TAKEOUT_PICKS")?)? {
    let u547 = rt::unpack(&x546, 2)?;
    let v_names = u547[0].clone();
    let v__ = u547[1].clone();
    for x548 in rt::iter(&v_names)? {
    let v_name = x548;
    l545.push(v_name.clone());
    }
    }
l545 }));
    rt::gset(n::G_TAKEOUT_ASK, rt::k(K + 400).clone());
    rt::gset(n::G__takeout_pick, rt::def(&SIG__takeout_pick, vec![], self::_takeout_pick));
    rt::gset(n::G__counters_named, rt::def(&SIG__counters_named, vec![], self::_counters_named));
    rt::gset(n::G_DEFINITION_SHAPE, rt::pattern(rt::k(K + 401 /* \\bwhat(?:'s| is| are|s)?\\s+(?:a|an|the)\\s+([a-z']+) */), &V::Int(0))?);
    rt::gset(n::G_ASKING_WORDS, rt::const_set(rt::k(K + 402), true));
    rt::gset(n::G__one_counter, rt::def(&SIG__one_counter, vec![], self::_one_counter));
    rt::gset(n::G_SPOILT_FOOD, rt::k(K + 403).clone());
    rt::gset(n::G__not_a_mark_and_not_a_row, rt::def(&SIG__not_a_mark_and_not_a_row, vec![], self::_not_a_mark_and_not_a_row));
    Ok(())
}

fn init_3() -> R<()> {
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 404 /* meal-hurry */).clone(), rt::k(K + 405).clone(), rt::g(n::G_suggest), rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 406), &rt::g_checked(n::G_NOT_A_DISH, "NOT_A_DISH")?)?, &rt::g_checked(n::G_HOW_TO, "HOW_TO")?)?, &rt::g_checked(n::G_MEASURING, "MEASURING")?)?, &rt::g_checked(n::G_DRINK, "DRINK")?)?, &rt::g_checked(n::G_NOT_MY_KITCHEN, "NOT_MY_KITCHEN")?)?, V::Int(-1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 407 /* meal-tonight */).clone(), V::tuple(vec![rt::k(K + 408).clone(), rt::k(K + 409).clone(), rt::add(&rt::g_checked(n::G_FOOD_WORDS, "FOOD_WORDS")?, rt::k(K + 410))?]), rt::g(n::G_suggest), rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 411), &rt::g_checked(n::G_UNWELL, "UNWELL")?)?, &rt::g_checked(n::G_OWN_MEAL, "OWN_MEAL")?)?, &rt::g_checked(n::G_OTHER_PEOPLE, "OTHER_PEOPLE")?)?, &rt::g_checked(n::G_NOT_A_DISH, "NOT_A_DISH")?)?, &rt::g_checked(n::G_NOT_AN_IDEA, "NOT_AN_IDEA")?)?, &rt::g_checked(n::G_NOT_MY_KITCHEN, "NOT_MY_KITCHEN")?)?, &rt::g_checked(n::G_MEASURING, "MEASURING")?)?, &rt::g_checked(n::G_DRINK, "DRINK")?)?, &rt::g_checked(n::G_ANOTHER_MEAL, "ANOTHER_MEAL")?)?, &rt::g_checked(n::G_SAYING, "SAYING")?)?, V::Int(-1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 412 /* meal-ideas-anything */).clone(), V::tuple(vec![rt::k(K + 413).clone(), rt::g_checked(n::G_FOOD_WORDS, "FOOD_WORDS")?]), rt::g(n::G_suggest), rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 414), &rt::g_checked(n::G_OWN_MEAL, "OWN_MEAL")?)?, &rt::g_checked(n::G_OTHER_PEOPLE, "OTHER_PEOPLE")?)?, &rt::g_checked(n::G_NOT_A_DISH, "NOT_A_DISH")?)?, &rt::g_checked(n::G_NOT_AN_IDEA, "NOT_AN_IDEA")?)?, &rt::g_checked(n::G_NOT_MY_KITCHEN, "NOT_MY_KITCHEN")?)?, &rt::g_checked(n::G_MEASURING, "MEASURING")?)?, &rt::g_checked(n::G_DRINK, "DRINK")?)?, &rt::g_checked(n::G_HOW_TO, "HOW_TO")?)?, &rt::g_checked(n::G_BROKEN, "BROKEN")?)?, &rt::g_checked(n::G_HEALTH, "HEALTH")?)?, &rt::g_checked(n::G_EMPTY, "EMPTY")?)?, V::Int(-1), rt::k(K + 415).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 416 /* meal-with */).clone(), V::tuple(vec![rt::g_checked(n::G_FOOD_WORDS, "FOOD_WORDS")?, rt::k(K + 417).clone()]), rt::g(n::G_suggest), rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_TECHNIQUE, "TECHNIQUE")?, &rt::g_checked(n::G_OWN_MEAL, "OWN_MEAL")?)?, &rt::g_checked(n::G_OTHER_PEOPLE, "OTHER_PEOPLE")?)?, &rt::g_checked(n::G_NOT_A_DISH, "NOT_A_DISH")?)?, &rt::g_checked(n::G_NOT_AN_IDEA, "NOT_AN_IDEA")?)?, &rt::g_checked(n::G_NOT_FOR_ME, "NOT_FOR_ME")?)?, &rt::g_checked(n::G_HEALTH, "HEALTH")?)?, &rt::g_checked(n::G_EMPTY, "EMPTY")?)?, &rt::g_checked(n::G_NOT_MY_KITCHEN, "NOT_MY_KITCHEN")?)?, &rt::g_checked(n::G_MEASURING, "MEASURING")?)?, &rt::g_checked(n::G_DRINK, "DRINK")?)?, &rt::g_checked(n::G_HOW_TO, "HOW_TO")?)?, &rt::g_checked(n::G_WHAT_GOES, "WHAT_GOES")?)?, &rt::g_checked(n::G_BROKEN, "BROKEN")?)?, &rt::g_checked(n::G_SOUP_NAMED, "SOUP_NAMED")?)?, V::Int(-1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 418 /* meal-haves */).clone(), V::tuple(vec![rt::add(&rt::g_checked(n::G_FOOD_WORDS, "FOOD_WORDS")?, rt::k(K + 419))?, rt::k(K + 420).clone()]), rt::g(n::G_suggest), rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_OWN_MEAL, "OWN_MEAL")?, &rt::g_checked(n::G_OTHER_PEOPLE, "OTHER_PEOPLE")?)?, &rt::g_checked(n::G_NOT_A_DISH, "NOT_A_DISH")?)?, &rt::g_checked(n::G_NOT_AN_IDEA, "NOT_AN_IDEA")?)?, &rt::g_checked(n::G_NOT_FOR_ME, "NOT_FOR_ME")?)?, &rt::g_checked(n::G_HEALTH, "HEALTH")?)?, &rt::g_checked(n::G_EMPTY, "EMPTY")?)?, &rt::g_checked(n::G_NOT_MY_KITCHEN, "NOT_MY_KITCHEN")?)?, &rt::g_checked(n::G_MEASURING, "MEASURING")?)?, &rt::g_checked(n::G_DRINK, "DRINK")?)?, &rt::g_checked(n::G_HOW_TO, "HOW_TO")?)?, &rt::g_checked(n::G_WHAT_GOES, "WHAT_GOES")?)?, &rt::g_checked(n::G_BROKEN, "BROKEN")?)?, &rt::g_checked(n::G_AILING_PLANT, "AILING_PLANT")?)?, &rt::g_checked(n::G_SPOILT_FOOD, "SPOILT_FOOD")?)?, &rt::g_checked(n::G_SOUP_NAMED, "SOUP_NAMED")?)?, rt::k(K + 421))?, V::Int(-1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_a_mark_and_not_a_row), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 422 /* meal-limit */).clone(), rt::k(K + 423).clone(), rt::g(n::G_suggest), rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_HEALTH, "HEALTH")?, &rt::g_checked(n::G_EMPTY, "EMPTY")?)?, &rt::g_checked(n::G_NOT_MY_KITCHEN, "NOT_MY_KITCHEN")?)?, &rt::g_checked(n::G_MEASURING, "MEASURING")?)?, V::Int(-1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 424 /* meal-quick */).clone(), rt::k(K + 425).clone(), rt::g(n::G_suggest), rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_OWN_MEAL, "OWN_MEAL")?, &rt::g_checked(n::G_OTHER_PEOPLE, "OTHER_PEOPLE")?)?, &rt::g_checked(n::G_NOT_A_DISH, "NOT_A_DISH")?)?, &rt::g_checked(n::G_NOT_AN_IDEA, "NOT_AN_IDEA")?)?, &rt::g_checked(n::G_NOT_MY_KITCHEN, "NOT_MY_KITCHEN")?)?, &rt::g_checked(n::G_MEASURING, "MEASURING")?)?, &rt::g_checked(n::G_DRINK, "DRINK")?)?, &rt::g_checked(n::G_HOW_TO, "HOW_TO")?)?, &rt::g_checked(n::G_BROKEN, "BROKEN")?)?, &rt::g_checked(n::G_HEALTH, "HEALTH")?)?, &rt::g_checked(n::G_EMPTY, "EMPTY")?)?, V::Int(-1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 426 /* meal-clock */).clone(), rt::k(K + 427).clone(), rt::g(n::G_suggest), rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_OWN_MEAL, "OWN_MEAL")?, &rt::g_checked(n::G_OTHER_PEOPLE, "OTHER_PEOPLE")?)?, &rt::g_checked(n::G_NOT_A_DISH, "NOT_A_DISH")?)?, &rt::g_checked(n::G_NOT_AN_IDEA, "NOT_AN_IDEA")?)?, &rt::g_checked(n::G_NOT_MY_KITCHEN, "NOT_MY_KITCHEN")?)?, &rt::g_checked(n::G_MEASURING, "MEASURING")?)?, &rt::g_checked(n::G_DRINK, "DRINK")?)?, &rt::g_checked(n::G_HOW_TO, "HOW_TO")?)?, &rt::g_checked(n::G_BROKEN, "BROKEN")?)?, &rt::g_checked(n::G_HEALTH, "HEALTH")?)?, &rt::g_checked(n::G_EMPTY, "EMPTY")?)?, rt::k(K + 428))?, V::Int(-1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 429 /* meal-hurry-quick */).clone(), rt::k(K + 430).clone(), rt::g(n::G_suggest), rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_OWN_MEAL, "OWN_MEAL")?, &rt::g_checked(n::G_OTHER_PEOPLE, "OTHER_PEOPLE")?)?, &rt::g_checked(n::G_NOT_A_DISH, "NOT_A_DISH")?)?, &rt::g_checked(n::G_NOT_AN_IDEA, "NOT_AN_IDEA")?)?, &rt::g_checked(n::G_NOT_MY_KITCHEN, "NOT_MY_KITCHEN")?)?, &rt::g_checked(n::G_MEASURING, "MEASURING")?)?, &rt::g_checked(n::G_DRINK, "DRINK")?)?, &rt::g_checked(n::G_HOW_TO, "HOW_TO")?)?, &rt::g_checked(n::G_BROKEN, "BROKEN")?)?, &rt::g_checked(n::G_HEALTH, "HEALTH")?)?, &rt::g_checked(n::G_EMPTY, "EMPTY")?)?, rt::k(K + 431))?, V::Int(-1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 432 /* meal-more */).clone(), rt::k(K + 433).clone(), rt::g(n::G_suggest), rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_OWN_MEAL, "OWN_MEAL")?, &rt::g_checked(n::G_OTHER_PEOPLE, "OTHER_PEOPLE")?)?, &rt::g_checked(n::G_NOT_A_DISH, "NOT_A_DISH")?)?, &rt::g_checked(n::G_MEASURING, "MEASURING")?)?, &rt::g_checked(n::G_HOW_TO, "HOW_TO")?)?, &rt::g_checked(n::G_BROKEN, "BROKEN")?)?, &rt::g_checked(n::G_HEALTH, "HEALTH")?)?, &rt::g_checked(n::G_EMPTY, "EMPTY")?)?, V::Int(-1), rt::add(&rt::g_checked(n::G_FOOD_WORDS, "FOOD_WORDS")?, rt::k(K + 434))?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 435 /* meal-use-up */).clone(), rt::k(K + 436).clone(), rt::g(n::G_use_up), rt::g_checked(n::G_USE_UP_TECHNIQUE, "USE_UP_TECHNIQUE")?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 437 /* meal-tea */).clone(), rt::k(K + 438).clone(), rt::g(n::G_suggest), rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_TECHNIQUE, "TECHNIQUE")?, &rt::g_checked(n::G_OWN_MEAL, "OWN_MEAL")?)?, &rt::g_checked(n::G_OTHER_PEOPLE, "OTHER_PEOPLE")?)?, &rt::g_checked(n::G_NOT_A_DISH, "NOT_A_DISH")?)?, &rt::g_checked(n::G_NOT_AN_IDEA, "NOT_AN_IDEA")?)?, &rt::g_checked(n::G_NOT_MY_KITCHEN, "NOT_MY_KITCHEN")?)?, &rt::g_checked(n::G_MEASURING, "MEASURING")?)?, &rt::g_checked(n::G_HOW_TO, "HOW_TO")?)?, &rt::g_checked(n::G_BROKEN, "BROKEN")?)?, &rt::g_checked(n::G_HEALTH, "HEALTH")?)?, &rt::g_checked(n::G_EMPTY, "EMPTY")?)?, rt::k(K + 439))?, &rt::g_checked(n::G_SLEEP, "SLEEP")?)?, V::Int(-1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 440 /* meal-diet-again */).clone(), rt::k(K + 441).clone(), rt::g(n::G__later), rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_NOT_FOR_ME, "NOT_FOR_ME")?, &rt::g_checked(n::G_HEALTH, "HEALTH")?)?, &rt::g_checked(n::G_EMPTY, "EMPTY")?)?, &rt::g_checked(n::G_NOT_MY_KITCHEN, "NOT_MY_KITCHEN")?)?, &rt::g_checked(n::G_MEASURING, "MEASURING")?)?, &rt::g_checked(n::G_DRINK, "DRINK")?)?, &rt::g_checked(n::G_HOW_TO, "HOW_TO")?)?, &rt::g_checked(n::G_WHAT_GOES, "WHAT_GOES")?)?, &rt::g_checked(n::G_NOT_AN_IDEA, "NOT_AN_IDEA")?)?, V::Int(-1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 442 /* meal-cheaper */).clone(), rt::k(K + 443).clone(), rt::g(n::G__later), rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_NOT_MINE_CHEAP, "NOT_MINE_CHEAP")?, &rt::g_checked(n::G_TECHNIQUE, "TECHNIQUE")?)?, &rt::g_checked(n::G_HEALTH, "HEALTH")?)?, &rt::g_checked(n::G_WHAT_GOES, "WHAT_GOES")?)?, &rt::g_checked(n::G_MEASURING, "MEASURING")?)?, rt::k(K + 444))?, V::Int(-1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 445 /* meal-out-of */).clone(), V::tuple(vec![rt::k(K + 446).clone(), rt::g_checked(n::G_FOOD_WORDS, "FOOD_WORDS")?]), rt::g(n::G_suggest), rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_NOT_MINE_OUT, "NOT_MINE_OUT")?, &rt::g_checked(n::G_TECHNIQUE, "TECHNIQUE")?)?, &rt::g_checked(n::G_HOW_TO, "HOW_TO")?)?, &rt::g_checked(n::G_HEALTH, "HEALTH")?)?, &rt::g_checked(n::G_WHAT_GOES, "WHAT_GOES")?)?, &rt::g_checked(n::G_MEASURING, "MEASURING")?)?, rt::k(K + 447))?, V::Int(-1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 448 /* meal-style */).clone(), V::tuple(vec![rt::k(K + 449).clone(), rt::g_checked(n::G_DISH_STYLE, "DISH_STYLE")?]), rt::g(n::G_suggest), rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_NOT_MINE, "NOT_MINE")?, &rt::g_checked(n::G_TECHNIQUE, "TECHNIQUE")?)?, &rt::g_checked(n::G_HOW_TO, "HOW_TO")?)?, &rt::g_checked(n::G_HEALTH, "HEALTH")?)?, &rt::g_checked(n::G_DRINK, "DRINK")?)?, &rt::g_checked(n::G_SLEEP, "SLEEP")?)?, &rt::g_checked(n::G_WHAT_GOES, "WHAT_GOES")?)?, &rt::g_checked(n::G_MEASURING, "MEASURING")?)?, V::Int(-1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 450 /* takeaway-choice */).clone(), rt::k(K + 451).clone(), rt::k(K + 452).clone(), rt::k(K + 453).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 454 /* meal-for-one */).clone(), rt::k(K + 455).clone(), rt::g(n::G_suggest), rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_NOT_MINE_ASK, "NOT_MINE_ASK")?, &rt::g_checked(n::G_TECHNIQUE, "TECHNIQUE")?)?, &rt::g_checked(n::G_DRINK, "DRINK")?)?, &rt::g_checked(n::G_SLEEP, "SLEEP")?)?, &rt::g_checked(n::G_HEALTH, "HEALTH")?)?, &rt::g_checked(n::G_HOW_TO, "HOW_TO")?)?, &rt::g_checked(n::G_GAME_WORDS, "GAME_WORDS")?)?, V::Int(-1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 456 /* meal-for-two */).clone(), rt::k(K + 457).clone(), rt::g(n::G_suggest), rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_NOT_MINE_ASK, "NOT_MINE_ASK")?, &rt::g_checked(n::G_TECHNIQUE, "TECHNIQUE")?)?, &rt::g_checked(n::G_DRINK, "DRINK")?)?, &rt::g_checked(n::G_SLEEP, "SLEEP")?)?, &rt::g_checked(n::G_HEALTH, "HEALTH")?)?, &rt::g_checked(n::G_HOW_TO, "HOW_TO")?)?, &rt::g_checked(n::G_GAME_WORDS, "GAME_WORDS")?)?, rt::k(K + 458))?, V::Int(-1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 459 /* meal-carry */).clone(), V::tuple(vec![rt::g_checked(n::G_CARRY_ASK, "CARRY_ASK")?, rt::k(K + 460).clone()]), rt::g(n::G__carry), rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&V::tuple({ let mut l549: Vec<V> = Vec::new();
    for x550 in rt::iter(&rt::g_checked(n::G_NOT_MINE, "NOT_MINE")?)? {
    let v_word = x550;
    if !!rt::contains(rt::k(K + 461), &v_word)? { continue; }
    l549.push(v_word.clone());
    }
l549 }), &rt::g_checked(n::G_TECHNIQUE, "TECHNIQUE")?)?, &rt::g_checked(n::G_HOW_TO, "HOW_TO")?)?, &rt::g_checked(n::G_HEALTH, "HEALTH")?)?, &rt::g_checked(n::G_SLEEP, "SLEEP")?)?, &rt::g_checked(n::G_DRINK, "DRINK")?)?, &rt::g_checked(n::G_WHAT_GOES, "WHAT_GOES")?)?, &rt::g_checked(n::G_MEASURING, "MEASURING")?)?, &rt::g_checked(n::G_MONEY_MATTERS, "MONEY_MATTERS")?)?, rt::k(K + 462))?, rt::k(K + 463))?, &V::tuple({ let mut l551: Vec<V> = Vec::new();
    for x552 in rt::iter(&rt::g_checked(n::G_BRING_NOT_FOOD, "BRING_NOT_FOOD")?)? {
    let v_word = x552;
    if !(rt::contains(&v_word, rt::k(K + 464 /* dog */))? || rt::contains(&v_word, rt::k(K + 465 /* cat */))?) { continue; }
    l551.push(v_word.clone());
    }
l551 }))?, V::Int(-1), rt::k(K + 466).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 467 /* meal-faster */).clone(), rt::k(K + 468).clone(), rt::g(n::G__later), rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_NOT_FOR_ME, "NOT_FOR_ME")?, &rt::g_checked(n::G_HEALTH, "HEALTH")?)?, &rt::g_checked(n::G_EMPTY, "EMPTY")?)?, &rt::g_checked(n::G_NOT_MY_KITCHEN, "NOT_MY_KITCHEN")?)?, &rt::g_checked(n::G_MEASURING, "MEASURING")?)?, &rt::g_checked(n::G_DRINK, "DRINK")?)?, &rt::g_checked(n::G_HOW_TO, "HOW_TO")?)?, &rt::g_checked(n::G_WHAT_GOES, "WHAT_GOES")?)?, &rt::g_checked(n::G_NOT_AN_IDEA, "NOT_AN_IDEA")?)?, &rt::g_checked(n::G_SLEEP, "SLEEP")?)?, V::Int(-1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 469 /* meal-limit-only */).clone(), rt::k(K + 470).clone(), rt::g(n::G_suggest), rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_OWN_MEAL, "OWN_MEAL")?, &rt::g_checked(n::G_OTHER_PEOPLE, "OTHER_PEOPLE")?)?, &rt::g_checked(n::G_NOT_A_DISH, "NOT_A_DISH")?)?, &rt::g_checked(n::G_MEASURING, "MEASURING")?)?, &rt::g_checked(n::G_HOW_TO, "HOW_TO")?)?, &rt::g_checked(n::G_BROKEN, "BROKEN")?)?, &rt::g_checked(n::G_HEALTH, "HEALTH")?)?, &rt::g_checked(n::G_EMPTY, "EMPTY")?)?, V::Int(-1), rt::k(K + 471).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 472 /* pick-at-the-counter */).clone(), V::tuple(vec![rt::g_checked(n::G_TAKEOUT_PLACES, "TAKEOUT_PLACES")?, rt::g_checked(n::G_TAKEOUT_ASK, "TAKEOUT_ASK")?]), rt::g(n::G__takeout_pick), rt::k(K + 473).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__one_counter), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

fn init_4() -> R<()> {
    'l554: for x553 in rt::iter(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?)? {
        rt::gset(n::G__row, x553);
        let w555 = rt::add(&rt::b(B::tuple, &[rt::getattr(&rt::g_checked(n::G__row, "_row")?, "avoid")?], &[])?, &rt::g_checked(n::G_NOT_A_MEAL_SUBJECT, "NOT_A_MEAL_SUBJECT")?)?;
        rt::setattr(&rt::g_checked(n::G__row, "_row")?, "avoid", w555)?;
    }
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    init_1()?;
    init_2()?;
    init_3()?;
    init_4()?;
    Ok(())
}
