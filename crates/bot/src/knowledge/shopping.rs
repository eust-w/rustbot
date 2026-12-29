//! Generated from `bot/knowledge/shopping.py` by tools/py2rs.py.
//!
//! Buying things: laptops, shoes, bikes, mattresses, gifts and whether a deal is real.
//!
//! The answers lane owns this domain. Each Entry says what actually matters when choosing,
//! in the order it matters, and what to check before handing over money.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 263;
const K: u32 = 46457;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 21152;
    pub const G_pick: u32 = 21153;
    pub const G_newborn: u32 = 21154;
    pub const G_people: u32 = 21155;
    pub const G_reading: u32 = 21156;
    pub const G_PRESENT_ASK: u32 = 21157;
    pub const G_PRICE_COMPARED: u32 = 21158;
    pub const G_a_food_is_being_kept: u32 = 21159;
    pub const G_a_price_not_a_loan: u32 = 21160;
    pub const G_about_them: u32 = 21161;
    pub const G_asks_where: u32 = 21162;
    pub const G_asks_where_a_shop_answers: u32 = 21163;
    pub const G_entry: u32 = 21164;
    pub const G_ANSWERS: u32 = 21165;
    pub const G__GIFT_ANYONE: u32 = 21166;
    pub const G_PERSON_WORDS: u32 = 21167;
    pub const G_TASTE_WORDS: u32 = 21168;
    pub const G__FOLD: u32 = 21169;
    pub const G_SUPERMARKETS: u32 = 21170;
    pub const G__CHEAPEST_TAIL: u32 = 21171;
    pub const G__MIDDLE_TAIL: u32 = 21172;
    pub const G__DEAR_TAIL: u32 = 21173;
    pub const G__QUALITY_WORDS: u32 = 21174;
    pub const G__supermarket_quality: u32 = 21175;
    pub const G__RANGE_WORDS: u32 = 21176;
    pub const G__without_the_same_opening: u32 = 21177;
    pub const G__SERVICE_WORDS: u32 = 21178;
    pub const G__a_service_not_a_basket: u32 = 21179;
    pub const G__the_turn_just_typed: u32 = 21180;
    pub const G__SHOP_ASK: u32 = 21181;
    pub const G__a_statement_about_where_i_shop: u32 = 21182;
    pub const G__supermarket_cheapest: u32 = 21183;
    pub const G__fold: u32 = 21184;
    pub const G__the_words: u32 = 21185;
    pub const G__said_line: u32 = 21186;
    pub const G__knows_a_taste: u32 = 21187;
    pub const G_CHILD_WORDS: u32 = 21188;
    pub const G_CHEAP_ADULT: u32 = 21189;
    pub const G_CHEAP_CHILD: u32 = 21190;
    pub const G_CHEAP_TEEN: u32 = 21191;
    pub const G__gift_cheap: u32 = 21192;
    pub const G__the_tastes: u32 = 21193;
    pub const G_present_known: u32 = 21194;
    pub const G_PRICE_SAID: u32 = 21195;
    pub const G_A_VERDICT_WORD: u32 = 21196;
    pub const G_A_VERDICT_ON_A_PRESENT: u32 = 21197;
    pub const G_A_VERDICT_THING: u32 = 21198;
    pub const G_VERDICT_YES: u32 = 21199;
    pub const G_MONEY_VERDICT_YES: u32 = 21200;
    pub const G_A_VERDICT_ABOUT_MONEY: u32 = 21201;
    pub const G_A_CARD_IS_NOT_A_PRESENT: u32 = 21202;
    pub const G_NOT_THAT_CARD: u32 = 21203;
    pub const G_CARD_AFTER_A_PRESENT: u32 = 21204;
    pub const G_the_card_after_a_present: u32 = 21205;
    pub const G_A_CHEAP_ASK: u32 = 21206;
    pub const G_GIFT_FOR_A_CONDITION: u32 = 21207;
    pub const G_not_a_present: u32 = 21208;
    pub const G__PRESENT_PEOPLE: u32 = 21209;
    pub const G__the_condition_in: u32 = 21210;
    pub const G__the_condition_gift: u32 = 21211;
    pub const G__present_answer: u32 = 21212;
    pub const G__the_thing_a_verdict_is_about: u32 = 21213;
    pub const G__the_only_age_in_the_store: u32 = 21214;
    pub const G_NOT_THE_THING: u32 = 21215;
    pub const G__a_pick_for_that_age: u32 = 21216;
    pub const G_the_verdict_on_a_present: u32 = 21217;
    pub const G__gift_row: u32 = 21218;
    pub const G_PLURAL_ONLY: u32 = 21219;
    pub const G_PLURAL_WORDS: u32 = 21220;
    pub const G__only_a_them_says_who: u32 = 21221;
    pub const G__the_newborn_present: u32 = 21222;
    pub const G__with_the_condition: u32 = 21223;
    pub const G__gift_anyone: u32 = 21224;
    pub const G__laptop_general: u32 = 21225;
    pub const G_GIFT_ASK: u32 = 21226;
    pub const G_LOSS: u32 = 21227;
    pub const G_CRISIS: u32 = 21228;
    pub const G_CHOOSING: u32 = 21229;
    pub const G_PERSON_ASK: u32 = 21230;
    pub const G_TODDLER_GIFT: u32 = 21231;
    pub const G_CHILD_GIFT: u32 = 21232;
    pub const G_TEEN_GIFT: u32 = 21233;
    pub const G_GROWN_GIFT: u32 = 21234;
    pub const G__openings: u32 = 21235;
    pub const G_PRESENT_OPENINGS: u32 = 21236;
    pub const G_a_present_was_answered: u32 = 21237;
    pub const G_AGE_ASK: u32 = 21238;
    pub const G_APPLIANCE_VALUE: u32 = 21239;
    pub const G_CHOICE_VALUE: u32 = 21240;
    pub const G_APPLIANCE_ASK: u32 = 21241;
    pub const G__METER_FAULT: u32 = 21242;
    pub const G__METER_READ: u32 = 21243;
    pub const G__smart_meter_how: u32 = 21244;
    pub const G__DECISION_WORDS: u32 = 21245;
    pub const G__ACTION_NAME: u32 = 21246;
    pub const G__bare_decision: u32 = 21247;
    pub const G__longest_match_named: u32 = 21248;
    pub const G__longest_match: u32 = 21249;
    pub const G__TRADER_WORDS: u32 = 21250;
    pub const G__haggle: u32 = 21251;
    pub const G__DRYER_WORDS: u32 = 21252;
    pub const G__choice_value: u32 = 21253;
    pub const G__appliance_value: u32 = 21254;
    pub const G_EVERYDAY_WHERE: u32 = 21255;
    pub const G__INSIDE: u32 = 21256;
    pub const G__MINE: u32 = 21257;
    pub const G__SHOP_PLACES: u32 = 21258;
    pub const G__THE_EVERYDAY_THINGS: u32 = 21259;
    pub const G__everyday_where: u32 = 21260;
    pub const G__gift_for_an_age: u32 = 21261;
    pub const G_TURNING: u32 = 21262;
    pub const G__an_age_in_the_line: u32 = 21263;
    pub const G_CHILD_PEOPLE: u32 = 21264;
    pub const G__a_child_is_the_one_they_buy_for: u32 = 21265;
    pub const G__the_person_row: u32 = 21266;
    pub const G_CHILD_PRESENT: u32 = 21267;
    pub const G__AGE_WORDS: u32 = 21268;
    pub const G__AN_AGE: u32 = 21269;
    pub const G__A_CHILDS_AGE: u32 = 21270;
    pub const G__SAID_AS_WORDS: u32 = 21271;
    pub const G__AN_AGE_SAID: u32 = 21272;
    pub const G__an_age_given: u32 = 21273;
    pub const G__an_age_said_in_the_line: u32 = 21274;
    pub const G__names_a_childs_age: u32 = 21275;
    pub const G__this_row_answers_the_line: u32 = 21276;
    pub const G__a_child_is_named: u32 = 21277;
    pub const G__gift_by_age: u32 = 21278;
    pub const G__the_age_row: u32 = 21279;
    pub const G__WATCH_SMART: u32 = 21280;
    pub const G__WATCH_PLAIN: u32 = 21281;
    pub const G__WATCH_SMART_SAY: u32 = 21282;
    pub const G__WATCH_VERBS: u32 = 21283;
    pub const G__WATCH_VERB_SHAPE: u32 = 21284;
    pub const G__watch_help: u32 = 21285;
    pub const G_INTEREST_GIFTS: u32 = 21286;
    pub const G_PRESENT_BANDS: u32 = 21287;
    pub const G_PRESENT_OVER: u32 = 21288;
    pub const G_BUY_INTO: u32 = 21289;
    pub const G__money: u32 = 21290;
    pub const G__interest_phrase: u32 = 21291;
    pub const G_present_within: u32 = 21292;
    pub const G__with_buy_into: u32 = 21293;
    pub const G_present_less: u32 = 21294;
    pub const G__COAT_KINDS: u32 = 21295;
    pub const G__COAT_CHECK: u32 = 21296;
    pub const G__HEIGHT: u32 = 21297;
    pub const G__coat_to_buy: u32 = 21298;
    pub const G__COAT_CHECK_WORDS: u32 = 21299;
    pub const G__coat_said_already: u32 = 21300;
    pub const G__NAMED_BY_PRONOUN: u32 = 21301;
    pub const G__nobody_named_by_pronoun: u32 = 21302;
    pub const G__mentions_coat_check: u32 = 21303;
    pub const G__KEEP_RECEIPT_RE: u32 = 21304;
    pub const G__not_a_length: u32 = 21305;
    pub const G__the_bag_is_not_packaging: u32 = 21306;
    pub const G__the_place_not_the_shop: u32 = 21307;
    pub const G_ENTRIES: u32 = 21308;
    pub const G__CHOOSE_ASK: u32 = 21309;
    pub const G_KITCHEN_MACHINE_VALUE: u32 = 21310;
    pub const G_KITCHEN_MACHINE_NAMES: u32 = 21311;
    pub const G__worth_it_entry: u32 = 21312;
}


/// How shops compare on quality, which is a different answer from how they compare on price.
///
/// Each shop's own line from the table leads, because "is farmfoods any good" is about frozen
/// food and a thin fresh range rather than about the rank, and no card here names its own list of
/// staples: the coeliac rewrite in `cooking.py` turns a listed "pasta" into "gluten-free pasta",
/// which would have this row claim the discounters sell the same food as everyone else.
pub fn _supermarket_quality(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_named = a[0].clone();
    let mut v_cheap = V::Undef;
    let mut v_dear = V::Undef;
    let mut v_rank = V::Undef;
    let mut v_name = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_why = V::Undef;
    let mut v_contrast = V::Undef;
    let _ = rt::method(&v_named, "sort", &[], &[])?;
    if rt::ge(&V::int(rt::len(&v_named)?), &V::Int(2))? {
        let p1_0 = rt::index(&v_named, &V::Int(0))?;
        let p1_1 = rt::index(&v_named, &V::Int(-1))?;
        v_cheap = p1_0;
        v_dear = p1_1;
        if rt::lt(&rt::index(&v_cheap, &V::Int(0))?, &rt::index(&v_dear, &V::Int(0))?)? {
            return Ok(rt::rem(rt::k(K + 0), &V::tuple(vec![rt::index(&v_cheap, &V::Int(1))?, rt::index(&v_cheap, &V::Int(4))?, rt::index(&v_dear, &V::Int(1))?, rt::index(&v_dear, &V::Int(4))?]))?);
        }
        return Ok(rt::rem(rt::k(K + 1), &V::tuple(vec![rt::index(&v_cheap, &V::Int(1))?, rt::index(&v_cheap, &V::Int(4))?, rt::index(&v_dear, &V::Int(1))?, self::_without_the_same_opening(&[rt::index(&v_cheap, &V::Int(4))?, rt::index(&v_dear, &V::Int(4))?])?]))?);
    }
    let w2 = rt::index(&v_named, &V::Int(0))?;
    let u2 = rt::unpack(&w2, 5)?;
    v_rank = u2[0].clone();
    v_name = u2[1].clone();
    v_sentence = u2[2].clone();
    v_why = u2[3].clone();
    v_contrast = u2[4].clone();
    if rt::ge(&v_rank, &V::Int(4))? {
        return Ok(rt::rem(rt::k(K + 2), &V::tuple(vec![v_name.clone(), v_sentence.clone(), v_why.clone()]))?);
    }
    if rt::le(&v_rank, &V::Int(1))? {
        return Ok(rt::rem(rt::k(K + 3), &V::tuple(vec![v_name.clone(), v_sentence.clone(), v_why.clone()]))?);
    }
    if rt::eq(&v_rank, &V::Int(3)) {
        return Ok(rt::rem(rt::k(K + 4), &V::tuple(vec![v_name.clone(), v_sentence.clone(), v_why.clone()]))?);
    }
    return Ok(rt::rem(rt::k(K + 5), &V::tuple(vec![v_name.clone(), v_sentence.clone(), v_why.clone()]))?);
}
static SIG__supermarket_quality: rt::Sig = rt::Sig { name: "_supermarket_quality", params: &["named"], positional: 1, vararg: false, kwarg: false };

/// The second shop's clause with the words the first has already used taken off the front.
///
/// Two shops on the same rank both "cost more", so the sentence said it twice ("M&S costs more,
/// and the ready meals are why people go, and Waitrose costs more and is better on fresh food").
pub fn _without_the_same_opening(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_first = a[0].clone();
    let mut v_second = a[1].clone();
    let mut v_lead = V::Undef;
    'l4: for x3 in rt::iter(rt::k(K + 6))? {
        v_lead = x3;
        if (rt::truthy(&rt::method(&v_first, "startswith", &[rt::k(K + 7 /* costs more */).clone()], &[])?) && rt::truthy(&rt::method(&v_second, "startswith", &[v_lead.clone()], &[])?)) {
            return Ok(rt::strip(&rt::slice(&v_second, &V::int(rt::len(&v_lead)?), &V::None, &V::None)?)?);
        }
    }
    return Ok(v_second.clone());
}
static SIG__without_the_same_opening: rt::Sig = rt::Sig { name: "_without_the_same_opening", params: &["first", "second"], positional: 2, vararg: false, kwarg: false };

/// True when the line is about something a shop sells besides food.
pub fn _a_service_not_a_basket(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    return Ok(V::Bool({ let mut r5 = false;
    'g5: for x6 in rt::iter(&rt::g(n::G__SERVICE_WORDS))? {
    let v_word = x6;
    if rt::contains(&v_line, &v_word)? { r5 = true; break 'g5; }
    }
r5 }));
}
static SIG__a_service_not_a_basket: rt::Sig = rt::Sig { name: "_a_service_not_a_basket", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The words of the line the person has just sent, whatever reading carried the entry here.
pub fn _the_turn_just_typed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let _ = rt::import_from(crate::memory::ID, "recent")?;
    v_turns = crate::memory::recent(&[v_memory.clone(), V::Int(1)])?;
    return Ok(if rt::truthy(&v_turns) { rt::str(&{ let o7 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 9 /* user */))?; if rt::truthy(&o7) { o7 } else { rt::k(K + 8 /*  */).clone() } }) } else { rt::k(K + 8 /*  */).clone() });
}
static SIG__the_turn_just_typed: rt::Sig = rt::Sig { name: "_the_turn_just_typed", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the line just says where they shop, with no question about it.
///
/// "i shop at asda" and "i do my shopping at asda" are the two ways people tell you their shop,
/// and both were answered with a price card ("Tesco is mid-priced"). A question in front of the
/// same words - "should i shop at asda or tesco", "is asda good for the weekly shop" - has one of
/// the asking words in it, and that is the whole difference.
pub fn _a_statement_about_where_i_shop(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_typed = a[0].clone();
    if !{ let mut r8 = false;
    'g8: for x9 in rt::iter(rt::k(K + 10))? {
    let v_phrase = x9;
    if rt::contains(&v_typed, &v_phrase)? { r8 = true; break 'g8; }
    }
r8 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!{ let mut r10 = false;
    'g10: for x11 in rt::iter(&rt::g(n::G__SHOP_ASK))? {
    let v_word = x11;
    if rt::contains(&v_typed, &v_word)? { r10 = true; break 'g10; }
    }
r10 }));
}
static SIG__a_statement_about_where_i_shop: rt::Sig = rt::Sig { name: "_a_statement_about_where_i_shop", params: &["typed"], positional: 1, vararg: false, kwarg: false };

