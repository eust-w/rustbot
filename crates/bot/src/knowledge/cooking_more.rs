//! Generated from `bot/knowledge/cooking_more.py` by tools/py2rs.py.
//!
//! The cooking rows that answer "is it done, why did it do that, what is the plan".
//!
//! The sections of `cooking.py` from "how you tell it is cooked" to the end of that file, in a file
//! of their own: `cooking.py` is over the publisher's 1 MiB upload limit (1,082,093 bytes) and the
//! world refuses any PR whose tree carries a file that big, so every lane that touches cooking food
//! is blocked. The rows are data rather than code and they are the end of the list, so they move as
//! one block, the same way `cooking_entries.py` and `home_craft.py` hold rows for their files.
//!
//! Nothing about the rows changed. `cooking.py` imports this file at the end, where these rows used
//! to stand, and extends its own list with this one, so the entries are the same entries in the same
//! order. The helpers this block defines (`follow_up`, `first_plan`, `minutes_said`, ...) come back
//! with it: other modules ask `cooking.follow_up(...)`, so `cooking.py` puts them in its namespace.
//!
//! This file is imported by `cooking.py`, never the other way round, so the import of `.cooking` is
//! at module level only for the tables the rows are built from, and every name it asks for is
//! defined above the point where `cooking.py` imports this file.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 157;
const K: u32 = 19761;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 13681;
    pub const G_asks_the_kinds: u32 = 13682;
    pub const G_entry: u32 = 13683;
    pub const G_find: u32 = 13684;
    pub const G__says_it_has_gone_off: u32 = 13685;
    pub const G_CROWD: u32 = 13686;
    pub const G_DAIRY: u32 = 13687;
    pub const G_DISHES: u32 = 13688;
    pub const G_FOOD_CLASSES: u32 = 13689;
    pub const G_MEAL_IDEAS: u32 = 13690;
    pub const G_MEAL_PHRASES: u32 = 13691;
    pub const G_PANTRY: u32 = 13692;
    pub const G_PET_WORDS: u32 = 13693;
    pub const G__INGREDIENT_WORDS: u32 = 13694;
    pub const G__SWAP_ASK: u32 = 13695;
    pub const G__a_brew_not_a_dinner: u32 = 13696;
    pub const G__crowd: u32 = 13697;
    pub const G__table_text: u32 = 13698;
    pub const G__excluded: u32 = 13699;
    pub const G__fold: u32 = 13700;
    pub const G__mentions: u32 = 13701;
    pub const G__occasion: u32 = 13702;
    pub const G__sides: u32 = 13703;
    pub const G_side_for: u32 = 13704;
    pub const G_dish: u32 = 13705;
    pub const G_ingredients: u32 = 13706;
    pub const G_meal: u32 = 13707;
    pub const G_missing: u32 = 13708;
    pub const G_negated_ingredients: u32 = 13709;
    pub const G_pointed: u32 = 13710;
    pub const G_pointed_at_a_food: u32 = 13711;
    pub const G_without: u32 = 13712;
    pub const G_ENTRIES: u32 = 13713;
    pub const G_A_SIDE_WITH_NO_DISH: u32 = 13714;
    pub const G__a_side_or_the_three_jobs: u32 = 13715;
    pub const G_COOKED_THROUGH_WORDS: u32 = 13716;
    pub const G_NOT_A_DONENESS_QUESTION: u32 = 13717;
    pub const G_FATTENING_WORDS: u32 = 13718;
    pub const G__FLATBREAD_KINDS: u32 = 13719;
    pub const G__flatbread_answer: u32 = 13720;
    pub const G__FLATBREAD_RECIPES: u32 = 13721;
    pub const G__APPLE_BROWN: u32 = 13722;
    pub const G__WET_BROWN: u32 = 13723;
    pub const G__DRY_BROWN: u32 = 13724;
    pub const G__MUSHROOM_BROWN: u32 = 13725;
    pub const G__MUSHROOM_SAFE: u32 = 13726;
    pub const G__CELERY_BROWN: u32 = 13727;
    pub const G__PRODUCE_BROWN: u32 = 13728;
    pub const G__BROWN_SAFE_ASKS: u32 = 13729;
    pub const G__BROWN_SAFE: u32 = 13730;
    pub const G__MUSHROOM_WORDS: u32 = 13731;
    pub const G__BROWN_KINDS: u32 = 13732;
    pub const G__produce_brown: u32 = 13733;
    pub const G_WAKE_WORDS: u32 = 13734;
    pub const G_HOLD_WORDS: u32 = 13735;
    pub const G__HOT_HELD: u32 = 13736;
    pub const G__COLD_HELD: u32 = 13737;
    pub const G__AHEAD: u32 = 13738;
    pub const G__FOOD_IN_LINE: u32 = 13739;
    pub const G__FOOD_JOB: u32 = 13740;
    pub const G__OUR_OWN: u32 = 13741;
    pub const G__A_PRONOUN_HELD: u32 = 13742;
    pub const G__about_the_food: u32 = 13743;
    pub const G__wake_food: u32 = 13744;
    pub const G__buffet_holding: u32 = 13745;
    pub const G_STAPLES: u32 = 13746;
    pub const G_MEAT_NAMES: u32 = 13747;
    pub const G_GREEN_NAMES: u32 = 13748;
    pub const G_GREEN_IN_TEXT: u32 = 13749;
    pub const G_LIMIT_WORDS: u32 = 13750;
    pub const G_SIMPLE_PHRASES: u32 = 13751;
    pub const G_HEAT_WORDS: u32 = 13752;
    pub const G_HEAT_IN_TEXT: u32 = 13753;
    pub const G_HEAT_INGREDIENTS: u32 = 13754;
    pub const G__TASTE_RULED_OUT: u32 = 13755;
    pub const G__HOT_FOOD_RULED_OUT: u32 = 13756;
    pub const G_VEG_WORDS: u32 = 13757;
    pub const G_MEAT_FREE_PHRASES: u32 = 13758;
    pub const G_DAIRY_FREE_PHRASES: u32 = 13759;
    pub const G_DAIRY_FOODS: u32 = 13760;
    pub const G_COMING_FOR: u32 = 13761;
    pub const G_EVENT_WORDS: u32 = 13762;
    pub const G_MENU_PHRASES: u32 = 13763;
    pub const G_BIG_DAYS: u32 = 13764;
    pub const G_COOKING_FOR: u32 = 13765;
    pub const G_PEOPLE_WORDS: u32 = 13766;
    pub const G_CROWD_PHRASE: u32 = 13767;
    pub const G_DISLIKE_WORDS: u32 = 13768;
    pub const G_SOMEONE_ELSE: u32 = 13769;
    pub const G__about_someone_else: u32 = 13770;
    pub const G_GREEN_WORDS: u32 = 13771;
    pub const G_PLAN_LAPSE: u32 = 13772;
    pub const G_MINUTES: u32 = 13773;
    pub const G_PANTRY_MINUTES: u32 = 13774;
    pub const G_CROWD_DISHES: u32 = 13775;
    pub const G_FOR_ONE: u32 = 13776;
    pub const G_THIN: u32 = 13777;
    pub const G_SWEET_WORDS: u32 = 13778;
    pub const G_SWEET_PHRASES: u32 = 13779;
    pub const G_SWEET_DISHES: u32 = 13780;
    pub const G_DINNER_WORDS: u32 = 13781;
    pub const G_CHATTER: u32 = 13782;
    pub const G_TECHNIQUE_WORDS: u32 = 13783;
    pub const G_BAKING_WORDS: u32 = 13784;
    pub const G_DISH_WORDS: u32 = 13785;
    pub const G_MEAL_FRAME: u32 = 13786;
    pub const G_SAID_PHRASES: u32 = 13787;
    pub const G_PLAN_KEYS: u32 = 13788;
    pub const G_AVOID_TEXT: u32 = 13789;
    pub const G_VEGAN_BAD: u32 = 13790;
    pub const G_PERSON_WORDS: u32 = 13791;
    pub const G_TASTE_WORDS: u32 = 13792;
    pub const G_SWAP_PHRASES: u32 = 13793;
    pub const G_METHOD_PHRASES: u32 = 13794;
    pub const G_NEW_MEAL_PHRASES: u32 = 13795;
    pub const G__GROWING_WORD: u32 = 13796;
    pub const G__a_crop_not_a_larder: u32 = 13797;
    pub const G_STOCK_PHRASES: u32 = 13798;
    pub const G__clean: u32 = 13799;
    pub const G__said_words: u32 = 13800;
    pub const G_minutes_said: u32 = 13801;
    pub const G_ALLERGY_WORDS: u32 = 13802;
    pub const G_ALLERGY_PHRASES: u32 = 13803;
    pub const G_A_WISH_FOR_A_FOOD: u32 = 13804;
    pub const G__the_foods_wanted_more_or_less: u32 = 13805;
    pub const G__the_foods_wanted_more: u32 = 13806;
    pub const G_wants: u32 = 13807;
    pub const G__fits: u32 = 13808;
    pub const G__text_conflict: u32 = 13809;
    pub const G_QUICK_MINUTES: u32 = 13810;
    pub const G__quick_limit: u32 = 13811;
    pub const G__quick_enough: u32 = 13812;
    pub const G__score: u32 = 13813;
    pub const G__meal_idea_for: u32 = 13814;
    pub const G__ideas: u32 = 13815;
    pub const G_plan_reply: u32 = 13816;
    pub const G__a_taste_ruled_out: u32 = 13817;
    pub const G__with_heat: u32 = 13818;
    pub const G_plan_recent: u32 = 13819;
    pub const G__last_reply: u32 = 13820;
    pub const G_remembered: u32 = 13821;
    pub const G__allergy_names: u32 = 13822;
    pub const G__is_allergy_food: u32 = 13823;
    pub const G__ABOUT_A_FOOD: u32 = 13824;
    pub const G__asks_about_a_food_it_has_not_got: u32 = 13825;
    pub const G_ABSENCE: u32 = 13826;
    pub const G__narrowing: u32 = 13827;
    pub const G_BARE_MEAL_NOUNS: u32 = 13828;
    pub const G_BARE_MEAL_OBJECT: u32 = 13829;
    pub const G_THE_FOOD_IN_HAND: u32 = 13830;
    pub const G__the_bare_ideas_are_about_food: u32 = 13831;
    pub const G_ONLY_PHRASES: u32 = 13832;
    pub const G_WITH_PHRASES: u32 = 13833;
    pub const G_PICK_PHRASES: u32 = 13834;
    pub const G__idea_on_the_plate: u32 = 13835;
    pub const G__chosen: u32 = 13836;
    pub const G__A_REACTION: u32 = 13837;
    pub const G__an_allergy: u32 = 13838;
    pub const G__nothing_to_change: u32 = 13839;
    pub const G_ACK_WORDS: u32 = 13840;
    pub const G__only_an_acknowledgement: u32 = 13841;
    pub const G_A_SUM_OF_MONEY: u32 = 13842;
    pub const G_follow_up: u32 = 13843;
    pub const G_BARE_MEAL_ASK_WORDS: u32 = 13844;
    pub const G__a_bare_meal_ask: u32 = 13845;
    pub const G_REFUSAL: u32 = 13846;
    pub const G__refuses: u32 = 13847;
    pub const G_THE_WAY_TO_COOK: u32 = 13848;
    pub const G__meal_asked: u32 = 13849;
    pub const G_FOOD_PROPERTY: u32 = 13850;
    pub const G_COOK_REQUEST: u32 = 13851;
    pub const G_asks_a_food_fact: u32 = 13852;
    pub const G_first_plan: u32 = 13853;
    pub const G__left_to_the_meal_entry: u32 = 13854;
    pub const G_THIN_CUPBOARD_PHRASES: u32 = 13855;
    pub const G_CHILLI_FRUIT: u32 = 13856;
    pub const G_SEED_FRUIT: u32 = 13857;
    pub const G__CHILLI_SEEDS: u32 = 13858;
    pub const G__POMEGRANATE_SEEDS: u32 = 13859;
    pub const G__TOMATO_SEEDS: u32 = 13860;
    pub const G__CUCUMBER_SEEDS: u32 = 13861;
    pub const G__MELON_SEEDS: u32 = 13862;
    pub const G__SQUASH_SEEDS: u32 = 13863;
    pub const G__deseed: u32 = 13864;
    pub const G_SLOT_IDEAS: u32 = 13865;
    pub const G_SLOT_ASKS: u32 = 13866;
    pub const G__one_person_at_this_meal: u32 = 13867;
    pub const G__a_meal_for_the_slot: u32 = 13868;
    pub const G_ON_WORDS: u32 = 13869;
    pub const G_NOT_A_TOPPING_ASK: u32 = 13870;
    pub const G_ON_TOPPINGS: u32 = 13871;
    pub const G__staple: u32 = 13872;
    pub const G__words: u32 = 13873;
    pub const G__reply: u32 = 13874;
}


/// The side for the dish the line names, or for the dish the conversation is cooking.
///
/// "any ideas for a side dish" said after "i'm doing a roast chicken on sunday" is asked about
/// that bird: the dish is in the conversation rather than in this line, so the sides table is
/// asked about the conversation too (`side_for`), and only a line with no dish anywhere gets the
/// jobs a side can do.
pub fn _a_side_or_the_three_jobs(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    return Ok({ let o3 = crate::knowledge::cooking::_sides(&[v_memory.clone(), v_understood.clone()])?; if rt::truthy(&o3) { o3 } else { { let o1 = crate::knowledge::cooking::side_for(&[v_memory.clone(), { let o2 = rt::get(&v_understood, rt::k(K + 1 /* clean */))?; if rt::truthy(&o2) { o2 } else { rt::k(K + 0 /*  */).clone() } }])?; if rt::truthy(&o1) { o1 } else { rt::g(n::G_A_SIDE_WITH_NO_DISH) } } } });
}
static SIG__a_side_or_the_three_jobs: rt::Sig = rt::Sig { name: "_a_side_or_the_three_jobs", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The flatbread the line actually names, or the quick yoghurt one when it names none.
pub fn _flatbread_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = V::Undef;
    v_answer = { static SIG: rt::Sig = rt::Sig { name: "answer", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_name = V::Undef;
    let mut v_words = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 2 /*   */), &rt::lower(&rt::str(&{ let o4 = rt::get(&v_understood, rt::k(K + 1 /* clean */))?; if rt::truthy(&o4) { o4 } else { rt::k(K + 0 /*  */).clone() } }))?)?, rt::k(K + 2 /*   */))?;
    if (rt::contains(&v_said, rt::k(K + 3 /* spanish */))? || rt::contains(&v_said, rt::k(K + 4 /* espanola */))? || rt::contains(&v_said, rt::k(K + 5 /* espanol */))? || rt::contains(&v_said, rt::k(K + 6 /* omelette */))?) {
        return Ok(V::None);
    }
    'l6: for x5 in rt::iter(&rt::g(n::G__FLATBREAD_KINDS))? {
        let w7 = x5;
        let u7 = rt::unpack(&w7, 2)?;
        v_name = u7[0].clone();
        v_words = u7[1].clone();
        if { let mut r8 = false;
        'g8: for x9 in rt::iter(&v_words)? {
        let v_word = x9;
        if (rt::contains(&v_said, &rt::add(&rt::add(rt::k(K + 2 /*   */), &v_word)?, rt::k(K + 2 /*   */))?)? || rt::truthy(&rt::method(&rt::strip(&v_said)?, "endswith", &[rt::add(rt::k(K + 2 /*   */), &v_word)?], &[])?)) { r8 = true; break 'g8; }
        }
r8 } {
            return Ok(rt::index(&rt::g(n::G__FLATBREAD_RECIPES), &v_name)?);
        }
    }
    return Ok(rt::index(&rt::g(n::G__FLATBREAD_RECIPES), rt::k(K + 7 /* quick */))?);
}) };
    return Ok(v_answer.clone());
}
static SIG__flatbread_answer: rt::Sig = rt::Sig { name: "_flatbread_answer", params: &[], positional: 0, vararg: false, kwarg: false };

