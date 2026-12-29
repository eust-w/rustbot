//! Generated from `bot/knowledge/dishes.py` by tools/py2rs.py.
//!
//! Dish plans: what a cooking conversation needs after the first answer.
//!
//! It also holds the first-question rows that could not go in cooking.py, which is over the world's
//! 1 MiB file cap: a spice bloomed in oil, a bird brined, and the baking faults no table knew.
//!
//! bot/knowledge/cooking.py answers the first question about a dish. A real conversation then
//! carries on: "how long in the oven?", "what temperature?", "do I need to take the skin off?",
//! "and if I stuff it?", "can I make it the day before?", "and what about the rice?". Those
//! lines name no dish at all, so a keyed entry cannot find them: what they mean is the dish the
//! conversation is already about.
//!
//! So the facts about a dish live here once, in PLANS: how hot, how long, how you know it is
//! done, whether it rests, how to get ahead, and the parts people ask about next (skin,
//! stuffing, a side). The ask entries below fire on the *shape* of the question, read the dish
//! from the last few turns (memory["turns"], memory["topic"]), and answer from its plan.
//!
//! Two guards keep this honest. An entry passes (returns None) when no dish was named in the
//! conversation, or when the dish has no fact for what was asked; and the entries keep out of
//! lines that name a dish themselves (`avoid`), because cooking.py already answers those.
//! So these entries only take the turns that fall back today.
//!
//! Timings agree with cooking.py; if one changes there, change it here too. The answers lane
//! owns this file; pass lines you do not answer rather than guessing.
//!
//! The second half of the file is the other side of the same coin: what a named dish *is*. "What is
//! a yorkshire pudding" is not a method question, and no per-dish method row answers it - the
//! question is what is on the plate. Those rows live in DISH_WHAT, one per dish, keyed by the
//! dish's own names and gated on a definition word, so a how-to line keeps its method.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 169;
const K: u32 = 20610;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 14116;
    pub const G_CAKE_AVOID: u32 = 14117;
    pub const G_CAKE_EGGS_AVOID: u32 = 14118;
    pub const G_CAKE_EGGS_KEY: u32 = 14119;
    pub const G_CAKE_KEY: u32 = 14120;
    pub const G__cake_eggs: u32 = 14121;
    pub const G__cake_plan: u32 = 14122;
    pub const G_not_a_mark_on_a_thing: u32 = 14123;
    pub const G_DAY_WORDS: u32 = 14124;
    pub const G_MIN_TYPO_LENGTH: u32 = 14125;
    pub const G__engine_reads: u32 = 14126;
    pub const G__one_edit: u32 = 14127;
    pub const G_entry: u32 = 14128;
    pub const G_tokens: u32 = 14129;
    pub const G_not_a_present: u32 = 14130;
    pub const G_reading: u32 = 14131;
    pub const G_DISH_WORDS: u32 = 14132;
    pub const G_VEG_WORDS: u32 = 14133;
    pub const G_PLANS: u32 = 14134;
    pub const G_READY_NOTES: u32 = 14135;
    pub const G_READY_NAMES: u32 = 14136;
    pub const G__ready_food: u32 = 14137;
    pub const G__ready_note: u32 = 14138;
    pub const G_SIDES: u32 = 14139;
    pub const G_SIDE_WORDS: u32 = 14140;
    pub const G_ASK_KINDS: u32 = 14141;
    pub const G__phrase_in: u32 = 14142;
    pub const G_CUT_OFF: u32 = 14143;
    pub const G__one_slip: u32 = 14144;
    pub const G__a_cut: u32 = 14145;
    pub const G__same_word: u32 = 14146;
    pub const G__slip_of: u32 = 14147;
    pub const G__A_MADE_DISH: u32 = 14148;
    pub const G__a_made_dish: u32 = 14149;
    pub const G__RULE_OUT: u32 = 14150;
    pub const G__RULE_OUT_FILLER: u32 = 14151;
    pub const G__INGREDIENT_AFTER: u32 = 14152;
    pub const G__ruled_out_near: u32 = 14153;
    pub const G_not_ruled_out: u32 = 14154;
    pub const G__ruled_out_spans: u32 = 14155;
    pub const G_dishes_ruled_out: u32 = 14156;
    pub const G__named: u32 = 14157;
    pub const G__PLAN_MARKER: u32 = 14158;
    pub const G__IDEA_ASK: u32 = 14159;
    pub const G_a_dish_is_already_the_plan: u32 = 14160;
    pub const G_dish_in: u32 = 14161;
    pub const G_PART_OF: u32 = 14162;
    pub const G_IMPLIED_ASKS: u32 = 14163;
    pub const G_PART_NOT: u32 = 14164;
    pub const G_implied_dish: u32 = 14165;
    pub const G__line_text: u32 = 14166;
    pub const G_side_in: u32 = 14167;
    pub const G_recent_texts: u32 = 14168;
    pub const G_dish_for: u32 = 14169;
    pub const G__STARCH: u32 = 14170;
    pub const G__POT: u32 = 14171;
    pub const G__heavy: u32 = 14172;
    pub const G__GLUE: u32 = 14173;
    pub const G__MUSHY_WORDS: u32 = 14174;
    pub const G__MUSHY_FIX: u32 = 14175;
    pub const G__gluey: u32 = 14176;
    pub const G__TOUGH_BAKE: u32 = 14177;
    pub const G__DRY_BAKE: u32 = 14178;
    pub const G__GRAINY: u32 = 14179;
    pub const G__GRAINY_FIX: u32 = 14180;
    pub const G__fault_groups: u32 = 14181;
    pub const G__grainy: u32 = 14182;
    pub const G__LUMPY: u32 = 14183;
    pub const G__LUMPY_FIX: u32 = 14184;
    pub const G__lumpy: u32 = 14185;
    pub const G_PROBLEMS: u32 = 14186;
    pub const G_VEG_FAMILIES: u32 = 14187;
    pub const G_VEG_NAMES: u32 = 14188;
    pub const G_VEG_FAULTS: u32 = 14189;
    pub const G__veg_fix: u32 = 14190;
    pub const G__SINK_VERBS: u32 = 14191;
    pub const G__SINK_AS_A_BAKE: u32 = 14192;
    pub const G__a_sink_is_a_bake: u32 = 14193;
    pub const G__PLAN_THAT_MIGHT_BE_RUINED: u32 = 14194;
    pub const G__ASKED_ABOUT_THE_FAULT: u32 = 14195;
    pub const G_a_plan_that_might_be_ruined: u32 = 14196;
    pub const G_problem_in: u32 = 14197;
    pub const G_FOOD_WORDS: u32 = 14198;
    pub const G__A_STATE_VERB: u32 = 14199;
    pub const G_NOT_THE_FOOD: u32 = 14200;
    pub const G__STANDS_FOR_IT: u32 = 14201;
    pub const G__the_subject_of_the_state: u32 = 14202;
    pub const G__the_state_is_about_the_food: u32 = 14203;
    pub const G__names_food: u32 = 14204;
    pub const G__COOK_PHRASES: u32 = 14205;
    pub const G_cook_ask: u32 = 14206;
    pub const G__problem: u32 = 14207;
    pub const G_PLAIN: u32 = 14208;
    pub const G_PART: u32 = 14209;
    pub const G_DONE_ASK: u32 = 14210;
    pub const G_DONE_VERB_ASK: u32 = 14211;
    pub const G_DONE_POSSESSIVE: u32 = 14212;
    pub const G_DONE_WORD: u32 = 14213;
    pub const G__ASK_NOISE: u32 = 14214;
    pub const G__GENERIC_SUBJECT: u32 = 14215;
    pub const G__ANY_FOOD: u32 = 14216;
    pub const G__any_food: u32 = 14217;
    pub const G__asks_doneness: u32 = 14218;
    pub const G_MAKING_A_FAULT: u32 = 14219;
    pub const G_ask_kind: u32 = 14220;
    pub const G_KEEP_ASK: u32 = 14221;
    pub const G_TIME_IN_ANSWER: u32 = 14222;
    pub const G_KEEPING_LEAD: u32 = 14223;
    pub const G__first_minutes: u32 = 14224;
    pub const G__last_answer_said: u32 = 14225;
    pub const G__plan_contradicts_the_last_answer: u32 = 14226;
    pub const G_PART_WORDS: u32 = 14227;
    pub const G_PART_BACKREF: u32 = 14228;
    pub const G__parts_in: u32 = 14229;
    pub const G__answering_line: u32 = 14230;
    pub const G__same_answer_but_a_new_part: u32 = 14231;
    pub const G__dish_named_in_the_line: u32 = 14232;
    pub const G__NAMES_A_SAUCE: u32 = 14233;
    pub const G_reply: u32 = 14234;
    pub const G__part_ahead: u32 = 14235;
    pub const G__KEEP_BUT_COOKING: u32 = 14236;
    pub const G__KEEP_ASK: u32 = 14237;
    pub const G__is_a_keeping_line: u32 = 14238;
    pub const G_PERSON_STATE: u32 = 14239;
    pub const G_PERSON_REST: u32 = 14240;
    pub const G_BODY_TEMPERATURE: u32 = 14241;
    pub const G__about_a_person: u32 = 14242;
    pub const G_RAW_WORDS: u32 = 14243;
    pub const G__raw_in_flight: u32 = 14244;
    pub const G__follow_up: u32 = 14245;
    pub const G_follow_up: u32 = 14246;
    pub const G_PLAN_NAMES: u32 = 14247;
    pub const G_COOKING_WORDS: u32 = 14248;
    pub const G__temp_asks: u32 = 14249;
    pub const G__RECIPE_CARDS: u32 = 14250;
    pub const G__the_heat: u32 = 14251;
    pub const G__asks: u32 = 14252;
    pub const G_ASK_OPENERS: u32 = 14253;
    pub const G_ASK_PHRASES: u32 = 14254;
    pub const G_USE_UP_PHRASES: u32 = 14255;
    pub const G__asking_for_a_side: u32 = 14256;
    pub const G_PLAN_NAMES_LONGEST: u32 = 14257;
    pub const G_WHEN_WORDS: u32 = 14258;
    pub const G_START_WORDS: u32 = 14259;
    pub const G_PERSON_START: u32 = 14260;
    pub const G_DELIBERATING_START: u32 = 14261;
    pub const G__start: u32 = 14262;
    pub const G__their_diet_refuses: u32 = 14263;
    pub const G__start_sentence: u32 = 14264;
    pub const G_STARTED_PARTS: u32 = 14265;
    pub const G_STAGE_PARTS: u32 = 14266;
    pub const G_ASK_FILLER: u32 = 14267;
    pub const G__asks_about_another_thing: u32 = 14268;
    pub const G_announced_part: u32 = 14269;
    pub const G_SIDE_METHOD: u32 = 14270;
    pub const G_GOES_WITH: u32 = 14271;
    pub const G_GOES_WITH_SHAPE: u32 = 14272;
    pub const G__asking_to_pair: u32 = 14273;
    pub const G_PAIRING_FOODS: u32 = 14274;
    pub const G_PAIRING_RICH: u32 = 14275;
    pub const G_PAIRING_PLAIN: u32 = 14276;
    pub const G_PAIRING_LEAN: u32 = 14277;
    pub const G_RICH_FOODS: u32 = 14278;
    pub const G_PLAIN_FOODS: u32 = 14279;
    pub const G__names_any: u32 = 14280;
    pub const G_asks_for_a_side_of_a_food: u32 = 14281;
    pub const G_general_sides: u32 = 14282;
    pub const G_COLOUR_CHOICE: u32 = 14283;
    pub const G__CHOICE_FRAME: u32 = 14284;
    pub const G_a_colour_choice: u32 = 14285;
    pub const G__sides: u32 = 14286;
    pub const G_IDEAS: u32 = 14287;
    pub const G_TRAY_IDEA: u32 = 14288;
    pub const G_APPLIANCE_IDEAS: u32 = 14289;
    pub const G_VEGAN_IDEA: u32 = 14290;
    pub const G_VEGGIE_IDEA: u32 = 14291;
    pub const G_VEGGIE_SWAP_IDEA: u32 = 14292;
    pub const G_VEGAN_SWAP_IDEA: u32 = 14293;
    pub const G_OVEN_WORD: u32 = 14294;
    pub const G_NICE_IDEA: u32 = 14295;
    pub const G_COMPARE_IDEAS: u32 = 14296;
    pub const G_KIDS_IDEA: u32 = 14297;
    pub const G_CHEAP_IDEA: u32 = 14298;
    pub const G_AHEAD_IDEA: u32 = 14299;
    pub const G__BIRDS: u32 = 14300;
    pub const G__RED_MEAT: u32 = 14301;
    pub const G__another_meat: u32 = 14302;
    pub const G_SUBSTITUTES: u32 = 14303;
    pub const G_DISLIKED: u32 = 14304;
    pub const G_DISLIKE_SHAPES: u32 = 14305;
    pub const G_OUT_OF_CUE: u32 = 14306;
    pub const G_KITCHEN_SWAP: u32 = 14307;
    pub const G_WASTE_WORDS: u32 = 14308;
    pub const G_FOOD_TAIL_OK: u32 = 14309;
    pub const G_HOW_WORDS: u32 = 14310;
    pub const G_GENERIC_SWAP: u32 = 14311;
    pub const G_CUPBOARD: u32 = 14312;
    pub const G__foods_named: u32 = 14313;
    pub const G_HAVE_WORDS: u32 = 14314;
    pub const G__states_what_they_have: u32 = 14315;
    pub const G__dish_in_flight: u32 = 14316;
    pub const G_SAID_DISLIKE: u32 = 14317;
    pub const G__said_dislike: u32 = 14318;
    pub const G_DINNER_ASK: u32 = 14319;
    pub const G__asks_for_a_dinner: u32 = 14320;
    pub const G_OTHER_PEOPLE: u32 = 14321;
    pub const G_SAID_DISLIKE_OTHER: u32 = 14322;
    pub const G__somebody_else_refuses: u32 = 14323;
    pub const G_LIKING: u32 = 14324;
    pub const G__two_tastes: u32 = 14325;
    pub const G_DIET_FAMILIES: u32 = 14326;
    pub const G__a_diet_family: u32 = 14327;
    pub const G_EATING_REFUSALS: u32 = 14328;
    pub const G__disliked_food: u32 = 14329;
    pub const G_SHORTAGE_MARKERS: u32 = 14330;
    pub const G_DISLIKE_VERBS: u32 = 14331;
    pub const G_PERSON_DISLIKE: u32 = 14332;
    pub const G_OWN_DISLIKE: u32 = 14333;
    pub const G__someone_elses_dislike: u32 = 14334;
    pub const G__a_shortage_the_swap_table_answers: u32 = 14335;
    pub const G_A_CHILD: u32 = 14336;
    pub const G_COOK_ASK_WORDS: u32 = 14337;
    pub const G_EATING_REFUSAL: u32 = 14338;
    pub const G__a_child_who_will_not_eat: u32 = 14339;
    pub const G_LUNCH_MEALS: u32 = 14340;
    pub const G__swap_said: u32 = 14341;
    pub const G__a_family_ruled_out: u32 = 14342;
    pub const G__dislike: u32 = 14343;
    pub const G_TIME_IN_A_STEP: u32 = 14344;
    pub const G_DISH_LEAD: u32 = 14345;
    pub const G__the_dish_still: u32 = 14346;
    pub const G_STEP_VERBS: u32 = 14347;
    pub const G_EGG_FREE_BAKE: u32 = 14348;
    pub const G_NUT_FREE_BAKE: u32 = 14349;
    pub const G_DEFER_TO_ALLERGY: u32 = 14350;
    pub const G_ALLERGENS: u32 = 14351;
    pub const G__ALLERGEN_NOTE: u32 = 14352;
    pub const G_KEEP_ASK_WORDS: u32 = 14353;
    pub const G_NOT_A_DISH: u32 = 14354;
    pub const G_NOT_A_KEEPING_QUESTION: u32 = 14355;
    pub const G_KEEP_QUALITY_WORDS: u32 = 14356;
    pub const G_BAKE_WORDS: u32 = 14357;
    pub const G_EGG_DISH_WORDS: u32 = 14358;
    pub const G_EGG_IS_THE_DISH: u32 = 14359;
    pub const G__a_dish_in_flight: u32 = 14360;
    pub const G__bake_in_flight: u32 = 14361;
    pub const G__an_egg_dish: u32 = 14362;
    pub const G__an_allergen: u32 = 14363;
    pub const G_PUDDINGS: u32 = 14364;
    pub const G_CROWD_PUDDING: u32 = 14365;
    pub const G_CROWD_WORDS: u32 = 14366;
    pub const G__a_crowd: u32 = 14367;
    pub const G_FRUIT_PUDDING: u32 = 14368;
    pub const G_DESSERT_WORDS: u32 = 14369;
    pub const G__says: u32 = 14370;
    pub const G__pudding_for: u32 = 14371;
    pub const G_ATE_ALREADY: u32 = 14372;
    pub const G_REWARDED: u32 = 14373;
    pub const G_PUDDING_ASK: u32 = 14374;
    pub const G__pudding: u32 = 14375;
    pub const G_OR_WORD: u32 = 14376;
    pub const G_PRONOUN: u32 = 14377;
    pub const G_NO_APPLIANCE: u32 = 14378;
    pub const G_SAFETY_WORDS: u32 = 14379;
    pub const G_MEAL_WORDS: u32 = 14380;
    pub const G__food_context: u32 = 14381;
    pub const G__idea_for: u32 = 14382;
    pub const G__already: u32 = 14383;
    pub const G__named_dish: u32 = 14384;
    pub const G_VEGGIE_KEY: u32 = 14385;
    pub const G_VEGGIE_CARRIERS: u32 = 14386;
    pub const G__negative_forms: u32 = 14387;
    pub const G_DIETS: u32 = 14388;
    pub const G__DIET_FOOD: u32 = 14389;
    pub const G_DAIRY_FREE_VEGGIE: u32 = 14390;
    pub const G__MEALS: u32 = 14391;
    pub const G_DIET_MEAL_ASK: u32 = 14392;
    pub const G_DIET_NOT_THIS: u32 = 14393;
    pub const G_DIET_TOO_MEDICAL: u32 = 14394;
    pub const G_DIET_RECALL: u32 = 14395;
    pub const G_VEGAN_WORD: u32 = 14396;
    pub const G_GUEST_DIET: u32 = 14397;
    pub const G_COOKING_VERB: u32 = 14398;
    pub const G_MAKE_VERB: u32 = 14399;
    pub const G__food_words: u32 = 14400;
    pub const G__names_a_food: u32 = 14401;
    pub const G__earlier_turns: u32 = 14402;
    pub const G__a_food_word_with_no_cooking: u32 = 14403;
    pub const G_cooking_under_way: u32 = 14404;
    pub const G__veggie: u32 = 14405;
    pub const G_YES_NO_ASK: u32 = 14406;
    pub const G_COOK_ASK: u32 = 14407;
    pub const G__asks_about_the_diet: u32 = 14408;
    pub const G__diet: u32 = 14409;
    pub const G_has_a_veggie_reply: u32 = 14410;
    pub const G_has_a_diet_reply: u32 = 14411;
    pub const G_has_a_dislike_reply: u32 = 14412;
    pub const G__recent_answers: u32 = 14413;
    pub const G__idea_food: u32 = 14414;
    pub const G_PICK_WORDS: u32 = 14415;
    pub const G_NICE_WORDS: u32 = 14416;
    pub const G_GUEST_WORDS: u32 = 14417;
    pub const G__CLEANING_IT: u32 = 14418;
    pub const G__PICK_ONE: u32 = 14419;
    pub const G__two_appliances: u32 = 14420;
    pub const G__appliance: u32 = 14421;
    pub const G_WHOLE_FOOD: u32 = 14422;
    pub const G__already_cooking: u32 = 14423;
    pub const G_CUT_WORDS: u32 = 14424;
    pub const G__names_an_appliance_and_a_cut: u32 = 14425;
    pub const G__idea: u32 = 14426;
    pub const G_IDEA_SHAPES: u32 = 14427;
    pub const G_IDEA_CARRIERS: u32 = 14428;
    pub const G_OUT_WORDS: u32 = 14429;
    pub const G_OUT_ASK: u32 = 14430;
    pub const G_OUT_AVOID: u32 = 14431;
    pub const G_DOUGH_STICK_LEAD: u32 = 14432;
    pub const G__dough_sticks: u32 = 14433;
    pub const G__bake_fault_more: u32 = 14434;
    pub const G_ENTRIES: u32 = 14435;
    pub const G_ANSWERS: u32 = 14436;
    pub const G_ORDER_AT_A_PLACE: u32 = 14437;
    pub const G_ORDER_AT_A_PLACE_ASK: u32 = 14438;
    pub const G__TWO_OVEN_HEAD: u32 = 14439;
    pub const G__TWO_OVEN_GAP: u32 = 14440;
    pub const G__TWO_OVEN_CAKE: u32 = 14441;
    pub const G__TWO_OVEN_SPONGE: u32 = 14442;
    pub const G__TWO_OVEN_BEEF: u32 = 14443;
    pub const G__two_dishes_plan: u32 = 14444;
    pub const G_DISH_WHAT: u32 = 14445;
    pub const G_DISH_WHAT_ASKS: u32 = 14446;
    pub const G_DISH_WHAT_LEAD: u32 = 14447;
    pub const G__opens_with_the_ask: u32 = 14448;
    pub const G_DISH_WHAT_AVOID: u32 = 14449;
    pub const G_DISH_BARE_NAMES: u32 = 14450;
    pub const G__qualified_bare_word: u32 = 14451;
    pub const G__what_is_a_dish: u32 = 14452;
    pub const G__slug: u32 = 14453;
    pub const G__names: u32 = 14454;
    pub const G__what: u32 = 14455;
}