/// Where the shops named in the line sit on price, or None when the line names none.
pub fn _supermarket_cheapest(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_typed = V::Undef;
    let mut v_line = V::Undef;
    let mut v_named = V::Undef;
    let mut v_name = V::Undef;
    let mut v_spellings = V::Undef;
    let mut v_rank = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_why = V::Undef;
    let mut v_contrast = V::Undef;
    let mut v_cheap = V::Undef;
    let mut v_dear = V::Undef;
    let mut v_tail = V::Undef;
    v_typed = rt::lower(&self::_the_turn_just_typed(&[v_memory.clone()])?)?;
    if { let mut r12 = false;
    'g12: for x13 in rt::iter(&rt::g(n::G__RANGE_WORDS))? {
    let v_word = x13;
    if rt::contains(&v_typed, &v_word)? { r12 = true; break 'g12; }
    }
r12 } {
        return Ok(V::None);
    }
    v_line = rt::method(&rt::lower(&self::_said_line(&[v_understood.clone()])?)?, "replace", &[rt::k(K + 11 /* ’ */).clone(), rt::k(K + 12 /* ' */).clone()], &[])?;
    if { let mut r14 = false;
    'g14: for x15 in rt::iter(&rt::g(n::G__RANGE_WORDS))? {
    let v_word = x15;
    if rt::contains(&v_line, &v_word)? { r14 = true; break 'g14; }
    }
r14 } {
        return Ok(V::None);
    }
    if rt::truthy(&self::_a_service_not_a_basket(&[v_line.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_a_statement_about_where_i_shop(&[v_line.clone()])?) {
        return Ok(V::None);
    }
    v_named = V::list(vec![]);
    'l17: for x16 in rt::iter(&rt::g(n::G_SUPERMARKETS))? {
        let w18 = x16;
        let u18 = rt::unpack(&w18, 6)?;
        v_name = u18[0].clone();
        v_spellings = u18[1].clone();
        v_rank = u18[2].clone();
        v_sentence = u18[3].clone();
        v_why = u18[4].clone();
        v_contrast = u18[5].clone();
        if { let mut r19 = false;
        'g19: for x20 in rt::iter(&v_spellings)? {
        let v_spelling = x20;
        if rt::contains(&v_line, &v_spelling)? { r19 = true; break 'g19; }
        }
r19 } {
            let _ = rt::method(&v_named, "append", &[V::tuple(vec![v_rank.clone(), v_name.clone(), v_sentence.clone(), v_why.clone(), v_contrast.clone()])], &[])?;
        }
    }
    if (rt::truthy(&v_named) && { let mut r21 = false;
    'g21: for x22 in rt::iter(&rt::g(n::G__QUALITY_WORDS))? {
    let v_word = x22;
    if rt::contains(&v_line, &v_word)? { r21 = true; break 'g21; }
    }
r21 }) {
        return Ok(self::_supermarket_quality(&[rt::b(B::list, &[v_named.clone()], &[])?])?);
    }
    if !rt::truthy(&v_named) {
        return Ok(rt::k(K + 13).clone());
    }
    let _ = rt::method(&v_named, "sort", &[], &[])?;
    if rt::ge(&V::int(rt::len(&v_named)?), &V::Int(2))? {
        let p23_0 = rt::index(&v_named, &V::Int(0))?;
        let p23_1 = rt::index(&v_named, &V::Int(-1))?;
        v_cheap = p23_0;
        v_dear = p23_1;
        if rt::eq(&rt::index(&v_cheap, &V::Int(0))?, &rt::index(&v_dear, &V::Int(0))?) {
            return Ok(rt::rem(rt::k(K + 14), &V::tuple(vec![rt::index(&v_cheap, &V::Int(1))?, rt::index(&v_dear, &V::Int(1))?, rt::index(&v_cheap, &V::Int(1))?, rt::index(&v_cheap, &V::Int(4))?, rt::index(&v_dear, &V::Int(1))?, rt::index(&v_dear, &V::Int(4))?]))?);
        }
        return Ok(rt::add(&rt::rem(rt::k(K + 15 /* %s is the cheaper of the two: %s. %s %s. */), &V::tuple(vec![rt::index(&v_cheap, &V::Int(1))?, rt::index(&v_cheap, &V::Int(3))?, rt::index(&v_dear, &V::Int(1))?, rt::index(&v_dear, &V::Int(4))?]))?, &if rt::ge(&rt::index(&v_cheap, &V::Int(0))?, &V::Int(2))? { rt::k(K + 16).clone() } else { rt::k(K + 8 /*  */).clone() })?);
    }
    let w24 = rt::index(&v_named, &V::Int(0))?;
    let u24 = rt::unpack(&w24, 5)?;
    v_rank = u24[0].clone();
    v_name = u24[1].clone();
    v_sentence = u24[2].clone();
    v_why = u24[3].clone();
    v_contrast = u24[4].clone();
    v_tail = if rt::le(&v_rank, &V::Int(1))? { rt::g(n::G__CHEAPEST_TAIL) } else { if rt::eq(&v_rank, &V::Int(2)) { rt::g(n::G__MIDDLE_TAIL) } else { rt::g(n::G__DEAR_TAIL) } };
    return Ok(rt::rem(rt::k(K + 17 /* %s is %s: %s.%s */), &V::tuple(vec![v_name.clone(), v_sentence.clone(), v_why.clone(), v_tail.clone()]))?);
}
static SIG__supermarket_cheapest: rt::Sig = rt::Sig { name: "_supermarket_cheapest", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The word as the lists spell it, with a plural, a possessive or a contraction taken off.
pub fn _fold(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_cut = V::Undef;
    let mut v_join = V::Undef;
    if (rt::contains(&rt::g(n::G_PERSON_WORDS), &v_word)? || rt::contains(&rt::g(n::G_TASTE_WORDS), &v_word)?) {
        return Ok(v_word.clone());
    }
    'l26: for x25 in rt::iter(&rt::g(n::G__FOLD))? {
        let w27 = x25;
        let u27 = rt::unpack(&w27, 2)?;
        v_cut = u27[0].clone();
        v_join = u27[1].clone();
        if (rt::truthy(&rt::method(&v_word, "endswith", &[v_cut.clone()], &[])?) && rt::contains(&rt::bit_or(&rt::g(n::G_PERSON_WORDS), &rt::g(n::G_TASTE_WORDS))?, &rt::add(&rt::slice(&v_word, &V::None, &rt::neg(&V::int(rt::len(&v_cut)?))?, &V::None)?, &v_join)?)?) {
            return Ok(rt::add(&rt::slice(&v_word, &V::None, &rt::neg(&V::int(rt::len(&v_cut)?))?, &V::None)?, &v_join)?);
        }
    }
    return Ok(v_word.clone());
}
static SIG__fold: rt::Sig = rt::Sig { name: "_fold", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The words of a line as the person and taste lists spell them.
pub fn _the_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    return Ok(V::set({ let mut t28 = rt::Set::default();
    for x29 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 18 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o30 = v_line.clone(); if rt::truthy(&o30) { o30 } else { rt::k(K + 8 /*  */).clone() } }))?], &[])?)? {
    let v_word = x29;
    let y28 = self::_fold(&[v_word.clone()])?;
    rt::set_put(&mut t28, y28)?;
    }
t28 }));
}
static SIG__the_words: rt::Sig = rt::Sig { name: "_the_words", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The line being answered, as text: the reading carries it, and an entry only gets the dict.
pub fn _said_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(rt::k(K + 8 /*  */).clone());
    }
    return Ok(rt::str(&{ let o32 = rt::get(&v_understood, rt::k(K + 20 /* text */))?; if rt::truthy(&o32) { o32 } else { { let o31 = rt::get(&v_understood, rt::k(K + 19 /* clean */))?; if rt::truthy(&o31) { o31 } else { rt::k(K + 8 /*  */).clone() } } } }));
}
static SIG__said_line: rt::Sig = rt::Sig { name: "_said_line", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when a line said who the person is and something they like, this one or a recent one.
pub fn _knows_a_taste(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_lines = V::Undef;
    let mut v_said = V::Undef;
    let mut v_line = V::Undef;
    let mut v_words = V::Undef;
    let _ = rt::import_from(crate::memory::ID, "recent")?;
    v_lines = V::list({ let mut l33: Vec<V> = Vec::new();
    for x34 in rt::iter(&crate::memory::recent(&[v_memory.clone(), V::Int(8)])?)? {
    let v_turn = x34;
    l33.push(rt::str(&{ let o35 = rt::get(&v_turn, rt::k(K + 9 /* user */))?; if rt::truthy(&o35) { o35 } else { rt::k(K + 8 /*  */).clone() } }));
    }
l33 });
    v_said = self::_said_line(&[v_understood.clone()])?;
    if rt::truthy(&v_said) {
        let _ = rt::method(&v_lines, "append", &[v_said.clone()], &[])?;
    }
    'l37: for x36 in rt::iter(&v_lines)? {
        v_line = x36;
        v_words = self::_the_words(&[v_line.clone()])?;
        if (rt::meets(&v_words, &rt::g(n::G_PERSON_WORDS))? && rt::meets(&v_words, &rt::g(n::G_TASTE_WORDS))?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__knows_a_taste: rt::Sig = rt::Sig { name: "_knows_a_taste", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _gift_cheap(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_age = V::Undef;
    let mut v_clean = V::Undef;
    let mut v_word = V::Undef;
    v_age = self::_an_age_in_the_line(&[v_understood.clone()])?;
    if rt::is_none(&v_age) {
        v_age = crate::memory::people::the_age_of_the_person_they_mean(&[v_memory.clone(), v_understood.clone()])?;
    }
    if !rt::is_none(&v_age) {
        if rt::lt(&v_age, &V::Int(13))? {
            return Ok(rt::g(n::G_CHEAP_CHILD));
        }
        if rt::lt(&v_age, &V::Int(20))? {
            return Ok(rt::g(n::G_CHEAP_TEEN));
        }
        return Ok(rt::g(n::G_CHEAP_ADULT));
    }
    v_clean = { let o38 = rt::get(&v_understood, rt::k(K + 19 /* clean */))?; if rt::truthy(&o38) { o38 } else { rt::k(K + 8 /*  */).clone() } };
    'l40: for x39 in rt::iter(&rt::g(n::G_CHILD_WORDS))? {
        v_word = x39;
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 21 /* (?<![a-z]) */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 22 /* (?![a-z]) */))?, v_clean.clone()], &[])?) {
            return Ok(rt::g(n::G_CHEAP_CHILD));
        }
    }
    return Ok(rt::g(n::G_CHEAP_ADULT));
}
static SIG__gift_cheap: rt::Sig = rt::Sig { name: "_gift_cheap", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The hobbies the chat named, as INTEREST_GIFTS spells them, newest line first.
///
/// The last few lines and the reading's own subject both count: "shes into gardening" a turn
/// before the ask is what makes "what should i get her" a question about a gardener, and a line
/// that names the hobby itself ("a present for someone into fishing") is the same fact.
pub fn _the_tastes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_lines = V::Undef;
    let mut v_here = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_word = V::Undef;
    let mut v_name = V::Undef;
    let mut v_candidate = V::Undef;
    let _ = rt::import_from(crate::memory::ID, "recent")?;
    v_said = V::list(vec![]);
    v_lines = V::list({ let mut l41: Vec<V> = Vec::new();
    for x42 in rt::iter(&crate::memory::recent(&[v_memory.clone(), V::Int(4)])?)? {
    let v_turn = x42;
    l41.push(rt::str(&{ let o43 = rt::get(&v_turn, rt::k(K + 9 /* user */))?; if rt::truthy(&o43) { o43 } else { rt::k(K + 8 /*  */).clone() } }));
    }
l41 });
    v_here = self::_said_line(&[v_understood.clone()])?;
    if rt::truthy(&v_here) {
        let _ = rt::method(&v_lines, "append", &[v_here.clone()], &[])?;
    }
    'l45: for x44 in rt::iter(&rt::b(B::reversed, &[v_lines.clone()], &[])?)? {
        v_turn = x44;
        'l47: for x46 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 18 /* [a-z']+ */).clone(), rt::lower(&v_turn)?], &[])?)? {
            v_word = x46;
            v_name = self::_fold(&[v_word.clone()])?;
            'l49: for x48 in rt::iter(&V::tuple(vec![v_name.clone(), rt::add(&v_name, rt::k(K + 23 /* ing */))?]))? {
                v_candidate = x48;
                if (rt::contains(&rt::g(n::G_INTEREST_GIFTS), &v_candidate)? && !rt::contains(&v_said, &v_candidate)?) {
                    let _ = rt::method(&v_said, "append", &[v_candidate.clone()], &[])?;
                }
            }
        }
        if rt::truthy(&v_said) {
            return Ok(v_said.clone());
        }
    }
    return Ok(v_said.clone());
}
static SIG__the_tastes: rt::Sig = rt::Sig { name: "_the_tastes", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A present for a taste the chat already told us, with no price named.
///
/// The picks come from INTEREST_GIFTS, the same table the budget answers read, so one row here
/// covers every hobby in it instead of a row per hobby: the point of the answer is that it names
/// the thing they do rather than a safe list that would suit anyone. The sentence is written the
/// way the person rows are, with `about_them` sorting out he, she or they from the line.
pub fn present_known(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_interests = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_understood = a[2].clone();
    let mut v_wanted = V::Undef;
    let mut v_picks = V::Undef;
    let mut v_interest = V::Undef;
    let mut v_item = V::Undef;
    let mut v_price = V::Undef;
    let mut v_named = V::Undef;
    let mut v_listed = V::Undef;
    let mut v_sentence = V::Undef;
    v_wanted = self::_interest_phrase(&[v_interests.clone()])?;
    v_picks = V::list(vec![]);
    'l52: for x50 in rt::iter(&{ let o51 = v_interests.clone(); if rt::truthy(&o51) { o51 } else { rt::k(K + 24).clone() } })? {
        v_interest = x50;
        'l54: for x53 in rt::iter(&rt::method(&rt::g(n::G_INTEREST_GIFTS), "get", &[rt::lower(&rt::str(&v_interest))?, rt::k(K + 24).clone()], &[])?)? {
            let w55 = x53;
            let u55 = rt::unpack(&w55, 2)?;
            v_item = u55[0].clone();
            v_price = u55[1].clone();
            if !rt::contains(&V::list({ let mut l56: Vec<V> = Vec::new();
            for x57 in rt::iter(&v_picks)? {
            let u58 = rt::unpack(&x57, 2)?;
            let v_name = u58[0].clone();
            let v__ = u58[1].clone();
            l56.push(v_name.clone());
            }
l56 }), &v_item)? {
                let _ = rt::method(&v_picks, "append", &[V::tuple(vec![v_item.clone(), v_price.clone()])], &[])?;
            }
        }
    }
    if !rt::truthy(&v_picks) {
        return Ok(V::None);
    }
    let _ = rt::method(&v_picks, "sort", &[], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["pair"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_pair = a[0].clone();
    Ok(rt::index(&v_pair, &V::Int(1))?)
}) })])?;
    v_named = V::list({ let mut l59: Vec<V> = Vec::new();
    for x60 in rt::iter(&rt::slice(&v_picks, &V::None, &V::Int(3), &V::None)?)? {
    let u61 = rt::unpack(&x60, 2)?;
    let v_item = u61[0].clone();
    let v_price = u61[1].clone();
    l59.push(rt::rem(rt::k(K + 25 /* %s (%s) */), &V::tuple(vec![v_item.clone(), self::_money(&[v_price.clone()])?]))?);
    }
l59 });
    v_listed = if rt::eq(&V::int(rt::len(&v_named)?), &V::Int(1)) { rt::index(&v_named, &V::Int(0))? } else { rt::add(&rt::add(&rt::method(rt::k(K + 26 /* ,  */), "join", &[rt::slice(&v_named, &V::None, &V::Int(-1), &V::None)?], &[])?, rt::k(K + 27 /*  or  */))?, &rt::index(&v_named, &V::Int(-1))?)? };
    v_sentence = rt::rem(rt::k(K + 28), &V::tuple(vec![v_wanted.clone(), v_listed.clone()]))?;
    if (rt::is_none(&v_memory) && rt::is_none(&v_understood)) {
        return Ok(v_sentence.clone());
    }
    return Ok(rt::call(&crate::knowledge::lookup::about_them(&[v_sentence.clone(), rt::default(crate::knowledge::lookup::n::G_about_them, 1), rt::default(crate::knowledge::lookup::n::G_about_them, 2)])?, &[{ let o63 = v_memory.clone(); if rt::truthy(&o63) { o63 } else { V::dict(rt::Dict::default()) } }, { let o65 = v_understood.clone(); if rt::truthy(&o65) { o65 } else { V::dict(rt::Dict::default()) } }], &[])?);
}
static SIG_present_known: rt::Sig = rt::Sig { name: "present_known", params: &["interests", "memory", "understood"], positional: 3, vararg: false, kwarg: false };

/// The words for the card, when the turn after a present list asks about the card.
///
/// The line typed is read in preference to the reading, because on a follow-up the reading can
/// be the earlier line the turn leans on: "and what about a card" after a present ask arrives
/// here as "what can i get them", which names no card at all.
pub fn the_card_after_a_present(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = a[2].clone();
    let mut v_said = V::Undef;
    v_said = if (rt::isa(&v_line, &[B::str]) && rt::truthy(&rt::strip(&v_line)?)) { v_line.clone() } else { self::_said_line(&[v_understood.clone()])? };
    if (!rt::truthy(&rt::method(&rt::g(n::G_A_CARD_IS_NOT_A_PRESENT), "search", &[{ let o66 = v_said.clone(); if rt::truthy(&o66) { o66 } else { rt::k(K + 8 /*  */).clone() } }], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NOT_THAT_CARD), "search", &[{ let o67 = v_said.clone(); if rt::truthy(&o67) { o67 } else { rt::k(K + 8 /*  */).clone() } }], &[])?)) {
        return Ok(V::None);
    }
    return Ok(crate::compose::pick(&[rt::g(n::G_CARD_AFTER_A_PRESENT), { let o69 = v_memory.clone(); if rt::truthy(&o69) { o69 } else { V::dict(rt::Dict::default()) } }, v_said.clone()])?);
}
static SIG_the_card_after_a_present: rt::Sig = rt::Sig { name: "the_card_after_a_present", params: &["understood", "memory", "line"], positional: 3, vararg: false, kwarg: false };