/// The cut-and-brown answer for the fruit or vegetable the line names.
pub fn _produce_brown(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_mushrooms = V::Undef;
    let mut v_names = V::Undef;
    let mut v_reply = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 2 /*   */), &rt::lower(&rt::str(&{ let o10 = rt::get(&{ let o12 = v_understood.clone(); if rt::truthy(&o12) { o12 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* clean */))?; if rt::truthy(&o10) { o10 } else { rt::k(K + 0 /*  */).clone() } }))?)?, rt::k(K + 2 /*   */))?;
    v_mushrooms = rt::method(&rt::g(n::G__MUSHROOM_WORDS), "search", &[v_said.clone()], &[])?;
    if rt::truthy(&rt::method(&rt::g(n::G__BROWN_SAFE_ASKS), "search", &[v_said.clone()], &[])?) {
        return Ok(if rt::truthy(&v_mushrooms) { rt::g(n::G__MUSHROOM_SAFE) } else { rt::g(n::G__BROWN_SAFE) });
    }
    if rt::truthy(&v_mushrooms) {
        return Ok(rt::g(n::G__MUSHROOM_BROWN));
    }
    'l14: for x13 in rt::iter(&rt::g(n::G__BROWN_KINDS))? {
        let w15 = x13;
        let u15 = rt::unpack(&w15, 2)?;
        v_names = u15[0].clone();
        v_reply = u15[1].clone();
        if { let mut r16 = false;
        'g16: for x17 in rt::iter(&v_names)? {
        let v_name = x17;
        if rt::contains(&v_said, &rt::add(&rt::add(rt::k(K + 2 /*   */), &v_name)?, rt::k(K + 2 /*   */))?)? { r16 = true; break 'g16; }
        }
r16 } {
            return Ok(v_reply.clone());
        }
    }
    return Ok(rt::g(n::G__PRODUCE_BROWN));
}
static SIG__produce_brown: rt::Sig = rt::Sig { name: "_produce_brown", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when a crowd line is about the food: what it is, or what the food has to do.
pub fn _about_the_food(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_words = V::Undef;
    v_line = rt::add(&rt::add(rt::k(K + 2 /*   */), &rt::lower(&rt::join(rt::k(K + 2 /*   */), { let mut l18: Vec<V> = Vec::new();
    for x19 in rt::iter(&{ let o20 = rt::get(&v_understood, rt::k(K + 9 /* words */))?; if rt::truthy(&o20) { o20 } else { rt::k(K + 8).clone() } })? {
    let v_word = x19;
    l18.push(rt::str(&v_word));
    }
l18 })?)?)?, rt::k(K + 2 /*   */))?;
    v_words = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 10 /* [a-z']+ */).clone(), v_line.clone()], &[])?], &[])?;
    if rt::meets(&v_words, &rt::g(n::G__FOOD_IN_LINE))? {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__OUR_OWN), "search", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_PRONOUN_HELD), "search", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__FOOD_JOB), "search", &[v_line.clone()], &[])?) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 11 /* \\b(?:people|guests|heads|crowd|everyone)\\b */).clone(), v_line.clone()], &[])?))));
}
static SIG__about_the_food: rt::Sig = rt::Sig { name: "_about_the_food", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// What to put out at a wake: food people can take with one hand.
pub fn _wake_food(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    return Ok(rt::k(K + 12).clone());
}
static SIG__wake_food: rt::Sig = rt::Sig { name: "_wake_food", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Keeping a buffet hot or cold, and how far ahead it can be made.
pub fn _buffet_holding(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    v_line = rt::add(&rt::add(rt::k(K + 2 /*   */), &rt::lower(&rt::join(rt::k(K + 2 /*   */), { let mut l21: Vec<V> = Vec::new();
    for x22 in rt::iter(&{ let o23 = rt::get(&v_understood, rt::k(K + 9 /* words */))?; if rt::truthy(&o23) { o23 } else { rt::k(K + 8).clone() } })? {
    let v_word = x22;
    l21.push(rt::str(&v_word));
    }
l21 })?)?)?, rt::k(K + 2 /*   */))?;
    if rt::truthy(&rt::method(&rt::g(n::G__AHEAD), "search", &[v_line.clone()], &[])?) {
        return Ok(rt::k(K + 13).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__COLD_HELD), "search", &[v_line.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__HOT_HELD), "search", &[v_line.clone()], &[])?)) {
        return Ok(rt::k(K + 14).clone());
    }
    return Ok(rt::k(K + 15).clone());
}
static SIG__buffet_holding: rt::Sig = rt::Sig { name: "_buffet_holding", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Whether the line rules the food out for somebody who is not the person typing.
pub fn _about_someone_else(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_SOMEONE_ELSE), "search", &[self::_clean(&[v_understood.clone()])?], &[])?)));
}
static SIG__about_someone_else: rt::Sig = rt::Sig { name: "_about_someone_else", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the food the line names is one it is growing rather than one it has in.
pub fn _a_crop_not_a_larder(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::b(B::set, &[self::_said_words(&[v_understood.clone()])?], &[])?;
    if !rt::meets(&v_words, &rt::g(n::G__GROWING_WORD))? {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_meal_asked(&[v_understood.clone()])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__a_crop_not_a_larder: rt::Sig = rt::Sig { name: "_a_crop_not_a_larder", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _clean(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(rt::lower(&rt::str(&{ let o24 = rt::get(&{ let o26 = v_understood.clone(); if rt::truthy(&o26) { o26 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* clean */))?; if rt::truthy(&o24) { o24 } else { rt::k(K + 0 /*  */).clone() } }))?);
}
static SIG__clean: rt::Sig = rt::Sig { name: "_clean", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _said_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    v_words = { let o27 = rt::get(&{ let o29 = v_understood.clone(); if rt::truthy(&o29) { o29 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* words */))?; if rt::truthy(&o27) { o27 } else { rt::k(K + 8).clone() } };
    return Ok(V::list({ let mut l30: Vec<V> = Vec::new();
    for x31 in rt::iter(&v_words)? {
    let v_word = x31;
    l30.push(crate::knowledge::cooking::_fold(&[v_word.clone()])?);
    }
l30 }));
}
static SIG__said_words: rt::Sig = rt::Sig { name: "_said_words", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The time a line gives ("20 mins", "half an hour", "an hour and a half"), in minutes.
pub fn minutes_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_found = V::Undef;
    v_text = rt::add(&rt::add(rt::k(K + 2 /*   */), &self::_clean(&[v_understood.clone()])?)?, rt::k(K + 2 /*   */))?;
    'l33: for x32 in rt::iter(rt::k(K + 16))? {
        let w34 = x32;
        let u34 = rt::unpack(&w34, 2)?;
        v_pattern = u34[0].clone();
        v_unit = u34[1].clone();
        v_found = rt::b(B::re_search, &[v_pattern.clone(), v_text.clone()], &[])?;
        if rt::truthy(&v_found) {
            return Ok(rt::mul(&rt::b(B::int, &[rt::method(&v_found, "group", &[V::Int(1)], &[])?], &[])?, &v_unit)?);
        }
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 17 /* \\bhalf an hour\\b */).clone(), v_text.clone()], &[])?) {
        return Ok(V::Int(30));
    }
    return Ok(V::None);
}
static SIG_minutes_said: rt::Sig = rt::Sig { name: "minutes_said", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The named foods this line only wants more or less of, and so is not stock of.
pub fn _the_foods_wanted_more_or_less(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said_clean = a[0].clone();
    let mut v_named = a[1].clone();
    let mut v_wished = V::Undef;
    let mut v_found = V::Undef;
    let mut v_word = V::Undef;
    let mut v_name = V::Undef;
    let mut v_ending = V::Undef;
    if !rt::truthy(&v_named) {
        return Ok(rt::b(B::set, &[], &[])?);
    }
    v_wished = rt::b(B::set, &[], &[])?;
    'l37: for x35 in rt::iter(&rt::method(&rt::g(n::G_A_WISH_FOR_A_FOOD), "finditer", &[{ let o36 = v_said_clean.clone(); if rt::truthy(&o36) { o36 } else { rt::k(K + 0 /*  */).clone() } }], &[])?)? {
        v_found = x35;
        v_word = rt::method(&rt::method(&v_found, "group", &[V::Int(2)], &[])?, "strip", &[rt::k(K + 18 /* ,. */).clone()], &[])?;
        v_name = rt::get(&rt::g(n::G__INGREDIENT_WORDS), &v_word)?;
        if rt::is_none(&v_name) {
            'l39: for x38 in rt::iter(rt::k(K + 19))? {
                v_ending = x38;
                v_name = rt::get(&rt::g(n::G__INGREDIENT_WORDS), &rt::add(&crate::knowledge::cooking::_fold(&[v_word.clone()])?, &v_ending)?)?;
                if !rt::is_none(&v_name) {
                    break 'l39;
                }
            }
        }
        if rt::contains(&v_named, &v_name)? {
            let _ = rt::method(&v_wished, "add", &[v_name.clone()], &[])?;
        }
    }
    return Ok(v_wished.clone());
}
static SIG__the_foods_wanted_more_or_less: rt::Sig = rt::Sig { name: "_the_foods_wanted_more_or_less", params: &["said_clean", "named"], positional: 2, vararg: false, kwarg: false };

/// The named foods this line says it wants more of, which a later dish is picked from.
///
/// Only "more": "i want to eat less bread" is a food to keep out of the dish, and a toastie for
/// someone cutting down on bread is the wish answered backwards.
pub fn _the_foods_wanted_more(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said_clean = a[0].clone();
    let mut v_named = a[1].clone();
    let mut v_more = V::Undef;
    let mut v_found = V::Undef;
    let mut v_word = V::Undef;
    let mut v_name = V::Undef;
    let mut v_ending = V::Undef;
    if !rt::truthy(&v_named) {
        return Ok(rt::b(B::set, &[], &[])?);
    }
    v_more = rt::b(B::set, &[], &[])?;
    'l42: for x40 in rt::iter(&rt::method(&rt::g(n::G_A_WISH_FOR_A_FOOD), "finditer", &[{ let o41 = v_said_clean.clone(); if rt::truthy(&o41) { o41 } else { rt::k(K + 0 /*  */).clone() } }], &[])?)? {
        v_found = x40;
        if !rt::contains(rt::k(K + 20), &rt::method(&v_found, "group", &[V::Int(1)], &[])?)? {
            continue 'l42;
        }
        v_word = rt::method(&rt::method(&v_found, "group", &[V::Int(2)], &[])?, "strip", &[rt::k(K + 18 /* ,. */).clone()], &[])?;
        v_name = rt::get(&rt::g(n::G__INGREDIENT_WORDS), &v_word)?;
        if rt::is_none(&v_name) {
            'l44: for x43 in rt::iter(rt::k(K + 19))? {
                v_ending = x43;
                v_name = rt::get(&rt::g(n::G__INGREDIENT_WORDS), &rt::add(&crate::knowledge::cooking::_fold(&[v_word.clone()])?, &v_ending)?)?;
                if !rt::is_none(&v_name) {
                    break 'l44;
                }
            }
        }
        if rt::contains(&v_named, &v_name)? {
            let _ = rt::method(&v_more, "add", &[v_name.clone()], &[])?;
        }
    }
    return Ok(v_more.clone());
}
static SIG__the_foods_wanted_more: rt::Sig = rt::Sig { name: "_the_foods_wanted_more", params: &["said_clean", "named"], positional: 2, vararg: false, kwarg: false };

/// What this line says about the meal, read on top of the plan already in `old`.
///
/// Only the things a cook would keep: the food named and ruled out, the time there is, whether
/// it has to be meat-free, who is coming, and whether it has to be simple. Everything else in
/// the line belongs to the answer and not to the plan.
pub fn wants(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_old = a[1].clone();
    let mut v_context = V::Undef;
    let mut v_words = V::Undef;
    let mut v_said_clean = V::Undef;
    let mut v_named = V::Undef;
    let mut v_refused = V::Undef;
    let mut v_name = V::Undef;
    let mut v_wished = V::Undef;
    let mut v_fancy = V::Undef;
    let mut v_have = V::Undef;
    let mut v_avoid = V::Undef;
    let mut v_limit = V::Undef;
    let mut v_meat = V::Undef;
    let mut v_foodish = V::Undef;
    let mut v_sweet = V::Undef;
    v_context = { let mut d45 = rt::Dict::default();
    for x46 in rt::iter(&rt::method(&{ let o48 = v_old.clone(); if rt::truthy(&o48) { o48 } else { V::dict(rt::Dict::default()) } }, "items", &[], &[])?)? {
    let u49 = rt::unpack(&x46, 2)?;
    let v_key = u49[0].clone();
    let v_value = u49[1].clone();
    let (a45, b45) = (v_key.clone(), if rt::isa(&v_value, &[B::list]) { rt::b(B::list, &[v_value.clone()], &[])? } else { v_value.clone() });
    rt::dict_put(&mut d45, a45, b45)?;
    }
V::dict(d45) };
    v_words = rt::b(B::set, &[self::_said_words(&[v_understood.clone()])?], &[])?;
    v_said_clean = self::_clean(&[v_understood.clone()])?;
    v_named = rt::b(B::list, &[crate::knowledge::cooking::ingredients(&[v_understood.clone()])?], &[])?;
    v_refused = rt::b(B::list, &[crate::knowledge::cooking::negated_ingredients(&[v_understood.clone()])?], &[])?;
    if (rt::meets(&v_words, &rt::g(n::G_ALLERGY_WORDS))? || { let mut r50 = false;
    'g50: for x51 in rt::iter(&rt::g(n::G_ALLERGY_PHRASES))? {
    let v_phrase = x51;
    if rt::contains(&v_said_clean, &v_phrase)? { r50 = true; break 'g50; }
    }
r50 }) {
        'l53: for x52 in rt::iter(&v_named)? {
            v_name = x52;
            if !rt::contains(&v_refused, &v_name)? {
                let _ = rt::method(&v_refused, "append", &[v_name.clone()], &[])?;
            }
        }
    }
    if rt::truthy(&self::_refuses(&[v_understood.clone()])?) {
        'l55: for x54 in rt::iter(&v_named)? {
            v_name = x54;
            if !rt::contains(&v_refused, &v_name)? {
                let _ = rt::method(&v_refused, "append", &[v_name.clone()], &[])?;
            }
        }
    }
    v_wished = self::_the_foods_wanted_more_or_less(&[v_said_clean.clone(), v_named.clone()])?;
    if rt::truthy(&v_wished) {
        v_fancy = V::None;
        'l57: for x56 in rt::iter(&rt::b(B::sorted, &[self::_the_foods_wanted_more(&[v_said_clean.clone(), v_named.clone()])?], &[])?)? {
            v_name = x56;
            v_fancy = rt::method(&v_context, "setdefault", &[rt::k(K + 21 /* fancy */).clone(), V::list(vec![])], &[])?;
            if !rt::contains(&v_fancy, &v_name)? {
                let _ = rt::method(&v_fancy, "append", &[v_name.clone()], &[])?;
            }
        }
    }
    'l59: for x58 in rt::iter(&v_named)? {
        v_name = x58;
        if (rt::contains(&v_refused, &v_name)? || rt::contains(&v_wished, &v_name)?) {
            continue 'l59;
        }
        v_have = rt::method(&v_context, "setdefault", &[rt::k(K + 22 /* have */).clone(), V::list(vec![])], &[])?;
        if !rt::contains(&v_have, &v_name)? {
            let _ = rt::method(&v_have, "append", &[v_name.clone()], &[])?;
        }
    }
    'l61: for x60 in rt::iter(&v_refused)? {
        v_name = x60;
        v_avoid = rt::method(&v_context, "setdefault", &[rt::k(K + 23 /* avoid */).clone(), V::list(vec![])], &[])?;
        if !rt::contains(&v_avoid, &v_name)? {
            let _ = rt::method(&v_avoid, "append", &[v_name.clone()], &[])?;
        }
    }
    if (rt::truthy(&rt::get(&v_context, rt::k(K + 22 /* have */))?) && { let mut r62 = false;
    'g62: for x63 in rt::iter(&rt::g(n::G_ONLY_PHRASES))? {
    let v_phrase = x63;
    if rt::contains(&v_said_clean, &v_phrase)? { r62 = true; break 'g62; }
    }
r62 }) {
        let w64 = V::Bool(true);
        rt::set_index(&v_context, rt::k(K + 24 /* only */), w64)?;
    }
    v_limit = self::minutes_said(&[v_understood.clone()])?;
    if !rt::is_none(&v_limit) {
        let w65 = v_limit.clone();
        rt::set_index(&v_context, rt::k(K + 25 /* limit */), w65)?;
    }
    if (rt::meets(&v_words, &rt::g(n::G_VEG_WORDS))? || { let mut r66 = false;
    'g66: for x67 in rt::iter(&rt::g(n::G_MEAT_FREE_PHRASES))? {
    let v_phrase = x67;
    if rt::contains(&self::_clean(&[v_understood.clone()])?, &v_phrase)? { r66 = true; break 'g66; }
    }
r66 }) {
        let w68 = V::Bool(true);
        rt::set_index(&v_context, rt::k(K + 26 /* veg */), w68)?;
    }
    if { let mut r69 = false;
    'g69: for x70 in rt::iter(&rt::g(n::G_DAIRY_FREE_PHRASES))? {
    let v_phrase = x70;
    if rt::contains(&v_said_clean, &v_phrase)? { r69 = true; break 'g69; }
    }
r69 } {
        v_avoid = rt::method(&v_context, "setdefault", &[rt::k(K + 23 /* avoid */).clone(), V::list(vec![])], &[])?;
        'l72: for x71 in rt::iter(&rt::g(n::G_DAIRY_FOODS))? {
            v_name = x71;
            if !rt::contains(&v_avoid, &v_name)? {
                let _ = rt::method(&v_avoid, "append", &[v_name.clone()], &[])?;
            }
        }
    }
    if rt::contains(&v_words, rt::k(K + 27 /* vegan */))? {
        let w73 = V::Bool(true);
        rt::set_index(&v_context, rt::k(K + 27 /* vegan */), w73)?;
    }
    if rt::truthy(&rt::method(&rt::g(n::G_CROWD_PHRASE), "search", &[v_said_clean.clone()], &[])?) {
        let w74 = V::Bool(true);
        rt::set_index(&v_context, rt::k(K + 28 /* crowd */), w74)?;
    }
    if ((rt::truthy(&rt::get(&v_context, rt::k(K + 26 /* veg */))?) || rt::truthy(&rt::get(&v_context, rt::k(K + 27 /* vegan */))?)) && !rt::truthy(&rt::get(&v_context, rt::k(K + 22 /* have */))?) && (!rt::truthy(&rt::get(&v_context, rt::k(K + 28 /* crowd */))?) || rt::truthy(&self::_meal_asked(&[v_understood.clone()])?))) {
        let w75 = V::Bool(true);
        rt::set_index(&v_context, rt::k(K + 29 /* diet */), w75)?;
    }
    if (rt::truthy(&rt::get(&v_context, rt::k(K + 26 /* veg */))?) && rt::truthy(&rt::get(&v_context, rt::k(K + 22 /* have */))?)) {
        v_meat = V::list({ let mut l76: Vec<V> = Vec::new();
        for x77 in rt::iter(&rt::index(&v_context, rt::k(K + 22 /* have */))?)? {
        let v_name = x77;
        if !rt::contains(&rt::g(n::G_MEAT_NAMES), &v_name)? { continue; }
        l76.push(v_name.clone());
        }
l76 });
        if rt::truthy(&v_meat) {
            let w80 = V::list({ let mut l78: Vec<V> = Vec::new();
            for x79 in rt::iter(&rt::index(&v_context, rt::k(K + 22 /* have */))?)? {
            let v_name = x79;
            if !!rt::contains(&rt::g(n::G_MEAT_NAMES), &v_name)? { continue; }
            l78.push(v_name.clone());
            }
l78 });
            rt::set_index(&v_context, rt::k(K + 22 /* have */), w80)?;
            if !rt::truthy(&rt::index(&v_context, rt::k(K + 22 /* have */))?) {
                let _ = rt::method(&v_context, "pop", &[rt::k(K + 22 /* have */).clone(), V::None], &[])?;
                let w81 = V::Bool(true);
                rt::set_index(&v_context, rt::k(K + 29 /* diet */), w81)?;
            }
        }
    }
    v_foodish = V::Bool((rt::meets(&v_words, &rt::g(n::G_DINNER_WORDS))? || rt::truthy(&crate::knowledge::cooking::ingredients(&[v_understood.clone()])?) || { let mut r84 = false;
    'g84: for x85 in rt::iter(&rt::g(n::G_COMING_FOR))? {
    let v_phrase = x85;
    if rt::contains(&self::_clean(&[v_understood.clone()])?, &v_phrase)? { r84 = true; break 'g84; }
    }
r84 }));
    v_said_clean = self::_clean(&[v_understood.clone()])?;
    if (rt::truthy(&v_foodish) && ((rt::truthy(&rt::call(&rt::g(n::G__occasion), &[v_said_clean.clone()], &[])?) && { let mut r86 = false;
    'g86: for x87 in rt::iter(&rt::g(n::G_MENU_PHRASES))? {
    let v_phrase = x87;
    if rt::contains(&v_said_clean, &v_phrase)? { r86 = true; break 'g86; }
    }
r86 }) || rt::truthy(&rt::method(&rt::g(n::G_CROWD_PHRASE), "search", &[v_said_clean.clone()], &[])?) || rt::meets(&v_words, &rt::g(n::G_BIG_DAYS))? || (rt::meets(&v_words, &rt::g(n::G_PEOPLE_WORDS))? && { let mut r88 = false;
    'g88: for x89 in rt::iter(&rt::g(n::G_COMING_FOR))? {
    let v_phrase = x89;
    if rt::contains(&v_said_clean, &v_phrase)? { r88 = true; break 'g88; }
    }
r88 }) || (rt::meets(&v_words, &rt::g(n::G_EVENT_WORDS))? && { let mut r90 = false;
    'g90: for x91 in rt::iter(&rt::g(n::G_COOKING_FOR))? {
    let v_phrase = x91;
    if rt::contains(&v_said_clean, &v_phrase)? { r90 = true; break 'g90; }
    }
r90 }))) {
        let w92 = V::Bool(true);
        rt::set_index(&v_context, rt::k(K + 30 /* occasion */), w92)?;
    }
    if (rt::meets(&v_words, &rt::g(n::G_LIMIT_WORDS))? || { let mut r93 = false;
    'g93: for x94 in rt::iter(&rt::g(n::G_SIMPLE_PHRASES))? {
    let v_phrase = x94;
    if rt::contains(&v_said_clean, &v_phrase)? { r93 = true; break 'g93; }
    }
r93 }) {
        let w95 = V::Bool(true);
        rt::set_index(&v_context, rt::k(K + 31 /* simple */), w95)?;
    }
    if rt::meets(&v_words, &rt::g(n::G_HEAT_WORDS))? {
        if rt::truthy(&self::_a_taste_ruled_out(&[v_said_clean.clone()])?) {
            let w96 = V::Bool(true);
            rt::set_index(&v_context, rt::k(K + 32 /* no_heat */), w96)?;
            v_avoid = rt::method(&v_context, "setdefault", &[rt::k(K + 23 /* avoid */).clone(), V::list(vec![])], &[])?;
            'l98: for x97 in rt::iter(&rt::g(n::G_HEAT_INGREDIENTS))? {
                v_name = x97;
                if !rt::contains(&v_avoid, &v_name)? {
                    let _ = rt::method(&v_avoid, "append", &[v_name.clone()], &[])?;
                }
            }
        } else {
            let w99 = V::Bool(true);
            rt::set_index(&v_context, rt::k(K + 33 /* heat */), w99)?;
        }
    }
    v_sweet = V::Bool((rt::meets(&v_words, &rt::g(n::G_SWEET_WORDS))? || { let mut r102 = false;
    'g102: for x103 in rt::iter(&rt::g(n::G_SWEET_PHRASES))? {
    let v_phrase = x103;
    if rt::contains(&self::_clean(&[v_understood.clone()])?, &v_phrase)? { r102 = true; break 'g102; }
    }
r102 }));
    if (rt::truthy(&v_sweet) && !rt::truthy(&crate::knowledge::cooking::ingredients(&[v_understood.clone()])?)) {
        let w104 = V::Bool(true);
        rt::set_index(&v_context, rt::k(K + 34 /* sweet */), w104)?;
        let _ = rt::method(&v_context, "pop", &[rt::k(K + 22 /* have */).clone(), V::None], &[])?;
    }
    if (rt::meets(&v_words, &rt::g(n::G_DISLIKE_WORDS))? && rt::meets(&v_words, &rt::bit_or(&rt::g(n::G_GREEN_WORDS), &rt::const_set(rt::k(K + 35), true))?)?) {
        let w105 = V::Bool(true);
        rt::set_index(&v_context, rt::k(K + 36 /* no_green */), w105)?;
    }
    return Ok(v_context.clone());
}
static SIG_wants: rt::Sig = rt::Sig { name: "wants", params: &["understood", "old"], positional: 2, vararg: false, kwarg: false };