/// The food among the doneness notes a line names, longest name first, or None.
///
/// Longest first so "brown rice" is rice and "boiled eggs" is not read as the egg in a cake;
/// the names are what the line says, not what the table is keyed on.
pub fn _ready_food(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_best = V::Undef;
    let mut v_best_len = V::Undef;
    let mut v_food = V::Undef;
    let mut v_names = V::Undef;
    let mut v__ = V::Undef;
    let mut v_name = V::Undef;
    v_line = rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } });
    let p2_0 = V::None;
    let p2_1 = V::Int(0);
    v_best = p2_0;
    v_best_len = p2_1;
    'l4: for x3 in rt::iter(&rt::method(&rt::g(n::G_READY_NOTES), "items", &[], &[])?)? {
        let w5 = x3;
        let u5 = rt::unpack(&w5, 2)?;
        v_food = u5[0].clone();
        let w6 = u5[1].clone();
        let u6 = rt::unpack(&w6, 2)?;
        v_names = u6[0].clone();
        v__ = u6[1].clone();
        'l8: for x7 in rt::iter(&v_names)? {
            v_name = x7;
            if (rt::gt(&V::int(rt::len(&v_name)?), &v_best_len)? && rt::truthy(&self::_phrase_in(&[v_line.clone(), v_name.clone()])?)) {
                let p9_0 = v_food.clone();
                let p9_1 = V::int(rt::len(&v_name)?);
                v_best = p9_0;
                v_best_len = p9_1;
            }
        }
    }
    return Ok(v_best.clone());
}
static SIG__ready_food: rt::Sig = rt::Sig { name: "_ready_food", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The doneness cue for the food the conversation is cooking, or None.
///
/// "how do i know when its done" names no food at all, so the food is the one the last line or
/// two named: the same reading a plan's `done` sentence gets, for the six foods that have no
/// plan. A plan's own dish is answered by the plan, so a line that names one is left alone.
pub fn _ready_note(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_food = V::Undef;
    let mut v_earlier = V::Undef;
    v_text = self::_line_text(&[v_understood.clone()])?;
    if rt::truthy(&self::dish_in(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    v_food = self::_ready_food(&[v_text.clone()])?;
    if rt::is_none(&v_food) {
        'l11: for x10 in rt::iter(&rt::slice(&self::recent_texts(&[v_memory.clone()])?, &V::None, &V::Int(4), &V::None)?)? {
            v_earlier = x10;
            v_food = self::_ready_food(&[v_earlier.clone()])?;
            if rt::truthy(&v_food) {
                break 'l11;
            }
        }
    }
    if rt::is_none(&v_food) {
        return Ok(V::None);
    }
    return Ok(rt::index(&rt::index(&rt::g(n::G_READY_NOTES), &v_food)?, &V::Int(1))?);
}
static SIG__ready_note: rt::Sig = rt::Sig { name: "_ready_note", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the words of `phrase` appear in `text` in order (a short run).
pub fn _phrase_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_phrase = a[1].clone();
    let mut v_wanted = V::Undef;
    let mut v_have = V::Undef;
    let mut v_n = V::Undef;
    let mut v_i = V::Undef;
    v_wanted = crate::knowledge::lookup::tokens(&[v_phrase.clone()])?;
    v_have = crate::knowledge::lookup::tokens(&[v_text.clone()])?;
    if (!rt::truthy(&v_wanted) || !rt::truthy(&v_have)) {
        return Ok(V::Bool(false));
    }
    v_n = V::int(rt::len(&v_wanted)?);
    'l13: for x12 in rt::iter(&rt::b(B::range, &[rt::add(&rt::sub(&V::int(rt::len(&v_have)?), &v_n)?, &V::Int(1))?], &[])?)? {
        v_i = x12;
        if { let mut r14 = true;
        'g14: for x15 in rt::iter(&rt::b(B::range, &[v_n.clone()], &[])?)? {
        let v_j = x15;
        if !(rt::eq(&rt::index(&v_have, &rt::add(&v_i, &v_j)?)?, &rt::index(&v_wanted, &v_j)?) || rt::truthy(&self::_same_word(&[rt::index(&v_have, &rt::add(&v_i, &v_j)?)?, rt::index(&v_wanted, &v_j)?])?)) { r14 = false; break 'g14; }
        }
r14 } {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__phrase_in: rt::Sig = rt::Sig { name: "_phrase_in", params: &["text", "phrase"], positional: 2, vararg: false, kwarg: false };

/// True when `word` is `target` with one letter wrong, missing, extra or swapped.
pub fn _one_slip(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_target = a[1].clone();
    let mut v_shorter = V::Undef;
    let mut v_longer = V::Undef;
    let mut v_i = V::Undef;
    if (rt::eq(&v_word, &v_target) || rt::lt(&V::int(rt::len(&v_word)?), &V::Int(4))? || rt::gt(&rt::b(B::abs, &[rt::sub(&V::int(rt::len(&v_word)?), &V::int(rt::len(&v_target)?))?], &[])?, &V::Int(1))?) {
        return Ok(V::Bool(false));
    }
    if rt::eq(&V::int(rt::len(&v_word)?), &V::int(rt::len(&v_target)?)) {
        return Ok(V::Bool(rt::eq(&rt::b(B::sum, &[rt::generator({ let mut l16: Vec<V> = Vec::new();
        for x17 in rt::iter(&rt::b(B::zip, &[v_word.clone(), v_target.clone()], &[])?)? {
        let u18 = rt::unpack(&x17, 2)?;
        let v_a = u18[0].clone();
        let v_b = u18[1].clone();
        if !!rt::eq(&v_a, &v_b) { continue; }
        l16.push(V::Int(1));
        }
l16 })], &[])?, &V::Int(1))));
    }
    let w19 = if rt::lt(&V::int(rt::len(&v_word)?), &V::int(rt::len(&v_target)?))? { V::tuple(vec![v_word.clone(), v_target.clone()]) } else { V::tuple(vec![v_target.clone(), v_word.clone()]) };
    let u19 = rt::unpack(&w19, 2)?;
    v_shorter = u19[0].clone();
    v_longer = u19[1].clone();
    'l21: for x20 in rt::iter(&rt::b(B::range, &[V::int(rt::len(&v_longer)?)], &[])?)? {
        v_i = x20;
        if rt::eq(&rt::add(&rt::slice(&v_longer, &V::None, &v_i, &V::None)?, &rt::slice(&v_longer, &rt::add(&v_i, &V::Int(1))?, &V::None, &V::None)?)?, &v_shorter) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__one_slip: rt::Sig = rt::Sig { name: "_one_slip", params: &["word", "target"], positional: 2, vararg: false, kwarg: false };

/// True when a word names a cut of the meat, allowing a plural and a single slip.
pub fn _a_cut(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    return Ok(V::Bool({ let mut r22 = false;
    'g22: for x23 in rt::iter(&rt::g(n::G_CUT_OFF))? {
    let v_cut = x23;
    if (rt::truthy(&self::_same_word(&[v_word.clone(), v_cut.clone()])?) || rt::truthy(&self::_one_slip(&[v_word.clone(), v_cut.clone()])?)) { r22 = true; break 'g22; }
    }
r22 }));
}
static SIG__a_cut: rt::Sig = rt::Sig { name: "_a_cut", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// eggs/egg, potatoes/potato, roasting/roast: the loose forms cooking.py matches with.
pub fn _same_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_a = a[0].clone();
    let mut v_b = a[1].clone();
    let mut v_one = V::Undef;
    let mut v_two = V::Undef;
    if rt::eq(&v_a, &v_b) {
        return Ok(V::Bool(true));
    }
    'l25: for x24 in rt::iter(&V::tuple(vec![V::tuple(vec![v_a.clone(), v_b.clone()]), V::tuple(vec![v_b.clone(), v_a.clone()])]))? {
        let w26 = x24;
        let u26 = rt::unpack(&w26, 2)?;
        v_one = u26[0].clone();
        v_two = u26[1].clone();
        if rt::gt(&V::int(rt::len(&v_one)?), &V::Int(3))? {
            if (rt::truthy(&rt::method(&v_one, "endswith", &[rt::k(K + 1 /* s */).clone()], &[])?) && rt::eq(&rt::slice(&v_one, &V::None, &V::Int(-1), &V::None)?, &v_two)) {
                return Ok(V::Bool(true));
            }
            if (rt::truthy(&rt::method(&v_one, "endswith", &[rt::k(K + 2 /* es */).clone()], &[])?) && rt::eq(&rt::slice(&v_one, &V::None, &V::Int(-2), &V::None)?, &v_two)) {
                return Ok(V::Bool(true));
            }
            if (rt::truthy(&rt::method(&v_one, "endswith", &[rt::k(K + 3 /* ing */).clone()], &[])?) && (rt::eq(&rt::slice(&v_one, &V::None, &V::Int(-3), &V::None)?, &v_two) || rt::eq(&rt::add(&rt::slice(&v_one, &V::None, &V::Int(-3), &V::None)?, rt::k(K + 4 /* e */))?, &v_two))) {
                return Ok(V::Bool(true));
            }
            if (rt::truthy(&rt::method(&v_one, "endswith", &[rt::k(K + 5 /* ed */).clone()], &[])?) && rt::eq(&rt::slice(&v_one, &V::None, &V::Int(-2), &V::None)?, &v_two)) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__same_word: rt::Sig = rt::Sig { name: "_same_word", params: &["a", "b"], positional: 2, vararg: false, kwarg: false };

/// True when the line's word is one slip from an avoided one ("brest", "thight").
///
/// The same rule the knowledge base uses on its avoid lists: a slip that could be either of
/// two words is never used to read a line, so the plan for the whole bird stays out of
/// "how long do i cook a chiken brest" and the breast entry answers the line.
pub fn _slip_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_typed = a[0].clone();
    let mut v_word = a[1].clone();
    let mut v_key = V::Undef;
    v_key = rt::lower(&rt::strip(&v_word)?)?;
    v_typed = rt::lower(&rt::strip(&{ let o27 = v_typed.clone(); if rt::truthy(&o27) { o27 } else { rt::k(K + 0 /*  */).clone() } })?)?;
    if (rt::lt(&V::int(rt::len(&v_key)?), &rt::g(n::G_MIN_TYPO_LENGTH))? || rt::lt(&V::int(rt::len(&v_typed)?), &rt::g(n::G_MIN_TYPO_LENGTH))? || rt::contains(&v_key, rt::k(K + 6 /*   */))?) {
        return Ok(V::Bool(false));
    }
    if (!rt::eq(&rt::slice(&v_typed, &V::None, &V::Int(1), &V::None)?, &rt::slice(&v_key, &V::None, &V::Int(1), &V::None)?) || rt::truthy(&crate::knowledge::lookup::_engine_reads(&[v_typed.clone()])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(crate::knowledge::lookup::_one_edit(&[v_typed.clone(), v_key.clone()])?);
}
static SIG__slip_of: rt::Sig = rt::Sig { name: "_slip_of", params: &["typed", "word"], positional: 2, vararg: false, kwarg: false };

pub fn _a_made_dish(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    return Ok(V::Bool({ let mut r28 = false;
    'g28: for x29 in rt::iter(&rt::g(n::G__A_MADE_DISH))? {
    let v_dish = x29;
    if rt::truthy(&self::_same_word(&[v_word.clone(), v_dish.clone()])?) { r28 = true; break 'g28; }
    }
r28 }));
}
static SIG__a_made_dish: rt::Sig = rt::Sig { name: "_a_made_dish", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// True when the words just before `at` rule the dish that starts there out ("isnt a roast").
pub fn _ruled_out_near(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_have = a[0].clone();
    let mut v_at = a[1].clone();
    let mut v_width = a[2].clone();
    let mut v_after = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_step = V::Undef;
    let mut v_word = V::Undef;
    v_after = rt::add(&v_at, &v_width)?;
    if rt::lt(&v_after, &V::int(rt::len(&v_have)?))? {
        v_tail = rt::method(&rt::method(&rt::index(&v_have, &v_after)?, "replace", &[rt::k(K + 7 /* ’ */).clone(), rt::k(K + 0 /*  */).clone()], &[])?, "replace", &[rt::k(K + 8 /* ' */).clone(), rt::k(K + 0 /*  */).clone()], &[])?;
        if rt::contains(&rt::g(n::G__INGREDIENT_AFTER), &v_tail)? {
            return Ok(V::Bool(false));
        }
    }
    'l31: for x30 in rt::iter(&rt::b(B::range, &[V::Int(1), rt::add(&rt::b(B::min, &[v_at.clone(), V::Int(5)], &[])?, &V::Int(1))?], &[])?)? {
        v_step = x30;
        v_word = rt::method(&rt::method(&rt::index(&v_have, &rt::sub(&v_at, &v_step)?)?, "replace", &[rt::k(K + 7 /* ’ */).clone(), rt::k(K + 0 /*  */).clone()], &[])?, "replace", &[rt::k(K + 8 /* ' */).clone(), rt::k(K + 0 /*  */).clone()], &[])?;
        if rt::contains(&rt::g(n::G__RULE_OUT_FILLER), &v_word)? {
            continue 'l31;
        }
        return Ok(V::Bool(rt::contains(&rt::g(n::G__RULE_OUT), &v_word)?));
    }
    return Ok(V::Bool(false));
}
static SIG__ruled_out_near: rt::Sig = rt::Sig { name: "_ruled_out_near", params: &["have", "at", "width"], positional: 3, vararg: false, kwarg: false };

/// A row guard: the entry answers unless the line names one of these dishes to rule it out.
///
/// "i dont want to do a roast what else could i do for 4" reached the roast's own menu row on
/// "what else", and the row then told a person who had just said no to a roast how to ring the
/// changes round the joint. The row reads the line, so it can see the refusal the way it sees
/// any other word.
pub fn not_ruled_out(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_keys = a[0].clone();
    let mut v_guard = V::Undef;
    v_guard = { static SIG: rt::Sig = rt::Sig { name: "guard", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_keys = v_keys.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::str(&{ let o35 = rt::get(&{ let o37 = v_understood.clone(); if rt::truthy(&o37) { o37 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 10 /* clean */))?; if rt::truthy(&o35) { o35 } else { { let o32 = rt::get(&{ let o34 = v_understood.clone(); if rt::truthy(&o34) { o34 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* text */))?; if rt::truthy(&o32) { o32 } else { rt::k(K + 0 /*  */).clone() } } } });
    return Ok(V::Bool(!rt::meets(&rt::b(B::set, &[v_keys.clone()], &[])?, &self::dishes_ruled_out(&[v_text.clone()])?)?));
}) };
    return Ok(v_guard.clone());
}
static SIG_not_ruled_out: rt::Sig = rt::Sig { name: "not_ruled_out", params: &[], positional: 0, vararg: true, kwarg: false };

/// The word positions of dish names the line rules out, so no shorter name inside one reads.
///
/// "i dont want a spag bol tonight" rules out the spag bol, and `bol` on its own is a name of the
/// same plate: the refusal is about the whole name it sits under, not about the words one by one.
pub fn _ruled_out_spans(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_have = a[0].clone();
    let mut v_covered = V::Undef;
    let mut v_plan = V::Undef;
    let mut v_names = V::Undef;
    let mut v_name = V::Undef;
    let mut v_wanted = V::Undef;
    let mut v_i = V::Undef;
    v_covered = rt::b(B::set, &[], &[])?;
    'l39: for x38 in rt::iter(&rt::method(&rt::g(n::G_PLANS), "values", &[], &[])?)? {
        v_plan = x38;
        'l41: for x40 in rt::iter(&rt::method(&v_plan, "get", &[rt::k(K + 11 /* names */).clone(), rt::k(K + 12).clone()], &[])?)? {
            v_names = x40;
            'l43: for x42 in rt::iter(&if rt::isa(&v_names, &[B::tuple]) { v_names.clone() } else { V::tuple(vec![v_names.clone()]) })? {
                v_name = x42;
                v_wanted = crate::knowledge::lookup::tokens(&[v_name.clone()])?;
                if (!rt::truthy(&v_wanted) || rt::gt(&V::int(rt::len(&v_wanted)?), &V::int(rt::len(&v_have)?))?) {
                    continue 'l43;
                }
                'l45: for x44 in rt::iter(&rt::b(B::range, &[rt::add(&rt::sub(&V::int(rt::len(&v_have)?), &V::int(rt::len(&v_wanted)?))?, &V::Int(1))?], &[])?)? {
                    v_i = x44;
                    if !rt::truthy(&self::_ruled_out_near(&[v_have.clone(), v_i.clone(), V::int(rt::len(&v_wanted)?)])?) {
                        continue 'l45;
                    }
                    if { let mut r46 = true;
                    'g46: for x47 in rt::iter(&rt::b(B::range, &[V::int(rt::len(&v_wanted)?)], &[])?)? {
                    let v_j = x47;
                    if !rt::truthy(&self::_same_word(&[rt::index(&v_have, &rt::add(&v_i, &v_j)?)?, rt::index(&v_wanted, &v_j)?])?) { r46 = false; break 'g46; }
                    }
r46 } {
                        let _ = rt::method(&v_covered, "update", &[rt::b(B::range, &[v_i.clone(), rt::add(&v_i, &V::int(rt::len(&v_wanted)?))?], &[])?], &[])?;
                    }
                }
            }
        }
    }
    return Ok(v_covered.clone());
}
static SIG__ruled_out_spans: rt::Sig = rt::Sig { name: "_ruled_out_spans", params: &["have"], positional: 1, vararg: false, kwarg: false };

/// The plan keys a text names only to rule them out ("isnt a roast").
///
/// `_named` stands down for these, and a table that answers a roast without naming one (the
/// joint for a crowd) asks here, because a person who has just ruled the roast out is asking
/// for something else.
pub fn dishes_ruled_out(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_have = V::Undef;
    let mut v_out = V::Undef;
    let mut v_key = V::Undef;
    let mut v_plan = V::Undef;
    let mut v_names = V::Undef;
    let mut v_name = V::Undef;
    let mut v_wanted = V::Undef;
    let mut v_i = V::Undef;
    v_have = crate::knowledge::lookup::tokens(&[{ let o48 = v_text.clone(); if rt::truthy(&o48) { o48 } else { rt::k(K + 0 /*  */).clone() } }])?;
    v_out = rt::b(B::set, &[], &[])?;
    'l50: for x49 in rt::iter(&rt::method(&rt::g(n::G_PLANS), "items", &[], &[])?)? {
        let w51 = x49;
        let u51 = rt::unpack(&w51, 2)?;
        v_key = u51[0].clone();
        v_plan = u51[1].clone();
        'l53: for x52 in rt::iter(&rt::method(&v_plan, "get", &[rt::k(K + 11 /* names */).clone(), rt::k(K + 12).clone()], &[])?)? {
            v_names = x52;
            'l55: for x54 in rt::iter(&if rt::isa(&v_names, &[B::tuple]) { v_names.clone() } else { V::tuple(vec![v_names.clone()]) })? {
                v_name = x54;
                v_wanted = crate::knowledge::lookup::tokens(&[v_name.clone()])?;
                if (!rt::truthy(&v_wanted) || rt::gt(&V::int(rt::len(&v_wanted)?), &V::int(rt::len(&v_have)?))?) {
                    continue 'l55;
                }
                'l57: for x56 in rt::iter(&rt::b(B::range, &[rt::add(&rt::sub(&V::int(rt::len(&v_have)?), &V::int(rt::len(&v_wanted)?))?, &V::Int(1))?], &[])?)? {
                    v_i = x56;
                    if ({ let mut r58 = true;
                    'g58: for x59 in rt::iter(&rt::b(B::range, &[V::int(rt::len(&v_wanted)?)], &[])?)? {
                    let v_j = x59;
                    if !rt::truthy(&self::_same_word(&[rt::index(&v_have, &rt::add(&v_i, &v_j)?)?, rt::index(&v_wanted, &v_j)?])?) { r58 = false; break 'g58; }
                    }
r58 } && rt::truthy(&self::_ruled_out_near(&[v_have.clone(), v_i.clone(), V::int(rt::len(&v_wanted)?)])?)) {
                        let _ = rt::method(&v_out, "add", &[v_key.clone()], &[])?;
                        break 'l57;
                    }
                }
            }
        }
    }
    return Ok(v_out.clone());
}
static SIG_dishes_ruled_out: rt::Sig = rt::Sig { name: "dishes_ruled_out", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// (words matched, position, plan key) of the most specific dish a text names, or None.
///
/// The longest name wins, and on a tie the one mentioned last: in "roast chicken
/// thighs" the dish being cooked is the thighs, not the roast chicken.
pub fn _named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_have = V::Undef;
    let mut v_elsewhere = V::Undef;
    let mut v_ruled = V::Undef;
    let mut v_best = V::Undef;
    let mut v_key = V::Undef;
    let mut v_plan = V::Undef;
    let mut v_names = V::Undef;
    let mut v_name = V::Undef;
    let mut v_wanted = V::Undef;
    let mut v_avoid = V::Undef;
    let mut v_i = V::Undef;
    let mut v_after = V::Undef;
    let mut v_found = V::Undef;
    v_have = crate::knowledge::lookup::tokens(&[v_text.clone()])?;
    v_elsewhere = crate::understanding::topics::says_another_thing(&[v_text.clone()])?;
    v_ruled = self::_ruled_out_spans(&[v_have.clone()])?;
    v_best = V::None;
    'l61: for x60 in rt::iter(&rt::method(&rt::g(n::G_PLANS), "items", &[], &[])?)? {
        let w62 = x60;
        let u62 = rt::unpack(&w62, 2)?;
        v_key = u62[0].clone();
        v_plan = u62[1].clone();
        'l64: for x63 in rt::iter(&rt::method(&v_plan, "get", &[rt::k(K + 11 /* names */).clone(), rt::k(K + 12).clone()], &[])?)? {
            v_names = x63;
            'l66: for x65 in rt::iter(&if rt::isa(&v_names, &[B::tuple]) { v_names.clone() } else { V::tuple(vec![v_names.clone()]) })? {
                v_name = x65;
                v_wanted = crate::knowledge::lookup::tokens(&[v_name.clone()])?;
                if (!rt::truthy(&v_wanted) || rt::gt(&V::int(rt::len(&v_wanted)?), &V::int(rt::len(&v_have)?))?) {
                    continue 'l66;
                }
                v_avoid = rt::method(&v_plan, "get", &[rt::k(K + 13 /* avoid */).clone(), rt::k(K + 12).clone()], &[])?;
                'l68: for x67 in rt::iter(&rt::b(B::range, &[rt::add(&rt::sub(&V::int(rt::len(&v_have)?), &V::int(rt::len(&v_wanted)?))?, &V::Int(1))?], &[])?)? {
                    v_i = x67;
                    if !{ let mut r69 = true;
                    'g69: for x70 in rt::iter(&rt::b(B::range, &[V::int(rt::len(&v_wanted)?)], &[])?)? {
                    let v_j = x70;
                    if !(rt::truthy(&self::_same_word(&[rt::index(&v_have, &rt::add(&v_i, &v_j)?)?, rt::index(&v_wanted, &v_j)?])?) || (rt::gt(&V::int(rt::len(&v_wanted)?), &V::Int(1))? && rt::truthy(&self::_slip_of(&[rt::index(&v_have, &rt::add(&v_i, &v_j)?)?, rt::index(&v_wanted, &v_j)?])?))) { r69 = false; break 'g69; }
                    }
r69 } {
                        continue 'l68;
                    }
                    v_after = if rt::lt(&rt::add(&v_i, &V::int(rt::len(&v_wanted)?))?, &V::int(rt::len(&v_have)?))? { rt::index(&v_have, &rt::add(&v_i, &V::int(rt::len(&v_wanted)?))?)? } else { rt::k(K + 0 /*  */).clone() };
                    if (rt::truthy(&v_after) && { let mut r71 = false;
                    'g71: for x72 in rt::iter(&v_avoid)? {
                    let v_word = x72;
                    if (rt::truthy(&self::_same_word(&[v_after.clone(), v_word.clone()])?) || rt::truthy(&self::_slip_of(&[v_after.clone(), v_word.clone()])?)) { r71 = true; break 'g71; }
                    }
r71 }) {
                        continue 'l68;
                    }
                    if (rt::truthy(&v_after) && rt::truthy(&self::_a_cut(&[v_after.clone()])?)) {
                        continue 'l68;
                    }
                    if (rt::truthy(&v_after) && rt::truthy(&self::_a_made_dish(&[v_after.clone()])?)) {
                        continue 'l68;
                    }
                    if (rt::truthy(&v_elsewhere) && { let mut r73 = false;
                    'g73: for x74 in rt::iter(&rt::slice(&v_have, &v_i, &rt::add(&v_i, &V::int(rt::len(&v_wanted)?))?, &V::None)?)? {
                    let v_word = x74;
                    if rt::contains(&v_elsewhere, &v_word)? { r73 = true; break 'g73; }
                    }
r73 }) {
                        continue 'l68;
                    }
                    if { let mut r75 = false;
                    'g75: for x76 in rt::iter(&rt::b(B::range, &[v_i.clone(), rt::add(&v_i, &V::int(rt::len(&v_wanted)?))?], &[])?)? {
                    let v_at = x76;
                    if rt::contains(&v_ruled, &v_at)? { r75 = true; break 'g75; }
                    }
r75 } {
                        continue 'l68;
                    }
                    v_found = V::tuple(vec![V::int(rt::len(&v_wanted)?), v_i.clone(), v_key.clone()]);
                    if (rt::is_none(&v_best) || rt::gt(&rt::slice(&v_found, &V::None, &V::Int(2), &V::None)?, &rt::slice(&v_best, &V::None, &V::Int(2), &V::None)?)?) {
                        v_best = v_found.clone();
                    }
                }
            }
        }
    }
    return Ok(v_best.clone());
}
static SIG__named: rt::Sig = rt::Sig { name: "_named", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line names a dish and says that is what is being cooked.
///
/// `fancy a spag bol tonight` and `thinking of doing a roast on sunday` name the dish they mean
/// to cook, so the idea row that picked a traybake for them and the evening plan that gave them
/// a lecture about their evening were both answering a question nobody asked. A line that asks
/// what to cook, or that names a food to get away from, is not this: its dish name is material.
pub fn a_dish_is_already_the_plan(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    v_text = rt::lower(&rt::str(&{ let o77 = v_text.clone(); if rt::truthy(&o77) { o77 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if (!rt::truthy(&v_text) || rt::is_none(&self::dish_in(&[v_text.clone()])?)) {
        return Ok(V::Bool(false));
    }
    if !{ let mut r78 = false;
    'g78: for x79 in rt::iter(&rt::g(n::G__PLAN_MARKER))? {
    let v_marker = x79;
    if rt::contains(&v_text, &v_marker)? { r78 = true; break 'g78; }
    }
r78 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!{ let mut r80 = false;
    'g80: for x81 in rt::iter(&rt::g(n::G__IDEA_ASK))? {
    let v_phrase = x81;
    if rt::contains(&v_text, &v_phrase)? { r80 = true; break 'g80; }
    }
r80 }));
}
static SIG_a_dish_is_already_the_plan: rt::Sig = rt::Sig { name: "a_dish_is_already_the_plan", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The plan key a piece of text names, or None.
pub fn dish_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    if (!rt::isa(&v_text, &[B::str]) || !rt::truthy(&rt::strip(&v_text)?)) {
        return Ok(V::None);
    }
    v_found = self::_named(&[v_text.clone()])?;
    return Ok(if rt::truthy(&v_found) { rt::index(&v_found, &V::Int(2))? } else { V::None });
}
static SIG_dish_in: rt::Sig = rt::Sig { name: "dish_in", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The dish a part word belongs to ('frosting' -> the cake plan), or None.
pub fn implied_dish(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_part = V::Undef;
    let mut v_key = V::Undef;
    if (!rt::isa(&v_text, &[B::str]) || !rt::truthy(&rt::strip(&v_text)?)) {
        return Ok(V::None);
    }
    if { let mut r82 = false;
    'g82: for x83 in rt::iter(&rt::g(n::G_PART_NOT))? {
    let v_no = x83;
    if rt::truthy(&self::_phrase_in(&[v_text.clone(), v_no.clone()])?) { r82 = true; break 'g82; }
    }
r82 } {
        return Ok(V::None);
    }
    'l85: for x84 in rt::iter(&rt::method(&rt::g(n::G_PART_OF), "items", &[], &[])?)? {
        let w86 = x84;
        let u86 = rt::unpack(&w86, 2)?;
        v_part = u86[0].clone();
        v_key = u86[1].clone();
        if (rt::truthy(&self::_phrase_in(&[v_text.clone(), v_part.clone()])?) && rt::contains(&rt::g(n::G_PLANS), &v_key)?) {
            return Ok(v_key.clone());
        }
    }
    return Ok(V::None);
}
static SIG_implied_dish: rt::Sig = rt::Sig { name: "implied_dish", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The user's line as the matcher keeps it, or ''.
pub fn _line_text(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok({ let o88 = rt::get(&v_understood, rt::k(K + 14 /* norm_text */))?; if rt::truthy(&o88) { o88 } else { { let o87 = rt::get(&v_understood, rt::k(K + 10 /* clean */))?; if rt::truthy(&o87) { o87 } else { rt::k(K + 0 /*  */).clone() } } } });
}
static SIG__line_text: rt::Sig = rt::Sig { name: "_line_text", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The side a line names ('rice', 'potatoes', ...), or None.
///
/// A colour in front of "one" is a choice between two objects and names no side: see
/// `COLOUR_CHOICE`.
pub fn side_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_key = V::Undef;
    let mut v_phrases = V::Undef;
    let mut v_phrase = V::Undef;
    if rt::truthy(&self::a_colour_choice(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    'l90: for x89 in rt::iter(&rt::method(&rt::g(n::G_SIDE_WORDS), "items", &[], &[])?)? {
        let w91 = x89;
        let u91 = rt::unpack(&w91, 2)?;
        v_key = u91[0].clone();
        v_phrases = u91[1].clone();
        'l93: for x92 in rt::iter(&v_phrases)? {
            v_phrase = x92;
            if rt::truthy(&self::_phrase_in(&[v_text.clone(), v_phrase.clone()])?) {
                return Ok(v_key.clone());
            }
        }
    }
    return Ok(V::None);
}
static SIG_side_in: rt::Sig = rt::Sig { name: "side_in", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// What the conversation has been about, newest first, in the user's own words.
///
/// Only their lines count: a dish the bot mentioned in passing ("with rice or bread") is
/// not the dish they are cooking, and would be the wrong plan to answer from.
pub fn recent_texts(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_users = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_record = V::Undef;
    v_users = V::list(vec![]);
    v_turns = rt::get(&v_memory, rt::k(K + 15 /* turns */))?;
    if rt::isa(&v_turns, &[B::list]) {
        'l95: for x94 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_turns, &V::Int(-4), &V::None, &V::None)?], &[])?)? {
            v_turn = x94;
            if (rt::isa(&v_turn, &[B::dict]) && rt::isa(&rt::get(&v_turn, rt::k(K + 16 /* user */))?, &[B::str])) {
                let _ = rt::method(&v_users, "append", &[rt::index(&v_turn, rt::k(K + 16 /* user */))?], &[])?;
            }
        }
    }
    v_record = rt::get(&v_memory, rt::k(K + 17 /* topic */))?;
    if (rt::isa(&v_record, &[B::dict]) && rt::isa(&rt::get(&v_record, rt::k(K + 9 /* text */))?, &[B::str])) {
        let _ = rt::method(&v_users, "append", &[rt::index(&v_record, rt::k(K + 9 /* text */))?], &[])?;
    }
    return Ok(v_users.clone());
}
static SIG_recent_texts: rt::Sig = rt::Sig { name: "recent_texts", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The dish this conversation is about: named in the line itself, or just before it.
///
/// The user's own words come first, because what they said is the dish they mean; the
/// lines before count only when this one names nothing nameable ("do I need to take the skin
/// off?" after "what can I cook with chicken thighs?"). A line that names a food with no plan
/// of its own ("how do I know when rice is done") is about that food, not about the bird
/// roasted two turns ago, so it gets nothing.
pub fn dish_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_key = V::Undef;
    let mut v_earlier = V::Undef;
    v_text = rt::k(K + 0 /*  */).clone();
    if rt::isa(&v_understood, &[B::dict]) {
        v_text = { let o97 = rt::get(&v_understood, rt::k(K + 14 /* norm_text */))?; if rt::truthy(&o97) { o97 } else { { let o96 = rt::get(&v_understood, rt::k(K + 10 /* clean */))?; if rt::truthy(&o96) { o96 } else { rt::k(K + 0 /*  */).clone() } } } };
    }
    v_key = self::dish_in(&[v_text.clone()])?;
    if rt::truthy(&v_key) {
        return Ok(v_key.clone());
    }
    if rt::truthy(&self::_names_food(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    'l99: for x98 in rt::iter(&rt::slice(&self::recent_texts(&[v_memory.clone()])?, &V::None, &V::Int(6), &V::None)?)? {
        v_earlier = x98;
        v_key = self::dish_in(&[v_earlier.clone()])?;
        if rt::truthy(&v_key) {
            return Ok(v_key.clone());
        }
    }
    return Ok(V::None);
}
static SIG_dish_for: rt::Sig = rt::Sig { name: "dish_for", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Bread and cakes go heavy for one reason, and mash, rice or porridge for the other.
pub fn _heavy(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    v_words = V::list({ let mut l100: Vec<V> = Vec::new();
    for x101 in rt::iter(&{ let o102 = rt::get(&{ let o104 = v_understood.clone(); if rt::truthy(&o104) { o104 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 18 /* words */))?; if rt::truthy(&o102) { o102 } else { V::list(vec![]) } })? {
    let v_word = x101;
    l100.push(rt::lower(&rt::str(&v_word))?);
    }
l100 });
    if { let mut r105 = false;
    'g105: for x106 in rt::iter(&v_words)? {
    let v_word = x106;
    for x107 in rt::iter(&rt::g(n::G__POT))? {
    let v_wanted = x107;
    if rt::truthy(&self::_same_word(&[v_word.clone(), v_wanted.clone()])?) { r105 = true; break 'g105; }
    }
    }
r105 } {
        return Ok(V::None);
    }
    if { let mut r108 = false;
    'g108: for x109 in rt::iter(&v_words)? {
    let v_word = x109;
    for x110 in rt::iter(rt::k(K + 19))? {
    let v_wanted = x110;
    if rt::truthy(&self::_same_word(&[v_word.clone(), v_wanted.clone()])?) { r108 = true; break 'g108; }
    }
    }
r108 } {
        return Ok(rt::k(K + 20).clone());
    }
    if { let mut r111 = false;
    'g111: for x112 in rt::iter(&v_words)? {
    let v_word = x112;
    for x113 in rt::iter(&rt::g(n::G__STARCH))? {
    let v_wanted = x113;
    if rt::truthy(&self::_same_word(&[v_word.clone(), v_wanted.clone()])?) { r111 = true; break 'g111; }
    }
    }
r111 } {
        return Ok(rt::k(K + 21).clone());
    }
    return Ok(rt::k(K + 22).clone());
}
static SIG__heavy: rt::Sig = rt::Sig { name: "_heavy", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A gluey dish gets the fix for the dish it is, not the rice instruction.
pub fn _gluey(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_mushy = V::Undef;
    let mut v_have = V::Undef;
    v_words = V::list({ let mut l114: Vec<V> = Vec::new();
    for x115 in rt::iter(&{ let o116 = rt::get(&{ let o118 = v_understood.clone(); if rt::truthy(&o118) { o118 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 18 /* words */))?; if rt::truthy(&o116) { o116 } else { V::list(vec![]) } })? {
    let v_word = x115;
    l114.push(rt::lower(&rt::str(&v_word))?);
    }
l114 });
    v_mushy = V::Bool({ let mut r119 = false;
    'g119: for x120 in rt::iter(&v_words)? {
    let v_word = x120;
    for x121 in rt::iter(&rt::g(n::G__MUSHY_WORDS))? {
    let v_wanted = x121;
    if rt::truthy(&self::_same_word(&[v_word.clone(), v_wanted.clone()])?) { r119 = true; break 'g119; }
    }
    }
r119 });
    if rt::truthy(&v_mushy) {
        if { let mut r122 = false;
        'g122: for x123 in rt::iter(&v_words)? {
        let v_word = x123;
        for x124 in rt::iter(rt::k(K + 19))? {
        let v_wanted = x124;
        if rt::truthy(&self::_same_word(&[v_word.clone(), v_wanted.clone()])?) { r122 = true; break 'g122; }
        }
        }
r122 } {
            return Ok(rt::index(&rt::g(n::G__MUSHY_FIX), rt::k(K + 23 /* mash */))?);
        }
        if { let mut r125 = false;
        'g125: for x126 in rt::iter(&v_words)? {
        let v_word = x126;
        for x127 in rt::iter(rt::k(K + 24))? {
        let v_wanted = x127;
        if rt::truthy(&self::_same_word(&[v_word.clone(), v_wanted.clone()])?) { r125 = true; break 'g125; }
        }
        }
r125 } {
            return Ok(rt::index(&rt::g(n::G__MUSHY_FIX), rt::k(K + 25 /* bake */))?);
        }
        if { let mut r128 = false;
        'g128: for x129 in rt::iter(&v_words)? {
        let v_word = x129;
        for x130 in rt::iter(rt::k(K + 26))? {
        let v_wanted = x130;
        if rt::truthy(&self::_same_word(&[v_word.clone(), v_wanted.clone()])?) { r128 = true; break 'g128; }
        }
        }
r128 } {
            return Ok(rt::index(&rt::g(n::G__MUSHY_FIX), rt::k(K + 27 /* risotto */))?);
        }
        if { let mut r131 = false;
        'g131: for x132 in rt::iter(&v_words)? {
        let v_word = x132;
        for x133 in rt::iter(rt::k(K + 28))? {
        let v_wanted = x133;
        if rt::truthy(&self::_same_word(&[v_word.clone(), v_wanted.clone()])?) { r131 = true; break 'g131; }
        }
        }
r131 } {
            return Ok(rt::index(&rt::g(n::G__MUSHY_FIX), rt::k(K + 29 /* sauce */))?);
        }
        if { let mut r134 = false;
        'g134: for x135 in rt::iter(&v_words)? {
        let v_word = x135;
        for x136 in rt::iter(rt::k(K + 30))? {
        let v_wanted = x136;
        if rt::truthy(&self::_same_word(&[v_word.clone(), v_wanted.clone()])?) { r134 = true; break 'g134; }
        }
        }
r134 } {
            return Ok(rt::index(&rt::g(n::G__MUSHY_FIX), rt::k(K + 31 /* rice */))?);
        }
        if { let mut r137 = false;
        'g137: for x138 in rt::iter(&v_words)? {
        let v_word = x138;
        for x139 in rt::iter(rt::k(K + 32))? {
        let v_wanted = x139;
        if rt::truthy(&self::_same_word(&[v_word.clone(), v_wanted.clone()])?) { r137 = true; break 'g137; }
        }
        }
r137 } {
            return Ok(rt::index(&rt::g(n::G__MUSHY_FIX), rt::k(K + 33 /* grain */))?);
        }
        if { let mut r140 = false;
        'g140: for x141 in rt::iter(&v_words)? {
        let v_word = x141;
        for x142 in rt::iter(rt::k(K + 34))? {
        let v_wanted = x142;
        if rt::truthy(&self::_same_word(&[v_word.clone(), v_wanted.clone()])?) { r140 = true; break 'g140; }
        }
        }
r140 } {
            return Ok(rt::index(&rt::g(n::G__MUSHY_FIX), rt::k(K + 35 /* porridge */))?);
        }
        return Ok(rt::index(&rt::g(n::G__MUSHY_FIX), rt::k(K + 0 /*  */))?);
    }
    v_have = V::Bool({ let mut r143 = false;
    'g143: for x144 in rt::iter(&rt::g(n::G__GLUE))? {
    let v_group = x144;
    for x145 in rt::iter(&v_words)? {
    let v_word = x145;
    if { let mut r146 = false;
    'g146: for x147 in rt::iter(&v_group)? {
    let v_wanted = x147;
    if rt::truthy(&self::_same_word(&[v_word.clone(), v_wanted.clone()])?) { r146 = true; break 'g146; }
    }
r146 } { r143 = true; break 'g143; }
    }
    }
r143 });
    if !rt::truthy(&v_have) {
        return Ok(rt::k(K + 36).clone());
    }
    if { let mut r148 = false;
    'g148: for x149 in rt::iter(&v_words)? {
    let v_word = x149;
    for x150 in rt::iter(rt::k(K + 19))? {
    let v_wanted = x150;
    if rt::truthy(&self::_same_word(&[v_word.clone(), v_wanted.clone()])?) { r148 = true; break 'g148; }
    }
    }
r148 } {
        return Ok(rt::k(K + 37).clone());
    }
    if { let mut r151 = false;
    'g151: for x152 in rt::iter(&v_words)? {
    let v_word = x152;
    for x153 in rt::iter(rt::k(K + 38))? {
    let v_wanted = x153;
    if rt::truthy(&self::_same_word(&[v_word.clone(), v_wanted.clone()])?) { r151 = true; break 'g151; }
    }
    }
r151 } {
        return Ok(rt::k(K + 39).clone());
    }
    if { let mut r154 = false;
    'g154: for x155 in rt::iter(&v_words)? {
    let v_word = x155;
    for x156 in rt::iter(rt::k(K + 32))? {
    let v_wanted = x156;
    if rt::truthy(&self::_same_word(&[v_word.clone(), v_wanted.clone()])?) { r154 = true; break 'g154; }
    }
    }
r154 } {
        return Ok(rt::k(K + 40).clone());
    }
    return Ok(rt::k(K + 41).clone());
}
static SIG__gluey: rt::Sig = rt::Sig { name: "_gluey", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Which food family the line is about, or None when the line names no food at all.
///
/// A line that names nothing - "how do i stop it going lumpy", or the bare "why" after an
/// answer - is the previous card's business: the gravy card it followed already says which way
/// the flour went in, and the general mixing sentence in its place was a step down. So the
/// borrowing stops here and the row passes.
pub fn _fault_groups(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_groups = a[2].clone();
    let mut v_said = V::Undef;
    let mut v_names = V::Undef;
    let mut v_key = V::Undef;
    v_said = V::list({ let mut l157: Vec<V> = Vec::new();
    for x158 in rt::iter(&{ let o159 = rt::get(&{ let o161 = v_understood.clone(); if rt::truthy(&o161) { o161 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 18 /* words */))?; if rt::truthy(&o159) { o159 } else { V::list(vec![]) } })? {
    let v_word = x158;
    l157.push(rt::lower(&rt::str(&v_word))?);
    }
l157 });
    'l163: for x162 in rt::iter(&v_groups)? {
        let w164 = x162;
        let u164 = rt::unpack(&w164, 2)?;
        v_names = u164[0].clone();
        v_key = u164[1].clone();
        if { let mut r165 = false;
        'g165: for x166 in rt::iter(&v_said)? {
        let v_word = x166;
        for x167 in rt::iter(&v_names)? {
        let v_wanted = x167;
        if rt::truthy(&self::_same_word(&[v_word.clone(), v_wanted.clone()])?) { r165 = true; break 'g165; }
        }
        }
r165 } {
            return Ok(v_key.clone());
        }
    }
    if !rt::truthy(&self::_names_food(&[self::_line_text(&[v_understood.clone()])?])?) {
        return Ok(V::None);
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__fault_groups: rt::Sig = rt::Sig { name: "_fault_groups", params: &["memory", "understood", "groups"], positional: 3, vararg: false, kwarg: false };

/// A grainy dish gets the cause of the break, which is different for meat, mash and eggs.
pub fn _grainy(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_key = V::Undef;
    v_key = self::_fault_groups(&[v_memory.clone(), v_understood.clone(), rt::g(n::G__GRAINY)])?;
    return Ok(if rt::is_none(&v_key) { V::None } else { rt::index(&rt::g(n::G__GRAINY_FIX), &v_key)? });
}
static SIG__grainy: rt::Sig = rt::Sig { name: "_grainy", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Lumpy is a mixing fault, so the food in the line decides the tool and the next step.
pub fn _lumpy(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_key = V::Undef;
    v_key = self::_fault_groups(&[v_memory.clone(), v_understood.clone(), rt::g(n::G__LUMPY)])?;
    return Ok(if rt::is_none(&v_key) { V::None } else { rt::index(&rt::g(n::G__LUMPY_FIX), &v_key)? });
}
static SIG__lumpy: rt::Sig = rt::Sig { name: "_lumpy", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The fix for a vegetable that stayed hard or went tough, or None.
pub fn _veg_fix(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_names = V::Undef;
    let mut v_fix = V::Undef;
    let mut v_name = V::Undef;
    if (!rt::isa(&v_text, &[B::str]) || !rt::truthy(&v_text)) {
        return Ok(V::None);
    }
    if !{ let mut r168 = false;
    'g168: for x169 in rt::iter(&rt::g(n::G_VEG_FAULTS))? {
    let v_fault = x169;
    if rt::truthy(&self::_phrase_in(&[v_text.clone(), v_fault.clone()])?) { r168 = true; break 'g168; }
    }
r168 } {
        return Ok(V::None);
    }
    if { let mut r170 = false;
    'g170: for x171 in rt::iter(rt::k(K + 42))? {
    let v_whole = x171;
    if rt::truthy(&self::_phrase_in(&[v_text.clone(), v_whole.clone()])?) { r170 = true; break 'g170; }
    }
r170 } {
        return Ok(rt::k(K + 43).clone());
    }
    if { let mut r172 = false;
    'g172: for x173 in rt::iter(rt::k(K + 44))? {
    let v_word = x173;
    if rt::truthy(&self::_phrase_in(&[v_text.clone(), v_word.clone()])?) { r172 = true; break 'g172; }
    }
r172 } {
        if { let mut r174 = false;
        'g174: for x175 in rt::iter(rt::k(K + 45))? {
        let v_word = x175;
        if rt::truthy(&self::_phrase_in(&[v_text.clone(), v_word.clone()])?) { r174 = true; break 'g174; }
        }
r174 } {
            return Ok(rt::k(K + 46).clone());
        }
        return Ok(rt::k(K + 47).clone());
    }
    if { let mut r176 = false;
    'g176: for x177 in rt::iter(rt::k(K + 48))? {
    let v_word = x177;
    if rt::truthy(&self::_phrase_in(&[v_text.clone(), v_word.clone()])?) { r176 = true; break 'g176; }
    }
r176 } {
        return Ok(rt::k(K + 49).clone());
    }
    if { let mut r178 = false;
    'g178: for x179 in rt::iter(rt::k(K + 50))? {
    let v_word = x179;
    if rt::truthy(&self::_phrase_in(&[v_text.clone(), v_word.clone()])?) { r178 = true; break 'g178; }
    }
r178 } {
        return Ok(V::None);
    }
    'l181: for x180 in rt::iter(&rt::g(n::G_VEG_FAMILIES))? {
        let w182 = x180;
        let u182 = rt::unpack(&w182, 2)?;
        v_names = u182[0].clone();
        v_fix = u182[1].clone();
        'l184: for x183 in rt::iter(&v_names)? {
            v_name = x183;
            if rt::truthy(&self::_phrase_in(&[v_text.clone(), v_name.clone()])?) {
                return Ok(v_fix.clone());
            }
        }
    }
    return Ok(V::None);
}
static SIG__veg_fix: rt::Sig = rt::Sig { name: "_veg_fix", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when a "sink" in this text is the verb about a bake, not the kitchen sink.
pub fn _a_sink_is_a_bake(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_low = V::Undef;
    v_low = rt::lower(&{ let o185 = v_text.clone(); if rt::truthy(&o185) { o185 } else { rt::k(K + 0 /*  */).clone() } })?;
    return Ok(V::Bool({ let mut r186 = false;
    'g186: for x187 in rt::iter(&rt::g(n::G__SINK_AS_A_BAKE))? {
    let v_word = x187;
    if rt::truthy(&self::_phrase_in(&[v_low.clone(), v_word.clone()])?) { r186 = true; break 'g186; }
    }
r186 }));
}
static SIG__a_sink_is_a_bake: rt::Sig = rt::Sig { name: "_a_sink_is_a_bake", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True unless the line is weighing what a choice would do to a dish, not reporting a fault.
///
/// One reader for every row that answers a dish that went wrong - the fault list in
/// `cooking_gaps`, the bake list beside it, and this module's own table of everyday problems -
/// because the fault is the same in all of them and a fix that only reaches one leaves the same
/// wrong answer on the same line two entries over.
pub fn a_plan_that_might_be_ruined(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(true));
    }
    v_text = rt::str(&{ let o190 = rt::get(&v_understood, rt::k(K + 51 /* plain */))?; if rt::truthy(&o190) { o190 } else { { let o189 = rt::get(&v_understood, rt::k(K + 10 /* clean */))?; if rt::truthy(&o189) { o189 } else { { let o188 = rt::get(&v_understood, rt::k(K + 9 /* text */))?; if rt::truthy(&o188) { o188 } else { rt::k(K + 0 /*  */).clone() } } } } } });
    if rt::truthy(&rt::method(&rt::g(n::G__ASKED_ABOUT_THE_FAULT), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::is_none(&rt::method(&rt::g(n::G__PLAN_THAT_MIGHT_BE_RUINED), "search", &[v_text.clone()], &[])?)));
}
static SIG_a_plan_that_might_be_ruined: rt::Sig = rt::Sig { name: "a_plan_that_might_be_ruined", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Which of the everyday problems this text names, or None.
pub fn problem_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_key = V::Undef;
    let mut v_words = V::Undef;
    let mut v__general = V::Undef;
    let mut v__by_dish = V::Undef;
    let mut v_word = V::Undef;
    'l192: for x191 in rt::iter(&rt::method(&rt::g(n::G_PROBLEMS), "items", &[], &[])?)? {
        let w193 = x191;
        let u193 = rt::unpack(&w193, 2)?;
        v_key = u193[0].clone();
        let w194 = u193[1].clone();
        let u194 = rt::unpack(&w194, 3)?;
        v_words = u194[0].clone();
        v__general = u194[1].clone();
        v__by_dish = u194[2].clone();
        'l196: for x195 in rt::iter(&v_words)? {
            v_word = x195;
            if (rt::contains(&rt::g(n::G__SINK_VERBS), &v_word)? && !rt::truthy(&self::_a_sink_is_a_bake(&[v_text.clone()])?)) {
                continue 'l196;
            }
            if rt::truthy(&self::_phrase_in(&[v_text.clone(), v_word.clone()])?) {
                return Ok(v_key.clone());
            }
        }
    }
    return Ok(V::None);
}
static SIG_problem_in: rt::Sig = rt::Sig { name: "problem_in", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The words the state `word` is said of, or [] when the line states no subject.
///
/// "the soil is dry" -> ["soil"]; "my muffins are dry" -> ["muffins"]; "dry again" -> []. The
/// clause the state sits in is what decides, because a line can say two things at once.
pub fn _the_subject_of_the_state(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_word = a[1].clone();
    let mut v_low = V::Undef;
    let mut v_found = V::Undef;
    let mut v_before = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_words = V::Undef;
    let mut v_verbs = V::Undef;
    let mut v_subject = V::Undef;
    v_low = rt::lower(&v_text)?;
    v_found = rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 52 /* \\b */), &rt::b(B::re_escape, &[rt::lower(&v_word)?], &[])?)?, rt::k(K + 52 /* \\b */))?, v_low.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::list(vec![]));
    }
    v_before = rt::slice(&v_low, &V::None, &rt::method(&v_found, "start", &[], &[])?, &V::None)?;
    v_clause = rt::index(&rt::b(B::re_split, &[rt::k(K + 53 /* [,.;:!?]|\\band\\b */).clone(), v_before.clone()], &[])?, &V::Int(-1))?;
    v_words = rt::split(&v_clause)?;
    v_verbs = V::list({ let mut l197: Vec<V> = Vec::new();
    for x198 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
    let u199 = rt::unpack(&x198, 2)?;
    let v_i = u199[0].clone();
    let v_one = u199[1].clone();
    if !rt::truthy(&rt::method(&rt::g(n::G__A_STATE_VERB), "fullmatch", &[v_one.clone()], &[])?) { continue; }
    l197.push(v_i.clone());
    }
l197 });
    if !rt::truthy(&v_verbs) {
        return Ok(V::list(vec![]));
    }
    v_subject = V::list({ let mut l200: Vec<V> = Vec::new();
    for x201 in rt::iter(&rt::slice(&v_words, &V::None, &rt::index(&v_verbs, &V::Int(-1))?, &V::None)?)? {
    let v_one = x201;
    if !rt::truthy(&rt::method(&v_one, "isalpha", &[], &[])?) { continue; }
    l200.push(v_one.clone());
    }
l200 });
    return Ok(rt::slice(&v_subject, &V::Int(-2), &V::None, &V::None)?);
}
static SIG__the_subject_of_the_state: rt::Sig = rt::Sig { name: "_the_subject_of_the_state", params: &["text", "word"], positional: 2, vararg: false, kwarg: false };

/// Whether the fault `key` is said of the dish, and not of something else in the room.
///
/// "my muffins are dry" says dry of the muffins and wants the bake answer. "i water them when
/// the soil is dry" says dry of the soil, and the roast answer that followed was a fluent reply
/// about something else entirely. The state's own subject decides, and only a subject that names
/// a place, a surface, a material or a part of a person turns the table down; a subject that
/// names anything else - a dish, a food, a pronoun - is left to the answer it already had.
pub fn _the_state_is_about_the_food(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_key = a[1].clone();
    let mut v_words = V::Undef;
    let mut v__general = V::Undef;
    let mut v__by_dish = V::Undef;
    let mut v_word = V::Undef;
    let mut v_subject = V::Undef;
    let w202 = rt::index(&rt::g(n::G_PROBLEMS), &v_key)?;
    let u202 = rt::unpack(&w202, 3)?;
    v_words = u202[0].clone();
    v__general = u202[1].clone();
    v__by_dish = u202[2].clone();
    'l204: for x203 in rt::iter(&v_words)? {
        v_word = x203;
        v_subject = self::_the_subject_of_the_state(&[v_text.clone(), v_word.clone()])?;
        if !rt::truthy(&v_subject) {
            continue 'l204;
        }
        if { let mut r205 = false;
        'g205: for x206 in rt::iter(&v_subject)? {
        let v_one = x206;
        if rt::contains(&rt::g(n::G__STANDS_FOR_IT), &v_one)? { r205 = true; break 'g205; }
        }
r205 } {
            return Ok(V::Bool(true));
        }
        if { let mut r207 = false;
        'g207: for x208 in rt::iter(&v_subject)? {
        let v_one = x208;
        for x209 in rt::iter(&rt::g(n::G_NOT_THE_FOOD))? {
        let v_not_food = x209;
        if rt::truthy(&self::_same_word(&[v_one.clone(), v_not_food.clone()])?) { r207 = true; break 'g207; }
        }
        }
r207 } {
            return Ok(V::Bool(false));
        }
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(true));
}
static SIG__the_state_is_about_the_food: rt::Sig = rt::Sig { name: "_the_state_is_about_the_food", params: &["text", "key"], positional: 2, vararg: false, kwarg: false };

pub fn _names_food(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::Bool({ let mut r210 = false;
    'g210: for x211 in rt::iter(&crate::knowledge::lookup::tokens(&[v_text.clone()])?)? {
    let v_word = x211;
    for x212 in rt::iter(&rt::g(n::G_FOOD_WORDS))? {
    let v_food = x212;
    if rt::truthy(&self::_same_word(&[v_word.clone(), v_food.clone()])?) { r210 = true; break 'g210; }
    }
    }
r210 }));
}
static SIG__names_food: rt::Sig = rt::Sig { name: "_names_food", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks what to make or eat with a food it names.
pub fn cook_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&{ let o216 = rt::get(&{ let o218 = v_understood.clone(); if rt::truthy(&o218) { o218 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 14 /* norm_text */))?; if rt::truthy(&o216) { o216 } else { { let o213 = rt::get(&{ let o215 = v_understood.clone(); if rt::truthy(&o215) { o215 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 10 /* clean */))?; if rt::truthy(&o213) { o213 } else { rt::k(K + 0 /*  */).clone() } } } })?;
    if !{ let mut r219 = false;
    'g219: for x220 in rt::iter(&rt::g(n::G__COOK_PHRASES))? {
    let v_word = x220;
    if rt::contains(&v_text, &v_word)? { r219 = true; break 'g219; }
    }
r219 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r221 = false;
    'g221: for x222 in rt::iter(&rt::g(n::G_FOOD_WORDS))? {
    let v_food = x222;
    if rt::contains(&v_text, &v_food)? { r221 = true; break 'g221; }
    }
r221 }));
}
static SIG_cook_ask: rt::Sig = rt::Sig { name: "cook_ask", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The fix for the thing that keeps going wrong, about the dish being cooked.
pub fn _problem(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_key = V::Undef;
    let mut v_earlier = V::Undef;
    let mut v_words = V::Undef;
    let mut v_general = V::Undef;
    let mut v_by_dish = V::Undef;
    let mut v_dish = V::Undef;
    let mut v_veg = V::Undef;
    v_text = rt::k(K + 0 /*  */).clone();
    if rt::isa(&v_understood, &[B::dict]) {
        v_text = { let o224 = rt::get(&v_understood, rt::k(K + 14 /* norm_text */))?; if rt::truthy(&o224) { o224 } else { { let o223 = rt::get(&v_understood, rt::k(K + 10 /* clean */))?; if rt::truthy(&o223) { o223 } else { rt::k(K + 0 /*  */).clone() } } } };
    }
    v_key = self::problem_in(&[v_text.clone()])?;
    if (rt::truthy(&v_key) && !rt::truthy(&self::_the_state_is_about_the_food(&[v_text.clone(), v_key.clone()])?)) {
        return Ok(V::None);
    }
    if !rt::truthy(&v_key) {
        'l226: for x225 in rt::iter(&rt::slice(&self::recent_texts(&[v_memory.clone()])?, &V::None, &V::Int(2), &V::None)?)? {
            v_earlier = x225;
            v_key = self::problem_in(&[v_earlier.clone()])?;
            if (rt::truthy(&v_key) && !rt::truthy(&self::_the_state_is_about_the_food(&[v_earlier.clone(), v_key.clone()])?)) {
                v_key = V::None;
                continue 'l226;
            }
            if rt::truthy(&v_key) {
                break 'l226;
            }
        }
    }
    if !rt::truthy(&v_key) {
        return Ok(self::_veg_fix(&[v_text.clone()])?);
    }
    let w227 = rt::index(&rt::g(n::G_PROBLEMS), &v_key)?;
    let u227 = rt::unpack(&w227, 3)?;
    v_words = u227[0].clone();
    v_general = u227[1].clone();
    v_by_dish = u227[2].clone();
    v_dish = self::dish_for(&[v_memory.clone(), v_understood.clone()])?;
    if rt::contains(&v_by_dish, &v_dish)? {
        return Ok(rt::index(&v_by_dish, &v_dish)?);
    }
    if (rt::is_none(&v_dish) && !{ let mut r228 = false;
    'g228: for x229 in rt::iter(&rt::add(&V::list(vec![v_text.clone()]), &rt::slice(&self::recent_texts(&[v_memory.clone()])?, &V::None, &V::Int(2), &V::None)?)?)? {
    let v_one = x229;
    if rt::truthy(&self::_names_food(&[v_one.clone()])?) { r228 = true; break 'g228; }
    }
r228 }) {
        return Ok(V::None);
    }
    v_veg = self::_veg_fix(&[v_text.clone()])?;
    if rt::truthy(&v_veg) {
        return Ok(v_veg.clone());
    }
    if rt::truthy(&rt::b(B::callable, &[v_general.clone()], &[])?) {
        return Ok(rt::call(&v_general.clone(), &[v_memory.clone(), v_understood.clone()], &[])?);
    }
    return Ok(v_general.clone());
}
static SIG__problem: rt::Sig = rt::Sig { name: "_problem", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _any_food(a: &[V]) -> R {
    let _depth = rt::enter()?;
    if rt::is_none(&rt::g(n::G__ANY_FOOD)) {
        rt::gset(n::G__ANY_FOOD, rt::b(B::tuple, &[rt::b(B::sorted, &[rt::bit_or(&rt::bit_or(&rt::b(B::set, &[rt::g(n::G_PLAN_NAMES)], &[])?, &rt::b(B::set, &[rt::g(n::G_FOOD_WORDS)], &[])?)?, &rt::b(B::set, &[rt::g(n::G_DISH_WORDS)], &[])?)?], &[])?], &[])?);
    }
    return Ok(rt::g(n::G__ANY_FOOD));
}
static SIG__any_food: rt::Sig = rt::Sig { name: "_any_food", params: &[], positional: 0, vararg: false, kwarg: false };

/// True when the line asks whether a *food* is done, by name or by pronoun.
///
/// The two regexes above say nothing about food on their own, so a line whose subject is a
/// boiler, the washing, compost, a sourdough starter or a radiator was read as a doneness
/// question and then answered with the food from the conversation: "how do i know if my
/// boiler is ready" was told about the rice. A doneness question either names a food the notes
/// know, or names only a pronoun or a generic word and leaves the food to the conversation.
pub fn _asks_doneness(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_match = V::Undef;
    let mut v_span = V::Undef;
    let mut v_subject = V::Undef;
    v_said = rt::str(&{ let o230 = v_text.clone(); if rt::truthy(&o230) { o230 } else { rt::k(K + 0 /*  */).clone() } });
    v_match = { let o231 = rt::method(&rt::g(n::G_DONE_ASK), "search", &[v_said.clone()], &[])?; if rt::truthy(&o231) { o231 } else { rt::method(&rt::g(n::G_DONE_VERB_ASK), "search", &[v_said.clone()], &[])? } };
    if !rt::truthy(&v_match) {
        return Ok(V::Bool(false));
    }
    v_span = rt::lower(&rt::method(&v_match, "group", &[V::Int(0)], &[])?)?;
    if rt::truthy(&self::_ready_food(&[v_span.clone()])?) {
        return Ok(V::Bool(true));
    }
    if { let mut r232 = false;
    'g232: for x233 in rt::iter(&self::_any_food(&[])?)? {
    let v_name = x233;
    if rt::truthy(&self::_phrase_in(&[v_span.clone(), v_name.clone()])?) { r232 = true; break 'g232; }
    }
r232 } {
        return Ok(V::Bool(true));
    }
    v_subject = V::list({ let mut l234: Vec<V> = Vec::new();
    for x235 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 54 /* [a-z']+ */).clone(), v_span.clone()], &[])?)? {
    let v_word = x235;
    if !(!rt::contains(&rt::g(n::G__ASK_NOISE), &v_word)? && !rt::contains(&rt::g(n::G_DONE_WORD), &v_word)?) { continue; }
    l234.push(v_word.clone());
    }
l234 });
    return Ok(V::Bool({ let mut r236 = true;
    'g236: for x237 in rt::iter(&v_subject)? {
    let v_word = x237;
    if !rt::contains(&rt::g(n::G__GENERIC_SUBJECT), &v_word)? { r236 = false; break 'g236; }
    }
r236 }));
}
static SIG__asks_doneness: rt::Sig = rt::Sig { name: "_asks_doneness", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Which kind of follow-up this line is: 'temp', 'time', 'done', ... or None.
pub fn ask_kind(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_have = V::Undef;
    let mut v_said = V::Undef;
    let mut v_ready = V::Undef;
    let mut v_keeps = V::Undef;
    let mut v_making_a_fault = V::Undef;
    let mut v_best = V::Undef;
    let mut v_best_rank = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_asks = V::Undef;
    let mut v_helpers = V::Undef;
    let mut v_score = V::Undef;
    let mut v_ask = V::Undef;
    let mut v_rank = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::None);
    }
    v_text = { let o239 = rt::get(&v_understood, rt::k(K + 14 /* norm_text */))?; if rt::truthy(&o239) { o239 } else { { let o238 = rt::get(&v_understood, rt::k(K + 10 /* clean */))?; if rt::truthy(&o238) { o238 } else { rt::k(K + 0 /*  */).clone() } } } };
    v_have = crate::knowledge::lookup::tokens(&[v_text.clone()])?;
    if !rt::truthy(&v_have) {
        return Ok(V::None);
    }
    v_said = rt::str(&v_text);
    v_ready = if rt::truthy(&self::_asks_doneness(&[v_said.clone()])?) { V::Int(6) } else { V::Int(0) };
    v_keeps = if rt::truthy(&rt::method(&rt::g(n::G_KEEP_ASK), "search", &[rt::str(&v_text)], &[])?) { V::Int(6) } else { V::Int(0) };
    v_making_a_fault = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_MAKING_A_FAULT), "search", &[rt::str(&v_text)], &[])?));
    let p240_0 = V::None;
    let p240_1 = rt::k(K + 55).clone();
    v_best = p240_0;
    v_best_rank = p240_1;
    'l242: for x241 in rt::iter(&rt::g(n::G_ASK_KINDS))? {
        let w243 = x241;
        let u243 = rt::unpack(&w243, 3)?;
        v_kind = u243[0].clone();
        v_asks = u243[1].clone();
        v_helpers = u243[2].clone();
        v_score = V::Int(0);
        'l245: for x244 in rt::iter(&v_asks)? {
            v_ask = x244;
            if rt::truthy(&self::_phrase_in(&[v_text.clone(), v_ask.clone()])?) {
                let z246 = rt::add(&V::Int(2), &V::int(rt::len(&crate::knowledge::lookup::tokens(&[v_ask.clone()])?)?))?;
                rt::iadd(&mut v_score, &z246)?;
                break 'l245;
            }
        }
        if (rt::eq_str(&v_kind, "done") && rt::truthy(&v_ready)) {
            v_score = rt::b(B::max, &[v_score.clone(), v_ready.clone()], &[])?;
        }
        if (rt::eq_str(&v_kind, "keep") && rt::truthy(&v_keeps)) {
            v_score = rt::b(B::max, &[v_score.clone(), v_keeps.clone()], &[])?;
        }
        if !rt::truthy(&v_score) {
            continue 'l242;
        }
        if { let mut r247 = false;
        'g247: for x248 in rt::iter(&v_have)? {
        let v_word = x248;
        for x249 in rt::iter(&v_helpers)? {
        let v_helper = x249;
        if rt::truthy(&self::_same_word(&[v_word.clone(), v_helper.clone()])?) { r247 = true; break 'g247; }
        }
        }
r247 } {
            let z250 = V::Int(1);
            rt::iadd(&mut v_score, &z250)?;
        }
        if (rt::eq_str(&v_kind, "keep") && rt::truthy(&v_making_a_fault)) {
            continue 'l242;
        }
        v_rank = V::tuple(vec![if rt::contains(&rt::g(n::G_PART), &v_kind)? { V::Int(2) } else { if rt::contains(&rt::g(n::G_PLAIN), &v_kind)? { V::Int(0) } else { V::Int(1) } }, v_score.clone()]);
        if rt::gt(&v_rank, &v_best_rank)? {
            let p251_0 = v_kind.clone();
            let p251_1 = v_rank.clone();
            v_best = p251_0;
            v_best_rank = p251_1;
        }
    }
    return Ok(v_best.clone());
}
static SIG_ask_kind: rt::Sig = rt::Sig { name: "ask_kind", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The first cooking time in a sentence, in minutes, or None.
pub fn _first_minutes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_head = V::Undef;
    let mut v_count = V::Undef;
    if !rt::isa(&v_text, &[B::str]) {
        return Ok(V::None);
    }
    'l253: for x252 in rt::iter(&rt::method(&rt::g(n::G_TIME_IN_ANSWER), "finditer", &[v_text.clone()], &[])?)? {
        v_found = x252;
        v_head = rt::slice(&rt::lower(&rt::slice(&v_text, &V::None, &rt::method(&v_found, "start", &[], &[])?, &V::None)?)?, &V::Int(-30), &V::None, &V::None)?;
        if { let mut r254 = false;
        'g254: for x255 in rt::iter(&rt::g(n::G_KEEPING_LEAD))? {
        let v_word = x255;
        if rt::contains(&v_head, &v_word)? { r254 = true; break 'g254; }
        }
r254 } {
            continue 'l253;
        }
        v_count = rt::b(B::int, &[rt::method(&v_found, "group", &[V::Int(1)], &[])?], &[])?;
        return Ok(if rt::truthy(&rt::method(&rt::lower(&rt::method(&v_found, "group", &[V::Int(2)], &[])?)?, "startswith", &[rt::k(K + 58 /* hour */).clone()], &[])?) { rt::mul(&v_count, &V::Int(60))? } else { v_count.clone() });
    }
    return Ok(V::None);
}
static SIG__first_minutes: rt::Sig = rt::Sig { name: "_first_minutes", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn _last_answer_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_said = V::Undef;
    v_turns = rt::get(&v_memory, rt::k(K + 15 /* turns */))?;
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns) || !rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict])) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_said = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 59 /* bot */))?;
    return Ok(if rt::isa(&v_said, &[B::str]) { v_said.clone() } else { rt::k(K + 0 /*  */).clone() });
}
static SIG__last_answer_said: rt::Sig = rt::Sig { name: "_last_answer_said", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the last answer gave a time for a different version of this dish.
///
/// The dish the follow-up is about is the one the last answer described, so a plan whose time
/// is nowhere near it is a different dish that shares a word ("chicken" for a pan of strips
/// and for a whole roast bird).
pub fn _plan_contradicts_the_last_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_plan = a[1].clone();
    let mut v_told = V::Undef;
    let mut v_ours = V::Undef;
    v_told = self::_first_minutes(&[self::_last_answer_said(&[v_memory.clone()])?])?;
    if (rt::is_none(&v_told) || !rt::truthy(&v_told)) {
        return Ok(V::Bool(false));
    }
    v_ours = self::_first_minutes(&[{ let o256 = rt::get(&v_plan, rt::k(K + 60 /* time */))?; if rt::truthy(&o256) { o256 } else { rt::k(K + 0 /*  */).clone() } }])?;
    if (rt::is_none(&v_ours) || !rt::truthy(&v_ours)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::gt(&rt::b(B::max, &[v_told.clone(), v_ours.clone()], &[])?, &rt::mul(&V::Int(2), &rt::b(B::min, &[v_told.clone(), v_ours.clone()], &[])?)?)?));
}
static SIG__plan_contradicts_the_last_answer: rt::Sig = rt::Sig { name: "_plan_contradicts_the_last_answer", params: &["memory", "plan"], positional: 2, vararg: false, kwarg: false };