/// False when the line is asking what to give somebody, so a condition row stands down.
///
/// Public: the rows a condition word also reaches - the weekly alcohol limit, the vegetarian
/// dinner, the nut-free list - carry `guard=not_a_present`, because "present for someone with a
/// nut allergy" is a present and not a dinner.
pub fn not_a_present(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(V::Bool(!rt::truthy(&crate::understanding::topics::gift_ask(&[v_understood.clone()])?)));
}
static SIG_not_a_present: rt::Sig = rt::Sig { name: "not_a_present", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// (the sentence to add, the phrases to take back out) for a condition named in this text.
pub fn _the_condition_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_phrases = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_drop = V::Undef;
    v_text = rt::add(&rt::add(rt::k(K + 29 /*   */), &rt::lower(&rt::str(&{ let o70 = v_text.clone(); if rt::truthy(&o70) { o70 } else { rt::k(K + 8 /*  */).clone() } }))?)?, rt::k(K + 29 /*   */))?;
    'l72: for x71 in rt::iter(&rt::g(n::G_GIFT_FOR_A_CONDITION))? {
        let w73 = x71;
        let u73 = rt::unpack(&w73, 3)?;
        v_phrases = u73[0].clone();
        v_sentence = u73[1].clone();
        v_drop = u73[2].clone();
        if { let mut r74 = false;
        'g74: for x75 in rt::iter(&v_phrases)? {
        let v_phrase = x75;
        if rt::contains(&v_text, &v_phrase)? { r74 = true; break 'g74; }
        }
r74 } {
            return Ok(V::tuple(vec![v_sentence.clone(), v_drop.clone()]));
        }
    }
    return Ok(V::None);
}
static SIG__the_condition_in: rt::Sig = rt::Sig { name: "_the_condition_in", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// What the person's condition changes: the sentence to add, and what to take back out.
///
/// A present for somebody who has given up drinking must not go on to recommend a bottle, so the
/// table carries the phrases an answer says that the condition rules out.
///
/// The condition is often said a turn earlier - "my mum has just given up drinking", then "what
/// should i get her for christmas" - so the last two things the person said are read as well, but
/// only for a line that names nobody: a line naming its own person is that person's present.
pub fn _the_condition_gift(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_found = V::Undef;
    let mut v_low = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_earlier = V::Undef;
    v_line = rt::str(&{ let o76 = self::_said_line(&[v_understood.clone()])?; if rt::truthy(&o76) { o76 } else { rt::k(K + 8 /*  */).clone() } });
    v_found = self::_the_condition_in(&[v_line.clone()])?;
    if rt::is_none(&v_found) {
        v_low = rt::add(&rt::add(rt::k(K + 29 /*   */), &rt::lower(&v_line)?)?, rt::k(K + 29 /*   */))?;
        if !{ let mut r77 = false;
        'g77: for x78 in rt::iter(&rt::g(n::G__PRESENT_PEOPLE))? {
        let v_word = x78;
        if (rt::contains(&v_low, &rt::add(&rt::add(rt::k(K + 29 /*   */), &v_word)?, rt::k(K + 29 /*   */))?)? || rt::contains(&v_low, &rt::add(&rt::add(rt::k(K + 29 /*   */), &v_word)?, rt::k(K + 30 /* s  */))?)?) { r77 = true; break 'g77; }
        }
r77 } {
            v_turns = rt::get(&{ let o80 = v_memory.clone(); if rt::truthy(&o80) { o80 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 31 /* turns */))?;
            if rt::isa(&v_turns, &[B::list]) {
                v_earlier = rt::join(rt::k(K + 29 /*   */), { let mut l81: Vec<V> = Vec::new();
                for x82 in rt::iter(&rt::slice(&v_turns, &V::Int(-2), &V::None, &V::None)?)? {
                let v_turn = x82;
                if !rt::isa(&v_turn, &[B::dict]) { continue; }
                l81.push(rt::str(&{ let o83 = rt::get(&v_turn, rt::k(K + 9 /* user */))?; if rt::truthy(&o83) { o83 } else { rt::k(K + 8 /*  */).clone() } }));
                }
l81 })?;
                v_found = self::_the_condition_in(&[v_earlier.clone()])?;
            }
        }
    }
    return Ok({ let o84 = v_found.clone(); if rt::truthy(&o84) { o84 } else { rt::k(K + 32).clone() } });
}
static SIG__the_condition_gift: rt::Sig = rt::Sig { name: "_the_condition_gift", params: &["understood", "memory"], positional: 2, vararg: false, kwarg: false };

/// A written present answer that still reads the condition the person was described by.
///
/// The rows for a named person (a dad, a mum) are one good paragraph each, and the condition is
/// in the line rather than in the taste table, so they pass through the same note the generic
/// rows do.
pub fn _present_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_reply = V::Undef;
    v_reply = { static SIG: rt::Sig = rt::Sig { name: "reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; let v_text = v_text.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    return Ok(self::_with_the_condition(&[v_text.clone(), v_understood.clone(), v_memory.clone()])?);
}) };
    return Ok(v_reply.clone());
}
static SIG__present_answer: rt::Sig = rt::Sig { name: "_present_answer", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The present a verdict ask names, without the little words around it.
pub fn _the_thing_a_verdict_is_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_thing = V::Undef;
    v_found = rt::method(&rt::g(n::G_A_VERDICT_THING), "search", &[rt::str(&{ let o85 = v_line.clone(); if rt::truthy(&o85) { o85 } else { rt::k(K + 8 /*  */).clone() } })], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(rt::k(K + 8 /*  */).clone());
    }
    v_thing = rt::method(rt::k(K + 29 /*   */), "join", &[rt::split(&rt::method(&v_found, "group", &[V::Int(1)], &[])?)?], &[])?;
    v_thing = rt::b(B::re_sub, &[rt::k(K + 33 /* ^(?:(?:that|it|this)\\s+)+ */).clone(), rt::k(K + 8 /*  */).clone(), v_thing.clone()], &[("flags", V::Int(2))])?;
    if rt::contains(rt::k(K + 34), &rt::lower(&v_thing)?)? {
        return Ok(rt::k(K + 8 /*  */).clone());
    }
    if (!rt::truthy(&v_thing) || !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 35 /* [a-z]{3} */).clone(), v_thing.clone(), V::Int(2)], &[])?)) {
        return Ok(rt::k(K + 8 /*  */).clone());
    }
    return Ok(v_thing.clone());
}
static SIG__the_thing_a_verdict_is_about: rt::Sig = rt::Sig { name: "_the_thing_a_verdict_is_about", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The age of the one person the chat holds an age for, or None.
///
/// A verdict ask names no person - "would a scooter be too much" is about the present the last
/// answer was for - so the person is read off the chat instead: when the store holds the age of
/// exactly one person, that is who the present is for. Two ages and there is no saying which,
/// and the answer stands down rather than judging the wrong child's present.
pub fn _the_only_age_in_the_store(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_ages = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_held = V::Undef;
    v_ages = V::list(vec![]);
    'l90: for x86 in rt::iter(&{ let o87 = rt::get(&{ let o89 = v_memory.clone(); if rt::truthy(&o89) { o89 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 36 /* others */))?; if rt::truthy(&o87) { o87 } else { rt::k(K + 24).clone() } })? {
        v_entry = x86;
        if (rt::isa(&v_entry, &[B::dict]) && rt::truthy(&crate::memory::people::_with_an_age(&[v_entry.clone()])?)) {
            let _ = rt::method(&v_ages, "append", &[crate::memory::people::_age(&[v_entry.clone()])?], &[])?;
        }
    }
    v_held = rt::get(&{ let o92 = v_memory.clone(); if rt::truthy(&o92) { o92 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 37 /* their_age */))?;
    if (rt::isa(&v_held, &[B::dict]) && rt::truthy(&crate::memory::people::_with_an_age(&[v_held.clone()])?)) {
        let _ = rt::method(&v_ages, "append", &[crate::memory::people::_age(&[v_held.clone()])?], &[])?;
    }
    if (rt::eq(&V::int(rt::len(&v_ages)?), &V::Int(1)) && !rt::is_none(&rt::index(&v_ages, &V::Int(0))?)) {
        return Ok(rt::index(&v_ages, &V::Int(0))?);
    }
    return Ok(V::None);
}
static SIG__the_only_age_in_the_store: rt::Sig = rt::Sig { name: "_the_only_age_in_the_store", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the thing named is one of the picks the age's row already puts on the table.
pub fn _a_pick_for_that_age(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_pool = a[0].clone();
    let mut v_thing = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_low = V::Undef;
    if (!rt::truthy(&v_pool) || !rt::truthy(&v_thing)) {
        return Ok(V::Bool(false));
    }
    v_thing = rt::b(B::re_sub, &[rt::k(K + 38 /* ^(?:a|an|the|my|some)\\s+ */).clone(), rt::k(K + 8 /*  */).clone(), rt::strip(&v_thing)?], &[("flags", V::Int(2))])?;
    v_words = V::list({ let mut l93: Vec<V> = Vec::new();
    for x94 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 39 /* [a-z]+ */).clone(), rt::lower(&v_thing)?], &[])?)? {
    let v_word = x94;
    if !(rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))? && !rt::contains(&rt::g(n::G_NOT_THE_THING), &v_word)?) { continue; }
    l93.push(v_word.clone());
    }
l93 });
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(false));
    }
    v_low = rt::lower(&v_pool)?;
    return Ok(V::Bool({ let mut r95 = false;
    'g95: for x96 in rt::iter(&v_words)? {
    let v_word = x96;
    if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 40 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 41 /* s?\\b */))?, v_low.clone()], &[])?) { r95 = true; break 'g95; }
    }
r95 }));
}
static SIG__a_pick_for_that_age: rt::Sig = rt::Sig { name: "_a_pick_for_that_age", params: &["pool", "thing"], positional: 2, vararg: false, kwarg: false };

/// A yes to a verdict ask about a pick the age row already listed, or None to stand down.
pub fn the_verdict_on_a_present(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_held = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_age = V::Undef;
    let mut v_pool_of_words = V::Undef;
    v_line = self::_said_line(&[v_understood.clone()])?;
    if !rt::truthy(&rt::method(&rt::g(n::G_A_VERDICT_ON_A_PRESENT), "search", &[v_line.clone()], &[])?) {
        return Ok(V::None);
    }
    v_thing = self::_the_thing_a_verdict_is_about(&[v_line.clone()])?;
    v_held = { let o98 = self::_an_age_in_the_line(&[v_understood.clone()])?; if rt::truthy(&o98) { o98 } else { { let o97 = crate::memory::people::the_age_of_the_person_they_mean(&[v_memory.clone(), v_understood.clone()])?; if rt::truthy(&o97) { o97 } else { self::_the_only_age_in_the_store(&[v_memory.clone()])? } } } };
    if !rt::truthy(&v_held) {
        return Ok(V::None);
    }
    v_pool = self::_gift_for_an_age(&[v_held.clone()])?;
    if !rt::truthy(&v_thing) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::_a_pick_for_that_age(&[v_pool.clone(), v_thing.clone()])?) {
        return Ok(V::None);
    }
    v_age = if rt::eq(&rt::b(B::float, &[v_held.clone()], &[])?, &rt::b(B::int, &[v_held.clone()], &[])?) { rt::str(&rt::b(B::int, &[v_held.clone()], &[])?) } else { rt::str(&v_held) };
    if rt::lt(&v_held, &V::Int(1))? {
        v_age = rt::k(K + 42 /* a baby */).clone();
    } else {
        if rt::eq(&v_held, &V::Int(1)) {
            v_age = rt::k(K + 43 /* one */).clone();
        }
    }
    v_pool_of_words = if rt::truthy(&rt::method(&rt::g(n::G_A_VERDICT_ABOUT_MONEY), "search", &[v_line.clone()], &[])?) { rt::g(n::G_MONEY_VERDICT_YES) } else { rt::g(n::G_VERDICT_YES) };
    return Ok(rt::method(&crate::compose::pick(&[v_pool_of_words.clone(), v_memory.clone(), v_line.clone()])?, "format", &[], &[("age", v_age.clone()), ("thing", v_thing.clone())])?);
}
static SIG_the_verdict_on_a_present: rt::Sig = rt::Sig { name: "the_verdict_on_a_present", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A generic gift answer that names the hobby when the chat has already said one.
///
/// Every "what should i get her" row ends the same way when it knows nothing: a safe list and a
/// note to buy into what they are into. When the chat has just said what they are into, the
/// picks for that hobby are the answer, and INTEREST_GIFTS already holds them, so the rows share
/// this instead of each learning the table.
pub fn _gift_row(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_fallback = a[0].clone();
    let mut v_reply = V::Undef;
    v_reply = { static SIG: rt::Sig = rt::Sig { name: "reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; let v_fallback = v_fallback.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_verdict = V::Undef;
    let mut v_cheap = V::Undef;
    let mut v_baby = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_picks = V::Undef;
    v_verdict = self::the_verdict_on_a_present(&[v_memory.clone(), v_understood.clone()])?;
    if rt::truthy(&v_verdict) {
        return Ok(v_verdict.clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_VERDICT_ON_A_PRESENT), "search", &[self::_said_line(&[v_understood.clone()])?], &[])?) {
        return Ok(V::None);
    }
    if !rt::truthy(&crate::understanding::topics::gift_ask(&[v_understood.clone()])?) {
        if rt::truthy(&rt::method(&rt::g(n::G_A_CARD_IS_NOT_A_PRESENT), "search", &[self::_said_line(&[v_understood.clone()])?], &[])?) {
            return Ok(V::None);
        }
        return Ok(v_fallback.clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_PRICE_SAID), "search", &[self::_said_line(&[v_understood.clone()])?], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_CHEAP_ASK), "search", &[self::_said_line(&[v_understood.clone()])?], &[])?) {
        v_cheap = self::_gift_cheap(&[v_memory.clone(), v_understood.clone()])?;
        return Ok(if rt::truthy(&v_cheap) { self::_with_the_condition(&[v_cheap.clone(), v_understood.clone(), v_memory.clone()])? } else { V::None });
    }
    if !rt::truthy(&self::_knows_a_taste(&[v_memory.clone(), v_understood.clone()])?) {
        v_baby = self::_the_newborn_present(&[v_memory.clone(), v_understood.clone()])?;
        if rt::truthy(&v_baby) {
            return Ok(self::_with_the_condition(&[v_baby.clone(), v_understood.clone(), v_memory.clone()])?);
        }
        v_pool = self::_gift_for_an_age(&[{ let o99 = self::_an_age_in_the_line(&[v_understood.clone()])?; if rt::truthy(&o99) { o99 } else { crate::memory::people::the_age_of_the_person_they_mean(&[v_memory.clone(), v_understood.clone()])? } }])?;
        if rt::truthy(&v_pool) {
            return Ok(self::_with_the_condition(&[v_pool.clone(), v_understood.clone(), v_memory.clone()])?);
        }
        if rt::truthy(&self::_only_a_them_says_who(&[v_understood.clone()])?) {
            return Ok(V::None);
        }
        return Ok(self::_with_the_condition(&[v_fallback.clone(), v_understood.clone(), v_memory.clone()])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_PRICE_SAID), "search", &[self::_said_line(&[v_understood.clone()])?], &[])?) {
        return Ok(V::None);
    }
    v_picks = self::present_known(&[self::_the_tastes(&[v_memory.clone(), v_understood.clone()])?, v_memory.clone(), v_understood.clone()])?;
    return Ok(self::_with_the_condition(&[{ let o100 = v_picks.clone(); if rt::truthy(&o100) { o100 } else { v_fallback.clone() } }, v_understood.clone(), v_memory.clone()])?);
}) };
    return Ok(v_reply.clone());
}
static SIG__gift_row: rt::Sig = rt::Sig { name: "_gift_row", params: &["fallback"], positional: 1, vararg: false, kwarg: false };

