//! Generated from `bot/knowledge/cooking_gaps.py` by tools/py2rs.py.
//!
//! Three everyday kitchen questions the cooking table had no answer for.
//!
//! Cooking itself is too big to add to: bot/knowledge/cooking.py is at the hub's one-megabyte
//! limit, so a change to it cannot be uploaded at all. The rows here are new answers rather than
//! edits to an existing one, which makes this the cheap place to put them - they are ordinary
//! cooking entries with the same key, reply and avoid shape as the rest.
//!
//! Each of these was measured on the whole bot before it was written:
//!
//!   why is my bread crumbly            "I don't know enough to answer that honestly. A search..."
//!   what is a roux                     "I'm not sure about that one, sorry - I'd rather not guess"
//!   my freezer is full what can i do   "A dead appliance is usually the plug, the fuse or a door switch"
//!
//! A crumbly loaf is a baking fault (water, flour, kneading, a warm cut) and not a stale or a flat
//! one, so those rows keep their lines. "What is a roux" is a definition and the sauce row's reply
//! opens with the pan, so the definition has its own row and the sauce row stands down for it. And
//! a freezer with no room in it is not a broken appliance: `appliance-broken` in home.py keeps
//! "what can i do" in its key for its own lines, and now stands down for a full or packed freezer.
//!
//! Four sentences at most for a kitchen answer, cause first: that is what a person wants back.
//!
//! The last three are the other half of the baking and sauce faults. A loaf that collapses, a
//! sourdough starter that stops working and a soup that curdles each name a fault the table had no
//! row for, so all eight ways of saying them were a shrug or an echo ("why does my bread collapse"
//! was a search hedge, "my bread keeps collapsing" was "Thanks for telling me"). They are apart from
//! the neighbours on purpose: the dense-bread answer owns "sank in the middle" and "dense", the flat
//! cake answer owns "my cake sank", and the split-sauce answer owns "my sauce split" - a soup is a
//! pot of liquid with dairy or egg in it and wants the prevention, not the rescue.
//!
//! The two rows at the end of the file came later. "My curry went wrong", with no word for what it
//! did, reached no row at all: every fault has one of its own - split, watery, salty, lumpy, mushy,
//! sank, did not rise - so the line that names none of them got "I'm listening - say more if it
//! helps", and "i ruined the curry" got the roast meat answer about resting a joint. A dish that
//! went wrong is a short list of faults, and that list is the answer: four for a pot, three for a
//! bake. Once the line names the fault the row for that fault is more specific and keeps it.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 156;
const K: u32 = 19373;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 13584;
    pub const G_a_plan_that_might_be_ruined: u32 = 13585;
    pub const G_not_ruled_out: u32 = 13586;
    pub const G_entry: u32 = 13587;
    pub const G_JACKET_FILL: u32 = 13588;
    pub const G__crowd: u32 = 13589;
    pub const G__crowd_meal: u32 = 13590;
    pub const G__occasion: u32 = 13591;
    pub const G_ANSWERS: u32 = 13592;
    pub const G_ENTRIES: u32 = 13593;
    pub const G__FAULT: u32 = 13594;
    pub const G_entry_dish_went_wrong: u32 = 13595;
    pub const G_entry_bake_went_wrong: u32 = 13596;
    pub const G_entry_batter_went_wrong: u32 = 13597;
    pub const G_entry_make_mayonnaise: u32 = 13598;
    pub const G_entry_croutons: u32 = 13599;
    pub const G__COUNT_WORDS: u32 = 13600;
    pub const G__spoken: u32 = 13601;
    pub const G__THE_MEAL_NAMED: u32 = 13602;
    pub const G__THE_TABLE_NAMED: u32 = 13603;
    pub const G__TABLE_WORDS: u32 = 13604;
    pub const G__A_TABLE_PUT_RIGHT: u32 = 13605;
    pub const G__the_table_the_chat_set: u32 = 13606;
    pub const G__roast_head_count: u32 = 13607;
    pub const G__kilos: u32 = 13608;
    pub const G__the_time_a_joint_needs: u32 = 13609;
    pub const G__NOT_THE_CROWD_CARD: u32 = 13610;
    pub const G__the_dish_the_line_names: u32 = 13611;
    pub const G__roast_for_a_crowd: u32 = 13612;
    pub const G_entry_roast_for_a_crowd: u32 = 13613;
    pub const G__loaf_collapse_text: u32 = 13614;
    pub const G_entry_loaf_collapse: u32 = 13615;
    pub const G_entry_rises_then_drops: u32 = 13616;
    pub const G_entry_starter_dying: u32 = 13617;
    pub const G__STARTER_NAMES: u32 = 13618;
    pub const G_entry_starter_mould: u32 = 13619;
    pub const G_entry_starter_keeping: u32 = 13620;
    pub const G_entry_starter_smell: u32 = 13621;
    pub const G_entry_soup_curdle: u32 = 13622;
    pub const G_entry_no_eggs: u32 = 13623;
    pub const G_entry_bored_of_chicken: u32 = 13624;
    pub const G_entry_bread_did_not_rise: u32 = 13625;
    pub const G_entry_score_the_loaf: u32 = 13626;
    pub const G_MAKE_AT_HOME: u32 = 13627;
    pub const G__CHILD_DRANK_IT: u32 = 13628;
    pub const G_entry_rice_burnt: u32 = 13629;
    pub const G_entry_potato_toppings: u32 = 13630;
    pub const G__TIN_AREA: u32 = 13631;
    pub const G__recipe_amount: u32 = 13632;
    pub const G_entry_joint_weight: u32 = 13633;
    pub const G__PAN_THING: u32 = 13634;
    pub const G__PAN_IS_HOT_ASK: u32 = 13635;
    pub const G__ORDER_ASK: u32 = 13636;
    pub const G__HERBS_GROWING: u32 = 13637;
    pub const G__HERB_PLANT_WORDS: u32 = 13638;
    pub const G__HERB_USE_ASK: u32 = 13639;
    pub const G__HERB_SURPLUS_WORDS: u32 = 13640;
    pub const G__WOODY_HERB: u32 = 13641;
    pub const G__HERB_OWNED: u32 = 13642;
    pub const G__herb_use_asked: u32 = 13643;
    pub const G__herb_plant_reply: u32 = 13644;
    pub const G__lined: u32 = 13645;
    pub const G__CUP_OF: u32 = 13646;
    pub const G__MEASURE_AWAY: u32 = 13647;
    pub const G__MEASURING_TAIL: u32 = 13648;
    pub const G__measuring: u32 = 13649;
    pub const G__RECIPE_TERM: u32 = 13650;
    pub const G__the_recipe_term: u32 = 13651;
    pub const G_entry_bake_with_children: u32 = 13652;
    pub const G_entry_bake_nothing_messy: u32 = 13653;
    pub const G__POWDER_FOR_SODA: u32 = 13654;
    pub const G__powder_goes_in_for_soda: u32 = 13655;
    pub const G_entry_powder_for_soda: u32 = 13656;
    pub const G_BURGER_APART: u32 = 13657;
    pub const G_BURGER_APART_REPLY: u32 = 13658;
    pub const G_MEAL_SITUATIONS: u32 = 13659;
    pub const G_MEAL_ASK: u32 = 13660;
    pub const G_DIABETES_WORDS: u32 = 13661;
    pub const G_SWEET_ASK: u32 = 13662;
    pub const G_DIABETIC_BAKE: u32 = 13663;
    pub const G__A_MEAL_IS_NAMED: u32 = 13664;
    pub const G__ALLOWED_ASKS: u32 = 13665;
    pub const G__EATING_VERBS: u32 = 13666;
    pub const G__asks_what_is_allowed: u32 = 13667;
    pub const G__a_bake_is_the_ask: u32 = 13668;
    pub const G_MEAL_SITUATION_WORDS: u32 = 13669;
    pub const G_MEAL_ASK_WORDS: u32 = 13670;
    pub const G__meal_for_the_situation: u32 = 13671;
    pub const G__BAKE_NAMED: u32 = 13672;
    pub const G__a_bake_is_named: u32 = 13673;
    pub const G__TABLE_AHEAD: u32 = 13674;
    pub const G__A_TABLE_OF_PEOPLE: u32 = 13675;
    pub const G__NOT_A_TABLE: u32 = 13676;
    pub const G__a_table_announced: u32 = 13677;
    pub const G__A_DIET: u32 = 13678;
    pub const G_the_table_of_people: u32 = 13679;
    pub const G_entry_a_table_of_people: u32 = 13680;
}


