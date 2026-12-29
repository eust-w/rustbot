//! Generated from `bot/knowledge/babyfood.py` by tools/py2rs.py.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 132;
const K: u32 = 10113;

/// Where this module keeps its names.
pub mod n {
    pub const G__the_water_ask: u32 = 10908;
    pub const G_re: u32 = 10909;
    pub const G_entry: u32 = 10910;
    pub const G_not_the_heat_of_an_argument: u32 = 10911;
    pub const G_ANSWERS: u32 = 10912;
    pub const G__BABY: u32 = 10913;
    pub const G_AGE: u32 = 10914;
    pub const G_BABY: u32 = 10915;
    pub const G__UNIT_WITHOUT_FIGURE: u32 = 10916;
    pub const G_EATING: u32 = 10917;
    pub const G__THE_REFUSAL_WORDS: u32 = 10918;
    pub const G_NOT_A_MENU: u32 = 10919;
    pub const G__HOW_MUCH_MILK: u32 = 10920;
    pub const G_NOT_A_BABY: u32 = 10921;
    pub const G_WEANING_ELSEWHERE: u32 = 10922;
    pub const G_A_BODY_LUMP: u32 = 10923;
    pub const G_NOT_AN_AGE: u32 = 10924;
    pub const G_SPICE_NAMES: u32 = 10925;
    pub const G_NOT_ABOUT_WATER: u32 = 10926;
    pub const G_JOB_WORDS: u32 = 10927;
    pub const G_STAND_DOWN: u32 = 10928;
    pub const G_BOOK_WORDS: u32 = 10929;
    pub const G_STAGES: u32 = 10930;
    pub const G__NUMBER_WORDS: u32 = 10931;
    pub const G_FOODS: u32 = 10932;
    pub const G__FIRST_FOODS: u32 = 10933;
    pub const G__WHAT_TO_FEED: u32 = 10934;
    pub const G__text: u32 = 10935;
    pub const G__AGE_FIGURE: u32 = 10936;
    pub const G__age_in_the_chat: u32 = 10937;
    pub const G__age_in_months: u32 = 10938;
    pub const G__NUMBER_WORDS_AT: u32 = 10939;
    pub const G__stage: u32 = 10940;
    pub const G__MILK_WORDS: u32 = 10941;
    pub const G__MILK_HOW_MUCH: u32 = 10942;
    pub const G__NOT_A_BABY_MILK: u32 = 10943;
    pub const G__A_DRINK: u32 = 10944;
    pub const G__A_COUNT: u32 = 10945;
    pub const G__THE_CHILD: u32 = 10946;
    pub const G__MILK_UNDER_SIX: u32 = 10947;
    pub const G__MILK_SIX_TO_TWELVE: u32 = 10948;
    pub const G__MILK_OVER_ONE: u32 = 10949;
    pub const G__WATER_UNDER_SIX: u32 = 10950;
    pub const G__WATER_OVER_ONE: u32 = 10951;
    pub const G__WATER_NO_AGE: u32 = 10952;
    pub const G__WATER_JUICE: u32 = 10953;
    pub const G__how_much_water: u32 = 10954;
    pub const G__milk_volume: u32 = 10955;
    pub const G__DRINK_UNDER_SIX: u32 = 10956;
    pub const G__DRINK_SIX_TO_TWELVE: u32 = 10957;
    pub const G__DRINK_OVER_ONE: u32 = 10958;
    pub const G__what_a_baby_drinks: u32 = 10959;
    pub const G__SNACK: u32 = 10960;
    pub const G__SNACK_CHILD: u32 = 10961;
    pub const G__NOT_A_SNACK: u32 = 10962;
    pub const G__SNACK_UNDER_SIX: u32 = 10963;
    pub const G__SNACK_SIX_TO_TWELVE: u32 = 10964;
    pub const G__SNACK_OVER_ONE: u32 = 10965;
    pub const G__snacks: u32 = 10966;
    pub const G__says_what_they_eat: u32 = 10967;
    pub const G__PLANT_MILK_BABY: u32 = 10968;
    pub const G__PLANT_MILK_RICE: u32 = 10969;
    pub const G__PLANT_MILK_CHILD: u32 = 10970;
    pub const G__plant_milk: u32 = 10971;
    pub const G__by_age: u32 = 10972;
    pub const G__VERDICT_ASK: u32 = 10973;
    pub const G__A_CHILD: u32 = 10974;
    pub const G__NAMES_A_BABY: u32 = 10975;
    pub const G__FOR_A_GROWN_UP: u32 = 10976;
    pub const G__NOT_A_BABY_NAME: u32 = 10977;
    pub const G__names_no_baby: u32 = 10978;
    pub const G__A_RATE_IN_MONTHS: u32 = 10979;
    pub const G__a_baby_is_named: u32 = 10980;
    pub const G__A_BABY_TILL: u32 = 10981;
    pub const G__A_CHILD_PRONOUN: u32 = 10982;
    pub const G__A_ORGAN: u32 = 10983;
    pub const G__A_CONDITION: u32 = 10984;
    pub const G__a_condition_of_this_food: u32 = 10985;
    pub const G__AN_ADULT: u32 = 10986;
    pub const G__A_TABLE_WORD: u32 = 10987;
    pub const G__A_TABLE_FOOD: u32 = 10988;
    pub const G__a_table_word_is_named: u32 = 10989;
    pub const G__a_pronoun_is_in_the_line: u32 = 10990;
    pub const G__a_baby_or_a_pronoun: u32 = 10991;
    pub const G__OLDER_CHILD_WORD: u32 = 10992;
    pub const G__A_BARE_YEAR_FIGURE: u32 = 10993;
    pub const G__an_age_of_a_year_or_more: u32 = 10994;
    pub const G__of_weaning_age: u32 = 10995;
    pub const G__SELF_PRONOUN: u32 = 10996;
    pub const G__OWN_EATING: u32 = 10997;
    pub const G__FOR_ME: u32 = 10998;
    pub const G__BABY_ACT: u32 = 10999;
    pub const G__INTRODUCES_A_FOOD: u32 = 11000;
    pub const G__NOT_MY_DIET: u32 = 11001;
    pub const G__A_FEEDING_PHRASE: u32 = 11002;
    pub const G__GIVING_WATER: u32 = 11003;
    pub const G__GIVING_WATER_ASKS: u32 = 11004;
    pub const G__GIVING_WATER_OUT: u32 = 11005;
    pub const G__WHILE_SHE_FEEDS: u32 = 11006;
    pub const G__HER_OWN_EATING: u32 = 11007;
    pub const G__says_the_speaker_is_eating: u32 = 11008;
    pub const G__the_line_feeds_somebody: u32 = 11009;
    pub const G__ALLERGEN_ROW: u32 = 11010;
    pub const G__ALLERGEN_FOOD: u32 = 11011;
    pub const G__INTRODUCING_PEOPLE: u32 = 11012;
    pub const G__the_allergen_row: u32 = 11013;
    pub const G__GROWN_UP: u32 = 11014;
    pub const G__ANIMAL: u32 = 11015;
    pub const G__the_pronoun_is_an_animal: u32 = 11016;
    pub const G__the_pronoun_is_a_grown_up: u32 = 11017;
    pub const G__verdict: u32 = 11018;
    pub const G__SEASON_OF_A_SHOW: u32 = 11019;
    pub const G__not_a_season_of_a_show: u32 = 11020;
    pub const G__a_child_is_in_the_line: u32 = 11021;
    pub const G__WAKE_TO_FEED_KEY: u32 = 11022;
    pub const G__WAKE_TO_FEED_WORDS: u32 = 11023;
    pub const G_ENTRIES: u32 = 11024;
    pub const G__a_line_that_feeds_a_baby: u32 = 11025;
    pub const G__only_for_a_baby: u32 = 11026;
}