/// True when the only person the line names is "them", so the store is the whole answer.
pub fn _only_a_them_says_who(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    if !rt::truthy(&rt::method(&rt::g(n::G_PLURAL_ONLY), "search", &[self::_said_line(&[v_understood.clone()])?], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::meets(&self::_the_words(&[self::_said_line(&[v_understood.clone()])?])?, &rt::sub(&rt::g(n::G_PERSON_WORDS), &rt::g(n::G_PLURAL_WORDS))?)?));
}
static SIG__only_a_them_says_who: rt::Sig = rt::Sig { name: "_only_a_them_says_who", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The present for a baby the chat is already talking about, or None.
pub fn _the_newborn_present(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    if !rt::truthy(&crate::memory::newborn::the_thread_has_a_new_baby(&[v_memory.clone(), v_understood.clone()])?) {
        return Ok(V::None);
    }
    return Ok(self::_gift_for_an_age(&[V::Float(0.5)])?);
}
static SIG__the_newborn_present: rt::Sig = rt::Sig { name: "_the_newborn_present", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A present answer, plus what the person's condition changes about the pick.
pub fn _with_the_condition(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_note = V::Undef;
    let mut v_drop = V::Undef;
    let mut v_answer = V::Undef;
    let mut v_phrase = V::Undef;
    if !rt::truthy(&v_text) {
        return Ok(v_text.clone());
    }
    let w101 = self::_the_condition_gift(&[v_understood.clone(), v_memory.clone()])?;
    let u101 = rt::unpack(&w101, 2)?;
    v_note = u101[0].clone();
    v_drop = u101[1].clone();
    if (!rt::truthy(&v_note) || rt::contains(&rt::lower(&rt::str(&v_text))?, &rt::lower(&v_note)?)?) {
        return Ok(v_text.clone());
    }
    v_answer = rt::str(&v_text);
    'l103: for x102 in rt::iter(&v_drop)? {
        v_phrase = x102;
        v_answer = rt::method(&v_answer, "replace", &[v_phrase.clone(), rt::k(K + 8 /*  */).clone()], &[])?;
    }
    return Ok(rt::add(&rt::add(&rt::method(&v_answer, "rstrip", &[], &[])?, rt::k(K + 29 /*   */))?, &v_note)?);
}
static SIG__with_the_condition: rt::Sig = rt::Sig { name: "_with_the_condition", params: &["text", "understood", "memory"], positional: 3, vararg: false, kwarg: false };

pub fn _gift_anyone(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_picks = V::Undef;
    let mut v_held = V::Undef;
    let mut v_pool = V::Undef;
    if !rt::truthy(&crate::understanding::topics::gift_ask(&[v_understood.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_knows_a_taste(&[v_memory.clone(), v_understood.clone()])?) {
        v_picks = self::present_known(&[self::_the_tastes(&[v_memory.clone(), v_understood.clone()])?, v_memory.clone(), v_understood.clone()])?;
        if rt::truthy(&v_picks) {
            return Ok(v_picks.clone());
        }
        return Ok(V::None);
    }
    v_held = crate::memory::people::the_age_of_the_person_they_mean(&[v_memory.clone(), v_understood.clone()])?;
    v_pool = { let o104 = self::_gift_for_an_age(&[v_held.clone()])?; if rt::truthy(&o104) { o104 } else { self::_the_newborn_present(&[v_memory.clone(), v_understood.clone()])? } };
    if rt::truthy(&v_pool) {
        return Ok(self::_with_the_condition(&[v_pool.clone(), v_understood.clone(), v_memory.clone()])?);
    }
    if rt::truthy(&crate::memory::people::a_child_the_chat_is_about(&[v_memory.clone(), v_understood.clone()])?) {
        return Ok(self::_with_the_condition(&[rt::g(n::G_CHILD_GIFT), v_understood.clone(), v_memory.clone()])?);
    }
    return Ok(self::_with_the_condition(&[rt::g(n::G__GIFT_ANYONE), v_understood.clone(), v_memory.clone()])?);
}
static SIG__gift_anyone: rt::Sig = rt::Sig { name: "_gift_anyone", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _laptop_general(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    return Ok(rt::k(K + 44).clone());
}
static SIG__laptop_general: rt::Sig = rt::Sig { name: "_laptop_general", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _openings(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_pools = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_row = V::Undef;
    v_out = V::list(vec![]);
    'l106: for x105 in rt::iter(&v_pools)? {
        v_pool = x105;
        'l108: for x107 in rt::iter(&if rt::isa(&v_pool, &[B::str]) { V::tuple(vec![v_pool.clone()]) } else { v_pool.clone() })? {
            v_row = x107;
            if (rt::isa(&v_row, &[B::str]) && rt::gt(&V::int(rt::len(&rt::strip(&v_row)?)?), &V::Int(20))?) {
                let _ = rt::method(&v_out, "append", &[rt::slice(&rt::method(rt::k(K + 29 /*   */), "join", &[rt::split(&v_row)?], &[])?, &V::None, &V::Int(28), &V::None)?], &[])?;
            }
        }
    }
    return Ok(rt::b(B::tuple, &[v_out.clone()], &[])?);
}
static SIG__openings: rt::Sig = rt::Sig { name: "_openings", params: &[], positional: 0, vararg: true, kwarg: false };

/// Whether the answer on the screen is one of the present lists, rather than talk around one.
pub fn a_present_was_answered(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_said = V::Undef;
    let _ = rt::import_from(crate::memory::ID, "last_bot")?;
    v_said = rt::method(rt::k(K + 29 /*   */), "join", &[rt::split(&rt::str(&{ let o109 = crate::memory::last_bot(&[v_memory.clone()])?; if rt::truthy(&o109) { o109 } else { rt::k(K + 8 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r110 = false;
    'g110: for x111 in rt::iter(&rt::g(n::G_PRESENT_OPENINGS))? {
    let v_opening = x111;
    if rt::contains(&v_said, &v_opening)? { r110 = true; break 'g110; }
    }
r110 }));
}
static SIG_a_present_was_answered: rt::Sig = rt::Sig { name: "a_present_was_answered", params: &["memory"], positional: 1, vararg: false, kwarg: false };

pub fn _smart_meter_how(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o113 = rt::get(&v_understood, rt::k(K + 20 /* text */))?; if rt::truthy(&o113) { o113 } else { { let o112 = rt::get(&v_understood, rt::k(K + 19 /* clean */))?; if rt::truthy(&o112) { o112 } else { rt::k(K + 8 /*  */).clone() } } } }))?;
    v_words = { let o114 = rt::get(&v_understood, rt::k(K + 45 /* words */))?; if rt::truthy(&o114) { o114 } else { V::list(vec![]) } };
    if ({ let mut r115 = false;
    'g115: for x116 in rt::iter(&rt::g(n::G__METER_FAULT))? {
    let v_word = x116;
    if rt::contains(&v_said, &v_word)? { r115 = true; break 'g115; }
    }
r115 } || rt::contains(&v_said, rt::k(K + 46 /* not working */))?) {
        return Ok(rt::k(K + 47).clone());
    }
    if { let mut r117 = false;
    'g117: for x118 in rt::iter(&v_words)? {
    let v_word = x118;
    if rt::contains(&rt::g(n::G__METER_READ), &v_word)? { r117 = true; break 'g117; }
    }
r117 } {
        return Ok(rt::k(K + 48).clone());
    }
    return Ok(rt::k(K + 8 /*  */).clone());
}
static SIG__smart_meter_how: rt::Sig = rt::Sig { name: "_smart_meter_how", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Whether the line asks about `name` and names no occasion of its own.
pub fn _bare_decision(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_name = a[1].clone();
    let mut v_ask = a[2].clone();
    let mut v_rest = V::Undef;
    let mut v_phrase = V::Undef;
    v_rest = v_said.clone();
    'l120: for x119 in rt::iter(&rt::add(&V::tuple(vec![v_name.clone()]), &rt::b(B::tuple, &[v_ask.clone()], &[])?)?)? {
        v_phrase = x119;
        v_phrase = rt::strip(&v_phrase)?;
        if rt::truthy(&v_phrase) {
            v_rest = rt::b(B::re_sub, &[rt::add(&rt::add(rt::k(K + 40 /* \\b */), &rt::b(B::re_escape, &[v_phrase.clone()], &[])?)?, rt::k(K + 40 /* \\b */))?, rt::k(K + 29 /*   */).clone(), v_rest.clone()], &[])?;
        }
    }
    return Ok(V::Bool({ let mut r121 = true;
    'g121: for x122 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 49 /* [a-z0-9']+ */).clone(), v_rest.clone()], &[])?)? {
    let v_word = x122;
    if !rt::contains(&rt::g(n::G__DECISION_WORDS), &v_word)? { r121 = false; break 'g121; }
    }
r121 }));
}
static SIG__bare_decision: rt::Sig = rt::Sig { name: "_bare_decision", params: &["said", "name", "ask"], positional: 3, vararg: false, kwarg: false };

/// The longest name the line holds, and the reply it belongs to.
pub fn _longest_match_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_table = a[1].clone();
    let mut v_best = V::Undef;
    let mut v_longest = V::Undef;
    let mut v_found = V::Undef;
    let mut v_names = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_name = V::Undef;
    let p123_0 = V::None;
    let p123_1 = V::Int(-1);
    let p123_2 = rt::k(K + 8 /*  */).clone();
    v_best = p123_0;
    v_longest = p123_1;
    v_found = p123_2;
    'l125: for x124 in rt::iter(&v_table)? {
        let w126 = x124;
        let u126 = rt::unpack(&w126, 2)?;
        v_names = u126[0].clone();
        v_reply = u126[1].clone();
        'l128: for x127 in rt::iter(&v_names)? {
            v_name = x127;
            v_name = rt::strip(&v_name)?;
            if (rt::gt(&V::int(rt::len(&v_name)?), &v_longest)? && rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 40 /* \\b */), &rt::b(B::re_escape, &[v_name.clone()], &[])?)?, rt::k(K + 40 /* \\b */))?, v_said.clone()], &[])?)) {
                let p129_0 = v_reply.clone();
                let p129_1 = V::int(rt::len(&v_name)?);
                let p129_2 = v_name.clone();
                v_best = p129_0;
                v_longest = p129_1;
                v_found = p129_2;
            }
        }
    }
    return Ok(V::tuple(vec![v_best.clone(), v_found.clone()]));
}
static SIG__longest_match_named: rt::Sig = rt::Sig { name: "_longest_match_named", params: &["said", "table"], positional: 2, vararg: false, kwarg: false };

/// The row whose name covers the most of the line: "steam cleaner" is not "a cleaner".
pub fn _longest_match(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_table = a[1].clone();
    let mut v_best = V::Undef;
    let mut v_longest = V::Undef;
    let mut v_names = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_name = V::Undef;
    let p130_0 = V::None;
    let p130_1 = V::Int(-1);
    v_best = p130_0;
    v_longest = p130_1;
    'l132: for x131 in rt::iter(&v_table)? {
        let w133 = x131;
        let u133 = rt::unpack(&w133, 2)?;
        v_names = u133[0].clone();
        v_reply = u133[1].clone();
        'l135: for x134 in rt::iter(&v_names)? {
            v_name = x134;
            v_name = rt::strip(&v_name)?;
            if (rt::gt(&V::int(rt::len(&v_name)?), &v_longest)? && rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 40 /* \\b */), &rt::b(B::re_escape, &[v_name.clone()], &[])?)?, rt::k(K + 40 /* \\b */))?, v_said.clone()], &[])?)) {
                let p136_0 = v_reply.clone();
                let p136_1 = V::int(rt::len(&v_name)?);
                v_best = p136_0;
                v_longest = p136_1;
            }
        }
    }
    return Ok(v_best.clone());
}
static SIG__longest_match: rt::Sig = rt::Sig { name: "_longest_match", params: &["said", "table"], positional: 2, vararg: false, kwarg: false };

/// The price question, said to a shop or said to a trader.
///
/// A shop has a price tag and a margin, so the ask is one question, the display model and the
/// readiness to walk away. A trader has a quote and a diary, so it is the materials, the dates
/// and the deposit. STYLE asks for the answer first, and it is not the same sentence for both.
pub fn _haggle(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_reading = V::Undef;
    let mut v_said = V::Undef;
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_said = rt::lower(&rt::join(rt::k(K + 29 /*   */), { let mut l138: Vec<V> = Vec::new();
    for x139 in rt::iter(&V::tuple(vec![rt::get(&v_reading, rt::k(K + 19 /* clean */))?, rt::get(&v_reading, rt::k(K + 20 /* text */))?, rt::method(rt::k(K + 29 /*   */), "join", &[{ let o140 = rt::get(&v_reading, rt::k(K + 45 /* words */))?; if rt::truthy(&o140) { o140 } else { rt::k(K + 24).clone() } }], &[])?]))? {
    let v_part = x139;
    l138.push(rt::str(&v_part));
    }
l138 })?)?;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 50 /* \\brude\\b|\\bawkward\\b|\\bembarrass */).clone(), v_said.clone()], &[])?) {
        return Ok(rt::k(K + 51).clone());
    }
    if { let mut r141 = false;
    'g141: for x142 in rt::iter(&rt::g(n::G__TRADER_WORDS))? {
    let v_word = x142;
    if rt::contains(&v_said, &v_word)? { r141 = true; break 'g141; }
    }
r141 } {
        return Ok(rt::k(K + 52).clone());
    }
    return Ok(rt::k(K + 53).clone());
}
static SIG__haggle: rt::Sig = rt::Sig { name: "_haggle", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The maths for the bigger thing the line names, or None when it names none of these.
pub fn _choice_value(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_reading = V::Undef;
    let mut v_said = V::Undef;
    let mut v_row = V::Undef;
    let mut v_name = V::Undef;
    let mut v_names = V::Undef;
    let mut v_answer = V::Undef;
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_said = rt::lower(&rt::join(rt::k(K + 29 /*   */), { let mut l144: Vec<V> = Vec::new();
    for x145 in rt::iter(&V::tuple(vec![rt::get(&v_reading, rt::k(K + 19 /* clean */))?, rt::get(&v_reading, rt::k(K + 20 /* text */))?, rt::method(rt::k(K + 29 /*   */), "join", &[{ let o146 = rt::get(&v_reading, rt::k(K + 45 /* words */))?; if rt::truthy(&o146) { o146 } else { rt::k(K + 24).clone() } }], &[])?]))? {
    let v_part = x145;
    l144.push(rt::str(&v_part));
    }
l144 })?)?;
    let w147 = self::_longest_match_named(&[v_said.clone(), rt::g(n::G_CHOICE_VALUE)])?;
    let u147 = rt::unpack(&w147, 2)?;
    v_row = u147[0].clone();
    v_name = u147[1].clone();
    if (!rt::is_none(&v_row) && rt::truthy(&rt::method(&rt::g(n::G__ACTION_NAME), "search", &[v_name.clone()], &[])?) && !rt::truthy(&self::_bare_decision(&[v_said.clone(), v_name.clone(), rt::g(n::G_APPLIANCE_ASK)])?)) {
        return Ok(V::None);
    }
    if (!rt::is_none(&v_row) && { let mut r148 = false;
    'g148: for x149 in rt::iter(&rt::g(n::G__DRYER_WORDS))? {
    let v_word = x149;
    if rt::contains(&v_said, &v_word)? { r148 = true; break 'g148; }
    }
r148 }) {
        'l151: for x150 in rt::iter(&rt::g(n::G_CHOICE_VALUE))? {
            let w152 = x150;
            let u152 = rt::unpack(&w152, 2)?;
            v_names = u152[0].clone();
            v_answer = u152[1].clone();
            if { let mut r153 = false;
            'g153: for x154 in rt::iter(&v_names)? {
            let v_name = x154;
            if (rt::contains(&v_name, rt::k(K + 54 /* dryer */))? || rt::contains(&v_name, rt::k(K + 55 /* drier */))?) { r153 = true; break 'g153; }
            }
r153 } {
                return Ok(v_answer.clone());
            }
        }
    }
    return Ok(v_row.clone());
}
static SIG__choice_value: rt::Sig = rt::Sig { name: "_choice_value", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The trade for the appliance the line names, or None when it names none of these.
pub fn _appliance_value(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_reading = V::Undef;
    let mut v_said = V::Undef;
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_said = rt::lower(&rt::join(rt::k(K + 29 /*   */), { let mut l156: Vec<V> = Vec::new();
    for x157 in rt::iter(&V::tuple(vec![rt::get(&v_reading, rt::k(K + 19 /* clean */))?, rt::get(&v_reading, rt::k(K + 20 /* text */))?, rt::method(rt::k(K + 29 /*   */), "join", &[{ let o158 = rt::get(&v_reading, rt::k(K + 45 /* words */))?; if rt::truthy(&o158) { o158 } else { rt::k(K + 24).clone() } }], &[])?]))? {
    let v_part = x157;
    l156.push(rt::str(&v_part));
    }
l156 })?)?;
    return Ok(self::_longest_match(&[v_said.clone(), rt::g(n::G_APPLIANCE_VALUE)])?);
}
static SIG__appliance_value: rt::Sig = rt::Sig { name: "_appliance_value", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Where a small everyday thing is bought, or None when the line names none of them.
///
/// "where can i buy a stamp" is a where question with a short answer - a post office counter -
/// and the price-comparison advice is written for something with a model, a warranty and a
/// "was £500" tag, which a stamp, a card and a sleeping bag do not have. One table, read by one
/// row, so a new everyday thing is a line here rather than a row of its own.
pub fn _everyday_where(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_reading = V::Undef;
    let mut v_said = V::Undef;
    let mut v_inside = V::Undef;
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_said = rt::lower(&rt::join(rt::k(K + 29 /*   */), { let mut l160: Vec<V> = Vec::new();
    for x161 in rt::iter(&V::tuple(vec![rt::get(&v_reading, rt::k(K + 19 /* clean */))?, rt::get(&v_reading, rt::k(K + 20 /* text */))?, rt::method(rt::k(K + 29 /*   */), "join", &[{ let o162 = rt::get(&v_reading, rt::k(K + 45 /* words */))?; if rt::truthy(&o162) { o162 } else { rt::k(K + 24).clone() } }], &[])?]))? {
    let v_part = x161;
    l160.push(rt::str(&v_part));
    }
l160 })?)?;
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    v_inside = rt::method(&rt::g(n::G__INSIDE), "search", &[v_said.clone()], &[])?;
    if (rt::truthy(&v_inside) && !rt::contains(&rt::g(n::G__SHOP_PLACES), &rt::method(&v_inside, "group", &[V::Int(1)], &[])?)?) {
        return Ok(V::None);
    }
    if (rt::contains(&rt::split(&v_said)?, rt::k(K + 56 /* find */))? && rt::truthy(&rt::method(&rt::g(n::G__MINE), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    return Ok(self::_longest_match(&[v_said.clone(), rt::g(n::G_EVERYDAY_WHERE)])?);
}
static SIG__everyday_where: rt::Sig = rt::Sig { name: "_everyday_where", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The present pool for an age in years, or None when there is no age to go on.
pub fn _gift_for_an_age(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_age = a[0].clone();
    if rt::is_none(&v_age) {
        return Ok(V::None);
    }
    if rt::lt(&v_age, &V::Int(1))? {
        return Ok(rt::k(K + 57).clone());
    }
    if rt::ge(&v_age, &V::Int(20))? {
        return Ok(rt::g(n::G_GROWN_GIFT));
    }
    if rt::ge(&v_age, &V::Int(13))? {
        return Ok(rt::g(n::G_TEEN_GIFT));
    }
    return Ok(if rt::le(&v_age, &V::Int(2))? { rt::g(n::G_TODDLER_GIFT) } else { rt::g(n::G_CHILD_GIFT) });
}
static SIG__gift_for_an_age: rt::Sig = rt::Sig { name: "_gift_for_an_age", params: &["age"], positional: 1, vararg: false, kwarg: false };

/// The age the line itself says, in years, or None.
///
/// A baby is asked for in months ("what do you get a 6 month old"), and "for her 9th birthday"
/// says the age in the day as plainly as "a 9 year old" does.
pub fn _an_age_in_the_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_number = V::Undef;
    let mut v_line = V::Undef;
    let mut v_turning = V::Undef;
    let mut v_age = V::Undef;
    'l167: for x163 in rt::iter(&{ let o164 = rt::get(&{ let o166 = v_understood.clone(); if rt::truthy(&o166) { o166 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 58 /* numbers */))?; if rt::truthy(&o164) { o164 } else { V::list(vec![]) } })? {
        v_number = x163;
        if rt::eq_str(&rt::get(&v_number, rt::k(K + 60 /* unit */))?, "months") {
            return Ok(rt::div(&rt::get(&v_number, rt::k(K + 61 /* value */))?, &V::Float(12.0))?);
        }
        if rt::eq_str(&rt::get(&v_number, rt::k(K + 60 /* unit */))?, "years") {
            return Ok(rt::get(&v_number, rt::k(K + 61 /* value */))?);
        }
    }
    v_line = rt::method(rt::k(K + 29 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o168 = rt::get(&{ let o170 = v_understood.clone(); if rt::truthy(&o170) { o170 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 19 /* clean */))?; if rt::truthy(&o168) { o168 } else { rt::k(K + 8 /*  */).clone() } }))?)?], &[])?;
    v_turning = rt::method(&rt::g(n::G_TURNING), "search", &[v_line.clone()], &[])?;
    if rt::truthy(&v_turning) {
        v_age = rt::b(B::int, &[rt::method(&v_turning, "group", &[rt::k(K + 63 /* age */).clone()], &[])?], &[])?;
        if ({ let c171_0 = V::Int(0); let c171_1 = v_age.clone(); rt::le(&c171_0, &c171_1)? && { let c171_2 = V::Int(120); rt::le(&c171_1, &c171_2)? } } && { let mut r172 = false;
        'g172: for x173 in rt::iter(&{ let o174 = rt::get(&{ let o176 = v_understood.clone(); if rt::truthy(&o176) { o176 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 58 /* numbers */))?; if rt::truthy(&o174) { o174 } else { V::list(vec![]) } })? {
        let v_number = x173;
        if rt::eq(&rt::get(&v_number, rt::k(K + 61 /* value */))?, &v_age) { r172 = true; break 'g172; }
        }
r172 }) {
            return Ok(v_age.clone());
        }
    }
    return Ok(V::None);
}
static SIG__an_age_in_the_line: rt::Sig = rt::Sig { name: "_an_age_in_the_line", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the person the present is for is a child, with no age in the line.
///
/// The by-age row answers a line that says the age, and the person row answered every other
/// line with the grown-up list - so "what should i get my nephew", "a present for my grandson"
/// and "what should i get my child" were offered good coffee, a mug and woolly socks. The
/// person is enough to know that list is wrong; only the age can choose the right one, so this
/// decides which of the two answers the person row gives, not whether it answers.
pub fn _a_child_is_the_one_they_buy_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    v_words = self::_the_words(&[self::_said_line(&[v_understood.clone()])?])?;
    if rt::meets(&v_words, &rt::b(B::set, &[rt::g(n::G_CHILD_PEOPLE)], &[])?)? {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::meets(&v_words, &rt::const_set(rt::k(K + 64), true))?));
}
static SIG__a_child_is_the_one_they_buy_for: rt::Sig = rt::Sig { name: "_a_child_is_the_one_they_buy_for", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The person row, with the answer a child's present gets instead of the grown-up list.
///
/// Both answers keep everything else the row does - the hobby the chat has named, the age the
/// store already holds, the price and the cheap ask - because those are what make it a good
/// answer; only the last-resort list is swapped.
pub fn _the_person_row(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_adult = a[0].clone();
    let mut v_child = a[1].clone();
    let mut v_grown_up = V::Undef;
    let mut v_young = V::Undef;
    let mut v_reply = V::Undef;
    v_grown_up = self::_gift_row(&[v_adult.clone()])?;
    v_young = self::_gift_row(&[v_child.clone()])?;
    v_reply = { static SIG: rt::Sig = rt::Sig { name: "reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; let v_grown_up = v_grown_up.clone(); let v_young = v_young.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_chosen = V::Undef;
    v_chosen = if rt::truthy(&self::_a_child_is_the_one_they_buy_for(&[v_understood.clone()])?) { v_young.clone() } else { v_grown_up.clone() };
    return Ok(rt::call(&v_chosen.clone(), &[v_memory.clone(), v_understood.clone()], &[])?);
}) };
    return Ok(v_reply.clone());
}
static SIG__the_person_row: rt::Sig = rt::Sig { name: "_the_person_row", params: &["adult", "child"], positional: 2, vararg: false, kwarg: false };