/// Whether a dish or an idea is allowed by the plan's refusals.
pub fn _fits(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_names = a[0].clone();
    let mut v_context = a[1].clone();
    v_names = rt::b(B::set, &[v_names.clone()], &[])?;
    if rt::meets(&v_names, &rt::b(B::set, &[{ let o106 = rt::get(&v_context, rt::k(K + 23 /* avoid */))?; if rt::truthy(&o106) { o106 } else { rt::k(K + 8).clone() } }], &[])?)? {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::get(&v_context, rt::k(K + 26 /* veg */))?) && rt::meets(&v_names, &rt::g(n::G_MEAT_NAMES))?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::get(&v_context, rt::k(K + 36 /* no_green */))?) && rt::meets(&v_names, &rt::g(n::G_GREEN_NAMES))?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::get(&v_context, rt::k(K + 32 /* no_heat */))?) && rt::meets(&v_names, &rt::b(B::set, &[rt::g(n::G_HEAT_INGREDIENTS)], &[])?)?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__fits: rt::Sig = rt::Sig { name: "_fits", params: &["names", "context"], positional: 2, vararg: false, kwarg: false };

/// Whether the dish's own words break a refusal: pasta with parmesan is not "no cheese".
pub fn _text_conflict(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_dish = a[0].clone();
    let mut v_context = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_name = V::Undef;
    let mut v_word = V::Undef;
    v_text = rt::lower(&{ let o107 = rt::get(&v_dish, rt::k(K + 37 /* text */))?; if rt::truthy(&o107) { o107 } else { rt::k(K + 0 /*  */).clone() } })?;
    'l110: for x108 in rt::iter(&{ let o109 = rt::get(&v_context, rt::k(K + 23 /* avoid */))?; if rt::truthy(&o109) { o109 } else { rt::k(K + 8).clone() } })? {
        v_name = x108;
        'l112: for x111 in rt::iter(&rt::method(&rt::g(n::G_AVOID_TEXT), "get", &[v_name.clone(), V::tuple(vec![v_name.clone()])], &[])?)? {
            v_word = x111;
            if rt::contains(&v_text, &v_word)? {
                return Ok(V::Bool(true));
            }
        }
    }
    if (rt::truthy(&rt::get(&v_context, rt::k(K + 27 /* vegan */))?) && { let mut r113 = false;
    'g113: for x114 in rt::iter(&rt::g(n::G_VEGAN_BAD))? {
    let v_word = x114;
    if rt::contains(&v_text, &v_word)? { r113 = true; break 'g113; }
    }
r113 }) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG__text_conflict: rt::Sig = rt::Sig { name: "_text_conflict", params: &["dish", "context"], positional: 2, vararg: false, kwarg: false };

/// The longest a dish may take for this plan: the number they said, or "quick" as twenty.
pub fn _quick_limit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_context = a[0].clone();
    if rt::truthy(&rt::get(&v_context, rt::k(K + 25 /* limit */))?) {
        return Ok(rt::index(&v_context, rt::k(K + 25 /* limit */))?);
    }
    return Ok(if rt::truthy(&rt::get(&v_context, rt::k(K + 31 /* simple */))?) { rt::g(n::G_QUICK_MINUTES) } else { V::None });
}
static SIG__quick_limit: rt::Sig = rt::Sig { name: "_quick_limit", params: &["context"], positional: 1, vararg: false, kwarg: false };

pub fn _quick_enough(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_minutes = a[0].clone();
    let mut v_context = a[1].clone();
    let mut v_limit = V::Undef;
    v_limit = self::_quick_limit(&[v_context.clone()])?;
    return Ok(V::Bool(!(rt::truthy(&v_limit) && rt::truthy(&v_minutes) && rt::gt(&v_minutes, &v_limit)?)));
}
static SIG__quick_enough: rt::Sig = rt::Sig { name: "_quick_enough", params: &["minutes", "context"], positional: 2, vararg: false, kwarg: false };

/// How well a dish answers the plan: what it uses, what it leaves over, and the time.
pub fn _score(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_dish = a[0].clone();
    let mut v_context = a[1].clone();
    let mut v_have = V::Undef;
    let mut v_uses = V::Undef;
    let mut v_minutes = V::Undef;
    let mut v_score = V::Undef;
    let mut v_limit = V::Undef;
    let mut v_text = V::Undef;
    v_have = rt::b(B::set, &[{ let o115 = rt::get(&v_context, rt::k(K + 22 /* have */))?; if rt::truthy(&o115) { o115 } else { rt::k(K + 8).clone() } }], &[])?;
    v_uses = rt::b(B::set, &[rt::index(&v_dish, rt::k(K + 38 /* uses */))?], &[])?;
    v_minutes = rt::get(&rt::g(n::G_MINUTES), &rt::index(&v_dish, rt::k(K + 39 /* id */))?)?;
    v_score = rt::sub(&rt::mul(&V::int(rt::len(&rt::bit_and(&v_uses, &v_have)?)?), &V::Int(4))?, &rt::mul(&V::int(rt::len(&rt::sub(&v_have, &v_uses)?)?), &V::Int(3))?)?;
    if !rt::is_none(&v_minutes) {
        let z116 = rt::floor_div(&v_minutes, &V::Int(25))?;
        rt::isub(&mut v_score, &z116)?;
        v_limit = self::_quick_limit(&[v_context.clone()])?;
        if (rt::truthy(&v_limit) && rt::gt(&v_minutes, &v_limit)?) {
            let z117 = V::Int(6);
            rt::isub(&mut v_score, &z117)?;
        }
    }
    if (rt::truthy(&rt::get(&v_context, rt::k(K + 31 /* simple */))?) && !rt::is_none(&v_minutes)) {
        let z118 = rt::floor_div(&rt::b(B::max, &[V::Int(0), rt::sub(&v_minutes, &V::Int(20))?], &[])?, &V::Int(5))?;
        rt::isub(&mut v_score, &z118)?;
    }
    if (rt::truthy(&v_have) && rt::le(&v_have, &v_uses)?) {
        let z119 = V::Int(4);
        rt::iadd(&mut v_score, &z119)?;
    }
    if rt::truthy(&v_have) {
        let z120 = V::int(rt::len(&rt::sub(&rt::sub(&v_uses, &v_have)?, &rt::g(n::G_STAPLES))?)?);
        rt::isub(&mut v_score, &z120)?;
    } else {
        let z121 = rt::mul(&V::int(rt::len(&v_uses)?), &V::Int(2))?;
        rt::isub(&mut v_score, &z121)?;
    }
    if (rt::truthy(&rt::get(&v_context, rt::k(K + 30 /* occasion */))?) && rt::contains(&rt::g(n::G_THIN), &rt::index(&v_dish, rt::k(K + 39 /* id */))?)?) {
        let z122 = V::Int(6);
        rt::isub(&mut v_score, &z122)?;
    }
    if (rt::truthy(&rt::get(&v_context, rt::k(K + 30 /* occasion */))?) && rt::contains(&rt::g(n::G_FOR_ONE), &rt::index(&v_dish, rt::k(K + 39 /* id */))?)?) {
        let z123 = V::Int(10);
        rt::isub(&mut v_score, &z123)?;
    }
    if rt::truthy(&rt::get(&v_context, rt::k(K + 33 /* heat */))?) {
        v_text = rt::lower(&{ let o124 = rt::get(&v_dish, rt::k(K + 37 /* text */))?; if rt::truthy(&o124) { o124 } else { rt::k(K + 0 /*  */).clone() } })?;
        let z125 = if { let mut r126 = false;
        'g126: for x127 in rt::iter(&rt::g(n::G_HEAT_IN_TEXT))? {
        let v_word = x127;
        if rt::contains(&v_text, &v_word)? { r126 = true; break 'g126; }
        }
r126 } { V::Int(6) } else { V::Int(-2) };
        rt::iadd(&mut v_score, &z125)?;
    }
    if (rt::truthy(&rt::get(&v_context, rt::k(K + 30 /* occasion */))?) && rt::contains(&rt::g(n::G_CROWD_DISHES), &rt::index(&v_dish, rt::k(K + 39 /* id */))?)?) {
        let z128 = V::Int(8);
        rt::iadd(&mut v_score, &z128)?;
        if rt::ge(&{ let o129 = v_minutes.clone(); if rt::truthy(&o129) { o129 } else { V::Int(0) } }, &V::Int(30))? {
            let z130 = V::Int(4);
            rt::iadd(&mut v_score, &z130)?;
        } else {
            if rt::is_none(&rt::get(&v_context, rt::k(K + 25 /* limit */))?) {
                let z131 = V::Int(2);
                rt::isub(&mut v_score, &z131)?;
            }
        }
    }
    return Ok(v_score.clone());
}
static SIG__score: rt::Sig = rt::Sig { name: "_score", params: &["dish", "context"], positional: 2, vararg: false, kwarg: false };

/// The meal idea for the same ingredient, for a plan that has to be quick.
///
/// The pantry line is the shortest thing the table can say about an ingredient and it is what
/// most lines want, but a roast takes forty minutes: when the line asked for something quick
/// and the pantry line is slower than that, the meal idea for the same food is the twenty-
/// minute one ("cut it into strips and fry it").
pub fn _meal_idea_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_name = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_names = V::Undef;
    let mut v_idea = V::Undef;
    if !rt::contains(&rt::g(n::G_PANTRY), &v_name)? {
        return Ok(V::None);
    }
    v_words = rt::bit_or(&rt::b(B::set, &[rt::index(&rt::index(&rt::g(n::G_PANTRY), &v_name)?, &V::Int(0))?], &[])?, &rt::set(vec![v_name.clone()])?)?;
    'l133: for x132 in rt::iter(&rt::g(n::G_MEAL_IDEAS))? {
        let w134 = x132;
        let u134 = rt::unpack(&w134, 2)?;
        v_names = u134[0].clone();
        v_idea = u134[1].clone();
        if rt::meets(&v_words, &rt::b(B::set, &[v_names.clone()], &[])?)? {
            return Ok(v_idea.clone());
        }
    }
    return Ok(V::None);
}
static SIG__meal_idea_for: rt::Sig = rt::Sig { name: "_meal_idea_for", params: &["name"], positional: 1, vararg: false, kwarg: false };

/// One-ingredient ideas for what is in the plan, in the order the plan mentions it.
pub fn _ideas(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_context = a[0].clone();
    let mut v_limit = a[1].clone();
    let mut v_out = V::Undef;
    let mut v_have = V::Undef;
    let mut v_quick = V::Undef;
    let mut v_name = V::Undef;
    let mut v_idea = V::Undef;
    let mut v_faster = V::Undef;
    v_out = V::list(vec![]);
    v_have = rt::b(B::list, &[{ let o135 = rt::get(&v_context, rt::k(K + 22 /* have */))?; if rt::truthy(&o135) { o135 } else { rt::k(K + 8).clone() } }], &[])?;
    v_quick = if rt::truthy(&v_limit) { self::_quick_limit(&[v_context.clone()])? } else { V::None };
    'l137: for x136 in rt::iter(&rt::b(B::reversed, &[v_have.clone()], &[])?)? {
        v_name = x136;
        if (!rt::contains(&rt::g(n::G_PANTRY), &v_name)? || !rt::truthy(&self::_fits(&[V::tuple(vec![v_name.clone()]), v_context.clone()])?)) {
            continue 'l137;
        }
        v_idea = rt::index(&rt::index(&rt::g(n::G_PANTRY), &v_name)?, &V::Int(1))?;
        if (rt::truthy(&v_quick) && rt::gt(&{ let o138 = rt::get(&rt::g(n::G_PANTRY_MINUTES), &v_name)?; if rt::truthy(&o138) { o138 } else { V::Int(0) } }, &v_quick)?) {
            v_faster = self::_meal_idea_for(&[v_name.clone()])?;
            if rt::truthy(&v_faster) {
                v_idea = v_faster.clone();
            } else {
                if rt::truthy(&v_limit) {
                    continue 'l137;
                }
            }
        }
        if (rt::truthy(&crate::knowledge::cooking::_mentions(&[v_idea.clone(), { let o139 = rt::get(&v_context, rt::k(K + 23 /* avoid */))?; if rt::truthy(&o139) { o139 } else { rt::k(K + 8).clone() } }])?) || rt::truthy(&self::_text_conflict(&[{ let mut d140 = rt::Dict::default();
rt::dict_put(&mut d140, rt::k(K + 37 /* text */).clone(), v_idea.clone())?;
V::dict(d140) }, v_context.clone()])?)) {
            continue 'l137;
        }
        let _ = rt::method(&v_out, "append", &[V::tuple(vec![v_name.clone(), v_idea.clone()])], &[])?;
    }
    return Ok(v_out.clone());
}
static SIG__ideas: rt::Sig = rt::Sig { name: "_ideas", params: &["context", "limit"], positional: 2, vararg: false, kwarg: false };