pub fn _spoken(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_word = a[1].clone();
    return Ok(V::Bool(!rt::is_none(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 0 /* (?<![a-z0-9]) */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 1 /* (?![a-z0-9]) */))?, v_line.clone()], &[])?)));
}
static SIG__spoken: rt::Sig = rt::Sig { name: "_spoken", params: &["line", "word"], positional: 2, vararg: false, kwarg: false };

/// The number the chat said this meal is for, or 0 when no earlier line set one.
///
/// "im doing a roast on sunday for 8 people" then "how many people is it for" is the same
/// question about the same table: the first line set it, and answering the second with the
/// six-person example contradicts what the person said a turn earlier. Only the last few of
/// their own lines are read, and only one that names the meal and a count of people, so an
/// age, a weight or a cooking time is never taken as the number at the table.
pub fn _the_table_the_chat_set(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    let mut v_raw = V::Undef;
    let mut v_count = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 2 /* turns */))? } else { V::None };
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(V::Int(0));
    }
    'l2: for x1 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_turns, &V::Int(-8), &V::None, &V::None)?], &[])?)? {
        v_turn = x1;
        v_said = rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o3 = rt::get(&{ let o5 = v_turn.clone(); if rt::truthy(&o5) { o5 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* user */))?; if rt::truthy(&o3) { o3 } else { rt::k(K + 4 /*  */).clone() } }))?)?], &[])?;
        if !rt::truthy(&v_said) {
            continue 'l2;
        }
        v_found = rt::method(&rt::g(n::G__THE_TABLE_NAMED), "search", &[v_said.clone()], &[])?;
        if (!rt::truthy(&v_found) || !(rt::truthy(&rt::method(&rt::g(n::G__THE_MEAL_NAMED), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_TABLE_PUT_RIGHT), "search", &[v_said.clone()], &[])?))) {
            continue 'l2;
        }
        v_raw = rt::lower(&{ let o7 = rt::method(&v_found, "group", &[rt::k(K + 7 /* n */).clone()], &[])?; if rt::truthy(&o7) { o7 } else { { let o6 = rt::method(&v_found, "group", &[rt::k(K + 6 /* only */).clone()], &[])?; if rt::truthy(&o6) { o6 } else { rt::k(K + 4 /*  */).clone() } } } })?;
        v_count = if rt::truthy(&rt::method(&v_raw, "isdigit", &[], &[])?) { rt::b(B::int, &[v_raw.clone()], &[])? } else { rt::method(&rt::g(n::G__TABLE_WORDS), "get", &[v_raw.clone(), V::Int(0)], &[])? };
        if { let c8_0 = V::Int(2); let c8_1 = v_count.clone(); rt::le(&c8_0, &c8_1)? && { let c8_2 = V::Int(30); rt::le(&c8_1, &c8_2)? } } {
            return Ok(v_count.clone());
        }
    }
    return Ok(V::Int(0));
}
static SIG__the_table_the_chat_set: rt::Sig = rt::Sig { name: "_the_table_the_chat_set", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The number of people the line is cooking for, or 0 when it names none.
pub fn _roast_head_count(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_count = V::Undef;
    let mut v_word = V::Undef;
    'l10: for x9 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 8 /* (?<![a-z0-9])(\\d{1,2})(?![a-z0-9]) */).clone(), v_line.clone()], &[])?)? {
        v_found = x9;
        v_count = rt::b(B::int, &[v_found.clone()], &[])?;
        if { let c11_0 = V::Int(4); let c11_1 = v_count.clone(); rt::le(&c11_0, &c11_1)? && { let c11_2 = V::Int(30); rt::le(&c11_1, &c11_2)? } } {
            return Ok(v_count.clone());
        }
    }
    'l13: for x12 in rt::iter(&rt::g(n::G__COUNT_WORDS))? {
        let w14 = x12;
        let u14 = rt::unpack(&w14, 2)?;
        v_word = u14[0].clone();
        v_count = u14[1].clone();
        if rt::truthy(&self::_spoken(&[v_line.clone(), v_word.clone()])?) {
            return Ok(v_count.clone());
        }
    }
    return Ok(V::Int(0));
}
static SIG__roast_head_count: rt::Sig = rt::Sig { name: "_roast_head_count", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The raw weight to buy, said the way a butcher would say it.
pub fn _kilos(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_count = a[0].clone();
    let mut v_grams = V::Undef;
    v_grams = rt::mul(&v_count, &V::Int(250))?;
    if rt::eq(&rt::rem(&v_grams, &V::Int(1000))?, &V::Int(0)) {
        return Ok(rt::rem(rt::k(K + 9 /* %dkg */), &rt::floor_div(&v_grams, &V::Int(1000))?)?);
    }
    if rt::eq(&rt::rem(&v_grams, &V::Int(500))?, &V::Int(0)) {
        return Ok(rt::rem(rt::k(K + 10 /* %d.5kg */), &rt::floor_div(&v_grams, &V::Int(1000))?)?);
    }
    return Ok(rt::rem(rt::k(K + 11 /* %.2fkg */), &rt::div(&v_grams, &V::Float(1000.0))?)?);
}
static SIG__kilos: rt::Sig = rt::Sig { name: "_kilos", params: &["count"], positional: 1, vararg: false, kwarg: false };

/// The time this card's own rule gives a joint of this weight: 20 minutes per 500g plus 20.
///
/// Worked out from the grams rather than from the whole kilos in the buy weight. A weight that
/// is not a whole number of kilos was read as the kilos below it, so six people - who want
/// 1.5kg, three lots of 500g - were told "an hour and 0 minutes" by the same card that says 20
/// minutes per 500g plus 20, and five, seven, nine and eleven were as short.
pub fn _the_time_a_joint_needs(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_grams = a[0].clone();
    let mut v_minutes = V::Undef;
    let mut v_hours = V::Undef;
    v_minutes = rt::add(&rt::b(B::int, &[rt::div(&v_grams, &V::Int(25))?], &[])?, &V::Int(20))?;
    let w15 = rt::b(B::divmod, &[v_minutes.clone(), V::Int(60)], &[])?;
    let u15 = rt::unpack(&w15, 2)?;
    v_hours = u15[0].clone();
    v_minutes = u15[1].clone();
    if rt::gt(&v_hours, &V::Int(1))? {
        return Ok(if rt::truthy(&v_minutes) { rt::rem(rt::k(K + 12 /* %d hours %d minutes */), &V::tuple(vec![v_hours.clone(), v_minutes.clone()]))? } else { rt::rem(rt::k(K + 13 /* %d hours */), &v_hours)? });
    }
    if rt::eq(&v_hours, &V::Int(1)) {
        return Ok(if rt::truthy(&v_minutes) { rt::rem(rt::k(K + 14 /* an hour and %d minutes */), &v_minutes)? } else { rt::k(K + 15 /* an hour */).clone() });
    }
    return Ok(rt::rem(rt::k(K + 16 /* %d minutes */), &v_minutes)?);
}
static SIG__the_time_a_joint_needs: rt::Sig = rt::Sig { name: "_the_time_a_joint_needs", params: &["grams"], positional: 1, vararg: false, kwarg: false };

/// True when the line itself names a dish, a joint or a diet the crowd card is not for.
pub fn _the_dish_the_line_names(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_word = V::Undef;
    'l17: for x16 in rt::iter(&rt::g(n::G__NOT_THE_CROWD_CARD))? {
        v_word = x16;
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 17 /* (?<!\\w) */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 18 /* (?!\\w) */))?, v_line.clone()], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    let _ = rt::import_from(crate::knowledge::dishes::ID, "dishes_ruled_out")?;
    return Ok(V::Bool(rt::contains(&crate::knowledge::dishes::dishes_ruled_out(&[v_line.clone()])?, rt::k(K + 19 /* sunday-roast */))?));
}
static SIG__the_dish_the_line_names: rt::Sig = rt::Sig { name: "_the_dish_the_line_names", params: &["line"], positional: 1, vararg: false, kwarg: false };

