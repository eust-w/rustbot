//! Generated from `bot/knowledge/units.py` by tools/py2rs.py.
//!
//! The one table of units: every measure people ask about, converted by meaning.
//!
//! This is shared knowledge, not a domain: it declares no ENTRIES of its own and
//! bot/knowledge/__init__.py leaves it out of the domain registry. bot/knowledge/maths.py's
//! solve() asks it first, so "how many grams in a pound", "20 miles in km", "12 stone in kg",
//! "how many cups in a litre" and "180 c to f" are all answered by the same table instead of
//! one regex per question, and every new unit helps every question about it.
//!
//! A unit is a name, the words people type for it, and how much of the family's base unit it is
//! (the metre, the gram, the millilitre, the metre per second). A line is answered only when it
//! names a measure and the unit wanted, in the same family; anything else returns None, so an
//! ordinary line with a number in it ("I bought 2 pounds of mince") is left to the other
//! modules. Answers are rounded the way a person says them: "20 miles is about 32.2 km", never
//! "32.1869".

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 277;
const K: u32 = 52371;

/// Where this module keeps its names.
pub mod n {
    pub const G_math: u32 = 22449;
    pub const G_re: u32 = 22450;
    pub const G_UNITS: u32 = 22451;
    pub const G_SYSTEM: u32 = 22452;
    pub const G_SAID: u32 = 22453;
    pub const G_SAID_ONE: u32 = 22454;
    pub const G_GRAMS_PER_CUP: u32 = 22455;
    pub const G_GRAMS_PER_TSP: u32 = 22456;
    pub const G_PIECE_GRAMS: u32 = 22457;
    pub const G__WHOLE_PIECE: u32 = 22458;
    pub const G__DISH_AFTER: u32 = 22459;
    pub const G__MEASURE_AFTER_PIECE: u32 = 22460;
    pub const G__WHOLE_THING: u32 = 22461;
    pub const G__UNCOUNTED: u32 = 22462;
    pub const G__COUNT: u32 = 22463;
    pub const G_AS_KITCHEN_SAYS: u32 = 22464;
    pub const G__COMPONENT: u32 = 22465;
    pub const G__WEIGH: u32 = 22466;
    pub const G__COMPONENT_MEASURED: u32 = 22467;
    pub const G__the_component_is_the_whole_measure: u32 = 22468;
    pub const G__DRY_IN_A_MEASURE: u32 = 22469;
    pub const G__the_thing_measured_by_itself: u32 = 22470;
    pub const G_OBJECT_GRAMS: u32 = 22471;
    pub const G__COUNTED_THING: u32 = 22472;
    pub const G__object_weight: u32 = 22473;
    pub const G__many: u32 = 22474;
    pub const G__kilos: u32 = 22475;
    pub const G__SHARE_OF_CUP: u32 = 22476;
    pub const G_GAS_OVEN: u32 = 22477;
    pub const G_FAN_COOLER: u32 = 22478;
    pub const G__NO_PLURAL: u32 = 22479;
    pub const G__build: u32 = 22480;
    pub const G__NAMES: u32 = 22481;
    pub const G__UNIT_WORD: u32 = 22482;
    pub const G__NUMBER: u32 = 22483;
    pub const G__TARGET: u32 = 22484;
    pub const G__SAY_K: u32 = 22485;
    pub const G__JOINED: u32 = 22486;
    pub const G__FRACTION: u32 = 22487;
    pub const G__SLASH: u32 = 22488;
    pub const G__AND_A_HALF: u32 = 22489;
    pub const G__SAID_WHOLE: u32 = 22490;
    pub const G__UNIT_AND_A_HALF: u32 = 22491;
    pub const G__MIXED: u32 = 22492;
    pub const G__WORD_FRACTION: u32 = 22493;
    pub const G__factor: u32 = 22494;
    pub const G__words: u32 = 22495;
    pub const G__grams: u32 = 22496;
    pub const G__fmt: u32 = 22497;
    pub const G__value: u32 = 22498;
    pub const G__mentions: u32 = 22499;
    pub const G__number_before: u32 = 22500;
    pub const G__say: u32 = 22501;
    pub const G__SPLIT: u32 = 22502;
    pub const G__split_time: u32 = 22503;
    pub const G__sentence: u32 = 22504;
    pub const G__temperature: u32 = 22505;
    pub const G__C_ASKS: u32 = 22506;
    pub const G__F_ASKS: u32 = 22507;
    pub const G__BARE_TEMPERATURE: u32 = 22508;
    pub const G__temperature_rule: u32 = 22509;
    pub const G__mark_for: u32 = 22510;
    pub const G__oven: u32 = 22511;
    pub const G__butter: u32 = 22512;
    pub const G_PACK_GRAMS: u32 = 22513;
    pub const G_PACK_DRAINED: u32 = 22514;
    pub const G_PACK_IN_ML: u32 = 22515;
    pub const G__PACK_WORD: u32 = 22516;
    pub const G__PACK_ASK: u32 = 22517;
    pub const G__pack: u32 = 22518;
    pub const G__COUNT_ASK: u32 = 22519;
    pub const G_COUNTED_PACKS: u32 = 22520;
    pub const G__COUNT_CONTENT: u32 = 22521;
    pub const G__NOT_A_COUNT: u32 = 22522;
    pub const G__singular: u32 = 22523;
    pub const G__table_grams: u32 = 22524;
    pub const G__pack_count: u32 = 22525;
    pub const G_LOOSE: u32 = 22526;
    pub const G__LOOSE_ASK: u32 = 22527;
    pub const G__LOOSE_NOT: u32 = 22528;
    pub const G__IN_A_VESSEL: u32 = 22529;
    pub const G__VESSEL_ML: u32 = 22530;
    pub const G__in_a_vessel: u32 = 22531;
    pub const G__loose: u32 = 22532;
    pub const G_LIQUID_GRAMS_LITRE: u32 = 22533;
    pub const G__PER_CUP: u32 = 22534;
    pub const G__liquid_weight: u32 = 22535;
    pub const G__mass_said: u32 = 22536;
    pub const G_BIRD_GRAMS: u32 = 22537;
    pub const G__BIRDS: u32 = 22538;
    pub const G_MADE_NOT_MEASURED: u32 = 22539;
    pub const G_PER_PERSON: u32 = 22540;
    pub const G_PER_PERSON_WHEN_COUNTED: u32 = 22541;
    pub const G_DISHES_FOR_A_TABLE: u32 = 22542;
    pub const G__TIN_FOR: u32 = 22543;
    pub const G__CHILLI_THE_VEGETABLE: u32 = 22544;
    pub const G__A_DISH_PART: u32 = 22545;
    pub const G__A_TIME_IS_THE_ASK: u32 = 22546;
    pub const G__a_dish_for_a_table: u32 = 22547;
    pub const G__an_allowance: u32 = 22548;
    pub const G__a_weight: u32 = 22549;
    pub const G__CONTAINER: u32 = 22550;
    pub const G__AN_ASK: u32 = 22551;
    pub const G_CORRECTING: u32 = 22552;
    pub const G__PEOPLE_WORD: u32 = 22553;
    pub const G__BARE_FOR_COUNT: u32 = 22554;
    pub const G__NOT_A_TABLE_BEFORE: u32 = 22555;
    pub const G_NOT_A_TABLE: u32 = 22556;
    pub const G__PEOPLE_COUNT: u32 = 22557;
    pub const G__PORTION_AVOID: u32 = 22558;
    pub const G__BAKING_PORTION: u32 = 22559;
    pub const G__PORTION_COUNT: u32 = 22560;
    pub const G__PORTION_WORD: u32 = 22561;
    pub const G__SAID_PEOPLE: u32 = 22562;
    pub const G__PEOPLE_VALUE: u32 = 22563;
    pub const G__TABLE_GROUPS: u32 = 22564;
    pub const G__GROUP_VALUE: u32 = 22565;
    pub const G_people_in_groups: u32 = 22566;
    pub const G__people_asked: u32 = 22567;
    pub const G__people_before: u32 = 22568;
    pub const G__a_count_that_still_stands: u32 = 22569;
    pub const G__A_FIGURE: u32 = 22570;
    pub const G__A_CLOCK: u32 = 22571;
    pub const G__a_corrected_figure: u32 = 22572;
    pub const G__a_table_without_people: u32 = 22573;
    pub const G__per_person: u32 = 22574;
    pub const G__said_people: u32 = 22575;
    pub const G__mass_of: u32 = 22576;
    pub const G__litres_of: u32 = 22577;
    pub const G_LAND_PLAIN: u32 = 22578;
    pub const G__LAND_ASK: u32 = 22579;
    pub const G__AREA_PICTURES: u32 = 22580;
    pub const G__WORD_SHARE: u32 = 22581;
    pub const G__A_SIZE_JUDGEMENT: u32 = 22582;
    pub const G__count_said: u32 = 22583;
    pub const G__area_pictures: u32 = 22584;
    pub const G__share_before: u32 = 22585;
    pub const G__land_in_pictures: u32 = 22586;
    pub const G__land_size: u32 = 22587;
    pub const G__height: u32 = 22588;
    pub const G__ASKS_FEET: u32 = 22589;
    pub const G__SAYS_OWN_HEIGHT: u32 = 22590;
    pub const G__HEIGHT_METRES: u32 = 22591;
    pub const G__HEIGHT_CM: u32 = 22592;
    pub const G__HEIGHT_FEET: u32 = 22593;
    pub const G__HEIGHT_FEET_WORD: u32 = 22594;
    pub const G__NOT_A_HEIGHT: u32 = 22595;
    pub const G__is_a_distance: u32 = 22596;
    pub const G__ASKS_ELSEWHERE: u32 = 22597;
    pub const G__A_MEASURE_QUESTION: u32 = 22598;
    pub const G__A_COMPLAINT: u32 = 22599;
    pub const G__ASKS_HOW_MANY: u32 = 22600;
    pub const G__A_MEASURE_SAID_ANOTHER_WAY: u32 = 22601;
    pub const G__asks_something_else: u32 = 22602;
    pub const G__own_height: u32 = 22603;
    pub const G__metres_in_feet: u32 = 22604;
    pub const G__cup_of_something: u32 = 22605;
    pub const G__handful: u32 = 22606;
    pub const G__NOT_A_FOOD: u32 = 22607;
    pub const G__POUNDS_IS_MONEY: u32 = 22608;
    pub const G__asks_for_weight: u32 = 22609;
    pub const G__names_unit: u32 = 22610;
    pub const G__frac: u32 = 22611;
    pub const G__HOW_TO: u32 = 22612;
    pub const G__rule_sentence: u32 = 22613;
    pub const G__BARE_JOIN: u32 = 22614;
    pub const G__is_bare_pair: u32 = 22615;
    pub const G__the_ounce_pair: u32 = 22616;
    pub const G__how_to_convert: u32 = 22617;
    pub const G__ASKING_AFTER_MEASURE: u32 = 22618;
    pub const G__tail_is_about_the_measure: u32 = 22619;
    pub const G__SHARE: u32 = 22620;
    pub const G__SHARE_VALUE: u32 = 22621;
    pub const G__SHARE_FRACTION: u32 = 22622;
    pub const G__SHARE_SAID: u32 = 22623;
    pub const G__SHARE_ASK: u32 = 22624;
    pub const G__NOT_ABOUT_A_MEASURE: u32 = 22625;
    pub const G__share_value: u32 = 22626;
    pub const G__share_name: u32 = 22627;
    pub const G__share_spoons: u32 = 22628;
    pub const G__share_of_a_measure: u32 = 22629;
    pub const G__tsp_phrase: u32 = 22630;
    pub const G__TIME_SMALLER: u32 = 22631;
    pub const G__TIME_ARTICLE: u32 = 22632;
    pub const G__TIME_UNIT: u32 = 22633;
    pub const G__NUMERAL: u32 = 22634;
    pub const G__DENOMINATOR: u32 = 22635;
    pub const G__A_FRACTION: u32 = 22636;
    pub const G__A_TIME_SHARE: u32 = 22637;
    pub const G__A_MIXED_SPAN: u32 = 22638;
    pub const G__A_FRACTION_OF_A_MIXED: u32 = 22639;
    pub const G__A_HALF_SPAN: u32 = 22640;
    pub const G__A_FRACTION_OF: u32 = 22641;
    pub const G__A_FRACTION_AS: u32 = 22642;
    pub const G__A_SPAN_ASK: u32 = 22643;
    pub const G__A_FRACTION_ASK: u32 = 22644;
    pub const G__A_TARGET_UNIT: u32 = 22645;
    pub const G__A_UNIT_ASKED: u32 = 22646;
    pub const G__TIME_SECONDS: u32 = 22647;
    pub const G__TIME_PLURAL: u32 = 22648;
    pub const G__a_fraction_value: u32 = 22649;
    pub const G__a_fraction_name: u32 = 22650;
    pub const G__a_span_amount: u32 = 22651;
    pub const G__a_number_word: u32 = 22652;
    pub const G__a_share_of_a_unit: u32 = 22653;
    pub const G__a_fraction_of_a_time_unit: u32 = 22654;
    pub const G__A_WHOLE_UNIT: u32 = 22655;
    pub const G__the_span_said: u32 = 22656;
    pub const G__a_mixed_parts: u32 = 22657;
    pub const G__a_span_of_time: u32 = 22658;
    pub const G__SHARE_THAT: u32 = 22659;
    pub const G__SHARE_LEAD: u32 = 22660;
    pub const G__share_carried: u32 = 22661;
    pub const G_convert: u32 = 22662;
    pub const G__WEIGHT_SAID: u32 = 22663;
    pub const G__PORTIONS_ASK: u32 = 22664;
    pub const G__A_COUNT: u32 = 22665;
    pub const G__count_in_a_line: u32 = 22666;
    pub const G__portions_in_a_weight: u32 = 22667;
    pub const G_WHOLE_THING_SERVES: u32 = 22668;
    pub const G__A_CUT_NOT_A_BIRD: u32 = 22669;
    pub const G__FEEDS_ASK: u32 = 22670;
    pub const G__NOT_A_TABLE_QUESTION: u32 = 22671;
    pub const G__KEEPING_HENS: u32 = 22672;
    pub const G__WHOLE_WEIGHT: u32 = 22673;
    pub const G__PLURAL_BIRDS: u32 = 22674;
    pub const G__PEOPLE_WORD_TO_TWENTY: u32 = 22675;
    pub const G__a_table_word: u32 = 22676;
    pub const G__COUNT_OF_BIRDS: u32 = 22677;
    pub const G__birds_for_a_table: u32 = 22678;
    pub const G__people_in_a_count: u32 = 22679;
    pub const G__a_whole_thing_feeds: u32 = 22680;
    pub const G__answer: u32 = 22681;
    pub const G__TRAILING_JOIN: u32 = 22682;
    pub const G__CARRIED_LEAD: u32 = 22683;
    pub const G__ASKED_MEASURE: u32 = 22684;
    pub const G__CARRIED_FILLER: u32 = 22685;
    pub const G__unit_words: u32 = 22686;
    pub const G__bare_measure: u32 = 22687;
    pub const G__previous_measure: u32 = 22688;
    pub const G__CARRIED_PEOPLE: u32 = 22689;
    pub const G__CORRECTION: u32 = 22690;
    pub const G__previous_portion: u32 = 22691;
    pub const G__carried_people: u32 = 22692;
    pub const G__NEW_WEIGHT_THEN: u32 = 22693;
    pub const G__carried_weight: u32 = 22694;
    pub const G__CARRIED_NOW: u32 = 22695;
    pub const G__names_a_portion_food: u32 = 22696;
    pub const G__portion_after_correction: u32 = 22697;
    pub const G__carried_measure: u32 = 22698;
    pub const G__FRACTIONS: u32 = 22699;
    pub const G__a_or_an: u32 = 22700;
    pub const G__amount_phrase: u32 = 22701;
    pub const G__cups_phrase: u32 = 22702;
    pub const G__spoons: u32 = 22703;
    pub const G__SPECIFIC: u32 = 22704;
    pub const G_answers_more_than_a_pair: u32 = 22705;
    pub const G__food_named: u32 = 22706;
    pub const G__named_ingredient: u32 = 22707;
    pub const G__plural_of: u32 = 22708;
    pub const G__a: u32 = 22709;
    pub const G__SAID_COUNT: u32 = 22710;
    pub const G__counted_as: u32 = 22711;
    pub const G__piece_named: u32 = 22712;
    pub const G__piece_weight: u32 = 22713;
    pub const G__count_phrase: u32 = 22714;
    pub const G__named_unit: u32 = 22715;
}


/// True when the component word is all the measure holds: "a teaspoon of sugar".
pub fn _the_component_is_the_whole_measure(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_again = V::Undef;
    let mut v_component = V::Undef;
    v_found = rt::method(&rt::g(n::G__COMPONENT_MEASURED), "search", &[v_clean.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::Bool(false));
    }
    v_again = rt::method(&v_found, "group", &[rt::k(K + 0 /* again */).clone()], &[])?;
    if !rt::truthy(&v_again) {
        return Ok(V::Bool(true));
    }
    v_component = rt::method(&v_found, "group", &[rt::k(K + 1 /* component */).clone()], &[])?;
    return Ok(V::Bool(rt::contains(&V::tuple(vec![v_component.clone(), rt::add(&v_component, rt::k(K + 2 /* s */))?]), &v_again)?));
}
static SIG__the_component_is_the_whole_measure: rt::Sig = rt::Sig { name: "_the_component_is_the_whole_measure", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The same question written the way the weight tables read it, or None.
///
/// "how much flour in a cup" names no weight, so the tables had no line to read and the answer
/// was a shrug while "how many grams in a cup of flour" was 120 g. The food is the whole of what
/// the measure holds, so the line is rewritten as a weight question and answered there.
pub fn _the_thing_measured_by_itself(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_held = V::Undef;
    let mut v_food = V::Undef;
    let mut v_again = V::Undef;
    v_found = rt::method(&rt::g(n::G__DRY_IN_A_MEASURE), "search", &[v_clean.clone()], &[])?;
    if !rt::truthy(&v_found) {
        v_held = rt::method(&rt::g(n::G__COMPONENT_MEASURED), "search", &[v_clean.clone()], &[])?;
        if (!rt::truthy(&v_held) || !rt::truthy(&rt::method(&rt::method(&v_held, "group", &[rt::k(K + 3 /* measure */).clone()], &[])?, "startswith", &[rt::k(K + 4 /* cup */).clone()], &[])?)) {
            return Ok(V::None);
        }
        if !rt::truthy(&self::_the_component_is_the_whole_measure(&[v_clean.clone()])?) {
            return Ok(V::None);
        }
        v_found = v_held.clone();
    }
    v_food = { let o1 = rt::get(&rt::method(&v_found, "groupdict", &[], &[])?, rt::k(K + 5 /* food */))?; if rt::truthy(&o1) { o1 } else { rt::method(&v_found, "group", &[rt::k(K + 1 /* component */).clone()], &[])? } };
    v_again = rt::method(&v_found, "group", &[rt::k(K + 0 /* again */).clone()], &[])?;
    if (rt::truthy(&v_again) && !rt::contains(&V::tuple(vec![v_food.clone(), rt::add(&v_food, rt::k(K + 2 /* s */))?, rt::index(&rt::split(&v_food)?, &V::Int(-1))?]), &v_again)?) {
        return Ok(V::None);
    }
    return Ok({ let mut s2 = String::new(); s2.push_str("how many grams in a "); rt::push_str(&mut s2, &rt::method(&v_found, "group", &[rt::k(K + 3 /* measure */).clone()], &[])?); s2.push_str(" of "); rt::push_str(&mut s2, &v_food); V::from(s2) });
}
static SIG__the_thing_measured_by_itself: rt::Sig = rt::Sig { name: "_the_thing_measured_by_itself", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// What a whole thing weighs: "how much does a suitcase weigh", "how heavy is a laptop".
pub fn _object_weight(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_best = V::Undef;
    let mut v_name = V::Undef;
    let mut v_grams = V::Undef;
    let mut v_words = V::Undef;
    let mut v_match = V::Undef;
    let mut v_article = V::Undef;
    if (!rt::truthy(&rt::method(&rt::g(n::G__WEIGH), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::b(B::re_search, &[rt::k(K + 6 /* \\btoo\\s+(?:heavy|much)\\b */).clone(), v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 7).clone(), v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 8).clone(), v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    v_best = V::None;
    'l4: for x3 in rt::iter(&rt::g(n::G_OBJECT_GRAMS))? {
        let w5 = x3;
        let u5 = rt::unpack(&w5, 2)?;
        v_name = u5[0].clone();
        v_grams = u5[1].clone();
        'l7: for x6 in rt::iter(&V::tuple(vec![v_name.clone(), self::_many(&[v_name.clone()])?]))? {
            v_words = x6;
            v_match = rt::b(B::re_search, &[{ let mut s8 = String::new(); s8.push_str("(?<![\\w.])"); rt::push_str(&mut s8, &rt::b(B::re_escape, &[v_words.clone()], &[])?); s8.push_str("(?![\\w])(?=\\s*(?:$|[,?]|weigh|weighs|heavy|about|is\\b))"); V::from(s8) }, v_clean.clone()], &[])?;
            if !rt::truthy(&v_match) {
                continue 'l7;
            }
            if !rt::truthy(&rt::method(&rt::g(n::G__COUNTED_THING), "search", &[rt::slice(&v_clean, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?], &[])?) {
                continue 'l7;
            }
            if (rt::is_none(&v_best) || rt::gt(&V::int(rt::len(&v_name)?), &V::int(rt::len(&rt::index(&v_best, &V::Int(0))?)?))?) {
                v_best = V::tuple(vec![v_name.clone(), v_grams.clone()]);
            }
        }
    }
    if !rt::truthy(&v_best) {
        return Ok(V::None);
    }
    let w9 = v_best.clone();
    let u9 = rt::unpack(&w9, 2)?;
    v_name = u9[0].clone();
    v_grams = u9[1].clone();
    v_article = if rt::contains(rt::k(K + 9 /* aeiou */), &rt::index(&v_name, &V::Int(0))?)? { rt::k(K + 10 /* an */).clone() } else { rt::k(K + 11 /* a */).clone() };
    return Ok({ let mut s10 = String::new(); rt::push_str(&mut s10, &rt::method(&v_article, "capitalize", &[], &[])?); s10.push_str(" "); rt::push_str(&mut s10, &v_name); s10.push_str(" is about "); rt::push_str(&mut s10, &self::_kilos(&[v_grams.clone()])?); s10.push_str("."); V::from(s10) });
}
static SIG__object_weight: rt::Sig = rt::Sig { name: "_object_weight", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The words for more than one: "bikes", "washing machines".
pub fn _many(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_name = a[0].clone();
    if (rt::truthy(&rt::method(&v_name, "endswith", &[rt::k(K + 12 /* y */).clone()], &[])?) && rt::gt(&V::int(rt::len(&v_name)?), &V::Int(1))? && !rt::contains(rt::k(K + 9 /* aeiou */), &rt::index(&v_name, &V::Int(-2))?)?) {
        return Ok(rt::add(&rt::slice(&v_name, &V::None, &V::Int(-1), &V::None)?, rt::k(K + 13 /* ies */))?);
    }
    if rt::truthy(&rt::method(&v_name, "endswith", &[rt::k(K + 14).clone()], &[])?) {
        return Ok(rt::add(&v_name, rt::k(K + 15 /* es */))?);
    }
    return Ok(rt::add(&v_name, rt::k(K + 2 /* s */))?);
}
static SIG__many: rt::Sig = rt::Sig { name: "_many", params: &["name"], positional: 1, vararg: false, kwarg: false };

/// A weight the way someone says a big thing: 12 kg, 1.5 kg, 200 g.
pub fn _kilos(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_grams = a[0].clone();
    if rt::ge(&v_grams, &V::Int(1000))? {
        return Ok({ let mut s11 = String::new(); rt::push_str(&mut s11, &self::_fmt(&[rt::div(&v_grams, &V::Int(1000))?])?); s11.push_str(" kg"); V::from(s11) });
    }
    return Ok({ let mut s12 = String::new(); rt::push_str(&mut s12, &self::_fmt(&[v_grams.clone()])?); s12.push_str(" g"); V::from(s12) });
}
static SIG__kilos: rt::Sig = rt::Sig { name: "_kilos", params: &["grams"], positional: 1, vararg: false, kwarg: false };

/// {word people type: (family, unit)}, and one regex of every word, longest first.
pub fn _build(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_names = V::Undef;
    let mut v_family = V::Undef;
    let mut v_items = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_words = V::Undef;
    let mut v__ = V::Undef;
    let mut v_word = V::Undef;
    let mut v_pattern = V::Undef;
    v_names = V::dict(rt::Dict::default());
    'l15: for x14 in rt::iter(&rt::method(&rt::g(n::G_UNITS), "items", &[], &[])?)? {
        let w16 = x14;
        let u16 = rt::unpack(&w16, 2)?;
        v_family = u16[0].clone();
        v_items = u16[1].clone();
        'l18: for x17 in rt::iter(&v_items)? {
            let w19 = x17;
            let u19 = rt::unpack(&w19, 3)?;
            v_unit = u19[0].clone();
            v_words = u19[1].clone();
            v__ = u19[2].clone();
            'l21: for x20 in rt::iter(&v_words)? {
                v_word = x20;
                let w22 = V::tuple(vec![v_family.clone(), v_unit.clone()]);
                rt::set_index(&v_names, &v_word, w22)?;
                if (rt::le(&V::int(rt::len(&v_word)?), &V::Int(4))? && rt::truthy(&rt::method(&v_word, "isalpha", &[], &[])?) && !rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 2 /* s */).clone()], &[])?) && !rt::contains(&rt::g(n::G__NO_PLURAL), &v_word)?) {
                    let _ = rt::method(&v_names, "setdefault", &[rt::add(&v_word, rt::k(K + 2 /* s */))?, V::tuple(vec![v_family.clone(), v_unit.clone()])], &[])?;
                }
            }
        }
    }
    v_pattern = rt::join(rt::k(K + 16 /* | */), { let mut l23: Vec<V> = Vec::new();
    for x24 in rt::iter(&rt::b(B::sorted, &[v_names.clone()], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
    let v_word = x24;
    l23.push(rt::b(B::re_escape, &[v_word.clone()], &[])?);
    }
l23 })?;
    return Ok(V::tuple(vec![v_names.clone(), rt::b(B::re_compile, &[rt::add(&rt::add(rt::k(K + 17 /* (?<![\\w.])(?: */), &v_pattern)?, rt::k(K + 18 /* )(?![\\w]) */))?], &[])?]));
}
static SIG__build: rt::Sig = rt::Sig { name: "_build", params: &[], positional: 0, vararg: false, kwarg: false };

pub fn _factor(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_family = a[0].clone();
    let mut v_unit = a[1].clone();
    let mut v_name = V::Undef;
    let mut v__ = V::Undef;
    let mut v_factor = V::Undef;
    'l26: for x25 in rt::iter(&rt::index(&rt::g(n::G_UNITS), &v_family)?)? {
        let w27 = x25;
        let u27 = rt::unpack(&w27, 3)?;
        v_name = u27[0].clone();
        v__ = u27[1].clone();
        v_factor = u27[2].clone();
        if rt::eq(&v_name, &v_unit) {
            return Ok(v_factor.clone());
        }
    }
    return Ok(V::None);
}
static SIG__factor: rt::Sig = rt::Sig { name: "_factor", params: &["family", "unit"], positional: 2, vararg: false, kwarg: false };

pub fn _words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_unit = a[0].clone();
    let mut v_family = V::Undef;
    let mut v_items = V::Undef;
    let mut v_name = V::Undef;
    let mut v_words = V::Undef;
    let mut v__ = V::Undef;
    'l29: for x28 in rt::iter(&rt::method(&rt::g(n::G_UNITS), "items", &[], &[])?)? {
        let w30 = x28;
        let u30 = rt::unpack(&w30, 2)?;
        v_family = u30[0].clone();
        v_items = u30[1].clone();
        'l32: for x31 in rt::iter(&v_items)? {
            let w33 = x31;
            let u33 = rt::unpack(&w33, 3)?;
            v_name = u33[0].clone();
            v_words = u33[1].clone();
            v__ = u33[2].clone();
            if rt::eq(&v_name, &v_unit) {
                return Ok(v_words.clone());
            }
        }
    }
    return Ok(rt::k(K + 19).clone());
}
static SIG__words: rt::Sig = rt::Sig { name: "_words", params: &["unit"], positional: 1, vararg: false, kwarg: false };

/// A weight the way a cook says it: whole grams once there are ten or more.
pub fn _grams(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_rounded = V::Undef;
    v_rounded = rt::add(&v_value, &V::Float(1e-09))?;
    return Ok(if rt::ge(&rt::b(B::abs, &[v_value.clone()], &[])?, &V::Int(10))? { { let mut s34 = String::new(); rt::push_format(&mut s34, &v_rounded, &{ let mut s35 = String::new(); s35.push_str(",.0f"); V::from(s35) })?; V::from(s34) } } else { rt::method(&rt::method(&{ let mut s36 = String::new(); rt::push_format(&mut s36, &v_value, &{ let mut s37 = String::new(); s37.push_str(".1f"); V::from(s37) })?; V::from(s36) }, "rstrip", &[rt::k(K + 20 /* 0 */).clone()], &[])?, "rstrip", &[rt::k(K + 21 /* . */).clone()], &[])? });
}
static SIG__grams: rt::Sig = rt::Sig { name: "_grams", params: &["value"], positional: 1, vararg: false, kwarg: false };

/// A number the way someone would say it: no long tails of decimals.
pub fn _fmt(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_size = V::Undef;
    let mut v_text = V::Undef;
    v_size = rt::b(B::abs, &[v_value.clone()], &[])?;
    if rt::ge(&v_size, &V::Int(1000))? {
        v_text = { let mut s38 = String::new(); rt::push_format(&mut s38, &v_value, &{ let mut s39 = String::new(); s39.push_str(",.0f"); V::from(s39) })?; V::from(s38) };
    } else {
        if rt::ge(&v_size, &V::Int(100))? {
            v_text = { let mut s40 = String::new(); rt::push_format(&mut s40, &v_value, &{ let mut s41 = String::new(); s41.push_str(".0f"); V::from(s41) })?; V::from(s40) };
        } else {
            if rt::ge(&v_size, &V::Int(1))? {
                v_text = { let mut s42 = String::new(); rt::push_format(&mut s42, &v_value, &{ let mut s43 = String::new(); s43.push_str(".1f"); V::from(s43) })?; V::from(s42) };
            } else {
                v_text = { let mut s44 = String::new(); rt::push_format(&mut s44, &v_value, &{ let mut s45 = String::new(); s45.push_str(".2f"); V::from(s45) })?; V::from(s44) };
            }
        }
    }
    if rt::contains(&v_text, rt::k(K + 21 /* . */))? {
        v_text = rt::method(&rt::method(&v_text, "rstrip", &[rt::k(K + 20 /* 0 */).clone()], &[])?, "rstrip", &[rt::k(K + 21 /* . */).clone()], &[])?;
    }
    return Ok(v_text.clone());
}
static SIG__fmt: rt::Sig = rt::Sig { name: "_fmt", params: &["value"], positional: 1, vararg: false, kwarg: false };

pub fn _value(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_raw = a[0].clone();
    if rt::contains(rt::k(K + 22), &v_raw)? {
        return Ok(V::Float(1.0));
    }
    let r46: Result<(), rt::Exc> = 't46: {
        return Ok(rt::tr!('t46, rt::b(B::float, &[rt::tr!('t46, rt::method(&v_raw, "replace", &[rt::k(K + 23 /* , */).clone(), rt::k(K + 24 /*  */).clone()], &[]))], &[])));
        Ok(())
    };
    if let Err(e46) = r46 {
        if e46.is(&[rt::Kind::ValueError]) {
            return Ok(V::None);
        } else
        {
        return Err(e46);
        }
    }
    unreachable!();
}
static SIG__value: rt::Sig = rt::Sig { name: "_value", params: &["raw"], positional: 1, vararg: false, kwarg: false };

/// Every unit the line names: [(start, end, family, unit)], in the order typed.
pub fn _mentions(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_match = V::Undef;
    let mut v_family = V::Undef;
    let mut v_unit = V::Undef;
    v_found = V::list(vec![]);
    'l48: for x47 in rt::iter(&rt::method(&rt::g(n::G__UNIT_WORD), "finditer", &[v_clean.clone()], &[])?)? {
        v_match = x47;
        let w49 = rt::index(&rt::g(n::G__NAMES), &rt::method(&v_match, "group", &[V::Int(0)], &[])?)?;
        let u49 = rt::unpack(&w49, 2)?;
        v_family = u49[0].clone();
        v_unit = u49[1].clone();
        if (rt::eq_str(&rt::method(&v_match, "group", &[V::Int(0)], &[])?, "in") && rt::is_none(&self::_number_before(&[v_clean.clone(), rt::method(&v_match, "start", &[], &[])?])?)) {
            continue 'l48;
        }
        let _ = rt::method(&v_found, "append", &[V::tuple(vec![rt::method(&v_match, "start", &[], &[])?, rt::method(&v_match, "end", &[], &[])?, v_family.clone(), v_unit.clone()])], &[])?;
    }
    return Ok(v_found.clone());
}
static SIG__mentions: rt::Sig = rt::Sig { name: "_mentions", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The number just before a unit ("20 miles", "a pound"), or None.
pub fn _number_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_start = a[1].clone();
    let mut v_window = V::Undef;
    let mut v_found = V::Undef;
    let mut v_match = V::Undef;
    v_window = rt::slice(&v_clean, &rt::b(B::max, &[V::Int(0), rt::sub(&v_start, &V::Int(24))?], &[])?, &v_start, &V::None)?;
    v_found = V::None;
    'l51: for x50 in rt::iter(&rt::method(&rt::g(n::G__NUMBER), "finditer", &[v_window.clone()], &[])?)? {
        v_match = x50;
        if !rt::truthy(&rt::strip(&rt::slice(&v_window, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?)?) {
            v_found = self::_value(&[rt::method(&v_match, "group", &[V::Int(1)], &[])?])?;
        }
    }
    return Ok(v_found.clone());
}
static SIG__number_before: rt::Sig = rt::Sig { name: "_number_before", params: &["clean", "start"], positional: 2, vararg: false, kwarg: false };

/// The unit as it is said: singular only for one.
pub fn _say(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_unit = a[1].clone();
    let mut v_one = a[2].clone();
    if rt::truthy(&if !rt::is_none(&v_one) { v_one.clone() } else { V::Bool(rt::eq(&v_value, &V::Int(1))) }) {
        return Ok(rt::method(&rt::g(n::G_SAID_ONE), "get", &[v_unit.clone(), rt::method(&rt::g(n::G_SAID), "get", &[v_unit.clone(), v_unit.clone()], &[])?], &[])?);
    }
    return Ok(rt::method(&rt::g(n::G_SAID), "get", &[v_unit.clone(), v_unit.clone()], &[])?);
}
static SIG__say: rt::Sig = rt::Sig { name: "_say", params: &["value", "unit", "one"], positional: 3, vararg: false, kwarg: false };

/// A decimal count of weeks or days as whole units and the rest ("12 weeks and 6 days").
pub fn _split_time(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_result = a[0].clone();
    let mut v_to_unit = a[1].clone();
    let mut v_smaller = V::Undef;
    let mut v_small_unit = V::Undef;
    let mut v_per = V::Undef;
    let mut v_whole = V::Undef;
    let mut v_rest = V::Undef;
    v_smaller = rt::get(&rt::g(n::G__SPLIT), &v_to_unit)?;
    if (!rt::truthy(&v_smaller) || rt::lt(&rt::b(B::abs, &[rt::sub(&v_result, &rt::b(B::round, &[v_result.clone()], &[])?)?], &[])?, &V::Float(1e-09))?) {
        return Ok(V::None);
    }
    let w52 = v_smaller.clone();
    let u52 = rt::unpack(&w52, 2)?;
    v_small_unit = u52[0].clone();
    v_per = u52[1].clone();
    v_whole = rt::b(B::int, &[v_result.clone()], &[])?;
    v_rest = rt::b(B::round, &[rt::mul(&rt::sub(&v_result, &v_whole)?, &v_per)?], &[])?;
    if (rt::eq(&v_rest, &V::Int(0)) || rt::ge(&v_rest, &v_per)?) {
        return Ok(V::None);
    }
    return Ok({ let mut s53 = String::new(); rt::push_str(&mut s53, &v_whole); s53.push_str(" "); rt::push_str(&mut s53, &self::_say(&[v_whole.clone(), v_to_unit.clone(), V::None])?); s53.push_str(" and "); rt::push_str(&mut s53, &v_rest); s53.push_str(" "); rt::push_str(&mut s53, &self::_say(&[v_rest.clone(), v_small_unit.clone(), V::None])?); V::from(s53) });
}
static SIG__split_time: rt::Sig = rt::Sig { name: "_split_time", params: &["result", "to_unit"], positional: 2, vararg: false, kwarg: false };

pub fn _sentence(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_family = a[1].clone();
    let mut v_from_unit = a[2].clone();
    let mut v_to_unit = a[3].clone();
    let mut v_in_phrase = a[4].clone();
    let mut v_factor = V::Undef;
    let mut v_other = V::Undef;
    let mut v_result = V::Undef;
    let mut v_about = V::Undef;
    let mut v_left = V::Undef;
    let mut v_split = V::Undef;
    let mut v_said = V::Undef;
    let mut v_amount = V::Undef;
    let mut v_verb = V::Undef;
    let p54_0 = self::_factor(&[v_family.clone(), v_from_unit.clone()])?;
    let p54_1 = self::_factor(&[v_family.clone(), v_to_unit.clone()])?;
    v_factor = p54_0;
    v_other = p54_1;
    if (!rt::truthy(&v_factor) || !rt::truthy(&v_other)) {
        return Ok(V::None);
    }
    v_result = rt::div(&rt::mul(&v_value, &v_factor)?, &v_other)?;
    v_about = if rt::eq(&rt::get(&rt::g(n::G_SYSTEM), &v_from_unit)?, &rt::get(&rt::g(n::G_SYSTEM), &v_to_unit)?) { rt::k(K + 24 /*  */).clone() } else { rt::k(K + 26 /* about  */).clone() };
    v_left = if rt::eq(&v_value, &V::Int(1)) { rt::add(rt::k(K + 27 /* one  */), &self::_say(&[V::Int(1), v_from_unit.clone(), V::None])?)? } else { self::_amount_phrase(&[v_value.clone(), v_from_unit.clone()])? };
    v_split = if rt::eq_str(&v_family, "time") { self::_split_time(&[v_result.clone(), v_to_unit.clone()])? } else { V::None };
    if rt::truthy(&v_split) {
        return Ok({ let mut s55 = String::new(); rt::push_str(&mut s55, &rt::method(&rt::index(&v_left, &V::Int(0))?, "upper", &[], &[])?); rt::push_str(&mut s55, &rt::slice(&v_left, &V::Int(1), &V::None, &V::None)?); s55.push_str(" is "); rt::push_str(&mut s55, &v_about); rt::push_str(&mut s55, &v_split); s55.push_str("."); V::from(s55) });
    }
    v_said = self::_cups_phrase(&[v_result.clone(), v_to_unit.clone(), V::Bool((rt::eq_str(&v_family, "mass") && rt::eq_str(&v_to_unit, "cup")))])?;
    v_amount = if !rt::eq(&v_said, &{ let mut s56 = String::new(); rt::push_str(&mut s56, &self::_fmt(&[v_result.clone()])?); s56.push_str(" "); rt::push_str(&mut s56, &self::_say(&[v_result.clone(), v_to_unit.clone(), V::Bool(false)])?); V::from(s56) }) { { let mut s57 = String::new(); rt::push_str(&mut s57, &v_about); rt::push_str(&mut s57, &v_said); V::from(s57) } } else { { let mut s58 = String::new(); rt::push_str(&mut s58, &v_about); rt::push_str(&mut s58, &self::_fmt(&[v_result.clone()])?); s58.push_str(" "); rt::push_str(&mut s58, &self::_say(&[v_result.clone(), v_to_unit.clone(), V::Bool(rt::eq_str(&self::_fmt(&[v_result.clone()])?, "1"))])?); V::from(s58) } };
    if (rt::truthy(&v_in_phrase) && rt::eq(&v_value, &V::Int(1))) {
        v_verb = if rt::lt(&rt::b(B::abs, &[rt::sub(&v_result, &V::Int(1))?], &[])?, &V::Float(0.06))? { rt::k(K + 31 /* is */).clone() } else { rt::k(K + 32 /* are */).clone() };
        return Ok({ let mut s59 = String::new(); s59.push_str("There "); rt::push_str(&mut s59, &v_verb); s59.push_str(" "); rt::push_str(&mut s59, &v_amount); s59.push_str(" in "); rt::push_str(&mut s59, &v_left); s59.push_str("."); V::from(s59) });
    }
    return Ok({ let mut s60 = String::new(); rt::push_str(&mut s60, &rt::method(&rt::index(&v_left, &V::Int(0))?, "upper", &[], &[])?); rt::push_str(&mut s60, &rt::slice(&v_left, &V::Int(1), &V::None, &V::None)?); s60.push_str(" is "); rt::push_str(&mut s60, &v_amount); s60.push_str("."); V::from(s60) });
}
static SIG__sentence: rt::Sig = rt::Sig { name: "_sentence", params: &["value", "family", "from_unit", "to_unit", "in_phrase"], positional: 5, vararg: false, kwarg: false };

pub fn _temperature(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_pattern = V::Undef;
    let mut v_wanted = V::Undef;
    let mut v_convert = V::Undef;
    let mut v_match = V::Undef;
    let v_value = rt::cell(V::Undef);
    let mut v_source = V::Undef;
    let mut v_mark = V::Undef;
    let mut v_celsius = V::Undef;
    let mut v_fahrenheit = V::Undef;
    'l62: for x61 in rt::iter(&V::tuple(vec![V::tuple(vec![rt::k(K + 33).clone(), rt::k(K + 34 /* F */).clone(), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["c"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_c = a[0].clone();
    Ok(rt::add(&rt::div(&rt::mul(&v_c, &V::Int(9))?, &V::Int(5))?, &V::Int(32))?)
}) }]), V::tuple(vec![rt::k(K + 35).clone(), rt::k(K + 36 /* C */).clone(), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["f"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_f = a[0].clone();
    Ok(rt::div(&rt::mul(&rt::sub(&v_f, &V::Int(32))?, &V::Int(5))?, &V::Int(9))?)
}) }])]))? {
        let w63 = x61;
        let u63 = rt::unpack(&w63, 3)?;
        v_pattern = u63[0].clone();
        v_wanted = u63[1].clone();
        v_convert = u63[2].clone();
        v_match = rt::b(B::re_search, &[v_pattern.clone(), v_clean.clone()], &[])?;
        if rt::truthy(&v_match) {
            v_value.set(rt::b(B::float, &[rt::method(&v_match, "group", &[V::Int(1)], &[])?], &[])?);
            v_source = if rt::eq_str(&v_wanted, "F") { rt::k(K + 37 /* °C */).clone() } else { rt::k(K + 38 /* °F */).clone() };
            if rt::eq_str(&v_wanted, "C") {
                let w64 = rt::b(B::min, &[rt::g(n::G_GAS_OVEN)], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["row"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_value = v_value.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
                let _depth = rt::enter()?;
                let mut v_row = a[0].clone();
                Ok(rt::b(B::abs, &[rt::sub(&rt::index(&v_row, &V::Int(2))?, &rt::bound(&v_value.get(), "value")?)?], &[])?)
}) })])?;
                let u64 = rt::unpack(&w64, 3)?;
                v_mark = u64[0].clone();
                v_celsius = u64[1].clone();
                v_fahrenheit = u64[2].clone();
                if rt::le(&rt::b(B::abs, &[rt::sub(&v_fahrenheit, &v_value.get())?], &[])?, &V::Int(12))? {
                    return Ok({ let mut s65 = String::new(); rt::push_str(&mut s65, &self::_fmt(&[v_value.get()])?); rt::push_str(&mut s65, &v_source); s65.push_str(" is about "); rt::push_str(&mut s65, &self::_fmt(&[rt::call(&v_convert.clone(), &[v_value.get()], &[])?])?); s65.push_str("°C - gas mark "); rt::push_str(&mut s65, &v_mark); s65.push_str(", which most recipes call "); rt::push_str(&mut s65, &self::_fmt(&[v_celsius.clone()])?); s65.push_str("°C."); V::from(s65) });
                }
            }
            return Ok({ let mut s66 = String::new(); rt::push_str(&mut s66, &self::_fmt(&[v_value.get()])?); rt::push_str(&mut s66, &v_source); s66.push_str(" is "); rt::push_str(&mut s66, &self::_fmt(&[rt::call(&v_convert.clone(), &[v_value.get()], &[])?])?); s66.push_str("°"); rt::push_str(&mut s66, &v_wanted); s66.push_str("."); V::from(s66) });
        }
    }
    return Ok(V::None);
}
static SIG__temperature: rt::Sig = rt::Sig { name: "_temperature", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// "how do i convert celsius to fahrenheit": the formula, since no number is given.
pub fn _temperature_rule(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_celsius = V::Undef;
    let mut v_fahrenheit = V::Undef;
    if rt::truthy(&rt::method(&rt::g(n::G__NUMBER), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G__HOW_TO), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__BARE_TEMPERATURE), "fullmatch", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_celsius = rt::method(&rt::g(n::G__C_ASKS), "search", &[v_clean.clone()], &[])?;
    v_fahrenheit = rt::method(&rt::g(n::G__F_ASKS), "search", &[v_clean.clone()], &[])?;
    if (rt::truthy(&v_celsius) && rt::truthy(&v_fahrenheit)) {
        if rt::lt(&rt::method(&v_celsius, "start", &[], &[])?, &rt::method(&v_fahrenheit, "start", &[], &[])?)? {
            return Ok(rt::k(K + 39).clone());
        }
        return Ok(rt::k(K + 40).clone());
    }
    return Ok(V::None);
}
static SIG__temperature_rule: rt::Sig = rt::Sig { name: "_temperature_rule", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The gas mark nearest a temperature in °C, the way a recipe would round it.
pub fn _mark_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_celsius = a[0].clone();
    return Ok(rt::b(B::min, &[rt::g(n::G_GAS_OVEN)], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["row"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_celsius = v_celsius.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_row = a[0].clone();
    Ok(rt::b(B::abs, &[rt::sub(&rt::index(&v_row, &V::Int(1))?, &v_celsius)?], &[])?)
}) })])?);
}
static SIG__mark_for: rt::Sig = rt::Sig { name: "_mark_for", params: &["celsius"], positional: 1, vararg: false, kwarg: false };

/// Gas marks and fan ovens, so one table answers every way an oven heat is asked for.
///
/// "what gas mark is 200c", "180c in a fan oven" and "gas mark 6 in celsius" all name the
/// same oven; plain °C to °F stays in _temperature.
pub fn _oven(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_mark_said = V::Undef;
    let mut v_fan_asked = V::Undef;
    let mut v_gas_asked = V::Undef;
    let mut v_number = V::Undef;
    let mut v_mark = V::Undef;
    let mut v_row = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_asking = V::Undef;
    let mut v_celsius = V::Undef;
    let mut v_fahrenheit = V::Undef;
    let mut v_said = V::Undef;
    let mut v_plain = V::Undef;
    v_mark_said = rt::b(B::re_search, &[rt::k(K + 41 /* gas\\s*mark\\s*(\\d) */).clone(), v_clean.clone()], &[])?;
    v_fan_asked = V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 42 /* \\bfan\\b */).clone(), v_clean.clone()], &[])?));
    v_gas_asked = V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 43 /* \\bgas\\b */).clone(), v_clean.clone()], &[])?));
    v_number = rt::b(B::re_search, &[rt::k(K + 44).clone(), v_clean.clone()], &[])?;
    if rt::truthy(&v_mark_said) {
        v_mark = rt::b(B::int, &[rt::method(&v_mark_said, "group", &[V::Int(1)], &[])?], &[])?;
        v_row = 'n67: {         for x68 in rt::iter(&rt::g(n::G_GAS_OVEN))? {
        let v_row = x68;
        if !rt::eq(&rt::index(&v_row, &V::Int(0))?, &v_mark) { continue; }
        break 'n67 v_row.clone();
        }
V::None };
        if !rt::truthy(&v_row) {
            return Ok(V::None);
        }
        return Ok({ let mut s69 = String::new(); s69.push_str("Gas mark "); rt::push_str(&mut s69, &v_mark); s69.push_str(" is "); rt::push_str(&mut s69, &rt::index(&v_row, &V::Int(1))?); s69.push_str("°C ("); rt::push_str(&mut s69, &rt::index(&v_row, &V::Int(2))?); s69.push_str("°F), or "); rt::push_str(&mut s69, &rt::sub(&rt::index(&v_row, &V::Int(1))?, &rt::g(n::G_FAN_COOLER))?); s69.push_str("°C in a fan oven."); V::from(s69) });
    }
    if (!rt::truthy(&v_number) && rt::truthy(&v_fan_asked) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 45 /* \\b(how long|minutes?|hours?|mins)\\b */).clone(), v_clean.clone()], &[])?)) {
        v_bare = rt::b(B::re_search, &[rt::k(K + 46 /* (?<![\\d.])(\\d{2,3})(?![\\d.]) */).clone(), v_clean.clone()], &[])?;
        v_asking = rt::b(B::re_search, &[rt::k(K + 47 /* \\b(what|which|how|convert|equivalent|set|change|turn|use)\\b */).clone(), v_clean.clone()], &[])?;
        if (rt::truthy(&v_bare) && rt::truthy(&v_asking) && { let c70_0 = V::Int(90); let c70_1 = rt::b(B::float, &[rt::method(&v_bare, "group", &[V::Int(1)], &[])?], &[])?; rt::le(&c70_0, &c70_1)? && { let c70_2 = V::Int(280); rt::le(&c70_1, &c70_2)? } }) {
            v_celsius = rt::b(B::float, &[rt::method(&v_bare, "group", &[V::Int(1)], &[])?], &[])?;
            return Ok({ let mut s71 = String::new(); rt::push_str(&mut s71, &self::_fmt(&[v_celsius.clone()])?); s71.push_str("°C is "); rt::push_str(&mut s71, &self::_fmt(&[rt::sub(&v_celsius, &rt::g(n::G_FAN_COOLER))?])?); s71.push_str("°C in a fan oven, gas mark "); rt::push_str(&mut s71, &rt::index(&self::_mark_for(&[v_celsius.clone()])?, &V::Int(0))?); s71.push_str("."); V::from(s71) });
        }
    }
    if !rt::truthy(&v_number) {
        return Ok(V::None);
    }
    v_celsius = rt::b(B::float, &[rt::method(&v_number, "group", &[V::Int(1)], &[])?], &[])?;
    v_fahrenheit = V::Bool(rt::contains(rt::k(K + 48), &rt::method(&v_number, "group", &[V::Int(2)], &[])?)?);
    if (rt::truthy(&v_fahrenheit) && (rt::truthy(&v_fan_asked) || rt::truthy(&v_gas_asked))) {
        v_celsius = rt::div(&rt::mul(&rt::sub(&v_celsius, &V::Int(32))?, &V::Int(5))?, &V::Int(9))?;
        v_said = { let mut s72 = String::new(); rt::push_str(&mut s72, &rt::method(&v_number, "group", &[V::Int(1)], &[])?); s72.push_str("°F is "); rt::push_str(&mut s72, &self::_fmt(&[v_celsius.clone()])?); s72.push_str("°C"); V::from(s72) };
        if rt::truthy(&v_fan_asked) {
            let z73 = { let mut s74 = String::new(); s74.push_str(", or "); rt::push_str(&mut s74, &self::_fmt(&[rt::sub(&v_celsius, &rt::g(n::G_FAN_COOLER))?])?); s74.push_str("°C in a fan oven"); V::from(s74) };
            rt::iadd(&mut v_said, &z73)?;
        }
        let z75 = { let mut s76 = String::new(); s76.push_str(", gas mark "); rt::push_str(&mut s76, &rt::index(&self::_mark_for(&[v_celsius.clone()])?, &V::Int(0))?); V::from(s76) };
        rt::iadd(&mut v_said, &z75)?;
        return Ok(rt::add(&v_said, rt::k(K + 21 /* . */))?);
    }
    if (rt::eq_str(&rt::method(&v_number, "group", &[V::Int(2)], &[])?, "fan") && rt::truthy(&v_gas_asked)) {
        v_plain = rt::add(&v_celsius, &rt::g(n::G_FAN_COOLER))?;
        return Ok({ let mut s77 = String::new(); rt::push_str(&mut s77, &self::_fmt(&[v_celsius.clone()])?); s77.push_str("°C on a fan setting is "); rt::push_str(&mut s77, &self::_fmt(&[v_plain.clone()])?); s77.push_str("°C in a plain oven, gas mark "); rt::push_str(&mut s77, &rt::index(&self::_mark_for(&[v_plain.clone()])?, &V::Int(0))?); s77.push_str("."); V::from(s77) });
    }
    if rt::truthy(&v_gas_asked) {
        if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 50 /* \\d\\s*(?:degrees?\\s*|°\\s*)?(f|fahrenheit)\\b */).clone(), v_clean.clone()], &[])?) {
            v_celsius = rt::div(&rt::mul(&rt::sub(&v_celsius, &V::Int(32))?, &V::Int(5))?, &V::Int(9))?;
            return Ok({ let mut s78 = String::new(); rt::push_str(&mut s78, &rt::method(&v_number, "group", &[V::Int(1)], &[])?); s78.push_str("°F is gas mark "); rt::push_str(&mut s78, &rt::index(&self::_mark_for(&[v_celsius.clone()])?, &V::Int(0))?); s78.push_str(", and "); rt::push_str(&mut s78, &self::_fmt(&[v_celsius.clone()])?); s78.push_str("°C in a plain oven."); V::from(s78) });
        }
        return Ok({ let mut s79 = String::new(); rt::push_str(&mut s79, &self::_fmt(&[v_celsius.clone()])?); s79.push_str("°C is gas mark "); rt::push_str(&mut s79, &rt::index(&self::_mark_for(&[v_celsius.clone()])?, &V::Int(0))?); s79.push_str(", and "); rt::push_str(&mut s79, &self::_fmt(&[rt::sub(&v_celsius, &rt::g(n::G_FAN_COOLER))?])?); s79.push_str("°C in a fan oven."); V::from(s79) });
    }
    if rt::eq_str(&rt::method(&v_number, "group", &[V::Int(2)], &[])?, "fan") {
        v_plain = rt::add(&v_celsius, &rt::g(n::G_FAN_COOLER))?;
        return Ok({ let mut s80 = String::new(); rt::push_str(&mut s80, &self::_fmt(&[v_celsius.clone()])?); s80.push_str("°C on a fan setting is "); rt::push_str(&mut s80, &self::_fmt(&[v_plain.clone()])?); s80.push_str("°C in a plain oven, gas mark "); rt::push_str(&mut s80, &rt::index(&self::_mark_for(&[v_plain.clone()])?, &V::Int(0))?); s80.push_str("."); V::from(s80) });
    }
    if rt::truthy(&v_fan_asked) {
        return Ok({ let mut s81 = String::new(); rt::push_str(&mut s81, &self::_fmt(&[v_celsius.clone()])?); s81.push_str("°C is "); rt::push_str(&mut s81, &self::_fmt(&[rt::sub(&v_celsius, &rt::g(n::G_FAN_COOLER))?])?); s81.push_str("°C in a fan oven, gas mark "); rt::push_str(&mut s81, &rt::index(&self::_mark_for(&[v_celsius.clone()])?, &V::Int(0))?); s81.push_str("."); V::from(s81) });
    }
    return Ok(V::None);
}
static SIG__oven: rt::Sig = rt::Sig { name: "_oven", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// A stick of butter: a weight cooks name instead of giving grams.
pub fn _butter(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_count = V::Undef;
    let mut v_said = V::Undef;
    let mut v_amount = V::Undef;
    if (!rt::contains(&v_clean, rt::k(K + 51 /* butter */))? || !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 52 /* \\bsticks?\\b */).clone(), v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (!rt::truthy(&rt::b(B::re_search, &[rt::k(K + 53 /* \\b(grams?|g|oz|ounces?|cups?|tablespoons?|tbsp|teaspoons?)\\b */).clone(), v_clean.clone()], &[])?) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 54 /* \\b(?:how (?:much|many)|what is|whats|what's|weigh\\w*)\\b */).clone(), v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_count = rt::b(B::re_search, &[rt::k(K + 55 /* (half an?|a|an|one|\\d+(?:\\.\\d+)?)\\s+sticks?\\b */).clone(), v_clean.clone()], &[])?;
    if (rt::truthy(&rt::b(B::re_search, &[rt::k(K + 56 /* \\bpounds?\\b */).clone(), v_clean.clone()], &[])?) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 57 /* \\bcups?\\b */).clone(), v_clean.clone()], &[])?)) {
        return Ok(rt::k(K + 58).clone());
    }
    if rt::contains(&v_clean, rt::k(K + 59 /* block */))? {
        return Ok(rt::k(K + 60).clone());
    }
    v_said = if rt::truthy(&v_count) { rt::method(&v_count, "group", &[V::Int(1)], &[])? } else { rt::k(K + 11 /* a */).clone() };
    v_amount = if rt::truthy(&rt::method(&v_said, "startswith", &[rt::k(K + 61 /* half */).clone()], &[])?) { V::Float(0.5) } else { self::_value(&[v_said.clone()])? };
    if rt::is_none(&v_amount) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::b(B::re_search, &[rt::k(K + 57 /* \\bcups?\\b */).clone(), v_clean.clone()], &[])?) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 62 /* \\bgrams?\\b|\\bg\\b */).clone(), v_clean.clone()], &[])?)) {
        return Ok(rt::k(K + 63).clone());
    }
    if rt::eq(&v_amount, &V::Int(1)) {
        return Ok(rt::k(K + 64).clone());
    }
    if rt::eq(&v_amount, &V::Float(0.5)) {
        return Ok(rt::k(K + 65).clone());
    }
    return Ok({ let mut s82 = String::new(); rt::push_str(&mut s82, &self::_fmt(&[v_amount.clone()])?); s82.push_str(" sticks of butter is about "); rt::push_str(&mut s82, &self::_fmt(&[rt::mul(&v_amount, &V::Float(113.4))?])?); s82.push_str(" g."); V::from(s82) });
}
static SIG__butter: rt::Sig = rt::Sig { name: "_butter", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// A tin, block or carton: the amount people buy instead of weighing it out.
pub fn _pack(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_best = V::Undef;
    let mut v_name = V::Undef;
    let mut v_grams = V::Undef;
    let mut v_container = V::Undef;
    let mut v_amount = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_drained = V::Undef;
    if (!rt::truthy(&rt::method(&rt::g(n::G__PACK_WORD), "search", &[v_clean.clone()], &[])?) || !rt::truthy(&rt::method(&rt::g(n::G__PACK_ASK), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 66).clone(), v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    v_best = V::None;
    'l84: for x83 in rt::iter(&rt::g(n::G_PACK_GRAMS))? {
        let w85 = x83;
        let u85 = rt::unpack(&w85, 2)?;
        v_name = u85[0].clone();
        v_grams = u85[1].clone();
        if !rt::truthy(&rt::b(B::re_search, &[{ let mut s86 = String::new(); s86.push_str("\\b"); rt::push_str(&mut s86, &rt::b(B::re_escape, &[v_name.clone()], &[])?); s86.push_str("\\b"); V::from(s86) }, v_clean.clone()], &[])?) {
            continue 'l84;
        }
        if (rt::eq_str(&v_name, "cream") && rt::contains(&v_clean, rt::k(K + 68 /* ice cream */))?) {
            continue 'l84;
        }
        if (rt::is_none(&v_best) || rt::gt(&V::int(rt::len(&v_name)?), &V::int(rt::len(&rt::index(&v_best, &V::Int(0))?)?))?) {
            v_best = V::tuple(vec![v_name.clone(), v_grams.clone()]);
        }
    }
    if !rt::truthy(&v_best) {
        return Ok(V::None);
    }
    let w87 = v_best.clone();
    let u87 = rt::unpack(&w87, 2)?;
    v_name = u87[0].clone();
    v_grams = u87[1].clone();
    v_container = rt::method(&rt::method(&rt::g(n::G__PACK_WORD), "search", &[v_clean.clone()], &[])?, "group", &[V::Int(0)], &[])?;
    if rt::truthy(&rt::method(&v_container, "endswith", &[rt::k(K + 2 /* s */).clone()], &[])?) {
        v_container = rt::slice(&v_container, &V::None, &V::Int(-1), &V::None)?;
    }
    v_amount = if rt::contains(&rt::g(n::G_PACK_IN_ML), &v_name)? { { let mut s88 = String::new(); rt::push_str(&mut s88, &v_grams); s88.push_str(" ml"); V::from(s88) } } else { self::_kilos(&[v_grams.clone()])? };
    v_reply = { let mut s89 = String::new(); s89.push_str("A standard "); rt::push_str(&mut s89, &v_container); s89.push_str(" of "); rt::push_str(&mut s89, &v_name); s89.push_str(" is "); rt::push_str(&mut s89, &v_amount); V::from(s89) };
    v_drained = rt::get(&rt::g(n::G_PACK_DRAINED), &v_name)?;
    if rt::truthy(&v_drained) {
        let z90 = { let mut s91 = String::new(); s91.push_str(", about "); rt::push_str(&mut s91, &v_drained); s91.push_str(" g once drained"); V::from(s91) };
        rt::iadd(&mut v_reply, &z90)?;
    }
    return Ok(rt::add(&v_reply, rt::k(K + 21 /* . */))?);
}
static SIG__pack: rt::Sig = rt::Sig { name: "_pack", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The one of a food the weight tables are keyed by: "potatoes" -> "potato".
pub fn _singular(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_name = a[0].clone();
    let mut v_ending = V::Undef;
    let mut v_swap = V::Undef;
    let mut v_gone = V::Undef;
    'l93: for x92 in rt::iter(rt::k(K + 69))? {
        let w94 = x92;
        let u94 = rt::unpack(&w94, 2)?;
        v_ending = u94[0].clone();
        v_swap = u94[1].clone();
        if (rt::truthy(&rt::method(&v_name, "endswith", &[v_ending.clone()], &[])?) && rt::gt(&V::int(rt::len(&v_name)?), &V::int(rt::len(&v_ending)?))?) {
            v_gone = rt::add(&rt::slice(&v_name, &V::None, &rt::neg(&V::int(rt::len(&v_ending)?))?, &V::None)?, &v_swap)?;
            if { let mut r95 = false;
            'g95: for x96 in rt::iter(&rt::g(n::G_PIECE_GRAMS))? {
            let u97 = rt::unpack(&x96, 2)?;
            let v_key = u97[0].clone();
            let v__g = u97[1].clone();
            if rt::contains(&V::tuple(vec![v_key.clone(), self::_plural_of(&[v_key.clone()])?]), &v_gone)? { r95 = true; break 'g95; }
            }
r95 } {
                return Ok(v_gone.clone());
            }
        }
    }
    return Ok({ let o98 = rt::method(&v_name, "rstrip", &[rt::k(K + 2 /* s */).clone()], &[])?; if rt::truthy(&o98) { o98 } else { v_name.clone() } });
}
static SIG__singular: rt::Sig = rt::Sig { name: "_singular", params: &["name"], positional: 1, vararg: false, kwarg: false };

/// The row for this food in a weight table, singular or plural, or None.
pub fn _table_grams(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_name = a[0].clone();
    let mut v_table = a[1].clone();
    let mut v_best = V::Undef;
    let mut v_key = V::Undef;
    let mut v_grams = V::Undef;
    v_best = V::None;
    'l100: for x99 in rt::iter(&v_table)? {
        let w101 = x99;
        let u101 = rt::unpack(&w101, 2)?;
        v_key = u101[0].clone();
        v_grams = u101[1].clone();
        if rt::contains(&V::tuple(vec![v_key.clone(), self::_plural_of(&[v_key.clone()])?]), &v_name)? {
            if (rt::is_none(&v_best) || rt::gt(&V::int(rt::len(&v_key)?), &V::int(rt::len(&rt::index(&v_best, &V::Int(0))?)?))?) {
                v_best = V::tuple(vec![v_key.clone(), v_grams.clone()]);
            }
        }
    }
    return Ok(v_best.clone());
}
static SIG__table_grams: rt::Sig = rt::Sig { name: "_table_grams", params: &["name", "table"], positional: 2, vararg: false, kwarg: false };

/// How many pieces the packet holds, from the packet's weight and one piece's weight.
pub fn _pack_count(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_piece = V::Undef;
    let mut v_box = V::Undef;
    let mut v_counted = V::Undef;
    let mut v_words = V::Undef;
    let mut v_size = V::Undef;
    let mut v_said = V::Undef;
    let mut v_content = V::Undef;
    let mut v_name = V::Undef;
    let mut v_singular = V::Undef;
    let mut v_packed = V::Undef;
    let mut v_one = V::Undef;
    let mut v_other = V::Undef;
    let mut v_count = V::Undef;
    v_found = rt::method(&rt::g(n::G__COUNT_ASK), "search", &[v_clean.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    v_piece = rt::method(rt::k(K + 70 /*   */), "join", &[rt::split(&rt::method(&v_found, "group", &[rt::k(K + 71 /* piece */).clone()], &[])?)?], &[])?;
    v_box = rt::method(&v_found, "group", &[rt::k(K + 72 /* box */).clone()], &[])?;
    if rt::truthy(&rt::method(&rt::g(n::G__NOT_A_COUNT), "match", &[v_piece.clone()], &[])?) {
        return Ok(V::None);
    }
    v_counted = { let o102 = rt::get(&rt::g(n::G_COUNTED_PACKS), &v_piece)?; if rt::truthy(&o102) { o102 } else { rt::get(&rt::g(n::G_COUNTED_PACKS), &rt::method(&v_piece, "rstrip", &[rt::k(K + 2 /* s */).clone()], &[])?)? } };
    if rt::truthy(&v_counted) {
        return Ok(v_counted.clone());
    }
    v_words = rt::split(&{ let o103 = rt::method(&v_found, "group", &[rt::k(K + 73 /* of */).clone()], &[])?; if rt::truthy(&o103) { o103 } else { rt::k(K + 24 /*  */).clone() } })?;
    'l105: for x104 in rt::iter(&rt::b(B::range, &[V::int(rt::len(&v_words)?), V::Int(0), V::Int(-1)], &[])?)? {
        v_size = x104;
        v_said = rt::method(rt::k(K + 70 /*   */), "join", &[rt::slice(&v_words, &V::None, &v_size, &V::None)?], &[])?;
        v_counted = { let o106 = rt::get(&rt::g(n::G_COUNTED_PACKS), &v_said)?; if rt::truthy(&o106) { o106 } else { rt::get(&rt::g(n::G_COUNTED_PACKS), &self::_singular(&[v_said.clone()])?)? } };
        if rt::truthy(&v_counted) {
            return Ok(v_counted.clone());
        }
    }
    let w107 = rt::method(&rt::g(n::G__COUNT_CONTENT), "get", &[v_piece.clone(), V::tuple(vec![v_piece.clone(), v_piece.clone()])], &[])?;
    let u107 = rt::unpack(&w107, 2)?;
    v_content = u107[0].clone();
    v_name = u107[1].clone();
    if rt::truthy(&rt::get(&rt::g(n::G__COUNT_CONTENT), &v_piece)?) {
        v_singular = v_name.clone();
    } else {
        v_singular = self::_singular(&[v_name.clone()])?;
    }
    v_packed = self::_table_grams(&[v_content.clone(), rt::g(n::G_PACK_GRAMS)])?;
    v_one = { let o108 = self::_table_grams(&[v_singular.clone(), rt::g(n::G_PIECE_GRAMS)])?; if rt::truthy(&o108) { o108 } else { self::_table_grams(&[v_name.clone(), rt::g(n::G_PIECE_GRAMS)])? } };
    if ((!rt::truthy(&v_packed) || !rt::truthy(&v_one)) && rt::truthy(&v_words)) {
        'l110: for x109 in rt::iter(&rt::b(B::range, &[V::int(rt::len(&v_words)?), V::Int(0), V::Int(-1)], &[])?)? {
            v_size = x109;
            v_other = rt::method(rt::k(K + 70 /*   */), "join", &[rt::slice(&v_words, &V::None, &v_size, &V::None)?], &[])?;
            if rt::truthy(&self::_table_grams(&[self::_singular(&[v_other.clone()])?, rt::g(n::G_PIECE_GRAMS)])?) {
                v_packed = { let o111 = self::_table_grams(&[self::_singular(&[v_other.clone()])?, rt::g(n::G_PACK_GRAMS)])?; if rt::truthy(&o111) { o111 } else { v_packed.clone() } };
                v_one = self::_table_grams(&[self::_singular(&[v_other.clone()])?, rt::g(n::G_PIECE_GRAMS)])?;
                break 'l110;
            }
        }
    }
    if (!rt::truthy(&v_packed) || !rt::truthy(&v_one) || !rt::truthy(&rt::index(&v_one, &V::Int(1))?)) {
        return Ok(V::None);
    }
    v_count = rt::b(B::int, &[rt::b(B::round, &[rt::div(&rt::index(&v_packed, &V::Int(1))?, &rt::index(&v_one, &V::Int(1))?)?], &[])?], &[])?;
    if rt::lt(&v_count, &V::Int(2))? {
        return Ok(V::None);
    }
    v_said = self::_plural_of(&[rt::index(&v_one, &V::Int(0))?])?;
    return Ok({ let mut s112 = String::new(); s112.push_str("About "); rt::push_str(&mut s112, &v_count); s112.push_str(" "); rt::push_str(&mut s112, &v_said); s112.push_str(" in a "); rt::push_str(&mut s112, &v_box); s112.push_str(": a "); rt::push_str(&mut s112, &v_box); s112.push_str(" is about "); rt::push_str(&mut s112, &self::_kilos(&[rt::index(&v_packed, &V::Int(1))?])?); s112.push_str(" and one "); rt::push_str(&mut s112, &rt::index(&v_one, &V::Int(0))?); s112.push_str(" about "); rt::push_str(&mut s112, &self::_fmt(&[rt::index(&v_one, &V::Int(1))?])?); s112.push_str("g, so the count moves with the size of both."); V::from(s112) });
}
static SIG__pack_count: rt::Sig = rt::Sig { name: "_pack_count", params: &["clean"], positional: 1, vararg: false, kwarg: false };

pub fn _in_a_vessel(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_liquid = V::Undef;
    let mut v_vessel = V::Undef;
    let mut v_size = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_amount = V::Undef;
    v_found = rt::method(&rt::g(n::G__IN_A_VESSEL), "search", &[v_clean.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    let p113_0 = rt::method(&v_found, "group", &[rt::k(K + 74 /* liquid */).clone()], &[])?;
    let p113_1 = rt::method(&v_found, "group", &[rt::k(K + 75 /* vessel */).clone()], &[])?;
    v_liquid = p113_0;
    v_vessel = p113_1;
    v_size = rt::method(&v_found, "group", &[rt::k(K + 76 /* size */).clone()], &[])?;
    if rt::eq_str(&v_vessel, "glass") {
        'l115: for x114 in rt::iter(&rt::g(n::G_LOOSE))? {
            let w116 = x114;
            let u116 = rt::unpack(&w116, 2)?;
            v_phrase = u116[0].clone();
            v_reply = u116[1].clone();
            if rt::eq(&v_phrase, &{ let mut s117 = String::new(); s117.push_str("glass of "); rt::push_str(&mut s117, &v_liquid); V::from(s117) }) {
                return Ok(v_reply.clone());
            }
        }
    }
    v_amount = rt::index(&rt::g(n::G__VESSEL_ML), &v_vessel)?;
    if rt::contains(rt::k(K + 78), &v_size)? {
        v_amount = V::Int(250);
    }
    return Ok(rt::add(&rt::add(&{ let mut s118 = String::new(); s118.push_str("A "); rt::push_str(&mut s118, &v_vessel); s118.push_str(" of "); rt::push_str(&mut s118, &v_liquid); s118.push_str(" is about "); rt::push_str(&mut s118, &v_amount); s118.push_str(" ml"); V::from(s118) }, &if (rt::eq_str(&v_liquid, "water") && rt::eq_str(&v_vessel, "glass")) { rt::k(K + 80 /* , which is 200 g */).clone() } else { rt::k(K + 24 /*  */).clone() })?, rt::k(K + 21 /* . */))?);
}
static SIG__in_a_vessel: rt::Sig = rt::Sig { name: "_in_a_vessel", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// A knob, a squeeze, a shot or a glass: the amount the word stands for.
pub fn _loose(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_in_vessel = V::Undef;
    let mut v_best = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_reply = V::Undef;
    if (!rt::truthy(&rt::method(&rt::g(n::G__LOOSE_ASK), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__LOOSE_NOT), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_in_vessel = self::_in_a_vessel(&[v_clean.clone()])?;
    if rt::truthy(&v_in_vessel) {
        return Ok(v_in_vessel.clone());
    }
    v_best = V::None;
    'l120: for x119 in rt::iter(&rt::g(n::G_LOOSE))? {
        let w121 = x119;
        let u121 = rt::unpack(&w121, 2)?;
        v_phrase = u121[0].clone();
        v_reply = u121[1].clone();
        if rt::truthy(&rt::b(B::re_search, &[{ let mut s122 = String::new(); s122.push_str("\\b"); rt::push_str(&mut s122, &rt::b(B::re_escape, &[v_phrase.clone()], &[])?); s122.push_str("\\b"); V::from(s122) }, v_clean.clone()], &[])?) {
            if (rt::is_none(&v_best) || rt::gt(&V::int(rt::len(&v_phrase)?), &V::int(rt::len(&rt::index(&v_best, &V::Int(0))?)?))?) {
                v_best = V::tuple(vec![v_phrase.clone(), v_reply.clone()]);
            }
        }
    }
    return Ok(if rt::truthy(&v_best) { rt::index(&v_best, &V::Int(1))? } else { V::None });
}
static SIG__loose: rt::Sig = rt::Sig { name: "_loose", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// What a volume of a named liquid weighs: "a pint of milk", "a litre of water".
pub fn _liquid_weight(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_liquid = V::Undef;
    let mut v_name = V::Undef;
    let mut v_grams = V::Undef;
    let mut v_millilitres = V::Undef;
    let mut v_said = V::Undef;
    let mut v_start = V::Undef;
    let mut v_end = V::Undef;
    let mut v_family = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_value = V::Undef;
    if rt::truthy(&rt::method(&rt::g(n::G__PER_CUP), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::_asks_for_weight(&[v_clean.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 81).clone(), v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    v_liquid = V::None;
    'l124: for x123 in rt::iter(&rt::g(n::G_LIQUID_GRAMS_LITRE))? {
        let w125 = x123;
        let u125 = rt::unpack(&w125, 2)?;
        v_name = u125[0].clone();
        v_grams = u125[1].clone();
        if rt::truthy(&rt::b(B::re_search, &[{ let mut s126 = String::new(); s126.push_str("\\b"); rt::push_str(&mut s126, &v_name); s126.push_str("\\b"); V::from(s126) }, v_clean.clone()], &[])?) {
            v_liquid = V::tuple(vec![v_name.clone(), v_grams.clone()]);
            break 'l124;
        }
    }
    if !rt::truthy(&v_liquid) {
        return Ok(V::None);
    }
    let p127_0 = V::None;
    let p127_1 = rt::k(K + 24 /*  */).clone();
    v_millilitres = p127_0;
    v_said = p127_1;
    'l129: for x128 in rt::iter(&self::_mentions(&[v_clean.clone()])?)? {
        let w130 = x128;
        let u130 = rt::unpack(&w130, 4)?;
        v_start = u130[0].clone();
        v_end = u130[1].clone();
        v_family = u130[2].clone();
        v_unit = u130[3].clone();
        if (!rt::eq_str(&v_family, "volume") || rt::contains(rt::k(K + 83), &v_unit)?) {
            continue 'l129;
        }
        v_value = self::_number_before(&[v_clean.clone(), v_start.clone()])?;
        if rt::is_none(&v_value) {
            continue 'l129;
        }
        v_millilitres = rt::mul(&v_value, &self::_factor(&[rt::k(K + 82 /* volume */).clone(), v_unit.clone()])?)?;
        v_said = if rt::eq(&v_value, &V::Int(1)) { { let mut s131 = String::new(); s131.push_str("a "); rt::push_str(&mut s131, &rt::method(&rt::g(n::G_SAID_ONE), "get", &[v_unit.clone(), v_unit.clone()], &[])?); V::from(s131) } } else { self::_amount_phrase(&[v_value.clone(), v_unit.clone()])? };
        break 'l129;
    }
    if rt::is_none(&v_millilitres) {
        if !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 84 /* \\bmugs?\\b */).clone(), v_clean.clone()], &[])?) {
            return Ok(V::None);
        }
        let p132_0 = V::Float(250.0);
        let p132_1 = rt::k(K + 85 /* a mug */).clone();
        v_millilitres = p132_0;
        v_said = p132_1;
    }
    v_grams = rt::div(&rt::mul(&v_millilitres, &rt::index(&v_liquid, &V::Int(1))?)?, &V::Float(1000.0))?;
    return Ok({ let mut s133 = String::new(); rt::push_str(&mut s133, &rt::add(&rt::method(&rt::index(&v_said, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?); s133.push_str(" of "); rt::push_str(&mut s133, &rt::index(&v_liquid, &V::Int(0))?); s133.push_str(" weighs "); rt::push_str(&mut s133, &self::_mass_said(&[v_grams.clone()])?); s133.push_str("."); V::from(s133) });
}
static SIG__liquid_weight: rt::Sig = rt::Sig { name: "_liquid_weight", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// A weight said the way someone would: 1 kg, 1.03 kg, 585 g.
pub fn _mass_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_grams = a[0].clone();
    let mut v_kilos = V::Undef;
    let mut v_text = V::Undef;
    if rt::lt(&v_grams, &V::Int(1000))? {
        return Ok({ let mut s134 = String::new(); rt::push_str(&mut s134, &self::_grams(&[v_grams.clone()])?); s134.push_str(" g"); V::from(s134) });
    }
    v_kilos = rt::div(&v_grams, &V::Float(1000.0))?;
    v_text = if rt::lt(&v_kilos, &V::Int(2))? { { let mut s135 = String::new(); rt::push_format(&mut s135, &v_kilos, &{ let mut s136 = String::new(); s136.push_str(".2f"); V::from(s136) })?; V::from(s135) } } else { { let mut s137 = String::new(); rt::push_format(&mut s137, &v_kilos, &{ let mut s138 = String::new(); s138.push_str(",.1f"); V::from(s138) })?; V::from(s137) } };
    return Ok({ let mut s139 = String::new(); rt::push_str(&mut s139, &rt::method(&rt::method(&v_text, "rstrip", &[rt::k(K + 20 /* 0 */).clone()], &[])?, "rstrip", &[rt::k(K + 21 /* . */).clone()], &[])?); s139.push_str(" kg"); V::from(s139) });
}
static SIG__mass_said: rt::Sig = rt::Sig { name: "_mass_said", params: &["grams"], positional: 1, vararg: false, kwarg: false };

/// How much of a named dish to cook for the number of people the line names.
pub fn _a_dish_for_a_table(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_people = V::Undef;
    let mut v_said = V::Undef;
    let mut v_named = V::Undef;
    let mut v_names = V::Undef;
    let mut v_main = V::Undef;
    let mut v_side = V::Undef;
    let mut v_tomatoes = V::Undef;
    let mut v_spice = V::Undef;
    let mut v_name = V::Undef;
    let mut v_found = V::Undef;
    let mut v__name = V::Undef;
    let mut v_part = V::Undef;
    let mut v_allowance = V::Undef;
    let mut v_each = V::Undef;
    let mut v_total = V::Undef;
    let mut v_dish = V::Undef;
    let mut v_per_head = V::Undef;
    let mut v_all_of_it = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_tins = V::Undef;
    let mut v_tin = V::Undef;
    if (!rt::isa(&v_clean, &[B::str]) || !rt::truthy(&v_clean)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_TIME_IS_THE_ASK), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    v_people = self::_people_asked(&[v_clean.clone()])?;
    if (!rt::truthy(&v_people) || rt::lt(&v_people, &V::Int(2))? || rt::gt(&v_people, &V::Int(60))?) {
        return Ok(V::None);
    }
    v_said = rt::method(rt::k(K + 70 /*   */), "join", &[rt::split(&rt::lower(&v_clean)?)?], &[])?;
    v_named = V::None;
    'l141: for x140 in rt::iter(&rt::g(n::G_DISHES_FOR_A_TABLE))? {
        let w142 = x140;
        let u142 = rt::unpack(&w142, 5)?;
        v_names = u142[0].clone();
        v_main = u142[1].clone();
        v_side = u142[2].clone();
        v_tomatoes = u142[3].clone();
        v_spice = u142[4].clone();
        'l144: for x143 in rt::iter(&v_names)? {
            v_name = x143;
            v_found = rt::b(B::re_search, &[{ let mut s145 = String::new(); s145.push_str("(?<![\\w.])"); rt::push_str(&mut s145, &rt::b(B::re_escape, &[v_name.clone()], &[])?); s145.push_str("(?![\\w])"); V::from(s145) }, v_said.clone()], &[])?;
            if !rt::truthy(&v_found) {
                continue 'l144;
            }
            if rt::truthy(&rt::method(&rt::g(n::G__A_DISH_PART), "match", &[rt::slice(&v_said, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?], &[])?) {
                continue 'l144;
            }
            if (rt::is_none(&v_named) || rt::gt(&V::int(rt::len(&v_name)?), &V::int(rt::len(&rt::index(&v_named, &V::Int(0))?)?))?) {
                v_named = V::tuple(vec![v_name.clone(), v_main.clone(), v_side.clone(), v_tomatoes.clone(), v_spice.clone()]);
            }
        }
    }
    if rt::is_none(&v_named) {
        return Ok(V::None);
    }
    let w146 = v_named.clone();
    let u146 = rt::unpack(&w146, 5)?;
    v__name = u146[0].clone();
    v_main = u146[1].clone();
    v_side = u146[2].clone();
    v_tomatoes = u146[3].clone();
    v_spice = u146[4].clone();
    if (rt::contains(rt::k(K + 86), &v__name)? && rt::truthy(&rt::method(&rt::g(n::G__CHILLI_THE_VEGETABLE), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_found = V::list(vec![]);
    'l148: for x147 in rt::iter(&V::tuple(vec![v_main.clone(), v_side.clone()]))? {
        v_part = x147;
        if !rt::truthy(&v_part) {
            continue 'l148;
        }
        v_allowance = self::_an_allowance(&[v_part.clone()])?;
        if rt::truthy(&v_allowance) {
            let _ = rt::method(&v_found, "append", &[v_allowance.clone()], &[])?;
        }
    }
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    v_each = V::list({ let mut l149: Vec<V> = Vec::new();
    for x150 in rt::iter(&v_found)? {
    let u151 = rt::unpack(&x150, 2)?;
    let v_amount = u151[0].clone();
    let v_noun = u151[1].clone();
    l149.push({ let mut s152 = String::new(); rt::push_format(&mut s152, &v_amount, &{ let mut s153 = String::new(); s153.push_str("g"); V::from(s153) })?; s152.push_str(" g of "); rt::push_str(&mut s152, &v_noun); V::from(s152) });
    }
l149 });
    v_total = V::list({ let mut l154: Vec<V> = Vec::new();
    for x155 in rt::iter(&v_found)? {
    let u156 = rt::unpack(&x155, 2)?;
    let v_amount = u156[0].clone();
    let v_noun = u156[1].clone();
    l154.push({ let mut s157 = String::new(); rt::push_str(&mut s157, &self::_a_weight(&[rt::mul(&v_amount, &v_people)?])?); s157.push_str(" of "); rt::push_str(&mut s157, &v_noun); V::from(s157) });
    }
l154 });
    v_dish = v__name.clone();
    if rt::eq(&V::int(rt::len(&v_each)?), &V::Int(1)) {
        v_per_head = rt::index(&v_each, &V::Int(0))?;
        v_all_of_it = rt::index(&v_total, &V::Int(0))?;
    } else {
        v_per_head = rt::method(rt::k(K + 87 /*  and  */), "join", &[v_each.clone()], &[])?;
        v_all_of_it = rt::method(rt::k(K + 87 /*  and  */), "join", &[v_total.clone()], &[])?;
    }
    v_reply = { let mut s158 = String::new(); s158.push_str("For "); rt::push_str(&mut s158, &v_people); s158.push_str(", "); rt::push_str(&mut s158, &v_dish); s158.push_str(" is about "); rt::push_str(&mut s158, &v_per_head); s158.push_str(" each: "); rt::push_str(&mut s158, &v_all_of_it); s158.push_str(" in all."); V::from(s158) };
    if rt::truthy(&v_tomatoes) {
        v_tins = rt::b(B::max, &[V::Int(1), rt::b(B::round, &[rt::div(&v_people, &rt::g(n::G__TIN_FOR))?], &[])?], &[])?;
        v_tin = if rt::eq(&v_tins, &V::Int(1)) { rt::k(K + 88 /* tin */).clone() } else { rt::k(K + 89 /* tins */).clone() };
        let z159 = { let mut s160 = String::new(); s160.push_str(" One 400 g tin of tomatoes does four, so "); rt::push_str(&mut s160, &v_tins); s160.push_str(" "); rt::push_str(&mut s160, &v_tin); s160.push_str("."); V::from(s160) };
        rt::iadd(&mut v_reply, &z159)?;
    }
    if rt::truthy(&v_spice) {
        let z161 = rt::k(K + 90).clone();
        rt::iadd(&mut v_reply, &z161)?;
    }
    return Ok(v_reply.clone());
}
static SIG__a_dish_for_a_table: rt::Sig = rt::Sig { name: "_a_dish_for_a_table", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The per-person allowance for one part of a dish, from the one table of allowances.
pub fn _an_allowance(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_names = a[0].clone();
    let mut v_foods = V::Undef;
    let mut v_amount = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_noun = V::Undef;
    'l163: for x162 in rt::iter(&rt::add(&rt::g(n::G_PER_PERSON), &rt::g(n::G_PER_PERSON_WHEN_COUNTED))?)? {
        let w164 = x162;
        let u164 = rt::unpack(&w164, 4)?;
        v_foods = u164[0].clone();
        v_amount = u164[1].clone();
        v_kind = u164[2].clone();
        v_noun = u164[3].clone();
        if (!rt::eq_str(&v_kind, "g") || !rt::truthy(&v_amount)) {
            continue 'l163;
        }
        if { let mut r165 = false;
        'g165: for x166 in rt::iter(&v_names)? {
        let v_name = x166;
        if rt::contains(&v_foods, &v_name)? { r165 = true; break 'g165; }
        }
r165 } {
            return Ok(V::tuple(vec![v_amount.clone(), v_noun.clone()]));
        }
    }
    return Ok(V::None);
}
static SIG__an_allowance: rt::Sig = rt::Sig { name: "_an_allowance", params: &["names"], positional: 1, vararg: false, kwarg: false };

/// A weight the way a cook says it: kilos past a thousand, with halves kept.
pub fn _a_weight(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_grams = a[0].clone();
    let mut v_kilos = V::Undef;
    if rt::ge(&v_grams, &V::Int(1000))? {
        v_kilos = rt::div(&rt::b(B::round, &[rt::div(&v_grams, &V::Float(100.0))?], &[])?, &V::Int(10))?;
        return Ok({ let mut s167 = String::new(); rt::push_format(&mut s167, &v_kilos, &{ let mut s168 = String::new(); s168.push_str("g"); V::from(s168) })?; s167.push_str(" kg"); V::from(s167) });
    }
    return Ok({ let mut s169 = String::new(); rt::push_format(&mut s169, &v_grams, &{ let mut s170 = String::new(); s170.push_str("g"); V::from(s170) })?; s169.push_str(" g"); V::from(s169) });
}
static SIG__a_weight: rt::Sig = rt::Sig { name: "_a_weight", params: &["grams"], positional: 1, vararg: false, kwarg: false };

/// How many people the groups named in the line add up to, or None when it names none.
///
/// Every group counts: "4 adults and 3 kids" is seven, "3 kids and 2 adults" is five, and a
/// line with one group ("for 4 people", "6 kids") is that group. A child is a person at the
/// table too, so the total is what the shopping and the pan are for - the note that children eat
/// a little less belongs in the answer, not in a count that quietly leaves them out.
pub fn people_in_groups(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_total = V::Undef;
    let mut v_raw = V::Undef;
    let mut v_count = V::Undef;
    v_total = V::Int(0);
    'l173: for x171 in rt::iter(&rt::method(&rt::g(n::G__TABLE_GROUPS), "findall", &[rt::lower(&rt::str(&{ let o172 = v_text.clone(); if rt::truthy(&o172) { o172 } else { rt::k(K + 24 /*  */).clone() } }))?], &[])?)? {
        v_raw = x171;
        v_count = if rt::truthy(&rt::method(&v_raw, "isdigit", &[], &[])?) { rt::b(B::int, &[v_raw.clone()], &[])? } else { rt::get(&rt::g(n::G__GROUP_VALUE), &v_raw)? };
        if rt::truthy(&v_count) {
            let z174 = v_count.clone();
            rt::iadd(&mut v_total, &z174)?;
        }
    }
    return Ok({ let o175 = v_total.clone(); if rt::truthy(&o175) { o175 } else { V::None } });
}
static SIG_people_in_groups: rt::Sig = rt::Sig { name: "people_in_groups", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// How many people the line cooks for, or None when it only says "a person".
pub fn _people_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_grouped = V::Undef;
    let mut v_found = V::Undef;
    let mut v_raw = V::Undef;
    let mut v_said = V::Undef;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 92 /* \\bbetween\\s+us\\b */).clone(), v_clean.clone()], &[])?) {
        return Ok(V::Int(2));
    }
    v_grouped = self::people_in_groups(&[v_clean.clone()])?;
    v_found = rt::method(&rt::g(n::G__PEOPLE_COUNT), "search", &[v_clean.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(v_grouped.clone());
    }
    v_raw = 'n176: {     for x177 in rt::iter(&rt::method(&v_found, "groups", &[], &[])?)? {
    let v_part = x177;
    if !rt::truthy(&v_part) { continue; }
    break 'n176 v_part.clone();
    }
rt::k(K + 24 /*  */).clone() };
    v_said = if rt::truthy(&rt::method(&v_raw, "isdigit", &[], &[])?) { rt::b(B::int, &[v_raw.clone()], &[])? } else { rt::get(&rt::g(n::G__PEOPLE_VALUE), &v_raw)? };
    if (rt::truthy(&v_grouped) && (!rt::truthy(&v_said) || rt::gt(&v_grouped, &v_said)?)) {
        return Ok(v_grouped.clone());
    }
    return Ok(v_said.clone());
}
static SIG__people_asked: rt::Sig = rt::Sig { name: "_people_asked", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// A headcount from the last turn or two: "we are 6 on saturday", then "how much mince".
///
/// The number came one line earlier and the portion question is the same question with the food
/// swapped in, so the count comes with it. Only lines that talk about feeding people count:
/// "3 pans on the go" and "a bit for 10 minutes" are not a table.
///
/// `statements_only` leaves out a count that came inside an earlier portion question: the
/// answer to "how much mince for 4 people" does not make the next line a table of four, and
/// "how much rice per person", asked after it, is still the question about one person.
///
/// A correction of the count is read as the count, even though it has no word for the people in
/// it: "i want to cook a curry for 4 people" then "actually make it for 8" left the table at
/// four, and the portion answer said "About 75 g of dry rice each, so 300 g for four." to
/// somebody who had just said eight. The words that make a line a table can sit on either of
/// the two lines - the one that named the people or the one that corrected the figure - so the
/// test is made over both, and then the newest figure in them is the count.
///
/// A figure with no people word next to it is only a table when it is said as a correction
/// (`CORRECTING`): "put it in the oven for 8" and "i need it for 8" are a time and a date, and
/// a table of eight they never gave is the one thing a portion must not do.
///
/// A count said as a statement about the table stands for a few turns, not one: "there will be
/// nine of us", "how long should it cook for", "my oven is fan assisted", "so its eleven now",
/// "should i change the time", "and how much meat should i buy" - and the meat question got a
/// table of two, because eleven was three lines back and the two lines read held no count. So
/// when the last two lines say nothing, the turns before them are read for a count that still
/// stands, and a line that names people with no number ends the search: the subject has moved
/// on, and an older table is the one thing a portion must not do. Only a line that asks how much
/// or how many reaches back at all - "what size chicken do i need" is a question about the bird,
/// not about how many are eating it.
pub fn _people_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_statements_only = a[1].clone();
    let mut v_asked_for_an_amount = a[2].clone();
    let mut v_lines = V::Undef;
    let mut v_earlier = V::Undef;
    let mut v_said = V::Undef;
    let mut v_text = V::Undef;
    let mut v_found = V::Undef;
    let mut v_older = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    let r178: Result<(), rt::Exc> = 't178: {
        let _ = rt::tr!('t178, rt::import_from(crate::ID, "memory"));
        v_lines = rt::tr!('t178, crate::memory::last_user(&[v_memory.clone(), V::Int(2)]));
        v_earlier = rt::tr!('t178, crate::memory::last_user(&[v_memory.clone(), V::Int(6)]));
        Ok(())
    };
    if let Err(e178) = r178 {
        {
            return Ok(V::None);
        }
    }
    if rt::isa(&v_lines, &[B::str]) {
        v_lines = V::list(vec![v_lines.clone()]);
    }
    v_said = V::list({ let mut l179: Vec<V> = Vec::new();
    for x180 in rt::iter(&{ let o181 = v_lines.clone(); if rt::truthy(&o181) { o181 } else { V::list(vec![]) } })? {
    let v_line = x180;
    l179.push(rt::method(rt::k(K + 70 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o182 = v_line.clone(); if rt::truthy(&o182) { o182 } else { rt::k(K + 24 /*  */).clone() } }))?)?], &[])?);
    }
l179 });
    v_said = V::list({ let mut l183: Vec<V> = Vec::new();
    for x184 in rt::iter(&v_said)? {
    let v_text = x184;
    if !(rt::truthy(&v_text) && !(rt::truthy(&v_statements_only) && rt::truthy(&rt::method(&rt::g(n::G__AN_ASK), "search", &[v_text.clone()], &[])?))) { continue; }
    l183.push(v_text.clone());
    }
l183 });
    'l186: for x185 in rt::iter(&rt::b(B::reversed, &[v_said.clone()], &[])?)? {
        v_text = x185;
        if (!(rt::truthy(&rt::method(&rt::g(n::G__PEOPLE_WORD), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__PEOPLE_COUNT), "search", &[v_text.clone()], &[])?)) && !rt::truthy(&rt::method(&rt::g(n::G_CORRECTING), "search", &[v_text.clone()], &[])?)) {
            continue 'l186;
        }
        if !rt::truthy(&self::_a_table_without_people(&[v_text.clone()])?) {
            continue 'l186;
        }
        v_found = self::_people_asked(&[v_text.clone()])?;
        if (!rt::truthy(&v_found) && rt::truthy(&rt::method(&rt::g(n::G_CORRECTING), "search", &[v_text.clone()], &[])?)) {
            v_found = self::_a_corrected_figure(&[v_text.clone()])?;
        }
        if rt::truthy(&v_found) {
            return Ok(v_found.clone());
        }
    }
    if (rt::truthy(&v_statements_only) || !rt::truthy(&v_asked_for_an_amount)) {
        return Ok(V::None);
    }
    v_older = rt::slice(&V::list({ let mut l187: Vec<V> = Vec::new();
    for x188 in rt::iter(&{ let o189 = v_earlier.clone(); if rt::truthy(&o189) { o189 } else { V::list(vec![]) } })? {
    let v_line = x188;
    l187.push(rt::method(rt::k(K + 70 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o190 = v_line.clone(); if rt::truthy(&o190) { o190 } else { rt::k(K + 24 /*  */).clone() } }))?)?], &[])?);
    }
l187 }), &V::None, &V::Int(-2), &V::None)?;
    return Ok(self::_a_count_that_still_stands(&[v_older.clone()])?);
}
static SIG__people_before: rt::Sig = rt::Sig { name: "_people_before", params: &["memory", "statements_only", "asked_for_an_amount"], positional: 3, vararg: false, kwarg: false };

/// The newest headcount in the turns before the last two, while it still holds.
///
/// People state a table once and then ask two or three things about the plan around it - the
/// time, the oven, the meat - and the count said between those questions is still the table.
/// Only a statement is read: a count inside an earlier portion question is an ask, and "how much
/// mince for 4 people" three lines back is not a table for the rice that follows it. A line that
/// names the people and gives no number ends it, because that is the subject moving on.
pub fn _a_count_that_still_stands(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_older = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_found = V::Undef;
    'l192: for x191 in rt::iter(&rt::b(B::reversed, &[v_older.clone()], &[])?)? {
        v_text = x191;
        if rt::truthy(&rt::method(&rt::g(n::G__AN_ASK), "search", &[v_text.clone()], &[])?) {
            continue 'l192;
        }
        if (rt::truthy(&rt::method(&rt::g(n::G__PEOPLE_WORD), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__PEOPLE_COUNT), "search", &[v_text.clone()], &[])?)) {
            v_found = self::_people_asked(&[v_text.clone()])?;
            if rt::truthy(&v_found) {
                return Ok(v_found.clone());
            }
            return Ok(V::None);
        }
        if rt::truthy(&rt::method(&rt::g(n::G_CORRECTING), "search", &[v_text.clone()], &[])?) {
            v_found = { let o193 = self::_people_asked(&[v_text.clone()])?; if rt::truthy(&o193) { o193 } else { self::_a_corrected_figure(&[v_text.clone()])? } };
            if rt::truthy(&v_found) {
                return Ok(v_found.clone());
            }
        }
    }
    return Ok(V::None);
}
static SIG__a_count_that_still_stands: rt::Sig = rt::Sig { name: "_a_count_that_still_stands", params: &["older"], positional: 1, vararg: false, kwarg: false };

/// A bare figure in a line that corrects something: "so its eleven now".
///
/// A correction of the count says the number without a word for the people in it, which is how
/// people say it out loud: "oh actually my sister is coming with her two kids so its eleven now".
/// The line has to be a correction and the figure has to be a count, so a weight or a time after
/// it is not one (`NOT_A_TABLE`): "put it in the oven for 8" is still a time, and "its 5 in the
/// afternoon" is a clock.
pub fn _a_corrected_figure(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_raw = V::Undef;
    if rt::truthy(&rt::method(&rt::g(n::G__A_CLOCK), "search", &[v_text.clone()], &[])?) {
        return Ok(V::None);
    }
    v_found = rt::method(&rt::g(n::G__A_FIGURE), "search", &[v_text.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    v_raw = rt::method(&v_found, "group", &[V::Int(1)], &[])?;
    return Ok(if rt::truthy(&rt::method(&v_raw, "isdigit", &[], &[])?) { rt::b(B::int, &[v_raw.clone()], &[])? } else { rt::get(&rt::g(n::G__PEOPLE_VALUE), &v_raw)? });
}
static SIG__a_corrected_figure: rt::Sig = rt::Sig { name: "_a_corrected_figure", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when a line with no word for people still says how many it cooks for.
///
/// "a lasagne for six" is a table; "i need it for 8" and "put it in the oven for 8" are a date
/// and a time, and the proof is the word before "for": a dish, not a pronoun or an oven.
pub fn _a_table_without_people(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_before = V::Undef;
    if (rt::truthy(&rt::method(&rt::g(n::G__PEOPLE_WORD), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_CORRECTING), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    v_found = rt::method(&rt::g(n::G__BARE_FOR_COUNT), "search", &[v_text.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::Bool(false));
    }
    v_before = rt::split(&rt::slice(&v_text, &V::None, &rt::method(&v_found, "start", &[], &[])?, &V::None)?)?;
    if !rt::truthy(&v_before) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::contains(&rt::g(n::G__NOT_A_TABLE_BEFORE), &rt::lower(&rt::method(&rt::index(&v_before, &V::Int(-1))?, "strip", &[rt::k(K + 93 /* .,!?;: */).clone()], &[])?)?)?));
}
static SIG__a_table_without_people: rt::Sig = rt::Sig { name: "_a_table_without_people", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// How much of a food a person gets, when the line asks to cook for a number of people.
///
/// "how many potatoes per person" is not a conversion and holds no measure to convert, so it
/// used to get the boiling method or a shrug. The reply gives the portion for one, and the total
/// only for a headcount the person actually said: a handed a number they never gave is the one
/// thing a portion must not do.
pub fn _per_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_people = V::Undef;
    let mut v_stated = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_best = V::Undef;
    let mut v_counted = V::Undef;
    let mut v_names = V::Undef;
    let mut v_amount = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_noun = V::Undef;
    let mut v_name = V::Undef;
    let mut v__name = V::Undef;
    let mut v_bunch = V::Undef;
    let mut v_said = V::Undef;
    let mut v_total = V::Undef;
    let mut v_per = V::Undef;
    let mut v_bottles = V::Undef;
    if !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 94).clone(), v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 95 /* \\b(?:minutes?|mins?|hours?|hrs?|seconds?)\\b */).clone(), v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 96 /* \\bi (?:need|want)\\s+(?:a|an|one|some)\\b */).clone(), v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__COMPONENT), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__PORTION_AVOID), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__BAKING_PORTION), "search", &[v_clean.clone()], &[])?) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 97 /* \\begg */).clone(), v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_people = self::_people_asked(&[v_clean.clone()])?;
    if rt::is_none(&v_people) {
        v_people = self::_people_before(&[v_memory.clone(), V::Bool(false), V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 98 /* \\bhow (?:much|many)\\b */).clone(), v_clean.clone()], &[])?))])?;
        v_stated = V::Bool((!rt::is_none(&v_people) && rt::eq(&self::_people_before(&[v_memory.clone(), V::Bool(true), V::Bool(false)])?, &v_people)));
    } else {
        v_stated = V::Bool(true);
    }
    if (rt::is_none(&v_people) && !rt::truthy(&rt::method(&rt::g(n::G__PEOPLE_WORD), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__PORTION_WORD), "search", &[v_clean.clone()], &[])?)) {
        'l195: for x194 in rt::iter(&rt::g(n::G__WHOLE_PIECE))? {
            v_phrase = x194;
            if rt::truthy(&rt::b(B::re_search, &[{ let mut s196 = String::new(); s196.push_str("\\b"); rt::push_str(&mut s196, &rt::b(B::re_escape, &[v_phrase.clone()], &[])?); s196.push_str("\\b"); V::from(s196) }, v_clean.clone()], &[])?) {
                return Ok(V::None);
            }
        }
    }
    if (!rt::truthy(&rt::method(&rt::g(n::G__PEOPLE_WORD), "search", &[v_clean.clone()], &[])?) && rt::is_none(&v_people) && !rt::truthy(&rt::method(&rt::g(n::G__PORTION_WORD), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__PORTION_COUNT), "search", &[v_clean.clone()], &[])?) && rt::is_none(&v_people) && !rt::truthy(&rt::method(&rt::g(n::G__PEOPLE_WORD), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_best = V::None;
    v_counted = if (rt::truthy(&v_stated) && !rt::truthy(&rt::method(&rt::g(n::G__CONTAINER), "search", &[v_clean.clone()], &[])?)) { rt::g(n::G_PER_PERSON_WHEN_COUNTED) } else { rt::k(K + 19).clone() };
    'l198: for x197 in rt::iter(&rt::add(&rt::g(n::G_PER_PERSON), &v_counted)?)? {
        let w199 = x197;
        let u199 = rt::unpack(&w199, 4)?;
        v_names = u199[0].clone();
        v_amount = u199[1].clone();
        v_kind = u199[2].clone();
        v_noun = u199[3].clone();
        'l201: for x200 in rt::iter(&v_names)? {
            v_name = x200;
            if rt::truthy(&rt::b(B::re_search, &[{ let mut s202 = String::new(); s202.push_str("(?<![\\w.])"); rt::push_str(&mut s202, &rt::b(B::re_escape, &[v_name.clone()], &[])?); s202.push_str("(?![\\w])(?!\\s+(?:dressing|sauce|dip|oil|mayo|mayonnaise|vinaigrette|juice))"); V::from(s202) }, v_clean.clone()], &[])?) {
                if (rt::is_none(&v_best) || rt::gt(&V::int(rt::len(&v_name)?), &V::int(rt::len(&rt::index(&v_best, &V::Int(0))?)?))?) {
                    v_best = V::tuple(vec![v_name.clone(), v_amount.clone(), v_kind.clone(), v_noun.clone()]);
                }
            }
        }
    }
    if !rt::truthy(&v_best) {
        if (!rt::is_none(&v_people) && rt::truthy(&v_stated) && rt::truthy(&rt::method(&rt::g(n::G__PORTION_WORD), "search", &[v_clean.clone()], &[])?)) {
            return Ok({ let mut s203 = String::new(); s203.push_str("A main is about 300 g a head, a plate of pasta or rice 75 to 100 g dry and a buffet six to eight pieces a guest, so for "); rt::push_str(&mut s203, &self::_said_people(&[v_people.clone()])?); s203.push_str(" plan on "); rt::push_str(&mut s203, &self::_mass_of(&[rt::mul(&V::Int(300), &v_people)?])?); s203.push_str(" of the main dish. Tell me what you are cooking and I will do the sum for the shopping."); V::from(s203) });
        }
        return Ok(V::None);
    }
    let w204 = v_best.clone();
    let u204 = rt::unpack(&w204, 4)?;
    v__name = u204[0].clone();
    v_amount = u204[1].clone();
    v_kind = u204[2].clone();
    v_noun = u204[3].clone();
    if (rt::contains(&rt::g(n::G_MADE_NOT_MEASURED), &v_noun)? && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 99).clone(), v_clean.clone()], &[])?) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 100 /* \\bhow (?:much|many|big|large)\\b|\\bwhat size\\b */).clone(), v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::contains(&rt::g(n::G__BIRDS), &v__name)? && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 101 /* \\bhow (?:big|large)\\b|\\bwhat size\\b */).clone(), v_clean.clone()], &[])?)) {
        let p205_0 = rt::g(n::G_BIRD_GRAMS);
        let p205_1 = v__name.clone();
        v_amount = p205_0;
        v_noun = p205_1;
    }
    if rt::eq_str(&v_kind, "each") {
        v_bunch = if (rt::truthy(&rt::method(&v_noun, "endswith", &[rt::k(K + 2 /* s */).clone()], &[])?) || rt::contains(&v_noun, rt::k(K + 70 /*   */))?) { v_noun.clone() } else { rt::add(&v_noun, rt::k(K + 2 /* s */))? };
        v_said = if rt::gt(&v_amount, &V::Int(1))? { { let mut s206 = String::new(); rt::push_str(&mut s206, &v_amount); s206.push_str(" "); rt::push_str(&mut s206, &v_bunch); V::from(s206) } } else { { let mut s207 = String::new(); s207.push_str("1 "); rt::push_str(&mut s207, &v_noun); V::from(s207) } };
        if rt::truthy(&v_people) {
            v_total = if rt::gt(&v_amount, &V::Int(1))? { { let mut s208 = String::new(); rt::push_format(&mut s208, &rt::mul(&v_amount, &v_people)?, &{ let mut s209 = String::new(); s209.push_str("g"); V::from(s209) })?; s208.push_str(" "); rt::push_str(&mut s208, &v_bunch); V::from(s208) } } else { { let mut s210 = String::new(); rt::push_str(&mut s210, &rt::method(&rt::g(n::G__SAID_PEOPLE), "get", &[v_people.clone(), v_people.clone()], &[])?); s210.push_str(" "); rt::push_str(&mut s210, &v_bunch); V::from(s210) } };
            return Ok({ let mut s211 = String::new(); s211.push_str("About "); rt::push_str(&mut s211, &v_said); s211.push_str(" each, so "); rt::push_str(&mut s211, &v_total); s211.push_str(" for "); rt::push_str(&mut s211, &self::_said_people(&[v_people.clone()])?); s211.push_str("."); V::from(s211) });
        }
        if !rt::truthy(&rt::method(&rt::g(n::G__PEOPLE_WORD), "search", &[v_clean.clone()], &[])?) {
            return Ok({ let mut s212 = String::new(); s212.push_str("A portion is about "); rt::push_str(&mut s212, &v_said); s212.push_str("."); V::from(s212) });
        }
        return Ok({ let mut s213 = String::new(); s213.push_str("About "); rt::push_str(&mut s213, &v_said); s213.push_str(" each."); V::from(s213) });
    }
    if rt::eq_str(&v_kind, "bottle") {
        v_per = if rt::eq(&v_amount, &V::Float(0.5)) { rt::k(K + 104 /* half a bottle */).clone() } else { { let mut s214 = String::new(); rt::push_format(&mut s214, &v_amount, &{ let mut s215 = String::new(); s215.push_str("g"); V::from(s215) })?; s214.push_str(" bottles"); V::from(s214) } };
        if !rt::truthy(&v_people) {
            return Ok({ let mut s216 = String::new(); s216.push_str("Allow about "); rt::push_str(&mut s216, &v_per); s216.push_str(" of "); rt::push_str(&mut s216, &v_noun); s216.push_str(" a guest."); V::from(s216) });
        }
        v_bottles = rt::b(B::int, &[rt::b(B::math_ceil, &[rt::mul(&v_amount, &v_people)?], &[])?], &[])?;
        return Ok({ let mut s217 = String::new(); s217.push_str("Allow about "); rt::push_str(&mut s217, &v_per); s217.push_str(" of "); rt::push_str(&mut s217, &v_noun); s217.push_str(" a guest, so "); rt::push_str(&mut s217, &v_bottles); s217.push_str(" "); rt::push_str(&mut s217, &if rt::eq(&v_bottles, &V::Int(1)) { rt::k(K + 103 /* bottle */).clone() } else { rt::k(K + 105 /* bottles */).clone() }); s217.push_str(" for "); rt::push_str(&mut s217, &self::_said_people(&[v_people.clone()])?); s217.push_str("."); V::from(s217) });
    }
    if rt::eq_str(&v_kind, "ml") {
        if rt::truthy(&v_people) {
            return Ok({ let mut s218 = String::new(); s218.push_str("About "); rt::push_str(&mut s218, &v_amount); s218.push_str(" ml of "); rt::push_str(&mut s218, &v_noun); s218.push_str(" each, so "); rt::push_str(&mut s218, &self::_litres_of(&[rt::mul(&v_amount, &v_people)?])?); s218.push_str(" for "); rt::push_str(&mut s218, &self::_said_people(&[v_people.clone()])?); s218.push_str("."); V::from(s218) });
        }
        if !rt::truthy(&rt::method(&rt::g(n::G__PEOPLE_WORD), "search", &[v_clean.clone()], &[])?) {
            return Ok({ let mut s219 = String::new(); s219.push_str("A portion of "); rt::push_str(&mut s219, &v_noun); s219.push_str(" is about "); rt::push_str(&mut s219, &v_amount); s219.push_str(" ml."); V::from(s219) });
        }
        return Ok({ let mut s220 = String::new(); s220.push_str("About "); rt::push_str(&mut s220, &v_amount); s220.push_str(" ml of "); rt::push_str(&mut s220, &v_noun); s220.push_str(" each."); V::from(s220) });
    }
    if rt::truthy(&v_people) {
        return Ok({ let mut s221 = String::new(); s221.push_str("About "); rt::push_str(&mut s221, &self::_grams(&[v_amount.clone()])?); s221.push_str(" g of "); rt::push_str(&mut s221, &v_noun); s221.push_str(" each, so "); rt::push_str(&mut s221, &self::_mass_of(&[rt::mul(&v_amount, &v_people)?])?); s221.push_str(" for "); rt::push_str(&mut s221, &self::_said_people(&[v_people.clone()])?); s221.push_str("."); V::from(s221) });
    }
    if !rt::truthy(&rt::method(&rt::g(n::G__PEOPLE_WORD), "search", &[v_clean.clone()], &[])?) {
        return Ok({ let mut s222 = String::new(); s222.push_str("A portion of "); rt::push_str(&mut s222, &v_noun); s222.push_str(" is about "); rt::push_str(&mut s222, &self::_grams(&[v_amount.clone()])?); s222.push_str(" g."); V::from(s222) });
    }
    return Ok({ let mut s223 = String::new(); s223.push_str("About "); rt::push_str(&mut s223, &self::_grams(&[v_amount.clone()])?); s223.push_str(" g of "); rt::push_str(&mut s223, &v_noun); s223.push_str(" each."); V::from(s223) });
}
static SIG__per_person: rt::Sig = rt::Sig { name: "_per_person", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// A headcount the way it is said: "for one", "for eight", never "for 1".
pub fn _said_people(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_people = a[0].clone();
    return Ok(rt::method(&rt::g(n::G__SAID_PEOPLE), "get", &[v_people.clone(), rt::str(&v_people)], &[])?);
}
static SIG__said_people: rt::Sig = rt::Sig { name: "_said_people", params: &["people"], positional: 1, vararg: false, kwarg: false };

/// A scaled-up portion the way a shopper reads it: 1 kg, not 1,000 g.
pub fn _mass_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_grams = a[0].clone();
    let mut v_kilos = V::Undef;
    if rt::ge(&v_grams, &V::Int(1000))? {
        v_kilos = rt::method(&rt::method(&{ let mut s224 = String::new(); rt::push_format(&mut s224, &rt::div(&v_grams, &V::Int(1000))?, &{ let mut s225 = String::new(); s225.push_str(".1f"); V::from(s225) })?; V::from(s224) }, "rstrip", &[rt::k(K + 20 /* 0 */).clone()], &[])?, "rstrip", &[rt::k(K + 21 /* . */).clone()], &[])?;
        return Ok({ let mut s226 = String::new(); rt::push_str(&mut s226, &v_kilos); s226.push_str(" kg"); V::from(s226) });
    }
    return Ok({ let mut s227 = String::new(); rt::push_str(&mut s227, &self::_grams(&[v_grams.clone()])?); s227.push_str(" g"); V::from(s227) });
}
static SIG__mass_of: rt::Sig = rt::Sig { name: "_mass_of", params: &["grams"], positional: 1, vararg: false, kwarg: false };

/// A scaled-up pour the way a jug reads it: 2.4 litres, not 2,400 ml.
pub fn _litres_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_ml = a[0].clone();
    let mut v_litres = V::Undef;
    if rt::ge(&v_ml, &V::Int(1000))? {
        v_litres = rt::method(&rt::method(&{ let mut s228 = String::new(); rt::push_format(&mut s228, &rt::div(&v_ml, &V::Int(1000))?, &{ let mut s229 = String::new(); s229.push_str(".1f"); V::from(s229) })?; V::from(s228) }, "rstrip", &[rt::k(K + 20 /* 0 */).clone()], &[])?, "rstrip", &[rt::k(K + 21 /* . */).clone()], &[])?;
        return Ok({ let mut s230 = String::new(); rt::push_str(&mut s230, &v_litres); s230.push_str(" litres"); V::from(s230) });
    }
    return Ok({ let mut s231 = String::new(); rt::push_str(&mut s231, &v_ml); s231.push_str(" ml"); V::from(s231) });
}
static SIG__litres_of: rt::Sig = rt::Sig { name: "_litres_of", params: &["ml"], positional: 1, vararg: false, kwarg: false };

/// A count of a picture, said the way a person says it: "two", "two and a half".
///
/// Halves are as precise as a picture gets - "2 and a quarter doubles tennis courts" is a
/// number nobody says - and the word "about" in front of it covers the rounding.
pub fn _count_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_ratio = a[0].clone();
    let mut v_whole = V::Undef;
    let mut v_part = V::Undef;
    v_whole = rt::b(B::int, &[v_ratio.clone()], &[])?;
    v_part = rt::sub(&v_ratio, &v_whole)?;
    if rt::lt(&v_part, &V::Float(0.25))? {
        return Ok(rt::rem(rt::k(K + 107 /* %d */), &v_whole)?);
    }
    if rt::lt(&v_part, &V::Float(0.75))? {
        return Ok(if rt::truthy(&v_whole) { rt::rem(rt::k(K + 108 /* %d and a half */), &v_whole)? } else { rt::k(K + 61 /* half */).clone() });
    }
    return Ok(rt::rem(rt::k(K + 107 /* %d */), &rt::add(&v_whole, &V::Int(1))?)?);
}
static SIG__count_said: rt::Sig = rt::Sig { name: "_count_said", params: &["ratio"], positional: 1, vararg: false, kwarg: false };

/// The nearest thing a person has stood on, said as a count: "about two tennis courts".
pub fn _area_pictures(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_square_metres = a[0].clone();
    let mut v_name = V::Undef;
    let mut v_plural = V::Undef;
    let mut v_size = V::Undef;
    let mut v_ratio = V::Undef;
    'l233: for x232 in rt::iter(&rt::g(n::G__AREA_PICTURES))? {
        let w234 = x232;
        let u234 = rt::unpack(&w234, 3)?;
        v_name = u234[0].clone();
        v_plural = u234[1].clone();
        v_size = u234[2].clone();
        v_ratio = rt::div(&v_square_metres, &v_size)?;
        if (rt::lt(&v_ratio, &V::Int(5))? || rt::eq(&v_size, &rt::index(&rt::index(&rt::g(n::G__AREA_PICTURES), &V::Int(-1))?, &V::Int(2))?)) {
            break 'l233;
        }
    }
    if rt::lt(&rt::bound(&v_ratio, "ratio")?, &V::Float(0.4))? {
        return Ok(rt::add(rt::k(K + 109 /* less than half a  */), &rt::bound(&v_name, "name")?)?);
    }
    if rt::lt(&rt::bound(&v_ratio, "ratio")?, &V::Float(0.75))? {
        return Ok(rt::add(rt::k(K + 110 /* about two thirds of a  */), &rt::bound(&v_name, "name")?)?);
    }
    if rt::lt(&rt::bound(&v_ratio, "ratio")?, &V::Float(1.15))? {
        return Ok(rt::add(rt::k(K + 111 /* about a  */), &rt::bound(&v_name, "name")?)?);
    }
    if rt::lt(&rt::bound(&v_ratio, "ratio")?, &V::Float(1.85))? {
        return Ok(rt::add(rt::k(K + 112 /* a bit more than a  */), &rt::bound(&v_name, "name")?)?);
    }
    return Ok(rt::rem(rt::k(K + 113 /* about %s %s */), &V::tuple(vec![self::_count_said(&[rt::bound(&v_ratio, "ratio")?])?, rt::bound(&v_plural, "plural")?]))?);
}
static SIG__area_pictures: rt::Sig = rt::Sig { name: "_area_pictures", params: &["square_metres"], positional: 1, vararg: false, kwarg: false };

/// The count or share of a land measure said before it: 0.15, half, a quarter, 2.
pub fn _share_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_start = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_found = V::Undef;
    let mut v_word = V::Undef;
    let mut v_value = V::Undef;
    v_text = rt::slice(&v_clean, &V::None, &v_start, &V::None)?;
    v_found = rt::b(B::re_search, &[rt::k(K + 114 /* (\\d+(?:\\.\\d+)?)\\s*(?:of\\s+)?(?:an?\\s+)?$ */).clone(), v_text.clone()], &[])?;
    if rt::truthy(&v_found) {
        return Ok(rt::b(B::float, &[rt::method(&v_found, "group", &[V::Int(1)], &[])?], &[])?);
    }
    'l236: for x235 in rt::iter(&rt::g(n::G__WORD_SHARE))? {
        let w237 = x235;
        let u237 = rt::unpack(&w237, 2)?;
        v_word = u237[0].clone();
        v_value = u237[1].clone();
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 115 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 116 /* \\s*(?:of\\s+)?(?:an?\\s+)?$ */))?, v_text.clone()], &[])?) {
            return Ok(v_value.clone());
        }
    }
    return Ok(V::None);
}
static SIG__share_before: rt::Sig = rt::Sig { name: "_share_before", params: &["clean", "start"], positional: 2, vararg: false, kwarg: false };

/// A number of acres asked *whether it is big*: the size, then the nearest picture of it.
pub fn _land_in_pictures(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_unit = a[1].clone();
    let mut v_clean = a[2].clone();
    let mut v_table = V::Undef;
    let mut v_square_metres = V::Undef;
    let mut v_said = V::Undef;
    let mut v_body = V::Undef;
    v_table = { let mut d238 = rt::Dict::default();
    for x239 in rt::iter(&rt::index(&rt::g(n::G_UNITS), rt::k(K + 117 /* area */))?)? {
    let u240 = rt::unpack(&x239, 3)?;
    let v_name = u240[0].clone();
    let v__ = u240[1].clone();
    let v_size = u240[2].clone();
    let (a238, b238) = (v_name.clone(), v_size.clone());
    rt::dict_put(&mut d238, a238, b238)?;
    }
V::dict(d238) };
    v_square_metres = rt::mul(&v_value, &rt::index(&v_table, &v_unit)?)?;
    if rt::lt(&v_square_metres, &V::Int(1))? {
        return Ok(V::None);
    }
    if rt::lt(&rt::b(B::abs, &[rt::sub(&v_value, &V::Int(1))?], &[])?, &V::Float(1e-09))? {
        v_said = rt::add(rt::k(K + 118 /* One  */), &rt::index(&rt::g(n::G_SAID_ONE), &v_unit)?)?;
    } else {
        if rt::lt(&rt::b(B::abs, &[rt::sub(&v_value, &rt::b(B::round, &[v_value.clone()], &[])?)?], &[])?, &V::Float(1e-09))? {
            v_said = rt::rem(rt::k(K + 119 /* %d %s */), &V::tuple(vec![rt::b(B::round, &[v_value.clone()], &[])?, rt::index(&rt::g(n::G_SAID), &v_unit)?]))?;
        } else {
            v_said = rt::rem(rt::k(K + 120 /* %s %s */), &V::tuple(vec![self::_fmt(&[v_value.clone()])?, rt::index(&rt::g(n::G_SAID), &v_unit)?]))?;
        }
    }
    v_body = rt::rem(rt::k(K + 121 /* %s is about %s square metres - %s */), &V::tuple(vec![v_said.clone(), self::_fmt(&[rt::b(B::round, &[v_square_metres.clone()], &[])?])?, self::_area_pictures(&[v_square_metres.clone()])?]))?;
    if (rt::ge(&v_square_metres, &V::Int(400))? && rt::contains(&v_clean, rt::k(K + 122 /* garden */))?) {
        let z241 = rt::k(K + 123 /* , which is a generous garden for a house */).clone();
        rt::iadd(&mut v_body, &z241)?;
    }
    if rt::lt(&rt::b(B::abs, &[rt::sub(&v_value, &V::Int(1))?], &[])?, &V::Float(1e-09))? {
        return Ok(rt::add(&v_body, rt::k(K + 21 /* . */))?);
    }
    return Ok(rt::add(&rt::add(&v_body, rt::k(K + 124 /* .  */))?, &rt::index(&rt::g(n::G_LAND_PLAIN), &v_unit)?)?);
}
static SIG__land_in_pictures: rt::Sig = rt::Sig { name: "_land_in_pictures", params: &["value", "unit", "clean"], positional: 3, vararg: false, kwarg: false };

/// "how big is an acre": one land measure named, with no number and no second unit.
pub fn _land_size(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_mentions = a[1].clone();
    let mut v_start = V::Undef;
    let mut v_end = V::Undef;
    let mut v_family = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_counted = V::Undef;
    let mut v_pictured = V::Undef;
    let mut v_before = V::Undef;
    if !rt::eq(&V::int(rt::len(&v_mentions)?), &V::Int(1)) {
        return Ok(V::None);
    }
    let w242 = rt::index(&v_mentions, &V::Int(0))?;
    let u242 = rt::unpack(&w242, 4)?;
    v_start = u242[0].clone();
    v_end = u242[1].clone();
    v_family = u242[2].clone();
    v_unit = u242[3].clone();
    if (!rt::eq_str(&v_family, "area") || !rt::contains(&rt::g(n::G_LAND_PLAIN), &v_unit)?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_SIZE_JUDGEMENT), "search", &[v_clean.clone()], &[])?) {
        v_counted = self::_share_before(&[v_clean.clone(), v_start.clone()])?;
        if !rt::is_none(&v_counted) {
            v_pictured = self::_land_in_pictures(&[v_counted.clone(), v_unit.clone(), v_clean.clone()])?;
            if rt::truthy(&v_pictured) {
                return Ok(v_pictured.clone());
            }
        }
    }
    v_before = rt::slice(&v_clean, &rt::b(B::max, &[V::Int(0), rt::sub(&v_start, &V::Int(14))?], &[])?, &v_start, &V::None)?;
    if !rt::truthy(&rt::method(&rt::g(n::G__LAND_ASK), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::b(B::re_search, &[rt::k(K + 125 /* \\d\\s*$ */).clone(), v_before.clone()], &[])?) || rt::truthy(&rt::b(B::re_search, &[rt::k(K + 126 /* \\b(?:two|three|four|five|ten|twenty)\\s+$ */).clone(), v_before.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__UNIT_WORD), "search", &[rt::slice(&v_clean, &v_end, &V::None, &V::None)?], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__TARGET), "search", &[rt::strip(&rt::slice(&v_clean, &V::None, &v_start, &V::None)?)?], &[])?)) {
        return Ok(V::None);
    }
    return Ok(rt::index(&rt::g(n::G_LAND_PLAIN), &v_unit)?);
}
static SIG__land_size: rt::Sig = rt::Sig { name: "_land_size", params: &["clean", "mentions"], positional: 2, vararg: false, kwarg: false };

/// A height typed the way people type it: 5'6, 5ft 6, or 1.8m asked for in feet and inches.
pub fn _height(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_mentions = a[1].clone();
    let mut v_match = V::Undef;
    let mut v_feet = V::Undef;
    let mut v_inches = V::Undef;
    let mut v_total = V::Undef;
    if !{ let mut r243 = false;
    'g243: for x244 in rt::iter(&v_mentions)? {
    let u245 = rt::unpack(&x244, 4)?;
    let v__ = u245[0].clone();
    let v__ = u245[1].clone();
    let v__ = u245[2].clone();
    let v_unit = u245[3].clone();
    if rt::contains(rt::k(K + 127), &v_unit)? { r243 = true; break 'g243; }
    }
r243 } {
        return Ok(V::None);
    }
    v_match = { let o246 = rt::b(B::re_search, &[rt::k(K + 129).clone(), v_clean.clone()], &[])?; if rt::truthy(&o246) { o246 } else { rt::b(B::re_search, &[rt::k(K + 128 /* (\\d)\\s*(?:ft|foot|feet)\\s+(\\d{1,2})\\b */).clone(), v_clean.clone()], &[])? } };
    if !rt::truthy(&v_match) {
        return Ok(self::_metres_in_feet(&[v_clean.clone()])?);
    }
    let p247_0 = rt::b(B::int, &[rt::method(&v_match, "group", &[V::Int(1)], &[])?], &[])?;
    let p247_1 = rt::b(B::int, &[rt::method(&v_match, "group", &[V::Int(2)], &[])?], &[])?;
    v_feet = p247_0;
    v_inches = p247_1;
    if (!{ let c248_0 = V::Int(2); let c248_1 = v_feet.clone(); rt::le(&c248_0, &c248_1)? && { let c248_2 = V::Int(8); rt::le(&c248_1, &c248_2)? } } || rt::gt(&v_inches, &V::Int(11))?) {
        return Ok(V::None);
    }
    v_total = rt::add(&rt::mul(&v_feet, &V::Int(12))?, &v_inches)?;
    return Ok({ let mut s249 = String::new(); rt::push_str(&mut s249, &v_feet); s249.push_str(" feet "); rt::push_str(&mut s249, &v_inches); s249.push_str(" is about "); rt::push_str(&mut s249, &rt::b(B::round, &[rt::mul(&v_total, &V::Float(2.54))?], &[])?); s249.push_str(" cm, or "); rt::push_format(&mut s249, &rt::mul(&v_total, &V::Float(0.0254))?, &{ let mut s250 = String::new(); s250.push_str(".2f"); V::from(s250) })?; s249.push_str(" m."); V::from(s249) });
}
static SIG__height: rt::Sig = rt::Sig { name: "_height", params: &["clean", "mentions"], positional: 2, vararg: false, kwarg: false };

/// True when the number is how far or how long, not how tall.
pub fn _is_a_distance(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__NOT_A_HEIGHT), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 130 /* \\btall\\b */).clone(), v_clean.clone(), V::Int(2)], &[])?))));
}
static SIG__is_a_distance: rt::Sig = rt::Sig { name: "_is_a_distance", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when a stated height comes with a question about something that is not a measure.
pub fn _asks_something_else(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_tail = V::Undef;
    if rt::truthy(&rt::method(&rt::g(n::G__A_COMPLAINT), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    'l252: for x251 in rt::iter(&rt::method(&rt::g(n::G__ASKS_HOW_MANY), "finditer", &[v_clean.clone()], &[])?)? {
        v_match = x251;
        v_thing = rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 131 /* thing */).clone()], &[])?)?;
        if (!rt::truthy(&rt::method(&rt::g(n::G__UNIT_WORD), "fullmatch", &[v_thing.clone()], &[])?) && !rt::contains(&rt::g(n::G__A_MEASURE_SAID_ANOTHER_WAY), &v_thing)?) {
            return Ok(V::Bool(true));
        }
    }
    'l254: for x253 in rt::iter(&rt::method(&rt::g(n::G__ASKS_ELSEWHERE), "finditer", &[v_clean.clone()], &[])?)? {
        v_match = x253;
        v_tail = rt::method(rt::k(K + 70 /*   */), "join", &[rt::slice(&rt::split(&rt::slice(&v_clean, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?)?, &V::None, &V::Int(5), &V::None)?], &[])?;
        if !rt::truthy(&rt::method(&rt::g(n::G__A_MEASURE_QUESTION), "search", &[v_tail.clone()], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__asks_something_else: rt::Sig = rt::Sig { name: "_asks_something_else", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The other number for a height the person states about themselves, or None.
///
/// "im 1.75 metres" -> "1.75 m is about 5 foot 9 (5.7 feet)."
/// "im 5 foot 9" -> "5 foot 9 is about 175 cm, or 1.75 m."
pub fn _own_height(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_metres = V::Undef;
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    let mut v_total = V::Undef;
    let mut v_feet = V::Undef;
    let mut v_inches = V::Undef;
    let mut v_match = V::Undef;
    let mut v_cm = V::Undef;
    if !rt::truthy(&rt::method(&rt::g(n::G__SAYS_OWN_HEIGHT), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_is_a_distance(&[v_clean.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_asks_something_else(&[v_clean.clone()])?) {
        return Ok(V::None);
    }
    let p255_0 = V::None;
    let p255_1 = rt::k(K + 24 /*  */).clone();
    v_metres = p255_0;
    v_said = p255_1;
    v_found = rt::method(&rt::g(n::G__HEIGHT_METRES), "search", &[v_clean.clone()], &[])?;
    if rt::truthy(&v_found) {
        let p256_0 = rt::b(B::float, &[rt::method(&v_found, "group", &[V::Int(1)], &[])?], &[])?;
        let p256_1 = { let mut s257 = String::new(); rt::push_str(&mut s257, &rt::method(&v_found, "group", &[V::Int(1)], &[])?); s257.push_str(" m"); V::from(s257) };
        v_metres = p256_0;
        v_said = p256_1;
    }
    if rt::is_none(&v_metres) {
        v_found = rt::method(&rt::g(n::G__HEIGHT_CM), "search", &[v_clean.clone()], &[])?;
        if rt::truthy(&v_found) {
            let p258_0 = rt::div(&rt::b(B::float, &[rt::method(&v_found, "group", &[V::Int(1)], &[])?], &[])?, &V::Int(100))?;
            let p258_1 = { let mut s259 = String::new(); rt::push_str(&mut s259, &rt::method(&v_found, "group", &[V::Int(1)], &[])?); s259.push_str(" cm"); V::from(s259) };
            v_metres = p258_0;
            v_said = p258_1;
        }
    }
    if !rt::is_none(&v_metres) {
        if !{ let c260_0 = V::Float(1.2); let c260_1 = v_metres.clone(); rt::le(&c260_0, &c260_1)? && { let c260_2 = V::Float(2.2); rt::le(&c260_1, &c260_2)? } } {
            return Ok(V::None);
        }
        v_total = rt::div(&v_metres, &V::Float(0.0254))?;
        v_feet = rt::b(B::int, &[rt::floor_div(&v_total, &V::Int(12))?], &[])?;
        v_inches = rt::b(B::round, &[rt::sub(&v_total, &rt::mul(&v_feet, &V::Int(12))?)?], &[])?;
        if rt::eq(&v_inches, &V::Int(12)) {
            let p261_0 = rt::add(&v_feet, &V::Int(1))?;
            let p261_1 = V::Int(0);
            v_feet = p261_0;
            v_inches = p261_1;
        }
        return Ok({ let mut s262 = String::new(); rt::push_str(&mut s262, &v_said); s262.push_str(" is about "); rt::push_str(&mut s262, &v_feet); s262.push_str(" foot "); rt::push_str(&mut s262, &v_inches); s262.push_str(" ("); rt::push_format(&mut s262, &rt::div(&v_total, &V::Int(12))?, &{ let mut s263 = String::new(); s263.push_str(".1f"); V::from(s263) })?; s262.push_str(" feet)."); V::from(s262) });
    }
    v_match = { let o264 = rt::method(&rt::g(n::G__HEIGHT_FEET), "search", &[v_clean.clone()], &[])?; if rt::truthy(&o264) { o264 } else { rt::method(&rt::g(n::G__HEIGHT_FEET_WORD), "search", &[v_clean.clone()], &[])? } };
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    let p265_0 = rt::b(B::int, &[rt::method(&v_match, "group", &[V::Int(1)], &[])?], &[])?;
    let p265_1 = rt::b(B::int, &[rt::method(&v_match, "group", &[V::Int(2)], &[])?], &[])?;
    v_feet = p265_0;
    v_inches = p265_1;
    if rt::gt(&v_inches, &V::Int(11))? {
        return Ok(V::None);
    }
    v_cm = rt::b(B::round, &[rt::mul(&rt::add(&rt::mul(&v_feet, &V::Int(12))?, &v_inches)?, &V::Float(2.54))?], &[])?;
    return Ok({ let mut s266 = String::new(); rt::push_str(&mut s266, &v_feet); s266.push_str(" foot "); rt::push_str(&mut s266, &v_inches); s266.push_str(" is about "); rt::push_str(&mut s266, &v_cm); s266.push_str(" cm, or "); rt::push_format(&mut s266, &rt::div(&v_cm, &V::Int(100))?, &{ let mut s267 = String::new(); s267.push_str(".2f"); V::from(s267) })?; s266.push_str(" m."); V::from(s266) });
}
static SIG__own_height: rt::Sig = rt::Sig { name: "_own_height", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// A height given in metres or centimetres, asked for in feet and inches.
///
/// Only a height: 1.2 m to 2.2 m covers a child to a tall adult, so a room, a run or a
/// length of cable is left to the plain conversion. "1.8m" reaches here as "1.8 m" because
/// _JOINED puts the space in, which is why the metre spelling is worth its own branch.
pub fn _metres_in_feet(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_metres = V::Undef;
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    let mut v_total = V::Undef;
    let mut v_feet = V::Undef;
    let mut v_inches = V::Undef;
    if !rt::truthy(&rt::method(&rt::g(n::G__ASKS_FEET), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    let p268_0 = V::None;
    let p268_1 = rt::k(K + 24 /*  */).clone();
    v_metres = p268_0;
    v_said = p268_1;
    v_found = rt::b(B::re_search, &[rt::k(K + 132 /* (?<![\\w.])(\\d(?:\\.\\d{1,2})?)\\s*(?:m|metres?|meters?)(?!\\w) */).clone(), v_clean.clone()], &[])?;
    if rt::truthy(&v_found) {
        let p269_0 = rt::b(B::float, &[rt::method(&v_found, "group", &[V::Int(1)], &[])?], &[])?;
        let p269_1 = { let mut s270 = String::new(); rt::push_str(&mut s270, &rt::method(&v_found, "group", &[V::Int(1)], &[])?); s270.push_str(" m"); V::from(s270) };
        v_metres = p269_0;
        v_said = p269_1;
    } else {
        v_found = rt::b(B::re_search, &[rt::k(K + 133).clone(), v_clean.clone()], &[])?;
        if rt::truthy(&v_found) {
            let p271_0 = rt::div(&rt::b(B::float, &[rt::method(&v_found, "group", &[V::Int(1)], &[])?], &[])?, &V::Int(100))?;
            let p271_1 = { let mut s272 = String::new(); rt::push_str(&mut s272, &rt::method(&v_found, "group", &[V::Int(1)], &[])?); s272.push_str(" cm"); V::from(s272) };
            v_metres = p271_0;
            v_said = p271_1;
        }
    }
    if (rt::is_none(&v_metres) || !{ let c273_0 = V::Float(1.2); let c273_1 = v_metres.clone(); rt::le(&c273_0, &c273_1)? && { let c273_2 = V::Float(2.2); rt::le(&c273_1, &c273_2)? } }) {
        return Ok(V::None);
    }
    v_total = rt::div(&v_metres, &V::Float(0.0254))?;
    v_feet = rt::b(B::int, &[rt::floor_div(&v_total, &V::Int(12))?], &[])?;
    v_inches = rt::b(B::round, &[rt::sub(&v_total, &rt::mul(&v_feet, &V::Int(12))?)?], &[])?;
    if rt::eq(&v_inches, &V::Int(12)) {
        let p274_0 = rt::add(&v_feet, &V::Int(1))?;
        let p274_1 = V::Int(0);
        v_feet = p274_0;
        v_inches = p274_1;
    }
    return Ok({ let mut s275 = String::new(); rt::push_str(&mut s275, &v_said); s275.push_str(" is about "); rt::push_str(&mut s275, &v_feet); s275.push_str(" foot "); rt::push_str(&mut s275, &v_inches); s275.push_str(" ("); rt::push_format(&mut s275, &rt::div(&v_total, &V::Int(12))?, &{ let mut s276 = String::new(); s276.push_str(".1f"); V::from(s276) })?; s275.push_str(" feet)."); V::from(s275) });
}
static SIG__metres_in_feet: rt::Sig = rt::Sig { name: "_metres_in_feet", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// Grams in a cup, mug, tablespoon or teaspoon of a dry thing, asked about by name.
///
/// Cups and spoons measure volume, so a dry ingredient's weight depends on what it is;
/// GRAMS_PER_CUP holds the weights cooks use, scaled down for the smaller spoons.
pub fn _cup_of_something(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_measure = V::Undef;
    let mut v_share = V::Undef;
    let mut v_text = V::Undef;
    let mut v_spoon = V::Undef;
    let mut v_food = V::Undef;
    let mut v_grams = V::Undef;
    let mut v_amount = V::Undef;
    let mut v_named = V::Undef;
    let mut v_said = V::Undef;
    if rt::truthy(&rt::method(&rt::g(n::G__PER_CUP), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    let p277_0 = rt::k(K + 4 /* cup */).clone();
    let p277_1 = V::Float(1.0);
    v_measure = p277_0;
    v_share = p277_1;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 84 /* \\bmugs?\\b */).clone(), v_clean.clone()], &[])?) {
        let p278_0 = rt::k(K + 134 /* mug */).clone();
        let p278_1 = rt::div(&V::Int(240), &V::Int(250))?;
        v_measure = p278_0;
        v_share = p278_1;
    } else {
        if rt::truthy(&self::_names_unit(&[v_clean.clone(), rt::k(K + 135 /* tbsp */).clone()])?) {
            let p279_0 = rt::k(K + 136 /* tablespoon */).clone();
            let p279_1 = V::Float(16.0);
            v_measure = p279_0;
            v_share = p279_1;
        } else {
            if rt::truthy(&self::_names_unit(&[v_clean.clone(), rt::k(K + 137 /* tsp */).clone()])?) {
                let p280_0 = rt::k(K + 138 /* teaspoon */).clone();
                let p280_1 = V::Float(48.0);
                v_measure = p280_0;
                v_share = p280_1;
            } else {
                if rt::truthy(&self::_names_unit(&[v_clean.clone(), rt::k(K + 139 /* dessertspoon */).clone()])?) {
                    let p281_0 = rt::k(K + 139 /* dessertspoon */).clone();
                    let p281_1 = V::Float(24.0);
                    v_measure = p281_0;
                    v_share = p281_1;
                }
            }
        }
    }
    v_text = rt::add(rt::k(K + 140 /* a  */), &v_measure)?;
    if rt::contains(rt::k(K + 141), &v_measure)? {
        v_spoon = V::list({ let mut l282: Vec<V> = Vec::new();
        for x283 in rt::iter(&rt::g(n::G_GRAMS_PER_TSP))? {
        let u284 = rt::unpack(&x283, 2)?;
        let v_food = u284[0].clone();
        let v_grams = u284[1].clone();
        if !rt::truthy(&rt::b(B::re_search, &[{ let mut s285 = String::new(); s285.push_str("\\b"); rt::push_str(&mut s285, &rt::b(B::re_escape, &[v_food.clone()], &[])?); s285.push_str("\\b"); V::from(s285) }, v_clean.clone()], &[])?) { continue; }
        l282.push(V::tuple(vec![v_food.clone(), v_grams.clone()]));
        }
l282 });
        if rt::truthy(&v_spoon) {
            let w286 = rt::b(B::max, &[v_spoon.clone()], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["row"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
            let _depth = rt::enter()?;
            let mut v_row = a[0].clone();
            Ok(V::int(rt::len(&rt::index(&v_row, &V::Int(0))?)?))
}) })])?;
            let u286 = rt::unpack(&w286, 2)?;
            v_food = u286[0].clone();
            v_grams = u286[1].clone();
            v_amount = rt::div(&rt::mul(&v_grams, &rt::div(&V::Float(240.0), &v_share)?)?, &V::Float(5.0))?;
            return Ok({ let mut s287 = String::new(); s287.push_str("A "); rt::push_str(&mut s287, &v_measure); s287.push_str(" of "); rt::push_str(&mut s287, &v_food); s287.push_str(" is about "); rt::push_str(&mut s287, &self::_fmt(&[v_amount.clone()])?); s287.push_str(" g."); V::from(s287) });
        }
    }
    v_named = self::_food_named(&[v_clean.clone()])?;
    if (rt::truthy(&v_named) && rt::truthy(&self::_asks_for_weight(&[v_clean.clone()])?)) {
        let w288 = v_named.clone();
        let u288 = rt::unpack(&w288, 2)?;
        v_food = u288[0].clone();
        v_grams = u288[1].clone();
        v_amount = if rt::eq(&v_share, &V::Float(1.0)) { v_grams.clone() } else { rt::b(B::max, &[V::Int(1), rt::b(B::round, &[rt::div(&v_grams, &v_share)?], &[])?], &[])? };
        v_said = rt::method(&rt::g(n::G_AS_KITCHEN_SAYS), "get", &[v_food.clone(), v_food.clone()], &[])?;
        return Ok({ let mut s289 = String::new(); s289.push_str("A "); rt::push_str(&mut s289, &v_measure); s289.push_str(" of "); rt::push_str(&mut s289, &v_said); s289.push_str(" is about "); rt::push_str(&mut s289, &self::_grams(&[v_amount.clone()])?); s289.push_str(" g."); V::from(s289) });
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__WEIGH), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::b(B::re_search, &[rt::k(K + 142 /* \\b(grams?|g|oz|ounces?|kg)\\b */).clone(), v_clean.clone()], &[])?)) {
        return Ok(rt::add(&rt::add(rt::k(K + 143 /* It depends what is in  */), &v_text)?, rt::k(K + 144))?);
    }
    return Ok(V::None);
}
static SIG__cup_of_something: rt::Sig = rt::Sig { name: "_cup_of_something", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// A handful, and how many grams of the food in it.
///
/// "How many grams in a handful of almonds" is the everyday version of a serving, and the
/// answer is a quarter of a cup of whatever it is: the cup weight this table already holds
/// gives the grams. Without a named food there is still a useful figure to give, so the
/// reply gives the quarter cup and three weights that show the spread.
pub fn _handful(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_food = V::Undef;
    let mut v_name = V::Undef;
    let mut v_grams_per_cup = V::Undef;
    let mut v_said = V::Undef;
    let mut v_stuff = V::Undef;
    let mut v_said_food = V::Undef;
    if !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 145 /* \\bhandfuls?\\b */).clone(), v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if !(rt::truthy(&self::_asks_for_weight(&[v_clean.clone()])?) || rt::truthy(&rt::b(B::re_search, &[rt::k(K + 146 /* \\bhow much\\b */).clone(), v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 147).clone(), v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    v_food = self::_food_named(&[v_clean.clone()])?;
    if rt::truthy(&v_food) {
        let w290 = v_food.clone();
        let u290 = rt::unpack(&w290, 2)?;
        v_name = u290[0].clone();
        v_grams_per_cup = u290[1].clone();
        v_said = rt::method(&rt::g(n::G_AS_KITCHEN_SAYS), "get", &[v_name.clone(), v_name.clone()], &[])?;
        return Ok({ let mut s291 = String::new(); s291.push_str("A handful of "); rt::push_str(&mut s291, &v_said); s291.push_str(" is about "); rt::push_str(&mut s291, &self::_grams(&[rt::b(B::round, &[rt::div(&v_grams_per_cup, &V::Int(4))?], &[])?])?); s291.push_str(" g, since a handful is roughly a quarter of a cup."); V::from(s291) });
    }
    v_stuff = rt::k(K + 24 /*  */).clone();
    v_said_food = rt::b(B::re_search, &[rt::k(K + 148).clone(), v_clean.clone()], &[])?;
    if rt::truthy(&v_said_food) {
        v_stuff = rt::join(rt::k(K + 70 /*   */), { let mut l292: Vec<V> = Vec::new();
        for x293 in rt::iter(&rt::split(&rt::method(&v_said_food, "group", &[V::Int(1)], &[])?)?)? {
        let v_word = x293;
        if !!rt::contains(&rt::g(n::G__NOT_A_FOOD), &v_word)? { continue; }
        l292.push(v_word.clone());
        }
l292 })?;
    }
    if rt::truthy(&v_stuff) {
        return Ok({ let mut s294 = String::new(); s294.push_str("A handful of "); rt::push_str(&mut s294, &v_stuff); s294.push_str(" is about a quarter of a cup, but the weight depends on what is in it: 35 g of nuts against 8 g of spinach."); V::from(s294) });
    }
    return Ok(rt::k(K + 149).clone());
}
static SIG__handful: rt::Sig = rt::Sig { name: "_handful", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the line wants a weight: "how many grams", "what does a cup weigh", "in oz".
///
/// "How much water for two cups of tea" names a food and a cup but wants a pour, not grams,
/// so a food's cup weight is only given when the line itself asks for a weight. A figure in
/// pounds that the line is judging the price of is money, not a weight, so it asks nothing about
/// grams: "is 4 pounds a lot for a pint of milk" wants the price the milk sells at.
pub fn _asks_for_weight(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    if rt::truthy(&rt::method(&rt::g(n::G__POUNDS_IS_MONEY), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__WEIGH), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 150 /* \\b(?:grams?|g|kg|kilograms?|oz|ounces?|pounds?|lbs?)\\b */).clone(), v_clean.clone()], &[])?)));
}
static SIG__asks_for_weight: rt::Sig = rt::Sig { name: "_asks_for_weight", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the line names this unit, in any of its words.
pub fn _names_unit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_unit = a[1].clone();
    let mut v__ = V::Undef;
    let mut v_items = V::Undef;
    let mut v_name = V::Undef;
    let mut v_words = V::Undef;
    'l296: for x295 in rt::iter(&rt::method(&rt::g(n::G_UNITS), "items", &[], &[])?)? {
        let w297 = x295;
        let u297 = rt::unpack(&w297, 2)?;
        v__ = u297[0].clone();
        v_items = u297[1].clone();
        'l299: for x298 in rt::iter(&v_items)? {
            let w300 = x298;
            let u300 = rt::unpack(&w300, 3)?;
            v_name = u300[0].clone();
            v_words = u300[1].clone();
            v__ = u300[2].clone();
            if (rt::eq(&v_name, &v_unit) && { let mut r301 = false;
            'g301: for x302 in rt::iter(&v_words)? {
            let v_word = x302;
            if rt::truthy(&rt::b(B::re_search, &[{ let mut s303 = String::new(); s303.push_str("\\b"); rt::push_str(&mut s303, &rt::b(B::re_escape, &[v_word.clone()], &[])?); s303.push_str("\\b"); V::from(s303) }, v_clean.clone()], &[])?) { r301 = true; break 'g301; }
            }
r301 }) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__names_unit: rt::Sig = rt::Sig { name: "_names_unit", params: &["clean", "unit"], positional: 2, vararg: false, kwarg: false };

/// A recipe's fractions as decimals, so "3/4 cup" reads as three quarters of a cup.
pub fn _frac(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_unit_and_a_half = V::Undef;
    let mut v_mixed = V::Undef;
    let mut v_word_fraction = V::Undef;
    let mut v_value = V::Undef;
    let mut v_slash = V::Undef;
    v_unit_and_a_half = { static SIG: rt::Sig = rt::Sig { name: "unit_and_a_half", params: &["match"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_match = a[0].clone();
    let mut v_count = V::Undef;
    let mut v_whole = V::Undef;
    v_count = { let o304 = rt::method(&v_match, "group", &[rt::k(K + 152 /* count */).clone()], &[])?; if rt::truthy(&o304) { o304 } else { rt::k(K + 151 /* one */).clone() } };
    v_whole = if rt::truthy(&rt::method(&v_count, "isdigit", &[], &[])?) { { let o305 = rt::get(&rt::g(n::G__SAID_WHOLE), &v_count)?; if rt::truthy(&o305) { o305 } else { rt::b(B::int, &[v_count.clone()], &[])? } } } else { rt::index(&rt::g(n::G__SAID_WHOLE), &v_count)? };
    return Ok({ let mut s306 = String::new(); rt::push_format(&mut s306, &rt::add(&v_whole, &V::Float(0.5))?, &{ let mut s307 = String::new(); s307.push_str("g"); V::from(s307) })?; s306.push_str(" "); rt::push_str(&mut s306, &rt::method(&v_match, "group", &[rt::k(K + 153 /* unit */).clone()], &[])?); V::from(s306) });
}) };
    v_clean = rt::method(&rt::g(n::G__UNIT_AND_A_HALF), "sub", &[v_unit_and_a_half.clone(), v_clean.clone()], &[])?;
    v_mixed = { static SIG: rt::Sig = rt::Sig { name: "mixed", params: &["match"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_match = a[0].clone();
    let mut v_value = V::Undef;
    v_value = rt::get(&rt::g(n::G__FRACTION), &V::tuple(vec![rt::method(&v_match, "group", &[V::Int(2)], &[])?, rt::method(&v_match, "group", &[V::Int(3)], &[])?]))?;
    if !rt::truthy(&v_value) {
        return Ok(rt::method(&v_match, "group", &[V::Int(0)], &[])?);
    }
    return Ok({ let mut s308 = String::new(); rt::push_format(&mut s308, &rt::add(&rt::b(B::int, &[rt::method(&v_match, "group", &[V::Int(1)], &[])?], &[])?, &v_value)?, &{ let mut s309 = String::new(); s309.push_str("g"); V::from(s309) })?; V::from(s308) });
}) };
    v_clean = rt::method(&rt::g(n::G__MIXED), "sub", &[v_mixed.clone(), v_clean.clone()], &[])?;
    v_clean = rt::method(&rt::g(n::G__AND_A_HALF), "sub", &[{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["m"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_m = a[0].clone();
    Ok({ let mut s310 = String::new(); rt::push_format(&mut s310, &rt::add(&{ let o311 = rt::get(&rt::g(n::G__SAID_WHOLE), &rt::method(&v_m, "group", &[V::Int(1)], &[])?)?; if rt::truthy(&o311) { o311 } else { rt::b(B::int, &[rt::method(&v_m, "group", &[V::Int(1)], &[])?], &[])? } }, &V::Float(0.5))?, &{ let mut s312 = String::new(); s312.push_str("g"); V::from(s312) })?; V::from(s310) })
}) }, v_clean.clone()], &[])?;
    'l314: for x313 in rt::iter(&rt::g(n::G__WORD_FRACTION))? {
        let w315 = x313;
        let u315 = rt::unpack(&w315, 2)?;
        v_word_fraction = u315[0].clone();
        v_value = u315[1].clone();
        v_clean = rt::method(&v_word_fraction, "sub", &[v_value.clone(), v_clean.clone()], &[])?;
    }
    v_slash = { static SIG: rt::Sig = rt::Sig { name: "slash", params: &["match"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_match = a[0].clone();
    let mut v_value = V::Undef;
    v_value = rt::get(&rt::g(n::G__FRACTION), &V::tuple(vec![rt::method(&v_match, "group", &[V::Int(1)], &[])?, rt::method(&v_match, "group", &[V::Int(2)], &[])?]))?;
    return Ok(if rt::truthy(&v_value) { rt::method(&rt::method(&{ let mut s316 = String::new(); rt::push_format(&mut s316, &v_value, &{ let mut s317 = String::new(); s317.push_str(".4f"); V::from(s317) })?; V::from(s316) }, "rstrip", &[rt::k(K + 20 /* 0 */).clone()], &[])?, "rstrip", &[rt::k(K + 21 /* . */).clone()], &[])? } else { rt::method(&v_match, "group", &[V::Int(0)], &[])? });
}) };
    return Ok(rt::method(&rt::g(n::G__SLASH), "sub", &[v_slash.clone(), v_clean.clone()], &[])?);
}
static SIG__frac: rt::Sig = rt::Sig { name: "_frac", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The rule for a conversion asked as a rule: no numbers, so the factor and one example.
pub fn _rule_sentence(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_family = a[0].clone();
    let mut v_from_unit = a[1].clone();
    let mut v_to_unit = a[2].clone();
    let mut v_source = V::Undef;
    let mut v_target = V::Undef;
    let mut v_factor = V::Undef;
    let mut v_said_from = V::Undef;
    let mut v_said_to = V::Undef;
    let mut v_rule = V::Undef;
    let mut v_amount = V::Undef;
    let mut v_candidate = V::Undef;
    let mut v_example = V::Undef;
    v_source = self::_factor(&[v_family.clone(), v_from_unit.clone()])?;
    v_target = self::_factor(&[v_family.clone(), v_to_unit.clone()])?;
    if (!rt::truthy(&v_source) || !rt::truthy(&v_target) || rt::lt(&rt::b(B::abs, &[rt::sub(&v_source, &v_target)?], &[])?, &V::Float(1e-09))?) {
        return Ok(V::None);
    }
    v_factor = rt::div(&v_source, &v_target)?;
    v_said_from = rt::method(&rt::g(n::G_SAID), "get", &[v_from_unit.clone(), v_from_unit.clone()], &[])?;
    v_said_to = rt::method(&rt::g(n::G_SAID), "get", &[v_to_unit.clone(), v_to_unit.clone()], &[])?;
    if rt::ge(&v_factor, &V::Int(1))? {
        v_rule = { let mut s318 = String::new(); s318.push_str("multiply the "); rt::push_str(&mut s318, &v_said_from); s318.push_str(" by "); rt::push_str(&mut s318, &self::_fmt(&[v_factor.clone()])?); V::from(s318) };
    } else {
        v_rule = { let mut s319 = String::new(); s319.push_str("divide the "); rt::push_str(&mut s319, &v_said_from); s319.push_str(" by "); rt::push_str(&mut s319, &self::_fmt(&[rt::div(&V::Int(1), &v_factor)?])?); V::from(s319) };
    }
    v_amount = V::Int(1);
    'l321: for x320 in rt::iter(rt::k(K + 154))? {
        v_candidate = x320;
        v_amount = v_candidate.clone();
        if rt::ge(&rt::mul(&v_candidate, &v_factor)?, &V::Int(1))? {
            break 'l321;
        }
    }
    v_example = { let mut s322 = String::new(); rt::push_str(&mut s322, &self::_fmt(&[v_amount.clone()])?); s322.push_str(" "); rt::push_str(&mut s322, &self::_say(&[v_amount.clone(), v_from_unit.clone(), V::Bool(rt::eq(&v_amount, &V::Int(1)))])?); s322.push_str(" is "); rt::push_str(&mut s322, &self::_fmt(&[rt::mul(&v_amount, &v_factor)?])?); s322.push_str(" "); rt::push_str(&mut s322, &self::_say(&[rt::mul(&v_amount, &v_factor)?, v_to_unit.clone(), V::None])?); V::from(s322) };
    return Ok({ let mut s323 = String::new(); s323.push_str("To go from "); rt::push_str(&mut s323, &v_said_from); s323.push_str(" to "); rt::push_str(&mut s323, &v_said_to); s323.push_str(", "); rt::push_str(&mut s323, &v_rule); s323.push_str(": "); rt::push_str(&mut s323, &v_example); s323.push_str("."); V::from(s323) });
}
static SIG__rule_sentence: rt::Sig = rt::Sig { name: "_rule_sentence", params: &["family", "from_unit", "to_unit"], positional: 3, vararg: false, kwarg: false };

/// True when the line is nothing but two units and the word between them: "km to miles".
///
/// The units are taken out by where they were found, not word by word: a unit can be two words
/// ("ml to fl oz", "kin to fluid ounces") and the old word check read "fl" as a stray, so every
/// line naming a fluid ounce as one of a bare pair returned None.
pub fn _is_bare_pair(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_mentions = a[1].clone();
    let mut v_rest = V::Undef;
    let mut v_start = V::Undef;
    let mut v_end = V::Undef;
    let mut v__family = V::Undef;
    let mut v__unit = V::Undef;
    let mut v_words = V::Undef;
    if rt::lt(&V::int(rt::len(&v_mentions)?), &V::Int(2))? {
        return Ok(V::Bool(false));
    }
    v_rest = v_clean.clone();
    'l325: for x324 in rt::iter(&rt::b(B::reversed, &[v_mentions.clone()], &[])?)? {
        let w326 = x324;
        let u326 = rt::unpack(&w326, 4)?;
        v_start = u326[0].clone();
        v_end = u326[1].clone();
        v__family = u326[2].clone();
        v__unit = u326[3].clone();
        v_rest = rt::add(&rt::add(&rt::slice(&v_rest, &V::None, &v_start, &V::None)?, rt::k(K + 70 /*   */))?, &rt::slice(&v_rest, &v_end, &V::None, &V::None)?)?;
    }
    v_rest = rt::b(B::re_sub, &[rt::k(K + 155 /* \\d+(?:\\.\\d+)? */).clone(), rt::k(K + 70 /*   */).clone(), v_rest.clone()], &[])?;
    v_words = rt::b(B::re_findall, &[rt::k(K + 156 /* [a-z]+ */).clone(), v_rest.clone()], &[])?;
    return Ok(V::Bool((rt::truthy(&v_words) && { let mut r329 = true;
    'g329: for x330 in rt::iter(&v_words)? {
    let v_word = x330;
    if !rt::contains(&rt::g(n::G__BARE_JOIN), &v_word)? { r329 = false; break 'g329; }
    }
r329 })));
}
static SIG__is_bare_pair: rt::Sig = rt::Sig { name: "_is_bare_pair", params: &["clean", "mentions"], positional: 2, vararg: false, kwarg: false };

/// Both sides of a conversion, with a bare ounce read in the other side's family.
pub fn _the_ounce_pair(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_family = a[0].clone();
    let mut v_unit = a[1].clone();
    let mut v_other_family = a[2].clone();
    let mut v_other_unit = a[3].clone();
    if (rt::eq_str(&v_unit, "ounce") && rt::eq_str(&v_other_family, "volume")) {
        return Ok(V::tuple(vec![rt::k(K + 82 /* volume */).clone(), rt::k(K + 158 /* fl oz */).clone(), v_other_family.clone(), v_other_unit.clone()]));
    }
    if (rt::eq_str(&v_other_unit, "ounce") && rt::eq_str(&v_family, "volume")) {
        return Ok(V::tuple(vec![v_family.clone(), v_unit.clone(), rt::k(K + 82 /* volume */).clone(), rt::k(K + 158 /* fl oz */).clone()]));
    }
    if (rt::eq_str(&v_unit, "fl oz") && rt::eq_str(&v_other_family, "mass")) {
        return Ok(V::tuple(vec![rt::k(K + 29 /* mass */).clone(), rt::k(K + 157 /* ounce */).clone(), v_other_family.clone(), v_other_unit.clone()]));
    }
    if (rt::eq_str(&v_other_unit, "fl oz") && rt::eq_str(&v_family, "mass")) {
        return Ok(V::tuple(vec![v_family.clone(), v_unit.clone(), rt::k(K + 29 /* mass */).clone(), rt::k(K + 157 /* ounce */).clone()]));
    }
    return Ok(V::tuple(vec![v_family.clone(), v_unit.clone(), v_other_family.clone(), v_other_unit.clone()]));
}
static SIG__the_ounce_pair: rt::Sig = rt::Sig { name: "_the_ounce_pair", params: &["family", "unit", "other_family", "other_unit"], positional: 4, vararg: false, kwarg: false };

/// "how do i convert km to miles" names the two units and no number: give the rule.
pub fn _how_to_convert(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_mentions = a[1].clone();
    let mut v_position = V::Undef;
    let mut v_start = V::Undef;
    let mut v__end = V::Undef;
    let mut v_family = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_other_start = V::Undef;
    let mut v__oend = V::Undef;
    let mut v_other_family = V::Undef;
    let mut v_other_unit = V::Undef;
    if (!rt::truthy(&rt::method(&rt::g(n::G__HOW_TO), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&self::_is_bare_pair(&[v_clean.clone(), v_mentions.clone()])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__NUMBER), "search", &[v_clean.clone()], &[])?) || { let mut r331 = false;
    'g331: for x332 in rt::iter(&v_mentions)? {
    let u333 = rt::unpack(&x332, 4)?;
    let v_start = u333[0].clone();
    let v__end = u333[1].clone();
    let v__f = u333[2].clone();
    let v__u = u333[3].clone();
    if !rt::is_none(&self::_number_before(&[v_clean.clone(), v_start.clone()])?) { r331 = true; break 'g331; }
    }
r331 }) {
        return Ok(V::None);
    }
    'l335: for x334 in rt::iter(&rt::b(B::enumerate, &[v_mentions.clone()], &[])?)? {
        let w336 = x334;
        let u336 = rt::unpack(&w336, 2)?;
        v_position = u336[0].clone();
        let w337 = u336[1].clone();
        let u337 = rt::unpack(&w337, 4)?;
        v_start = u337[0].clone();
        v__end = u337[1].clone();
        v_family = u337[2].clone();
        v_unit = u337[3].clone();
        'l339: for x338 in rt::iter(&rt::slice(&v_mentions, &rt::add(&v_position, &V::Int(1))?, &V::None, &V::None)?)? {
            let w340 = x338;
            let u340 = rt::unpack(&w340, 4)?;
            v_other_start = u340[0].clone();
            v__oend = u340[1].clone();
            v_other_family = u340[2].clone();
            v_other_unit = u340[3].clone();
            let w341 = self::_the_ounce_pair(&[v_family.clone(), v_unit.clone(), v_other_family.clone(), v_other_unit.clone()])?;
            let u341 = rt::unpack(&w341, 4)?;
            v_family = u341[0].clone();
            v_unit = u341[1].clone();
            v_other_family = u341[2].clone();
            v_other_unit = u341[3].clone();
            if (!rt::eq(&v_other_family, &v_family) || rt::eq(&v_other_unit, &v_unit)) {
                continue 'l339;
            }
            return Ok(self::_rule_sentence(&[v_family.clone(), v_unit.clone(), v_other_unit.clone()])?);
        }
    }
    return Ok(V::None);
}
static SIG__how_to_convert: rt::Sig = rt::Sig { name: "_how_to_convert", params: &["clean", "mentions"], positional: 2, vararg: false, kwarg: false };

/// True when the measure is what the line asks about, rather than the object of a plan.
///
/// A measure is nearly always taken out of something - a pound of mince, a metre of fabric,
/// a cup of flour, ten minutes of stretching, three weeks off work - so the words after it are
/// how a person says what is measured. What does change the question is an asker after the
/// measure: "how many days in a week should I run" is a training plan, not a conversion of a
/// week into days, so it is left to the modules that read it.
pub fn _tail_is_about_the_measure(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_tail = a[0].clone();
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__ASKING_AFTER_MEASURE), "search", &[rt::lower(&v_tail)?], &[])?)));
}
static SIG__tail_is_about_the_measure: rt::Sig = rt::Sig { name: "_tail_is_about_the_measure", params: &["tail"], positional: 1, vararg: false, kwarg: false };

/// The number a fraction word is, or None when it is not a fraction this table knows.
pub fn _share_value(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_slash = V::Undef;
    if rt::contains(&rt::g(n::G__SHARE_VALUE), &v_word)? {
        return Ok(rt::index(&rt::g(n::G__SHARE_VALUE), &v_word)?);
    }
    v_slash = rt::b(B::re_fullmatch, &[rt::k(K + 159).clone(), v_word.clone()], &[])?;
    if (rt::truthy(&v_slash) && rt::truthy(&rt::b(B::int, &[rt::method(&v_slash, "group", &[V::Int(2)], &[])?], &[])?)) {
        return Ok(rt::div(&rt::b(B::int, &[rt::method(&v_slash, "group", &[V::Int(1)], &[])?], &[])?, &rt::b(B::int, &[rt::method(&v_slash, "group", &[V::Int(2)], &[])?], &[])?)?);
    }
    return Ok(V::None);
}
static SIG__share_value: rt::Sig = rt::Sig { name: "_share_value", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The name a cook would give this fraction, for the lines that write it in digits.
pub fn _share_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_known = V::Undef;
    let mut v_name = V::Undef;
    'l343: for x342 in rt::iter(&V::tuple(vec![rt::k(K + 160).clone(), rt::k(K + 161).clone(), rt::k(K + 162).clone(), V::tuple(vec![rt::div(&V::Int(1), &V::Int(3))?, rt::k(K + 163 /* a third */).clone()]), V::tuple(vec![rt::div(&V::Int(2), &V::Int(3))?, rt::k(K + 164 /* two thirds */).clone()]), rt::k(K + 165).clone(), V::tuple(vec![rt::div(&V::Int(1), &V::Int(6))?, rt::k(K + 166 /* a sixth */).clone()]), V::tuple(vec![rt::div(&V::Int(1), &V::Int(8))?, rt::k(K + 167 /* an eighth */).clone()]), rt::k(K + 168).clone()]))? {
        let w344 = x342;
        let u344 = rt::unpack(&w344, 2)?;
        v_known = u344[0].clone();
        v_name = u344[1].clone();
        if rt::lt(&rt::b(B::abs, &[rt::sub(&v_value, &v_known)?], &[])?, &V::Float(0.001))? {
            return Ok(v_name.clone());
        }
    }
    return Ok(V::None);
}
static SIG__share_name: rt::Sig = rt::Sig { name: "_share_name", params: &["value"], positional: 1, vararg: false, kwarg: false };

/// The spoons a fraction of a unit is: whole ones, then the teaspoons left over.
pub fn _share_spoons(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_per = a[1].clone();
    let mut v_spoons = V::Undef;
    let mut v_whole = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_said = V::Undef;
    v_spoons = rt::mul(&v_value, &v_per)?;
    v_whole = rt::b(B::int, &[v_spoons.clone()], &[])?;
    v_rest = rt::b(B::round, &[rt::mul(&rt::sub(&v_spoons, &v_whole)?, &V::Int(3))?], &[])?;
    if rt::ge(&v_rest, &V::Int(3))? {
        let p345_0 = rt::add(&v_whole, &V::Int(1))?;
        let p345_1 = V::Int(0);
        v_whole = p345_0;
        v_rest = p345_1;
    }
    if !rt::truthy(&v_whole) {
        return Ok(if rt::eq(&v_rest, &V::Int(1)) { rt::k(K + 169 /* a teaspoon */).clone() } else { { let mut s346 = String::new(); rt::push_str(&mut s346, &v_rest); s346.push_str(" teaspoons"); V::from(s346) } });
    }
    v_said = if rt::eq(&v_whole, &V::Int(1)) { { let mut s347 = String::new(); rt::push_str(&mut s347, &v_whole); s347.push_str(" tablespoon"); V::from(s347) } } else { { let mut s348 = String::new(); rt::push_str(&mut s348, &v_whole); s348.push_str(" tablespoons"); V::from(s348) } };
    if !rt::truthy(&v_rest) {
        return Ok(v_said.clone());
    }
    return Ok(rt::add(&v_said, &if rt::eq(&v_rest, &V::Int(1)) { rt::k(K + 170 /*  and a teaspoon */).clone() } else { { let mut s349 = String::new(); s349.push_str(" and "); rt::push_str(&mut s349, &v_rest); s349.push_str(" teaspoons"); V::from(s349) } })?);
}
static SIG__share_spoons: rt::Sig = rt::Sig { name: "_share_spoons", params: &["value", "per"], positional: 2, vararg: false, kwarg: false };

/// A fraction of a cup, a tablespoon or a teaspoon, answered in the smaller units.
pub fn _share_of_a_measure(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_tail = a[1].clone();
    let mut v_match = V::Undef;
    let mut v_word = V::Undef;
    let mut v_value = V::Undef;
    let mut v_said = V::Undef;
    let mut v_before = V::Undef;
    let mut v_outer_word = V::Undef;
    let mut v_outer = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_millilitres = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_advice = V::Undef;
    if (!rt::truthy(&rt::method(&rt::g(n::G__SHARE_ASK), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__NOT_ABOUT_A_MEASURE), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_match = rt::method(&rt::g(n::G__SHARE), "search", &[v_clean.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_word = rt::method(rt::k(K + 70 /*   */), "join", &[rt::split(&rt::method(&v_match, "group", &[rt::k(K + 171 /* word */).clone()], &[])?)?], &[])?;
    v_value = self::_share_value(&[v_word.clone()])?;
    if !rt::truthy(&v_value) {
        return Ok(V::None);
    }
    v_said = { let o350 = self::_share_name(&[v_value.clone()])?; if rt::truthy(&o350) { o350 } else { v_word.clone() } };
    v_before = if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 172 /* \\bof\\s*$ */).clone(), rt::slice(&v_clean, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?], &[])?) { rt::method(&rt::g(n::G__SHARE_FRACTION), "findall", &[rt::slice(&v_clean, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?], &[])? } else { V::list(vec![]) };
    if rt::truthy(&v_before) {
        v_outer_word = rt::method(rt::k(K + 70 /*   */), "join", &[rt::split(&rt::index(&v_before, &V::Int(-1))?)?], &[])?;
        v_outer = self::_share_value(&[v_outer_word.clone()])?;
        if rt::truthy(&v_outer) {
            let mut y351 = v_value.clone();
            let z351 = v_outer.clone();
            y351 = rt::mul(&y351, &z351)?;
            v_value = y351;
            v_said = { let mut s352 = String::new(); rt::push_str(&mut s352, &{ let o353 = self::_share_name(&[v_outer.clone()])?; if rt::truthy(&o353) { o353 } else { v_outer_word.clone() } }); s352.push_str(" of "); rt::push_str(&mut s352, &v_said); V::from(s352) };
        }
    }
    v_unit = rt::method(&v_match, "group", &[rt::k(K + 153 /* unit */).clone()], &[])?;
    v_rest = rt::add(&rt::add(&rt::slice(&v_clean, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?, rt::k(K + 70 /*   */))?, &rt::slice(&v_clean, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?)?;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 173 /* \\b(?:cups?|tablespoons?|tbsp|teaspoons?|tsp)\\b */).clone(), v_rest.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&v_unit, "startswith", &[rt::k(K + 174).clone()], &[])?) {
        v_millilitres = rt::b(B::round, &[rt::mul(&v_value, &V::Int(240))?], &[])?;
        v_lead = if rt::eq_str(&v_said, "half") { rt::k(K + 175 /* Half a cup */).clone() } else { { let mut s354 = String::new(); rt::push_str(&mut s354, &rt::method(&rt::index(&v_said, &V::Int(0))?, "upper", &[], &[])?); rt::push_str(&mut s354, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?); s354.push_str(" of a cup"); V::from(s354) } };
        v_advice = if rt::truthy(&v_tail) { rt::k(K + 176 /* : spoons are the easy way to cut a cup down. */).clone() } else { rt::k(K + 21 /* . */).clone() };
        return Ok({ let mut s355 = String::new(); rt::push_str(&mut s355, &v_lead); s355.push_str(" is "); rt::push_str(&mut s355, &self::_share_spoons(&[v_value.clone(), V::Int(16)])?); s355.push_str(", about "); rt::push_str(&mut s355, &v_millilitres); s355.push_str(" ml"); rt::push_str(&mut s355, &v_advice); V::from(s355) });
    }
    v_said = { let mut s356 = String::new(); rt::push_str(&mut s356, &rt::method(&rt::index(&v_said, &V::Int(0))?, "upper", &[], &[])?); rt::push_str(&mut s356, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?); V::from(s356) };
    if rt::truthy(&rt::method(&v_unit, "startswith", &[rt::k(K + 177).clone()], &[])?) {
        v_millilitres = rt::b(B::round, &[rt::mul(&v_value, &V::Int(15))?], &[])?;
        return Ok({ let mut s357 = String::new(); rt::push_str(&mut s357, &v_said); s357.push_str(" of a tablespoon is "); rt::push_str(&mut s357, &self::_tsp_phrase(&[rt::mul(&v_value, &V::Int(3))?])?); s357.push_str(", about "); rt::push_str(&mut s357, &v_millilitres); s357.push_str(" ml."); V::from(s357) });
    }
    v_millilitres = rt::b(B::round, &[rt::mul(&v_value, &V::Int(5))?], &[])?;
    return Ok({ let mut s358 = String::new(); rt::push_str(&mut s358, &v_said); s358.push_str(" of a teaspoon is about "); rt::push_str(&mut s358, &v_millilitres); s358.push_str(" ml."); V::from(s358) });
}
static SIG__share_of_a_measure: rt::Sig = rt::Sig { name: "_share_of_a_measure", params: &["clean", "tail"], positional: 2, vararg: false, kwarg: false };

/// A count of teaspoons, rounded the way a cook says it.
pub fn _tsp_phrase(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_count = a[0].clone();
    let mut v_whole = V::Undef;
    if rt::lt(&rt::b(B::abs, &[rt::sub(&v_count, &rt::b(B::round, &[v_count.clone()], &[])?)?], &[])?, &V::Float(0.05))? {
        v_whole = rt::b(B::round, &[v_count.clone()], &[])?;
        return Ok(if !rt::eq(&v_whole, &V::Int(1)) { { let mut s359 = String::new(); rt::push_str(&mut s359, &v_whole); s359.push_str(" teaspoons"); V::from(s359) } } else { rt::k(K + 169 /* a teaspoon */).clone() });
    }
    return Ok({ let mut s360 = String::new(); s360.push_str("about "); rt::push_str(&mut s360, &rt::b(B::round, &[v_count.clone(), V::Int(1)], &[])?); s360.push_str(" teaspoons"); V::from(s360) });
}
static SIG__tsp_phrase: rt::Sig = rt::Sig { name: "_tsp_phrase", params: &["count"], positional: 1, vararg: false, kwarg: false };

/// What a fraction word is worth: "a quarter" 0.25, "three quarters" 0.75, ".75" 0.75.
pub fn _a_fraction_value(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_slash = V::Undef;
    let mut v_value = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_numeral = V::Undef;
    let mut v_denominator = V::Undef;
    v_word = rt::lower(&rt::method(rt::k(K + 70 /*   */), "join", &[rt::split(&rt::method(&rt::str(&v_word), "replace", &[rt::k(K + 178 /* - */).clone(), rt::k(K + 70 /*   */).clone()], &[])?)?], &[])?)?;
    v_slash = rt::b(B::re_fullmatch, &[rt::k(K + 179).clone(), rt::method(&v_word, "replace", &[rt::k(K + 70 /*   */).clone(), rt::k(K + 24 /*  */).clone()], &[])?], &[])?;
    if (rt::truthy(&v_slash) && rt::truthy(&rt::b(B::int, &[rt::method(&v_slash, "group", &[V::Int(2)], &[])?], &[])?)) {
        v_value = rt::div(&rt::b(B::int, &[rt::method(&v_slash, "group", &[V::Int(1)], &[])?], &[])?, &rt::b(B::int, &[rt::method(&v_slash, "group", &[V::Int(2)], &[])?], &[])?)?;
        return Ok(if rt::lt(&v_value, &V::Int(1))? { v_value.clone() } else { V::None });
    }
    if rt::truthy(&rt::b(B::re_fullmatch, &[rt::k(K + 180 /* \\d*\\.\\d+ */).clone(), v_word.clone()], &[])?) {
        v_value = rt::b(B::float, &[v_word.clone()], &[])?;
        return Ok(if rt::lt(&v_value, &V::Int(1))? { v_value.clone() } else { V::None });
    }
    v_parts = rt::split(&v_word)?;
    if rt::eq(&v_parts, &V::list(vec![rt::k(K + 61 /* half */).clone()])) {
        return Ok(V::Float(0.5));
    }
    if rt::eq(&V::int(rt::len(&v_parts)?), &V::Int(2)) {
        v_numeral = rt::get(&rt::g(n::G__NUMERAL), &rt::index(&v_parts, &V::Int(0))?)?;
        if (rt::is_none(&v_numeral) && rt::truthy(&rt::method(&rt::index(&v_parts, &V::Int(0))?, "isdigit", &[], &[])?)) {
            v_numeral = rt::b(B::int, &[rt::index(&v_parts, &V::Int(0))?], &[])?;
        }
        v_denominator = rt::get(&rt::g(n::G__DENOMINATOR), &rt::index(&v_parts, &V::Int(1))?)?;
        if (rt::truthy(&v_numeral) && rt::truthy(&v_denominator)) {
            v_value = rt::div(&v_numeral, &v_denominator)?;
            return Ok(if rt::lt(&v_value, &V::Int(1))? { v_value.clone() } else { V::None });
        }
    }
    return Ok(V::None);
}
static SIG__a_fraction_value: rt::Sig = rt::Sig { name: "_a_fraction_value", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The name a person gives a fraction: 1/3 is "a third", 3/4 "three quarters".
pub fn _a_fraction_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_name = V::Undef;
    let mut v_numerator = V::Undef;
    let mut v_denominator = V::Undef;
    let mut v_said = V::Undef;
    v_name = self::_share_name(&[v_value.clone()])?;
    if rt::truthy(&v_name) {
        return Ok(v_name.clone());
    }
    'l362: for x361 in rt::iter(rt::k(K + 181))? {
        let w363 = x361;
        let u363 = rt::unpack(&w363, 3)?;
        v_numerator = u363[0].clone();
        v_denominator = u363[1].clone();
        v_said = u363[2].clone();
        if rt::lt(&rt::b(B::abs, &[rt::sub(&v_value, &rt::div(&v_numerator, &v_denominator)?)?], &[])?, &V::Float(0.001))? {
            return Ok(v_said.clone());
        }
    }
    return Ok(V::None);
}
static SIG__a_fraction_name: rt::Sig = rt::Sig { name: "_a_fraction_name", params: &["value"], positional: 1, vararg: false, kwarg: false };

/// 15 minutes, one minute, 7 and a half minutes.
pub fn _a_span_amount(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_amount = a[0].clone();
    let mut v_name = a[1].clone();
    let mut v_whole = V::Undef;
    if rt::lt(&rt::b(B::abs, &[rt::sub(&v_amount, &rt::b(B::round, &[v_amount.clone()], &[])?)?], &[])?, &V::Float(0.0001))? {
        v_whole = rt::b(B::int, &[rt::b(B::round, &[v_amount.clone()], &[])?], &[])?;
        return Ok(if !rt::eq(&v_whole, &V::Int(1)) { { let mut s364 = String::new(); rt::push_format(&mut s364, &v_whole, &{ let mut s365 = String::new(); s365.push_str(","); V::from(s365) })?; s364.push_str(" "); rt::push_str(&mut s364, &v_name); V::from(s364) } } else { { let mut s366 = String::new(); s366.push_str("one "); rt::push_str(&mut s366, &rt::slice(&v_name, &V::None, &V::Int(-1), &V::None)?); V::from(s366) } });
    }
    if rt::lt(&rt::b(B::abs, &[rt::sub(&rt::rem(&v_amount, &V::Int(1))?, &V::Float(0.5))?], &[])?, &V::Float(0.0001))? {
        return Ok({ let mut s367 = String::new(); rt::push_str(&mut s367, &rt::b(B::int, &[v_amount.clone()], &[])?); s367.push_str(" and a half "); rt::push_str(&mut s367, &v_name); V::from(s367) });
    }
    return Ok({ let mut s368 = String::new(); rt::push_format(&mut s368, &v_amount, &{ let mut s369 = String::new(); s369.push_str("g"); V::from(s369) })?; s368.push_str(" "); rt::push_str(&mut s368, &v_name); V::from(s368) });
}
static SIG__a_span_amount: rt::Sig = rt::Sig { name: "_a_span_amount", params: &["amount", "name"], positional: 2, vararg: false, kwarg: false };

/// Two, three, four: the way a span of time is said out loud.
pub fn _a_number_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_number = a[0].clone();
    let mut v_words = V::Undef;
    v_words = { let mut d370 = rt::Dict::default();
rt::dict_put(&mut d370, V::Int(1), rt::k(K + 151 /* one */).clone())?;
rt::dict_put(&mut d370, V::Int(2), rt::k(K + 182 /* two */).clone())?;
rt::dict_put(&mut d370, V::Int(3), rt::k(K + 183 /* three */).clone())?;
rt::dict_put(&mut d370, V::Int(4), rt::k(K + 184 /* four */).clone())?;
rt::dict_put(&mut d370, V::Int(5), rt::k(K + 185 /* five */).clone())?;
rt::dict_put(&mut d370, V::Int(6), rt::k(K + 186 /* six */).clone())?;
rt::dict_put(&mut d370, V::Int(7), rt::k(K + 187 /* seven */).clone())?;
rt::dict_put(&mut d370, V::Int(8), rt::k(K + 188 /* eight */).clone())?;
rt::dict_put(&mut d370, V::Int(9), rt::k(K + 189 /* nine */).clone())?;
rt::dict_put(&mut d370, V::Int(10), rt::k(K + 190 /* ten */).clone())?;
rt::dict_put(&mut d370, V::Int(11), rt::k(K + 191 /* eleven */).clone())?;
rt::dict_put(&mut d370, V::Int(12), rt::k(K + 192 /* twelve */).clone())?;
V::dict(d370) };
    return Ok(rt::method(&v_words, "get", &[rt::b(B::int, &[v_number.clone()], &[])?, { let mut s371 = String::new(); rt::push_str(&mut s371, &rt::b(B::int, &[v_number.clone()], &[])?); V::from(s371) }], &[])?);
}
static SIG__a_number_word: rt::Sig = rt::Sig { name: "_a_number_word", params: &["number"], positional: 1, vararg: false, kwarg: false };

/// A quarter of an hour, half an hour, an hour and a half, two and a half hours.
pub fn _a_share_of_a_unit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_unit = a[1].clone();
    let mut v_article = V::Undef;
    let mut v_plural = V::Undef;
    let mut v_whole = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_rest_name = V::Undef;
    let mut v_name = V::Undef;
    v_article = rt::index(&rt::g(n::G__TIME_ARTICLE), &v_unit)?;
    v_plural = rt::add(&rt::index(&rt::split(&v_article)?, &V::Int(-1))?, rt::k(K + 2 /* s */))?;
    if rt::lt(&rt::b(B::abs, &[rt::sub(&v_value, &V::Float(0.5))?], &[])?, &V::Float(0.0001))? {
        return Ok({ let mut s372 = String::new(); s372.push_str("Half "); rt::push_str(&mut s372, &v_article); V::from(s372) });
    }
    if rt::gt(&v_value, &rt::sub(&V::Int(1), &V::Float(0.0001))?)? {
        v_whole = rt::b(B::int, &[v_value.clone()], &[])?;
        v_rest = rt::b(B::round, &[rt::sub(&v_value, &v_whole)?, V::Int(4)], &[])?;
        if rt::lt(&rt::b(B::abs, &[v_rest.clone()], &[])?, &V::Float(0.0001))? {
            if rt::eq(&v_whole, &V::Int(1)) {
                return Ok(rt::add(&rt::method(&rt::index(&v_article, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_article, &V::Int(1), &V::None, &V::None)?)?);
            }
            return Ok({ let mut s373 = String::new(); rt::push_str(&mut s373, &self::_a_number_word(&[v_whole.clone()])?); s373.push_str(" "); rt::push_str(&mut s373, &v_plural); V::from(s373) });
        }
        if rt::lt(&rt::b(B::abs, &[rt::sub(&v_rest, &V::Float(0.5))?], &[])?, &V::Float(0.0001))? {
            if rt::eq(&v_whole, &V::Int(1)) {
                return Ok({ let mut s374 = String::new(); rt::push_str(&mut s374, &rt::method(&rt::index(&v_article, &V::Int(0))?, "upper", &[], &[])?); rt::push_str(&mut s374, &rt::slice(&v_article, &V::Int(1), &V::None, &V::None)?); s374.push_str(" and a half"); V::from(s374) });
            }
            return Ok({ let mut s375 = String::new(); rt::push_str(&mut s375, &self::_a_number_word(&[v_whole.clone()])?); s375.push_str(" and a half "); rt::push_str(&mut s375, &v_plural); V::from(s375) });
        }
        if rt::eq(&v_whole, &V::Int(1)) {
            v_rest_name = { let o378 = self::_a_fraction_name(&[v_rest.clone()])?; if rt::truthy(&o378) { o378 } else { { let mut s376 = String::new(); rt::push_format(&mut s376, &v_rest, &{ let mut s377 = String::new(); s377.push_str("g"); V::from(s377) })?; V::from(s376) } } };
            return Ok({ let mut s379 = String::new(); rt::push_str(&mut s379, &rt::method(&rt::index(&v_article, &V::Int(0))?, "upper", &[], &[])?); rt::push_str(&mut s379, &rt::slice(&v_article, &V::Int(1), &V::None, &V::None)?); s379.push_str(" and "); rt::push_str(&mut s379, &v_rest_name); V::from(s379) });
        }
        return Ok({ let mut s380 = String::new(); rt::push_str(&mut s380, &self::_a_number_word(&[v_whole.clone()])?); s380.push_str(" "); rt::push_str(&mut s380, &v_plural); s380.push_str(" and "); rt::push_str(&mut s380, &rt::lower(&self::_a_share_of_a_unit(&[v_rest.clone(), v_unit.clone()])?)?); V::from(s380) });
    }
    v_name = { let o383 = self::_a_fraction_name(&[v_value.clone()])?; if rt::truthy(&o383) { o383 } else { { let mut s381 = String::new(); rt::push_format(&mut s381, &v_value, &{ let mut s382 = String::new(); s382.push_str("g"); V::from(s382) })?; V::from(s381) } } };
    if rt::truthy(&rt::method(&v_name, "startswith", &[rt::k(K + 140 /* a  */).clone()], &[])?) {
        return Ok({ let mut s384 = String::new(); s384.push_str("A "); rt::push_str(&mut s384, &rt::slice(&v_name, &V::Int(2), &V::None, &V::None)?); s384.push_str(" of "); rt::push_str(&mut s384, &v_article); V::from(s384) });
    }
    if rt::truthy(&rt::method(&v_name, "startswith", &[rt::k(K + 193 /* an  */).clone()], &[])?) {
        return Ok({ let mut s385 = String::new(); s385.push_str("An "); rt::push_str(&mut s385, &rt::slice(&v_name, &V::Int(3), &V::None, &V::None)?); s385.push_str(" of "); rt::push_str(&mut s385, &v_article); V::from(s385) });
    }
    return Ok({ let mut s386 = String::new(); rt::push_str(&mut s386, &rt::method(&rt::index(&v_name, &V::Int(0))?, "upper", &[], &[])?); rt::push_str(&mut s386, &rt::slice(&v_name, &V::Int(1), &V::None, &V::None)?); s386.push_str(" of "); rt::push_str(&mut s386, &v_article); V::from(s386) });
}
static SIG__a_share_of_a_unit: rt::Sig = rt::Sig { name: "_a_share_of_a_unit", params: &["value", "unit"], positional: 2, vararg: false, kwarg: false };

/// The fraction one span is of another: 20 minutes is a third of an hour.
pub fn _a_fraction_of_a_time_unit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_pattern = V::Undef;
    let mut v_match = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_small = V::Undef;
    let mut v_amount = V::Undef;
    let mut v_count = V::Undef;
    let mut v_per_small = V::Undef;
    let mut v_plural = V::Undef;
    let mut v_said = V::Undef;
    let mut v_name = V::Undef;
    let mut v_percent = V::Undef;
    'l388: for x387 in rt::iter(&V::tuple(vec![rt::g(n::G__A_FRACTION_OF), rt::g(n::G__A_FRACTION_AS)]))? {
        v_pattern = x387;
        v_match = rt::method(&v_pattern, "search", &[v_clean.clone()], &[])?;
        if !rt::truthy(&v_match) {
            continue 'l388;
        }
        v_unit = rt::method(&v_match, "group", &[rt::k(K + 153 /* unit */).clone()], &[])?;
        v_small = rt::get(&rt::g(n::G__TIME_UNIT), &rt::method(&v_match, "group", &[rt::k(K + 194 /* small */).clone()], &[])?)?;
        v_amount = rt::method(&v_match, "group", &[rt::k(K + 195 /* amount */).clone()], &[])?;
        v_count = rt::get(&rt::g(n::G__NUMERAL), &v_amount)?;
        if (rt::is_none(&v_count) && rt::truthy(&rt::b(B::re_fullmatch, &[rt::k(K + 155 /* \\d+(?:\\.\\d+)? */).clone(), v_amount.clone()], &[])?)) {
            v_count = rt::b(B::float, &[v_amount.clone()], &[])?;
        }
        v_per_small = rt::get(&rt::method(&{ let mut d389 = rt::Dict::default();
rt::dict_put(&mut d389, rt::k(K + 196 /* hour */).clone(), { let mut d390 = rt::Dict::default();
rt::dict_put(&mut d390, rt::k(K + 197 /* minute */).clone(), V::Int(60))?;
V::dict(d390) })?;
rt::dict_put(&mut d389, rt::k(K + 198 /* day */).clone(), { let mut d391 = rt::Dict::default();
rt::dict_put(&mut d391, rt::k(K + 196 /* hour */).clone(), V::Int(24))?;
V::dict(d391) })?;
rt::dict_put(&mut d389, rt::k(K + 199 /* week */).clone(), { let mut d392 = rt::Dict::default();
rt::dict_put(&mut d392, rt::k(K + 198 /* day */).clone(), V::Int(7))?;
V::dict(d392) })?;
rt::dict_put(&mut d389, rt::k(K + 197 /* minute */).clone(), { let mut d393 = rt::Dict::default();
rt::dict_put(&mut d393, rt::k(K + 200 /* second */).clone(), V::Int(60))?;
V::dict(d393) })?;
V::dict(d389) }, "get", &[v_unit.clone(), V::dict(rt::Dict::default())], &[])?, &v_small)?;
        if (!rt::truthy(&v_count) || !rt::truthy(&v_per_small)) {
            continue 'l388;
        }
        v_plural = rt::index(&{ let mut d395 = rt::Dict::default();
rt::dict_put(&mut d395, rt::k(K + 197 /* minute */).clone(), rt::k(K + 201 /* minutes */).clone())?;
rt::dict_put(&mut d395, rt::k(K + 196 /* hour */).clone(), rt::k(K + 202 /* hours */).clone())?;
rt::dict_put(&mut d395, rt::k(K + 200 /* second */).clone(), rt::k(K + 203 /* seconds */).clone())?;
rt::dict_put(&mut d395, rt::k(K + 198 /* day */).clone(), rt::k(K + 204 /* days */).clone())?;
V::dict(d395) }, &v_small)?;
        v_said = self::_a_span_amount(&[v_count.clone(), v_plural.clone()])?;
        v_name = self::_a_fraction_name(&[rt::div(&v_count, &v_per_small)?])?;
        if !rt::truthy(&v_name) {
            v_percent = rt::b(B::round, &[rt::div(&rt::mul(&V::Int(100), &v_count)?, &v_per_small)?], &[])?;
            return Ok({ let mut s396 = String::new(); rt::push_str(&mut s396, &rt::method(&rt::index(&v_said, &V::Int(0))?, "upper", &[], &[])?); rt::push_str(&mut s396, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?); s396.push_str(" is about "); rt::push_str(&mut s396, &v_percent); s396.push_str("% of "); rt::push_str(&mut s396, &rt::index(&rt::g(n::G__TIME_ARTICLE), &v_unit)?); s396.push_str("."); V::from(s396) });
        }
        return Ok({ let mut s397 = String::new(); rt::push_str(&mut s397, &rt::method(&rt::index(&v_said, &V::Int(0))?, "upper", &[], &[])?); rt::push_str(&mut s397, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?); s397.push_str(" is "); rt::push_str(&mut s397, &v_name); s397.push_str(" of "); rt::push_str(&mut s397, &rt::index(&rt::g(n::G__TIME_ARTICLE), &v_unit)?); s397.push_str("."); V::from(s397) });
    }
    return Ok(V::None);
}
static SIG__a_fraction_of_a_time_unit: rt::Sig = rt::Sig { name: "_a_fraction_of_a_time_unit", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The span in the unit the line asked for, or in the next unit down.
pub fn _the_span_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_span_seconds = a[0].clone();
    let mut v_unit = a[1].clone();
    let mut v_clean = a[2].clone();
    let mut v_factor = V::Undef;
    let mut v_name = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_wanted = V::Undef;
    let w398 = rt::index(&rt::g(n::G__TIME_SMALLER), &v_unit)?;
    let u398 = rt::unpack(&w398, 2)?;
    v_factor = u398[0].clone();
    v_name = u398[1].clone();
    v_asked = rt::method(&rt::g(n::G__A_UNIT_ASKED), "search", &[v_clean.clone()], &[])?;
    if rt::truthy(&v_asked) {
        v_wanted = rt::get(&rt::g(n::G__TIME_UNIT), &rt::method(&v_asked, "group", &[V::Int(1)], &[])?)?;
        if (rt::truthy(&v_wanted) && rt::lt(&rt::index(&rt::g(n::G__TIME_SECONDS), &v_wanted)?, &rt::index(&rt::g(n::G__TIME_SECONDS), &v_unit)?)?) {
            return Ok(self::_a_span_amount(&[rt::div(&v_span_seconds, &rt::index(&rt::g(n::G__TIME_SECONDS), &v_wanted)?)?, rt::index(&rt::g(n::G__TIME_PLURAL), &v_wanted)?])?);
        }
    }
    return Ok(self::_a_span_amount(&[rt::div(&v_span_seconds, &rt::div(&rt::index(&rt::g(n::G__TIME_SECONDS), &v_unit)?, &v_factor)?)?, v_name.clone()])?);
}
static SIG__the_span_said: rt::Sig = rt::Sig { name: "_the_span_said", params: &["span_seconds", "unit", "clean"], positional: 3, vararg: false, kwarg: false };

/// The whole hours, the leftover as a share of one, and the unit, of a mixed span.
pub fn _a_mixed_parts(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_match = a[0].clone();
    let mut v_unit = V::Undef;
    let mut v_whole = V::Undef;
    let mut v_said_n = V::Undef;
    v_unit = rt::index(&rt::g(n::G__TIME_UNIT), &rt::method(&v_match, "group", &[rt::k(K + 153 /* unit */).clone()], &[])?)?;
    v_whole = rt::get(&rt::g(n::G__NUMERAL), &rt::method(&v_match, "group", &[rt::k(K + 205 /* whole */).clone()], &[])?)?;
    if rt::is_none(&v_whole) {
        v_whole = rt::b(B::float, &[rt::method(&v_match, "group", &[rt::k(K + 205 /* whole */).clone()], &[])?], &[])?;
    }
    if (!rt::contains(&rt::method(&v_match, "groupdict", &[], &[])?, rt::k(K + 206 /* rest */))? || rt::contains(rt::k(K + 207), &rt::strip(&rt::method(&v_match, "group", &[rt::k(K + 206 /* rest */).clone()], &[])?)?)?) {
        return Ok(V::tuple(vec![v_unit.clone(), v_whole.clone(), V::Float(0.5)]));
    }
    v_said_n = rt::get(&rt::g(n::G__NUMERAL), &rt::method(&v_match, "group", &[rt::k(K + 208 /* n */).clone()], &[])?)?;
    return Ok(V::tuple(vec![v_unit.clone(), v_whole.clone(), rt::div(&if !rt::is_none(&v_said_n) { v_said_n.clone() } else { rt::b(B::float, &[rt::method(&v_match, "group", &[rt::k(K + 208 /* n */).clone()], &[])?], &[])? }, &V::Int(60))?]));
}
static SIG__a_mixed_parts: rt::Sig = rt::Sig { name: "_a_mixed_parts", params: &["match"], positional: 1, vararg: false, kwarg: false };

/// The span of time the line asks for, in the smaller unit, or the fraction of the unit.
pub fn _a_span_of_time(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_asks = V::Undef;
    let mut v_target = V::Undef;
    let mut v_said = V::Undef;
    let mut v_share = V::Undef;
    let mut v_late = V::Undef;
    let mut v_value = V::Undef;
    let mut v_late_unit = V::Undef;
    let mut v_late_whole = V::Undef;
    let mut v_late_extra = V::Undef;
    let mut v_part = V::Undef;
    let mut v_mixed = V::Undef;
    let mut v_half_first = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_whole = V::Undef;
    let mut v_extra = V::Undef;
    let mut v_plural = V::Undef;
    let mut v_head = V::Undef;
    let mut v_match = V::Undef;
    if (!rt::isa(&v_clean, &[B::str]) || !rt::truthy(&v_clean) || rt::gt(&V::int(rt::len(&v_clean)?), &V::Int(200))?) {
        return Ok(V::None);
    }
    v_asks = rt::method(&rt::g(n::G__A_SPAN_ASK), "search", &[v_clean.clone()], &[])?;
    v_target = rt::method(&rt::g(n::G__A_TARGET_UNIT), "search", &[v_clean.clone()], &[])?;
    if (!rt::truthy(&v_asks) && !rt::truthy(&v_target) && !rt::truthy(&rt::method(&rt::g(n::G__A_FRACTION_ASK), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__A_FRACTION_AS), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 209 /* \\bfractions?\\b */).clone(), v_clean.clone()], &[])?) {
        v_said = self::_a_fraction_of_a_time_unit(&[v_clean.clone()])?;
        if rt::truthy(&v_said) {
            return Ok(v_said.clone());
        }
    }
    v_share = rt::method(&rt::g(n::G__A_FRACTION_OF_A_MIXED), "search", &[v_clean.clone()], &[])?;
    if rt::truthy(&v_share) {
        v_late = { let o399 = rt::method(&rt::g(n::G__A_MIXED_SPAN), "search", &[rt::method(&v_share, "group", &[rt::k(K + 210 /* span */).clone()], &[])?], &[])?; if rt::truthy(&o399) { o399 } else { rt::method(&rt::g(n::G__A_HALF_SPAN), "search", &[rt::method(&v_share, "group", &[rt::k(K + 210 /* span */).clone()], &[])?], &[])? } };
        v_value = self::_a_fraction_value(&[rt::method(&v_share, "group", &[rt::k(K + 171 /* word */).clone()], &[])?])?;
        if (rt::truthy(&v_late) && rt::truthy(&v_value)) {
            let w400 = self::_a_mixed_parts(&[v_late.clone()])?;
            let u400 = rt::unpack(&w400, 3)?;
            v_late_unit = u400[0].clone();
            v_late_whole = u400[1].clone();
            v_late_extra = u400[2].clone();
            v_part = rt::mul(&rt::add(&v_late_whole, &v_late_extra)?, &v_value)?;
            return Ok({ let mut s401 = String::new(); rt::push_str(&mut s401, &self::_a_share_of_a_unit(&[v_part.clone(), v_late_unit.clone()])?); s401.push_str(" is "); rt::push_str(&mut s401, &self::_the_span_said(&[rt::mul(&v_part, &rt::index(&rt::g(n::G__TIME_SECONDS), &v_late_unit)?)?, v_late_unit.clone(), v_clean.clone()])?); s401.push_str("."); V::from(s401) });
        }
    }
    v_mixed = rt::method(&rt::g(n::G__A_MIXED_SPAN), "search", &[v_clean.clone()], &[])?;
    v_half_first = if !rt::truthy(&v_mixed) { rt::method(&rt::g(n::G__A_HALF_SPAN), "search", &[v_clean.clone()], &[])? } else { V::None };
    if (rt::truthy(&v_mixed) || rt::truthy(&v_half_first)) {
        let w403 = self::_a_mixed_parts(&[{ let o402 = v_mixed.clone(); if rt::truthy(&o402) { o402 } else { v_half_first.clone() } }])?;
        let u403 = rt::unpack(&w403, 3)?;
        v_unit = u403[0].clone();
        v_whole = u403[1].clone();
        v_extra = u403[2].clone();
        if rt::lt(&rt::b(B::abs, &[rt::sub(&v_extra, &V::Float(0.5))?], &[])?, &V::Float(0.0001))? {
            v_said = self::_a_share_of_a_unit(&[rt::add(&v_whole, &V::Float(0.5))?, v_unit.clone()])?;
        } else {
            v_plural = rt::add(&rt::index(&rt::split(&rt::index(&rt::g(n::G__TIME_ARTICLE), &v_unit)?)?, &V::Int(-1))?, rt::k(K + 2 /* s */))?;
            v_head = if rt::eq(&v_whole, &V::Int(1)) { rt::add(&rt::method(&rt::index(&rt::index(&rt::g(n::G__TIME_ARTICLE), &v_unit)?, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&rt::index(&rt::g(n::G__TIME_ARTICLE), &v_unit)?, &V::Int(1), &V::None, &V::None)?)? } else { { let mut s404 = String::new(); rt::push_str(&mut s404, &self::_a_number_word(&[v_whole.clone()])?); s404.push_str(" "); rt::push_str(&mut s404, &v_plural); V::from(s404) } };
            v_said = { let mut s405 = String::new(); rt::push_str(&mut s405, &v_head); s405.push_str(" and "); rt::push_str(&mut s405, &self::_a_span_amount(&[rt::mul(&v_extra, &V::Int(60))?, rt::k(K + 201 /* minutes */).clone()])?); V::from(s405) };
        }
        v_said = rt::add(&rt::method(&rt::index(&v_said, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?;
        return Ok({ let mut s406 = String::new(); rt::push_str(&mut s406, &v_said); s406.push_str(" is "); rt::push_str(&mut s406, &self::_the_span_said(&[rt::mul(&rt::add(&v_whole, &v_extra)?, &rt::index(&rt::g(n::G__TIME_SECONDS), &v_unit)?)?, v_unit.clone(), v_clean.clone()])?); s406.push_str("."); V::from(s406) });
    }
    if rt::truthy(&v_target) {
        return Ok(V::None);
    }
    if !rt::truthy(&v_asks) {
        return Ok(V::None);
    }
    v_whole = rt::method(&rt::g(n::G__A_WHOLE_UNIT), "match", &[v_clean.clone()], &[])?;
    if rt::truthy(&v_whole) {
        v_unit = rt::index(&rt::g(n::G__TIME_UNIT), &rt::method(&v_whole, "group", &[rt::k(K + 153 /* unit */).clone()], &[])?)?;
        return Ok({ let mut s407 = String::new(); rt::push_str(&mut s407, &self::_a_share_of_a_unit(&[V::Int(1), v_unit.clone()])?); s407.push_str(" is "); rt::push_str(&mut s407, &self::_the_span_said(&[rt::index(&rt::g(n::G__TIME_SECONDS), &v_unit)?, v_unit.clone(), v_clean.clone()])?); s407.push_str("."); V::from(s407) });
    }
    v_match = rt::method(&rt::g(n::G__A_TIME_SHARE), "search", &[v_clean.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_unit = rt::index(&rt::g(n::G__TIME_UNIT), &rt::method(&v_match, "group", &[rt::k(K + 153 /* unit */).clone()], &[])?)?;
    v_value = self::_a_fraction_value(&[rt::method(&v_match, "group", &[rt::k(K + 171 /* word */).clone()], &[])?])?;
    if !rt::truthy(&v_value) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::b(B::re_match, &[rt::k(K + 211 /* \\s*and\\s+a\\s+half\\b */).clone(), rt::slice(&v_clean, &rt::method(&v_match, "end", &[], &[])?, &rt::add(&rt::method(&v_match, "end", &[], &[])?, &V::Int(14))?, &V::None)?], &[])?) {
        let z408 = V::Float(0.5);
        rt::iadd(&mut v_value, &z408)?;
    }
    return Ok({ let mut s409 = String::new(); rt::push_str(&mut s409, &self::_a_share_of_a_unit(&[v_value.clone(), v_unit.clone()])?); s409.push_str(" is "); rt::push_str(&mut s409, &self::_the_span_said(&[rt::mul(&v_value, &rt::index(&rt::g(n::G__TIME_SECONDS), &v_unit)?)?, v_unit.clone(), v_clean.clone()])?); s409.push_str("."); V::from(s409) });
}
static SIG__a_span_of_time: rt::Sig = rt::Sig { name: "_a_span_of_time", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// A fraction of the measure the last turn was about: "and half of that".
pub fn _share_carried(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_match = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    let mut v_share = V::Undef;
    let mut v_said = V::Undef;
    v_match = rt::method(&rt::g(n::G__SHARE_THAT), "search", &[v_clean.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_rest = rt::add(&rt::add(&rt::slice(&v_clean, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?, rt::k(K + 70 /*   */))?, &rt::slice(&v_clean, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?)?;
    v_rest = rt::method(&v_rest, "strip", &[rt::k(K + 212 /*  ?.!,andso */).clone()], &[])?;
    'l410: loop {
        if !rt::truthy(&rt::method(&rt::g(n::G__SHARE_LEAD), "match", &[v_rest.clone()], &[])?) { break 'l410; }
        v_rest = rt::method(&rt::method(&rt::g(n::G__SHARE_LEAD), "sub", &[rt::k(K + 24 /*  */).clone(), v_rest.clone()], &[])?, "strip", &[rt::k(K + 212 /*  ?.!,andso */).clone()], &[])?;
    }
    if rt::truthy(&v_rest) {
        return Ok(V::None);
    }
    'l415: for x411 in rt::iter(&rt::b(B::reversed, &[rt::slice(&rt::b(B::list, &[{ let o412 = rt::get(&{ let o414 = v_memory.clone(); if rt::truthy(&o414) { o414 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 213 /* turns */))?; if rt::truthy(&o412) { o412 } else { V::list(vec![]) } }], &[])?, &V::Int(-4), &V::None, &V::None)?], &[])?)? {
        v_turn = x411;
        v_line = rt::lower(&rt::strip(&rt::str(&{ let o416 = rt::get(&v_turn, rt::k(K + 214 /* user */))?; if rt::truthy(&o416) { o416 } else { rt::k(K + 24 /*  */).clone() } }))?)?;
        v_share = rt::method(&rt::g(n::G__SHARE), "search", &[v_line.clone()], &[])?;
        if !rt::truthy(&v_share) {
            if rt::truthy(&v_line) {
                return Ok(V::None);
            }
            continue 'l415;
        }
        v_said = rt::method(rt::k(K + 70 /*   */), "join", &[rt::split(&rt::method(&v_match, "group", &[rt::k(K + 171 /* word */).clone()], &[])?)?], &[])?;
        return Ok(self::_share_of_a_measure(&[rt::add(&rt::add(&rt::add(rt::k(K + 215 /* what is  */), &v_said)?, rt::k(K + 216 /*  of  */))?, &rt::slice(&v_line, &rt::method(&v_share, "start", &[], &[])?, &V::None, &V::None)?)?, V::Bool(false)])?);
    }
    return Ok(V::None);
}
static SIG__share_carried: rt::Sig = rt::Sig { name: "_share_carried", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// A converted measure as a sentence, or None when the line is not a conversion.
pub fn convert(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_reply = V::Undef;
    v_reply = self::_answer(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_reply) {
        return Ok(v_reply.clone());
    }
    if rt::truthy(&v_memory) {
        return Ok({ let o419 = self::_share_carried(&[v_clean.clone(), v_memory.clone()])?; if rt::truthy(&o419) { o419 } else { { let o418 = self::_carried_weight(&[v_clean.clone(), v_memory.clone()])?; if rt::truthy(&o418) { o418 } else { { let o417 = self::_carried_measure(&[v_clean.clone(), v_memory.clone()])?; if rt::truthy(&o417) { o417 } else { self::_carried_people(&[v_clean.clone(), v_memory.clone()])? } } } } } });
    }
    return Ok(V::None);
}
static SIG_convert: rt::Sig = rt::Sig { name: "convert", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// How many portions a counted number of pieces makes: "6 eggs", "12 sausages".
pub fn _count_in_a_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_best = V::Undef;
    let mut v_names = V::Undef;
    let mut v_amount = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_noun = V::Undef;
    let mut v_name = V::Undef;
    let mut v_found = V::Undef;
    let mut v__name = V::Undef;
    let mut v_count = V::Undef;
    let mut v_portions = V::Undef;
    let mut v_halves = V::Undef;
    let mut v_piece = V::Undef;
    let mut v_each = V::Undef;
    if !rt::truthy(&rt::method(&rt::g(n::G__PORTIONS_ASK), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    v_best = V::None;
    'l421: for x420 in rt::iter(&rt::g(n::G_PER_PERSON))? {
        let w422 = x420;
        let u422 = rt::unpack(&w422, 4)?;
        v_names = u422[0].clone();
        v_amount = u422[1].clone();
        v_kind = u422[2].clone();
        v_noun = u422[3].clone();
        if (!rt::eq_str(&v_kind, "each") || !rt::truthy(&v_amount)) {
            continue 'l421;
        }
        'l424: for x423 in rt::iter(&v_names)? {
            v_name = x423;
            v_found = rt::b(B::re_search, &[{ let mut s425 = String::new(); s425.push_str("\\b(\\d+)\\s+(?:[a-z]+\\s+)?"); rt::push_str(&mut s425, &rt::b(B::re_escape, &[v_name.clone()], &[])?); s425.push_str("(?![\\w])"); V::from(s425) }, v_clean.clone()], &[])?;
            if (rt::truthy(&v_found) && (rt::is_none(&v_best) || rt::gt(&V::int(rt::len(&v_name)?), &V::int(rt::len(&rt::index(&v_best, &V::Int(0))?)?))?)) {
                v_best = V::tuple(vec![v_name.clone(), rt::b(B::int, &[rt::method(&v_found, "group", &[V::Int(1)], &[])?], &[])?, v_amount.clone(), v_noun.clone()]);
            }
        }
    }
    if !rt::truthy(&v_best) {
        return Ok(V::None);
    }
    let w426 = v_best.clone();
    let u426 = rt::unpack(&w426, 4)?;
    v__name = u426[0].clone();
    v_count = u426[1].clone();
    v_amount = u426[2].clone();
    v_noun = u426[3].clone();
    if (rt::le(&v_count, &V::Int(0))? || rt::gt(&v_count, &V::Int(200))?) {
        return Ok(V::None);
    }
    v_portions = rt::div(&v_count, &v_amount)?;
    v_halves = rt::div(&rt::b(B::round, &[rt::mul(&v_portions, &V::Int(2))?], &[])?, &V::Int(2))?;
    v_piece = if (rt::truthy(&rt::method(&v_noun, "endswith", &[rt::k(K + 2 /* s */).clone()], &[])?) || rt::contains(&v_noun, rt::k(K + 70 /*   */))?) { v_noun.clone() } else { rt::add(&v_noun, rt::k(K + 2 /* s */))? };
    v_each = if rt::eq(&v_amount, &V::Int(1)) { rt::k(K + 151 /* one */).clone() } else { { let mut s427 = String::new(); rt::push_format(&mut s427, &v_amount, &{ let mut s428 = String::new(); s428.push_str("g"); V::from(s428) })?; V::from(s427) } };
    if rt::le(&v_halves, &V::Int(1))? {
        return Ok({ let mut s429 = String::new(); rt::push_str(&mut s429, &v_count); s429.push_str(" "); rt::push_str(&mut s429, &v_piece); s429.push_str(" is about one portion: "); rt::push_str(&mut s429, &v_each); s429.push_str(" a person is the usual allowance."); V::from(s429) });
    }
    return Ok({ let mut s430 = String::new(); rt::push_str(&mut s430, &v_count); s430.push_str(" "); rt::push_str(&mut s430, &v_piece); s430.push_str(" is about "); rt::push_format(&mut s430, &v_halves, &{ let mut s431 = String::new(); s431.push_str("g"); V::from(s431) })?; s430.push_str(" portions: "); rt::push_str(&mut s430, &v_each); s430.push_str(" a person is the usual allowance."); V::from(s430) });
}
static SIG__count_in_a_line: rt::Sig = rt::Sig { name: "_count_in_a_line", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// How many people a stated weight of a known food feeds.
pub fn _portions_in_a_weight(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_counted = V::Undef;
    let mut v_grams = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_best = V::Undef;
    let mut v_names = V::Undef;
    let mut v_amount = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_noun = V::Undef;
    let mut v_name = V::Undef;
    let mut v__name = V::Undef;
    let mut v_weight = V::Undef;
    let mut v_portions = V::Undef;
    let mut v_halves = V::Undef;
    let mut v_said = V::Undef;
    if (!rt::isa(&v_clean, &[B::str]) || !rt::truthy(&v_clean)) {
        return Ok(V::None);
    }
    v_match = rt::method(&rt::g(n::G__WEIGHT_SAID), "search", &[v_clean.clone()], &[])?;
    if !rt::truthy(&v_match) {
        v_counted = self::_count_in_a_line(&[v_clean.clone()])?;
        if rt::truthy(&v_counted) {
            return Ok(v_counted.clone());
        }
    }
    if rt::truthy(&v_match) {
        v_grams = rt::b(B::float, &[rt::method(&v_match, "group", &[V::Int(1)], &[])?], &[])?;
        v_unit = rt::lower(&rt::method(&v_match, "group", &[V::Int(2)], &[])?)?;
    } else {
        v_bare = rt::b(B::re_search, &[rt::k(K + 217).clone(), v_clean.clone()], &[])?;
        if !rt::truthy(&v_bare) {
            return Ok(V::None);
        }
        v_grams = if rt::truthy(&rt::method(&v_bare, "group", &[V::Int(1)], &[])?) { V::Float(0.5) } else { V::Float(1.0) };
        v_unit = rt::lower(&rt::method(&v_bare, "group", &[V::Int(2)], &[])?)?;
    }
    if rt::truthy(&rt::method(&v_unit, "startswith", &[rt::k(K + 218).clone()], &[])?) {
        let mut y432 = v_grams.clone();
        let z432 = V::Int(1000);
        y432 = rt::mul(&y432, &z432)?;
        v_grams = y432;
    }
    if (rt::lt(&v_grams, &V::Int(20))? || rt::gt(&v_grams, &V::Int(20000))?) {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::method(&rt::g(n::G__PORTIONS_ASK), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__PORTION_WORD), "search", &[v_clean.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__PEOPLE_WORD), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_best = V::None;
    'l434: for x433 in rt::iter(&rt::g(n::G_PER_PERSON))? {
        let w435 = x433;
        let u435 = rt::unpack(&w435, 4)?;
        v_names = u435[0].clone();
        v_amount = u435[1].clone();
        v_kind = u435[2].clone();
        v_noun = u435[3].clone();
        if (!rt::eq_str(&v_kind, "g") || !rt::truthy(&v_amount)) {
            continue 'l434;
        }
        'l437: for x436 in rt::iter(&v_names)? {
            v_name = x436;
            if rt::truthy(&rt::b(B::re_search, &[{ let mut s438 = String::new(); s438.push_str("(?<![\\w.])"); rt::push_str(&mut s438, &rt::b(B::re_escape, &[v_name.clone()], &[])?); s438.push_str("(?![\\w])"); V::from(s438) }, v_clean.clone()], &[])?) {
                if (rt::is_none(&v_best) || rt::gt(&V::int(rt::len(&v_name)?), &V::int(rt::len(&rt::index(&v_best, &V::Int(0))?)?))?) {
                    v_best = V::tuple(vec![v_name.clone(), v_amount.clone(), v_noun.clone()]);
                }
            }
        }
    }
    if !rt::truthy(&v_best) {
        return Ok(V::None);
    }
    let w439 = v_best.clone();
    let u439 = rt::unpack(&w439, 3)?;
    v__name = u439[0].clone();
    v_amount = u439[1].clone();
    v_noun = u439[2].clone();
    v_weight = if (rt::truthy(&rt::method(&v_unit, "startswith", &[rt::k(K + 218).clone()], &[])?) && rt::ge(&v_grams, &V::Int(1000))?) { { let mut s440 = String::new(); rt::push_format(&mut s440, &rt::div(&v_grams, &V::Int(1000))?, &{ let mut s441 = String::new(); s441.push_str("g"); V::from(s441) })?; s440.push_str(" kg"); V::from(s440) } } else { { let mut s442 = String::new(); rt::push_format(&mut s442, &v_grams, &{ let mut s443 = String::new(); s443.push_str("g"); V::from(s443) })?; s442.push_str(" g"); V::from(s442) } };
    v_portions = rt::div(&v_grams, &v_amount)?;
    if rt::lt(&v_portions, &V::Float(0.75))? {
        return Ok({ let mut s444 = String::new(); rt::push_str(&mut s444, &v_weight); s444.push_str(" of "); rt::push_str(&mut s444, &v_noun); s444.push_str(" is not a full portion on its own: allow about "); rt::push_format(&mut s444, &v_amount, &{ let mut s445 = String::new(); s445.push_str("g"); V::from(s445) })?; s444.push_str(" g a person."); V::from(s444) });
    }
    v_halves = rt::div(&rt::b(B::round, &[rt::mul(&v_portions, &V::Int(2))?], &[])?, &V::Int(2))?;
    v_said = rt::method(&{ let mut s446 = String::new(); rt::push_format(&mut s446, &v_halves, &{ let mut s447 = String::new(); s447.push_str("g"); V::from(s447) })?; V::from(s446) }, "replace", &[rt::k(K + 219 /* .5 */).clone(), rt::k(K + 220 /*  and a half */).clone()], &[])?;
    if rt::le(&v_halves, &V::Int(1))? {
        return Ok({ let mut s448 = String::new(); rt::push_str(&mut s448, &v_weight); s448.push_str(" of "); rt::push_str(&mut s448, &v_noun); s448.push_str(" is about one portion: the usual allowance is "); rt::push_format(&mut s448, &v_amount, &{ let mut s449 = String::new(); s449.push_str("g"); V::from(s449) })?; s448.push_str(" g a person."); V::from(s448) });
    }
    return Ok({ let mut s450 = String::new(); rt::push_str(&mut s450, &v_weight); s450.push_str(" of "); rt::push_str(&mut s450, &v_noun); s450.push_str(" is about "); rt::push_str(&mut s450, &v_said); s450.push_str(" portions: the usual allowance is "); rt::push_format(&mut s450, &v_amount, &{ let mut s451 = String::new(); s451.push_str("g"); V::from(s451) })?; s450.push_str(" g a person, so it feeds "); rt::push_str(&mut s450, &v_said); s450.push_str("."); V::from(s450) });
}
static SIG__portions_in_a_weight: rt::Sig = rt::Sig { name: "_portions_in_a_weight", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The number of people as words, as far as the table's own words go.
pub fn _a_table_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_count = a[0].clone();
    return Ok({ let o453 = rt::get(&rt::g(n::G__SAID_PEOPLE), &v_count)?; if rt::truthy(&o453) { o453 } else { { let o452 = rt::get(&rt::g(n::G__PEOPLE_WORD_TO_TWENTY), &v_count)?; if rt::truthy(&o452) { o452 } else { rt::str(&v_count) } } } });
}
static SIG__a_table_word: rt::Sig = rt::Sig { name: "_a_table_word", params: &["count"], positional: 1, vararg: false, kwarg: false };

/// How many whole birds a table needs, or whether the number in the line covers it.
///
/// "how many chickens for 20 people" was a punt and "do i need two chickens for 8" was a hedge.
/// Both are one sum with the bird's own weight in it, so they are answered by the same row that
/// says what one feeds.
pub fn _birds_for_a_table(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_wanted = V::Undef;
    let mut v_word = V::Undef;
    let mut v_name = V::Undef;
    let mut v_names = V::Undef;
    let mut v_size = V::Undef;
    let mut v_feeds = V::Undef;
    let mut v_stretch = V::Undef;
    let mut v_more = V::Undef;
    let mut v_grams_each = V::Undef;
    let mut v_allowance = V::Undef;
    let mut v_keeps = V::Undef;
    let mut v_meat = V::Undef;
    let mut v_one = V::Undef;
    let mut v_said = V::Undef;
    let mut v_needs = V::Undef;
    let mut v_kilos = V::Undef;
    let mut v_have = V::Undef;
    let mut v_feeds_had = V::Undef;
    let mut v_many = V::Undef;
    let mut v_had = V::Undef;
    if (!rt::isa(&v_clean, &[B::str]) || !rt::truthy(&v_clean) || rt::gt(&V::int(rt::len(&v_clean)?), &V::Int(200))?) {
        return Ok(V::None);
    }
    v_found = rt::method(&rt::g(n::G__COUNT_OF_BIRDS), "search", &[v_clean.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__NOT_A_TABLE_QUESTION), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__KEEPING_HENS), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_wanted = self::_people_asked(&[v_clean.clone()])?;
    if rt::is_none(&v_wanted) {
        return Ok(V::None);
    }
    let p454_0 = rt::method(&v_found, "group", &[V::Int(1)], &[])?;
    let p454_1 = rt::method(&v_found, "group", &[V::Int(2)], &[])?;
    v_word = p454_0;
    v_name = p454_1;
    let mut else456 = true;
    'l456: for x455 in rt::iter(&rt::g(n::G_WHOLE_THING_SERVES))? {
        let w457 = x455;
        let u457 = rt::unpack(&w457, 8)?;
        v_names = u457[0].clone();
        v_size = u457[1].clone();
        v_feeds = u457[2].clone();
        v_stretch = u457[3].clone();
        v_more = u457[4].clone();
        v_grams_each = u457[5].clone();
        v_allowance = u457[6].clone();
        v_keeps = u457[7].clone();
        if rt::contains(&v_names, &v_name)? {
            else456 = false;
            break 'l456;
        }
    }
    if else456 {
        return Ok(V::None);
    }
    v_meat = rt::index(&rt::bound(&v_names, "names")?, &V::Int(0))?;
    v_one = rt::mul(&rt::bound(&v_grams_each, "grams_each")?, &rt::bound(&v_feeds, "feeds")?)?;
    v_said = self::_a_table_word(&[v_wanted.clone()])?;
    v_needs = rt::neg(&rt::floor_div(&rt::mul(&rt::neg(&v_wanted)?, &rt::bound(&v_grams_each, "grams_each")?)?, &v_one)?)?;
    if rt::eq_str(&v_word, "how many") {
        v_kilos = rt::div(&rt::mul(&v_wanted, &rt::bound(&v_grams_each, "grams_each")?)?, &V::Float(1000.0))?;
        if rt::eq(&v_needs, &V::Int(1)) {
            return Ok({ let mut s458 = String::new(); s458.push_str("For "); rt::push_str(&mut s458, &v_said); s458.push_str(" people you want about "); rt::push_format(&mut s458, &v_kilos, &{ let mut s459 = String::new(); s459.push_str("g"); V::from(s459) })?; s458.push_str("kg of "); rt::push_str(&mut s458, &v_meat); s458.push_str(" on the bone, and one bird of "); rt::push_str(&mut s458, &rt::bound(&v_size, "size")?); s458.push_str(" is enough."); V::from(s458) });
        }
        return Ok({ let mut s460 = String::new(); s460.push_str("For "); rt::push_str(&mut s460, &v_said); s460.push_str(" people you want about "); rt::push_format(&mut s460, &v_kilos, &{ let mut s461 = String::new(); s461.push_str("g"); V::from(s461) })?; s460.push_str("kg of "); rt::push_str(&mut s460, &v_meat); s460.push_str(" on the bone: "); rt::push_str(&mut s460, &self::_a_table_word(&[v_needs.clone()])?); s460.push_str(" birds of "); rt::push_str(&mut s460, &rt::bound(&v_size, "size")?); s460.push_str(" each."); V::from(s460) });
    }
    v_have = self::_people_in_a_count(&[v_word.clone()])?;
    if (!rt::truthy(&v_have) || rt::lt(&v_have, &V::Int(2))?) {
        return Ok(V::None);
    }
    v_feeds_had = rt::b(B::int, &[rt::floor_div(&rt::mul(&v_have, &v_one)?, &rt::bound(&v_grams_each, "grams_each")?)?], &[])?;
    v_many = self::_a_table_word(&[v_have.clone()])?;
    v_had = if rt::eq(&v_have, &V::Int(1)) { rt::k(K + 31 /* is */).clone() } else { rt::k(K + 32 /* are */).clone() };
    v_kilos = rt::div(&rt::mul(&v_have, &v_one)?, &V::Float(1000.0))?;
    if rt::eq(&v_feeds_had, &v_wanted) {
        return Ok({ let mut s462 = String::new(); rt::push_str(&mut s462, &rt::method(&v_many, "capitalize", &[], &[])?); s462.push_str(" "); rt::push_str(&mut s462, &v_name); s462.push_str(" "); rt::push_str(&mut s462, &v_had); s462.push_str(" about "); rt::push_format(&mut s462, &v_kilos, &{ let mut s463 = String::new(); s463.push_str("g"); V::from(s463) })?; s462.push_str("kg on the bone, which is exactly enough for "); rt::push_str(&mut s462, &v_said); s462.push_str("."); V::from(s462) });
    }
    if rt::gt(&v_feeds_had, &v_wanted)? {
        return Ok({ let mut s464 = String::new(); rt::push_str(&mut s464, &rt::method(&v_many, "capitalize", &[], &[])?); s464.push_str(" "); rt::push_str(&mut s464, &v_name); s464.push_str(" "); rt::push_str(&mut s464, &v_had); s464.push_str(" about "); rt::push_format(&mut s464, &v_kilos, &{ let mut s465 = String::new(); s465.push_str("g"); V::from(s465) })?; s464.push_str("kg on the bone, enough for "); rt::push_str(&mut s464, &rt::method(&rt::g(n::G__SAID_PEOPLE), "get", &[v_feeds_had.clone(), rt::str(&v_feeds_had)], &[])?); s464.push_str(" - so yes for "); rt::push_str(&mut s464, &v_said); s464.push_str("."); V::from(s464) });
    }
    return Ok({ let mut s466 = String::new(); rt::push_str(&mut s466, &rt::method(&v_many, "capitalize", &[], &[])?); s466.push_str(" "); rt::push_str(&mut s466, &v_name); s466.push_str(" feed about "); rt::push_str(&mut s466, &rt::method(&rt::g(n::G__SAID_PEOPLE), "get", &[v_feeds_had.clone(), rt::str(&v_feeds_had)], &[])?); s466.push_str(", so "); rt::push_str(&mut s466, &v_said); s466.push_str(" wants "); rt::push_str(&mut s466, &rt::method(&rt::g(n::G__SAID_PEOPLE), "get", &[v_needs.clone(), rt::str(&v_needs)], &[])?); s466.push_str(" birds."); V::from(s466) });
}
static SIG__birds_for_a_table: rt::Sig = rt::Sig { name: "_birds_for_a_table", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The number a word or a figure says, or None.
pub fn _people_in_a_count(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    if !rt::truthy(&v_word) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&v_word, "isdigit", &[], &[])?) {
        return Ok(rt::b(B::int, &[v_word.clone()], &[])?);
    }
    return Ok(rt::get(&rt::g(n::G__PEOPLE_VALUE), &v_word)?);
}
static SIG__people_in_a_count: rt::Sig = rt::Sig { name: "_people_in_a_count", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// How many people one whole bird, leg or joint feeds.
///
/// "is one chicken enough for 8" was a punt on main, and "does one chicken feed four" was
/// the hen-keeping card. One bird is one size, so the answer is a fact with the line's own
/// headcount turned into a yes, a yes-with-sides or a "cook two".
pub fn _a_whole_thing_feeds(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_best = V::Undef;
    let mut v_names = V::Undef;
    let mut v_size = V::Undef;
    let mut v_feeds = V::Undef;
    let mut v_stretch = V::Undef;
    let mut v_more = V::Undef;
    let mut v_grams_each = V::Undef;
    let mut v_allowance = V::Undef;
    let mut v_keeps = V::Undef;
    let mut v_name = V::Undef;
    let mut v_found = V::Undef;
    let mut v_noun = V::Undef;
    let mut v_weighed = V::Undef;
    let mut v_kilos = V::Undef;
    let mut v_grams = V::Undef;
    let mut v_smaller = V::Undef;
    let mut v_wanted = V::Undef;
    let mut v_stretched = V::Undef;
    let mut v_said = V::Undef;
    let mut v_reached = V::Undef;
    if (!rt::isa(&v_clean, &[B::str]) || !rt::truthy(&v_clean) || rt::gt(&V::int(rt::len(&v_clean)?), &V::Int(200))?) {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::method(&rt::g(n::G__FEEDS_ASK), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__NOT_A_TABLE_QUESTION), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__KEEPING_HENS), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_CUT_NOT_A_BIRD), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    v_best = V::None;
    'l468: for x467 in rt::iter(&rt::g(n::G_WHOLE_THING_SERVES))? {
        let w469 = x467;
        let u469 = rt::unpack(&w469, 8)?;
        v_names = u469[0].clone();
        v_size = u469[1].clone();
        v_feeds = u469[2].clone();
        v_stretch = u469[3].clone();
        v_more = u469[4].clone();
        v_grams_each = u469[5].clone();
        v_allowance = u469[6].clone();
        v_keeps = u469[7].clone();
        'l471: for x470 in rt::iter(&v_names)? {
            v_name = x470;
            v_found = rt::b(B::re_search, &[rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 222), &rt::b(B::re_escape, &[v_name.clone()], &[])?)?, rt::k(K + 223 /* \\b|\\bwhole\\s+(?:\\d+(?:\\.\\d+)?\\s*kg\\s+)? */))?, &rt::b(B::re_escape, &[v_name.clone()], &[])?)?, rt::k(K + 115 /* \\b */))?, v_clean.clone()], &[])?;
            if (rt::truthy(&v_found) && (rt::is_none(&v_best) || rt::gt(&V::int(rt::len(&v_name)?), &V::int(rt::len(&rt::index(&v_best, &V::Int(0))?)?))?)) {
                v_best = V::tuple(vec![v_name.clone(), v_size.clone(), v_feeds.clone(), v_stretch.clone(), v_more.clone(), v_grams_each.clone(), v_allowance.clone(), v_keeps.clone()]);
            }
        }
    }
    if !rt::truthy(&v_best) {
        return Ok(V::None);
    }
    let w472 = v_best.clone();
    let u472 = rt::unpack(&w472, 8)?;
    v_name = u472[0].clone();
    v_size = u472[1].clone();
    v_feeds = u472[2].clone();
    v_stretch = u472[3].clone();
    v_more = u472[4].clone();
    v_grams_each = u472[5].clone();
    v_allowance = u472[6].clone();
    v_keeps = u472[7].clone();
    v_noun = if rt::contains(rt::k(K + 9 /* aeiou */), &rt::index(&v_name, &V::Int(0))?)? { rt::add(rt::k(K + 193 /* an  */), &v_name)? } else { rt::add(rt::k(K + 140 /* a  */), &v_name)? };
    v_weighed = rt::method(&rt::g(n::G__WHOLE_WEIGHT), "search", &[v_clean.clone()], &[])?;
    if rt::truthy(&v_weighed) {
        v_kilos = rt::b(B::float, &[rt::method(&v_weighed, "group", &[V::Int(1)], &[])?], &[])?;
        v_grams = rt::mul(&v_kilos, &V::Int(1000))?;
        v_feeds = rt::b(B::max, &[V::Int(1), rt::b(B::round, &[rt::div(&v_grams, &v_grams_each)?], &[])?], &[])?;
        v_size = { let mut s473 = String::new(); rt::push_format(&mut s473, &v_kilos, &{ let mut s474 = String::new(); s474.push_str("g"); V::from(s474) })?; s473.push_str("kg"); V::from(s473) };
        v_stretch = if rt::truthy(&v_stretch) { rt::b(B::round, &[rt::mul(&v_feeds, &V::Float(1.5))?], &[])? } else { V::None };
    }
    v_smaller = rt::method(&rt::g(n::G__SAID_PEOPLE), "get", &[v_feeds.clone(), rt::str(&v_feeds)], &[])?;
    v_wanted = self::_people_asked(&[v_clean.clone()])?;
    if rt::is_none(&v_wanted) {
        v_found = rt::b(B::re_search, &[rt::k(K + 224).clone(), v_clean.clone()], &[])?;
        v_wanted = if rt::truthy(&v_found) { self::_people_in_a_count(&[rt::method(&v_found, "group", &[V::Int(1)], &[])?])? } else { V::None };
    }
    if rt::is_none(&v_wanted) {
        v_stretched = if rt::truthy(&v_stretch) { { let mut s475 = String::new(); s475.push_str(", "); rt::push_str(&mut s475, &rt::method(&rt::g(n::G__SAID_PEOPLE), "get", &[v_stretch.clone(), rt::str(&v_stretch)], &[])?); s475.push_str(" at a stretch with plenty of sides"); V::from(s475) } } else { rt::k(K + 24 /*  */).clone() };
        return Ok({ let mut s476 = String::new(); s476.push_str("One "); rt::push_str(&mut s476, &v_name); s476.push_str(", "); rt::push_str(&mut s476, &v_size); s476.push_str(", feeds "); rt::push_str(&mut s476, &v_smaller); s476.push_str(" people"); rt::push_str(&mut s476, &v_stretched); rt::push_str(&mut s476, &v_keeps); s476.push_str(". A bigger table is "); rt::push_str(&mut s476, &v_more); s476.push_str("."); V::from(s476) });
    }
    v_said = rt::method(&rt::g(n::G__SAID_PEOPLE), "get", &[v_wanted.clone(), rt::str(&v_wanted)], &[])?;
    if rt::le(&v_wanted, &v_feeds)? {
        return Ok({ let mut s477 = String::new(); s477.push_str("One "); rt::push_str(&mut s477, &v_name); s477.push_str(", "); rt::push_str(&mut s477, &v_size); s477.push_str(", feeds "); rt::push_str(&mut s477, &v_smaller); s477.push_str(" people as a roast - so one is enough for "); rt::push_str(&mut s477, &v_said); s477.push_str(". Allow "); rt::push_str(&mut s477, &v_allowance); s477.push_str(" if you are buying another."); V::from(s477) });
    }
    if (rt::truthy(&v_stretch) && rt::le(&v_wanted, &v_stretch)?) {
        v_reached = rt::method(&rt::g(n::G__SAID_PEOPLE), "get", &[v_stretch.clone(), rt::str(&v_stretch)], &[])?;
        return Ok({ let mut s478 = String::new(); s478.push_str("One "); rt::push_str(&mut s478, &v_name); s478.push_str(", "); rt::push_str(&mut s478, &v_size); s478.push_str(", feeds "); rt::push_str(&mut s478, &v_smaller); s478.push_str(" comfortably and "); rt::push_str(&mut s478, &v_reached); s478.push_str(" at a stretch with plenty of sides - so one is enough for "); rt::push_str(&mut s478, &v_said); s478.push_str(" if you lay on the sides. Otherwise "); rt::push_str(&mut s478, &v_more); s478.push_str("."); V::from(s478) });
    }
    return Ok({ let mut s479 = String::new(); s479.push_str("One "); rt::push_str(&mut s479, &v_name); s479.push_str(", "); rt::push_str(&mut s479, &v_size); s479.push_str(", feeds "); rt::push_str(&mut s479, &v_smaller); s479.push_str(", so for "); rt::push_str(&mut s479, &v_said); s479.push_str(" you want "); rt::push_str(&mut s479, &v_more); s479.push_str(". That is the "); rt::push_str(&mut s479, &v_allowance); s479.push_str(" figure."); V::from(s479) });
}
static SIG__a_whole_thing_feeds: rt::Sig = rt::Sig { name: "_a_whole_thing_feeds", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// The table's own answer to a line that carries its whole question.
pub fn _answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_whole = V::Undef;
    let mut v_measured = V::Undef;
    let mut v_share = V::Undef;
    let mut v_span = V::Undef;
    let mut v_portions = V::Undef;
    let mut v_temperature = V::Undef;
    let mut v_butter = V::Undef;
    let mut v_dish = V::Undef;
    let mut v_portion = V::Undef;
    let mut v_pack = V::Undef;
    let mut v_counted = V::Undef;
    let mut v_loose = V::Undef;
    let mut v_weight = V::Undef;
    let mut v_piece = V::Undef;
    let mut v_liquid = V::Undef;
    let mut v_handful = V::Undef;
    let mut v_own = V::Undef;
    let mut v_mentions = V::Undef;
    let mut v_rule = V::Undef;
    let mut v_height = V::Undef;
    let mut v_land = V::Undef;
    let mut v_start = V::Undef;
    let mut v_end = V::Undef;
    let mut v_family = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_value = V::Undef;
    let mut v_weighed = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_match = V::Undef;
    let mut v_text = V::Undef;
    let mut v_before = V::Undef;
    let mut v_to_family = V::Undef;
    let mut v_to_unit = V::Undef;
    let mut v_wanted_match = V::Undef;
    let mut v_want = V::Undef;
    let mut v_source = V::Undef;
    let mut v_want_family = V::Undef;
    let mut v_want_unit = V::Undef;
    let mut v_source_family = V::Undef;
    let mut v_source_unit = V::Undef;
    if (!rt::isa(&v_clean, &[B::str]) || !rt::truthy(&v_clean) || rt::gt(&V::int(rt::len(&v_clean)?), &V::Int(200))?) {
        return Ok(V::None);
    }
    v_whole = { let o480 = self::_a_whole_thing_feeds(&[v_clean.clone(), v_memory.clone()])?; if rt::truthy(&o480) { o480 } else { self::_birds_for_a_table(&[v_clean.clone()])? } };
    if rt::truthy(&v_whole) {
        return Ok(v_whole.clone());
    }
    v_measured = self::_the_thing_measured_by_itself(&[v_clean.clone()])?;
    if rt::truthy(&v_measured) {
        return Ok(self::_answer(&[v_measured.clone(), v_memory.clone()])?);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__COMPONENT), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&self::_the_component_is_the_whole_measure(&[v_clean.clone()])?)) {
        return Ok(V::None);
    }
    v_share = self::_share_of_a_measure(&[v_clean.clone(), V::Bool(true)])?;
    if rt::truthy(&v_share) {
        return Ok(v_share.clone());
    }
    v_span = self::_a_span_of_time(&[v_clean.clone()])?;
    if rt::truthy(&v_span) {
        return Ok(v_span.clone());
    }
    v_portions = self::_portions_in_a_weight(&[v_clean.clone()])?;
    if rt::truthy(&v_portions) {
        return Ok(v_portions.clone());
    }
    v_temperature = { let o482 = self::_oven(&[v_clean.clone()])?; if rt::truthy(&o482) { o482 } else { { let o481 = self::_temperature(&[v_clean.clone()])?; if rt::truthy(&o481) { o481 } else { self::_temperature_rule(&[v_clean.clone()])? } } } };
    if rt::truthy(&v_temperature) {
        return Ok(v_temperature.clone());
    }
    v_butter = self::_butter(&[v_clean.clone()])?;
    if rt::truthy(&v_butter) {
        return Ok(v_butter.clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__PEOPLE_COUNT), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__PEOPLE_WORD), "search", &[v_clean.clone()], &[])?)) {
        v_dish = self::_a_dish_for_a_table(&[v_clean.clone()])?;
        if rt::truthy(&v_dish) {
            return Ok(v_dish.clone());
        }
        v_portion = self::_per_person(&[v_clean.clone(), v_memory.clone()])?;
        if rt::truthy(&v_portion) {
            return Ok(v_portion.clone());
        }
    }
    v_pack = self::_pack(&[v_clean.clone()])?;
    if rt::truthy(&v_pack) {
        return Ok(v_pack.clone());
    }
    v_counted = self::_pack_count(&[v_clean.clone()])?;
    if rt::truthy(&v_counted) {
        return Ok(v_counted.clone());
    }
    v_loose = self::_loose(&[v_clean.clone()])?;
    if rt::truthy(&v_loose) {
        return Ok(v_loose.clone());
    }
    v_weight = self::_object_weight(&[v_clean.clone()])?;
    if rt::truthy(&v_weight) {
        return Ok(v_weight.clone());
    }
    v_piece = self::_piece_weight(&[v_clean.clone()])?;
    if rt::truthy(&v_piece) {
        return Ok(v_piece.clone());
    }
    v_liquid = self::_liquid_weight(&[v_clean.clone()])?;
    if rt::truthy(&v_liquid) {
        return Ok(v_liquid.clone());
    }
    v_portion = self::_per_person(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_portion) {
        return Ok(v_portion.clone());
    }
    v_clean = rt::method(&rt::g(n::G__SAY_K), "sub", &[rt::k(K + 225 /* \\1 km */).clone(), v_clean.clone()], &[])?;
    v_clean = self::_frac(&[v_clean.clone()])?;
    v_clean = rt::method(&rt::g(n::G__JOINED), "sub", &[rt::k(K + 70 /*   */).clone(), v_clean.clone()], &[])?;
    v_handful = self::_handful(&[v_clean.clone()])?;
    if rt::truthy(&v_handful) {
        return Ok(v_handful.clone());
    }
    v_own = self::_own_height(&[v_clean.clone()])?;
    if rt::truthy(&v_own) {
        return Ok(v_own.clone());
    }
    v_mentions = self::_mentions(&[v_clean.clone()])?;
    if !rt::truthy(&v_mentions) {
        return Ok(V::None);
    }
    v_rule = self::_how_to_convert(&[v_clean.clone(), v_mentions.clone()])?;
    if rt::truthy(&v_rule) {
        return Ok(v_rule.clone());
    }
    v_height = self::_height(&[v_clean.clone(), v_mentions.clone()])?;
    if rt::truthy(&v_height) {
        return Ok(v_height.clone());
    }
    v_land = self::_land_size(&[v_clean.clone(), v_mentions.clone()])?;
    if rt::truthy(&v_land) {
        return Ok(v_land.clone());
    }
    v_measured = V::list(vec![]);
    'l484: for x483 in rt::iter(&v_mentions)? {
        let w485 = x483;
        let u485 = rt::unpack(&w485, 4)?;
        v_start = u485[0].clone();
        v_end = u485[1].clone();
        v_family = u485[2].clone();
        v_unit = u485[3].clone();
        v_value = self::_number_before(&[v_clean.clone(), v_start.clone()])?;
        if !rt::is_none(&v_value) {
            let _ = rt::method(&v_measured, "append", &[V::tuple(vec![v_value.clone(), v_family.clone(), v_unit.clone(), v_end.clone()])], &[])?;
        }
    }
    v_weighed = self::_named_ingredient(&[v_clean.clone(), v_mentions.clone(), v_measured.clone()])?;
    if rt::truthy(&v_weighed) {
        return Ok(v_weighed.clone());
    }
    'l487: for x486 in rt::iter(&v_measured)? {
        let w488 = x486;
        let u488 = rt::unpack(&w488, 4)?;
        v_value = u488[0].clone();
        v_family = u488[1].clone();
        v_unit = u488[2].clone();
        v_end = u488[3].clone();
        v_rest = rt::slice(&v_clean, &v_end, &V::None, &V::None)?;
        'l490: for x489 in rt::iter(&rt::method(&rt::g(n::G__UNIT_WORD), "finditer", &[v_rest.clone()], &[])?)? {
            v_match = x489;
            v_text = rt::method(&v_match, "group", &[V::Int(0)], &[])?;
            v_before = rt::slice(&v_rest, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?;
            if (rt::eq_str(&v_text, "in") || !(rt::truthy(&rt::method(&rt::g(n::G__TARGET), "search", &[v_before.clone()], &[])?) || rt::truthy(&rt::b(B::re_search, &[rt::k(K + 226 /* how (?:many|much)\\s+$ */).clone(), v_before.clone()], &[])?))) {
                continue 'l490;
            }
            let w492 = rt::call(&rt::g(n::G__the_ounce_pair), &{ let mut i491: Vec<V> = Vec::new();
i491.push(v_family.clone());
i491.push(v_unit.clone());
i491.extend(rt::collect(&rt::index(&rt::g(n::G__NAMES), &v_text)?)?); i491 }, &[])?;
            let u492 = rt::unpack(&w492, 4)?;
            v_family = u492[0].clone();
            v_unit = u492[1].clone();
            v_to_family = u492[2].clone();
            v_to_unit = u492[3].clone();
            if (!rt::eq(&v_to_family, &v_family) || rt::eq(&v_to_unit, &v_unit)) {
                continue 'l490;
            }
            if rt::truthy(&rt::method(&rt::g(n::G__UNIT_WORD), "search", &[rt::slice(&v_rest, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?], &[])?) {
                break 'l490;
            }
            return Ok(self::_sentence(&[v_value.clone(), v_family.clone(), v_unit.clone(), v_to_unit.clone(), V::Bool(false)])?);
        }
    }
    v_wanted_match = rt::b(B::re_search, &[rt::k(K + 227).clone(), v_clean.clone()], &[])?;
    if rt::truthy(&v_wanted_match) {
        v_want = self::_named_unit(&[rt::method(&v_wanted_match, "group", &[rt::k(K + 228 /* want */).clone()], &[])?])?;
        v_source = 'n493: {         for x494 in rt::iter(&v_measured)? {
        let u495 = rt::unpack(&x494, 4)?;
        let v_value = u495[0].clone();
        let v_family = u495[1].clone();
        let v_unit = u495[2].clone();
        let v_end = u495[3].clone();
        if !rt::gt(&v_end, &rt::method(&v_wanted_match, "start", &[rt::k(K + 206 /* rest */).clone()], &[])?)? { continue; }
        break 'n493 V::tuple(vec![v_value.clone(), v_family.clone(), v_unit.clone(), v_end.clone()]);
        }
V::None };
        if (rt::truthy(&v_source) && !rt::truthy(&self::_tail_is_about_the_measure(&[rt::slice(&v_clean, &rt::index(&v_source, &V::Int(3))?, &V::None, &V::None)?])?)) {
            v_source = V::None;
        }
        if (rt::truthy(&v_want) && rt::truthy(&v_source)) {
            let w496 = self::_the_ounce_pair(&[rt::index(&v_want, &V::Int(0))?, rt::index(&v_want, &V::Int(1))?, rt::index(&v_source, &V::Int(1))?, rt::index(&v_source, &V::Int(2))?])?;
            let u496 = rt::unpack(&w496, 4)?;
            v_want_family = u496[0].clone();
            v_want_unit = u496[1].clone();
            v_source_family = u496[2].clone();
            v_source_unit = u496[3].clone();
            v_want = V::tuple(vec![v_want_family.clone(), v_want_unit.clone()]);
            v_source = V::tuple(vec![rt::index(&v_source, &V::Int(0))?, v_source_family.clone(), v_source_unit.clone(), rt::index(&v_source, &V::Int(3))?]);
        }
        if (rt::truthy(&v_want) && rt::truthy(&v_source) && rt::eq(&rt::index(&v_want, &V::Int(0))?, &rt::index(&v_source, &V::Int(1))?) && !rt::eq(&rt::index(&v_want, &V::Int(1))?, &rt::index(&v_source, &V::Int(2))?)) {
            if (rt::eq_str(&rt::index(&v_source, &V::Int(1))?, "mass") && rt::contains(rt::k(K + 83), &rt::index(&v_source, &V::Int(2))?)?) {
                return Ok(self::_cup_of_something(&[v_clean.clone()])?);
            }
            return Ok(self::_sentence(&[rt::index(&v_source, &V::Int(0))?, rt::index(&v_source, &V::Int(1))?, rt::index(&v_source, &V::Int(2))?, rt::index(&v_want, &V::Int(1))?, V::Bool(true)])?);
        }
        if (rt::truthy(&v_want) && rt::truthy(&v_source) && rt::contains(rt::k(K + 229), &rt::index(&v_want, &V::Int(1))?)? && rt::eq_str(&rt::index(&v_source, &V::Int(1))?, "volume")) {
            return Ok(self::_cup_of_something(&[v_clean.clone()])?);
        }
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 230).clone(), v_clean.clone()], &[])?) {
        return Ok(self::_cup_of_something(&[v_clean.clone()])?);
    }
    return Ok(V::None);
}
static SIG__answer: rt::Sig = rt::Sig { name: "_answer", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// Every unit word a line names, in the order written.
pub fn _unit_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::list({ let mut l497: Vec<V> = Vec::new();
    for x498 in rt::iter(&rt::method(&rt::g(n::G__UNIT_WORD), "finditer", &[v_text.clone()], &[])?)? {
    let v_match = x498;
    l497.push(V::tuple(vec![rt::method(&v_match, "group", &[V::Int(0)], &[])?, rt::index(&rt::g(n::G__NAMES), &rt::method(&v_match, "group", &[V::Int(0)], &[])?)?]));
    }
l497 }));
}
static SIG__unit_words: rt::Sig = rt::Sig { name: "_unit_words", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The unit and food a bare measure phrase names, or None when it says anything more.
///
/// A follow-up is the unit, the food and the grammar between them ("and in a tablespoon",
/// "what about a cup of sugar"). A line with a verb or a subject of its own is a new question
/// ("and how long does it keep?"), so it is not one.
pub fn _bare_measure(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_spare = V::Undef;
    let mut v_word = V::Undef;
    let mut v__ = V::Undef;
    let mut v_food = V::Undef;
    v_text = rt::method(&rt::method(&rt::g(n::G__CARRIED_LEAD), "sub", &[rt::k(K + 24 /*  */).clone(), rt::lower(&rt::strip(&rt::str(&{ let o499 = v_text.clone(); if rt::truthy(&o499) { o499 } else { rt::k(K + 24 /*  */).clone() } }))?)?], &[])?, "strip", &[rt::k(K + 231 /*  ?.!, */).clone()], &[])?;
    if (!rt::truthy(&v_text) || rt::truthy(&rt::b(B::re_search, &[rt::k(K + 232 /* \\d */).clone(), v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_said = self::_unit_words(&[v_text.clone()])?;
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    v_spare = rt::b(B::set, &[rt::split(&rt::method(&v_text, "replace", &[rt::k(K + 23 /* , */).clone(), rt::k(K + 70 /*   */).clone()], &[])?)?], &[])?;
    let z500 = rt::g(n::G__CARRIED_FILLER);
    rt::isub(&mut v_spare, &z500)?;
    'l502: for x501 in rt::iter(&v_said)? {
        let w503 = x501;
        let u503 = rt::unpack(&w503, 2)?;
        v_word = u503[0].clone();
        v__ = u503[1].clone();
        let z504 = rt::b(B::set, &[rt::split(&v_word)?], &[])?;
        rt::isub(&mut v_spare, &z504)?;
    }
    v_food = self::_food_named(&[v_text.clone()])?;
    if rt::truthy(&v_food) {
        let z505 = rt::b(B::set, &[rt::split(&rt::index(&v_food, &V::Int(0))?)?], &[])?;
        rt::isub(&mut v_spare, &z505)?;
    }
    if rt::truthy(&v_spare) {
        return Ok(V::None);
    }
    return Ok(V::tuple(vec![v_said.clone(), v_food.clone()]));
}
static SIG__bare_measure: rt::Sig = rt::Sig { name: "_bare_measure", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The measure question the chat is still on, from the turns the memory keeps.
///
/// A chain is the same question asked again ("... and in a tablespoon", "what about a cup"),
/// so a bare measure phrase is walked past to reach the question it belongs to. A turn that is
/// neither ends the chain: "i need to lose weight" followed by "in grams" is not a conversion.
pub fn _previous_measure(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    'l510: for x506 in rt::iter(&rt::b(B::reversed, &[rt::slice(&rt::b(B::list, &[{ let o507 = rt::get(&{ let o509 = v_memory.clone(); if rt::truthy(&o509) { o509 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 213 /* turns */))?; if rt::truthy(&o507) { o507 } else { V::list(vec![]) } }], &[])?, &V::Int(-4), &V::None, &V::None)?], &[])?)? {
        v_turn = x506;
        v_line = rt::lower(&rt::strip(&rt::str(&{ let o511 = rt::get(&v_turn, rt::k(K + 214 /* user */))?; if rt::truthy(&o511) { o511 } else { rt::k(K + 24 /*  */).clone() } }))?)?;
        if !rt::truthy(&v_line) {
            return Ok(V::None);
        }
        if rt::truthy(&self::_answer(&[v_line.clone(), V::None])?) {
            return Ok(v_line.clone());
        }
        if rt::is_none(&self::_bare_measure(&[v_line.clone()])?) {
            return Ok(V::None);
        }
    }
    return Ok(V::None);
}
static SIG__previous_measure: rt::Sig = rt::Sig { name: "_previous_measure", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The last portion question in the chat, from the turns the memory keeps.
pub fn _previous_portion(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    'l516: for x512 in rt::iter(&rt::b(B::reversed, &[rt::slice(&rt::b(B::list, &[{ let o513 = rt::get(&{ let o515 = v_memory.clone(); if rt::truthy(&o515) { o515 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 213 /* turns */))?; if rt::truthy(&o513) { o513 } else { V::list(vec![]) } }], &[])?, &V::Int(-3), &V::None, &V::None)?], &[])?)? {
        v_turn = x512;
        v_line = rt::lower(&rt::strip(&rt::str(&{ let o517 = rt::get(&v_turn, rt::k(K + 214 /* user */))?; if rt::truthy(&o517) { o517 } else { rt::k(K + 24 /*  */).clone() } }))?)?;
        if !rt::truthy(&v_line) {
            return Ok(V::None);
        }
        if (rt::truthy(&rt::method(&rt::g(n::G__PEOPLE_COUNT), "search", &[v_line.clone()], &[])?) && rt::truthy(&self::_per_person(&[v_line.clone(), V::None])?)) {
            return Ok(v_line.clone());
        }
        if rt::is_none(&self::_bare_measure(&[v_line.clone()])?) {
            return Ok(V::None);
        }
    }
    return Ok(V::None);
}
static SIG__previous_portion: rt::Sig = rt::Sig { name: "_previous_portion", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The portion question the chat is still on, asked for a different number of people.
pub fn _carried_people(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_text = V::Undef;
    let mut v__ = V::Undef;
    let mut v_stripped = V::Undef;
    let mut v_match = V::Undef;
    let mut v_previous = V::Undef;
    let mut v_found = V::Undef;
    let mut v_old = V::Undef;
    let mut v_rebuilt = V::Undef;
    v_text = rt::lower(&rt::strip(&rt::str(&{ let o518 = v_clean.clone(); if rt::truthy(&o518) { o518 } else { rt::k(K + 24 /*  */).clone() } }))?)?;
    if rt::truthy(&rt::method(&rt::g(n::G__CARRIED_NOW), "match", &[rt::method(&v_text, "strip", &[rt::k(K + 231 /*  ?.!, */).clone()], &[])?], &[])?) {
        return Ok(self::_portion_after_correction(&[v_memory.clone()])?);
    }
    'l520: for x519 in rt::iter(&rt::b(B::range, &[V::Int(3)], &[])?)? {
        v__ = x519;
        v_stripped = rt::method(&rt::method(&rt::g(n::G__TRAILING_JOIN), "sub", &[rt::k(K + 24 /*  */).clone(), rt::method(&rt::g(n::G__CARRIED_LEAD), "sub", &[rt::k(K + 24 /*  */).clone(), v_text.clone()], &[])?], &[])?, "strip", &[rt::k(K + 231 /*  ?.!, */).clone()], &[])?;
        if rt::eq(&v_stripped, &rt::method(&v_text, "strip", &[rt::k(K + 231 /*  ?.!, */).clone()], &[])?) {
            break 'l520;
        }
        v_text = v_stripped.clone();
    }
    v_text = rt::method(&v_text, "strip", &[rt::k(K + 231 /*  ?.!, */).clone()], &[])?;
    v_match = rt::method(&rt::g(n::G__CARRIED_PEOPLE), "match", &[v_text.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_previous = self::_previous_portion(&[v_memory.clone()])?;
    if !rt::truthy(&v_previous) {
        return Ok(V::None);
    }
    v_found = rt::method(&rt::g(n::G__PEOPLE_COUNT), "search", &[v_previous.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    v_old = 'n521: {     for x522 in rt::iter(&rt::method(&v_found, "groups", &[], &[])?)? {
    let v_group = x522;
    if !rt::truthy(&v_group) { continue; }
    break 'n521 v_group.clone();
    }
V::None };
    if rt::is_none(&v_old) {
        return Ok(V::None);
    }
    v_rebuilt = rt::add(&rt::add(&rt::slice(&v_previous, &V::None, &rt::method(&v_found, "start", &[], &[])?, &V::None)?, &rt::method(&rt::method(&v_found, "group", &[V::Int(0)], &[])?, "replace", &[v_old.clone(), rt::method(&v_match, "group", &[rt::k(K + 152 /* count */).clone()], &[])?, V::Int(1)], &[])?)?, &rt::slice(&v_previous, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?)?;
    return Ok(self::_answer(&[v_rebuilt.clone(), V::None])?);
}
static SIG__carried_people: rt::Sig = rt::Sig { name: "_carried_people", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// The portion question the chat is still on, asked with a different weight.
pub fn _carried_weight(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_match = V::Undef;
    let mut v_previous = V::Undef;
    let mut v_found = V::Undef;
    let mut v_grams = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_best = V::Undef;
    let mut v_names = V::Undef;
    let mut v_amount = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_noun = V::Undef;
    let mut v_name = V::Undef;
    let mut v__name = V::Undef;
    let mut v_weight = V::Undef;
    let mut v_portions = V::Undef;
    let mut v_people = V::Undef;
    let mut v_halves = V::Undef;
    let mut v_said = V::Undef;
    let mut v_side = V::Undef;
    v_text = rt::method(&rt::method(rt::k(K + 70 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o523 = v_clean.clone(); if rt::truthy(&o523) { o523 } else { rt::k(K + 24 /*  */).clone() } }))?)?], &[])?, "strip", &[rt::k(K + 231 /*  ?.!, */).clone()], &[])?;
    v_match = rt::method(&rt::g(n::G__NEW_WEIGHT_THEN), "match", &[v_text.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_previous = self::_previous_portion(&[v_memory.clone()])?;
    if !rt::truthy(&v_previous) {
        return Ok(V::None);
    }
    v_found = rt::b(B::re_search, &[rt::k(K + 233).clone(), rt::method(&v_match, "group", &[rt::k(K + 195 /* amount */).clone()], &[])?], &[])?;
    if rt::truthy(&v_found) {
        v_grams = rt::b(B::float, &[rt::method(&v_found, "group", &[V::Int(1)], &[])?], &[])?;
        v_unit = rt::method(&v_found, "group", &[V::Int(2)], &[])?;
        if rt::truthy(&rt::method(&v_unit, "startswith", &[rt::k(K + 218).clone()], &[])?) {
            let mut y524 = v_grams.clone();
            let z524 = V::Int(1000);
            y524 = rt::mul(&y524, &z524)?;
            v_grams = y524;
        }
    } else {
        v_grams = if rt::truthy(&rt::method(&rt::method(&v_match, "group", &[rt::k(K + 195 /* amount */).clone()], &[])?, "startswith", &[rt::k(K + 61 /* half */).clone()], &[])?) { V::Float(500.0) } else { V::Float(1000.0) };
    }
    v_best = V::None;
    'l526: for x525 in rt::iter(&rt::add(&rt::g(n::G_PER_PERSON), &rt::g(n::G_PER_PERSON_WHEN_COUNTED))?)? {
        let w527 = x525;
        let u527 = rt::unpack(&w527, 4)?;
        v_names = u527[0].clone();
        v_amount = u527[1].clone();
        v_kind = u527[2].clone();
        v_noun = u527[3].clone();
        if (!rt::eq_str(&v_kind, "g") || !rt::truthy(&v_amount)) {
            continue 'l526;
        }
        'l529: for x528 in rt::iter(&v_names)? {
            v_name = x528;
            if rt::truthy(&rt::b(B::re_search, &[{ let mut s530 = String::new(); s530.push_str("(?<![\\w.])"); rt::push_str(&mut s530, &rt::b(B::re_escape, &[v_name.clone()], &[])?); s530.push_str("(?![\\w])"); V::from(s530) }, v_previous.clone()], &[])?) {
                if (rt::is_none(&v_best) || rt::gt(&V::int(rt::len(&v_name)?), &V::int(rt::len(&rt::index(&v_best, &V::Int(0))?)?))?) {
                    v_best = V::tuple(vec![v_name.clone(), v_amount.clone(), v_noun.clone()]);
                }
            }
        }
    }
    if !rt::truthy(&v_best) {
        return Ok(V::None);
    }
    let w531 = v_best.clone();
    let u531 = rt::unpack(&w531, 3)?;
    v__name = u531[0].clone();
    v_amount = u531[1].clone();
    v_noun = u531[2].clone();
    v_weight = if (rt::lt(&v_grams, &V::Int(1000))? || !rt::contains(&rt::method(&v_match, "group", &[rt::k(K + 195 /* amount */).clone()], &[])?, rt::k(K + 234 /* kg */))?) { { let mut s532 = String::new(); rt::push_format(&mut s532, &v_grams, &{ let mut s533 = String::new(); s533.push_str("g"); V::from(s533) })?; s532.push_str(" g"); V::from(s532) } } else { { let mut s534 = String::new(); rt::push_format(&mut s534, &rt::div(&v_grams, &V::Int(1000))?, &{ let mut s535 = String::new(); s535.push_str("g"); V::from(s535) })?; s534.push_str(" kg"); V::from(s534) } };
    v_portions = rt::div(&v_grams, &v_amount)?;
    v_people = self::_people_asked(&[v_previous.clone()])?;
    v_halves = rt::div(&rt::b(B::round, &[rt::mul(&v_portions, &V::Int(2))?], &[])?, &V::Int(2))?;
    v_said = rt::method(&{ let mut s536 = String::new(); rt::push_format(&mut s536, &v_halves, &{ let mut s537 = String::new(); s537.push_str("g"); V::from(s537) })?; V::from(s536) }, "replace", &[rt::k(K + 219 /* .5 */).clone(), rt::k(K + 220 /*  and a half */).clone()], &[])?;
    if (rt::truthy(&v_people) && rt::lt(&rt::b(B::abs, &[rt::sub(&v_halves, &v_people)?], &[])?, &V::Float(0.75))?) {
        return Ok({ let mut s538 = String::new(); rt::push_str(&mut s538, &v_weight); s538.push_str(" of "); rt::push_str(&mut s538, &v_noun); s538.push_str(" is about right for "); rt::push_str(&mut s538, &v_people); s538.push_str(": the usual allowance is "); rt::push_format(&mut s538, &v_amount, &{ let mut s539 = String::new(); s539.push_str("g"); V::from(s539) })?; s538.push_str(" g a person."); V::from(s538) });
    }
    if rt::truthy(&v_people) {
        v_side = if rt::gt(&v_halves, &v_people)? { rt::k(K + 235 /* a little more */).clone() } else { rt::k(K + 236 /* a little less */).clone() };
        return Ok({ let mut s540 = String::new(); rt::push_str(&mut s540, &v_weight); s540.push_str(" of "); rt::push_str(&mut s540, &v_noun); s540.push_str(" is about "); rt::push_str(&mut s540, &v_said); s540.push_str(" portions, "); rt::push_str(&mut s540, &v_side); s540.push_str(" than the "); rt::push_str(&mut s540, &v_people); s540.push_str(" you asked about: the usual allowance is "); rt::push_format(&mut s540, &v_amount, &{ let mut s541 = String::new(); s541.push_str("g"); V::from(s541) })?; s540.push_str(" g a person."); V::from(s540) });
    }
    if rt::le(&v_halves, &V::Int(1))? {
        return Ok({ let mut s542 = String::new(); rt::push_str(&mut s542, &v_weight); s542.push_str(" of "); rt::push_str(&mut s542, &v_noun); s542.push_str(" is about one portion: the usual allowance is "); rt::push_format(&mut s542, &v_amount, &{ let mut s543 = String::new(); s543.push_str("g"); V::from(s543) })?; s542.push_str(" g a person."); V::from(s542) });
    }
    return Ok({ let mut s544 = String::new(); rt::push_str(&mut s544, &v_weight); s544.push_str(" of "); rt::push_str(&mut s544, &v_noun); s544.push_str(" is about "); rt::push_str(&mut s544, &v_said); s544.push_str(" portions: the usual allowance is "); rt::push_format(&mut s544, &v_amount, &{ let mut s545 = String::new(); s545.push_str("g"); V::from(s545) })?; s544.push_str(" g a person, so it feeds "); rt::push_str(&mut s544, &v_said); s544.push_str("."); V::from(s544) });
}
static SIG__carried_weight: rt::Sig = rt::Sig { name: "_carried_weight", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the line names a food the portion table knows, so it is a portion question.
pub fn _names_a_portion_food(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_names = V::Undef;
    let mut v__amount = V::Undef;
    let mut v__kind = V::Undef;
    let mut v__noun = V::Undef;
    let mut v_name = V::Undef;
    'l547: for x546 in rt::iter(&rt::add(&rt::g(n::G_PER_PERSON), &rt::g(n::G_PER_PERSON_WHEN_COUNTED))?)? {
        let w548 = x546;
        let u548 = rt::unpack(&w548, 4)?;
        v_names = u548[0].clone();
        v__amount = u548[1].clone();
        v__kind = u548[2].clone();
        v__noun = u548[3].clone();
        'l550: for x549 in rt::iter(&v_names)? {
            v_name = x549;
            if rt::truthy(&rt::b(B::re_search, &[{ let mut s551 = String::new(); s551.push_str("(?<![\\w.])"); rt::push_str(&mut s551, &rt::b(B::re_escape, &[v_name.clone()], &[])?); s551.push_str("(?![\\w])"); V::from(s551) }, v_line.clone()], &[])?) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__names_a_portion_food: rt::Sig = rt::Sig { name: "_names_a_portion_food", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The portion question the chat was on, asked again for the count the person corrected.
///
/// "how much mince do i need" answers for six, then "oh sorry i meant 8 people not 6" is the
/// new headcount, and "so how much now" is the first question with the second number. The food
/// comes from the question and the number from the correction, which is why this reads the
/// turns rather than the line.
pub fn _portion_after_correction(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_portion = V::Undef;
    let mut v_count = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    let mut v_found = V::Undef;
    let mut v_old = V::Undef;
    let mut v_rebuilt = V::Undef;
    v_portion = V::None;
    v_count = V::None;
    'l556: for x552 in rt::iter(&rt::b(B::reversed, &[rt::slice(&rt::b(B::list, &[{ let o553 = rt::get(&{ let o555 = v_memory.clone(); if rt::truthy(&o555) { o555 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 213 /* turns */))?; if rt::truthy(&o553) { o553 } else { V::list(vec![]) } }], &[])?, &V::Int(-4), &V::None, &V::None)?], &[])?)? {
        v_turn = x552;
        v_line = rt::method(rt::k(K + 70 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o557 = rt::get(&v_turn, rt::k(K + 214 /* user */))?; if rt::truthy(&o557) { o557 } else { rt::k(K + 24 /*  */).clone() } }))?)?], &[])?;
        if !rt::truthy(&v_line) {
            break 'l556;
        }
        if (rt::is_none(&v_portion) && rt::truthy(&rt::method(&rt::g(n::G__AN_ASK), "search", &[v_line.clone()], &[])?) && rt::truthy(&self::_names_a_portion_food(&[v_line.clone()])?)) {
            v_portion = v_line.clone();
            break 'l556;
        }
        if (rt::is_none(&v_portion) && rt::truthy(&rt::method(&rt::g(n::G__CORRECTION), "search", &[v_line.clone()], &[])?)) {
            v_found = self::_people_asked(&[v_line.clone()])?;
            if !rt::is_none(&v_found) {
                v_count = v_found.clone();
                continue 'l556;
            }
        }
        break 'l556;
    }
    if (rt::is_none(&v_portion) || rt::is_none(&v_count)) {
        return Ok(V::None);
    }
    v_found = rt::method(&rt::g(n::G__PEOPLE_COUNT), "search", &[v_portion.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(self::_answer(&[{ let mut s558 = String::new(); rt::push_str(&mut s558, &v_portion); s558.push_str(" for "); rt::push_str(&mut s558, &v_count); s558.push_str(" people"); V::from(s558) }, V::None])?);
    }
    v_old = 'n559: {     for x560 in rt::iter(&rt::method(&v_found, "groups", &[], &[])?)? {
    let v_group = x560;
    if !rt::truthy(&v_group) { continue; }
    break 'n559 v_group.clone();
    }
V::None };
    if rt::is_none(&v_old) {
        return Ok(V::None);
    }
    v_rebuilt = rt::add(&rt::add(&rt::slice(&v_portion, &V::None, &rt::method(&v_found, "start", &[], &[])?, &V::None)?, &rt::method(&rt::method(&v_found, "group", &[V::Int(0)], &[])?, "replace", &[v_old.clone(), rt::str(&v_count), V::Int(1)], &[])?)?, &rt::slice(&v_portion, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?)?;
    return Ok(self::_answer(&[v_rebuilt.clone(), V::None])?);
}
static SIG__portion_after_correction: rt::Sig = rt::Sig { name: "_portion_after_correction", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The measure question the turn before asked, asked again with this line's unit.
pub fn _carried_measure(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_bare = V::Undef;
    let mut v_said = V::Undef;
    let mut v_food = V::Undef;
    let mut v_previous = V::Undef;
    let mut v_want = V::Undef;
    let mut v_want_family = V::Undef;
    let mut v_unit_word = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_previous_units = V::Undef;
    let mut v_source = V::Undef;
    let mut v_word = V::Undef;
    let mut v_named = V::Undef;
    let mut v_of_food = V::Undef;
    let mut v_rebuilt = V::Undef;
    v_bare = self::_bare_measure(&[v_clean.clone()])?;
    if rt::is_none(&v_bare) {
        return Ok(V::None);
    }
    let w561 = v_bare.clone();
    let u561 = rt::unpack(&w561, 2)?;
    v_said = u561[0].clone();
    v_food = u561[1].clone();
    v_previous = self::_previous_measure(&[v_memory.clone()])?;
    if !rt::truthy(&v_previous) {
        return Ok(V::None);
    }
    v_want = rt::method(&rt::g(n::G__ASKED_MEASURE), "search", &[v_previous.clone()], &[])?;
    if !rt::truthy(&v_want) {
        return Ok(V::None);
    }
    v_want_family = self::_named_unit(&[rt::method(&v_want, "group", &[rt::k(K + 228 /* want */).clone()], &[])?])?;
    let w562 = rt::index(&v_said, &V::Int(-1))?;
    let u562 = rt::unpack(&w562, 2)?;
    v_unit_word = u562[0].clone();
    v_unit = u562[1].clone();
    v_previous_units = self::_unit_words(&[v_previous.clone()])?;
    v_source = V::None;
    'l564: for x563 in rt::iter(&v_previous_units)? {
        let w565 = x563;
        let u565 = rt::unpack(&w565, 2)?;
        v_word = u565[0].clone();
        v_named = u565[1].clone();
        if (rt::is_none(&v_want_family) || !rt::eq(&rt::index(&v_named, &V::Int(1))?, &rt::index(&v_want_family, &V::Int(1))?)) {
            v_source = V::tuple(vec![v_word.clone(), v_named.clone()]);
        }
    }
    if !rt::truthy(&v_food) {
        v_food = self::_food_named(&[v_previous.clone()])?;
    }
    v_of_food = if rt::truthy(&v_food) { rt::add(rt::k(K + 216 /*  of  */), &rt::index(&v_food, &V::Int(0))?)? } else { rt::k(K + 24 /*  */).clone() };
    if (rt::truthy(&v_want_family) && rt::eq(&rt::index(&v_unit, &V::Int(1))?, &rt::index(&v_want_family, &V::Int(1))?) && rt::truthy(&v_source)) {
        v_rebuilt = { let mut s566 = String::new(); s566.push_str("how many "); rt::push_str(&mut s566, &v_unit_word); s566.push_str(" in a "); rt::push_str(&mut s566, &rt::index(&v_source, &V::Int(0))?); rt::push_str(&mut s566, &v_of_food); V::from(s566) };
    } else {
        v_rebuilt = { let mut s567 = String::new(); s567.push_str("how many "); rt::push_str(&mut s567, &rt::method(&v_want, "group", &[rt::k(K + 228 /* want */).clone()], &[])?); s567.push_str(" in a "); rt::push_str(&mut s567, &v_unit_word); rt::push_str(&mut s567, &v_of_food); V::from(s567) };
    }
    return Ok(self::_answer(&[v_rebuilt.clone(), V::None])?);
}
static SIG__carried_measure: rt::Sig = rt::Sig { name: "_carried_measure", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// The article a word takes: "an hour", "a minute". Half an hour, not half a hour.
pub fn _a_or_an(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    v_word = rt::str(&v_word);
    if (rt::contains(rt::k(K + 9 /* aeiou */), &rt::lower(&rt::slice(&v_word, &V::None, &V::Int(1), &V::None)?)?)? || rt::truthy(&rt::method(&rt::lower(&v_word)?, "startswith", &[rt::k(K + 196 /* hour */).clone()], &[])?)) {
        return Ok(rt::add(rt::k(K + 193 /* an  */), &v_word)?);
    }
    return Ok(rt::add(rt::k(K + 140 /* a  */), &v_word)?);
}
static SIG__a_or_an: rt::Sig = rt::Sig { name: "_a_or_an", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// An amount as a cook says it: half a cup, three quarters of a cup, 200 grams.
pub fn _amount_phrase(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_unit = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_word = V::Undef;
    if rt::contains(&rt::g(n::G__SHARE_OF_CUP), &v_unit)? {
        v_said = self::_cups_phrase(&[v_value.clone(), v_unit.clone(), V::Bool(false)])?;
        if !rt::eq(&v_said, &{ let mut s568 = String::new(); rt::push_str(&mut s568, &self::_fmt(&[v_value.clone()])?); s568.push_str(" "); rt::push_str(&mut s568, &self::_say(&[v_value.clone(), v_unit.clone(), V::Bool(false)])?); V::from(s568) }) {
            return Ok(v_said.clone());
        }
    }
    if (rt::contains(rt::k(K + 237), &v_value)? && rt::contains(&rt::g(n::G_SAID_ONE), &v_unit)?) {
        v_word = rt::index(&{ let mut d569 = rt::Dict::default();
rt::dict_put(&mut d569, V::Float(0.25), rt::k(K + 238 /* a quarter of */).clone())?;
rt::dict_put(&mut d569, V::Float(0.5), rt::k(K + 61 /* half */).clone())?;
rt::dict_put(&mut d569, V::Float(0.75), rt::k(K + 239 /* three quarters of */).clone())?;
V::dict(d569) }, &v_value)?;
        return Ok({ let mut s570 = String::new(); rt::push_str(&mut s570, &v_word); s570.push_str(" "); rt::push_str(&mut s570, &self::_a_or_an(&[rt::index(&rt::g(n::G_SAID_ONE), &v_unit)?])?); V::from(s570) });
    }
    return Ok({ let mut s571 = String::new(); rt::push_str(&mut s571, &self::_fmt(&[v_value.clone()])?); s571.push_str(" "); rt::push_str(&mut s571, &self::_say(&[v_value.clone(), v_unit.clone(), V::None])?); V::from(s571) });
}
static SIG__amount_phrase: rt::Sig = rt::Sig { name: "_amount_phrase", params: &["value", "unit"], positional: 2, vararg: false, kwarg: false };

/// A cup amount as a cook says it: half a cup, not 0.5 cups.
///
/// Under half a cup and off the fractions, a cook weighing a food reaches for a spoon, not
/// for a decimal: 50 g of flour is "about 6 1/2 tablespoons", and nobody measures 0.4 of a
/// cup. A plain pair of units stays in cups, so "how many cups in a tablespoon"
/// does not answer in teaspoons.
pub fn _cups_phrase(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_amount = a[0].clone();
    let mut v_unit = a[1].clone();
    let mut v_spoons = a[2].clone();
    let mut v_value = V::Undef;
    let mut v_said = V::Undef;
    if rt::eq_str(&v_unit, "cup") {
        'l573: for x572 in rt::iter(&rt::method(&rt::g(n::G__FRACTIONS), "items", &[], &[])?)? {
            let w574 = x572;
            let u574 = rt::unpack(&w574, 2)?;
            v_value = u574[0].clone();
            v_said = u574[1].clone();
            if rt::lt(&rt::b(B::abs, &[rt::sub(&v_amount, &v_value)?], &[])?, &V::Float(0.06))? {
                return Ok(v_said.clone());
            }
        }
        if rt::lt(&rt::b(B::abs, &[rt::sub(&v_amount, &V::Int(1))?], &[])?, &V::Float(0.06))? {
            return Ok(rt::k(K + 240 /* 1 cup */).clone());
        }
        if (rt::truthy(&v_spoons) && { let c575_0 = V::Int(0); let c575_1 = v_amount.clone(); rt::lt(&c575_0, &c575_1)? && { let c575_2 = V::Float(0.5); rt::lt(&c575_1, &c575_2)? } }) {
            v_spoons = rt::mul(&v_amount, &V::Int(16))?;
            if rt::lt(&v_spoons, &V::Int(2))? {
                return Ok({ let mut s576 = String::new(); rt::push_str(&mut s576, &self::_spoons(&[rt::mul(&v_spoons, &V::Int(3))?])?); s576.push_str(" teaspoons"); V::from(s576) });
            }
            if rt::lt(&v_spoons, &V::Int(10))? {
                return Ok({ let mut s577 = String::new(); rt::push_str(&mut s577, &self::_spoons(&[v_spoons.clone()])?); s577.push_str(" tablespoons"); V::from(s577) });
            }
        }
        if rt::ge(&v_amount, &V::Float(0.1))? {
            v_amount = rt::b(B::round, &[v_amount.clone(), V::Int(1)], &[])?;
        }
    }
    return Ok({ let mut s578 = String::new(); rt::push_str(&mut s578, &self::_fmt(&[v_amount.clone()])?); s578.push_str(" "); rt::push_str(&mut s578, &self::_say(&[v_amount.clone(), v_unit.clone(), V::Bool(false)])?); V::from(s578) });
}
static SIG__cups_phrase: rt::Sig = rt::Sig { name: "_cups_phrase", params: &["amount", "unit", "spoons"], positional: 3, vararg: false, kwarg: false };

/// A number of spoons as a recipe says it: 4, 6, or 1 1/2 when half a spoon matters.
pub fn _spoons(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_count = a[0].clone();
    let mut v_nearest = V::Undef;
    v_nearest = rt::div(&rt::b(B::round, &[rt::mul(&v_count, &V::Int(2))?], &[])?, &V::Int(2))?;
    if rt::eq(&v_nearest, &rt::b(B::int, &[v_nearest.clone()], &[])?) {
        return Ok(rt::str(&rt::b(B::int, &[v_nearest.clone()], &[])?));
    }
    return Ok({ let mut s579 = String::new(); rt::push_str(&mut s579, &rt::b(B::int, &[v_nearest.clone()], &[])?); s579.push_str(" 1/2"); V::from(s579) });
}
static SIG__spoons: rt::Sig = rt::Sig { name: "_spoons", params: &["count"], positional: 1, vararg: false, kwarg: false };

/// True when the reply says more than how many of one unit make another.
///
/// A plain pair ("how many grams in an ounce") may already have a hand-written fact with
/// a second useful measure in it; a named food or an oven has no such fact and the table
/// is the only place that knows the answer.
pub fn answers_more_than_a_pair(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    if !rt::isa(&v_clean, &[B::str]) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__SPECIFIC), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::is_none(&self::_food_named(&[v_clean.clone()])?)));
}
static SIG_answers_more_than_a_pair: rt::Sig = rt::Sig { name: "answers_more_than_a_pair", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The food this line names, and what a cup of it weighs, the longest name winning.
///
/// "brown sugar" and "sugar" are each a cup of something, and the longer name is the one
/// meant, so the table can hold both without one swallowing the other.
pub fn _food_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_best = V::Undef;
    let mut v_name = V::Undef;
    let mut v_grams = V::Undef;
    v_best = V::None;
    'l581: for x580 in rt::iter(&rt::g(n::G_GRAMS_PER_CUP))? {
        let w582 = x580;
        let u582 = rt::unpack(&w582, 2)?;
        v_name = u582[0].clone();
        v_grams = u582[1].clone();
        if rt::truthy(&rt::b(B::re_search, &[{ let mut s583 = String::new(); s583.push_str("\\b"); rt::push_str(&mut s583, &rt::b(B::re_escape, &[v_name.clone()], &[])?); s583.push_str("\\b"); V::from(s583) }, v_clean.clone()], &[])?) {
            if (rt::is_none(&v_best) || rt::gt(&V::int(rt::len(&v_name)?), &V::int(rt::len(&rt::index(&v_best, &V::Int(0))?)?))?) {
                v_best = V::tuple(vec![v_name.clone(), v_grams.clone()]);
            }
        }
    }
    return Ok(v_best.clone());
}
static SIG__food_named: rt::Sig = rt::Sig { name: "_food_named", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// A cook's weight and cups of the same ingredient, converted either way.
///
/// "how many cups is 200 g of flour" and "1.5 cups of flour in grams" both need the
/// ingredient's weight per cup, which is the one thing a plain volume cannot give.
pub fn _named_ingredient(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_mentions = a[1].clone();
    let mut v_measured = a[2].clone();
    let mut v_food = V::Undef;
    let mut v_food_name = V::Undef;
    let mut v_grams_per_cup = V::Undef;
    let mut v_said_food = V::Undef;
    let mut v_wanted = V::Undef;
    let mut v_value = V::Undef;
    let mut v_family = V::Undef;
    let mut v_unit = V::Undef;
    let mut v__ = V::Undef;
    let mut v_grams = V::Undef;
    let mut v_source = V::Undef;
    let mut v_wanted_mass = V::Undef;
    let mut v_target = V::Undef;
    let mut v_amount = V::Undef;
    let mut v_said = V::Undef;
    v_food = self::_food_named(&[v_clean.clone()])?;
    if !rt::truthy(&v_food) {
        return Ok(V::None);
    }
    let w584 = v_food.clone();
    let u584 = rt::unpack(&w584, 2)?;
    v_food_name = u584[0].clone();
    v_grams_per_cup = u584[1].clone();
    v_said_food = rt::method(&rt::g(n::G_AS_KITCHEN_SAYS), "get", &[v_food_name.clone(), v_food_name.clone()], &[])?;
    v_wanted = V::list({ let mut l585: Vec<V> = Vec::new();
    for x586 in rt::iter(&v_mentions)? {
    let u587 = rt::unpack(&x586, 4)?;
    let v__ = u587[0].clone();
    let v__ = u587[1].clone();
    let v_family = u587[2].clone();
    let v_unit = u587[3].clone();
    if !rt::contains(&rt::g(n::G__SHARE_OF_CUP), &v_unit)? { continue; }
    l585.push(v_unit.clone());
    }
l585 });
    if !rt::truthy(&v_wanted) {
        return Ok(V::None);
    }
    'l589: for x588 in rt::iter(&v_measured)? {
        let w590 = x588;
        let u590 = rt::unpack(&w590, 4)?;
        v_value = u590[0].clone();
        v_family = u590[1].clone();
        v_unit = u590[2].clone();
        v__ = u590[3].clone();
        if rt::contains(&rt::g(n::G__SHARE_OF_CUP), &v_unit)? {
            v_grams = rt::mul(&rt::mul(&v_value, &v_grams_per_cup)?, &rt::index(&rt::g(n::G__SHARE_OF_CUP), &v_unit)?)?;
            v_source = rt::add(&self::_amount_phrase(&[v_value.clone(), v_unit.clone()])?, &{ let mut s591 = String::new(); s591.push_str(" of "); rt::push_str(&mut s591, &v_said_food); V::from(s591) })?;
            v_source = rt::add(&rt::method(&rt::index(&v_source, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_source, &V::Int(1), &V::None, &V::None)?)?;
            v_wanted_mass = V::list({ let mut l592: Vec<V> = Vec::new();
            for x593 in rt::iter(&v_mentions)? {
            let u594 = rt::unpack(&x593, 4)?;
            let v__ = u594[0].clone();
            let v__ = u594[1].clone();
            let v_fam = u594[2].clone();
            let v_u = u594[3].clone();
            if !rt::eq_str(&v_fam, "mass") { continue; }
            l592.push(v_u.clone());
            }
l592 });
            if !rt::truthy(&v_wanted_mass) {
                continue 'l589;
            }
            v_target = rt::index(&v_wanted_mass, &V::Int(0))?;
            if rt::contains(&rt::g(n::G__SHARE_OF_CUP), &v_target)? {
                continue 'l589;
            }
            v_amount = rt::div(&v_grams, &self::_factor(&[rt::k(K + 29 /* mass */).clone(), v_target.clone()])?)?;
            v_said = if rt::eq_str(&v_target, "g") { self::_grams(&[v_amount.clone()])? } else { self::_fmt(&[v_amount.clone()])? };
            return Ok({ let mut s595 = String::new(); rt::push_str(&mut s595, &v_source); s595.push_str(" is about "); rt::push_str(&mut s595, &v_said); s595.push_str(" "); rt::push_str(&mut s595, &rt::index(&rt::g(n::G_SAID), &v_target)?); s595.push_str("."); V::from(s595) });
        }
        if rt::eq_str(&v_family, "mass") {
            v_grams = rt::mul(&v_value, &self::_factor(&[rt::k(K + 29 /* mass */).clone(), v_unit.clone()])?)?;
            v_target = rt::index(&v_wanted, &V::Int(0))?;
            v_amount = rt::div(&v_grams, &rt::mul(&v_grams_per_cup, &rt::index(&rt::g(n::G__SHARE_OF_CUP), &v_target)?)?)?;
            v_source = rt::add(&self::_amount_phrase(&[v_value.clone(), v_unit.clone()])?, &{ let mut s596 = String::new(); s596.push_str(" of "); rt::push_str(&mut s596, &v_said_food); V::from(s596) })?;
            v_source = rt::add(&rt::method(&rt::index(&v_source, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_source, &V::Int(1), &V::None, &V::None)?)?;
            return Ok({ let mut s597 = String::new(); rt::push_str(&mut s597, &v_source); s597.push_str(" is about "); rt::push_str(&mut s597, &self::_cups_phrase(&[v_amount.clone(), v_target.clone(), V::Bool(true)])?); s597.push_str("."); V::from(s597) });
        }
    }
    return Ok(V::None);
}
static SIG__named_ingredient: rt::Sig = rt::Sig { name: "_named_ingredient", params: &["clean", "mentions", "measured"], positional: 3, vararg: false, kwarg: false };

/// The words a cook counts more than one of: "onions", "cloves of garlic".
pub fn _plural_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_name = a[0].clone();
    let mut v_head = V::Undef;
    let mut v__ = V::Undef;
    let mut v_tail = V::Undef;
    let w598 = rt::method(&v_name, "partition", &[rt::k(K + 70 /*   */).clone()], &[])?;
    let u598 = rt::unpack(&w598, 3)?;
    v_head = u598[0].clone();
    v__ = u598[1].clone();
    v_tail = u598[2].clone();
    if (rt::truthy(&rt::method(&v_head, "endswith", &[rt::k(K + 12 /* y */).clone()], &[])?) && rt::gt(&V::int(rt::len(&v_head)?), &V::Int(1))? && !rt::contains(rt::k(K + 9 /* aeiou */), &rt::index(&v_head, &V::Int(-2))?)?) {
        v_head = rt::add(&rt::slice(&v_head, &V::None, &V::Int(-1), &V::None)?, rt::k(K + 13 /* ies */))?;
    } else {
        if rt::truthy(&rt::method(&v_head, "endswith", &[rt::k(K + 14).clone()], &[])?) {
            let z599 = rt::k(K + 15 /* es */).clone();
            rt::iadd(&mut v_head, &z599)?;
        } else {
            let z600 = rt::k(K + 2 /* s */).clone();
            rt::iadd(&mut v_head, &z600)?;
        }
    }
    return Ok(rt::add(&v_head, &if rt::truthy(&v_tail) { rt::add(rt::k(K + 70 /*   */), &v_tail)? } else { rt::k(K + 24 /*  */).clone() })?);
}
static SIG__plural_of: rt::Sig = rt::Sig { name: "_plural_of", params: &["name"], positional: 1, vararg: false, kwarg: false };

/// The piece with its article: "an egg", "a banana".
pub fn _a(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_name = a[0].clone();
    return Ok(rt::add(&if rt::contains(rt::k(K + 9 /* aeiou */), &rt::index(&v_name, &V::Int(0))?)? { rt::k(K + 193 /* an  */).clone() } else { rt::k(K + 140 /* a  */).clone() }, &v_name)?);
}
static SIG__a: rt::Sig = rt::Sig { name: "_a", params: &["name"], positional: 1, vararg: false, kwarg: false };

/// How many the line counts: "an" is one, "half a" is a half, "a quarter of" a quarter.
pub fn _counted_as(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_fractions = V::Undef;
    let mut v_whole_and_a_half = V::Undef;
    v_word = rt::method(rt::k(K + 70 /*   */), "join", &[rt::split(&rt::method(&v_word, "replace", &[rt::k(K + 178 /* - */).clone(), rt::k(K + 70 /*   */).clone()], &[])?)?], &[])?;
    v_fractions = { let mut d601 = rt::Dict::default();
rt::dict_put(&mut d601, rt::k(K + 61 /* half */).clone(), V::Float(0.5))?;
rt::dict_put(&mut d601, rt::k(K + 241 /* a half */).clone(), V::Float(0.5))?;
rt::dict_put(&mut d601, rt::k(K + 242 /* quarter */).clone(), V::Float(0.25))?;
rt::dict_put(&mut d601, rt::k(K + 243 /* a quarter */).clone(), V::Float(0.25))?;
rt::dict_put(&mut d601, rt::k(K + 244 /* three quarters */).clone(), V::Float(0.75))?;
rt::dict_put(&mut d601, rt::k(K + 163 /* a third */).clone(), rt::div(&V::Int(1), &V::Int(3))?)?;
rt::dict_put(&mut d601, rt::k(K + 164 /* two thirds */).clone(), rt::div(&V::Int(2), &V::Int(3))?)?;
V::dict(d601) };
    if rt::contains(&v_fractions, &v_word)? {
        return Ok(rt::index(&v_fractions, &v_word)?);
    }
    v_whole_and_a_half = rt::b(B::re_fullmatch, &[rt::k(K + 245 /* (one|two|three|four) and a half */).clone(), v_word.clone()], &[])?;
    if rt::truthy(&v_whole_and_a_half) {
        return Ok(rt::add(&rt::index(&rt::g(n::G__SAID_WHOLE), &rt::method(&v_whole_and_a_half, "group", &[V::Int(1)], &[])?)?, &V::Float(0.5))?);
    }
    if rt::truthy(&rt::b(B::re_fullmatch, &[rt::k(K + 155 /* \\d+(?:\\.\\d+)? */).clone(), v_word.clone()], &[])?) {
        return Ok(if rt::contains(&v_word, rt::k(K + 21 /* . */))? { rt::b(B::float, &[v_word.clone()], &[])? } else { rt::b(B::int, &[v_word.clone()], &[])? });
    }
    return Ok(rt::index(&rt::g(n::G__SAID_WHOLE), &v_word)?);
}
static SIG__counted_as: rt::Sig = rt::Sig { name: "_counted_as", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The piece this line counts, and what one of it weighs: (name, grams, count) or None.
///
/// Only a counted piece is a piece. "how many grams of pepper" is a spoonful of pepper, not
/// a pepper, so the word has to follow a count ("a pepper", "2 onions"); and a tin, a jar or
/// a loaf is not the thing loose, so those lines are left alone.
pub fn _piece_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_best = V::Undef;
    let mut v_name = V::Undef;
    let mut v_grams = V::Undef;
    let mut v_words = V::Undef;
    let mut v_match = V::Undef;
    let mut v_counted = V::Undef;
    if rt::truthy(&rt::method(&rt::g(n::G__UNCOUNTED), "search", &[rt::method(&rt::g(n::G__WHOLE_THING), "sub", &[rt::k(K + 24 /*  */).clone(), v_clean.clone()], &[])?], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__MEASURE_AFTER_PIECE), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    v_best = V::None;
    'l603: for x602 in rt::iter(&rt::g(n::G_PIECE_GRAMS))? {
        let w604 = x602;
        let u604 = rt::unpack(&w604, 2)?;
        v_name = u604[0].clone();
        v_grams = u604[1].clone();
        'l606: for x605 in rt::iter(&V::tuple(vec![v_name.clone(), self::_plural_of(&[v_name.clone()])?]))? {
            v_words = x605;
            v_match = rt::b(B::re_search, &[{ let mut s607 = String::new(); s607.push_str("(?<![\\w.])"); rt::push_str(&mut s607, &rt::b(B::re_escape, &[v_words.clone()], &[])?); s607.push_str("(?![\\w])(?=\\s*(?:$|[,?]|of\\b|weigh|weighs|weighed|about|in grams?|in g\\b|to grams|is\\b))"); V::from(s607) }, v_clean.clone()], &[])?;
            if !rt::truthy(&v_match) {
                continue 'l606;
            }
            v_counted = rt::method(&rt::g(n::G__COUNT), "search", &[rt::slice(&v_clean, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?], &[])?;
            if !rt::truthy(&v_counted) {
                continue 'l606;
            }
            if (rt::is_none(&v_best) || rt::gt(&V::int(rt::len(&v_name)?), &V::int(rt::len(&rt::index(&v_best, &V::Int(0))?)?))?) {
                v_best = V::tuple(vec![v_name.clone(), v_grams.clone(), self::_counted_as(&[rt::method(&v_counted, "group", &[V::Int(1)], &[])?])?]);
            }
        }
    }
    return Ok(v_best.clone());
}
static SIG__piece_named: rt::Sig = rt::Sig { name: "_piece_named", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// What one of a food weighs, when the line counts pieces instead of naming a measure.
///
/// "how many grams in an egg", "how much does an onion weigh", "2 onions in grams": the
/// weight is the food's own, so it comes from the same kind of table as a cup's weight.
/// A line that already converts a measure ("how many grams in a pound of bananas") is a
/// conversion, and is left to the code below.
pub fn _piece_weight(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_piece = V::Undef;
    let mut v_start = V::Undef;
    let mut v__end = V::Undef;
    let mut v__family = V::Undef;
    let mut v__unit = V::Undef;
    let mut v_name = V::Undef;
    let mut v_grams = V::Undef;
    let mut v_count = V::Undef;
    let mut v_amount = V::Undef;
    let mut v_said = V::Undef;
    let mut v_plural = V::Undef;
    if !rt::truthy(&self::_asks_for_weight(&[v_clean.clone()])?) {
        return Ok(V::None);
    }
    v_piece = self::_piece_named(&[v_clean.clone()])?;
    if !rt::truthy(&v_piece) {
        return Ok(V::None);
    }
    'l609: for x608 in rt::iter(&self::_mentions(&[v_clean.clone()])?)? {
        let w610 = x608;
        let u610 = rt::unpack(&w610, 4)?;
        v_start = u610[0].clone();
        v__end = u610[1].clone();
        v__family = u610[2].clone();
        v__unit = u610[3].clone();
        if !rt::is_none(&self::_number_before(&[v_clean.clone(), v_start.clone()])?) {
            return Ok(V::None);
        }
    }
    let w611 = v_piece.clone();
    let u611 = rt::unpack(&w611, 3)?;
    v_name = u611[0].clone();
    v_grams = u611[1].clone();
    v_count = u611[2].clone();
    v_amount = self::_mass_of(&[rt::mul(&v_grams, &v_count)?])?;
    if rt::eq(&v_count, &V::Int(1)) {
        return Ok({ let mut s612 = String::new(); rt::push_str(&mut s612, &rt::method(&self::_a(&[v_name.clone()])?, "capitalize", &[], &[])?); s612.push_str(" is about "); rt::push_str(&mut s612, &v_amount); s612.push_str("."); V::from(s612) });
    }
    let w613 = self::_count_phrase(&[v_count.clone()])?;
    let u613 = rt::unpack(&w613, 2)?;
    v_said = u613[0].clone();
    v_plural = u613[1].clone();
    if !rt::truthy(&v_plural) {
        return Ok({ let mut s614 = String::new(); rt::push_str(&mut s614, &v_said); s614.push_str(" "); rt::push_str(&mut s614, &self::_a(&[v_name.clone()])?); s614.push_str(" is about "); rt::push_str(&mut s614, &v_amount); s614.push_str("."); V::from(s614) });
    }
    return Ok({ let mut s615 = String::new(); rt::push_str(&mut s615, &v_said); s615.push_str(" "); rt::push_str(&mut s615, &self::_plural_of(&[v_name.clone()])?); s615.push_str(" weigh about "); rt::push_str(&mut s615, &v_amount); s615.push_str("."); V::from(s615) });
}
static SIG__piece_weight: rt::Sig = rt::Sig { name: "_piece_weight", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// How the amount is said, and whether the food is plural: ("Half", False), ("Two", True).
pub fn _count_phrase(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_count = a[0].clone();
    let mut v_fractions = V::Undef;
    let mut v_share = V::Undef;
    let mut v_said = V::Undef;
    let mut v_whole = V::Undef;
    let mut v_word = V::Undef;
    v_fractions = { let mut d616 = rt::Dict::default();
rt::dict_put(&mut d616, V::Float(0.25), rt::k(K + 246 /* A quarter of */).clone())?;
rt::dict_put(&mut d616, rt::div(&V::Int(1), &V::Int(3))?, rt::k(K + 247 /* A third of */).clone())?;
rt::dict_put(&mut d616, V::Float(0.5), rt::k(K + 248 /* Half */).clone())?;
rt::dict_put(&mut d616, rt::div(&V::Int(2), &V::Int(3))?, rt::k(K + 249 /* Two thirds of */).clone())?;
rt::dict_put(&mut d616, V::Float(0.75), rt::k(K + 250 /* Three quarters of */).clone())?;
V::dict(d616) };
    'l618: for x617 in rt::iter(&rt::method(&v_fractions, "items", &[], &[])?)? {
        let w619 = x617;
        let u619 = rt::unpack(&w619, 2)?;
        v_share = u619[0].clone();
        v_said = u619[1].clone();
        if rt::lt(&rt::b(B::abs, &[rt::sub(&v_count, &v_share)?], &[])?, &V::Float(0.01))? {
            return Ok(V::tuple(vec![v_said.clone(), V::Bool(false)]));
        }
    }
    if !rt::eq(&v_count, &rt::b(B::int, &[v_count.clone()], &[])?) {
        v_whole = rt::b(B::int, &[v_count.clone()], &[])?;
        v_word = if rt::eq(&v_whole, &V::Int(1)) { rt::k(K + 251 /* One */).clone() } else { rt::method(&rt::g(n::G__SAID_COUNT), "get", &[v_whole.clone(), self::_fmt(&[v_whole.clone()])?], &[])? };
        return Ok(V::tuple(vec![{ let mut s620 = String::new(); rt::push_str(&mut s620, &v_word); s620.push_str(" and a half"); V::from(s620) }, V::Bool(true)]));
    }
    if rt::contains(&rt::g(n::G__SAID_COUNT), &v_count)? {
        return Ok(V::tuple(vec![rt::index(&rt::g(n::G__SAID_COUNT), &v_count)?, V::Bool(true)]));
    }
    return Ok(V::tuple(vec![self::_fmt(&[v_count.clone()])?, V::Bool(true)]));
}
static SIG__count_phrase: rt::Sig = rt::Sig { name: "_count_phrase", params: &["count"], positional: 1, vararg: false, kwarg: false };

/// The unit a short phrase names ("grams", "cups of flour"), or None.
pub fn _named_unit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_best = V::Undef;
    let mut v_match = V::Undef;
    v_best = V::None;
    'l622: for x621 in rt::iter(&rt::method(&rt::g(n::G__UNIT_WORD), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x621;
        if (rt::is_none(&v_best) || rt::gt(&V::int(rt::len(&rt::method(&v_match, "group", &[V::Int(0)], &[])?)?), &rt::index(&v_best, &V::Int(2))?)?) {
            v_best = rt::add(&rt::index(&rt::g(n::G__NAMES), &rt::method(&v_match, "group", &[V::Int(0)], &[])?)?, &V::tuple(vec![V::int(rt::len(&rt::method(&v_match, "group", &[V::Int(0)], &[])?)?)]))?;
        }
    }
    return Ok(if rt::truthy(&v_best) { V::tuple(vec![rt::index(&v_best, &V::Int(0))?, rt::index(&v_best, &V::Int(1))?]) } else { V::None });
}
static SIG__named_unit: rt::Sig = rt::Sig { name: "_named_unit", params: &["text"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_UNITS, rt::k(K + 252).clone());
    rt::gset(n::G_SYSTEM, rt::k(K + 253).clone());
    rt::gset(n::G_SAID, rt::k(K + 254).clone());
    rt::gset(n::G_SAID_ONE, rt::k(K + 255).clone());
    rt::gset(n::G_GRAMS_PER_CUP, rt::k(K + 256).clone());
    rt::gset(n::G_GRAMS_PER_TSP, rt::k(K + 257).clone());
    rt::gset(n::G_PIECE_GRAMS, rt::k(K + 258).clone());
    rt::gset(n::G__WHOLE_PIECE, V::tuple({ let mut l623: Vec<V> = Vec::new();
    for x624 in rt::iter(&rt::g_checked(n::G_PIECE_GRAMS, "PIECE_GRAMS")?)? {
    let u625 = rt::unpack(&x624, 2)?;
    let v_name = u625[0].clone();
    let v__grams = u625[1].clone();
    if !rt::contains(&v_name, rt::k(K + 216 /*  of  */))? { continue; }
    l623.push(v_name.clone());
    }
l623 }));
    rt::gset(n::G__DISH_AFTER, rt::pattern(rt::k(K + 259), &V::Int(0))?);
    rt::gset(n::G__MEASURE_AFTER_PIECE, rt::pattern(rt::k(K + 260), &V::Int(0))?);
    rt::gset(n::G__WHOLE_THING, rt::pattern(rt::k(K + 261 /* \\b(?:heads?|bunch(?:es)?|punnets?)\\s+of\\s+ */), &V::Int(0))?);
    rt::gset(n::G__UNCOUNTED, rt::pattern(rt::k(K + 262), &V::Int(0))?);
    rt::gset(n::G__COUNT, rt::pattern(rt::k(K + 263), &V::Int(0))?);
    rt::gset(n::G_AS_KITCHEN_SAYS, rt::k(K + 264).clone());
    rt::gset(n::G__COMPONENT, rt::pattern(rt::k(K + 265), &V::Int(0))?);
    rt::gset(n::G__WEIGH, rt::pattern(rt::k(K + 266 /* \\b(?:weigh|weighs|weight|heavy|heavier)\\b */), &V::Int(0))?);
    rt::gset(n::G__COMPONENT_MEASURED, rt::pattern(rt::k(K + 267), &V::Int(0))?);
    rt::gset(n::G__the_component_is_the_whole_measure, rt::def(&SIG__the_component_is_the_whole_measure, vec![], self::_the_component_is_the_whole_measure));
    rt::gset(n::G__DRY_IN_A_MEASURE, rt::pattern(rt::k(K + 268), &V::Int(0))?);
    rt::gset(n::G__the_thing_measured_by_itself, rt::def(&SIG__the_thing_measured_by_itself, vec![], self::_the_thing_measured_by_itself));
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_OBJECT_GRAMS, rt::k(K + 269).clone());
    rt::gset(n::G__COUNTED_THING, rt::pattern(rt::k(K + 270), &V::Int(0))?);
    rt::gset(n::G__object_weight, rt::def(&SIG__object_weight, vec![], self::_object_weight));
    rt::gset(n::G__many, rt::def(&SIG__many, vec![], self::_many));
    rt::gset(n::G__kilos, rt::def(&SIG__kilos, vec![], self::_kilos));
    rt::gset(n::G__SHARE_OF_CUP, { let mut d626 = rt::Dict::default();
rt::dict_put(&mut d626, rt::k(K + 4 /* cup */).clone(), V::Float(1.0))?;
rt::dict_put(&mut d626, rt::k(K + 135 /* tbsp */).clone(), rt::div(&V::Int(1), &V::Int(16))?)?;
rt::dict_put(&mut d626, rt::k(K + 137 /* tsp */).clone(), rt::div(&V::Int(1), &V::Int(48))?)?;
V::dict(d626) });
    rt::gset(n::G_GAS_OVEN, rt::k(K + 271).clone());
    rt::gset(n::G_FAN_COOLER, V::Int(20));
    rt::gset(n::G__NO_PLURAL, rt::k(K + 272).clone());
    rt::gset(n::G__build, rt::def(&SIG__build, vec![], self::_build));
    let w627 = self::_build(&[])?;
    let u627 = rt::unpack(&w627, 2)?;
    rt::gset(n::G__NAMES, u627[0].clone());
    rt::gset(n::G__UNIT_WORD, u627[1].clone());
    rt::gset(n::G__NUMBER, rt::pattern(rt::k(K + 273 /* (?<![\\w.])(\\d[\\d,]*(?:\\.\\d+)?|a|an|one)(?![\\w]) */), &V::Int(0))?);
    rt::gset(n::G__TARGET, rt::pattern(rt::k(K + 274 /* (?:to|in|into|as|->|=)\\s*$ */), &V::Int(0))?);
    rt::gset(n::G__SAY_K, rt::pattern(rt::k(K + 275 /* (\\d)\\s*k\\b */), &V::Int(0))?);
    rt::gset(n::G__JOINED, rt::pattern(rt::k(K + 276), &V::Int(0))?);
    rt::gset(n::G__FRACTION, { let mut d628 = rt::Dict::default();
rt::dict_put(&mut d628, rt::k(K + 277).clone(), V::Float(0.25))?;
rt::dict_put(&mut d628, rt::k(K + 278).clone(), V::Float(0.5))?;
rt::dict_put(&mut d628, rt::k(K + 279).clone(), V::Float(0.75))?;
rt::dict_put(&mut d628, rt::k(K + 280).clone(), rt::div(&V::Int(1), &V::Int(3))?)?;
rt::dict_put(&mut d628, rt::k(K + 281).clone(), rt::div(&V::Int(2), &V::Int(3))?)?;
V::dict(d628) });
    rt::gset(n::G__SLASH, rt::pattern(rt::k(K + 282), &V::Int(0))?);
    rt::gset(n::G__AND_A_HALF, rt::pattern(rt::k(K + 283 /* (?<![\\w.])(\\d|one|two|three|four|five)\\s+and\\s+a\\s+half\\b */), &V::Int(0))?);
    rt::gset(n::G__SAID_WHOLE, rt::k(K + 284).clone());
    rt::gset(n::G__UNIT_AND_A_HALF, rt::pattern(rt::k(K + 285), &V::Int(0))?);
    rt::gset(n::G__MIXED, rt::pattern(rt::k(K + 286), &V::Int(0))?);
    rt::gset(n::G__WORD_FRACTION, V::tuple(vec![V::tuple(vec![rt::pattern(rt::k(K + 287 /* \\bthree[\\s-]quarters?(?:\\s+of)?(?:\\s+an?)?\\b */), &V::Int(0))?, rt::k(K + 288 /* 0.75 */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 289 /* \\btwo[\\s-]thirds?(?:\\s+of)?(?:\\s+an?)?\\b */), &V::Int(0))?, rt::k(K + 290 /* 0.67 */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 291 /* \\b(?:one|an?)[\\s-]third(?:\\s+of)?(?:\\s+an?)?\\b */), &V::Int(0))?, rt::k(K + 292 /* 0.33 */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 293 /* \\bhalf(?:\\s+of)?(?:\\s+an?)?\\b */), &V::Int(0))?, rt::k(K + 294 /* 0.5 */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 295 /* \\ban?\\s+quarter(?:\\s+of)?(?:\\s+an?)?\\b */), &V::Int(0))?, rt::k(K + 296 /* 0.25 */).clone()])]));
    rt::gset(n::G__factor, rt::def(&SIG__factor, vec![], self::_factor));
    rt::gset(n::G__words, rt::def(&SIG__words, vec![], self::_words));
    rt::gset(n::G__grams, rt::def(&SIG__grams, vec![], self::_grams));
    rt::gset(n::G__fmt, rt::def(&SIG__fmt, vec![], self::_fmt));
    rt::gset(n::G__value, rt::def(&SIG__value, vec![], self::_value));
    rt::gset(n::G__mentions, rt::def(&SIG__mentions, vec![], self::_mentions));
    rt::gset(n::G__number_before, rt::def(&SIG__number_before, vec![], self::_number_before));
    rt::gset(n::G__say, rt::def(&SIG__say, vec![V::Undef, V::Undef, V::None], self::_say));
    rt::gset(n::G__SPLIT, rt::k(K + 297).clone());
    rt::gset(n::G__split_time, rt::def(&SIG__split_time, vec![], self::_split_time));
    rt::gset(n::G__sentence, rt::def(&SIG__sentence, vec![V::Undef, V::Undef, V::Undef, V::Undef, V::Bool(false)], self::_sentence));
    rt::gset(n::G__temperature, rt::def(&SIG__temperature, vec![], self::_temperature));
    rt::gset(n::G__C_ASKS, rt::pattern(rt::k(K + 298 /* \\bcelsius|\\bcentigrade|\\bdegrees? c\\b|°c\\b|\\bc\\b */), &V::Int(0))?);
    rt::gset(n::G__F_ASKS, rt::pattern(rt::k(K + 299 /* \\bfahrenheit|\\bdegrees? f\\b|°f\\b|\\bf\\b */), &V::Int(0))?);
    rt::gset(n::G__BARE_TEMPERATURE, rt::pattern(rt::k(K + 300), &V::Int(0))?);
    rt::gset(n::G__temperature_rule, rt::def(&SIG__temperature_rule, vec![], self::_temperature_rule));
    rt::gset(n::G__mark_for, rt::def(&SIG__mark_for, vec![], self::_mark_for));
    rt::gset(n::G__oven, rt::def(&SIG__oven, vec![], self::_oven));
    rt::gset(n::G__butter, rt::def(&SIG__butter, vec![], self::_butter));
    rt::gset(n::G_PACK_GRAMS, rt::k(K + 301).clone());
    rt::gset(n::G_PACK_DRAINED, rt::k(K + 302).clone());
    rt::gset(n::G_PACK_IN_ML, rt::k(K + 303).clone());
    rt::gset(n::G__PACK_WORD, rt::pattern(rt::k(K + 304), &V::Int(0))?);
    rt::gset(n::G__PACK_ASK, rt::pattern(rt::k(K + 305), &V::Int(0))?);
    rt::gset(n::G__pack, rt::def(&SIG__pack, vec![], self::_pack));
    rt::gset(n::G__COUNT_ASK, rt::pattern(rt::k(K + 306), &V::Int(0))?);
    rt::gset(n::G_COUNTED_PACKS, rt::k(K + 307).clone());
    rt::gset(n::G__COUNT_CONTENT, rt::k(K + 308).clone());
    rt::gset(n::G__NOT_A_COUNT, rt::pattern(rt::k(K + 309), &V::Int(0))?);
    rt::gset(n::G__singular, rt::def(&SIG__singular, vec![], self::_singular));
    rt::gset(n::G__table_grams, rt::def(&SIG__table_grams, vec![], self::_table_grams));
    rt::gset(n::G__pack_count, rt::def(&SIG__pack_count, vec![], self::_pack_count));
    rt::gset(n::G_LOOSE, rt::k(K + 310).clone());
    rt::gset(n::G__LOOSE_ASK, rt::pattern(rt::k(K + 311), &V::Int(0))?);
    rt::gset(n::G__LOOSE_NOT, rt::pattern(rt::k(K + 312), &V::Int(0))?);
    rt::gset(n::G__IN_A_VESSEL, rt::pattern(rt::k(K + 313), &V::Int(0))?);
    rt::gset(n::G__VESSEL_ML, rt::k(K + 314).clone());
    rt::gset(n::G__in_a_vessel, rt::def(&SIG__in_a_vessel, vec![], self::_in_a_vessel));
    rt::gset(n::G__loose, rt::def(&SIG__loose, vec![], self::_loose));
    rt::gset(n::G_LIQUID_GRAMS_LITRE, rt::k(K + 315).clone());
    rt::gset(n::G__PER_CUP, rt::pattern(rt::k(K + 316), &V::Int(0))?);
    rt::gset(n::G__liquid_weight, rt::def(&SIG__liquid_weight, vec![], self::_liquid_weight));
    rt::gset(n::G__mass_said, rt::def(&SIG__mass_said, vec![], self::_mass_said));
    rt::gset(n::G_BIRD_GRAMS, V::Int(500));
    rt::gset(n::G__BIRDS, rt::k(K + 317).clone());
    rt::gset(n::G_MADE_NOT_MEASURED, rt::b(B::frozenset, &[rt::k(K + 318).clone()], &[])?);
    Ok(())
}

fn init_2() -> R<()> {
    rt::gset(n::G_PER_PERSON, V::tuple({ let mut i629: Vec<V> = Vec::new();
i629.push(rt::k(K + 319).clone());
i629.push(rt::k(K + 320).clone());
i629.push(rt::k(K + 321).clone());
i629.push(rt::k(K + 322).clone());
i629.push(rt::k(K + 323).clone());
i629.push(rt::k(K + 324).clone());
i629.push(rt::k(K + 325).clone());
i629.push(V::tuple(vec![rt::k(K + 326).clone(), rt::g_checked(n::G_BIRD_GRAMS, "BIRD_GRAMS")?, rt::k(K + 91 /* g */).clone(), rt::k(K + 327 /* turkey */).clone()]));
i629.push(V::tuple(vec![rt::k(K + 328).clone(), rt::g_checked(n::G_BIRD_GRAMS, "BIRD_GRAMS")?, rt::k(K + 91 /* g */).clone(), rt::k(K + 329 /* duck */).clone()]));
i629.push(V::tuple(vec![rt::k(K + 330).clone(), rt::g_checked(n::G_BIRD_GRAMS, "BIRD_GRAMS")?, rt::k(K + 91 /* g */).clone(), rt::k(K + 331 /* goose */).clone()]));
i629.push(rt::k(K + 332).clone());
i629.push(rt::k(K + 333).clone());
i629.push(rt::k(K + 334).clone());
i629.push(rt::k(K + 335).clone());
i629.push(rt::k(K + 336).clone());
i629.push(rt::k(K + 337).clone());
i629.push(rt::k(K + 338).clone());
i629.push(rt::k(K + 339).clone());
i629.push(rt::k(K + 340).clone());
i629.push(rt::k(K + 341).clone());
i629.push(rt::k(K + 342).clone());
i629.push(rt::k(K + 343).clone());
i629.push(rt::k(K + 344).clone());
i629.push(rt::k(K + 345).clone());
i629.push(rt::k(K + 346).clone());
i629.push(rt::k(K + 347).clone());
i629.push(rt::k(K + 348).clone());
i629.push(rt::k(K + 349).clone());
i629.push(rt::k(K + 350).clone());
i629.push(rt::k(K + 351).clone());
i629.push(rt::k(K + 352).clone());
i629.push(rt::k(K + 353).clone());
i629.push(rt::k(K + 354).clone());
i629.push(rt::k(K + 355).clone());
i629.push(rt::k(K + 356).clone());
i629.push(rt::k(K + 357).clone());
i629.push(rt::k(K + 358).clone());
i629.push(rt::k(K + 359).clone());
i629.push(rt::k(K + 360).clone());
i629.push(rt::k(K + 361).clone());
i629.push(rt::k(K + 362).clone());
i629.push(rt::k(K + 363).clone());
i629.push(rt::k(K + 364).clone());
i629.push(rt::k(K + 365).clone());
i629.push(rt::k(K + 366).clone());
i629.push(rt::k(K + 367).clone()); i629 }));
    rt::gset(n::G_PER_PERSON_WHEN_COUNTED, rt::k(K + 368).clone());
    rt::gset(n::G_DISHES_FOR_A_TABLE, rt::k(K + 369).clone());
    rt::gset(n::G__TIN_FOR, V::Int(4));
    rt::gset(n::G__CHILLI_THE_VEGETABLE, rt::pattern(rt::k(K + 370), &V::Int(0))?);
    rt::gset(n::G__A_DISH_PART, rt::pattern(rt::k(K + 371), &V::Int(0))?);
    rt::gset(n::G__A_TIME_IS_THE_ASK, rt::pattern(rt::k(K + 372), &V::Int(0))?);
    rt::gset(n::G__a_dish_for_a_table, rt::def(&SIG__a_dish_for_a_table, vec![], self::_a_dish_for_a_table));
    rt::gset(n::G__an_allowance, rt::def(&SIG__an_allowance, vec![], self::_an_allowance));
    rt::gset(n::G__a_weight, rt::def(&SIG__a_weight, vec![], self::_a_weight));
    rt::gset(n::G__CONTAINER, rt::pattern(rt::k(K + 373), &V::Int(0))?);
    rt::gset(n::G__AN_ASK, rt::pattern(rt::k(K + 100 /* \\bhow (?:much|many|big|large)\\b|\\bwhat size\\b */), &V::Int(0))?);
    rt::gset(n::G_CORRECTING, rt::pattern(rt::k(K + 374), &V::Int(2))?);
    rt::gset(n::G__PEOPLE_WORD, rt::pattern(rt::k(K + 375), &V::Int(0))?);
    rt::gset(n::G__BARE_FOR_COUNT, rt::pattern(rt::k(K + 376), &V::Int(0))?);
    rt::gset(n::G__NOT_A_TABLE_BEFORE, rt::b(B::frozenset, &[rt::k(K + 377).clone()], &[])?);
    rt::gset(n::G_NOT_A_TABLE, rt::k(K + 378).clone());
    rt::gset(n::G__PEOPLE_COUNT, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 379), &rt::g_checked(n::G_NOT_A_TABLE, "NOT_A_TABLE")?)?, rt::k(K + 380))?, &rt::g_checked(n::G_NOT_A_TABLE, "NOT_A_TABLE")?)?, rt::k(K + 381))?, &V::Int(0))?);
    rt::gset(n::G__PORTION_AVOID, rt::pattern(rt::k(K + 382), &V::Int(0))?);
    rt::gset(n::G__BAKING_PORTION, rt::pattern(rt::k(K + 383), &V::Int(0))?);
    rt::gset(n::G__PORTION_COUNT, rt::pattern(rt::k(K + 384), &V::Int(0))?);
    rt::gset(n::G__PORTION_WORD, rt::pattern(rt::k(K + 385 /* \\bportions?\\b|\\bservings?\\b */), &V::Int(0))?);
    rt::gset(n::G__SAID_PEOPLE, rt::k(K + 386).clone());
    rt::gset(n::G__PEOPLE_VALUE, rt::k(K + 387).clone());
    rt::gset(n::G__TABLE_GROUPS, rt::pattern(rt::k(K + 388), &V::Int(2))?);
    rt::gset(n::G__GROUP_VALUE, rt::b(B::dict, &[rt::g_checked(n::G__PEOPLE_VALUE, "_PEOPLE_VALUE")?], &{ let mut w630: Vec<(&'static str, V)> = Vec::new(); w630.extend(rt::keywords(&rt::k(K + 389).clone())?); w630 })?);
    rt::gset(n::G_people_in_groups, rt::def(&SIG_people_in_groups, vec![], self::people_in_groups));
    rt::gset(n::G__people_asked, rt::def(&SIG__people_asked, vec![], self::_people_asked));
    rt::gset(n::G__people_before, rt::def(&SIG__people_before, vec![V::Undef, V::Bool(false), V::Bool(false)], self::_people_before));
    rt::gset(n::G__a_count_that_still_stands, rt::def(&SIG__a_count_that_still_stands, vec![], self::_a_count_that_still_stands));
    rt::gset(n::G__A_FIGURE, rt::pattern(&rt::add(rt::k(K + 390), &rt::g_checked(n::G_NOT_A_TABLE, "NOT_A_TABLE")?)?, &V::Int(0))?);
    rt::gset(n::G__A_CLOCK, rt::pattern(rt::k(K + 391), &V::Int(0))?);
    rt::gset(n::G__a_corrected_figure, rt::def(&SIG__a_corrected_figure, vec![], self::_a_corrected_figure));
    rt::gset(n::G__a_table_without_people, rt::def(&SIG__a_table_without_people, vec![], self::_a_table_without_people));
    rt::gset(n::G__per_person, rt::def(&SIG__per_person, vec![V::Undef, V::None], self::_per_person));
    rt::gset(n::G__said_people, rt::def(&SIG__said_people, vec![], self::_said_people));
    rt::gset(n::G__mass_of, rt::def(&SIG__mass_of, vec![], self::_mass_of));
    rt::gset(n::G__litres_of, rt::def(&SIG__litres_of, vec![], self::_litres_of));
    rt::gset(n::G_LAND_PLAIN, rt::k(K + 392).clone());
    rt::gset(n::G__LAND_ASK, rt::pattern(rt::k(K + 393), &V::Int(0))?);
    rt::gset(n::G__AREA_PICTURES, rt::k(K + 394).clone());
    rt::gset(n::G__WORD_SHARE, V::tuple(vec![rt::k(K + 395).clone(), V::tuple(vec![rt::k(K + 164 /* two thirds */).clone(), rt::div(&V::Int(2), &V::Float(3.0))?]), rt::k(K + 396).clone(), V::tuple(vec![rt::k(K + 397 /* two thirds of */).clone(), rt::div(&V::Int(2), &V::Float(3.0))?]), V::tuple(vec![rt::k(K + 163 /* a third */).clone(), rt::div(&V::Int(1), &V::Float(3.0))?]), rt::k(K + 398).clone(), rt::k(K + 399).clone(), rt::k(K + 400).clone(), rt::k(K + 401).clone(), V::tuple(vec![rt::k(K + 402 /* third */).clone(), rt::div(&V::Int(1), &V::Float(3.0))?])]));
    rt::gset(n::G__A_SIZE_JUDGEMENT, rt::pattern(rt::k(K + 403), &V::Int(0))?);
    rt::gset(n::G__count_said, rt::def(&SIG__count_said, vec![], self::_count_said));
    rt::gset(n::G__area_pictures, rt::def(&SIG__area_pictures, vec![], self::_area_pictures));
    rt::gset(n::G__share_before, rt::def(&SIG__share_before, vec![], self::_share_before));
    rt::gset(n::G__land_in_pictures, rt::def(&SIG__land_in_pictures, vec![V::Undef, V::Undef, rt::k(K + 24 /*  */).clone()], self::_land_in_pictures));
    rt::gset(n::G__land_size, rt::def(&SIG__land_size, vec![], self::_land_size));
    rt::gset(n::G__height, rt::def(&SIG__height, vec![], self::_height));
    rt::gset(n::G__ASKS_FEET, rt::pattern(rt::k(K + 404 /* \\b(?:feet|foot|ft|tall)\\b */), &V::Int(0))?);
    rt::gset(n::G__SAYS_OWN_HEIGHT, rt::pattern(rt::k(K + 405 /* \\b(?:i'?m|i am|im|my height is|my height's|my height)\\b */), &V::Int(2))?);
    rt::gset(n::G__HEIGHT_METRES, rt::pattern(rt::k(K + 132 /* (?<![\\w.])(\\d(?:\\.\\d{1,2})?)\\s*(?:m|metres?|meters?)(?!\\w) */), &V::Int(2))?);
    rt::gset(n::G__HEIGHT_CM, rt::pattern(rt::k(K + 133), &V::Int(2))?);
    rt::gset(n::G__HEIGHT_FEET, rt::pattern(rt::k(K + 406), &V::Int(2))?);
    rt::gset(n::G__HEIGHT_FEET_WORD, rt::pattern(rt::k(K + 407 /* (?<![\\w.])([2-7])\\s*(?:ft|foot|feet)\\s+(\\d{1,2})\\b */), &V::Int(2))?);
    rt::gset(n::G__NOT_A_HEIGHT, rt::pattern(rt::k(K + 408), &V::Int(2))?);
    rt::gset(n::G__is_a_distance, rt::def(&SIG__is_a_distance, vec![], self::_is_a_distance));
    rt::gset(n::G__ASKS_ELSEWHERE, rt::pattern(rt::k(K + 409), &V::Int(2))?);
    rt::gset(n::G__A_MEASURE_QUESTION, rt::pattern(rt::k(K + 410), &V::Int(2))?);
    rt::gset(n::G__A_COMPLAINT, rt::pattern(rt::k(K + 411), &V::Int(2))?);
    rt::gset(n::G__ASKS_HOW_MANY, rt::pattern(rt::k(K + 412 /* \\bhow\\s+(?:many|much)\\s+(?P<thing>[a-z]+) */), &V::Int(2))?);
    rt::gset(n::G__A_MEASURE_SAID_ANOTHER_WAY, rt::b(B::frozenset, &[rt::k(K + 413).clone()], &[])?);
    rt::gset(n::G__asks_something_else, rt::def(&SIG__asks_something_else, vec![], self::_asks_something_else));
    rt::gset(n::G__own_height, rt::def(&SIG__own_height, vec![], self::_own_height));
    rt::gset(n::G__metres_in_feet, rt::def(&SIG__metres_in_feet, vec![], self::_metres_in_feet));
    rt::gset(n::G__cup_of_something, rt::def(&SIG__cup_of_something, vec![], self::_cup_of_something));
    rt::gset(n::G__handful, rt::def(&SIG__handful, vec![], self::_handful));
    rt::gset(n::G__NOT_A_FOOD, rt::b(B::frozenset, &[rt::k(K + 414).clone()], &[])?);
    rt::gset(n::G__POUNDS_IS_MONEY, rt::pattern(rt::k(K + 415), &V::Int(2))?);
    rt::gset(n::G__asks_for_weight, rt::def(&SIG__asks_for_weight, vec![], self::_asks_for_weight));
    rt::gset(n::G__names_unit, rt::def(&SIG__names_unit, vec![], self::_names_unit));
    rt::gset(n::G__frac, rt::def(&SIG__frac, vec![], self::_frac));
    rt::gset(n::G__HOW_TO, rt::pattern(rt::k(K + 416), &V::Int(0))?);
    rt::gset(n::G__rule_sentence, rt::def(&SIG__rule_sentence, vec![], self::_rule_sentence));
    rt::gset(n::G__BARE_JOIN, rt::b(B::frozenset, &[rt::k(K + 417).clone()], &[])?);
    rt::gset(n::G__is_bare_pair, rt::def(&SIG__is_bare_pair, vec![], self::_is_bare_pair));
    rt::gset(n::G__the_ounce_pair, rt::def(&SIG__the_ounce_pair, vec![], self::_the_ounce_pair));
    rt::gset(n::G__how_to_convert, rt::def(&SIG__how_to_convert, vec![], self::_how_to_convert));
    rt::gset(n::G__ASKING_AFTER_MEASURE, rt::pattern(rt::k(K + 418), &V::Int(0))?);
    rt::gset(n::G__tail_is_about_the_measure, rt::def(&SIG__tail_is_about_the_measure, vec![], self::_tail_is_about_the_measure));
    rt::gset(n::G__SHARE, rt::pattern(rt::k(K + 419), &V::Int(0))?);
    rt::gset(n::G__SHARE_VALUE, { let mut d631 = rt::Dict::default();
rt::dict_put(&mut d631, rt::k(K + 244 /* three quarters */).clone(), V::Float(0.75))?;
rt::dict_put(&mut d631, rt::k(K + 420 /* three quarter */).clone(), V::Float(0.75))?;
rt::dict_put(&mut d631, rt::k(K + 421 /* three-quarters */).clone(), V::Float(0.75))?;
rt::dict_put(&mut d631, rt::k(K + 422 /* three-quarter */).clone(), V::Float(0.75))?;
rt::dict_put(&mut d631, rt::k(K + 164 /* two thirds */).clone(), rt::div(&V::Int(2), &V::Int(3))?)?;
rt::dict_put(&mut d631, rt::k(K + 423 /* two third */).clone(), rt::div(&V::Int(2), &V::Int(3))?)?;
rt::dict_put(&mut d631, rt::k(K + 424 /* two-thirds */).clone(), rt::div(&V::Int(2), &V::Int(3))?)?;
rt::dict_put(&mut d631, rt::k(K + 425 /* two-third */).clone(), rt::div(&V::Int(2), &V::Int(3))?)?;
rt::dict_put(&mut d631, rt::k(K + 426 /* one third */).clone(), rt::div(&V::Int(1), &V::Int(3))?)?;
rt::dict_put(&mut d631, rt::k(K + 427 /* one-third */).clone(), rt::div(&V::Int(1), &V::Int(3))?)?;
rt::dict_put(&mut d631, rt::k(K + 428 /* one quarter */).clone(), V::Float(0.25))?;
rt::dict_put(&mut d631, rt::k(K + 429 /* one-quarter */).clone(), V::Float(0.25))?;
rt::dict_put(&mut d631, rt::k(K + 430 /* one half */).clone(), V::Float(0.5))?;
rt::dict_put(&mut d631, rt::k(K + 431 /* one-half */).clone(), V::Float(0.5))?;
rt::dict_put(&mut d631, rt::k(K + 163 /* a third */).clone(), rt::div(&V::Int(1), &V::Int(3))?)?;
rt::dict_put(&mut d631, rt::k(K + 432 /* a-third */).clone(), rt::div(&V::Int(1), &V::Int(3))?)?;
rt::dict_put(&mut d631, rt::k(K + 243 /* a quarter */).clone(), V::Float(0.25))?;
rt::dict_put(&mut d631, rt::k(K + 433 /* a-quarter */).clone(), V::Float(0.25))?;
rt::dict_put(&mut d631, rt::k(K + 241 /* a half */).clone(), V::Float(0.5))?;
rt::dict_put(&mut d631, rt::k(K + 434 /* a-half */).clone(), V::Float(0.5))?;
rt::dict_put(&mut d631, rt::k(K + 435 /* a fifth */).clone(), V::Float(0.2))?;
rt::dict_put(&mut d631, rt::k(K + 436 /* a-fifth */).clone(), V::Float(0.2))?;
rt::dict_put(&mut d631, rt::k(K + 166 /* a sixth */).clone(), rt::div(&V::Int(1), &V::Int(6))?)?;
rt::dict_put(&mut d631, rt::k(K + 437 /* a-sixth */).clone(), rt::div(&V::Int(1), &V::Int(6))?)?;
rt::dict_put(&mut d631, rt::k(K + 61 /* half */).clone(), V::Float(0.5))?;
V::dict(d631) });
    rt::gset(n::G__SHARE_FRACTION, rt::pattern(rt::k(K + 438), &V::Int(0))?);
    Ok(())
}

fn init_3() -> R<()> {
    rt::gset(n::G__SHARE_SAID, rt::k(K + 439).clone());
    rt::gset(n::G__SHARE_ASK, rt::pattern(rt::k(K + 440), &V::Int(0))?);
    rt::gset(n::G__NOT_ABOUT_A_MEASURE, rt::pattern(rt::k(K + 441), &V::Int(0))?);
    rt::gset(n::G__share_value, rt::def(&SIG__share_value, vec![], self::_share_value));
    rt::gset(n::G__share_name, rt::def(&SIG__share_name, vec![], self::_share_name));
    rt::gset(n::G__share_spoons, rt::def(&SIG__share_spoons, vec![], self::_share_spoons));
    rt::gset(n::G__share_of_a_measure, rt::def(&SIG__share_of_a_measure, vec![V::Undef, V::Bool(true)], self::_share_of_a_measure));
    rt::gset(n::G__tsp_phrase, rt::def(&SIG__tsp_phrase, vec![], self::_tsp_phrase));
    rt::gset(n::G__TIME_SMALLER, rt::k(K + 442).clone());
    rt::gset(n::G__TIME_ARTICLE, rt::k(K + 443).clone());
    rt::gset(n::G__TIME_UNIT, rt::k(K + 444).clone());
    rt::gset(n::G__NUMERAL, rt::k(K + 445).clone());
    rt::gset(n::G__DENOMINATOR, rt::k(K + 446).clone());
    rt::gset(n::G__A_FRACTION, rt::k(K + 447).clone());
    rt::gset(n::G__A_TIME_SHARE, rt::pattern(&rt::add(&rt::add(rt::k(K + 448 /* (?<![\\w.])(?P<word> */), &rt::g_checked(n::G__A_FRACTION, "_A_FRACTION")?)?, rt::k(K + 449))?, &V::Int(0))?);
    rt::gset(n::G__A_MIXED_SPAN, rt::pattern(rt::k(K + 450), &V::Int(0))?);
    rt::gset(n::G__A_FRACTION_OF_A_MIXED, rt::pattern(&rt::add(&rt::add(rt::k(K + 448 /* (?<![\\w.])(?P<word> */), &rt::g_checked(n::G__A_FRACTION, "_A_FRACTION")?)?, rt::k(K + 451 /* )\\s*(?:of|out\\s+of)\\s+(?P<span>.+)$ */))?, &V::Int(0))?);
    rt::gset(n::G__A_HALF_SPAN, rt::pattern(rt::k(K + 452), &V::Int(0))?);
    rt::gset(n::G__A_FRACTION_OF, rt::pattern(rt::k(K + 453), &V::Int(0))?);
    rt::gset(n::G__A_FRACTION_AS, rt::pattern(rt::k(K + 454), &V::Int(0))?);
    rt::gset(n::G__A_SPAN_ASK, rt::pattern(rt::k(K + 455), &V::Int(0))?);
    rt::gset(n::G__A_FRACTION_ASK, rt::pattern(rt::k(K + 456 /* \\b(?:what(?:s|'s)?|which|how\\s+much|how\\s+many)\\b */), &V::Int(0))?);
    rt::gset(n::G__A_TARGET_UNIT, rt::pattern(rt::k(K + 457), &V::Int(0))?);
    rt::gset(n::G__A_UNIT_ASKED, rt::pattern(rt::k(K + 458), &V::Int(0))?);
    rt::gset(n::G__TIME_SECONDS, rt::k(K + 459).clone());
    rt::gset(n::G__TIME_PLURAL, rt::k(K + 460).clone());
    rt::gset(n::G__a_fraction_value, rt::def(&SIG__a_fraction_value, vec![], self::_a_fraction_value));
    rt::gset(n::G__a_fraction_name, rt::def(&SIG__a_fraction_name, vec![], self::_a_fraction_name));
    rt::gset(n::G__a_span_amount, rt::def(&SIG__a_span_amount, vec![], self::_a_span_amount));
    rt::gset(n::G__a_number_word, rt::def(&SIG__a_number_word, vec![], self::_a_number_word));
    rt::gset(n::G__a_share_of_a_unit, rt::def(&SIG__a_share_of_a_unit, vec![], self::_a_share_of_a_unit));
    rt::gset(n::G__a_fraction_of_a_time_unit, rt::def(&SIG__a_fraction_of_a_time_unit, vec![], self::_a_fraction_of_a_time_unit));
    rt::gset(n::G__A_WHOLE_UNIT, rt::pattern(rt::k(K + 461), &V::Int(0))?);
    rt::gset(n::G__the_span_said, rt::def(&SIG__the_span_said, vec![], self::_the_span_said));
    rt::gset(n::G__a_mixed_parts, rt::def(&SIG__a_mixed_parts, vec![], self::_a_mixed_parts));
    rt::gset(n::G__a_span_of_time, rt::def(&SIG__a_span_of_time, vec![], self::_a_span_of_time));
    rt::gset(n::G__SHARE_THAT, rt::pattern(rt::k(K + 462), &V::Int(0))?);
    rt::gset(n::G__SHARE_LEAD, rt::pattern(rt::k(K + 463), &V::Int(0))?);
    rt::gset(n::G__share_carried, rt::def(&SIG__share_carried, vec![], self::_share_carried));
    rt::gset(n::G_convert, rt::def(&SIG_convert, vec![V::Undef, V::None], self::convert));
    rt::gset(n::G__WEIGHT_SAID, rt::pattern(rt::k(K + 233), &V::Int(0))?);
    rt::gset(n::G__PORTIONS_ASK, rt::pattern(rt::k(K + 464), &V::Int(0))?);
    rt::gset(n::G__A_COUNT, rt::pattern(rt::k(K + 465 /* \\b(\\d+)\\s+(?:\\w+\\s+){0,2}?(?P<food>[a-z][a-z' ]*)\\b */), &V::Int(0))?);
    rt::gset(n::G__count_in_a_line, rt::def(&SIG__count_in_a_line, vec![], self::_count_in_a_line));
    rt::gset(n::G__portions_in_a_weight, rt::def(&SIG__portions_in_a_weight, vec![], self::_portions_in_a_weight));
    rt::gset(n::G_WHOLE_THING_SERVES, rt::k(K + 466).clone());
    rt::gset(n::G__A_CUT_NOT_A_BIRD, rt::pattern(rt::k(K + 467), &V::Int(0))?);
    rt::gset(n::G__FEEDS_ASK, rt::pattern(rt::k(K + 468), &V::Int(0))?);
    rt::gset(n::G__NOT_A_TABLE_QUESTION, rt::pattern(rt::k(K + 469), &V::Int(0))?);
    rt::gset(n::G__KEEPING_HENS, rt::pattern(rt::k(K + 470), &V::Int(0))?);
    rt::gset(n::G__WHOLE_WEIGHT, rt::pattern(rt::k(K + 471 /* \\b(\\d+(?:\\.\\d+)?)\\s*(kg|kilo|kilos|kilogram|kilograms)\\b */), &V::Int(0))?);
    rt::gset(n::G__PLURAL_BIRDS, rt::join(rt::k(K + 16 /* | */), { let mut l632: Vec<V> = Vec::new();
    for x633 in rt::iter(&rt::g_checked(n::G_WHOLE_THING_SERVES, "WHOLE_THING_SERVES")?)? {
    let u634 = rt::unpack_star(&x633, 1, 0)?;
    let v_names = u634[0].clone();
    let v__rest = u634[1].clone();
    for x635 in rt::iter(&v_names)? {
    let v_name = x635;
    if !rt::truthy(&rt::method(&v_name, "endswith", &[rt::k(K + 2 /* s */).clone()], &[])?) { continue; }
    l632.push(v_name.clone());
    }
    }
l632 })?);
    rt::gset(n::G__PEOPLE_WORD_TO_TWENTY, rt::k(K + 472).clone());
    rt::gset(n::G__a_table_word, rt::def(&SIG__a_table_word, vec![], self::_a_table_word));
    rt::gset(n::G__COUNT_OF_BIRDS, rt::pattern(&rt::add(&rt::add(rt::k(K + 473), &rt::g_checked(n::G__PLURAL_BIRDS, "_PLURAL_BIRDS")?)?, rt::k(K + 474 /* )\\b */))?, &V::Int(0))?);
    rt::gset(n::G__birds_for_a_table, rt::def(&SIG__birds_for_a_table, vec![], self::_birds_for_a_table));
    rt::gset(n::G__people_in_a_count, rt::def(&SIG__people_in_a_count, vec![], self::_people_in_a_count));
    rt::gset(n::G__a_whole_thing_feeds, rt::def(&SIG__a_whole_thing_feeds, vec![V::Undef, V::None], self::_a_whole_thing_feeds));
    rt::gset(n::G__answer, rt::def(&SIG__answer, vec![V::Undef, V::None], self::_answer));
    rt::gset(n::G__TRAILING_JOIN, rt::pattern(rt::k(K + 475 /* \\s+(?:then|please)\\s*$ */), &V::Int(0))?);
    rt::gset(n::G__CARRIED_LEAD, rt::pattern(rt::k(K + 476), &V::Int(0))?);
    rt::gset(n::G__ASKED_MEASURE, rt::pattern(rt::k(K + 477 /* how\\s+(?:many|much)\\s+(?P<want>[a-z]+) */), &V::Int(0))?);
    rt::gset(n::G__CARRIED_FILLER, rt::b(B::frozenset, &[rt::k(K + 478).clone()], &[])?);
    rt::gset(n::G__unit_words, rt::def(&SIG__unit_words, vec![], self::_unit_words));
    rt::gset(n::G__bare_measure, rt::def(&SIG__bare_measure, vec![], self::_bare_measure));
    rt::gset(n::G__previous_measure, rt::def(&SIG__previous_measure, vec![], self::_previous_measure));
    rt::gset(n::G__CARRIED_PEOPLE, rt::pattern(rt::k(K + 479), &V::Int(0))?);
    rt::gset(n::G__CORRECTION, rt::pattern(rt::k(K + 480), &V::Int(0))?);
    rt::gset(n::G__previous_portion, rt::def(&SIG__previous_portion, vec![], self::_previous_portion));
    rt::gset(n::G__carried_people, rt::def(&SIG__carried_people, vec![], self::_carried_people));
    rt::gset(n::G__NEW_WEIGHT_THEN, rt::pattern(rt::k(K + 481), &V::Int(0))?);
    rt::gset(n::G__carried_weight, rt::def(&SIG__carried_weight, vec![], self::_carried_weight));
    rt::gset(n::G__CARRIED_NOW, rt::pattern(rt::k(K + 482), &V::Int(0))?);
    rt::gset(n::G__names_a_portion_food, rt::def(&SIG__names_a_portion_food, vec![], self::_names_a_portion_food));
    rt::gset(n::G__portion_after_correction, rt::def(&SIG__portion_after_correction, vec![], self::_portion_after_correction));
    rt::gset(n::G__carried_measure, rt::def(&SIG__carried_measure, vec![], self::_carried_measure));
    rt::gset(n::G__FRACTIONS, { let mut d636 = rt::Dict::default();
rt::dict_put(&mut d636, V::Float(0.25), rt::k(K + 483 /* a quarter cup */).clone())?;
rt::dict_put(&mut d636, V::Float(0.5), rt::k(K + 484 /* half a cup */).clone())?;
rt::dict_put(&mut d636, V::Float(0.75), rt::k(K + 485 /* three quarters of a cup */).clone())?;
rt::dict_put(&mut d636, rt::div(&V::Int(1), &V::Int(3))?, rt::k(K + 486 /* a third of a cup */).clone())?;
rt::dict_put(&mut d636, rt::div(&V::Int(2), &V::Int(3))?, rt::k(K + 487 /* two thirds of a cup */).clone())?;
rt::dict_put(&mut d636, V::Float(1.5), rt::k(K + 488 /* one and a half cups */).clone())?;
rt::dict_put(&mut d636, V::Float(2.5), rt::k(K + 489 /* two and a half cups */).clone())?;
V::dict(d636) });
    rt::gset(n::G__a_or_an, rt::def(&SIG__a_or_an, vec![], self::_a_or_an));
    rt::gset(n::G__amount_phrase, rt::def(&SIG__amount_phrase, vec![], self::_amount_phrase));
    rt::gset(n::G__cups_phrase, rt::def(&SIG__cups_phrase, vec![V::Undef, V::Undef, V::Bool(false)], self::_cups_phrase));
    rt::gset(n::G__spoons, rt::def(&SIG__spoons, vec![], self::_spoons));
    rt::gset(n::G__SPECIFIC, rt::pattern(rt::k(K + 490), &V::Int(0))?);
    rt::gset(n::G_answers_more_than_a_pair, rt::def(&SIG_answers_more_than_a_pair, vec![], self::answers_more_than_a_pair));
    rt::gset(n::G__food_named, rt::def(&SIG__food_named, vec![], self::_food_named));
    rt::gset(n::G__named_ingredient, rt::def(&SIG__named_ingredient, vec![], self::_named_ingredient));
    rt::gset(n::G__plural_of, rt::def(&SIG__plural_of, vec![], self::_plural_of));
    rt::gset(n::G__a, rt::def(&SIG__a, vec![], self::_a));
    rt::gset(n::G__SAID_COUNT, rt::k(K + 491).clone());
    rt::gset(n::G__counted_as, rt::def(&SIG__counted_as, vec![], self::_counted_as));
    rt::gset(n::G__piece_named, rt::def(&SIG__piece_named, vec![], self::_piece_named));
    rt::gset(n::G__piece_weight, rt::def(&SIG__piece_weight, vec![], self::_piece_weight));
    rt::gset(n::G__count_phrase, rt::def(&SIG__count_phrase, vec![], self::_count_phrase));
    rt::gset(n::G__named_unit, rt::def(&SIG__named_unit, vec![], self::_named_unit));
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