/// "when can i give water": water, being given, and no drink of the person's own.
///
/// The table answers a food by name once a child is named, and this line names none - the water
/// is the whole question - so this row brings its own evidence rather than standing down. The
/// adult's own drink is somebody else's row: "how much water should i drink a day" names no
/// one to give it to, so it is left alone here.
pub fn _the_water_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::add(&rt::add(rt::k(K + 0 /*   */), &self::_text(&[v_understood.clone()])?)?, rt::k(K + 0 /*   */))?;
    if (!rt::contains(&v_text, rt::k(K + 1 /*  water  */))? && !rt::truthy(&rt::method(&v_text, "endswith", &[rt::k(K + 1 /*  water  */).clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if { let mut r1 = false;
    'g1: for x2 in rt::iter(rt::k(K + 2))? {
    let v_word = x2;
    if rt::contains(&v_text, &v_word)? { r1 = true; break 'g1; }
    }
r1 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r3 = false;
    'g3: for x4 in rt::iter(rt::k(K + 3))? {
    let v_word = x4;
    if rt::contains(&v_text, &v_word)? { r3 = true; break 'g3; }
    }
r3 }));
}
static SIG__the_water_ask: rt::Sig = rt::Sig { name: "_the_water_ask", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The line as lower-case words, digits and all.
pub fn _text(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    v_words = if rt::isa(&v_understood, &[B::dict]) { rt::get(&v_understood, rt::k(K + 4 /* words */))? } else { V::None };
    if (rt::isa(&v_words, &[B::list, B::tuple]) && rt::truthy(&v_words)) {
        return Ok(rt::lower(&rt::join(rt::k(K + 0 /*   */), { let mut l5: Vec<V> = Vec::new();
        for x6 in rt::iter(&v_words)? {
        let v_word = x6;
        l5.push(rt::str(&v_word));
        }
l5 })?)?);
    }
    return Ok(rt::lower(&rt::str(&{ let o7 = rt::get(&{ let o9 = v_understood.clone(); if rt::truthy(&o9) { o9 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o7) { o7 } else { rt::k(K + 5 /*  */).clone() } }))?);
}
static SIG__text: rt::Sig = rt::Sig { name: "_text", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The age the conversation gave a turn or two ago, for a line that only says "he".
///
/// "my little one is 7 months old" then "how much milk should he have now" is one question in
/// two halves, and the second half names the baby with a pronoun and no age. The bands are only
/// useful if the age travels, so a pronoun line reads back through what the person typed before
/// it. Nothing else does: a line that names an age of its own is never second-guessed, and a
/// line with no pronoun is not read as one about the baby of three turns ago.
pub fn _age_in_the_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_said_now = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_text = V::Undef;
    let mut v_numbers = V::Undef;
    let mut v_age = V::Undef;
    v_words = V::set({ let mut t10 = rt::Set::default();
    for x11 in rt::iter(&{ let o12 = rt::get(&v_understood, rt::k(K + 4 /* words */))?; if rt::truthy(&o12) { o12 } else { rt::k(K + 7).clone() } })? {
    let v_word = x11;
    let y10 = rt::lower(&rt::str(&v_word))?;
    rt::set_put(&mut t10, y10)?;
    }
t10 });
    if !rt::meets(&v_words, &rt::b(B::set, &[rt::g(n::G__THE_CHILD)], &[])?)? {
        return Ok(V::None);
    }
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 8 /* turns */))? } else { V::None };
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(V::None);
    }
    v_said_now = rt::lower(&rt::strip(&rt::str(&{ let o13 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o13) { o13 } else { rt::k(K + 5 /*  */).clone() } }))?)?;
    'l15: for x14 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_turn = x14;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l15;
        }
        v_text = rt::lower(&rt::strip(&rt::str(&{ let o16 = rt::get(&v_turn, rt::k(K + 9 /* user */))?; if rt::truthy(&o16) { o16 } else { rt::k(K + 5 /*  */).clone() } }))?)?;
        if (!rt::truthy(&v_text) || rt::eq(&v_text, &v_said_now)) {
            continue 'l15;
        }
        v_numbers = V::list({ let mut l17: Vec<V> = Vec::new();
        for x18 in rt::iter(&rt::method(&rt::g(n::G__AGE_FIGURE), "finditer", &[v_text.clone()], &[])?)? {
        let v_match = x18;
        l17.push({ let mut d19 = rt::Dict::default();
rt::dict_put(&mut d19, rt::k(K + 10 /* value */).clone(), rt::b(B::int, &[rt::method(&v_match, "group", &[V::Int(1)], &[])?], &[])?)?;
rt::dict_put(&mut d19, rt::k(K + 11 /* unit */).clone(), rt::method(&v_match, "group", &[V::Int(2)], &[])?)?;
V::dict(d19) });
        }
l17 });
        v_age = self::_age_in_months(&[{ let mut d20 = rt::Dict::default();
rt::dict_put(&mut d20, rt::k(K + 6 /* clean */).clone(), v_text.clone())?;
rt::dict_put(&mut d20, rt::k(K + 4 /* words */).clone(), rt::split(&v_text)?)?;
rt::dict_put(&mut d20, rt::k(K + 12 /* numbers */).clone(), v_numbers.clone())?;
V::dict(d20) }])?;
        if !rt::is_none(&v_age) {
            return Ok(v_age.clone());
        }
    }
    return Ok(V::None);
}
static SIG__age_in_the_chat: rt::Sig = rt::Sig { name: "_age_in_the_chat", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The age the line gives, in months, or None when it names none.
///
/// A figure with a unit ("9 month old", "13 months", "1 year") is read from the engine's own
/// numbers, so a line written in digits and a line written in words read the same. A bare
/// figure after "baby is" is only read when it is a 1, which is how a person says a first
/// birthday; any other bare figure is too ambiguous to guess at, and no age is better than a
/// wrong stage.
pub fn _age_in_months(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_number = V::Undef;
    let mut v_value = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    let mut v_bare = V::Undef;
    'l23: for x21 in rt::iter(&{ let o22 = rt::get(&v_understood, rt::k(K + 12 /* numbers */))?; if rt::truthy(&o22) { o22 } else { rt::k(K + 7).clone() } })? {
        v_number = x21;
        if !rt::isa(&v_number, &[B::dict]) {
            continue 'l23;
        }
        v_value = rt::get(&v_number, rt::k(K + 10 /* value */))?;
        if (!rt::isa(&v_value, &[B::int]) || rt::lt(&v_value, &V::Int(0))?) {
            continue 'l23;
        }
        v_unit = rt::lower(&rt::str(&{ let o24 = rt::get(&v_number, rt::k(K + 11 /* unit */))?; if rt::truthy(&o24) { o24 } else { rt::k(K + 5 /*  */).clone() } }))?;
        if rt::truthy(&rt::method(&v_unit, "startswith", &[rt::k(K + 13 /* month */).clone()], &[])?) {
            return Ok(v_value.clone());
        }
        if rt::truthy(&rt::method(&v_unit, "startswith", &[rt::k(K + 14 /* year */).clone()], &[])?) {
            return Ok(rt::mul(&V::Int(12), &v_value)?);
        }
        if rt::truthy(&rt::method(&v_unit, "startswith", &[rt::k(K + 15 /* week */).clone()], &[])?) {
            return Ok(V::Int(0));
        }
    }
    v_said = self::_text(&[v_understood.clone()])?;
    if (rt::truthy(&rt::b(B::re_search, &[rt::k(K + 16 /* \\bbaby is (one|1)\\b */).clone(), v_said.clone()], &[])?) || rt::truthy(&rt::b(B::re_search, &[rt::k(K + 17 /* \\b(one|1) year old\\b */).clone(), v_said.clone()], &[])?)) {
        return Ok(V::Int(12));
    }
    'l26: for x25 in rt::iter(&rt::g(n::G__NUMBER_WORDS))? {
        v_words = x25;
        if rt::truthy(&rt::b(B::re_search, &[rt::rem(rt::k(K + 18 /* \\b%s\\s+months?\\b */), &v_words)?, v_said.clone()], &[])?) {
            return Ok(rt::index(&rt::g(n::G__NUMBER_WORDS_AT), &v_words)?);
        }
        if rt::truthy(&rt::b(B::re_search, &[rt::rem(rt::k(K + 19 /* \\b%s\\s+years?[\\s-]*old\\b */), &v_words)?, v_said.clone()], &[])?) {
            return Ok(rt::mul(&V::Int(12), &rt::index(&rt::g(n::G__NUMBER_WORDS_AT), &v_words)?)?);
        }
    }
    if { let mut r27 = false;
    'g27: for x28 in rt::iter(&rt::g(n::G__OLDER_CHILD_WORD))? {
    let v_word = x28;
    if rt::truthy(&rt::b(B::re_search, &[rt::rem(rt::k(K + 20 /* \\b%s\\b */), &v_word)?, v_said.clone()], &[])?) { r27 = true; break 'g27; }
    }
r27 } {
        v_bare = rt::b(B::re_search, &[rt::rem(rt::k(K + 21), &rt::method(rt::k(K + 22 /* | */), "join", &[rt::g(n::G__OLDER_CHILD_WORD)], &[])?)?, v_said.clone()], &[])?;
        if (rt::truthy(&v_bare) && { let c29_0 = V::Int(2); let c29_1 = rt::b(B::int, &[rt::method(&v_bare, "group", &[V::Int(1)], &[])?], &[])?; rt::le(&c29_0, &c29_1)? && { let c29_2 = V::Int(19); rt::le(&c29_1, &c29_2)? } }) {
            return Ok(rt::mul(&V::Int(12), &rt::b(B::int, &[rt::method(&v_bare, "group", &[V::Int(1)], &[])?], &[])?)?);
        }
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 23 /* \\b(toddler|toddlers)\\b */).clone(), v_said.clone()], &[])?) {
        return Ok(V::Int(12));
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 24 /* \\b(newborn|newborns)\\b */).clone(), v_said.clone()], &[])?) {
        return Ok(V::Int(0));
    }
    return Ok(V::None);
}
static SIG__age_in_months: rt::Sig = rt::Sig { name: "_age_in_months", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The reply for the stage the line's age lands on, or None when it names no age.
pub fn _stage(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_age = V::Undef;
    let mut v_stage = V::Undef;
    let mut v_until = V::Undef;
    v_age = self::_age_in_months(&[v_understood.clone()])?;
    if rt::is_none(&v_age) {
        return Ok(V::None);
    }
    'l31: for x30 in rt::iter(&rt::g(n::G_STAGES))? {
        v_stage = x30;
        v_until = rt::index(&v_stage, rt::k(K + 25 /* until */))?;
        if (rt::ge(&v_age, &rt::index(&v_stage, rt::k(K + 26 /* from */))?)? && (rt::is_none(&v_until) || rt::le(&v_age, &v_until)?)) {
            return Ok(rt::index(&v_stage, rt::k(K + 27 /* reply */))?);
        }
    }
    return Ok(V::None);
}
static SIG__stage: rt::Sig = rt::Sig { name: "_stage", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// How much water, for the age the line gives or the chat already knows.
pub fn _how_much_water(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_age = V::Undef;
    v_age = self::_age_in_months(&[v_understood.clone()])?;
    if rt::is_none(&v_age) {
        v_age = self::_age_in_the_chat(&[v_memory.clone(), v_understood.clone()])?;
    }
    if (!rt::is_none(&v_age) && rt::lt(&v_age, &V::Int(6))?) {
        return Ok(rt::add(&rt::g(n::G__WATER_UNDER_SIX), &rt::g(n::G__WATER_JUICE))?);
    }
    if (!rt::is_none(&v_age) && rt::ge(&v_age, &V::Int(12))?) {
        return Ok(rt::add(&rt::g(n::G__WATER_OVER_ONE), &rt::g(n::G__WATER_JUICE))?);
    }
    return Ok(rt::add(&rt::g(n::G__WATER_NO_AGE), &rt::g(n::G__WATER_JUICE))?);
}
static SIG__how_much_water: rt::Sig = rt::Sig { name: "_how_much_water", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// How much milk, for the age the line gives - and for all three bands when it gives none.
pub fn _milk_volume(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_age = V::Undef;
    v_age = self::_age_in_months(&[v_understood.clone()])?;
    if rt::is_none(&v_age) {
        v_age = self::_age_in_the_chat(&[v_memory.clone(), v_understood.clone()])?;
    }
    if (!rt::is_none(&v_age) && rt::lt(&v_age, &V::Int(6))?) {
        return Ok(rt::g(n::G__MILK_UNDER_SIX));
    }
    if (!rt::is_none(&v_age) && rt::lt(&v_age, &V::Int(12))?) {
        return Ok(rt::g(n::G__MILK_SIX_TO_TWELVE));
    }
    if !rt::is_none(&v_age) {
        return Ok(rt::g(n::G__MILK_OVER_ONE));
    }
    return Ok(rt::add(&rt::add(&rt::add(&rt::add(&rt::g(n::G__MILK_UNDER_SIX), rt::k(K + 0 /*   */))?, &rt::g(n::G__MILK_SIX_TO_TWELVE))?, rt::k(K + 0 /*   */))?, &rt::g(n::G__MILK_OVER_ONE))?);
}
static SIG__milk_volume: rt::Sig = rt::Sig { name: "_milk_volume", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// What goes in the cup, for the age the line gives or the chat already knows.
pub fn _what_a_baby_drinks(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_age = V::Undef;
    v_age = self::_age_in_months(&[v_understood.clone()])?;
    if rt::is_none(&v_age) {
        v_age = self::_age_in_the_chat(&[v_memory.clone(), v_understood.clone()])?;
    }
    if (!rt::is_none(&v_age) && rt::lt(&v_age, &V::Int(6))?) {
        return Ok(rt::g(n::G__DRINK_UNDER_SIX));
    }
    if (!rt::is_none(&v_age) && rt::lt(&v_age, &V::Int(12))?) {
        return Ok(rt::g(n::G__DRINK_SIX_TO_TWELVE));
    }
    if !rt::is_none(&v_age) {
        return Ok(rt::g(n::G__DRINK_OVER_ONE));
    }
    return Ok(rt::add(&rt::add(&rt::add(&rt::add(&rt::g(n::G__DRINK_UNDER_SIX), rt::k(K + 0 /*   */))?, &rt::g(n::G__DRINK_SIX_TO_TWELVE))?, rt::k(K + 0 /*   */))?, &rt::g(n::G__DRINK_OVER_ONE))?);
}
static SIG__what_a_baby_drinks: rt::Sig = rt::Sig { name: "_what_a_baby_drinks", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// What to give between meals, banded by the age the line names.
pub fn _snacks(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_age = V::Undef;
    v_age = self::_age_in_months(&[v_understood.clone()])?;
    if rt::is_none(&v_age) {
        v_age = self::_age_in_the_chat(&[v_memory.clone(), v_understood.clone()])?;
    }
    if (!rt::is_none(&v_age) && rt::lt(&v_age, &V::Int(6))?) {
        return Ok(rt::g(n::G__SNACK_UNDER_SIX));
    }
    if (!rt::is_none(&v_age) && rt::lt(&v_age, &V::Int(12))?) {
        return Ok(rt::g(n::G__SNACK_SIX_TO_TWELVE));
    }
    if !rt::is_none(&v_age) {
        return Ok(rt::g(n::G__SNACK_OVER_ONE));
    }
    return Ok(rt::add(&rt::add(&rt::g(n::G__SNACK_SIX_TO_TWELVE), rt::k(K + 0 /*   */))?, &rt::g(n::G__SNACK_OVER_ONE))?);
}
static SIG__snacks: rt::Sig = rt::Sig { name: "_snacks", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Whether the line is about eating at all, or only has a baby and a question in it.
///
/// The key can only insist on one part after the first two, and an age and an ask are both
/// reachable without a word of eating: "my baby is breathing fast what should i do" and "what do
/// i need for a newborn" each name the age and the ask and nothing to do with food. So the eating
/// word is checked here, in the reply itself, where both can be required at once.
pub fn _says_what_they_eat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_padded = V::Undef;
    v_said = self::_text(&[v_understood.clone()])?;
    v_padded = rt::rem(rt::k(K + 28 /*  %s  */), &v_said)?;
    return Ok(V::Bool({ let mut r32 = false;
    'g32: for x33 in rt::iter(&rt::g(n::G_EATING))? {
    let v_word = x33;
    if rt::contains(&v_padded, &rt::rem(rt::k(K + 28 /*  %s  */), &v_word)?)? { r32 = true; break 'g32; }
    }
r32 }));
}
static SIG__says_what_they_eat: rt::Sig = rt::Sig { name: "_says_what_they_eat", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// A plant milk by the age of the child, because the answer changes twice.
///
/// Under a year it is not a drink at all; rice milk is out until five whatever the age; over a
/// year an unsweetened fortified one is a fair swap. The words are read the same way the milk
/// bands are - the age in the line first, then the age the chat gave - so a follow-up gets the
/// same answer as the question it follows.
pub fn _plant_milk(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_age = V::Undef;
    let mut v_said = V::Undef;
    let mut v_rice = V::Undef;
    v_age = self::_age_in_months(&[v_understood.clone()])?;
    if rt::is_none(&v_age) {
        v_age = self::_age_in_the_chat(&[v_memory.clone(), v_understood.clone()])?;
    }
    v_said = self::_text(&[v_understood.clone()])?;
    v_rice = V::Bool(rt::contains(&v_said, rt::k(K + 29 /* rice */))?);
    if rt::is_none(&v_age) {
        return Ok(rt::add(&rt::add(&rt::g(n::G__PLANT_MILK_BABY), rt::k(K + 0 /*   */))?, &rt::g(n::G__PLANT_MILK_RICE))?);
    }
    if rt::lt(&v_age, &V::Int(12))? {
        return Ok(rt::add(&rt::g(n::G__PLANT_MILK_BABY), &if rt::truthy(&v_rice) { rt::add(rt::k(K + 0 /*   */), &rt::g(n::G__PLANT_MILK_RICE))? } else { rt::k(K + 5 /*  */).clone() })?);
    }
    if rt::truthy(&v_rice) {
        return Ok(rt::g(n::G__PLANT_MILK_RICE));
    }
    return Ok(rt::g(n::G__PLANT_MILK_CHILD));
}
static SIG__plant_milk: rt::Sig = rt::Sig { name: "_plant_milk", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The stage the line names, and the first foods for a line that names no age.
///
/// A line with no word of eating in it is not answered from this table at all: returning None
/// lets it go on to the row that does answer it.
pub fn _by_age(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    if !rt::truthy(&self::_says_what_they_eat(&[v_understood.clone()])?) {
        return Ok(V::None);
    }
    return Ok({ let o34 = self::_stage(&[v_understood.clone()])?; if rt::truthy(&o34) { o34 } else { rt::g(n::G__FIRST_FOODS) } });
}
static SIG__by_age: rt::Sig = rt::Sig { name: "_by_age", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The line with the foods that call themselves baby taken out.
pub fn _names_no_baby(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_name = V::Undef;
    v_low = rt::rem(rt::k(K + 28 /*  %s  */), &v_text)?;
    'l36: for x35 in rt::iter(&rt::g(n::G__NOT_A_BABY_NAME))? {
        v_name = x35;
        v_low = rt::method(&v_low, "replace", &[rt::rem(rt::k(K + 28 /*  %s  */), &v_name)?, rt::k(K + 30 /*  thing  */).clone()], &[])?;
    }
    return Ok(v_low.clone());
}
static SIG__names_no_baby: rt::Sig = rt::Sig { name: "_names_no_baby", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line itself says whose food this is: a baby, an age, a little one, a child.
pub fn _a_baby_is_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_hit = V::Undef;
    v_low = rt::add(&rt::add(rt::k(K + 0 /*   */), &self::_text(&[v_understood.clone()])?)?, rt::k(K + 0 /*   */))?;
    if rt::truthy(&rt::method(&rt::g(n::G__AGE_FIGURE), "search", &[v_low.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    v_hit = V::list({ let mut l37: Vec<V> = Vec::new();
    for x38 in rt::iter(&rt::g(n::G__NAMES_A_BABY))? {
    let v_word = x38;
    if !rt::contains(&v_low, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_word)?, rt::k(K + 0 /*   */))?)? { continue; }
    l37.push(v_word.clone());
    }
l37 });
    if (rt::truthy(&v_hit) && { let mut r39 = true;
    'g39: for x40 in rt::iter(&v_hit)? {
    let v_word = x40;
    if !rt::contains(rt::k(K + 31), &v_word)? { r39 = false; break 'g39; }
    }
r39 } && rt::truthy(&rt::method(&rt::g(n::G__A_RATE_IN_MONTHS), "search", &[v_low.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&v_hit)));
}
static SIG__a_baby_is_named: rt::Sig = rt::Sig { name: "_a_baby_is_named", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Is the line's condition about this row's food, and is that the whole question?
///
/// A condition is not a food, but only the row whose food is the organ has to stand down.
/// `my baby has kidney problems` scores on this table's kidney row, and that row is the offal
/// card, so it has to go; `my toddler has a heart condition, is cheese ok` scores on the cheese
/// row and the person is asking about cheese, so the cheese card is the answer.
///
/// The line also has to name no other food of the row: the offal card is keyed on pate as well as
/// liver, and `my daughter had a liver transplant, can she have pate` is a question about pate -
/// the transplant is the reason the question is being asked, not a different question.
pub fn _a_condition_of_this_food(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_names = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_match = V::Undef;
    let mut v_organ = V::Undef;
    let mut v_low = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_name = V::Undef;
    let mut v_word = V::Undef;
    v_text = self::_text(&[v_understood.clone()])?;
    v_match = rt::method(&rt::g(n::G__A_CONDITION), "search", &[v_text.clone()], &[])?;
    if rt::is_none(&v_match) {
        return Ok(V::Bool(false));
    }
    v_organ = rt::lower(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?;
    if rt::truthy(&rt::method(&v_organ, "endswith", &[rt::k(K + 32 /* s */).clone()], &[])?) {
        v_organ = rt::slice(&v_organ, &V::None, &V::Int(-1), &V::None)?;
    }
    v_low = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&v_text)?)?, rt::k(K + 0 /*   */))?;
    if !{ let mut r41 = false;
    'g41: for x42 in rt::iter(&v_names)? {
    let v_name = x42;
    if rt::contains(&rt::lower(&rt::str(&v_name))?, &v_organ)? { r41 = true; break 'g41; }
    }
r41 } {
        return Ok(V::Bool(false));
    }
    v_rest = self::_text(&[{ let mut d43 = rt::Dict::default();
rt::dict_put(&mut d43, rt::k(K + 6 /* clean */).clone(), rt::add(&rt::add(&rt::slice(&v_text, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?, rt::k(K + 0 /*   */))?, &rt::slice(&v_text, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?)?)?;
V::dict(d43) }])?;
    if rt::truthy(&rt::method(&rt::g(n::G__A_CONDITION), "search", &[v_rest.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    'l45: for x44 in rt::iter(&v_names)? {
        v_name = x44;
        v_word = rt::lower(&rt::str(&v_name))?;
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 33 /* (?<!\\w) */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 34 /* (?!\\w) */))?, rt::lower(&v_rest)?], &[])?) {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool(true));
}
static SIG__a_condition_of_this_food: rt::Sig = rt::Sig { name: "_a_condition_of_this_food", params: &["names", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _a_table_word_is_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_low = V::Undef;
    v_low = rt::add(&rt::add(rt::k(K + 0 /*   */), &self::_text(&[v_understood.clone()])?)?, rt::k(K + 0 /*   */))?;
    if { let mut r46 = false;
    'g46: for x47 in rt::iter(&rt::g(n::G__A_TABLE_WORD))? {
    let v_word = x47;
    if rt::contains(&v_low, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_word)?, rt::k(K + 0 /*   */))?)? { r46 = true; break 'g46; }
    }
r46 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r48 = false;
    'g48: for x49 in rt::iter(&rt::g(n::G__A_TABLE_FOOD))? {
    let v_name = x49;
    if rt::contains(&v_low, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_name)?, rt::k(K + 0 /*   */))?)? { r48 = true; break 'g48; }
    }
r48 }));
}
static SIG__a_table_word_is_named: rt::Sig = rt::Sig { name: "_a_table_word_is_named", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _a_pronoun_is_in_the_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_low = V::Undef;
    v_low = rt::add(&rt::add(rt::k(K + 0 /*   */), &self::_text(&[v_understood.clone()])?)?, rt::k(K + 0 /*   */))?;
    if !{ let mut r50 = false;
    'g50: for x51 in rt::iter(&rt::g(n::G__A_CHILD_PRONOUN))? {
    let v_word = x51;
    if rt::contains(&v_low, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_word)?, rt::k(K + 0 /*   */))?)? { r50 = true; break 'g50; }
    }
r50 } {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_a_table_word_is_named(&[v_understood.clone()])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!{ let mut r52 = false;
    'g52: for x53 in rt::iter(&rt::g(n::G__AN_ADULT))? {
    let v_word = x53;
    if rt::contains(&v_low, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_word)?, rt::k(K + 0 /*   */))?)? { r52 = true; break 'g52; }
    }
r52 }));
}
static SIG__a_pronoun_is_in_the_line: rt::Sig = rt::Sig { name: "_a_pronoun_is_in_the_line", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The feeding rows' guard: the line has to be about a young child, not an adult.
///
/// A pronoun is the child only when the line names nobody grown-up. "what can i give him for
/// lunch" is a baby the chat has already named; "my nan is diabetic, what can i take to her for
/// tea" is a nan, and the first-foods paragraph answered it because the key takes a pronoun and
/// an eating verb and asks nothing else.
///
/// Stricter than `_a_pronoun_is_in_the_line` on purpose, and only the feeding rows use it: the
/// rows that answer a texture ("my mum thinks she should have lumps by now") or a food by name
/// ("my nan says give her a bit of porridge") read the adult's name as an opinion about the
/// baby's meal, which is right for them and wrong for this table's oldest question.
pub fn _a_baby_or_a_pronoun(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_low = V::Undef;
    if rt::truthy(&self::_a_baby_is_named(&[v_understood.clone()])?) {
        return Ok(V::Bool(true));
    }
    v_low = rt::add(&rt::add(rt::k(K + 0 /*   */), &self::_text(&[v_understood.clone()])?)?, rt::k(K + 0 /*   */))?;
    if !{ let mut r54 = false;
    'g54: for x55 in rt::iter(&rt::g(n::G__A_CHILD_PRONOUN))? {
    let v_word = x55;
    if rt::contains(&v_low, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_word)?, rt::k(K + 0 /*   */))?)? { r54 = true; break 'g54; }
    }
r54 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!{ let mut r56 = false;
    'g56: for x57 in rt::iter(&rt::g(n::G__AN_ADULT))? {
    let v_word = x57;
    if rt::contains(&v_low, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_word)?, rt::k(K + 0 /*   */))?)? { r56 = true; break 'g56; }
    }