/// An answer for the plan, or None when the plan has nothing to work with.
///
/// A dish that uses most of what is in the kitchen comes first; with nothing named, or nothing
/// the dishes cover, the one-ingredient ideas for what is in the plan come next. A dish or idea
/// the bot has already offered is passed over so the next line gets something new.
pub fn plan_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_context = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_skip = a[2].clone();
    let mut v_ideas = V::Undef;
    let mut v_offered = V::Undef;
    let mut v_skip_ids = V::Undef;
    let mut v_scored = V::Undef;
    let mut v_dish = V::Undef;
    let mut v_have = V::Undef;
    if !rt::truthy(&v_context) {
        return Ok(V::None);
    }
    if (!rt::truthy(&rt::get(&v_context, rt::k(K + 22 /* have */))?) && rt::truthy(&rt::get(&v_context, rt::k(K + 21 /* fancy */))?)) {
        v_context = rt::b(B::dict, &[v_context.clone()], &[("have", rt::b(B::list, &[rt::index(&v_context, rt::k(K + 21 /* fancy */))?], &[])?)])?;
    }
    if rt::truthy(&rt::get(&v_context, rt::k(K + 24 /* only */))?) {
        v_ideas = self::_ideas(&[v_context.clone(), V::Bool((rt::truthy(&rt::get(&v_context, rt::k(K + 25 /* limit */))?) || rt::truthy(&rt::get(&v_context, rt::k(K + 31 /* simple */))?)))])?;
        if rt::truthy(&v_ideas) {
            return Ok(rt::join(rt::k(K + 2 /*   */), { let mut l141: Vec<V> = Vec::new();
            for x142 in rt::iter(&rt::slice(&v_ideas, &V::None, &V::Int(2), &V::None)?)? {
            let u143 = rt::unpack(&x142, 2)?;
            let v__ = u143[0].clone();
            let v_idea = u143[1].clone();
            l141.push(v_idea.clone());
            }
l141 })?);
        }
    }
    v_offered = { let o144 = rt::get(&v_context, rt::k(K + 40 /* offered */))?; if rt::truthy(&o144) { o144 } else { rt::k(K + 8).clone() } };
    v_skip_ids = rt::bit_or(&rt::b(B::set, &[v_skip.clone()], &[])?, &rt::b(B::set, &[if rt::isa(&v_offered, &[B::list, B::tuple, B::set]) { v_offered.clone() } else { rt::k(K + 8).clone() }], &[])?)?;
    v_scored = V::list(vec![]);
    'l146: for x145 in rt::iter(&rt::g(n::G_DISHES))? {
        v_dish = x145;
        if (rt::contains(&v_skip_ids, &rt::index(&v_dish, rt::k(K + 39 /* id */))?)? || !rt::truthy(&self::_fits(&[rt::index(&v_dish, rt::k(K + 38 /* uses */))?, v_context.clone()])?)) {
            continue 'l146;
        }
        if !rt::is(&V::Bool(rt::contains(&rt::g(n::G_SWEET_DISHES), &rt::index(&v_dish, rt::k(K + 39 /* id */))?)?), &V::Bool(rt::truthy(&rt::get(&v_context, rt::k(K + 34 /* sweet */))?))) {
            continue 'l146;
        }
        v_have = rt::b(B::set, &[{ let o147 = rt::get(&v_context, rt::k(K + 22 /* have */))?; if rt::truthy(&o147) { o147 } else { rt::k(K + 8).clone() } }], &[])?;
        if (!rt::truthy(&v_have) && !rt::truthy(&rt::get(&v_context, rt::k(K + 34 /* sweet */))?) && !rt::truthy(&rt::get(&v_context, rt::k(K + 29 /* diet */))?)) {
            continue 'l146;
        }
        if (rt::truthy(&v_have) && !rt::meets(&rt::b(B::set, &[rt::index(&v_dish, rt::k(K + 38 /* uses */))?], &[])?, &v_have)?) {
            continue 'l146;
        }
        if (rt::truthy(&v_have) && rt::truthy(&rt::sub(&rt::sub(&rt::b(B::set, &[rt::index(&v_dish, rt::k(K + 38 /* uses */))?], &[])?, &v_have)?, &rt::g(n::G_STAPLES))?)) {
            continue 'l146;
        }
        if (rt::truthy(&rt::get(&v_context, rt::k(K + 25 /* limit */))?) || rt::truthy(&rt::get(&v_context, rt::k(K + 31 /* simple */))?)) {
            if !rt::truthy(&self::_quick_enough(&[rt::get(&rt::g(n::G_MINUTES), &rt::index(&v_dish, rt::k(K + 39 /* id */))?)?, v_context.clone()])?) {
                continue 'l146;
            }
        }
        if (rt::truthy(&rt::get(&v_context, rt::k(K + 36 /* no_green */))?) && { let mut r148 = false;
        'g148: for x149 in rt::iter(&rt::g(n::G_GREEN_IN_TEXT))? {
        let v_word = x149;
        if rt::contains(&rt::lower(&rt::index(&v_dish, rt::k(K + 37 /* text */))?)?, &v_word)? { r148 = true; break 'g148; }
        }
r148 }) {
            continue 'l146;
        }
        if (rt::truthy(&rt::get(&v_context, rt::k(K + 32 /* no_heat */))?) && { let mut r150 = false;
        'g150: for x151 in rt::iter(&rt::g(n::G_HEAT_IN_TEXT))? {
        let v_word = x151;
        if rt::contains(&rt::lower(&rt::index(&v_dish, rt::k(K + 37 /* text */))?)?, &v_word)? { r150 = true; break 'g150; }
        }
r150 }) {
            continue 'l146;
        }
        if rt::truthy(&self::_text_conflict(&[v_dish.clone(), v_context.clone()])?) {
            continue 'l146;
        }
        let _ = rt::method(&v_scored, "append", &[V::tuple(vec![self::_score(&[v_dish.clone(), v_context.clone()])?, v_dish.clone()])], &[])?;
    }
    if rt::truthy(&v_scored) {
        let _ = rt::method(&v_scored, "sort", &[], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["pair"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
        let _depth = rt::enter()?;
        let mut v_pair = a[0].clone();
        Ok(rt::neg(&rt::index(&v_pair, &V::Int(0))?)?)
}) })])?;
        if (!rt::is_none(&v_memory) && rt::isa(&rt::get(&v_memory, rt::k(K + 41 /* meal */))?, &[B::dict])) {
            let _ = rt::method(&rt::method(&rt::index(&v_memory, rt::k(K + 41 /* meal */))?, "setdefault", &[rt::k(K + 40 /* offered */).clone(), V::list(vec![])], &[])?, "append", &[rt::index(&rt::index(&rt::index(&v_scored, &V::Int(0))?, &V::Int(1))?, rt::k(K + 39 /* id */))?], &[])?;
        }
        return Ok(self::_with_heat(&[rt::index(&rt::index(&rt::index(&v_scored, &V::Int(0))?, &V::Int(1))?, rt::k(K + 37 /* text */))?, v_context.clone()])?);
    }
    v_ideas = self::_ideas(&[v_context.clone(), V::Bool(true)])?;
    if !rt::truthy(&v_ideas) {
        v_ideas = self::_ideas(&[v_context.clone(), V::Bool(false)])?;
    }
    if rt::truthy(&v_ideas) {
        return Ok(rt::join(rt::k(K + 2 /*   */), { let mut l152: Vec<V> = Vec::new();
        for x153 in rt::iter(&rt::slice(&v_ideas, &V::None, &V::Int(2), &V::None)?)? {
        let u154 = rt::unpack(&x153, 2)?;
        let v__ = u154[0].clone();
        let v_idea = u154[1].clone();
        l152.push(v_idea.clone());
        }
l152 })?);
    }
    return Ok(V::None);
}
static SIG_plan_reply: rt::Sig = rt::Sig { name: "plan_reply", params: &["context", "memory", "skip"], positional: 3, vararg: false, kwarg: false };