/// The parts of a dish a line names, so "the filling" is not "the icing" said twice.
pub fn _parts_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::set({ let mut t257 = rt::Set::default();
    for x258 in rt::iter(&rt::g(n::G_PART_WORDS))? {
    let v_word = x258;
    if !rt::truthy(&self::_phrase_in(&[{ let o259 = v_text.clone(); if rt::truthy(&o259) { o259 } else { rt::k(K + 0 /*  */).clone() } }, v_word.clone()])?) { continue; }
    let y257 = v_word.clone();
    rt::set_put(&mut t257, y257)?;
    }
t257 }));
}
static SIG__parts_in: rt::Sig = rt::Sig { name: "_parts_in", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The person's line that the last answer was answering, as they wrote it.
///
/// The newest turn in memory is the one that produced the last reply, so its user line is the
/// ask the paragraph answered: "and for the filling" must not read the icing question as
/// somebody else's part.
pub fn _answering_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    v_turns = rt::get(&v_memory, rt::k(K + 15 /* turns */))?;
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    'l261: for x260 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_turn = x260;
        if (rt::isa(&v_turn, &[B::dict]) && rt::isa(&rt::get(&v_turn, rt::k(K + 16 /* user */))?, &[B::str])) {
            if rt::truthy(&rt::strip(&rt::index(&v_turn, rt::k(K + 16 /* user */))?)?) {
                return Ok(rt::index(&v_turn, rt::k(K + 16 /* user */))?);
            }
        }
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__answering_line: rt::Sig = rt::Sig { name: "_answering_line", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The answer said for the part this line names, when the last answer already said it.
///
/// "what should i use for icing?" then "and for the filling" is two questions and one
/// paragraph. The guard below stops the paragraph being repeated word for word, which is right
/// for "what temperature?" asked twice and wrong here, so the part is named in front of it.
pub fn _same_answer_but_a_new_part(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_answer = a[2].clone();
    let mut v_text = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_already = V::Undef;
    let mut v_part = V::Undef;
    if !rt::truthy(&v_answer) {
        return Ok(V::None);
    }
    v_text = self::_line_text(&[v_understood.clone()])?;
    v_asked = self::_parts_in(&[v_text.clone()])?;
    if (!rt::truthy(&v_asked) || !{ let mut r262 = false;
    'g262: for x263 in rt::iter(&rt::g(n::G_PART_BACKREF))? {
    let v_phrase = x263;
    if rt::truthy(&self::_phrase_in(&[v_text.clone(), v_phrase.clone()])?) { r262 = true; break 'g262; }
    }
r262 }) {
        return Ok(V::None);
    }
    v_already = self::_parts_in(&[self::_answering_line(&[v_memory.clone()])?])?;
    if rt::truthy(&rt::sub(&v_asked, &v_already)?) {
        v_part = rt::index(&rt::b(B::sorted, &[rt::sub(&v_asked, &v_already)?], &[])?, &V::Int(0))?;
        return Ok(rt::add(&rt::add(&{ let mut s264 = String::new(); s264.push_str("Same for the "); rt::push_str(&mut s264, &v_part); s264.push_str(": "); V::from(s264) }, &rt::lower(&rt::index(&v_answer, &V::Int(0))?)?)?, &rt::slice(&v_answer, &V::Int(1), &V::None, &V::None)?)?);
    }
    if (rt::truthy(&v_asked) && !rt::truthy(&rt::sub(&v_asked, &v_already)?) && !rt::truthy(&v_already)) {
        return Ok(V::None);
    }
    return Ok(V::None);
}
static SIG__same_answer_but_a_new_part: rt::Sig = rt::Sig { name: "_same_answer_but_a_new_part", params: &["memory", "understood", "answer"], positional: 3, vararg: false, kwarg: false };

/// The dish this line names itself, or None when it only leans on the one before.
///
/// A line that names its own dish asks about that dish, whatever the last answer timed: "how
/// long does a sunday roast take" after the carrots is the roast, and the carrot's ten minutes
/// are no reason to turn its plan down.
pub fn _dish_named_in_the_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::None);
    }
    return Ok(self::dish_in(&[{ let o266 = rt::get(&v_understood, rt::k(K + 14 /* norm_text */))?; if rt::truthy(&o266) { o266 } else { { let o265 = rt::get(&v_understood, rt::k(K + 10 /* clean */))?; if rt::truthy(&o265) { o265 } else { rt::k(K + 0 /*  */).clone() } } } }])?);
}
static SIG__dish_named_in_the_line: rt::Sig = rt::Sig { name: "_dish_named_in_the_line", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The answer to a follow-up of this kind about the dish in the conversation, or None.
pub fn reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_kind = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_understood = a[2].clone();
    let mut v_key = V::Undef;
    let mut v_plan = V::Undef;
    let mut v_answer = V::Undef;
    let mut v_part = V::Undef;
    v_key = self::dish_for(&[v_memory.clone(), v_understood.clone()])?;
    v_plan = if rt::truthy(&v_key) { rt::get(&rt::g(n::G_PLANS), &v_key)? } else { V::None };
    if rt::is_none(&v_plan) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__NAMES_A_SAUCE), "search", &[rt::str(&self::_line_text(&[v_understood.clone()])?)], &[])?) {
        return Ok(V::None);
    }
    if (rt::eq_str(&v_kind, "time") && !rt::truthy(&self::_dish_named_in_the_line(&[v_understood.clone()])?) && rt::truthy(&self::_plan_contradicts_the_last_answer(&[v_memory.clone(), v_plan.clone()])?)) {
        return Ok(V::None);
    }
    if (rt::contains(&rt::g(n::G_PART_OF), &v_kind)? && { let mut r267 = false;
    'g267: for x268 in rt::iter(&rt::g(n::G_PART_NOT))? {
    let v_no = x268;
    if rt::truthy(&self::_phrase_in(&[self::_line_text(&[v_understood.clone()])?, v_no.clone()])?) { r267 = true; break 'g267; }
    }
r267 }) {
        return Ok(V::None);
    }
    v_answer = { let o269 = rt::get(&v_plan, &v_kind)?; if rt::truthy(&o269) { o269 } else { V::None } };
    if (rt::eq_str(&v_kind, "ahead") && !rt::truthy(&v_answer)) {
        v_answer = rt::get(&v_plan, rt::k(K + 57 /* keep */))?;
    }
    if (rt::truthy(&v_answer) && rt::eq(&v_answer, &self::_last_answer_said(&[v_memory.clone()])?)) {
        v_part = self::_same_answer_but_a_new_part(&[v_memory.clone(), v_understood.clone(), v_answer.clone()])?;
        if (rt::isa(&v_part, &[B::str]) && rt::truthy(&rt::strip(&v_part)?)) {
            return Ok(v_part.clone());
        }
        return Ok(v_answer.clone());
    }
    return Ok(v_answer.clone());
}
static SIG_reply: rt::Sig = rt::Sig { name: "reply", params: &["kind", "memory", "understood"], positional: 3, vararg: false, kwarg: false };