r56 }));
}
static SIG__a_baby_or_a_pronoun: rt::Sig = rt::Sig { name: "_a_baby_or_a_pronoun", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line gives the child an age of a year or more.
///
/// One reader for every shape people write an age in, so the guard and the stage table cannot
/// disagree about the same line: a figure with a unit ("18 months", "4 years"), a spelled age
/// with "old" ("my two year old"), and a bare figure beside a word for an older child ("my kid
/// 4", "my daughter 6"), because nobody says "my kid 4" of a baby of four months. Beside "baby"
/// a bare figure is months, and `_age_in_months` leaves it unread, exactly as before.
pub fn _an_age_of_a_year_or_more(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_age = V::Undef;
    v_age = self::_age_in_months(&[v_understood.clone()])?;
    return Ok(V::Bool((!rt::is_none(&v_age) && rt::ge(&v_age, &V::Int(12))?)));
}
static SIG__an_age_of_a_year_or_more: rt::Sig = rt::Sig { name: "_an_age_of_a_year_or_more", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The feeding rows' other guard: a first food is for a child young enough to need one.
pub fn _of_weaning_age(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(V::Bool(!rt::truthy(&self::_an_age_of_a_year_or_more(&[v_understood.clone()])?)));
}
static SIG__of_weaning_age: rt::Sig = rt::Sig { name: "_of_weaning_age", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Whether the line is somebody asking about their own food rather than a baby's.
pub fn _says_the_speaker_is_eating(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    if { let mut r58 = false;
    'g58: for x59 in rt::iter(&rt::g(n::G__FOR_ME))? {
    let v_phrase = x59;
    if rt::contains(&v_said, &v_phrase)? { r58 = true; break 'g58; }
    }
r58 } {
        return Ok(V::Bool(true));
    }
    'l61: for x60 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w62 = x60;
        let u62 = rt::unpack(&w62, 2)?;
        v_index = u62[0].clone();
        v_word = u62[1].clone();
        if rt::contains(&rt::g(n::G__SELF_PRONOUN), &v_word)? {
            if (rt::lt(&rt::add(&v_index, &V::Int(1))?, &V::int(rt::len(&v_words)?))? && rt::contains(&rt::add(&rt::g(n::G__A_CHILD), &rt::g(n::G_BABY))?, &rt::index(&v_words, &rt::add(&v_index, &V::Int(1))?)?)?) {
                continue 'l61;
            }
            if { let mut r63 = false;
            'g63: for x64 in rt::iter(&rt::slice(&v_words, &rt::add(&v_index, &V::Int(1))?, &rt::add(&v_index, &V::Int(4))?, &V::None)?)? {
            let v_later = x64;
            if rt::contains(&rt::g(n::G__OWN_EATING), &v_later)? { r63 = true; break 'g63; }
            }
r63 } {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__says_the_speaker_is_eating: rt::Sig = rt::Sig { name: "_says_the_speaker_is_eating", params: &["words", "said"], positional: 2, vararg: false, kwarg: false };

/// Whether this line is about feeding a baby, the ages they are, or the child just named.
///
/// A food and a word of asking are not a baby. "how many calories in a slice of white bread",
/// "how much sugar is in a can of coke", "is full fat milk bad for you", "can i eat peanut
/// butter every day" and "i have a nut allergy can i eat at a curry house" all named a food and
/// asked about it, and this table answered every one of them with the baby version - the last
/// to somebody who had just said they were allergic to nuts. So the person being fed is
/// required, and there are only three ways to give them:
///
/// - the line names a baby or an age: "can my baby have cheese", "what can a 7 month old eat";
/// - the line says "she" or "him", and the chat has a baby in it a turn or two back:
///   "can she have peanut butter every day" after "my baby is 7 months old";
/// - the line names nobody at all - "what about cheese", "how much milk should i give" - and the
///   chat has a baby in it. A line that says "i" or "my" with no baby word in it is the
///   person's own lunch, whatever the chat was about.
pub fn _the_line_feeds_somebody(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_word_list = V::Undef;
    let mut v_words = V::Undef;
    let mut v_said = V::Undef;
    let mut v_padded = V::Undef;
    let mut v_stripped = V::Undef;
    let mut v_names_a_baby = V::Undef;
    let mut v_feeds = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_said_now = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_text = V::Undef;
    let mut v_earlier = V::Undef;
    v_word_list = V::list({ let mut l65: Vec<V> = Vec::new();
    for x66 in rt::iter(&{ let o67 = rt::get(&v_understood, rt::k(K + 4 /* words */))?; if rt::truthy(&o67) { o67 } else { rt::k(K + 7).clone() } })? {
    let v_word = x66;
    l65.push(rt::lower(&rt::str(&v_word))?);
    }
l65 });
    v_words = rt::b(B::set, &[v_word_list.clone()], &[])?;
    v_said = self::_text(&[v_understood.clone()])?;
    v_padded = rt::rem(rt::k(K + 28 /*  %s  */), &v_said)?;
    if (rt::eq_str(&rt::get(&v_understood, rt::k(K + 36 /* topic */))?, "pets") || rt::eq_str(&rt::get(&v_understood, rt::k(K + 37 /* topic_own */))?, "pets")) {
        if (!rt::truthy(&self::_a_baby_is_named(&[v_understood.clone()])?) && rt::is_none(&self::_age_in_months(&[v_understood.clone()])?)) {
            return Ok(V::Bool(false));
        }
    }
    if { let mut r68 = false;
    'g68: for x69 in rt::iter(&rt::g(n::G__FOR_A_GROWN_UP))? {
    let v_cue = x69;
    if rt::contains(&v_padded, &v_cue)? { r68 = true; break 'g68; }
    }
r68 } {
        return Ok(V::Bool(false));
    }
    v_stripped = self::_names_no_baby(&[v_said.clone()])?;
    v_names_a_baby = V::Bool(({ let mut r70 = false;
    'g70: for x71 in rt::iter(&rt::g(n::G__NAMES_A_BABY))? {
    let v_word = x71;
    if rt::contains(&v_stripped, &rt::rem(rt::k(K + 28 /*  %s  */), &v_word)?)? { r70 = true; break 'g70; }
    }
r70 } || rt::truthy(&rt::method(&rt::g(n::G__AGE_FIGURE), "search", &[v_stripped.clone()], &[])?)));
    v_feeds = V::Bool({ let mut r72 = false;
    'g72: for x73 in rt::iter(&rt::g(n::G__A_FEEDING_PHRASE))? {
    let v_phrase = x73;
    if rt::contains(&v_padded, &v_phrase)? { r72 = true; break 'g72; }
    }
r72 });
    if (!rt::truthy(&v_feeds) && rt::ge(&V::int(rt::len(&v_word_list)?), &V::Int(3))? && rt::meets(&v_words, &rt::g(n::G__GIVING_WATER_ASKS))?) {
        if { let mut r74 = false;
        'g74: for x75 in rt::iter(&rt::g(n::G__GIVING_WATER))? {
        let v_phrase = x75;
        if rt::contains(&v_padded, &v_phrase)? { r74 = true; break 'g74; }
        }
r74 } {
            v_feeds = V::Bool(!{ let mut r76 = false;
            'g76: for x77 in rt::iter(&rt::g(n::G__GIVING_WATER_OUT))? {
            let v_word = x77;
            if rt::contains(&v_padded, &rt::rem(rt::k(K + 28 /*  %s  */), &v_word)?)? { r76 = true; break 'g76; }
            }
r76 });
        }
    }
    if (!rt::truthy(&v_feeds) && rt::truthy(&rt::method(&rt::g(n::G__INTRODUCES_A_FOOD), "search", &[v_padded.clone()], &[])?) && !{ let mut r78 = false;
    'g78: for x79 in rt::iter(&rt::g(n::G__NOT_MY_DIET))? {
    let v_cue = x79;
    if rt::contains(&v_padded, &v_cue)? { r78 = true; break 'g78; }
    }
r78 } && { let mut r80 = false;
    'g80: for x81 in rt::iter(&rt::sub(&rt::g(n::G__ALLERGEN_FOOD), &rt::const_set(rt::k(K + 38), false))?)? {
    let v_word = x81;
    if rt::contains(&v_padded, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_word)?, rt::k(K + 0 /*   */))?)? { r80 = true; break 'g80; }
    }
r80 }) {
        v_feeds = V::Bool(true);
    }
    if (!rt::truthy(&v_names_a_baby) && !rt::truthy(&v_feeds) && rt::truthy(&self::_says_the_speaker_is_eating(&[v_word_list.clone(), v_said.clone()])?)) {
        return Ok(V::Bool(false));
    }
    if (!rt::truthy(&v_names_a_baby) && rt::truthy(&rt::method(&rt::g(n::G__WHILE_SHE_FEEDS), "search", &[v_said.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__HER_OWN_EATING), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_a_baby_is_named(&[v_understood.clone()])?) {
        return Ok(V::Bool(true));
    }
    if !rt::is_none(&self::_age_in_months(&[v_understood.clone()])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&v_feeds) {
        return Ok(V::Bool(true));
    }
    if rt::meets(&v_words, &rt::const_set(rt::k(K + 39), true))? {
        return Ok(V::Bool(!rt::truthy(&self::_the_pronoun_is_an_animal(&[v_understood.clone()])?)));
    }
    if rt::truthy(&self::_says_the_speaker_is_eating(&[v_word_list.clone(), v_said.clone()])?) {
        return Ok(V::Bool(false));
    }
    if { let mut r82 = false;
    'g82: for x83 in rt::iter(&rt::g(n::G__BABY_ACT))? {
    let v_act = x83;
    if rt::contains(&v_padded, &rt::rem(rt::k(K + 28 /*  %s  */), &v_act)?)? { r82 = true; break 'g82; }
    }
r82 } {
        return Ok(V::Bool(true));
    }
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 8 /* turns */))? } else { V::None };
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(V::Bool(false));
    }
    v_said_now = rt::lower(&rt::strip(&v_said)?)?;
    'l85: for x84 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_turn = x84;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l85;
        }
        v_text = rt::lower(&rt::strip(&rt::str(&{ let o86 = rt::get(&v_turn, rt::k(K + 9 /* user */))?; if rt::truthy(&o86) { o86 } else { rt::k(K + 5 /*  */).clone() } }))?)?;
        if (!rt::truthy(&v_text) || rt::eq(&v_text, &v_said_now)) {
            continue 'l85;
        }
        v_earlier = rt::rem(rt::k(K + 28 /*  %s  */), &v_text)?;
        if rt::truthy(&rt::method(&rt::g(n::G__AGE_FIGURE), "search", &[v_earlier.clone()], &[])?) {
            return Ok(V::Bool(true));
        }
        if { let mut r87 = false;
        'g87: for x88 in rt::iter(&rt::g(n::G__NAMES_A_BABY))? {
        let v_word = x88;
        if rt::contains(&v_earlier, &rt::rem(rt::k(K + 28 /*  %s  */), &v_word)?)? { r87 = true; break 'g87; }
        }
r87 } {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__the_line_feeds_somebody: rt::Sig = rt::Sig { name: "_the_line_feeds_somebody", params: &["understood", "memory"], positional: 2, vararg: false, kwarg: false };

/// The allergen answer, unless the line is introducing two people to each other.
pub fn _the_allergen_row(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = rt::add(&rt::add(rt::k(K + 0 /*   */), &self::_text(&[v_understood.clone()])?)?, rt::k(K + 0 /*   */))?;
    if (rt::truthy(&rt::method(&rt::g(n::G__INTRODUCING_PEOPLE), "search", &[v_text.clone()], &[])?) && !{ let mut r89 = false;
    'g89: for x90 in rt::iter(&rt::g(n::G__ALLERGEN_FOOD))? {
    let v_word = x90;
    if rt::contains(&v_text, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_word)?, rt::k(K + 0 /*   */))?)? { r89 = true; break 'g89; }
    }
r89 }) {
        return Ok(rt::k(K + 5 /*  */).clone());
    }
    return Ok(rt::g(n::G__ALLERGEN_ROW));
}
static SIG__the_allergen_row: rt::Sig = rt::Sig { name: "_the_allergen_row", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the "he" or "she" of the line points at an animal the chat named.
pub fn _the_pronoun_is_an_animal(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_places = V::Undef;
    let mut v_ref = V::Undef;
    let mut v_leans = V::Undef;
    let mut v_place = V::Undef;
    let mut v_words = V::Undef;
    v_places = V::list(vec![]);
    v_ref = rt::get(&v_understood, rt::k(K + 40 /* ref */))?;
    if rt::isa(&v_ref, &[B::dict]) {
        let _ = rt::method(&v_places, "extend", &[rt::generator({ let mut l91: Vec<V> = Vec::new();
        for x92 in rt::iter(&rt::method(&v_ref, "items", &[], &[])?)? {
        let u93 = rt::unpack(&x92, 2)?;
        let v_key = u93[0].clone();
        let v_value = u93[1].clone();
        if !(rt::contains(rt::k(K + 41), &v_key)? && rt::isa(&v_value, &[B::str])) { continue; }
        l91.push(v_value.clone());
        }
l91 })], &[])?;
    }
    v_leans = rt::get(&v_understood, rt::k(K + 42 /* leans_on */))?;
    if rt::isa(&v_leans, &[B::dict]) {
        let _ = rt::method(&v_places, "extend", &[rt::generator({ let mut l94: Vec<V> = Vec::new();
        for x95 in rt::iter(rt::k(K + 43))? {
        let v_key = x95;
        l94.push(rt::str(&{ let o96 = rt::get(&v_leans, &v_key)?; if rt::truthy(&o96) { o96 } else { rt::k(K + 5 /*  */).clone() } }));
        }
l94 })], &[])?;
    }
    'l98: for x97 in rt::iter(&v_places)? {
        v_place = x97;
        v_words = V::list({ let mut l99: Vec<V> = Vec::new();
        for x100 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 44 /* [^a-z']+ */).clone(), rt::lower(&v_place)?], &[])?)? {
        let v_word = x100;
        if !rt::truthy(&v_word) { continue; }
        l99.push(v_word.clone());
        }
l99 });
        if { let mut r101 = false;
        'g101: for x102 in rt::iter(&v_words)? {
        let v_word = x102;
        if rt::contains(&rt::g(n::G__ANIMAL), &v_word)? { r101 = true; break 'g101; }
        }
r101 } {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__the_pronoun_is_an_animal: rt::Sig = rt::Sig { name: "_the_pronoun_is_an_animal", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the "she" or "he" of the line points at a grown-up the chat named.
///
/// "my mum" behind the pronoun is a person, and a person with no age this table can read is not
/// a baby: the food rules here are for a child under three. A referent that carries a baby word
/// ("my baby", "my little one", "my son" while the chat gives him months) is not this.
pub fn _the_pronoun_is_a_grown_up(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_ref = V::Undef;
    let mut v_key = V::Undef;
    let mut v_place = V::Undef;
    let mut v_words = V::Undef;
    v_ref = rt::get(&v_understood, rt::k(K + 40 /* ref */))?;
    if !rt::isa(&v_ref, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    'l104: for x103 in rt::iter(rt::k(K + 41))? {
        v_key = x103;
        v_place = rt::get(&v_ref, &v_key)?;
        if (!rt::isa(&v_place, &[B::str]) || !rt::truthy(&rt::strip(&v_place)?)) {
            continue 'l104;
        }
        v_words = V::list({ let mut l105: Vec<V> = Vec::new();
        for x106 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 44 /* [^a-z']+ */).clone(), rt::lower(&v_place)?], &[])?)? {
        let v_word = x106;
        if !rt::truthy(&v_word) { continue; }
        l105.push(v_word.clone());
        }
l105 });
        if { let mut r107 = false;
        'g107: for x108 in rt::iter(&v_words)? {
        let v_word = x108;
        if (rt::contains(&rt::g(n::G__BABY), &v_word)? || rt::contains(&rt::g(n::G__A_CHILD_PRONOUN), &v_word)? || rt::contains(rt::k(K + 45), &v_word)?) { r107 = true; break 'g107; }
        }
r107 } {
            continue 'l104;
        }
        if { let mut r109 = false;
        'g109: for x110 in rt::iter(&v_words)? {
        let v_word = x110;
        if rt::contains(&rt::g(n::G__GROWN_UP), &v_word)? { r109 = true; break 'g109; }
        }
r109 } {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__the_pronoun_is_a_grown_up: rt::Sig = rt::Sig { name: "_the_pronoun_is_a_grown_up", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// One verdict row: the food by name, the baby, and the word that asks for a verdict.
///
/// The asking words are in the key and the baby is in `ask`. Score counts two of a key's parts
/// and the subject has to be said, so food plus asking word is already two: with the asking
/// words in `ask` instead, "can i eat bananas" and "should i give up sugar" reached rows about
/// babies. The baby is the part that makes the row this table's, so it is the part that is
/// required, and the asking words stay in the key where they rank the row against the others.
///
/// The baby is often not in the line at all: "my little one is 9 months old" then "can he have
/// strawberries", or "my baby has reflux" then "is it ok to give water". So the asking words are
/// the reach (`ask=_VERDICT_ASK`) and this reply is what decides, by reading the line and the
/// chat behind it: a baby, an age or a child in the line; an age the chat is about, read with the
/// reader the age rows use (`_age_in_the_chat`); a person pronoun in the line the follow-up
/// reader rewrote ("and egg" -> "can i give her egg"); or a baby word in the line it leans on.
/// An empty reply is how an entry says "not mine", so the answer the line had before the table
/// gets the turn.
pub fn _verdict(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_names = a[0].clone();
    let mut v_reply = a[1].clone();
    let mut v_extra = a[2].clone();
    let mut v_bias = a[3].clone();
    let mut v_own_ask = a[4].clone();
    let mut v_pronoun = a[5].clone();
    let mut v_answer = V::Undef;
    let mut v_child = V::Undef;
    v_answer = { static SIG: rt::Sig = rt::Sig { name: "answer", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; let v_names = v_names.clone(); let v_own_ask = v_own_ask.clone(); let v_reply = v_reply.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_age = V::Undef;
    let mut v_leans = V::Undef;
    let mut v_before = V::Undef;
    if rt::truthy(&self::_a_condition_of_this_food(&[v_names.clone(), v_understood.clone()])?) {
        return Ok(rt::k(K + 5 /*  */).clone());
    }
    if (!rt::is_none(&v_own_ask) && rt::truthy(&rt::call(&v_own_ask.clone(), &[v_understood.clone()], &[])?)) {
        return Ok(v_reply.clone());
    }
    if rt::truthy(&self::_a_baby_is_named(&[v_understood.clone()])?) {
        return Ok(v_reply.clone());
    }
    if rt::truthy(&self::_a_pronoun_is_in_the_line(&[v_understood.clone()])?) {
        v_age = self::_age_in_the_chat(&[v_memory.clone(), v_understood.clone()])?;
        if !rt::is_none(&v_age) {
            return Ok(if rt::le(&v_age, &rt::g(n::G__A_BABY_TILL))? { v_reply.clone() } else { rt::k(K + 5 /*  */).clone() });
        }
        if (rt::truthy(&self::_the_pronoun_is_a_grown_up(&[v_understood.clone()])?) && !rt::truthy(&self::_a_table_word_is_named(&[v_understood.clone()])?)) {
            return Ok(rt::k(K + 5 /*  */).clone());
        }
        return Ok(v_reply.clone());
    }
    v_age = self::_age_in_the_chat(&[v_memory.clone(), v_understood.clone()])?;
    if (!rt::is_none(&v_age) && rt::le(&v_age, &rt::g(n::G__A_BABY_TILL))?) {
        return Ok(v_reply.clone());
    }
    v_leans = rt::get(&v_understood, rt::k(K + 42 /* leans_on */))?;
    if (rt::isa(&v_leans, &[B::dict]) && rt::isa(&rt::get(&v_leans, rt::k(K + 4 /* words */))?, &[B::list])) {
        v_before = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::join(rt::k(K + 0 /*   */), { let mut l111: Vec<V> = Vec::new();
        for x112 in rt::iter(&rt::index(&v_leans, rt::k(K + 4 /* words */))?)? {
        let v_w = x112;
        if !rt::isa(&v_w, &[B::str]) { continue; }
        l111.push(v_w.clone());
        }
l111 })?)?, rt::k(K + 0 /*   */))?;
        if { let mut r113 = false;
        'g113: for x114 in rt::iter(&rt::add(&rt::g(n::G__BABY), &rt::g(n::G__A_CHILD_PRONOUN))?)? {
        let v_word = x114;
        if rt::contains(&v_before, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_word)?, rt::k(K + 0 /*   */))?)? { r113 = true; break 'g113; }
        }
r113 } {
            return Ok(v_reply.clone());
        }
    }
    return Ok(rt::k(K + 5 /*  */).clone());
}) };
    v_child = if rt::truthy(&v_pronoun) { rt::add(&rt::g(n::G_BABY), &rt::g(n::G__A_CHILD_PRONOUN))? } else { rt::g(n::G_BABY) };
    return Ok(crate::knowledge::lookup::entry(&[rt::add(rt::k(K + 46 /* babyfood- */), &rt::b(B::re_sub, &[rt::k(K + 47 /* [^a-z0-9]+ */).clone(), rt::k(K + 48 /* - */).clone(), rt::index(&v_names, &V::Int(0))?], &[])?)?, V::tuple(vec![v_names.clone(), v_child.clone(), rt::g(n::G__VERDICT_ASK)]), v_answer.clone(), rt::add(&rt::g(n::G_STAND_DOWN), &v_extra)?, v_bias.clone(), rt::g(n::G__VERDICT_ASK), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
}
static SIG__verdict: rt::Sig = rt::Sig { name: "_verdict", params: &["names", "reply", "extra", "bias", "own_ask", "pronoun"], positional: 6, vararg: false, kwarg: false };

/// True unless "season" here is episodes or a league: then the spice row is not the answer.
pub fn _not_a_season_of_a_show(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_low = V::Undef;
    v_low = rt::add(&rt::add(rt::k(K + 0 /*   */), &self::_text(&[v_understood.clone()])?)?, rt::k(K + 0 /*   */))?;
    if { let mut r115 = false;
    'g115: for x116 in rt::iter(&rt::add(&rt::g(n::G__BABY), &rt::g(n::G__A_CHILD))?)? {
    let v_word = x116;
    if rt::contains(&v_low, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_word)?, rt::k(K + 0 /*   */))?)? { r115 = true; break 'g115; }
    }
r115 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__SEASON_OF_A_SHOW), "search", &[v_low.clone()], &[])?)));
}
static SIG__not_a_season_of_a_show: rt::Sig = rt::Sig { name: "_not_a_season_of_a_show", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line names the child whose food this is, so the spice row may answer.
///
/// A pronoun counts, because the follow-up reader puts one in front of a lean ("and cinnamon" ->
/// "can i give her cinnamon"), but only while nothing in the line is a season of a show or a
/// league: "he only started this season" has a pronoun and is about a footballer.
pub fn _a_child_is_in_the_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_low = V::Undef;
    v_low = rt::add(&rt::add(rt::k(K + 0 /*   */), &self::_text(&[v_understood.clone()])?)?, rt::k(K + 0 /*   */))?;
    if ({ let mut r117 = false;
    'g117: for x118 in rt::iter(&rt::add(&rt::g(n::G_BABY), &rt::g(n::G__A_CHILD))?)? {
    let v_word = x118;
    if rt::contains(&v_low, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_word)?, rt::k(K + 0 /*   */))?)? { r117 = true; break 'g117; }
    }
r117 } || rt::truthy(&rt::method(&rt::g(n::G__AGE_FIGURE), "search", &[v_low.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__SEASON_OF_A_SHOW), "search", &[v_low.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r119 = false;
    'g119: for x120 in rt::iter(&rt::g(n::G__A_CHILD_PRONOUN))? {
    let v_word = x120;
    if rt::contains(&v_low, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_word)?, rt::k(K + 0 /*   */))?)? { r119 = true; break 'g119; }
    }
r119 }));
}
static SIG__a_child_is_in_the_line: rt::Sig = rt::Sig { name: "_a_child_is_in_the_line", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Whether this line, or the line it leans on, names somebody being fed.
///
/// The same test the reply makes, made before the best entry is chosen rather than after. An
/// empty reply is how a row says "not mine", but a row that says it has already taken the
/// turn: the topic the next line leans on is read from the entry that won, and the rows either
/// side lose a line they would have answered.
pub fn _a_line_that_feeds_a_baby(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_leans = V::Undef;
    let mut v_words = V::Undef;
    let mut v_carried = V::Undef;
    if rt::truthy(&self::_the_line_feeds_somebody(&[v_understood.clone(), V::dict(rt::Dict::default())])?) {
        return Ok(V::Bool(true));
    }
    v_leans = if rt::isa(&v_understood, &[B::dict]) { rt::get(&v_understood, rt::k(K + 42 /* leans_on */))? } else { V::None };
    v_words = if rt::isa(&v_leans, &[B::dict]) { rt::get(&v_leans, rt::k(K + 4 /* words */))? } else { V::None };
    if !rt::isa(&v_words, &[B::list]) {
        return Ok(V::Bool(false));
    }
    v_carried = rt::rem(rt::k(K + 28 /*  %s  */), &rt::join(rt::k(K + 0 /*   */), { let mut l122: Vec<V> = Vec::new();
    for x123 in rt::iter(&v_words)? {
    let v_word = x123;
    if !rt::isa(&v_word, &[B::str]) { continue; }
    l122.push(rt::lower(&rt::str(&v_word))?);
    }
l122 })?)?;
    if rt::truthy(&rt::method(&rt::g(n::G__AGE_FIGURE), "search", &[v_carried.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r124 = false;
    'g124: for x125 in rt::iter(&rt::g(n::G__NAMES_A_BABY))? {
    let v_word = x125;
    if rt::contains(&v_carried, &rt::rem(rt::k(K + 28 /*  %s  */), &v_word)?)? { r124 = true; break 'g124; }
    }
r124 }));
}
static SIG__a_line_that_feeds_a_baby: rt::Sig = rt::Sig { name: "_a_line_that_feeds_a_baby", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// One gate for the whole table: nobody who is not feeding a baby is answered from it.
///
/// The check is done here, once, rather than in every row: a row that names a food is one
/// sentence away from the same question an adult asks about their own lunch, and the two are
/// told apart by who is named, not by the food. A row's own reply callable still runs inside.
pub fn _only_for_a_baby(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_row = a[0].clone();
    let mut v_reply = V::Undef;
    let mut v_gated = V::Undef;
    v_reply = rt::getattr(&v_row, "reply")?;
    v_gated = { static SIG: rt::Sig = rt::Sig { name: "gated", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; let v_reply = v_reply.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    if !rt::truthy(&self::_the_line_feeds_somebody(&[v_understood.clone(), v_memory.clone()])?) {
        return Ok(V::None);
    }
    return Ok(if rt::truthy(&rt::b(B::callable, &[v_reply.clone()], &[])?) { rt::call(&v_reply.clone(), &[v_memory.clone(), v_understood.clone()], &[])? } else { v_reply.clone() });
}) };
    let w126 = v_gated.clone();
    rt::setattr(&v_row, "reply", w126)?;
    if rt::is_none(&rt::b(B::getattr_, &[v_row.clone(), rt::k(K + 49 /* guard */).clone(), V::None], &[])?) {
        let w127 = rt::g(n::G__a_line_that_feeds_a_baby);
        rt::setattr(&v_row, "guard", w127)?;
    }
    return Ok(v_row.clone());
}
static SIG__only_for_a_baby: rt::Sig = rt::Sig { name: "_only_for_a_baby", params: &["row"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G__the_water_ask, rt::def(&SIG__the_water_ask, vec![], self::_the_water_ask));
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_not_the_heat_of_an_argument, rt::import_from(crate::knowledge::lookup::ID, "not_the_heat_of_an_argument")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 50).clone());
    rt::gset(n::G__BABY, rt::k(K + 51).clone());
    rt::gset(n::G_AGE, rt::k(K + 52).clone());
    rt::gset(n::G_BABY, rt::add(&rt::g_checked(n::G__BABY, "_BABY")?, &rt::g_checked(n::G_AGE, "AGE")?)?);
    rt::gset(n::G__UNIT_WITHOUT_FIGURE, rt::k(K + 31).clone());
    rt::gset(n::G_EATING, rt::k(K + 53).clone());
    rt::gset(n::G__THE_REFUSAL_WORDS, rt::k(K + 54).clone());
    rt::gset(n::G_NOT_A_MENU, rt::k(K + 55).clone());
    rt::gset(n::G__HOW_MUCH_MILK, rt::k(K + 56).clone());
    rt::gset(n::G_NOT_A_BABY, rt::k(K + 57).clone());
    rt::gset(n::G_WEANING_ELSEWHERE, rt::k(K + 58).clone());
    rt::gset(n::G_A_BODY_LUMP, rt::k(K + 59).clone());
    rt::gset(n::G_NOT_AN_AGE, rt::k(K + 60).clone());
    rt::gset(n::G_SPICE_NAMES, rt::k(K + 61).clone());
    rt::gset(n::G_NOT_ABOUT_WATER, rt::k(K + 62).clone());
    rt::gset(n::G_JOB_WORDS, rt::k(K + 63).clone());
    rt::gset(n::G_STAND_DOWN, rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_NOT_A_MENU, "NOT_A_MENU")?, &rt::g_checked(n::G__HOW_MUCH_MILK, "_HOW_MUCH_MILK")?)?, &rt::g_checked(n::G_NOT_A_BABY, "NOT_A_BABY")?)?, &rt::g_checked(n::G_WEANING_ELSEWHERE, "WEANING_ELSEWHERE")?)?, &rt::g_checked(n::G_NOT_AN_AGE, "NOT_AN_AGE")?)?, &rt::g_checked(n::G_SPICE_NAMES, "SPICE_NAMES")?)?, &rt::g_checked(n::G_NOT_ABOUT_WATER, "NOT_ABOUT_WATER")?)?, &rt::g_checked(n::G_JOB_WORDS, "JOB_WORDS")?)?);
    rt::gset(n::G_BOOK_WORDS, rt::k(K + 64).clone());
    rt::gset(n::G_STAGES, rt::k(K + 65).clone());
    rt::gset(n::G__NUMBER_WORDS, rt::k(K + 66).clone());
    rt::gset(n::G_FOODS, V::tuple({ let mut i128: Vec<V> = Vec::new();
i128.push(rt::k(K + 67).clone());
i128.push(rt::k(K + 68).clone());
i128.push(rt::k(K + 69).clone());
i128.push(rt::k(K + 70).clone());
i128.push(rt::k(K + 71).clone());
i128.push(rt::k(K + 72).clone());
i128.push(rt::k(K + 73).clone());
i128.push(rt::k(K + 74).clone());
i128.push(rt::k(K + 75).clone());
i128.push(rt::k(K + 76).clone());
i128.push(rt::k(K + 77).clone());
i128.push({ let mut d129 = rt::Dict::default();
rt::dict_put(&mut d129, rt::k(K + 78 /* names */).clone(), rt::k(K + 79).clone())?;
rt::dict_put(&mut d129, rt::k(K + 80 /* own_ask */).clone(), rt::g(n::G__the_water_ask))?;
rt::dict_put(&mut d129, rt::k(K + 81 /* extra */).clone(), rt::k(K + 82).clone())?;
rt::dict_put(&mut d129, rt::k(K + 27 /* reply */).clone(), rt::k(K + 83).clone())?;
V::dict(d129) });
i128.push(rt::k(K + 84).clone());
i128.push(rt::k(K + 85).clone());
i128.push(rt::k(K + 86).clone());
i128.push(rt::k(K + 87).clone());
i128.push(rt::k(K + 88).clone());
i128.push(rt::k(K + 89).clone());
i128.push(rt::k(K + 90).clone());
i128.push(rt::k(K + 91).clone());
i128.push(rt::k(K + 92).clone());
i128.push(rt::k(K + 93).clone());
i128.push(rt::k(K + 94).clone());
i128.push(rt::k(K + 95).clone());
i128.push(rt::k(K + 96).clone());
i128.push(rt::k(K + 97).clone());
i128.push(rt::k(K + 98).clone());
i128.push(rt::k(K + 99).clone());
i128.push(rt::k(K + 100).clone());
i128.push(rt::k(K + 101).clone());
i128.push(rt::k(K + 102).clone());
i128.push(rt::k(K + 103).clone());
i128.push(rt::k(K + 104).clone());
i128.push(rt::k(K + 105).clone()); i128 }));
    rt::gset(n::G__FIRST_FOODS, rt::k(K + 106).clone());
    rt::gset(n::G__WHAT_TO_FEED, rt::k(K + 107).clone());
    rt::gset(n::G__text, rt::def(&SIG__text, vec![], self::_text));
    rt::gset(n::G__AGE_FIGURE, rt::pattern(rt::k(K + 108), &V::Int(0))?);
    rt::gset(n::G__age_in_the_chat, rt::def(&SIG__age_in_the_chat, vec![], self::_age_in_the_chat));
    rt::gset(n::G__age_in_months, rt::def(&SIG__age_in_months, vec![], self::_age_in_months));
    rt::gset(n::G__NUMBER_WORDS_AT, { let mut d130 = rt::Dict::default();
    for x131 in rt::iter(&rt::b(B::enumerate, &[rt::g_checked(n::G__NUMBER_WORDS, "_NUMBER_WORDS")?], &[])?)? {
    let u132 = rt::unpack(&x131, 2)?;
    let v_index = u132[0].clone();
    let v_word = u132[1].clone();
    let (a130, b130) = (v_word.clone(), rt::add(&v_index, &V::Int(1))?);
    rt::dict_put(&mut d130, a130, b130)?;
    }
V::dict(d130) });
    rt::gset(n::G__stage, rt::def(&SIG__stage, vec![], self::_stage));
    rt::gset(n::G__MILK_WORDS, rt::k(K + 109).clone());
    rt::gset(n::G__MILK_HOW_MUCH, rt::k(K + 110).clone());
    rt::gset(n::G__NOT_A_BABY_MILK, rt::k(K + 111).clone());
    rt::gset(n::G__A_DRINK, rt::k(K + 112).clone());
    rt::gset(n::G__A_COUNT, rt::k(K + 113).clone());
    rt::gset(n::G__THE_CHILD, rt::k(K + 114).clone());
    rt::gset(n::G__MILK_UNDER_SIX, rt::k(K + 115).clone());
    rt::gset(n::G__MILK_SIX_TO_TWELVE, rt::k(K + 116).clone());
    rt::gset(n::G__MILK_OVER_ONE, rt::k(K + 117).clone());
    rt::gset(n::G__WATER_UNDER_SIX, rt::k(K + 118).clone());
    rt::gset(n::G__WATER_OVER_ONE, rt::k(K + 119).clone());
    rt::gset(n::G__WATER_NO_AGE, rt::k(K + 118).clone());
    rt::gset(n::G__WATER_JUICE, rt::k(K + 120).clone());
    rt::gset(n::G__how_much_water, rt::def(&SIG__how_much_water, vec![], self::_how_much_water));
    rt::gset(n::G__milk_volume, rt::def(&SIG__milk_volume, vec![], self::_milk_volume));
    rt::gset(n::G__DRINK_UNDER_SIX, rt::k(K + 121).clone());
    rt::gset(n::G__DRINK_SIX_TO_TWELVE, rt::k(K + 122).clone());
    rt::gset(n::G__DRINK_OVER_ONE, rt::k(K + 123).clone());
    rt::gset(n::G__what_a_baby_drinks, rt::def(&SIG__what_a_baby_drinks, vec![], self::_what_a_baby_drinks));
    rt::gset(n::G__SNACK, rt::k(K + 124).clone());
    rt::gset(n::G__SNACK_CHILD, rt::add(&rt::add(&rt::g_checked(n::G__BABY, "_BABY")?, &rt::g_checked(n::G_AGE, "AGE")?)?, rt::k(K + 125))?);
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G__NOT_A_SNACK, rt::k(K + 126).clone());
    rt::gset(n::G__SNACK_UNDER_SIX, rt::k(K + 127).clone());
    rt::gset(n::G__SNACK_SIX_TO_TWELVE, rt::k(K + 128).clone());
    rt::gset(n::G__SNACK_OVER_ONE, rt::k(K + 129).clone());
    rt::gset(n::G__snacks, rt::def(&SIG__snacks, vec![], self::_snacks));
    rt::gset(n::G__says_what_they_eat, rt::def(&SIG__says_what_they_eat, vec![], self::_says_what_they_eat));
    rt::gset(n::G__PLANT_MILK_BABY, rt::k(K + 130).clone());
    rt::gset(n::G__PLANT_MILK_RICE, rt::k(K + 131).clone());
    rt::gset(n::G__PLANT_MILK_CHILD, rt::k(K + 132).clone());
    rt::gset(n::G__plant_milk, rt::def(&SIG__plant_milk, vec![], self::_plant_milk));
    rt::gset(n::G__by_age, rt::def(&SIG__by_age, vec![], self::_by_age));
    rt::gset(n::G__VERDICT_ASK, rt::k(K + 133).clone());
    rt::gset(n::G__A_CHILD, rt::k(K + 134).clone());
    rt::gset(n::G__NAMES_A_BABY, rt::add(&V::tuple({ let mut l133: Vec<V> = Vec::new();
    for x134 in rt::iter(&rt::g_checked(n::G_BABY, "BABY")?)? {
    let v_word = x134;
    if !!rt::contains(&rt::g_checked(n::G__UNIT_WITHOUT_FIGURE, "_UNIT_WITHOUT_FIGURE")?, &v_word)? { continue; }
    l133.push(v_word.clone());
    }
l133 }), &rt::g_checked(n::G__A_CHILD, "_A_CHILD")?)?);
    rt::gset(n::G__FOR_A_GROWN_UP, rt::k(K + 135).clone());
    rt::gset(n::G__NOT_A_BABY_NAME, rt::k(K + 136).clone());
    rt::gset(n::G__names_no_baby, rt::def(&SIG__names_no_baby, vec![], self::_names_no_baby));
    rt::gset(n::G__A_RATE_IN_MONTHS, rt::pattern(rt::k(K + 137 /* \\b(?:a|per|each|every|the)\\s+month\\b */), &V::Int(2))?);
    rt::gset(n::G__a_baby_is_named, rt::def(&SIG__a_baby_is_named, vec![], self::_a_baby_is_named));
    rt::gset(n::G__A_BABY_TILL, V::Int(36));
    rt::gset(n::G__A_CHILD_PRONOUN, rt::k(K + 138).clone());
    rt::gset(n::G__A_ORGAN, rt::k(K + 139 /* (?:liver|kidneys?|hearts?) */).clone());
    rt::gset(n::G__A_CONDITION, rt::pattern(&rt::add(&rt::add(rt::k(K + 140 /* \\b( */), &rt::g_checked(n::G__A_ORGAN, "_A_ORGAN")?)?, rt::k(K + 141))?, &V::Int(2))?);
    rt::gset(n::G__a_condition_of_this_food, rt::def(&SIG__a_condition_of_this_food, vec![], self::_a_condition_of_this_food));
    rt::gset(n::G__AN_ADULT, rt::k(K + 142).clone());
    rt::gset(n::G__A_TABLE_WORD, rt::k(K + 143).clone());
    rt::gset(n::G__A_TABLE_FOOD, rt::freeze({ let mut t135 = rt::Set::default();
    for x136 in rt::iter(&rt::g_checked(n::G_FOODS, "FOODS")?)? {
    let v_food = x136;
    for x137 in rt::iter(&rt::index(&v_food, rt::k(K + 78 /* names */))?)? {
    let v_name = x137;
    let y135 = v_name.clone();
    rt::set_put(&mut t135, y135)?;
    }
    }
t135 }));
    rt::gset(n::G__a_table_word_is_named, rt::def(&SIG__a_table_word_is_named, vec![], self::_a_table_word_is_named));
    rt::gset(n::G__a_pronoun_is_in_the_line, rt::def(&SIG__a_pronoun_is_in_the_line, vec![], self::_a_pronoun_is_in_the_line));
    rt::gset(n::G__a_baby_or_a_pronoun, rt::def(&SIG__a_baby_or_a_pronoun, vec![], self::_a_baby_or_a_pronoun));
    rt::gset(n::G__OLDER_CHILD_WORD, rt::k(K + 144).clone());
    rt::gset(n::G__A_BARE_YEAR_FIGURE, rt::pattern(rt::k(K + 145), &V::Int(0))?);
    rt::gset(n::G__an_age_of_a_year_or_more, rt::def(&SIG__an_age_of_a_year_or_more, vec![], self::_an_age_of_a_year_or_more));
    rt::gset(n::G__of_weaning_age, rt::def(&SIG__of_weaning_age, vec![], self::_of_weaning_age));
    rt::gset(n::G__SELF_PRONOUN, rt::k(K + 146).clone());
    rt::gset(n::G__OWN_EATING, rt::k(K + 147).clone());
    rt::gset(n::G__FOR_ME, rt::k(K + 148).clone());
    rt::gset(n::G__BABY_ACT, rt::k(K + 149).clone());
    rt::gset(n::G__INTRODUCES_A_FOOD, rt::pattern(rt::k(K + 150), &V::Int(0))?);
    rt::gset(n::G__NOT_MY_DIET, rt::k(K + 151).clone());
    rt::gset(n::G__A_FEEDING_PHRASE, rt::k(K + 152).clone());
    rt::gset(n::G__GIVING_WATER, rt::k(K + 153).clone());
    rt::gset(n::G__GIVING_WATER_ASKS, rt::b(B::frozenset, &[rt::split(rt::k(K + 154 /* when can should how howmuch age what */))?], &[])?);
    rt::gset(n::G__GIVING_WATER_OUT, rt::b(B::frozenset, &[rt::split(rt::k(K + 155))?], &[])?);
    rt::gset(n::G__WHILE_SHE_FEEDS, rt::pattern(rt::k(K + 156), &V::Int(2))?);
    rt::gset(n::G__HER_OWN_EATING, rt::pattern(rt::k(K + 157), &V::Int(2))?);
    rt::gset(n::G__says_the_speaker_is_eating, rt::def(&SIG__says_the_speaker_is_eating, vec![], self::_says_the_speaker_is_eating));
    rt::gset(n::G__the_line_feeds_somebody, rt::def(&SIG__the_line_feeds_somebody, vec![], self::_the_line_feeds_somebody));
    rt::gset(n::G__ALLERGEN_ROW, rt::k(K + 158).clone());
    rt::gset(n::G__ALLERGEN_FOOD, rt::b(B::frozenset, &[rt::k(K + 159).clone()], &[])?);
    rt::gset(n::G__INTRODUCING_PEOPLE, rt::pattern(rt::k(K + 160), &V::Int(0))?);
    rt::gset(n::G__the_allergen_row, rt::def(&SIG__the_allergen_row, vec![], self::_the_allergen_row));
    rt::gset(n::G__GROWN_UP, rt::k(K + 161).clone());
    rt::gset(n::G__ANIMAL, rt::k(K + 162).clone());
    rt::gset(n::G__the_pronoun_is_an_animal, rt::def(&SIG__the_pronoun_is_an_animal, vec![], self::_the_pronoun_is_an_animal));
    rt::gset(n::G__the_pronoun_is_a_grown_up, rt::def(&SIG__the_pronoun_is_a_grown_up, vec![], self::_the_pronoun_is_a_grown_up));
    rt::gset(n::G__verdict, rt::def(&SIG__verdict, vec![V::Undef, V::Undef, rt::k(K + 7).clone(), V::Int(0), V::None, V::Bool(false)], self::_verdict));
    rt::gset(n::G__SEASON_OF_A_SHOW, rt::pattern(rt::k(K + 163), &V::Int(0))?);
    rt::gset(n::G__not_a_season_of_a_show, rt::def(&SIG__not_a_season_of_a_show, vec![], self::_not_a_season_of_a_show));
    rt::gset(n::G__a_child_is_in_the_line, rt::def(&SIG__a_child_is_in_the_line, vec![], self::_a_child_is_in_the_line));
    rt::gset(n::G__WAKE_TO_FEED_KEY, V::tuple(vec![rt::k(K + 164).clone(), rt::add(&rt::g_checked(n::G_BABY, "BABY")?, rt::k(K + 165))?]));
    rt::gset(n::G__WAKE_TO_FEED_WORDS, rt::freeze({ let mut t138 = rt::Set::default();
    for x139 in rt::iter(&rt::g_checked(n::G__WAKE_TO_FEED_KEY, "_WAKE_TO_FEED_KEY")?)? {
    let v_part = x139;
    for x140 in rt::iter(&v_part)? {
    let v_word = x140;
    let y138 = v_word.clone();
    rt::set_put(&mut t138, y138)?;
    }
    }
t138 }));
    Ok(())
}