/// The number of years a matched age says, counting a word as a number.
pub fn _an_age_given(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    if rt::truthy(&rt::method(&v_said, "isdigit", &[], &[])?) {
        return Ok(rt::b(B::int, &[v_said.clone()], &[])?);
    }
    return Ok(rt::get(&rt::g(n::G__SAID_AS_WORDS), &v_said)?);
}
static SIG__an_age_given: rt::Sig = rt::Sig { name: "_an_age_given", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The age a line gives, as a number of years, or None when it gives none.
pub fn _an_age_said_in_the_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_months = V::Undef;
    let mut v_name = V::Undef;
    let mut v_age = V::Undef;
    v_found = rt::method(&rt::g(n::G__AN_AGE_SAID), "search", &[rt::lower(&rt::str(&{ let o177 = v_line.clone(); if rt::truthy(&o177) { o177 } else { rt::k(K + 8 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&v_found, "group", &[rt::k(K + 59 /* months */).clone()], &[])?) {
        v_months = self::_an_age_given(&[rt::method(&v_found, "group", &[rt::k(K + 59 /* months */).clone()], &[])?])?;
        return Ok(if rt::truthy(&v_months) { rt::div(&v_months, &V::Float(12.0))? } else { V::None });
    }
    'l179: for x178 in rt::iter(rt::k(K + 65))? {
        v_name = x178;
        if rt::truthy(&rt::method(&v_found, "group", &[v_name.clone()], &[])?) {
            v_age = self::_an_age_given(&[rt::method(&v_found, "group", &[v_name.clone()], &[])?])?;
            return Ok(if !rt::is_none(&v_age) { rt::b(B::float, &[v_age.clone()], &[])? } else { V::None });
        }
    }
    return Ok(V::None);
}
static SIG__an_age_said_in_the_line: rt::Sig = rt::Sig { name: "_an_age_said_in_the_line", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the line gives an age at all, however it says it.
///
/// "4 yr old", "hes 4", "his 5th birthday", "aged 8", "a two year old" and "6 months old" are
/// one fact, and it is the fact that decides which present pool answers. The row keyed only on
/// the literal "4 year old", so every other shape fell through to the grown-up list, which
/// offers a four-year-old good coffee and woolly socks. A grown-up named by an ordinal birthday
/// ("her 60th", "my son for his 30th") does not match, so the person row keeps those.
pub fn _names_a_childs_age(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_text = V::Undef;
    if rt::isa(&v_line, &[B::dict]) {
        v_line = { let o181 = rt::get(&v_line, rt::k(K + 19 /* clean */))?; if rt::truthy(&o181) { o181 } else { { let o180 = rt::get(&v_line, rt::k(K + 20 /* text */))?; if rt::truthy(&o180) { o180 } else { rt::k(K + 8 /*  */).clone() } } } };
    }
    v_text = rt::lower(&rt::str(&{ let o182 = v_line.clone(); if rt::truthy(&o182) { o182 } else { rt::k(K + 8 /*  */).clone() } }))?;
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__A_CHILDS_AGE), "search", &[v_text.clone()], &[])?)));
}
static SIG__names_a_childs_age: rt::Sig = rt::Sig { name: "_names_a_childs_age", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the age row is the one to answer, and not the person row standing beside it.
///
/// Two questions look alike and are not: "what should i get my niece, shes 6" is an age
/// question, and "what should i get my niece for her birthday" is not - the child list the
/// person row already holds is the right answer there, and an age pool would be a guess. So a
/// line that names a child and gives no age stands this row down.
///
/// A line that gives no figure and names no child stands it down on nothing: that is the turn
/// after this row answered ("he likes lego and football", "budget 30 quid"), and the answer
/// the person already got carries on from it. A guard that asked again for an age refused
/// that turn and the chat fell to a neighbour instead - the adult-sport card on "football",
/// the budget bands on "40" - so the memory keeping this row's keys is what makes the narrow
/// guard the only safe one.
pub fn _this_row_answers_the_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_named = V::Undef;
    let mut v_age = V::Undef;
    if rt::isa(&v_line, &[B::dict]) {
        v_line = { let o184 = rt::get(&v_line, rt::k(K + 19 /* clean */))?; if rt::truthy(&o184) { o184 } else { { let o183 = rt::get(&v_line, rt::k(K + 20 /* text */))?; if rt::truthy(&o183) { o183 } else { rt::k(K + 8 /*  */).clone() } } } };
    }
    v_text = rt::lower(&rt::str(&{ let o185 = v_line.clone(); if rt::truthy(&o185) { o185 } else { rt::k(K + 8 /*  */).clone() } }))?;
    if !rt::truthy(&v_text) {
        return Ok(V::Bool(false));
    }
    v_named = self::_a_child_is_named(&[v_text.clone()])?;
    if !rt::truthy(&rt::method(&rt::g(n::G__A_CHILDS_AGE), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(!rt::truthy(&v_named)));
    }
    v_age = self::_an_age_said_in_the_line(&[v_text.clone()])?;
    if (rt::truthy(&v_named) && !rt::is_none(&v_age) && rt::gt(&v_age, &V::Int(19))?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__this_row_answers_the_line: rt::Sig = rt::Sig { name: "_this_row_answers_the_line", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the line names a child of someone (see CHILD_PEOPLE).
pub fn _a_child_is_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_person = V::Undef;
    v_words = rt::b(B::re_findall, &[rt::k(K + 18 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o186 = v_text.clone(); if rt::truthy(&o186) { o186 } else { rt::k(K + 8 /*  */).clone() } }))?], &[])?;
    'l188: for x187 in rt::iter(&rt::g(n::G_CHILD_PEOPLE))? {
        v_person = x187;
        if rt::contains(&v_person, rt::k(K + 29 /*   */))? {
            if rt::contains(&v_text, &v_person)? {
                return Ok(V::Bool(true));
            }
        } else {
            if rt::contains(&v_words, &v_person)? {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_child_is_named: rt::Sig = rt::Sig { name: "_a_child_is_named", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// A present for a named age: a toddler, a teenager and a 60-year-old want different things.
///
/// The row used to answer every "for a X year old" with scooters and duplo. The age is already
/// read off the line, so one entry can pick the right pool instead of treating a grown-up
/// birthday as a child's.
pub fn _gift_by_age(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_low = V::Undef;
    let mut v_chosen = V::Undef;
    v_low = rt::lower(&rt::str(&{ let o192 = rt::get(&{ let o194 = v_understood.clone(); if rt::truthy(&o194) { o194 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 19 /* clean */))?; if rt::truthy(&o192) { o192 } else { { let o189 = rt::get(&{ let o191 = v_understood.clone(); if rt::truthy(&o191) { o191 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 20 /* text */))?; if rt::truthy(&o189) { o189 } else { rt::k(K + 8 /*  */).clone() } } } }))?;
    v_chosen = self::_gift_for_an_age(&[{ let o195 = self::_an_age_in_the_line(&[v_understood.clone()])?; if rt::truthy(&o195) { o195 } else { self::_an_age_said_in_the_line(&[v_low.clone()])? } }])?;
    if rt::truthy(&v_chosen) {
        return Ok(v_chosen.clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 66 /* \\b(?:toddler|toddlers|preschool|preschooler|baby|babies)\\b */).clone(), v_low.clone()], &[])?) {
        return Ok(rt::g(n::G_TODDLER_GIFT));
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 67 /* \\b(?:teen|teens|teenager|teenagers|teenage)\\b */).clone(), v_low.clone()], &[])?) {
        return Ok(rt::g(n::G_TEEN_GIFT));
    }
    return Ok(rt::g(n::G_CHILD_GIFT));
}
static SIG__gift_by_age: rt::Sig = rt::Sig { name: "_gift_by_age", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The age row, and the card the next turn asks about instead of another present.
pub fn _the_age_row(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_card = V::Undef;
    v_card = self::the_card_after_a_present(&[v_understood.clone(), v_memory.clone(), V::None])?;
    if rt::truthy(&v_card) {
        return Ok(v_card.clone());
    }
    return Ok(self::_gift_by_age(&[v_memory.clone(), v_understood.clone()])?);
}
static SIG__the_age_row: rt::Sig = rt::Sig { name: "_the_age_row", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A wristwatch is not a film, and a smartwatch is a different question from a first watch.
pub fn _watch_help(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_forms = V::Undef;
    let mut v_said = V::Undef;
    v_forms = V::list({ let mut l196: Vec<V> = Vec::new();
    for x197 in rt::iter(rt::k(K + 68))? {
    let v_key = x197;
    l196.push(rt::lower(&rt::str(&{ let o198 = rt::get(&{ let o200 = v_understood.clone(); if rt::truthy(&o200) { o200 } else { V::dict(rt::Dict::default()) } }, &v_key)?; if rt::truthy(&o198) { o198 } else { rt::k(K + 8 /*  */).clone() } }))?);
    }
l196 });
    v_said = rt::method(rt::k(K + 29 /*   */), "join", &[v_forms.clone()], &[])?;
    if { let mut r201 = false;
    'g201: for x202 in rt::iter(&rt::g(n::G__WATCH_SMART))? {
    let v_word = x202;
    if rt::contains(&v_said, &v_word)? { r201 = true; break 'g201; }
    }
r201 } {
        return Ok(rt::g(n::G__WATCH_SMART_SAY));
    }
    if { let mut r203 = false;
    'g203: for x204 in rt::iter(&rt::g(n::G__WATCH_VERBS))? {
    let v_word = x204;
    if rt::contains(&v_said, &v_word)? { r203 = true; break 'g203; }
    }
r203 } {
        return Ok(V::None);
    }
    if { let mut r205 = false;
    'g205: for x206 in rt::iter(&v_forms)? {
    let v_form = x206;
    if rt::truthy(&rt::method(&rt::g(n::G__WATCH_VERB_SHAPE), "search", &[v_form.clone()], &[])?) { r205 = true; break 'g205; }
    }
r205 } {
        return Ok(V::None);
    }
    return Ok(rt::g(n::G__WATCH_PLAIN));
}
static SIG__watch_help: rt::Sig = rt::Sig { name: "_watch_help", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A price the way people write it: whole pounds stay whole.
pub fn _money(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_amount = a[0].clone();
    let r207: Result<(), rt::Exc> = 't207: {
        v_amount = rt::tr!('t207, rt::b(B::int, &[rt::tr!('t207, rt::b(B::round, &[rt::tr!('t207, rt::b(B::float, &[v_amount.clone()], &[]))], &[]))], &[]));
        Ok(())
    };
    if let Err(e207) = r207 {
        if e207.is(&[rt::Kind::TypeError, rt::Kind::ValueError]) {
            return Ok(rt::k(K + 8 /*  */).clone());
        } else
        {
        return Err(e207);
        }
    }
    return Ok(rt::rem(rt::k(K + 69 /* £%d */), &v_amount)?);
}
static SIG__money: rt::Sig = rt::Sig { name: "_money", params: &["amount"], positional: 1, vararg: false, kwarg: false };

/// "fishing", "fishing and gardening", "fishing, gardening and baking" - and no he or she.
pub fn _interest_phrase(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_interests = a[0].clone();
    let mut v_named = V::Undef;
    v_named = V::list({ let mut l208: Vec<V> = Vec::new();
    for x209 in rt::iter(&v_interests)? {
    let v_word = x209;
    if !rt::truthy(&v_word) { continue; }
    l208.push(rt::str(&v_word));
    }
l208 });
    if !rt::truthy(&v_named) {
        return Ok(rt::k(K + 8 /*  */).clone());
    }
    if rt::eq(&V::int(rt::len(&v_named)?), &V::Int(1)) {
        return Ok(rt::index(&v_named, &V::Int(0))?);
    }
    return Ok(rt::add(&rt::add(&rt::method(rt::k(K + 26 /* ,  */), "join", &[rt::slice(&v_named, &V::None, &V::Int(-1), &V::None)?], &[])?, rt::k(K + 70 /*  and  */))?, &rt::index(&v_named, &V::Int(-1))?)?);
}
static SIG__interest_phrase: rt::Sig = rt::Sig { name: "_interest_phrase", params: &["interests"], positional: 1, vararg: false, kwarg: false };

/// A present at a price: the picks that fit under it, or one good thing at that money.
///
/// The interest comes from the conversation ("he likes fishing" a turn earlier), so the limit is
/// answered about the same person the earlier answer was about, and it is never said back with a
/// pronoun that might be wrong.
pub fn present_within(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_money = a[0].clone();
    let mut v_interests = a[1].clone();
    let mut v_wanted = V::Undef;
    let mut v_fits = V::Undef;
    let mut v_interest = V::Undef;
    let mut v_item = V::Undef;
    let mut v_price = V::Undef;
    let mut v_listed = V::Undef;
    let mut v_band = V::Undef;
    let mut v_advice = V::Undef;
    v_wanted = self::_interest_phrase(&[v_interests.clone()])?;
    v_fits = V::list(vec![]);
    'l212: for x210 in rt::iter(&{ let o211 = v_interests.clone(); if rt::truthy(&o211) { o211 } else { rt::k(K + 24).clone() } })? {
        v_interest = x210;
        'l214: for x213 in rt::iter(&rt::method(&rt::g(n::G_INTEREST_GIFTS), "get", &[rt::lower(&rt::str(&v_interest))?, rt::k(K + 24).clone()], &[])?)? {
            let w215 = x213;
            let u215 = rt::unpack(&w215, 2)?;
            v_item = u215[0].clone();
            v_price = u215[1].clone();
            if (rt::le(&v_price, &v_money)? && !rt::contains(&v_fits, &V::tuple(vec![v_item.clone(), v_price.clone()]))?) {
                let _ = rt::method(&v_fits, "append", &[V::tuple(vec![v_item.clone(), v_price.clone()])], &[])?;
            }
        }
    }
    let _ = rt::method(&v_fits, "sort", &[], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["pair"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_pair = a[0].clone();
    Ok(rt::neg(&rt::index(&v_pair, &V::Int(1))?)?)
}) })])?;
    if rt::truthy(&v_fits) {
        v_listed = rt::join(rt::k(K + 26 /* ,  */), { let mut l216: Vec<V> = Vec::new();
        for x217 in rt::iter(&rt::slice(&v_fits, &V::None, &V::Int(2), &V::None)?)? {
        let u218 = rt::unpack(&x217, 2)?;
        let v_item = u218[0].clone();
        let v_price = u218[1].clone();
        l216.push(rt::rem(rt::k(K + 25 /* %s (%s) */), &V::tuple(vec![v_item.clone(), self::_money(&[v_price.clone()])?]))?);
        }
l216 })?;
        if (rt::ge(&v_money, &V::Int(40))? && rt::lt(&rt::index(&rt::index(&v_fits, &V::Int(0))?, &V::Int(1))?, &rt::div(&v_money, &V::Int(2))?)?) {
            return Ok(rt::rem(rt::k(K + 71), &V::tuple(vec![self::_money(&[v_money.clone()])?, v_wanted.clone(), v_listed.clone()]))?);
        }
        return Ok(rt::rem(rt::k(K + 72), &V::tuple(vec![self::_money(&[v_money.clone()])?, v_wanted.clone(), v_listed.clone()]))?);
    }
    if !rt::truthy(&v_money) {
        return Ok(rt::method(&rt::g(n::G_PRESENT_OVER), "format", &[], &[("money", rt::k(K + 73 /* that */).clone())])?);
    }
    'l220: for x219 in rt::iter(&rt::g(n::G_PRESENT_BANDS))? {
        let w221 = x219;
        let u221 = rt::unpack(&w221, 2)?;
        v_band = u221[0].clone();
        v_advice = u221[1].clone();
        if rt::le(&v_money, &v_band)? {
            return Ok(self::_with_buy_into(&[rt::method(&v_advice, "format", &[], &[("money", self::_money(&[v_money.clone()])?)])?, v_interests.clone()])?);
        }
    }
    return Ok(self::_with_buy_into(&[rt::method(&rt::g(n::G_PRESENT_OVER), "format", &[], &[("money", self::_money(&[v_money.clone()])?)])?, v_interests.clone()])?);
}
static SIG_present_within: rt::Sig = rt::Sig { name: "present_within", params: &["money", "interests"], positional: 2, vararg: false, kwarg: false };