/// The answer about a part the line names when it names no dish of its own.
///
/// "Can I make the frosting the day before?" and "can I make the ganache ahead?" have no dish
/// in them, so `dish_for` finds nothing and every entry passes on the line. The part itself
/// says which dish: frosting only goes on a cake. Only the ahead-and-keeping questions are
/// answered this way, because a part word says nothing about the oven.
pub fn _part_ahead(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_key = V::Undef;
    let mut v_plan = V::Undef;
    let mut v_answer = V::Undef;
    if !rt::is_none(&self::dish_for(&[v_memory.clone(), v_understood.clone()])?) {
        return Ok(V::None);
    }
    v_text = self::_line_text(&[v_understood.clone()])?;
    v_key = self::implied_dish(&[v_text.clone()])?;
    if rt::is_none(&v_key) {
        return Ok(V::None);
    }
    if !{ let mut r270 = false;
    'g270: for x271 in rt::iter(&rt::g(n::G_IMPLIED_ASKS))? {
    let v_phrase = x271;
    if rt::truthy(&self::_phrase_in(&[v_text.clone(), v_phrase.clone()])?) { r270 = true; break 'g270; }
    }
r270 } {
        return Ok(V::None);
    }
    v_plan = { let o273 = rt::get(&rt::g(n::G_PLANS), &v_key)?; if rt::truthy(&o273) { o273 } else { V::dict(rt::Dict::default()) } };
    v_answer = { let o274 = rt::get(&v_plan, rt::k(K + 62 /* frosting */))?; if rt::truthy(&o274) { o274 } else { rt::get(&v_plan, rt::k(K + 57 /* keep */))? } };
    if (rt::truthy(&v_answer) && rt::eq(&v_answer, &self::_last_answer_said(&[v_memory.clone()])?)) {
        return Ok(V::None);
    }
    return Ok(v_answer.clone());
}
static SIG__part_ahead: rt::Sig = rt::Sig { name: "_part_ahead", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True for "how long does lasagne keep", false for "how long do i keep it in the oven".
pub fn _is_a_keeping_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    v_line = rt::lower(&{ let o275 = v_text.clone(); if rt::truthy(&o275) { o275 } else { rt::k(K + 0 /*  */).clone() } })?;
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__KEEP_ASK), "search", &[v_line.clone()], &[])?) && !{ let mut r278 = false;
    'g278: for x279 in rt::iter(&rt::g(n::G__KEEP_BUT_COOKING))? {
    let v_w = x279;
    if rt::contains(&v_line, &v_w)? { r278 = true; break 'g278; }
    }
r278 })));
}
static SIG__is_a_keeping_line: rt::Sig = rt::Sig { name: "_is_a_keeping_line", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line is about a person rather than about the dish being cooked.
pub fn _about_a_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    v_line = { let o280 = v_text.clone(); if rt::truthy(&o280) { o280 } else { rt::k(K + 0 /*  */).clone() } };
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_PERSON_STATE), "match", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_BODY_TEMPERATURE), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_PERSON_REST), "search", &[v_line.clone()], &[])?))));
}
static SIG__about_a_person: rt::Sig = rt::Sig { name: "_about_a_person", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the conversation is about eating something raw or undercooked.
///
/// "can I still eat it" after "is it ok to eat raw cookie dough" is a question about raw dough,
/// and the dough row answers it: "keeps 3 days in a paper bag" does not.
pub fn _raw_in_flight(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_line = V::Undef;
    'l282: for x281 in rt::iter(&rt::slice(&self::recent_texts(&[v_memory.clone()])?, &V::None, &V::Int(3), &V::None)?)? {
        v_line = x281;
        if { let mut r283 = false;
        'g283: for x284 in rt::iter(&crate::knowledge::lookup::tokens(&[v_line.clone()])?)? {
        let v_word = x284;
        for x285 in rt::iter(&rt::g(n::G_RAW_WORDS))? {
        let v_raw = x285;
        if rt::truthy(&self::_same_word(&[v_word.clone(), v_raw.clone()])?) { r283 = true; break 'g283; }
        }
        }
r283 } {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__raw_in_flight: rt::Sig = rt::Sig { name: "_raw_in_flight", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The answer to whatever kind of follow-up the line is, about the dish so far.
pub fn _follow_up(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_answer = V::Undef;
    let mut v_ready = V::Undef;
    v_line = self::_line_text(&[v_understood.clone()])?;
    if (rt::truthy(&self::_about_a_person(&[v_line.clone()])?) && !(rt::truthy(&self::_dish_named_in_the_line(&[v_understood.clone()])?) || rt::truthy(&self::dish_in(&[v_line.clone()])?))) {
        return Ok(V::None);
    }
    v_kind = self::ask_kind(&[v_understood.clone()])?;
    if (rt::eq_str(&v_kind, "keep") && rt::truthy(&self::_raw_in_flight(&[v_memory.clone()])?)) {
        return Ok(V::None);
    }
    if (!rt::eq_str(&v_kind, "keep") && !rt::truthy(&self::_parts_in(&[self::_line_text(&[v_understood.clone()])?])?) && rt::truthy(&self::_is_a_keeping_line(&[self::_line_text(&[v_understood.clone()])?])?)) {
        v_answer = self::reply(&[rt::k(K + 57 /* keep */).clone(), v_memory.clone(), v_understood.clone()])?;
        if rt::truthy(&v_answer) {
            return Ok(v_answer.clone());
        }
    }
    if rt::eq_str(&v_kind, "fix") {
        return Ok({ let o286 = self::_problem(&[v_memory.clone(), v_understood.clone()])?; if rt::truthy(&o286) { o286 } else { self::_part_ahead(&[v_memory.clone(), v_understood.clone()])? } });
    }
    v_answer = if rt::truthy(&v_kind) { self::reply(&[v_kind.clone(), v_memory.clone(), v_understood.clone()])? } else { V::None };
    if rt::truthy(&v_answer) {
        return Ok(v_answer.clone());
    }
    if rt::eq_str(&v_kind, "done") {
        v_ready = self::_ready_note(&[v_memory.clone(), v_understood.clone()])?;
        if rt::truthy(&v_ready) {
            return Ok(v_ready.clone());
        }
    }
    return Ok(self::_part_ahead(&[v_memory.clone(), v_understood.clone()])?);
}
static SIG__follow_up: rt::Sig = rt::Sig { name: "_follow_up", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The plan's answer for a line that only asks, when no entry claimed the line itself.
///
/// "how long?" after a cake's temperature, "what temperature?" after a roast: the line names
/// nothing, so no entry fits it, and the dish is the one the conversation is already about.
/// The composer offers this before the answer it already gave, because the plan says the whole
/// thing ("20 minutes per 500g plus 20 minutes, so 1 hour 40") where slicing the last answer
/// gives a sentence that may be about resting instead of cooking.
pub fn follow_up(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    if (!rt::isa(&v_memory, &[B::dict]) || !rt::isa(&v_understood, &[B::dict])) {
        return Ok(V::None);
    }
    return Ok(self::_follow_up(&[v_memory.clone(), v_understood.clone()])?);
}
static SIG_follow_up: rt::Sig = rt::Sig { name: "follow_up", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The ways of asking for the oven's heat, as one key.
pub fn _temp_asks(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_asks = V::Undef;
    let mut v_helpers = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_words = V::Undef;
    let mut v_part = V::Undef;
    let mut v_word = V::Undef;
    let p287_0 = V::list(vec![]);
    let p287_1 = V::list(vec![]);
    v_asks = p287_0;
    v_helpers = p287_1;
    'l289: for x288 in rt::iter(&rt::g(n::G_ASK_KINDS))? {
        let w290 = x288;
        let u290 = rt::unpack(&w290, 3)?;
        v_kind = u290[0].clone();
        v_parts = u290[1].clone();
        v_words = u290[2].clone();
        if !rt::eq_str(&v_kind, "temp") {
            continue 'l289;
        }
        'l292: for x291 in rt::iter(&v_parts)? {
            v_part = x291;
            if !rt::contains(&v_asks, &v_part)? {
                let _ = rt::method(&v_asks, "append", &[v_part.clone()], &[])?;
            }
        }
        'l294: for x293 in rt::iter(&v_words)? {
            v_word = x293;
            if !rt::contains(&v_helpers, &v_word)? {
                let _ = rt::method(&v_helpers, "append", &[v_word.clone()], &[])?;
            }
        }
    }
    return Ok(V::tuple(vec![rt::b(B::tuple, &[v_asks.clone()], &[])?, rt::b(B::tuple, &[v_helpers.clone()], &[])?]));
}
static SIG__temp_asks: rt::Sig = rt::Sig { name: "_temp_asks", params: &[], positional: 0, vararg: false, kwarg: false };

/// The plan's figure for the heat, when the card for this dish answers with a recipe.
///
/// The figure is what was asked for and the plan holds it in one sentence. Only the dishes
/// whose card buries it get this row, and only when the line names the dish: a bare "what
/// temperature?" after a cake is a follow-up, and the follow-up row has it.
pub fn _the_heat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    if !rt::eq_str(&self::ask_kind(&[v_understood.clone()])?, "temp") {
        return Ok(V::None);
    }
    if !rt::truthy(&self::_dish_named_in_the_line(&[v_understood.clone()])?) {
        return Ok(V::None);
    }
    return Ok(self::reply(&[rt::k(K + 64 /* temp */).clone(), v_memory.clone(), v_understood.clone()])?);
}
static SIG__the_heat: rt::Sig = rt::Sig { name: "_the_heat", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Every way of asking a follow-up, and the words that come with it, as one key.
pub fn _asks(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_asks = V::Undef;
    let mut v_helpers = V::Undef;
    let mut v__ = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_words = V::Undef;
    let mut v_part = V::Undef;
    let mut v_word = V::Undef;
    let p295_0 = V::list(vec![]);
    let p295_1 = V::list(vec![]);
    v_asks = p295_0;
    v_helpers = p295_1;
    'l297: for x296 in rt::iter(&rt::g(n::G_ASK_KINDS))? {
        let w298 = x296;
        let u298 = rt::unpack(&w298, 3)?;
        v__ = u298[0].clone();
        v_parts = u298[1].clone();
        v_words = u298[2].clone();
        'l300: for x299 in rt::iter(&v_parts)? {
            v_part = x299;
            if !rt::contains(&v_asks, &v_part)? {
                let _ = rt::method(&v_asks, "append", &[v_part.clone()], &[])?;
            }
        }
        'l302: for x301 in rt::iter(&v_words)? {
            v_word = x301;
            if !rt::contains(&v_helpers, &v_word)? {
                let _ = rt::method(&v_helpers, "append", &[v_word.clone()], &[])?;
            }
        }
    }
    return Ok(V::tuple(vec![rt::b(B::tuple, &[v_asks.clone()], &[])?, rt::b(B::tuple, &[v_helpers.clone()], &[])?]));
}
static SIG__asks: rt::Sig = rt::Sig { name: "_asks", params: &[], positional: 0, vararg: false, kwarg: false };

pub fn _asking_for_a_side(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_have = V::Undef;
    v_have = crate::knowledge::lookup::tokens(&[v_text.clone()])?;
    if !rt::truthy(&v_have) {
        return Ok(V::Bool(false));
    }
    if { let mut r303 = false;
    'g303: for x304 in rt::iter(&rt::g(n::G_USE_UP_PHRASES))? {
    let v_phrase = x304;
    if rt::truthy(&self::_phrase_in(&[v_text.clone(), v_phrase.clone()])?) { r303 = true; break 'g303; }
    }
r303 } {
        return Ok(V::Bool(false));
    }
    if { let mut r305 = false;
    'g305: for x306 in rt::iter(&rt::g(n::G_ASK_PHRASES))? {
    let v_phrase = x306;
    if rt::truthy(&self::_phrase_in(&[v_text.clone(), v_phrase.clone()])?) { r305 = true; break 'g305; }
    }
r305 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::contains(&rt::g(n::G_ASK_OPENERS), &rt::index(&v_have, &V::Int(0))?)?));
}
static SIG__asking_for_a_side: rt::Sig = rt::Sig { name: "_asking_for_a_side", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The practical plan for the dish the line says is being cooked, or None.
pub fn _start(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_announced = V::Undef;
    if rt::truthy(&self::ask_kind(&[v_understood.clone()])?) {
        return Ok(V::None);
    }
    v_text = rt::k(K + 0 /*  */).clone();
    if rt::isa(&v_understood, &[B::dict]) {
        v_text = { let o308 = rt::get(&v_understood, rt::k(K + 14 /* norm_text */))?; if rt::truthy(&o308) { o308 } else { { let o307 = rt::get(&v_understood, rt::k(K + 10 /* clean */))?; if rt::truthy(&o307) { o307 } else { rt::k(K + 0 /*  */).clone() } } } };
    }
    v_announced = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_PERSON_START), "search", &[v_text.clone()], &[])?));
    if !(rt::truthy(&v_announced) || rt::truthy(&rt::method(&rt::g(n::G_DELIBERATING_START), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (!rt::truthy(&v_announced) && !{ let mut r309 = false;
    'g309: for x310 in rt::iter(&rt::g(n::G_WHEN_WORDS))? {
    let v_word = x310;
    if rt::contains(&v_text, &v_word)? { r309 = true; break 'g309; }
    }
r309 }) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_their_diet_refuses(&[v_memory.clone(), v_understood.clone(), v_text.clone()])?) {
        return Ok(V::None);
    }
    return Ok(self::_start_sentence(&[v_memory.clone(), v_understood.clone()])?);
}
static SIG__start: rt::Sig = rt::Sig { name: "_start", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when a diet the conversation holds bans what this line names.
///
/// "i fancy a steak" a turn after "im vegetarian" is the diet's question, and main answered it
/// with the swap ("No: a steak is meat... chickpeas, lentils or tofu fill the same gap"). Saying
/// the plan's time and heat for a dish somebody has just ruled out is the one answer worse than
/// no answer, so the plan stands down and the diet row answers.
pub fn _their_diet_refuses(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = a[2].clone();
    let mut v_banned = V::Undef;
    let _ = rt::import_from(crate::knowledge::cooking::ID, "_bans_for")?;
    let _ = rt::import_from(crate::knowledge::cooking::ID, "_bans_it")?;
    let _ = rt::import_from(crate::knowledge::cooking::ID, "_bans_said")?;
    let _ = rt::import_from(crate::knowledge::cooking::ID, "_foods_named")?;
    v_banned = crate::knowledge::cooking::_bans_for(&[v_understood.clone(), v_memory.clone()])?;
    if !rt::truthy(&crate::knowledge::cooking::_bans_said(&[v_banned.clone()])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r311 = false;
    'g311: for x312 in rt::iter(&crate::knowledge::cooking::_foods_named(&[v_text.clone()])?)? {
    let v_food = x312;
    if rt::truthy(&crate::knowledge::cooking::_bans_it(&[v_food.clone(), v_banned.clone()])?) { r311 = true; break 'g311; }
    }
r311 }));
}
static SIG__their_diet_refuses: rt::Sig = rt::Sig { name: "_their_diet_refuses", params: &["memory", "understood", "text"], positional: 3, vararg: false, kwarg: false };

/// The plan's own first sentence for the dish in the line: name, time, heat.
pub fn _start_sentence(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_key = V::Undef;
    let mut v_plan = V::Undef;
    let mut v_label = V::Undef;
    let mut v_low = V::Undef;
    let mut v_text = V::Undef;
    let mut v_said = V::Undef;
    let mut v_time = V::Undef;
    let mut v_temp = V::Undef;
    let mut v_parts = V::Undef;
    v_key = self::dish_for(&[v_memory.clone(), v_understood.clone()])?;
    v_plan = if rt::truthy(&v_key) { rt::get(&rt::g(n::G_PLANS), &v_key)? } else { V::None };
    if rt::is_none(&v_plan) {
        return Ok(V::None);
    }
    v_label = { let o313 = rt::get(&v_plan, rt::k(K + 65 /* label */))?; if rt::truthy(&o313) { o313 } else { rt::index(&rt::index(&rt::index(&v_plan, rt::k(K + 11 /* names */))?, &V::Int(0))?, &V::Int(0))? } };
    v_low = rt::lower(&v_label)?;
    v_text = rt::lower(&rt::str(&{ let o317 = rt::get(&{ let o319 = v_understood.clone(); if rt::truthy(&o319) { o319 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 14 /* norm_text */))?; if rt::truthy(&o317) { o317 } else { { let o314 = rt::get(&{ let o316 = v_understood.clone(); if rt::truthy(&o316) { o316 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 10 /* clean */))?; if rt::truthy(&o314) { o314 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    v_said = 'n320: {     for x321 in rt::iter(&rt::index(&v_plan, rt::k(K + 11 /* names */))?)? {
    let v_group = x321;
    for x322 in rt::iter(&v_group)? {
    let v_name = x322;
    if !(!rt::contains(rt::k(K + 66), &rt::index(&rt::split(&v_name)?, &V::Int(0))?)? && rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 67 /* (?<![a-z0-9]) */), &rt::b(B::re_escape, &[v_name.clone()], &[])?)?, rt::k(K + 68 /* (?![a-z0-9]) */))?, v_text.clone()], &[])?)) { continue; }
    break 'n320 v_name.clone();
    }
    }
V::None };
    if (rt::truthy(&v_said) && !rt::contains(&v_low, &v_said)? && !rt::contains(&v_said, &v_low)? && !rt::eq(&rt::slice(&v_said, &V::None, &V::Int(6), &V::None)?, &rt::slice(&v_low, &V::None, &V::Int(6), &V::None)?)) {
        v_label = v_said.clone();
    }
    v_label = rt::add(&rt::method(&rt::index(&v_label, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_label, &V::Int(1), &V::None, &V::None)?)?;
    let p323_0 = rt::get(&v_plan, rt::k(K + 60 /* time */))?;
    let p323_1 = rt::get(&v_plan, rt::k(K + 64 /* temp */))?;
    v_time = p323_0;
    v_temp = p323_1;
    if (rt::truthy(&v_time) && rt::truthy(&v_temp) && rt::contains(&v_time, &rt::strip(&rt::index(&rt::method(&v_temp, "split", &[rt::k(K + 69 /* C */).clone()], &[])?, &V::Int(0))?)?)?) {
        v_temp = V::None;
    }
    v_parts = V::list(vec![v_time.clone(), v_temp.clone()]);
    return Ok(rt::add(&{ let mut s324 = String::new(); rt::push_str(&mut s324, &v_label); s324.push_str(": "); V::from(s324) }, &rt::join(rt::k(K + 6 /*   */), { let mut l325: Vec<V> = Vec::new();
    for x326 in rt::iter(&v_parts)? {
    let v_part = x326;
    if !rt::truthy(&v_part) { continue; }
    l325.push(v_part.clone());
    }
l325 })?)?);
}
static SIG__start_sentence: rt::Sig = rt::Sig { name: "_start_sentence", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the ask names a subject of its own that is not the dish being announced.
///
/// "im doing a roast, how long do leeks take to cook" tells us the roast and asks about the
/// leeks: the leek entry has that time, and the plan's figure is for the joint. The same line
/// about the potatoes or about basmati rice is the same shape. The ask starts at its how/what
/// word, and the words after it that are neither grammar nor action are what it is about; if
/// one of those is not the dish's own name, the question belongs to that thing's entry.
pub fn _asks_about_another_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_key = a[1].clone();
    let mut v_plan = V::Undef;
    let mut v_own = V::Undef;
    let mut v_group = V::Undef;
    let mut v_name = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_word = V::Undef;
    v_plan = { let o328 = rt::get(&rt::g(n::G_PLANS), &v_key)?; if rt::truthy(&o328) { o328 } else { V::dict(rt::Dict::default()) } };
    v_own = rt::b(B::set, &[], &[])?;
    'l331: for x329 in rt::iter(&{ let o330 = rt::get(&v_plan, rt::k(K + 11 /* names */))?; if rt::truthy(&o330) { o330 } else { rt::k(K + 12).clone() } })? {
        v_group = x329;
        'l333: for x332 in rt::iter(&if rt::isa(&v_group, &[B::list, B::tuple]) { v_group.clone() } else { V::tuple(vec![v_group.clone()]) })? {
            v_name = x332;
            let _ = rt::method(&v_own, "update", &[crate::knowledge::lookup::tokens(&[rt::str(&v_name)])?], &[])?;
        }
    }
    v_parts = rt::b(B::re_split, &[rt::k(K + 70 /* \\bhow\\b|\\bwhat temperature\\b|\\bwhat temp\\b|\\bis it done\\b */).clone(), rt::lower(&rt::str(&v_text))?], &[])?;
    if rt::lt(&V::int(rt::len(&v_parts)?), &V::Int(2))? {
        return Ok(V::Bool(false));
    }
    'l335: for x334 in rt::iter(&crate::knowledge::lookup::tokens(&[rt::index(&v_parts, &V::Int(-1))?])?)? {
        v_word = x334;
        if (rt::contains(&rt::g(n::G_ASK_FILLER), &v_word)? || rt::contains(&v_own, &v_word)? || { let mut r336 = false;
        'g336: for x337 in rt::iter(&v_word)? {
        let v_char = x337;
        if rt::truthy(&rt::method(&v_char, "isdigit", &[], &[])?) { r336 = true; break 'g336; }
        }
r336 }) {
            continue 'l335;
        }
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG__asks_about_another_thing: rt::Sig = rt::Sig { name: "_asks_about_another_thing", params: &["text", "key"], positional: 2, vararg: false, kwarg: false };

/// The plan's answer for a line that announces a dish and asks about cooking it at once.
///
/// "I'm making a big lasagne tonight, how long in the oven" tells us the dish and asks the
/// time, and `_start` declines it because it asks something, so the line reaches whichever
/// entry fits the words: the pasta-bake method said 20 to 25 minutes at 200C for a lasagne
/// that the plan gives 35 to 40 at 180C. A bare announcement is `_start`'s own, and it stays
/// there: an entry that knows the occasion ("a cake for my daughter's birthday" wants the
/// two-layer sponge made the day before) says more than the plan's figures do. The dish has to
/// be named in this line, because the plan answers for the dish being cooked now.
pub fn announced_part(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_kind = V::Undef;
    let mut v_words = V::Undef;
    let mut v_text = V::Undef;
    let mut v_key = V::Undef;
    let mut v_answer = V::Undef;
    if (!rt::isa(&v_memory, &[B::dict]) || !rt::isa(&v_understood, &[B::dict])) {
        return Ok(V::None);
    }
    v_kind = self::ask_kind(&[v_understood.clone()])?;
    if !rt::contains(&rt::g(n::G_STARTED_PARTS), &v_kind)? {
        return Ok(V::None);
    }
    v_words = V::list({ let mut l338: Vec<V> = Vec::new();
    for x339 in rt::iter(&{ let o340 = rt::get(&v_understood, rt::k(K + 18 /* words */))?; if rt::truthy(&o340) { o340 } else { rt::k(K + 12).clone() } })? {
    let v_word = x339;
    l338.push(rt::lower(&rt::str(&v_word))?);
    }
l338 });
    if { let mut r341 = false;
    'g341: for x342 in rt::iter(&v_words)? {
    let v_word = x342;
    if rt::contains(&rt::g(n::G_STAGE_PARTS), &v_word)? { r341 = true; break 'g341; }
    }
r341 } {
        return Ok(V::None);
    }
    v_text = { let o344 = rt::get(&v_understood, rt::k(K + 14 /* norm_text */))?; if rt::truthy(&o344) { o344 } else { { let o343 = rt::get(&v_understood, rt::k(K + 10 /* clean */))?; if rt::truthy(&o343) { o343 } else { rt::k(K + 0 /*  */).clone() } } } };
    if !rt::truthy(&rt::method(&rt::g(n::G_PERSON_START), "search", &[v_text.clone()], &[])?) {
        return Ok(V::None);
    }
    v_key = self::dish_in(&[v_text.clone()])?;
    if !rt::truthy(&v_key) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_asks_about_another_thing(&[v_text.clone(), v_key.clone()])?) {
        return Ok(V::None);
    }
    if rt::contains(rt::k(K + 71), &v_kind)? {
        v_answer = self::_start_sentence(&[v_memory.clone(), v_understood.clone()])?;
    } else {
        v_answer = self::reply(&[v_kind.clone(), v_memory.clone(), v_understood.clone()])?;
    }
    return Ok(if (rt::isa(&v_answer, &[B::str]) && rt::truthy(&rt::strip(&v_answer)?)) { v_answer.clone() } else { V::None });
}
static SIG_announced_part: rt::Sig = rt::Sig { name: "announced_part", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line asks what to put beside something, however the verb is dressed.
pub fn _asking_to_pair(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_GOES_WITH_SHAPE), "search", &[v_text.clone()], &[])?)));
}
static SIG__asking_to_pair: rt::Sig = rt::Sig { name: "_asking_to_pair", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line says one of these words, as a word rather than a run of letters.
pub fn _names_any(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = a[1].clone();
    return Ok(V::Bool({ let mut r345 = false;
    'g345: for x346 in rt::iter(&v_words)? {
    let v_word = x346;
    if rt::truthy(&self::_phrase_in(&[v_text.clone(), v_word.clone()])?) { r345 = true; break 'g345; }
    }
r345 }));
}
static SIG__names_any: rt::Sig = rt::Sig { name: "_names_any", params: &["text", "words"], positional: 2, vararg: false, kwarg: false };

/// True when the line asks the pairing way and names a food it can be paired with.
pub fn asks_for_a_side_of_a_food(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok({ let o347 = self::_asking_to_pair(&[v_text.clone()])?; if !rt::truthy(&o347) { o347 } else { self::_names_any(&[v_text.clone(), rt::g(n::G_PAIRING_FOODS)])? } });
}
static SIG_asks_for_a_side_of_a_food: rt::Sig = rt::Sig { name: "asks_for_a_side_of_a_food", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The pairing rule for a food we have no dish for: fat wants acid, starch wants something
/// wet, and anything else wants one of each.
pub fn general_sides(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    if rt::truthy(&self::_names_any(&[v_text.clone(), rt::g(n::G_RICH_FOODS)])?) {
        return Ok(rt::g(n::G_PAIRING_RICH));
    }
    if rt::truthy(&self::_names_any(&[v_text.clone(), rt::g(n::G_PLAIN_FOODS)])?) {
        return Ok(rt::g(n::G_PAIRING_PLAIN));
    }
    return Ok(rt::g(n::G_PAIRING_LEAN));
}
static SIG_general_sides: rt::Sig = rt::Sig { name: "general_sides", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line is choosing between two things by their colour, and names neither.
pub fn a_colour_choice(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    v_text = rt::str(&{ let o348 = v_text.clone(); if rt::truthy(&o348) { o348 } else { rt::k(K + 0 /*  */).clone() } });
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_COLOUR_CHOICE), "search", &[v_text.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__CHOICE_FRAME), "search", &[v_text.clone()], &[])?))));
}
static SIG_a_colour_choice: rt::Sig = rt::Sig { name: "a_colour_choice", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn _sides(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_key = V::Undef;
    let mut v_plan = V::Undef;
    v_text = rt::k(K + 0 /*  */).clone();
    if rt::isa(&v_understood, &[B::dict]) {
        v_text = { let o350 = rt::get(&v_understood, rt::k(K + 14 /* norm_text */))?; if rt::truthy(&o350) { o350 } else { { let o349 = rt::get(&v_understood, rt::k(K + 10 /* clean */))?; if rt::truthy(&o349) { o349 } else { rt::k(K + 0 /*  */).clone() } } } };
    }
    if rt::truthy(&self::a_colour_choice(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::_asking_for_a_side(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    if { let mut r351 = false;
    'g351: for x352 in rt::iter(&rt::g(n::G_SIDE_METHOD))? {
    let v_phrase = x352;
    if rt::contains(&v_text, &v_phrase)? { r351 = true; break 'g351; }
    }
r351 } {
        return Ok(V::None);
    }
    v_key = self::side_in(&[v_text.clone()])?;
    v_plan = rt::get(&rt::g(n::G_PLANS), &{ let o353 = self::dish_for(&[v_memory.clone(), v_understood.clone()])?; if rt::truthy(&o353) { o353 } else { rt::k(K + 0 /*  */).clone() } })?;
    if (rt::truthy(&v_key) && rt::is_none(&v_plan) && rt::truthy(&self::_asking_to_pair(&[v_text.clone()])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&v_key) {
        return Ok(rt::get(&rt::g(n::G_SIDES), &v_key)?);
    }
    if rt::truthy(&v_plan) {
        return Ok(rt::get(&v_plan, rt::k(K + 72 /* sides */))?);
    }
    if rt::truthy(&self::asks_for_a_side_of_a_food(&[v_text.clone()])?) {
        return Ok(self::general_sides(&[v_text.clone()])?);
    }
    return Ok(V::None);
}
static SIG__sides: rt::Sig = rt::Sig { name: "_sides", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A meat to put in place of the one somebody will not eat.
pub fn _another_meat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_food = a[0].clone();
    let mut v_name = V::Undef;
    v_name = rt::lower(&rt::str(&{ let o354 = v_food.clone(); if rt::truthy(&o354) { o354 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if { let mut r355 = false;
    'g355: for x356 in rt::iter(&rt::g(n::G__BIRDS))? {
    let v_bird = x356;
    if rt::truthy(&self::_same_word(&[v_name.clone(), v_bird.clone()])?) { r355 = true; break 'g355; }
    }
r355 } {
        return Ok(rt::k(K + 73 /* beef or pork */).clone());
    }
    if { let mut r357 = false;
    'g357: for x358 in rt::iter(&rt::g(n::G__RED_MEAT))? {
    let v_red = x358;
    if rt::truthy(&self::_same_word(&[v_name.clone(), v_red.clone()])?) { r357 = true; break 'g357; }
    }
r357 } {
        return Ok(rt::k(K + 74 /* chicken thighs */).clone());
    }
    return Ok(rt::k(K + 75 /* chicken thighs or beef */).clone());
}
static SIG__another_meat: rt::Sig = rt::Sig { name: "_another_meat", params: &["food"], positional: 1, vararg: false, kwarg: false };

/// True when the line names a food of its own, so the question is about that food.
///
/// "mince and no tomatoes" and "my son wont eat onions what can i cook" name the food they are
/// about, so what to do instead of the one thing they leave out is their answer. "something
/// quick and cheap for dinner, no cheese" names no food at all, and that is a dinner to pick.
/// The kitchen's own reading of the line is used, not a word list here.
pub fn _foods_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    let _ = rt::import_from(crate::knowledge::ID, "cooking")?;
    let r359: Result<(), rt::Exc> = 't359: {
        if rt::truthy(&rt::tr!('t359, crate::knowledge::cooking::ingredients(&[v_understood.clone()]))) {
            return Ok(V::Bool(true));
        }
        Ok(())
    };
    if let Err(e359) = r359 {
        {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__foods_named: rt::Sig = rt::Sig { name: "_foods_named", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line says what the kitchen has, not only what it is missing.
pub fn _states_what_they_have(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_HAVE_WORDS), "search", &[{ let o360 = v_text.clone(); if rt::truthy(&o360) { o360 } else { rt::k(K + 0 /*  */).clone() } }], &[])?)));
}
static SIG__states_what_they_have: rt::Sig = rt::Sig { name: "_states_what_they_have", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when a dish is named in this line or has been named a turn or two ago.
pub fn _dish_in_flight(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_food = a[2].clone();
    let mut v_said = V::Undef;
    let mut v_text = V::Undef;
    let mut v_foods = V::Undef;
    let mut v_word = V::Undef;
    let mut v_line = V::Undef;
    let _ = rt::import_from(crate::knowledge::ID, "cooking")?;
    v_said = self::_recent_answers(&[v_memory.clone()])?;
    if { let mut r361 = false;
    'g361: for x362 in rt::iter(&crate::knowledge::lookup::tokens(&[v_said.clone()])?)? {
    let v_word = x362;
    if (rt::contains(&rt::g(n::G_DISH_WORDS), &v_word)? || rt::contains(&rt::g(n::G_BAKE_WORDS), &v_word)?) { r361 = true; break 'g361; }
    }
r361 } {
        return Ok(V::Bool(true));
    }
    v_text = { let o364 = rt::get(&v_understood, rt::k(K + 14 /* norm_text */))?; if rt::truthy(&o364) { o364 } else { { let o363 = rt::get(&v_understood, rt::k(K + 10 /* clean */))?; if rt::truthy(&o363) { o363 } else { rt::k(K + 0 /*  */).clone() } } } };
    v_foods = rt::add(&rt::add(&rt::g(n::G_DISH_WORDS), &rt::g(n::G_BAKE_WORDS))?, &rt::b(B::tuple, &[rt::b(B::getattr_, &[V::Module(crate::knowledge::cooking::ID), rt::k(K + 76 /* _FOOD */).clone(), rt::k(K + 12).clone()], &[])?], &[])?)?;
    'l366: for x365 in rt::iter(&crate::knowledge::lookup::tokens(&[v_text.clone()])?)? {
        v_word = x365;
        if rt::contains(&rt::g(n::G_MEAL_WORDS), &v_word)? {
            continue 'l366;
        }
        if (rt::contains(&v_foods, &v_word)? && !{ let mut r367 = false;
        'g367: for x368 in rt::iter(&rt::g(n::G_DISLIKED))? {
        let v_name = x368;
        if rt::truthy(&self::_same_word(&[v_word.clone(), v_name.clone()])?) { r367 = true; break 'g367; }
        }
r367 }) {
            return Ok(V::Bool(true));
        }
    }
    'l370: for x369 in rt::iter(&rt::slice(&self::recent_texts(&[v_memory.clone()])?, &V::Int(1), &V::Int(4), &V::None)?)? {
        v_line = x369;
        if { let mut r371 = false;
        'g371: for x372 in rt::iter(&crate::knowledge::lookup::tokens(&[v_line.clone()])?)? {
        let v_word = x372;
        if rt::contains(&rt::g(n::G_DISH_WORDS), &v_word)? { r371 = true; break 'g371; }
        }
r371 } {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__dish_in_flight: rt::Sig = rt::Sig { name: "_dish_in_flight", params: &["memory", "understood", "food"], positional: 3, vararg: false, kwarg: false };

/// True when the line is a person refusing a food, not a bare "no" on a dinner.
pub fn _said_dislike(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_lowered = V::Undef;
    v_lowered = rt::method(&rt::lower(&rt::str(&{ let o373 = v_text.clone(); if rt::truthy(&o373) { o373 } else { rt::k(K + 0 /*  */).clone() } }))?, "replace", &[rt::k(K + 7 /* ’ */).clone(), rt::k(K + 8 /* ' */).clone()], &[])?;
    return Ok(V::Bool({ let mut r374 = false;
    'g374: for x375 in rt::iter(&rt::g(n::G_SAID_DISLIKE))? {
    let v_shape = x375;
    if rt::truthy(&self::_phrase_in(&[v_lowered.clone(), v_shape.clone()])?) { r374 = true; break 'g374; }
    }
r374 }));
}
static SIG__said_dislike: rt::Sig = rt::Sig { name: "_said_dislike", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn _asks_for_a_dinner(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_lowered = V::Undef;
    v_lowered = rt::method(&rt::lower(&rt::str(&{ let o376 = v_text.clone(); if rt::truthy(&o376) { o376 } else { rt::k(K + 0 /*  */).clone() } }))?, "replace", &[rt::k(K + 7 /* ’ */).clone(), rt::k(K + 8 /* ' */).clone()], &[])?;
    return Ok(V::Bool({ let mut r377 = false;
    'g377: for x378 in rt::iter(&rt::g(n::G_DINNER_ASK))? {
    let v_shape = x378;
    if rt::truthy(&self::_phrase_in(&[v_lowered.clone(), v_shape.clone()])?) { r377 = true; break 'g377; }
    }
r377 }));
}
static SIG__asks_for_a_dinner: rt::Sig = rt::Sig { name: "_asks_for_a_dinner", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn _somebody_else_refuses(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_lowered = V::Undef;
    v_lowered = rt::method(&rt::lower(&rt::str(&{ let o379 = v_text.clone(); if rt::truthy(&o379) { o379 } else { rt::k(K + 0 /*  */).clone() } }))?, "replace", &[rt::k(K + 7 /* ’ */).clone(), rt::k(K + 8 /* ' */).clone()], &[])?;
    if !{ let mut r380 = false;
    'g380: for x381 in rt::iter(&rt::g(n::G_SAID_DISLIKE_OTHER))? {
    let v_shape = x381;
    if rt::truthy(&self::_phrase_in(&[v_lowered.clone(), v_shape.clone()])?) { r380 = true; break 'g380; }
    }
r380 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r382 = false;
    'g382: for x383 in rt::iter(&rt::g(n::G_OTHER_PEOPLE))? {
    let v_person = x383;
    if rt::truthy(&self::_phrase_in(&[v_lowered.clone(), rt::strip(&v_person)?])?) { r382 = true; break 'g382; }
    }
r382 }));
}
static SIG__somebody_else_refuses: rt::Sig = rt::Sig { name: "_somebody_else_refuses", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn _two_tastes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_part = V::Undef;
    'l386: for x384 in rt::iter(&rt::method(&rt::method(&rt::lower(&rt::str(&{ let o385 = v_text.clone(); if rt::truthy(&o385) { o385 } else { rt::k(K + 0 /*  */).clone() } }))?, "replace", &[rt::k(K + 7 /* ’ */).clone(), rt::k(K + 8 /* ' */).clone()], &[])?, "split", &[rt::k(K + 77 /* | */).clone()], &[])?)? {
        v_part = x384;
        if { let mut r387 = false;
        'g387: for x388 in rt::iter(&rt::g(n::G_DISLIKE_SHAPES))? {
        let v_shape = x388;
        if rt::truthy(&self::_phrase_in(&[v_part.clone(), v_shape.clone()])?) { r387 = true; break 'g387; }
        }
r387 } {
            continue 'l386;
        }
        if { let mut r389 = false;
        'g389: for x390 in rt::iter(&rt::g(n::G_LIKING))? {
        let v_shape = x390;
        if rt::truthy(&self::_phrase_in(&[v_part.clone(), v_shape.clone()])?) { r389 = true; break 'g389; }
        }
r389 } {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__two_tastes: rt::Sig = rt::Sig { name: "_two_tastes", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the word the line rules out is a family of foods, not one food.
pub fn _a_diet_family(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_food = a[0].clone();
    return Ok(V::Bool({ let mut r391 = false;
    'g391: for x392 in rt::iter(&rt::g(n::G_DIET_FAMILIES))? {
    let v_family = x392;
    if rt::truthy(&self::_same_word(&[v_food.clone(), v_family.clone()])?) { r391 = true; break 'g391; }
    }
r391 }));
}
static SIG__a_diet_family: rt::Sig = rt::Sig { name: "_a_diet_family", params: &["food"], positional: 1, vararg: false, kwarg: false };

/// The ingredient the line is ruling out, as it is written, or None.
///
/// The dislike has to sit beside the food: "whats a quick meal with mince and no fancy stuff"
/// names mince and a "no", and it is a request for a quick mince dinner, not a reason to cook
/// without meat.
pub fn _disliked_food(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_have = a[0].clone();
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_before = V::Undef;
    let mut v_after = V::Undef;
    'l394: for x393 in rt::iter(&rt::b(B::enumerate, &[v_have.clone()], &[])?)? {
        let w395 = x393;
        let u395 = rt::unpack(&w395, 2)?;
        v_index = u395[0].clone();
        v_word = u395[1].clone();
        if !{ let mut r396 = false;
        'g396: for x397 in rt::iter(&rt::g(n::G_DISLIKED))? {
        let v_name = x397;
        if rt::truthy(&self::_same_word(&[v_word.clone(), v_name.clone()])?) { r396 = true; break 'g396; }
        }
r396 } {
            continue 'l394;
        }
        v_before = rt::method(rt::k(K + 6 /*   */), "join", &[rt::slice(&v_have, &rt::b(B::max, &[V::Int(0), rt::sub(&v_index, &V::Int(4))?], &[])?, &v_index, &V::None)?], &[])?;
        if !{ let mut r398 = false;
        'g398: for x399 in rt::iter(&rt::g(n::G_DISLIKE_SHAPES))? {
        let v_shape = x399;
        if rt::truthy(&self::_phrase_in(&[v_before.clone(), v_shape.clone()])?) { r398 = true; break 'g398; }
        }
r398 } {
            continue 'l394;
        }
        if (!{ let mut r400 = false;
        'g400: for x401 in rt::iter(&rt::g(n::G_EATING_REFUSALS))? {
        let v_shape = x401;
        if rt::truthy(&self::_phrase_in(&[v_before.clone(), v_shape.clone()])?) { r400 = true; break 'g400; }
        }
r400 } && { let mut r402 = false;
        'g402: for x403 in rt::iter(&rt::slice(&v_have, &rt::b(B::max, &[V::Int(0), rt::sub(&v_index, &V::Int(3))?], &[])?, &v_index, &V::None)?)? {
        let v_w = x403;
        for x404 in rt::iter(&rt::g(n::G_WASTE_WORDS))? {
        let v_waste = x404;
        if rt::truthy(&self::_same_word(&[v_w.clone(), v_waste.clone()])?) { r402 = true; break 'g402; }
        }
        }
r402 }) {
            continue 'l394;
        }
        if (rt::truthy(&self::_same_word(&[v_word.clone(), rt::k(K + 78 /* peppers */).clone()])?) && { let mut r405 = false;
        'g405: for x406 in rt::iter(&rt::slice(&v_have, &rt::b(B::max, &[V::Int(0), rt::sub(&v_index, &V::Int(2))?], &[])?, &v_index, &V::None)?)? {
        let v_w = x406;
        for x407 in rt::iter(rt::k(K + 79))? {
        let v_kind = x407;
        if rt::truthy(&self::_same_word(&[v_w.clone(), v_kind.clone()])?) { r405 = true; break 'g405; }
        }
        }
r405 }) {
            continue 'l394;
        }
        v_after = rt::slice(&v_have, &rt::add(&v_index, &V::Int(1))?, &rt::add(&v_index, &V::Int(2))?, &V::None)?;
        if (rt::truthy(&v_after) && !{ let mut r408 = false;
        'g408: for x409 in rt::iter(&rt::g(n::G_FOOD_TAIL_OK))? {
        let v_word = x409;
        if rt::truthy(&self::_same_word(&[rt::index(&v_after, &V::Int(0))?, v_word.clone()])?) { r408 = true; break 'g408; }
        }
r408 }) {
            continue 'l394;
        }
        return Ok(v_word.clone());
    }
    return Ok(V::None);
}
static SIG__disliked_food: rt::Sig = rt::Sig { name: "_disliked_food", params: &["have"], positional: 1, vararg: false, kwarg: false };

/// True when the person in the line is not the one speaking.
pub fn _someone_elses_dislike(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_have = a[0].clone();
    let mut v_text = a[1].clone();
    if { let mut r410 = false;
    'g410: for x411 in rt::iter(&rt::g(n::G_OWN_DISLIKE))? {
    let v_shape = x411;
    if rt::truthy(&self::_phrase_in(&[v_text.clone(), v_shape.clone()])?) { r410 = true; break 'g410; }
    }
r410 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r412 = false;
    'g412: for x413 in rt::iter(&v_have)? {
    let v_word = x413;
    if rt::contains(&rt::g(n::G_OTHER_PEOPLE), &v_word)? { r412 = true; break 'g412; }
    }
r412 }));
}
static SIG__someone_elses_dislike: rt::Sig = rt::Sig { name: "_someone_elses_dislike", params: &["have", "text"], positional: 2, vararg: false, kwarg: false };

/// The kitchen's swap answer for a shortage, or None when the line is a dislike.
///
/// "no butter left for the cake" is not a dislike of butter: it is the question "what do I use
/// instead". The kitchen table already has that answer, and the swap rows read a bare "no" as
/// the ask (see _SWAP_ASK), so the reply is theirs. Passed on as this entry's reply because an
/// entry that matches and then declines is the one the turn is decided on, and the swap row
/// would never get the line.
pub fn _a_shortage_the_swap_table_answers(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_have = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_understood = a[3].clone();
    let mut v_row = V::Undef;
    let mut v_said = V::Undef;
    if { let mut r414 = false;
    'g414: for x415 in rt::iter(&rt::g(n::G_DISLIKE_VERBS))? {
    let v_verb = x415;
    if rt::truthy(&self::_phrase_in(&[v_text.clone(), v_verb.clone()])?) { r414 = true; break 'g414; }
    }
r414 } {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_CUPBOARD), "search", &[v_text.clone()], &[])?) {
        return Ok(V::None);
    }
    if !{ let mut r416 = false;
    'g416: for x417 in rt::iter(&rt::g(n::G_SHORTAGE_MARKERS))? {
    let v_marker = x417;
    if rt::truthy(&self::_phrase_in(&[v_text.clone(), v_marker.clone()])?) { r416 = true; break 'g416; }
    }
r416 } {
        return Ok(V::None);
    }
    let _ = rt::import_from(crate::knowledge::ID, "cooking")?;
    'l419: for x418 in rt::iter(&rt::g(crate::knowledge::cooking::n::G_ENTRIES))? {
        v_row = x418;
        if !rt::truthy(&rt::method(&rt::str(&rt::getattr(&v_row, "id")?), "startswith", &[rt::k(K + 80 /* swap- */).clone()], &[])?) {
            continue 'l419;
        }
        if !{ let mut r420 = false;
        'g420: for x421 in rt::iter(&v_have)? {
        let v_word = x421;
        for x422 in rt::iter(&rt::index(&rt::getattr(&v_row, "key")?, &V::Int(0))?)? {
        let v_name = x422;
        if rt::truthy(&self::_same_word(&[v_word.clone(), v_name.clone()])?) { r420 = true; break 'g420; }
        }
        }
r420 } {
            continue 'l419;
        }
        v_said = if rt::truthy(&rt::b(B::callable, &[rt::getattr(&v_row, "reply")?], &[])?) { rt::method(&v_row, "reply", &[v_memory.clone(), v_understood.clone()], &[])? } else { rt::getattr(&v_row, "reply")? };
        if (rt::isa(&v_said, &[B::str]) && rt::truthy(&rt::strip(&v_said)?)) {
            return Ok(v_said.clone());
        }
    }
    return Ok(V::None);
}
static SIG__a_shortage_the_swap_table_answers: rt::Sig = rt::Sig { name: "_a_shortage_the_swap_table_answers", params: &["text", "have", "memory", "understood"], positional: 4, vararg: false, kwarg: false };

/// True when the line is a child's refusal to eat and nothing is asked to be cooked for it.
pub fn _a_child_who_will_not_eat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_have = a[1].clone();
    if !{ let mut r423 = false;
    'g423: for x424 in rt::iter(&rt::g(n::G_A_CHILD))? {
    let v_word = x424;
    if rt::truthy(&self::_phrase_in(&[v_text.clone(), v_word.clone()])?) { r423 = true; break 'g423; }
    }
r423 } {
        return Ok(V::Bool(false));
    }
    if !{ let mut r425 = false;
    'g425: for x426 in rt::iter(&rt::g(n::G_EATING_REFUSAL))? {
    let v_phrase = x426;
    if rt::truthy(&self::_phrase_in(&[v_text.clone(), v_phrase.clone()])?) { r425 = true; break 'g425; }
    }
r425 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!{ let mut r427 = false;
    'g427: for x428 in rt::iter(&v_have)? {
    let v_word = x428;
    if rt::contains(&rt::g(n::G_COOK_ASK_WORDS), &v_word)? { r427 = true; break 'g427; }
    }
r427 }));
}
static SIG__a_child_who_will_not_eat: rt::Sig = rt::Sig { name: "_a_child_who_will_not_eat", params: &["text", "have"], positional: 2, vararg: false, kwarg: false };