/// True when the line refuses the heat rather than asking for it.
///
/// "and the kids wont eat anything spicy" is the same words as "something spicy" to the heat
/// flag, and the dish on the table came back with chilli put into it. "its not spicy enough" is
/// the other way round - the line wants more - so a taste word followed by "enough" is a wish
/// even with "not" in front of it.
pub fn _a_taste_ruled_out(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_pattern = V::Undef;
    let mut v_found = V::Undef;
    let mut v_after = V::Undef;
    'l156: for x155 in rt::iter(&V::tuple(vec![rt::g(n::G__TASTE_RULED_OUT), rt::g(n::G__HOT_FOOD_RULED_OUT)]))? {
        v_pattern = x155;
        'l159: for x157 in rt::iter(&rt::method(&v_pattern, "finditer", &[{ let o158 = v_said.clone(); if rt::truthy(&o158) { o158 } else { rt::k(K + 0 /*  */).clone() } }], &[])?)? {
            v_found = x157;
            v_after = rt::lower(&rt::slice(&{ let o160 = v_said.clone(); if rt::truthy(&o160) { o160 } else { rt::k(K + 0 /*  */).clone() } }, &rt::method(&v_found, "end", &[], &[])?, &rt::add(&rt::method(&v_found, "end", &[], &[])?, &V::Int(12))?, &V::None)?)?;
            if rt::truthy(&rt::method(&rt::strip(&v_after)?, "startswith", &[rt::k(K + 42 /* enough */).clone()], &[])?) {
                continue 'l159;
            }
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_taste_ruled_out: rt::Sig = rt::Sig { name: "_a_taste_ruled_out", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The dish, with the heat asked for put into it when its own words have none.
pub fn _with_heat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_context = a[1].clone();
    let mut v_lowered = V::Undef;
    if (!rt::truthy(&rt::get(&v_context, rt::k(K + 33 /* heat */))?) || rt::truthy(&rt::get(&v_context, rt::k(K + 32 /* no_heat */))?)) {
        return Ok(v_text.clone());
    }
    v_lowered = rt::lower(&{ let o161 = v_text.clone(); if rt::truthy(&o161) { o161 } else { rt::k(K + 0 /*  */).clone() } })?;
    if { let mut r162 = false;
    'g162: for x163 in rt::iter(&rt::g(n::G_HEAT_IN_TEXT))? {
    let v_word = x163;
    if rt::contains(&v_lowered, &v_word)? { r162 = true; break 'g162; }
    }
r162 } {
        return Ok(v_text.clone());
    }
    return Ok(rt::add(&rt::method(&v_text, "rstrip", &[], &[])?, rt::k(K + 43))?);
}
static SIG__with_heat: rt::Sig = rt::Sig { name: "_with_heat", params: &["text", "context"], positional: 2, vararg: false, kwarg: false };

/// The plan still in force, or None once the conversation has moved on.
pub fn plan_recent(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_plan = V::Undef;
    let mut v_turns = V::Undef;
    v_plan = rt::get(&{ let o165 = v_memory.clone(); if rt::truthy(&o165) { o165 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 41 /* meal */))?;
    if !rt::isa(&v_plan, &[B::dict]) {
        return Ok(V::None);
    }
    v_turns = { let o166 = rt::get(&{ let o168 = v_memory.clone(); if rt::truthy(&o168) { o168 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 44 /* turns */))?; if rt::truthy(&o166) { o166 } else { V::list(vec![]) } };
    if rt::gt(&rt::sub(&V::int(rt::len(&v_turns)?), &rt::b(B::int, &[{ let o169 = rt::get(&v_plan, rt::k(K + 45 /* turn */))?; if rt::truthy(&o169) { o169 } else { V::Int(0) } }], &[])?)?, &rt::g(n::G_PLAN_LAPSE))? {
        return Ok(V::None);
    }
    return Ok(v_plan.clone());
}
static SIG_plan_recent: rt::Sig = rt::Sig { name: "plan_recent", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// What the bot said last, so a dish already on the table is not put there twice.
pub fn _last_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    v_turns = { let o170 = rt::get(&{ let o172 = v_memory.clone(); if rt::truthy(&o172) { o172 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 44 /* turns */))?; if rt::truthy(&o170) { o170 } else { V::list(vec![]) } };
    if !rt::truthy(&v_turns) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(rt::str(&{ let o173 = rt::get(&{ let o175 = rt::index(&v_turns, &V::Int(-1))?; if rt::truthy(&o175) { o175 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 46 /* bot */))?; if rt::truthy(&o173) { o173 } else { rt::k(K + 0 /*  */).clone() } }));
}
static SIG__last_reply: rt::Sig = rt::Sig { name: "_last_reply", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// What of this line to keep for the next short reply to narrow, or None.
///
/// The plan is written from any line about cooking that says something a cook would keep, and
/// it is forgotten after a couple of turns about something else, so "how long do I roast a
/// chicken" two turns after a dinner plan is not answered with a sausage traybake.
pub fn remembered(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_plan = V::Undef;
    let mut v_words = V::Undef;
    let mut v_said = V::Undef;
    let mut v_topic = V::Undef;
    let mut v_food = V::Undef;
    let mut v_stocked = V::Undef;
    let mut v_wish = V::Undef;
    let mut v_asking_with_food = V::Undef;
    let mut v_asking_how = V::Undef;
    let mut v_new = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_last_ask = V::Undef;
    let mut v_merged = V::Undef;
    let mut v_offered = V::Undef;
    let mut v_said_last = V::Undef;
    let mut v_dish = V::Undef;
    let mut v_allergies = V::Undef;
    let mut v_gone = V::Undef;
    let mut v_left = V::Undef;
    let mut v_avoid = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::None);
    }
    if rt::contains(rt::k(K + 47), &rt::get(&v_understood, rt::k(K + 48 /* kind */))?)? {
        return Ok(V::None);
    }
    if rt::truthy(&crate::knowledge::lookup::says_it_has_gone_off(&[rt::get(&v_understood, rt::k(K + 1 /* clean */))?])?) {
        return Ok(V::None);
    }
    v_plan = self::plan_recent(&[v_memory.clone()])?;
    v_words = rt::b(B::set, &[self::_said_words(&[v_understood.clone()])?], &[])?;
    v_said = self::_clean(&[v_understood.clone()])?;
    v_topic = rt::get(&v_understood, rt::k(K + 49 /* topic_own */))?;
    if (rt::meets(&v_words, &rt::g(n::G_PET_WORDS))? && !rt::truthy(&v_plan)) {
        return Ok(V::None);
    }
    if (!rt::truthy(&v_plan) && rt::truthy(&self::_a_crop_not_a_larder(&[v_understood.clone()])?)) {
        return Ok(V::None);
    }
    v_food = V::Bool((rt::contains(rt::k(K + 50), &v_topic)? || rt::meets(&v_words, &rt::g(n::G_DINNER_WORDS))? || rt::truthy(&crate::knowledge::cooking::ingredients(&[v_understood.clone()])?) || rt::truthy(&crate::knowledge::cooking::negated_ingredients(&[v_understood.clone()])?)));
    if (!rt::truthy(&v_food) && !rt::truthy(&v_plan)) {
        return Ok(V::None);
    }
    v_stocked = V::Bool(((rt::truthy(&crate::knowledge::cooking::ingredients(&[v_understood.clone()])?) || rt::truthy(&crate::knowledge::cooking::negated_ingredients(&[v_understood.clone()])?)) && rt::eq_str(&rt::get(&v_understood, rt::k(K + 48 /* kind */))?, "statement") && { let mut r178 = false;
    'g178: for x179 in rt::iter(&rt::g(n::G_STOCK_PHRASES))? {
    let v_phrase = x179;
    if rt::contains(&v_said, &v_phrase)? { r178 = true; break 'g178; }
    }
r178 }));
    v_wish = V::Bool(rt::truthy(&self::_the_foods_wanted_more(&[v_said.clone(), rt::b(B::list, &[crate::knowledge::cooking::ingredients(&[v_understood.clone()])?], &[])?])?));
    v_asking_with_food = V::Bool((rt::truthy(&crate::knowledge::cooking::ingredients(&[v_understood.clone()])?) && { let mut r182 = false;
    'g182: for x183 in rt::iter(&rt::g(n::G_NEW_MEAL_PHRASES))? {
    let v_phrase = x183;
    if rt::contains(&self::_clean(&[v_understood.clone()])?, &v_phrase)? { r182 = true; break 'g182; }
    }
r182 }));
    v_asking_how = V::Bool(({ let mut r184 = false;
    'g184: for x185 in rt::iter(&rt::g(n::G_METHOD_PHRASES))? {
    let v_phrase = x185;
    if rt::contains(&v_said, &v_phrase)? { r184 = true; break 'g184; }
    }
r184 } && rt::eq(&V::int(rt::len(&crate::knowledge::cooking::ingredients(&[v_understood.clone()])?)?), &V::Int(1)) && !rt::meets(&v_words, &rt::g(n::G_EVENT_WORDS))? && !rt::truthy(&rt::method(&rt::g(n::G_CROWD_PHRASE), "search", &[v_said.clone()], &[])?)));
    if (!rt::truthy(&v_plan) && (rt::meets(&v_words, &rt::g(n::G_TECHNIQUE_WORDS))? || rt::truthy(&v_asking_how) || (!rt::truthy(&self::_meal_asked(&[v_understood.clone()])?) && !rt::truthy(&v_stocked) && !rt::truthy(&v_asking_with_food) && !rt::truthy(&v_wish)))) {
        return Ok(V::None);
    }
    v_new = self::wants(&[v_understood.clone(), V::None])?;
    v_kept = { let mut d186 = rt::Dict::default();
    for x187 in rt::iter(&rt::g(n::G_PLAN_KEYS))? {
    let v_key = x187;
    if !rt::contains(&v_new, &v_key)? { continue; }
    let (a186, b186) = (v_key.clone(), rt::index(&v_new, &v_key)?);
    rt::dict_put(&mut d186, a186, b186)?;
    }
V::dict(d186) };
    if rt::truthy(&rt::get(&v_new, rt::k(K + 21 /* fancy */))?) {
        let w188 = rt::index(&v_new, rt::k(K + 21 /* fancy */))?;
        rt::set_index(&v_kept, rt::k(K + 21 /* fancy */), w188)?;
    }
    if (!rt::truthy(&v_kept) && !rt::truthy(&v_food)) {
        return Ok(V::None);
    }
    if (!rt::truthy(&v_plan) && rt::truthy(&v_kept) && rt::le(&rt::b(B::set, &[v_kept.clone()], &[])?, &rt::const_set(rt::k(K + 52), false))?) {
        v_last_ask = rt::b(B::set, &[rt::split(&rt::lower(&rt::str(&{ let o189 = rt::get(&{ let o191 = rt::index(&{ let o193 = rt::get(&v_memory, rt::k(K + 44 /* turns */))?; if rt::truthy(&o193) { o193 } else { V::list(vec![V::dict(rt::Dict::default())]) } }, &V::Int(-1))?; if rt::truthy(&o191) { o191 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 53 /* user */))?; if rt::truthy(&o189) { o189 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
        if !rt::meets(&v_last_ask, &rt::g(n::G_DINNER_WORDS))? {
            return Ok(V::None);
        }
    }
    if (!rt::truthy(&v_plan) && !rt::truthy(&v_kept) && !rt::eq_str(&rt::get(&v_understood, rt::k(K + 48 /* kind */))?, "question")) {
        return Ok(V::None);
    }
    if (rt::truthy(&v_plan) && rt::truthy(&rt::get(&v_plan, rt::k(K + 22 /* have */))?) && rt::truthy(&self::_asks_about_a_food_it_has_not_got(&[v_understood.clone(), v_plan.clone()])?)) {
        return Ok(v_plan.clone());
    }
    v_merged = self::wants(&[v_understood.clone(), v_plan.clone()])?;
    let _ = rt::method(&v_merged, "setdefault", &[rt::k(K + 55 /* started */).clone(), V::int(rt::len(&{ let o194 = rt::get(&v_memory, rt::k(K + 44 /* turns */))?; if rt::truthy(&o194) { o194 } else { V::list(vec![]) } })?)], &[])?;
    let w196 = V::int(rt::len(&{ let o195 = rt::get(&v_memory, rt::k(K + 44 /* turns */))?; if rt::truthy(&o195) { o195 } else { V::list(vec![]) } })?);
    rt::set_index(&v_merged, rt::k(K + 45 /* turn */), w196)?;
    v_offered = V::list({ let mut l197: Vec<V> = Vec::new();
    for x198 in rt::iter(&{ let o199 = rt::get(&v_merged, rt::k(K + 40 /* offered */))?; if rt::truthy(&o199) { o199 } else { rt::k(K + 8).clone() } })? {
    let v_name = x198;
    if !rt::isa(&v_name, &[B::str]) { continue; }
    l197.push(v_name.clone());
    }
l197 });
    v_said_last = self::_last_reply(&[v_memory.clone()])?;
    if rt::truthy(&v_said_last) {
        'l201: for x200 in rt::iter(&rt::g(n::G_DISHES))? {
            v_dish = x200;
            if (!rt::contains(&v_offered, &rt::index(&v_dish, rt::k(K + 39 /* id */))?)? && rt::contains(&v_said_last, &rt::index(&v_dish, rt::k(K + 37 /* text */))?)?) {
                let _ = rt::method(&v_offered, "append", &[rt::index(&v_dish, rt::k(K + 39 /* id */))?], &[])?;
            }
        }
    }
    if rt::truthy(&v_offered) {
        let w202 = rt::slice(&v_offered, &V::Int(-4), &V::None, &V::None)?;
        rt::set_index(&v_merged, rt::k(K + 40 /* offered */), w202)?;
    }
    v_allergies = self::_allergy_names(&[v_memory.clone()])?;
    if rt::truthy(&v_allergies) {
        v_gone = V::list({ let mut l203: Vec<V> = Vec::new();
        for x204 in rt::iter(&{ let o205 = rt::get(&v_merged, rt::k(K + 22 /* have */))?; if rt::truthy(&o205) { o205 } else { rt::k(K + 8).clone() } })? {
        let v_name = x204;
        if !rt::truthy(&self::_is_allergy_food(&[v_name.clone(), v_allergies.clone()])?) { continue; }
        l203.push(v_name.clone());
        }
l203 });
        if rt::truthy(&v_gone) {
            v_left = V::list({ let mut l206: Vec<V> = Vec::new();
            for x207 in rt::iter(&{ let o208 = rt::get(&v_merged, rt::k(K + 22 /* have */))?; if rt::truthy(&o208) { o208 } else { rt::k(K + 8).clone() } })? {
            let v_name = x207;
            if !!rt::contains(&v_gone, &v_name)? { continue; }
            l206.push(v_name.clone());
            }
l206 });
            if rt::truthy(&v_left) {
                let w209 = v_left.clone();
                rt::set_index(&v_merged, rt::k(K + 22 /* have */), w209)?;
            } else {
                let _ = rt::method(&v_merged, "pop", &[rt::k(K + 22 /* have */).clone(), V::None], &[])?;
            }
            v_avoid = rt::b(B::list, &[{ let o210 = rt::get(&v_merged, rt::k(K + 23 /* avoid */))?; if rt::truthy(&o210) { o210 } else { rt::k(K + 8).clone() } }], &[])?;
            let _ = rt::method(&v_avoid, "extend", &[rt::generator({ let mut l211: Vec<V> = Vec::new();
            for x212 in rt::iter(&v_gone)? {
            let v_name = x212;
            if !!rt::contains(&v_avoid, &v_name)? { continue; }
            l211.push(v_name.clone());
            }
l211 })], &[])?;
            let w213 = v_avoid.clone();
            rt::set_index(&v_merged, rt::k(K + 23 /* avoid */), w213)?;
        }
    }
    return Ok(v_merged.clone());
}
static SIG_remembered: rt::Sig = rt::Sig { name: "remembered", params: &["understood", "memory"], positional: 2, vararg: false, kwarg: false };

/// The foods the person has said they cannot eat, as the memory lane keeps them.
pub fn _allergy_names(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_user = V::Undef;
    v_user = { let o215 = rt::get(&{ let o217 = v_memory.clone(); if rt::truthy(&o217) { o217 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 53 /* user */))?; if rt::truthy(&o215) { o215 } else { V::dict(rt::Dict::default()) } };
    return Ok(V::list({ let mut l218: Vec<V> = Vec::new();
    for x219 in rt::iter(&{ let o220 = rt::get(&v_user, rt::k(K + 56 /* allergies */))?; if rt::truthy(&o220) { o220 } else { rt::k(K + 8).clone() } })? {
    let v_name = x219;
    if !rt::truthy(&rt::strip(&rt::str(&v_name))?) { continue; }
    l218.push(rt::lower(&rt::str(&v_name))?);
    }
l218 }));
}
static SIG__allergy_names: rt::Sig = rt::Sig { name: "_allergy_names", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Whether a food is one of the allergies, allowing for "peanut" and "peanuts".
pub fn _is_allergy_food(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_name = a[0].clone();
    let mut v_allergies = a[1].clone();
    let mut v_folded = V::Undef;
    let mut v_stem = V::Undef;
    v_folded = crate::knowledge::cooking::_fold(&[rt::str(&v_name)])?;
    v_stem = rt::slice(&v_folded, &V::None, &V::Int(4), &V::None)?;
    return Ok(V::Bool((rt::truthy(&v_stem) && { let mut r223 = false;
    'g223: for x224 in rt::iter(&v_allergies)? {
    let v_allergy = x224;
    if !rt::ge(&V::int(rt::len(&v_allergy)?), &V::Int(4))? { continue; }
    if (rt::contains(&rt::slice(&v_allergy, &V::None, &V::Int(4), &V::None)?, &v_stem)? || rt::contains(&v_folded, &rt::slice(&v_allergy, &V::None, &V::Int(4), &V::None)?)?) { r223 = true; break 'g223; }
    }
r223 })));
}
static SIG__is_allergy_food: rt::Sig = rt::Sig { name: "_is_allergy_food", params: &["name", "allergies"], positional: 2, vararg: false, kwarg: false };

/// Whether this line asks about a food of its own rather than narrowing the dish.
pub fn _asks_about_a_food_it_has_not_got(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_plan = a[1].clone();
    let mut v_named = V::Undef;
    let mut v_said = V::Undef;
    v_named = V::list({ let mut l225: Vec<V> = Vec::new();
    for x226 in rt::iter(&crate::knowledge::cooking::ingredients(&[v_understood.clone()])?)? {
    let v_name = x226;
    if !!rt::contains(&{ let o227 = rt::get(&v_plan, rt::k(K + 22 /* have */))?; if rt::truthy(&o227) { o227 } else { rt::k(K + 8).clone() } }, &v_name)? { continue; }
    l225.push(v_name.clone());
    }
l225 });
    if (!rt::eq(&V::int(rt::len(&v_named)?), &V::Int(1)) || rt::meets(&rt::b(B::set, &[v_named.clone()], &[])?, &rt::b(B::set, &[{ let o228 = rt::get(&v_plan, rt::k(K + 23 /* avoid */))?; if rt::truthy(&o228) { o228 } else { rt::k(K + 8).clone() } }], &[])?)?) {
        return Ok(V::Bool(false));
    }
    if rt::meets(&rt::b(B::set, &[self::_said_words(&[v_understood.clone()])?], &[])?, &rt::g(n::G_DINNER_WORDS))? {
        return Ok(V::Bool(false));
    }
    v_said = self::_clean(&[v_understood.clone()])?;
    if { let mut r229 = false;
    'g229: for x230 in rt::iter(&rt::g(n::G__ABOUT_A_FOOD))? {
    let v_phrase = x230;
    if rt::contains(&v_said, &v_phrase)? { r229 = true; break 'g229; }
    }
r229 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_ABSENCE), "search", &[v_said.clone()], &[])?)));
}
static SIG__asks_about_a_food_it_has_not_got: rt::Sig = rt::Sig { name: "_asks_about_a_food_it_has_not_got", params: &["understood", "plan"], positional: 2, vararg: false, kwarg: false };

/// The plan a short line adds to, or None when the line is not narrowing one.
///
/// Everything a line has to be to continue a plan is checked here once, so the first line of a
/// conversation ("whats a quick dinner for two kids who wont eat anything green") and the fifth
/// ("and quick") are read the same way. A question about how to cook something, a swap of one
/// ingredient for another, a yes-or-no about the pan and a meal question of its own are all
/// somebody else's answer, never a narrowing of this one.
pub fn _narrowing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_plan = a[1].clone();
    let mut v_longest = a[2].clone();
    let mut v_words = V::Undef;
    let mut v_said = V::Undef;
    let mut v_own = V::Undef;
    let mut v_narrowed = V::Undef;
    let mut v_new = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_pointed = V::Undef;
    let mut v_asking = V::Undef;
    v_words = rt::b(B::set, &[self::_said_words(&[v_understood.clone()])?], &[])?;
    if (!rt::truthy(&v_words) || rt::gt(&V::int(rt::len(&v_words)?), &v_longest)?) {
        return Ok(V::None);
    }
    if rt::contains(rt::k(K + 57), &rt::get(&v_understood, rt::k(K + 48 /* kind */))?)? {
        return Ok(V::None);
    }
    v_said = self::_clean(&[v_understood.clone()])?;
    v_own = rt::get(&v_understood, rt::k(K + 49 /* topic_own */))?;
    if (!rt::contains(rt::k(K + 58), &v_own)? && !rt::truthy(&crate::knowledge::cooking::ingredients(&[v_understood.clone()])?)) {
        v_narrowed = V::Bool({ let mut r231 = false;
        'g231: for x232 in rt::iter(&rt::g(n::G_PLAN_KEYS))? {
        let v_key = x232;
        if !!rt::eq_str(&v_key, "simple") { continue; }
        if rt::contains(&self::wants(&[v_understood.clone(), V::None])?, &v_key)? { r231 = true; break 'g231; }
        }
r231 });
        if !(rt::truthy(&v_plan) && (rt::truthy(&v_narrowed) || rt::contains(&self::wants(&[v_understood.clone(), V::None])?, rt::k(K + 25 /* limit */))?)) {
            return Ok(V::None);
        }
    }
    if (rt::le(&v_words, &rt::g(n::G_CHATTER))? && !rt::meets(&v_words, &rt::g(n::G_DINNER_WORDS))?) {
        return Ok(V::None);
    }
    if { let mut r233 = false;
    'g233: for x234 in rt::iter(&rt::g(n::G_SWAP_PHRASES))? {
    let v_phrase = x234;
    if rt::contains(&v_said, &v_phrase)? { r233 = true; break 'g233; }
    }
r233 } {
        return Ok(V::None);
    }
    if { let mut r235 = false;
    'g235: for x236 in rt::iter(&rt::g(n::G_WITH_PHRASES))? {
    let v_phrase = x236;
    if rt::contains(&v_said, &v_phrase)? { r235 = true; break 'g235; }
    }
r235 } {
        return Ok(V::None);
    }
    if rt::meets(&rt::b(B::set, &[{ let o237 = rt::get(&v_understood, rt::k(K + 59 /* asks */))?; if rt::truthy(&o237) { o237 } else { rt::k(K + 8).clone() } }], &[])?, &rt::const_set(rt::k(K + 60), true))? {
        return Ok(V::None);
    }
    if (rt::meets(&v_words, &rt::g(n::G_TECHNIQUE_WORDS))? && rt::is_none(&self::minutes_said(&[v_understood.clone()])?)) {
        return Ok(V::None);
    }
    if rt::contains(&rt::b(B::set, &[{ let o238 = rt::get(&v_understood, rt::k(K + 59 /* asks */))?; if rt::truthy(&o238) { o238 } else { rt::k(K + 8).clone() } }], &[])?, rt::k(K + 61 /* yesno */))? {
        if (rt::truthy(&crate::knowledge::cooking::ingredients(&[v_understood.clone()])?) || rt::meets(&v_words, &rt::const_set(rt::k(K + 62), true))?) {
            return Ok(V::None);
        }
    }
    if (rt::truthy(&crate::knowledge::cooking::ingredients(&[v_understood.clone()])?) && { let mut r239 = false;
    'g239: for x240 in rt::iter(&rt::g(n::G_NEW_MEAL_PHRASES))? {
    let v_phrase = x240;
    if rt::contains(&v_said, &v_phrase)? { r239 = true; break 'g239; }
    }
r239 }) {
        return Ok(V::None);
    }
    if (rt::meets(&v_words, &rt::g(n::G_BAKING_WORDS))? && !rt::meets(&v_words, &rt::const_set(rt::k(K + 63), true))?) {
        return Ok(V::None);
    }
    if { let mut r241 = false;
    'g241: for x242 in rt::iter(&rt::g(n::G_SAID_PHRASES))? {
    let v_phrase = x242;
    if rt::contains(&v_said, &v_phrase)? { r241 = true; break 'g241; }
    }
r241 } {
        return Ok(V::None);
    }
    if (rt::meets(&v_words, &rt::g(n::G_PERSON_WORDS))? && rt::meets(&v_words, &rt::g(n::G_TASTE_WORDS))? && !rt::meets(&v_words, &rt::g(n::G_DINNER_WORDS))? && rt::is_none(&self::minutes_said(&[v_understood.clone()])?)) {
        return Ok(V::None);
    }
    v_new = self::wants(&[v_understood.clone(), V::None])?;
    if (rt::truthy(&rt::get(&v_new, rt::k(K + 33 /* heat */))?) && rt::truthy(&rt::get(&{ let o244 = v_plan.clone(); if rt::truthy(&o244) { o244 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 34 /* sweet */))?)) {
        return Ok(V::None);
    }
    v_kept = V::Bool({ let mut r245 = false;
    'g245: for x246 in rt::iter(&rt::g(n::G_PLAN_KEYS))? {
    let v_key = x246;
    if !!rt::eq_str(&v_key, "simple") { continue; }
    if rt::contains(&v_new, &v_key)? { r245 = true; break 'g245; }
    }
r245 });
    v_kept = { let o252 = v_kept.clone(); if rt::truthy(&o252) { o252 } else { { let o251 = V::Bool(rt::contains(&v_new, rt::k(K + 25 /* limit */))?); if rt::truthy(&o251) { o251 } else { { let o250 = V::Bool(rt::meets(&v_words, &rt::g(n::G_LIMIT_WORDS))?); if rt::truthy(&o250) { o250 } else { { let o249 = V::Bool(rt::contains(&v_new, rt::k(K + 33 /* heat */))?); if rt::truthy(&o249) { o249 } else { V::Bool({ let mut r247 = false;
    'g247: for x248 in rt::iter(&rt::g(n::G_SIMPLE_PHRASES))? {
    let v_phrase = x248;
    if rt::contains(&v_said, &v_phrase)? { r247 = true; break 'g247; }
    }
r247 }) } } } } } } } };
    v_asked = { let o256 = V::Bool(rt::meets(&v_words, &rt::g(n::G_DINNER_WORDS))?); if rt::truthy(&o256) { o256 } else { { let o253 = V::Bool({ let mut r254 = false;
    'g254: for x255 in rt::iter(&rt::g(n::G_MEAL_PHRASES))? {
    let v_phrase = x255;
    if !!rt::contains(&rt::g(n::G_BARE_MEAL_NOUNS), &v_phrase)? { continue; }
    if rt::contains(&v_said, &v_phrase)? { r254 = true; break 'g254; }
    }
r254 }); if rt::truthy(&o253) { o253 } else { self::_the_bare_ideas_are_about_food(&[v_understood.clone(), v_said.clone()])? } } } };
    v_pointed = V::Bool({ let mut r257 = false;
    'g257: for x258 in rt::iter(&rt::g(n::G_PLAN_KEYS))? {
    let v_key = x258;
    if rt::truthy(&rt::get(&{ let o260 = v_plan.clone(); if rt::truthy(&o260) { o260 } else { V::dict(rt::Dict::default()) } }, &v_key)?) { r257 = true; break 'g257; }
    }
r257 });
    v_asking = V::Bool((rt::eq_str(&rt::get(&v_understood, rt::k(K + 48 /* kind */))?, "question") || rt::truthy(&rt::get(&v_understood, rt::k(K + 59 /* asks */))?)));
    if (!rt::truthy(&v_kept) && !(rt::truthy(&v_asked) && rt::truthy(&v_pointed) && rt::truthy(&v_asking))) {
        return Ok(V::None);
    }
    return Ok(self::wants(&[v_understood.clone(), v_plan.clone()])?);
}
static SIG__narrowing: rt::Sig = rt::Sig { name: "_narrowing", params: &["understood", "plan", "longest"], positional: 3, vararg: false, kwarg: false };

/// Whether a line asking for "ideas" without a meal word is about the food on the table.
pub fn _the_bare_ideas_are_about_food(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_named = V::Undef;
    if !{ let mut r261 = false;
    'g261: for x262 in rt::iter(&rt::g(n::G_BARE_MEAL_NOUNS))? {
    let v_noun = x262;
    if rt::contains(&v_said, &v_noun)? { r261 = true; break 'g261; }
    }
r261 } {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&crate::knowledge::cooking::ingredients(&[v_understood.clone()])?) {
        return Ok(V::Bool(true));
    }
    v_named = rt::method(&rt::g(n::G_BARE_MEAL_OBJECT), "search", &[v_said.clone()], &[])?;
    if rt::is_none(&v_named) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::meets(&rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 10 /* [a-z']+ */).clone(), rt::lower(&rt::method(&v_named, "group", &[V::Int(1)], &[])?)?], &[])?], &[])?, &rt::g(n::G_THE_FOOD_IN_HAND))?));
}
static SIG__the_bare_ideas_are_about_food: rt::Sig = rt::Sig { name: "_the_bare_ideas_are_about_food", params: &["understood", "said"], positional: 2, vararg: false, kwarg: false };

/// The meal idea the last answer gave, when it was built from an ingredient and not a dish.
pub fn _idea_on_the_plate(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_plan = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_lowered = V::Undef;
    let mut v_name = V::Undef;
    let mut v_alias = V::Undef;
    v_said = self::_last_reply(&[v_memory.clone()])?;
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    v_lowered = rt::lower(&v_said)?;
    'l265: for x263 in rt::iter(&{ let o264 = rt::get(&v_plan, rt::k(K + 22 /* have */))?; if rt::truthy(&o264) { o264 } else { rt::k(K + 8).clone() } })? {
        v_name = x263;
        'l268: for x266 in rt::iter(&rt::index(&{ let o267 = rt::get(&rt::g(n::G_PANTRY), &v_name)?; if rt::truthy(&o267) { o267 } else { rt::k(K + 64).clone() } }, &V::Int(0))?)? {
            v_alias = x266;
            if rt::contains(&v_lowered, &v_alias)? {
                return Ok(v_said.clone());
            }
        }
    }
    return Ok(V::None);
}
static SIG__idea_on_the_plate: rt::Sig = rt::Sig { name: "_idea_on_the_plate", params: &["plan", "memory"], positional: 2, vararg: false, kwarg: false };

/// The dish to put forward when they leave the choice to the bot: the last one offered.
pub fn _chosen(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_plan = a[0].clone();
    let mut v_dishes = V::Undef;
    let mut v_name = V::Undef;
    let mut v_dish = V::Undef;
    v_dishes = { let mut d269 = rt::Dict::default();
    for x270 in rt::iter(&rt::g(n::G_DISHES))? {
    let v_dish = x270;
    let (a269, b269) = (rt::index(&v_dish, rt::k(K + 39 /* id */))?, v_dish.clone());
    rt::dict_put(&mut d269, a269, b269)?;
    }
V::dict(d269) };
    'l273: for x271 in rt::iter(&rt::b(B::reversed, &[rt::b(B::list, &[{ let o272 = rt::get(&v_plan, rt::k(K + 40 /* offered */))?; if rt::truthy(&o272) { o272 } else { rt::k(K + 8).clone() } }], &[])?], &[])?)? {
        v_name = x271;
        v_dish = rt::get(&v_dishes, &v_name)?;
        if (rt::truthy(&v_dish) && rt::truthy(&self::_fits(&[rt::index(&v_dish, rt::k(K + 38 /* uses */))?, v_plan.clone()])?) && !rt::truthy(&self::_text_conflict(&[v_dish.clone(), v_plan.clone()])?)) {
            return Ok(rt::index(&v_dish, rt::k(K + 37 /* text */))?);
        }
    }
    return Ok(V::None);
}
static SIG__chosen: rt::Sig = rt::Sig { name: "_chosen", params: &["plan"], positional: 1, vararg: false, kwarg: false };