/// The band, plus the one line a band cannot know: buy into what they are already into.
pub fn _with_buy_into(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_advice = a[0].clone();
    let mut v_interests = a[1].clone();
    return Ok(if rt::truthy(&v_interests) { v_advice.clone() } else { rt::add(&v_advice, &rt::g(n::G_BUY_INTO))? });
}
static SIG__with_buy_into: rt::Sig = rt::Sig { name: "_with_buy_into", params: &["advice", "interests"], positional: 2, vararg: false, kwarg: false };

/// "Anything cheaper?": the dearest pick under a tenner, or the small-things band.
pub fn present_less(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_interests = a[0].clone();
    let mut v_wanted = V::Undef;
    let mut v_fits = V::Undef;
    let mut v_interest = V::Undef;
    let mut v_item = V::Undef;
    let mut v_price = V::Undef;
    v_wanted = self::_interest_phrase(&[v_interests.clone()])?;
    v_fits = V::list(vec![]);
    'l224: for x222 in rt::iter(&{ let o223 = v_interests.clone(); if rt::truthy(&o223) { o223 } else { rt::k(K + 24).clone() } })? {
        v_interest = x222;
        'l226: for x225 in rt::iter(&rt::method(&rt::g(n::G_INTEREST_GIFTS), "get", &[rt::lower(&rt::str(&v_interest))?, rt::k(K + 24).clone()], &[])?)? {
            let w227 = x225;
            let u227 = rt::unpack(&w227, 2)?;
            v_item = u227[0].clone();
            v_price = u227[1].clone();
            if !rt::contains(&V::list({ let mut l228: Vec<V> = Vec::new();
            for x229 in rt::iter(&v_fits)? {
            let u230 = rt::unpack(&x229, 2)?;
            let v_name = u230[0].clone();
            let v__ = u230[1].clone();
            l228.push(v_name.clone());
            }
l228 }), &v_item)? {
                let _ = rt::method(&v_fits, "append", &[V::tuple(vec![v_item.clone(), v_price.clone()])], &[])?;
            }
        }
    }
    if rt::truthy(&v_fits) {
        let _ = rt::method(&v_fits, "sort", &[], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["pair"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
        let _depth = rt::enter()?;
        let mut v_pair = a[0].clone();
        Ok(rt::index(&v_pair, &V::Int(1))?)
}) })])?;
        let w231 = rt::index(&v_fits, &V::Int(0))?;
        let u231 = rt::unpack(&w231, 2)?;
        v_item = u231[0].clone();
        v_price = u231[1].clone();
        return Ok(rt::rem(rt::k(K + 74), &V::tuple(vec![v_item.clone(), self::_money(&[v_price.clone()])?, v_wanted.clone()]))?);
    }
    return Ok(rt::k(K + 75).clone());
}
static SIG_present_less: rt::Sig = rt::Sig { name: "present_less", params: &["interests"], positional: 1, vararg: false, kwarg: false };