/// The substitute in place of `food`, or None when it offers another refused food.
///
/// "she wont eat fish or meat" was answered "No fish then: chicken thighs or a tin of
/// chickpeas", which is the one food the same line had just ruled out: an alternative under a
/// refusal cannot be the refused thing or a member of its family. The general note is safe for
/// any food, so that is what the line gets instead.
pub fn _swap_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_food = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_understood = a[2].clone();
    let mut v_text = a[3].clone();
    let mut v_refused = V::Undef;
    let mut v_words = V::Undef;
    let _ = rt::import_from(crate::knowledge::ID, "cooking")?;
    v_refused = V::set({ let mut t429 = rt::Set::default();
    for x430 in rt::iter(&crate::knowledge::cooking::_refused_foods(&[v_text.clone(), V::Bool(true)])?)? {
    let v_name = x430;
    if !!rt::truthy(&self::_same_word(&[v_name.clone(), v_food.clone()])?) { continue; }
    let y429 = v_name.clone();
    rt::set_put(&mut t429, y429)?;
    }
t429 });
    if (rt::truthy(&v_refused) && { let mut r431 = false;
    'g431: for x432 in rt::iter(&crate::knowledge::lookup::tokens(&[v_said.clone()])?)? {
    let v_token = x432;
    for x433 in rt::iter(&v_refused)? {
    let v_name = x433;
    if rt::truthy(&self::_same_word(&[v_token.clone(), v_name.clone()])?) { r431 = true; break 'g431; }
    }
    }
r431 }) {
        v_words = crate::knowledge::lookup::tokens(&[rt::g(n::G_GENERIC_SWAP)])?;
        if { let mut r434 = false;
        'g434: for x435 in rt::iter(&v_words)? {
        let v_token = x435;
        for x436 in rt::iter(&v_refused)? {
        let v_name = x436;
        if rt::truthy(&self::_same_word(&[v_token.clone(), v_name.clone()])?) { r434 = true; break 'g434; }
        }
        }
r434 } {
            return Ok(V::None);
        }
        return Ok(rt::method(&rt::g(n::G_GENERIC_SWAP), "format", &[], &[("food", v_food.clone())])?);
    }
    return Ok(v_said.clone());
}
static SIG__swap_said: rt::Sig = rt::Sig { name: "_swap_said", params: &["food", "said", "understood", "text"], positional: 4, vararg: false, kwarg: false };

/// The diet family this line itself refuses ("and no dairy"), or None.
///
/// The reading a follow-up arrives in carries the line before it: "something with chicken"
/// then "and no dairy" comes in as "no dairy | something with chicken", and the swap table
/// read the carried chicken and answered "No chicken then: swap in beef or pork" to a person
/// who had only said they wanted no dairy. The family is the question the diet card answers,
/// so a refusal of one stands this table down whatever else the line carries.
pub fn _a_family_ruled_out(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_have = a[0].clone();
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_before = V::Undef;
    'l438: for x437 in rt::iter(&rt::b(B::enumerate, &[v_have.clone()], &[])?)? {
        let w439 = x437;
        let u439 = rt::unpack(&w439, 2)?;
        v_index = u439[0].clone();
        v_word = u439[1].clone();
        if !rt::truthy(&self::_a_diet_family(&[v_word.clone()])?) {
            continue 'l438;
        }
        v_before = rt::method(rt::k(K + 6 /*   */), "join", &[rt::slice(&v_have, &rt::b(B::max, &[V::Int(0), rt::sub(&v_index, &V::Int(4))?], &[])?, &v_index, &V::None)?], &[])?;
        if { let mut r440 = false;
        'g440: for x441 in rt::iter(&rt::g(n::G_DISLIKE_SHAPES))? {
        let v_shape = x441;
        if rt::truthy(&self::_phrase_in(&[v_before.clone(), v_shape.clone()])?) { r440 = true; break 'g440; }
        }
r440 } {
            return Ok(v_word.clone());
        }
    }
    return Ok(V::None);
}
static SIG__a_family_ruled_out: rt::Sig = rt::Sig { name: "_a_family_ruled_out", params: &["have"], positional: 1, vararg: false, kwarg: false };

/// What to put in place of the ingredient someone does not eat.
pub fn _dislike(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_have = V::Undef;
    let mut v_shortage = V::Undef;
    let mut v_food = V::Undef;
    let mut v_family = V::Undef;
    let mut v_names = V::Undef;
    let mut v_said = V::Undef;
    let mut v_table = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::None);
    }
    v_text = { let o443 = rt::get(&v_understood, rt::k(K + 14 /* norm_text */))?; if rt::truthy(&o443) { o443 } else { { let o442 = rt::get(&v_understood, rt::k(K + 10 /* clean */))?; if rt::truthy(&o442) { o442 } else { rt::k(K + 0 /*  */).clone() } } } };
    v_have = crate::knowledge::lookup::tokens(&[v_text.clone()])?;
    if { let mut r444 = false;
    'g444: for x445 in rt::iter(&v_have)? {
    let v_word = x445;
    if rt::contains(&rt::g(n::G_LUNCH_MEALS), &v_word)? { r444 = true; break 'g444; }
    }
r444 } {
        return Ok(V::None);
    }
    if (rt::truthy(&self::_a_child_who_will_not_eat(&[v_text.clone(), v_have.clone()])?) && !{ let mut r446 = false;
    'g446: for x447 in rt::iter(&rt::g(n::G_SHORTAGE_MARKERS))? {
    let v_marker = x447;
    if rt::truthy(&self::_phrase_in(&[v_text.clone(), v_marker.clone()])?) { r446 = true; break 'g446; }
    }
r446 }) {
        return Ok(V::None);
    }
    v_shortage = self::_a_shortage_the_swap_table_answers(&[v_text.clone(), v_have.clone(), v_memory.clone(), v_understood.clone()])?;
    if !rt::is_none(&v_shortage) {
        return Ok(v_shortage.clone());
    }
    v_food = self::_disliked_food(&[v_have.clone()])?;
    v_family = self::_a_family_ruled_out(&[v_have.clone()])?;
    if (!rt::is_none(&v_family) && (rt::is_none(&v_food) || !rt::truthy(&self::_same_word(&[v_food.clone(), v_family.clone()])?))) {
        return Ok(V::None);
    }
    if (!rt::is_none(&v_food) && rt::truthy(&self::_a_diet_family(&[v_food.clone()])?)) {
        return Ok(V::None);
    }
    if (!rt::is_none(&v_food) && rt::truthy(&rt::method(&rt::g(n::G_CUPBOARD), "search", &[v_text.clone()], &[])?)) {
        v_food = V::None;
    }
    if (!rt::is_none(&v_food) && !rt::truthy(&self::_dish_in_flight(&[v_memory.clone(), v_understood.clone(), v_food.clone()])?) && rt::truthy(&self::_someone_elses_dislike(&[v_have.clone(), v_text.clone()])?)) {
        'l449: for x448 in rt::iter(&rt::g(n::G_SUBSTITUTES))? {
            let w450 = x448;
            let u450 = rt::unpack(&w450, 2)?;
            v_names = u450[0].clone();
            v_said = u450[1].clone();
            if { let mut r451 = false;
            'g451: for x452 in rt::iter(&v_names)? {
            let v_name = x452;
            if rt::truthy(&self::_same_word(&[v_food.clone(), v_name.clone()])?) { r451 = true; break 'g451; }
            }
r451 } {
                v_said = self::_swap_said(&[v_food.clone(), rt::method(&v_said, "format", &[], &[("food", v_food.clone()), ("other", self::_another_meat(&[v_food.clone()])?)])?, v_understood.clone(), v_text.clone()])?;
                if rt::is_none(&v_said) {
                    return Ok(V::None);
                }
                return Ok(rt::add(&v_said, &if rt::truthy(&self::_an_allergen(&[v_food.clone()])?) { rt::g(n::G__ALLERGEN_NOTE) } else { rt::k(K + 0 /*  */).clone() })?);
            }
        }
        return Ok(self::_swap_said(&[v_food.clone(), rt::method(&rt::g(n::G_GENERIC_SWAP), "format", &[], &[("food", v_food.clone())])?, v_understood.clone(), v_text.clone()])?);
    }
    if (!rt::is_none(&v_food) && !rt::truthy(&self::_dish_in_flight(&[v_memory.clone(), v_understood.clone(), v_food.clone()])?)) {
        if rt::truthy(&self::_two_tastes(&[v_text.clone()])?) {
            return Ok(V::None);
        }
        if (rt::truthy(&self::_states_what_they_have(&[v_text.clone()])?) && !rt::truthy(&self::_somebody_else_refuses(&[v_text.clone()])?)) {
            v_food = V::None;
        } else {
            if !(rt::truthy(&self::_foods_named(&[v_understood.clone()])?) || rt::truthy(&self::_somebody_else_refuses(&[v_text.clone()])?) || (rt::truthy(&self::_said_dislike(&[v_text.clone()])?) && rt::truthy(&self::_asks_for_a_dinner(&[v_text.clone()])?))) {
                v_food = V::None;
            }
        }
    }
    if (rt::is_none(&v_food) && !(rt::truthy(&rt::method(&rt::g(n::G_HOW_WORDS), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NO_APPLIANCE), "search", &[v_text.clone()], &[])?))) {
        return Ok(V::None);
    }
    if (rt::is_none(&v_food) && !rt::truthy(&self::_food_context(&[v_memory.clone(), v_understood.clone()])?)) {
        return Ok(V::None);
    }
    if (rt::is_none(&v_food) || rt::truthy(&rt::method(&rt::g(n::G_HOW_WORDS), "search", &[v_text.clone()], &[])?)) {
        let _ = rt::import_from(crate::knowledge::ID, "cooking")?;
        'l454: for x453 in rt::iter(&V::tuple(vec![rt::g(crate::knowledge::cooking::n::G_without), rt::g(crate::knowledge::cooking::n::G_dish), rt::g(crate::knowledge::cooking::n::G_meal)]))? {
            v_table = x453;
            v_said = if rt::is(&v_table, &rt::g(crate::knowledge::cooking::n::G_meal)) { rt::call(&v_table.clone(), &[v_understood.clone()], &[("text", v_text.clone())])? } else { rt::call(&v_table.clone(), &[v_understood.clone()], &[])? };
            if (rt::isa(&v_said, &[B::str]) && rt::truthy(&rt::strip(&v_said)?)) {
                return Ok(v_said.clone());
            }
        }
        return Ok(V::None);
    }
    if !rt::truthy(&self::_food_context(&[v_memory.clone(), v_understood.clone()])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&self::_bake_in_flight(&[v_memory.clone()])?) && { let mut r455 = false;
    'g455: for x456 in rt::iter(rt::k(K + 81))? {
    let v_name = x456;
    if rt::truthy(&self::_same_word(&[v_food.clone(), v_name.clone()])?) { r455 = true; break 'g455; }
    }
r455 }) {
        return Ok(rt::g(n::G_EGG_FREE_BAKE));
    }
    if ({ let mut r457 = false;
    'g457: for x458 in rt::iter(rt::k(K + 81))? {
    let v_name = x458;
    if rt::truthy(&self::_same_word(&[v_food.clone(), v_name.clone()])?) { r457 = true; break 'g457; }
    }
r457 } && rt::truthy(&self::_an_egg_dish(&[v_memory.clone()])?)) {
        return Ok(rt::g(n::G_EGG_IS_THE_DISH));
    }
    if ({ let mut r459 = false;
    'g459: for x460 in rt::iter(&rt::g(n::G_DEFER_TO_ALLERGY))? {
    let v_name = x460;
    if rt::truthy(&self::_same_word(&[v_food.clone(), v_name.clone()])?) { r459 = true; break 'g459; }
    }
r459 } && rt::truthy(&self::_bake_in_flight(&[v_memory.clone()])?)) {
        return Ok(rt::g(n::G_NUT_FREE_BAKE));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_OUT_OF_CUE), "search", &[v_text.clone()], &[])?) && { let mut r461 = false;
    'g461: for x462 in rt::iter(&rt::g(n::G_KITCHEN_SWAP))? {
    let v_name = x462;
    if rt::truthy(&self::_same_word(&[v_food.clone(), v_name.clone()])?) { r461 = true; break 'g461; }
    }
r461 }) {
        return Ok(V::None);
    }
    'l464: for x463 in rt::iter(&rt::g(n::G_SUBSTITUTES))? {
        let w465 = x463;
        let u465 = rt::unpack(&w465, 2)?;
        v_names = u465[0].clone();
        v_said = u465[1].clone();
        if { let mut r466 = false;
        'g466: for x467 in rt::iter(&v_names)? {
        let v_name = x467;
        if rt::truthy(&self::_same_word(&[v_food.clone(), v_name.clone()])?) { r466 = true; break 'g466; }
        }
r466 } {
            v_said = rt::method(&v_said, "format", &[], &[("food", v_food.clone()), ("other", self::_another_meat(&[v_food.clone()])?)])?;
            return Ok(rt::add(&rt::add(&v_said, &if rt::truthy(&self::_an_allergen(&[v_food.clone()])?) { rt::g(n::G__ALLERGEN_NOTE) } else { rt::k(K + 0 /*  */).clone() })?, &self::_the_dish_still(&[v_memory.clone(), v_food.clone(), v_said.clone()])?)?);
        }
    }
    return Ok(rt::add(&rt::add(&rt::method(&rt::g(n::G_GENERIC_SWAP), "format", &[], &[("food", v_food.clone())])?, &if rt::truthy(&self::_an_allergen(&[v_food.clone()])?) { rt::g(n::G__ALLERGEN_NOTE) } else { rt::k(K + 0 /*  */).clone() })?, &self::_the_dish_still(&[v_memory.clone(), v_food.clone(), rt::method(&rt::g(n::G_GENERIC_SWAP), "format", &[], &[("food", v_food.clone())])?])?)?);
}
static SIG__dislike: rt::Sig = rt::Sig { name: "_dislike", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The dish in hand in one of its own sentences, to put after a substitution, or "".
///
/// "what can i make with half a bag of spinach and some eggs" then "i dont have any cheese"
/// used to end with the swap paragraph alone, and that paragraph is about the food: nothing in
/// it is the dish, so the next line ("how long does it take to cook") had no dish to land on
/// and the person got "I'm not sure about that one, sorry". The dish's own sentence that
/// carries its time keeps it on the table, and the step it names is the answer to the
/// follow-up. Only a sentence with a time in it, because that is the part the follow-up lifts;
/// a sentence naming the missing food is not appended, since it is the food they cannot use.
pub fn _the_dish_still(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_food = a[1].clone();
    let mut v_said = a[2].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_answer = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_step = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_turns = rt::get(&v_memory, rt::k(K + 15 /* turns */))?;
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    'l469: for x468 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_turns, &V::Int(-4), &V::None, &V::None)?], &[])?)? {
        v_turn = x468;
        if (!rt::isa(&v_turn, &[B::dict]) || !rt::isa(&rt::get(&v_turn, rt::k(K + 59 /* bot */))?, &[B::str])) {
            continue 'l469;
        }
        v_answer = rt::strip(&rt::index(&v_turn, rt::k(K + 59 /* bot */))?)?;
        if (!rt::truthy(&v_answer) || rt::contains(&v_said, &v_answer)?) {
            continue 'l469;
        }
        'l471: for x470 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 82 /* (?<=[.!?])\\s+ */).clone(), v_answer.clone()], &[])?)? {
            v_sentence = x470;
            v_sentence = rt::strip(&v_sentence)?;
            if (!rt::truthy(&v_sentence) || !rt::truthy(&rt::method(&rt::g(n::G_TIME_IN_A_STEP), "search", &[v_sentence.clone()], &[])?)) {
                continue 'l471;
            }
            if { let mut r472 = false;
            'g472: for x473 in rt::iter(&crate::knowledge::lookup::tokens(&[v_sentence.clone()])?)? {
            let v_item = x473;
            if rt::truthy(&self::_same_word(&[v_item.clone(), v_food.clone()])?) { r472 = true; break 'g472; }
            }
r472 } {
                continue 'l471;
            }
            if rt::truthy(&self::_phrase_in(&[v_said.clone(), rt::lower(&rt::strip(&rt::slice(&rt::index(&rt::method(&v_sentence, "split", &[rt::k(K + 83 /* : */).clone()], &[])?, &V::Int(-1))?, &V::None, &V::Int(24), &V::None)?)?)?])?) {
                continue 'l471;
            }
            v_step = rt::strip(&rt::method(&rt::g(n::G_DISH_LEAD), "sub", &[rt::k(K + 0 /*  */).clone(), v_sentence.clone()], &[])?)?;
            if rt::truthy(&rt::method(&rt::slice(&v_step, &V::None, &V::Int(1), &V::None)?, "islower", &[], &[])?) {
                v_step = rt::add(&rt::method(&rt::slice(&v_step, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_step, &V::Int(1), &V::None, &V::None)?)?;
            }
            if (rt::truthy(&crate::knowledge::lookup::tokens(&[v_step.clone()])?) && { let mut r474 = false;
            'g474: for x475 in rt::iter(&crate::knowledge::lookup::tokens(&[v_step.clone()])?)? {
            let v_word = x475;
            if rt::contains(&rt::g(n::G_STEP_VERBS), &v_word)? { r474 = true; break 'g474; }
            }
r474 }) {
                return Ok(rt::add(rt::k(K + 6 /*   */), &v_step)?);
            }
            return Ok(rt::k(K + 0 /*  */).clone());
        }
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__the_dish_still: rt::Sig = rt::Sig { name: "_the_dish_still", params: &["memory", "food", "said"], positional: 3, vararg: false, kwarg: false };

/// True when a conversation line names one of `words`.
pub fn _a_dish_in_flight(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_line = V::Undef;
    'l477: for x476 in rt::iter(&rt::slice(&self::recent_texts(&[v_memory.clone()])?, &V::None, &V::Int(4), &V::None)?)? {
        v_line = x476;
        if { let mut r478 = false;
        'g478: for x479 in rt::iter(&crate::knowledge::lookup::tokens(&[v_line.clone()])?)? {
        let v_word = x479;
        for x480 in rt::iter(&v_words)? {
        let v_dish = x480;
        if rt::truthy(&self::_same_word(&[v_word.clone(), v_dish.clone()])?) { r478 = true; break 'g478; }
        }
        }
r478 } {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_dish_in_flight: rt::Sig = rt::Sig { name: "_a_dish_in_flight", params: &["memory", "words"], positional: 2, vararg: false, kwarg: false };

/// True when the conversation is on a cake, a biscuit or a loaf, where nuts are the allergy.
pub fn _bake_in_flight(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    return Ok(self::_a_dish_in_flight(&[v_memory.clone(), rt::g(n::G_BAKE_WORDS)])?);
}
static SIG__bake_in_flight: rt::Sig = rt::Sig { name: "_bake_in_flight", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the conversation is on a dish made of eggs: an omelette or a quiche.
pub fn _an_egg_dish(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    return Ok(self::_a_dish_in_flight(&[v_memory.clone(), rt::g(n::G_EGG_DISH_WORDS)])?);
}
static SIG__an_egg_dish: rt::Sig = rt::Sig { name: "_an_egg_dish", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when what is being left out is one of the things that cause reactions.
pub fn _an_allergen(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_food = a[0].clone();
    return Ok(V::Bool({ let mut r481 = false;
    'g481: for x482 in rt::iter(&rt::g(n::G_ALLERGENS))? {
    let v_name = x482;
    if rt::truthy(&self::_same_word(&[v_food.clone(), v_name.clone()])?) { r481 = true; break 'g481; }
    }
r481 }));
}
static SIG__an_allergen: rt::Sig = rt::Sig { name: "_an_allergen", params: &["food"], positional: 1, vararg: false, kwarg: false };

/// Six or more people, however the conversation says so.
pub fn _a_crowd(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_have = a[2].clone();
    let mut v_line = V::Undef;
    let mut v_chunk = V::Undef;
    'l486: for x483 in rt::iter(&rt::add(&V::list(vec![v_text.clone()]), &V::list({ let mut l484: Vec<V> = Vec::new();
    for x485 in rt::iter(&self::recent_texts(&[v_memory.clone()])?)? {
    let v_one = x485;
    if !rt::isa(&v_one, &[B::str]) { continue; }
    l484.push(v_one.clone());
    }
l484 }))?)? {
        v_line = x483;
        if { let mut r487 = false;
        'g487: for x488 in rt::iter(&rt::g(n::G_CROWD_WORDS))? {
        let v_word = x488;
        if rt::truthy(&self::_says(&[v_line.clone(), v_word.clone(), crate::knowledge::lookup::tokens(&[v_line.clone()])?])?) { r487 = true; break 'g487; }
        }
r487 } {
            return Ok(V::Bool(true));
        }
        'l490: for x489 in rt::iter(&crate::knowledge::lookup::tokens(&[v_line.clone()])?)? {
            v_chunk = x489;
            if (rt::truthy(&rt::method(&v_chunk, "isdigit", &[], &[])?) && { let c491_0 = V::Int(6); let c491_1 = rt::b(B::int, &[v_chunk.clone()], &[])?; rt::le(&c491_0, &c491_1)? && { let c491_2 = V::Int(200); rt::le(&c491_1, &c491_2)? } }) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_crowd: rt::Sig = rt::Sig { name: "_a_crowd", params: &["memory", "text", "have"], positional: 3, vararg: false, kwarg: false };

/// The word itself, not its loose form: "after" is not "afters", "sweetcorn" is not "sweet".
pub fn _says(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_word = a[1].clone();
    let mut v_have = a[2].clone();
    if rt::contains(&v_word, rt::k(K + 6 /*   */))? {
        return Ok(V::Bool(rt::contains(&v_text, &v_word)?));
    }
    return Ok(V::Bool(rt::contains(&v_have, &v_word)?));
}
static SIG__says: rt::Sig = rt::Sig { name: "_says", params: &["text", "word", "have"], positional: 3, vararg: false, kwarg: false };

/// The pudding that fits the constraint in the line.
pub fn _pudding_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_have = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_phrases = V::Undef;
    let mut v_said = V::Undef;
    let mut v_phrase = V::Undef;
    'l493: for x492 in rt::iter(&rt::g(n::G_PUDDINGS))? {
        let w494 = x492;
        let u494 = rt::unpack(&w494, 2)?;
        v_phrases = u494[0].clone();
        v_said = u494[1].clone();
        'l496: for x495 in rt::iter(&v_phrases)? {
            v_phrase = x495;
            if (rt::truthy(&self::_phrase_in(&[v_text.clone(), v_phrase.clone()])?) || { let mut r497 = false;
            'g497: for x498 in rt::iter(&v_have)? {
            let v_word = x498;
            if rt::truthy(&self::_same_word(&[v_word.clone(), v_phrase.clone()])?) { r497 = true; break 'g497; }
            }
r497 }) {
                return Ok(v_said.clone());
            }
        }
    }
    return Ok(V::None);
}
static SIG__pudding_for: rt::Sig = rt::Sig { name: "_pudding_for", params: &["have", "text"], positional: 2, vararg: false, kwarg: false };

/// What to have for pudding, asked as the second half of a dinner conversation.
pub fn _pudding(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_have = V::Undef;
    let mut v_said = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::None);
    }
    v_text = { let o500 = rt::get(&v_understood, rt::k(K + 14 /* norm_text */))?; if rt::truthy(&o500) { o500 } else { { let o499 = rt::get(&v_understood, rt::k(K + 10 /* clean */))?; if rt::truthy(&o499) { o499 } else { rt::k(K + 0 /*  */).clone() } } } };
    v_have = crate::knowledge::lookup::tokens(&[v_text.clone()])?;
    if !{ let mut r501 = false;
    'g501: for x502 in rt::iter(&rt::g(n::G_DESSERT_WORDS))? {
    let v_word = x502;
    if rt::truthy(&self::_says(&[v_text.clone(), v_word.clone(), v_have.clone()])?) { r501 = true; break 'g501; }
    }
r501 } {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_REWARDED), "search", &[v_text.clone()], &[])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_ATE_ALREADY), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_PUDDING_ASK), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_diet(&[v_memory.clone(), v_understood.clone()])?) {
        return Ok(V::None);
    }
    v_said = self::_pudding_for(&[v_have.clone(), v_text.clone()])?;
    if rt::truthy(&v_said) {
        return Ok(v_said.clone());
    }
    if rt::truthy(&self::_a_crowd(&[v_memory.clone(), v_text.clone(), v_have.clone()])?) {
        return Ok(rt::g(n::G_CROWD_PUDDING));
    }
    return Ok(rt::g(n::G_FRUIT_PUDDING));
}
static SIG__pudding: rt::Sig = rt::Sig { name: "_pudding", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when this line is part of a conversation about cooking and eating.
///
/// The words, not the topic reading: "what about the water company, my name's not on
/// anything" carries a drink in the word "water" and is still a question about a new flat,
/// while the line that carries a constraint has no food word of its own ("i only have 20
/// minutes") and leans on the food named a turn or two before.
pub fn _food_context(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_foods = V::Undef;
    let mut v_verbs = V::Undef;
    let mut v_line = V::Undef;
    let mut v_have = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    let _ = rt::import_from(crate::knowledge::ID, "cooking")?;
    v_text = { let o504 = rt::get(&v_understood, rt::k(K + 14 /* norm_text */))?; if rt::truthy(&o504) { o504 } else { { let o503 = rt::get(&v_understood, rt::k(K + 10 /* clean */))?; if rt::truthy(&o503) { o503 } else { rt::k(K + 0 /*  */).clone() } } } };
    v_foods = rt::add(&rt::g(n::G_DISH_WORDS), &rt::b(B::tuple, &[rt::b(B::getattr_, &[V::Module(crate::knowledge::cooking::ID), rt::k(K + 76 /* _FOOD */).clone(), rt::k(K + 12).clone()], &[])?], &[])?)?;
    v_verbs = rt::const_set(rt::k(K + 84), true);
    'l506: for x505 in rt::iter(&rt::add(&V::list(vec![v_text.clone()]), &rt::slice(&self::recent_texts(&[v_memory.clone()])?, &V::None, &V::Int(3), &V::None)?)?)? {
        v_line = x505;
        v_have = crate::knowledge::lookup::tokens(&[v_line.clone()])?;
        if { let mut r507 = false;
        'g507: for x508 in rt::iter(&v_have)? {
        let v_word = x508;
        if ((rt::contains(&v_foods, &v_word)? && !rt::contains(&v_verbs, &v_word)?) || rt::contains(&rt::g(n::G_MEAL_WORDS), &v_word)?) { r507 = true; break 'g507; }
        }
r507 } {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__food_context: rt::Sig = rt::Sig { name: "_food_context", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The idea for the first food in the line, or None.
pub fn _idea_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_have = a[0].clone();
    let mut v_key = V::Undef;
    let mut v_names = V::Undef;
    let mut v_words = V::Undef;
    let mut v_name = V::Undef;
    'l510: for x509 in rt::iter(&rt::g(n::G_IDEAS))? {
        let w511 = x509;
        let u511 = rt::unpack(&w511, 3)?;
        v_key = u511[0].clone();
        v_names = u511[1].clone();
        v_words = u511[2].clone();
        'l513: for x512 in rt::iter(&v_names)? {
            v_name = x512;
            if { let mut r514 = false;
            'g514: for x515 in rt::iter(&v_have)? {
            let v_word = x515;
            if rt::truthy(&self::_same_word(&[v_word.clone(), v_name.clone()])?) { r514 = true; break 'g514; }
            }
r514 } {
                return Ok(V::tuple(vec![v_key.clone(), v_words.clone()]));
            }
        }
    }
    return Ok(rt::k(K + 85).clone());
}
static SIG__idea_for: rt::Sig = rt::Sig { name: "_idea_for", params: &["have"], positional: 1, vararg: false, kwarg: false };

/// True when the bot's last reply was this idea already.
pub fn _already(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_opening = V::Undef;
    let mut v_turn = V::Undef;
    v_opening = rt::method(rt::k(K + 6 /*   */), "join", &[rt::slice(&rt::split(&rt::lower(&v_reply)?)?, &V::None, &V::Int(4), &V::None)?], &[])?;
    'l518: for x516 in rt::iter(&rt::b(B::reversed, &[rt::slice(&{ let o517 = rt::get(&v_memory, rt::k(K + 15 /* turns */))?; if rt::truthy(&o517) { o517 } else { V::list(vec![]) } }, &V::Int(-2), &V::None, &V::None)?], &[])?)? {
        v_turn = x516;
        if rt::isa(&v_turn, &[B::dict]) {
            return Ok(V::Bool(rt::eq(&rt::method(rt::k(K + 6 /*   */), "join", &[rt::slice(&rt::split(&rt::lower(&rt::str(&{ let o519 = rt::get(&v_turn, rt::k(K + 59 /* bot */))?; if rt::truthy(&o519) { o519 } else { rt::k(K + 0 /*  */).clone() } }))?)?, &V::None, &V::Int(4), &V::None)?], &[])?, &v_opening)));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__already: rt::Sig = rt::Sig { name: "_already", params: &["reply", "memory"], positional: 2, vararg: false, kwarg: false };

/// The plan dish the line names as a dish rather than as an ingredient.
///
/// "chicken" on its own is how someone names a food they have ("something with chicken"),
/// and the idea list answers that. "roast chicken" or "chicken thighs" is a dish, and the
/// plan entries answer it.
pub fn _named_dish(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_key = V::Undef;
    let mut v_group = V::Undef;
    let mut v_name = V::Undef;
    v_key = self::dish_in(&[v_text.clone()])?;
    if rt::is_none(&v_key) {
        return Ok(V::None);
    }
    'l521: for x520 in rt::iter(&rt::index(&rt::index(&rt::g(n::G_PLANS), &v_key)?, rt::k(K + 11 /* names */))?)? {
        v_group = x520;
        'l523: for x522 in rt::iter(&if rt::isa(&v_group, &[B::tuple]) { v_group.clone() } else { V::tuple(vec![v_group.clone()]) })? {
            v_name = x522;
            if (rt::gt(&V::int(rt::len(&rt::split(&v_name)?)?), &V::Int(1))? && rt::truthy(&self::_phrase_in(&[v_text.clone(), v_name.clone()])?)) {
                return Ok(v_key.clone());
            }
        }
    }
    return Ok(V::None);
}
static SIG__named_dish: rt::Sig = rt::Sig { name: "_named_dish", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The ways a line says somebody does not eat one food, built from the food's own name.
///
/// A guest's restriction is rarely said as a diet word: "one of them doesnt eat dairy" is the
/// same constraint as "dairy free", and it was answered with the calorie count of cheese while
/// "my friend doesnt eat dairy" was echoed back as "Your friend doesn't eat dairy.". Building
/// the frames once covers every food in the table and every way of saying no to it, which is the
/// part a list of phrases typed by hand always misses.
///
/// The line is read after the understanding has expanded a contraction ("doesn't" -> "does not",
/// "can't" -> "can not"), so each frame is written both ways and with the apostrophe split.
pub fn _negative_forms(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_food = a[0].clone();
    let mut v_forms = V::Undef;
    let mut v_subject_verb = V::Undef;
    let mut v_eat = V::Undef;
    let mut v_frame = V::Undef;
    v_forms = V::list(vec![]);
    'l525: for x524 in rt::iter(rt::k(K + 86))? {
        v_subject_verb = x524;
        'l527: for x526 in rt::iter(rt::k(K + 87))? {
            v_eat = x526;
            let _ = rt::method(&v_forms, "append", &[{ let mut s528 = String::new(); rt::push_str(&mut s528, &v_subject_verb); s528.push_str(" "); rt::push_str(&mut s528, &v_eat); s528.push_str(" "); rt::push_str(&mut s528, &v_food); V::from(s528) }], &[])?;
        }
    }
    'l530: for x529 in rt::iter(rt::k(K + 88))? {
        v_frame = x529;
        let _ = rt::method(&v_forms, "append", &[rt::method(&v_frame, "format", &[v_food.clone()], &[])?], &[])?;
    }
    return Ok(rt::b(B::tuple, &[rt::b(B::dict_fromkeys, &[v_forms.clone()], &[])?], &[])?);
}
static SIG__negative_forms: rt::Sig = rt::Sig { name: "_negative_forms", params: &["food"], positional: 1, vararg: false, kwarg: false };