/// Whether the line names an allergy, in any shape the kitchen already reads as one.
///
/// "im allergic to nuts", "she has a nut allergy", "lactose intolerant" and "they cant eat
/// dairy" all rule the food out, and the allergy answer is the one that speaks to them: "That
/// one has no nut in it anyway, so you're fine" is not a thing to say to somebody who has just
/// told you about a reaction.
pub fn _an_allergy(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = self::_clean(&[v_understood.clone()])?;
    if rt::meets(&rt::b(B::set, &[self::_said_words(&[v_understood.clone()])?], &[])?, &rt::g(n::G_ALLERGY_WORDS))? {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r274 = false;
    'g274: for x275 in rt::iter(&rt::g(n::G__A_REACTION))? {
    let v_phrase = x275;
    if rt::contains(&v_said, &v_phrase)? { r274 = true; break 'g274; }
    }
r274 }));
}
static SIG__an_allergy: rt::Sig = rt::Sig { name: "_an_allergy", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// An answer for a line that only rules something out of the dish already on the table.
///
/// "and no cheese either" after a chickpea curry does not need a new dish, and answering it from
/// the plain entry says the first answer over again as if none of it had been kept. The line has
/// to add nothing but the rule-out: a new food, a time or a pudding is a different meal.
pub fn _nothing_to_change(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_new = V::Undef;
    let mut v_plan = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_said = V::Undef;
    let mut v_names = V::Undef;
    let mut v_banned = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_theirs = V::Undef;
    let mut v_in_dish = V::Undef;
    let mut v_who = V::Undef;
    let mut v_left_out = V::Undef;
    let mut v_where = V::Undef;
    v_new = self::wants(&[v_understood.clone(), V::None])?;
    if { let mut r276 = false;
    'g276: for x277 in rt::iter(&rt::g(n::G_PLAN_KEYS))? {
    let v_key = x277;
    if !!rt::eq_str(&v_key, "avoid") { continue; }
    if rt::contains(&v_new, &v_key)? { r276 = true; break 'g276; }
    }
r276 } {
        return Ok(V::None);
    }
    v_plan = { let o279 = self::plan_recent(&[v_memory.clone()])?; if rt::truthy(&o279) { o279 } else { V::dict(rt::Dict::default()) } };
    if !rt::truthy(&rt::get(&v_plan, rt::k(K + 40 /* offered */))?) {
        return Ok(V::None);
    }
    v_kept = rt::b(B::list, &[{ let o280 = rt::get(&v_new, rt::k(K + 23 /* avoid */))?; if rt::truthy(&o280) { o280 } else { rt::k(K + 8).clone() } }], &[])?;
    v_said = self::_last_reply(&[v_memory.clone()])?;
    if (!rt::truthy(&v_kept) || !rt::truthy(&v_said)) {
        return Ok(V::None);
    }
    v_names = { let mut s281 = String::new(); rt::push_str(&mut s281, &rt::method(rt::k(K + 65 /*  or  */), "join", &[rt::slice(&v_kept, &V::None, &V::Int(2), &V::None)?], &[])?); V::from(s281) };
    if rt::truthy(&self::_an_allergy(&[v_understood.clone()])?) {
        v_banned = rt::b(B::sorted, &[crate::knowledge::cooking::_excluded(&[self::_clean(&[v_understood.clone()])?])?], &[])?;
        v_mine = V::list({ let mut l282: Vec<V> = Vec::new();
        for x283 in rt::iter(&self::_said_words(&[v_understood.clone()])?)? {
        let v_word = x283;
        if !rt::contains(&v_banned, &v_word)? { continue; }
        l282.push(v_word.clone());
        }
l282 });
        v_theirs = self::_about_someone_else(&[v_understood.clone()])?;
        v_in_dish = V::list({ let mut l284: Vec<V> = Vec::new();
        for x285 in rt::iter(&v_banned)? {
        let v_word = x285;
        if !rt::truthy(&crate::knowledge::cooking::_mentions(&[v_said.clone(), V::tuple(vec![v_word.clone()])])?) { continue; }
        l284.push(v_word.clone());
        }
l284 });
        v_who = if rt::truthy(&v_theirs) { rt::k(K + 66 /* theirs */).clone() } else { rt::k(K + 67 /* that one */).clone() };
        if rt::truthy(&v_in_dish) {
            v_left_out = rt::index(&v_in_dish, &V::Int(0))?;
            v_where = { let o286 = rt::method(rt::k(K + 65 /*  or  */), "join", &[rt::slice(&v_mine, &V::None, &V::Int(2), &V::None)?], &[])?; if rt::truthy(&o286) { o286 } else { v_left_out.clone() } };
            return Ok({ let mut s287 = String::new(); s287.push_str("The "); rt::push_str(&mut s287, &v_left_out); s287.push_str(" is where the "); rt::push_str(&mut s287, &v_where); s287.push_str(" is, so leave it out of "); rt::push_str(&mut s287, &v_who); s287.push_str(" and keep the rest the same - and read the label on anything that came in a packet before you use it."); V::from(s287) });
        }
        if rt::truthy(&v_mine) {
            return Ok({ let mut s288 = String::new(); s288.push_str("There is no "); rt::push_str(&mut s288, &rt::method(rt::k(K + 65 /*  or  */), "join", &[rt::slice(&v_mine, &V::None, &V::Int(2), &V::None)?], &[])?); s288.push_str(" in that dish as it stands, so it is safe"); rt::push_str(&mut s288, &if rt::truthy(&v_theirs) { rt::k(K + 68 /*  for them */).clone() } else { rt::k(K + 0 /*  */).clone() }); s288.push_str(" - just keep the boards and knives clean, and read the label on anything that came in a packet before you use it."); V::from(s288) });
        }
        return Ok(V::None);
    }
    if rt::truthy(&self::_about_someone_else(&[v_understood.clone()])?) {
        if rt::truthy(&crate::knowledge::cooking::_mentions(&[v_said.clone(), v_kept.clone()])?) {
            return Ok({ let mut s289 = String::new(); s289.push_str("Then make theirs without the "); rt::push_str(&mut s289, &v_names); s289.push_str(" and keep the rest the same - it works."); V::from(s289) });
        }
        return Ok({ let mut s290 = String::new(); s290.push_str("That one has no "); rt::push_str(&mut s290, &v_names); s290.push_str(" in it anyway, so theirs is fine."); V::from(s290) });
    }
    if rt::truthy(&crate::knowledge::cooking::_mentions(&[v_said.clone(), v_kept.clone()])?) {
        return Ok({ let mut s291 = String::new(); s291.push_str("Leave the "); rt::push_str(&mut s291, &v_names); s291.push_str(" out of that one and it still works."); V::from(s291) });
    }
    return Ok({ let mut s292 = String::new(); s292.push_str("That one has no "); rt::push_str(&mut s292, &v_names); s292.push_str(" in it anyway, so you're fine."); V::from(s292) });
}
static SIG__nothing_to_change: rt::Sig = rt::Sig { name: "_nothing_to_change", params: &["understood", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the line is a yes, a thanks or an echo of advice, and asks for nothing.
pub fn _only_an_acknowledgement(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::b(B::re_findall, &[rt::k(K + 10 /* [a-z']+ */).clone(), rt::lower(&{ let o293 = v_text.clone(); if rt::truthy(&o293) { o293 } else { rt::k(K + 0 /*  */).clone() } })?], &[])?;
    if (!rt::truthy(&v_words) || rt::gt(&V::int(rt::len(&v_words)?), &V::Int(7))?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r294 = true;
    'g294: for x295 in rt::iter(&v_words)? {
    let v_word = x295;
    if !rt::contains(&rt::g(n::G_ACK_WORDS), &v_word)? { r294 = false; break 'g294; }
    }
r294 }));
}
static SIG__only_an_acknowledgement: rt::Sig = rt::Sig { name: "_only_an_acknowledgement", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The next line of a cooking conversation that only narrows the dish already on the table.
pub fn follow_up(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_pointed_food = V::Undef;
    let mut v_plan = V::Undef;
    let mut v_said = V::Undef;
    let mut v_chosen = V::Undef;
    let mut v_context = V::Undef;
    let mut v_added = V::Undef;
    let mut v_answering = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_others = V::Undef;
    let mut v_offered = V::Undef;
    if rt::truthy(&crate::knowledge::lookup::says_it_has_gone_off(&[rt::get(&v_understood, rt::k(K + 1 /* clean */))?])?) {
        return Ok(V::None);
    }
    v_pointed_food = crate::knowledge::cooking::pointed_at_a_food(&[v_understood.clone(), v_memory.clone()])?;
    if rt::truthy(&v_pointed_food) {
        return Ok(v_pointed_food.clone());
    }
    v_plan = self::plan_recent(&[v_memory.clone()])?;
    if !rt::truthy(&v_plan) {
        return Ok(V::None);
    }
    v_said = self::_clean(&[v_understood.clone()])?;
    if rt::truthy(&crate::knowledge::lookup::asks_the_kinds(&[v_understood.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_only_an_acknowledgement(&[v_said.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_SUM_OF_MONEY), "search", &[v_said.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&crate::knowledge::cooking::_a_brew_not_a_dinner(&[v_said.clone()])?) {
        return Ok(V::None);
    }
    if (rt::le(&V::int(rt::len(&rt::split(&v_said)?)?), &V::Int(6))? && { let mut r296 = false;
    'g296: for x297 in rt::iter(&rt::g(n::G_PICK_PHRASES))? {
    let v_phrase = x297;
    if rt::contains(&v_said, &v_phrase)? { r296 = true; break 'g296; }
    }
r296 }) {
        v_chosen = { let o298 = self::_chosen(&[v_plan.clone()])?; if rt::truthy(&o298) { o298 } else { self::_idea_on_the_plate(&[v_plan.clone(), v_memory.clone()])? } };
        if rt::truthy(&v_chosen) {
            return Ok(v_chosen.clone());
        }
        return Ok(V::None);
    }
    if rt::ge(&rt::b(B::int, &[{ let o300 = rt::get(&v_plan, rt::k(K + 55 /* started */))?; if rt::truthy(&o300) { o300 } else { V::Int(0) } }], &[])?, &V::int(rt::len(&{ let o299 = rt::get(&v_memory, rt::k(K + 44 /* turns */))?; if rt::truthy(&o299) { o299 } else { V::list(vec![]) } })?))? {
        return Ok(V::None);
    }
    v_context = self::_narrowing(&[v_understood.clone(), v_plan.clone(), V::Int(10)])?;
    if !rt::truthy(&v_context) {
        if (rt::truthy(&rt::get(&v_plan, rt::k(K + 21 /* fancy */))?) && !rt::truthy(&rt::get(&v_plan, rt::k(K + 22 /* have */))?) && rt::truthy(&self::_a_bare_meal_ask(&[v_understood.clone()])?)) {
            return Ok(self::plan_reply(&[rt::b(B::dict, &[v_plan.clone()], &[("have", rt::b(B::list, &[rt::index(&v_plan, rt::k(K + 21 /* fancy */))?], &[])?)])?, v_memory.clone(), rt::default(n::G_plan_reply, 2)])?);
        }
        return Ok(V::None);
    }
    if (rt::truthy(&rt::get(&v_context, rt::k(K + 34 /* sweet */))?) && !(rt::truthy(&rt::get(&v_plan, rt::k(K + 22 /* have */))?) || rt::truthy(&rt::get(&v_plan, rt::k(K + 40 /* offered */))?))) {
        return Ok(V::None);
    }
    v_added = V::list({ let mut l301: Vec<V> = Vec::new();
    for x302 in rt::iter(&{ let o303 = rt::get(&v_context, rt::k(K + 22 /* have */))?; if rt::truthy(&o303) { o303 } else { rt::k(K + 8).clone() } })? {
    let v_name = x302;
    if !!rt::contains(&{ let o304 = rt::get(&v_plan, rt::k(K + 22 /* have */))?; if rt::truthy(&o304) { o304 } else { rt::k(K + 8).clone() } }, &v_name)? { continue; }
    l301.push(v_name.clone());
    }
l301 });
    if (rt::truthy(&v_added) && !(rt::truthy(&rt::get(&v_context, rt::k(K + 23 /* avoid */))?) || rt::truthy(&rt::get(&v_context, rt::k(K + 26 /* veg */))?) || rt::truthy(&rt::get(&v_context, rt::k(K + 27 /* vegan */))?))) {
        return Ok(V::None);
    }
    v_answering = v_context.clone();
    if (!rt::truthy(&rt::get(&v_context, rt::k(K + 22 /* have */))?) && rt::truthy(&rt::get(&v_context, rt::k(K + 21 /* fancy */))?)) {
        v_answering = rt::b(B::dict, &[v_context.clone()], &[("have", rt::b(B::list, &[rt::index(&v_context, rt::k(K + 21 /* fancy */))?], &[])?)])?;
    }
    v_reply = { let o305 = self::_nothing_to_change(&[v_understood.clone(), v_memory.clone()])?; if rt::truthy(&o305) { o305 } else { self::plan_reply(&[v_answering.clone(), v_memory.clone(), rt::default(n::G_plan_reply, 2)])? } };
    if rt::is_none(&v_reply) {
        return Ok(V::None);
    }
    if rt::eq(&rt::strip(&v_reply)?, &rt::strip(&rt::str(&{ let o306 = self::_last_reply(&[v_memory.clone()])?; if rt::truthy(&o306) { o306 } else { rt::k(K + 0 /*  */).clone() } }))?) {
        v_others = V::list({ let mut l307: Vec<V> = Vec::new();
        for x308 in rt::iter(&self::_ideas(&[v_answering.clone(), V::Bool(false)])?)? {
        let u309 = rt::unpack(&x308, 2)?;
        let v__ = u309[0].clone();
        let v_idea = u309[1].clone();
        if !!rt::eq(&v_idea, &v_reply) { continue; }
        l307.push(v_idea.clone());
        }
l307 });
        if rt::truthy(&v_others) {
            v_reply = rt::method(rt::k(K + 2 /*   */), "join", &[rt::slice(&v_others, &V::None, &V::Int(2), &V::None)?], &[])?;
        }
    }
    if rt::isa(&rt::get(&v_memory, rt::k(K + 41 /* meal */))?, &[B::dict]) {
        v_offered = { let o311 = rt::get(&v_context, rt::k(K + 40 /* offered */))?; if rt::truthy(&o311) { o311 } else { { let o310 = rt::get(&rt::index(&v_memory, rt::k(K + 41 /* meal */))?, rt::k(K + 40 /* offered */))?; if rt::truthy(&o310) { o310 } else { V::list(vec![]) } } } };
        let w312 = rt::slice(&rt::b(B::list, &[v_offered.clone()], &[])?, &V::Int(-4), &V::None, &V::None)?;
        rt::set_index(&v_context, rt::k(K + 40 /* offered */), w312)?;
        let w313 = v_context.clone();
        rt::set_index(&v_memory, rt::k(K + 41 /* meal */), w313)?;
    }
    return Ok(v_reply.clone());
}
static SIG_follow_up: rt::Sig = rt::Sig { name: "follow_up", params: &["understood", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether the line asks for a dinner and names nothing else: "what should i cook tonight".
///
/// A subject in the line makes it a question of its own - "what should i eat for protein" names
/// the protein - and a plan built from a wish is not what it is asking about.
pub fn _a_bare_meal_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    if (rt::truthy(&crate::knowledge::cooking::ingredients(&[v_understood.clone()])?) || rt::meets(&rt::b(B::set, &[{ let o314 = rt::get(&v_understood, rt::k(K + 59 /* asks */))?; if rt::truthy(&o314) { o314 } else { rt::k(K + 8).clone() } }], &[])?, &rt::const_set(rt::k(K + 69), true))?) {
        return Ok(V::Bool(false));
    }
    v_words = rt::b(B::set, &[self::_said_words(&[v_understood.clone()])?], &[])?;
    if (!rt::truthy(&v_words) || rt::truthy(&rt::sub(&v_words, &rt::g(n::G_BARE_MEAL_ASK_WORDS))?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::meets(&v_words, &rt::const_set(rt::k(K + 70), true))?));
}
static SIG__a_bare_meal_ask: rt::Sig = rt::Sig { name: "_a_bare_meal_ask", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Whether the line rules a food out: "they won't eat mushrooms", "she doesnt like onions".
pub fn _refuses(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    if rt::meets(&rt::b(B::set, &[self::_said_words(&[v_understood.clone()])?], &[])?, &rt::g(n::G_DISLIKE_WORDS))? {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_REFUSAL), "search", &[self::_clean(&[v_understood.clone()])?], &[])?)));
}
static SIG__refuses: rt::Sig = rt::Sig { name: "_refuses", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Is this line a meal being asked for, rather than a dish, a bake or two foods?
///
/// A line that names a dish ("an easy curry"), a bake ("a lemon drizzle") or two foods asks a
/// question the entries and the dish table answer better, so it starts no plan. So does a line
/// that asks the way to cook the one thing it names: that is the method's question.
pub fn _meal_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    v_said = self::_clean(&[v_understood.clone()])?;
    if rt::truthy(&rt::method(&rt::g(n::G_THE_WAY_TO_COOK), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_words = rt::b(B::set, &[self::_said_words(&[v_understood.clone()])?], &[])?;
    if !rt::meets(&v_words, &rt::g(n::G_MEAL_FRAME))? {
        return Ok(V::Bool(false));
    }
    if (rt::meets(&v_words, &rt::g(n::G_DISH_WORDS))? || rt::meets(&v_words, &rt::g(n::G_BAKING_WORDS))?) {
        return Ok(V::Bool(false));
    }
    if rt::meets(&v_words, &rt::const_set(rt::k(K + 71), true))? {
        return Ok(V::Bool(false));
    }
    if rt::gt(&V::int(rt::len(&crate::knowledge::cooking::ingredients(&[v_understood.clone()])?)?), &V::Int(1))? {
        return Ok(V::Bool(false));
    }
    v_said = self::_clean(&[v_understood.clone()])?;
    return Ok(V::Bool(!{ let mut r315 = false;
    'g315: for x316 in rt::iter(&rt::g(n::G_SAID_PHRASES))? {
    let v_phrase = x316;
    if rt::contains(&v_said, &v_phrase)? { r315 = true; break 'g315; }
    }
r315 }));
}
static SIG__meal_asked: rt::Sig = rt::Sig { name: "_meal_asked", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Whether the line asks a fact about the food it names instead of asking what to cook.
///
/// "is oat milk gluten free" names two things from the kitchen (oat milk and milk), so the
/// pantry table read it as "what can I make with these" and answered with a bowl of porridge;
/// the person asked a yes or no, and no dinner idea answers it. Only a question qualifies, and
/// only one that names no cooking of its own: "what can i make with chicken and rice" and
/// "is chicken and rice a good dinner" keep their meal.
pub fn asks_a_food_fact(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_said = self::_clean(&[v_understood.clone()])?;
    if (!rt::truthy(&v_said) || rt::truthy(&rt::method(&rt::g(n::G_COOK_REQUEST), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if !(rt::truthy(&rt::get(&v_understood, rt::k(K + 59 /* asks */))?) || rt::eq_str(&rt::get(&v_understood, rt::k(K + 48 /* kind */))?, "question")) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_FOOD_PROPERTY), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG_asks_a_food_fact: rt::Sig = rt::Sig { name: "asks_a_food_fact", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// A meal for the first line of a conversation when it says what the meal has to be.
///
/// "whats a quick dinner for two kids who wont eat anything green" names nothing in the kitchen
/// and asks no dish by name, so nothing else in the base can answer it: the limits it gives
/// (quick, no greens) are enough to pick a dish, and a dish beats a list of ideas.
pub fn first_plan(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_plan = V::Undef;
    let mut v_context = V::Undef;
    v_plan = self::plan_recent(&[v_memory.clone()])?;
    if (rt::truthy(&v_plan) && rt::lt(&rt::b(B::int, &[{ let o318 = rt::get(&v_plan, rt::k(K + 55 /* started */))?; if rt::truthy(&o318) { o318 } else { V::Int(0) } }], &[])?, &V::int(rt::len(&{ let o317 = rt::get(&v_memory, rt::k(K + 44 /* turns */))?; if rt::truthy(&o317) { o317 } else { V::list(vec![]) } })?))?) {
        return Ok(V::None);
    }
    v_context = self::_narrowing(&[v_understood.clone(), V::None, V::Int(14)])?;
    if !rt::truthy(&v_context) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::_meal_asked(&[v_understood.clone()])?) {
        return Ok(V::None);
    }
    if !{ let mut r319 = false;
    'g319: for x320 in rt::iter(rt::k(K + 72))? {
    let v_key = x320;
    if rt::contains(&v_context, &v_key)? { r319 = true; break 'g319; }
    }
r319 } {
        return Ok(V::None);
    }
    if rt::le(&rt::sub(&rt::b(B::set, &[v_context.clone()], &[])?, &rt::const_set(rt::k(K + 74), false))?, &rt::const_set(rt::k(K + 73), true))? {
        return Ok(V::None);
    }
    if rt::truthy(&self::_left_to_the_meal_entry(&[v_understood.clone(), v_context.clone()])?) {
        return Ok(V::None);
    }
    return Ok(self::plan_reply(&[v_context.clone(), V::None, rt::default(n::G_plan_reply, 2)])?);
}
static SIG_first_plan: rt::Sig = rt::Sig { name: "first_plan", params: &["understood", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when this module's meal entries already answer the line well.
///
/// A table of people or a birthday gets one big oven dish, and a plain "what should i cook
/// tonight" gets the ten-minute list: both are in the base, and a plan should only answer when
/// the line says something the entries cannot see.
pub fn _left_to_the_meal_entry(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_context = a[1].clone();
    let mut v_text = V::Undef;
    v_text = rt::str(&{ let o324 = rt::get(&v_understood, rt::k(K + 1 /* clean */))?; if rt::truthy(&o324) { o324 } else { rt::join(rt::k(K + 2 /*   */), { let mut l321: Vec<V> = Vec::new();
    for x322 in rt::iter(&{ let o323 = rt::get(&v_understood, rt::k(K + 9 /* words */))?; if rt::truthy(&o323) { o323 } else { V::list(vec![]) } })? {
    let v_w = x322;
    l321.push(rt::lower(&rt::str(&v_w))?);
    }
l321 })? } });
    if rt::ge(&crate::knowledge::cooking::_crowd(&[v_text.clone()])?, &V::Int(6))? {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::call(&rt::g(n::G__occasion), &[v_text.clone()], &[])?) && { let mut r325 = false;
    'g325: for x326 in rt::iter(rt::k(K + 75))? {
    let v_phrase = x326;
    if rt::contains(&v_text, &v_phrase)? { r325 = true; break 'g325; }
    }
r325 }) {
        return Ok(V::Bool(true));
    }
    if rt::le(&rt::sub(&rt::b(B::set, &[v_context.clone()], &[])?, &rt::const_set(rt::k(K + 74), false))?, &rt::const_set(rt::k(K + 76), false))? {
        let r327: Result<(), rt::Exc> = 't327: {
            if !rt::is_none(&rt::tr!('t327, crate::knowledge::lookup::find(&[v_understood.clone(), V::None, V::None, V::Bool(false)]))) {
                return Ok(V::Bool(true));
            }
            Ok(())
        };
        if let Err(e327) = r327 {
            {
            }
        }
    }
    if (rt::le(&rt::b(B::set, &[v_context.clone()], &[])?, &rt::const_set(rt::k(K + 76), false))? && { let mut r328 = false;
    'g328: for x329 in rt::iter(&rt::g(n::G_THIN_CUPBOARD_PHRASES))? {
    let v_phrase = x329;
    if rt::contains(&v_text, &v_phrase)? { r328 = true; break 'g328; }
    }
r328 }) {
        return Ok(V::Bool(true));
    }
    if rt::le(&rt::b(B::set, &[v_context.clone()], &[])?, &rt::const_set(rt::k(K + 77), true))? {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG__left_to_the_meal_entry: rt::Sig = rt::Sig { name: "_left_to_the_meal_entry", params: &["understood", "context"], positional: 2, vararg: false, kwarg: false };

/// The seeds out, by the fruit's own method.
pub fn _deseed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_family = V::Undef;
    let mut v_reply = V::Undef;
    v_words = rt::method(rt::k(K + 2 /*   */), "join", &[{ let o330 = rt::get(&v_understood, rt::k(K + 9 /* words */))?; if rt::truthy(&o330) { o330 } else { V::list(vec![]) } }], &[])?;
    'l332: for x331 in rt::iter(&V::tuple(vec![V::tuple(vec![rt::k(K + 78).clone(), rt::g(n::G__POMEGRANATE_SEEDS)]), V::tuple(vec![rt::k(K + 79).clone(), rt::g(n::G__TOMATO_SEEDS)]), V::tuple(vec![rt::k(K + 80).clone(), rt::g(n::G__CUCUMBER_SEEDS)]), V::tuple(vec![rt::k(K + 81).clone(), rt::g(n::G__MELON_SEEDS)]), V::tuple(vec![rt::k(K + 82).clone(), rt::g(n::G__SQUASH_SEEDS)])]))? {
        let w333 = x331;
        let u333 = rt::unpack(&w333, 2)?;
        v_family = u333[0].clone();
        v_reply = u333[1].clone();
        if { let mut r334 = false;
        'g334: for x335 in rt::iter(&v_family)? {
        let v_word = x335;
        if rt::contains(&v_words, &v_word)? { r334 = true; break 'g334; }
        }
r334 } {
            return Ok(v_reply.clone());
        }
    }
    return Ok(rt::g(n::G__CHILLI_SEEDS));
}
static SIG__deseed: rt::Sig = rt::Sig { name: "_deseed", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Whether the line is one person's meal rather than a table to cook for.
///
/// "what shall i make for lunch for four of us" is a table of four, and the shape for one
/// person's lunch - a sandwich and a piece of fruit - is not what four people cook. The crowd
/// row answers a counted table, so this row stands aside for it. Both the line as typed and the
/// reading are asked: the reading puts the first person in ("for four of me"), and a table can
/// only be counted off the words that were typed.
pub fn _one_person_at_this_meal(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_field = V::Undef;
    let mut v_line = V::Undef;
    if !rt::truthy(&v_understood) {
        return Ok(V::Bool(true));
    }
    'l337: for x336 in rt::iter(rt::k(K + 83))? {
        v_field = x336;
        v_line = rt::lower(&rt::str(&{ let o338 = rt::get(&v_understood, &v_field)?; if rt::truthy(&o338) { o338 } else { rt::k(K + 0 /*  */).clone() } }))?;
        if (rt::truthy(&v_line) && rt::truthy(&crate::knowledge::cooking::_table_text(&[v_line.clone()])?)) {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool(true));
}
static SIG__one_person_at_this_meal: rt::Sig = rt::Sig { name: "_one_person_at_this_meal", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// A shape for the meal the line names, when it names no food to cook.
pub fn _a_meal_for_the_slot(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_slot = V::Undef;
    let mut v_reply = V::Undef;
    v_text = rt::add(&rt::add(rt::k(K + 2 /*   */), &rt::lower(&rt::str(&{ let o339 = rt::get(&{ let o341 = v_understood.clone(); if rt::truthy(&o341) { o341 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* clean */))?; if rt::truthy(&o339) { o339 } else { rt::k(K + 0 /*  */).clone() } }))?)?, rt::k(K + 2 /*   */))?;
    'l343: for x342 in rt::iter(&rt::g(n::G_SLOT_IDEAS))? {
        let w344 = x342;
        let u344 = rt::unpack(&w344, 2)?;
        v_slot = u344[0].clone();
        v_reply = u344[1].clone();
        if (rt::contains(&v_text, &rt::add(rt::k(K + 2 /*   */), &v_slot)?)? || rt::contains(&v_text, &rt::add(&v_slot, rt::k(K + 84 /* s  */))?)?) {
            return Ok(v_reply.clone());
        }
    }
    return Ok(V::None);
}
static SIG__a_meal_for_the_slot: rt::Sig = rt::Sig { name: "_a_meal_for_the_slot", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_asks_the_kinds, rt::import_from(crate::knowledge::lookup::ID, "asks_the_kinds")?);
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_find, rt::import_from(crate::knowledge::lookup::ID, "find")?);
    rt::gset(n::G__says_it_has_gone_off, rt::import_from(crate::knowledge::lookup::ID, "says_it_has_gone_off")?);
    rt::gset(n::G_CROWD, rt::import_from(crate::knowledge::cooking::ID, "CROWD")?);
    rt::gset(n::G_DAIRY, rt::import_from(crate::knowledge::cooking::ID, "DAIRY")?);
    rt::gset(n::G_DISHES, rt::import_from(crate::knowledge::cooking::ID, "DISHES")?);
    rt::gset(n::G_FOOD_CLASSES, rt::import_from(crate::knowledge::cooking::ID, "FOOD_CLASSES")?);
    rt::gset(n::G_MEAL_IDEAS, rt::import_from(crate::knowledge::cooking::ID, "MEAL_IDEAS")?);
    rt::gset(n::G_MEAL_PHRASES, rt::import_from(crate::knowledge::cooking::ID, "MEAL_PHRASES")?);
    rt::gset(n::G_PANTRY, rt::import_from(crate::knowledge::cooking::ID, "PANTRY")?);
    rt::gset(n::G_PET_WORDS, rt::import_from(crate::knowledge::cooking::ID, "PET_WORDS")?);
    rt::gset(n::G__INGREDIENT_WORDS, rt::import_from(crate::knowledge::cooking::ID, "_INGREDIENT_WORDS")?);
    rt::gset(n::G__SWAP_ASK, rt::import_from(crate::knowledge::cooking::ID, "_SWAP_ASK")?);
    rt::gset(n::G__a_brew_not_a_dinner, rt::import_from(crate::knowledge::cooking::ID, "_a_brew_not_a_dinner")?);
    rt::gset(n::G__crowd, rt::import_from(crate::knowledge::cooking::ID, "_crowd")?);
    rt::gset(n::G__table_text, rt::import_from(crate::knowledge::cooking::ID, "_table_text")?);
    rt::gset(n::G__excluded, rt::import_from(crate::knowledge::cooking::ID, "_excluded")?);
    rt::gset(n::G__fold, rt::import_from(crate::knowledge::cooking::ID, "_fold")?);
    rt::gset(n::G__mentions, rt::import_from(crate::knowledge::cooking::ID, "_mentions")?);
    rt::gset(n::G__occasion, rt::import_from(crate::knowledge::cooking::ID, "_occasion")?);
    rt::gset(n::G__sides, rt::import_from(crate::knowledge::cooking::ID, "_sides")?);
    rt::gset(n::G_side_for, rt::import_from(crate::knowledge::cooking::ID, "side_for")?);
    rt::gset(n::G_dish, rt::import_from(crate::knowledge::cooking::ID, "dish")?);
    rt::gset(n::G_ingredients, rt::import_from(crate::knowledge::cooking::ID, "ingredients")?);
    rt::gset(n::G_meal, rt::import_from(crate::knowledge::cooking::ID, "meal")?);
    rt::gset(n::G_missing, rt::import_from(crate::knowledge::cooking::ID, "missing")?);
    rt::gset(n::G_negated_ingredients, rt::import_from(crate::knowledge::cooking::ID, "negated_ingredients")?);
    rt::gset(n::G_pointed, rt::import_from(crate::knowledge::cooking::ID, "pointed")?);
    rt::gset(n::G_pointed_at_a_food, rt::import_from(crate::knowledge::cooking::ID, "pointed_at_a_food")?);
    rt::gset(n::G_without, rt::import_from(crate::knowledge::cooking::ID, "without")?);
    rt::gset(n::G_ENTRIES, V::list(vec![]));
    rt::gset(n::G_A_SIDE_WITH_NO_DISH, rt::k(K + 85).clone());
    rt::gset(n::G__a_side_or_the_three_jobs, rt::def(&SIG__a_side_or_the_three_jobs, vec![], self::_a_side_or_the_three_jobs));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 86 /* a-side-dish */).clone(), rt::k(K + 87).clone(), rt::g(n::G__a_side_or_the_three_jobs), rt::k(K + 88).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_COOKED_THROUGH_WORDS, rt::k(K + 89).clone());
    rt::gset(n::G_NOT_A_DONENESS_QUESTION, rt::k(K + 90).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 91 /* fish-done */).clone(), V::tuple(vec![rt::k(K + 92).clone(), rt::g_checked(n::G_COOKED_THROUGH_WORDS, "COOKED_THROUGH_WORDS")?]), rt::k(K + 93).clone(), rt::g_checked(n::G_NOT_A_DONENESS_QUESTION, "NOT_A_DONENESS_QUESTION")?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 94 /* pork-done */).clone(), V::tuple(vec![rt::k(K + 95).clone(), rt::g_checked(n::G_COOKED_THROUGH_WORDS, "COOKED_THROUGH_WORDS")?]), rt::k(K + 96).clone(), rt::g_checked(n::G_NOT_A_DONENESS_QUESTION, "NOT_A_DONENESS_QUESTION")?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 97 /* lamb-done */).clone(), V::tuple(vec![rt::k(K + 98).clone(), rt::g_checked(n::G_COOKED_THROUGH_WORDS, "COOKED_THROUGH_WORDS")?]), rt::k(K + 99).clone(), rt::g_checked(n::G_NOT_A_DONENESS_QUESTION, "NOT_A_DONENESS_QUESTION")?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 100 /* beef-done */).clone(), V::tuple(vec![rt::k(K + 101).clone(), rt::g_checked(n::G_COOKED_THROUGH_WORDS, "COOKED_THROUGH_WORDS")?]), rt::k(K + 102).clone(), rt::g_checked(n::G_NOT_A_DONENESS_QUESTION, "NOT_A_DONENESS_QUESTION")?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 103 /* turkey-done */).clone(), V::tuple(vec![rt::k(K + 104).clone(), rt::g_checked(n::G_COOKED_THROUGH_WORDS, "COOKED_THROUGH_WORDS")?]), rt::k(K + 105).clone(), rt::g_checked(n::G_NOT_A_DONENESS_QUESTION, "NOT_A_DONENESS_QUESTION")?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 106 /* swap-dairy */).clone(), V::tuple(vec![rt::k(K + 107).clone(), rt::add(&rt::g_checked(n::G__SWAP_ASK, "_SWAP_ASK")?, rt::k(K + 108))?]), rt::k(K + 109).clone(), rt::k(K + 110).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_FATTENING_WORDS, rt::k(K + 111).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 112 /* fattening-food */).clone(), V::tuple(vec![rt::k(K + 113).clone(), rt::g_checked(n::G_FATTENING_WORDS, "FATTENING_WORDS")?]), rt::k(K + 114).clone(), rt::k(K + 115).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 116 /* starter-name */).clone(), rt::k(K + 117).clone(), rt::k(K + 118).clone(), rt::k(K + 119).clone(), V::Int(1), rt::k(K + 120).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 121 /* pan-boil-over */).clone(), rt::k(K + 122).clone(), rt::k(K + 123).clone(), rt::k(K + 124).clone(), V::Int(2), rt::k(K + 125).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 126 /* cream-whip */).clone(), rt::k(K + 127).clone(), rt::k(K + 128).clone(), rt::k(K + 129).clone(), V::Int(0), rt::k(K + 130).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 131 /* chicken-joint */).clone(), rt::k(K + 132).clone(), rt::k(K + 133).clone(), rt::k(K + 134).clone(), V::Int(0), rt::k(K + 135).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 136 /* cake-tin-line */).clone(), rt::k(K + 137).clone(), rt::k(K + 138).clone(), rt::k(K + 139).clone(), V::Int(0), rt::k(K + 140).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 141 /* grease-a-tin-or-pan */).clone(), rt::k(K + 142).clone(), rt::k(K + 143).clone(), rt::k(K + 144).clone(), V::Int(2), rt::k(K + 145).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 146 /* frittata */).clone(), rt::k(K + 147).clone(), rt::k(K + 148).clone(), rt::k(K + 149).clone(), V::Int(0), rt::k(K + 150).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__FLATBREAD_KINDS, rt::k(K + 151).clone());
    rt::gset(n::G__flatbread_answer, rt::def(&SIG__flatbread_answer, vec![], self::_flatbread_answer));
    rt::gset(n::G__FLATBREAD_RECIPES, rt::k(K + 152).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 153 /* flatbreads */).clone(), rt::k(K + 154).clone(), self::_flatbread_answer(&[])?, rt::k(K + 155).clone(), V::Int(0), rt::k(K + 156).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 157 /* lunchbox-cold */).clone(), rt::k(K + 158).clone(), rt::k(K + 159).clone(), rt::k(K + 160).clone(), V::Int(0), rt::k(K + 161).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 162 /* lunchbox-hot */).clone(), rt::k(K + 163).clone(), rt::k(K + 164).clone(), rt::k(K + 165).clone(), V::Int(0), rt::k(K + 166).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__APPLE_BROWN, rt::k(K + 167).clone());
    rt::gset(n::G__WET_BROWN, rt::k(K + 168).clone());
    rt::gset(n::G__DRY_BROWN, rt::k(K + 169).clone());
    rt::gset(n::G__MUSHROOM_BROWN, rt::k(K + 170).clone());
    rt::gset(n::G__MUSHROOM_SAFE, rt::k(K + 171).clone());
    rt::gset(n::G__CELERY_BROWN, rt::k(K + 172).clone());
    rt::gset(n::G__PRODUCE_BROWN, rt::k(K + 173).clone());
    rt::gset(n::G__BROWN_SAFE_ASKS, rt::pattern(rt::k(K + 174), &V::Int(2))?);
    rt::gset(n::G__BROWN_SAFE, rt::k(K + 175).clone());
    rt::gset(n::G__MUSHROOM_WORDS, rt::pattern(rt::k(K + 176 /* \\bmushrooms?\\b */), &V::Int(2))?);
    rt::gset(n::G__BROWN_KINDS, V::tuple(vec![V::tuple(vec![rt::k(K + 177).clone(), rt::g_checked(n::G__APPLE_BROWN, "_APPLE_BROWN")?]), V::tuple(vec![rt::k(K + 178).clone(), rt::g_checked(n::G__WET_BROWN, "_WET_BROWN")?]), V::tuple(vec![rt::k(K + 179).clone(), rt::g_checked(n::G__MUSHROOM_BROWN, "_MUSHROOM_BROWN")?]), V::tuple(vec![rt::k(K + 180).clone(), rt::g_checked(n::G__DRY_BROWN, "_DRY_BROWN")?]), V::tuple(vec![rt::k(K + 181).clone(), rt::g_checked(n::G__CELERY_BROWN, "_CELERY_BROWN")?])]));
    rt::gset(n::G__produce_brown, rt::def(&SIG__produce_brown, vec![], self::_produce_brown));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 182 /* produce-brown */).clone(), rt::k(K + 183).clone(), rt::g(n::G__produce_brown), rt::k(K + 184).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_WAKE_WORDS, rt::k(K + 185).clone());
    rt::gset(n::G_HOLD_WORDS, rt::k(K + 186).clone());
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G__HOT_HELD, rt::pattern(rt::k(K + 187 /* \\bwarm\\b|\\bhot\\b|\\bheat\\b|\\bheating\\b|\\bstay hot\\b */), &V::Int(2))?);
    rt::gset(n::G__COLD_HELD, rt::pattern(rt::k(K + 188 /* \\bcold\\b|\\bchill\\b|\\bfresh\\b */), &V::Int(2))?);
    rt::gset(n::G__AHEAD, rt::pattern(rt::k(K + 189), &V::Int(2))?);
    rt::gset(n::G__FOOD_IN_LINE, rt::bit_or(&rt::bit_or(&rt::b(B::frozenset, &[rt::g_checked(n::G_PANTRY, "PANTRY")?], &[])?, &rt::b(B::frozenset, &[rt::g_checked(n::G__INGREDIENT_WORDS, "_INGREDIENT_WORDS")?], &[])?)?, &rt::b(B::frozenset, &[rt::k(K + 190).clone()], &[])?)?);
    rt::gset(n::G__FOOD_JOB, rt::pattern(rt::k(K + 191), &V::Int(2))?);
    rt::gset(n::G__OUR_OWN, rt::pattern(rt::k(K + 192), &V::Int(2))?);
    rt::gset(n::G__A_PRONOUN_HELD, rt::pattern(rt::k(K + 193), &V::Int(2))?);
    rt::gset(n::G__about_the_food, rt::def(&SIG__about_the_food, vec![], self::_about_the_food));
    rt::gset(n::G__wake_food, rt::def(&SIG__wake_food, vec![], self::_wake_food));
    rt::gset(n::G__buffet_holding, rt::def(&SIG__buffet_holding, vec![], self::_buffet_holding));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 194 /* wake-food */).clone(), V::tuple(vec![rt::g_checked(n::G_WAKE_WORDS, "WAKE_WORDS")?, rt::k(K + 195).clone()]), rt::g(n::G__wake_food), rt::k(K + 196).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__about_the_food), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 197 /* buffet-holding */).clone(), V::tuple(vec![rt::g_checked(n::G_HOLD_WORDS, "HOLD_WORDS")?, rt::k(K + 198).clone()]), rt::g(n::G__buffet_holding), rt::k(K + 199).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__about_the_food), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_STAPLES, rt::b(B::frozenset, &[rt::split(rt::k(K + 200))?], &[])?);
    rt::gset(n::G_MEAT_NAMES, rt::b(B::frozenset, &[rt::split(rt::k(K + 201 /* chicken mince sausage bacon ham tuna salmon prawn */))?], &[])?);
    rt::gset(n::G_GREEN_NAMES, rt::b(B::frozenset, &[rt::split(rt::k(K + 202 /* spinach pea broccoli courgette cabbage pepper */))?], &[])?);
    rt::gset(n::G_GREEN_IN_TEXT, rt::k(K + 203).clone());
    rt::gset(n::G_LIMIT_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 204))?], &[])?);
    rt::gset(n::G_SIMPLE_PHRASES, rt::k(K + 205).clone());
    rt::gset(n::G_HEAT_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 206))?], &[])?);
    rt::gset(n::G_HEAT_IN_TEXT, rt::k(K + 207).clone());
    rt::gset(n::G_HEAT_INGREDIENTS, rt::k(K + 208).clone());
    rt::gset(n::G__TASTE_RULED_OUT, rt::pattern(rt::k(K + 209), &V::Int(0))?);
    rt::gset(n::G__HOT_FOOD_RULED_OUT, rt::pattern(rt::k(K + 210), &V::Int(0))?);
    rt::gset(n::G_VEG_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 211 /* vegetarian vegan veggie meatless */))?], &[])?);
    rt::gset(n::G_MEAT_FREE_PHRASES, rt::k(K + 212).clone());
    rt::gset(n::G_DAIRY_FREE_PHRASES, rt::k(K + 213).clone());
    rt::gset(n::G_DAIRY_FOODS, V::tuple({ let mut l345: Vec<V> = Vec::new();
    for x346 in rt::iter(&rt::method(&rt::g_checked(n::G_FOOD_CLASSES, "FOOD_CLASSES")?, "items", &[], &[])?)? {
    let u347 = rt::unpack(&x346, 2)?;
    let v_name = u347[0].clone();
    let v_kinds = u347[1].clone();
    if !rt::contains(&v_kinds, rt::k(K + 214 /* dairy */))? { continue; }
    l345.push(v_name.clone());
    }
l345 }));
    rt::gset(n::G_COMING_FOR, rt::k(K + 215).clone());
    rt::gset(n::G_EVENT_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 216))?], &[])?);
    rt::gset(n::G_MENU_PHRASES, rt::k(K + 217).clone());
    rt::gset(n::G_BIG_DAYS, rt::b(B::frozenset, &[rt::split(rt::k(K + 218))?], &[])?);
    rt::gset(n::G_COOKING_FOR, rt::k(K + 219).clone());
    rt::gset(n::G_PEOPLE_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 220))?], &[])?);
    rt::gset(n::G_CROWD_PHRASE, rt::pattern(rt::k(K + 221), &V::Int(0))?);
    rt::gset(n::G_DISLIKE_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 222))?], &[])?);
    rt::gset(n::G_SOMEONE_ELSE, rt::pattern(rt::k(K + 223), &V::Int(0))?);
    rt::gset(n::G__about_someone_else, rt::def(&SIG__about_someone_else, vec![], self::_about_someone_else));
    rt::gset(n::G_GREEN_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 224 /* green greens */))?], &[])?);
    rt::gset(n::G_PLAN_LAPSE, V::Int(2));
    rt::gset(n::G_MINUTES, rt::k(K + 225).clone());
    rt::gset(n::G_PANTRY_MINUTES, rt::k(K + 226).clone());
    rt::gset(n::G_CROWD_DISHES, rt::b(B::frozenset, &[rt::k(K + 227).clone()], &[])?);
    rt::gset(n::G_FOR_ONE, rt::b(B::frozenset, &[rt::k(K + 228).clone()], &[])?);
    rt::gset(n::G_THIN, rt::b(B::frozenset, &[rt::k(K + 229).clone()], &[])?);
    rt::gset(n::G_SWEET_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 230 /* pudding puddings dessert desserts afters sweet-tooth */))?], &[])?);
    rt::gset(n::G_SWEET_PHRASES, rt::k(K + 231).clone());
    rt::gset(n::G_SWEET_DISHES, rt::b(B::frozenset, &[rt::k(K + 232).clone()], &[])?);
    rt::gset(n::G_DINNER_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 233))?], &[])?);
    rt::gset(n::G_CHATTER, rt::b(B::frozenset, &[rt::split(rt::k(K + 234))?], &[])?);
    rt::gset(n::G_TECHNIQUE_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 235))?], &[])?);
    rt::gset(n::G_BAKING_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 236))?], &[])?);
    rt::gset(n::G_DISH_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 237))?], &[])?);
    rt::gset(n::G_MEAL_FRAME, rt::b(B::frozenset, &[rt::split(rt::k(K + 238))?], &[])?);
    rt::gset(n::G_SAID_PHRASES, rt::k(K + 239).clone());
    rt::gset(n::G_PLAN_KEYS, rt::k(K + 240).clone());
    rt::gset(n::G_AVOID_TEXT, { let mut d348 = rt::Dict::default();
rt::dict_put(&mut d348, rt::k(K + 241 /* cheese */).clone(), rt::k(K + 242).clone())?;
rt::dict_put(&mut d348, rt::k(K + 214 /* dairy */).clone(), rt::b(B::tuple, &[rt::b(B::sorted, &[rt::g_checked(n::G_DAIRY, "DAIRY")?], &[])?], &[])?)?;
rt::dict_put(&mut d348, rt::k(K + 243 /* milk */).clone(), rt::k(K + 244).clone())?;
rt::dict_put(&mut d348, rt::k(K + 245 /* butter */).clone(), rt::k(K + 246).clone())?;
rt::dict_put(&mut d348, rt::k(K + 247 /* egg */).clone(), rt::k(K + 248).clone())?;
rt::dict_put(&mut d348, rt::k(K + 249 /* meat */).clone(), rt::b(B::tuple, &[rt::b(B::sorted, &[rt::g_checked(n::G_MEAT_NAMES, "MEAT_NAMES")?], &[])?], &[])?)?;
rt::dict_put(&mut d348, rt::k(K + 250 /* fish */).clone(), rt::k(K + 251).clone())?;
V::dict(d348) });
    rt::gset(n::G_VEGAN_BAD, rt::k(K + 252).clone());
    rt::gset(n::G_PERSON_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 253))?], &[])?);
    rt::gset(n::G_TASTE_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 254))?], &[])?);
    rt::gset(n::G_SWAP_PHRASES, rt::k(K + 255).clone());
    rt::gset(n::G_METHOD_PHRASES, rt::k(K + 256).clone());
    rt::gset(n::G_NEW_MEAL_PHRASES, rt::k(K + 257).clone());
    rt::gset(n::G__GROWING_WORD, rt::b(B::frozenset, &[rt::split(rt::k(K + 258))?], &[])?);
    rt::gset(n::G__a_crop_not_a_larder, rt::def(&SIG__a_crop_not_a_larder, vec![], self::_a_crop_not_a_larder));
    rt::gset(n::G_STOCK_PHRASES, rt::k(K + 259).clone());
    rt::gset(n::G__clean, rt::def(&SIG__clean, vec![], self::_clean));
    rt::gset(n::G__said_words, rt::def(&SIG__said_words, vec![], self::_said_words));
    rt::gset(n::G_minutes_said, rt::def(&SIG_minutes_said, vec![], self::minutes_said));
    rt::gset(n::G_ALLERGY_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 260))?], &[])?);
    rt::gset(n::G_ALLERGY_PHRASES, rt::k(K + 261).clone());
    rt::gset(n::G_A_WISH_FOR_A_FOOD, rt::pattern(rt::k(K + 262), &V::Int(0))?);
    rt::gset(n::G__the_foods_wanted_more_or_less, rt::def(&SIG__the_foods_wanted_more_or_less, vec![], self::_the_foods_wanted_more_or_less));
    rt::gset(n::G__the_foods_wanted_more, rt::def(&SIG__the_foods_wanted_more, vec![], self::_the_foods_wanted_more));
    rt::gset(n::G_wants, rt::def(&SIG_wants, vec![V::Undef, V::None], self::wants));
    rt::gset(n::G__fits, rt::def(&SIG__fits, vec![], self::_fits));
    rt::gset(n::G__text_conflict, rt::def(&SIG__text_conflict, vec![], self::_text_conflict));
    rt::gset(n::G_QUICK_MINUTES, V::Int(20));
    rt::gset(n::G__quick_limit, rt::def(&SIG__quick_limit, vec![], self::_quick_limit));
    rt::gset(n::G__quick_enough, rt::def(&SIG__quick_enough, vec![], self::_quick_enough));
    rt::gset(n::G__score, rt::def(&SIG__score, vec![], self::_score));
    rt::gset(n::G__meal_idea_for, rt::def(&SIG__meal_idea_for, vec![], self::_meal_idea_for));
    rt::gset(n::G__ideas, rt::def(&SIG__ideas, vec![V::Undef, V::Bool(true)], self::_ideas));
    rt::gset(n::G_plan_reply, rt::def(&SIG_plan_reply, vec![V::Undef, V::None, rt::k(K + 8).clone()], self::plan_reply));
    rt::gset(n::G__a_taste_ruled_out, rt::def(&SIG__a_taste_ruled_out, vec![], self::_a_taste_ruled_out));
    rt::gset(n::G__with_heat, rt::def(&SIG__with_heat, vec![], self::_with_heat));
    rt::gset(n::G_plan_recent, rt::def(&SIG_plan_recent, vec![], self::plan_recent));
    rt::gset(n::G__last_reply, rt::def(&SIG__last_reply, vec![], self::_last_reply));
    rt::gset(n::G_remembered, rt::def(&SIG_remembered, vec![], self::remembered));
    rt::gset(n::G__allergy_names, rt::def(&SIG__allergy_names, vec![], self::_allergy_names));
    rt::gset(n::G__is_allergy_food, rt::def(&SIG__is_allergy_food, vec![], self::_is_allergy_food));
    rt::gset(n::G__ABOUT_A_FOOD, rt::k(K + 263).clone());
    rt::gset(n::G__asks_about_a_food_it_has_not_got, rt::def(&SIG__asks_about_a_food_it_has_not_got, vec![], self::_asks_about_a_food_it_has_not_got));
    rt::gset(n::G_ABSENCE, rt::pattern(rt::k(K + 264), &V::Int(0))?);
    rt::gset(n::G__narrowing, rt::def(&SIG__narrowing, vec![V::Undef, V::None, V::Int(10)], self::_narrowing));
    rt::gset(n::G_BARE_MEAL_NOUNS, rt::k(K + 265).clone());
    rt::gset(n::G_BARE_MEAL_OBJECT, rt::pattern(rt::k(K + 266 /* \\b(?:ideas?|recipes?)\\s+(?:for|with|using|about|on)\\s+(.*) */), &V::Int(2))?);
    rt::gset(n::G_THE_FOOD_IN_HAND, rt::b(B::frozenset, &[rt::split(rt::k(K + 267))?], &[])?);
    rt::gset(n::G__the_bare_ideas_are_about_food, rt::def(&SIG__the_bare_ideas_are_about_food, vec![], self::_the_bare_ideas_are_about_food));
    rt::gset(n::G_ONLY_PHRASES, rt::k(K + 268).clone());
    rt::gset(n::G_WITH_PHRASES, rt::k(K + 269).clone());
    rt::gset(n::G_PICK_PHRASES, rt::k(K + 270).clone());
    rt::gset(n::G__idea_on_the_plate, rt::def(&SIG__idea_on_the_plate, vec![], self::_idea_on_the_plate));
    rt::gset(n::G__chosen, rt::def(&SIG__chosen, vec![], self::_chosen));
    Ok(())
}