/// The coat for the weather the line names, or the choice between them when it names none.
pub fn _coat_to_buy(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_reading = V::Undef;
    let mut v_said = V::Undef;
    let mut v_tall = V::Undef;
    let mut v_feet = V::Undef;
    let mut v_inches = V::Undef;
    let mut v_total = V::Undef;
    let mut v_low = V::Undef;
    let mut v_high = V::Undef;
    let mut v_words = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_generic = V::Undef;
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_said = rt::lower(&rt::join(rt::k(K + 29 /*   */), { let mut l233: Vec<V> = Vec::new();
    for x234 in rt::iter(&V::tuple(vec![rt::get(&v_reading, rt::k(K + 19 /* clean */))?, rt::get(&v_reading, rt::k(K + 20 /* text */))?, rt::method(rt::k(K + 29 /*   */), "join", &[{ let o235 = rt::get(&v_reading, rt::k(K + 45 /* words */))?; if rt::truthy(&o235) { o235 } else { rt::k(K + 24).clone() } }], &[])?]))? {
    let v_part = x234;
    l233.push(rt::str(&v_part));
    }
l233 })?)?;
    v_tall = rt::method(&rt::g(n::G__HEIGHT), "search", &[v_said.clone()], &[])?;
    if rt::truthy(&v_tall) {
        let p236_0 = rt::method(&v_tall, "group", &[V::Int(1)], &[])?;
        let p236_1 = rt::method(&v_tall, "group", &[V::Int(2)], &[])?;
        v_feet = p236_0;
        v_inches = p236_1;
        v_total = rt::add(&rt::mul(&rt::b(B::int, &[v_feet.clone()], &[])?, &V::Int(12))?, &rt::b(B::int, &[v_inches.clone()], &[])?)?;
        let p237_0 = rt::b(B::int, &[rt::mul(&v_total, &V::Float(0.42))?], &[])?;
        let p237_1 = rt::b(B::int, &[rt::mul(&v_total, &V::Float(0.5))?], &[])?;
        v_low = p237_0;
        v_high = p237_1;
        return Ok(rt::rem(rt::k(K + 76), &V::tuple(vec![v_feet.clone(), v_inches.clone(), v_low.clone(), v_high.clone()]))?);
    }
    'l239: for x238 in rt::iter(&rt::g(n::G__COAT_KINDS))? {
        let w240 = x238;
        let u240 = rt::unpack(&w240, 2)?;
        v_words = u240[0].clone();
        v_reply = u240[1].clone();
        if { let mut r241 = false;
        'g241: for x242 in rt::iter(&v_words)? {
        let v_word = x242;
        if rt::truthy(&rt::b(B::re_search, &[rt::add(rt::k(K + 40 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, v_said.clone()], &[])?) { r241 = true; break 'g241; }
        }
r241 } {
            return Ok(v_reply.clone());
        }
    }
    v_generic = rt::k(K + 77).clone();
    if rt::truthy(&self::_mentions_coat_check(&[v_said.clone()])?) {
        return Ok(if rt::truthy(&self::_coat_said_already(&[v_memory.clone()])?) { rt::g(n::G__COAT_CHECK) } else { rt::add(&rt::add(&v_generic, rt::k(K + 29 /*   */))?, &rt::g(n::G__COAT_CHECK))? });
    }
    return Ok(v_generic.clone());
}
static SIG__coat_to_buy: rt::Sig = rt::Sig { name: "_coat_to_buy", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the coat choice has already been given in this conversation.
pub fn _coat_said_already(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_said = V::Undef;
    let _ = rt::import_from(crate::memory::ID, "last_bot")?;
    v_said = rt::lower(&rt::str(&{ let o243 = crate::memory::last_bot(&[v_memory.clone()])?; if rt::truthy(&o243) { o243 } else { rt::k(K + 8 /*  */).clone() } }))?;
    return Ok(V::Bool((rt::contains(&v_said, rt::k(K + 79 /* buys a padded coat */))? || rt::contains(&v_said, rt::k(K + 80 /* pick the coat by the weather */))? || rt::contains(&v_said, rt::k(K + 78 /* waterproof shell with taped seams */))?)));
}
static SIG__coat_said_already: rt::Sig = rt::Sig { name: "_coat_said_already", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// False when the line names the person by pronoun, so the pronoun rows keep their line.
pub fn _nobody_named_by_pronoun(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(true));
    }
    v_words = { let o245 = rt::get(&v_understood, rt::k(K + 45 /* words */))?; if rt::truthy(&o245) { o245 } else { { let o244 = rt::get(&v_understood, rt::k(K + 81 /* norm */))?; if rt::truthy(&o244) { o244 } else { rt::k(K + 24).clone() } } } };
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__NAMED_BY_PRONOUN), "intersection", &[rt::generator({ let mut l246: Vec<V> = Vec::new();
    for x247 in rt::iter(&v_words)? {
    let v_word = x247;
    l246.push(rt::lower(&rt::str(&v_word))?);
    }
l246 })], &[])?)));
}
static SIG__nobody_named_by_pronoun: rt::Sig = rt::Sig { name: "_nobody_named_by_pronoun", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _mentions_coat_check(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    return Ok(V::Bool({ let mut r248 = false;
    'g248: for x249 in rt::iter(&rt::g(n::G__COAT_CHECK_WORDS))? {
    let v_word = x249;
    if rt::truthy(&rt::b(B::re_search, &[rt::add(rt::k(K + 40 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, v_said.clone()], &[])?) { r248 = true; break 'g248; }
    }
r248 }));
}
static SIG__mentions_coat_check: rt::Sig = rt::Sig { name: "_mentions_coat_check", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// True unless the line is about keeping papers for a length or for tax, which is another card.
pub fn _not_a_length(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(true));
    }
    v_said = rt::lower(&rt::rem(rt::k(K + 82 /* %s %s */), &V::tuple(vec![{ let o250 = rt::get(&v_understood, rt::k(K + 20 /* text */))?; if rt::truthy(&o250) { o250 } else { rt::k(K + 8 /*  */).clone() } }, { let o251 = rt::get(&v_understood, rt::k(K + 19 /* clean */))?; if rt::truthy(&o251) { o251 } else { rt::k(K + 8 /*  */).clone() } }]))?)?;
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__KEEP_RECEIPT_RE), "search", &[v_said.clone()], &[])?)));
}
static SIG__not_a_length: rt::Sig = rt::Sig { name: "_not_a_length", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Whether the line is asking about the bag rather than about the food in it.
///
/// "Why does bread go mouldy in a plastic bag" names a plastic bag and a loaf, and the loaf is
/// the question. A line that does name a keeping question about a food is the food's, so this
/// row stands down for it.
pub fn _the_bag_is_not_packaging(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(V::Bool(!rt::truthy(&crate::knowledge::lookup::a_food_is_being_kept(&[v_understood.clone()])?)));
}
static SIG__the_bag_is_not_packaging: rt::Sig = rt::Sig { name: "_the_bag_is_not_packaging", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// A line about going to a place is not a question about the shop of the same name.
///
/// "what should i pack for iceland", "packing for a trip to iceland" and "what should i pack for
/// iceland in october" were all answered "Iceland is cheap for frozen food ... one of the
/// cheapest places to do a full shop": the country, read as the shop. The row keys on the shop
/// names in the table and asks with "should i", so a country in the line was enough, and Iceland
/// is the one name in the table that is also a place people travel to. A line that says what is
/// being taken, or that asks about the trip itself, is the travel lanes' question and this row
/// stands down. One that names a price or a shop as well keeps the row, because "is iceland
/// cheaper than asda" and "is iceland as good as farmfoods" are about the shop.
pub fn _the_place_not_the_shop(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_going = V::Undef;
    let mut v_place = V::Undef;
    let mut v_price = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 29 /*   */), &rt::lower(&{ let o253 = rt::get(&v_understood, rt::k(K + 19 /* clean */))?; if rt::truthy(&o253) { o253 } else { { let o252 = rt::get(&v_understood, rt::k(K + 20 /* text */))?; if rt::truthy(&o252) { o252 } else { rt::k(K + 8 /*  */).clone() } } } })?)?, rt::k(K + 29 /*   */))?;
    v_going = rt::k(K + 83).clone();
    v_place = rt::k(K + 84).clone();
    v_price = rt::k(K + 85).clone();
    if { let mut r254 = false;
    'g254: for x255 in rt::iter(&v_place)? {
    let v_word = x255;
    if rt::contains(&v_said, &v_word)? { r254 = true; break 'g254; }
    }
r254 } {
        return Ok(V::Bool(false));
    }
    if ({ let mut r256 = false;
    'g256: for x257 in rt::iter(&v_going)? {
    let v_word = x257;
    if rt::contains(&v_said, &v_word)? { r256 = true; break 'g256; }
    }
r256 } && !{ let mut r258 = false;
    'g258: for x259 in rt::iter(&v_price)? {
    let v_word = x259;
    if rt::contains(&v_said, &v_word)? { r258 = true; break 'g258; }
    }
r258 }) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__the_place_not_the_shop: rt::Sig = rt::Sig { name: "_the_place_not_the_shop", params: &["understood"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_newborn, rt::import_from(crate::memory::ID, "newborn")?);
    rt::gset(n::G_people, rt::import_from(crate::memory::ID, "people")?);
    rt::gset(n::G_reading, rt::import_from(crate::understanding::ID, "topics")?);
    rt::gset(n::G_PRESENT_ASK, rt::import_from(crate::knowledge::lookup::ID, "PRESENT_ASK")?);
    rt::gset(n::G_PRICE_COMPARED, rt::import_from(crate::knowledge::lookup::ID, "PRICE_COMPARED")?);
    rt::gset(n::G_a_food_is_being_kept, rt::import_from(crate::knowledge::lookup::ID, "a_food_is_being_kept")?);
    rt::gset(n::G_a_price_not_a_loan, rt::import_from(crate::knowledge::lookup::ID, "a_price_not_a_loan")?);
    rt::gset(n::G_about_them, rt::import_from(crate::knowledge::lookup::ID, "about_them")?);
    rt::gset(n::G_asks_where, rt::import_from(crate::knowledge::lookup::ID, "asks_where")?);
    rt::gset(n::G_asks_where_a_shop_answers, rt::import_from(crate::knowledge::lookup::ID, "asks_where_a_shop_answers")?);
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 86).clone());
    rt::gset(n::G__GIFT_ANYONE, rt::k(K + 87).clone());
    rt::gset(n::G_PERSON_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 88))?], &[])?);
    rt::gset(n::G_TASTE_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 89))?], &[])?);
    rt::gset(n::G__FOLD, rt::k(K + 90).clone());
    rt::gset(n::G_SUPERMARKETS, rt::k(K + 91).clone());
    rt::gset(n::G__CHEAPEST_TAIL, rt::k(K + 92).clone());
    rt::gset(n::G__MIDDLE_TAIL, rt::k(K + 93).clone());
    rt::gset(n::G__DEAR_TAIL, rt::k(K + 94).clone());
    rt::gset(n::G__QUALITY_WORDS, rt::k(K + 95).clone());
    rt::gset(n::G__supermarket_quality, rt::def(&SIG__supermarket_quality, vec![], self::_supermarket_quality));
    rt::gset(n::G__RANGE_WORDS, rt::k(K + 96).clone());
    rt::gset(n::G__without_the_same_opening, rt::def(&SIG__without_the_same_opening, vec![], self::_without_the_same_opening));
    rt::gset(n::G__SERVICE_WORDS, rt::k(K + 97).clone());
    rt::gset(n::G__a_service_not_a_basket, rt::def(&SIG__a_service_not_a_basket, vec![], self::_a_service_not_a_basket));
    rt::gset(n::G__the_turn_just_typed, rt::def(&SIG__the_turn_just_typed, vec![], self::_the_turn_just_typed));
    rt::gset(n::G__SHOP_ASK, rt::k(K + 98).clone());
    rt::gset(n::G__a_statement_about_where_i_shop, rt::def(&SIG__a_statement_about_where_i_shop, vec![], self::_a_statement_about_where_i_shop));
    rt::gset(n::G__supermarket_cheapest, rt::def(&SIG__supermarket_cheapest, vec![], self::_supermarket_cheapest));
    rt::gset(n::G__fold, rt::def(&SIG__fold, vec![], self::_fold));
    rt::gset(n::G__the_words, rt::def(&SIG__the_words, vec![], self::_the_words));
    rt::gset(n::G__said_line, rt::def(&SIG__said_line, vec![], self::_said_line));
    rt::gset(n::G__knows_a_taste, rt::def(&SIG__knows_a_taste, vec![V::Undef, V::None], self::_knows_a_taste));
    rt::gset(n::G_CHILD_WORDS, rt::k(K + 99).clone());
    rt::gset(n::G_CHEAP_ADULT, rt::k(K + 100).clone());
    rt::gset(n::G_CHEAP_CHILD, rt::k(K + 101).clone());
    rt::gset(n::G_CHEAP_TEEN, rt::k(K + 102).clone());
    rt::gset(n::G__gift_cheap, rt::def(&SIG__gift_cheap, vec![], self::_gift_cheap));
    rt::gset(n::G__the_tastes, rt::def(&SIG__the_tastes, vec![V::Undef, V::None], self::_the_tastes));
    rt::gset(n::G_present_known, rt::def(&SIG_present_known, vec![rt::k(K + 24).clone(), V::None, V::None], self::present_known));
    rt::gset(n::G_PRICE_SAID, rt::pattern(rt::k(K + 103 /* \\u00a3|\\d+\\s*(?:pounds?|quid)\\b|\\bunder\\s+\\d|\\bbudget\\b */), &V::Int(2))?);
    rt::gset(n::G_A_VERDICT_WORD, rt::k(K + 104).clone());
    rt::gset(n::G_A_VERDICT_ON_A_PRESENT, rt::pattern(&rt::add(&rt::add(rt::k(K + 105), &rt::g_checked(n::G_A_VERDICT_WORD, "A_VERDICT_WORD")?)?, rt::k(K + 40 /* \\b */))?, &V::Int(2))?);
    rt::gset(n::G_A_VERDICT_THING, rt::pattern(&rt::add(&rt::add(rt::k(K + 106), &rt::g_checked(n::G_A_VERDICT_WORD, "A_VERDICT_WORD")?)?, rt::k(K + 107 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G_VERDICT_YES, rt::k(K + 108).clone());
    rt::gset(n::G_MONEY_VERDICT_YES, rt::k(K + 109).clone());
    rt::gset(n::G_A_VERDICT_ABOUT_MONEY, rt::pattern(rt::k(K + 110), &V::Int(2))?);
    rt::gset(n::G_A_CARD_IS_NOT_A_PRESENT, rt::pattern(rt::k(K + 111 /* \\bcard(?:s)?\\b */), &V::Int(2))?);
    rt::gset(n::G_NOT_THAT_CARD, rt::pattern(rt::k(K + 112), &V::Int(2))?);
    rt::gset(n::G_CARD_AFTER_A_PRESENT, rt::k(K + 113).clone());
    rt::gset(n::G_the_card_after_a_present, rt::def(&SIG_the_card_after_a_present, vec![V::Undef, V::None, V::None], self::the_card_after_a_present));
    rt::gset(n::G_A_CHEAP_ASK, rt::pattern(rt::k(K + 114), &V::Int(2))?);
    rt::gset(n::G_GIFT_FOR_A_CONDITION, rt::k(K + 115).clone());
    rt::gset(n::G_not_a_present, rt::def(&SIG_not_a_present, vec![], self::not_a_present));
    rt::gset(n::G__PRESENT_PEOPLE, rt::k(K + 116).clone());
    rt::gset(n::G__the_condition_in, rt::def(&SIG__the_condition_in, vec![], self::_the_condition_in));
    rt::gset(n::G__the_condition_gift, rt::def(&SIG__the_condition_gift, vec![V::Undef, V::None], self::_the_condition_gift));
    rt::gset(n::G__present_answer, rt::def(&SIG__present_answer, vec![], self::_present_answer));
    rt::gset(n::G__the_thing_a_verdict_is_about, rt::def(&SIG__the_thing_a_verdict_is_about, vec![], self::_the_thing_a_verdict_is_about));
    rt::gset(n::G__the_only_age_in_the_store, rt::def(&SIG__the_only_age_in_the_store, vec![], self::_the_only_age_in_the_store));
    rt::gset(n::G_NOT_THE_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 117))?], &[])?);
    rt::gset(n::G__a_pick_for_that_age, rt::def(&SIG__a_pick_for_that_age, vec![], self::_a_pick_for_that_age));
    rt::gset(n::G_the_verdict_on_a_present, rt::def(&SIG_the_verdict_on_a_present, vec![], self::the_verdict_on_a_present));
    rt::gset(n::G__gift_row, rt::def(&SIG__gift_row, vec![], self::_gift_row));
    rt::gset(n::G_PLURAL_ONLY, rt::pattern(rt::k(K + 118 /* \\b(?:them|they|theirs|their)\\b */), &V::Int(2))?);
    rt::gset(n::G_PLURAL_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 119 /* they them their theirs */))?], &[])?);
    rt::gset(n::G__only_a_them_says_who, rt::def(&SIG__only_a_them_says_who, vec![], self::_only_a_them_says_who));
    rt::gset(n::G__the_newborn_present, rt::def(&SIG__the_newborn_present, vec![], self::_the_newborn_present));
    rt::gset(n::G__with_the_condition, rt::def(&SIG__with_the_condition, vec![V::Undef, V::Undef, V::None], self::_with_the_condition));
    rt::gset(n::G__gift_anyone, rt::def(&SIG__gift_anyone, vec![], self::_gift_anyone));
    rt::gset(n::G__laptop_general, rt::def(&SIG__laptop_general, vec![], self::_laptop_general));
    rt::gset(n::G_GIFT_ASK, rt::k(K + 120).clone());
    rt::gset(n::G_LOSS, rt::k(K + 121).clone());
    rt::gset(n::G_CRISIS, rt::k(K + 122).clone());
    rt::gset(n::G_CHOOSING, rt::k(K + 123).clone());
    rt::gset(n::G_PERSON_ASK, rt::k(K + 124).clone());
    rt::gset(n::G_TODDLER_GIFT, rt::k(K + 125).clone());
    rt::gset(n::G_CHILD_GIFT, rt::k(K + 126).clone());
    rt::gset(n::G_TEEN_GIFT, rt::k(K + 127).clone());
    rt::gset(n::G_GROWN_GIFT, rt::k(K + 128).clone());
    rt::gset(n::G__openings, rt::def(&SIG__openings, vec![], self::_openings));
    rt::gset(n::G_PRESENT_OPENINGS, self::_openings(&[V::tuple(vec![rt::g_checked(n::G_TODDLER_GIFT, "TODDLER_GIFT")?, rt::g_checked(n::G_CHILD_GIFT, "CHILD_GIFT")?, rt::g_checked(n::G_TEEN_GIFT, "TEEN_GIFT")?, rt::g_checked(n::G_GROWN_GIFT, "GROWN_GIFT")?, rt::g_checked(n::G__GIFT_ANYONE, "_GIFT_ANYONE")?, rt::g_checked(n::G_CHEAP_ADULT, "CHEAP_ADULT")?, rt::g_checked(n::G_CHEAP_CHILD, "CHEAP_CHILD")?, rt::g_checked(n::G_CHEAP_TEEN, "CHEAP_TEEN")?])])?);
    rt::gset(n::G_a_present_was_answered, rt::def(&SIG_a_present_was_answered, vec![], self::a_present_was_answered));
    rt::gset(n::G_AGE_ASK, rt::k(K + 129).clone());
    rt::gset(n::G_APPLIANCE_VALUE, rt::k(K + 130).clone());
    rt::gset(n::G_CHOICE_VALUE, rt::k(K + 131).clone());
    rt::gset(n::G_APPLIANCE_ASK, rt::k(K + 132).clone());
    rt::gset(n::G__METER_FAULT, rt::k(K + 133).clone());
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G__METER_READ, rt::k(K + 134).clone());
    rt::gset(n::G__smart_meter_how, rt::def(&SIG__smart_meter_how, vec![], self::_smart_meter_how));
    rt::gset(n::G__DECISION_WORDS, rt::b(B::frozenset, &[rt::k(K + 135).clone()], &[])?);
    rt::gset(n::G__ACTION_NAME, rt::pattern(rt::k(K + 136), &V::Int(0))?);
    rt::gset(n::G__bare_decision, rt::def(&SIG__bare_decision, vec![], self::_bare_decision));
    rt::gset(n::G__longest_match_named, rt::def(&SIG__longest_match_named, vec![], self::_longest_match_named));
    rt::gset(n::G__longest_match, rt::def(&SIG__longest_match, vec![], self::_longest_match));
    rt::gset(n::G__TRADER_WORDS, rt::k(K + 137).clone());
    rt::gset(n::G__haggle, rt::def(&SIG__haggle, vec![], self::_haggle));
    rt::gset(n::G__DRYER_WORDS, rt::k(K + 138).clone());
    rt::gset(n::G__choice_value, rt::def(&SIG__choice_value, vec![], self::_choice_value));
    rt::gset(n::G__appliance_value, rt::def(&SIG__appliance_value, vec![], self::_appliance_value));
    rt::gset(n::G_EVERYDAY_WHERE, rt::k(K + 139).clone());
    rt::gset(n::G__INSIDE, rt::pattern(rt::k(K + 140), &V::Int(0))?);
    rt::gset(n::G__MINE, rt::pattern(rt::k(K + 141 /* \\b(?:my|our)\\b */), &V::Int(0))?);
    rt::gset(n::G__SHOP_PLACES, rt::b(B::frozenset, &[rt::split(rt::k(K + 142))?], &[])?);
    rt::gset(n::G__THE_EVERYDAY_THINGS, rt::b(B::tuple, &[rt::b(B::sorted, &[V::set({ let mut t260 = rt::Set::default();
    for x261 in rt::iter(&rt::g_checked(n::G_EVERYDAY_WHERE, "EVERYDAY_WHERE")?)? {
    let u262 = rt::unpack(&x261, 2)?;
    let v_names = u262[0].clone();
    let v__ = u262[1].clone();
    for x263 in rt::iter(&v_names)? {
    let v_name = x263;
    let y260 = v_name.clone();
    rt::set_put(&mut t260, y260)?;
    }
    }
t260 })], &[])?], &[])?);
    rt::gset(n::G__everyday_where, rt::def(&SIG__everyday_where, vec![], self::_everyday_where));
    rt::gset(n::G__gift_for_an_age, rt::def(&SIG__gift_for_an_age, vec![], self::_gift_for_an_age));
    rt::gset(n::G_TURNING, rt::pattern(rt::k(K + 143 /* \\b(?:turning|turns)\\s+(?P<age>\\d{1,3})\\b */), &V::Int(2))?);
    rt::gset(n::G__an_age_in_the_line, rt::def(&SIG__an_age_in_the_line, vec![], self::_an_age_in_the_line));
    rt::gset(n::G_CHILD_PEOPLE, rt::k(K + 144).clone());
    rt::gset(n::G__a_child_is_the_one_they_buy_for, rt::def(&SIG__a_child_is_the_one_they_buy_for, vec![], self::_a_child_is_the_one_they_buy_for));
    rt::gset(n::G__the_person_row, rt::def(&SIG__the_person_row, vec![], self::_the_person_row));
    rt::gset(n::G_CHILD_PRESENT, rt::k(K + 145).clone());
    rt::gset(n::G__AGE_WORDS, rt::k(K + 146).clone());
    rt::gset(n::G__AN_AGE, rt::add(&rt::add(rt::k(K + 147 /* (?:\\d{1,3}| */), &rt::g_checked(n::G__AGE_WORDS, "_AGE_WORDS")?)?, rt::k(K + 148 /* ) */))?);
    rt::gset(n::G__A_CHILDS_AGE, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 149 /* \\b(?: */), &rt::g_checked(n::G__AN_AGE, "_AN_AGE")?)?, rt::k(K + 150 /* \\s*(?:yr|yrs|year|years|yr-old|year-old)\\s*(?:old|ole)?\\b| */))?, &rt::g_checked(n::G__AN_AGE, "_AN_AGE")?)?, rt::k(K + 151))?, &rt::g_checked(n::G__AN_AGE, "_AN_AGE")?)?, rt::k(K + 152))?, &V::Int(0))?);
    rt::gset(n::G__SAID_AS_WORDS, rt::k(K + 153).clone());
    rt::gset(n::G__AN_AGE_SAID, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 154 /* \\b(?:(?P<years> */), &rt::g_checked(n::G__AN_AGE, "_AN_AGE")?)?, rt::k(K + 155))?, &rt::g_checked(n::G__AGE_WORDS, "_AGE_WORDS")?)?, rt::k(K + 156))?, &rt::g_checked(n::G__AN_AGE, "_AN_AGE")?)?, rt::k(K + 157 /* )\\b|(?P<ordinal>1[0-9]|[1-9])(?:st|nd|rd|th)\\b) */))?, &V::Int(0))?);
    rt::gset(n::G__an_age_given, rt::def(&SIG__an_age_given, vec![], self::_an_age_given));
    rt::gset(n::G__an_age_said_in_the_line, rt::def(&SIG__an_age_said_in_the_line, vec![], self::_an_age_said_in_the_line));
    rt::gset(n::G__names_a_childs_age, rt::def(&SIG__names_a_childs_age, vec![], self::_names_a_childs_age));
    rt::gset(n::G__this_row_answers_the_line, rt::def(&SIG__this_row_answers_the_line, vec![], self::_this_row_answers_the_line));
    rt::gset(n::G__a_child_is_named, rt::def(&SIG__a_child_is_named, vec![], self::_a_child_is_named));
    rt::gset(n::G__gift_by_age, rt::def(&SIG__gift_by_age, vec![], self::_gift_by_age));
    rt::gset(n::G__the_age_row, rt::def(&SIG__the_age_row, vec![], self::_the_age_row));
    rt::gset(n::G__WATCH_SMART, rt::k(K + 158).clone());
    rt::gset(n::G__WATCH_PLAIN, rt::k(K + 159).clone());
    rt::gset(n::G__WATCH_SMART_SAY, rt::k(K + 160).clone());
    rt::gset(n::G__WATCH_VERBS, rt::k(K + 161).clone());
    rt::gset(n::G__WATCH_VERB_SHAPE, rt::pattern(rt::k(K + 162), &V::Int(0))?);
    rt::gset(n::G__watch_help, rt::def(&SIG__watch_help, vec![], self::_watch_help));
    rt::gset(n::G_INTEREST_GIFTS, rt::k(K + 163).clone());
    rt::gset(n::G_PRESENT_BANDS, rt::k(K + 164).clone());
    rt::gset(n::G_PRESENT_OVER, rt::k(K + 165).clone());
    rt::gset(n::G_BUY_INTO, rt::k(K + 166).clone());
    rt::gset(n::G__money, rt::def(&SIG__money, vec![], self::_money));
    rt::gset(n::G__interest_phrase, rt::def(&SIG__interest_phrase, vec![], self::_interest_phrase));
    rt::gset(n::G_present_within, rt::def(&SIG_present_within, vec![V::Undef, rt::k(K + 24).clone()], self::present_within));
    rt::gset(n::G__with_buy_into, rt::def(&SIG__with_buy_into, vec![V::Undef, rt::k(K + 24).clone()], self::_with_buy_into));
    rt::gset(n::G_present_less, rt::def(&SIG_present_less, vec![rt::k(K + 24).clone()], self::present_less));
    rt::gset(n::G__COAT_KINDS, rt::k(K + 167).clone());
    rt::gset(n::G__COAT_CHECK, rt::k(K + 168).clone());
    rt::gset(n::G__HEIGHT, rt::pattern(rt::k(K + 169 /* \\b(\\d)\\s*(?:foot|feet|ft|')\\s*(\\d{1,2})\\b */), &V::Int(0))?);
    rt::gset(n::G__coat_to_buy, rt::def(&SIG__coat_to_buy, vec![], self::_coat_to_buy));
    rt::gset(n::G__COAT_CHECK_WORDS, rt::k(K + 170).clone());
    rt::gset(n::G__coat_said_already, rt::def(&SIG__coat_said_already, vec![], self::_coat_said_already));
    rt::gset(n::G__NAMED_BY_PRONOUN, rt::const_set(rt::k(K + 171), true));
    rt::gset(n::G__nobody_named_by_pronoun, rt::def(&SIG__nobody_named_by_pronoun, vec![], self::_nobody_named_by_pronoun));
    rt::gset(n::G__mentions_coat_check, rt::def(&SIG__mentions_coat_check, vec![], self::_mentions_coat_check));
    rt::gset(n::G__KEEP_RECEIPT_RE, rt::pattern(rt::k(K + 172), &V::Int(0))?);
    rt::gset(n::G__not_a_length, rt::def(&SIG__not_a_length, vec![], self::_not_a_length));
    rt::gset(n::G__the_bag_is_not_packaging, rt::def(&SIG__the_bag_is_not_packaging, vec![], self::_the_bag_is_not_packaging));
    rt::gset(n::G__the_place_not_the_shop, rt::def(&SIG__the_place_not_the_shop, vec![], self::_the_place_not_the_shop));
    Ok(())
}