/// The foods both tables know, without the verbs `cooking._FOOD` also holds.
///
/// Built on each call, not at import: `cooking` imports this module, so a table read at
/// import time can be read while `cooking` is still half way through and come back with
/// none of its foods - and whether it does depends on which module the program imported
/// first, which is not something a reply should turn on.
pub fn _food_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_verbs = V::Undef;
    let _ = rt::import_from(crate::knowledge::ID, "cooking")?;
    v_verbs = rt::const_set(rt::k(K + 84), true);
    return Ok(rt::freeze({ let mut t531 = rt::Set::default();
    for x532 in rt::iter(&rt::add(&rt::g(n::G_DISH_WORDS), &rt::b(B::tuple, &[rt::b(B::getattr_, &[V::Module(crate::knowledge::cooking::ID), rt::k(K + 76 /* _FOOD */).clone(), rt::k(K + 12).clone()], &[])?], &[])?)?)? {
    let v_word = x532;
    if !!rt::contains(&v_verbs, &v_word)? { continue; }
    let y531 = v_word.clone();
    rt::set_put(&mut t531, y531)?;
    }
t531 }));
}
static SIG__food_words: rt::Sig = rt::Sig { name: "_food_words", params: &[], positional: 0, vararg: false, kwarg: false };

/// True when the line names something you cook, as `_food_context` counts foods.
pub fn _names_a_food(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_foods = V::Undef;
    v_words = crate::knowledge::lookup::tokens(&[rt::str(&{ let o533 = v_line.clone(); if rt::truthy(&o533) { o533 } else { rt::k(K + 0 /*  */).clone() } })])?;
    v_foods = self::_food_words(&[])?;
    return Ok(V::Bool({ let mut r534 = false;
    'g534: for x535 in rt::iter(&v_words)? {
    let v_word = x535;
    if rt::contains(&v_foods, &v_word)? { r534 = true; break 'g534; }
    }
r534 }));
}
static SIG__names_a_food: rt::Sig = rt::Sig { name: "_names_a_food", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The person's own lines before this one; on the first turn there are none.
///
/// `recent_texts()` is no use here: it folds in `memory["topic"]`, which is this very line, so
/// on turn one it already looks like something was said before.
pub fn _earlier_turns(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::list(vec![]));
    }
    return Ok(V::list({ let mut l536: Vec<V> = Vec::new();
    for x537 in rt::iter(&{ let o538 = rt::get(&v_memory, rt::k(K + 15 /* turns */))?; if rt::truthy(&o538) { o538 } else { V::list(vec![]) } })? {
    let v_t = x537;
    if !(rt::isa(&v_t, &[B::dict]) && rt::truthy(&rt::get(&v_t, rt::k(K + 16 /* user */))?)) { continue; }
    l536.push(v_t.clone());
    }
l536 }));
}
static SIG__earlier_turns: rt::Sig = rt::Sig { name: "_earlier_turns", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when there is a food on the record but nothing is being cooked.
///
/// The rice of a portion question and the rice of a calorie count are not a dinner anyone is
/// making, so a diet said after one of them is not a change to a dish. With no earlier turn
/// there is nothing to misread: "my daughter doesnt eat meat" said on its own is the guest
/// constraint itself, and it still gets the dinner.
pub fn _a_food_word_with_no_cooking(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    return Ok(V::Bool((rt::truthy(&self::_earlier_turns(&[v_memory.clone()])?) && !rt::truthy(&self::cooking_under_way(&[v_memory.clone(), v_understood.clone()])?))));
}
static SIG__a_food_word_with_no_cooking: rt::Sig = rt::Sig { name: "_a_food_word_with_no_cooking", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Whether the conversation, in the person's own words, is about cooking something.
pub fn cooking_under_way(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_line = V::Undef;
    let mut v_said = V::Undef;
    v_text = rt::k(K + 0 /*  */).clone();
    if rt::isa(&v_understood, &[B::dict]) {
        v_text = rt::str(&{ let o540 = rt::get(&v_understood, rt::k(K + 14 /* norm_text */))?; if rt::truthy(&o540) { o540 } else { { let o539 = rt::get(&v_understood, rt::k(K + 10 /* clean */))?; if rt::truthy(&o539) { o539 } else { rt::k(K + 0 /*  */).clone() } } } });
    }
    'l544: for x541 in rt::iter(&rt::add(&V::list(vec![v_text.clone()]), &rt::slice(&self::recent_texts(&[{ let o543 = v_memory.clone(); if rt::truthy(&o543) { o543 } else { V::dict(rt::Dict::default()) } }])?, &V::None, &V::Int(4), &V::None)?)?)? {
        v_line = x541;
        if !rt::truthy(&v_line) {
            continue 'l544;
        }
        v_said = rt::str(&v_line);
        if rt::truthy(&rt::method(&rt::g(n::G_COOKING_VERB), "search", &[v_said.clone()], &[])?) {
            return Ok(V::Bool(true));
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_MAKE_VERB), "search", &[v_said.clone()], &[])?) && rt::truthy(&self::_names_a_food(&[v_said.clone()])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG_cooking_under_way: rt::Sig = rt::Sig { name: "cooking_under_way", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A vegetarian dinner, when the line is about someone in the party not eating meat.
pub fn _veggie(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::None);
    }
    v_text = { let o546 = rt::get(&v_understood, rt::k(K + 14 /* norm_text */))?; if rt::truthy(&o546) { o546 } else { { let o545 = rt::get(&v_understood, rt::k(K + 10 /* clean */))?; if rt::truthy(&o545) { o545 } else { rt::k(K + 0 /*  */).clone() } } } };
    if rt::truthy(&rt::method(&rt::g(n::G_DIET_RECALL), "search", &[rt::str(&v_text)], &[])?) {
        return Ok(V::None);
    }
    if (!rt::truthy(&self::_food_context(&[v_memory.clone(), v_understood.clone()])?) && !rt::truthy(&rt::method(&rt::g(n::G_GUEST_DIET), "search", &[rt::str(&v_text)], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_asks_about_the_diet(&[rt::str(&v_text)])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_a_food_word_with_no_cooking(&[v_memory.clone(), v_understood.clone()])?) {
        return Ok(if rt::truthy(&rt::method(&rt::g(n::G_VEGAN_WORD), "search", &[rt::str(&v_text)], &[])?) { rt::g(n::G_VEGAN_SWAP_IDEA) } else { rt::g(n::G_VEGGIE_SWAP_IDEA) });
    }
    if rt::truthy(&rt::method(&rt::g(n::G_VEGAN_WORD), "search", &[rt::str(&v_text)], &[])?) {
        return Ok(rt::g(n::G_VEGAN_IDEA));
    }
    return Ok(rt::g(n::G_VEGGIE_IDEA));
}
static SIG__veggie: rt::Sig = rt::Sig { name: "_veggie", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line is a yes/no question about the diet itself, not a request for a meal.
///
/// "do vegans eat honey" and "is vegetarian food healthy" ask about the diet; a dinner idea
/// answers neither. "what can i cook for a vegan" asks for the meal and is not this.
pub fn _asks_about_the_diet(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_YES_NO_ASK), "search", &[{ let o548 = v_text.clone(); if rt::truthy(&o548) { o548 } else { rt::k(K + 0 /*  */).clone() } }], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_COOK_ASK), "search", &[{ let o549 = v_text.clone(); if rt::truthy(&o549) { o549 } else { rt::k(K + 0 /*  */).clone() } }], &[])?))));
}
static SIG__asks_about_the_diet: rt::Sig = rt::Sig { name: "_asks_about_the_diet", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// What to swap for a diet the line says they are on, when the line is about cooking.
pub fn _diet(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_name = V::Undef;
    let mut v_words = V::Undef;
    let mut v_said = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::None);
    }
    v_text = rt::str(&{ let o551 = rt::get(&v_understood, rt::k(K + 14 /* norm_text */))?; if rt::truthy(&o551) { o551 } else { { let o550 = rt::get(&v_understood, rt::k(K + 10 /* clean */))?; if rt::truthy(&o550) { o550 } else { rt::k(K + 0 /*  */).clone() } } } });
    if !rt::truthy(&rt::strip(&v_text)?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_DIET_RECALL), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_DIET_NOT_THIS), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_DIET_TOO_MEDICAL), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_DIET_MEAL_ASK), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    'l553: for x552 in rt::iter(&rt::g(n::G_DIETS))? {
        let w554 = x552;
        let u554 = rt::unpack(&w554, 3)?;
        v_name = u554[0].clone();
        v_words = u554[1].clone();
        v_said = u554[2].clone();
        if !{ let mut r555 = false;
        'g555: for x556 in rt::iter(&v_words)? {
        let v_word = x556;
        if rt::truthy(&self::_phrase_in(&[v_text.clone(), v_word.clone()])?) { r555 = true; break 'g555; }
        }
r555 } {
            continue 'l553;
        }
        if { let mut r557 = false;
        'g557: for x558 in rt::iter(&rt::g(n::G_VEGGIE_KEY))? {
        let v_word = x558;
        if rt::truthy(&self::_phrase_in(&[v_text.clone(), v_word.clone()])?) { r557 = true; break 'g557; }
        }
r557 } {
            return Ok(rt::g(n::G_DAIRY_FREE_VEGGIE));
        }
        if rt::truthy(&self::_already(&[v_said.clone(), v_memory.clone()])?) {
            return Ok(V::None);
        }
        return Ok(v_said.clone());
    }
    return Ok(V::None);
}
static SIG__diet: rt::Sig = rt::Sig { name: "_diet", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Whether the meat-free dinner is the answer to this line.
///
/// The same gate as `has_a_diet_reply`, for the same reason: "my daughter doesnt eat meat" is a
/// constraint on the dinner, and the memory store says it back with the person's name instead.
pub fn has_a_veggie_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    return Ok(V::Bool(rt::truthy(&self::_veggie(&[v_memory.clone(), v_understood.clone()])?)));
}
static SIG_has_a_veggie_reply: rt::Sig = rt::Sig { name: "has_a_veggie_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Whether the diet table has a reply for this line.
///
/// `bot/modules/answers.py` asks this before it hands a line to the memory store as a bare
/// taste: "im vegetarian and i dont eat dairy" is a taste the store would say back ("good to
/// know"), and it is also a constraint the kitchen can cook around, so the swaps are the
/// better answer. Only a line the table really answers gets past that gate.
pub fn has_a_diet_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    return Ok(V::Bool(rt::truthy(&self::_diet(&[v_memory.clone(), v_understood.clone()])?)));
}
static SIG_has_a_diet_reply: rt::Sig = rt::Sig { name: "has_a_diet_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Whether the substitution table has a reply for the food this line rules out.
///
/// The same gate, for the same reason: "i cant stand cucumber" is a taste the store says back
/// ("Fair enough - no cucumber in anything I suggest"), and what the person wants to know is
/// what to put in its place. Only a food the table has a substitute for gets past the gate.
pub fn has_a_dislike_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    return Ok(V::Bool(rt::truthy(&self::_dislike(&[v_memory.clone(), v_understood.clone()])?)));
}
static SIG_has_a_dislike_reply: rt::Sig = rt::Sig { name: "has_a_dislike_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The last two things the bot said, as one string.
pub fn _recent_answers(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_said = V::Undef;
    let mut v_turn = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 15 /* turns */))? } else { V::None };
    v_said = V::list(vec![]);
    'l561: for x559 in rt::iter(&rt::slice(&{ let o560 = v_turns.clone(); if rt::truthy(&o560) { o560 } else { V::list(vec![]) } }, &V::Int(-2), &V::None, &V::None)?)? {
        v_turn = x559;
        if (rt::isa(&v_turn, &[B::dict]) && rt::isa(&rt::get(&v_turn, rt::k(K + 59 /* bot */))?, &[B::str])) {
            let _ = rt::method(&v_said, "append", &[rt::index(&v_turn, rt::k(K + 59 /* bot */))?], &[])?;
        }
    }
    return Ok(rt::method(rt::k(K + 6 /*   */), "join", &[v_said.clone()], &[])?);
}
static SIG__recent_answers: rt::Sig = rt::Sig { name: "_recent_answers", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The food word in this line the idea list knows, as it is written, or None.
pub fn _idea_food(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_have = a[0].clone();
    let mut v__key = V::Undef;
    let mut v_names = V::Undef;
    let mut v__words = V::Undef;
    let mut v_name = V::Undef;
    let mut v_word = V::Undef;
    'l563: for x562 in rt::iter(&rt::g(n::G_IDEAS))? {
        let w564 = x562;
        let u564 = rt::unpack(&w564, 3)?;
        v__key = u564[0].clone();
        v_names = u564[1].clone();
        v__words = u564[2].clone();
        'l566: for x565 in rt::iter(&v_names)? {
            v_name = x565;
            'l568: for x567 in rt::iter(&v_have)? {
                v_word = x567;
                if rt::truthy(&self::_same_word(&[v_word.clone(), v_name.clone()])?) {
                    return Ok(v_word.clone());
                }
            }
        }
    }
    return Ok(V::None);
}
static SIG__idea_food: rt::Sig = rt::Sig { name: "_idea_food", params: &["have"], positional: 1, vararg: false, kwarg: false };