fn init_2() -> R<()> {
    rt::gset(n::G__A_REACTION, rt::k(K + 271).clone());
    rt::gset(n::G__an_allergy, rt::def(&SIG__an_allergy, vec![], self::_an_allergy));
    rt::gset(n::G__nothing_to_change, rt::def(&SIG__nothing_to_change, vec![], self::_nothing_to_change));
    rt::gset(n::G_ACK_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 272))?], &[])?);
    rt::gset(n::G__only_an_acknowledgement, rt::def(&SIG__only_an_acknowledgement, vec![], self::_only_an_acknowledgement));
    rt::gset(n::G_A_SUM_OF_MONEY, rt::pattern(rt::k(K + 273), &V::Int(2))?);
    rt::gset(n::G_follow_up, rt::def(&SIG_follow_up, vec![], self::follow_up));
    rt::gset(n::G_BARE_MEAL_ASK_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 274))?], &[])?);
    rt::gset(n::G__a_bare_meal_ask, rt::def(&SIG__a_bare_meal_ask, vec![], self::_a_bare_meal_ask));
    rt::gset(n::G_REFUSAL, rt::pattern(rt::k(K + 275), &V::Int(0))?);
    rt::gset(n::G__refuses, rt::def(&SIG__refuses, vec![], self::_refuses));
    rt::gset(n::G_THE_WAY_TO_COOK, rt::pattern(rt::k(K + 276), &V::Int(0))?);
    rt::gset(n::G__meal_asked, rt::def(&SIG__meal_asked, vec![], self::_meal_asked));
    rt::gset(n::G_FOOD_PROPERTY, rt::pattern(rt::k(K + 277), &V::Int(2))?);
    rt::gset(n::G_COOK_REQUEST, rt::pattern(rt::k(K + 278), &V::Int(2))?);
    rt::gset(n::G_asks_a_food_fact, rt::def(&SIG_asks_a_food_fact, vec![], self::asks_a_food_fact));
    rt::gset(n::G_first_plan, rt::def(&SIG_first_plan, vec![V::Undef, V::None], self::first_plan));
    rt::gset(n::G__left_to_the_meal_entry, rt::def(&SIG__left_to_the_meal_entry, vec![], self::_left_to_the_meal_entry));
    rt::gset(n::G_THIN_CUPBOARD_PHRASES, rt::k(K + 279).clone());
    rt::gset(n::G_CHILLI_FRUIT, rt::k(K + 280).clone());
    rt::gset(n::G_SEED_FRUIT, rt::add(&rt::g_checked(n::G_CHILLI_FRUIT, "CHILLI_FRUIT")?, rt::k(K + 281))?);
    rt::gset(n::G__CHILLI_SEEDS, rt::k(K + 282).clone());
    rt::gset(n::G__POMEGRANATE_SEEDS, rt::k(K + 283).clone());
    rt::gset(n::G__TOMATO_SEEDS, rt::k(K + 284).clone());
    rt::gset(n::G__CUCUMBER_SEEDS, rt::k(K + 285).clone());
    rt::gset(n::G__MELON_SEEDS, rt::k(K + 286).clone());
    rt::gset(n::G__SQUASH_SEEDS, rt::k(K + 287).clone());
    rt::gset(n::G__deseed, rt::def(&SIG__deseed, vec![], self::_deseed));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 288 /* deseed-chilli */).clone(), V::tuple(vec![rt::g_checked(n::G_SEED_FRUIT, "SEED_FRUIT")?, rt::k(K + 289).clone()]), rt::g(n::G__deseed), rt::k(K + 290).clone(), V::Int(2), rt::k(K + 291).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 292 /* umami */).clone(), rt::k(K + 293).clone(), rt::k(K + 294).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(true), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_SLOT_IDEAS, rt::k(K + 295).clone());
    rt::gset(n::G_SLOT_ASKS, rt::k(K + 296).clone());
    rt::gset(n::G__one_person_at_this_meal, rt::def(&SIG__one_person_at_this_meal, vec![], self::_one_person_at_this_meal));
    rt::gset(n::G__a_meal_for_the_slot, rt::def(&SIG__a_meal_for_the_slot, vec![], self::_a_meal_for_the_slot));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 297 /* meal-idea-for-a-slot */).clone(), V::tuple(vec![rt::k(K + 298).clone(), rt::g_checked(n::G_SLOT_ASKS, "SLOT_ASKS")?]), rt::g(n::G__a_meal_for_the_slot), rt::k(K + 299).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__one_person_at_this_meal), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_ON_WORDS, rt::k(K + 300).clone());
    rt::gset(n::G_NOT_A_TOPPING_ASK, rt::k(K + 301).clone());
    rt::gset(n::G_ON_TOPPINGS, rt::k(K + 302).clone());
    'l350: for x349 in rt::iter(&rt::g_checked(n::G_ON_TOPPINGS, "ON_TOPPINGS")?)? {
        let w351 = x349;
        let u351 = rt::unpack(&w351, 3)?;
        rt::gset(n::G__staple, u351[0].clone());
        rt::gset(n::G__words, u351[1].clone());
        rt::gset(n::G__reply, u351[2].clone());
        let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::add(rt::k(K + 303 /* topping-on- */), &rt::g_checked(n::G__staple, "_staple")?)?, V::tuple(vec![rt::g_checked(n::G__words, "_words")?, rt::g_checked(n::G_ON_WORDS, "ON_WORDS")?]), rt::g_checked(n::G__reply, "_reply")?, rt::g_checked(n::G_NOT_A_TOPPING_ASK, "NOT_A_TOPPING_ASK")?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    }
    rt::gset(n::G__staple, V::Undef);
    rt::gset(n::G__words, V::Undef);
    rt::gset(n::G__reply, V::Undef);
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    init_1()?;
    init_2()?;
    Ok(())
}