fn init_2() -> R<()> {
    rt::gset(n::G_ENTRIES, V::list({ let mut i264: Vec<V> = Vec::new();
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 173 /* wine-pick */).clone(), rt::k(K + 174).clone(), rt::k(K + 175).clone(), rt::k(K + 176).clone(), V::Int(0), rt::k(K + 177).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 178 /* applecare */).clone(), rt::k(K + 179).clone(), rt::k(K + 180).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 181 /* warranty-claim */).clone(), rt::k(K + 182).clone(), rt::k(K + 183).clone(), rt::k(K + 184).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 185 /* laptop-pick */).clone(), rt::k(K + 186).clone(), rt::g(n::G__laptop_general), rt::k(K + 187).clone(), V::Int(0), rt::g_checked(n::G_CHOOSING, "CHOOSING")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 188 /* laptop-upgrade */).clone(), rt::k(K + 189).clone(), rt::k(K + 190).clone(), rt::k(K + 191).clone(), V::Int(2), rt::k(K + 192).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 193 /* laptop-creative */).clone(), rt::k(K + 194).clone(), rt::k(K + 195).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 196 /* laptop-student */).clone(), rt::k(K + 197).clone(), rt::k(K + 198).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 199 /* phone-refurbished */).clone(), rt::k(K + 200).clone(), rt::k(K + 201).clone(), rt::k(K + 202).clone(), V::Int(0), rt::k(K + 203).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 204 /* phone-pick */).clone(), rt::k(K + 205).clone(), rt::k(K + 206).clone(), rt::k(K + 207).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 208 /* running-shoes */).clone(), rt::k(K + 209).clone(), rt::k(K + 210).clone(), rt::k(K + 211).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 212 /* shoes-buy-cheap */).clone(), rt::k(K + 213).clone(), rt::k(K + 214).clone(), rt::k(K + 215).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 216 /* shoes-standing */).clone(), rt::k(K + 217).clone(), rt::k(K + 218).clone(), rt::k(K + 219).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 220 /* coat-worth */).clone(), rt::k(K + 221).clone(), rt::g(n::G__coat_to_buy), rt::k(K + 222).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 223 /* bike-second-hand */).clone(), rt::k(K + 224).clone(), rt::k(K + 225).clone(), rt::k(K + 226).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 227 /* bike-kids */).clone(), rt::k(K + 228).clone(), rt::k(K + 229).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 230 /* learn-to-ride */).clone(), rt::k(K + 231).clone(), rt::k(K + 232).clone(), rt::k(K + 233).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 234 /* office-chair */).clone(), rt::k(K + 235).clone(), rt::k(K + 236).clone(), rt::k(K + 237).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 238 /* frying-pan */).clone(), rt::k(K + 239).clone(), rt::k(K + 240).clone(), rt::k(K + 241).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 242 /* mattress-buy */).clone(), rt::k(K + 243).clone(), rt::k(K + 244).clone(), rt::k(K + 245).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 246 /* washing-machine */).clone(), rt::k(K + 247).clone(), rt::k(K + 248).clone(), rt::k(K + 249).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 250 /* furniture-second-hand */).clone(), rt::k(K + 251).clone(), rt::k(K + 252).clone(), rt::k(K + 253).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 254 /* is-the-deal-real */).clone(), rt::k(K + 255).clone(), rt::k(K + 256).clone(), rt::k(K + 257).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 258 /* reviews-fake */).clone(), rt::k(K + 259).clone(), rt::k(K + 260).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 261 /* review-leave */).clone(), rt::k(K + 262).clone(), rt::k(K + 263).clone(), rt::k(K + 264).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 265 /* review-taken-down */).clone(), rt::k(K + 266).clone(), rt::k(K + 267).clone(), rt::k(K + 268).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 269 /* where-to-buy-cheapest */).clone(), V::tuple(vec![rt::k(K + 270).clone(), rt::add(rt::k(K + 271), &rt::g_checked(n::G_PRICE_COMPARED, "PRICE_COMPARED")?)?]), rt::k(K + 272).clone(), rt::k(K + 273).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok({ let o265 = V::Bool(!rt::truthy(&crate::knowledge::lookup::asks_where(&[v_understood.clone()])?)); if rt::truthy(&o265) { o265 } else { crate::knowledge::lookup::asks_where_a_shop_answers(&[v_understood.clone()])? } })
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 274 /* where-to-buy-everyday */).clone(), V::tuple(vec![rt::k(K + 275).clone(), rt::g_checked(n::G__THE_EVERYDAY_THINGS, "_THE_EVERYDAY_THINGS")?]), rt::g(n::G__everyday_where), rt::k(K + 276).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 277 /* haggle-price */).clone(), rt::k(K + 278).clone(), rt::g(n::G__haggle), rt::k(K + 279).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(crate::knowledge::lookup::n::G_a_price_not_a_loan), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 280 /* supermarket-cheapest */).clone(), rt::k(K + 281).clone(), rt::g(n::G__supermarket_cheapest), rt::add(rt::k(K + 282), &rt::g_checked(n::G__SERVICE_WORDS, "_SERVICE_WORDS")?)?, V::Int(0), rt::k(K + 283).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_place_not_the_shop), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 284 /* bulk-buying */).clone(), rt::k(K + 285).clone(), rt::k(K + 286).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 287 /* gift-dad-fishing */).clone(), rt::k(K + 288).clone(), crate::knowledge::lookup::about_them(&[rt::k(K + 289).clone(), rt::default(crate::knowledge::lookup::n::G_about_them, 1), rt::default(crate::knowledge::lookup::n::G_about_them, 2)])?, rt::add(&rt::g_checked(n::G_LOSS, "LOSS")?, &rt::g_checked(n::G_CRISIS, "CRISIS")?)?, V::Int(2), rt::g_checked(n::G_GIFT_ASK, "GIFT_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 290 /* gift-dad */).clone(), rt::k(K + 291).clone(), self::_present_answer(&[rt::k(K + 292).clone()])?, rt::add(&rt::add(&rt::g_checked(n::G_LOSS, "LOSS")?, &rt::g_checked(n::G_CRISIS, "CRISIS")?)?, rt::k(K + 293))?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 294 /* gift-mum-garden */).clone(), rt::k(K + 295).clone(), crate::knowledge::lookup::about_them(&[rt::k(K + 296).clone(), rt::default(crate::knowledge::lookup::n::G_about_them, 1), rt::default(crate::knowledge::lookup::n::G_about_them, 2)])?, rt::add(&rt::g_checked(n::G_LOSS, "LOSS")?, &rt::g_checked(n::G_CRISIS, "CRISIS")?)?, V::Int(2), rt::g_checked(n::G_GIFT_ASK, "GIFT_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 297 /* gift-mum */).clone(), rt::k(K + 298).clone(), self::_present_answer(&[rt::k(K + 299).clone()])?, rt::add(&rt::g_checked(n::G_LOSS, "LOSS")?, &rt::g_checked(n::G_CRISIS, "CRISIS")?)?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 300 /* gift-someone */).clone(), rt::k(K + 301).clone(), rt::g(n::G__gift_anyone), rt::add(&rt::g_checked(n::G_LOSS, "LOSS")?, &rt::g_checked(n::G_CRISIS, "CRISIS")?)?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 302 /* gift-leaving-work */).clone(), rt::k(K + 303).clone(), self::_present_answer(&[rt::k(K + 304).clone()])?, rt::add(&rt::add(&rt::g_checked(n::G_LOSS, "LOSS")?, &rt::g_checked(n::G_CRISIS, "CRISIS")?)?, rt::k(K + 305))?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 306 /* gift-hospital */).clone(), rt::k(K + 307).clone(), rt::k(K + 308).clone(), rt::k(K + 309).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 310 /* gift-someone-ill */).clone(), V::tuple(vec![rt::k(K + 311).clone(), rt::add(&rt::g_checked(n::G_PERSON_ASK, "PERSON_ASK")?, rt::k(K + 312))?]), rt::k(K + 313).clone(), rt::add(&rt::add(rt::k(K + 314), &rt::g_checked(n::G_LOSS, "LOSS")?)?, &rt::g_checked(n::G_CRISIS, "CRISIS")?)?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 315 /* gift-person */).clone(), rt::k(K + 316).clone(), self::_the_person_row(&[rt::k(K + 317).clone(), rt::g_checked(n::G_CHILD_PRESENT, "CHILD_PRESENT")?])?, rt::add(&rt::g_checked(n::G_LOSS, "LOSS")?, &rt::g_checked(n::G_CRISIS, "CRISIS")?)?, V::Int(2), rt::g_checked(n::G_PERSON_ASK, "PERSON_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 318 /* gift-child-age */).clone(), V::tuple(vec![rt::add(rt::k(K + 319), &rt::g_checked(n::G_CHILD_PEOPLE, "CHILD_PEOPLE")?)?, rt::k(K + 320).clone()]), rt::g(n::G__the_age_row), rt::add(&rt::add(&rt::g_checked(n::G_LOSS, "LOSS")?, &rt::g_checked(n::G_CRISIS, "CRISIS")?)?, rt::k(K + 321))?, V::Int(3), rt::g_checked(n::G_AGE_ASK, "AGE_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__this_row_answers_the_line), V::tuple(vec![rt::g(n::G__names_a_childs_age)]), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 322 /* gift-new-baby */).clone(), rt::k(K + 323).clone(), rt::k(K + 324).clone(), rt::k(K + 325).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 326 /* gift-for-a-pet */).clone(), rt::k(K + 327).clone(), rt::k(K + 328).clone(), rt::add(&rt::add(&rt::g_checked(n::G_LOSS, "LOSS")?, &rt::g_checked(n::G_CRISIS, "CRISIS")?)?, rt::k(K + 329))?, V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 330 /* gift-wedding */).clone(), rt::k(K + 331).clone(), rt::k(K + 332).clone(), rt::add(&rt::add(&rt::g_checked(n::G_LOSS, "LOSS")?, &rt::g_checked(n::G_CRISIS, "CRISIS")?)?, rt::k(K + 333))?, V::Int(3), rt::g_checked(n::G_GIFT_ASK, "GIFT_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 334 /* gift-anniversary */).clone(), rt::k(K + 335).clone(), rt::k(K + 336).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 337 /* gift-her */).clone(), rt::k(K + 338).clone(), rt::g(n::G__gift_anyone), rt::add(&rt::add(&rt::g_checked(n::G_LOSS, "LOSS")?, &rt::g_checked(n::G_CRISIS, "CRISIS")?)?, rt::k(K + 339))?, V::Int(0), rt::k(K + 340).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 341 /* gift-generic */).clone(), rt::k(K + 342).clone(), self::_gift_row(&[rt::k(K + 343).clone()])?, rt::k(K + 344).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__nobody_named_by_pronoun), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 345 /* gift-money */).clone(), rt::k(K + 346).clone(), rt::k(K + 347).clone(), rt::k(K + 348).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 349 /* gift-cheap */).clone(), rt::k(K + 350).clone(), rt::g(n::G__gift_cheap), rt::k(K + 351).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 352 /* gift-has-everything */).clone(), rt::k(K + 353).clone(), rt::k(K + 354).clone(), rt::k(K + 355).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 356 /* used-car */).clone(), rt::k(K + 357).clone(), rt::k(K + 358).clone(), rt::k(K + 359).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 360 /* car-history-check */).clone(), rt::k(K + 361).clone(), rt::k(K + 362).clone(), rt::k(K + 363).clone(), V::Int(2), rt::k(K + 364).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 365 /* write-off-category */).clone(), rt::k(K + 366).clone(), rt::k(K + 367).clone(), rt::k(K + 368).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 369 /* used-car-seller */).clone(), rt::k(K + 370).clone(), rt::k(K + 371).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 372 /* first-car */).clone(), rt::k(K + 373).clone(), rt::k(K + 374).clone(), rt::k(K + 375).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 376 /* used-car-inspection */).clone(), rt::k(K + 377).clone(), rt::k(K + 378).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 379 /* used-car-price */).clone(), rt::k(K + 380).clone(), rt::k(K + 381).clone(), rt::k(K + 382).clone(), V::Int(2), rt::k(K + 383).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 384 /* new-car-price */).clone(), rt::k(K + 385).clone(), rt::k(K + 386).clone(), rt::k(K + 387).clone(), V::Int(2), rt::k(K + 388).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 389 /* flowers-or-plant */).clone(), rt::k(K + 390).clone(), rt::k(K + 391).clone(), rt::k(K + 392).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 393 /* appliance-worth */).clone(), rt::k(K + 394).clone(), rt::g(n::G__appliance_value), rt::k(K + 395).clone(), V::Int(1), rt::g_checked(n::G_APPLIANCE_ASK, "APPLIANCE_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok(V::Bool(!rt::truthy(&crate::knowledge::lookup::asks_where_a_shop_answers(&[v_understood.clone()])?)))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 396 /* choice-worth */).clone(), rt::k(K + 397).clone(), rt::g(n::G__choice_value), rt::k(K + 398).clone(), V::Int(1), rt::g_checked(n::G_APPLIANCE_ASK, "APPLIANCE_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 399 /* smart-meter-what */).clone(), rt::k(K + 400).clone(), rt::k(K + 401).clone(), rt::k(K + 402).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 403 /* smart-meter-fitting */).clone(), rt::k(K + 404).clone(), rt::k(K + 405).clone(), rt::k(K + 406).clone(), V::Int(1), rt::k(K + 407).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 408 /* smart-meter-how */).clone(), rt::k(K + 409).clone(), rt::g(n::G__smart_meter_how), rt::k(K + 410).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 411 /* watch-buy */).clone(), rt::k(K + 412).clone(), rt::g(n::G__watch_help), rt::k(K + 413).clone(), V::Int(2), rt::k(K + 414).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 415 /* buy-a-vacuum */).clone(), rt::k(K + 416).clone(), rt::k(K + 417).clone(), rt::k(K + 418).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 419 /* price-match */).clone(), rt::k(K + 420).clone(), rt::k(K + 421).clone(), rt::k(K + 422).clone(), V::Int(0), rt::k(K + 423).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 424 /* online-or-in-store */).clone(), rt::k(K + 425).clone(), rt::k(K + 426).clone(), rt::k(K + 427).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 428 /* bag-charge */).clone(), rt::k(K + 429).clone(), rt::k(K + 430).clone(), rt::k(K + 431).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_bag_is_not_packaging), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 432 /* complain-about-a-shop */).clone(), rt::k(K + 433).clone(), rt::k(K + 434).clone(), rt::k(K + 435).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 436 /* return-without-receipt */).clone(), rt::k(K + 437).clone(), rt::k(K + 438).clone(), rt::k(K + 439).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_a_length), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 440 /* a-copy-of-the-receipt */).clone(), rt::k(K + 441).clone(), rt::k(K + 442).clone(), rt::k(K + 443).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i264.push(crate::knowledge::lookup::entry(&[rt::k(K + 444 /* refund-how-long */).clone(), rt::k(K + 445).clone(), rt::k(K + 446).clone(), rt::k(K + 447).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?); i264 }));
    Ok(())
}

fn init_3() -> R<()> {
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 448 /* olive-oil-pick */).clone(), rt::k(K + 449).clone(), rt::k(K + 450).clone(), rt::k(K + 451).clone(), V::Int(0), rt::k(K + 452).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 453 /* gift-house-move */).clone(), rt::k(K + 454).clone(), rt::k(K + 455).clone(), rt::add(&rt::add(&rt::g_checked(n::G_LOSS, "LOSS")?, &rt::g_checked(n::G_CRISIS, "CRISIS")?)?, rt::k(K + 456))?, V::Int(2), rt::k(K + 457).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__CHOOSE_ASK, rt::k(K + 458).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 459 /* duvet-choose */).clone(), V::tuple(vec![rt::k(K + 460).clone(), rt::g_checked(n::G__CHOOSE_ASK, "_CHOOSE_ASK")?]), rt::k(K + 461).clone(), rt::k(K + 462).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 463 /* pillow-choose */).clone(), V::tuple(vec![rt::k(K + 464).clone(), rt::g_checked(n::G__CHOOSE_ASK, "_CHOOSE_ASK")?]), rt::k(K + 465).clone(), rt::k(K + 466).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 467 /* kettle-choose */).clone(), V::tuple(vec![rt::k(K + 468).clone(), rt::g_checked(n::G__CHOOSE_ASK, "_CHOOSE_ASK")?]), rt::k(K + 469).clone(), rt::k(K + 470).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 471 /* suitcase-choose */).clone(), V::tuple(vec![rt::k(K + 472).clone(), rt::g_checked(n::G__CHOOSE_ASK, "_CHOOSE_ASK")?]), rt::k(K + 473).clone(), rt::k(K + 474).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 475 /* sofa-choose */).clone(), V::tuple(vec![rt::k(K + 476).clone(), rt::g_checked(n::G__CHOOSE_ASK, "_CHOOSE_ASK")?]), rt::k(K + 477).clone(), rt::k(K + 478).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 479 /* coffee-to-buy */).clone(), rt::k(K + 480).clone(), rt::k(K + 481).clone(), rt::k(K + 482).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 483 /* rug-choose */).clone(), V::tuple(vec![rt::k(K + 484).clone(), rt::g_checked(n::G__CHOOSE_ASK, "_CHOOSE_ASK")?]), rt::k(K + 485).clone(), rt::k(K + 486).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 487 /* curtains-choose */).clone(), V::tuple(vec![rt::k(K + 488).clone(), rt::g_checked(n::G__CHOOSE_ASK, "_CHOOSE_ASK")?]), rt::k(K + 489).clone(), rt::k(K + 490).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 491 /* toaster-choose */).clone(), V::tuple(vec![rt::k(K + 492).clone(), rt::g_checked(n::G__CHOOSE_ASK, "_CHOOSE_ASK")?]), rt::k(K + 493).clone(), rt::k(K + 494).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_KITCHEN_MACHINE_VALUE, rt::k(K + 495).clone());
    rt::gset(n::G_APPLIANCE_VALUE, rt::add(&rt::g_checked(n::G_APPLIANCE_VALUE, "APPLIANCE_VALUE")?, &rt::g_checked(n::G_KITCHEN_MACHINE_VALUE, "KITCHEN_MACHINE_VALUE")?)?);
    rt::gset(n::G_KITCHEN_MACHINE_NAMES, V::tuple({ let mut l266: Vec<V> = Vec::new();
    for x267 in rt::iter(&rt::g_checked(n::G_KITCHEN_MACHINE_VALUE, "KITCHEN_MACHINE_VALUE")?)? {
    let u268 = rt::unpack(&x267, 2)?;
    let v_names = u268[0].clone();
    let v__trade = u268[1].clone();
    for x269 in rt::iter(&v_names)? {
    let v_name = x269;
    l266.push(v_name.clone());
    }
    }
l266 }));
    'l271: for x270 in rt::iter(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?)? {
        rt::gset(n::G__worth_it_entry, x270);
        if rt::eq_str(&rt::getattr(&rt::g_checked(n::G__worth_it_entry, "_worth_it_entry")?, "id")?, "appliance-worth") {
            let w272 = rt::add(&V::tuple(vec![rt::add(&rt::index(&rt::getattr(&rt::g_checked(n::G__worth_it_entry, "_worth_it_entry")?, "key")?, &V::Int(0))?, &rt::g_checked(n::G_KITCHEN_MACHINE_NAMES, "KITCHEN_MACHINE_NAMES")?)?]), &rt::b(B::tuple, &[rt::slice(&rt::getattr(&rt::g_checked(n::G__worth_it_entry, "_worth_it_entry")?, "key")?, &V::Int(1), &V::None, &V::None)?], &[])?)?;
            rt::setattr(&rt::g_checked(n::G__worth_it_entry, "_worth_it_entry")?, "key", w272)?;
        }
    }
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 496 /* sleeping-bag-choose */).clone(), V::tuple(vec![rt::k(K + 497).clone(), rt::g_checked(n::G__CHOOSE_ASK, "_CHOOSE_ASK")?]), rt::k(K + 498).clone(), rt::k(K + 499).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 500 /* second-hand-worth-it */).clone(), rt::k(K + 501).clone(), rt::k(K + 502).clone(), rt::k(K + 503).clone(), V::Int(0), rt::k(K + 504).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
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