pub fn _roast_for_a_crowd(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_count = V::Undef;
    let mut v_kilos = V::Undef;
    let mut v_length = V::Undef;
    v_line = rt::add(&rt::add(rt::k(K + 3 /*   */), &rt::b(B::re_sub, &[rt::k(K + 20 /* [^a-z0-9' ]+ */).clone(), rt::k(K + 3 /*   */).clone(), rt::lower(&rt::str(&{ let o21 = rt::get(&{ let o23 = v_understood.clone(); if rt::truthy(&o23) { o23 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 22 /* clean */))?; if rt::truthy(&o21) { o21 } else { { let o18 = rt::get(&{ let o20 = v_understood.clone(); if rt::truthy(&o20) { o20 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 21 /* text */))?; if rt::truthy(&o18) { o18 } else { rt::k(K + 4 /*  */).clone() } } } }))?], &[])?)?, rt::k(K + 3 /*   */))?;
    if rt::truthy(&self::_the_dish_the_line_names(&[v_line.clone()])?) {
        return Ok(V::None);
    }
    v_count = { let o24 = self::_roast_head_count(&[v_line.clone()])?; if rt::truthy(&o24) { o24 } else { self::_the_table_the_chat_set(&[v_memory.clone()])? } };
    if !rt::truthy(&v_count) {
        return Ok(rt::add(&rt::add(rt::k(K + 23), &self::_the_time_a_joint_needs(&[V::Int(2000)])?)?, rt::k(K + 24))?);
    }
    v_kilos = self::_kilos(&[v_count.clone()])?;
    v_length = self::_the_time_a_joint_needs(&[rt::mul(&v_count, &V::Int(250))?])?;
    return Ok(rt::rem(rt::k(K + 25), &V::tuple(vec![v_count.clone(), v_kilos.clone(), v_length.clone()]))?);
}
static SIG__roast_for_a_crowd: rt::Sig = rt::Sig { name: "_roast_for_a_crowd", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The answer for a doubled, halved or differently tinned recipe, chosen by the words said.
pub fn _recipe_amount(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_tin = V::Undef;
    let mut v_other_size = V::Undef;
    let mut v_halving = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 3 /*   */), &rt::lower(&rt::str(&{ let o26 = rt::get(&{ let o28 = v_understood.clone(); if rt::truthy(&o28) { o28 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 22 /* clean */))?; if rt::truthy(&o26) { o26 } else { { let o25 = rt::get(&v_understood, rt::k(K + 21 /* text */))?; if rt::truthy(&o25) { o25 } else { rt::k(K + 4 /*  */).clone() } } } }))?)?, rt::k(K + 3 /*   */))?;
    v_tin = V::Bool({ let mut r29 = false;
    'g29: for x30 in rt::iter(rt::k(K + 26))? {
    let v_word = x30;
    if rt::contains(&v_said, &v_word)? { r29 = true; break 'g29; }
    }
r29 });
    v_other_size = V::Bool({ let mut r31 = false;
    'g31: for x32 in rt::iter(rt::k(K + 27))? {
    let v_phrase = x32;
    if rt::contains(&v_said, &v_phrase)? { r31 = true; break 'g31; }
    }
r31 });
    if (rt::truthy(&v_tin) && rt::truthy(&v_other_size)) {
        return Ok(rt::k(K + 28).clone());
    }
    v_halving = V::Bool({ let mut r33 = false;
    'g33: for x34 in rt::iter(rt::k(K + 29))? {
    let v_phrase = x34;
    if rt::contains(&v_said, &v_phrase)? { r33 = true; break 'g33; }
    }
r33 });
    if rt::truthy(&v_halving) {
        return Ok(rt::k(K + 30).clone());
    }
    return Ok(rt::k(K + 31).clone());
}
static SIG__recipe_amount: rt::Sig = rt::Sig { name: "_recipe_amount", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line asks for a use, or says the plant is theirs: "i have a sage bush" is
/// a person holding a herb they do not know what to do with, and "Noted: you have a sage bush"
/// is not an answer. A line about growing one or a fault in it is the garden's, and those
/// words are in this row's avoid list, so they never arrive here.
pub fn _herb_use_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_clean = V::Undef;
    let mut v_words = V::Undef;
    v_clean = rt::add(&rt::add(rt::k(K + 3 /*   */), &rt::lower(&rt::str(&{ let o35 = rt::get(&{ let o37 = v_understood.clone(); if rt::truthy(&o37) { o37 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 22 /* clean */))?; if rt::truthy(&o35) { o35 } else { rt::k(K + 4 /*  */).clone() } }))?)?, rt::k(K + 3 /*   */))?;
    v_words = V::set({ let mut t38 = rt::Set::default();
    for x39 in rt::iter(&{ let o40 = rt::get(&{ let o42 = v_understood.clone(); if rt::truthy(&o42) { o42 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 33 /* words */))?; if rt::truthy(&o40) { o40 } else { rt::k(K + 32).clone() } })? {
    let v_word = x39;
    let y38 = rt::lower(&rt::str(&v_word))?;
    rt::set_put(&mut t38, y38)?;
    }
t38 });
    if rt::meets(&v_words, &rt::b(B::set, &[rt::g(n::G__HERB_USE_ASK)], &[])?)? {
        return Ok(V::Bool(true));
    }
    if { let mut r43 = false;
    'g43: for x44 in rt::iter(&rt::g(n::G__HERB_USE_ASK))? {
    let v_word = x44;
    if rt::contains(&v_clean, &rt::add(&rt::add(rt::k(K + 3 /*   */), &v_word)?, rt::k(K + 3 /*   */))?)? { r43 = true; break 'g43; }
    }
r43 } {
        return Ok(V::Bool(true));
    }
    if !{ let mut r45 = false;
    'g45: for x46 in rt::iter(&rt::g(n::G__HERB_PLANT_WORDS))? {
    let v_word = x46;
    if rt::contains(&v_clean, &rt::add(&rt::add(rt::k(K + 3 /*   */), &v_word)?, rt::k(K + 3 /*   */))?)? { r45 = true; break 'g45; }
    }
r45 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__HERB_OWNED), "search", &[v_clean.clone()], &[])?)));
}
static SIG__herb_use_asked: rt::Sig = rt::Sig { name: "_herb_use_asked", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The picking and the herb's own use - woody at the start of the cooking, soft at the end.
/// When the line asked what to cook, the cooking comes first.
pub fn _herb_plant_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_clean = V::Undef;
    let mut v_woody = V::Undef;
    let mut v_use = V::Undef;
    let mut v_pick = V::Undef;
    v_words = V::set({ let mut t47 = rt::Set::default();
    for x48 in rt::iter(&{ let o49 = rt::get(&{ let o51 = v_understood.clone(); if rt::truthy(&o51) { o51 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 33 /* words */))?; if rt::truthy(&o49) { o49 } else { rt::k(K + 32).clone() } })? {
    let v_word = x48;
    let y47 = rt::lower(&rt::str(&v_word))?;
    rt::set_put(&mut t47, y47)?;
    }
t47 });
    v_clean = rt::add(&rt::add(rt::k(K + 3 /*   */), &rt::lower(&rt::str(&{ let o52 = rt::get(&{ let o54 = v_understood.clone(); if rt::truthy(&o54) { o54 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 22 /* clean */))?; if rt::truthy(&o52) { o52 } else { rt::k(K + 4 /*  */).clone() } }))?)?, rt::k(K + 3 /*   */))?;
    v_woody = V::Bool((rt::meets(&v_words, &rt::g(n::G__WOODY_HERB))? || { let mut r57 = false;
    'g57: for x58 in rt::iter(&rt::g(n::G__WOODY_HERB))? {
    let v_herb = x58;
    if rt::contains(&v_clean, &rt::add(&rt::add(rt::k(K + 3 /*   */), &v_herb)?, rt::k(K + 3 /*   */))?)? { r57 = true; break 'g57; }
    }
r57 }));
    if rt::truthy(&v_woody) {
        v_use = rt::k(K + 34).clone();
        v_pick = rt::k(K + 35).clone();
    } else {
        v_use = rt::k(K + 36).clone();
        v_pick = rt::k(K + 37).clone();
    }
    if rt::truthy(&self::_herb_use_asked(&[v_understood.clone()])?) {
        return Ok(rt::add(&rt::add(&v_use, rt::k(K + 3 /*   */))?, &rt::strip(&v_pick)?)?);
    }
    return Ok(rt::add(&v_pick, &v_use)?);
}
static SIG__herb_plant_reply: rt::Sig = rt::Sig { name: "_herb_plant_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The words the person typed, cleaned, with a space at each end.
pub fn _lined(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    return Ok(rt::add(&rt::add(rt::k(K + 3 /*   */), &rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o62 = rt::get(&{ let o64 = v_understood.clone(); if rt::truthy(&o64) { o64 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 22 /* clean */))?; if rt::truthy(&o62) { o62 } else { { let o59 = rt::get(&{ let o61 = v_understood.clone(); if rt::truthy(&o61) { o61 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 21 /* text */))?; if rt::truthy(&o59) { o59 } else { rt::k(K + 4 /*  */).clone() } } } }))?)?], &[])?)?, rt::k(K + 3 /*   */))?);
}
static SIG__lined: rt::Sig = rt::Sig { name: "_lined", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _measuring(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    v_line = self::_lined(&[v_memory.clone(), v_understood.clone()])?;
    if { let mut r65 = false;
    'g65: for x66 in rt::iter(&rt::g(n::G__MEASURE_AWAY))? {
    let v_w = x66;
    if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 38 /* \\b */), &rt::b(B::re_escape, &[v_w.clone()], &[])?)?, rt::k(K + 38 /* \\b */))?, v_line.clone()], &[])?) { r65 = true; break 'g65; }
    }