fn init_2() -> R<()> {
    rt::gset(n::G_ENTRIES, rt::add(&V::list({ let mut i141: Vec<V> = Vec::new();
i141.push(crate::knowledge::lookup::entry(&[rt::k(K + 166 /* babyfood-by-age */).clone(), V::tuple(vec![rt::g_checked(n::G__WHAT_TO_FEED, "_WHAT_TO_FEED")?, rt::g_checked(n::G_AGE, "AGE")?, rt::g_checked(n::G_EATING, "EATING")?]), rt::g(n::G__by_age), rt::add(&rt::g_checked(n::G_STAND_DOWN, "STAND_DOWN")?, rt::k(K + 167))?, V::Int(1), rt::g_checked(n::G_AGE, "AGE")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_baby_or_a_pronoun), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i141.push(crate::knowledge::lookup::entry(&[rt::k(K + 168 /* babyfood-family-food */).clone(), V::tuple(vec![rt::add(&rt::g_checked(n::G__BABY, "_BABY")?, rt::k(K + 169))?, rt::k(K + 170).clone()]), rt::k(K + 171).clone(), rt::add(&rt::g_checked(n::G_NOT_A_MENU, "NOT_A_MENU")?, &rt::g_checked(n::G_NOT_A_BABY, "NOT_A_BABY")?)?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i141.push(crate::knowledge::lookup::entry(&[rt::k(K + 172 /* babyfood-finger-foods */).clone(), rt::k(K + 173).clone(), rt::k(K + 174).clone(), rt::add(&rt::add(&rt::g_checked(n::G_NOT_A_MENU, "NOT_A_MENU")?, &rt::g_checked(n::G_NOT_A_BABY, "NOT_A_BABY")?)?, rt::k(K + 175))?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i141.push(crate::knowledge::lookup::entry(&[rt::k(K + 176 /* babyfood-a-spoon */).clone(), V::tuple(vec![rt::k(K + 177).clone(), rt::add(&rt::g_checked(n::G_BABY, "BABY")?, rt::k(K + 178))?]), rt::k(K + 179).clone(), rt::add(&rt::add(&rt::g_checked(n::G_NOT_A_MENU, "NOT_A_MENU")?, &rt::g_checked(n::G_NOT_A_BABY, "NOT_A_BABY")?)?, rt::k(K + 180))?, V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i141.push(crate::knowledge::lookup::entry(&[rt::k(K + 181 /* babyfood-refusing-a-cup */).clone(), V::tuple(vec![rt::k(K + 182).clone(), rt::add(&rt::g_checked(n::G_BABY, "BABY")?, rt::k(K + 183))?]), rt::k(K + 184).clone(), rt::add(&rt::add(&rt::g_checked(n::G_NOT_A_BABY, "NOT_A_BABY")?, &V::tuple({ let mut l142: Vec<V> = Vec::new();
    for x143 in rt::iter(&rt::g_checked(n::G_NOT_A_MENU, "NOT_A_MENU")?)? {
    let v_word = x143;
    if !!rt::contains(rt::k(K + 185), &v_word)? { continue; }
    l142.push(v_word.clone());
    }
l142 }))?, rt::k(K + 186))?, V::Int(5), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i141.push(crate::knowledge::lookup::entry(&[rt::k(K + 187 /* babyfood-stopping-formula */).clone(), V::tuple(vec![rt::k(K + 188).clone(), rt::add(&rt::g_checked(n::G_BABY, "BABY")?, rt::k(K + 189))?]), rt::k(K + 190).clone(), rt::add(&rt::g_checked(n::G_NOT_A_BABY, "NOT_A_BABY")?, &V::tuple({ let mut l144: Vec<V> = Vec::new();
    for x145 in rt::iter(&rt::g_checked(n::G_NOT_A_MENU, "NOT_A_MENU")?)? {
    let v_word = x145;
    if !!rt::eq_str(&v_word, "formula") { continue; }
    l144.push(v_word.clone());
    }
l144 }))?, V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i141.push(crate::knowledge::lookup::entry(&[rt::k(K + 192 /* babyfood-which-formula */).clone(), rt::k(K + 193).clone(), rt::k(K + 194).clone(), rt::k(K + 195).clone(), V::Int(3), rt::k(K + 196).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i141.push(crate::knowledge::lookup::entry(&[rt::k(K + 197 /* babyfood-introducing-a-cup */).clone(), rt::k(K + 198).clone(), rt::k(K + 199).clone(), rt::add(&rt::add(&rt::g_checked(n::G_NOT_A_MENU, "NOT_A_MENU")?, &rt::g_checked(n::G_NOT_A_BABY, "NOT_A_BABY")?)?, rt::k(K + 200))?, V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i141.push(crate::knowledge::lookup::entry(&[rt::k(K + 201 /* babyfood-butter-and-oil */).clone(), V::tuple(vec![rt::k(K + 202).clone(), rt::add(&rt::g_checked(n::G_BABY, "BABY")?, rt::k(K + 203))?]), rt::k(K + 204).clone(), rt::add(&rt::add(&rt::g_checked(n::G_NOT_A_MENU, "NOT_A_MENU")?, &rt::g_checked(n::G_NOT_A_BABY, "NOT_A_BABY")?)?, rt::k(K + 205))?, V::Int(3), rt::add(&rt::g_checked(n::G_BABY, "BABY")?, rt::k(K + 206))?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i141.push(crate::knowledge::lookup::entry(&[rt::k(K + 207 /* babyfood-spices-and-herbs */).clone(), V::tuple(vec![rt::add(&rt::g_checked(n::G_SPICE_NAMES, "SPICE_NAMES")?, rt::k(K + 208))?, rt::g_checked(n::G_BABY, "BABY")?]), rt::k(K + 209).clone(), rt::add(&rt::add(&rt::g_checked(n::G_NOT_A_MENU, "NOT_A_MENU")?, &rt::g_checked(n::G_NOT_A_BABY, "NOT_A_BABY")?)?, rt::k(K + 210))?, V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_child_is_in_the_line), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i141.push(crate::knowledge::lookup::entry(&[rt::k(K + 211 /* babyfood-eczema-and-egg */).clone(), rt::k(K + 212).clone(), rt::k(K + 213).clone(), rt::add(&rt::add(&rt::g_checked(n::G_NOT_A_BABY, "NOT_A_BABY")?, &V::tuple({ let mut l146: Vec<V> = Vec::new();
    for x147 in rt::iter(&rt::g_checked(n::G_NOT_A_MENU, "NOT_A_MENU")?)? {
    let v_word = x147;
    if !!rt::eq_str(&v_word, "eczema") { continue; }
    l146.push(v_word.clone());
    }
l146 }))?, rt::k(K + 215))?, V::Int(8), rt::k(K + 216).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i141.push(crate::knowledge::lookup::entry(&[rt::k(K + 217 /* babyfood-which-milk */).clone(), V::tuple(vec![rt::k(K + 218).clone(), rt::add(&rt::add(&rt::g_checked(n::G_BABY, "BABY")?, &rt::g_checked(n::G_AGE, "AGE")?)?, rt::k(K + 219))?]), rt::g(n::G__milk_volume), rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_NOT_A_MENU, "NOT_A_MENU")?, &rt::g_checked(n::G_NOT_A_BABY, "NOT_A_BABY")?)?, &rt::g_checked(n::G_WEANING_ELSEWHERE, "WEANING_ELSEWHERE")?)?, &rt::g_checked(n::G__NOT_A_BABY_MILK, "_NOT_A_BABY_MILK")?)?, V::Int(3), rt::add(&rt::add(&rt::g_checked(n::G_BABY, "BABY")?, &rt::g_checked(n::G_AGE, "AGE")?)?, rt::k(K + 220))?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i141.push(crate::knowledge::lookup::entry(&[rt::k(K + 221 /* babyfood-plant-milks */).clone(), V::tuple(vec![rt::k(K + 222).clone(), rt::add(&rt::add(&rt::g_checked(n::G_BABY, "BABY")?, &rt::g_checked(n::G_AGE, "AGE")?)?, rt::k(K + 223))?]), rt::g(n::G__plant_milk), rt::add(&rt::add(&rt::g_checked(n::G_NOT_A_MENU, "NOT_A_MENU")?, &rt::g_checked(n::G_NOT_A_BABY, "NOT_A_BABY")?)?, &rt::g_checked(n::G_WEANING_ELSEWHERE, "WEANING_ELSEWHERE")?)?, V::Int(4), rt::k(K + 223).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i141.push(crate::knowledge::lookup::entry(&[rt::k(K + 224 /* babyfood-how-much-milk */).clone(), V::tuple(vec![rt::g_checked(n::G__MILK_WORDS, "_MILK_WORDS")?, rt::g_checked(n::G__MILK_HOW_MUCH, "_MILK_HOW_MUCH")?, rt::g_checked(n::G__A_DRINK, "_A_DRINK")?]), rt::g(n::G__milk_volume), rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_NOT_A_MENU, "NOT_A_MENU")?, &rt::g_checked(n::G_NOT_A_BABY, "NOT_A_BABY")?)?, &rt::g_checked(n::G_WEANING_ELSEWHERE, "WEANING_ELSEWHERE")?)?, &rt::g_checked(n::G__NOT_A_BABY_MILK, "_NOT_A_BABY_MILK")?)?, V::Int(2), rt::add(&rt::add(&rt::g_checked(n::G_BABY, "BABY")?, &rt::g_checked(n::G_AGE, "AGE")?)?, &rt::g_checked(n::G__THE_CHILD, "_THE_CHILD")?)?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i141.push(crate::knowledge::lookup::entry(&[rt::k(K + 225 /* babyfood-what-a-baby-drinks */).clone(), V::tuple(vec![rt::g_checked(n::G_BABY, "BABY")?, rt::k(K + 226).clone()]), rt::g(n::G__what_a_baby_drinks), rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_NOT_A_MENU, "NOT_A_MENU")?, &rt::g_checked(n::G_NOT_A_BABY, "NOT_A_BABY")?)?, &rt::g_checked(n::G__NOT_A_BABY_MILK, "_NOT_A_BABY_MILK")?)?, &rt::g_checked(n::G__A_COUNT, "_A_COUNT")?)?, V::Int(4), rt::add(&rt::g_checked(n::G_BABY, "BABY")?, &rt::g_checked(n::G_AGE, "AGE")?)?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i141.push(crate::knowledge::lookup::entry(&[rt::k(K + 227 /* babyfood-getting-enough */).clone(), V::tuple(vec![rt::g_checked(n::G_BABY, "BABY")?, rt::k(K + 228).clone()]), rt::k(K + 229).clone(), rt::add(&rt::add(&rt::g_checked(n::G_NOT_A_MENU, "NOT_A_MENU")?, &rt::g_checked(n::G_NOT_A_BABY, "NOT_A_BABY")?)?, rt::k(K + 230))?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i141.push(crate::knowledge::lookup::entry(&[rt::k(K + 231 /* babyfood-ready-for-solids */).clone(), V::tuple(vec![rt::add(&rt::g_checked(n::G_BABY, "BABY")?, &rt::g_checked(n::G__A_CHILD_PRONOUN, "_A_CHILD_PRONOUN")?)?, rt::k(K + 232).clone()]), rt::k(K + 233).clone(), rt::add(&rt::g_checked(n::G_STAND_DOWN, "STAND_DOWN")?, &rt::g_checked(n::G_BOOK_WORDS, "BOOK_WORDS")?)?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_baby_or_a_pronoun), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i141.push(crate::knowledge::lookup::entry(&[rt::k(K + 234 /* babyfood-what-to-feed */).clone(), V::tuple(vec![rt::g_checked(n::G__WHAT_TO_FEED, "_WHAT_TO_FEED")?, rt::add(&rt::g_checked(n::G_BABY, "BABY")?, &rt::g_checked(n::G__A_CHILD_PRONOUN, "_A_CHILD_PRONOUN")?)?]), rt::g_checked(n::G__FIRST_FOODS, "_FIRST_FOODS")?, rt::add(&rt::g_checked(n::G_STAND_DOWN, "STAND_DOWN")?, rt::k(K + 235))?, V::Int(0), rt::add(&rt::g_checked(n::G_EATING, "EATING")?, rt::k(K + 236))?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["u"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_u = a[0].clone();
    Ok({ let o148 = self::_a_baby_or_a_pronoun(&[v_u.clone()])?; if !rt::truthy(&o148) { o148 } else { self::_of_weaning_age(&[v_u.clone()])? } })
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i141.push(crate::knowledge::lookup::entry(&[rt::k(K + 237 /* babyfood-baby-led-weaning */).clone(), rt::k(K + 238).clone(), rt::k(K + 239).clone(), rt::add(&rt::g_checked(n::G_NOT_A_MENU, "NOT_A_MENU")?, &rt::g_checked(n::G_NOT_A_BABY, "NOT_A_BABY")?)?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i141.push(crate::knowledge::lookup::entry(&[rt::k(K + 240 /* babyfood-puree */).clone(), V::tuple(vec![rt::g_checked(n::G_BABY, "BABY")?, rt::k(K + 241).clone()]), rt::k(K + 242).clone(), rt::add(&rt::g_checked(n::G_STAND_DOWN, "STAND_DOWN")?, &rt::g_checked(n::G_A_BODY_LUMP, "A_BODY_LUMP")?)?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i141.push(crate::knowledge::lookup::entry(&[rt::k(K + 243 /* babyfood-allergens */).clone(), V::tuple(vec![rt::g_checked(n::G_BABY, "BABY")?, rt::k(K + 244).clone()]), rt::g(n::G__the_allergen_row), rt::g_checked(n::G_STAND_DOWN, "STAND_DOWN")?, V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i141.push(crate::knowledge::lookup::entry(&[rt::k(K + 245 /* babyfood-first-taste */).clone(), rt::k(K + 246).clone(), rt::k(K + 247).clone(), rt::add(&rt::g_checked(n::G_STAND_DOWN, "STAND_DOWN")?, rt::k(K + 248))?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i141.push(crate::knowledge::lookup::entry(&[rt::k(K + 249 /* babyfood-snacks */).clone(), V::tuple(vec![rt::g_checked(n::G__SNACK, "_SNACK")?, rt::g_checked(n::G__SNACK_CHILD, "_SNACK_CHILD")?]), rt::g(n::G__snacks), rt::add(&rt::add(&rt::g_checked(n::G_NOT_A_MENU, "NOT_A_MENU")?, &rt::g_checked(n::G_NOT_A_BABY, "NOT_A_BABY")?)?, &rt::g_checked(n::G__NOT_A_SNACK, "_NOT_A_SNACK")?)?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i141.push(crate::knowledge::lookup::entry(&[rt::k(K + 250 /* babyfood-shop-bought */).clone(), rt::k(K + 251).clone(), rt::k(K + 252).clone(), rt::add(&rt::add(&rt::g_checked(n::G_NOT_A_MENU, "NOT_A_MENU")?, &rt::g_checked(n::G_NOT_A_BABY, "NOT_A_BABY")?)?, rt::k(K + 253))?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i141.push(crate::knowledge::lookup::entry(&[rt::k(K + 254 /* babyfood-ice-cream */).clone(), V::tuple(vec![rt::k(K + 255).clone(), rt::add(&rt::g_checked(n::G_BABY, "BABY")?, rt::k(K + 256))?]), rt::k(K + 257).clone(), rt::add(&rt::g_checked(n::G_NOT_A_MENU, "NOT_A_MENU")?, &rt::g_checked(n::G_NOT_A_BABY, "NOT_A_BABY")?)?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i141.push(crate::knowledge::lookup::entry(&[rt::k(K + 258 /* babyfood-only-milk */).clone(), V::tuple(vec![rt::k(K + 259).clone(), rt::add(&rt::add(&rt::g_checked(n::G_BABY, "BABY")?, &rt::g_checked(n::G__A_CHILD_PRONOUN, "_A_CHILD_PRONOUN")?)?, rt::k(K + 260))?]), rt::k(K + 261).clone(), rt::add(&V::tuple({ let mut l149: Vec<V> = Vec::new();
    for x150 in rt::iter(&rt::add(&rt::add(&rt::g_checked(n::G_NOT_A_MENU, "NOT_A_MENU")?, &rt::g_checked(n::G_NOT_A_BABY, "NOT_A_BABY")?)?, rt::k(K + 262))?)? {
    let v_word = x150;
    if !!rt::contains(&rt::g_checked(n::G__THE_REFUSAL_WORDS, "_THE_REFUSAL_WORDS")?, &v_word)? { continue; }
    l149.push(v_word.clone());
    }
l149 }), rt::k(K + 263))?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["u"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_u = a[0].clone();
    Ok({ let o151 = self::_a_baby_is_named(&[v_u.clone()])?; if rt::truthy(&o151) { o151 } else { self::_a_pronoun_is_in_the_line(&[v_u.clone()])? } })
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i141.push(crate::knowledge::lookup::entry(&[rt::k(K + 264 /* babyfood-lumpy-food */).clone(), V::tuple(vec![rt::k(K + 265).clone(), rt::add(&rt::add(&rt::g_checked(n::G__BABY, "_BABY")?, &rt::g_checked(n::G__THE_CHILD, "_THE_CHILD")?)?, rt::k(K + 266))?]), rt::k(K + 267).clone(), rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_NOT_A_BABY, "NOT_A_BABY")?, &rt::g_checked(n::G_WEANING_ELSEWHERE, "WEANING_ELSEWHERE")?)?, &rt::g_checked(n::G__HOW_MUCH_MILK, "_HOW_MUCH_MILK")?)?, rt::k(K + 268))?, &rt::g_checked(n::G_A_BODY_LUMP, "A_BODY_LUMP")?)?, V::Int(4), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["u"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_u = a[0].clone();
    Ok({ let o152 = { let o153 = self::_a_baby_is_named(&[v_u.clone()])?; if rt::truthy(&o153) { o153 } else { self::_a_pronoun_is_in_the_line(&[v_u.clone()])? } }; if !rt::truthy(&o152) { o152 } else { crate::knowledge::lookup::not_the_heat_of_an_argument(&[v_u.clone()])? } })
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i141.push(crate::knowledge::lookup::entry(&[rt::k(K + 269 /* babyfood-lump-in-mouth */).clone(), rt::k(K + 270).clone(), rt::k(K + 271).clone(), rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_NOT_A_BABY, "NOT_A_BABY")?, &rt::g_checked(n::G_WEANING_ELSEWHERE, "WEANING_ELSEWHERE")?)?, &rt::g_checked(n::G__HOW_MUCH_MILK, "_HOW_MUCH_MILK")?)?, rt::k(K + 272))?, V::Int(4), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i141.push(crate::knowledge::lookup::entry(&[rt::k(K + 273 /* babyfood-food-reaction */).clone(), V::tuple(vec![rt::add(&rt::g_checked(n::G_BABY, "BABY")?, rt::k(K + 169))?, rt::k(K + 274).clone()]), rt::k(K + 275).clone(), rt::add(&rt::g_checked(n::G_NOT_A_BABY, "NOT_A_BABY")?, rt::k(K + 276))?, V::Int(4), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i141.push(crate::knowledge::lookup::entry(&[rt::k(K + 277 /* babyfood-dropping-feeds */).clone(), V::tuple(vec![rt::k(K + 278).clone(), rt::add(&rt::g_checked(n::G_BABY, "BABY")?, rt::k(K + 279))?]), rt::k(K + 280).clone(), rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_NOT_A_MENU, "NOT_A_MENU")?, &rt::g_checked(n::G_NOT_A_BABY, "NOT_A_BABY")?)?, &rt::g_checked(n::G__HOW_MUCH_MILK, "_HOW_MUCH_MILK")?)?, rt::k(K + 281))?, V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i141.push(crate::knowledge::lookup::entry(&[rt::k(K + 282 /* babyfood-what-to-avoid */).clone(), V::tuple(vec![rt::k(K + 283).clone(), rt::add(&rt::add(&rt::g_checked(n::G_BABY, "BABY")?, &rt::g_checked(n::G_AGE, "AGE")?)?, &rt::g_checked(n::G__THE_CHILD, "_THE_CHILD")?)?, rt::k(K + 284).clone()]), rt::k(K + 285).clone(), rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_NOT_A_MENU, "NOT_A_MENU")?, &rt::g_checked(n::G_NOT_A_BABY, "NOT_A_BABY")?)?, &rt::g_checked(n::G_WEANING_ELSEWHERE, "WEANING_ELSEWHERE")?)?, rt::k(K + 286))?, V::Int(5), rt::k(K + 287).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i141.push(crate::knowledge::lookup::entry(&[rt::k(K + 288 /* babyfood-how-much-water */).clone(), V::tuple(vec![rt::k(K + 289).clone(), rt::add(&rt::g_checked(n::G_BABY, "BABY")?, rt::k(K + 290))?]), rt::g(n::G__how_much_water), rt::add(&rt::add(&rt::g_checked(n::G_NOT_A_BABY, "NOT_A_BABY")?, &V::tuple({ let mut l154: Vec<V> = Vec::new();
    for x155 in rt::iter(&rt::g_checked(n::G_NOT_A_MENU, "NOT_A_MENU")?)? {
    let v_word = x155;
    if !!rt::contains(rt::k(K + 291), &v_word)? { continue; }
    l154.push(v_word.clone());
    }
l154 }))?, rt::k(K + 292))?, V::Int(4), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["u"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_u = a[0].clone();
    Ok({ let o156 = self::_a_baby_is_named(&[v_u.clone()])?; if rt::truthy(&o156) { o156 } else { self::_a_pronoun_is_in_the_line(&[v_u.clone()])? } })
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i141.push(crate::knowledge::lookup::entry(&[rt::k(K + 293 /* babyfood-wake-to-feed */).clone(), rt::g_checked(n::G__WAKE_TO_FEED_KEY, "_WAKE_TO_FEED_KEY")?, rt::k(K + 294).clone(), rt::add(&V::tuple({ let mut l157: Vec<V> = Vec::new();
    for x158 in rt::iter(&rt::g_checked(n::G_NOT_A_MENU, "NOT_A_MENU")?)? {
    let v_word = x158;
    if !!rt::contains(&rt::g_checked(n::G__WAKE_TO_FEED_WORDS, "_WAKE_TO_FEED_WORDS")?, &v_word)? { continue; }
    l157.push(v_word.clone());
    }
l157 }), rt::k(K + 295))?, V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?); i141 }), &V::list({ let mut l159: Vec<V> = Vec::new();
    for x160 in rt::iter(&rt::g_checked(n::G_FOODS, "FOODS")?)? {
    let v_row = x160;
    l159.push(self::_verdict(&[rt::index(&v_row, rt::k(K + 78 /* names */))?, rt::index(&v_row, rt::k(K + 27 /* reply */))?, rt::method(&v_row, "get", &[rt::k(K + 81 /* extra */).clone(), rt::k(K + 7).clone()], &[])?, rt::method(&v_row, "get", &[rt::k(K + 296 /* bias */).clone(), V::Int(0)], &[])?, rt::get(&v_row, rt::k(K + 80 /* own_ask */))?, rt::method(&v_row, "get", &[rt::k(K + 297 /* pronoun */).clone(), V::Bool(false)], &[])?])?);
    }
l159 }))?);
    Ok(())
}

fn init_3() -> R<()> {
    rt::gset(n::G__a_line_that_feeds_a_baby, rt::def(&SIG__a_line_that_feeds_a_baby, vec![], self::_a_line_that_feeds_a_baby));
    rt::gset(n::G__only_for_a_baby, rt::def(&SIG__only_for_a_baby, vec![], self::_only_for_a_baby));
    rt::gset(n::G_ENTRIES, V::list({ let mut l161: Vec<V> = Vec::new();
    for x162 in rt::iter(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?)? {
    let v_row = x162;
    l161.push(self::_only_for_a_baby(&[v_row.clone()])?);
    }
l161 }));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    init_1()?;
    init_2()?;
    init_3()?;
    Ok(())
}