/// True when the line names two appliances, so it is choosing between them.
pub fn _two_appliances(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_named = V::Undef;
    v_named = V::set({ let mut t569 = rt::Set::default();
    for x570 in rt::iter(&rt::g(n::G_APPLIANCE_IDEAS))? {
    let u571 = rt::unpack(&x570, 2)?;
    let v_phrases = u571[0].clone();
    let v__text = u571[1].clone();
    if !{ let mut r572 = false;
    'g572: for x573 in rt::iter(&v_phrases)? {
    let v_phrase = x573;
    if rt::truthy(&self::_phrase_in(&[v_text.clone(), v_phrase.clone()])?) { r572 = true; break 'g572; }
    }
r572 } { continue; }
    let y569 = rt::index(&v_phrases, &V::Int(0))?;
    rt::set_put(&mut t569, y569)?;
    }
t569 });
    if rt::truthy(&rt::method(&rt::g(n::G_OVEN_WORD), "search", &[{ let o574 = v_text.clone(); if rt::truthy(&o574) { o574 } else { rt::k(K + 0 /*  */).clone() } }], &[])?) {
        let _ = rt::method(&v_named, "add", &[rt::k(K + 89 /* oven */).clone()], &[])?;
    }
    return Ok(V::Bool(rt::gt(&V::int(rt::len(&v_named)?), &V::Int(1))?));
}
static SIG__two_appliances: rt::Sig = rt::Sig { name: "_two_appliances", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The appliance this line is about, as a dinner idea, or None.
pub fn _appliance(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_phrases = V::Undef;
    let mut v_reply_text = V::Undef;
    if rt::truthy(&rt::method(&rt::g(n::G__CLEANING_IT), "search", &[{ let o575 = v_text.clone(); if rt::truthy(&o575) { o575 } else { rt::k(K + 0 /*  */).clone() } }], &[])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&self::_two_appliances(&[{ let o576 = v_text.clone(); if rt::truthy(&o576) { o576 } else { rt::k(K + 0 /*  */).clone() } }])?) && rt::truthy(&rt::method(&rt::g(n::G__PICK_ONE), "search", &[{ let o577 = v_text.clone(); if rt::truthy(&o577) { o577 } else { rt::k(K + 0 /*  */).clone() } }], &[])?)) {
        return Ok(V::None);
    }
    'l579: for x578 in rt::iter(&rt::g(n::G_APPLIANCE_IDEAS))? {
        let w580 = x578;
        let u580 = rt::unpack(&w580, 2)?;
        v_phrases = u580[0].clone();
        v_reply_text = u580[1].clone();
        if { let mut r581 = false;
        'g581: for x582 in rt::iter(&v_phrases)? {
        let v_phrase = x582;
        if rt::truthy(&self::_phrase_in(&[v_text.clone(), v_phrase.clone()])?) { r581 = true; break 'g581; }
        }
r581 } {
            return Ok(v_reply_text.clone());
        }
    }
    if rt::truthy(&rt::method(&rt::g(n::G_OVEN_WORD), "search", &[v_text.clone()], &[])?) {
        return Ok(rt::g(n::G_TRAY_IDEA));
    }
    return Ok(V::None);
}
static SIG__appliance: rt::Sig = rt::Sig { name: "_appliance", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when a line or two ago the person said what they are cooking tonight.
pub fn _already_cooking(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_line = V::Undef;
    'l584: for x583 in rt::iter(&rt::slice(&self::recent_texts(&[v_memory.clone()])?, &V::None, &V::Int(2), &V::None)?)? {
        v_line = x583;
        if rt::truthy(&rt::method(&rt::g(n::G_WHOLE_FOOD), "search", &[{ let o585 = v_line.clone(); if rt::truthy(&o585) { o585 } else { rt::k(K + 0 /*  */).clone() } }], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__already_cooking: rt::Sig = rt::Sig { name: "_already_cooking", params: &["memory"], positional: 1, vararg: false, kwarg: false };

pub fn _names_an_appliance_and_a_cut(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    if (!{ let mut r586 = false;
    'g586: for x587 in rt::iter(&rt::g(n::G_APPLIANCE_IDEAS))? {
    let u588 = rt::unpack(&x587, 2)?;
    let v_phrases = u588[0].clone();
    let v__text = u588[1].clone();
    for x589 in rt::iter(&v_phrases)? {
    let v_phrase = x589;
    if rt::truthy(&self::_phrase_in(&[v_text.clone(), v_phrase.clone()])?) { r586 = true; break 'g586; }
    }
    }
r586 } && !rt::truthy(&rt::method(&rt::g(n::G_OVEN_WORD), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::meets(&V::set({ let mut t590 = rt::Set::default();
    for x591 in rt::iter(&crate::knowledge::lookup::tokens(&[v_text.clone()])?)? {
    let v_word = x591;
    let y590 = rt::lower(&v_word)?;
    rt::set_put(&mut t590, y590)?;
    }
t590 }), &rt::b(B::set, &[rt::g(n::G_CUT_WORDS)], &[])?)?));
}
static SIG__names_an_appliance_and_a_cut: rt::Sig = rt::Sig { name: "_names_an_appliance_and_a_cut", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// One dish that fits the constraint this line gives, in a conversation about dinner.
pub fn _idea(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_have = V::Undef;
    let mut v_table = V::Undef;
    let mut v_said = V::Undef;
    let mut v_named = V::Undef;
    let mut v_phrases = V::Undef;
    let mut v_reply_text = V::Undef;
    let mut v_earlier = V::Undef;
    let mut v_key = V::Undef;
    let mut v_fallback_key = V::Undef;
    let mut v__ = V::Undef;
    let mut v_fallback = V::Undef;
    let mut v_other_key = V::Undef;
    let mut v_other = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::None);
    }
    v_text = { let o593 = rt::get(&v_understood, rt::k(K + 14 /* norm_text */))?; if rt::truthy(&o593) { o593 } else { { let o592 = rt::get(&v_understood, rt::k(K + 10 /* clean */))?; if rt::truthy(&o592) { o592 } else { rt::k(K + 0 /*  */).clone() } } } };
    if rt::truthy(&self::_names_an_appliance_and_a_cut(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    v_have = crate::knowledge::lookup::tokens(&[v_text.clone()])?;
    if !rt::truthy(&v_have) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::_food_context(&[v_memory.clone(), v_understood.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_named_dish(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_already_cooking(&[v_memory.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_SAFETY_WORDS), "search", &[v_text.clone()], &[])?) {
        return Ok(V::None);
    }
    if { let mut r594 = false;
    'g594: for x595 in rt::iter(&v_have)? {
    let v_word = x595;
    for x596 in rt::iter(rt::k(K + 90))? {
    let v_mark = x596;
    if rt::truthy(&self::_same_word(&[v_word.clone(), v_mark.clone()])?) { r594 = true; break 'g594; }
    }
    }
r594 } {
        return Ok(rt::g(n::G_KIDS_IDEA));
    }
    let _ = rt::import_from(crate::knowledge::ID, "cooking")?;
    'l598: for x597 in rt::iter(&V::tuple(vec![rt::g(crate::knowledge::cooking::n::G_dish), rt::g(crate::knowledge::cooking::n::G_meal), rt::g(crate::knowledge::cooking::n::G_without)]))? {
        v_table = x597;
        v_said = if rt::is(&v_table, &rt::g(crate::knowledge::cooking::n::G_meal)) { rt::call(&v_table.clone(), &[v_understood.clone()], &[("text", v_text.clone())])? } else { rt::call(&v_table.clone(), &[v_understood.clone()], &[])? };
        if (rt::isa(&v_said, &[B::str]) && rt::truthy(&rt::strip(&v_said)?)) {
            return Ok(v_said.clone());
        }
    }
    v_named = self::_idea_food(&[v_have.clone()])?;
    if (!rt::is_none(&v_named) && rt::contains(&crate::knowledge::lookup::tokens(&[self::_recent_answers(&[v_memory.clone()])?])?, &v_named)?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_OR_WORD), "search", &[v_text.clone()], &[])?) {
        'l600: for x599 in rt::iter(&rt::g(n::G_COMPARE_IDEAS))? {
            let w601 = x599;
            let u601 = rt::unpack(&w601, 2)?;
            v_phrases = u601[0].clone();
            v_reply_text = u601[1].clone();
            if { let mut r602 = true;
            'g602: for x603 in rt::iter(&v_phrases)? {
            let v_phrase = x603;
            if !rt::truthy(&self::_phrase_in(&[v_text.clone(), v_phrase.clone()])?) { r602 = false; break 'g602; }
            }
r602 } {
                return Ok(v_reply_text.clone());
            }
        }
    }
    v_named = self::_appliance(&[v_text.clone()])?;
    if (rt::is_none(&v_named) && rt::truthy(&rt::method(&rt::g(n::G_PRONOUN), "search", &[v_text.clone()], &[])?)) {
        'l605: for x604 in rt::iter(&rt::slice(&self::recent_texts(&[v_memory.clone()])?, &V::None, &V::Int(3), &V::None)?)? {
            v_earlier = x604;
            if rt::truthy(&rt::method(&rt::g(n::G_NO_APPLIANCE), "search", &[v_earlier.clone()], &[])?) {
                continue 'l605;
            }
            v_named = self::_appliance(&[v_earlier.clone()])?;
            if !rt::is_none(&v_named) {
                break 'l605;
            }
        }
    }
    if !rt::is_none(&v_named) {
        return Ok(v_named.clone());
    }
    if { let mut r606 = false;
    'g606: for x607 in rt::iter(&v_have)? {
    let v_word = x607;
    for x608 in rt::iter(rt::k(K + 91))? {
    let v_mark = x608;
    if rt::truthy(&self::_same_word(&[v_word.clone(), v_mark.clone()])?) { r606 = true; break 'g606; }
    }
    }
r606 } {
        return Ok(rt::g(n::G_CHEAP_IDEA));
    }
    if { let mut r609 = false;
    'g609: for x610 in rt::iter(&v_have)? {
    let v_word = x610;
    for x611 in rt::iter(rt::k(K + 92))? {
    let v_mark = x611;
    if rt::truthy(&self::_same_word(&[v_word.clone(), v_mark.clone()])?) { r609 = true; break 'g609; }
    }
    }
r609 } {
        return Ok(rt::g(n::G_AHEAD_IDEA));
    }
    let w612 = self::_idea_for(&[v_have.clone()])?;
    let u612 = rt::unpack(&w612, 2)?;
    v_key = u612[0].clone();
    v_reply_text = u612[1].clone();
    if (rt::is_none(&v_reply_text) && { let mut r613 = false;
    'g613: for x614 in rt::iter(&v_have)? {
    let v_word = x614;
    for x615 in rt::iter(&rt::add(&rt::g(n::G_GUEST_WORDS), &rt::g(n::G_NICE_WORDS))?)? {
    let v_mark = x615;
    if rt::truthy(&self::_same_word(&[v_word.clone(), v_mark.clone()])?) { r613 = true; break 'g613; }
    }
    }
r613 }) {
        return Ok(rt::g(n::G_NICE_IDEA));
    }
    if rt::is_none(&v_reply_text) {
        if !{ let mut r616 = false;
        'g616: for x617 in rt::iter(&v_have)? {
        let v_word = x617;
        for x618 in rt::iter(&rt::g(n::G_PICK_WORDS))? {
        let v_mark = x618;
        if rt::truthy(&self::_same_word(&[v_word.clone(), v_mark.clone()])?) { r616 = true; break 'g616; }
        }
        }
r616 } {
            return Ok(V::None);
        }
        'l620: for x619 in rt::iter(&rt::g(n::G_IDEAS))? {
            let w621 = x619;
            let u621 = rt::unpack(&w621, 3)?;
            v_fallback_key = u621[0].clone();
            v__ = u621[1].clone();
            v_fallback = u621[2].clone();
            if !rt::truthy(&self::_already(&[v_fallback.clone(), v_memory.clone()])?) {
                return Ok(v_fallback.clone());
            }
        }
        return Ok(rt::index(&rt::index(&rt::g(n::G_IDEAS), &V::Int(0))?, &V::Int(2))?);
    }
    if rt::truthy(&self::_already(&[v_reply_text.clone(), v_memory.clone()])?) {
        'l623: for x622 in rt::iter(&rt::g(n::G_IDEAS))? {
            let w624 = x622;
            let u624 = rt::unpack(&w624, 3)?;
            v_other_key = u624[0].clone();
            v__ = u624[1].clone();
            v_other = u624[2].clone();
            if (!rt::eq(&v_other_key, &v_key) && !rt::truthy(&self::_already(&[v_other.clone(), v_memory.clone()])?)) {
                return Ok(v_other.clone());
            }
        }
    }
    return Ok(v_reply_text.clone());
}
static SIG__idea: rt::Sig = rt::Sig { name: "_idea", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _dough_sticks(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = self::_line_text(&[v_understood.clone()])?;
    if (rt::contains(&v_text, rt::k(K + 93 /* banneton */))? || rt::contains(&v_text, rt::k(K + 94 /* basket */))? || rt::contains(&v_text, rt::k(K + 95 /* brotform */))?) {
        return Ok(rt::add(&rt::g(n::G_DOUGH_STICK_LEAD), rt::k(K + 96))?);
    }
    if (rt::contains(&v_text, rt::k(K + 97 /* pastry */))? || rt::contains(&v_text, rt::k(K + 98 /* shortcrust */))? || rt::contains(&v_text, rt::k(K + 99 /* pie */))? || rt::contains(&v_text, rt::k(K + 100 /* tart */))?) {
        return Ok(rt::add(&rt::g(n::G_DOUGH_STICK_LEAD), &rt::add(rt::k(K + 101), &if rt::contains(&v_text, rt::k(K + 102 /* pin */))? { rt::k(K + 103 /*  Dust the pin as well. */).clone() } else { rt::k(K + 0 /*  */).clone() })?)?);
    }
    if (rt::contains(&v_text, rt::k(K + 104 /* hands */))? || rt::contains(&v_text, rt::k(K + 105 /* fingers */))?) {
        return Ok(rt::add(&rt::g(n::G_DOUGH_STICK_LEAD), rt::k(K + 106))?);
    }
    if (rt::contains(&v_text, rt::k(K + 102 /* pin */))? || rt::contains(&v_text, rt::k(K + 107 /* rolling */))?) {
        return Ok(rt::add(&rt::g(n::G_DOUGH_STICK_LEAD), rt::k(K + 108))?);
    }
    return Ok(rt::add(&rt::g(n::G_DOUGH_STICK_LEAD), rt::k(K + 109))?);
}
static SIG__dough_sticks: rt::Sig = rt::Sig { name: "_dough_sticks", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A waffle iron, a tray of flapjacks and a batch of scones go wrong in their own ways.
///
/// These live next to the follow-up entries because `cooking.py` is at the world's 1 MiB file
/// cap, not because they are follow-ups: each one is a first question with its own food named.
/// The baking-fault table in `cooking.py` already knows the cheesecake, the meringue and the
/// brownie; this is the same shape of answer for three more bakes.
pub fn _bake_fault_more(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_has = V::Undef;
    v_words = V::list({ let mut l625: Vec<V> = Vec::new();
    for x626 in rt::iter(&{ let o627 = rt::get(&v_understood, rt::k(K + 18 /* words */))?; if rt::truthy(&o627) { o627 } else { V::list(vec![]) } })? {
    let v_word = x626;
    l625.push(rt::lower(&rt::str(&v_word))?);
    }
l625 });
    v_has = { static SIG: rt::Sig = rt::Sig { name: "has", params: &[], positional: 0, vararg: true, kwarg: false }; let defaults = vec![]; let v_words = v_words.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_wanted = a[0].clone();
    return Ok(V::Bool({ let mut r628 = false;
    'g628: for x629 in rt::iter(&v_words)? {
    let v_word = x629;
    for x630 in rt::iter(&v_wanted)? {
    let v_want = x630;
    if rt::truthy(&self::_same_word(&[v_word.clone(), v_want.clone()])?) { r628 = true; break 'g628; }
    }
    }
r628 }));
}) };
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 110 /* waffle */).clone(), rt::k(K + 111 /* waffles */).clone()], &[])?) {
        return Ok(rt::k(K + 112).clone());
    }
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 113 /* flapjack */).clone(), rt::k(K + 114 /* flapjacks */).clone(), rt::k(K + 115 /* oat bar */).clone(), rt::k(K + 116 /* oat bars */).clone()], &[])?) {
        if rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 117 /* set */).clone(), rt::k(K + 118 /* firm */).clone(), rt::k(K + 119 /* firmed */).clone(), rt::k(K + 120 /* runny */).clone(), rt::k(K + 121 /* syrup */).clone(), rt::k(K + 122 /* sloppy */).clone(), rt::k(K + 123 /* sticky */).clone(), rt::k(K + 124 /* soggy */).clone(), rt::k(K + 125 /* soft */).clone()], &[])?) {
            return Ok(rt::k(K + 126).clone());
        }
        return Ok(rt::k(K + 127).clone());
    }
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 128 /* brownie */).clone(), rt::k(K + 129 /* brownies */).clone()], &[])?) {
        if rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 130 /* dry */).clone(), rt::k(K + 131 /* cakey */).clone(), rt::k(K + 132 /* cake-like */).clone(), rt::k(K + 133 /* crumbly */).clone(), rt::k(K + 134 /* overbaked */).clone(), rt::k(K + 134 /* overbaked */).clone(), rt::k(K + 135 /* too long */).clone(), rt::k(K + 136 /* hard */).clone(), rt::k(K + 137 /* stale */).clone()], &[])?) {
            return Ok(rt::k(K + 138).clone());
        }
        return Ok(V::None);
    }
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 139 /* scone */).clone(), rt::k(K + 140 /* scones */).clone()], &[])?) {
        return Ok(rt::k(K + 141).clone());
    }
    return Ok(V::None);
}
static SIG__bake_fault_more: rt::Sig = rt::Sig { name: "_bake_fault_more", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The oven answer for the pair the line names: a cake and a roast first, the rest after.
pub fn _two_dishes_plan(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = rt::add(&rt::add(rt::k(K + 6 /*   */), &rt::lower(&rt::str(&{ let o631 = rt::get(&{ let o633 = v_understood.clone(); if rt::truthy(&o633) { o633 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 10 /* clean */))?; if rt::truthy(&o631) { o631 } else { rt::k(K + 0 /*  */).clone() } }))?)?, rt::k(K + 6 /*   */))?;
    if (rt::contains(&v_text, rt::k(K + 142 /* cake */))? && (rt::contains(&v_text, rt::k(K + 143 /* roast */))? || { let mut r634 = false;
    'g634: for x635 in rt::iter(&rt::g(n::G__TWO_OVEN_BEEF))? {
    let v_word = x635;
    if rt::contains(&v_text, &rt::add(&rt::add(rt::k(K + 6 /*   */), &v_word)?, rt::k(K + 6 /*   */))?)? { r634 = true; break 'g634; }
    }
r634 })) {
        return Ok(rt::method(rt::k(K + 6 /*   */), "join", &[V::tuple(vec![rt::g(n::G__TWO_OVEN_CAKE), rt::g(n::G__TWO_OVEN_SPONGE)])], &[])?);
    }
    return Ok(rt::method(rt::k(K + 6 /*   */), "join", &[V::tuple(vec![rt::g(n::G__TWO_OVEN_HEAD), rt::g(n::G__TWO_OVEN_GAP), rt::g(n::G__TWO_OVEN_CAKE), rt::g(n::G__TWO_OVEN_SPONGE)])], &[])?);
}
static SIG__two_dishes_plan: rt::Sig = rt::Sig { name: "_two_dishes_plan", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line starts with the definition ask, not with banter and then the topic.
pub fn _opens_with_the_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_head = V::Undef;
    v_words = rt::split(&rt::method(&v_said, "strip", &[rt::k(K + 144 /*  .!?, */).clone()], &[])?)?;
    'l637: for x636 in rt::iter(&rt::b(B::sorted, &[rt::g(n::G_DISH_WHAT_LEAD)], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
        v_lead = x636;
        if !rt::truthy(&v_lead) {
            continue 'l637;
        }
        if rt::eq(&rt::slice(&v_words, &V::None, &V::int(rt::len(&rt::split(&v_lead)?)?), &V::None)?, &rt::split(&v_lead)?) {
            v_words = rt::slice(&v_words, &V::int(rt::len(&rt::split(&v_lead)?)?), &V::None, &V::None)?;
            break 'l637;
        }
    }
    v_head = rt::method(rt::k(K + 6 /*   */), "join", &[rt::slice(&v_words, &V::None, &V::Int(3), &V::None)?], &[])?;
    return Ok(V::Bool({ let mut r638 = false;
    'g638: for x639 in rt::iter(&rt::g(n::G_DISH_WHAT_ASKS))? {
    let v_ask = x639;
    if rt::truthy(&rt::method(&v_head, "startswith", &[v_ask.clone()], &[])?) { r638 = true; break 'g638; }
    }
r638 }));
}
static SIG__opens_with_the_ask: rt::Sig = rt::Sig { name: "_opens_with_the_ask", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// True when the row's only names are bare family words with another word in front of them.
pub fn _qualified_bare_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_row = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_names = V::Undef;
    let mut v_name = V::Undef;
    let mut v_noun = V::Undef;
    let mut v_head = V::Undef;
    let mut v__ = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_before = V::Undef;
    let mut v_after = V::Undef;
    v_names = V::list({ let mut l640: Vec<V> = Vec::new();
    for x641 in rt::iter(&rt::index(&v_row, &V::Int(1))?)? {
    let v_name = x641;
    if !rt::contains(&v_said, &v_name)? { continue; }
    l640.push(v_name.clone());
    }
l640 });
    if (!rt::truthy(&v_names) || { let mut r642 = false;
    'g642: for x643 in rt::iter(&v_names)? {
    let v_name = x643;
    if !rt::contains(&rt::g(n::G_DISH_BARE_NAMES), &v_name)? { r642 = true; break 'g642; }
    }
r642 }) {
        return Ok(V::Bool(false));
    }
    'l645: for x644 in rt::iter(&v_names)? {
        v_name = x644;
        v_noun = rt::index(&rt::split(&v_name)?, &V::Int(-1))?;
        let w646 = rt::method(&v_said, "partition", &[rt::rem(rt::k(K + 145 /*  %s  */), &v_noun)?], &[])?;
        let u646 = rt::unpack(&w646, 3)?;
        v_head = u646[0].clone();
        v__ = u646[1].clone();
        v_tail = u646[2].clone();
        v_before = rt::split(&v_head)?;
        if (rt::truthy(&v_before) && !rt::contains(rt::k(K + 146), &rt::index(&v_before, &V::Int(-1))?)?) {
            return Ok(V::Bool(true));
        }
        v_after = rt::split(&v_tail)?;
        if (rt::truthy(&v_after) && !rt::contains(rt::k(K + 147), &rt::index(&v_after, &V::Int(0))?)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__qualified_bare_word: rt::Sig = rt::Sig { name: "_qualified_bare_word", params: &["row", "said"], positional: 2, vararg: false, kwarg: false };

/// The dish the line names, longest name first, or None when it names none of them.
pub fn _what_is_a_dish(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    let mut v_top = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o650 = rt::get(&{ let o652 = v_understood.clone(); if rt::truthy(&o652) { o652 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 10 /* clean */))?; if rt::truthy(&o650) { o650 } else { rt::method(rt::k(K + 6 /*   */), "join", &[{ let o647 = rt::get(&{ let o649 = v_understood.clone(); if rt::truthy(&o649) { o649 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 18 /* words */))?; if rt::truthy(&o647) { o647 } else { rt::k(K + 12).clone() } }], &[])? } }))?;
    if !rt::truthy(&self::_opens_with_the_ask(&[v_said.clone()])?) {
        return Ok(V::None);
    }
    v_said = rt::rem(rt::k(K + 145 /*  %s  */), &v_said)?;
    v_found = V::list({ let mut l653: Vec<V> = Vec::new();
    for x654 in rt::iter(&rt::g(n::G_DISH_WHAT))? {
    let v_row = x654;
    if !{ let mut r655 = false;
    'g655: for x656 in rt::iter(&rt::index(&v_row, &V::Int(1))?)? {
    let v_name = x656;
    if rt::contains(&v_said, &rt::rem(rt::k(K + 145 /*  %s  */), &v_name)?)? { r655 = true; break 'g655; }
    }
r655 } { continue; }
    l653.push(v_row.clone());
    }
l653 });
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    v_found = V::list({ let mut l657: Vec<V> = Vec::new();
    for x658 in rt::iter(&v_found)? {
    let v_row = x658;
    if !!rt::truthy(&self::_qualified_bare_word(&[v_row.clone(), v_said.clone()])?) { continue; }
    l657.push(v_row.clone());
    }
l657 });
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    let _ = rt::method(&v_found, "sort", &[], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["row"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_row = a[0].clone();
    Ok(rt::b(B::max, &[rt::generator({ let mut l659: Vec<V> = Vec::new();
    for x660 in rt::iter(&rt::index(&v_row, &V::Int(1))?)? {
    let v_name = x660;
    l659.push(V::int(rt::len(&v_name)?));
    }
l659 })], &[])?)
}) }), ("reverse", V::Bool(true))])?;
    v_top = rt::rem(rt::k(K + 145 /*  %s  */), &rt::b(B::max, &[rt::index(&rt::index(&v_found, &V::Int(0))?, &V::Int(1))?], &[("key", V::Builtin(B::len))])?)?;
    v_found = rt::add(&V::list(vec![rt::index(&v_found, &V::Int(0))?]), &V::list({ let mut l661: Vec<V> = Vec::new();
    for x662 in rt::iter(&rt::slice(&v_found, &V::Int(1), &V::None, &V::None)?)? {
    let v_row = x662;
    if !!{ let mut r663 = false;
    'g663: for x664 in rt::iter(&rt::index(&v_row, &V::Int(1))?)? {
    let v_name = x664;
    if rt::contains(&v_top, &rt::rem(rt::k(K + 145 /*  %s  */), &v_name)?)? { r663 = true; break 'g663; }
    }
r663 } { continue; }
    l661.push(v_row.clone());
    }
l661 }))?;
    if rt::gt(&V::int(rt::len(&v_found)?), &V::Int(1))? {
        return Ok(rt::rem(rt::k(K + 148 /* %s Or the other way round: %s */), &V::tuple(vec![rt::index(&rt::index(&v_found, &V::Int(0))?, &V::Int(2))?, rt::index(&rt::index(&v_found, &V::Int(1))?, &V::Int(2))?]))?);
    }
    return Ok(rt::index(&rt::index(&v_found, &V::Int(0))?, &V::Int(2))?);
}
static SIG__what_is_a_dish: rt::Sig = rt::Sig { name: "_what_is_a_dish", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_CAKE_AVOID, rt::import_from(crate::knowledge::cakes::ID, "CAKE_AVOID")?);
    rt::gset(n::G_CAKE_EGGS_AVOID, rt::import_from(crate::knowledge::cakes::ID, "CAKE_EGGS_AVOID")?);
    rt::gset(n::G_CAKE_EGGS_KEY, rt::import_from(crate::knowledge::cakes::ID, "CAKE_EGGS_KEY")?);
    rt::gset(n::G_CAKE_KEY, rt::import_from(crate::knowledge::cakes::ID, "CAKE_KEY")?);
    rt::gset(n::G__cake_eggs, rt::import_from(crate::knowledge::cakes::ID, "cake_eggs")?);
    rt::gset(n::G__cake_plan, rt::import_from(crate::knowledge::cakes::ID, "cake_plan")?);
    rt::gset(n::G_not_a_mark_on_a_thing, rt::import_from(crate::knowledge::cleaning::ID, "not_a_mark_on_a_thing")?);
    rt::gset(n::G_DAY_WORDS, rt::import_from(crate::knowledge::lookup::ID, "DAY_WORDS")?);
    rt::gset(n::G_MIN_TYPO_LENGTH, rt::import_from(crate::knowledge::lookup::ID, "MIN_TYPO_LENGTH")?);
    rt::gset(n::G__engine_reads, rt::import_from(crate::knowledge::lookup::ID, "_engine_reads")?);
    rt::gset(n::G__one_edit, rt::import_from(crate::knowledge::lookup::ID, "_one_edit")?);
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_tokens, rt::import_from(crate::knowledge::lookup::ID, "tokens")?);
    rt::gset(n::G_not_a_present, rt::import_from(crate::knowledge::shopping::ID, "not_a_present")?);
    rt::gset(n::G_reading, rt::import_from(crate::understanding::ID, "topics")?);
    rt::gset(n::G_DISH_WORDS, rt::k(K + 149).clone());
    rt::gset(n::G_VEG_WORDS, rt::k(K + 150).clone());
    rt::gset(n::G_PLANS, rt::k(K + 151).clone());
    rt::gset(n::G_READY_NOTES, rt::k(K + 152).clone());
    rt::gset(n::G_READY_NAMES, rt::b(B::tuple, &[rt::b(B::sorted, &[V::set({ let mut t665 = rt::Set::default();
    for x666 in rt::iter(&rt::method(&rt::g_checked(n::G_READY_NOTES, "READY_NOTES")?, "values", &[], &[])?)? {
    let u667 = rt::unpack(&x666, 2)?;
    let v_names = u667[0].clone();
    let v__ = u667[1].clone();
    for x668 in rt::iter(&v_names)? {
    let v_name = x668;
    let y665 = v_name.clone();
    rt::set_put(&mut t665, y665)?;
    }
    }
t665 })], &[])?], &[])?);
    rt::gset(n::G__ready_food, rt::def(&SIG__ready_food, vec![], self::_ready_food));
    rt::gset(n::G__ready_note, rt::def(&SIG__ready_note, vec![], self::_ready_note));
    rt::gset(n::G_SIDES, rt::k(K + 153).clone());
    rt::gset(n::G_SIDE_WORDS, rt::k(K + 154).clone());
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_ASK_KINDS, rt::k(K + 155).clone());
    rt::gset(n::G__phrase_in, rt::def(&SIG__phrase_in, vec![], self::_phrase_in));
    rt::gset(n::G_CUT_OFF, rt::k(K + 156).clone());
    rt::gset(n::G__one_slip, rt::def(&SIG__one_slip, vec![], self::_one_slip));
    rt::gset(n::G__a_cut, rt::def(&SIG__a_cut, vec![], self::_a_cut));
    rt::gset(n::G__same_word, rt::def(&SIG__same_word, vec![], self::_same_word));
    rt::gset(n::G__slip_of, rt::def(&SIG__slip_of, vec![], self::_slip_of));
    rt::gset(n::G__A_MADE_DISH, rt::k(K + 157).clone());
    rt::gset(n::G__a_made_dish, rt::def(&SIG__a_made_dish, vec![], self::_a_made_dish));
    rt::gset(n::G__RULE_OUT, rt::const_set(rt::k(K + 158), true));
    rt::gset(n::G__RULE_OUT_FILLER, rt::const_set(rt::k(K + 159), true));
    rt::gset(n::G__INGREDIENT_AFTER, rt::const_set(rt::k(K + 160), true));
    rt::gset(n::G__ruled_out_near, rt::def(&SIG__ruled_out_near, vec![V::Undef, V::Undef, V::Int(1)], self::_ruled_out_near));
    rt::gset(n::G_not_ruled_out, rt::def(&SIG_not_ruled_out, vec![], self::not_ruled_out));
    rt::gset(n::G__ruled_out_spans, rt::def(&SIG__ruled_out_spans, vec![], self::_ruled_out_spans));
    rt::gset(n::G_dishes_ruled_out, rt::def(&SIG_dishes_ruled_out, vec![], self::dishes_ruled_out));
    rt::gset(n::G__named, rt::def(&SIG__named, vec![], self::_named));
    rt::gset(n::G__PLAN_MARKER, rt::k(K + 161).clone());
    rt::gset(n::G__IDEA_ASK, rt::k(K + 162).clone());
    rt::gset(n::G_a_dish_is_already_the_plan, rt::def(&SIG_a_dish_is_already_the_plan, vec![], self::a_dish_is_already_the_plan));
    rt::gset(n::G_dish_in, rt::def(&SIG_dish_in, vec![], self::dish_in));
    rt::gset(n::G_PART_OF, rt::k(K + 163).clone());
    rt::gset(n::G_IMPLIED_ASKS, rt::k(K + 164).clone());
    rt::gset(n::G_PART_NOT, rt::k(K + 165).clone());
    rt::gset(n::G_implied_dish, rt::def(&SIG_implied_dish, vec![], self::implied_dish));
    rt::gset(n::G__line_text, rt::def(&SIG__line_text, vec![], self::_line_text));
    rt::gset(n::G_side_in, rt::def(&SIG_side_in, vec![], self::side_in));
    rt::gset(n::G_recent_texts, rt::def(&SIG_recent_texts, vec![], self::recent_texts));
    rt::gset(n::G_dish_for, rt::def(&SIG_dish_for, vec![], self::dish_for));
    rt::gset(n::G__STARCH, rt::k(K + 166).clone());
    rt::gset(n::G__POT, rt::k(K + 167).clone());
    rt::gset(n::G__heavy, rt::def(&SIG__heavy, vec![], self::_heavy));
    rt::gset(n::G__GLUE, rt::k(K + 168).clone());
    rt::gset(n::G__MUSHY_WORDS, rt::k(K + 169).clone());
    rt::gset(n::G__MUSHY_FIX, rt::k(K + 170).clone());
    rt::gset(n::G__gluey, rt::def(&SIG__gluey, vec![], self::_gluey));
    rt::gset(n::G__TOUGH_BAKE, rt::k(K + 171).clone());
    rt::gset(n::G__DRY_BAKE, rt::k(K + 172).clone());
    rt::gset(n::G__GRAINY, rt::k(K + 173).clone());
    rt::gset(n::G__GRAINY_FIX, rt::k(K + 174).clone());
    rt::gset(n::G__fault_groups, rt::def(&SIG__fault_groups, vec![], self::_fault_groups));
    rt::gset(n::G__grainy, rt::def(&SIG__grainy, vec![], self::_grainy));
    rt::gset(n::G__LUMPY, rt::k(K + 175).clone());
    rt::gset(n::G__LUMPY_FIX, rt::k(K + 176).clone());
    rt::gset(n::G__lumpy, rt::def(&SIG__lumpy, vec![], self::_lumpy));
    rt::gset(n::G_PROBLEMS, { let mut d669 = rt::Dict::default();
rt::dict_put(&mut d669, rt::k(K + 177 /* grainy */).clone(), V::tuple(vec![rt::k(K + 178).clone(), rt::g(n::G__grainy), rt::k(K + 179).clone()]))?;
rt::dict_put(&mut d669, rt::k(K + 180 /* lumpy */).clone(), V::tuple(vec![rt::k(K + 181).clone(), rt::g(n::G__lumpy), V::dict(rt::Dict::default())]))?;
rt::dict_put(&mut d669, rt::k(K + 130 /* dry */).clone(), V::tuple(vec![rt::k(K + 182).clone(), rt::k(K + 183).clone(), { let mut d671 = rt::Dict::default();
rt::dict_put(&mut d671, rt::k(K + 184 /* roast-chicken */).clone(), rt::k(K + 185).clone())?;
rt::dict_put(&mut d671, rt::k(K + 186 /* chicken-thighs */).clone(), rt::k(K + 187).clone())?;
rt::dict_put(&mut d671, rt::k(K + 188 /* chicken-breast */).clone(), rt::k(K + 189).clone())?;
rt::dict_put(&mut d671, rt::k(K + 190 /* salmon */).clone(), rt::k(K + 191).clone())?;
rt::dict_put(&mut d671, rt::k(K + 142 /* cake */).clone(), rt::k(K + 192).clone())?;
rt::dict_put(&mut d671, rt::k(K + 193 /* sausages */).clone(), rt::k(K + 194).clone())?;
rt::dict_update(&mut d671, &{ let mut d672 = rt::Dict::default();
    for x673 in rt::iter(rt::k(K + 195))? {
    let v_bake = x673;
    let (a672, b672) = (v_bake.clone(), rt::g_checked(n::G__DRY_BAKE, "_DRY_BAKE")?);
    rt::dict_put(&mut d672, a672, b672)?;
    }
V::dict(d672) })?;
V::dict(d671) }]))?;
rt::dict_put(&mut d669, rt::k(K + 196 /* tough */).clone(), V::tuple(vec![rt::k(K + 197).clone(), rt::k(K + 198).clone(), { let mut d674 = rt::Dict::default();
rt::dict_put(&mut d674, rt::k(K + 199 /* steak */).clone(), rt::k(K + 200).clone())?;
rt::dict_put(&mut d674, rt::k(K + 184 /* roast-chicken */).clone(), rt::k(K + 201).clone())?;
rt::dict_put(&mut d674, rt::k(K + 202 /* stew */).clone(), rt::k(K + 203).clone())?;
rt::dict_update(&mut d674, &{ let mut d675 = rt::Dict::default();
    for x676 in rt::iter(rt::k(K + 204))? {
    let v_bake = x676;
    let (a675, b675) = (v_bake.clone(), rt::g_checked(n::G__TOUGH_BAKE, "_TOUGH_BAKE")?);
    rt::dict_put(&mut d675, a675, b675)?;
    }
V::dict(d675) })?;
V::dict(d674) }]))?;
rt::dict_put(&mut d669, rt::k(K + 124 /* soggy */).clone(), rt::k(K + 205).clone())?;
rt::dict_put(&mut d669, rt::k(K + 206 /* dense */).clone(), V::tuple(vec![rt::k(K + 207).clone(), rt::g(n::G__heavy), rt::k(K + 208).clone()]))?;
rt::dict_put(&mut d669, rt::k(K + 209 /* bland */).clone(), rt::k(K + 210).clone())?;
rt::dict_put(&mut d669, rt::k(K + 123 /* sticky */).clone(), V::tuple(vec![rt::k(K + 211).clone(), rt::g(n::G__gluey), rt::k(K + 212).clone()]))?;
rt::dict_put(&mut d669, rt::k(K + 213 /* watery */).clone(), rt::k(K + 214).clone())?;
V::dict(d669) });
    rt::gset(n::G_VEG_FAMILIES, rt::k(K + 215).clone());
    rt::gset(n::G_VEG_NAMES, rt::add(&V::tuple({ let mut l677: Vec<V> = Vec::new();
    for x678 in rt::iter(&rt::g_checked(n::G_VEG_FAMILIES, "VEG_FAMILIES")?)? {
    let u679 = rt::unpack(&x678, 2)?;
    let v_names = u679[0].clone();
    let v__fix = u679[1].clone();
    for x680 in rt::iter(&v_names)? {
    let v_name = x680;
    l677.push(v_name.clone());
    }
    }
l677 }), rt::k(K + 216))?);
    rt::gset(n::G_VEG_FAULTS, rt::k(K + 217).clone());
    rt::gset(n::G__veg_fix, rt::def(&SIG__veg_fix, vec![], self::_veg_fix));
    rt::gset(n::G__SINK_VERBS, rt::k(K + 218).clone());
    rt::gset(n::G__SINK_AS_A_BAKE, rt::k(K + 219).clone());
    rt::gset(n::G__a_sink_is_a_bake, rt::def(&SIG__a_sink_is_a_bake, vec![], self::_a_sink_is_a_bake));
    rt::gset(n::G__PLAN_THAT_MIGHT_BE_RUINED, rt::pattern(rt::k(K + 220), &V::Int(2))?);
    rt::gset(n::G__ASKED_ABOUT_THE_FAULT, rt::pattern(rt::k(K + 221), &V::Int(2))?);
    rt::gset(n::G_a_plan_that_might_be_ruined, rt::def(&SIG_a_plan_that_might_be_ruined, vec![], self::a_plan_that_might_be_ruined));
    rt::gset(n::G_problem_in, rt::def(&SIG_problem_in, vec![], self::problem_in));
    Ok(())
}

fn init_2() -> R<()> {
    rt::gset(n::G_FOOD_WORDS, rt::k(K + 222).clone());
    rt::gset(n::G__A_STATE_VERB, rt::pattern(rt::k(K + 223), &V::Int(2))?);
    rt::gset(n::G_NOT_THE_FOOD, rt::b(B::frozenset, &[rt::split(rt::k(K + 224))?], &[])?);
    rt::gset(n::G__STANDS_FOR_IT, rt::b(B::frozenset, &[rt::split(rt::k(K + 225 /* it its they them this that these those one ones */))?], &[])?);
    rt::gset(n::G__the_subject_of_the_state, rt::def(&SIG__the_subject_of_the_state, vec![], self::_the_subject_of_the_state));
    rt::gset(n::G__the_state_is_about_the_food, rt::def(&SIG__the_state_is_about_the_food, vec![], self::_the_state_is_about_the_food));
    rt::gset(n::G__names_food, rt::def(&SIG__names_food, vec![], self::_names_food));
    rt::gset(n::G__COOK_PHRASES, rt::k(K + 226).clone());
    rt::gset(n::G_cook_ask, rt::def(&SIG_cook_ask, vec![], self::cook_ask));
    rt::gset(n::G__problem, rt::def(&SIG__problem, vec![], self::_problem));
    rt::gset(n::G_PLAIN, rt::const_set(rt::k(K + 227), false));
    rt::gset(n::G_PART, rt::const_set(rt::k(K + 228), true));
    rt::gset(n::G_DONE_ASK, rt::pattern(rt::k(K + 229), &V::Int(2))?);
    rt::gset(n::G_DONE_VERB_ASK, rt::pattern(rt::k(K + 230), &V::Int(2))?);
    rt::gset(n::G_DONE_POSSESSIVE, rt::k(K + 231).clone());
    rt::gset(n::G_DONE_WORD, rt::k(K + 232).clone());
    rt::gset(n::G__ASK_NOISE, rt::b(B::frozenset, &[rt::split(rt::k(K + 233))?], &[])?);
    rt::gset(n::G__GENERIC_SUBJECT, rt::b(B::frozenset, &[rt::split(rt::k(K + 234))?], &[])?);
    rt::gset(n::G__ANY_FOOD, V::None);
    rt::gset(n::G__any_food, rt::def(&SIG__any_food, vec![], self::_any_food));
    rt::gset(n::G__asks_doneness, rt::def(&SIG__asks_doneness, vec![], self::_asks_doneness));
    rt::gset(n::G_MAKING_A_FAULT, rt::pattern(rt::k(K + 235), &V::Int(2))?);
    rt::gset(n::G_ask_kind, rt::def(&SIG_ask_kind, vec![], self::ask_kind));
    rt::gset(n::G_KEEP_ASK, rt::pattern(rt::k(K + 236), &V::Int(2))?);
    rt::gset(n::G_TIME_IN_ANSWER, rt::pattern(rt::k(K + 237 /* \\b(\\d{1,3})\\s*(?:to\\s*\\d{1,3}\\s*)?(minute|hour) */), &V::Int(2))?);
    rt::gset(n::G_KEEPING_LEAD, rt::k(K + 238).clone());
    rt::gset(n::G__first_minutes, rt::def(&SIG__first_minutes, vec![], self::_first_minutes));
    rt::gset(n::G__last_answer_said, rt::def(&SIG__last_answer_said, vec![], self::_last_answer_said));
    rt::gset(n::G__plan_contradicts_the_last_answer, rt::def(&SIG__plan_contradicts_the_last_answer, vec![], self::_plan_contradicts_the_last_answer));
    rt::gset(n::G_PART_WORDS, rt::k(K + 239).clone());
    rt::gset(n::G_PART_BACKREF, rt::k(K + 240).clone());
    rt::gset(n::G__parts_in, rt::def(&SIG__parts_in, vec![], self::_parts_in));
    rt::gset(n::G__answering_line, rt::def(&SIG__answering_line, vec![], self::_answering_line));
    rt::gset(n::G__same_answer_but_a_new_part, rt::def(&SIG__same_answer_but_a_new_part, vec![], self::_same_answer_but_a_new_part));
    rt::gset(n::G__dish_named_in_the_line, rt::def(&SIG__dish_named_in_the_line, vec![], self::_dish_named_in_the_line));
    rt::gset(n::G__NAMES_A_SAUCE, rt::pattern(rt::k(K + 241), &V::Int(2))?);
    rt::gset(n::G_reply, rt::def(&SIG_reply, vec![], self::reply));
    rt::gset(n::G__part_ahead, rt::def(&SIG__part_ahead, vec![], self::_part_ahead));
    rt::gset(n::G__KEEP_BUT_COOKING, rt::k(K + 242).clone());
    rt::gset(n::G__KEEP_ASK, rt::pattern(rt::k(K + 243), &V::Int(0))?);
    rt::gset(n::G__is_a_keeping_line, rt::def(&SIG__is_a_keeping_line, vec![], self::_is_a_keeping_line));
    rt::gset(n::G_PERSON_STATE, rt::pattern(rt::k(K + 244), &V::Int(2))?);
    rt::gset(n::G_PERSON_REST, rt::pattern(rt::k(K + 245), &V::Int(2))?);
    rt::gset(n::G_BODY_TEMPERATURE, rt::pattern(rt::k(K + 246), &V::Int(2))?);
    rt::gset(n::G__about_a_person, rt::def(&SIG__about_a_person, vec![], self::_about_a_person));
    rt::gset(n::G_RAW_WORDS, rt::k(K + 247).clone());
    rt::gset(n::G__raw_in_flight, rt::def(&SIG__raw_in_flight, vec![], self::_raw_in_flight));
    rt::gset(n::G__follow_up, rt::def(&SIG__follow_up, vec![], self::_follow_up));
    rt::gset(n::G_follow_up, rt::def(&SIG_follow_up, vec![], self::follow_up));
    rt::gset(n::G_PLAN_NAMES, rt::b(B::tuple, &[rt::b(B::sorted, &[V::set({ let mut t681 = rt::Set::default();
    for x682 in rt::iter(&rt::method(&rt::g_checked(n::G_PLANS, "PLANS")?, "values", &[], &[])?)? {
    let v_plan = x682;
    for x683 in rt::iter(&rt::method(&v_plan, "get", &[rt::k(K + 11 /* names */).clone(), rt::k(K + 12).clone()], &[])?)? {
    let v_group = x683;
    for x684 in rt::iter(&v_group)? {
    let v_name = x684;
    let y681 = v_name.clone();
    rt::set_put(&mut t681, y681)?;
    }
    }
    }
t681 })], &[])?], &[])?);
    rt::gset(n::G_COOKING_WORDS, rt::add(&rt::add(&rt::add(rt::k(K + 248), &rt::g_checked(n::G_FOOD_WORDS, "FOOD_WORDS")?)?, &rt::g_checked(n::G_DISH_WORDS, "DISH_WORDS")?)?, &rt::g_checked(n::G_PLAN_NAMES, "PLAN_NAMES")?)?);
    rt::gset(n::G__temp_asks, rt::def(&SIG__temp_asks, vec![], self::_temp_asks));
    rt::gset(n::G__RECIPE_CARDS, rt::k(K + 249).clone());
    rt::gset(n::G__the_heat, rt::def(&SIG__the_heat, vec![], self::_the_heat));
    rt::gset(n::G__asks, rt::def(&SIG__asks, vec![], self::_asks));
    rt::gset(n::G_ASK_OPENERS, rt::k(K + 250).clone());
    rt::gset(n::G_ASK_PHRASES, rt::k(K + 251).clone());
    rt::gset(n::G_USE_UP_PHRASES, rt::k(K + 252).clone());
    rt::gset(n::G__asking_for_a_side, rt::def(&SIG__asking_for_a_side, vec![], self::_asking_for_a_side));
    rt::gset(n::G_PLAN_NAMES_LONGEST, rt::b(B::tuple, &[rt::b(B::sorted, &[V::list({ let mut l685: Vec<V> = Vec::new();
    for x686 in rt::iter(&rt::g_checked(n::G_PLAN_NAMES, "PLAN_NAMES")?)? {
    let v_name = x686;
    if !!rt::contains(rt::k(K + 66), &rt::index(&rt::split(&v_name)?, &V::Int(0))?)? { continue; }
    l685.push(v_name.clone());
    }
l685 })], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["name"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_name = a[0].clone();
    Ok(V::tuple(vec![rt::neg(&V::int(rt::len(&rt::split(&v_name)?)?))?, v_name.clone()]))
}) })])?], &[])?);
    rt::gset(n::G_WHEN_WORDS, rt::k(K + 253).clone());
    rt::gset(n::G_START_WORDS, V::tuple(vec![rt::k(K + 254).clone(), rt::add(&rt::g_checked(n::G_PLAN_NAMES_LONGEST, "PLAN_NAMES_LONGEST")?, rt::k(K + 255))?]));
    rt::gset(n::G_PERSON_START, rt::pattern(rt::k(K + 256 /* \\b(i'?m|i am|we'?re|we are)\\b */), &V::Int(0))?);
    rt::gset(n::G_DELIBERATING_START, rt::pattern(rt::k(K + 257), &V::Int(0))?);
    rt::gset(n::G__start, rt::def(&SIG__start, vec![], self::_start));
    rt::gset(n::G__their_diet_refuses, rt::def(&SIG__their_diet_refuses, vec![], self::_their_diet_refuses));
    rt::gset(n::G__start_sentence, rt::def(&SIG__start_sentence, vec![], self::_start_sentence));
    rt::gset(n::G_STARTED_PARTS, rt::k(K + 258).clone());
    rt::gset(n::G_STAGE_PARTS, rt::k(K + 259).clone());
    rt::gset(n::G_ASK_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 260))?], &[])?);
    rt::gset(n::G__asks_about_another_thing, rt::def(&SIG__asks_about_another_thing, vec![], self::_asks_about_another_thing));
    rt::gset(n::G_announced_part, rt::def(&SIG_announced_part, vec![], self::announced_part));
    rt::gset(n::G_SIDE_METHOD, rt::k(K + 261).clone());
    rt::gset(n::G_GOES_WITH, rt::k(K + 262).clone());
    rt::gset(n::G_GOES_WITH_SHAPE, rt::pattern(rt::k(K + 263), &V::Int(0))?);
    rt::gset(n::G__asking_to_pair, rt::def(&SIG__asking_to_pair, vec![], self::_asking_to_pair));
    rt::gset(n::G_PAIRING_FOODS, rt::k(K + 264).clone());
    rt::gset(n::G_PAIRING_RICH, rt::k(K + 265).clone());
    rt::gset(n::G_PAIRING_PLAIN, rt::k(K + 266).clone());
    rt::gset(n::G_PAIRING_LEAN, rt::k(K + 267).clone());
    rt::gset(n::G_RICH_FOODS, rt::k(K + 268).clone());
    rt::gset(n::G_PLAIN_FOODS, rt::k(K + 269).clone());
    rt::gset(n::G__names_any, rt::def(&SIG__names_any, vec![], self::_names_any));
    rt::gset(n::G_asks_for_a_side_of_a_food, rt::def(&SIG_asks_for_a_side_of_a_food, vec![], self::asks_for_a_side_of_a_food));
    rt::gset(n::G_general_sides, rt::def(&SIG_general_sides, vec![], self::general_sides));
    rt::gset(n::G_COLOUR_CHOICE, rt::pattern(rt::k(K + 270), &V::Int(2))?);
    rt::gset(n::G__CHOICE_FRAME, rt::pattern(rt::k(K + 271), &V::Int(2))?);
    rt::gset(n::G_a_colour_choice, rt::def(&SIG_a_colour_choice, vec![], self::a_colour_choice));
    rt::gset(n::G__sides, rt::def(&SIG__sides, vec![], self::_sides));
    rt::gset(n::G_IDEAS, rt::k(K + 272).clone());
    rt::gset(n::G_TRAY_IDEA, rt::k(K + 273).clone());
    rt::gset(n::G_APPLIANCE_IDEAS, V::tuple(vec![rt::k(K + 274).clone(), rt::k(K + 275).clone(), V::tuple(vec![rt::k(K + 276).clone(), rt::g_checked(n::G_TRAY_IDEA, "TRAY_IDEA")?])]));
    rt::gset(n::G_VEGAN_IDEA, rt::k(K + 277).clone());
    rt::gset(n::G_VEGGIE_IDEA, rt::k(K + 278).clone());
    rt::gset(n::G_VEGGIE_SWAP_IDEA, rt::k(K + 279).clone());
    rt::gset(n::G_VEGAN_SWAP_IDEA, rt::k(K + 280).clone());
    rt::gset(n::G_OVEN_WORD, rt::pattern(rt::k(K + 281 /* \\boven\\b */), &V::Int(2))?);
    rt::gset(n::G_NICE_IDEA, rt::k(K + 282).clone());
    rt::gset(n::G_COMPARE_IDEAS, rt::k(K + 283).clone());
    rt::gset(n::G_KIDS_IDEA, rt::k(K + 284).clone());
    rt::gset(n::G_CHEAP_IDEA, rt::k(K + 285).clone());
    rt::gset(n::G_AHEAD_IDEA, rt::k(K + 286).clone());
    rt::gset(n::G__BIRDS, rt::k(K + 287).clone());
    rt::gset(n::G__RED_MEAT, rt::k(K + 288).clone());
    Ok(())
}