r65 } {
        return Ok(V::None);
    }
    'l68: for x67 in rt::iter(&rt::g(n::G__CUP_OF))? {
        v_words = x67;
        'l70: for x69 in rt::iter(&rt::slice(&v_words, &V::None, &V::Int(-1), &V::None)?)? {
            v_word = x69;
            if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 38 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 38 /* \\b */))?, v_line.clone()], &[])?) {
                return Ok(rt::add(&rt::add(&rt::index(&v_words, &V::Int(-1))?, rt::k(K + 3 /*   */))?, &rt::g(n::G__MEASURING_TAIL))?);
            }
        }
    }
    return Ok(rt::g(n::G__MEASURING_TAIL));
}
static SIG__measuring: rt::Sig = rt::Sig { name: "_measuring", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _the_recipe_term(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_words = V::Undef;
    v_line = self::_lined(&[v_memory.clone(), v_understood.clone()])?;
    'l72: for x71 in rt::iter(&rt::g(n::G__RECIPE_TERM))? {
        v_words = x71;
        if rt::truthy(&rt::b(B::re_search, &[rt::index(&v_words, &V::Int(1))?, v_line.clone()], &[])?) {
            return Ok(rt::index(&v_words, &V::Int(2))?);
        }
    }
    return Ok(V::None);
}
static SIG__the_recipe_term: rt::Sig = rt::Sig { name: "_the_recipe_term", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _powder_goes_in_for_soda(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_read = V::Undef;
    let mut v_text = V::Undef;
    v_read = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_text = rt::add(&rt::add(rt::k(K + 3 /*   */), &rt::lower(&rt::str(&{ let o75 = rt::get(&v_read, rt::k(K + 22 /* clean */))?; if rt::truthy(&o75) { o75 } else { { let o74 = rt::get(&v_read, rt::k(K + 21 /* text */))?; if rt::truthy(&o74) { o74 } else { rt::k(K + 4 /*  */).clone() } } } }))?)?, rt::k(K + 3 /*   */))?;
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__POWDER_FOR_SODA), "search", &[v_text.clone()], &[])?)));
}
static SIG__powder_goes_in_for_soda: rt::Sig = rt::Sig { name: "_powder_goes_in_for_soda", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks whether a food is allowed rather than asking for a recipe.
pub fn _asks_what_is_allowed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    if { let mut r76 = false;
    'g76: for x77 in rt::iter(&rt::g(n::G__ALLOWED_ASKS))? {
    let v_phrase = x77;
    if rt::contains(&v_said, &v_phrase)? { r76 = true; break 'g76; }
    }
r76 } {
        return Ok(V::Bool(true));
    }
    if !{ let mut r78 = false;
    'g78: for x79 in rt::iter(&rt::g(n::G__EATING_VERBS))? {
    let v_verb = x79;
    if rt::contains(&v_said, &v_verb)? { r78 = true; break 'g78; }
    }
r78 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r80 = false;
    'g80: for x81 in rt::iter(rt::k(K + 39))? {
    let v_word = x81;
    if rt::contains(&v_said, &v_word)? { r80 = true; break 'g80; }
    }
r80 }));
}
static SIG__asks_what_is_allowed: rt::Sig = rt::Sig { name: "_asks_what_is_allowed", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The row answers a sweet that is asked for, and stands aside for a meal or a permission.
///
/// A guard rather than a reply that returns None: a row that matches and then declines takes the
/// turn down with it, where a guard lets the row behind it answer - "can a diabetic eat cake" is
/// the plate rule's, and it was the plate rule that answered it before.
pub fn _a_bake_is_the_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 3 /*   */), &rt::lower(&rt::str(&{ let o82 = rt::get(&{ let o84 = v_understood.clone(); if rt::truthy(&o84) { o84 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 22 /* clean */))?; if rt::truthy(&o82) { o82 } else { rt::k(K + 4 /*  */).clone() } }))?)?, rt::k(K + 3 /*   */))?;
    if { let mut r85 = false;
    'g85: for x86 in rt::iter(&rt::g(n::G__A_MEAL_IS_NAMED))? {
    let v_word = x86;
    if rt::contains(&v_said, &rt::rem(rt::k(K + 40 /*  %s  */), &v_word)?)? { r85 = true; break 'g85; }
    }
r85 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&self::_asks_what_is_allowed(&[v_said.clone()])?)));
}
static SIG__a_bake_is_the_ask: rt::Sig = rt::Sig { name: "_a_bake_is_the_ask", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The dinner the situation wants, or nothing when the line names no situation.
pub fn _meal_for_the_situation(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    let mut v_reply = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o87 = rt::get(&{ let o89 = v_understood.clone(); if rt::truthy(&o89) { o89 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 22 /* clean */))?; if rt::truthy(&o87) { o87 } else { rt::k(K + 4 /*  */).clone() } }))?;
    if !{ let mut r90 = false;
    'g90: for x91 in rt::iter(&rt::g(n::G_MEAL_ASK_WORDS))? {
    let v_phrase = x91;
    if rt::contains(&v_said, &v_phrase)? { r90 = true; break 'g90; }
    }
r90 } {
        return Ok(rt::k(K + 4 /*  */).clone());
    }
    'l93: for x92 in rt::iter(&rt::g(n::G_MEAL_SITUATIONS))? {
        let w94 = x92;
        let u94 = rt::unpack(&w94, 2)?;
        v_words = u94[0].clone();
        v_reply = u94[1].clone();
        if { let mut r95 = false;
        'g95: for x96 in rt::iter(&v_words)? {
        let v_word = x96;
        if rt::contains(&v_said, &v_word)? { r95 = true; break 'g95; }
        }
r95 } {
            return Ok(v_reply.clone());
        }
    }
    return Ok(rt::k(K + 4 /*  */).clone());
}
static SIG__meal_for_the_situation: rt::Sig = rt::Sig { name: "_meal_for_the_situation", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line names something being baked, so the sugar is in a recipe.
///
/// "Can i leave the sugar out of a cake" is this row's line; "im trying to cut down on sugar",
/// "should i give up sugar" and "how much sugar is in a can of coke" are the diet's and the
/// drink's, and none of them names a bake at all.
pub fn _a_bake_is_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    v_said = if rt::isa(&v_understood, &[B::dict]) { rt::get(&v_understood, rt::k(K + 22 /* clean */))? } else { v_understood.clone() };
    v_words = rt::add(&rt::add(rt::k(K + 3 /*   */), &rt::lower(&rt::str(&{ let o97 = v_said.clone(); if rt::truthy(&o97) { o97 } else { rt::k(K + 4 /*  */).clone() } }))?)?, rt::k(K + 3 /*   */))?;
    return Ok(V::Bool({ let mut r98 = false;
    'g98: for x99 in rt::iter(&rt::g(n::G__BAKE_NAMED))? {
    let v_name = x99;
    if rt::contains(&v_words, &rt::add(&rt::add(rt::k(K + 3 /*   */), &v_name)?, rt::k(K + 3 /*   */))?)? { r98 = true; break 'g98; }
    }
r98 }));
}
static SIG__a_bake_is_named: rt::Sig = rt::Sig { name: "_a_bake_is_named", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Whether the line states a table of people, with no meal and no cooking verb in it.
pub fn _a_table_announced(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_read = V::Undef;
    let mut v_text = V::Undef;
    v_read = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_text = rt::add(&rt::add(rt::k(K + 3 /*   */), &rt::lower(&rt::str(&{ let o102 = rt::get(&v_read, rt::k(K + 22 /* clean */))?; if rt::truthy(&o102) { o102 } else { { let o101 = rt::get(&v_read, rt::k(K + 21 /* text */))?; if rt::truthy(&o101) { o101 } else { rt::k(K + 4 /*  */).clone() } } } }))?)?, rt::k(K + 3 /*   */))?;
    if !rt::truthy(&rt::method(&rt::g(n::G__A_TABLE_OF_PEOPLE), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!{ let mut r103 = false;
    'g103: for x104 in rt::iter(&rt::g(n::G__NOT_A_TABLE))? {
    let v_phrase = x104;
    if rt::contains(&v_text, &v_phrase)? { r103 = true; break 'g103; }
    }
r103 }));
}
static SIG__a_table_announced: rt::Sig = rt::Sig { name: "_a_table_announced", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The one-dish answer for a stated table, sized by the number in the line.
///
/// The reading is the one cooking.py's own crowd row does, over the line plus the last few
/// turns: an occasion named one turn back ("a bit of a do for my mums birthday", then "im
/// cooking for 12 on saturday") belongs to the table being cooked for, and a table of twelve
/// told the plain version while cooking's row tells the fuller one is the same line answered two
/// ways. Where both rows fit, both now say the same thing, so the person sees no difference.
pub fn the_table_of_people(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_read = V::Undef;
    let mut v_line = V::Undef;
    let mut v_text = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_banned = V::Undef;
    let mut v_word = V::Undef;
    let mut v_food = V::Undef;
    v_read = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_line = rt::str(&{ let o107 = rt::get(&v_read, rt::k(K + 22 /* clean */))?; if rt::truthy(&o107) { o107 } else { { let o106 = rt::get(&v_read, rt::k(K + 21 /* text */))?; if rt::truthy(&o106) { o106 } else { rt::k(K + 4 /*  */).clone() } } } });
    v_text = v_line.clone();
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 2 /* turns */))? } else { V::None };
    if rt::isa(&v_turns, &[B::list]) {
        let z108 = rt::add(rt::k(K + 3 /*   */), &rt::join(rt::k(K + 3 /*   */), { let mut l109: Vec<V> = Vec::new();
        for x110 in rt::iter(&rt::slice(&v_turns, &V::Int(-4), &V::None, &V::None)?)? {
        let v_turn = x110;
        if !rt::isa(&v_turn, &[B::dict]) { continue; }
        l109.push(rt::str(&{ let o111 = rt::get(&v_turn, rt::k(K + 5 /* user */))?; if rt::truthy(&o111) { o111 } else { rt::k(K + 4 /*  */).clone() } }));
        }
l109 })?)?;
        rt::iadd(&mut v_text, &z108)?;
    }
    v_text = rt::lower(&v_text)?;
    v_banned = rt::b(B::set, &[], &[])?;
    'l113: for x112 in rt::iter(&rt::g(n::G__A_DIET))? {
        let w114 = x112;
        let u114 = rt::unpack(&w114, 2)?;
        v_word = u114[0].clone();
        v_food = u114[1].clone();
        if rt::contains(&v_text, &v_word)? {
            let _ = rt::method(&v_banned, "add", &[v_food.clone()], &[])?;
        }
    }
    return Ok(crate::knowledge::cooking::_crowd_meal(&[v_banned.clone(), rt::call(&rt::g(n::G__occasion), &[v_text.clone()], &[])?, crate::knowledge::cooking::_crowd(&[v_text.clone()])?])?);
}
static SIG_the_table_of_people: rt::Sig = rt::Sig { name: "the_table_of_people", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_a_plan_that_might_be_ruined, rt::import_from(crate::knowledge::dishes::ID, "a_plan_that_might_be_ruined")?);
    rt::gset(n::G_not_ruled_out, rt::import_from(crate::knowledge::dishes::ID, "not_ruled_out")?);
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_JACKET_FILL, rt::import_from(crate::knowledge::cooking::ID, "JACKET_FILL")?);
    rt::gset(n::G__crowd, rt::import_from(crate::knowledge::cooking::ID, "_crowd")?);
    rt::gset(n::G__crowd_meal, rt::import_from(crate::knowledge::cooking::ID, "_crowd_meal")?);
    rt::gset(n::G__occasion, rt::import_from(crate::knowledge::cooking::ID, "_occasion")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 41).clone());
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 42 /* bake-ideas */).clone(), rt::k(K + 43).clone(), rt::k(K + 44).clone(), rt::k(K + 45).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 46 /* what-a-roux */).clone(), rt::k(K + 47).clone(), rt::k(K + 48).clone(), rt::k(K + 49).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 50 /* bread-crumbly */).clone(), rt::k(K + 51).clone(), rt::k(K + 52).clone(), rt::k(K + 53).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 54 /* freezer-full */).clone(), rt::k(K + 55).clone(), rt::k(K + 56).clone(), rt::k(K + 57).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 58 /* cake-crumbly */).clone(), rt::k(K + 59).clone(), rt::k(K + 60).clone(), rt::k(K + 61).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 62 /* stock-cloudy */).clone(), rt::k(K + 63).clone(), rt::k(K + 64).clone(), rt::k(K + 65).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 66 /* oil-in-a-cake */).clone(), rt::k(K + 67).clone(), rt::k(K + 68).clone(), rt::k(K + 69).clone(), V::Int(5), rt::k(K + 70).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 71 /* freeze-cooked-rice */).clone(), rt::k(K + 72).clone(), rt::k(K + 73).clone(), rt::k(K + 74).clone(), V::Int(1), rt::k(K + 75).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 76 /* freeze-bread */).clone(), rt::k(K + 77).clone(), rt::k(K + 78).clone(), rt::k(K + 79).clone(), V::Int(1), rt::k(K + 75).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 80 /* roast-dinner-menu */).clone(), rt::k(K + 81).clone(), rt::k(K + 82).clone(), rt::k(K + 83).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), crate::knowledge::dishes::not_ruled_out(&[V::tuple(vec![rt::k(K + 19 /* sunday-roast */).clone()])])?, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 84 /* bread-without-flour */).clone(), rt::k(K + 85).clone(), rt::k(K + 86).clone(), rt::k(K + 87).clone(), V::Int(4), rt::k(K + 88).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 89 /* keep-meat-juicy */).clone(), rt::k(K + 90).clone(), rt::k(K + 91).clone(), rt::k(K + 92).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 93 /* keep-fish-moist */).clone(), rt::k(K + 94).clone(), rt::k(K + 95).clone(), rt::k(K + 96).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 97 /* dinner-rut */).clone(), rt::k(K + 98).clone(), rt::k(K + 99).clone(), rt::k(K + 100).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 101 /* make-yoghurt */).clone(), rt::k(K + 102).clone(), rt::k(K + 103).clone(), rt::k(K + 104).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 105 /* whole-chicken-value */).clone(), rt::k(K + 106).clone(), rt::k(K + 107).clone(), rt::k(K + 108).clone(), V::Int(0), rt::k(K + 109).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    rt::gset(n::G__FAULT, rt::k(K + 110).clone());
    rt::gset(n::G_entry_dish_went_wrong, crate::knowledge::lookup::entry(&[rt::k(K + 111 /* dish-went-wrong */).clone(), V::tuple(vec![rt::g_checked(n::G__FAULT, "_FAULT")?, rt::k(K + 112).clone()]), rt::k(K + 113).clone(), rt::k(K + 114).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(crate::knowledge::dishes::n::G_a_plan_that_might_be_ruined), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_entry_bake_went_wrong, crate::knowledge::lookup::entry(&[rt::k(K + 115 /* bake-went-wrong */).clone(), V::tuple(vec![rt::g_checked(n::G__FAULT, "_FAULT")?, rt::k(K + 116).clone()]), rt::k(K + 117).clone(), rt::k(K + 118).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(crate::knowledge::dishes::n::G_a_plan_that_might_be_ruined), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
    rt::gset(n::G_entry_batter_went_wrong, crate::knowledge::lookup::entry(&[rt::k(K + 119 /* batter-went-wrong */).clone(), V::tuple(vec![rt::g_checked(n::G__FAULT, "_FAULT")?, rt::k(K + 120).clone()]), rt::k(K + 121).clone(), rt::k(K + 122).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[rt::g_checked(n::G_entry_dish_went_wrong, "entry_dish_went_wrong")?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[rt::g_checked(n::G_entry_bake_went_wrong, "entry_bake_went_wrong")?], &[])?;
    rt::gset(n::G_entry_make_mayonnaise, crate::knowledge::lookup::entry(&[rt::k(K + 123 /* make-mayonnaise */).clone(), rt::k(K + 124).clone(), rt::k(K + 125).clone(), rt::k(K + 126).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
    rt::gset(n::G_entry_croutons, crate::knowledge::lookup::entry(&[rt::k(K + 127 /* croutons-and-breadcrumbs */).clone(), rt::k(K + 128).clone(), rt::k(K + 129).clone(), rt::k(K + 130).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
    rt::gset(n::G__COUNT_WORDS, rt::k(K + 131).clone());
    rt::gset(n::G__spoken, rt::def(&SIG__spoken, vec![], self::_spoken));
    rt::gset(n::G__THE_MEAL_NAMED, rt::pattern(rt::k(K + 132), &V::Int(2))?);
    rt::gset(n::G__THE_TABLE_NAMED, rt::pattern(rt::k(K + 133), &V::Int(2))?);
    rt::gset(n::G__TABLE_WORDS, rt::k(K + 134).clone());
    rt::gset(n::G__A_TABLE_PUT_RIGHT, rt::pattern(rt::k(K + 135 /* \\b(?:actually|no|nope|sorry|make it|change it|instead)\\b */), &V::Int(2))?);
    rt::gset(n::G__the_table_the_chat_set, rt::def(&SIG__the_table_the_chat_set, vec![], self::_the_table_the_chat_set));
    rt::gset(n::G__roast_head_count, rt::def(&SIG__roast_head_count, vec![], self::_roast_head_count));
    rt::gset(n::G__kilos, rt::def(&SIG__kilos, vec![], self::_kilos));
    rt::gset(n::G__the_time_a_joint_needs, rt::def(&SIG__the_time_a_joint_needs, vec![], self::_the_time_a_joint_needs));
    rt::gset(n::G__NOT_THE_CROWD_CARD, rt::k(K + 136).clone());
    rt::gset(n::G__the_dish_the_line_names, rt::def(&SIG__the_dish_the_line_names, vec![], self::_the_dish_the_line_names));
    rt::gset(n::G__roast_for_a_crowd, rt::def(&SIG__roast_for_a_crowd, vec![], self::_roast_for_a_crowd));
    rt::gset(n::G_entry_roast_for_a_crowd, crate::knowledge::lookup::entry(&[rt::k(K + 137 /* roast-for-a-crowd */).clone(), rt::k(K + 138).clone(), rt::g(n::G__roast_for_a_crowd), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::k(K + 139).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[rt::g_checked(n::G_entry_make_mayonnaise, "entry_make_mayonnaise")?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 140 /* whole-chicken-meals */).clone(), rt::k(K + 141).clone(), rt::k(K + 142).clone(), rt::k(K + 143).clone(), V::Int(0), rt::k(K + 144).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[rt::g_checked(n::G_entry_croutons, "entry_croutons")?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[rt::g_checked(n::G_entry_batter_went_wrong, "entry_batter_went_wrong")?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[rt::g_checked(n::G_entry_roast_for_a_crowd, "entry_roast_for_a_crowd")?], &[])?;
    rt::gset(n::G__loaf_collapse_text, rt::k(K + 145).clone());
    rt::gset(n::G_entry_loaf_collapse, crate::knowledge::lookup::entry(&[rt::k(K + 146 /* loaf-collapse */).clone(), rt::k(K + 147).clone(), rt::g_checked(n::G__loaf_collapse_text, "_loaf_collapse_text")?, rt::k(K + 148).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[rt::g_checked(n::G_entry_loaf_collapse, "entry_loaf_collapse")?], &[])?;
    rt::gset(n::G_entry_rises_then_drops, crate::knowledge::lookup::entry(&[rt::k(K + 149 /* rises-then-drops */).clone(), rt::k(K + 150).clone(), rt::g_checked(n::G__loaf_collapse_text, "_loaf_collapse_text")?, rt::k(K + 151).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[rt::g_checked(n::G_entry_rises_then_drops, "entry_rises_then_drops")?], &[])?;
    rt::gset(n::G_entry_starter_dying, crate::knowledge::lookup::entry(&[rt::k(K + 152 /* starter-dying */).clone(), rt::k(K + 153).clone(), rt::k(K + 154).clone(), rt::k(K + 155).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[rt::g_checked(n::G_entry_starter_dying, "entry_starter_dying")?], &[])?;
    rt::gset(n::G__STARTER_NAMES, rt::k(K + 156).clone());
    rt::gset(n::G_entry_starter_mould, crate::knowledge::lookup::entry(&[rt::k(K + 157 /* starter-mould */).clone(), V::tuple(vec![rt::g_checked(n::G__STARTER_NAMES, "_STARTER_NAMES")?, rt::k(K + 158).clone()]), rt::k(K + 159).clone(), rt::k(K + 160).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
    rt::gset(n::G_entry_starter_keeping, crate::knowledge::lookup::entry(&[rt::k(K + 161 /* starter-keeping */).clone(), V::tuple(vec![rt::g_checked(n::G__STARTER_NAMES, "_STARTER_NAMES")?, rt::k(K + 162).clone()]), rt::k(K + 163).clone(), rt::k(K + 164).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
    rt::gset(n::G_entry_starter_smell, crate::knowledge::lookup::entry(&[rt::k(K + 165 /* starter-smell */).clone(), V::tuple(vec![rt::g_checked(n::G__STARTER_NAMES, "_STARTER_NAMES")?, rt::k(K + 166).clone()]), rt::k(K + 167).clone(), rt::k(K + 168).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[rt::g_checked(n::G_entry_starter_mould, "entry_starter_mould")?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[rt::g_checked(n::G_entry_starter_keeping, "entry_starter_keeping")?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[rt::g_checked(n::G_entry_starter_smell, "entry_starter_smell")?], &[])?;
    rt::gset(n::G_entry_soup_curdle, crate::knowledge::lookup::entry(&[rt::k(K + 169 /* soup-curdle */).clone(), rt::k(K + 170).clone(), rt::k(K + 171).clone(), rt::k(K + 172).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[rt::g_checked(n::G_entry_soup_curdle, "entry_soup_curdle")?], &[])?;
    rt::gset(n::G_entry_no_eggs, crate::knowledge::lookup::entry(&[rt::k(K + 173 /* baking-without-eggs */).clone(), rt::k(K + 174).clone(), rt::k(K + 175).clone(), rt::k(K + 176).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
    rt::gset(n::G_entry_bored_of_chicken, crate::knowledge::lookup::entry(&[rt::k(K + 177 /* bored-of-chicken */).clone(), rt::k(K + 178).clone(), rt::k(K + 179).clone(), rt::k(K + 180).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
    rt::gset(n::G_entry_bread_did_not_rise, crate::knowledge::lookup::entry(&[rt::k(K + 181 /* bread-did-not-rise */).clone(), rt::k(K + 182).clone(), rt::k(K + 183).clone(), rt::k(K + 184).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[rt::g_checked(n::G_entry_no_eggs, "entry_no_eggs")?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[rt::g_checked(n::G_entry_bored_of_chicken, "entry_bored_of_chicken")?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[rt::g_checked(n::G_entry_bread_did_not_rise, "entry_bread_did_not_rise")?], &[])?;
    Ok(())
}

fn init_2() -> R<()> {
    rt::gset(n::G_entry_score_the_loaf, crate::knowledge::lookup::entry(&[rt::k(K + 185 /* score-the-loaf */).clone(), rt::k(K + 186).clone(), rt::k(K + 187).clone(), rt::k(K + 188).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[rt::g_checked(n::G_entry_score_the_loaf, "entry_score_the_loaf")?], &[])?;
    rt::gset(n::G_MAKE_AT_HOME, rt::k(K + 189).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 190 /* make-butter */).clone(), V::tuple(vec![rt::k(K + 191).clone(), rt::add(&rt::g_checked(n::G_MAKE_AT_HOME, "MAKE_AT_HOME")?, rt::k(K + 192))?]), rt::k(K + 193).clone(), rt::k(K + 194).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 195 /* make-ice-cream */).clone(), V::tuple(vec![rt::k(K + 196).clone(), rt::add(&rt::g_checked(n::G_MAKE_AT_HOME, "MAKE_AT_HOME")?, rt::k(K + 197))?]), rt::k(K + 198).clone(), rt::k(K + 199).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 200 /* make-pasta */).clone(), V::tuple(vec![rt::k(K + 201).clone(), rt::add(&rt::g_checked(n::G_MAKE_AT_HOME, "MAKE_AT_HOME")?, rt::k(K + 202))?]), rt::k(K + 203).clone(), rt::k(K + 204).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 205 /* make-soft-cheese */).clone(), V::tuple(vec![rt::k(K + 206).clone(), rt::add(&rt::g_checked(n::G_MAKE_AT_HOME, "MAKE_AT_HOME")?, rt::k(K + 207))?]), rt::k(K + 208).clone(), rt::k(K + 209).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 210 /* make-kefir */).clone(), V::tuple(vec![rt::k(K + 211).clone(), rt::add(&rt::g_checked(n::G_MAKE_AT_HOME, "MAKE_AT_HOME")?, rt::k(K + 212))?]), rt::k(K + 213).clone(), rt::k(K + 214).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 215 /* make-ketchup */).clone(), V::tuple(vec![rt::k(K + 216).clone(), rt::add(&rt::g_checked(n::G_MAKE_AT_HOME, "MAKE_AT_HOME")?, rt::k(K + 217))?]), rt::k(K + 218).clone(), rt::k(K + 219).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 220 /* make-peanut-butter */).clone(), V::tuple(vec![rt::k(K + 221).clone(), rt::add(&rt::g_checked(n::G_MAKE_AT_HOME, "MAKE_AT_HOME")?, rt::k(K + 222))?]), rt::k(K + 223).clone(), rt::k(K + 224).clone(), V::Int(2), rt::g_checked(n::G_MAKE_AT_HOME, "MAKE_AT_HOME")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 225 /* nut-butter-separates */).clone(), rt::k(K + 226).clone(), rt::k(K + 227).clone(), rt::k(K + 228).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 229 /* make-ice-lollies */).clone(), V::tuple(vec![rt::k(K + 230).clone(), rt::add(&rt::g_checked(n::G_MAKE_AT_HOME, "MAKE_AT_HOME")?, rt::k(K + 231))?]), rt::k(K + 232).clone(), rt::k(K + 233).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 234 /* make-baked-beans */).clone(), V::tuple(vec![rt::k(K + 235).clone(), rt::add(&rt::g_checked(n::G_MAKE_AT_HOME, "MAKE_AT_HOME")?, rt::k(K + 236))?]), rt::k(K + 237).clone(), rt::k(K + 238).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 239 /* make-sausages */).clone(), V::tuple(vec![rt::k(K + 240).clone(), rt::add(&rt::g_checked(n::G_MAKE_AT_HOME, "MAKE_AT_HOME")?, rt::k(K + 241))?]), rt::k(K + 242).clone(), rt::k(K + 243).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 244 /* yoghurt-fermenting */).clone(), rt::k(K + 245).clone(), rt::k(K + 246).clone(), rt::k(K + 247).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 248 /* make-crisps */).clone(), V::tuple(vec![rt::k(K + 249).clone(), rt::add(&rt::g_checked(n::G_MAKE_AT_HOME, "MAKE_AT_HOME")?, rt::k(K + 250))?]), rt::k(K + 251).clone(), rt::k(K + 252).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 253 /* make-granola */).clone(), V::tuple(vec![rt::k(K + 254).clone(), rt::add(&rt::g_checked(n::G_MAKE_AT_HOME, "MAKE_AT_HOME")?, rt::k(K + 255))?]), rt::k(K + 256).clone(), rt::k(K + 257).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 258 /* shortbread-amounts */).clone(), rt::k(K + 259).clone(), rt::k(K + 260).clone(), rt::k(K + 261).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 262 /* make-fruit-jelly */).clone(), rt::k(K + 263).clone(), rt::k(K + 264).clone(), rt::k(K + 265).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__CHILD_DRANK_IT, rt::pattern(rt::k(K + 266), &V::Int(0))?);
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 267 /* milk-that-turned-was-drunk */).clone(), rt::k(K + 268).clone(), rt::k(K + 269).clone(), rt::k(K + 270).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__CHILD_DRANK_IT), "search", &[rt::add(&rt::add(rt::k(K + 3 /*   */), &rt::lower(&rt::str(&{ let o115 = rt::get(&{ let o117 = v_understood.clone(); if rt::truthy(&o117) { o117 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 22 /* clean */))?; if rt::truthy(&o115) { o115 } else { rt::k(K + 4 /*  */).clone() } }))?)?, rt::k(K + 3 /*   */))?], &[])?)))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_entry_rice_burnt, crate::knowledge::lookup::entry(&[rt::k(K + 271 /* rice-keeps-burning */).clone(), rt::k(K + 272).clone(), rt::k(K + 273).clone(), rt::k(K + 274).clone(), V::Int(2), rt::k(K + 275).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[rt::g_checked(n::G_entry_rice_burnt, "entry_rice_burnt")?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 276 /* freeze-an-open-bag */).clone(), rt::k(K + 277).clone(), rt::k(K + 278).clone(), rt::k(K + 279).clone(), V::Int(2), rt::k(K + 280).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    Ok(())
}

fn init_3() -> R<()> {
    rt::gset(n::G_entry_potato_toppings, crate::knowledge::lookup::entry(&[rt::k(K + 281 /* baked-potato-toppings */).clone(), rt::k(K + 282).clone(), rt::g_checked(n::G_JACKET_FILL, "JACKET_FILL")?, rt::k(K + 283).clone(), V::Int(0), rt::k(K + 284).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[rt::g_checked(n::G_entry_potato_toppings, "entry_potato_toppings")?], &[])?;
    rt::gset(n::G__TIN_AREA, rt::k(K + 285).clone());
    rt::gset(n::G__recipe_amount, rt::def(&SIG__recipe_amount, vec![], self::_recipe_amount));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 286 /* recipe-amount */).clone(), rt::k(K + 287).clone(), rt::g(n::G__recipe_amount), rt::k(K + 288).clone(), V::Int(1), rt::k(K + 289).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_entry_joint_weight, crate::knowledge::lookup::entry(&[rt::k(K + 290 /* joint-weight */).clone(), rt::k(K + 291).clone(), rt::g(n::G__roast_for_a_crowd), rt::k(K + 292).clone(), V::Int(0), rt::k(K + 293).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[rt::g_checked(n::G_entry_joint_weight, "entry_joint_weight")?], &[])?;
    rt::gset(n::G__PAN_THING, rt::k(K + 294).clone());
    rt::gset(n::G__PAN_IS_HOT_ASK, rt::k(K + 295).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 296 /* pan-heat-without-a-fat */).clone(), V::tuple(vec![rt::g_checked(n::G__PAN_THING, "_PAN_THING")?, rt::g_checked(n::G__PAN_IS_HOT_ASK, "_PAN_IS_HOT_ASK")?]), rt::k(K + 297).clone(), rt::k(K + 298).clone(), V::Int(5), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__ORDER_ASK, rt::pattern(rt::k(K + 299), &V::Int(2))?);
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 300 /* pan-then-oil */).clone(), rt::k(K + 301).clone(), rt::k(K + 302).clone(), rt::k(K + 303).clone(), V::Int(6), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__ORDER_ASK), "search", &[rt::add(&rt::add(rt::k(K + 3 /*   */), &rt::lower(&rt::str(&{ let o118 = rt::get(&{ let o120 = v_understood.clone(); if rt::truthy(&o120) { o120 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 22 /* clean */))?; if rt::truthy(&o118) { o118 } else { rt::k(K + 4 /*  */).clone() } }))?)?, rt::k(K + 3 /*   */))?], &[])?)))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__HERBS_GROWING, rt::k(K + 304).clone());
    rt::gset(n::G__HERB_PLANT_WORDS, rt::k(K + 305).clone());
    rt::gset(n::G__HERB_USE_ASK, rt::k(K + 306).clone());
    rt::gset(n::G__HERB_SURPLUS_WORDS, rt::k(K + 307).clone());
    rt::gset(n::G__WOODY_HERB, rt::b(B::frozenset, &[rt::k(K + 308).clone()], &[])?);
    rt::gset(n::G__HERB_OWNED, rt::pattern(rt::k(K + 309), &V::Int(2))?);
    rt::gset(n::G__herb_use_asked, rt::def(&SIG__herb_use_asked, vec![], self::_herb_use_asked));
    rt::gset(n::G__herb_plant_reply, rt::def(&SIG__herb_plant_reply, vec![], self::_herb_plant_reply));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 310 /* herb-plant-to-cook */).clone(), V::tuple(vec![rt::g_checked(n::G__HERBS_GROWING, "_HERBS_GROWING")?, rt::add(&rt::g_checked(n::G__HERB_PLANT_WORDS, "_HERB_PLANT_WORDS")?, &rt::g_checked(n::G__HERB_SURPLUS_WORDS, "_HERB_SURPLUS_WORDS")?)?]), rt::g(n::G__herb_plant_reply), rt::k(K + 311).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__herb_use_asked), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 312 /* razor-clams */).clone(), rt::k(K + 313).clone(), rt::k(K + 314).clone(), rt::k(K + 315).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__lined, rt::def(&SIG__lined, vec![], self::_lined));
    rt::gset(n::G__CUP_OF, rt::k(K + 316).clone());
    rt::gset(n::G__MEASURE_AWAY, rt::k(K + 317).clone());
    rt::gset(n::G__MEASURING_TAIL, rt::k(K + 318).clone());
    rt::gset(n::G__measuring, rt::def(&SIG__measuring, vec![], self::_measuring));
    rt::gset(n::G__RECIPE_TERM, rt::k(K + 319).clone());
    rt::gset(n::G__the_recipe_term, rt::def(&SIG__the_recipe_term, vec![], self::_the_recipe_term));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 320 /* measure-ingredients */).clone(), rt::k(K + 321).clone(), rt::g(n::G__measuring), rt::k(K + 322).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 323 /* read-a-recipe */).clone(), rt::k(K + 324).clone(), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    Ok({ let o121 = self::_the_recipe_term(&[v_memory.clone(), v_understood.clone()])?; if rt::truthy(&o121) { o121 } else { rt::k(K + 325).clone() } })
}) }, rt::k(K + 326).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 327 /* halve-a-batch-keep-the-tin */).clone(), rt::k(K + 328).clone(), rt::k(K + 329).clone(), rt::k(K + 330).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_entry_bake_with_children, crate::knowledge::lookup::entry(&[rt::k(K + 331 /* bake-with-children */).clone(), rt::k(K + 332).clone(), rt::k(K + 333).clone(), rt::k(K + 334).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[rt::g_checked(n::G_entry_bake_with_children, "entry_bake_with_children")?], &[])?;
    rt::gset(n::G_entry_bake_nothing_messy, crate::knowledge::lookup::entry(&[rt::k(K + 335 /* bake-nothing-messy */).clone(), rt::k(K + 336).clone(), rt::k(K + 337).clone(), rt::k(K + 338).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
    Ok(())
}

fn init_4() -> R<()> {
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[rt::g_checked(n::G_entry_bake_nothing_messy, "entry_bake_nothing_messy")?], &[])?;
    rt::gset(n::G__POWDER_FOR_SODA, rt::pattern(rt::k(K + 339), &V::Int(2))?);
    rt::gset(n::G__powder_goes_in_for_soda, rt::def(&SIG__powder_goes_in_for_soda, vec![], self::_powder_goes_in_for_soda));
    rt::gset(n::G_entry_powder_for_soda, crate::knowledge::lookup::entry(&[rt::k(K + 340 /* powder-in-place-of-soda */).clone(), rt::k(K + 341).clone(), rt::k(K + 342).clone(), rt::k(K + 343).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__powder_goes_in_for_soda), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[rt::g_checked(n::G_entry_powder_for_soda, "entry_powder_for_soda")?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 344 /* pizza-base-soggy */).clone(), rt::k(K + 345).clone(), rt::k(K + 346).clone(), rt::k(K + 347).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 348 /* raw-flour-taste */).clone(), rt::k(K + 349).clone(), rt::k(K + 350).clone(), rt::k(K + 351).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 352 /* metallic-taste-in-food */).clone(), rt::k(K + 353).clone(), rt::k(K + 354).clone(), rt::k(K + 355).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_BURGER_APART, rt::k(K + 356).clone());
    rt::gset(n::G_BURGER_APART_REPLY, rt::method(rt::k(K + 357), "replace", &[rt::k(K + 358 /* a egg */).clone(), rt::k(K + 359 /* an egg */).clone()], &[])?);
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 360 /* burger-fell-apart */).clone(), V::tuple(vec![rt::k(K + 361).clone(), rt::g_checked(n::G_BURGER_APART, "BURGER_APART")?]), rt::g_checked(n::G_BURGER_APART_REPLY, "BURGER_APART_REPLY")?, rt::k(K + 362).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_MEAL_SITUATIONS, rt::k(K + 363).clone());
    rt::gset(n::G_MEAL_ASK, rt::k(K + 364).clone());
    rt::gset(n::G_DIABETES_WORDS, rt::k(K + 365).clone());
    rt::gset(n::G_SWEET_ASK, rt::k(K + 366).clone());
    rt::gset(n::G_DIABETIC_BAKE, rt::k(K + 367).clone());
    rt::gset(n::G__A_MEAL_IS_NAMED, rt::k(K + 368).clone());
    rt::gset(n::G__ALLOWED_ASKS, rt::k(K + 369).clone());
    rt::gset(n::G__EATING_VERBS, rt::k(K + 370).clone());
    rt::gset(n::G__asks_what_is_allowed, rt::def(&SIG__asks_what_is_allowed, vec![], self::_asks_what_is_allowed));
    rt::gset(n::G__a_bake_is_the_ask, rt::def(&SIG__a_bake_is_the_ask, vec![], self::_a_bake_is_the_ask));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 371 /* a-bake-for-a-diabetic */).clone(), V::tuple(vec![rt::g_checked(n::G_DIABETES_WORDS, "DIABETES_WORDS")?, rt::g_checked(n::G_SWEET_ASK, "SWEET_ASK")?]), rt::g_checked(n::G_DIABETIC_BAKE, "DIABETIC_BAKE")?, rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_bake_is_the_ask), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_MEAL_SITUATION_WORDS, V::tuple({ let mut l122: Vec<V> = Vec::new();
    for x123 in rt::iter(&rt::g_checked(n::G_MEAL_SITUATIONS, "MEAL_SITUATIONS")?)? {
    let u124 = rt::unpack(&x123, 2)?;
    let v_words = u124[0].clone();
    let v__reply = u124[1].clone();
    for x125 in rt::iter(&v_words)? {
    let v_word = x125;
    l122.push(v_word.clone());
    }
    }
l122 }));
    rt::gset(n::G_MEAL_ASK_WORDS, V::tuple({ let mut l126: Vec<V> = Vec::new();
    for x127 in rt::iter(&rt::g_checked(n::G_MEAL_ASK, "MEAL_ASK")?)? {
    let v_phrase = x127;
    l126.push(rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&v_phrase)?], &[])?);
    }
l126 }));
    rt::gset(n::G__meal_for_the_situation, rt::def(&SIG__meal_for_the_situation, vec![], self::_meal_for_the_situation));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 372 /* meal-for-the-situation */).clone(), V::tuple(vec![rt::g_checked(n::G_MEAL_SITUATION_WORDS, "MEAL_SITUATION_WORDS")?, rt::g_checked(n::G_MEAL_ASK, "MEAL_ASK")?]), rt::g(n::G__meal_for_the_situation), rt::k(K + 373).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__BAKE_NAMED, rt::k(K + 374).clone());
    rt::gset(n::G__a_bake_is_named, rt::def(&SIG__a_bake_is_named, vec![], self::_a_bake_is_named));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 375 /* less-sugar-in-a-bake */).clone(), rt::k(K + 376).clone(), rt::k(K + 377).clone(), rt::k(K + 378).clone(), V::Int(5), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["said"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    Ok(self::_a_bake_is_named(&[v_said.clone()])?)
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__TABLE_AHEAD, rt::k(K + 379).clone());
    rt::gset(n::G__A_TABLE_OF_PEOPLE, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 380), &rt::g_checked(n::G__TABLE_AHEAD, "_TABLE_AHEAD")?)?, rt::k(K + 381))?, &rt::g_checked(n::G__TABLE_AHEAD, "_TABLE_AHEAD")?)?, rt::k(K + 382))?, &rt::g_checked(n::G__TABLE_AHEAD, "_TABLE_AHEAD")?)?, &V::Int(2))?);
    rt::gset(n::G__NOT_A_TABLE, rt::k(K + 383).clone());
    rt::gset(n::G__a_table_announced, rt::def(&SIG__a_table_announced, vec![], self::_a_table_announced));
    rt::gset(n::G__A_DIET, rt::k(K + 384).clone());
    rt::gset(n::G_the_table_of_people, rt::def(&SIG_the_table_of_people, vec![], self::the_table_of_people));
    rt::gset(n::G_entry_a_table_of_people, crate::knowledge::lookup::entry(&[rt::k(K + 385 /* a-table-of-people */).clone(), rt::k(K + 386).clone(), rt::g(n::G_the_table_of_people), rt::k(K + 387).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_table_announced), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[rt::g_checked(n::G_entry_a_table_of_people, "entry_a_table_of_people")?], &[])?;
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