fn init_3() -> R<()> {
    rt::gset(n::G__another_meat, rt::def(&SIG__another_meat, vec![], self::_another_meat));
    rt::gset(n::G_SUBSTITUTES, rt::k(K + 289).clone());
    rt::gset(n::G_DISLIKED, rt::k(K + 290).clone());
    rt::gset(n::G_DISLIKE_SHAPES, rt::k(K + 291).clone());
    rt::gset(n::G_OUT_OF_CUE, rt::pattern(rt::k(K + 292), &V::Int(2))?);
    rt::gset(n::G_KITCHEN_SWAP, rt::k(K + 293).clone());
    rt::gset(n::G_WASTE_WORDS, rt::k(K + 294).clone());
    rt::gset(n::G_FOOD_TAIL_OK, rt::k(K + 295).clone());
    rt::gset(n::G_HOW_WORDS, rt::pattern(rt::k(K + 296), &V::Int(2))?);
    rt::gset(n::G_GENERIC_SWAP, rt::k(K + 297).clone());
    rt::gset(n::G_CUPBOARD, rt::pattern(rt::k(K + 298), &V::Int(2))?);
    rt::gset(n::G__foods_named, rt::def(&SIG__foods_named, vec![], self::_foods_named));
    rt::gset(n::G_HAVE_WORDS, rt::pattern(rt::k(K + 299), &V::Int(2))?);
    rt::gset(n::G__states_what_they_have, rt::def(&SIG__states_what_they_have, vec![], self::_states_what_they_have));
    rt::gset(n::G__dish_in_flight, rt::def(&SIG__dish_in_flight, vec![], self::_dish_in_flight));
    rt::gset(n::G_SAID_DISLIKE, rt::k(K + 300).clone());
    rt::gset(n::G__said_dislike, rt::def(&SIG__said_dislike, vec![], self::_said_dislike));
    rt::gset(n::G_DINNER_ASK, rt::k(K + 301).clone());
    rt::gset(n::G__asks_for_a_dinner, rt::def(&SIG__asks_for_a_dinner, vec![], self::_asks_for_a_dinner));
    rt::gset(n::G_OTHER_PEOPLE, rt::k(K + 302).clone());
    rt::gset(n::G_SAID_DISLIKE_OTHER, rt::k(K + 303).clone());
    rt::gset(n::G__somebody_else_refuses, rt::def(&SIG__somebody_else_refuses, vec![], self::_somebody_else_refuses));
    rt::gset(n::G_LIKING, rt::k(K + 304).clone());
    rt::gset(n::G__two_tastes, rt::def(&SIG__two_tastes, vec![], self::_two_tastes));
    rt::gset(n::G_DIET_FAMILIES, rt::k(K + 305).clone());
    rt::gset(n::G__a_diet_family, rt::def(&SIG__a_diet_family, vec![], self::_a_diet_family));
    rt::gset(n::G_EATING_REFUSALS, rt::k(K + 306).clone());
    rt::gset(n::G__disliked_food, rt::def(&SIG__disliked_food, vec![], self::_disliked_food));
    rt::gset(n::G_SHORTAGE_MARKERS, rt::k(K + 307).clone());
    rt::gset(n::G_DISLIKE_VERBS, V::tuple({ let mut l687: Vec<V> = Vec::new();
    for x688 in rt::iter(&rt::g_checked(n::G_DISLIKE_SHAPES, "DISLIKE_SHAPES")?)? {
    let v_shape = x688;
    if !!rt::eq_str(&v_shape, "no") { continue; }
    l687.push(v_shape.clone());
    }
l687 }));
    rt::gset(n::G_PERSON_DISLIKE, rt::k(K + 309).clone());
    rt::gset(n::G_OWN_DISLIKE, rt::k(K + 310).clone());
    rt::gset(n::G_OTHER_PEOPLE, rt::k(K + 311).clone());
    rt::gset(n::G__someone_elses_dislike, rt::def(&SIG__someone_elses_dislike, vec![], self::_someone_elses_dislike));
    rt::gset(n::G__a_shortage_the_swap_table_answers, rt::def(&SIG__a_shortage_the_swap_table_answers, vec![], self::_a_shortage_the_swap_table_answers));
    rt::gset(n::G_A_CHILD, rt::b(B::frozenset, &[rt::k(K + 312).clone()], &[])?);
    rt::gset(n::G_COOK_ASK_WORDS, rt::b(B::frozenset, &[rt::k(K + 313).clone()], &[])?);
    rt::gset(n::G_EATING_REFUSAL, rt::k(K + 314).clone());
    rt::gset(n::G__a_child_who_will_not_eat, rt::def(&SIG__a_child_who_will_not_eat, vec![], self::_a_child_who_will_not_eat));
    rt::gset(n::G_LUNCH_MEALS, rt::b(B::frozenset, &[rt::split(rt::k(K + 315))?], &[])?);
    rt::gset(n::G__swap_said, rt::def(&SIG__swap_said, vec![], self::_swap_said));
    rt::gset(n::G__a_family_ruled_out, rt::def(&SIG__a_family_ruled_out, vec![], self::_a_family_ruled_out));
    rt::gset(n::G__dislike, rt::def(&SIG__dislike, vec![], self::_dislike));
    rt::gset(n::G_TIME_IN_A_STEP, rt::pattern(rt::k(K + 316), &V::Int(2))?);
    rt::gset(n::G_DISH_LEAD, rt::pattern(rt::k(K + 317 /* ^[A-Za-z][A-Za-z '&-]{2,28}:\\s+ */), &V::Int(0))?);
    rt::gset(n::G__the_dish_still, rt::def(&SIG__the_dish_still, vec![], self::_the_dish_still));
    rt::gset(n::G_STEP_VERBS, rt::k(K + 318).clone());
    rt::gset(n::G_EGG_FREE_BAKE, rt::k(K + 319).clone());
    rt::gset(n::G_NUT_FREE_BAKE, rt::k(K + 320).clone());
    rt::gset(n::G_DEFER_TO_ALLERGY, rt::k(K + 321).clone());
    rt::gset(n::G_ALLERGENS, rt::k(K + 322).clone());
    rt::gset(n::G__ALLERGEN_NOTE, rt::k(K + 323).clone());
    rt::gset(n::G_KEEP_ASK_WORDS, rt::k(K + 324).clone());
    rt::gset(n::G_NOT_A_DISH, rt::k(K + 325).clone());
    rt::gset(n::G_NOT_A_KEEPING_QUESTION, rt::add(&rt::g_checked(n::G_RAW_WORDS, "RAW_WORDS")?, rt::k(K + 326))?);
    rt::gset(n::G_KEEP_QUALITY_WORDS, rt::k(K + 327).clone());
    rt::gset(n::G_BAKE_WORDS, rt::k(K + 328).clone());
    rt::gset(n::G_EGG_DISH_WORDS, rt::k(K + 329).clone());
    rt::gset(n::G_EGG_IS_THE_DISH, rt::k(K + 330).clone());
    rt::gset(n::G__a_dish_in_flight, rt::def(&SIG__a_dish_in_flight, vec![], self::_a_dish_in_flight));
    rt::gset(n::G__bake_in_flight, rt::def(&SIG__bake_in_flight, vec![], self::_bake_in_flight));
    rt::gset(n::G__an_egg_dish, rt::def(&SIG__an_egg_dish, vec![], self::_an_egg_dish));
    rt::gset(n::G__an_allergen, rt::def(&SIG__an_allergen, vec![], self::_an_allergen));
    rt::gset(n::G_PUDDINGS, rt::k(K + 331).clone());
    rt::gset(n::G_CROWD_PUDDING, rt::k(K + 332).clone());
    rt::gset(n::G_CROWD_WORDS, rt::k(K + 333).clone());
    rt::gset(n::G__a_crowd, rt::def(&SIG__a_crowd, vec![], self::_a_crowd));
    rt::gset(n::G_FRUIT_PUDDING, rt::k(K + 334).clone());
    rt::gset(n::G_DESSERT_WORDS, rt::k(K + 335).clone());
    rt::gset(n::G__says, rt::def(&SIG__says, vec![], self::_says));
    rt::gset(n::G__pudding_for, rt::def(&SIG__pudding_for, vec![], self::_pudding_for));
    rt::gset(n::G_ATE_ALREADY, rt::pattern(rt::k(K + 336 /* \\b(?:ate|eaten|drank|drunk|had|has had|have had|having)\\b */), &V::Int(2))?);
    rt::gset(n::G_REWARDED, rt::pattern(rt::k(K + 337), &V::Int(2))?);
    rt::gset(n::G_PUDDING_ASK, rt::pattern(rt::k(K + 338), &V::Int(2))?);
    rt::gset(n::G__pudding, rt::def(&SIG__pudding, vec![], self::_pudding));
    rt::gset(n::G_OR_WORD, rt::pattern(rt::k(K + 339 /* \\bor\\b */), &V::Int(2))?);
    rt::gset(n::G_PRONOUN, rt::pattern(rt::k(K + 340 /* \\b(?:it|that|this|one|its)\\b */), &V::Int(2))?);
    rt::gset(n::G_NO_APPLIANCE, rt::pattern(rt::k(K + 341), &V::Int(2))?);
    rt::gset(n::G_SAFETY_WORDS, rt::pattern(rt::k(K + 342), &V::Int(2))?);
    Ok(())
}

fn init_4() -> R<()> {
    rt::gset(n::G_MEAL_WORDS, rt::k(K + 343).clone());
    rt::gset(n::G__food_context, rt::def(&SIG__food_context, vec![], self::_food_context));
    rt::gset(n::G__idea_for, rt::def(&SIG__idea_for, vec![], self::_idea_for));
    rt::gset(n::G__already, rt::def(&SIG__already, vec![], self::_already));
    rt::gset(n::G__named_dish, rt::def(&SIG__named_dish, vec![], self::_named_dish));
    rt::gset(n::G_VEGGIE_KEY, rt::k(K + 344).clone());
    rt::gset(n::G_VEGGIE_CARRIERS, rt::k(K + 345).clone());
    rt::gset(n::G__negative_forms, rt::def(&SIG__negative_forms, vec![], self::_negative_forms));
    rt::gset(n::G_DIETS, rt::k(K + 346).clone());
    rt::gset(n::G__DIET_FOOD, rt::k(K + 347).clone());
    rt::gset(n::G_DIETS, V::tuple({ let mut l689: Vec<V> = Vec::new();
    for x690 in rt::iter(&rt::g_checked(n::G_DIETS, "DIETS")?)? {
    let u691 = rt::unpack(&x690, 3)?;
    let v_name = u691[0].clone();
    let v_words = u691[1].clone();
    let v_said = u691[2].clone();
    l689.push(V::tuple(vec![v_name.clone(), rt::add(&rt::b(B::tuple, &[v_words.clone()], &[])?, &V::tuple({ let mut l692: Vec<V> = Vec::new();
    for x693 in rt::iter(&rt::method(&rt::g_checked(n::G__DIET_FOOD, "_DIET_FOOD")?, "get", &[v_name.clone(), rt::k(K + 12).clone()], &[])?)? {
    let v_food = x693;
    for x694 in rt::iter(&self::_negative_forms(&[v_food.clone()])?)? {
    let v_form = x694;
    l692.push(v_form.clone());
    }
    }
l692 }))?, v_said.clone()]));
    }
l689 }));
    rt::gset(n::G_DAIRY_FREE_VEGGIE, rt::k(K + 348).clone());
    rt::gset(n::G__MEALS, rt::k(K + 349 /* (?:breakfast|brekkie|brekky|lunch|dinner|supper|meal|meals) */).clone());
    rt::gset(n::G_DIET_MEAL_ASK, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 350), &rt::g_checked(n::G__MEALS, "_MEALS")?)?, rt::k(K + 351 /* \\b[^.]{0,25}\\bideas?\\b|\\bideas?\\b[^.]{0,25}\\b */))?, &rt::g_checked(n::G__MEALS, "_MEALS")?)?, rt::k(K + 52 /* \\b */))?, &V::Int(2))?);
    rt::gset(n::G_DIET_NOT_THIS, rt::pattern(rt::k(K + 352), &V::Int(2))?);
    rt::gset(n::G_DIET_TOO_MEDICAL, rt::pattern(rt::k(K + 353), &V::Int(2))?);
    rt::gset(n::G_DIET_RECALL, rt::pattern(rt::k(K + 354), &V::Int(2))?);
    rt::gset(n::G_VEGAN_WORD, rt::pattern(rt::k(K + 355 /* \\b(?:vegan|vegans|plant based|plantbased)\\b */), &V::Int(2))?);
    rt::gset(n::G_GUEST_DIET, rt::pattern(rt::k(K + 356), &V::Int(2))?);
    rt::gset(n::G_COOKING_VERB, rt::pattern(rt::k(K + 357), &V::Int(2))?);
    rt::gset(n::G_MAKE_VERB, rt::pattern(rt::k(K + 358 /* \\b(?:make|makes|making)\\b */), &V::Int(2))?);
    rt::gset(n::G__food_words, rt::def(&SIG__food_words, vec![], self::_food_words));
    rt::gset(n::G__names_a_food, rt::def(&SIG__names_a_food, vec![], self::_names_a_food));
    rt::gset(n::G__earlier_turns, rt::def(&SIG__earlier_turns, vec![], self::_earlier_turns));
    rt::gset(n::G__a_food_word_with_no_cooking, rt::def(&SIG__a_food_word_with_no_cooking, vec![], self::_a_food_word_with_no_cooking));
    rt::gset(n::G_cooking_under_way, rt::def(&SIG_cooking_under_way, vec![], self::cooking_under_way));
    rt::gset(n::G__veggie, rt::def(&SIG__veggie, vec![], self::_veggie));
    rt::gset(n::G_YES_NO_ASK, rt::pattern(rt::k(K + 359 /* ^\\s*(?:do|does|can|could|should|is|are|would|will|did)\\b */), &V::Int(2))?);
    rt::gset(n::G_COOK_ASK, rt::pattern(rt::k(K + 360), &V::Int(2))?);
    rt::gset(n::G__asks_about_the_diet, rt::def(&SIG__asks_about_the_diet, vec![], self::_asks_about_the_diet));
    rt::gset(n::G__diet, rt::def(&SIG__diet, vec![], self::_diet));
    rt::gset(n::G_has_a_veggie_reply, rt::def(&SIG_has_a_veggie_reply, vec![], self::has_a_veggie_reply));
    rt::gset(n::G_has_a_diet_reply, rt::def(&SIG_has_a_diet_reply, vec![], self::has_a_diet_reply));
    rt::gset(n::G_has_a_dislike_reply, rt::def(&SIG_has_a_dislike_reply, vec![], self::has_a_dislike_reply));
    rt::gset(n::G__recent_answers, rt::def(&SIG__recent_answers, vec![], self::_recent_answers));
    rt::gset(n::G__idea_food, rt::def(&SIG__idea_food, vec![], self::_idea_food));
    rt::gset(n::G_PICK_WORDS, rt::k(K + 361).clone());
    rt::gset(n::G_NICE_WORDS, rt::k(K + 362).clone());
    rt::gset(n::G_GUEST_WORDS, rt::k(K + 363).clone());
    rt::gset(n::G__CLEANING_IT, rt::pattern(rt::k(K + 364), &V::Int(2))?);
    rt::gset(n::G__PICK_ONE, rt::pattern(rt::k(K + 365 /* \\b(?:or|vs|versus|rather|which|better|best)\\b */), &V::Int(2))?);
    rt::gset(n::G__two_appliances, rt::def(&SIG__two_appliances, vec![], self::_two_appliances));
    rt::gset(n::G__appliance, rt::def(&SIG__appliance, vec![], self::_appliance));
    rt::gset(n::G_WHOLE_FOOD, rt::pattern(rt::k(K + 366), &V::Int(2))?);
    rt::gset(n::G__already_cooking, rt::def(&SIG__already_cooking, vec![], self::_already_cooking));
    rt::gset(n::G_CUT_WORDS, rt::k(K + 367).clone());
    rt::gset(n::G__names_an_appliance_and_a_cut, rt::def(&SIG__names_an_appliance_and_a_cut, vec![], self::_names_an_appliance_and_a_cut));
    rt::gset(n::G__idea, rt::def(&SIG__idea, vec![], self::_idea));
    rt::gset(n::G_IDEA_SHAPES, rt::k(K + 368).clone());
    rt::gset(n::G_IDEA_CARRIERS, rt::k(K + 369).clone());
    rt::gset(n::G_OUT_WORDS, rt::k(K + 370).clone());
    rt::gset(n::G_OUT_ASK, rt::k(K + 371).clone());
    rt::gset(n::G_OUT_AVOID, rt::k(K + 372).clone());
    rt::gset(n::G_DOUGH_STICK_LEAD, rt::k(K + 373).clone());
    rt::gset(n::G__dough_sticks, rt::def(&SIG__dough_sticks, vec![], self::_dough_sticks));
    rt::gset(n::G__bake_fault_more, rt::def(&SIG__bake_fault_more, vec![], self::_bake_fault_more));
    Ok(())
}

fn init_5() -> R<()> {
    rt::gset(n::G_ENTRIES, rt::add(&rt::add(&V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 374 /* cook-from-a-corner-shop */).clone(), rt::k(K + 375).clone(), rt::k(K + 376).clone(), rt::k(K + 377).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 378 /* plan-sides */).clone(), rt::k(K + 379).clone(), rt::g(n::G__sides), rt::k(K + 380).clone(), V::Int(-2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]), &V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 381 /* plan-temp */).clone(), V::tuple(vec![rt::g_checked(n::G__RECIPE_CARDS, "_RECIPE_CARDS")?, rt::index(&self::_temp_asks(&[])?, &V::Int(0))?]), rt::g(n::G__the_heat), rt::k(K + 382).clone(), V::Int(3), rt::g_checked(n::G_COOKING_WORDS, "COOKING_WORDS")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 383 /* plan-followup */).clone(), self::_asks(&[])?, rt::g(n::G__follow_up), rt::k(K + 384).clone(), V::Int(-2), rt::g_checked(n::G_COOKING_WORDS, "COOKING_WORDS")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 385 /* plan-keep */).clone(), V::tuple(vec![rt::add(&rt::b(B::tuple, &[rt::g_checked(n::G_PLAN_NAMES, "PLAN_NAMES")?], &[])?, &rt::b(B::tuple, &[rt::g_checked(n::G_DISH_WORDS, "DISH_WORDS")?], &[])?)?, rt::g_checked(n::G_KEEP_ASK_WORDS, "KEEP_ASK_WORDS")?]), rt::g(n::G__follow_up), rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_NOT_A_DISH, "NOT_A_DISH")?, &rt::g_checked(n::G_NOT_A_KEEPING_QUESTION, "NOT_A_KEEPING_QUESTION")?)?, &rt::g_checked(n::G_KEEP_QUALITY_WORDS, "KEEP_QUALITY_WORDS")?)?, rt::k(K + 386))?, V::Int(-1), rt::g_checked(n::G_KEEP_ASK_WORDS, "KEEP_ASK_WORDS")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 387 /* plan-done */).clone(), V::tuple(vec![rt::g_checked(n::G_DONE_POSSESSIVE, "DONE_POSSESSIVE")?, rt::g_checked(n::G_DONE_WORD, "DONE_WORD")?]), rt::g(n::G__follow_up), rt::k(K + 388).clone(), V::Int(-1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 389 /* plan-start */).clone(), rt::g_checked(n::G_START_WORDS, "START_WORDS")?, rt::g(n::G__start), rt::k(K + 390).clone(), V::Int(-3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 391 /* dough-sticking */).clone(), rt::k(K + 392).clone(), rt::g(n::G__dough_sticks), rt::k(K + 393).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 394 /* veg-tough */).clone(), V::tuple(vec![rt::g_checked(n::G_VEG_FAULTS, "VEG_FAULTS")?, rt::g_checked(n::G_VEG_NAMES, "VEG_NAMES")?]), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    Ok(self::_veg_fix(&[self::_line_text(&[v_understood.clone()])?])?)
}) }, rt::k(K + 395).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 396 /* plan-problem */).clone(), V::tuple(vec![V::tuple({ let mut l695: Vec<V> = Vec::new();
    for x696 in rt::iter(&rt::g_checked(n::G_PROBLEMS, "PROBLEMS")?)? {
    let v_key = x696;
    for x697 in rt::iter(&rt::index(&rt::index(&rt::g_checked(n::G_PROBLEMS, "PROBLEMS")?, &v_key)?, &V::Int(0))?)? {
    let v_word = x697;
    l695.push(v_word.clone());
    }
    }
l695 }), rt::k(K + 397).clone()]), rt::g(n::G__problem), rt::k(K + 398).clone(), V::Int(-2), rt::g_checked(n::G_COOKING_WORDS, "COOKING_WORDS")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G_a_plan_that_might_be_ruined), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 399 /* plan-diet */).clone(), V::tuple(vec![V::tuple({ let mut l698: Vec<V> = Vec::new();
    for x699 in rt::iter(&rt::g_checked(n::G_DIETS, "DIETS")?)? {
    let u700 = rt::unpack(&x699, 3)?;
    let v__n = u700[0].clone();
    let v_words = u700[1].clone();
    let v__s = u700[2].clone();
    for x701 in rt::iter(&v_words)? {
    let v_w = x701;
    l698.push(v_w.clone());
    }
    }
l698 }), rt::k(K + 400).clone()]), rt::g(n::G__diet), rt::add(rt::k(K + 401), &rt::g_checked(n::G_DAY_WORDS, "DAY_WORDS")?)?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(crate::knowledge::cleaning::n::G_not_a_mark_on_a_thing), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 402 /* plan-veggie */).clone(), V::tuple(vec![rt::g_checked(n::G_VEGGIE_KEY, "VEGGIE_KEY")?, rt::g_checked(n::G_VEGGIE_CARRIERS, "VEGGIE_CARRIERS")?]), rt::g(n::G__veggie), rt::k(K + 403).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(crate::knowledge::shopping::n::G_not_a_present), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 404 /* plan-dislike */).clone(), V::tuple(vec![rt::g_checked(n::G_DISLIKE_SHAPES, "DISLIKE_SHAPES")?, rt::g_checked(n::G_DISLIKED, "DISLIKED")?]), rt::g(n::G__dislike), rt::k(K + 405).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 406 /* plan-pudding */).clone(), V::tuple(vec![rt::k(K + 407).clone(), rt::g_checked(n::G_DESSERT_WORDS, "DESSERT_WORDS")?]), rt::g(n::G__pudding), rt::k(K + 408).clone(), V::Int(3), rt::k(K + 409).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 410 /* plan-ideas */).clone(), V::tuple(vec![rt::g_checked(n::G_IDEA_SHAPES, "IDEA_SHAPES")?, rt::g_checked(n::G_IDEA_CARRIERS, "IDEA_CARRIERS")?]), rt::g(n::G__idea), rt::k(K + 411).clone(), V::Int(-2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]))?, &V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 412 /* spice-bloom */).clone(), rt::k(K + 413).clone(), rt::k(K + 414).clone(), rt::k(K + 415).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 416 /* brine-bird */).clone(), rt::k(K + 417).clone(), rt::k(K + 418).clone(), rt::k(K + 419).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 420 /* bake-fault-more */).clone(), rt::k(K + 421).clone(), rt::g(n::G__bake_fault_more), rt::k(K + 422).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 423 /* hidden-veg */).clone(), V::tuple(vec![rt::k(K + 424).clone(), rt::add(&rt::g_checked(n::G_VEG_WORDS, "VEG_WORDS")?, rt::k(K + 425))?]), rt::k(K + 426).clone(), rt::k(K + 427).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]))?);
    Ok(())
}

fn init_6() -> R<()> {
    rt::gset(n::G_ANSWERS, rt::k(K + 428).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 429 /* eating-out-choose */).clone(), V::tuple(vec![rt::g_checked(n::G_OUT_WORDS, "OUT_WORDS")?, rt::g_checked(n::G_OUT_ASK, "OUT_ASK")?]), rt::k(K + 430).clone(), rt::add(&rt::g_checked(n::G_OUT_AVOID, "OUT_AVOID")?, rt::k(K + 431))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_ORDER_AT_A_PLACE, rt::k(K + 432).clone());
    rt::gset(n::G_ORDER_AT_A_PLACE_ASK, rt::k(K + 433).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 434 /* order-at-a-place */).clone(), V::tuple(vec![rt::g_checked(n::G_ORDER_AT_A_PLACE, "ORDER_AT_A_PLACE")?, rt::g_checked(n::G_ORDER_AT_A_PLACE_ASK, "ORDER_AT_A_PLACE_ASK")?]), rt::k(K + 435).clone(), rt::add(rt::k(K + 436), &rt::g_checked(n::G_OUT_AVOID, "OUT_AVOID")?)?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 437 /* what-the-menu-words-mean */).clone(), rt::k(K + 438).clone(), rt::k(K + 439).clone(), rt::k(K + 440).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 441 /* takeaway-order */).clone(), rt::k(K + 442).clone(), rt::k(K + 443).clone(), rt::add(&rt::g_checked(n::G_OUT_AVOID, "OUT_AVOID")?, rt::k(K + 444))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__TWO_OVEN_HEAD, rt::k(K + 445).clone());
    rt::gset(n::G__TWO_OVEN_GAP, rt::k(K + 446).clone());
    rt::gset(n::G__TWO_OVEN_CAKE, rt::k(K + 447).clone());
    rt::gset(n::G__TWO_OVEN_SPONGE, rt::k(K + 448).clone());
    rt::gset(n::G__TWO_OVEN_BEEF, rt::k(K + 449).clone());
    rt::gset(n::G__two_dishes_plan, rt::def(&SIG__two_dishes_plan, vec![], self::_two_dishes_plan));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 450 /* cake-size */).clone(), rt::g_checked(n::G_CAKE_KEY, "CAKE_KEY")?, rt::g(crate::knowledge::cakes::n::G_cake_plan), rt::g_checked(n::G_CAKE_AVOID, "CAKE_AVOID")?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 451 /* cake-eggs */).clone(), rt::g_checked(n::G_CAKE_EGGS_KEY, "CAKE_EGGS_KEY")?, rt::g(crate::knowledge::cakes::n::G_cake_eggs), rt::g_checked(n::G_CAKE_EGGS_AVOID, "CAKE_EGGS_AVOID")?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 452 /* two-dishes-one-oven */).clone(), rt::k(K + 453).clone(), rt::g(n::G__two_dishes_plan), rt::k(K + 454).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    Ok(())
}

fn init_7() -> R<()> {
    rt::gset(n::G_DISH_WHAT, rt::k(K + 455).clone());
    rt::gset(n::G_DISH_WHAT_ASKS, rt::k(K + 456).clone());
    rt::gset(n::G_DISH_WHAT_LEAD, rt::k(K + 457).clone());
    rt::gset(n::G__opens_with_the_ask, rt::def(&SIG__opens_with_the_ask, vec![], self::_opens_with_the_ask));
    rt::gset(n::G_DISH_WHAT_AVOID, rt::k(K + 458).clone());
    rt::gset(n::G_DISH_BARE_NAMES, rt::k(K + 459).clone());
    rt::gset(n::G__qualified_bare_word, rt::def(&SIG__qualified_bare_word, vec![], self::_qualified_bare_word));
    rt::gset(n::G__what_is_a_dish, rt::def(&SIG__what_is_a_dish, vec![], self::_what_is_a_dish));
    'l703: for x702 in rt::iter(&rt::g_checked(n::G_DISH_WHAT, "DISH_WHAT")?)? {
        let w704 = x702;
        let u704 = rt::unpack(&w704, 3)?;
        rt::gset(n::G__slug, u704[0].clone());
        rt::gset(n::G__names, u704[1].clone());
        rt::gset(n::G__what, u704[2].clone());
        let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::rem(rt::k(K + 460 /* what-is-%s */), &rt::g_checked(n::G__slug, "_slug")?)?, V::tuple(vec![rt::g_checked(n::G__names, "_names")?, rt::g_checked(n::G_DISH_WHAT_ASKS, "DISH_WHAT_ASKS")?]), rt::g(n::G__what_is_a_dish), rt::g_checked(n::G_DISH_WHAT_AVOID, "DISH_WHAT_AVOID")?, V::Int(2), rt::g_checked(n::G_DISH_WHAT_ASKS, "DISH_WHAT_ASKS")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    }
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 461 /* cheap-lunch-where */).clone(), rt::k(K + 462).clone(), rt::k(K + 463).clone(), rt::k(K + 464).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    init_1()?;
    init_2()?;
    init_3()?;
    init_4()?;
    init_5()?;
    init_6()?;
    init_7()?;
    Ok(())
}
